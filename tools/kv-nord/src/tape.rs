//! FITA: gravador de rolo profissional (no espírito de Studer A800 / Ampex ATR-102), por dados
//! publicados: reforço de grave da cabeça ("head bump") ~+2 dB perto de 40 Hz a 15 IPS e uma
//! oitava acima a 30 IPS (com corte logo abaixo); saturação dominada pelo 3º harmônico, ~1% no
//! nível de operação e ~3% uns 6 dB acima (definição clássica do MOL); ênfase de gravação NAB
//! (os agudos saturam antes); compressão suave dos picos. Nível de operação = pico 0,25.
use crate::piano::Biquad;

/// Amplitude (pico) que corresponde ao nível de operação da fita.
pub const OPERATING_LEVEL: f32 = 0.25;

pub struct Tape {
    sr: f32,
    /// diferente de 0: os dois canais juntos em SIMD; 0 = a referência dos testes
    pub simd: u8,
    pub on: bool,
    /// false = 15 IPS (mais grave, mais cor), true = 30 IPS (mais limpo, grave mais alto e curto)
    pub ips30: bool,
    /// nível de gravação em dB acima/abaixo do nível de operação
    pub drive_db: f32,
    pub mix: f32,
    pre: Biquad,
    de: Biquad,
    bump: Biquad,
    hp: Biquad,
    hf: Biquad,
    k: f32,
}

/// Onde a curva da fita chega no máximo (45^¼)
const U_PICO: f32 = 2.590_020_2;

/// Curva da fita: ímpar (3º harmônico dominante), joelho suave e limite (saturação magnética).
#[inline]
fn tape_curve(u: f32) -> f32 {
    // u - u³/3 perto do zero; satura em ±1,26 sem dobrar. A curva sobe até u = 45^¼ (2,59) e desce
    // depois: o limite fica no pico (antes, em 3, um sinal mais forte saía mais fraco)
    let u = u.clamp(-U_PICO, U_PICO);
    u / (1.0 + u * u / 3.0 + u.powi(4) / 45.0).sqrt()
}

impl Tape {
    pub fn new(sr: f32) -> Self {
        let mut t = Self {
            sr,
            simd: 0,
            on: false,
            ips30: false,
            drive_db: 0.0,
            mix: 1.0,
            pre: Biquad::flat(),
            de: Biquad::flat(),
            bump: Biquad::flat(),
            hp: Biquad::flat(),
            hf: Biquad::flat(),
            k: 1.0,
        };
        t.update();
        t
    }

    pub fn update(&mut self) {
        let sr = self.sr;
        // ênfase NAB (50 µs → 3,2 kHz): agudo sobe antes da fita e volta depois
        self.pre = Biquad::shelf(sr, 3200.0, 8.0, true);
        self.de = Biquad::shelf(sr, 3200.0, -8.0, true);
        if self.ips30 {
            // 30 IPS: reforço uma oitava acima (~90 Hz) e corte forte logo abaixo
            self.bump = Biquad::peak(sr, 95.0, 2.0, 1.0);
            self.hp = Biquad::highpass(sr, 55.0, 0.85);
            self.hf = Biquad::lowpass(sr, 22000.0, 0.6);
        } else {
            // 15 IPS: reforço perto de 40 Hz, agudo um pouco mais macio
            self.bump = Biquad::peak(sr, 42.0, 2.6, 1.1);
            self.hp = Biquad::highpass(sr, 18.0, 0.7);
            self.hf = Biquad::lowpass(sr, 17000.0, 0.6);
        }
        // calibração: no nível de operação o 3º harmônico fica em ~1%
        // (medido no teste: u ≈ 0,6 no nível de operação)
        self.k = 0.6 / OPERATING_LEVEL * 10f32.powf(self.drive_db / 20.0);
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if !self.on {
            return;
        }
        let (k, mix) = (self.k, self.mix.clamp(0.0, 1.0));
        #[cfg(target_arch = "x86_64")]
        if self.simd != 0 {
            // Os dois canais juntos (som igual bit a bit)
            use crate::simd::{entre, Vf, F4};
            let c = F4::s;
            let mut f = [&self.pre, &self.de, &self.bump, &self.hp, &self.hf].map(|q| q.em_pistas());
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                let dry = F4::par([*a, *b]);
                // `tape_curve`
                let u = entre(f[0].run(dry) * c(k), -U_PICO, U_PICO);
                let u2 = u * u;
                let mut y = u / (c(1.0) + u * u / c(3.0) + u2 * u2 / c(45.0)).raiz() / c(k);
                for q in f[1..].iter_mut() {
                    y = q.run(y);
                }
                [*a, *b] = (dry + (y - dry) * c(mix)).lr();
            }
            for (q, e) in [&mut self.pre, &mut self.de, &mut self.bump, &mut self.hp, &mut self.hf].into_iter().zip(&f) {
                q.das_pistas(e);
            }
            return;
        }
        for i in 0..l.len() {
            for (ch, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let dry = *x;
                let mut y = self.pre.run(ch, dry);
                y = tape_curve(y * k) / k;
                y = self.de.run(ch, y);
                y = self.bump.run(ch, y);
                y = self.hp.run(ch, y);
                y = self.hf.run(ch, y);
                *x = dry + (y - dry) * mix;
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
    fn run(t: &mut Tape, f: f32, a: f32) -> Vec<f32> {
        let mut l = sine(f, a, 48_000);
        let mut r = l.clone();
        t.process(&mut l, &mut r);
        l[24_000..].to_vec()
    }
    fn gain_db(ips30: bool, f: f32) -> f32 {
        let mut t = Tape::new(SR);
        t.on = true;
        t.ips30 = ips30;
        t.update();
        let a = 0.01; // sinal pequeno: só a resposta de frequência
        let y = run(&mut t, f, a);
        20.0 * (h(&y, f) / (a / 2.0)).log10()
    }
    fn h3_percent(a: f32) -> f32 {
        let mut t = Tape::new(SR);
        t.on = true;
        t.update();
        let y = run(&mut t, 1000.0, a);
        100.0 * h(&y, 3000.0) / h(&y, 1000.0)
    }

    #[test]
    fn third_harmonic_matches_tape_levels() {
        // operação: ~1% de 3º harmônico; +6 dB: ~3% (MOL clássico)
        let op = h3_percent(OPERATING_LEVEL);
        let hot = h3_percent(OPERATING_LEVEL * 2.0);
        println!("3º harmônico: operação {op:.2}%  +6 dB {hot:.2}%");
        assert!((0.6..1.6).contains(&op), "operação {op}%");
        assert!((2.0..5.0).contains(&hot), "+6 dB {hot}%");
    }

    #[test]
    fn third_harmonic_dominates_second() {
        let mut t = Tape::new(SR);
        t.on = true;
        t.update();
        let y = run(&mut t, 1000.0, OPERATING_LEVEL * 1.5);
        assert!(h(&y, 3000.0) > 10.0 * h(&y, 2000.0));
    }

    #[test]
    fn head_bump_like_measured_machines() {
        // 15 IPS: reforço de +2 dB ou mais perto de 40 Hz
        let b15 = gain_db(false, 40.0) - gain_db(false, 1000.0);
        // 30 IPS: reforço uma oitava acima e queda abaixo de ~70 Hz (ex.: −2,5 dB em 40 Hz)
        let b30 = gain_db(true, 95.0) - gain_db(true, 1000.0);
        let low30 = gain_db(true, 40.0) - gain_db(true, 1000.0);
        println!("15 IPS 40 Hz {b15:+.1} dB | 30 IPS 95 Hz {b30:+.1} dB, 40 Hz {low30:+.1} dB");
        assert!(b15 >= 1.8 && b15 <= 4.0, "15 IPS {b15}");
        assert!(b30 >= 1.0, "30 IPS bump {b30}");
        assert!(low30 <= -1.5, "30 IPS 40 Hz {low30}");
    }

    #[test]
    fn off_is_bit_exact_and_small_signal_is_unity() {
        let mut t = Tape::new(SR);
        let mut l = sine(500.0, 0.3, 4800);
        let mut r = l.clone();
        let o = l.clone();
        t.process(&mut l, &mut r);
        assert_eq!(l, o);
        assert!(gain_db(false, 1000.0).abs() < 0.7);
    }
}
