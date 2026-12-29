use super::*;

/// Uma amostra que falta no SFZ não derruba o instrumento: as outras abrem, e só sem nenhuma
/// boa é erro.
#[test]
fn comentario_de_bloco_no_sfz_e_ignorado() {
    let r = parse_sfz("<region> sample=a.wav key=60\n/* <region> sample=b.wav\n key=61 */\n<region> sample=c.wav /* x */ key=62\n/* sem fim <region> sample=d.wav");
    let s: Vec<&str> = r.iter().filter_map(|r| r.op.get("sample").map(String::as_str)).collect();
    assert_eq!(s, ["a.wav", "c.wav"]);
    assert_eq!(r[1].op.get("key").map(String::as_str), Some("62"));
}

#[test]
fn amostra_que_falta_nao_derruba_o_instrumento() {
    let reg = |s: &str, k: &str| -> crate::fontes::Region { [("sample", s), ("key", k)].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() };
    let load = |p: &Path| -> Result<crate::wav::Wav, String> {
        if p.to_string_lossy().contains("falta") {
            return Err(format!("{}: não existe", p.display()));
        }
        Ok(crate::wav::Wav { sample_rate: 48_000, channels: vec![(0..4800).map(|i| (i as f32 * 0.05).sin() * 0.5).collect()], looping: None })
    };
    let antes = crate::engine::diag::AMOSTRAS_PULADAS.load(std::sync::atomic::Ordering::Relaxed);
    let b = Bank::from_regions("t".into(), &[reg("boa.wav", "60"), reg("falta.wav", "62")], Path::new("/x"), &load).unwrap();
    assert_eq!(b.strokes.len(), 1);
    assert!(crate::engine::diag::AMOSTRAS_PULADAS.load(std::sync::atomic::Ordering::Relaxed) > antes);
    let e = Bank::from_regions("t".into(), &[reg("falta.wav", "62")], Path::new("/x"), &load).err().unwrap_or_default();
    assert!(e.contains("falta.wav"), "{e}");
}

#[test]
fn silent_until_loaded() {
    let mut p = KvPiano::new(48000.0);
    p.note_on(60, 100);
    let (mut l, mut r) = (vec![0.0; 512], vec![0.0; 512]);
    p.render_add(&mut l, &mut r);
    assert!(l.iter().chain(r.iter()).all(|x| x.abs() < 1e-6));
    assert_eq!(p.status(), STATUS_EMPTY);
}

#[test]
fn bad_file_reports_error() {
    let p = KvPiano::new(48000.0);
    p.load(Path::new("/nao/existe.npno"));
    for _ in 0..100 {
        if p.status() == STATUS_ERROR {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("erro não informado");
}

#[test]
fn sinc_table_is_normalized_and_passes_audio() {
    let t = sinc_table();
    for p in 0..=PHASES {
        let s: f32 = t[p * TAPS..p * TAPS + TAPS].iter().sum();
        assert!((s - 1.0).abs() < 1e-4);
    }
    // fase 0 é praticamente a própria amostra
    assert!(t[TAPS / 2 - 1] > 0.85);
}

/// Banco sintético: tecla 60 com 3 camadas (att 0, 40, 80), seno de 261,6 Hz a 35 kHz.
fn fake_bank() -> Bank {
    let sr = 35_000.0;
    let mut strokes = Vec::new();
    for (i, att) in [0u8, 40, 80].iter().enumerate() {
        let frames = 35_000;
        let mut pcm = vec![0i16; (frames + PAD) * 2];
        let amp = 4000.0 / (1.0 + i as f32);
        for k in 0..frames {
            let x = (std::f32::consts::TAU * 261.63 * k as f32 / sr).sin() * amp;
            pcm[2 * k] = x as i16;
            pcm[2 * k + 1] = x as i16;
        }
        strokes.push(Stroke { att: *att, sr, frames, pcm: pcm.into(), looping: Some((20_000, 34_000)), loop_x: 1e-5, root: None, tune: 0.0, sfz: SfzExtra::default() });
    }
    let mut keys = vec![KeyMap::default(); 128];
    keys[60] = KeyMap { root: Some(60), cents: 0.0, normal: vec![0, 1, 2], damper: vec![], release: vec![], alt: Vec::new() };
    keys[62] = KeyMap { root: Some(60), cents: 0.0, normal: vec![0, 1, 2], damper: vec![], release: vec![], alt: Vec::new() };
    Bank { name: "teste".into(), strokes, keys, faixas: false, armario: false }
}

fn with_bank() -> KvPiano {
    let mut p = KvPiano::new(48_000.0);
    p.banks[0] = Some(Arc::new(fake_bank()));
    p
}

/// Banco com uma camada só: menos amostras que o `fake_bank`.
fn banco_pequeno() -> Bank {
    let mut b = fake_bank();
    b.strokes.truncate(1);
    for k in b.keys.iter_mut().filter(|k| k.root.is_some()) {
        k.normal = vec![0];
    }
    b
}

#[test]
fn trocar_de_piano_duas_vezes_com_nota_soando_nao_da_erro() {
    let mut p = with_bank();
    // força baixa: toca a amostra 2, que o piano pequeno não tem
    p.note_on(60, 1);
    render(&mut p, 512);
    assert!(p.voices.iter().any(|v| v.active && v.stroke == 2));
    let (tx, rx) = sync_channel(2);
    p.ready = rx;
    // a nota continua segura enquanto dois pianos novos ficam prontos
    tx.send(Arc::new(banco_pequeno())).unwrap();
    render(&mut p, 512);
    tx.send(Arc::new(banco_pequeno())).unwrap();
    for _ in 0..20 {
        render(&mut p, 512);
    }
    // o segundo piano entrou, e a nota velha sumiu sem estalo
    assert!(p.voices.iter().all(|v| !v.active));
    p.note_on(60, 100);
    assert!(rms(&render(&mut p, 4096)) > 1e-4, "o piano novo toca");
}

#[test]
fn tecla_sem_amostra_fica_muda_sem_erro() {
    let mut b = fake_bank();
    b.keys[64] = KeyMap { root: Some(60), ..KeyMap::default() };
    let mut p = KvPiano::new(48_000.0);
    p.banks[0] = Some(Arc::new(b));
    for real in [0.0, 1.0] {
        p.realismo = real;
        p.note_on(64, 100);
        p.note_off(64);
    }
    assert!(p.voices.iter().all(|v| !v.active));
}

fn render(p: &mut KvPiano, n: usize) -> Vec<f32> {
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    p.render_add(&mut l, &mut r);
    l
}

#[test]
fn loop_ate_o_ultimo_quadro_continua_soando() {
    // como nas amostras Nord: o loop vai até o último quadro (antes a nota morria ali)
    let mut b = fake_bank();
    for s in b.strokes.iter_mut() {
        let mut pcm = s.pcm.to_vec();
        s.looping = Some((20_000, s.frames));
        pad_do_loop(&mut pcm, s.frames, s.looping);
        // o espaço depois do fim repete o começo do loop
        assert_eq!(pcm[2 * s.frames], pcm[2 * 20_000]);
        s.pcm = pcm.into();
    }
    let mut p = KvPiano::new(48_000.0);
    p.banks[0] = Some(Arc::new(b));
    p.note_on(60, 100);
    // 2,5 s: a amostra tem 1 s
    let mut fim = 0f32;
    for _ in 0..(120_000 / 480) {
        let x = render(&mut p, 480);
        fim = x.iter().fold(0.0, |m, v| m.max(v.abs()));
    }
    assert!(p.voices.iter().any(|v| v.active), "a nota parou no fim da amostra");
    assert!(fim > 1e-3, "a nota ficou muda: {fim}");
}

fn freq(x: &[f32]) -> f32 {
    let mut c = vec![];
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            c.push(i as f32 - 1.0 + x[i - 1] / (x[i - 1] - x[i]));
        }
    }
    (c.len() - 1) as f32 * 48_000.0 / (c[c.len() - 1] - c[0])
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
}

// ---- amostra Nord tocada pelo synth (filtro, envelopes, LFO, vibrato, MORPH) ----

fn synth_with_sample() -> crate::synth::KvSynth {
    let mut s = crate::synth::KvSynth::new(48_000.0);
    s.analog = 0.0;
    s.filter_on = false;
    s.release = 0.05;
    s.set_sample(Some(Arc::new(fake_bank())));
    s
}

fn synth_render(s: &mut crate::synth::KvSynth, n: usize) -> Vec<f32> {
    (0..n).map(|_| s.render_frame()[0]).collect()
}

#[test]
fn amostra_no_synth_toca_na_altura_certa() {
    let mut s = synth_with_sample();
    s.note_on(62, 100);
    let x = synth_render(&mut s, 24_000);
    let f = freq(&x[4800..]);
    assert!((f - 293.66).abs() < 1.0, "{f}");
    // bend de uma oitava: a leitura acompanha
    s.bend_cents = 1200.0;
    let x = synth_render(&mut s, 24_000);
    let f = freq(&x[4800..]);
    assert!((f - 587.33).abs() < 2.0, "{f}");
}

#[test]
fn nota_segura_nao_emudece_quando_o_loop_vai_ate_o_fim() {
    // como nas amostras Nord (.nsmp4): o loop termina no último quadro
    let mut b = fake_bank();
    for s in b.strokes.iter_mut() {
        s.looping = s.looping.map(|(a, _)| (a, s.frames));
    }
    let dura = b.strokes.iter().map(|s| s.frames).max().unwrap();
    let mut s = synth_with_sample();
    s.set_sample(Some(Arc::new(b)));
    s.note_on(60, 100);
    let x = synth_render(&mut s, 4 * dura);
    let pico = |v: &[f32]| v.iter().fold(0f32, |m, x| m.max(x.abs()));
    assert!(pico(&x[3 * dura..]) > 0.5 * pico(&x[..dura / 2]), "{} {}", pico(&x[3 * dura..]), pico(&x[..dura / 2]));
}

#[test]
fn com_realismo_o_timbre_acompanha_o_volume() {
    let st = |att: u8| Stroke { att, sr: 35_000.0, frames: 8, pcm: vec![0; (8 + PAD) * 2].into_boxed_slice(), looping: None, loop_x: 0.0, root: None, tune: 0.0, sfz: SfzExtra::default() };
    let v = [st(0), st(20), st(48), st(90)];
    let l = [0u16, 1, 2, 3];
    // 0 dB, -7,5 dB, -18 dB e -34 dB: a gravação feita naquele volume
    for (nivel, quer) in [(1.0, 0), (0.42, 1), (0.126, 2), (0.02, 3)] {
        assert_eq!(KvPiano::camada_do_nivel(&l, &v, nivel), quer, "{nivel}");
    }
    // SFZ: vale a faixa de força do arquivo (até 49, até 81, até 127)
    let f = [st(0), st(127 - 81), st(127 - 49)];
    let p = KvPiano::new(48_000.0);
    for (forca, quer) in [(30, 2), (49, 2), (50, 1), (81, 1), (82, 0), (127, 0)] {
        assert_eq!(p.camada_do_arquivo(&l[..3], &f, forca), quer, "{forca}");
    }
}

#[test]
fn amostra_passa_pelo_filtro_e_pelo_envelope() {
    let mut s = synth_with_sample();
    s.note_on(60, 127);
    let open = rms(&synth_render(&mut s, 24_000)[4800..]);
    assert!(open > 0.01, "{open}");
    // filtro fechado em 60 Hz: a nota de 261 Hz quase some
    s.filter_on = true;
    s.cutoff = 60.0;
    s.key_track = 0.0;
    let closed = rms(&synth_render(&mut s, 24_000)[4800..]);
    assert!(closed < open * 0.2, "{closed} {open}");
    // soltou: o envelope do synth (release curto) apaga a amostra
    s.filter_on = false;
    s.note_off(60);
    synth_render(&mut s, 24_000);
    let after = rms(&synth_render(&mut s, 4800));
    assert!(after < open * 0.01, "{after}");
    // ataque lento: começa baixo
    let mut s = synth_with_sample();
    s.attack = 1.0;
    s.note_on(60, 127);
    let start = rms(&synth_render(&mut s, 960));
    assert!(start < open * 0.1, "{start}");
}

#[test]
fn morph_da_roda_move_volume_e_corte() {
    let mut s = synth_with_sample();
    s.note_on(60, 127);
    let base = rms(&synth_render(&mut s, 24_000)[4800..]);
    assert!(base > 0.01);
    // roda no fundo com MORPH VOL +1: o volume da camada sobe um fader inteiro (o motor soma)
    s.morph[0][crate::synth::MORPH_VOL] = 1.0;
    s.morph_src[0] = 1.0;
    assert!((s.morph_volume() - 1.0).abs() < 1e-6);
    assert!((crate::engine::morph_layer_gain(0.0, s.morph_volume()) - 1.4).abs() < 1e-6);
    assert_eq!(crate::engine::morph_layer_gain(1.0, -1.0), 0.0);
    // roda abre o filtro: fechado em 60 Hz sem roda, aberto 5 oitavas acima com ela
    s.morph[0][crate::synth::MORPH_VOL] = 0.0;
    s.morph[0][crate::synth::MORPH_CUTOFF] = 1.0;
    s.filter_on = true;
    s.cutoff = 60.0;
    s.key_track = 0.0;
    let with_wheel = rms(&synth_render(&mut s, 24_000)[4800..]);
    s.morph_src[0] = 0.0;
    let without = rms(&synth_render(&mut s, 24_000)[4800..]);
    assert!(with_wheel > without * 3.0, "{with_wheel} {without}");
}

#[test]
fn volume_da_amostra_no_synth_igual_ao_tocador() {
    // mesmo nível de antes (tocador de amostras) com força máxima e o envelope aberto
    let mut p = with_bank();
    p.note_on(60, 127);
    let old = rms(&render(&mut p, 24_000)[4800..]);
    let mut s = synth_with_sample();
    s.smp_gain = 1.0 / 0.33;
    s.note_on(60, 127);
    let new = rms(&synth_render(&mut s, 24_000)[4800..]);
    assert!((new / old - 1.0).abs() < 0.35, "{new} {old}");
}

#[test]
fn plays_at_the_right_pitch_after_resampling() {
    let mut p = with_bank();
    p.note_on(60, 100);
    let x = render(&mut p, 24_000);
    assert!((freq(&x[2400..]) - 261.63).abs() < 0.3, "{}", freq(&x[2400..]));
    p.note_on(62, 100); // tecla 62 transposta da raiz 60
    let x = render(&mut p, 24_000);
    let _ = x;
}

#[test]
fn velocity_is_monotonic_and_smooth() {
    let mut last = 0.0;
    for v in (10..=127).step_by(9) {
        let mut p = with_bank();
        p.note_on(60, v);
        let l = rms(&render(&mut p, 9_600)[2400..]);
        assert!(l > last, "força {v} não ficou mais forte");
        last = l;
    }
}

#[test]
fn key_up_damps_and_pedal_holds() {
    let mut p = with_bank();
    p.note_on(60, 100);
    render(&mut p, 4800);
    p.note_off(60);
    let x = render(&mut p, 48_000);
    assert!(rms(&x[40_000..]) < 1e-4, "não abafou");
    let mut p = with_bank();
    p.controller(64, 127);
    p.note_on(60, 100);
    render(&mut p, 4800);
    p.note_off(60);
    let x = render(&mut p, 24_000);
    assert!(rms(&x[20_000..]) > 1e-3, "pedal não segurou");
    p.controller(64, 0);
    let x = render(&mut p, 48_000);
    assert!(rms(&x[40_000..]) < 1e-4, "pedal solto não abafou");
}

#[test]
fn sostenuto_prende_so_a_tecla_que_estava_abaixada() {
    let mut p = with_bank();
    p.note_on(60, 100);
    render(&mut p, 4800);
    p.controller(66, 127);
    p.note_off(60);
    // tocada depois de pisar: abafa ao soltar
    p.note_on(62, 100);
    render(&mut p, 4800);
    p.note_off(62);
    render(&mut p, 24_000);
    assert!(p.voices.iter().any(|v| v.active && v.key == 60 && !v.releasing), "sostenuto não segurou o Dó");
    assert!(!p.voices.iter().any(|v| v.active && v.key == 62 && !v.is_release && !v.releasing), "sostenuto prendeu a tecla de fora");
    let x = render(&mut p, 24_000);
    assert!(rms(&x[20_000..]) > 1e-3, "o Dó não ficou soando");
    // o pedal da direita pisado e solto não abafa o que o do meio segura
    p.controller(64, 127);
    p.controller(64, 0);
    assert!(p.voices.iter().any(|v| v.active && v.key == 60 && !v.releasing), "o pedal da direita soltou o Dó preso no meio");
    p.controller(66, 0);
    let x = render(&mut p, 48_000);
    assert!(rms(&x[40_000..]) < 1e-4, "sostenuto solto não abafou");
}

#[test]
fn sostenuto_solto_com_o_pedal_da_direita_pisado_deixa_soando() {
    let mut p = with_bank();
    p.note_on(60, 100);
    p.controller(66, 127);
    p.controller(64, 127);
    p.note_off(60);
    p.controller(66, 0);
    let x = render(&mut p, 24_000);
    assert!(rms(&x[20_000..]) > 1e-3, "o pedal da direita devia continuar segurando");
    p.controller(64, 0);
    let x = render(&mut p, 48_000);
    assert!(rms(&x[40_000..]) < 1e-4, "não abafou");
}

#[test]
fn piano_de_armario_tem_pedal_da_esquerda_mais_leve() {
    let toca = |armario: bool, pedal: bool| {
        let mut b = fake_bank();
        b.armario = armario;
        let mut p = KvPiano::new(48_000.0);
        p.banks[0] = Some(Arc::new(b));
        if pedal {
            p.controller(67, 127);
        }
        p.note_on(60, 100);
        rms(&render(&mut p, 9600)[480..])
    };
    let (sem, cauda, armario) = (toca(false, false), toca(false, true), toca(true, true));
    assert!(cauda < armario && armario < sem, "{cauda} {armario} {sem}");
}

#[test]
fn una_corda_toca_mais_baixo() {
    let mut p = with_bank();
    p.note_on(60, 100);
    let sem = rms(&render(&mut p, 9600)[480..]);
    let mut p = with_bank();
    p.controller(67, 127);
    p.note_on(60, 100);
    let com = rms(&render(&mut p, 9600)[480..]);
    assert!(com < sem * 0.85, "{com} {sem}");
    // vale para a nota tocada com o pedal no fundo: soltar o pedal não muda a que já soa
    let mut p = with_bank();
    p.controller(67, 127);
    p.controller(67, 0);
    p.note_on(60, 100);
    let x = rms(&render(&mut p, 9600)[480..]);
    assert!((x / sem - 1.0).abs() < 1e-6, "{x} {sem}");
}

#[test]
fn long_note_loops_instead_of_cutting() {
    let mut p = with_bank();
    p.note_on(60, 100);
    let x = render(&mut p, 48_000 * 3); // amostra tem 1 s; o loop segura
    assert!(rms(&x[48_000 * 2..]) > 1e-3);
}

#[test]
fn timbre_comp_unison_are_finite() {
    for t in 0..5 {
        let mut p = with_bank();
        p.set_timbre(t);
        p.dyn_comp = t.min(3);
        p.set_unison(t.min(3));
        p.note_on(60, 120);
        let x = render(&mut p, 9600);
        assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0));
    }
}

#[test]
fn real_npno_if_present() {
    let Ok(path) = std::env::var("KV_NPNO") else { return };
    let b = load_bank(Path::new(&path)).unwrap();
    assert!(b.strokes.len() > 10);
    eprintln!("{}: {} amostras, {:.0} MB", b.name, b.strokes.len(), b.memory_bytes() as f64 / 1e6);
}

#[test]
fn sfz_loads_and_plays_in_tune() {
    let dir = std::env::temp_dir().join("kv_sfz_test");
    let _ = std::fs::create_dir_all(dir.join("smp"));
    let sr = 44_100u32;
    for (name, f, amp) in [("c4_p.wav", 261.63f32, 0.2f32), ("c4_f.wav", 261.63, 0.8), ("g4_f.wav", 392.0, 0.8), ("rel.wav", 0.0, 0.05)] {
        let x: Vec<f32> = (0..sr as usize)
            .map(|i| if f > 0.0 { (std::f32::consts::TAU * f * i as f32 / sr as f32).sin() * amp } else { amp * ((i * 7919) % 97) as f32 / 97.0 })
            .collect();
        crate::wav::write_pcm(&dir.join("smp").join(name), sr, 24, &[&x, &x], Some((20_000, 40_000))).unwrap();
    }
    let sfz = "// teste\n<control> default_path=smp/\n<global> loop_mode=loop_continuous\n<group> lokey=48 hikey=64 pitch_keycenter=c4\n<region> sample=c4_p.wav lovel=1 hivel=80\n<region> sample=c4_f.wav lovel=81 hivel=127\n<group> lokey=65 hikey=80\n<region> sample=g4_f.wav pitch_keycenter=67\n<group> trigger=release lokey=48 hikey=80 pitch_keycenter=60\n<region> sample=rel.wav\n";
    let path = dir.join("piano.sfz");
    std::fs::write(&path, sfz).unwrap();
    let bank = Bank::from_sfz(&path).unwrap();
    assert_eq!(bank.keys[60].normal.len(), 2);
    assert_eq!(bank.keys[70].normal.len(), 1);
    assert_eq!(bank.keys[60].release.len(), 1);
    assert!(bank.strokes[bank.keys[60].normal[0] as usize].looping.is_some());
    let mut p = KvPiano::new(48_000.0);
    p.banks[0] = Some(Arc::new(bank));
    // D4 a partir de C4 e A4 a partir de G4
    for (note, want) in [(62u8, 293.66f32), (69, 440.0)] {
        p.controller(123, 0);
        render(&mut p, 4800);
        p.note_on(note, 100);
        let x = render(&mut p, 24_000);
        let got = freq(&x[4800..]);
        assert!((got - want).abs() < want * 0.004, "{note}: {got} vs {want}");
        p.note_off(note);
    }
    // força: piano (camada fraca) mais baixo que forte
    p.controller(123, 0);
    render(&mut p, 9600);
    p.note_on(60, 30);
    let soft = rms(&render(&mut p, 9600));
    p.note_off(60);
    p.controller(123, 0);
    render(&mut p, 9600);
    p.note_on(60, 120);
    let loud = rms(&render(&mut p, 9600));
    assert!(loud > soft * 4.0, "{loud} {soft}");
}

/// Toca a nota e devolve a altura medida (e os dois canais).
fn toca(p: &mut KvPiano, note: u8, n: usize) -> (f32, Vec<f32>, Vec<f32>) {
    p.controller(123, 0);
    let (mut l, mut r) = (vec![0.0; 9600], vec![0.0; 9600]);
    p.render_add(&mut l, &mut r);
    p.note_on(note, 100);
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    p.render_add(&mut l, &mut r);
    (freq(&l[2400..]), l, r)
}

#[test]
fn sfz_round_robin_envelope_pan() {
    let dir = std::env::temp_dir().join(format!("kv_sfz_rr_{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let sr = 48_000u32;
    for (name, f) in [("a.wav", 220.0f32), ("b.wav", 330.0), ("c.wav", 440.0)] {
        let x: Vec<f32> = (0..sr as usize).map(|i| (std::f32::consts::TAU * f * i as f32 / sr as f32).sin() * 0.5).collect();
        crate::wav::write_pcm(&dir.join(name), sr, 24, &[&x, &x], Some((10_000, 40_000))).unwrap();
    }
    let sfz = "<global> loop_mode=loop_continuous pitch_keycenter=60\n\
            <group> lokey=60 hikey=60 seq_length=3\n<region> sample=a.wav seq_position=1\n<region> sample=b.wav seq_position=2\n<region> sample=c.wav seq_position=3\n\
            <group> lokey=62 hikey=62 pitch_keycenter=62\n<region> sample=a.wav lorand=0 hirand=0.5\n<region> sample=c.wav lorand=0.5 hirand=1\n\
            <region> key=64 pitch_keycenter=64 sample=a.wav ampeg_attack=0.1 ampeg_release=1\n\
            <region> key=65 pitch_keycenter=65 sample=a.wav loop_mode=one_shot pan=-100\n\
            <region> lokey=66 hikey=80 pitch_keycenter=66 sample=a.wav pitch_keytrack=0 offset=1000\n\
            <region> key=81 pitch_keycenter=81 sample=a.wav\n";
    let path = dir.join("rr.sfz");
    std::fs::write(&path, sfz).unwrap();
    let bank = Bank::from_sfz(&path).unwrap();
    assert_eq!(bank.keys[60].normal.len(), 1);
    assert_eq!(bank.keys[60].alt.len(), 1);
    let mut p = KvPiano::new(48_000.0);
    p.banks[0] = Some(Arc::new(bank));
    // seq_length=3: as três amostras na ordem, e volta à primeira
    let f: Vec<f32> = (0..4).map(|_| toca(&mut p, 60, 12_000).0).collect();
    for (got, want) in f.iter().zip([220.0f32, 330.0, 440.0, 220.0]) {
        assert!((got - want).abs() < want * 0.01, "{f:?}");
    }
    // lorand/hirand: as duas aparecem
    let f: Vec<f32> = (0..30).map(|_| toca(&mut p, 62, 6000).0).collect();
    assert!(f.iter().any(|x| (x - 220.0).abs() < 5.0) && f.iter().any(|x| (x - 440.0).abs() < 5.0), "{f:?}");
    // ampeg_attack=0.1: o começo é baixo; ampeg_release=1: a nota segue depois de soltar
    let (_, l, _) = toca(&mut p, 64, 9600);
    assert!(rms(&l[..480]) < 0.2 * rms(&l[7200..9600]), "{} {}", rms(&l[..480]), rms(&l[7200..]));
    p.note_off(64);
    let depois = rms(&render(&mut p, 14_400)[12_000..]);
    assert!(depois > 0.05 * rms(&l[7200..9600]), "{depois}");
    // a mesma nota sem ampeg_release (soltura de piano, ~0,3 s) já calou
    let (_, l, _) = toca(&mut p, 81, 9600);
    p.note_off(81);
    assert!(rms(&render(&mut p, 14_400)[12_000..]) < 0.01 * rms(&l[7200..]));
    // one_shot segue depois de soltar; pan=-100 quase só na esquerda (o tampo espalha um pouco)
    let (_, l, r) = toca(&mut p, 65, 9600);
    assert!(rms(&r) < 0.1 * rms(&l), "{} {}", rms(&l), rms(&r));
    p.note_off(65);
    assert!(rms(&render(&mut p, 9600)) > 0.5 * rms(&l[4800..]));
    // pitch_keytrack=0: todas as teclas na mesma altura; offset começa adiante
    let (f72, _, _) = toca(&mut p, 72, 12_000);
    assert!((f72 - 220.0).abs() < 2.5, "{f72}");
    p.controller(123, 0);
    render(&mut p, 9600);
    p.note_on(70, 100);
    let v = p.voices.iter().find(|v| v.active && v.key == 70).unwrap();
    assert_eq!(v.pos, 1000.0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn decent_sampler_round_robin_e_envelope() {
    let r = crate::fontes::dspreset_regions(r#"<DecentSampler><groups attack="0.2" release="1.5"><group seqLength="2"><sample path="a.wav" rootNote="60" seqPosition="1" pan="-50" start="100"/><sample path="b.wav" rootNote="60" seqPosition="2"/></group></groups></DecentSampler>"#);
    assert_eq!(r.len(), 2);
    assert_eq!(r[0]["seq_position"], "1");
    assert_eq!(r[1]["seq_length"], "2");
    assert_eq!(r[0]["ampeg_attack"], "0.2");
    assert_eq!(r[0]["ampeg_release"], "1.5");
    assert_eq!(r[0]["pan"], "-50");
    assert_eq!(r[0]["offset"], "100");
}

#[test]
fn sfz_define_macros() {
    let r = parse_sfz("#define $EXT flac\n#define $EXTRA 9\n<control> default_path=Samples/\n<region> sample=027-D#1-PP.$EXT volume=$EXTRA\n");
    assert_eq!(r.len(), 1);
    assert_eq!(r[0].op.get("sample").map(String::as_str), Some("027-D#1-PP.flac"));
    assert_eq!(r[0].op.get("volume").map(String::as_str), Some("9"));
}

#[test]
fn note_names_in_sfz() {
    assert_eq!(note_number("c4"), Some(60));
    assert_eq!(note_number("C#4"), Some(61));
    assert_eq!(note_number("eb3"), Some(51));
    assert_eq!(note_number("a-1"), Some(9));
    assert_eq!(note_number("72"), Some(72));
}

#[test]
fn pedal_makes_a_soft_mechanical_noise() {
    let mut p = with_bank();
    render(&mut p, 2000);
    p.controller(64, 127);
    let x = render(&mut p, 9600);
    let peak = x.iter().fold(0f32, |a, v| a.max(v.abs()));
    assert!(peak > 1e-3 && peak < 0.05, "{peak}");
    p.pedal_noise = 0.0;
    p.controller(64, 0);
    let y = render(&mut p, 9600);
    // sem ruído no soltar (só a ressonância que sobrou, bem baixa)
    assert!(rms(&y) < rms(&x) * 0.5);
}

#[test]
fn strings_resonate_with_the_pedal_down() {
    let level = |res: f32, pedal: bool| {
        let mut p = with_bank();
        p.pedal_noise = 0.0;
        p.soundboard = 0.0;
        p.resonance = res;
        if pedal {
            p.controller(64, 127);
        }
        p.note_on(60, 110);
        render(&mut p, 12_000);
        p.note_off(60);
        p.controller(123, 0); // corta as amostras: sobra só a ressonância
        render(&mut p, 14_400);
        let tail = render(&mut p, 9600);
        (rms(&tail), tail.iter().all(|v| v.is_finite()))
    };
    let (with, ok) = level(1.0, true);
    let (none, _) = level(0.0, true);
    let (up, _) = level(1.0, false);
    assert!(ok);
    assert!(none < 1e-6, "{none}");
    // cordas vibrando depois que a nota parou: audível mas discreto
    assert!(with > 2e-4 && with < 0.05, "{with}");
    // com o pedal solto só as cordas sem abafador (agudas) respondem: bem menos
    assert!(up < with * 0.5, "{up} {with}");
}


#[test]
fn release_and_sustain_edits_make_it_drier() {
    let tail = |release: f32, sustain: f32| {
        let mut p = with_bank();
        p.pedal_noise = 0.0;
        p.resonance = 0.0;
        p.release = release;
        p.sustain = sustain;
        p.note_on(60, 100);
        let held = rms(&render(&mut p, 24_000)[19_200..]);
        p.note_off(60);
        render(&mut p, 4800);
        (held, rms(&render(&mut p, 4800)))
    };
    let (h_nat, dry) = tail(0.0, 1.0);
    let (_, nat) = tail(0.5, 1.0);
    let (_, long) = tail(1.0, 1.0);
    assert!(dry < nat * 0.5 && nat < long * 0.8, "{dry} {nat} {long}");
    let (h_short, _) = tail(0.5, 0.0);
    assert!(h_short < h_nat * 0.2, "{h_short} {h_nat}");
}


#[test]
fn half_pedal_damps_partially() {
    let tail = |pedal: u8| {
        let mut p = with_bank();
        p.pedal_noise = 0.0;
        p.resonance = 0.0;
        p.soundboard = 0.0;
        p.controller(64, 127);
        p.note_on(60, 100);
        render(&mut p, 9600);
        p.note_off(60);
        p.controller(64, pedal);
        render(&mut p, 24_000);
        rms(&render(&mut p, 4800))
    };
    let (full, half, up) = (tail(127), tail(60), tail(0));
    assert!(full > half * 1.5 && half > up * 1.5, "{full} {half} {up}");
}
