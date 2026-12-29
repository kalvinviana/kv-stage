//! Peças de conta: filtros, LFO e linha de atraso.

use super::*;

// ---------------------------------------------------------------- peças básicas

#[inline]
pub(super) fn flush(x: f32) -> f32 {
    if x.abs() < 1e-20 {
        0.0
    } else {
        x
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Lfo {
    pub(super) phase: f32,
}

impl Lfo {
    #[inline]
    pub(super) fn tick(&mut self, hz: f32, sr: f32) -> f32 {
        self.phase += hz / sr;
        if self.phase >= 1.0 {
            self.phase -= 1.0;
        }
        self.phase
    }
}

#[inline]
pub(super) fn sin1(ph: f32) -> f32 {
    crate::fastmath::sin_turns(ph)
}

#[inline]
pub(super) fn tri1(ph: f32) -> f32 {
    let p = ph.rem_euclid(1.0);
    if p < 0.5 {
        4.0 * p - 1.0
    } else {
        3.0 - 4.0 * p
    }
}

/// Linha de atraso circular de `n` amostras. As 3 primeiras amostras são repetidas depois do
/// fim (`buf[n..n + 3]`), para a leitura cúbica pegar 4 vizinhas seguidas sem testar a volta.
pub(super) struct Delay {
    pub(super) buf: Vec<f32>,
    pub(super) n: usize,
    pub(super) w: usize,
}

impl Delay {
    pub(super) fn new(n: usize) -> Self {
        let n = n.max(4);
        Self { buf: vec![0.0; n + 3], n, w: 0 }
    }
    #[inline]
    pub(super) fn push(&mut self, x: f32) {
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
    pub(super) fn read(&self, d: f32) -> f32 {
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
    pub(super) fn read_fixed(&self, (off, t): (usize, f32)) -> f32 {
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
    pub(super) fn fixed(&self, d: f32) -> (usize, f32) {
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
    pub(super) fn tap(&self, d: usize) -> f32 {
        let n = self.n;
        let j = self.w + n - 1 - d.min(n - 1);
        self.buf[if j >= n { j - n } else { j }]
    }
    pub(super) fn clear(&mut self) {
        self.buf.fill(0.0);
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Biquad {
    pub(super) b0: f32,
    pub(super) b1: f32,
    pub(super) b2: f32,
    pub(super) a1: f32,
    pub(super) a2: f32,
    pub(super) z1: f32,
    pub(super) z2: f32,
}

impl Biquad {
    pub(super) fn flat() -> Self {
        Self { b0: 1.0, ..Default::default() }
    }
    pub(super) fn set(&mut self, b: [f64; 3], a: [f64; 3]) {
        self.b0 = (b[0] / a[0]) as f32;
        self.b1 = (b[1] / a[0]) as f32;
        self.b2 = (b[2] / a[0]) as f32;
        self.a1 = (a[1] / a[0]) as f32;
        self.a2 = (a[2] / a[0]) as f32;
    }
    pub(super) fn lp(sr: f32, f: f32, q: f32) -> Self {
        let mut s = Self::flat();
        let w = 2.0 * std::f64::consts::PI * f64::from(f.min(sr * 0.45)) / f64::from(sr);
        let al = w.sin() / (2.0 * f64::from(q));
        let c = w.cos();
        s.set([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]);
        s
    }
    pub(super) fn hp(sr: f32, f: f32, q: f32) -> Self {
        let mut s = Self::flat();
        let w = 2.0 * std::f64::consts::PI * f64::from(f.min(sr * 0.45)) / f64::from(sr);
        let al = w.sin() / (2.0 * f64::from(q));
        let c = w.cos();
        s.set([(1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]);
        s
    }
    pub(super) fn peak(sr: f32, f: f32, db: f32, q: f32) -> Self {
        let mut s = Self::flat();
        let a = 10f64.powf(f64::from(db) / 40.0);
        let w = 2.0 * std::f64::consts::PI * f64::from(f.min(sr * 0.45)) / f64::from(sr);
        let al = w.sin() / (2.0 * f64::from(q));
        let c = w.cos();
        s.set([1.0 + al * a, -2.0 * c, 1.0 - al * a], [1.0 + al / a, -2.0 * c, 1.0 - al / a]);
        s
    }
    pub(super) fn shelf(sr: f32, f: f32, db: f32, high: bool) -> Self {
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
    pub(super) fn retune(&mut self, o: Biquad) {
        self.b0 = o.b0;
        self.b1 = o.b1;
        self.b2 = o.b2;
        self.a1 = o.a1;
        self.a2 = o.a2;
    }
    #[inline]
    pub(super) fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = flush(self.b1 * x - self.a1 * y + self.z2);
        self.z2 = flush(self.b2 * x - self.a2 * y);
        y
    }
}

/// Filtro de estado variável (Simper), bom para varrer a frequência a cada amostra.
#[derive(Clone, Copy, Default)]
pub(super) struct Svf {
    pub(super) ic1: f32,
    pub(super) ic2: f32,
}

impl Svf {
    /// devolve (passa-baixas, passa-banda, passa-altas)
    #[inline]
    pub(super) fn run(&mut self, x: f32, f: f32, q: f32, sr: f32) -> (f32, f32, f32) {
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
pub(super) struct OnePole {
    pub(super) y: f32,
}

impl OnePole {
    #[inline]
    pub(super) fn lp(&mut self, x: f32, a: f32) -> f32 {
        self.y = flush(x + (self.y - x) * a);
        self.y
    }
}

pub(super) fn pole(sr: f32, hz: f32) -> f32 {
    (-TAU * hz / sr).exp()
}

/// passa-tudo de 1ª ordem (phaser, vibe, mola)
#[derive(Clone, Copy, Default)]
pub(super) struct Ap1 {
    pub(super) x1: f32,
    pub(super) y1: f32,
}

impl Ap1 {
    #[inline]
    pub(super) fn run(&mut self, x: f32, a: f32) -> f32 {
        let y = a * x + self.x1 - a * self.y1;
        self.x1 = x;
        self.y1 = flush(y);
        y
    }
}

#[inline]
pub(super) fn ap_coef(f: f32, sr: f32) -> f32 {
    let t = (PI * f.clamp(5.0, sr * 0.45) / sr).tan();
    (t - 1.0) / (t + 1.0)
}
