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

/// Filtros em série, estéreo.
struct Chain {
    f: Vec<Biquad>,
}

impl Chain {
    fn new(f: Vec<Biquad>) -> Self {
        Self { f }
    }
    #[inline]
    fn run(&mut self, ch: usize, mut x: f32) -> f32 {
        for b in self.f.iter_mut() {
            x = b.run(ch, x);
        }
        x
    }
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
            pre_eq: Chain::new(vec![]),
            pre_post: Chain::new(vec![]),
            cab_eq: Chain::new(vec![]),
            mic_eq: Chain::new(vec![]),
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
        };
        a.update();
        a
    }

    /// Recalcula filtros e curvas (chamar quando um ajuste muda).
    pub fn update(&mut self) {
        let sr = self.sr;
        let t = self.pre_tone.clamp(-1.0, 1.0);
        let d = self.pre_drive.clamp(0.0, 1.0);
        // ---------------- PRÉ ----------------
        // (tipo de saturação, ganho, viés, EQ antes, EQ depois)
        let (kind, gain, bias, eq, post): (Sat, f32, f32, Vec<Biquad>, Vec<Biquad>) = match self.pre {
            // Suitcase 79 (pré Peterson): transistor macio, médios na frente, agudo escuro
            1 => (
                Sat::Transistor,
                1.0 + 3.0 * d,
                0.06,
                vec![Biquad::highpass(sr, 35.0, 0.7), Biquad::peak(sr, 800.0, 2.5, 0.7)],
                vec![Biquad::shelf(sr, 3000.0, -5.0 + 5.0 * t, true), Biquad::lowpass(sr, 9000.0, 0.7)],
            ),
            // Suitcase 82: mais limpo e mais aberto
            2 => (
                Sat::Transistor,
                1.0 + 2.0 * d,
                0.03,
                vec![Biquad::highpass(sr, 30.0, 0.7), Biquad::peak(sr, 1000.0, 1.5, 0.8)],
                vec![Biquad::shelf(sr, 4000.0, -2.0 + 5.0 * t, true), Biquad::lowpass(sr, 12000.0, 0.7)],
            ),
            // palco passivo: só o controle de tom carregando o captador
            3 => (
                Sat::Clean,
                1.0 + 0.5 * d,
                0.0,
                vec![],
                vec![Biquad::shelf(sr, 2500.0, -3.0 + 4.0 * t, true), Biquad::lowpass(sr, 11000.0, 0.6)],
            ),
            // Hot Rod: mais ganho, presença e grave
            4 => (
                Sat::Transistor,
                1.0 + 8.0 * d,
                0.08,
                vec![Biquad::highpass(sr, 40.0, 0.7), Biquad::shelf(sr, 120.0, 2.0, false)],
                vec![Biquad::peak(sr, 3000.0, 4.0 + 3.0 * t, 0.9), Biquad::lowpass(sr, 12000.0, 0.7)],
            ),
            // válvula 12AX7: triodo assimétrico, um pouco de grave cortado no catodo
            5 => (
                Sat::Tube,
                1.0 + 6.0 * d,
                0.35,
                vec![Biquad::highpass(sr, 60.0, 0.6)],
                vec![Biquad::shelf(sr, 3500.0, 3.0 * t, true), Biquad::lowpass(sr, 10000.0, 0.7)],
            ),
            // transistor limpo e direto
            6 => (Sat::Transistor, 1.0 + 4.0 * d, 0.0, vec![Biquad::highpass(sr, 25.0, 0.7)], vec![Biquad::shelf(sr, 3500.0, 3.0 * t, true)]),
            _ => (Sat::Clean, 1.0, 0.0, vec![], vec![]),
        };
        self.pre_kind = kind;
        self.pre_gain = gain;
        self.pre_bias = bias;
        self.pre_eq = Chain::new(eq);
        self.pre_post = Chain::new(post);
        // volume compensado para sinal pequeno: notas fracas saem iguais, as fortes saturam
        self.pre_makeup = 1.0 / (gain * slope0(kind, bias));

        // ---------------- AMPLIFICADOR + ALTO-FALANTE ----------------
        let (kind, bias, sag, eq, makeup): (Sat, f32, f32, Vec<Biquad>, f32) = match self.cab {
            // gabinete Suitcase: potência transistorizada, 4 falantes de 12" na caixa de madeira
            1 => (
                Sat::Transistor,
                0.02,
                0.0,
                vec![
                    Biquad::highpass(sr, 70.0, 1.1),
                    Biquad::peak(sr, 250.0, 2.0, 0.9),
                    Biquad::peak(sr, 2200.0, 3.0, 1.0),
                    Biquad::lowpass(sr, 5000.0, 0.7),
                    Biquad::lowpass(sr, 6500.0, 0.6),
                ],
                0.82,
            ),
            // britânico 30W (estilo AC30): EL84 em push-pull, falantes Alnico com "brilho"
            2 => (
                Sat::Tube,
                0.12,
                0.35,
                vec![
                    Biquad::highpass(sr, 90.0, 1.2),
                    Biquad::peak(sr, 2500.0, 5.0, 1.1),
                    Biquad::peak(sr, 800.0, 1.5, 0.8),
                    Biquad::lowpass(sr, 6000.0, 0.8),
                    Biquad::lowpass(sr, 7500.0, 0.6),
                ],
                0.95,
            ),
            // americano limpo (estilo Twin): 6L6, muita folga, médios cavados, grave firme
            3 => (
                Sat::Tube,
                0.05,
                0.15,
                vec![
                    Biquad::highpass(sr, 70.0, 0.9),
                    Biquad::peak(sr, 120.0, 3.0, 0.9),
                    Biquad::peak(sr, 500.0, -4.0, 0.8),
                    Biquad::peak(sr, 4000.0, 2.0, 1.0),
                    Biquad::lowpass(sr, 6500.0, 0.7),
                ],
                1.1,
            ),
            // Duo valvulado: limpo e quente, agudo macio
            4 => (
                Sat::Tube,
                0.2,
                0.25,
                vec![
                    Biquad::highpass(sr, 60.0, 0.8),
                    Biquad::peak(sr, 200.0, 2.0, 0.8),
                    Biquad::shelf(sr, 3000.0, -2.0, true),
                    Biquad::lowpass(sr, 7000.0, 0.7),
                ],
                1.15,
            ),
            // combo transistor (falantes pequenos, tipo Wurlitzer / Lab Series)
            5 => (
                Sat::Transistor,
                0.0,
                0.0,
                vec![
                    Biquad::highpass(sr, 150.0, 0.9),
                    Biquad::peak(sr, 1500.0, 4.0, 1.0),
                    Biquad::lowpass(sr, 5000.0, 0.8),
                ],
                1.4,
            ),
            // PA limpo: faixa larga
            6 => (Sat::Clean, 0.0, 0.0, vec![Biquad::highpass(sr, 50.0, 0.7), Biquad::lowpass(sr, 14000.0, 0.7)], 1.0),
            _ => (Sat::Clean, 0.0, 0.0, vec![], 1.0),
        };
        self.ir.set(match (self.cab, self.cab_ir) {
            (0, _) | (_, 0) => None,
            (c, 1) => Some(IrKey::CabFactory(c)),
            (_, i) => Some(IrKey::File(IrKind::Cab, i - 1)),
        });
        self.amp_kind = kind;
        self.amp_bias = bias;
        self.amp_sag = sag;
        self.cab_eq = Chain::new(eq);
        self.cab_makeup = makeup;

        // ---------------- MICROFONE ----------------
        let p = self.mic_pos.clamp(0.0, 1.0);
        let near = 1.0 - p; // efeito de proximidade e brilho do centro do cone
        let mut eq = match self.mic {
            // dinâmico (estilo 57): presença em 5–6 kHz, grave de proximidade
            1 => vec![
                Biquad::highpass(sr, 80.0, 0.7),
                Biquad::shelf(sr, 200.0, 3.0 * near, false),
                Biquad::peak(sr, 5500.0, 4.0, 1.2),
                Biquad::lowpass(sr, 13000.0, 0.7),
            ],
            // condensador: aberto, com "ar"
            2 => vec![
                Biquad::shelf(sr, 150.0, 2.0 * near, false),
                Biquad::peak(sr, 3000.0, 1.0, 0.8),
                Biquad::shelf(sr, 10000.0, 2.5, true),
            ],
            // fita: escuro, grave redondo
            3 => vec![
                Biquad::shelf(sr, 120.0, 3.0, false),
                Biquad::shelf(sr, 5000.0, -6.0, true),
                Biquad::lowpass(sr, 9000.0, 0.6),
            ],
            _ => vec![],
        };
        if self.mic > 0 {
            // centro do cone mais brilhante; na borda mais escuro
            eq.push(Biquad::shelf(sr, 3500.0, 3.0 * near - 4.0 * p, true));
        }
        self.mic_eq = Chain::new(eq);
        // afastar o microfone acrescenta uma reflexão curta da sala
        self.refl_d = ((0.0015 + 0.004 * p) * sr) as usize;
        self.refl_d = self.refl_d.clamp(1, self.refl.len() - 1);
        self.refl_g = if self.mic > 0 { 0.25 * p } else { 0.0 };
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if !self.on {
            return;
        }
        self.ir.poll();
        let pre_on = self.pre > 0;
        let cab_on = self.cab > 0;
        let mic_on = self.mic > 0;
        let out_g = 10f32.powf(self.level_db / 20.0);
        let amp_drive = 1.0 + 6.0 * self.amp_gain.clamp(0.0, 1.0);
        let amp_makeup = 1.0 / (amp_drive * slope0(self.amp_kind, self.amp_bias));
        let n = self.refl.len();
        for i in 0..l.len() {
            let mut s = [l[i], r[i]];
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
                let y = match self.ir.active() {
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
            l[i] = s[0] * out_g;
            r[i] = s[1] * out_g;
        }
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
}
