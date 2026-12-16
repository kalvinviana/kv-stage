//! Frase de demonstração do piano KV: escala, acordes fraco/médio/forte, pedal.
use kv_nord::piano::KvPiano;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut p = KvPiano::new(48_000.0);
    p.load(std::path::Path::new(&a[1]));
    while p.status() != 2 && p.status() != -1 { std::thread::sleep(std::time::Duration::from_millis(100)); }
    let sr = 48_000usize;
    // (tempo s, tipo 0=on 1=off 2=pedal, nota/valor, força)
    let mut ev: Vec<(f32, u8, u8, u8)> = Vec::new();
    let scale = [60u8, 62, 64, 65, 67, 69, 71, 72];
    for (i, n) in scale.iter().enumerate() { let t = 0.2 + i as f32 * 0.32; ev.push((t, 0, *n, 70)); ev.push((t + 0.3, 1, *n, 0)); }
    let chord = |t: f32, v: u8, ev: &mut Vec<(f32, u8, u8, u8)>| for n in [48u8, 55, 60, 64, 67] { ev.push((t, 0, n, v)); ev.push((t + 1.4, 1, n, 0)); };
    chord(3.2, 35, &mut ev);
    chord(5.0, 75, &mut ev);
    chord(6.8, 118, &mut ev);
    ev.push((8.9, 2, 127, 0));
    for (i, n) in [45u8, 52, 57, 60, 64, 69, 72].iter().enumerate() { let t = 9.0 + i as f32 * 0.18; ev.push((t, 0, *n, 60 + i as u8 * 6)); ev.push((t + 0.15, 1, *n, 0)); }
    ev.push((12.5, 2, 0, 0));
    ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let total = 14 * sr;
    let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
    let mut k = 0;
    for c in (0..total).step_by(240) {
        while k < ev.len() && (ev[k].0 * sr as f32) as usize <= c {
            let (_, t, n, v) = ev[k];
            match t { 0 => p.note_on(n, v), 1 => p.note_off(n), _ => p.controller(64, n) }
            k += 1;
        }
        let m = 240.min(total - c);
        p.render_add(&mut l[c..c + m], &mut r[c..c + m]);
    }
    let mut b = Vec::new();
    let n = total as u32;
    for x in [&b"RIFF"[..]] { b.extend_from_slice(x); }
    b.extend_from_slice(&(36 + n * 4).to_le_bytes()); b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes()); b.extend_from_slice(&1u16.to_le_bytes()); b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&48_000u32.to_le_bytes()); b.extend_from_slice(&192_000u32.to_le_bytes()); b.extend_from_slice(&4u16.to_le_bytes()); b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data"); b.extend_from_slice(&(n * 4).to_le_bytes());
    let peak = l.iter().chain(&r).fold(0f32, |m, x| m.max(x.abs()));
    let g = if peak > 0.95 { 0.95 / peak } else { 1.0 };
    for i in 0..total { for x in [l[i], r[i]] { b.extend_from_slice(&((x * g).clamp(-1.0, 1.0) * 32767.0).to_le_bytes()[..0]); b.extend_from_slice(&(((x * g).clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes()); } }
    std::fs::write(&a[2], b).unwrap();
    println!("pico {peak:.3}");
}
