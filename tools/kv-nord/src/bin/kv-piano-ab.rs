//! A/B: amostra pura x mesma nota pelo motor de piano do ND (KvPiano), mesmo volume.
use kv_nord::piano::KvPiano;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let note: u8 = a[3].parse().unwrap();
    let vel: u8 = a[4].parse().unwrap();
    let mut p = KvPiano::new(48_000.0);
    p.load(std::path::Path::new(&a[1]));
    let mut l = vec![0f32; 480];
    let mut r = vec![0f32; 480];
    while p.status() != 2 && p.status() != -1 { std::thread::sleep(std::time::Duration::from_millis(100)); }
    for _ in 0..10 { p.render_add(&mut l, &mut r); }
    p.note_on(note, vel);
    let n = 48_000 * 9 / 2;
    let (mut ol, mut or) = (Vec::with_capacity(n), Vec::with_capacity(n));
    while ol.len() < n {
        l.fill(0.0); r.fill(0.0);
        p.render_add(&mut l, &mut r);
        ol.extend_from_slice(&l); or.extend_from_slice(&r);
    }
    let mut b = Vec::new();
    for i in 0..ol.len() { b.extend_from_slice(&ol[i].to_le_bytes()); b.extend_from_slice(&or[i].to_le_bytes()); }
    std::fs::write(&a[2], b).unwrap();
    println!("status {}", p.status());
}
