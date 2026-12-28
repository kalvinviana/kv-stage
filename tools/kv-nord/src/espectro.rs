//! FORMAS ESPECTRAIS do FM-X (a ideia do FM-X do Montage, com modelo próprio do KV Stage).
//!
//! Em vez do seno, o operador lê uma onda feita de harmônicos com uma forma escolhida:
//! - ALL 1 e ALL 2: todos os harmônicos (família da serra);
//! - ODD 1 e ODD 2: só os ímpares (família do pulso / quadrada);
//! - RES 1 e RES 2: a fundamental mais um pico de harmônicos em volta da RESSONÂNCIA.
//!
//! O "1" cai devagar (mais aberto) e o "2" cai rápido (mais estreito). O SKIRT (0 a 7) alarga a
//! saia: mais harmônicos em volta do centro (a fundamental nas ALL/ODD, a ressonância nas RES).
//! A RESSONÂNCIA (0 a 1) leva o centro do pico do 1º ao 25º harmônico.
//!
//! As amplitudes de cada harmônico são contas daqui (ver `harmonicos`), não cópia das tabelas da
//! Yamaha. Cada onda tem 7 versões com limite de banda (64, 32, 16, 8, 4, 2 e 1 harmônicos), e a
//! leitura escolhe pela frequência do operador, misturando as duas versões vizinhas: nenhum
//! harmônico passa da metade da taxa interna, e a troca de versão não estala. As tabelas são
//! feitas uma vez (`tabelas`), antes de tocar: ler não aloca nada.

use std::sync::OnceLock;

/// Formas, na ordem do parâmetro FmxForm (0 = a onda da voz, como antes).
pub const NOMES: [&str; 7] = ["DA VOZ", "ALL 1", "ALL 2", "ODD 1", "ODD 2", "RES 1", "RES 2"];
pub const FORMAS: usize = 6;
pub const SKIRTS: usize = 8;
/// passos da RESSONÂNCIA: o centro do pico vai do 1º ao 25º harmônico
pub const RES_PASSOS: usize = 25;
const NIVEIS: usize = 7;
/// harmônicos de cada versão e o tamanho da tabela dela (16 amostras por ciclo do mais agudo)
const HARM: [usize; NIVEIS] = [64, 32, 16, 8, 4, 2, 1];
const TAM: [usize; NIVEIS] = [1024, 512, 256, 128, 64, 64, 64];
const OFF: [usize; NIVEIS] = [0, 1024, 1536, 1792, 1920, 1984, 2048];
/// amostras de uma onda (as 7 versões juntas)
pub const POR_ONDA: usize = 2112;
/// ondas ALL/ODD (4 formas x 8 skirts) e RES (2 formas x 8 skirts x 25 centros)
const N_SIMPLES: usize = 4 * SKIRTS;
pub const N_ONDAS: usize = N_SIMPLES + 2 * SKIRTS * RES_PASSOS;

/// Amplitude de cada harmônico (1..=64) de uma onda.
fn harmonicos(forma: usize, skirt: usize, centro: usize) -> [f64; 65] {
    let mut a = [0.0f64; 65];
    let saia = 1.6f64.powi(skirt as i32);
    for (k, x) in a.iter_mut().enumerate().skip(1) {
        let kf = k as f64;
        *x = match forma {
            // ALL e ODD: 1/k (como a serra e a quadrada) vezes a saia a partir da fundamental
            1..=4 => {
                let impar = forma >= 3;
                if impar && k % 2 == 0 {
                    0.0
                } else {
                    let w = 0.7 * saia;
                    let d = (kf - 1.0) / w;
                    let caida = if forma % 2 == 1 { (-d).exp() } else { (-d * d).exp() };
                    caida / kf
                }
            }
            // RES: a fundamental e o pico em volta do centro
            _ => {
                let w = 0.5 * saia;
                let d = (kf - centro as f64).abs() / w;
                let pico = if forma == 5 { (-d).exp() } else { (-d * d).exp() };
                let fund = if k == 1 { 1.0 } else { 0.0 };
                fund + pico
            }
        };
    }
    a
}

/// Uma onda inteira (as 7 versões), com o pico da versão cheia em 1.
fn faz_onda(a: &[f64; 65], dst: &mut [f32]) {
    let mut tmp = vec![0.0f64; POR_ONDA];
    for l in 0..NIVEIS {
        let n = TAM[l];
        for i in 0..n {
            let x = std::f64::consts::TAU * i as f64 / n as f64;
            let (s1, c1) = x.sin_cos();
            // sen(kx) por rotação: um seno e um cosseno por amostra
            let (mut s, mut c) = (s1, c1);
            let mut acc = 0.0;
            for &amp in &a[1..=HARM[l]] {
                acc += amp * s;
                (s, c) = (s * c1 + c * s1, c * c1 - s * s1);
            }
            tmp[OFF[l] + i] = acc;
        }
    }
    let pico = tmp[..TAM[0]].iter().fold(0.0f64, |m, x| m.max(x.abs()));
    let g = if pico > 0.0 { 1.0 / pico } else { 0.0 };
    for (d, x) in dst.iter_mut().zip(&tmp) {
        *d = (x * g) as f32;
    }
}

/// Todas as ondas (~3,6 MB), feitas na primeira chamada.
pub fn tabelas() -> &'static [f32] {
    static T: OnceLock<Vec<f32>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = vec![0.0f32; N_ONDAS * POR_ONDA];
        for (o, dst) in t.chunks_mut(POR_ONDA).enumerate() {
            let (forma, skirt, centro) = if o < N_SIMPLES {
                (1 + o / SKIRTS, o % SKIRTS, 1)
            } else {
                let r = o - N_SIMPLES;
                (5 + r / (SKIRTS * RES_PASSOS), r / RES_PASSOS % SKIRTS, 1 + r % RES_PASSOS)
            };
            faz_onda(&harmonicos(forma, skirt, centro), dst);
        }
        t
    })
}

/// Que ondas um operador lê: `a` e, com `t` > 0, a mistura com `b` (a RESSONÂNCIA entre dois
/// centros). `a` = `usize::MAX` quer dizer desligado (a onda da voz, como antes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Escolha {
    pub a: usize,
    pub b: usize,
    pub t: f32,
}

impl Default for Escolha {
    fn default() -> Self {
        Self { a: usize::MAX, b: usize::MAX, t: 0.0 }
    }
}

impl Escolha {
    /// `forma` 0 = desligado, 1..=6 = ALL 1, ALL 2, ODD 1, ODD 2, RES 1, RES 2; `skirt` 0..7;
    /// `res` 0..1.
    pub fn nova(forma: u8, skirt: u8, res: f32) -> Self {
        let f = forma as usize;
        if f == 0 || f > FORMAS {
            return Self::default();
        }
        let s = (skirt as usize).min(SKIRTS - 1);
        if f <= 4 {
            let a = (f - 1) * SKIRTS + s;
            return Self { a, b: a, t: 0.0 };
        }
        let r = if res.is_finite() { res.clamp(0.0, 1.0) } else { 0.0 } * (RES_PASSOS - 1) as f32;
        let r0 = (r as usize).min(RES_PASSOS - 1);
        let r1 = (r0 + 1).min(RES_PASSOS - 1);
        let base = N_SIMPLES + ((f - 5) * SKIRTS + s) * RES_PASSOS;
        Self { a: base + r0, b: base + r1, t: if r1 == r0 { 0.0 } else { r - r0 as f32 } }
    }

    pub fn ligada(&self) -> bool {
        self.a != usize::MAX
    }
}

/// Uma versão (nível `l`) de uma onda, com interpolação linear.
#[inline(always)]
fn le(onda: &[f32], l: usize, ph: f32) -> f32 {
    let n = TAM[l];
    let x = ph * n as f32;
    let i = x as usize; // ph em [0, 1]: x >= 0 (NaN vira 0)
    let fr = x - i as f32;
    let i0 = i & (n - 1);
    let i1 = (i0 + 1) & (n - 1);
    let t = &onda[OFF[l]..OFF[l] + n];
    t[i0] + (t[i1] - t[i0]) * fr
}

/// Uma onda na fase `ph` (voltas) para um operador que anda `inc` voltas por amostra.
#[inline(always)]
fn onda_em(onda: &[f32], ph: f32, inc: f32) -> f32 {
    // versão: a cheia (64 harmônicos) até inc = 1/256; cada oitava acima tira metade. A versão
    // de baixo da mistura sempre fica abaixo da metade da taxa interna.
    let f = (256.0 * inc.abs()).log2();
    let f = if f > 0.0 { f.min((NIVEIS - 1) as f32) } else { 0.0 };
    let l0 = f as usize;
    let fr = f - l0 as f32;
    let x = le(onda, l0, ph);
    if l0 + 1 < NIVEIS && fr > 0.0 {
        x + (le(onda, l0 + 1, ph) - x) * fr
    } else {
        x
    }
}

/// A forma espectral `e` na fase `ph` (voltas, pode estar fora de 0..1) e passo `inc`.
#[inline(always)]
pub fn onda(tab: &[f32], e: &Escolha, ph: f32, inc: f32) -> f32 {
    let ph = ph.rem_euclid(1.0);
    let a = &tab[e.a * POR_ONDA..(e.a + 1) * POR_ONDA];
    let x = onda_em(a, ph, inc);
    if e.t > 0.0 {
        let b = &tab[e.b * POR_ONDA..(e.b + 1) * POR_ONDA];
        x + (onda_em(b, ph, inc) - x) * e.t
    } else {
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// harmônico `k` de um ciclo (amplitude)
    fn harm(x: &[f32], k: usize) -> f32 {
        let n = x.len() as f32;
        let (mut s, mut c) = (0.0f32, 0.0f32);
        for (i, v) in x.iter().enumerate() {
            let a = std::f32::consts::TAU * k as f32 * i as f32 / n;
            s += v * a.sin();
            c += v * a.cos();
        }
        2.0 * (s * s + c * c).sqrt() / n
    }

    fn ciclo(e: &Escolha, inc: f32) -> Vec<f32> {
        let t = tabelas();
        (0..2048).map(|i| onda(t, e, i as f32 / 2048.0, inc)).collect()
    }

    #[test]
    fn desligada_por_padrao() {
        assert!(!Escolha::nova(0, 3, 0.5).ligada());
        assert!(!Escolha::nova(9, 3, 0.5).ligada());
        assert!(Escolha::nova(1, 0, 0.0).ligada());
    }

    #[test]
    fn todas_as_ondas_finitas_e_no_maximo_um_pouco_acima_de_1() {
        let t = tabelas();
        assert_eq!(t.len(), N_ONDAS * POR_ONDA);
        for (o, w) in t.chunks(POR_ONDA).enumerate() {
            let pico = w.iter().fold(0.0f32, |m, x| m.max(x.abs()));
            assert!(pico.is_finite() && pico > 0.5 && pico < 1.3, "onda {o}: pico {pico}");
        }
    }

    #[test]
    fn odd_so_tem_impares_e_all_tem_todos() {
        let inc = 1.0 / 2048.0;
        let odd = ciclo(&Escolha::nova(3, 5, 0.0), inc);
        let all = ciclo(&Escolha::nova(1, 5, 0.0), inc);
        assert!(harm(&odd, 2) < 1e-3 && harm(&odd, 4) < 1e-3, "par na ODD");
        assert!(harm(&odd, 3) > 0.05);
        assert!(harm(&all, 2) > 0.05 && harm(&all, 3) > 0.05);
    }

    #[test]
    fn skirt_abre_e_a_2_e_mais_estreita() {
        let inc = 1.0 / 2048.0;
        let agudo = |e: Escolha| {
            let x = ciclo(&e, inc);
            (6..30).map(|k| harm(&x, k)).sum::<f32>() / harm(&x, 1)
        };
        assert!(agudo(Escolha::nova(1, 7, 0.0)) > 3.0 * agudo(Escolha::nova(1, 1, 0.0)));
        assert!(agudo(Escolha::nova(2, 4, 0.0)) < agudo(Escolha::nova(1, 4, 0.0)));
        assert!(agudo(Escolha::nova(4, 4, 0.0)) < agudo(Escolha::nova(3, 4, 0.0)));
    }

    #[test]
    fn ressonancia_leva_o_pico() {
        let inc = 1.0 / 2048.0;
        for (res, centro) in [(0.25, 7usize), (0.5, 13), (1.0, 25)] {
            let x = ciclo(&Escolha::nova(6, 0, res), inc);
            let maior = (2..40).max_by(|&a, &b| harm(&x, a).total_cmp(&harm(&x, b))).unwrap();
            assert_eq!(maior, centro, "res {res}");
            assert!(harm(&x, 1) > 0.1, "sem fundamental");
        }
        // entre dois centros, os dois aparecem
        let x = ciclo(&Escolha::nova(6, 0, 0.5 + 0.5 / 24.0), inc);
        assert!(harm(&x, 13) > 0.1 && harm(&x, 14) > 0.1);
    }

    #[test]
    fn agudo_nao_passa_da_metade_da_taxa() {
        // a 2 kHz e 48 kHz (inc ~ 0,042): nada acima do 12º harmônico (24 kHz) passa de -60 dB
        // (o que sobra é o resto da interpolação das tabelas curtas, perto de -70 dB)
        let inc = 2000.0 / 48_000.0;
        let x = ciclo(&Escolha::nova(1, 7, 0.0), inc);
        for k in 13..64 {
            assert!(harm(&x, k) < 1e-3, "harmônico {k}: {}", harm(&x, k));
        }
        for k in 9..13 {
            assert!(harm(&x, k) < 1e-3, "harmônico {k} (acima da versão de 8): {}", harm(&x, k));
        }
        assert!(harm(&x, 2) > 0.05);
    }

    #[test]
    fn fase_fora_de_0_a_1_e_passo_estranho_nao_quebram() {
        let t = tabelas();
        let e = Escolha::nova(5, 3, 0.3);
        for ph in [-3.7f32, -1e-9, 0.0, 0.999_999_9, 1.0, 17.25, f32::NAN] {
            for inc in [0.0f32, -0.01, 1e-9, 0.6, 3.0, f32::INFINITY, f32::NAN] {
                let y = onda(t, &e, ph, inc);
                assert!(y.is_finite() || ph.is_nan(), "ph {ph} inc {inc}: {y}");
            }
        }
    }
}
