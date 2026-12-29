//! Cenários fixos do `kv-golden` (renderiza e compara o som antes/depois de otimizar) e dos
//! testes que rodam o motor inteiro (por exemplo: nenhuma alocação na thread de áudio).
//! Mudar a lista muda as pastas de referência do `kv-golden`: só acrescentar no fim.

/// (nome, parâmetros) de cada cenário.
pub fn scenarios() -> Vec<(String, Vec<(String, f32)>)> {
    let mut v: Vec<(String, Vec<(String, f32)>)> = Vec::new();
    let only = |s: &str| -> Vec<(String, f32)> { ["PianoOn", "SynthOn", "OrganOn"].iter().map(|n| (n.to_string(), if n.starts_with(s) { 1.0 } else { 0.0 })).collect() };
    let add = |v: &mut Vec<(String, Vec<(String, f32)>)>, name: String, base: Vec<(String, f32)>, extra: &[(&str, f32)]| {
        let mut b = base; for (k, x) in extra { b.push((k.to_string(), *x)); } v.push((name, b));
    };
    // synth: ondas x filtros, unison, ctrl
    for w in 0..5 { for f in 0..5 { for (u, c) in [(0.0, 0.0), (3.0, 0.6)] {
        add(&mut v, format!("syn_w{w}_f{f}_u{u}_c{c}"), only("Synth"), &[("Waveform", w as f32), ("FilterType", f as f32), ("Unison", u), ("OscCtrl", c), ("Resonance", 0.7), ("Cutoff", 1200.0), ("FilterEnv", 0.5), ("Analog", 0.5), ("LfoAmount", 0.3), ("LfoDest", 2.0), ("VibMode", 1.0), ("VibDepth", 30.0), ("Glide", 0.1)]);
    }}}
    // formas MISC (ESAW, ESQUARE), sem e com OSC CTRL
    for w in 5..7 { for c in [0.0, 0.5] { add(&mut v, format!("syn_misc_w{w}_c{c}"), only("Synth"), &[("Waveform", w as f32), ("OscCtrl", c), ("Cutoff", 6000.0)]); } }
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
    for t in 0..7 { fxbase(&mut v, format!("fx_amp_{t}"), &[("SynthAmpOn", 1.0), ("SynthAmpType", t as f32), ("SynthDrive", 0.6), ("SynthBass", 4.0), ("SynthMid", -3.0), ("SynthTreble", 5.0)]); }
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
    v.push(("tudo".into(), all.clone()));
    // acrescentados em 19/12/2026 (PR #52): os motores do synth que faltavam, roubo de vozes,
    // valores no limite e tudo com todas as camadas (synth A-D)
    for m in [0, 10, 11, 12, 13, 14, 15] { add(&mut v, format!("syn_motor{m}"), only("Synth"), &[("OscMode", m as f32), ("OscCtrl", 0.5)]); }
    add(&mut v, "syn_roubo_poly4".into(), only("Synth"), &[("SynthPolyphony", 4.0), ("Unison", 3.0)]);
    add(&mut v, "syn_limites".into(), only("Synth"), &[("Resonance", 1.0), ("FilterDrive", 1.0), ("Cutoff", 20000.0), ("FilterEnv", 1.0), ("Unison", 3.0), ("OscCtrl", 1.0), ("Analog", 1.0)]);
    add(&mut v, "org_limites".into(), only("Organ"), &[("RotaryOn", 1.0), ("RotaryFast", 1.0), ("RotaryDrive", 1.0), ("OrganWarmth", 1.0), ("PercOn", 1.0)]);
    fxbase(&mut v, "fx_limites".into(), &[("SynthDelayOn", 1.0), ("SynthDelayFeedback", 0.95), ("SynthDelayMix", 1.0), ("SynthReverbOn", 1.0), ("SynthReverbMix", 1.0), ("SynthRigOn", 1.0), ("SynthRigPreDrive", 1.0), ("SynthRigAmpGain", 1.0), ("TapeOn", 1.0), ("TrafoOn", 1.0), ("MasterWarmth", 1.0)]);
    let mut camadas = all;
    for n in ["PianoLayerBOn", "SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn", "OrganLayerBOn"] { camadas.push((n.to_string(), 1.0)); }
    for n in ["SynBUnison", "SynCUnison", "SynDUnison"] { camadas.push((n.to_string(), 3.0)); }
    v.push(("tudo_camadas".into(), camadas));
    // acrescentados em 19/12/2026 (0.18.5): os instrumentos que faltavam. Pianos CP-70 e CP-80,
    // botões do piano, do Rhodes/Wurlitzer e do Clavinet, registros e percussão do órgão, e os
    // efeitos das cadeias do piano e do órgão (até aqui só a do synth era testada).
    let piano = |m: f32| { let mut b = only("Piano"); b.push(("PianoModel".into(), m)); b };
    for m in 5..7 { add(&mut v, format!("pno_m{m}"), only("Piano"), &[("PianoModel", m as f32), ("PianoWarmth", 0.5)]); }
    for m in 1..7 { add(&mut v, format!("pno_botoes{m}"), piano(m as f32), &[("PianoTimbre", 3.0), ("PianoDynComp", 2.0), ("PianoTouch", 2.0), ("PianoUnison", 2.0), ("PianoWidth", 0.5), ("PianoRelease", 1.0), ("PianoSoftRel", 1.0), ("PianoResonance", 1.0), ("PianoSoundboard", 1.0)]); }
    let ep = ["EpHardness", "EpBark", "EpPickup", "EpBell", "EpSustain", "EpBeat", "EpDamper", "EpNoise", "EpVariation"];
    for m in 1..4 { for (nome, x, eq) in [("max", 1.0f32, 12.0f32), ("min", 0.0, -12.0)] {
        let mut b = piano(m as f32); for k in ep { b.push((k.to_string(), x)); }
        b.push(("EpBass".into(), eq)); b.push(("EpTreble".into(), eq)); v.push((format!("pno_ep_{nome}{m}"), b));
    }}
    for c in [0, 1, 3] { add(&mut v, format!("pno_clav_capt{c}"), piano(4.0), &[("ClavPickup", c as f32)]); }
    for f in ["ClavBrilliant", "ClavTreble", "ClavMedium", "ClavSoft", "ClavMute"] { add(&mut v, format!("pno_clav_{}", f[4..].to_lowercase()), piano(4.0), &[(f, 1.0)]); }
    for c in 0..3 { add(&mut v, format!("pno_calor{c}"), piano(2.0), &[("PianoWarmth", 0.9), ("PianoWarmthChar", c as f32)]); }
    let regs: [[f32; 9]; 6] = [[8., 8., 8., 0., 0., 0., 0., 0., 0.], [8.; 9], [8., 0., 8., 0., 0., 0., 0., 0., 8.], [0., 0., 8., 8., 0., 0., 0., 0., 0.], [8., 0., 0., 0., 0., 0., 8., 8., 8.], [6., 8., 8., 6., 0., 0., 0., 0., 3.]];
    for (i, r) in regs.iter().enumerate() {
        let mut b = only("Organ"); for (j, x) in r.iter().enumerate() { b.push((format!("Drawbar{}", j + 1), *x)); } v.push((format!("org_reg{i}"), b));
    }
    for t in [0.0, 1.0] { for so in [0.0, 1.0] { for fa in [0.0, 1.0] {
        add(&mut v, format!("org_perc_t{t}_s{so}_f{fa}"), only("Organ"), &[("PercOn", 1.0), ("PercThird", t), ("PercSoft", so), ("PercFast", fa)]);
    }}}
    add(&mut v, "org_sem_clique".into(), only("Organ"), &[("OrganClick", 0.0)]);
    add(&mut v, "org_vazamento".into(), only("Organ"), &[("OrganLeak", 1.0)]);
    add(&mut v, "org_perc_nivel".into(), only("Organ"), &[("PercOn", 1.0), ("OrganPercLevel", 1.0), ("OrganPercDecay", 1.0)]);
    for m in 1..5 {
        let mut b = only("Organ"); b.push(("OrganModel".into(), m as f32)); for j in 1..10 { b.push((format!("Drawbar{j}"), 8.0)); } v.push((format!("org_cheio{m}"), b));
    }
    for c in 0..3 { add(&mut v, format!("org_calor{c}"), only("Organ"), &[("OrganWarmth", 0.9), ("OrganWarmthChar", c as f32)]); }
    for (sec, base) in [("Piano", piano(1.0)), ("Organ", only("Organ"))] {
        let pre = if sec == "Piano" { "pnofx" } else { "orgfx" };
        let fx = |v: &mut Vec<(String, Vec<(String, f32)>)>, nome: &str, extra: &[(&str, f32)]| {
            let mut b = base.clone(); for (k, x) in extra { b.push((format!("{sec}{k}"), *x)); } v.push((format!("{pre}_{nome}"), b));
        };
        for t in [0, 3, 6] { fx(&mut v, &format!("mod1_{t}"), &[("Mod1On", 1.0), ("Mod1Type", t as f32), ("Mod1Rate", 5.0), ("Mod1Amount", 0.7)]); }
        for t in [0, 3, 6] { fx(&mut v, &format!("mod2_{t}"), &[("Mod2On", 1.0), ("Mod2Type", t as f32), ("Mod2Rate", 1.5), ("Mod2Amount", 0.7)]); }
        for t in [1, 4] { fx(&mut v, &format!("amp_{t}"), &[("AmpOn", 1.0), ("AmpType", t as f32), ("Drive", 0.6), ("Bass", 4.0), ("Mid", -3.0), ("Treble", 5.0)]); }
        fx(&mut v, "comp", &[("CompOn", 1.0), ("CompAmount", 0.8)]);
        fx(&mut v, "delay", &[("DelayOn", 1.0), ("DelayTime", 230.0), ("DelayFeedback", 0.6), ("DelayMix", 0.5), ("DelayPingPong", 1.0)]);
        for t in [0, 3] { fx(&mut v, &format!("rev_{t}"), &[("ReverbOn", 1.0), ("ReverbType", t as f32), ("ReverbColor", 2.0), ("ReverbMix", 0.6)]); }
        fx(&mut v, "rig", &[("RigOn", 1.0), ("RigPreType", 2.0), ("RigAmpType", 3.0), ("RigMicType", 1.0), ("RigMicPos", 0.6), ("RigPreDrive", 0.6), ("RigAmpGain", 0.6)]);
    }
    // acrescentados em 21/12/2026: um cenário por algoritmo do FM (plano mestre, seção 9: "golden
    // por algoritmo"), para mexer no FM sem mudar o som sem querer. FM-X (8 op, DX7): os 40
    // algoritmos (FmAlgorithm 1-40; 0 = o do patch, que já é o syn_mode3). FM 4 op: os 8
    // algoritmos (Wavetable % 8) e os 7 conjuntos de formas de onda (Wavetable / 8).
    for a in 1..41 { add(&mut v, format!("syn_fmx_alg{a}"), only("Synth"), &[("OscMode", 3.0), ("FmAlgorithm", a as f32), ("OscCtrl", 0.5)]); }
    for a in 0..8 { add(&mut v, format!("syn_fm4_alg{a}"), only("Synth"), &[("OscMode", 8.0), ("Wavetable", a as f32), ("OscCtrl", 0.6)]); }
    for w in 1..8 { add(&mut v, format!("syn_fm4_ondas{w}"), only("Synth"), &[("OscMode", 8.0), ("Wavetable", (w * 8 + 2) as f32), ("OscCtrl", 0.6)]); }
    // modos novos (dez/2026): formantes, banco de filtros, acoplados e ruído, cada um em 2 formas
    for m in [16, 17, 18, 19] {
        for w in [0, 3] { add(&mut v, format!("syn_novo{m}_w{w}"), only("Synth"), &[("OscMode", m as f32), ("Waveform", w as f32), ("Wavetable", 3.0), ("OscCtrl", 0.5)]); }
    }
    // ressíntese: os 4 sons de fábrica com 32 parciais, o ao vivo (16) e o congelado
    for t in 0..4 { add(&mut v, format!("syn_ressintese_t{t}"), only("Synth"), &[("OscMode", 20.0), ("Waveform", 0.0), ("Wavetable", t as f32)]); }
    for w in [1, 4] { add(&mut v, format!("syn_ressintese_w{w}"), only("Synth"), &[("OscMode", 20.0), ("Waveform", w as f32), ("Wavetable", 0.0), ("OscCtrl", 0.3)]); }
    // acrescentados em 21/12/2026 (melhorias do Wavetable): glide e vibrato largo nos motores que
    // leem as wavetables (WAVETABLE, PPG e VETOR), nas tabelas em que a troca de mip dava degrau
    for (m, nome) in [(1, "wt"), (11, "ppg"), (12, "vetor")] {
        for t in [0, 44, 56] {
            add(&mut v, format!("syn_{nome}_glide_t{t}"), only("Synth"), &[("OscMode", m as f32), ("Wavetable", t as f32), ("OscCtrl", 1.0), ("Glide", 0.6)]);
            add(&mut v, format!("syn_{nome}_vib_t{t}"), only("Synth"), &[("OscMode", m as f32), ("Wavetable", t as f32), ("OscCtrl", 0.5), ("VibMode", 1.0), ("VibDepth", 100.0), ("VibRate", 6.0)]);
        }
    }
    // acrescentados em 21/12/2026 (FM 4 op por operador): níveis, razões próprias, envelopes por
    // operador e realimentação fixa, nos algoritmos 1 (cadeia) e 5 (dois pares); e na camada B
    for a in [0, 4] {
        let base = [("OscMode", 8.0), ("Wavetable", a as f32), ("OscCtrl", 0.6)];
        let mut x = |nome: &str, extra: &[(&str, f32)]| {
            let mut e: Vec<(&str, f32)> = base.to_vec();
            e.extend_from_slice(extra);
            add(&mut v, format!("syn_fm4op_{nome}_a{a}"), only("Synth"), &e);
        };
        x("niveis", &[("Fm4Op1Level", 0.8), ("Fm4Op2Level", 0.5), ("Fm4Op3Level", 0.3), ("Fm4Op4Level", 0.7)]);
        x("razoes", &[("Fm4Op1Ratio", 1.0), ("Fm4Op2Ratio", 3.5), ("Fm4Op3Ratio", 0.5), ("Fm4Op4Ratio", 7.0)]);
        x("envelopes", &[("Fm4Op2Attack", 0.05), ("Fm4Op2Decay", 0.4), ("Fm4Op2Sustain", 0.2), ("Fm4Op4Decay", 0.15), ("Fm4Op3Attack", 0.3)]);
        x("fb_fixa", &[("Fm4Feedback", 1.0)]);
        x("fb_quase_zero", &[("Fm4Feedback", 0.01)]);
    }
    add(&mut v, "syn_fm4op_camadaB".into(), only("Synth"), &[("SynthLayerAOn", 0.0), ("SynthLayerBOn", 1.0), ("SynBOscMode", 8.0), ("SynBWavetable", 0.0), ("SynBOscCtrl", 0.6), ("SynBFm4Op2Ratio", 2.0), ("SynBFm4Op2Decay", 0.3)]);
    // acrescentados em 21/12/2026 (PHASE DIST): as 5 formas com o DCW no máximo (a subida mais curta
    // e a ressonância mais alta, que serrilhavam nas notas agudas), o DCW pelo envelope
    // (EnvOscCtrl) e a ressonante com a SOBREAMOSTRAGEM
    for w in 0..5 { add(&mut v, format!("syn_pd_w{w}_dcw1"), only("Synth"), &[("OscMode", 4.0), ("Waveform", w as f32), ("OscCtrl", 1.0)]); }
    for w in [0, 4] { add(&mut v, format!("syn_pd_w{w}_envdcw"), only("Synth"), &[("OscMode", 4.0), ("Waveform", w as f32), ("OscCtrl", 0.2), ("EnvOscCtrl", 0.8), ("FEnvOn", 1.0), ("FEnvDecay", 0.6), ("FEnvSustain", 0.2)]); }
    for o in [1.0, 2.0] { add(&mut v, format!("syn_pd_reso_os{o}"), only("Synth"), &[("OscMode", 4.0), ("Waveform", 4.0), ("OscCtrl", 0.9), ("OversampleMode", o)]); }
    // acrescentados em 21/12/2026 (DCO e ENSEMBLE): as 5 formas do DCO com o pulso largo e estreito
    // (OSC CTRL = PWM) e com o LFO no PWM; as 5 do ENSEMBLE com o ensemble no máximo
    for w in 0..5 { for c in [0.0, 1.0] { add(&mut v, format!("syn_dco_w{w}_c{c}"), only("Synth"), &[("OscMode", 10.0), ("Waveform", w as f32), ("OscCtrl", c)]); } }
    add(&mut v, "syn_dco_pwm_lfo".into(), only("Synth"), &[("OscMode", 10.0), ("Waveform", 1.0), ("OscCtrl", 0.5), ("LfoDest", 2.0), ("LfoAmount", 0.6), ("LfoRate", 0.8)]);
    for w in 0..5 { add(&mut v, format!("syn_ens_w{w}"), only("Synth"), &[("OscMode", 15.0), ("Waveform", w as f32), ("OscCtrl", 1.0)]); }
    // acrescentados em 21/12/2026 (refino dos motores, pedido do Kalvin: "mais parâmetros no
    // kv-golden"): cada forma (0-4) de cada motor que ainda não tinha cenário por forma, com o OSC
    // CTRL baixo e alto; o ANALOG com SYNC em razões inteiras e não inteiras e o OSC 2; o FM 4 op
    // com o ANTI-SERRILHADO
    for (m, nome) in [(5, "aditivo"), (6, "granular"), (7, "fisico"), (9, "ringam"), (11, "ppg"), (12, "vetor"), (13, "la"), (14, "ipd"), (16, "formantes"), (17, "bancofiltros"), (18, "acoplados"), (19, "ruido")] {
        for w in 0..5 { for c in [0.1, 0.9] {
            add(&mut v, format!("syn_{nome}_w{w}_c{c}"), only("Synth"), &[("OscMode", m as f32), ("Waveform", w as f32), ("Wavetable", 9.0), ("OscCtrl", c)]);
        }}
    }
    for c in [0.3, 0.5, 0.83] { add(&mut v, format!("syn_sync_c{c}"), only("Synth"), &[("Waveform", 0.0), ("OscCtrl", c)]); }
    for w in 0..5 { add(&mut v, format!("syn_osc2_w{w}"), only("Synth"), &[("Waveform", 0.0), ("Osc2Level", 0.8), ("Osc2Waveform", w as f32), ("Osc2Pitch", 7.0), ("Osc2Detune", 8.0)]); }
    for a in [0, 4, 7] { for c in [0.3, 0.6] { add(&mut v, format!("syn_fm4_aa_a{a}_c{c}"), only("Synth"), &[("OscMode", 8.0), ("Waveform", 1.0), ("Wavetable", a as f32), ("OscCtrl", c), ("Fm4AntiAlias", 1.0)]); } }
    // acrescentados em 21/12/2026: roteiros (pedal, nota repetida, força, pontas do teclado,
    // staccato, trilo, acordes) e o piano de amostras com o banco de teste. Ver `ROTEIROS`.
    let rot = |r: usize| (ROTEIRO, r as f32);
    // piano de amostras (PianoModel 0) com o banco de teste, em todos os roteiros
    let amostras = || { let mut b = only("Piano"); b.push(("PianoModel".into(), 0.0)); b.push((BANCO.into(), 1.0)); b };
    for (r, nome) in ROTEIROS.iter().enumerate() { add(&mut v, format!("pno_amostras_{nome}"), amostras(), &[rot(r)]); }
    // botões e EDITAR do piano de amostras, um de cada vez (pedal: os que dependem do pedal)
    for t in [0, 2, 3, 4] { add(&mut v, format!("pno_amostras_timbre{t}"), amostras(), &[("PianoTimbre", t as f32), rot(3)]); }
    for d in 1..4 { add(&mut v, format!("pno_amostras_dyncomp{d}"), amostras(), &[("PianoDynComp", d as f32), rot(3)]); }
    for t in [0, 2] { add(&mut v, format!("pno_amostras_toque{t}"), amostras(), &[("PianoTouch", t as f32), rot(3)]); }
    for u in 1..4 { add(&mut v, format!("pno_amostras_unison{u}"), amostras(), &[("PianoUnison", u as f32)]); }
    let pedal: &[(&str, &[f32])] = &[
        ("PianoStrRes", &[0.0]), ("PianoSoftRel", &[1.0]), ("PianoPedalNoise", &[0.0, 1.0]), ("PianoResonance", &[0.0, 1.0]),
        ("PianoRelease", &[0.0, 1.0]), ("PianoReleaseNoise", &[0.0, 1.0]), ("PianoSustain", &[0.2]), ("PianoWidth", &[0.0]),
        ("PianoSoundboard", &[0.0, 1.0]),
    ];
    for (k, xs) in pedal { for x in *xs { add(&mut v, format!("pno_amostras_{}{x}", k[5..].to_lowercase()), amostras(), &[(k, *x), rot(1)]); } }
    for c in 0..3 { add(&mut v, format!("pno_amostras_calor{c}"), amostras(), &[("PianoWarmth", 0.9), ("PianoWarmthChar", c as f32), rot(7)]); }
    add(&mut v, "pno_amostras_divisao".into(), amostras(), &[("PianoKeyLow", 48.0), ("PianoKeyHigh", 72.0), ("PianoOctave", 1.0), ("PianoGain", 1.3), ("PianoPan", -0.5)]);
    // modelos de piano (Rhodes Mk1, Suitcase, Wurlitzer, Clavinet, CP-70, CP-80) em cada roteiro novo
    for m in 1..7 { for r in 1..ROTEIROS.len() { add(&mut v, format!("pno_m{m}_{}", ROTEIROS[r]), only("Piano"), &[("PianoModel", m as f32), rot(r)]); } }
    // EDITAR do Rhodes/Wurlitzer um botão de cada vez (até aqui só todos no máximo ou no mínimo)
    let ep = ["EpHardness", "EpBark", "EpPickup", "EpBell", "EpSustain", "EpBeat", "EpDamper", "EpNoise", "EpVariation"];
    for m in 1..4 { for k in ep { for x in [0.0f32, 1.0] {
        add(&mut v, format!("pno_m{m}_{}{x}", k[2..].to_lowercase()), only("Piano"), &[("PianoModel", m as f32), (k, x), rot(if k == "EpDamper" { 5 } else { 3 })]);
    }}}
    for m in 1..4 { for (b, t) in [(12.0f32, -12.0f32), (-12.0, 12.0)] { add(&mut v, format!("pno_m{m}_eq{b}_{t}"), only("Piano"), &[("PianoModel", m as f32), ("EpBass", b), ("EpTreble", t)]); } }
    // a camada B do piano (o mesmo banco), com o efeito próprio da camada
    add(&mut v, "pno_amostras_camadaB".into(), amostras(), &[("PianoLayerBOn", 1.0), ("PianoLayerBGain", 0.8), ("PianoBMod1On", 1.0), ("PianoBMod1Type", 2.0), rot(1)]);
    // o resto da cadeia do piano que nenhum cenário mexia (kv-golden cobertura Piano)
    add(&mut v, "pno_amostras_cadeia".into(), amostras(), &[("PianoCompOn", 1.0), ("PianoCompFast", 1.0), ("PianoAmpOn", 1.0), ("PianoAmpType", 1.0), ("PianoMid", 6.0), ("PianoMidFreq", 3000.0), ("PianoBassMono", 0.0), ("PianoMod1On", 1.0), ("PianoModTrig", 1.0), rot(2)]);
    add(&mut v, "pno_amostras_rig_mix".into(), amostras(), &[("PianoRigOn", 1.0), ("PianoRigPreType", 1.0), ("PianoRigAmpType", 1.0), ("PianoRigPreTone", 0.5), ("PianoRigPreMix", 0.5), ("PianoRigAmpMix", 0.5), ("PianoRigMicMix", 0.5), ("PianoRigLevel", -6.0), rot(7)]);
    add(&mut v, "pno_amostras_camadas".into(), amostras(), &[("PianoLayerAOn", 1.0), ("PianoLayerAGain", 0.7), ("PianoLayerBOn", 1.0), ("PianoLayerCOn", 1.0), ("PianoLayerCGain", 1.2), ("PianoFxLayers", 1.0), rot(5)]);
    add(&mut v, "pno_amostras_camadaB_fx".into(), amostras(), &[("PianoLayerBOn", 1.0), ("PianoBMod1On", 1.0), ("PianoBMod1Rate", 3.0), ("PianoBMod1Amount", 0.6), ("PianoBMod2On", 1.0), ("PianoBMod2Type", 3.0), ("PianoBAmpOn", 1.0), ("PianoBAmpType", 4.0), ("PianoBDrive", 0.5), ("PianoBBass", 3.0), ("PianoBMid", -3.0), ("PianoBTreble", 3.0), ("PianoBMidFreq", 2000.0), ("PianoBCompOn", 1.0), ("PianoBCompFast", 1.0), ("PianoBDelayOn", 1.0), ("PianoBDelayTime", 200.0), ("PianoBDelayFeedback", 0.5), ("PianoBDelayMix", 0.4), ("PianoBDelayPingPong", 1.0), ("PianoBReverbOn", 1.0), ("PianoBReverbType", 3.0), ("PianoBReverbMix", 0.4), ("PianoBReverbColor", 2.0), ("PianoBModTrig", 1.0), rot(1)]);
    // synth e órgão nos roteiros que podem mudar o som deles (pedal, trilo, acordes)
    for r in [1usize, 2, 6, 7] { add(&mut v, format!("syn_{}", ROTEIROS[r]), only("Synth"), &[rot(r)]); }
    for r in [1usize, 7] { add(&mut v, format!("syn_fmx_{}", ROTEIROS[r]), only("Synth"), &[("OscMode", 3.0), rot(r)]); }
    for r in [2usize, 6, 7] { add(&mut v, format!("org_{}", ROTEIROS[r]), only("Organ"), &[rot(r)]); }
    // ANO / MODELO (0.28.0): cada variante do Rhodes, do Wurlitzer e do Clavinet na dinâmica
    // (o Piano Bass no arpejo, que tem notas graves); algumas também no Suitcase e nos acordes
    for n in 1..crate::ep::RHODES_VARIANTES.len() { add(&mut v, format!("pno_rhodes_var{n}"), only("Piano"), &[("PianoModel", 1.0), ("RhodesVariant", n as f32), rot(if n == 8 { 0 } else { 3 })]); }
    for n in [1usize, 4, 7] { add(&mut v, format!("pno_suitcase_var{n}_acordes"), only("Piano"), &[("PianoModel", 2.0), ("RhodesVariant", n as f32), rot(7)]); }
    for n in 1..crate::ep::WURLI_VARIANTES.len() { add(&mut v, format!("pno_wurli_var{n}"), only("Piano"), &[("PianoModel", 3.0), ("WurliVariant", n as f32), rot(3)]); }
    for n in 1..crate::clav::CLAV_VARIANTES.len() { add(&mut v, format!("pno_clav_var{n}"), only("Piano"), &[("PianoModel", 4.0), ("ClavVariant", n as f32), rot(3)]); }
    add(&mut v, "pno_clav_var4_pedal".into(), only("Piano"), &[("PianoModel", 4.0), ("ClavVariant", 4.0), rot(1)]);
    // VOLUME DA SAIDA (0.31.0): o reforço geral no piano baixo e no órgão alto (a proteção age)
    add(&mut v, "saida_6db_rhodes".into(), only("Piano"), &[("PianoModel", 1.0), ("OutputBoost", 6.0), rot(7)]);
    add(&mut v, "saida_12db_b3".into(), only("Organ"), &[("OutputBoost", 12.0), rot(7)]);
    // REALISMO (0.32.0): as cópias dos lados em cada motor, os elétricos medidos e o estágio da mixagem
    for m in 0..21 { add(&mut v, format!("real_syn{m}"), only("Synth"), &[("OscMode", m as f32), ("Realism", 1.0), rot(m)]); }
    add(&mut v, "real_flauta".into(), only("Synth"), &[("OscMode", 7.0), ("Waveform", 2.0), ("Realism", 1.0), rot(3)]);
    for m in 1..7 { add(&mut v, format!("real_pno{m}"), only("Piano"), &[("PianoModel", m as f32), ("Realism", 1.0), rot(m)]); }
    add(&mut v, "real_b3".into(), only("Organ"), &[("Realism", 1.0), rot(2)]);
    // ARPEJADOR no FM-X (0.32.5): uma nota por vez, acorde inteiro, acorde cortado e com o pedal
    for (nome, modo, r) in [("up", 1.0, 0usize), ("poly", 5.0, 7), ("gate", 6.0, 7), ("pedal", 3.0, 1)] {
        add(&mut v, format!("syn_fmx_arp_{nome}"), only("Synth"), &[("OscMode", 3.0), ("ArpMode", modo), ("ArpRate", 240.0), ("ArpRange", 2.0), rot(r)]);
    }
    // DESENHO do editor de arpejo (0.33.0): baixo ligado, acorde, repetir, altura e chance
    let desenho: Vec<(String, f32)> = {
        use crate::synth::ArpPasso as P;
        let p: [(u32, u32, u32, u32, u32, i32, u32); 8] = [
            (1 << 8 | 1, 95, 1, 4, 18, 0, 100), (1 << 2, 60, 1, 0, 12, 0, 100), (1 << 3, 70, 2, 0, 12, 0, 60), (0, 80, 1, 0, 16, 0, 100),
            (1 << 9, 80, 1, 0, 12, 0, 100), (1 << 4, 85, 1, 0, 18, 12, 100), (1 << 1 | 1 << 5, 70, 4, 0, 19, -5, 100), (1 << 2, 55, 1, 0, 40, 0, 70),
        ];
        p.iter().enumerate().flat_map(|(i, &(l, v, r, b, d, a, c))| [(format!("ArpStepNotes{}", i + 1), P::notas(l, v, r, b)), (format!("ArpStepShape{}", i + 1), P::forma(d, a, c))]).collect()
    };
    for (nome, motor, modo) in [("syn_arp_desenho", 0.0, 1.0), ("syn_arp_desenho_rnd", 9.0, 4.0), ("syn_fmx_arp_desenho", 3.0, 2.0)] {
        let mut b = only("Synth");
        b.extend([("OscMode", motor), ("ArpMode", modo), ("ArpRate", 240.0), ("ArpRange", 2.0), ("ArpPattern", 9.0), ("ArpPatternLength", 8.0), rot(7)].map(|(k, x)| (k.to_string(), x)));
        b.extend(desenho.iter().cloned());
        v.push((nome.into(), b));
    }
    // o arpejo dos teclados Nord: linha ORDEM com ZIGZAG e oitava quebrada, POLY com inversões e
    // GATE macio, com acento e pan por passo, no synth e no FM-X
    for (nome, motor, modo, dureza) in [("syn_arp_nord_ordem", 0.0, 1.0, 1.0), ("syn_arp_nord_poly", 1.0, 5.0, 1.0), ("syn_arp_nord_gate", 0.0, 6.0, 0.4), ("syn_fmx_arp_nord_gate", 3.0, 6.0, 1.0), ("syn_fmx_arp_nord_ordem", 3.0, 3.0, 1.0)] {
        use crate::synth::ArpPasso as P;
        let mut b = only("Synth");
        b.extend([("OscMode", motor), ("ArpMode", modo), ("ArpRate", 240.0), ("ArpRange", 2.5), ("ArpPattern", 9.0), ("ArpPatternLength", 7.0), ("ArpZigzag", 1.0), ("ArpPolyDir", 2.0), ("ArpGateHard", dureza), rot(7)].map(|(k, x)| (k.to_string(), x)));
        for (i, (toca, vol, dura, pan)) in [(true, 100, 10, 50), (true, 75, 20, 0), (false, 75, 10, 50), (true, 75, 18, 100), (true, 100, 10, 50), (true, 75, 10, 50), (true, 75, 20, 30)].into_iter().enumerate() {
            b.push((format!("ArpStepNotes{}", i + 1), P::notas(0, vol, 1, 0)));
            b.push((format!("ArpStepShape{}", i + 1), P::forma(dura, 0, 100)));
            b.push((format!("ArpStepExtra{}", i + 1), P::extra(toca, pan)));
        }
        v.push((nome.into(), b));
    }
    // os recursos da 0.34.0: ordens e divisões novas, suingue, escala, acorde por tecla, brilho,
    // deslize, atraso, condição, faixas de tamanho próprio, 32 passos, GROUP e espalhar
    let completo = |v: &mut Vec<(String, Vec<(String, f32)>)>, nome: &str, motor: f32, base: &[(&str, f32)]| {
        use crate::synth::ArpPasso as P;
        let mut b = only("Synth");
        b.extend([("OscMode", motor), ("ArpRate", 240.0), ("ArpRange", 2.0), rot(7)].map(|(k, x)| (k.to_string(), x)));
        b.extend(base.iter().map(|&(k, x)| (k.to_string(), x)));
        for i in 0..32 {
            let extra = P::extra(true, 50) + P::extra2([0, 24, -30, 40][i % 4], i % 3 == 2, [0, 0, 5][i % 3], [0, 0, 0, 1, 2][i % 5]);
            b.push((format!("ArpStepExtra{}", i + 1), extra));
        }
        v.push((nome.into(), b));
    };
    for (m, motor) in [("syn", 0.0), ("syn_fmx", 3.0)] {
        completo(&mut v, &format!("{m}_arp_tudo"), motor, &[("ArpMode", 11.0), ("ArpPattern", 9.0), ("ArpPatternLength", 32.0), ("ArpSwing", 0.4), ("ArpScale", 2.0), ("ArpLenBright", 3.0), ("ArpPlayDir", 2.0)]);
        completo(&mut v, &format!("{m}_arp_acorde"), motor, &[("ArpMode", 5.0), ("ArpPattern", 9.0), ("ArpPatternLength", 8.0), ("ArpChord", 9.0), ("ArpStrum", 0.6), ("ArpShift", 5.0), ("ArpShiftTimes", 2.0)]);
        completo(&mut v, &format!("{m}_arp_ritmo"), motor, &[("ArpMode", 14.0), ("ArpPattern", 3.0), ("ArpPatternLength", 16.0), ("ArpSyncMode", 14.0), ("ArpTrigger", 2.0), ("ArpHuman", 0.5), ("ArpLength", 1.5)]);
    }
    completo(&mut v, "syn_arp_grupo", 9.0, &[("ArpMode", 8.0), ("ArpGroup", 1.0), ("SynthLayerBOn", 1.0), ("SynBOscMode", 3.0), ("SynBArpMode", 2.0), ("ArpPattern", 9.0), ("ArpPatternLength", 12.0)]);
    // TROCAS (0.32.4): o parâmetro muda com notas soando ("Nome@segundos"). Até aqui cada cenário
    // começava com tudo ajustado, e os erros da revisão do SIMD só apareciam na passagem de um som
    // para o outro.
    let troca = |v: &mut Vec<(String, Vec<(String, f32)>)>, name: &str, base: &[(&str, f32)], mud: &[(&str, f64, f32)]| {
        let mut b = only("Synth");
        for (k, x) in base { b.push((k.to_string(), *x)); }
        for (k, t, x) in mud { b.push((format!("{k}@{t:.3}"), *x)); }
        v.push((format!("troca_{name}"), b));
    };
    // um valor depois do outro, a cada `passo` segundos (o primeiro já no começo)
    let fila = |k: &'static str, vals: &[u8], passo: f64| -> Vec<(&'static str, f64, f32)> { vals.iter().enumerate().map(|(i, x)| (k, 0.05 + passo * i as f64, *x as f32)).collect() };
    // os quatro casos que falhavam
    let spin = [("SynthMod2On", 1.0), ("SynthMod2Type", 4.0), ("SynthMod2Rate", 0.9), ("SynthMod2Amount", 0.7), rot(7)];
    troca(&mut v, "spin_ensemble", &spin, &[("SynthMod2Type", 0.7, 5.0)]);
    for m in [2.0, 10.0, 14.0] {
        troca(&mut v, &format!("realismo_motor{m}"), &[("OscMode", m), ("OversampleMode", 1.0), ("SynthPolyphony", 6.0), rot(7)], &[("Realism", 0.6, 1.0), ("Realism", 1.4, 0.0), ("Realism", 1.7, 0.5)]);
    }
    troca(&mut v, "formantes_banco", &[("OscMode", 16.0), ("Release", 1.0), rot(5)], &[("OscMode", 1.6, 17.0)]);
    for w in 0..5 {
        troca(&mut v, &format!("fisico_agudo{w}"), &[("OscMode", 7.0), ("Waveform", w as f32), ("OscCtrl", 0.0), ("SynthOctave", 2.0), ("Transpose", 12.0), rot(4)], &[("OscCtrl", 0.4, 1.0), ("Bend", 1.1, 1.0), ("OscCtrl", 1.4, 0.0)]);
    }
    // as outras passagens: cada tipo de efeito, motor, filtro e onda para o seguinte, com som
    let liga = [("SynthMod1On", 1.0), ("SynthMod2On", 1.0), ("SynthAmpOn", 1.0), ("SynthReverbOn", 1.0), ("SynthMod1Amount", 0.7), ("SynthMod2Amount", 0.7), ("SynthDrive", 0.6), ("SynthReverbMix", 0.4), ("Cutoff", 4000.0), rot(7)];
    troca(&mut v, "mod1", &liga, &fila("SynthMod1Type", &[0, 3, 1, 4, 2, 5, 3, 6, 4, 0], 0.25));
    troca(&mut v, "mod2", &liga, &fila("SynthMod2Type", &[0, 5, 1, 4, 5, 2, 3, 6, 5, 4, 0], 0.22));
    troca(&mut v, "amp", &liga, &fila("SynthAmpType", &[0, 4, 1, 5, 2, 6, 3, 0], 0.3));
    troca(&mut v, "reverb", &liga, &fila("SynthReverbType", &[0, 3, 1, 4, 2, 5, 0], 0.35));
    troca(&mut v, "motores_a", &[rot(7)], &fila("OscMode", &[0, 1, 2, 4, 5, 6, 7, 8, 9, 10], 0.22));
    troca(&mut v, "motores_b", &[rot(7)], &fila("OscMode", &[20, 19, 18, 17, 16, 15, 14, 13, 12, 11, 3], 0.2));
    troca(&mut v, "filtros", &[("Resonance", 0.7), ("Cutoff", 1500.0), ("FilterEnv", 0.4), rot(7)], &fila("FilterType", &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13], 0.16));
    troca(&mut v, "ondas", &[("OscCtrl", 0.5), rot(7)], &fila("Waveform", &[0, 1, 2, 3, 4, 5, 6, 0], 0.28));
    troca(&mut v, "unison", &[("OscCtrl", 0.3), rot(7)], &fila("Unison", &[0, 3, 1, 2, 0, 3], 0.35));
    troca(&mut v, "sobreamostragem", &[("OscMode", 14.0), ("FilterDrive", 0.5), rot(7)], &fila("OversampleMode", &[0, 1, 2, 0, 2, 1], 0.35));
    // MONO e GRAVE MONO do master (0.36.0): ligados do começo e ligando/desligando com notas soando
    fxbase(&mut v, "master_mono".into(), &[("MasterMonoOn", 1.0), ("MasterMod2On", 1.0), ("MasterMod2Type", 4.0), ("MasterReverbOn", 1.0)]);
    fxbase(&mut v, "master_grave_mono".into(), &[("MasterBassMonoHz", 150.0), ("MasterMod2On", 1.0), ("MasterMod2Type", 4.0), ("MasterReverbOn", 1.0)]);
    troca(&mut v, "master_mono_troca", &[("MasterMod2On", 1.0), ("MasterMod2Type", 4.0), rot(7)], &[("MasterMonoOn", 0.4, 1.0), ("MasterBassMonoHz", 0.8, 300.0), ("MasterMonoOn", 1.2, 0.0), ("MasterBassMonoHz", 1.6, 0.0)]);
    cobertura(&mut v);
    // Hohner Pianet T (0.41.0): palhetas medidas nas gravações do Greg Sullivan, em cada roteiro,
    // com o REALISMO, com o EDITAR no mínimo e no máximo e com o abafador (solta tudo)
    add(&mut v, "pno_m7".into(), only("Piano"), &[("PianoModel", 7.0), ("PianoWarmth", 0.5)]);
    for r in 0..ROTEIROS.len() { add(&mut v, format!("pno_m7_{}", ROTEIROS[r]), only("Piano"), &[("PianoModel", 7.0), rot(r)]); }
    add(&mut v, "real_pno7".into(), only("Piano"), &[("PianoModel", 7.0), ("Realism", 1.0), rot(7)]);
    for k in ["EpHardness", "EpBark", "EpBell", "EpDamper"] { for x in [0.0f32, 1.0] {
        add(&mut v, format!("pno_m7_{}{x}", k[2..].to_lowercase()), only("Piano"), &[("PianoModel", 7.0), (k, x), rot(if k == "EpDamper" { 5 } else { 3 })]);
    }}
    // sons de fábrica do synth novos na 0.42.0 (Voyager, Sub 37, Taurus, Memorymoog, Polymoog...)
    for (nome, ps) in FABRICA_042 { add(&mut v, nome.to_string(), only("Synth"), ps); }
    // piano de cauda e de armário calculados (modelos 8 e 9)
    for (m, nm) in [(8.0f32, "8"), (9.0, "9")] {
        add(&mut v, format!("pno_m{nm}"), only("Piano"), &[("PianoModel", m), ("PianoWarmth", 0.5)]);
        for r in 0..ROTEIROS.len() { add(&mut v, format!("pno_m{nm}_{}", ROTEIROS[r]), only("Piano"), &[("PianoModel", m), rot(r)]); }
        add(&mut v, format!("real_pno{nm}"), only("Piano"), &[("PianoModel", m), ("Realism", 1.0), rot(7)]);
        for k in ["EpHardness", "EpBell", "EpPickup", "EpDamper", "EpBeat", "EpSustain"] { for x in [0.0f32, 1.0] {
            add(&mut v, format!("pno_m{nm}_{}{x}", k[2..].to_lowercase()), only("Piano"), &[("PianoModel", m), (k, x), rot(if k == "EpDamper" { 5 } else { 3 })]);
        }}
        add(&mut v, format!("pno_m{nm}_unacorda"), only("Piano"), &[("PianoModel", m), rot(7), (CONTROLES, 16.0)]);
        add(&mut v, format!("pno_m{nm}_sostenuto"), only("Piano"), &[("PianoModel", m), rot(0), (CONTROLES, 32.0)]);
    }
    // Acústicos 2 na cauda e no armário: cordas soltas (STR RES e RESONANCE), tampo, ruído do
    // pedal e da tecla, com o roteiro do pedal (tem meio pedal) ou o staccato; e a RESONANCE
    // mudando com o pedal pisado
    for (m, nm) in [(8.0f32, "8"), (9.0, "9")] {
        add(&mut v, format!("pno_m{nm}_strres0"), only("Piano"), &[("PianoModel", m), ("PianoStrRes", 0.0), rot(1)]);
        for (k, r) in [("PianoResonance", 1), ("PianoSoundboard", 3), ("PianoPedalNoise", 1), ("PianoReleaseNoise", 5)] { for x in [0.0f32, 1.0] {
            add(&mut v, format!("pno_m{nm}_{}{x}", k[5..].to_lowercase()), only("Piano"), &[("PianoModel", m), (k, x), rot(r)]);
        }}
        let mut b = only("Piano");
        b.push(("PianoModel".into(), m));
        b.push((ROTEIRO.into(), 1.0));
        for (t, x) in [(0.3f64, 1.0f32), (1.1, 0.0), (1.95, 0.6)] { b.push((format!("PianoResonance@{t:.3}"), x)); }
        v.push((format!("troca_pno_m{nm}_res"), b));
    }
    // Acústicos 3 na cauda e no armário: os temperamentos (e um tom fora do Dó), uma escala do
    // Scala, a tampa, o microfone, o piano velho e o ajuste nota por nota (volume, afinação e
    // dureza numa tecla que o roteiro toca; afinação de cordas que ressoam com o pedal)
    for (m, nm) in [(8.0f32, "8"), (9.0, "9")] {
        let p = ("PianoModel", m);
        for t in 1..=6u8 { add(&mut v, format!("pno_m{nm}_temper{t}"), only("Piano"), &[p, ("PianoTemper", f32::from(t)), rot(7)]); }
        add(&mut v, format!("pno_m{nm}_temper1_tom7"), only("Piano"), &[p, ("PianoTemper", 1.0), ("PianoTemperKey", 7.0), rot(1)]);
        add(&mut v, format!("pno_m{nm}_scala"), only("Piano"), &[p, ("PianoTemper", 7.0), ("PianoTemperCents1", -10.0), ("PianoTemperCents2", 4.0),
            ("PianoTemperCents4", -14.0), ("PianoTemperCents6", -12.0), ("PianoTemperCents7", 2.0), ("PianoTemperCents9", -16.0), ("PianoTemperCents11", 10.0), rot(7)]);
        for x in [0.0f32, 0.5] { add(&mut v, format!("pno_m{nm}_tampa{x}"), only("Piano"), &[p, ("PianoLid", x), rot(3)]); }
        for x in [1.0f32, 2.0] { add(&mut v, format!("pno_m{nm}_mic{x}"), only("Piano"), &[p, ("PianoMicPos", x), rot(4)]); }
        for x in [0.5f32, 1.0] { add(&mut v, format!("pno_m{nm}_idade{x}"), only("Piano"), &[p, ("PianoAge", x), rot(1)]); }
        add(&mut v, format!("pno_m{nm}_nota60"), only("Piano"), &[p, ("PianoNoteDb60", 6.0), ("PianoNoteCents60", 30.0), ("PianoNoteHard60", 1.0), rot(3)]);
        add(&mut v, format!("pno_m{nm}_nota_cordas"), only("Piano"), &[p, ("PianoNoteCents48", -40.0), ("PianoNoteCents64", 25.0), ("PianoNoteDb36", -6.0), ("PianoNoteHard36", -1.0), rot(1)]);
        add(&mut v, format!("pno_m{nm}_velho_fechado"), only("Piano"), &[p, ("PianoTemper", 2.0), ("PianoLid", 0.3), ("PianoMicPos", 1.0), ("PianoAge", 0.7), rot(7)]);
        // temperamento, tampa e idade mudando enquanto o pedal segura as cordas
        let mut b = only("Piano");
        b.push(("PianoModel".into(), m));
        b.push((ROTEIRO.into(), 1.0));
        for (t, k, x) in [(0.3f64, "PianoTemper", 4.0f32), (0.9, "PianoLid", 0.0), (1.4, "PianoAge", 1.0), (2.1, "PianoTemper", 0.0), (2.2, "PianoMicPos", 2.0)] {
            b.push((format!("{k}@{t:.3}"), x));
        }
        v.push((format!("troca_pno_m{nm}_afinacao"), b));
    }
    // pianos eletrônicos calculados (0.50.0): RMI Electra-Piano, Yamaha CP-30 e Roland EP-30
    // (modelos 10 a 12), em cada roteiro, com o REALISMO, cada VOZ, o EDITAR no mínimo e no
    // máximo, e trocando de modelo e de voz enquanto o pedal segura
    for (m, nm) in [(10.0f32, "10"), (11.0, "11"), (12.0, "12")] {
        let p = ("PianoModel", m);
        add(&mut v, format!("pno_m{nm}"), only("Piano"), &[p, ("PianoWarmth", 0.5)]);
        for r in 0..ROTEIROS.len() { add(&mut v, format!("pno_m{nm}_{}", ROTEIROS[r]), only("Piano"), &[p, rot(r)]); }
        add(&mut v, format!("real_pno{nm}"), only("Piano"), &[p, ("Realism", 1.0), rot(7)]);
        for z in 1..crate::cp::ELET_VOZES {
            add(&mut v, format!("pno_m{nm}_voz{z}"), only("Piano"), &[p, ("PianoElecVoice", z as f32), rot(7)]);
            add(&mut v, format!("pno_m{nm}_voz{z}_acordes"), only("Piano"), &[p, ("PianoElecVoice", z as f32), rot(3)]);
        }
        for k in ["EpHardness", "EpBark", "EpDamper", "EpSustain"] { for x in [0.0f32, 1.0] {
            add(&mut v, format!("pno_m{nm}_{}{x}", k[2..].to_lowercase()), only("Piano"), &[p, (k, x), rot(if k == "EpDamper" { 5 } else { 3 })]);
        }}
    }
    // o coro do CP-30 (PIANO 2): o BATIMENTO abre e fecha a desafinação dos dois osciladores
    for x in [0.0f32, 1.0] {
        add(&mut v, format!("pno_m11_voz1_beat{x}"), only("Piano"), &[("PianoModel", 11.0), ("PianoElecVoice", 1.0), ("EpBeat", x), rot(3)]);
    }
    let mut b = only("Piano");
    b.push(("PianoModel".into(), 10.0));
    b.push((ROTEIRO.into(), 1.0));
    for (t, k, x) in [(0.4f64, "PianoElecVoice", 2.0f32), (1.0, "PianoModel", 11.0), (1.6, "PianoModel", 12.0), (2.2, "PianoElecVoice", 3.0)] {
        b.push((format!("{k}@{t:.3}"), x));
    }
    v.push(("troca_pno_eletronicos".into(), b));
    // FM-X como o da Yamaha MONTAGE M (técnica, sem copiar timbre): os 48 algoritmos novos (41-88)
    // e as formas espectrais (ALL 1/2, ODD 1/2, RES 1/2) com SKIRT e RESONANCE, em todos os
    // operadores, só nos moduladores e só nas portadoras, em algoritmos diferentes, nas camadas
    // B, C e D e trocando com o som tocando
    let fmx = ("OscMode", 3.0f32);
    for a in 41..89 { add(&mut v, format!("syn_fmx_alg{a}"), only("Synth"), &[fmx, ("FmAlgorithm", a as f32)]); }
    for f in 1..7u8 { for alvo in 0..3u8 {
        add(&mut v, format!("syn_fmx_forma{f}_ops{alvo}"), only("Synth"), &[fmx, ("FmxForm", f32::from(f)), ("FmxFormOps", f32::from(alvo)), rot(7)]);
    }}
    for (f, s) in [(1u8, 0u8), (1, 7), (2, 0), (2, 7), (3, 5), (4, 6), (5, 0), (5, 7), (6, 4)] {
        add(&mut v, format!("syn_fmx_forma{f}_skirt{s}"), only("Synth"), &[fmx, ("FmxForm", f32::from(f)), ("FmxSkirt", f32::from(s)), rot(3)]);
    }
    for f in [5u8, 6] { for r in [0.0f32, 0.5, 1.0] {
        add(&mut v, format!("syn_fmx_forma{f}_res{r}"), only("Synth"), &[fmx, ("FmxForm", f32::from(f)), ("FmxResonance", r), rot(7)]);
    }}
    for a in [1u8, 5, 32, 39, 47, 63, 80, 88] {
        add(&mut v, format!("syn_fmx_alg{a}_forma2"), only("Synth"), &[fmx, ("FmAlgorithm", f32::from(a)), ("FmxForm", 2.0), ("FmxFormOps", 1.0), rot(7)]);
    }
    // nas camadas B, C e D (cada uma sozinha): a RESONANCE só vale nas formas RES
    for (c, f, r) in [("B", 5.0f32, Some(0.8f32)), ("C", 4.0, None), ("D", 6.0, Some(1.0))] {
        let mut b = only("Synth");
        for (k, x) in [("SynthLayerAOn".to_string(), 0.0), (format!("SynthLayer{c}On"), 1.0), (format!("Syn{c}OscMode"), 3.0), (format!("Syn{c}FmAlgorithm"), 60.0),
            (format!("Syn{c}FmxForm"), f), (format!("Syn{c}FmxSkirt"), 5.0), (format!("Syn{c}FmxFormOps"), 1.0)] { b.push((k, x)); }
        if let Some(r) = r { b.push((format!("Syn{c}FmxResonance"), r)); }
        b.push((ROTEIRO.into(), 7.0));
        v.push((format!("syn_fmx_camada{}_forma{f}", c.to_lowercase()), b));
    }
    troca(&mut v, "fmx_formas", &[fmx, rot(7)], &fila("FmxForm", &[0, 1, 3, 5, 2, 4, 6, 0], 0.3));
    troca(&mut v, "fmx_skirt_res", &[fmx, ("FmxForm", 5.0), rot(7)], &[("FmxSkirt", 0.3, 7.0), ("FmxResonance", 0.7, 1.0), ("FmxFormOps", 1.1, 2.0), ("FmxSkirt", 1.5, 0.0), ("FmxResonance", 1.9, 0.0)]);
    troca(&mut v, "fmx_algoritmos_novos", &[fmx, ("FmxForm", 1.0), rot(7)], &fila("FmAlgorithm", &[41, 52, 64, 70, 77, 85, 88, 3], 0.28));
    // 0.56.0: sons lidos dos .syx de teste do Juno-106 e do Prophet-5 (src/syx.rs)
    for (nome, ps) in crate::syx::cenarios() { add(&mut v, nome, only("Synth"), &ps); }
    // tarefa 148 (25/12/2026): os efeitos dormiam e acordavam no fim do bloco, e com o staccato ou
    // o pedal o LFO do MOD 1 e do MOD 2 voltava num ponto que dependia do tamanho do bloco (até
    // -25 dB do sinal). Agora param e voltam na amostra exata; estes conferem no `blocos`.
    let pnob = || { let mut b = amostras(); for (k, x) in [("PianoLayerAOn", 0.0), ("PianoLayerBOn", 1.0), ("PianoFxLayers", 1.0)] { b.push((k.into(), x)); } b };
    for t in 0..7 {
        add(&mut v, format!("blc_pnob_mod2_t{t}_staccato"), pnob(), &[("PianoBMod2On", 1.0), ("PianoBMod2Type", t as f32), ("PianoBMod2Rate", 1.5), ("PianoBMod2Amount", 0.7), rot(5)]);
    }
    for (nome, r) in [("pedal", 1), ("staccato", 5)] {
        add(&mut v, format!("blc_pnob_mod1_{nome}"), pnob(), &[("PianoBMod1On", 1.0), ("PianoBMod1Type", 2.0), ("PianoBMod1Rate", 3.0), ("PianoBMod1Amount", 0.6), rot(r)]);
        add(&mut v, format!("blc_pnob_mod2_{nome}"), pnob(), &[("PianoBMod2On", 1.0), ("PianoBMod2Type", 4.0), ("PianoBMod2Rate", 1.5), ("PianoBMod2Amount", 0.7), rot(r)]);
        // camada A com os efeitos da camada
        add(&mut v, format!("blc_pno_mod2_{nome}"), amostras(), &[("PianoFxLayers", 1.0), ("PianoMod2On", 1.0), ("PianoMod2Type", 2.0), ("PianoMod2Rate", 1.5), ("PianoMod2Amount", 0.7), rot(r)]);
        // synth: phaser com notas curtas
        add(&mut v, format!("blc_syn_mod2_{nome}"), only("Synth"), &[("SynthMod2On", 1.0), ("SynthMod2Type", 2.0), ("SynthMod2Rate", 1.2), ("Release", 0.05), rot(r)]);
    }
    // 25/12/2026 (revisão do código): o que cada correção que muda o som muda
    // loop até o último quadro: a nota continua depois do fim da amostra (antes parava ali)
    let laco_fim = || { let mut b = only("Piano"); b.push(("PianoModel".into(), 0.0)); b.push((BANCO.into(), 2.0)); b };
    for r in [5usize, 7] { add(&mut v, format!("pno_laco_fim_{}", ROTEIROS[r]), laco_fim(), &[rot(r)]); }
    add(&mut v, "pno_laco_fim_camadaB".into(), laco_fim(), &[("PianoLayerAOn", 0.0), ("PianoLayerBOn", 1.0), rot(5)]);
    // POLIFONIA vale também nas camadas B a D (antes ficavam em 12)
    for n in [2.0f32, 6.0] {
        add(&mut v, format!("syn_poly{n}_camadas"), only("Synth"), &[("SynthPolyphony", n), ("SynthLayerBOn", 1.0), ("SynthLayerCOn", 1.0), rot(7)]);
        add(&mut v, format!("syn_poly{n}_fm_camadaB"), only("Synth"), &[("SynthPolyphony", n), ("SynthLayerAOn", 0.0), ("SynthLayerBOn", 1.0), ("SynBOscMode", 3.0), rot(7)]);
    }
    // camada A desligada no meio das notas: só ela para, as outras continuam
    // (a camada B do piano toca o banco de teste)
    let pno_b = || { let mut b = only("Piano"); b.push((BANCO.into(), 1.0)); b };
    add(&mut v, "pno_camadaA_desliga".into(), pno_b(), &[("PianoLayerBOn", 1.0), ("PianoLayerAOn@1.5", 0.0), rot(5)]);
    add(&mut v, "syn_camadaA_desliga".into(), only("Synth"), &[("SynthLayerBOn", 1.0), ("SynthLayerAOn@1.5", 0.0), rot(5)]);
    add(&mut v, "org_camadaA_desliga".into(), only("Organ"), &[("OrganLayerBOn", 1.0), ("OrganLayerAOn@1.5", 0.0), rot(5)]);
    // a camada B ligada com o órgão já tocando: entra na fase da A (tarefa 123)
    for m in [0.0, 1.0] { add(&mut v, format!("org_camadaB_liga_m{m}"), only("Organ"), &[("OrganModel", m), ("OrgBOrganModel", m), ("OrganLayerBOn@1.5", 1.0), rot(5)]); }
    // CC 123 e CC 120 param tudo, como o pânico (piano B, camadas e órgão B incluídos)
    let tudo = || { let mut b = only("Piano"); for k in ["SynthOn", "OrganOn", "PianoLayerBOn", "SynthLayerBOn", "OrganLayerBOn"] { b.push((k.into(), 1.0)); } b };
    for (c, nome) in [(64.0f32, "cc123"), (128.0, "cc120")] { add(&mut v, format!("cob_{nome}"), tudo(), &[rot(7), (CONTROLES, c)]); }
    // MIDI por seção: o note-off de outro canal não solta a nota
    add(&mut v, "cob_midi_canais".into(), only("Synth"), &[("MidiMulti", 1.0), ("MidiChSynth", 2.0), (CONTROLES, 256.0)]);
    // passa-altas do FM com ressonância (a mesma das vozes)
    for r in [0.5f32, 1.0] { add(&mut v, format!("syn_fmx_hp_r{r}"), only("Synth"), &[("OscMode", 3.0), ("FilterType", 4.0), ("Cutoff", 800.0), ("Resonance", r)]); }

    // VCO SUB (motor 21, estilo SH-101 da Roland): cada modo do sub com a serra, o pulso e o sub em
    // volumes diferentes, a largura do pulso no mínimo e no máximo (à mão, pelo envelope e pelo LFO),
    // as notas agudas com e sem SOBREAMOSTRAGEM, o REALISMO, a camada B, o envelope disparado pelo
    // LFO (LFO TRIG) e as trocas com notas soando
    const VCO: f32 = 21.0;
    for w in 0..5 { for (sa, pu, su) in [(1.0f32, 0.0f32, 0.6f32), (0.0, 1.0, 0.8), (0.7, 0.7, 1.0)] {
        add(&mut v, format!("syn_vco_w{w}_s{sa}_p{pu}_u{su}"), only("Synth"), &[("OscMode", VCO), ("Waveform", w as f32), ("VcoSawLevel", sa), ("VcoPulseLevel", pu), ("SubLevel", su), ("OscCtrl", 0.3), ("FilterType", 6.0), ("Cutoff", 2500.0), ("Resonance", 0.3), rot(7)]);
    }}
    for c in [0.0f32, 1.0] {
        add(&mut v, format!("syn_vco_pwm_c{c}"), only("Synth"), &[("OscMode", VCO), ("VcoSawLevel", 0.0), ("VcoPulseLevel", 1.0), ("OscCtrl", c), rot(3)]);
    }
    add(&mut v, "syn_vco_pwm_env".into(), only("Synth"), &[("OscMode", VCO), ("VcoSawLevel", 0.0), ("VcoPulseLevel", 1.0), ("OscCtrl", 0.1), ("EnvOscCtrl", 0.8), ("FEnvOn", 1.0), ("FEnvDecay", 0.6), ("FEnvSustain", 0.2), rot(3)]);
    add(&mut v, "syn_vco_pwm_lfo".into(), only("Synth"), &[("OscMode", VCO), ("VcoSawLevel", 0.0), ("VcoPulseLevel", 1.0), ("OscCtrl", 0.3), ("LfoDest", 2.0), ("LfoRate", 0.8), ("LfoAmount", 0.6), rot(7)]);
    add(&mut v, "syn_vco_ruido".into(), only("Synth"), &[("OscMode", VCO), ("VcoSawLevel", 0.5), ("SubLevel", 0.5), ("NoiseLevel", 0.6), ("FilterType", 6.0), ("Cutoff", 1500.0), rot(4)]);
    for o in [0.0f32, 1.0, 2.0] { for w in [0, 4] {
        add(&mut v, format!("syn_vco_agudo_w{w}_os{o}"), only("Synth"), &[("OscMode", VCO), ("Waveform", w as f32), ("VcoPulseLevel", 1.0), ("SubLevel", 1.0), ("OscCtrl", 1.0), ("SynthOctave", 2.0), ("OversampleMode", o), rot(4)]);
    }}
    add(&mut v, "real_syn21".into(), only("Synth"), &[("OscMode", VCO), ("SubLevel", 0.6), ("Realism", 1.0), rot(7)]);
    add(&mut v, "syn_vco_camadaB".into(), only("Synth"), &[("SynthLayerAOn", 0.0), ("SynthLayerBOn", 1.0), ("SynBOscMode", VCO), ("SynBWaveform", 1.0), ("SynBVcoSawLevel", 0.4), ("SynBVcoPulseLevel", 0.9), ("SynBSubLevel", 0.8), ("SynBOscCtrl", 0.6), rot(7)]);
    add(&mut v, "syn_vco_glide".into(), only("Synth"), &[("OscMode", VCO), ("SubLevel", 0.7), ("VoiceMode", 2.0), ("Glide", 0.3), ("GlideMode", 1.0), rot(4)]);
    add(&mut v, "syn_vco_vib".into(), only("Synth"), &[("OscMode", VCO), ("VcoPulseLevel", 0.6), ("SubLevel", 0.5), ("VibMode", 1.0), ("VibDepth", 100.0), ("VibRate", 6.0)]);
    // LFO TRIG: o LFO dispara o envelope (ataque na volta, solta no meio), em POLY, em MONO, na
    // camada B e com o envelope do filtro próprio
    for (m, r) in [(0.0f32, 6.0f32), (1.0, 3.0), (0.0, 12.0)] {
        add(&mut v, format!("syn_vco_lfotrig_m{m}_r{r}"), only("Synth"), &[("OscMode", VCO), ("SubLevel", 0.6), ("EnvLfoTrigOn", 1.0), ("LfoRate", r), ("LfoDest", 3.0), ("Decay", 0.12), ("Sustain", 0.0), ("Release", 0.05), ("VoiceMode", m), ("FilterType", 6.0), ("Cutoff", 900.0), ("Resonance", 0.5), ("FilterEnv", 0.6), rot(4)]);
    }
    add(&mut v, "syn_vco_lfotrig_fenv".into(), only("Synth"), &[("OscMode", VCO), ("EnvLfoTrigOn", 1.0), ("LfoRate", 5.0), ("LfoShape", 2.0), ("LfoDest", 0.0), ("LfoAmount", 0.2), ("Sustain", 1.0), ("FEnvOn", 1.0), ("FEnvDecay", 0.1), ("FEnvSustain", 0.0), ("FilterEnv", 0.7), ("Cutoff", 500.0), rot(7)]);
    add(&mut v, "syn_vco_lfotrig_camadaB".into(), only("Synth"), &[("SynthLayerAOn", 0.0), ("SynthLayerBOn", 1.0), ("SynBOscMode", VCO), ("SynBEnvLfoTrigOn", 1.0), ("SynBLfoRate", 7.0), ("SynBLfoDest", 3.0), ("SynBDecay", 0.1), ("SynBSustain", 0.0), rot(4)]);
    // LFO TRIG também vale nos outros motores (ANALOG e FM 2 op)
    for m in [0.0f32, 2.0] {
        add(&mut v, format!("syn_lfotrig_motor{m}"), only("Synth"), &[("OscMode", m), ("EnvLfoTrigOn", 1.0), ("LfoRate", 4.0), ("LfoDest", 3.0), ("Decay", 0.15), ("Sustain", 0.1), rot(7)]);
    }
    troca(&mut v, "vco_motores", &[rot(7)], &[("OscMode", 0.05, VCO), ("OscMode", 0.5, 10.0), ("OscMode", 0.9, VCO), ("OscMode", 1.3, 0.0), ("OscMode", 1.7, VCO)]);
    troca(&mut v, "vco_formas", &[("OscMode", VCO), ("SubLevel", 0.8), ("VcoPulseLevel", 0.5), ("OscCtrl", 0.4), rot(7)], &[("Waveform", 0.4, 1.0), ("Waveform", 0.8, 2.0), ("Waveform", 1.2, 3.0), ("Waveform", 1.6, 4.0)]);
    troca(&mut v, "vco_mix", &[("OscMode", VCO), rot(4)], &[("VcoSawLevel", 0.4, 0.0), ("VcoPulseLevel", 0.6, 1.0), ("SubLevel", 0.9, 1.0), ("OscCtrl", 1.1, 1.0), ("VcoSawLevel", 1.4, 1.0), ("OscCtrl", 1.6, 0.0)]);
    troca(&mut v, "vco_lfotrig", &[("OscMode", VCO), ("SubLevel", 0.5), ("LfoRate", 6.0), ("LfoDest", 3.0), ("Decay", 0.12), ("Sustain", 0.2), rot(7)], &[("EnvLfoTrigOn", 0.5, 1.0), ("EnvLfoTrigOn", 1.2, 0.0), ("EnvLfoTrigOn", 1.6, 1.0)]);
    // os ajustes novos também nas camadas C e D (cada uma sozinha)
    for l in ['C', 'D'] {
        let mut b = only("Synth");
        b.push(("SynthLayerAOn".into(), 0.0));
        b.push((format!("SynthLayer{l}On"), 1.0));
        for (k, x) in [("OscMode", VCO), ("Waveform", 4.0), ("VcoSawLevel", 0.5), ("VcoPulseLevel", 0.8), ("SubLevel", 0.6), ("OscCtrl", 0.5), ("EnvLfoTrigOn", 1.0), ("LfoRate", 5.0), ("LfoDest", 3.0), ("Decay", 0.15), ("Sustain", 0.1)] {
            b.push((format!("Syn{l}{k}"), x));
        }
        b.push((ROTEIRO.to_string(), 4.0));
        v.push((format!("syn_vco_camada{l}"), b));
    }
    for (nome, ps) in FABRICA_SH101 { add(&mut v, nome.to_string(), only("Synth"), ps); }
    // VPM (motor 22, MOD-7 do Kronos): cada modelador com razões e ondas do modulador diferentes,
    // OSC CTRL no mínimo e no máximo, o envelope abrindo, as notas agudas com e sem
    // SOBREAMOSTRAGEM, o REALISMO, a camada B e as trocas com notas soando
    for w in 0..5 { for t in [0, 9, 18, 27] {
        add(&mut v, format!("syn_vpm_w{w}_t{t}"), only("Synth"), &[("OscMode", 22.0), ("Waveform", w as f32), ("Wavetable", t as f32), ("OscCtrl", 0.6), rot(7)]);
    }}
    for w in 0..5 { for c in [0.0f32, 1.0] {
        add(&mut v, format!("syn_vpm_w{w}_c{c}"), only("Synth"), &[("OscMode", 22.0), ("Waveform", w as f32), ("Wavetable", 5.0), ("OscCtrl", c), rot(3)]);
    }}
    for w in [0, 2] { add(&mut v, format!("syn_vpm_w{w}_env"), only("Synth"), &[("OscMode", 22.0), ("Waveform", w as f32), ("Wavetable", 1.0), ("OscCtrl", 0.2), ("EnvOscCtrl", 0.8), ("FEnvOn", 1.0), ("FEnvDecay", 0.6), ("FEnvSustain", 0.2), rot(3)]); }
    for o in [0.0f32, 1.0, 2.0] { for w in [1, 2] {
        add(&mut v, format!("syn_vpm_agudo_w{w}_os{o}"), only("Synth"), &[("OscMode", 22.0), ("Waveform", w as f32), ("Wavetable", 31.0), ("OscCtrl", 1.0), ("SynthOctave", 2.0), ("OversampleMode", o), rot(4)]);
    }}
    add(&mut v, "real_syn22".into(), only("Synth"), &[("OscMode", 22.0), ("Realism", 1.0), rot(7)]);
    add(&mut v, "syn_vpm_camadaB".into(), only("Synth"), &[("SynthLayerAOn", 0.0), ("SynthLayerBOn", 1.0), ("SynBOscMode", 22.0), ("SynBWaveform", 3.0), ("SynBWavetable", 12.0), ("SynBOscCtrl", 0.7), rot(7)]);
    for t in [2, 22] {
        add(&mut v, format!("syn_vpm_glide_t{t}"), only("Synth"), &[("OscMode", 22.0), ("Wavetable", t as f32), ("OscCtrl", 1.0), ("Glide", 0.6)]);
        add(&mut v, format!("syn_vpm_vib_t{t}"), only("Synth"), &[("OscMode", 22.0), ("Wavetable", t as f32), ("OscCtrl", 0.5), ("VibMode", 1.0), ("VibDepth", 100.0), ("VibRate", 6.0)]);
    }
    troca(&mut v, "vpm_motores", &[rot(7)], &[("OscMode", 0.05, 22.0), ("OscMode", 0.5, 2.0), ("OscMode", 0.9, 22.0), ("OscMode", 1.3, 8.0), ("OscMode", 1.7, 22.0)]);
    troca(&mut v, "vpm_formas", &[("OscMode", 22.0), ("OscCtrl", 0.7), rot(7)], &[("Waveform", 0.4, 1.0), ("Waveform", 0.8, 2.0), ("Waveform", 1.2, 3.0), ("Waveform", 1.6, 4.0), ("Wavetable", 1.9, 26.0)]);
    troca(&mut v, "vpm_ctrl", &[("OscMode", 22.0), ("Waveform", 2.0), ("OscCtrl", 0.0), rot(4)], &[("OscCtrl", 0.4, 1.0), ("Bend", 1.1, 1.0), ("OscCtrl", 1.4, 0.0)]);
    for (nome, ps) in FABRICA_VPM { add(&mut v, nome.to_string(), only("Synth"), ps); }
    v
}

/// Sons de fábrica do VCO SUB (motor 21, estilo SH-101), como em `SYN_FACTORY` (KVMotor.js); o
/// `tools/qa/testar-sons-synth.js` confere que são os mesmos de lá.
pub const FABRICA_SH101: &[(&str, &[(&str, f32)])] = &[
        ("fab_101_sub_bass", &[("OscMode", 21.0), ("Waveform", 0.0), ("VcoSawLevel", 0.0), ("VcoPulseLevel", 0.8), ("SubLevel", 0.7), ("OscCtrl", 0.2), ("FilterType", 6.0), ("Cutoff", 600.0), ("Resonance", 0.35), ("FilterEnv", 0.5), ("Decay", 0.3), ("Sustain", 0.3), ("Release", 0.06), ("VoiceMode", 1.0), ("Pitch", -12.0), ("Analog", 0.3), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_101_saw_lead", &[("OscMode", 21.0), ("Waveform", 0.0), ("VcoSawLevel", 1.0), ("SubLevel", 0.3), ("FilterType", 6.0), ("Cutoff", 2200.0), ("Resonance", 0.4), ("FilterEnv", 0.35), ("Decay", 0.6), ("Sustain", 0.6), ("Release", 0.15), ("VoiceMode", 2.0), ("Glide", 0.06), ("GlideMode", 1.0), ("Analog", 0.3), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_101_pwm_sweep", &[("OscMode", 21.0), ("Waveform", 1.0), ("VcoSawLevel", 0.0), ("VcoPulseLevel", 1.0), ("SubLevel", 0.4), ("OscCtrl", 0.3), ("LfoDest", 2.0), ("LfoRate", 0.8), ("LfoAmount", 0.5), ("FilterType", 6.0), ("Cutoff", 3000.0), ("Resonance", 0.2), ("Attack", 0.2), ("Sustain", 0.9), ("Release", 0.5), ("VoiceMode", 1.0), ("Analog", 0.3), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_101_lfo_gate", &[("OscMode", 21.0), ("Waveform", 3.0), ("VcoSawLevel", 1.0), ("SubLevel", 0.5), ("EnvLfoTrigOn", 1.0), ("LfoDest", 3.0), ("LfoRate", 6.0), ("FilterType", 6.0), ("Cutoff", 900.0), ("Resonance", 0.5), ("FilterEnv", 0.6), ("Decay", 0.12), ("Sustain", 0.0), ("Release", 0.05), ("VoiceMode", 1.0), ("Analog", 0.3), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
];

/// Sons de fábrica do VPM (motor 22), como em `SYN_FACTORY` (KVMotor.js); o
/// `tools/qa/testar-sons-synth.js` confere que são os mesmos de lá.
pub const FABRICA_VPM: &[(&str, &[(&str, f32)])] = &[
        ("fab_vpm_bell", &[("OscMode", 22.0), ("Waveform", 0.0), ("Wavetable", 6.0), ("OscCtrl", 0.55), ("FilterType", 1.0), ("Cutoff", 8000.0), ("Decay", 2.5), ("Sustain", 0.15), ("Release", 1.6)]),
        ("fab_vpm_fold_bass", &[("OscMode", 22.0), ("Waveform", 2.0), ("Wavetable", 0.0), ("OscCtrl", 0.6), ("FilterType", 2.0), ("Cutoff", 900.0), ("Resonance", 0.2), ("FilterEnv", 0.4), ("Decay", 0.35), ("Sustain", 0.4), ("Release", 0.08), ("VoiceMode", 1.0), ("Pitch", -12.0), ("FEnvOn", 1.0), ("FEnvDecay", 0.3), ("FEnvSustain", 0.2), ("FEnvRelease", 0.08)]),
        ("fab_vpm_ring_lead", &[("OscMode", 22.0), ("Waveform", 4.0), ("Wavetable", 9.0), ("OscCtrl", 0.5), ("FilterType", 13.0), ("Cutoff", 5000.0), ("Sustain", 0.8), ("Release", 0.2), ("VoiceMode", 2.0), ("Glide", 0.04), ("VibMode", 2.0), ("VibRate", 5.5), ("VibDepth", 10.0)]),
];

/// Sons de fábrica do synth acrescentados na 0.42.0 (Moogs novos e os que faltavam para cada
/// instrumento ter pelo menos 3): os valores de `SYN_FACTORY` (KVMotor.js) na camada A, como o
/// seletor de sons põe. O `tools/qa/testar-sons-synth.js` confere que a lista daqui é a mesma de lá.
pub const FABRICA_042: &[(&str, &[(&str, f32)])] = &[
        ("fab_mini_fat_bass", &[("OscMode", 0.0), ("Waveform", 0.0), ("FilterType", 2.0), ("Cutoff", 380.0), ("Resonance", 0.15), ("FilterEnv", 0.45), ("Decay", 0.4), ("Sustain", 0.5), ("Release", 0.08), ("VoiceMode", 1.0), ("Pitch", -12.0), ("Osc2Level", 0.9), ("Osc2Waveform", 0.0), ("Osc2Detune", 6.0), ("SubLevel", 0.5), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("NotePrioMode", 1.0), ("FEnvOn", 1.0), ("FEnvDecay", 0.35), ("FEnvSustain", 0.2), ("FEnvRelease", 0.08)]),
        ("fab_mini_flute_lead", &[("OscMode", 0.0), ("Waveform", 3.0), ("FilterType", 2.0), ("Cutoff", 2500.0), ("Resonance", 0.1), ("FilterEnv", 0.2), ("Attack", 0.05), ("Sustain", 0.9), ("Release", 0.15), ("VoiceMode", 2.0), ("Glide", 0.05), ("VibMode", 2.0), ("VibRate", 5.5), ("VibDepth", 12.0), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("NotePrioMode", 1.0)]),
        ("fab_mini_square_funk", &[("OscMode", 0.0), ("Waveform", 2.0), ("OscCtrl", 0.5), ("FilterType", 2.0), ("Cutoff", 700.0), ("Resonance", 0.45), ("FilterEnv", 0.6), ("Decay", 0.25), ("Sustain", 0.2), ("Release", 0.06), ("VoiceMode", 1.0), ("Pitch", -12.0), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("NotePrioMode", 1.0), ("FEnvOn", 1.0), ("FEnvDecay", 0.22), ("FEnvSustain", 0.05), ("FEnvRelease", 0.06)]),
        ("fab_voyager_lead", &[("OscMode", 0.0), ("Waveform", 0.0), ("FilterType", 2.0), ("Cutoff", 2200.0), ("Resonance", 0.3), ("FilterEnv", 0.4), ("Decay", 0.7), ("Sustain", 0.7), ("Release", 0.2), ("VoiceMode", 2.0), ("Glide", 0.05), ("Osc2Level", 0.8), ("Osc2Waveform", 0.0), ("Osc2Detune", 7.0), ("Analog", 0.5), ("NotePrioMode", 1.0), ("VelAmp", 0.3), ("VelFilter", 0.5), ("FEnvOn", 1.0), ("FEnvAttack", 0.01), ("FEnvDecay", 0.6), ("FEnvSustain", 0.4), ("FEnvRelease", 0.2)]),
        ("fab_voyager_bass", &[("OscMode", 0.0), ("Waveform", 2.0), ("OscCtrl", 0.35), ("FilterType", 2.0), ("Cutoff", 550.0), ("Resonance", 0.25), ("FilterEnv", 0.55), ("Decay", 0.3), ("Sustain", 0.3), ("Release", 0.07), ("VoiceMode", 1.0), ("Pitch", -12.0), ("Osc2Level", 0.8), ("Osc2Waveform", 0.0), ("Osc2Pitch", -12.0), ("Osc2Detune", 3.0), ("NoiseLevel", 0.05), ("Analog", 0.5), ("NotePrioMode", 1.0), ("VelAmp", 0.4), ("VelFilter", 0.6), ("FEnvOn", 1.0), ("FEnvDecay", 0.28), ("FEnvSustain", 0.1), ("FEnvRelease", 0.07)]),
        ("fab_voyager_sweep", &[("OscMode", 0.0), ("Waveform", 0.0), ("FilterType", 2.0), ("Cutoff", 600.0), ("Resonance", 0.65), ("LfoDest", 0.0), ("LfoShape", 0.0), ("LfoRate", 0.3), ("LfoAmount", 0.35), ("Attack", 0.4), ("Sustain", 0.9), ("Release", 1.2), ("VoiceMode", 1.0), ("Osc2Level", 0.7), ("Osc2Waveform", 1.0), ("Osc2Pitch", 12.0), ("Osc2Detune", 5.0), ("Analog", 0.6), ("HpCutoff", 120.0), ("NotePrioMode", 1.0)]),
        ("fab_voyager_sync_lead", &[("OscMode", 0.0), ("Waveform", 0.0), ("OscCtrl", 0.2), ("EnvOscCtrl", 0.5), ("FilterType", 2.0), ("Cutoff", 3500.0), ("Resonance", 0.2), ("Sustain", 0.8), ("Release", 0.2), ("VoiceMode", 2.0), ("Glide", 0.03), ("Analog", 0.5), ("NotePrioMode", 1.0), ("FEnvOn", 1.0), ("FEnvAttack", 0.01), ("FEnvDecay", 0.8), ("FEnvSustain", 0.2), ("FEnvRelease", 0.2)]),
        ("fab_sub_37_bass", &[("OscMode", 0.0), ("Waveform", 0.0), ("FilterType", 2.0), ("Cutoff", 450.0), ("Resonance", 0.35), ("FilterEnv", 0.6), ("Decay", 0.3), ("Sustain", 0.25), ("Release", 0.06), ("VoiceMode", 1.0), ("Pitch", -12.0), ("Osc2Level", 0.7), ("Osc2Waveform", 1.0), ("Osc2Detune", 4.0), ("SubLevel", 0.6), ("FilterDrive", 0.4), ("Analog", 0.5), ("NotePrioMode", 1.0), ("FEnvOn", 1.0), ("FEnvDecay", 0.25), ("FEnvSustain", 0.1), ("FEnvRelease", 0.06)]),
        ("fab_sub_37_duo_lead", &[("OscMode", 0.0), ("Waveform", 0.0), ("FilterType", 2.0), ("Cutoff", 2500.0), ("Resonance", 0.35), ("FilterEnv", 0.35), ("Decay", 0.6), ("Sustain", 0.7), ("Release", 0.15), ("VoiceMode", 3.0), ("Glide", 0.06), ("GlideMode", 1.0), ("Osc2Level", 0.8), ("Osc2Waveform", 1.0), ("Osc2Pitch", 7.0), ("Osc2Detune", 2.0), ("Analog", 0.5)]),
        ("fab_sub_37_wobble", &[("OscMode", 0.0), ("Waveform", 0.0), ("FilterType", 2.0), ("Cutoff", 500.0), ("Resonance", 0.5), ("LfoDest", 0.0), ("LfoShape", 0.0), ("LfoRate", 4.0), ("LfoAmount", 0.6), ("Sustain", 1.0), ("Release", 0.1), ("VoiceMode", 1.0), ("Pitch", -12.0), ("SubLevel", 0.5), ("FilterDrive", 0.3), ("Analog", 0.4), ("NotePrioMode", 1.0)]),
        ("fab_sub_37_pluck", &[("OscMode", 0.0), ("Waveform", 2.0), ("OscCtrl", 0.4), ("FilterType", 2.0), ("Cutoff", 800.0), ("Resonance", 0.4), ("FilterEnv", 0.7), ("Decay", 0.25), ("Sustain", 0.0), ("Release", 0.2), ("VoiceMode", 1.0), ("Osc2Level", 0.6), ("Osc2Waveform", 0.0), ("Osc2Pitch", 12.0), ("Analog", 0.4), ("NotePrioMode", 1.0)]),
        ("fab_taurus_beat_bass", &[("OscMode", 0.0), ("Waveform", 0.0), ("Pitch", -24.0), ("FilterType", 2.0), ("Cutoff", 400.0), ("Resonance", 0.35), ("FilterEnv", 0.45), ("Decay", 1.0), ("Sustain", 0.6), ("Release", 0.3), ("VoiceMode", 1.0), ("Glide", 0.08), ("Osc2Level", 0.9), ("Osc2Waveform", 0.0), ("Osc2Detune", 8.0), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("NotePrioMode", 1.0)]),
        ("fab_taurus_tuba", &[("OscMode", 0.0), ("Waveform", 2.0), ("OscCtrl", 0.3), ("Pitch", -24.0), ("FilterType", 2.0), ("Cutoff", 300.0), ("Resonance", 0.2), ("FilterEnv", 0.6), ("Attack", 0.05), ("Decay", 0.6), ("Sustain", 0.7), ("Release", 0.25), ("VoiceMode", 1.0), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("NotePrioMode", 1.0), ("FEnvOn", 1.0), ("FEnvAttack", 0.06), ("FEnvDecay", 0.5), ("FEnvSustain", 0.4), ("FEnvRelease", 0.25)]),
        ("fab_memory_poly_brass", &[("OscMode", 0.0), ("Waveform", 0.0), ("Unison", 1.0), ("FilterType", 2.0), ("Cutoff", 1000.0), ("Resonance", 0.15), ("FilterEnv", 0.55), ("Attack", 0.07), ("Decay", 0.6), ("Sustain", 0.75), ("Release", 0.3), ("Osc2Level", 0.8), ("Osc2Waveform", 0.0), ("Osc2Detune", 6.0), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("FEnvOn", 1.0), ("FEnvAttack", 0.1), ("FEnvDecay", 0.7), ("FEnvSustain", 0.5), ("FEnvRelease", 0.3), ("UniDetune", 8.0)]),
        ("fab_memory_unison_lead", &[("OscMode", 0.0), ("Waveform", 0.0), ("Unison", 3.0), ("UniDetune", 12.0), ("FilterType", 2.0), ("Cutoff", 1800.0), ("Resonance", 0.3), ("FilterEnv", 0.4), ("Decay", 0.6), ("Sustain", 0.7), ("Release", 0.15), ("VoiceMode", 1.0), ("Glide", 0.04), ("Osc2Level", 0.8), ("Osc2Waveform", 1.0), ("Osc2Detune", 5.0), ("Analog", 0.7), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_memory_strings", &[("OscMode", 0.0), ("Waveform", 0.0), ("Unison", 2.0), ("UniDetune", 10.0), ("FilterType", 2.0), ("Cutoff", 3000.0), ("Resonance", 0.1), ("Attack", 0.5), ("Decay", 2.0), ("Sustain", 0.85), ("Release", 1.5), ("Osc2Level", 0.7), ("Osc2Waveform", 0.0), ("Osc2Pitch", 12.0), ("Osc2Detune", 8.0), ("LfoDest", 1.0), ("LfoRate", 5.0), ("LfoAmount", 0.05), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_polymoog_strings", &[("OscMode", 15.0), ("Waveform", 0.0), ("OscCtrl", 0.85), ("FilterType", 2.0), ("Cutoff", 3500.0), ("Resonance", 0.1), ("Attack", 0.3), ("Sustain", 1.0), ("Release", 1.2)]),
        ("fab_polymoog_funk", &[("OscMode", 15.0), ("Waveform", 4.0), ("OscCtrl", 0.5), ("FilterType", 2.0), ("Cutoff", 900.0), ("Resonance", 0.45), ("FilterEnv", 0.6), ("Decay", 0.4), ("Sustain", 0.2), ("Release", 0.2), ("FEnvOn", 1.0), ("FEnvDecay", 0.3), ("FEnvSustain", 0.0), ("FEnvRelease", 0.2)]),
        ("fab_polymoog_cello_pad", &[("OscMode", 15.0), ("Waveform", 2.0), ("OscCtrl", 0.7), ("FilterType", 2.0), ("Cutoff", 2200.0), ("Resonance", 0.15), ("Attack", 0.5), ("Sustain", 1.0), ("Release", 1.6)]),
        ("fab_odyssey_bass", &[("OscMode", 0.0), ("Waveform", 2.0), ("OscCtrl", 0.3), ("FilterType", 12.0), ("Cutoff", 550.0), ("Resonance", 0.4), ("FilterEnv", 0.6), ("Decay", 0.25), ("Sustain", 0.2), ("Release", 0.06), ("VoiceMode", 1.0), ("Pitch", -12.0), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("HpCutoff", 40.0), ("FEnvOn", 1.0), ("FEnvDecay", 0.25), ("FEnvSustain", 0.0), ("FEnvRelease", 0.06)]),
        ("fab_odyssey_sync_lead", &[("OscMode", 0.0), ("Waveform", 0.0), ("OscCtrl", 0.2), ("EnvOscCtrl", 0.5), ("FilterType", 12.0), ("Cutoff", 3000.0), ("Resonance", 0.3), ("Sustain", 0.8), ("Release", 0.15), ("VoiceMode", 1.0), ("Glide", 0.03), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("HpCutoff", 40.0), ("FEnvOn", 1.0), ("FEnvAttack", 0.01), ("FEnvDecay", 0.7), ("FEnvSustain", 0.2), ("FEnvRelease", 0.15)]),
        ("fab_solina_ensemble", &[("OscMode", 15.0), ("Waveform", 0.0), ("OscCtrl", 0.9), ("FilterType", 1.0), ("Cutoff", 5000.0), ("Attack", 0.4), ("Sustain", 1.0), ("Release", 1.3), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_solina_viola", &[("OscMode", 15.0), ("Waveform", 1.0), ("OscCtrl", 0.8), ("FilterType", 1.0), ("Cutoff", 3500.0), ("Attack", 0.3), ("Sustain", 1.0), ("Release", 1.1), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_solina_cello", &[("OscMode", 15.0), ("Waveform", 2.0), ("OscCtrl", 0.8), ("FilterType", 1.0), ("Cutoff", 2500.0), ("Attack", 0.25), ("Sustain", 1.0), ("Release", 1.0), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_p5_poly_strings", &[("OscMode", 0.0), ("Waveform", 0.0), ("FilterType", 10.0), ("Cutoff", 2800.0), ("Resonance", 0.1), ("Attack", 0.4), ("Decay", 1.5), ("Sustain", 0.85), ("Release", 1.0), ("Osc2Level", 0.8), ("Osc2Waveform", 0.0), ("Osc2Detune", 7.0), ("LfoDest", 1.0), ("LfoRate", 5.0), ("LfoAmount", 0.04), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_p5_brass_rev3", &[("OscMode", 0.0), ("Waveform", 0.0), ("Unison", 1.0), ("FilterType", 10.0), ("Cutoff", 1100.0), ("FilterEnv", 0.5), ("Attack", 0.05), ("Decay", 0.5), ("Sustain", 0.7), ("Release", 0.3), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("FEnvOn", 1.0), ("FEnvAttack", 0.08), ("FEnvDecay", 0.6), ("FEnvSustain", 0.45), ("FEnvRelease", 0.3), ("UniDetune", 9.0)]),
        ("fab_vs_digital_bell", &[("OscMode", 12.0), ("Waveform", 3.0), ("Wavetable", 40.0), ("OscCtrl", 0.5), ("FilterType", 10.0), ("Cutoff", 6000.0), ("Decay", 2.5), ("Sustain", 0.2), ("Release", 1.5)]),
        ("fab_vs_glass_pad", &[("OscMode", 12.0), ("Waveform", 1.0), ("Wavetable", 18.0), ("OscCtrl", 0.6), ("FilterType", 10.0), ("Cutoff", 4000.0), ("Resonance", 0.15), ("Attack", 0.7), ("Sustain", 0.9), ("Release", 2.0), ("LfoDest", 2.0), ("LfoRate", 0.2), ("LfoAmount", 0.25)]),
        ("fab_ob_bright_poly", &[("OscMode", 0.0), ("Waveform", 0.0), ("Unison", 2.0), ("UniDetune", 14.0), ("FilterType", 5.0), ("Cutoff", 3200.0), ("Resonance", 0.1), ("Decay", 1.2), ("Sustain", 0.85), ("Release", 0.3), ("Osc2Level", 0.9), ("Osc2Waveform", 0.0), ("Osc2Detune", 8.0), ("Analog", 0.7), ("VelAmp", 0.0), ("VelFilter", 0.0)]),
        ("fab_jupiter_pluck", &[("OscMode", 0.0), ("Waveform", 0.0), ("Unison", 1.0), ("UniDetune", 6.0), ("FilterType", 6.0), ("Cutoff", 900.0), ("Resonance", 0.35), ("FilterEnv", 0.6), ("Decay", 0.3), ("Sustain", 0.0), ("Release", 0.3), ("Analog", 0.4), ("VelAmp", 0.0), ("VelFilter", 0.0), ("FEnvOn", 1.0), ("FEnvDecay", 0.3), ("FEnvSustain", 0.0), ("FEnvRelease", 0.3)]),
        ("fab_juno_brass", &[("OscMode", 10.0), ("Waveform", 0.0), ("FilterType", 6.0), ("Cutoff", 900.0), ("FilterEnv", 0.55), ("Attack", 0.08), ("Decay", 0.6), ("Sustain", 0.7), ("Release", 0.3), ("Analog", 0.1), ("VelAmp", 0.0), ("VelFilter", 0.0), ("SubLevel", 0.3), ("HpCutoff", 40.0)]),
        ("fab_303_slide_bass", &[("OscMode", 0.0), ("Waveform", 0.0), ("FilterType", 11.0), ("Cutoff", 350.0), ("Resonance", 0.6), ("FilterEnv", 0.5), ("Decay", 0.3), ("Sustain", 0.0), ("Release", 0.05), ("VoiceMode", 2.0), ("Glide", 0.07), ("Analog", 0.2), ("Accent", 0.5), ("GlideMode", 1.0), ("VelAmp", 0.0), ("VelFilter", 0.0), ("FEnvOn", 1.0), ("FEnvDecay", 0.3), ("FEnvSustain", 0.0), ("FEnvRelease", 0.05)]),
        ("fab_d_50_choir_pad", &[("OscMode", 13.0), ("Waveform", 0.0), ("OscCtrl", 0.5), ("FilterType", 13.0), ("Cutoff", 5000.0), ("Attack", 0.6), ("Sustain", 0.9), ("Release", 2.5), ("Analog", 0.1), ("VibMode", 2.0), ("VibRate", 5.0), ("VibDepth", 10.0)]),
        ("fab_ms_20_scream", &[("OscMode", 0.0), ("Waveform", 0.0), ("FilterType", 7.0), ("Cutoff", 900.0), ("Resonance", 0.9), ("FilterEnv", 0.5), ("Decay", 0.8), ("Sustain", 0.5), ("Release", 0.2), ("VoiceMode", 1.0), ("Osc2Level", 0.6), ("Osc2Waveform", 1.0), ("Osc2Pitch", 7.0), ("Analog", 0.6), ("VelAmp", 0.0), ("VelFilter", 0.0), ("HpCutoff", 300.0), ("HpRes", 0.5)]),
        ("fab_ppg_pad", &[("OscMode", 11.0), ("Waveform", 1.0), ("Wavetable", 25.0), ("OscCtrl", 0.4), ("FilterType", 9.0), ("Cutoff", 3000.0), ("Resonance", 0.2), ("Attack", 0.6), ("Sustain", 0.9), ("Release", 1.8), ("LfoDest", 2.0), ("LfoRate", 0.3), ("LfoAmount", 0.2)]),
        ("fab_cz_brass", &[("OscMode", 4.0), ("Waveform", 0.0), ("OscCtrl", 0.5), ("OscEnvAmount", 0.4), ("FilterOn", 0.0), ("Attack", 0.06), ("Decay", 0.6), ("Sustain", 0.7), ("Release", 0.25)]),
        ("fab_vz_bell", &[("OscMode", 14.0), ("Waveform", 0.0), ("Wavetable", 7.0), ("OscCtrl", 0.5), ("FilterOn", 0.0), ("Decay", 3.0), ("Sustain", 0.0), ("Release", 2.0)]),
];

/// Acrescentados em 24/12/2026 (pedido do Kalvin: "Aumenta a cobertura"): os parâmetros que
/// nenhum cenário mexia (`kv-golden cobertura`), começando pelos que mais mudam o som
/// (`kv-golden sensibilidade`). Todos os cenários começam com "cob_". O `kv-golden efetivo cob_`
/// confere que cada parâmetro daqui muda o som de pelo menos um cenário.
fn cobertura(v: &mut Vec<(String, Vec<(String, f32)>)>) {
    use crate::synth::ArpPasso as P;
    let so = |s: &str| -> Vec<(String, f32)> { ["PianoOn", "SynthOn", "OrganOn"].iter().map(|n| (n.to_string(), if n.starts_with(s) { 1.0 } else { 0.0 })).collect() };
    let rot = |r: usize| (ROTEIRO.to_string(), r as f32);
    let ctl = |m: u32| (CONTROLES.to_string(), m as f32);
    let kv = |xs: &[(&str, f32)]| -> Vec<(String, f32)> { xs.iter().map(|(k, x)| (k.to_string(), *x)).collect() };
    let amostras = || { let mut b = so("Piano"); b.push(("PianoModel".into(), 0.0)); b.push((BANCO.into(), 1.0)); b };

    // --- synth: grupos escritos com os nomes da camada A; cada um vale também nas camadas B, C e D
    // (o mesmo nome com "SynB", "SynC" ou "SynD" na frente, quando existe), com só aquela camada ligada
    let mut g: Vec<(&str, Vec<(String, f32)>)> = Vec::new();
    g.push(("envelope", { let mut b = kv(&[("Attack", 0.25), ("Decay", 0.6), ("Sustain", 0.3), ("Release", 0.8)]); b.push(rot(5)); b }));
    g.push(("afinacao", kv(&[("Pitch", 7.0), ("FineTune", 20.0)])));
    g.push(("env_osc", kv(&[("OscEnvAmount", 0.8), ("OscCtrl", 0.2), ("EnvOscCtrl", 0.7), ("OscEnvOn", 1.0), ("Waveform", 0.0)])));
    g.push(("env_osc_desligado", kv(&[("OscEnvAmount", 0.8), ("EnvOscCtrl", 0.7), ("OscEnvOn", 0.0)])));
    g.push(("sem_filtro", kv(&[("FilterOn", 0.0), ("Cutoff", 600.0), ("Resonance", 0.5)])));
    g.push(("filtro", kv(&[("Waveform", 1.0), ("FilterType", 2.0), ("Cutoff", 1200.0), ("Resonance", 0.7), ("FilterEnv", 0.5), ("FilterDrive", 0.5), ("KeyTrack", 1.0)])));
    g.push(("env_filtro", kv(&[("Cutoff", 500.0), ("FilterEnv", 0.8), ("FEnvOn", 1.0), ("FEnvAttack", 0.3), ("FEnvDecay", 0.5), ("FEnvSustain", 0.4), ("FEnvRelease", 0.9), ("FEnvInvertOn", 1.0)])));
    g.push(("forca", kv(&[("VelAmp", 0.0), ("VelFilter", 0.2), ("Cutoff", 700.0), ("FilterEnv", 0.6)])));
    g.push(("mono_grave", kv(&[("VoiceMode", 1.0), ("NotePrioMode", 1.0), ("Glide", 0.15)])));
    g.push(("mono_aguda", kv(&[("VoiceMode", 1.0), ("NotePrioMode", 2.0)])));
    // GLIDE só ligado: notas separadas (roteiro da nota repetida) não deslizam
    g.push(("glide_ligado", { let mut b = kv(&[("VoiceMode", 1.0), ("Glide", 0.3), ("GlideMode", 1.0), ("Release", 1.0)]); b.push(rot(2)); b }));
    g.push(("legato", kv(&[("VoiceMode", 2.0), ("Glide", 0.3), ("Accent", 1.0)])));
    g.push(("duo", kv(&[("VoiceMode", 3.0), ("Accent", 0.8)])));
    for f in 1..5 { g.push((["", "lfo_forma1", "lfo_forma2", "lfo_forma3", "lfo_forma4"][f], kv(&[("LfoShape", f as f32), ("LfoAmount", 0.6), ("LfoRate", 3.0), ("LfoDest", 0.0)]))); }
    g.push(("lfo_filtro", kv(&[("LfoAmount", 0.7), ("LfoRate", 5.0), ("LfoDest", 1.0), ("Cutoff", 1500.0)])));
    g.push(("vibrato", kv(&[("VibMode", 1.0), ("VibRate", 6.5), ("VibDepth", 60.0)])));
    g.push(("vibrato_atraso", kv(&[("VibMode", 2.0), ("VibRate", 6.5), ("VibDepth", 60.0), ("VibDelay", 0.8)])));
    g.push(("unison", kv(&[("Unison", 3.0), ("UniDetune", 60.0), ("Analog", 0.8)])));
    g.push(("sub_ruido", kv(&[("SubLevel", 0.8), ("NoiseLevel", 0.4)])));
    g.push(("ring", kv(&[("RingDepth", 0.8), ("RingSpeed", 400.0), ("RingEnv", 0.6)])));
    g.push(("passa_altas", kv(&[("HpCutoff", 600.0), ("HpRes", 0.8)])));
    g.push(("osc2", kv(&[("Osc2Level", 0.8), ("Osc2Waveform", 2.0), ("Osc2Pitch", 7.0), ("Osc2Detune", 10.0)])));
    g.push(("wavetable", kv(&[("OscMode", 1.0), ("Wavetable", 20.0), ("OscCtrl", 0.6)])));
    g.push(("fmx", kv(&[("OscMode", 3.0), ("FmBright", 12.0), ("FmGrain", 0.8), ("FmAlgorithm", 12.0), ("OscCtrl", 0.5)])));
    g.push(("fm4", kv(&[("OscMode", 8.0), ("Wavetable", 0.0), ("OscCtrl", 0.6), ("Fm4Op1Level", 0.8), ("Fm4Op2Level", 0.5), ("Fm4Op3Level", 0.3), ("Fm4Op4Level", 0.7), ("Fm4Op1Ratio", 2.0), ("Fm4Op2Ratio", 3.5), ("Fm4Op3Ratio", 0.5), ("Fm4Op4Ratio", 7.0), ("Fm4Feedback", 0.7), ("Fm4AntiAlias", 1.0)])));
    g.push(("fm4_envelopes", kv(&[("OscMode", 8.0), ("Wavetable", 0.0), ("OscCtrl", 0.6),
        ("Fm4Op1Attack", 0.2), ("Fm4Op2Attack", 0.05), ("Fm4Op3Attack", 0.3), ("Fm4Op4Attack", 0.1),
        ("Fm4Op1Decay", 0.5), ("Fm4Op2Decay", 0.4), ("Fm4Op3Decay", 0.6), ("Fm4Op4Decay", 0.3),
        ("Fm4Op1Sustain", 0.4), ("Fm4Op2Sustain", 0.2), ("Fm4Op3Sustain", 0.5), ("Fm4Op4Sustain", 0.3)])));
    // MORPH: a roda, o aftertouch e o pedal de expressão em rampa (pseudoparâmetro "Controles")
    for (nome, fonte, m) in [("morph_roda", "Wheel", 1u32), ("morph_aftertouch", "At", 2), ("morph_pedal", "Pedal", 4)] {
        let mut b = kv(&[("Cutoff", 1500.0), ("LfoAmount", 0.2), ("LfoRate", 4.0), ("LfoDest", 0.0), ("FilterEnv", 0.3)]);
        for (d, x) in [("Cutoff", 0.8), ("Res", 0.7), ("Ctrl", 0.9), ("FEnv", -0.6), ("Lfo", 0.8), ("Vol", -0.7)] { b.push((format!("Morph{fonte}{d}"), x)); }
        b.push(ctl(m));
        g.push((nome, b));
    }
    // arpejo: os ajustes gerais e um desenho de 32 passos, todos diferentes
    let arp = |xs: &[(&str, f32)]| { let mut b = kv(&[("ArpMode", 1.0), ("ArpRate", 240.0), ("ArpRange", 2.0)]); b.extend(kv(xs)); b.push(rot(0)); b };
    g.push(("arp_ajustes", arp(&[("ArpChance", 0.6), ("ArpKeyVel", 0.3), ("ArpOffset", 3.0), ("ArpRepeats", 2.0), ("ArpVary", 0.5), ("ArpLength", 0.5), ("ArpHuman", 0.4), ("ArpTrigger", 1.0), ("ArpSyncMode", 3.0)])));
    // GATE com ZIGZAG e dureza, como no syn_arp_nord_gate
    g.push(("arp_gate", { let mut b = arp(&[("ArpMode", 6.0), ("ArpPattern", 9.0), ("ArpPatternLength", 7.0), ("ArpRange", 2.5), ("ArpPolyDir", 2.0), ("ArpGateHard", 0.4)]); b.retain(|(k, x)| k != ROTEIRO && !(k == "ArpMode" && *x == 1.0) && !(k == "ArpRange" && *x == 2.0)); b.push(rot(7)); b }));
    g.push(("arp_ordem", arp(&[("ArpShift", 5.0), ("ArpShiftTimes", 2.0), ("ArpZigzag", 1.0), ("ArpMode", 3.0)])));
    g.push(("arp_escala", arp(&[("ArpScale", 2.0), ("ArpRoot", 3.0), ("ArpChord", 9.0), ("ArpChordInv", 2.0), ("ArpStrum", 0.6), ("ArpPolyDir", 2.0), ("ArpMode", 5.0)])));
    g.push(("arp_hold", { let mut b = arp(&[("ArpHold", 1.0), ("ArpHoldAdd", 1.0)]); b.retain(|(k, _)| k != ROTEIRO); b.push(rot(7)); b }));
    g.push(("arp_hold_fora", { let mut b = arp(&[("ArpHold", 1.0), ("ArpHoldOff", 1.0)]); b.retain(|(k, _)| k != ROTEIRO); b.push(rot(7)); b }));
    let mut desenho = arp(&[("ArpPattern", 9.0), ("ArpPatternLength", 32.0), ("ArpRate", 300.0), ("ArpSwing", 0.4), ("ArpSlideTime", 0.4), ("ArpRepeatFade", -0.6), ("ArpBright", 0.4), ("Cutoff", 2000.0)]);
    desenho.retain(|(k, x)| !(k == "ArpRate" && *x == 240.0));
    for i in 0..32u32 {
        let linhas = [1u32, 2, 4, 1 | 4, 8, 2 | 8, 16, 1 << 9][i as usize % 8];
        desenho.push((format!("ArpStepNotes{}", i + 1), P::notas(linhas, 50 + (i * 7) % 50, 1 + i % 3, i % 4)));
        desenho.push((format!("ArpStepShape{}", i + 1), P::forma(6 + (i * 5) % 14, [3, 12, -5, 7, 5, -12, 2][i as usize % 7], 70 + (i * 11) % 31)));
        desenho.push((format!("ArpStepExtra{}", i + 1), P::extra(i % 5 != 4, (i * 13) % 101) + P::extra2([0, 30, -40, 50][i as usize % 4], i % 3 == 1, i % 4, [0, 0, 0, 1, 0][i as usize % 5])));
    }
    // em 3 s o relógio não chega ao fim dos 32 passos: a segunda metade começa no passo 17
    // (ArpStart), indo e voltando (ArpPlayDir)
    let mut fim = desenho.clone();
    fim.extend(kv(&[("ArpStart", 16.0), ("ArpPlayDir", 2.0)]));
    g.push(("arp_desenho32", desenho));
    g.push(("arp_desenho32_fim", fim));
    let mut faixas = arp(&[("ArpPattern", 9.0), ("ArpPatternLength", 16.0), ("ArpLenVol", 5.0), ("ArpLenDur", 3.0), ("ArpLenPitch", 7.0), ("ArpLenRep", 5.0), ("ArpLenChance", 3.0), ("ArpLenPan", 6.0), ("ArpLenBright", 4.0), ("ArpLenDelay", 5.0), ("Cutoff", 2000.0)]);
    for i in 0..16u32 {
        faixas.push((format!("ArpStepNotes{}", i + 1), P::notas(1 << (i % 4), 40 + (i * 9) % 60, 1 + i % 4, 0)));
        faixas.push((format!("ArpStepShape{}", i + 1), P::forma(5 + (i * 3) % 15, [0, 7, 12, -12, 5][i as usize % 5], 60 + (i * 7) % 41)));
        faixas.push((format!("ArpStepExtra{}", i + 1), P::extra(false, (i * 17) % 101) + P::extra2([40, -30, 0, 60, -60][i as usize % 5], false, (i * 3) % 7, 0)));
    }
    g.push(("arp_faixas", faixas));
    // linha acima do acorde (ArpWrap "cala"): com uma tecla só (roteiro da nota repetida), a linha 2
    // e a 3 ficam acima dela
    let mut sobra = arp(&[("ArpPattern", 9.0), ("ArpPatternLength", 2.0), ("ArpWrap", 2.0)]);
    sobra.retain(|(k, _)| k != ROTEIRO);
    sobra.push(rot(2));
    for (i, l) in [1u32 | 2, 1 | 4].iter().enumerate() { sobra.push((format!("ArpStepNotes{}", i + 1), P::notas(*l, 45 + 15 * i as u32, 1, 0))); }
    g.push(("arp_sobra", sobra));

    // camada A: só o synth; camadas B, C e D: só aquela camada ligada
    for (l, pre) in [("a", ""), ("b", "SynB"), ("c", "SynC"), ("d", "SynD")] {
        for (nome, ps) in &g {
            let mut b = so("Synth");
            if !pre.is_empty() { b.push(("SynthLayerAOn".into(), 0.0)); b.push((format!("SynthLayer{}On", &pre[3..]), 1.0)); }
            for (k, x) in ps {
                let k2 = format!("{pre}{k}");
                b.push((if !pre.is_empty() && idx(&k2).is_some() { k2 } else { k.clone() }, *x));
            }
            v.push((format!("cob_syn{l}_{nome}"), b));
        }
    }
    // filtro de alta qualidade e as camadas com volume próprio, juntas
    let mut b = so("Synth"); b.extend(kv(&[("SynthFilterQuality", 1.0), ("FilterType", 7.0), ("Resonance", 0.9), ("Cutoff", 2500.0), ("FilterDrive", 0.6)])); v.push(("cob_syn_filtro_qualidade".into(), b));
    let mut b = so("Synth");
    b.extend(kv(&[("SynthLayerBOn", 1.0), ("SynthLayerCOn", 1.0), ("SynthLayerDOn", 1.0), ("SynthLayerAGain", 0.4), ("SynthLayerBGain", 1.3), ("SynthLayerCGain", 0.7), ("SynthLayerDGain", 1.1), ("SynBPitch", 12.0), ("SynCPitch", -12.0), ("SynDPitch", 7.0)]));
    v.push(("cob_syn_volume_camadas".into(), b));
    // divisão do teclado, volume e pan da seção, reforço geral e SOLO
    let mut b = so("Synth"); b.extend(kv(&[("SynthKeyLow", 50.0), ("SynthKeyHigh", 70.0), ("SynthGain", 0.6), ("SynthPan", -0.6), ("MasterGain", 0.7)])); v.push(("cob_syn_divisao".into(), b));
    let mut b = so("Organ"); b.extend(kv(&[("OrganKeyLow", 50.0), ("OrganKeyHigh", 70.0), ("OrganGain", 0.6), ("OrganPan", 0.6), ("OrganOctave", 1.0)])); b.push(rot(7)); v.push(("cob_org_divisao".into(), b));
    for m in [1.0, 2.0, 4.0, 5.0] {
        let mut b: Vec<(String, f32)> = kv(&[("PianoOn", 1.0), ("SynthOn", 1.0), ("OrganOn", 1.0), ("PianoModel", 1.0), ("SoloMask", m)]);
        b.push(rot(7)); v.push((format!("cob_solo{m}"), b));
    }
    // o que o teclado aceita: pedal, roda/bend, aftertouch e expressão desligados
    for (nome, k, r, c) in [("pedal", "AcceptSustain", 1usize, 0u32), ("roda_bend", "AcceptPbMod", 0, 9), ("aftertouch", "AcceptAftertouch", 0, 2), ("expressao", "AcceptExpression", 0, 4)] {
        let mut b = so("Synth"); b.extend(kv(&[(k, 0.0), ("VibMode", 1.0), ("VibDepth", 60.0), ("MorphPedalCutoff", 0.8), ("MorphAtCutoff", 0.8), ("Release", 0.5)]));
        b.push(rot(r)); if c != 0 { b.push(ctl(c)); }
        v.push((format!("cob_aceita_{nome}"), b));
    }
    // andamento: o arpejo e o eco no tempo da música
    let mut b = so("Synth"); b.extend(kv(&[("TempoBpm", 90.0), ("ArpMode", 1.0), ("ArpSyncMode", 3.0)])); b.push(rot(0));
    v.push(("cob_andamento".into(), b));

    // --- efeitos: a mesma lista na cadeia de cada camada (CAMADAS COM EFEITO PRÓPRIO ligado), no
    // master e onde faltava na seção
    let fx: [(&str, Vec<(&str, f32)>); 8] = [
        ("mod1", vec![("Mod1On", 1.0), ("Mod1Type", 3.0), ("Mod1Rate", 5.0), ("Mod1Amount", 0.7)]),
        ("mod2", vec![("Mod2On", 1.0), ("Mod2Type", 4.0), ("Mod2Rate", 1.5), ("Mod2Amount", 0.7)]),
        ("modtrig", vec![("Mod1On", 1.0), ("Mod1Type", 1.0), ("Mod1Rate", 0.7), ("Mod1Amount", 0.8), ("Mod2On", 1.0), ("Mod2Type", 2.0), ("Mod2Rate", 0.5), ("ModTrig", 1.0)]),
        ("amp", vec![("AmpOn", 1.0), ("AmpType", 2.0), ("Drive", 0.6), ("Bass", 4.0), ("Mid", -6.0), ("MidFreq", 2500.0), ("Treble", 5.0)]),
        ("comp", vec![("CompOn", 1.0), ("CompAmount", 0.8), ("CompFast", 1.0)]),
        ("delay", vec![("DelayOn", 1.0), ("DelayTime", 230.0), ("DelayFeedback", 0.6), ("DelayMix", 0.5), ("DelayPingPong", 1.0)]),
        ("reverb", vec![("ReverbOn", 1.0), ("ReverbType", 4.0), ("ReverbMix", 0.6), ("ReverbColor", 2.0)]),
        ("rig", vec![("RigOn", 1.0), ("RigPreType", 1.0), ("RigAmpType", 1.0), ("RigPreTone", 0.5), ("RigPreMix", 0.5), ("RigAmpMix", 0.5), ("RigMicType", 2.0), ("RigMicMix", 0.5), ("RigLevel", -6.0)]),
    ];
    let synth_fx = || { let mut b = so("Synth"); b.extend(kv(&[("Waveform", 0.0), ("Cutoff", 4000.0)])); b };
    let cadeias: Vec<(String, String, Vec<(String, f32)>)> = vec![
        ("syn".into(), "Synth".into(), synth_fx()),
        ("synb".into(), "SynthB".into(), { let mut b = synth_fx(); b.extend(kv(&[("SynthLayerAOn", 0.0), ("SynthLayerBOn", 1.0), ("SynthFxLayers", 1.0)])); b }),
        ("sync".into(), "SynthC".into(), { let mut b = synth_fx(); b.extend(kv(&[("SynthLayerAOn", 0.0), ("SynthLayerCOn", 1.0), ("SynthFxLayers", 1.0)])); b }),
        ("synd".into(), "SynthD".into(), { let mut b = synth_fx(); b.extend(kv(&[("SynthLayerAOn", 0.0), ("SynthLayerDOn", 1.0), ("SynthFxLayers", 1.0)])); b }),
        ("org".into(), "Organ".into(), { let mut b = so("Organ"); b.push(rot(7)); b }),
        ("orgb".into(), "OrganB".into(), { let mut b = so("Organ"); b.extend(kv(&[("OrganLayerAOn", 0.0), ("OrganLayerBOn", 1.0), ("OrganFxLayers", 1.0)])); b.push(rot(7)); b }),
        // (no arpejo: com o pedal ou o staccato, o AMP e o MOD 2 do piano B mudam com o tamanho do
        // bloco acima do que o `blocos` aceita)
        ("pnob".into(), "PianoB".into(), { let mut b = amostras(); b.extend(kv(&[("PianoLayerAOn", 0.0), ("PianoLayerBOn", 1.0), ("PianoFxLayers", 1.0)])); b.push(rot(0)); b }),
        ("master".into(), "Master".into(), synth_fx()),
    ];
    for (nome, sec, base) in &cadeias {
        for (f, ps) in &fx {
            // só onde algum parâmetro desse efeito ainda não tinha cenário (o resto já é testado)
            let ks: Vec<String> = ps.iter().map(|(k, _)| format!("{sec}{k}")).collect();
            if ks.iter().any(|k| idx(k).is_none()) { continue; }
            let mut b = base.clone();
            b.extend(ks.into_iter().zip(ps.iter().map(|p| p.1)));
            v.push((format!("cob_fx_{nome}_{f}"), b));
        }
    }
    // tudo desligado pelos botões gerais de efeito
    let mut b = synth_fx(); b.extend(kv(&[("SynthReverbOn", 1.0), ("SynthDelayOn", 1.0), ("EffectsOn", 0.0)])); v.push(("cob_fx_desligados".into(), b));
    let mut b = synth_fx(); b.extend(kv(&[("MasterReverbOn", 1.0), ("MasterDelayOn", 1.0), ("MasterFxOn", 0.0)])); v.push(("cob_fx_master_desligado".into(), b));

    // --- órgão: Leslie, camadas e a camada B por inteiro
    let leslie = |xs: &[(&str, f32)]| { let mut b = so("Organ"); b.extend(kv(xs)); b.push(rot(7)); b };
    v.push(("cob_org_leslie_lento".into(), leslie(&[("RotaryFast", 0.0), ("LeslieSlow", 1.3), ("LeslieBalance", 0.8), ("LeslieMics", 0.9)])));
    v.push(("cob_org_leslie_rapido".into(), leslie(&[("RotaryFast", 1.0), ("LeslieFast", 4.5), ("LeslieBalance", 0.2), ("LeslieMics", 0.1)])));
    let mut b = leslie(&[("LeslieAccel", 0.9)]); b.push(("RotaryFast@0.500".into(), 1.0)); b.push(("RotaryFast@1.700".into(), 0.0)); v.push(("cob_org_leslie_aceleracao".into(), b));
    let mut b = so("Organ");
    b.extend(kv(&[("OrganLayerAOn", 0.0), ("OrganLayerBOn", 1.0), ("OrgBDrawbar1", 0.0), ("OrgBDrawbar2", 4.0), ("OrgBDrawbar3", 6.0), ("OrgBDrawbar4", 8.0), ("OrgBDrawbar5", 2.0), ("OrgBDrawbar6", 5.0), ("OrgBDrawbar7", 3.0), ("OrgBDrawbar8", 7.0), ("OrgBDrawbar9", 1.0), ("OrgBOrganClick", 0.0)]));
    b.push(rot(7)); v.push(("cob_orgb_registro".into(), b));
    for (t, so_, fa) in [(1.0, 1.0, 0.0), (0.0, 0.0, 0.0)] {
        let mut b = so("Organ"); b.extend(kv(&[("OrganLayerAOn", 0.0), ("OrganLayerBOn", 1.0), ("OrgBPercOn", 1.0), ("OrgBPercThird", t), ("OrgBPercSoft", so_), ("OrgBPercFast", fa)]));
        b.push(rot(2)); v.push((format!("cob_orgb_perc_t{t}"), b));
    }
    for t in [0.0, 2.0] { let mut b = so("Organ"); b.extend(kv(&[("OrganLayerAOn", 0.0), ("OrganLayerBOn", 1.0), ("OrgBVibOn", 1.0), ("OrgBVibType", t)])); v.push((format!("cob_orgb_vib{t}"), b)); }
    let mut b = so("Organ"); b.extend(kv(&[("OrganLayerBOn", 1.0), ("OrganLayerAGain", 0.5), ("OrganLayerBGain", 1.3), ("OrgBDrawbar4", 8.0)])); b.push(rot(7)); v.push(("cob_org_volume_camadas".into(), b));

    // --- fita e vocoder
    let mut b = synth_fx(); b.extend(kv(&[("TapeOn", 1.0), ("TapeDrive", 6.0), ("TapeSpeedMode", 1.0), ("TapeMix", 0.5)])); v.push(("cob_fita".into(), b));
    let voc = |xs: &[(&str, f32)]| { let mut b = so("Synth"); b.extend(kv(&[("VocOn", 1.0), ("VocBands", 20.0)])); b.extend(kv(xs)); b };
    v.push(("cob_vocoder_vogais".into(), voc(&[("VocVowel", 0.8), ("VocFormant", 0.5), ("VocMix", 0.6)])));

    // --- filtros de época com acordes cheios (0.43.0: todas as vozes juntas em SIMD), em LEVE e ALTA,
    // com ressonância alta e DRIVE, e alguns na SOBREAMOSTRAGEM MÁXIMA
    let epoca = [(5, "sem"), (6, "ir3109"), (7, "ms20"), (8, "cs80"), (9, "ssm"), (10, "cem"), (11, "diodo"), (12, "arp"), (13, "digital")];
    for (t, nome) in epoca {
        for (q, qn) in [(0.0, "leve"), (1.0, "alta")] {
            let mut b = so("Synth");
            b.extend(kv(&[("FilterType", t as f32), ("SynthFilterQuality", q), ("Resonance", 0.85), ("Cutoff", 1400.0), ("FilterEnv", 0.6), ("FilterDrive", 0.5), ("SynthPolyphony", 16.0)]));
            b.push(rot(7));
            v.push((format!("cob_epoca_{nome}_{qn}"), b));
        }
    }
    for (t, nome) in [(6, "ir3109"), (8, "cs80"), (11, "diodo")] {
        let mut b = so("Synth");
        b.extend(kv(&[("FilterType", t as f32), ("SynthFilterQuality", 1.0), ("OversampleMode", 2.0), ("Resonance", 0.95), ("Cutoff", 900.0), ("FilterEnv", 0.8), ("SynthPolyphony", 16.0)]));
        b.push(rot(7));
        v.push((format!("cob_epoca_{nome}_alta_maxima"), b));
    }
    // --- qualidade FIEL (0.46.0): os mesmos acordes, com a saturação dentro do laço; mais 3 na
    // SOBREAMOSTRAGEM MÁXIMA e 2 bem fortes, onde a FIEL mais se afasta da ALTA
    for (t, nome) in epoca {
        let mut b = so("Synth");
        b.extend(kv(&[("FilterType", t as f32), ("SynthFilterQuality", 2.0), ("Resonance", 0.85), ("Cutoff", 1400.0), ("FilterEnv", 0.6), ("FilterDrive", 0.5), ("SynthPolyphony", 16.0)]));
        b.push(rot(7));
        v.push((format!("cob_epoca_{nome}_fiel"), b));
    }
    for (t, nome) in [(6, "ir3109"), (8, "cs80"), (11, "diodo")] {
        let mut b = so("Synth");
        b.extend(kv(&[("FilterType", t as f32), ("SynthFilterQuality", 2.0), ("OversampleMode", 2.0), ("Resonance", 0.95), ("Cutoff", 900.0), ("FilterEnv", 0.8), ("SynthPolyphony", 16.0)]));
        b.push(rot(7));
        v.push((format!("cob_epoca_{nome}_fiel_maxima"), b));
    }
    for (t, nome) in [(7, "ms20"), (9, "ssm")] {
        let mut b = so("Synth");
        b.extend(kv(&[("FilterType", t as f32), ("SynthFilterQuality", 2.0), ("Resonance", 1.0), ("Cutoff", 600.0), ("FilterEnv", 0.9), ("FilterDrive", 1.0), ("SynthPolyphony", 16.0)]));
        b.push(rot(7));
        v.push((format!("cob_epoca_{nome}_fiel_forte"), b));
    }
    // --- TOLERÂNCIA DAS VOZES (0.47.0): cada placa de voz com a sua diferença de afinação, corte,
    // tempo de envelope e volume; nos acordes (cada nota numa placa), com e sem o resto que muda
    // por nota (ANALOG, REALISMO), nos filtros de época FIEL, num motor que não é o ANALOG, em
    // envelopes lentos (onde a diferença de tempo aparece) e no MONO (uma placa só)
    let tol: [(&str, &[(&str, f32)]); 9] = [
        ("meia", &[("SynthVoiceTolerance", 0.5)]),
        ("cheia", &[("SynthVoiceTolerance", 1.0), ("FilterEnv", 0.6), ("Cutoff", 900.0)]),
        ("sem_analog", &[("SynthVoiceTolerance", 1.0), ("Analog", 0.0)]),
        ("realismo", &[("SynthVoiceTolerance", 0.8), ("Realism", 0.7)]),
        ("epoca_fiel", &[("SynthVoiceTolerance", 1.0), ("FilterType", 6.0), ("SynthFilterQuality", 2.0), ("Resonance", 0.85), ("FilterEnv", 0.6)]),
        ("maxima", &[("SynthVoiceTolerance", 1.0), ("OversampleMode", 2.0), ("FilterType", 2.0), ("Resonance", 0.7)]),
        ("motor_fm", &[("SynthVoiceTolerance", 1.0), ("OscMode", 2.0)]),
        ("envelope_lento", &[("SynthVoiceTolerance", 1.0), ("Attack", 0.8), ("Decay", 1.2), ("Sustain", 0.4), ("Release", 1.5), ("FilterEnv", 0.7), ("Cutoff", 600.0)]),
        ("mono", &[("SynthVoiceTolerance", 1.0), ("VoiceMode", 1.0), ("Glide", 0.1)]),
    ];
    for (nome, xs) in tol {
        let mut b = so("Synth");
        b.extend(kv(xs));
        b.extend(kv(&[("SynthPolyphony", 16.0)]));
        b.push(rot(7));
        v.push((format!("cob_tol_{nome}"), b));
    }
    // as camadas B, C e D seguem a mesma TOLERÂNCIA (a camada B sozinha)
    let mut b = so("Synth");
    b.extend(kv(&[("SynthVoiceTolerance", 1.0), ("SynthLayerAOn", 0.0), ("SynthLayerBOn", 1.0), ("SynBFilterEnv", 0.6), ("SynthPolyphony", 16.0)]));
    b.push(rot(7));
    v.push(("cob_tol_camada_b".into(), b));
    // --- FIDELIDADE MOOG (0.57.0): o 3º oscilador do Minimoog (cada forma, afinado em quinta e
    // desafinado), a escada em 18, 12 e 6 dB (com e sem ressonância), o OVERLOAD (fraco e forte,
    // com ressonância alta, onde o laço mais pesa), tudo junto na SOBREAMOSTRAGEM MÁXIMA, no MONO
    // e no motor FM (onde o 3º oscilador não toca) e a camada B sozinha
    let moog: [(&str, &[(&str, f32)]); 16] = [
        ("osc3_serra", &[("Osc3Level", 0.8), ("Osc3Waveform", 0.0), ("Osc3Detune", 7.0)]),
        ("osc3_pulso", &[("Osc3Level", 0.8), ("Osc3Waveform", 1.0), ("Osc3Pitch", -12.0)]),
        ("osc3_tri", &[("Osc3Level", 1.0), ("Osc3Waveform", 2.0), ("Osc3Pitch", 7.0)]),
        ("osc3_seno", &[("Osc3Level", 0.6), ("Osc3Waveform", 3.0), ("Osc3Pitch", 24.0), ("Osc3Detune", -20.0)]),
        ("osc3_com_osc2", &[("Osc3Level", 0.7), ("Osc2Level", 0.7), ("Osc2Detune", -6.0), ("Osc3Detune", 6.0), ("FilterType", 2.0), ("Cutoff", 1200.0), ("FilterEnv", 0.6)]),
        ("escada_18", &[("FilterType", 2.0), ("LadderSlopeMode", 1.0), ("Cutoff", 900.0), ("Resonance", 0.5), ("FilterEnv", 0.6)]),
        ("escada_12", &[("FilterType", 2.0), ("LadderSlopeMode", 2.0), ("Cutoff", 900.0), ("Resonance", 0.5), ("FilterEnv", 0.6)]),
        ("escada_6", &[("FilterType", 2.0), ("LadderSlopeMode", 3.0), ("Cutoff", 900.0), ("Resonance", 0.5), ("FilterEnv", 0.6)]),
        ("escada_12_ressonante", &[("FilterType", 2.0), ("LadderSlopeMode", 2.0), ("Cutoff", 700.0), ("Resonance", 0.95), ("FilterEnv", 0.8)]),
        ("overload_fraco", &[("FilterType", 2.0), ("FilterOverload", 0.3), ("Cutoff", 1500.0), ("Resonance", 0.4)]),
        ("overload_forte", &[("FilterType", 2.0), ("FilterOverload", 1.0), ("Cutoff", 900.0), ("Resonance", 0.9), ("FilterEnv", 0.7)]),
        ("overload_outro_filtro", &[("FilterType", 0.0), ("FilterOverload", 0.7), ("Cutoff", 1200.0), ("Resonance", 0.6)]),
        ("tudo_maxima", &[("Osc3Level", 0.8), ("Osc3Pitch", -12.0), ("FilterType", 2.0), ("LadderSlopeMode", 1.0), ("FilterOverload", 0.6), ("OversampleMode", 2.0), ("Resonance", 0.8), ("Cutoff", 800.0)]),
        ("tudo_mono", &[("Osc3Level", 0.8), ("Osc3Detune", 9.0), ("FilterType", 2.0), ("FilterOverload", 0.5), ("VoiceMode", 1.0), ("Glide", 0.1)]),
        ("tudo_fiel", &[("Osc3Level", 0.5), ("FilterType", 2.0), ("SynthFilterQuality", 2.0), ("LadderSlopeMode", 2.0), ("FilterOverload", 0.4), ("Resonance", 0.85), ("FilterEnv", 0.6)]),
        ("motor_fm", &[("Osc3Level", 1.0), ("OscMode", 2.0), ("FilterType", 2.0), ("LadderSlopeMode", 3.0), ("FilterOverload", 0.5)]),
    ];
    for (nome, xs) in moog {
        let mut b = so("Synth");
        b.extend(kv(xs));
        b.extend(kv(&[("SynthPolyphony", 16.0)]));
        b.push(rot(7));
        v.push((format!("cob_moog_{nome}"), b));
    }
    let mut b = so("Synth");
    b.extend(kv(&[("SynthLayerAOn", 0.0), ("SynthLayerBOn", 1.0), ("SynBOsc3Level", 0.8), ("SynBFilterType", 2.0), ("SynBLadderSlopeMode", 2.0), ("SynBFilterOverload", 0.6), ("SynthPolyphony", 16.0)]));
    b.push(rot(7));
    v.push(("cob_moog_camada_b".into(), b));
}

// ---------------------------------------------------------------------------------------------
// Roteiros e banco de teste (21/12/2026)
//
// Até a 0.21.0 todo cenário tocava o mesmo roteiro (nove notas em arpejo, soltas aos 2 s). Isso
// não passa pelo pedal, pelo meio pedal, pela nota repetida, pela curva de força, pelas pontas do
// teclado nem pelo roubo de vozes, que são justamente o que muda quando se mexe no timbre de um
// piano. E o piano de amostras (PianoModel 0) ficava mudo, porque não havia arquivo para abrir.
//
// Pseudoparâmetros resolvem isso sem mudar os cenários antigos:
// - "Roteiro" (0..ROTEIROS.len()-1) escolhe o que é tocado. 0 é o arpejo de sempre, igual bit a bit.
// - "Nome@0.700" muda o parâmetro 0,7 s depois do começo, com o som tocando (`troca_de`).
// - "BancoTeste" (1) abre no piano um banco de amostras gerado pelo próprio kv-golden (`banco_teste`):
//   15 notas, 3 camadas de força, amostras com pedal e de soltura, laço no fim, 32 kHz.
// Eles não existem na tabela de parâmetros do motor: `preparar` os separa dos parâmetros reais.
// ---------------------------------------------------------------------------------------------

use crate::engine::{param_info, KvEngine, NUM_PARAMS};
use std::path::PathBuf;

/// Pseudoparâmetro: qual roteiro tocar (índice em `ROTEIROS`).
pub const ROTEIRO: &str = "Roteiro";
/// Pseudoparâmetro: 1 abre no piano o banco de amostras de teste; 2, o mesmo banco com o loop
/// indo até o último quadro de cada amostra (`banco_laco_fim`).
pub const BANCO: &str = "BancoTeste";
/// Pseudoparâmetro (24/12/2026): mexe nos controles durante o roteiro, somando os que pedir:
/// 1 roda de modulação, 2 aftertouch, 4 pedal de expressão, 8 pitch bend. Até aqui nenhum roteiro
/// mexia neles, e o MORPH (roda, aftertouch e pedal) não tinha como ser testado. Ver `controles`.
pub const CONTROLES: &str = "Controles";

/// Nomes dos roteiros, na ordem do valor de "Roteiro". Só acrescentar no fim.
pub const ROTEIROS: [&str; 8] = ["arpejo", "pedal", "repetida", "dinamica", "extremos", "staccato", "trilo", "acordes"];

/// Um acontecimento do roteiro.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Evento {
    /// tecla, força (1..127)
    On(u8, u8),
    Off(u8),
    /// controlador, valor
    Cc(u8, u8),
    /// pitch bend (-1..1)
    Bend(f32),
    /// índice do parâmetro, valor
    Param(usize, f32),
    /// canal MIDI dos próximos acontecimentos (0 = sem canal)
    Canal(u8),
}

/// Pseudoparâmetro das trocas: "Nome@segundos" muda o parâmetro com o som tocando ("Bend@segundos",
/// o pitch bend). Devolve (nome, segundos).
pub fn troca_de(k: &str) -> Option<(&str, f64)> {
    let (n, t) = k.split_once('@')?;
    Some((n, t.parse().unwrap_or_else(|_| panic!("troca sem o tempo: {k}"))))
}

/// O roteiro `rot` com as trocas do cenário nos seus lugares (na mesma hora, a troca vem antes).
pub fn eventos_do(params: &[(String, f32)], rot: usize, sr: usize) -> Vec<(usize, Evento)> {
    let mut v: Vec<(usize, Evento)> = params
        .iter()
        .filter_map(|(k, x)| {
            let (n, t) = troca_de(k)?;
            let ev = if n == "Bend" { Evento::Bend(*x) } else { Evento::Param(idx(n).unwrap_or_else(|| panic!("parâmetro desconhecido na troca: {n}")), *x) };
            Some(((t * sr as f64).round() as usize, ev))
        })
        .collect();
    v.extend(eventos(rot, sr));
    if let Some((_, x)) = params.iter().find(|(k, _)| k == CONTROLES) {
        v.extend(controles(*x as u32, sr));
    }
    v.sort_by_key(|e| e.0);
    v
}

/// Os controles do pseudoparâmetro "Controles" (máscara: 1 roda, 2 aftertouch, 4 expressão,
/// 8 bend, 16 una corda, 32 sostenuto, 64 ALL NOTES OFF, 128 ALL SOUND OFF, 256 canais), em rampas de 0,2 a 2,4 s, a cada 40 ms: cada um sobe até o fim e volta, em
/// tempos diferentes, e termina em repouso (roda, aftertouch e bend em 0, expressão no máximo).
pub fn controles(mask: u32, sr: usize) -> Vec<(usize, Evento)> {
    let s = |seg: f64| (seg * sr as f64).round() as usize;
    let mut v = Vec::new();
    // subida até o pico em `pico` e volta a zero em `fim` (0..1)
    let rampa = |t: f64, ini: f64, pico: f64, fim: f64| -> f64 {
        if t <= ini || t >= fim { 0.0 } else if t <= pico { (t - ini) / (pico - ini) } else { (fim - t) / (fim - pico) }
    };
    for i in 0..=55 {
        let t = 0.2 + 0.04 * i as f64;
        let cc = |x: f64| (x * 127.0).round().clamp(0.0, 127.0) as u8;
        if mask & 1 != 0 { v.push((s(t), Evento::Cc(1, cc(rampa(t, 0.2, 1.0, 2.4))))); }
        if mask & 2 != 0 { v.push((s(t), Evento::Cc(crate::engine::CC_AFTERTOUCH, cc(rampa(t, 0.3, 1.4, 2.4))))); }
        if mask & 4 != 0 { v.push((s(t), Evento::Cc(11, cc(1.0 - 0.8 * rampa(t, 0.2, 1.2, 2.4))))); }
        if mask & 8 != 0 { v.push((s(t), Evento::Bend((rampa(t, 0.4, 1.0, 2.0) * 0.5) as f32))); }
    }
    // 16: una corda pisado de 0,1 a 2,4 s; 32: sostenuto pisado em 0,5 s (prende o que está
    // soando) e solto em 2,4 s
    if mask & 16 != 0 { v.push((s(0.1), Evento::Cc(67, 127))); v.push((s(2.4), Evento::Cc(67, 0))); }
    if mask & 32 != 0 { v.push((s(0.5), Evento::Cc(66, 127))); v.push((s(2.4), Evento::Cc(66, 0))); }
    // 64 e 128 (25/12/2026): ALL NOTES OFF (CC 123) ou ALL SOUND OFF (CC 120) em 1,0 s, com notas
    // seguras, pedal e camadas tocando: tudo para, como o pânico
    if mask & 64 != 0 { v.push((s(1.0), Evento::Cc(123, 0))); }
    if mask & 128 != 0 { v.push((s(1.0), Evento::Cc(120, 0))); }
    // 256 (25/12/2026): com MIDI por seção, o Ré 4 entra pelo canal 2 em 0,1 s, um note-off do
    // mesmo Ré 4 chega pelo canal 1 em 0,6 s (não pode soltar) e o do canal 2 em 1,6 s
    if mask & 256 != 0 {
        for (t, ch, ev) in [(0.1, 2u8, Evento::On(62, 100)), (0.6, 1, Evento::Off(62)), (1.6, 2, Evento::Off(62))] {
            v.push((s(t), Evento::Canal(ch)));
            v.push((s(t), ev));
            v.push((s(t), Evento::Canal(0)));
        }
    }
    v
}

/// Índice do parâmetro pelo nome (os pseudoparâmetros não estão na tabela).
pub fn idx(name: &str) -> Option<usize> {
    (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false))
}

/// Separa os pseudoparâmetros: (roteiro, banco de teste (0 nenhum), parâmetros do motor).
pub fn separar(params: &[(String, f32)]) -> (usize, u8, Vec<(String, f32)>) {
    let mut rot = 0usize;
    let mut banco = 0u8;
    let mut resto = Vec::with_capacity(params.len());
    for (k, x) in params {
        match k.as_str() {
            ROTEIRO => rot = (x.max(0.0) as usize).min(ROTEIROS.len() - 1),
            BANCO => banco = x.round().clamp(0.0, 2.0) as u8,
            CONTROLES => {}
            _ if k.contains('@') => {}
            _ => resto.push((k.clone(), *x)),
        }
    }
    (rot, banco, resto)
}

/// Aplica os parâmetros do cenário no motor e, se pedir, abre o banco de teste no piano
/// (espera ficar pronto, até 30 s). Devolve o roteiro. Fora da thread de áudio.
pub fn preparar(e: &KvEngine, params: &[(String, f32)]) -> usize {
    let (rot, banco, resto) = separar(params);
    for (k, x) in &resto {
        let i = idx(k).unwrap_or_else(|| panic!("parâmetro desconhecido no cenário: {k}"));
        e.set_param(i, *x);
    }
    if banco > 0 {
        // o mesmo banco no piano e na camada B do piano
        let sfz = if banco == 2 { banco_laco_fim() } else { banco_teste() };
        e.load_piano(&sfz);
        e.load_piano(std::path::Path::new(&format!("PB|{}", sfz.display())));
        let t0 = std::time::Instant::now();
        while e.piano_status() != crate::piano::STATUS_READY || e.piano_b_status() != crate::piano::STATUS_READY {
            assert!(e.piano_status() != crate::piano::STATUS_ERROR && e.piano_b_status() != crate::piano::STATUS_ERROR, "o banco de teste não abriu");
            assert!(t0.elapsed().as_secs() < 30, "o banco de teste demorou demais para abrir");
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    rot
}

/// Acontecimentos do roteiro `rot` em (amostra, evento), em ordem de tempo, para 3 s de áudio.
/// Todos soltam as teclas e o pedal antes de 2,7 s (o fim mostra a soltura e a cauda).
pub fn eventos(rot: usize, sr: usize) -> Vec<(usize, Evento)> {
    let s = |seg: f64| (seg * sr as f64).round() as usize;
    let mut v: Vec<(usize, Evento)> = Vec::new();
    match rot {
        // 1. pedal: acorde preso pelo pedal depois de soltar as teclas, notas novas por cima, meio
        //    pedal, pedal solto, e uma nota grave com o pedal pisado de novo (ressonância das cordas)
        1 => {
            v.push((0, Evento::Cc(64, 127)));
            for (i, k) in [48u8, 55, 60, 64].iter().enumerate() { v.push((s(0.03 * i as f64), Evento::On(*k, 80))); }
            for k in [48u8, 55, 60, 64] { v.push((s(0.5), Evento::Off(k))); }
            v.push((s(0.8), Evento::On(67, 90)));
            v.push((s(0.85), Evento::On(72, 70)));
            v.push((s(1.0), Evento::Off(67)));
            v.push((s(1.0), Evento::Off(72)));
            v.push((s(1.2), Evento::Cc(64, 60)));
            v.push((s(1.6), Evento::Cc(64, 0)));
            v.push((s(1.9), Evento::Cc(64, 127)));
            v.push((s(2.0), Evento::On(36, 110)));
            v.push((s(2.3), Evento::Off(36)));
            v.push((s(2.6), Evento::Cc(64, 0)));
        }
        // 2. nota repetida: a mesma tecla batida de novo enquanto ainda soa (estado preservado),
        //    staccato curto e uma repetição rápida no agudo
        2 => {
            for (t, vel) in [(0.0, 100u8), (0.2, 40), (0.4, 90), (0.55, 60), (0.7, 127)] { v.push((s(t), Evento::On(60, vel))); }
            v.push((s(0.9), Evento::Off(60)));
            v.push((s(1.2), Evento::On(60, 70)));
            v.push((s(1.25), Evento::Off(60)));
            for (i, vel) in [90u8, 80, 100, 70].iter().enumerate() { v.push((s(1.5 + 0.12 * i as f64), Evento::On(72, *vel))); }
            v.push((s(2.0), Evento::Off(72)));
        }
        // 3. curva de força: a mesma tecla de 1 a 127 (troca de camada, brilho e volume)
        3 => {
            for (i, vel) in [1u8, 10, 20, 32, 45, 58, 70, 82, 95, 108, 118, 127].iter().enumerate() {
                let t = 0.22 * i as f64;
                v.push((s(t), Evento::On(60, *vel)));
                v.push((s(t + 0.2), Evento::Off(60)));
            }
        }
        // 4. pontas do teclado e a divisa dos abafadores (89 em diante não tem abafador no piano)
        4 => {
            for (t, k, vel) in [(0.0, 21u8, 127u8), (0.1, 108, 127), (0.2, 89, 100), (0.25, 88, 100), (0.3, 23, 90), (0.35, 106, 90)] { v.push((s(t), Evento::On(k, vel))); }
            for k in [21u8, 108, 89, 88, 23, 106] { v.push((s(0.6), Evento::Off(k))); }
            v.push((s(1.0), Evento::On(21, 30)));
            v.push((s(1.05), Evento::On(108, 30)));
            v.push((s(1.8), Evento::Off(21)));
            v.push((s(1.8), Evento::Off(108)));
        }
        // 5. staccato e acorde longo: abafador no meio do ataque, acorde pianíssimo e um acorde
        //    forte segurado (cauda e batimento)
        5 => {
            let ac = [48u8, 55, 60, 64, 67];
            for k in ac { v.push((0, Evento::On(k, 127))); v.push((s(0.08), Evento::Off(k))); }
            for k in ac { v.push((s(0.6), Evento::On(k, 20))); v.push((s(0.7), Evento::Off(k))); }
            for k in ac { v.push((s(1.2), Evento::On(k, 100))); v.push((s(2.6), Evento::Off(k))); }
        }
        // 6. trilo rápido no agudo sobre um baixo segurado
        6 => {
            v.push((0, Evento::On(36, 90)));
            let mut t = 0.0;
            let mut i = 0;
            while t < 1.5 {
                let k = if i % 2 == 0 { 72u8 } else { 74 };
                v.push((s(t), Evento::On(k, if i % 2 == 0 { 70 } else { 85 })));
                v.push((s(t + 0.05), Evento::Off(k)));
                t += 0.06;
                i += 1;
            }
            v.push((s(2.0), Evento::Off(36)));
        }
        // 7. acordes cheios com pedal: muitas vozes ao mesmo tempo (roubo de vozes, soma, pico)
        7 => {
            v.push((0, Evento::Cc(64, 127)));
            let acordes: [[u8; 10]; 4] = [
                [36, 43, 48, 52, 55, 60, 64, 67, 72, 76],
                [38, 45, 50, 53, 57, 62, 65, 69, 74, 77],
                [40, 47, 52, 56, 59, 64, 68, 71, 76, 80],
                [33, 40, 45, 48, 52, 57, 60, 64, 69, 72],
            ];
            for (j, ac) in acordes.iter().enumerate() {
                let t = 0.4 * j as f64;
                for (i, k) in ac.iter().enumerate() { v.push((s(t), Evento::On(*k, 60 + (i as u8 * 6) % 60))); }
                for k in ac { v.push((s(t + 0.3), Evento::Off(*k))); }
            }
            v.push((s(2.0), Evento::Cc(64, 0)));
        }
        // 0. o arpejo de sempre (igual bit a bit ao kv-golden até a 0.21.0)
        _ => {
            let keys = [36u8, 48, 55, 60, 64, 67, 72, 79, 84];
            for (b, &k) in keys.iter().enumerate() { v.push((b * 4096, Evento::On(k, 60 + b as u8 * 7))); }
            for &k in &keys { v.push((sr * 2, Evento::Off(k))); }
        }
    }
    v.sort_by_key(|e| e.0);
    v
}

/// Manda um acontecimento para o motor.
pub fn tocar(e: &mut KvEngine, ev: Evento) {
    match ev {
        Evento::On(k, vel) => e.note_on(k, vel),
        Evento::Off(k) => e.note_off(k),
        Evento::Cc(n, x) => e.controller(n, x),
        Evento::Bend(x) => e.pitch_bend(x),
        Evento::Param(i, x) => e.set_param(i, x),
        Evento::Canal(c) => e.set_channel(c),
    }
}

// ---------------- banco de amostras de teste ----------------

/// seno e cosseno só com soma e multiplicação (série de Taylor em f64): o banco sai igual, bit a
/// bit, no Windows e no Linux (as funções `sin`/`exp` do sistema podem diferir no último bit)
fn sin_cos(x: f64) -> (f64, f64) {
    let (mut s, mut c) = (0.0, 0.0);
    let (mut ts, mut tc) = (x, 1.0);
    for n in 0..30 {
        s += ts;
        c += tc;
        let a = (2 * n + 2) as f64;
        ts *= -x * x / (a * (a + 1.0));
        tc *= -x * x / ((a - 1.0) * a);
    }
    (s, c)
}

/// exp(-x) para x pequeno (decaimento por amostra), pela fração de Padé (2,2): só soma, multiplicação e divisão
fn exp_neg(x: f64) -> f64 {
    let (a, b) = (1.0 - x / 2.0 + x * x / 12.0, 1.0 + x / 2.0 + x * x / 12.0);
    a / b
}

/// Uma amostra sintética de piano (estéreo): parciais com inarmonicidade, duas cordas
/// levemente desafinadas (batimento), queda mais rápida nos parciais altos e uma batida curta de
/// martelo. `brilho` 0..1, `queda` em segundos (tempo de -60 dB da fundamental).
fn nota_teste(nota: u8, sr: f64, segundos: f64, brilho: f64, queda: f64, soltura: bool) -> [Vec<f32>; 2] {
    let n = (segundos * sr) as usize;
    let mut f0 = 440.0f64;
    let semis = i32::from(nota) - 69;
    for _ in 0..semis.unsigned_abs() {
        f0 = if semis > 0 { f0 * 1.059_463_094_359_295_3 } else { f0 / 1.059_463_094_359_295_3 };
    }
    let t = (f64::from(nota) - 21.0) / 87.0;
    let b_inh = 0.00008 + 0.0012 * t * t;
    let mut l = vec![0f32; n];
    let mut r = vec![0f32; n];
    let mut k = 1usize;
    while k <= 40 {
        let kf = k as f64;
        let fk = kf * f0 * (1.0 + b_inh * kf * kf).sqrt();
        if fk > 0.42 * sr {
            break;
        }
        let amp = if soltura { 0.3 / kf } else { brilho.powf_det(k - 1) / kf };
        // T60 por parcial: os altos morrem antes
        let t60 = if soltura { 0.06 } else { queda / (1.0 + 0.35 * (kf - 1.0)) };
        let dec = exp_neg(6.907_755_278_982_137 / (t60 * sr));
        for (corda, det) in [(0usize, 1.0f64), (1, 1.0 + 0.0004 * (1.0 + t))] {
            let (s, c) = sin_cos(std::f64::consts::TAU * fk * det / sr);
            let (mut zr, mut zi) = (1.0f64, 0.0f64);
            let mut g = amp * 0.25;
            // cada corda mais de um lado: dá largura estéreo
            let (gl, gr) = if corda == 0 { (0.65, 0.35) } else { (0.35, 0.65) };
            for i in 0..n {
                let y = (zi * g) as f32;
                l[i] += y * gl;
                r[i] += y * gr;
                let nr = zr * c - zi * s;
                zi = zr * s + zi * c;
                zr = nr;
                g *= dec;
            }
        }
        k += 1;
    }
    // batida do martelo: ruído (xorshift) passa-baixa, uns 15 ms
    let mut rng: u32 = 0x1234_5678 ^ u32::from(nota).wrapping_mul(2_654_435_761);
    let (mut lp, mut env) = (0f64, 0.04 * brilho);
    let dec = exp_neg(1.0 / (0.005 * sr));
    for i in 0..n.min((0.05 * sr) as usize) {
        rng ^= rng << 13;
        rng ^= rng >> 17;
        rng ^= rng << 5;
        let w = f64::from(rng) / f64::from(u32::MAX) * 2.0 - 1.0;
        lp += (w - lp) * 0.3;
        let y = (lp * env) as f32;
        l[i] += y;
        r[i] += y * 0.8;
        env *= dec;
    }
    [l, r]
}

trait PowDet {
    fn powf_det(self, n: usize) -> f64;
}
impl PowDet for f64 {
    /// potência inteira por multiplicação (determinística)
    fn powf_det(self, n: usize) -> f64 {
        let mut x = 1.0;
        for _ in 0..n {
            x *= self;
        }
        x
    }
}

/// Gera (uma vez por processo) o banco de teste numa pasta temporária e devolve o .sfz.
/// 15 notas (24 a 108, de 6 em 6), camadas de força 1-40, 41-85 e 86-127, duas camadas com o
/// pedal pisado (locc64=64) e uma de soltura; 32 kHz (a reamostragem para 48 kHz não é inteira).
pub fn banco_teste() -> PathBuf {
    static FEITO: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    // o nome da pasta muda quando o arquivo muda (25/12/2026: loop_end passou a contar o último
    // quadro): um kv-golden de outra versão rodando ao mesmo tempo não troca o banco deste
    FEITO.get_or_init(|| gera_banco("kv-golden-banco-1b", 3)).clone()
}

/// O banco de teste com o loop indo até o último quadro (loop_end = último quadro), como as
/// amostras Nord e muitos SFZ (25/12/2026: antes a nota morria ao chegar no fim da amostra).
pub fn banco_laco_fim() -> PathBuf {
    static FEITO: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
    FEITO.get_or_init(|| gera_banco("kv-golden-banco-2", 1)).clone()
}

/// Gera o banco na pasta temporária `pasta`; o loop termina `antes` quadros antes do fim.
fn gera_banco(pasta: &str, antes: u32) -> PathBuf {
    {
        {
            let dir = std::env::temp_dir().join(pasta);
            std::fs::create_dir_all(&dir).expect("pasta do banco de teste");
            let sr = 32_000u32;
            let mut sfz = String::from("// banco de teste do kv-golden (gerado; não editar)\n");
            let grava = |nome: &str, ch: &[Vec<f32>; 2], lp: Option<(u32, u32)>| {
                // grava com outro nome e renomeia: dois processos ao mesmo tempo não se atrapalham
                let tmp = dir.join(format!("{nome}.{}.tmp", std::process::id()));
                crate::wav::write_pcm(&tmp, sr, 16, &[&ch[0], &ch[1]], lp).expect("grava amostra de teste");
                std::fs::rename(&tmp, dir.join(nome)).expect("renomeia amostra de teste");
            };
            for (i, nota) in (24u8..=108).step_by(6).enumerate() {
                let lo = if i == 0 { 21 } else { nota - 3 };
                let hi = if nota >= 108 { 108 } else { nota + 2 };
                let t = f64::from(nota - 24) / 84.0;
                let queda = 9.0 - 7.5 * t;
                let seg = 1.2;
                // loop_end é o último quadro do loop
                let laco = ((0.8 * f64::from(sr)) as u32, (seg * f64::from(sr)) as u32 - antes);
                for (cam, (lovel, hivel, brilho)) in [(1u8, 40u8, 0.35), (41, 85, 0.55), (86, 127, 0.75)].iter().enumerate() {
                    let nome = format!("n{nota}_v{cam}.wav");
                    grava(&nome, &nota_teste(nota, f64::from(sr), seg, *brilho, queda, false), None);
                    sfz += &format!("<region> sample={nome} lokey={lo} hikey={hi} pitch_keycenter={nota} lovel={lovel} hivel={hivel} loop_mode=loop_continuous loop_start={} loop_end={}\n", laco.0, laco.1);
                }
                for (cam, (lovel, hivel, brilho)) in [(1u8, 70u8, 0.45), (71, 127, 0.7)].iter().enumerate() {
                    let nome = format!("n{nota}_p{cam}.wav");
                    grava(&nome, &nota_teste(nota, f64::from(sr), seg, *brilho, queda * 1.3, false), None);
                    sfz += &format!("<region> sample={nome} lokey={lo} hikey={hi} pitch_keycenter={nota} lovel={lovel} hivel={hivel} locc64=64 hicc64=127 loop_mode=loop_continuous loop_start={} loop_end={}\n", laco.0, laco.1);
                }
                let nome = format!("n{nota}_r.wav");
                grava(&nome, &nota_teste(nota, f64::from(sr), 0.25, 0.5, 0.1, true), None);
                sfz += &format!("<region> sample={nome} lokey={lo} hikey={hi} pitch_keycenter={nota} trigger=release\n");
            }
            let tmp = dir.join(format!("teste.sfz.{}.tmp", std::process::id()));
            std::fs::write(&tmp, sfz).expect("grava o sfz de teste");
            let sfz = dir.join("teste.sfz");
            std::fs::rename(&tmp, &sfz).expect("renomeia o sfz de teste");
            sfz
        }
    }
}
