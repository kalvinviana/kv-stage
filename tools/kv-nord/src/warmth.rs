//! CALOR: o caminho analógico que falta aos sons calculados (deixa "quente", com corpo e peso).
//!
//! Em ordem, como num estúdio:
//! 1. corpo: médios-graves (~220 Hz) um pouco mais cheios e graves com o "bump" do transformador;
//! 2. transformador: satura só os graves, de leve (peso sem embolar);
//! 3. válvula: harmônicos pares que crescem com a força (assimétrica, polinômio de 2ª ordem:
//!    não gera serrilhado) e um pouco de 3ª nos picos;
//! 4. fita: compressão suave ("cola"), topo arredondado e o pequeno reforço de grave da cabeça;
//! 5. graves no centro (abaixo de ~150 Hz), para dar peso em vez de espalhar.
//!
//! `amount` 0 = desligado (passa o sinal intacto). `character`: 0 válvula, 1 fita, 2 transformador.
//! O volume é compensado para que ligar/desligar não pareça só "mais alto".

use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, Default)]
struct Bq {
    b: [f32; 3],
    a: [f32; 2],
    z: [[f32; 2]; 2],
}

impl Bq {
    fn peak(sr: f32, f: f32, db: f32, q: f32) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = TAU * f / sr;
        let al = w.sin() / (2.0 * q);
        let c = w.cos();
        let a0 = 1.0 + al / a;
        Self { b: [(1.0 + al * a) / a0, -2.0 * c / a0, (1.0 - al * a) / a0], a: [-2.0 * c / a0, (1.0 - al / a) / a0], z: [[0.0; 2]; 2] }
    }
    fn shelf(sr: f32, f: f32, db: f32, high: bool) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = TAU * f / sr;
        let c = w.cos();
        let sa = 2.0 * a.sqrt() * w.sin() / 2.0 * std::f32::consts::SQRT_2;
        let (b0, b1, b2, a0, a1, a2) = if high {
            (a * ((a + 1.0) + (a - 1.0) * c + sa), -2.0 * a * ((a - 1.0) + (a + 1.0) * c), a * ((a + 1.0) + (a - 1.0) * c - sa),
             (a + 1.0) - (a - 1.0) * c + sa, 2.0 * ((a - 1.0) - (a + 1.0) * c), (a + 1.0) - (a - 1.0) * c - sa)
        } else {
            (a * ((a + 1.0) - (a - 1.0) * c + sa), 2.0 * a * ((a - 1.0) - (a + 1.0) * c), a * ((a + 1.0) - (a - 1.0) * c - sa),
             (a + 1.0) + (a - 1.0) * c + sa, -2.0 * ((a - 1.0) + (a + 1.0) * c), (a + 1.0) + (a - 1.0) * c - sa)
        };
        Self { b: [b0 / a0, b1 / a0, b2 / a0], a: [a1 / a0, a2 / a0], z: [[0.0; 2]; 2] }
    }
    fn hp(sr: f32, f: f32) -> Self {
        let w = TAU * f / sr;
        let al = w.sin() / (2.0 * std::f32::consts::FRAC_1_SQRT_2);
        let c = w.cos();
        let a0 = 1.0 + al;
        Self { b: [(1.0 + c) / 2.0 / a0, -(1.0 + c) / a0, (1.0 + c) / 2.0 / a0], a: [-2.0 * c / a0, (1.0 - al) / a0], z: [[0.0; 2]; 2] }
    }
    fn retune(&mut self, o: Bq) {
        self.b = o.b;
        self.a = o.a;
    }
    #[inline]
    fn run(&mut self, c: usize, x: f32) -> f32 {
        let z = &mut self.z[c];
        let y = self.b[0] * x + z[0];
        z[0] = self.b[1] * x - self.a[0] * y + z[1];
        z[1] = self.b[2] * x - self.a[1] * y;
        if z[0].abs() < 1e-20 {
            z[0] = 0.0;
        }
        if z[1].abs() < 1e-20 {
            z[1] = 0.0;
        }
        y
    }
}

pub struct Warmth {
    sr: f32,
    pub amount: f32,
    pub character: u8,
    /// graves no centro (0..1)
    pub bass_mono: f32,
    cur: (f32, u8, f32),
    body: Bq,
    bump: Bq,
    top: Bq,
    side_hp: Bq,
    // separação de graves (Linkwitz-Riley simples: dois polos)
    lo: [[f32; 2]; 2],
    lo_a: f32,
    env: f32,
    gain: f32,
    tape_lp: [f32; 2],
    tape_a: f32,
    dc: [[f32; 2]; 2],
    // pesos do caráter
    w_tube: f32,
    w_tape: f32,
    w_trafo: f32,
    makeup: f32,
}

impl Warmth {
    pub fn new(sample_rate: f32) -> Self {
        let mut w = Self {
            sr: sample_rate,
            amount: 0.0,
            character: 0,
            bass_mono: 0.0,
            cur: (-1.0, 255, -1.0),
            body: Bq::peak(sample_rate, 220.0, 0.0, 0.7),
            bump: Bq::shelf(sample_rate, 90.0, 0.0, false),
            top: Bq::shelf(sample_rate, 8000.0, 0.0, true),
            side_hp: Bq::hp(sample_rate, 150.0),
            lo: [[0.0; 2]; 2],
            lo_a: 1.0 - (-TAU * 150.0 / sample_rate).exp(),
            env: 0.0,
            gain: 1.0,
            tape_lp: [0.0; 2],
            tape_a: 0.0,
            dc: [[0.0; 2]; 2],
            w_tube: 0.0,
            w_tape: 0.0,
            w_trafo: 0.0,
            makeup: 1.0,
        };
        w.configure();
        w
    }

    fn configure(&mut self) {
        let a = self.amount.clamp(0.0, 1.0);
        let (tube, tape, trafo) = match self.character {
            1 => (0.45, 1.0, 0.5),
            2 => (0.5, 0.4, 1.0),
            _ => (1.0, 0.45, 0.5),
        };
        self.w_tube = tube * a;
        self.w_tape = tape * a;
        self.w_trafo = trafo * a;
        let sr = self.sr;
        self.body.retune(Bq::peak(sr, 210.0, 3.5 * a, 0.65));
        self.bump.retune(Bq::shelf(sr, 95.0, (1.6 + 1.6 * trafo) * a, false));
        self.top.retune(Bq::shelf(sr, 7000.0, -(2.0 + 2.2 * tape) * a, true));
        // fita: passa-baixas suave (20 kHz -> ~11 kHz)
        let fc = 20_000.0 - 9_000.0 * self.w_tape;
        self.tape_a = (-TAU * fc.min(sr * 0.45) / sr).exp();
        // compensação aproximada do volume que o corpo e o bump acrescentam
        self.makeup = 10f32.powf(-(0.5 * a) / 20.0);
        self.cur = (self.amount, self.character, self.bass_mono);
    }

    fn rest(&mut self, l: &mut [f32], r: &mut [f32]) {
        let n = l.len().min(r.len());
        let sr = self.sr;
        let comp_att = 1.0 - (-1.0 / (0.03 * sr)).exp();
        let comp_rel = 1.0 - (-1.0 / (0.25 * sr)).exp();
        let mono = self.bass_mono.clamp(0.0, 1.0);
        for i in 0..n {
            let mut x = [l[i], r[i]];
            // 1. corpo e bump
            for c in 0..2 {
                x[c] = self.bump.run(c, self.body.run(c, x[c]));
            }
            // 5. graves no centro (separa < 150 Hz, junta os dois lados)
            let mut lows = [0f32; 2];
            for c in 0..2 {
                let s = &mut self.lo[c];
                s[0] += (x[c] - s[0]) * self.lo_a;
                s[1] += (s[0] - s[1]) * self.lo_a;
                lows[c] = s[1];
            }
            if mono > 0.0 {
                // lados (L-R) sem graves: o grave fica só no meio
                let mid = 0.5 * (x[0] + x[1]);
                let side = 0.5 * (x[0] - x[1]);
                let sh = self.side_hp.run(0, side);
                let side = side + (sh - side) * mono;
                x = [mid + side, mid - side];
                let lm = 0.5 * (lows[0] + lows[1]);
                lows = [lows[0] + (lm - lows[0]) * mono, lows[1] + (lm - lows[1]) * mono];
            }
            // 4a. fita: compressor suave pelo nível (RMS curto), 1,3:1 acima de ~-24 dBFS
            let lvl = (x[0] * x[0] + x[1] * x[1]) * 0.5;
            let k = if lvl > self.env { comp_att } else { comp_rel };
            self.env += (lvl - self.env) * k;
            let rms = self.env.sqrt().max(1e-6);
            let thr = 0.063;
            let red = if rms > thr { (rms / thr).powf(-(1.0 - 1.0 / 1.35) * self.w_tape) } else { 1.0 };
            self.gain += (red - self.gain) * 0.002;
            for c in 0..2 {
                let mut y = x[c] * self.gain;
                // 2. transformador: satura só os graves (cúbica suave, sem serrilhado alto)
                if self.w_trafo > 0.0 {
                    let lo = lows[c] * self.gain;
                    let d = 1.8 * self.w_trafo;
                    let sat = (lo * (1.0 + d)).clamp(-1.5, 1.5);
                    let sat = (sat - sat * sat * sat / 6.75) / (1.0 + d) * (1.0 + 0.15 * d);
                    y += sat - lo;
                }
                // 3. válvula: 2ª harmônica proporcional ao nível (x²) e 3ª só nos picos
                if self.w_tube > 0.0 {
                    let e = 0.6 * self.w_tube;
                    y = y + e * y * y - 0.12 * e * y * y * y;
                }
                // 4b. fita: topo arredondado
                if self.w_tape > 0.0 {
                    self.tape_lp[c] = y + (self.tape_lp[c] - y) * self.tape_a;
                    y = self.tape_lp[c];
                }
                y = self.top.run(c, y);
                // tira a corrente contínua que a válvula cria
                let dcs = &mut self.dc[c];
                let hp = y - dcs[0] + 0.9995 * dcs[1];
                dcs[0] = y;
                dcs[1] = if hp.abs() < 1e-20 { 0.0 } else { hp };
                x[c] = hp * self.makeup;
            }
            l[i] = x[0];
            r[i] = x[1];
        }
    }

    /// Processa no lugar. Com `amount` 0 e graves no centro 0 não mexe no sinal.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if self.cur != (self.amount, self.character, self.bass_mono) {
            self.configure();
        }
        if self.amount <= 0.0 && self.bass_mono <= 0.0 {
            return;
        }
        self.rest(l, r);
    }
}

#[allow(dead_code)]
fn _pi() -> f32 {
    PI
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn mag(x: &[f32], f: f32) -> f32 {
        let (mut a, mut b) = (0f32, 0f32);
        for (i, v) in x.iter().enumerate() {
            let p = TAU * f * i as f32 / SR;
            a += v * p.sin();
            b += v * p.cos();
        }
        (a * a + b * b).sqrt() / x.len() as f32
    }

    #[test]
    fn off_is_bit_exact() {
        let mut w = Warmth::new(SR);
        let x: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.01).sin() * 0.3).collect();
        let (mut l, mut r) = (x.clone(), x.clone());
        w.process(&mut l, &mut r);
        assert_eq!(l, x);
    }

    #[test]
    fn adds_even_harmonics_that_grow_with_level_and_keeps_loudness() {
        for ch in 0..3u8 {
            let h2 = |amp: f32| {
                let mut w = Warmth::new(SR);
                w.amount = 0.6;
                w.character = ch;
                let x: Vec<f32> = (0..48_000).map(|i| (TAU * 440.0 * i as f32 / SR).sin() * amp).collect();
                let (mut l, mut r) = (x.clone(), x.clone());
                w.process(&mut l, &mut r);
                let s = &l[24_000..];
                let rms_in = (x[24_000..].iter().map(|v| v * v).sum::<f32>() / 24_000.0).sqrt();
                let rms_out = (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt();
                (20.0 * (mag(s, 880.0) / mag(s, 440.0)).log10(), 20.0 * (rms_out / rms_in).log10())
            };
            let (soft, g1) = h2(0.05);
            let (loud, g2) = h2(0.4);
            assert!(loud > soft + 10.0, "{ch}: {soft} {loud}");
            assert!(loud < -20.0 && loud > -45.0, "{ch}: 2ª harmônica forte demais ou fraca: {loud}");
            assert!(g1.abs() < 3.0 && g2.abs() < 3.5, "{ch}: volume {g1} {g2}");
        }
    }

    #[test]
    fn bass_goes_to_the_center() {
        let mut w = Warmth::new(SR);
        w.amount = 0.0001;
        w.bass_mono = 1.0;
        // grave só na esquerda: depois sai nos dois lados
        let l0: Vec<f32> = (0..48_000).map(|i| (TAU * 60.0 * i as f32 / SR).sin() * 0.3).collect();
        let (mut l, mut r) = (l0.clone(), vec![0f32; 48_000]);
        w.process(&mut l, &mut r);
        let ml = mag(&l[24_000..], 60.0);
        let mr = mag(&r[24_000..], 60.0);
        assert!(mr > ml * 0.7, "{ml} {mr}");
    }
}
