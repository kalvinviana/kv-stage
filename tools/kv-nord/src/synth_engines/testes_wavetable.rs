use super::*;

/// Um glide lento de uma oitava e meia, medindo a cada 50 ms o "brilho" (energia da diferença
/// entre amostras sobre a energia do som, dividido pela frequência ao quadrado): com a troca de
/// mip seca, ele dava um degrau quando o mip trocava; com a troca gradual, anda liso.
fn maior_degrau_t(fade: bool, t: usize, pos: f32) -> f32 {
    let w = Wavetables::get();
    let sr = 48_000.0f32;
    let n = 480_000usize;
    let (mut ph, mut prev) = (0f32, 0f32);
    let (mut d2, mut e2) = (0f64, 0f64);
    let mut brilho = Vec::new();
    for k in 0..n {
        let f = 300.0 * 2f32.powf(1.5 * k as f32 / n as f32);
        let dt = f / sr;
        let y = if fade { w.sample(t, pos, ph, dt, false) } else { w.sample_sem_fade(t, pos, ph, dt) };
        ph = (ph + dt).fract();
        d2 += f64::from((y - prev) * (y - prev));
        e2 += f64::from(y * y);
        prev = y;
        if k % 2400 == 2399 {
            brilho.push(d2 / e2 / f64::from(f * f));
            d2 = 0.0;
            e2 = 0.0;
        }
    }
    // degrau = quanto o brilho muda de uma janela para a seguinte, além da tendência (média
    // das duas vizinhas)
    brilho.windows(3).map(|p| ((p[1] / ((p[0] * p[2]).sqrt())).ln().abs()) as f32).fold(0f32, f32::max)
}

/// `cargo test --release --lib varredura -- --ignored --nocapture`: o salto em cada tabela
#[test]
#[ignore]
fn varredura() {
    for t in (0..64).step_by(4) { for pos in [0.0, 0.5, 1.0] {
        println!("t{t} p{pos}: seco {:.2}% gradual {:.2}%", 100.0 * maior_degrau_t(false, t, pos), 100.0 * maior_degrau_t(true, t, pos));
    }}
}

#[test]
fn glide_nao_da_degrau_de_brilho() {
    // tabelas em que a troca seca dava os maiores saltos (medido em 21/12/2026: 22%, 271%, 56%)
    for (t, pos) in [(0, 0.0), (44, 1.0), (56, 0.0)] {
        let (seco, gradual) = (maior_degrau_t(false, t, pos), maior_degrau_t(true, t, pos));
        assert!(gradual < 0.3 * seco, "tabela {t}: troca seca {:.1}%, gradual {:.1}%", 100.0 * seco, 100.0 * gradual);
    }
}
