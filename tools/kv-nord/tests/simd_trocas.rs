//! O SIMD toca igual, bit a bit, também quando o som muda no meio: parâmetros trocados com notas
//! soando, um efeito depois do outro, notas entrando e saindo, blocos de qualquer tamanho.
//! (O `kv-golden simd` confere cada som sozinho; aqui o que se confere é a passagem.)
//!
//! `KV_SORTEIOS=200 cargo test --release --test simd_trocas` sorteia mais casos.
use kv_nord::engine::*;

struct Sorte(u32);
impl Sorte {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    fn n(&mut self, n: usize) -> usize {
        (self.f() * n as f32) as usize
    }
}

fn idx(name: &str) -> usize {
    (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false)).unwrap_or_else(|| panic!("{name}"))
}

/// Toca a mesma história sorteada em `simd` e devolve o som e o que foi trocado em cada passo.
fn historia(caso: u32, simd: u8) -> (Vec<f32>, Vec<String>) {
    let mut s = Sorte(caso.wrapping_mul(0x9E37_79B9) | 1);
    let mut e = Box::new(KvEngine::new(48_000.0));
    e.set_simd(simd);
    let infos: Vec<_> = (0..NUM_PARAMS).filter_map(|i| param_info(i).map(|p| (i, p))).collect();
    let synth: Vec<_> = infos.iter().filter(|(_, p)| !p.0.contains("Piano") && !p.0.contains("Organ")).collect();
    for (n, v) in [("PianoOn", 0.0), ("SynthOn", 1.0), ("OscMode", (caso % 21) as f32), ("OversampleMode", (caso / 21 % 3) as f32)] {
        e.set_param(idx(n), v);
    }
    let (mut som, mut diario) = (vec![], vec![]);
    for _ in 0..60 {
        let mut d = String::new();
        for _ in 0..s.n(12) {
            let (i, p) = if s.f() < 0.75 { synth[s.n(synth.len())] } else { &infos[s.n(infos.len())] };
            let v = p.1 + (p.2 - p.1) * s.f();
            // seletor: valor inteiro na maioria das vezes
            let v = if p.2 - p.1 > 1.5 && s.f() < 0.8 { v.round() } else { v };
            e.set_param(*i, v);
            d += &format!("{}={v} ", p.0);
        }
        // são quase 900 parâmetros: sem este empurrão os efeitos do synth quase nunca trocariam
        if s.f() < 0.5 {
            let (liga, tipo) = [("SynthMod1On", "SynthMod1Type"), ("SynthMod2On", "SynthMod2Type"), ("SynthAmpOn", "SynthAmpType"), ("SynthReverbOn", "SynthReverbType")][s.n(4)];
            let v = (s.f() * (param_info(idx(tipo)).unwrap().2 + 1.0)).floor();
            e.set_param(idx(liga), 1.0);
            e.set_param(idx(tipo), v);
            d += &format!("{tipo}={v} ");
        }
        if s.f() < 0.2 {
            e.set_param(idx("SynthOn"), 1.0);
        }
        for _ in 0..s.n(5) {
            let k = 36 + s.n(60) as u8;
            if s.f() < 0.6 { e.note_on(k, 1 + s.n(127) as u8) } else { e.note_off(k) }
        }
        if s.f() < 0.2 {
            e.pitch_bend(s.f() * 2.0 - 1.0);
        }
        let n = [64, 128, 256, 37, 1, 480, 1024][s.n(7)];
        let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
        e.render_add(&mut l, &mut r);
        d += &format!("| {n}");
        diario.resize(som.len() / 2 + n, String::new());
        let ini = som.len() / 2;
        diario[ini] = d;
        som.extend(l.iter().zip(&r).flat_map(|(a, b)| [*a, *b]));
    }
    (som, diario)
}

#[test]
fn trocas_iguais_bit_a_bit() {
    std::env::set_var("KV_NUCLEOS", "1");
    let casos: u32 = std::env::var("KV_SORTEIOS").ok().and_then(|v| v.parse().ok()).unwrap_or(126);
    let ini: u32 = std::env::var("KV_SORTEIO_INI").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let mut falhas = vec![];
    let mut soando = 0;
    for caso in ini..ini + casos {
        let (a, diario) = historia(caso, 0);
        soando += a.iter().any(|x| x.abs() > 1e-3) as u32;
        if let Some(k) = a.iter().position(|x| !x.is_finite()) {
            falhas.push(format!("caso {caso}: som inválido (NaN ou infinito) na amostra {}", k / 2));
        }
        for simd in [4, 8] {
            let (b, _) = historia(caso, simd);
            if let Some(k) = a.iter().zip(&b).position(|(x, y)| x.to_bits() != y.to_bits()) {
                let passos: Vec<_> = diario[..=k / 2].iter().filter(|d| !d.is_empty()).collect();
                falhas.push(format!("caso {caso} simd {simd} amostra {} passo {}: {} x {}\n   {}", k / 2, passos.len(), a[k], b[k], passos.last().unwrap()));
            }
        }
    }
    eprintln!("{soando} de {casos} casos com som");
    assert!(falhas.is_empty(), "{} diferenças:\n{}", falhas.len(), falhas.join("\n"));
    assert!(soando > casos / 2, "quase tudo mudo: {soando} de {casos}");
}

/// Notas agudas demais no FÍSICO (oitava +2, transpose +12 e bend): a corda ficava instável e o som
/// virava NaN, que não some mais.
#[test]
fn fisico_agudo_nao_estoura() {
    for onda in 0..5 {
        for ctrl in [0.0, 0.5, 1.0] {
            for simd in [0, 8] {
                let mut e = Box::new(KvEngine::new(48_000.0));
                e.set_simd(simd);
                for (n, v) in [("PianoOn", 0.0), ("SynthOn", 1.0), ("OscMode", 7.0), ("Waveform", onda as f32), ("OscCtrl", ctrl), ("SynthOctave", 2.0), ("Transpose", 12.0)] {
                    e.set_param(idx(n), v);
                }
                e.pitch_bend(1.0);
                for nota in (60..=108).step_by(4) {
                    e.note_on(nota, 100);
                    let (mut l, mut r) = (vec![0f32; 2400], vec![0f32; 2400]);
                    e.render_add(&mut l, &mut r);
                    assert!(l.iter().chain(&r).all(|x| x.is_finite() && x.abs() < 8.0), "onda {onda}, ctrl {ctrl}, nota {nota}, simd {simd}");
                    e.note_off(nota);
                }
            }
        }
    }
}

/// Do FORMANTES para o BANCO DE FILTROS com notas soando: o banco usava os filtros do FORMANTES até a
/// altura mudar (com uma nota só, também com o SIMD ligado).
#[test]
fn trocar_formantes_por_banco_usa_os_filtros_do_banco() {
    for notas in [&[43u8][..], &[43, 57]] {
        let toca = |simd: u8, antes: f32| {
            let mut e = Box::new(KvEngine::new(48_000.0));
            e.set_simd(simd);
            for (n, v) in [("PianoOn", 0.0), ("SynthOn", 1.0), ("Analog", 0.0), ("OscMode", antes)] {
                e.set_param(idx(n), v);
            }
            for &n in notas {
                e.note_on(n, 99);
            }
            let (mut l, mut r) = (vec![0f32; 4800], vec![0f32; 4800]);
            e.render_add(&mut l, &mut r);
            e.set_param(idx("OscMode"), 17.0);
            l = vec![0f32; 48_000];
            r = l.clone();
            e.render_add(&mut l, &mut r);
            // o último meio segundo: já sem o resto do motor de antes
            (l[24_000..].iter().map(|x| x * x).sum::<f32>() / 24_000.0).sqrt()
        };
        for simd in [0, 8] {
            let (banco, troca) = (toca(simd, 17.0), toca(simd, 16.0));
            let db = 20.0 * (troca / banco).log10();
            assert!(db.abs() < 3.0, "{} notas, simd {simd}: {db:.1} dB de diferença", notas.len());
        }
    }
}
