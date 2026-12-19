//! Mede o custo do motor completo com tudo ligado e grava exemplos em WAV.
//! Uso: kv-engine-teste [pasta_saida] [piano.npno]
use kv_nord::engine::*;
use std::time::Instant;

const SR: f32 = 48_000.0;

fn wav(path: &std::path::Path, l: &[f32], r: &[f32]) {
    let mut b = Vec::new();
    let n = l.len() as u32;
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + n * 4).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&(SR as u32).to_le_bytes());
    b.extend_from_slice(&(SR as u32 * 4).to_le_bytes());
    b.extend_from_slice(&4u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(n * 4).to_le_bytes());
    for i in 0..l.len() {
        for x in [l[i], r[i]] {
            b.extend_from_slice(&((x.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
        }
    }
    std::fs::write(path, b).unwrap();
}

fn run(e: &mut KvEngine, secs: f32, notes: &[(f32, u8, bool)]) -> (Vec<f32>, Vec<f32>, f64) {
    let n = (SR * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    let mut ev = notes.to_vec();
    ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut k = 0;
    let t = Instant::now();
    for c in (0..n).step_by(480) {
        while k < ev.len() && (ev[k].0 * SR) as usize <= c {
            if ev[k].2 { e.note_on(ev[k].1, 100) } else { e.note_off(ev[k].1) }
            k += 1;
        }
        let m = 480.min(n - c);
        e.render_add(&mut l[c..c + m], &mut r[c..c + m]);
    }
    (l, r, t.elapsed().as_secs_f64())
}

fn chord(at: f32, len: f32, keys: &[u8]) -> Vec<(f32, u8, bool)> {
    keys.iter().flat_map(|&k| [(at, k, true), (at + len, k, false)]).collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let out = std::path::PathBuf::from(args.get(1).cloned().unwrap_or_else(|| ".".into()));
    std::fs::create_dir_all(&out).unwrap();
    let mut report = String::new();

    // 1) tudo ligado, 8 notas, todos os efeitos em todas as cadeias
    let mut e = KvEngine::new(SR);
    if let Some(p) = args.get(2) {
        e.load_piano(std::path::Path::new(p));
        while e.piano_status() == 1 { std::thread::sleep(std::time::Duration::from_millis(50)); }
    }
    for s in 0..3 { e.set_param(P_SEC_BASE + s * SEC_STRIDE, 1.0); }
    e.set_param(P_SYN_WAVE, 1.0);
    e.set_param(P_SYN_UNISON, 3.0);
    e.set_param(P_SYN_CUTOFF, 3000.0);
    for c in 0..4 {
        let b = P_FX_BASE + c * FX_STRIDE;
        for k in [FX_MOD1_ON, FX_MOD2_ON, FX_AMP_ON, FX_COMP_ON, FX_DELAY_ON, FX_REV_ON] { e.set_param(b + k, 1.0); }
        e.set_param(b + FX_REV_TYPE, 4.0);
    }
    let keys = [36, 48, 55, 60, 64, 67, 71, 74];
    let (l, r, t) = run(&mut e, 10.0, &chord(0.0, 9.0, &keys));
    let line = format!("Tudo ligado (piano+órgão+synth, 8 notas, supersaw unison 3, 4 cadeias de efeitos cheias): {:.1}% do tempo real\n", 100.0 * t / 10.0);
    report += &line;
    wav(&out.join("tudo-ligado.wav"), &l, &r);

    // 2) órgão B3 com Leslie, acelerando
    let mut e = KvEngine::new(SR);
    e.set_param(P_SEC_BASE, 0.0);
    e.set_param(P_SEC_BASE + 2 * SEC_STRIDE, 1.0);
    e.set_param(P_ORG_PERC_ON, 1.0);
    e.set_param(P_ORG_VIB_ON, 1.0);
    let mut notes = chord(0.2, 2.6, &[48, 55, 60, 64, 67]);
    notes.extend(chord(3.0, 3.0, &[50, 57, 62, 65, 69]));
    let (l, r, t1) = run(&mut e, 3.0, &notes);
    e.set_param(P_ORG_ROT_FAST, 1.0);
    let notes2: Vec<_> = notes.iter().filter(|x| x.0 >= 3.0).map(|x| (x.0 - 3.0, x.1, x.2)).collect();
    let (l2, r2, t2) = run(&mut e, 4.0, &notes2);
    report += &format!("Órgão B3 + Leslie + vibrato C3, 5 notas: {:.1}% do tempo real\n", 100.0 * (t1 + t2) / 7.0);
    wav(&out.join("orgao-b3.wav"), &[l, l2].concat(), &[r, r2].concat());

    // 3) synth analógico: pad e baixo
    let mut e = KvEngine::new(SR);
    e.set_param(P_SEC_BASE, 0.0);
    e.set_param(P_SEC_BASE + SEC_STRIDE, 1.0);
    e.set_param(P_SYN_FILTER_TYPE, 2.0);
    e.set_param(P_SYN_CUTOFF, 900.0);
    e.set_param(P_SYN_RES, 0.4);
    e.set_param(P_SYN_FENV, 0.5);
    e.set_param(P_SYN_ATTACK, 0.3);
    e.set_param(P_SYN_RELEASE, 1.2);
    e.set_param(P_SYN_ANALOG, 0.8);
    e.set_param(P_SYN_WARMTH, 0.5);
    let b = P_FX_BASE + 1 * FX_STRIDE;
    e.set_param(b + FX_MOD2_ON, 1.0);
    e.set_param(b + FX_REV_ON, 1.0);
    e.set_param(b + FX_REV_TYPE, 4.0);
    e.set_param(b + FX_REV_MIX, 0.3);
    let mut notes = chord(0.1, 2.5, &[48, 55, 60, 63]);
    notes.extend(chord(3.0, 2.5, &[46, 53, 58, 62]));
    let (l, r, t) = run(&mut e, 7.0, &notes);
    report += &format!("Synth pad analógico (Ladder, drift, chorus, hall): {:.1}% do tempo real\n", 100.0 * t / 7.0);
    wav(&out.join("synth-pad.wav"), &l, &r);

    // 4) FM de 8 operadores: cada som do KV, um acorde de cada; o último com "grão" de 12 bits
    let mut e = KvEngine::new(SR);
    e.set_param(P_SEC_BASE, 0.0);
    e.set_param(P_SEC_BASE + SEC_STRIDE, 1.0);
    e.set_param(P_SYN_OSC_MODE, 3.0);
    let b = P_FX_BASE + FX_STRIDE;
    e.set_param(b + FX_REV_ON, 1.0);
    e.set_param(b + FX_REV_TYPE, 1.0);
    e.set_param(b + FX_REV_MIX, 0.2);
    let (mut al, mut ar, mut tt) = (vec![], vec![], 0.0);
    for (k, grain) in [(0, 0.0), (2, 0.0), (3, 0.0), (4, 0.0), (6, 0.0), (0, 1.0)] {
        e.set_param(P_FM_PATCH, k as f32);
        e.set_param(P_FM_GRAIN, grain);
        let (l, r, t) = run(&mut e, 2.5, &chord(0.05, 1.6, &[48, 60, 64, 67, 71]));
        al.extend(l);
        ar.extend(r);
        tt += t;
    }
    report += &format!("FM 8 operadores, 5 notas: {:.1}% do tempo real\n", 100.0 * tt / 15.0);
    wav(&out.join("fm-8op.wav"), &al, &ar);
    // pior caso do FM: 16 vozes, 8 operadores, algoritmo de 8
    let mut e = KvEngine::new(SR);
    e.set_param(P_SEC_BASE, 0.0);
    e.set_param(P_SEC_BASE + SEC_STRIDE, 1.0);
    e.set_param(P_SYN_OSC_MODE, 3.0);
    e.set_param(P_FM_PATCH, 4.0);
    let keys: Vec<u8> = (40..56).collect();
    let (_, _, t) = run(&mut e, 5.0, &chord(0.0, 5.0, &keys));
    report += &format!("FM pior caso (16 vozes x 8 operadores): {:.1}% do tempo real\n", 100.0 * t / 5.0);

    print!("{report}");
    std::fs::write(out.join("teste-motor.txt"), report).unwrap();
}
