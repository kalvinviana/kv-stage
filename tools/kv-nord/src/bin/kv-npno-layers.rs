//! Mede o nível de cada camada de uma tecla (sem normalizar).
use kv_nord::nordfile::{Npno, NPNO_RATE};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&a[1]).unwrap();
    let inst = Npno::parse(&bytes).unwrap();
    let root: u8 = a[2].parse().unwrap();
    for s in inst.strokes.iter().filter(|s| s.root == root) {
        let (l, _) = inst.decode(s, &bytes).unwrap();
        let n = (NPNO_RATE as usize / 2).min(l.len());
        let peak = l[..n].iter().fold(0f32, |m, x| m.max(x.abs()));
        let rms = (l[..n].iter().map(|x| x * x).sum::<f32>() / n as f32).sqrt();
        // brilho: energia da derivada / energia
        let d: f32 = l[..n].windows(2).map(|w| (w[1]-w[0]).powi(2)).sum::<f32>() / n as f32;
        println!("tipo {} vel_low {:3}  pico {:.4}  rms {:.4} ({:6.1} dB)  brilho {:.3}", s.kind, s.att, peak, rms, 20.0*rms.max(1e-9).log10(), d.sqrt()/rms.max(1e-9));
    }
}
