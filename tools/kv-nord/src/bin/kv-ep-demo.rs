//! Frase de demonstração do piano elétrico modelado. Uso: kv-ep-demo <saida.wav> <mk1|suitcase> [trem]
use kv_nord::ep::{EpModel, KvEp};
use kv_nord::kvfx::{KvFx, Mod1};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    let mut e = KvEp::new(sr as f32);
    e.set_model(match a.get(2).map(String::as_str) { Some("suitcase") => EpModel::RhodesSuitcase, Some("wurli") => EpModel::Wurlitzer, _ => EpModel::RhodesMk1 });
    let mut fx = KvFx::new(sr as f32);
    if a.get(3).map(String::as_str) == Some("trem") {
        fx.mod1 = Mod1::AutoPan;
        fx.mod1_rate = 5.0;
        fx.mod1_amount = 0.8;
    }
    let mut ev: Vec<(f32, u8, u8)> = Vec::new(); // (tempo, nota, força; 0 = soltar)
    let mut chord = |t: f32, d: f32, notes: &[u8], v: u8| {
        for (i, n) in notes.iter().enumerate() {
            ev.push((t + i as f32 * 0.012, *n, v));
            ev.push((t + d, *n, 0));
        }
    };
    // fraco, médio, forte (Fmaj9, Em7, Dm9, G13)
    chord(0.2, 1.6, &[41, 52, 55, 57, 60, 64], 45);
    chord(2.0, 1.6, &[40, 50, 55, 59, 62], 70);
    chord(3.8, 1.6, &[38, 53, 57, 60, 64], 95);
    chord(5.6, 2.2, &[43, 53, 57, 59, 64], 122);
    // melodia na região média, com força variando
    let mel = [(72u8, 60u8), (74, 75), (76, 90), (79, 110), (77, 85), (76, 70), (74, 100), (72, 124)];
    for (i, (n, v)) in mel.iter().enumerate() {
        let t = 8.2 + i as f32 * 0.28;
        ev.push((t, *n, *v));
        ev.push((t + 0.25, *n, 0));
    }
    // graves fortes (o "rosnado")
    for (i, n) in [36u8, 43, 48].iter().enumerate() {
        ev.push((10.8 + i as f32 * 0.5, *n, 120));
        ev.push((10.8 + i as f32 * 0.5 + 0.45, *n, 0));
    }
    ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let total = 13 * sr;
    let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
    let mut k = 0;
    for c in (0..total).step_by(256) {
        while k < ev.len() && (ev[k].0 * sr as f32) as usize <= c {
            let (_, n, v) = ev[k];
            if v == 0 { e.note_off(n) } else { e.note_on(n, v) }
            k += 1;
        }
        let m = 256.min(total - c);
        e.render_add(&mut l[c..c + m], &mut r[c..c + m]);
        fx.process_block(&mut l[c..c + m], &mut r[c..c + m], 120.0);
    }
    let peak = l.iter().chain(&r).fold(0f32, |m, x| m.max(x.abs()));
    let g = if std::env::var("KV_RAW").is_ok() { 1.0 } else { 0.9 / peak.max(1e-9) };
    for v in l.iter_mut().chain(r.iter_mut()) { *v *= g; }
    kv_nord::wav::write_pcm(std::path::Path::new(&a[1]), 48_000, 16, &[&l, &r], None).unwrap();
    let rms = (l.iter().map(|v| v * v).sum::<f32>() / l.len() as f32).sqrt() / g;
    println!("pico {peak:.3} rms {:.4}", rms);
}
