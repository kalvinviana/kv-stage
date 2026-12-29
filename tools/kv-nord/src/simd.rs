//! Contas em SIMD das vozes juntas (`synth_simd.rs`): um vetor de 4 (SSE2) ou 8 (AVX2)
//! números e as funções do áudio (`fastmath`, polyBLEP, filtros) feitas em todas as pistas de uma
//! vez, com as mesmas contas na mesma ordem (sem FMA): o resultado é igual bit a bit.
//!
//! Seno, cosseno e potência da biblioteca C não têm versão em SIMD com o mesmo resultado: `vsin` e
//! companhia chamam a biblioteca pista por pista ou, no modo `rapido`, usam polinômios (erro ~1e-7).
use std::arch::x86_64::*;
use std::f32::consts::TAU;
use std::ops::{Add, Div, Mul, Sub};

/// maior número de pistas
pub const LMAX: usize = 8;

/// Um vetor de `N` números. As comparações devolvem máscaras (todos os bits 1 onde vale).
pub trait Vf: Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> {
    const N: usize;
    fn s(x: f32) -> Self;
    fn load(a: &[f32; LMAX]) -> Self;
    fn store(self, a: &mut [f32; LMAX]);
    /// (`d[o]`, `d[o + 1]`) de cada pista. Lê os dois de uma vez e junta as pistas dentro do
    /// processador: passar por uma lista na memória e carregar o vetor inteiro dela faz esperar.
    fn pares(d: &[f32], o: &[usize; LMAX]) -> (Self, Self);
    fn min(self, o: Self) -> Self;
    fn max(self, o: Self) -> Self;
    fn lt(self, o: Self) -> Self;
    fn ge(self, o: Self) -> Self;
    fn and(self, o: Self) -> Self;
    fn or(self, o: Self) -> Self;
    /// `self` e não `o`
    fn sem(self, o: Self) -> Self;
    /// onde a máscara `self` vale, `a`; onde não, `b`
    fn sel(self, a: Self, b: Self) -> Self;
    /// um bit por pista
    fn bits(self) -> u32;
    /// 2^k, com k guardado nos bits de baixo de `kb` = k + 1,5·2^23
    fn pow2_magic(kb: Self) -> Self;
    /// (parte inteira de self, 2^ela), para self positivo
    fn trunc_pow2(self) -> (Self, Self);
    /// expoente e mantissa em [1, 2) de um número positivo normal
    fn expo_mant(self) -> (Self, Self);
    fn tan_filter(self) -> Self;
    /// `fastmath::tanh_offset` (em f64); `tb` = tanh64(b)
    fn tanh_offset(self, b: f32, tb: f64) -> Self;
    fn raiz(self) -> Self;
    /// tira a parte fracionária (|x| < 2^31)
    fn trunc(self) -> Self;
}

// a mesma conta de `fastmath::tan_filter`, em f64
macro_rules! tan_f64 {
    ($d:tt $x:expr, $set:ident, $add:ident, $mul:ident, $div:ident) => {{
        let x = $x;
        let x2 = $mul(x, x);
        // (sem closure: ela não herdaria o AVX2 de quem chama)
        macro_rules! poli {
            ($c0:expr, $d($k:expr),*) => {{
                let p = $set($c0);
                $d(let p = $add($set($k), $mul(x2, p));)*
                p
            }};
        }
        let s = $mul(x, poli!(-1.0 / 1_307_674_368_000.0, 1.0 / 6_227_020_800.0, -1.0 / 39_916_800.0, 1.0 / 362_880.0, -1.0 / 5040.0, 1.0 / 120.0, -1.0 / 6.0, 1.0));
        let c = poli!(1.0 / 20_922_789_888_000.0, -1.0 / 87_178_291_200.0, 1.0 / 479_001_600.0, -1.0 / 3_628_800.0, 1.0 / 40_320.0, -1.0 / 720.0, 1.0 / 24.0, -0.5, 1.0);
        $div(s, c)
    }};
}

// `fastmath::tanh64(x + b) - tb`, em f64
macro_rules! tanh_off {
    ($x:expr, $b:expr, $tb:expr, $set:ident, $add:ident, $sub:ident, $mul:ident, $div:ident, $and:ident, $andnot:ident, $or:ident, $lt:expr, $min:ident, $cast:ident, $castb:ident, $iadd:ident, $iset:ident, $sll:ident) => {{
        let x = $add($x, $set($b as f64));
        let sinal = $set(-0.0);
        let a = $andnot(sinal, x);
        // e^(2a)
        let y = $mul($set(2.0 * std::f64::consts::LOG2_E), $min(a, $set(19.0)));
        let kb = $add(y, $set(6_755_399_441_055_744.0));
        let k = $sub(kb, $set(6_755_399_441_055_744.0));
        let r = $mul($sub(y, k), $set(std::f64::consts::LN_2));
        const C: [f64; 11] = [
            1.0 / 3_628_800.0, 1.0 / 362_880.0, 1.0 / 40_320.0, 1.0 / 5_040.0, 1.0 / 720.0, 1.0 / 120.0, 1.0 / 24.0, 1.0 / 6.0, 0.5, 1.0, 1.0,
        ];
        let mut p = $set(C[0]);
        let mut i = 1;
        while i < 11 {
            p = $add($mul(p, r), $set(C[i]));
            i += 1;
        }
        let e = $mul(p, $cast($sll::<52>($iadd($castb(kb), $iset(1023)))));
        let um = $set(1.0);
        let t = $sub(um, $div($set(2.0), $add(e, um)));
        // acima de 19 a tanh já é 1 em f64
        let alto = $lt($set(19.0), a);
        let t = $or($and(alto, um), $andnot(alto, t));
        let t = $or($andnot(sinal, t), $and(sinal, x));
        // perto do zero, a série
        let x2 = $mul($mul(x, x), x);
        let s = $add($sub(x, $mul(x2, $set(1.0 / 3.0))), $mul($mul($mul(x2, x), x), $set(2.0 / 15.0)));
        let baixo = $lt(a, $set(1e-4));
        let t = $or($and(baixo, s), $andnot(baixo, t));
        $sub(t, $set($tb))
    }};
}

macro_rules! ops {
    ($t:ident, $($tr:ident $f:ident $i:ident),*) => { $(
        impl $tr for $t {
            type Output = $t;
            #[inline(always)]
            fn $f(self, o: $t) -> $t { unsafe { $t($i(self.0, o.0)) } }
        }
    )* };
}

const MAGIC: f32 = 12_582_912.0;

/// [d[a], d[a + 1], d[b], d[b + 1]]
#[inline(always)]
fn dois_pares(d: &[f32], a: usize, b: usize) -> __m128 {
    let (a, b): (&[f32; 2], &[f32; 2]) = (d[a..a + 2].try_into().unwrap(), d[b..b + 2].try_into().unwrap());
    // SAFETY: cada referência tem os 2 números (8 bytes) que a instrução lê, sem exigir alinhamento
    unsafe { _mm_castpd_ps(_mm_loadh_pd(_mm_load_sd(a.as_ptr().cast()), b.as_ptr().cast())) }
}

// SAFETY (os dois tipos): F4 só usa SSE2, que todo x86-64 tem; F8 só é usado dentro de `rodar8`,
// chamado depois de conferir que o processador tem AVX2.
#[derive(Clone, Copy)]
pub struct F4(__m128);
ops!(F4, Add add _mm_add_ps, Sub sub _mm_sub_ps, Mul mul _mm_mul_ps, Div div _mm_div_ps);
impl Vf for F4 {
    const N: usize = 4;
    #[inline(always)]
    fn s(x: f32) -> Self { unsafe { F4(_mm_set1_ps(x)) } }
    #[inline(always)]
    fn load(a: &[f32; LMAX]) -> Self { unsafe { F4(_mm_loadu_ps(a.as_ptr())) } }
    #[inline(always)]
    fn store(self, a: &mut [f32; LMAX]) { unsafe { _mm_storeu_ps(a.as_mut_ptr(), self.0) } }
    #[inline(always)]
    fn pares(d: &[f32], o: &[usize; LMAX]) -> (Self, Self) {
        let (a, b) = (dois_pares(d, o[0], o[1]), dois_pares(d, o[2], o[3]));
        unsafe { (F4(_mm_shuffle_ps::<0x88>(a, b)), F4(_mm_shuffle_ps::<0xDD>(a, b))) }
    }
    #[inline(always)]
    fn min(self, o: Self) -> Self { unsafe { F4(_mm_min_ps(self.0, o.0)) } }
    #[inline(always)]
    fn max(self, o: Self) -> Self { unsafe { F4(_mm_max_ps(self.0, o.0)) } }
    #[inline(always)]
    fn lt(self, o: Self) -> Self { unsafe { F4(_mm_cmplt_ps(self.0, o.0)) } }
    #[inline(always)]
    fn ge(self, o: Self) -> Self { unsafe { F4(_mm_cmpge_ps(self.0, o.0)) } }
    #[inline(always)]
    fn and(self, o: Self) -> Self { unsafe { F4(_mm_and_ps(self.0, o.0)) } }
    #[inline(always)]
    fn or(self, o: Self) -> Self { unsafe { F4(_mm_or_ps(self.0, o.0)) } }
    #[inline(always)]
    fn sem(self, o: Self) -> Self { unsafe { F4(_mm_andnot_ps(o.0, self.0)) } }
    #[inline(always)]
    fn sel(self, a: Self, b: Self) -> Self { unsafe { F4(_mm_or_ps(_mm_and_ps(self.0, a.0), _mm_andnot_ps(self.0, b.0))) } }
    #[inline(always)]
    fn bits(self) -> u32 { unsafe { _mm_movemask_ps(self.0) as u32 } }
    #[inline(always)]
    fn pow2_magic(kb: Self) -> Self {
        unsafe {
            let k = _mm_sub_epi32(_mm_castps_si128(kb.0), _mm_set1_epi32(MAGIC.to_bits() as i32));
            F4(_mm_castsi128_ps(_mm_slli_epi32::<23>(_mm_add_epi32(k, _mm_set1_epi32(127)))))
        }
    }
    #[inline(always)]
    fn trunc_pow2(self) -> (Self, Self) {
        unsafe {
            let k = _mm_cvttps_epi32(self.0);
            (F4(_mm_cvtepi32_ps(k)), F4(_mm_castsi128_ps(_mm_slli_epi32::<23>(_mm_add_epi32(k, _mm_set1_epi32(127))))))
        }
    }
    #[inline(always)]
    fn expo_mant(self) -> (Self, Self) {
        unsafe {
            let b = _mm_castps_si128(self.0);
            let e = _mm_sub_epi32(_mm_and_si128(_mm_srli_epi32::<23>(b), _mm_set1_epi32(0xff)), _mm_set1_epi32(127));
            let m = _mm_or_si128(_mm_and_si128(b, _mm_set1_epi32(0x007f_ffff)), _mm_set1_epi32(0x3f80_0000));
            (F4(_mm_cvtepi32_ps(e)), F4(_mm_castsi128_ps(m)))
        }
    }
    #[inline(always)]
    fn tanh_offset(self, b: f32, tb: f64) -> Self {
        unsafe {
            macro_rules! metade {
                ($x:expr) => { tanh_off!($x, b, tb, _mm_set1_pd, _mm_add_pd, _mm_sub_pd, _mm_mul_pd, _mm_div_pd, _mm_and_pd, _mm_andnot_pd, _mm_or_pd, _mm_cmplt_pd, _mm_min_pd, _mm_castsi128_pd, _mm_castpd_si128, _mm_add_epi64, _mm_set1_epi64x, _mm_slli_epi64) };
            }
            let lo = metade!(_mm_cvtps_pd(self.0));
            let hi = metade!(_mm_cvtps_pd(_mm_movehl_ps(self.0, self.0)));
            F4(_mm_movelh_ps(_mm_cvtpd_ps(lo), _mm_cvtpd_ps(hi)))
        }
    }
    #[inline(always)]
    fn raiz(self) -> Self { unsafe { F4(_mm_sqrt_ps(self.0)) } }
    #[inline(always)]
    fn trunc(self) -> Self { unsafe { F4(_mm_cvtepi32_ps(_mm_cvttps_epi32(self.0))) } }
    #[inline(always)]
    fn tan_filter(self) -> Self {
        unsafe {
            let lo = tan_f64!($ _mm_cvtps_pd(self.0), _mm_set1_pd, _mm_add_pd, _mm_mul_pd, _mm_div_pd);
            let hi = tan_f64!($ _mm_cvtps_pd(_mm_movehl_ps(self.0, self.0)), _mm_set1_pd, _mm_add_pd, _mm_mul_pd, _mm_div_pd);
            F4(_mm_movelh_ps(_mm_cvtpd_ps(lo), _mm_cvtpd_ps(hi)))
        }
    }
}

#[derive(Clone, Copy)]
pub struct F8(__m256);
ops!(F8, Add add _mm256_add_ps, Sub sub _mm256_sub_ps, Mul mul _mm256_mul_ps, Div div _mm256_div_ps);
impl Vf for F8 {
    const N: usize = 8;
    #[inline(always)]
    fn s(x: f32) -> Self { unsafe { F8(_mm256_set1_ps(x)) } }
    #[inline(always)]
    fn load(a: &[f32; LMAX]) -> Self { unsafe { F8(_mm256_loadu_ps(a.as_ptr())) } }
    #[inline(always)]
    fn store(self, a: &mut [f32; LMAX]) { unsafe { _mm256_storeu_ps(a.as_mut_ptr(), self.0) } }
    #[inline(always)]
    fn pares(d: &[f32], o: &[usize; LMAX]) -> (Self, Self) {
        unsafe {
            let a = _mm256_set_m128(dois_pares(d, o[4], o[5]), dois_pares(d, o[0], o[1]));
            let b = _mm256_set_m128(dois_pares(d, o[6], o[7]), dois_pares(d, o[2], o[3]));
            (F8(_mm256_shuffle_ps::<0x88>(a, b)), F8(_mm256_shuffle_ps::<0xDD>(a, b)))
        }
    }
    #[inline(always)]
    fn min(self, o: Self) -> Self { unsafe { F8(_mm256_min_ps(self.0, o.0)) } }
    #[inline(always)]
    fn max(self, o: Self) -> Self { unsafe { F8(_mm256_max_ps(self.0, o.0)) } }
    #[inline(always)]
    fn lt(self, o: Self) -> Self { unsafe { F8(_mm256_cmp_ps::<_CMP_LT_OQ>(self.0, o.0)) } }
    #[inline(always)]
    fn ge(self, o: Self) -> Self { unsafe { F8(_mm256_cmp_ps::<_CMP_GE_OQ>(self.0, o.0)) } }
    #[inline(always)]
    fn and(self, o: Self) -> Self { unsafe { F8(_mm256_and_ps(self.0, o.0)) } }
    #[inline(always)]
    fn or(self, o: Self) -> Self { unsafe { F8(_mm256_or_ps(self.0, o.0)) } }
    #[inline(always)]
    fn sem(self, o: Self) -> Self { unsafe { F8(_mm256_andnot_ps(o.0, self.0)) } }
    #[inline(always)]
    fn sel(self, a: Self, b: Self) -> Self { unsafe { F8(_mm256_blendv_ps(b.0, a.0, self.0)) } }
    #[inline(always)]
    fn bits(self) -> u32 { unsafe { _mm256_movemask_ps(self.0) as u32 } }
    #[inline(always)]
    fn pow2_magic(kb: Self) -> Self {
        unsafe {
            let k = _mm256_sub_epi32(_mm256_castps_si256(kb.0), _mm256_set1_epi32(MAGIC.to_bits() as i32));
            F8(_mm256_castsi256_ps(_mm256_slli_epi32::<23>(_mm256_add_epi32(k, _mm256_set1_epi32(127)))))
        }
    }
    #[inline(always)]
    fn trunc_pow2(self) -> (Self, Self) {
        unsafe {
            let k = _mm256_cvttps_epi32(self.0);
            (F8(_mm256_cvtepi32_ps(k)), F8(_mm256_castsi256_ps(_mm256_slli_epi32::<23>(_mm256_add_epi32(k, _mm256_set1_epi32(127))))))
        }
    }
    #[inline(always)]
    fn expo_mant(self) -> (Self, Self) {
        unsafe {
            let b = _mm256_castps_si256(self.0);
            let e = _mm256_sub_epi32(_mm256_and_si256(_mm256_srli_epi32::<23>(b), _mm256_set1_epi32(0xff)), _mm256_set1_epi32(127));
            let m = _mm256_or_si256(_mm256_and_si256(b, _mm256_set1_epi32(0x007f_ffff)), _mm256_set1_epi32(0x3f80_0000));
            (F8(_mm256_cvtepi32_ps(e)), F8(_mm256_castsi256_ps(m)))
        }
    }
    #[inline(always)]
    fn tanh_offset(self, b: f32, tb: f64) -> Self {
        unsafe {
            macro_rules! metade {
                ($x:expr) => { tanh_off!($x, b, tb, _mm256_set1_pd, _mm256_add_pd, _mm256_sub_pd, _mm256_mul_pd, _mm256_div_pd, _mm256_and_pd, _mm256_andnot_pd, _mm256_or_pd, _mm256_cmp_pd::<_CMP_LT_OQ>, _mm256_min_pd, _mm256_castsi256_pd, _mm256_castpd_si256, _mm256_add_epi64, _mm256_set1_epi64x, _mm256_slli_epi64) };
            }
            let lo = metade!(_mm256_cvtps_pd(_mm256_castps256_ps128(self.0)));
            let hi = metade!(_mm256_cvtps_pd(_mm256_extractf128_ps::<1>(self.0)));
            F8(_mm256_set_m128(_mm256_cvtpd_ps(hi), _mm256_cvtpd_ps(lo)))
        }
    }
    #[inline(always)]
    fn raiz(self) -> Self { unsafe { F8(_mm256_sqrt_ps(self.0)) } }
    #[inline(always)]
    fn trunc(self) -> Self { unsafe { F8(_mm256_cvtepi32_ps(_mm256_cvttps_epi32(self.0))) } }
    #[inline(always)]
    fn tan_filter(self) -> Self {
        unsafe {
            let lo = tan_f64!($ _mm256_cvtps_pd(_mm256_castps256_ps128(self.0)), _mm256_set1_pd, _mm256_add_pd, _mm256_mul_pd, _mm256_div_pd);
            let hi = tan_f64!($ _mm256_cvtps_pd(_mm256_extractf128_ps::<1>(self.0)), _mm256_set1_pd, _mm256_add_pd, _mm256_mul_pd, _mm256_div_pd);
            F8(_mm256_set_m128(_mm256_cvtpd_ps(hi), _mm256_cvtpd_ps(lo)))
        }
    }
}

// ---- as contas de `fastmath` e do synth, nas pistas todas (mesma ordem das originais) ----

#[inline(always)]
pub fn vabs<V: Vf>(x: V) -> V {
    x.sem(V::s(-0.0))
}

#[inline(always)]
pub fn vtanh<V: Vf>(x: V) -> V {
    let a = vabs(x);
    let c = V::s;
    let x2 = x * x;
    let n = x * (c(135_135.0) + x2 * (c(17_325.0) + x2 * (c(378.0) + x2)));
    let d = c(135_135.0) + x2 * (c(62_370.0) + x2 * (c(3_150.0) + x2 * c(28.0)));
    let baixo = n / d;
    let m = a.lt(c(2.0));
    if m.bits() == (1u32 << V::N) - 1 {
        return baixo;
    }
    let sinal = x.and(c(-0.0));
    let y = c(2.0 * std::f32::consts::LOG2_E) * a.min(c(9.0));
    let (k, p2) = (y + c(0.5)).trunc_pow2();
    let r = (y - k) * c(std::f32::consts::LN_2);
    let p = c(1.0) + r * (c(1.0) + r * (c(0.5) + r * (c(1.0 / 6.0) + r * (c(1.0 / 24.0) + r * (c(1.0 / 120.0) + r * c(1.0 / 720.0))))));
    let e = p * p2;
    let alto = (c(1.0) - c(2.0) / (e + c(1.0))).or(sinal);
    let alto = c(9.0).ge(a).sel(alto, c(1.0).or(sinal));
    m.sel(baixo, alto)
}

#[inline(always)]
pub fn vexp2<V: Vf>(x: V) -> V {
    let c = V::s;
    let x = x.max(c(-120.0)).min(c(120.0));
    let kb = x + c(MAGIC);
    let k = kb - c(MAGIC);
    let r = (x - k) * c(std::f32::consts::LN_2);
    let p = c(1.0) + r * (c(1.0) + r * (c(0.5) + r * (c(1.0 / 6.0) + r * (c(1.0 / 24.0) + r * (c(1.0 / 120.0) + r * (c(1.0 / 720.0) + r * c(1.0 / 5040.0)))))));
    p * V::pow2_magic(kb)
}

#[inline(always)]
pub fn vlog2<V: Vf>(x: V) -> V {
    let c = V::s;
    let (e, m) = x.expo_mant();
    let g = c(std::f32::consts::SQRT_2).lt(m);
    let m = g.sel(m * c(0.5), m);
    let e = e + g.and(c(1.0));
    let s = (m - c(1.0)) / (m + c(1.0));
    let s2 = s * s;
    let ln = c(2.0) * s * (c(1.0) + s2 * (c(1.0 / 3.0) + s2 * (c(0.2) + s2 * (c(1.0 / 7.0) + s2 * c(1.0 / 9.0)))));
    e + ln * c(std::f32::consts::LOG2_E)
}

/// `synth_engines::blep4` (com o `blep` de 2 pontos quando dt >= 0,25).
#[inline(always)]
pub fn vblep<V: Vf>(t: V, dt: V) -> V {
    let c = V::s;
    let (um, dois) = (c(1.0), c(2.0));
    let comeco = t.lt(dois * dt);
    let fim = (um - dois * dt).lt(t);
    // quase sempre nenhuma pista está perto de uma borda
    if comeco.or(fim).bits() == 0 {
        return c(0.0);
    }
    let p6 = c(6.0);
    let x = t / dt;
    let a1 = c(-1.0) * (c(1.0 / 24.0) + (c(-4.0) * x + dois * x * x * x - c(0.75) * x * x * x * x + c(2.75)) / p6);
    let u = dois - x;
    let a2 = c(-1.0) * (u * u * u * u) / c(24.0);
    let a = x.lt(um).sel(a1, a2);
    let xf = (t - um) / dt;
    let b1 = c(1.0 / 24.0) + (c(4.0) * xf - dois * xf * xf * xf - c(0.75) * xf * xf * xf * xf + c(2.75)) / p6;
    let u = xf + dois;
    let b2 = u * u * u * u / c(24.0);
    let b = c(-1.0).lt(xf).sel(b1, b2);
    let y = dois * comeco.sel(a, fim.and(b));
    let grande = dt.ge(c(0.25));
    if grande.bits() == 0 {
        return y;
    }
    let c1 = x + x - x * x - um;
    let c2 = xf * xf + xf + xf + um;
    let y2 = t.lt(dt).sel(c1, (um - dt).lt(t).and(c2));
    grande.sel(y2, y)
}

/// fase + dt, voltando ao passar de 1; devolve também onde voltou
#[inline(always)]
pub fn passo<V: Vf>(ph: V, dt: V) -> (V, V) {
    let p = ph + dt;
    let v = p.ge(V::s(1.0));
    (p - v.and(V::s(1.0)), v)
}

#[inline(always)]
pub fn limpa<V: Vf>(x: V) -> V {
    x.sem(vabs(x).lt(V::s(1e-20)))
}

/// Filtro de estado variável: (passa-baixas, passa-banda, passa-altas). `c` = [k, a1, a2, a3].
#[inline(always)]
pub fn vsvf3<V: Vf>(st: &mut [V; 2], x: V, c: &[V; 4]) -> (V, V, V) {
    let [k, a1, a2, a3] = *c;
    let v3 = x - st[1];
    let v1 = a1 * st[0] + a2 * v3;
    let v2 = st[1] + a2 * st[0] + a3 * v3;
    st[0] = limpa(V::s(2.0) * v1 - st[0]);
    st[1] = limpa(V::s(2.0) * v2 - st[1]);
    (v2, v1, x - k * v1 - v2)
}

#[inline(always)]
pub fn vcoef<V: Vf>(g: V, q: V) -> [V; 4] {
    let k = V::s(1.0) / q;
    let a1 = V::s(1.0) / (V::s(1.0) + g * (g + k));
    let a2 = g * a1;
    [k, a1, a2, g * a2]
}

#[inline(always)]
pub fn vladder<V: Vf>(s: &mut [V; 8], x: V, g: V, res: f32) -> V {
    let k = 4.0 * res * 0.98;
    let kv = V::s(k);
    for _ in 0..2 {
        let mut t = vtanh(x - kv * s[3]);
        for i in 0..4 {
            s[i] = s[i] + g * (t - s[i + 4]);
            t = vtanh(s[i]);
            s[i + 4] = t;
        }
    }
    let y = s[3];
    for i in 0..4 {
        let z = vabs(s[i]).lt(V::s(1e-20));
        s[i] = s[i].sem(z);
        s[i + 4] = s[i + 4].sem(z);
    }
    y * V::s(1.0 + 0.6 * k)
}

/// `synth::ladder_tap` em todas as pistas: a escada com a saída no 3º (18 dB), 2º (12 dB) ou
/// 1º estágio (6 dB); as mesmas contas de `vladder`.
#[inline(always)]
pub fn vladder_tap<V: Vf>(s: &mut [V; 8], x: V, g: V, res: f32, slope: u8) -> V {
    let k = 4.0 * res * 0.98;
    let kv = V::s(k);
    for _ in 0..2 {
        let mut t = vtanh(x - kv * s[3]);
        for i in 0..4 {
            s[i] = s[i] + g * (t - s[i + 4]);
            t = vtanh(s[i]);
            s[i + 4] = t;
        }
    }
    let y = match slope {
        1 => s[2],
        2 => s[1],
        _ => s[0],
    };
    for i in 0..4 {
        let z = vabs(s[i]).lt(V::s(1e-20));
        s[i] = s[i].sem(z);
        s[i + 4] = s[i + 4].sem(z);
    }
    y * V::s(1.0 + 0.6 * k)
}

/// `vafilter::tanhc` em todas as pistas.
#[inline(always)]
pub fn vtanhc<V: Vf>(z: V) -> V {
    let c = V::s;
    let z2 = z * z;
    let perto = (c(27.0) + z2) / (c(27.0) + c(9.0) * z2);
    z2.lt(c(9.0)).sel(perto, c(1.0) / vabs(z))
}

/// `vafilter::cascade` em todas as pistas (filtros de época de 4 polos: IR3109, SSM, CEM, diodos,
/// ARP, digital), com as mesmas contas na mesma ordem: sai igual bit a bit.
#[inline(always)]
pub fn vcascade<V: Vf>(m: &crate::vafilter::Cascade, st: &mut [V; 8], x: V, g: V, res: f32, passes: u32, fb: f32) -> V {
    let c = V::s;
    let k = res.clamp(0.0, 1.0) * m.kmax;
    let kv = c(k);
    let gi = [g * c(m.pole[0]), g * c(m.pole[1]), g * c(m.pole[2]), g * c(m.pole[3])];
    let mut y = [st[4], st[5], st[6], st[7]];
    let passes = if m.in_sat == 0.0 && m.stage_sat == 0.0 && fb == 0.0 { 1 } else { passes.max(1) };
    for _ in 0..passes {
        let kf = if fb > 0.0 { kv * vtanhc(c(fb) * y[3]) } else { kv };
        let zin = x - kf * y[3];
        let a0 = if m.in_sat > 0.0 { vtanhc(zin * c(m.in_sat)) } else { c(1.0) };
        let mut gg = [c(0.0); 4];
        let mut bb = [c(0.0); 4];
        let mut prev = a0 * zin;
        for i in 0..4 {
            let a = if m.stage_sat > 0.0 { vtanhc((prev - y[i]) * c(m.stage_sat)) } else { c(1.0) };
            let ga = gi[i] * a;
            let den = c(1.0) / (c(1.0) + ga);
            gg[i] = ga * den;
            bb[i] = st[i] * den;
            prev = y[i];
        }
        let gt = gg[0] * gg[1] * gg[2] * gg[3];
        let s_t = ((bb[0] * gg[1] + bb[1]) * gg[2] + bb[2]) * gg[3] + bb[3];
        let y3 = (gt * a0 * x + s_t) / (c(1.0) + kf * gt * a0);
        let u = a0 * (x - kf * y3);
        y[0] = gg[0] * u + bb[0];
        y[1] = gg[1] * y[0] + bb[1];
        y[2] = gg[2] * y[1] + bb[2];
        y[3] = gg[3] * y[2] + bb[3];
    }
    for i in 0..4 {
        st[i] = limpa(c(2.0) * y[i] - st[i]);
        st[i + 4] = limpa(y[i]);
    }
    let out = c(m.out[0]) * y[0] + c(m.out[1]) * y[1] + c(m.out[2]) * y[2] + c(m.out[3]) * y[3];
    out * c(1.0 + m.comp * k)
}

/// `vafilter::svf2` em todas as pistas (SEM, MS-20, CS-80). `q` = Q do botão RESONANCE
/// (`vafilter::svf2_q`), uma conta para todas as vozes em vez de uma por voz.
#[inline(always)]
pub fn vsvf2<V: Vf>(m: &crate::vafilter::Svf2, st: &mut [V; 8], x: V, g: V, q: f32) -> V {
    let c = V::s;
    let bp_prev = st[2];
    let k = c(1.0 / q) + c(m.nl_damp) * bp_prev * bp_prev;
    let x = if m.drive != 1.0 { vtanh(x * c(m.drive) * c(0.5)) * c(2.0) / c(m.drive.max(1.0)) } else { x };
    let a1 = c(1.0) / (c(1.0) + g * (g + k));
    let a2 = g * a1;
    let a3 = g * a2;
    let v3 = x - st[1];
    let v1 = a1 * st[0] + a2 * v3;
    let v2 = st[1] + a2 * st[0] + a3 * v3;
    st[0] = limpa(c(2.0) * v1 - st[0]);
    st[1] = limpa(c(2.0) * v2 - st[1]);
    st[2] = v1;
    let mut y = v2;
    if m.hp > 0.0 {
        let gh = g * c(m.hp);
        let v = (y - st[3]) * gh / (c(1.0) + gh);
        let lp = v + st[3];
        st[3] = lp + v;
        y = y - lp;
    }
    if m.out_sat > 0.0 {
        y = vtanh(y * c(m.out_sat)) / c(m.out_sat);
    }
    y
}

/// `vafilter::svf2_ota` (FIEL) em todas as pistas.
#[inline(always)]
pub fn vsvf2_ota<V: Vf>(m: &crate::vafilter::Svf2, st: &mut [V; 8], x: V, g: V, q: f32, passes: u32) -> V {
    let c = V::s;
    let bp_prev = st[2];
    let k = c(1.0 / q) + c(m.nl_damp) * bp_prev * bp_prev;
    let x = if m.drive != 1.0 { vtanh(x * c(m.drive) * c(0.5)) * c(2.0) / c(m.drive.max(1.0)) } else { x };
    let (s1, s2) = (st[0], st[1]);
    let (mut hp, mut bp) = (st[4], bp_prev);
    let (mut g1, mut g2) = (g, g);
    for _ in 0..passes.max(1) {
        g1 = g * vtanhc(c(m.ota) * hp);
        g2 = g * vtanhc(c(m.ota) * bp);
        hp = (x - (k + g2) * s1 - s2) / (c(1.0) + g1 * (k + g2));
        bp = g1 * hp + s1;
    }
    let lp = g2 * bp + s2;
    st[0] = limpa(bp + g1 * hp);
    st[1] = limpa(lp + g2 * bp);
    st[2] = bp;
    st[4] = limpa(hp);
    let mut y = lp;
    if m.hp > 0.0 {
        let gh = g * c(m.hp);
        let v = (y - st[3]) * gh / (c(1.0) + gh);
        let l = v + st[3];
        st[3] = l + v;
        y = y - l;
    }
    if m.out_sat > 0.0 {
        y = vtanh(y * c(m.out_sat)) / c(m.out_sat);
    }
    y
}

/// `vafilter::run` em todas as pistas.
#[inline(always)]
pub fn vepoca<V: Vf>(m: &crate::vafilter::Model, st: &mut [V; 8], x: V, g: V, res: f32, passes: u32) -> V {
    match m {
        crate::vafilter::Model::Cascade(k) => vcascade(k, st, x, g, res, passes, 0.0),
        crate::vafilter::Model::Svf2(s) => vsvf2(s, st, x, g, crate::vafilter::svf2_q(s, res)),
    }
}

/// `vafilter::run_fiel` em todas as pistas.
#[inline(always)]
pub fn vepoca_fiel<V: Vf>(m: &crate::vafilter::Model, st: &mut [V; 8], x: V, g: V, res: f32, passes: u32) -> V {
    match m {
        crate::vafilter::Model::Cascade(k) => vcascade(k, st, x, g, res, passes, k.fb_sat),
        crate::vafilter::Model::Svf2(s) => vsvf2_ota(s, st, x, g, crate::vafilter::svf2_q(s, res), passes),
    }
}

/// `synth::vintage_run`: LEVE = 2 passadas a 1x; ALTA = 3 passadas a 2x; FIEL = ALTA com `vepoca_fiel`.
#[inline(always)]
pub fn vepoca_run<V: Vf>(m: &crate::vafilter::Model, st: &mut [V; 8], xp: &mut V, x: V, g: V, res: f32, hq: bool, fiel: bool) -> V {
    if fiel {
        let a = vepoca_fiel(m, st, V::s(0.5) * (*xp + x), g, res, 3);
        let b = vepoca_fiel(m, st, x, g, res, 3);
        *xp = x;
        V::s(0.5) * (a + b)
    } else if hq {
        let a = vepoca(m, st, V::s(0.5) * (*xp + x), g, res, 3);
        let b = vepoca(m, st, x, g, res, 3);
        *xp = x;
        V::s(0.5) * (a + b)
    } else {
        *xp = x;
        vepoca(m, st, x, g, res, 2)
    }
}

/// Uma função comum em cada pista (as da biblioteca C, para o resultado sair igual).
#[inline(always)]
pub fn mapa<V: Vf>(x: V, f: impl Fn(f32) -> f32) -> V {
    let mut a = [0f32; LMAX];
    x.store(&mut a);
    // as pistas vazias repetem a primeira voz: com 1 a 3 notas a função é chamada só uma vez por valor
    let (mut x0, mut y0) = (a[0], f(a[0]));
    a[0] = y0;
    for z in a[1..V::N].iter_mut() {
        if z.to_bits() != x0.to_bits() {
            (x0, y0) = (*z, f(*z));
        }
        *z = y0;
    }
    V::load(&a)
}

/// Guarda a última conta de uma função pura: enquanto o valor não muda em nenhuma pista (envelope
/// parado, altura fixa), devolve o resultado guardado.
#[derive(Clone, Copy)]
pub struct Guarda<V: Vf> {
    x: [f32; LMAX],
    y: V,
}
impl<V: Vf> Guarda<V> {
    #[inline(always)]
    pub fn nova() -> Self {
        Self { x: [f32::NAN; LMAX], y: V::s(0.0) }
    }
    #[inline(always)]
    pub fn faz(&mut self, x: V, f: impl Fn(V) -> V) -> V {
        // (NaN nunca é igual, então a primeira vez sempre calcula)
        let m = x.ge(V::load(&self.x)).and(V::load(&self.x).ge(x));
        if m.bits() != cheia::<V>() {
            x.store(&mut self.x);
            self.y = f(x);
        }
        self.y
    }
}

/// O número da pista `j`.
#[inline(always)]
pub fn pista<V: Vf>(v: &V, j: usize) -> f32 {
    assert!(j < V::N);
    // SAFETY: F4 e F8 são 4 e 8 f32 seguidos na memória, e j < N
    unsafe { *(v as *const V as *const f32).add(j) }
}

/// Todas as pistas ligadas.
#[inline(always)]
pub fn cheia<V: Vf>() -> u32 {
    (1u32 << V::N) - 1
}

#[inline(always)]
pub fn entre<V: Vf>(x: V, a: f32, b: f32) -> V {
    x.max(V::s(a)).min(V::s(b))
}

/// `x.fract()`
#[inline(always)]
pub fn vfract<V: Vf>(x: V) -> V {
    x - x.trunc()
}

/// `x.rem_euclid(1.0)`
#[inline(always)]
pub fn vvolta<V: Vf>(x: V) -> V {
    let r = x - x.trunc();
    r + r.lt(V::s(0.0)).and(V::s(1.0))
}

/// `x.round()` (meio para longe do zero)
#[inline(always)]
pub fn vround<V: Vf>(x: V) -> V {
    let t = x.trunc();
    let um = V::s(1.0).or(x.and(V::s(-0.0)));
    t + vabs(x - t).ge(V::s(0.5)).and(um)
}

/// `fastmath::sin_turns`: sen(2π·p), igual bit a bit.
#[inline(always)]
pub fn vsin_voltas<V: Vf>(p: V) -> V {
    let c = V::s;
    let x = p - ((p + c(MAGIC)) - c(MAGIC));
    let x = c(0.25).lt(x).sel(c(0.5) - x, x.lt(c(-0.25)).sel(c(-0.5) - x, x));
    let a = x * c(TAU);
    let a2 = a * a;
    a * (c(1.0) + a2 * (c(-1.0 / 6.0) + a2 * (c(1.0 / 120.0) + a2 * (c(-1.0 / 5040.0) + a2 * (c(1.0 / 362_880.0) + a2 * c(-1.0 / 39_916_800.0))))))
}

/// sen(x): da biblioteca, pista por pista, ou (`rapido`) por polinômio.
#[inline(always)]
pub fn vsin<V: Vf>(x: V, rapido: bool) -> V {
    if rapido { vsin_voltas(x * V::s(1.0 / TAU)) } else { mapa(x, f32::sin) }
}

/// sen(2π·p)
#[inline(always)]
pub fn vsin_fase<V: Vf>(p: V, rapido: bool) -> V {
    if rapido { vsin_voltas(p) } else { mapa(p, |p| (TAU * p).sin()) }
}

/// cos(2π·p)
#[inline(always)]
pub fn vcos_fase<V: Vf>(p: V, rapido: bool) -> V {
    if rapido { vsin_voltas(p + V::s(0.25)) } else { mapa(p, |p| (TAU * p).cos()) }
}

/// e^x
#[inline(always)]
pub fn vexp<V: Vf>(x: V, rapido: bool) -> V {
    if rapido { vexp2(x * V::s(std::f32::consts::LOG2_E)) } else { mapa(x, f32::exp) }
}

/// 2^x (`2f32.powf(x)`)
#[inline(always)]
pub fn vpow2<V: Vf>(x: V, rapido: bool) -> V {
    if rapido { vexp2(x) } else { mapa(x, |x| 2f32.powf(x)) }
}

/// `synth_engines::blep` (2 pontos)
#[inline(always)]
pub fn vblep2<V: Vf>(t: V, dt: V) -> V {
    let um = V::s(1.0);
    let (a, b) = (t.lt(dt), (um - dt).lt(t));
    if a.or(b).bits() == 0 {
        return V::s(0.0);
    }
    let x = t / dt;
    let c1 = x + x - x * x - um;
    let x = (t - um) / dt;
    let c2 = x * x + x + x + um;
    a.sel(c1, b.and(c2))
}

/// Serra e pulso com polyBLEP de 2 pontos ou de 4 (`b4`).
#[inline(always)]
pub fn vserra<V: Vf>(ph: V, dt: V, b4: bool) -> V {
    V::s(2.0) * ph - V::s(1.0) - if b4 { vblep(ph, dt) } else { vblep2(ph, dt) }
}
#[inline(always)]
pub fn vpulso<V: Vf>(ph: V, dt: V, pw: V, b4: bool) -> V {
    let c = V::s;
    let y = ph.lt(pw).sel(c(1.0), c(-1.0)) + if b4 { vblep(ph, dt) } else { vblep2(ph, dt) };
    let t2 = ph - pw;
    let t2 = t2 + t2.lt(c(0.0)).and(c(1.0));
    y - if b4 { vblep(t2, dt) } else { vblep2(t2, dt) }
}

/// Sorteio (xorshift) de cada pista, de -1 a 1; só anda nas pistas da máscara `anda`.
#[inline(always)]
pub fn vsorteio<V: Vf>(rng: &mut [u32; LMAX], anda: u32) -> V {
    let mut a = [0f32; LMAX];
    for (j, r) in rng.iter_mut().enumerate() {
        let mut x = *r;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        a[j] = (x as f32 / u32::MAX as f32) * 2.0 - 1.0;
        *r = if anda >> j & 1 != 0 { x } else { *r };
    }
    V::load(&a)
}

// ---- as contas dos filtros de meia banda de `oversample` ----

/// Linha de atraso com escrita dobrada (`oversample::Line`).
#[derive(Clone, Copy)]
pub struct Linha<V: Vf, const L: usize, const D: usize> {
    pub buf: [V; D],
    w: usize,
}

impl<V: Vf, const L: usize, const D: usize> Linha<V, L, D> {
    /// `f(i)` = a amostra de `i` passos atrás (0 = a mais nova)
    #[inline(always)]
    pub fn nova(f: impl Fn(usize) -> V) -> Self {
        let mut buf = [V::s(0.0); D];
        for i in 0..L {
            buf[i] = f(i);
            buf[i + L] = buf[i];
        }
        Self { buf, w: 0 }
    }
    #[inline(always)]
    pub fn push(&mut self, x: V) {
        self.w = if self.w == 0 { L - 1 } else { self.w - 1 };
        self.buf[self.w] = x;
        self.buf[self.w + L] = x;
    }
    #[inline(always)]
    pub fn last(&self) -> &[V; L] {
        self.buf[self.w..self.w + L].try_into().unwrap()
    }
}

#[inline(always)]
pub fn vhb<V: Vf, const L: usize, const N: usize>(s: &[V; L], c: &[f32; N]) -> V {
    let m = 2 * N - 1;
    let mut y = V::s(0.5) * s[m];
    for j in 0..N {
        let k = 2 * j + 1;
        y = y + V::s(c[j]) * (s[m - k] + s[m + k]);
    }
    y
}

#[inline(always)]
pub fn vhb_up<V: Vf, const L: usize, const N: usize>(s: &[V; L], c: &[f32; N]) -> [V; 2] {
    let h = N - 1;
    let mut y = V::s(0.0);
    for j in 0..N {
        y = y + V::s(c[j]) * (s[h - j] + s[h + 1 + j]);
    }
    [V::s(2.0) * y, s[h]]
}

// ---- peças dos efeitos: os dois canais (esquerdo e direito) nas pistas 0 e 1 ----

impl F4 {
    #[inline(always)]
    pub fn par(x: [f32; 2]) -> Self {
        unsafe { F4(_mm_set_ps(0.0, 0.0, x[1], x[0])) }
    }
    #[inline(always)]
    pub fn lr(self) -> [f32; 2] {
        [pista(&self, 0), pista(&self, 1)]
    }
}

/// Biquad (forma direta II transposta) dos dois canais; o estado fica aqui durante o bloco.
#[derive(Clone, Copy)]
pub struct Bi2 {
    b: [F4; 3],
    a: [F4; 2],
    pub z: [F4; 2],
}
impl Bi2 {
    /// `z[c]` = estado do canal `c`
    #[inline(always)]
    pub fn novo(b: [f32; 3], a: [f32; 2], z: [[f32; 2]; 2]) -> Self {
        Self { b: b.map(F4::s), a: a.map(F4::s), z: [F4::par([z[0][0], z[1][0]]), F4::par([z[0][1], z[1][1]])] }
    }
    #[inline(always)]
    pub fn run(&mut self, x: F4) -> F4 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = limpa(self.b[1] * x - self.a[0] * y + self.z[1]);
        self.z[1] = limpa(self.b[2] * x - self.a[1] * y);
        y
    }
    #[inline(always)]
    pub fn estado(&self) -> [[f32; 2]; 2] {
        let (p, q) = (self.z[0].lr(), self.z[1].lr());
        [[p[0], q[0]], [p[1], q[1]]]
    }
}
