//! REALISMO na mixagem: o que tira o som de "teclado barato" depois dos motores.
//!
//! 1. Estéreo: o grave (abaixo de ~130 Hz) fica no centro; em cima dele, primeiras reflexões
//!    curtas (5 a 40 ms, como uma sala pequena), diferentes de cada lado. É o que falta aos motores
//!    que saem secos e em mono. Não é um reverb: não deixa cauda.
//! 2. Cor: um pouco mais de médio-grave (200 a 500 Hz, onde o som "enche") e de presença (acima
//!    de uns 2 kHz).
//!
//! Tudo aqui é linear, de propósito: a primeira versão passava a mixagem por duas curvas de
//! saturação e somava 20% de distorção aos acordes. Harmônico novo só se cria em cada nota
//! separada (`enche_grave` em `synth.rs`).
//!
//! Em mono nada some: as reflexões de cada lado têm tempos diferentes e não são o inverso uma da
//! outra. `amount` 0 = sinal intacto.

use std::f32::consts::TAU;

/// (tempo em ms, volume, lado de onde lê: 0 o mesmo, 1 o outro)
const REFLEXOS: [[(f32, f32, usize); 6]; 2] = [
    [(5.3, 0.50, 1), (9.7, 0.46, 0), (14.9, -0.38, 1), (21.7, 0.34, 0), (29.3, -0.26, 1), (38.9, 0.20, 0)],
    [(6.1, 0.48, 1), (11.3, -0.44, 0), (16.7, 0.40, 1), (24.1, 0.30, 0), (32.3, 0.26, 1), (36.7, -0.22, 0)],
];
/// buffer: 40 ms a 192 kHz cabem
const N: usize = 8192;

#[derive(Clone, Copy, Default)]
struct Um(f32);
impl Um {
    #[inline]
    fn lp(&mut self, x: f32, k: f32) -> f32 {
        self.0 += (x - self.0) * k;
        if self.0.abs() < 1e-20 {
            self.0 = 0.0;
        }
        self.0
    }
}

pub struct Corpo {
    sr: f32,
    pub amount: f32,
    buf: [Vec<f32>; 2],
    w: usize,
    tap: [[usize; 6]; 2],
    entra: [Um; 2],
    sai: [Um; 2],
    lado: [Um; 2],
    cor: [[Um; 3]; 2],
    parado: u32,
}

impl Corpo {
    pub fn new(sr: f32) -> Self {
        Self {
            sr,
            amount: 0.0,
            buf: [vec![0.0; N], vec![0.0; N]],
            w: 0,
            tap: REFLEXOS.map(|r| r.map(|(ms, _, _)| ((ms * sr / 1000.0) as usize).min(N - 1))),
            entra: Default::default(),
            sai: Default::default(),
            lado: Default::default(),
            cor: Default::default(),
            parado: 0,
        }
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if self.amount <= 0.0 {
            return;
        }
        let k = |f: f32| 1.0 - (-TAU * f / self.sr).exp();
        let (k_lado, k_in, k_out) = (k(130.0), k(170.0), k(5200.0));
        let refl = 0.30 * self.amount;
        let (k_a, k_b, k_p) = (k(180.0), k(550.0), k(2200.0));
        let (corpo, presenca) = (0.35 * self.amount, 0.45 * self.amount);
        for i in 0..l.len().min(r.len()) {
            let mut x = [l[i], r[i]];
            if x[0].abs() < 1e-9 && x[1].abs() < 1e-9 {
                self.parado = self.parado.saturating_add(1);
                if self.parado > 2 * N as u32 {
                    continue;
                }
            } else {
                self.parado = 0;
            }
            // grave no centro (passa-altas de 12 dB/oitava no lado)
            let m = 0.5 * (x[0] + x[1]);
            let s0 = 0.5 * (x[0] - x[1]);
            let s1 = s0 - self.lado[0].lp(s0, k_lado);
            let s = s1 - self.lado[1].lp(s1, k_lado);
            let s = s0 + (s - s0) * self.amount;
            x = [m + s, m - s];
            for c in 0..2 {
                self.buf[c][self.w] = x[c] - self.entra[c].lp(x[c], k_in);
            }
            for c in 0..2 {
                let mut y = 0.0;
                for (j, &(_, g, de)) in REFLEXOS[c].iter().enumerate() {
                    y += g * self.buf[c ^ de][(self.w + N - self.tap[c][j]) % N];
                }
                let y = self.sai[c].lp(y, k_out);
                let e = &mut self.cor[c];
                // banda larga em volta de 300 Hz
                let b = x[c] - e[0].lp(x[c], k_a);
                let b = e[1].lp(b, k_b);
                let p = x[c] - e[2].lp(x[c], k_p);
                x[c] += refl * y + corpo * b + presenca * p;
            }
            self.w = (self.w + 1) % N;
            l[i] = x[0];
            r[i] = x[1];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn passa(amount: f32, f: f32, lado: f32) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
        let mut c = Corpo::new(SR);
        c.amount = amount;
        let x: Vec<f32> = (0..48_000).map(|i| 0.3 * (TAU * f * i as f32 / SR).sin()).collect();
        let (mut l, mut r) = (x.clone(), x.iter().map(|v| v * lado).collect::<Vec<_>>());
        c.process(&mut l, &mut r);
        (x, l, r)
    }
    fn rms(x: impl Iterator<Item = f32>) -> f32 {
        let (s, n) = x.fold((0.0, 0), |(s, n), v| (s + v * v, n + 1));
        (s / n as f32).sqrt()
    }

    #[test]
    fn desligado_nao_mexe() {
        let (x, l, r) = passa(0.0, 440.0, 1.0);
        assert!(l == x && r == x);
    }

    /// Uma nota pura sai pura: nada de harmônico novo na mixagem.
    #[test]
    fn nao_distorce() {
        for f in [60.0, 440.0, 3000.0] {
            let (_, l, _) = passa(1.0, f, 1.0);
            let y = &l[24_000..];
            let mag = |h: f32| {
                let (a, b) = y.iter().enumerate().fold((0f64, 0f64), |(a, b), (i, v)| {
                    let p = std::f64::consts::TAU * h as f64 * i as f64 / SR as f64;
                    (a + *v as f64 * p.sin(), b + *v as f64 * p.cos())
                });
                (a * a + b * b).sqrt()
            };
            for h in [2.0, 3.0, 5.0] {
                assert!(mag(f * h) < 1e-3 * mag(f), "{f} Hz, harmônico {h}");
            }
        }
    }

    #[test]
    fn grave_fica_no_centro_e_a_soma_mono_nao_some() {
        // 50 Hz só de um lado: a diferença entre os lados cai muito
        let (_, l, r) = passa(1.0, 50.0, 0.0);
        let lado = rms(l[24_000..].iter().zip(&r[24_000..]).map(|(a, b)| 0.5 * (a - b)));
        let meio = rms(l[24_000..].iter().zip(&r[24_000..]).map(|(a, b)| 0.5 * (a + b)));
        assert!(lado < meio * 0.25, "{lado} {meio}");
        for f in [110.0, 220.0, 523.0, 1000.0, 2100.0, 4000.0] {
            let (x, l, r) = passa(1.0, f, 1.0);
            let mono = rms(l[24_000..].iter().zip(&r[24_000..]).map(|(a, b)| 0.5 * (a + b)));
            let db = 20.0 * (mono / rms(x[24_000..].iter().copied())).log10();
            assert!(db.abs() < 4.0, "{f} Hz: {db} dB em mono");
        }
    }
}
