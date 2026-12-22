//! O SIMD toca igual, bit a bit, também quando o som muda no meio: parâmetros trocados com notas
//! soando, um efeito depois do outro, notas entrando e saindo, blocos de qualquer tamanho.
//! As histórias são as do `kv-golden trocas` (src/trocas.rs), que faz mais casos e mostra a causa.
use kv_nord::engine::*;

fn idx(name: &str) -> usize {
    kv_nord::cenarios::idx(name).unwrap_or_else(|| panic!("{name}"))
}

#[test]
fn trocas_iguais_bit_a_bit() {
    std::env::set_var("KV_NUCLEOS", "1");
    let mut soaram = 0;
    for caso in 0..42 {
        let (p, soou) = kv_nord::trocas::historia(caso).problema();
        assert!(p.is_none(), "história {caso}: {} (kv-golden trocas 1 {caso} mostra a causa)", p.unwrap());
        soaram += soou as u32;
    }
    assert!(soaram > 21, "quase tudo mudo: {soaram} de 42");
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
