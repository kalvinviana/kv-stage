//! AMP: a cadeia de amplificação depois do instrumento, no conceito do Keyscape e do Rhodes
//! Vari-Amp: PRÉ → AMPLIFICADOR (potência + alto-falante) → MICROFONE, cada bloco com mistura
//! seco/molhado. Tocar mais forte satura mais (as curvas são não lineares de verdade).
//! Os modelos são nossos, com nomes genéricos; a voz de cada um segue o comportamento
//! conhecido do equipamento que o inspirou (EQ, tipo de saturação, falante).
use crate::fastmath::Tanh32;
use crate::irconv::{IrKey, IrKind, IrSlot};
use crate::piano::Biquad;

/// Pico típico de uma nota forte neste ponto do caminho (instrumento já com o volume interno).
const FULL: f32 = 1.0;

pub const PRE_NAMES: [&str; 7] = ["Desligado", "Suitcase 79", "Suitcase 82", "Palco passivo", "Hot Rod", "Valvula 12AX7", "Transistor"];
pub const CAB_NAMES: [&str; 7] = ["Desligado", "Gabinete Suitcase", "Britanico 30W", "Americano limpo", "Duo valvulado", "Combo transistor", "PA limpo"];
pub const MIC_NAMES: [&str; 4] = ["Linha (sem mic)", "Dinamico", "Condensador", "Fita"];

#[derive(Clone, Copy, PartialEq)]
enum Sat {
    /// válvula: assimétrica (harmônicos pares), joelho suave
    Tube,
    /// transistor: simétrica (ímpares), joelho mais duro
    Transistor,
    /// quase limpa
    Clean,
}

fn sat(kind: Sat, x: f32, bias: f32) -> f32 {
    match kind {
        Sat::Tube => crate::fastmath::tanh_offset(x, bias, crate::fastmath::tanh64(f64::from(bias))),
        Sat::Transistor => {
            let y = x / (1.0 + x.abs().powf(2.5)).powf(0.4);
            y + bias * (1.0 - (2.0 * x).cosh().recip()) // um pouco de pares
        }
        Sat::Clean => x / (1.0 + 0.08 * x * x).sqrt(),
    }
}

/// Inclinação da curva no zero (ganho para sinal pequeno).
fn slope0(kind: Sat, bias: f32) -> f32 {
    match kind {
        Sat::Tube => 1.0 - bias.ftanh().powi(2),
        _ => 1.0,
    }
}

/// Máximo de filtros de um bloco (PRÉ, falante, microfone).
const MAX_EQ: usize = 8;

/// Filtros em série, estéreo. Tamanho fixo: trocar os filtros não aloca memória (roda na thread
/// de áudio) e, com a mesma quantidade de filtros, mantém o estado deles (mexer num botão não
/// estala).
struct Chain {
    f: [Biquad; MAX_EQ],
    n: usize,
}

impl Chain {
    fn empty() -> Self {
        Self { f: [Biquad::flat(); MAX_EQ], n: 0 }
    }
    /// Põe os filtros de `list`. `keep`: guarda o estado (só se a quantidade for a mesma).
    fn set(&mut self, list: &[Biquad], keep: bool) {
        let n = list.len().min(MAX_EQ);
        debug_assert!(list.len() <= MAX_EQ);
        if keep && n == self.n {
            for (a, b) in self.f.iter_mut().zip(list) {
                a.coefs_from(b);
            }
        } else {
            self.f[..n].copy_from_slice(&list[..n]);
            self.n = n;
        }
    }
    #[inline]
    fn run(&mut self, ch: usize, mut x: f32) -> f32 {
        for b in self.f[..self.n].iter_mut() {
            x = b.run(ch, x);
        }
        x
    }
}

/// Uma lista curta de filtros montada na pilha (sem alocar).
struct EqList {
    f: [Biquad; MAX_EQ],
    n: usize,
}

impl EqList {
    fn of(list: &[Biquad]) -> Self {
        let mut e = Self { f: [Biquad::flat(); MAX_EQ], n: 0 };
        for b in list.iter().take(MAX_EQ) {
            e.push(*b);
        }
        e
    }
    fn push(&mut self, b: Biquad) {
        if self.n < MAX_EQ {
            self.f[self.n] = b;
            self.n += 1;
        }
    }
    fn list(&self) -> &[Biquad] {
        &self.f[..self.n]
    }
}

#[derive(Clone, Copy)]
struct Blk {
    pre_on: bool,
    cab_on: bool,
    mic_on: bool,
    amp_drive: f32,
    amp_makeup: f32,
}

/// Tempo de cada metade da troca de modelo (sai, troca, volta), em segundos.
const SWAP_FADE: f32 = 0.010;

/// O que muda a estrutura do AMP (tipo do PRÉ, gabinete, microfone, IR): trocar qualquer um
/// passa por um cruzamento curto com o som seco, para não estalar.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Model {
    pre: u8,
    cab: u8,
    mic: u8,
    cab_ir: usize,
}

pub struct AmpSim {
    sr: f32,
    pub on: bool,
    pub pre: u8,
    pub pre_drive: f32,
    /// -1 escuro .. 1 brilhante
    pub pre_tone: f32,
    pub pre_mix: f32,
    pub cab: u8,
    /// ganho do amplificador (0 limpo .. 1 saturado)
    pub amp_gain: f32,
    pub cab_mix: f32,
    /// IR do falante: 0 = modelado (filtros), 1 = IR de fábrica do gabinete escolhido,
    /// 2.. = arquivo da lista de gabinetes (2 = o primeiro)
    pub cab_ir: usize,
    pub mic: u8,
    /// 0 centro do cone .. 1 borda/distante
    pub mic_pos: f32,
    pub mic_mix: f32,
    /// volume de saída em dB
    pub level_db: f32,
    pre_eq: Chain,
    pre_post: Chain,
    cab_eq: Chain,
    mic_eq: Chain,
    pre_kind: Sat,
    pre_gain: f32,
    pre_bias: f32,
    pre_makeup: f32,
    amp_kind: Sat,
    amp_bias: f32,
    amp_sag: f32,
    cab_makeup: f32,
    sag_env: f32,
    k_sag: f32,
    refl: Vec<[f32; 2]>,
    refl_w: usize,
    refl_d: usize,
    refl_g: f32,
    dc: [f32; 4],
    ir: IrSlot,
    /// modelo que está tocando (os filtros e curvas acima são dele)
    model: Model,
    /// o painel pediu outro modelo: sai para o som seco, troca e volta
    pending: bool,
    /// o falante usa o IR (pronto) em vez dos filtros
    ir_live: bool,
    /// quanto do som do AMP sai (0 seco .. 1 AMP), em rampa ao ligar, desligar e trocar
    wet: f32,
    wet_step: f32,
    /// ainda não tocou: ajustes valem na hora, sem rampa
    fresh: bool,
    /// simulação das ferramentas de teste: os dois canais juntos (0 = como sempre)
    pub simd: u8,
    pub simd_rapido: bool,
}

impl AmpSim {
    pub fn new(sr: f32) -> Self {
        let mut a = Self {
            sr,
            on: false,
            pre: 0,
            pre_drive: 0.3,
            pre_tone: 0.0,
            pre_mix: 1.0,
            cab: 0,
            amp_gain: 0.25,
            cab_mix: 1.0,
            cab_ir: 0,
            mic: 0,
            mic_pos: 0.3,
            mic_mix: 1.0,
            level_db: 0.0,
            pre_eq: Chain::empty(),
            pre_post: Chain::empty(),
            cab_eq: Chain::empty(),
            mic_eq: Chain::empty(),
            pre_kind: Sat::Clean,
            pre_gain: 1.0,
            pre_bias: 0.0,
            pre_makeup: 1.0,
            amp_kind: Sat::Clean,
            amp_bias: 0.0,
            amp_sag: 0.0,
            cab_makeup: 1.0,
            sag_env: 0.0,
            k_sag: 1.0 - (-1.0 / (0.12 * sr)).exp(),
            refl: vec![[0.0; 2]; (sr * 0.02) as usize + 2],
            refl_w: 0,
            refl_d: 1,
            refl_g: 0.0,
            dc: [0.0; 4],
            ir: IrSlot::new(sr),
            model: Model { pre: 0, cab: 0, mic: 0, cab_ir: 0 },
            pending: false,
            ir_live: false,
            wet: 0.0,
            wet_step: 1.0 / (SWAP_FADE * sr).max(1.0),
            fresh: true,
            simd: 0,
            simd_rapido: false,
        };
        a.rebuild(false);
        a
    }

    fn wanted_model(&self) -> Model {
        Model { pre: self.pre, cab: self.cab, mic: self.mic, cab_ir: self.cab_ir }
    }

    /// Chamar quando um ajuste muda. Botões (drive, tom, posição do mic...) valem na hora e os
    /// filtros guardam o estado; trocar de modelo espera o som sair do AMP (rampa curta).
    pub fn update(&mut self) {
        let want = self.wanted_model();
        if want == self.model {
            self.pending = false;
            self.rebuild(true);
        } else if self.fresh || self.wet <= 0.0 {
            self.rebuild(false);
        } else {
            self.pending = true;
        }
    }

    /// Recalcula filtros e curvas do modelo pedido. `keep`: mesmo modelo, guarda o estado.
    fn rebuild(&mut self, keep: bool) {
        self.model = self.wanted_model();
        self.pending = false;
        let sr = self.sr;
        let t = self.pre_tone.clamp(-1.0, 1.0);
        let d = self.pre_drive.clamp(0.0, 1.0);
        // ---------------- PRÉ ----------------
        // (tipo de saturação, ganho, viés, EQ antes, EQ depois)
        let (kind, gain, bias, eq, post): (Sat, f32, f32, EqList, EqList) = match self.model.pre {
            // Suitcase 79 (pré Peterson): transistor macio, médios na frente, agudo escuro
            1 => (
                Sat::Transistor,
                1.0 + 3.0 * d,
                0.06,
                EqList::of(&[Biquad::highpass(sr, 35.0, 0.7), Biquad::peak(sr, 800.0, 2.5, 0.7)]),
                EqList::of(&[Biquad::shelf(sr, 3000.0, -5.0 + 5.0 * t, true), Biquad::lowpass(sr, 9000.0, 0.7)]),
            ),
            // Suitcase 82: mais limpo e mais aberto
            2 => (
                Sat::Transistor,
                1.0 + 2.0 * d,
                0.03,
                EqList::of(&[Biquad::highpass(sr, 30.0, 0.7), Biquad::peak(sr, 1000.0, 1.5, 0.8)]),
                EqList::of(&[Biquad::shelf(sr, 4000.0, -2.0 + 5.0 * t, true), Biquad::lowpass(sr, 12000.0, 0.7)]),
            ),
            // palco passivo: só o controle de tom carregando o captador
            3 => (
                Sat::Clean,
                1.0 + 0.5 * d,
                0.0,
                EqList::of(&[]),
                EqList::of(&[Biquad::shelf(sr, 2500.0, -3.0 + 4.0 * t, true), Biquad::lowpass(sr, 11000.0, 0.6)]),
            ),
            // Hot Rod: mais ganho, presença e grave
            4 => (
                Sat::Transistor,
                1.0 + 8.0 * d,
                0.08,
                EqList::of(&[Biquad::highpass(sr, 40.0, 0.7), Biquad::shelf(sr, 120.0, 2.0, false)]),
                EqList::of(&[Biquad::peak(sr, 3000.0, 4.0 + 3.0 * t, 0.9), Biquad::lowpass(sr, 12000.0, 0.7)]),
            ),
            // válvula 12AX7: triodo assimétrico, um pouco de grave cortado no catodo
            5 => (
                Sat::Tube,
                1.0 + 6.0 * d,
                0.35,
                EqList::of(&[Biquad::highpass(sr, 60.0, 0.6)]),
                EqList::of(&[Biquad::shelf(sr, 3500.0, 3.0 * t, true), Biquad::lowpass(sr, 10000.0, 0.7)]),
            ),
            // transistor limpo e direto
            6 => (Sat::Transistor, 1.0 + 4.0 * d, 0.0, EqList::of(&[Biquad::highpass(sr, 25.0, 0.7)]), EqList::of(&[Biquad::shelf(sr, 3500.0, 3.0 * t, true)])),
            _ => (Sat::Clean, 1.0, 0.0, EqList::of(&[]), EqList::of(&[])),
        };
        self.pre_kind = kind;
        self.pre_gain = gain;
        self.pre_bias = bias;
        self.pre_eq.set(eq.list(), keep);
        self.pre_post.set(post.list(), keep);
        // volume compensado para sinal pequeno: notas fracas saem iguais, as fortes saturam
        self.pre_makeup = 1.0 / (gain * slope0(kind, bias));

        // ---------------- AMPLIFICADOR + ALTO-FALANTE ----------------
        let (kind, bias, sag, eq, makeup): (Sat, f32, f32, EqList, f32) = match self.model.cab {
            // gabinete Suitcase: potência transistorizada, 4 falantes de 12" na caixa de madeira
            1 => (
                Sat::Transistor,
                0.02,
                0.0,
                EqList::of(&[
                    Biquad::highpass(sr, 70.0, 1.1),
                    Biquad::peak(sr, 250.0, 2.0, 0.9),
                    Biquad::peak(sr, 2200.0, 3.0, 1.0),
                    Biquad::lowpass(sr, 5000.0, 0.7),
                    Biquad::lowpass(sr, 6500.0, 0.6),
                ]),
                0.82,
            ),
            // britânico 30W (estilo AC30): EL84 em push-pull, falantes Alnico com "brilho"
            2 => (
                Sat::Tube,
                0.12,
                0.35,
                EqList::of(&[
                    Biquad::highpass(sr, 90.0, 1.2),
                    Biquad::peak(sr, 2500.0, 5.0, 1.1),
                    Biquad::peak(sr, 800.0, 1.5, 0.8),
                    Biquad::lowpass(sr, 6000.0, 0.8),
                    Biquad::lowpass(sr, 7500.0, 0.6),
                ]),
                0.95,
            ),
            // americano limpo (estilo Twin): 6L6, muita folga, médios cavados, grave firme
            3 => (
                Sat::Tube,
                0.05,
                0.15,
                EqList::of(&[
                    Biquad::highpass(sr, 70.0, 0.9),
                    Biquad::peak(sr, 120.0, 3.0, 0.9),
                    Biquad::peak(sr, 500.0, -4.0, 0.8),
                    Biquad::peak(sr, 4000.0, 2.0, 1.0),
                    Biquad::lowpass(sr, 6500.0, 0.7),
                ]),
                1.1,
            ),
            // Duo valvulado: limpo e quente, agudo macio
            4 => (
                Sat::Tube,
                0.2,
                0.25,
                EqList::of(&[
                    Biquad::highpass(sr, 60.0, 0.8),
                    Biquad::peak(sr, 200.0, 2.0, 0.8),
                    Biquad::shelf(sr, 3000.0, -2.0, true),
                    Biquad::lowpass(sr, 7000.0, 0.7),
                ]),
                1.15,
            ),
            // combo transistor (falantes pequenos, tipo Wurlitzer / Lab Series)
            5 => (
                Sat::Transistor,
                0.0,
                0.0,
                EqList::of(&[
                    Biquad::highpass(sr, 150.0, 0.9),
                    Biquad::peak(sr, 1500.0, 4.0, 1.0),
                    Biquad::lowpass(sr, 5000.0, 0.8),
                ]),
                1.4,
            ),
            // PA limpo: faixa larga
            6 => (Sat::Clean, 0.0, 0.0, EqList::of(&[Biquad::highpass(sr, 50.0, 0.7), Biquad::lowpass(sr, 14000.0, 0.7)]), 1.0),
            _ => (Sat::Clean, 0.0, 0.0, EqList::of(&[]), 1.0),
        };
        self.ir.set(match (self.model.cab, self.model.cab_ir) {
            (0, _) | (_, 0) => None,
            (c, 1) => Some(IrKey::CabFactory(c)),
            (_, i) => Some(IrKey::File(IrKind::Cab, i - 1)),
        });
        self.amp_kind = kind;
        self.amp_bias = bias;
        self.amp_sag = sag;
        self.cab_eq.set(eq.list(), keep);
        self.cab_makeup = makeup;

        // ---------------- MICROFONE ----------------
        let p = self.mic_pos.clamp(0.0, 1.0);
        let near = 1.0 - p; // efeito de proximidade e brilho do centro do cone
        let mut eq = match self.model.mic {
            // dinâmico (estilo 57): presença em 5–6 kHz, grave de proximidade
            1 => EqList::of(&[
                Biquad::highpass(sr, 80.0, 0.7),
                Biquad::shelf(sr, 200.0, 3.0 * near, false),
                Biquad::peak(sr, 5500.0, 4.0, 1.2),
                Biquad::lowpass(sr, 13000.0, 0.7),
            ]),
            // condensador: aberto, com "ar"
            2 => EqList::of(&[
                Biquad::shelf(sr, 150.0, 2.0 * near, false),
                Biquad::peak(sr, 3000.0, 1.0, 0.8),
                Biquad::shelf(sr, 10000.0, 2.5, true),
            ]),
            // fita: escuro, grave redondo
            3 => EqList::of(&[
                Biquad::shelf(sr, 120.0, 3.0, false),
                Biquad::shelf(sr, 5000.0, -6.0, true),
                Biquad::lowpass(sr, 9000.0, 0.6),
            ]),
            _ => EqList::of(&[]),
        };
        if self.model.mic > 0 {
            // centro do cone mais brilhante; na borda mais escuro
            eq.push(Biquad::shelf(sr, 3500.0, 3.0 * near - 4.0 * p, true));
        }
        self.mic_eq.set(eq.list(), keep);
        // afastar o microfone acrescenta uma reflexão curta da sala
        self.refl_d = ((0.0015 + 0.004 * p) * sr) as usize;
        self.refl_d = self.refl_d.clamp(1, self.refl.len() - 1);
        self.refl_g = if self.model.mic > 0 { 0.25 * p } else { 0.0 };
        if !keep {
            self.ir.poll();
            self.ir_live = self.ir.active().is_some();
        }
    }

    /// Valores do bloco (só mudam com os ajustes ou numa troca de modelo).
    fn blk(&self) -> Blk {
        let amp_drive = 1.0 + 6.0 * self.amp_gain.clamp(0.0, 1.0);
        Blk {
            pre_on: self.model.pre > 0,
            cab_on: self.model.cab > 0,
            mic_on: self.model.mic > 0,
            amp_drive,
            amp_makeup: 1.0 / (amp_drive * slope0(self.amp_kind, self.amp_bias)),
        }
    }

    /// Ligado, sem troca em andamento e sem rampa: o caminho de sempre.
    fn steady(&self) -> bool {
        self.on && !self.pending && self.wet >= 1.0
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if !self.on && self.wet <= 0.0 && !self.pending {
            self.fresh = false;
            return;
        }
        self.ir.poll();
        // IR do falante ficou pronto (ele abre em segundo plano): troca como um modelo novo
        if self.ir.active().is_some() != self.ir_live {
            if self.fresh || self.wet <= 0.0 {
                self.ir_live = !self.ir_live;
            } else {
                self.pending = true;
            }
        }
        if self.fresh {
            // primeiro bloco: o que o painel pediu vale na hora
            self.fresh = false;
            if self.pending {
                self.rebuild(false);
            }
            self.wet = if self.on { 1.0 } else { 0.0 };
        }
        let out_g = 10f32.powf(self.level_db / 20.0);
        let mut k = self.blk();
        if self.steady() {
            #[cfg(target_arch = "x86_64")]
            if self.simd != 0 {
                return self.process_simd(l, r, &k, out_g);
            }
            for i in 0..l.len() {
                let s = self.frame([l[i], r[i]], &k);
                l[i] = s[0] * out_g;
                r[i] = s[1] * out_g;
            }
            return;
        }
        // rampa: liga/desliga ou troca de modelo (sai para o seco, troca, volta)
        for i in 0..l.len() {
            let target = if self.on && !self.pending { 1.0 } else { 0.0 };
            if self.wet < target {
                self.wet = (self.wet + self.wet_step).min(1.0);
            } else if self.wet > target {
                self.wet = (self.wet - self.wet_step).max(0.0);
            }
            if self.wet <= 0.0 && self.pending {
                if self.wanted_model() != self.model {
                    self.rebuild(false);
                    k = self.blk();
                } else {
                    self.pending = false;
                    self.ir_live = self.ir.active().is_some();
                }
            }
            let dry = [l[i], r[i]];
            if self.wet <= 0.0 {
                continue; // só o som seco passa
            }
            let s = self.frame(dry, &k);
            let w = self.wet;
            l[i] = dry[0] + (s[0] * out_g - dry[0]) * w;
            r[i] = dry[1] + (s[1] * out_g - dry[1]) * w;
        }
    }

    /// Um quadro estéreo pelo PRÉ, AMPLIFICADOR + FALANTE e MICROFONE (sem o volume de saída).
    #[inline(always)]
    fn frame(&mut self, mut s: [f32; 2], k: &Blk) -> [f32; 2] {
        let Blk { pre_on, cab_on, mic_on, amp_drive, amp_makeup } = *k;
        let n = self.refl.len();
        // ---- PRÉ ----
        if pre_on {
            for (ch, x) in s.iter_mut().enumerate() {
                let dry = *x;
                let mut y = self.pre_eq.run(ch, dry);
                y = sat(self.pre_kind, y * self.pre_gain / FULL, self.pre_bias) * FULL * self.pre_makeup;
                y = self.pre_post.run(ch, y);
                *x = dry + (y - dry) * self.pre_mix;
            }
        }
        // ---- AMPLIFICADOR + FALANTE ----
        if cab_on {
            // queda da fonte (sag) das válvulas de potência: tocar forte comprime
            let m = s[0].abs().max(s[1].abs());
            self.sag_env += (m - self.sag_env) * self.k_sag;
            let g = amp_drive / (1.0 + self.amp_sag * amp_drive * self.sag_env);
            let y = [sat(self.amp_kind, s[0] * g, self.amp_bias) * amp_makeup, sat(self.amp_kind, s[1] * g, self.amp_bias) * amp_makeup];
            // falante: IR (se escolhido e já pronto) ou os filtros do modelo
            let conv = if self.ir_live { self.ir.active() } else { None };
            let y = match conv {
                Some(c) => c.run(y),
                None => [self.cab_eq.run(0, y[0]) * self.cab_makeup, self.cab_eq.run(1, y[1]) * self.cab_makeup],
            };
            for ch in 0..2 {
                s[ch] += (y[ch] - s[ch]) * self.cab_mix;
            }
            // a assimetria gera um pouco de DC
            for ch in 0..2 {
                let y = s[ch] - self.dc[ch * 2] + 0.9995 * self.dc[ch * 2 + 1];
                self.dc[ch * 2] = s[ch];
                self.dc[ch * 2 + 1] = y;
                s[ch] = y;
            }
        }
        // ---- MICROFONE ----
        if mic_on {
            let rd = (self.refl_w + n - self.refl_d) % n;
            let back = self.refl[rd];
            self.refl[self.refl_w] = s;
            self.refl_w = (self.refl_w + 1) % n;
            for (ch, x) in s.iter_mut().enumerate() {
                let dry = *x;
                let y = self.mic_eq.run(ch, dry + back[ch] * self.refl_g);
                *x = dry + (y - dry) * self.mic_mix;
            }
        }
        s
    }
}

#[cfg(target_arch = "x86_64")]
use crate::simd::{vabs, vexp, vexp2, vlog2, Bi2, Vf, F4};

/// `sat` nos dois canais. A curva de transistor usa a biblioteca C (ou polinômios, com `rapido`).
#[cfg(target_arch = "x86_64")]
#[inline(always)]
fn sat2(kind: Sat, x: F4, bias: f32, tb: f64, rapido: bool) -> F4 {
    let c = F4::s;
    match kind {
        Sat::Tube => x.tanh_offset(bias, tb),
        Sat::Transistor if rapido => {
            let a = vabs(x).max(c(1e-12));
            let y = x / vexp2(c(0.4) * vlog2(c(1.0) + vexp2(c(2.5) * vlog2(a))));
            let e = vexp((c(2.0) * a).min(c(40.0)), true);
            y + c(bias) * (c(1.0) - c(2.0) / (e + c(1.0) / e))
        }
        Sat::Transistor => {
            let v = x.lr();
            F4::par([sat(kind, v[0], bias), sat(kind, v[1], bias)])
        }
        Sat::Clean => x / (c(1.0) + c(0.08) * x * x).raiz(),
    }
}

#[cfg(target_arch = "x86_64")]
impl AmpSim {
    /// SIMULAÇÃO: o caminho de sempre (ligado, sem rampa) com os dois canais juntos.
    fn process_simd(&mut self, l: &mut [f32], r: &mut [f32], k: &Blk, out_g: f32) {
        let c = F4::s;
        let rap = self.simd_rapido;
        let n = self.refl.len();
        let pega = |q: &Chain| q.f.map(|b| b.em_pistas());
        let mut ch: [[Bi2; MAX_EQ]; 4] = [pega(&self.pre_eq), pega(&self.pre_post), pega(&self.cab_eq), pega(&self.mic_eq)];
        let nf = [self.pre_eq.n, self.pre_post.n, self.cab_eq.n, self.mic_eq.n];
        macro_rules! cadeia {
            ($i:expr, $x:expr) => {{
                let mut y = $x;
                for f in ch[$i][..nf[$i]].iter_mut() {
                    y = f.run(y);
                }
                y
            }};
        }
        let tbs = [self.pre_bias, self.amp_bias].map(|b| crate::fastmath::tanh64(f64::from(b)));
        let (mut d0, mut d1) = (F4::par([self.dc[0], self.dc[2]]), F4::par([self.dc[1], self.dc[3]]));
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let mut s = F4::par([*a, *b]);
            if k.pre_on {
                let dry = s;
                let mut y = cadeia!(0, dry);
                y = sat2(self.pre_kind, y * c(self.pre_gain) / c(FULL), self.pre_bias, tbs[0], rap) * c(FULL) * c(self.pre_makeup);
                y = cadeia!(1, y);
                s = dry + (y - dry) * c(self.pre_mix);
            }
            if k.cab_on {
                let v = s.lr();
                let m = v[0].abs().max(v[1].abs());
                self.sag_env += (m - self.sag_env) * self.k_sag;
                let g = k.amp_drive / (1.0 + self.amp_sag * k.amp_drive * self.sag_env);
                let y = sat2(self.amp_kind, s * c(g), self.amp_bias, tbs[1], rap) * c(k.amp_makeup);
                let conv = if self.ir_live { self.ir.active() } else { None };
                let y = match conv {
                    Some(q) => F4::par(q.run(y.lr())),
                    None => cadeia!(2, y) * c(self.cab_makeup),
                };
                s = s + (y - s) * c(self.cab_mix);
                let y = s - d0 + c(0.9995) * d1;
                d0 = s;
                d1 = y;
                s = y;
            }
            if k.mic_on {
                let back = self.refl[(self.refl_w + n - self.refl_d) % n];
                self.refl[self.refl_w] = s.lr();
                self.refl_w = (self.refl_w + 1) % n;
                let dry = s;
                let y = cadeia!(3, dry + F4::par(back) * c(self.refl_g));
                s = dry + (y - dry) * c(self.mic_mix);
            }
            [*a, *b] = (s * c(out_g)).lr();
        }
        for (q, e) in [&mut self.pre_eq, &mut self.pre_post, &mut self.cab_eq, &mut self.mic_eq].into_iter().zip(&ch) {
            for (f, g) in q.f.iter_mut().zip(e) {
                f.das_pistas(g);
            }
        }
        let (p, q) = (d0.lr(), d1.lr());
        self.dc = [p[0], q[0], p[1], q[1]];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(f: f32, a: f32, n: usize) -> Vec<f32> {
        (0..n).map(|i| (std::f32::consts::TAU * f * i as f32 / 48_000.0).sin() * a).collect()
    }
    fn h(x: &[f32], f: f32, k: f32) -> f32 {
        let (mut c, mut s) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let p = std::f32::consts::TAU * f * k * i as f32 / 48_000.0;
            c += v * p.cos();
            s += v * p.sin();
        }
        (c * c + s * s).sqrt() / x.len() as f32
    }

    #[test]
    fn off_is_bit_exact() {
        let mut a = AmpSim::new(48_000.0);
        a.pre = 1;
        a.cab = 1;
        a.mic = 1;
        a.update();
        let mut l = sine(220.0, 0.3, 4800);
        let mut r = l.clone();
        let o = l.clone();
        a.process(&mut l, &mut r);
        assert_eq!(l, o);
    }

    #[test]
    fn playing_harder_saturates_more() {
        // tocar forte: mais harmônicos em relação à fundamental
        let thd = |amp: f32| {
            let mut a = AmpSim::new(48_000.0);
            a.on = true;
            a.pre = 1;
            a.pre_drive = 0.6;
            a.cab = 2;
            a.amp_gain = 0.5;
            a.update();
            let mut l = sine(220.0, amp, 48_000);
            let mut r = l.clone();
            a.process(&mut l, &mut r);
            let s = &l[9600..];
            (h(s, 220.0, 2.0) + h(s, 220.0, 3.0)) / h(s, 220.0, 1.0)
        };
        let soft = thd(0.05);
        let hard = thd(0.8);
        assert!(hard > soft * 3.0, "fraco {soft} forte {hard}");
    }

    #[test]
    fn every_model_is_stable_and_near_unity() {
        for pre in 0..7u8 {
            for cab in 0..7u8 {
                for mic in 0..4u8 {
                    let mut a = AmpSim::new(48_000.0);
                    a.on = true;
                    a.pre = pre;
                    a.cab = cab;
                    a.mic = mic;
                    a.update();
                    let mut l = sine(330.0, 0.3, 24_000);
                    let mut r = l.clone();
                    a.process(&mut l, &mut r);
                    let rms_in = 0.3 / 2f32.sqrt();
                    let rms: f32 = (l[4800..].iter().map(|v| v * v).sum::<f32>() / (l.len() - 4800) as f32).sqrt();
                    assert!(rms.is_finite());
                    let db = 20.0 * (rms / rms_in).log10();
                    assert!(db.abs() < 9.0, "pre {pre} cab {cab} mic {mic}: {db:.1} dB");
                }
            }
        }
    }

    /// espera o IR ficar pronto (ele abre num fio separado)
    fn wait_ir(a: &mut AmpSim) {
        for _ in 0..400 {
            a.ir.poll();
            if a.ir.active().is_some() {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("IR não carregou");
    }

    #[test]
    fn factory_cab_ir_is_near_unity_and_differs_from_filters() {
        for cab in 1..7u8 {
            let run = |ir: usize| {
                let mut a = AmpSim::new(48_000.0);
                a.on = true;
                a.cab = cab;
                a.cab_ir = ir;
                a.update();
                if ir > 0 {
                    wait_ir(&mut a);
                }
                let mut l = sine(330.0, 0.3, 24_000);
                let mut r = sine(550.0, 0.3, 24_000);
                a.process(&mut l, &mut r);
                (l, r)
            };
            let (fl, _) = run(0);
            let (il, ir) = run(1);
            assert!(il.iter().chain(&ir).all(|v| v.is_finite()));
            let rms = |x: &[f32]| (x[4800..].iter().map(|v| v * v).sum::<f32>() / (x.len() - 4800) as f32).sqrt();
            let db = 20.0 * (rms(&il) / (0.3 / 2f32.sqrt())).log10();
            assert!(db.abs() < 9.0, "cab {cab}: {db:.1} dB");
            // o canal direito tem o próprio sinal (não mistura L e R)
            assert!((h(&ir[4800..], 550.0, 1.0) / h(&ir[4800..], 330.0, 1.0)) > 50.0);
            assert_ne!(fl, il);
        }
    }

    fn max_step(x: &[f32]) -> f32 {
        x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max)
    }

    /// Toca uma senoide em blocos de 256, chamando `change` no meio; devolve a saída inteira.
    fn play_with_change(a: &mut AmpSim, change: impl FnOnce(&mut AmpSim)) -> Vec<f32> {
        let x = sine(220.0, 0.5, 48_000);
        let mut out = Vec::new();
        let mut change = Some(change);
        for (k, blk) in x.chunks(256).enumerate() {
            if k == 90 {
                (change.take().unwrap())(a);
            }
            let mut l = blk.to_vec();
            let mut r = blk.to_vec();
            a.process(&mut l, &mut r);
            out.extend_from_slice(&l);
        }
        out
    }

    fn playing(pre: u8, cab: u8, mic: u8) -> AmpSim {
        let mut a = AmpSim::new(48_000.0);
        a.on = true;
        a.pre = pre;
        a.pre_drive = 0.7;
        a.cab = cab;
        a.amp_gain = 0.6;
        a.mic = mic;
        a.update();
        a
    }

    /// O salto perto da troca não passa muito do maior salto normal do som.
    fn assert_smooth(y: &[f32], what: &str) {
        assert_smooth_until(y, 90 * 256, what);
    }

    /// Como `assert_smooth`, com a mudança durando até a amostra `end`.
    fn assert_smooth_until(y: &[f32], end: usize, what: &str) {
        let at = 90 * 256;
        let normal = max_step(&y[4800..at - 10]).max(max_step(&y[end + 2000..]));
        let around = max_step(&y[at - 10..end + 2000]);
        assert!(around < normal * 1.5, "{what}: salto {around} (normal {normal})");
    }

    #[test]
    fn switching_models_while_playing_does_not_click() {
        let mut a = playing(4, 2, 1);
        let y = play_with_change(&mut a, |a| {
            a.cab = 5;
            a.pre = 6;
            a.mic = 3;
            a.update();
        });
        assert_smooth(&y, "troca de modelo");
        assert_eq!(a.model, a.wanted_model());
        assert!(a.wet >= 1.0);
    }

    #[test]
    fn turning_on_and_off_ramps() {
        let mut a = playing(4, 2, 1);
        let y = play_with_change(&mut a, |a| {
            a.on = false;
            a.update();
        });
        assert_smooth(&y, "desligar");
        let mut a = playing(4, 2, 1);
        a.on = false;
        a.update();
        let y = play_with_change(&mut a, |a| {
            a.on = true;
            a.update();
        });
        assert_smooth(&y, "ligar");
    }

    #[test]
    fn turning_a_knob_keeps_the_filters_running() {
        // botão girado de ponta a ponta em ~50 ms, como um controle MIDI
        let mut a = playing(1, 1, 2);
        let x = sine(220.0, 0.5, 48_000);
        let mut y = Vec::new();
        for (k, blk) in x.chunks(256).enumerate() {
            if (90..100).contains(&k) {
                let t = (k - 89) as f32 / 10.0;
                a.pre_tone = t;
                a.mic_pos = 0.3 + 0.6 * t;
                a.update();
                // botão não passa pela rampa de troca de modelo (vale na hora)
                assert!(!a.pending && a.wet >= 1.0);
            }
            let mut l = blk.to_vec();
            let mut r = blk.to_vec();
            a.process(&mut l, &mut r);
            y.extend_from_slice(&l);
        }
        assert_smooth_until(&y, 100 * 256, "botão");
    }

    #[test]
    fn cab_ir_arriving_does_not_click() {
        // o IR de fábrica abre em segundo plano e fica pronto no meio da nota
        let mut a = playing(0, 3, 0);
        let mut y = Vec::new();
        let mut k = 0usize;
        let mut after_ready = 0;
        while after_ready < 40 {
            if k == 90 {
                a.cab_ir = 1;
                a.update();
            }
            if k > 90 && a.ir_live {
                after_ready += 1;
            }
            assert!(k < 2000, "IR não carregou");
            if k > 90 && !a.ir_live {
                std::thread::sleep(std::time::Duration::from_millis(2));
            }
            let blk = sine(220.0, 0.5, 256 * (k + 1));
            let mut l = blk[256 * k..].to_vec();
            let mut r = l.clone();
            a.process(&mut l, &mut r);
            y.extend_from_slice(&l);
            k += 1;
        }
        let at = 90 * 256;
        let normal = max_step(&y[4800..at - 10]);
        let around = max_step(&y[at - 10..]);
        assert!(around < normal * 1.5, "IR do falante: salto {around} (normal {normal})");
    }
}
