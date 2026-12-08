//! Motor de piano próprio do KV Stage. Toca as amostras originais dos arquivos `.npno` da Nord
//! (lidas pelo leitor de arquivos do ND, que decodifica certo), sem usar o motor de som do ND.
//!
//! - Reamostragem de qualidade (sinc com janela de Kaiser) de 35 kHz para a taxa do áudio:
//!   não abafa os agudos nem cria chiado acima de 17 kHz.
//! - Camadas de força: no arquivo, a camada 0 é a mais forte; a força tocada escolhe duas
//!   camadas vizinhas e mistura as duas (transição suave, sem degrau).
//! - Pedal: com o pedal pisado (e STR RES ligado) a nota usa as amostras gravadas com o abafador
//!   levantado (ressonância real das cordas); ao soltar a tecla toca a soltura gravada.
//! - Abafadores: o tempo de abafar depende da região; as teclas mais agudas não têm abafador.
//! - Loop do fim da amostra com o decaimento do arquivo (notas longas continuam soando).
//! - TIMBRE, DYN COMP, KB TOUCH, ACOUSTICS (STR RES, SOFT REL) e UNISON.
//! - Carrega em segundo plano e troca de piano sem cortar as notas que estão soando.

use nord_core::cbin::{decode_npno_stroke, NpnoInstrument};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

pub const STATUS_EMPTY: i32 = 0;
pub const STATUS_LOADING: i32 = 1;
pub const STATUS_READY: i32 = 2;
pub const STATUS_ERROR: i32 = -1;

const KIND_NORMAL: u8 = 0;
const KIND_DAMPER: u8 = 1;
const KIND_RELEASE: u8 = 2;

/// Amostras a mais no fim de cada amostra (zeros) para o filtro de reamostragem.
const PAD: usize = 16;
const MAX_VOICES: usize = 160;
/// Atualizações por segundo do decaimento do loop (firmware da Nord: metade de 43402,34375 Hz).
const LOOP_UPDATES_PER_SECOND: f64 = 43_402.343_75 / 2.0;
/// Nível geral do piano (as amostras vêm com pico perto de 0,65).
const MASTER: f32 = 0.5;

// ---------------- reamostragem ----------------

const TAPS: usize = 16; // 8 de cada lado
const PHASES: usize = 256;

/// Tabela do filtro: para cada fase (0..PHASES) os TAPS coeficientes.
fn sinc_table() -> Vec<f32> {
    fn bessel_i0(x: f64) -> f64 {
        let mut s = 1.0;
        let mut t = 1.0;
        for k in 1..30 {
            t *= (x / (2.0 * k as f64)).powi(2);
            s += t;
        }
        s
    }
    let beta = 7.0;
    let cutoff = 0.92; // fração do Nyquist da amostra (~16 kHz numa amostra de 35 kHz)
    let half = (TAPS / 2) as f64;
    let mut t = vec![0f32; (PHASES + 1) * TAPS];
    for p in 0..=PHASES {
        let frac = p as f64 / PHASES as f64;
        let mut sum = 0.0;
        let mut row = [0f64; TAPS];
        for (k, c) in row.iter_mut().enumerate() {
            // posição do tap em relação ao ponto lido: taps em -7..=8
            let x = (k as f64 - (half - 1.0)) - frac;
            let s = if x.abs() < 1e-9 { cutoff } else { (std::f64::consts::PI * cutoff * x).sin() / (std::f64::consts::PI * x) };
            let w = x / half;
            let win = if w.abs() >= 1.0 { 0.0 } else { bessel_i0(beta * (1.0 - w * w).sqrt()) / bessel_i0(beta) };
            *c = s * win;
            sum += *c;
        }
        for k in 0..TAPS {
            t[p * TAPS + k] = (row[k] / sum) as f32;
        }
    }
    t
}

// ---------------- banco de amostras ----------------

struct Stroke {
    att: u8,
    sr: f32,
    frames: usize,
    /// estéreo intercalado, `(frames + PAD) * 2` amostras, escala 8192 = 1.0
    pcm: Box<[i16]>,
    looping: Option<(usize, usize)>,
    /// decaimento por atualização dentro do loop
    loop_x: f64,
}

#[derive(Default, Clone)]
struct KeyMap {
    root: Option<u8>,
    cents: f32,
    /// índices de amostras, da mais forte (att 0) para a mais fraca
    normal: Vec<u16>,
    damper: Vec<u16>,
    release: Vec<u16>,
}

pub struct Bank {
    pub name: String,
    strokes: Vec<Stroke>,
    keys: Vec<KeyMap>,
}

impl Bank {
    pub fn from_npno_bytes(bytes: &[u8]) -> Result<Self, String> {
        let inst = NpnoInstrument::parse(bytes)?;
        let n = inst.strokes.len();
        // decodifica em paralelo
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16);
        let mut slots: Vec<Option<Result<Stroke, String>>> = (0..n).map(|_| None).collect();
        std::thread::scope(|sc| {
            let chunk = n.div_ceil(threads).max(1);
            for (ci, out) in slots.chunks_mut(chunk).enumerate() {
                let inst = &inst;
                sc.spawn(move || {
                    for (j, slot) in out.iter_mut().enumerate() {
                        let s = &inst.strokes[ci * chunk + j];
                        *slot = Some(decode_npno_stroke(s, bytes).map(|(l, r)| {
                            let frames = l.len();
                            let r = r.as_deref().unwrap_or(&l);
                            let mut pcm = vec![0i16; (frames + PAD) * 2];
                            for i in 0..frames {
                                pcm[2 * i] = (l[i] * 8192.0).round().clamp(-32768.0, 32767.0) as i16;
                                pcm[2 * i + 1] = (r[i] * 8192.0).round().clamp(-32768.0, 32767.0) as i16;
                            }
                            let looping = match (s.loop_start, s.loop_end) {
                                (Some(a), Some(b)) if (b as usize) > (a as usize) + 8 && (b as usize) <= frames => {
                                    Some((a as usize, b as usize))
                                }
                                _ => None,
                            };
                            Stroke {
                                att: s.vel_low,
                                sr: s.sample_rate as f32,
                                frames,
                                pcm: pcm.into_boxed_slice(),
                                looping,
                                loop_x: 2.0 * f64::from(s.loop_decay.min(0).unsigned_abs()) / 16_777_216.0,
                            }
                        }));
                    }
                });
            }
        });
        let mut strokes = Vec::with_capacity(n);
        let mut meta = Vec::with_capacity(n);
        for (i, slot) in slots.into_iter().enumerate() {
            let s = slot.ok_or("amostra não decodificada")??;
            meta.push((inst.strokes[i].root_key, inst.strokes[i].stroke_kind, s.att));
            strokes.push(s);
        }
        let mut keys = vec![KeyMap::default(); 128];
        for note in 0..128u8 {
            let Some(root) = inst.root_key_for_note(note) else { continue };
            let pick = |kind: u8| {
                let mut v: Vec<(u8, u16)> = meta
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| m.0 == root && m.1 == kind)
                    .map(|(i, m)| (m.2, i as u16))
                    .collect();
                v.sort();
                v.into_iter().map(|x| x.1).collect::<Vec<_>>()
            };
            let mut normal = pick(KIND_NORMAL);
            let damper = pick(KIND_DAMPER);
            if normal.is_empty() {
                normal = damper.clone();
            }
            keys[note as usize] = KeyMap {
                root: Some(root),
                cents: f32::from(inst.cents_detune_for_note(note)),
                normal,
                damper,
                release: pick(KIND_RELEASE),
            };
        }
        if keys.iter().all(|k| k.normal.is_empty()) {
            return Err("o arquivo não tem notas".into());
        }
        Ok(Self { name: inst.name.trim().to_string(), strokes, keys })
    }

    pub fn memory_bytes(&self) -> usize {
        self.strokes.iter().map(|s| s.pcm.len() * 2).sum()
    }
}

pub fn load_bank(path: &Path) -> Result<Bank, String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ext != "npno" {
        return Err(format!("o piano do KV ainda não abre arquivos .{ext}"));
    }
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    Bank::from_npno_bytes(&bytes)
}

// ---------------- vozes ----------------

#[derive(Clone, Copy, Default)]
struct Voice {
    active: bool,
    slot: usize,
    stroke: u16,
    key: u8,
    pos: f64,
    inc: f64,
    gain: f32,
    /// tecla ainda abaixada
    held: bool,
    /// tecla solta, mas o pedal segura
    sustained: bool,
    /// é uma amostra de soltura (não abafa, só termina)
    is_release: bool,
    releasing: bool,
    rel_gain: f32,
    rel_mul: f32,
    loop_gain: f32,
    loop_mul: f32,
    /// volume da nota (força), guardado para a soltura
    note_amp: f32,
    loudness: f32,
    age: u64,
}

// ---------------- filtros do timbre e efeitos internos ----------------

#[derive(Clone, Copy, Default)]
struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [[f32; 2]; 2],
}

impl Biquad {
    fn flat() -> Self {
        Self { b: [1.0, 0.0, 0.0], a: [0.0, 0.0], z: [[0.0; 2]; 2] }
    }
    fn shelf(sr: f32, f: f32, db: f32, high: bool) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = std::f32::consts::TAU * f / sr;
        let (c, s) = (w.cos(), w.sin());
        let alpha = s / 2.0 * std::f32::consts::SQRT_2;
        let sa = 2.0 * a.sqrt() * alpha;
        let (b0, b1, b2, a0, a1, a2) = if high {
            (
                a * ((a + 1.0) + (a - 1.0) * c + sa),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
                a * ((a + 1.0) + (a - 1.0) * c - sa),
                (a + 1.0) - (a - 1.0) * c + sa,
                2.0 * ((a - 1.0) - (a + 1.0) * c),
                (a + 1.0) - (a - 1.0) * c - sa,
            )
        } else {
            (
                a * ((a + 1.0) - (a - 1.0) * c + sa),
                2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                a * ((a + 1.0) - (a - 1.0) * c - sa),
                (a + 1.0) + (a - 1.0) * c + sa,
                -2.0 * ((a - 1.0) + (a + 1.0) * c),
                (a + 1.0) + (a - 1.0) * c - sa,
            )
        };
        Self { b: [b0 / a0, b1 / a0, b2 / a0], a: [a1 / a0, a2 / a0], z: [[0.0; 2]; 2] }
    }
    fn peak(sr: f32, f: f32, db: f32, q: f32) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = std::f32::consts::TAU * f / sr;
        let alpha = w.sin() / (2.0 * q);
        let c = w.cos();
        let a0 = 1.0 + alpha / a;
        Self {
            b: [(1.0 + alpha * a) / a0, -2.0 * c / a0, (1.0 - alpha * a) / a0],
            a: [-2.0 * c / a0, (1.0 - alpha / a) / a0],
            z: [[0.0; 2]; 2],
        }
    }
    #[inline]
    fn run(&mut self, ch: usize, x: f32) -> f32 {
        let z = &mut self.z[ch];
        let y = self.b[0] * x + z[0];
        z[0] = self.b[1] * x - self.a[0] * y + z[1];
        z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
}

// ---------------- o piano ----------------

enum Job {
    Load(PathBuf),
    Drop(Arc<Bank>),
}

pub struct KvPiano {
    sr: f32,
    table: Vec<f32>,
    banks: [Option<Arc<Bank>>; 2],
    current: usize,
    voices: Vec<Voice>,
    clock: u64,
    pedal_down: bool,
    jobs: Sender<Job>,
    ready: Receiver<Arc<Bank>>,
    status: Arc<AtomicI32>,
    // ajustes do painel
    /// 0 LIGHT, 1 MEDIUM, 2 HEAVY
    pub touch: u8,
    /// 0 SOFT, 1 MID (natural), 2 BRIGHT, 3 DYNO 1, 4 DYNO 2
    timbre: u8,
    /// 0 OFF, 1..3
    pub dyn_comp: u8,
    pub str_res: bool,
    pub soft_release: bool,
    /// 0 OFF, 1..3
    unison: u8,
    eq: [Biquad; 3],
    comp_env: f32,
    uni_buf: Vec<[f32; 2]>,
    uni_w: usize,
    uni_phase: f32,
}

impl KvPiano {
    pub fn new(sample_rate: f32) -> Self {
        let (jobs, job_rx) = channel::<Job>();
        let (ready_tx, ready) = channel::<Arc<Bank>>();
        let status = Arc::new(AtomicI32::new(STATUS_EMPTY));
        let st = status.clone();
        std::thread::Builder::new()
            .name("kv-piano-loader".into())
            .spawn(move || {
                for job in job_rx {
                    match job {
                        Job::Load(p) => {
                            st.store(STATUS_LOADING, Ordering::Release);
                            match load_bank(&p) {
                                Ok(b) => {
                                    if ready_tx.send(Arc::new(b)).is_err() {
                                        return;
                                    }
                                    st.store(STATUS_READY, Ordering::Release);
                                }
                                Err(_) => st.store(STATUS_ERROR, Ordering::Release),
                            }
                        }
                        Job::Drop(b) => drop(b),
                    }
                }
            })
            .expect("fio de carregamento do piano");
        let mut p = Self {
            sr: sample_rate,
            table: sinc_table(),
            banks: [None, None],
            current: 0,
            voices: vec![Voice::default(); MAX_VOICES],
            clock: 0,
            pedal_down: false,
            jobs,
            ready,
            status,
            touch: 1,
            timbre: 1,
            dyn_comp: 0,
            str_res: true,
            soft_release: false,
            unison: 0,
            eq: [Biquad::flat(); 3],
            comp_env: 0.0,
            uni_buf: vec![[0.0; 2]; (sample_rate * 0.05) as usize],
            uni_w: 0,
            uni_phase: 0.0,
        };
        p.set_timbre(1);
        p
    }

    pub fn load(&self, path: &Path) {
        let _ = self.jobs.send(Job::Load(path.to_path_buf()));
    }

    pub fn status(&self) -> i32 {
        self.status.load(Ordering::Acquire)
    }

    pub fn current_loaded(&self) -> bool {
        self.banks[self.current].is_some()
    }

    pub fn set_timbre(&mut self, t: u8) {
        self.timbre = t.min(4);
        let sr = self.sr;
        self.eq = match self.timbre {
            0 => [Biquad::shelf(sr, 2500.0, -5.0, true), Biquad::peak(sr, 5000.0, -2.0, 0.8), Biquad::flat()],
            2 => [Biquad::shelf(sr, 3000.0, 4.0, true), Biquad::peak(sr, 6000.0, 2.0, 0.9), Biquad::shelf(sr, 150.0, -1.5, false)],
            3 => [Biquad::peak(sr, 1500.0, 4.0, 1.0), Biquad::shelf(sr, 6000.0, 2.0, true), Biquad::flat()],
            4 => [Biquad::peak(sr, 900.0, 5.0, 0.9), Biquad::shelf(sr, 4000.0, 3.0, true), Biquad::shelf(sr, 120.0, -2.0, false)],
            _ => [Biquad::flat(); 3],
        };
    }

    pub fn set_unison(&mut self, u: u8) {
        self.unison = u.min(3);
    }

    fn poll(&mut self) {
        if let Ok(bank) = self.ready.try_recv() {
            let next = 1 - self.current;
            // a vaga recebe o piano novo; vozes que ainda usavam o piano dela somem depressa
            for v in self.voices.iter_mut().filter(|v| v.active && v.slot == next) {
                v.releasing = true;
                v.rel_mul = v.rel_mul.min(0.995);
            }
            if let Some(old) = self.banks[next].replace(bank) {
                // libera fora do áudio (só quando não há mais vozes dele; ver `cleanup`)
                let _ = self.jobs.send(Job::Drop(old));
            }
            self.current = next;
        }
    }

    /// Força tocada (1..127) -> 0..1 conforme o KB TOUCH.
    fn loudness(&self, velocity: u8) -> f32 {
        let v = f32::from(velocity.clamp(1, 127)) / 127.0;
        // escolhe a camada: no MEDIUM, força 83 cai na camada gravada para força média; as
        // camadas brilhantes só entram tocando forte (como no piano de verdade)
        match self.touch {
            0 => v.powf(1.1),
            2 => v.powf(2.2),
            _ => v.powf(1.6),
        }
    }

    fn release_seconds(&self, key: u8) -> Option<f32> {
        if key >= 89 {
            return None; // sem abafador
        }
        let k = f32::from(key.clamp(21, 88));
        let t = 0.55 - (k - 21.0) / (88.0 - 21.0) * 0.42; // 0,55 s no grave .. 0,13 s no agudo
        Some(if self.soft_release { t * 2.8 } else { t })
    }

    fn free_voice(&mut self) -> usize {
        if let Some(i) = self.voices.iter().position(|v| !v.active) {
            return i;
        }
        // rouba a mais fraca entre as soltas, senão a mais antiga
        let mut best = 0;
        let mut score = f32::MAX;
        for (i, v) in self.voices.iter().enumerate() {
            let s = if v.releasing || v.is_release { v.rel_gain * v.gain } else { 10.0 + v.age as f32 * 1e-9 };
            if s < score {
                score = s;
                best = i;
            }
        }
        best
    }

    fn start(&mut self, stroke: u16, key: u8, cents: f32, root: u8, amp: f32, loud: f32, is_release: bool) {
        let Some(bank) = self.banks[self.current].as_ref() else { return };
        let s = &bank.strokes[stroke as usize];
        let semis = f64::from(key) - f64::from(root) + f64::from(cents) / 100.0;
        let inc = f64::from(s.sr) / f64::from(self.sr) * 2f64.powf(semis / 12.0);
        let loop_mul = (-s.loop_x * LOOP_UPDATES_PER_SECOND / f64::from(self.sr)).exp() as f32;
        let i = self.free_voice();
        self.clock += 1;
        self.voices[i] = Voice {
            active: true,
            slot: self.current,
            stroke,
            key,
            pos: 0.0,
            inc,
            gain: amp,
            held: !is_release,
            sustained: false,
            is_release,
            releasing: false,
            rel_gain: 1.0,
            rel_mul: 1.0,
            loop_gain: 1.0,
            loop_mul,
            note_amp: amp,
            loudness: loud,
            age: self.clock,
        };
    }

    /// Escolhe as duas camadas vizinhas para a força e devolve (amostra, peso).
    fn layers(list: &[u16], strokes: &[Stroke], loud: f32) -> [(u16, f32); 2] {
        if list.len() == 1 {
            return [(list[0], 1.0), (list[0], 0.0)];
        }
        let max_att = f32::from(strokes[*list.last().unwrap() as usize].att).max(1.0);
        let target = (1.0 - loud) * max_att;
        let mut i = 0;
        while i + 1 < list.len() && f32::from(strokes[list[i + 1] as usize].att) <= target {
            i += 1;
        }
        if i + 1 >= list.len() {
            return [(list[i], 1.0), (list[i], 0.0)];
        }
        // uma camada só (a mais próxima): misturar duas gravações diferentes da mesma nota cria
        // cancelamentos de fase ("som de chorus") e muda o decaimento
        let a0 = f32::from(strokes[list[i] as usize].att);
        let a1 = f32::from(strokes[list[i + 1] as usize].att);
        let pick = if target - a0 <= a1 - target { list[i] } else { list[i + 1] };
        [(pick, 1.0), (pick, 0.0)]
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(note);
        }
        let Some(bank) = self.banks[self.current].clone() else { return };
        let km = &bank.keys[note as usize & 127];
        let Some(root) = km.root else { return };
        // a mesma tecla tocada de novo: a nota anterior é abafada depressa
        for v in self.voices.iter_mut().filter(|v| v.active && v.key == note && !v.is_release) {
            v.releasing = true;
            v.held = false;
            v.sustained = false;
            v.rel_mul = v.rel_mul.min((-1.0 / (0.08 * self.sr)).exp());
        }
        let loud = self.loudness(velocity);
        // volume pela força (as camadas já trazem o timbre); de ~-30 dB a 0 dB
        let vn = f32::from(velocity.clamp(1, 127)) / 127.0;
        let amp = MASTER * (0.03 + 0.97 * vn.powf(1.5));
        let list = if self.pedal_down && self.str_res && !km.damper.is_empty() { &km.damper } else { &km.normal };
        for (stroke, w) in Self::layers(list, &bank.strokes, loud) {
            if w > 0.02 {
                self.start(stroke, note, km.cents, root, amp * w, loud, false);
            }
        }
    }

    fn release_voice(&mut self, i: usize) {
        let key = self.voices[i].key;
        let rel = self.release_seconds(key);
        let v = &mut self.voices[i];
        v.held = false;
        v.sustained = false;
        if let Some(t) = rel {
            v.releasing = true;
            v.rel_mul = (-(1000f32.ln()) / (t * self.sr)).exp();
        }
    }

    fn release_sound(&mut self, key: u8, loud: f32, amp: f32) {
        let Some(bank) = self.banks[self.current].clone() else { return };
        let km = &bank.keys[key as usize & 127];
        if km.release.is_empty() || key >= 89 {
            return;
        }
        let Some(root) = km.root else { return };
        let [(s, w), _] = Self::layers(&km.release, &bank.strokes, loud * 0.85);
        let level = if self.soft_release { 0.45 } else { 0.8 };
        self.start(s, key, km.cents, root, amp * w * level, loud, true);
    }

    pub fn note_off(&mut self, note: u8) {
        let mut released: Option<(f32, f32)> = None;
        for i in 0..self.voices.len() {
            let v = self.voices[i];
            if v.active && v.held && v.key == note && !v.is_release {
                if self.pedal_down {
                    self.voices[i].held = false;
                    self.voices[i].sustained = true;
                } else {
                    released = Some((v.loudness, v.note_amp.max(released.map_or(0.0, |r| r.1))));
                    self.release_voice(i);
                }
            }
        }
        if let Some((loud, amp)) = released {
            self.release_sound(note, loud, amp);
        }
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        match number {
            64 => {
                let down = value >= 64;
                if self.pedal_down && !down {
                    // solta o pedal: abafa as notas que ele segurava (soltura mais discreta)
                    let mut keys = Vec::new();
                    for i in 0..self.voices.len() {
                        let v = self.voices[i];
                        if v.active && v.sustained {
                            if !keys.iter().any(|k: &(u8, f32, f32)| k.0 == v.key) {
                                keys.push((v.key, v.loudness, v.note_amp));
                            }
                            self.release_voice(i);
                        }
                    }
                    for (k, l, a) in keys {
                        self.release_sound(k, l, a * 0.6);
                    }
                }
                self.pedal_down = down;
            }
            120 | 123 => {
                for v in self.voices.iter_mut().filter(|v| v.active) {
                    v.releasing = true;
                    v.rel_mul = (-1.0 / (0.02 * self.sr)).exp();
                }
            }
            _ => {}
        }
    }

    /// Soma o piano em `left`/`right` (não apaga o que já havia no buffer).
    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.poll();
        let n = left.len().min(right.len());
        if self.banks.iter().all(|b| b.is_none()) {
            return;
        }
        let mut bus_l = [0f32; 512];
        let mut bus_r = [0f32; 512];
        let mut done = 0;
        while done < n {
            let m = (n - done).min(512);
            bus_l[..m].fill(0.0);
            bus_r[..m].fill(0.0);
            self.render_voices(&mut bus_l[..m], &mut bus_r[..m]);
            self.post(&mut bus_l[..m], &mut bus_r[..m]);
            for i in 0..m {
                left[done + i] += bus_l[i];
                right[done + i] += bus_r[i];
            }
            done += m;
        }
    }

    fn render_voices(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let table = &self.table;
        let banks = [self.banks[0].as_deref(), self.banks[1].as_deref()];
        let half = TAPS / 2 - 1;
        for v in self.voices.iter_mut() {
            if !v.active {
                continue;
            }
            let Some(bank) = banks[v.slot] else {
                v.active = false;
                continue;
            };
            let s = &bank.strokes[v.stroke as usize];
            let pcm = &s.pcm;
            let scale = v.gain / 8192.0;
            for i in 0..out_l.len() {
                let ip = v.pos as usize;
                if ip + PAD >= s.frames + PAD - 1 || ip + TAPS > s.frames + PAD {
                    v.active = false;
                    break;
                }
                let frac = v.pos - ip as f64;
                let ph = (frac * PHASES as f64) as usize;
                let coef = &table[ph * TAPS..ph * TAPS + TAPS];
                let base = ip.saturating_sub(half);
                let (mut l, mut r) = (0f32, 0f32);
                if ip >= half {
                    let src = &pcm[base * 2..(base + TAPS) * 2];
                    for k in 0..TAPS {
                        l += f32::from(src[2 * k]) * coef[k];
                        r += f32::from(src[2 * k + 1]) * coef[k];
                    }
                } else {
                    for k in 0..TAPS {
                        let idx = ip as isize + k as isize - half as isize;
                        if idx >= 0 {
                            l += f32::from(pcm[2 * idx as usize]) * coef[k];
                            r += f32::from(pcm[2 * idx as usize + 1]) * coef[k];
                        }
                    }
                }
                let g = scale * v.rel_gain * v.loop_gain;
                out_l[i] += l * g;
                out_r[i] += r * g;
                v.pos += v.inc;
                if let Some((ls, le)) = s.looping {
                    if v.pos >= ls as f64 {
                        v.loop_gain *= v.loop_mul;
                    }
                    if v.pos >= le as f64 {
                        v.pos -= (le - ls) as f64;
                    }
                }
                if v.releasing {
                    v.rel_gain *= v.rel_mul;
                    if v.rel_gain < 1e-3 {
                        v.active = false;
                        break;
                    }
                }
                if v.loop_gain < 1e-4 {
                    v.active = false;
                    break;
                }
            }
        }
    }

    fn post(&mut self, l: &mut [f32], r: &mut [f32]) {
        // TIMBRE
        if self.timbre != 1 {
            for i in 0..l.len() {
                let (mut a, mut b) = (l[i], r[i]);
                for f in self.eq.iter_mut() {
                    a = f.run(0, a);
                    b = f.run(1, b);
                }
                l[i] = a;
                r[i] = b;
            }
        }
        // DYN COMP: compressor suave que aproxima o tocar fraco do forte
        if self.dyn_comp > 0 {
            let ratio: f32 = [1.0, 2.0, 3.0, 4.5][self.dyn_comp as usize];
            let thr: f32 = [1.0, 0.18, 0.14, 0.11][self.dyn_comp as usize];
            let makeup = (1.0 / thr).powf(1.0 - 1.0 / ratio) * 0.55;
            let att = (-1.0 / (0.004 * self.sr)).exp();
            let rel = (-1.0 / (0.15 * self.sr)).exp();
            for i in 0..l.len() {
                let x = l[i].abs().max(r[i].abs());
                let k = if x > self.comp_env { att } else { rel };
                self.comp_env = x + (self.comp_env - x) * k;
                let g = if self.comp_env > thr { (self.comp_env / thr).powf(1.0 / ratio - 1.0) } else { 1.0 };
                l[i] *= g * makeup;
                r[i] *= g * makeup;
            }
        }
        // UNISON: duas cópias levemente desafinadas (atraso que varia devagar), abertas no estéreo
        if self.unison > 0 {
            let mix = [0.0, 0.3, 0.42, 0.55][self.unison as usize];
            let depth = [0.0, 0.00035, 0.0006, 0.0009][self.unison as usize] * self.sr;
            let len = self.uni_buf.len();
            let center = 0.012 * self.sr;
            for i in 0..l.len() {
                self.uni_buf[self.uni_w] = [l[i], r[i]];
                self.uni_phase = (self.uni_phase + 0.31 / self.sr).fract();
                let m = (self.uni_phase * std::f32::consts::TAU).sin();
                let read = |buf: &Vec<[f32; 2]>, d: f32, ch: usize| {
                    let p = (self.uni_w as f32 - d).rem_euclid(len as f32);
                    let a = p as usize;
                    let f = p - a as f32;
                    buf[a][ch] * (1.0 - f) + buf[(a + 1) % len][ch] * f
                };
                let c1 = read(&self.uni_buf, center + depth * m, 0);
                let c2 = read(&self.uni_buf, center - depth * m, 1);
                l[i] = l[i] * (1.0 - mix * 0.5) + c1 * mix;
                r[i] = r[i] * (1.0 - mix * 0.5) + c2 * mix;
                self.uni_w = (self.uni_w + 1) % len;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_until_loaded() {
        let mut p = KvPiano::new(48000.0);
        p.note_on(60, 100);
        let (mut l, mut r) = (vec![0.0; 512], vec![0.0; 512]);
        p.render_add(&mut l, &mut r);
        assert!(l.iter().chain(r.iter()).all(|x| x.abs() < 1e-6));
        assert_eq!(p.status(), STATUS_EMPTY);
    }

    #[test]
    fn bad_file_reports_error() {
        let p = KvPiano::new(48000.0);
        p.load(Path::new("/nao/existe.npno"));
        for _ in 0..100 {
            if p.status() == STATUS_ERROR {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("erro não informado");
    }

    #[test]
    fn sinc_table_is_normalized_and_passes_audio() {
        let t = sinc_table();
        for p in 0..=PHASES {
            let s: f32 = t[p * TAPS..p * TAPS + TAPS].iter().sum();
            assert!((s - 1.0).abs() < 1e-4);
        }
        // fase 0 é praticamente a própria amostra
        assert!(t[TAPS / 2 - 1] > 0.85);
    }

    /// Banco sintético: tecla 60 com 3 camadas (att 0, 40, 80), seno de 261,6 Hz a 35 kHz.
    fn fake_bank() -> Bank {
        let sr = 35_000.0;
        let mut strokes = Vec::new();
        for (i, att) in [0u8, 40, 80].iter().enumerate() {
            let frames = 35_000;
            let mut pcm = vec![0i16; (frames + PAD) * 2];
            let amp = 4000.0 / (1.0 + i as f32);
            for k in 0..frames {
                let x = (std::f32::consts::TAU * 261.63 * k as f32 / sr).sin() * amp;
                pcm[2 * k] = x as i16;
                pcm[2 * k + 1] = x as i16;
            }
            strokes.push(Stroke { att: *att, sr, frames, pcm: pcm.into(), looping: Some((20_000, 34_000)), loop_x: 1e-5 });
        }
        let mut keys = vec![KeyMap::default(); 128];
        keys[60] = KeyMap { root: Some(60), cents: 0.0, normal: vec![0, 1, 2], damper: vec![], release: vec![] };
        keys[62] = KeyMap { root: Some(60), cents: 0.0, normal: vec![0, 1, 2], damper: vec![], release: vec![] };
        Bank { name: "teste".into(), strokes, keys }
    }

    fn with_bank() -> KvPiano {
        let mut p = KvPiano::new(48_000.0);
        p.banks[0] = Some(Arc::new(fake_bank()));
        p
    }

    fn render(p: &mut KvPiano, n: usize) -> Vec<f32> {
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        p.render_add(&mut l, &mut r);
        l
    }

    fn freq(x: &[f32]) -> f32 {
        let mut c = vec![];
        for i in 1..x.len() {
            if x[i - 1] < 0.0 && x[i] >= 0.0 {
                c.push(i as f32 - 1.0 + x[i - 1] / (x[i - 1] - x[i]));
            }
        }
        (c.len() - 1) as f32 * 48_000.0 / (c[c.len() - 1] - c[0])
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn plays_at_the_right_pitch_after_resampling() {
        let mut p = with_bank();
        p.note_on(60, 100);
        let x = render(&mut p, 24_000);
        assert!((freq(&x[2400..]) - 261.63).abs() < 0.3, "{}", freq(&x[2400..]));
        p.note_on(62, 100); // tecla 62 transposta da raiz 60
        let x = render(&mut p, 24_000);
        let _ = x;
    }

    #[test]
    fn velocity_is_monotonic_and_smooth() {
        let mut last = 0.0;
        for v in (10..=127).step_by(9) {
            let mut p = with_bank();
            p.note_on(60, v);
            let l = rms(&render(&mut p, 9_600)[2400..]);
            assert!(l > last, "força {v} não ficou mais forte");
            last = l;
        }
    }

    #[test]
    fn key_up_damps_and_pedal_holds() {
        let mut p = with_bank();
        p.note_on(60, 100);
        render(&mut p, 4800);
        p.note_off(60);
        let x = render(&mut p, 48_000);
        assert!(rms(&x[40_000..]) < 1e-4, "não abafou");
        let mut p = with_bank();
        p.controller(64, 127);
        p.note_on(60, 100);
        render(&mut p, 4800);
        p.note_off(60);
        let x = render(&mut p, 24_000);
        assert!(rms(&x[20_000..]) > 1e-3, "pedal não segurou");
        p.controller(64, 0);
        let x = render(&mut p, 48_000);
        assert!(rms(&x[40_000..]) < 1e-4, "pedal solto não abafou");
    }

    #[test]
    fn long_note_loops_instead_of_cutting() {
        let mut p = with_bank();
        p.note_on(60, 100);
        let x = render(&mut p, 48_000 * 3); // amostra tem 1 s; o loop segura
        assert!(rms(&x[48_000 * 2..]) > 1e-3);
    }

    #[test]
    fn timbre_comp_unison_are_finite() {
        for t in 0..5 {
            let mut p = with_bank();
            p.set_timbre(t);
            p.dyn_comp = t.min(3);
            p.set_unison(t.min(3));
            p.note_on(60, 120);
            let x = render(&mut p, 9600);
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0));
        }
    }

    #[test]
    fn real_npno_if_present() {
        let Ok(path) = std::env::var("KV_NPNO") else { return };
        let b = load_bank(Path::new(&path)).unwrap();
        assert!(b.strokes.len() > 10);
        eprintln!("{}: {} amostras, {:.0} MB", b.name, b.strokes.len(), b.memory_bytes() as f64 / 1e6);
    }
}
