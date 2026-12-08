//! Par A/B do CALOR pelo motor completo. Uso: kv-warm-ab <piano|rhodes|orgao|synth> <frio|quente> <saida.wav> [piano.npno]
use kv_nord::engine::*;
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    let mut e = KvEngine::new(sr as f32);
    let scene = a[1].as_str();
    let cold = a[2] == "frio";
    let sec_on = |e: &KvEngine, s: usize, on: bool| e.set_param(P_SEC_BASE + s * SEC_STRIDE, if on { 1.0 } else { 0.0 });
    sec_on(&e, SEC_PIANO, scene == "piano" || scene == "rhodes");
    sec_on(&e, SEC_SYNTH, scene == "synth");
    sec_on(&e, SEC_ORGAN, scene == "orgao");
    if scene == "piano" {
        e.load_piano(Path::new(&a[4]));
        while e.piano_status() != 2 && e.piano_status() != -1 { std::thread::sleep(std::time::Duration::from_millis(100)); }
    }
    if scene == "rhodes" { e.set_param(P_PNO_MODEL, 1.0); }
    if scene == "synth" {
        e.set_param(P_SYN_CUTOFF, 1400.0); e.set_param(P_SYN_FENV, 0.35); e.set_param(P_SYN_RES, 0.25);
        e.set_param(P_SYN_FILTER_TYPE, 2.0); e.set_param(P_SYN_UNISON, 1.0); e.set_param(P_SYN_RELEASE, 0.6);
        e.set_param(P_SYN_DECAY, 1.5); e.set_param(P_SYN_SUSTAIN, 0.6);
    }
    if cold {
        for p in [E_PNO_WARMTH, E_MASTER_WARMTH, E_PNO_BASS_MONO, P_SYN_WARMTH, P_ORG_WARMTH] { e.set_param(p, 0.0); }
    }
    let mut ev: Vec<(f32, u8, u8)> = Vec::new();
    let chord = |ev: &mut Vec<(f32, u8, u8)>, t: f32, d: f32, ns: &[u8], v: u8| for n in ns { ev.push((t, *n, v)); ev.push((t + d, *n, 0)); };
    chord(&mut ev, 0.2, 1.8, &[36, 48, 55, 60, 64], 70);
    chord(&mut ev, 2.2, 1.8, &[41, 53, 57, 60, 65], 95);
    chord(&mut ev, 4.2, 2.3, &[43, 50, 55, 59, 62, 67], 118);
    for (i, (n, v)) in [(72u8, 60u8), (74, 80), (76, 100), (79, 115), (77, 90), (76, 75), (72, 110)].iter().enumerate() {
        ev.push((6.8 + i as f32 * 0.3, *n, *v)); ev.push((6.8 + i as f32 * 0.3 + 0.26, *n, 0));
    }
    chord(&mut ev, 9.0, 2.0, &[29, 41, 48, 57, 60, 64], 105);
    ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let total = 12 * sr;
    let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
    let mut k = 0;
    for c in (0..total).step_by(256) {
        while k < ev.len() && (ev[k].0 * sr as f32) as usize <= c { let (_, n, v) = ev[k]; if v == 0 { e.note_off(n) } else { e.note_on(n, v) } k += 1; }
        let m = 256.min(total - c);
        e.render_add(&mut l[c..c + m], &mut r[c..c + m]);
    }
    kv_nord::wav::write_f32(Path::new(&a[3]), 48_000, &[&l, &r]).unwrap();
}
