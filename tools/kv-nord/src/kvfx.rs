//! Efeitos próprios do KV Stage. Uma cadeia por seção, na ordem do Nord Stage:
//! EFFECT 1 (trem, pan, ring, wah, auto-wah, pump) → EFFECT 2 (chorus, flanger, phaser, vibe,
//! spin, ensemble) → AMP/EQ → COMP → DELAY → REVERB (algorítmico ou IR, convolução com arquivo WAV).
//!
//! Tudo desligado = o sinal passa intacto (bit a bit). Sem alocar no áudio: IRs são abertos e
//! preparados num fio próprio e entregues prontos.

use crate::fastmath::Tanh32;
use std::f32::consts::{PI, TAU};
use std::path::PathBuf;
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};

/// Capacidade dos canais com a thread de áudio: `sync_channel` reserva a fila na criação, e
/// `try_send` não aloca (o canal sem limite aloca um bloco novo a cada ~31 mensagens).
const FILA: usize = 64;
use std::sync::Mutex;

// ---------------------------------------------------------------- tipos públicos

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mod1 {
    Off,
    Tremolo,
    AutoPan,
    RingMod,
    Wah,
    AutoWah,
    Pump,
    /// vibrato do Rhodes Suitcase (pré Peterson): duas lâmpadas em oposição iluminando fotocélulas
    Lamp,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mod2 {
    Off,
    Chorus,
    Flanger,
    Phaser,
    Vibe,
    Spin,
    Ensemble,
    /// dois "pitch shifters" bem finos (+/- alguns cents), um de cada lado
    Detune,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Amp {
    Off,
    Small,
    Jc,
    Twin,
    Rotary,
    LowPass,
    HighPass,
    /// pedal de overdrive (estilo Tube Screamer), sempre a 4x
    Pedal,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reverb {
    Off,
    Booth,
    Room,
    Stage,
    Spring,
    Hall,
    Cathedral,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Color {
    Normal,
    Bright,
    Dark,
    Chorale,
}

/// Lista de arquivos de IR (WAV) encontrados; o índice 1 do parâmetro é o primeiro.
pub static IR_LIST: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

/// Procura IRs (.wav) nas pastas dadas (e subpastas, até 4 níveis), em ordem alfabética.
pub fn scan_irs(roots: &[PathBuf]) -> Vec<PathBuf> {
    fn walk(dir: &std::path::Path, depth: usize, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut items: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        items.sort_by_key(|p| p.to_string_lossy().to_lowercase());
        for p in items {
            if p.is_dir() {
                if depth < 4 {
                    walk(&p, depth + 1, out);
                }
            } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav")) {
                out.push(p);
            }
        }
    }
    let mut out = Vec::new();
    for r in roots {
        walk(r, 0, &mut out);
    }
    out.dedup();
    out.truncate(999);
    out
}

/// Pastas de IR do KV: qualquer pasta cujo nome começa com "IR" dentro de `base` (até 2 níveis).
pub fn find_ir_folders(base: &std::path::Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![(base.to_path_buf(), 0usize)];
    while let Some((d, depth)) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            let p = e.path();
            if !p.is_dir() {
                continue;
            }
            let name = e.file_name().to_string_lossy().to_uppercase();
            if name.starts_with("IR") {
                out.push(p);
            } else if depth < 2 {
                stack.push((p, depth + 1));
            }
        }
    }
    out.sort();
    out
}

// ---------------------------------------------------------------- peças básicas

#[inline]
fn flush(x: f32) -> f32 {
    if x.abs() < 1e-20 {
        0.0
    } else {
        x
    }
}

#[derive(Clone, Copy, Default)]
struct Lfo {
    phase: f32,
}
impl Lfo {
    #[inline]
    fn tick(&mut self, hz: f32, sr: f32) -> f32 {
        self.phase += hz / sr;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        self.phase
    }
}
#[inline]
fn sin1(ph: f32) -> f32 {
    crate::fastmath::sin_turns(ph)
}
#[inline]
fn tri1(ph: f32) -> f32 {
    let p = ph.rem_euclid(1.0);
    if p < 0.5 {
        4.0 * p - 1.0
    } else {
        3.0 - 4.0 * p
    }
}

/// Linha de atraso circular de `n` amostras. As 3 primeiras amostras são repetidas depois do
/// fim (`buf[n..n + 3]`), para a leitura cúbica pegar 4 vizinhas seguidas sem testar a volta.
struct Delay {
    buf: Vec<f32>,
    n: usize,
    w: usize,
}
impl Delay {
    fn new(n: usize) -> Self {
        let n = n.max(4);
        Self { buf: vec![0.0; n + 3], n, w: 0 }
    }
    #[inline]
    fn push(&mut self, x: f32) {
        self.buf[self.w] = x;
        if self.w < 3 {
            self.buf[self.n + self.w] = x;
        }
        self.w += 1;
        if self.w == self.n {
            self.w = 0;
        }
    }
    /// `d` em amostras (0 = a última escrita), interpolação cúbica.
    #[inline]
    fn read(&self, d: f32) -> f32 {
        let n = self.n;
        let d = d.clamp(1.0, (n - 3) as f32);
        let pos = self.w as f32 - 1.0 - d + n as f32;
        // pos fica em [2, 2n): a parte inteira é o próprio cast (sem chamar floor(), que no
        // x86-64 básico é uma função da libm) e o índice inicial (i-1) volta para [0, n) com uma
        // subtração. As 4 vizinhas ficam seguidas no buffer (cópia do começo depois do fim).
        // Mesmo resultado de antes, bit a bit.
        // (via i32: a conversão de f32 para usize custa ~5x mais no x86-64)
        let i = pos as i32 as usize;
        let t = pos - i as f32;
        let mut j = i - 1;
        if j >= n {
            j -= n;
        }
        let [y0, y1, y2, y3] = *<&[f32; 4]>::try_from(&self.buf[j..j + 4]).unwrap();
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * t + c2) * t + c1) * t + y1
    }
    /// Leitura cúbica num atraso fixo já repartido por `fixed()`: o mesmo cálculo de `read` sem
    /// o clamp e a conversão de float por amostra (a fração pode diferir de `read` no último bit).
    #[inline]
    fn read_fixed(&self, (off, t): (usize, f32)) -> f32 {
        let n = self.n;
        let mut j = self.w + off;
        if j >= n {
            j -= n;
        }
        let [y0, y1, y2, y3] = *<&[f32; 4]>::try_from(&self.buf[j..j + 4]).unwrap();
        let c1 = 0.5 * (y2 - y0);
        let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
        let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
        ((c3 * t + c2) * t + c1) * t + y1
    }
    /// Reparte um atraso fixo `d` (amostras) para `read_fixed`: (deslocamento do índice, fração).
    fn fixed(&self, d: f32) -> (usize, f32) {
        let n = self.n;
        let d = d.clamp(1.0, (n - 3) as f32);
        let di = d as usize;
        let df = d - di as f32;
        // pos = w - 1 - d + n; o índice da 1ª vizinha é floor(pos) - 1
        if df > 0.0 {
            (n - 3 - di, 1.0 - df)
        } else {
            (n - 2 - di, 0.0)
        }
    }
    #[inline]
    fn tap(&self, d: usize) -> f32 {
        let n = self.n;
        let j = self.w + n - 1 - d.min(n - 1);
        self.buf[if j >= n { j - n } else { j }]
    }
    fn clear(&mut self) {
        self.buf.fill(0.0);
    }
}

#[derive(Clone, Copy, Default)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}
impl Biquad {
    fn flat() -> Self {
        Self { b0: 1.0, ..Default::default() }
    }
    fn set(&mut self, b: [f64; 3], a: [f64; 3]) {
        self.b0 = (b[0] / a[0]) as f32;
        self.b1 = (b[1] / a[0]) as f32;
        self.b2 = (b[2] / a[0]) as f32;
        self.a1 = (a[1] / a[0]) as f32;
        self.a2 = (a[2] / a[0]) as f32;
    }
    fn lp(sr: f32, f: f32, q: f32) -> Self {
        let mut s = Self::flat();
        let w = 2.0 * std::f64::consts::PI * f64::from(f.min(sr * 0.45)) / f64::from(sr);
        let al = w.sin() / (2.0 * f64::from(q));
        let c = w.cos();
        s.set([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]);
        s
    }
    fn hp(sr: f32, f: f32, q: f32) -> Self {
        let mut s = Self::flat();
        let w = 2.0 * std::f64::consts::PI * f64::from(f.min(sr * 0.45)) / f64::from(sr);
        let al = w.sin() / (2.0 * f64::from(q));
        let c = w.cos();
        s.set([(1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]);
        s
    }
    fn peak(sr: f32, f: f32, db: f32, q: f32) -> Self {
        let mut s = Self::flat();
        let a = 10f64.powf(f64::from(db) / 40.0);
        let w = 2.0 * std::f64::consts::PI * f64::from(f.min(sr * 0.45)) / f64::from(sr);
        let al = w.sin() / (2.0 * f64::from(q));
        let c = w.cos();
        s.set([1.0 + al * a, -2.0 * c, 1.0 - al * a], [1.0 + al / a, -2.0 * c, 1.0 - al / a]);
        s
    }
    fn shelf(sr: f32, f: f32, db: f32, high: bool) -> Self {
        let mut s = Self::flat();
        let a = 10f64.powf(f64::from(db) / 40.0);
        let w = 2.0 * std::f64::consts::PI * f64::from(f.min(sr * 0.45)) / f64::from(sr);
        let c = w.cos();
        let al = w.sin() / 2.0 * std::f64::consts::SQRT_2;
        let sa = 2.0 * a.sqrt() * al;
        if high {
            s.set(
                [a * ((a + 1.0) + (a - 1.0) * c + sa), -2.0 * a * ((a - 1.0) + (a + 1.0) * c), a * ((a + 1.0) + (a - 1.0) * c - sa)],
                [(a + 1.0) - (a - 1.0) * c + sa, 2.0 * ((a - 1.0) - (a + 1.0) * c), (a + 1.0) - (a - 1.0) * c - sa],
            );
        } else {
            s.set(
                [a * ((a + 1.0) - (a - 1.0) * c + sa), 2.0 * a * ((a - 1.0) - (a + 1.0) * c), a * ((a + 1.0) - (a - 1.0) * c - sa)],
                [(a + 1.0) + (a - 1.0) * c + sa, -2.0 * ((a - 1.0) + (a + 1.0) * c), (a + 1.0) + (a - 1.0) * c - sa],
            );
        }
        s
    }
    /// troca os coeficientes mantendo o estado (sem estalo)
    fn retune(&mut self, o: Biquad) {
        self.b0 = o.b0;
        self.b1 = o.b1;
        self.b2 = o.b2;
        self.a1 = o.a1;
        self.a2 = o.a2;
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = flush(self.b1 * x - self.a1 * y + self.z2);
        self.z2 = flush(self.b2 * x - self.a2 * y);
        y
    }
}

/// Filtro de estado variável (Simper), bom para varrer a frequência a cada amostra.
#[derive(Clone, Copy, Default)]
struct Svf {
    ic1: f32,
    ic2: f32,
}
impl Svf {
    /// devolve (passa-baixas, passa-banda, passa-altas)
    #[inline]
    fn run(&mut self, x: f32, f: f32, q: f32, sr: f32) -> (f32, f32, f32) {
        let g = (PI * f.clamp(10.0, sr * 0.45) / sr).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + a2 * self.ic1 + a3 * v3;
        self.ic1 = flush(2.0 * v1 - self.ic1);
        self.ic2 = flush(2.0 * v2 - self.ic2);
        (v2, v1, x - k * v1 - v2)
    }
}

#[derive(Clone, Copy, Default)]
struct OnePole {
    y: f32,
}
impl OnePole {
    #[inline]
    fn lp(&mut self, x: f32, a: f32) -> f32 {
        self.y = flush(x + (self.y - x) * a);
        self.y
    }
}
fn pole(sr: f32, hz: f32) -> f32 {
    (-TAU * hz / sr).exp()
}

/// passa-tudo de 1ª ordem (phaser, vibe, mola)
#[derive(Clone, Copy, Default)]
struct Ap1 {
    x1: f32,
    y1: f32,
}
impl Ap1 {
    #[inline]
    fn run(&mut self, x: f32, a: f32) -> f32 {
        let y = a * x + self.x1 - a * self.y1;
        self.x1 = x;
        self.y1 = flush(y);
        y
    }
}
#[inline]
fn ap_coef(f: f32, sr: f32) -> f32 {
    let t = (PI * f.clamp(5.0, sr * 0.45) / sr).tan();
    (t - 1.0) / (t + 1.0)
}

// ---------------------------------------------------------------- EFFECT 1

struct Effect1 {
    lfo: Lfo,
    ring: Lfo,
    svf: [Svf; 2],
    env: f32,
    pos: f32,
    /// temperatura do filamento de cada lâmpada (0..1)
    lamp_t: [f32; 2],
    /// condutância de cada fotocélula (0..1)
    ldr: [f32; 2],
    /// coeficientes que só dependem da taxa (antes um exp() por amostra cada)
    k: E1Consts,
}
#[derive(Clone, Copy)]
struct E1Consts {
    env_up: f32,
    env_down: f32,
    wah_glide: f32,
    heat: f32,
    cool: f32,
    on: f32,
    off: f32,
}
impl E1Consts {
    fn new(sr: f32) -> Self {
        Self {
            env_up: 1.0 - pole(sr, 300.0),
            env_down: 1.0 - pole(sr, 6.0),
            wah_glide: 1.0 - pole(sr, 40.0),
            heat: 1.0 - pole(sr, 1.0 / (TAU * 0.012)),
            cool: 1.0 - pole(sr, 1.0 / (TAU * 0.040)),
            on: 1.0 - pole(sr, 1.0 / (TAU * 0.006)),
            off: 1.0 - pole(sr, 1.0 / (TAU * 0.035)),
        }
    }
}
impl Effect1 {
    fn new(sr: f32) -> Self {
        Self { lfo: Lfo::default(), ring: Lfo::default(), svf: [Svf::default(); 2], env: 0.0, pos: 0.0, lamp_t: [0.5; 2], ldr: [0.5; 2], k: E1Consts::new(sr) }
    }
    #[inline]
    fn run(&mut self, t: Mod1, x: [f32; 2], rate: f32, amt: f32, bpm: f32, sr: f32) -> [f32; 2] {
        match t {
            Mod1::Off => x,
            Mod1::Tremolo => {
                let p = self.lfo.tick(rate, sr);
                // forma do trem do Rhodes: senoide um pouco "achatada" no alto
                let s = 0.5 + 0.5 * sin1(p);
                let g = 1.0 - amt * (1.0 - s * s * (3.0 - 2.0 * s));
                [x[0] * g, x[1] * g]
            }
            Mod1::AutoPan => {
                let p = self.lfo.tick(rate, sr);
                let pan = amt * sin1(p);
                let a = (pan + 1.0) * PI / 4.0;
                let (gl, gr) = (a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2);
                [x[0] * gl, x[1] * gr]
            }
            Mod1::RingMod => {
                // RATE escolhe a portadora (40 Hz .. 2,5 kHz), AMOUNT a mistura
                let norm = ((rate / 0.05).ln() / (240f32).ln()).clamp(0.0, 1.0);
                let f = 40.0 * 64f32.powf(norm);
                let c = sin1(self.ring.tick(f, sr));
                [x[0] * (1.0 - amt) + x[0] * c * amt, x[1] * (1.0 - amt) + x[1] * c * amt]
            }
            Mod1::Wah | Mod1::AutoWah => {
                let target = if t == Mod1::Wah {
                    amt
                } else {
                    let lvl = x[0].abs().max(x[1].abs());
                    let k = if lvl > self.env { self.k.env_up } else { self.k.env_down };
                    self.env += (lvl - self.env) * k;
                    (self.env * (2.0 + 30.0 * amt)).min(1.0)
                };
                self.pos += (target - self.pos) * self.k.wah_glide;
                let f = 380.0 * (2300.0f32 / 380.0).powf(self.pos);
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let (_, bp, _) = self.svf[c].run(x[c], f, 5.0, sr);
                    out[c] = bp * 1.9 + x[c] * 0.15;
                }
                out
            }
            Mod1::Lamp => {
                // Peterson: o oscilador acende uma lâmpada em cada meio ciclo; o filamento
                // aquece rápido e esfria devagar, a luz cresce ~ T³, e a fotocélula (LDR)
                // clareia rápido e "lembra" o escuro devagar. Resultado: tremolo macio,
                // lados opostos ("olho de gato") e perde profundidade acima de ~10 Hz.
                let p = self.lfo.tick(rate, sr);
                let s = sin1(p);
                let drive = [0.5 + 0.5 * s, 0.5 - 0.5 * s];
                let E1Consts { heat: k_heat, cool: k_cool, on: k_on, off: k_off, .. } = self.k;
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let target = drive[c] * drive[c];
                    let k = if target > self.lamp_t[c] { k_heat } else { k_cool };
                    self.lamp_t[c] += (target - self.lamp_t[c]) * k;
                    let light = self.lamp_t[c].clamp(0.0, 1.0).powf(1.5);
                    let k = if light > self.ldr[c] { k_on } else { k_off };
                    self.ldr[c] += (light - self.ldr[c]) * k;
                    // compensação: a fotocélula só atenua; o volume médio fica igual ao seco
                    let g = (1.0 - amt * (1.0 - self.ldr[c])) / (1.0 - 0.45 * amt);
                    out[c] = x[c] * g;
                }
                out
            }
            Mod1::Pump => {
                // "sidechain" no tempo: abaixa no começo de cada tempo e volta
                let p = self.lfo.tick(bpm.max(20.0) / 60.0, sr);
                let rec = (p * 3.2).min(1.0);
                let g = 1.0 - amt * (1.0 - rec * rec * (3.0 - 2.0 * rec));
                [x[0] * g, x[1] * g]
            }
        }
    }
}

// ---------------------------------------------------------------- EFFECT 2

struct Effect2 {
    d: [Delay; 2],
    lfo: Lfo,
    lfo2: Lfo,
    ap: [[Ap1; 6]; 2],
    fb: [f32; 2],
    tone: [OnePole; 2],
    // spin
    horn: Lfo,
    drum: Lfo,
    speed: f32,
    xover: [Biquad; 4],
    det_ph: [f32; 2],
    /// 1 - pole(9 kHz) do chorus e 1 - pole(0,7 Hz) da inércia do spin (fixos pela taxa)
    k_chorus: f32,
    k_spin: f32,
    /// razões de afinação do detune para o AMOUNT atual (recalculadas só quando ele muda)
    det_amt: f32,
    det_r: [f32; 2],
}
impl Effect2 {
    fn new(sr: f32) -> Self {
        let n = (sr * 0.06) as usize;
        Self {
            d: [Delay::new(n), Delay::new(n)],
            lfo: Lfo::default(),
            lfo2: Lfo { phase: 0.37 },
            ap: [[Ap1::default(); 6]; 2],
            fb: [0.0; 2],
            tone: [OnePole::default(); 2],
            horn: Lfo::default(),
            drum: Lfo { phase: 0.25 },
            speed: 0.8,
            xover: [Biquad::lp(sr, 800.0, 0.707), Biquad::lp(sr, 800.0, 0.707), Biquad::hp(sr, 800.0, 0.707), Biquad::hp(sr, 800.0, 0.707)],
            det_ph: [0.0, 0.5],
            k_chorus: 1.0 - pole(sr, 9000.0),
            k_spin: 1.0 - pole(sr, 0.7),
            det_amt: f32::NAN,
            det_r: [1.0; 2],
        }
    }
    fn clear(&mut self) {
        self.d[0].clear();
        self.d[1].clear();
        self.fb = [0.0; 2];
    }
    #[inline]
    fn run(&mut self, t: Mod2, x: [f32; 2], rate: f32, amt: f32, sr: f32) -> [f32; 2] {
        let ms = sr / 1000.0;
        match t {
            Mod2::Off => x,
            Mod2::Chorus => {
                // BBD de dois lados: atraso ~7 ms, profundidade pelo AMOUNT
                let p = self.lfo.tick(rate, sr);
                let depth = (0.6 + 3.0 * amt) * ms;
                let center = 7.0 * ms;
                let a = self.k_chorus;
                self.d[0].push(x[0]);
                self.d[1].push(x[1]);
                let wl = self.tone[0].lp(self.d[0].read(center + depth * sin1(p)), 1.0 - a);
                let wr = self.tone[1].lp(self.d[1].read(center + depth * sin1(p + 0.25)), 1.0 - a);
                let (dg, wg) = (0.78, 0.62);
                [x[0] * dg + wl * wg, x[1] * dg + wr * wg]
            }
            Mod2::Flanger => {
                let p = self.lfo.tick(rate, sr);
                let fbk = 0.25 + 0.6 * amt;
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let m = 0.5 + 0.5 * tri1(p + c as f32 * 0.25);
                    let d = (0.25 + 4.0 * m * m) * ms;
                    let w = self.d[c].read(d);
                    self.d[c].push(x[c] + (w * fbk).ftanh() * 0.98);
                    out[c] = (x[c] + w) * 0.6;
                }
                out
            }
            Mod2::Phaser => {
                let p = self.lfo.tick(rate, sr);
                let fbk = 0.15 + 0.6 * amt;
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let m = 0.5 + 0.5 * sin1(p + c as f32 * 0.25);
                    let f = 180.0 * (2600.0f32 / 180.0).powf(m);
                    let a = ap_coef(f, sr);
                    let mut y = x[c] + self.fb[c] * fbk;
                    for s in self.ap[c].iter_mut().take(4) {
                        y = s.run(y, a);
                    }
                    self.fb[c] = flush(y);
                    out[c] = (x[c] + y) * 0.62;
                }
                out
            }
            Mod2::Vibe => {
                // Uni-Vibe: 4 estágios desiguais, lâmpada com resposta assimétrica, um pouco de pulsação
                let p = self.lfo.tick(rate, sr);
                let lamp = {
                    let s = 0.5 + 0.5 * sin1(p);
                    s.powf(1.8)
                };
                let base = 120.0 * (12.0f32).powf(lamp);
                const RATIO: [f32; 4] = [1.0, 1.9, 3.3, 5.7];
                // os dois lados usam a mesma lâmpada: coeficientes calculados uma vez
                let a = RATIO.map(|r| ap_coef(base * r, sr));
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let mut y = x[c];
                    for (k, s) in self.ap[c].iter_mut().take(4).enumerate() {
                        y = s.run(y, a[k]);
                    }
                    let throb = 1.0 - 0.12 * amt * lamp;
                    out[c] = (x[c] * (1.0 - 0.5 * amt) + y * (0.5 * amt + 0.25)) * throb;
                }
                out
            }
            Mod2::Spin => {
                // alto-falante giratório: corneta (agudos, Doppler + volume) e tambor (graves)
                self.speed += (rate - self.speed) * self.k_spin;
                let ph = self.horn.tick(self.speed, sr);
                let pd = self.drum.tick(self.speed * 0.86, sr);
                let mono = 0.5 * (x[0] + x[1]);
                let lo0 = self.xover[0].run(mono);
                let lo = self.xover[1].run(lo0);
                let hi0 = self.xover[2].run(mono);
                let hi = self.xover[3].run(hi0);
                self.d[0].push(hi);
                let depth = (0.05 + 0.3 * amt) * ms;
                let hl = self.d[0].read(1.2 * ms + depth * sin1(ph));
                let hr = self.d[0].read(1.2 * ms + depth * sin1(ph + 0.25));
                let am = 0.35 + 0.35 * amt;
                let hgl = 1.0 - am * (0.5 + 0.5 * sin1(ph + 0.25));
                let hgr = 1.0 - am * (0.5 + 0.5 * sin1(ph + 0.5));
                let dgl = 1.0 - 0.3 * am * (0.5 + 0.5 * sin1(pd + 0.25));
                let dgr = 1.0 - 0.3 * am * (0.5 + 0.5 * sin1(pd + 0.5));
                [hl * hgl * 1.3 + lo * dgl, hr * hgr * 1.3 + lo * dgr]
            }
            Mod2::Detune => {
                // AMOUNT: 3 a 25 cents para cima à esquerda e para baixo à direita
                let cents = 3.0 + 22.0 * amt;
                let win = 0.03 * sr;
                if self.det_amt != amt {
                    self.det_amt = amt;
                    self.det_r = [2f32.powf(cents / 1200.0), 2f32.powf(-cents / 1200.0)];
                }
                let mut out = [0.0; 2];
                for c in 0..2 {
                    self.d[c].push(x[c]);
                    let r = self.det_r[c];
                    self.det_ph[c] = (self.det_ph[c] + (1.0 - r) / win).rem_euclid(1.0);
                    let mut w = 0.0;
                    for k in 0..2 {
                        let p = (self.det_ph[c] + 0.5 * k as f32).fract();
                        let g = (PI * p).sin();
                        w += self.d[c].read(2.0 + p * win) * g * g;
                    }
                    out[c] = x[c] * 0.75 + w * 0.6;
                }
                out
            }
            Mod2::Ensemble => {
                // três vozes (lenta + rápida) a 120°, como os ensembles de cordas
                let p1 = self.lfo.tick(rate.max(0.05) * 0.8, sr);
                let p2 = self.lfo2.tick(6.1, sr);
                let center = 9.0 * ms;
                let ds = (1.2 + 2.0 * amt) * ms;
                let df = 0.25 * ms;
                self.d[0].push(x[0]);
                self.d[1].push(x[1]);
                let mut wl = 0.0;
                let mut wr = 0.0;
                for k in 0..3 {
                    let o = k as f32 / 3.0;
                    let d = center + ds * sin1(p1 + o) + df * sin1(p2 + o);
                    let d2 = center + ds * sin1(p1 + o + 0.5) + df * sin1(p2 + o + 0.5);
                    wl += self.d[0].read(d);
                    wr += self.d[1].read(d2);
                }
                let mix = 0.35 + 0.4 * amt;
                [x[0] * (1.0 - mix * 0.6) + wl * mix * 0.45, x[1] * (1.0 - mix * 0.6) + wr * mix * 0.45]
            }
        }
    }
}

// ---------------------------------------------------------------- AMP / EQ

/// Pedal de overdrive no estilo do Tube Screamer (TS808): o som limpo passa inteiro e soma o
/// caminho de corte (passa-altas de 720 Hz, ganho do DRIVE, passa-baixas do capacitor de 51 pF
/// na realimentação e o par de diodos). Por isso os graves continuam limpos e o meio "estufa".
/// Depois vem o TONE (passa-baixas) e o nível. O corte roda a 4x (sem serrilhado).
#[derive(Clone, Copy, Default)]
struct Pedal {
    up: crate::oversample::Up4x2,
    down: crate::oversample::Down4x2,
    /// [canal]: passa-altas do caminho de corte (estado do passa-baixas complementar),
    /// passa-baixas da realimentação e do TONE
    hp: [f32; 2],
    fb: [f32; 2],
    tone: [f32; 2],
    a_hp: f32,
    a_fb: f32,
    a_tone: f32,
    gain: f32,
    level: f32,
    /// ADAA de 1ª ordem: entrada anterior do diodo e a integral nela
    z1: [f64; 2],
    f1: [f64; 2],
}
#[inline]
fn asinh64(z: f64) -> f64 {
    let a = z.abs();
    (a + (a * a + 1.0).sqrt()).ln().copysign(z)
}
/// integral de asinh: z·asinh(z) - √(z²+1) + 1 (zero em 0, para o estado começar em zero)
#[inline]
fn asinh_int(z: f64) -> f64 {
    z * asinh64(z) - (z * z + 1.0).sqrt() + 1.0
}
/// joelho dos diodos (escala do sinal interno)
const PEDAL_KNEE: f32 = 0.3;
/// desvio dos diodos (pares leves, como diodos que não casam perfeito)
const PEDAL_BIAS: f32 = 0.06;
impl Pedal {
    fn configure(&mut self, drive: f32, sr: f32) {
        let sr4 = sr * 4.0;
        let pole4 = |hz: f32| (-TAU * hz / sr4).exp();
        // potenciômetro de 500k com curva log; 51k fixo e 4,7k ao terra
        let rd = 51e3 + 500e3 * drive * drive;
        self.gain = 1.0 + rd / 4.7e3;
        self.a_hp = pole4(720.0);
        self.a_fb = pole4((1.0 / (TAU * rd * 51e-12)).min(sr4 * 0.45));
        self.a_tone = pole4(3200.0);
        // nível parecido com qualquer DRIVE
        self.level = 0.6 * self.gain.powf(-0.24);
    }
    #[inline]
    fn run(&mut self, x: [f32; 2]) -> [f32; 2] {
        let u = self.up.run(x);
        let ab = asinh64(f64::from(PEDAL_BIAS)) as f32;
        let mut o = [[0.0f32; 2]; 4];
        for (k, p) in u.iter().enumerate() {
            for c in 0..2 {
                let v = p[c];
                self.hp[c] = flush(v + (self.hp[c] - v) * self.a_hp);
                let h = (v - self.hp[c]) * self.gain;
                self.fb[c] = flush(h + (self.fb[c] - h) * self.a_fb);
                // diodos na realimentação do amp-op: a tensão cresce como o log da corrente
                // (asinh), um corte mais macio que tanh. Com até 41 dB de ganho a curva ainda é
                // íngreme no zero: a 4x serrilhava a -50 dB com notas agudas; com ADAA de 1ª ordem
                // (média da curva entre duas amostras, pela integral, em f64) fica perto de -80 dB
                let z = f64::from(self.fb[c] / PEDAL_KNEE + PEDAL_BIAS);
                let fz = asinh_int(z);
                let dz = z - self.z1[c];
                let a = if dz.abs() > 1e-6 { (fz - self.f1[c]) / dz } else { asinh64(0.5 * (z + self.z1[c])) };
                self.z1[c] = z;
                self.f1[c] = fz;
                let d = PEDAL_KNEE * (a as f32 - ab);
                let y = v + d;
                self.tone[c] = flush(y + (self.tone[c] - y) * self.a_tone);
                o[k][c] = self.tone[c] * self.level;
            }
        }
        self.down.run(o)
    }
}

struct AmpEq {
    pre: [Biquad; 2],
    cab: [[Biquad; 3]; 2],
    eq: [[Biquad; 3]; 2],
    filt: [Svf; 2],
    gain: f32,
    comp: f32,
    asym: f32,
    /// tanh(asym·0,3) em f64, para a curva da válvula
    tb_asym: f64,
    filt_f: f32,
    /// saturação da válvula sempre sobreamostrada 4x (sem serrilhado nas notas agudas, com
    /// qualquer SOBREAMOSTRAGEM: custa pouco, uma por cadeia)
    /// (os dois canais juntos, 0.18.7)
    os: crate::oversample::Os4x2,
    pedal: Pedal,
}
impl AmpEq {
    fn new() -> Self {
        crate::oversample::warm_up();
        Self {
            pre: [Biquad::flat(); 2],
            cab: [[Biquad::flat(); 3]; 2],
            eq: [[Biquad::flat(); 3]; 2],
            filt: [Svf::default(); 2],
            gain: 1.0,
            comp: 1.0,
            asym: 0.0,
            tb_asym: 0.0,
            filt_f: 20000.0,
            os: crate::oversample::Os4x2::default(),
            pedal: Pedal::default(),
        }
    }
    fn configure(&mut self, t: Amp, drive: f32, bass: f32, mid: f32, mid_f: f32, treble: f32, sr: f32) {
        let eq = [Biquad::shelf(sr, 120.0, bass, false), Biquad::peak(sr, mid_f, mid, 0.9), Biquad::shelf(sr, 4500.0, treble, true)];
        let (cab, gain_db, asym, pre) = match t {
            Amp::Small => ([Biquad::hp(sr, 90.0, 0.7), Biquad::peak(sr, 1200.0, 3.0, 0.8), Biquad::lp(sr, 4800.0, 0.8)], 32.0, 0.25, Biquad::hp(sr, 60.0, 0.7)),
            Amp::Jc => ([Biquad::hp(sr, 70.0, 0.7), Biquad::peak(sr, 3000.0, 2.0, 0.7), Biquad::lp(sr, 7500.0, 0.7)], 18.0, 0.0, Biquad::flat()),
            Amp::Twin => ([Biquad::hp(sr, 60.0, 0.7), Biquad::peak(sr, 500.0, -3.0, 0.8), Biquad::lp(sr, 6500.0, 0.7)], 26.0, 0.1, Biquad::shelf(sr, 2500.0, 2.0, true)),
            Amp::Rotary => ([Biquad::hp(sr, 100.0, 0.7), Biquad::peak(sr, 900.0, 2.5, 0.9), Biquad::lp(sr, 5500.0, 0.75)], 30.0, 0.35, Biquad::flat()),
            _ => ([Biquad::flat(); 3], 0.0, 0.0, Biquad::flat()),
        };
        for c in 0..2 {
            for k in 0..3 {
                self.eq[c][k].retune(eq[k]);
                self.cab[c][k].retune(cab[k]);
            }
            self.pre[c].retune(pre);
        }
        self.gain = 10f32.powf(drive * gain_db / 20.0);
        // nível parecido com qualquer DRIVE
        self.comp = 1.0 / self.gain.powf(0.75);
        self.asym = asym;
        self.tb_asym = crate::fastmath::tanh64(f64::from(asym * 0.3));
        self.filt_f = match t {
            Amp::LowPass => 20000.0 * (0.008f32).powf(drive),
            Amp::HighPass => 20.0 * (400.0f32).powf(drive),
            _ => 20000.0,
        };
        if t == Amp::Pedal {
            self.pedal.configure(drive, sr);
        }
    }
    #[inline]
    fn run(&mut self, t: Amp, x: [f32; 2], sr: f32) -> [f32; 2] {
        let mut out = x;
        match t {
            Amp::LowPass => {
                for c in 0..2 {
                    out[c] = self.filt[c].run(out[c], self.filt_f, 0.9, sr).0;
                }
            }
            Amp::HighPass => {
                for c in 0..2 {
                    out[c] = self.filt[c].run(out[c], self.filt_f, 0.9, sr).2;
                }
            }
            Amp::Off => {}
            Amp::Pedal => out = self.pedal.run(out),
            _ => {
                for c in 0..2 {
                    out[c] = self.pre[c].run(out[c]) * self.gain;
                }
                // válvula: curva assimétrica suave (gera pares), sem degrau; os dois canais
                // juntos a 4x, com a mesma conta de antes em cada um
                let a = self.asym;
                let tb = self.tb_asym;
                let s = self.os.run(out, |u| crate::fastmath::tanh_offset(u, a * 0.3, tb));
                for c in 0..2 {
                    let mut y = s[c] * self.comp * (1.0 + 0.25 * a);
                    for f in self.cab[c].iter_mut() {
                        y = f.run(y);
                    }
                    out[c] = y;
                }
            }
        }
        for c in 0..2 {
            let mut y = out[c];
            for f in self.eq[c].iter_mut() {
                y = f.run(y);
            }
            out[c] = y;
        }
        out
    }
}

// ---------------------------------------------------------------- COMP

struct Comp {
    env_db: f32,
    gain_db: f32,
    /// [lento, rápido] x [ataque, soltura] e o alisamento do ganho (fixos pela taxa)
    k_env: [[f32; 2]; 2],
    k_gain: f32,
}
impl Comp {
    fn new(sr: f32) -> Self {
        let k = |t: f32| 1.0 - (-1.0 / (t * sr)).exp();
        Self { env_db: -90.0, gain_db: 0.0, k_env: [[k(0.012), k(0.28)], [k(0.0008), k(0.06)]], k_gain: k(0.002) }
    }
}
impl Comp {
    #[inline]
    fn run(&mut self, x: [f32; 2], amt: f32, fast: bool, sr: f32) -> [f32; 2] {
        let thr = -8.0 - 28.0 * amt;
        let ratio = 2.0 + 6.0 * amt;
        let knee = 6.0;
        let _ = sr;
        let [k_att, k_rel] = self.k_env[fast as usize];
        let lvl = x[0].abs().max(x[1].abs()).max(1e-6);
        let db = (20.0 * std::f32::consts::LOG10_2) * crate::fastmath::log2(lvl);
        let k = if db > self.env_db { k_att } else { k_rel };
        self.env_db += (db - self.env_db) * k;
        let over = self.env_db - thr;
        let red = if over <= -knee / 2.0 {
            0.0
        } else if over >= knee / 2.0 {
            over * (1.0 - 1.0 / ratio)
        } else {
            let o = over + knee / 2.0;
            (1.0 - 1.0 / ratio) * o * o / (2.0 * knee)
        };
        let makeup = -thr * (1.0 - 1.0 / ratio) * 0.45;
        let target = makeup - red;
        self.gain_db += (target - self.gain_db) * self.k_gain;
        // 10^(dB/20) = 2^(dB·log2(10)/20)
        let g = crate::fastmath::exp2(self.gain_db * (std::f32::consts::LOG2_10 / 20.0));
        [x[0] * g, x[1] * g]
    }
}

// ---------------------------------------------------------------- DELAY

struct Echo {
    d: [Delay; 2],
    time: f32,
    lp: [OnePole; 2],
    hp: [OnePole; 2],
    /// deslize do tempo (4 Hz) e o tom da repetição (6,5 kHz / 90 Hz), fixos pela taxa
    k_time: f32,
    a_lp: f32,
    a_hp: f32,
}
impl Echo {
    fn new(sr: f32) -> Self {
        let n = (sr * 2.6) as usize;
        Self {
            d: [Delay::new(n), Delay::new(n)],
            time: 375.0,
            lp: [OnePole::default(); 2],
            hp: [OnePole::default(); 2],
            k_time: 1.0 - pole(sr, 4.0),
            a_lp: pole(sr, 6500.0),
            a_hp: pole(sr, 90.0),
        }
    }
    fn clear(&mut self) {
        self.d[0].clear();
        self.d[1].clear();
    }
    #[inline]
    fn run(&mut self, x: [f32; 2], ms: f32, fb: f32, mix: f32, pp: bool, sr: f32) -> [f32; 2] {
        // tempo muda deslizando (como fita), sem estalos
        self.time += (ms - self.time) * self.k_time;
        let d = self.time * sr / 1000.0;
        let wl = self.d[0].read(d);
        let wr = self.d[1].read(d);
        let (a_lp, a_hp) = (self.a_lp, self.a_hp);
        let tone = |c: usize, v: f32, s: &mut Self| {
            let l = s.lp[c].lp(v, a_lp);
            let h = s.hp[c].lp(l, a_hp);
            l - h
        };
        let fl = tone(0, wl, self);
        let fr = tone(1, wr, self);
        let fb = fb.min(0.98);
        if pp {
            let mono = 0.5 * (x[0] + x[1]);
            self.d[0].push((mono + fr * fb).ftanh());
            self.d[1].push((fl * fb).ftanh());
        } else {
            self.d[0].push((x[0] + fl * fb).ftanh());
            self.d[1].push((x[1] + fr * fb).ftanh());
        }
        let dg = (2.0 * (1.0 - mix)).min(1.0);
        let wg = (2.0 * mix).min(1.0);
        [x[0] * dg + wl * wg, x[1] * dg + wr * wg]
    }
}

// ---------------------------------------------------------------- REVERB algorítmico

const FDN_N: usize = 8;
const FDN_BASE: [usize; FDN_N] = [1499, 1693, 1879, 2083, 2269, 2459, 2687, 2903];
const DIFF_BASE: [usize; 4] = [142, 107, 379, 277];
const ER_TAPS: [(f32, f32, f32); 10] = [
    (4.3, 0.84, 0.62),
    (6.9, 0.71, 0.80),
    (9.8, 0.66, 0.52),
    (12.2, 0.58, 0.71),
    (15.7, 0.47, 0.49),
    (19.1, 0.44, 0.55),
    (23.8, 0.36, 0.41),
    (28.4, 0.30, 0.38),
    (33.0, 0.24, 0.29),
    (39.6, 0.19, 0.22),
];

struct Plate {
    sr: f32,
    pre: Delay,
    er: Delay,
    diff: [Delay; 4],
    lines: [Delay; FDN_N],
    damp: [OnePole; FDN_N],
    len: [f32; FDN_N],
    /// atraso das linhas sem modulação já repartido (`Delay::fixed`)
    len_fixed: [(usize, f32); FDN_N],
    g: [f32; FDN_N],
    damp_a: f32,
    mod_lfo: Lfo,
    mod_depth: f32,
    predelay: f32,
    er_scale: f32,
    er_level: f32,
    size: f32,
    out_lp: [OnePole; 2],
    out_lp_a: f32,
    out_shelf: [Biquad; 2],
    // mola
    spring: bool,
    chirp: [[Ap1; 12]; 2],
    spring_d: [Delay; 2],
    spring_lp: [OnePole; 2],
    spring_hp: [Biquad; 2],
    pub rt60: f32,
    // pré-calculados em `configure` (antes eram refeitos a cada amostra)
    er_idx: [(usize, usize); 10],
    diff_len: [usize; 4],
    spring_len: [f32; 2],
    spring_g: f32,
    spring_lp_a: f32,
}

impl Plate {
    fn new(sr: f32) -> Self {
        let k = sr / 44_100.0;
        let maxs = 1.6 * k;
        Self {
            sr,
            pre: Delay::new((sr * 0.12) as usize),
            er: Delay::new((sr * 0.12) as usize),
            diff: DIFF_BASE.map(|n| Delay::new((n as f32 * maxs) as usize + 8)),
            lines: FDN_BASE.map(|n| Delay::new((n as f32 * maxs) as usize + 64)),
            damp: [OnePole::default(); FDN_N],
            len: [0.0; FDN_N],
            len_fixed: [(0, 0.0); FDN_N],
            g: [0.0; FDN_N],
            damp_a: 0.3,
            mod_lfo: Lfo::default(),
            mod_depth: 0.0,
            predelay: 0.0,
            er_scale: 1.0,
            er_level: 0.4,
            size: 1.0,
            out_lp: [OnePole::default(); 2],
            out_lp_a: 0.0,
            out_shelf: [Biquad::flat(); 2],
            spring: false,
            chirp: [[Ap1::default(); 12]; 2],
            spring_d: [Delay::new((sr * 0.08) as usize), Delay::new((sr * 0.08) as usize)],
            spring_lp: [OnePole::default(); 2],
            spring_hp: [Biquad::hp(sr, 180.0, 0.7); 2],
            rt60: 1.0,
            er_idx: [(0, 0); 10],
            diff_len: [2; 4],
            spring_len: [0.0331 * sr, 0.0377 * sr],
            spring_g: 0.0,
            spring_lp_a: pole(sr, 4200.0),
        }
    }

    fn clear(&mut self) {
        self.pre.clear();
        self.er.clear();
        for d in self.diff.iter_mut().chain(self.lines.iter_mut()).chain(self.spring_d.iter_mut()) {
            d.clear();
        }
    }

    fn configure(&mut self, t: Reverb, color: Color) {
        // (tamanho, RT60 s, pré-atraso ms, reflexões, amortecimento dos agudos)
        let (size, rt, pre, er, damp): (f32, f32, f32, f32, f32) = match t {
            Reverb::Booth => (0.38, 0.55, 2.0, 0.55, 0.35),
            Reverb::Room => (0.55, 0.95, 6.0, 0.5, 0.40),
            Reverb::Spring => (0.6, 2.2, 0.0, 0.0, 0.5),
            Reverb::Hall => (1.05, 2.6, 22.0, 0.28, 0.45),
            Reverb::Cathedral => (1.5, 5.2, 34.0, 0.2, 0.5),
            _ => (0.8, 1.6, 12.0, 0.36, 0.38), // Stage
        };
        let damp = match color {
            Color::Bright => damp * 0.45,
            Color::Dark => (damp * 1.7).min(0.85),
            _ => damp,
        };
        self.spring = t == Reverb::Spring;
        self.size = size;
        self.rt60 = rt;
        self.damp_a = damp;
        self.predelay = pre * self.sr / 1000.0;
        self.er_scale = size.max(0.3);
        self.er_level = er;
        self.mod_depth = if color == Color::Chorale { 14.0 } else { 3.0 } * self.sr / 44_100.0;
        self.out_lp_a = if color == Color::Dark { pole(self.sr, 4200.0) } else { 0.0 };
        let sh = if color == Color::Bright { Biquad::shelf(self.sr, 5000.0, 2.5, true) } else { Biquad::flat() };
        self.out_shelf = [sh, sh];
        let k = self.sr / 44_100.0;
        for i in 0..FDN_N {
            self.len[i] = FDN_BASE[i] as f32 * size * k;
            self.len_fixed[i] = self.lines[i].fixed(self.len[i]);
            self.g[i] = 10f32.powf(-3.0 * self.len[i] / (rt * self.sr));
        }
        let ms = self.sr / 1000.0;
        for (e, &(t, _, _)) in self.er_idx.iter_mut().zip(ER_TAPS.iter()) {
            *e = ((t * self.er_scale * ms) as usize, ((t * 1.13 + 0.9) * self.er_scale * ms) as usize);
        }
        let k = self.sr / 44_100.0 * self.size.clamp(0.5, 1.4);
        for (l, &b) in self.diff_len.iter_mut().zip(DIFF_BASE.iter()) {
            *l = (b as f32 * k).max(2.0) as usize;
        }
        self.spring_g = 10f32.powf(-3.0 * self.spring_len[0] / (self.rt60 * self.sr));
    }

    #[inline]
    fn run(&mut self, x: [f32; 2]) -> [f32; 2] {
        let mono = 0.5 * (x[0] + x[1]);
        if self.spring {
            return self.run_spring(mono);
        }
        self.pre.push(mono);
        let input = if self.predelay >= 1.0 { self.pre.read(self.predelay) } else { mono };
        // reflexões iniciais
        self.er.push(input);
        let (mut el, mut er) = (0.0, 0.0);
        for (&(il, ir), &(_, gl, gr)) in self.er_idx.iter().zip(ER_TAPS.iter()) {
            el += self.er.tap(il) * gl;
            er += self.er.tap(ir) * gr;
        }
        // difusão de entrada
        let mut d = input;
        for (i, line) in self.diff.iter_mut().enumerate() {
            let len = self.diff_len[i];
            let z = line.tap(len);
            let v = d + 0.62 * z;
            line.push(v);
            d = z - 0.62 * v;
        }
        // FDN 8 linhas com Hadamard
        let ph = self.mod_lfo.tick(0.6, self.sr);
        let mut o = [0f32; FDN_N];
        for i in 0..FDN_N {
            // só 1 linha em 3 tem o atraso modulado; as outras leem num ponto fixo
            let v = if i % 3 == 0 {
                self.lines[i].read(self.len[i] + self.mod_depth * sin1(ph + i as f32 * 0.13))
            } else {
                self.lines[i].read_fixed(self.len_fixed[i])
            };
            o[i] = self.damp[i].lp(v, self.damp_a) * self.g[i];
        }
        let mut h = o;
        let mut step = 1;
        while step < FDN_N {
            for i in (0..FDN_N).step_by(step * 2) {
                for j in i..i + step {
                    let (a, b) = (h[j], h[j + step]);
                    h[j] = a + b;
                    h[j + step] = a - b;
                }
            }
            step *= 2;
        }
        let norm = 1.0 / (FDN_N as f32).sqrt();
        for i in 0..FDN_N {
            let inj = if i % 2 == 0 { d } else { -d };
            self.lines[i].push(flush(h[i] * norm + inj * 0.5));
        }
        let ll = o[0] - o[2] + o[4] + o[6] * 0.7 - o[7] * 0.4;
        let lr = o[1] + o[3] - o[5] + o[7] * 0.7 + o[6] * 0.4;
        let mut wl = ll * 0.5 + el * self.er_level;
        let mut wr = lr * 0.5 + er * self.er_level;
        if self.out_lp_a > 0.0 {
            wl = self.out_lp[0].lp(wl, self.out_lp_a);
            wr = self.out_lp[1].lp(wr, self.out_lp_a);
        }
        [self.out_shelf[0].run(wl), self.out_shelf[1].run(wr)]
    }

    #[inline]
    fn run_spring(&mut self, mono: f32) -> [f32; 2] {
        // mola: cadeia de passa-tudo forte (o "chirp") com realimentação, banda limitada
        let mut out = [0.0; 2];
        let len = self.spring_len;
        let g = self.spring_g;
        for c in 0..2 {
            let back = self.spring_d[c].read(len[c]);
            let mut y = mono + back * g;
            let a = if c == 0 { 0.62 } else { 0.58 };
            for s in self.chirp[c].iter_mut() {
                y = s.run(y, a);
            }
            let y = self.spring_lp[c].lp(y, self.spring_lp_a);
            let y = self.spring_hp[c].run(y);
            self.spring_d[c].push(flush(y.ftanh()));
            out[c] = y * 0.6;
        }
        out
    }
}

// ---------------------------------------------------------------- REVERB por IR (convolução)

const B: usize = 512;
const NFFT: usize = 2 * B;
const BINS: usize = B + 1;
/// IR mais longo aceito (segundos)
const IR_MAX_SECONDS: f32 = 6.0;

use crate::irconv::Fft;

/// Os efeitos com SIMD (o caminho normal; o `process` é a referência dos testes).
#[cfg(target_arch = "x86_64")]
#[path = "kvfx_simd.rs"]
mod simd;

/// IR pronto para tocar: espectro de cada pedaço e a memória dos blocos de entrada.
pub struct IrKernel {
    pub index: usize,
    pub seconds: f32,
    parts: usize,
    /// [pedaço][canal][bin] (re, im)
    h_re: Vec<f32>,
    h_im: Vec<f32>,
    x_re: Vec<f32>,
    x_im: Vec<f32>,
    head: usize,
    fft: Fft,
    inbuf: Vec<f32>,
    outbuf: [Vec<f32>; 2],
    fill: usize,
    work_re: Vec<f32>,
    work_im: Vec<f32>,
    acc: [Vec<f32>; 4],
}

impl IrKernel {
    /// `ch` = 1 ou 2 canais já na taxa do áudio.
    pub fn build(index: usize, ch: &[Vec<f32>], sr: f32) -> Self {
        let maxn = (IR_MAX_SECONDS * sr) as usize;
        let mut l = ch[0].clone();
        let mut r = ch.get(1).cloned().unwrap_or_else(|| ch[0].clone());
        // corta o silêncio do fim
        let thr = 1e-5 * l.iter().chain(&r).fold(0f32, |a, v| a.max(v.abs())).max(1e-9);
        let mut end = l.len().max(r.len());
        while end > 1 && l.get(end - 1).map_or(0.0, |v| v.abs()) < thr && r.get(end - 1).map_or(0.0, |v| v.abs()) < thr {
            end -= 1;
        }
        let end = end.min(maxn).max(1);
        l.resize(end, 0.0);
        r.resize(end, 0.0);
        // fade-out curto no corte e normaliza a energia (som cheio sem estourar)
        let fade = (0.05 * sr) as usize;
        if end > fade * 2 && end == maxn {
            for i in 0..fade {
                let g = 1.0 - i as f32 / fade as f32;
                l[end - fade + i] *= g;
                r[end - fade + i] *= g;
            }
        }
        let energy = (l.iter().map(|v| v * v).sum::<f32>() + r.iter().map(|v| v * v).sum::<f32>()) * 0.5;
        let norm = 0.5 / energy.sqrt().max(1e-9);
        let parts = end.div_ceil(B).max(1);
        let fft = Fft::new(NFFT);
        let mut h_re = vec![0f32; parts * 2 * BINS];
        let mut h_im = vec![0f32; parts * 2 * BINS];
        let mut re = vec![0f32; NFFT];
        let mut im = vec![0f32; NFFT];
        for p in 0..parts {
            for (c, src) in [&l, &r].into_iter().enumerate() {
                re.fill(0.0);
                im.fill(0.0);
                for i in 0..B {
                    re[i] = src.get(p * B + i).copied().unwrap_or(0.0) * norm;
                }
                fft.run(&mut re, &mut im, false);
                let o = (p * 2 + c) * BINS;
                h_re[o..o + BINS].copy_from_slice(&re[..BINS]);
                h_im[o..o + BINS].copy_from_slice(&im[..BINS]);
            }
        }
        Self {
            index,
            seconds: end as f32 / sr,
            parts,
            h_re,
            h_im,
            x_re: vec![0f32; parts * BINS],
            x_im: vec![0f32; parts * BINS],
            head: 0,
            fft,
            inbuf: vec![0f32; NFFT],
            outbuf: [vec![0f32; B], vec![0f32; B]],
            fill: 0,
            work_re: vec![0f32; NFFT],
            work_im: vec![0f32; NFFT],
            acc: [vec![0f32; BINS], vec![0f32; BINS], vec![0f32; BINS], vec![0f32; BINS]],
        }
    }

    /// Atraso do som molhado (amostras): um bloco.
    pub const LATENCY: usize = B;

    #[inline]
    fn run(&mut self, mono: f32) -> [f32; 2] {
        let out = [self.outbuf[0][self.fill], self.outbuf[1][self.fill]];
        self.inbuf[B + self.fill] = mono;
        self.fill += 1;
        if self.fill == B {
            self.fill = 0;
            self.block();
        }
        out
    }

    fn block(&mut self) {
        // entrada: [bloco anterior | bloco atual]
        self.work_re.copy_from_slice(&self.inbuf);
        self.work_im.fill(0.0);
        self.fft.run(&mut self.work_re, &mut self.work_im, false);
        self.head = (self.head + self.parts - 1) % self.parts;
        let o = self.head * BINS;
        self.x_re[o..o + BINS].copy_from_slice(&self.work_re[..BINS]);
        self.x_im[o..o + BINS].copy_from_slice(&self.work_im[..BINS]);
        let (inb_l, inb_r) = self.inbuf.split_at_mut(B);
        inb_l.copy_from_slice(inb_r);
        for a in self.acc.iter_mut() {
            a.fill(0.0);
        }
        let [ar_l, ai_l, ar_r, ai_r] = &mut self.acc;
        for p in 0..self.parts {
            let xi = ((self.head + p) % self.parts) * BINS;
            let xr = &self.x_re[xi..xi + BINS];
            let xm = &self.x_im[xi..xi + BINS];
            let hl = (p * 2) * BINS;
            let hr = (p * 2 + 1) * BINS;
            let (hlr, hli) = (&self.h_re[hl..hl + BINS], &self.h_im[hl..hl + BINS]);
            let (hrr, hri) = (&self.h_re[hr..hr + BINS], &self.h_im[hr..hr + BINS]);
            for k in 0..BINS {
                let (a, b) = (xr[k], xm[k]);
                ar_l[k] += a * hlr[k] - b * hli[k];
                ai_l[k] += a * hli[k] + b * hlr[k];
                ar_r[k] += a * hrr[k] - b * hri[k];
                ai_r[k] += a * hri[k] + b * hrr[k];
            }
        }
        // Z = YL + i·YR no espectro todo (simetria dos sinais reais)
        for k in 0..NFFT {
            let (lr, li, rr, ri) = if k < BINS {
                (ar_l[k], ai_l[k], ar_r[k], ai_r[k])
            } else {
                let m = NFFT - k;
                (ar_l[m], -ai_l[m], ar_r[m], -ai_r[m])
            };
            self.work_re[k] = lr - ri;
            self.work_im[k] = li + rr;
        }
        self.fft.run(&mut self.work_re, &mut self.work_im, true);
        let s = 1.0 / NFFT as f32;
        for i in 0..B {
            self.outbuf[0][i] = self.work_re[B + i] * s;
            self.outbuf[1][i] = self.work_im[B + i] * s;
        }
    }
}

enum Job {
    Load(usize, f32, SyncSender<Box<IrKernel>>),
    Drop(Box<IrKernel>),
}

/// Um só fio abre os IRs de reverb de todas as cadeias de efeitos (antes era um por cadeia:
/// 9 fios por motor, parados quase sempre).
fn loader() -> SyncSender<Job> {
    static L: std::sync::OnceLock<std::sync::Mutex<SyncSender<Job>>> = std::sync::OnceLock::new();
    let m = L.get_or_init(|| {
        let (tx, rx) = sync_channel::<Job>(FILA);
        std::thread::Builder::new()
            .name("kv-fx-ir".into())
            .spawn(move || {
                for job in rx {
                    match job {
                        Job::Load(i, sr, reply) => {
                            if let Ok(k) = crate::guard::tenta("kv-fx-ir", || load_ir(i, sr)) {
                                let _ = reply.send(Box::new(k));
                            }
                        }
                        Job::Drop(k) => drop(k),
                    }
                }
            })
            .expect("fio dos IRs");
        std::sync::Mutex::new(tx)
    });
    m.lock().map(|g| g.clone()).unwrap_or_else(|e| e.into_inner().clone())
}

fn load_ir(index: usize, sr: f32) -> Result<IrKernel, String> {
    let path = IR_LIST.lock().map_err(|_| "lista")?.get(index - 1).cloned().ok_or("IR não existe")?;
    let w = crate::wav::read(&path)?;
    let target = sr.round() as u32;
    // só o pedaço que o `IrKernel::build` usa: um arquivo longo não gasta tempo com o resto
    let n = (IR_MAX_SECONDS * sr) as usize;
    let chans: Vec<Vec<f32>> = w.channels.iter().take(2).map(|c| crate::wav::resample_ate(c, w.sample_rate, target, n)).collect();
    if chans.is_empty() || chans[0].is_empty() {
        return Err("IR vazio".into());
    }
    Ok(IrKernel::build(index, &chans, sr))
}

// ---------------------------------------------------------------- cadeia

pub struct KvFx {
    sr: f32,
    pub mod1: Mod1,
    pub mod1_rate: f32,
    pub mod1_amount: f32,
    pub mod2: Mod2,
    pub mod2_rate: f32,
    pub mod2_amount: f32,
    pub amp: Amp,
    pub drive: f32,
    pub bass: f32,
    pub mid: f32,
    pub mid_freq: f32,
    pub treble: f32,
    pub comp_on: bool,
    pub comp_amount: f32,
    pub comp_fast: bool,
    pub delay_on: bool,
    pub delay_ms: f32,
    pub delay_fb: f32,
    pub delay_mix: f32,
    pub delay_pp: bool,
    pub reverb: Reverb,
    pub color: Color,
    pub reverb_mix: f32,
    /// 0 = algorítmico, 1.. = arquivo de IR da lista
    ir_wanted: usize,
    ir: Option<Box<IrKernel>>,
    /// IR que a fila cheia não aceitou: volta para a fila no próximo bloco, para não ser
    /// liberado na thread de áudio.
    ir_sobra: Option<Box<IrKernel>>,
    ir_color: [Biquad; 2],
    e1: Effect1,
    e2: Effect2,
    ampeq: AmpEq,
    comp: Comp,
    echo: Echo,
    plate: Plate,
    rev_smooth: f32,
    /// 1 - pole(20 Hz): alisamento da mistura do reverb
    k_rev: f32,
    quiet: usize,
    jobs: SyncSender<Job>,
    tx_ready: SyncSender<Box<IrKernel>>,
    ready: Receiver<Box<IrKernel>>,
    amp_dirty: bool,
    rev_dirty: bool,
    /// 4 ou 8 = contas juntas em SIMD (`kvfx_simd.rs`); 0 = a referência dos testes
    pub simd: u8,
    pub simd_rapido: bool,
}

impl KvFx {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate;
        let jobs = loader();
        let (tx_ready, ready) = sync_channel::<Box<IrKernel>>(4);
        let mut f = Self {
            sr,
            mod1: Mod1::Off,
            mod1_rate: 4.0,
            mod1_amount: 0.4,
            mod2: Mod2::Off,
            mod2_rate: 0.8,
            mod2_amount: 0.35,
            amp: Amp::Off,
            drive: 0.0,
            bass: 0.0,
            mid: 0.0,
            mid_freq: 1000.0,
            treble: 0.0,
            comp_on: false,
            comp_amount: 0.5,
            comp_fast: false,
            delay_on: false,
            delay_ms: 375.0,
            delay_fb: 0.35,
            delay_mix: 0.25,
            delay_pp: false,
            reverb: Reverb::Off,
            color: Color::Normal,
            reverb_mix: 0.2,
            ir_wanted: 0,
            ir: None,
            ir_sobra: None,
            ir_color: [Biquad::flat(); 2],
            e1: Effect1::new(sr),
            e2: Effect2::new(sr),
            ampeq: AmpEq::new(),
            comp: Comp::new(sr),
            echo: Echo::new(sr),
            plate: Plate::new(sr),
            rev_smooth: 0.0,
            k_rev: 1.0 - pole(sr, 20.0),
            quiet: 0,
            jobs,
            tx_ready,
            ready,
            amp_dirty: true,
            rev_dirty: true,
            simd: 0,
            simd_rapido: false,
        };
        f.plate.configure(Reverb::Stage, Color::Normal);
        f
    }

    /// MIDI TRIG: os LFOs do EFFECT 1 e EFFECT 2 voltam ao começo (uma nota nova).
    pub fn retrigger(&mut self) {
        self.e1.lfo.phase = 0.0;
        self.e2.lfo.phase = 0.0;
        self.e2.lfo2.phase = 0.37;
    }

    /// A cadeia não tem nada para calcular (tudo desligado, ou a cauda já acabou).
    pub fn sleeping(&self) -> bool {
        let any = self.mod1 != Mod1::Off
            || self.mod2 != Mod2::Off
            || self.amp != Amp::Off
            || self.comp_on
            || self.delay_on
            || self.reverb != Reverb::Off
            || self.rev_smooth > 1e-4;
        !any || self.quiet > self.tail_frames()
    }

    /// Chame depois de mudar amp/eq.
    pub fn amp_changed(&mut self) {
        self.amp_dirty = true;
    }
    /// Chame depois de mudar tipo/cor do reverb.
    pub fn reverb_changed(&mut self) {
        self.rev_dirty = true;
    }

    /// Escolhe o IR (0 = reverb algorítmico). O arquivo é aberto fora do áudio.
    pub fn set_ir(&mut self, index: usize) {
        if index == self.ir_wanted {
            return;
        }
        self.ir_wanted = index;
        if index > 0 && self.ir.as_ref().map(|k| k.index) != Some(index) {
            if self.jobs.try_send(Job::Load(index, self.sr, self.tx_ready.clone())).is_err() {
                // fila cheia: pede de novo na próxima escolha
                self.ir_wanted = 0;
            }
        }
    }

    pub fn ir_loaded(&self) -> Option<(usize, f32)> {
        self.ir.as_ref().map(|k| (k.index, k.seconds))
    }

    /// Manda o IR para ser liberado fora do áudio; com a fila cheia, guarda para depois.
    fn solta_ir(&mut self, k: Box<IrKernel>) {
        if let Err(TrySendError::Full(Job::Drop(k))) = self.jobs.try_send(Job::Drop(k)) {
            if self.ir_sobra.is_none() {
                self.ir_sobra = Some(k);
            }
        }
    }

    fn update(&mut self) {
        if let Some(k) = self.ir_sobra.take() {
            self.solta_ir(k);
        }
        if let Ok(k) = self.ready.try_recv() {
            if k.index == self.ir_wanted {
                if let Some(old) = self.ir.replace(k) {
                    self.solta_ir(old);
                }
            } else {
                self.solta_ir(k);
            }
        }
        if self.amp_dirty {
            self.amp_dirty = false;
            self.ampeq.configure(self.amp, self.drive, self.bass, self.mid, self.mid_freq.clamp(100.0, 10000.0), self.treble, self.sr);
        }
        if self.rev_dirty {
            self.rev_dirty = false;
            let was_spring = self.plate.spring;
            if self.reverb != Reverb::Off {
                self.plate.configure(self.reverb, self.color);
            }
            if was_spring != self.plate.spring {
                self.plate.clear();
            }
            let c = match self.color {
                Color::Bright => Biquad::shelf(self.sr, 5000.0, 3.0, true),
                Color::Dark => Biquad::lp(self.sr, 5000.0, 0.6),
                _ => Biquad::flat(),
            };
            self.ir_color = [c, c];
        }
    }

    fn tail_frames(&self) -> usize {
        let mut t = 0.3f32;
        if self.delay_on {
            let fb = self.delay_fb.clamp(0.0, 0.98);
            let repeats = if fb < 1e-3 { 1.0 } else { (-80.0 / (20.0 * fb.log10())).min(200.0) };
            t = t.max(self.delay_ms / 1000.0 * (repeats + 1.0));
        }
        if self.reverb != Reverb::Off {
            t = t.max(self.plate.rt60 * 1.6 + 0.2);
            if let Some(k) = &self.ir {
                t = t.max(k.seconds + 0.1);
            }
        }
        (t * self.sr) as usize
    }

    /// Atraso que a cadeia põe no som (amostras da taxa base): a válvula do AMP roda a 4x.
    pub fn latency(&self) -> f32 {
        if self.amp != Amp::Off { crate::latcomp::lat::OS4 } else { 0.0 }
    }

    /// Processa um par de amostras.
    #[inline]
    pub fn process(&mut self, x: [f32; 2], bpm: f32) -> [f32; 2] {
        let sr = self.sr;
        let mut y = x;
        if self.mod1 != Mod1::Off {
            y = self.e1.run(self.mod1, y, self.mod1_rate, self.mod1_amount, bpm, sr);
        }
        if self.mod2 != Mod2::Off {
            y = self.e2.run(self.mod2, y, self.mod2_rate, self.mod2_amount, sr);
        }
        if self.amp != Amp::Off {
            y = self.ampeq.run(self.amp, y, sr);
        }
        if self.comp_on {
            y = self.comp.run(y, self.comp_amount, self.comp_fast, sr);
        }
        if self.delay_on {
            y = self.echo.run(y, self.delay_ms, self.delay_fb, self.delay_mix, self.delay_pp, sr);
        }
        let target = if self.reverb != Reverb::Off { self.reverb_mix } else { 0.0 };
        self.rev_smooth += (target - self.rev_smooth) * self.k_rev;
        if self.rev_smooth > 1e-4 || target > 0.0 {
            let m = self.rev_smooth;
            let wet = match (&mut self.ir, self.ir_wanted) {
                (Some(k), w) if w > 0 && k.index == w => {
                    let v = k.run(0.5 * (y[0] + y[1]));
                    [self.ir_color[0].run(v[0]), self.ir_color[1].run(v[1])]
                }
                _ => self.plate.run(y),
            };
            // seco cai pouco; molhado entra com curva suave
            let dg = 1.0 - 0.35 * m;
            let wg = 1.4 * m;
            y = [y[0] * dg + wet[0] * wg, y[1] * dg + wet[1] * wg];
        }
        y
    }

    /// Processa um bloco no lugar. Com tudo desligado não toca no sinal; depois de silêncio
    /// maior que a cauda dos efeitos, deixa de calcular.
    pub fn process_block(&mut self, l: &mut [f32], r: &mut [f32], bpm: f32) {
        self.update();
        let any = self.mod1 != Mod1::Off
            || self.mod2 != Mod2::Off
            || self.amp != Amp::Off
            || self.comp_on
            || self.delay_on
            || self.reverb != Reverb::Off
            || self.rev_smooth > 1e-4;
        if !any {
            return;
        }
        let n = l.len().min(r.len());
        // Dorme quando a entrada fica em silêncio por mais que a cauda dos efeitos e acorda na
        // primeira amostra com som. As duas coisas acontecem na amostra exata, não no fim do
        // bloco: assim o LFO e os filtros param e voltam no mesmo ponto com qualquer tamanho de
        // bloco (tarefa 148: antes o MOD 2 de uma camada com staccato mudava até -25 dB do sinal
        // entre blocos de 64 e 256).
        let tail = self.tail_frames();
        let som = |l: &[f32], r: &[f32], i: usize| l[i].abs() >= 1e-7 || r[i].abs() >= 1e-7;
        let mut i = 0;
        while i < n {
            if self.quiet > tail {
                match (i..n).find(|&j| som(l, r, j)) {
                    None => {
                        self.quiet = self.quiet.saturating_add(n - i);
                        return;
                    }
                    Some(j) => {
                        // volta depois de dormir: começa limpo
                        self.e2.clear();
                        self.echo.clear();
                        self.plate.clear();
                        self.quiet = 0;
                        i = j;
                    }
                }
            }
            let ini = i;
            let mut dorme = false;
            while i < n {
                if som(l, r, i) {
                    self.quiet = 0;
                } else {
                    self.quiet = self.quiet.saturating_add(1);
                    if self.quiet > tail {
                        dorme = true;
                        break;
                    }
                }
                i += 1;
            }
            self.trecho(&mut l[ini..i], &mut r[ini..i], bpm);
            if dorme {
                i += 1;
            }
        }
    }

    fn trecho(&mut self, l: &mut [f32], r: &mut [f32], bpm: f32) {
        if l.is_empty() {
            return;
        }
        #[cfg(target_arch = "x86_64")]
        if self.simd != 0 {
            return self.bloco_simd(l, r, bpm);
        }
        for i in 0..l.len() {
            let [a, b] = self.process([l[i], r[i]], bpm);
            l[i] = a;
            r[i] = b;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    fn noise(n: usize, seed: u32) -> Vec<f32> {
        let mut s = seed;
        (0..n)
            .map(|_| {
                s ^= s << 13;
                s ^= s >> 17;
                s ^= s << 5;
                (s as f32 / u32::MAX as f32) * 2.0 - 1.0
            })
            .collect()
    }

    fn run(fx: &mut KvFx, l: &[f32], r: &[f32]) -> (Vec<f32>, Vec<f32>) {
        let (mut a, mut b) = (l.to_vec(), r.to_vec());
        for c in (0..a.len()).step_by(256) {
            let e = (c + 256).min(a.len());
            let (x, y) = (&mut a[c..e], &mut b[c..e]);
            fx.process_block(x, y, 120.0);
        }
        (a, b)
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    /// ganho do vibrato Suitcase ao longo do tempo (entrada constante) nos dois lados
    fn lamp_gains(rate: f32, secs: f32) -> (Vec<f32>, Vec<f32>) {
        let mut fx = KvFx::new(SR);
        fx.mod1 = Mod1::Lamp;
        fx.mod1_rate = rate;
        fx.mod1_amount = 1.0;
        let n = (SR * secs) as usize;
        let x = vec![0.5f32; n];
        let (a, b) = run(&mut fx, &x, &x);
        let skip = (SR * 1.0) as usize; // deixa as lâmpadas esquentarem
        (a[skip..].iter().map(|v| v / 0.5).collect(), b[skip..].iter().map(|v| v / 0.5).collect())
    }
    fn depth(g: &[f32]) -> f32 {
        let mx = g.iter().cloned().fold(f32::MIN, f32::max);
        let mn = g.iter().cloned().fold(f32::MAX, f32::min);
        (mx - mn) / mx
    }

    #[test]
    fn lamp_vibrato_loses_depth_above_10_hz() {
        // fontes: fotocélulas são lentas; acima de ~10 Hz o efeito cai muito (uso típico 3–7 Hz)
        let d5 = depth(&lamp_gains(5.0, 3.0).0);
        let d15 = depth(&lamp_gains(15.0, 3.0).0);
        assert!(d5 > 0.5, "a 5 Hz o vibrato tem de ser fundo: {d5}");
        assert!(d15 < 0.5 * d5, "5 Hz {d5:.2} vs 15 Hz {d15:.2}");
    }

    #[test]
    fn lamp_vibrato_sides_are_opposite() {
        // "olho de gato": quando um lado sobe o outro desce
        let (l, r) = lamp_gains(4.0, 3.0);
        let ml = l.iter().sum::<f32>() / l.len() as f32;
        let mr = r.iter().sum::<f32>() / r.len() as f32;
        let cov: f32 = l.iter().zip(&r).map(|(a, b)| (a - ml) * (b - mr)).sum::<f32>();
        assert!(cov < 0.0);
    }

    #[test]
    fn lamp_vibrato_rises_faster_than_it_falls() {
        // lâmpada aquece/fotocélula clareia rápido; esfria/escurece devagar
        let (l, _) = lamp_gains(3.0, 3.0);
        let mx = l.iter().cloned().fold(f32::MIN, f32::max);
        let mn = l.iter().cloned().fold(f32::MAX, f32::min);
        let lo = mn + 0.2 * (mx - mn);
        let hi = mn + 0.8 * (mx - mn);
        // mede um ciclo: tempo subindo de lo a hi e descendo de hi a lo
        let (mut up, mut down) = (0usize, 0usize);
        for w in l.windows(2).take((SR / 3.0) as usize * 2) {
            if w[1] > w[0] && w[0] > lo && w[0] < hi { up += 1; }
            if w[1] < w[0] && w[0] > lo && w[0] < hi { down += 1; }
        }
        assert!(up < down, "subida {up} amostras, descida {down}");
    }

    #[test]
    fn all_off_is_bit_exact() {
        let mut fx = KvFx::new(SR);
        let x = noise(10_000, 3);
        let (a, b) = run(&mut fx, &x, &x);
        assert_eq!(a, x);
        assert_eq!(b, x);
    }

    #[test]
    fn every_effect_is_finite_and_sane() {
        let x: Vec<f32> = noise(48_000, 7).iter().map(|v| v * 0.3).collect();
        let in_rms = rms(&x);
        let mods1 = [Mod1::Tremolo, Mod1::AutoPan, Mod1::RingMod, Mod1::Wah, Mod1::AutoWah, Mod1::Lamp];
        let mods2 = [Mod2::Chorus, Mod2::Flanger, Mod2::Phaser, Mod2::Vibe, Mod2::Detune, Mod2::Ensemble];
        let amps = [Amp::Small, Amp::Jc, Amp::Twin, Amp::Rotary, Amp::LowPass, Amp::HighPass];
        let revs = [Reverb::Booth, Reverb::Room, Reverb::Stage, Reverb::Spring, Reverb::Hall, Reverb::Cathedral];
        for amt in [0.0, 0.5, 1.0] {
            for k in 0..6 {
                let mut fx = KvFx::new(SR);
                fx.mod1 = mods1[k];
                fx.mod1_amount = amt;
                fx.mod2 = mods2[k];
                fx.mod2_amount = amt;
                fx.amp = amps[k];
                fx.drive = amt;
                fx.bass = 6.0 * amt;
                fx.treble = -6.0 * amt;
                fx.amp_changed();
                fx.comp_on = true;
                fx.comp_amount = amt;
                fx.delay_on = true;
                fx.delay_fb = amt * 0.98;
                fx.reverb = revs[k];
                fx.reverb_mix = amt;
                fx.color = [Color::Normal, Color::Bright, Color::Dark, Color::Chorale][k % 4];
                fx.reverb_changed();
                let (a, b) = run(&mut fx, &x, &x);
                assert!(a.iter().chain(&b).all(|v| v.is_finite()), "{k} {amt}");
                let o = rms(&a).max(rms(&b));
                assert!(o < in_rms * 8.0 && o > in_rms * 0.02, "{k} {amt}: {o} vs {in_rms}");
            }
        }
    }

    #[test]
    fn delay_time_is_right() {
        let mut fx = KvFx::new(SR);
        fx.delay_on = true;
        fx.delay_ms = 250.0;
        fx.echo.time = 250.0;
        fx.delay_fb = 0.0;
        fx.delay_mix = 0.5;
        let mut x = vec![0.0; 24_000];
        x[0] = 1.0;
        let (a, _) = run(&mut fx, &x, &x);
        let (pos, _) = a[100..].iter().enumerate().fold((0, 0f32), |m, (i, v)| if v.abs() > m.1 { (i, v.abs()) } else { m });
        assert!(((pos + 100) as i64 - 12_000).abs() <= 2, "{}", pos + 100);
    }

    #[test]
    fn reverb_decays_like_its_rt60() {
        for (t, rt) in [(Reverb::Room, 0.95f32), (Reverb::Hall, 2.6)] {
            let mut fx = KvFx::new(SR);
            fx.reverb = t;
            fx.reverb_mix = 1.0;
            fx.rev_smooth = 1.0;
            fx.reverb_changed();
            let n = (SR * (rt * 1.5 + 0.5)) as usize;
            let mut x = vec![0.0; n];
            x[..2400].copy_from_slice(&noise(2400, 9));
            let (a, _) = run(&mut fx, &x, &x);
            // nível entre 0,3 s e 0,3 s + RT/3: deve cair ~20 dB
            let w = (0.05 * SR) as usize;
            let s0 = (0.3 * SR) as usize;
            let s1 = s0 + (rt / 3.0 * SR) as usize;
            let d = 20.0 * (rms(&a[s1..s1 + w]) / rms(&a[s0..s0 + w])).log10();
            assert!(d < -14.0 && d > -28.0, "{t:?}: {d} dB");
        }
    }

    #[test]
    fn convolution_matches_direct() {
        // IR curto e estéreo: compara com a convolução direta
        let ir_l: Vec<f32> = (0..1500).map(|i| ((i as f32) * 0.37).sin() * (-(i as f32) / 300.0).exp()).collect();
        let ir_r: Vec<f32> = (0..1500).map(|i| ((i as f32) * 0.21).cos() * (-(i as f32) / 250.0).exp()).collect();
        let mut k = IrKernel::build(1, &[ir_l.clone(), ir_r.clone()], SR);
        let energy = (ir_l.iter().map(|v| v * v).sum::<f32>() + ir_r.iter().map(|v| v * v).sum::<f32>()) * 0.5;
        let norm = 0.5 / energy.sqrt();
        let x = noise(4000, 5);
        let mut got = [vec![], vec![]];
        for &v in &x {
            let o = k.run(v);
            got[0].push(o[0]);
            got[1].push(o[1]);
        }
        for (c, ir) in [&ir_l, &ir_r].into_iter().enumerate() {
            for n in [600usize, 1700, 3000] {
                let mut want = 0.0f32;
                for (j, h) in ir.iter().enumerate() {
                    if n >= j {
                        want += x[n - j] * h * norm;
                    }
                }
                let g = got[c][n + IrKernel::LATENCY];
                assert!((g - want).abs() < 1e-3 * want.abs().max(1.0), "c{c} n{n}: {g} vs {want}");
            }
        }
    }

    #[test]
    fn ir_loads_from_file_in_background() {
        let dir = std::env::temp_dir().join("kv_ir_test");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("sala.wav");
        let ir: Vec<f32> = noise(22_050, 11).iter().enumerate().map(|(i, v)| v * (-(i as f32) / 4000.0).exp()).collect();
        crate::wav::write_pcm(&p, 44_100, 24, &[&ir, &ir], None).unwrap();
        *IR_LIST.lock().unwrap() = scan_irs(&[dir.clone()]);
        let idx = IR_LIST.lock().unwrap().iter().position(|q| *q == p).unwrap() + 1;
        let mut fx = KvFx::new(SR);
        fx.reverb = Reverb::Hall;
        fx.reverb_mix = 0.5;
        fx.reverb_changed();
        fx.set_ir(idx);
        let mut l = vec![0f32; 256];
        let mut r = vec![0f32; 256];
        for _ in 0..400 {
            fx.process_block(&mut l, &mut r, 120.0);
            if fx.ir_loaded().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let (i, s) = fx.ir_loaded().expect("IR carregado");
        assert_eq!(i, idx);
        assert!((s - 0.5).abs() < 0.1, "{s}");
        let x = noise(24_000, 2);
        let (a, b) = run(&mut fx, &x, &x);
        assert!(a.iter().chain(&b).all(|v| v.is_finite()));
    }

    #[test]
    fn detune_shifts_the_pitch() {
        let mut fx = KvFx::new(SR);
        fx.mod2 = Mod2::Detune;
        fx.mod2_amount = 1.0;
        let x: Vec<f32> = (0..96_000).map(|i| (TAU * 440.0 * i as f32 / SR).sin() * 0.5).collect();
        let (l, _) = run(&mut fx, &x, &x);
        let seg = &l[9600..];
        let mag = |f: f32| {
            let (mut a, mut b) = (0f32, 0f32);
            for (i, v) in seg.iter().enumerate() {
                let p = TAU * f * i as f32 / SR;
                a += v * p.sin();
                b += v * p.cos();
            }
            (a * a + b * b).sqrt()
        };
        let up = 440.0 * 2f32.powf(25.0 / 1200.0);
        assert!(mag(up) > mag(up + 15.0) * 4.0, "{} {}", mag(up), mag(up + 15.0));
    }

}

#[cfg(test)]
mod pedal_tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn run(drive: f32, hz: f32, amp: f32, n: usize) -> Vec<f32> {
        let mut a = AmpEq::new();
        a.configure(Amp::Pedal, drive, 0.0, 0.0, 1000.0, 0.0, SR);
        (0..n)
            .map(|i| {
                // fase em f64: em f32 o próprio seno de teste já teria ruído a -80 dB
                let x = amp * (std::f64::consts::TAU * f64::from(hz) * i as f64 / f64::from(SR)).sin() as f32;
                a.run(Amp::Pedal, [x, x], SR)[0]
            })
            .collect()
    }
    fn rms(v: &[f32]) -> f32 {
        (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
    }
    /// potência de cada raia (janela Blackman-Harris), de 0 a SR/2
    fn spectrum(v: &[f32]) -> Vec<f64> {
        let n = v.len();
        (0..n / 2)
            .map(|k| {
                let (mut re, mut im) = (0.0f64, 0.0f64);
                for (i, &x) in v.iter().enumerate() {
                    let t = std::f64::consts::TAU * i as f64 / n as f64;
                    let w = 0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos();
                    let ph = t * k as f64;
                    re += f64::from(x) * w * ph.cos();
                    im -= f64::from(x) * w * ph.sin();
                }
                re * re + im * im
            })
            .collect()
    }
    /// energia fora dos harmônicos de `hz` abaixo de 16 kHz (serrilhado), em dB do total
    fn alias_db(v: &[f32], hz: f32) -> f64 {
        let p = spectrum(v);
        let df = f64::from(SR) / v.len() as f64;
        let tot: f64 = p.iter().sum();
        let fora: f64 = p
            .iter()
            .enumerate()
            .filter(|&(k, _)| {
                let f = k as f64 * df;
                let h = f / f64::from(hz);
                k > 0 && f <= 16_000.0 && (h - h.round()).abs() * f64::from(hz) > 6.0 * df
            })
            .map(|(_, &x)| x)
            .sum();
        10.0 * (fora.max(1e-30) / tot).log10()
    }
    /// energia dos harmônicos 2..10 de `hz`, em dB do fundamental
    fn thd_db(v: &[f32], hz: f32) -> f64 {
        let p = spectrum(v);
        let df = f64::from(SR) / v.len() as f64;
        let raia = |h: f64| {
            let k = (h * f64::from(hz) / df).round() as usize;
            p[k.saturating_sub(4)..=(k + 4).min(p.len() - 1)].iter().sum::<f64>()
        };
        10.0 * ((2..=10).map(|h| raia(h as f64)).sum::<f64>() / raia(1.0)).log10()
    }

    #[test]
    fn pedal_mantem_o_volume_e_satura_mais_com_drive() {
        let mut thd_antes = f64::NEG_INFINITY;
        for d in [0.0, 0.5, 1.0] {
            let v = run(d, 220.0, 0.3, 24_000);
            let g = 20.0 * (rms(&v[4800..]) / (0.3 / 2f32.sqrt())).log10();
            assert!(g.abs() < 3.0, "DRIVE {d}: volume mudou {g:.1} dB");
            let thd = thd_db(&v[v.len() - 4096..], 220.0);
            assert!(thd > thd_antes + 2.0, "DRIVE {d}: distorção {thd:.1} dB não subiu");
            thd_antes = thd;
        }
    }

    #[test]
    fn pedal_sem_serrilhado_nas_notas_agudas() {
        for hz in [1000.0, 2500.0, 3700.0] {
            let v = run(1.0, hz, 0.5, 8192 + 2048);
            let a = alias_db(&v[2048..], hz);
            assert!(a < -70.0, "{hz} Hz: serrilhado {a:.1} dB");
            assert!(v.iter().all(|x| x.is_finite() && x.abs() < 2.0));
        }
    }

    #[test]
    fn pedal_tem_o_meio_estufado() {
        // sinal fraco (sem cortar): o caminho do DRIVE passa por um passa-altas de 720 Hz e soma
        // ao limpo, então o meio sobe bem mais que o grave (o "meio estufado" do pedal)
        let ganho = |hz: f32| {
            let v = run(0.5, hz, 0.002, 48_000);
            20.0 * (rms(&v[24_000..]) / (0.002 / 2f32.sqrt())).log10()
        };
        let (grave, medio) = (ganho(60.0), ganho(1000.0));
        assert!(medio > grave + 10.0, "grave {grave:.1} dB, médio {medio:.1} dB");
    }
}
