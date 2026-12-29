use super::*;
const SR: f32 = 48_000.0;

fn run(drive: f32, hz: f32, amp: f32, n: usize) -> Vec<f32> {
    let mut a = AmpEq::new();
    a.configure(Amp::Pedal, drive, 0.0, 0.0, 1000.0, 0.0, SR);
    (0..n)
        .map(|i| {
            // fase em f64: em f32 o próprio seno de teste já teria ruído a -80 dB
            let x = amp * (std::f64::consts::TAU * f64::from(hz) * i as f64 / f64::from(SR)).sin() as f32;
            a.run(Amp::Pedal, [x, x], SR)[0]
        })
        .collect()
}
fn rms(v: &[f32]) -> f32 {
    (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt()
}
/// potência de cada raia (janela Blackman-Harris), de 0 a SR/2
fn spectrum(v: &[f32]) -> Vec<f64> {
    let n = v.len();
    (0..n / 2)
        .map(|k| {
            let (mut re, mut im) = (0.0f64, 0.0f64);
            for (i, &x) in v.iter().enumerate() {
                let t = std::f64::consts::TAU * i as f64 / n as f64;
                let w = 0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos();
                let ph = t * k as f64;
                re += f64::from(x) * w * ph.cos();
                im -= f64::from(x) * w * ph.sin();
            }
            re * re + im * im
        })
        .collect()
}
/// energia fora dos harmônicos de `hz` abaixo de 16 kHz (serrilhado), em dB do total
fn alias_db(v: &[f32], hz: f32) -> f64 {
    let p = spectrum(v);
    let df = f64::from(SR) / v.len() as f64;
    let tot: f64 = p.iter().sum();
    let fora: f64 = p
        .iter()
        .enumerate()
        .filter(|&(k, _)| {
            let f = k as f64 * df;
            let h = f / f64::from(hz);
            k > 0 && f <= 16_000.0 && (h - h.round()).abs() * f64::from(hz) > 6.0 * df
        })
        .map(|(_, &x)| x)
        .sum();
    10.0 * (fora.max(1e-30) / tot).log10()
}
/// energia dos harmônicos 2..10 de `hz`, em dB do fundamental
fn thd_db(v: &[f32], hz: f32) -> f64 {
    let p = spectrum(v);
    let df = f64::from(SR) / v.len() as f64;
    let raia = |h: f64| {
        let k = (h * f64::from(hz) / df).round() as usize;
        p[k.saturating_sub(4)..=(k + 4).min(p.len() - 1)].iter().sum::<f64>()
    };
    10.0 * ((2..=10).map(|h| raia(h as f64)).sum::<f64>() / raia(1.0)).log10()
}

#[test]
fn pedal_mantem_o_volume_e_satura_mais_com_drive() {
    let mut thd_antes = f64::NEG_INFINITY;
    for d in [0.0, 0.5, 1.0] {
        let v = run(d, 220.0, 0.3, 24_000);
        let g = 20.0 * (rms(&v[4800..]) / (0.3 / 2f32.sqrt())).log10();
        assert!(g.abs() < 3.0, "DRIVE {d}: volume mudou {g:.1} dB");
        let thd = thd_db(&v[v.len() - 4096..], 220.0);
        assert!(thd > thd_antes + 2.0, "DRIVE {d}: distorção {thd:.1} dB não subiu");
        thd_antes = thd;
    }
}

#[test]
fn pedal_sem_serrilhado_nas_notas_agudas() {
    for hz in [1000.0, 2500.0, 3700.0] {
        let v = run(1.0, hz, 0.5, 8192 + 2048);
        let a = alias_db(&v[2048..], hz);
        assert!(a < -70.0, "{hz} Hz: serrilhado {a:.1} dB");
        assert!(v.iter().all(|x| x.is_finite() && x.abs() < 2.0));
    }
}

#[test]
fn pedal_tem_o_meio_estufado() {
    // sinal fraco (sem cortar): o caminho do DRIVE passa por um passa-altas de 720 Hz e soma
    // ao limpo, então o meio sobe bem mais que o grave (o "meio estufado" do pedal)
    let ganho = |hz: f32| {
        let v = run(0.5, hz, 0.002, 48_000);
        20.0 * (rms(&v[24_000..]) / (0.002 / 2f32.sqrt())).log10()
    };
    let (grave, medio) = (ganho(60.0), ganho(1000.0));
    assert!(medio > grave + 10.0, "grave {grave:.1} dB, médio {medio:.1} dB");
}
