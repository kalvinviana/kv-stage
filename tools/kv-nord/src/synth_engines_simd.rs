//! Os motores do synth (`ExtVoice::tick`) em 4 ou 8 vozes de uma vez.
//!
//! As contas são as mesmas do `tick`, na mesma ordem. Seno, cosseno, exponencial e potência da
//! biblioteca C são chamados pista por pista (som igual bit a bit) ou, com `rapido`, trocados por
//! polinômios em SIMD (erro ~1e-7). GRANULAR e FÍSICO (leem linhas de atraso em pontos diferentes
//! de cada voz) continuam uma voz por vez, como o VCO SUB e o VPM; a RESSÍNTESE junta os parciais de cada voz.
use super::*;
use crate::simd::*;

// onde cada estado fica em `Motor::a`
const PH: usize = 0;
const PH2: usize = 1;
const T: usize = 2;
const OP_PH: usize = 3;
const OP_FB: usize = 7;
const VPH: usize = 9;
const VLFO: usize = 15;
const VBP: usize = 17;
const VWALK: usize = 19;
const BBD: usize = 21;
const NS: usize = 23;
const RE: usize = 47;
const IM: usize = 79;
const PAMP: usize = 111;
const AMP: usize = 143;
const PDEC: usize = 175;
const VAGAS: usize = 207;

/// Motores que têm versão em SIMD aqui.
pub fn serve(eng: Engine, fm4: &Fm4Op) -> bool {
    !matches!(eng, Engine::Analog | Engine::Granular | Engine::Physical | Engine::Resynth | Engine::VcoSub | Engine::Vpm) && !(eng == Engine::Fm4 && fm4.anti_alias)
}

/// Estados que cada motor usa (além do tempo desde a nota).
fn faixas(eng: Engine) -> &'static [(usize, usize)] {
    match eng {
        Engine::Wavetable | Engine::PhaseDist | Engine::Ppg => &[(PH, 1)],
        Engine::Fm | Engine::Dco => &[(PH, 2)],
        Engine::Fm4 => &[(OP_PH, 6)],
        Engine::RingAm => &[(OP_PH, 2)],
        Engine::Ipd => &[(OP_PH, 4)],
        Engine::Vector => &[(PH, 1), (VLFO, 1), (VWALK, 2)],
        Engine::La => &[(PH, 1), (VPH, 6), (VBP, 2)],
        Engine::Ensemble => &[(VPH, 6), (VLFO, 2), (BBD, 2)],
        Engine::Formant => &[(PH, 1), (VPH, 2), (NS, 6)],
        Engine::FilterBank => &[(PH, 1), (NS, 24)],
        Engine::Coupled => &[(OP_PH, 3), (VPH + 5, 1)],
        Engine::Noise => &[(NS, 4)],
        Engine::Additive => &[(RE, 160)],
        _ => &[],
    }
}

impl ExtVoice {
    #[inline(always)]
    fn vaga(&mut self, i: usize) -> &mut f32 {
        match i {
            PH => &mut self.ph,
            PH2 => &mut self.ph2,
            T => &mut self.t,
            _ if i < OP_FB => &mut self.op_ph[i - OP_PH],
            _ if i < VPH => &mut self.op_fb[i - OP_FB],
            _ if i < VLFO => &mut self.vph[i - VPH],
            _ if i < VBP => &mut self.vlfo[i - VLFO],
            _ if i < VWALK => &mut self.vbp[i - VBP],
            _ if i < BBD => &mut self.vwalk[i - VWALK],
            _ if i < NS => &mut self.bbd[i - BBD],
            _ if i < RE => &mut self.ns[(i - NS) / 2][(i - NS) % 2],
            _ if i < IM => &mut self.re[i - RE],
            _ if i < PAMP => &mut self.im[i - IM],
            _ if i < AMP => &mut self.pamp[i - PAMP],
            _ if i < PDEC => &mut self.add_amp[i - AMP],
            _ => &mut self.pdec[i - PDEC],
        }
    }
}

/// `Wavetables::sample` em todas as pistas.
#[inline(always)]
fn vsample<V: Vf>(w: &Wavetables, t: usize, pos: V, phase: V, dt: V, half: bool) -> V {
    Leitura::nova(phase, dt, half).le(w, t, pos)
}

/// O que a leitura de uma wavetable tem em comum entre tabelas com a mesma fase: o mip, o lugar no
/// ciclo e a troca gradual de mip (o VETOR lê 4 tabelas de uma vez).
struct Leitura<V: Vf> {
    /// onde ler dentro de um quadro (mip e amostra), em cada pista
    aqui: [usize; LMAX],
    /// o mesmo no mip seguinte, para as pistas que estão trocando
    depois: [usize; LMAX],
    a: V,
    /// pistas que misturam o mip seguinte, e quanto
    troca: V,
    k: V,
}

impl<V: Vf> Leitura<V> {
    #[inline(always)]
    fn nova(phase: V, dt: V, half: bool) -> Self {
        let c = V::s;
        let maxh = (c(0.45) / dt.max(c(1e-6))).max(c(1.0));
        let step = if half { 1 } else { 2 };
        // quantos mips têm harmônicos demais (os harmônicos só descem de um mip para o outro), e
        // quantos harmônicos tem o mip que ficou
        let mut conta = c(0.0);
        let mut hm = c(mip_harmonics(0) as f32);
        let mut m = 0;
        while m + step < MIPS {
            let demais = maxh.lt(c(mip_harmonics(m) as f32));
            if demais.bits() == 0 {
                break;
            }
            conta = conta + demais.and(c(1.0));
            m += step;
            hm = demais.sel(c(mip_harmonics(m) as f32), hm);
        }
        let ph = phase * c(N as f32);
        let iv = ph.trunc();
        let (mut mi, mut fi) = ([0f32; LMAX], [0f32; LMAX]);
        conta.store(&mut mi);
        iv.store(&mut fi);
        let (mut aqui, mut depois) = ([0usize; LMAX], [0usize; LMAX]);
        for j in 0..V::N {
            let (mip, i) = (mi[j] as usize * step, fi[j] as usize % N);
            aqui[j] = mip * PASSO_MIP + i;
            depois[j] = (mip + step).min(MIPS - 1) * PASSO_MIP + i;
        }
        let cabe = (conta * c(step as f32) + c(step as f32)).lt(c(MIPS as f32));
        let k = (c(MIP_FADE) - maxh / hm) / c(MIP_FADE - 1.0);
        Self { aqui, depois, a: ph - iv, troca: cabe.and(maxh.lt(hm * c(MIP_FADE))), k: k * k * (c(3.0) - c(2.0) * k) }
    }

    /// Uma posição da tabela diferente em cada pista.
    #[inline(always)]
    fn le(&self, w: &Wavetables, t: usize, pos: V) -> V {
        let c = V::s;
        let p = entre(pos, 0.0, 1.0) * c((FRAMES - 1) as f32);
        let f0 = p.trunc().min(c((FRAMES - 2) as f32));
        let mut fi = [0f32; LMAX];
        f0.store(&mut fi);
        let mut quadro = [0usize; LMAX];
        for (q, f) in quadro.iter_mut().zip(&fi) {
            *q = *f as usize * PASSO_QUADRO;
        }
        self.mistura(w, t, p - f0, &quadro)
    }

    /// A mesma posição em todas as pistas (o VETOR).
    #[inline(always)]
    fn le_fixa(&self, w: &Wavetables, t: usize, pos: f32) -> V {
        let p = pos.clamp(0.0, 1.0) * (FRAMES - 1) as f32;
        let f0 = (p as usize).min(FRAMES - 2);
        self.mistura(w, t, V::s(p - f0 as f32), &[f0 * PASSO_QUADRO; LMAX])
    }

    /// Dois quadros vizinhos misturados por `fr` e, em quem está trocando de mip, com o seguinte.
    #[inline(always)]
    fn mistura(&self, w: &Wavetables, t: usize, fr: V, quadro: &[usize; LMAX]) -> V {
        let t = &w.data[t.min(w.count - 1) * PASSO_TABELA..][..PASSO_TABELA];
        let y = self.um_mip(t, fr, quadro, &self.aqui);
        if self.troca.bits() == 0 {
            return y;
        }
        let y2 = self.um_mip(t, fr, quadro, &self.depois);
        self.troca.sel(y + (y2 - y) * self.k, y)
    }

    // (função, e não closure: uma closure com contas de `V` é compilada sem o AVX2 do `rodar8`, cada
    // instrução vira uma chamada, e a leitura das tabelas chegava a custar 4 vezes mais)
    #[inline(always)]
    fn um_mip(&self, t: &[f32], fr: V, quadro: &[usize; LMAX], x: &[usize; LMAX]) -> V {
        let um = V::s(1.0);
        let mut o = [0usize; LMAX];
        for j in 0..LMAX {
            o[j] = x[j] + quadro[j];
        }
        let (p, q) = V::pares(t, &o);
        let x0 = p * (um - self.a) + q * self.a;
        let (p, q) = V::pares(&t[PASSO_QUADRO..], &o);
        let x1 = p * (um - self.a) + q * self.a;
        x0 * (um - fr) + x1 * fr
    }
}

#[inline(always)]
fn vbp_coefs<V: Vf>(fc: V, bw: V, sr: f32) -> [V; 2] {
    let fc = entre(fc, 20.0, sr * 0.45);
    let g = (V::s(PI) * fc / V::s(sr)).tan_filter();
    let q = entre(fc / bw.max(V::s(0.5)), 0.5, 500.0);
    [g, V::s(1.0) / q]
}

/// `ExtVoice::bp_run`
#[inline(always)]
fn vbp_run<V: Vf>(s: &mut [V], g: V, k: V, x: V) -> V {
    let (um, dois) = (V::s(1.0), V::s(2.0));
    let a1 = um / (um + g * (g + k));
    let v1 = a1 * (s[0] + g * (x - s[1]));
    let v2 = s[1] + g * v1;
    s[0] = dois * v1 - s[0];
    s[1] = dois * v2 - s[1];
    v1 * k
}

/// O estado de um grupo de vozes nas pistas.
pub struct Motor<V: Vf> {
    a: [V; VAGAS],
    rng: [u32; LMAX],
    /// coeficientes dos ressonadores e a entrada que os gerou
    nc: [[V; 3]; 12],
    nk: Option<(V, V)>,
}

/// O que não muda no bloco.
#[derive(Clone, Copy)]
pub struct Fixo {
    pub eng: Engine,
    pub sub: u8,
    pub table: usize,
    /// taxa interna (já com a sobreamostragem)
    pub sr: f32,
    pub half: bool,
    pub os_fator: f32,
    pub rapido: bool,
}

impl<V: Vf> Motor<V> {
    #[inline(always)]
    pub fn junta(eng: Engine, ext: &mut [ExtVoice], ids: &[usize]) -> Self {
        let mut s = Self { a: [V::s(0.0); VAGAS], rng: [1; LMAX], nc: [[V::s(0.0); 3]; 12], nk: None };
        for (j, &i) in ids.iter().enumerate() {
            s.rng[j] = ext[i].rng;
        }
        for &(o, n) in [(T, 1)].iter().chain(faixas(eng)) {
            for k in o..o + n {
                let mut a = [0f32; LMAX];
                for (x, &i) in a.iter_mut().zip(ids) {
                    *x = *ext[i].vaga(k);
                }
                s.a[k] = V::load(&a);
            }
        }
        s
    }

    /// Devolve a pista `j` à voz dela.
    #[inline(always)]
    pub fn solta(&self, eng: Engine, ex: &mut ExtVoice, j: usize) {
        ex.rng = self.rng[j];
        for &(o, n) in [(T, 1)].iter().chain(faixas(eng)) {
            for k in o..o + n {
                *ex.vaga(k) = pista(&self.a[k], j);
            }
        }
        if matches!(eng, Engine::Formant | Engine::FilterBank | Engine::Noise) {
            // o `tick` de uma voz recalcula os coeficientes
            ex.nk = (0, 0, 0, u8::MAX, 0);
        }
    }

    /// `ExtVoice::tick`; `vivas` = pistas com voz tocando.
    #[inline(always)]
    pub fn tick(&mut self, b: &Fixo, ext: &mut [ExtVoice], ids: &[usize], vivas: u32, f: V, ctrl: V, env: V) -> V {
        let c = V::s;
        let (sr, sub, table, r) = (b.sr, b.sub, b.table, b.rapido);
        let um = c(1.0);
        let dt = (f / c(sr)).min(c(0.45));
        self.a[T] = self.a[T] + c(1.0 / sr);
        let ctrl1 = entre(ctrl, 0.0, 1.0);
        macro_rules! anda {
            ($k:expr, $d:expr) => { self.a[$k] = vfract(self.a[$k] + $d); };
        }
        macro_rules! escala_tecla {
            () => { c(FM_KEY_HZ).ge(f).sel(um, (c(FM_KEY_HZ) / f).raiz()) };
        }
        match b.eng {
            Engine::Wavetable => {
                let y = if let Some(w) = Wavetables::try_get() { vsample(w, table, ctrl, self.a[PH], dt, b.half) } else { c(0.0) };
                anda!(PH, dt);
                y * c(1.3)
            }
            Engine::Fm => {
                const R: [f32; 5] = [1.0, 2.0, 3.0, 0.5, 3.5];
                let q = R[(sub as usize).min(4)];
                let idx = ctrl * c(8.0) * (c(0.4) + c(0.6) * env) * escala_tecla!();
                let m = vsin_fase(self.a[PH2], r);
                let y = vsin(c(TAU) * self.a[PH] + idx * m, r);
                anda!(PH, dt);
                anda!(PH2, (dt * c(q)).min(c(0.45)));
                y
            }
            Engine::PhaseDist => {
                let d = (c(0.5) - c(0.49) * ctrl1).max((c(4.0) * dt).min(c(0.5)));
                let p = self.a[PH];
                let meio = c(0.5);
                let y = match sub {
                    0 => {
                        let ph = p.lt(d).sel(meio * p / d, meio + meio * (p - d) / (um - d));
                        c(0.0) - vcos_fase(ph, r)
                    }
                    1 => {
                        let q = vfract(p * c(2.0));
                        let ph = q.lt(d).sel(meio * q / d, meio);
                        let s = p.lt(meio).sel(um, c(-1.0));
                        (c(0.0) - vcos_fase(ph, r)) * s
                    }
                    2 => {
                        let ph = p.lt(d).sel(p / d, um);
                        c(0.0) - vcos_fase(ph, r)
                    }
                    3 => {
                        let (x, e) = (p * c(2.0), um + c(3.0) * ctrl);
                        let q = if r {
                            c(0.0).lt(x).and(vexp2(e * vlog2(x.max(c(1e-30)))))
                        } else {
                            let (mut a, mut k) = ([0f32; LMAX], [0f32; LMAX]);
                            x.store(&mut a);
                            e.store(&mut k);
                            for (z, k) in a[..V::N].iter_mut().zip(&k) {
                                *z = if *z < 1.0 { z.powf(*k) } else { *z };
                            }
                            V::load(&a)
                        };
                        let ph = p.lt(meio).sel(q * meio, meio + ((p - meio) * c(2.0)) * meio);
                        c(0.0) - if r { vcos_fase(c(2.0) * ph, true) } else { mapa(ph, |ph| (2.0 * TAU * ph).cos()) }
                    }
                    _ => {
                        let k = (um + c(14.0) * ctrl).min((c(0.4) / (dt * c(b.os_fator))).max(um));
                        let quina = c(TAU) * k + vsin(c(TAU) * k, r);
                        // `blamp`
                        let (x1, x2) = (p / dt - um, (p - um) / dt + um);
                        let bl = p.lt(dt).sel(c(0.0) - x1 * x1 * x1 / c(3.0), (um - dt).lt(p).and(x2 * x2 * x2 / c(3.0)));
                        ((um - p) * vsin(c(TAU) * p * k, r) + quina * dt * bl) * c(1.3)
                    }
                };
                anda!(PH, dt);
                y
            }
            Engine::Additive => {
                let (mut fa, mut ca, mut ta) = ([0f32; LMAX], [0f32; LMAX], [0f32; LMAX]);
                f.store(&mut fa);
                ctrl.store(&mut ca);
                (self.a[T] * c(sr)).store(&mut ta);
                let mut renova = false;
                let mut acerta = 0u32;
                for (j, &i) in ids.iter().enumerate() {
                    if vivas >> j & 1 == 0 {
                        continue;
                    }
                    let k = ext[i].add_key;
                    ext[i].add_amplitudes(sub, fa[j], ca[j]);
                    renova |= k != ext[i].add_key;
                    if ta[j] as u32 % 2048 == 0 {
                        acerta |= 1 << j;
                    }
                }
                if renova {
                    for k in 0..32 {
                        let mut a = [0f32; LMAX];
                        for (x, &i) in a.iter_mut().zip(ids) {
                            *x = ext[i].add_amp[k];
                        }
                        self.a[AMP + k] = V::load(&a);
                    }
                }
                let w1 = c(TAU) * f / c(sr);
                // (este giro fica com a biblioteca também no modo rápido: um erro nele acumula na fase)
                let (c1, s1) = if sub != 3 { (mapa(w1, f32::cos), mapa(w1, f32::sin)) } else { (um, c(0.0)) };
                let (mut ck, mut sk) = (um, c(0.0));
                let mut y = c(0.0);
                let zero = c(0.0);
                for k in 0..32 {
                    if sub != 3 {
                        let q = ck * c1 - sk * s1;
                        sk = sk * c1 + ck * s1;
                        ck = q;
                    }
                    let (pa, amp) = (self.a[PAMP + k], self.a[AMP + k]);
                    let toca = zero.lt(vabs(pa)).and(zero.lt(vabs(amp)));
                    let bits = toca.bits();
                    if bits == 0 {
                        continue;
                    }
                    let (cc, ss) = if sub == 3 {
                        let w = c(TAU) * (f * c(BELL[k % 8]) * c((1 + k / 8) as f32)) / c(sr);
                        if r { (vsin_voltas(w * c(1.0 / TAU) + c(0.25)), vsin_voltas(w * c(1.0 / TAU))) } else { (mapa(w, f32::cos), mapa(w, f32::sin)) }
                    } else {
                        (ck, sk)
                    };
                    let (x, z) = (self.a[RE + k], self.a[IM + k]);
                    let (nr, ni) = (x * cc - z * ss, x * ss + z * cc);
                    let np = pa * self.a[PDEC + k];
                    if bits == cheia::<V>() {
                        self.a[RE + k] = nr;
                        self.a[IM + k] = ni;
                        self.a[PAMP + k] = np;
                        y = y + ni * amp * pa;
                    } else {
                        self.a[RE + k] = toca.sel(nr, x);
                        self.a[IM + k] = toca.sel(ni, z);
                        self.a[PAMP + k] = toca.sel(np, pa);
                        y = toca.sel(y + ni * amp * pa, y);
                    }
                }
                if acerta != 0 {
                    let mut m = [0f32; LMAX];
                    for (j, x) in m.iter_mut().enumerate() {
                        *x = (acerta >> j & 1) as f32;
                    }
                    let m = c(0.5).lt(V::load(&m));
                    for k in 0..32 {
                        let (x, z) = (self.a[RE + k], self.a[IM + k]);
                        let q = m.sel((x * x + z * z).raiz().max(c(1e-9)), um);
                        self.a[RE + k] = x / q;
                        self.a[IM + k] = z / q;
                    }
                }
                y * c(0.65)
            }
            Engine::Fm4 => {
                let (mods, outs) = ALG4[table % 8];
                let waves = WAVESET[(table / 8) % 8];
                let ratios = RATIO4[(sub as usize).min(4)];
                let op = ext[ids[0]].fm4;
                let idx = ctrl * c(5.0) * (c(0.35) + c(0.65) * env) * escala_tecla!();
                let mut o = [c(0.0); 4];
                for k in (0..4).rev() {
                    let mut pm = c(0.0);
                    for j in 0..4 {
                        if mods[k] & (1 << j) != 0 {
                            pm = pm + o[j];
                        }
                    }
                    if k == 3 {
                        let fb = if op.feedback > 0.0 { c(op.feedback.min(1.0) * FM4_FB_MAX) } else { (ctrl * idx).min(c(FM4_FB_MAX)) };
                        pm = pm + c(0.5) * (self.a[OP_FB] + self.a[OP_FB + 1]) * fb;
                    }
                    let p = vvolta(self.a[OP_PH + k] + pm * c(0.25));
                    // `tx_wave`
                    let w = {
                        let sq = |x: V| x * vabs(x);
                        match waves[k] {
                            0..=3 | 8.. => {
                                let s = vsin_fase(p, r);
                                match waves[k] {
                                    1 => sq(s),
                                    2 => s.max(c(0.0)),
                                    3 => sq(s).max(c(0.0)),
                                    _ => s,
                                }
                            }
                            q => {
                                let s = if r { vsin_voltas(c(2.0) * p) } else { mapa(p, |p| (TAU * 2.0 * p).sin()) };
                                let s = match q {
                                    4 => s,
                                    5 => sq(s),
                                    6 => vabs(s),
                                    _ => vabs(sq(s)),
                                };
                                p.lt(c(0.5)).and(s)
                            }
                        }
                    };
                    o[k] = w * if outs & (1 << k) != 0 { um } else { idx };
                    let e = if op.attack[k] <= 0.0 && op.decay[k] <= 0.0 { um } else { mapa(self.a[T], |t| op.env(k, t)) };
                    o[k] = o[k] * c(op.level[k]) * e;
                    if k == 3 {
                        self.a[OP_FB] = self.a[OP_FB + 1];
                        self.a[OP_FB + 1] = w;
                    }
                    let q = if op.ratio[k] > 0.0 { op.ratio[k] } else { ratios[k] };
                    anda!(OP_PH + k, (dt * c(q)).min(c(0.45)));
                }
                let mut y = c(0.0);
                for k in 0..4 {
                    if outs & (1 << k) != 0 {
                        y = y + o[k];
                    }
                }
                y / c((outs.count_ones() as f32).sqrt())
            }
            Engine::RingAm => {
                let q = um + c(7.0) * ctrl;
                let (p1, p2) = (self.a[OP_PH], self.a[OP_PH + 1]);
                let d2 = (dt * q).min(c(0.45));
                let y = match sub {
                    0 => vsin_fase(p1, r) * vsin_fase(p2, r),
                    1 => vsin_fase(p1, r) * (c(0.6) + c(0.4) * vsin_fase(p2, r)),
                    2 => vserra(p1, dt, false) * vsin_fase(p2, r),
                    3 => vpulso(p1, dt, c(0.5), false) * vpulso(p2, d2, c(0.3), false) * c(0.7),
                    _ => {
                        let hz = c(2.76) * q * f;
                        let fade = entre((c(20_000.0) - hz) * c(1.0 / 4_000.0), 0.0, 1.0);
                        let s3 = if r { vsin_voltas(c(2.76) * p2) } else { mapa(p2, |p| (TAU * 2.76 * p).sin()) };
                        vsin_fase(p1, r) * (vsin_fase(p2, r) + c(0.5) * fade * s3) * c(0.8)
                    }
                };
                anda!(OP_PH, dt);
                anda!(OP_PH + 1, d2);
                y
            }
            Engine::Dco => {
                let (ph, sp) = (self.a[PH], self.a[PH2]);
                let ds = dt * c(0.5);
                let saw = if sub == 1 { c(0.0) } else { vserra(ph, dt, true) };
                let pul = if matches!(sub, 1 | 2 | 3) { vpulso(ph, dt, c(0.5) - c(0.45) * ctrl1, true) } else { c(0.0) };
                let subo = if sub == 2 { c(0.0) } else { vpulso(sp, ds, c(0.5), true) };
                let y = match sub {
                    0 => saw + c(0.6) * subo,
                    1 => pul + c(0.6) * subo,
                    2 => c(0.75) * (saw + pul),
                    3 => c(0.6) * (saw + pul) + c(0.5) * subo,
                    _ => subo + c(0.3) * saw,
                };
                self.a[PH] = passo(ph, dt).0;
                self.a[PH2] = passo(sp, ds).0;
                y * c(0.75)
            }
            Engine::Ppg => {
                let pos = match sub {
                    1 => ctrl + env * (um - ctrl),
                    2 => ctrl * (um - env),
                    3 => ctrl + c(0.25) * env,
                    _ => ctrl,
                };
                let pos = entre(pos, 0.0, 1.0);
                let l = c((FRAMES - 1) as f32);
                let pos = if sub == 4 { pos } else { vround(pos * l) / l };
                let y = if let Some(w) = Wavetables::try_get() { vsample(w, table, pos, self.a[PH], dt, b.half) } else { c(0.0) };
                anda!(PH, dt);
                vround(y * c(127.0)) / c(127.0) * c(1.3)
            }
            Engine::Vector => {
                let (x, y) = match sub {
                    0 => (ctrl, env),
                    1 => {
                        anda!(VLFO, (c(0.05) + c(1.5) * ctrl) / c(sr));
                        let l = self.a[VLFO];
                        (c(0.5) + c(0.45) * vcos_fase(l, r), c(0.5) + c(0.45) * vsin_fase(l, r))
                    }
                    2 => (env * (c(0.3) + c(0.7) * ctrl), env),
                    3 => (ctrl, c(0.5)),
                    _ => {
                        let mut ta = [0f32; LMAX];
                        (self.a[T] * c(sr)).store(&mut ta);
                        let mut hora = 0u32;
                        for (j, t) in ta[..ids.len()].iter().enumerate() {
                            hora |= ((*t as u32 % 64 == 0) as u32) << j;
                        }
                        hora &= vivas;
                        if hora != 0 {
                            let (q, z): (V, V) = (vsorteio(&mut self.rng, hora), vsorteio(&mut self.rng, hora));
                            let k = (c(0.002) + c(0.03) * ctrl) * c(64.0) / c(sr / 1000.0);
                            let mut m = [0f32; LMAX];
                            for (j, x) in m.iter_mut().enumerate() {
                                *x = (hora >> j & 1) as f32;
                            }
                            let m = c(0.5).lt(V::load(&m));
                            let (a, d) = (self.a[VWALK], self.a[VWALK + 1]);
                            self.a[VWALK] = m.sel(entre(a + q * k, 0.0, 1.0), a);
                            self.a[VWALK + 1] = m.sel(entre(d + z * k, 0.0, 1.0), d);
                        }
                        (self.a[VWALK], self.a[VWALK + 1])
                    }
                };
                let ph = self.a[PH];
                anda!(PH, dt);
                let Some(w) = Wavetables::try_get() else { return c(0.0) };
                let t = table % TABLES;
                let l = Leitura::nova(ph, dt, b.half);
                let a = l.le_fixa(w, t, 0.2);
                let q = l.le_fixa(w, (t + 8) % TABLES, 0.5);
                let e = l.le_fixa(w, (t + 16) % TABLES, 0.3);
                let d = l.le_fixa(w, (t + 40) % TABLES, 0.6);
                let (x, y) = (entre(x, 0.0, 1.0), entre(y, 0.0, 1.0));
                ((a * (um - x) + q * x) * (um - y) + (e * (um - x) + d * x) * y) * c(1.2)
            }
            Engine::La => self.la(b, vivas, f, dt, ctrl),
            Engine::Ipd => {
                let q = IPD_RATIO[table % 8];
                let idx = ctrl * c(4.0) * (c(0.3) + c(0.7) * env);
                let m1 = vsin_fase(self.a[OP_PH + 1], r);
                let m2 = vsin_fase(self.a[OP_PH + 3], r);
                let (c1p, c2p) = (self.a[OP_PH], self.a[OP_PH + 2]);
                let tau = c(TAU);
                let y = match sub {
                    0 => c(0.6) * (vsin(tau * c1p + idx * m1, r) + vsin(tau * c2p + idx * c(0.6) * m2, r)),
                    1 => c(0.8) * vsin_fase(c1p, r) * (um - ctrl + ctrl * m1) + c(0.4) * vsin_fase(c2p, r) * m2 * env,
                    2 => vsin(tau * c1p + idx * m1, r) * (c(0.6) + c(0.4) * m2 * ctrl),
                    3 => {
                        let z = vsin(tau * c2p + idx * c(0.5) * m2, r);
                        vsin(tau * c1p + idx * (m1 + z) * c(0.6), r)
                    }
                    _ => c(0.45) * (vsin_fase(c1p, r) + ctrl * m1 + vsin_fase(c2p, r) * c(0.7) + ctrl * c(0.5) * m2),
                };
                for k in 0..4 {
                    anda!(OP_PH + k, (dt * c(q[k])).min(c(0.45)));
                }
                y
            }
            Engine::Ensemble => {
                let feet: [(f32, f32); 2] = match sub {
                    0 => [(1.0, 0.8), (2.0, 0.55)],
                    1 => [(1.0, 1.0), (2.0, 0.0)],
                    2 => [(0.5, 0.8), (1.0, 0.6)],
                    3 => [(0.5, 1.0), (1.0, 0.25)],
                    _ => [(1.0, 0.8), (1.0, 0.8)],
                };
                anda!(VLFO, c(0.63 / sr));
                anda!(VLFO + 1, c(6.1 / sr));
                let depth = c(0.004) * ctrl;
                let mut y = c(0.0);
                for q in 0..3 {
                    let off = c(q as f32 / 3.0);
                    let m = um + depth * (vsin_fase(self.a[VLFO] + off, r) + c(0.25) * vsin_fase(self.a[VLFO + 1] + off, r));
                    for (j, &(z, lv)) in feet.iter().enumerate() {
                        if lv == 0.0 {
                            continue;
                        }
                        let k = VPH + q * 2 + j;
                        let d = (dt * c(z) * m).min(c(0.45));
                        let ph = self.a[k];
                        let w = if sub == 4 && j == 1 { vpulso(ph, d, c(0.25), true) } else { vserra(ph, d, true) };
                        y = y + w * c(lv);
                        self.a[k] = passo(ph, d).0;
                    }
                }
                let a = c(1.0 - (-TAU * BBD_HZ / sr).exp());
                self.a[BBD] = self.a[BBD] + a * (y - self.a[BBD]);
                self.a[BBD + 1] = self.a[BBD + 1] + a * (self.a[BBD] - self.a[BBD + 1]);
                self.a[BBD + 1] * c(0.3)
            }
            Engine::Formant => {
                if self.mudou(f, ctrl) {
                    let pos = ctrl1 * c(4.0);
                    let i = pos.trunc().min(c(3.0));
                    let fr = pos - i;
                    let shift = c(crate::fastmath::exp2(-0.35 + 0.8 * (table % 8) as f32 / 7.0));
                    let mut ia = [0f32; LMAX];
                    i.store(&mut ia);
                    for k in 0..3 {
                        let mut v = [[0f32; LMAX]; 4];
                        for j in 0..V::N {
                            let (a, d) = (crate::vocoder::VOWELS[ia[j] as usize][k], crate::vocoder::VOWELS[ia[j] as usize + 1][k]);
                            (v[0][j], v[1][j], v[2][j], v[3][j]) = (a.0, d.0, a.1, d.1);
                        }
                        let [a0, b0, a1, b1] = [V::load(&v[0]), V::load(&v[1]), V::load(&v[2]), V::load(&v[3])];
                        let fc = (a0 + (b0 - a0) * fr) * shift;
                        let bw = (a1 + (b1 - a1) * fr) * shift * c(1.3);
                        let [g, q] = vbp_coefs(fc, bw, sr);
                        self.nc[k] = [g, q, c(crate::vocoder::FORMANT_GAIN[k])];
                    }
                }
                let ph = self.a[PH];
                let x = match sub {
                    0 => vserra(ph, dt, false),
                    1 => vpulso(ph, dt, c(0.12), false) * c(0.8),
                    2 => vserra(ph, dt, false) * c(0.7) + vsorteio::<V>(&mut self.rng, vivas) * c(0.5),
                    3 => vsorteio::<V>(&mut self.rng, vivas) * c(1.2),
                    _ => {
                        let mut y = vserra(ph, dt, false) * c(0.6);
                        for q in 0..2 {
                            let d = dt * c(1.0 + [0.006, -0.0045][q]);
                            let p = self.a[VPH + q];
                            y = y + vserra(p, d, false) * c(0.5);
                            self.a[VPH + q] = vfract(p + d);
                        }
                        y
                    }
                };
                self.a[PH] = vfract(ph + dt);
                let mut y = c(0.0);
                for k in 0..3 {
                    let [g, q, z] = self.nc[k];
                    y = y + vbp_run(&mut self.a[NS + 2 * k..NS + 2 * k + 2], g, q, x) * z;
                }
                y * c(1.6)
            }
            Engine::FilterBank => {
                if self.mudou(f, ctrl) {
                    const RAZAO: [[f32; 12]; 4] = [
                        [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0],
                        [1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 3.16, 3.50, 3.60, 4.06, 4.15, 4.60],
                        [1.0, 2.32, 4.25, 6.63, 9.38, 12.5, 2.01, 4.6, 7.0, 10.1, 13.4, 16.0],
                        [0.5, 1.0, 1.19, 1.56, 2.0, 2.51, 2.66, 3.01, 4.1, 5.4, 6.8, 8.2],
                    ];
                    let mut seed = 0x9E37_79B9u32 ^ (table as u32).wrapping_mul(2_654_435_761);
                    let q = c(20.0) + c(380.0) * ctrl1;
                    let tilt = c(0.35) + c(0.6) * ctrl1;
                    for k in 0..12 {
                        let z = if sub < 4 {
                            RAZAO[sub as usize][k]
                        } else {
                            seed ^= seed << 13;
                            seed ^= seed >> 17;
                            seed ^= seed << 5;
                            1.0 + 11.0 * (seed as f32 / u32::MAX as f32)
                        };
                        let fk = f * c(z);
                        // no Windows o `powi` com expoente variável vira `pow` da biblioteca C, e o último
                        // bit não é o das multiplicações: chama a mesma função, sem deixar o compilador
                        // desenrolar (black_box)
                        let e = std::hint::black_box(k as i32);
                        let pot = mapa(tilt, |t| t.powi(e));
                        let g = entre((c(20_000.0) - fk) * c(1.0 / 4_000.0), 0.0, 1.0) * pot * fk.lt(c(sr * 0.45)).and(um);
                        let [gg, kk] = vbp_coefs(fk.min(c(sr * 0.45)), fk / q, sr);
                        self.nc[k] = [gg, kk, g];
                    }
                }
                let ph = self.a[PH];
                let x = vserra(ph, dt, false) * c(0.5) + vsorteio::<V>(&mut self.rng, vivas) * c(0.35);
                self.a[PH] = vfract(ph + dt);
                let mut y = c(0.0);
                for k in 0..12 {
                    let [g, q, z] = self.nc[k];
                    let m = c(0.0).lt(z);
                    let bits = m.bits();
                    if bits == 0 {
                        continue;
                    }
                    let o = NS + 2 * k;
                    let antes = [self.a[o], self.a[o + 1]];
                    y = y + m.and(vbp_run(&mut self.a[o..o + 2], g, q, x) * z);
                    if bits != cheia::<V>() {
                        self.a[o] = m.sel(self.a[o], antes[0]);
                        self.a[o + 1] = m.sel(self.a[o + 1], antes[1]);
                    }
                }
                y * c(1.1)
            }
            Engine::Coupled => {
                const RATIOS: [[f32; 3]; 8] = [
                    [1.0, 1.0, 1.0],
                    [1.0, 2.0, 3.0],
                    [1.0, 1.5, 2.0],
                    [1.0, 0.5, 1.5],
                    [1.0, 1.007, 0.993],
                    [1.0, 3.0, 5.0],
                    [1.0, 1.414, 2.236],
                    [1.0, 2.01, 0.499],
                ];
                let q = RATIOS[table % 8];
                let amt = ctrl1 * c(0.19);
                let mut out = [c(0.0); 3];
                for k in 0..3 {
                    let m = if k == 0 { self.a[VPH + 5] } else { out[k - 1] };
                    let p = vvolta(self.a[OP_PH + k] + amt * m);
                    out[k] = match sub {
                        0 => vsin_voltas(p),
                        1 => um - c(4.0) * vabs(p - c(0.5)),
                        2 => vsin_voltas(p) + c(0.3) * vsin_voltas(c(2.0) * p),
                        3 => vtanh(vsin_voltas(p) * c(2.5)),
                        _ => vsin_voltas(p + c(0.25) * vsin_voltas(p)),
                    };
                    anda!(OP_PH + k, (dt * c(q[k])).min(c(0.45)));
                }
                self.a[VPH + 5] = out[2];
                vtanh((out[0] + c(0.6) * out[1] + c(0.4) * out[2]) * c(0.55))
            }
            Engine::Noise => {
                let w: V = vsorteio(&mut self.rng, vivas);
                match sub {
                    0 => w * (c(0.6) + c(0.4) * ctrl1),
                    1 => {
                        self.a[NS] = c(0.99765) * self.a[NS] + w * c(0.099_046);
                        self.a[NS + 1] = c(0.963) * self.a[NS + 1] + w * c(0.296_516_4);
                        self.a[NS + 2] = c(0.57) * self.a[NS + 2] + w * c(1.052_691_3);
                        (self.a[NS] + self.a[NS + 1] + self.a[NS + 2] + w * c(0.1848)) * c(0.25)
                    }
                    2 => {
                        self.a[NS] = entre(self.a[NS] * c(0.997) + w * c(0.06), -1.0, 1.0);
                        self.a[NS] * c(2.5)
                    }
                    3 => {
                        let y = w - self.a[NS];
                        self.a[NS] = w;
                        y * c(0.5)
                    }
                    _ => {
                        if self.mudou(f, ctrl) {
                            let q = c(4.0) + c(150.0) * ctrl1;
                            let [g, k] = vbp_coefs(f, f / q, sr);
                            self.nc[0] = [g, k, um];
                        }
                        let [g, k, _] = self.nc[0];
                        vbp_run(&mut self.a[NS..NS + 2], g, k, w) * (c(1.5) + c(3.0) * ctrl1)
                    }
                }
            }
            _ => c(0.0),
        }
    }

    /// A nota ou o OSC CTRL mudaram desde os últimos coeficientes?
    #[inline(always)]
    fn mudou(&mut self, f: V, ctrl: V) -> bool {
        if let Some((a, b)) = self.nk {
            if a.lt(f).or(f.lt(a)).or(b.lt(ctrl)).or(ctrl.lt(b)).bits() == 0 {
                return false;
            }
        }
        self.nk = Some((f, ctrl));
        true
    }

    #[inline(always)]
    fn la(&mut self, b: &Fixo, vivas: u32, f: V, dt: V, ctrl: V) -> V {
        let c = V::s;
        let (sr, sub, r) = (b.sr, b.sub, b.rapido);
        let um = c(1.0);
        let t = self.a[T];
        let lvl = c(0.3) + c(1.2) * ctrl;
        let ph = self.a[PH];
        let body = match sub {
            1 => vpulso(ph, dt, c(0.3), false) * c(0.7),
            4 => vsin_fase(ph, r) * c(0.8) + vserra(ph, dt, false) * c(0.15),
            _ => vserra(ph, dt, false) * c(0.7),
        };
        self.a[PH] = passo(ph, dt).0;
        const QUEDA: [f32; 5] = [0.12, 0.04, 0.03, 0.3, 1.2];
        let e = vexp((c(0.0) - t) / c(QUEDA[(sub as usize).min(4)]), r);
        let soa = e.ge(c(1e-4));
        let bits = soa.bits() & vivas;
        let atk = if bits == 0 {
            c(0.0)
        } else if sub == 0 {
            let g = c(PI) * (f * c(2.5)).min(c(sr * 0.4)) / c(sr);
            let g = if r { g.tan_filter() } else { mapa(g, f32::tan) };
            let x: V = vsorteio(&mut self.rng, bits);
            let (s0, s1) = (self.a[VBP], self.a[VBP + 1]);
            let a1 = um / (um + g * (g + c(0.5)));
            let v3 = x - s1;
            let v1 = a1 * s0 + g * a1 * v3;
            let v2 = s1 + g * v1;
            self.a[VBP] = soa.sel(c(2.0) * v1 - s0, s0);
            self.a[VBP + 1] = soa.sel(c(2.0) * v2 - s1, s1);
            soa.and(v1 * e * c(1.5))
        } else {
            const R: [[f32; 6]; 4] = [
                [3.1, 5.7, 8.9, 1.0, 2.0, 12.3],
                [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
                [1.0, 2.76, 5.4, 8.93, 13.34, 3.9],
                [1.0, 2.0, 3.01, 4.17, 5.43, 6.8],
            ];
            let i = (sub as usize - 1).min(3);
            let mut y = c(0.0);
            for k in 0..6 {
                let fr = f * c(R[i][k]);
                let p = self.a[VPH + k];
                y = y + fr.lt(c(sr * 0.45)).and(vsin_fase(p, r) / c(1.0 + k as f32 * 0.7));
                self.a[VPH + k] = soa.sel(vfract(p + (fr / c(sr)).min(c(0.45))), p);
            }
            let cl = soa.and(t.lt(c(0.004)));
            let cb = cl.bits() & vivas;
            let click = if cb != 0 { cl.and(vsorteio::<V>(&mut self.rng, cb) * (um - t / c(0.004)) * c(0.5)) } else { c(0.0) };
            soa.and((y * c(0.6) + click) * e)
        };
        let fade = if sub == 4 { um } else { (t / c(0.06)).min(um) * c(0.7) + c(0.3) };
        body * fade + atk * lvl
    }
}

/// RESSÍNTESE de uma voz com os parciais juntos, 4 ou 8 por vez. A soma dos parciais segue a ordem
/// de sempre; com `rapido`, é feita por pistas (arredonda diferente).
#[inline(always)]
pub fn ressintese<V: Vf>(ex: &mut ExtVoice, b: &Fixo, f: f32, ctrl: f32) -> f32 {
    ex.t += 1.0 / b.sr;
    let n = ex.resynth_prepara(b.sub, b.table, f, ctrl, b.sr);
    let mut y = 0.0f32;
    let mut soma = V::s(0.0);
    for k in (0..n).step_by(V::N) {
        let (mut re, mut im, mut am, mut inc) = ([0f32; LMAX], [0f32; LMAX], [0f32; LMAX], [0f32; LMAX]);
        let (mut co, mut se) = ([0f32; LMAX], [0f32; LMAX]);
        re[..V::N].copy_from_slice(&ex.re[k..k + V::N]);
        im[..V::N].copy_from_slice(&ex.im[k..k + V::N]);
        am[..V::N].copy_from_slice(&ex.rs_amp[k..k + V::N]);
        inc[..V::N].copy_from_slice(&ex.rs_inc[k..k + V::N]);
        for (j, r) in ex.rs_rot[k..k + V::N].iter().enumerate() {
            (co[j], se[j]) = (r[0], r[1]);
        }
        let [a, d, c, s] = [V::load(&re), V::load(&im), V::load(&co), V::load(&se)];
        let (nr, ni) = (a * c - d * s, a * s + d * c);
        let na = V::load(&am) + V::load(&inc);
        nr.store(&mut re);
        ni.store(&mut im);
        na.store(&mut am);
        ex.re[k..k + V::N].copy_from_slice(&re[..V::N]);
        ex.im[k..k + V::N].copy_from_slice(&im[..V::N]);
        ex.rs_amp[k..k + V::N].copy_from_slice(&am[..V::N]);
        let p = ni * na;
        if b.rapido {
            soma = soma + p;
        } else {
            let mut x = [0f32; LMAX];
            p.store(&mut x);
            for z in &x[..V::N] {
                y += z;
            }
        }
    }
    if b.rapido {
        let mut x = [0f32; LMAX];
        soma.store(&mut x);
        y = x[..V::N].iter().sum();
    }
    y * 0.7
}
