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

mod parametros;
pub use parametros::*;
mod secoes;
use secoes::*;
mod aplica;
mod notas;
mod render;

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
}

/// Diagnóstico: contadores lidos por um fio separado que grava `diag.txt` uma vez por segundo.
pub mod diag;
#[cfg(test)]
pub(crate) mod tests;
