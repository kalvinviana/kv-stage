//! Confere amostras de um .npno: afinação medida (taxa de 35 kHz) e nível. Uso: kv-npno-check <arquivo>
fn main() {
    let p = std::env::args().nth(1).unwrap();
    let b = std::fs::read(&p).unwrap();
    let n = kv_nord::nordfile::Npno::parse(&b).unwrap();
    println!("{} canais={} amostras={}", n.name, n.channels, n.strokes.len());
    for s in n.strokes.iter().filter(|s| s.kind == 0).step_by(9).take(12) {
        let (l, _) = n.decode(s, &b).unwrap();
        let start = 3500.min(l.len() / 4);
        let seg = &l[start..(start + 35000).min(l.len())];
        // autocorrelação simples para achar o período
        let f_exp = 440.0 * 2f32.powf((s.root as f32 - 69.0) / 12.0);
        let mut best = (0usize, f32::MIN);
        let lo = (35000.0 / (f_exp * 1.5)) as usize;
        let hi = (35000.0 / (f_exp / 1.5)) as usize;
        for lag in lo.max(2)..hi.min(seg.len() / 2) {
            let c: f32 = seg[..seg.len() - lag].iter().zip(&seg[lag..]).map(|(a, b)| a * b).sum();
            if c > best.1 { best = (lag, c); }
        }
        let peak = l.iter().fold(0f32, |a, v| a.max(v.abs()));
        println!("tecla {} att {} quadros {} pico {:.3} f esperada {:.1} medida {:.1}", s.root, s.att, s.frames, peak, f_exp, 35000.0 / best.0 as f32);
    }
}
