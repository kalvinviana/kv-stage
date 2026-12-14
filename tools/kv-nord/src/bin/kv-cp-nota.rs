//! Uma nota do CP (modelo) para comparar com a gravação: kv-cp-nota <5|6> <tecla> <velocity> <saida.wav> [segundos]
use kv_nord::cp::{CpModel, KvCp};
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    let mut c = KvCp::new(sr as f32);
    c.set_model(if a[1] == "5" { CpModel::Cp70 } else { CpModel::Cp80 });
    let secs: f32 = a.get(5).map(|s| s.parse().unwrap()).unwrap_or(6.0);
    c.note_on(a[2].parse().unwrap(), a[3].parse().unwrap());
    let n = (secs * sr as f32) as usize;
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    for s in (0..n).step_by(256) {
        let e = (s + 256).min(n);
        c.render_add(&mut l[s..e], &mut r[s..e]);
    }
    kv_nord::wav::write_f32(Path::new(&a[4]), sr as u32, &[&l, &r]).unwrap();
}
