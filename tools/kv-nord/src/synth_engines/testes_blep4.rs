use super::*;

/// O polyBLEP de 4 pontos é contínuo nas emendas (x = -2, -1, 0, 1, 2) e vale ±1 na borda.
#[test]
fn blep4_e_continuo() {
    let dt = 0.01;
    for &t in &[0.0f32, 1.0 * dt, 2.0 * dt, 1.0 - dt, 1.0 - 2.0 * dt] {
        let (a, b) = (blep4(t - 1e-6, dt), blep4(t + 1e-6, dt));
        let (a, b) = if t == 0.0 { (blep4(1.0 - 1e-6, dt), b) } else { (a, b) };
        if t == 0.0 {
            assert!((a - 1.0).abs() < 1e-3 && (b + 1.0).abs() < 1e-3, "borda: {a} {b}");
        } else {
            assert!((a - b).abs() < 1e-3, "emenda em {t}: {a} {b}");
        }
    }
}

/// A FLAUTA toca a nota (antes, sem o REALISMO, oscilava perto de 24 kHz), fraca ou forte, e o METAL afina até o Dó 7.
#[test]
fn flauta_e_metal_tocam_afinados() {
    const SR: f32 = 48_000.0;
    for (sub, k, vel) in [2u8, 3].into_iter().flat_map(|s| [60, 67, 72, 79, 84, 91].into_iter().flat_map(move |k| [0.25f32, 0.8].map(|v| (s, k, v)))) {
        let f = 440.0 * 2f32.powf((k as f32 - 69.0) / 12.0);
        let mut v = ExtVoice::default();
        v.start(Engine::Physical, sub, f, vel, SR, 77);
        v.set_held(true);
        let x: Vec<f32> = (0..60_000).map(|_| v.tick(Engine::Physical, sub, 0, f, 0.4, 1.0, SR)).skip(24_000).collect();
        let mag = |h: f32| {
            let (mut a, mut b) = (0f64, 0f64);
            for (i, y) in x.iter().enumerate() {
                let p = std::f64::consts::TAU * h as f64 * i as f64 / SR as f64;
                let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / x.len() as f64).cos();
                a += *y as f64 * w * p.sin();
                b += *y as f64 * w * p.cos();
            }
            (a * a + b * b).sqrt()
        };
        let melhor = (-60..=60).map(|c| c as f32 * 5.0).max_by(|a, b| mag(f * 2f32.powf(a / 1200.0)).total_cmp(&mag(f * 2f32.powf(b / 1200.0)))).unwrap();
        assert!(x.iter().map(|y| y * y).sum::<f32>() / x.len() as f32 > 0.01, "onda {sub}, nota {k}, força {vel}: quase muda");
        assert!(melhor.abs() <= 15.0, "onda {sub}, nota {k}, força {vel}: {melhor} cents");
    }
}
