//! FM do KV Stage: 8 operadores (como o FM-X do Montage), que também abre os bancos `.syx` do
//! DX7 (32 vozes; os 6 operadores do DX7 viram os operadores 1 a 6 e os 32 algoritmos são os
//! mesmos). Opção "grão": imita o conversor de 12 bits e as tabelas de seno do DX7.
//!
//! Unidades internas: nível em "passos" de 0,75 dB (como o DX7: 0 = silêncio, 127 = máximo).

use std::f32::consts::{PI, TAU};

pub const NUM_OPS: usize = 8;
pub const MAX_VOICES: usize = 16;

/// Forma de onda de cada operador (FM-X / TX81Z).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub enum OpWave {
    #[default]
    Sine,
    HalfSine,
    AbsSine,
    QuarterSine,
    SquareSine,
    SineFifth,
}

#[derive(Clone, Copy, Debug)]
pub struct OpParams {
    pub rates: [u8; 4],
    pub levels: [u8; 4],
    pub break_point: u8,
    pub left_depth: u8,
    pub right_depth: u8,
    pub left_curve: u8,
    pub right_curve: u8,
    pub rate_scaling: u8,
    pub detune: u8,
    pub amp_mod_sens: u8,
    pub vel_sens: u8,
    pub output_level: u8,
    pub fixed: bool,
    pub coarse: u8,
    pub fine: u8,
    pub wave: OpWave,
}

impl Default for OpParams {
    fn default() -> Self {
        Self {
            rates: [99, 99, 99, 99],
            levels: [99, 99, 99, 0],
            break_point: 39,
            left_depth: 0,
            right_depth: 0,
            left_curve: 0,
            right_curve: 0,
            rate_scaling: 0,
            detune: 7,
            amp_mod_sens: 0,
            vel_sens: 0,
            output_level: 0,
            fixed: false,
            coarse: 1,
            fine: 0,
            wave: OpWave::Sine,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct FmPatch {
    pub name: [u8; 16],
    pub ops: [OpParams; NUM_OPS],
    pub pitch_rates: [u8; 4],
    pub pitch_levels: [u8; 4],
    /// 0..=31 = algoritmos do DX7; 32.. = algoritmos de 8 operadores do KV.
    pub algorithm: u8,
    pub feedback: u8,
    pub osc_sync: bool,
    pub lfo_speed: u8,
    pub lfo_delay: u8,
    pub lfo_pmd: u8,
    pub lfo_amd: u8,
    pub lfo_sync: bool,
    pub lfo_wave: u8,
    pub lfo_pms: u8,
    pub transpose: u8,
}

impl Default for FmPatch {
    fn default() -> Self {
        let mut ops = [OpParams::default(); NUM_OPS];
        ops[0].output_level = 99;
        Self {
            name: *b"INIT VOICE      ",
            ops,
            pitch_rates: [99; 4],
            pitch_levels: [50; 4],
            algorithm: 0,
            feedback: 0,
            osc_sync: true,
            lfo_speed: 35,
            lfo_delay: 0,
            lfo_pmd: 0,
            lfo_amd: 0,
            lfo_sync: true,
            lfo_wave: 0,
            lfo_pms: 3,
            transpose: 24,
        }
    }
}

impl FmPatch {
    pub fn name(&self) -> String {
        String::from_utf8_lossy(&self.name)
            .chars()
            .map(|c| if c.is_ascii_graphic() || c == ' ' { c } else { ' ' })
            .collect::<String>()
            .trim()
            .to_string()
    }

    fn set_name(&mut self, s: &str) {
        self.name = [b' '; 16];
        for (i, b) in s.bytes().take(16).enumerate() {
            self.name[i] = b;
        }
    }

    /// Uma voz do DX7 no formato compactado do banco (128 bytes).
    pub fn from_dx7_packed(v: &[u8]) -> Self {
        let mut p = FmPatch::default();
        for k in 0..6 {
            let o = &v[k * 17..k * 17 + 17];
            // no arquivo o primeiro é o OP6
            let op = &mut p.ops[5 - k];
            *op = OpParams {
                rates: [o[0] & 127, o[1] & 127, o[2] & 127, o[3] & 127].map(|x| x.min(99)),
                levels: [o[4], o[5], o[6], o[7]].map(|x| (x & 127).min(99)),
                break_point: (o[8] & 127).min(99),
                left_depth: (o[9] & 127).min(99),
                right_depth: (o[10] & 127).min(99),
                left_curve: o[11] & 3,
                right_curve: (o[11] >> 2) & 3,
                rate_scaling: o[12] & 7,
                detune: ((o[12] >> 3) & 15).min(14),
                amp_mod_sens: o[13] & 3,
                vel_sens: (o[13] >> 2) & 7,
                output_level: (o[14] & 127).min(99),
                fixed: o[15] & 1 == 1,
                coarse: (o[15] >> 1) & 31,
                fine: (o[16] & 127).min(99),
                wave: OpWave::Sine,
            };
        }
        p.ops[6].output_level = 0;
        p.ops[7].output_level = 0;
        p.pitch_rates = [v[102], v[103], v[104], v[105]].map(|x| (x & 127).min(99));
        p.pitch_levels = [v[106], v[107], v[108], v[109]].map(|x| (x & 127).min(99));
        p.algorithm = v[110] & 31;
        p.feedback = v[111] & 7;
        p.osc_sync = (v[111] >> 3) & 1 == 1;
        p.lfo_speed = (v[112] & 127).min(99);
        p.lfo_delay = (v[113] & 127).min(99);
        p.lfo_pmd = (v[114] & 127).min(99);
        p.lfo_amd = (v[115] & 127).min(99);
        p.lfo_sync = v[116] & 1 == 1;
        p.lfo_wave = ((v[116] >> 1) & 7).min(5);
        p.lfo_pms = (v[116] >> 4) & 7;
        p.transpose = (v[117] & 127).min(48);
        p.name = [b' '; 16];
        p.name[..10].copy_from_slice(&v[118..128]);
        p
    }

    /// Uma voz do DX7 no formato aberto (155 bytes, mensagem de voz única).
    pub fn from_dx7_unpacked(v: &[u8]) -> Self {
        // converte para o compactado e reaproveita o leitor
        let mut packed = [0u8; 128];
        for k in 0..6 {
            let o = &v[k * 21..k * 21 + 21];
            let d = &mut packed[k * 17..k * 17 + 17];
            d[..11].copy_from_slice(&o[..11]);
            d[11] = (o[11] & 3) | ((o[12] & 3) << 2);
            d[12] = (o[13] & 7) | ((o[20] & 15) << 3);
            d[13] = (o[14] & 3) | ((o[15] & 7) << 2);
            d[14] = o[16];
            d[15] = (o[17] & 1) | ((o[18] & 31) << 1);
            d[16] = o[19];
        }
        packed[102..110].copy_from_slice(&v[126..134]);
        packed[110] = v[134];
        packed[111] = (v[135] & 7) | ((v[136] & 1) << 3);
        packed[112..116].copy_from_slice(&v[137..141]);
        packed[116] = (v[141] & 1) | ((v[142] & 7) << 1) | ((v[143] & 7) << 4);
        packed[117] = v[144];
        packed[118..128].copy_from_slice(&v[145..155]);
        Self::from_dx7_packed(&packed)
    }
}

/// Lê um arquivo `.syx` do DX7: banco de 32 vozes ou voz única.
pub fn parse_syx(bytes: &[u8]) -> Result<Vec<FmPatch>, String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 6 <= bytes.len() {
        if bytes[i] != 0xF0 || bytes[i + 1] != 0x43 {
            i += 1;
            continue;
        }
        let fmt = bytes[i + 3];
        if fmt == 9 && i + 6 + 4096 <= bytes.len() {
            let data = &bytes[i + 6..i + 6 + 4096];
            for k in 0..32 {
                out.push(FmPatch::from_dx7_packed(&data[k * 128..k * 128 + 128]));
            }
            i += 6 + 4096;
        } else if fmt == 0 && i + 6 + 155 <= bytes.len() {
            out.push(FmPatch::from_dx7_unpacked(&bytes[i + 6..i + 6 + 155]));
            i += 6 + 155;
        } else {
            i += 1;
        }
    }
    // alguns arquivos são só os 4096 bytes, sem cabeçalho
    if out.is_empty() && bytes.len() == 4096 {
        for k in 0..32 {
            out.push(FmPatch::from_dx7_packed(&bytes[k * 128..k * 128 + 128]));
        }
    }
    if out.is_empty() {
        Err("não é um arquivo de vozes do DX7".into())
    } else {
        Ok(out)
    }
}

// ---------------- algoritmos ----------------

/// Ligações de um algoritmo: `mods[i]` = operadores que modulam o operador `i` (máscara de bits),
/// `carriers` = máscara dos que saem no som, `fb` = (de, para) da realimentação.
#[derive(Clone, Copy)]
pub struct Algo {
    pub mods: [u8; NUM_OPS],
    pub carriers: u8,
    pub fb: (u8, u8),
}

const fn b(ops: &[u8]) -> u8 {
    let mut m = 0u8;
    let mut i = 0;
    while i < ops.len() {
        m |= 1 << (ops[i] - 1);
        i += 1;
    }
    m
}

/// `links` = pares (modulador, modulado), operadores numerados a partir de 1.
const fn algo(links: &[(u8, u8)], carriers: &[u8], fb: (u8, u8)) -> Algo {
    let mut mods = [0u8; NUM_OPS];
    let mut i = 0;
    while i < links.len() {
        let (m, t) = links[i];
        mods[(t - 1) as usize] |= 1 << (m - 1);
        i += 1;
    }
    Algo { mods, carriers: b(carriers), fb: (fb.0 - 1, fb.1 - 1) }
}

pub const ALGORITHMS: [Algo; 88] = [
    // ---- DX7 (1..32) ----
    algo(&[(2, 1), (4, 3), (5, 4), (6, 5)], &[1, 3], (6, 6)),
    algo(&[(2, 1), (4, 3), (5, 4), (6, 5)], &[1, 3], (2, 2)),
    algo(&[(2, 1), (3, 2), (5, 4), (6, 5)], &[1, 4], (6, 6)),
    algo(&[(2, 1), (3, 2), (5, 4), (6, 5)], &[1, 4], (4, 6)),
    algo(&[(2, 1), (4, 3), (6, 5)], &[1, 3, 5], (6, 6)),
    algo(&[(2, 1), (4, 3), (6, 5)], &[1, 3, 5], (5, 6)),
    algo(&[(2, 1), (4, 3), (5, 3), (6, 5)], &[1, 3], (6, 6)),
    algo(&[(2, 1), (4, 3), (5, 3), (6, 5)], &[1, 3], (4, 4)),
    algo(&[(2, 1), (4, 3), (5, 3), (6, 5)], &[1, 3], (2, 2)),
    algo(&[(2, 1), (3, 2), (5, 4), (6, 4)], &[1, 4], (3, 3)),
    algo(&[(2, 1), (3, 2), (5, 4), (6, 4)], &[1, 4], (6, 6)),
    algo(&[(2, 1), (4, 3), (5, 3), (6, 3)], &[1, 3], (2, 2)),
    algo(&[(2, 1), (4, 3), (5, 3), (6, 3)], &[1, 3], (6, 6)),
    algo(&[(2, 1), (4, 3), (5, 4), (6, 4)], &[1, 3], (6, 6)),
    algo(&[(2, 1), (4, 3), (5, 4), (6, 4)], &[1, 3], (2, 2)),
    algo(&[(2, 1), (3, 1), (4, 3), (5, 1), (6, 5)], &[1], (6, 6)),
    algo(&[(2, 1), (3, 1), (4, 3), (5, 1), (6, 5)], &[1], (2, 2)),
    algo(&[(2, 1), (3, 1), (4, 1), (5, 4), (6, 5)], &[1], (3, 3)),
    algo(&[(2, 1), (3, 2), (6, 4), (6, 5)], &[1, 4, 5], (6, 6)),
    algo(&[(3, 1), (3, 2), (5, 4), (6, 4)], &[1, 2, 4], (3, 3)),
    algo(&[(3, 1), (3, 2), (6, 4), (6, 5)], &[1, 2, 4, 5], (3, 3)),
    algo(&[(2, 1), (6, 3), (6, 4), (6, 5)], &[1, 3, 4, 5], (6, 6)),
    algo(&[(3, 2), (6, 4), (6, 5)], &[1, 2, 4, 5], (6, 6)),
    algo(&[(6, 3), (6, 4), (6, 5)], &[1, 2, 3, 4, 5], (6, 6)),
    algo(&[(6, 4), (6, 5)], &[1, 2, 3, 4, 5], (6, 6)),
    algo(&[(3, 2), (5, 4), (6, 4)], &[1, 2, 4], (6, 6)),
    algo(&[(3, 2), (5, 4), (6, 4)], &[1, 2, 4], (3, 3)),
    algo(&[(2, 1), (4, 3), (5, 4)], &[1, 3, 6], (5, 5)),
    algo(&[(4, 3), (6, 5)], &[1, 2, 3, 5], (6, 6)),
    algo(&[(4, 3), (5, 4)], &[1, 2, 3, 6], (5, 5)),
    algo(&[(6, 5)], &[1, 2, 3, 4, 5], (6, 6)),
    algo(&[], &[1, 2, 3, 4, 5, 6], (6, 6)),
    // ---- KV, 8 operadores (33..40) ----
    // 33: duas pilhas de 4 (piano elétrico grosso / pads)
    algo(&[(2, 1), (3, 2), (4, 3), (6, 5), (7, 6), (8, 7)], &[1, 5], (8, 8)),
    // 34: quatro pares (órgão FM, sinos ricos)
    algo(&[(2, 1), (4, 3), (6, 5), (8, 7)], &[1, 3, 5, 7], (8, 8)),
    // 35: pilha de 8 (metálicos, ruído)
    algo(&[(2, 1), (3, 2), (4, 3), (5, 4), (6, 5), (7, 6), (8, 7)], &[1], (8, 8)),
    // 36: um modulador para seis portadoras + par
    algo(&[(8, 1), (8, 2), (8, 3), (8, 4), (8, 5), (8, 6), (7, 8)], &[1, 2, 3, 4, 5, 6], (7, 7)),
    // 37: três modulam uma, duas vezes (metais)
    algo(&[(2, 1), (3, 1), (4, 1), (6, 5), (7, 5), (8, 5)], &[1, 5], (4, 4)),
    // 38: 6 do DX7 (alg. 5) + par extra
    algo(&[(2, 1), (4, 3), (6, 5), (8, 7)], &[1, 3, 5, 7], (6, 6)),
    // 39: aditivo (8 portadoras)
    algo(&[], &[1, 2, 3, 4, 5, 6, 7, 8], (8, 8)),
    // 40: duas pilhas de 3 + dois de ataque
    algo(&[(2, 1), (3, 2), (5, 4), (6, 5), (8, 7)], &[1, 4, 7], (3, 3)),
    // ---- KV, 8 operadores (41..88): o FM-X do Montage tem 88; estes são desenhados aqui, em famílias
    // (pilhas, pilhas com portadoras soltas, vários modulam um, um modula vários, galhos e quase
    // aditivos), sem copiar a lista da Yamaha. Todo modulador tem número maior que o modulado.
    // 41: pilha de 2 + 6 portadoras soltas
    algo(&[(2, 1)], &[1, 3, 4, 5, 6, 7, 8], (2, 2)),
    // 42: pilha de 3 + 5 portadoras soltas
    algo(&[(2, 1), (3, 2)], &[1, 4, 5, 6, 7, 8], (3, 3)),
    // 43: pilha de 4 + 4 portadoras soltas
    algo(&[(2, 1), (3, 2), (4, 3)], &[1, 5, 6, 7, 8], (4, 4)),
    // 44: pilha de 5 + 3 portadoras soltas
    algo(&[(2, 1), (3, 2), (4, 3), (5, 4)], &[1, 6, 7, 8], (5, 5)),
    // 45: pilha de 6 + 2 portadoras soltas
    algo(&[(2, 1), (3, 2), (4, 3), (5, 4), (6, 5)], &[1, 7, 8], (6, 6)),
    // 46: pilha de 7 + 1 portadoras soltas
    algo(&[(2, 1), (3, 2), (4, 3), (5, 4), (6, 5), (7, 6)], &[1, 8], (7, 7)),
    // 47: pilha de 5 e pilha de 3
    algo(&[(2, 1), (3, 2), (4, 3), (5, 4), (7, 6), (8, 7)], &[1, 6], (5, 5)),
    // 48: pilha de 6 e par
    algo(&[(2, 1), (3, 2), (4, 3), (5, 4), (6, 5), (8, 7)], &[1, 7], (6, 6)),
    // 49: duas pilhas de 3 + 2 portadoras
    algo(&[(2, 1), (3, 2), (5, 4), (6, 5)], &[1, 4, 7, 8], (6, 6)),
    // 50: três pares + 2 portadoras
    algo(&[(2, 1), (4, 3), (6, 5)], &[1, 3, 5, 7, 8], (6, 6)),
    // 51: pilha de 4 e dois pares
    algo(&[(2, 1), (3, 2), (4, 3), (6, 5), (8, 7)], &[1, 5, 7], (4, 4)),
    // 52: pilha de 4, pilha de 3 + 1
    algo(&[(2, 1), (3, 2), (4, 3), (6, 5), (7, 6)], &[1, 5, 8], (7, 7)),
    // 53: pilha de 5, par + 1
    algo(&[(2, 1), (3, 2), (4, 3), (5, 4), (7, 6)], &[1, 6, 8], (5, 5)),
    // 54: dois modulam um + 5 portadoras
    algo(&[(2, 1), (3, 1)], &[1, 4, 5, 6, 7, 8], (3, 3)),
    // 55: três modulam um + 4 portadoras
    algo(&[(2, 1), (3, 1), (4, 1)], &[1, 5, 6, 7, 8], (4, 4)),
    // 56: quatro modulam um + 3 portadoras
    algo(&[(2, 1), (3, 1), (4, 1), (5, 1)], &[1, 6, 7, 8], (5, 5)),
    // 57: sete modulam um
    algo(&[(2, 1), (3, 1), (4, 1), (5, 1), (6, 1), (7, 1), (8, 1)], &[1], (8, 8)),
    // 58: dois modulam um, três vezes
    algo(&[(2, 1), (3, 1), (5, 4), (6, 4), (8, 7)], &[1, 4, 7], (3, 3)),
    // 59: um modula duas + 5 portadoras
    algo(&[(3, 1), (3, 2)], &[1, 2, 4, 5, 6, 7, 8], (3, 3)),
    // 60: um modula três + 4 portadoras
    algo(&[(4, 1), (4, 2), (4, 3)], &[1, 2, 3, 5, 6, 7, 8], (4, 4)),
    // 61: pilha de 4 modula quatro
    algo(&[(5, 1), (5, 2), (5, 3), (5, 4), (6, 5), (7, 6), (8, 7)], &[1, 2, 3, 4], (8, 8)),
    // 62: um modula sete
    algo(&[(8, 1), (8, 2), (8, 3), (8, 4), (8, 5), (8, 6), (8, 7)], &[1, 2, 3, 4, 5, 6, 7], (8, 8)),
    // 63: dois modulam três cada
    algo(&[(4, 1), (4, 2), (4, 3), (8, 5), (8, 6), (8, 7)], &[1, 2, 3, 5, 6, 7], (4, 4)),
    // 64: pilha de 3 com dois no topo + 3 portadoras
    algo(&[(2, 1), (3, 2), (4, 3), (5, 3)], &[1, 6, 7, 8], (5, 5)),
    // 65: losango + 4 portadoras
    algo(&[(2, 1), (3, 1), (4, 2), (4, 3)], &[1, 5, 6, 7, 8], (4, 4)),
    // 66: dois losangos
    algo(&[(2, 1), (3, 1), (4, 2), (4, 3), (6, 5), (7, 5), (8, 6), (8, 7)], &[1, 5], (8, 8)),
    // 67: losango com pilha em cima
    algo(&[(2, 1), (3, 1), (4, 2), (4, 3), (5, 4), (6, 5), (7, 6), (8, 7)], &[1], (8, 8)),
    // 68: pilha de 4 com um em cada degrau
    algo(&[(2, 1), (3, 2), (4, 3), (5, 1), (6, 2), (7, 3)], &[1, 8], (4, 4)),
    // 69: árvore
    algo(&[(2, 1), (3, 1), (4, 2), (5, 2), (6, 3), (7, 3)], &[1, 8], (7, 7)),
    // 70: um modula duas e tem pilha
    algo(&[(3, 1), (3, 2), (4, 3), (5, 4)], &[1, 2, 6, 7, 8], (5, 5)),
    // 71: um modula dois degraus + 4 portadoras
    algo(&[(2, 1), (3, 2), (3, 1)], &[1, 4, 5, 6, 7, 8], (3, 3)),
    // 72: pilha de 3, o do topo também na portadora
    algo(&[(2, 1), (3, 2), (4, 3), (4, 1)], &[1, 5, 6, 7, 8], (4, 4)),
    // 73: três pares com um em cima de todos
    algo(&[(2, 1), (4, 3), (6, 5), (7, 2), (7, 4), (7, 6)], &[1, 3, 5, 8], (7, 7)),
    // 74: pilha de 6 modula duas
    algo(&[(3, 1), (3, 2), (4, 3), (5, 4), (6, 5), (7, 6), (8, 7)], &[1, 2], (8, 8)),
    // 75: três modulam um, pilha de 4
    algo(&[(2, 1), (3, 1), (4, 1), (6, 5), (7, 6), (8, 7)], &[1, 5], (8, 8)),
    // 76: par modula três portadoras e par solto
    algo(&[(5, 1), (5, 2), (5, 3), (6, 5), (8, 7)], &[1, 2, 3, 4, 7], (6, 6)),
    // 77: duas pilhas de 2 modulam a mesma + 3 portadoras
    algo(&[(2, 1), (3, 2), (4, 1), (5, 4)], &[1, 6, 7, 8], (3, 3)),
    // 78: pilha de 3, dois pares e uma solta
    algo(&[(2, 1), (3, 2), (5, 4), (7, 6)], &[1, 4, 6, 8], (3, 3)),
    // 79: pilha que se divide em duas + 2 portadoras
    algo(&[(3, 1), (4, 2), (5, 3), (5, 4), (6, 5)], &[1, 2, 7, 8], (6, 6)),
    // 80: par, pilha de 4 e duas soltas
    algo(&[(2, 1), (4, 3), (5, 4), (6, 5)], &[1, 3, 7, 8], (6, 6)),
    // 81: duas soltas e pilha de 6
    algo(&[(4, 3), (5, 4), (6, 5), (7, 6), (8, 7)], &[1, 2, 3], (8, 8)),
    // 82: pilha de 5 modula três
    algo(&[(4, 1), (4, 2), (4, 3), (5, 4), (6, 5), (7, 6), (8, 7)], &[1, 2, 3], (8, 8)),
    // 83: 7 portadoras, uma com modulador
    algo(&[(8, 1)], &[1, 2, 3, 4, 5, 6, 7], (8, 8)),
    // 84: 6 portadoras, duas com modulador
    algo(&[(7, 1), (8, 2)], &[1, 2, 3, 4, 5, 6], (8, 8)),
    // 85: 5 portadoras, três com modulador
    algo(&[(6, 1), (7, 2), (8, 3)], &[1, 2, 3, 4, 5], (8, 8)),
    // 86: 4 portadoras, uma com pilha de 4
    algo(&[(5, 1), (6, 5), (7, 6), (8, 7)], &[1, 2, 3, 4], (8, 8)),
    // 87: 3 portadoras com pilhas de 2, 2 e 1
    algo(&[(4, 1), (5, 4), (6, 2), (7, 6), (8, 3)], &[1, 2, 3], (7, 7)),
    // 88: 2 portadoras com pilhas de 3
    algo(&[(3, 1), (4, 3), (5, 4), (6, 2), (7, 6), (8, 7)], &[1, 2], (5, 5)),
];

// ---------------- tabelas do DX7 ----------------

/// Nível de saída 0..99 -> passos (0..127), como o DX7.
fn scale_level(l: u8) -> i32 {
    const LOW: [i32; 20] = [0, 5, 9, 13, 17, 20, 23, 25, 27, 29, 31, 33, 35, 37, 39, 41, 42, 43, 45, 46];
    let l = l.min(99) as i32;
    if l < 20 { LOW[l as usize] } else { 28 + l }
}

/// Escala por tecla (break point), em passos (positivo = mais forte).
fn key_scaling(op: &OpParams, note: u8) -> i32 {
    let bp = op.break_point as i32 + 21;
    let n = note as i32;
    let (dist, depth, curve) = if n < bp {
        (bp - n, op.left_depth as i32, op.left_curve)
    } else {
        (n - bp, op.right_depth as i32, op.right_curve)
    };
    if depth == 0 || dist == 0 {
        return 0;
    }
    let group = (dist + 1) / 3;
    let amount = match curve {
        0 | 3 => (group * depth) >> 5,
        _ => {
            let e = ((2.0f32).powf(group as f32 / 6.0) - 1.0) * depth as f32 / 12.0;
            e.min(127.0) as i32
        }
    }
    .min(127);
    // curvas: 0 -Lin, 1 -Exp, 2 +Exp, 3 +Lin
    if curve < 2 { -amount } else { amount }
}

/// Velocidade (0..127) e sensibilidade (0..7) -> passos de atenuação.
fn velocity_scaling(vel: u8, sens: u8) -> i32 {
    let v = vel.max(1) as f32 / 127.0;
    // 0 dB na velocidade máxima; até ~30 dB (40 passos) na mínima, com sensibilidade 7
    let db = (1.0 - v.powf(0.6)) * 30.0 * sens as f32 / 7.0;
    -(db / 0.75) as i32
}

/// Taxa 0..99 -> passos por segundo (com a escala de velocidade por tecla).
fn rate_steps_per_sec(rate: u8, rate_scaling: u8, note: u8) -> f32 {
    let qr = rate as f32 + rate_scaling as f32 * ((note as f32 / 3.0) - 7.0).max(0.0) / 2.6;
    let qr = qr.min(99.0);
    // 96 dB (128 passos) em ~40 s na taxa 0 e ~3 ms na 99
    128.0 / (40.0 * (-0.0957 * qr).exp())
}

const LFO_PMS: [f32; 8] = [0.0, 0.082, 0.16, 0.26, 0.42, 0.69, 1.2, 2.0]; // semitons em PMD 99
const LFO_AMS: [f32; 4] = [0.0, 0.25, 0.5, 1.0];

// ---------------- vozes ----------------

#[derive(Clone, Copy, Default)]
struct Env {
    level: f32, // passos (0..127+)
    stage: u8,  // 0..3; 4 = terminou
    targets: [f32; 4],
    speeds: [f32; 4],
}

impl Env {
    fn start(&mut self, op: &OpParams, note: u8, sr: f32, retrigger: bool) {
        for k in 0..4 {
            self.targets[k] = scale_level(op.levels[k]) as f32;
            self.speeds[k] = rate_steps_per_sec(op.rates[k], op.rate_scaling, note) / sr;
        }
        if !retrigger {
            self.level = self.targets[3];
        }
        self.stage = 0;
    }

    fn release(&mut self) {
        if self.stage < 3 {
            self.stage = 3;
        }
    }

    #[inline]
    fn tick(&mut self) -> f32 {
        if self.stage < 4 {
            let s = self.stage as usize;
            let t = self.targets[s];
            let mut sp = self.speeds[s];
            if t > self.level {
                // subida do DX7: mais rápida quando o nível está baixo
                if self.level < 40.0 {
                    sp *= 4.0;
                }
                self.level = (self.level + sp).min(t);
            } else {
                self.level = (self.level - sp).max(t);
            }
            if (self.level - t).abs() < 1e-4 && s != 2 {
                self.stage += 1;
            }
        }
        self.level
    }
}

#[derive(Clone, Copy, Default)]
struct PitchEnv {
    level: f32, // semitons
    stage: u8,
    targets: [f32; 4],
    speeds: [f32; 4],
}

impl PitchEnv {
    fn start(&mut self, p: &FmPatch, sr: f32) {
        for k in 0..4 {
            self.targets[k] = (p.pitch_levels[k] as f32 - 50.0) * 48.0 / 50.0;
            // semitons por segundo
            self.speeds[k] = 96.0 / (40.0 * (-0.0957 * p.pitch_rates[k] as f32).exp()) / sr;
        }
        self.level = self.targets[3];
        self.stage = 0;
    }

    #[inline]
    fn tick(&mut self) -> f32 {
        if self.stage < 4 {
            let s = self.stage as usize;
            let t = self.targets[s];
            let sp = self.speeds[s];
            if t > self.level {
                self.level = (self.level + sp).min(t);
            } else {
                self.level = (self.level - sp).max(t);
            }
            if (self.level - t).abs() < 1e-4 && s != 2 {
                self.stage += 1;
            }
        }
        self.level
    }
}

#[derive(Clone, Copy, Default)]
struct Voice {
    active: bool,
    gate: bool,
    note: u8,
    key: u8,
    age: u64,
    phase: [f32; NUM_OPS],
    inc: [f32; NUM_OPS],
    env: [Env; NUM_OPS],
    /// nível fixo de cada operador (saída + tecla + velocidade), em passos
    base: [f32; NUM_OPS],
    out: [f32; NUM_OPS],
    fb_hist: [f32; 2],
    penv: PitchEnv,
    quiet: u32,
    /// DESLIZE do arpejo: quanto falta para a altura da nota (semitons) e quanto cai por quadro
    desl: f32,
    desl_k: f32,
}

#[inline]
fn wave(w: OpWave, ph: f32) -> f32 {
    let ph = ph.rem_euclid(1.0);
    let s = (ph * TAU).sin();
    match w {
        OpWave::Sine => s,
        OpWave::HalfSine => s.max(0.0) * 2.0 - 0.64,
        OpWave::AbsSine => s.abs() * 2.0 - 1.27,
        OpWave::QuarterSine => {
            if ph < 0.25 || (0.5..0.75).contains(&ph) { s.abs() } else { 0.0 }
        }
        OpWave::SquareSine => (s * 3.0).clamp(-1.0, 1.0),
        OpWave::SineFifth => 0.7 * s + 0.3 * (ph * TAU * 1.5).sin(),
    }
}

/// Passos (0..127) -> amplitude linear (cada passo 0,75 dB). No máximo dá 2^1,125 (~2,18),
/// a mesma escala do DX7: um modulador no máximo desloca a fase em ~2,2 ciclos.
#[inline]
fn amp_of(steps: f32) -> f32 {
    if steps <= -40.0 {
        0.0
    } else {
        (2.0f32).powf((steps - 127.0) * 0.75 / 6.0206 + 1.125)
    }
}

/// 4 ou 8 vozes de uma vez (o caminho normal do motor).
#[cfg(target_arch = "x86_64")]
#[path = "fm_simd.rs"]
mod simd;

pub struct KvFm {
    sr: f32,
    pub patch: FmPatch,
    algo: Algo,
    voices: [Voice; MAX_VOICES],
    /// POLIFONIA (1..16)
    pub max_voices: usize,
    clock: u64,
    lfo_phase: f32,
    lfo_sh: f32,
    lfo_delay_left: f32,
    rng: u32,
    pub bend_semis: f32,
    pub mod_wheel: f32,
    /// soma em passos ao nível dos moduladores (OSC CTRL do painel = "brilho")
    pub brightness: f32,
    /// 0 = limpo; 1 = conversor de 12 bits e seno de baixa resolução, como o DX7
    pub grain: f32,
    /// 0 = do patch; 1..88 = troca o algoritmo
    pub algo_override: u8,
    pub sustain: bool,
    sustained: [bool; MAX_VOICES],
    hold_dac: f32,
    /// taxa do host; `sr` = `base_sr` x fator da sobreamostragem
    base_sr: f32,
    /// SOBREAMOSTRAGEM: 1 ou 2 quadros internos por quadro de saída
    os: u8,
    down2: crate::oversample::Down2,
    /// FORMA ESPECTRAL (como as do FM-X do Montage, `espectro.rs`): desligada = a onda da voz
    pub(crate) espectro: crate::espectro::Escolha,
    /// em que operadores: 0 = todos, 1 = só os moduladores, 2 = só as portadoras
    espectro_alvo: u8,
    tab_esp: &'static [f32],
}

impl KvFm {
    pub fn new(sample_rate: f32) -> Self {
        let patch = presets()[0];
        crate::oversample::warm_up();
        Self {
            sr: sample_rate,
            algo: ALGORITHMS[patch.algorithm as usize],
            patch,
            voices: [Voice::default(); MAX_VOICES],
            max_voices: 12,
            clock: 0,
            lfo_phase: 0.0,
            lfo_sh: 0.0,
            lfo_delay_left: 0.0,
            rng: 0x1234_5678,
            bend_semis: 0.0,
            mod_wheel: 0.0,
            brightness: 0.0,
            grain: 0.0,
            algo_override: 0,
            sustain: false,
            sustained: [false; MAX_VOICES],
            hold_dac: 0.0,
            base_sr: sample_rate,
            os: 1,
            down2: Default::default(),
            espectro: Default::default(),
            espectro_alvo: 0,
            tab_esp: crate::espectro::tabelas(),
        }
    }

    /// FORMA ESPECTRAL: `forma` 0 = a onda da voz (como antes), 1..=6 = ALL 1, ALL 2, ODD 1, ODD 2,
    /// RES 1, RES 2; `skirt` 0..7; `res` 0..1; `alvo` 0 = todos, 1 = moduladores, 2 = portadoras.
    pub fn set_espectro(&mut self, forma: u8, skirt: u8, res: f32, alvo: u8) {
        self.espectro = crate::espectro::Escolha::nova(forma, skirt, res);
        self.espectro_alvo = alvo.min(2);
    }

    /// Operadores que leem a forma espectral (máscara de bits).
    fn espectro_ops(&self) -> u8 {
        if !self.espectro.ligada() {
            return 0;
        }
        match self.espectro_alvo {
            1 => !self.algo.carriers,
            2 => self.algo.carriers,
            _ => 0xFF,
        }
    }

    /// SOBREAMOSTRAGEM do FM-X (0 = desligada, 1 e 2 = 2x: medido com kv-aliasing, 4x não limpa
    /// mais que 2x nos sons de fábrica e custa o dobro). Pode mudar tocando: as notas
    /// que soam são reajustadas para a nova taxa (afinação e envelopes continuam iguais).
    pub fn set_oversample(&mut self, level: u8) {
        let os = if level == 0 { 1u8 } else { 2 };
        if os == self.os {
            return;
        }
        let k = self.os as f32 / os as f32;
        for v in self.voices.iter_mut() {
            for i in 0..NUM_OPS {
                v.inc[i] *= k;
                for sp in v.env[i].speeds.iter_mut() {
                    *sp *= k;
                }
            }
            for sp in v.penv.speeds.iter_mut() {
                *sp *= k;
            }
        }
        self.os = os;
        self.sr = self.base_sr * os as f32;
        self.down2.reset();
    }

    pub fn set_patch(&mut self, p: FmPatch) {
        self.patch = p;
        self.update_algo();
    }

    pub fn update_algo(&mut self) {
        let a = if self.algo_override > 0 { self.algo_override - 1 } else { self.patch.algorithm };
        self.algo = ALGORITHMS[(a as usize).min(ALGORITHMS.len() - 1)];
    }

    fn op_freq(&self, op: &OpParams, note: u8, pitch_semis: f32) -> f32 {
        if op.fixed {
            let f = 10f32.powf((op.coarse & 3) as f32 + op.fine as f32 / 100.0 * 0.996);
            f * 2f32.powf(pitch_semis / 12.0 * 0.0) // fixo não segue a tecla
        } else {
            let coarse = if op.coarse == 0 { 0.5 } else { op.coarse as f32 };
            let ratio = coarse * (1.0 + op.fine as f32 / 100.0);
            let n = note as f32 + self.patch.transpose as f32 - 24.0 + pitch_semis;
            let base = 440.0 * 2f32.powf((n - 69.0) / 12.0);
            base * ratio * 2f32.powf((op.detune as f32 - 7.0) * 0.9 / 1200.0)
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        self.clock += 1;
        // mesma tecla: reaproveita a voz (como o DX7)
        let idx = self
            .voices
            .iter()
            .position(|v| v.active && v.key == note)
            .or_else(|| {
                let playing = self.voices.iter().filter(|v| v.active).count();
                if playing >= self.max_voices.clamp(1, MAX_VOICES) {
                    None
                } else {
                    self.voices.iter().position(|v| !v.active)
                }
            })
            .unwrap_or_else(|| {
                // rouba a mais antiga, de preferência já solta
                let mut best = 0;
                let mut key = (true, u64::MAX);
                for (i, v) in self.voices.iter().enumerate().filter(|(_, v)| v.active) {
                    let k = (v.gate, v.age);
                    if k < key {
                        key = k;
                        best = i;
                    }
                }
                best
            });
        let retrigger = self.voices[idx].active;
        let p = self.patch;
        let sr = self.sr;
        let mut v = self.voices[idx];
        v.active = true;
        v.gate = true;
        v.key = note;
        v.note = note;
        v.age = self.clock;
        v.quiet = 0;
        v.desl = 0.0;
        self.sustained[idx] = false;
        v.penv.start(&p, sr);
        for i in 0..NUM_OPS {
            let op = &p.ops[i];
            v.env[i].start(op, note, sr, retrigger);
            let lvl = scale_level(op.output_level) + key_scaling(op, note) + velocity_scaling(velocity, op.vel_sens);
            v.base[i] = lvl as f32;
            v.inc[i] = self.op_freq(op, note, 0.0) / sr;
            if p.osc_sync || !retrigger {
                v.phase[i] = 0.0;
            }
        }
        if !retrigger {
            v.out = [0.0; NUM_OPS];
            v.fb_hist = [0.0; 2];
        }
        self.voices[idx] = v;
        if p.lfo_sync {
            self.lfo_phase = 0.0;
        }
        self.lfo_delay_left = p.lfo_delay as f32 / 99.0 * 4.0;
    }

    pub fn note_off(&mut self, note: u8) {
        for i in 0..MAX_VOICES {
            let v = &mut self.voices[i];
            if v.active && v.gate && v.key == note {
                if self.sustain {
                    self.sustained[i] = true;
                } else {
                    v.gate = false;
                    for e in &mut v.env {
                        e.release();
                    }
                    v.penv.stage = v.penv.stage.max(3);
                }
            }
        }
    }

    /// DESLIZE do arpejo: a última nota tocada começa `semis` semitons longe e chega à altura dela
    /// em uns `t` segundos.
    pub fn desliza(&mut self, semis: f32, t: f32) {
        let k = (-1.0 / (t * self.sr * 0.3)).exp();
        if let Some(v) = self.voices.iter_mut().filter(|v| v.active).max_by_key(|v| v.age) {
            (v.desl, v.desl_k) = (semis, k);
        }
    }

    /// Alguma voz ainda desliza? (O caminho em SIMD não tem o deslize.)
    pub fn desliza_agora(&self) -> bool {
        self.voices.iter().any(|v| v.active && v.desl != 0.0)
    }

    /// Solta uma nota (ou todas) sem olhar o pedal: é o fim de um passo do arpejador. Com o
    /// arpejador, o pedal segura as teclas, e não os passos, como nos outros motores.
    pub fn solta(&mut self, note: Option<u8>) {
        for (v, sus) in self.voices.iter_mut().zip(self.sustained.iter_mut()) {
            if v.active && v.gate && note.is_none_or(|n| v.key == n) {
                *sus = false;
                v.gate = false;
                for e in &mut v.env {
                    e.release();
                }
                v.penv.stage = v.penv.stage.max(3);
            }
        }
    }

    pub fn set_sustain(&mut self, down: bool) {
        self.sustain = down;
        if !down {
            for i in 0..MAX_VOICES {
                if self.sustained[i] {
                    self.sustained[i] = false;
                    let v = &mut self.voices[i];
                    v.gate = false;
                    for e in &mut v.env {
                        e.release();
                    }
                    v.penv.stage = v.penv.stage.max(3);
                }
            }
        }
    }

    pub fn all_notes_off(&mut self) {
        self.sustain = false;
        for v in &mut self.voices {
            v.gate = false;
            for e in &mut v.env {
                e.release();
            }
        }
    }

    /// Teclas que soam e ainda não foram soltas.
    #[cfg(test)]
    pub fn teclas(&self) -> Vec<u8> {
        self.voices.iter().filter(|v| v.active && v.gate).map(|v| v.key).collect()
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    fn lfo(&mut self) -> f32 {
        let p = &self.patch;
        let hz = 0.06 * 1.07f32.powf(p.lfo_speed as f32);
        let prev = self.lfo_phase;
        self.lfo_phase = (self.lfo_phase + hz / self.sr).fract();
        if self.lfo_phase < prev {
            self.rng ^= self.rng << 13;
            self.rng ^= self.rng >> 17;
            self.rng ^= self.rng << 5;
            self.lfo_sh = (self.rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
        }
        let ph = self.lfo_phase;
        let w = match p.lfo_wave {
            0 => 1.0 - 4.0 * (ph - 0.5).abs(), // triângulo
            1 => 1.0 - 2.0 * ph,               // serra descendo
            2 => 2.0 * ph - 1.0,               // serra subindo
            3 => if ph < 0.5 { 1.0 } else { -1.0 },
            4 => (ph * TAU).sin(),
            _ => self.lfo_sh,
        };
        let fade = if self.lfo_delay_left > 0.0 {
            self.lfo_delay_left -= 1.0 / self.sr;
            0.0
        } else {
            1.0
        };
        w * fade
    }

    /// Calcula um quadro estéreo (o FM é mono; sai igual nos dois lados).
    #[inline]
    pub fn render_frame(&mut self) -> [f32; 2] {
        let y = match self.os {
            2 => {
                let x = [self.render_one(), self.render_one()];
                self.down2.run(x)
            }
            _ => self.render_one(),
        };
        [y, y]
    }

    /// Um quadro na taxa interna (`sr`).
    #[inline]
    fn render_one(&mut self) -> f32 {
        let quiet_k = self.os as u32;
        let lfo = self.lfo();
        let p = self.patch;
        let algo = self.algo;
        let pmd = (p.lfo_pmd as f32 / 99.0 + self.mod_wheel).min(1.0);
        let lfo_pitch = lfo * pmd * LFO_PMS[p.lfo_pms as usize & 7];
        let amd = p.lfo_amd as f32 / 99.0;
        let lfo_amp_steps = (lfo * 0.5 + 0.5) * amd * 60.0; // até ~45 dB
        let fb_amt = if p.feedback == 0 { 0.0 } else { PI * 2f32.powf(p.feedback as f32 - 7.0) };
        let grain = self.grain;
        let bend = self.bend_semis;
        let bright = self.brightness;
        let n_car = algo.carriers.count_ones().max(1) as f32;
        let car_gain = 0.14 / n_car.sqrt();
        let (esp, esp_ops, tab) = (self.espectro, self.espectro_ops(), self.tab_esp);
        let mut sum = 0.0f32;
        for v in self.voices.iter_mut() {
            if !v.active {
                continue;
            }
            let mut pe = v.penv.tick();
            if v.desl != 0.0 {
                pe += v.desl;
                v.desl = if v.desl.abs() > 1e-3 { v.desl * v.desl_k } else { 0.0 };
            }
            let pitch_mul = 2f32.powf((pe + lfo_pitch + bend) / 12.0);
            let mut out = [0.0f32; NUM_OPS];
            let mut voice_sum = 0.0;
            let mut env_max = 0.0f32;
            // ordem: do último para o primeiro (moduladores têm número maior)
            for i in (0..NUM_OPS).rev() {
                let op = &p.ops[i];
                let e = v.env[i].tick();
                env_max = env_max.max(e);
                let is_car = algo.carriers >> i & 1 == 1;
                let mut steps = e + v.base[i] - 127.0;
                if !is_car {
                    steps += bright;
                }
                steps -= lfo_amp_steps * LFO_AMS[op.amp_mod_sens as usize & 3];
                let amp = amp_of(steps);
                let ph = v.phase[i];
                let inc = if op.fixed { v.inc[i] } else { v.inc[i] * pitch_mul };
                v.phase[i] = (ph + inc).fract();
                if amp < 1e-5 {
                    out[i] = 0.0;
                    continue;
                }
                let mut m = 0.0;
                let mask = algo.mods[i];
                if mask != 0 {
                    for j in 0..NUM_OPS {
                        if mask >> j & 1 == 1 {
                            m += if j > i { out[j] } else { v.out[j] };
                        }
                    }
                }
                if i == algo.fb.1 as usize && fb_amt > 0.0 {
                    m += fb_amt * (v.fb_hist[0] + v.fb_hist[1]) * 0.5 / TAU;
                }
                let mut s = if esp_ops >> i & 1 == 1 { crate::espectro::onda(tab, &esp, ph + m, inc) } else { wave(op.wave, ph + m) };
                if grain > 0.0 {
                    // seno do DX7: tabela de 12 bits na fase e saída de ~14 bits
                    let q = (s * 8192.0).round() / 8192.0;
                    s += (q - s) * grain;
                }
                let o = s * amp;
                out[i] = o;
                if i == algo.fb.0 as usize {
                    v.fb_hist = [v.fb_hist[1], o];
                }
                if is_car {
                    voice_sum += o;
                }
            }
            // moduladores calculados depois do operador (número menor) usam o valor anterior
            v.out = out;
            sum += voice_sum;
            // voz termina quando todos os envelopes estão no fim e em silêncio
            if !v.gate && env_max < 8.0 {
                v.quiet += 1;
                if v.quiet > 64 * quiet_k {
                    v.active = false;
                }
            } else {
                v.quiet = 0;
            }
        }
        self.saida(sum, car_gain)
    }

    /// A soma das vozes pelo conversor do DX7 (GRAIN).
    #[inline]
    fn saida(&mut self, sum: f32, car_gain: f32) -> f32 {
        let grain = self.grain;
        let mut y = sum * car_gain;
        if grain > 0.0 {
            // conversor do DX7: 12 bits com 3 bits de expoente (mais ruído nos sons fortes)
            let a = y.abs();
            let exp = if a > 0.5 { 0 } else if a > 0.25 { 1 } else if a > 0.125 { 2 } else if a > 0.0625 { 3 } else { 4 };
            let step = 2f32.powf(-(11.0 + exp as f32));
            let q = (y / step).round() * step;
            // e o filtro de saída mais fechado (~12 kHz)
            let k = 1.0 - (-TAU * 12_000.0 / self.sr).exp();
            self.hold_dac += (q - self.hold_dac) * k;
            y += (self.hold_dac - y) * grain;
        }
        y
    }
}

// ---------------- presets próprios do KV ----------------

fn op(coarse: u8, fine: u8, out: u8, rates: [u8; 4], levels: [u8; 4], vel: u8) -> OpParams {
    OpParams { coarse, fine, output_level: out, rates, levels, vel_sens: vel, ..OpParams::default() }
}

/// Sons de fábrica do KV (feitos aqui; não são cópia de nenhum banco).
pub fn presets() -> Vec<FmPatch> {
    let mut v = Vec::new();
    // 1: piano elétrico de "tine" (alg. 5)
    let mut p = FmPatch::default();
    p.set_name("KV Tine EP");
    p.algorithm = 4;
    p.feedback = 6;
    p.ops[0] = op(1, 0, 99, [96, 25, 25, 67], [99, 75, 0, 0], 2);
    p.ops[1] = op(1, 0, 66, [95, 38, 30, 78], [99, 55, 0, 0], 5);
    p.ops[2] = op(1, 0, 95, [95, 20, 20, 50], [99, 95, 0, 0], 2);
    p.ops[3] = op(14, 0, 62, [95, 52, 30, 60], [99, 0, 0, 0], 7);
    p.ops[4] = op(1, 0, 95, [95, 20, 20, 50], [99, 95, 0, 0], 2);
    p.ops[5] = op(1, 0, 60, [95, 36, 25, 50], [99, 60, 0, 0], 6);
    p.ops[4].detune = 10;
    p.ops[2].detune = 4;
    v.push(p);
    // 2: baixo sólido (alg. 1)
    let mut p = FmPatch::default();
    p.set_name("KV Solid Bass");
    p.algorithm = 0;
    p.feedback = 7;
    p.ops[0] = op(0, 0, 99, [99, 40, 20, 70], [99, 85, 70, 0], 2);
    p.ops[1] = op(0, 0, 80, [99, 55, 30, 70], [99, 70, 50, 0], 4);
    p.ops[2] = op(1, 0, 70, [99, 60, 30, 70], [99, 60, 0, 0], 3);
    p.ops[3] = op(1, 0, 75, [99, 50, 30, 70], [99, 60, 0, 0], 4);
    p.ops[4] = op(2, 0, 60, [99, 60, 30, 70], [99, 50, 0, 0], 3);
    p.ops[5] = op(1, 0, 70, [99, 70, 30, 70], [99, 40, 0, 0], 3);
    v.push(p);
    // 3: sino (alg. 5, razões não inteiras)
    let mut p = FmPatch::default();
    p.set_name("KV Glass Bell");
    p.algorithm = 4;
    p.feedback = 3;
    p.ops[0] = op(1, 0, 95, [99, 30, 20, 30], [99, 60, 0, 0], 3);
    p.ops[1] = op(3, 50, 75, [99, 25, 20, 30], [99, 50, 0, 0], 5);
    p.ops[2] = op(2, 0, 85, [99, 28, 20, 30], [99, 55, 0, 0], 3);
    p.ops[3] = op(7, 7, 65, [99, 22, 20, 30], [99, 40, 0, 0], 5);
    p.ops[4] = op(4, 0, 80, [99, 26, 20, 30], [99, 50, 0, 0], 3);
    p.ops[5] = op(11, 0, 55, [99, 30, 20, 30], [99, 30, 0, 0], 6);
    v.push(p);
    // 4: metais (alg. 22, oito operadores no 37)
    let mut p = FmPatch::default();
    p.set_name("KV Brass 8op");
    p.algorithm = 36;
    p.feedback = 6;
    for (i, c) in [1u8, 1, 1, 2, 1, 1, 1, 2].iter().enumerate() {
        let carrier = i == 0 || i == 4;
        p.ops[i] = op(*c, 0, if carrier { 95 } else { 72 }, [60, 40, 30, 55], [99, 90, 88, 0], if carrier { 2 } else { 5 });
        p.ops[i].detune = [7, 9, 5, 7, 6, 8, 7, 7][i];
    }
    p.pitch_rates = [80, 60, 99, 99];
    p.pitch_levels = [46, 50, 50, 50];
    v.push(p);
    // 5: pad de 8 operadores (alg. 33)
    let mut p = FmPatch::default();
    p.set_name("KV Wide Pad");
    p.algorithm = 32;
    p.feedback = 4;
    p.lfo_speed = 30;
    p.lfo_pmd = 6;
    for i in 0..8 {
        let carrier = i == 0 || i == 4;
        p.ops[i] = op(if i % 4 == 3 { 2 } else { 1 }, 0, if carrier { 92 } else { 46 }, [35, 30, 30, 40], [99, 95, 92, 0], 1);
        p.ops[i].detune = if i < 4 { 5 } else { 9 };
        p.ops[i].wave = OpWave::Sine;
    }
    v.push(p);
    // 6: órgão FM (alg. 34, quatro pares)
    let mut p = FmPatch::default();
    p.set_name("KV FM Organ");
    p.algorithm = 33;
    for (i, c) in [1u8, 1, 2, 2, 4, 4, 8, 8].iter().enumerate() {
        let carrier = i % 2 == 0;
        p.ops[i] = op(*c, 0, if carrier { [95, 0, 88, 0, 82, 0, 76, 0][i] } else { 40 }, [99, 99, 99, 90], [99, 99, 99, 0], 0);
    }
    v.push(p);
    // 7: marimba (alg. 7)
    let mut p = FmPatch::default();
    p.set_name("KV Marimba");
    p.algorithm = 6;
    p.ops[0] = op(1, 0, 97, [99, 36, 30, 50], [99, 0, 0, 0], 3);
    p.ops[1] = op(4, 0, 70, [99, 70, 30, 50], [99, 0, 0, 0], 6);
    p.ops[2] = op(1, 0, 80, [99, 34, 30, 50], [99, 0, 0, 0], 3);
    p.ops[3] = op(10, 0, 50, [99, 80, 30, 50], [99, 0, 0, 0], 6);
    p.ops[4] = op(3, 0, 50, [99, 60, 30, 50], [99, 0, 0, 0], 5);
    p.ops[5] = op(1, 0, 0, [99, 99, 99, 99], [0, 0, 0, 0], 0);
    v.push(p);
    // 8: init
    let mut p = FmPatch::default();
    p.set_name("KV Init 8op");
    v.push(p);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(fm: &mut KvFm, n: usize) -> Vec<f32> {
        (0..n).map(|_| fm.render_frame()[0]).collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    #[test]
    fn init_voice_is_a_sine_at_pitch() {
        let mut fm = KvFm::new(48_000.0);
        fm.set_patch(presets()[7]);
        fm.note_on(69, 127);
        let x = render(&mut fm, 48_000);
        let mut c = 0;
        for i in 1..x.len() {
            if x[i - 1] < 0.0 && x[i] >= 0.0 {
                c += 1;
            }
        }
        assert!((438..=441).contains(&c), "{c} ciclos");
        assert!(rms(&x[4800..]) > 0.1);
    }

    #[test]
    fn algoritmos_todos_diferentes_e_sem_operador_perdido() {
        assert_eq!(ALGORITHMS.len(), 88);
        for (i, a) in ALGORITHMS.iter().enumerate() {
            for (j, b) in ALGORITHMS[..i].iter().enumerate() {
                let igual = a.mods == b.mods && a.carriers == b.carriers && a.fb == b.fb;
                assert!(!igual, "algoritmos {} e {} iguais", j + 1, i + 1);
            }
            assert!(a.carriers != 0, "algoritmo {} sem portadora", i + 1);
            if i >= 40 {
                // os novos: cada operador sai no som ou modula outro, e modulador > modulado
                let moduladores = a.mods.iter().fold(0u8, |m, x| m | x);
                assert_eq!(moduladores | a.carriers, 0xFF, "algoritmo {}", i + 1);
                for (t, &m) in a.mods.iter().enumerate() {
                    assert!(m & ((2u8 << t) - 1) == 0, "algoritmo {}: modulador abaixo do operador {}", i + 1, t + 1);
                }
            }
        }
    }

    /// Um acorde de 2 segundos com a forma espectral `forma`.
    fn com_espectro(forma: u8, skirt: u8, res: f32, alvo: u8, alg: u8) -> Vec<f32> {
        let mut fm = KvFm::new(48_000.0);
        fm.set_patch(presets()[1]);
        fm.algo_override = alg;
        fm.update_algo();
        fm.set_espectro(forma, skirt, res, alvo);
        for n in [48, 55, 64] {
            fm.note_on(n, 100);
        }
        render(&mut fm, 48_000)
    }

    #[test]
    fn forma_espectral_desligada_e_o_som_de_antes() {
        let antes = com_espectro(0, 0, 0.0, 0, 0);
        for (sk, res, alvo) in [(7, 1.0, 0), (3, 0.4, 1), (0, 0.0, 2)] {
            let x = com_espectro(0, sk, res, alvo, 0);
            assert!(x.iter().zip(&antes).all(|(a, b)| a.to_bits() == b.to_bits()));
        }
    }

    #[test]
    fn formas_espectrais_mudam_o_som_e_ficam_finitas() {
        let antes = com_espectro(0, 0, 0.0, 0, 0);
        for forma in 1..=6u8 {
            for alvo in 0..3u8 {
                let x = com_espectro(forma, 4, 0.5, alvo, 0);
                assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0), "forma {forma} alvo {alvo}");
                let dif: f32 = x.iter().zip(&antes).map(|(a, b)| (a - b).abs()).sum();
                assert!(dif > 1.0, "forma {forma} alvo {alvo} não mudou o som");
            }
        }
        // nos 88 algoritmos, com todas as formas
        for alg in 1..=88u8 {
            let x = com_espectro(1 + alg % 6, alg % 8, (alg % 5) as f32 / 4.0, alg % 3, alg);
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0), "algoritmo {alg}");
        }
    }

    #[test]
    fn all_na_portadora_soa_mais_brilhante_que_o_seno() {
        // só portadoras (algoritmo 39, aditivo): ALL 1 com saia aberta tem mais agudos
        let seno = com_espectro(0, 0, 0.0, 0, 39);
        let all = com_espectro(1, 7, 0.0, 2, 39);
        let agudo = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).sum::<f32>() / x.iter().map(|v| v.abs()).sum::<f32>();
        assert!(agudo(&all[4800..]) > 1.5 * agudo(&seno[4800..]));
    }

    #[test]
    fn all_presets_and_algorithms_are_finite_and_release() {
        let mut fm = KvFm::new(48_000.0);
        for p in presets() {
            for a in 0..ALGORITHMS.len() as u8 {
                fm.set_patch(p);
                fm.algo_override = a + 1;
                fm.update_algo();
                fm.grain = (a % 2) as f32;
                for n in [36, 60, 84] {
                    fm.note_on(n, 100);
                }
                let x = render(&mut fm, 2400);
                assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0), "{} alg {}", p.name(), a + 1);
                for n in [36, 60, 84] {
                    fm.note_off(n);
                }
            }
        }
        fm.algo_override = 0;
        fm.set_patch(presets()[0]);
        render(&mut fm, 48_000 * 12);
        assert_eq!(fm.active_voices(), 0, "vozes não terminaram");
    }

    #[test]
    fn brightness_adds_harmonics() {
        let bright = |b: f32| {
            let mut fm = KvFm::new(48_000.0);
            fm.set_patch(presets()[3]); // metais: moduladores sustentados
            fm.brightness = b;
            fm.note_on(60, 100);
            let x = render(&mut fm, 9600);
            let d: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
            rms(&d[2400..]) / rms(&x[2400..])
        };
        eprintln!("brilho -12: {:.4}  0: {:.4}  +12: {:.4}", bright(-12.0), bright(0.0), bright(12.0));
        assert!(bright(12.0) > bright(-12.0) * 1.3);
    }

    #[test]
    fn velocity_changes_level() {
        let lvl = |vel: u8| {
            let mut fm = KvFm::new(48_000.0);
            fm.set_patch(presets()[0]);
            fm.note_on(60, vel);
            rms(&render(&mut fm, 4800))
        };
        assert!(lvl(127) > lvl(30) * 1.5);
    }

    #[test]
    fn parses_bank_and_single_voice() {
        // banco montado a partir dos presets (OP1..OP6 voltam ao lugar)
        let mut bank = vec![0xF0, 0x43, 0x00, 0x09, 0x20, 0x00];
        let mut data = vec![0u8; 4096];
        for k in 0..32 {
            let v = &mut data[k * 128..k * 128 + 128];
            for o in 0..6 {
                let d = &mut v[o * 17..o * 17 + 17];
                d[0] = 90 - o as u8;
                d[14] = 50 + o as u8; // nível de saída do OP(6-o)
                d[15] = (2 << 1) | 0;
                d[12] = 7 << 3;
            }
            v[110] = (k % 32) as u8;
            v[111] = 5 | (1 << 3);
            v[117] = 24;
            v[118..128].copy_from_slice(format!("VOZ {k:02}    ").as_bytes()[..10].try_into().unwrap());
        }
        bank.extend_from_slice(&data);
        bank.push(0);
        bank.push(0xF7);
        let pats = parse_syx(&bank).unwrap();
        assert_eq!(pats.len(), 32);
        assert_eq!(pats[3].algorithm, 3);
        assert_eq!(pats[3].feedback, 5);
        assert_eq!(pats[3].name(), "VOZ 03");
        assert_eq!(pats[0].ops[5].output_level, 50); // primeiro do arquivo = OP6
        assert_eq!(pats[0].ops[0].output_level, 55);
        assert_eq!(pats[0].ops[0].coarse, 2);
        // ida e volta pelo formato aberto
        let mut single = vec![0xF0, 0x43, 0x00, 0x00, 0x01, 0x1B];
        let mut u = vec![0u8; 155];
        u[16] = 77; // OP6 nível
        u[5 * 21 + 16] = 88; // OP1 nível
        u[134] = 21;
        u[145..155].copy_from_slice(b"UNICA     ");
        single.extend_from_slice(&u);
        single.extend_from_slice(&[0, 0xF7]);
        let one = parse_syx(&single).unwrap();
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].ops[5].output_level, 77);
        assert_eq!(one[0].ops[0].output_level, 88);
        assert_eq!(one[0].algorithm, 21);
        assert_eq!(one[0].name(), "UNICA");
        assert!(parse_syx(b"nada").is_err());
    }

    #[test]
    fn grain_adds_quantization_noise() {
        let mut a = KvFm::new(48_000.0);
        let mut b = KvFm::new(48_000.0);
        a.set_patch(presets()[7]);
        b.set_patch(presets()[7]);
        b.grain = 1.0;
        a.note_on(60, 20);
        b.note_on(60, 20);
        let (x, y) = (render(&mut a, 4800), render(&mut b, 4800));
        let diff: Vec<f32> = x.iter().zip(&y).map(|(p, q)| p - q).collect();
        assert!(rms(&diff) > 1e-5);
    }
}
