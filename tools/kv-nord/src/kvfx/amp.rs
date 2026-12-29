//! Pedal, equalizador e compressor.

use super::*;

// ---------------------------------------------------------------- AMP / EQ

/// Pedal de overdrive no estilo do Tube Screamer (TS808): o som limpo passa inteiro e soma o
/// caminho de corte (passa-altas de 720 Hz, ganho do DRIVE, passa-baixas do capacitor de 51 pF
/// na realimentação e o par de diodos). Por isso os graves continuam limpos e o meio "estufa".
/// Depois vem o TONE (passa-baixas) e o nível. O corte roda a 4x (sem serrilhado).
#[derive(Clone, Copy, Default)]
pub(super) struct Pedal {
    pub(super) up: crate::oversample::Up4x2,
    pub(super) down: crate::oversample::Down4x2,
    /// [canal]: passa-altas do caminho de corte (estado do passa-baixas complementar),
    /// passa-baixas da realimentação e do TONE
    pub(super) hp: [f32; 2],
    pub(super) fb: [f32; 2],
    pub(super) tone: [f32; 2],
    pub(super) a_hp: f32,
    pub(super) a_fb: f32,
    pub(super) a_tone: f32,
    pub(super) gain: f32,
    pub(super) level: f32,
    /// ADAA de 1ª ordem: entrada anterior do diodo e a integral nela
    pub(super) z1: [f64; 2],
    pub(super) f1: [f64; 2],
}

#[inline]
pub(super) fn asinh64(z: f64) -> f64 {
    let a = z.abs();
    (a + (a * a + 1.0).sqrt()).ln().copysign(z)
}

/// integral de asinh: z·asinh(z) - √(z²+1) + 1 (zero em 0, para o estado começar em zero)
#[inline]
pub(super) fn asinh_int(z: f64) -> f64 {
    z * asinh64(z) - (z * z + 1.0).sqrt() + 1.0
}

/// joelho dos diodos (escala do sinal interno)
pub(super) const PEDAL_KNEE: f32 = 0.3;
/// desvio dos diodos (pares leves, como diodos que não casam perfeito)
pub(super) const PEDAL_BIAS: f32 = 0.06;
impl Pedal {
    pub(super) fn configure(&mut self, drive: f32, sr: f32) {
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
    pub(super) fn run(&mut self, x: [f32; 2]) -> [f32; 2] {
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

pub(super) struct AmpEq {
    pub(super) pre: [Biquad; 2],
    pub(super) cab: [[Biquad; 3]; 2],
    pub(super) eq: [[Biquad; 3]; 2],
    pub(super) filt: [Svf; 2],
    pub(super) gain: f32,
    pub(super) comp: f32,
    pub(super) asym: f32,
    /// tanh(asym·0,3) em f64, para a curva da válvula
    pub(super) tb_asym: f64,
    pub(super) filt_f: f32,
    /// saturação da válvula sempre sobreamostrada 4x (sem serrilhado nas notas agudas, com
    /// qualquer SOBREAMOSTRAGEM: custa pouco, uma por cadeia)
    /// (os dois canais juntos, 0.18.7)
    pub(super) os: crate::oversample::Os4x2,
    pub(super) pedal: Pedal,
}

impl AmpEq {
    pub(super) fn new() -> Self {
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
    pub(super) fn configure(&mut self, t: Amp, drive: f32, bass: f32, mid: f32, mid_f: f32, treble: f32, sr: f32) {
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
    pub(super) fn run(&mut self, t: Amp, x: [f32; 2], sr: f32) -> [f32; 2] {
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

pub(super) struct Comp {
    pub(super) env_db: f32,
    pub(super) gain_db: f32,
    /// [lento, rápido] x [ataque, soltura] e o alisamento do ganho (fixos pela taxa)
    pub(super) k_env: [[f32; 2]; 2],
    pub(super) k_gain: f32,
}

impl Comp {
    pub(super) fn new(sr: f32) -> Self {
        let k = |t: f32| 1.0 - (-1.0 / (t * sr)).exp();
        Self { env_db: -90.0, gain_db: 0.0, k_env: [[k(0.012), k(0.28)], [k(0.0008), k(0.06)]], k_gain: k(0.002) }
    }
}

impl Comp {
    #[inline]
    pub(super) fn run(&mut self, x: [f32; 2], amt: f32, fast: bool, sr: f32) -> [f32; 2] {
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
