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

mod filtros;
pub use filtros::*;
mod arpejador;
pub use arpejador::*;
mod voz;
pub use voz::*;
mod ondas;
use ondas::*;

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
    /// teclas apertadas agora (bit = nota): a mesma nota repetida com o pedal no fundo conta uma vez só
    teclas: u128,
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
            teclas: 0,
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
            if self.realismo > 0.0 {
                for (k, x) in self.ext_lados.iter_mut().map(|x| &mut x[i]).enumerate() {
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
        if segura && self.teclas == 0 && !self.arp_mais.soma {
            self.held.clear();
        }
        self.teclas |= 1 << (note & 127);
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
        self.teclas &= !(1 << (note & 127));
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
    }

    pub fn all_notes_off(&mut self) {
        self.teclas = 0;
        self.held.clear();
        self.arp_note = None;
        self.arp_sons.clear();
        self.arp_espera.clear();
        self.arp_antes = None;
        self.arp_mudou = true;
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

#[cfg(test)]
mod tests;
