//! CALOR (versão 2): deixa o som quente acrescentando, sem tirar nada.
//!
//! A primeira versão "esquentava" cortando agudos: soava abafada e com menos volume. Esta
//! não corta o topo. O calor vem do que falta ao som calculado:
//! 1. corpo: médios-graves (~200 Hz) e grave (~110 Hz) um pouco mais cheios;
//! 2. gordura: a faixa de 80 a 1100 Hz passa, em paralelo, por uma válvula (saturação
//!    assimétrica) que devolve harmônicos nos médios, a "carne" do som. O sinal original
//!    continua inteiro, inclusive os agudos;
//! 3. peso: compressão em paralelo (como nos estúdios): a cauda das notas e os toques fracos
//!    ganham densidade sem achatar o ataque;
//! 4. graves no centro (abaixo de ~150 Hz).
//!
//! `amount` 0 = desligado (sinal intacto). `character`: 0 válvula (mais gordura nos médios),
//! 1 fita (mais peso, topo levemente arredondado), 2 transformador (gordura mais no grave).

use std::f32::consts::TAU;

#[derive(Clone, Copy, Default)]
struct Bq {
    b: [f32; 3],
    a: [f32; 2],
    z: [[f32; 2]; 2],
}

impl Bq {
    fn norm(b0: f32, b1: f32, b2: f32, a0: f32, a1: f32, a2: f32) -> Self {
        Self { b: [b0 / a0, b1 / a0, b2 / a0], a: [a1 / a0, a2 / a0], z: [[0.0; 2]; 2] }
    }
    fn peak(sr: f32, f: f32, db: f32, q: f32) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = TAU * f / sr;
        let al = w.sin() / (2.0 * q);
        let c = w.cos();
        Self::norm(1.0 + al * a, -2.0 * c, 1.0 - al * a, 1.0 + al / a, -2.0 * c, 1.0 - al / a)
    }
    fn lp(sr: f32, f: f32, q: f32) -> Self {
        let w = TAU * f / sr;
        let al = w.sin() / (2.0 * q);
        let c = w.cos();
        Self::norm((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0, 1.0 + al, -2.0 * c, 1.0 - al)
    }
    fn hp(sr: f32, f: f32, q: f32) -> Self {
        let w = TAU * f / sr;
        let al = w.sin() / (2.0 * q);
        let c = w.cos();
        Self::norm((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0, 1.0 + al, -2.0 * c, 1.0 - al)
    }
    fn high_shelf(sr: f32, f: f32, db: f32) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = TAU * f / sr;
        let c = w.cos();
        let sa = 2.0 * a.sqrt() * w.sin() / 2.0 * std::f32::consts::SQRT_2;
        Self::norm(
            a * ((a + 1.0) + (a - 1.0) * c + sa),
            -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
            a * ((a + 1.0) + (a - 1.0) * c - sa),
            (a + 1.0) - (a - 1.0) * c + sa,
            2.0 * ((a - 1.0) - (a + 1.0) * c),
            (a + 1.0) - (a - 1.0) * c - sa,
        )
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
    low: Bq,
    band_hp: Bq,
    band_lp: Bq,
    top: Bq,
    side_hp: Bq,
    env: f32,
    dc: [[f32; 2]; 2],
    drive: f32,
    fat_mix: f32,
    par_mix: f32,
    soft_top: bool,
    /// simulação das ferramentas de teste: os dois canais juntos (0 = como sempre)
    pub simd: u8,
}

impl Warmth {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate;
        let mut w = Self {
            sr,
            amount: 0.0,
            character: 0,
            bass_mono: 0.0,
            cur: (-1.0, 255, -1.0),
            body: Bq::peak(sr, 200.0, 0.0, 0.7),
            low: Bq::peak(sr, 110.0, 0.0, 0.8),
            band_hp: Bq::hp(sr, 80.0, 0.7),
            band_lp: Bq::lp(sr, 900.0, 0.7),
            top: Bq::high_shelf(sr, 10_000.0, 0.0),
            side_hp: Bq::hp(sr, 150.0, std::f32::consts::FRAC_1_SQRT_2),
            env: 0.0,
            dc: [[0.0; 2]; 2],
            drive: 1.0,
            fat_mix: 0.0,
            par_mix: 0.0,
            soft_top: false,
            simd: 0,
        };
        w.configure();
        w
    }

    fn configure(&mut self) {
        let a = self.amount.clamp(0.0, 1.0);
        let sr = self.sr;
        // (gordura, peso, grave, faixa da gordura)
        let (fat, weight, low, band) = match self.character {
            1 => (0.6, 1.0, 1.0, (80.0, 900.0)),
            2 => (0.8, 0.6, 1.6, (50.0, 450.0)),
            _ => (1.0, 0.6, 1.0, (90.0, 1100.0)),
        };
        self.body.retune(Bq::peak(sr, 200.0, 3.0 * a, 0.7));
        self.low.retune(Bq::peak(sr, 110.0, 2.0 * low * a, 0.8));
        self.band_hp.retune(Bq::hp(sr, band.0, 0.7));
        self.band_lp.retune(Bq::lp(sr, band.1, 0.7));
        self.soft_top = self.character == 1;
        self.top.retune(Bq::high_shelf(sr, 10_000.0, if self.soft_top { -1.0 * a } else { 0.0 }));
        self.drive = 1.0 + 9.0 * a;
        self.fat_mix = 1.1 * fat * a;
        self.par_mix = 0.55 * weight * a;
        self.cur = (self.amount, self.character, self.bass_mono);
    }

    /// Processa no lugar. Com `amount` 0 e graves no centro 0 não mexe no sinal.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if self.cur != (self.amount, self.character, self.bass_mono) {
            self.configure();
        }
        if self.amount <= 0.0 && self.bass_mono <= 0.0 {
            return;
        }
        let n = l.len().min(r.len());
        let sr = self.sr;
        let att = 1.0 - (-1.0 / (0.015 * sr)).exp();
        let rel = 1.0 - (-1.0 / (0.25 * sr)).exp();
        let mono = self.bass_mono.clamp(0.0, 1.0);
        let on = self.amount > 0.0;
        let tb_bias = crate::fastmath::tanh64(0.3);
        #[cfg(target_arch = "x86_64")]
        if self.simd != 0 && on && mono <= 0.0 {
            return self.process_simd(&mut l[..n], &mut r[..n], att, rel, tb_bias);
        }
        for i in 0..n {
            let mut x = [l[i], r[i]];
            if mono > 0.0 {
                // lados (L-R) sem graves: o grave fica só no meio
                let mid = 0.5 * (x[0] + x[1]);
                let side = 0.5 * (x[0] - x[1]);
                let sh = self.side_hp.run(0, side);
                let side = side + (sh - side) * mono;
                x = [mid + side, mid - side];
            }
            if on {
                // peso: compressor forte que entra em paralelo (o original continua inteiro)
                let lvl = 0.5 * (x[0] * x[0] + x[1] * x[1]);
                let k = if lvl > self.env { att } else { rel };
                self.env += (lvl - self.env) * k;
                let rms = self.env.sqrt().max(1e-6);
                let thr = 0.02; // ~ -34 dBFS
                // ganho do compressor 4:1, de volta a +6 dB (soma só o que ele acrescenta)
                let g = if rms > thr { (rms / thr).powf(-0.75) } else { 1.0 };
                let par = (2.0 * g - 1.0).max(0.0) * self.par_mix * 0.5;
                for c in 0..2 {
                    let dry = x[c];
                    // corpo
                    let mut y = self.low.run(c, self.body.run(c, dry));
                    // gordura: médios-graves por uma válvula, em paralelo
                    let band = self.band_lp.run(c, self.band_hp.run(c, dry));
                    let u = band * self.drive;
                    let bias = 0.3f32;
                    let sat = crate::fastmath::tanh_offset(u, bias, tb_bias) / self.drive;
                    y += (sat - band) * self.fat_mix;
                    // peso
                    y += dry * par;
                    if self.soft_top {
                        y = self.top.run(c, y);
                    }
                    // tira a corrente contínua que a válvula cria
                    let d = &mut self.dc[c];
                    let hp = y - d[0] + 0.9995 * d[1];
                    d[0] = y;
                    d[1] = if hp.abs() < 1e-20 { 0.0 } else { hp };
                    x[c] = hp;
                }
            }
            l[i] = x[0];
            r[i] = x[1];
        }
    }
}

#[cfg(target_arch = "x86_64")]
impl Warmth {
    /// SIMULAÇÃO: o `process` com os dois canais juntos (som igual bit a bit).
    fn process_simd(&mut self, l: &mut [f32], r: &mut [f32], att: f32, rel: f32, tb: f64) {
        use crate::simd::{limpa, Bi2, Vf, F4};
        let c = F4::s;
        let mut f = [&self.low, &self.body, &self.band_lp, &self.band_hp, &self.top].map(|q| Bi2::novo(q.b, q.a, q.z));
        let (mut d0, mut d1) = (F4::par([self.dc[0][0], self.dc[1][0]]), F4::par([self.dc[0][1], self.dc[1][1]]));
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let x = [*a, *b];
            let lvl = 0.5 * (x[0] * x[0] + x[1] * x[1]);
            let k = if lvl > self.env { att } else { rel };
            self.env += (lvl - self.env) * k;
            let rms = self.env.sqrt().max(1e-6);
            let thr = 0.02;
            let g = if rms > thr { (rms / thr).powf(-0.75) } else { 1.0 };
            let par = (2.0 * g - 1.0).max(0.0) * self.par_mix * 0.5;
            let dry = F4::par(x);
            let y = f[1].run(dry);
            let mut y = f[0].run(y);
            let q = f[3].run(dry);
            let band = f[2].run(q);
            let sat = (band * c(self.drive)).tanh_offset(0.3, tb) / c(self.drive);
            y = y + (sat - band) * c(self.fat_mix);
            y = y + dry * c(par);
            if self.soft_top {
                y = f[4].run(y);
            }
            let hp = y - d0 + c(0.9995) * d1;
            d0 = y;
            d1 = limpa(hp);
            [*a, *b] = hp.lr();
        }
        for (q, e) in [&mut self.low, &mut self.body, &mut self.band_lp, &mut self.band_hp, &mut self.top].into_iter().zip(&f) {
            q.z = e.estado();
        }
        let (p, q) = (d0.lr(), d1.lr());
        self.dc = [[p[0], q[0]], [p[1], q[1]]];
    }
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
    fn adds_harmonics_in_the_mids_and_keeps_the_highs() {
        for ch in 0..3u8 {
            let run = |amp: f32| {
                let mut w = Warmth::new(SR);
                w.amount = 0.5;
                w.character = ch;
                let x: Vec<f32> = (0..48_000)
                    .map(|i| {
                        let t = i as f32 / SR;
                        ((TAU * 220.0 * t).sin() + 0.3 * (TAU * 6000.0 * t).sin()) * amp
                    })
                    .collect();
                let (mut l, mut r) = (x.clone(), x.clone());
                w.process(&mut l, &mut r);
                let s = &l[24_000..];
                let xi = &x[24_000..];
                let h = 20.0 * ((mag(s, 440.0) + mag(s, 660.0)) / mag(s, 220.0)).log10();
                let hi = 20.0 * (mag(s, 6000.0) / mag(xi, 6000.0)).log10();
                (h, hi)
            };
            let (soft, hi1) = run(0.03);
            let (loud, hi2) = run(0.3);
            assert!(loud > -32.0 && loud < -8.0, "{ch}: harmônicos {loud}");
            assert!(loud > soft, "{ch}: {soft} {loud}");
            assert!(hi1 > -1.2 && hi2 > -1.2, "{ch}: agudo {hi1} {hi2}");
        }
    }

    #[test]
    fn soft_notes_gain_weight() {
        let mut w = Warmth::new(SR);
        w.amount = 0.5;
        let x: Vec<f32> = (0..48_000).map(|i| (TAU * 300.0 * i as f32 / SR).sin() * 0.03).collect();
        let (mut l, mut r) = (x.clone(), x.clone());
        w.process(&mut l, &mut r);
        let db = 20.0 * (mag(&l[24_000..], 300.0) / mag(&x[24_000..], 300.0)).log10();
        assert!(db > 1.0 && db < 7.0, "{db}");
    }

    #[test]
    fn bass_goes_to_the_center() {
        let mut w = Warmth::new(SR);
        w.bass_mono = 1.0;
        let l0: Vec<f32> = (0..48_000).map(|i| (TAU * 60.0 * i as f32 / SR).sin() * 0.3).collect();
        let (mut l, mut r) = (l0.clone(), vec![0f32; 48_000]);
        w.process(&mut l, &mut r);
        assert!(mag(&r[24_000..], 60.0) > mag(&l[24_000..], 60.0) * 0.7);
    }
}
