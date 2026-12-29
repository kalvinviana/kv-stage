use super::*;
const SR: f32 = 48_000.0;

fn tocar(fm4: Fm4Op, table: usize, ctrl: f32, n: usize) -> Vec<f32> {
    let mut v = ExtVoice::default();
    v.start(Engine::Fm4, 0, 220.0, 1.0, SR, 1);
    v.fm4 = fm4;
    (0..n).map(|_| v.tick(Engine::Fm4, 0, table, 220.0, ctrl, 1.0, SR)).collect()
}

/// Moduladores com nível 0 = sem modulação: o mesmo som, bit a bit, do OSC CTRL em 0.
#[test]
fn nivel_zero_nos_moduladores_tira_a_modulacao() {
    let mut f = Fm4Op::default();
    f.level = [1.0, 0.0, 0.0, 0.0];
    assert_eq!(tocar(f, 0, 0.6, 4800), tocar(Fm4Op::default(), 0, 0.0, 4800));
}

/// Razão própria: no algoritmo 8 (os 4 saem, sem modulação), só o OP1 com razão 2 = uma oitava acima.
#[test]
fn razao_propria_muda_a_frequencia() {
    let mut f = Fm4Op::default();
    f.level = [1.0, 0.0, 0.0, 0.0];
    f.ratio[0] = 2.0;
    let y = tocar(f, 7, 0.0, 48_000);
    let subidas = y.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
    assert!((438..=442).contains(&subidas), "{subidas} ciclos em 1 s");
}

/// Envelope próprio: decaimento de 0,1 s até 0 apaga o operador em menos de 1 s.
#[test]
fn envelope_proprio_decai() {
    let mut f = Fm4Op::default();
    f.decay = [0.1; 4];
    let y = tocar(f, 7, 0.0, 48_000);
    let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
    assert!(rms(&y[..2400]) > 0.3);
    assert!(rms(&y[43_200..]) < 1e-3 * rms(&y[..2400]));
    // e o ataque sobe devagar
    let mut g = Fm4Op::default();
    g.attack = [0.5; 4];
    let z = tocar(g, 7, 0.0, 48_000);
    assert!(rms(&z[..2400]) < 0.2 * rms(&z[36_000..38_400]));
}
