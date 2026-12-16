//! Demonstração: FM 4 operadores (TX81Z), ring/AM e o efeito DETUNE. Uso: kv-synth-extra-demo <saida.wav>
use kv_nord::kvfx::{KvFx, Mod2};
use kv_nord::synth::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    // (motor, forma, tabela, ctrl, ataque, soltura, detune)
    let parts: [(Engine, Wave, usize, f32, f32, f32, bool); 8] = [
        (Engine::Fm4, Wave::Saw, 0, 0.5, 0.0, 0.6, false),
        (Engine::Fm4, Wave::SuperSaw, 9, 0.4, 0.0, 0.6, false),
        (Engine::Fm4, Wave::Pulse, 21, 0.6, 0.0, 1.5, false),
        (Engine::Fm4, Wave::Sine, 43, 0.5, 0.0, 0.8, false),
        (Engine::RingAm, Wave::Saw, 0, 0.35, 0.0, 0.8, false),
        (Engine::RingAm, Wave::Pulse, 0, 0.5, 0.0, 0.6, false),
        (Engine::Analog, Wave::Saw, 0, 0.0, 0.05, 0.8, true),
        (Engine::Wavetable, Wave::Saw, 16, 0.3, 0.2, 0.8, true),
    ];
    let mut l = Vec::new();
    let mut r = Vec::new();
    for (e, w, t, c, at, rel, det) in parts {
        let mut s = KvSynth::new(sr as f32);
        s.engine = e; s.wave = w; s.table = t; s.osc_ctrl = c; s.attack = at; s.release = rel; s.analog = 0.2;
        s.decay = if e == Engine::Fm4 { 1.2 } else { 45.0 }; s.sustain = if e == Engine::Fm4 { 0.4 } else { 1.0 };
        let mut fx = KvFx::new(sr as f32);
        if det { fx.mod2 = Mod2::Detune; fx.mod2_amount = 0.5; }
        let total = (3.0 * sr as f32) as usize;
        let notes: Vec<(f32, f32, u8)> = vec![(0.05, 1.0, 60), (0.05, 1.0, 64), (0.05, 1.0, 67), (1.3, 0.3, 72), (1.7, 0.3, 74), (2.1, 0.5, 76)];
        let (mut bl, mut br) = (vec![0f32; total], vec![0f32; total]);
        for i in 0..total {
            for (st, d, n) in &notes {
                if (st * sr as f32) as usize == i { s.note_on(*n, 100); }
                if ((st + d) * sr as f32) as usize == i { s.note_off(*n); }
            }
            let [x, y] = s.render_frame();
            bl[i] = x; br[i] = y;
        }
        for c in (0..total).step_by(256) { let m = (c + 256).min(total); fx.process_block(&mut bl[c..m], &mut br[c..m], 120.0); }
        l.extend(bl); r.extend(br);
    }
    let peak = l.iter().chain(&r).fold(0f32, |m, x: &f32| m.max(x.abs()));
    for v in l.iter_mut().chain(r.iter_mut()) { *v *= 0.9 / peak; }
    kv_nord::wav::write_pcm(std::path::Path::new(&a[1]), 48_000, 16, &[&l, &r], None).unwrap();
    println!("pico {peak:.3}");
}
