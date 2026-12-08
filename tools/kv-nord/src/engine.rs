//! Motor único do KV Stage: piano (arquivos Nord originais), órgão e synth do ND, cada seção com
//! a sua cadeia de efeitos (como no Nord Stage) e mais uma cadeia MASTER depois da soma.
//!
//! Parâmetros: uma tabela fixa (`PARAMS`), com o valor real de cada um (Hz, ms, dB...). A interface
//! pode mudar qualquer parâmetro a qualquer momento (`set_param`, sem trava, sem alocar); o áudio
//! aplica as mudanças no começo do bloco seguinte.

use crate::fm::{FmPatch, KvFm};
use crate::piano::KvPiano;
use crate::synth::{self as ksyn, KvSynth};
use crate::organ::{KvOrgan, OrganModel as OrganModel2, Scanner};
use crate::clav::KvClav;
use crate::ep::{EpModel, KvEp};
use std::sync::Mutex;
use crate::kvfx::{Amp, Color, KvFx, Mod1, Mod2, Reverb};
use nord_core::organ::{OrganLayer, OrganModel, RotarySpeed, ScannerMode};
use nord_core::synth::SynthLayer;
use nord_core::synth_types::{ArpMode, FilterModel, LfoDestination, LfoShape, SynthOscMode, VaWaveform, VibratoMode};
use std::path::Path;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Diagnóstico: contadores lidos por um fio separado que grava `diag.txt` uma vez por segundo.
pub mod diag {
    use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU64, Ordering};
    pub static RENDERS: AtomicU64 = AtomicU64::new(0);
    pub static FRAMES: AtomicU64 = AtomicU64::new(0);
    pub static NOTES_ON: AtomicU64 = AtomicU64::new(0);
    pub static NOTES_OFF: AtomicU64 = AtomicU64::new(0);
    pub static CCS: AtomicU64 = AtomicU64::new(0);
    pub static PEAK_IN: AtomicU32 = AtomicU32::new(0);
    pub static PEAK_OUT: AtomicU32 = AtomicU32::new(0);
    pub static PIANO_STATUS: AtomicI32 = AtomicI32::new(0);
    pub static SECTIONS: AtomicU32 = AtomicU32::new(0);
    pub static LAST_NOTE: AtomicU32 = AtomicU32::new(0);
    pub static ENGINES: AtomicU32 = AtomicU32::new(0);

    pub fn peak(a: &AtomicU32, v: f32) {
        let old = f32::from_bits(a.load(Ordering::Relaxed));
        if v > old {
            a.store(v.to_bits(), Ordering::Relaxed);
        }
    }

    pub fn start(path: std::path::PathBuf, sample_rate: f32) {
        static STARTED: std::sync::Once = std::sync::Once::new();
        STARTED.call_once(move || {
            std::thread::spawn(move || {
                let t0 = std::time::Instant::now();
                loop {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                    let pin = f32::from_bits(PEAK_IN.swap(0, Ordering::Relaxed));
                    let pout = f32::from_bits(PEAK_OUT.swap(0, Ordering::Relaxed));
                    let sec = SECTIONS.load(Ordering::Relaxed);
                    let txt = format!(
                        "KV Stage diagnostico ({:.0} s)\r\nmotores criados: {}\r\ntaxa: {} Hz\r\nblocos de audio recebidos: {}\r\namostras: {}\r\nnotas ligadas: {} (ultima {})\r\nnotas soltas: {}\r\ncontroles MIDI: {}\r\npico de entrada no ultimo segundo: {:.4}\r\npico de saida no ultimo segundo: {:.4}\r\npiano: {} (0 vazio, 1 abrindo, 2 pronto, -1 erro)\r\nsecoes ligadas: piano {} synth {} orgao {}\r\nsecoes dormindo: piano {} synth {} orgao {}\r\n",
                        t0.elapsed().as_secs_f32(),
                        ENGINES.load(Ordering::Relaxed),
                        sample_rate,
                        RENDERS.load(Ordering::Relaxed),
                        FRAMES.load(Ordering::Relaxed),
                        NOTES_ON.load(Ordering::Relaxed),
                        LAST_NOTE.load(Ordering::Relaxed),
                        NOTES_OFF.load(Ordering::Relaxed),
                        CCS.load(Ordering::Relaxed),
                        pin,
                        pout,
                        PIANO_STATUS.load(Ordering::Relaxed),
                        sec & 1, (sec >> 1) & 1, (sec >> 2) & 1,
                        (sec >> 3) & 1, (sec >> 4) & 1, (sec >> 5) & 1,
                    );
                    let _ = std::fs::write(&path, txt);
                }
            });
        });
    }
}

pub struct ParamInfo {
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub def: f32,
}

const fn p(name: &'static str, min: f32, max: f32, def: f32) -> ParamInfo {
    ParamInfo { name, min, max, def }
}

// ---- seções ----
pub const SEC_PIANO: usize = 0;
pub const SEC_SYNTH: usize = 1;
pub const SEC_ORGAN: usize = 2;
pub const FX_MASTER: usize = 3;

// ---- índices ----
pub const P_MASTER_GAIN: usize = 0;
/// on, gain, pan, octave para piano (1..4), synth (5..8), órgão (9..12)
pub const P_SEC_BASE: usize = 1;
pub const SEC_STRIDE: usize = 4;
pub const P_ORG_MODEL: usize = 13;
pub const P_ORG_DRAWBAR1: usize = 14; // ..22
pub const P_ORG_PERC_ON: usize = 23;
pub const P_ORG_PERC_THIRD: usize = 24;
pub const P_ORG_PERC_FAST: usize = 25;
pub const P_ORG_PERC_SOFT: usize = 26;
pub const P_ORG_VIB_ON: usize = 27;
pub const P_ORG_VIB_TYPE: usize = 28;
pub const P_ORG_ROT_ON: usize = 29;
pub const P_ORG_ROT_FAST: usize = 30;
pub const P_ORG_ROT_DRIVE: usize = 31;
pub const P_SYN_OSC_MODE: usize = 32;
pub const P_SYN_WAVE: usize = 33;
pub const P_SYN_WAVETABLE: usize = 34;
pub const P_SYN_OSC_CTRL: usize = 35;
pub const P_SYN_PITCH: usize = 36;
pub const P_SYN_OSC_ENV: usize = 37;
pub const P_SYN_FILTER_ON: usize = 38;
pub const P_SYN_FILTER_TYPE: usize = 39;
pub const P_SYN_CUTOFF: usize = 40;
pub const P_SYN_RES: usize = 41;
pub const P_SYN_FENV: usize = 42;
pub const P_SYN_ATTACK: usize = 43;
pub const P_SYN_DECAY: usize = 44;
pub const P_SYN_SUSTAIN: usize = 45;
pub const P_SYN_RELEASE: usize = 46;
pub const P_SYN_VOICE: usize = 47;
pub const P_SYN_GLIDE: usize = 48;
pub const P_SYN_UNISON: usize = 49;
pub const P_SYN_LFO_SHAPE: usize = 50;
pub const P_SYN_LFO_RATE: usize = 51;
pub const P_SYN_LFO_AMT: usize = 52;
pub const P_SYN_LFO_DEST: usize = 53;
pub const P_SYN_VIB_MODE: usize = 54;
pub const P_SYN_VIB_RATE: usize = 55;
pub const P_SYN_VIB_DEPTH: usize = 56;
pub const P_SYN_ARP_MODE: usize = 57;
pub const P_SYN_ARP_RANGE: usize = 58;
pub const P_SYN_ARP_RATE: usize = 59;
pub const P_SYN_ANALOG: usize = 60;
pub const P_SYN_WARMTH: usize = 61;
pub const P_ORG_CLICK: usize = 62;
pub const P_ORG_WARMTH: usize = 63;
pub const P_FM_PATCH: usize = 64;
pub const P_FM_BRIGHT: usize = 65;
pub const P_FM_GRAIN: usize = 66;
pub const P_FM_ALGO: usize = 67;
pub const P_PNO_TIMBRE: usize = 68;
pub const P_PNO_DYNCOMP: usize = 69;
pub const P_PNO_TOUCH: usize = 70;
pub const P_PNO_STRRES: usize = 71;
pub const P_PNO_SOFTREL: usize = 72;
pub const P_PNO_UNISON: usize = 73;
pub const P_PNO_PEDALNOISE: usize = 74;
pub const P_PNO_RESONANCE: usize = 75;
pub const P_PNO_MODEL: usize = 76;
/// 4 cadeias (piano, synth, órgão, master) a partir de 80, 30 parâmetros cada.
pub const P_FX_BASE: usize = 80;
pub const FX_STRIDE: usize = 30;
pub const FX_MOD1_ON: usize = 0;
pub const FX_MOD1_TYPE: usize = 1;
pub const FX_MOD1_RATE: usize = 2;
pub const FX_MOD1_AMT: usize = 3;
pub const FX_MOD2_ON: usize = 4;
pub const FX_MOD2_TYPE: usize = 5;
pub const FX_MOD2_RATE: usize = 6;
pub const FX_MOD2_AMT: usize = 7;
pub const FX_AMP_ON: usize = 8;
pub const FX_AMP_TYPE: usize = 9;
pub const FX_DRIVE: usize = 10;
pub const FX_BASS: usize = 11;
pub const FX_MID: usize = 12;
pub const FX_TREBLE: usize = 13;
pub const FX_COMP_ON: usize = 14;
pub const FX_COMP_AMT: usize = 15;
pub const FX_COMP_FAST: usize = 16;
pub const FX_DELAY_ON: usize = 17;
pub const FX_DELAY_TIME: usize = 18;
pub const FX_DELAY_FB: usize = 19;
pub const FX_DELAY_MIX: usize = 20;
pub const FX_DELAY_PP: usize = 21;
pub const FX_REV_ON: usize = 22;
pub const FX_REV_TYPE: usize = 23;
pub const FX_REV_MIX: usize = 24;
pub const FX_REV_COLOR: usize = 25;
pub const FX_MID_FREQ: usize = 26;
/// 0 = reverb algorítmico; 1.. = arquivo de IR (lista em kvnord\\irs.txt)
pub const FX_REV_IR: usize = 27;
/// Ajustes finos (páginas EDITAR) a partir de 200.
pub const P_EDIT_BASE: usize = P_FX_BASE + 4 * FX_STRIDE;
pub const EDIT_COUNT: usize = 40;
pub const NUM_PARAMS: usize = P_EDIT_BASE + EDIT_COUNT;
pub const E_PNO_RELEASE: usize = P_EDIT_BASE;
pub const E_PNO_REL_NOISE: usize = P_EDIT_BASE + 1;
pub const E_PNO_SUSTAIN: usize = P_EDIT_BASE + 2;
pub const E_PNO_WIDTH: usize = P_EDIT_BASE + 3;
pub const E_EP_HARD: usize = P_EDIT_BASE + 4;
pub const E_EP_BARK: usize = P_EDIT_BASE + 5;
pub const E_EP_PICKUP: usize = P_EDIT_BASE + 6;
pub const E_EP_BELL: usize = P_EDIT_BASE + 7;
pub const E_EP_SUSTAIN: usize = P_EDIT_BASE + 8;
pub const E_EP_BEAT: usize = P_EDIT_BASE + 9;
pub const E_EP_DAMPER: usize = P_EDIT_BASE + 10;
pub const E_EP_NOISE: usize = P_EDIT_BASE + 11;
pub const E_EP_BASS: usize = P_EDIT_BASE + 12;
pub const E_EP_TREBLE: usize = P_EDIT_BASE + 13;
pub const E_EP_VARIATION: usize = P_EDIT_BASE + 14;
pub const E_ORG_LEAK: usize = P_EDIT_BASE + 15;
pub const E_ORG_PERC_LEVEL: usize = P_EDIT_BASE + 16;
pub const E_ORG_PERC_DECAY: usize = P_EDIT_BASE + 17;
pub const E_LES_SLOW: usize = P_EDIT_BASE + 18;
pub const E_LES_FAST: usize = P_EDIT_BASE + 19;
pub const E_LES_ACCEL: usize = P_EDIT_BASE + 20;
pub const E_LES_BALANCE: usize = P_EDIT_BASE + 21;
pub const E_LES_MICS: usize = P_EDIT_BASE + 22;
pub const E_PNO_BOARD: usize = P_EDIT_BASE + 23;

const EDIT_PARAMS: [ParamInfo; 24] = [
    p("PianoRelease", 0.0, 1.0, 0.5),     // soltura: seco (0) .. longo (1)
    p("PianoReleaseNoise", 0.0, 1.0, 0.5), // som de soltar a tecla
    p("PianoSustain", 0.0, 1.0, 1.0),     // cauda com a tecla segura: curta (0) .. natural (1)
    p("PianoWidth", 0.0, 1.0, 1.0),       // abertura estéreo
    p("EpHardness", 0.0, 1.0, 0.5),
    p("EpBark", 0.0, 1.0, 0.5),
    p("EpPickup", 0.0, 1.0, 0.5),
    p("EpBell", 0.0, 1.0, 0.5),
    p("EpSustain", 0.0, 1.0, 0.5),
    p("EpBeat", 0.0, 1.0, 0.5),
    p("EpDamper", 0.0, 1.0, 0.5),
    p("EpNoise", 0.0, 1.0, 0.5),
    p("EpBass", -12.0, 12.0, 0.0),
    p("EpTreble", -12.0, 12.0, 0.0),
    p("EpVariation", 0.0, 1.0, 0.5),
    p("OrganLeak", 0.0, 1.0, 0.5),
    p("OrganPercLevel", 0.0, 1.0, 0.5),
    p("OrganPercDecay", 0.0, 1.0, 0.5),
    p("LeslieSlow", 0.3, 1.5, 0.83),
    p("LeslieFast", 4.0, 8.0, 6.7),
    p("LeslieAccel", 0.0, 1.0, 0.5),
    p("LeslieBalance", 0.0, 1.0, 0.5),
    p("LeslieMics", 0.0, 1.0, 0.5),
    p("PianoSoundboard", 0.0, 1.0, 0.3), // ressonância do tampo/caixa
];

const FX_PARAMS: [ParamInfo; FX_STRIDE] = [
    p("Mod1On", 0.0, 1.0, 0.0),
    p("Mod1Type", 0.0, 5.0, 0.0), // Trem, AutoPan, RingMod, Wah, AutoWah, Pump
    p("Mod1Rate", 0.05, 12.0, 4.0),
    p("Mod1Amount", 0.0, 1.0, 0.4),
    p("Mod2On", 0.0, 1.0, 0.0),
    p("Mod2Type", 0.0, 5.0, 0.0), // Chorus, Flanger, Phaser, Vibe, Spin, Ensemble
    p("Mod2Rate", 0.05, 12.0, 0.8),
    p("Mod2Amount", 0.0, 1.0, 0.35),
    p("AmpOn", 0.0, 1.0, 0.0),
    p("AmpType", 0.0, 5.0, 0.0), // Small, JC, Twin, ToRotary, LP, HP
    p("Drive", 0.0, 1.0, 0.0),
    p("Bass", -15.0, 15.0, 0.0),
    p("Mid", -15.0, 15.0, 0.0),
    p("Treble", -15.0, 15.0, 0.0),
    p("CompOn", 0.0, 1.0, 0.0),
    p("CompAmount", 0.0, 1.0, 0.5),
    p("CompFast", 0.0, 1.0, 0.0),
    p("DelayOn", 0.0, 1.0, 0.0),
    p("DelayTime", 10.0, 2000.0, 375.0),
    p("DelayFeedback", 0.0, 1.0, 0.35),
    p("DelayMix", 0.0, 1.0, 0.25),
    p("DelayPingPong", 0.0, 1.0, 0.0),
    p("ReverbOn", 0.0, 1.0, 0.0),
    p("ReverbType", 0.0, 5.0, 2.0), // Booth, Room, Stage, Spring, Hall, Cathedral
    p("ReverbMix", 0.0, 1.0, 0.2),
    p("ReverbColor", 0.0, 3.0, 0.0), // Normal, Bright, Dark, Chorale
    p("MidFreq", 200.0, 8000.0, 1000.0),
    p("ReverbIR", 0.0, 999.0, 0.0),
    p("Reserved28", 0.0, 1.0, 0.0),
    p("Reserved29", 0.0, 1.0, 0.0),
];

const MAIN_PARAMS: [ParamInfo; P_FX_BASE] = [
    p("MasterGain", 0.0, 1.5, 1.0),
    p("PianoOn", 0.0, 1.0, 1.0),
    p("PianoGain", 0.0, 1.5, 1.0),
    p("PianoPan", -1.0, 1.0, 0.0),
    p("PianoOctave", -2.0, 2.0, 0.0),
    p("SynthOn", 0.0, 1.0, 0.0),
    p("SynthGain", 0.0, 1.5, 1.0),
    p("SynthPan", -1.0, 1.0, 0.0),
    p("SynthOctave", -2.0, 2.0, 0.0),
    p("OrganOn", 0.0, 1.0, 0.0),
    p("OrganGain", 0.0, 1.5, 1.0),
    p("OrganPan", -1.0, 1.0, 0.0),
    p("OrganOctave", -2.0, 2.0, 0.0),
    p("OrganModel", 0.0, 4.0, 0.0), // B3, Vox, Farfisa, Pipe1, Pipe2
    p("Drawbar1", 0.0, 8.0, 8.0),
    p("Drawbar2", 0.0, 8.0, 8.0),
    p("Drawbar3", 0.0, 8.0, 8.0),
    p("Drawbar4", 0.0, 8.0, 0.0),
    p("Drawbar5", 0.0, 8.0, 0.0),
    p("Drawbar6", 0.0, 8.0, 0.0),
    p("Drawbar7", 0.0, 8.0, 0.0),
    p("Drawbar8", 0.0, 8.0, 0.0),
    p("Drawbar9", 0.0, 8.0, 0.0),
    p("PercOn", 0.0, 1.0, 0.0),
    p("PercThird", 0.0, 1.0, 0.0),
    p("PercFast", 0.0, 1.0, 1.0),
    p("PercSoft", 0.0, 1.0, 0.0),
    p("VibOn", 0.0, 1.0, 0.0),
    p("VibType", 0.0, 5.0, 5.0), // V1 V2 V3 C1 C2 C3
    p("RotaryOn", 0.0, 1.0, 1.0),
    p("RotaryFast", 0.0, 1.0, 0.0),
    p("RotaryDrive", 0.0, 1.0, 0.2),
    p("OscMode", 0.0, 7.0, 0.0), // Analog, Wavetable, FM 2 op, FM-X 8 op, Phase Dist, Aditivo, Granular, Físico
    p("Waveform", 0.0, 4.0, 0.0), // Saw, SuperSaw, Pulse, Triangle, Sine
    p("Wavetable", 0.0, 63.0, 0.0),
    p("OscCtrl", 0.0, 1.0, 0.0),
    p("Pitch", -24.0, 24.0, 0.0),
    p("OscEnvAmount", 0.0, 1.0, 0.0),
    p("FilterOn", 0.0, 1.0, 1.0),
    p("FilterType", 0.0, 4.0, 1.0), // LP12, LP24, Ladder, BP, HP
    p("Cutoff", 20.0, 20000.0, 20000.0),
    p("Resonance", 0.0, 1.0, 0.0),
    p("FilterEnv", 0.0, 1.0, 0.0),
    p("Attack", 0.0, 10.0, 0.0),
    p("Decay", 0.0, 45.0, 45.0),
    p("Sustain", 0.0, 1.0, 1.0),
    p("Release", 0.0, 10.0, 0.05),
    p("VoiceMode", 0.0, 2.0, 0.0), // Poly, Mono, Legato
    p("Glide", 0.0, 2.0, 0.0),
    p("Unison", 0.0, 3.0, 0.0),
    p("LfoShape", 0.0, 4.0, 0.0),
    p("LfoRate", 0.05, 20.0, 6.0),
    p("LfoAmount", 0.0, 1.0, 0.0),
    p("LfoDest", 0.0, 3.0, 3.0), // Cutoff, Pitch, OscCtrl, Off
    p("VibMode", 0.0, 5.0, 0.0),
    p("VibRate", 0.5, 10.0, 5.4),
    p("VibDepth", 0.0, 100.0, 15.0),
    p("ArpMode", 0.0, 6.0, 0.0), // Off, Up, Down, UpDown, Random, Poly, Gate
    p("ArpRange", 1.0, 4.0, 1.0),
    p("ArpRate", 30.0, 300.0, 120.0),
    p("Analog", 0.0, 1.0, 0.5),
    p("SynthWarmth", 0.0, 1.0, 0.3),
    p("OrganClick", 0.0, 1.0, 1.0),
    p("OrganWarmth", 0.0, 1.0, 0.3),
    p("FmPatch", 0.0, 1023.0, 0.0),
    p("FmBright", -24.0, 24.0, 0.0),
    p("FmGrain", 0.0, 1.0, 0.0),
    p("FmAlgorithm", 0.0, 40.0, 0.0),
    p("PianoTimbre", 0.0, 4.0, 1.0), // Soft, Mid, Bright, Dyno1, Dyno2
    p("PianoDynComp", 0.0, 3.0, 0.0),
    p("PianoTouch", 0.0, 2.0, 1.0), // Light, Medium, Heavy
    p("PianoStrRes", 0.0, 1.0, 1.0),
    p("PianoSoftRel", 0.0, 1.0, 0.0),
    p("PianoUnison", 0.0, 3.0, 0.0),
    p("PianoPedalNoise", 0.0, 1.0, 0.5),
    p("PianoResonance", 0.0, 1.0, 0.5),
    p("PianoModel", 0.0, 4.0, 0.0), // amostras, Rhodes Mk1, Rhodes Suitcase, Wurlitzer, Clavinet (modelados)
    p("Reserved77", 0.0, 1.0, 0.0),
    p("Reserved78", 0.0, 1.0, 0.0),
    p("Reserved79", 0.0, 1.0, 0.0),
];

const FX_PREFIX: [&str; 4] = ["Piano", "Synth", "Organ", "Master"];

/// Informação do parâmetro `i` (nome sem o prefixo da cadeia, prefixo separado).
pub fn param_info(i: usize) -> Option<(String, f32, f32, f32)> {
    if i < P_FX_BASE {
        let q = &MAIN_PARAMS[i];
        Some((q.name.to_string(), q.min, q.max, q.def))
    } else if i >= P_EDIT_BASE && i < NUM_PARAMS {
        let k = i - P_EDIT_BASE;
        match EDIT_PARAMS.get(k) {
            Some(q) => Some((q.name.to_string(), q.min, q.max, q.def)),
            None => Some((format!("Reserved{i}"), 0.0, 1.0, 0.0)),
        }
    } else if i < P_EDIT_BASE {
        let chain = (i - P_FX_BASE) / FX_STRIDE;
        let q = &FX_PARAMS[(i - P_FX_BASE) % FX_STRIDE];
        Some((format!("{}{}", FX_PREFIX[chain], q.name), q.min, q.max, q.def))
    } else {
        None
    }
}

/// Parâmetros compartilhados com a interface (sem trava).
pub struct Shared {
    values: Vec<AtomicU32>,
    dirty: Vec<AtomicU64>,
    /// vozes do FM: as do KV e depois as dos bancos .syx carregados
    pub fm_bank: Mutex<Vec<FmPatch>>,
}

impl Shared {
    fn new() -> Self {
        let values = (0..NUM_PARAMS)
            .map(|i| AtomicU32::new(param_info(i).unwrap().3.to_bits()))
            .collect();
        let dirty = (0..NUM_PARAMS.div_ceil(64)).map(|_| AtomicU64::new(u64::MAX)).collect();
        Self { values, dirty, fm_bank: Mutex::new(crate::fm::presets()) }
    }

    fn mark(&self, i: usize) {
        self.dirty[i / 64].fetch_or(1 << (i % 64), Ordering::Release);
    }

    /// Lê uma lista de arquivos .syx (um caminho por linha) e troca o banco do FM.
    /// Devolve os nomes (KV primeiro, depois os dos arquivos), um por linha.
    pub fn load_fm_list(&self, list: &str) -> String {
        let mut bank = crate::fm::presets();
        for line in list.lines() {
            let path = line.trim();
            if path.is_empty() {
                continue;
            }
            if let Ok(bytes) = std::fs::read(path) {
                if let Ok(v) = crate::fm::parse_syx(&bytes) {
                    bank.extend(v);
                }
            }
        }
        bank.truncate(1024);
        let names: Vec<String> = bank.iter().map(|p| p.name()).collect();
        if let Ok(mut g) = self.fm_bank.lock() {
            *g = bank;
        }
        self.mark(P_FM_PATCH);
        names.join("\n")
    }

    pub fn set(&self, i: usize, v: f32) {
        if let Some((_, min, max, _)) = param_info(i) {
            let v = if v.is_finite() { v.clamp(min, max) } else { return };
            self.values[i].store(v.to_bits(), Ordering::Relaxed);
            self.dirty[i / 64].fetch_or(1 << (i % 64), Ordering::Release);
        }
    }

    pub fn get(&self, i: usize) -> f32 {
        self.values.get(i).map_or(0.0, |a| f32::from_bits(a.load(Ordering::Relaxed)))
    }
}

/// Ganho para que as seções soem com volume parecido (medido nos testes: `level_match`).
const PIANO_TRIM: f32 = 1.0;
const SYNTH_TRIM: f32 = 0.7;
const ORGAN_TRIM: f32 = 1.0;
/// Abaixo disso por `QUIET_SECONDS` a seção (sem teclas) deixa de ser calculada.
const QUIET_LEVEL: f32 = 1e-5;
const QUIET_SECONDS: f32 = 0.6;

struct Section {
    on: bool,
    gain: f32,
    pan: f32,
    octave: i32,
    smooth: f32,
    /// Notas tocadas (com a oitava aplicada) por tecla, para soltar a nota certa.
    held: [i16; 128],
    keys_down: usize,
    quiet_frames: usize,
    sleeping: bool,
}

impl Section {
    fn new() -> Self {
        Self {
            on: false,
            gain: 1.0,
            pan: 0.0,
            octave: 0,
            smooth: 0.0,
            held: [-1; 128],
            keys_down: 0,
            quiet_frames: 0,
            sleeping: true,
        }
    }

    fn gains(&self) -> (f32, f32) {
        let a = (self.pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        (a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2)
    }
}

/// Saturação suave ("calor"): quase nada em volume baixo, arredonda os picos.
#[inline]
fn warm(x: f32, amount: f32) -> f32 {
    if amount <= 0.0 {
        return x;
    }
    let g = 1.0 + 2.5 * amount;
    let y = (x * g).tanh() / g;
    x + (y - x) * amount
}

pub struct KvEngine {
    pub shared: std::sync::Arc<Shared>,
    sample_rate: f32,
    piano: KvPiano,
    ep: Box<KvEp>,
    clav: Box<KvClav>,
    /// 0 = amostras (Nord/SFZ); 1.. = piano elétrico modelado
    piano_model: u8,
    organ: Box<OrganLayer>,
    b3: Box<KvOrgan>,
    /// modelo 0 (B3) usa o órgão próprio do KV
    b3_mode: bool,
    synth: Box<SynthLayer>,
    va: Box<KvSynth>,
    /// modo ANALOG usa o sintetizador próprio do KV
    va_mode: bool,
    fm: Box<KvFm>,
    fm_mode: bool,
    fx: [Box<KvFx>; 4],
    sec: [Section; 3],
    master_gain: f32,
    master_smooth: f32,
    synth_warmth: f32,
    organ_warmth: f32,
    pedal: bool,
    synth_pedal_held: [bool; 128],
    bpm: f32,
    buf: [Vec<f32>; 2],
}

impl KvEngine {
    pub fn new(sample_rate: f32) -> Self {
        let mut organ = Box::new(OrganLayer::new(sample_rate));
        organ.percussion_enabled = false;
        let mut synth = Box::new(SynthLayer::new(sample_rate));
        synth.analog_drift = 0.5;
        let fx = [0, 1, 2, 3].map(|_| Box::new(KvFx::new(sample_rate)));
        let mut e = Self {
            shared: std::sync::Arc::new(Shared::new()),
            sample_rate,
            piano: KvPiano::new(sample_rate),
            ep: Box::new(KvEp::new(sample_rate)),
            clav: Box::new(KvClav::new(sample_rate)),
            piano_model: 0,
            organ,
            b3: Box::new(KvOrgan::new(sample_rate)),
            b3_mode: true,
            synth,
            va: Box::new(KvSynth::new(sample_rate)),
            va_mode: true,
            fm: Box::new(KvFm::new(sample_rate)),
            fm_mode: false,
            fx,
            sec: [Section::new(), Section::new(), Section::new()],
            master_gain: 1.0,
            master_smooth: 1.0,
            synth_warmth: 0.0,
            organ_warmth: 0.0,
            pedal: false,
            synth_pedal_held: [false; 128],
            bpm: 120.0,
            buf: [vec![0.0; 4096], vec![0.0; 4096]],
        };
        e.apply_params();
        e
    }

    pub fn load_piano(&self, path: &Path) {
        self.piano.load(path);
    }

    pub fn piano_status(&self) -> i32 {
        self.piano.status()
    }

    pub fn set_param(&self, i: usize, v: f32) {
        self.shared.set(i, v);
    }

    pub fn set_bpm(&mut self, bpm: f32) {
        if bpm.is_finite() && bpm > 10.0 {
            self.bpm = bpm;
        }
    }

    fn apply_params(&mut self) {
        let mut any = false;
        for w in 0..self.shared.dirty.len() {
            let mut bits = self.shared.dirty[w].swap(0, Ordering::Acquire);
            while bits != 0 {
                let b = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let i = w * 64 + b;
                if i < NUM_PARAMS {
                    self.apply(i, self.shared.get(i));
                    any = true;
                }
            }
        }
        let _ = any;
    }

    fn apply(&mut self, i: usize, v: f32) {
        let on = v >= 0.5;
        let idx = v.round() as i32;
        match i {
            P_MASTER_GAIN => self.master_gain = v,
            x if (P_SEC_BASE..P_SEC_BASE + 3 * SEC_STRIDE).contains(&x) => {
                let s = (x - P_SEC_BASE) / SEC_STRIDE;
                match (x - P_SEC_BASE) % SEC_STRIDE {
                    0 => {
                        if self.sec[s].on && !on {
                            self.all_notes_off(s);
                        }
                        self.sec[s].on = on;
                        if on {
                            self.sec[s].sleeping = false;
                            self.sec[s].quiet_frames = 0;
                        }
                    }
                    1 => self.sec[s].gain = v,
                    2 => self.sec[s].pan = v,
                    _ => self.sec[s].octave = idx,
                }
            }
            P_ORG_MODEL => {
                // todos os modelos agora são do órgão próprio do KV
                let m = match idx {
                    1 => OrganModel2::Vox,
                    2 => OrganModel2::Farfisa,
                    3 => OrganModel2::Pipe1,
                    4 => OrganModel2::Pipe2,
                    _ => OrganModel2::B3,
                };
                if m != self.b3.model {
                    self.b3.all_off();
                }
                self.b3.model = m;
                self.b3_mode = true;
                self.organ.model = match idx {
                    1 => OrganModel::Vox,
                    2 => OrganModel::Farfisa,
                    3 => OrganModel::Pipe1,
                    4 => OrganModel::Pipe2,
                    _ => OrganModel::B3,
                }
            }
            x if (P_ORG_DRAWBAR1..P_ORG_DRAWBAR1 + 9).contains(&x) => {
                let d = idx.clamp(0, 8) as u8;
                self.organ.drawbars[x - P_ORG_DRAWBAR1] = d;
                self.organ.live_drawbars[x - P_ORG_DRAWBAR1] = d;
                self.b3.drawbars[x - P_ORG_DRAWBAR1] = v.clamp(0.0, 8.0);
            }
            P_ORG_PERC_ON => {
                self.organ.percussion_enabled = on;
                self.b3.percussion = on;
            }
            P_ORG_PERC_THIRD => {
                self.organ.percussion_third_harmonic = on;
                self.b3.perc_third = on;
            }
            P_ORG_PERC_FAST => {
                self.organ.percussion_fast_decay = on;
                self.b3.perc_fast = on;
            }
            P_ORG_PERC_SOFT => {
                self.organ.percussion_soft = on;
                self.b3.perc_soft = on;
            }
            P_ORG_VIB_ON | P_ORG_VIB_TYPE => {
                let on = self.shared.get(P_ORG_VIB_ON) >= 0.5;
                let t = self.shared.get(P_ORG_VIB_TYPE).round() as i32;
                self.organ.scanner_mode = if !on {
                    ScannerMode::Off
                } else {
                    match t {
                        0 => ScannerMode::V1,
                        1 => ScannerMode::V2,
                        2 => ScannerMode::V3,
                        3 => ScannerMode::C1,
                        4 => ScannerMode::C2,
                        _ => ScannerMode::C3,
                    }
                };
                self.b3.scanner = if !on {
                    Scanner::Off
                } else {
                    match t {
                        0 => Scanner::V1,
                        1 => Scanner::V2,
                        2 => Scanner::V3,
                        3 => Scanner::C1,
                        4 => Scanner::C2,
                        _ => Scanner::C3,
                    }
                };
            }
            P_ORG_ROT_ON => {
                self.organ.rotary_enabled = on;
                self.b3.rotary = on;
            }
            P_ORG_ROT_FAST => {
                self.organ.rotary_speed = if on { RotarySpeed::Fast } else { RotarySpeed::Slow };
                self.b3.rotary_fast = on;
            }
            P_ORG_ROT_DRIVE => {
                self.organ.rotary_drive = v;
                self.b3.drive = v;
            }
            P_ORG_CLICK => {
                self.organ.key_click_enabled = v > 0.01;
                self.organ.globals.click_scale = v;
                self.b3.click = v;
            }
            P_ORG_WARMTH => self.organ_warmth = v,
            P_SYN_OSC_MODE => {
                let fm = idx == 3;
                if fm != self.fm_mode {
                    // troca de motor: as notas do outro terminam
                    self.all_notes_off(SEC_SYNTH);
                    self.fm.all_notes_off();
                    self.fm_mode = fm;
                }
                // todos os motores do synth agora são próprios (o 3 é o FM-X de 8 operadores)
                let eng = match idx {
                    1 => ksyn::Engine::Wavetable,
                    2 => ksyn::Engine::Fm,
                    4 => ksyn::Engine::PhaseDist,
                    5 => ksyn::Engine::Additive,
                    6 => ksyn::Engine::Granular,
                    7 => ksyn::Engine::Physical,
                    _ => ksyn::Engine::Analog,
                };
                if eng != self.va.engine {
                    self.va.all_notes_off();
                }
                self.va.engine = eng;
                self.va_mode = true;
                self.synth.osc_mode = match idx {
                    1 => SynthOscMode::Wavetable,
                    2 => SynthOscMode::Fm,
                    _ => SynthOscMode::Analog,
                }
            }
            P_SYN_WAVE => {
                self.synth.waveform = match idx {
                    1 => VaWaveform::SuperSaw,
                    2 => VaWaveform::Pulse,
                    3 => VaWaveform::Triangle,
                    4 => VaWaveform::Sine,
                    _ => VaWaveform::Saw,
                };
                self.va.wave = match idx {
                    1 => ksyn::Wave::SuperSaw,
                    2 => ksyn::Wave::Pulse,
                    3 => ksyn::Wave::Triangle,
                    4 => ksyn::Wave::Sine,
                    _ => ksyn::Wave::Saw,
                };
            }
            P_SYN_WAVETABLE => {
                self.synth.wavetable_index = idx.clamp(0, 63) as u8;
                self.va.table = idx.clamp(0, 63) as usize;
            }
            P_SYN_OSC_CTRL => {
                // um botão, quatro funções, como o OSC CTRL do Nord
                self.synth.pulse_width = 0.5 - 0.45 * v;
                self.synth.supersaw_detune = v;
                self.synth.wavetable_position = v;
                self.synth.fm_amount = v;
                self.va.osc_ctrl = v;
            }
            P_SYN_PITCH => {
                self.synth.pitch_cents = v * 100.0;
                self.va.pitch_semis = v;
            }
            P_SYN_OSC_ENV => {
                self.synth.osc_env_amount = v;
                self.va.osc_env = v;
            }
            P_SYN_FILTER_ON => {
                self.synth.filter_on = on;
                self.va.filter_on = on;
            }
            P_SYN_FILTER_TYPE => {
                self.synth.filter_model = match idx {
                    0 => FilterModel::Lp12,
                    2 => FilterModel::Ladder24,
                    3 => FilterModel::BandPass,
                    4 => FilterModel::HighPass,
                    _ => FilterModel::Lp24,
                };
                self.va.filter = match idx {
                    0 => ksyn::Filter::Lp12,
                    2 => ksyn::Filter::Ladder,
                    3 => ksyn::Filter::BandPass,
                    4 => ksyn::Filter::HighPass,
                    _ => ksyn::Filter::Lp24,
                };
            }
            P_SYN_CUTOFF => {
                self.synth.cutoff_hz = v;
                self.va.cutoff = v;
            }
            P_SYN_RES => {
                self.synth.resonance = v;
                self.va.resonance = v;
            }
            P_SYN_FENV => {
                self.synth.filter_env_amount = v;
                self.va.filter_env = v;
            }
            P_SYN_ATTACK => {
                self.synth.attack_sec = v;
                self.va.attack = v;
            }
            P_SYN_DECAY => {
                self.synth.decay_sec = v;
                self.va.decay = v;
            }
            P_SYN_SUSTAIN => {
                self.synth.sustain_level = v;
                self.va.sustain = v;
            }
            P_SYN_RELEASE => {
                self.synth.release_sec = v;
                self.va.release = v;
            }
            P_SYN_VOICE => {
                self.synth.mono = idx >= 1;
                self.synth.legato = idx >= 2;
                self.va.mono = idx >= 1;
                self.va.legato = idx >= 2;
            }
            P_SYN_GLIDE => {
                self.synth.glide_sec = v;
                self.va.glide = v;
            }
            P_SYN_UNISON => {
                self.synth.unison = idx.clamp(0, 3) as u8;
                self.va.unison = idx.clamp(0, 3) as u8;
            }
            P_SYN_LFO_SHAPE => {
                self.synth.lfo_shape = match idx {
                    1 => LfoShape::Saw,
                    2 => LfoShape::Square,
                    3 => LfoShape::SampleAndHold,
                    4 => LfoShape::SawDown,
                    _ => LfoShape::Triangle,
                };
                self.va.lfo_shape = match idx {
                    1 => ksyn::LfoShape::SawUp,
                    2 => ksyn::LfoShape::Square,
                    3 => ksyn::LfoShape::SampleHold,
                    4 => ksyn::LfoShape::SawDown,
                    _ => ksyn::LfoShape::Triangle,
                };
            }
            P_SYN_LFO_RATE => {
                self.synth.lfo_rate_hz = v;
                self.va.lfo_rate = v;
            }
            P_SYN_LFO_AMT => {
                self.synth.lfo_amount = v;
                self.va.lfo_amount = v;
            }
            P_SYN_LFO_DEST => {
                self.synth.lfo_dest = match idx {
                    0 => LfoDestination::FilterCutoff,
                    1 => LfoDestination::OscPitch,
                    2 => LfoDestination::OscCtrl,
                    _ => LfoDestination::Off,
                };
                self.va.lfo_dest = match idx {
                    0 => ksyn::LfoDest::Cutoff,
                    1 => ksyn::LfoDest::Pitch,
                    2 => ksyn::LfoDest::OscCtrl,
                    _ => ksyn::LfoDest::Off,
                };
            }
            P_SYN_VIB_MODE => {
                self.synth.vibrato_mode = match idx {
                    1 => VibratoMode::On,
                    2 => VibratoMode::Delay,
                    3 => VibratoMode::Wheel,
                    4 => VibratoMode::Aftertouch,
                    5 => VibratoMode::Pedal,
                    _ => VibratoMode::Off,
                };
                self.va.vibrato = match idx {
                    1 => ksyn::Vibrato::On,
                    2 => ksyn::Vibrato::Delay,
                    3..=5 => ksyn::Vibrato::Ctrl,
                    _ => ksyn::Vibrato::Off,
                };
            }
            P_SYN_VIB_RATE => {
                self.synth.vibrato_rate_hz = v;
                self.va.vib_rate = v;
            }
            P_SYN_VIB_DEPTH => {
                self.synth.vibrato_depth_cents = v;
                self.va.vib_depth = v;
            }
            P_SYN_ARP_MODE => {
                self.synth.arp_mode = match idx {
                    1 => ArpMode::Up,
                    2 => ArpMode::Down,
                    3 => ArpMode::UpDown,
                    4 => ArpMode::Random,
                    5 => ArpMode::Poly,
                    6 => ArpMode::Gate,
                    _ => ArpMode::Off,
                };
                let a = match idx {
                    1 => ksyn::Arp::Up,
                    2 => ksyn::Arp::Down,
                    3 => ksyn::Arp::UpDown,
                    4 => ksyn::Arp::Random,
                    5 => ksyn::Arp::Poly,
                    6 => ksyn::Arp::Gate,
                    _ => ksyn::Arp::Off,
                };
                if a != self.va.arp {
                    self.va.all_notes_off();
                }
                self.va.arp = a;
            }
            P_SYN_ARP_RANGE => {
                self.synth.arp_octave_range = idx.clamp(1, 4) as u8;
                self.va.arp_range = idx.clamp(1, 4) as u8;
            }
            P_SYN_ARP_RATE => {
                self.synth.arp_rate_bpm = v;
                self.va.arp_bpm = v;
            }
            P_SYN_ANALOG => {
                self.synth.analog_drift = v;
                self.va.analog = v;
            }
            P_PNO_TIMBRE => {
                self.piano.set_timbre(idx.clamp(0, 4) as u8);
                self.apply_ep_voicing();
            }
            P_PNO_MODEL => {
                self.piano_model = idx.clamp(0, 4) as u8;
                self.ep.set_model(match self.piano_model {
                    2 => EpModel::RhodesSuitcase,
                    3 => EpModel::Wurlitzer,
                    _ => EpModel::RhodesMk1,
                });
                self.apply_ep_voicing();
            }
            P_PNO_DYNCOMP => self.piano.dyn_comp = idx.clamp(0, 3) as u8,
            P_PNO_TOUCH => self.piano.touch = idx.clamp(0, 2) as u8,
            P_PNO_STRRES => self.piano.str_res = on,
            P_PNO_SOFTREL => self.piano.soft_release = on,
            P_PNO_UNISON => self.piano.set_unison(idx.clamp(0, 3) as u8),
            P_PNO_PEDALNOISE => self.piano.pedal_noise = v,
            P_PNO_RESONANCE => self.piano.resonance = v,
            P_FM_PATCH => match self.shared.fm_bank.try_lock() {
                Ok(g) => {
                    if let Some(p) = g.get(idx.max(0) as usize).or_else(|| g.first()) {
                        self.fm.set_patch(*p);
                    }
                }
                Err(_) => self.shared.mark(P_FM_PATCH), // tenta no próximo bloco
            },
            P_FM_BRIGHT => self.fm.brightness = v,
            P_FM_GRAIN => self.fm.grain = v,
            P_FM_ALGO => {
                self.fm.algo_override = idx.clamp(0, 40) as u8;
                self.fm.update_algo();
            }
            P_SYN_WARMTH => self.synth_warmth = v,
            E_PNO_RELEASE => self.piano.release = v,
            E_PNO_REL_NOISE => self.piano.release_noise = v,
            E_PNO_SUSTAIN => self.piano.sustain = v,
            E_PNO_WIDTH => self.piano.width = v,
            E_PNO_BOARD => self.piano.soundboard = v,
            E_EP_HARD | E_EP_BARK => self.apply_ep_voicing(),
            E_EP_PICKUP => self.ep.pickup = v,
            E_EP_BELL => self.ep.bell = v,
            E_EP_SUSTAIN => {
                self.ep.sustain = v;
                self.clav.sustain = v;
            }
            E_EP_BEAT => self.ep.beat = v,
            E_EP_DAMPER => {
                self.ep.damper = v;
                self.clav.damper = v;
            }
            E_EP_NOISE => {
                self.ep.noise_level = v;
                self.clav.noise_level = v;
            }
            E_EP_BASS | E_EP_TREBLE => self.ep.set_eq(self.shared.get(E_EP_BASS), self.shared.get(E_EP_TREBLE)),
            E_EP_VARIATION => self.ep.variation = v,
            E_ORG_LEAK => self.b3.leak = v,
            E_ORG_PERC_LEVEL => self.b3.perc_level = v,
            E_ORG_PERC_DECAY => self.b3.perc_decay = v,
            E_LES_SLOW => self.b3.leslie_slow = v,
            E_LES_FAST => self.b3.leslie_fast = v,
            E_LES_ACCEL => self.b3.leslie_accel = v,
            E_LES_BALANCE => self.b3.leslie_balance = v,
            E_LES_MICS => self.b3.leslie_mics = v,
            x if (P_FX_BASE..P_EDIT_BASE).contains(&x) => {
                let c = (x - P_FX_BASE) / FX_STRIDE;
                self.apply_fx(c, (x - P_FX_BASE) % FX_STRIDE);
            }
            _ => {}
        }
    }

    fn fxp(&self, chain: usize, k: usize) -> f32 {
        self.shared.get(P_FX_BASE + chain * FX_STRIDE + k)
    }

    fn apply_fx(&mut self, c: usize, k: usize) {
        let g = |k: usize| self.fxp(c, k);
        let on = |k: usize| g(k) >= 0.5;
        let t = |k: usize| g(k).round() as i32;
        let (m1on, m1t, m2on, m2t, ampon, ampt) = (on(FX_MOD1_ON), t(FX_MOD1_TYPE), on(FX_MOD2_ON), t(FX_MOD2_TYPE), on(FX_AMP_ON), t(FX_AMP_TYPE));
        let (revon, revt, revc, ir) = (on(FX_REV_ON), t(FX_REV_TYPE), t(FX_REV_COLOR), g(FX_REV_IR).round().max(0.0) as usize);
        let v = g(k);
        let (drive, bass, mid, treble, midf) = (g(FX_DRIVE), g(FX_BASS), g(FX_MID), g(FX_TREBLE), g(FX_MID_FREQ));
        let f = &mut self.fx[c];
        match k {
            FX_MOD1_ON | FX_MOD1_TYPE => {
                f.mod1 = if !m1on {
                    Mod1::Off
                } else {
                    match m1t {
                        1 => Mod1::AutoPan,
                        2 => Mod1::RingMod,
                        3 => Mod1::Wah,
                        4 => Mod1::AutoWah,
                        5 => Mod1::Pump,
                        _ => Mod1::Tremolo,
                    }
                }
            }
            FX_MOD1_RATE => f.mod1_rate = v,
            FX_MOD1_AMT => f.mod1_amount = v,
            FX_MOD2_ON | FX_MOD2_TYPE => {
                f.mod2 = if !m2on {
                    Mod2::Off
                } else {
                    match m2t {
                        1 => Mod2::Flanger,
                        2 => Mod2::Phaser,
                        3 => Mod2::Vibe,
                        4 => Mod2::Spin,
                        5 => Mod2::Ensemble,
                        _ => Mod2::Chorus,
                    }
                }
            }
            FX_MOD2_RATE => f.mod2_rate = v,
            FX_MOD2_AMT => f.mod2_amount = v,
            FX_AMP_ON | FX_AMP_TYPE | FX_DRIVE | FX_BASS | FX_MID | FX_TREBLE | FX_MID_FREQ => {
                f.amp = if !ampon {
                    Amp::Off
                } else {
                    match ampt {
                        1 => Amp::Jc,
                        2 => Amp::Twin,
                        3 => Amp::Rotary,
                        4 => Amp::LowPass,
                        5 => Amp::HighPass,
                        _ => Amp::Small,
                    }
                };
                f.drive = drive;
                f.bass = bass;
                f.mid = mid;
                f.treble = treble;
                f.mid_freq = midf;
                f.amp_changed();
            }
            FX_COMP_ON => f.comp_on = v >= 0.5,
            FX_COMP_AMT => f.comp_amount = v,
            FX_COMP_FAST => f.comp_fast = v >= 0.5,
            FX_DELAY_ON => f.delay_on = v >= 0.5,
            FX_DELAY_TIME => f.delay_ms = v,
            FX_DELAY_FB => f.delay_fb = v,
            FX_DELAY_MIX => f.delay_mix = v,
            FX_DELAY_PP => f.delay_pp = v >= 0.5,
            FX_REV_ON | FX_REV_TYPE | FX_REV_COLOR | FX_REV_IR => {
                f.reverb = if !revon {
                    Reverb::Off
                } else {
                    match revt {
                        0 => Reverb::Booth,
                        1 => Reverb::Room,
                        3 => Reverb::Spring,
                        4 => Reverb::Hall,
                        5 => Reverb::Cathedral,
                        _ => Reverb::Stage,
                    }
                };
                f.color = match revc {
                    1 => Color::Bright,
                    2 => Color::Dark,
                    3 => Color::Chorale,
                    _ => Color::Normal,
                };
                f.set_ir(ir);
                f.reverb_changed();
            }
            FX_REV_MIX => f.reverb_mix = v,
            _ => {}
        }
    }

    fn all_notes_off(&mut self, s: usize) {
        for k in 0..128 {
            let n = self.sec[s].held[k];
            if n >= 0 {
                self.section_note_off(s, n as u8);
                self.sec[s].held[k] = -1;
            }
        }
        self.sec[s].keys_down = 0;
    }

    /// TIMBRE no piano elétrico: dureza do martelo e o quanto o captador "rosna".
    fn apply_ep_voicing(&mut self) {
        // TIMBRE desloca os ajustes finos (EDITAR) da dureza do martelo e do rosnado
        let t = self.shared.get(P_PNO_TIMBRE).round() as i32;
        let (dh, db) = match t {
            0 => (-0.35, -0.2),
            2 => (0.35, 0.05),
            3 => (0.1, 0.35),
            4 => (0.3, 0.5),
            _ => (0.0, 0.0),
        };
        self.ep.hardness = (self.shared.get(E_EP_HARD) + dh).clamp(0.0, 1.0);
        self.ep.bark = (self.shared.get(E_EP_BARK) + db).clamp(0.0, 1.0);
        // Clavinet: TIMBRE escolhe os captadores (SOFT braço, MID os dois, BRIGHT cavalete,
        // DYNO fora de fase); MARTELO = brilho da ponta, ROSNADO = saturação
        self.clav.pickup = match t {
            0 => 0,
            2 => 1,
            3 | 4 => 3,
            _ => 2,
        };
        self.clav.brightness = (self.shared.get(E_EP_HARD) + if t == 4 { 0.3 } else { 0.0 }).clamp(0.0, 1.0);
        self.clav.drive = self.shared.get(E_EP_BARK) * 0.6;
    }

    fn section_note_off(&mut self, s: usize, n: u8) {
        match s {
            SEC_PIANO => {
                self.piano.note_off(n);
                self.ep.note_off(n);
                self.clav.note_off(n);
            }
            SEC_SYNTH if self.fm_mode => self.fm.note_off(n),
            SEC_SYNTH => {
                if self.pedal {
                    self.synth_pedal_held[n as usize] = true;
                } else {
                    self.synth.note_off(n);
                    self.va.note_off(n);
                }
            }
            _ => {
                self.organ.note_off(n);
                self.b3.note_off(n);
            }
        }
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) {
        diag::NOTES_ON.fetch_add(1, Ordering::Relaxed);
        diag::LAST_NOTE.store(key as u32, Ordering::Relaxed);
        if velocity == 0 {
            return self.note_off(key);
        }
        self.apply_params();
        for s in 0..3 {
            if !self.sec[s].on {
                continue;
            }
            let n = key as i32 + 12 * self.sec[s].octave;
            if !(0..=127).contains(&n) {
                continue;
            }
            let n = n as u8;
            let k = key as usize & 127;
            if self.sec[s].held[k] >= 0 {
                let old = self.sec[s].held[k] as u8;
                self.section_note_off(s, old);
            } else {
                self.sec[s].keys_down += 1;
            }
            self.sec[s].held[k] = n as i16;
            self.sec[s].sleeping = false;
            self.sec[s].quiet_frames = 0;
            match s {
                SEC_PIANO if self.piano_model == 4 => self.clav.note_on(n, velocity),
                SEC_PIANO if self.piano_model > 0 => self.ep.note_on(n, velocity),
                SEC_PIANO => self.piano.note_on(n, velocity),
                SEC_SYNTH if self.fm_mode => self.fm.note_on(n, velocity),
                SEC_SYNTH => {
                    self.synth_pedal_held[n as usize] = false;
                    if self.va_mode {
                        self.va.note_on(n, velocity)
                    } else {
                        self.synth.note_on(n, velocity)
                    }
                }
                _ if self.b3_mode => self.b3.note_on(n),
                _ => self.organ.note_on(n),
            }
        }
    }

    pub fn note_off(&mut self, key: u8) {
        diag::NOTES_OFF.fetch_add(1, Ordering::Relaxed);
        let k = key as usize & 127;
        for s in 0..3 {
            let n = self.sec[s].held[k];
            if n >= 0 {
                self.sec[s].held[k] = -1;
                self.sec[s].keys_down = self.sec[s].keys_down.saturating_sub(1);
                self.section_note_off(s, n as u8);
            }
        }
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        diag::CCS.fetch_add(1, Ordering::Relaxed);
        match number {
            64 => {
                let down = value >= 64;
                self.pedal = down;
                if !down {
                    for n in 0..128 {
                        if self.synth_pedal_held[n] {
                            self.synth_pedal_held[n] = false;
                            self.synth.note_off(n as u8);
                            self.va.note_off(n as u8);
                        }
                    }
                }
                self.piano.controller(number, value);
                self.ep.controller(number, value);
                self.clav.controller(number, value);
                self.fm.set_sustain(down);
            }
            1 => {
                self.synth.vibrato_ctrl = value as f32 / 127.0;
                self.va.vibrato_ctrl = value as f32 / 127.0;
                self.fm.mod_wheel = value as f32 / 127.0;
            }
            120 | 123 => {
                for s in 0..3 {
                    self.all_notes_off(s);
                }
            }
            _ => {
                self.piano.controller(number, value);
                self.ep.controller(number, value);
                self.clav.controller(number, value);
            }
        }
    }

    /// `value` de -1 a 1 (ponta a ponta); 2 semitons, como no Nord.
    pub fn pitch_bend(&mut self, value: f32) {
        let c = value.clamp(-1.0, 1.0) * 200.0;
        self.synth.bend_cents = c;
        self.va.bend_cents = c;
        self.fm.bend_semis = c / 100.0;
        self.organ.set_bend_cents(c);
        self.b3.set_bend_cents(c);
    }

    /// Soma tudo em `left`/`right` (não apaga o que já havia).
    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.apply_params();
        let n = left.len().min(right.len());
        diag::RENDERS.fetch_add(1, Ordering::Relaxed);
        diag::FRAMES.fetch_add(n as u64, Ordering::Relaxed);
        diag::peak(&diag::PEAK_IN, left[..n].iter().fold(0.0f32, |a, x| a.max(x.abs())));
        let mut done = 0;
        while done < n {
            let m = (n - done).min(self.buf[0].len());
            self.render_block(&mut left[done..done + m], &mut right[done..done + m]);
            done += m;
        }
        diag::peak(&diag::PEAK_OUT, left[..n].iter().chain(&right[..n]).fold(0.0f32, |a, x| a.max(x.abs())));
        diag::PIANO_STATUS.store(self.piano.status(), Ordering::Relaxed);
        let mut bits = 0u32;
        for i in 0..3 {
            bits |= (self.sec[i].on as u32) << i;
            bits |= (self.sec[i].sleeping as u32) << (3 + i);
        }
        diag::SECTIONS.store(bits, Ordering::Relaxed);
    }

    fn render_block(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = out_l.len();
        let quiet_limit = (self.sample_rate * QUIET_SECONDS) as usize;
        let k_smooth = 1.0 - (-1.0 / (0.01 * self.sample_rate)).exp();
        let [bl, br] = &mut self.buf;
        // ---- piano ----
        {
            let s = &self.sec[SEC_PIANO];
            let target = if s.on { s.gain * PIANO_TRIM } else { 0.0 };
            bl[..n].fill(0.0);
            br[..n].fill(0.0);
            self.piano.render_add(&mut bl[..n], &mut br[..n]);
            self.ep.render_add(&mut bl[..n], &mut br[..n]);
            self.clav.render_add(&mut bl[..n], &mut br[..n]);
            let (gl, gr) = s.gains();
            let mut sm = s.smooth;
            for i in 0..n {
                sm += (target - sm) * k_smooth;
                bl[i] *= sm * gl;
                br[i] *= sm * gr;
            }
            self.fx[SEC_PIANO].process_block(&mut bl[..n], &mut br[..n], self.bpm);
            for i in 0..n {
                out_l[i] += bl[i];
                out_r[i] += br[i];
            }
            self.sec[SEC_PIANO].smooth = sm;
        }
        // ---- synth e órgão: deixam de ser calculados quando ficam em silêncio sem teclas ----
        for s in [SEC_SYNTH, SEC_ORGAN] {
            let sec = &self.sec[s];
            let target = if sec.on { sec.gain } else { 0.0 };
            let skip = sec.sleeping;
            let (gl, gr) = sec.gains();
            let mut sm = sec.smooth;
            let mut quiet = sec.quiet_frames;
            let keys = sec.keys_down;
            let (trim, warmth) = if s == SEC_SYNTH {
                (SYNTH_TRIM, self.synth_warmth)
            } else {
                (ORGAN_TRIM, self.organ_warmth)
            };
            for i in 0..n {
                sm += (target - sm) * k_smooth;
                let [l, r] = if skip {
                    [0.0, 0.0]
                } else if s == SEC_SYNTH && self.fm_mode {
                    self.fm.render_frame()
                } else if s == SEC_SYNTH && self.va_mode {
                    self.va.render_frame()
                } else if s == SEC_SYNTH {
                    self.synth.render_frame()
                } else if self.b3_mode {
                    self.b3.render_frame()
                } else {
                    self.organ.render_frame()
                };
                if !skip {
                    if keys == 0 && l.abs() < QUIET_LEVEL && r.abs() < QUIET_LEVEL {
                        quiet += 1;
                    } else {
                        quiet = 0;
                    }
                }
                let (l, r) = (warm(l * trim, warmth), warm(r * trim, warmth));
                bl[i] = l * sm * gl;
                br[i] = r * sm * gr;
            }
            self.fx[s].process_block(&mut bl[..n], &mut br[..n], self.bpm);
            for i in 0..n {
                out_l[i] += bl[i];
                out_r[i] += br[i];
            }
            let sec = &mut self.sec[s];
            sec.smooth = sm;
            sec.quiet_frames = quiet;
            if !skip && (quiet >= quiet_limit || (!sec.on && sm < 1e-4)) {
                sec.sleeping = true;
            }
        }
        // ---- master ----
        let target = self.master_gain;
        let mut sm = self.master_smooth;
        self.fx[FX_MASTER].process_block(&mut out_l[..n], &mut out_r[..n], self.bpm);
        for i in 0..n {
            sm += (target - sm) * k_smooth;
            out_l[i] *= sm;
            out_r[i] *= sm;
        }
        self.master_smooth = sm;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    fn render(e: &mut KvEngine, secs: f32) -> (Vec<f32>, Vec<f32>) {
        let n = (SR * secs) as usize;
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        for c in (0..n).step_by(480) {
            let m = 480.min(n - c);
            e.render_add(&mut l[c..c + m], &mut r[c..c + m]);
        }
        (l, r)
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    /// energia acima de ~4 kHz (diferença de amostras vizinhas) relativa ao total
    fn brightness(x: &[f32]) -> f32 {
        let d: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
        rms(&d) / rms(x).max(1e-9)
    }

    fn only(sec: usize) -> KvEngine {
        let e = KvEngine::new(SR);
        for s in 0..3 {
            e.set_param(P_SEC_BASE + s * SEC_STRIDE, if s == sec { 1.0 } else { 0.0 });
        }
        e
    }

    fn chord(e: &mut KvEngine) {
        for n in [48, 55, 60, 64, 67] {
            e.note_on(n, 100);
        }
    }

    #[test]
    fn param_table_is_complete() {
        for i in 0..NUM_PARAMS {
            let (name, min, max, def) = param_info(i).unwrap();
            assert!(!name.is_empty() && min < max && (min..=max).contains(&def), "{i} {name}");
        }
        assert!(param_info(NUM_PARAMS).is_none());
    }

    #[test]
    fn organ_and_synth_sound_and_levels() {
        let mut lv = vec![];
        for sec in [SEC_SYNTH, SEC_ORGAN] {
            let mut e = only(sec);
            chord(&mut e);
            let (l, r) = render(&mut e, 1.0);
            assert!(l.iter().chain(&r).all(|x| x.is_finite()));
            let level = rms(&l[24_000..]);
            assert!(level > 0.01, "seção {sec} quase muda: {level}");
            lv.push(level);
        }
        eprintln!("nivel synth {:.3} organ {:.3}", lv[0], lv[1]);
        let ratio = lv[0] / lv[1];
        assert!((0.25..4.0).contains(&ratio), "níveis muito diferentes: {ratio}");
    }

    #[test]
    fn section_off_is_silent_and_sleeps() {
        let mut e = only(SEC_PIANO); // piano sem arquivo: silêncio
        chord(&mut e);
        let (l, _) = render(&mut e, 0.5);
        assert!(rms(&l) < 1e-6);
        assert!(e.sec[SEC_ORGAN].sleeping && e.sec[SEC_SYNTH].sleeping);
    }

    #[test]
    fn synth_cutoff_darkens() {
        let mut bright = only(SEC_SYNTH);
        bright.note_on(48, 100);
        let (a, _) = render(&mut bright, 0.5);
        let mut dark = only(SEC_SYNTH);
        dark.set_param(P_SYN_CUTOFF, 400.0);
        dark.note_on(48, 100);
        let (b, _) = render(&mut dark, 0.5);
        assert!(brightness(&b[12_000..]) < 0.6 * brightness(&a[12_000..]));
    }

    #[test]
    fn drawbars_change_organ() {
        let mut a = only(SEC_ORGAN);
        a.set_param(P_ORG_ROT_ON, 0.0);
        a.note_on(60, 100);
        let (x, _) = render(&mut a, 0.4);
        let mut b = only(SEC_ORGAN);
        b.set_param(P_ORG_ROT_ON, 0.0);
        for k in 0..9 {
            b.set_param(P_ORG_DRAWBAR1 + k, if k == 8 { 8.0 } else { 0.0 });
        }
        b.note_on(60, 100);
        let (y, _) = render(&mut b, 0.4);
        assert!(brightness(&y[9600..]) > 1.5 * brightness(&x[9600..]));
    }

    /// frequência medida por cruzamentos de zero (subindo), com interpolação
    fn freq(x: &[f32]) -> f32 {
        let mut c = vec![];
        for i in 1..x.len() {
            if x[i - 1] < 0.0 && x[i] >= 0.0 {
                c.push(i as f32 - 1.0 + x[i - 1] / (x[i - 1] - x[i]));
            }
        }
        (c.len() - 1) as f32 * SR / (c[c.len() - 1] - c[0])
    }

    #[test]
    fn analog_drift_detunes_each_note() {
        // a mesma tecla tocada várias vezes: com drift, cada vez sai um pouco diferente
        let spread = |amount: f32| {
            let mut e = only(SEC_SYNTH);
            e.set_param(P_SYN_ANALOG, amount);
            e.set_param(P_SYN_WAVE, 4.0); // seno
            e.set_param(P_SYN_RELEASE, 0.0);
            let mut fs = vec![];
            for _ in 0..6 {
                e.note_on(69, 100);
                let (l, _) = render(&mut e, 0.5);
                e.note_off(69);
                let _ = render(&mut e, 0.05);
                fs.push(freq(&l[2400..]));
            }
            let mx = fs.iter().cloned().fold(0.0, f32::max);
            let mn = fs.iter().cloned().fold(f32::MAX, f32::min);
            (mx, mn)
        };
        let (a1, a0) = spread(0.0);
        let (b1, b0) = spread(1.0);
        let cents = |hi: f32, lo: f32| 1200.0 * (hi / lo).log2();
        eprintln!("sem drift {a0:.3}-{a1:.3} Hz; com drift {b0:.3}-{b1:.3} Hz ({:.2} cents)", cents(b1, b0));
        assert!(cents(a1, a0) < 0.05);
        assert!((0.5..12.0).contains(&cents(b1, b0)));
    }

    #[test]
    fn reverb_leaves_tail_and_fx_run() {
        let mut e = only(SEC_ORGAN);
        let base = P_FX_BASE + SEC_ORGAN * FX_STRIDE;
        e.set_param(base + FX_REV_ON, 1.0);
        e.set_param(base + FX_REV_TYPE, 4.0);
        e.set_param(base + FX_REV_MIX, 0.6);
        e.set_param(base + FX_MOD2_ON, 1.0);
        e.set_param(base + FX_DELAY_ON, 1.0);
        e.set_param(base + FX_AMP_ON, 1.0);
        e.set_param(base + FX_COMP_ON, 1.0);
        e.set_param(P_ORG_ROT_ON, 0.0);
        e.note_on(60, 100);
        let _ = render(&mut e, 0.5);
        e.note_off(60);
        let (l, r) = render(&mut e, 0.6);
        assert!(l.iter().chain(&r).all(|x| x.is_finite()));
        assert!(rms(&l[9600..19200]) > 1e-4, "sem cauda de reverb");
    }

    #[test]
    fn all_mod_types_are_finite() {
        for t in 0..6 {
            let mut e = only(SEC_SYNTH);
            let base = P_FX_BASE + SEC_SYNTH * FX_STRIDE;
            e.set_param(base + FX_MOD1_ON, 1.0);
            e.set_param(base + FX_MOD1_TYPE, t as f32);
            e.set_param(base + FX_MOD2_ON, 1.0);
            e.set_param(base + FX_MOD2_TYPE, t as f32);
            e.set_param(base + FX_REV_ON, 1.0);
            e.set_param(base + FX_REV_TYPE, t as f32);
            chord(&mut e);
            let (l, r) = render(&mut e, 0.3);
            assert!(l.iter().chain(&r).all(|x| x.is_finite() && x.abs() < 8.0), "tipo {t}");
        }
    }

    #[test]
    fn params_from_other_thread() {
        let mut e = only(SEC_SYNTH);
        let sh = e.shared.clone();
        let h = std::thread::spawn(move || {
            for i in 0..2000 {
                sh.set(P_SYN_CUTOFF, 200.0 + (i % 100) as f32 * 100.0);
            }
        });
        chord(&mut e);
        let (l, _) = render(&mut e, 0.3);
        h.join().unwrap();
        assert!(l.iter().all(|x| x.is_finite()));
    }

    #[test]
    fn fm_mode_plays_and_switches_cleanly() {
        let mut e = only(SEC_SYNTH);
        e.set_param(P_SYN_OSC_MODE, 3.0);
        e.set_param(P_FM_PATCH, 0.0);
        e.note_on(60, 100);
        let (l, _) = render(&mut e, 0.3);
        assert!(rms(&l[2400..]) > 0.01, "FM mudo");
        // troca de voz com a nota segurando e volta ao analógico: nada fica preso
        e.set_param(P_FM_PATCH, 2.0);
        let _ = render(&mut e, 0.05);
        e.set_param(P_SYN_OSC_MODE, 0.0);
        e.set_param(P_SYN_RELEASE, 0.01);
        let (l, _) = render(&mut e, 3.0);
        assert!(rms(&l[l.len() - 4800..]) < 1e-5, "nota presa ao trocar de motor");
        // banco carregado por lista (arquivo que não existe é ignorado)
        let names = e.shared.load_fm_list("C:/nao/existe.syx\n");
        assert_eq!(names.lines().count(), crate::fm::presets().len());
    }

    #[test]
    fn octave_and_note_off_match() {
        let mut e = only(SEC_SYNTH);
        e.set_param(P_SYN_RELEASE, 0.01);
        e.note_on(60, 100);
        let _ = render(&mut e, 0.1);
        e.set_param(P_SEC_BASE + SEC_SYNTH * SEC_STRIDE + 3, 1.0); // oitava muda com a tecla segura
        let _ = render(&mut e, 0.01);
        e.note_off(60); // tem que soltar a nota 60 original
        let (l, _) = render(&mut e, 1.0);
        assert!(rms(&l[24_000..]) < 1e-5, "nota ficou presa");
    }
}
