//! Mede o serrilhado (aliasing) e a distorção de cada estágio não linear do motor.
//!
//! Uso: kv-aliasing [nota MIDI, padrão 93 = 1760 Hz] [taxa, padrão 48000]
//!
//! Parte A (estágios do synth e dos efeitos): toca uma senoide limpa no synth, liga só o
//! estágio e mede a energia FORA dos harmônicos da nota (o que dobrou no Nyquist) e o THD
//! (harmônicos 2..20 sobre a fundamental), com a SOBREAMOSTRAGEM desligada, ECONÔMICA e MÁXIMA.
//! Parte B (pianos elétricos, clavinet, CP, órgão: parciais não harmônicos): renderiza a nota
//! na taxa pedida e a 4x a taxa e soma, banda a banda (até 20 kHz), o que a versão na taxa
//! pedida tem A MAIS que a de 4x: é o que dobrou (estimativa).
//! A parte B também passa cada motor do synth com o DRIVE no máximo (o pior caso de cada um).
//! Resultados em dB abaixo do sinal: quanto mais negativo, melhor (-80 dB ou menos = inaudível).
use kv_nord::engine::*;
use std::f64::consts::PI;

fn idx(name: &str) -> usize {
    (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false)).unwrap_or_else(|| panic!("{name}"))
}

fn fft(re: &mut [f64], im: &mut [f64]) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * PI / len as f64;
        for s in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (c, si) = ((ang * k as f64).cos(), (ang * k as f64).sin());
                let (a, b) = (s + k, s + k + len / 2);
                let tr = re[b] * c - im[b] * si;
                let ti = re[b] * si + im[b] * c;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len *= 2;
    }
}

/// Energia fora dos harmônicos de f0, em dB relativos à energia total (sem o DC).
pub fn alias_db(x: &[f32], f0: f64, sr: f64) -> f64 {
    alias_thd(x, f0, sr).0
}

/// Espectro de potência normalizado (soma = média quadrática), janela Blackman-Harris.
fn power(x: &[f32], n: usize) -> Vec<f64> {
    let off = x.len() - n;
    let mut re = vec![0f64; n];
    let mut im = vec![0f64; n];
    let mut sw = 0.0;
    for i in 0..n {
        let t = 2.0 * PI * i as f64 / n as f64;
        let w = 0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos();
        sw += w * w;
        re[i] = x[off + i] as f64 * w;
    }
    fft(&mut re, &mut im);
    (0..n / 2).map(|k| 2.0 * (re[k] * re[k] + im[k] * im[k]) / (n as f64 * sw)).collect()
}

/// (serrilhado, THD) em dB.
pub fn alias_thd(x: &[f32], f0: f64, sr: f64) -> (f64, f64) {
    let n = 1 << 16;
    let off = x.len() - n;
    let mut re = vec![0f64; n];
    let mut im = vec![0f64; n];
    for i in 0..n {
        // Blackman-Harris de 4 termos: lóbulos laterais em -92 dB
        let t = 2.0 * PI * i as f64 / n as f64;
        let w = 0.35875 - 0.48829 * t.cos() + 0.14128 * (2.0 * t).cos() - 0.01168 * (3.0 * t).cos();
        re[i] = x[off + i] as f64 * w;
    }
    fft(&mut re, &mut im);
    let bin = sr / n as f64;
    let (mut harm, mut alias) = (0f64, 0f64);
    let (mut fund, mut dist) = (0f64, 0f64);
    let mut picos: Vec<(f64, f64)> = Vec::new();
    for k in 3..n / 2 {
        let f = k as f64 * bin;
        if f < 30.0 {
            continue;
        }
        let p = re[k] * re[k] + im[k] * im[k];
        let h = (f / f0).round();
        // tolerância: 6 bins ou 0,4% (o DETUNE dos operadores do FM-X afasta os parciais uns Hz,
        // e isso não é serrilhado)
        if h >= 1.0 && (f - h * f0).abs() <= (6.0 * bin).max(0.004 * h * f0) {
            harm += p;
            if h == 1.0 {
                fund += p;
            } else if h <= 20.0 {
                dist += p;
            }
        } else {
            alias += p;
            picos.push((p, f));
        }
    }
    if std::env::var("KV_PICOS").is_ok() {
        picos.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (p, f) in picos.iter().take(6) {
            eprintln!("    {f:8.1} Hz {:6.1} dB", 10.0 * (p / harm).log10());
        }
    }
    (10.0 * (alias / (harm + alias).max(1e-30)).max(1e-30).log10(), 10.0 * (dist / fund.max(1e-30)).max(1e-30).log10())
}

fn main() {
    let note: u8 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(93);
    let sr: f64 = std::env::args().nth(2).and_then(|s| s.parse().ok()).unwrap_or(48_000.0);
    let f0 = 440.0 * 2f64.powf((note as f64 - 69.0) / 12.0);
    let base: &[(&str, f32)] = &[
        ("PianoOn", 0.0), ("SynthOn", 1.0), ("OrganOn", 0.0), ("Waveform", 4.0), ("OscCtrl", 0.0), ("FilterOn", 0.0),
        ("Analog", 0.0), ("SynthWarmth", 0.0), ("MasterWarmth", 0.0), ("VelAmp", 0.0), ("Release", 0.05),
    ];
    let cases: Vec<(&str, Vec<(&str, f32)>)> = vec![
        ("referência: senoide limpa (sem estágio)", vec![]),
        ("synth: serra polyBLEP (oscilador)", vec![("Waveform", 0.0)]),
        ("synth: pulso polyBLEP (OSC CTRL 0,5)", vec![("Waveform", 2.0), ("OscCtrl", 0.5)]),
        ("synth: serra com SYNC (OSC CTRL 0,5)", vec![("Waveform", 0.0), ("OscCtrl", 0.5)]),
        ("synth: serra com SYNC (OSC CTRL 0,3)", vec![("Waveform", 0.0), ("OscCtrl", 0.3)]),
        ("synth: serra com SYNC (OSC CTRL 0,83)", vec![("Waveform", 0.0), ("OscCtrl", 0.83)]),
        ("synth: DRIVE antes do filtro (FilterDrive 1)", vec![("FilterDrive", 1.0)]),
        ("synth: DRIVE médio (FilterDrive 0,4)", vec![("FilterDrive", 0.4)]),
        ("synth: filtro LADDER ressonante (2x interno)", vec![("FilterOn", 1.0), ("FilterType", 2.0), ("Cutoff", 6000.0), ("Resonance", 0.8)]),
        ("synth: filtro LP24 (saída com tanh)", vec![("FilterOn", 1.0), ("FilterType", 1.0), ("Cutoff", 6000.0), ("Resonance", 0.8)]),
        ("synth: filtro MS-20 LEVE (1x)", vec![("FilterOn", 1.0), ("FilterType", 7.0), ("Cutoff", 6000.0), ("Resonance", 0.8)]),
        ("synth: filtro MS-20 ALTA (2x)", vec![("FilterOn", 1.0), ("FilterType", 7.0), ("Cutoff", 6000.0), ("Resonance", 0.8), ("SynthFilterQuality", 1.0)]),
        ("synth: filtro MS-20 FIEL (2x)", vec![("FilterOn", 1.0), ("FilterType", 7.0), ("Cutoff", 6000.0), ("Resonance", 0.8), ("SynthFilterQuality", 2.0)]),
        ("synth: filtro DIODO LEVE (1x)", vec![("FilterOn", 1.0), ("FilterType", 11.0), ("Cutoff", 6000.0), ("Resonance", 0.8)]),
        ("synth: filtro DIODO FIEL (2x)", vec![("FilterOn", 1.0), ("FilterType", 11.0), ("Cutoff", 6000.0), ("Resonance", 0.8), ("SynthFilterQuality", 2.0)]),
        ("synth: CALOR (SynthWarmth 1, válvula)", vec![("SynthWarmth", 1.0)]),
        ("master: CALOR 1", vec![("MasterWarmth", 1.0)]),
        ("AMP do synth (válvula, drive 1)", vec![("SynthAmpOn", 1.0), ("SynthAmpType", 2.0), ("SynthDrive", 1.0)]),
        ("AMP do synth (SMALL, drive 0,5)", vec![("SynthAmpOn", 1.0), ("SynthAmpType", 0.0), ("SynthDrive", 0.5)]),
        ("AMP do synth (PEDAL OD, drive 1)", vec![("SynthAmpOn", 1.0), ("SynthAmpType", 6.0), ("SynthDrive", 1.0)]),
        ("AMP rig: pré válvula 12AX7 + britânico", vec![("SynthRigOn", 1.0), ("SynthRigPreType", 5.0), ("SynthRigAmpType", 2.0), ("SynthRigPreDrive", 1.0), ("SynthRigAmpGain", 1.0)]),
        ("AMP rig: pré transistor", vec![("SynthRigOn", 1.0), ("SynthRigPreType", 6.0), ("SynthRigPreDrive", 1.0)]),
        ("FITA (drive +12 dB)", vec![("TapeOn", 1.0), ("TapeDrive", 12.0)]),
        ("TRANSFORMADOR (drive +12 dB)", vec![("TrafoOn", 1.0), ("TrafoDrive", 12.0)]),
        ("DELAY com realimentação 0,9 (tanh)", vec![("SynthDelayOn", 1.0), ("SynthDelayFeedback", 0.9), ("SynthDelayMix", 0.5)]),
        ("FM 2 op (índice 0,6)", vec![("OscMode", 2.0), ("Waveform", 0.0), ("OscCtrl", 0.6)]),
        ("FM 4 op (1:2:3:4, ctrl 0,6)", vec![("OscMode", 8.0), ("Waveform", 1.0), ("Wavetable", 0.0), ("OscCtrl", 0.6)]),
        ("FM 4 op (1:2:3:4, ctrl 0,3)", vec![("OscMode", 8.0), ("Waveform", 1.0), ("Wavetable", 0.0), ("OscCtrl", 0.3)]),
        ("FM 4 op (1:2:3:4, ctrl 0,6, ANTI-SERRILHADO)", vec![("OscMode", 8.0), ("Waveform", 1.0), ("Wavetable", 0.0), ("OscCtrl", 0.6), ("Fm4AntiAlias", 1.0)]),
        ("FM 4 op (1:2:3:4, ctrl 0,3, ANTI-SERRILHADO)", vec![("OscMode", 8.0), ("Waveform", 1.0), ("Wavetable", 0.0), ("OscCtrl", 0.3), ("Fm4AntiAlias", 1.0)]),
        ("FM 4 op (alg 8 sem modulação, ctrl 0,6)", vec![("OscMode", 8.0), ("Waveform", 1.0), ("Wavetable", 7.0), ("OscCtrl", 0.6)]),
        ("FM-X 8 op (DX7, voz 1)", vec![("OscMode", 3.0)]),
        ("FM-X 8 op (voz 1, BRILHO +24)", vec![("OscMode", 3.0), ("FmBright", 24.0)]),
        ("PHASE DIST ressonante (ctrl 0,8)", vec![("OscMode", 4.0), ("Waveform", 4.0), ("OscCtrl", 0.8)]),
        ("PHASE DIST serra (ctrl 1)", vec![("OscMode", 4.0), ("Waveform", 0.0), ("OscCtrl", 1.0)]),
        ("PHASE DIST quadrada (ctrl 1)", vec![("OscMode", 4.0), ("Waveform", 1.0), ("OscCtrl", 1.0)]),
        ("PHASE DIST pulso (ctrl 1)", vec![("OscMode", 4.0), ("Waveform", 2.0), ("OscCtrl", 1.0)]),
        ("PHASE DIST senoide dupla (ctrl 1)", vec![("OscMode", 4.0), ("Waveform", 3.0), ("OscCtrl", 1.0)]),
        ("PHASE DIST ressonante (ctrl 1)", vec![("OscMode", 4.0), ("Waveform", 4.0), ("OscCtrl", 1.0)]),
        ("RING/AM serra (razão 4)", vec![("OscMode", 9.0), ("Waveform", 2.0), ("OscCtrl", 3.0 / 7.0)]),
        ("RING/AM quadradas (razão 4)", vec![("OscMode", 9.0), ("Waveform", 3.0), ("OscCtrl", 3.0 / 7.0)]),
        ("RING/AM senoides (razão 4)", vec![("OscMode", 9.0), ("Waveform", 0.0), ("OscCtrl", 3.0 / 7.0)]),
        ("synth: OSC 2 em ANEL (serra x quadrada)", vec![("Waveform", 0.0), ("Osc2Level", 1.0), ("Osc2Waveform", 4.0), ("Osc2Pitch", 12.0)]),
        ("iPD externo (ctrl 0,7)", vec![("OscMode", 14.0), ("Waveform", 3.0), ("OscCtrl", 0.7)]),
        ("WAVETABLE (tabela 17, ctrl 0,4)", vec![("OscMode", 1.0), ("Wavetable", 17.0), ("OscCtrl", 0.4)]),
        ("DCO (serra+pulso)", vec![("OscMode", 10.0), ("Waveform", 2.0)]),
        ("VCO SUB (serra + pulso, sem sub)", vec![("OscMode", 21.0), ("VcoSawLevel", 1.0), ("VcoPulseLevel", 1.0), ("SubLevel", 0.0)]),
        ("VCO SUB (pulso estreito, ctrl 1)", vec![("OscMode", 21.0), ("Waveform", 1.0), ("VcoSawLevel", 0.0), ("VcoPulseLevel", 1.0), ("OscCtrl", 1.0)]),
        ("VPM seno (razão 1, ctrl 0,6)", vec![("OscMode", 22.0), ("Waveform", 0.0), ("Wavetable", 0.0), ("OscCtrl", 0.6)]),
        ("VPM Chebyshev (razão 2, ctrl 1)", vec![("OscMode", 22.0), ("Waveform", 1.0), ("Wavetable", 1.0), ("OscCtrl", 1.0)]),
        ("VPM dobra (razão 1, ctrl 1)", vec![("OscMode", 22.0), ("Waveform", 2.0), ("Wavetable", 0.0), ("OscCtrl", 1.0)]),
        ("VPM corte, modulador serra (ctrl 1)", vec![("OscMode", 22.0), ("Waveform", 3.0), ("Wavetable", 16.0), ("OscCtrl", 1.0)]),
    ];
    println!("A) nota {note} ({f0:.0} Hz), {sr} Hz: serrilhado = energia fora dos harmônicos; THD = harmônicos 2..20");
    println!("{:45} {:>10} {:>10} {:>10} {:>10}", "", "desligada", "econômica", "máxima", "THD deslig.");
    for (name, extra) in cases {
        let (a1, t1) = alias_thd(&render(sr, note, base, &extra, 0.0, 90_000), f0, sr);
        let (a2, _) = alias_thd(&render(sr, note, base, &extra, 1.0, 90_000), f0, sr);
        let (a4, _) = alias_thd(&render(sr, note, base, &extra, 2.0, 90_000), f0, sr);
        println!("{name:45} {a1:7.1} dB {a2:7.1} dB {a4:7.1} dB {t1:7.1} dB");
    }
    // B) parciais não harmônicos: comparação com a mesma nota renderizada a 4x a taxa
    let only = |s: &str| -> Vec<(&'static str, f32)> {
        ["PianoOn", "SynthOn", "OrganOn"].iter().map(|n| (*n, if n.starts_with(s) { 1.0 } else { 0.0 })).collect()
    };
    let mut bcases: Vec<(&str, Vec<(&str, f32)>)> = vec![
        ("validação: synth serra (deve bater com a parte A)", { let mut v = only("Synth"); v.extend([("Waveform", 0.0), ("FilterOn", 0.0), ("Analog", 0.0), ("SynthWarmth", 0.0), ("MasterWarmth", 0.0)]); v }),
    ];
    for (m, n) in [(1.0, "Rhodes Mk1 modelado"), (2.0, "Rhodes Suitcase modelado"), (3.0, "Wurlitzer modelado"), (4.0, "Clavinet modelado"), (5.0, "CP-70 modelado"), (6.0, "CP-80 modelado"), (7.0, "Pianet T modelado"), (8.0, "piano de cauda modelado"), (9.0, "piano de armário modelado"), (10.0, "RMI Electra-Piano modelado"), (11.0, "Yamaha CP-30 modelado"), (12.0, "Roland EP-30 modelado")] {
        let mut v = only("Piano");
        v.extend([("PianoModel", m), ("PianoWarmth", 0.0), ("MasterWarmth", 0.0)]);
        bcases.push((n, v));
    }
    for (m, n) in [(0.0, "Órgão B3 (Leslie, drive 1)"), (1.0, "Órgão Vox (Leslie, drive 1)")] {
        let mut v = only("Organ");
        v.extend([("OrganModel", m), ("RotaryOn", 1.0), ("RotaryDrive", 1.0), ("OrganWarmth", 0.0), ("MasterWarmth", 0.0)]);
        bcases.push((n, v));
    }
    let syn = |x: &[(&'static str, f32)]| {
        let mut v = only("Synth");
        v.extend([("FilterOn", 0.0), ("Analog", 0.0), ("SynthWarmth", 0.0), ("MasterWarmth", 0.0), ("VelAmp", 0.0), ("OscCtrl", 0.0)]);
        v.extend_from_slice(x);
        v
    };
    // FM e anel com razões que não são inteiras: a parte A não separa harmônico de serrilhado
    // ficha por motor: cada motor do synth com OSC CTRL 0,5
    for (m, n) in ["ANALOG", "WAVETABLE", "FM 2 op", "FM-X", "PHASE DIST", "ADITIVO", "GRANULAR", "FÍSICO", "FM 4 op", "RING/AM", "DCO", "PPG", "VETOR", "LA", "iPD", "ENSEMBLE", "FORMANTES", "BANCO FILTROS", "ACOPLADOS", "RUÍDO", "RESSÍNTESE", "VCO SUB", "VPM"].iter().enumerate() {
        bcases.push((Box::leak(format!("motor {m:2} {n} (ctrl 0,5)").into_boxed_str()), syn(&[("OscMode", m as f32), ("OscCtrl", 0.5)])));
    }
    bcases.push(("FM 2 op (razão 3,5, ctrl 0,6)", syn(&[("OscMode", 2.0), ("Waveform", 4.0), ("OscCtrl", 0.6)])));
    bcases.push(("FM 2 op (razão 0,5, ctrl 1)", syn(&[("OscMode", 2.0), ("Waveform", 3.0), ("OscCtrl", 1.0)])));
    bcases.push(("FM 4 op (razões 4, ctrl 0,6)", syn(&[("OscMode", 8.0), ("Waveform", 4.0), ("Wavetable", 0.0), ("OscCtrl", 0.6)])));
    bcases.push(("RING/AM sino (ctrl 0,5)", syn(&[("OscMode", 9.0), ("Waveform", 4.0), ("OscCtrl", 0.5)])));
    bcases.push(("synth: OSC 2 em ANEL, quinta (serra x quadrada)", syn(&[("Waveform", 0.0), ("Osc2Level", 1.0), ("Osc2Waveform", 4.0), ("Osc2Pitch", 7.0)])));
    bcases.push(("synth: ANEL depois do filtro (2 kHz)", syn(&[("Waveform", 0.0), ("RingDepth", 1.0), ("RingSpeed", 2000.0)])));
    bcases.push(("synth: ANEL depois do filtro (2 kHz, env +1)", syn(&[("Waveform", 0.0), ("RingDepth", 1.0), ("RingSpeed", 2000.0), ("RingEnv", 1.0), ("FEnvOn", 1.0)])));
    bcases.push(("FM-X 8 op (KV Glass Bell)", syn(&[("OscMode", 3.0), ("FmPatch", 2.0)])));
    bcases.push(("FM-X 8 op (KV Wide Pad)", syn(&[("OscMode", 3.0), ("FmPatch", 4.0)])));
    // acrescentado em 21/12/2026 (plano mestre, seção 9): cada motor de novo com o DRIVE no máximo
    // (FilterDrive 1, o filtro ligado e aberto), o pior caso de serrilhado de cada um na nota aguda
    for (m, n) in ["ANALOG", "WAVETABLE", "FM 2 op", "FM-X", "PHASE DIST", "ADITIVO", "GRANULAR", "FÍSICO", "FM 4 op", "RING/AM", "DCO", "PPG", "VETOR", "LA", "iPD", "ENSEMBLE"].iter().enumerate() {
        bcases.push((Box::leak(format!("motor {m:2} {n} + DRIVE 1").into_boxed_str()), syn(&[("OscMode", m as f32), ("OscCtrl", 0.5), ("FilterOn", 1.0), ("Cutoff", 20_000.0), ("FilterDrive", 1.0)])));
    }
    println!();
    println!("B) nota {note}, {sr} Hz contra {} Hz: energia a mais na taxa normal (estimativa do que dobrou)", sr * 4.0);
    println!("{:50} {:>10} {:>10}", "", "desligada", "econômica");
    for (name, v) in bcases {
        let b = render(sr * 4.0, note, &v, &[], 0.0, 4 * 40_000.max((sr * 0.9) as usize));
        let pb = power(&b, 4 * (1 << 15));
        let mut cols = Vec::new();
        for lvl in [0.0f32, 1.0] {
            let a = render(sr, note, &v, &[], lvl, 40_000.max((sr * 0.9) as usize));
            cols.push(excess(&power(&a, 1 << 15), &pb, sr));
        }
        println!("{name:50} {:7.1} dB {:7.1} dB", cols[0], cols[1]);
    }
}

/// Energia a mais na taxa normal, contra a mesma nota a 4x a taxa (bandas de 1/6 de oitava de
/// 40 Hz a 20 kHz; só conta banda com pelo menos 3 dB a mais: diferença menor = o modelo não é
/// idêntico nas duas taxas, não serrilhado). `pa` com n = 2^15 pontos e `pb` com 4n.
fn excess(pa: &[f64], pb: &[f64], sr: f64) -> f64 {
    let n = 1usize << 15;
    let (mut extra, mut tot) = (0f64, 0f64);
    let mut lo = 40.0f64;
    while lo < 20_000.0 {
        let hi = (lo * 2f64.powf(1.0 / 6.0)).min(20_000.0);
        let band = |p: &[f64], nn: usize, rate: f64| -> f64 {
            let k0 = (lo * nn as f64 / rate) as usize;
            let k1 = (hi * nn as f64 / rate) as usize;
            p[k0..k1].iter().sum()
        };
        let (ea, eb) = (band(pa, n, sr), band(pb, 4 * n, sr * 4.0));
        if ea > 2.0 * eb {
            extra += ea - eb;
        }
        tot += ea;
        if std::env::var("KV_PICOS").is_ok() && ea > 2.0 * eb && ea > 1e-9 {
            eprintln!("    {lo:7.0}-{hi:7.0} Hz: normal {:6.1} dB, 4x {:6.1} dB", 10.0 * ea.log10(), 10.0 * eb.max(1e-30).log10());
        }
        lo = hi;
    }
    10.0 * (extra / tot.max(1e-30)).max(1e-30).log10()
}

/// Toca `note` (força 120) com os parâmetros e devolve o canal esquerdo.
fn render(sr: f64, note: u8, base: &[(&str, f32)], extra: &[(&str, f32)], os: f32, len: usize) -> Vec<f32> {
    let e = KvEngine::new(sr as f32);
    e.set_param(idx("OversampleMode"), os);
    for (k, v) in base.iter().chain(extra.iter()) {
        e.set_param(idx(k), *v);
    }
    let mut e = e;
    let (mut l, mut r) = (vec![0f32; 256], vec![0f32; 256]);
    e.note_on(note, 120);
    let mut x = Vec::with_capacity(len + 256);
    while x.len() < len {
        l.fill(0.0);
        r.fill(0.0);
        e.render_add(&mut l, &mut r);
        x.extend_from_slice(&l);
    }
    x
}
