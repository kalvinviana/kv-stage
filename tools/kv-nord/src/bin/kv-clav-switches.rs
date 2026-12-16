//! O mesmo riff de Clavinet em várias posições das chaves do D6. Uso: kv-clav-switches <saida.wav>
use kv_nord::clav::KvClav;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    // (captadores, [Brilliant, Treble, Medium, Soft], mute)
    let setups: [(u8, [bool; 4], f32); 6] = [
        (2, [false; 4], 0.0),
        (1, [true, false, false, false], 0.0),
        (0, [false, false, true, false], 0.0),
        (3, [false, true, false, false], 0.0),
        (2, [false, false, false, true], 0.0),
        (1, [true, true, false, false], 0.7),
    ];
    let riff = [(48u8, 0.0f32, 0.12f32, 120u8), (48, 0.25, 0.08, 80), (51, 0.375, 0.1, 110), (53, 0.5, 0.2, 125), (48, 0.75, 0.08, 90), (58, 0.875, 0.1, 115)];
    let mut out = Vec::new();
    for (p, tone, mute) in setups {
        let mut c = KvClav::new(sr as f32);
        c.pickup = p;
        c.tone = tone;
        c.mute = mute;
        let mut ev = Vec::new();
        for rep in 0..2 { for (n, t, d, v) in riff { let t0 = 0.1 + rep as f32 + t; ev.push((t0, n, v)); ev.push((t0 + d, n, 0)); } }
        ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        let total = (2.3 * sr as f32) as usize;
        let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
        let mut k = 0;
        for s in (0..total).step_by(256) {
            while k < ev.len() && (ev[k].0 * sr as f32) as usize <= s { let (_, n, v) = ev[k]; if v == 0 { c.note_off(n) } else { c.note_on(n, v) } k += 1; }
            let m = 256.min(total - s);
            c.render_add(&mut l[s..s + m], &mut r[s..s + m]);
        }
        out.extend(l);
    }
    let peak = out.iter().fold(0f32, |m, x| m.max(x.abs()));
    for v in out.iter_mut() { *v *= 0.9 / peak; }
    kv_nord::wav::write_pcm(std::path::Path::new(&a[1]), 48_000, 16, &[&out, &out], None).unwrap();
}
