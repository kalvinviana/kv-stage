//! Mede o nível da ressonância das cordas num piano real. Uso: kv-res-check <piano.npno>
use kv_nord::piano::KvPiano;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    for res in [0.0f32, 0.5, 1.0] {
        let mut p = KvPiano::new(48_000.0);
        p.load(std::path::Path::new(&a[1]));
        while p.status() != 2 { std::thread::sleep(std::time::Duration::from_millis(50)); }
        p.resonance = res; p.pedal_noise = 0.0;
        let buf = |p: &mut KvPiano, n: usize| { let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]); for c in (0..n).step_by(256) { let e=(c+256).min(n); p.render_add(&mut l[c..e], &mut r[c..e]); } (l.iter().map(|v| v*v).sum::<f32>()/n as f32).sqrt() };
        buf(&mut p, 4800);
        p.controller(64, 127);
        for n in [48u8, 55, 60, 64, 67] { p.note_on(n, 100); }
        let during = buf(&mut p, 48000);
        for n in [48u8, 55, 60, 64, 67] { p.note_off(n); }
        let held = buf(&mut p, 48000);
        p.controller(123, 0);
        buf(&mut p, 14400);
        let tail = buf(&mut p, 24000);
        println!("res {res}: acorde {:.1} dB, pedal seguro {:.1} dB, só ressonância {:.1} dB", 20.0*during.log10(), 20.0*held.log10(), 20.0*tail.max(1e-9).log10());
    }
}
