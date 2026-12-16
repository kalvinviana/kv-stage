//! Uma nota do piano elétrico modelado em WAV (para comparar com gravações).
//! Uso: kv-ep-note <mk1|suitcase|wurli> <nota> <força> <saida.wav>
use kv_nord::ep::{EpModel, KvEp};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mut e = KvEp::new(48_000.0);
    e.set_model(match a[1].as_str() { "suitcase" => EpModel::RhodesSuitcase, "wurli" => EpModel::Wurlitzer, _ => EpModel::RhodesMk1 });
    let note: u8 = a[2].parse().unwrap();
    let vel: u8 = a[3].parse().unwrap();
    e.note_on(note, vel);
    let n = 48_000 * 4;
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    for c in (0..n).step_by(256) { let m = (c + 256).min(n); e.render_add(&mut l[c..m], &mut r[c..m]); }
    kv_nord::wav::write_f32(std::path::Path::new(&a[4]), 48_000, &[&l]).unwrap();
}
