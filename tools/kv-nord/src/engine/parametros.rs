//! A tabela de parâmetros: números, nomes, faixas e padrões.

use super::*;

pub struct ParamInfo {
    pub name: &'static str,
    pub min: f32,
    pub max: f32,
    pub def: f32,
}

pub(super) const fn p(name: &'static str, min: f32, max: f32, def: f32) -> ParamInfo {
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
pub(super) const EP_REC_TRIM: f32 = 0.4;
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
pub(super) const ARP_N: usize = 16;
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
pub(super) const ARP_CAMADA_N: usize = 4 + ARP_DES_N + ARP_MAIS_N;
/// posição do ArpSyncMode em SYN2_PARAMS (um teste confere)
pub(super) const SYN2_ARP_SYNC: usize = 27;
/// O parâmetro de arpejo `j` na camada `l` (0 = A)
pub(super) fn arp_indice(l: usize, j: usize) -> usize {
    match j {
        0..=2 if l == 0 => P_SYN_ARP_MODE + j,
        0..=2 => [E_SYN_B, E_SYN_C, E_SYN_D][l - 1] + (P_SYN_ARP_MODE - SYN_LAYER_IDX[0]) + j,
        3 => X_SYN2_BASE + l * SYN2_N + SYN2_ARP_SYNC,
        _ if j < 4 + ARP_DES_N => X_ARP_DES + l * ARP_DES_N + j - 4,
        _ => X_ARP_MAIS + l * ARP_MAIS_N + j - 4 - ARP_DES_N,
    }
}

/// O contrário: camada e número do parâmetro de arpejo
pub(super) fn arp_lugar(i: usize) -> Option<(usize, usize)> {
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
pub(super) const OS_FADE_SECONDS: f32 = 0.005;
/// Silêncio depois da troca, até o som passar pelos filtros novos (atraso máximo ~90 amostras) e
/// pelas reflexões da caixa da Leslie (até 17,9 ms): com 3 ms elas repetiam o degrau da troca já
/// com o volume de volta, um estalo pequeno no órgão.
pub(super) const OS_HOLD_SECONDS: f32 = 0.022;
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
pub(super) const LAYER_NAMES: [&str; 4] = ["A", "B", "C", "D"];
pub(super) const EDIT_PARAMS: [ParamInfo; 40] = [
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
pub(super) const TRAFO_PARAMS: [ParamInfo; 2] = [
    p("TrafoOn", 0.0, 1.0, 0.0),
    p("TrafoDrive", -12.0, 12.0, 0.0),
];
pub(super) const VOC_PARAMS: [ParamInfo; 20] = [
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
pub(super) const FX_PARAMS: [ParamInfo; FX_STRIDE] = [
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
pub(super) const MAIN_PARAMS: [ParamInfo; P_FX_BASE] = [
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
pub(super) const FX_PREFIX: [&str; 4] = ["Piano", "Synth", "Organ", "Master"];
pub(super) const AMP_PARAMS: [ParamInfo; AMP_STRIDE] = [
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
pub(super) fn rig_section(i: usize) -> Option<usize> {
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
pub(super) fn body_ir(slot: &mut crate::irconv::IrSlot, mix: f32, l: &mut [f32], r: &mut [f32]) {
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
