//! Motor de piano próprio do KV Stage. Toca as amostras originais dos arquivos `.npno` da Nord
//! (lidas pelo leitor do KV, `nordfile.rs`).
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

use crate::nordfile::{Npno, NPNO_RATE};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};

/// Capacidade dos canais com a thread de áudio: `sync_channel` reserva a fila na criação, e
/// `try_send` não aloca (o canal sem limite aloca um bloco novo a cada ~31 mensagens).
const FILA: usize = 64;
use std::sync::Arc;

mod banco;
pub use banco::*;
mod ressonancia;
pub(crate) use ressonancia::*;

pub const STATUS_EMPTY: i32 = 0;
pub const STATUS_LOADING: i32 = 1;
pub const STATUS_READY: i32 = 2;
pub const STATUS_ERROR: i32 = -1;

const KIND_NORMAL: u8 = 0;
const KIND_DAMPER: u8 = 1;
const KIND_RELEASE: u8 = 2;

/// Amostras a mais no fim de cada amostra (zeros) para o filtro de reamostragem.
const PAD: usize = 16;

/// Loop que termina no último quadro (todas as amostras Nord e os SFZ com o loop no fim): o espaço
/// depois do fim recebe o começo do loop, para a leitura (16 pontos) continuar sem degrau ao dar a volta.
fn pad_do_loop(pcm: &mut [i16], frames: usize, looping: Option<(usize, usize)>) {
    if let Some((ls, le)) = looping {
        if le == frames && le > ls && pcm.len() >= (frames + PAD) * 2 {
            for j in 0..PAD {
                let o = ls + j % (le - ls);
                pcm[2 * (frames + j)] = pcm[2 * o];
                pcm[2 * (frames + j) + 1] = pcm[2 * o + 1];
            }
        }
    }
}
const MAX_VOICES: usize = 160;
/// Atualizações por segundo do decaimento do loop (firmware da Nord: metade de 43402,34375 Hz).
const LOOP_UPDATES_PER_SECOND: f64 = 43_402.343_75 / 2.0;
/// Nível geral do piano (as amostras vêm com pico perto de 0,65).
const MASTER: f32 = 0.5;
/// Passo do `att` das gravações Nord, em dB (ver `camada_do_nivel`).
const PASSO_ATT_DB: f32 = 0.375;
/// una corda: a força que a nota passa a ter (o martelo pega menos cordas). Cerca de 3 a 4 dB
/// mais baixo e com a gravação de uma batida mais leve, mais escura.
const UNA_CORDA: f32 = 0.75;
/// piano de armário: o pedal da esquerda aproxima os martelos (meia batida), sem mudar de corda
const MEIA_BATIDA: f32 = 0.87;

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
    /// nota de origem própria (SFZ); `None` = a da tecla (Nord)
    root: Option<u8>,
    tune: f32,
    /// opcodes do SFZ que mudam como a amostra toca (os arquivos Nord não têm)
    sfz: SfzExtra,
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
    /// cauda encurtada pelo ajuste SUSTAIN (1 = natural)
    extra: f32,
    extra_mul: f32,
    /// subida do volume do SFZ (`ampeg_attack`): 1 = já no volume cheio
    atk: f32,
    atk_inc: f32,
}

/// Uma nota do banco tocada como oscilador do synth (amostra Nord numa camada do synth): a voz do
/// synth lê a amostra na altura dela (glide, vibrato, LFO e bend mudam a velocidade de leitura) e
/// passa pelo filtro, envelopes e AMP do synth, como no Nord Stage 4.
#[derive(Clone, Copy, Default)]
pub struct SmpVoice {
    stroke: u16,
    /// posição de cada cópia do unison
    pos: [f64; 4],
    /// passo de leitura por Hz tocado
    base: f64,
    pub ok: bool,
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
    jobs: SyncSender<Job>,
    ready: Receiver<Arc<Bank>>,
    /// piano novo já aberto, esperando as notas da vaga dele acabarem
    chegou: Option<Arc<Bank>>,
    /// Banco velho que a fila cheia não aceitou: volta para a fila no próximo bloco.
    sobra: Option<Arc<Bank>>,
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
    /// ruído mecânico do pedal (0..1)
    pub pedal_noise: f32,
    /// ressonância das cordas soltas (0..1), com STR RES ligado
    pub resonance: f32,
    /// EDITAR: soltura (0 seca .. 0,5 natural .. 1 longa)
    pub release: f32,
    /// EDITAR: volume do som de soltar a tecla (0,5 = natural)
    pub release_noise: f32,
    /// EDITAR: cauda com a tecla segura (1 = natural, menor = mais curta)
    pub sustain: f32,
    /// EDITAR: abertura estéreo (1 = natural, 0 = mono)
    pub width: f32,
    /// EDITAR: ressonância do tampo/caixa (0..1)
    pub soundboard: f32,
    /// pedal de sustentação contínuo: 0 solto .. 1 no fundo (meio pedal no meio)
    pedal_level: f32,
    board: [Vec<f32>; 4],
    board_w: usize,
    board_lp: [f32; 4],
    keys_held: [bool; 128],
    noise: PedalNoise,
    res: Vec<Resonator>,
    /// amostras seguidas de saída em silêncio (abaixo de 1e-9)
    mudo: u32,
    /// REALISMO: acima de 0, as gravações SFZ seguem as faixas de força do arquivo
    pub realismo: f32,
    /// round robin do SFZ: quantas vezes cada tecla já tocou, e o sorteio do `lorand`/`hirand`
    rr_conta: [u8; 128],
    rr_rng: u32,
    /// pedal do meio (sostenuto, CC 66) pisado
    sos_down: bool,
    /// teclas que estavam abaixadas quando o sostenuto desceu: o abafador delas fica levantado
    /// até o pedal subir
    sos_keys: [bool; 128],
    /// pedal da esquerda (una corda, CC 67) pisado: vale para as notas tocadas com ele no fundo
    una_corda: bool,
}

impl KvPiano {
    pub fn new(sample_rate: f32) -> Self {
        let (jobs, job_rx) = sync_channel::<Job>(FILA);
        let (ready_tx, ready) = sync_channel::<Arc<Bank>>(2);
        let status = Arc::new(AtomicI32::new(STATUS_EMPTY));
        let st = status.clone();
        std::thread::Builder::new()
            .name("kv-piano-loader".into())
            .spawn(move || {
                for job in job_rx {
                    match job {
                        Job::Load(p) => {
                            st.store(STATUS_LOADING, Ordering::Release);
                            match crate::guard::tenta("kv-piano-loader", || load_bank(&p)) {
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
            chegou: None,
            sobra: None,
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
            pedal_noise: 0.5,
            resonance: 0.5,
            release: 0.5,
            release_noise: 0.5,
            sustain: 1.0,
            width: 1.0,
            soundboard: 0.3,
            pedal_level: 0.0,
            board: [
                vec![0.0; (sample_rate * 0.0071) as usize + 2],
                vec![0.0; (sample_rate * 0.0113) as usize + 2],
                vec![0.0; (sample_rate * 0.0167) as usize + 2],
                vec![0.0; (sample_rate * 0.0229) as usize + 2],
            ],
            board_w: 0,
            board_lp: [0.0; 4],
            keys_held: [false; 128],
            noise: PedalNoise::default(),
            res: make_resonators(sample_rate),
            mudo: u32::MAX,
            realismo: 0.0,
            rr_conta: [0; 128],
            rr_rng: 0x2545_f491,
            sos_down: false,
            sos_keys: [false; 128],
            una_corda: false,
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

    /// O banco que está tocando (recebe o novo, se acabou de carregar), para o synth ler.
    pub fn current_bank(&mut self) -> Option<Arc<Bank>> {
        self.poll();
        self.banks[self.current].clone()
    }

    /// Devolve um banco que o synth largou: é liberado fora da thread de áudio.
    pub fn recycle(&mut self, bank: Arc<Bank>) {
        self.solta(bank);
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

    /// Manda o banco para ser liberado fora do áudio; com a fila cheia, guarda para depois.
    fn solta(&mut self, b: Arc<Bank>) {
        if let Err(TrySendError::Full(Job::Drop(b))) = self.jobs.try_send(Job::Drop(b)) {
            if self.sobra.is_none() {
                self.sobra = Some(b);
            }
        }
    }

    /// Recebe o piano que terminou de abrir sem tocar nada (camada desligada).
    pub fn recebe(&mut self) {
        self.poll();
    }

    fn poll(&mut self) {
        if let Some(b) = self.sobra.take() {
            self.solta(b);
        }
        if self.chegou.is_none() {
            self.chegou = self.ready.try_recv().ok();
        }
        if self.chegou.is_none() {
            return;
        }
        let next = 1 - self.current;
        // a vaga ainda pode ter vozes do piano que estava nela (duas trocas com a nota soando). Elas
        // somem depressa (~30 ms) e só então o piano novo entra: lidas no piano novo, elas pediam
        // amostras que ele não tem e derrubavam o motor
        let mut soando = false;
        for v in self.voices.iter_mut().filter(|v| v.active && v.slot == next) {
            v.held = false;
            v.sustained = false;
            v.releasing = true;
            v.rel_mul = v.rel_mul.min(0.995);
            soando = true;
        }
        if soando {
            return;
        }
        if let Some(bank) = self.chegou.take() {
            if let Some(old) = self.banks[next].replace(bank) {
                // libera fora do áudio
                self.solta(old);
            }
            self.current = next;
        }
    }

    /// Para todas as notas na hora, sem cauda: só depois de um erro do motor, em que o bloco já
    /// saiu em silêncio e uma nota com defeito daria o mesmo erro no bloco seguinte.
    pub fn corta_tudo(&mut self) {
        self.keys_held = [false; 128];
        self.sos_down = false;
        self.sos_keys = [false; 128];
        for v in self.voices.iter_mut() {
            v.active = false;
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
        // RELEASE (EDITAR): 0,3x (seco) .. 1x .. 3x
        let t = t * 3f32.powf((self.release - 0.5) * 2.0);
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
        let (root, cents) = match s.root {
            Some(r) => (r, s.tune),
            None => (root, cents),
        };
        let semis = if s.sfz.keytrack == 100.0 {
            f64::from(key) - f64::from(root) + f64::from(cents) / 100.0
        } else {
            (f64::from(key) - f64::from(root)) * f64::from(s.sfz.keytrack) / 100.0 + f64::from(cents) / 100.0
        };
        let inc = f64::from(s.sr) / f64::from(self.sr) * 2f64.powf(semis / 12.0);
        let (pos0, atk_inc) = (s.sfz.offset as f64, if s.sfz.attack > 0.0 { 1.0 / (s.sfz.attack * self.sr) } else { 0.0 });
        let loop_mul = (-s.loop_x * LOOP_UPDATES_PER_SECOND / f64::from(self.sr)).exp() as f32;
        // SUSTAIN: 1 natural; 0 = a nota some em ~0,6 s mesmo segurando
        let extra_mul = if self.sustain >= 0.999 || is_release {
            1.0
        } else {
            let t60 = 0.6 * 40f32.powf(self.sustain);
            (-6.907_755 / (t60 * self.sr)).exp()
        };
        let i = self.free_voice();
        self.clock += 1;
        self.voices[i] = Voice {
            active: true,
            slot: self.current,
            stroke,
            key,
            pos: pos0,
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
            extra: 1.0,
            extra_mul,
            atk: if atk_inc > 0.0 { 0.0 } else { 1.0 },
            atk_inc,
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

    /// Volume da nota pela força, com o REALISMO: um pouco mais de diferença entre fraco e forte, e
    /// o KB TOUCH mexe no volume e no timbre juntos.
    fn nivel_da_forca(&self, vn: f32) -> f32 {
        let e = match self.touch {
            0 => 1.3,
            2 => 2.2,
            _ => 1.7,
        };
        0.012 + 0.988 * vn.powf(e)
    }

    /// Com o REALISMO, a gravação escolhida é a que foi tocada no volume em que a nota sai. `att` é
    /// quanto a gravação ficou abaixo da mais forte, em passos de 0,375 dB (medido: o 2.º harmônico
    /// do Rhodes, que cresce junto com a força, sobe 0,30 a 0,38 dB por passo). Sem isto a nota
    /// saía forte com o timbre de uma nota fraca, e o piano ficava abafado.
    fn camada_do_nivel(list: &[u16], strokes: &[Stroke], nivel: f32) -> u16 {
        let alvo = -20.0 * nivel.clamp(1e-4, 1.0).log10() / PASSO_ATT_DB;
        let d = |s: u16| (f32::from(strokes[s as usize].att) - alvo).abs();
        list.iter().copied().min_by(|&a, &b| d(a).total_cmp(&d(b))).unwrap_or(0)
    }

    /// A camada que o próprio arquivo manda tocar nesta força (`hivel` do SFZ). O KB TOUCH só
    /// desloca a força; no MEDIUM vale a do arquivo.
    fn camada_do_arquivo(&self, list: &[u16], strokes: &[Stroke], velocity: u8) -> u16 {
        let v = f32::from(velocity.clamp(1, 127)) / 127.0;
        let v = match self.touch {
            0 => v.powf(0.7),
            2 => v.powf(1.4),
            _ => v,
        };
        let v = (v * 127.0).round() as u8;
        // da mais forte para a mais fraca: a última que ainda cobre a força
        list.iter().rev().copied().find(|&s| 127 - strokes[s as usize].att >= v).unwrap_or(list[0])
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(note);
        }
        // una corda: o martelo desliza e bate em menos cordas; a nota sai mais baixa e mais
        // escura, como uma batida mais leve (escolhe a gravação e o volume dessa força)
        // no piano de armário o pedal só aproxima os martelos das cordas: efeito mais leve
        let velocity = if self.una_corda {
            let f = if self.banks[self.current].as_ref().is_some_and(|b| b.armario) { MEIA_BATIDA } else { UNA_CORDA };
            ((f32::from(velocity) * f).round() as u8).max(1)
        } else {
            velocity
        };
        self.keys_held[note as usize & 127] = true;
        let Some(bank) = self.banks[self.current].clone() else { return };
        let km = &bank.keys[note as usize & 127];
        let Some(root) = km.root else { return };
        if km.normal.is_empty() {
            return; // o arquivo tem a tecla, mas só com o som de soltar
        }
        // a mesma tecla tocada de novo: a nota anterior é abafada depressa
        for v in self.voices.iter_mut().filter(|v| v.active && v.key == note && !v.is_release) {
            v.releasing = true;
            v.held = false;
            v.sustained = false;
            // a corda ainda vibra quando o martelo bate de novo: some mais devagar com o pedal
            let t = if self.pedal_down { 0.3 } else { 0.12 };
            v.rel_mul = v.rel_mul.min((-1.0 / (t * self.sr)).exp());
        }
        let loud = self.loudness(velocity);
        // volume pela força (as camadas já trazem o timbre); de ~-30 dB a 0 dB
        let vn = f32::from(velocity.clamp(1, 127)) / 127.0;
        let amp = MASTER * if self.realismo > 0.0 { self.nivel_da_forca(vn) } else { 0.03 + 0.97 * vn.powf(1.5) };
        let list = if self.pedal_down && self.str_res && !km.damper.is_empty() { &km.damper } else { &km.normal };
        let camadas = if self.realismo > 0.0 {
            let s = if bank.faixas { self.camada_do_arquivo(list, &bank.strokes, velocity) } else { Self::camada_do_nivel(list, &bank.strokes, amp / MASTER) };
            [(s, 1.0), (list[0], 0.0)]
        } else {
            Self::layers(list, &bank.strokes, loud)
        };
        let mut conta = true;
        for (stroke, w) in camadas {
            if w > 0.02 {
                let stroke = if km.alt.is_empty() { stroke } else { self.rodizio(&km.alt, &bank.strokes, stroke, note, std::mem::take(&mut conta)) };
                self.start(stroke, note, km.cents, root, amp * w, loud, false);
            }
        }
    }

    /// Soltura de uma voz: a do arquivo (`ampeg_release`, com o RELEASE do EDITAR por cima) ou a
    /// de piano do KV; `None` = segue tocando (sem abafador, ou `one_shot`).
    fn soltura(&self, v: &Voice) -> Option<f32> {
        let sfz = self.banks[v.slot].as_ref().and_then(|b| b.strokes.get(v.stroke as usize)).map(|s| s.sfz);
        match sfz {
            Some(x) if x.one_shot => None,
            Some(SfzExtra { release: Some(t), .. }) => Some((t * 3f32.powf((self.release - 0.5) * 2.0)).max(0.002)),
            _ => self.release_seconds(v.key),
        }
    }

    /// O round robin do SFZ: troca a amostra escolhida pela vez dela na tecla (`seq_position`)
    /// ou pelo sorteio (`lorand`/`hirand`). Sem round robin no arquivo, devolve a mesma.
    fn rodizio(&mut self, alt: &[(u16, Box<[u16]>)], strokes: &[Stroke], s: u16, key: u8, conta: bool) -> u16 {
        let Some((_, g)) = alt.iter().find(|(p, _)| *p == s) else { return s };
        let k = key as usize & 127;
        let n = self.rr_conta[k];
        if conta {
            self.rr_conta[k] = n.wrapping_add(1);
        }
        let x = strokes[g[0] as usize].sfz;
        if x.seq_len > 1 {
            let vez = (n % x.seq_len) + 1;
            return g.iter().copied().find(|&i| strokes[i as usize].sfz.seq == vez).unwrap_or(g[n as usize % g.len()]);
        }
        // xorshift: sem alocar e sem relógio, o mesmo a cada vez que o KV abre
        let mut r = self.rr_rng;
        r ^= r << 13;
        r ^= r >> 17;
        r ^= r << 5;
        self.rr_rng = r;
        let u = (r >> 8) as f32 / 16_777_216.0;
        g.iter().copied().find(|&i| {
            let (lo, hi) = strokes[i as usize].sfz.rand;
            lo <= u && u < hi
        }).unwrap_or(g[0])
    }

    fn release_voice(&mut self, i: usize) {
        let rel = self.soltura(&self.voices[i]);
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
        let [(s, w), _] = if self.realismo > 0.0 && !bank.faixas {
            [(Self::camada_do_nivel(&km.release, &bank.strokes, 0.7 * amp / MASTER), 1.0), (0, 0.0)]
        } else {
            Self::layers(&km.release, &bank.strokes, loud * 0.85)
        };
        let level = if self.soft_release { 0.45 } else { 0.8 } * 2.0 * self.release_noise;
        if level <= 0.001 {
            return;
        }
        let s = if km.alt.is_empty() { s } else { self.rodizio(&km.alt, &bank.strokes, s, key, false) };
        self.start(s, key, km.cents, root, amp * w * level, loud, true);
    }

    /// A tecla está presa pelo pedal do meio (sostenuto)? Então o pedal da direita não a abafa.
    fn preso_no_meio(&self, key: u8) -> bool {
        self.sos_down && self.sos_keys[key as usize & 127]
    }

    /// Solta todas as notas (e o pedal).
    pub fn all_notes_off(&mut self) {
        self.controller(64, 0);
        self.controller(66, 0);
        for n in 0..128 {
            self.note_off(n);
        }
    }

    pub fn note_off(&mut self, note: u8) {
        self.keys_held[note as usize & 127] = false;
        let mut released: Option<(f32, f32)> = None;
        for i in 0..self.voices.len() {
            let v = self.voices[i];
            if v.active && v.held && v.key == note && !v.is_release {
                if self.pedal_down || self.sos_down && self.sos_keys[note as usize & 127] {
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
                // pedal contínuo: abaixo de ~20 solto; entre 20 e 100 meio pedal (os abafadores
                // encostam de leve); pedais de liga/desliga mandam só 0 ou 127
                let h = ((f32::from(value) - 20.0) / 80.0).clamp(0.0, 1.0);
                self.pedal_level = h;
                let down = value > 20;
                if down && self.pedal_down && h < 0.97 {
                    let sr = self.sr;
                    for i in 0..self.voices.len() {
                        let v = self.voices[i];
                        if v.active && v.sustained && !self.preso_no_meio(v.key) {
                            if let Some(t) = self.soltura(&v) {
                                let t = t * (1.0 + 25.0 * h * h * h);
                                let vm = &mut self.voices[i];
                                vm.releasing = true;
                                vm.rel_mul = (-(1000f32.ln()) / (t * sr)).exp();
                            }
                        }
                    }
                } else if down && h >= 0.97 {
                    // pedal no fundo de novo: as notas seguras voltam a soar livres
                    for v in self.voices.iter_mut().filter(|v| v.active && v.sustained) {
                        v.releasing = false;
                    }
                }
                if down != self.pedal_down {
                    self.noise.trigger(down, self.pedal_noise, self.sr);
                }
                if self.pedal_down && !down {
                    // solta o pedal: abafa as notas que ele segurava (soltura mais discreta)
                    // lista fixa (no máximo uma entrada por tecla), na ordem em que as vozes
                    // aparecem: um Vec aqui alocava na thread de áudio a cada vez que o pedal subia
                    let mut keys = [(0u8, 0f32, 0f32); 128];
                    let mut nk = 0;
                    for i in 0..self.voices.len() {
                        let v = self.voices[i];
                        if v.active && v.sustained && !self.preso_no_meio(v.key) {
                            if !keys[..nk].iter().any(|k| k.0 == v.key) && nk < keys.len() {
                                keys[nk] = (v.key, v.loudness, v.note_amp);
                                nk += 1;
                            }
                            self.release_voice(i);
                        }
                    }
                    for &(k, l, a) in &keys[..nk] {
                        self.release_sound(k, l, a * 0.6);
                    }
                }
                self.pedal_down = down;
            }
            66 => {
                let down = value >= 64;
                if down && !self.sos_down {
                    // prende os abafadores levantados agora: as teclas abaixadas e, com o pedal
                    // da direita pisado, as notas que ele segura (como no piano de cauda)
                    self.sos_keys = self.keys_held;
                    if self.pedal_down {
                        for v in self.voices.iter().filter(|v| v.active && v.sustained) {
                            self.sos_keys[v.key as usize & 127] = true;
                        }
                    }
                } else if !down && self.sos_down {
                    // solta: abafa as que ele segurava, se o pedal da direita não estiver pisado
                    self.sos_down = false;
                    if !self.pedal_down {
                        let mut keys = [(0u8, 0f32, 0f32); 128];
                        let mut nk = 0;
                        for i in 0..self.voices.len() {
                            let v = self.voices[i];
                            if v.active && v.sustained && self.sos_keys[v.key as usize & 127] {
                                if !keys[..nk].iter().any(|k| k.0 == v.key) && nk < keys.len() {
                                    keys[nk] = (v.key, v.loudness, v.note_amp);
                                    nk += 1;
                                }
                                self.release_voice(i);
                            }
                        }
                        for &(k, l, a) in &keys[..nk] {
                            self.release_sound(k, l, a * 0.6);
                        }
                    }
                    self.sos_keys = [false; 128];
                }
                self.sos_down = down;
            }
            67 => self.una_corda = value >= 64,
            120 | 123 => {
                self.sos_down = false;
                self.sos_keys = [false; 128];
                self.keys_held = [false; 128];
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
        // sem piano aberto, só o ruído do pedal passa pela cadeia (cordas, tampo, unison); ela só
        // para depois de meio segundo em silêncio, contado amostra a amostra: parar no bloco em
        // que o ruído acabava cortava a cauda do tampo num ponto que dependia do tamanho do bloco
        if self.banks.iter().all(|b| b.is_none()) && !self.noise.active() && self.mudo >= self.sr as u32 / 2 {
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
            if self.noise.active() {
                // para na amostra em que acaba (não no fim do bloco): o filtro do ruído guarda o
                // estado até o próximo pedal, e ele não pode depender do tamanho do bloco
                for i in 0..m {
                    if !self.noise.active() {
                        break;
                    }
                    let v = self.noise.next();
                    bus_l[i] += v;
                    bus_r[i] += v * 0.9;
                }
            }
            if self.str_res && self.resonance > 0.0 {
                self.resonate(&mut bus_l[..m], &mut bus_r[..m]);
            }
            if self.soundboard > 0.0 {
                self.board(&mut bus_l[..m], &mut bus_r[..m]);
            }
            self.post(&mut bus_l[..m], &mut bus_r[..m]);
            for i in 0..m {
                left[done + i] += bus_l[i];
                right[done + i] += bus_r[i];
                self.mudo = if bus_l[i].abs() < 1e-9 && bus_r[i].abs() < 1e-9 { self.mudo.saturating_add(1) } else { 0 };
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
                // com o loop indo até o último quadro a nota continua (dá a volta antes do fim); sem
                // isto ela morria ao chegar lá
                let fim = match s.looping {
                    Some((_, le)) if le >= s.frames => s.frames,
                    _ => s.frames - 1,
                };
                if ip >= fim || ip + TAPS > s.frames + PAD {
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
                let mut g = scale * v.rel_gain * v.loop_gain * v.extra;
                if v.atk < 1.0 {
                    g *= v.atk;
                    v.atk = (v.atk + v.atk_inc).min(1.0);
                }
                v.extra *= v.extra_mul;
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
                if v.loop_gain < 1e-4 || v.extra < 1e-3 {
                    v.active = false;
                    break;
                }
            }
        }
    }

    /// Ressonância simpática: as cordas com abafador levantado recebem o som e vibram junto.
    fn resonate(&mut self, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let mut mono = [0f32; 512];
        let mut any_in = false;
        for i in 0..n {
            mono[i] = (l[i] + r[i]) * 0.5 * RES_IN * self.resonance;
            any_in |= mono[i] != 0.0;
        }
        let pedal = self.pedal_down;
        let out_g = RES_OUT;
        // a corda da própria nota já está na amostra: a dela entra bem pouco (evita "dobrar")
        let mut sounding = [false; 128];
        for v in self.voices.iter().filter(|v| v.active && !v.is_release && !v.releasing) {
            sounding[v.key as usize & 127] = true;
        }
        for (j, s) in self.res.iter_mut().enumerate() {
            let key = 21 + j;
            let sos = self.sos_down && self.sos_keys[key];
            let open = pedal || self.keys_held[key] || sos || key >= 89;
            let lift = if self.keys_held[key] || sos || key >= 89 { 1.0 } else { self.pedal_level.max(0.05) };
            let target = if !open {
                0.0
            } else if sounding[key] {
                0.15 * lift
            } else {
                lift
            };
            if (s.gin == 0.0 && target == 0.0 || !any_in && s.gin == target) && s.level < RES_PARADA {
                // corda parada: zera o resto (abaixo de -180 dB) para ela voltar sempre do mesmo
                // estado, qualquer que tenha sido o bloco em que parou
                if !s.parada {
                    s.buf.fill(0.0);
                    s.lp = 0.0;
                    s.parada = true;
                }
                continue;
            }
            s.parada = false;
            let g = if open { s.g_open } else { s.g_closed };
            // a entrada vai até o alvo a um passo fixo por amostra (de 0 a 1 em RES_RAMPA
            // amostras): antes a rampa durava um bloco, e o som mudava com o tamanho do bloco
            let len = s.buf.len();
            let mut peak = 0f32;
            // atraso fracionário: parte inteira e fração fixas da corda (antes a fração saía de
            // w + len - atraso em f32, e o arredondamento mudava com a posição de escrita, que
            // por sua vez dependia de quantos blocos a corda tinha ficado parada)
            let di = s.len as usize;
            let fr = s.len - di as f32;
            for i in 0..n {
                s.gin += (target - s.gin).clamp(-RES_PASSO, RES_PASSO);
                // leitura com atraso fracionário (linear): entre w - di - 1 e w - di
                // (di < len: o "if" faz o papel do %)
                let ib = if s.w >= di { s.w - di } else { s.w + len - di };
                let ia = if ib == 0 { len - 1 } else { ib - 1 };
                let rd = s.buf[ia] * fr + s.buf[ib] * (1.0 - fr);
                s.lp = rd + (s.lp - rd) * RES_LP;
                let y = s.lp;
                let v = s.gin * mono[i] + g * y;
                s.buf[s.w] = if v.abs() < 1e-20 { 0.0 } else { v };
                s.w = if s.w + 1 == len { 0 } else { s.w + 1 };
                let o = y * out_g;
                l[i] += o * s.pan.0;
                r[i] += o * s.pan.1;
                peak = peak.max(y.abs());
            }
            s.level = peak;
        }
    }

    /// Tampo/caixa: quatro linhas curtas realimentadas (corpo de madeira, ~0,2 s), mistura leve.
    fn board(&mut self, l: &mut [f32], r: &mut [f32]) {
        let g = 0.72;
        let mix = self.soundboard * 0.35;
        for i in 0..l.len() {
            let x = 0.5 * (l[i] + r[i]);
            let mut o = [0f32; 4];
            for (k, line) in self.board.iter().enumerate() {
                let n = line.len();
                o[k] = line[(self.board_w + 1) % n];
            }
            // Hadamard 4x4
            let h = [o[0] + o[1] + o[2] + o[3], o[0] - o[1] + o[2] - o[3], o[0] + o[1] - o[2] - o[3], o[0] - o[1] - o[2] + o[3]];
            for k in 0..4 {
                let n = self.board[k].len();
                let v = h[k] * 0.5 * g + x * 0.5;
                self.board_lp[k] += (v - self.board_lp[k]) * 0.45;
                let y = self.board_lp[k];
                self.board[k][self.board_w % n] = if y.abs() < 1e-20 { 0.0 } else { y };
            }
            l[i] += (o[0] - o[2]) * mix;
            r[i] += (o[1] - o[3]) * mix;
            self.board_w = self.board_w.wrapping_add(1);
        }
    }

    fn post(&mut self, l: &mut [f32], r: &mut [f32]) {
        // abertura estéreo (meio/lados)
        if self.width < 0.999 {
            let w = self.width.max(0.0);
            for i in 0..l.len() {
                let m = 0.5 * (l[i] + r[i]);
                let sd = 0.5 * (l[i] - r[i]) * w;
                l[i] = m + sd;
                r[i] = m - sd;
            }
        }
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
mod tests;
