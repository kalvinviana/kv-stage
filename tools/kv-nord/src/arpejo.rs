//! Ajustes gerais do arpejo da 0.34.0 (um conjunto por camada do synth) e as contas que eles usam:
//! ordem das notas, escalas, acorde por tecla e condição de cada passo. O relógio e as notas ficam
//! no `synth.rs`. Tudo nasce neutro: com os valores de fábrica o arpejo toca como na 0.33.0.

/// Faixas de ajuste que podem ter tamanho próprio (0 = o do desenho), para o ritmo não fechar junto
pub const ARP_FAIXAS: usize = 8;
pub const ARP_F_VOLUME: usize = 0;
pub const ARP_F_DURA: usize = 1;
pub const ARP_F_ALTURA: usize = 2;
pub const ARP_F_REPETE: usize = 3;
pub const ARP_F_CHANCE: usize = 4;
pub const ARP_F_LADO: usize = 5;
pub const ARP_F_BRILHO: usize = 6;
pub const ARP_F_ATRASO: usize = 7;

/// Os ajustes, na ordem da tabela: (nome, mínimo, máximo, padrão). `ArpMais::poe` usa a posição.
pub const ARP_MAIS_PARAMS: [(&str, f32, f32, f32); 34] = [
    ("ArpSwing", 0.0, 1.0, 0.0),       // 0 = reto, 1 = 75/25
    ("ArpLength", 0.05, 2.0, 1.0),     // multiplica a duração de todos os passos
    ("ArpChance", 0.0, 1.0, 1.0),      // multiplica a chance de todos os passos
    ("ArpHuman", 0.0, 1.0, 0.0),       // tempo e força um pouco diferentes a cada nota
    ("ArpKeyVel", 0.0, 1.0, 1.0),      // 1 = vale a força tocada, 0 = só o volume do passo
    ("ArpShift", -24.0, 24.0, 0.0),    // semitons a mais a cada volta do desenho...
    ("ArpShiftTimes", 1.0, 8.0, 1.0),  // ...por quantas voltas, antes de voltar ao começo
    ("ArpOffset", 0.0, 15.0, 0.0),     // a ORDEM começa em outra nota
    ("ArpRepeats", 0.0, 16.0, 0.0),    // voltas até parar (0 = não para)
    ("ArpTrigger", 0.0, 2.0, 0.0),     // recomeça: 1ª tecla, cada tecla nova, ou segue o relógio
    ("ArpPlayDir", 0.0, 4.0, 0.0),     // frente, ré, vai e volta, sorteia, passeia
    ("ArpStart", 0.0, 31.0, 0.0),      // 1º passo tocado
    ("ArpSlot", 0.0, 11.0, 0.0),       // vaga do desenho que está nos passos (quem guarda é a tela)
    ("ArpLaunch", 0.0, 3.0, 3.0),      // a troca de vaga entra: já, no passo, no tempo, no fim
    ("ArpSlideTime", 0.01, 1.0, 0.12), // segundos do deslize
    ("ArpStrum", -1.0, 1.0, 0.0),      // espalha as notas do passo, da grave (+) ou da aguda (-)
    ("ArpRepeatFade", -1.0, 1.0, 0.0), // as repetições do passo somem (-) ou crescem (+)
    ("ArpScale", 0.0, 12.0, 0.0),      // 0 = livre
    ("ArpRoot", 0.0, 11.0, 0.0),       // tom da escala
    ("ArpVary", 0.0, 1.0, 0.0),        // chance de trocar a nota do passo por outra do acorde
    ("ArpChord", 0.0, 15.0, 0.0),      // acorde por tecla: 0 = desligado
    ("ArpChordInv", 0.0, 3.0, 0.0),    // inversão desse acorde
    ("ArpHoldAdd", 0.0, 1.0, 0.0),     // no HOLD, tecla nova soma ao acorde (e repetida, tira)
    ("ArpHoldOff", 0.0, 1.0, 0.0),     // esta camada fica fora do HOLD (EXCLUDE do Nord)
    ("ArpWrap", 0.0, 3.0, 0.0),        // linha acima do acorde: oitava, repete, cala, fica na última
    ("ArpBright", 0.0, 1.0, 1.0),      // quanto a faixa BRILHO age
    ("ArpLenVol", 0.0, 32.0, 0.0),
    ("ArpLenDur", 0.0, 32.0, 0.0),
    ("ArpLenPitch", 0.0, 32.0, 0.0),
    ("ArpLenRep", 0.0, 32.0, 0.0),
    ("ArpLenChance", 0.0, 32.0, 0.0),
    ("ArpLenPan", 0.0, 32.0, 0.0),
    ("ArpLenBright", 0.0, 32.0, 0.0),
    ("ArpLenDelay", 0.0, 32.0, 0.0),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ArpMais {
    pub swing: f32,
    pub dura: f32,
    pub chance: f32,
    pub humano: f32,
    pub forca: f32,
    pub sobe: i32,
    pub sobe_n: u32,
    pub comeca: usize,
    pub voltas: u32,
    pub gatilho: u8,
    pub anda: u8,
    pub vaga: u8,
    pub troca: u8,
    pub desliza_s: f32,
    pub espalha: f32,
    pub rep_vol: f32,
    pub escala: u8,
    pub tom: u8,
    pub varia: f32,
    pub acorde: u8,
    pub inversao: u8,
    pub soma: bool,
    pub fora_do_hold: bool,
    pub sobra: u8,
    pub brilho: f32,
}

impl Default for ArpMais {
    fn default() -> Self {
        Self {
            swing: 0.0, dura: 1.0, chance: 1.0, humano: 0.0, forca: 1.0, sobe: 0, sobe_n: 1, comeca: 0, voltas: 0, gatilho: 0, anda: 0, vaga: 0,
            troca: 3, desliza_s: 0.12, espalha: 0.0, rep_vol: 0.0, escala: 0, tom: 0, varia: 0.0, acorde: 0, inversao: 0, soma: false,
            fora_do_hold: false, sobra: 0, brilho: 1.0,
        }
    }
}

impl ArpMais {
    /// Algum ajuste muda o toque também dos ritmos prontos? (Os que só servem ao desenho ficam fora.)
    pub fn age_no_ritmo(&self) -> bool {
        let d = Self { vaga: self.vaga, troca: self.troca, desliza_s: self.desliza_s, brilho: self.brilho, soma: self.soma, fora_do_hold: self.fora_do_hold, ..Self::default() };
        *self != d
    }

    /// Põe o ajuste `k` de `ARP_MAIS_PARAMS` (os tamanhos das faixas e o 1º passo ficam no synth).
    pub fn poe(&mut self, k: usize, v: f32) {
        let n = v.round().max(0.0) as u32;
        match k {
            0 => self.swing = v.clamp(0.0, 1.0),
            1 => self.dura = v.clamp(0.05, 2.0),
            2 => self.chance = v.clamp(0.0, 1.0),
            3 => self.humano = v.clamp(0.0, 1.0),
            4 => self.forca = v.clamp(0.0, 1.0),
            5 => self.sobe = v.round().clamp(-24.0, 24.0) as i32,
            6 => self.sobe_n = n.clamp(1, 8),
            7 => self.comeca = n.min(15) as usize,
            8 => self.voltas = n.min(16),
            9 => self.gatilho = n.min(2) as u8,
            10 => self.anda = n.min(4) as u8,
            12 => self.vaga = n.min(11) as u8,
            13 => self.troca = n.min(3) as u8,
            14 => self.desliza_s = v.clamp(0.01, 1.0),
            15 => self.espalha = v.clamp(-1.0, 1.0),
            16 => self.rep_vol = v.clamp(-1.0, 1.0),
            17 => self.escala = n.min(12) as u8,
            18 => self.tom = n.min(11) as u8,
            19 => self.varia = v.clamp(0.0, 1.0),
            20 => self.acorde = n.min(15) as u8,
            21 => self.inversao = n.min(3) as u8,
            22 => self.soma = n > 0,
            23 => self.fora_do_hold = n > 0,
            24 => self.sobra = n.min(3) as u8,
            25 => self.brilho = v.clamp(0.0, 1.0),
            _ => {}
        }
    }
}

/// Escalas (graus em semitons, um bit cada): MAIOR, MENOR, MENOR HARMÔNICA, MENOR MELÓDICA, DÓRICA,
/// FRÍGIA, LÍDIA, MIXOLÍDIA, PENTA MAIOR, PENTA MENOR, BLUES, TONS INTEIROS
const ESCALAS: [u16; 12] = [
    0b1010_1011_0101, 0b0101_1010_1101, 0b1001_1010_1101, 0b1010_1010_1101, 0b0110_1010_1101, 0b0101_1010_1011,
    0b1010_1101_0101, 0b0110_1011_0101, 0b0010_1001_0101, 0b0100_1010_1001, 0b0100_1110_1001, 0b0101_0101_0101,
];

fn na_escala(nota: i32, mapa: u16, tom: u8) -> bool {
    mapa >> (nota - i32::from(tom)).rem_euclid(12) & 1 != 0
}

/// A nota da escala mais perto (no empate, a de baixo). Escala 0 = livre.
pub fn afina(nota: i32, escala: u8, tom: u8) -> i32 {
    if escala == 0 {
        return nota;
    }
    let m = ESCALAS[usize::from(escala - 1).min(ESCALAS.len() - 1)];
    (0..12).flat_map(|d| [nota - d, nota + d]).find(|&n| na_escala(n, m, tom)).unwrap_or(nota)
}

/// Acordes por tecla: 5ª, OITAVA, MAIOR, MENOR, SUS2, SUS4, DIM, AUM, 7, 7M, m7, m7b5, 6, ADD9
const ACORDES: [&[u8]; 14] = [
    &[7], &[12], &[4, 7], &[3, 7], &[2, 7], &[5, 7], &[3, 6], &[4, 8], &[4, 7, 10], &[4, 7, 11], &[3, 7, 10], &[3, 6, 10], &[4, 7, 9], &[4, 7, 14],
];
/// o último: a tríade da escala escolhida em cima da tecla (sem escala, a maior)
const ACORDE_DA_ESCALA: u8 = 15;

/// As notas que a tecla toca com o ACORDE POR TECLA, com a inversão. Devolve quantas são.
pub fn acorde_da_tecla(tecla: u8, m: &ArpMais, sai: &mut [i32; 4]) -> usize {
    let t = i32::from(tecla);
    sai[0] = t;
    let mut n = 1;
    if m.acorde == ACORDE_DA_ESCALA {
        let mapa = ESCALAS[usize::from(m.escala.max(1) - 1)];
        let mut nota = t;
        while n < 3 {
            // dois graus acima
            for _ in 0..2 {
                nota += 1;
                while !na_escala(nota, mapa, m.tom) {
                    nota += 1;
                }
            }
            sai[n] = nota;
            n += 1;
        }
    } else if m.acorde > 0 {
        for &i in ACORDES[usize::from(m.acorde - 1)] {
            sai[n] = t + i32::from(i);
            n += 1;
        }
    }
    for x in sai.iter_mut().take(usize::from(m.inversao).min(n - 1)) {
        *x += 12;
    }
    n
}

/// Casa da lista de `casas` notas na vez `c`, pela direção (ORDEM). `antes` = a casa anterior,
/// `sorte` = 0..1. 0 sobe, 1 desce, 2 sobe e desce, 3 sorteia, 4 sobe e desce repetindo as pontas,
/// 5 desce e sobe, 6 idem repetindo as pontas, 7 tocada (a lista já vem na ordem das teclas),
/// 8 de fora para dentro, 9 de dentro para fora, 10 sorteia sem repetir, 11 passeia, 12 cada nota
/// 2 vezes, 13 cada nota 4 vezes.
pub fn casa_da_vez(dir: u8, c: usize, casas: usize, antes: usize, sorte: f32) -> usize {
    if casas <= 1 {
        return 0;
    }
    let ult = casas - 1;
    let vai_volta = |c: usize| {
        let k = c % (2 * casas - 2);
        if k < casas { k } else { 2 * casas - 2 - k }
    };
    let pontas = |c: usize| {
        let k = c % (2 * casas);
        if k < casas { k } else { 2 * casas - 1 - k }
    };
    let fora = |c: usize| if c % 2 == 0 { c / 2 } else { ult - c / 2 };
    match dir {
        1 => ult - c % casas,
        2 => vai_volta(c),
        3 => ((sorte * casas as f32) as usize).min(ult),
        4 => pontas(c),
        5 => ult - vai_volta(c),
        6 => ult - pontas(c),
        8 => fora(c % casas),
        9 => fora(ult - c % casas),
        10 if c > 0 => (antes.min(ult) + 1 + ((sorte * ult as f32) as usize).min(ult - 1)) % casas,
        10 => ((sorte * casas as f32) as usize).min(ult),
        11 if c == 0 => 0,
        11 if antes == 0 => 1,
        11 if antes >= ult => ult - 1,
        11 => if sorte < 0.5 { antes - 1 } else { antes + 1 },
        12 => (c / 2) % casas,
        13 => (c / 4) % casas,
        _ => c % casas,
    }
}

/// Condição do passo (0 = sempre): 1ª de 2 voltas, 2ª de 2, 1ª a 4ª de 4, só na 1ª volta de todas.
pub fn condicao(qual: u8, volta: u32) -> bool {
    match qual {
        0 => true,
        1 | 2 => volta % 2 == u32::from(qual - 1),
        3..=6 => volta % 4 == u32::from(qual - 3),
        _ => volta == 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordens() {
        let v = |dir: u8, casas: usize, n: usize| (0..n).map(|c| casa_da_vez(dir, c, casas, 0, 0.0)).collect::<Vec<_>>();
        assert_eq!(v(4, 3, 7), [0, 1, 2, 2, 1, 0, 0]);
        assert_eq!(v(5, 3, 6), [2, 1, 0, 1, 2, 1]);
        assert_eq!(v(6, 3, 6), [2, 1, 0, 0, 1, 2]);
        assert_eq!(v(8, 5, 6), [0, 4, 1, 3, 2, 0]);
        assert_eq!(v(8, 4, 4), [0, 3, 1, 2]);
        assert_eq!(v(9, 5, 5), [2, 3, 1, 4, 0]);
        assert_eq!(v(12, 2, 5), [0, 0, 1, 1, 0]);
        assert_eq!(v(13, 2, 9), [0, 0, 0, 0, 1, 1, 1, 1, 0]);
        for casas in 1..9 {
            for dir in 0..14 {
                let (mut a, mut x) = (0, 0.37f32);
                for c in 0..200 {
                    x = (x * 7.13 + 0.117).fract();
                    let k = casa_da_vez(dir, c, casas, a, if c % 9 == 0 { 1.0 } else { x });
                    assert!(k < casas, "{dir} {casas} {c}");
                    assert!(casas == 1 || c == 0 || dir != 10 || k != a, "repetiu");
                    a = k;
                }
            }
        }
    }

    #[test]
    fn escalas_e_acordes() {
        // dó maior: as pretas vão para a de baixo
        assert_eq!((60..72).map(|n| afina(n, 1, 0)).collect::<Vec<_>>(), [60, 60, 62, 62, 64, 65, 65, 67, 67, 69, 69, 71]);
        assert_eq!(afina(61, 0, 0), 61);
        // lá menor harmônica tem o sol sustenido e não o sol
        assert_eq!((afina(68, 3, 9), afina(67, 3, 9)), (68, 68));
        let mut s = [0; 4];
        let ac = |t: u8, acorde: u8, inversao: u8, escala: u8, s: &mut [i32; 4]| {
            let n = acorde_da_tecla(t, &ArpMais { acorde, inversao, escala, ..Default::default() }, s);
            s[..n].to_vec()
        };
        assert_eq!(ac(60, 0, 3, 0, &mut s), [60]);
        assert_eq!(ac(60, 3, 0, 0, &mut s), [60, 64, 67]);
        assert_eq!(ac(60, 10, 1, 0, &mut s), [72, 64, 67, 71]);
        // pela escala de dó: ré menor, si diminuto
        assert_eq!(ac(62, 15, 0, 1, &mut s), [62, 65, 69]);
        assert_eq!(ac(71, 15, 0, 1, &mut s), [71, 74, 77]);
    }

    #[test]
    fn condicoes() {
        let v = |q: u8| (0..8).filter(|&x| condicao(q, x)).collect::<Vec<u32>>();
        assert_eq!((v(1), v(2), v(5), v(7)), (vec![0, 2, 4, 6], vec![1, 3, 5, 7], vec![2, 6], vec![0]));
    }
}
