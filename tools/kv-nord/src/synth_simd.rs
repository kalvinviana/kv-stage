//! SIMULAÇÃO: várias vozes do synth ANALOG calculadas juntas (SIMD), 4 (SSE2) ou 8 (AVX2) por vez.
//!
//! Só as ferramentas de teste ligam (`KV_SIMD=4|8` no kv-bench e no kv-golden, e `kv-bench simd`);
//! no KV Stage `KvSynth::simd` é sempre 0 e nada daqui roda.
//!
//! Como funciona: a cada `CHUNK` amostras as vozes que estão tocando são copiadas para grupos de
//! 4 ou 8 "pistas", cada conta do `render_frame` é feita nas pistas todas de uma vez e, no fim, o
//! estado volta para as vozes. As contas são as mesmas e na mesma ordem (sem FMA), então o som
//! tem de sair idêntico bit a bit; o `kv-golden` confere.
//!
//! O que o protótipo cobre (`simd_serve`): motor ANALOG com SAW (e SYNC), SUPER SAW ou PULSE,
//! unison, DRIVE, filtros LP12, LP24 e escada, envelopes, LFO, vibrato, MORPH, acento e glide,
//! com a SOBREAMOSTRAGEM desligada. O resto continua uma voz por vez.
use super::*;
use std::arch::x86_64::*;
use std::ops::{Add, Div, Mul, Sub};

/// amostras calculadas entre uma cópia do estado das vozes e a seguinte
const CHUNK: usize = 128;
/// maior número de pistas
const LMAX: usize = 8;

/// Um vetor de `N` números. As comparações devolvem máscaras (todos os bits 1 onde vale).
trait Vf: Copy + Add<Output = Self> + Sub<Output = Self> + Mul<Output = Self> + Div<Output = Self> {
    const N: usize;
    fn s(x: f32) -> Self;
    fn load(a: &[f32; LMAX]) -> Self;
    fn store(self, a: &mut [f32; LMAX]);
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

// SAFETY (os dois tipos): F4 só usa SSE2, que todo x86-64 tem; F8 só é usado dentro de `rodar8`,
// chamado depois de conferir que o processador tem AVX2.
#[derive(Clone, Copy)]
struct F4(__m128);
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
    fn tan_filter(self) -> Self {
        unsafe {
            let lo = tan_f64!($ _mm_cvtps_pd(self.0), _mm_set1_pd, _mm_add_pd, _mm_mul_pd, _mm_div_pd);
            let hi = tan_f64!($ _mm_cvtps_pd(_mm_movehl_ps(self.0, self.0)), _mm_set1_pd, _mm_add_pd, _mm_mul_pd, _mm_div_pd);
            F4(_mm_movelh_ps(_mm_cvtpd_ps(lo), _mm_cvtpd_ps(hi)))
        }
    }
}

#[derive(Clone, Copy)]
struct F8(__m256);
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
fn vabs<V: Vf>(x: V) -> V {
    x.sem(V::s(-0.0))
}

#[inline(always)]
fn vtanh<V: Vf>(x: V) -> V {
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
fn vexp2<V: Vf>(x: V) -> V {
    let c = V::s;
    let x = x.max(c(-120.0)).min(c(120.0));
    let kb = x + c(MAGIC);
    let k = kb - c(MAGIC);
    let r = (x - k) * c(std::f32::consts::LN_2);
    let p = c(1.0) + r * (c(1.0) + r * (c(0.5) + r * (c(1.0 / 6.0) + r * (c(1.0 / 24.0) + r * (c(1.0 / 120.0) + r * (c(1.0 / 720.0) + r * c(1.0 / 5040.0)))))));
    p * V::pow2_magic(kb)
}

#[inline(always)]
fn vlog2<V: Vf>(x: V) -> V {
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
fn vblep<V: Vf>(t: V, dt: V) -> V {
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
fn passo<V: Vf>(ph: V, dt: V) -> (V, V) {
    let p = ph + dt;
    let v = p.ge(V::s(1.0));
    (p - v.and(V::s(1.0)), v)
}

#[inline(always)]
fn limpa<V: Vf>(x: V) -> V {
    x.sem(vabs(x).lt(V::s(1e-20)))
}

#[inline(always)]
fn vsvf<V: Vf>(st: &mut [V; 2], x: V, a1: V, a2: V, a3: V) -> V {
    let v3 = x - st[1];
    let v1 = a1 * st[0] + a2 * v3;
    let v2 = st[1] + a2 * st[0] + a3 * v3;
    st[0] = limpa(V::s(2.0) * v1 - st[0]);
    st[1] = limpa(V::s(2.0) * v2 - st[1]);
    v2
}

#[inline(always)]
fn vcoef<V: Vf>(g: V, q: V) -> [V; 4] {
    let k = V::s(1.0) / q;
    let a1 = V::s(1.0) / (V::s(1.0) + g * (g + k));
    let a2 = g * a1;
    [k, a1, a2, g * a2]
}

#[inline(always)]
fn vladder<V: Vf>(s: &mut [V; 8], x: V, g: V, res: f32) -> V {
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

/// Envelope de todas as pistas; `st` guarda o estágio (0 a 3) como número.
#[inline(always)]
fn venv<V: Vf>(v: &mut V, st: &mut V, k: &EnvK) -> V {
    let c = V::s;
    let x = *v;
    let (e1, e2, e3) = (st.ge(c(0.5)).and(st.lt(c(1.5))), st.ge(c(1.5)).and(st.lt(c(2.5))), st.ge(c(2.5)));
    let a = x + (c(1.35) - x) * c(k.a);
    let cheio = a.ge(c(1.0));
    let a = cheio.sel(c(1.0), a);
    let d = if !k.hold { x + (c(k.s) - x) * c(k.d) } else { x + (c(k.s).max(x.min(c(1.0))) - x) * c(0.001) };
    let r = x - x * c(k.r);
    let fim = r.lt(c(1e-5));
    let r = r.sem(fim);
    *v = e1.sel(a, e2.sel(d, e3.sel(r, x)));
    *st = e1.and(cheio).sel(c(2.0), *st).sem(e3.and(fim));
    *v
}

/// O que vale para todas as vozes em uma amostra.
#[derive(Clone, Copy, Default)]
struct Quadro {
    vib_wave: f32,
    cents_lfo: f32,
    ctrl: f32,
    cut_oct: f32,
    res: f32,
    fenv_amt: f32,
    acc_cap_k: f32,
}

/// O que não muda dentro do bloco.
struct Bloco {
    uni: usize,
    glide_k: f32,
    bend: f32,
    amp_k: EnvK,
    fenv_k: EnvK,
    fe_sign: f32,
    kt: f32,
    kt_lim: f32,
    vel_amp: f32,
    vel_filter: f32,
    drive: f32,
    acc_k: f32,
}

/// Vozes -> pistas: um campo de cada voz do grupo (as pistas sem voz ficam em 0).
#[inline(always)]
fn junta<V: Vf>(vz: &[Voice; MAX_VOICES], ids: &[usize], f: impl Fn(&Voice) -> f32) -> V {
    let mut a = [0f32; LMAX];
    for (x, &i) in a.iter_mut().zip(ids) {
        *x = f(&vz[i]);
    }
    V::load(&a)
}

/// Pistas -> vozes.
#[inline(always)]
fn solta<V: Vf>(x: V, vz: &mut [Voice; MAX_VOICES], ids: &[usize], f: impl Fn(&mut Voice, f32)) {
    let mut a = [0f32; LMAX];
    x.store(&mut a);
    for (x, &i) in a.iter().zip(ids) {
        f(&mut vz[i], *x);
    }
}

impl KvSynth {
    /// O protótipo sabe tocar o som de agora?
    pub fn simd_serve(&self) -> bool {
        self.engine == Engine::Analog
            && self.smp.is_none()
            && self.oversample == 0
            && self.arp == Arp::Off
            && matches!(self.wave, Wave::Saw | Wave::SuperSaw | Wave::Pulse)
            && (!self.filter_on || matches!(self.filter, Filter::Lp12 | Filter::Lp24 | Filter::Ladder))
            && self.osc2_level <= 0.0
            && !(self.mono && self.duo)
            && self.sub_level <= 0.0
            && self.noise_level <= 0.0
            && self.ring_depth <= 0.0
            && self.hp_cutoff <= 12.0
    }

    /// Bloco estéreo com as vozes em grupos de `self.simd` (ou uma por vez, se o som não servir).
    pub fn render_block_simd(&mut self, l: &mut [f32], r: &mut [f32]) {
        if self.simd == 0 || !self.simd_serve() {
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                [*a, *b] = self.render_frame();
            }
            self.simd_quadros[0] += l.len() as u64;
            return;
        }
        for (a, b) in l.chunks_mut(CHUNK).zip(r.chunks_mut(CHUNK)) {
            self.pedaco(a, b);
        }
        self.simd_quadros[1] += l.len() as u64;
    }

    fn pedaco(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = out_l.len();
        let sr = self.sr;
        let uni = self.unison.min(3) as usize + 1;
        // ---- por amostra, igual para todas as vozes (as mesmas contas do `render_frame`) ----
        let mk = self.memo.get(M_MK, [sr, 0.0, 0.0, 0.0], || 1.0 - (-1.0 / (0.005 * sr)).exp());
        let mut q = [Quadro::default(); CHUNK];
        for x in q[..n].iter_mut() {
            let lfo = self.lfo();
            self.vib_ph = (self.vib_ph + self.vib_rate / sr).fract();
            x.vib_wave = (self.vib_ph * TAU).sin();
            let mut mo = [0f32; MORPH_N];
            for src in 0..3 {
                self.morph_s[src] += (self.morph_src[src].clamp(0.0, 1.0) - self.morph_s[src]) * mk;
                let y = self.morph_s[src];
                if y > 1e-4 {
                    for (d, m) in mo.iter_mut().enumerate() {
                        *m += y * self.morph[src][d];
                    }
                }
            }
            let res = (self.resonance + mo[MORPH_RES]).clamp(0.0, 1.0);
            x.res = res;
            x.fenv_amt = self.filter_env + mo[MORPH_FENV];
            let lfo_amt = self.lfo_amount + mo[MORPH_LFO];
            x.ctrl = (self.osc_ctrl + mo[MORPH_CTRL]).clamp(0.0, 1.0);
            x.cut_oct = mo[MORPH_CUTOFF] * 5.0;
            match self.lfo_dest {
                LfoDest::Pitch => x.cents_lfo = lfo * lfo_amt * 1200.0,
                LfoDest::OscCtrl => x.ctrl = (x.ctrl + lfo * lfo_amt * 0.5).clamp(0.0, 1.0),
                LfoDest::Cutoff => x.cut_oct += lfo * lfo_amt * 4.0,
                LfoDest::Off => {}
            }
            x.acc_cap_k = self.memo.get(M_ACC_CAP, [res, sr, 0.0, 0.0], || 1.0 - (-1.0 / ((0.005 + 0.06 * res) * sr)).exp());
        }
        let glide = self.glide;
        let (a, d, s, r) = (self.attack, self.decay, self.sustain, self.release);
        let (fa, fd, fs, fr) = if self.fenv_own { (self.fenv_attack, self.fenv_decay, self.fenv_sustain, self.fenv_release) } else { (a, d, s, r) };
        let bc = self.bend_cents;
        let kt = self.key_track.clamp(0.0, 1.0);
        let b = Bloco {
            uni,
            glide_k: if glide > 0.0 { self.memo.get(M_GLIDE, [glide, sr, 0.0, 0.0], || 1.0 - (-1.0 / (glide * sr * 0.3)).exp()) } else { 1.0 },
            bend: self.memo.get(M_BEND, [bc, 0.0, 0.0, 0.0], || 2f32.powf(bc / 1200.0)),
            amp_k: self.memo.env(0, a, d, s, r, sr),
            fenv_k: self.memo.env(1, fa, fd, fs, fr, sr),
            fe_sign: if self.fenv_invert { -1.0 } else { 1.0 },
            kt,
            kt_lim: self.memo.get(M_KT, [kt, 0.0, 0.0, 0.0], || 16f32.powf(kt)),
            vel_amp: self.vel_amp.clamp(0.0, 1.0),
            vel_filter: self.vel_filter.clamp(0.0, 1.0),
            drive: self.drive.clamp(0.0, 1.0),
            acc_k: self.memo.get(M_ACC, [sr, 0.0, 0.0, 0.0], || (-1.0 / (0.15 * sr)).exp()),
        };
        self.atualiza_pan(uni);
        // ---- as vozes, em grupos, na ordem de sempre (a soma sai igual) ----
        out_l.fill(0.0);
        out_r.fill(0.0);
        let mut ids = [0usize; MAX_VOICES];
        let mut nv = 0;
        for (i, v) in self.voices.iter().enumerate() {
            if v.active {
                ids[nv] = i;
                nv += 1;
            }
        }
        if self.simd >= 8 && std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: o processador tem AVX2 (conferido na linha de cima)
            unsafe { self.rodar8(&ids[..nv], &q[..n], &b, out_l, out_r) }
        } else {
            for g in ids[..nv].chunks(4) {
                self.grupo::<F4>(g, &q[..n], &b, out_l, out_r);
            }
        }
        // ---- sobra da voz roubada e bloqueio de corrente contínua ----
        let k = 1.0 - TAU * 8.0 / sr;
        for (l, r) in out_l.iter_mut().zip(out_r.iter_mut()) {
            if self.steal_tail != [0.0; 2] {
                *l += self.steal_tail[0];
                *r += self.steal_tail[1];
                for t in self.steal_tail.iter_mut() {
                    *t *= self.steal_k;
                    if t.abs() < 1e-7 {
                        *t = 0.0;
                    }
                }
            }
            let yl = *l - self.dc[0] + k * self.dc[1];
            let yr = *r - self.dc[2] + k * self.dc[3];
            self.dc = [*l, if yl.abs() < 1e-20 { 0.0 } else { yl }, *r, if yr.abs() < 1e-20 { 0.0 } else { yr }];
            [*l, *r] = [yl, yr];
        }
    }

    #[target_feature(enable = "avx2")]
    unsafe fn rodar8(&mut self, ids: &[usize], q: &[Quadro], b: &Bloco, out_l: &mut [f32], out_r: &mut [f32]) {
        for g in ids.chunks(8) {
            // a sobra de até 4 vozes vai num grupo menor
            if g.len() > 4 {
                self.grupo::<F8>(g, q, b, out_l, out_r);
            } else {
                self.grupo::<F4>(g, q, b, out_l, out_r);
            }
        }
    }

    #[inline(always)]
    fn grupo<V: Vf>(&mut self, ids: &[usize], q: &[Quadro], b: &Bloco, out_l: &mut [f32], out_r: &mut [f32]) {
        let c = V::s;
        let sr = self.sr;
        let wave = self.wave;
        let n_osc = if wave == Wave::SuperSaw { MAX_OSC } else { b.uni };
        // ---- vozes -> pistas ----
        let vz = &mut self.voices;
        macro_rules! pega {
            ($($c:ident),*) => { $(let $c: V = junta(vz, ids, |v| v.$c);)* };
        }
        macro_rules! pega_mut {
            ($($c:ident),*) => { $(let mut $c: V = junta(vz, ids, |v| v.$c);)* };
        }
        pega!(vel, target_freq, target_freq2, cut_var);
        pega_mut!(freq, freq2, drift, drift_target, vib_time, acc_env, acc_cap);
        let (mut amp_v, mut amp_s): (V, V) = (junta(vz, ids, |v| v.amp.v), junta(vz, ids, |v| v.amp.stage as f32));
        let (mut fe_v, mut fe_s): (V, V) = (junta(vz, ids, |v| v.fenv.v), junta(vz, ids, |v| v.fenv.stage as f32));
        let (mut ph, mut slave) = ([c(0.0); MAX_OSC], [c(0.0); MAX_OSC]);
        for k in 0..n_osc {
            ph[k] = junta(vz, ids, |v| v.osc[k].ph);
            slave[k] = junta(vz, ids, |v| v.osc[k].slave);
        }
        let escada = self.filter_on && self.filter == Filter::Ladder;
        let n_svf = match self.filter {
            Filter::Lp12 if self.filter_on => 2,
            Filter::Lp24 if self.filter_on => 4,
            _ => 0,
        };
        let mut lad = [[c(0.0); 8]; 2];
        let mut svf = [[c(0.0); 2]; 4];
        if escada {
            for ch in 0..2 {
                for k in 0..8 {
                    lad[ch][k] = junta(vz, ids, |v| v.s[ch][k]);
                }
            }
        }
        for j in 0..n_svf {
            for k in 0..2 {
                svf[j][k] = junta(vz, ids, |v| v.svf[j][k]);
            }
        }
        let mut last = [c(0.0); 2];
        // últimos volumes (o `g_hist` das vozes)
        let mut gh = [c(0.0); G_HIST];
        // a deriva muda de alvo a cada ~0,4 s, em horas diferentes: conta até a próxima
        let dr_max = (sr * 0.4) as u32;
        let falta = |vz: &[Voice; MAX_VOICES], ja: u32| ids.iter().map(|&i| (dr_max + 1).saturating_sub(vz[i].drift_t + ja).max(1)).min().unwrap_or(u32::MAX);
        let mut dr_ja = 0u32;
        let mut dr_falta = falta(vz, 0);

        // ---- constantes ----
        let (glide_k, bend, acc_k) = (c(b.glide_k), c(b.bend), c(b.acc_k));
        let dr_k = c(1.0 / (sr * 0.5));
        let usa_env_osc = self.osc_env_on;
        let (drive_g, drive_out) = (c(1.0 + 5.0 * b.drive), c(1.5 / (1.5 + 5.0 * b.drive)));
        let norm = c((if wave == Wave::SuperSaw { 0.5 } else { 1.0 / (n_osc as f32).sqrt() }) * std::f32::consts::SQRT_2);
        let mut soma = [0f32; LMAX];

        for (t, x) in q.iter().enumerate() {
            let amp = venv(&mut amp_v, &mut amp_s, &b.amp_k);
            let fe = venv(&mut fe_v, &mut fe_s, &b.fenv_k);
            freq = freq + (target_freq - freq) * glide_k;
            freq2 = freq2 + (target_freq2 - freq2) * glide_k;
            acc_env = acc_env * acc_k;
            acc_cap = acc_cap + (acc_env - acc_cap) * c(x.acc_cap_k);
            // deriva analógica
            dr_ja += 1;
            dr_falta -= 1;
            if dr_falta == 0 {
                let mut a = [0f32; LMAX];
                drift_target.store(&mut a);
                for (j, &i) in ids.iter().enumerate() {
                    let v = &mut vz[i];
                    v.drift_t += dr_ja;
                    if v.drift_t > dr_max {
                        v.drift_t = 0;
                        v.rng ^= v.rng << 13;
                        v.rng ^= v.rng >> 17;
                        v.rng ^= v.rng << 5;
                        a[j] = (v.rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
                    }
                }
                drift_target = V::load(&a);
                dr_ja = 0;
                dr_falta = falta(vz, 0);
            }
            drift = drift + (drift_target - drift) * dr_k;
            // vibrato
            vib_time = vib_time + c(1.0 / sr);
            let vib_amt = match self.vibrato {
                Vibrato::Off => c(0.0),
                Vibrato::On => c(1.0),
                Vibrato::Delay => ((vib_time - c(self.vib_delay)) / c(0.6)).max(c(0.0)).min(c(1.0)),
                Vibrato::Ctrl => c(self.vibrato_ctrl),
            };
            let env_osc = if usa_env_osc { c(self.osc_env) * fe * c(1200.0) } else { c(0.0) };
            let cents = c(self.analog * 4.0) * drift + vib_amt * c(self.vib_depth) * c(x.vib_wave) + env_osc;
            let cents = if self.lfo_dest == LfoDest::Pitch { cents + c(x.cents_lfo) } else { cents };
            let ctrl = if self.env_ctrl != 0.0 { (c(x.ctrl) + c(self.env_ctrl) * fe).max(c(0.0)).min(c(1.0)) } else { c(x.ctrl) };
            let f = freq * bend * vexp2(cents * c(1.0 / 1200.0));

            // ---- osciladores (`analog_bank`) ----
            let (mut l, mut rr) = (c(0.0), c(0.0));
            let sem_sync = ctrl.lt(c(0.02));
            let tem_sync = wave == Wave::Saw && sem_sync.bits() != (1u32 << V::N) - 1;
            for k in 0..n_osc {
                let det = if wave == Wave::SuperSaw {
                    const D: [f32; 7] = [0.0, -0.11, 0.11, -0.063, 0.063, -0.019, 0.019];
                    c(D[k]) * (c(0.05) + c(0.95) * ctrl) * c(1.0 + 0.2 * (b.uni as f32 - 1.0))
                } else {
                    c(self.uni_det[k])
                };
                let fk = f * (c(1.0) + det);
                let dt = (fk / c(sr)).min(c(0.45));
                let p = ph[k];
                let (p_novo, volta) = passo(p, dt);
                ph[k] = p_novo;
                let y = match wave {
                    Wave::Pulse => {
                        let pw = c(0.5) - c(0.45) * ctrl;
                        let y = p.lt(pw).sel(c(1.0), c(-1.0)) + vblep(p, dt);
                        let t2 = p - pw;
                        let t2 = t2 + t2.lt(c(0.0)).and(c(1.0));
                        y - vblep(t2, dt)
                    }
                    _ if !tem_sync => {
                        let y = c(2.0) * p - c(1.0) - vblep(p, dt);
                        if wave == Wave::SuperSaw && k > 0 { y * (c(0.25) + c(0.6) * ctrl) } else { y }
                    }
                    _ => {
                        // SYNC: o mestre zera o escravo
                        let ratio = c(1.0) + c(4.0) * ctrl;
                        let sdt = (dt * ratio).min(c(0.45));
                        let e = volta.sel(p_novo * ratio, slave[k]);
                        // nas pistas sem SYNC toca a própria fase (e o escravo não anda)
                        let (o, od) = (sem_sync.sel(p, e), sem_sync.sel(dt, sdt));
                        let y = c(2.0) * o - c(1.0) - vblep(o, od);
                        slave[k] = sem_sync.sel(slave[k], passo(e, sdt).0);
                        y
                    }
                };
                l = l + y * c(self.pan_gains[k].0);
                rr = rr + y * c(self.pan_gains[k].1);
            }
            l = l * norm;
            rr = rr * norm;
            // DRIVE antes do filtro
            if b.drive > 0.0 {
                l = vtanh(l * drive_g) * drive_out;
                rr = vtanh(rr * drive_g) * drive_out;
            }
            // ---- filtro ----
            if self.filter_on {
                let keytrack = vexp2(c(b.kt) * vlog2(f * c(1.0 / 261.6)));
                let env_oct = c(x.fenv_amt) * fe * c(b.fe_sign) * c(7.0);
                let vel_oct = (vel - c(0.7)) * c(0.6) * c(b.vel_filter);
                let acc_oct = c(self.accent) * acc_cap * c(2.5);
                let fc = (c(self.cutoff) * keytrack.min(c(b.kt_lim)).max(c(1.0 / b.kt_lim)) * vexp2(env_oct + c(x.cut_oct) + vel_oct + acc_oct + c(self.analog * 0.08) * cut_var))
                    .max(c(20.0))
                    .min(c(sr * 0.45));
                let g = c(PI) * fc / c(sr);
                if escada {
                    // a exponencial da biblioteca C, pista por pista (para sair igual bit a bit)
                    let e = c(-TAU) * (fc / c(sr * 2.0)).min(c(0.45));
                    let mut a = [0f32; LMAX];
                    e.store(&mut a);
                    for z in a[..V::N].iter_mut() {
                        *z = 1.0 - z.exp();
                    }
                    let g = V::load(&a);
                    l = vladder(&mut lad[0], l, g, x.res);
                    rr = vladder(&mut lad[1], rr, g, x.res);
                } else if n_svf == 4 {
                    let g = g.tan_filter();
                    let [_, a1, a2, a3] = vcoef(g, c(0.54));
                    let [_, b1, b2, b3] = vcoef(g, c(0.7 + x.res * 12.0));
                    let y = vsvf(&mut svf[0], l, a1, a2, a3);
                    l = vtanh(vsvf(&mut svf[1], y, b1, b2, b3) * c(0.9)) / c(0.9);
                    let y = vsvf(&mut svf[2], rr, a1, a2, a3);
                    rr = vtanh(vsvf(&mut svf[3], y, b1, b2, b3) * c(0.9)) / c(0.9);
                } else {
                    let [_, a1, a2, a3] = vcoef(g.tan_filter(), c(0.6 + x.res * 9.0));
                    l = vsvf(&mut svf[0], l, a1, a2, a3);
                    rr = vsvf(&mut svf[1], rr, a1, a2, a3);
                }
            }
            // circuito: satura de leve os picos da ressonância
            l = vtanh(l * c(0.8)) * c(1.25);
            rr = vtanh(rr * c(0.8)) * c(1.25);
            let acc_g = c(1.0) + c(self.accent * 0.9) * acc_env;
            let g = amp * (c(1.0 - b.vel_amp) + c(b.vel_amp) * vel) * c(0.33) * acc_g;
            gh[t % G_HIST] = g;
            last = [l * g, rr * g];
            // soma na ordem das vozes, como o motor de sempre (assim sai igual bit a bit)
            last[0].store(&mut soma);
            for z in &soma[..ids.len()] {
                out_l[t] += z;
            }
            last[1].store(&mut soma);
            for z in &soma[..ids.len()] {
                out_r[t] += z;
            }
        }

        // ---- pistas -> vozes ----
        macro_rules! devolve {
            ($($c:ident),*) => { $(solta($c, vz, ids, |v, x| v.$c = x);)* };
        }
        devolve!(freq, freq2, drift, drift_target, vib_time, acc_env, acc_cap);
        solta(amp_v, vz, ids, |v, x| v.amp.v = x);
        solta(amp_s, vz, ids, |v, x| v.amp.stage = x as u8);
        solta(fe_v, vz, ids, |v, x| v.fenv.v = x);
        solta(fe_s, vz, ids, |v, x| v.fenv.stage = x as u8);
        for k in 0..n_osc {
            solta(ph[k], vz, ids, |v, x| v.osc[k].ph = x);
            solta(slave[k], vz, ids, |v, x| v.osc[k].slave = x);
        }
        if escada {
            for ch in 0..2 {
                for k in 0..8 {
                    solta(lad[ch][k], vz, ids, |v, x| v.s[ch][k] = x);
                }
            }
        }
        for j in 0..n_svf {
            for k in 0..2 {
                solta(svf[j][k], vz, ids, |v, x| v.svf[j][k] = x);
            }
        }
        solta(last[0], vz, ids, |v, x| v.last[0] = x);
        solta(last[1], vz, ids, |v, x| v.last[1] = x);
        let n = q.len();
        for t in n.saturating_sub(G_HIST)..n {
            solta(gh[t % G_HIST], vz, ids, |v, x| v.g_hist[(v.g_w as usize + t) % G_HIST] = x);
        }
        for &i in ids {
            let v = &mut vz[i];
            v.g_w = ((v.g_w as usize + n) % G_HIST) as u8;
            v.drift_t += dr_ja;
            // a voz que acabou de soltar fica livre (o resto do estado é zerado na próxima nota)
            v.active = v.amp.stage != 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Toca notas que entram, saem e roubam vozes, em blocos de tamanhos diferentes.
    fn toca(simd: u8, ajuste: &dyn Fn(&mut KvSynth)) -> (Vec<f32>, [u64; 2]) {
        let mut s = KvSynth::new(48_000.0);
        s.cutoff = 1800.0;
        s.resonance = 0.6;
        s.filter_env = 0.4;
        s.attack = 0.01;
        s.decay = 0.3;
        s.sustain = 0.6;
        s.release = 0.08;
        ajuste(&mut s);
        s.simd = simd;
        let mut som = Vec::new();
        let (mut l, mut r) = ([0f32; 480], [0f32; 480]);
        for b in 0..160usize {
            if b % 7 == 0 {
                s.note_on(30 + (b * 11 % 70) as u8, 40 + (b % 80) as u8);
            }
            if b % 7 == 5 && b % 3 != 0 {
                s.note_off(30 + ((b - 5) * 11 % 70) as u8);
            }
            let n = [480, 64, 129, 37][b % 4];
            s.render_block_simd(&mut l[..n], &mut r[..n]);
            som.extend_from_slice(&l[..n]);
            som.extend_from_slice(&r[..n]);
        }
        (som, s.simd_quadros)
    }

    #[test]
    fn vozes_juntas_soam_iguais_bit_a_bit() {
        type Ajuste = (&'static str, fn(&mut KvSynth));
        let casos: [Ajuste; 11] = [
            ("saw lp24", |_| {}),
            ("saw unison lp12", |s| { s.unison = 3; s.filter = Filter::Lp12; }),
            ("escada com drive", |s| { s.filter = Filter::Ladder; s.drive = 0.8; s.resonance = 1.0; }),
            ("sem filtro", |s| s.filter_on = false),
            ("pulse com lfo", |s| { s.wave = Wave::Pulse; s.lfo_dest = LfoDest::OscCtrl; s.lfo_amount = 0.9; }),
            ("super saw com lfo no corte", |s| { s.wave = Wave::SuperSaw; s.osc_ctrl = 0.7; s.lfo_dest = LfoDest::Cutoff; s.lfo_amount = 0.5; s.lfo_shape = LfoShape::SampleHold; }),
            ("sync com envelope", |s| { s.env_ctrl = 0.8; s.unison = 1; }),
            ("sync fixo", |s| s.osc_ctrl = 0.45),
            ("vibrato, glide e bend", |s| { s.vibrato = Vibrato::Delay; s.vib_delay = 0.1; s.glide = 0.1; s.mono = true; s.bend_cents = 130.0; s.osc_env = 0.3; }),
            ("acento e envelope proprio", |s| { s.accent = 0.8; s.fenv_own = true; s.fenv_decay = 0.1; s.fenv_sustain = 0.1; s.fenv_invert = true; }),
            ("morph", |s| { s.morph_src = [1.0, 0.4, 0.0]; s.morph[0] = [0.5, 0.3, 0.4, 0.2, 0.3, 0.0]; s.morph[1][MORPH_CUTOFF] = -0.6; }),
        ];
        for (nome, f) in casos {
            let (base, q) = toca(0, &f);
            assert_eq!(q[1], 0);
            assert!(base.iter().any(|x| x.abs() > 0.01), "{nome}: mudo");
            for n in [4, 8] {
                let (som, q) = toca(n, &f);
                assert!(q[1] > 0 && q[0] == 0, "{nome}: o SIMD não entrou");
                let dif = base.iter().zip(&som).position(|(a, b)| a.to_bits() != b.to_bits());
                assert_eq!(dif, None, "{nome}, {n} vozes por vez");
            }
        }
    }

    #[test]
    fn fora_do_prototipo_toca_uma_voz_por_vez() {
        let f = |s: &mut KvSynth| s.oversample = 1;
        let (base, _) = toca(0, &f);
        let (som, q) = toca(8, &f);
        assert_eq!(q[1], 0);
        assert!(base == som);
    }
}
