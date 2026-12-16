//! Demonstração: Vox, Farfisa e tubos. Uso: kv-organs-demo <saida.wav>
use kv_nord::organ::{KvOrgan, OrganModel, Scanner};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    let mut out_l = Vec::new();
    let mut out_r = Vec::new();
    for (m, bars, scan, rot) in [
        (OrganModel::Vox, [8.0, 8.0, 8.0, 6.0, 0.0, 0.0, 0.0, 0.0, 0.0], Scanner::V2, false),
        (OrganModel::Farfisa, [0.0, 0.0, 8.0, 8.0, 0.0, 6.0, 0.0, 0.0, 0.0], Scanner::V3, false),
        (OrganModel::Pipe1, [6.0, 0.0, 8.0, 7.0, 0.0, 5.0, 0.0, 0.0, 0.0], Scanner::Off, false),
        (OrganModel::Pipe2, [8.0, 4.0, 8.0, 8.0, 6.0, 8.0, 4.0, 6.0, 6.0], Scanner::Off, false),
    ] {
        let mut o = KvOrgan::new(sr as f32);
        o.model = m;
        o.drawbars = bars;
        o.scanner = scan;
        o.rotary = rot;
        o.drive = 0.15;
        let total = 6 * sr;
        let mut ev: Vec<(f32, bool, u8)> = Vec::new();
        let chord = |ev: &mut Vec<(f32, bool, u8)>, t: f32, d: f32, ns: &[u8]| for n in ns { ev.push((t, true, *n)); ev.push((t + d, false, *n)); };
        chord(&mut ev, 0.1, 1.3, &[48, 55, 60, 64]);
        chord(&mut ev, 1.5, 1.3, &[50, 57, 62, 65]);
        for (i, n) in [72u8, 74, 76, 79, 77, 76, 74, 72].iter().enumerate() { let t = 3.0 + i as f32 * 0.28; ev.push((t, true, *n)); ev.push((t + 0.25, false, *n)); }
        ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let mut k = 0;
        for i in 0..total {
            while k < ev.len() && (ev[k].0 * sr as f32) as usize <= i { let (_, on, n) = ev[k]; if on { o.note_on(n) } else { o.note_off(n) } k += 1; }
            let [l, r] = o.render_frame();
            out_l.push(l);
            out_r.push(r);
        }
    }
    let peak = out_l.iter().chain(&out_r).fold(0f32, |m, x| m.max(x.abs()));
    for v in out_l.iter_mut().chain(out_r.iter_mut()) { *v *= 0.9 / peak; }
    kv_nord::wav::write_pcm(std::path::Path::new(&a[1]), 48_000, 16, &[&out_l, &out_r], None).unwrap();
    println!("pico {peak:.3}");
}
