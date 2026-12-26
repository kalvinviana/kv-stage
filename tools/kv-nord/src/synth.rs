//! Sintetizador analógico próprio do KV.
//!
//! Osciladores sem serrilhado (polyBLEP): serra, super-serra (7 serras), pulso com largura,
//! triângulo, senoide; OSC CTRL tem uma função para cada forma (largura, desafinação, sync,
//! dobra, realimentação). Filtros modelados: LP12 e BP/HP de estado variável, LP24 (dois
//! estágios, "Oberheim"), LADDER (escada do Moog com saturação em cada estágio). Envelopes
//! de capacitor (curvas exponenciais), LFO, vibrato (on/delay/roda), mono/legato com glide,
//! unison, arpejador. "Analog": cada voz desafina e muda o filtro levemente, e devagar, como
//! os osciladores de verdade.

use crate::fastmath::Tanh32;
use std::f32::consts::{PI, TAU};
pub use crate::synth_engines::Engine;
use crate::synth_engines::ExtVoice;
use crate::piano::{Bank, SmpVoice};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wave {
    Saw,
    SuperSaw,
    Pulse,
    Triangle,
    Sine,
    /// MISC: serra "estendida" (meio mais cheio, metal), OSC CTRL leva para a senoide
    ESaw,
    /// MISC: quadrada "estendida" (mais brilho), OSC CTRL leva para a senoide
    ESquare,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    Lp12,
    Lp24,
    Ladder,
    BandPass,
    HighPass,
    // filtros de época (vafilter.rs): solver sem atraso, saturação em cada estágio
    /// Oberheim SEM, 12 dB
    Sem,
    /// Roland IR3109 (Jupiter, Juno, SH-101), 24 dB OTA
    Ir3109,
    /// Korg MS-20, 12 dB que grita
    Ms20,
    /// Yamaha CS-80, 12 dB + passa-altas
    Cs80,
    /// SSM 2040/2044 (Prophet-5 rev 2, Polysix, PPG)
    Ssm,
    /// CEM 3320 (Prophet-5 rev 3, OB-Xa, Memorymoog)
    Cem,
    /// escada de diodos (TB-303, VCS3)
    Diode,
    /// ARP 4075 (2600, Odyssey)
    Arp,
    /// digital limpo (D-50, JD-800, M1, Waldorf)
    Digital,
}

impl Filter {
    /// Modelo do filtro de época (None = um dos filtros originais).
    pub fn vintage(self) -> Option<&'static crate::vafilter::Model> {
        use crate::vafilter as vf;
        Some(match self {
            Filter::Sem => &vf::SEM,
            Filter::Ir3109 => &vf::IR3109,
            Filter::Ms20 => &vf::MS20,
            Filter::Cs80 => &vf::CS80,
            Filter::Ssm => &vf::SSM,
            Filter::Cem => &vf::CEM,
            Filter::Diode => &vf::DIODE,
            Filter::Arp => &vf::ARP,
            Filter::Digital => &vf::DIGITAL,
            _ => return None,
        })
    }
}

/// Filtro de época em um canal: LEVE = 2 passadas a 1x; ALTA = 3 passadas a 2x (entrada
/// interpolada, saída com média das duas subamostras); FIEL = como a ALTA, com `run_fiel`.
/// Coeficiente dos filtros de época: calculado uma vez por voz e usado nos dois canais.
#[inline]
fn vintage_g(fc: f32, sr: f32, hq: bool) -> f32 {
    if hq {
        crate::fastmath::tan_filter((PI * fc / (2.0 * sr)).min(1.5))
    } else {
        svf_g(fc, sr)
    }
}

#[inline]
fn vintage_run(m: &crate::vafilter::Model, st: &mut crate::vafilter::State, xp: &mut f32, x: f32, g: f32, res: f32, hq: bool, fiel: bool) -> f32 {
    if fiel {
        let a = crate::vafilter::run_fiel(m, st, 0.5 * (*xp + x), g, res, 3);
        let b = crate::vafilter::run_fiel(m, st, x, g, res, 3);
        *xp = x;
        0.5 * (a + b)
    } else if hq {
        let a = crate::vafilter::run(m, st, 0.5 * (*xp + x), g, res, 3);
        let b = crate::vafilter::run(m, st, x, g, res, 3);
        *xp = x;
        0.5 * (a + b)
    } else {
        *xp = x;
        crate::vafilter::run(m, st, x, g, res, 2)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LfoShape {
    Triangle,
    SawUp,
    Square,
    SampleHold,
    SawDown,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LfoDest {
    Cutoff,
    Pitch,
    OscCtrl,
    Off,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vibrato {
    Off,
    On,
    Delay,
    /// roda de modulação / aftertouch / pedal: usam `vibrato_ctrl`
    Ctrl,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arp {
    Off,
    Up,
    Down,
    UpDown,
    Random,
    Poly,
    Gate,
    // ordens dos VSTs (0.34.0), na ordem de `arpejo::casa_da_vez`
    UpDownPontas,
    DownUp,
    DownUpPontas,
    Tocada,
    DeFora,
    DeDentro,
    SemRepetir,
    Passeia,
    Duas,
    Quatro,
}

impl Arp {
    /// Valor do `ArpMode`
    pub fn do_valor(i: i32) -> Self {
        use Arp::*;
        [Off, Up, Down, UpDown, Random, Poly, Gate, UpDownPontas, DownUp, DownUpPontas, Tocada, DeFora, DeDentro, SemRepetir, Passeia, Duas, Quatro][i.clamp(0, 16) as usize]
    }

    /// direção em `arpejo::casa_da_vez`
    fn direcao(self) -> u8 {
        match self {
            Arp::Down => 1,
            Arp::UpDown => 2,
            Arp::Random => 3,
            x if x as u8 > Arp::Gate as u8 => x as u8 - 3,
            _ => 0,
        }
    }
}

/// Forma do 2º oscilador (só no motor ANALOG). RING = anel do OSC 1 com o OSC 2 (como o MS-20).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Osc2Wave {
    Saw,
    Pulse,
    Triangle,
    Sine,
    Ring,
}

/// Prioridade de nota no MONO/LEGATO (sem arpejo): a última tocada, a mais grave
/// (Minimoog, MS-20) ou a mais aguda.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Priority {
    Last,
    Low,
    High,
}

/// PATTERN do arpejador: 16 passos (0 = pausa, 1 = nota, 2 = acento, 3 = uma oitava acima).
/// O 0 é "sem padrão" (todos os passos tocam, sem acento). PTRN LNGTH escolhe quantos passos
/// do padrão se repetem.
pub const ARP_PATTERNS: [[u8; 16]; 9] = [
    [1; 16],
    [2, 1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1],
    [0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1],
    [2, 0, 1, 1, 2, 0, 1, 1, 2, 0, 1, 1, 2, 0, 1, 1],
    [2, 0, 0, 1, 0, 0, 1, 0, 2, 0, 0, 1, 0, 0, 1, 0],
    [2, 0, 0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0],
    [1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3],
    [2, 1, 3, 1, 2, 1, 3, 1, 2, 1, 3, 1, 2, 1, 3, 1],
    [2, 0, 1, 0, 2, 0, 1, 0, 2, 0, 1, 0, 2, 0, 1, 0],
];

/// ArpPattern = 9: em vez de um ritmo pronto toca o DESENHO do editor de arpejo (`ArpPasso`).
pub const ARP_DESENHO: u8 = ARP_PATTERNS.len() as u8;
/// Passos do desenho (o tamanho usado é o ArpPatternLength). O Nord vai até 16.
pub const ARP_PASSOS: usize = 32;
/// Linhas do desenho: 0..=7 = notas do acorde da grave para a aguda (passando da última, repetem
/// uma oitava acima), 8 = BAIXO (a mais grave, uma oitava abaixo), 9 = ACORDE inteiro.
pub const ARP_L_BAIXO: u32 = 8;
pub const ARP_L_ACORDE: u32 = 9;

/// Um passo do desenho. Cada passo são três parâmetros, números inteiros que cabem sem perda num
/// f32 (menores que 2^24):
/// - `ArpStepNotes`: linhas acesas (bits 0..9), volume 0..100 (bits 10..16), repetir 1..4 (menos
///   1, bits 17..18) e quantos passos o BAIXO dura (bits 19..23; 0 = o mesmo dos outros);
/// - `ArpStepShape`: duração em vinte avos de passo (bits 0..9), altura + 24 (bits 10..15) e
///   chance 0..100 (bits 16..22);
/// - `ArpStepExtra`: linha ORDEM (bit 0: a próxima nota do arpejo, pela direção) e pan 0..100
///   (bits 1..7, 50 = meio); desde a 0.34.0 BRILHO -64..63 (bits 8..14, complemento de dois), DESLIZE
///   (bit 15), ATRASO em 32 avos de passo (bits 16..19) e CONDIÇÃO (bits 20..22, `arpejo::condicao`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ArpPasso {
    pub linhas: u16,
    pub volume: f32,
    pub repete: u8,
    pub baixo: u8,
    /// em passos
    pub dura: f32,
    pub altura: i8,
    pub chance: f32,
    /// linha ORDEM acesa
    pub ordem: bool,
    /// 0 = esquerda, 0,5 = meio, 1 = direita
    pub pan: f32,
    /// corte do filtro, em oitavas (-4..+4)
    pub brilho: f32,
    /// a nota escorrega da anterior até a altura dela
    pub desliza: bool,
    /// quanto o passo entra depois da hora, em passos (0..15/32)
    pub atraso: f32,
    pub condicao: u8,
}

pub const ARP_NOTAS_MAX: f32 = 16_777_215.0;
pub const ARP_NOTAS_DEF: f32 = (80 << 10) as f32;
pub const ARP_FORMA_MAX: f32 = 8_388_607.0;
pub const ARP_FORMA_DEF: f32 = (16 + (24 << 10) + (100 << 16)) as f32;
pub const ARP_EXTRA_MAX: f32 = 16_777_215.0;
pub const ARP_EXTRA_DEF: f32 = (50 << 1) as f32;

impl ArpPasso {
    pub fn vazio() -> Self {
        let mut p = Self { linhas: 0, volume: 0.0, repete: 1, baixo: 0, dura: 0.0, altura: 0, chance: 0.0, ordem: false, pan: 0.5, brilho: 0.0, desliza: false, atraso: 0.0, condicao: 0 };
        p.set_notas(ARP_NOTAS_DEF);
        p.set_forma(ARP_FORMA_DEF);
        p.set_extra(ARP_EXTRA_DEF);
        p
    }

    /// Valor do `ArpStepNotes`: linhas (bits), volume e repetir (1..4) e passos do BAIXO (0..31)
    pub fn notas(linhas: u32, volume: u32, repete: u32, baixo: u32) -> f32 {
        ((linhas & 0x3FF) | volume.min(100) << 10 | (repete.clamp(1, 4) - 1) << 17 | baixo.min(31) << 19) as f32
    }

    /// Valor do `ArpStepShape`: duração em vinte avos de passo, altura em semitons e chance 0..100
    pub fn forma(dura: u32, altura: i32, chance: u32) -> f32 {
        (dura.clamp(1, 640) | ((altura.clamp(-24, 24) + 24) as u32) << 10 | chance.min(100) << 16) as f32
    }

    /// Valor do `ArpStepExtra`: linha ORDEM e pan 0..100
    pub fn extra(ordem: bool, pan: u32) -> f32 {
        (u32::from(ordem) | pan.min(100) << 1) as f32
    }

    /// Os ajustes da 0.34.0 no `ArpStepExtra`, para somar ao `extra`: brilho -64..63, deslize, atraso
    /// 0..15 e condição 0..7
    pub fn extra2(brilho: i32, desliza: bool, atraso: u32, condicao: u32) -> f32 {
        ((brilho.clamp(-64, 63) & 0x7F) as u32 * 256 + u32::from(desliza) * 32_768 + atraso.min(15) * 65_536 + condicao.min(7) * 1_048_576) as f32
    }

    /// Nada aceso: pausa
    pub fn pausa(&self) -> bool {
        self.linhas == 0 && !self.ordem
    }

    pub fn set_extra(&mut self, v: f32) {
        let x = v.round().clamp(0.0, ARP_EXTRA_MAX) as u32;
        self.ordem = x & 1 != 0;
        self.pan = ((x >> 1) & 0x7F).min(100) as f32 / 100.0;
        let b = ((x >> 8) & 0x7F) as i32;
        self.brilho = (if b > 63 { b - 128 } else { b }) as f32 / 16.0;
        self.desliza = (x >> 15) & 1 != 0;
        self.atraso = ((x >> 16) & 15) as f32 / 32.0;
        self.condicao = ((x >> 20) & 7) as u8;
    }

    pub fn set_notas(&mut self, v: f32) {
        let x = v.round().clamp(0.0, ARP_NOTAS_MAX) as u32;
        self.linhas = (x & 0x3FF) as u16;
        self.volume = ((x >> 10) & 0x7F).min(100) as f32 / 100.0;
        self.repete = ((x >> 17) & 3) as u8 + 1;
        self.baixo = ((x >> 19) & 31) as u8;
    }

    pub fn set_forma(&mut self, v: f32) {
        let x = v.round().clamp(0.0, ARP_FORMA_MAX) as u32;
        self.dura = (x & 0x3FF).max(1) as f32 / 20.0;
        self.altura = (((x >> 10) & 0x3F) as i32 - 24).clamp(-24, 24) as i8;
        self.chance = ((x >> 16) & 0x7F).min(100) as f32 / 100.0;
    }
}

/// Nota do desenho que está soando
#[derive(Clone, Copy)]
struct ArpSom {
    nota: u8,
    /// quanto falta, em passos
    falta: f32,
    /// toque que a acendeu (duas linhas podem cair na mesma nota: ela toca uma vez só)
    toque: u32,
}
/// Nota do ESPALHAR esperando a vez
#[derive(Clone, Copy)]
struct ArpEspera {
    /// quanto falta, em passos
    falta: f32,
    nota: u8,
    vel: f32,
    dura: f32,
    desliza: bool,
    brilho: f32,
    toque: u32,
}
/// O desenho como estava antes da troca de vaga: toca até a hora de entrar o novo.
#[derive(Clone)]
struct ArpVelho {
    passos: [ArpPasso; ARP_PASSOS],
    plen: u8,
    ini: u8,
    faixas: [u8; ARP_FAIXAS],
}
/// Notas do desenho soando juntas; passando disso a mais antiga é solta.
const ARP_SONS_MAX: usize = 64;

const MAX_VOICES: usize = 16;
/// histórico do volume de cada voz (maior que o atraso da sobreamostragem 4x)
/// velocidade máxima do anel depois do filtro (RingSpeed x envelope)
const RING_MAX_HZ: f32 = 8_000.0;
const G_HIST: usize = 40;
#[derive(Clone, Copy)]
struct GHist([f32; G_HIST]);
impl Default for GHist {
    fn default() -> Self {
        Self([0.0; G_HIST])
    }
}
impl std::ops::Index<usize> for GHist {
    type Output = f32;
    fn index(&self, i: usize) -> &f32 {
        &self.0[i]
    }
}
impl std::ops::IndexMut<usize> for GHist {
    fn index_mut(&mut self, i: usize) -> &mut f32 {
        &mut self.0[i]
    }
}
/// RANGE do arpejador: até 4 oitavas
const ARP_MAX_RANGE: usize = 4;
/// O que o arpejador manda para o FM-X
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ArpEv {
    On(u8, u8),
    Off(u8),
    /// a nota que acabou de entrar escorrega: de quantos semitons e em quanto tempo (s)
    Desliza(f32, f32),
    /// solta tudo (acorde do POLY/GATE, fim do arpejo)
    Solta,
}
/// Um passo gera no máximo 128 notas e 2 solturas; a fila é esvaziada a cada amostra.
const ARP_EV_MAX: usize = 256;
const MAX_OSC: usize = 7;
/// DETUNE padrão do unison em cents, de ponta a ponta (os analógicos ficam entre 5 e 15)
pub const UNI_DETUNE_DEFAULT: f32 = 12.0;
/// força a partir da qual a nota é acentuada (ACCENT)
const ACCENT_VEL: f32 = 96.0 / 127.0;
/// MORPH: destinos que a roda, o aftertouch e o pedal movem (em cada camada)
pub const MORPH_N: usize = 6;
pub const MORPH_CUTOFF: usize = 0;
pub const MORPH_RES: usize = 1;
pub const MORPH_CTRL: usize = 2;
pub const MORPH_FENV: usize = 3;
pub const MORPH_LFO: usize = 4;
pub const MORPH_VOL: usize = 5;
/// SINCRONIA do arpejador: passos por tempo (0 = LIVRE, pelo RATE); 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32
/// e, desde a 0.33.0 (as que faltavam do Nord), 1/2, 1/2T e 1/4T
/// Desde a 0.34.0: 1/1, 1/1T, 1/1., 1/2., 1/4., 1/8., 1/16., 1/32., 1/32T, 1/64 e 1/64T
pub const ARP_SYNC_MAX: usize = 20;
const ARP_SYNC_STEPS: [f32; ARP_SYNC_MAX + 1] = [
    0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 0.5, 0.75, 1.5, 0.25, 0.375, 1.0 / 6.0, 1.0 / 3.0, 2.0 / 3.0, 4.0 / 3.0, 8.0 / 3.0, 16.0 / 3.0, 12.0, 16.0, 24.0,
];

/// Correção das bordas dos osciladores do ANALOG e do OSC 2: desde a 0.26.0 o polyBLEP de 4
/// pontos (B-spline cúbica, `synth_engines::blep4`), que serrilha bem menos que o de 2 pontos.
#[inline]
fn blep(t: f32, dt: f32) -> f32 {
    crate::synth_engines::blep4(t, dt)
}

#[derive(Clone, Copy, Default)]
struct Osc {
    ph: f32,
    slave: f32,
    tri: f32,
    fb: f32,
}

#[derive(Clone, Copy, Default)]
struct Env {
    v: f32,
    stage: u8, // 0 parado, 1 ataque, 2 decaimento/sustentação, 3 soltura
}

/// Coeficientes do envelope (ataque, decaimento, soltura), calculados uma vez por quadro para
/// todas as vozes (antes eram 2 a 3 exp por voz por amostra).
#[derive(Clone, Copy)]
struct EnvK {
    a: f32,
    d: f32,
    r: f32,
    /// DECAY no máximo (45 s) = sem decaimento
    hold: bool,
    s: f32,
}

impl EnvK {
    #[inline]
    fn new(a: f32, d: f32, s: f32, r: f32, sr: f32) -> Self {
        Self {
            a: 1.0 - (-1.0 / (a.max(0.0005) * sr * 0.6)).exp(),
            d: 1.0 - (-1.0 / (d.max(0.001) * sr * 0.25)).exp(),
            r: 1.0 - (-1.0 / (r.max(0.001) * sr * 0.25)).exp(),
            hold: d >= 44.0,
            s,
        }
    }
    /// os mesmos tempos `s` vezes mais rápidos (TOLERÂNCIA das vozes)
    #[inline]
    fn escala(&self, s: f32) -> Self {
        Self { a: (self.a * s).min(1.0), d: (self.d * s).min(1.0), r: (self.r * s).min(1.0), ..*self }
    }
}

/// Diferença fixa de cada placa de voz (posição 0..16), de -1 a 1: afinação, corte, tempos dos
/// envelopes e volume. Fixa como as peças de um synth de verdade: a mesma voz soa sempre igual.
pub fn cartao_da_voz(i: usize) -> [f32; 4] {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    [0; 4].map(|_| {
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        h = h.wrapping_mul(0x297A_2D39);
        h ^= h >> 15;
        (h >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
    })
}

impl Env {
    #[inline]
    fn run(&mut self, k: &EnvK) -> f32 {
        // curvas de capacitor: o ataque mira acima de 1 (fica "quase linear" e rápido no fim)
        match self.stage {
            1 => {
                self.v += (1.35 - self.v) * k.a;
                if self.v >= 1.0 {
                    self.v = 1.0;
                    self.stage = 2;
                }
            }
            2 => {
                if !k.hold {
                    self.v += (k.s - self.v) * k.d;
                } else {
                    self.v += (k.s.max(self.v.min(1.0)) - self.v) * 0.001;
                }
            }
            3 => {
                self.v -= self.v * k.r;
                if self.v < 1e-5 {
                    self.v = 0.0;
                    self.stage = 0;
                }
            }
            _ => {}
        }
        self.v
    }
}

#[derive(Clone, Copy, Default)]
struct Voice {
    /// REALISMO: cópias dos lados tocando, volume de cada lado e afinação fixa desta nota (cents)
    lados: bool,
    pan: [f32; 2],
    desvio: f32,
    active: bool,
    note: u8,
    gate: bool,
    vel: f32,
    freq: f32,
    target_freq: f32,
    osc: [Osc; MAX_OSC],
    amp: Env,
    fenv: Env,
    // filtro: estados
    /// escada: [estado 0..4 | tanh do estado 4..8] por canal
    s: [[f32; 8]; 2],
    svf: [[f32; 2]; 4],
    /// entrada anterior do filtro de época (modo ALTA, 2x)
    xp: [f32; 2],
    // "analog"
    drift: f32,
    drift_target: f32,
    drift_t: u32,
    cut_var: f32,
    /// TOLERÂNCIA das vozes: quanto o corte desta placa de voz sai do lugar (oitavas) e quanto
    /// os envelopes dela andam mais rápido ou mais devagar (0 = igual às outras)
    tol_oct: f32,
    tol_env: f32,
    age: u64,
    vib_time: f32,
    rng: u32,
    /// o que a voz somou na saída no último quadro (para tirá-la sem estalo ao roubar a voz)
    last: [f32; 2],
    /// 2º oscilador, sub-oscilador e anel (CS-80)
    osc2: Osc,
    /// 3º oscilador (Minimoog, Voyager) e a última saída do filtro, que o OVERLOAD devolve na entrada
    osc3: Osc,
    ov_fb: [f32; 2],
    sub_ph: f32,
    ring_ph: f32,
    /// passa-altas antes do filtro (Juno, Jupiter, CS-80, MS-20)
    hp: [[f32; 2]; 2],
    /// DUO: o 2º oscilador toca a nota mais aguda
    freq2: f32,
    target_freq2: f32,
    /// ACCENT (TB-303): envelope do acento e o capacitor que o suaviza (o "uau" de acentos seguidos)
    acc_env: f32,
    acc_cap: f32,
    /// arpejo: filtro mais aberto ou fechado nesta nota (oitavas) e quanto o deslize anda por amostra
    arp_cut: f32,
    arp_gl: f32,
    /// amostra Nord tocada como oscilador (camada do synth com amostra)
    smp: SmpVoice,
    /// DRIVE sobreamostrado 4x (os dois canais juntos)
    os_drive: crate::oversample::Os4x2,
    /// osciladores ANALOG a 4x e a saturação final do circuito (SOBREAMOSTRAGEM)
    os_osc: crate::oversample::Down4x2,
    os_out: crate::oversample::Os4x2,
    /// volume dos últimos quadros (para atrasar junto com a saturação sobreamostrada)
    g_hist: GHist,
    g_w: u8,
    /// nível ECONÔMICO: DRIVE e saída a 2x (os dois canais juntos)
    os2_drive: crate::oversample::Os2x2,
    os2_out: crate::oversample::Os2x2,
}

/// Guarda o último valor de cada coeficiente do quadro e a entrada que o gerou: recalcula só
/// quando a entrada muda (resultado idêntico bit a bit).
#[derive(Clone, Copy)]
struct Memo {
    k: [[u32; 4]; MEMO_N],
    v: [f32; MEMO_N],
    env: [([u32; 5], EnvK); 2],
}
const MEMO_N: usize = 8;
const M_MK: usize = 0;
const M_GLIDE: usize = 1;
const M_BEND: usize = 2;
const M_KT: usize = 3;
const M_ACC: usize = 4;
const M_ACC_CAP: usize = 5;
const M_OSC2: usize = 6;
const M_OSC3: usize = 7;

impl Default for Memo {
    fn default() -> Self {
        let nan = f32::NAN.to_bits();
        Self {
            k: [[nan; 4]; MEMO_N],
            v: [0.0; MEMO_N],
            env: [([nan; 5], EnvK { a: 0.0, d: 0.0, r: 0.0, hold: false, s: 0.0 }); 2],
        }
    }
}

impl Memo {
    #[inline]
    fn get(&mut self, i: usize, x: [f32; 4], f: impl FnOnce() -> f32) -> f32 {
        let k = x.map(f32::to_bits);
        if self.k[i] != k {
            self.k[i] = k;
            self.v[i] = f();
        }
        self.v[i]
    }
    #[inline]
    fn env(&mut self, i: usize, a: f32, d: f32, s: f32, r: f32, sr: f32) -> EnvK {
        let k = [a, d, s, r, sr].map(f32::to_bits);
        if self.env[i].0 != k {
            self.env[i] = (k, EnvK::new(a, d, s, r, sr));
        }
        self.env[i].1
    }
}

pub struct KvSynth {
    sr: f32,
    voices: [Voice; MAX_VOICES],
    /// POLIFONIA: quantas vozes podem tocar juntas (1..16)
    pub max_voices: usize,
    ext: Vec<ExtVoice>,
    /// REALISMO (0 = som de antes): cada nota dos motores ganha duas cópias, uma de cada lado
    pub realismo: f32,
    ext_lados: [Vec<ExtVoice>; 2],
    abre: Abre,
    /// motor de som (ANALOG usa os osciladores abaixo; os outros, `synth_engines`)
    pub engine: Engine,
    /// tabela do WAVETABLE (0..63)
    pub table: usize,
    /// ajustes por operador do FM 4 op desta camada
    pub fm4: crate::synth_engines::Fm4Op,
    /// mixer do VCO SUB desta camada (serra e pulso; o sub vem do SUB OSC, `sub_level`)
    pub vco: crate::synth_engines::VcoMix,
    /// ENV PELO LFO (como o ENV TRIG em LFO do SH-101): com a tecla segura, cada volta do LFO
    /// dispara os envelopes de novo e a metade de baixo solta (o LFO vira o gate)
    pub env_lfo_trig: bool,
    clock: u64,
    rng: u32,
    pub wave: Wave,
    /// 0..1, função depende da forma de onda
    pub osc_ctrl: f32,
    pub pitch_semis: f32,
    pub osc_env: f32,
    /// ENVELOPE dos osciladores ligado (desligado = sem modulação do envelope no pitch)
    pub osc_env_on: bool,
    /// KB HOLD: o arpejo continua depois de soltar as teclas (um acorde novo troca o anterior)
    pub arp_hold: bool,
    keys_down: usize,
    pub filter_on: bool,
    pub filter: Filter,
    /// filtros de época: false = LEVE (2 passadas), true = ALTA (3 passadas, 2x)
    pub filter_hq: bool,
    /// filtros de época na FIEL (com `filter_hq`): a saturação que a ALTA deixa de fora, dentro
    /// do laço (`vafilter::run_fiel`)
    pub filter_fiel: bool,
    /// SOBREAMOSTRAGEM: 0 desligada (como antes); 1 ECONÔMICA (DRIVE, saturação final e
    /// motores FM/PD/RING/iPD/DCO/LA/ENSEMBLE a 2x); 2 MÁXIMA (tudo a 4x, inclusive os
    /// osciladores do ANALOG)
    pub oversample: u8,
    pub cutoff: f32,
    pub resonance: f32,
    pub filter_env: f32,
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32,
    pub release: f32,
    pub mono: bool,
    pub legato: bool,
    pub glide: f32,
    pub unison: u8,
    pub lfo_shape: LfoShape,
    pub lfo_rate: f32,
    pub lfo_amount: f32,
    pub lfo_dest: LfoDest,
    pub vibrato: Vibrato,
    pub vib_rate: f32,
    pub vib_depth: f32,
    pub vibrato_ctrl: f32,
    pub arp: Arp,
    /// OITAVAS: 1 = só as notas tocadas. O desenho aceita quebrado, como o Nord (2,5 = duas oitavas
    /// e meia); os ritmos prontos arredondam
    pub arp_range: f32,
    pub arp_bpm: f32,
    /// PATTERN (posição em ARP_PATTERNS) e PTRN LNGTH (1..16 passos)
    pub arp_pattern: u8,
    pub arp_plen: u8,
    /// DLY TIME: segundos até o vibrato "DELAY" começar a entrar
    pub vib_delay: f32,
    pub analog: f32,
    /// TOLERÂNCIA DAS VOZES (0..1): cada placa de voz com a sua pequena diferença de afinação,
    /// corte, tempo de envelope e volume, como num synth polifônico de verdade (0 = todas iguais)
    pub tolerancia: f32,
    pub bend_cents: f32,
    // ---- o que os clássicos têm e o synth não tinha ----
    /// DETUNE do unison: distância em cents da cópia mais grave à mais aguda
    pub uni_detune: f32,
    /// envelope próprio do filtro (false = o filtro segue o envelope do volume, como antes)
    pub fenv_own: bool,
    pub fenv_attack: f32,
    pub fenv_decay: f32,
    pub fenv_sustain: f32,
    pub fenv_release: f32,
    /// envelope do filtro invertido (fecha o filtro em vez de abrir)
    pub fenv_invert: bool,
    /// quanto o corte acompanha o teclado (0 = nada, 0,5 = metade, 1 = inteiro)
    pub key_track: f32,
    /// quanto a força da nota muda o volume e o corte (0 = nada, como a maioria dos analógicos)
    pub vel_amp: f32,
    pub vel_filter: f32,
    /// envelope do filtro no OSC CTRL (no sync: o Poly-Mod do Prophet-5); -1..1
    pub env_ctrl: f32,
    /// 2º oscilador (só ANALOG): nível, forma, semitons e cents
    pub osc2_level: f32,
    pub osc2_wave: Osc2Wave,
    pub osc2_semis: f32,
    pub osc2_cents: f32,
    /// sub-oscilador (quadrada uma oitava abaixo, só ANALOG) e ruído (todos os motores)
    pub sub_level: f32,
    pub noise_level: f32,
    /// modulador em anel depois do filtro (CS-80): profundidade, velocidade (Hz) e quanto o
    /// envelope do filtro muda a velocidade (-1..1 = -4..+4 oitavas)
    pub ring_depth: f32,
    pub ring_speed: f32,
    pub ring_env: f32,
    /// passa-altas antes do filtro: corte (Hz; até 12 Hz = desligado) e ressonância
    pub hp_cutoff: f32,
    pub hp_res: f32,
    /// glide só entre notas ligadas (slide do TB-303) em vez de sempre
    pub glide_legato_only: bool,
    pub priority: Priority,
    /// DUO (ARP Odyssey): mono, o OSC 1 na nota mais grave e o OSC 2 na mais aguda
    pub duo: bool,
    /// ACCENT (TB-303): notas com força >= 96 abrem o filtro e sobem o volume
    pub accent: f32,
    /// DRIVE: saturação antes do filtro (0 = limpo)
    pub drive: f32,
    /// FIDELIDADE MOOG (desde a 0.57.0): 3º oscilador (só ANALOG): nível, forma, semitons e cents
    pub osc3_level: f32,
    pub osc3_wave: Osc2Wave,
    pub osc3_semis: f32,
    pub osc3_cents: f32,
    /// inclinação do filtro ESCADA: 0 = 24 dB (como antes), 1 = 18, 2 = 12, 3 = 6 dB por oitava
    pub ladder_slope: u8,
    /// OVERLOAD: a saída do filtro volta na entrada (o cabo do fone do Minimoog na entrada
    /// externa), que satura e engrossa o som (0 = desligado)
    pub overload: f32,
    /// afinação fina em cents (-50..50)
    pub fine_cents: f32,
    /// SINCRONIA do arpejador (0 = LIVRE; 1..6 = divisão do TEMPO) e o TEMPO global
    pub arp_sync: u8,
    pub tempo: f32,
    /// MORPH: valor das fontes (0 roda, 1 aftertouch, 2 pedal) e quanto cada uma move cada destino
    pub morph_src: [f32; 3],
    pub morph: [[f32; MORPH_N]; 3],
    morph_s: [f32; 3],
    /// amostra Nord no lugar do oscilador (vem do tocador de amostras da camada)
    smp: Option<Arc<Bank>>,
    /// ganho da amostra no fim da voz (iguala o volume ao do tocador de amostras)
    pub smp_gain: f32,
    lfo_ph: f32,
    lfo_sh: f32,
    /// a volta do LFO nesta amostra: 1 = começou uma volta, 2 = passou da metade, 0 = nada
    lfo_volta: u8,
    dc: [f32; 4],
    ext_svf: [[f32; 2]; 4],
    ext_ladder: [[f32; 8]; 2],
    ext_xp: [f32; 2],
    /// ganhos de pan (cos, sin) de cada oscilador, calculados só quando a onda ou o unison mudam
    pan_gains: [(f32, f32); MAX_OSC],
    /// desafinação de cada oscilador do unison (não depende do OSC CTRL)
    uni_det: [f32; MAX_OSC],
    /// (super-saw?, nº de cópias, DETUNE) de quando `pan_gains`/`uni_det` foram calculados
    pan_key: Option<(bool, usize, u32)>,
    /// coeficientes do quadro que só mudam quando um parâmetro muda (exp/pow da biblioteca C
    /// são caros para calcular a cada amostra em cada camada)
    memo: Memo,
    vib_ph: f32,
    // teclas seguras (para mono e arpejo), em ordem de toque
    held: Vec<(u8, f32)>,
    arp_t: f32,
    arp_i: i32,
    arp_dir: i32,
    arp_note: Option<u8>,
    arp_chord_on: bool,
    arp_step: u32,
    /// listas de trabalho do arpejador, já com espaço reservado (a thread de áudio não aloca)
    arp_notes: Vec<(u8, f32)>,
    arp_seq: Vec<(u8, f32)>,
    /// a camada toca o FM-X: os passos do arpejador saem em `arp_ev`, e não nas vozes daqui
    arp_fm: bool,
    arp_ev: Vec<ArpEv>,
    /// desenho do editor de arpejo (ArpPattern = ARP_DESENHO) e as notas dele que estão soando
    pub arp_desenho: [ArpPasso; ARP_PASSOS],
    arp_sons: Vec<ArpSom>,
    /// ZIGZAG do Nord: anda dois e volta um, na direção escolhida (linha ORDEM)
    pub arp_zigzag: bool,
    /// direção das inversões do POLY na linha ORDEM: 0 sobe, 1 desce, 2 sobe e desce, 3 sorteia
    pub arp_poly_dir: u8,
    /// notas da linha ORDEM já tocadas, e a que o passo atual toca (as repetições usam a mesma)
    arp_conta: u32,
    arp_vez: usize,
    /// GATE do desenho: as teclas seguras mudaram desde a última amostra
    arp_mudou: bool,
    /// o passo atual do GATE abre o som (não é pausa e a CHANCE deixou)
    arp_aberto: bool,
    /// volume da camada pelo desenho (GATE e pan), esquerda e direita; [1, 1] = não mexe
    pub arp_lr: [f32; 2],
    /// quanto o volume do GATE anda por amostra (pela dureza)
    arp_lr_k: f32,
    /// e no pan (2 ms)
    arp_pan_k: f32,
    /// a volta do desenho e quantas repetições do passo já saíram
    arp_volta: u32,
    arp_rep: u8,
    arp_toque: u32,
    /// ajustes gerais da 0.34.0
    pub arp_mais: ArpMais,
    arp_ritmo_novo: bool,
    /// 1º passo tocado e o tamanho próprio de cada faixa
    pub arp_ini: u8,
    pub arp_faixas: [u8; ARP_FAIXAS],
    /// o passo de agora, já com cada faixa no lugar dela
    arp_passo: ArpPasso,
    arp_velho: Option<Box<ArpVelho>>,
    arp_velho_livre: Option<Box<ArpVelho>>,
    arp_espera: Vec<ArpEspera>,
    /// passos desde o começo, sem voltar a zero
    arp_total: u32,
    /// o passeio pelos passos e a casa anterior da ORDEM
    arp_pos: usize,
    arp_parou: bool,
    /// relógio que não para (RECOMEÇA = RELÓGIO), em passos
    arp_relogio: f64,
    /// amostras desde a última tecla (um acorde não é tocado todo na mesma amostra)
    arp_desde: u32,
    /// atraso ao acaso deste passo (HUMANO)
    arp_solto: f32,
    arp_rng: u32,
    arp_inicios: u32,
    /// nota tocada antes, de onde sai o deslize
    arp_antes: Option<u8>,
    /// BRILHO no FM-X (filtro da camada): o pedido, em oitavas, e o de agora
    arp_bri: f32,
    pub arp_bri_s: f32,
    /// sobra da voz roubada, que cai a zero em ~3 ms em vez de sumir de uma vez (estalo)
    steal_tail: [f32; 2],
    steal_k: f32,
    /// quantas vozes foram roubadas desde o começo (e quantas delas com a tecla ainda segura)
    pub steals: u64,
    pub steals_held: u64,
    /// 0 = uma voz por vez (a referência dos testes);
    /// 4 ou 8 = vozes juntas em SIMD (`synth_simd.rs`); 0 = uma por vez. Quem escolhe é o `KvEngine`
    pub simd: u8,
    /// só nas ferramentas de teste: funções da biblioteca C trocadas por polinômios (o som muda um pouco)
    pub simd_rapido: bool,
    /// amostras feitas no `render_block_simd`: [uma voz por vez, em SIMD]
    pub simd_quadros: [u64; 2],
}

#[cfg(target_arch = "x86_64")]
#[path = "arpejo.rs"]
mod arpejo;
pub use arpejo::*;
#[path = "synth_simd.rs"]
mod simd;

impl KvSynth {
    pub fn new(sample_rate: f32) -> Self {
        crate::synth_engines::warm_up();
        crate::oversample::warm_up();
        Self {
            sr: sample_rate,
            voices: [Voice::default(); MAX_VOICES],
            max_voices: 12,
            ext: (0..MAX_VOICES).map(|_| ExtVoice::default()).collect(),
            realismo: 0.0,
            abre: Abre::novo(),
            ext_lados: std::array::from_fn(|_| (0..MAX_VOICES).map(|_| Default::default()).collect()),
            engine: Engine::Analog,
            table: 0,
            fm4: crate::synth_engines::Fm4Op::default(),
            vco: crate::synth_engines::VcoMix::default(),
            env_lfo_trig: false,
            clock: 0,
            rng: 0x5EED_1234,
            wave: Wave::Saw,
            osc_ctrl: 0.0,
            pitch_semis: 0.0,
            osc_env: 0.0,
            osc_env_on: true,
            arp_hold: false,
            keys_down: 0,
            filter_on: true,
            filter: Filter::Lp24,
            filter_hq: false,
            filter_fiel: false,
            oversample: 0,
            cutoff: 20000.0,
            resonance: 0.0,
            filter_env: 0.0,
            attack: 0.0,
            decay: 45.0,
            sustain: 1.0,
            release: 0.05,
            mono: false,
            legato: false,
            glide: 0.0,
            unison: 0,
            lfo_shape: LfoShape::Triangle,
            lfo_rate: 6.0,
            lfo_amount: 0.0,
            lfo_dest: LfoDest::Off,
            vibrato: Vibrato::Off,
            vib_rate: 5.4,
            vib_depth: 15.0,
            vibrato_ctrl: 0.0,
            arp: Arp::Off,
            arp_range: 1.0,
            arp_bpm: 120.0,
            arp_pattern: 0,
            arp_plen: 8,
            vib_delay: 0.4,
            analog: 0.5,
            tolerancia: 0.0,
            bend_cents: 0.0,
            uni_detune: UNI_DETUNE_DEFAULT,
            fenv_own: false,
            fenv_attack: 0.0,
            fenv_decay: 45.0,
            fenv_sustain: 1.0,
            fenv_release: 0.05,
            fenv_invert: false,
            key_track: 0.5,
            vel_amp: 0.65,
            vel_filter: 1.0,
            env_ctrl: 0.0,
            osc2_level: 0.0,
            osc2_wave: Osc2Wave::Saw,
            osc2_semis: 0.0,
            osc2_cents: 0.0,
            sub_level: 0.0,
            noise_level: 0.0,
            ring_depth: 0.0,
            ring_speed: 30.0,
            ring_env: 0.0,
            hp_cutoff: 10.0,
            hp_res: 0.0,
            glide_legato_only: false,
            priority: Priority::Last,
            duo: false,
            accent: 0.0,
            drive: 0.0,
            osc3_level: 0.0,
            osc3_wave: Osc2Wave::Saw,
            osc3_semis: 0.0,
            osc3_cents: 0.0,
            ladder_slope: 0,
            overload: 0.0,
            fine_cents: 0.0,
            arp_sync: 0,
            tempo: 120.0,
            morph_src: [0.0; 3],
            morph: [[0.0; MORPH_N]; 3],
            morph_s: [0.0; 3],
            smp: None,
            smp_gain: 1.0,
            lfo_ph: 0.0,
            lfo_sh: 0.0,
            lfo_volta: 0,
            dc: [0.0; 4],
            ext_svf: [[0.0; 2]; 4],
            ext_ladder: [[0.0; 8]; 2],
            ext_xp: [0.0; 2],
            pan_gains: [(0.0, 0.0); MAX_OSC],
            uni_det: [0.0; MAX_OSC],
            pan_key: None,
            memo: Memo::default(),
            vib_ph: 0.0,
            held: Vec::with_capacity(128),
            arp_t: 0.0,
            arp_i: -1,
            arp_dir: 1,
            arp_note: None,
            arp_chord_on: false,
            arp_step: 0,
            arp_notes: Vec::with_capacity(128),
            arp_seq: Vec::with_capacity(128 * ARP_MAX_RANGE),
            arp_fm: false,
            arp_ev: Vec::with_capacity(ARP_EV_MAX),
            arp_desenho: [ArpPasso::vazio(); ARP_PASSOS],
            // (o GATE segura todas as teclas)
            arp_sons: Vec::with_capacity(128),
            arp_zigzag: false,
            arp_poly_dir: 0,
            arp_conta: 0,
            arp_vez: 0,
            arp_mudou: false,
            arp_aberto: false,
            arp_lr: [1.0; 2],
            arp_lr_k: 1.0 - (-1.0 / (0.0015 * sample_rate)).exp(),
            arp_pan_k: 1.0 - (-1.0 / (0.002 * sample_rate)).exp(),
            arp_volta: 0,
            // nada para repetir até o primeiro passo
            arp_rep: 4,
            arp_toque: 0,
            arp_mais: ArpMais::default(),
            arp_ritmo_novo: false,
            arp_ini: 0,
            arp_faixas: [0; ARP_FAIXAS],
            arp_passo: ArpPasso::vazio(),
            arp_velho: None,
            arp_velho_livre: Some(Box::new(ArpVelho { passos: [ArpPasso::vazio(); ARP_PASSOS], plen: 1, ini: 0, faixas: [0; ARP_FAIXAS] })),
            arp_espera: Vec::with_capacity(ARP_SONS_MAX),
            arp_total: 0,
            arp_pos: 0,
            arp_parou: false,
            arp_relogio: 0.0,
            arp_desde: 0,
            arp_solto: 0.0,
            arp_rng: 1,
            arp_inicios: 0,
            arp_antes: None,
            arp_bri: 0.0,
            arp_bri_s: 0.0,
            steal_tail: [0.0; 2],
            steal_k: (-1.0 / (0.003 * sample_rate)).exp(),
            steals: 0,
            steals_held: 0,
            simd: 0,
            simd_rapido: false,
            simd_quadros: [0; 2],
        }
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        self.rng as f32 / u32::MAX as f32
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// Troca a amostra que a camada toca no lugar do oscilador (None = oscilador). Devolve a
    /// anterior para ser liberada fora da thread de áudio.
    pub fn set_sample(&mut self, bank: Option<Arc<Bank>>) -> Option<Arc<Bank>> {
        let same = match (&self.smp, &bank) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            (None, None) => true,
            _ => false,
        };
        if same {
            return None;
        }
        // as notas que liam o banco anterior param de ler (os índices são de outro banco)
        for v in self.voices.iter_mut() {
            v.smp.ok = false;
        }
        std::mem::replace(&mut self.smp, bank)
    }

    /// MORPH do volume da camada, na unidade do fader (0..1): o motor soma ao volume da camada
    /// (como no Nord, o morph leva o volume de um valor a outro, inclusive a partir de zero).
    pub fn morph_volume(&self) -> f32 {
        (0..3).map(|k| self.morph_src[k].clamp(0.0, 1.0) * self.morph[k][MORPH_VOL]).sum()
    }

    /// Atraso que a SOBREAMOSTRAGEM põe no som desta camada (amostras da taxa base), para o motor
    /// alinhar as seções. `fm` = a camada toca pelo FM-X (que só passa pelo filtro daqui).
    pub fn latency(&self, fm: bool) -> f32 {
        use crate::latcomp::lat;
        let lvl = self.oversample;
        if lvl == 0 {
            return 0.0;
        }
        let smp = self.smp.is_some();
        if fm && !smp {
            // FM-X a 2x (ECONÔMICA e MÁXIMA), depois só o filtro
            return lat::DOWN2;
        }
        let osc = if smp {
            0.0
        } else if self.engine != Engine::Analog {
            if self.engine.aliases() {
                if lvl >= 2 { lat::DOWN4 } else { lat::DOWN2 }
            } else {
                0.0
            }
        } else if lvl >= 2 && self.wave != Wave::Sine {
            lat::DOWN4
        } else {
            0.0
        };
        let stage = if lvl >= 2 { lat::OS4 } else { lat::OS2 };
        let drive = if self.drive.clamp(0.0, 1.0) > 0.0 { stage } else { 0.0 };
        let out = if smp { 0.0 } else { stage };
        osc + drive + out
    }

    fn note_freq(&self, n: u8) -> f32 {
        440.0 * 2f32.powf((f32::from(n) - 69.0 + self.pitch_semis + self.fine_cents * 0.01) / 12.0)
    }

    /// Voz a roubar quando todas estão tocando (ver `start_voice`).
    fn steal_pick(&self) -> usize {
        let mut best: Option<(f32, u64, usize)> = None;
        for (i, v) in self.voices.iter().enumerate().filter(|(_, v)| v.active && !v.gate) {
            let k = (v.amp.v, v.age, i);
            if best.map_or(true, |b| k.0 < b.0 || (k.0 == b.0 && k.1 < b.1)) {
                best = Some(k);
            }
        }
        if let Some(b) = best {
            return b.2;
        }
        let held = self.voices.iter().filter(|v| v.active && v.gate).count();
        let bass = self.voices.iter().filter(|v| v.active && v.gate).map(|v| v.note).min().unwrap_or(0);
        let mut best = (u64::MAX, 0usize);
        for (i, v) in self.voices.iter().enumerate().filter(|(_, v)| v.active) {
            if held >= 3 && v.note == bass {
                continue;
            }
            if v.age < best.0 {
                best = (v.age, i);
            }
        }
        best.1
    }

    fn start_voice(&mut self, note: u8, vel: f32, glide_from: Option<f32>) -> usize {
        // POLIFONIA limita quantas tocam juntas (dosa a CPU). Ordem: voz livre; senão a voz já
        // solta mais baixa (a que menos se ouve sumir); senão a tecla segura mais antiga, menos a
        // mais grave (o baixo do acorde) quando há 3 ou mais seguras.
        let playing = self.voices.iter().filter(|v| v.active).count();
        let idx = if playing >= self.max_voices.clamp(1, MAX_VOICES) { None } else { self.voices.iter().position(|v| !v.active) };
        let i = match idx {
            Some(i) => i,
            None => self.steal_pick(),
        };
        if self.voices[i].active {
            self.steals += 1;
            if self.voices[i].gate {
                self.steals_held += 1;
            }
            // voz roubada ainda soando: a saída dela não pode sumir de um quadro para o outro
            self.steal_tail[0] += self.voices[i].last[0];
            self.steal_tail[1] += self.voices[i].last[1];
        }
        self.clock += 1;
        let f = self.note_freq(note);
        let r = [self.rand(), self.rand(), self.rand()];
        let smp = self.smp.as_ref().map(|b| b.smp_start(note, vel, self.sr)).unwrap_or_default();
        let mut osc = [Osc::default(); MAX_OSC];
        for (k, o) in osc.iter_mut().enumerate() {
            // fases livres como nos analógicos (as serras do super-saw começam espalhadas)
            o.ph = self.rand() * if k == 0 && self.analog < 0.05 { 0.0 } else { 1.0 };
        }
        let v = &mut self.voices[i];
        *v = Voice {
            active: true,
            note,
            gate: true,
            vel,
            freq: glide_from.unwrap_or(f),
            target_freq: f,
            osc,
            amp: Env { v: 0.0, stage: 1 },
            fenv: Env { v: 0.0, stage: 1 },
            drift: (r[0] - 0.5) * 2.0,
            drift_target: (r[1] - 0.5) * 2.0,
            cut_var: (r[2] - 0.5) * 2.0,
            age: self.clock,
            rng: (r[0] * 1e9) as u32 | 1,
            freq2: f,
            target_freq2: f,
            pan: [1.0; 2],
            acc_env: if self.accent > 0.0 && vel >= ACCENT_VEL { 1.0 } else { 0.0 },
            smp,
            // 3º oscilador livre, sem gastar sorteio (os sons sem ele ficam iguais)
            osc3: Osc { ph: (r[1] * 7.31).fract(), ..Default::default() },
            ..Default::default()
        };
        if self.engine != Engine::Analog {
            let sub = self.sub();
            let seed = (r[1] * 1e9) as u32;
            self.ext[i].start(self.engine, sub, f, vel, self.sr, seed);
            self.ext[i].real = self.realismo > 0.0;
            if self.realismo > 0.0 {
                for (k, x) in self.ext_lados.iter_mut().map(|x| &mut x[i]).enumerate() {
                    x.real = true;
                    x.start(self.engine, sub, f, vel, self.sr, seed.rotate_left(7 + 9 * k as u32) ^ 0x5A5A_1234);
                }
            }
            self.voices[i].lados = self.realismo > 0.0;
        }
        if self.realismo > 0.0 {
            // cada nota sai de um lugar um pouco diferente, com um volume e uma afinação um pouco
            // diferentes, como as placas de voz de um synth de verdade
            let x = ((r[2] * 7919.0).fract() - 0.5) * 2.0;
            let lado = if self.clock % 2 == 0 { 1.0 } else { -1.0 };
            let grave = ((f - 90.0) / 200.0).clamp(0.0, 1.0);
            let pan = lado * (0.10 + 0.14 * x.abs()) * grave * self.realismo;
            let vol = 10f32.powf(((r[1] * 104_729.0).fract() - 0.5) * 1.4 * self.realismo / 20.0);
            let v = &mut self.voices[i];
            v.pan = [(1.0 - pan) * vol, (1.0 + pan) * vol];
            v.desvio = x * 2.0 * self.realismo;
        }
        if self.tolerancia > 0.0 {
            // a placa desta voz: sempre a mesma diferença, para qualquer nota que caia nela
            let (k, t) = (cartao_da_voz(i), self.tolerancia);
            let v = &mut self.voices[i];
            v.desvio += k[0] * 3.0 * t;
            v.tol_oct = k[1] * 0.12 * t;
            v.tol_env = k[2] * 0.12 * t;
            let g = 10f32.powf(k[3] * 0.5 * t / 20.0);
            v.pan = [v.pan[0] * g, v.pan[1] * g];
        }
        i
    }

    /// MONO/LEGATO sem arpejo: a nota que o OSC 1 toca (pela prioridade) e a do OSC 2 (no DUO,
    /// a mais aguda; senão a mesma). `None` sem teclas seguras.
    fn mono_pick(&self) -> Option<(u8, u8)> {
        let last = self.held.last()?.0;
        let lo = self.held.iter().map(|x| x.0).min()?;
        let hi = self.held.iter().map(|x| x.0).max()?;
        if self.duo {
            return Some((lo, hi));
        }
        let n = match self.priority {
            Priority::Last => last,
            Priority::Low => lo,
            Priority::High => hi,
        };
        Some((n, n))
    }

    fn sub(&self) -> u8 {
        match self.wave {
            Wave::Saw => 0,
            Wave::SuperSaw => 1,
            Wave::Pulse => 2,
            Wave::Triangle => 3,
            // ESAW/ESQUARE só existem no ANALOG: nos outros motores valem como a última variação
            Wave::Sine | Wave::ESaw | Wave::ESquare => 4,
        }
    }

    fn voice_on(&mut self, note: u8, vel: f32) {
        if self.mono {
            let (n1, n2) = if self.arp == Arp::Off { self.mono_pick().unwrap_or((note, note)) } else { (note, note) };
            let cur = self.voices.iter().position(|v| v.active && v.gate);
            if let Some(i) = cur {
                let glide = self.glide > 0.0;
                let (f, f2) = (self.note_freq(n1), self.note_freq(n2));
                let keep = (self.priority != Priority::Last || self.duo) && self.voices[i].note == n1 && self.voices[i].target_freq2 == f2;
                if keep {
                    // a nota que soa não mudou (prioridade grave/aguda): nada a refazer
                    return;
                }
                let accent = self.accent > 0.0 && vel >= ACCENT_VEL;
                let v = &mut self.voices[i];
                v.note = n1;
                v.target_freq = f;
                v.target_freq2 = f2;
                if !glide {
                    v.freq = f;
                    v.freq2 = f2;
                }
                if !self.legato {
                    v.amp.stage = 1;
                    v.fenv.stage = 1;
                    v.vel = vel;
                    if accent {
                        v.acc_env = 1.0;
                    }
                }
                return;
            }
            // voz solta ainda soando: glide a partir dela (no GLIDE "só ligado", não)
            let glide_from = self.glide > 0.0 && !self.glide_legato_only;
            let from = self.voices.iter().filter(|v| v.active).max_by_key(|v| v.age).map(|v| v.freq);
            for v in self.voices.iter_mut() {
                if v.active {
                    v.gate = false;
                    v.amp.stage = 3;
                    v.fenv.stage = 3;
                }
            }
            let i = self.start_voice(n1, vel, if glide_from { from } else { None });
            let f2 = self.note_freq(n2);
            self.voices[i].freq2 = f2;
            self.voices[i].target_freq2 = f2;
            return;
        }
        // a mesma nota tocada de novo: reaproveita a voz
        for v in self.voices.iter_mut() {
            if v.active && v.note == note && v.gate {
                v.gate = false;
                v.amp.stage = 3;
                v.fenv.stage = 3;
            }
        }
        self.start_voice(note, vel, None);
    }

    fn voice_off(&mut self, note: u8) {
        if self.mono {
            // volta para a tecla ainda segura que a prioridade escolhe
            if self.arp == Arp::Off {
                if let Some((n, n2)) = self.mono_pick() {
                    let (f, f2) = (self.note_freq(n), self.note_freq(n2));
                    let glide = self.glide > 0.0;
                    if let Some(v) = self.voices.iter_mut().find(|v| v.active && v.gate) {
                        v.note = n;
                        v.target_freq = f;
                        v.target_freq2 = f2;
                        if !glide {
                            v.freq = f;
                            v.freq2 = f2;
                        }
                    }
                    return;
                }
            }
        }
        for v in self.voices.iter_mut() {
            if v.active && v.gate && (v.note == note || self.mono) {
                v.gate = false;
                v.amp.stage = 3;
                v.fenv.stage = 3;
            }
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(note);
        }
        let vel = f32::from(velocity.min(127)) / 127.0;
        // KB HOLD: o primeiro toque depois de soltar tudo começa um acorde novo
        let segura = self.arp != Arp::Off && self.arp_segurando();
        if segura && self.keys_down == 0 && !self.arp_mais.soma {
            self.held.clear();
        }
        self.keys_down += 1;
        let tinha = self.held.len();
        self.held.retain(|x| x.0 != note);
        self.arp_mudou = true;
        if segura && self.arp_mais.soma && self.held.len() < tinha {
            // HOLD que soma: a tecla repetida sai do acorde
            if self.held.is_empty() {
                self.arp_stop();
            }
            return;
        }
        self.held.push((note, vel));
        if self.arp != Arp::Off {
            // CADA TECLA: as notas de um mesmo acorde (30 ms) contam como uma só
            let nova = self.arp_mais.gatilho == 1 && self.arp_desde as f32 > 0.03 * self.sr;
            if self.held.len() == 1 || nova {
                self.arp_comeca();
            }
            self.arp_desde = 0;
            return;
        }
        self.voice_on(note, vel);
    }

    pub fn note_off(&mut self, note: u8) {
        self.keys_down = self.keys_down.saturating_sub(1);
        if self.arp != Arp::Off && self.arp_segurando() {
            return;
        }
        self.held.retain(|x| x.0 != note);
        self.arp_mudou = true;
        if self.arp != Arp::Off {
            if self.held.is_empty() {
                self.arp_stop();
            }
            return;
        }
        self.voice_off(note);
        if self.keys_down == 0 {
            self.reset_transientes();
        }
    }

    /// O KB HOLD vale nesta camada?
    fn arp_segurando(&self) -> bool {
        self.arp_hold && !self.arp_mais.fora_do_hold
    }

    /// Começa do primeiro passo, já; no RELÓGIO, entra no passo em que o relógio está.
    fn arp_comeca(&mut self) {
        self.arp_i = -1;
        self.arp_dir = 1;
        self.arp_step = 0;
        self.arp_volta = 0;
        self.arp_rep = 4;
        self.arp_conta = 0;
        self.arp_total = 0;
        self.arp_t = if self.arp_desenhado() { self.arp_cheio() } else { 1.0 };
        self.arp_pos = 0;
        self.arp_parou = false;
        self.arp_solto = 0.0;
        self.arp_espera.clear();
        // o sorteio do arpejo começa igual em todas as camadas (GROUP) e muda a cada começo
        self.arp_inicios = self.arp_inicios.wrapping_add(1);
        self.arp_rng = self.arp_inicios.wrapping_mul(0x9E37_79B9) | 1;
        if self.arp_mais.gatilho == 2 {
            let n = self.arp_relogio.floor();
            self.arp_t = (self.arp_relogio - n) as f32;
            self.arp_total = (n as u64 % (1 << 24)) as u32 + 1;
            let t = u32::from(self.arp_tamanho().1);
            self.arp_step = self.arp_total % t;
            self.arp_volta = self.arp_total / t;
            // o suingue faz o passo par durar mais; a marca do passo seguinte é a mesma
            if self.arp_total % 2 == 0 {
                self.arp_t += self.arp_cheio() - 1.0;
            }
        }
    }

    fn arp_sorte(&mut self) -> f32 {
        self.arp_rng ^= self.arp_rng << 13;
        self.arp_rng ^= self.arp_rng >> 17;
        self.arp_rng ^= self.arp_rng << 5;
        self.arp_rng as f32 / u32::MAX as f32
    }

    /// Põe um ajuste de `ARP_MAIS_PARAMS`.
    pub fn set_arp_mais(&mut self, k: usize, v: f32) {
        let n = v.round().max(0.0) as u8;
        match k {
            11 => self.arp_ini = n.min(ARP_PASSOS as u8 - 1),
            12 if n != self.arp_mais.vaga && self.arp_mais.troca > 0 && self.arp != Arp::Off && !self.held.is_empty() && self.arp_pattern == ARP_DESENHO => {
                // tocando: o desenho de agora continua até a hora de trocar (os passos novos chegam
                // logo depois deste número)
                if self.arp_velho.is_none() {
                    if let Some(mut b) = self.arp_velho_livre.take() {
                        *b = ArpVelho { passos: self.arp_desenho, plen: self.arp_plen, ini: self.arp_ini, faixas: self.arp_faixas };
                        self.arp_velho = Some(b);
                    }
                }
            }
            26.. => {
                if let Some(x) = self.arp_faixas.get_mut(k - 26) {
                    *x = n.min(ARP_PASSOS as u8);
                }
            }
            _ => {}
        }
        self.arp_mais.poe(k, v);
        let novo = self.arp_mais.age_no_ritmo();
        if novo != self.arp_ritmo_novo {
            let antes = self.arp_desenhado();
            self.arp_ritmo_novo = novo;
            if antes != self.arp_desenhado() {
                self.arp_stop();
                self.arp_rep = 4;
            }
        }
        if (k == 20 || k == 21) && self.arp != Arp::Off {
            self.arp_mudou = true;
        }
        if k == 23 && self.arp_mais.fora_do_hold && self.keys_down == 0 {
            self.held.clear();
            self.arp_stop();
        }
    }

    /// Toca pelo caminho do desenho: o DESENHO ou um ritmo pronto com ordem ou ajuste novo.
    #[inline]
    fn arp_desenhado(&self) -> bool {
        self.arp_pattern == ARP_DESENHO || self.arp_ritmo_novo || self.arp as u8 > Arp::Gate as u8
    }

    /// 1º passo e quantos passos o ritmo de agora tem
    fn arp_tamanho(&self) -> (u8, u8) {
        let (ini, n) = match &self.arp_velho {
            _ if self.arp_pattern == 0 => (0, 1),
            _ if self.arp_pattern != ARP_DESENHO => (0, self.arp_plen),
            Some(v) => (v.ini, v.plen),
            None => (self.arp_ini, self.arp_plen),
        };
        let ini = ini.min(ARP_PASSOS as u8 - 1);
        (ini, n.clamp(1, ARP_PASSOS as u8 - ini))
    }

    /// O passo na posição `i`, com as faixas de tamanho próprio na posição delas.
    fn arp_monta(&self, i: usize) -> ArpPasso {
        if self.arp_pattern != ARP_DESENHO {
            // ritmo pronto: pausa, nota, acento ou oitava acima, sempre na ORDEM
            let x = if self.arp_pattern == 0 { 2 } else { ARP_PATTERNS[usize::from(self.arp_pattern).min(ARP_PATTERNS.len() - 1)][i % 16] };
            let mut p = ArpPasso::vazio();
            p.ordem = x > 0;
            p.volume = if x == 2 { 1.0 } else { 0.75 };
            p.dura = 1.0;
            p.altura = if x == 3 { 12 } else { 0 };
            return p;
        }
        let (passos, faixas) = match &self.arp_velho {
            Some(v) => (&v.passos, &v.faixas),
            None => (&self.arp_desenho, &self.arp_faixas),
        };
        let mut p = passos[i];
        for (f, &n) in faixas.iter().enumerate() {
            if n == 0 {
                continue;
            }
            let q = &passos[self.arp_total as usize % usize::from(n)];
            match f {
                ARP_F_VOLUME => p.volume = q.volume,
                ARP_F_DURA => p.dura = q.dura,
                ARP_F_ALTURA => p.altura = q.altura,
                ARP_F_REPETE => p.repete = q.repete,
                ARP_F_CHANCE => p.chance = q.chance,
                ARP_F_LADO => p.pan = q.pan,
                ARP_F_BRILHO => p.brilho = q.brilho,
                _ => p.atraso = q.atraso,
            }
        }
        p
    }

    /// Quanto dura o passo de agora: com o SUINGUE, o ímpar dura mais e o par menos.
    fn arp_cheio(&self) -> f32 {
        // (o total já conta o passo que está soando)
        let s = 0.5 * self.arp_mais.swing;
        if self.arp_total % 2 == 1 { 1.0 + s } else { 1.0 - s }
    }

    /// Nota do arpejador: nas vozes daqui ou, com `arp_fm`, para o FM-X.
    fn arp_on(&mut self, note: u8, vel: f32) {
        if self.arp_fm {
            self.arp_manda(ArpEv::On(note, (vel * 127.0).round().clamp(1.0, 127.0) as u8));
        } else {
            self.voice_on(note, vel);
        }
    }

    fn arp_off(&mut self, note: u8) {
        if self.arp_fm {
            self.arp_manda(ArpEv::Off(note));
        } else {
            self.voice_off(note);
        }
    }

    fn arp_manda(&mut self, e: ArpEv) {
        // cheia, a fila não cresce (a thread de áudio não aloca)
        if self.arp_ev.len() < ARP_EV_MAX {
            self.arp_ev.push(e);
        }
    }

    /// Diz se a camada toca o FM-X. Na troca, a nota do arpejo que soava é solta no motor antigo;
    /// as teclas seguras continuam no arpejo.
    pub fn set_arp_fm(&mut self, on: bool, fm: &mut crate::fm::KvFm) {
        if on != self.arp_fm {
            self.arp_stop();
            self.arp_passa(fm);
            self.arp_fm = on;
            self.arp_mudou = true;
        }
    }

    /// FM-X com o arpejador ligado: anda uma amostra. Verdadeiro = há notas para `arp_passa`.
    #[inline]
    pub fn arp_anda(&mut self) -> bool {
        self.arp_tick();
        !self.arp_ev.is_empty()
    }

    /// Entrega ao FM-X as notas do arpejador que estavam na fila.
    pub fn arp_passa(&mut self, fm: &mut crate::fm::KvFm) {
        for e in self.arp_ev.drain(..) {
            match e {
                ArpEv::On(n, v) => fm.note_on(n, v),
                ArpEv::Off(n) => fm.solta(Some(n)),
                ArpEv::Desliza(semis, t) => fm.desliza(semis, t),
                ArpEv::Solta => fm.solta(None),
            }
        }
    }

    /// Troca o RITMO. Entrando no desenho ou saindo dele, o que soava é solto.
    pub fn set_arp_pattern(&mut self, p: u8) {
        if (p == ARP_DESENHO) != (self.arp_pattern == ARP_DESENHO) {
            self.arp_stop();
            self.arp_rep = 4;
            self.arp_mudou = true;
            self.arp_larga_velho();
        }
        self.arp_pattern = p;
    }

    /// Dureza do GATE (ENV do Nord): 0 = macio, 1 = duro. A passagem do volume vai de 120 ms a 1,5 ms.
    pub fn set_arp_dureza(&mut self, h: f32) {
        let t = 0.0015 * 80f32.powf(1.0 - h.clamp(0.0, 1.0));
        self.arp_lr_k = 1.0 - (-1.0 / (t * self.sr)).exp();
    }

    /// O desenho está mexendo no volume da camada?
    #[inline]
    pub fn arp_mexe(&self) -> bool {
        self.arp != Arp::Off && self.arp_desenhado() || self.arp_lr != [1.0; 2] || self.arp_bri_s != 0.0
    }

    /// Alguma voz ainda soa com o BRILHO ou o DESLIZE do arpejo? (O caminho em SIMD não os tem.)
    pub fn arp_nas_vozes(&self) -> bool {
        self.voices.iter().any(|v| v.active && (v.arp_cut != 0.0 || v.arp_gl != 0.0))
    }

    /// Fim da troca de vaga: vale o desenho novo.
    fn arp_larga_velho(&mut self) {
        if let Some(v) = self.arp_velho.take() {
            self.arp_velho_livre = Some(v);
        }
    }

    /// Uma amostra do volume da camada: o corte do GATE e o pan do passo.
    fn arp_lr_anda(&mut self) {
        let mut quer = [1.0f32; 2];
        let mut k = self.arp_pan_k;
        if self.arp != Arp::Off && self.arp_desenhado() {
            let p = &self.arp_passo;
            let mut v = 1.0;
            if self.arp == Arp::Gate {
                let rep = f32::from(p.repete);
                let t = self.arp_t - p.atraso;
                let k0 = (t.clamp(0.0, 0.9999) * rep).floor();
                let f = t * rep - k0;
                v = if self.arp_aberto && !self.arp_parou && t >= 0.0 && f < p.dura * self.arp_mais.dura { p.volume * self.arp_some(k0) } else { 0.0 };
                k = self.arp_lr_k;
            }
            quer = [v * (2.0 - 2.0 * p.pan).min(1.0), v * (2.0 * p.pan).min(1.0)];
        }
        let b = if self.arp == Arp::Off || !self.arp_fm { 0.0 } else { self.arp_bri };
        self.arp_bri_s += (b - self.arp_bri_s) * self.arp_pan_k;
        if (self.arp_bri_s - b).abs() < 1e-5 {
            self.arp_bri_s = b;
        }
        for (a, q) in self.arp_lr.iter_mut().zip(quer) {
            *a += (q - *a) * k;
            if (*a - q).abs() < 1e-5 {
                *a = q;
            }
        }
    }

    /// Volume da repetição `k` do passo (0 = a primeira), pelo SOME/CRESCE.
    fn arp_some(&self, k: f32) -> f32 {
        let (x, n) = (self.arp_mais.rep_vol, f32::from(self.arp_passo.repete));
        if x < 0.0 { 1.0 + x * k / n } else { 1.0 - x * (n - 1.0 - k).max(0.0) / n }
    }

    fn arp_stop(&mut self) {
        self.arp_mudou = true;
        self.arp_espera.clear();
        self.arp_antes = None;
        self.arp_bri = 0.0;
        while let Some(s) = self.arp_sons.pop() {
            self.arp_off(s.nota);
        }
        if let Some(n) = self.arp_note.take() {
            self.arp_off(n);
        }
        if self.arp_chord_on && self.arp_fm {
            self.arp_manda(ArpEv::Solta);
            self.arp_chord_on = false;
        }
        if self.arp_chord_on {
            for v in self.voices.iter_mut() {
                if v.gate {
                    v.gate = false;
                    v.amp.stage = 3;
                    v.fenv.stage = 3;
                }
            }
            self.arp_chord_on = false;
        }
    }

    /// Uma amostra do desenho: solta o que venceu, toca as repetições do passo e o passo seguinte.
    fn arp_desenha(&mut self, anda: f32) {
        if self.arp == Arp::Gate {
            if self.arp_mudou {
                self.arp_segura();
            }
            let cheio = self.arp_cheio();
            if self.arp_t >= cheio {
                self.arp_t -= cheio;
                self.arp_proximo();
            }
            return;
        }
        let mut i = 0;
        while i < self.arp_sons.len() {
            self.arp_sons[i].falta -= anda;
            if self.arp_sons[i].falta <= 0.0 {
                let s = self.arp_sons.remove(i);
                self.arp_off(s.nota);
            } else {
                i += 1;
            }
        }
        self.arp_espalha_anda(anda);
        self.arp_repete();
        let cheio = self.arp_cheio();
        if self.arp_t < cheio {
            return;
        }
        self.arp_t -= cheio;
        self.arp_rep = if self.arp_proximo() { 0 } else { 4 };
        self.arp_repete();
    }

    /// Toca o passo e as repetições dele, cada uma na sua hora.
    fn arp_repete(&mut self) {
        let rep = self.arp_passo.repete;
        // o ATRASO do passo e o HUMANO empurram todas juntas, sem sair do passo
        let atraso = self.arp_passo.atraso + self.arp_solto;
        let cheio = self.arp_cheio();
        if self.arp_rep < rep && self.arp_t < cheio && self.arp_t >= atraso + f32::from(self.arp_rep) * ((cheio - atraso) / f32::from(rep)) {
            self.arp_toca_passo();
            self.arp_rep += 1;
        }
    }

    /// Notas do ESPALHAR que chegaram na vez.
    fn arp_espalha_anda(&mut self, anda: f32) {
        let mut i = 0;
        while i < self.arp_espera.len() {
            self.arp_espera[i].falta -= anda;
            if self.arp_espera[i].falta <= 0.0 {
                let e = self.arp_espera.remove(i);
                self.arp_acende(e);
            } else {
                i += 1;
            }
        }
    }

    /// Vai para o passo seguinte. Falso = pausa. A CHANCE vale para o passo inteiro, com as
    /// repetições.
    fn arp_proximo(&mut self) -> bool {
        // hora de entrar o desenho da vaga nova? (0 já, 1 no passo, 2 a cada 4 passos, 3 no fim)
        if self.arp_velho.is_some() {
            let fim = self.arp_step >= u32::from(self.arp_tamanho().1);
            let sai = match self.arp_mais.troca {
                0 | 1 => true,
                2 => self.arp_total % 4 == 0,
                _ => fim,
            };
            if sai {
                self.arp_larga_velho();
                if self.arp_mais.troca != 1 {
                    self.arp_step = 0;
                    self.arp_volta = 0;
                }
            }
        }
        let (ini, n) = self.arp_tamanho();
        let n = u32::from(n);
        if self.arp_step >= n {
            self.arp_step = 0;
            self.arp_volta = self.arp_volta.wrapping_add(1);
        }
        let m = self.arp_mais;
        if m.voltas > 0 && self.arp_volta >= m.voltas {
            self.arp_parou = true;
        }
        let (c, casas) = (self.arp_step as usize, n as usize);
        // por onde o desenho anda: frente, ré, vai e volta (uma volta cada), sorteia, passeia
        let pos = match m.anda {
            0 => c,
            1 => casas - 1 - c,
            2 => casa_da_vez(2, self.arp_volta as usize % 1024 * casas + c, casas, 0, 0.0),
            3 => casa_da_vez(3, c, casas, 0, self.arp_sorte()),
            _ => {
                let s = self.arp_sorte();
                casa_da_vez(11, self.arp_total as usize, casas, self.arp_pos.min(casas - 1), s)
            }
        };
        self.arp_pos = pos;
        self.arp_passo = self.arp_monta(usize::from(ini) + pos);
        self.arp_step += 1;
        self.arp_total = self.arp_total.wrapping_add(1);
        let p = self.arp_passo;
        let chance = p.chance * m.chance;
        self.arp_solto = if m.humano > 0.0 { m.humano * 0.2 * self.arp_sorte() } else { 0.0 };
        self.arp_aberto = !self.arp_parou && !p.pausa() && condicao(p.condicao, self.arp_volta) && (chance >= 1.0 || self.arp_sorte() < chance);
        self.arp_bri = if self.arp_aberto { p.brilho * m.brilho } else { self.arp_bri };
        self.arp_aberto
    }

    /// As teclas seguras com o ACORDE POR TECLA, cada nota uma vez.
    fn arp_junta(&self, notas: &mut Vec<(u8, f32)>) {
        notas.clear();
        let m = &self.arp_mais;
        if m.acorde == 0 {
            notas.extend_from_slice(&self.held);
            return;
        }
        let mut sai = [0i32; 4];
        for &(t, v) in &self.held {
            let n = acorde_da_tecla(t, m, &mut sai);
            for &x in &sai[..n] {
                if (0..=127).contains(&x) && !notas.iter().any(|y| i32::from(y.0) == x) && notas.len() < notas.capacity() {
                    notas.push((x as u8, v));
                }
            }
        }
    }

    /// GATE do desenho: as teclas seguras tocam sem parar (o passo só corta o volume).
    fn arp_segura(&mut self) {
        self.arp_mudou = false;
        let mut notas = std::mem::take(&mut self.arp_notes);
        self.arp_junta(&mut notas);
        let mut i = 0;
        while i < self.arp_sons.len() {
            let n = self.arp_sons[i].nota;
            if notas.iter().any(|h| h.0 == n) {
                i += 1;
            } else {
                self.arp_sons.remove(i);
                self.arp_off(n);
            }
        }
        for &(n, v) in &notas {
            if self.arp_sons.len() < ARP_SONS_MAX && !self.arp_sons.iter().any(|s| s.nota == n) {
                self.arp_on(n, v);
                self.arp_sons.push(ArpSom { nota: n, falta: f32::INFINITY, toque: 0 });
            }
        }
        self.arp_notes = notas;
    }

    /// Linha ORDEM: a próxima nota do arpejo (ou, no POLY, a próxima inversão do acorde), pela
    /// direção, pelo ZIGZAG e pelas OITAVAS, como no Nord. `notas` = teclas seguras, da grave para
    /// a aguda (ou, na ordem TOCADA, na ordem das teclas).
    fn arp_toca_ordem(&mut self, notas: &[(u8, f32)], p: &ArpPasso, dura: f32) {
        let mut seq = std::mem::take(&mut self.arp_seq);
        seq.clear();
        let r = self.arp_range.clamp(1.0, ARP_MAX_RANGE as f32 + 1.0);
        let (cheias, resto) = (r.floor() as i32, 12.0 * r.fract());
        let baixa = notas.iter().map(|x| i32::from(x.0)).min().unwrap_or(0);
        for o in 0..=cheias {
            for &(n, v) in notas {
                let (n, sobe) = (i32::from(n), 12 * o);
                if (o < cheias || ((n - baixa) as f32) < resto - 1e-3) && n + sobe <= 127 && seq.len() < seq.capacity() {
                    seq.push(((n + sobe) as u8, v));
                }
            }
        }
        // POLY: uma janela do tamanho do acorde que anda pela lista (as inversões)
        let poly = matches!(self.arp, Arp::Poly);
        let mut janela = 1;
        if poly {
            seq.sort_unstable_by_key(|x| x.0);
            seq.dedup_by_key(|x| x.0);
            janela = notas.len().min(seq.len());
        }
        let casas = seq.len() + 1 - janela;
        if self.arp_rep == 0 {
            let dir = if poly { self.arp_poly_dir } else { self.arp.direcao() };
            let c = self.arp_conta as usize + self.arp_mais.comeca;
            self.arp_conta = self.arp_conta.wrapping_add(1);
            // ZIGZAG: 0, 2, 1, 3, 2, 4...
            let c = if self.arp_zigzag { c / 2 + 2 * (c % 2) } else { c };
            let s = self.arp_sorte();
            self.arp_vez = casa_da_vez(dir, c, casas, self.arp_vez, s);
            if self.arp_mais.varia > 0.0 && self.arp_sorte() < self.arp_mais.varia {
                self.arp_vez = casa_da_vez(3, 0, casas, 0, self.arp_sorte());
            }
        }
        // (as teclas podem ter mudado entre duas repetições)
        let k = self.arp_vez.min(casas - 1);
        let sobe = i32::from(p.altura) + self.arp_desloca();
        for &(n, v) in &seq[k..k + janela] {
            self.arp_pede(i32::from(n) + sobe, v, dura);
        }
        self.arp_seq = seq;
    }

    /// Toca as linhas acesas do passo atual com as teclas seguras agora. ORDEM: DOWN conta as
    /// linhas da aguda para a grave e RND sorteia a nota de cada linha; as outras tocam como está
    /// desenhado. OITAVAS: cada volta do desenho sobe uma oitava.
    fn arp_toca_passo(&mut self) {
        let p = self.arp_passo;
        let mut notes = std::mem::take(&mut self.arp_notes);
        self.arp_junta(&mut notes);
        let len = notes.len();
        let sobe = i32::from(p.altura) + self.arp_desloca() + 12 * (self.arp_volta % self.arp_range.clamp(1.0, ARP_MAX_RANGE as f32 + 1.0) as u32) as i32;
        let dura = p.dura * self.arp_mais.dura / f32::from(p.repete);
        self.arp_toque = self.arp_toque.wrapping_add(1);
        let espera = self.arp_espera.len();
        if len > 0 {
            if p.ordem && self.arp == Arp::Tocada {
                self.arp_toca_ordem(&notes, &p, dura);
            }
            // (as notas seguras não se repetem: a ordenação instável dá o mesmo resultado e não aloca)
            notes.sort_unstable_by_key(|x| x.0);
            if p.ordem && self.arp != Arp::Tocada {
                self.arp_toca_ordem(&notes, &p, dura);
            }
            for l in 0..ARP_L_BAIXO as usize {
                if p.linhas & (1 << l) == 0 {
                    continue;
                }
                // linha acima do acorde: sobe a oitava, repete no mesmo lugar, cala ou fica na última
                let (mut k, mut oit) = (l % len, 12 * (l / len) as i32);
                match self.arp_mais.sobra {
                    1 => oit = 0,
                    2 if l >= len => continue,
                    3 => (k, oit) = (l.min(len - 1), 0),
                    _ => {}
                }
                let varia = self.arp_mais.varia > 0.0 && self.arp_sorte() < self.arp_mais.varia;
                let ((n, v), oit) = match self.arp {
                    Arp::Down if !varia => (notes[len - 1 - k], -oit),
                    x if varia || x == Arp::Random => (notes[((self.arp_sorte() * len as f32) as usize).min(len - 1)], oit),
                    _ => (notes[k], oit),
                };
                self.arp_pede(i32::from(n) + oit + sobe, v, dura);
            }
            if p.linhas & (1 << ARP_L_ACORDE) != 0 {
                for &(n, v) in &notes {
                    self.arp_pede(i32::from(n) + sobe, v, dura);
                }
            }
            if p.linhas & (1 << ARP_L_BAIXO) != 0 && (p.baixo == 0 || self.arp_rep == 0) {
                let (n, v) = notes[0];
                let d = if p.baixo == 0 { dura } else { f32::from(p.baixo) };
                self.arp_pede(i32::from(n) - 12 + sobe, v, d);
            }
        }
        self.arp_notes = notes;
        self.arp_espalha(espera);
    }

    /// SOBE A CADA VOLTA: semitons a mais nesta volta do desenho.
    fn arp_desloca(&self) -> i32 {
        self.arp_mais.sobe * (self.arp_volta % self.arp_mais.sobe_n) as i32
    }

    /// Uma nota do passo: volume, HUMANO e escala. Toca já ou, com o ESPALHAR, entra na fila.
    fn arp_pede(&mut self, nota: i32, forca: f32, dura: f32) {
        let m = self.arp_mais;
        let p = self.arp_passo;
        let mut vel = (1.0 + (forca - 1.0) * m.forca) * p.volume;
        if m.rep_vol != 0.0 {
            vel *= self.arp_some(f32::from(self.arp_rep));
        }
        if m.humano > 0.0 {
            vel *= 1.0 - 0.35 * m.humano * self.arp_sorte();
        }
        let nota = afina(nota, m.escala, m.tom);
        // fora do teclado MIDI ou com volume 0: não toca
        if !(0..=127).contains(&nota) || vel <= 0.0 {
            return;
        }
        let e = ArpEspera { falta: 0.0, nota: nota as u8, vel, dura, desliza: p.desliza, brilho: p.brilho * m.brilho, toque: self.arp_toque };
        if m.espalha == 0.0 {
            self.arp_acende(e);
        } else if self.arp_espera.len() < self.arp_espera.capacity() {
            self.arp_espera.push(e);
        }
    }

    /// ESPALHAR: as notas deste toque (da fila `de` em diante) entram uma depois da outra.
    fn arp_espalha(&mut self, de: usize) {
        let x = self.arp_mais.espalha;
        if x == 0.0 || self.arp_espera.len() <= de {
            return;
        }
        let fila = &mut self.arp_espera[de..];
        fila.sort_unstable_by_key(|e| if x > 0.0 { i32::from(e.nota) } else { -i32::from(e.nota) });
        // no máximo cabem no espaço da repetição
        let vao = (x.abs() * 0.25).min(0.9 / (f32::from(self.arp_passo.repete) * fila.len() as f32));
        for (i, e) in fila.iter_mut().enumerate() {
            e.falta = vao * i as f32;
        }
        self.arp_espalha_anda(0.0);
    }

    fn arp_acende(&mut self, e: ArpEspera) {
        if let Some(i) = self.arp_sons.iter().position(|s| s.nota == e.nota) {
            if self.arp_sons[i].toque == e.toque {
                self.arp_sons[i].falta = self.arp_sons[i].falta.max(e.dura);
                return;
            }
            self.arp_sons.remove(i);
            self.arp_off(e.nota);
        } else if self.arp_sons.len() >= ARP_SONS_MAX {
            let s = self.arp_sons.remove(0);
            self.arp_off(s.nota);
        }
        let de = self.arp_antes.replace(e.nota).filter(|&n| e.desliza && n != e.nota);
        self.arp_on(e.nota, e.vel);
        self.arp_sons.push(ArpSom { nota: e.nota, falta: e.dura, toque: e.toque });
        let t = self.arp_mais.desliza_s;
        if self.arp_fm {
            if let Some(n) = de {
                self.arp_manda(ArpEv::Desliza(f32::from(n) - f32::from(e.nota), t));
            }
            return;
        }
        if de.is_none() && e.brilho == 0.0 && !self.mono {
            return;
        }
        let f = de.map(|n| self.note_freq(n));
        let k = 1.0 - (-1.0 / (t * self.sr * 0.3)).exp();
        // a voz que acabou de entrar
        if let Some(v) = self.voices.iter_mut().filter(|v| v.active && v.gate && v.note == e.nota).max_by_key(|v| v.age) {
            v.arp_cut = e.brilho;
            if let Some(f) = f {
                (v.freq, v.freq2, v.arp_gl) = (f, f, k);
            }
        }
    }

    /// Liga/desliga o KB HOLD; ao desligar sem teclas seguras, o arpejo para.
    pub fn set_arp_hold(&mut self, on: bool) {
        self.arp_hold = on;
        if !on && self.keys_down == 0 {
            self.held.clear();
            self.arp_stop();
        }
    }

    pub fn all_notes_off(&mut self) {
        self.keys_down = 0;
        self.held.clear();
        self.arp_note = None;
        self.arp_sons.clear();
        self.arp_espera.clear();
        self.arp_antes = None;
        self.arp_mudou = true;
        self.reset_transientes();
        // no FM-X quem chama solta as notas de lá na hora: nada pode ficar para depois, ou
        // soltaria uma nota nova
        self.arp_ev.clear();
        if self.arp_fm {
            self.arp_chord_on = false;
        }
        for v in self.voices.iter_mut() {
            if v.active {
                v.gate = false;
                v.amp.stage = 3;
                v.fenv.stage = 3;
            }
        }
    }

    fn reset_transientes(&mut self) {
        self.rng = 0x5EED_1234;
        self.clock = 0;
        self.lfo_ph = 0.0;
        self.lfo_volta = 0;
        self.steal_tail = [0.0; 2];
        self.steals = 0;
        self.steals_held = 0;
    }

    fn arp_tick(&mut self) {
        if self.arp_mexe() {
            self.arp_lr_anda();
        }
        if self.arp == Arp::Off || self.held.is_empty() && self.arp_mais.gatilho != 2 {
            return;
        }
        // colcheias no andamento
        let rate = match self.arp_sync as usize {
            0 => self.arp_bpm,
            k => self.tempo.clamp(30.0, 300.0) * ARP_SYNC_STEPS[k.min(ARP_SYNC_MAX)] * 0.5,
        };
        let anda = rate.max(1.0) / 60.0 * 2.0 / self.sr;
        if self.arp_mais.gatilho == 2 {
            self.arp_relogio += f64::from(anda);
            if self.held.is_empty() {
                return;
            }
        }
        self.arp_desde = self.arp_desde.saturating_add(1);
        self.arp_t += anda;
        if self.arp_desenhado() {
            self.arp_desenha(anda);
            return;
        }
        let gate_off = self.arp_t >= 0.5;
        if gate_off && matches!(self.arp, Arp::Gate | Arp::Poly) && self.arp_chord_on && self.arp == Arp::Gate {
            self.arp_stop();
        }
        if self.arp_t < 1.0 {
            return;
        }
        self.arp_t -= 1.0;
        // passo do PATTERN: pausa, nota, acento ou oitava acima
        let pat = (self.arp_pattern as usize).min(ARP_PATTERNS.len() - 1);
        let step = if pat == 0 { 1 } else { ARP_PATTERNS[pat][(self.arp_step % u32::from(self.arp_plen.clamp(1, ARP_PASSOS as u8))) as usize % 16] };
        self.arp_step = self.arp_step.wrapping_add(1);
        if step == 0 {
            self.arp_stop();
            return;
        }
        let vk = if pat == 0 || step == 2 { 1.0 } else { 0.75 };
        let up: i32 = if step == 3 { 12 } else { 0 };
        // listas reaproveitadas (sem alocar na thread de áudio)
        let mut notes = std::mem::take(&mut self.arp_notes);
        notes.clear();
        notes.extend_from_slice(&self.held);
        match self.arp {
            Arp::Poly | Arp::Gate => {
                self.arp_stop();
                for &(n, v) in &notes {
                    self.arp_on((i32::from(n) + up).min(127) as u8, v * vk);
                }
                self.arp_notes = notes;
                self.arp_chord_on = true;
                return;
            }
            _ => {}
        }
        // as notas seguras não se repetem: a ordenação instável dá o mesmo resultado e não aloca
        notes.sort_unstable_by_key(|x| x.0);
        let mut seq = std::mem::take(&mut self.arp_seq);
        seq.clear();
        for o in 0..self.arp_range.round().clamp(1.0, ARP_MAX_RANGE as f32) as i32 {
            for (n, v) in &notes {
                let nn = i32::from(*n) + 12 * o;
                if nn <= 127 {
                    seq.push((nn as u8, *v));
                }
            }
        }
        self.arp_notes = notes;
        if seq.is_empty() {
            self.arp_seq = seq;
            return;
        }
        let len = seq.len() as i32;
        let i = match self.arp {
            Arp::Up => (self.arp_i + 1).rem_euclid(len),
            Arp::Down => {
                if self.arp_i < 0 {
                    len - 1
                } else {
                    (self.arp_i - 1).rem_euclid(len)
                }
            }
            Arp::UpDown => {
                if len == 1 {
                    0
                } else {
                    let mut j = self.arp_i + self.arp_dir;
                    if j >= len {
                        self.arp_dir = -1;
                        j = len - 2;
                    } else if j < 0 {
                        self.arp_dir = 1;
                        j = 1.min(len - 1);
                    }
                    j
                }
            }
            _ => (self.rand() * len as f32) as i32 % len,
        };
        self.arp_i = i;
        if let Some(prev) = self.arp_note.take() {
            self.arp_off(prev);
        }
        let (n, v) = seq[i as usize];
        self.arp_seq = seq;
        let n = (i32::from(n) + up).min(127) as u8;
        self.arp_on(n, v * vk);
        self.arp_note = Some(n);
    }

    /// O que a BOUTIQUE mostra ao vivo: a nota mais nova, com a mesma conta do corte do render
    /// (sem o acento e o MORPH, que o desenho não mostra).
    pub fn visor(&self) -> crate::visores::VisorSyn {
        let p = self.lfo_ph;
        let lfo = match self.lfo_shape {
            LfoShape::Triangle => 1.0 - 4.0 * (p - 0.5).abs(),
            LfoShape::SawUp => 2.0 * p - 1.0,
            LfoShape::SawDown => 1.0 - 2.0 * p,
            LfoShape::Square => if p < 0.5 { 1.0 } else { -1.0 },
            LfoShape::SampleHold => self.lfo_sh,
        };
        let mut x = crate::visores::VisorSyn { lfo_fase: p, lfo_valor: lfo, ..Default::default() };
        let Some(v) = self.voices.iter().filter(|v| v.active).max_by_key(|v| v.age) else { return x };
        x.amp = (v.amp.stage, v.amp.v);
        x.filtro = (v.fenv.stage, v.fenv.v);
        x.freq = v.freq;
        let sinal = if self.fenv_invert { -1.0 } else { 1.0 };
        let oitavas = self.filter_env * v.fenv.v * sinal * 7.0
            + if self.lfo_dest == LfoDest::Cutoff { lfo * self.lfo_amount * 4.0 } else { 0.0 }
            + (v.vel - 0.7) * 0.6 * self.vel_filter.clamp(0.0, 1.0)
            + self.key_track.clamp(0.0, 1.0) * (v.freq.max(1.0) / 261.6).log2().clamp(-4.0, 4.0);
        x.corte = (self.cutoff * oitavas.exp2()).clamp(20.0, self.sr * 0.45);
        x
    }

    #[inline]
    fn lfo(&mut self) -> f32 {
        let prev = self.lfo_ph;
        self.lfo_ph = (self.lfo_ph + self.lfo_rate / self.sr).fract();
        let p = self.lfo_ph;
        self.lfo_volta = if p < prev { 1 } else if prev < 0.5 && p >= 0.5 { 2 } else { 0 };
        match self.lfo_shape {
            LfoShape::Triangle => {
                if p < 0.5 {
                    4.0 * p - 1.0
                } else {
                    3.0 - 4.0 * p
                }
            }
            LfoShape::SawUp => 2.0 * p - 1.0,
            LfoShape::SawDown => 1.0 - 2.0 * p,
            LfoShape::Square => {
                if p < 0.5 {
                    1.0
                } else {
                    -1.0
                }
            }
            LfoShape::SampleHold => {
                if p < prev {
                    self.lfo_sh = self.rand() * 2.0 - 1.0;
                }
                self.lfo_sh
            }
        }
    }

    /// Pan e desafinação de cada oscilador do unison (só refaz quando a onda ou o unison mudam).
    #[inline]
    fn atualiza_pan(&mut self, uni: usize) {
        // ganhos de pan de cada oscilador: só dependem da onda e do nº de osciladores, então
        // são recalculados quando eles mudam, não a cada amostra/voz/oscilador
        let key = (self.wave == Wave::SuperSaw, uni, self.uni_detune.to_bits());
        if self.pan_key != Some(key) {
            self.pan_key = Some(key);
            let n_osc = if self.wave == Wave::SuperSaw { MAX_OSC.min(7) } else { uni };
            // DETUNE: cents da cópia mais grave à mais aguda
            let span = self.uni_detune.clamp(0.0, 100.0) * 0.5;
            for k in 0..n_osc {
                self.uni_det[k] = if n_osc > 1 {
                    let x = k as f32 / (n_osc - 1) as f32 * 2.0 - 1.0;
                    2f32.powf(x * span / 1200.0) - 1.0
                } else {
                    0.0
                };
            }
            for (k, pg) in self.pan_gains.iter_mut().enumerate().take(n_osc) {
                let pan = if self.wave == Wave::SuperSaw {
                    (k as f32 / 6.0) * 2.0 - 1.0
                } else if n_osc > 1 {
                    k as f32 / (n_osc - 1) as f32 * 2.0 - 1.0
                } else {
                    0.0
                };
                let pa = (pan * 0.7 + 1.0) * std::f32::consts::FRAC_PI_4;
                *pg = (pa.cos(), pa.sin());
            }
        }
    }

    /// Quantos osciladores o ANALOG toca, com o volume de cada lado e a desafinação de cada um. Com um
    /// só, o REALISMO põe mais um de cada lado, mais baixo.
    fn osciladores(&self, uni: usize, sem_amostra: bool) -> (usize, [(f32, f32); MAX_OSC], [f32; MAX_OSC]) {
        let (mut pan_g, mut uni_det) = (self.pan_gains, self.uni_det);
        if self.realismo <= 0.0 || uni != 1 || self.wave == Wave::SuperSaw || !sem_amostra || self.engine != Engine::Analog {
            return (uni, pan_g, uni_det);
        }
        let g = 0.5 * self.realismo;
        let n = std::f32::consts::FRAC_1_SQRT_2 * 3f32.sqrt() / (1.0 + 0.7 * g * g).sqrt();
        pan_g[0] = (n, n);
        pan_g[1] = (0.92 * g * n, 0.25 * g * n);
        pan_g[2] = (0.25 * g * n, 0.92 * g * n);
        uni_det[0] = 0.0;
        uni_det[1] = -0.0030;
        uni_det[2] = 0.0025;
        (3, pan_g, uni_det)
    }

    /// ENV PELO LFO: na volta do LFO as vozes com a tecla segura atacam de novo (do ponto em que
    /// estão, sem estalo); na metade, soltam. Tecla solta segue a soltura de sempre.
    fn env_pelo_lfo(&mut self) {
        let ataca = self.lfo_volta == 1;
        for v in self.voices.iter_mut().filter(|v| v.active && v.gate) {
            let st = if ataca { 1 } else { 3 };
            v.amp.stage = st;
            v.fenv.stage = st;
        }
    }

    /// Uma amostra estéreo.
    pub fn render_frame(&mut self) -> [f32; 2] {
        self.arp_tick();
        let sr = self.sr;
        let lfo = self.lfo();
        if self.env_lfo_trig && self.lfo_volta != 0 {
            self.env_pelo_lfo();
        }
        self.vib_ph = (self.vib_ph + self.vib_rate / sr).fract();
        let vib_wave = (self.vib_ph * TAU).sin();
        let (mut out_l, mut out_r) = (0f32, 0f32);
        let uni = match self.unison {
            0 => 1usize,
            1 => 2,
            2 => 3,
            _ => 4,
        };
        self.atualiza_pan(uni);
        // MORPH: as fontes andam suavizadas (~5 ms) e somam um deslocamento em cada destino
        let mk = self.memo.get(M_MK, [sr, 0.0, 0.0, 0.0], || 1.0 - (-1.0 / (0.005 * sr)).exp());
        let mut mo = [0f32; MORPH_N];
        for src in 0..3 {
            self.morph_s[src] += (self.morph_src[src].clamp(0.0, 1.0) - self.morph_s[src]) * mk;
            let x = self.morph_s[src];
            if x > 1e-4 {
                for (d, m) in mo.iter_mut().enumerate() {
                    *m += x * self.morph[src][d];
                }
            }
        }
        let res = (self.resonance + mo[MORPH_RES]).clamp(0.0, 1.0);
        let fenv_amt = self.filter_env + mo[MORPH_FENV];
        let lfo_amt = self.lfo_amount + mo[MORPH_LFO];
        let smp_bank = self.smp.as_deref();
        let smp_gain = self.smp_gain;
        let glide = self.glide;
        let glide_k = if glide > 0.0 { self.memo.get(M_GLIDE, [glide, sr, 0.0, 0.0], || 1.0 - (-1.0 / (glide * sr * 0.3)).exp()) } else { 1.0 };
        let (a, d, s, r) = (self.attack, self.decay, self.sustain, self.release);
        // envelope do filtro: o próprio, ou o do volume (como sempre foi)
        let (fa, fd, fs, fr) = if self.fenv_own { (self.fenv_attack, self.fenv_decay, self.fenv_sustain, self.fenv_release) } else { (a, d, s, r) };
        let fe_sign = if self.fenv_invert { -1.0 } else { 1.0 };
        let amp_k = self.memo.env(0, a, d, s, r, sr);
        let fenv_k = self.memo.env(1, fa, fd, fs, fr, sr);
        let bc = self.bend_cents;
        let bend = self.memo.get(M_BEND, [bc, 0.0, 0.0, 0.0], || 2f32.powf(bc / 1200.0));
        let sub = self.sub();
        let kt = self.key_track.clamp(0.0, 1.0);
        let kt_lim = self.memo.get(M_KT, [kt, 0.0, 0.0, 0.0], || 16f32.powf(kt));
        let vel_amp = self.vel_amp.clamp(0.0, 1.0);
        let vel_filter = self.vel_filter.clamp(0.0, 1.0);
        // passa-altas antes do filtro: coeficientes uma vez por quadro
        let hp = if self.hp_cutoff > 12.0 { Some(svf_coef(svf_g(self.hp_cutoff.min(sr * 0.45), sr), 0.5 + self.hp_res.clamp(0.0, 1.0) * 8.0)) } else { None };
        let drive = self.drive.clamp(0.0, 1.0);
        let (drive_g, drive_out) = (1.0 + 5.0 * drive, 1.5 / (1.5 + 5.0 * drive));
        // ACCENT: o envelope do acento cai em ~0,15 s; o capacitor o segue mais devagar com mais ressonância
        let acc_k = self.memo.get(M_ACC, [sr, 0.0, 0.0, 0.0], || (-1.0 / (0.15 * sr)).exp());
        let acc_cap_k = self.memo.get(M_ACC_CAP, [res, sr, 0.0, 0.0], || 1.0 - (-1.0 / ((0.005 + 0.06 * res) * sr)).exp());
        // 2º oscilador: no DUO sem nível ajustado, toca com o nível e a forma do OSC 1
        let (osc2_level, osc2_wave) = if self.mono && self.duo && self.osc2_level <= 0.0 {
            (1.0, match self.wave {
                Wave::Saw | Wave::SuperSaw | Wave::ESaw => Osc2Wave::Saw,
                Wave::Pulse | Wave::ESquare => Osc2Wave::Pulse,
                Wave::Triangle => Osc2Wave::Triangle,
                Wave::Sine => Osc2Wave::Sine,
            })
        } else {
            (self.osc2_level.clamp(0.0, 1.0), self.osc2_wave)
        };
        let (o2s, o2c) = (self.osc2_semis, self.osc2_cents);
        let osc2_ratio = self.memo.get(M_OSC2, [o2s, o2c, 0.0, 0.0], || 2f32.powf((o2s + o2c / 100.0) / 12.0));
        let duo = self.mono && self.duo;
        // 3º oscilador e OVERLOAD (FIDELIDADE MOOG): 0 = desligados, a conta nem entra
        let osc3 = if self.osc3_level > 0.0 {
            let (o3s, o3c) = (self.osc3_semis, self.osc3_cents);
            (self.osc3_level.min(1.0), self.osc3_wave, self.memo.get(M_OSC3, [o3s, o3c, 0.0, 0.0], || 2f32.powf((o3s + o3c / 100.0) / 12.0)))
        } else {
            (0.0, Osc2Wave::Saw, 1.0)
        };
        let overload = self.overload.clamp(0.0, 1.0);
        let slope = self.ladder_slope.min(3);
        // ANALOG com um oscilador: o REALISMO põe um de cada lado, mais baixo
        let (uni, pan_g, uni_det) = self.osciladores(uni, smp_bank.is_none());
        // TOLERÂNCIA das vozes: cada placa com seus tempos, corte e volume
        let tol = self.tolerancia > 0.0;
        let lfo_gate = self.env_lfo_trig;
        for vi in 0..MAX_VOICES {
            if !self.voices[vi].active {
                continue;
            }
            let v = &mut self.voices[vi];
            let (amp, fe) = if tol {
                (v.amp.run(&amp_k.escala(1.0 + v.tol_env)), v.fenv.run(&fenv_k.escala(1.0 + v.tol_env)))
            } else {
                (v.amp.run(&amp_k), v.fenv.run(&fenv_k))
            };
            // ENV PELO LFO: com a tecla segura a voz espera a próxima volta do LFO, em silêncio
            if v.amp.stage == 0 && !(lfo_gate && v.gate) {
                v.active = false;
                continue;
            }
            let glide_k = if v.arp_gl > 0.0 { v.arp_gl } else { glide_k };
            v.freq += (v.target_freq - v.freq) * glide_k;
            v.freq2 += (v.target_freq2 - v.freq2) * glide_k;
            v.acc_env *= acc_k;
            v.acc_cap += (v.acc_env - v.acc_cap) * acc_cap_k;
            // deriva analógica: alvo novo a cada ~0,4 s, seguido devagar
            v.drift_t += 1;
            if v.drift_t > (sr * 0.4) as u32 {
                v.drift_t = 0;
                v.rng ^= v.rng << 13;
                v.rng ^= v.rng >> 17;
                v.rng ^= v.rng << 5;
                v.drift_target = (v.rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
            }
            v.drift += (v.drift_target - v.drift) * (1.0 / (sr * 0.5));
            // vibrato
            v.vib_time += 1.0 / sr;
            let vib_amt = match self.vibrato {
                Vibrato::Off => 0.0,
                Vibrato::On => 1.0,
                Vibrato::Delay => ((v.vib_time - self.vib_delay) / 0.6).clamp(0.0, 1.0),
                Vibrato::Ctrl => self.vibrato_ctrl,
            };
            let mut cents = v.desvio + (self.analog * 4.0 + self.realismo * 1.6) * v.drift + vib_amt * self.vib_depth * vib_wave + if self.osc_env_on { self.osc_env * fe * 1200.0 } else { 0.0 };
            let mut ctrl = (self.osc_ctrl + mo[MORPH_CTRL]).clamp(0.0, 1.0);
            let mut cut_oct = mo[MORPH_CUTOFF] * 5.0 + v.arp_cut;
            match self.lfo_dest {
                LfoDest::Pitch => cents += lfo * lfo_amt * 1200.0,
                LfoDest::OscCtrl => ctrl = (ctrl + lfo * lfo_amt * 0.5).clamp(0.0, 1.0),
                LfoDest::Cutoff => cut_oct += lfo * lfo_amt * 4.0,
                LfoDest::Off => {}
            }
            // envelope do filtro no OSC CTRL (Poly-Mod do Prophet-5 varrendo o sync)
            if self.env_ctrl != 0.0 {
                ctrl = (ctrl + self.env_ctrl * fe).clamp(0.0, 1.0);
            }
            let f = v.freq * bend * crate::fastmath::exp2(cents * (1.0 / 1200.0));
            // ---- osciladores ----
            let (l, rr) = if let Some(bank) = smp_bank {
                // amostra Nord no lugar do oscilador: lida na altura da voz (unison com DETUNE)
                let n_osc = uni;
                let (mut l, mut rr) = (0f32, 0f32);
                for k in 0..n_osc {
                    let [a, b] = bank.smp_read(&mut v.smp, k, f * (1.0 + uni_det[k]));
                    if n_osc == 1 {
                        l += a;
                        rr += b;
                    } else {
                        l += a * pan_g[k].0 * std::f32::consts::SQRT_2;
                        rr += b * pan_g[k].1 * std::f32::consts::SQRT_2;
                    }
                }
                let norm = 1.0 / (n_osc as f32).sqrt();
                (l * norm, rr * norm)
            } else if self.engine != Engine::Analog {
                let ex = &mut self.ext[vi];
                ex.set_held(v.gate);
                ex.wt_half = self.oversample >= 1;
                if self.engine == Engine::Fm4 {
                    ex.fm4 = self.fm4;
                }
                if self.engine == Engine::VcoSub {
                    ex.vco = crate::synth_engines::VcoMix { sub: self.sub_level, ..self.vco };
                }
                let env = fe.max(amp * 0.5);
                ex.os_fator = if !self.engine.aliases() { 1.0 } else if self.oversample >= 2 { 4.0 } else if self.oversample == 1 { 2.0 } else { 1.0 };
                let y = if self.oversample >= 2 && self.engine.aliases() {
                    // motores que serrilham (FM, distorção de fase, polyBLEP):
                    // quatro passos a 4x e decimação
                    let s4 = sr * 4.0;
                    let mut b = [0f32; 4];
                    for x in b.iter_mut() {
                        *x = ex.tick(self.engine, sub, self.table, f, ctrl, env, s4);
                    }
                    ex.os.run(b)
                } else if self.oversample == 1 && self.engine.aliases() {
                    let s2 = sr * 2.0;
                    let a = ex.tick(self.engine, sub, self.table, f, ctrl, env, s2);
                    let b = ex.tick(self.engine, sub, self.table, f, ctrl, env, s2);
                    ex.os2.run([a, b])
                } else {
                    ex.tick(self.engine, sub, self.table, f, ctrl, env, sr)
                };
                if v.lados && self.realismo > 0.0 {
                    // corpo: duas cópias desafinadas, uma de cada lado, com o som inteiro no centro
                    let (cents, nivel) = corpo_motor(self.engine, sub);
                    let u = self.unison.min(3) as f32;
                    let abre = cents * (1.0 + 0.6 * u) * (1.0 / 1200.0) * std::f32::consts::LN_2;
                    // no grave as cópias baixam: a fundamental fica firme no centro
                    let g = (nivel * (1.0 + 0.15 * u)).min(1.0) * self.realismo * (0.3 + 0.7 * ((f - 70.0) * (1.0 / 180.0)).clamp(0.0, 1.0));
                    let mut s = [0f32; 2];
                    for (k, ex) in self.ext_lados.iter_mut().map(|x| &mut x[vi]).enumerate() {
                        ex.set_held(v.gate);
                        ex.wt_half = self.oversample >= 1;
                        if self.engine == Engine::Fm4 {
                            ex.fm4 = self.fm4;
                        }
                        if self.engine == Engine::VcoSub {
                            ex.vco = crate::synth_engines::VcoMix { sub: self.sub_level, ..self.vco };
                        }
                        let fk = f * if k == 0 { 1.0 - abre } else { 1.0 + abre * 0.83 };
                        // as cópias rodam na mesma sobreamostragem do centro, para saírem juntas
                        let al = self.engine.aliases();
                        ex.os_fator = if !al { 1.0 } else if self.oversample >= 2 { 4.0 } else if self.oversample == 1 { 2.0 } else { 1.0 };
                        s[k] = if self.oversample >= 2 && al {
                            let mut b = [0f32; 4];
                            for x in b.iter_mut() {
                                *x = ex.tick(self.engine, sub, self.table, fk, ctrl, env, sr * 4.0);
                            }
                            ex.os.run(b)
                        } else if self.oversample == 1 && al {
                            let a = ex.tick(self.engine, sub, self.table, fk, ctrl, env, sr * 2.0);
                            let b = ex.tick(self.engine, sub, self.table, fk, ctrl, env, sr * 2.0);
                            ex.os2.run([a, b])
                        } else {
                            ex.tick(self.engine, sub, self.table, fk, ctrl, env, sr)
                        };
                    }
                    let n = 1.0 / (1.0 + 0.7 * g * g).sqrt();
                    ((y + g * (0.92 * s[0] + 0.25 * s[1])) * n, (y + g * (0.92 * s[1] + 0.25 * s[0])) * n)
                } else {
                    (y, y)
                }
            } else {
                // (a senoide fica a 1x: a realimentação dela é um filtro de uma amostra, que mudaria
                // de timbre a 4x; sem realimentação ela não serrilha)
                if self.oversample >= 2 && self.wave != Wave::Sine {
                    // 4 passos a 4x e decimação: a serra/pulso/sync ficam sem serrilhado também no agudo
                    let s4 = sr * 4.0;
                    let mut bx = [[0f32; 2]; 4];
                    for j in 0..4 {
                        let (a, b) = analog_bank(v, self.wave, uni, ctrl, f, s4, 0.999875, &uni_det, &pan_g, osc2_level, osc2_wave, osc2_ratio, duo, self.sub_level, osc3);
                        bx[j] = [a, b];
                    }
                    let [a, b] = v.os_osc.run(bx);
                    (a, b)
                } else {
                    analog_bank(v, self.wave, uni, ctrl, f, sr, 0.9995, &uni_det, &pan_g, osc2_level, osc2_wave, osc2_ratio, duo, self.sub_level, osc3)
                }
            };
            // ruído (todos os motores)
            let (l, rr) = if self.noise_level > 0.0 {
                v.rng ^= v.rng << 13;
                v.rng ^= v.rng >> 17;
                v.rng ^= v.rng << 5;
                let n = ((v.rng as f32 / u32::MAX as f32) * 2.0 - 1.0) * self.noise_level;
                (l + n, rr + n)
            } else {
                (l, rr)
            };
            // passa-altas antes do filtro
            let (l, rr) = match hp {
                Some(c) => (svf_run(&mut v.hp[0], l, c).2, svf_run(&mut v.hp[1], rr, c).2),
                None => (l, rr),
            };
            // DRIVE antes do filtro
            let (l, rr) = if drive > 0.0 {
                if self.oversample >= 2 {
                    let sat = |u: f32| (u * drive_g).ftanh() * drive_out;
                    let [a, b] = v.os_drive.run([l, rr], sat);
                    (a, b)
                } else if self.oversample == 1 {
                    let sat = |u: f32| (u * drive_g).ftanh() * drive_out;
                    let [a, b] = v.os2_drive.run([l, rr], sat);
                    (a, b)
                } else {
                    ((l * drive_g).ftanh() * drive_out, (rr * drive_g).ftanh() * drive_out)
                }
            } else {
                (l, rr)
            };
            // OVERLOAD: a última saída do filtro volta na entrada e satura (o laço do Minimoog)
            let (l, rr) = if overload > 0.0 {
                let (a, b) = (l + 1.5 * overload * v.ov_fb[0], rr + 1.5 * overload * v.ov_fb[1]);
                let (gi, go) = (1.0 + 2.0 * overload, 1.0 / (1.0 + 0.6 * overload));
                ((a * gi).ftanh() * go, (b * gi).ftanh() * go)
            } else {
                (l, rr)
            };
            // ---- filtro ----
            let (l, rr) = if self.filter_on {
                let keytrack = crate::fastmath::exp2(kt * crate::fastmath::log2(f * (1.0 / 261.6)));
                let env_oct = fenv_amt * fe * fe_sign * 7.0;
                // REALISMO: tocar forte abre o filtro e o corte respira devagar
                let vel_oct = (v.vel - 0.7) * 0.6 * vel_filter + ((v.vel - 0.75) * (self.realismo * 0.8) + v.drift * (self.realismo * 0.07));
                let acc_oct = self.accent * v.acc_cap * 2.5;
                let fc = (self.cutoff * keytrack.min(kt_lim).max(1.0 / kt_lim) * crate::fastmath::exp2(env_oct + cut_oct + vel_oct + acc_oct + (self.analog * 0.08 + self.realismo * 0.1) * v.cut_var + v.tol_oct))
                    .clamp(20.0, sr * 0.45);
                match self.filter {
                    f @ (Filter::Sem | Filter::Ir3109 | Filter::Ms20 | Filter::Cs80 | Filter::Ssm | Filter::Cem | Filter::Diode | Filter::Arp | Filter::Digital) => {
                        let m = f.vintage().unwrap();
                        let (hq, fiel) = (self.filter_hq || self.filter_fiel, self.filter_fiel);
                        let [s0, s1] = &mut v.s;
                        let [x0, x1] = &mut v.xp;
                        {
                            let g = vintage_g(fc, sr, hq);
                            (vintage_run(m, s0, x0, l, g, res, hq, fiel), vintage_run(m, s1, x1, rr, g, res, hq, fiel))
                        }
                    }
                    Filter::Ladder => {
                        let [s0, s1] = &mut v.s;
                        {
                            let g = ladder_g(fc, sr);
                            if slope == 0 {
                                (ladder(s0, l, g, res), ladder(s1, rr, g, res))
                            } else {
                                (ladder_tap(s0, l, g, res, slope), ladder_tap(s1, rr, g, res, slope))
                            }
                        }
                    }
                    Filter::Lp24 => {
                        let q1 = 0.54;
                        let q2 = 0.7 + res * 12.0;
                        let g = svf_g(fc, sr);
                        let (c1, c2) = (svf_coef(g, q1), svf_coef(g, q2));
                        let a = svf_run(&mut v.svf[0], l, c1).0;
                        let yl = svf_run(&mut v.svf[1], a, c2).0;
                        let b = svf_run(&mut v.svf[2], rr, c1).0;
                        let yr = svf_run(&mut v.svf[3], b, c2).0;
                        ((yl * 0.9).ftanh() / 0.9, (yr * 0.9).ftanh() / 0.9)
                    }
                    Filter::Lp12 => {
                        let c = svf_coef(svf_g(fc, sr), 0.6 + res * 9.0);
                        let yl = svf_run(&mut v.svf[0], l, c).0;
                        let yr = svf_run(&mut v.svf[1], rr, c).0;
                        (yl, yr)
                    }
                    Filter::BandPass => {
                        let c = svf_coef(svf_g(fc, sr), 0.9 + res * 12.0);
                        let yl = svf_run(&mut v.svf[0], l, c).1 * 1.5;
                        let yr = svf_run(&mut v.svf[1], rr, c).1 * 1.5;
                        (yl, yr)
                    }
                    Filter::HighPass => {
                        let c = svf_coef(svf_g(fc, sr), 0.6 + res * 12.0);
                        let yl = svf_run(&mut v.svf[0], l, c).2;
                        let yr = svf_run(&mut v.svf[1], rr, c).2;
                        (yl, yr)
                    }
                }
            } else {
                (l, rr)
            };
            if overload > 0.0 {
                v.ov_fb = [if l.abs() < 1e-20 { 0.0 } else { l }, if rr.abs() < 1e-20 { 0.0 } else { rr }];
            }
            // modulador em anel depois do filtro (CS-80); o envelope do filtro muda a velocidade
            let (l, rr) = if self.ring_depth > 0.0 {
                let depth = self.ring_depth.clamp(0.0, 1.0);
                // até 8 kHz: com o envelope a velocidade chegava a 32 kHz, passava da metade da taxa
                // e o anel virava chiado (medido com kv-aliasing)
                let speed = (self.ring_speed * if self.ring_env != 0.0 { 2f32.powf(self.ring_env * fe * 4.0) } else { 1.0 }).min(RING_MAX_HZ);
                v.ring_ph = (v.ring_ph + speed / sr).fract();
                let m = 1.0 - depth + depth * (v.ring_ph * TAU).sin();
                (l * m, rr * m)
            } else {
                (l, rr)
            };
            // circuito: satura de leve os picos da ressonância (a amostra passa limpa)
            let (l, rr, out_g) = if smp_bank.is_some() {
                (l, rr, smp_gain)
            } else if self.oversample >= 2 {
                let sat = |u: f32| (u * 0.8).ftanh() * 1.25;
                let [a, b] = v.os_out.run([l, rr], sat);
                (a, b, 1.0)
            } else if self.oversample == 1 {
                let sat = |u: f32| (u * 0.8).ftanh() * 1.25;
                let [a, b] = v.os2_out.run([l, rr], sat);
                (a, b, 1.0)
            } else {
                ((l * 0.8).ftanh() * 1.25, (rr * 0.8).ftanh() * 1.25, 1.0)
            };
            let (l, rr) = if self.realismo > 0.0 && smp_bank.is_none() {
                // o grave enche: harmônicos de cada nota sozinha (num acorde inteiro virariam distorção)
                let k = self.realismo * ((210.0 - f) * (1.0 / 130.0)).clamp(0.0, 1.0);
                (enche_grave(l, k), enche_grave(rr, k))
            } else {
                (l, rr)
            };
            let acc_g = 1.0 + self.accent * 0.9 * v.acc_env;
            let g = amp * ((1.0 - vel_amp) + vel_amp * v.vel) * 0.33 * acc_g * out_g;
            // a saturação final sobreamostrada atrasa o som (filtros de fase linear): o volume
            // vem atrasado o mesmo tanto, senão o ataque cai em outro ponto do envelope
            v.g_hist[v.g_w as usize] = g;
            let g = match (self.oversample, smp_bank.is_some()) {
                (0, _) | (_, true) => g,
                (1, _) => v.g_hist[(v.g_w as usize + G_HIST - crate::oversample::LATENCY2 as usize) % G_HIST],
                _ => v.g_hist[(v.g_w as usize + G_HIST - crate::oversample::LATENCY as usize) % G_HIST],
            };
            v.g_w = ((v.g_w as usize + 1) % G_HIST) as u8;
            let (l, rr) = if self.realismo > 0.0 || tol { (l * v.pan[0], rr * v.pan[1]) } else { (l, rr) };
            v.last = [l * g, rr * g];
            out_l += l * g;
            out_r += rr * g;
        }
        if self.steal_tail != [0.0; 2] {
            out_l += self.steal_tail[0];
            out_r += self.steal_tail[1];
            for t in self.steal_tail.iter_mut() {
                *t *= self.steal_k;
                if t.abs() < 1e-7 {
                    *t = 0.0;
                }
            }
        }
        // bloqueio de corrente contínua (pulso estreito), ~8 Hz
        let k = 1.0 - TAU * 8.0 / sr;
        let yl = out_l - self.dc[0] + k * self.dc[1];
        let yr = out_r - self.dc[2] + k * self.dc[3];
        self.dc = [out_l, if yl.abs() < 1e-20 { 0.0 } else { yl }, out_r, if yr.abs() < 1e-20 { 0.0 } else { yr }];
        if self.arp_lr != [1.0; 2] {
            return [yl * self.arp_lr[0], yr * self.arp_lr[1]];
        }
        [yl, yr]
    }
}

/// REALISMO: 2º e 3º harmônicos de uma nota grave, para ela aparecer também acima de 200 Hz.
#[inline(always)]
fn enche_grave(x: f32, k: f32) -> f32 {
    x + k * x * x * (0.3 + 0.3 * x)
}

/// REALISMO: quanto cada motor abre (cents de cada lado e volume das cópias). Os motores de cordas,
/// vozes e tabelas abrem bastante; os de ataque percussivo (corda dedilhada, FM) pouco, para não
/// virar outro instrumento; a marimba não abre.
fn corpo_motor(e: Engine, sub: u8) -> (f32, f32) {
    match e {
        Engine::Physical => match sub {
            0 => (2.5, 0.45),
            4 => (1.0, 0.25),
            _ => (7.0, 0.7),
        },
        Engine::Fm => (4.0, 0.6),
        Engine::Fm4 => (4.5, 0.6),
        Engine::RingAm => (3.5, 0.5),
        Engine::Ipd => (5.0, 0.6),
        Engine::PhaseDist => (6.0, 0.65),
        Engine::Additive | Engine::Coupled => (5.5, 0.65),
        Engine::FilterBank => (3.5, 0.55),
        Engine::Resynth => (2.5, 0.45),
        Engine::Noise => (0.0, 0.8),
        Engine::Granular | Engine::Formant => (9.0, 0.8),
        Engine::Ensemble | Engine::La => (6.5, 0.7),
        Engine::Analog | Engine::Wavetable | Engine::Dco | Engine::Ppg | Engine::Vector | Engine::VcoSub => (8.0, 0.75),
    }
}

/// Formas MISC (como as "estendidas" do Nord: ESAW e ESQUARE). Cada uma soma à forma básica
/// cópias dela 2x e 3x (serra) ou 3x e 5x (quadrada) mais agudas, todas com polyBLEP e na mesma
/// fase (sem batimento): a serra ganha os harmônicos 2, 3, 4 e 6 (meio "metal") e a quadrada os
/// 3, 5, 9 e 15 (mais brilho). Uma cópia que passaria de 0,45 da taxa sai, para não serrilhar.
/// OSC CTRL leva a forma até a senoide (o SHAPE do Nord).
#[inline]
fn misc_wave(wave: Wave, ph: f32, dt: f32, ctrl: f32) -> f32 {
    let saw = |m: f32| {
        let d = dt * m;
        if d > 0.45 {
            return 0.0;
        }
        let p = (ph * m).fract();
        2.0 * p - 1.0 - blep(p, d)
    };
    let sq = |m: f32| {
        let d = dt * m;
        if d > 0.45 {
            return 0.0;
        }
        let p = (ph * m).fract();
        let mut y = if p < 0.5 { 1.0 } else { -1.0 };
        y += blep(p, d);
        let mut t2 = p - 0.5;
        if t2 < 0.0 {
            t2 += 1.0;
        }
        y - blep(t2, d)
    };
    let y = if wave == Wave::ESaw {
        (saw(1.0) + 0.35 * saw(2.0) + 0.2 * saw(3.0)) * 0.72
    } else {
        (sq(1.0) + 0.3 * sq(3.0) + 0.15 * sq(5.0)) * 0.7
    };
    if ctrl > 0.0 {
        y + ((TAU * ph).sin() - y) * ctrl
    } else {
        y
    }
}

/// Osciladores do motor ANALOG de uma voz (unison/super-saw, 2º oscilador e sub), na taxa `sr`
/// (a base, ou 4x com a SOBREAMOSTRAGEM). `leak` = vazamento do integrador do triângulo.
#[allow(clippy::too_many_arguments)]
#[inline]
fn analog_bank(
    v: &mut Voice,
    wave: Wave,
    uni: usize,
    ctrl: f32,
    f: f32,
    sr: f32,
    leak: f32,
    uni_det: &[f32; MAX_OSC],
    pan_g: &[(f32, f32); MAX_OSC],
    osc2_level: f32,
    osc2_wave: Osc2Wave,
    osc2_ratio: f32,
    duo: bool,
    sub_level: f32,
    osc3: (f32, Osc2Wave, f32),
) -> (f32, f32) {
        let mut l = 0f32;
        let mut rr = 0f32;
        let n_osc = if wave == Wave::SuperSaw { MAX_OSC.min(7) } else { uni };
        for k in 0..n_osc {
            // espalhamento: unison (ou as 7 serras do super-saw); o pan está em `pan_g`
            let det = if wave == Wave::SuperSaw {
                const D: [f32; 7] = [0.0, -0.11, 0.11, -0.063, 0.063, -0.019, 0.019];
                D[k] * (0.05 + 0.95 * ctrl) * (1.0 + 0.2 * (uni as f32 - 1.0))
            } else {
                uni_det[k]
            };
            let fk = f * (1.0 + det);
            let dt = (fk / sr).min(0.45);
            let o = &mut v.osc[k];
            let y = match wave {
                Wave::Saw => {
                    if ctrl < 0.02 {
                        let y = 2.0 * o.ph - 1.0 - blep(o.ph, dt);
                        o.ph += dt;
                        if o.ph >= 1.0 {
                            o.ph -= 1.0;
                        }
                        y
                    } else {
                        // sync: escravo 1..5x mais agudo, zerado pelo mestre
                        let ratio = 1.0 + 4.0 * ctrl;
                        let sdt = (dt * ratio).min(0.45);
                        o.ph += dt;
                        if o.ph >= 1.0 {
                            o.ph -= 1.0;
                            o.slave = o.ph * ratio;
                        }
                        let y = 2.0 * o.slave - 1.0 - blep(o.slave, sdt);
                        o.slave += sdt;
                        if o.slave >= 1.0 {
                            o.slave -= 1.0;
                        }
                        y
                    }
                }
                Wave::SuperSaw => {
                    let y = 2.0 * o.ph - 1.0 - blep(o.ph, dt);
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    // a do centro fica, as de lado entram com OSC CTRL
                    if k == 0 {
                        y
                    } else {
                        y * (0.25 + 0.6 * ctrl)
                    }
                }
                Wave::Pulse => {
                    let pw = 0.5 - 0.45 * ctrl;
                    let mut y = if o.ph < pw { 1.0 } else { -1.0 };
                    y += blep(o.ph, dt);
                    let mut t2 = o.ph - pw;
                    if t2 < 0.0 {
                        t2 += 1.0;
                    }
                    y -= blep(t2, dt);
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    y
                }
                Wave::Triangle => {
                    // quadrado integrado (com polyBLEP) = triângulo sem serrilhado
                    let mut sq = if o.ph < 0.5 { 1.0 } else { -1.0 };
                    sq += blep(o.ph, dt);
                    let mut t2 = o.ph - 0.5;
                    if t2 < 0.0 {
                        t2 += 1.0;
                    }
                    sq -= blep(t2, dt);
                    o.tri = o.tri * leak + sq * 4.0 * dt;
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    // OSC CTRL dobra a onda (mais harmônicos)
                    let g = 1.0 + 3.0 * ctrl;
                    (o.tri * g * PI * 0.5).sin()
                }
                Wave::ESaw | Wave::ESquare => {
                    let y = misc_wave(wave, o.ph, dt, ctrl);
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    y
                }
                Wave::Sine => {
                    // OSC CTRL = realimentação (de senoide até quase serra)
                    let y = (TAU * o.ph + o.fb * ctrl * 1.6).sin();
                    o.fb = 0.5 * (o.fb + y);
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    y
                }
            };
            l += y * pan_g[k].0;
            rr += y * pan_g[k].1;
        }
        let norm = if wave == Wave::SuperSaw { 0.5 } else { 1.0 / (n_osc as f32).sqrt() };
        l *= norm * std::f32::consts::SQRT_2;
        rr *= norm * std::f32::consts::SQRT_2;
        // 2º oscilador (no DUO, na nota mais aguda) e sub-oscilador, no centro
        if osc2_level > 0.0 {
            let f2 = if duo { f * (v.freq2 / v.freq.max(1.0)) } else { f } * osc2_ratio;
            let dt2 = (f2 / sr).min(0.45);
            let y2 = if osc2_wave == Osc2Wave::Ring {
                // anel: OSC 1 vezes uma quadrada do OSC 2
                let q = simple_osc(&mut v.osc2, dt2, Osc2Wave::Pulse);
                (l + rr) * 0.5 * q
            } else {
                simple_osc(&mut v.osc2, dt2, osc2_wave)
            } * osc2_level;
            l += y2;
            rr += y2;
        }
        // 3º oscilador (Minimoog, Voyager): sempre na nota tocada, no centro
        let (osc3_level, osc3_wave, osc3_ratio) = osc3;
        if osc3_level > 0.0 {
            let y3 = simple_osc(&mut v.osc3, (f * osc3_ratio / sr).min(0.45), osc3_wave) * osc3_level;
            l += y3;
            rr += y3;
        }
        if sub_level > 0.0 {
            let mut o = Osc { ph: v.sub_ph, ..Default::default() };
            let y = simple_osc(&mut o, (f * 0.5 / sr).min(0.45), Osc2Wave::Pulse) * sub_level;
            v.sub_ph = o.ph;
            l += y;
            rr += y;
        }
        (l, rr)
}

/// REALISMO no FM-X, que sai pronto e em mono: duas cópias atrasadas, uma de cada lado, com o atraso
/// andando devagar (afinação ±4 cents). O som inteiro fica no centro e o grave não entra nas cópias.
struct Abre {
    buf: Vec<f32>,
    w: usize,
    fase: f32,
    grave: f32,
}

impl Abre {
    fn novo() -> Self {
        Self { buf: vec![0.0; 8192], w: 0, fase: 0.0, grave: 0.0 }
    }

    fn passo(&mut self, x: f32, sr: f32, quanto: f32) -> [f32; 2] {
        self.grave += (x - self.grave) * (TAU * 160.0 / sr);
        let n = self.buf.len();
        self.buf[self.w] = x - self.grave;
        self.fase = (self.fase + 0.55 / sr).fract();
        let ler = |ms: f32| {
            let d = (ms * 0.001 * sr).min((n - 2) as f32);
            let i = d as usize;
            let (a, b) = (self.buf[(self.w + n - i) % n], self.buf[(self.w + n - i - 1) % n]);
            a + (b - a) * (d - i as f32)
        };
        let m = (self.fase * TAU).sin() * 0.67;
        let (a, b) = (ler(7.0 + m), ler(11.0 - m));
        self.w = (self.w + 1) % n;
        let g = 0.5 * quanto;
        let k = 1.0 / (1.0 + 0.7 * g * g).sqrt();
        [(x + g * (0.92 * a + 0.25 * b)) * k, (x + g * (0.92 * b + 0.25 * a)) * k]
    }
}

impl KvSynth {
    /// O FM-X com o REALISMO: sai aberto dos lados (com ele em 0, igual nos dois).
    pub fn abre_fm(&mut self, x: [f32; 2]) -> [f32; 2] {
        if self.realismo <= 0.0 {
            return x;
        }
        self.abre.passo(x[0], self.sr, self.realismo)
    }

    /// Filtro do synth aplicado a um som de fora (FM-X de 8 operadores): mesmo tipo, corte e
    /// ressonância do painel, sem envelope por nota.
    pub fn post_filter(&mut self, l: f32, r: f32) -> [f32; 2] {
        // BRILHO do arpejo: aqui o filtro é da camada toda
        let corte = if self.arp_bri_s == 0.0 { self.cutoff } else { self.cutoff * crate::fastmath::exp2(self.arp_bri_s) };
        if !self.filter_on || (corte >= 19_000.0 && self.filter != Filter::HighPass && self.filter != Filter::BandPass) {
            return [l, r];
        }
        let sr = self.sr;
        let fc = corte.clamp(20.0, sr * 0.45);
        let res = self.resonance.clamp(0.0, 1.0);
        match self.filter {
            f @ (Filter::Sem | Filter::Ir3109 | Filter::Ms20 | Filter::Cs80 | Filter::Ssm | Filter::Cem | Filter::Diode | Filter::Arp | Filter::Digital) => {
                let m = f.vintage().unwrap();
                let (hq, fiel) = (self.filter_hq || self.filter_fiel, self.filter_fiel);
                let [a, b] = &mut self.ext_ladder;
                let [x0, x1] = &mut self.ext_xp;
                {
                    let g = vintage_g(fc, sr, hq);
                    [vintage_run(m, a, x0, l, g, res, hq, fiel), vintage_run(m, b, x1, r, g, res, hq, fiel)]
                }
            }
            Filter::Ladder => {
                let [a, b] = &mut self.ext_ladder;
                {
                    let g = ladder_g(fc, sr);
                    [ladder(a, l, g, res), ladder(b, r, g, res)]
                }
            }
            Filter::Lp24 => {
                let q2 = 0.7 + res * 12.0;
                let g = svf_g(fc, sr);
                let (c1, c2) = (svf_coef(g, 0.54), svf_coef(g, q2));
                let a = svf_run(&mut self.ext_svf[0], l, c1).0;
                let yl = svf_run(&mut self.ext_svf[1], a, c2).0;
                let b = svf_run(&mut self.ext_svf[2], r, c1).0;
                let yr = svf_run(&mut self.ext_svf[3], b, c2).0;
                [yl, yr]
            }
            Filter::Lp12 => {
                let c = svf_coef(svf_g(fc, sr), 0.6 + res * 9.0);
                [svf_run(&mut self.ext_svf[0], l, c).0, svf_run(&mut self.ext_svf[1], r, c).0]
            }
            Filter::BandPass => {
                let c = svf_coef(svf_g(fc, sr), 0.9 + res * 12.0);
                [svf_run(&mut self.ext_svf[0], l, c).1 * 1.5, svf_run(&mut self.ext_svf[1], r, c).1 * 1.5]
            }
            Filter::HighPass => {
                // a mesma ressonância do passa-altas das vozes (12)
                let c = svf_coef(svf_g(fc, sr), 0.6 + res * 12.0);
                [svf_run(&mut self.ext_svf[0], l, c).2, svf_run(&mut self.ext_svf[1], r, c).2]
            }
        }
    }
}

/// Oscilador simples (2º oscilador e sub): serra, quadrada, triângulo ou senoide, sem serrilhado.
#[inline]
fn simple_osc(o: &mut Osc, dt: f32, w: Osc2Wave) -> f32 {
    let p = o.ph;
    let y = match w {
        Osc2Wave::Saw => 2.0 * p - 1.0 - blep(p, dt),
        Osc2Wave::Pulse | Osc2Wave::Ring => {
            let mut y = if p < 0.5 { 1.0 } else { -1.0 };
            y += blep(p, dt);
            let t2 = if p < 0.5 { p + 0.5 } else { p - 0.5 };
            y - blep(t2, dt)
        }
        Osc2Wave::Triangle => {
            let mut sq = if p < 0.5 { 1.0 } else { -1.0 };
            sq += blep(p, dt);
            let t2 = if p < 0.5 { p + 0.5 } else { p - 0.5 };
            sq -= blep(t2, dt);
            o.tri = o.tri * 0.9995 + sq * 4.0 * dt;
            o.tri
        }
        Osc2Wave::Sine => (TAU * p).sin(),
    };
    o.ph += dt;
    if o.ph >= 1.0 {
        o.ph -= 1.0;
    }
    y
}

/// Coeficientes do filtro de estado variável (Simper) para um corte e um Q.
#[derive(Clone, Copy)]
struct SvfCoef {
    k: f32,
    a1: f32,
    a2: f32,
    a3: f32,
}

#[inline]
fn svf_g(f: f32, sr: f32) -> f32 {
    crate::fastmath::tan_filter(PI * f / sr)
}

#[inline]
fn svf_coef(g: f32, q: f32) -> SvfCoef {
    let k = 1.0 / q;
    let a1 = 1.0 / (1.0 + g * (g + k));
    let a2 = g * a1;
    let a3 = g * a2;
    SvfCoef { k, a1, a2, a3 }
}

/// Estado variável (Simper): (passa-baixas, passa-banda, passa-altas).
#[inline]
fn svf_run(st: &mut [f32; 2], x: f32, c: SvfCoef) -> (f32, f32, f32) {
    let v3 = x - st[1];
    let v1 = c.a1 * st[0] + c.a2 * v3;
    let v2 = st[1] + c.a2 * st[0] + c.a3 * v3;
    st[0] = 2.0 * v1 - st[0];
    st[1] = 2.0 * v2 - st[1];
    if st[0].abs() < 1e-20 {
        st[0] = 0.0;
    }
    if st[1].abs() < 1e-20 {
        st[1] = 0.0;
    }
    (v2, v1, x - c.k * v1 - v2)
}

/// Escada do Moog (4 estágios com saturação, modelo de Huovilainen), 2x sobreamostrado.
/// `s` = [estado dos 4 estágios | tanh de cada estado]. A tanh de cada estágio é calculada
/// uma vez só (logo depois de atualizado) e reaproveitada pelo estágio seguinte e pela
/// próxima passada: 5 tanh por passada em vez de 9, com o resultado idêntico bit a bit.
/// Coeficiente da escada (a 2x): uma vez por voz, usado nos dois canais.
#[inline]
fn ladder_g(fc: f32, sr: f32) -> f32 {
    let sr2 = sr * 2.0;
    let fcn = (fc / sr2).min(0.45);
    // ajuste de frequência e de ganho da realimentação (compensa a defasagem)
    1.0 - (-TAU * fcn).exp()
}

#[inline]
fn ladder(s: &mut [f32; 8], x: f32, g: f32, res: f32) -> f32 {
    let k = 4.0 * res * 0.98;
    let [mut s0, mut s1, mut s2, mut s3, mut t0, mut t1, mut t2, mut t3] = *s;
    for _ in 0..2 {
        let input = (x - k * s3).ftanh();
        s0 += g * (input - t0);
        t0 = s0.ftanh();
        s1 += g * (t0 - t1);
        t1 = s1.ftanh();
        s2 += g * (t1 - t2);
        t2 = s2.ftanh();
        s3 += g * (t2 - t3);
        t3 = s3.ftanh();
    }
    let y = s3;
    // tira denormais (tanh(0) = 0: o cache continua igual ao estado)
    let mut out = [s0, s1, s2, s3, t0, t1, t2, t3];
    for i in 0..4 {
        if out[i].abs() < 1e-20 {
            out[i] = 0.0;
            out[i + 4] = 0.0;
        }
    }
    *s = out;
    // compensa a perda de volume com ressonância (como o Minimoog com o "loudness")
    y * (1.0 + 0.6 * k)
}

/// A mesma escada com a saída num estágio antes do último (Voyager, Sub 37, Moog One): 1 = 18 dB
/// (3º estágio), 2 = 12 dB (2º), 3 = 6 dB (1º). A ressonância continua vindo do 4º estágio, como
/// no circuito, por isso ela fica mais mansa nas inclinações menores.
#[inline]
fn ladder_tap(s: &mut [f32; 8], x: f32, g: f32, res: f32, slope: u8) -> f32 {
    let k = 4.0 * res * 0.98;
    let [mut s0, mut s1, mut s2, mut s3, mut t0, mut t1, mut t2, mut t3] = *s;
    for _ in 0..2 {
        let input = (x - k * s3).ftanh();
        s0 += g * (input - t0);
        t0 = s0.ftanh();
        s1 += g * (t0 - t1);
        t1 = s1.ftanh();
        s2 += g * (t1 - t2);
        t2 = s2.ftanh();
        s3 += g * (t2 - t3);
        t3 = s3.ftanh();
    }
    let y = match slope {
        1 => s2,
        2 => s1,
        _ => s0,
    };
    let mut out = [s0, s1, s2, s3, t0, t1, t2, t3];
    for i in 0..4 {
        if out[i].abs() < 1e-20 {
            out[i] = 0.0;
            out[i + 4] = 0.0;
        }
    }
    *s = out;
    y * (1.0 + 0.6 * k)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn render(s: &mut KvSynth, n: usize) -> Vec<f32> {
        (0..n).map(|_| s.render_frame()[0]).collect()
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

    /// som da forma `w` (A3 220 Hz, sem filtro) com OSC CTRL `ctrl`
    fn misc_render(w: Wave, ctrl: f32, note: u8) -> Vec<f32> {
        let mut s = KvSynth::new(SR);
        s.analog = 0.0;
        s.filter_on = false;
        s.wave = w;
        s.osc_ctrl = ctrl;
        s.note_on(note, 100);
        render(&mut s, 24_000)[4800..].to_vec()
    }

    #[test]
    fn misc_forms_have_their_harmonics_and_morph_to_sine() {
        let h = |x: &[f32], k: f32| mag(x, 220.0 * k) / mag(x, 220.0);
        let saw = misc_render(Wave::Saw, 0.0, 57);
        let esaw = misc_render(Wave::ESaw, 0.0, 57);
        // ESAW: 2º e 3º harmônicos mais fortes que na serra (meio mais cheio)
        assert!(h(&esaw, 2.0) > h(&saw, 2.0) * 1.3, "{} {}", h(&esaw, 2.0), h(&saw, 2.0));
        assert!(h(&esaw, 3.0) > h(&saw, 3.0) * 1.3);
        // ESQUARE: só ímpares, 3º e 5º mais fortes que na quadrada
        let sq = misc_render(Wave::Pulse, 0.0, 57);
        let esq = misc_render(Wave::ESquare, 0.0, 57);
        assert!(h(&esq, 2.0) < 0.01);
        assert!(h(&esq, 3.0) > h(&sq, 3.0) * 1.3 && h(&esq, 5.0) > h(&sq, 5.0) * 1.3);
        // OSC CTRL no máximo: senoide (o 3º harmônico que sobra é da saturação final, igual na senoide)
        let sine = misc_render(Wave::Sine, 0.0, 57);
        for w in [Wave::ESaw, Wave::ESquare] {
            let x = misc_render(w, 1.0, 57);
            assert!(h(&x, 2.0) < 0.01 && (h(&x, 3.0) - h(&sine, 3.0)).abs() < 0.01, "{w:?} {} {}", h(&x, 2.0), h(&x, 3.0));
            // volume parecido com a serra
            let g = rms(&misc_render(w, 0.0, 57)) / rms(&saw);
            assert!((0.7..1.4).contains(&g), "{w:?} volume {g}");
        }
    }

    #[test]
    fn misc_forms_do_not_alias() {
        for w in [Wave::ESaw, Wave::ESquare] {
            let mut s = KvSynth::new(SR);
            s.analog = 0.0;
            s.filter_on = false;
            s.wave = w;
            s.note_on(93, 100); // A6 1760 Hz
            let x = render(&mut s, 48_000);
            let seg = &x[4800..];
            let alias = mag(seg, 1760.0 * 6.0 + 600.0) + mag(seg, 1760.0 * 9.0 - 700.0);
            assert!(alias < mag(seg, 1760.0) * 0.02, "{w:?} {alias}");
        }
    }

    #[test]
    fn saw_in_tune_and_no_aliasing() {
        let mut s = KvSynth::new(SR);
        s.analog = 0.0;
        s.filter_on = false;
        s.note_on(93, 100); // A6 1760 Hz
        let x = render(&mut s, 48_000);
        let seg = &x[4800..];
        assert!(mag(seg, 1760.0) > 0.02);
        // energia fora dos harmônicos (ex.: 1760*k ± 600 Hz) bem baixa
        let alias = mag(seg, 1760.0 * 6.0 + 600.0) + mag(seg, 1760.0 * 9.0 - 700.0);
        assert!(alias < mag(seg, 1760.0) * 0.02, "{alias}");
    }

    #[test]
    fn every_wave_and_filter_is_finite() {
        let waves = [Wave::Saw, Wave::SuperSaw, Wave::Pulse, Wave::Triangle, Wave::Sine, Wave::ESaw, Wave::ESquare];
        let filters = [
            Filter::Lp12, Filter::Lp24, Filter::Ladder, Filter::BandPass, Filter::HighPass, Filter::Sem, Filter::Ir3109, Filter::Ms20,
            Filter::Cs80, Filter::Ssm, Filter::Cem, Filter::Diode, Filter::Arp, Filter::Digital,
        ];
        for w in waves {
            for f in filters {
                for res in [0.0, 1.0] {
                    let mut s = KvSynth::new(SR);
                    s.wave = w;
                    s.filter = f;
                    s.resonance = res;
                    s.cutoff = 800.0;
                    s.filter_env = 0.6;
                    s.osc_ctrl = 0.7;
                    s.unison = 3;
                    s.lfo_dest = LfoDest::Cutoff;
                    s.lfo_amount = 0.5;
                    for n in [36u8, 48, 60, 64, 67, 72, 84, 96] {
                        s.note_on(n, 127);
                    }
                    let x = render(&mut s, 24_000);
                    assert!(x.iter().all(|v| v.is_finite()), "{w:?} {f:?}");
                    let p = x.iter().fold(0f32, |a, v| a.max(v.abs()));
                    assert!(p < 4.0 && p > 1e-3, "{w:?} {f:?} {res}: {p}");
                }
            }
        }
    }

    #[test]
    fn ladder_resonance_peaks_at_cutoff() {
        let mut s = KvSynth::new(SR);
        s.analog = 0.0;
        s.filter = Filter::Ladder;
        s.cutoff = 1000.0;
        s.resonance = 0.85;
        s.note_on(36, 127);
        let x = render(&mut s, 48_000);
        let seg = &x[9600..];
        // perto do corte (keytrack em C2: fc ~ 1000*sqrt(65/261) ~ 500 Hz) há pico
        let fc = 1000.0 * (65.4f32 / 261.6).sqrt() * 2f32.powf((1.0 - 0.7) * 0.6);
        let near = (0..8).map(|k| mag(seg, 65.4 * (fc / 65.4).round() + 65.4 * (k as f32 - 4.0))).fold(0f32, f32::max);
        let far = mag(seg, 65.4 * 20.0);
        assert!(near > far * 4.0, "{near} {far}");
    }

    #[test]
    fn cada_placa_de_voz_tem_a_sua_diferenca() {
        let k: Vec<[f32; 4]> = (0..MAX_VOICES).map(cartao_da_voz).collect();
        for j in 0..4 {
            let col: Vec<f32> = k.iter().map(|x| x[j]).collect();
            assert!(col.iter().all(|x| (-1.0..=1.0).contains(x)), "{j}: {col:?}");
            assert!(col.iter().any(|&x| x > 0.2) && col.iter().any(|&x| x < -0.2), "{j}: {col:?}");
            let media = col.iter().sum::<f32>() / col.len() as f32;
            assert!(media.abs() < 0.4, "{j}: média {media}");
        }
        for a in 0..MAX_VOICES {
            for b in a + 1..MAX_VOICES {
                assert_ne!(k[a], k[b], "placas {a} e {b} iguais");
            }
        }
        // a mesma posição sempre dá a mesma placa
        assert_eq!(cartao_da_voz(5), cartao_da_voz(5));
    }

    /// FIDELIDADE MOOG (0.57.0): uma nota A3 220 Hz na escada, sem deriva, com o ajuste `f`
    fn moog_nota(f: impl Fn(&mut KvSynth)) -> Vec<f32> {
        let mut s = KvSynth::new(SR);
        s.analog = 0.0;
        s.filter = Filter::Ladder;
        s.filter_env = 0.0;
        s.resonance = 0.0;
        f(&mut s);
        s.note_on(57, 100);
        render(&mut s, 24_000)[4800..].to_vec()
    }

    #[test]
    fn fidelidade_moog_desligada_por_padrao() {
        let s = KvSynth::new(SR);
        assert_eq!((s.osc3_level, s.osc3_semis, s.osc3_cents, s.ladder_slope, s.overload), (0.0, 0.0, 0.0, 0, 0.0));
        assert!(s.osc3_wave == Osc2Wave::Saw);
    }

    #[test]
    fn escada_de_18_12_e_6_db_deixa_passar_mais_agudos() {
        // serra com o corte em 500 Hz: o 8º harmônico (1760 Hz) cai menos quanto menor a inclinação
        let h8 = |sl: u8| {
            let x = moog_nota(|s| { s.cutoff = 500.0; s.ladder_slope = sl; });
            mag(&x, 1760.0) / mag(&x, 220.0)
        };
        let (d24, d18, d12, d6) = (h8(0), h8(1), h8(2), h8(3));
        assert!(d18 > d24 * 1.5 && d12 > d18 * 1.5 && d6 > d12 * 1.5, "{d24} {d18} {d12} {d6}");
        // e a nota não some nem estoura em nenhuma
        for sl in 0..4u8 {
            let r = rms(&moog_nota(|s| { s.cutoff = 500.0; s.ladder_slope = sl; }));
            assert!(r > 0.01 && r < 1.5, "inclinação {sl}: {r}");
        }
    }

    #[test]
    fn overload_satura_antes_da_escada() {
        // senoide com o filtro aberto: o OVERLOAD acrescenta o 3º harmônico (660 Hz)
        let h3 = |ov: f32| {
            let x = moog_nota(|s| { s.wave = Wave::Sine; s.cutoff = 12_000.0; s.overload = ov; });
            mag(&x, 660.0) / mag(&x, 220.0)
        };
        let (limpo, forte) = (h3(0.0), h3(1.0));
        assert!(forte > limpo * 4.0 && forte > 0.02, "{limpo} {forte}");
        // forte e com ressonância alta, o laço continua estável
        let x = moog_nota(|s| { s.overload = 1.0; s.resonance = 1.0; s.cutoff = 800.0; });
        assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0));
    }

    #[test]
    fn terceiro_oscilador_soma_na_afinacao_pedida() {
        // OSC 1 em senoide, OSC 3 em senoide uma quinta acima (330 Hz), filtro desligado
        let q = |lv: f32| {
            let x = moog_nota(|s| { s.filter_on = false; s.wave = Wave::Sine; s.osc3_level = lv; s.osc3_wave = Osc2Wave::Sine; s.osc3_semis = 7.0; });
            mag(&x, 220.0 * 2f32.powf(7.0 / 12.0)) / mag(&x, 220.0)
        };
        let (sem, com) = (q(0.0), q(1.0));
        assert!(sem < 0.01 && com > 0.3, "{sem} {com}");
        // nos outros motores não toca (o banco de osciladores é só do ANALOG)
        let wt = |lv: f32| moog_nota(|s| { s.engine = Engine::Wavetable; s.osc3_level = lv; });
        assert!(wt(0.0) == wt(1.0));
    }

    /// acorde de 4 notas, sem a deriva do ANALOG (para comparar só a TOLERÂNCIA)
    fn acorde_tol(t: f32) -> (Vec<f32>, KvSynth) {
        let mut s = KvSynth::new(SR);
        s.analog = 0.0;
        s.tolerancia = t;
        s.attack = 0.05;
        s.filter_env = 0.5;
        for n in [48, 55, 60, 64] {
            s.note_on(n, 100);
        }
        (render(&mut s, 24_000), s)
    }

    #[test]
    fn soltar_a_ultima_nota_reinicia_estado_transiente() {
        let mut s = KvSynth::new(SR);
        s.note_on(60, 100);
        s.rng ^= 1;
        s.clock = 123;
        s.lfo_ph = 0.75;
        s.lfo_volta = 2;
        s.steal_tail = [0.25, -0.25];
        s.steals = 7;
        s.steals_held = 3;

        s.note_off(60);

        assert_eq!(s.rng, 0x5EED_1234);
        assert_eq!(s.clock, 0);
        assert_eq!(s.lfo_ph, 0.0);
        assert_eq!(s.lfo_volta, 0);
        assert_eq!(s.steal_tail, [0.0; 2]);
        assert_eq!(s.steals, 0);
        assert_eq!(s.steals_held, 0);
    }

    #[test]
    fn tolerancia_muda_cada_voz_um_pouco() {
        let (zero, s0) = acorde_tol(0.0);
        for v in &s0.voices[..4] {
            assert!(v.tol_oct == 0.0 && v.tol_env == 0.0 && v.desvio == 0.0 && v.pan == [1.0; 2]);
        }
        let (um, s1) = acorde_tol(1.0);
        for (i, v) in s1.voices[..4].iter().enumerate() {
            let k = cartao_da_voz(i);
            assert_eq!(v.tol_oct, k[1] * 0.12);
            assert_eq!(v.tol_env, k[2] * 0.12);
            assert_eq!(v.desvio, k[0] * 3.0);
            assert!(v.desvio.abs() <= 3.0 && v.tol_oct.abs() <= 0.12 && v.tol_env.abs() <= 0.12);
        }
        let dif: Vec<f32> = zero.iter().zip(&um).map(|(a, b)| a - b).collect();
        let (r0, r1, rd) = (rms(&zero), rms(&um), rms(&dif));
        assert!(rd > r0 * 0.01, "não mudou: {rd} de {r0}");
        // sutil: o volume do acorde fica no mesmo lugar (menos de 1 dB)
        assert!((20.0 * (r1 / r0).log10()).abs() < 1.0, "{r0} {r1}");
        // metade da tolerância muda menos que a tolerância toda
        let (meio, _) = acorde_tol(0.5);
        let dm: Vec<f32> = zero.iter().zip(&meio).map(|(a, b)| a - b).collect();
        assert!(rms(&dm) < rd, "{} {rd}", rms(&dm));
    }

    #[test]
    fn a_mesma_voz_soa_sempre_igual_com_tolerancia() {
        // uma nota de cada vez cai sempre na mesma placa (a primeira livre): soa igual
        let mut s = KvSynth::new(SR);
        s.analog = 0.0;
        s.tolerancia = 1.0;
        s.release = 0.01;
        s.note_on(60, 100);
        let a = render(&mut s, 9600);
        s.note_off(60);
        render(&mut s, 24_000);
        assert_eq!(s.active_voices(), 0);
        s.note_on(60, 100);
        let b = render(&mut s, 9600);
        let d = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0f32, f32::max);
        assert!(d < 1e-3, "{d}");
    }

    #[test]
    fn envelope_and_release() {
        let mut s = KvSynth::new(SR);
        s.attack = 0.5;
        s.release = 0.2;
        s.note_on(60, 100);
        let a = rms(&render(&mut s, 2400));
        render(&mut s, 24_000);
        let b = rms(&render(&mut s, 2400));
        assert!(b > a * 3.0, "{a} {b}");
        s.note_off(60);
        render(&mut s, 48_000);
        assert_eq!(s.active_voices(), 0);
    }

    #[test]
    fn mono_glide_and_arp() {
        let mut s = KvSynth::new(SR);
        s.mono = true;
        s.glide = 0.2;
        s.note_on(60, 100);
        s.note_on(72, 100);
        render(&mut s, 4800);
        assert_eq!(s.active_voices(), 1);
        let mut s = KvSynth::new(SR);
        s.arp = Arp::Up;
        s.arp_bpm = 120.0;
        s.note_on(60, 100);
        s.note_on(64, 100);
        s.note_on(67, 100);
        render(&mut s, 48_000);
        assert!(s.active_voices() >= 1);
        s.note_off(60);
        s.note_off(64);
        s.note_off(67);
        render(&mut s, 48_000);
        assert_eq!(s.active_voices(), 0);
    }

    /// maior salto entre duas amostras seguidas
    fn max_step(x: &[f32]) -> f32 {
        x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max)
    }

    #[test]
    fn stolen_voice_fades_instead_of_clicking() {
        // POLIFONIA 2 com release longo: a 3ª nota rouba uma voz que ainda soa forte
        let mut s = KvSynth::new(SR);
        s.wave = Wave::Sine;
        s.filter_on = false;
        s.analog = 0.0;
        s.attack = 0.01;
        s.release = 3.0;
        s.max_voices = 2;
        s.note_on(60, 127);
        s.note_on(64, 127);
        let a = render(&mut s, 4800);
        s.note_on(67, 127);
        let b = render(&mut s, 4800);
        // senoide até ~400 Hz: o passo normal é pequeno; o roubo sem rampa saltaria a amplitude da voz
        let normal = max_step(&a[2400..]);
        let at_steal = max_step(&[&a[4790..], &b[..200]].concat());
        assert!(at_steal < normal * 2.0, "roubo de voz: salto {at_steal} (normal {normal})");
    }

    /// notas que estão soando agora (vozes ativas)
    fn sounding(s: &KvSynth) -> Vec<u8> {
        let mut v: Vec<u8> = s.voices.iter().filter(|v| v.active).map(|v| v.note).collect();
        v.sort();
        v
    }

    #[test]
    fn voice_stealing_prefers_quiet_released_and_keeps_the_bass() {
        let mut s = KvSynth::new(SR);
        s.wave = Wave::Sine;
        s.filter_on = false;
        s.analog = 0.0;
        s.release = 3.0;
        s.max_voices = 4;
        // 52 solta primeiro (fica mais baixa); 48, a mais antiga, solta depois
        s.note_on(48, 127);
        s.note_on(52, 127);
        s.note_on(55, 127);
        s.note_on(59, 127);
        render(&mut s, 2400);
        s.note_off(52);
        render(&mut s, 4800);
        s.note_off(48);
        render(&mut s, 480);
        assert_eq!(sounding(&s), vec![48, 52, 55, 59], "as soltas ainda soam");
        s.note_on(62, 127);
        assert_eq!(sounding(&s), vec![48, 55, 59, 62], "rouba a solta mais baixa, não a mais antiga");
        assert_eq!(s.steals, 1);
        assert_eq!(s.steals_held, 0);

        // todas seguras: cede a mais antiga, menos o baixo
        let mut s = KvSynth::new(SR);
        s.max_voices = 3;
        s.note_on(36, 127);
        s.note_on(60, 127);
        s.note_on(64, 127);
        render(&mut s, 480);
        s.note_on(67, 127);
        assert_eq!(sounding(&s), vec![36, 64, 67], "o baixo fica");
        assert_eq!(s.steals_held, 1);
        // com duas seguras, a mais antiga cede (mesmo sendo a grave)
        let mut s = KvSynth::new(SR);
        s.max_voices = 2;
        s.note_on(36, 127);
        s.note_on(60, 127);
        s.note_on(64, 127);
        assert_eq!(sounding(&s), vec![60, 64]);
    }

    #[test]
    fn arp_does_not_allocate_per_step() {
        let mut s = KvSynth::new(SR);
        s.arp = Arp::UpDown;
        s.arp_range = 4.0;
        s.arp_bpm = 300.0;
        for n in 40..100 {
            s.note_on(n, 100);
        }
        render(&mut s, 4800);
        let (cn, cs) = (s.arp_notes.capacity(), s.arp_seq.capacity());
        render(&mut s, 48_000);
        // as listas de trabalho continuam as mesmas (nada foi realocado no caminho)
        assert_eq!((s.arp_notes.capacity(), s.arp_seq.capacity()), (cn, cs));
        assert!(cs >= 128 * ARP_MAX_RANGE);
    }

    fn clean(w: Wave) -> KvSynth {
        let mut s = KvSynth::new(SR);
        s.analog = 0.0;
        s.filter_on = false;
        s.wave = w;
        s
    }

    #[test]
    fn unison_detune_fica_na_faixa_dos_originais() {
        for u in 1..=3u8 {
            let mut s = clean(Wave::Saw);
            s.unison = u;
            s.note_on(60, 100);
            render(&mut s, 16);
            let n = usize::from(u) + 1;
            let span = 1200.0 * ((1.0 + s.uni_det[n - 1]) / (1.0 + s.uni_det[0])).log2();
            assert!((span - UNI_DETUNE_DEFAULT).abs() < 0.05, "unison {u}: {span} cents");
        }
        // DETUNE ajustável
        let mut s = clean(Wave::Saw);
        s.unison = 1;
        s.uni_detune = 40.0;
        s.note_on(60, 100);
        render(&mut s, 16);
        let span = 1200.0 * ((1.0 + s.uni_det[1]) / (1.0 + s.uni_det[0])).log2();
        assert!((span - 40.0).abs() < 0.05, "{span}");
    }

    #[test]
    fn envelope_proprio_do_filtro_fecha_com_o_volume_sustentado() {
        let mut s = clean(Wave::Saw);
        s.filter_on = true;
        s.filter = Filter::Lp24;
        s.cutoff = 200.0;
        s.filter_env = 0.8;
        s.fenv_own = true;
        s.fenv_decay = 0.15;
        s.fenv_sustain = 0.0;
        s.note_on(48, 100);
        let x = render(&mut s, 48_000);
        let (early, late) = (&x[480..4800], &x[38_400..]);
        let bright = |y: &[f32]| mag(y, 130.8 * 12.0) / mag(y, 130.8).max(1e-9);
        assert!(bright(early) > 4.0 * bright(late), "{} {}", bright(early), bright(late));
        // o volume continua (sustain do volume = 1)
        assert!(rms(late) > 0.3 * rms(early));
        // invertido: o filtro começa fechado e abre
        s.fenv_invert = true;
        s.cutoff = 4000.0;
        s.all_notes_off();
        render(&mut s, 24_000);
        s.note_on(48, 100);
        let x = render(&mut s, 48_000);
        assert!(bright(&x[480..4800]) < bright(&x[38_400..]));
    }

    #[test]
    fn anel_do_cs80_cria_bandas_laterais() {
        let mut s = clean(Wave::Sine);
        s.ring_depth = 1.0;
        s.ring_speed = 100.0;
        s.note_on(69, 100);
        let x = render(&mut s, 48_000);
        let seg = &x[4800..];
        assert!(mag(seg, 340.0) > 4.0 * mag(seg, 440.0), "{} {}", mag(seg, 340.0), mag(seg, 440.0));
        assert!(mag(seg, 540.0) > 4.0 * mag(seg, 440.0));
    }

    #[test]
    fn acento_do_303_sobe_volume_e_abre_o_filtro() {
        let run = |vel: u8| {
            let mut s = clean(Wave::Saw);
            s.filter_on = true;
            s.filter = Filter::Diode;
            s.cutoff = 300.0;
            s.vel_amp = 0.0;
            s.vel_filter = 0.0;
            s.accent = 1.0;
            s.note_on(36, vel);
            let x = render(&mut s, 4800);
            rms(&x[240..])
        };
        assert!(run(127) > 1.3 * run(80), "{} {}", run(127), run(80));
    }

    #[test]
    fn forca_da_nota_desligada_nao_muda_o_volume() {
        let run = |vel: u8, va: f32| {
            let mut s = clean(Wave::Saw);
            s.vel_amp = va;
            s.note_on(60, vel);
            rms(&render(&mut s, 9600)[2400..])
        };
        assert!((run(127, 0.0) - run(30, 0.0)).abs() < 1e-3);
        assert!(run(127, 0.65) > 1.5 * run(30, 0.65));
    }

    #[test]
    fn duo_toca_as_duas_notas_e_prioridade_grave() {
        let mut s = clean(Wave::Sine);
        s.mono = true;
        s.duo = true;
        s.note_on(57, 100); // 220
        s.note_on(69, 100); // 440
        let x = render(&mut s, 24_000);
        let seg = &x[4800..];
        assert_eq!(s.active_voices(), 1);
        assert!(mag(seg, 220.0) > 0.05 && mag(seg, 440.0) > 0.05, "{} {}", mag(seg, 220.0), mag(seg, 440.0));
        // prioridade grave: a nota mais aguda depois não toma o lugar
        let mut s = clean(Wave::Sine);
        s.mono = true;
        s.priority = Priority::Low;
        s.note_on(57, 100);
        s.note_on(69, 100);
        let x = render(&mut s, 24_000);
        let seg = &x[4800..];
        assert!(mag(seg, 220.0) > 10.0 * mag(seg, 440.0));
        // soltar a grave passa para a aguda
        s.note_off(57);
        let x = render(&mut s, 24_000);
        assert!(mag(&x[4800..], 440.0) > 10.0 * mag(&x[4800..], 220.0));
    }

    #[test]
    fn slide_so_entre_notas_ligadas() {
        let mut s = clean(Wave::Sine);
        s.mono = true;
        s.legato = true;
        s.glide = 0.3;
        s.glide_legato_only = true;
        s.note_on(57, 100);
        render(&mut s, 4800);
        s.note_off(57);
        render(&mut s, 2400);
        // nota separada: começa já afinada (sem glide a partir da voz solta)
        s.note_on(69, 100);
        let x = render(&mut s, 4800);
        assert!(mag(&x[..2400], 440.0) > 4.0 * mag(&x[..2400], 220.0));
    }

    #[test]
    fn extras_dos_classicos_sao_finitos() {
        for w2 in [Osc2Wave::Saw, Osc2Wave::Pulse, Osc2Wave::Triangle, Osc2Wave::Sine, Osc2Wave::Ring] {
            let mut s = KvSynth::new(SR);
            s.osc2_level = 0.8;
            s.osc2_wave = w2;
            s.osc2_semis = 7.0;
            s.sub_level = 0.5;
            s.noise_level = 0.3;
            s.hp_cutoff = 300.0;
            s.hp_res = 0.5;
            s.drive = 1.0;
            s.env_ctrl = 0.8;
            s.ring_depth = 0.5;
            s.ring_env = 0.5;
            s.fine_cents = 20.0;
            s.note_on(60, 100);
            s.note_on(64, 127);
            let x = render(&mut s, 9600);
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 8.0));
            assert!(rms(&x) > 0.01);
        }
    }

    #[test]
    fn arpejo_segue_o_tempo() {
        // 1/16 no TEMPO 120 = 8 passos por segundo, mesmo com o RATE em 30
        let mut s = KvSynth::new(SR);
        s.arp = Arp::Up;
        s.arp_bpm = 30.0;
        s.arp_sync = 4;
        s.tempo = 120.0;
        s.note_on(60, 100);
        s.note_on(64, 100);
        let mut starts = 0;
        let mut last = 0u64;
        for _ in 0..SR as usize {
            s.render_frame();
            if s.clock != last {
                starts += 1;
                last = s.clock;
            }
        }
        assert!((7..=9).contains(&starts), "{starts}");
        // TEMPO 60: metade
        s.tempo = 60.0;
        starts = 0;
        for _ in 0..SR as usize {
            s.render_frame();
            if s.clock != last {
                starts += 1;
                last = s.clock;
            }
        }
        assert!((3..=5).contains(&starts), "{starts}");
    }

    #[test]
    fn passa_altas_tira_o_grave() {
        let run = |hp: f32| {
            let mut s = clean(Wave::Saw);
            s.hp_cutoff = hp;
            s.note_on(36, 100);
            mag(&render(&mut s, 24_000)[4800..], 65.4)
        };
        assert!(run(1000.0) < 0.1 * run(10.0));
    }

    // ---------------- SOBREAMOSTRAGEM (P0) ----------------

    /// energia fora dos harmônicos de f0 em dB (janela de Hann, 16384 pontos do fim)
    fn fora_dos_harmonicos(x: &[f32], f0: f32) -> f32 {
        let n = 16384;
        let off = x.len() - n;
        let mut re: Vec<f32> = (0..n).map(|i| x[off + i] * (0.5 - 0.5 * (TAU * i as f32 / n as f32).cos())).collect();
        let mut im = vec![0f32; n];
        crate::synth_engines::fft(&mut re, &mut im, false);
        let bin = SR / n as f32;
        let (mut h, mut a) = (0f64, 0f64);
        for k in 2..n / 2 {
            let f = k as f32 * bin;
            let p = (re[k] * re[k] + im[k] * im[k]) as f64;
            let m = (f / f0).round();
            if m >= 1.0 && (f - m * f0).abs() <= 4.0 * bin {
                h += p;
            } else {
                a += p;
            }
        }
        (10.0 * (a / (h + a)).log10()) as f32
    }

    fn nota_aguda(os: u8, drive: f32) -> Vec<f32> {
        let mut s = KvSynth::new(SR);
        s.filter_on = false;
        s.analog = 0.0;
        s.wave = Wave::Saw;
        s.drive = drive;
        s.oversample = os;
        s.note_on(93, 120);
        render(&mut s, 40_000)
    }

    #[test]
    fn sobreamostragem_tira_serrilhado_do_agudo() {
        let f0 = 1760.0;
        let d = fora_dos_harmonicos(&nota_aguda(0, 1.0), f0);
        let e = fora_dos_harmonicos(&nota_aguda(1, 1.0), f0);
        let m = fora_dos_harmonicos(&nota_aguda(2, 1.0), f0);
        assert!(e < d - 10.0, "econômica {e:.1} dB x desligada {d:.1} dB");
        // (desde a 0.26.0 a desligada também ficou melhor, com o polyBLEP de 4 pontos: a diferença
        // caiu de uns 23 para uns 20 dB; o que importa é a máxima continuar abaixo de -38 dB)
        assert!(m < d - 15.0 && m < -38.0, "máxima {m:.1} dB x desligada {d:.1} dB");
    }

    #[test]
    fn sobreamostragem_nao_muda_o_volume() {
        // nota média, sem DRIVE e com DRIVE: o nível fica igual a menos de 0,3 dB
        for drive in [0.0, 0.7] {
            let lvl = |os: u8| {
                let mut s = KvSynth::new(SR);
                s.analog = 0.0;
                s.drive = drive;
                s.oversample = os;
                s.note_on(57, 100);
                rms(&render(&mut s, 24_000)[4000..])
            };
            let base = lvl(0);
            for os in [1, 2] {
                let db = 20.0 * (lvl(os) / base).log10();
                assert!(db.abs() < 0.3, "drive {drive}, nível {os}: {db:.2} dB");
            }
        }
    }

    #[test]
    fn sobreamostragem_motores_fm_e_pd_finitos_e_no_tom() {
        for eng in [Engine::Fm, Engine::Fm4, Engine::PhaseDist, Engine::RingAm, Engine::Ipd, Engine::Dco, Engine::La, Engine::Ensemble, Engine::VcoSub] {
            for os in [0u8, 1, 2] {
                let mut s = KvSynth::new(SR);
                s.engine = eng;
                s.osc_ctrl = 0.4;
                s.oversample = os;
                s.note_on(69, 110);
                let x = render(&mut s, 24_000);
                assert!(x.iter().all(|v| v.is_finite()), "{eng:?} nível {os}");
                assert!(rms(&x[4000..]) > 1e-3, "{eng:?} nível {os}: mudo");
            }
        }
    }

    #[test]
    fn trocar_a_sobreamostragem_tocando_nao_estala() {
        let mut s = KvSynth::new(SR);
        s.analog = 0.0;
        s.drive = 0.5;
        s.note_on(45, 100);
        let mut x = render(&mut s, 12_000);
        let antes = max_step(&x[6000..]);
        for os in [1u8, 2, 0, 2, 1, 0] {
            s.oversample = os;
            x = render(&mut s, 4_000);
            // o atraso dos filtros muda: a 1ª amostra pode pular, mas não mais que um ciclo normal
            assert!(max_step(&x) < antes * 4.0 + 0.05, "nível {os}: salto {} (normal {antes})", max_step(&x));
        }
    }

    /// Toca o desenho e devolve cada nota: (passo em que entrou, nota, força 0..127, duração em passos).
    fn toca_desenho(passos: &[(f32, f32)], teclas: &[u8], n: f32, muda: impl Fn(&mut KvSynth)) -> Vec<(f32, u8, u8, f32)> {
        let mut s = KvSynth::new(48000.0);
        s.arp = Arp::Up;
        s.arp_bpm = 120.0; // 0,25 s por passo
        s.arp_fm = true; // as notas saem na fila, em vez de nas vozes
        s.arp_plen = passos.len() as u8;
        s.set_arp_pattern(ARP_DESENHO);
        for (i, &(a, b)) in passos.iter().enumerate() {
            s.arp_desenho[i].set_notas(a);
            s.arp_desenho[i].set_forma(b);
        }
        muda(&mut s);
        for &t in teclas {
            s.note_on(t, 127);
        }
        let mut r: Vec<(f32, u8, u8, f32)> = Vec::new();
        for i in 0..(n * 12000.0) as usize {
            s.arp_anda();
            let t = i as f32 / 12000.0;
            for e in s.arp_ev.drain(..) {
                match e {
                    ArpEv::On(k, v) => r.push((t, k, v, -1.0)),
                    ArpEv::Off(k) => {
                        let x = r.iter_mut().rev().find(|x| x.1 == k && x.3 < 0.0).expect("soltou nota que não soava");
                        x.3 = t - x.0;
                    }
                    // 200 = deslize; no lugar da força, 100 + os semitons
                    ArpEv::Desliza(semis, _) => r.push((t, 200, (100.0 + semis) as u8, 0.0)),
                    ArpEv::Solta => panic!("o desenho solta nota por nota"),
                }
            }
        }
        r
    }

    #[test]
    fn desenho_guarda_cada_ajuste_no_numero() {
        let mut p = ArpPasso::vazio();
        assert_eq!(p, ArpPasso { linhas: 0, volume: 0.8, repete: 1, baixo: 0, dura: 0.8, altura: 0, chance: 1.0, ordem: false, pan: 0.5, brilho: 0.0, desliza: false, atraso: 0.0, condicao: 0 });
        for (l, v, r, b) in [(0x3FF, 100, 4, 31), (1, 0, 1, 0), (0x201, 57, 3, 17)] {
            let x = ArpPasso::notas(l, v, r, b);
            assert!(x <= ARP_NOTAS_MAX && x as u32 as f32 == x);
            p.set_notas(x);
            assert_eq!((u32::from(p.linhas), (p.volume * 100.0).round() as u32, u32::from(p.repete), u32::from(p.baixo)), (l, v, r, b));
        }
        for (d, a, c) in [(640, 24, 100), (1, -24, 0), (30, 7, 45)] {
            let x = ArpPasso::forma(d, a, c);
            assert!(x <= ARP_FORMA_MAX);
            p.set_forma(x);
            assert_eq!(((p.dura * 20.0).round() as u32, i32::from(p.altura), (p.chance * 100.0).round() as u32), (d, a, c));
        }
    }

    #[test]
    fn desenho_toca_linhas_volume_duracao_altura_e_repetir() {
        let n = ArpPasso::notas;
        let f = ArpPasso::forma;
        let r = toca_desenho(
            &[
                (n(1 << 8 | 1, 100, 1, 3), f(10, 0, 100)), // BAIXO por 3 passos e a nota 1 por meio
                (n(1 << 3, 50, 1, 0), f(20, 0, 100)),      // nota 4 = a 1 uma oitava acima
                (n(0, 80, 1, 0), f(16, 0, 100)),           // pausa
                (n(1 << 9, 100, 2, 0), f(16, 12, 100)),    // acorde 2x, uma oitava acima
            ],
            &[64, 60, 67],
            3.99,
            |_| {},
        );
        let quer: [(f32, u8, u8, f32); 9] = [
            (0.0, 60, 127, 0.5),
            (0.0, 48, 127, 3.0),
            (1.0, 72, 64, 1.0),
            (3.0, 72, 127, 0.4),
            (3.0, 76, 127, 0.4),
            (3.0, 79, 127, 0.4),
            (3.5, 72, 127, 0.4),
            (3.5, 76, 127, 0.4),
            (3.5, 79, 127, 0.4),
        ];
        assert_eq!(r.len(), quer.len(), "{r:?}");
        for (a, b) in r.iter().zip(quer) {
            assert!((a.0 - b.0).abs() < 1e-2 && a.1 == b.1 && a.2 == b.2 && (a.3 - b.3).abs() < 1e-2, "{a:?} {b:?}");
        }
    }

    #[test]
    fn desenho_ordem_oitavas_16_passos_e_chance() {
        let n = ArpPasso::notas;
        let f = ArpPasso::forma;
        // DOWN conta da aguda para a grave; passando da última, uma oitava abaixo
        let p: Vec<_> = (0..4).map(|i| (n(1 << i, 100, 1, 0), f(10, 0, 100))).collect();
        let notas = |r: Vec<(f32, u8, u8, f32)>| r.iter().map(|x| x.1).collect::<Vec<_>>();
        assert_eq!(notas(toca_desenho(&p, &[60, 64, 67], 3.9, |s| s.arp = Arp::Down)), [67, 64, 60, 55]);
        // OITAVAS 2: a segunda volta sobe
        assert_eq!(notas(toca_desenho(&p[..2], &[60, 64], 5.9, |s| s.arp_range = 2.0)), [60, 64, 72, 76, 60, 64]);
        // 16 passos, só o último toca
        let mut q = vec![(n(0, 80, 1, 0), f(16, 0, 100)); 16];
        q[15] = p[0];
        let r = toca_desenho(&q, &[60], 31.9, |_| {});
        assert!(r.len() == 2 && (r[0].0 - 15.0).abs() < 0.02 && (r[1].0 - 31.0).abs() < 0.02, "{r:?}");
        // CHANCE de 30 % toca perto disso, e 0 % nunca toca
        let r = toca_desenho(&[(n(1, 100, 4, 0), f(10, 0, 30))], &[60], 399.9, |_| {}).len() / 4;
        assert!((80..160).contains(&r), "{r} de 400");
        assert!(toca_desenho(&[(n(1, 100, 1, 0), f(10, 0, 0))], &[60], 50.0, |_| {}).is_empty());
    }

    #[test]
    fn desenho_ordem_do_nord() {
        // um passo só, com a linha ORDEM: anda pela direção, pelo ZIGZAG e pelas OITAVAS
        let toca = |modo: Arp, zig: bool, oit: f32, dir: u8, n: f32| {
            let r = toca_desenho(&[(ArpPasso::notas(0, 100, 1, 0), ArpPasso::forma(10, 0, 100))], &[64, 60, 67], n - 0.1, |s| {
                s.arp = modo;
                s.arp_zigzag = zig;
                s.arp_range = oit;
                s.arp_poly_dir = dir;
                s.arp_desenho[0].set_extra(ArpPasso::extra(true, 50));
            });
            r.iter().map(|x| x.1).collect::<Vec<_>>()
        };
        assert_eq!(toca(Arp::Up, false, 1.0, 0, 4.0), [60, 64, 67, 60]);
        assert_eq!(toca(Arp::Down, false, 1.0, 0, 4.0), [67, 64, 60, 67]);
        assert_eq!(toca(Arp::UpDown, false, 1.0, 0, 6.0), [60, 64, 67, 64, 60, 64]);
        // sobe dois, volta um
        assert_eq!(toca(Arp::Up, true, 2.0, 0, 6.0), [60, 67, 64, 72, 67, 76]);
        // uma oitava e uma quinta: na de cima só entram as notas até a quinta
        assert_eq!(toca(Arp::Up, false, 1.0 + 5.0 / 12.0, 0, 6.0), [60, 64, 67, 72, 76, 60]);
        // POLY: as inversões, subindo e descendo
        assert_eq!(toca(Arp::Poly, false, 2.0, 0, 3.0), [60, 64, 67, 64, 67, 72, 67, 72, 76]);
        assert_eq!(toca(Arp::Poly, false, 2.0, 1, 2.0), [72, 76, 79, 67, 72, 76]);
        assert_eq!(toca(Arp::Poly, false, 1.0, 0, 2.0), [60, 64, 67, 60, 64, 67]);
    }

    /// posição do ajuste em ARP_MAIS_PARAMS
    fn mais(nome: &str) -> usize {
        ARP_MAIS_PARAMS.iter().position(|q| q.0 == nome).unwrap()
    }

    /// Um passo com a linha ORDEM, com os ajustes gerais pedidos: (hora, nota, força).
    fn toca_mais(modo: Arp, teclas: &[u8], n: f32, ajustes: &[(&str, f32)]) -> Vec<(f32, u8, u8)> {
        let p: Vec<_> = (0..4).map(|_| (ArpPasso::notas(0, 100, 1, 0), ArpPasso::forma(10, 0, 100))).collect();
        toca_desenho(&p, teclas, n - 0.05, |s| {
            s.arp = modo;
            s.arp_desenho.iter_mut().for_each(|p| p.set_extra(ArpPasso::extra(true, 50)));
            ajustes.iter().for_each(|&(k, v)| s.set_arp_mais(mais(k), v));
        })
        .iter()
        .map(|x| (x.0, x.1, x.2))
        .collect()
    }

    #[test]
    fn arpejo_ordens_e_ajustes_gerais() {
        let n = |r: Vec<(f32, u8, u8)>| r.iter().map(|x| x.1).collect::<Vec<_>>();
        let t = |r: &[(f32, u8, u8)]| r.iter().map(|x| (x.0 * 100.0).round() / 100.0).collect::<Vec<_>>();
        let ac = [64u8, 60, 67];
        assert_eq!(n(toca_mais(Arp::Tocada, &ac, 4.0, &[])), [64, 60, 67, 64]);
        assert_eq!(n(toca_mais(Arp::DeFora, &ac, 4.0, &[])), [60, 67, 64, 60]);
        assert_eq!(n(toca_mais(Arp::Duas, &ac, 5.0, &[])), [60, 60, 64, 64, 67]);
        assert_eq!(n(toca_mais(Arp::Up, &ac, 4.0, &[("ArpOffset", 1.0)])), [64, 67, 60, 64]);
        // SOBE A CADA VOLTA: a volta tem 4 passos
        assert_eq!(n(toca_mais(Arp::Up, &[60], 13.0, &[("ArpShift", 5.0), ("ArpShiftTimes", 3.0)])), [60, 60, 60, 60, 65, 65, 65, 65, 70, 70, 70, 70, 60]);
        // duas voltas e para
        assert_eq!(toca_mais(Arp::Up, &ac, 20.0, &[("ArpRepeats", 2.0)]).len(), 8);
        // escala de dó maior e acorde por tecla
        assert_eq!(n(toca_mais(Arp::Up, &[61, 66], 2.0, &[("ArpScale", 1.0)])), [60, 65]);
        assert_eq!(n(toca_mais(Arp::Up, &[60], 4.0, &[("ArpChord", 4.0)])), [60, 63, 67, 60]);
        // suingue: o segundo de cada par atrasa, o par inteiro não
        assert_eq!(t(&toca_mais(Arp::Up, &ac, 5.0, &[("ArpSwing", 0.5)])), [0.0, 1.25, 2.0, 3.25, 4.0]);
        // força: só o volume do passo
        let mut r = toca_desenho(&[(ArpPasso::notas(1, 50, 4, 0), ArpPasso::forma(10, 0, 100))], &[60], 0.9, |s| s.set_arp_mais(mais("ArpRepeatFade"), -1.0));
        assert_eq!(r.drain(..).map(|x| x.2).collect::<Vec<_>>(), [64, 48, 32, 16]);
        // ESPALHAR: da grave para a aguda e ao contrário
        for (x, quer) in [(1.0, [60, 64, 67]), (-1.0, [67, 64, 60])] {
            let r = toca_desenho(&[(ArpPasso::notas(1 << ARP_L_ACORDE, 100, 1, 0), ArpPasso::forma(4, 0, 100))], &ac, 0.95, |s| s.set_arp_mais(mais("ArpStrum"), x));
            assert_eq!(r.iter().map(|x| x.1).collect::<Vec<_>>(), quer);
            assert!((r[1].0 - 0.25).abs() < 0.01 && (r[2].0 - 0.5).abs() < 0.01 && r.iter().all(|x| (x.3 - 0.2).abs() < 0.01), "{r:?}");
        }
        // HUMANO mexe na hora e na força; VARIAR toca só notas do acorde
        let r = toca_mais(Arp::Up, &ac, 40.0, &[("ArpHuman", 1.0), ("ArpVary", 1.0)]);
        assert!(r.len() == 40 && r.iter().any(|x| x.0.fract() > 0.05) && r.iter().any(|x| x.2 < 110) && r.iter().all(|x| ac.contains(&x.1)), "{r:?}");
        assert!((20..70).contains(&toca_mais(Arp::Up, &ac, 100.0, &[("ArpChance", 0.45)]).len()));
        // os ritmos prontos também passam a usar os ajustes
        let r = toca_desenho(&[], &ac, 3.95, |s| {
            s.arp_plen = 16;
            s.set_arp_pattern(2); // CONTRA: pausa, nota
            s.set_arp_mais(mais("ArpSwing"), 1.0);
        });
        assert_eq!(r.iter().map(|x| ((x.0 * 100.0).round() / 100.0, x.1)).collect::<Vec<_>>(), [(1.5, 60), (3.5, 64)]);
    }

    #[test]
    fn arpejo_passo_com_deslize_atraso_condicao_e_faixas() {
        let f = |d| ArpPasso::forma(d, 0, 100);
        let n = |l: u32, v: u32| ArpPasso::notas(l, v, 1, 0);
        for (b, d, a, c) in [(-64, true, 15, 7), (63, false, 0, 0), (-1, true, 3, 2)] {
            let x = ArpPasso::extra(true, 100) + ArpPasso::extra2(b, d, a, c);
            assert!(x <= ARP_EXTRA_MAX);
            let mut p = ArpPasso::vazio();
            p.set_extra(x);
            assert_eq!((p.ordem, p.pan, p.brilho, p.desliza, p.atraso, u32::from(p.condicao)), (true, 1.0, b as f32 / 16.0, d, a as f32 / 32.0, c));
        }
        // o passo 2 entra meio quarto atrasado e escorrega do dó; o 3 só toca na 2ª volta de cada duas
        let r = toca_desenho(&[(n(1, 100), f(10)), (n(2, 100), f(10)), (n(4, 100), f(10))], &[60, 64, 67], 5.9, |s| {
            s.arp_desenho[1].set_extra(ArpPasso::extra2(0, true, 8, 0));
            s.arp_desenho[2].set_extra(ArpPasso::extra2(0, false, 0, 2));
        });
        assert_eq!(r.iter().map(|x| ((x.0 * 100.0).round() / 100.0, x.1)).collect::<Vec<_>>(), [(0.0, 60), (1.25, 64), (1.25, 200), (3.0, 60), (4.25, 64), (4.25, 200), (5.0, 67)]);
        assert_eq!(r[2].2, 96, "desliza de -4 semitons");
        // faixa VOLUME com 3 passos num desenho de 2: os volumes giram
        let r = toca_desenho(&[(n(1, 100), f(10)), (n(1, 50), f(10)), (n(1, 25), f(10))], &[60], 5.9, |s| {
            s.arp_plen = 2;
            s.set_arp_mais(mais("ArpLenVol"), 3.0);
        });
        assert_eq!(r.iter().map(|x| x.2).collect::<Vec<_>>(), [127, 64, 32, 127, 64, 32]);
        // por onde anda: ré, vai e volta, e do passo 2 em diante; 32 passos
        let anda = |dir: f32, ini: f32, plen: u8, t: f32| {
            let p: Vec<_> = (0..32).map(|i| (n(1, 100), ArpPasso::forma(10, i % 24, 100))).collect();
            toca_desenho(&p, &[60], t - 0.1, |s| {
                s.arp_plen = plen;
                s.set_arp_mais(mais("ArpPlayDir"), dir);
                s.set_arp_mais(mais("ArpStart"), ini);
            })
            .iter()
            .map(|x| x.1 - 60)
            .collect::<Vec<_>>()
        };
        assert_eq!(anda(1.0, 0.0, 4, 5.0), [3, 2, 1, 0, 3]);
        assert_eq!(anda(2.0, 0.0, 4, 8.0), [0, 1, 2, 3, 2, 1, 0, 1]);
        assert_eq!(anda(0.0, 2.0, 3, 5.0), [2, 3, 4, 2, 3]);
        assert_eq!(anda(0.0, 0.0, 32, 33.0)[22..], [22, 23, 0, 1, 2, 3, 4, 5, 6, 7, 0]);
        assert!(anda(4.0, 0.0, 8, 50.0).windows(2).all(|w| w[0].abs_diff(w[1]) == 1), "passeia de um em um");
    }

    #[test]
    fn arpejo_vagas_gatilho_relogio_e_hold() {
        let novo = || {
            let mut s = KvSynth::new(48000.0);
            s.arp = Arp::Up;
            s.arp_bpm = 120.0; // 12000 amostras por passo
            s.arp_fm = true;
            s.arp_plen = 4;
            s.set_arp_pattern(ARP_DESENHO);
            s.arp_desenho.iter_mut().for_each(|p| {
                p.set_notas(ArpPasso::notas(1, 100, 1, 0));
                p.set_forma(ArpPasso::forma(10, 0, 100));
            });
            s
        };
        let anda = |s: &mut KvSynth, passos: f32| {
            let mut r = Vec::new();
            for i in 0..(passos * 12000.0) as usize {
                s.arp_anda();
                r.extend(s.arp_ev.drain(..).filter_map(|e| if let ArpEv::On(n, _) = e { Some(((i as f32 / 1200.0).round() / 10.0, n)) } else { None }));
            }
            r
        };
        // VAGA nova no meio da volta: o desenho antigo toca até o fim dela (troca 3) ou até o passo (1)
        for (troca, quer) in [(3.0, [60, 60, 72, 72]), (1.0, [72, 72, 72, 72])] {
            let mut s = novo();
            s.set_arp_mais(mais("ArpLaunch"), troca);
            s.note_on(60, 100);
            anda(&mut s, 1.5);
            s.set_arp_mais(mais("ArpSlot"), 1.0);
            s.arp_desenho.iter_mut().for_each(|p| p.set_forma(ArpPasso::forma(10, 12, 100)));
            assert_eq!(anda(&mut s, 4.0).iter().map(|x| x.1).collect::<Vec<_>>(), quer, "troca {troca}");
        }
        // CADA TECLA recomeça; as teclas do mesmo acorde não
        let mut s = novo();
        s.set_arp_mais(mais("ArpTrigger"), 1.0);
        s.note_on(60, 100);
        s.note_on(64, 100);
        assert_eq!(anda(&mut s, 1.5), [(0.0, 60), (1.0, 60)]);
        s.note_on(67, 100);
        assert_eq!(anda(&mut s, 1.5), [(0.0, 60), (1.0, 60)]);
        // RELÓGIO: a nota espera a batida, também com suingue
        for (sw, quer) in [(0.0, [(0.7, 60), (1.7, 60), (2.7, 60)]), (1.0, [(1.2, 60), (1.7, 60), (3.2, 60)])] {
            let mut s = novo();
            s.set_arp_mais(mais("ArpTrigger"), 2.0);
            s.set_arp_mais(mais("ArpSwing"), sw);
            anda(&mut s, 2.3);
            s.note_on(60, 100);
            assert_eq!(anda(&mut s, 3.5), quer, "suingue {sw}");
        }
        // HOLD que soma: teclas novas entram, a repetida sai; FORA DO HOLD solta normal
        let mut s = novo();
        s.set_arp_hold(true);
        s.set_arp_mais(mais("ArpHoldAdd"), 1.0);
        for k in [60, 64, 60] {
            s.note_on(k, 100);
            s.note_off(k);
        }
        assert_eq!(s.held.iter().map(|x| x.0).collect::<Vec<_>>(), [64]);
        s.set_arp_mais(mais("ArpHoldOff"), 1.0);
        assert!(s.held.is_empty());
        s.note_on(60, 100);
        s.note_off(60);
        assert!(s.held.is_empty());
    }

    #[test]
    fn arpejo_brilho_e_deslize_nas_vozes() {
        let mut s = KvSynth::new(48000.0);
        s.arp = Arp::Up;
        s.arp_bpm = 120.0;
        s.arp_plen = 2;
        s.set_arp_pattern(ARP_DESENHO);
        for (i, e) in [ArpPasso::extra(true, 50), ArpPasso::extra(true, 50) + ArpPasso::extra2(32, true, 0, 0)].into_iter().enumerate() {
            s.arp_desenho[i].set_notas(ArpPasso::notas(0, 100, 1, 0));
            s.arp_desenho[i].set_extra(e);
        }
        s.note_on(48, 100);
        s.note_on(60, 100);
        (0..12_010).for_each(|_| {
            s.render_frame();
        });
        let v = s.voices.iter().find(|v| v.active && v.note == 60).unwrap();
        assert!(v.arp_cut == 2.0 && v.freq < 135.0, "{} {}", v.arp_cut, v.freq);
        (0..11_000).for_each(|_| {
            s.render_frame();
        });
        assert!((s.voices.iter().find(|v| v.active && v.note == 60).unwrap().freq - 261.6).abs() < 3.0);
        assert!(s.arp_nas_vozes());
    }

    #[test]
    fn desenho_gate_segura_a_nota_e_corta_o_volume() {
        let mut s = KvSynth::new(48000.0);
        s.analog = 0.0;
        s.arp = Arp::Gate;
        s.arp_bpm = 120.0; // 12000 amostras por passo
        s.arp_plen = 4;
        s.set_arp_dureza(1.0);
        s.set_arp_pattern(ARP_DESENHO);
        for (i, (l, d, pan)) in [(1 << 9, 10, 50), (0, 16, 50), (1 << 9, 20, 0), (1 << 9, 20, 100)].into_iter().enumerate() {
            s.arp_desenho[i].set_notas(ArpPasso::notas(l, 100, 1, 0));
            s.arp_desenho[i].set_forma(ArpPasso::forma(d, 0, 100));
            s.arp_desenho[i].set_extra(ArpPasso::extra(false, pan));
        }
        s.note_on(57, 110);
        s.note_on(64, 110);
        let mut x = Vec::new();
        for _ in 0..48000 {
            x.push(s.render_frame());
        }
        let pico = |a: usize, b: usize, c: usize| x[a..b].iter().fold(0f32, |m, v| m.max(v[c].abs()));
        assert!(pico(1000, 5000, 0) > 0.02 && pico(1000, 5000, 1) > 0.02, "passo aberto");
        assert!(pico(7500, 23900, 0) < 1e-3, "meio passo e pausa: {}", pico(7500, 23900, 0));
        assert!(pico(25000, 35000, 0) > 0.02 && pico(25000, 35000, 1) < 1e-3, "esquerda");
        assert!(pico(37000, 47000, 1) > 0.02 && pico(37000, 47000, 0) < 1e-3, "direita");
        assert_eq!(s.voices.iter().filter(|v| v.gate).count(), 2, "o GATE não toca de novo");
        s.note_off(57);
        s.render_frame();
        assert_eq!(s.voices.iter().filter(|v| v.gate).count(), 1);
        s.note_off(64);
        s.arp = Arp::Off;
        for _ in 0..4000 {
            s.render_frame();
        }
        assert!(s.arp_lr == [1.0; 2] && s.voices.iter().all(|v| !v.gate));
    }

    /// Soltar as teclas, sair do desenho ou desligar o arpejo nunca deixa nota presa.
    #[test]
    fn desenho_nao_prende_nota() {
        for jeito in 0..4 {
            let mut s = KvSynth::new(48000.0);
            s.release = 0.01;
            s.arp = Arp::Up;
            s.arp_bpm = 240.0;
            s.arp_plen = 4;
            s.set_arp_pattern(ARP_DESENHO);
            for p in s.arp_desenho.iter_mut() {
                p.set_notas(ArpPasso::notas(0x3FF, 100, 3, 31));
                p.set_forma(ArpPasso::forma(640, 0, 100));
                p.set_extra(ArpPasso::extra(true, 50) + ArpPasso::extra2(20, true, 5, 0));
            }
            s.set_arp_mais(mais("ArpStrum"), 1.0);
            s.set_arp_mais(mais("ArpChord"), 9.0);
            for k in [48, 52, 55, 60, 64, 67, 71, 74, 77, 81] {
                s.note_on(k, 100);
            }
            let mut pico = 0.0f32;
            for _ in 0..20000 {
                pico = pico.max(s.render_frame()[0].abs());
            }
            assert!(pico > 0.01, "mudo");
            match jeito {
                0 => [48, 52, 55, 60, 64, 67, 71, 74, 77, 81].iter().for_each(|&k| s.note_off(k)),
                1 => s.all_notes_off(),
                2 => {
                    // os outros ritmos voltam a tocar nota curta: nada do desenho continua
                    s.set_arp_pattern(0);
                    assert!(s.arp_sons.is_empty());
                    s.all_notes_off();
                }
                _ => {
                    s.set_arp_hold(true);
                    s.set_arp_hold(false);
                    [48, 52, 55, 60, 64, 67, 71, 74, 77, 81].iter().for_each(|&k| s.note_off(k));
                }
            }
            for _ in 0..24000 {
                s.render_frame();
            }
            assert!(s.render_frame()[0].abs() < 1e-4 && s.voices.iter().all(|v| !v.gate), "jeito {jeito} prendeu nota");
        }
    }
}
