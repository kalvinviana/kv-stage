//! Os efeitos do KV com SIMD (ver `synth_simd.rs`).
//!
//! Um efeito não tem 12 vozes iguais para juntar: é um som estéreo só. O que dá para calcular ao
//! mesmo tempo é pouco: os dois canais (filtros do AMP, PHASER, VIBE, WAH), as 8 subamostras da
//! válvula do AMP (4x, dois canais), as 6 leituras do ENSEMBLE e as 8 linhas do REVERB. Os outros
//! efeitos (tremolo, pan, chorus, flanger, delay, compressor...) ficam como são: cada amostra
//! depende da anterior e quase não há conta repetida.
//!
//! Cada efeito passa pelo bloco inteiro antes do seguinte (o som é o mesmo). Tudo igual bit a bit;
//! com `simd_rapido`, tangente e potência do WAH, PHASER e VIBE saem de polinômios.
use super::*;
use crate::simd::*;

/// Dois `Biquad` (um por canal, mesmos coeficientes) nas pistas.
#[inline(always)]
fn pega2(l: &Biquad, r: &Biquad) -> Bi2 {
    Bi2::novo([l.b0, l.b1, l.b2], [l.a1, l.a2], [[l.z1, l.z2], [r.z1, r.z2]])
}
#[inline(always)]
fn poe2(e: &Bi2, l: &mut Biquad, r: &mut Biquad) {
    let z = e.estado();
    [l.z1, l.z2] = z[0];
    [r.z1, r.z2] = z[1];
}

/// `Svf::run` dos dois canais com o mesmo corte.
#[inline(always)]
fn svf2(s: &mut [F4; 2], x: F4, f: f32, q: f32, sr: f32, rapido: bool) -> (F4, F4, F4) {
    let u = PI * f.clamp(10.0, sr * 0.45) / sr;
    let g = if rapido { crate::fastmath::tan_filter(u) } else { u.tan() };
    let k = 1.0 / q;
    let a1 = 1.0 / (1.0 + g * (g + k));
    let a2 = g * a1;
    vsvf3(s, x, &[k, a1, a2, g * a2].map(F4::s))
}

/// `Delay::read` de `V::N` atrasos.
#[inline(always)]
fn vread<V: Vf>(b: &[&Delay; LMAX], d: V) -> V {
    let c = V::s;
    let n = b[0].n;
    let d = entre(d, 1.0, (n - 3) as f32);
    // cada atraso tem o seu ponto de escrita: o SPIN só escreve no da esquerda, e o ENSEMBLE que vem
    // depois dele encontra os dois em lugares diferentes
    let w: [f32; LMAX] = std::array::from_fn(|j| b[j].w as f32 - 1.0);
    let pos = V::load(&w) - d + c(n as f32);
    let i = pos.trunc();
    let t = pos - i;
    let mut ia = [0f32; LMAX];
    i.store(&mut ia);
    let mut y = [[0f32; LMAX]; 4];
    for j in 0..V::N {
        let mut q = ia[j] as usize - 1;
        if q >= n {
            q -= n;
        }
        for (k, v) in b[j].buf[q..q + 4].iter().enumerate() {
            y[k][j] = *v;
        }
    }
    vcubica(&y, t)
}

#[inline(always)]
fn vcubica<V: Vf>(y: &[[f32; LMAX]; 4], t: V) -> V {
    let c = V::s;
    let [y0, y1, y2, y3] = [V::load(&y[0]), V::load(&y[1]), V::load(&y[2]), V::load(&y[3])];
    let c1 = c(0.5) * (y2 - y0);
    let c2 = y0 - c(2.5) * y1 + c(2.0) * y2 - c(0.5) * y3;
    let c3 = c(0.5) * (y3 - y0) + c(1.5) * (y1 - y2);
    ((c3 * t + c2) * t + c1) * t + y1
}

/// tan(x) dos coeficientes de passa-tudo
#[inline(always)]
fn vap_coef<V: Vf>(f: V, sr: f32, rapido: bool) -> V {
    let u = V::s(PI) * entre(f, 5.0, sr * 0.45) / V::s(sr);
    let t = if rapido { u.tan_filter() } else { mapa(u, f32::tan) };
    (t - V::s(1.0)) / (t + V::s(1.0))
}

impl KvFx {
    pub(super) fn bloco_simd(&mut self, l: &mut [f32], r: &mut [f32], bpm: f32) {
        if self.simd >= 8 && std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: o processador tem AVX2 (conferido na linha de cima)
            unsafe { self.bloco8(l, r, bpm) }
        } else {
            self.bloco::<F4>(l, r, bpm);
        }
    }

    #[target_feature(enable = "avx2")]
    unsafe fn bloco8(&mut self, l: &mut [f32], r: &mut [f32], bpm: f32) {
        self.bloco::<F8>(l, r, bpm);
    }

    #[inline(always)]
    fn bloco<V: Vf>(&mut self, l: &mut [f32], r: &mut [f32], bpm: f32) {
        let sr = self.sr;
        macro_rules! cada {
            ($x:ident => $y:expr) => {
                for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                    let $x = [*a, *b];
                    [*a, *b] = $y;
                }
            };
        }
        match self.mod1 {
            Mod1::Off => {}
            Mod1::Wah | Mod1::AutoWah => self.wah(l, r),
            t => cada!(x => self.e1.run(t, x, self.mod1_rate, self.mod1_amount, bpm, sr)),
        }
        match self.mod2 {
            Mod2::Off => {}
            Mod2::Phaser => self.phaser(l, r),
            Mod2::Vibe => self.vibe::<V>(l, r),
            Mod2::Ensemble => self.ensemble::<V>(l, r),
            t => cada!(x => self.e2.run(t, x, self.mod2_rate, self.mod2_amount, sr)),
        }
        if self.amp != Amp::Off {
            self.amp::<V>(l, r);
        }
        if self.comp_on {
            cada!(x => self.comp.run(x, self.comp_amount, self.comp_fast, sr));
        }
        if self.delay_on {
            cada!(x => self.echo.run(x, self.delay_ms, self.delay_fb, self.delay_mix, self.delay_pp, sr));
        }
        let target = if self.reverb != Reverb::Off { self.reverb_mix } else { 0.0 };
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            self.rev_smooth += (target - self.rev_smooth) * self.k_rev;
            if self.rev_smooth > 1e-4 || target > 0.0 {
                let y = [*a, *b];
                let m = self.rev_smooth;
                let wet = match (&mut self.ir, self.ir_wanted) {
                    (Some(k), w) if w > 0 && k.index == w => {
                        let v = k.run(0.5 * (y[0] + y[1]));
                        [self.ir_color[0].run(v[0]), self.ir_color[1].run(v[1])]
                    }
                    _ if self.plate.spring => self.plate.run(y),
                    _ => self.plate.run_v::<V>(y),
                };
                let dg = 1.0 - 0.35 * m;
                let wg = 1.4 * m;
                [*a, *b] = [y[0] * dg + wet[0] * wg, y[1] * dg + wet[1] * wg];
            }
        }
    }

    #[inline(always)]
    fn wah(&mut self, l: &mut [f32], r: &mut [f32]) {
        let (sr, amt, rap) = (self.sr, self.mod1_amount, self.simd_rapido);
        let e = &mut self.e1;
        let mut s = [F4::par([e.svf[0].ic1, e.svf[1].ic1]), F4::par([e.svf[0].ic2, e.svf[1].ic2])];
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let x = [*a, *b];
            let target = if self.mod1 == Mod1::Wah {
                amt
            } else {
                let lvl = x[0].abs().max(x[1].abs());
                let k = if lvl > e.env { e.k.env_up } else { e.k.env_down };
                e.env += (lvl - e.env) * k;
                (e.env * (2.0 + 30.0 * amt)).min(1.0)
            };
            e.pos += (target - e.pos) * e.k.wah_glide;
            let f = 380.0 * if rap { crate::fastmath::exp2(e.pos * (2300.0f32 / 380.0).log2()) } else { (2300.0f32 / 380.0).powf(e.pos) };
            let v = F4::par(x);
            let bp = svf2(&mut s, v, f, 5.0, sr, rap).1;
            [*a, *b] = (bp * F4::s(1.9) + v * F4::s(0.15)).lr();
        }
        let (p, q) = (s[0].lr(), s[1].lr());
        for c in 0..2 {
            (e.svf[c].ic1, e.svf[c].ic2) = (p[c], q[c]);
        }
    }

    #[inline(always)]
    fn passa_tudo(&self) -> [[F4; 2]; 4] {
        std::array::from_fn(|k| {
            let (a, b) = (&self.e2.ap[0][k], &self.e2.ap[1][k]);
            [F4::par([a.x1, b.x1]), F4::par([a.y1, b.y1])]
        })
    }
    #[inline(always)]
    fn guarda_passa_tudo(&mut self, s: &[[F4; 2]; 4]) {
        for (k, q) in s.iter().enumerate() {
            let (x, y) = (q[0].lr(), q[1].lr());
            for c in 0..2 {
                self.e2.ap[c][k] = Ap1 { x1: x[c], y1: y[c] };
            }
        }
    }

    #[inline(always)]
    fn phaser(&mut self, l: &mut [f32], r: &mut [f32]) {
        let (sr, rate, amt, rap) = (self.sr, self.mod2_rate, self.mod2_amount, self.simd_rapido);
        let c = F4::s;
        let mut s = self.passa_tudo();
        let mut fb = F4::par(self.e2.fb);
        let fbk = c(0.15 + 0.6 * amt);
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let p = self.e2.lfo.tick(rate, sr);
            let x = F4::par([*a, *b]);
            let m = c(0.5) + c(0.5) * vsin_voltas(F4::par([p, p + 0.25]));
            let f = if rap {
                c(180.0) * vexp2(m * c((2600.0f32 / 180.0).log2()))
            } else {
                F4::par(m.lr().map(|m| 180.0 * (2600.0f32 / 180.0).powf(m)))
            };
            let k = if rap { vap_coef(f, sr, true) } else { F4::par(f.lr().map(|f| ap_coef(f, sr))) };
            let mut y = x + fb * fbk;
            for q in s.iter_mut() {
                y = vap(q, y, k);
            }
            fb = limpa(y);
            [*a, *b] = ((x + y) * c(0.62)).lr();
        }
        self.e2.fb = fb.lr();
        self.guarda_passa_tudo(&s);
    }

    #[inline(always)]
    fn vibe<V: Vf>(&mut self, l: &mut [f32], r: &mut [f32]) {
        let (sr, rate, amt, rap) = (self.sr, self.mod2_rate, self.mod2_amount, self.simd_rapido);
        let c = F4::s;
        let mut s = self.passa_tudo();
        const RATIO: [f32; LMAX] = [1.0, 1.9, 3.3, 5.7, 1.0, 1.0, 1.0, 1.0];
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let p = self.e2.lfo.tick(rate, sr);
            let v = 0.5 + 0.5 * sin1(p);
            let (lamp, base) = if rap {
                let lamp = crate::fastmath::exp2(1.8 * crate::fastmath::log2(v.max(1e-12)));
                (lamp, 120.0 * crate::fastmath::exp2(lamp * 12f32.log2()))
            } else {
                let lamp = v.powf(1.8);
                (lamp, 120.0 * 12f32.powf(lamp))
            };
            // os quatro estágios de uma vez
            let k = vap_coef(F4::s(base) * F4::load(&RATIO), sr, rap);
            let x = F4::par([*a, *b]);
            let mut y = x;
            for (i, q) in s.iter_mut().enumerate() {
                y = vap(q, y, c(pista(&k, i)));
            }
            let throb = 1.0 - 0.12 * amt * lamp;
            [*a, *b] = ((x * c(1.0 - 0.5 * amt) + y * c(0.5 * amt + 0.25)) * c(throb)).lr();
        }
        self.guarda_passa_tudo(&s);
    }

    #[inline(always)]
    fn ensemble<V: Vf>(&mut self, l: &mut [f32], r: &mut [f32]) {
        let (sr, rate, amt) = (self.sr, self.mod2_rate, self.mod2_amount);
        let e = &mut self.e2;
        let ms = sr / 1000.0;
        let center = 9.0 * ms;
        let ds = (1.2 + 2.0 * amt) * ms;
        let df = 0.25 * ms;
        let mix = 0.35 + 0.4 * amt;
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let x = [*a, *b];
            let p1 = e.lfo.tick(rate.max(0.05) * 0.8, sr);
            let p2 = e.lfo2.tick(6.1, sr);
            e.d[0].push(x[0]);
            e.d[1].push(x[1]);
            // leituras: esquerda 0 a 2, direita 3 a 5
            let (mut f1, mut f2, mut y) = ([0f32; LMAX], [0f32; LMAX], [0f32; LMAX]);
            for k in 0..3 {
                let o = k as f32 / 3.0;
                (f1[k], f2[k]) = (p1 + o, p2 + o);
                (f1[k + 3], f2[k + 3]) = (p1 + o + 0.5, p2 + o + 0.5);
            }
            let bufs: [&Delay; LMAX] = std::array::from_fn(|k| &e.d[(k >= 3) as usize]);
            let mut j = 0;
            while j < 6 {
                let (mut u, mut w) = ([0f32; LMAX], [0f32; LMAX]);
                u[..V::N].copy_from_slice(&f1[j..j + V::N]);
                w[..V::N].copy_from_slice(&f2[j..j + V::N]);
                let d = V::s(center) + V::s(ds) * vsin_voltas(V::load(&u)) + V::s(df) * vsin_voltas(V::load(&w));
                let mut bs = bufs;
                for (k, q) in bs[..V::N].iter_mut().enumerate() {
                    *q = bufs[j + k];
                }
                let mut o = [0f32; LMAX];
                vread(&bs, d).store(&mut o);
                y[j..j + V::N].copy_from_slice(&o[..V::N]);
                j += V::N;
            }
            let (wl, wr) = (y[0] + y[1] + y[2], y[3] + y[4] + y[5]);
            *a = x[0] * (1.0 - mix * 0.6) + wl * mix * 0.45;
            *b = x[1] * (1.0 - mix * 0.6) + wr * mix * 0.45;
        }
    }

    /// AMP: a válvula nas 8 subamostras (4 x 2 canais) e os filtros nos dois canais.
    #[inline(always)]
    fn amp<V: Vf>(&mut self, l: &mut [f32], r: &mut [f32]) {
        let (sr, t, rap) = (self.sr, self.amp, self.simd_rapido);
        let m = &mut self.ampeq;
        let c = F4::s;
        let mut pre = pega2(&m.pre[0], &m.pre[1]);
        let mut cab: [Bi2; 3] = std::array::from_fn(|k| pega2(&m.cab[0][k], &m.cab[1][k]));
        let mut eq: [Bi2; 3] = std::array::from_fn(|k| pega2(&m.eq[0][k], &m.eq[1][k]));
        let mut s = [F4::par([m.filt[0].ic1, m.filt[1].ic1]), F4::par([m.filt[0].ic2, m.filt[1].ic2])];
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let x = F4::par([*a, *b]);
            let mut y = match t {
                Amp::LowPass => svf2(&mut s, x, m.filt_f, 0.9, sr, rap).0,
                Amp::HighPass => svf2(&mut s, x, m.filt_f, 0.9, sr, rap).2,
                Amp::Pedal => F4::par(m.pedal.run([*a, *b])),
                _ => {
                    let y = (pre.run(x) * c(m.gain)).lr();
                    let u = m.os.sobe(y);
                    let mut z = [0f32; LMAX];
                    for (k, p) in u.iter().enumerate() {
                        (z[2 * k], z[2 * k + 1]) = (p[0], p[1]);
                    }
                    let mut j = 0;
                    while j < 8 {
                        let mut w = [0f32; LMAX];
                        w[..V::N].copy_from_slice(&z[j..j + V::N]);
                        V::load(&w).tanh_offset(m.asym * 0.3, m.tb_asym).store(&mut w);
                        z[j..j + V::N].copy_from_slice(&w[..V::N]);
                        j += V::N;
                    }
                    let o = m.os.desce(std::array::from_fn(|k| [z[2 * k], z[2 * k + 1]]));
                    let mut y = F4::par(o) * c(m.comp) * c(1.0 + 0.25 * m.asym);
                    for f in cab.iter_mut() {
                        y = f.run(y);
                    }
                    y
                }
            };
            for f in eq.iter_mut() {
                y = f.run(y);
            }
            [*a, *b] = y.lr();
        }
        let [p0, p1] = &mut m.pre;
        poe2(&pre, p0, p1);
        for k in 0..3 {
            let [c0, c1] = &mut m.cab;
            poe2(&cab[k], &mut c0[k], &mut c1[k]);
            let [e0, e1] = &mut m.eq;
            poe2(&eq[k], &mut e0[k], &mut e1[k]);
        }
        let (p, q) = (s[0].lr(), s[1].lr());
        for c in 0..2 {
            (m.filt[c].ic1, m.filt[c].ic2) = (p[c], q[c]);
        }
    }
}

/// `Ap1::run` dos dois canais (`s` = [x1, y1])
#[inline(always)]
fn vap(s: &mut [F4; 2], x: F4, a: F4) -> F4 {
    let y = a * x + s[0] - a * s[1];
    *s = [x, limpa(y)];
    y
}

impl Plate {
    /// `run` (sem a mola) com as 8 linhas juntas.
    #[inline(always)]
    fn run_v<V: Vf>(&mut self, x: [f32; 2]) -> [f32; 2] {
        let mono = 0.5 * (x[0] + x[1]);
        self.pre.push(mono);
        let input = if self.predelay >= 1.0 { self.pre.read(self.predelay) } else { mono };
        self.er.push(input);
        let (mut el, mut er) = (0.0, 0.0);
        for (&(il, ir), &(_, gl, gr)) in self.er_idx.iter().zip(ER_TAPS.iter()) {
            el += self.er.tap(il) * gl;
            er += self.er.tap(ir) * gr;
        }
        let mut d = input;
        for (i, line) in self.diff.iter_mut().enumerate() {
            let z = line.tap(self.diff_len[i]);
            let v = d + 0.62 * z;
            line.push(v);
            d = z - 0.62 * v;
        }
        let ph = self.mod_lfo.tick(0.6, self.sr);
        // as 4 amostras vizinhas e a fração de cada linha
        let mut y = [[0f32; LMAX]; 4];
        let mut t = [0f32; LMAX];
        for i in 0..FDN_N {
            let li = &self.lines[i];
            let j = if i % 3 == 0 {
                let d = (self.len[i] + self.mod_depth * sin1(ph + i as f32 * 0.13)).clamp(1.0, (li.n - 3) as f32);
                let pos = li.w as f32 - 1.0 - d + li.n as f32;
                let k = pos as i32 as usize;
                t[i] = pos - k as f32;
                k - 1
            } else {
                t[i] = self.len_fixed[i].1;
                li.w + self.len_fixed[i].0
            };
            let j = if j >= li.n { j - li.n } else { j };
            for (k, v) in li.buf[j..j + 4].iter().enumerate() {
                y[k][i] = *v;
            }
        }
        let mut o = [0f32; FDN_N];
        let mut j = 0;
        while j < FDN_N {
            let corta = |a: &[f32; LMAX]| {
                let mut b = [0f32; LMAX];
                b[..V::N].copy_from_slice(&a[j..j + V::N]);
                b
            };
            let v = vcubica(&[corta(&y[0]), corta(&y[1]), corta(&y[2]), corta(&y[3])], V::load(&corta(&t)));
            let mut e = [0f32; LMAX];
            for (k, z) in e[..V::N].iter_mut().enumerate() {
                *z = self.damp[j + k].y;
            }
            let w = limpa(v + (V::load(&e) - v) * V::s(self.damp_a));
            w.store(&mut e);
            for (k, z) in e[..V::N].iter().enumerate() {
                self.damp[j + k].y = *z;
            }
            let mut s = [0f32; LMAX];
            (w * V::load(&corta(&self.g))).store(&mut s);
            o[j..j + V::N].copy_from_slice(&s[..V::N]);
            j += V::N;
        }
        // Hadamard: somas e diferenças de metades
        let mut h = o;
        let mut step = 1;
        while step < FDN_N {
            let (mut a, mut b) = ([0f32; LMAX], [0f32; LMAX]);
            let mut q = 0;
            for i in (0..FDN_N).step_by(step * 2) {
                for j in i..i + step {
                    (a[q], b[q]) = (h[j], h[j + step]);
                    q += 1;
                }
            }
            let (x, z) = (F4::load(&a), F4::load(&b));
            (x + z).store(&mut a);
            (x - z).store(&mut b);
            q = 0;
            for i in (0..FDN_N).step_by(step * 2) {
                for j in i..i + step {
                    (h[j], h[j + step]) = (a[q], b[q]);
                    q += 1;
                }
            }
            step *= 2;
        }
        let norm = 1.0 / (FDN_N as f32).sqrt();
        for i in 0..FDN_N {
            let inj = if i % 2 == 0 { d } else { -d };
            self.lines[i].push(flush(h[i] * norm + inj * 0.5));
        }
        let ll = o[0] - o[2] + o[4] + o[6] * 0.7 - o[7] * 0.4;
        let lr = o[1] + o[3] - o[5] + o[7] * 0.7 + o[6] * 0.4;
        let mut wl = ll * 0.5 + el * self.er_level;
        let mut wr = lr * 0.5 + er * self.er_level;
        if self.out_lp_a > 0.0 {
            wl = self.out_lp[0].lp(wl, self.out_lp_a);
            wr = self.out_lp[1].lp(wr, self.out_lp_a);
        }
        [self.out_shelf[0].run(wl), self.out_shelf[1].run(wr)]
    }
}
