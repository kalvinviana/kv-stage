//! Demonstração dos motores novos do synth. Uso: kv-engines-demo <saida.wav>
use kv_nord::synth::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    // (motor, forma/sub, tabela, osc ctrl, ataque, soltura, filtro de corte, nome)
    let parts: [(Engine, Wave, usize, f32, f32, f32, f32); 12] = [
        (Engine::Wavetable, Wave::Saw, 16, 0.2, 0.3, 0.8, 9000.0),
        (Engine::Wavetable, Wave::Saw, 44, 0.6, 0.01, 0.6, 9000.0),
        (Engine::Fm, Wave::SuperSaw, 0, 0.35, 0.0, 0.5, 20000.0),
        (Engine::PhaseDist, Wave::Saw, 0, 0.7, 0.0, 0.4, 20000.0),
        (Engine::PhaseDist, Wave::Sine, 0, 0.5, 0.0, 0.4, 20000.0),
        (Engine::Additive, Wave::Triangle, 0, 0.6, 0.0, 1.5, 20000.0),
        (Engine::Additive, Wave::Sine, 0, 0.5, 0.4, 1.0, 20000.0),
        (Engine::Granular, Wave::Saw, 0, 0.5, 0.5, 1.5, 20000.0),
        (Engine::Granular, Wave::SuperSaw, 0, 0.7, 0.4, 1.5, 20000.0),
        (Engine::Physical, Wave::Saw, 0, 0.5, 0.0, 0.8, 20000.0),
        (Engine::Physical, Wave::Pulse, 0, 0.5, 0.05, 0.3, 20000.0),
        (Engine::Physical, Wave::Sine, 0, 0.6, 0.0, 1.0, 20000.0),
    ];
    let mut l = Vec::new();
    let mut r = Vec::new();
    for (e, w, t, c, at, rel, cut) in parts {
        let mut s = KvSynth::new(sr as f32);
        s.engine = e; s.wave = w; s.table = t; s.osc_ctrl = c; s.attack = at; s.release = rel; s.cutoff = cut; s.analog = 0.2;
        s.vibrato = if e == Engine::Physical && w == Wave::Pulse { Vibrato::Delay } else { Vibrato::Off };
        let total = (3.2 * sr as f32) as usize;
        let notes: Vec<(f32, f32, u8)> = vec![(0.05, 1.0, 60), (0.05, 1.0, 64), (0.05, 1.0, 67), (1.3, 0.3, 72), (1.7, 0.3, 74), (2.1, 0.6, 76)];
        for i in 0..total {
            let t = i as f32 / sr as f32;
            for (st, d, n) in &notes {
                if (st * sr as f32) as usize == i { s.note_on(*n, 100); }
                if ((st + d) * sr as f32) as usize == i { s.note_off(*n); }
            }
            let _ = t;
            let [x, y] = s.render_frame();
            l.push(x);
            r.push(y);
        }
    }
    let peak = l.iter().chain(&r).fold(0f32, |m, x: &f32| m.max(x.abs()));
    for v in l.iter_mut().chain(r.iter_mut()) { *v *= 0.9 / peak; }
    kv_nord::wav::write_pcm(std::path::Path::new(&a[1]), 48_000, 16, &[&l, &r], None).unwrap();
    println!("pico {peak:.3}");
}
