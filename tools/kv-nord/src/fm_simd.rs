//! FM-X (8 operadores) com 4 ou 8 vozes de uma vez. Ver `synth_simd.rs`.
//!
//! Todas as vozes usam o mesmo patch (mesmo algoritmo, formas e níveis), então os 8 operadores são
//! calculados na ordem de sempre, cada um em todas as vozes. Som igual bit a bit; com `rapido`, seno e
//! potência saem de polinômios.
use super::*;
use crate::simd::*;

const CHUNK: usize = 128;

/// O que vale para todas as vozes em uma amostra da taxa interna.
#[derive(Clone, Copy, Default)]
struct Quadro {
    pitch: f32,
    amp_steps: f32,
}

/// Envelopes de um operador (ou da altura): nível, alvo e passo do estágio de agora.
#[derive(Clone, Copy)]
struct EnvV<V: Vf> {
    level: V,
    alvo: V,
    passo: V,
    /// 1 nas pistas em que chegar ao alvo muda de estágio
    muda: V,
}

macro_rules! le_env {
    ($vz:expr, $ids:expr, $e:ident => $env:expr) => {{
        let (mut l, mut a, mut p, mut m) = ([0f32; LMAX], [0f32; LMAX], [0f32; LMAX], [0f32; LMAX]);
        for (j, &i) in $ids.iter().enumerate() {
            let $e = &$vz[i];
            let e = &$env;
            l[j] = e.level;
            a[j] = e.level;
            if e.stage < 4 {
                a[j] = e.targets[e.stage as usize];
                p[j] = e.speeds[e.stage as usize];
                m[j] = (e.stage != 2) as u8 as f32;
            }
        }
        EnvV::<V> { level: V::load(&l), alvo: V::load(&a), passo: V::load(&p), muda: V::load(&m) }
    }};
}

impl<V: Vf> EnvV<V> {
    /// `Env::tick`; devolve as pistas que terminaram o estágio.
    #[inline(always)]
    fn tick(&mut self, acelera: bool) -> u32 {
        let c = V::s;
        let sobe = self.level.lt(self.alvo);
        let sp = if acelera { sobe.and(self.level.lt(c(40.0))).sel(self.passo * c(4.0), self.passo) } else { self.passo };
        self.level = sobe.sel((self.level + sp).min(self.alvo), (self.level - sp).max(self.alvo));
        vabs(self.level - self.alvo).lt(c(1e-4)).and(c(0.5).lt(self.muda)).bits()
    }
}

/// `wave`
#[inline(always)]
fn vwave<V: Vf>(w: OpWave, ph: V, rapido: bool) -> V {
    let c = V::s;
    let ph = vvolta(ph);
    let s = vsin_fase(ph, rapido);
    match w {
        OpWave::Sine => s,
        OpWave::HalfSine => s.max(c(0.0)) * c(2.0) - c(0.64),
        OpWave::AbsSine => vabs(s) * c(2.0) - c(1.27),
        OpWave::QuarterSine => ph.lt(c(0.25)).or(ph.ge(c(0.5)).and(ph.lt(c(0.75)))).and(vabs(s)),
        OpWave::SquareSine => entre(s * c(3.0), -1.0, 1.0),
        OpWave::SineFifth => c(0.7) * s + c(0.3) * if rapido { vsin_voltas(ph * c(1.5)) } else { mapa(ph, |ph| (ph * TAU * 1.5).sin()) },
    }
}

/// `espectro::onda`, pista por pista (a mesma conta: igual bit a bit)
#[inline(always)]
fn vespectro<V: Vf>(tab: &[f32], e: &crate::espectro::Escolha, ph: V, inc: V) -> V {
    let (mut a, mut b) = ([0f32; LMAX], [0f32; LMAX]);
    ph.store(&mut a);
    inc.store(&mut b);
    for (x, n) in a[..V::N].iter_mut().zip(&b) {
        *x = crate::espectro::onda(tab, e, *x, *n);
    }
    V::load(&a)
}

impl KvFm {
    /// Bloco (mono) com as vozes em grupos de `largura` (4 ou 8).
    pub fn render_block_simd(&mut self, out: &mut [f32], largura: u8, rapido: bool) {
        for o in out.chunks_mut(CHUNK) {
            // uma voz só: o caminho de uma por vez é mais leve (o som é o mesmo)
            if self.voices.iter().filter(|v| v.active).count() == 1 || self.desliza_agora() {
                o.iter_mut().for_each(|x| *x = self.render_frame()[0]);
                continue;
            }
            self.pedaco(o, largura, rapido);
        }
    }

    fn pedaco(&mut self, out: &mut [f32], largura: u8, rapido: bool) {
        let os = self.os as usize;
        let n = out.len() * os;
        let p = self.patch;
        let pmd = (p.lfo_pmd as f32 / 99.0 + self.mod_wheel).min(1.0);
        let amd = p.lfo_amd as f32 / 99.0;
        let mut q = [Quadro::default(); 2 * CHUNK];
        for x in q[..n].iter_mut() {
            let lfo = self.lfo();
            x.pitch = lfo * pmd * LFO_PMS[p.lfo_pms as usize & 7];
            x.amp_steps = (lfo * 0.5 + 0.5) * amd * 60.0;
        }
        let mut soma = [0f32; 2 * CHUNK];
        let mut ids = [0usize; MAX_VOICES];
        let mut nv = 0;
        for (i, v) in self.voices.iter().enumerate() {
            if v.active {
                ids[nv] = i;
                nv += 1;
            }
        }
        if largura >= 8 && std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: o processador tem AVX2 (conferido na linha de cima)
            unsafe { self.rodar8(&ids[..nv], &q[..n], &mut soma, rapido) }
        } else {
            for g in ids[..nv].chunks(4) {
                self.grupo::<F4>(g, &q[..n], &mut soma, rapido);
            }
        }
        let car_gain = 0.14 / (self.algo.carriers.count_ones().max(1) as f32).sqrt();
        for (o, s) in out.iter_mut().zip(soma[..n].chunks(os)) {
            *o = if os == 2 {
                let x = [self.saida(s[0], car_gain), self.saida(s[1], car_gain)];
                self.down2.run(x)
            } else {
                self.saida(s[0], car_gain)
            };
        }
    }

    #[target_feature(enable = "avx2")]
    unsafe fn rodar8(&mut self, ids: &[usize], q: &[Quadro], soma: &mut [f32], rapido: bool) {
        for g in ids.chunks(8) {
            if g.len() > 4 {
                self.grupo::<F8>(g, q, soma, rapido);
            } else {
                self.grupo::<F4>(g, q, soma, rapido);
            }
        }
    }

    #[inline(always)]
    fn grupo<V: Vf>(&mut self, ids: &[usize], q: &[Quadro], soma: &mut [f32], rapido: bool) {
        let c = V::s;
        let p = self.patch;
        let algo = self.algo;
        let quiet_k = self.os as u32;
        let fb_amt = if p.feedback == 0 { 0.0 } else { PI * 2f32.powf(p.feedback as f32 - 7.0) };
        let (grain, bend, bright) = (self.grain, self.bend_semis, self.brightness);
        let (esp, esp_ops, tab) = (self.espectro, self.espectro_ops(), self.tab_esp);
        let vz = &mut self.voices;
        macro_rules! junta {
            ($v:ident => $x:expr) => {{
                let mut a = [0f32; LMAX];
                for (z, &i) in a.iter_mut().zip(ids) {
                    let $v = &vz[i];
                    *z = $x;
                }
                V::load(&a)
            }};
        }
        let z = c(0.0);
        let (mut phase, mut inc, mut base, mut vout) = ([z; NUM_OPS], [z; NUM_OPS], [z; NUM_OPS], [z; NUM_OPS]);
        let mut penv = le_env!(vz, ids, v => v.penv);
        let mut env = [penv; NUM_OPS];
        for k in 0..NUM_OPS {
            phase[k] = junta!(v => v.phase[k]);
            inc[k] = junta!(v => v.inc[k]);
            base[k] = junta!(v => v.base[k]);
            vout[k] = junta!(v => v.out[k]);
            env[k] = le_env!(vz, ids, v => v.env[k]);
        }
        let mut hist = [junta!(v => v.fb_hist[0]), junta!(v => v.fb_hist[1])];
        // 2^x só é refeito quando o nível do operador ou a altura mudam
        let (mut g_pitch, mut g_amp) = (Guarda::<V>::nova(), [Guarda::<V>::nova(); NUM_OPS]);
        let mut vivas = (1u32 << ids.len()) - 1;
        let mut presa = 0u32;
        for (j, &i) in ids.iter().enumerate() {
            presa |= (vz[i].gate as u32) << j;
        }
        for (x, total) in q.iter().zip(soma.iter_mut()) {
            // um envelope que chega ao alvo passa para o estágio seguinte
            macro_rules! estagio {
                ($e:expr, $v:ident => $env:expr, $ac:expr) => {{
                    let mut fim = $e.tick($ac) & vivas;
                    if fim != 0 {
                        let mut l = [0f32; LMAX];
                        $e.level.store(&mut l);
                        for (j, &i) in ids.iter().enumerate() {
                            let $v = &mut vz[i];
                            $env.level = l[j];
                        }
                        while fim != 0 {
                            let j = fim.trailing_zeros() as usize;
                            let $v = &mut vz[ids[j]];
                            $env.stage += 1;
                            fim &= fim - 1;
                        }
                        $e = le_env!(vz, ids, $v => $env);
                    }
                }};
            }
            estagio!(penv, v => v.penv, false);
            let pitch_mul = g_pitch.faz((penv.level + c(x.pitch) + c(bend)) / c(12.0), |x| vpow2(x, rapido));
            let mut out = [z; NUM_OPS];
            let mut voz = z;
            let mut env_max = z;
            for i in (0..NUM_OPS).rev() {
                let op = &p.ops[i];
                estagio!(env[i], v => v.env[i], true);
                let e = env[i].level;
                env_max = env_max.max(e);
                let is_car = algo.carriers >> i & 1 == 1;
                let mut steps = e + base[i] - c(127.0);
                if !is_car {
                    steps = steps + c(bright);
                }
                steps = steps - c(x.amp_steps * LFO_AMS[op.amp_mod_sens as usize & 3]);
                // `amp_of`
                let ph = phase[i];
                let incv = if op.fixed { inc[i] } else { inc[i] * pitch_mul };
                phase[i] = vfract(ph + incv);
                let mudo = c(-40.0).ge(steps);
                if (mudo.bits() & vivas) == vivas {
                    continue;
                }
                let amp = g_amp[i].faz((steps - c(127.0)) * c(0.75) / c(6.0206) + c(1.125), |x| vpow2(x, rapido)).sem(mudo);
                let toca = amp.ge(c(1e-5));
                if toca.bits() & vivas == 0 {
                    continue;
                }
                let mut m = z;
                let mask = algo.mods[i];
                if mask != 0 {
                    for j in 0..NUM_OPS {
                        if mask >> j & 1 == 1 {
                            m = m + if j > i { out[j] } else { vout[j] };
                        }
                    }
                }
                if i == algo.fb.1 as usize && fb_amt > 0.0 {
                    m = m + c(fb_amt) * (hist[0] + hist[1]) * c(0.5) / c(TAU);
                }
                let mut s = if esp_ops >> i & 1 == 1 { vespectro(tab, &esp, ph + m, incv) } else { vwave(op.wave, ph + m, rapido) };
                if grain > 0.0 {
                    let y = vround(s * c(8192.0)) / c(8192.0);
                    s = s + (y - s) * c(grain);
                }
                let o = toca.and(s * amp);
                out[i] = o;
                if i == algo.fb.0 as usize {
                    hist = [toca.sel(hist[1], hist[0]), toca.sel(o, hist[1])];
                }
                if is_car {
                    voz = voz + o;
                }
            }
            vout = out;
            let mut a = [0f32; LMAX];
            voz.store(&mut a);
            for (j, y) in a[..ids.len()].iter().enumerate() {
                if vivas >> j & 1 != 0 {
                    *total += y;
                }
            }
            // voz termina quando todos os envelopes estão no fim e em silêncio
            let quieta = env_max.lt(c(8.0)).bits() & !presa & vivas;
            for (j, &i) in ids.iter().enumerate() {
                if vivas >> j & 1 == 0 {
                    continue;
                }
                let v = &mut vz[i];
                if quieta >> j & 1 != 0 {
                    v.quiet += 1;
                    if v.quiet > 64 * quiet_k {
                        v.active = false;
                        vivas &= !(1 << j);
                    }
                } else {
                    v.quiet = 0;
                }
            }
            if vivas == 0 {
                break;
            }
        }
        for (j, &i) in ids.iter().enumerate() {
            let v = &mut vz[i];
            for k in 0..NUM_OPS {
                v.phase[k] = pista(&phase[k], j);
                v.out[k] = pista(&vout[k], j);
                v.env[k].level = pista(&env[k].level, j);
            }
            v.penv.level = pista(&penv.level, j);
            v.fb_hist = [pista(&hist[0], j), pista(&hist[1], j)];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simd_formas_espectrais_igual_bit_a_bit() {
        let ps = presets();
        for (k, esp) in [(1u8, 7u8, 0.0f32, 0u8), (2, 2, 0.0, 1), (3, 5, 0.0, 2), (4, 0, 0.0, 0), (5, 3, 0.37, 0), (6, 6, 0.9, 1)].iter().enumerate() {
            let p = &ps[k % ps.len()];
            for (os, grao) in [(0, 0.0), (1, 0.4)] {
                let a = som_esp(p, os, grao, 0, false, *esp);
                for simd in [4, 8] {
                    for rapido in [false, true] {
                        let b = som_esp(p, os, grao, simd, rapido, *esp);
                        if rapido {
                            // o rápido muda o seno e o 2^x (fora da forma): só confere que não quebrou
                            assert!(b.iter().all(|v| v.is_finite()));
                            continue;
                        }
                        let d = a.iter().zip(&b).position(|(x, y)| x.to_bits() != y.to_bits());
                        assert!(d.is_none(), "forma {esp:?} os {os} simd {simd}: amostra {d:?}");
                    }
                }
            }
        }
    }

    /// Toca o mesmo trecho com `simd` = 0 (quadro a quadro), 4 ou 8.
    fn som(p: &FmPatch, os: u8, grao: f32, simd: u8, rapido: bool) -> Vec<f32> {
        som_esp(p, os, grao, simd, rapido, (0, 0, 0.0, 0))
    }

    fn som_esp(p: &FmPatch, os: u8, grao: f32, simd: u8, rapido: bool, esp: (u8, u8, f32, u8)) -> Vec<f32> {
        let mut f = KvFm::new(48_000.0);
        f.set_oversample(os);
        f.set_espectro(esp.0, esp.1, esp.2, esp.3);
        f.set_patch(p.clone());
        f.grain = grao;
        f.update_algo();
        let mut s = Vec::new();
        for passo in 0..60 {
            match passo {
                0 => [40, 52, 59, 64, 71].iter().for_each(|&n| f.note_on(n, 100)),
                12 => [76, 83, 88, 95, 28].iter().for_each(|&n| f.note_on(n, 60)),
                20 => f.set_sustain(true),
                25 => [40, 52, 76].iter().for_each(|&n| f.note_off(n)),
                32 => f.note_on(52, 120),
                38 => f.set_sustain(false),
                45 => f.all_notes_off(),
                _ => {}
            }
            let n = [256, 1, 480, 37][passo % 4];
            let mut o = vec![0f32; n];
            if simd == 0 {
                o.iter_mut().for_each(|x| *x = f.render_frame()[0]);
            } else {
                f.render_block_simd(&mut o, simd, rapido);
            }
            s.extend(o);
        }
        s
    }

    #[test]
    fn simd_fmx_igual_bit_a_bit() {
        for (k, p) in presets().iter().enumerate() {
            for (os, grao) in [(0, 0.0), (0, 0.7), (1, 0.0), (2, 0.3)] {
                let a = som(p, os, grao, 0, false);
                for simd in [4, 8] {
                    let b = som(p, os, grao, simd, false);
                    let d = a.iter().zip(&b).position(|(x, y)| x.to_bits() != y.to_bits());
                    assert!(d.is_none(), "preset {k} {}, os {os}, grão {grao}, simd {simd}: amostra {d:?}", p.name());
                }
            }
        }
    }
}
