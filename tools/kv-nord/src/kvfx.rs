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

use crate::irconv::Fft;

mod filtros;
use filtros::*;
mod modulacao;
use modulacao::*;
mod amp;
use amp::*;
mod espaco;
use espaco::*;
mod ir;
pub use ir::*;

/// Os efeitos com SIMD (o caminho normal; o `process` é a referência dos testes).
#[cfg(target_arch = "x86_64")]
#[path = "kvfx_simd.rs"]
mod simd;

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
mod tests;
#[cfg(test)]
mod pedal_tests;
