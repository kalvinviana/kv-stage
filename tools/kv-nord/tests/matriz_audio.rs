//! Matriz de testes do synth e dos efeitos (fase 5 do plano): cada tipo de filtro, envelope,
//! LFO e efeito é tocado nos extremos e o teste confere o que tem de valer em qualquer caso:
//! - nada de NaN/infinito e nada de explodir (pico abaixo de 8, o resto do motor satura antes);
//! - o que deveria soar soa, e o que deveria parar para (sem cauda presa);
//! - o parâmetro faz o que diz (corte mais baixo = som mais escuro, ataque lento = começo mais
//!   baixo, soltura longa = cauda mais longa, LFO muda o som).
//!
//! Roda sem o HISE e sem amostras: `cargo test --release --test matriz_audio`.
use kv_nord::engine::*;

const SR: usize = 48_000;

fn idx(name: &str) -> usize {
    (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false)).unwrap_or_else(|| panic!("parâmetro {name}"))
}

/// Synth sozinho, serra, sem o calor e o "analógico" (para o resultado ser repetível).
fn base() -> Vec<(&'static str, f32)> {
    vec![
        ("PianoOn", 0.0),
        ("OrganOn", 0.0),
        ("SynthOn", 1.0),
        ("Waveform", 0.0),
        ("Analog", 0.0),
        ("SynthWarmth", 0.0),
        ("MasterWarmth", 0.0),
    ]
}

/// Toca `notas` por `segura` segundos, solta e renderiza até `total` segundos. Devolve L.
fn toca(params: &[(&str, f32)], notas: &[u8], segura: f32, total: f32) -> Vec<f32> {
    let mut e = KvEngine::new(SR as f32);
    for (k, v) in params {
        e.set_param(idx(k), *v);
    }
    let (mut l, mut r) = (vec![0f32; 256], vec![0f32; 256]);
    let mut out = Vec::with_capacity((total * SR as f32) as usize + 256);
    for &n in notas {
        e.note_on(n, 110);
    }
    let solta = (segura * SR as f32) as usize;
    let mut soltou = false;
    while out.len() < (total * SR as f32) as usize {
        if !soltou && out.len() >= solta {
            for &n in notas {
                e.note_off(n);
            }
            soltou = true;
        }
        l.fill(0.0);
        r.fill(0.0);
        e.render_add(&mut l, &mut r);
        for (a, b) in l.iter().zip(&r) {
            assert!(a.is_finite() && b.is_finite(), "NaN/infinito");
        }
        out.extend_from_slice(&l);
    }
    out
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-12).log10()
}

fn trecho(x: &[f32], de: f32, ate: f32) -> &[f32] {
    &x[(de * SR as f32) as usize..((ate * SR as f32) as usize).min(x.len())]
}

/// Centro de massa do espectro (Hz), por DFT direta em 4096 pontos com janela de Hann.
fn centroide(x: &[f32]) -> f32 {
    let n = 4096.min(x.len());
    let x = &x[x.len() - n..];
    let (mut num, mut den) = (0f64, 0f64);
    for k in 1..n / 2 {
        let (mut re, mut im) = (0f64, 0f64);
        for (i, &v) in x.iter().enumerate() {
            let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / n as f64).cos();
            let a = std::f64::consts::TAU * (k * i) as f64 / n as f64;
            re += v as f64 * w * a.cos();
            im -= v as f64 * w * a.sin();
        }
        let m = (re * re + im * im).sqrt();
        num += m * (k as f64 * SR as f64 / n as f64);
        den += m;
    }
    (num / den.max(1e-30)) as f32
}

fn pico(x: &[f32]) -> f32 {
    x.iter().fold(0f32, |a, v| a.max(v.abs()))
}

fn confere_limites(nome: &str, x: &[f32]) {
    let p = pico(x);
    assert!(p < 8.0, "{nome}: pico {p} (explodiu)");
}

#[test]
fn filtros_todos_os_tipos_nos_extremos() {
    for tipo in 0..=13 {
        for q in [0.0, 1.0] {
            for res in [0.0, 0.6, 1.0] {
                for corte in [60.0, 1000.0, 12_000.0] {
                    let mut p = base();
                    p.extend([("FilterType", tipo as f32), ("SynthFilterQuality", q), ("Resonance", res), ("Cutoff", corte)]);
                    // acorde grave e agudo juntos: o pior caso para a saturação dos filtros
                    let x = toca(&p, &[36, 60, 84], 0.4, 0.6);
                    confere_limites(&format!("filtro {tipo} q{q} res {res} corte {corte}"), &x);
                }
            }
        }
    }
}

#[test]
fn filtro_mais_fechado_e_mais_escuro() {
    for tipo in 0..=13 {
        let c = |corte: f32| {
            let mut p = base();
            p.extend([("FilterType", tipo as f32), ("Resonance", 0.2), ("Cutoff", corte)]);
            centroide(trecho(&toca(&p, &[48], 0.5, 0.5), 0.3, 0.5))
        };
        let (fechado, aberto) = (c(400.0), c(6000.0));
        assert!(fechado < aberto * 0.8, "filtro {tipo}: centroide com corte 400 Hz {fechado:.0} Hz, com 6 kHz {aberto:.0} Hz");
    }
}

#[test]
fn envelope_ataque_decaimento_soltura() {
    // ataque lento: os primeiros 30 ms bem mais baixos que o meio
    let mut p = base();
    p.extend([("FilterOn", 0.0), ("Attack", 0.5)]);
    let x = toca(&p, &[60], 1.0, 1.0);
    let (ini, meio) = (rms(trecho(&x, 0.0, 0.03)), rms(trecho(&x, 0.7, 0.9)));
    assert!(db(ini) < db(meio) - 12.0, "ataque 0,5 s: começo {:.1} dB, meio {:.1} dB", db(ini), db(meio));

    // decaimento curto até sustentação baixa
    let mut p = base();
    p.extend([("FilterOn", 0.0), ("Decay", 0.15), ("Sustain", 0.1)]);
    let x = toca(&p, &[60], 1.0, 1.0);
    let (ini, fim) = (rms(trecho(&x, 0.0, 0.03)), rms(trecho(&x, 0.7, 0.9)));
    assert!(db(fim) < db(ini) - 10.0, "sustentação 0,1: começo {:.1} dB, depois {:.1} dB", db(ini), db(fim));

    // soltura curta para; longa continua
    for (rel, para) in [(0.05, true), (2.0, false)] {
        let mut p = base();
        p.extend([("FilterOn", 0.0), ("Release", rel)]);
        let x = toca(&p, &[60], 0.3, 1.2);
        let (tocando, depois) = (rms(trecho(&x, 0.1, 0.3)), rms(trecho(&x, 0.9, 1.2)));
        if para {
            assert!(db(depois) < db(tocando) - 60.0, "soltura {rel} s: ainda soa {:.1} dB depois de soltar", db(depois) - db(tocando));
        } else {
            assert!(db(depois) > db(tocando) - 30.0, "soltura {rel} s: cauda curta demais ({:.1} dB)", db(depois) - db(tocando));
        }
    }
}

#[test]
fn envelope_do_filtro_abre_o_filtro() {
    let c = |env: f32| {
        let mut p = base();
        p.extend([("Cutoff", 300.0), ("FilterEnv", env), ("FEnvOn", 1.0), ("FEnvDecay", 10.0)]);
        centroide(trecho(&toca(&p, &[48], 0.3, 0.3), 0.15, 0.3))
    };
    let (sem, com) = (c(0.0), c(1.0));
    assert!(com > sem * 1.5, "envelope do filtro: centroide sem {sem:.0} Hz, com {com:.0} Hz");
}

#[test]
fn lfo_todas_as_formas_e_destinos() {
    let mut p = base();
    p.extend([("Cutoff", 2000.0), ("LfoAmount", 0.0)]);
    let parado = toca(&p, &[60], 1.0, 1.0);
    for forma in 0..=4 {
        for destino in 0..=2 {
            let mut p = base();
            p.extend([("Cutoff", 2000.0), ("OscMode", 1.0), ("LfoShape", forma as f32), ("LfoDest", destino as f32), ("LfoAmount", 1.0), ("LfoRate", 20.0)]);
            let x = toca(&p, &[60], 1.0, 1.0);
            confere_limites(&format!("LFO forma {forma} destino {destino}"), &x);
            assert!(db(rms(trecho(&x, 0.2, 1.0))) > -60.0, "LFO forma {forma} destino {destino}: mudo");
        }
        // no corte, o LFO tem de mudar o som
        let mut p = base();
        p.extend([("Cutoff", 2000.0), ("LfoShape", forma as f32), ("LfoDest", 0.0), ("LfoAmount", 1.0), ("LfoRate", 5.0)]);
        let x = toca(&p, &[60], 1.0, 1.0);
        let dif: Vec<f32> = x.iter().zip(&parado).map(|(a, b)| a - b).collect();
        assert!(db(rms(&dif)) > db(rms(&parado)) - 30.0, "LFO forma {forma} no corte não muda o som");
    }
}

/// Efeitos da camada do synth (os mesmos blocos servem piano, órgão e master).
fn fx(extra: &[(&'static str, f32)]) -> Vec<(&'static str, f32)> {
    let mut p = base();
    p.extend([("FilterOn", 0.0)]);
    p.extend_from_slice(extra);
    p
}

#[test]
fn efeitos_todos_os_tipos_tocam_e_param() {
    let mut casos: Vec<(String, Vec<(&'static str, f32)>)> = Vec::new();
    for t in 0..=6 {
        casos.push((format!("MOD 1 tipo {t}"), fx(&[("SynthMod1On", 1.0), ("SynthMod1Type", t as f32), ("SynthMod1Amount", 1.0), ("SynthMod1Rate", 12.0)])));
        casos.push((format!("MOD 2 tipo {t}"), fx(&[("SynthMod2On", 1.0), ("SynthMod2Type", t as f32), ("SynthMod2Amount", 1.0), ("SynthMod2Rate", 12.0)])));
    }
    for t in 0..=5 {
        casos.push((format!("AMP tipo {t} drive 1"), fx(&[("SynthAmpOn", 1.0), ("SynthAmpType", t as f32), ("SynthDrive", 1.0), ("SynthBass", 15.0), ("SynthTreble", 15.0)])));
    }
    casos.push(("COMP rápido".into(), fx(&[("SynthCompOn", 1.0), ("SynthCompAmount", 1.0), ("SynthCompFast", 1.0)])));
    for t in 0..=5 {
        for cor in 0..=3 {
            casos.push((format!("REVERB tipo {t} cor {cor}"), fx(&[("SynthReverbOn", 1.0), ("SynthReverbType", t as f32), ("SynthReverbColor", cor as f32), ("SynthReverbMix", 1.0)])));
        }
    }
    for (nome, p) in casos {
        let x = toca(&p, &[48, 60, 64, 67], 0.5, 4.0);
        confere_limites(&nome, &x);
        let tocando = db(rms(trecho(&x, 0.1, 0.5)));
        assert!(tocando > -50.0, "{nome}: mudo ({tocando:.1} dB)");
        // 3 s depois de soltar (o mais longo, catedral, cai 60 dB em ~4 s): tem de estar caindo
        let fim = db(rms(trecho(&x, 3.5, 4.0)));
        assert!(fim < tocando - 12.0, "{nome}: não para depois de soltar ({tocando:.1} -> {fim:.1} dB)");
    }
}

#[test]
fn delay_com_realimentacao_maxima_nao_explode() {
    for pp in [0.0, 1.0] {
        for tempo in [10.0, 375.0, 2000.0] {
            let p = fx(&[("SynthDelayOn", 1.0), ("SynthDelayFeedback", 1.0), ("SynthDelayMix", 1.0), ("SynthDelayTime", tempo), ("SynthDelayPingPong", pp)]);
            let x = toca(&p, &[48, 60, 64, 67], 0.5, 6.0);
            confere_limites(&format!("DELAY {tempo} ms pingue-pongue {pp}"), &x);
        }
    }
}

#[test]
fn efeitos_do_master_e_desligar_tudo() {
    // master com tudo no máximo
    let p = fx(&[
        ("MasterMod1On", 1.0),
        ("MasterMod2On", 1.0),
        ("MasterAmpOn", 1.0),
        ("MasterDrive", 1.0),
        ("MasterCompOn", 1.0),
        ("MasterCompAmount", 1.0),
        ("MasterDelayOn", 1.0),
        ("MasterDelayFeedback", 0.9),
        ("MasterReverbOn", 1.0),
        ("MasterReverbMix", 1.0),
    ]);
    let x = toca(&p, &[36, 48, 60, 64, 67, 72], 0.5, 2.0);
    confere_limites("master com tudo", &x);
    // EffectsOn desligado: o mesmo som que sem efeito nenhum
    let sem = toca(&fx(&[]), &[60], 0.3, 0.6);
    let desligado = toca(&fx(&[("SynthReverbOn", 1.0), ("SynthReverbMix", 1.0), ("SynthMod2On", 1.0), ("EffectsOn", 0.0)]), &[60], 0.3, 0.6);
    let dif: Vec<f32> = sem.iter().zip(&desligado).map(|(a, b)| a - b).collect();
    assert!(db(rms(&dif)) < db(rms(&sem)) - 60.0, "EFEITOS desligado ainda muda o som");
}
