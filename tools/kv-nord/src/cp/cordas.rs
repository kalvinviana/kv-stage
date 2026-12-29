//! Cordas soltas, tampo e tampa da cauda e do armário.

use super::*;

// ---------------- Acústicos 2: cordas soltas, duplex e tampo ----------------

/// Uma corda por tecla (21..108) do piano de cauda e do de armário: com o abafador levantado
/// (pedal, tecla segura, sostenuto ou região sem abafador) ela vibra junto com o que soa.
pub(super) struct Corda {
    pub(super) buf: Vec<f32>,
    pub(super) w: usize,
    /// atraso (amostras), decaimento solta e abafada: [cauda, armário] (afinações esticadas
    /// diferentes, e o armário tem tampo menor)
    pub(super) len: [f32; 2],
    pub(super) g_open: [f32; 2],
    pub(super) g_closed: [f32; 2],
    pub(super) gin: f32,
    pub(super) lp: f32,
    pub(super) level: f32,
    /// lugar no estéreo, igual ao da nota: [cauda, armário]
    pub(super) pan: [f32; 2],
    /// parada (estado zerado) desde o último bloco calculado
    pub(super) parada: bool,
}

pub(super) const CORDA_LP: f32 = 0.3;
/// quanto do som entra nas cordas soltas (com a SIMPATIA no máximo)
pub(super) const CORDA_IN: f32 = 0.0016 * CORDA_K;
/// atraso (s) do som até as outras cordas
pub(super) const CORDA_ATRASO: f32 = 0.0053;
pub(super) const CORDA_K: f32 = 8.0;
/// as cordas sem abafador do agudo recebendo o brilho (DUPLEX no máximo)
pub(super) const DUPLEX_IN: f32 = 0.004;
/// nível abaixo do qual uma corda sem entrada para de ser calculada (e é zerada)
pub(super) const CORDA_PARADA: f32 = 1e-9;
/// passo máximo da entrada da corda por amostra (0 a 1 em 256 amostras, ~5 ms)
pub(super) const CORDA_PASSO: f32 = 1.0 / 256.0;
/// mistura do tampo com o TAMPO no máximo
pub(super) const TAMPO_MIX: f32 = 0.3;
/// amostras em silêncio até o tampo parar de ser calculado (mais que a linha mais longa)
pub(super) const TAMPO_FIM: u32 = 2048;
pub(super) fn make_cordas(sr: f32) -> Vec<Corda> {
    (21u8..=108)
        .map(|k| {
            let kf = f32::from(k);
            let t = (kf - 21.0) / 87.0;
            let mut c = Corda { buf: Vec::new(), w: 0, len: [0.0; 2], g_open: [0.0; 2], g_closed: [0.0; 2], gin: 0.0, lp: 0.0, level: 0.0, pan: [0.0; 2], parada: true };
            corda_afina(&mut c, k, sr, 0.0);
            for m in 0..2 {
                c.pan[m] = ((kf - 64.5) / 43.5) * if m == 1 { 0.25 } else { 0.5 };
            }
            let _ = t;
            // espaço para afinar até CORDA_CENTS abaixo (temperamento, nota por nota, idade)
            let maior = c.len[0].max(c.len[1]) * 2f32.powf(CORDA_CENTS / 1200.0);
            c.buf = vec![0.0; maior.ceil() as usize + 4];
            c
        })
        .collect()
}

/// quanto (cents) uma corda solta pode ser afinada para baixo ou para cima
pub(super) const CORDA_CENTS: f32 = 190.0;
/// Afina a corda da tecla `k` (atraso e decaimento) com `cents` de desvio da afinação esticada.
pub(super) fn corda_afina(c: &mut Corda, k: u8, sr: f32, cents: f32) {
    let kf = f32::from(k);
    let t = (kf - 21.0) / 87.0;
    for m in 0..2 {
        let arm = m == 1;
        let f = 440.0 * 2f32.powf((kf - 69.0) / 12.0) * 2f32.powf(esticada(kf, arm) / 1200.0);
        let f = if cents != 0.0 { f * 2f32.powf(cents.clamp(-CORDA_CENTS, CORDA_CENTS) / 1200.0) } else { f };
        // atraso do filtro do laço (~a/(1-a)) descontado para manter a afinação
        c.len[m] = sr / f - CORDA_LP / (1.0 - CORDA_LP);
        let t60_open = 9.0 * (1.2f32 / 9.0).powf(t) * if arm { 0.7 } else { 1.0 };
        let g = |t60: f32| 10f32.powf(-3.0 * (sr / f) / (t60 * sr));
        c.g_open[m] = g(t60_open);
        c.g_closed[m] = g(if arm { 0.084 } else { 0.06 });
    }
}

/// Acústicos 3: NOVO A VELHO no máximo: desafinação de cada tecla (cents) e volume desigual (dB)
pub(super) const IDADE_CENTS: f32 = 12.0;
pub(super) const IDADE_DB: f32 = 1.5;
/// TAMPA fechada: corte do agudo (Hz) e quanto dele sai
pub(super) const TAMPA_HZ: f32 = 1200.0;
pub(super) const TAMPA_CORTE: f32 = 0.65;
/// Linhas do tampo (s): quatro linhas curtas realimentadas, a madeira do de cauda e a do
/// armário (menor: linhas mais curtas)
pub(super) const TAMPO_LINHAS: [[f32; 4]; 2] = [[0.0071, 0.0113, 0.0167, 0.0229], [0.0053, 0.0083, 0.0121, 0.0163]];
pub(super) fn noise(rng: &mut u32) -> f32 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 17;
    *rng ^= *rng << 5;
    (*rng as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// Variações fixas de cada tecla (o instrumento real não é perfeito): número pseudoaleatório.
/// `qual` separa os sorteios da mesma tecla.
pub(super) fn key_rand(key: u8, qual: u32) -> f32 {
    let mut x = u32::from(key).wrapping_mul(2_246_822_519) ^ qual.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}
