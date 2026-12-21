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
    v
}
