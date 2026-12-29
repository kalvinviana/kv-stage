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

/// FORMANTES -> BANCO DE FILTROS na mesma nota: o banco tem de fazer as contas dele, e não usar os
/// filtros que o FORMANTES deixou guardados.
#[test]
fn filter_bank_after_formant_uses_its_own_filters() {
    let mut novo = ExtVoice::default();
    novo.start(Engine::FilterBank, 0, 200.0, 0.8, SR, 1);
    novo.tick(Engine::FilterBank, 0, 0, 200.0, 0.5, 1.0, SR);
    let mut v = ExtVoice::default();
    v.start(Engine::Formant, 0, 200.0, 0.8, SR, 1);
    v.tick(Engine::Formant, 0, 0, 200.0, 0.5, 1.0, SR);
    v.tick(Engine::FilterBank, 0, 0, 200.0, 0.5, 1.0, SR);
    assert_eq!(v.nc, novo.nc);
}

#[test]
fn resynthesis_follows_the_measured_partials() {
    use crate::ressintese::Zone;
    let f = 261.63;
    for sub in [0u8, 1] {
        let mut v = ExtVoice::default();
        v.start(Engine::Resynth, sub, f, 0.8, SR, 1);
        let x: Vec<f32> = (0..(SR as usize)).map(|_| v.tick(Engine::Resynth, sub, 0, f, 0.0, 1.0, SR)).collect();
        let z = Zone::nearest(0, f);
        // janela de 100 ms em torno de 0,5 s: cada parcial forte no nível medido (±2 dB)
        let seg = &x[(0.45 * SR) as usize..(0.55 * SR) as usize];
        let n = if sub == 1 { 16 } else { 32 };
        for k in 0..6 {
            let alvo = z.db_at(0.5, k);
            if alvo < -40.0 {
                continue;
            }
            let medido = 20.0 * (2.0 * mag(seg, f * z.ratio(k)) / 0.7).log10();
            assert!((medido - alvo).abs() < 2.0, "forma {sub} parcial {}: {medido:.1} dB, gravação {alvo:.1} dB", k + 1);
        }
        // AO VIVO: parcial 20 não toca; ESTÚDIO toca se a gravação tiver
        let p20 = mag(seg, f * z.ratio(19));
        if n == 16 {
            assert!(p20 < 1e-4, "{p20}");
        }
        assert!(x.iter().all(|y| y.is_finite() && y.abs() < 2.0));
    }
    // CONGELADO: o nível fica parado
    let mut v = ExtVoice::default();
    v.start(Engine::Resynth, 4, f, 0.8, SR, 1);
    let x: Vec<f32> = (0..(2 * SR as usize)).map(|_| v.tick(Engine::Resynth, 4, 0, f, 0.3, 1.0, SR)).collect();
    let a = mag(&x[(0.5 * SR) as usize..(0.6 * SR) as usize], f);
    let b = mag(&x[(1.8 * SR) as usize..(1.9 * SR) as usize], f);
    assert!((a / b - 1.0).abs() < 0.02, "{a} {b}");
}

#[test]
fn every_engine_plays_in_tune_and_finite() {
    let engines = [
        Engine::Wavetable, Engine::Fm, Engine::PhaseDist, Engine::Additive, Engine::Granular, Engine::Physical, Engine::Fm4, Engine::RingAm, Engine::Dco,
        Engine::Ppg, Engine::Vector, Engine::La, Engine::Ipd, Engine::Ensemble, Engine::Formant, Engine::FilterBank, Engine::Coupled, Engine::Noise,
        Engine::Resynth, Engine::VcoSub, Engine::Vpm,
    ];
    for e in engines {
        for sub in 0..5u8 {
            let mut v = ExtVoice::default();
            let f = 220.0;
            v.start(e, sub, f, 0.9, SR, 77);
            let x: Vec<f32> = (0..24_000).map(|_| v.tick(e, sub, (sub as usize) * 9, f, 0.5, 0.7, SR)).collect();
            assert!(x.iter().all(|s| s.is_finite()), "{e:?} {sub}");
            let pk = x.iter().fold(0f32, |a, s| a.max(s.abs()));
            assert!(pk > 0.01 && pk < 4.0, "{e:?} {sub}: {pk}");
            // afinação: os que têm altura definida (sino/metal podem ter parciais fora)
            // (formante com sussurro, banco de metal/vidro/sino/aleatório e o ruído não têm altura)
            let sem_altura = (e == Engine::Formant && sub == 3) || (e == Engine::FilterBank && sub >= 1) || (e == Engine::Noise && sub < 4);
            if !(e == Engine::Additive && sub == 3) && e != Engine::Granular && e != Engine::RingAm && !(e == Engine::Fm4 && sub >= 2) && !sem_altura {
                let seg = &x[4800..];
                let at = mag(seg, f) + mag(seg, 2.0 * f);
                let off = mag(seg, f * 2f32.powf(0.5 / 12.0)) + mag(seg, 2.0 * f * 2f32.powf(0.5 / 12.0));
                assert!(at > off * 3.0, "{e:?} {sub}: {at} {off}");
            }
        }
    }
}

#[test]
fn wavetable_has_no_aliasing_up_high() {
    let mut v = ExtVoice::default();
    let f = 3000.0;
    v.start(Engine::Wavetable, 0, f, 1.0, SR, 3);
    let x: Vec<f32> = (0..24_000).map(|_| v.tick(Engine::Wavetable, 0, 0, f, 0.0, 1.0, SR)).collect();
    let alias = mag(&x, 48_000.0 - 3.0 * 3000.0 - 3000.0 * 4.0 + 700.0) + mag(&x, 5100.0);
    assert!(alias < mag(&x, f) * 0.02, "{alias}");
}
