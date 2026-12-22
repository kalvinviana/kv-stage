//! Demonstração do sintetizador analógico próprio. Uso: kv-synth-demo <saida.wav>
use kv_nord::synth::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    let mut s = KvSynth::new(sr as f32);
    let total = 30 * sr;
    let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
    let mut ev: Vec<(f32, u8, u8)> = Vec::new(); // tempo, tipo(0 on,1 off,2 patch), nota
    let chord = |ev: &mut Vec<(f32, u8, u8)>, t: f32, d: f32, ns: &[u8]| for n in ns { ev.push((t, 0, *n)); ev.push((t + d, 1, *n)); };
    // 1) pad de serra com filtro abrindo (Oberheim LP24), unison
    ev.push((0.0, 2, 0));
    chord(&mut ev, 0.1, 3.5, &[48, 55, 60, 64, 67]);
    chord(&mut ev, 4.0, 3.5, &[45, 52, 57, 60, 64]);
    // 2) baixo do Minimoog (LADDER, mono, glide)
    ev.push((8.0, 2, 1));
    let bass = [36u8, 36, 48, 36, 39, 41, 43, 46];
    for (i, n) in bass.iter().enumerate() { let t = 8.1 + i as f32 * 0.25; ev.push((t, 0, *n)); ev.push((t + 0.2, 1, *n)); }
    // 3) lead com sync e vibrato atrasado
    ev.push((10.4, 2, 2));
    let lead = [(72u8, 0.5f32), (74, 0.25), (76, 0.25), (79, 1.2), (77, 0.4), (76, 0.4), (72, 1.2)];
    let mut t = 10.5;
    for (n, d) in lead { ev.push((t, 0, n)); ev.push((t + d * 0.95, 1, n)); t += d; }
    // 4) super-saw (trance) acordes curtos
    ev.push((15.0, 2, 3));
    for i in 0..8 { chord(&mut ev, 15.1 + i as f32 * 0.375, 0.2, &[57, 60, 64, 69]); }
    // 5) arpejo de pulso com LFO no filtro
    ev.push((18.4, 2, 4));
    chord(&mut ev, 18.5, 5.0, &[48, 55, 60, 63]);
    // 6) brass (pulso + envelope de filtro), poly
    ev.push((24.0, 2, 5));
    chord(&mut ev, 24.1, 1.0, &[55, 59, 62, 67]);
    chord(&mut ev, 25.3, 2.5, &[57, 60, 64, 69]);
    ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut k = 0;
    for i in 0..total {
        while k < ev.len() && (ev[k].0 * sr as f32) as usize <= i {
            let (_, t, n) = ev[k];
            match t {
                0 => s.note_on(n, 100),
                1 => s.note_off(n),
                _ => {
                    s.all_notes_off();
                    let d = KvSynth::new(sr as f32);
                    // valores padrão e depois o patch
                    s.arp = Arp::Off; s.mono = false; s.legato = false; s.glide = 0.0; s.unison = 0; s.osc_ctrl = 0.0;
                    s.vibrato = Vibrato::Off; s.lfo_dest = LfoDest::Off; s.resonance = 0.0; s.filter_env = 0.0;
                    s.attack = 0.0; s.decay = 45.0; s.sustain = 1.0; s.release = 0.2; s.osc_env = 0.0;
                    let _ = d;
                    match n {
                        0 => { s.wave = Wave::Saw; s.filter = Filter::Lp24; s.cutoff = 500.0; s.resonance = 0.35; s.filter_env = 0.45; s.attack = 1.2; s.decay = 2.5; s.sustain = 0.8; s.release = 1.5; s.unison = 2; }
                        1 => { s.wave = Wave::Saw; s.filter = Filter::Ladder; s.cutoff = 600.0; s.resonance = 0.55; s.filter_env = 0.5; s.decay = 0.35; s.sustain = 0.4; s.release = 0.08; s.mono = true; s.glide = 0.06; }
                        2 => { s.wave = Wave::Saw; s.osc_ctrl = 0.35; s.osc_env = 0.0; s.filter = Filter::Lp24; s.cutoff = 3500.0; s.resonance = 0.2; s.mono = true; s.legato = true; s.glide = 0.05; s.vibrato = Vibrato::Delay; s.vib_depth = 25.0; s.lfo_dest = LfoDest::OscCtrl; s.lfo_rate = 0.4; s.lfo_amount = 0.5; s.release = 0.3; }
                        3 => { s.wave = Wave::SuperSaw; s.osc_ctrl = 0.6; s.filter = Filter::Lp12; s.cutoff = 6000.0; s.decay = 0.3; s.sustain = 0.3; s.release = 0.15; }
                        4 => { s.wave = Wave::Pulse; s.osc_ctrl = 0.4; s.filter = Filter::Ladder; s.cutoff = 1800.0; s.resonance = 0.6; s.lfo_dest = LfoDest::Cutoff; s.lfo_rate = 0.25; s.lfo_amount = 0.5; s.arp = Arp::UpDown; s.arp_range = 2.0; s.arp_bpm = 132.0; s.decay = 0.18; s.sustain = 0.0; s.release = 0.12; }
                        _ => { s.wave = Wave::Pulse; s.osc_ctrl = 0.15; s.filter = Filter::Lp24; s.cutoff = 600.0; s.resonance = 0.15; s.filter_env = 0.55; s.attack = 0.04; s.decay = 0.6; s.sustain = 0.6; s.release = 0.4; s.unison = 1; s.vibrato = Vibrato::Delay; s.vib_depth = 12.0; }
                    }
                }
            }
            k += 1;
        }
        let [x, y] = s.render_frame();
        l[i] = x;
        r[i] = y;
    }
    let peak = l.iter().chain(&r).fold(0f32, |m, x| m.max(x.abs()));
    let g = 0.9 / peak.max(1e-9);
    for v in l.iter_mut().chain(r.iter_mut()) { *v *= g; }
    kv_nord::wav::write_pcm(std::path::Path::new(&a[1]), 48_000, 16, &[&l, &r], None).unwrap();
    println!("pico {peak:.3}");
}
