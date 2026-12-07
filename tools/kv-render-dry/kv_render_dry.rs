//! KV Stage helper: renders a piano program note by note with every effect switched off.
//!
//! usage: kv_render_dry <backup.ns4b> <program entry> <out dir> <notes lo..=hi step> <vel,vel,...> <seconds held> <seconds tail>
//! Writes `<out>/kv_<note>_v<vel>.wav` (32-bit float stereo, 48 kHz).
use nord_core::engine::Stage4Engine;
use nord_core::fx::{AmpCabinet, Mod1Type, Mod2Type, ReverbModel};
use nord_core::midi::MidiEvent;
use nord_core::render::{encode_wav_f32_stereo, render_timeline, TimedEvent};
use std::fs;

const SR: f32 = 48_000.0;

fn dry(engine: &mut Stage4Engine) {
    for c in engine.fx_chains.iter_mut() {
        c.mod1_type = Mod1Type::Off;
        c.mod2_type = Mod2Type::Off;
        c.amp_cabinet = AmpCabinet::Off;
        c.drive_amount = 0.0;
        c.eq_bass_db = 0.0;
        c.eq_mid_db = 0.0;
        c.eq_treble_db = 0.0;
        c.comp_enabled = false;
        c.delay_enabled = false;
        c.delay_mix = 0.0;
        c.reverb_model = ReverbModel::Off;
        c.reverb_mix = 0.0;
    }
    engine.master_bus.compressor_amount = 0.0;
}

fn main() -> Result<(), String> {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 8 {
        return Err("usage: kv_render_dry <backup> <program> <outdir> <lo:hi:step> <vels> <hold_s> <tail_s>".into());
    }
    let (backup, program, out) = (&a[1], &a[2], &a[3]);
    let r: Vec<u8> = a[4].split(':').map(|x| x.parse().unwrap()).collect();
    let vels: Vec<u8> = a[5].split(',').map(|x| x.parse().unwrap()).collect();
    let hold = (a[6].parse::<f32>().unwrap() * SR) as usize;
    let tail = (a[7].parse::<f32>().unwrap() * SR) as usize;
    fs::create_dir_all(out).map_err(|e| e.to_string())?;

    let mut engine = Stage4Engine::new(SR);
    let archive = nord_core::cbin::Ns4BackupArchive::open(backup).map_err(|e| e.to_string())?;
    let mut file = fs::File::open(backup).map_err(|e| e.to_string())?;
    engine
        .load_program_with_sounds_from_backup(&archive, &mut file, program)
        .map_err(|e| e.to_string())?;
    dry(&mut engine);

    let mut n = r[0];
    while n <= r[1] {
        for &v in &vels {
            dry(&mut engine);
            let ev = [
                TimedEvent { frame: 0, event: MidiEvent::NoteOn { channel: 0, note: n, velocity: v } },
                TimedEvent { frame: hold, event: MidiEvent::NoteOff { channel: 0, note: n, velocity: 0 } },
            ];
            let (l, rr) = render_timeline(&mut engine, &ev, hold + tail);
            let path = format!("{out}/kv_{n:03}_v{v:03}.wav");
            fs::write(&path, encode_wav_f32_stereo(SR as u32, &l, &rr)).map_err(|e| e.to_string())?;
            // let any residue die out before the next note
            let _ = render_timeline(&mut engine, &[], (SR as usize) / 2);
            println!("{path}");
        }
        n = n.saturating_add(r[2]);
        if r[2] == 0 { break; }
    }
    Ok(())
}
