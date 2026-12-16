//! Demonstração dos efeitos próprios e do piano completo (pedal, ressonância) pelo motor inteiro.
//! Uso: kv-fx-demo <piano.npno|.sfz> <saida.wav> <cena> [ir.wav]
//! cenas: seco, hall, room, stage, ir, trem, phaser, chorus, amp, delay
use kv_nord::engine::*;
use std::path::Path;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    let mut e = KvEngine::new(sr as f32);
    let scene = a.get(3).map(String::as_str).unwrap_or("seco");
    if let Some(ir) = a.get(4) {
        *kv_nord::kvfx::IR_LIST.lock().unwrap() = vec![ir.into()];
    }
    e.load_piano(Path::new(&a[1]));
    while e.piano_status() != 2 && e.piano_status() != -1 {
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let fx = |k: usize| P_FX_BASE + k; // cadeia do piano
    match scene {
        "hall" | "room" | "stage" | "ir" => {
            e.set_param(fx(FX_REV_ON), 1.0);
            e.set_param(fx(FX_REV_TYPE), match scene { "room" => 1.0, "stage" => 2.0, _ => 4.0 });
            e.set_param(fx(FX_REV_MIX), 0.3);
            if scene == "ir" {
                e.set_param(fx(FX_REV_IR), 1.0);
            }
        }
        "piano_seco" => {
            e.set_param(E_PNO_RELEASE, 0.1);
            e.set_param(E_PNO_SUSTAIN, 0.35);
        }
        "trem" => {
            e.set_param(fx(FX_MOD1_ON), 1.0);
            e.set_param(fx(FX_MOD1_RATE), 4.5);
            e.set_param(fx(FX_MOD1_AMT), 0.6);
            e.set_param(fx(FX_AMP_ON), 1.0);
            e.set_param(fx(FX_DRIVE), 0.25);
        }
        "phaser" => {
            e.set_param(fx(FX_MOD2_ON), 1.0);
            e.set_param(fx(FX_MOD2_TYPE), 2.0);
            e.set_param(fx(FX_MOD2_RATE), 0.5);
            e.set_param(fx(FX_MOD2_AMT), 0.5);
        }
        "chorus" => {
            e.set_param(fx(FX_MOD2_ON), 1.0);
            e.set_param(fx(FX_MOD2_RATE), 0.7);
            e.set_param(fx(FX_MOD2_AMT), 0.4);
        }
        "amp" => {
            e.set_param(fx(FX_AMP_ON), 1.0);
            e.set_param(fx(FX_AMP_TYPE), 2.0);
            e.set_param(fx(FX_DRIVE), 0.45);
        }
        "delay" => {
            e.set_param(fx(FX_DELAY_ON), 1.0);
            e.set_param(fx(FX_DELAY_TIME), 375.0);
            e.set_param(fx(FX_DELAY_PP), 1.0);
        }
        _ => {}
    }
    let mut ev: Vec<(f32, u8, u8, u8)> = Vec::new();
    let scale = [60u8, 62, 64, 65, 67, 69, 71, 72];
    for (i, n) in scale.iter().enumerate() {
        let t = 0.3 + i as f32 * 0.32;
        ev.push((t, 0, *n, 70));
        ev.push((t + 0.3, 1, *n, 0));
    }
    let chord = |t: f32, v: u8, ev: &mut Vec<(f32, u8, u8, u8)>| {
        for n in [48u8, 55, 60, 64, 67] {
            ev.push((t, 0, n, v));
            ev.push((t + 1.4, 1, n, 0));
        }
    };
    chord(3.2, 45, &mut ev);
    chord(5.0, 100, &mut ev);
    ev.push((6.9, 2, 127, 0));
    for (i, n) in [45u8, 52, 57, 60, 64, 69, 72, 76].iter().enumerate() {
        let t = 7.0 + i as f32 * 0.2;
        ev.push((t, 0, *n, 60 + i as u8 * 6));
        ev.push((t + 0.15, 1, *n, 0));
    }
    // acorde forte e pedal segurando, depois soltar: ressonância e ruído do pedal
    chord(9.0, 110, &mut ev);
    ev.push((12.5, 2, 0, 0));
    ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let total = 15 * sr;
    let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
    let mut k = 0;
    let mut busy = std::time::Duration::ZERO;
    for c in (0..total).step_by(256) {
        while k < ev.len() && (ev[k].0 * sr as f32) as usize <= c {
            let (_, t, n, v) = ev[k];
            match t {
                0 => e.note_on(n, v),
                1 => e.note_off(n),
                _ => e.controller(64, n),
            }
            k += 1;
        }
        // o IR abre em segundo plano: espera antes de tocar
        if c == 0 && scene == "ir" {
            std::thread::sleep(std::time::Duration::from_millis(1500));
        }
        let m = 256.min(total - c);
        let t0 = std::time::Instant::now();
        e.render_add(&mut l[c..c + m], &mut r[c..c + m]);
        busy += t0.elapsed();
    }
    let peak = l.iter().chain(&r).fold(0f32, |m, x| m.max(x.abs()));
    let g = if peak > 0.95 { 0.95 / peak } else { 1.0 };
    for v in l.iter_mut().chain(r.iter_mut()) {
        *v *= g;
    }
    kv_nord::wav::write_pcm(Path::new(&a[2]), 48_000, 16, &[&l, &r], None).unwrap();
    println!("{scene}: pico {peak:.3}, CPU {:.1}% de um núcleo", busy.as_secs_f32() / 15.0 * 100.0);
}
