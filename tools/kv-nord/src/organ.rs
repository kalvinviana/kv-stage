//! Órgão de rodas fonográficas (B3) modelado, com Leslie.
//!
//! - 91 rodas com a afinação real das engrenagens do Hammond (não é temperamento igual
//!   perfeito), forma de onda quase senoidal com os harmônicos das rodas graves.
//! - Cada tecla tem 9 contatos (um por drawbar) que fecham em instantes um pouco diferentes e
//!   "quicam" ao fechar: é isso que faz o clique das teclas (diferente a cada nota).
//! - Vazamento: cada contato também pega um pouco das rodas vizinhas.
//! - Percussão (2ª/3ª, rápida/lenta, normal/suave), só dispara com todas as teclas soltas
//!   e "rouba" o drawbar 1'.
//! - Vibrato/chorus do scanner (V1-V3, C1-C3).
//! - Pré-amplificador com saturação e Leslie (corneta + tambor, Doppler, aceleração diferente
//!   de cada rotor, dois microfones).

use crate::irconv::{IrKey, IrKind, IrSlot};
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OrganModel {
    /// rodas fonográficas
    B3,
    /// Vox Continental: divisores, onda quadrada filtrada (som "reedy" macio)
    Vox,
    /// Farfisa Compact: pulsos estreitos, brilhante e fino
    Farfisa,
    /// tubos: principal/flautas (senoidal, "chiff" no ataque, ar)
    Pipe1,
    /// tubos: palhetas e cheio (mais harmônicos)
    Pipe2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scanner {
    Off,
    V1,
    V2,
    V3,
    C1,
    C2,
    C3,
}

/// Engrenagens do Hammond (motor a 20 voltas/s): razão por nota (C..B).
const GEAR: [f64; 12] = [
    85.0 / 104.0,
    71.0 / 82.0,
    67.0 / 73.0,
    105.0 / 108.0,
    103.0 / 100.0,
    84.0 / 77.0,
    74.0 / 64.0,
    98.0 / 80.0,
    96.0 / 74.0,
    88.0 / 64.0,
    67.0 / 46.0,
    108.0 / 70.0,
];
const WHEELS: usize = 91;
/// semitons de cada drawbar em relação ao 8'
const FOOT: [i32; 9] = [-12, 7, 0, 12, 19, 24, 28, 31, 36];
/// tecla mais grave do manual (C2 = MIDI 36) usa a roda 13 no 8'
const LOW_KEY: i32 = 36;

fn wheel_freq(w: usize) -> f64 {
    // w = 0..90 (roda 1..91)
    let oct = w / 12;
    let teeth = 2f64 * 2f64.powi(oct as i32);
    20.0 * GEAR[w % 12] * teeth
}

fn rnd(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(2_654_435_761) ^ b.wrapping_mul(0x85EB_CA6B) ^ 0x27d4_eb2f;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x as f32 / u32::MAX as f32
}

#[derive(Clone, Copy, Default)]
struct Contact {
    wheel: u8,
    /// amostras até fechar
    wait: i32,
    /// amostras de "quique" depois de fechar
    bounce: i32,
    closed: bool,
    level: f32,
}

#[derive(Clone)]
struct Key {
    down: bool,
    contacts: [Contact; 9],
    /// 1 enquanto abre (soltar também tem pequeno clique)
    releasing: i32,
}

pub struct KvOrgan {
    sr: f32,
    pub model: OrganModel,
    /// fase de cada "tubo/divisor" (modelos sem rodas), filtro e desafinação própria
    ph: Vec<f32>,
    inc: Vec<f32>,
    wlp: Vec<f32>,
    chiff: Vec<f32>,
    // rodas: fasores (cos, sin) e passo de rotação
    re: Vec<f32>,
    im: Vec<f32>,
    rot_c: Vec<f32>,
    rot_s: Vec<f32>,
    /// eixo de cada nota (as rodas de uma nota giram juntas): cos, sin, passo cos, passo sin
    eixo: [[f32; 12]; 4],
    /// REALISMO: roda fora de centro (volume no passo do eixo) e 2º harmônico, medidos
    torta: Vec<f32>,
    h2_real: Vec<f32>,
    wheel_level: Vec<f32>,
    h2: Vec<f32>,
    h3: Vec<f32>,
    bus: Vec<f32>,
    keys: Vec<Key>,
    renorm: u32,
    bend: f32,
    pub drawbars: [f32; 9],
    pub percussion: bool,
    pub perc_third: bool,
    pub perc_fast: bool,
    pub perc_soft: bool,
    pub scanner: Scanner,
    pub rotary: bool,
    pub rotary_fast: bool,
    /// 0..1 saturação do pré
    pub drive: f32,
    /// 0..1 clique das teclas
    pub click: f32,
    /// EDITAR (0,5 = original)
    pub leak: f32,
    pub perc_level: f32,
    pub perc_decay: f32,
    /// Leslie: velocidades (Hz), aceleração, corneta x tambor, microfones (abertura)
    pub leslie_slow: f32,
    pub leslie_fast: f32,
    pub leslie_accel: f32,
    pub leslie_balance: f32,
    pub leslie_mics: f32,
    perc_env: f32,
    perc_mul: f32,
    keys_down: usize,
    // scanner
    sc_buf: Vec<f32>,
    sc_w: usize,
    sc_ph: f32,
    sc_lp: f32,
    // pré
    pre_hp: f32,
    pre_x1: f32,
    // Leslie
    horn_speed: f32,
    drum_speed: f32,
    horn_ph: f32,
    drum_ph: f32,
    lp1: f32,
    lp2: f32,
    horn_buf: Vec<f32>,
    drum_buf: Vec<f32>,
    lw: usize,
    horn_lp: [f32; 2],
    refl: Vec<f32>,
    rw: usize,
    rng: u32,
    /// teclas que ainda soam (bit = nota): o laço das teclas pula as paradas sem olhar
    /// os 9 contatos de cada uma das 128 teclas a cada amostra
    live: u128,
    /// cache: ganho de cada drawbar (9 potências por amostra antes)
    bar_key: [f32; 9],
    bar_gain: [f32; 9],
    /// cache do pré: (drive) -> (tanh(0,08·drive), g^0,65)
    pre_key: f32,
    /// pré-amplificador sobreamostrado 4x (SOBREAMOSTRAGEM)
    pre_os: crate::oversample::Os4,
    pub oversample: bool,
    pre_c: (f64, f32),
    /// cache do Leslie: (aceleração) -> coeficientes de aceleração [corneta sobe, desce, tambor sobe, desce]
    les_key: f32,
    les_k: [f32; 4],
    /// coeficiente do divisor de 800 Hz (fixo pela taxa)
    les_xover: f32,
    /// atrasos das reflexões (amostras), fixos pela taxa
    refl_taps: [usize; 4],
    /// IR da caixa Leslie (microfones + sala): 0 = modelado, 1 = fábrica, 2.. = arquivo
    leslie_ir: usize,
    les_ir: IrSlot,
    ir_tick: u32,
    /// REALISMO (0 = o órgão de antes, bit a bit)
    realismo: f32,
    /// uma volta de cada tubo (registro suave, registro cheio), de gravações: 2 x WHEELS x TAB
    tab: Vec<f32>,
    /// volume próprio de cada tubo ou roda, andando devagar
    anda: Vec<f32>,
    anda_t: u32,
    /// parte "de lado" dos tubos (cada um está num lugar da fachada)
    lado: f32,
    /// corneta: ressonância e corte do driver
    corn_c: [[f32; 5]; 2],
    corn_z: [[[f32; 2]; 2]; 2],
    corn_lp: [[f32; CAMINHOS.len()]; 2],
    girando: Girando,
}

/// O que girou no último bloco de uma camada do órgão (só gira o que está em uso).
#[derive(Clone, Copy, Default)]
struct Girando {
    rodas: bool,
    divisores: bool,
    scanner: bool,
    leslie: bool,
}

/// tamanho da volta de cada tubo
const TAB: usize = 1024;
/// parciais medidos nas gravações (`tubo_analise.py`): 2 registros x 21 notas x 24 parciais
static TUBO: &[u8] = include_bytes!("tubo_data.bin");
/// Corneta com o REALISMO: o som direto e os que batem dentro da caixa. (atraso em ms, fase da
/// volta, ganho): cada um chega de um lado, com o seu Doppler.
const CAMINHOS: [(f32, f32, f32); 5] = [(1.0, 0.0, 1.0), (1.75, 0.31, 0.42), (2.6, 0.63, -0.33), (3.7, 0.47, 0.26), (5.3, 0.82, -0.2)];

fn tabelas(sr: f32) -> Vec<f32> {
    let v: Vec<f32> = TUBO.chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])).collect();
    let seno: Vec<f32> = (0..TAB).map(|i| (TAU * i as f32 / TAB as f32).sin()).collect();
    let mut t = vec![0f32; 2 * WHEELS * TAB];
    for reg in 0..2 {
        for w in 0..WHEELS {
            // roda w = nota MIDI 24 + w; as medidas vão de 36 a 96, de 3 em 3
            let x = ((w as f32 - 12.0) / 3.0).clamp(0.0, 19.999);
            let (i, fr) = (x as usize, x.fract());
            let f = 32.703_2 * 2f32.powf(w as f32 / 12.0);
            let o = &mut t[(reg * WHEELS + w) * TAB..][..TAB];
            for h in 1..=24usize {
                if f * h as f32 > sr * 0.42 {
                    break;
                }
                // o microfone da gravação perde o fundo da igreja: devolve até 5 dB abaixo de 130 Hz
                let grave = 1.0 + 0.8 * ((130.0 - f * h as f32) / 90.0).clamp(0.0, 1.0);
                let a = grave * v[(reg * 21 + i) * 24 + h - 1] * (1.0 - fr) + grave * v[(reg * 21 + i + 1) * 24 + h - 1] * fr;
                // fase fixa por parcial: sem ela todos somam no mesmo instante e viram um pulso
                let p = (rnd(h as u32, 41) * TAB as f32) as usize;
                for (k, y) in o.iter_mut().enumerate() {
                    *y += a * seno[(k * h + p) % TAB];
                }
            }
        }
    }
    t
}

fn pico(sr: f32, f: f32, q: f32, db: f32) -> [f32; 5] {
    let (w, a) = (TAU * f / sr, 10f32.powf(db / 40.0));
    let (c, al) = (w.cos(), w.sin() / (2.0 * q));
    let a0 = 1.0 + al / a;
    [(1.0 + al * a) / a0, -2.0 * c / a0, (1.0 - al * a) / a0, -2.0 * c / a0, (1.0 - al / a) / a0]
}

impl KvOrgan {
    pub fn new(sample_rate: f32) -> Self {
        let sr = sample_rate;
        let mut o = Self {
            sr,
            model: OrganModel::B3,
            ph: (0..WHEELS).map(|w| rnd(w as u32, 11)).collect(),
            inc: vec![0.0; WHEELS],
            wlp: vec![0.0; WHEELS],
            chiff: vec![0.0; WHEELS],
            re: vec![0.0; WHEELS],
            im: vec![0.0; WHEELS],
            rot_c: vec![1.0; WHEELS],
            rot_s: vec![0.0; WHEELS],
            eixo: [[1.0; 12], [0.0; 12], [1.0; 12], [0.0; 12]],
            torta: vec![0.0; WHEELS],
            h2_real: vec![0.0; WHEELS],
            wheel_level: vec![1.0; WHEELS],
            h2: vec![0.0; WHEELS],
            h3: vec![0.0; WHEELS],
            bus: vec![0.0; WHEELS],
            keys: vec![Key { down: false, contacts: [Contact::default(); 9], releasing: 0 }; 128],
            renorm: 0,
            bend: 1.0,
            drawbars: [8.0, 8.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
            percussion: false,
            perc_third: false,
            perc_fast: true,
            perc_soft: false,
            scanner: Scanner::Off,
            rotary: true,
            rotary_fast: false,
            drive: 0.2,
            click: 1.0,
            leak: 0.5,
            perc_level: 0.5,
            perc_decay: 0.5,
            leslie_slow: 0.83,
            leslie_fast: 6.7,
            leslie_accel: 0.5,
            leslie_balance: 0.5,
            leslie_mics: 0.5,
            perc_env: 0.0,
            perc_mul: 1.0,
            keys_down: 0,
            sc_buf: vec![0.0; (sr * 0.004) as usize + 8],
            sc_w: 0,
            sc_ph: 0.0,
            sc_lp: 0.0,
            pre_hp: 0.0,
            pre_x1: 0.0,
            horn_speed: 0.8,
            drum_speed: 0.7,
            horn_ph: 0.0,
            drum_ph: 0.3,
            lp1: 0.0,
            lp2: 0.0,
            horn_buf: vec![0.0; (sr * 0.01) as usize],
            drum_buf: vec![0.0; (sr * 0.01) as usize],
            lw: 0,
            horn_lp: [0.0; 2],
            refl: vec![0.0; (sr * 0.03) as usize],
            rw: 0,
            rng: 0xACE1_2468,
            live: 0,
            bar_key: [f32::NAN; 9],
            bar_gain: [0.0; 9],
            pre_key: f32::NAN,
            pre_os: crate::oversample::Os4::default(),
            oversample: false,
            pre_c: (0.0, 1.0),
            les_key: f32::NAN,
            les_k: [0.0; 4],
            les_xover: 1.0 - (-TAU * 800.0 / sr).exp(),
            refl_taps: [7.3f32, 13.1, 9.7, 17.9].map(|d| (d * (sr / 1000.0)) as usize),
            leslie_ir: 0,
            les_ir: IrSlot::new(sr),
            ir_tick: 0,
            realismo: 0.0,
            tab: tabelas(sr),
            anda: vec![0.0; WHEELS],
            anda_t: 0,
            lado: 0.0,
            corn_c: [pico(sr, 1900.0, 0.9, 4.5), pico(sr, 7000.0, 0.7, -7.0)],
            corn_z: [[[0.0; 2]; 2]; 2],
            corn_lp: [[0.0; CAMINHOS.len()]; 2],
            girando: Girando::default(),
        };
        for w in 0..WHEELS {
            // fase inicial aleatória (as rodas giram sempre)
            let p = rnd(w as u32, 7) * TAU;
            o.re[w] = p.cos();
            o.im[w] = p.sin();
            // nível de cada roda: leve variação e o "taper" do Hammond (agudos mais baixos)
            let t = w as f32 / 90.0;
            o.wheel_level[w] = (1.0 - 0.35 * t * t) * (1.0 + 0.12 * (rnd(w as u32, 3) - 0.5));
            // rodas graves (1..12) não são senoides puras
            o.h2[w] = if w < 12 { 0.03 } else { 0.006 };
            o.h3[w] = if w < 12 { 0.09 } else { 0.012 * (1.0 - t) };
            // medido (docs/realismo.md): bandas laterais de -48 a -27 dB nas rodas de muitos
            // dentes; 2º harmônico de -32 dB no Dó 5 a -42 dB no Mi 7
            o.torta[w] = (0.008 + 0.055 * rnd(w as u32, 31).powi(2)) * ((w / 12) as f32 / 4.0).min(1.0);
            o.h2_real[w] = if w < 12 { 0.03 } else { (0.025 * 2f32.powf((48.0 - w as f32) / 17.0)).clamp(0.007, 0.03) };
        }
        o.retune();
        o
    }

    fn retune(&mut self) {
        for (n, g) in GEAR.iter().enumerate() {
            let a = TAU * 20.0 * *g as f32 * self.bend / self.sr;
            (self.eixo[2][n], self.eixo[3][n]) = (a.cos(), a.sin());
        }
        for w in 0..WHEELS {
            // divisores e tubos: temperamento igual; cada tubo levemente desafinado
            let et = 32.703_2 * 2f32.powf(w as f32 / 12.0);
            let mut det = 1.0 + 0.0006 * (rnd(w as u32, 13) - 0.5);
            if self.realismo > 0.0 {
                det = match self.model {
                    // um oscilador por nota da escala e divisores: as oitavas têm a mesma desafinação
                    OrganModel::Vox | OrganModel::Farfisa => 1.0 + 0.003 * self.realismo * (rnd((w % 12) as u32, 17) - 0.5),
                    // cada tubo é um instrumento: até 3 cents
                    _ => 1.0 + 0.0035 * self.realismo * (rnd(w as u32, 13) - 0.5),
                };
            }
            self.inc[w] = (et * det * self.bend / self.sr).min(0.45);
            let f = (wheel_freq(w) as f32 * self.bend).min(self.sr * 0.45);
            let a = TAU * f / self.sr;
            self.rot_c[w] = a.cos();
            self.rot_s[w] = a.sin();
        }
    }

    pub fn set_realismo(&mut self, v: f32) {
        if v != self.realismo {
            self.realismo = v;
            self.retune();
        }
    }

    /// O modelo muda a desafinação própria de cada nota (só com o REALISMO).
    pub fn set_model(&mut self, m: OrganModel) {
        if m != self.model {
            self.model = m;
            if self.realismo > 0.0 {
                self.retune();
            }
        }
    }

    /// De 64 em 64 amostras: o volume de cada tubo anda um pouco (vento) e os divisores de uma
    /// mesma nota ficam presos na fase.
    fn vida(&mut self) {
        self.anda_t += 1;
        if self.anda_t < 64 {
            return;
        }
        self.anda_t = 0;
        let mut rng = self.rng;
        for a in self.anda.iter_mut() {
            rng ^= rng << 13;
            rng ^= rng >> 17;
            rng ^= rng << 5;
            *a = *a * 0.996 + (rng as f32 / u32::MAX as f32 - 0.5) * 0.18;
        }
        self.rng = rng;
        if matches!(self.model, OrganModel::Vox | OrganModel::Farfisa) {
            for w in 12..WHEELS {
                self.ph[w] = (2.0 * self.ph[w - 12]).fract();
            }
        }
    }

    pub fn set_bend_cents(&mut self, c: f32) {
        let b = 2f32.powf(c / 1200.0);
        if (b - self.bend).abs() > 1e-6 {
            self.bend = b;
            self.retune();
        }
    }

    fn wheel_for(key: i32, bar: usize) -> usize {
        let mut w = 12 + (key - LOW_KEY) + FOOT[bar];
        while w > 90 {
            w -= 12; // "foldback" no topo
        }
        while w < 0 {
            w += 12;
        }
        w as usize
    }

    pub fn note_on(&mut self, note: u8) {
        let k = i32::from(note).clamp(LOW_KEY - 12, LOW_KEY + 60 + 12);
        let sr = self.sr;
        let first = self.keys_down == 0;
        let key = &mut self.keys[note as usize & 127];
        if key.down {
            return;
        }
        key.down = true;
        key.releasing = 0;
        self.live |= 1u128 << (note & 127);
        self.rng = self.rng.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let seed = self.rng;
        for (b, c) in key.contacts.iter_mut().enumerate() {
            c.wheel = Self::wheel_for(k, b) as u8;
            // os 9 contatos fecham espalhados em ~0,5-3 ms, cada vez de um jeito
            c.wait = (sr * 0.0004 + rnd(seed, b as u32) * sr * 0.0026) as i32;
            c.bounce = (sr * 0.0006 * rnd(seed, 20 + b as u32)) as i32;
            if self.realismo > 0.0 && self.model == OrganModel::B3 {
                // medido: o clique dura de 8 a 16 ms, não 4
                c.wait = (sr * (0.0004 + 0.0075 * rnd(seed, b as u32).powf(1.4))) as i32;
                c.bounce = (sr * (0.002 + 0.006 * rnd(seed, 20 + b as u32))) as i32;
            }
            if !c.closed {
                c.level = 0.0;
            }
            c.closed = false;
        }
        self.keys_down += 1;
        // percussão: o envelope (único) só dispara se todas as teclas estavam soltas; ela soa
        // em todas as teclas abaixadas enquanto decai (como no B3)
        if self.percussion && first {
            self.perc_env = if self.perc_soft { 0.5 } else { 1.0 };
            let t = if self.perc_fast { 0.25 } else { 1.0 } * 2f32.powf((self.perc_decay - 0.5) * 2.0);
            self.perc_mul = (-6.9 / (t * self.sr)).exp();
        }
    }

    /// Solta todas as notas.
    pub fn all_notes_off(&mut self) {
        for n in 0..128 {
            self.note_off(n);
        }
    }

    pub fn note_off(&mut self, note: u8) {
        let key = &mut self.keys[note as usize & 127];
        if !key.down {
            return;
        }
        key.down = false;
        key.releasing = (self.sr * 0.002) as i32;
        self.keys_down = self.keys_down.saturating_sub(1);
    }

    pub fn active(&self) -> bool {
        self.keys.iter().any(|k| k.down || k.releasing > 0 || k.contacts.iter().any(|c| c.level > 0.0))
    }

    #[inline]
    fn drawbar_gain(d: f32) -> f32 {
        if d <= 0.01 {
            0.0
        } else {
            10f32.powf((d - 8.0) * 3.0 / 20.0)
        }
    }

    #[inline]
    fn noise(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }

    /// Começo do bloco, com as camadas A e B: num órgão de verdade as duas são o mesmo gerador, o
    /// mesmo scanner e a mesma Leslie. O que uma camada passa a usar entra na fase em que já está na
    /// outra; sem isso, a mesma nota nas duas somava ou se cancelava conforme a hora em que a segunda
    /// foi ligada. Só acerta quem estava parado: o que já gira nas duas segue junto sozinho.
    pub fn acerta_fases(a: &mut Self, b: &mut Self, soa: [bool; 2]) {
        let (antes_a, antes_b) = (a.girando, b.girando);
        a.girando = a.vai_girar(soa[0]);
        b.girando = b.vai_girar(soa[1]);
        let (ga, gb) = (a.girando, b.girando);
        let mut acerta = |agora: bool, antes_a: bool, antes_b: bool, copia: fn(&mut Self, &Self)| {
            if agora && !(antes_a && antes_b) {
                // a que já girava manda; se nenhuma girava, manda a A
                if antes_b {
                    copia(a, b);
                } else {
                    copia(b, a);
                }
            }
        };
        acerta(ga.rodas && gb.rodas, antes_a.rodas, antes_b.rodas, |para, de| {
            para.re.copy_from_slice(&de.re);
            para.im.copy_from_slice(&de.im);
            para.renorm = de.renorm;
            para.eixo = de.eixo;
        });
        acerta(ga.divisores && gb.divisores, antes_a.divisores, antes_b.divisores, |para, de| para.ph.copy_from_slice(&de.ph));
        acerta(ga.scanner && gb.scanner, antes_a.scanner, antes_b.scanner, |para, de| para.sc_ph = de.sc_ph);
        acerta(ga.leslie && gb.leslie, antes_a.leslie, antes_b.leslie, |para, de| {
            para.horn_ph = de.horn_ph;
            para.drum_ph = de.drum_ph;
            para.horn_speed = de.horn_speed;
            para.drum_speed = de.drum_speed;
        });
    }

    fn vai_girar(&self, soa: bool) -> Girando {
        let b3 = self.model == OrganModel::B3;
        Girando { rodas: soa && b3, divisores: soa && !b3, scanner: soa && self.scanner != Scanner::Off, leslie: soa && self.rotary }
    }

    /// Uma amostra estéreo.
    pub fn render_frame(&mut self) -> [f32; 2] {
        let sr = self.sr;
        // ---- contatos -> barramento de cada roda ----
        self.bus.iter_mut().for_each(|b| *b = 0.0);
        let mut gains = [0f32; 9];
        let perc_steals = self.percussion;
        if self.bar_key != self.drawbars {
            self.bar_key = self.drawbars;
            for b in 0..9 {
                self.bar_gain[b] = Self::drawbar_gain(self.drawbars[b]);
            }
        }
        gains.copy_from_slice(&self.bar_gain);
        if perc_steals {
            gains[8] = 0.0; // a percussão usa o contato do 1'
            if !self.perc_soft {
                for g in gains.iter_mut() {
                    *g *= 0.71; // B3: percussão normal abaixa o volume dos drawbars
                }
            }
        }
        let smooth = 1.0 - self.click.clamp(0.0, 1.0);
        // B3: contato seco (clique); os outros têm tempos de ataque próprios
        let ramp = match self.model {
            OrganModel::B3 => if smooth > 0.0 { 1.0 / (1.0 + smooth * 0.004 * sr) } else { 1.0 },
            OrganModel::Vox => 1.0 / (0.004 * sr),
            OrganModel::Farfisa => 1.0 / (0.0015 * sr),
            _ => 1.0 / (0.06 * sr),
        };
        let real = self.realismo > 0.0;
        if real {
            self.vida();
        }
        let b3 = self.model == OrganModel::B3;
        let tubo = real && matches!(self.model, OrganModel::Pipe1 | OrganModel::Pipe2);
        let ramp = if real && self.model == OrganModel::Vox { 1.0 / (0.0018 * sr) } else { ramp };
        // contato de verdade não abre e fecha num instante: o clique perde o chiado de cima
        let ramp = if real && b3 { ramp.min(1.0 / (1.0 + 0.00012 * sr)) } else { ramp };
        let mut rng = self.rng;
        // só as teclas vivas, em ordem crescente (a mesma ordem de antes)
        let mut live = self.live;
        let mut pending = live;
        while pending != 0 {
            let n = pending.trailing_zeros() as usize;
            pending &= pending - 1;
            let key = &mut self.keys[n];
            if !key.down && key.releasing <= 0 && key.contacts.iter().all(|c| c.level <= 0.0) {
                live &= !(1u128 << n);
                continue;
            }
            // o tubo grave demora mais a encher de ar
            let ramp = if tubo { 1.0 / (sr * (0.055 * 2f32.powf((48.0 - n as f32) / 22.0)).clamp(0.012, 0.09)) } else { ramp };
            for (b, c) in key.contacts.iter_mut().enumerate() {
                if key.down {
                    if c.wait > 0 {
                        c.wait -= 1;
                    } else if !c.closed {
                        if c.bounce > 0 && b3 {
                            c.bounce -= 1;
                            rng ^= rng << 13;
                            rng ^= rng >> 17;
                            rng ^= rng << 5;
                            let on = rng & 3 != 0;
                            let target = if on { 1.0 } else { 0.0 };
                            c.level += (target - c.level) * ramp;
                        } else {
                            c.level += (1.0 - c.level) * ramp;
                            if c.level > 0.999 {
                                c.level = 1.0;
                                c.closed = true;
                            }
                        }
                    }
                } else {
                    c.closed = false;
                    c.level -= c.level.min(if b3 { ramp.max(0.02) } else { ramp * 1.5 });
                    if c.level < 1e-4 {
                        c.level = 0.0;
                    }
                }
                if c.level > 0.0 {
                    let g = gains[b] * c.level;
                    let w = c.wheel as usize;
                    self.bus[w] += g;
                    if !b3 {
                        continue;
                    }
                    // vazamento das rodas vizinhas no mesmo conjunto
                    let lk = g * 2.0 * self.leak;
                    if w + 12 < WHEELS {
                        self.bus[w + 12] += lk * 0.006;
                    }
                    if w >= 7 {
                        self.bus[w - 7] += lk * 0.004;
                    }
                    if real {
                        // fios do mesmo chicote e a roda do outro lado do eixo
                        let lk = lk * self.realismo;
                        if w + 1 < WHEELS {
                            self.bus[w + 1] += lk * 0.0035;
                        }
                        if w + 24 < WHEELS {
                            self.bus[w + 24] += lk * 0.003;
                        }
                    }
                }
            }
            if key.releasing > 0 {
                key.releasing -= 1;
            }
        }
        self.live = live;
        self.rng = rng;
        // ---- percussão: 2ª (4') ou 3ª (2 2/3') harmônica das teclas da vez ----
        if self.percussion && self.perc_env > 1e-4 {
            let bar = if self.perc_third { 4 } else { 3 };
            let lvl = self.perc_env * 0.9 * 2.0 * self.perc_level;
            for n in 0..128usize {
                if self.keys[n].down {
                    let w = Self::wheel_for((n as i32).clamp(LOW_KEY - 12, LOW_KEY + 72), bar);
                    self.bus[w] += lvl;
                }
            }
            self.perc_env *= self.perc_mul;
        }
        // ---- rodas ----
        let mut x = 0f32;
        if !b3 {
            x = self.dividers();
        }
        if b3 {
            // as rodas giram sempre (rotação do fasor, vetorizável); depois soma só as que tocam
            let (re, im) = (&mut self.re[..WHEELS], &mut self.im[..WHEELS]);
            let (rc, rs) = (&self.rot_c[..WHEELS], &self.rot_s[..WHEELS]);
            for w in 0..WHEELS {
                let (c, s) = (re[w], im[w]);
                re[w] = c * rc[w] - s * rs[w];
                im[w] = c * rs[w] + s * rc[w];
            }
            if real {
                // medido: as duas rodas mais graves da mesma nota aparecem a uns -35 dB
                let mut nota = [0f32; 12];
                for o in self.bus[24..WHEELS].chunks(12) {
                    for (soma, b) in nota.iter_mut().zip(o) {
                        *soma += b;
                    }
                }
                for (n, b) in self.bus[..24].iter_mut().enumerate() {
                    *b += nota[n % 12] * 0.018 * self.leak * self.realismo;
                }
            }
            let (bus, h3, lvl) = (&self.bus[..WHEELS], &self.h3[..WHEELS], &self.wheel_level[..WHEELS]);
            if real {
                // roda fora de centro: o volume anda uma vez por volta do eixo
                let [ec, es, pc, ps] = &mut self.eixo;
                for n in 0..12 {
                    let (c, s) = (ec[n], es[n]);
                    ec[n] = c * pc[n] - s * ps[n];
                    es[n] = c * ps[n] + s * pc[n];
                }
                let es = *es;
                let mut anda = [0f32; 96];
                for a in anda.chunks_exact_mut(12) {
                    a.copy_from_slice(&es);
                }
                // com o vazamento quase todas soam: conta todas, sem desvio (vetorizável)
                let (h2, torta, anda) = (&self.h2_real[..WHEELS], &self.torta[..WHEELS], &anda[..WHEELS]);
                let mut saida = [0f32; 96];
                let sai = &mut saida[..WHEELS];
                let forca = self.realismo;
                for w in 0..WHEELS {
                    let (nr, ni) = (re[w], im[w]);
                    let v = ni + h2[w] * (2.0 * nr * nr - 1.0) + h3[w] * (3.0 * ni - 4.0 * ni * ni * ni);
                    sai[w] = v * bus[w] * (1.0 + forca * torta[w] * anda[w]) * lvl[w];
                }
                let mut soma = [0f32; 12];
                for o in saida.chunks_exact(12) {
                    for n in 0..12 {
                        soma[n] += o[n];
                    }
                }
                x += soma.iter().sum::<f32>();
            } else {
                let h2 = &self.h2[..WHEELS];
                for w in 0..WHEELS {
                    let g = bus[w];
                    if g != 0.0 {
                        let (nr, ni) = (re[w], im[w]);
                        // senoide + harmônicos (cos 2θ = 2c²-1, sin 3θ = 3s-4s³)
                        let v = ni + h2[w] * (2.0 * nr * nr - 1.0) + h3[w] * (3.0 * ni - 4.0 * ni * ni * ni);
                        x += v * g * lvl[w];
                    }
                }
            }
            if real {
                // muitas teclas na mesma linha: cada uma perde um pouco (as teclas dividem o sinal)
                x /= 1.0 + 0.035 * self.realismo * (self.keys_down as f32 - 1.0).clamp(0.0, 12.0);
            }
        }
        self.renorm += 1;
        if self.renorm >= 4096 {
            self.renorm = 0;
            for w in 0..WHEELS {
                let m = (self.re[w] * self.re[w] + self.im[w] * self.im[w]).sqrt();
                self.re[w] /= m;
                self.im[w] /= m;
            }
            for n in 0..12 {
                let m = (self.eixo[0][n] * self.eixo[0][n] + self.eixo[1][n] * self.eixo[1][n]).sqrt();
                self.eixo[0][n] /= m;
                self.eixo[1][n] /= m;
            }
        }
        // ruído de fundo bem baixo (vazamento geral das rodas) com teclas abaixadas
        if self.keys_down > 0 && b3 {
            x += (self.noise() - 0.5) * 0.0008 * self.leak;
        }
        x *= 0.138;
        // ---- scanner (vibrato / chorus) ----
        if self.scanner != Scanner::Off {
            let depth_ms = match self.scanner {
                Scanner::V1 | Scanner::C1 => 0.35,
                Scanner::V2 | Scanner::C2 => 0.65,
                _ => 1.05,
            };
            let len = self.sc_buf.len();
            // linha do scanner: passa-baixas leve
            self.sc_lp += (x - self.sc_lp) * 0.55;
            self.sc_buf[self.sc_w] = self.sc_lp;
            self.sc_ph = (self.sc_ph + 6.87 / sr).fract();
            let tri = if self.sc_ph < 0.5 { 4.0 * self.sc_ph - 1.0 } else { 3.0 - 4.0 * self.sc_ph };
            let d = (0.5 + depth_ms * 0.5 * (1.0 + tri)) * sr / 1000.0;
            let pos = self.sc_w as f32 + len as f32 - d;
            // pos > 0: o cast já é o floor; um "if" no lugar do %
            let i = pos as usize;
            let fr = pos - i as f32;
            let i = if i >= len { i - len } else { i };
            let i1 = if i + 1 == len { 0 } else { i + 1 };
            let v = self.sc_buf[i] * (1.0 - fr) + self.sc_buf[i1] * fr;
            self.sc_w = if self.sc_w + 1 == len { 0 } else { self.sc_w + 1 };
            x = match self.scanner {
                Scanner::C1 | Scanner::C2 | Scanner::C3 => 0.5 * (x + v) * 1.25,
                _ => v,
            };
        }
        // ---- pré-amplificador (válvula) ----
        let hp = x - self.pre_x1 + 0.995 * self.pre_hp;
        self.pre_x1 = x;
        self.pre_hp = hp;
        let g = 1.0 + 9.0 * self.drive * self.drive;
        if self.pre_key != self.drive {
            self.pre_key = self.drive;
            self.pre_c = (crate::fastmath::tanh64(f64::from(0.08 * self.drive)), g.powf(0.65));
        }
        let (bias, tb, norm) = (0.08 * self.drive, self.pre_c.0, self.pre_c.1);
        let y = if self.oversample {
            self.pre_os.run(hp * g, |u| crate::fastmath::tanh_offset(u, bias, tb)) / norm
        } else {
            crate::fastmath::tanh_offset(hp * g, bias, tb) / norm
        };
        if !self.rotary {
            let s = if tubo { self.lado * 0.138 } else { 0.0 };
            return [y + s, y - s];
        }
        self.leslie(y)
    }

    /// Vox, Farfisa e tubos: osciladores por nota (polyBLEP), sem rodas.
    fn dividers(&mut self) -> f32 {
        let m = self.model;
        let real = self.realismo;
        self.lado = 0.0;
        let mut x = 0f32;
        let ab = self.bus.iter().any(|b| *b > 0.0);
        for w in 0..WHEELS {
            let dt = self.inc[w];
            let mut p = self.ph[w] + dt;
            if p >= 1.0 {
                p -= 1.0;
            }
            self.ph[w] = p;
            let g = self.bus[w];
            // o "chiff" do tubo acompanha a entrada do som
            if !ab || (g == 0.0 && self.wlp[w] == 0.0) {
                self.chiff[w] = 0.0;
                continue;
            }
            let blep = |t: f32| {
                if t < dt {
                    let y = t / dt;
                    y + y - y * y - 1.0
                } else if t > 1.0 - dt {
                    let y = (t - 1.0) / dt;
                    y * y + y + y + 1.0
                } else {
                    0.0
                }
            };
            let pulse = |pw: f32| {
                let mut y = if p < pw { 1.0 } else { -1.0 };
                y += blep(p);
                let mut t2 = p - pw;
                if t2 < 0.0 {
                    t2 += 1.0;
                }
                y - blep(t2)
            };
            let v = match m {
                OrganModel::Pipe1 | OrganModel::Pipe2 if real > 0.0 => {
                    let reg = usize::from(m == OrganModel::Pipe2);
                    let q = p * TAB as f32;
                    let (i, fr) = ((q as usize).min(TAB - 1), q.fract());
                    let t = &self.tab[(reg * WHEELS + w) * TAB..][..TAB];
                    let body = t[i] + (t[(i + 1) % TAB] - t[i]) * fr;
                    // o ar antes de o tubo firmar: ruído preso no 2º e no 3º harmônicos, e um sopro
                    if g > self.chiff[w] + 1e-3 {
                        self.chiff[w] = g;
                    }
                    let sopro = (self.chiff[w] - g * 0.6).max(0.0);
                    self.chiff[w] *= 0.99965;
                    let n = self.noise() - 0.5;
                    self.wlp[w] += (n - self.wlp[w]) * 0.06;
                    let ar = self.wlp[w] * ((2.0 * TAU * p).sin() + 0.8 * (3.0 * TAU * p).sin());
                    let v = body * (1.0 + 0.02 * real * self.anda[w]) + ar * (2.2 * sopro / g.max(0.05) + 0.03) + n * 0.003;
                    // lado do dó e lado do dó sustenido, como nas fachadas; o grave fica no meio
                    let pan = (if w % 2 == 0 { 0.4 } else { -0.4 }) * real * (w as f32 / 45.0).min(1.0);
                    self.lado += v * g * pan * if reg == 0 { 0.5 } else { 0.5 };
                    v * if reg == 0 { 0.63 } else { 0.27 }
                }
                OrganModel::Vox if real > 0.0 => {
                    // divisor de verdade não é bem meio a meio: aparecem os pares, baixos
                    let sq = pulse(0.5 - 0.035 * real * (0.5 + rnd(w as u32, 23)));
                    let a = (-std::f32::consts::TAU * (dt * self.sr * 3.5).min(6000.0) / self.sr).exp();
                    self.wlp[w] = sq + (self.wlp[w] - sq) * a;
                    // capacitor de saída: tira o fundo da quadrada nas notas graves
                    self.chiff[w] += (self.wlp[w] - self.chiff[w]) * (TAU * 60.0 / self.sr);
                    (self.wlp[w] - 0.5 * real * self.chiff[w]) * 1.35 * (1.0 + 0.2 * real * (rnd(w as u32, 29) - 0.5))
                }
                OrganModel::Farfisa if real > 0.0 => {
                    // os registros são filtros fixos: o brilho não acompanha a nota
                    let y = pulse(0.18 + 0.02 * (rnd(w as u32, 23) - 0.5));
                    self.wlp[w] += (y - self.wlp[w]) * (1.0 - (-TAU * 3000.0 / self.sr).exp());
                    self.chiff[w] += (self.wlp[w] - self.chiff[w]) * (1.0 - (-TAU * 420.0 / self.sr).exp());
                    (self.wlp[w] - 0.65 * self.chiff[w]) * 0.95
                }
                OrganModel::Vox => {
                    // quadrada passando pelo filtro "reed": macia, nasal
                    let sq = pulse(0.5);
                    let a = (-std::f32::consts::TAU * (dt * self.sr * 3.5).min(6000.0) / self.sr).exp();
                    self.wlp[w] = sq + (self.wlp[w] - sq) * a;
                    self.wlp[w] * 1.3
                }
                OrganModel::Farfisa => pulse(0.18) * 0.8,
                OrganModel::Pipe1 | OrganModel::Pipe2 => {
                    let s1 = (std::f32::consts::TAU * p).sin();
                    let s2 = (2.0 * std::f32::consts::TAU * p).sin();
                    let s3 = (3.0 * std::f32::consts::TAU * p).sin();
                    let body = if m == OrganModel::Pipe1 {
                        s1 + 0.12 * s2 + 0.04 * s3
                    } else {
                        // palheta: mais harmônicos, como uma serra arredondada
                        let saw = 2.0 * p - 1.0 - blep(p);
                        self.wlp[w] = saw + (self.wlp[w] - saw) * 0.35;
                        0.5 * s1 + 0.6 * self.wlp[w]
                    };
                    // "chiff": ar no começo do tubo (ruído que some em ~60 ms)
                    if g > self.chiff[w] + 1e-3 {
                        self.chiff[w] = g;
                    }
                    let n = (self.noise() - 0.5) * 0.25 * (self.chiff[w] - g * 0.6).max(0.0);
                    self.chiff[w] *= 0.9995;
                    body + n * 3.0 + (self.noise() - 0.5) * 0.004
                }
                OrganModel::B3 => 0.0,
            };
            if g == 0.0 && m != OrganModel::Vox {
                self.wlp[w] = 0.0;
            }
            x += v * g * (1.0 - 0.3 * (w as f32 / 90.0));
        }
        x * match m {
            OrganModel::Farfisa => 0.85,
            OrganModel::Vox => 0.75,
            OrganModel::Pipe2 => 2.2,
            _ => 0.9,
        }
    }

    /// IR da Leslie: 0 = modelado (reflexões próprias), 1 = de fábrica, 2.. = arquivo da lista
    /// de IRs da Leslie (2 = o primeiro). O arquivo abre fora do áudio.
    pub fn set_leslie_ir(&mut self, v: usize) {
        self.leslie_ir = v;
        self.les_ir.set(match v {
            0 => None,
            1 => Some(IrKey::LeslieFactory),
            i => Some(IrKey::File(IrKind::Leslie, i - 1)),
        });
    }

    pub fn leslie_ir(&self) -> usize {
        self.leslie_ir
    }

    fn leslie(&mut self, x: f32) -> [f32; 2] {
        let sr = self.sr;
        // velocidades: corneta acelera depressa, tambor devagar
        let (ht, dt) = if self.rotary_fast {
            (self.leslie_fast, self.leslie_fast * 0.88)
        } else {
            (self.leslie_slow, self.leslie_slow * 0.82)
        };
        if self.les_key != self.leslie_accel {
            self.les_key = self.leslie_accel;
            let acc = 3f32.powf((0.5 - self.leslie_accel) * 2.0);
            let ka = |tau: f32| 1.0 - (-1.0 / (tau * acc * sr)).exp();
            self.les_k = [ka(0.65), ka(0.9), ka(3.5), ka(4.5)];
        }
        let [h_up, h_down, d_up, d_down] = self.les_k;
        let hk = if ht > self.horn_speed { h_up } else { h_down };
        let dk = if dt > self.drum_speed { d_up } else { d_down };
        self.horn_speed += (ht - self.horn_speed) * hk;
        self.drum_speed += (dt - self.drum_speed) * dk;
        self.horn_ph = (self.horn_ph + self.horn_speed / sr).fract();
        self.drum_ph = (self.drum_ph + self.drum_speed / sr).fract();
        // divisor 800 Hz (2ª ordem)
        let a = self.les_xover;
        self.lp1 += (x - self.lp1) * a;
        self.lp2 += (self.lp1 - self.lp2) * a;
        let lo = self.lp2;
        let hi = x - lo;
        let len = self.horn_buf.len();
        self.horn_buf[self.lw] = hi;
        self.drum_buf[self.lw] = lo;
        let read = |buf: &Vec<f32>, w: usize, d: f32| {
            let pos = w as f32 + len as f32 - d;
            // pos fica em (0, 2·len): o cast já é o floor, e um "if" no lugar da divisão
            let mut i = pos as usize;
            let fr = pos - i as f32;
            while i >= len {
                i -= len;
            }
            let i1 = if i + 1 == len { 0 } else { i + 1 };
            buf[i] * (1.0 - fr) + buf[i1] * fr
        };
        let ms = sr / 1000.0;
        let mut out = [0f32; 2];
        let real = self.realismo > 0.0;
        let spread = 0.5 * (2.0 * self.leslie_mics).min(1.0);
        let (hg, dg) = (1.15 * (2.0 * self.leslie_balance).sqrt(), (2.0 * (1.0 - self.leslie_balance)).sqrt());
        for (c, mic) in [0.0f32, spread].iter().enumerate() {
            // corneta: Doppler (~±0,3 ms), volume e brilho conforme aponta para o microfone
            let hp = (self.horn_ph + mic) * TAU;
            let toward = 0.5 + 0.5 * hp.cos();
            let hd = read(&self.horn_buf, self.lw, 1.0 * ms + 0.32 * ms * hp.sin());
            let bright = 0.25 + 0.75 * toward;
            self.horn_lp[c] += (hd - self.horn_lp[c]) * bright;
            let mut horn = self.horn_lp[c] * (0.45 + 0.55 * toward);
            if real {
                horn = 0.0;
                for (i, (atr, fase, ganho)) in CAMINHOS.iter().enumerate() {
                    let p = hp + fase * TAU;
                    let (s, co) = (p.sin(), p.cos());
                    let v = read(&self.horn_buf, self.lw, (atr + 0.42 * s) * ms);
                    // a boca virada para o outro lado perde brilho e volume
                    let t = 0.5 + 0.5 * co;
                    self.corn_lp[c][i] += (v - self.corn_lp[c][i]) * (0.16 + 0.8 * t * t);
                    horn += self.corn_lp[c][i] * ganho * (0.3 + 0.7 * t);
                }
                horn *= 0.95;
                for (k, z) in self.corn_c.iter().zip(self.corn_z[c].iter_mut()) {
                    let y = k[0] * horn + z[0];
                    z[0] = k[1] * horn - k[3] * y + z[1];
                    z[1] = k[2] * horn - k[4] * y;
                    horn = y;
                }
            }
            // tambor: variação de volume e um pouco de Doppler
            let dp = (self.drum_ph + mic) * TAU;
            let dd = read(&self.drum_buf, self.lw, 1.0 * ms + 0.12 * ms * dp.sin());
            let drum = dd * (0.7 + 0.3 * (0.5 + 0.5 * dp.cos()));
            out[c] = horn * hg + drum * dg;
        }
        self.lw = if self.lw + 1 == len { 0 } else { self.lw + 1 };
        // IR da caixa e da sala no lugar das reflexões modeladas
        if self.leslie_ir > 0 {
            self.ir_tick = self.ir_tick.wrapping_add(1);
            if self.ir_tick & 255 == 0 {
                self.les_ir.poll();
            }
            if let Some(c) = self.les_ir.active() {
                return c.run(out);
            }
        }
        // reflexões da caixa/sala (curtas)
        let rl = self.refl.len();
        let mono = 0.5 * (out[0] + out[1]);
        self.refl[self.rw] = mono;
        let tap = |d: usize| {
            let j = self.rw + rl - d;
            self.refl[if j >= rl { j - rl } else { j }]
        };
        let [t1, t2, t3, t4] = self.refl_taps;
        let room = 0.5 + self.leslie_mics;
        let r1 = (tap(t1) * 0.18 + tap(t2) * 0.12) * room;
        let r2 = (tap(t3) * 0.18 + tap(t4) * 0.1) * room;
        self.rw = if self.rw + 1 == rl { 0 } else { self.rw + 1 };
        [out[0] + r1, out[1] + r2]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    #[test]
    fn realismo_do_b3_segue_as_medidas() {
        let mut o = KvOrgan::new(SR);
        o.set_realismo(1.0);
        o.rotary = false;
        o.drive = 0.0;
        o.drawbars = [0.0, 0.0, 8.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        o.note_on(64);
        let (x, _) = render(&mut o, 48_000);
        let agudo = |x: &[f32]| x.windows(3).map(|w| (w[0] - 2.0 * w[1] + w[2]).powi(2)).sum::<f32>();
        // o clique ainda soa entre 5 e 10 ms (medido: 8 a 16 ms) e já acabou em 30 ms
        let (c, fim) = (agudo(&x[240..480]), agudo(&x[1440..1680]));
        assert!(c > fim * 2.0, "{c} {fim}");
        // a roda Mi 1 vaza a uns -35 dB da nota (medido: -28 a -38)
        let nivel = |f: f32| {
            let (mut a, mut b) = (0f32, 0f32);
            for (i, v) in x[9600..].iter().enumerate() {
                let p = (f64::from(f) * f64::from(i as u32) / f64::from(SR)).fract() as f32 * TAU;
                a += v * p.sin();
                b += v * p.cos();
            }
            (a * a + b * b).sqrt()
        };
        let db = 20.0 * (nivel(wheel_freq(4) as f32) / nivel(wheel_freq(40) as f32)).log10();
        assert!((-42.0..-28.0).contains(&db), "{db}");
    }

    fn render(o: &mut KvOrgan, n: usize) -> (Vec<f32>, Vec<f32>) {
        let mut l = Vec::with_capacity(n);
        let mut r = Vec::with_capacity(n);
        for _ in 0..n {
            let [a, b] = o.render_frame();
            l.push(a);
            r.push(b);
        }
        (l, r)
    }
    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }
    fn mag(x: &[f32], f: f32) -> f32 {
        let (mut s, mut c) = (0f32, 0f32);
        for (i, v) in x.iter().enumerate() {
            let p = TAU * f * i as f32 / SR;
            s += v * p.sin();
            c += v * p.cos();
        }
        (s * s + c * c).sqrt() / x.len() as f32
    }

    #[test]
    fn hammond_tuning_is_close_to_equal_temperament() {
        // A4 (roda 46) = 440 Hz quase exato; todas a menos de 1 cent... do temperamento
        for w in 0..84 {
            let et = 32.703 * 2f64.powf(w as f64 / 12.0);
            let cents = 1200.0 * (wheel_freq(w) / et).log2();
            assert!(cents.abs() < 1.5, "roda {} {cents}", w + 1);
        }
    }

    #[test]
    fn drawbars_make_the_right_footages() {
        let mut o = KvOrgan::new(SR);
        o.rotary = false;
        o.drive = 0.0;
        o.drawbars = [0.0, 0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        o.note_on(69);
        let (l, _) = render(&mut o, 24_000);
        let s = &l[4800..];
        assert!(mag(s, 440.0) > 20.0 * mag(s, 880.0));
        let mut o = KvOrgan::new(SR);
        o.rotary = false;
        o.drive = 0.0;
        o.drawbars = [8.0, 0.0, 0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        o.note_on(69);
        let (l, _) = render(&mut o, 24_000);
        let s = &l[4800..];
        let (a, b) = (mag(s, 220.0), mag(s, 880.0));
        assert!(a > 0.0 && b > 0.0 && (a / b) > 0.3 && (a / b) < 3.0, "{a} {b}");
        assert!(mag(s, 440.0) < 0.1 * a);
    }

    #[test]
    fn key_click_and_percussion() {
        // com clique: energia aguda no ataque bem maior que sem
        let hf = |click: f32| {
            let mut o = KvOrgan::new(SR);
            o.rotary = false;
            o.drive = 0.0;
            o.click = click;
            o.note_on(60);
            let (l, _) = render(&mut o, 960);
            let mut e = 0.0;
            for w in l.windows(2) {
                e += (w[1] - w[0]).powi(2);
            }
            e
        };
        assert!(hf(1.0) > hf(0.0) * 2.0, "{} {}", hf(1.0), hf(0.0));
        // percussão decai e só volta com legato solto
        let mut o = KvOrgan::new(SR);
        o.rotary = false;
        o.drive = 0.0;
        o.percussion = true;
        o.drawbars = [0.0; 9];
        o.note_on(60);
        let (a, _) = render(&mut o, 2400);
        let (b, _) = render(&mut o, 24_000);
        assert!(rms(&a) > 5.0 * rms(&b[19_200..]), "{} {}", rms(&a), rms(&b));
        o.note_on(64); // legato: sem nova percussão
        let (c, _) = render(&mut o, 2400);
        assert!(rms(&c) < rms(&a) * 0.2);
    }

    #[test]
    fn leslie_moves_and_everything_is_finite() {
        let mut o = KvOrgan::new(SR);
        o.rotary = true;
        o.rotary_fast = true;
        o.drive = 0.8;
        o.scanner = Scanner::C3;
        o.percussion = true;
        o.drawbars = [8.0; 9];
        for n in [36u8, 48, 55, 60, 64, 67, 72, 76, 79, 84, 96] {
            o.note_on(n);
        }
        let (l, r) = render(&mut o, 96_000);
        assert!(l.iter().chain(&r).all(|v| v.is_finite()));
        let peak = l.iter().chain(&r).fold(0f32, |a, v| a.max(v.abs()));
        assert!(peak < 1.5 && peak > 0.05, "{peak}");
        // os dois canais diferem (corneta girando)
        let d: f32 = l.iter().zip(&r).map(|(a, b)| (a - b).abs()).sum::<f32>() / l.len() as f32;
        assert!(d > 0.005, "{d}");
        o.all_notes_off();
        render(&mut o, 4800);
        assert!(!o.active());
    }

    #[test]
    fn other_models_sound_in_tune_and_finite() {
        for m in [OrganModel::Vox, OrganModel::Farfisa, OrganModel::Pipe1, OrganModel::Pipe2] {
            let mut o = KvOrgan::new(SR);
            o.model = m;
            o.rotary = false;
            o.drive = 0.0;
            o.drawbars = [0.0, 0.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
            o.note_on(69);
            let (l, _) = render(&mut o, 24_000);
            let s = &l[9600..];
            assert!(l.iter().all(|v| v.is_finite()), "{m:?}");
            let at = mag(s, 440.0);
            let off = mag(s, 440.0 * 2f32.powf(0.5 / 12.0));
            assert!(at > 0.003 && at > off * 10.0, "{m:?}: {at} {off}");
            eprintln!("{m:?} nivel {}", (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt());
            o.all_notes_off();
            render(&mut o, 24_000);
            assert!(!o.active(), "{m:?}");
            let mut o = KvOrgan::new(SR);
            o.model = m;
            o.drawbars = [8.0; 9];
            for n in [36u8, 48, 60, 64, 67, 72, 96] {
                o.note_on(n);
            }
            let (l, r) = render(&mut o, 24_000);
            let pk = l.iter().chain(&r).fold(0f32, |a, v| a.max(v.abs()));
            assert!(pk < 1.6 && pk > 0.05, "{m:?} {pk}");
        }
    }


    #[test]
    fn leslie_ir_replaces_the_room() {
        let play = |ir: usize| {
            let mut o = KvOrgan::new(SR);
            o.set_leslie_ir(ir);
            if ir > 0 {
                for _ in 0..400 {
                    o.les_ir.poll();
                    if o.les_ir.active().is_some() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                assert!(o.les_ir.active().is_some());
            }
            o.note_on(60);
            render(&mut o, 24_000)
        };
        let (ml, _) = play(0);
        let (il, ir) = play(1);
        assert!(il.iter().chain(&ir).all(|v| v.is_finite()));
        let rms = |x: &[f32]| (x[4800..].iter().map(|v| v * v).sum::<f32>() / (x.len() - 4800) as f32).sqrt();
        let db = 20.0 * (rms(&il) / rms(&ml)).log10();
        assert!(db.abs() < 9.0, "{db:.1} dB");
        assert_ne!(ml, il);
    }
}
