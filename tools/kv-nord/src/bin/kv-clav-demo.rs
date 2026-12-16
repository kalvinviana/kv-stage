//! Demonstração: Wurlitzer e Clavinet modelados. Uso: kv-clav-demo <wurli.wav> <clav.wav>
use kv_nord::clav::KvClav;
use kv_nord::ep::{EpModel, KvEp};
fn write(p: &str, mut l: Vec<f32>) {
    let peak = l.iter().fold(0f32, |m, x| m.max(x.abs()));
    for v in l.iter_mut() { *v *= 0.9 / peak.max(1e-9); }
    kv_nord::wav::write_pcm(std::path::Path::new(p), 48_000, 16, &[&l, &l], None).unwrap();
    println!("{p}: pico {peak:.3}");
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    // Wurli: acordes de soul, fraco a forte, e melodia
    let mut ev: Vec<(f32, u8, u8)> = Vec::new();
    let chord = |ev: &mut Vec<(f32, u8, u8)>, t: f32, d: f32, ns: &[u8], v: u8| for n in ns { ev.push((t, *n, v)); ev.push((t + d, *n, 0)); };
    chord(&mut ev, 0.2, 1.4, &[45, 57, 60, 64, 67], 50);
    chord(&mut ev, 1.8, 1.4, &[50, 57, 60, 62, 65], 80);
    chord(&mut ev, 3.4, 1.4, &[43, 55, 59, 62, 65], 105);
    chord(&mut ev, 5.0, 1.8, &[48, 55, 60, 64, 67], 125);
    for (i, (n, v)) in [(72u8, 70u8), (75, 95), (76, 120), (79, 110), (76, 90), (74, 100), (72, 127)].iter().enumerate() {
        ev.push((7.2 + i as f32 * 0.3, *n, *v)); ev.push((7.2 + i as f32 * 0.3 + 0.27, *n, 0));
    }
    ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut e = KvEp::new(sr as f32);
    e.set_model(EpModel::Wurlitzer);
    let total = 10 * sr;
    let mut l = vec![0f32; total];
    let mut r = vec![0f32; total];
    let mut k = 0;
    for c in (0..total).step_by(256) {
        while k < ev.len() && (ev[k].0 * sr as f32) as usize <= c { let (_, n, v) = ev[k]; if v == 0 { e.note_off(n) } else { e.note_on(n, v) } k += 1; }
        let m = 256.min(total - c);
        e.render_add(&mut l[c..c + m], &mut r[c..c + m]);
    }
    write(&a[1], l);
    // Clavinet: riff de funk (notas curtas, abafadas), acordes, pickups
    let mut ev: Vec<(f32, u8, u8)> = Vec::new();
    let riff = [(48u8, 0.0f32, 0.12f32, 120u8), (48, 0.25, 0.08, 80), (51, 0.375, 0.1, 110), (53, 0.5, 0.2, 125), (48, 0.75, 0.08, 90), (58, 0.875, 0.1, 115)];
    for rep in 0..4 {
        for (n, t, d, v) in riff { let t0 = 0.2 + rep as f32 * 1.0 + t; ev.push((t0, n, v)); ev.push((t0 + d, n, 0)); }
    }
    for i in 0..8 { let t = 4.4 + i as f32 * 0.25; let d = if i % 2 == 0 { 0.1 } else { 0.18 }; chord(&mut ev, t, d, &[60, 63, 67, 70], 90 + (i % 3) as u8 * 15); }
    ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut c = KvClav::new(sr as f32);
    let total = 7 * sr;
    let mut l = vec![0f32; total];
    let mut r = vec![0f32; total];
    let mut k = 0;
    for s in (0..total).step_by(256) {
        while k < ev.len() && (ev[k].0 * sr as f32) as usize <= s { let (_, n, v) = ev[k]; if v == 0 { c.note_off(n) } else { c.note_on(n, v) } k += 1; }
        let m = 256.min(total - s);
        c.render_add(&mut l[s..s + m], &mut r[s..s + m]);
    }
    write(&a[2], l);
}
