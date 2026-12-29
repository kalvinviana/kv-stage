use super::*;

/// Duas bibliotecas diferentes com um "Piano.sfz" cada: as duas aparecem no catálogo (antes,
/// só a primeira, porque a repetição era conferida só pelo nome).
#[test]
fn sfz_de_bibliotecas_diferentes_com_o_mesmo_nome_aparecem_os_dois() {
    let dir = std::env::temp_dir().join(format!("kv_scan_sfz_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for lib in ["Grand A", "Grand B"] {
        std::fs::create_dir_all(dir.join(lib)).unwrap();
        std::fs::write(dir.join(lib).join("Piano.sfz"), "<region> sample=a.wav\n").unwrap();
    }
    let cat = scan(&dir);
    let _ = std::fs::remove_dir_all(&dir);
    let sfz: Vec<&Sound> = cat.pianos.iter().chain(&cat.amostras).filter(|s| s.path.ends_with("Piano.sfz")).collect();
    assert_eq!(sfz.len(), 2, "{:?}", sfz.iter().map(|s| &s.path).collect::<Vec<_>>());
}

/// O índice do ZIP diz que a entrada tem 4 GB num pacote de poucos bytes: erro, sem tentar
/// reservar a memória.
#[test]
fn entrada_maior_que_o_pacote_da_erro() {
    let dir = std::env::temp_dir().join(format!("kv_zip_grande_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let arq = dir.join("B.ns4b");
    std::fs::write(&arq, stored_zip(&[("a.txt", b"oi")])).unwrap();
    let mut e = zip_entries(&arq).unwrap().remove(0);
    assert_eq!(read_entry(&arq, &e, None).unwrap(), b"oi");
    e.size = u64::from(u32::MAX);
    let erro = read_entry(&arq, &e, None).err().unwrap_or_default();
    e.size = u64::MAX;
    let erro2 = read_entry(&arq, &e, None).err().unwrap_or_default();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(erro.contains("passa do fim"), "{erro}");
    assert!(erro2.contains("passa do fim"), "{erro2}");
}

/// ZIP sem compressão (como os backups da Nord).
pub fn stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let off = out.len() as u32;
        out.extend_from_slice(b"PK\x03\x04");
        out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&0u32.to_le_bytes()); // crc (não conferido)
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        central.extend_from_slice(b"PK\x01\x02");
        central.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&[0u8; 12]);
        central.extend_from_slice(&off.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let cd = out.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(b"PK\x05\x06\0\0\0\0");
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(central.len() as u32).to_le_bytes());
    out.extend_from_slice(&cd.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

fn npno_head(kind: u16) -> Vec<u8> {
    let mut h = vec![0u8; 64];
    h[0..4].copy_from_slice(b"CBIN");
    h[8..12].copy_from_slice(b"npno");
    h[12..14].copy_from_slice(&kind.to_le_bytes());
    h
}

fn put(b: &mut [u8], at: usize, n: usize, v: u32) {
    for i in 0..n {
        let bit = (v >> (n - 1 - i)) & 1;
        let k = at + i;
        if bit == 1 {
            b[k / 8] |= 0x80 >> (k % 8);
        } else {
            b[k / 8] &= !(0x80 >> (k % 8));
        }
    }
}

/// Programa do Stage 4 com piano A (EP1), amostra no synth A e órgão B tocando 888000000.
pub fn ns4p(piano: &str, sample: &str) -> Vec<u8> {
    let mut f = vec![0u8; 868];
    f[0..4].copy_from_slice(b"CBIN");
    f[8..12].copy_from_slice(b"ns4p");
    let pl = &mut f[48..];
    pl[0] = 0x2C;
    pl[45] = 0x11;
    pl[180] = 0x0C;
    pl[327] = 0x1E;
    put(&mut pl[0..45], 284, 3, 0b111);
    let pno = &mut pl[180..327];
    put(pno, 9, 2, 0b01);
    put(pno, 104 + 18, 3, 2);
    put(pno, 104 + 28, 32, name_hash(piano));
    // efeitos da camada A: MOD 1 Trem, delay ligado (passo 0 = 1500 ms), reverb Hall,
    // EQ com +3 dB de agudos
    let fx = &mut pno[37..92];
    put(fx, 8, 1, 1);
    put(fx, 72, 4, 2);
    put(fx, 144, 7, 12);
    put(fx, 240, 1, 1);
    put(fx, 371, 1, 1);
    put(fx, 405, 3, 4);
    let syn = &mut pl[327..820];
    put(syn, 10, 3, 0b011);
    put(syn, 248 + 8, 1, 0); // camada A: amostra
    put(syn, 248 + 26, 32, name_hash(sample));
    put(syn, 656 + 8, 1, 1); // camada B: oscilador
    // som da camada B: ANALOG triângulo, LP24 a 554 Hz, decaimento "segura", LFO no filtro
    let sd = 1472 + 384;
    put(syn, sd + 10, 2, 0);
    put(syn, sd + 15, 3, 0);
    put(syn, sd + 19, 6, 1);
    put(syn, sd + 218, 3, 1);
    put(syn, sd + 221, 7, 64);
    put(syn, sd + 340, 1, 1);
    put(syn, sd + 195, 7, 0);
    put(syn, sd + 202, 7, 127);
    put(syn, sd + 127, 2, 3);
    put(syn, sd + 63, 6, 0b111_011); // -5 semitons
    put(syn, 18, 7, 100); // volume da camada A
    // camada C: WAVE, categoria Digital (2), onda 3 -> família PPG do KV (7), variação 1;
    // filtro LP+HP com RES 64 (o passa-altas) e UNISON 2
    let sc = 1472 + 2 * 384;
    put(syn, sc + 10, 2, 3);
    put(syn, sc + 15, 3, 2);
    put(syn, sc + 19, 6, 3);
    put(syn, sc + 218, 3, 3);
    put(syn, sc + 252, 7, 64);
    put(syn, 248 + 2 * 408 + 306, 2, 2);
    let org = &mut pl[45..180];
    put(org, 9, 2, 0b10);
    for (i, d) in [8u32, 8, 8, 0, 0, 0, 0, 0, 0].iter().enumerate() {
        put(org, 392 + 40 + i * 19, 4, *d);
    }
    put(org, 392 + 17, 3, 1);
    put(org, 392 + 232, 1, 1);
    put(org, 392 + 233, 4, 0b1100);
    put(org, 80, 1, 1); // Leslie ligada, rápida
    put(org, 81, 2, 3);
    f
}

/// Programa do Stage 3 (cabeçalho novo, 592 bytes): painel A com piano e amostra no synth,
/// painel B com órgão B3 (888000000, percussão); reverb Hall e Leslie rápido no órgão.
pub fn ns3f(piano: &str, sample: &str) -> Vec<u8> {
    let mut f = vec![0u8; 592];
    f[0..4].copy_from_slice(b"CBIN");
    f[4] = 1;
    f[8..12].copy_from_slice(b"ns3f");
    f[0x14] = 0x30;
    f[0x15] = 0x01;
    let ns3 = |n: &str| (name_hash(n) ^ 0x8000_0000).wrapping_sub(1);
    put(&mut f, 0x31 * 8 + 1, 2, 2); // painéis A e B
    put(&mut f, 0x43 * 8, 1, 1);
    put(&mut f, 0x43 * 8 + 5, 7, 100);
    put(&mut f, 0x48 * 8 + 2, 3, 2); // Electric
    put(&mut f, 0x49 * 8 + 4, 32, ns3(piano));
    put(&mut f, 0x52 * 8, 1, 1);
    put(&mut f, 0x8d * 8 + 6, 3, 4); // oscilador = amostra
    put(&mut f, 0xa5 * 8 + 29, 32, ns3(sample));
    let b = 263;
    put(&mut f, (0xb6 + b) * 8, 1, 1);
    for (i, d) in [8, 8, 8, 0, 0, 0, 0, 0, 0].iter().enumerate() {
        put(&mut f, (0xbe + b) * 8 + i * 19, 4, *d);
    }
    f[0xd3 + b] = 0x08 | 0x04; // percussão, terceira
    put(&mut f, 0x134 * 8 + 6, 1, 1);
    put(&mut f, 0x134 * 8 + 7, 3, 4); // Hall 1
    put(&mut f, 0x10b * 8, 3, 0b100); // Leslie ligado, fonte órgão
    put(&mut f, 0x34 * 8 + 7, 1, 1);
    f
}

#[test]
fn stage3_synth_oscilador() {
    // painel A: Classic Saw, LP24, corte 64 (554 Hz), RES 50, envelope do filtro +50%,
    // volume A 32 (54 ms) D 127 (segura) R 64, Mono, unison 2, arpejo Down 2 oitavas, +1 oitava
    let mut f = ns3f("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0");
    let a = |x: usize| x * 8;
    put(&mut f, a(0x8d) + 6, 3, 0);
    put(&mut f, a(0x8e) + 7, 3, 2);
    put(&mut f, a(0x98) + 3, 3, 1);
    put(&mut f, a(0x98) + 6, 7, 64);
    put(&mut f, a(0x9c) + 5, 7, 50);
    put(&mut f, a(0xa4) + 3, 7, 90);
    put(&mut f, a(0xa5) + 6, 7, 32);
    put(&mut f, a(0xa6) + 5, 7, 127);
    put(&mut f, a(0xa7) + 4, 7, 64);
    put(&mut f, a(0x84) + 7, 2, 2);
    put(&mut f, a(0x86), 2, 2);
    put(&mut f, a(0x80) + 1, 1, 1);
    put(&mut f, a(0x80) + 5, 2, 1);
    put(&mut f, a(0x80) + 3, 2, 1);
    put(&mut f, a(0x56) + 4, 4, 7);
    // painel B: WAVE "Wave Marimba" (44) -> família metálica
    put(&mut f, (0x8d + 263) * 8 + 6, 3, 1);
    put(&mut f, (0x8e + 263) * 8 + 4, 6, 44);
    let p = parse_ns3f(&f).unwrap();
    let get = |l: usize, k: &str| p.synth_kv[l].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
    assert_eq!(get(0, "OscMode"), 0.0);
    assert_eq!(get(0, "Waveform"), 0.0);
    assert_eq!(get(0, "FilterType"), 1.0);
    assert!((get(0, "Cutoff") - 554.0).abs() < 1.0);
    assert!((get(0, "Resonance") - 50.0 / 127.0).abs() < 1e-6);
    assert!((get(0, "FilterEnv") - 0.5).abs() < 1e-6);
    assert!((get(0, "Attack") - 0.054).abs() < 1e-3);
    assert_eq!(get(0, "Sustain"), 1.0);
    assert!((get(0, "Release") - 1.49).abs() < 0.01);
    assert_eq!(get(0, "VoiceMode"), 1.0);
    assert_eq!(get(0, "Unison"), 2.0);
    assert_eq!(get(0, "ArpMode"), 2.0);
    assert_eq!(get(0, "ArpRange"), 2.0);
    assert_eq!(get(0, "Pitch"), 12.0);
    assert_eq!(get(1, "OscMode"), 1.0);
    assert_eq!(get(1, "Wavetable"), (5 * 8 + 5) as f32);
}

#[test]
fn stage3_program() {
    // o Stage 3 guarda o mesmo hash do nome com o bit de cima invertido e menos 1
    assert_eq!(ns3_hash(0xbf61_a63f), name_hash("Italian Grand Faz Sml 5.3"));
    assert_eq!(ns3_hash(0xd85c_2ebf), name_hash("Almglocken_ST Stereo 3.1"));
    let f = ns3f("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0");
    let p = parse_program(&f).unwrap();
    assert_eq!(p.piano[0], (true, 2, name_hash("EP1 Deep Timbre Lrg 6.1")));
    assert!(!p.piano[1].0);
    assert_eq!(p.synth[0], (true, name_hash("Studio Strings 4.0")));
    assert!(p.organ[1].on && !p.organ[0].on);
    assert_eq!(p.organ[1].drawbars, [8, 8, 8, 0, 0, 0, 0, 0, 0]);
    assert_eq!(p.organ[1].perc, [true, true, false, false]);
    assert!(p.pno_on && p.syn_on && p.org_on);
    assert!((p.levels[0] - 100.0 / 127.0).abs() < 1e-6);
    let fx = |k: &str| p.fx.iter().find(|e| e.0 == k).map(|e| e.1);
    assert_eq!(fx("PianoReverbOn"), Some(1.0));
    assert_eq!(fx("OrganReverbType"), Some(4.0));
    assert_eq!(fx("RotaryOn"), Some(1.0));
    assert_eq!(fx("RotaryFast"), Some(1.0));
    assert_eq!(fx("SynthMod1On"), Some(0.0));
    // cabeçalho antigo: tudo 20 bytes antes
    let mut old = f[..20].to_vec();
    old.extend_from_slice(&f[40..]);
    old[4] = 0;
    old.resize(574, 0);
    assert_eq!(parse_ns3f(&old).unwrap().piano[0], p.piano[0]);
    assert!(parse_ns3f(b"CBINxxxxns3f").is_none());
}

#[test]
fn hash_and_stage4_program() {
    // valores conhecidos do Nord (programas de fábrica)
    assert_eq!(name_hash("Astoria Grand Lrg 6.1"), 0x444e_bb81);
    assert_eq!(name_hash("Ac Guitar Finger_ST Mart 4.1"), 0xa281_b28c);
    let p = parse_ns4p(&ns4p("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0")).unwrap();
    assert!(p.pno_on && p.syn_on && p.org_on);
    assert_eq!(p.piano[0], (true, 2, name_hash("EP1 Deep Timbre Lrg 6.1")));
    assert!(!p.piano[1].0);
    assert_eq!(p.synth[0], (true, name_hash("Studio Strings 4.0")));
    assert_eq!(p.synth[1], (true, 0));
    assert!(!p.organ[0].on && p.organ[1].on);
    assert_eq!(p.organ[1].drawbars, [8, 8, 8, 0, 0, 0, 0, 0, 0]);
    assert_eq!(p.organ[1].model, 1);
    assert!(p.organ[1].vib);
    assert_eq!(p.organ[1].perc, [true, true, false, false]);
    let get = |l: usize, k: &str| p.synth_kv[l].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
    assert_eq!(get(1, "OscMode"), 0.0);
    assert_eq!(get(1, "Waveform"), 3.0);
    assert_eq!(get(1, "FilterType"), 1.0);
    assert!((get(1, "Cutoff") - 554.0).abs() < 1.0);
    assert_eq!(get(1, "Sustain"), 1.0);
    assert!((get(1, "Attack") - 0.0005).abs() < 1e-6);
    assert_eq!(get(1, "LfoDest"), 0.0);
    assert_eq!(get(1, "Pitch"), -5.0);
    assert_eq!(get(2, "OscMode"), 1.0);
    // WAVE digital (categoria 2, onda 3) -> família PPG do KV, variação 1
    assert_eq!(get(2, "Wavetable"), 57.0);
    assert_eq!(get(1, "HpCutoff"), 10.0);
    assert_eq!(get(2, "FilterType"), 1.0);
    assert_eq!(get(2, "Resonance"), 0.0);
    assert!((get(2, "HpCutoff") - 554.0).abs() < 1.0);
    assert_eq!(get(2, "Unison"), 2.0);
    assert_eq!(get(2, "UniDetune"), 10.0);
    assert_eq!(get(1, "UniDetune"), crate::synth::UNI_DETUNE_DEFAULT);
    assert!((p.levels[2] - 100.0 / 127.0).abs() < 1e-6);
    assert!(curve(&ATTACK_MS, 127) > 44_000.0 && curve(&CUTOFF_HZ, 0) < 14.1);
    let fx = |k: &str| p.fx.iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
    assert_eq!(fx("PianoMod1On"), 1.0);
    assert_eq!(fx("PianoMod1Type"), 0.0);
    assert_eq!(fx("PianoTreble"), 3.0);
    assert_eq!(fx("PianoDelayOn"), 1.0);
    assert!((fx("PianoDelayTime") - 1500.0).abs() < 0.01);
    assert_eq!(fx("PianoReverbOn"), 1.0);
    assert_eq!(fx("PianoReverbType"), 4.0);
    assert_eq!(fx("SynthDelayOn"), 0.0);
    assert_eq!(fx("PianoBDelayOn"), 0.0);
    assert_eq!(fx("PianoFxLayers"), 0.0); // só a camada A do piano está ligada
    assert_eq!(fx("SynthFxLayers"), 0.0);
    assert_eq!(fx("RotaryOn"), 1.0);
    assert_eq!(fx("RotaryFast"), 1.0);
    assert!(parse_ns4p(b"CBINxxxxns4p").is_none());
}

#[test]
fn stage4_envelope_do_filtro_afinacao_arpejo_e_morph() {
    let mut f = ns4p("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0");
    let syn = &mut f[48 + 327..48 + 820];
    let (ly, sd) = (248 + 408, 1472 + 384); // camada B
    // sem morph em nenhum parâmetro morfável da camada B (127 = sem deslocamento)
    for at in [sd + 25, sd + 164, sd + 221, sd + 252, sd + 287, 18 + 31] {
        for k in 0..3 {
            put(syn, at + 7 + 8 * k, 8, 127);
        }
    }
    // envelope do filtro: ataque 11, decaimento 33, soltura 30 (Lush Pluck Whl)
    put(syn, sd + 318, 7, 11);
    put(syn, sd + 325, 7, 33);
    put(syn, sd + 332, 7, 30);
    // afinação fina -8
    put(syn, sd + 56, 7, (-8i32 as u32) & 0x7f);
    // arpejo ligado, modo Poly, velocidade 54, sem PATTERN, sem clock
    put(syn, ly + 135, 1, 1);
    put(syn, ly + 136, 2, 1);
    put(syn, ly + 138, 1, 0);
    put(syn, ly + 171, 4, 0);
    put(syn, ly + 175, 7, 54);
    // roda abre o corte de 64 para 80 (uma faixa da curva = 1,34 oitava); volume 0 -> 126
    // na roda (Strings Trem Whl); aftertouch baixa o OSC CTRL em 85
    put(syn, sd + 221 + 7, 8, 127 + 16);
    put(syn, 18 + 31, 7, 0);
    put(syn, 18 + 31 + 7, 8, 253);
    put(syn, sd + 25, 7, 102);
    put(syn, sd + 25 + 15, 8, 42);
    let p = parse_ns4p(&f).unwrap();
    let get = |l: usize, k: &str| p.synth_kv[l].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
    assert_eq!(get(1, "FEnvOn"), 1.0);
    assert!((get(1, "FEnvAttack") - curve(&ATTACK_MS, 11) / 1000.0).abs() < 1e-6);
    assert!((get(1, "FEnvDecay") - curve(&DECAY_MS, 33) / 1000.0).abs() < 1e-6);
    assert_eq!(get(1, "FEnvSustain"), 0.0);
    assert!((get(1, "FEnvRelease") - curve(&DECAY_MS, 30) / 1000.0).abs() < 1e-6);
    assert!((get(1, "FineTune") + 6.25).abs() < 1e-6);
    assert_eq!(get(1, "ArpMode"), 5.0);
    assert!((get(1, "ArpRate") - (30.0 + 54.0 * 270.0 / 127.0)).abs() < 1e-3);
    assert_eq!(get(1, "ArpSyncMode"), 0.0);
    assert_eq!((get(1, "ArpPattern"), get(1, "ArpPatternLength"), get(1, "ArpStepExtra1")), (9.0, 1.0, ArpPasso::extra(true, 50)));
    let oct = (curve(&CUTOFF_HZ, 80) / curve(&CUTOFF_HZ, 64)).log2();
    assert!((get(1, "MorphWheelCutoff") - oct / 5.0).abs() < 1e-5);
    assert!((get(1, "MorphWheelVol") - 126.0 / 127.0).abs() < 1e-6);
    assert!((get(1, "MorphAtCtrl") + 85.0 / 127.0).abs() < 1e-6);
    for k in ["MorphWheelRes", "MorphWheelCtrl", "MorphAtCutoff", "MorphAtVol", "MorphPedalCutoff", "MorphPedalVol", "MorphWheelFEnv", "MorphWheelLfo"] {
        assert_eq!(get(1, k), 0.0, "{k}");
    }
    // decaimento 127 segura; arpejo desligado = OFF
    let syn = &mut f[48 + 327..48 + 820];
    put(syn, sd + 325, 7, 127);
    put(syn, ly + 135, 1, 0);
    let p = parse_ns4p(&f).unwrap();
    let get = |l: usize, k: &str| p.synth_kv[l].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
    assert_eq!(get(1, "FEnvSustain"), 1.0);
    assert_eq!(get(1, "FEnvDecay"), 45.0);
    assert_eq!(get(1, "ArpMode"), 0.0);
}

#[test]
fn stage4_padrao_do_arpejo() {
    let mut f = ns4p("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0");
    let syn = &mut f[48 + 327..48 + 820];
    let ly = 248;
    put(syn, ly + 135, 1, 1);
    put(syn, ly + 136, 2, 0); // Arp
    put(syn, ly + 138, 1, 1); // PATTERN ligado
    put(syn, ly + 140, 7, 77); // RANGE: 29 semitons (2 oitavas e uma quarta)
    put(syn, ly + 171, 2, 2); // Up/Down
    put(syn, ly + 173, 1, 1); // ZIGZAG
    put(syn, ly + 174, 1, 1); // MST CLK
    put(syn, ly + 175, 7, 82); // 1/8T
    put(syn, ly + 206, 4, 3); // 5 passos
    for at in [210, 242, 274] {
        for k in 0..4 {
            put(syn, ly + at + 8 * k, 8, 0);
        }
    }
    // o passo 1 é o último do arquivo
    put(syn, ly + 210 + 30, 2, 1); // acento no 1
    put(syn, ly + 242 + 28, 2, 3); // pausa no 2
    put(syn, ly + 242 + 26, 2, 2); // 3 ligado ao 4
    put(syn, ly + 242 + 24, 2, 1); // 4 inteiro, mas curto
    put(syn, ly + 274 + 26, 2, 1); // 3 na esquerda
    put(syn, ly + 274 + 24, 2, 2); // 4 na direita
    let p = parse_ns4p(&f).unwrap();
    let get = |k: &str| p.synth_kv[0].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
    for (k, x) in [("ArpMode", 3.0), ("ArpZigzag", 1.0), ("ArpRange", 2.5), ("ArpSyncMode", 3.0), ("ArpPattern", 9.0), ("ArpPatternLength", 5.0)] {
        assert_eq!(get(k), x, "{k}");
    }
    let quer = [(100, 10, true, 50), (75, 10, false, 50), (75, 20, true, 0), (75, 18, true, 100), (75, 10, true, 50)];
    for (s, (vol, dura, toca, pan)) in quer.into_iter().enumerate() {
        assert_eq!(get(&format!("ArpStepNotes{}", s + 1)), ArpPasso::notas(0, vol, 1, 0), "volume {s}");
        assert_eq!(get(&format!("ArpStepShape{}", s + 1)), ArpPasso::forma(dura, 0, 100), "duração {s}");
        assert_eq!(get(&format!("ArpStepExtra{}", s + 1)), ArpPasso::extra(toca, pan), "nota e pan {s}");
    }
    // todos os nomes existem no KV
    for (k, x) in &p.synth_kv[0] {
        let q = (0..crate::engine::NUM_PARAMS).filter_map(crate::engine::param_info).find(|q| q.0 == *k).unwrap_or_else(|| panic!("{k}"));
        assert!((q.1..=q.2).contains(x), "{k} = {x}");
    }
    // GATE: o mesmo botão vira a dureza
    put(&mut f[48 + 327..48 + 820], ly + 136, 2, 2);
    let p = parse_ns4p(&f).unwrap();
    let get = |k: &str| p.synth_kv[0].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
    assert_eq!((get("ArpMode"), get("ArpRange")), (6.0, 1.0));
    assert!((get("ArpGateHard") - 77.0 / 127.0).abs() < 1e-6);
}

#[test]
fn names_and_match_keys() {
    assert_eq!(display_name("EP1 Deep Timbre Lrg 6.1"), "EP1 Deep Timbre Lrg");
    assert_eq!(display_name("Royal Grand 3D XL5.3"), "Royal Grand 3D XL");
    assert_eq!(match_key("Royal Grand 3D XL5.3"), match_key("Royal Grand 3D Med 6.0"));
    assert_eq!(match_key("Wurlitzer 1  6.3"), "wurlitzer 1");
    assert_ne!(match_key("EP1 Deep Timbre Lrg 6.1"), match_key("EP2 Ideal Timbre Lrg 6.1"));
}

#[test]
fn crc_do_zip_confere_e_acusa_arquivo_estragado() {
    assert_eq!(crc32(0, b"123456789"), 0xCBF4_3926);
    assert_eq!(crc32(crc32(0, b"1234"), b"56789"), 0xCBF4_3926);
    let dados = vec![7u8; 3_000_000]; // mais de um pedaço de 1 MB
    let mut z = stored_zip(&[("a.npno", b"abc"), ("b.npno", &dados), ("c.npno", b"sem")]);
    // grava o CRC de a e b no diretório (o c fica sem CRC, como o stored_zip faz)
    let cd = z.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    z[cd + 16..cd + 20].copy_from_slice(&crc32(0, b"abc").to_le_bytes());
    let cd2 = cd + 4 + z[cd + 4..].windows(4).position(|w| w == b"PK\x01\x02").unwrap();
    z[cd2 + 16..cd2 + 20].copy_from_slice(&crc32(0, &dados).to_le_bytes());
    let dir = std::env::temp_dir().join(format!("kv_crc_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let arq = dir.join("x.ns4b");
    std::fs::write(&arq, &z).unwrap();
    let r = verify_zip(&arq).unwrap();
    assert_eq!(r[0].1, Conferencia::Ok);
    assert_eq!(r[1].1, Conferencia::Ok);
    assert_eq!(r[2].1, Conferencia::SemCrc);
    // um byte trocado no meio do b
    let meio = z.windows(4).position(|w| w == [7, 7, 7, 7]).unwrap() + 1_500_000;
    z[meio] = 8;
    std::fs::write(&arq, &z).unwrap();
    let r = verify_zip(&arq).unwrap();
    assert_eq!(r[0].1, Conferencia::Ok);
    assert!(matches!(r[1].1, Conferencia::Errado { .. }), "{:?}", r[1]);
    // cortado no meio do b
    std::fs::write(&arq, &z[..meio]).unwrap();
    assert!(verify_zip(&arq).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn reads_loose_files_backups_and_bundles() {
    let dir = std::env::temp_dir().join(format!("kv_nordlib_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("Pianos/Grand")).unwrap();
    std::fs::write(dir.join("Pianos/Grand/Royal Grand 3D XL 6.0.npno"), npno_head(5)).unwrap();
    std::fs::write(dir.join("solto.ns4p"), b"x").unwrap();
    let ep = npno_head(2);
    let backup = stored_zip(&[
        ("meta.xml", b"<backup file_version=\"1\"/>"),
        ("Piano/Electric/EP1 Deep Timbre Lrg 6.1.npno", &ep),
        ("Piano/Grand/Royal Grand 3D XL 6.0.npno", &npno_head(0)),
        ("Program/Bank A/Rhodes Ballad.ns4p", &ns4p("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0")),
    ]);
    std::fs::write(dir.join("Meu backup.ns4b"), &backup).unwrap();
    let meta = "<bundle version=\"1\"><file name=\"Program/Bank I/Suitcase Strings.ns4p\" depCnt=\"3\" dep0=\"Piano/Electric/EP2 Ideal Timbre Lrg 6.1.npno\" dep1=\"Samp Lib/Strings/Studio Strings 4.0.nsmp4\" dep2=\"Piano/Grand/Royal Grand 3D Sml 6.0.npno\"/></bundle>";
    let bundle = stored_zip(&[
        ("meta.xml", meta.as_bytes()),
        ("Program/Bank I/Suitcase Strings.ns4p", b"p"),
        ("Samp Lib/Strings/Studio Strings 4.0.nsmp4", b"nada"),
    ]);
    std::fs::write(dir.join("Pacote.ns4pbundle"), &bundle).unwrap();
    // outras fontes: SoundFont de piano, pasta de amostras com a nota no nome, IR que não entra
    std::fs::create_dir_all(dir.join("Fontes/Cordas Quentes")).unwrap();
    std::fs::create_dir_all(dir.join("IR")).unwrap();
    std::fs::write(dir.join("Fontes/Upright Piano.sf2"), crate::fontes::tests::tiny_sf2()).unwrap();
    for n in ["Str C2.wav", "Str C3.wav", "Str C4.wav"] {
        crate::fontes::tests::wav16(&dir.join("Fontes/Cordas Quentes").join(n), 220.0);
    }
    crate::fontes::tests::wav16(&dir.join("IR/sala.wav"), 220.0);

    let cat = scan(&dir);
    let names: Vec<&str> = cat.pianos.iter().map(|p| p.nome.as_str()).collect();
    // o Royal Grand solto e o do backup são o mesmo arquivo: fica o solto
    assert_eq!(names, ["Royal Grand 3D XL", "Upright Piano", "EP1 Deep Timbre Lrg"]);
    assert_eq!(cat.pianos[0].cat, "Grand");
    assert!(!cat.pianos[0].path.contains(SEP));
    assert_eq!(cat.pianos[1].cat, "Upright");
    assert_eq!(cat.pianos[2].cat, "Electric");
    assert!(cat.pianos[2].path.ends_with("Meu backup.ns4b::Piano/Electric/EP1 Deep Timbre Lrg 6.1.npno"));
    let am: Vec<(&str, &str)> = cat.amostras.iter().map(|a| (a.nome.as_str(), a.cat.as_str())).collect();
    assert_eq!(am, [("Cordas Quentes", "Fontes"), ("Studio Strings", "Strings")]);
    assert!(cat.amostras[0].path.ends_with("Fontes/Cordas Quentes"));
    assert_eq!(cat.pacotes.len(), 2);
    // o programa do pacote: amostra de dentro do pacote, o grand em outro tamanho (solto)
    // e o EP2, que não está em lugar nenhum
    let p = cat.programas.iter().find(|p| p.nome == "Suitcase Strings").unwrap();
    assert_eq!(p.amostras.len(), 1);
    assert!(p.amostras[0].contains("Pacote.ns4pbundle::Samp Lib/"));
    assert_eq!(p.pianos.len(), 1);
    assert!(p.pianos[0].ends_with("Royal Grand 3D XL 6.0.npno"));
    assert_eq!(p.faltando, ["EP2 Ideal Timbre Lrg"]);
    // programa do Stage 4 dentro do backup: piano pelo hash (no mesmo backup), amostra pelo
    // hash (no pacote), camada B do synth no oscilador (sem arquivo)
    let rb = cat.programas.iter().find(|p| p.nome == "Rhodes Ballad").unwrap();
    assert_eq!(rb.cat, "Bank A");
    assert!(rb.pianos[0].ends_with("Meu backup.ns4b::Piano/Electric/EP1 Deep Timbre Lrg 6.1.npno"));
    assert_eq!(rb.pianos[1], "");
    assert!(rb.amostras[0].contains("Pacote.ns4pbundle::"));
    assert_eq!(rb.amostras[1], "");
    assert_eq!(rb.piano_cat, "Electric");
    assert!(rb.faltando.is_empty(), "{:?}", rb.faltando);
    assert!(cat.programas.iter().any(|p| p.nome == "solto"));

    // o timbre é lido direto do backup
    let b = read_source(Path::new(&cat.pianos[2].path)).unwrap();
    assert_eq!(b, ep);

    // e o catálogo sai em JSON
    scan_request(&format!("SCAN|42|{}", dir.display()), &dir.join("out"));
    let j = std::fs::read_to_string(dir.join("out/catalogo.json")).unwrap();
    assert!(j.contains("\"token\": \"42\""));
    assert!(j.contains("EP1 Deep Timbre Lrg"));
    let _ = std::fs::remove_dir_all(&dir);
}
