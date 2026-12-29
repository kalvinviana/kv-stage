use super::*;
const SR: f32 = 48_000.0;

fn render(s: &mut KvSynth, n: usize) -> Vec<f32> {
    (0..n).map(|_| s.render_frame()[0]).collect()
}
fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}
fn mag(x: &[f32], f: f32) -> f32 {
    let (mut a, mut b) = (0f32, 0f32);
    for (i, v) in x.iter().enumerate() {
        let p = TAU * f * i as f32 / SR;
        a += v * p.sin();
        b += v * p.cos();
    }
    (a * a + b * b).sqrt() / x.len() as f32
}

/// som da forma `w` (A3 220 Hz, sem filtro) com OSC CTRL `ctrl`
fn misc_render(w: Wave, ctrl: f32, note: u8) -> Vec<f32> {
    let mut s = KvSynth::new(SR);
    s.analog = 0.0;
    s.filter_on = false;
    s.wave = w;
    s.osc_ctrl = ctrl;
    s.note_on(note, 100);
    render(&mut s, 24_000)[4800..].to_vec()
}

#[test]
fn misc_forms_have_their_harmonics_and_morph_to_sine() {
    let h = |x: &[f32], k: f32| mag(x, 220.0 * k) / mag(x, 220.0);
    let saw = misc_render(Wave::Saw, 0.0, 57);
    let esaw = misc_render(Wave::ESaw, 0.0, 57);
    // ESAW: 2º e 3º harmônicos mais fortes que na serra (meio mais cheio)
    assert!(h(&esaw, 2.0) > h(&saw, 2.0) * 1.3, "{} {}", h(&esaw, 2.0), h(&saw, 2.0));
    assert!(h(&esaw, 3.0) > h(&saw, 3.0) * 1.3);
    // ESQUARE: só ímpares, 3º e 5º mais fortes que na quadrada
    let sq = misc_render(Wave::Pulse, 0.0, 57);
    let esq = misc_render(Wave::ESquare, 0.0, 57);
    assert!(h(&esq, 2.0) < 0.01);
    assert!(h(&esq, 3.0) > h(&sq, 3.0) * 1.3 && h(&esq, 5.0) > h(&sq, 5.0) * 1.3);
    // OSC CTRL no máximo: senoide (o 3º harmônico que sobra é da saturação final, igual na senoide)
    let sine = misc_render(Wave::Sine, 0.0, 57);
    for w in [Wave::ESaw, Wave::ESquare] {
        let x = misc_render(w, 1.0, 57);
        assert!(h(&x, 2.0) < 0.01 && (h(&x, 3.0) - h(&sine, 3.0)).abs() < 0.01, "{w:?} {} {}", h(&x, 2.0), h(&x, 3.0));
        // volume parecido com a serra
        let g = rms(&misc_render(w, 0.0, 57)) / rms(&saw);
        assert!((0.7..1.4).contains(&g), "{w:?} volume {g}");
    }
}

#[test]
fn misc_forms_do_not_alias() {
    for w in [Wave::ESaw, Wave::ESquare] {
        let mut s = KvSynth::new(SR);
        s.analog = 0.0;
        s.filter_on = false;
        s.wave = w;
        s.note_on(93, 100); // A6 1760 Hz
        let x = render(&mut s, 48_000);
        let seg = &x[4800..];
        let alias = mag(seg, 1760.0 * 6.0 + 600.0) + mag(seg, 1760.0 * 9.0 - 700.0);
        assert!(alias < mag(seg, 1760.0) * 0.02, "{w:?} {alias}");
    }
}

#[test]
fn saw_in_tune_and_no_aliasing() {
    let mut s = KvSynth::new(SR);
    s.analog = 0.0;
    s.filter_on = false;
    s.note_on(93, 100); // A6 1760 Hz
    let x = render(&mut s, 48_000);
    let seg = &x[4800..];
    assert!(mag(seg, 1760.0) > 0.02);
    // energia fora dos harmônicos (ex.: 1760*k ± 600 Hz) bem baixa
    let alias = mag(seg, 1760.0 * 6.0 + 600.0) + mag(seg, 1760.0 * 9.0 - 700.0);
    assert!(alias < mag(seg, 1760.0) * 0.02, "{alias}");
}

#[test]
fn every_wave_and_filter_is_finite() {
    let waves = [Wave::Saw, Wave::SuperSaw, Wave::Pulse, Wave::Triangle, Wave::Sine, Wave::ESaw, Wave::ESquare];
    let filters = [
        Filter::Lp12, Filter::Lp24, Filter::Ladder, Filter::BandPass, Filter::HighPass, Filter::Sem, Filter::Ir3109, Filter::Ms20,
        Filter::Cs80, Filter::Ssm, Filter::Cem, Filter::Diode, Filter::Arp, Filter::Digital,
    ];
    for w in waves {
        for f in filters {
            for res in [0.0, 1.0] {
                let mut s = KvSynth::new(SR);
                s.wave = w;
                s.filter = f;
                s.resonance = res;
                s.cutoff = 800.0;
                s.filter_env = 0.6;
                s.osc_ctrl = 0.7;
                s.unison = 3;
                s.lfo_dest = LfoDest::Cutoff;
                s.lfo_amount = 0.5;
                for n in [36u8, 48, 60, 64, 67, 72, 84, 96] {
                    s.note_on(n, 127);
                }
                let x = render(&mut s, 24_000);
                assert!(x.iter().all(|v| v.is_finite()), "{w:?} {f:?}");
                let p = x.iter().fold(0f32, |a, v| a.max(v.abs()));
                assert!(p < 4.0 && p > 1e-3, "{w:?} {f:?} {res}: {p}");
            }
        }
    }
}

#[test]
fn ladder_resonance_peaks_at_cutoff() {
    let mut s = KvSynth::new(SR);
    s.analog = 0.0;
    s.filter = Filter::Ladder;
    s.cutoff = 1000.0;
    s.resonance = 0.85;
    s.note_on(36, 127);
    let x = render(&mut s, 48_000);
    let seg = &x[9600..];
    // perto do corte (keytrack em C2: fc ~ 1000*sqrt(65/261) ~ 500 Hz) há pico
    let fc = 1000.0 * (65.4f32 / 261.6).sqrt() * 2f32.powf((1.0 - 0.7) * 0.6);
    let near = (0..8).map(|k| mag(seg, 65.4 * (fc / 65.4).round() + 65.4 * (k as f32 - 4.0))).fold(0f32, f32::max);
    let far = mag(seg, 65.4 * 20.0);
    assert!(near > far * 4.0, "{near} {far}");
}

#[test]
fn cada_placa_de_voz_tem_a_sua_diferenca() {
    let k: Vec<[f32; 4]> = (0..MAX_VOICES).map(cartao_da_voz).collect();
    for j in 0..4 {
        let col: Vec<f32> = k.iter().map(|x| x[j]).collect();
        assert!(col.iter().all(|x| (-1.0..=1.0).contains(x)), "{j}: {col:?}");
        assert!(col.iter().any(|&x| x > 0.2) && col.iter().any(|&x| x < -0.2), "{j}: {col:?}");
        let media = col.iter().sum::<f32>() / col.len() as f32;
        assert!(media.abs() < 0.4, "{j}: média {media}");
    }
    for a in 0..MAX_VOICES {
        for b in a + 1..MAX_VOICES {
            assert_ne!(k[a], k[b], "placas {a} e {b} iguais");
        }
    }
    // a mesma posição sempre dá a mesma placa
    assert_eq!(cartao_da_voz(5), cartao_da_voz(5));
}

/// FIDELIDADE MOOG (0.57.0): uma nota A3 220 Hz na escada, sem deriva, com o ajuste `f`
fn moog_nota(f: impl Fn(&mut KvSynth)) -> Vec<f32> {
    let mut s = KvSynth::new(SR);
    s.analog = 0.0;
    s.filter = Filter::Ladder;
    s.filter_env = 0.0;
    s.resonance = 0.0;
    f(&mut s);
    s.note_on(57, 100);
    render(&mut s, 24_000)[4800..].to_vec()
}

#[test]
fn fidelidade_moog_desligada_por_padrao() {
    let s = KvSynth::new(SR);
    assert_eq!((s.osc3_level, s.osc3_semis, s.osc3_cents, s.ladder_slope, s.overload), (0.0, 0.0, 0.0, 0, 0.0));
    assert!(s.osc3_wave == Osc2Wave::Saw);
}

#[test]
fn escada_de_18_12_e_6_db_deixa_passar_mais_agudos() {
    // serra com o corte em 500 Hz: o 8º harmônico (1760 Hz) cai menos quanto menor a inclinação
    let h8 = |sl: u8| {
        let x = moog_nota(|s| { s.cutoff = 500.0; s.ladder_slope = sl; });
        mag(&x, 1760.0) / mag(&x, 220.0)
    };
    let (d24, d18, d12, d6) = (h8(0), h8(1), h8(2), h8(3));
    assert!(d18 > d24 * 1.5 && d12 > d18 * 1.5 && d6 > d12 * 1.5, "{d24} {d18} {d12} {d6}");
    // e a nota não some nem estoura em nenhuma
    for sl in 0..4u8 {
        let r = rms(&moog_nota(|s| { s.cutoff = 500.0; s.ladder_slope = sl; }));
        assert!(r > 0.01 && r < 1.5, "inclinação {sl}: {r}");
    }
}

#[test]
fn overload_satura_antes_da_escada() {
    // senoide com o filtro aberto: o OVERLOAD acrescenta o 3º harmônico (660 Hz)
    let h3 = |ov: f32| {
        let x = moog_nota(|s| { s.wave = Wave::Sine; s.cutoff = 12_000.0; s.overload = ov; });
        mag(&x, 660.0) / mag(&x, 220.0)
    };
    let (limpo, forte) = (h3(0.0), h3(1.0));
    assert!(forte > limpo * 4.0 && forte > 0.02, "{limpo} {forte}");
    // forte e com ressonância alta, o laço continua estável
    let x = moog_nota(|s| { s.overload = 1.0; s.resonance = 1.0; s.cutoff = 800.0; });
    assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0));
}

#[test]
fn terceiro_oscilador_soma_na_afinacao_pedida() {
    // OSC 1 em senoide, OSC 3 em senoide uma quinta acima (330 Hz), filtro desligado
    let q = |lv: f32| {
        let x = moog_nota(|s| { s.filter_on = false; s.wave = Wave::Sine; s.osc3_level = lv; s.osc3_wave = Osc2Wave::Sine; s.osc3_semis = 7.0; });
        mag(&x, 220.0 * 2f32.powf(7.0 / 12.0)) / mag(&x, 220.0)
    };
    let (sem, com) = (q(0.0), q(1.0));
    assert!(sem < 0.01 && com > 0.3, "{sem} {com}");
    // nos outros motores não toca (o banco de osciladores é só do ANALOG)
    let wt = |lv: f32| moog_nota(|s| { s.engine = Engine::Wavetable; s.osc3_level = lv; });
    assert!(wt(0.0) == wt(1.0));
}

/// acorde de 4 notas, sem a deriva do ANALOG (para comparar só a TOLERÂNCIA)
fn acorde_tol(t: f32) -> (Vec<f32>, KvSynth) {
    let mut s = KvSynth::new(SR);
    s.analog = 0.0;
    s.tolerancia = t;
    s.attack = 0.05;
    s.filter_env = 0.5;
    for n in [48, 55, 60, 64] {
        s.note_on(n, 100);
    }
    (render(&mut s, 24_000), s)
}

#[test]
fn tolerancia_muda_cada_voz_um_pouco() {
    let (zero, s0) = acorde_tol(0.0);
    for v in &s0.voices[..4] {
        assert!(v.tol_oct == 0.0 && v.tol_env == 0.0 && v.desvio == 0.0 && v.pan == [1.0; 2]);
    }
    let (um, s1) = acorde_tol(1.0);
    for (i, v) in s1.voices[..4].iter().enumerate() {
        let k = cartao_da_voz(i);
        assert_eq!(v.tol_oct, k[1] * 0.12);
        assert_eq!(v.tol_env, k[2] * 0.12);
        assert_eq!(v.desvio, k[0] * 3.0);
        assert!(v.desvio.abs() <= 3.0 && v.tol_oct.abs() <= 0.12 && v.tol_env.abs() <= 0.12);
    }
    let dif: Vec<f32> = zero.iter().zip(&um).map(|(a, b)| a - b).collect();
    let (r0, r1, rd) = (rms(&zero), rms(&um), rms(&dif));
    assert!(rd > r0 * 0.01, "não mudou: {rd} de {r0}");
    // sutil: o volume do acorde fica no mesmo lugar (menos de 1 dB)
    assert!((20.0 * (r1 / r0).log10()).abs() < 1.0, "{r0} {r1}");
    // metade da tolerância muda menos que a tolerância toda
    let (meio, _) = acorde_tol(0.5);
    let dm: Vec<f32> = zero.iter().zip(&meio).map(|(a, b)| a - b).collect();
    assert!(rms(&dm) < rd, "{} {rd}", rms(&dm));
}

#[test]
fn a_mesma_voz_soa_sempre_igual_com_tolerancia() {
    // uma nota de cada vez cai sempre na mesma placa (a primeira livre): soa igual
    let mut s = KvSynth::new(SR);
    s.analog = 0.0;
    s.tolerancia = 1.0;
    s.release = 0.01;
    s.note_on(60, 100);
    let a = render(&mut s, 9600);
    s.note_off(60);
    render(&mut s, 24_000);
    assert_eq!(s.active_voices(), 0);
    s.note_on(60, 100);
    let b = render(&mut s, 9600);
    let d = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0f32, f32::max);
    assert!(d < 1e-3, "{d}");
}

#[test]
fn envelope_and_release() {
    let mut s = KvSynth::new(SR);
    s.attack = 0.5;
    s.release = 0.2;
    s.note_on(60, 100);
    let a = rms(&render(&mut s, 2400));
    render(&mut s, 24_000);
    let b = rms(&render(&mut s, 2400));
    assert!(b > a * 3.0, "{a} {b}");
    s.note_off(60);
    render(&mut s, 48_000);
    assert_eq!(s.active_voices(), 0);
}

#[test]
fn mono_glide_and_arp() {
    let mut s = KvSynth::new(SR);
    s.mono = true;
    s.glide = 0.2;
    s.note_on(60, 100);
    s.note_on(72, 100);
    render(&mut s, 4800);
    assert_eq!(s.active_voices(), 1);
    let mut s = KvSynth::new(SR);
    s.arp = Arp::Up;
    s.arp_bpm = 120.0;
    s.note_on(60, 100);
    s.note_on(64, 100);
    s.note_on(67, 100);
    render(&mut s, 48_000);
    assert!(s.active_voices() >= 1);
    s.note_off(60);
    s.note_off(64);
    s.note_off(67);
    render(&mut s, 48_000);
    assert_eq!(s.active_voices(), 0);
}

/// maior salto entre duas amostras seguidas
fn max_step(x: &[f32]) -> f32 {
    x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max)
}

#[test]
fn stolen_voice_fades_instead_of_clicking() {
    // POLIFONIA 2 com release longo: a 3ª nota rouba uma voz que ainda soa forte
    let mut s = KvSynth::new(SR);
    s.wave = Wave::Sine;
    s.filter_on = false;
    s.analog = 0.0;
    s.attack = 0.01;
    s.release = 3.0;
    s.max_voices = 2;
    s.note_on(60, 127);
    s.note_on(64, 127);
    let a = render(&mut s, 4800);
    s.note_on(67, 127);
    let b = render(&mut s, 4800);
    // senoide até ~400 Hz: o passo normal é pequeno; o roubo sem rampa saltaria a amplitude da voz
    let normal = max_step(&a[2400..]);
    let at_steal = max_step(&[&a[4790..], &b[..200]].concat());
    assert!(at_steal < normal * 2.0, "roubo de voz: salto {at_steal} (normal {normal})");
}

/// notas que estão soando agora (vozes ativas)
fn sounding(s: &KvSynth) -> Vec<u8> {
    let mut v: Vec<u8> = s.voices.iter().filter(|v| v.active).map(|v| v.note).collect();
    v.sort();
    v
}

#[test]
fn voice_stealing_prefers_quiet_released_and_keeps_the_bass() {
    let mut s = KvSynth::new(SR);
    s.wave = Wave::Sine;
    s.filter_on = false;
    s.analog = 0.0;
    s.release = 3.0;
    s.max_voices = 4;
    // 52 solta primeiro (fica mais baixa); 48, a mais antiga, solta depois
    s.note_on(48, 127);
    s.note_on(52, 127);
    s.note_on(55, 127);
    s.note_on(59, 127);
    render(&mut s, 2400);
    s.note_off(52);
    render(&mut s, 4800);
    s.note_off(48);
    render(&mut s, 480);
    assert_eq!(sounding(&s), vec![48, 52, 55, 59], "as soltas ainda soam");
    s.note_on(62, 127);
    assert_eq!(sounding(&s), vec![48, 55, 59, 62], "rouba a solta mais baixa, não a mais antiga");
    assert_eq!(s.steals, 1);
    assert_eq!(s.steals_held, 0);

    // todas seguras: cede a mais antiga, menos o baixo
    let mut s = KvSynth::new(SR);
    s.max_voices = 3;
    s.note_on(36, 127);
    s.note_on(60, 127);
    s.note_on(64, 127);
    render(&mut s, 480);
    s.note_on(67, 127);
    assert_eq!(sounding(&s), vec![36, 64, 67], "o baixo fica");
    assert_eq!(s.steals_held, 1);
    // com duas seguras, a mais antiga cede (mesmo sendo a grave)
    let mut s = KvSynth::new(SR);
    s.max_voices = 2;
    s.note_on(36, 127);
    s.note_on(60, 127);
    s.note_on(64, 127);
    assert_eq!(sounding(&s), vec![60, 64]);
}

#[test]
fn arp_does_not_allocate_per_step() {
    let mut s = KvSynth::new(SR);
    s.arp = Arp::UpDown;
    s.arp_range = 4.0;
    s.arp_bpm = 300.0;
    for n in 40..100 {
        s.note_on(n, 100);
    }
    render(&mut s, 4800);
    let (cn, cs) = (s.arp_notes.capacity(), s.arp_seq.capacity());
    render(&mut s, 48_000);
    // as listas de trabalho continuam as mesmas (nada foi realocado no caminho)
    assert_eq!((s.arp_notes.capacity(), s.arp_seq.capacity()), (cn, cs));
    assert!(cs >= 128 * ARP_MAX_RANGE);
}

fn clean(w: Wave) -> KvSynth {
    let mut s = KvSynth::new(SR);
    s.analog = 0.0;
    s.filter_on = false;
    s.wave = w;
    s
}

#[test]
fn unison_detune_fica_na_faixa_dos_originais() {
    for u in 1..=3u8 {
        let mut s = clean(Wave::Saw);
        s.unison = u;
        s.note_on(60, 100);
        render(&mut s, 16);
        let n = usize::from(u) + 1;
        let span = 1200.0 * ((1.0 + s.uni_det[n - 1]) / (1.0 + s.uni_det[0])).log2();
        assert!((span - UNI_DETUNE_DEFAULT).abs() < 0.05, "unison {u}: {span} cents");
    }
    // DETUNE ajustável
    let mut s = clean(Wave::Saw);
    s.unison = 1;
    s.uni_detune = 40.0;
    s.note_on(60, 100);
    render(&mut s, 16);
    let span = 1200.0 * ((1.0 + s.uni_det[1]) / (1.0 + s.uni_det[0])).log2();
    assert!((span - 40.0).abs() < 0.05, "{span}");
}

#[test]
fn envelope_proprio_do_filtro_fecha_com_o_volume_sustentado() {
    let mut s = clean(Wave::Saw);
    s.filter_on = true;
    s.filter = Filter::Lp24;
    s.cutoff = 200.0;
    s.filter_env = 0.8;
    s.fenv_own = true;
    s.fenv_decay = 0.15;
    s.fenv_sustain = 0.0;
    s.note_on(48, 100);
    let x = render(&mut s, 48_000);
    let (early, late) = (&x[480..4800], &x[38_400..]);
    let bright = |y: &[f32]| mag(y, 130.8 * 12.0) / mag(y, 130.8).max(1e-9);
    assert!(bright(early) > 4.0 * bright(late), "{} {}", bright(early), bright(late));
    // o volume continua (sustain do volume = 1)
    assert!(rms(late) > 0.3 * rms(early));
    // invertido: o filtro começa fechado e abre
    s.fenv_invert = true;
    s.cutoff = 4000.0;
    s.all_notes_off();
    render(&mut s, 24_000);
    s.note_on(48, 100);
    let x = render(&mut s, 48_000);
    assert!(bright(&x[480..4800]) < bright(&x[38_400..]));
}

#[test]
fn anel_do_cs80_cria_bandas_laterais() {
    let mut s = clean(Wave::Sine);
    s.ring_depth = 1.0;
    s.ring_speed = 100.0;
    s.note_on(69, 100);
    let x = render(&mut s, 48_000);
    let seg = &x[4800..];
    assert!(mag(seg, 340.0) > 4.0 * mag(seg, 440.0), "{} {}", mag(seg, 340.0), mag(seg, 440.0));
    assert!(mag(seg, 540.0) > 4.0 * mag(seg, 440.0));
}

#[test]
fn acento_do_303_sobe_volume_e_abre_o_filtro() {
    let run = |vel: u8| {
        let mut s = clean(Wave::Saw);
        s.filter_on = true;
        s.filter = Filter::Diode;
        s.cutoff = 300.0;
        s.vel_amp = 0.0;
        s.vel_filter = 0.0;
        s.accent = 1.0;
        s.note_on(36, vel);
        let x = render(&mut s, 4800);
        rms(&x[240..])
    };
    assert!(run(127) > 1.3 * run(80), "{} {}", run(127), run(80));
}

#[test]
fn forca_da_nota_desligada_nao_muda_o_volume() {
    let run = |vel: u8, va: f32| {
        let mut s = clean(Wave::Saw);
        s.vel_amp = va;
        s.note_on(60, vel);
        rms(&render(&mut s, 9600)[2400..])
    };
    assert!((run(127, 0.0) - run(30, 0.0)).abs() < 1e-3);
    assert!(run(127, 0.65) > 1.5 * run(30, 0.65));
}

#[test]
fn duo_toca_as_duas_notas_e_prioridade_grave() {
    let mut s = clean(Wave::Sine);
    s.mono = true;
    s.duo = true;
    s.note_on(57, 100); // 220
    s.note_on(69, 100); // 440
    let x = render(&mut s, 24_000);
    let seg = &x[4800..];
    assert_eq!(s.active_voices(), 1);
    assert!(mag(seg, 220.0) > 0.05 && mag(seg, 440.0) > 0.05, "{} {}", mag(seg, 220.0), mag(seg, 440.0));
    // prioridade grave: a nota mais aguda depois não toma o lugar
    let mut s = clean(Wave::Sine);
    s.mono = true;
    s.priority = Priority::Low;
    s.note_on(57, 100);
    s.note_on(69, 100);
    let x = render(&mut s, 24_000);
    let seg = &x[4800..];
    assert!(mag(seg, 220.0) > 10.0 * mag(seg, 440.0));
    // soltar a grave passa para a aguda
    s.note_off(57);
    let x = render(&mut s, 24_000);
    assert!(mag(&x[4800..], 440.0) > 10.0 * mag(&x[4800..], 220.0));
}

#[test]
fn slide_so_entre_notas_ligadas() {
    let mut s = clean(Wave::Sine);
    s.mono = true;
    s.legato = true;
    s.glide = 0.3;
    s.glide_legato_only = true;
    s.note_on(57, 100);
    render(&mut s, 4800);
    s.note_off(57);
    render(&mut s, 2400);
    // nota separada: começa já afinada (sem glide a partir da voz solta)
    s.note_on(69, 100);
    let x = render(&mut s, 4800);
    assert!(mag(&x[..2400], 440.0) > 4.0 * mag(&x[..2400], 220.0));
}

#[test]
fn extras_dos_classicos_sao_finitos() {
    for w2 in [Osc2Wave::Saw, Osc2Wave::Pulse, Osc2Wave::Triangle, Osc2Wave::Sine, Osc2Wave::Ring] {
        let mut s = KvSynth::new(SR);
        s.osc2_level = 0.8;
        s.osc2_wave = w2;
        s.osc2_semis = 7.0;
        s.sub_level = 0.5;
        s.noise_level = 0.3;
        s.hp_cutoff = 300.0;
        s.hp_res = 0.5;
        s.drive = 1.0;
        s.env_ctrl = 0.8;
        s.ring_depth = 0.5;
        s.ring_env = 0.5;
        s.fine_cents = 20.0;
        s.note_on(60, 100);
        s.note_on(64, 127);
        let x = render(&mut s, 9600);
        assert!(x.iter().all(|v| v.is_finite() && v.abs() < 8.0));
        assert!(rms(&x) > 0.01);
    }
}

#[test]
fn arpejo_segue_o_tempo() {
    // 1/16 no TEMPO 120 = 8 passos por segundo, mesmo com o RATE em 30
    let mut s = KvSynth::new(SR);
    s.arp = Arp::Up;
    s.arp_bpm = 30.0;
    s.arp_sync = 4;
    s.tempo = 120.0;
    s.note_on(60, 100);
    s.note_on(64, 100);
    let mut starts = 0;
    let mut last = 0u64;
    for _ in 0..SR as usize {
        s.render_frame();
        if s.clock != last {
            starts += 1;
            last = s.clock;
        }
    }
    assert!((7..=9).contains(&starts), "{starts}");
    // TEMPO 60: metade
    s.tempo = 60.0;
    starts = 0;
    for _ in 0..SR as usize {
        s.render_frame();
        if s.clock != last {
            starts += 1;
            last = s.clock;
        }
    }
    assert!((3..=5).contains(&starts), "{starts}");
}

#[test]
fn passa_altas_tira_o_grave() {
    let run = |hp: f32| {
        let mut s = clean(Wave::Saw);
        s.hp_cutoff = hp;
        s.note_on(36, 100);
        mag(&render(&mut s, 24_000)[4800..], 65.4)
    };
    assert!(run(1000.0) < 0.1 * run(10.0));
}

// ---------------- SOBREAMOSTRAGEM (P0) ----------------

/// energia fora dos harmônicos de f0 em dB (janela de Hann, 16384 pontos do fim)
fn fora_dos_harmonicos(x: &[f32], f0: f32) -> f32 {
    let n = 16384;
    let off = x.len() - n;
    let mut re: Vec<f32> = (0..n).map(|i| x[off + i] * (0.5 - 0.5 * (TAU * i as f32 / n as f32).cos())).collect();
    let mut im = vec![0f32; n];
    crate::synth_engines::fft(&mut re, &mut im, false);
    let bin = SR / n as f32;
    let (mut h, mut a) = (0f64, 0f64);
    for k in 2..n / 2 {
        let f = k as f32 * bin;
        let p = (re[k] * re[k] + im[k] * im[k]) as f64;
        let m = (f / f0).round();
        if m >= 1.0 && (f - m * f0).abs() <= 4.0 * bin {
            h += p;
        } else {
            a += p;
        }
    }
    (10.0 * (a / (h + a)).log10()) as f32
}

fn nota_aguda(os: u8, drive: f32) -> Vec<f32> {
    let mut s = KvSynth::new(SR);
    s.filter_on = false;
    s.analog = 0.0;
    s.wave = Wave::Saw;
    s.drive = drive;
    s.oversample = os;
    s.note_on(93, 120);
    render(&mut s, 40_000)
}

#[test]
fn sobreamostragem_tira_serrilhado_do_agudo() {
    let f0 = 1760.0;
    let d = fora_dos_harmonicos(&nota_aguda(0, 1.0), f0);
    let e = fora_dos_harmonicos(&nota_aguda(1, 1.0), f0);
    let m = fora_dos_harmonicos(&nota_aguda(2, 1.0), f0);
    assert!(e < d - 10.0, "econômica {e:.1} dB x desligada {d:.1} dB");
    // (desde a 0.26.0 a desligada também ficou melhor, com o polyBLEP de 4 pontos: a diferença
    // caiu de uns 23 para uns 20 dB; o que importa é a máxima continuar abaixo de -38 dB)
    assert!(m < d - 15.0 && m < -38.0, "máxima {m:.1} dB x desligada {d:.1} dB");
}

#[test]
fn sobreamostragem_nao_muda_o_volume() {
    // nota média, sem DRIVE e com DRIVE: o nível fica igual a menos de 0,3 dB
    for drive in [0.0, 0.7] {
        let lvl = |os: u8| {
            let mut s = KvSynth::new(SR);
            s.analog = 0.0;
            s.drive = drive;
            s.oversample = os;
            s.note_on(57, 100);
            rms(&render(&mut s, 24_000)[4000..])
        };
        let base = lvl(0);
        for os in [1, 2] {
            let db = 20.0 * (lvl(os) / base).log10();
            assert!(db.abs() < 0.3, "drive {drive}, nível {os}: {db:.2} dB");
        }
    }
}

#[test]
fn sobreamostragem_motores_fm_e_pd_finitos_e_no_tom() {
    for eng in [Engine::Fm, Engine::Fm4, Engine::PhaseDist, Engine::RingAm, Engine::Ipd, Engine::Dco, Engine::La, Engine::Ensemble, Engine::VcoSub] {
        for os in [0u8, 1, 2] {
            let mut s = KvSynth::new(SR);
            s.engine = eng;
            s.osc_ctrl = 0.4;
            s.oversample = os;
            s.note_on(69, 110);
            let x = render(&mut s, 24_000);
            assert!(x.iter().all(|v| v.is_finite()), "{eng:?} nível {os}");
            assert!(rms(&x[4000..]) > 1e-3, "{eng:?} nível {os}: mudo");
        }
    }
}

#[test]
fn trocar_a_sobreamostragem_tocando_nao_estala() {
    let mut s = KvSynth::new(SR);
    s.analog = 0.0;
    s.drive = 0.5;
    s.note_on(45, 100);
    let mut x = render(&mut s, 12_000);
    let antes = max_step(&x[6000..]);
    for os in [1u8, 2, 0, 2, 1, 0] {
        s.oversample = os;
        x = render(&mut s, 4_000);
        // o atraso dos filtros muda: a 1ª amostra pode pular, mas não mais que um ciclo normal
        assert!(max_step(&x) < antes * 4.0 + 0.05, "nível {os}: salto {} (normal {antes})", max_step(&x));
    }
}

/// Toca o desenho e devolve cada nota: (passo em que entrou, nota, força 0..127, duração em passos).
fn toca_desenho(passos: &[(f32, f32)], teclas: &[u8], n: f32, muda: impl Fn(&mut KvSynth)) -> Vec<(f32, u8, u8, f32)> {
    let mut s = KvSynth::new(48000.0);
    s.arp = Arp::Up;
    s.arp_bpm = 120.0; // 0,25 s por passo
    s.arp_fm = true; // as notas saem na fila, em vez de nas vozes
    s.arp_plen = passos.len() as u8;
    s.set_arp_pattern(ARP_DESENHO);
    for (i, &(a, b)) in passos.iter().enumerate() {
        s.arp_desenho[i].set_notas(a);
        s.arp_desenho[i].set_forma(b);
    }
    muda(&mut s);
    for &t in teclas {
        s.note_on(t, 127);
    }
    let mut r: Vec<(f32, u8, u8, f32)> = Vec::new();
    for i in 0..(n * 12000.0) as usize {
        s.arp_anda();
        let t = i as f32 / 12000.0;
        for e in s.arp_ev.drain(..) {
            match e {
                ArpEv::On(k, v) => r.push((t, k, v, -1.0)),
                ArpEv::Off(k) => {
                    let x = r.iter_mut().rev().find(|x| x.1 == k && x.3 < 0.0).expect("soltou nota que não soava");
                    x.3 = t - x.0;
                }
                // 200 = deslize; no lugar da força, 100 + os semitons
                ArpEv::Desliza(semis, _) => r.push((t, 200, (100.0 + semis) as u8, 0.0)),
                ArpEv::Solta => panic!("o desenho solta nota por nota"),
            }
        }
    }
    r
}

#[test]
fn desenho_guarda_cada_ajuste_no_numero() {
    let mut p = ArpPasso::vazio();
    assert_eq!(p, ArpPasso { linhas: 0, volume: 0.8, repete: 1, baixo: 0, dura: 0.8, altura: 0, chance: 1.0, ordem: false, pan: 0.5, brilho: 0.0, desliza: false, atraso: 0.0, condicao: 0 });
    for (l, v, r, b) in [(0x3FF, 100, 4, 31), (1, 0, 1, 0), (0x201, 57, 3, 17)] {
        let x = ArpPasso::notas(l, v, r, b);
        assert!(x <= ARP_NOTAS_MAX && x as u32 as f32 == x);
        p.set_notas(x);
        assert_eq!((u32::from(p.linhas), (p.volume * 100.0).round() as u32, u32::from(p.repete), u32::from(p.baixo)), (l, v, r, b));
    }
    for (d, a, c) in [(640, 24, 100), (1, -24, 0), (30, 7, 45)] {
        let x = ArpPasso::forma(d, a, c);
        assert!(x <= ARP_FORMA_MAX);
        p.set_forma(x);
        assert_eq!(((p.dura * 20.0).round() as u32, i32::from(p.altura), (p.chance * 100.0).round() as u32), (d, a, c));
    }
}

#[test]
fn desenho_toca_linhas_volume_duracao_altura_e_repetir() {
    let n = ArpPasso::notas;
    let f = ArpPasso::forma;
    let r = toca_desenho(
        &[
            (n(1 << 8 | 1, 100, 1, 3), f(10, 0, 100)), // BAIXO por 3 passos e a nota 1 por meio
            (n(1 << 3, 50, 1, 0), f(20, 0, 100)),      // nota 4 = a 1 uma oitava acima
            (n(0, 80, 1, 0), f(16, 0, 100)),           // pausa
            (n(1 << 9, 100, 2, 0), f(16, 12, 100)),    // acorde 2x, uma oitava acima
        ],
        &[64, 60, 67],
        3.99,
        |_| {},
    );
    let quer: [(f32, u8, u8, f32); 9] = [
        (0.0, 60, 127, 0.5),
        (0.0, 48, 127, 3.0),
        (1.0, 72, 64, 1.0),
        (3.0, 72, 127, 0.4),
        (3.0, 76, 127, 0.4),
        (3.0, 79, 127, 0.4),
        (3.5, 72, 127, 0.4),
        (3.5, 76, 127, 0.4),
        (3.5, 79, 127, 0.4),
    ];
    assert_eq!(r.len(), quer.len(), "{r:?}");
    for (a, b) in r.iter().zip(quer) {
        assert!((a.0 - b.0).abs() < 1e-2 && a.1 == b.1 && a.2 == b.2 && (a.3 - b.3).abs() < 1e-2, "{a:?} {b:?}");
    }
}

#[test]
fn desenho_ordem_oitavas_16_passos_e_chance() {
    let n = ArpPasso::notas;
    let f = ArpPasso::forma;
    // DOWN conta da aguda para a grave; passando da última, uma oitava abaixo
    let p: Vec<_> = (0..4).map(|i| (n(1 << i, 100, 1, 0), f(10, 0, 100))).collect();
    let notas = |r: Vec<(f32, u8, u8, f32)>| r.iter().map(|x| x.1).collect::<Vec<_>>();
    assert_eq!(notas(toca_desenho(&p, &[60, 64, 67], 3.9, |s| s.arp = Arp::Down)), [67, 64, 60, 55]);
    // OITAVAS 2: a segunda volta sobe
    assert_eq!(notas(toca_desenho(&p[..2], &[60, 64], 5.9, |s| s.arp_range = 2.0)), [60, 64, 72, 76, 60, 64]);
    // 16 passos, só o último toca
    let mut q = vec![(n(0, 80, 1, 0), f(16, 0, 100)); 16];
    q[15] = p[0];
    let r = toca_desenho(&q, &[60], 31.9, |_| {});
    assert!(r.len() == 2 && (r[0].0 - 15.0).abs() < 0.02 && (r[1].0 - 31.0).abs() < 0.02, "{r:?}");
    // CHANCE de 30 % toca perto disso, e 0 % nunca toca
    let r = toca_desenho(&[(n(1, 100, 4, 0), f(10, 0, 30))], &[60], 399.9, |_| {}).len() / 4;
    assert!((80..160).contains(&r), "{r} de 400");
    assert!(toca_desenho(&[(n(1, 100, 1, 0), f(10, 0, 0))], &[60], 50.0, |_| {}).is_empty());
}

#[test]
fn desenho_ordem_do_nord() {
    // um passo só, com a linha ORDEM: anda pela direção, pelo ZIGZAG e pelas OITAVAS
    let toca = |modo: Arp, zig: bool, oit: f32, dir: u8, n: f32| {
        let r = toca_desenho(&[(ArpPasso::notas(0, 100, 1, 0), ArpPasso::forma(10, 0, 100))], &[64, 60, 67], n - 0.1, |s| {
            s.arp = modo;
            s.arp_zigzag = zig;
            s.arp_range = oit;
            s.arp_poly_dir = dir;
            s.arp_desenho[0].set_extra(ArpPasso::extra(true, 50));
        });
        r.iter().map(|x| x.1).collect::<Vec<_>>()
    };
    assert_eq!(toca(Arp::Up, false, 1.0, 0, 4.0), [60, 64, 67, 60]);
    assert_eq!(toca(Arp::Down, false, 1.0, 0, 4.0), [67, 64, 60, 67]);
    assert_eq!(toca(Arp::UpDown, false, 1.0, 0, 6.0), [60, 64, 67, 64, 60, 64]);
    // sobe dois, volta um
    assert_eq!(toca(Arp::Up, true, 2.0, 0, 6.0), [60, 67, 64, 72, 67, 76]);
    // uma oitava e uma quinta: na de cima só entram as notas até a quinta
    assert_eq!(toca(Arp::Up, false, 1.0 + 5.0 / 12.0, 0, 6.0), [60, 64, 67, 72, 76, 60]);
    // POLY: as inversões, subindo e descendo
    assert_eq!(toca(Arp::Poly, false, 2.0, 0, 3.0), [60, 64, 67, 64, 67, 72, 67, 72, 76]);
    assert_eq!(toca(Arp::Poly, false, 2.0, 1, 2.0), [72, 76, 79, 67, 72, 76]);
    assert_eq!(toca(Arp::Poly, false, 1.0, 0, 2.0), [60, 64, 67, 60, 64, 67]);
}

/// posição do ajuste em ARP_MAIS_PARAMS
fn mais(nome: &str) -> usize {
    ARP_MAIS_PARAMS.iter().position(|q| q.0 == nome).unwrap()
}

/// Um passo com a linha ORDEM, com os ajustes gerais pedidos: (hora, nota, força).
fn toca_mais(modo: Arp, teclas: &[u8], n: f32, ajustes: &[(&str, f32)]) -> Vec<(f32, u8, u8)> {
    let p: Vec<_> = (0..4).map(|_| (ArpPasso::notas(0, 100, 1, 0), ArpPasso::forma(10, 0, 100))).collect();
    toca_desenho(&p, teclas, n - 0.05, |s| {
        s.arp = modo;
        s.arp_desenho.iter_mut().for_each(|p| p.set_extra(ArpPasso::extra(true, 50)));
        ajustes.iter().for_each(|&(k, v)| s.set_arp_mais(mais(k), v));
    })
    .iter()
    .map(|x| (x.0, x.1, x.2))
    .collect()
}

#[test]
fn arpejo_ordens_e_ajustes_gerais() {
    let n = |r: Vec<(f32, u8, u8)>| r.iter().map(|x| x.1).collect::<Vec<_>>();
    let t = |r: &[(f32, u8, u8)]| r.iter().map(|x| (x.0 * 100.0).round() / 100.0).collect::<Vec<_>>();
    let ac = [64u8, 60, 67];
    assert_eq!(n(toca_mais(Arp::Tocada, &ac, 4.0, &[])), [64, 60, 67, 64]);
    assert_eq!(n(toca_mais(Arp::DeFora, &ac, 4.0, &[])), [60, 67, 64, 60]);
    assert_eq!(n(toca_mais(Arp::Duas, &ac, 5.0, &[])), [60, 60, 64, 64, 67]);
    assert_eq!(n(toca_mais(Arp::Up, &ac, 4.0, &[("ArpOffset", 1.0)])), [64, 67, 60, 64]);
    // SOBE A CADA VOLTA: a volta tem 4 passos
    assert_eq!(n(toca_mais(Arp::Up, &[60], 13.0, &[("ArpShift", 5.0), ("ArpShiftTimes", 3.0)])), [60, 60, 60, 60, 65, 65, 65, 65, 70, 70, 70, 70, 60]);
    // duas voltas e para
    assert_eq!(toca_mais(Arp::Up, &ac, 20.0, &[("ArpRepeats", 2.0)]).len(), 8);
    // escala de dó maior e acorde por tecla
    assert_eq!(n(toca_mais(Arp::Up, &[61, 66], 2.0, &[("ArpScale", 1.0)])), [60, 65]);
    assert_eq!(n(toca_mais(Arp::Up, &[60], 4.0, &[("ArpChord", 4.0)])), [60, 63, 67, 60]);
    // suingue: o segundo de cada par atrasa, o par inteiro não
    assert_eq!(t(&toca_mais(Arp::Up, &ac, 5.0, &[("ArpSwing", 0.5)])), [0.0, 1.25, 2.0, 3.25, 4.0]);
    // força: só o volume do passo
    let mut r = toca_desenho(&[(ArpPasso::notas(1, 50, 4, 0), ArpPasso::forma(10, 0, 100))], &[60], 0.9, |s| s.set_arp_mais(mais("ArpRepeatFade"), -1.0));
    assert_eq!(r.drain(..).map(|x| x.2).collect::<Vec<_>>(), [64, 48, 32, 16]);
    // ESPALHAR: da grave para a aguda e ao contrário
    for (x, quer) in [(1.0, [60, 64, 67]), (-1.0, [67, 64, 60])] {
        let r = toca_desenho(&[(ArpPasso::notas(1 << ARP_L_ACORDE, 100, 1, 0), ArpPasso::forma(4, 0, 100))], &ac, 0.95, |s| s.set_arp_mais(mais("ArpStrum"), x));
        assert_eq!(r.iter().map(|x| x.1).collect::<Vec<_>>(), quer);
        assert!((r[1].0 - 0.25).abs() < 0.01 && (r[2].0 - 0.5).abs() < 0.01 && r.iter().all(|x| (x.3 - 0.2).abs() < 0.01), "{r:?}");
    }
    // HUMANO mexe na hora e na força; VARIAR toca só notas do acorde
    let r = toca_mais(Arp::Up, &ac, 40.0, &[("ArpHuman", 1.0), ("ArpVary", 1.0)]);
    assert!(r.len() == 40 && r.iter().any(|x| x.0.fract() > 0.05) && r.iter().any(|x| x.2 < 110) && r.iter().all(|x| ac.contains(&x.1)), "{r:?}");
    assert!((20..70).contains(&toca_mais(Arp::Up, &ac, 100.0, &[("ArpChance", 0.45)]).len()));
    // os ritmos prontos também passam a usar os ajustes
    let r = toca_desenho(&[], &ac, 3.95, |s| {
        s.arp_plen = 16;
        s.set_arp_pattern(2); // CONTRA: pausa, nota
        s.set_arp_mais(mais("ArpSwing"), 1.0);
    });
    assert_eq!(r.iter().map(|x| ((x.0 * 100.0).round() / 100.0, x.1)).collect::<Vec<_>>(), [(1.5, 60), (3.5, 64)]);
}

#[test]
fn arpejo_passo_com_deslize_atraso_condicao_e_faixas() {
    let f = |d| ArpPasso::forma(d, 0, 100);
    let n = |l: u32, v: u32| ArpPasso::notas(l, v, 1, 0);
    for (b, d, a, c) in [(-64, true, 15, 7), (63, false, 0, 0), (-1, true, 3, 2)] {
        let x = ArpPasso::extra(true, 100) + ArpPasso::extra2(b, d, a, c);
        assert!(x <= ARP_EXTRA_MAX);
        let mut p = ArpPasso::vazio();
        p.set_extra(x);
        assert_eq!((p.ordem, p.pan, p.brilho, p.desliza, p.atraso, u32::from(p.condicao)), (true, 1.0, b as f32 / 16.0, d, a as f32 / 32.0, c));
    }
    // o passo 2 entra meio quarto atrasado e escorrega do dó; o 3 só toca na 2ª volta de cada duas
    let r = toca_desenho(&[(n(1, 100), f(10)), (n(2, 100), f(10)), (n(4, 100), f(10))], &[60, 64, 67], 5.9, |s| {
        s.arp_desenho[1].set_extra(ArpPasso::extra2(0, true, 8, 0));
        s.arp_desenho[2].set_extra(ArpPasso::extra2(0, false, 0, 2));
    });
    assert_eq!(r.iter().map(|x| ((x.0 * 100.0).round() / 100.0, x.1)).collect::<Vec<_>>(), [(0.0, 60), (1.25, 64), (1.25, 200), (3.0, 60), (4.25, 64), (4.25, 200), (5.0, 67)]);
    assert_eq!(r[2].2, 96, "desliza de -4 semitons");
    // faixa VOLUME com 3 passos num desenho de 2: os volumes giram
    let r = toca_desenho(&[(n(1, 100), f(10)), (n(1, 50), f(10)), (n(1, 25), f(10))], &[60], 5.9, |s| {
        s.arp_plen = 2;
        s.set_arp_mais(mais("ArpLenVol"), 3.0);
    });
    assert_eq!(r.iter().map(|x| x.2).collect::<Vec<_>>(), [127, 64, 32, 127, 64, 32]);
    // por onde anda: ré, vai e volta, e do passo 2 em diante; 32 passos
    let anda = |dir: f32, ini: f32, plen: u8, t: f32| {
        let p: Vec<_> = (0..32).map(|i| (n(1, 100), ArpPasso::forma(10, i % 24, 100))).collect();
        toca_desenho(&p, &[60], t - 0.1, |s| {
            s.arp_plen = plen;
            s.set_arp_mais(mais("ArpPlayDir"), dir);
            s.set_arp_mais(mais("ArpStart"), ini);
        })
        .iter()
        .map(|x| x.1 - 60)
        .collect::<Vec<_>>()
    };
    assert_eq!(anda(1.0, 0.0, 4, 5.0), [3, 2, 1, 0, 3]);
    assert_eq!(anda(2.0, 0.0, 4, 8.0), [0, 1, 2, 3, 2, 1, 0, 1]);
    assert_eq!(anda(0.0, 2.0, 3, 5.0), [2, 3, 4, 2, 3]);
    assert_eq!(anda(0.0, 0.0, 32, 33.0)[22..], [22, 23, 0, 1, 2, 3, 4, 5, 6, 7, 0]);
    assert!(anda(4.0, 0.0, 8, 50.0).windows(2).all(|w| w[0].abs_diff(w[1]) == 1), "passeia de um em um");
}

#[test]
fn arpejo_vagas_gatilho_relogio_e_hold() {
    let novo = || {
        let mut s = KvSynth::new(48000.0);
        s.arp = Arp::Up;
        s.arp_bpm = 120.0; // 12000 amostras por passo
        s.arp_fm = true;
        s.arp_plen = 4;
        s.set_arp_pattern(ARP_DESENHO);
        s.arp_desenho.iter_mut().for_each(|p| {
            p.set_notas(ArpPasso::notas(1, 100, 1, 0));
            p.set_forma(ArpPasso::forma(10, 0, 100));
        });
        s
    };
    let anda = |s: &mut KvSynth, passos: f32| {
        let mut r = Vec::new();
        for i in 0..(passos * 12000.0) as usize {
            s.arp_anda();
            r.extend(s.arp_ev.drain(..).filter_map(|e| if let ArpEv::On(n, _) = e { Some(((i as f32 / 1200.0).round() / 10.0, n)) } else { None }));
        }
        r
    };
    // VAGA nova no meio da volta: o desenho antigo toca até o fim dela (troca 3) ou até o passo (1)
    for (troca, quer) in [(3.0, [60, 60, 72, 72]), (1.0, [72, 72, 72, 72])] {
        let mut s = novo();
        s.set_arp_mais(mais("ArpLaunch"), troca);
        s.note_on(60, 100);
        anda(&mut s, 1.5);
        s.set_arp_mais(mais("ArpSlot"), 1.0);
        s.arp_desenho.iter_mut().for_each(|p| p.set_forma(ArpPasso::forma(10, 12, 100)));
        assert_eq!(anda(&mut s, 4.0).iter().map(|x| x.1).collect::<Vec<_>>(), quer, "troca {troca}");
    }
    // CADA TECLA recomeça; as teclas do mesmo acorde não
    let mut s = novo();
    s.set_arp_mais(mais("ArpTrigger"), 1.0);
    s.note_on(60, 100);
    s.note_on(64, 100);
    assert_eq!(anda(&mut s, 1.5), [(0.0, 60), (1.0, 60)]);
    s.note_on(67, 100);
    assert_eq!(anda(&mut s, 1.5), [(0.0, 60), (1.0, 60)]);
    // RELÓGIO: a nota espera a batida, também com suingue
    for (sw, quer) in [(0.0, [(0.7, 60), (1.7, 60), (2.7, 60)]), (1.0, [(1.2, 60), (1.7, 60), (3.2, 60)])] {
        let mut s = novo();
        s.set_arp_mais(mais("ArpTrigger"), 2.0);
        s.set_arp_mais(mais("ArpSwing"), sw);
        anda(&mut s, 2.3);
        s.note_on(60, 100);
        assert_eq!(anda(&mut s, 3.5), quer, "suingue {sw}");
    }
    // HOLD que soma: teclas novas entram, a repetida sai; FORA DO HOLD solta normal
    let mut s = novo();
    s.set_arp_hold(true);
    s.set_arp_mais(mais("ArpHoldAdd"), 1.0);
    for k in [60, 64, 60] {
        s.note_on(k, 100);
        s.note_off(k);
    }
    assert_eq!(s.held.iter().map(|x| x.0).collect::<Vec<_>>(), [64]);
    s.set_arp_mais(mais("ArpHoldOff"), 1.0);
    assert!(s.held.is_empty());
    s.note_on(60, 100);
    s.note_off(60);
    assert!(s.held.is_empty());
}

#[test]
fn arpejo_brilho_e_deslize_nas_vozes() {
    let mut s = KvSynth::new(48000.0);
    s.arp = Arp::Up;
    s.arp_bpm = 120.0;
    s.arp_plen = 2;
    s.set_arp_pattern(ARP_DESENHO);
    for (i, e) in [ArpPasso::extra(true, 50), ArpPasso::extra(true, 50) + ArpPasso::extra2(32, true, 0, 0)].into_iter().enumerate() {
        s.arp_desenho[i].set_notas(ArpPasso::notas(0, 100, 1, 0));
        s.arp_desenho[i].set_extra(e);
    }
    s.note_on(48, 100);
    s.note_on(60, 100);
    (0..12_010).for_each(|_| {
        s.render_frame();
    });
    let v = s.voices.iter().find(|v| v.active && v.note == 60).unwrap();
    assert!(v.arp_cut == 2.0 && v.freq < 135.0, "{} {}", v.arp_cut, v.freq);
    (0..11_000).for_each(|_| {
        s.render_frame();
    });
    assert!((s.voices.iter().find(|v| v.active && v.note == 60).unwrap().freq - 261.6).abs() < 3.0);
    assert!(s.arp_nas_vozes());
}

#[test]
fn desenho_gate_segura_a_nota_e_corta_o_volume() {
    let mut s = KvSynth::new(48000.0);
    s.analog = 0.0;
    s.arp = Arp::Gate;
    s.arp_bpm = 120.0; // 12000 amostras por passo
    s.arp_plen = 4;
    s.set_arp_dureza(1.0);
    s.set_arp_pattern(ARP_DESENHO);
    for (i, (l, d, pan)) in [(1 << 9, 10, 50), (0, 16, 50), (1 << 9, 20, 0), (1 << 9, 20, 100)].into_iter().enumerate() {
        s.arp_desenho[i].set_notas(ArpPasso::notas(l, 100, 1, 0));
        s.arp_desenho[i].set_forma(ArpPasso::forma(d, 0, 100));
        s.arp_desenho[i].set_extra(ArpPasso::extra(false, pan));
    }
    s.note_on(57, 110);
    s.note_on(64, 110);
    let mut x = Vec::new();
    for _ in 0..48000 {
        x.push(s.render_frame());
    }
    let pico = |a: usize, b: usize, c: usize| x[a..b].iter().fold(0f32, |m, v| m.max(v[c].abs()));
    assert!(pico(1000, 5000, 0) > 0.02 && pico(1000, 5000, 1) > 0.02, "passo aberto");
    assert!(pico(7500, 23900, 0) < 1e-3, "meio passo e pausa: {}", pico(7500, 23900, 0));
    assert!(pico(25000, 35000, 0) > 0.02 && pico(25000, 35000, 1) < 1e-3, "esquerda");
    assert!(pico(37000, 47000, 1) > 0.02 && pico(37000, 47000, 0) < 1e-3, "direita");
    assert_eq!(s.voices.iter().filter(|v| v.gate).count(), 2, "o GATE não toca de novo");
    s.note_off(57);
    s.render_frame();
    assert_eq!(s.voices.iter().filter(|v| v.gate).count(), 1);
    s.note_off(64);
    s.arp = Arp::Off;
    for _ in 0..4000 {
        s.render_frame();
    }
    assert!(s.arp_lr == [1.0; 2] && s.voices.iter().all(|v| !v.gate));
}

/// Soltar as teclas, sair do desenho ou desligar o arpejo nunca deixa nota presa.
#[test]
fn desenho_nao_prende_nota() {
    for jeito in 0..4 {
        let mut s = KvSynth::new(48000.0);
        s.release = 0.01;
        s.arp = Arp::Up;
        s.arp_bpm = 240.0;
        s.arp_plen = 4;
        s.set_arp_pattern(ARP_DESENHO);
        for p in s.arp_desenho.iter_mut() {
            p.set_notas(ArpPasso::notas(0x3FF, 100, 3, 31));
            p.set_forma(ArpPasso::forma(640, 0, 100));
            p.set_extra(ArpPasso::extra(true, 50) + ArpPasso::extra2(20, true, 5, 0));
        }
        s.set_arp_mais(mais("ArpStrum"), 1.0);
        s.set_arp_mais(mais("ArpChord"), 9.0);
        for k in [48, 52, 55, 60, 64, 67, 71, 74, 77, 81] {
            s.note_on(k, 100);
        }
        let mut pico = 0.0f32;
        for _ in 0..20000 {
            pico = pico.max(s.render_frame()[0].abs());
        }
        assert!(pico > 0.01, "mudo");
        match jeito {
            0 => [48, 52, 55, 60, 64, 67, 71, 74, 77, 81].iter().for_each(|&k| s.note_off(k)),
            1 => s.all_notes_off(),
            2 => {
                // os outros ritmos voltam a tocar nota curta: nada do desenho continua
                s.set_arp_pattern(0);
                assert!(s.arp_sons.is_empty());
                s.all_notes_off();
            }
            _ => {
                s.set_arp_hold(true);
                s.set_arp_hold(false);
                [48, 52, 55, 60, 64, 67, 71, 74, 77, 81].iter().for_each(|&k| s.note_off(k));
            }
        }
        for _ in 0..24000 {
            s.render_frame();
        }
        assert!(s.render_frame()[0].abs() < 1e-4 && s.voices.iter().all(|v| !v.gate), "jeito {jeito} prendeu nota");
    }
}
