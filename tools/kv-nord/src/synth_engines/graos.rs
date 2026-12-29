//! As fontes do GRANULAR.

use super::*;

// ---------------------------------------------------------------- fontes do granular

pub(super) struct GrainSources {
    /// fontes internas a 48 kHz, nota base C4
    pub(super) src: Vec<Vec<f32>>,
}

pub(super) const GRAIN_BASE: f32 = 261.63;
pub(super) const GRAIN_SR: f32 = 48_000.0;
impl GrainSources {
    #[inline]
    pub(super) fn try_get() -> Option<&'static GrainSources> {
        if REALTIME.load(std::sync::atomic::Ordering::Relaxed) {
            GRAINS.get()
        } else {
            Some(Self::get())
        }
    }

    pub(super) fn get() -> &'static GrainSources {
        GRAINS.get_or_init(|| {
            let n = (GRAIN_SR * 2.0) as usize;
            let mut rng = 0x1357_9BDFu32;
            let mut rnd = move || {
                rng ^= rng << 13;
                rng ^= rng >> 17;
                rng ^= rng << 5;
                (rng as f32 / u32::MAX as f32) * 2.0 - 1.0
            };
            let mut src = Vec::new();
            // 0 vozes: pulsos glotais por formantes que mudam devagar
            let mut v = vec![0f32; n];
            let (mut s1, mut s2, mut s3, mut s4) = (0f32, 0f32, 0f32, 0f32);
            for (i, x) in v.iter_mut().enumerate() {
                let t = i as f32 / GRAIN_SR;
                let p = (GRAIN_BASE * t).fract();
                let g = if p < 0.4 { (PI * p / 0.4).sin().powi(2) } else { 0.0 };
                let f1 = 500.0 + 250.0 * (TAU * 0.3 * t).sin();
                let f2 = 1400.0 + 500.0 * (TAU * 0.21 * t).cos();
                let (k1, k2) = ((PI * f1 / GRAIN_SR).tan(), (PI * f2 / GRAIN_SR).tan());
                // dois passa-banda em paralelo
                let bp = |x: f32, k: f32, a: &mut f32, b: &mut f32| {
                    let q = 0.12;
                    let a1 = 1.0 / (1.0 + k * (k + q));
                    let v3 = x - *b;
                    let v1 = a1 * *a + k * a1 * v3;
                    let v2 = *b + k * v1;
                    *a = 2.0 * v1 - *a;
                    *b = 2.0 * v2 - *b;
                    v1
                };
                *x = bp(g + 0.02 * rnd(), k1, &mut s1, &mut s2) + 0.6 * bp(g, k2, &mut s3, &mut s4);
            }
            src.push(v);
            // 1 vidro: parciais de sino
            let mut v = vec![0f32; n];
            for (i, x) in v.iter_mut().enumerate() {
                let t = i as f32 / GRAIN_SR;
                for (k, r) in [1.0f32, 2.76, 5.40, 8.93, 13.34].iter().enumerate() {
                    *x += (TAU * GRAIN_BASE * r * t).sin() / (1.0 + k as f32) * (0.6 + 0.4 * (TAU * 0.5 * t * (k + 1) as f32).sin());
                }
            }
            src.push(v);
            // 2 cordas: serras desafinadas
            let mut v = vec![0f32; n];
            for (i, x) in v.iter_mut().enumerate() {
                let t = i as f32 / GRAIN_SR;
                for d in [-0.006f32, 0.0, 0.005, 0.011] {
                    *x += 2.0 * (GRAIN_BASE * (1.0 + d) * t).fract() - 1.0;
                }
                *x *= 0.25;
            }
            src.push(v);
            // 3 ar: ruído soprado com ressonância no tom
            let mut v = vec![0f32; n];
            let (mut a, mut b) = (0f32, 0f32);
            let k = (PI * GRAIN_BASE / GRAIN_SR).tan();
            for x in v.iter_mut() {
                let q = 0.02;
                let a1 = 1.0 / (1.0 + k * (k + q));
                let v3 = rnd() - b;
                let v1 = a1 * a + k * a1 * v3;
                let v2 = b + k * v1;
                a = 2.0 * v1 - a;
                b = 2.0 * v2 - b;
                *x = v1 * 0.2;
            }
            src.push(v);
            // 4 arquivo do usuário (se existir)
            let user = if crate::paths::root().is_some() { crate::paths::kvnord().join("granular.wav") } else { std::env::temp_dir().join("kv-granular.wav") };
            let w = crate::wav::read(&user).ok().and_then(|w| {
                let mono: Vec<f32> = (0..w.frames()).map(|i| w.channels.iter().map(|c| c[i]).sum::<f32>() / w.channels.len() as f32).collect();
                let r = crate::wav::resample(&mono, w.sample_rate, GRAIN_SR as u32);
                (r.len() > 4800).then_some(r)
            });
            src.push(w.unwrap_or_else(|| src[0].clone()));
            for s in src.iter_mut() {
                let pk = s.iter().fold(0f32, |a, v| a.max(v.abs())).max(1e-6);
                for v in s.iter_mut() {
                    *v /= pk;
                }
            }
            GrainSources { src }
        })
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Grain {
    pub(super) on: bool,
    pub(super) pos: f32,
    pub(super) inc: f32,
    pub(super) age: f32,
    pub(super) len: f32,
    pub(super) pan: f32,
}
