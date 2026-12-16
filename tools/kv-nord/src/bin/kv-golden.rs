//! Renderiza cenários fixos (determinísticos) para comparar o som antes/depois de otimizar.
//! Uso: kv-golden render <pasta> [filtro]   |   kv-golden compare <pasta_a> <pasta_b>
//! Para otimizar sem mudar o som: renderize antes, mude o código, renderize de novo e compare.
//! KV_GOLDEN_OS=1 (ou 2) renderiza com a SOBREAMOSTRAGEM ECONÔMICA (ou MÁXIMA);
//! `kv-golden spectrum a b` compara o espectro em bandas (para mudanças de algoritmo).
use kv_nord::engine::*;
use std::io::Write;
fn idx(name: &str) -> usize { (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false)).unwrap_or_else(|| panic!("{name}")) }

fn scenarios() -> Vec<(String, Vec<(String, f32)>)> {
    let mut v: Vec<(String, Vec<(String, f32)>)> = Vec::new();
    let only = |s: &str| -> Vec<(String, f32)> { ["PianoOn", "SynthOn", "OrganOn"].iter().map(|n| (n.to_string(), if n.starts_with(s) { 1.0 } else { 0.0 })).collect() };
    let add = |v: &mut Vec<(String, Vec<(String, f32)>)>, name: String, base: Vec<(String, f32)>, extra: &[(&str, f32)]| {
        let mut b = base; for (k, x) in extra { b.push((k.to_string(), *x)); } v.push((name, b));
    };
    // synth: ondas x filtros, unison, ctrl
    for w in 0..5 { for f in 0..5 { for (u, c) in [(0.0, 0.0), (3.0, 0.6)] {
        add(&mut v, format!("syn_w{w}_f{f}_u{u}_c{c}"), only("Synth"), &[("Waveform", w as f32), ("FilterType", f as f32), ("Unison", u), ("OscCtrl", c), ("Resonance", 0.7), ("Cutoff", 1200.0), ("FilterEnv", 0.5), ("Analog", 0.5), ("LfoAmount", 0.3), ("LfoDest", 2.0), ("VibMode", 1.0), ("VibDepth", 30.0), ("Glide", 0.1)]);
    }}}
    for m in 1..10 { add(&mut v, format!("syn_mode{m}"), only("Synth"), &[("OscMode", m as f32), ("Wavetable", 17.0), ("OscCtrl", 0.4)]); }
    add(&mut v, "syn_layers".into(), only("Synth"), &[("SynthLayerBOn", 1.0), ("SynthLayerCOn", 1.0), ("SynBUnison", 3.0), ("SynCWaveform", 2.0), ("SynBFilterType", 0.0), ("SynCFilterType", 1.0)]);
    add(&mut v, "syn_vocoder".into(), only("Synth"), &[("VocOn", 1.0), ("VocBands", 20.0)]);
    add(&mut v, "syn_warm".into(), only("Synth"), &[("SynthWarmth", 0.8), ("SynthWarmthChar", 2.0)]);
    // órgão: modelos, scanner, leslie
    for m in 0..5 { for (vib, rot) in [(0.0, 0.0), (1.0, 1.0)] {
        add(&mut v, format!("org_m{m}_v{vib}_r{rot}"), only("Organ"), &[("OrganModel", m as f32), ("VibOn", vib), ("VibType", 5.0), ("RotaryOn", rot), ("RotaryFast", 1.0), ("RotaryDrive", 0.5), ("PercOn", 1.0), ("OrganWarmth", 0.6)]);
    }}
    for t in 0..6 { add(&mut v, format!("org_scanner{t}"), only("Organ"), &[("VibOn", 1.0), ("VibType", t as f32)]); }
    add(&mut v, "org_layerB".into(), only("Organ"), &[("OrganLayerBOn", 1.0), ("OrgBOrganModel", 1.0)]);
    // pianos modelados
    for m in 1..5 { add(&mut v, format!("pno_m{m}"), only("Piano"), &[("PianoModel", m as f32), ("PianoWarmth", 0.5)]); }
    // efeitos (no synth, sinal rico)
    let fxbase = |v: &mut Vec<(String, Vec<(String, f32)>)>, name: String, extra: &[(&str, f32)]| {
        let mut b = only("Synth"); b.push(("Waveform".into(), 0.0)); b.push(("Cutoff".into(), 4000.0));
        for (k, x) in extra { b.push((k.to_string(), *x)); } v.push((name, b));
    };
    for t in 0..7 { fxbase(&mut v, format!("fx_mod1_{t}"), &[("SynthMod1On", 1.0), ("SynthMod1Type", t as f32), ("SynthMod1Rate", 5.0), ("SynthMod1Amount", 0.7)]); }
    for t in 0..7 { fxbase(&mut v, format!("fx_mod2_{t}"), &[("SynthMod2On", 1.0), ("SynthMod2Type", t as f32), ("SynthMod2Rate", 1.5), ("SynthMod2Amount", 0.7)]); }
    for t in 0..6 { fxbase(&mut v, format!("fx_amp_{t}"), &[("SynthAmpOn", 1.0), ("SynthAmpType", t as f32), ("SynthDrive", 0.6), ("SynthBass", 4.0), ("SynthMid", -3.0), ("SynthTreble", 5.0)]); }
    for f in [0.0, 1.0] { fxbase(&mut v, format!("fx_comp_{f}"), &[("SynthCompOn", 1.0), ("SynthCompAmount", 0.8), ("SynthCompFast", f)]); }
    for pp in [0.0, 1.0] { fxbase(&mut v, format!("fx_delay_pp{pp}"), &[("SynthDelayOn", 1.0), ("SynthDelayTime", 230.0), ("SynthDelayFeedback", 0.6), ("SynthDelayMix", 0.5), ("SynthDelayPingPong", pp)]); }
    for t in 0..6 { for c in 0..4 { fxbase(&mut v, format!("fx_rev_{t}_c{c}"), &[("SynthReverbOn", 1.0), ("SynthReverbType", t as f32), ("SynthReverbColor", c as f32), ("SynthReverbMix", 0.6)]); }}
    // AMP (rigs), fita, transformador, calor do master
    for pre in 0..7 { for amp in 0..7 { if pre != amp && amp != 0 && pre != 0 { continue; }
        fxbase(&mut v, format!("rig_p{pre}_a{amp}"), &[("SynthRigOn", 1.0), ("SynthRigPreType", pre as f32), ("SynthRigAmpType", amp as f32), ("SynthRigMicType", (amp % 4) as f32), ("SynthRigMicPos", 0.6), ("SynthRigPreDrive", 0.6), ("SynthRigAmpGain", 0.6)]);
    }}
    for m in 0..4 { fxbase(&mut v, format!("rig_mic{m}"), &[("SynthRigOn", 1.0), ("SynthRigPreType", 1.0), ("SynthRigAmpType", 1.0), ("SynthRigMicType", m as f32), ("SynthRigMicPos", 0.3)]); }
    fxbase(&mut v, "master_chain".into(), &[("TapeOn", 1.0), ("TapeDrive", 6.0), ("TrafoOn", 1.0), ("TrafoDrive", 6.0), ("MasterWarmth", 0.7), ("MasterMod2On", 1.0), ("MasterMod2Type", 4.0), ("MasterReverbOn", 1.0)]);
    for c in 0..3 { fxbase(&mut v, format!("warm_char{c}"), &[("SynthWarmth", 0.9), ("SynthWarmthChar", c as f32)]); }
    // tudo
    let mut all = vec![];
    for n in ["PianoOn", "SynthOn", "OrganOn"] { all.push((n.to_string(), 1.0)); }
    all.push(("PianoModel".into(), 1.0)); all.push(("Unison".into(), 3.0));
    for p in ["Piano", "Synth", "Organ", "Master"] { for f in ["Mod1On", "Mod2On", "AmpOn", "CompOn", "DelayOn", "ReverbOn"] { all.push((format!("{p}{f}"), 1.0)); } }
    for p in ["Piano", "Synth", "Organ"] { all.push((format!("{p}RigOn"), 1.0)); all.push((format!("{p}RigPreType"), 5.0)); all.push((format!("{p}RigAmpType"), 2.0)); }
    v.push(("tudo".into(), all));
    v
}

fn render(params: &[(String, f32)]) -> Vec<f32> {
    let sr = 48_000usize;
    let mut e = KvEngine::new(sr as f32);
    // KV_GOLDEN_OS=1|2: renderiza tudo com a SOBREAMOSTRAGEM ligada (para A/B com a desligada)
    if let Ok(v) = std::env::var("KV_GOLDEN_OS") { e.set_param(idx("OversampleMode"), v.parse().unwrap_or(0.0)); }
    for (k, x) in params { e.set_param(idx(k), *x); }
    let total = sr * 3;
    let (mut l, mut r) = (vec![0f32; 256], vec![0f32; 256]);
    let mut out = Vec::with_capacity(total * 2);
    let keys = [36u8, 48, 55, 60, 64, 67, 72, 79, 84];
    let mut c = 0;
    let mut b = 0;
    while c < total {
        if b < keys.len() && c >= b * 4096 { e.note_on(keys[b], 60 + (b as u8 * 7)); b += 1; }
        if c == sr * 2 { for &k in &keys { e.note_off(k); } }
        l.fill(0.0); r.fill(0.0);
        e.render_add(&mut l, &mut r);
        for i in 0..256 { out.push(l[i]); out.push(r[i]); }
        c += 256;
    }
    out
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "render" => {
            std::fs::create_dir_all(&a[2]).unwrap();
            let filt = a.get(3).cloned().unwrap_or_default();
            for (name, p) in scenarios() {
                if !name.contains(&filt) { continue; }
                let o = render(&p);
                let bytes: Vec<u8> = o.iter().flat_map(|x| x.to_le_bytes()).collect();
                std::fs::File::create(format!("{}/{name}.f32", a[2])).unwrap().write_all(&bytes).unwrap();
            }
        }
        "compare" => {
            let mut worst = -999f64;
            let mut names: Vec<_> = std::fs::read_dir(&a[2]).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            names.sort();
            let rd = |p: String| -> Vec<f32> { std::fs::read(p).unwrap().chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() };
            let mut exact = 0;
            for n in &names {
                let (x, y) = (rd(format!("{}/{n}", a[2])), rd(format!("{}/{n}", a[3])));
                let (mut se, mut sd, mut md) = (0f64, 0f64, 0f64);
                let mut nonfinite = false;
                for (p, q) in x.iter().zip(&y) {
                    if !q.is_finite() { nonfinite = true; }
                    se += (*p as f64).powi(2); let d = (*p - *q) as f64; sd += d * d; md = md.max(d.abs());
                }
                if sd == 0.0 { exact += 1; continue; }
                let db = 10.0 * (sd / se.max(1e-30)).log10();
                let dbfs = 10.0 * (sd / x.len() as f64).log10();
                worst = worst.max(dbfs);
                println!("{n:32} diferença {db:7.1} dB do sinal, {dbfs:7.1} dBFS (pico {:6.1} dBFS){}", 20.0 * md.log10(), if nonfinite { " NÃO FINITO!" } else { "" });
            }
            println!("{} cenários, {} idênticos bit a bit; pior diferença {:.1} dBFS", names.len(), exact, worst);
        }
        "spectrum" => {
            // A/B quando o algoritmo muda de propósito (ex.: sobreamostragem): o atraso dos
            // filtros impede comparar amostra a amostra, então compara o espectro médio (Welch)
            // em bandas de 1/3 de oitava (40 Hz..20 kHz) e o volume total.
            let mut names: Vec<_> = std::fs::read_dir(&a[2]).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            names.sort();
            let rd = |p: String| -> Vec<f32> { std::fs::read(p).unwrap().chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() };
            let mut worst = (0f64, String::new());
            for n in &names {
                let (x, y) = (rd(format!("{}/{n}", a[2])), rd(format!("{}/{n}", a[3])));
                let (bx, lx) = bands(&x);
                let (by, ly) = (bands(&y).0, bands(&y).1);
                let mut maxd = 0f64;
                let mut at = 0.0;
                for (k, (p, q)) in bx.iter().zip(&by).enumerate() {
                    // só bandas com sinal (acima de -70 dBFS)
                    if p.0 > -70.0 || q.0 > -70.0 {
                        let d = q.0 - p.0;
                        if d.abs() > maxd.abs() { maxd = d; at = bx[k].1; }
                    }
                }
                let ld = ly - lx;
                if maxd.abs() > worst.0.abs() { worst = (maxd, n.clone()); }
                println!("{n:32} volume {ld:+6.2} dB; maior diferença de banda {maxd:+6.2} dB em {at:6.0} Hz");
            }
            println!("pior banda: {:+.2} dB ({})", worst.0, worst.1);
        }
        _ => {}
    }
}

/// Bandas de 1/3 de oitava ((dBFS, centro Hz)) do canal esquerdo + volume total (dBFS).
fn bands(x: &[f32]) -> (Vec<(f64, f64)>, f64) {
    let n = 8192;
    let sr = 48_000.0f64;
    let l: Vec<f32> = x.iter().step_by(2).copied().collect();
    let mut acc = vec![0f64; n / 2];
    let mut frames = 0;
    let mut i = 0;
    while i + n <= l.len() {
        let mut re: Vec<f32> = (0..n).map(|k| l[i + k] * (0.5 - 0.5 * (std::f32::consts::TAU * k as f32 / n as f32).cos())).collect();
        let mut im = vec![0f32; n];
        kv_nord::synth_engines::fft(&mut re, &mut im, false);
        for k in 0..n / 2 { acc[k] += (re[k] * re[k] + im[k] * im[k]) as f64; }
        frames += 1;
        i += n / 2;
    }
    let norm = 1.0 / (frames.max(1) as f64 * n as f64 * 0.375 * n as f64 / 2.0);
    let mut out = Vec::new();
    let mut c = 40.0f64;
    while c < 20_000.0 {
        let (lo, hi) = (c / 2f64.powf(1.0 / 6.0), c * 2f64.powf(1.0 / 6.0));
        let (k0, k1) = ((lo * n as f64 / sr) as usize, ((hi * n as f64 / sr) as usize).min(n / 2));
        let e: f64 = acc[k0..k1.max(k0 + 1)].iter().sum::<f64>() * norm;
        out.push((10.0 * e.max(1e-30).log10(), c));
        c *= 2f64.powf(1.0 / 3.0);
    }
    let tot = l.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / l.len().max(1) as f64;
    (out, 10.0 * tot.max(1e-30).log10())
}
