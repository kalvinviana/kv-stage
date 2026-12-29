use super::*;
const SR: f32 = 48_000.0;

fn mag(x: &[f32], f: f32) -> f32 {
    let (mut a, mut b) = (0f32, 0f32);
    for (i, v) in x.iter().enumerate() {
        let p = TAU * f * i as f32 / SR;
        a += v * p.sin();
        b += v * p.cos();
    }
    (a * a + b * b).sqrt() * 2.0 / x.len() as f32
}

#[test]
fn vco_sub_divide_o_nucleo_e_mistura() {
    // a serra sozinha (padrão) é a mesma em qualquer forma; com o sub, a onda repete a cada 2
    // ou 4 voltas do núcleo (o sub não escorrega da serra) e tem a fundamental 1 ou 2 oitavas abaixo
    let f = 187.5; // 256 amostras por volta a 48 kHz: as voltas caem na amostra exata
    let toca = |sub: u8, m: VcoMix, ctrl: f32| {
        let mut v = ExtVoice::default();
        v.start(Engine::VcoSub, sub, f, 0.9, SR, 5);
        v.vco = m;
        (0..48_000).map(|_| v.tick(Engine::VcoSub, sub, 0, f, ctrl, 0.7, SR)).collect::<Vec<f32>>()
    };
    let so_serra = toca(0, VcoMix::default(), 0.0);
    assert_eq!(so_serra, toca(3, VcoMix::default(), 0.0));
    for (sub, n) in [(0u8, 2usize), (1, 4), (2, 4), (3, 4), (4, 4)] {
        let x = toca(sub, VcoMix { saw: 1.0, pulse: 0.0, sub: 1.0 }, 0.0);
        assert!(x.iter().all(|s| s.is_finite() && s.abs() < 1.5), "sub {sub}");
        let p = 256 * n;
        let dif = (4800..4800 + p).map(|k| (x[k] - x[k + p]).abs()).fold(0f32, f32::max);
        assert!(dif < 1e-3, "sub {sub}: repete a cada {n} voltas ({dif})");
        let baixo = f / n as f32;
        let seg = &x[4800..];
        assert!(mag(seg, baixo) > 0.05, "sub {sub}: {} Hz", baixo);
    }
    // pulso: o OSC CTRL estreita (menos fundamental, a onda fica mais tempo embaixo)
    let largo = toca(0, VcoMix { saw: 0.0, pulse: 1.0, sub: 0.0 }, 0.0);
    let estreito = toca(0, VcoMix { saw: 0.0, pulse: 1.0, sub: 0.0 }, 1.0);
    let media = |x: &[f32]| x[4800..].iter().sum::<f32>() / (x.len() - 4800) as f32;
    assert!(media(&largo).abs() < 0.02 && media(&estreito) < -0.4, "{} {}", media(&largo), media(&estreito));
    // os três no máximo não passam do dobro de um só
    let tudo = toca(1, VcoMix { saw: 1.0, pulse: 1.0, sub: 1.0 }, 0.3);
    let pk = |x: &[f32]| x.iter().fold(0f32, |a, s| a.max(s.abs()));
    assert!(pk(&tudo) < 2.0 * pk(&so_serra), "{} {}", pk(&tudo), pk(&so_serra));
}

/// Volume (dB) dos primeiros 0,4 s de cada uma de 24 batidas na mesma tecla.
fn batidas(eng: Engine, table: usize, f: f32) -> Vec<f32> {
    (0..24u32)
        .map(|i| {
            let mut v = ExtVoice::default();
            v.start(eng, 0, f, 0.8, SR, 0x1234_5677 ^ i.wrapping_mul(0x9E37_79B9));
            let e: f32 = (0..19_200).map(|_| v.tick(eng, 0, table, f, 0.3, 0.7, SR).powi(2)).sum();
            10.0 * (e / 19_200.0 + 1e-12).log10()
        })
        .collect()
}

#[test]
fn a_mesma_tecla_sai_com_o_mesmo_volume() {
    for f in [65.4f32, 130.8, 261.6, 523.3, 1046.5, 2093.0] {
        for (eng, tabelas, teto) in [(Engine::Physical, 1, 3.0f32), (Engine::Coupled, 8, 3.0)] {
            for t in 0..tabelas {
                let b = batidas(eng, t, f);
                let (lo, hi) = b.iter().fold((f32::MAX, f32::MIN), |a, &x| (a.0.min(x), a.1.max(x)));
                println!("{eng:?} tabela {t} {f} Hz: {lo:.1} a {hi:.1} dB");
                assert!(hi - lo < teto, "{eng:?} tabela {t} {f} Hz: de {lo:.1} a {hi:.1} dB");
            }
        }
    }
}
