//! Grava em WAV as amostras puras de um .npno (sem motor nenhum), para comparar de ouvido.
//! Uso: kv-npno-raw arquivo.npno pasta_saida [nota ...]
use nord_core::cbin::{decode_npno_stroke, NpnoInstrument};

fn wav(path: &std::path::Path, sr: u32, l: &[f32], r: &[f32]) {
    let n = l.len() as u32;
    let mut b = Vec::with_capacity(44 + l.len() * 4);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + n * 4).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&sr.to_le_bytes());
    b.extend_from_slice(&(sr * 4).to_le_bytes());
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

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let bytes = std::fs::read(&a[1]).unwrap();
    let out = std::path::PathBuf::from(&a[2]);
    std::fs::create_dir_all(&out).unwrap();
    let inst = NpnoInstrument::parse(&bytes).unwrap();
    let notes: Vec<u8> = a[3..].iter().map(|s| s.parse().unwrap()).collect();
    println!("{}: {} strokes, {} canais", inst.name, inst.strokes.len(), inst.channels);
    for (i, s) in inst.strokes.iter().enumerate() {
        let pick = notes.is_empty() || notes.iter().any(|n| (*n as i32 - s.root_key as i32).abs() <= 1);
        println!("#{i} raiz {} vel>={} tipo {} {} Hz {} quadros loop {:?}-{:?}", s.root_key, s.vel_low, s.stroke_kind, s.sample_rate, s.total_frames, s.loop_start, s.loop_end);
        if !pick { continue; }
        let (l, r) = decode_npno_stroke(s, &bytes).unwrap();
        let r = r.unwrap_or_else(|| l.clone());
        let peak = l.iter().chain(&r).fold(0f32, |m, x| m.max(x.abs()));
        let g = if peak > 0.0 { 0.9 / peak } else { 1.0 };
        let (l, r): (Vec<f32>, Vec<f32>) = (l.iter().map(|x| x * g).collect(), r.iter().map(|x| x * g).collect());
        wav(&out.join(format!("nota{:03}_vel{:03}_tipo{}_{}.wav", s.root_key, s.vel_low, s.stroke_kind, i)), s.sample_rate, &l, &r);
    }
}
