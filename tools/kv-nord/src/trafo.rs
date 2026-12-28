//! TRANSFORMADOR estilo Neve (entrada/saída de console), pelo comportamento físico medido:
//! o fluxo no núcleo é a integral da tensão, então cresce quando a frequência cai; a corrente de
//! magnetização fica não linear perto da saturação e a queda dela na impedância da fonte vira
//! distorção. Por isso a distorção cresce ~1/f² nos graves e some acima de algumas centenas de
//! Hz. 2º e 3º harmônicos quase iguais, o 3º um pouco maior (medições do 1073). Em 1 kHz fica
//! abaixo de 0,07% mesmo com sinal forte.
use crate::piano::Biquad;

pub struct Trafo {
    sr: f32,
    pub on: bool,
    /// quanto o sinal "empurra" o núcleo, em dB (0 = nível normal de console)
    pub drive_db: f32,
    pub(crate) flux: [f32; 2],
    leak: f32,
    dc: [Biquad; 1],
    low: Biquad,
    k: f32,
}

impl Trafo {
    pub fn new(sr: f32) -> Self {
        let mut t = Self {
            sr,
            on: false,
            drive_db: 0.0,
            flux: [0.0; 2],
            leak: 0.0,
            dc: [Biquad::flat()],
            low: Biquad::flat(),
            k: 1.0,
        };
        t.update();
        t
    }

    pub fn update(&mut self) {
        let sr = self.sr;
        // integrador com perda (o núcleo não guarda DC): canto em 5 Hz
        self.leak = (-std::f32::consts::TAU * 5.0 / sr).exp();
        self.dc = [Biquad::highpass(sr, 10.0, 0.7)];
        // o transformador real também tem um leve peso no grave (indutância + carga)
        self.low = Biquad::peak(sr, 60.0, 0.5, 0.7);
        self.k = 10f32.powf(self.drive_db / 20.0);
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if !self.on {
            return;
        }
        let w = std::f32::consts::TAU / self.sr; // escala: fluxo ~ x / (2πf)
        let k = self.k;
        for i in 0..l.len() {
            for (ch, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let v = *x * k;
                // fluxo = integral da tensão (normalizado para 1 com sinal 1 a ~40 Hz)
                let f = self.flux[ch] * self.leak + v * w * 40.0;
                // tira denormais (no silêncio o fluxo decai até números minúsculos e lentos)
                // o núcleo satura: o fluxo não passa de ±4 (sem isto um sinal muito forte fazia a
                // corrente cúbica crescer sem fim e a saída explodir)
                self.flux[ch] = if f.abs() < 1e-20 { 0.0 } else { f.clamp(-4.0, 4.0) };
                let f = self.flux[ch];
                // corrente de magnetização não linear: 3º (saturação simétrica) e um pouco de
                // 2º (remanência / assimetria do entreferro)
                let i_nl = 0.024 * f * f * f + 0.0093 * f * f;
                let y = v - i_nl;
                let y = self.dc[0].run(ch, y);
                *x = self.low.run(ch, y) / k;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn sine(f: f32, a: f32, n: usize) -> Vec<f32> {
        (0..n).map(|i| (std::f32::consts::TAU * f * i as f32 / SR).sin() * a).collect()
    }
    fn h(x: &[f32], f: f32) -> f32 {
        let (mut c, mut s) = (0.0f64, 0.0f64);
        for (i, v) in x.iter().enumerate() {
            let p = std::f64::consts::TAU * f as f64 * i as f64 / SR as f64;
            c += *v as f64 * p.cos();
            s += *v as f64 * p.sin();
        }
        ((c * c + s * s).sqrt() / x.len() as f64) as f32
    }
    fn harmonics(f: f32, a: f32) -> (f32, f32) {
        let mut t = Trafo::new(SR);
        t.on = true;
        t.update();
        let mut l = sine(f, a, 96_000);
        let mut r = l.clone();
        t.process(&mut l, &mut r);
        let y = &l[48_000..];
        let h1 = h(y, f);
        (100.0 * h(y, 2.0 * f) / h1, 100.0 * h(y, 3.0 * f) / h1)
    }

    #[test]
    fn neve_like_distortion_profile() {
        // sinal forte de console (pico 0,9)
        let (h2_1k, h3_1k) = harmonics(1000.0, 0.9);
        let (h2_40, h3_40) = harmonics(40.0, 0.9);
        let thd_1k = (h2_1k * h2_1k + h3_1k * h3_1k).sqrt();
        let thd_40 = (h2_40 * h2_40 + h3_40 * h3_40).sqrt();
        println!("1 kHz: H2 {h2_1k:.4}% H3 {h3_1k:.4}% (THD {thd_1k:.4}%) | 40 Hz: H2 {h2_40:.3}% H3 {h3_40:.3}% (THD {thd_40:.3}%)");
        // medições do 1073: abaixo de 0,07% em 1 kHz mesmo forte
        assert!(thd_1k < 0.07, "1 kHz {thd_1k}%");
        // distorção cresce muito nos graves (núcleo)
        assert!(thd_40 > 20.0 * thd_1k, "40 Hz {thd_40}% vs 1 kHz {thd_1k}%");
        assert!(thd_40 > 0.3 && thd_40 < 5.0, "40 Hz {thd_40}%");
        // 2º e 3º quase iguais, 3º um pouco maior
        let ratio = h2_40 / h3_40;
        assert!((0.55..1.0).contains(&ratio), "H2/H3 = {ratio}");
    }

    #[test]
    fn distortion_grows_with_level() {
        let (a2, a3) = harmonics(60.0, 0.3);
        let (b2, b3) = harmonics(60.0, 0.9);
        assert!(b2.hypot(b3) > 2.0 * a2.hypot(a3));
    }

    #[test]
    fn off_is_bit_exact() {
        let mut t = Trafo::new(SR);
        let mut l = sine(100.0, 0.5, 4800);
        let mut r = l.clone();
        let o = l.clone();
        t.process(&mut l, &mut r);
        assert_eq!(l, o);
    }
}
