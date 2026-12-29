use super::*;
const SR: f32 = 48_000.0;

fn render(c: &mut KvCp, n: usize) -> Vec<f32> {
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    for s in (0..n).step_by(256) {
        let e = (s + 256).min(n);
        c.render_add(&mut l[s..e], &mut r[s..e]);
    }
    l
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

#[test]
fn cp_sobe_com_a_forca_sem_degrau() {
    for cp70 in [false, true] {
        for key in (28..=103u8).step_by(5).chain([84, 85, 102]) {
            let v: Vec<f32> = (24..=126u8).step_by(6).map(|f| {
                let mut c = KvCp::new(SR);
                c.set_model(if cp70 { CpModel::Cp70 } else { CpModel::Cp80 });
                c.note_on(key, f);
                20.0 * rms(&render(&mut c, 14_400)).max(1e-9).log10()
            }).collect();
            for (i, w) in v.windows(2).enumerate() {
                let d = w[1] - w[0];
                let f = 24 + 6 * i;
                // 6 pontos de força na curva valem de 0,8 a 3,9 dB; o resto é o timbre da camada
                // (no topo a nota é quase só o ataque: folga maior)
                let faixa = if key < 84 { -1.0..6.0 } else { -4.0..7.5 };
                assert!(faixa.contains(&d), "cp70 {cp70} tecla {key}, da força {f} para {}: {d:.1} dB", f + 6);
            }
        }
    }
}

#[test]
fn com_realismo_a_forca_escolhe_a_gravacao() {
    // no Wurlitzer nenhuma tecla do meio pode soar mais abafada tocada forte do que fraca
    for banco in [1usize, 2] {
        for key in 36..84u8 {
            let camada = |v: f32| bank(banco).entries[KvCp::pick_forca(banco, key, v).0].layer;
            assert!(camada(30.0) <= 1 && camada(120.0) >= 3, "banco {banco} tecla {key}: {} {}", camada(30.0), camada(120.0));
        }
    }
}

#[test]
fn data_loads() {
    let b = bank(0);
    assert!(b.entries.len() >= 80, "{}", b.entries.len());
    assert!(b.keys.len() >= 20);
    assert!(b.entries.iter().all(|e| !e.comps.is_empty() && !e.res.is_empty()));
}

#[test]
fn in_tune_across_keyboard() {
    for m in [CpModel::Cp70, CpModel::Cp80] {
        for key in [36u8, 48, 60, 72, 84, 96] {
            let mut c = KvCp::new(SR);
            c.set_model(m);
            c.note_on(key, 90);
            let x = render(&mut c, 48_000);
            let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
            let seg = &x[4800..];
            let q = 2f32.powf(0.5 / 12.0);
            let at: f32 = (1..4).map(|h| mag(seg, h as f32 * f0)).sum();
            let off: f32 = (1..4).map(|h| mag(seg, h as f32 * f0 * q) + mag(seg, h as f32 * f0 / q)).sum::<f32>() * 0.5;
            assert!(at > off * 3.0, "{m:?} {key}: {at} {off}");
            assert!(x.iter().all(|v| v.is_finite()));
        }
    }
}

#[test]
fn loud_is_brighter_and_louder() {
    let probe = |vel: u8| {
        let mut c = KvCp::new(SR);
        c.note_on(57, vel);
        let x = render(&mut c, 24_000);
        let seg = &x[480..12_000];
        let f0 = 220.0;
        let hi: f32 = (4..10).map(|h| mag(seg, f0 * h as f32)).sum();
        (hi / mag(seg, f0).max(1e-9), rms(seg))
    };
    let (bs, ls) = probe(30);
    let (bl, ll) = probe(120);
    assert!(bl > bs * 1.3, "{bs} {bl}");
    assert!(ll > ls * 3.0, "{ls} {ll}");
    assert!(ll < 0.5, "{ll}");
}

#[test]
fn damps_on_release_and_pedal_holds() {
    let mut c = KvCp::new(SR);
    c.note_on(60, 100);
    render(&mut c, 9600);
    let held = rms(&render(&mut c, 4800));
    c.note_off(60);
    render(&mut c, 24_000);
    let after = rms(&render(&mut c, 4800));
    assert!(held > 1e-3 && after < held * 0.02, "{held} {after}");
    render(&mut c, 96_000);
    assert_eq!(c.active_voices(), 0);
    let mut c = KvCp::new(SR);
    c.controller(64, 127);
    c.note_on(60, 100);
    render(&mut c, 9600);
    c.note_off(60);
    let a = rms(&render(&mut c, 4800));
    render(&mut c, 14_400);
    let b = rms(&render(&mut c, 4800));
    // a nota segue soando (só o decaimento natural da gravação, sem abafador)
    assert!(b > a * 0.1, "{a} {b}");
}

#[test]
fn cp80_has_more_low_end_than_cp70() {
    let low = |m: CpModel| {
        let mut c = KvCp::new(SR);
        c.set_model(m);
        c.note_on(33, 100);
        let x = render(&mut c, 48_000);
        mag(&x[2400..], 55.0)
    };
    assert!(low(CpModel::Cp80) > low(CpModel::Cp70) * 1.2);
}

#[test]
fn chords_stay_finite_and_bounded() {
    for m in [CpModel::Cp70, CpModel::Cp80] {
        let mut c = KvCp::new(SR);
        c.set_model(m);
        c.bark = 1.0;
        c.controller(64, 127);
        for _ in 0..4 {
            c.note_on(64, 127);
            render(&mut c, 2000);
        }
        for k in [21u8, 28, 36, 41, 48, 52, 55, 60, 64, 67, 71, 74, 79, 84, 91, 100, 108] {
            c.note_on(k, 127);
        }
        let x = render(&mut c, 48_000);
        assert!(x.iter().all(|v| v.is_finite()));
        let pk = x.iter().fold(0f32, |a, v| a.max(v.abs()));
        assert!(pk < 3.0 && pk > 0.05, "{m:?} {pk}");
    }
}

/// O CP-80 sem ajustes refaz a gravação: o envelope dos primeiros parciais bate com ela.
#[test]
fn cp80_follows_the_recording() {
    let b = bank(0);
    let e = b.entries.iter().find(|e| e.key == 60 && e.layer == 2).unwrap();
    let mut c = KvCp::new(SR);
    c.note_on(60, LAYER_VEL_DATA[0][2] as u8);
    let x = render(&mut c, 96_000);
    // a energia do 1º e do 2º parcial cai como nos componentes gravados
    let f0 = 440.0 * 2f32.powf((60.0 - 69.0) / 12.0);
    let ratio = |t: f32| {
        let a = (t * SR) as usize;
        mag(&x[a..a + 9600], f0) / mag(&x[4800..14_400], f0)
    };
    let expect = |t: f32| {
        let s: f32 = e.comps.iter().filter(|c| c.n == 1.0).map(|c| c.amp * 10f32.powf(-3.0 * t / c.t60)).sum();
        let s0: f32 = e.comps.iter().filter(|c| c.n == 1.0).map(|c| c.amp * 10f32.powf(-3.0 * 0.1 / c.t60)).sum();
        s / s0
    };
    let (got, want) = (ratio(1.0), expect(1.1));
    assert!((20.0 * (got / want).log10()).abs() < 6.0, "{got} {want}");
}
/// Hohner Pianet T (banco 3): afinado de ponta a ponta, mais brilhante forte, e a almofada
/// cala toda tecla ao soltar (o Pianet não tem notas livres no agudo).
#[test]
fn pianet_afinado_brilha_forte_e_cala_ao_soltar() {
    for key in [29u8, 41, 53, 60, 65, 77, 89] {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Pianet);
        c.note_on(key, 90);
        let x = render(&mut c, 24_000);
        let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
        let seg = &x[2400..];
        let q = 2f32.powf(0.5 / 12.0);
        let at: f32 = (1..4).map(|h| mag(seg, h as f32 * f0)).sum();
        let off: f32 = (1..4).map(|h| mag(seg, h as f32 * f0 * q) + mag(seg, h as f32 * f0 / q)).sum::<f32>() * 0.5;
        assert!(at > off * 3.0, "Pianet {key}: {at} {off}");
        assert!(x.iter().all(|v| v.is_finite()));
        let held = rms(&x[19_200..]);
        c.note_off(key);
        render(&mut c, 9600);
        let after = rms(&render(&mut c, 4800));
        assert!(held > 1e-4 && after < held * 0.03, "Pianet {key}: {held} {after}");
    }
    let probe = |vel: u8| {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Pianet);
        c.note_on(57, vel);
        let x = render(&mut c, 24_000);
        let seg = &x[480..12_000];
        let hi: f32 = (3..8).map(|h| mag(seg, 220.0 * h as f32)).sum();
        (hi / mag(seg, 220.0).max(1e-9), rms(seg))
    };
    let ((bs, ls), (bl, ll)) = (probe(30), probe(120));
    assert!(bl > bs * 1.2 && ll > ls * 2.0 && ll < 0.5, "{bs} {bl} {ls} {ll}");
    let mut c = KvCp::new(SR);
    c.set_model(CpModel::Pianet);
    for k in [29u8, 36, 41, 48, 53, 60, 65, 72, 77, 84, 89, 96] { c.note_on(k, 127); }
    let x = render(&mut c, 24_000);
    let pk = x.iter().fold(0f32, |a, v| a.max(v.abs()));
    assert!(x.iter().all(|v| v.is_finite()) && pk < 3.0, "{pk}");
}

const ELETRONICOS: [CpModel; 3] = [CpModel::Rmi, CpModel::Cp30, CpModel::Ep30];

#[test]
fn eletronicos_afinados_calam_ao_soltar_e_sem_estouro() {
    for m in ELETRONICOS {
        for voz in 0..ELET_VOZES as u8 {
            for key in [24u8, 36, 48, 57, 60, 69, 81, 96, 108] {
                let mut c = KvCp::new(SR);
                c.set_model(m);
                c.voz_elet = voz;
                c.note_on(key, 90);
                let x = render(&mut c, 12_000);
                assert!(x.iter().all(|v| v.is_finite()), "{m:?} voz {voz} tecla {key}");
                let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
                let seg = &x[1200..];
                // os harmônicos da nota bem acima do que fica entre eles
                let at: f32 = (1..7).map(|h| mag(seg, h as f32 * f0)).sum();
                let off: f32 = (1..7).map(|h| mag(seg, (h as f32 + 0.5) * f0)).sum();
                if key <= 96 {
                    assert!(at > off * 4.0, "{m:?} voz {voz} tecla {key}: {at} {off}");
                }
                let held = rms(&x[9600..]);
                c.note_off(key);
                render(&mut c, 4800);
                let after = rms(&render(&mut c, 4800));
                assert!(held > 1e-4 && after < held * 0.01, "{m:?} voz {voz} tecla {key}: {held} {after}");
            }
        }
        let mut c = KvCp::new(SR);
        c.set_model(m);
        for k in [24u8, 31, 36, 43, 48, 55, 60, 64, 67, 72, 76, 79, 84, 96] {
            c.note_on(k, 127);
        }
        let x = render(&mut c, 24_000);
        let pk = x.iter().fold(0f32, |a, v| a.max(v.abs()));
        assert!(x.iter().all(|v| v.is_finite()) && pk < 3.0, "{m:?} {pk}");
    }
}

#[test]
fn eletronicos_a_forca_conforme_o_modelo() {
    let probe = |m: CpModel, vel: u8| {
        let mut c = KvCp::new(SR);
        c.set_model(m);
        c.note_on(57, vel);
        let x = render(&mut c, 12_000);
        let seg = &x[480..9600];
        let hi: f32 = (3..9).map(|h| mag(seg, 220.0 * h as f32)).sum();
        (hi / mag(seg, 220.0).max(1e-9), rms(seg))
    };
    // RMI: a força não muda nada
    let (a, b) = (probe(CpModel::Rmi, 30), probe(CpModel::Rmi, 127));
    assert!((a.1 / b.1 - 1.0).abs() < 1e-4 && (a.0 / b.0 - 1.0).abs() < 1e-3, "{a:?} {b:?}");
    // CP-30 e EP-30: mais forte, mais alto; o CP-30 abre o filtro bem mais que o EP-30
    let (cs, cl) = (probe(CpModel::Cp30, 30), probe(CpModel::Cp30, 127));
    let (es, elv) = (probe(CpModel::Ep30, 30), probe(CpModel::Ep30, 127));
    assert!(cl.1 > cs.1 * 3.0 && elv.1 > es.1 * 3.0, "{cs:?} {cl:?} {es:?} {elv:?}");
    assert!(cl.0 / cs.0 > 1.5 && elv.0 / es.0 > 1.05 && cl.0 / cs.0 > elv.0 / es.0, "{cs:?} {cl:?} {es:?} {elv:?}");
}

#[test]
fn eletronicos_vozes_diferentes_e_o_agudo_cai_antes() {
    for m in ELETRONICOS {
        let brilho = |voz: u8, de: usize, ate: usize| {
            let mut c = KvCp::new(SR);
            c.set_model(m);
            c.voz_elet = voz;
            c.note_on(48, 100);
            let x = render(&mut c, ate);
            let seg = &x[de..ate];
            let f0 = 130.81;
            let hi: f32 = (4..16).map(|h| mag(seg, f0 * h as f32)).sum();
            hi / (1..4).map(|h| mag(seg, f0 * h as f32)).sum::<f32>().max(1e-9)
        };
        let b: Vec<f32> = (0..ELET_VOZES as u8).map(|v| brilho(v, 480, 4800)).collect();
        for i in 0..b.len() {
            for j in i + 1..b.len() {
                assert!((b[i] / b[j] - 1.0).abs() > 0.05, "{m:?}: vozes {i} e {j} iguais ({b:?})");
            }
        }
        // a nota escurece enquanto cai (o envelope fecha o filtro)
        for voz in 0..ELET_VOZES as u8 {
            let (cedo, tarde) = (brilho(voz, 480, 4800), brilho(voz, 38_400, 48_000));
            assert!(tarde < cedo, "{m:?} voz {voz}: {cedo} {tarde}");
        }
    }
}

#[test]
fn eletronicos_nao_mexem_nos_outros_bancos() {
    // os bancos gravados continuam os mesmos e o pedal segura o eletrônico
    assert_eq!(bank(0).entries.len(), parse(DATA[0]).entries.len());
    let mut c = KvCp::new(SR);
    c.set_model(CpModel::Ep30);
    c.controller(64, 127);
    c.note_on(60, 100);
    render(&mut c, 4800);
    c.note_off(60);
    let x = render(&mut c, 9600);
    assert!(rms(&x[4800..]) > 1e-3, "o pedal não segurou");
    c.controller(64, 0);
    render(&mut c, 9600);
    assert!(rms(&render(&mut c, 4800)) < 1e-4);
}

fn render2(c: &mut KvCp, n: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    for s in (0..n).step_by(256) {
        let e = (s + 256).min(n);
        c.render_add(&mut l[s..e], &mut r[s..e]);
    }
    (l, r)
}
fn mid(l: &[f32], r: &[f32]) -> Vec<f32> {
    l.iter().zip(r).map(|(a, b)| 0.5 * (a + b)).collect()
}

/// Piano de cauda e de armário (banco 4): afinados na afinação esticada, abafados ao soltar
/// (menos as teclas livres do agudo), mais brilhantes e fortes com força, finitos num acorde.
#[test]
fn acustico_afinado_abafa_e_brilha_forte() {
    for model in [CpModel::Cauda, CpModel::Armario] {
        let arm = model == CpModel::Armario;
        for key in [24u8, 33, 45, 57, 60, 69, 81, 88] {
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.note_on(key, 90);
            let (l, r) = render2(&mut c, 24_000);
            let x = mid(&l, &r);
            let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0 + esticada(f32::from(key), arm) / 1200.0);
            let seg = &x[4800..];
            let q = 2f32.powf(0.5 / 12.0);
            let at: f32 = (1..4).map(|h| mag(seg, h as f32 * f0)).sum();
            let off: f32 = (1..4).map(|h| mag(seg, h as f32 * f0 * q) + mag(seg, h as f32 * f0 / q)).sum::<f32>() * 0.5;
            assert!(at > off * 3.0, "{model:?} {key}: {at} {off}");
            assert!(l.iter().chain(&r).all(|v| v.is_finite()));
            let held = rms(&x[19_200..]);
            c.note_off(key);
            render2(&mut c, 9600);
            let (l2, r2) = render2(&mut c, 4800);
            let after = rms(&mid(&l2, &r2));
            assert!(held > 1e-4 && after < held * 0.05, "{model:?} {key}: {held} {after}");
        }
        // tecla livre do agudo: continua soando depois de soltar
        let livre = ACUSTICO_LIVRE_DE + 2;
        // (comparada com a mesma tecla segura: soltar quase não muda nada)
        let toca = |solta: bool| {
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.note_on(livre, 90);
            render2(&mut c, 9600);
            if solta { c.note_off(livre); }
            let (l, r) = render2(&mut c, 4800);
            rms(&mid(&l, &r))
        };
        assert!(toca(true) > toca(false) * 0.8, "{model:?} livre");
        let probe = |vel: u8| {
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.note_on(57, vel);
            let (l, r) = render2(&mut c, 24_000);
            let x = mid(&l, &r);
            let seg = &x[480..12_000];
            let hi: f32 = (3..8).map(|h| mag(seg, 220.0 * h as f32)).sum();
            (hi / mag(seg, 220.0).max(1e-9), rms(seg))
        };
        let ((bs, ls), (bl, ll)) = (probe(30), probe(120));
        assert!(bl > bs * 1.2 && ll > ls * 2.0 && ll < 0.5, "{model:?} {bs} {bl} {ls} {ll}");
        let mut c = KvCp::new(SR);
        c.set_model(model);
        c.controller(64, 127);
        for k in (21u8..=108).step_by(5) {
            c.note_on(k, 127);
        }
        let (l, r) = render2(&mut c, 24_000);
        let pk = l.iter().chain(&r).fold(0f32, |a, v| a.max(v.abs()));
        assert!(l.iter().chain(&r).all(|v| v.is_finite()) && pk < 3.0, "{model:?} {pk}");
    }
}

/// Grave à esquerda, agudo à direita; o armário, mais estreito, tem a cauda mais curta.
#[test]
fn acustico_estereo_e_armario_mais_curto() {
    let lado = |model: CpModel, key: u8| {
        let mut c = KvCp::new(SR);
        c.set_model(model);
        c.note_on(key, 90);
        let (l, r) = render2(&mut c, 9600);
        rms(&l) / rms(&r)
    };
    assert!(lado(CpModel::Cauda, 30) > 1.5 && lado(CpModel::Cauda, 100) < 0.67);
    assert!(lado(CpModel::Armario, 30) > 1.1 && lado(CpModel::Armario, 30) < lado(CpModel::Cauda, 30));
    let cauda = |model: CpModel| {
        let mut c = KvCp::new(SR);
        c.set_model(model);
        c.note_on(45, 90);
        let (l, r) = render2(&mut c, 4 * 48_000);
        let x = mid(&l, &r);
        rms(&x[3 * 48_000..]) / rms(&x[4800..14_400])
    };
    assert!(cauda(CpModel::Armario) < cauda(CpModel::Cauda) * 0.8, "{} {}", cauda(CpModel::Armario), cauda(CpModel::Cauda));
}

/// Sostenuto: prende só o que estava abaixado; una corda: mais macio e escuro. Nos pianos
/// elétricos os dois pedais não mudam nada.
#[test]
fn acustico_sostenuto_e_una_corda() {
    let mut c = KvCp::new(SR);
    c.set_model(CpModel::Cauda);
    c.note_on(48, 90);
    render2(&mut c, 4800);
    c.controller(66, 127);
    c.note_off(48);
    c.note_on(64, 90);
    render2(&mut c, 4800);
    c.note_off(64);
    render2(&mut c, 9600);
    let (l, r) = render2(&mut c, 9600);
    let x = mid(&l, &r);
    let f48 = 130.81 * 2f32.powf(esticada(48.0, false) / 1200.0);
    let f64_ = 329.63 * 2f32.powf(esticada(64.0, false) / 1200.0);
    let (preso, solto) = (mag(&x, f48) + mag(&x, 2.0 * f48), mag(&x, f64_) + mag(&x, 2.0 * f64_));
    assert!(preso > solto * 10.0, "{preso} {solto}");
    c.controller(66, 0);
    render2(&mut c, 9600);
    let (l, r) = render2(&mut c, 4800);
    assert!(rms(&mid(&l, &r)) < rms(&x) * 0.05);
    let um = |uc: bool| {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.controller(67, if uc { 127 } else { 0 });
        c.note_on(57, 100);
        let (l, r) = render2(&mut c, 12_000);
        let x = mid(&l, &r);
        let hi: f32 = (3..8).map(|h| mag(&x[480..], 220.0 * h as f32)).sum();
        (rms(&x), hi / mag(&x[480..], 220.0).max(1e-9))
    };
    let ((ln, bn), (lu, bu)) = (um(false), um(true));
    assert!(lu < ln * 0.85 && bu < bn, "{ln} {lu} {bn} {bu}");
    // tecla presa tocada de novo continua presa; a voz que ela deixou, usada por outra tecla,
    // não leva a marca do sostenuto junto
    let mut c = KvCp::new(SR);
    c.set_model(CpModel::Cauda);
    c.note_on(60, 90);
    render2(&mut c, 2400);
    c.controller(66, 127);
    c.note_off(60);
    c.note_on(60, 90);
    render2(&mut c, 2400);
    c.note_off(60);
    render2(&mut c, 9600);
    assert!(c.voices.iter().any(|v| v.active && v.key == 60 && v.sost), "tocada de novo");
    c.note_on(64, 90);
    render2(&mut c, 2400);
    c.note_off(64);
    assert!(c.voices.iter().all(|v| !(v.key == 64 && v.sost)), "marca vazou");
    let (l, r) = render2(&mut c, 9600);
    let ref60 = {
        let mut d = KvCp::new(SR);
        d.set_model(CpModel::Cauda);
        d.note_on(60, 90);
        render2(&mut d, 2400);
        d.controller(66, 127);
        d.note_off(60);
        d.note_on(60, 90);
        render2(&mut d, 2400);
        d.note_off(60);
        render2(&mut d, 9600);
        render2(&mut d, 2400);
        let (l, r) = render2(&mut d, 9600);
        rms(&mid(&l, &r))
    };
    assert!(rms(&mid(&l, &r)) < ref60 * 1.3, "o Mi não abafou");
    for m in [CpModel::Cp80, CpModel::Rhodes, CpModel::Pianet] {
        let toca = |pedais: bool| {
            let mut c = KvCp::new(SR);
            c.set_model(m);
            if pedais {
                c.controller(66, 127);
                c.controller(67, 127);
            }
            c.note_on(60, 90);
            render2(&mut c, 2400);
            c.note_off(60);
            render2(&mut c, 9600).0
        };
        assert_eq!(toca(false), toca(true), "{m:?}");
    }
}

fn liga2(c: &mut KvCp) {
    c.simpatia = 0.5;
    c.duplex = 0.5;
    c.tampo = 0.3;
    c.ruido_pedal = 0.5;
    c.ruido_tecla = 0.5;
    c.meio_pedal = true;
}

fn em_blocos(c: &mut KvCp, n: usize, bloco: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
    let mut i = 0;
    while i < n {
        let k = bloco.min(n - i);
        c.render_add(&mut l[i..i + k], &mut r[i..i + k]);
        i += k;
    }
    (l, r)
}

#[test]
fn acustico2_cordas_soltas_duplex_e_tampo() {
    // pedal pisado: as outras cordas vibram junto e a cauda fica mais cheia
    let cauda = |simpatia: f32, pedal: bool, nota: u8| {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.simpatia = simpatia;
        if pedal {
            c.controller(64, 127);
        }
        c.note_on(nota, 100);
        render2(&mut c, 4800);
        c.note_off(nota);
        render2(&mut c, 24_000);
        let (l, r) = render2(&mut c, 24_000);
        rms(&mid(&l, &r))
    };
    let (com, sem) = (cauda(1.0, true, 48), cauda(0.0, true, 48));
    assert!(com > sem * 1.03 && com < sem * 2.0, "{com} {sem}");
    // pedal solto: a nota abafa, só as cordas do agudo sem abafador ficam
    let (com, sem) = (cauda(1.0, false, 48), cauda(0.0, false, 48));
    assert!(com < 1e-3 && sem < 1e-3, "{com} {sem}");
    // duplex: depois de abafar uma nota do meio, as cordas soltas do agudo ainda brilham
    let duplex = |d: f32| {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.duplex = d;
        c.note_on(72, 110);
        render2(&mut c, 4800);
        c.note_off(72);
        render2(&mut c, 9600);
        let (l, r) = render2(&mut c, 9600);
        rms(&mid(&l, &r))
    };
    let (com, sem) = (duplex(1.0), duplex(0.0));
    assert!(com > sem * 1.5 && com > 1e-6, "{com} {sem}");
    // tampo: muda a cor sem subir muito o volume
    let tampo = |t: f32| {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.tampo = t;
        c.note_on(45, 100);
        let (l, r) = render2(&mut c, 24_000);
        let x = mid(&l, &r);
        assert!(x.iter().all(|v| v.is_finite()));
        rms(&x)
    };
    let (com, sem) = (tampo(1.0), tampo(0.0));
    assert!(com != sem && com < sem * 1.4 && com > sem * 0.7, "{com} {sem}");
}

#[test]
fn acustico2_meio_pedal() {
    let cauda = |v: u8, meio: bool| {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.meio_pedal = meio;
        c.controller(64, v);
        c.note_on(55, 100);
        render2(&mut c, 2400);
        c.note_off(55);
        render2(&mut c, 9600);
        let (l, r) = render2(&mut c, 9600);
        rms(&mid(&l, &r))
    };
    let (fundo, meio, solto) = (cauda(127, true), cauda(60, true), cauda(0, true));
    assert!(fundo > meio * 1.5 && meio > solto * 3.0, "{fundo} {meio} {solto}");
    // sem o meio pedal ligado, 60 é pedal solto (como a 0.44.0)
    assert!(cauda(60, false) < meio * 0.5);
    // pisar até o fundo de novo devolve o decaimento natural
    let mut c = KvCp::new(SR);
    c.set_model(CpModel::Cauda);
    c.meio_pedal = true;
    c.controller(64, 127);
    c.note_on(55, 100);
    render2(&mut c, 2400);
    c.note_off(55);
    c.controller(64, 60);
    render2(&mut c, 480);
    c.controller(64, 127);
    let v = c.voices.iter().find(|v| v.active && v.key == 55).unwrap();
    assert!((0..v.nc).all(|j| v.life[j] == 0 || v.t60[j] == v.t60n[j]));
}

#[test]
fn acustico2_ruidos() {
    // pedal sem nenhuma nota: baque e sopro, e depois silêncio de novo
    let mut c = KvCp::new(SR);
    c.set_model(CpModel::Cauda);
    c.ruido_pedal = 0.5;
    c.controller(64, 127);
    let (l, _) = render2(&mut c, 9600);
    assert!(rms(&l[..2400]) > 1e-4, "{}", rms(&l[..2400]));
    render2(&mut c, 96_000);
    let (l, _) = render2(&mut c, 4800);
    assert!(rms(&l) < 1e-6);
    assert!(!c.acustico_vivo());
    let mut c = KvCp::new(SR);
    c.set_model(CpModel::Cauda);
    c.controller(64, 127);
    let (l, _) = render2(&mut c, 9600);
    assert!(l.iter().all(|v| *v == 0.0), "sem RUÍDO DO PEDAL: silêncio");
    // tecla voltando
    let tecla = |t: f32| {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Armario);
        c.ruido_tecla = t;
        c.note_on(50, 40);
        render2(&mut c, 48_000);
        c.note_off(50);
        let (l, r) = render2(&mut c, 960);
        rms(&mid(&l, &r))
    };
    assert!(tecla(1.0) > tecla(0.0) * 1.2, "{} {}", tecla(1.0), tecla(0.0));
}

#[test]
fn acustico2_mesmo_som_com_qualquer_bloco_e_so_no_acustico() {
    let toca = |m: CpModel, bloco: usize, liga: bool| {
        let mut c = KvCp::new(SR);
        c.set_model(m);
        if liga {
            liga2(&mut c);
        }
        c.controller(64, 127);
        c.note_on(48, 100);
        c.note_on(64, 90);
        let (mut l, mut r) = em_blocos(&mut c, 7200, bloco);
        c.note_off(48);
        c.controller(64, 50);
        c.note_off(64);
        let (l2, r2) = em_blocos(&mut c, 9600, bloco);
        c.controller(64, 0);
        let (l3, r3) = em_blocos(&mut c, 24_000, bloco);
        l.extend(l2);
        l.extend(l3);
        r.extend(r2);
        r.extend(r3);
        (l, r)
    };
    for m in [CpModel::Cauda, CpModel::Armario] {
        let (a, b) = (toca(m, 64, true), toca(m, 480, true));
        let pico = a.0.iter().fold(0f32, |p, v| p.max(v.abs()));
        let dif = a.0.iter().zip(&b.0).chain(a.1.iter().zip(&b.1)).fold(0f32, |p, (x, y)| p.max((x - y).abs()));
        assert!(dif < pico * 1e-4, "{m:?} {dif} {pico}");
        assert!(a.0.iter().all(|v| v.is_finite()));
    }
    for m in [CpModel::Cp80, CpModel::Rhodes, CpModel::Wurli, CpModel::Pianet] {
        assert_eq!(toca(m, 480, false), toca(m, 480, true), "{m:?}");
    }
}

#[test]
fn acustico3_temperamento_e_nota_por_nota_afinam() {
    for model in [CpModel::Cauda, CpModel::Armario] {
        let arm = model == CpModel::Armario;
        let pico = |desvio: f32, nota: f32, key: u8| {
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.desvio[usize::from(key % 12)] = desvio;
            c.nota_cents[usize::from(key - 21)] = nota;
            c.afina_cordas();
            c.note_on(key, 90);
            let (l, r) = render2(&mut c, 24_000);
            let x = mid(&l, &r);
            let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0 + esticada(f32::from(key), arm) / 1200.0);
            let seg = &x[4800..];
            let em = |c: f32| (1..3).map(|h| mag(seg, h as f32 * f0 * 2f32.powf(c / 1200.0))).sum::<f32>();
            (em(0.0), em(40.0))
        };
        for key in [48u8, 60, 67] {
            let (a0, a40) = pico(0.0, 0.0, key);
            assert!(a0 > a40 * 2.0, "{model:?} {key}: {a0} {a40}");
            let (b0, b40) = pico(25.0, 15.0, key);
            assert!(b40 > b0 * 2.0, "{model:?} {key}: {b0} {b40}");
        }
    }
}

#[test]
fn acustico3_volume_da_tecla_e_tampa() {
    let toca = |f: &dyn Fn(&mut KvCp)| {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        f(&mut c);
        c.note_on(72, 100);
        let (l, r) = render2(&mut c, 24_000);
        let x = mid(&l, &r);
        let f0 = 440.0 * 2f32.powf(3.0 / 12.0 + esticada(72.0, false) / 1200.0);
        let seg = &x[2400..14_400];
        let hi: f32 = (5..10).map(|h| mag(seg, f0 * h as f32)).sum();
        (rms(seg), hi / mag(seg, f0).max(1e-9))
    };
    let (v0, b0) = toca(&|_| {});
    let (v6, _) = toca(&|c| c.nota_db[72 - 21] = 6.0);
    assert!((v6 / v0 - 2.0).abs() < 0.2, "{v0} {v6}");
    let (_, fechada) = toca(&|c| c.tampa = 0.0);
    assert!(fechada < b0 * 0.8, "{b0} {fechada}");
    let (_, duro) = toca(&|c| c.nota_dureza[72 - 21] = 1.0);
    assert!(duro > b0 * 1.1, "{b0} {duro}");
}

#[test]
fn acustico3_microfone_da_plateia_inverte_os_lados() {
    let lados = |mic: u8| {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.mic = mic;
        c.note_on(33, 100);
        let (l, r) = render2(&mut c, 24_000);
        (rms(&l[2400..]), rms(&r[2400..]))
    };
    let (l0, r0) = lados(0);
    let (l1, r1) = lados(1);
    let (l2, r2) = lados(2);
    assert!(l0 > r0 && r1 > l1, "{l0} {r0} {l1} {r1}");
    assert!((l2 - r2).abs() > (l0 - r0).abs(), "{l0} {r0} {l2} {r2}");
}

#[test]
fn acustico3_neutro_nao_muda_nada_e_so_no_acustico() {
    // afinar de novo com tudo zerado, e mexer nos controles em outros modelos, não muda nada
    for model in [CpModel::Cauda, CpModel::Armario, CpModel::Cp80, CpModel::Rhodes] {
        let toca = |mexe: bool| {
            let mut c = KvCp::new(SR);
            c.set_model(model);
            if mexe {
                c.afina_cordas();
                if !model.acustico() {
                    c.desvio = [30.0; 12];
                    c.nota_db = [6.0; 88];
                    c.nota_cents = [20.0; 88];
                    c.nota_dureza = [1.0; 88];
                    c.tampa = 0.0;
                    c.mic = 1;
                    c.idade = 1.0;
                    c.afina_cordas();
                }
            }
            c.note_on(60, 90);
            c.note_on(64, 70);
            let (l, r) = render2(&mut c, 9600);
            l.into_iter().chain(r).map(f32::to_bits).collect::<Vec<_>>()
        };
        assert_eq!(toca(false), toca(true), "{model:?}");
    }
}

#[test]
fn acustico3_piano_velho_desafina_e_fica_finito() {
    let mut c = KvCp::new(SR);
    c.set_model(CpModel::Armario);
    c.idade = 1.0;
    c.tampa = 0.0;
    c.mic = 2;
    c.afina_cordas();
    for k in [21u8, 40, 60, 61, 84, 108] {
        c.note_on(k, 127);
    }
    let (l, r) = render2(&mut c, 48_000);
    assert!(l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 4.0));
    // as teclas não desafinam todas para o mesmo lado
    let mut w = KvCp::new(SR);
    w.idade = 1.0;
    let d: Vec<f32> = (21u8..=108).map(|k| w.cents_tecla(k)).collect();
    assert!(d.iter().any(|x| *x > 3.0) && d.iter().any(|x| *x < -3.0), "{d:?}");
}

/// As linhas do tampo do armário são mais curtas: trocar de piano depois do silêncio não pode ler fora delas.
#[test]
fn da_cauda_para_o_armario_depois_do_silencio() {
    // vários tempos de silêncio: a posição na linha tem de cair além do fim da linha curta
    for resto in (0..2000).step_by(200) {
        let mut c = KvCp::new(SR);
        c.tampo = 1.0;
        c.set_model(CpModel::Cauda);
        c.note_on(60, 100);
        render(&mut c, 2400);
        c.note_off(60);
        render(&mut c, 480_000 + resto);
        c.set_model(CpModel::Armario);
        c.note_on(60, 100);
        assert!(rms(&render(&mut c, 2400)) > 1e-5);
    }
}
