//! Motor único do KV Stage: piano (arquivos Nord originais), órgão e synth, cada seção com
//! a sua cadeia de efeitos (como no Nord Stage) e mais uma cadeia MASTER depois da soma.
//!
//! Parâmetros: uma tabela fixa (`PARAMS`), com o valor real de cada um (Hz, ms, dB...). A interface
//! pode mudar qualquer parâmetro a qualquer momento (`set_param`, sem trava, sem alocar); o áudio
//! aplica as mudanças no começo do bloco seguinte.

use crate::fm::{FmPatch, KvFm};
use crate::piano::KvPiano;
use crate::eptone::EpTone;
use crate::ampsim::AmpSim;
use crate::tape::Tape;
use crate::trafo::Trafo;
use crate::vocoder::Vocoder;
use crate::warmth::Warmth;
use crate::synth::{self as ksyn, KvSynth};
use crate::organ::{KvOrgan, OrganModel as OrganModel2, Scanner};
use crate::clav::{KvClav, CLAV_VARIANTES};
use crate::cp::{CpModel, KvCp};
use crate::ep::{EpModel, KvEp, EP_NEUTRA, RHODES_VARIANTES, WURLI_VARIANTES};
use std::sync::Mutex;
use crate::kvfx::{Amp, Color, KvFx, Mod1, Mod2, Reverb};
use std::path::Path;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

/// Diagnóstico: contadores lidos por um fio separado que grava `diag.txt` uma vez por segundo.
pub mod diag {
    use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU64, AtomicU8, Ordering};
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
    /// erros do motor pegos na fronteira com o HISE (ver `crate::guard`)
    pub static FAULTS: AtomicU32 = AtomicU32::new(0);
    /// amostras da saída que não eram número (NaN/infinito) e a proteção de pico trocou por silêncio
    pub static NAO_NUMEROS: AtomicU64 = AtomicU64::new(0);
    /// Amostras de SFZ / Decent Sampler / SoundFont que faltavam ou não abriram: o instrumento
    /// abre sem elas (fica o nome da última para o diag.txt).
    pub static AMOSTRAS_PULADAS: AtomicU64 = AtomicU64::new(0);
    pub static ULTIMA_PULADA: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
    pub static LAST_FAULT: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

    /// Tempo que o motor leva em cada bloco de áudio (medido na fronteira com o HISE, em
    /// `kve_render`): soma e pior do último segundo, e o tempo que o bloco tinha (o "orçamento":
    /// quantas amostras / taxa). Uso = tempo gasto / tempo do bloco; 100% = o motor sozinho
    /// gastou todo o tempo do bloco (o HISE também precisa de uma parte).
    pub static BLOCK_N: AtomicU64 = AtomicU64::new(0);
    pub static BLOCK_NS_SUM: AtomicU64 = AtomicU64::new(0);
    pub static BLOCK_NS_MAX: AtomicU64 = AtomicU64::new(0);
    pub static BUDGET_NS_SUM: AtomicU64 = AtomicU64::new(0);
    /// pior uso de um bloco no último segundo, em décimos de por cento (1000 = 100%)
    pub static LOAD_MAX: AtomicU32 = AtomicU32::new(0);
    /// pior uso desde que o programa abriu, em décimos de por cento
    pub static LOAD_MAX_EVER: AtomicU32 = AtomicU32::new(0);
    /// blocos em que o motor sozinho passou de 100% do tempo do bloco, desde que abriu
    pub static LATE: AtomicU64 = AtomicU64::new(0);

    /// Núcleos extras que o motor abriu (0.18.0, `crate::pool`), gravado quando o motor nasce.
    pub static NUCLEOS_EXTRAS: AtomicU32 = AtomicU32::new(0);
    /// Quantos núcleos extras estão presos num núcleo físico (KV_NUCLEOS_FIXOS, `crate::pool`).
    pub static NUCLEOS_PRESOS: AtomicU32 = AtomicU32::new(0);
    /// Vozes do synth por vez em SIMD (0, 4 ou 8; `KvEngine::set_simd`).
    pub static SIMD: AtomicU8 = AtomicU8::new(0);
    /// Trabalhos do bloco feitos no último segundo pela thread de áudio e pelos núcleos extras:
    /// mostra se os núcleos extras estão mesmo ajudando no PC.
    pub static JOBS_AUDIO: AtomicU64 = AtomicU64::new(0);
    pub static JOBS_EXTRA: AtomicU64 = AtomicU64::new(0);

    /// Linhas fixas do topo do diag.txt: versão do motor e núcleos.
    pub fn header_lines(cpus: usize, kv_nucleos: Option<&str>) -> String {
        let extras = NUCLEOS_EXTRAS.load(Ordering::Relaxed);
        let mut t = format!("versao: {}\r\n", crate::versao::text());
        t.push_str(&format!("processador: {} nucleos; o motor usa {} (1 do audio + {} extras)", cpus, extras + 1, extras));
        if let Some(v) = kv_nucleos {
            t.push_str(&format!(" (KV_NUCLEOS={})", v.trim()));
        }
        let presos = NUCLEOS_PRESOS.load(Ordering::Relaxed);
        if presos > 0 {
            t.push_str(&format!("; {} extras presos, cada um num nucleo fisico (KV_NUCLEOS_FIXOS)", presos));
        }
        t.push_str("\r\n");
        let simd = SIMD.load(Ordering::Relaxed);
        t.push_str(&if simd > 0 { format!("simd: {simd} vozes do synth por vez\r\n") } else { "simd: desligado (uma voz por vez)\r\n".into() });
        t
    }

    /// Linha dos trabalhos do último segundo; zera os números.
    pub fn jobs_line() -> String {
        let a = JOBS_AUDIO.swap(0, Ordering::Relaxed);
        let x = JOBS_EXTRA.swap(0, Ordering::Relaxed);
        let tot = a + x;
        let pct = if tot > 0 { x as f64 * 100.0 / tot as f64 } else { 0.0 };
        format!("trabalhos no ultimo segundo: {} no nucleo do audio, {} nos nucleos extras ({:.0}% nos extras)\r\n", a, x, pct)
    }

    /// Uso do tempo do bloco em décimos de por cento: `ns` gastos num bloco de `frames` amostras
    /// a `sample_rate` Hz. 1000 = 100%.
    pub fn load_permille(ns: u64, frames: u32, sample_rate: f32) -> u32 {
        if frames == 0 || sample_rate.is_nan() || sample_rate <= 0.0 {
            return 0;
        }
        let budget = frames as f64 * 1e9 / sample_rate as f64;
        (ns as f64 * 1000.0 / budget).round().min(u32::MAX as f64) as u32
    }

    /// Anota o tempo de um bloco (thread de áudio: só atômicos, sem trava nem memória nova).
    pub fn block_time(ns: u64, frames: u32, sample_rate: f32) {
        if frames == 0 || sample_rate.is_nan() || sample_rate <= 0.0 {
            return;
        }
        BLOCK_N.fetch_add(1, Ordering::Relaxed);
        BLOCK_NS_SUM.fetch_add(ns, Ordering::Relaxed);
        BLOCK_NS_MAX.fetch_max(ns, Ordering::Relaxed);
        BUDGET_NS_SUM.fetch_add((frames as f64 * 1e9 / sample_rate as f64) as u64, Ordering::Relaxed);
        let load = load_permille(ns, frames, sample_rate);
        LOAD_MAX.fetch_max(load, Ordering::Relaxed);
        LOAD_MAX_EVER.fetch_max(load, Ordering::Relaxed);
        if load > 1000 {
            LATE.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Linhas do tempo por bloco no diag.txt; zera os números "do último segundo".
    pub fn block_lines() -> String {
        let n = BLOCK_N.swap(0, Ordering::Relaxed);
        let sum = BLOCK_NS_SUM.swap(0, Ordering::Relaxed);
        let max = BLOCK_NS_MAX.swap(0, Ordering::Relaxed);
        let budget = BUDGET_NS_SUM.swap(0, Ordering::Relaxed);
        let load_max = LOAD_MAX.swap(0, Ordering::Relaxed);
        let ever = LOAD_MAX_EVER.load(Ordering::Relaxed);
        let late = LATE.load(Ordering::Relaxed);
        let mut t = String::new();
        if n == 0 {
            t.push_str("tempo do motor por bloco no ultimo segundo: sem blocos\r\n");
        } else {
            let avg_load = if budget > 0 { sum as f64 * 100.0 / budget as f64 } else { 0.0 };
            t.push_str(&format!(
                "tempo do motor por bloco no ultimo segundo: medio {:.0} us, pior {:.0} us\r\nuso do tempo do bloco no ultimo segundo: medio {:.1}%, pior {:.1}% (100% = o motor sozinho gastou o bloco todo)\r\n",
                sum as f64 / n as f64 / 1000.0,
                max as f64 / 1000.0,
                avg_load,
                load_max as f64 / 10.0,
            ));
        }
        t.push_str(&format!("blocos que passaram de 100% desde que abriu: {} (pior uso: {:.1}%)\r\n", late, ever as f64 / 10.0));
        t
    }

    /// Anota um erro (pânico) do motor; aparece no diag.txt.
    pub fn fault(onde: &str, msg: &str) {
        FAULTS.fetch_add(1, Ordering::Relaxed);
        // try_lock: pode ser a thread de áudio, que não espera
        if let Ok(mut g) = LAST_FAULT.try_lock() {
            g.clear();
            g.push_str(onde);
            g.push_str(": ");
            g.push_str(msg);
        }
    }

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
                let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
                let kv_nucleos = std::env::var("KV_NUCLEOS").ok();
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
                    let mut txt = txt;
                    txt.insert_str(txt.find("\r\n").map(|i| i + 2).unwrap_or(0), &header_lines(cpus, kv_nucleos.as_deref()));
                    txt.push_str(&block_lines());
                    txt.push_str(&jobs_line());
                    let faults = FAULTS.load(Ordering::Relaxed);
                    if faults > 0 {
                        let last = LAST_FAULT.lock().map(|g| g.clone()).unwrap_or_default();
                        txt.push_str(&format!("erros do motor (o programa seguiu): {faults} (ultimo: {last})\r\n"));
                    }
                    let nn = NAO_NUMEROS.load(Ordering::Relaxed);
                    if nn > 0 {
                        txt.push_str(&format!("amostras sem numero (NaN) trocadas por silencio na saida: {nn}\r\n"));
                    }
                    let pul = AMOSTRAS_PULADAS.load(Ordering::Relaxed);
                    if pul > 0 {
                        let ult = ULTIMA_PULADA.lock().map(|g| g.clone()).unwrap_or_default();
                        txt.push_str(&format!("amostras que faltavam ou nao abriram (o instrumento abriu sem elas): {pul} (ultima: {ult})\r\n"));
                    }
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
/// MIDI TRIG: os LFOs do MOD 1 e MOD 2 recomeçam a cada nota
pub const FX_MOD_TRIG: usize = 28;
/// Ajustes finos (páginas EDITAR) a partir de 200.
pub const P_EDIT_BASE: usize = P_FX_BASE + 4 * FX_STRIDE;
pub const EDIT_COUNT: usize = 210;
/// nível das gravações de piano elétrico em relação ao modelo físico
const EP_REC_TRIM: f32 = 0.4;

/// Parâmetros acrescentados depois dos 410 primeiros (presets antigos têm 410 valores e os
/// novos ficam no padrão): camada D do synth, zonas de teclado, efeito por camada, padrões do
/// arpejador, atraso do vibrato e as cadeias de efeito das camadas B/C/D.
pub const P_EXT_BASE: usize = P_EDIT_BASE + EDIT_COUNT;
pub const E_SYN_D: usize = P_EXT_BASE; // 33 (SynD*)
pub const X_SYN_D_ON: usize = P_EXT_BASE + 33;
pub const X_SYN_D_GAIN: usize = P_EXT_BASE + 34;
/// KEY ZONE: nota mais grave e mais aguda de cada seção (piano, synth, órgão)
pub const X_KEY_BASE: usize = P_EXT_BASE + 35;
/// LAYER SLCT: 0 = um efeito para a seção (TODAS), 1 = um efeito para cada camada
pub const X_FX_LAYERS: usize = P_EXT_BASE + 41;
pub const X_ARP_PATTERN: usize = P_EXT_BASE + 44;
pub const X_ARP_PLEN: usize = P_EXT_BASE + 45;
pub const X_VIB_DELAY: usize = P_EXT_BASE + 46;
/// microfone do VOCODER: que entrada (0 = 1+2, 1 = só a 1, 2 = só a 2) e ganho em dB
pub const X_MIC_INPUT: usize = P_EXT_BASE + 47;
pub const X_MIC_GAIN: usize = P_EXT_BASE + 48;
/// cadeias de efeito das camadas: piano B, synth B, C e D, órgão B (a camada A usa a da seção)
pub const X_XFX_BASE: usize = P_EXT_BASE + 50;
pub const XFX_PREFIX: [&str; 5] = ["PianoB", "SynthB", "SynthC", "SynthD", "OrganB"];
/// (seção, camada) de cada cadeia extra; a cadeia c = 4 + posição aqui
pub const XFX_LAYER: [(usize, usize); 5] = [(0, 1), (1, 1), (1, 2), (1, 3), (2, 1)];
/// IR do falante no AMP de cada seção (piano, synth, órgão) e da caixa Leslie:
/// 0 = modelado, 1 = IR de fábrica, 2.. = arquivo (listas kvnord\\irs-gabinete.txt e irs-leslie.txt)
pub const X_IR_BASE: usize = X_XFX_BASE + 5 * FX_STRIDE;
pub const X_CAB_IR: usize = X_IR_BASE; // + seção
pub const X_LES_IR: usize = X_IR_BASE + 3;
/// O que os synths clássicos têm e o synth não tinha (DETUNE do unison, envelope do filtro,
/// 2º oscilador, anel do CS-80, acento do 303...): um bloco por camada do synth, A sem
/// prefixo e B/C/D com SynB/SynC/SynD. Os padrões deixam os sons antigos como eram, menos o
/// DETUNE do unison, que agora fica na faixa dos originais.
pub const X_SYN2_BASE: usize = X_IR_BASE + 4;
pub const SYN2_PARAMS: [ParamInfo; 46] = [
    p("UniDetune", 0.0, 100.0, crate::synth::UNI_DETUNE_DEFAULT),
    p("FEnvOn", 0.0, 1.0, 0.0),
    p("FEnvAttack", 0.0, 10.0, 0.0),
    p("FEnvDecay", 0.0, 45.0, 45.0),
    p("FEnvSustain", 0.0, 1.0, 1.0),
    p("FEnvRelease", 0.0, 10.0, 0.05),
    p("FEnvInvertOn", 0.0, 1.0, 0.0),
    p("KeyTrack", 0.0, 1.0, 0.5),
    p("VelAmp", 0.0, 1.0, 0.65),
    p("VelFilter", 0.0, 1.0, 1.0),
    p("EnvOscCtrl", -1.0, 1.0, 0.0),
    p("Osc2Level", 0.0, 1.0, 0.0),
    p("Osc2Waveform", 0.0, 4.0, 0.0), // Saw, Pulse, Triangle, Sine, Ring
    p("Osc2Pitch", -24.0, 24.0, 0.0),
    p("Osc2Detune", -50.0, 50.0, 0.0),
    p("SubLevel", 0.0, 1.0, 0.0),
    p("NoiseLevel", 0.0, 1.0, 0.0),
    p("RingDepth", 0.0, 1.0, 0.0),
    p("RingSpeed", 1.0, 2000.0, 30.0),
    p("RingEnv", -1.0, 1.0, 0.0),
    p("HpCutoff", 10.0, 4000.0, 10.0),
    p("HpRes", 0.0, 1.0, 0.0),
    p("GlideMode", 0.0, 1.0, 0.0), // sempre, só ligado (slide do 303)
    p("NotePrioMode", 0.0, 2.0, 0.0), // última, mais grave, mais aguda
    p("Accent", 0.0, 1.0, 0.0),
    p("FilterDrive", 0.0, 1.0, 0.0),
    p("FineTune", -50.0, 50.0, 0.0),
    // arpejador no TEMPO: 0 LIVRE (pelo RATE), 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32, 1/2, 1/2T, 1/4T
    // e, desde a 0.34.0: 1/1, 1/1T, 1/1., 1/2., 1/4., 1/8., 1/16., 1/32., 1/32T, 1/64, 1/64T
    p("ArpSyncMode", 0.0, crate::synth::ARP_SYNC_MAX as f32, 0.0),
    // MORPH: quanto a roda (Wheel), o aftertouch (At) e o pedal (Pedal) movem cada destino
    p("MorphWheelCutoff", -1.0, 1.0, 0.0),
    p("MorphWheelRes", -1.0, 1.0, 0.0),
    p("MorphWheelCtrl", -1.0, 1.0, 0.0),
    p("MorphWheelFEnv", -1.0, 1.0, 0.0),
    p("MorphWheelLfo", -1.0, 1.0, 0.0),
    p("MorphWheelVol", -1.0, 1.0, 0.0),
    p("MorphAtCutoff", -1.0, 1.0, 0.0),
    p("MorphAtRes", -1.0, 1.0, 0.0),
    p("MorphAtCtrl", -1.0, 1.0, 0.0),
    p("MorphAtFEnv", -1.0, 1.0, 0.0),
    p("MorphAtLfo", -1.0, 1.0, 0.0),
    p("MorphAtVol", -1.0, 1.0, 0.0),
    p("MorphPedalCutoff", -1.0, 1.0, 0.0),
    p("MorphPedalRes", -1.0, 1.0, 0.0),
    p("MorphPedalCtrl", -1.0, 1.0, 0.0),
    p("MorphPedalFEnv", -1.0, 1.0, 0.0),
    p("MorphPedalLfo", -1.0, 1.0, 0.0),
    p("MorphPedalVol", -1.0, 1.0, 0.0),
];
pub const SYN2_N: usize = SYN2_PARAMS.len();
/// IR do corpo do piano (tampo/caixa), antes do AMP: 0 = desligado, 2.. = arquivo da lista de
/// corpo (kvnord\\irs-corpo.txt, 2 = linha 1); e quanto dele entra (0..1)
pub const X_BODY_IR: usize = X_SYN2_BASE + 4 * SYN2_N;
pub const X_BODY_MIX: usize = X_BODY_IR + 1;
/// SOBREAMOSTRAGEM dos estágios que serrilham (medidos com kv-aliasing):
/// 0 = desligada (exatamente como antes);
/// 1 = ECONÔMICA: pré do órgão a 4x (custa pouco);
///     DRIVE e saturação final do synth e motores FM 2/4 op, PHASE DIST, RING, iPD, DCO, LA e
///     ENSEMBLE a 2x (o ADAA foi medido e descartado: abaixa os agudos);
/// 2 = MÁXIMA: o mesmo a 4x, inclusive os osciladores do ANALOG (custa caro: ver kv-bench).
/// FM-X de 8 operadores: o motor inteiro a 2x (ECONÔMICA e MÁXIMA; 4x não limpava mais).
/// O AMP do Keyscape (rig), a fita, o transformador e o CALOR já ficam abaixo de -76 dB a 1x.
/// A válvula do AMP das cadeias de efeitos roda sempre a 4x, com qualquer valor (desde 0.17.0).
pub const X_OVERSAMPLE: usize = X_BODY_MIX + 1;
/// padrão da SOBREAMOSTRAGEM (0 = como antes)
pub const OVERSAMPLE_DEFAULT: f32 = 0.0;
/// FM 4 op por operador (dez/2026), um bloco por camada do synth (A sem prefixo, B/C/D com
/// SynB/SynC/SynD): nível, razão (0 = a da forma), envelope próprio (ataque, decaimento e o nível
/// em que ele para; decaimento 0 = sem envelope) e realimentação do OP4 (0 = automática).
/// Os padrões dão o som de antes, bit a bit.
pub const X_SYN3_BASE: usize = X_OVERSAMPLE + 1;
pub const SYN3_PARAMS: [ParamInfo; 21] = [
    p("Fm4Op1Level", 0.0, 1.0, 1.0),
    p("Fm4Op2Level", 0.0, 1.0, 1.0),
    p("Fm4Op3Level", 0.0, 1.0, 1.0),
    p("Fm4Op4Level", 0.0, 1.0, 1.0),
    p("Fm4Op1Ratio", 0.0, 32.0, 0.0),
    p("Fm4Op2Ratio", 0.0, 32.0, 0.0),
    p("Fm4Op3Ratio", 0.0, 32.0, 0.0),
    p("Fm4Op4Ratio", 0.0, 32.0, 0.0),
    p("Fm4Op1Attack", 0.0, 10.0, 0.0),
    p("Fm4Op2Attack", 0.0, 10.0, 0.0),
    p("Fm4Op3Attack", 0.0, 10.0, 0.0),
    p("Fm4Op4Attack", 0.0, 10.0, 0.0),
    p("Fm4Op1Decay", 0.0, 20.0, 0.0),
    p("Fm4Op2Decay", 0.0, 20.0, 0.0),
    p("Fm4Op3Decay", 0.0, 20.0, 0.0),
    p("Fm4Op4Decay", 0.0, 20.0, 0.0),
    p("Fm4Op1Sustain", 0.0, 1.0, 0.0),
    p("Fm4Op2Sustain", 0.0, 1.0, 0.0),
    p("Fm4Op3Sustain", 0.0, 1.0, 0.0),
    p("Fm4Op4Sustain", 0.0, 1.0, 0.0),
    p("Fm4Feedback", 0.0, 1.0, 0.0),
];
pub const SYN3_N: usize = SYN3_PARAMS.len();
/// ANTI-SERRILHADO do FM 4 op (desde a 0.26.0), um por camada (Fm4AntiAlias, SynBFm4AntiAlias...):
/// 0 = desligado, como antes; 1 = teto no índice nas notas agudas
pub const X_FM4_AA: usize = X_SYN3_BASE + 4 * SYN3_N;
/// ANO / MODELO dos pianos elétricos (desde a 0.28.0): Rhodes (Sparkletop a Mk 8 e Piano Bass),
/// Wurlitzer (112 a 206/214) e Clavinet (D6, C, E7, Duo, I/II). 0 = o som de antes.
pub const X_RHODES_VAR: usize = X_FM4_AA + 4;
pub const X_WURLI_VAR: usize = X_RHODES_VAR + 1;
pub const X_CLAV_VAR: usize = X_RHODES_VAR + 2;
/// VOLUME DA SAIDA em dB (desde a 0.31.0): reforço geral depois do MASTER e antes da proteção de
/// pico. É do instrumento, não do programa (a tela SETTINGS guarda). 0 dB = o som de antes.
pub const X_OUT_BOOST: usize = X_RHODES_VAR + 3;
/// REALISMO (desde a 0.32.0): 0 = o som de antes, bit a bit; 1 = corpo no synth (cópias estéreo por
/// nota), Rhodes e Wurlitzer medidos de gravações e o ambiente curto do `corpo.rs`.
pub const X_REALISMO: usize = X_OUT_BOOST + 1;
/// DESENHO do editor de arpejo (desde a 0.33.0), um bloco por camada do synth (A sem prefixo, B/C/D
/// com SynB/SynC/SynD): três parâmetros por passo (ArpStepNotes1..16, ArpStepShape1..16 e
/// ArpStepExtra1..16, o formato está em `synth::ArpPasso`), ZIGZAG, dureza do GATE e direção do
/// POLY. Só tocam com o ArpPattern da camada em 9.
pub const X_ARP_DES: usize = X_REALISMO + 1;
const ARP_N: usize = 16;
pub const ARP_DES_N: usize = 3 * ARP_N + 3;
/// RITMO e PASSOS das camadas B, C e D (dois por camada). -1 e 0 = os mesmos da camada A, como era.
pub const X_ARP_CAMADA: usize = X_ARP_DES + 4 * ARP_DES_N;
/// Arpejo completo (0.34.0), um bloco por camada: os passos 17 a 32 e os ajustes gerais de
/// `synth::ARP_MAIS_PARAMS`. No fim, o GROUP do Nord: B, C e D tocam com o arpejo da camada A.
pub const X_ARP_MAIS: usize = X_ARP_CAMADA + 6;
pub const ARP_MAIS_N: usize = 3 * ARP_N + crate::synth::ARP_MAIS_PARAMS.len();
pub const X_ARP_GROUP: usize = X_ARP_MAIS + 4 * ARP_MAIS_N;
/// MONO e GRAVE MONO do master (0.36.0)
pub const X_MASTER_MONO: usize = X_ARP_GROUP + 1;
pub const X_MASTER_GRAVE_MONO: usize = X_MASTER_MONO + 1;
/// TOLERÂNCIA DAS VOZES do synth, todas as camadas (0.47.0)
pub const X_SYN_TOLER: usize = X_MASTER_GRAVE_MONO + 1;
/// Acústicos 3 (0.49.0), só no piano de cauda e no de armário: temperamento e tom, os 12 desvios
/// do temperamento SCALA (cents, Dó a Si a partir do tom), tampa, microfone, novo a velho, a tecla
/// escolhida no ajuste nota por nota e as três tabelas de 88 teclas (volume, afinação, dureza).
pub const X_PNO_TEMPER: usize = X_SYN_TOLER + 1;
pub const X_PNO_TEMPER_TOM: usize = X_PNO_TEMPER + 1;
pub const X_PNO_TEMPER_CENTS: usize = X_PNO_TEMPER_TOM + 1;
pub const X_PNO_TAMPA: usize = X_PNO_TEMPER_CENTS + 12;
pub const X_PNO_MIC: usize = X_PNO_TAMPA + 1;
pub const X_PNO_IDADE: usize = X_PNO_MIC + 1;
pub const X_PNO_NOTA_TECLA: usize = X_PNO_IDADE + 1;
pub const X_PNO_NOTA_DB: usize = X_PNO_NOTA_TECLA + 1;
pub const X_PNO_NOTA_CENTS: usize = X_PNO_NOTA_DB + 88;
pub const X_PNO_NOTA_DUREZA: usize = X_PNO_NOTA_CENTS + 88;
/// VOZ dos pianos eletrônicos (RMI, CP-30, EP-30)
pub const X_PNO_ELET_VOZ: usize = X_PNO_NOTA_DUREZA + 88;
/// FIDELIDADE MOOG (0.57.0), um bloco por camada do synth (A sem prefixo, B/C/D com SynB/SynC/SynD):
/// 3º oscilador (nível, forma, semitons, cents), inclinação da ESCADA (0 = 24 dB, como antes) e
/// OVERLOAD (a saída do filtro de volta na entrada). Os padrões dão o som de antes, bit a bit.
pub const X_MOOG_BASE: usize = X_PNO_ELET_VOZ + 1;
pub const MOOG_PARAMS: [ParamInfo; 6] = [
    p("Osc3Level", 0.0, 1.0, 0.0),
    p("Osc3Waveform", 0.0, 3.0, 0.0), // Saw, Pulse, Triangle, Sine
    p("Osc3Pitch", -24.0, 24.0, 0.0),
    p("Osc3Detune", -50.0, 50.0, 0.0),
    p("LadderSlopeMode", 0.0, 3.0, 0.0), // 24, 18, 12, 6 dB
    p("FilterOverload", 0.0, 1.0, 0.0),
];
pub const MOOG_N: usize = MOOG_PARAMS.len();
/// VCO SUB (motor 21, estilo do SH-101, 0.59.0), um bloco por camada do synth (A sem prefixo, B/C/D com
/// SynB/SynC/SynD): volume da serra e do pulso no mixer (o sub é o SUB OSC da camada) e o
/// ENV PELO LFO (o LFO dispara e solta os envelopes, como o ENV TRIG em LFO). Os padrões dão o som
/// de antes, bit a bit: os volumes só valem no VCO SUB e o ENV PELO LFO nasce desligado.
pub const X_VCO_BASE: usize = X_MOOG_BASE + 4 * MOOG_N;
pub const VCO_PARAMS: [ParamInfo; 3] = [
    p("VcoSawLevel", 0.0, 1.0, 1.0),
    p("VcoPulseLevel", 0.0, 1.0, 0.0),
    p("EnvLfoTrigOn", 0.0, 1.0, 0.0),
];
pub const VCO_N: usize = VCO_PARAMS.len();
/// FORMAS ESPECTRAIS do FM-X (0.61.0, como as do Montage, `espectro.rs`), um bloco por camada do
/// synth (A sem prefixo, B/C/D com SynB/SynC/SynD): a forma (0 = a onda da voz, como antes;
/// 1..6 = ALL 1, ALL 2, ODD 1, ODD 2, RES 1, RES 2), o SKIRT, a RESSONÂNCIA e em que operadores
/// (0 todos, 1 moduladores, 2 portadoras).
pub const X_FMX_BASE: usize = X_VCO_BASE + 4 * VCO_N;
pub const FMX_PARAMS: [ParamInfo; 4] = [
    p("FmxForm", 0.0, crate::espectro::FORMAS as f32, 0.0),
    p("FmxSkirt", 0.0, (crate::espectro::SKIRTS - 1) as f32, 2.0),
    p("FmxResonance", 0.0, 1.0, 0.3),
    p("FmxFormOps", 0.0, 2.0, 0.0),
];
pub const FMX_N: usize = FMX_PARAMS.len();
pub const NUM_PARAMS: usize = X_FMX_BASE + 4 * FMX_N;

/// Temperamentos do PIANO > TEMPERAMENTO (cauda e armário): desvio de cada nota, em cents,
/// contra a afinação igual, de Dó a Si a partir do tom escolhido. O último (SCALA) usa os 12
/// valores que a tela lê de um arquivo .scl.
pub const TEMPERAMENTOS: [(&str, [f32; 12]); 7] = [
    ("IGUAL", [0.0; 12]),
    ("WERCKMEISTER III", [0.0, -9.78, -7.82, -5.87, -9.78, -1.96, -11.73, -3.91, -7.82, -11.73, -3.91, -7.82]),
    ("VALLOTTI", [0.0, -5.87, -3.91, -1.96, -7.82, 1.96, -7.82, -1.96, -3.91, -5.87, 0.0, -9.78]),
    ("KIRNBERGER III", [0.0, -9.78, -6.84, -5.87, -13.69, -1.96, -11.73, -3.42, -7.82, -10.26, -3.91, -11.73]),
    ("MESOTONICO", [0.0, -23.95, -6.84, 10.26, -13.69, 3.42, -20.53, -3.42, -27.37, -10.26, 6.84, -17.11]),
    ("JUSTA", [0.0, 11.73, 3.91, 15.64, -13.69, -1.96, -9.78, 1.96, 13.69, -15.64, 17.6, -11.73]),
    ("PITAGORICA", [0.0, 13.69, 3.91, -5.87, 7.82, -1.96, 11.73, 1.96, 15.64, 5.87, -3.91, 9.78]),
];

/// Quantos parâmetros de arpejo cada camada tem, sem o RITMO e os PASSOS (que vão por `arp_ritmos`)
const ARP_CAMADA_N: usize = 4 + ARP_DES_N + ARP_MAIS_N;
/// posição do ArpSyncMode em SYN2_PARAMS (um teste confere)
const SYN2_ARP_SYNC: usize = 27;
/// O parâmetro de arpejo `j` na camada `l` (0 = A)
fn arp_indice(l: usize, j: usize) -> usize {
    match j {
        0..=2 if l == 0 => P_SYN_ARP_MODE + j,
        0..=2 => [E_SYN_B, E_SYN_C, E_SYN_D][l - 1] + (P_SYN_ARP_MODE - SYN_LAYER_IDX[0]) + j,
        3 => X_SYN2_BASE + l * SYN2_N + SYN2_ARP_SYNC,
        _ if j < 4 + ARP_DES_N => X_ARP_DES + l * ARP_DES_N + j - 4,
        _ => X_ARP_MAIS + l * ARP_MAIS_N + j - 4 - ARP_DES_N,
    }
}
/// O contrário: camada e número do parâmetro de arpejo
fn arp_lugar(i: usize) -> Option<(usize, usize)> {
    // conta direta nos blocos grandes: abrir um programa passa por aqui com todos os parâmetros
    if (X_ARP_MAIS..X_ARP_GROUP).contains(&i) {
        let k = i - X_ARP_MAIS;
        return Some((k / ARP_MAIS_N, 4 + ARP_DES_N + k % ARP_MAIS_N));
    }
    if (X_ARP_DES..X_ARP_DES + 4 * ARP_DES_N).contains(&i) {
        let k = i - X_ARP_DES;
        return Some((k / ARP_DES_N, 4 + k % ARP_DES_N));
    }
    (0..4).find_map(|l| (0..4).find(|&j| arp_indice(l, j) == i).map(|j| (l, j)))
}
/// Duração de cada metade da passagem ao trocar a SOBREAMOSTRAGEM tocando (desce e sobe).
const OS_FADE_SECONDS: f32 = 0.005;
/// Silêncio depois da troca, até o som passar pelos filtros novos (atraso máximo ~90 amostras) e
/// pelas reflexões da caixa da Leslie (até 17,9 ms): com 3 ms elas repetiam o degrau da troca já
/// com o volume de volta, um estalo pequeno no órgão.
const OS_HOLD_SECONDS: f32 = 0.022;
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
pub const E_CLAV_PICKUP: usize = P_EDIT_BASE + 24;
pub const E_CLAV_BRILLIANT: usize = P_EDIT_BASE + 25;
pub const E_CLAV_TREBLE: usize = P_EDIT_BASE + 26;
pub const E_CLAV_MEDIUM: usize = P_EDIT_BASE + 27;
pub const E_CLAV_SOFT: usize = P_EDIT_BASE + 28;
pub const E_CLAV_MUTE: usize = P_EDIT_BASE + 29;
pub const E_PNO_WARMTH: usize = P_EDIT_BASE + 30;
pub const E_MASTER_WARMTH: usize = P_EDIT_BASE + 31;
pub const E_PNO_WARM_CHAR: usize = P_EDIT_BASE + 32;
pub const E_SYN_WARM_CHAR: usize = P_EDIT_BASE + 33;
pub const E_ORG_WARM_CHAR: usize = P_EDIT_BASE + 34;
pub const E_PNO_BASS_MONO: usize = P_EDIT_BASE + 35;
/// AMP (pré → amplificador → microfone) de cada seção: piano, synth, órgão, 12 parâmetros cada
pub const E_AMP_BASE: usize = P_EDIT_BASE + 40;
pub const AMP_STRIDE: usize = 12;
pub const E_TAPE_ON: usize = P_EDIT_BASE + 36;
pub const E_TAPE_SPEED: usize = P_EDIT_BASE + 37;
pub const E_TAPE_DRIVE: usize = P_EDIT_BASE + 38;
pub const E_TAPE_MIX: usize = P_EDIT_BASE + 39;
pub const E_TRAFO_ON: usize = P_EDIT_BASE + 76;
pub const E_TRAFO_DRIVE: usize = P_EDIT_BASE + 77;
/// VOCODER do synth e POLIFONIA (80..88)
pub const E_VOC_BASE: usize = P_EDIT_BASE + 80;
pub const E_VOC_ON: usize = E_VOC_BASE;
pub const E_VOC_SOURCE: usize = E_VOC_BASE + 1;
pub const E_VOC_VOWEL: usize = E_VOC_BASE + 2;
pub const E_VOC_BANDS: usize = E_VOC_BASE + 3;
pub const E_VOC_FORMANT: usize = E_VOC_BASE + 4;
pub const E_VOC_SIB: usize = E_VOC_BASE + 5;
pub const E_VOC_RESPONSE: usize = E_VOC_BASE + 6;
pub const E_VOC_MIX: usize = E_VOC_BASE + 7;
pub const E_SYN_POLY: usize = E_VOC_BASE + 8;
/// SETTINGS: MIDI por seção (canais) e o que aceitar do teclado (89..96)
pub const E_MIDI_MULTI: usize = E_VOC_BASE + 9;
pub const E_MIDI_CH_BASE: usize = E_VOC_BASE + 10; // piano, synth, órgão
pub const E_ACCEPT_SUS: usize = E_VOC_BASE + 13;
pub const E_ACCEPT_PBMOD: usize = E_VOC_BASE + 14;
pub const E_ACCEPT_AT: usize = E_VOC_BASE + 15;
pub const E_ACCEPT_EXPR: usize = E_VOC_BASE + 16;
/// número interno (fora dos CCs) que o nó usa para mandar o aftertouch
pub const CC_AFTERTOUCH: u8 = 128;
pub const E_FX_ALL_ON: usize = E_VOC_BASE + 17; // EFFECTS ON/OFF: todos os efeitos
pub const E_ARP_HOLD: usize = E_VOC_BASE + 18;  // KB HOLD do arpejador
pub const E_OSC_ENV_ON: usize = E_VOC_BASE + 19; // ENVELOPE dos osciladores
pub const E_PANIC: usize = P_EDIT_BASE + 100;    // qualquer mudança solta todas as notas
pub const E_TEMPO: usize = P_EDIT_BASE + 101;
/// CAMADAS: liga e volume de cada uma, grade [seção][camada] (piano A B, synth A B C, órgão A B)
pub const E_LAYER_ON: usize = P_EDIT_BASE + 102;
pub const E_LAYER_GAIN: usize = P_EDIT_BASE + 111;
/// parâmetros próprios das camadas B e C do synth e B do órgão (os da camada A são os principais)
pub const SYN_LAYER_IDX: [usize; 33] = [
    32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59,
    60, 64, 65, 66, 67,
];
/// (a Leslie é uma só para as duas camadas do órgão, como no Nord)
pub const ORG_LAYER_IDX: [usize; 17] = [13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 62];
pub const E_SYN_B: usize = P_EDIT_BASE + 120;
pub const E_SYN_C: usize = P_EDIT_BASE + 153;
pub const E_ORG_B: usize = P_EDIT_BASE + 186;
/// QUALIDADE dos filtros de época do synth: 0 LEVE (1 passada), 1 ALTA (2 passadas, 2x)
pub const E_SYN_FILTER_HQ: usize = P_EDIT_BASE + 203;
const LAYER_NAMES: [&str; 4] = ["A", "B", "C", "D"];

const EDIT_PARAMS: [ParamInfo; 40] = [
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
    p("ClavPickup", 0.0, 3.0, 2.0),       // inferior, superior, os dois, os dois fora de fase
    p("ClavBrilliant", 0.0, 1.0, 0.0),
    p("ClavTreble", 0.0, 1.0, 0.0),
    p("ClavMedium", 0.0, 1.0, 0.0),
    p("ClavSoft", 0.0, 1.0, 0.0),
    p("ClavMute", 0.0, 1.0, 0.0),
    p("PianoWarmth", 0.0, 1.0, 0.5),     // CALOR do piano
    p("MasterWarmth", 0.0, 1.0, 0.25),   // CALOR do master (mesa/fita)
    p("PianoWarmthChar", 0.0, 2.0, 0.0), // válvula, fita, transformador
    p("SynthWarmthChar", 0.0, 2.0, 0.0),
    p("OrganWarmthChar", 0.0, 2.0, 2.0),
    p("PianoBassMono", 0.0, 1.0, 1.0),   // graves do piano no centro
    p("TapeOn", 0.0, 1.0, 0.0),          // FITA no master
    p("TapeSpeedMode", 0.0, 1.0, 0.0),   // 15 IPS (0) ou 30 IPS (1)
    p("TapeDrive", -12.0, 12.0, 0.0),    // nível de gravação (dB sobre o nível de operação)
    p("TapeMix", 0.0, 1.0, 1.0),
];

/// TRANSFORMADOR estilo Neve no master (depois do AMP de cada seção, nas posições 76..79)
const TRAFO_PARAMS: [ParamInfo; 2] = [
    p("TrafoOn", 0.0, 1.0, 0.0),
    p("TrafoDrive", -12.0, 12.0, 0.0),
];

const VOC_PARAMS: [ParamInfo; 20] = [
    p("VocOn", 0.0, 1.0, 0.0),
    p("VocSourceMode", 0.0, 1.0, 0.0), // 0 = vogais (sem microfone), 1 = microfone
    p("VocVowel", 0.0, 1.0, 0.0),      // A .. E .. I .. O .. U
    p("VocBands", 8.0, 20.0, 16.0),
    p("VocFormant", -1.0, 1.0, 0.0),
    p("VocSibilance", 0.0, 1.0, 0.3),
    p("VocResponse", 0.0, 1.0, 0.3),
    p("VocMix", 0.0, 1.0, 1.0),
    p("SynthPolyphony", 1.0, 16.0, 12.0),
    p("MidiMulti", 0.0, 1.0, 0.0),      // MIDI por seção: cada seção escuta o seu canal
    p("MidiChPiano", 1.0, 16.0, 1.0),
    p("MidiChSynth", 1.0, 16.0, 2.0),
    p("MidiChOrgan", 1.0, 16.0, 3.0),
    p("AcceptSustain", 0.0, 1.0, 1.0),  // aceitar do teclado: pedal de sustain
    p("AcceptPbMod", 0.0, 1.0, 1.0),    // pitch bend e roda de modulação
    p("AcceptAftertouch", 0.0, 1.0, 1.0),
    p("AcceptExpression", 0.0, 1.0, 1.0), // pedal de expressão (CC 11) no volume geral
    p("EffectsOn", 0.0, 1.0, 1.0),
    p("ArpHold", 0.0, 1.0, 0.0),
    p("OscEnvOn", 0.0, 1.0, 1.0),
];

const FX_PARAMS: [ParamInfo; FX_STRIDE] = [
    p("Mod1On", 0.0, 1.0, 0.0),
    p("Mod1Type", 0.0, 6.0, 0.0), // Trem, AutoPan, RingMod, Wah, AutoWah, Pump, Suitcase (lâmpada)
    p("Mod1Rate", 0.05, 12.0, 4.0),
    p("Mod1Amount", 0.0, 1.0, 0.4),
    p("Mod2On", 0.0, 1.0, 0.0),
    p("Mod2Type", 0.0, 6.0, 0.0), // Chorus, Flanger, Phaser, Vibe, Spin, Ensemble, Detune
    p("Mod2Rate", 0.05, 12.0, 0.8),
    p("Mod2Amount", 0.0, 1.0, 0.35),
    p("AmpOn", 0.0, 1.0, 0.0),
    p("AmpType", 0.0, 6.0, 0.0), // Small, JC, Twin, ToRotary, LP, HP, pedal OD (Tube Screamer)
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
    p("ModTrig", 0.0, 1.0, 0.0),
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
    p("OscMode", 0.0, 22.0, 0.0), // Analog, Wavetable, FM 2 op, FM-X 8 op, Phase Dist, Aditivo, Granular, Físico, FM 4 op, Ring/AM, DCO, PPG, Vetor, LA, iPD, Ensemble, Formantes, Banco de filtros, Acoplados, Ruído, Ressíntese, VCO SUB, VPM
    p("Waveform", 0.0, 6.0, 0.0), // Saw, SuperSaw, Pulse, Triangle, Sine, ESaw, ESquare (MISC)
    p("Wavetable", 0.0, 127.0, 0.0), // 1-64 do KV, 65+ do usuário (C:\\KV\\Biblioteca\\Wavetables)
    p("OscCtrl", 0.0, 1.0, 0.0),
    p("Pitch", -24.0, 24.0, 0.0),
    p("OscEnvAmount", 0.0, 1.0, 0.0),
    p("FilterOn", 0.0, 1.0, 1.0),
    p("FilterType", 0.0, 13.0, 1.0), // LP12, LP24, Ladder, BP, HP, SEM, IR3109, MS-20, CS-80, SSM, CEM, Diodo, ARP, Digital
    p("Cutoff", 20.0, 20000.0, 20000.0),
    p("Resonance", 0.0, 1.0, 0.0),
    p("FilterEnv", 0.0, 1.0, 0.0),
    p("Attack", 0.0, 10.0, 0.0),
    p("Decay", 0.0, 45.0, 45.0),
    p("Sustain", 0.0, 1.0, 1.0),
    p("Release", 0.0, 10.0, 0.05),
    p("VoiceMode", 0.0, 3.0, 0.0), // Poly, Mono, Legato, Duo
    p("Glide", 0.0, 2.0, 0.0),
    p("Unison", 0.0, 3.0, 0.0),
    p("LfoShape", 0.0, 4.0, 0.0),
    p("LfoRate", 0.05, 20.0, 6.0),
    p("LfoAmount", 0.0, 1.0, 0.0),
    p("LfoDest", 0.0, 3.0, 3.0), // Cutoff, Pitch, OscCtrl, Off
    p("VibMode", 0.0, 5.0, 0.0),
    p("VibRate", 0.5, 10.0, 5.4),
    p("VibDepth", 0.0, 100.0, 15.0),
    // Off, Up, Down, UpDown, Random, Poly, Gate; desde a 0.34.0 UpDown+ (repete as pontas), DownUp, DownUp+,
    // Tocada, De fora, De dentro, Sorteia sem repetir, Passeia, 2x, 4x
    p("ArpMode", 0.0, 16.0, 0.0),
    p("ArpRange", 1.0, 5.0, 1.0),
    p("ArpRate", 30.0, 300.0, 120.0),
    p("Analog", 0.0, 1.0, 0.5),
    p("SynthWarmth", 0.0, 1.0, 0.5),
    p("OrganClick", 0.0, 1.0, 1.0),
    p("OrganWarmth", 0.0, 1.0, 0.5),
    p("FmPatch", 0.0, 1023.0, 0.0),
    p("FmBright", -24.0, 24.0, 0.0),
    p("FmGrain", 0.0, 1.0, 0.0),
    p("FmAlgorithm", 0.0, crate::fm::ALGORITHMS.len() as f32, 0.0),
    p("PianoTimbre", 0.0, 4.0, 1.0), // Soft, Mid, Bright, Dyno1, Dyno2
    p("PianoDynComp", 0.0, 3.0, 0.0),
    p("PianoTouch", 0.0, 2.0, 1.0), // Light, Medium, Heavy
    p("PianoStrRes", 0.0, 1.0, 1.0),
    p("PianoSoftRel", 0.0, 1.0, 0.0),
    p("PianoUnison", 0.0, 3.0, 0.0),
    p("PianoPedalNoise", 0.0, 1.0, 0.5),
    p("PianoResonance", 0.0, 1.0, 0.5),
    p("PianoModel", 0.0, 12.0, 0.0), // amostras, Rhodes Mk1, Rhodes Suitcase, Wurlitzer, Clavinet, Yamaha CP-70, CP-80, Hohner Pianet T, piano de cauda, piano de armário, RMI Electra-Piano, Yamaha CP-30, Roland EP-30
    p("Transpose", -12.0, 12.0, 0.0),  // TRANSPOSE geral (semitons)
    p("SoloMask", 0.0, 7.0, 0.0),      // SOLO: bit 0 piano, 1 synth, 2 órgão (0 = ninguém em solo)
    p("MasterFxOn", 0.0, 1.0, 1.0),    // M. EFX: efeitos do master
];
pub const P_TRANSPOSE: usize = 77;
pub const P_SOLO: usize = 78;
pub const P_MASTER_FX_ON: usize = 79;

const FX_PREFIX: [&str; 4] = ["Piano", "Synth", "Organ", "Master"];

const AMP_PARAMS: [ParamInfo; AMP_STRIDE] = [
    p("RigOn", 0.0, 1.0, 0.0),
    p("RigPreType", 0.0, 6.0, 0.0), // Suitcase 79, Suitcase 82, palco passivo, Hot Rod, válvula 12AX7, transistor
    p("RigPreDrive", 0.0, 1.0, 0.3),
    p("RigPreTone", -1.0, 1.0, 0.0),
    p("RigPreMix", 0.0, 1.0, 1.0),
    p("RigAmpType", 0.0, 6.0, 0.0), // gabinete Suitcase, britânico 30W, americano limpo, Duo, combo transistor, PA
    p("RigAmpGain", 0.0, 1.0, 0.25),
    p("RigAmpMix", 0.0, 1.0, 1.0),
    p("RigMicType", 0.0, 3.0, 0.0), // linha, dinâmico, condensador, fita
    p("RigMicPos", 0.0, 1.0, 0.3),
    p("RigMicMix", 0.0, 1.0, 1.0),
    p("RigLevel", -12.0, 12.0, 0.0),
];

/// Seção cujo AMP/CALOR o parâmetro `i` ajusta (as camadas com efeito próprio copiam).
fn rig_section(i: usize) -> Option<usize> {
    if (E_AMP_BASE..E_AMP_BASE + 3 * AMP_STRIDE).contains(&i) {
        return Some((i - E_AMP_BASE) / AMP_STRIDE);
    }
    match i {
        x if (X_CAB_IR..X_CAB_IR + 3).contains(&x) => Some(x - X_CAB_IR),
        E_PNO_WARMTH | E_PNO_WARM_CHAR | E_PNO_BASS_MONO => Some(SEC_PIANO),
        P_SYN_WARMTH | E_SYN_WARM_CHAR => Some(SEC_SYNTH),
        P_ORG_WARMTH | E_ORG_WARM_CHAR => Some(SEC_ORGAN),
        _ => None,
    }
}

/// IR do corpo do piano (se escolhido e pronto): mistura o som com o IR.
fn body_ir(slot: &mut crate::irconv::IrSlot, mix: f32, l: &mut [f32], r: &mut [f32]) {
    if slot.wanted().is_none() {
        return;
    }
    slot.poll();
    if let Some(c) = slot.active() {
        for i in 0..l.len() {
            let y = c.run([l[i], r[i]]);
            l[i] += (y[0] - l[i]) * mix;
            r[i] += (y[1] - r[i]) * mix;
        }
    }
}

/// Cadeia de efeitos da camada `l` da seção `s` (a camada A usa a da seção).
pub fn fx_chain_of(s: usize, l: usize) -> usize {
    if l == 0 {
        return s;
    }
    4 + XFX_LAYER.iter().position(|&x| x == (s, l)).unwrap_or(0)
}

/// Informação do parâmetro `i` (nome sem o prefixo da cadeia, prefixo separado).
pub fn param_info(i: usize) -> Option<(String, f32, f32, f32)> {
    if i < P_FX_BASE {
        let q = &MAIN_PARAMS[i];
        Some((q.name.to_string(), q.min, q.max, q.def))
    } else if (P_EXT_BASE..NUM_PARAMS).contains(&i) {
        if (E_SYN_D..E_SYN_D + SYN_LAYER_IDX.len()).contains(&i) {
            let q = &MAIN_PARAMS[SYN_LAYER_IDX[i - E_SYN_D]];
            return Some((format!("SynD{}", q.name), q.min, q.max, q.def));
        }
        if i == X_BODY_IR {
            return Some(("PianoBodyIR".into(), 0.0, 1000.0, 0.0));
        }
        if i == X_BODY_MIX {
            return Some(("PianoBodyMix".into(), 0.0, 1.0, 0.5));
        }
        if i == X_OVERSAMPLE {
            return Some(("OversampleMode".into(), 0.0, 2.0, OVERSAMPLE_DEFAULT));
        }
        if i == X_RHODES_VAR {
            return Some(("RhodesVariant".into(), 0.0, (RHODES_VARIANTES.len() - 1) as f32, 0.0));
        }
        if i == X_WURLI_VAR {
            return Some(("WurliVariant".into(), 0.0, (WURLI_VARIANTES.len() - 1) as f32, 0.0));
        }
        if i == X_CLAV_VAR {
            return Some(("ClavVariant".into(), 0.0, (CLAV_VARIANTES.len() - 1) as f32, 0.0));
        }
        if i == X_OUT_BOOST {
            return Some(("OutputBoost".into(), 0.0, 18.0, 0.0));
        }
        if i == X_ARP_GROUP {
            return Some(("ArpGroup".into(), 0.0, 1.0, 0.0));
        }
        if i == X_MASTER_MONO {
            return Some(("MasterMonoOn".into(), 0.0, 1.0, 0.0));
        }
        if i == X_MASTER_GRAVE_MONO {
            return Some(("MasterBassMonoHz".into(), 0.0, crate::mono::GRAVE_MAX, 0.0));
        }
        if i == X_SYN_TOLER {
            return Some(("SynthVoiceTolerance".into(), 0.0, 1.0, 0.0));
        }
        if i >= X_FMX_BASE {
            let (l, k) = ((i - X_FMX_BASE) / FMX_N, (i - X_FMX_BASE) % FMX_N);
            let q = &FMX_PARAMS[k];
            return Some((format!("{}{}", ["", "SynB", "SynC", "SynD"][l], q.name), q.min, q.max, q.def));
        }
        if i >= X_VCO_BASE {
            let (l, k) = ((i - X_VCO_BASE) / VCO_N, (i - X_VCO_BASE) % VCO_N);
            let q = &VCO_PARAMS[k];
            return Some((format!("{}{}", ["", "SynB", "SynC", "SynD"][l], q.name), q.min, q.max, q.def));
        }
        if i >= X_MOOG_BASE {
            let (l, k) = ((i - X_MOOG_BASE) / MOOG_N, (i - X_MOOG_BASE) % MOOG_N);
            let q = &MOOG_PARAMS[k];
            return Some((format!("{}{}", ["", "SynB", "SynC", "SynD"][l], q.name), q.min, q.max, q.def));
        }
        if i >= X_PNO_TEMPER {
            return Some(match i {
                X_PNO_TEMPER => ("PianoTemper".into(), 0.0, TEMPERAMENTOS.len() as f32, 0.0),
                X_PNO_TEMPER_TOM => ("PianoTemperKey".into(), 0.0, 11.0, 0.0),
                X_PNO_TAMPA => ("PianoLid".into(), 0.0, 1.0, 1.0),
                X_PNO_MIC => ("PianoMicPos".into(), 0.0, 2.0, 0.0),
                X_PNO_IDADE => ("PianoAge".into(), 0.0, 1.0, 0.0),
                X_PNO_NOTA_TECLA => ("PianoNoteKey".into(), 21.0, 108.0, 60.0),
                X_PNO_ELET_VOZ => ("PianoElecVoice".into(), 0.0, (crate::cp::ELET_VOZES - 1) as f32, 0.0),
                x if x < X_PNO_TAMPA => (format!("PianoTemperCents{}", x - X_PNO_TEMPER_CENTS), -100.0, 100.0, 0.0),
                x if x < X_PNO_NOTA_CENTS => (format!("PianoNoteDb{}", x - X_PNO_NOTA_DB + 21), -12.0, 12.0, 0.0),
                x if x < X_PNO_NOTA_DUREZA => (format!("PianoNoteCents{}", x - X_PNO_NOTA_CENTS + 21), -50.0, 50.0, 0.0),
                x => (format!("PianoNoteHard{}", x - X_PNO_NOTA_DUREZA + 21), -1.0, 1.0, 0.0),
            });
        }
        if (X_ARP_MAIS..X_ARP_GROUP).contains(&i) {
            use crate::synth as y;
            let (l, k) = ((i - X_ARP_MAIS) / ARP_MAIS_N, (i - X_ARP_MAIS) % ARP_MAIS_N);
            let pre = ["", "SynB", "SynC", "SynD"][l];
            return Some(match (k / ARP_N, k % ARP_N) {
                (0, s) => (format!("{pre}ArpStepNotes{}", s + 17), 0.0, y::ARP_NOTAS_MAX, y::ARP_NOTAS_DEF),
                (1, s) => (format!("{pre}ArpStepShape{}", s + 17), 0.0, y::ARP_FORMA_MAX, y::ARP_FORMA_DEF),
                (2, s) => (format!("{pre}ArpStepExtra{}", s + 17), 0.0, y::ARP_EXTRA_MAX, y::ARP_EXTRA_DEF),
                _ => {
                    let q = y::ARP_MAIS_PARAMS[k - 3 * ARP_N];
                    (format!("{pre}{}", q.0), q.1, q.2, q.3)
                }
            });
        }
        if (X_ARP_CAMADA..X_ARP_MAIS).contains(&i) {
            let (l, k) = ((i - X_ARP_CAMADA) / 2, (i - X_ARP_CAMADA) % 2);
            let pre = ["SynB", "SynC", "SynD"][l];
            return Some(if k == 0 {
                (format!("{pre}ArpPattern"), -1.0, f32::from(crate::synth::ARP_DESENHO), -1.0)
            } else {
                (format!("{pre}ArpPatternLength"), 0.0, crate::synth::ARP_PASSOS as f32, 0.0)
            });
        }
        if (X_ARP_DES..X_ARP_CAMADA).contains(&i) {
            use crate::synth as y;
            let (l, k) = ((i - X_ARP_DES) / ARP_DES_N, (i - X_ARP_DES) % ARP_DES_N);
            let pre = ["", "SynB", "SynC", "SynD"][l];
            return Some(match (k / ARP_N, k % ARP_N) {
                (0, s) => (format!("{pre}ArpStepNotes{}", s + 1), 0.0, y::ARP_NOTAS_MAX, y::ARP_NOTAS_DEF),
                (1, s) => (format!("{pre}ArpStepShape{}", s + 1), 0.0, y::ARP_FORMA_MAX, y::ARP_FORMA_DEF),
                (2, s) => (format!("{pre}ArpStepExtra{}", s + 1), 0.0, y::ARP_EXTRA_MAX, y::ARP_EXTRA_DEF),
                (_, 0) => (format!("{pre}ArpZigzag"), 0.0, 1.0, 0.0),
                (_, 1) => (format!("{pre}ArpGateHard"), 0.0, 1.0, 1.0),
                _ => (format!("{pre}ArpPolyDir"), 0.0, 3.0, 0.0), // Up, Down, UpDown, Random
            });
        }
        if i == X_REALISMO {
            return Some(("Realism".into(), 0.0, 1.0, 0.0));
        }
        if i >= X_FM4_AA {
            return Some((format!("{}Fm4AntiAlias", ["", "SynB", "SynC", "SynD"][i - X_FM4_AA]), 0.0, 1.0, 0.0));
        }
        if i >= X_SYN3_BASE {
            let (l, k) = ((i - X_SYN3_BASE) / SYN3_N, (i - X_SYN3_BASE) % SYN3_N);
            let q = &SYN3_PARAMS[k];
            return Some((format!("{}{}", ["", "SynB", "SynC", "SynD"][l], q.name), q.min, q.max, q.def));
        }
        if i >= X_SYN2_BASE {
            let (l, k) = ((i - X_SYN2_BASE) / SYN2_N, (i - X_SYN2_BASE) % SYN2_N);
            let q = &SYN2_PARAMS[k];
            return Some((format!("{}{}", ["", "SynB", "SynC", "SynD"][l], q.name), q.min, q.max, q.def));
        }
        if i >= X_IR_BASE {
            return Some(match i - X_IR_BASE {
                s @ 0..=2 => (format!("{}RigCabIR", FX_PREFIX[s]), 0.0, 1000.0, 0.0),
                _ => ("LeslieIR".into(), 0.0, 1000.0, 0.0),
            });
        }
        if i >= X_XFX_BASE {
            let q = &FX_PARAMS[(i - X_XFX_BASE) % FX_STRIDE];
            return Some((format!("{}{}", XFX_PREFIX[(i - X_XFX_BASE) / FX_STRIDE], q.name), q.min, q.max, q.def));
        }
        let secs = ["Piano", "Synth", "Organ"];
        Some(match i {
            X_SYN_D_ON => ("SynthLayerDOn".into(), 0.0, 1.0, 0.0),
            X_SYN_D_GAIN => ("SynthLayerDGain".into(), 0.0, 1.5, 1.0),
            x if (X_KEY_BASE..X_KEY_BASE + 6).contains(&x) => {
                let (s, hi) = ((x - X_KEY_BASE) / 2, (x - X_KEY_BASE) % 2 == 1);
                (format!("{}Key{}", secs[s], if hi { "High" } else { "Low" }), 0.0, 127.0, if hi { 108.0 } else { 21.0 })
            }
            x if (X_FX_LAYERS..X_FX_LAYERS + 3).contains(&x) => (format!("{}FxLayers", secs[x - X_FX_LAYERS]), 0.0, 1.0, 0.0),
            X_ARP_PATTERN => ("ArpPattern".into(), 0.0, f32::from(crate::synth::ARP_DESENHO), 0.0),
            X_ARP_PLEN => ("ArpPatternLength".into(), 1.0, crate::synth::ARP_PASSOS as f32, 8.0),
            X_VIB_DELAY => ("VibDelay".into(), 0.0, 3.0, 0.4),
            X_MIC_INPUT => ("VocMicInput".into(), 0.0, 2.0, 0.0),
            X_MIC_GAIN => ("VocMicGain".into(), 0.0, 24.0, 0.0),
            _ => (format!("Reserved{i}"), 0.0, 1.0, 0.0),
        })
    } else if i >= P_EDIT_BASE && i < NUM_PARAMS {
        let k = i - P_EDIT_BASE;
        if (E_TRAFO_ON..E_TRAFO_ON + TRAFO_PARAMS.len()).contains(&i) {
            let q = &TRAFO_PARAMS[i - E_TRAFO_ON];
            return Some((q.name.to_string(), q.min, q.max, q.def));
        }
        if i == E_PANIC {
            return Some(("Panic".into(), 0.0, 1000.0, 0.0));
        }
        if i == E_TEMPO {
            return Some(("TempoBpm".into(), 30.0, 300.0, 120.0));
        }
        if i == E_SYN_FILTER_HQ {
            return Some(("SynthFilterQuality".into(), 0.0, 2.0, 0.0));
        }
        if (E_LAYER_ON..E_LAYER_GAIN + 9).contains(&i) {
            let gain = i >= E_LAYER_GAIN;
            let k = i - if gain { E_LAYER_GAIN } else { E_LAYER_ON };
            let (sec, l) = (k / 3, k % 3);
            let name = format!("{}Layer{}{}", FX_PREFIX[sec], LAYER_NAMES[l], if gain { "Gain" } else { "On" });
            return Some(if gain { (name, 0.0, 1.5, 1.0) } else { (name, 0.0, 1.0, if l == 0 { 1.0 } else { 0.0 }) });
        }
        for (base, pre, list) in [(E_SYN_B, "SynB", &SYN_LAYER_IDX[..]), (E_SYN_C, "SynC", &SYN_LAYER_IDX[..]), (E_ORG_B, "OrgB", &ORG_LAYER_IDX[..])] {
            if (base..base + list.len()).contains(&i) {
                let q = &MAIN_PARAMS[list[i - base]];
                return Some((format!("{pre}{}", q.name), q.min, q.max, q.def));
            }
        }
        if (E_VOC_BASE..E_VOC_BASE + VOC_PARAMS.len()).contains(&i) {
            let q = &VOC_PARAMS[i - E_VOC_BASE];
            return Some((q.name.to_string(), q.min, q.max, q.def));
        }
        if (E_AMP_BASE..E_AMP_BASE + 3 * AMP_STRIDE).contains(&i) {
            let q = &AMP_PARAMS[(i - E_AMP_BASE) % AMP_STRIDE];
            return Some((format!("{}{}", FX_PREFIX[(i - E_AMP_BASE) / AMP_STRIDE], q.name), q.min, q.max, q.def));
        }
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
    /// mínimo e máximo de cada parâmetro (`param_info` monta o nome, o que aloca memória)
    faixas: Vec<(f32, f32)>,
    /// vozes do FM: as do KV e depois as dos bancos .syx carregados
    pub fm_bank: Mutex<Vec<FmPatch>>,
}

impl Shared {
    fn new() -> Self {
        let values = (0..NUM_PARAMS)
            .map(|i| AtomicU32::new(param_info(i).unwrap().3.to_bits()))
            .collect();
        let dirty = (0..NUM_PARAMS.div_ceil(64)).map(|_| AtomicU64::new(u64::MAX)).collect();
        let faixas = (0..NUM_PARAMS).map(|i| param_info(i).map_or((0.0, 1.0), |p| (p.1, p.2))).collect();
        Self { values, dirty, faixas, fm_bank: Mutex::new(crate::fm::presets()) }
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
        if let Some(&(min, max)) = self.faixas.get(i) {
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
/// amostras Nord no synth: mesmo nível das amostras no piano (o synth leva SYNTH_TRIM depois)
const SMP_TRIM: f32 = PIANO_TRIM / SYNTH_TRIM;
/// Ganho da camada com o MORPH do volume: `mv` em unidades do fader (0..1), o fader vale 1,4.
pub fn morph_layer_gain(gain: f32, mv: f32) -> f32 {
    (gain + 1.4 * mv).clamp(0.0, 1.5)
}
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
    /// Canal MIDI de cada tecla segurada (0 = sem canal), para o note-off de outro canal não soltar.
    held_ch: [u8; 128],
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
            held_ch: [0; 128],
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


/// Maior pedaço de áudio calculado de uma vez (o resto vem em pedaços).
const MAX_CHUNK: usize = 4096;

/// Passo da rampa de volume das camadas, em amostras. A rampa anda numa grade fixa de 256
/// amostras contadas desde o início, e não por bloco: assim o volume de cada amostra é o mesmo
/// com qualquer tamanho de bloco (correção 6.5). Com blocos de 256 é a rampa de sempre.
const RAMPA: usize = 256;

/// Rampa de volume de uma camada num trecho da grade: vai de `a` (começo do trecho de 256) a
/// `b` (fim dele); `p` é onde o bloco começa dentro do trecho.
#[derive(Clone, Copy)]
struct Rampa {
    a: f32,
    b: f32,
    p: u32,
}

impl Rampa {
    #[inline(always)]
    fn em(self, i: usize) -> f32 {
        self.a + (self.b - self.a) * ((self.p as usize + i) as f32 + 1.0) / RAMPA as f32
    }

    fn viva(self) -> bool {
        self.a > 1e-5 || self.b > 1e-5
    }
}

/// Área de trabalho de uma seção: som de cada camada, volume amostra a amostra e o que entra na
/// saída. Uma por seção, para as seções poderem ser calculadas ao mesmo tempo (0.18.0).
struct SecWork {
    /// som de cada camada antes de somar (camada l nas posições 2l e 2l+1)
    lay: [Vec<f32>; 8],
    /// camadas somadas (TODAS)
    buf: [Vec<f32>; 2],
    /// volume da seção amostra a amostra (rampa do fader)
    gbuf: Vec<f32>,
    /// o que somar na saída: `buf` (camadas somadas) e/ou cada camada com a sua cadeia
    add_buf: bool,
    add_lay: u8,
}

impl SecWork {
    fn new() -> Self {
        Self {
            lay: [0, 1, 2, 3, 4, 5, 6, 7].map(|_| vec![0.0; MAX_CHUNK]),
            buf: [vec![0.0; MAX_CHUNK], vec![0.0; MAX_CHUNK]],
            gbuf: vec![0.0; MAX_CHUNK],
            add_buf: false,
            add_lay: 0,
        }
    }

    /// Soma a seção na saída (depois de calculada, na mesma ordem de antes da 0.18.0).
    fn add_to(&self, n: usize, out_l: &mut [f32], out_r: &mut [f32]) {
        if self.add_buf {
            for i in 0..n {
                out_l[i] += self.buf[0][i];
                out_r[i] += self.buf[1][i];
            }
        }
        for l in 0..4 {
            if self.add_lay & (1 << l) != 0 {
                for i in 0..n {
                    out_l[i] += self.lay[2 * l][i];
                    out_r[i] += self.lay[2 * l + 1][i];
                }
            }
        }
    }
}

/// Partes do motor que o fim de uma seção usa: a seção, a sua área de trabalho e, por camada
/// (posição 0 = camada A / seção toda), o AMP, o CALOR, a cadeia de efeitos e o atraso da cadeia.
struct SecFx<'a> {
    s: usize,
    nl: usize,
    sec: &'a mut Section,
    w: &'a mut SecWork,
    amp: [Option<&'a mut AmpSim>; 4],
    warm: [Option<&'a mut Warmth>; 4],
    fx: [Option<&'a mut KvFx>; 4],
    lat: [Option<&'a mut crate::latcomp::LatComp>; 4],
    lat_d: [usize; 4],
    fx_layers: bool,
    fx_all_on: bool,
    bpm: f32,
    /// IR do corpo do piano (camadas A e B)
    body: Option<&'a mut [Box<crate::irconv::IrSlot>; 2]>,
    body_mix: f32,
    /// VOCODER do synth e a voz do bloco
    voc: Option<&'a mut Vocoder>,
    mic: Option<&'a [f32]>,
    /// luzes dos faders do STAGE: pico de cada camada (só com a tela pedindo)
    luz: Option<&'a mut [f32; 4]>,
}

impl SecFx<'_> {
    /// Fim de uma seção: camadas somadas (TODAS) ou cada uma com o seu AMP/CALOR e a sua cadeia
    /// de efeitos (LAYER SLCT por camada), volume/pan da seção. A soma na saída é `SecWork::add_to`.
    fn process(&mut self, n: usize, target: f32, k_smooth: f32, live: [bool; 4], skip: bool) {
        let (s, nl) = (self.s, self.nl);
        let (gl, gr) = self.sec.gains();
        let w = &mut *self.w;
        let mut sm = self.sec.smooth;
        for i in 0..n {
            sm += (target - sm) * k_smooth;
            w.gbuf[i] = sm;
        }
        self.sec.smooth = sm;
        let trim = match s {
            SEC_SYNTH => SYNTH_TRIM,
            SEC_ORGAN => ORGAN_TRIM,
            _ => 1.0, // o do piano já está no volume da seção
        };
        w.add_buf = false;
        w.add_lay = 0;
        // depois do fader da camada e do volume da seção, antes dos efeitos
        if let Some(luz) = self.luz.as_deref_mut() {
            for l in (0..nl).filter(|&l| live[l]) {
                let p = crate::visores::pico(&w.lay[2 * l][..n], &w.lay[2 * l + 1][..n]);
                luz[l] = luz[l].max(p * trim * sm);
            }
        }
        if !self.fx_layers {
            let [bl, br] = &mut w.buf;
            for i in 0..n {
                let (mut a, mut b) = (0.0f32, 0.0f32);
                for l in 0..nl {
                    a += w.lay[2 * l][i];
                    b += w.lay[2 * l + 1][i];
                }
                if s != SEC_PIANO {
                    a *= trim;
                    b *= trim;
                }
                bl[i] = a;
                br[i] = b;
            }
            if !skip {
                if let Some(v) = self.voc.as_deref_mut() {
                    v.process(&mut bl[..n], &mut br[..n], self.mic);
                }
                if let Some(b) = self.body.as_deref_mut() {
                    body_ir(&mut b[0], self.body_mix, &mut bl[..n], &mut br[..n]);
                }
                // AMP (pré → amplificador → microfone), depois o CALOR; os dois antes do volume
                // da seção, então o caráter não muda com o fader
                if let Some(a) = self.amp[0].as_deref_mut() {
                    a.process(&mut bl[..n], &mut br[..n]);
                }
                if let Some(a) = self.warm[0].as_deref_mut() {
                    a.process(&mut bl[..n], &mut br[..n]);
                }
            }
            for i in 0..n {
                bl[i] *= w.gbuf[i] * gl;
                br[i] *= w.gbuf[i] * gr;
            }
            if self.fx_all_on {
                if let Some(f) = self.fx[0].as_deref_mut() {
                    f.process_block(&mut bl[..n], &mut br[..n], self.bpm);
                }
            }
            if let Some(d) = self.lat[0].as_deref_mut() {
                d.process(&mut bl[..n], &mut br[..n], self.lat_d[0]);
            }
            w.add_buf = true;
            return;
        }
        for l in 0..nl {
            if !live[l] && self.fx[l].as_deref().map_or(true, |f| f.sleeping()) {
                continue;
            }
            let (a, b) = w.lay.split_at_mut(2 * l + 1);
            let (xl, xr) = (&mut a[2 * l][..n], &mut b[0][..n]);
            if !live[l] {
                xl.fill(0.0);
                xr.fill(0.0);
            } else {
                if s != SEC_PIANO {
                    for i in 0..n {
                        xl[i] *= trim;
                        xr[i] *= trim;
                    }
                }
                if l == 0 {
                    if let Some(v) = self.voc.as_deref_mut() {
                        v.process(xl, xr, self.mic);
                    }
                }
                if l < 2 {
                    if let Some(b) = self.body.as_deref_mut() {
                        body_ir(&mut b[l], self.body_mix, xl, xr);
                    }
                }
                if let Some(a) = self.amp[l].as_deref_mut() {
                    a.process(xl, xr);
                }
                if let Some(a) = self.warm[l].as_deref_mut() {
                    a.process(xl, xr);
                }
            }
            for i in 0..n {
                xl[i] *= w.gbuf[i] * gl;
                xr[i] *= w.gbuf[i] * gr;
            }
            if self.fx_all_on {
                if let Some(f) = self.fx[l].as_deref_mut() {
                    f.process_block(xl, xr, self.bpm);
                }
            }
            if let Some(d) = self.lat[l].as_deref_mut() {
                d.process(xl, xr, self.lat_d[l]);
            }
            w.add_lay |= 1 << l;
        }
    }
}

/// Piano inteiro (camada A: amostras ou modelos; camada B: outro piano de amostras).
struct PianoJob<'a> {
    fx: SecFx<'a>,
    piano: &'a mut KvPiano,
    ep: &'a mut KvEp,
    ep_rec: &'a mut [KvPiano; EP_REC_SLOTS],
    ep_tone: &'a mut EpTone,
    ep_buf: &'a mut [Vec<f32>; 2],
    clav: &'a mut KvClav,
    cp: &'a mut KvCp,
    piano_b: &'a mut KvPiano,
    lat_src: &'a mut [crate::latcomp::LatComp; 4],
    lat_src_d: [usize; 4],
    lg: [Rampa; 4],
    n: usize,
    target: f32,
    k_smooth: f32,
}

impl PianoJob<'_> {
    fn run(mut self) {
        let n = self.n;
        let lg = self.lg;
        {
            let w = &mut *self.fx.w;
            let (a, b) = w.lay.split_at_mut(2);
            let (al, ar) = a.split_at_mut(1);
            let (al, ar) = (&mut al[0][..n], &mut ar[0][..n]);
            let (bl, br) = b.split_at_mut(1);
            let (bl, br) = (&mut bl[0][..n], &mut br[0][..n]);
            al.fill(0.0);
            ar.fill(0.0);
            self.piano.render_add(al, ar);
            self.ep.render_add(al, ar);
            {
                let [el, er] = &mut *self.ep_buf;
                el[..n].fill(0.0);
                er[..n].fill(0.0);
                for r in self.ep_rec.iter_mut() {
                    r.render_add(&mut el[..n], &mut er[..n]);
                }
                self.ep_tone.process(&mut el[..n], &mut er[..n]);
                // as gravações vêm normalizadas bem mais altas que o modelo: mesmo nível ao trocar
                for i in 0..n {
                    al[i] += el[i] * EP_REC_TRIM;
                    ar[i] += er[i] * EP_REC_TRIM;
                }
            }
            self.clav.render_add(al, ar);
            self.cp.render_add(al, ar);
            bl.fill(0.0);
            br.fill(0.0);
            if lg[1].viva() {
                self.piano_b.render_add(bl, br);
            } else {
                // a camada B desligada ainda recebe o piano que terminou de abrir: sem isso a fila
                // enchia e o fio de carregamento parava (o piano ficava "abrindo")
                self.piano_b.recebe();
            }
            self.lat_src[0].process(al, ar, self.lat_src_d[0]);
            self.lat_src[1].process(bl, br, self.lat_src_d[1]);
            for i in 0..n {
                let (ga, gb) = (lg[0].em(i), lg[1].em(i));
                al[i] *= ga;
                ar[i] *= ga;
                bl[i] *= gb;
                br[i] *= gb;
            }
        }
        self.fx.process(n, self.target, self.k_smooth, [lg[0].viva(), lg[1].viva(), false, false], false);
    }
}

/// Órgão inteiro (camadas A e B); deixa de ser calculado quando fica em silêncio sem teclas.
struct OrganJob<'a> {
    fx: SecFx<'a>,
    b3: &'a mut KvOrgan,
    b3_b: &'a mut KvOrgan,
    lat_src: &'a mut [crate::latcomp::LatComp; 4],
    lat_src_d: [usize; 4],
    lg: [Rampa; 4],
    n: usize,
    target: f32,
    k_smooth: f32,
    quiet_limit: usize,
}

impl OrganJob<'_> {
    fn run(mut self) {
        let n = self.n;
        let g = self.lg;
        let skip = self.fx.sec.sleeping;
        let mut quiet = self.fx.sec.quiet_frames;
        let keys = self.fx.sec.keys_down;
        let mut live = [false; 4];
        for l in 0..2 {
            live[l] = !skip && g[l].viva();
        }
        KvOrgan::acerta_fases(self.b3, self.b3_b, [live[0], live[1]]);
        {
            let w = &mut *self.fx.w;
            for l in 0..2 {
                if !live[l] {
                    w.lay[2 * l][..n].fill(0.0);
                    w.lay[2 * l + 1][..n].fill(0.0);
                }
            }
            for i in 0..n {
                let mut acc = [0.0f32; 2];
                for l in 0..2 {
                    if !live[l] {
                        continue;
                    }
                    let [a, b] = if l == 0 { self.b3.render_frame() } else { self.b3_b.render_frame() };
                    let k = g[l].em(i);
                    let (x, y) = (a * k, b * k);
                    w.lay[2 * l][i] = x;
                    w.lay[2 * l + 1][i] = y;
                    acc[0] += x;
                    acc[1] += y;
                }
                if !skip {
                    if keys == 0 && acc[0].abs() < QUIET_LEVEL && acc[1].abs() < QUIET_LEVEL {
                        quiet += 1;
                    } else {
                        quiet = 0;
                    }
                }
            }
            for l in 0..2 {
                let (a, b) = w.lay.split_at_mut(2 * l + 1);
                self.lat_src[l].process(&mut a[2 * l][..n], &mut b[0][..n], self.lat_src_d[l]);
            }
        }
        self.fx.process(n, self.target, self.k_smooth, live, skip);
        let sec = &mut *self.fx.sec;
        sec.quiet_frames = quiet;
        if !skip && (quiet >= self.quiet_limit || (!sec.on && sec.smooth < 1e-4)) {
            sec.sleeping = true;
        }
    }
}

/// Som de uma camada do synth (A..D), com o volume da camada; o resto do synth vem depois.
struct SynJob<'a> {
    syn: &'a mut KvSynth,
    fm: &'a mut KvFm,
    use_fm: bool,
    l: &'a mut Vec<f32>,
    r: &'a mut Vec<f32>,
    g: Rampa,
    n: usize,
}

impl SynJob<'_> {
    fn run(self) {
        let n = self.n;
        self.syn.set_arp_fm(self.use_fm, self.fm);
        // FM-X com o arpejador: o relógio do arpejo é o do synth, e as notas dele vão para o FM-X
        let arp = self.use_fm && (self.syn.arp != ksyn::Arp::Off || self.syn.arp_mexe());
        // vozes juntas em SIMD: o caminho normal. O de baixo, uma voz por vez, serve de referência
        // para os testes (KV_SIMD=0) e para processadores que não são x86-64
        #[cfg(target_arch = "x86_64")]
        if self.syn.simd != 0 {
            if self.use_fm {
                let (simd, rapido) = (self.syn.simd, self.syn.simd_rapido);
                // com o arpejo o bloco vai em pedaços, para guardar o volume do desenho por amostra
                const PEDACO: usize = 64;
                let mut lr = [[1.0f32; 2]; PEDACO];
                let mut bri = [0f32; PEDACO];
                let mut ini = 0;
                while ini < n {
                    let fim = if arp { (ini + PEDACO).min(n) } else { n };
                    let mut feito = ini;
                    if arp {
                        // o bloco é cortado na amostra em que o arpejo toca ou solta uma nota
                        for i in ini..fim {
                            if self.syn.arp_anda() {
                                self.fm.render_block_simd(&mut self.l[feito..i], simd, rapido);
                                feito = i;
                                self.syn.arp_passa(self.fm);
                            }
                            lr[i - ini] = self.syn.arp_lr;
                            bri[i - ini] = self.syn.arp_bri_s;
                        }
                    }
                    self.fm.render_block_simd(&mut self.l[feito..fim], simd, rapido);
                    for i in ini..fim {
                        let a = self.l[i];
                        if arp {
                            self.syn.arp_bri_s = bri[i - ini];
                        }
                        let [a, b] = self.syn.abre_fm([a, a]);
                        [self.l[i], self.r[i]] = self.syn.post_filter(a, b);
                        if arp && lr[i - ini] != [1.0; 2] {
                            self.l[i] *= lr[i - ini][0];
                            self.r[i] *= lr[i - ini][1];
                        }
                    }
                    ini = fim;
                }
                self.syn.simd_quadros[1] += n as u64;
            } else {
                self.syn.render_block_simd(&mut self.l[..n], &mut self.r[..n]);
            }
            for i in 0..n {
                let k = self.g.em(i);
                self.l[i] *= k;
                self.r[i] *= k;
            }
            return;
        }
        for i in 0..n {
            let [a, b] = if self.use_fm {
                if arp && self.syn.arp_anda() {
                    self.syn.arp_passa(self.fm);
                }
                let x = self.fm.render_frame();
                let [a, b] = self.syn.abre_fm(x);
                let [a, b] = self.syn.post_filter(a, b);
                if arp && self.syn.arp_lr != [1.0; 2] {
                    [a * self.syn.arp_lr[0], b * self.syn.arp_lr[1]]
                } else {
                    [a, b]
                }
            } else {
                self.syn.render_frame()
            };
            let k = self.g.em(i);
            self.l[i] = a * k;
            self.r[i] = b * k;
        }
    }
}

enum Job<'a> {
    Piano(PianoJob<'a>),
    Organ(OrganJob<'a>),
    Syn(SynJob<'a>),
}

// os trabalhos vão para outros núcleos: tudo o que eles levam tem de poder mudar de thread
const _: fn() = || {
    fn send<T: Send>() {}
    send::<Job<'static>>();
};

/// Trabalhos de um bloco; `Pool::run` entrega cada posição a um núcleo só.
struct Jobs<'a>([std::cell::UnsafeCell<Option<Job<'a>>>; 6]);

// SAFETY: cada posição é pega por um único núcleo (`Pool::run` dá cada índice uma vez) e cada
// trabalho mexe em partes diferentes do motor (a separação é conferida pelo compilador ao montar).
unsafe impl Sync for Jobs<'_> {}

fn run_job(j: &Jobs<'_>, i: usize) {
    // SAFETY: ver `Jobs`
    if let Some(job) = unsafe { (*j.0[i].get()).take() } {
        match job {
            Job::Piano(p) => p.run(),
            Job::Organ(o) => o.run(),
            Job::Syn(s) => s.run(),
        }
    }
}

/// Gravações de piano elétrico: uma por modelo de `cp.rs`, `ep.rs` e `clav.rs`.
pub const EP_REC_SLOTS: usize = 6;

/// Posição da gravação do modelo de piano (PianoModel) em `ep_rec`: 1 Mk1, 2 Suitcase,
/// 3 Wurlitzer, 5 CP-70, 6 CP-80, 4 Clavinet.
pub fn ep_rec_slot(model: u8) -> Option<usize> {
    match model {
        1..=3 => Some(model as usize - 1),
        5 | 6 => Some(model as usize - 2),
        4 => Some(5),
        _ => None,
    }
}

pub struct KvEngine {
    pub shared: std::sync::Arc<Shared>,
    sample_rate: f32,
    /// RITMO e PASSOS do arpejo pedidos em cada camada do synth (-1 e 0 = os da camada A)
    arp_ritmo: [i8; 4],
    arp_passos: [u8; 4],
    /// GROUP do Nord: B, C e D com o arpejo da camada A
    arp_grupo: bool,
    piano: KvPiano,
    ep: Box<KvEp>,
    /// gravações de piano elétrico (Rhodes Mk1, Suitcase, Wurlitzer, CP-70, CP-80, Clavinet) lidas
    /// dos .npno da biblioteca ou de SFZ livres; quando a gravação do modelo escolhido está carregada ela toca no lugar do
    /// modelo físico
    ep_rec: [KvPiano; EP_REC_SLOTS],
    ep_tone: Box<EpTone>,
    ep_buf: [Vec<f32>; 2],
    clav: Box<KvClav>,
    /// Yamaha CP-70 / CP-80 (pianos de cordas com captador piezo), modelados
    cp: Box<KvCp>,
    /// 0 = amostras (Nord/SFZ); 1.. = piano elétrico modelado
    piano_model: u8,
    /// Acústicos 3: temperamento, tom e os 12 desvios do SCALA
    pno_temper: u8,
    pno_tom: u8,
    pno_scala: [f32; 12],
    b3: Box<KvOrgan>,
    /// modelo 0 (B3) usa o órgão próprio do KV
    va: Box<KvSynth>,
    /// CAMADAS B, C e D do synth, B do órgão e B do piano (amostras)
    syn_l: [Box<KvSynth>; 3],
    fm_l: [Box<KvFm>; 3],
    fm_mode_l: [bool; 3],
    b3_b: Box<KvOrgan>,
    piano_b: KvPiano,
    /// amostras Nord (.nsmp) nas camadas A/B/C do synth: quando a camada tem uma amostra aberta
    /// ela toca no lugar do oscilador; sem amostra (ou se não abrir) volta para o motor do synth
    syn_smp: [KvPiano; 4],
    syn_smp_on: [std::sync::atomic::AtomicBool; 4],
    /// camadas [seção][A, B, C, D] (só o synth tem C e D)
    layer_on: [[bool; 4]; 3],
    layer_gain: [[f32; 4]; 3],
    /// rampa de volume das camadas na grade de `RAMPA` amostras: valor no fim do trecho atual
    /// (`layer_smooth`), no começo dele (`layer_seg_a`) e onde o próximo bloco começa no trecho
    layer_smooth: [[f32; 4]; 3],
    layer_seg_a: [[f32; 4]; 3],
    layer_pos: usize,
    /// área de trabalho de cada seção (som das camadas, volume, o que soma na saída)
    work: [SecWork; 3],
    /// núcleos extras do processador (0.18.0)
    pool: crate::pool::Pool,
    /// KEY ZONE: nota mais grave e mais aguda que cada seção toca
    key_zone: [[u8; 2]; 3],
    /// LAYER SLCT: cada camada com a sua cadeia de efeitos (e o seu AMP/CALOR)
    fx_layers: [bool; 3],
    /// MIDI TRIG de cada cadeia
    mod_trig: [bool; 9],
    /// AMP e CALOR das camadas B/C/D (mesmos ajustes da seção), usados com LAYER SLCT por camada
    amp_x: [Box<AmpSim>; 5],
    warm_x: [Box<Warmth>; 5],
    transpose: i32,
    solo: u8,
    master_fx_on: bool,
    fx_all_on: bool,
    org_ctx_b: bool,
    panic_seen: f32,
    /// modo ANALOG usa o sintetizador próprio do KV
    fm: Box<KvFm>,
    fm_mode: bool,
    /// cadeias: piano, synth, órgão, master e as das camadas (XFX_LAYER)
    fx: [Box<KvFx>; 9],
    /// alinhamento do atraso (6.2): uma linha por camada [seção][camada] e uma por cadeia
    lat_src: [[crate::latcomp::LatComp; 4]; 3],
    lat_chain: [crate::latcomp::LatComp; 9],
    /// atraso de cada caminho neste bloco (amostras)
    lat_src_d: [[usize; 4]; 3],
    lat_chain_d: [usize; 9],
    /// SOBREAMOSTRAGEM em uso, a pedida, o volume da passagem e se já tocou algum bloco
    os_level: u8,
    os_target: u8,
    os_gain: f32,
    os_started: bool,
    os_hold: usize,
    sec: [Section; 3],
    master_gain: f32,
    /// VOLUME DA SAIDA, já em ganho linear (1 = 0 dB)
    out_boost: f32,
    /// REALISMO (0..1) e o ambiente curto da mixagem
    realismo: f32,
    corpo: crate::corpo::Corpo,
    master_smooth: f32,
    /// SETTINGS de MIDI
    midi_multi: bool,
    midi_ch: [u8; 3],
    /// canal do evento atual (1..16; 0 = desconhecido, todas as seções escutam)
    event_ch: u8,
    accept: [bool; 4],
    expression: f32,
    /// CALOR de cada seção (piano, synth, órgão) e do master
    warm: [Box<Warmth>; 4],
    /// AMP de cada seção (piano, synth, órgão)
    amp: [Box<AmpSim>; 3],
    /// IR do corpo do piano: camada A (ou a seção toda) e camada B
    body: [Box<crate::irconv::IrSlot>; 2],
    body_mix: f32,
    /// FITA e TRANSFORMADOR no master
    tape: Box<Tape>,
    trafo: Box<Trafo>,
    /// PROTEÇÃO DE PICO: a última coisa antes da saída (abaixo de -1 dBFS não age)
    peak: crate::limiter::PeakGuard,
    /// MONO e GRAVE MONO do master
    mono: crate::mono::MasterMono,
    /// VOCODER no synth; `mic` guarda a voz do bloco atual (entrada da interface)
    vocoder: Box<Vocoder>,
    mic: Vec<f32>,
    mic_on: bool,
    mic_input: u8,
    mic_gain: f32,
    pedal: bool,
    synth_pedal_held: [bool; 128],
    bpm: f32,
    /// erros seguidos no áudio (ver `kve_render`): no limite o motor se cala
    pub render_faults: u32,
    /// amostras que faltam para o motor calado tentar de novo (ver `render_guarded`)
    pub render_espera: u32,
    /// luzes do STAGE e visores da BOUTIQUE
    pub visores: crate::visores::Visores,
    /// testes: força um erro no render
    #[cfg(test)]
    pub test_panic: bool,
}

impl KvEngine {
    pub fn new(sample_rate: f32) -> Self {
        let fx = [0, 1, 2, 3, 4, 5, 6, 7, 8].map(|_| Box::new(KvFx::new(sample_rate)));
        let mut e = Self {
            shared: std::sync::Arc::new(Shared::new()),
            sample_rate,
            arp_ritmo: [0, -1, -1, -1],
            arp_passos: [8, 0, 0, 0],
            arp_grupo: false,
            piano: KvPiano::new(sample_rate),
            ep: Box::new(KvEp::new(sample_rate)),
            ep_rec: [0, 1, 2, 3, 4, 5].map(|_| {
                let mut p = KvPiano::new(sample_rate);
                p.str_res = false;
                p.resonance = 0.0;
                p.soundboard = 0.0;
                p.pedal_noise = 0.0;
                p
            }),
            ep_tone: Box::new(EpTone::new(sample_rate)),
            ep_buf: [vec![0.0; 4096], vec![0.0; 4096]],
            clav: Box::new(KvClav::new(sample_rate)),
            cp: Box::new({
                // Acústicos 2 na cauda e no armário com os botões do piano de amostras (padrões)
                let mut c = KvCp::new(sample_rate);
                c.simpatia = 0.5;
                c.duplex = 0.5;
                c.tampo = 0.3;
                c.ruido_pedal = 0.5;
                c.ruido_tecla = 0.5;
                c.meio_pedal = true;
                c
            }),
            piano_model: 0,
            pno_temper: 0,
            pno_tom: 0,
            pno_scala: [0.0; 12],
            b3: Box::new(KvOrgan::new(sample_rate)),
            va: Box::new(KvSynth::new(sample_rate)),
            syn_l: [0, 1, 2].map(|_| Box::new(KvSynth::new(sample_rate))),
            fm_l: [0, 1, 2].map(|_| Box::new(KvFm::new(sample_rate))),
            fm_mode_l: [false; 3],
            b3_b: Box::new(KvOrgan::new(sample_rate)),
            piano_b: KvPiano::new(sample_rate),
            syn_smp: [0, 1, 2, 3].map(|_| {
                // tocador de amostras sem nada de piano (ressonância, ruído de pedal, tampo)
                let mut p = KvPiano::new(sample_rate);
                p.str_res = false;
                p.resonance = 0.0;
                p.pedal_noise = 0.0;
                p.release_noise = 0.0;
                p.soundboard = 0.0;
                p
            }),
            syn_smp_on: [0, 1, 2, 3].map(|_| std::sync::atomic::AtomicBool::new(false)),
            layer_on: [[true, false, false, false]; 3],
            layer_gain: [[1.0; 4]; 3],
            layer_smooth: [[1.0, 0.0, 0.0, 0.0]; 3],
            layer_seg_a: [[1.0, 0.0, 0.0, 0.0]; 3],
            layer_pos: 0,
            work: [0, 1, 2].map(|_| SecWork::new()),
            pool: crate::pool::Pool::new(crate::pool::default_workers()),
            key_zone: [[21, 108]; 3],
            fx_layers: [false; 3],
            mod_trig: [false; 9],
            amp_x: [0, 1, 2, 3, 4].map(|_| Box::new(AmpSim::new(sample_rate))),
            warm_x: [0, 1, 2, 3, 4].map(|_| Box::new(Warmth::new(sample_rate))),
            transpose: 0,
            solo: 0,
            master_fx_on: true,
            fx_all_on: true,
            org_ctx_b: false,
            panic_seen: 0.0,
            fm: Box::new(KvFm::new(sample_rate)),
            fm_mode: false,
            fx,
            lat_src: std::array::from_fn(|_| std::array::from_fn(|_| crate::latcomp::LatComp::new(sample_rate))),
            lat_chain: std::array::from_fn(|_| crate::latcomp::LatComp::new(sample_rate)),
            lat_src_d: [[0; 4]; 3],
            lat_chain_d: [0; 9],
            os_level: 0,
            os_target: 0,
            os_gain: 1.0,
            os_started: false,
            os_hold: 0,
            sec: [Section::new(), Section::new(), Section::new()],
            master_gain: 1.0,
            out_boost: 1.0,
            realismo: 0.0,
            corpo: crate::corpo::Corpo::new(sample_rate),
            master_smooth: 1.0,
            midi_multi: false,
            midi_ch: [1, 2, 3],
            event_ch: 0,
            accept: [true; 4],
            expression: 1.0,
            warm: [0, 1, 2, 3].map(|_| Box::new(Warmth::new(sample_rate))),
            amp: [0, 1, 2].map(|_| Box::new(AmpSim::new(sample_rate))),
            body: [0, 1].map(|_| Box::new(crate::irconv::IrSlot::new(sample_rate))),
            body_mix: 0.5,
            tape: Box::new(Tape::new(sample_rate)),
            trafo: Box::new(Trafo::new(sample_rate)),
            peak: crate::limiter::PeakGuard::new(sample_rate),
            mono: crate::mono::MasterMono::new(sample_rate),
            vocoder: Box::new(Vocoder::new(sample_rate)),
            mic: vec![0.0; 4096],
            mic_on: false,
            mic_input: 0,
            mic_gain: 1.0,
            pedal: false,
            synth_pedal_held: [false; 128],
            bpm: 120.0,
            render_faults: 0,
            render_espera: 0,
            visores: crate::visores::Visores::new(sample_rate),
            #[cfg(test)]
            test_panic: false,
        };
        e.apply_params();
        e.simd_do_ambiente();
        e
    }

    /// Caminho comum abre no piano; "EPn|caminho" abre a gravação do piano elétrico do modelo n
    /// (1 Rhodes Mk1, 2 Suitcase, 3 Wurlitzer, 4 Clavinet, 5 Yamaha CP-70, 6 CP-80).
    pub fn load_piano(&self, path: &Path) {
        let s = path.to_string_lossy();
        if let Some(rest) = s.strip_prefix("PB|") {
            self.piano_b.load(Path::new(rest));
            return;
        }
        // "SL1|caminho".."SL4|caminho": amostra Nord na camada A/B/C/D do synth ("SLn|" vazio tira)
        for (i, tag) in ["SL1|", "SL2|", "SL3|", "SL4|"].iter().enumerate() {
            if let Some(rest) = s.strip_prefix(tag) {
                let rest = rest.trim();
                if !rest.is_empty() {
                    self.syn_smp[i].load(Path::new(rest));
                }
                self.syn_smp_on[i].store(!rest.is_empty(), Ordering::Release);
                return;
            }
        }
        if let Some((tag, rest)) = s.split_once('|') {
            if let Some(i) = tag.strip_prefix("EP").and_then(|m| m.parse::<u8>().ok()).and_then(ep_rec_slot) {
                self.ep_rec[i].load(Path::new(rest));
                return;
            }
        }
        self.piano.load(path);
    }

    /// A camada `l` do synth (0 = A) toca uma amostra Nord agora?
    fn smp_live(&self, l: usize) -> bool {
        self.syn_smp_on[l].load(Ordering::Acquire) && self.syn_smp[l].current_loaded()
    }

    /// Estado da amostra Nord da camada `l` do synth (0 = A): como `piano_status`.
    pub fn synth_sample_status(&self, l: usize) -> i32 {
        self.syn_smp[l.min(3)].status()
    }

    /// Estado da gravação de piano elétrico n (0 Mk1, 1 Suitcase, 2 Wurlitzer, 3 CP-70, 4 CP-80, 5 Clavinet;
    /// `ep_rec_slot` dá n a partir do modelo).
    pub fn ep_rec_status(&self, n: usize) -> i32 {
        self.ep_rec[n.min(EP_REC_SLOTS - 1)].status()
    }

    /// Gravação que toca agora (modelo 1..6 com arquivo carregado).
    fn ep_rec_index(&self) -> Option<usize> {
        ep_rec_slot(self.piano_model).filter(|&i| self.ep_rec[i].current_loaded())
    }

    pub fn piano_status(&self) -> i32 {
        self.piano.status()
    }

    /// Estado do piano da camada B (aberto com "PB|caminho"): como `piano_status`.
    pub fn piano_b_status(&self) -> i32 {
        self.piano_b.status()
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
        // a VAGA do arpejo entra antes dos passos dela: é o aviso de que o desenho de agora ainda toca
        for l in 0..4 {
            let i = X_ARP_MAIS + l * ARP_MAIS_N + 3 * ARP_N + 12;
            if self.shared.dirty[i / 64].load(Ordering::Acquire) >> (i % 64) & 1 != 0 {
                self.apply(i, self.shared.get(i));
            }
        }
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

    /// RITMO e PASSOS do arpejo em cada camada do synth.
    fn arp_ritmos(&mut self) {
        let (r, p) = (self.arp_ritmo, self.arp_passos);
        for l in 0..4 {
            let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
            let g = self.arp_grupo;
            s.set_arp_pattern(if g || r[l] < 0 { r[0] } else { r[l] } as u8);
            s.arp_plen = if g || p[l] == 0 { p[0] } else { p[l] };
        }
    }

    fn swap_syn(&mut self, l: usize) {
        std::mem::swap(&mut self.va, &mut self.syn_l[l]);
        std::mem::swap(&mut self.fm, &mut self.fm_l[l]);
        std::mem::swap(&mut self.fm_mode, &mut self.fm_mode_l[l]);
    }

    /// Valor de um parâmetro do órgão na camada em edição (A = principal, B = bloco OrgB).
    fn org_get(&self, main: usize) -> f32 {
        if self.org_ctx_b {
            if let Some(k) = ORG_LAYER_IDX.iter().position(|&x| x == main) {
                return self.shared.get(E_ORG_B + k);
            }
        }
        self.shared.get(main)
    }

    fn apply(&mut self, i: usize, v: f32) {
        if i == X_OVERSAMPLE {
            // tocando, a troca espera o volume descer (render_add); antes do 1º bloco vale na hora
            self.os_target = v.round().clamp(0.0, 2.0) as u8;
            if !self.os_started {
                self.set_oversample(self.os_target);
            }
            return;
        }
        if self.arp_grupo {
            if let Some((l, j)) = arp_lugar(i) {
                if l > 0 {
                    return;
                }
                for m in 1..4 {
                    self.apply_other(arp_indice(m, j), v);
                }
            }
        }
        self.apply_other(i, v);
    }

    /// GROUP ligado ou desligado: B, C e D recebem o arpejo da camada A ou voltam ao delas.
    fn arp_todas(&mut self) {
        for l in 1..4 {
            for j in 0..ARP_CAMADA_N {
                let v = self.shared.get(arp_indice(if self.arp_grupo { 0 } else { l }, j));
                self.apply_other(arp_indice(l, j), v);
            }
        }
        self.arp_ritmos();
    }

    /// Quantas vozes do synth (e contas dos efeitos) são calculadas juntas em SIMD: 8 com AVX2, 4 sem.
    /// O motor já nasce com o melhor do processador; o som é igual, bit a bit, com 0 (uma por vez), 4
    /// e 8. Devolve o que vai ser usado mesmo (8 sem AVX2 vira 4; fora do x86-64, 0).
    pub fn set_simd(&mut self, vozes: u8) -> u8 {
        #[cfg(target_arch = "x86_64")]
        let v = match vozes {
            0 => 0,
            8.. if std::arch::is_x86_feature_detected!("avx2") => 8,
            _ => 4,
        };
        #[cfg(not(target_arch = "x86_64"))]
        let v = 0 * vozes;
        for s in std::iter::once(&mut *self.va).chain(self.syn_l.iter_mut().map(|b| &mut **b)) {
            s.simd = v;
        }
        for f in self.fx.iter_mut() {
            f.simd = v;
        }
        for a in self.amp.iter_mut().chain(self.amp_x.iter_mut()) {
            a.simd = v;
        }
        for w in self.warm.iter_mut().chain(self.warm_x.iter_mut()) {
            w.simd = v;
        }
        self.tape.simd = v;
        self.vocoder.simd = v;
        diag::SIMD.store(v, Ordering::Relaxed);
        v
    }

    /// Só nas ferramentas de teste: troca as funções da biblioteca C por polinômios (mais leve, mas o som deixa de ser
    /// igual bit a bit).
    pub fn set_simd_rapido(&mut self, on: bool) {
        for s in std::iter::once(&mut *self.va).chain(self.syn_l.iter_mut().map(|b| &mut **b)) {
            s.simd_rapido = on;
        }
        for f in self.fx.iter_mut() {
            f.simd_rapido = on;
        }
        for a in self.amp.iter_mut().chain(self.amp_x.iter_mut()) {
            a.simd_rapido = on;
        }
        self.vocoder.simd_rapido = on;
    }

    /// Lê o KV_SIMD do ambiente (0, 4 ou 8 vozes por vez; sem ele, o melhor do processador).
    /// KV_SIMD_RAPIDO=1 liga `set_simd_rapido` (ferramentas de teste).
    pub fn simd_do_ambiente(&mut self) -> u8 {
        self.set_simd_rapido(std::env::var("KV_SIMD_RAPIDO").is_ok_and(|v| v.trim() == "1"));
        self.set_simd(std::env::var("KV_SIMD").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(8))
    }

    /// Amostras do synth feitas [uma voz por vez, em SIMD] desde o começo, com o SIMD ligado.
    pub fn simd_quadros(&self) -> [u64; 2] {
        let mut t = self.va.simd_quadros;
        for s in &self.syn_l {
            t[0] += s.simd_quadros[0];
            t[1] += s.simd_quadros[1];
        }
        t
    }

    /// Troca a SOBREAMOSTRAGEM em todo o motor (0 desligada, 1 econômica, 2 máxima).
    fn set_oversample(&mut self, lvl: u8) {
        self.os_level = lvl;
        {
            let on = lvl >= 1;
            self.va.oversample = lvl;
            for l in self.syn_l.iter_mut() {
                l.oversample = lvl;
            }
            self.b3.oversample = on;
            self.b3_b.oversample = on;
            self.fm.set_oversample(lvl);
            for f in self.fm_l.iter_mut() {
                f.set_oversample(lvl);
            }
        }
    }

    /// FORMA ESPECTRAL do FM-X da camada `l` (0 = A), com os 4 valores de agora.
    fn apply_fmx(&mut self, l: usize) {
        let b = X_FMX_BASE + l * FMX_N;
        let g = |k: usize| self.shared.get(b + k);
        let (forma, skirt, res, alvo) = (g(0).round() as u8, g(1).round() as u8, g(2), g(3).round() as u8);
        let f = if l == 0 { &mut self.fm } else { &mut self.fm_l[l - 1] };
        f.set_espectro(forma, skirt, res, alvo);
    }

    fn apply_other(&mut self, i: usize, v: f32) {
        if (X_FMX_BASE..NUM_PARAMS).contains(&i) {
            let l = (i - X_FMX_BASE) / FMX_N;
            self.apply_fmx(l);
            return;
        }
        if (X_RHODES_VAR..X_OUT_BOOST).contains(&i) {
            self.apply_ep_variant();
            return;
        }
        if (X_FM4_AA..X_RHODES_VAR).contains(&i) {
            let l = i - X_FM4_AA;
            let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
            s.fm4.anti_alias = v >= 0.5;
            return;
        }
        if (X_SYN3_BASE..X_FM4_AA).contains(&i) {
            let (l, k) = ((i - X_SYN3_BASE) / SYN3_N, (i - X_SYN3_BASE) % SYN3_N);
            let f = &mut if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] }.fm4;
            match k {
                0..=3 => f.level[k] = v.clamp(0.0, 1.0),
                4..=7 => f.ratio[k - 4] = v.clamp(0.0, 32.0),
                8..=11 => f.attack[k - 8] = v.clamp(0.0, 10.0),
                12..=15 => f.decay[k - 12] = v.clamp(0.0, 20.0),
                16..=19 => f.sustain[k - 16] = v.clamp(0.0, 1.0),
                _ => f.feedback = v.clamp(0.0, 1.0),
            }
            return;
        }
        if (X_SYN2_BASE..X_BODY_IR).contains(&i) {
            let (l, k) = ((i - X_SYN2_BASE) / SYN2_N, (i - X_SYN2_BASE) % SYN2_N);
            if l == 0 {
                self.apply_syn2(k, v);
            } else {
                self.swap_syn(l - 1);
                self.apply_syn2(k, v);
                self.swap_syn(l - 1);
            }
            return;
        }
        // camadas B/C do synth: o mesmo código da camada A, com a camada trocada de lugar
        for (l, base) in [(0usize, E_SYN_B), (1, E_SYN_C), (2, E_SYN_D)] {
            if (base..base + SYN_LAYER_IDX.len()).contains(&i) {
                self.swap_syn(l);
                self.apply_one(SYN_LAYER_IDX[i - base], v);
                self.swap_syn(l);
                return;
            }
        }
        if (E_ORG_B..E_ORG_B + ORG_LAYER_IDX.len()).contains(&i) {
            std::mem::swap(&mut self.b3, &mut self.b3_b);
            self.org_ctx_b = true;
            self.apply_one(ORG_LAYER_IDX[i - E_ORG_B], v);
            self.org_ctx_b = false;
            std::mem::swap(&mut self.b3, &mut self.b3_b);
            return;
        }
        self.apply_one(i, v);
        // o que vale para as duas camadas: Leslie e ajustes do órgão, toque e ajustes do piano,
        // e o synth inteiro para KB HOLD / ENVELOPE dos osciladores / roda
        let org_shared = matches!(i, P_ORG_ROT_ON | P_ORG_ROT_FAST | P_ORG_ROT_DRIVE)
            || matches!(i, E_LES_SLOW | E_LES_FAST | E_LES_ACCEL | E_LES_BALANCE | E_LES_MICS | X_LES_IR)
            || matches!(i, E_ORG_LEAK | E_ORG_PERC_LEVEL | E_ORG_PERC_DECAY);
        if org_shared {
            std::mem::swap(&mut self.b3, &mut self.b3_b);
            self.apply_one(i, v);
            std::mem::swap(&mut self.b3, &mut self.b3_b);
        }
        let pno_shared = (P_PNO_DYNCOMP..=P_PNO_RESONANCE).contains(&i)
            || matches!(i, E_PNO_RELEASE | E_PNO_REL_NOISE | E_PNO_SUSTAIN | E_PNO_WIDTH | E_PNO_BOARD);
        if pno_shared {
            std::mem::swap(&mut self.piano, &mut self.piano_b);
            self.apply_one(i, v);
            std::mem::swap(&mut self.piano, &mut self.piano_b);
        }
        // AMP e CALOR da seção valem também para as camadas que têm cadeia própria
        if let Some(s) = rig_section(i) {
            for (j, &(xs, _)) in XFX_LAYER.iter().enumerate() {
                if xs == s {
                    std::mem::swap(&mut self.amp[s], &mut self.amp_x[j]);
                    std::mem::swap(&mut self.warm[s], &mut self.warm_x[j]);
                    self.apply_one(i, v);
                    std::mem::swap(&mut self.amp[s], &mut self.amp_x[j]);
                    std::mem::swap(&mut self.warm[s], &mut self.warm_x[j]);
                }
            }
        }
    }

    /// Um ajuste do bloco dos clássicos (posição `k` em SYN2_PARAMS) no synth `va`.
    fn apply_syn2(&mut self, k: usize, v: f32) {
        let s = &mut self.va;
        let on = v >= 0.5;
        let idx = v.round() as i32;
        match SYN2_PARAMS[k].name {
            "UniDetune" => s.uni_detune = v,
            "FEnvOn" => s.fenv_own = on,
            "FEnvAttack" => s.fenv_attack = v,
            "FEnvDecay" => s.fenv_decay = v,
            "FEnvSustain" => s.fenv_sustain = v,
            "FEnvRelease" => s.fenv_release = v,
            "FEnvInvertOn" => s.fenv_invert = on,
            "KeyTrack" => s.key_track = v,
            "VelAmp" => s.vel_amp = v,
            "VelFilter" => s.vel_filter = v,
            "EnvOscCtrl" => s.env_ctrl = v,
            "Osc2Level" => s.osc2_level = v,
            "Osc2Waveform" => {
                s.osc2_wave = match idx {
                    1 => ksyn::Osc2Wave::Pulse,
                    2 => ksyn::Osc2Wave::Triangle,
                    3 => ksyn::Osc2Wave::Sine,
                    4 => ksyn::Osc2Wave::Ring,
                    _ => ksyn::Osc2Wave::Saw,
                }
            }
            "Osc2Pitch" => s.osc2_semis = v,
            "Osc2Detune" => s.osc2_cents = v,
            "SubLevel" => s.sub_level = v,
            "NoiseLevel" => s.noise_level = v,
            "RingDepth" => s.ring_depth = v,
            "RingSpeed" => s.ring_speed = v,
            "RingEnv" => s.ring_env = v,
            "HpCutoff" => s.hp_cutoff = v,
            "HpRes" => s.hp_res = v,
            "GlideMode" => s.glide_legato_only = on,
            "NotePrioMode" => {
                s.priority = match idx {
                    1 => ksyn::Priority::Low,
                    2 => ksyn::Priority::High,
                    _ => ksyn::Priority::Last,
                }
            }
            "Accent" => s.accent = v,
            "FilterDrive" => s.drive = v,
            "FineTune" => s.fine_cents = v,
            "ArpSyncMode" => s.arp_sync = idx.clamp(0, crate::synth::ARP_SYNC_MAX as i32) as u8,
            n if n.starts_with("Morph") => {
                let src = if n.starts_with("MorphWheel") { 0 } else if n.starts_with("MorphAt") { 1 } else { 2 };
                let d = match n.trim_start_matches("MorphWheel").trim_start_matches("MorphAt").trim_start_matches("MorphPedal") {
                    "Cutoff" => ksyn::MORPH_CUTOFF,
                    "Res" => ksyn::MORPH_RES,
                    "Ctrl" => ksyn::MORPH_CTRL,
                    "FEnv" => ksyn::MORPH_FENV,
                    "Lfo" => ksyn::MORPH_LFO,
                    _ => ksyn::MORPH_VOL,
                };
                s.morph[src][d] = v;
            }
            _ => {}
        }
    }

    fn apply_one(&mut self, i: usize, v: f32) {
        let on = v >= 0.5;
        let idx = v.round() as i32;
        match i {
            x if (E_AMP_BASE..E_AMP_BASE + 3 * AMP_STRIDE).contains(&x) => {
                let a = &mut self.amp[(x - E_AMP_BASE) / AMP_STRIDE];
                match (x - E_AMP_BASE) % AMP_STRIDE {
                    0 => a.on = on,
                    1 => a.pre = idx.clamp(0, 6) as u8,
                    2 => a.pre_drive = v,
                    3 => a.pre_tone = v,
                    4 => a.pre_mix = v,
                    5 => a.cab = idx.clamp(0, 6) as u8,
                    6 => a.amp_gain = v,
                    7 => a.cab_mix = v,
                    8 => a.mic = idx.clamp(0, 3) as u8,
                    9 => a.mic_pos = v,
                    10 => a.mic_mix = v,
                    _ => a.level_db = v,
                }
                a.update();
            }
            E_TAPE_ON => self.tape.on = on,
            E_TAPE_SPEED => {
                self.tape.ips30 = on;
                self.tape.update();
            }
            E_TAPE_DRIVE => {
                self.tape.drive_db = v;
                self.tape.update();
            }
            E_TAPE_MIX => self.tape.mix = v,
            E_VOC_ON => self.vocoder.on = on,
            E_VOC_SOURCE => self.vocoder.mic = on,
            E_VOC_VOWEL => self.vocoder.vowel = v,
            E_VOC_BANDS => {
                self.vocoder.bands = idx.clamp(8, 20) as usize;
                self.vocoder.update();
            }
            E_VOC_FORMANT => self.vocoder.formant = v,
            E_VOC_SIB => self.vocoder.sibilance = v,
            E_VOC_RESPONSE => {
                self.vocoder.response = v;
                self.vocoder.update();
            }
            E_VOC_MIX => self.vocoder.mix = v,
            E_SYN_POLY => {
                let n = idx.clamp(1, 16) as usize;
                self.va.max_voices = n;
                self.fm.max_voices = n;
                // as camadas B a D seguem a mesma POLIFONIA (antes ficavam sempre em 12)
                for l in 0..3 {
                    self.syn_l[l].max_voices = n;
                    self.fm_l[l].max_voices = n;
                }
            }
            E_MIDI_MULTI => self.midi_multi = on,
            P_TRANSPOSE => self.transpose = idx.clamp(-12, 12),
            P_SOLO => {
                self.solo = idx.clamp(0, 7) as u8;
                for s in 0..3 {
                    if !self.audible(s) {
                        self.all_notes_off(s);
                    } else {
                        self.sec[s].sleeping = false;
                    }
                }
            }
            P_MASTER_FX_ON => self.master_fx_on = on,
            E_FX_ALL_ON => self.fx_all_on = on,
            E_ARP_HOLD => {
                self.va.set_arp_hold(on);
                for l in self.syn_l.iter_mut() {
                    l.set_arp_hold(on);
                }
            }
            E_SYN_FILTER_HQ => {
                // 0 LEVE, 1 ALTA, 2 FIEL (os programas de antes só têm 0 e 1)
                let fiel = v >= 1.5;
                self.va.filter_hq = on;
                self.va.filter_fiel = fiel;
                for l in self.syn_l.iter_mut() {
                    l.filter_hq = on;
                    l.filter_fiel = fiel;
                }
            }
            E_OSC_ENV_ON => {
                self.va.osc_env_on = on;
                for l in self.syn_l.iter_mut() {
                    l.osc_env_on = on;
                }
            }
            E_PANIC => {
                if v != self.panic_seen {
                    self.panic_seen = v;
                    self.panic();
                }
            }
            E_TEMPO => {
                self.bpm = v.clamp(30.0, 300.0);
                self.va.tempo = self.bpm;
                for l in 0..3 {
                    self.syn_l[l].tempo = self.bpm;
                }
            }
            x if (E_LAYER_ON..E_LAYER_ON + 9).contains(&x) => {
                let (s, l) = ((x - E_LAYER_ON) / 3, (x - E_LAYER_ON) % 3);
                if self.layer_on[s][l] && !on {
                    self.layer_notes_off(s, l);
                }
                self.layer_on[s][l] = on;
                if on {
                    self.sec[s].sleeping = false;
                    self.sec[s].quiet_frames = 0;
                }
            }
            x if (E_LAYER_GAIN..E_LAYER_GAIN + 9).contains(&x) => {
                self.layer_gain[(x - E_LAYER_GAIN) / 3][(x - E_LAYER_GAIN) % 3] = v.clamp(0.0, 1.5);
            }
            X_SYN_D_ON => {
                if self.layer_on[SEC_SYNTH][3] && !on {
                    self.layer_notes_off(SEC_SYNTH, 3);
                }
                self.layer_on[SEC_SYNTH][3] = on;
                if on {
                    self.sec[SEC_SYNTH].sleeping = false;
                    self.sec[SEC_SYNTH].quiet_frames = 0;
                }
            }
            X_SYN_D_GAIN => self.layer_gain[SEC_SYNTH][3] = v.clamp(0.0, 1.5),
            x if (X_KEY_BASE..X_KEY_BASE + 6).contains(&x) => {
                let (s, hi) = ((x - X_KEY_BASE) / 2, (x - X_KEY_BASE) % 2);
                self.key_zone[s][hi] = idx.clamp(0, 127) as u8;
            }
            x if (X_FX_LAYERS..X_FX_LAYERS + 3).contains(&x) => self.fx_layers[x - X_FX_LAYERS] = on,
            X_ARP_PATTERN => {
                self.arp_ritmo[0] = idx.clamp(0, i32::from(crate::synth::ARP_DESENHO)) as i8;
                self.arp_ritmos();
            }
            X_ARP_PLEN => {
                self.arp_passos[0] = idx.clamp(1, crate::synth::ARP_PASSOS as i32) as u8;
                self.arp_ritmos();
            }
            X_ARP_GROUP => {
                self.arp_grupo = on;
                self.arp_todas();
            }
            X_PNO_TEMPER => {
                self.pno_temper = idx.clamp(0, TEMPERAMENTOS.len() as i32) as u8;
                self.cp_temper();
            }
            X_PNO_TEMPER_TOM => {
                self.pno_tom = idx.clamp(0, 11) as u8;
                self.cp_temper();
            }
            x if (X_PNO_TEMPER_CENTS..X_PNO_TAMPA).contains(&x) => {
                self.pno_scala[x - X_PNO_TEMPER_CENTS] = v;
                if usize::from(self.pno_temper) == TEMPERAMENTOS.len() {
                    self.cp_temper();
                }
            }
            X_PNO_TAMPA => self.cp.tampa = v.clamp(0.0, 1.0),
            X_PNO_MIC => self.cp.mic = idx.clamp(0, 2) as u8,
            X_PNO_IDADE => {
                self.cp.idade = v.clamp(0.0, 1.0);
                self.cp.afina_cordas();
            }
            X_PNO_NOTA_TECLA => {}
            x if (X_PNO_NOTA_DB..X_PNO_NOTA_CENTS).contains(&x) => self.cp.nota_db[x - X_PNO_NOTA_DB] = v,
            x if (X_PNO_NOTA_CENTS..X_PNO_NOTA_DUREZA).contains(&x) => {
                let k = x - X_PNO_NOTA_CENTS;
                self.cp.nota_cents[k] = v;
                self.cp.afina_corda(k);
            }
            x if (X_PNO_NOTA_DUREZA..X_PNO_ELET_VOZ).contains(&x) => self.cp.nota_dureza[x - X_PNO_NOTA_DUREZA] = v,
            X_PNO_ELET_VOZ => self.cp.voz_elet = idx.clamp(0, crate::cp::ELET_VOZES as i32 - 1) as u8,
            x if (X_VCO_BASE..X_FMX_BASE).contains(&x) => {
                let (l, k) = ((x - X_VCO_BASE) / VCO_N, (x - X_VCO_BASE) % VCO_N);
                let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
                match k {
                    0 => s.vco.saw = v.clamp(0.0, 1.0),
                    1 => s.vco.pulse = v.clamp(0.0, 1.0),
                    _ => s.env_lfo_trig = v >= 0.5,
                }
            }
            x if (X_MOOG_BASE..X_VCO_BASE).contains(&x) => {
                let (l, k) = ((x - X_MOOG_BASE) / MOOG_N, (x - X_MOOG_BASE) % MOOG_N);
                let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
                match k {
                    0 => s.osc3_level = v.clamp(0.0, 1.0),
                    1 => {
                        s.osc3_wave = match v.round() as i32 {
                            1 => ksyn::Osc2Wave::Pulse,
                            2 => ksyn::Osc2Wave::Triangle,
                            3 => ksyn::Osc2Wave::Sine,
                            _ => ksyn::Osc2Wave::Saw,
                        }
                    }
                    2 => s.osc3_semis = v.clamp(-24.0, 24.0),
                    3 => s.osc3_cents = v.clamp(-50.0, 50.0),
                    4 => s.ladder_slope = v.round().clamp(0.0, 3.0) as u8,
                    _ => s.overload = v.clamp(0.0, 1.0),
                }
            }
            X_MASTER_MONO => self.mono.mono = v,
            X_MASTER_GRAVE_MONO => self.mono.grave_hz = v,
            X_SYN_TOLER => {
                self.va.tolerancia = v.clamp(0.0, 1.0);
                for l in self.syn_l.iter_mut() {
                    l.tolerancia = v.clamp(0.0, 1.0);
                }
            }
            // faixas fechadas: um parâmetro novo no fim da tabela não cai aqui por engano (cairia
            // numa camada que não existe e o motor se calava)
            x if (X_ARP_MAIS..X_ARP_GROUP).contains(&x) => {
                let (l, k) = ((x - X_ARP_MAIS) / ARP_MAIS_N, (x - X_ARP_MAIS) % ARP_MAIS_N);
                let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
                match (k / ARP_N, k % ARP_N) {
                    (0, p) => s.arp_desenho[ARP_N + p].set_notas(v),
                    (1, p) => s.arp_desenho[ARP_N + p].set_forma(v),
                    (2, p) => s.arp_desenho[ARP_N + p].set_extra(v),
                    _ => s.set_arp_mais(k - 3 * ARP_N, v),
                }
            }
            x if (X_ARP_CAMADA..X_ARP_MAIS).contains(&x) => {
                let l = 1 + (x - X_ARP_CAMADA) / 2;
                if (x - X_ARP_CAMADA) % 2 == 0 {
                    self.arp_ritmo[l] = idx.clamp(-1, i32::from(crate::synth::ARP_DESENHO)) as i8;
                } else {
                    self.arp_passos[l] = idx.clamp(0, crate::synth::ARP_PASSOS as i32) as u8;
                }
                self.arp_ritmos();
            }
            X_MIC_INPUT => self.mic_input = v.round().clamp(0.0, 2.0) as u8,
            X_MIC_GAIN => self.mic_gain = 10f32.powf(v.clamp(0.0, 24.0) / 20.0),
            X_VIB_DELAY => {
                let d = v.clamp(0.0, 3.0);
                self.va.vib_delay = d;
                for l in self.syn_l.iter_mut() {
                    l.vib_delay = d;
                }
            }
            x if (X_CAB_IR..X_CAB_IR + 3).contains(&x) => {
                let a = &mut self.amp[x - X_CAB_IR];
                a.cab_ir = v.round().max(0.0) as usize;
                a.update();
            }
            X_LES_IR => self.b3.set_leslie_ir(v.round().max(0.0) as usize),
            X_BODY_IR => {
                let i = v.round().max(0.0) as usize;
                let key = (i >= 2).then_some(crate::irconv::IrKey::File(crate::irconv::IrKind::Body, i - 1));
                for b in self.body.iter_mut() {
                    b.set(key);
                }
            }
            X_BODY_MIX => self.body_mix = v.clamp(0.0, 1.0),
            x if (X_XFX_BASE..X_IR_BASE).contains(&x) => {
                let c = 4 + (x - X_XFX_BASE) / FX_STRIDE;
                self.apply_fx(c, (x - X_XFX_BASE) % FX_STRIDE);
            }
            x if (E_MIDI_CH_BASE..E_MIDI_CH_BASE + 3).contains(&x) => self.midi_ch[x - E_MIDI_CH_BASE] = idx.clamp(1, 16) as u8,
            x if (E_ACCEPT_SUS..=E_ACCEPT_EXPR).contains(&x) => {
                let era = std::mem::replace(&mut self.accept[x - E_ACCEPT_SUS], on);
                // deixou de aceitar: solta o que estava pisado ou puxado. O gesto de soltar não vai mais
                // chegar, e o pedal ou o bend ficavam presos (achado pelo `kv-golden sujeira`)
                match x {
                    E_ACCEPT_EXPR if !on => self.expression = 1.0,
                    E_ACCEPT_SUS if era && !on => self.aplica_cc(64, 0),
                    E_ACCEPT_PBMOD if era && !on => {
                        self.aplica_bend(0.0);
                        // (a aftertouch usa o mesmo vibrato: só mexe se a roda estava levantada)
                        if self.va.morph_src[0] != 0.0 {
                            self.aplica_cc(1, 0);
                        }
                    }
                    E_ACCEPT_AT if era && !on && self.va.morph_src[1] != 0.0 => self.aftertouch(0.0),
                    _ => {}
                }
            }
            E_TRAFO_ON => self.trafo.on = on,
            E_TRAFO_DRIVE => {
                self.trafo.drive_db = v;
                self.trafo.update();
            }
            P_MASTER_GAIN => self.master_gain = v,
            x if (X_ARP_DES..X_ARP_CAMADA).contains(&x) => {
                let (l, k) = ((x - X_ARP_DES) / ARP_DES_N, (x - X_ARP_DES) % ARP_DES_N);
                let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
                match (k / ARP_N, k % ARP_N) {
                    (0, p) => s.arp_desenho[p].set_notas(v),
                    (1, p) => s.arp_desenho[p].set_forma(v),
                    (2, p) => s.arp_desenho[p].set_extra(v),
                    (_, 0) => s.arp_zigzag = on,
                    (_, 1) => s.set_arp_dureza(v),
                    _ => s.arp_poly_dir = idx.clamp(0, 3) as u8,
                }
            }
            X_REALISMO => {
                self.realismo = v.clamp(0.0, 1.0);
                self.corpo.amount = self.realismo;
                self.va.realismo = self.realismo;
                self.b3.set_realismo(self.realismo);
                self.b3_b.set_realismo(self.realismo);
                self.clav.realismo = self.realismo;
                self.cp.realismo = self.realismo;
                self.piano.realismo = self.realismo;
                self.piano_b.realismo = self.realismo;
                for r in self.ep_rec.iter_mut() {
                    r.realismo = self.realismo;
                }
                for s in self.syn_l.iter_mut() {
                    s.realismo = self.realismo;
                }
                self.apply_cp_model();
                self.apply_ep_variant();
            }
            X_OUT_BOOST => self.out_boost = 10f32.powf(v.clamp(0.0, 18.0) / 20.0),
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
                    self.b3.all_notes_off();
                }
                self.b3.set_model(m);
            }
            x if (P_ORG_DRAWBAR1..P_ORG_DRAWBAR1 + 9).contains(&x) => {
                self.b3.drawbars[x - P_ORG_DRAWBAR1] = v.clamp(0.0, 8.0);
            }
            P_ORG_PERC_ON => {
                self.b3.percussion = on;
            }
            P_ORG_PERC_THIRD => {
                self.b3.perc_third = on;
            }
            P_ORG_PERC_FAST => {
                self.b3.perc_fast = on;
            }
            P_ORG_PERC_SOFT => {
                self.b3.perc_soft = on;
            }
            P_ORG_VIB_ON | P_ORG_VIB_TYPE => {
                let on = self.org_get(P_ORG_VIB_ON) >= 0.5;
                let t = self.org_get(P_ORG_VIB_TYPE).round() as i32;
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
                self.b3.rotary = on;
            }
            P_ORG_ROT_FAST => {
                self.b3.rotary_fast = on;
            }
            P_ORG_ROT_DRIVE => {
                self.b3.drive = v;
            }
            P_ORG_CLICK => {
                self.b3.click = v;
            }
            P_ORG_WARMTH => self.warm[SEC_ORGAN].amount = v,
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
                    8 => ksyn::Engine::Fm4,
                    9 => ksyn::Engine::RingAm,
                    10 => ksyn::Engine::Dco,
                    11 => ksyn::Engine::Ppg,
                    12 => ksyn::Engine::Vector,
                    13 => ksyn::Engine::La,
                    14 => ksyn::Engine::Ipd,
                    15 => ksyn::Engine::Ensemble,
                    16 => ksyn::Engine::Formant,
                    17 => ksyn::Engine::FilterBank,
                    18 => ksyn::Engine::Coupled,
                    19 => ksyn::Engine::Noise,
                    20 => ksyn::Engine::Resynth,
                    21 => ksyn::Engine::VcoSub,
                    22 => ksyn::Engine::Vpm,
                    _ => ksyn::Engine::Analog,
                };
                if eng != self.va.engine {
                    self.va.all_notes_off();
                }
                self.va.engine = eng;
            }
            P_SYN_WAVE => {
                self.va.wave = match idx {
                    1 => ksyn::Wave::SuperSaw,
                    2 => ksyn::Wave::Pulse,
                    3 => ksyn::Wave::Triangle,
                    4 => ksyn::Wave::Sine,
                    5 => ksyn::Wave::ESaw,
                    6 => ksyn::Wave::ESquare,
                    _ => ksyn::Wave::Saw,
                };
            }
            P_SYN_WAVETABLE => {
                self.va.table = idx.clamp(0, 127) as usize;
            }
            P_SYN_OSC_CTRL => {
                // um botão, quatro funções, como o OSC CTRL do Nord
                self.va.osc_ctrl = v;
            }
            P_SYN_PITCH => {
                self.va.pitch_semis = v;
            }
            P_SYN_OSC_ENV => {
                self.va.osc_env = v;
            }
            P_SYN_FILTER_ON => {
                self.va.filter_on = on;
            }
            P_SYN_FILTER_TYPE => {
                self.va.filter = match idx {
                    0 => ksyn::Filter::Lp12,
                    2 => ksyn::Filter::Ladder,
                    3 => ksyn::Filter::BandPass,
                    4 => ksyn::Filter::HighPass,
                    5 => ksyn::Filter::Sem,
                    6 => ksyn::Filter::Ir3109,
                    7 => ksyn::Filter::Ms20,
                    8 => ksyn::Filter::Cs80,
                    9 => ksyn::Filter::Ssm,
                    10 => ksyn::Filter::Cem,
                    11 => ksyn::Filter::Diode,
                    12 => ksyn::Filter::Arp,
                    13 => ksyn::Filter::Digital,
                    _ => ksyn::Filter::Lp24,
                };
            }
            P_SYN_CUTOFF => {
                self.va.cutoff = v;
            }
            P_SYN_RES => {
                self.va.resonance = v;
            }
            P_SYN_FENV => {
                self.va.filter_env = v;
            }
            P_SYN_ATTACK => {
                self.va.attack = v;
            }
            P_SYN_DECAY => {
                self.va.decay = v;
            }
            P_SYN_SUSTAIN => {
                self.va.sustain = v;
            }
            P_SYN_RELEASE => {
                self.va.release = v;
            }
            P_SYN_VOICE => {
                self.va.mono = idx >= 1;
                self.va.legato = idx == 2;
                self.va.duo = idx == 3;
            }
            P_SYN_GLIDE => {
                self.va.glide = v;
            }
            P_SYN_UNISON => {
                self.va.unison = idx.clamp(0, 3) as u8;
            }
            P_SYN_LFO_SHAPE => {
                self.va.lfo_shape = match idx {
                    1 => ksyn::LfoShape::SawUp,
                    2 => ksyn::LfoShape::Square,
                    3 => ksyn::LfoShape::SampleHold,
                    4 => ksyn::LfoShape::SawDown,
                    _ => ksyn::LfoShape::Triangle,
                };
            }
            P_SYN_LFO_RATE => {
                self.va.lfo_rate = v;
            }
            P_SYN_LFO_AMT => {
                self.va.lfo_amount = v;
            }
            P_SYN_LFO_DEST => {
                self.va.lfo_dest = match idx {
                    0 => ksyn::LfoDest::Cutoff,
                    1 => ksyn::LfoDest::Pitch,
                    2 => ksyn::LfoDest::OscCtrl,
                    _ => ksyn::LfoDest::Off,
                };
            }
            P_SYN_VIB_MODE => {
                self.va.vibrato = match idx {
                    1 => ksyn::Vibrato::On,
                    2 => ksyn::Vibrato::Delay,
                    3..=5 => ksyn::Vibrato::Ctrl,
                    _ => ksyn::Vibrato::Off,
                };
            }
            P_SYN_VIB_RATE => {
                self.va.vib_rate = v;
            }
            P_SYN_VIB_DEPTH => {
                self.va.vib_depth = v;
            }
            P_SYN_ARP_MODE => {
                let a = ksyn::Arp::do_valor(idx);
                if a != self.va.arp {
                    self.va.all_notes_off();
                    self.fm.solta(None);
                }
                self.va.arp = a;
            }
            P_SYN_ARP_RANGE => {
                self.va.arp_range = v.clamp(1.0, 5.0);
            }
            P_SYN_ARP_RATE => {
                self.va.arp_bpm = v;
            }
            P_SYN_ANALOG => {
                self.va.analog = v;
            }
            P_PNO_TIMBRE => {
                self.piano.set_timbre(idx.clamp(0, 4) as u8);
                self.apply_ep_voicing();
            }
            P_PNO_MODEL => {
                self.piano_model = idx.clamp(0, 12) as u8;
                self.apply_cp_model();
                self.ep.set_model(match self.piano_model {
                    2 => EpModel::RhodesSuitcase,
                    3 => EpModel::Wurlitzer,
                    _ => EpModel::RhodesMk1,
                });
                self.apply_ep_variant();
            }
            P_PNO_DYNCOMP => self.piano.dyn_comp = idx.clamp(0, 3) as u8,
            P_PNO_TOUCH => self.piano.touch = idx.clamp(0, 2) as u8,
            P_PNO_STRRES => {
                self.piano.str_res = on;
                self.cp_acustico2();
            }
            P_PNO_SOFTREL => self.piano.soft_release = on,
            P_PNO_UNISON => self.piano.set_unison(idx.clamp(0, 3) as u8),
            P_PNO_PEDALNOISE => {
                self.piano.pedal_noise = v;
                self.cp_acustico2();
            }
            P_PNO_RESONANCE => {
                self.piano.resonance = v;
                self.cp_acustico2();
            }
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
                self.fm.algo_override = idx.clamp(0, crate::fm::ALGORITHMS.len() as i32) as u8;
                self.fm.update_algo();
            }
            P_SYN_WARMTH => self.warm[SEC_SYNTH].amount = v,
            E_PNO_RELEASE => self.piano.release = v,
            E_PNO_REL_NOISE => {
                self.piano.release_noise = v;
                self.cp_acustico2();
            }
            E_PNO_SUSTAIN => self.piano.sustain = v,
            E_PNO_WIDTH => self.piano.width = v,
            E_PNO_BOARD => {
                self.piano.soundboard = v;
                self.cp_acustico2();
            }
            E_CLAV_PICKUP => self.clav.pickup = idx.clamp(0, 3) as u8,
            E_CLAV_BRILLIANT => self.clav.tone[0] = on,
            E_CLAV_TREBLE => self.clav.tone[1] = on,
            E_CLAV_MEDIUM => self.clav.tone[2] = on,
            E_CLAV_SOFT => self.clav.tone[3] = on,
            E_CLAV_MUTE => self.clav.mute = v,
            E_PNO_WARMTH => self.warm[SEC_PIANO].amount = v,
            E_MASTER_WARMTH => {
                self.warm[FX_MASTER].amount = v;
                self.warm[FX_MASTER].character = 1;
            }
            E_PNO_WARM_CHAR => self.warm[SEC_PIANO].character = idx.clamp(0, 2) as u8,
            E_SYN_WARM_CHAR => self.warm[SEC_SYNTH].character = idx.clamp(0, 2) as u8,
            E_ORG_WARM_CHAR => self.warm[SEC_ORGAN].character = idx.clamp(0, 2) as u8,
            E_PNO_BASS_MONO => self.warm[SEC_PIANO].bass_mono = v,
            E_EP_HARD | E_EP_BARK => self.apply_ep_voicing(),
            E_EP_PICKUP => {
                self.ep.pickup = v;
                self.ep_tone.pickup = v;
                self.cp.pickup = v;
                self.cp.update_pre();
            }
            E_EP_BELL => {
                self.ep.bell = v;
                self.ep_tone.attack = v;
                self.apply_ep_voicing();
            }
            E_EP_SUSTAIN => {
                self.ep.sustain = v;
                self.cp.sustain = v;
                self.clav.sustain = v;
                for r in self.ep_rec.iter_mut() {
                    r.sustain = (0.4 + 1.2 * v).min(1.0);
                }
            }
            E_EP_BEAT => {
                self.ep.beat = v;
                self.cp.beat = v;
            }
            E_EP_DAMPER => {
                self.ep.damper = v;
                self.clav.damper = v;
                self.cp.damper = v;
                for r in self.ep_rec.iter_mut() {
                    r.release = v;
                }
            }
            E_EP_NOISE => {
                self.ep.noise_level = v;
                self.clav.noise_level = v;
                self.cp.noise_level = v;
                for r in self.ep_rec.iter_mut() {
                    r.release_noise = v;
                }
            }
            E_EP_BASS | E_EP_TREBLE => {
                self.ep.set_eq(self.shared.get(E_EP_BASS), self.shared.get(E_EP_TREBLE));
                self.cp.set_eq(self.shared.get(E_EP_BASS), self.shared.get(E_EP_TREBLE));
                self.ep_tone.bass_db = self.shared.get(E_EP_BASS);
                self.ep_tone.treble_db = self.shared.get(E_EP_TREBLE);
                self.ep_tone.update();
            }
            E_EP_VARIATION => {
                self.ep.variation = v;
                self.cp.variation = v;
            }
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
        let base = if chain < 4 { P_FX_BASE + chain * FX_STRIDE } else { X_XFX_BASE + (chain - 4) * FX_STRIDE };
        self.shared.get(base + k)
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
                        6 => Mod1::Lamp,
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
                        6 => Mod2::Detune,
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
                        6 => Amp::Pedal,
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
            FX_MOD_TRIG => self.mod_trig[c] = v >= 0.5,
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

    /// Temperamento e tom (Acústicos 3): o desvio de cada nota da oitava vai para a cauda e o armário.
    fn cp_temper(&mut self) {
        let t = usize::from(self.pno_temper);
        let tab = if t < TEMPERAMENTOS.len() { TEMPERAMENTOS[t].1 } else { self.pno_scala };
        let tom = usize::from(self.pno_tom);
        let mut d = [0f32; 12];
        for (pc, x) in d.iter_mut().enumerate() {
            *x = tab[(pc + 12 - tom) % 12];
        }
        self.cp.desvio = d;
        self.cp.afina_cordas();
    }

    /// O piano de cauda e o de armário calculados usam os mesmos botões do piano de amostras:
    /// STR RES e RESONANCE (cordas soltas e duplex), SOUNDBOARD (tampo), ruído do pedal e da
    /// tecla. O meio pedal fica sempre ligado neles.
    fn cp_acustico2(&mut self) {
        let res = if self.piano.str_res { self.piano.resonance } else { 0.0 };
        self.cp.simpatia = res;
        self.cp.duplex = res;
        self.cp.tampo = self.piano.soundboard;
        self.cp.ruido_pedal = self.piano.pedal_noise;
        self.cp.ruido_tecla = self.piano.release_noise;
    }

    /// O modelo que o `cp.rs` toca: CP-70/80 e, com o REALISMO, o Rhodes e o Wurlitzer medidos.
    fn apply_cp_model(&mut self) {
        self.cp.set_model(match self.piano_model {
            5 => CpModel::Cp70,
            7 => CpModel::Pianet,
            8 => CpModel::Cauda,
            9 => CpModel::Armario,
            10 => CpModel::Rmi,
            11 => CpModel::Cp30,
            12 => CpModel::Ep30,
            1 if self.realismo > 0.0 => CpModel::Rhodes,
            2 if self.realismo > 0.0 => CpModel::Suitcase,
            3 if self.realismo > 0.0 => CpModel::Wurli,
            _ => CpModel::Cp80,
        });
    }

    /// ANO / MODELO: a variante da família do modelo de piano escolhido (Rhodes, Wurlitzer,
    /// Clavinet). Também desloca a cor e o rosnado das gravações de piano elétrico.
    fn apply_ep_variant(&mut self) {
        let pick = |i: usize, n: usize| (self.shared.get(i).round().max(0.0) as usize).min(n - 1);
        let v = match self.piano_model {
            3 => WURLI_VARIANTES[pick(X_WURLI_VAR, WURLI_VARIANTES.len())],
            1 | 2 => RHODES_VARIANTES[pick(X_RHODES_VAR, RHODES_VARIANTES.len())],
            _ => EP_NEUTRA,
        };
        self.ep.set_variant(v);
        self.clav.set_variant(CLAV_VARIANTES[pick(X_CLAV_VAR, CLAV_VARIANTES.len())]);
        self.apply_ep_voicing();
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
        // gravações: MARTELO vira COR do timbre e ROSNADO a saturação do captador
        self.ep_tone.color = (self.ep.hardness + self.ep.var.dureza).clamp(0.0, 1.0);
        self.ep_tone.bark = (self.ep.bark + self.ep.var.rosnado).clamp(0.0, 1.0);
        self.ep_tone.update();
        // Clavinet: as chaves (captadores, tom, mute) ficam na página EDITAR;
        // MARTELO = brilho da ponta, ROSNADO = saturação, TIMBRE soma brilho
        self.clav.brightness = (self.shared.get(E_EP_HARD) + dh).clamp(0.0, 1.0);
        self.clav.drive = self.shared.get(E_EP_BARK) * 0.6;
        // CP-70/80: MARTELO = feltro do martelo, ROSNADO = saturação do pré do piezo
        self.cp.hardness = self.ep.hardness;
        self.cp.bark = self.ep.bark;
        if self.realismo > 0.0 && (1..=3).contains(&self.piano_model) {
            // ANO / MODELO nas medidas de gravação: martelo, rosnado e sino da variante
            self.cp.hardness = (self.ep.hardness + 0.6 * self.ep.var.dureza).clamp(0.0, 1.0);
            self.cp.bark = (self.ep.bark + self.ep.var.rosnado).clamp(0.0, 1.0);
            self.cp.bell = (self.shared.get(E_EP_BELL) * self.ep.var.sino).clamp(0.0, 1.0);
        } else {
            self.cp.bell = self.shared.get(E_EP_BELL);
        }
    }

    fn section_note_off(&mut self, s: usize, n: u8) {
        match s {
            SEC_PIANO => {
                self.piano.note_off(n);
                self.ep.note_off(n);
                for r in self.ep_rec.iter_mut() {
                    r.note_off(n);
                }
                self.clav.note_off(n);
                self.cp.note_off(n);
            }
            SEC_SYNTH => {
                // amostras: o pedal é tratado dentro do tocador
                for p in self.syn_smp.iter_mut() {
                    p.note_off(n);
                }
                // com o arpejador, quem solta as notas do FM-X é ele (a tecla sai em `syn_va_off`)
                if self.fm_mode && self.va.arp == ksyn::Arp::Off {
                    self.fm.note_off(n);
                }
                for l in 0..3 {
                    if self.fm_mode_l[l] && self.syn_l[l].arp == ksyn::Arp::Off {
                        self.fm_l[l].note_off(n);
                    }
                }
                if self.pedal {
                    self.synth_pedal_held[n as usize] = true;
                } else {
                    self.syn_va_off(n);
                }
            }
            _ => {
                self.b3.note_off(n);
                self.b3_b.note_off(n);
            }
        }
        if s == SEC_PIANO {
            self.piano_b.note_off(n);
        }
    }

    /// MORPH: valor de uma fonte (0 roda, 1 aftertouch, 2 pedal) em todas as camadas do synth.
    fn set_morph_src(&mut self, src: usize, v: f32) {
        self.va.morph_src[src] = v;
        for l in 0..3 {
            self.syn_l[l].morph_src[src] = v;
        }
    }

    /// Solta a nota nas camadas do synth que tocam pelo synth (oscilador, amostra Nord ou arpejador; no
    /// FM-X sem arpejo a nota não está lá e soltar não muda nada).
    fn syn_va_off(&mut self, n: u8) {
        self.va.note_off(n);
        for l in 0..3 {
            self.syn_l[l].note_off(n);
        }
    }

    /// A seção soa? (SOLO: só as que estão em solo)
    fn audible(&self, s: usize) -> bool {
        self.solo == 0 || self.solo & (1 << s) != 0
    }

    /// Camada desligada: solta o que ela estava tocando.
    fn layer_notes_off(&mut self, s: usize, l: usize) {
        match (s, l) {
            (SEC_PIANO, 1) => self.piano_b.all_notes_off(),
            (SEC_SYNTH, 1..=3) => {
                self.syn_l[l - 1].all_notes_off();
                self.fm_l[l - 1].all_notes_off();
                self.syn_smp[l].all_notes_off();
            }
            (SEC_ORGAN, 1) => self.b3_b.all_notes_off(),
            // camada A: só o que ela toca (antes soltava a seção inteira e as camadas B a D
            // paravam junto)
            (SEC_PIANO, 0) => {
                self.piano.all_notes_off();
                for r in self.ep_rec.iter_mut() {
                    r.all_notes_off();
                }
                for n in 0..128u8 {
                    self.ep.note_off(n);
                    self.clav.note_off(n);
                    self.cp.note_off(n);
                }
            }
            (SEC_SYNTH, 0) => {
                self.va.all_notes_off();
                self.fm.all_notes_off();
                self.syn_smp[0].all_notes_off();
            }
            (SEC_ORGAN, 0) => self.b3.all_notes_off(),
            _ => self.all_notes_off(s),
        }
    }

    /// Depois de um erro no meio do bloco: solta tudo e corta na hora as notas dos pianos, para a
    /// nota que causou o erro não repetir o erro no bloco seguinte.
    pub fn depois_do_erro(&mut self) {
        self.panic();
        self.piano.corta_tudo();
        self.piano_b.corta_tudo();
        for p in self.ep_rec.iter_mut().chain(self.syn_smp.iter_mut()) {
            p.corta_tudo();
        }
    }

    /// PANIC: solta todas as notas de todas as seções e camadas.
    pub fn panic(&mut self) {
        // os pedais saem antes: com o pedal no fundo, soltar as teclas não cala os pianos
        for cc in [64, 66] {
            self.aplica_cc(cc, 0);
        }
        for s in 0..3 {
            self.all_notes_off(s);
        }
        self.piano_b.all_notes_off();
        // a camada A também: com o KB HOLD ou o pedal, soltar as teclas não parava o som dela
        self.va.all_notes_off();
        self.fm.all_notes_off();
        for l in 0..3 {
            self.syn_l[l].all_notes_off();
            self.fm_l[l].all_notes_off();
        }
        self.b3_b.all_notes_off();
        for p in self.syn_smp.iter_mut() {
            p.all_notes_off();
        }
        self.synth_pedal_held = [false; 128];
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) {
        diag::NOTES_ON.fetch_add(1, Ordering::Relaxed);
        diag::LAST_NOTE.store(key as u32, Ordering::Relaxed);
        if velocity == 0 {
            return self.note_off(key);
        }
        self.apply_params();
        if self.mod_trig[FX_MASTER] {
            self.fx[FX_MASTER].retrigger();
        }
        for s in 0..3 {
            if !self.sec[s].on || !self.hears(s) || !self.audible(s) {
                continue;
            }
            // KEY ZONE: a seção só toca entre a nota mais grave e a mais aguda dela
            let [lo, hi] = self.key_zone[s];
            if key < lo.min(hi) || key > hi.max(lo) {
                continue;
            }
            let n = key as i32 + 12 * self.sec[s].octave + self.transpose;
            if !(0..=127).contains(&n) {
                continue;
            }
            // MIDI TRIG: os LFOs dos efeitos da seção (e das camadas) recomeçam
            for l in 0..4 {
                let c = if l == 0 { s } else if XFX_LAYER.contains(&(s, l)) { fx_chain_of(s, l) } else { continue };
                if self.mod_trig[c] {
                    self.fx[c].retrigger();
                }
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
            self.sec[s].held_ch[k] = self.event_ch;
            self.sec[s].sleeping = false;
            self.sec[s].quiet_frames = 0;
            let lon = self.layer_on[s];
            if s == SEC_PIANO && lon[1] {
                self.piano_b.note_on(n, velocity);
            }
            if s == SEC_SYNTH {
                self.synth_pedal_held[n as usize] = false;
                for l in 0..3 {
                    if lon[l + 1] {
                        if self.smp_live(l + 1) {
                            // amostra Nord: toca pelo synth (filtro, envelopes, LFO e vibrato)
                            self.syn_l[l].note_on(n, velocity);
                        } else if self.fm_mode_l[l] && self.syn_l[l].arp == ksyn::Arp::Off {
                            self.fm_l[l].note_on(n, velocity);
                        } else {
                            self.syn_l[l].note_on(n, velocity);
                        }
                    }
                }
            }
            if s == SEC_ORGAN && lon[1] {
                self.b3_b.note_on(n);
            }
            if !lon[0] {
                continue;
            }
            match s {
                SEC_PIANO if self.piano_model == 4 => match self.ep_rec_index().filter(|_| self.realismo > 0.0) {
                    Some(i) => self.ep_rec[i].note_on(n, velocity),
                    None => self.clav.note_on(n, velocity),
                },
                SEC_PIANO if self.piano_model >= 5 => match self.ep_rec_index() {
                    Some(i) => self.ep_rec[i].note_on(n, velocity),
                    None => self.cp.note_on(n, velocity),
                },
                SEC_PIANO if self.piano_model > 0 => match self.ep_rec_index() {
                    Some(i) => self.ep_rec[i].note_on(n, velocity),
                    None if self.realismo > 0.0 => self.cp.note_on(n, velocity),
                    None => self.ep.note_on(n, velocity),
                },
                SEC_PIANO => self.piano.note_on(n, velocity),
                SEC_SYNTH if self.smp_live(0) => {
                    self.synth_pedal_held[n as usize] = false;
                    self.va.note_on(n, velocity)
                }
                // FM-X; com o arpejador ligado a tecla vai para o synth, que tem o arpejo
                SEC_SYNTH if self.fm_mode && self.va.arp == ksyn::Arp::Off => self.fm.note_on(n, velocity),
                SEC_SYNTH => {
                    self.synth_pedal_held[n as usize] = false;
                    self.va.note_on(n, velocity)
                }
                _ => self.b3.note_on(n),
            }
        }
    }

    pub fn note_off(&mut self, key: u8) {
        diag::NOTES_OFF.fetch_add(1, Ordering::Relaxed);
        let k = key as usize & 127;
        for s in 0..3 {
            let n = self.sec[s].held[k];
            // MIDI por seção: o note-off de outro canal não solta a tecla (a mesma nota pode estar
            // segura em outro teclado)
            let ch = self.sec[s].held_ch[k];
            if n >= 0 && (!self.midi_multi || self.event_ch == 0 || ch == 0 || ch == self.event_ch) {
                self.sec[s].held[k] = -1;
                self.sec[s].keys_down = self.sec[s].keys_down.saturating_sub(1);
                self.section_note_off(s, n as u8);
            }
        }
    }

    /// Canal MIDI (1..16) dos próximos eventos; 0 = sem canal (todas as seções escutam).
    pub fn set_channel(&mut self, ch: u8) {
        self.event_ch = ch.min(16);
    }

    /// A seção `s` escuta o evento atual? (MIDI por seção ligado = só o canal dela)
    fn hears(&self, s: usize) -> bool {
        !self.midi_multi || self.event_ch == 0 || self.midi_ch[s] == self.event_ch
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        diag::CCS.fetch_add(1, Ordering::Relaxed);
        self.apply_params();
        let [sus, pbmod, at, expr] = self.accept;
        match number {
            64 if !sus => return,
            1 if !pbmod => return,
            CC_AFTERTOUCH => {
                // aftertouch: vibrato do synth, como a roda
                if at {
                    self.aftertouch(value as f32 / 127.0);
                }
                return;
            }
            11 => {
                if expr {
                    self.expression = value as f32 / 127.0;
                    // o pedal de expressão também é fonte do MORPH
                    self.set_morph_src(2, self.expression);
                }
                return;
            }
            _ => {}
        }
        self.aplica_cc(number, value);
    }

    /// Aftertouch: vibrato do synth, como a roda.
    fn aftertouch(&mut self, v: f32) {
        self.set_morph_src(1, v);
        self.va.vibrato_ctrl = v;
        self.fm.mod_wheel = v;
        for l in 0..3 {
            self.syn_l[l].vibrato_ctrl = v;
            self.fm_l[l].mod_wheel = v;
        }
    }

    /// O controlador já aceito (ver `accept`).
    fn aplica_cc(&mut self, number: u8, value: u8) {
        match number {
            64 => {
                let down = value >= 64;
                self.pedal = down;
                if !down {
                    for n in 0..128 {
                        if self.synth_pedal_held[n] {
                            self.synth_pedal_held[n] = false;
                            self.syn_va_off(n as u8);
                        }
                    }
                }
                self.piano.controller(number, value);
                self.ep.controller(number, value);
                for r in self.ep_rec.iter_mut() {
                    r.controller(number, value);
                }
                self.clav.controller(number, value);
                self.cp.controller(number, value);
                self.fm.set_sustain(down);
                for l in 0..3 {
                    self.fm_l[l].set_sustain(down);
                }
                self.piano_b.controller(number, value);
                for p in self.syn_smp.iter_mut() {
                    p.controller(number, value);
                }
            }
            1 => {
                self.set_morph_src(0, value as f32 / 127.0);
                self.va.vibrato_ctrl = value as f32 / 127.0;
                self.fm.mod_wheel = value as f32 / 127.0;
                self.vocoder.wheel = value as f32 / 127.0;
                for l in 0..3 {
                    self.syn_l[l].vibrato_ctrl = value as f32 / 127.0;
                    self.fm_l[l].mod_wheel = value as f32 / 127.0;
                }
            }
            // ALL SOUND OFF / ALL NOTES OFF: como o pânico (antes ficavam soando o piano B, as camadas
            // do synth com KB HOLD ou pedal e o órgão B)
            120 | 123 => self.panic(),
            _ => {
                self.piano.controller(number, value);
                self.ep.controller(number, value);
                for r in self.ep_rec.iter_mut() {
                    r.controller(number, value);
                }
                self.clav.controller(number, value);
                self.cp.controller(number, value);
                self.piano_b.controller(number, value);
            }
        }
    }

    /// `value` de -1 a 1 (ponta a ponta); 2 semitons, como no Nord.
    pub fn pitch_bend(&mut self, value: f32) {
        if !self.accept[1] {
            return;
        }
        self.aplica_bend(value);
    }

    fn aplica_bend(&mut self, value: f32) {
        // um NaN passaria pelo clamp e iria para a afinação de todas as vozes
        if !value.is_finite() {
            return;
        }
        let c = value.clamp(-1.0, 1.0) * 200.0;
        self.va.bend_cents = c;
        self.fm.bend_semis = c / 100.0;
        self.b3.set_bend_cents(c);
        self.b3_b.set_bend_cents(c);
        for l in 0..3 {
            self.syn_l[l].bend_cents = c;
            self.fm_l[l].bend_semis = c / 100.0;
        }
    }

    /// Como `render_add`, mas o que chega em `left`/`right` é a entrada de áudio (microfone para
    /// o VOCODER): ela é lida, apagada e o instrumento é escrito no lugar.
    /// Sem o vocoder em modo microfone, é igual a `render_add` (o buffer é preservado).
    pub fn render_with_input(&mut self, left: &mut [f32], right: &mut [f32]) {
        if !(self.vocoder.on && self.vocoder.mic) {
            self.render_add(left, right);
            return;
        }
        let n = left.len().min(right.len());
        let mut done = 0;
        while done < n {
            let m = (n - done).min(self.mic.len());
            let (l, r) = (&mut left[done..done + m], &mut right[done..done + m]);
            let g = self.mic_gain;
            for i in 0..m {
                self.mic[i] = g * match self.mic_input {
                    1 => l[i],
                    2 => r[i],
                    _ => 0.5 * (l[i] + r[i]),
                };
            }
            l.fill(0.0);
            r.fill(0.0);
            self.mic_on = true;
            self.render_add(l, r);
            self.mic_on = false;
            done += m;
        }
    }

    /// Taxa de amostragem com que o motor foi criado.
    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    /// Soma tudo em `left`/`right` (não apaga o que já havia).
    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        #[cfg(test)]
        if self.test_panic {
            panic!("erro de teste no render");
        }
        self.apply_params();
        let n = left.len().min(right.len());
        diag::RENDERS.fetch_add(1, Ordering::Relaxed);
        diag::FRAMES.fetch_add(n as u64, Ordering::Relaxed);
        diag::peak(&diag::PEAK_IN, left[..n].iter().fold(0.0f32, |a, x| a.max(x.abs())));
        let mut done = 0;
        while done < n {
            let mut m = (n - done).min(MAX_CHUNK);
            // rampa de volume de camada andando: o pedaço termina no fim do trecho da grade, para
            // o volume de cada amostra não depender do tamanho do bloco (correção 6.5)
            if self.layer_rampando() {
                m = m.min(RAMPA - self.layer_pos);
            }
            // troca da SOBREAMOSTRAGEM tocando: o caminho do som muda de atraso de uma vez, o que
            // estalava. O volume desce em 5 ms, a troca acontece no silêncio, espera 22 ms (os
            // filtros novos começam vazios e a caixa da Leslie ainda repete o degrau) e volta em 5 ms.
            let fading = self.os_target != self.os_level || self.os_gain < 1.0;
            if fading {
                if self.os_target != self.os_level && self.os_gain <= 0.0 {
                    self.set_oversample(self.os_target);
                    self.os_hold = (OS_HOLD_SECONDS * self.sample_rate) as usize;
                }
                m = m.min(64);
                // descendo: o pedaço acaba onde o volume chega a zero, para a troca cair sempre na
                // mesma amostra, com qualquer tamanho de bloco (6.5; achado pelo kv-golden troca_*)
                if self.os_target != self.os_level && self.os_gain > 0.0 {
                    let faltam = (self.os_gain * OS_FADE_SECONDS * self.sample_rate) as usize;
                    m = m.min(faltam.saturating_sub(1).max(1));
                }
            }
            self.render_block(&mut left[done..done + m], &mut right[done..done + m]);
            if fading {
                let step = 1.0 / (OS_FADE_SECONDS * self.sample_rate).max(1.0);
                let down = self.os_target != self.os_level;
                let mut g = self.os_gain;
                for i in done..done + m {
                    if down {
                        g = (g - step).max(0.0);
                    } else if self.os_hold > 0 {
                        self.os_hold -= 1;
                    } else {
                        g = (g + step).min(1.0);
                    }
                    left[i] *= g;
                    right[i] *= g;
                }
                self.os_gain = g;
            }
            self.os_started = true;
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

    /// Atraso de cada caminho para todos saírem juntos (6.2): cada camada é atrasada até a camada
    /// mais lenta (sobreamostragem do órgão e do synth) e cada cadeia de efeitos até a mais lenta
    /// (válvula do AMP a 4x). Só conta o que está ligado; sem sobreamostragem nada é atrasado.
    fn update_latency(&mut self) {
        let nl = [2usize, 4, 2];
        let mut src = [[0.0f32; 4]; 3];
        let mut on = [[false; 4]; 3];
        for s in 0..3 {
            for l in 0..nl[s] {
                on[s][l] = self.sec[s].on && self.layer_on[s][l];
                src[s][l] = match s {
                    SEC_ORGAN => {
                        let o = if l == 0 { &self.b3 } else { &self.b3_b };
                        if o.oversample { crate::latcomp::lat::OS4 } else { 0.0 }
                    }
                    SEC_SYNTH => {
                        if l == 0 {
                            self.va.latency(self.fm_mode)
                        } else {
                            self.syn_l[l - 1].latency(self.fm_mode_l[l - 1])
                        }
                    }
                    _ => 0.0,
                };
            }
        }
        let top = (0..3).flat_map(|s| (0..4).map(move |l| (s, l))).filter(|&(s, l)| on[s][l]).map(|(s, l)| src[s][l]).fold(0.0f32, f32::max);
        for s in 0..3 {
            for l in 0..4 {
                self.lat_src_d[s][l] = (top - src[s][l]).max(0.0).round() as usize;
            }
        }
        // cadeias em uso: a da seção, ou a de cada camada com LAYER SLCT
        let mut chain_lat = [0.0f32; 9];
        let mut used = [false; 9];
        if self.fx_all_on {
            for s in 0..3 {
                for l in 0..nl[s] {
                    if on[s][l] {
                        let c = if self.fx_layers[s] { fx_chain_of(s, l) } else { s };
                        used[c] = true;
                    }
                }
            }
            for c in 0..9 {
                if c != FX_MASTER {
                    chain_lat[c] = self.fx[c].latency();
                }
            }
        }
        let ctop = (0..9).filter(|&c| used[c]).map(|c| chain_lat[c]).fold(0.0f32, f32::max);
        for c in 0..9 {
            self.lat_chain_d[c] = (ctop - chain_lat[c]).max(0.0).round() as usize;
        }
    }

    /// Volume que a camada quer agora (fader, liga/desliga e MORPH do volume do synth).
    fn layer_target(&self, s: usize, l: usize) -> f32 {
        let mut t = if self.layer_on[s][l] { self.layer_gain[s][l] } else { 0.0 };
        // MORPH do volume das camadas do synth: soma ao fader (o fader vale 1,4 no ganho)
        if s == SEC_SYNTH && self.layer_on[s][l] {
            let mv = if l == 0 { self.va.morph_volume() } else { self.syn_l[l - 1].morph_volume() };
            if mv != 0.0 {
                t = morph_layer_gain(t, mv);
            }
        }
        t
    }

    /// Quanto a rampa das camadas anda em cada trecho de RAMPA amostras (10 ms).
    fn k_rampa(&self) -> f32 {
        1.0 - (-(RAMPA as f32) / (0.01 * self.sample_rate)).exp()
    }

    /// Alguma rampa de volume de camada ainda anda (ou vai andar no próximo trecho)? Parada é
    /// quando o trecho começa e termina no mesmo valor e o próximo também daria o mesmo.
    fn layer_rampando(&self) -> bool {
        let k = self.k_rampa();
        for s in 0..3 {
            for l in 0..4 {
                let (a, b) = (self.layer_seg_a[s][l], self.layer_smooth[s][l]);
                if a != b || b + (self.layer_target(s, l) - b) * k != b {
                    return true;
                }
            }
        }
        false
    }

    fn render_block(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = out_l.len();
        let quiet_limit = (self.sample_rate * QUIET_SECONDS) as usize;
        self.update_latency();
        let k_smooth = 1.0 - (-1.0 / (0.01 * self.sample_rate)).exp();
        // volume de cada camada (rampa curta ao mexer no fader / ligar e desligar)
        // na grade de RAMPA amostras: no começo de cada trecho calcula o valor do fim dele; o
        // render_add corta o bloco no fim do trecho enquanto alguma rampa anda
        let pos = self.layer_pos;
        let k_rampa = self.k_rampa();
        let mut lg = [[Rampa { a: 0.0, b: 0.0, p: 0 }; 4]; 3];
        for s in 0..3 {
            for l in 0..4 {
                if pos == 0 {
                    let t = self.layer_target(s, l);
                    let a = self.layer_smooth[s][l];
                    self.layer_seg_a[s][l] = a;
                    self.layer_smooth[s][l] = a + (t - a) * k_rampa;
                }
                lg[s][l] = Rampa { a: self.layer_seg_a[s][l], b: self.layer_smooth[s][l], p: pos as u32 };
            }
        }
        self.layer_pos = (pos + n) % RAMPA;
        // amostras Nord das camadas do synth: o synth da camada lê a amostra no lugar do
        // oscilador (o banco novo entra assim que abrir; o anterior é liberado fora do áudio)
        let mut smp = [false; 4];
        for l in 0..4 {
            let bank = if self.syn_smp_on[l].load(Ordering::Acquire) { self.syn_smp[l].current_bank() } else { None };
            smp[l] = bank.is_some();
            let syn = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
            syn.smp_gain = SMP_TRIM / 0.33;
            if let Some(old) = syn.set_sample(bank) {
                self.syn_smp[l].recycle(old);
            }
        }
        let solo = self.solo;
        let target_of = |sec: &Section, s: usize| if sec.on && (solo == 0 || solo & (1 << s) != 0) { sec.gain } else { 0.0 };
        let piano_target = target_of(&self.sec[SEC_PIANO], SEC_PIANO) * PIANO_TRIM;
        let organ_target = target_of(&self.sec[SEC_ORGAN], SEC_ORGAN);
        // synth: deixa de ser calculado quando fica em silêncio sem teclas
        let syn_target = target_of(&self.sec[SEC_SYNTH], SEC_SYNTH);
        let syn_skip = self.sec[SEC_SYNTH].sleeping;
        let mut syn_live = [false; 4];
        for l in 0..4 {
            syn_live[l] = !syn_skip && lg[SEC_SYNTH][l].viva();
            if !syn_live[l] {
                self.work[SEC_SYNTH].lay[2 * l][..n].fill(0.0);
                self.work[SEC_SYNTH].lay[2 * l + 1][..n].fill(0.0);
            }
        }
        // ---- trabalhos independentes do bloco, divididos entre os núcleos (0.18.0): cada camada
        // do synth (só o som da camada), o órgão inteiro e o piano inteiro. A soma na saída fica
        // para depois, na ordem de sempre (piano, synth, órgão): o som é o mesmo bit a bit. ----
        let visor = self.visores.modo();
        let ok = {
            let [z0, _, z2] = &mut self.visores.camada;
            let luz = visor == crate::visores::MODO_STAGE;
            let [a0, _, a2] = &mut self.amp;
            let [x0, _, _, _, x4] = &mut self.amp_x;
            let [w0, _, w2, _] = &mut self.warm;
            let [y0, _, _, _, y4] = &mut self.warm_x;
            let [f0, _, f2, _, f4, _, _, _, f8] = &mut self.fx;
            let [c0, _, c2, _, c4, _, _, _, c8] = &mut self.lat_chain;
            let [s0, _, s2] = &mut self.sec;
            let [k0, k1, k2] = &mut self.work;
            let [ls0, _, ls2] = &mut self.lat_src;
            let lcd = self.lat_chain_d;
            let piano = PianoJob {
                fx: SecFx {
                    s: SEC_PIANO,
                    nl: 2,
                    sec: s0,
                    w: k0,
                    amp: [Some(&mut **a0), Some(&mut **x0), None, None],
                    warm: [Some(&mut **w0), Some(&mut **y0), None, None],
                    fx: [Some(&mut **f0), Some(&mut **f4), None, None],
                    lat: [Some(c0), Some(c4), None, None],
                    lat_d: [lcd[0], lcd[4], 0, 0],
                    fx_layers: self.fx_layers[SEC_PIANO],
                    fx_all_on: self.fx_all_on,
                    bpm: self.bpm,
                    body: Some(&mut self.body),
                    body_mix: self.body_mix,
                    voc: None,
                    mic: None,
                    luz: luz.then_some(z0),
                },
                piano: &mut self.piano,
                ep: &mut self.ep,
                ep_rec: &mut self.ep_rec,
                ep_tone: &mut self.ep_tone,
                ep_buf: &mut self.ep_buf,
                clav: &mut self.clav,
                cp: &mut self.cp,
                piano_b: &mut self.piano_b,
                lat_src: ls0,
                lat_src_d: self.lat_src_d[SEC_PIANO],
                lg: lg[SEC_PIANO],
                n,
                target: piano_target,
                k_smooth,
            };
            let organ = OrganJob {
                fx: SecFx {
                    s: SEC_ORGAN,
                    nl: 2,
                    sec: s2,
                    w: k2,
                    amp: [Some(&mut **a2), Some(&mut **x4), None, None],
                    warm: [Some(&mut **w2), Some(&mut **y4), None, None],
                    fx: [Some(&mut **f2), Some(&mut **f8), None, None],
                    lat: [Some(c2), Some(c8), None, None],
                    lat_d: [lcd[2], lcd[8], 0, 0],
                    fx_layers: self.fx_layers[SEC_ORGAN],
                    fx_all_on: self.fx_all_on,
                    bpm: self.bpm,
                    body: None,
                    body_mix: 0.0,
                    voc: None,
                    mic: None,
                    luz: luz.then_some(z2),
                },
                b3: &mut self.b3,
                b3_b: &mut self.b3_b,
                lat_src: ls2,
                lat_src_d: self.lat_src_d[SEC_ORGAN],
                lg: lg[SEC_ORGAN],
                n,
                target: organ_target,
                k_smooth,
                quiet_limit,
            };
            let mut jobs = Jobs([0, 1, 2, 3, 4, 5].map(|_| std::cell::UnsafeCell::new(None)));
            let mut nj = 0;
            {
                let [la, ra, lb, rb, lc, rc, ld, rd] = &mut k1.lay;
                let [sb, sc, sd] = &mut self.syn_l;
                let [fb, fc, fd] = &mut self.fm_l;
                let fml = self.fm_mode_l;
                let layers: [(&mut KvSynth, &mut KvFm, bool, &mut Vec<f32>, &mut Vec<f32>); 4] = [
                    (&mut self.va, &mut self.fm, self.fm_mode && !smp[0], la, ra),
                    (&mut **sb, &mut **fb, fml[0] && !smp[1], lb, rb),
                    (&mut **sc, &mut **fc, fml[1] && !smp[2], lc, rc),
                    (&mut **sd, &mut **fd, fml[2] && !smp[3], ld, rd),
                ];
                for (l, (syn, fm, use_fm, bl, br)) in layers.into_iter().enumerate() {
                    if syn_live[l] {
                        *jobs.0[nj].get_mut() = Some(Job::Syn(SynJob { syn, fm, use_fm, l: bl, r: br, g: lg[SEC_SYNTH][l], n }));
                        nj += 1;
                    }
                }
            }
            *jobs.0[nj].get_mut() = Some(Job::Organ(organ));
            *jobs.0[nj + 1].get_mut() = Some(Job::Piano(piano));
            nj += 2;
            self.pool.run(nj, &jobs, run_job)
        };
        if !ok {
            panic!("erro num trabalho do bloco: {}", self.pool.erro());
        }
        // ---- synth: volume nas camadas, silêncio, atraso, AMP/efeitos ----
        {
            let keys = self.sec[SEC_SYNTH].keys_down;
            let mut quiet = self.sec[SEC_SYNTH].quiet_frames;
            let w = &mut self.work[SEC_SYNTH];
            if !syn_skip {
                for i in 0..n {
                    let mut acc = [0.0f32; 2];
                    for l in 0..4 {
                        if syn_live[l] {
                            acc[0] += w.lay[2 * l][i];
                            acc[1] += w.lay[2 * l + 1][i];
                        }
                    }
                    if keys == 0 && acc[0].abs() < QUIET_LEVEL && acc[1].abs() < QUIET_LEVEL {
                        quiet += 1;
                    } else {
                        quiet = 0;
                    }
                }
            }
            for l in 0..4 {
                let (a, b) = w.lay.split_at_mut(2 * l + 1);
                self.lat_src[SEC_SYNTH][l].process(&mut a[2 * l][..n], &mut b[0][..n], self.lat_src_d[SEC_SYNTH][l]);
            }
            let [_, a1, _] = &mut self.amp;
            let [_, x1, x2, x3, _] = &mut self.amp_x;
            let [_, w1, _, _] = &mut self.warm;
            let [_, y1, y2, y3, _] = &mut self.warm_x;
            let [_, f1, _, _, _, f5, f6, f7, _] = &mut self.fx;
            let [_, c1, _, _, _, c5, c6, c7, _] = &mut self.lat_chain;
            let lcd = self.lat_chain_d;
            let mut fx = SecFx {
                s: SEC_SYNTH,
                nl: 4,
                sec: &mut self.sec[SEC_SYNTH],
                w: &mut self.work[SEC_SYNTH],
                amp: [Some(&mut **a1), Some(&mut **x1), Some(&mut **x2), Some(&mut **x3)],
                warm: [Some(&mut **w1), Some(&mut **y1), Some(&mut **y2), Some(&mut **y3)],
                fx: [Some(&mut **f1), Some(&mut **f5), Some(&mut **f6), Some(&mut **f7)],
                lat: [Some(c1), Some(c5), Some(c6), Some(c7)],
                lat_d: [lcd[1], lcd[5], lcd[6], lcd[7]],
                fx_layers: self.fx_layers[SEC_SYNTH],
                fx_all_on: self.fx_all_on,
                bpm: self.bpm,
                body: None,
                body_mix: 0.0,
                voc: Some(&mut self.vocoder),
                mic: if self.mic_on { Some(&self.mic[..n]) } else { None },
                luz: (visor == crate::visores::MODO_STAGE).then_some(&mut self.visores.camada[SEC_SYNTH]),
            };
            fx.process(n, syn_target, k_smooth, syn_live, syn_skip);
            let sec = &mut self.sec[SEC_SYNTH];
            sec.quiet_frames = quiet;
            if !syn_skip && (quiet >= quiet_limit || (!sec.on && sec.smooth < 1e-4)) {
                sec.sleeping = true;
            }
        }
        if visor >= crate::visores::MODO_SYN {
            self.visor_secoes(visor, n);
        }
        // soma das seções na saída, na ordem de sempre
        for s in [SEC_PIANO, SEC_SYNTH, SEC_ORGAN] {
            self.work[s].add_to(n, out_l, out_r);
        }
        // ---- master ----
        let target = self.master_gain * self.expression * self.out_boost;
        let mut sm = self.master_smooth;
        // REALISMO: ambiente curto, brilho e grave no centro
        self.corpo.process(&mut out_l[..n], &mut out_r[..n]);
        // mixagem -> transformador (console) -> efeitos do master -> fita -> CALOR do master
        self.trafo.process(&mut out_l[..n], &mut out_r[..n]);
        if self.fx_all_on && self.master_fx_on {
            self.fx[FX_MASTER].process_block(&mut out_l[..n], &mut out_r[..n], self.bpm);
        }
        self.tape.process(&mut out_l[..n], &mut out_r[..n]);
        self.warm[FX_MASTER].process(&mut out_l[..n], &mut out_r[..n]);
        // MONO e GRAVE MONO (desligados: o bloco passa intacto)
        self.mono.process(&mut out_l[..n], &mut out_r[..n], k_smooth);
        for i in 0..n {
            sm += (target - sm) * k_smooth;
            out_l[i] *= sm;
            out_r[i] *= sm;
        }
        self.master_smooth = sm;
        // por último: a soma não passa de 0 dBFS (piano + synth + órgão juntos e forte)
        let ruins = self.peak.process(&mut out_l[..n], &mut out_r[..n]);
        if ruins > 0 {
            diag::NAO_NUMEROS.fetch_add(ruins as u64, Ordering::Relaxed);
        }
        if visor >= crate::visores::MODO_SYN {
            let v = &mut self.visores;
            v.secao[3] = v.secao[3].max(crate::visores::pico(&out_l[..n], &out_r[..n]));
            if visor == crate::visores::MODO_SAIDA {
                v.guarda(&out_l[..n], &out_r[..n]);
            }
        }
    }

    /// Visores da BOUTIQUE: nível de cada seção e o som que o visor da onda mostra.
    fn visor_secoes(&mut self, modo: u32, n: usize) {
        use crate::visores::*;
        let v = &mut self.visores;
        for s in [SEC_PIANO, SEC_SYNTH, SEC_ORGAN] {
            let w = &self.work[s];
            let deste = matches!((modo, s), (MODO_PIANO, SEC_PIANO) | (MODO_SYN_TODO, SEC_SYNTH) | (MODO_ORGAO, SEC_ORGAN));
            // a seção pode ter as camadas somadas ou cada uma com a sua cadeia
            const PEDACO: usize = 64;
            let (mut a, mut b) = ([0.0f32; PEDACO], [0.0f32; PEDACO]);
            for ini in (0..n).step_by(PEDACO) {
                let m = PEDACO.min(n - ini);
                a[..m].fill(0.0);
                b[..m].fill(0.0);
                let mut soma = |l: &[f32], r: &[f32]| {
                    for i in 0..m {
                        a[i] += l[ini + i];
                        b[i] += r[ini + i];
                    }
                };
                if w.add_buf {
                    soma(&w.buf[0], &w.buf[1]);
                }
                for l in (0..4).filter(|l| w.add_lay & (1 << l) != 0) {
                    soma(&w.lay[2 * l], &w.lay[2 * l + 1]);
                }
                v.secao[s] = v.secao[s].max(pico(&a[..m], &b[..m]));
                if deste {
                    v.guarda(&a[..m], &b[..m]);
                }
            }
        }
        if (MODO_SYN..MODO_SYN + 4).contains(&modo) {
            let l = (modo - MODO_SYN) as usize;
            let w = &self.work[SEC_SYNTH];
            v.guarda(&w.lay[2 * l][..n], &w.lay[2 * l + 1][..n]);
            let (syn, fm) = if l == 0 { (&self.va, self.fm_mode) } else { (&self.syn_l[l - 1], self.fm_mode_l[l - 1]) };
            v.syn = if fm { VisorSyn::default() } else { syn.visor() };
        } else {
            v.syn = VisorSyn::default();
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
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

    fn oito_camadas() -> KvEngine {
        let mut e = KvEngine::new(SR);
        for p in ["PianoOn", "SynthOn", "OrganOn", "SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn", "OrganLayerBOn"] {
            e.set_param(idx(p), 1.0);
        }
        e.set_param(idx("PianoModel"), 1.0);
        e.set_param(idx("SynCOscMode"), 3.0);
        e.apply_params();
        e
    }

    #[test]
    fn visores_nao_mudam_o_som() {
        for por_camada in [0.0, 1.0] {
            let som = |modo: u32| {
                let mut e = oito_camadas();
                for s in ["Piano", "Synth", "Organ"] {
                    e.set_param(idx(&format!("{s}FxLayers")), por_camada);
                }
                e.visores.pede(modo);
                chord(&mut e);
                render(&mut e, 0.4)
            };
            let certo = som(0);
            for modo in [1, 10, 13, 14, 20, 30, 40, 99] {
                assert!(certo == som(modo), "o modo {modo} mudou o som");
            }
        }
    }

    #[test]
    fn luzes_seguem_o_fader_e_apagam_com_a_camada() {
        use crate::visores::*;
        let mut e = oito_camadas();
        e.visores.pede(MODO_STAGE);
        chord(&mut e);
        let mut q = vec![0.0; QUADRO];
        let mut toca = |e: &mut KvEngine, s: f32| {
            render(e, s);
            assert!(e.visores.quadro(2000, &mut q));
            q[2..10].to_vec()
        };
        let cheio = toca(&mut e, 0.3);
        for (l, n) in [(0, "PNO A"), (2, "SYN A"), (3, "SYN B"), (4, "SYN C (FM-X)"), (5, "SYN D"), (6, "ORG A"), (7, "ORG B")] {
            assert!(cheio[l] > 0.01, "{n}: {}", cheio[l]);
        }
        assert_eq!(cheio[1], 0.0, "PNO B sem piano aberto");
        // SYN B desligado e o órgão inteiro desligado: caem; o resto continua
        e.set_param(idx("SynthLayerBOn"), 0.0);
        e.set_param(idx("OrganOn"), 0.0);
        for _ in 0..60 {
            toca(&mut e, 0.03);
        }
        let depois = toca(&mut e, 0.03);
        assert!(depois[3] < 1e-3 && depois[6] < 1e-3 && depois[7] < 1e-3, "{depois:?}");
        assert!(depois[2] > 0.01, "{depois:?}");
    }

    #[test]
    fn visor_mostra_o_corte_e_o_envelope_da_nota() {
        use crate::visores::*;
        let mut e = only(SEC_SYNTH);
        e.set_param(idx("Cutoff"), 500.0);
        e.set_param(idx("FilterOn"), 1.0);
        e.set_param(idx("FilterEnv"), 0.5);
        e.set_param(idx("Attack"), 0.001);
        e.set_param(idx("Decay"), 0.2);
        e.set_param(idx("Sustain"), 0.2);
        e.visores.pede(MODO_SYN);
        e.note_on(60, 100);
        let mut q = vec![0.0; QUADRO];
        let mut em = |e: &mut KvEngine, s: f32| {
            render(e, s);
            assert!(e.visores.quadro(2000, &mut q));
            (q[14], q[15], q[ONDA..ONDA + ONDA_N].iter().fold(0.0f32, |a, x| a.max(x.abs())))
        };
        let (c1, _, onda) = em(&mut e, 0.02);
        let (c2, etapa, _) = em(&mut e, 0.6);
        assert!(c1 > c2 * 2.0, "o corte desce com o envelope: {c1} {c2}");
        assert_eq!(etapa, 2.0);
        assert!(onda > 0.01);
        e.note_off(60);
        assert_eq!(em(&mut e, 0.02).1, 3.0);
    }

    #[test]
    fn piano_body_ir_mixes_and_off_is_untouched() {
        let dir = std::env::temp_dir().join("kv_body_ir_test");
        let _ = std::fs::create_dir_all(&dir);
        let p = dir.join("tampo.wav");
        let ir: Vec<f32> = (0..24_000).map(|i| ((i as f32) * 0.05).sin() * (-(i as f32) / 6000.0).exp()).collect();
        crate::wav::write_pcm(&p, 48_000, 24, &[&ir, &ir], None).unwrap();
        *crate::irconv::BODY_LIST.lock().unwrap() = vec![crate::irconv::IrEntry { path: p, folder: "Piano".into(), name: "tampo".into() }];
        let play = |body: f32| {
            let mut e = KvEngine::new(SR);
            e.set_param(idx("PianoModel"), 1.0);
            e.set_param(idx("PianoBodyIR"), body);
            render(&mut e, 0.3); // tempo para o IR abrir
            if body >= 2.0 {
                for _ in 0..400 {
                    render(&mut e, 0.01);
                    if e.body[0].active().is_some() {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
                assert!(e.body[0].active().is_some());
            }
            e.note_on(60, 100);
            render(&mut e, 0.5).0
        };
        let off = play(0.0);
        let fab = play(1.0); // corpo não tem IR de fábrica: 1 = desligado
        let on = play(2.0);
        assert_eq!(off, fab);
        assert!(on.iter().all(|v| v.is_finite()));
        assert_ne!(off, on);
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

    /// Volume a cada 10 ms.
    fn janelas(x: &[f32]) -> Vec<f32> {
        x.chunks(480).map(rms).collect()
    }

    fn fmx_arp(modo: f32) -> KvEngine {
        let e = only(SEC_SYNTH);
        e.set_param(P_SYN_OSC_MODE, 3.0);
        e.set_param(P_SYN_ARP_MODE, modo);
        e.set_param(P_SYN_ARP_RATE, 120.0);
        e
    }

    #[test]
    fn forma_espectral_do_fmx_vai_para_a_camada_certa() {
        for l in 0..4 {
            let mut e = only(SEC_SYNTH);
            e.set_param(P_SYN_OSC_MODE, 3.0);
            let pre = ["", "SynB", "SynC", "SynD"][l];
            e.set_param(idx(&format!("{pre}FmxForm")), 5.0);
            e.set_param(idx(&format!("{pre}FmxResonance")), 0.5);
            render(&mut e, 0.01);
            for k in 0..4 {
                let f = if k == 0 { &e.fm } else { &e.fm_l[k - 1] };
                assert_eq!(f.espectro.ligada(), k == l, "camada {l}: ligou a {k}");
            }
            // e desliga de novo com a forma 0
            e.set_param(idx(&format!("{pre}FmxForm")), 0.0);
            render(&mut e, 0.01);
            let f = if l == 0 { &e.fm } else { &e.fm_l[l - 1] };
            assert!(!f.espectro.ligada());
        }
        // a FORMA muda o som do FM-X; o SKIRT sozinho (forma 0) não
        let toca = |xs: &[(&str, f32)]| {
            let mut e = only(SEC_SYNTH);
            e.set_param(P_SYN_OSC_MODE, 3.0);
            for (n, v) in xs {
                e.set_param(idx(n), *v);
            }
            e.note_on(48, 100);
            e.note_on(60, 100);
            render(&mut e, 0.3).0
        };
        let antes = toca(&[]);
        let skirt = toca(&[("FmxSkirt", 7.0), ("FmxResonance", 1.0), ("FmxFormOps", 2.0)]);
        assert!(antes.iter().zip(&skirt).all(|(a, b)| a.to_bits() == b.to_bits()));
        let all = toca(&[("FmxForm", 1.0), ("FmxSkirt", 6.0)]);
        assert!(antes.iter().zip(&all).any(|(a, b)| (a - b).abs() > 1e-3));
        assert!(all.iter().all(|v| v.is_finite()));
    }

    /// As teclas que soam no FM-X (não soltas).
    fn no_fm(f: &KvFm) -> Vec<u8> {
        let mut v = f.teclas();
        v.sort_unstable();
        v
    }

    #[test]
    fn arpejo_toca_o_fmx_nas_quatro_camadas() {
        // 120 BPM em colcheias: um passo a cada 0,25 s
        for simd in [0, 8] {
            for l in 0..4 {
                let mut e = fmx_arp(1.0);
                e.set_simd(simd);
                if l > 0 {
                    let p = ["SynB", "SynC", "SynD"][l - 1];
                    e.set_param(idx(["SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn"][l - 1]), 1.0);
                    e.set_param(idx(&format!("{p}OscMode")), 3.0);
                    e.set_param(idx(&format!("{p}ArpMode")), 1.0);
                    e.set_param(idx(&format!("{p}ArpRate")), 120.0);
                }
                for n in [60, 64, 67] {
                    e.note_on(n, 100);
                }
                render(&mut e, 0.1);
                for quer in [60, 64, 67, 60] {
                    let f = if l == 0 { &e.fm } else { &e.fm_l[l - 1] };
                    assert_eq!(no_fm(f), [quer], "simd {simd} camada {l}");
                    let (x, _) = render(&mut e, 0.25);
                    assert!(rms(&x) > 1e-3, "mudo");
                }
                for n in [60, 64, 67] {
                    e.note_off(n);
                }
                render(&mut e, 0.02);
                let f = if l == 0 { &e.fm } else { &e.fm_l[l - 1] };
                assert!(no_fm(f).is_empty(), "nota presa: simd {simd} camada {l}");
            }
        }
    }

    #[test]
    fn arpejo_no_fmx_modos_pedal_e_hold() {
        // POLY toca o acorde inteiro; GATE solta no meio do passo
        for (modo, meio) in [(5.0, 3), (6.0, 0)] {
            let mut e = fmx_arp(modo);
            for n in [60, 64, 67] {
                e.note_on(n, 100);
            }
            render(&mut e, 0.05);
            assert_eq!(no_fm(&e.fm), [60, 64, 67]);
            render(&mut e, 0.15);
            assert_eq!(no_fm(&e.fm).len(), meio, "modo {modo}");
        }
        // o pedal segura as teclas, não os passos: continua uma nota por vez
        let mut e = fmx_arp(1.0);
        e.controller(64, 127);
        for n in [60, 64, 67] {
            e.note_on(n, 100);
        }
        render(&mut e, 0.1);
        for n in [60, 64, 67] {
            e.note_off(n);
        }
        for quer in [64, 67, 60] {
            render(&mut e, 0.25);
            assert_eq!(no_fm(&e.fm), [quer]);
        }
        e.controller(64, 0);
        render(&mut e, 0.02);
        assert!(no_fm(&e.fm).is_empty(), "preso depois do pedal");
        // KB HOLD: continua sem as teclas; o PANIC para
        e.set_param(E_ARP_HOLD, 1.0);
        e.note_on(60, 100);
        e.note_on(64, 100);
        render(&mut e, 0.1);
        e.note_off(60);
        e.note_off(64);
        render(&mut e, 0.25);
        assert_eq!(no_fm(&e.fm), [64]);
        e.panic();
        render(&mut e, 0.5);
        assert!(no_fm(&e.fm).is_empty(), "o PANIC não parou o HOLD");
    }

    #[test]
    fn desligar_o_arpejo_no_fmx_nao_prende_nem_corta() {
        for modo in [1.0, 5.0] {
            let mut e = fmx_arp(modo);
            e.note_on(60, 100);
            render(&mut e, 0.1);
            e.set_param(P_SYN_ARP_MODE, 0.0);
            // nota nova antes do próximo bloco: toca normal, sem arpejo, e não é cortada
            e.note_on(72, 100);
            e.set_param(E_ARP_HOLD, 1.0);
            render(&mut e, 0.1);
            e.set_param(E_ARP_HOLD, 0.0);
            render(&mut e, 0.5);
            assert_eq!(no_fm(&e.fm), [72], "modo {modo}");
            e.note_off(72);
            e.note_off(60);
            render(&mut e, 0.02);
            assert!(no_fm(&e.fm).is_empty());
            // ligar com uma nota segura solta a nota, como nos outros motores
            e.note_on(60, 100);
            render(&mut e, 0.1);
            e.set_param(P_SYN_ARP_MODE, modo);
            render(&mut e, 0.1);
            assert!(no_fm(&e.fm).is_empty());
        }
    }

    #[test]
    fn arpejo_em_grupo_segue_a_camada_a() {
        let mut e = KvEngine::new(48000.0);
        let bloco = |e: &mut KvEngine| e.render_add(&mut [0.0; 64], &mut [0.0; 64]);
        for (k, v) in [("ArpMode", 1.0), ("SynBArpMode", 2.0), ("ArpSwing", 0.5), ("SynBArpSwing", 0.2), ("SynCArpPattern", 9.0), ("SynDArpStepNotes20", 5.0)] {
            e.set_param(idx(k), v);
        }
        bloco(&mut e);
        assert_eq!((e.syn_l[0].arp, e.syn_l[0].arp_mais.swing, e.syn_l[1].arp_pattern), (ksyn::Arp::Down, 0.2, 9));
        e.set_param(idx("ArpGroup"), 1.0);
        bloco(&mut e);
        e.set_param(idx("SynBArpMode"), 4.0); // guardado para depois
        e.set_param(idx("ArpRate"), 77.0);
        bloco(&mut e);
        for s in &e.syn_l {
            assert_eq!((s.arp, s.arp_mais.swing, s.arp_pattern, s.arp_bpm, s.arp_desenho[19].linhas), (ksyn::Arp::Up, 0.5, 0, 77.0, 0));
        }
        e.set_param(idx("ArpGroup"), 0.0);
        bloco(&mut e);
        assert_eq!((e.syn_l[0].arp, e.syn_l[0].arp_mais.swing, e.syn_l[1].arp_pattern, e.syn_l[2].arp_desenho[19].linhas), (ksyn::Arp::Random, 0.2, 9, 5));
    }

    #[test]
    fn arpejo_no_fmx_igual_com_e_sem_simd() {
        // o bloco cortado na nota do arpejo dá o mesmo som, bit a bit, que uma amostra por vez
        let run = |simd: u8, os: f32| {
            let mut e = fmx_arp(3.0);
            e.set_simd(simd);
            e.set_param(idx("OversampleMode"), os);
            e.set_param(P_SYN_ARP_RATE, 287.0);
            for n in [48, 55, 60, 64] {
                e.note_on(n, 100);
            }
            render(&mut e, 1.5).0
        };
        for os in [0.0, 1.0] {
            let (a, b) = (run(0, os), run(8, os));
            assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()), "sobreamostragem {os}");
            assert!(janelas(&a).iter().any(|&v| v > 1e-3));
        }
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

    #[test]
    fn vocoder_vogais_e_microfone() {
        // vogais: o synth continua soando, com outro timbre, e no mesmo volume (±6 dB)
        let mut e = only(SEC_SYNTH);
        e.note_on(48, 100);
        let (a, _) = render(&mut e, 0.5);
        e.set_param(E_VOC_ON, 1.0);
        let (b, _) = render(&mut e, 0.5);
        let (ra, rb) = (rms(&a[12_000..]), rms(&b[12_000..]));
        assert!(ra > 1e-3 && rb > 1e-3);
        let db = 20.0 * (rb / ra).log10();
        assert!(db.abs() < 6.0, "vogais mudaram o volume em {db:.1} dB");
        // microfone mudo: o vocoder fecha; com voz: abre
        e.set_param(E_VOC_SOURCE, 1.0);
        let n = 24_000;
        let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        for c in (0..n).step_by(480) {
            e.render_with_input(&mut l[c..c + 480], &mut r[c..c + 480]);
        }
        let mudo = rms(&l[12_000..]);
        let (mut l, mut r): (Vec<f32>, Vec<f32>) =
            (0..n).map(|i| (i as f32 * 2.0 * std::f32::consts::PI * 300.0 / SR).sin() * 0.3).map(|x| (x, x)).unzip();
        for c in (0..n).step_by(480) {
            e.render_with_input(&mut l[c..c + 480], &mut r[c..c + 480]);
        }
        let voz = rms(&l[12_000..]);
        assert!(voz > 10.0 * mudo.max(1e-6), "microfone não abriu o vocoder ({mudo} -> {voz})");
    }

    #[test]
    fn polifonia_limita_vozes() {
        let mut e = only(SEC_SYNTH);
        e.set_param(E_SYN_POLY, 2.0);
        render(&mut e, 0.05);
        for k in [48, 52, 55, 60] {
            e.note_on(k, 100);
        }
        render(&mut e, 0.1);
        let ativas = e.va.active_voices();
        assert!(ativas <= 2, "{ativas} vozes tocando com POLIFONIA 2");
        // as camadas B a D seguem a mesma POLIFONIA
        for l in 0..3 {
            assert_eq!(e.syn_l[l].max_voices, 2, "camada {} fora da POLIFONIA", l + 2);
            assert_eq!(e.fm_l[l].max_voices, 2);
        }
    }

    #[test]
    fn note_off_de_outro_canal_nao_solta() {
        let mut e = KvEngine::new(SR);
        for sec in 0..3 {
            e.set_param(P_SEC_BASE + sec * SEC_STRIDE, 1.0);
        }
        e.set_param(E_MIDI_MULTI, 1.0);
        render(&mut e, 0.01);
        e.set_channel(2); // canal do synth
        e.note_on(62, 100);
        e.set_channel(1); // canal do piano: a mesma tecla solta em outro teclado
        e.note_off(62);
        assert_eq!(e.sec[SEC_SYNTH].keys_down, 1, "o note-off do canal 1 soltou a nota do canal 2");
        e.set_channel(2);
        e.note_off(62);
        assert_eq!(e.sec[SEC_SYNTH].keys_down, 0);
    }

    #[test]
    fn midi_por_secao_e_aceitar() {
        let mut e = KvEngine::new(SR);
        for sec in 0..3 {
            e.set_param(P_SEC_BASE + sec * SEC_STRIDE, 1.0);
        }
        e.set_param(E_MIDI_MULTI, 1.0);
        render(&mut e, 0.01);
        e.set_channel(2); // canal do synth
        e.note_on(60, 100);
        assert!(e.sec[SEC_SYNTH].keys_down == 1 && e.sec[SEC_PIANO].keys_down == 0 && e.sec[SEC_ORGAN].keys_down == 0);
        e.note_off(60);
        // pedal desligado nas entradas aceitas: CC64 ignorado
        e.set_param(E_ACCEPT_SUS, 0.0);
        render(&mut e, 0.01);
        e.controller(64, 127);
        assert!(!e.pedal);
        // expressão baixa o volume geral
        e.controller(11, 0);
        assert_eq!(e.expression, 0.0);
    }

    #[test]
    fn atraso_alinha_as_secoes_pelo_caminho_mais_lento() {
        // DESLIGADA: nada passa por sobreamostragem, nenhum atraso a mais
        let mut e = KvEngine::new(SR);
        render(&mut e, 0.05);
        assert!(e.lat_src_d.iter().flatten().all(|&d| d == 0));
        assert!(e.lat_chain_d.iter().all(|&d| d == 0));
        // ECO com piano e órgão: o órgão atrasa 36 amostras, o piano espera o mesmo tanto
        let mut e = only(SEC_PIANO);
        e.set_param(P_SEC_BASE + SEC_ORGAN * SEC_STRIDE, 1.0);
        e.set_param(X_OVERSAMPLE, 1.0);
        render(&mut e, 0.05);
        let os4 = crate::latcomp::lat::OS4.round() as usize;
        assert_eq!(e.lat_src_d[SEC_PIANO][0], os4);
        assert_eq!(e.lat_src_d[SEC_ORGAN][0], 0);
        // seção sozinha: nada para alinhar, nenhum atraso
        let mut e = only(SEC_ORGAN);
        e.set_param(X_OVERSAMPLE, 1.0);
        render(&mut e, 0.05);
        assert_eq!(e.lat_src_d[SEC_ORGAN][0], 0);
    }

    #[test]
    fn atraso_alinha_as_cadeias_com_amp() {
        // AMP ligado só na cadeia do piano: a do órgão espera as 36 amostras da válvula
        let mut e = only(SEC_PIANO);
        e.set_param(P_SEC_BASE + SEC_ORGAN * SEC_STRIDE, 1.0);
        e.set_param(E_FX_ALL_ON, 1.0);
        e.set_param(P_FX_BASE + SEC_PIANO * FX_STRIDE + 8, 1.0);
        render(&mut e, 0.05);
        let os4 = crate::latcomp::lat::OS4.round() as usize;
        assert_eq!(e.lat_chain_d[SEC_PIANO], 0);
        assert_eq!(e.lat_chain_d[SEC_ORGAN], os4);
        // sem o órgão, a cadeia do piano está sozinha e continua sem atraso a mais
        e.set_param(P_SEC_BASE + SEC_ORGAN * SEC_STRIDE, 0.0);
        render(&mut e, 0.05);
        assert_eq!(e.lat_chain_d[SEC_PIANO], 0);
    }

    /// 0.18.0: com núcleos extras o som é o mesmo, bit a bit, que num núcleo só (tudo ligado,
    /// todas as camadas, LAYER SLCT, sobreamostragem MAX, notas entrando e saindo).
    #[test]
    fn nucleos_extras_dao_o_mesmo_som_bit_a_bit() {
        let play = |workers: usize| {
            let mut e = KvEngine::new(SR);
            e.pool = crate::pool::Pool::new(workers);
            assert_eq!(e.pool.workers(), workers);
            for n in ["PianoOn", "SynthOn", "OrganOn", "PianoLayerBOn", "SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn", "OrganLayerBOn"] {
                e.set_param(idx(n), 1.0);
            }
            e.set_param(idx("PianoModel"), 1.0);
            e.set_param(idx("Unison"), 3.0);
            e.set_param(idx("SynBUnison"), 2.0);
            e.set_param(idx("SynDWaveform"), 4.0);
            e.set_param(idx("OversampleMode"), 2.0);
            for p in ["Synth", "Organ"] {
                e.set_param(idx(&format!("{p}AmpOn")), 1.0);
                e.set_param(idx(&format!("{p}DelayOn")), 1.0);
            }
            let mut out = Vec::new();
            for (k, key) in [48u8, 55, 60, 64, 67, 72].iter().enumerate() {
                e.note_on(*key, 90 + k as u8 * 5);
                let (l, r) = render(&mut e, 0.05);
                out.extend(l);
                out.extend(r);
                if k == 2 {
                    // cada camada do synth com a sua cadeia (LAYER SLCT) no meio da música
                    e.set_param(idx("SynthFxLayers"), 1.0);
                }
            }
            for key in [48u8, 60, 67] {
                e.note_off(key);
            }
            let (l, r) = render(&mut e, 0.2);
            out.extend(l);
            out.extend(r);
            out
        };
        let one = play(0);
        assert!(one.iter().any(|v| v.abs() > 1e-3));
        for w in [1, 3] {
            let many = play(w);
            assert!(one.iter().zip(&many).all(|(a, b)| a.to_bits() == b.to_bits()), "{w} núcleos extras");
        }
    }

    /// Erro (pânico) num trabalho de um núcleo extra chega à thread de áudio (a guarda do lib.rs
    /// conta e o motor segue no bloco seguinte).
    #[test]
    fn erro_num_nucleo_extra_vira_erro_do_render() {
        let mut e = KvEngine::new(SR);
        e.pool = crate::pool::Pool::new(2);
        let jobs = Jobs([0, 1, 2, 3, 4, 5].map(|_| std::cell::UnsafeCell::new(None)));
        assert!(e.pool.run(3, &jobs, run_job));
        assert!(!e.pool.run(3, &jobs, |_, i| assert!(i != 1, "erro de teste")));
        chord(&mut e);
        let (l, _) = render(&mut e, 0.1);
        assert!(l.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn programa_que_nao_aceita_bend_ou_pedal_solta_os_dois() {
        // o som depois de abrir um programa que não aceita: igual ao de quem nunca puxou nem pisou
        let toca = |gesto: bool| {
            let mut e = only(SEC_SYNTH);
            if gesto {
                e.pitch_bend(0.8);
                e.controller(64, 127);
                e.controller(1, 100);
                e.controller(CC_AFTERTOUCH, 90);
            }
            for p in [E_ACCEPT_SUS, E_ACCEPT_PBMOD, E_ACCEPT_AT] {
                e.set_param(p, 0.0);
            }
            render(&mut e, 0.1);
            // o gesto de soltar chega depois e é ignorado, como na vida real
            e.pitch_bend(0.0);
            e.controller(64, 0);
            e.note_on(60, 100);
            let mut v = render(&mut e, 0.5).0;
            e.note_off(60);
            v.extend(render(&mut e, 1.0).0);
            v
        };
        let (a, b) = (toca(false), toca(true));
        assert!(rms(&a[..24_000]) > 1e-3 && rms(&a[60_000..]) < 1e-4);
        assert!(a.iter().zip(&b).all(|(x, y)| x.to_bits() == y.to_bits()));
    }

    #[test]
    fn trocar_a_sobreamostragem_tocando_nao_estala_no_motor() {
        // antes: tocando o synth, trocar ECO ou MAX para DESLIGADA saltava ~8 vezes o passo normal
        let step = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
        // vários começos: a troca pega o som (e as reflexões da Leslie) em fases diferentes
        for (sec, atraso) in [SEC_SYNTH, SEC_ORGAN].into_iter().flat_map(|s| (0..12).map(move |k| (s, k * 37))) {
            let mut e = only(sec);
            chord(&mut e);
            let (l, _) = render(&mut e, 1.0);
            let mut antes = [vec![0.0; atraso], vec![0.0; atraso]];
            let [al, ar] = &mut antes;
            e.render_add(al, ar);
            let normal = step(&l[24_000..]);
            for os in [1.0, 2.0, 0.0, 2.0, 1.0, 0.0] {
                e.set_param(X_OVERSAMPLE, os);
                let (l, r) = render(&mut e, 0.1);
                assert!(l.iter().chain(&r).all(|x| x.is_finite()));
                let s = step(&l);
                assert!(s < normal * 1.5 + 1e-3, "seção {sec}, começo {atraso}, nível {os}: salto {s} (normal {normal})");
                assert_eq!(e.os_level, os as u8, "a troca tem que acontecer em 0,1 s");
            }
        }
    }

    fn idx(name: &str) -> usize {
        (0..NUM_PARAMS).find(|&i| param_info(i).unwrap().0 == name).unwrap_or_else(|| panic!("{name}"))
    }

    #[test]
    fn fita_e_trafo_nao_deixam_denormais_no_silencio() {
        // antes: no silêncio depois da nota, o estado dos filtros da FITA e do TRAFO caía até
        // números denormais e o bloco ficava ~17 vezes mais lento
        let mut e = only(SEC_SYNTH);
        e.set_param(idx("TapeOn"), 1.0);
        e.set_param(idx("TrafoOn"), 1.0);
        e.note_on(60, 100);
        render(&mut e, 0.5);
        e.note_off(60);
        let (l, r) = render(&mut e, 20.0);
        let sub = l.iter().chain(&r).filter(|x| x.is_subnormal()).count();
        assert_eq!(sub, 0, "{sub} amostras denormais na saída");
        assert!(e.trafo.flux.iter().all(|f| !f.is_subnormal()));
        // e o fim fica em silêncio de verdade
        assert!(l[l.len() - 4800..].iter().chain(&r[r.len() - 4800..]).all(|x| x.abs() < 1e-20));
    }

    #[test]
    fn protecao_de_pico_segura_o_acorde_forte() {
        // acorde de 10 notas na força máxima com piano, synth e órgão: antes passava de +5 dBFS
        let mut e = KvEngine::new(SR);
        for n in ["PianoOn", "SynthOn", "OrganOn"] {
            e.set_param(idx(n), 1.0);
        }
        for k in [36u8, 43, 48, 52, 55, 60, 64, 67, 72, 76] {
            e.note_on(k, 127);
        }
        let (l, r) = render(&mut e, 2.0);
        let pk = l.iter().chain(&r).fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(pk < 1.0, "pico {pk}");
        assert!(pk > 0.8, "pico {pk}: a proteção não deveria esmagar o som");
    }

    /// VOLUME DA SAIDA: +6 dB sobe o som exatamente 6 dB enquanto a proteção não age, e a saída
    /// continua abaixo de 0 dBFS com o reforço no máximo.
    #[test]
    fn volume_da_saida_sobe_o_som_sem_estourar() {
        let toca = |db: f32, teclas: &[u8], vel: u8| {
            let mut e = only(SEC_PIANO);
            e.set_param(idx("PianoModel"), 1.0);
            e.set_param(idx("OutputBoost"), db);
            render(&mut e, 0.2); // o volume anda devagar até o valor novo
            for k in teclas {
                e.note_on(*k, vel);
            }
            render(&mut e, 1.0).0
        };
        let (a, b) = (toca(0.0, &[60], 80), toca(6.0, &[60], 80));
        let db = 20.0 * (rms(&b) / rms(&a)).log10();
        assert!((db - 6.0).abs() < 0.05, "subiu {db} dB");
        let c = toca(18.0, &[36, 43, 48, 52, 55, 60, 64, 67], 127);
        let pk = c.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(pk < 1.0 && pk > 0.8, "pico {pk}");
    }

    #[test]
    fn camadas_do_synth_somam_e_tem_parametros_proprios() {
        let mut e = only(SEC_SYNTH);
        e.note_on(57, 100);
        let (a, _) = render(&mut e, 0.3);
        let ra = rms(&a[4800..]);
        // liga a camada B com outra forma de onda: soa mais (soma) e o timbre muda
        e.set_param(idx("SynthLayerBOn"), 1.0);
        e.set_param(idx("SynBWaveform"), 4.0); // seno
        e.note_off(57);
        render(&mut e, 0.5);
        e.note_on(57, 100);
        let (b, _) = render(&mut e, 0.3);
        assert!(rms(&b[4800..]) > ra * 1.1, "camada B não somou");
        // só a B (A desligada): seno é bem mais escuro que a serra da A
        e.set_param(idx("SynthLayerAOn"), 0.0);
        let (c, _) = render(&mut e, 0.3);
        assert!(brightness(&c[9600..]) < 0.5 * brightness(&a[4800..]));
        assert!(param_info(NUM_PARAMS - 1).is_some());
    }

    #[test]
    fn nomes_dos_parametros_sao_unicos() {
        let mut seen = std::collections::HashSet::new();
        for i in 0..NUM_PARAMS {
            let n = param_info(i).unwrap().0;
            assert!(n.starts_with("Reserved") || seen.insert(n.clone()), "nome repetido: {n}");
        }
        assert_eq!(idx("SynDWaveform"), E_SYN_D + 1);
        assert_eq!(idx("OrganBReverbMix"), X_XFX_BASE + 4 * FX_STRIDE + FX_REV_MIX);
        assert_eq!(idx("SynthRigCabIR"), X_CAB_IR + 1);
        assert_eq!(idx("LeslieIR"), X_LES_IR);
        assert_eq!(idx("SynDMorphPedalVol"), X_BODY_IR - 1);
        assert_eq!(idx("PianoBodyMix"), X_BODY_MIX);
        assert_eq!(idx("OversampleMode"), X_SYN3_BASE - 1);
        assert_eq!(idx("Fm4Op1Level"), X_SYN3_BASE);
        assert_eq!(idx("SynDFm4Feedback"), X_FM4_AA - 1);
        assert_eq!(idx("SynDFm4AntiAlias"), X_RHODES_VAR - 1);
        assert_eq!(idx("ClavVariant"), X_OUT_BOOST - 1);
        assert_eq!(idx("OutputBoost"), X_REALISMO - 1);
        assert_eq!(idx("Realism"), X_ARP_DES - 1);
        assert_eq!(idx("ArpStepNotes1"), X_ARP_DES);
        assert_eq!(idx("SynBArpStepExtra16"), X_ARP_DES + ARP_DES_N + 47);
        assert_eq!(idx("SynDArpPolyDir"), X_ARP_CAMADA - 1);
        assert_eq!(idx("SynDArpPatternLength"), X_ARP_MAIS - 1);
        assert_eq!(idx("ArpStepNotes17"), X_ARP_MAIS);
        assert_eq!(idx("SynCArpSlot"), X_ARP_MAIS + 2 * ARP_MAIS_N + 48 + 12);
        assert_eq!(idx("ArpGroup"), X_MASTER_MONO - 1);
        assert_eq!(idx("MasterMonoOn"), X_MASTER_MONO);
        assert_eq!(idx("MasterBassMonoHz"), X_SYN_TOLER - 1);
        assert_eq!(idx("SynthVoiceTolerance"), X_PNO_TEMPER - 1);
        // Acústicos 3 vem depois, no fim da tabela
        assert_eq!(idx("PianoTemper"), X_PNO_TEMPER);
        assert_eq!(idx("PianoTemperCents0"), X_PNO_TEMPER_CENTS);
        assert_eq!(idx("PianoTemperCents11"), X_PNO_TEMPER_CENTS + 11);
        assert_eq!(idx("PianoNoteDb21"), X_PNO_NOTA_DB);
        assert_eq!(idx("PianoNoteCents108"), X_PNO_NOTA_CENTS + 87);
        assert_eq!(idx("PianoNoteHard108"), X_PNO_ELET_VOZ - 1);
        assert_eq!(idx("PianoElecVoice"), X_MOOG_BASE - 1);
        // FIDELIDADE MOOG (0.57.0), um bloco por camada
        assert_eq!(idx("Osc3Level"), X_MOOG_BASE);
        assert_eq!(idx("SynBOsc3Level"), X_MOOG_BASE + MOOG_N);
        assert_eq!(idx("SynDFilterOverload"), X_VCO_BASE - 1);
        // VCO SUB (motor 21, 0.59.0) depois, um bloco por camada
        assert_eq!(idx("VcoSawLevel"), X_VCO_BASE);
        assert_eq!(idx("SynBVcoSawLevel"), X_VCO_BASE + VCO_N);
        assert_eq!(idx("SynDEnvLfoTrigOn"), X_FMX_BASE - 1);
        // FORMAS ESPECTRAIS do FM-X (0.61.0) no fim, uma por camada
        assert_eq!(idx("FmxForm"), X_FMX_BASE);
        assert_eq!(idx("SynBFmxForm"), X_FMX_BASE + FMX_N);
        assert_eq!(idx("SynDFmxFormOps"), NUM_PARAMS - 1);
        // o GROUP leva cada ajuste de arpejo ao mesmo ajuste das outras camadas
        for j in 0..ARP_CAMADA_N {
            let a = param_info(arp_indice(0, j)).unwrap().0;
            assert!(a.starts_with("Arp"), "{a}");
            for (l, p) in ["SynB", "SynC", "SynD"].iter().enumerate() {
                assert_eq!(param_info(arp_indice(l + 1, j)).unwrap().0, format!("{p}{a}"));
                assert_eq!(arp_lugar(arp_indice(l + 1, j)), Some((l + 1, j)));
            }
        }
        assert_eq!(idx("SynBUniDetune"), X_SYN2_BASE + SYN2_N);
        assert_eq!(idx("UniDetune"), X_SYN2_BASE);
    }

    #[test]
    fn camada_d_do_synth_soma() {
        let mut e = only(SEC_SYNTH);
        e.note_on(57, 100);
        let (a, _) = render(&mut e, 0.3);
        e.set_param(idx("SynthLayerAOn"), 0.0);
        e.set_param(idx("SynthLayerDOn"), 1.0);
        e.set_param(idx("SynDWaveform"), 4.0); // seno
        e.note_off(57);
        render(&mut e, 0.5);
        e.note_on(57, 100);
        let (d, _) = render(&mut e, 0.3);
        assert!(rms(&d[4800..]) > 0.01, "camada D muda");
        assert!(brightness(&d[4800..]) < 0.5 * brightness(&a[4800..]));
        // desligar a D solta as notas dela
        e.set_param(idx("SynthLayerDOn"), 0.0);
        let (z, _) = render(&mut e, 0.5);
        assert!(rms(&z[19200..]) < 1e-4);
    }

    #[test]
    fn zona_de_teclado() {
        let mut e = only(SEC_ORGAN);
        e.set_param(idx("OrganKeyLow"), 60.0);
        e.note_on(48, 100);
        let (a, _) = render(&mut e, 0.2);
        assert!(rms(&a) < 1e-5, "nota fora da zona tocou");
        e.note_on(64, 100);
        let (b, _) = render(&mut e, 0.2);
        assert!(rms(&b[4800..]) > 0.01);
        e.note_off(64);
        e.note_off(48);
    }

    #[test]
    fn efeito_por_camada() {
        // piano B com delay só nele: com TODAS a cadeia da seção (sem delay) vale para as duas
        let run = |per: bool| {
            let mut e = only(SEC_ORGAN);
            e.set_param(idx("OrganLayerAOn"), 0.0);
            e.set_param(idx("OrganLayerBOn"), 1.0);
            e.set_param(idx("OrganBDelayOn"), 1.0);
            e.set_param(idx("OrganBDelayTime"), 300.0);
            e.set_param(idx("OrganBDelayMix"), 0.5);
            e.set_param(idx("OrganFxLayers"), if per { 1.0 } else { 0.0 });
            e.note_on(60, 100);
            render(&mut e, 0.1);
            e.note_off(60);
            let (t, _) = render(&mut e, 0.5);
            rms(&t[9600..])
        };
        let (todas, por) = (run(false), run(true));
        assert!(todas < 1e-3, "sem delay a cauda acaba: {todas}");
        assert!(por > 3.0 * todas.max(1e-5), "delay da camada B: {por} vs {todas}");
    }

    #[test]
    fn entrada_do_microfone() {
        // microfone só na entrada 2: "1+2" e "2" o ouvem, "1" não; o ganho multiplica
        let run = |input: f32, gain: f32| {
            let mut e = only(SEC_SYNTH);
            e.set_param(idx("VocOn"), 1.0);
            e.set_param(idx("VocSourceMode"), 1.0);
            e.set_param(X_MIC_INPUT, input);
            e.set_param(X_MIC_GAIN, gain);
            e.apply_params();
            let mut l = vec![0.0f32; 480];
            let mut r: Vec<f32> = (0..480).map(|i| (i as f32 * 0.05).sin() * 0.5).collect();
            e.render_with_input(&mut l, &mut r);
            rms(&e.mic[..480])
        };
        let (mix, um, dois) = (run(0.0, 0.0), run(1.0, 0.0), run(2.0, 0.0));
        assert!(um == 0.0 && dois > 0.3 && (mix - dois / 2.0).abs() < 1e-4, "{mix} {um} {dois}");
        assert!((run(2.0, 20.0) / dois - 10.0).abs() < 1e-3);
    }

    #[test]
    fn midi_trig_recomeca_o_lfo() {
        // trêmolo lento: com MIDI TRIG duas notas iguais começam no mesmo ponto do LFO
        let run = |trig: bool| {
            let mut e = only(SEC_ORGAN);
            e.set_param(idx("OrganMod1On"), 1.0);
            e.set_param(idx("OrganMod1Rate"), 0.5);
            e.set_param(idx("OrganMod1Amount"), 1.0);
            e.set_param(idx("OrganModTrig"), if trig { 1.0 } else { 0.0 });
            e.set_param(P_ORG_ROT_ON, 0.0);
            e.note_on(60, 100);
            let (a, _) = render(&mut e, 0.3);
            e.note_off(60);
            render(&mut e, 0.73);
            e.note_on(60, 100);
            let (b, _) = render(&mut e, 0.3);
            (rms(&a[2400..9600]), rms(&b[2400..9600]))
        };
        let (a, b) = run(true);
        assert!((a - b).abs() < 0.1 * a, "com MIDI TRIG: {a} {b}");
        let (a, b) = run(false);
        assert!((a - b).abs() > 0.1 * a, "sem MIDI TRIG o LFO continua: {a} {b}");
    }

    #[test]
    fn arpejo_com_padrao_e_atraso_do_vibrato() {
        let mut s = crate::synth::KvSynth::new(SR);
        s.arp = crate::synth::Arp::Up;
        s.arp_bpm = 120.0;
        s.release = 0.01;
        s.arp_pattern = 2; // pausa, nota, pausa, nota...
        s.arp_plen = 4;
        s.note_on(60, 100);
        // a primeira colcheia (0,25 s) é pausa
        let mut first = 0.0f32;
        for _ in 0..(0.2 * SR) as usize {
            first = first.max(s.render_frame()[0].abs());
        }
        let mut second = 0.0f32;
        for _ in 0..(0.25 * SR) as usize {
            second = second.max(s.render_frame()[0].abs());
        }
        assert!(first < 1e-4 && second > 0.05, "{first} {second}");
        let e = KvEngine::new(SR);
        e.set_param(X_VIB_DELAY, 1.5);
        e.set_param(X_ARP_PATTERN, 3.0);
        let mut e = e;
        render(&mut e, 0.01);
        assert_eq!(e.va.vib_delay, 1.5);
        assert_eq!(e.syn_l[2].arp_pattern, 3);
        // RITMO e PASSOS por camada: sem escolha própria valem os da A
        e.set_param(idx("SynCArpPattern"), 9.0);
        e.set_param(idx("SynCArpPatternLength"), 5.0);
        e.set_param(X_ARP_PLEN, 12.0);
        render(&mut e, 0.01);
        assert_eq!([e.va.arp_pattern, e.syn_l[0].arp_pattern, e.syn_l[1].arp_pattern, e.syn_l[2].arp_pattern], [3, 3, 9, 3]);
        assert_eq!([e.va.arp_plen, e.syn_l[0].arp_plen, e.syn_l[1].arp_plen, e.syn_l[2].arp_plen], [12, 12, 5, 12]);
    }

    /// Volume (dB) da mesma nota nas camadas A e B, com a B ligada em horas diferentes: devolve o maior
    /// menos o menor entre as horas, a pior das notas.
    fn varia_a_mais_b(ajustes: &[(&str, f32)], antes: &str, depois: &str) -> f32 {
        let notas = [40u8, 52, 60, 67, 79];
        let mut faixa = [(f32::MAX, f32::MIN); 5];
        for hora in [0usize, 3, 12, 33] {
            let mut e = only(SEC_ORGAN);
            e.set_param(idx("OrganLayerAOn"), 0.0);
            for (n, v) in ajustes {
                e.set_param(idx(n), *v);
            }
            e.set_param(idx(antes), 1.0);
            let mut toca = |e: &mut KvEngine, k: u8, blocos: usize| {
                e.note_on(k, 100);
                let mut soma = 0f64;
                for _ in 0..blocos {
                    let (mut l, mut r) = ([0f32; 256], [0f32; 256]);
                    e.render_add(&mut l, &mut r);
                    soma += l.iter().chain(&r).map(|x| f64::from(*x).powi(2)).sum::<f64>();
                }
                e.note_off(k);
                (10.0 * (soma / (blocos * 512) as f64).max(1e-20).log10()) as f32
            };
            toca(&mut e, 55, 5 + hora);
            e.set_param(idx(depois), 1.0);
            toca(&mut e, 57, 40);
            for (k, f) in notas.iter().zip(&mut faixa) {
                let v = toca(&mut e, *k, 40);
                *f = (f.0.min(v), f.1.max(v));
            }
        }
        faixa.iter().map(|f| f.1 - f.0).fold(0.0, f32::max)
    }

    /// O vento, os contatos e a Leslie já mexem um pouco no volume de um órgão sozinho; as duas camadas
    /// juntas não podem variar mais que ele.
    #[test]
    fn orgao_a_mais_b_com_o_mesmo_volume() {
        let mut ruins = Vec::new();
        for (real, a, b) in [(0.0, 0.0, 0.0), (0.0, 1.0, 1.0), (1.0, 0.0, 0.0), (1.0, 1.0, 1.0), (1.0, 2.0, 2.0), (1.0, 3.0, 3.0), (1.0, 1.0, 2.0)] {
            for (rot, vib) in [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0)] {
                let aj = [("Realism", real), ("OrganModel", a), ("OrgBOrganModel", b), ("RotaryOn", rot), ("VibOn", vib), ("OrgBVibOn", vib), ("VibType", 5.0), ("OrgBVibType", 5.0)];
                let so = varia_a_mais_b(&aj, "OrganLayerAOn", "OrganLayerAOn");
                for (antes, depois) in [("OrganLayerAOn", "OrganLayerBOn"), ("OrganLayerBOn", "OrganLayerAOn")] {
                    let v = varia_a_mais_b(&aj, antes, depois);
                    eprintln!("real {real} modelos {a}+{b} leslie {rot} vibrato {vib} {depois} depois: sozinho {so:.2}, juntas {v:.2} dB");
                    if v > so + 1.0 {
                        ruins.push((real, a, b, rot, vib, depois, so, v));
                    }
                }
            }
        }
        assert!(ruins.is_empty(), "{ruins:?}");
    }

    #[test]
    fn orgao_b_piano_b_solo_transpose_panic() {
        let mut e = only(SEC_ORGAN);
        e.set_param(idx("OrganLayerAOn"), 0.0);
        e.set_param(idx("OrganLayerBOn"), 1.0);
        e.note_on(60, 100);
        let (a, _) = render(&mut e, 0.3);
        assert!(rms(&a[4800..]) > 1e-3, "órgão B mudo");
        // SOLO no piano cala o órgão
        e.set_param(P_SOLO, 1.0);
        let (b, _) = render(&mut e, 0.3);
        assert!(rms(&b[9600..]) < 1e-4);
        e.set_param(P_SOLO, 0.0);
        // TRANSPOSE: a tecla 60 vira 62
        e.set_param(P_TRANSPOSE, 2.0);
        render(&mut e, 0.01);
        e.note_on(64, 100);
        assert_eq!(e.sec[SEC_ORGAN].held[64], 66);
        // PANIC solta tudo
        e.set_param(E_PANIC, 1.0);
        render(&mut e, 0.01);
        assert_eq!(e.sec[SEC_ORGAN].keys_down, 0);
    }

    /// Repetir uma nota com o pedal no fundo não pode deixar o synth contando uma tecla a mais: o KB HOLD
    /// deixava de começar um acorde novo depois disso.
    #[test]
    fn repetir_a_nota_no_pedal_nao_prende_o_kb_hold() {
        let mut e = only(SEC_SYNTH);
        e.set_param(idx("ArpMode"), 1.0);
        e.controller(64, 127);
        for _ in 0..3 {
            e.note_on(60, 100);
            e.note_off(60);
        }
        e.controller(64, 0);
        e.set_param(idx("ArpHold"), 1.0);
        for n in [64, 67] {
            e.note_on(n, 100);
            e.note_off(n);
        }
        assert_eq!(e.va.teclas_do_arpejo(), vec![67], "o 2º toque começa um acorde novo");
    }

    /// PANIC com o pedal no fundo cala todos os pianos (o som de antes seguia até acabar sozinho).
    #[test]
    fn panic_com_o_pedal_no_fundo_cala_todos_os_pianos() {
        let mut falhas = Vec::new();
        for real in [0.0, 1.0] {
            for m in 1..=12 {
                let mut e = only(SEC_PIANO);
                e.set_param(idx("PianoModel"), m as f32);
                e.set_param(X_REALISMO, real);
                e.controller(64, 127);
                e.note_on(48, 110);
                let (a, _) = render(&mut e, 0.3);
                e.set_param(E_PANIC, 1.0);
                render(&mut e, 1.0);
                let (b, _) = render(&mut e, 0.2);
                let (x, y) = (rms(&a), rms(&b));
                if x < 1e-4 || y > 0.02 * x {
                    falhas.push(format!("modelo {m} realismo {real}: {x:.5} -> {y:.5}"));
                }
            }
        }
        assert!(falhas.is_empty(), "{falhas:#?}");
    }

    /// `.nsmp4` mínimo: uma amostra mono (onda quadrada de 220 Hz), sem mapa de zonas.
    pub(crate) fn tiny_nsmp() -> Vec<u8> {
        let rate = 44_100u16;
        let frames_per = 32usize;
        let mut data = Vec::new();
        let mut t = 0usize;
        for _ in 0..200 {
            // ordem 0, 16 bits, 32 quadros mono: 16 palavras de 32 bits
            let w: u32 = (frames_per as u32) | (15 << 19);
            data.extend_from_slice(&w.to_be_bytes());
            for _ in 0..frames_per / 2 {
                let mut word = 0u32;
                for _ in 0..2 {
                    let v: i16 = if (t / 100) % 2 == 0 { 4000 } else { -4000 };
                    word = (word << 16) | u32::from(v as u16);
                    t += 1;
                }
                data.extend_from_slice(&word.to_be_bytes());
            }
        }
        let mut stk = vec![0u8; 0x44];
        stk[0..4].copy_from_slice(&1u32.to_be_bytes());
        stk[5] = 57; // A3 = 220 Hz
        stk[6..8].copy_from_slice(&rate.to_be_bytes());
        stk[8] = 1;
        stk[0x29] = 1; // sem loop
        stk[0x39..0x3D].copy_from_slice(&0f32.to_be_bytes());
        stk.extend_from_slice(&data);
        let mut f = vec![0u8; 0x3C];
        f[0..4].copy_from_slice(b"CBIN");
        f[0x2C..0x30].copy_from_slice(b"NSMP");
        let mut hdr = vec![0u8; 42];
        hdr[10..18].copy_from_slice(b"Quadrada");
        for (tag, pl) in [(b"\0hdr", &hdr), (b"\0stk", &stk)] {
            f.extend_from_slice(tag);
            f.extend_from_slice(&[0u8; 4]);
            f.extend_from_slice(&(pl.len() as u32).to_be_bytes());
            f.extend_from_slice(pl);
        }
        f
    }

    #[test]
    fn amostra_nord_toca_na_camada_do_synth_e_volta_ao_motor() {
        let dir = std::env::temp_dir().join(format!("kv_synsmp_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        // a amostra dentro de um backup, como vem da Nord
        let zip = crate::nordlib::tests::stored_zip(&[("Sample/Teste/Quadrada 4.0.nsmp4", &tiny_nsmp())]);
        let backup = dir.join("b.ns4b");
        std::fs::write(&backup, zip).unwrap();
        let path = format!("{}::Sample/Teste/Quadrada 4.0.nsmp4", backup.display());

        let mut e = only(SEC_SYNTH);
        e.load_piano(Path::new(&format!("SL1|{path}")));
        for _ in 0..200 {
            render(&mut e, 0.01);
            if e.smp_live(0) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(e.smp_live(0), "amostra não abriu: {}", e.synth_sample_status(0));
        e.note_on(57, 110);
        let (a, _) = render(&mut e, 0.1);
        assert!(rms(&a[480..]) > 1e-3, "camada A muda");
        // a quadrada da amostra: 220 Hz = 22 ciclos (44 cruzamentos) em 0,1 s
        let flips = a.windows(2).filter(|w| (w[0] > 0.0) != (w[1] > 0.0)).count();
        assert!((38..=50).contains(&flips), "não é a amostra: {flips} cruzamentos");
        e.note_off(57);
        render(&mut e, 1.0);
        // "SL1|" tira a amostra: a camada volta ao motor do synth
        e.load_piano(Path::new("SL1|"));
        assert!(!e.smp_live(0));
        e.note_on(57, 110);
        let (b, _) = render(&mut e, 0.1);
        assert!(rms(&b[480..]) > 1e-3, "o synth não voltou");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn blocos_das_camadas_tem_os_parametros_certos() {
        assert_eq!(MAIN_PARAMS[SYN_LAYER_IDX[0]].name, "OscMode");
        assert_eq!(MAIN_PARAMS[*SYN_LAYER_IDX.last().unwrap()].name, "FmAlgorithm");
        assert_eq!(MAIN_PARAMS[ORG_LAYER_IDX[0]].name, "OrganModel");
        assert_eq!(MAIN_PARAMS[ORG_LAYER_IDX[16]].name, "OrganClick");
        assert!(E_ORG_B + ORG_LAYER_IDX.len() <= NUM_PARAMS);
        assert!(E_SYN_C >= E_SYN_B + SYN_LAYER_IDX.len() && E_ORG_B >= E_SYN_C + SYN_LAYER_IDX.len());
    }
}
