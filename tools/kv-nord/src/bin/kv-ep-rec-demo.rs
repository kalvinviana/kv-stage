//! Piano elétrico pelo motor completo: gravação (.npno) ou modelo físico.
//! Uso: kv-ep-rec-demo <1|2|3|5|6> <saida.wav> [arquivo.npno ou .sfz] [ajuste=valor ...]
//! ajustes: cor rosnado captador ataque grave agudo (0..1; grave/agudo em dB);
//! AMP: amp pre predrive pretom premix cab ganho cabmix mic micpos micmix nivel
use kv_nord::engine::*;
use std::path::Path;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    let mut e = KvEngine::new(sr as f32);
    let model: usize = a[1].parse().unwrap();
    e.set_param(P_SEC_BASE + SEC_SYNTH * SEC_STRIDE, 0.0);
    e.set_param(P_SEC_BASE + SEC_ORGAN * SEC_STRIDE, 0.0);
    e.set_param(P_SEC_BASE + SEC_PIANO * SEC_STRIDE, 1.0);
    e.set_param(P_PNO_MODEL, model as f32);
    if let Some(f) = a.get(3).filter(|f| f.ends_with(".npno") || f.ends_with(".sfz")) {
        e.load_piano(Path::new(&format!("EP{model}|{f}")));
        while e.ep_rec_status(ep_rec_slot(model as u8).unwrap()) != 2 && e.ep_rec_status(ep_rec_slot(model as u8).unwrap()) != -1 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
    }
    for kv in a.iter().skip(3).filter(|x| x.contains('=')) {
        let (k, v) = kv.split_once('=').unwrap();
        let v: f32 = v.parse().unwrap();
        let p = match k { "cor" => E_EP_HARD, "rosnado" => E_EP_BARK, "captador" => E_EP_PICKUP, "ataque" => E_EP_BELL, "grave" => E_EP_BASS, "agudo" => E_EP_TREBLE,
            "amp" => E_AMP_BASE, "pre" => E_AMP_BASE + 1, "predrive" => E_AMP_BASE + 2, "pretom" => E_AMP_BASE + 3, "premix" => E_AMP_BASE + 4,
            "cab" => E_AMP_BASE + 5, "ganho" => E_AMP_BASE + 6, "cabmix" => E_AMP_BASE + 7, "mic" => E_AMP_BASE + 8, "micpos" => E_AMP_BASE + 9,
            "micmix" => E_AMP_BASE + 10, "nivel" => E_AMP_BASE + 11,
            // qualquer parâmetro do motor pelo nome (ex.: PianoMod1Type=6)
            other => (0..NUM_PARAMS).find(|&i| param_info(i).map(|q| q.0 == other).unwrap_or(false)).unwrap_or_else(|| panic!("ajuste {k}")) };
        e.set_param(p, v);
    }
    let mut ev: Vec<(f32, u8, u8)> = Vec::new();
    let chord = |ev: &mut Vec<(f32, u8, u8)>, t: f32, d: f32, ns: &[u8], v: u8| for (i, n) in ns.iter().enumerate() { ev.push((t + i as f32 * 0.012, *n, v)); ev.push((t + d, *n, 0)); };
    chord(&mut ev, 0.2, 1.6, &[41, 52, 55, 57, 60, 64], 45);
    chord(&mut ev, 2.0, 1.6, &[40, 50, 55, 59, 62], 70);
    chord(&mut ev, 3.8, 1.6, &[38, 53, 57, 60, 64], 95);
    chord(&mut ev, 5.6, 2.2, &[43, 53, 57, 59, 64], 122);
    for (i, (n, v)) in [(72u8, 60u8), (74, 75), (76, 90), (79, 110), (77, 85), (76, 70), (74, 100), (72, 124)].iter().enumerate() {
        let t = 8.2 + i as f32 * 0.28;
        ev.push((t, *n, *v));
        ev.push((t + 0.25, *n, 0));
    }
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
            if ev[k].2 == 0 { e.note_off(ev[k].1) } else { e.note_on(ev[k].1, ev[k].2) }
            k += 1;
        }
        let m = (c + 256).min(total);
        e.render_add(&mut l[c..m], &mut r[c..m]);
    }
    kv_nord::wav::write_f32(Path::new(&a[2]), sr as u32, &[&l, &r]).unwrap();
}
