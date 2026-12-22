//! Sobreamostragem 4x para os estágios não lineares (saturação, FM, circuitos).
//!
//! Dois estágios de meia banda (FIR de fase linear com janela de Kaiser): 4x -> 2x e 2x -> 1x.
//! O de 2x -> 1x deixa passar até 20 kHz e corta a partir de 28 kHz (o que dobra cai acima de
//! 20 kHz); o de 4x -> 2x corta a partir de 76 kHz. Rejeição ~90 dB. Só os coeficientes
//! ímpares são diferentes de zero (meia banda), então custa pouco.
//!
//! Atraso de subir e descer (amostras na taxa base, inteiro): `LATENCY` (4x) e `LATENCY2` (2x).

use std::sync::OnceLock;

/// SIMULAÇÃO: os mesmos filtros em 4 ou 8 vozes de uma vez (ver `synth_simd.rs`).
#[cfg(target_arch = "x86_64")]
#[path = "oversample_simd.rs"]
pub(crate) mod simd;

/// metade do comprimento (ímpar) de cada estágio: 2x->1x e 4x->2x
const M1: usize = 31;
const M2: usize = 11;

fn bessel_i0(x: f64) -> f64 {
    let (mut s, mut t) = (1.0, 1.0);
    for k in 1..40 {
        t *= (x / (2.0 * k as f64)).powi(2);
        s += t;
    }
    s
}

/// Coeficientes ímpares (h[1], h[3], ...) de um meia banda com metade `m`; h[0] = 0,5.
fn halfband(m: usize, beta: f64) -> Vec<f32> {
    let mut c = Vec::new();
    let i0b = bessel_i0(beta);
    for k in (1..=m).step_by(2) {
        let x = k as f64;
        let sinc = (std::f64::consts::PI * x / 2.0).sin() / (std::f64::consts::PI * x);
        let r = x / (m as f64 + 1.0);
        let w = bessel_i0(beta * (1.0 - r * r).max(0.0).sqrt()) / i0b;
        c.push((sinc * w) as f32);
    }
    c
}

/// número de coeficientes ímpares de cada estágio
const N1: usize = (M1 + 1) / 2;
const N2: usize = (M2 + 1) / 2;

struct Coefs {
    c1: [f32; N1],
    c2: [f32; N2],
}

fn coefs() -> &'static Coefs {
    static C: OnceLock<Coefs> = OnceLock::new();
    C.get_or_init(|| {
        let (v1, v2) = (halfband(M1, 9.0), halfband(M2, 9.0));
        let mut c = Coefs { c1: [0.0; N1], c2: [0.0; N2] };
        c.c1.copy_from_slice(&v1);
        c.c2.copy_from_slice(&v2);
        c
    })
}

/// Prepara os coeficientes fora da thread de áudio.
pub fn warm_up() {
    let _ = coefs();
}

/// Linha de atraso de `L` amostras com escrita dobrada (`D` = 2L): as últimas L amostras ficam
/// sempre contíguas, a leitura não precisa de módulo nem de desvio.
#[derive(Clone, Copy)]
struct Line<const L: usize, const D: usize> {
    buf: [f32; D],
    w: usize,
}

impl<const L: usize, const D: usize> Default for Line<L, D> {
    fn default() -> Self {
        Self { buf: [0.0; D], w: 0 }
    }
}

impl<const L: usize, const D: usize> Line<L, D> {
    #[inline]
    fn push(&mut self, x: f32) {
        self.w = if self.w == 0 { L - 1 } else { self.w - 1 };
        self.buf[self.w] = x;
        self.buf[self.w + L] = x;
    }
    /// as últimas L amostras (0 = a mais nova)
    #[inline]
    fn last(&self) -> &[f32; L] {
        self.buf[self.w..self.w + L].try_into().unwrap()
    }
}

/// meia banda de metade `M` com os `N` coeficientes ímpares, sobre as amostras `s`
/// (0 = a mais nova; centro em M)
#[inline]
fn hb<const L: usize, const N: usize>(s: &[f32; L], c: &[f32; N]) -> f32 {
    let m = 2 * N - 1;
    let mut y = 0.5 * s[m];
    for j in 0..N {
        let k = 2 * j + 1;
        y += c[j] * (s[m - k] + s[m + k]);
    }
    y
}

/// interpolação 2x polifásica de meia banda: guarda só as amostras reais; a fase "par" é a
/// soma dos coeficientes ímpares e a "ímpar" é a amostra do centro (meio do filtro)
#[inline]
fn hb_up<const L: usize, const N: usize>(s: &[f32; L], c: &[f32; N]) -> [f32; 2] {
    // equivale ao meia banda sobre a sequência com zeros intercalados, centrada em 2N-1
    let h = N - 1;
    let mut y = 0.0;
    for j in 0..N {
        y += c[j] * (s[h - j] + s[h + 1 + j]);
    }
    [2.0 * y, s[h]]
}

const L1: usize = 2 * M1 + 2;
const L2: usize = 2 * M2 + 2;
const D1: usize = 2 * L1;
const D2: usize = 2 * L2;
/// interpolação: só as amostras reais (metade do comprimento)
const U1: usize = N1 * 2;
const U2: usize = N2 * 2;
const DU1: usize = 2 * U1;
const DU2: usize = 2 * U2;

/// atraso de subir e descer 4x, em amostras da taxa base
pub const LATENCY: f64 = (M1 + (M2 - 1) / 2) as f64;
/// atraso de subir e descer 2x (Os2), em amostras da taxa base
pub const LATENCY2: f64 = M1 as f64;

/// Decimação 4x -> 1x.
#[derive(Clone, Copy, Default)]
pub struct Down4 {
    a: Line<L2, D2>,
    b: Line<L1, D1>,
}

impl Down4 {
    /// Quatro amostras na taxa 4x -> uma na taxa base.
    #[inline]
    pub fn run(&mut self, x: [f32; 4]) -> f32 {
        // fases escolhidas para o atraso de subir e descer ser inteiro (ver LATENCY)
        let c = coefs();
        self.a.push(x[0]);
        let y0 = hb(self.a.last(), &c.c2);
        self.a.push(x[1]);
        self.a.push(x[2]);
        let y1 = hb(self.a.last(), &c.c2);
        self.a.push(x[3]);
        self.b.push(y0);
        self.b.push(y1);
        hb(self.b.last(), &c.c1)
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Interpolação 1x -> 4x (ganho 1).
#[derive(Clone, Copy, Default)]
pub struct Up4 {
    a: Line<U1, DU1>,
    b: Line<U2, DU2>,
}

impl Up4 {
    #[inline]
    pub fn run(&mut self, x: f32) -> [f32; 4] {
        let c = coefs();
        self.a.push(x);
        let e = hb_up(self.a.last(), &c.c1);
        self.b.push(e[0]);
        let o0 = hb_up(self.b.last(), &c.c2);
        self.b.push(e[1]);
        let o1 = hb_up(self.b.last(), &c.c2);
        [o0[0], o0[1], o1[0], o1[1]]
    }
}

/// Estágio não linear sem estado sobreamostrado 4x: interpola, aplica `f` nas 4 subamostras,
/// decima. Para um canal.
#[derive(Clone, Copy, Default)]
pub struct Os4 {
    up: Up4,
    down: Down4,
}

impl Os4 {
    #[inline]
    pub fn run(&mut self, x: f32, f: impl Fn(f32) -> f32) -> f32 {
        let u = self.up.run(x);
        self.down.run([f(u[0]), f(u[1]), f(u[2]), f(u[3])])
    }
}

/// Decimação 2x -> 1x (só o estágio de 20/28 kHz).
#[derive(Clone, Copy, Default)]
pub struct Down2 {
    b: Line<L1, D1>,
}

impl Down2 {
    #[inline]
    pub fn run(&mut self, x: [f32; 2]) -> f32 {
        // lê na fase da 1ª subamostra: subir e descer fica com atraso inteiro (M1 amostras),
        // sem o meio passo que faz os transientes tocarem com "ringing" alternado
        self.b.push(x[0]);
        let y = hb(self.b.last(), &coefs().c1);
        self.b.push(x[1]);
        y
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Interpolação 1x -> 2x (ganho 1).
#[derive(Clone, Copy, Default)]
pub struct Up2 {
    a: Line<U1, DU1>,
}

impl Up2 {
    #[inline]
    pub fn run(&mut self, x: f32) -> [f32; 2] {
        self.a.push(x);
        hb_up(self.a.last(), &coefs().c1)
    }
}

/// Estágio não linear sem estado sobreamostrado 2x (saturações moderadas).
#[derive(Clone, Copy, Default)]
pub struct Os2 {
    up: Up2,
    down: Down2,
}

impl Os2 {
    #[inline]
    pub fn run(&mut self, x: f32, f: impl Fn(f32) -> f32) -> f32 {
        let u = self.up.run(x);
        self.down.run([f(u[0]), f(u[1])])
    }
}

/// tanh com antiderivada (ADAA de 1ª ordem). Não usado no motor: o ADAA de 1ª ordem abaixa os
/// agudos (-6 dB em 16 kHz a 48 kHz), o que muda o brilho; fica para medir e comparar.: em vez da curva no ponto, a média da curva
/// entre a amostra anterior e a atual (diferença da antiderivada ln cosh). Tira boa parte do
/// serrilhado sem sobreamostrar, a um custo de ~2 tanh; atrasa meia amostra.
#[derive(Clone, Copy, Default)]
pub struct AdaaTanh {
    x1: f32,
    f1: f32,
}

/// ln cosh(x) rápido (erro absoluto ~2e-7): série de Taylor até |x| = 0,5; acima,
/// |x| - ln2 + ln(1 + e^(-2|x|)), com a exponencial 2^k·polinômio e ln(1+t) = 2·atanh(t/(2+t)).
#[inline]
pub fn lncosh(x: f32) -> f32 {
    let a = x.abs();
    if a < 0.5 {
        let z = a * a;
        return z * (0.5 + z * (-1.0 / 12.0 + z * (1.0 / 45.0 + z * (-17.0 / 2520.0 + z * (31.0 / 14175.0 + z * (-691.0 / 467_775.0))))));
    }
    if !(a < 40.0) {
        return if a.is_nan() { a } else { a - std::f32::consts::LN_2 };
    }
    // t = e^(-2a) = 2^(-y), y = 2a·log2(e) = k + f
    let y = 2.0 * std::f32::consts::LOG2_E * a;
    let k = (y + 0.5) as i32;
    let r = (k as f32 - y) * std::f32::consts::LN_2;
    let p = 1.0 + r * (1.0 + r * (0.5 + r * (1.0 / 6.0 + r * (1.0 / 24.0 + r * (1.0 / 120.0 + r * (1.0 / 720.0))))));
    let t = p * f32::from_bits(((127 - k).max(1) as u32) << 23);
    // ln(1+t), t em (0; 0,37]: s = t/(2+t) <= 0,16
    let s = t / (2.0 + t);
    let s2 = s * s;
    let l = 2.0 * s * (1.0 + s2 * (1.0 / 3.0 + s2 * (1.0 / 5.0 + s2 * (1.0 / 7.0 + s2 * (1.0 / 9.0)))));
    a - std::f32::consts::LN_2 + l
}

impl AdaaTanh {
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        use crate::fastmath::Tanh32;
        let f = lncosh(x);
        let d = x - self.x1;
        // passo pequeno: a diferença perde precisão em f32; o ponto médio é tão bom quanto
        let y = if d.abs() > 1e-2 { (f - self.f1) / d } else { (0.5 * (x + self.x1)).ftanh() };
        self.x1 = x;
        self.f1 = f;
        y
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(f: f32, sr: f32, n: usize) -> Vec<f32> {
        (0..n).map(|i| (std::f64::consts::TAU * f as f64 * i as f64 / sr as f64).sin() as f32).collect()
    }
    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn passa_ate_20k_e_corta_o_que_dobraria() {
        // passagem: 1 kHz e 18 kHz na taxa 4x saem com o mesmo nível
        for f in [1000.0, 18_000.0] {
            let x = tone(f, 192_000.0, 192_000);
            let mut d = Down4::default();
            let y: Vec<f32> = x.chunks(4).map(|c| d.run([c[0], c[1], c[2], c[3]])).collect();
            let g = rms(&y[2000..]) / rms(&x);
            assert!((g - 1.0).abs() < 0.02, "{f} Hz: ganho {g}");
        }
        // rejeição: 40 kHz e 70 kHz (dobrariam para 8 e 22 kHz)
        for f in [30_000.0, 40_000.0, 70_000.0, 90_000.0] {
            let x = tone(f, 192_000.0, 192_000);
            let mut d = Down4::default();
            let y: Vec<f32> = x.chunks(4).map(|c| d.run([c[0], c[1], c[2], c[3]])).collect();
            let db = 20.0 * (rms(&y[2000..]) / rms(&x)).log10();
            assert!(db < -80.0, "{f} Hz: {db} dB");
        }
    }

    #[test]
    fn subir_e_descer_devolve_o_sinal_atrasado() {
        // atraso total = LATENCY, inteiro (as fases da decimação foram escolhidas para isso)
        let x = tone(3000.0, 48_000.0, 4800);
        let mut o = Os4::default();
        let y: Vec<f32> = x.iter().map(|&v| o.run(v, |s| s)).collect();
        let d = LATENCY;
        let err = (500..4000)
            .map(|i| (y[i] as f64 - (std::f64::consts::TAU * 3000.0 * (i as f64 - d) / 48_000.0).sin()).abs())
            .fold(0f64, f64::max);
        assert!(err < 0.01, "erro {err}");
    }

    #[test]
    fn os2_devolve_o_sinal_com_o_mesmo_ganho() {
        for f in [100.0, 1000.0, 5000.0, 15_000.0, 19_000.0] {
            let x = tone(f, 48_000.0, 9600);
            let mut o = Os2::default();
            let y: Vec<f32> = x.iter().map(|&v| o.run(v, |s| s)).collect();
            let g = rms(&y[2000..]) / rms(&x[2000..]);
            assert!((g - 1.0).abs() < 0.01, "{f} Hz: ganho {g}");
        }
    }

    #[test]
    fn lncosh_rapido_confere() {
        let mut x = -12.0f64;
        while x < 12.0 {
            let r = x.cosh().ln();
            let e = (lncosh(x as f32) as f64 - r).abs();
            assert!(e < 1e-6 * (1.0 + r.abs()), "{x}: {} x {r}", lncosh(x as f32));
            x += 0.0137;
        }
    }

    #[test]
    fn adaa_segue_o_tanh_no_grave() {
        let mut a = AdaaTanh::default();
        let x = tone(100.0, 48_000.0, 4800);
        for i in 1..x.len() {
            let y = a.run(3.0 * x[i]);
            // meia amostra de atraso: compara com o tanh do ponto médio
            let m = (1.5 * (x[i] + x[i - 1])).tanh();
            assert!((y - m).abs() < 2e-3, "{i}: {y} x {m}");
        }
    }

    #[test]
    fn saturacao_4x_serrilha_bem_menos() {
        // tanh forte numa senoide de 5 kHz: o 4x tira o que dobra
        let sr = 48_000.0;
        let f0 = 5000.0;
        let x = tone(f0, sr, 48_000);
        let sat = |v: f32| (4.0 * v).tanh();
        let direto: Vec<f32> = x.iter().map(|&v| sat(v)).collect();
        let mut o = Os4::default();
        let os: Vec<f32> = x.iter().map(|&v| o.run(v, sat)).collect();
        // energia em 1 kHz (= 5 kHz * 9 dobrado: 45k -> 48k-45k = 3k...): mede tudo fora dos harmônicos
        let fora = |y: &[f32]| {
            let n = 8192;
            let mut acc = 0.0f64;
            let mut tot = 0.0f64;
            for k in 1..(n / 2) {
                let f = k as f64 * sr as f64 / n as f64;
                let (mut re, mut im) = (0.0f64, 0.0f64);
                if k % 2 != 0 {
                    continue;
                }
                for i in 0..n {
                    let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos();
                    let a = std::f64::consts::TAU * f * i as f64 / sr as f64;
                    re += y[8000 + i] as f64 * w * a.cos();
                    im -= y[8000 + i] as f64 * w * a.sin();
                }
                let p = re * re + im * im;
                tot += p;
                let h = (f / f0 as f64).round();
                if h < 1.0 || (f - h * f0 as f64).abs() > 30.0 {
                    acc += p;
                }
            }
            10.0 * (acc / tot).log10()
        };
        let (a, b) = (fora(&direto), fora(&os));
        assert!(b < a - 10.0, "direto {a:.1} dB, 4x {b:.1} dB");
    }
}

// ---- os dois canais (esquerdo e direito) juntos (0.18.6) ----
// A mesma conta de `Down4`/`Up4`/`Os4`, na mesma ordem, feita em cada canal: o som é o mesmo
// bit a bit, e o processador calcula os dois canais de uma vez (o synth na MÁXIMA fica mais leve).
/// `Line` com um par de amostras (esquerda, direita) em cada posição.
#[derive(Clone, Copy)]
struct Line2<const L: usize, const D: usize> {
    buf: [[f32; 2]; D],
    w: usize,
}
impl<const L: usize, const D: usize> Default for Line2<L, D> {
    fn default() -> Self {
        Self { buf: [[0.0; 2]; D], w: 0 }
    }
}
impl<const L: usize, const D: usize> Line2<L, D> {
    #[inline]
    fn push(&mut self, x: [f32; 2]) {
        self.w = if self.w == 0 { L - 1 } else { self.w - 1 };
        self.buf[self.w] = x;
        self.buf[self.w + L] = x;
    }
    #[inline]
    fn last(&self) -> &[[f32; 2]; L] {
        self.buf[self.w..self.w + L].try_into().unwrap()
    }
}
#[inline]
fn hb2<const L: usize, const N: usize>(s: &[[f32; 2]; L], c: &[f32; N]) -> [f32; 2] {
    let m = 2 * N - 1;
    let mut y = [0.5 * s[m][0], 0.5 * s[m][1]];
    for j in 0..N {
        let k = 2 * j + 1;
        y[0] += c[j] * (s[m - k][0] + s[m + k][0]);
        y[1] += c[j] * (s[m - k][1] + s[m + k][1]);
    }
    y
}
#[inline]
fn hb_up2<const L: usize, const N: usize>(s: &[[f32; 2]; L], c: &[f32; N]) -> [[f32; 2]; 2] {
    let h = N - 1;
    let mut y = [0.0f32; 2];
    for j in 0..N {
        y[0] += c[j] * (s[h - j][0] + s[h + 1 + j][0]);
        y[1] += c[j] * (s[h - j][1] + s[h + 1 + j][1]);
    }
    [[2.0 * y[0], 2.0 * y[1]], s[h]]
}
/// `Down4` para os dois canais.
#[derive(Clone, Copy, Default)]
pub struct Down4x2 {
    a: Line2<L2, D2>,
    b: Line2<L1, D1>,
}
impl Down4x2 {
    #[inline]
    pub fn run(&mut self, x: [[f32; 2]; 4]) -> [f32; 2] {
        let c = coefs();
        self.a.push(x[0]);
        let y0 = hb2(self.a.last(), &c.c2);
        self.a.push(x[1]);
        self.a.push(x[2]);
        let y1 = hb2(self.a.last(), &c.c2);
        self.a.push(x[3]);
        self.b.push(y0);
        self.b.push(y1);
        hb2(self.b.last(), &c.c1)
    }
}
/// `Up4` para os dois canais.
#[derive(Clone, Copy, Default)]
pub struct Up4x2 {
    a: Line2<U1, DU1>,
    b: Line2<U2, DU2>,
}
impl Up4x2 {
    #[inline]
    pub fn run(&mut self, x: [f32; 2]) -> [[f32; 2]; 4] {
        let c = coefs();
        self.a.push(x);
        let e = hb_up2(self.a.last(), &c.c1);
        self.b.push(e[0]);
        let o0 = hb_up2(self.b.last(), &c.c2);
        self.b.push(e[1]);
        let o1 = hb_up2(self.b.last(), &c.c2);
        [o0[0], o0[1], o1[0], o1[1]]
    }
}
/// `Os4` para os dois canais (a mesma `f` em cada um).
#[derive(Clone, Copy, Default)]
pub struct Os4x2 {
    up: Up4x2,
    down: Down4x2,
}
impl Os4x2 {
    /// só subir / só descer, para quem calcula a curva em SIMD (`kvfx_simd.rs`)
    #[inline]
    pub fn sobe(&mut self, x: [f32; 2]) -> [[f32; 2]; 4] {
        self.up.run(x)
    }
    #[inline]
    pub fn desce(&mut self, x: [[f32; 2]; 4]) -> [f32; 2] {
        self.down.run(x)
    }
    #[inline]
    pub fn run(&mut self, x: [f32; 2], f: impl Fn(f32) -> f32) -> [f32; 2] {
        let u = self.up.run(x);
        let g = |p: [f32; 2]| [f(p[0]), f(p[1])];
        self.down.run([g(u[0]), g(u[1]), g(u[2]), g(u[3])])
    }
}
/// `Down2` para os dois canais.
#[derive(Clone, Copy, Default)]
pub struct Down2x2 {
    b: Line2<L1, D1>,
}
impl Down2x2 {
    #[inline]
    pub fn run(&mut self, x: [[f32; 2]; 2]) -> [f32; 2] {
        self.b.push(x[0]);
        let y = hb2(self.b.last(), &coefs().c1);
        self.b.push(x[1]);
        y
    }
}
/// `Up2` para os dois canais.
#[derive(Clone, Copy, Default)]
pub struct Up2x2 {
    a: Line2<U1, DU1>,
}
impl Up2x2 {
    #[inline]
    pub fn run(&mut self, x: [f32; 2]) -> [[f32; 2]; 2] {
        self.a.push(x);
        hb_up2(self.a.last(), &coefs().c1)
    }
}
/// `Os2` para os dois canais (a mesma `f` em cada um).
#[derive(Clone, Copy, Default)]
pub struct Os2x2 {
    up: Up2x2,
    down: Down2x2,
}
impl Os2x2 {
    #[inline]
    pub fn run(&mut self, x: [f32; 2], f: impl Fn(f32) -> f32) -> [f32; 2] {
        let u = self.up.run(x);
        let g = |p: [f32; 2]| [f(p[0]), f(p[1])];
        self.down.run([g(u[0]), g(u[1])])
    }
}
