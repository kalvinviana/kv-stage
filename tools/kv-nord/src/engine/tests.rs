use super::*;

const SR: f32 = 48_000.0;

fn render(e: &mut KvEngine, secs: f32) -> (Vec<f32>, Vec<f32>) {
    let n = (SR * secs) as usize;
    let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
    for c in (0..n).step_by(480) {
        let m = 480.min(n - c);
        e.render_add(&mut l[c..c + m], &mut r[c..c + m]);
    }
    (l, r)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// energia acima de ~4 kHz (diferença de amostras vizinhas) relativa ao total
fn brightness(x: &[f32]) -> f32 {
    let d: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
    rms(&d) / rms(x).max(1e-9)
}

fn only(sec: usize) -> KvEngine {
    let e = KvEngine::new(SR);
    for s in 0..3 {
        e.set_param(P_SEC_BASE + s * SEC_STRIDE, if s == sec { 1.0 } else { 0.0 });
    }
    e
}

fn chord(e: &mut KvEngine) {
    for n in [48, 55, 60, 64, 67] {
        e.note_on(n, 100);
    }
}

fn oito_camadas() -> KvEngine {
    let mut e = KvEngine::new(SR);
    for p in ["PianoOn", "SynthOn", "OrganOn", "SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn", "OrganLayerBOn"] {
        e.set_param(idx(p), 1.0);
    }
    e.set_param(idx("PianoModel"), 1.0);
    e.set_param(idx("SynCOscMode"), 3.0);
    e.apply_params();
    e
}

#[test]
fn visores_nao_mudam_o_som() {
    for por_camada in [0.0, 1.0] {
        let som = |modo: u32| {
            let mut e = oito_camadas();
            for s in ["Piano", "Synth", "Organ"] {
                e.set_param(idx(&format!("{s}FxLayers")), por_camada);
            }
            e.visores.pede(modo);
            chord(&mut e);
            render(&mut e, 0.4)
        };
        let certo = som(0);
        for modo in [1, 10, 13, 14, 20, 30, 40, 99] {
            assert!(certo == som(modo), "o modo {modo} mudou o som");
        }
    }
}

#[test]
fn luzes_seguem_o_fader_e_apagam_com_a_camada() {
    use crate::visores::*;
    let mut e = oito_camadas();
    e.visores.pede(MODO_STAGE);
    chord(&mut e);
    let mut q = vec![0.0; QUADRO];
    let mut toca = |e: &mut KvEngine, s: f32| {
        render(e, s);
        assert!(e.visores.quadro(2000, &mut q));
        q[2..10].to_vec()
    };
    let cheio = toca(&mut e, 0.3);
    for (l, n) in [(0, "PNO A"), (2, "SYN A"), (3, "SYN B"), (4, "SYN C (FM-X)"), (5, "SYN D"), (6, "ORG A"), (7, "ORG B")] {
        assert!(cheio[l] > 0.01, "{n}: {}", cheio[l]);
    }
    assert_eq!(cheio[1], 0.0, "PNO B sem piano aberto");
    // SYN B desligado e o órgão inteiro desligado: caem; o resto continua
    e.set_param(idx("SynthLayerBOn"), 0.0);
    e.set_param(idx("OrganOn"), 0.0);
    for _ in 0..60 {
        toca(&mut e, 0.03);
    }
    let depois = toca(&mut e, 0.03);
    assert!(depois[3] < 1e-3 && depois[6] < 1e-3 && depois[7] < 1e-3, "{depois:?}");
    assert!(depois[2] > 0.01, "{depois:?}");
}

#[test]
fn visor_mostra_o_corte_e_o_envelope_da_nota() {
    use crate::visores::*;
    let mut e = only(SEC_SYNTH);
    e.set_param(idx("Cutoff"), 500.0);
    e.set_param(idx("FilterOn"), 1.0);
    e.set_param(idx("FilterEnv"), 0.5);
    e.set_param(idx("Attack"), 0.001);
    e.set_param(idx("Decay"), 0.2);
    e.set_param(idx("Sustain"), 0.2);
    e.visores.pede(MODO_SYN);
    e.note_on(60, 100);
    let mut q = vec![0.0; QUADRO];
    let mut em = |e: &mut KvEngine, s: f32| {
        render(e, s);
        assert!(e.visores.quadro(2000, &mut q));
        (q[14], q[15], q[ONDA..ONDA + ONDA_N].iter().fold(0.0f32, |a, x| a.max(x.abs())))
    };
    let (c1, _, onda) = em(&mut e, 0.02);
    let (c2, etapa, _) = em(&mut e, 0.6);
    assert!(c1 > c2 * 2.0, "o corte desce com o envelope: {c1} {c2}");
    assert_eq!(etapa, 2.0);
    assert!(onda > 0.01);
    e.note_off(60);
    assert_eq!(em(&mut e, 0.02).1, 3.0);
}

#[test]
fn piano_body_ir_mixes_and_off_is_untouched() {
    let dir = std::env::temp_dir().join("kv_body_ir_test");
    let _ = std::fs::create_dir_all(&dir);
    let p = dir.join("tampo.wav");
    let ir: Vec<f32> = (0..24_000).map(|i| ((i as f32) * 0.05).sin() * (-(i as f32) / 6000.0).exp()).collect();
    crate::wav::write_pcm(&p, 48_000, 24, &[&ir, &ir], None).unwrap();
    *crate::irconv::BODY_LIST.lock().unwrap() = vec![crate::irconv::IrEntry { path: p, folder: "Piano".into(), name: "tampo".into() }];
    let play = |body: f32| {
        let mut e = KvEngine::new(SR);
        e.set_param(idx("PianoModel"), 1.0);
        e.set_param(idx("PianoBodyIR"), body);
        render(&mut e, 0.3); // tempo para o IR abrir
        if body >= 2.0 {
            for _ in 0..400 {
                render(&mut e, 0.01);
                if e.body[0].active().is_some() {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            assert!(e.body[0].active().is_some());
        }
        e.note_on(60, 100);
        render(&mut e, 0.5).0
    };
    let off = play(0.0);
    let fab = play(1.0); // corpo não tem IR de fábrica: 1 = desligado
    let on = play(2.0);
    assert_eq!(off, fab);
    assert!(on.iter().all(|v| v.is_finite()));
    assert_ne!(off, on);
}

#[test]
fn param_table_is_complete() {
    for i in 0..NUM_PARAMS {
        let (name, min, max, def) = param_info(i).unwrap();
        assert!(!name.is_empty() && min < max && (min..=max).contains(&def), "{i} {name}");
    }
    assert!(param_info(NUM_PARAMS).is_none());
}

#[test]
fn organ_and_synth_sound_and_levels() {
    let mut lv = vec![];
    for sec in [SEC_SYNTH, SEC_ORGAN] {
        let mut e = only(sec);
        chord(&mut e);
        let (l, r) = render(&mut e, 1.0);
        assert!(l.iter().chain(&r).all(|x| x.is_finite()));
        let level = rms(&l[24_000..]);
        assert!(level > 0.01, "seção {sec} quase muda: {level}");
        lv.push(level);
    }
    eprintln!("nivel synth {:.3} organ {:.3}", lv[0], lv[1]);
    let ratio = lv[0] / lv[1];
    assert!((0.25..4.0).contains(&ratio), "níveis muito diferentes: {ratio}");
}

#[test]
fn section_off_is_silent_and_sleeps() {
    let mut e = only(SEC_PIANO); // piano sem arquivo: silêncio
    chord(&mut e);
    let (l, _) = render(&mut e, 0.5);
    assert!(rms(&l) < 1e-6);
    assert!(e.sec[SEC_ORGAN].sleeping && e.sec[SEC_SYNTH].sleeping);
}

#[test]
fn synth_cutoff_darkens() {
    let mut bright = only(SEC_SYNTH);
    bright.note_on(48, 100);
    let (a, _) = render(&mut bright, 0.5);
    let mut dark = only(SEC_SYNTH);
    dark.set_param(P_SYN_CUTOFF, 400.0);
    dark.note_on(48, 100);
    let (b, _) = render(&mut dark, 0.5);
    assert!(brightness(&b[12_000..]) < 0.6 * brightness(&a[12_000..]));
}

#[test]
fn drawbars_change_organ() {
    let mut a = only(SEC_ORGAN);
    a.set_param(P_ORG_ROT_ON, 0.0);
    a.note_on(60, 100);
    let (x, _) = render(&mut a, 0.4);
    let mut b = only(SEC_ORGAN);
    b.set_param(P_ORG_ROT_ON, 0.0);
    for k in 0..9 {
        b.set_param(P_ORG_DRAWBAR1 + k, if k == 8 { 8.0 } else { 0.0 });
    }
    b.note_on(60, 100);
    let (y, _) = render(&mut b, 0.4);
    assert!(brightness(&y[9600..]) > 1.5 * brightness(&x[9600..]));
}

/// frequência medida por cruzamentos de zero (subindo), com interpolação
fn freq(x: &[f32]) -> f32 {
    let mut c = vec![];
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            c.push(i as f32 - 1.0 + x[i - 1] / (x[i - 1] - x[i]));
        }
    }
    (c.len() - 1) as f32 * SR / (c[c.len() - 1] - c[0])
}

#[test]
fn analog_drift_detunes_each_note() {
    // a mesma tecla tocada várias vezes: com drift, cada vez sai um pouco diferente
    let spread = |amount: f32| {
        let mut e = only(SEC_SYNTH);
        e.set_param(P_SYN_ANALOG, amount);
        e.set_param(P_SYN_WAVE, 4.0); // seno
        e.set_param(P_SYN_RELEASE, 0.0);
        let mut fs = vec![];
        for _ in 0..6 {
            e.note_on(69, 100);
            let (l, _) = render(&mut e, 0.5);
            e.note_off(69);
            let _ = render(&mut e, 0.05);
            fs.push(freq(&l[2400..]));
        }
        let mx = fs.iter().cloned().fold(0.0, f32::max);
        let mn = fs.iter().cloned().fold(f32::MAX, f32::min);
        (mx, mn)
    };
    let (a1, a0) = spread(0.0);
    let (b1, b0) = spread(1.0);
    let cents = |hi: f32, lo: f32| 1200.0 * (hi / lo).log2();
    eprintln!("sem drift {a0:.3}-{a1:.3} Hz; com drift {b0:.3}-{b1:.3} Hz ({:.2} cents)", cents(b1, b0));
    assert!(cents(a1, a0) < 0.05);
    assert!((0.5..12.0).contains(&cents(b1, b0)));
}

#[test]
fn reverb_leaves_tail_and_fx_run() {
    let mut e = only(SEC_ORGAN);
    let base = P_FX_BASE + SEC_ORGAN * FX_STRIDE;
    e.set_param(base + FX_REV_ON, 1.0);
    e.set_param(base + FX_REV_TYPE, 4.0);
    e.set_param(base + FX_REV_MIX, 0.6);
    e.set_param(base + FX_MOD2_ON, 1.0);
    e.set_param(base + FX_DELAY_ON, 1.0);
    e.set_param(base + FX_AMP_ON, 1.0);
    e.set_param(base + FX_COMP_ON, 1.0);
    e.set_param(P_ORG_ROT_ON, 0.0);
    e.note_on(60, 100);
    let _ = render(&mut e, 0.5);
    e.note_off(60);
    let (l, r) = render(&mut e, 0.6);
    assert!(l.iter().chain(&r).all(|x| x.is_finite()));
    assert!(rms(&l[9600..19200]) > 1e-4, "sem cauda de reverb");
}

#[test]
fn all_mod_types_are_finite() {
    for t in 0..6 {
        let mut e = only(SEC_SYNTH);
        let base = P_FX_BASE + SEC_SYNTH * FX_STRIDE;
        e.set_param(base + FX_MOD1_ON, 1.0);
        e.set_param(base + FX_MOD1_TYPE, t as f32);
        e.set_param(base + FX_MOD2_ON, 1.0);
        e.set_param(base + FX_MOD2_TYPE, t as f32);
        e.set_param(base + FX_REV_ON, 1.0);
        e.set_param(base + FX_REV_TYPE, t as f32);
        chord(&mut e);
        let (l, r) = render(&mut e, 0.3);
        assert!(l.iter().chain(&r).all(|x| x.is_finite() && x.abs() < 8.0), "tipo {t}");
    }
}

#[test]
fn params_from_other_thread() {
    let mut e = only(SEC_SYNTH);
    let sh = e.shared.clone();
    let h = std::thread::spawn(move || {
        for i in 0..2000 {
            sh.set(P_SYN_CUTOFF, 200.0 + (i % 100) as f32 * 100.0);
        }
    });
    chord(&mut e);
    let (l, _) = render(&mut e, 0.3);
    h.join().unwrap();
    assert!(l.iter().all(|x| x.is_finite()));
}

#[test]
fn fm_mode_plays_and_switches_cleanly() {
    let mut e = only(SEC_SYNTH);
    e.set_param(P_SYN_OSC_MODE, 3.0);
    e.set_param(P_FM_PATCH, 0.0);
    e.note_on(60, 100);
    let (l, _) = render(&mut e, 0.3);
    assert!(rms(&l[2400..]) > 0.01, "FM mudo");
    // troca de voz com a nota segurando e volta ao analógico: nada fica preso
    e.set_param(P_FM_PATCH, 2.0);
    let _ = render(&mut e, 0.05);
    e.set_param(P_SYN_OSC_MODE, 0.0);
    e.set_param(P_SYN_RELEASE, 0.01);
    let (l, _) = render(&mut e, 3.0);
    assert!(rms(&l[l.len() - 4800..]) < 1e-5, "nota presa ao trocar de motor");
    // banco carregado por lista (arquivo que não existe é ignorado)
    let names = e.shared.load_fm_list("C:/nao/existe.syx\n");
    assert_eq!(names.lines().count(), crate::fm::presets().len());
}

/// Volume a cada 10 ms.
fn janelas(x: &[f32]) -> Vec<f32> {
    x.chunks(480).map(rms).collect()
}

fn fmx_arp(modo: f32) -> KvEngine {
    let e = only(SEC_SYNTH);
    e.set_param(P_SYN_OSC_MODE, 3.0);
    e.set_param(P_SYN_ARP_MODE, modo);
    e.set_param(P_SYN_ARP_RATE, 120.0);
    e
}

#[test]
fn forma_espectral_do_fmx_vai_para_a_camada_certa() {
    for l in 0..4 {
        let mut e = only(SEC_SYNTH);
        e.set_param(P_SYN_OSC_MODE, 3.0);
        let pre = ["", "SynB", "SynC", "SynD"][l];
        e.set_param(idx(&format!("{pre}FmxForm")), 5.0);
        e.set_param(idx(&format!("{pre}FmxResonance")), 0.5);
        render(&mut e, 0.01);
        for k in 0..4 {
            let f = if k == 0 { &e.fm } else { &e.fm_l[k - 1] };
            assert_eq!(f.espectro.ligada(), k == l, "camada {l}: ligou a {k}");
        }
        // e desliga de novo com a forma 0
        e.set_param(idx(&format!("{pre}FmxForm")), 0.0);
        render(&mut e, 0.01);
        let f = if l == 0 { &e.fm } else { &e.fm_l[l - 1] };
        assert!(!f.espectro.ligada());
    }
    // a FORMA muda o som do FM-X; o SKIRT sozinho (forma 0) não
    let toca = |xs: &[(&str, f32)]| {
        let mut e = only(SEC_SYNTH);
        e.set_param(P_SYN_OSC_MODE, 3.0);
        for (n, v) in xs {
            e.set_param(idx(n), *v);
        }
        e.note_on(48, 100);
        e.note_on(60, 100);
        render(&mut e, 0.3).0
    };
    let antes = toca(&[]);
    let skirt = toca(&[("FmxSkirt", 7.0), ("FmxResonance", 1.0), ("FmxFormOps", 2.0)]);
    assert!(antes.iter().zip(&skirt).all(|(a, b)| a.to_bits() == b.to_bits()));
    let all = toca(&[("FmxForm", 1.0), ("FmxSkirt", 6.0)]);
    assert!(antes.iter().zip(&all).any(|(a, b)| (a - b).abs() > 1e-3));
    assert!(all.iter().all(|v| v.is_finite()));
}

/// As teclas que soam no FM-X (não soltas).
fn no_fm(f: &KvFm) -> Vec<u8> {
    let mut v = f.teclas();
    v.sort_unstable();
    v
}

#[test]
fn arpejo_toca_o_fmx_nas_quatro_camadas() {
    // 120 BPM em colcheias: um passo a cada 0,25 s
    for simd in [0, 8] {
        for l in 0..4 {
            let mut e = fmx_arp(1.0);
            e.set_simd(simd);
            if l > 0 {
                let p = ["SynB", "SynC", "SynD"][l - 1];
                e.set_param(idx(["SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn"][l - 1]), 1.0);
                e.set_param(idx(&format!("{p}OscMode")), 3.0);
                e.set_param(idx(&format!("{p}ArpMode")), 1.0);
                e.set_param(idx(&format!("{p}ArpRate")), 120.0);
            }
            for n in [60, 64, 67] {
                e.note_on(n, 100);
            }
            render(&mut e, 0.1);
            for quer in [60, 64, 67, 60] {
                let f = if l == 0 { &e.fm } else { &e.fm_l[l - 1] };
                assert_eq!(no_fm(f), [quer], "simd {simd} camada {l}");
                let (x, _) = render(&mut e, 0.25);
                assert!(rms(&x) > 1e-3, "mudo");
            }
            for n in [60, 64, 67] {
                e.note_off(n);
            }
            render(&mut e, 0.02);
            let f = if l == 0 { &e.fm } else { &e.fm_l[l - 1] };
            assert!(no_fm(f).is_empty(), "nota presa: simd {simd} camada {l}");
        }
    }
}

#[test]
fn arpejo_no_fmx_modos_pedal_e_hold() {
    // POLY toca o acorde inteiro; GATE solta no meio do passo
    for (modo, meio) in [(5.0, 3), (6.0, 0)] {
        let mut e = fmx_arp(modo);
        for n in [60, 64, 67] {
            e.note_on(n, 100);
        }
        render(&mut e, 0.05);
        assert_eq!(no_fm(&e.fm), [60, 64, 67]);
        render(&mut e, 0.15);
        assert_eq!(no_fm(&e.fm).len(), meio, "modo {modo}");
    }
    // o pedal segura as teclas, não os passos: continua uma nota por vez
    let mut e = fmx_arp(1.0);
    e.controller(64, 127);
    for n in [60, 64, 67] {
        e.note_on(n, 100);
    }
    render(&mut e, 0.1);
    for n in [60, 64, 67] {
        e.note_off(n);
    }
    for quer in [64, 67, 60] {
        render(&mut e, 0.25);
        assert_eq!(no_fm(&e.fm), [quer]);
    }
    e.controller(64, 0);
    render(&mut e, 0.02);
    assert!(no_fm(&e.fm).is_empty(), "preso depois do pedal");
    // KB HOLD: continua sem as teclas; o PANIC para
    e.set_param(E_ARP_HOLD, 1.0);
    e.note_on(60, 100);
    e.note_on(64, 100);
    render(&mut e, 0.1);
    e.note_off(60);
    e.note_off(64);
    render(&mut e, 0.25);
    assert_eq!(no_fm(&e.fm), [64]);
    e.panic();
    render(&mut e, 0.5);
    assert!(no_fm(&e.fm).is_empty(), "o PANIC não parou o HOLD");
}

#[test]
fn desligar_o_arpejo_no_fmx_nao_prende_nem_corta() {
    for modo in [1.0, 5.0] {
        let mut e = fmx_arp(modo);
        e.note_on(60, 100);
        render(&mut e, 0.1);
        e.set_param(P_SYN_ARP_MODE, 0.0);
        // nota nova antes do próximo bloco: toca normal, sem arpejo, e não é cortada
        e.note_on(72, 100);
        e.set_param(E_ARP_HOLD, 1.0);
        render(&mut e, 0.1);
        e.set_param(E_ARP_HOLD, 0.0);
        render(&mut e, 0.5);
        assert_eq!(no_fm(&e.fm), [72], "modo {modo}");
        e.note_off(72);
        e.note_off(60);
        render(&mut e, 0.02);
        assert!(no_fm(&e.fm).is_empty());
        // ligar com uma nota segura solta a nota, como nos outros motores
        e.note_on(60, 100);
        render(&mut e, 0.1);
        e.set_param(P_SYN_ARP_MODE, modo);
        render(&mut e, 0.1);
        assert!(no_fm(&e.fm).is_empty());
    }
}

#[test]
fn arpejo_em_grupo_segue_a_camada_a() {
    let mut e = KvEngine::new(48000.0);
    let bloco = |e: &mut KvEngine| e.render_add(&mut [0.0; 64], &mut [0.0; 64]);
    for (k, v) in [("ArpMode", 1.0), ("SynBArpMode", 2.0), ("ArpSwing", 0.5), ("SynBArpSwing", 0.2), ("SynCArpPattern", 9.0), ("SynDArpStepNotes20", 5.0)] {
        e.set_param(idx(k), v);
    }
    bloco(&mut e);
    assert_eq!((e.syn_l[0].arp, e.syn_l[0].arp_mais.swing, e.syn_l[1].arp_pattern), (ksyn::Arp::Down, 0.2, 9));
    e.set_param(idx("ArpGroup"), 1.0);
    bloco(&mut e);
    e.set_param(idx("SynBArpMode"), 4.0); // guardado para depois
    e.set_param(idx("ArpRate"), 77.0);
    bloco(&mut e);
    for s in &e.syn_l {
        assert_eq!((s.arp, s.arp_mais.swing, s.arp_pattern, s.arp_bpm, s.arp_desenho[19].linhas), (ksyn::Arp::Up, 0.5, 0, 77.0, 0));
    }
    e.set_param(idx("ArpGroup"), 0.0);
    bloco(&mut e);
    assert_eq!((e.syn_l[0].arp, e.syn_l[0].arp_mais.swing, e.syn_l[1].arp_pattern, e.syn_l[2].arp_desenho[19].linhas), (ksyn::Arp::Random, 0.2, 9, 5));
}

#[test]
fn arpejo_no_fmx_igual_com_e_sem_simd() {
    // o bloco cortado na nota do arpejo dá o mesmo som, bit a bit, que uma amostra por vez
    let run = |simd: u8, os: f32| {
        let mut e = fmx_arp(3.0);
        e.set_simd(simd);
        e.set_param(idx("OversampleMode"), os);
        e.set_param(P_SYN_ARP_RATE, 287.0);
        for n in [48, 55, 60, 64] {
            e.note_on(n, 100);
        }
        render(&mut e, 1.5).0
    };
    for os in [0.0, 1.0] {
        let (a, b) = (run(0, os), run(8, os));
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()), "sobreamostragem {os}");
        assert!(janelas(&a).iter().any(|&v| v > 1e-3));
    }
}

#[test]
fn octave_and_note_off_match() {
    let mut e = only(SEC_SYNTH);
    e.set_param(P_SYN_RELEASE, 0.01);
    e.note_on(60, 100);
    let _ = render(&mut e, 0.1);
    e.set_param(P_SEC_BASE + SEC_SYNTH * SEC_STRIDE + 3, 1.0); // oitava muda com a tecla segura
    let _ = render(&mut e, 0.01);
    e.note_off(60); // tem que soltar a nota 60 original
    let (l, _) = render(&mut e, 1.0);
    assert!(rms(&l[24_000..]) < 1e-5, "nota ficou presa");
}

#[test]
fn vocoder_vogais_e_microfone() {
    // vogais: o synth continua soando, com outro timbre, e no mesmo volume (±6 dB)
    let mut e = only(SEC_SYNTH);
    e.note_on(48, 100);
    let (a, _) = render(&mut e, 0.5);
    e.set_param(E_VOC_ON, 1.0);
    let (b, _) = render(&mut e, 0.5);
    let (ra, rb) = (rms(&a[12_000..]), rms(&b[12_000..]));
    assert!(ra > 1e-3 && rb > 1e-3);
    let db = 20.0 * (rb / ra).log10();
    assert!(db.abs() < 6.0, "vogais mudaram o volume em {db:.1} dB");
    // microfone mudo: o vocoder fecha; com voz: abre
    e.set_param(E_VOC_SOURCE, 1.0);
    let n = 24_000;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    for c in (0..n).step_by(480) {
        e.render_with_input(&mut l[c..c + 480], &mut r[c..c + 480]);
    }
    let mudo = rms(&l[12_000..]);
    let (mut l, mut r): (Vec<f32>, Vec<f32>) =
        (0..n).map(|i| (i as f32 * 2.0 * std::f32::consts::PI * 300.0 / SR).sin() * 0.3).map(|x| (x, x)).unzip();
    for c in (0..n).step_by(480) {
        e.render_with_input(&mut l[c..c + 480], &mut r[c..c + 480]);
    }
    let voz = rms(&l[12_000..]);
    assert!(voz > 10.0 * mudo.max(1e-6), "microfone não abriu o vocoder ({mudo} -> {voz})");
}

#[test]
fn polifonia_limita_vozes() {
    let mut e = only(SEC_SYNTH);
    e.set_param(E_SYN_POLY, 2.0);
    render(&mut e, 0.05);
    for k in [48, 52, 55, 60] {
        e.note_on(k, 100);
    }
    render(&mut e, 0.1);
    let ativas = e.va.active_voices();
    assert!(ativas <= 2, "{ativas} vozes tocando com POLIFONIA 2");
    // as camadas B a D seguem a mesma POLIFONIA
    for l in 0..3 {
        assert_eq!(e.syn_l[l].max_voices, 2, "camada {} fora da POLIFONIA", l + 2);
        assert_eq!(e.fm_l[l].max_voices, 2);
    }
}

#[test]
fn note_off_de_outro_canal_nao_solta() {
    let mut e = KvEngine::new(SR);
    for sec in 0..3 {
        e.set_param(P_SEC_BASE + sec * SEC_STRIDE, 1.0);
    }
    e.set_param(E_MIDI_MULTI, 1.0);
    render(&mut e, 0.01);
    e.set_channel(2); // canal do synth
    e.note_on(62, 100);
    e.set_channel(1); // canal do piano: a mesma tecla solta em outro teclado
    e.note_off(62);
    assert_eq!(e.sec[SEC_SYNTH].keys_down, 1, "o note-off do canal 1 soltou a nota do canal 2");
    e.set_channel(2);
    e.note_off(62);
    assert_eq!(e.sec[SEC_SYNTH].keys_down, 0);
}

#[test]
fn midi_por_secao_e_aceitar() {
    let mut e = KvEngine::new(SR);
    for sec in 0..3 {
        e.set_param(P_SEC_BASE + sec * SEC_STRIDE, 1.0);
    }
    e.set_param(E_MIDI_MULTI, 1.0);
    render(&mut e, 0.01);
    e.set_channel(2); // canal do synth
    e.note_on(60, 100);
    assert!(e.sec[SEC_SYNTH].keys_down == 1 && e.sec[SEC_PIANO].keys_down == 0 && e.sec[SEC_ORGAN].keys_down == 0);
    e.note_off(60);
    // pedal desligado nas entradas aceitas: CC64 ignorado
    e.set_param(E_ACCEPT_SUS, 0.0);
    render(&mut e, 0.01);
    e.controller(64, 127);
    assert!(!e.pedal);
    // expressão baixa o volume geral
    e.controller(11, 0);
    assert_eq!(e.expression, 0.0);
}

#[test]
fn atraso_alinha_as_secoes_pelo_caminho_mais_lento() {
    // DESLIGADA: nada passa por sobreamostragem, nenhum atraso a mais
    let mut e = KvEngine::new(SR);
    render(&mut e, 0.05);
    assert!(e.lat_src_d.iter().flatten().all(|&d| d == 0));
    assert!(e.lat_chain_d.iter().all(|&d| d == 0));
    // ECO com piano e órgão: o órgão atrasa 36 amostras, o piano espera o mesmo tanto
    let mut e = only(SEC_PIANO);
    e.set_param(P_SEC_BASE + SEC_ORGAN * SEC_STRIDE, 1.0);
    e.set_param(X_OVERSAMPLE, 1.0);
    render(&mut e, 0.05);
    let os4 = crate::latcomp::lat::OS4.round() as usize;
    assert_eq!(e.lat_src_d[SEC_PIANO][0], os4);
    assert_eq!(e.lat_src_d[SEC_ORGAN][0], 0);
    // seção sozinha: nada para alinhar, nenhum atraso
    let mut e = only(SEC_ORGAN);
    e.set_param(X_OVERSAMPLE, 1.0);
    render(&mut e, 0.05);
    assert_eq!(e.lat_src_d[SEC_ORGAN][0], 0);
}

#[test]
fn atraso_alinha_as_cadeias_com_amp() {
    // AMP ligado só na cadeia do piano: a do órgão espera as 36 amostras da válvula
    let mut e = only(SEC_PIANO);
    e.set_param(P_SEC_BASE + SEC_ORGAN * SEC_STRIDE, 1.0);
    e.set_param(E_FX_ALL_ON, 1.0);
    e.set_param(P_FX_BASE + SEC_PIANO * FX_STRIDE + 8, 1.0);
    render(&mut e, 0.05);
    let os4 = crate::latcomp::lat::OS4.round() as usize;
    assert_eq!(e.lat_chain_d[SEC_PIANO], 0);
    assert_eq!(e.lat_chain_d[SEC_ORGAN], os4);
    // sem o órgão, a cadeia do piano está sozinha e continua sem atraso a mais
    e.set_param(P_SEC_BASE + SEC_ORGAN * SEC_STRIDE, 0.0);
    render(&mut e, 0.05);
    assert_eq!(e.lat_chain_d[SEC_PIANO], 0);
}

/// 0.18.0: com núcleos extras o som é o mesmo, bit a bit, que num núcleo só (tudo ligado,
/// todas as camadas, LAYER SLCT, sobreamostragem MAX, notas entrando e saindo).
#[test]
fn nucleos_extras_dao_o_mesmo_som_bit_a_bit() {
    let play = |workers: usize| {
        let mut e = KvEngine::new(SR);
        e.pool = crate::pool::Pool::new(workers);
        assert_eq!(e.pool.workers(), workers);
        for n in ["PianoOn", "SynthOn", "OrganOn", "PianoLayerBOn", "SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn", "OrganLayerBOn"] {
            e.set_param(idx(n), 1.0);
        }
        e.set_param(idx("PianoModel"), 1.0);
        e.set_param(idx("Unison"), 3.0);
        e.set_param(idx("SynBUnison"), 2.0);
        e.set_param(idx("SynDWaveform"), 4.0);
        e.set_param(idx("OversampleMode"), 2.0);
        for p in ["Synth", "Organ"] {
            e.set_param(idx(&format!("{p}AmpOn")), 1.0);
            e.set_param(idx(&format!("{p}DelayOn")), 1.0);
        }
        let mut out = Vec::new();
        for (k, key) in [48u8, 55, 60, 64, 67, 72].iter().enumerate() {
            e.note_on(*key, 90 + k as u8 * 5);
            let (l, r) = render(&mut e, 0.05);
            out.extend(l);
            out.extend(r);
            if k == 2 {
                // cada camada do synth com a sua cadeia (LAYER SLCT) no meio da música
                e.set_param(idx("SynthFxLayers"), 1.0);
            }
        }
        for key in [48u8, 60, 67] {
            e.note_off(key);
        }
        let (l, r) = render(&mut e, 0.2);
        out.extend(l);
        out.extend(r);
        out
    };
    let one = play(0);
    assert!(one.iter().any(|v| v.abs() > 1e-3));
    for w in [1, 3] {
        let many = play(w);
        assert!(one.iter().zip(&many).all(|(a, b)| a.to_bits() == b.to_bits()), "{w} núcleos extras");
    }
}

/// Erro (pânico) num trabalho de um núcleo extra chega à thread de áudio (a guarda do lib.rs
/// conta e o motor segue no bloco seguinte).
#[test]
fn erro_num_nucleo_extra_vira_erro_do_render() {
    let mut e = KvEngine::new(SR);
    e.pool = crate::pool::Pool::new(2);
    let jobs = Jobs([0, 1, 2, 3, 4, 5].map(|_| std::cell::UnsafeCell::new(None)));
    assert!(e.pool.run(3, &jobs, run_job));
    assert!(!e.pool.run(3, &jobs, |_, i| assert!(i != 1, "erro de teste")));
    chord(&mut e);
    let (l, _) = render(&mut e, 0.1);
    assert!(l.iter().all(|v| v.is_finite()));
}

#[test]
fn programa_que_nao_aceita_bend_ou_pedal_solta_os_dois() {
    // o som depois de abrir um programa que não aceita: igual ao de quem nunca puxou nem pisou
    let toca = |gesto: bool| {
        let mut e = only(SEC_SYNTH);
        if gesto {
            e.pitch_bend(0.8);
            e.controller(64, 127);
            e.controller(1, 100);
            e.controller(CC_AFTERTOUCH, 90);
        }
        for p in [E_ACCEPT_SUS, E_ACCEPT_PBMOD, E_ACCEPT_AT] {
            e.set_param(p, 0.0);
        }
        render(&mut e, 0.1);
        // o gesto de soltar chega depois e é ignorado, como na vida real
        e.pitch_bend(0.0);
        e.controller(64, 0);
        e.note_on(60, 100);
        let mut v = render(&mut e, 0.5).0;
        e.note_off(60);
        v.extend(render(&mut e, 1.0).0);
        v
    };
    let (a, b) = (toca(false), toca(true));
    assert!(rms(&a[..24_000]) > 1e-3 && rms(&a[60_000..]) < 1e-4);
    assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn trocar_a_sobreamostragem_tocando_nao_estala_no_motor() {
    // antes: tocando o synth, trocar ECO ou MAX para DESLIGADA saltava ~8 vezes o passo normal
    let step = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
    // vários começos: a troca pega o som (e as reflexões da Leslie) em fases diferentes
    for (sec, atraso) in [SEC_SYNTH, SEC_ORGAN].into_iter().flat_map(|s| (0..12).map(move |k| (s, k * 37))) {
        let mut e = only(sec);
        chord(&mut e);
        let (l, _) = render(&mut e, 1.0);
        let mut antes = [vec![0.0; atraso], vec![0.0; atraso]];
        let [al, ar] = &mut antes;
        e.render_add(al, ar);
        let normal = step(&l[24_000..]);
        for os in [1.0, 2.0, 0.0, 2.0, 1.0, 0.0] {
            e.set_param(X_OVERSAMPLE, os);
            let (l, r) = render(&mut e, 0.1);
            assert!(l.iter().chain(&r).all(|x| x.is_finite()));
            let s = step(&l);
            assert!(s < normal * 1.5 + 1e-3, "seção {sec}, começo {atraso}, nível {os}: salto {s} (normal {normal})");
            assert_eq!(e.os_level, os as u8, "a troca tem que acontecer em 0,1 s");
        }
    }
}

fn idx(name: &str) -> usize {
    (0..NUM_PARAMS).find(|&i| param_info(i).unwrap().0 == name).unwrap_or_else(|| panic!("{name}"))
}

#[test]
fn fita_e_trafo_nao_deixam_denormais_no_silencio() {
    // antes: no silêncio depois da nota, o estado dos filtros da FITA e do TRAFO caía até
    // números denormais e o bloco ficava ~17 vezes mais lento
    let mut e = only(SEC_SYNTH);
    e.set_param(idx("TapeOn"), 1.0);
    e.set_param(idx("TrafoOn"), 1.0);
    e.note_on(60, 100);
    render(&mut e, 0.5);
    e.note_off(60);
    let (l, r) = render(&mut e, 20.0);
    let sub = l.iter().chain(&r).filter(|x| x.is_subnormal()).count();
    assert_eq!(sub, 0, "{sub} amostras denormais na saída");
    assert!(e.trafo.flux.iter().all(|f| !f.is_subnormal()));
    // e o fim fica em silêncio de verdade
    assert!(l[l.len() - 4800..].iter().chain(&r[r.len() - 4800..]).all(|x| x.abs() < 1e-20));
}

#[test]
fn protecao_de_pico_segura_o_acorde_forte() {
    // acorde de 10 notas na força máxima com piano, synth e órgão: antes passava de +5 dBFS
    let mut e = KvEngine::new(SR);
    for n in ["PianoOn", "SynthOn", "OrganOn"] {
        e.set_param(idx(n), 1.0);
    }
    for k in [36u8, 43, 48, 52, 55, 60, 64, 67, 72, 76] {
        e.note_on(k, 127);
    }
    let (l, r) = render(&mut e, 2.0);
    let pk = l.iter().chain(&r).fold(0.0f32, |a, x| a.max(x.abs()));
    assert!(pk < 1.0, "pico {pk}");
    assert!(pk > 0.8, "pico {pk}: a proteção não deveria esmagar o som");
}

/// VOLUME DA SAIDA: +6 dB sobe o som exatamente 6 dB enquanto a proteção não age, e a saída
/// continua abaixo de 0 dBFS com o reforço no máximo.
#[test]
fn volume_da_saida_sobe_o_som_sem_estourar() {
    let toca = |db: f32, teclas: &[u8], vel: u8| {
        let mut e = only(SEC_PIANO);
        e.set_param(idx("PianoModel"), 1.0);
        e.set_param(idx("OutputBoost"), db);
        render(&mut e, 0.2); // o volume anda devagar até o valor novo
        for k in teclas {
            e.note_on(*k, vel);
        }
        render(&mut e, 1.0).0
    };
    let (a, b) = (toca(0.0, &[60], 80), toca(6.0, &[60], 80));
    let db = 20.0 * (rms(&b) / rms(&a)).log10();
    assert!((db - 6.0).abs() < 0.05, "subiu {db} dB");
    let c = toca(18.0, &[36, 43, 48, 52, 55, 60, 64, 67], 127);
    let pk = c.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    assert!(pk < 1.0 && pk > 0.8, "pico {pk}");
}

#[test]
fn camadas_do_synth_somam_e_tem_parametros_proprios() {
    let mut e = only(SEC_SYNTH);
    e.note_on(57, 100);
    let (a, _) = render(&mut e, 0.3);
    let ra = rms(&a[4800..]);
    // liga a camada B com outra forma de onda: soa mais (soma) e o timbre muda
    e.set_param(idx("SynthLayerBOn"), 1.0);
    e.set_param(idx("SynBWaveform"), 4.0); // seno
    e.note_off(57);
    render(&mut e, 0.5);
    e.note_on(57, 100);
    let (b, _) = render(&mut e, 0.3);
    assert!(rms(&b[4800..]) > ra * 1.1, "camada B não somou");
    // só a B (A desligada): seno é bem mais escuro que a serra da A
    e.set_param(idx("SynthLayerAOn"), 0.0);
    let (c, _) = render(&mut e, 0.3);
    assert!(brightness(&c[9600..]) < 0.5 * brightness(&a[4800..]));
    assert!(param_info(NUM_PARAMS - 1).is_some());
}

#[test]
fn nomes_dos_parametros_sao_unicos() {
    let mut seen = std::collections::HashSet::new();
    for i in 0..NUM_PARAMS {
        let n = param_info(i).unwrap().0;
        assert!(n.starts_with("Reserved") || seen.insert(n.clone()), "nome repetido: {n}");
    }
    assert_eq!(idx("SynDWaveform"), E_SYN_D + 1);
    assert_eq!(idx("OrganBReverbMix"), X_XFX_BASE + 4 * FX_STRIDE + FX_REV_MIX);
    assert_eq!(idx("SynthRigCabIR"), X_CAB_IR + 1);
    assert_eq!(idx("LeslieIR"), X_LES_IR);
    assert_eq!(idx("SynDMorphPedalVol"), X_BODY_IR - 1);
    assert_eq!(idx("PianoBodyMix"), X_BODY_MIX);
    assert_eq!(idx("OversampleMode"), X_SYN3_BASE - 1);
    assert_eq!(idx("Fm4Op1Level"), X_SYN3_BASE);
    assert_eq!(idx("SynDFm4Feedback"), X_FM4_AA - 1);
    assert_eq!(idx("SynDFm4AntiAlias"), X_RHODES_VAR - 1);
    assert_eq!(idx("ClavVariant"), X_OUT_BOOST - 1);
    assert_eq!(idx("OutputBoost"), X_REALISMO - 1);
    assert_eq!(idx("Realism"), X_ARP_DES - 1);
    assert_eq!(idx("ArpStepNotes1"), X_ARP_DES);
    assert_eq!(idx("SynBArpStepExtra16"), X_ARP_DES + ARP_DES_N + 47);
    assert_eq!(idx("SynDArpPolyDir"), X_ARP_CAMADA - 1);
    assert_eq!(idx("SynDArpPatternLength"), X_ARP_MAIS - 1);
    assert_eq!(idx("ArpStepNotes17"), X_ARP_MAIS);
    assert_eq!(idx("SynCArpSlot"), X_ARP_MAIS + 2 * ARP_MAIS_N + 48 + 12);
    assert_eq!(idx("ArpGroup"), X_MASTER_MONO - 1);
    assert_eq!(idx("MasterMonoOn"), X_MASTER_MONO);
    assert_eq!(idx("MasterBassMonoHz"), X_SYN_TOLER - 1);
    assert_eq!(idx("SynthVoiceTolerance"), X_PNO_TEMPER - 1);
    // Acústicos 3 vem depois, no fim da tabela
    assert_eq!(idx("PianoTemper"), X_PNO_TEMPER);
    assert_eq!(idx("PianoTemperCents0"), X_PNO_TEMPER_CENTS);
    assert_eq!(idx("PianoTemperCents11"), X_PNO_TEMPER_CENTS + 11);
    assert_eq!(idx("PianoNoteDb21"), X_PNO_NOTA_DB);
    assert_eq!(idx("PianoNoteCents108"), X_PNO_NOTA_CENTS + 87);
    assert_eq!(idx("PianoNoteHard108"), X_PNO_ELET_VOZ - 1);
    assert_eq!(idx("PianoElecVoice"), X_MOOG_BASE - 1);
    // FIDELIDADE MOOG (0.57.0), um bloco por camada
    assert_eq!(idx("Osc3Level"), X_MOOG_BASE);
    assert_eq!(idx("SynBOsc3Level"), X_MOOG_BASE + MOOG_N);
    assert_eq!(idx("SynDFilterOverload"), X_VCO_BASE - 1);
    // VCO SUB (motor 21, 0.59.0) depois, um bloco por camada
    assert_eq!(idx("VcoSawLevel"), X_VCO_BASE);
    assert_eq!(idx("SynBVcoSawLevel"), X_VCO_BASE + VCO_N);
    assert_eq!(idx("SynDEnvLfoTrigOn"), X_FMX_BASE - 1);
    // FORMAS ESPECTRAIS do FM-X (0.61.0) no fim, uma por camada
    assert_eq!(idx("FmxForm"), X_FMX_BASE);
    assert_eq!(idx("SynBFmxForm"), X_FMX_BASE + FMX_N);
    assert_eq!(idx("SynDFmxFormOps"), NUM_PARAMS - 1);
    // o GROUP leva cada ajuste de arpejo ao mesmo ajuste das outras camadas
    for j in 0..ARP_CAMADA_N {
        let a = param_info(arp_indice(0, j)).unwrap().0;
        assert!(a.starts_with("Arp"), "{a}");
        for (l, p) in ["SynB", "SynC", "SynD"].iter().enumerate() {
            assert_eq!(param_info(arp_indice(l + 1, j)).unwrap().0, format!("{p}{a}"));
            assert_eq!(arp_lugar(arp_indice(l + 1, j)), Some((l + 1, j)));
        }
    }
    assert_eq!(idx("SynBUniDetune"), X_SYN2_BASE + SYN2_N);
    assert_eq!(idx("UniDetune"), X_SYN2_BASE);
}

#[test]
fn camada_d_do_synth_soma() {
    let mut e = only(SEC_SYNTH);
    e.note_on(57, 100);
    let (a, _) = render(&mut e, 0.3);
    e.set_param(idx("SynthLayerAOn"), 0.0);
    e.set_param(idx("SynthLayerDOn"), 1.0);
    e.set_param(idx("SynDWaveform"), 4.0); // seno
    e.note_off(57);
    render(&mut e, 0.5);
    e.note_on(57, 100);
    let (d, _) = render(&mut e, 0.3);
    assert!(rms(&d[4800..]) > 0.01, "camada D muda");
    assert!(brightness(&d[4800..]) < 0.5 * brightness(&a[4800..]));
    // desligar a D solta as notas dela
    e.set_param(idx("SynthLayerDOn"), 0.0);
    let (z, _) = render(&mut e, 0.5);
    assert!(rms(&z[19200..]) < 1e-4);
}

#[test]
fn zona_de_teclado() {
    let mut e = only(SEC_ORGAN);
    e.set_param(idx("OrganKeyLow"), 60.0);
    e.note_on(48, 100);
    let (a, _) = render(&mut e, 0.2);
    assert!(rms(&a) < 1e-5, "nota fora da zona tocou");
    e.note_on(64, 100);
    let (b, _) = render(&mut e, 0.2);
    assert!(rms(&b[4800..]) > 0.01);
    e.note_off(64);
    e.note_off(48);
}

#[test]
fn efeito_por_camada() {
    // piano B com delay só nele: com TODAS a cadeia da seção (sem delay) vale para as duas
    let run = |per: bool| {
        let mut e = only(SEC_ORGAN);
        e.set_param(idx("OrganLayerAOn"), 0.0);
        e.set_param(idx("OrganLayerBOn"), 1.0);
        e.set_param(idx("OrganBDelayOn"), 1.0);
        e.set_param(idx("OrganBDelayTime"), 300.0);
        e.set_param(idx("OrganBDelayMix"), 0.5);
        e.set_param(idx("OrganFxLayers"), if per { 1.0 } else { 0.0 });
        e.note_on(60, 100);
        render(&mut e, 0.1);
        e.note_off(60);
        let (t, _) = render(&mut e, 0.5);
        rms(&t[9600..])
    };
    let (todas, por) = (run(false), run(true));
    assert!(todas < 1e-3, "sem delay a cauda acaba: {todas}");
    assert!(por > 3.0 * todas.max(1e-5), "delay da camada B: {por} vs {todas}");
}

#[test]
fn entrada_do_microfone() {
    // microfone só na entrada 2: "1+2" e "2" o ouvem, "1" não; o ganho multiplica
    let run = |input: f32, gain: f32| {
        let mut e = only(SEC_SYNTH);
        e.set_param(idx("VocOn"), 1.0);
        e.set_param(idx("VocSourceMode"), 1.0);
        e.set_param(X_MIC_INPUT, input);
        e.set_param(X_MIC_GAIN, gain);
        e.apply_params();
        let mut l = vec![0.0f32; 480];
        let mut r: Vec<f32> = (0..480).map(|i| (i as f32 * 0.05).sin() * 0.5).collect();
        e.render_with_input(&mut l, &mut r);
        rms(&e.mic[..480])
    };
    let (mix, um, dois) = (run(0.0, 0.0), run(1.0, 0.0), run(2.0, 0.0));
    assert!(um == 0.0 && dois > 0.3 && (mix - dois / 2.0).abs() < 1e-4, "{mix} {um} {dois}");
    assert!((run(2.0, 20.0) / dois - 10.0).abs() < 1e-3);
}

#[test]
fn midi_trig_recomeca_o_lfo() {
    // trêmolo lento: com MIDI TRIG duas notas iguais começam no mesmo ponto do LFO
    let run = |trig: bool| {
        let mut e = only(SEC_ORGAN);
        e.set_param(idx("OrganMod1On"), 1.0);
        e.set_param(idx("OrganMod1Rate"), 0.5);
        e.set_param(idx("OrganMod1Amount"), 1.0);
        e.set_param(idx("OrganModTrig"), if trig { 1.0 } else { 0.0 });
        e.set_param(P_ORG_ROT_ON, 0.0);
        e.note_on(60, 100);
        let (a, _) = render(&mut e, 0.3);
        e.note_off(60);
        render(&mut e, 0.73);
        e.note_on(60, 100);
        let (b, _) = render(&mut e, 0.3);
        (rms(&a[2400..9600]), rms(&b[2400..9600]))
    };
    let (a, b) = run(true);
    assert!((a - b).abs() < 0.1 * a, "com MIDI TRIG: {a} {b}");
    let (a, b) = run(false);
    assert!((a - b).abs() > 0.1 * a, "sem MIDI TRIG o LFO continua: {a} {b}");
}

#[test]
fn arpejo_com_padrao_e_atraso_do_vibrato() {
    let mut s = crate::synth::KvSynth::new(SR);
    s.arp = crate::synth::Arp::Up;
    s.arp_bpm = 120.0;
    s.release = 0.01;
    s.arp_pattern = 2; // pausa, nota, pausa, nota...
    s.arp_plen = 4;
    s.note_on(60, 100);
    // a primeira colcheia (0,25 s) é pausa
    let mut first = 0.0f32;
    for _ in 0..(0.2 * SR) as usize {
        first = first.max(s.render_frame()[0].abs());
    }
    let mut second = 0.0f32;
    for _ in 0..(0.25 * SR) as usize {
        second = second.max(s.render_frame()[0].abs());
    }
    assert!(first < 1e-4 && second > 0.05, "{first} {second}");
    let e = KvEngine::new(SR);
    e.set_param(X_VIB_DELAY, 1.5);
    e.set_param(X_ARP_PATTERN, 3.0);
    let mut e = e;
    render(&mut e, 0.01);
    assert_eq!(e.va.vib_delay, 1.5);
    assert_eq!(e.syn_l[2].arp_pattern, 3);
    // RITMO e PASSOS por camada: sem escolha própria valem os da A
    e.set_param(idx("SynCArpPattern"), 9.0);
    e.set_param(idx("SynCArpPatternLength"), 5.0);
    e.set_param(X_ARP_PLEN, 12.0);
    render(&mut e, 0.01);
    assert_eq!([e.va.arp_pattern, e.syn_l[0].arp_pattern, e.syn_l[1].arp_pattern, e.syn_l[2].arp_pattern], [3, 3, 9, 3]);
    assert_eq!([e.va.arp_plen, e.syn_l[0].arp_plen, e.syn_l[1].arp_plen, e.syn_l[2].arp_plen], [12, 12, 5, 12]);
}

/// Volume (dB) da mesma nota nas camadas A e B, com a B ligada em horas diferentes: devolve o maior
/// menos o menor entre as horas, a pior das notas.
fn varia_a_mais_b(ajustes: &[(&str, f32)], antes: &str, depois: &str) -> f32 {
    let notas = [40u8, 52, 60, 67, 79];
    let mut faixa = [(f32::MAX, f32::MIN); 5];
    for hora in [0usize, 3, 12, 33] {
        let mut e = only(SEC_ORGAN);
        e.set_param(idx("OrganLayerAOn"), 0.0);
        for (n, v) in ajustes {
            e.set_param(idx(n), *v);
        }
        e.set_param(idx(antes), 1.0);
        let mut toca = |e: &mut KvEngine, k: u8, blocos: usize| {
            e.note_on(k, 100);
            let mut soma = 0f64;
            for _ in 0..blocos {
                let (mut l, mut r) = ([0f32; 256], [0f32; 256]);
                e.render_add(&mut l, &mut r);
                soma += l.iter().chain(&r).map(|x| f64::from(*x).powi(2)).sum::<f64>();
            }
            e.note_off(k);
            (10.0 * (soma / (blocos * 512) as f64).max(1e-20).log10()) as f32
        };
        toca(&mut e, 55, 5 + hora);
        e.set_param(idx(depois), 1.0);
        toca(&mut e, 57, 40);
        for (k, f) in notas.iter().zip(&mut faixa) {
            let v = toca(&mut e, *k, 40);
            *f = (f.0.min(v), f.1.max(v));
        }
    }
    faixa.iter().map(|f| f.1 - f.0).fold(0.0, f32::max)
}

/// O vento, os contatos e a Leslie já mexem um pouco no volume de um órgão sozinho; as duas camadas
/// juntas não podem variar mais que ele.
#[test]
fn orgao_a_mais_b_com_o_mesmo_volume() {
    let mut ruins = Vec::new();
    for (real, a, b) in [(0.0, 0.0, 0.0), (0.0, 1.0, 1.0), (1.0, 0.0, 0.0), (1.0, 1.0, 1.0), (1.0, 2.0, 2.0), (1.0, 3.0, 3.0), (1.0, 1.0, 2.0)] {
        for (rot, vib) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0)] {
            let aj = [("Realism", real), ("OrganModel", a), ("OrgBOrganModel", b), ("RotaryOn", rot), ("VibOn", vib), ("OrgBVibOn", vib), ("VibType", 5.0), ("OrgBVibType", 5.0)];
            let so = varia_a_mais_b(&aj, "OrganLayerAOn", "OrganLayerAOn");
            for (antes, depois) in [("OrganLayerAOn", "OrganLayerBOn"), ("OrganLayerBOn", "OrganLayerAOn")] {
                let v = varia_a_mais_b(&aj, antes, depois);
                eprintln!("real {real} modelos {a}+{b} leslie {rot} vibrato {vib} {depois} depois: sozinho {so:.2}, juntas {v:.2} dB");
                if v > so + 1.0 {
                    ruins.push((real, a, b, rot, vib, depois, so, v));
                }
            }
        }
    }
    assert!(ruins.is_empty(), "{ruins:?}");
}

#[test]
fn orgao_b_piano_b_solo_transpose_panic() {
    let mut e = only(SEC_ORGAN);
    e.set_param(idx("OrganLayerAOn"), 0.0);
    e.set_param(idx("OrganLayerBOn"), 1.0);
    e.note_on(60, 100);
    let (a, _) = render(&mut e, 0.3);
    assert!(rms(&a[4800..]) > 1e-3, "órgão B mudo");
    // SOLO no piano cala o órgão
    e.set_param(P_SOLO, 1.0);
    let (b, _) = render(&mut e, 0.3);
    assert!(rms(&b[9600..]) < 1e-4);
    e.set_param(P_SOLO, 0.0);
    // TRANSPOSE: a tecla 60 vira 62
    e.set_param(P_TRANSPOSE, 2.0);
    render(&mut e, 0.01);
    e.note_on(64, 100);
    assert_eq!(e.sec[SEC_ORGAN].held[64], 66);
    // PANIC solta tudo
    e.set_param(E_PANIC, 1.0);
    render(&mut e, 0.01);
    assert_eq!(e.sec[SEC_ORGAN].keys_down, 0);
}

/// Repetir uma nota com o pedal no fundo não pode deixar o synth contando uma tecla a mais: o KB HOLD
/// deixava de começar um acorde novo depois disso.
#[test]
fn repetir_a_nota_no_pedal_nao_prende_o_kb_hold() {
    let mut e = only(SEC_SYNTH);
    e.set_param(idx("ArpMode"), 1.0);
    e.controller(64, 127);
    for _ in 0..3 {
        e.note_on(60, 100);
        e.note_off(60);
    }
    e.controller(64, 0);
    e.set_param(idx("ArpHold"), 1.0);
    for n in [64, 67] {
        e.note_on(n, 100);
        e.note_off(n);
    }
    assert_eq!(e.va.teclas_do_arpejo(), vec![67], "o 2º toque começa um acorde novo");
}

/// PANIC com o pedal no fundo cala todos os pianos (o som de antes seguia até acabar sozinho).
#[test]
fn panic_com_o_pedal_no_fundo_cala_todos_os_pianos() {
    let mut falhas = Vec::new();
    for real in [0.0, 1.0] {
        for m in 1..=12 {
            let mut e = only(SEC_PIANO);
            e.set_param(idx("PianoModel"), m as f32);
            e.set_param(X_REALISMO, real);
            e.controller(64, 127);
            e.note_on(48, 110);
            let (a, _) = render(&mut e, 0.3);
            e.set_param(E_PANIC, 1.0);
            render(&mut e, 1.0);
            let (b, _) = render(&mut e, 0.2);
            let (x, y) = (rms(&a), rms(&b));
            if x < 1e-4 || y > 0.02 * x {
                falhas.push(format!("modelo {m} realismo {real}: {x:.5} -> {y:.5}"));
            }
        }
    }
    assert!(falhas.is_empty(), "{falhas:#?}");
}

/// `.nsmp4` mínimo: uma amostra mono (onda quadrada de 220 Hz), sem mapa de zonas.
pub(crate) fn tiny_nsmp() -> Vec<u8> {
    let rate = 44_100u16;
    let frames_per = 32usize;
    let mut data = Vec::new();
    let mut t = 0usize;
    for _ in 0..200 {
        // ordem 0, 16 bits, 32 quadros mono: 16 palavras de 32 bits
        let w: u32 = (frames_per as u32) | (15 << 19);
        data.extend_from_slice(&w.to_be_bytes());
        for _ in 0..frames_per / 2 {
            let mut word = 0u32;
            for _ in 0..2 {
                let v: i16 = if (t / 100) % 2 == 0 { 4000 } else { -4000 };
                word = (word << 16) | u32::from(v as u16);
                t += 1;
            }
            data.extend_from_slice(&word.to_be_bytes());
        }
    }
    let mut stk = vec![0u8; 0x44];
    stk[0..4].copy_from_slice(&1u32.to_be_bytes());
    stk[5] = 57; // A3 = 220 Hz
    stk[6..8].copy_from_slice(&rate.to_be_bytes());
    stk[8] = 1;
    stk[0x29] = 1; // sem loop
    stk[0x39..0x3D].copy_from_slice(&0f32.to_be_bytes());
    stk.extend_from_slice(&data);
    let mut f = vec![0u8; 0x3C];
    f[0..4].copy_from_slice(b"CBIN");
    f[0x2C..0x30].copy_from_slice(b"NSMP");
    let mut hdr = vec![0u8; 42];
    hdr[10..18].copy_from_slice(b"Quadrada");
    for (tag, pl) in [(b"\0hdr", &hdr), (b"\0stk", &stk)] {
        f.extend_from_slice(tag);
        f.extend_from_slice(&[0u8; 4]);
        f.extend_from_slice(&(pl.len() as u32).to_be_bytes());
        f.extend_from_slice(pl);
    }
    f
}

#[test]
fn amostra_nord_toca_na_camada_do_synth_e_volta_ao_motor() {
    let dir = std::env::temp_dir().join(format!("kv_synsmp_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    // a amostra dentro de um backup, como vem da Nord
    let zip = crate::nordlib::tests::stored_zip(&[("Sample/Teste/Quadrada 4.0.nsmp4", &tiny_nsmp())]);
    let backup = dir.join("b.ns4b");
    std::fs::write(&backup, zip).unwrap();
    let path = format!("{}::Sample/Teste/Quadrada 4.0.nsmp4", backup.display());

    let mut e = only(SEC_SYNTH);
    e.load_piano(Path::new(&format!("SL1|{path}")));
    for _ in 0..200 {
        render(&mut e, 0.01);
        if e.smp_live(0) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(e.smp_live(0), "amostra não abriu: {}", e.synth_sample_status(0));
    e.note_on(57, 110);
    let (a, _) = render(&mut e, 0.1);
    assert!(rms(&a[480..]) > 1e-3, "camada A muda");
    // a quadrada da amostra: 220 Hz = 22 ciclos (44 cruzamentos) em 0,1 s
    let flips = a.windows(2).filter(|w| (w[0] > 0.0) != (w[1] > 0.0)).count();
    assert!((38..=50).contains(&flips), "não é a amostra: {flips} cruzamentos");
    e.note_off(57);
    render(&mut e, 1.0);
    // "SL1|" tira a amostra: a camada volta ao motor do synth
    e.load_piano(Path::new("SL1|"));
    assert!(!e.smp_live(0));
    e.note_on(57, 110);
    let (b, _) = render(&mut e, 0.1);
    assert!(rms(&b[480..]) > 1e-3, "o synth não voltou");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn blocos_das_camadas_tem_os_parametros_certos() {
    assert_eq!(MAIN_PARAMS[SYN_LAYER_IDX[0]].name, "OscMode");
    assert_eq!(MAIN_PARAMS[*SYN_LAYER_IDX.last().unwrap()].name, "FmAlgorithm");
    assert_eq!(MAIN_PARAMS[ORG_LAYER_IDX[0]].name, "OrganModel");
    assert_eq!(MAIN_PARAMS[ORG_LAYER_IDX[16]].name, "OrganClick");
    assert!(E_ORG_B + ORG_LAYER_IDX.len() <= NUM_PARAMS);
    assert!(E_SYN_C >= E_SYN_B + SYN_LAYER_IDX.len() && E_ORG_B >= E_SYN_C + SYN_LAYER_IDX.len());
}
