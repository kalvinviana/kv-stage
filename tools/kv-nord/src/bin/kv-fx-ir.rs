//! Grava a resposta ao impulso de cada reverb (para conferir o som). Uso: kv-fx-ir <pasta>
use kv_nord::kvfx::{KvFx, Reverb};
fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or(".".into()));
    for (name, t) in [("booth", Reverb::Booth), ("room", Reverb::Room), ("stage", Reverb::Stage), ("spring", Reverb::Spring), ("hall", Reverb::Hall), ("cathedral", Reverb::Cathedral)] {
        let mut fx = KvFx::new(48_000.0);
        fx.reverb = t;
        fx.reverb_mix = 1.0;
        fx.reverb_changed();
        let n = 48_000 * 7;
        let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
        l[0] = 1.0;
        r[0] = 1.0;
        // aquece o mix (rampa) sem som
        let (mut zl, mut zr) = (vec![0f32; 4800], vec![0f32; 4800]);
        zl[0] = 1e-6;
        fx.process_block(&mut zl, &mut zr, 120.0);
        for c in (0..n).step_by(256) {
            let e = (c + 256).min(n);
            let (a, b) = (&mut l[c..e], &mut r[c..e]);
            fx.process_block(a, b, 120.0);
        }
        kv_nord::wav::write_f32(&dir.join(format!("ir_{name}.wav")), 48_000, &[&l, &r]).unwrap();
    }
}
