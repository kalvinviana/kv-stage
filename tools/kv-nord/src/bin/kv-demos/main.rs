//! Demos musicais de teste: uma música curta por motor do KV (21 do synth, pianos, elétricos,
//! Clavinet e órgãos), tocada pelo próprio motor, com efeitos, arpejador e modulação.
//! Uso: kv-demos <pasta> [filtro] [--piano arquivo.npno|.sfz]
//!      kv-demos --eventos notas.txt saida.wav segundos [--piano ...]  (usado por tools/banda)
//!      kv-demos --cobertura        (o que as demos usam de cada lista: efeitos, filtros, arpejo...)
//! Cada demo é uma gravação em pistas: cada pista é um KvEngine com o seu programa (baixo, pad,
//! arpejo, solo, bateria), o volume é acertado pela medida e a soma passa pela PROTEÇÃO DE PICO.
//! As músicas ficam em `partituras.rs` e a linguagem delas em `escrita.rs`.
mod escrita;
mod partituras;
use escrita::*;
use kv_nord::cenarios::idx;
use kv_nord::engine::KvEngine;
use std::path::{Path, PathBuf};

const SR: usize = 48_000;
/// segundos depois do último compasso (a cauda do reverb), com o fim em fade
const CAUDA: f64 = 4.0;

/// Ninguém toca na grade: cada tempo cai até 6 ms fora e cada nota do acorde até 3 ms (em segundos).
/// O fim das notas fica onde está.
fn humano(b: f64, x: &Ev) -> f64 {
    let s = |n: u64| {
        let z = (n.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x51_7C_C1).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        ((z ^ (z >> 29)) % 2001) as f64 / 1000.0 - 1.0
    };
    let t = (b * 96.0).round() as u64;
    match x {
        Ev::On(k, _) => 0.006 * s(t) + 0.003 * s(t * 131 + *k as u64),
        _ => 0.0,
    }
}

fn tocar(t: &Pista, bpm: f64, solto: bool, total: usize, piano: Option<&Path>) -> [Vec<f32>; 2] {
    let mut e = KvEngine::new(SR as f32);
    e.set_param(idx("TempoBpm").unwrap(), bpm as f32);
    // KV_REALISMO=0 grava com o som de antes (para comparar)
    e.set_param(idx("Realism").unwrap(), std::env::var("KV_REALISMO").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0));
    for (k, v) in &t.params {
        e.set_param(idx(k).unwrap_or_else(|| panic!("parâmetro {k}?")), *v);
    }
    if t.params.iter().any(|(k, v)| k == "PianoOn" && *v > 0.5) && !t.params.iter().any(|(k, v)| k == "PianoModel" && *v > 0.5) {
        e.load_piano(piano.expect("a demo do piano acústico precisa de --piano"));
        while e.piano_status() != kv_nord::piano::STATUS_READY {
            assert!(e.piano_status() != kv_nord::piano::STATUS_ERROR, "o piano não abriu");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    // `--piano "EPn|arquivo"`: gravação de piano elétrico no modelo n, como o painel faz com as da Nord
    if let Some(m) = piano.and_then(|p| p.to_str()).and_then(|p| p.strip_prefix("EP")).and_then(|p| p.split('|').next()).and_then(|m| m.parse().ok()) {
        let n = kv_nord::engine::ep_rec_slot(m).expect("modelo sem gravação");
        e.load_piano(piano.unwrap());
        while e.ep_rec_status(n) != kv_nord::piano::STATUS_READY {
            assert!(e.ep_rec_status(n) != kv_nord::piano::STATUS_ERROR, "a gravação não abriu");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    // `--piano "SL1|arquivo"`: amostra na camada A do synth
    if piano.and_then(|p| p.to_str()).is_some_and(|p| p.starts_with("SL1|")) {
        e.load_piano(piano.unwrap());
        while e.synth_sample_status(0) != kv_nord::piano::STATUS_READY {
            assert!(e.synth_sample_status(0) != kv_nord::piano::STATUS_ERROR, "a amostra não abriu");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }
    let mut ev: Vec<(usize, u8, Ev)> = t.ev.iter().map(|(b, x)| (((b.max(0.0) * 60.0 / bpm + if solto { humano(*b, x) } else { 0.0 }).max(0.0) * SR as f64) as usize, x.ordem(), x.clone())).collect();
    ev.sort_by_key(|x| (x.0, x.1));
    let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
    let (mut c, mut j) = (0, 0);
    while c < total {
        while j < ev.len() && ev[j].0 <= c {
            match &ev[j].2 {
                Ev::On(k, v) => e.note_on(*k, *v),
                Ev::Off(k) => e.note_off(*k),
                Ev::Cc(n, v) => e.controller(*n, *v),
                Ev::Bend(x) => e.pitch_bend(*x),
                Ev::P(k, v) => e.set_param(idx(k).unwrap_or_else(|| panic!("parâmetro {k}?")), *v),
            }
            j += 1;
        }
        let mut m = 256.min(total - c);
        if j < ev.len() { m = m.min(ev[j].0 - c); }
        e.render_add(&mut l[c..c + m], &mut r[c..c + m]);
        c += m;
    }
    [l, r]
}

/// Volume percebido (aproximado) em dB: passa-altas de 120 Hz, blocos de 0,4 s e só os que
/// ficam até 12 dB abaixo do mais forte.
fn volume(b: &[Vec<f32>; 2]) -> f64 {
    let a = 1.0 - (-2.0 * std::f64::consts::PI * 120.0 / SR as f64).exp();
    let (mut lp, n) = ([0f64; 2], SR * 2 / 5);
    let mut bl = vec![0f64; b[0].len() / n + 1];
    for i in 0..b[0].len() {
        for ch in 0..2 {
            let x = f64::from(b[ch][i]);
            lp[ch] += a * (x - lp[ch]);
            bl[i / n] += ((x - lp[ch]).powi(2) + 0.1 * x * x) / n as f64;
        }
    }
    let top = bl.iter().cloned().fold(1e-12, f64::max);
    let v: Vec<f64> = bl.into_iter().filter(|x| *x > top * 0.063).collect();
    10.0 * (v.iter().sum::<f64>() / v.len() as f64).log10()
}

fn pico(b: &[Vec<f32>; 2]) -> f64 {
    20.0 * f64::from(b[0].iter().chain(&b[1]).fold(1e-9f32, |m, x| m.max(x.abs()))).log10()
}

fn gravar(d: &Demo, pasta: &Path, piano: Option<&Path>) -> String {
    let fim = d.compassos * d.tempo.bar * 60.0 / d.bpm;
    let total = ((fim + CAUDA) * SR as f64) as usize;
    let mut mix = [vec![0f32; total], vec![0f32; total]];
    let mut info = String::new();
    for t in &d.pistas {
        let b = tocar(t, d.bpm, true, total, piano);
        assert!(b[0].iter().chain(&b[1]).all(|x| x.is_finite()), "{}: {} deu NaN", d.nome, t.nome);
        // KV_DEMOS_PISTAS=pasta: grava também cada pista e as notas dela (para conferir)
        if let Ok(dir) = std::env::var("KV_DEMOS_PISTAS") {
            let base = format!("{dir}/{}--{}", d.nome, t.nome.replace(' ', "_"));
            let notas: String = t.ev.iter().filter_map(|(b, x)| match x { Ev::On(k, _) => Some(format!("{:.4} on {k}\n", b * 60.0 / d.bpm)), Ev::Off(k) => Some(format!("{:.4} off {k}\n", b * 60.0 / d.bpm)), _ => None }).collect();
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(format!("{base}.txt"), notas).unwrap();
            kv_nord::wav::write_pcm(Path::new(&format!("{base}.wav")), SR as u32, 16, &[&b[0], &b[1]], None).unwrap();
        }
        let med = if t.pico { pico(&b) } else { volume(&b) };
        info += &format!("   {:10} medido {med:6.1} pico {:6.1}\n", t.nome, pico(&b));
        assert!(med > -70.0, "{}: a pista {} ficou muda", d.nome, t.nome);
        let g = 10f64.powf((t.nivel + if t.pico { -9.0 } else { -20.0 } - med) / 20.0) as f32;
        for ch in 0..2 { for (o, x) in mix[ch].iter_mut().zip(&b[ch]) { *o += g * x; } }
    }
    // volume final igual em todas as demos, proteção de pico do KV e fade no fim da cauda
    let g = 10f64.powf((-19.0 - volume(&mix)) / 20.0) as f32;
    let fade = 2 * SR;
    let [mut l, mut r] = mix;
    for x in l.iter_mut().chain(r.iter_mut()) { *x *= g; }
    let antes = l.iter().chain(&r).fold(0f32, |m, x| m.max(x.abs()));
    let mut pg = kv_nord::limiter::PeakGuard::new(SR as f32);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) { pg.process(a, b); }
    for i in 0..fade {
        let k = (i as f32 / fade as f32).powi(2);
        l[total - 1 - i] *= k;
        r[total - 1 - i] *= k;
    }
    kv_nord::wav::write_pcm(&pasta.join(format!("{}.wav", d.nome)), SR as u32, 16, &[&l, &r], None).unwrap();
    format!("{:28} {:5.1} s  pico antes da proteção {:5.1} dB\n{info}", d.nome, total as f64 / SR as f64, 20.0 * antes.log10())
}

/// Que valores de cada lista as demos usam (para nenhuma ficar de fora).
fn cobertura(ds: &[Demo]) {
    let listas = [("Mod1Type", 7, "Mod1On"), ("Mod2Type", 7, "Mod2On"), ("AmpType", 7, "AmpOn"), ("ReverbType", 6, "ReverbOn"), ("ReverbColor", 4, "ReverbOn"),
        ("RigPreType", 7, "RigOn"), ("RigAmpType", 7, "RigOn"), ("RigMicType", 4, "RigOn"), ("FilterType", 14, ""), ("ArpMode", 7, ""), ("ArpPattern", 9, "ArpMode"),
        ("LfoDest", 4, "LfoAmount"), ("LfoShape", 5, "LfoAmount"), ("VoiceMode", 4, ""), ("VibMode", 6, ""), ("Unison", 4, ""), ("OscMode", 22, ""), ("PianoModel", 7, ""), ("OrganModel", 5, "")];
    for (suf, n, liga) in listas {
        let mut usa = vec![0; n];
        for t in ds.iter().flat_map(|d| &d.pistas) {
            for (k, v) in &t.params {
                let Some(pre) = k.strip_suffix(suf) else { continue };
                if liga.is_empty() || t.params.iter().any(|(q, x)| *q == format!("{pre}{liga}") && *x > 0.0) { usa[*v as usize] += 1; }
            }
        }
        let falta: Vec<usize> = (0..n).filter(|i| usa[*i] == 0).collect();
        println!("{suf:12} usos {usa:?}  sem uso: {falta:?}");
    }
    for k in ["CompOn", "DelayOn", "DelayPingPong", "TapeOn", "TrafoOn", "VocOn", "MasterReverbOn", "ArpHold", "RingDepth", "SubLevel", "Osc2Level", "Glide", "MorphWheelCutoff", "MorphAtCutoff"] {
        println!("{k:18} {} pistas", ds.iter().flat_map(|d| &d.pistas).filter(|t| t.params.iter().any(|(q, x)| q.ends_with(k) && *x != 0.0)).count());
    }
}

/// Uma pista a partir de texto. Linhas: `param NOME v`, `on t nota força`, `off t nota`, `cc t n v`,
/// `bend t x`, `p t NOME v` (tempos em segundos). Sem humanizar nada: quem escreve os tempos é que toca.
fn eventos(txt: &str, saida: &Path, seg: f64, piano: Option<&Path>) {
    let mut t = Pista { nome: "eventos".into(), params: vec![], ev: vec![], nivel: 0.0, pico: false };
    for l in txt.lines() {
        let c: Vec<&str> = l.split_whitespace().collect();
        let n = |i: usize| c[i].parse::<f64>().unwrap_or_else(|_| panic!("número em {l}"));
        match c.first() {
            Some(&"param") => t.params.push((c[1].into(), n(2) as f32)),
            Some(&"on") => t.ev.push((n(1), Ev::On(n(2) as u8, n(3) as u8))),
            Some(&"off") => t.ev.push((n(1), Ev::Off(n(2) as u8))),
            Some(&"cc") => t.ev.push((n(1), Ev::Cc(n(2) as u8, n(3) as u8))),
            Some(&"bend") => t.ev.push((n(1), Ev::Bend(n(2) as f32))),
            Some(&"p") => t.ev.push((n(1), Ev::P(c[2].into(), n(3) as f32))),
            _ => {}
        }
    }
    // a 60 bpm um tempo é um segundo; o andamento dos efeitos vai em `param TempoBpm`
    let b = tocar(&t, 60.0, false, (seg * SR as f64) as usize, piano);
    kv_nord::wav::write_pcm(saida, SR as u32, 24, &[&b[0], &b[1]], None).unwrap();
}

fn main() {
    // as pistas já são divididas entre os núcleos aqui; cada motor usa um só
    std::env::set_var("KV_NUCLEOS", "1");
    let mut a: Vec<String> = std::env::args().skip(1).collect();
    let mut piano: Option<PathBuf> = None;
    if let Some(i) = a.iter().position(|x| x == "--piano") {
        piano = a.get(i + 1).map(PathBuf::from);
        a.drain(i..(i + 2).min(a.len()));
    }
    // `kv-demos --eventos entrada.txt saida.wav segundos`: toca uma lista de eventos feita fora daqui
    if a.first().map(String::as_str) == Some("--eventos") {
        let txt = std::fs::read_to_string(&a[1]).unwrap();
        return eventos(&txt, Path::new(&a[2]), a[3].parse().unwrap(), piano.as_deref());
    }
    let todas = partituras::todas();
    if a.first().map(String::as_str) == Some("--cobertura") { return cobertura(&todas); }
    if a.first().map(String::as_str) == Some("--lista") {
        for d in &todas { println!("{}\t{}\t{}\t{}\t{}", d.nome, d.motor, d.estilo, d.bpm, d.usa); }
        return;
    }
    let Some(pasta) = a.first().map(PathBuf::from) else {
        eprintln!("uso: kv-demos <pasta> [filtro] [--piano arquivo.npno|.sfz] | --lista | --cobertura");
        std::process::exit(2);
    };
    std::fs::create_dir_all(&pasta).unwrap();
    let filtro = a.get(1).cloned().unwrap_or_default();
    let fila: Vec<&Demo> = todas.iter().filter(|d| d.nome.contains(&filtro)).filter(|d| {
        let ok = !d.precisa_piano || piano.is_some();
        if !ok { println!("{}: pulada (precisa de --piano arquivo.npno ou .sfz)", d.nome); }
        ok
    }).collect();
    let prox = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(1, |n| n.get()) {
            s.spawn(|| while let Some(d) = fila.get(prox.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                print!("{}", gravar(d, &pasta, piano.as_deref()));
            });
        }
    });
}
