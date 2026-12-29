//! Programas do Stage 3 e do Stage 4 traduzidos para os parâmetros do KV.

use super::*;

// ------------------------------------------------------------------ programas do Stage 4

/// Hash do nome do timbre que o programa guarda (MurmurHash2 com leitura big-endian de 4 bytes,
/// semente = tamanho do nome, 0 vira 1). O programa não guarda o nome, só este número.
pub fn name_hash(stem: &str) -> u32 {
    const M: u32 = 0x5bd1_e995;
    let d = stem.as_bytes();
    let mut h = d.len() as u32;
    let mut chunks = d.chunks_exact(4);
    for c in &mut chunks {
        let mut k = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        k = k.wrapping_mul(M);
        k ^= k >> 24;
        k = k.wrapping_mul(M);
        h = h.wrapping_mul(M) ^ k;
    }
    let r = chunks.remainder();
    if r.len() == 3 {
        h ^= u32::from(r[2]) << 16;
    }
    if r.len() >= 2 {
        h ^= u32::from(r[1]) << 8;
    }
    if !r.is_empty() {
        h ^= u32::from(r[0]);
        h = h.wrapping_mul(M);
    }
    h ^= h >> 13;
    h = h.wrapping_mul(M);
    h ^= h >> 15;
    if h == 0 { 1 } else { h }
}

/// Bits lidos do mais significativo para o menos (como o Nord grava os programas).
pub(crate) fn bits(b: &[u8], at: usize, n: usize) -> u32 {
    let mut v = 0u32;
    for i in at..at + n {
        let byte = b.get(i / 8).copied().unwrap_or(0);
        v = (v << 1) | u32::from((byte >> (7 - i % 8)) & 1);
    }
    v
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrganLayer {
    pub on: bool,
    /// 0 B3, 1 Vox, 2 Farfisa, 3 Pipe 1, 4 Pipe 2 (o "B3 Bass" do Nord vira B3)
    pub model: u8,
    pub drawbars: [u8; 9],
    pub vib: bool,
    /// percussão: ligada, terceira, rápida, suave
    pub perc: [bool; 4],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ns4Program {
    /// seções ligadas: órgão, piano, synth
    pub org_on: bool,
    pub pno_on: bool,
    pub syn_on: bool,
    /// camadas A/B do piano: ligada, tipo (0 Grand .. 5 Misc), hash do nome do .npno
    pub piano: [(bool, u8, u32); 2],
    /// camadas A/B/C do synth: ligada, hash da amostra (0 = oscilador, sem amostra)
    pub synth: [(bool, u32); 3],
    pub organ: [OrganLayer; 2],
    /// som de cada camada do synth já nos parâmetros do synth do KV (nome, valor)
    pub synth_kv: [Vec<(&'static str, f32)>; 3],
    /// volume das camadas (0..1): piano A/B, synth A/B/C, órgão A/B
    pub levels: [f32; 7],
    /// efeitos de cada seção já nos parâmetros do KV ("PianoDelayOn", "OrganRotaryFast"...)
    pub fx: Vec<(String, f32)>,
    /// os valores de `synth_kv` valem também na camada com amostra (teclados em que o synth é só
    /// de amostras: oitava, ataque, queda, filtro)
    pub som_na_amostra: bool,
}

/// Bloco de efeitos de uma camada do Nord (0x36, 55 bytes: MOD 1, MOD 2, AMP/EQ, compressor,
/// delay, reverb) -> parâmetros da cadeia de efeitos da seção `sec` do KV.
pub(super) fn fx_block_kv(b: &[u8], sec: &str, out: &mut Vec<(String, f32)>) {
    let mut put = |k: &str, v: f32| out.push((format!("{sec}{k}"), v));
    let n7 = |at: usize| bits(b, at, 7) as f32 / 127.0;
    // velocidade dos MOD: 0,05..12 Hz em escala logarítmica
    let rate = |x: f32| 0.05 * 240f32.powf(x);
    // MOD 1: Nord AutoPan x2, Trem x2, RingMod x2, A-Wah x2, Wah x2, Pump x2
    // -> KV 0 Trem, 1 AutoPan, 2 Ring, 3 Wah, 4 A-Wah, 5 Pump
    put("Mod1On", bits(b, 8, 1) as f32);
    put("Mod1Type", [1.0, 1.0, 0.0, 0.0, 2.0, 2.0, 4.0, 4.0, 3.0, 3.0, 5.0, 5.0][(bits(b, 72, 4) as usize).min(11)]);
    put("Mod1Rate", rate(n7(10)));
    put("Mod1Amount", n7(41));
    // MOD 2: Nord Phaser x2, Flanger x2, Chorus, Vibe x2, Ensemble x2, Spin x3
    // -> KV 0 Chorus, 1 Flanger, 2 Phaser, 3 Vibe, 4 Spin, 5 Ensemble
    put("Mod2On", bits(b, 76, 1) as f32);
    put("Mod2Type", [2.0, 2.0, 1.0, 1.0, 0.0, 3.0, 3.0, 5.0, 5.0, 4.0, 4.0, 4.0][(bits(b, 139, 4) as usize).min(11)]);
    put("Mod2Rate", rate(n7(77)));
    put("Mod2Amount", n7(108));
    // AMP/EQ: Nord off, Twin, Twin II, JC, JC II, Small, Small II, To Rotary, LP24, HP24
    // -> KV 0 Small, 1 JC, 2 Twin, 3 Rotary, 4 LP, 5 HP
    let amp = bits(b, 413, 4) as usize;
    put("AmpOn", bits(b, 143, 1) as f32);
    put("AmpType", [0.0, 2.0, 2.0, 1.0, 1.0, 0.0, 0.0, 3.0, 4.0, 5.0][amp.min(9)]);
    let db = |at: usize| (signed(bits(b, at, 7), 7) as f32 * 0.25).clamp(-15.0, 15.0);
    put("Treble", db(144));
    put("Mid", db(151));
    put("Bass", db(158));
    put("MidFreq", 200.0 * 40f32.powf(n7(165)));
    put("Drive", n7(196));
    put("CompOn", bits(b, 231, 1) as f32);
    put("CompAmount", n7(232));
    put("CompFast", bits(b, 239, 1) as f32);
    // delay: 128 passos de 1500 ms a 20 ms (os 7 bits de cima do campo de 14 bits)
    put("DelayOn", bits(b, 240, 1) as f32);
    let step = bits(b, 242, 7) as f32 / 127.0;
    put("DelayTime", 1500.0 * (20.0f32 / 1500.0).powf(step));
    put("DelayMix", n7(301));
    put("DelayPingPong", bits(b, 333, 1) as f32);
    put("DelayFeedback", n7(336));
    // reverb: Nord Spring, Booth, Room, Stage, Hall, Cathedral -> KV Booth 0, Room 1, Stage 2,
    // Spring 3, Hall 4, Cathedral 5; cor Normal/Dark/Bright -> KV Normal 0, Bright 1, Dark 2;
    // a variação "Chorale" de Stage/Hall/Cathedral vira a cor Chorale (3) do KV
    put("ReverbOn", bits(b, 371, 1) as f32);
    put("ReverbMix", n7(372));
    let rt = (bits(b, 405, 3) as usize).min(5);
    put("ReverbType", [3.0, 0.0, 1.0, 2.0, 4.0, 5.0][rt]);
    let chorale = rt >= 3 && bits(b, 408, 1) == 1;
    put("ReverbColor", if chorale { 3.0 } else { [0.0, 2.0, 1.0, 0.0][bits(b, 403, 2) as usize] });
}

/// Curva de 128 passos por pontos a cada 16 (interpolação logarítmica), como os botões do Nord:
/// ataque 0,5 ms..45 s, decaimento/soltura 3 ms..45 s, corte 14 Hz..32 kHz, LFO 0,03..523 Hz.
pub(crate) fn curve(anchors: &[f32; 9], raw: u32) -> f32 {
    let x = (raw.min(127) as f32) / 16.0;
    let i = (x.floor() as usize).min(7);
    let t = if i == 7 { (raw.min(127) as f32 - 112.0) / 15.0 } else { x - i as f32 };
    (anchors[i].ln() + (anchors[i + 1].ln() - anchors[i].ln()) * t).exp()
}

pub(crate) const ATTACK_MS: [f32; 9] = [0.5, 7.3, 54.0, 269.0, 1020.0, 3210.0, 8720.0, 21000.0, 45000.0];
pub(crate) const DECAY_MS: [f32; 9] = [3.0, 23.0, 120.0, 467.0, 1490.0, 4100.0, 10000.0, 23000.0, 45000.0];
pub(crate) const CUTOFF_HZ: [f32; 9] = [14.0, 35.0, 87.0, 220.0, 554.0, 1400.0, 3500.0, 8900.0, 32000.0];
pub(crate) const LFO_HZ: [f32; 9] = [0.03, 0.1, 0.35, 1.2, 4.1, 14.0, 48.0, 165.0, 523.0];
/// tamanhos das categorias WAVE do Nord (Bells/Tines, Acoustic, Digital, Organ, Keys)
pub(super) const WAVE_CATS: [u32; 5] = [6, 6, 14, 10, 10];
/// família de wavetables do KV mais parecida com cada categoria WAVE do Nord (as ondas do Nord
/// não vêm junto): sinos -> metálica (5), acústicas -> formantes (2), digitais -> estilo PPG
/// (7), órgão -> drawbars (4), teclados -> serra com filtro ressonante (6)
pub(super) const WAVE_CAT_FAMILY: [u32; 5] = [5, 2, 7, 4, 6];
/// DETUNE (cents de ponta a ponta) de cada nível de UNISON do Nord: aproximado, na faixa dos
/// analógicos (5 a 15)
pub(crate) const NORD_UNI_DETUNE: [f32; 4] = [crate::synth::UNI_DETUNE_DEFAULT, 6.0, 10.0, 15.0];
pub(crate) fn signed(v: u32, n: usize) -> i32 {
    let sh = 32 - n as u32;
    ((v << sh) as i32) >> sh
}

/// Camada do synth do Nord (blocos 0x32 "layer" e 0x2F "sound") -> parâmetros do synth do KV.
pub(super) fn synth_layer_kv(syn: &[u8], l: usize) -> Vec<(&'static str, f32)> {
    let ly = 248 + 408 * l;
    let sd = 1472 + 384 * l;
    let mut v: Vec<(&'static str, f32)> = Vec::new();
    // oscilador: ANALOG (forma pela categoria), WAVE (wavetable), FM-H/FM-I (FM 2 operadores)
    let osc_type = bits(syn, sd + 10, 2);
    let cat = bits(syn, sd + 15, 3);
    let wave = bits(syn, sd + 19, 6);
    match osc_type {
        1 | 2 => {
            v.push(("OscMode", 2.0));
            v.push(("Waveform", 4.0));
        }
        3 => {
            // a onda dentro da categoria escolhe a variação (0..7) da família parecida do KV
            let c = (cat as usize).min(4);
            let w = wave.min(WAVE_CATS[c] - 1);
            let table = WAVE_CAT_FAMILY[c] * 8 + (w * 8 / WAVE_CATS[c]).min(7);
            v.push(("OscMode", 1.0));
            v.push(("Wavetable", table as f32));
        }
        _ => {
            // KV: 0 Saw, 1 SuperSaw, 2 Pulse, 3 Triangle, 4 Sine
            let w = match (cat, wave) {
                (0, 0) | (4, _) => 4.0,
                (0, 1) | (3, 0) => 3.0,
                (0, 3..=5) | (3, 2) => 2.0,
                (5, _) | (6, _) => 1.0,
                _ => 0.0,
            };
            v.push(("OscMode", 0.0));
            v.push(("Waveform", w));
        }
    }
    v.push(("OscCtrl", bits(syn, sd + 25, 7) as f32 / 127.0));
    let octave = signed(bits(syn, ly + 62, 4), 4);
    let coarse = signed(bits(syn, sd + 63, 6), 6);
    v.push(("Pitch", (coarse + 12 * octave).clamp(-24, 24) as f32));
    let env_amt = signed(bits(syn, sd + 92, 7), 7) as f32 / 6.0;
    v.push(("OscEnvAmount", (env_amt.abs() / 10.0).min(1.0)));
    // filtro: Nord LP12, LP24, LPM, LP+HP, BP, HP -> KV LP12, LP24, Ladder, LP24 + passa-altas, BP, HP
    v.push(("FilterOn", bits(syn, sd + 340, 1) as f32));
    let ftype = (bits(syn, sd + 218, 3) as usize).min(5);
    v.push(("FilterType", [0.0, 1.0, 2.0, 1.0, 3.0, 4.0][ftype]));
    v.push(("Cutoff", curve(&CUTOFF_HZ, bits(syn, sd + 221, 7)).clamp(20.0, 20000.0)));
    let res_raw = bits(syn, sd + 252, 7);
    if ftype == 3 {
        // LP+HP: o botão RES do Nord vira o corte do passa-altas (aproximado)
        v.push(("Resonance", 0.0));
        v.push(("HpCutoff", curve(&CUTOFF_HZ, res_raw).clamp(20.0, 4000.0)));
    } else {
        v.push(("Resonance", res_raw as f32 / 127.0));
        v.push(("HpCutoff", 10.0));
    }
    v.push(("FilterEnv", bits(syn, sd + 287, 7) as f32 / 127.0));
    // envelope do volume: A, D (127 = segura), R
    let (a, d, r) = (bits(syn, sd + 195, 7), bits(syn, sd + 202, 7), bits(syn, sd + 209, 7));
    v.push(("Attack", (curve(&ATTACK_MS, a) / 1000.0).min(10.0)));
    if d >= 127 {
        v.push(("Decay", 45.0));
        v.push(("Sustain", 1.0));
    } else {
        v.push(("Decay", (curve(&DECAY_MS, d) / 1000.0).min(45.0)));
        v.push(("Sustain", 0.0));
    }
    v.push(("Release", (curve(&DECAY_MS, r) / 1000.0).min(10.0)));
    // LFO: Nord off, OSC CTRL, PITCH, FILTER -> KV Cutoff 0, Pitch 1, OscCtrl 2, Off 3
    v.push(("LfoDest", [3.0, 2.0, 1.0, 0.0][bits(syn, sd + 127, 2) as usize]));
    // Nord tri, saw (desce), saw (sobe), quadrada, S/H -> KV tri 0, sobe 1, quadrada 2, S/H 3, desce 4
    v.push(("LfoShape", [0.0, 4.0, 1.0, 2.0, 3.0][(bits(syn, sd + 129, 3) as usize).min(4)]));
    v.push(("LfoRate", curve(&LFO_HZ, bits(syn, sd + 133, 7)).clamp(0.05, 20.0)));
    v.push(("LfoAmount", bits(syn, sd + 164, 7) as f32 / 127.0));
    // vozes
    let mono = bits(syn, ly + 78, 1) != 0;
    let legato = bits(syn, ly + 77, 1) != 0;
    v.push(("VoiceMode", if mono && legato { 2.0 } else if mono { 1.0 } else { 0.0 }));
    v.push(("Glide", bits(syn, ly + 81, 7) as f32 / 127.0));
    let uni = bits(syn, ly + 306, 2) as usize;
    v.push(("Unison", uni as f32));
    v.push(("UniDetune", NORD_UNI_DETUNE[uni.min(3)]));
    // vibrato: mesmos modos (desligado, ON, DLY, roda, A.T., pedal)
    v.push(("VibMode", (bits(syn, ly + 72, 3) as f32).min(5.0)));
    v.push(("VibRate", (2.0 + 6.0 * bits(syn, sd + 341, 7) as f32 / 127.0).clamp(0.5, 10.0)));
    v.push(("VibDepth", (bits(syn, sd + 348, 6) as f32 * 1.6).min(100.0)));
    // envelope do filtro (o de modulação do Nord: ataque, decaimento, soltura; decaimento 127
    // segura), na mesma escala de tempo do envelope de volume (docs/ns4p-formato.md, seção 2)
    let (fa, fd, fr) = (bits(syn, sd + 318, 7), bits(syn, sd + 325, 7), bits(syn, sd + 332, 7));
    v.push(("FEnvOn", 1.0));
    v.push(("FEnvAttack", (curve(&ATTACK_MS, fa) / 1000.0).min(10.0)));
    if fd >= 127 {
        v.push(("FEnvDecay", 45.0));
        v.push(("FEnvSustain", 1.0));
    } else {
        v.push(("FEnvDecay", (curve(&DECAY_MS, fd) / 1000.0).min(45.0)));
        v.push(("FEnvSustain", 0.0));
    }
    v.push(("FEnvRelease", (curve(&DECAY_MS, fr) / 1000.0).min(10.0)));
    // afinação fina: 7 bits com sinal (-64..63); a unidade não foi conferida no teclado, então
    // a faixa inteira vira -50..+50 cents (aproximado)
    v.push(("FineTune", (signed(bits(syn, sd + 56, 7), 7) as f32 * 50.0 / 64.0).clamp(-50.0, 50.0)));
    arpejo_ns4(syn, ly, &mut v);
    // MORPH: cada parâmetro morfável tem o valor (7 bits) e três campos de 8 bits (roda,
    // aftertouch, pedal) com 127 + deslocamento; 127 = sem morph (seção 4)
    let lp_hp = bits(syn, sd + 218, 3) == 3;
    let morph = |at: usize, src: usize| -> (u32, i32) {
        let val = bits(syn, at, 7);
        let field = bits(syn, at + 7 + 8 * src, 8) as i32;
        let target = (val as i32 + field - 127).clamp(0, 127);
        (val, target - val as i32)
    };
    for (src, pre) in ["Wheel", "At", "Pedal"].iter().enumerate() {
        let lin = |at: usize| morph(at, src).1 as f32 / 127.0;
        // corte: em oitavas pela curva do Nord; no KV o MORPH do corte vai até 5 oitavas
        let (cv, cd) = morph(sd + 221, src);
        let oct = if cd == 0 { 0.0 } else { (curve(&CUTOFF_HZ, (cv as i32 + cd) as u32) / curve(&CUTOFF_HZ, cv)).log2() };
        v.push((morph_name(pre, "Cutoff"), (oct / 5.0).clamp(-1.0, 1.0)));
        // no LP+HP o RES do Nord é o corte do passa-altas: o morph dele não tem destino no KV
        v.push((morph_name(pre, "Res"), if lp_hp { 0.0 } else { lin(sd + 252) }));
        v.push((morph_name(pre, "Ctrl"), lin(sd + 25)));
        v.push((morph_name(pre, "FEnv"), lin(sd + 287)));
        v.push((morph_name(pre, "Lfo"), lin(sd + 164)));
        // volume da camada: na mesma unidade do fader (0..1)
        v.push((morph_name(pre, "Vol"), lin(18 + 31 * l)));
    }
    v
}

/// Nome do passo `s` (0..15) do desenho do arpejo; k = 0 Notes, 1 Shape, 2 Extra.
pub(super) fn arp_passo_nome(k: usize, s: usize) -> &'static str {
    static N: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
        ["ArpStepNotes", "ArpStepShape", "ArpStepExtra"].iter().flat_map(|n| (1..=ARP_PASSOS).map(move |s| format!("{n}{s}"))).collect()
    });
    &N[k * ARP_PASSOS + s]
}

/// Passos do padrão no Stage 4
pub(super) const NORD_PASSOS: usize = 16;
/// Arpejador do Stage 4 (docs/ns4p-formato.md, seção 3) -> DESENHO do arpejo do KV. Sem PATTERN é
/// um passo só, que se repete. Os passos ficam no arquivo de trás para a frente.
pub(super) fn arpejo_ns4(syn: &[u8], ly: usize, v: &mut Vec<(&'static str, f32)>) {
    let b = |at: usize, n: usize| bits(syn, ly + at, n);
    if b(135, 1) == 0 {
        v.push(("ArpMode", 0.0));
        return;
    }
    // o que o Nord não tem (suingue, escala...) volta ao neutro
    v.extend(ARP_MAIS_PARAMS.iter().map(|q| (q.0, q.3)));
    let modo = b(136, 2);
    let dir = b(171, 2) as f32; // Up, Down, Up/Down, Random: a ordem do KV
    v.push(("ArpMode", match modo { 1 => 5.0, 2 => 6.0, _ => 1.0 + dir }));
    v.push(("ArpPolyDir", dir));
    v.push(("ArpZigzag", b(173, 1) as f32));
    // o mesmo botão é RANGE (0 a 4 oitavas) no Arp/Poly e ENV (dureza) no Gate
    let botao = b(140, 7) as f32 / 127.0;
    if modo == 2 {
        v.push(("ArpRange", 1.0));
        v.push(("ArpGateHard", botao));
    } else {
        // "2 oitavas" no Nord vai até a nota mais grave duas oitavas acima, inclusive
        let semis = (botao * 48.0).round();
        v.push(("ArpRange", if semis > 0.0 { ((semis + 1.0) / 12.0).max(1.0) } else { 1.0 }));
    }
    // MST CLK: o botão anda por nove divisões (1/2, 1/2T, 1/4, 1/4T, 1/8, 1/8T, 1/16, 1/16T, 1/32)
    let rate = b(175, 7);
    let sync = if b(174, 1) != 0 { [7.0, 8.0, 1.0, 9.0, 2.0, 3.0, 4.0, 5.0, 6.0][(rate as usize * 9 / 128).min(8)] } else { 0.0 };
    v.push(("ArpSyncMode", sync));
    // sem o clock: 0..127 -> 30..300 do KV (aproximado: a escala do Nord não foi conferida)
    v.push(("ArpRate", 30.0 + rate as f32 * 270.0 / 127.0));
    let padrao = b(138, 1) != 0;
    let n = if padrao { (b(206, 4) as usize + 2).min(NORD_PASSOS) } else { 1 };
    v.push(("ArpPattern", f32::from(ARP_DESENHO)));
    v.push(("ArpPatternLength", n as f32));
    let campo = |at: usize, s: usize| if padrao { b(at + 2 * (15 - s), 2) } else { 0 };
    let acentos = (0..n).any(|s| campo(210, s) != 0);
    for s in 0..NORD_PASSOS {
        let (acento, corte, pan) = (campo(210, s) != 0, campo(242, s), campo(274, s));
        // 0 = colcheia (padrão), 1 = semínima curta, 2 = semínima ligada ao próximo passo, 3 = pausa
        let dura = [10, 18, 20, 10][corte as usize];
        // sem nenhum acento a força é a tocada; com acentos, os outros passos descem
        let vol = if acento || !acentos { 100 } else { 75 };
        v.push((arp_passo_nome(0, s), ArpPasso::notas(0, vol, 1, 0)));
        v.push((arp_passo_nome(1, s), ArpPasso::forma(dura, 0, 100)));
        v.push((arp_passo_nome(2, s), ArpPasso::extra(corte != 3, [50, 0, 100, 50][pan as usize])));
    }
}

/// Nome do parâmetro de MORPH do KV (fonte Wheel/At/Pedal + destino).
pub(crate) fn morph_name(src: &str, dest: &str) -> &'static str {
    const N: [[&str; 6]; 3] = [
        ["MorphWheelCutoff", "MorphWheelRes", "MorphWheelCtrl", "MorphWheelFEnv", "MorphWheelLfo", "MorphWheelVol"],
        ["MorphAtCutoff", "MorphAtRes", "MorphAtCtrl", "MorphAtFEnv", "MorphAtLfo", "MorphAtVol"],
        ["MorphPedalCutoff", "MorphPedalRes", "MorphPedalCtrl", "MorphPedalFEnv", "MorphPedalLfo", "MorphPedalVol"],
    ];
    let s = match src {
        "Wheel" => 0,
        "At" => 1,
        _ => 2,
    };
    let d = ["Cutoff", "Res", "Ctrl", "FEnv", "Lfo", "Vol"].iter().position(|x| *x == dest).unwrap_or(5);
    N[s][d]
}

/// Lê o essencial de um programa do Nord Stage 4 (`.ns4p`, 868 bytes): que seções e camadas
/// tocam, que piano e que amostras usam (pelo hash do nome) e o órgão (modelo, drawbars,
/// percussão, vibrato). Posições dos blocos: global 0x2C (45 B), órgão 0x11 (135 B),
/// piano 0x0C (147 B), synth 0x1E (493 B), nessa ordem depois do cabeçalho de 48 bytes.
pub fn parse_ns4p(b: &[u8]) -> Option<Ns4Program> {
    if b.len() < 48 + 820 || &b[0..4] != b"CBIN" || !(&b[8..12] == b"ns4p" || &b[8..12] == b"ns4l") {
        return None;
    }
    let pl = &b[48..48 + 820];
    let (glob, org, pno, syn) = (&pl[0..45], &pl[45..180], &pl[180..327], &pl[327..820]);
    if glob[0] != 0x2C || org[0] != 0x11 || pno[0] != 0x0C || syn[0] != 0x1E {
        return None;
    }
    let sec = bits(glob, 284, 3);
    let mut p = Ns4Program { org_on: sec & 4 != 0, pno_on: sec & 2 != 0, syn_on: sec & 1 != 0, ..Default::default() };
    let pe = bits(pno, 9, 2);
    for (l, at) in [104usize, 200].iter().enumerate() {
        p.piano[l] = (pe >> l & 1 != 0, bits(pno, at + 18, 3) as u8, bits(pno, at + 28, 32));
    }
    let se = bits(syn, 10, 3);
    for (l, at) in [248usize, 656, 1064].iter().enumerate() {
        let sample = bits(syn, at + 8, 1) == 0;
        p.synth[l] = (se >> l & 1 != 0, if sample { bits(syn, at + 26, 32) } else { 0 });
    }
    let oe = bits(org, 9, 2);
    for (l, at) in [144usize, 392].iter().enumerate() {
        let mut d = [0u8; 9];
        for (i, x) in d.iter_mut().enumerate() {
            *x = (bits(org, at + 40 + i * 19, 4) as u8).min(8);
        }
        let model = match bits(org, at + 17, 3) as u8 {
            m @ 0..=4 => m,
            _ => 0,
        };
        let pc = bits(org, at + 233, 4);
        p.organ[l] = OrganLayer {
            on: oe >> l & 1 != 0,
            model,
            drawbars: d,
            vib: bits(org, at + 232, 1) != 0,
            perc: [pc & 8 != 0, pc & 4 != 0, pc & 2 != 0, pc & 1 != 0],
        };
    }
    for l in 0..3 {
        p.synth_kv[l] = synth_layer_kv(syn, l);
    }
    // volumes: o valor base (7 bits) do parâmetro "morph" de cada camada
    let lv = |b: &[u8], at: usize| bits(b, at, 7) as f32 / 127.0;
    p.levels = [lv(pno, 14), lv(pno, 45), lv(syn, 18), lv(syn, 49), lv(syn, 80), lv(org, 14), lv(org, 45)];
    // efeitos: cada camada tem o seu bloco; no KV a camada A usa a cadeia da seção e as outras
    // a delas (LAYER SLCT por camada quando as camadas ligadas têm efeitos diferentes)
    let pno_fx: Vec<&[u8]> = (0..2).map(|l| &pno[37 + 55 * l..92 + 55 * l]).collect();
    let syn_fx: Vec<&[u8]> = (0..3).map(|l| &syn[328 + 55 * l..383 + 55 * l]).collect();
    // o órgão do Stage 4 tem um bloco de efeitos para as duas camadas
    let org_fx: Vec<&[u8]> = vec![&org[80..135], &org[80..135]];
    let org_on = [p.organ[0].on, p.organ[1].on];
    for (sec, blocks, on, names) in [
        ("Piano", &pno_fx, &[p.piano[0].0, p.piano[1].0][..], &["Piano", "PianoB"][..]),
        ("Synth", &syn_fx, &[p.synth[0].0, p.synth[1].0, p.synth[2].0][..], &["Synth", "SynthB", "SynthC"][..]),
        ("Organ", &org_fx, &org_on[..], &["Organ", "OrganB"][..]),
    ] {
        for (l, b) in blocks.iter().enumerate() {
            fx_block_kv(b, names[l], &mut p.fx);
        }
        let lit: Vec<&[u8]> = blocks.iter().zip(on).filter(|(_, &o)| o).map(|(b, _)| *b).collect();
        let differ = lit.windows(2).any(|w| w[0] != w[1]);
        p.fx.push((format!("{sec}FxLayers"), if differ { 1.0 } else { 0.0 }));
        // com uma cadeia só (TODAS), vale a da primeira camada ligada
        if !differ {
            if let Some(first) = on.iter().position(|&x| x).filter(|&f| f > 0) {
                let mut tmp = Vec::new();
                fx_block_kv(blocks[first], sec, &mut tmp);
                for (k, v) in tmp {
                    if let Some(e) = p.fx.iter_mut().find(|e| e.0 == k) {
                        e.1 = v;
                    }
                }
            }
        }
    }
    // Leslie do órgão: ligada, rápida (Nord: 0/2 parada, 1 lenta, 3 rápida), drive
    p.fx.push(("RotaryOn".into(), bits(org, 80, 1) as f32));
    p.fx.push(("RotaryFast".into(), if bits(org, 81, 2) == 3 { 1.0 } else { 0.0 }));
    p.fx.push(("RotaryDrive".into(), bits(org, 92, 7) as f32 / 127.0));
    Some(p)
}

/// Hash do nome no formato do Stage 4 a partir do número que o Stage 3 guarda (o Stage 3 grava o
/// mesmo hash com o bit de cima invertido e menos 1; 0 = sem arquivo).
pub(super) fn ns3_hash(id: u32) -> u32 {
    if id == 0 { 0 } else { id.wrapping_add(1) ^ 0x8000_0000 }
}

/// Lê o essencial de um programa do Nord Stage 3 (`.ns3f`, 574 ou 592 bytes) no mesmo formato
/// do Stage 4: o painel A vira a camada A de cada seção e o painel B a camada B (quando o
/// painel B está ligado). Piano e amostra do synth pelo hash do nome; órgão (modelo, drawbars
/// do preset em uso, vibrato, percussão), volumes e efeitos do painel A (a "fonte" de cada efeito
/// diz em que seção ele fica; reverb e compressor valem para todas). O synth de cada painel
/// também é traduzido (`ns3_synth_kv`): oscilador, filtro, envelopes, LFO, vozes, vibrato e
/// arpejo.
pub fn parse_ns3f(b: &[u8]) -> Option<Ns4Program> {
    if b.len() < 574 || &b[0..4] != b"CBIN" || !(&b[8..12] == b"ns3f" || &b[8..12] == b"ns3l") {
        return None;
    }
    // cabeçalho antigo (sem os 20 bytes de 0x18..0x2B): todos os endereços 20 bytes antes
    let vo: isize = if b[4] == 1 { 0 } else { -20 };
    let version = u16::from_le_bytes([b[0x14], b[0x15]]);
    let at = |x: usize, panel: usize| ((x as isize + panel as isize * 263 + vo) as usize) * 8;
    if at(0x144, 1) / 8 >= b.len() {
        return None;
    }
    let panels = bits(b, at(0x31, 0) + 1, 2);
    let dual = bits(b, at(0x3a, 0) + 4, 1) != 0;
    let panel_on = [dual || panels == 0 || panels == 2, dual || panels == 1 || panels == 2];
    let mut p = Ns4Program::default();
    let vol = |x: usize, l: usize| bits(b, at(x, l) + 5, 7) as f32 / 127.0;
    for l in 0..2 {
        let on = |x: usize| panel_on[l] && bits(b, at(x, l), 1) != 0;
        p.piano[l] = (on(0x43), (bits(b, at(0x48, l) + 2, 3) as u8).min(5), ns3_hash(bits(b, at(0x49, l) + 4, 32)));
        let sample = bits(b, at(0x8d, l) + 6, 3) == 4;
        p.synth[l] = (on(0x52), if sample { ns3_hash(bits(b, at(0xa5, l) + 29, 32)) } else { 0 });
        let model = bits(b, at(0xbb, l) + 1, 3) as u8;
        let preset2 = bits(b, at(0xbb, l) + 5, 1) != 0;
        let (dbar, flags) = if preset2 { (0xd9, 0xee) } else { (0xbe, 0xd3) };
        let mut d = [0u8; 9];
        for (i, x) in d.iter_mut().enumerate() {
            *x = (bits(b, at(dbar, l) + i * 19, 4) as u8).min(8);
        }
        let fl = bits(b, at(flags, l), 8);
        let b3 = model == 0;
        p.organ[l] = OrganLayer {
            on: on(0xb6),
            model: model.min(4),
            drawbars: d,
            vib: fl & 0x10 != 0,
            perc: [b3 && fl & 8 != 0, b3 && fl & 4 != 0, b3 && fl & 2 != 0, b3 && fl & 1 != 0],
        };
        p.synth_kv[l] = ns3_synth_kv(b, &|x| at(x, l));
        p.levels[l] = vol(0x43, l);
        p.levels[2 + l] = vol(0x52, l);
        p.levels[5 + l] = vol(0xb6, l);
    }
    p.pno_on = p.piano.iter().any(|x| x.0);
    p.syn_on = p.synth.iter().any(|x| x.0);
    p.org_on = p.organ.iter().any(|x| x.on);
    // efeitos do painel A; cada um tem uma fonte (0 órgão, 1 piano, 2 synth)
    let secs = ["Organ", "Piano", "Synth"];
    let bit = |x: usize, off: usize, n: usize| bits(b, at(x, 0) + off, n);
    let n7 = |x: usize, off: usize| bit(x, off, 7) as f32 / 127.0;
    let rate = |x: f32| 0.05 * 240f32.powf(x);
    for (s, sec) in secs.iter().enumerate() {
        let mut put = |k: &str, v: f32| p.fx.push((format!("{sec}{k}"), v));
        let src = |x: usize, off: usize| bit(x, off, 2) as usize == s;
        // MOD 1: Nord Panning, Tremolo, Ring Mod, Wah, A-Wah 1, A-Wah 2
        // -> KV 0 Trem, 1 AutoPan, 2 Ring, 3 Wah, 4 A-Wah, 5 Pump
        put("Mod1On", (bit(0x10b, 3, 1) != 0 && src(0x10b, 4)) as u8 as f32);
        put("Mod1Type", [1.0, 0.0, 2.0, 3.0, 4.0, 4.0][(bit(0x10b, 6, 3) as usize).min(5)]);
        put("Mod1Rate", rate(n7(0x10c, 2)));
        put("Mod1Amount", n7(0x110, 1));
        // MOD 2: Nord Phaser 1/2, Flanger, Vibe, Chorus 1/2
        // -> KV 0 Chorus, 1 Flanger, 2 Phaser, 3 Vibe, 4 Spin, 5 Ensemble
        put("Mod2On", (bit(0x114, 0, 1) != 0 && src(0x114, 1)) as u8 as f32);
        put("Mod2Type", [2.0, 2.0, 1.0, 3.0, 0.0, 0.0][(bit(0x114, 3, 3) as usize).min(5)]);
        put("Mod2Rate", rate(n7(0x114, 6)));
        put("Mod2Amount", n7(0x115, 5));
        // AMP/EQ: Nord Off, Twin, JC, Small, LP24, HP24 -> KV 0 Small, 1 JC, 2 Twin, 4 LP, 5 HP
        let amp = (bit(0x12a, 0, 3) as usize).min(5);
        put("AmpOn", (bit(0x129, 5, 1) != 0 && amp != 0 && src(0x129, 6)) as u8 as f32);
        put("AmpType", [0.0, 2.0, 1.0, 0.0, 4.0, 5.0][amp]);
        // delay: tempo de 1500 ms a 20 ms (411 ms no meio do botão)
        let t = if version <= 300 { bit(0x11a, 7, 7) } else { bit(0x11a, 0, 7) } as f32;
        let ms = if t <= 64.0 { 1500.0 * (411.0f32 / 1500.0).powf(t / 64.0) } else { 411.0 * (20.0f32 / 411.0).powf((t - 64.0) / 63.0) };
        put("DelayOn", (bit(0x119, 4, 1) != 0 && src(0x119, 5)) as u8 as f32);
        put("DelayTime", ms);
        put("DelayMix", n7(0x121, 3));
        put("DelayFeedback", n7(0x125, 5));
        // compressor e reverb são do painel todo
        put("CompOn", bit(0x139, 2, 1) as f32);
        put("CompAmount", n7(0x139, 3));
        // reverb: Nord Room 1/2, Stage 1/2, Hall 1/2 -> KV Room 1, Stage 2, Hall 4
        put("ReverbOn", bit(0x134, 6, 1) as f32);
        put("ReverbMix", n7(0x135, 3));
        put("ReverbType", [1.0, 1.0, 2.0, 2.0, 4.0, 4.0][(bit(0x134, 7, 3) as usize).min(5)]);
        put("FxLayers", 0.0);
    }
    // Leslie: só no órgão do KV
    p.fx.push(("RotaryOn".into(), (bit(0x10b, 0, 1) != 0 && bit(0x10b, 1, 2) == 0) as u8 as f32));
    p.fx.push(("RotaryFast".into(), bit(0x34, 7, 1) as f32));
    Some(p)
}

/// Faixas das ondas WAVE do Stage 3 (início, fim, família de wavetables do KV mais parecida):
/// harmônicos -> estilo PPG (7), órgão/flautas -> drawbars (4), clarinete/sax -> formantes (2),
/// spectra -> PPG (7), serras/quadradas -> serra com filtro (6), pianos/DX/clavinet -> 6,
/// sinos/barras/marimba -> metálica (5). As ondas do Nord não vêm junto: é a mais parecida.
pub(super) const NS3_WAVE_GROUPS: [(u32, u32, u32); 7] = [(0, 6, 7), (7, 11, 4), (12, 15, 2), (16, 22, 7), (23, 26, 6), (27, 38, 6), (39, 45, 5)];
/// Synth de um painel do Stage 3 nos parâmetros do synth do KV. `at(x)` é o endereço em bits
/// do byte x do painel. Endereços conferidos com Chris55/ns3-program-viewer (só consultado).
pub(super) fn ns3_synth_kv(b: &[u8], at: &dyn Fn(usize) -> usize) -> Vec<(&'static str, f32)> {
    let f = |x: usize, off: usize, n: usize| bits(b, at(x) + off, n);
    let n7 = |x: usize, off: usize| f(x, off, 7) as f32 / 127.0;
    let mut v: Vec<(&'static str, f32)> = Vec::new();
    // oscilador: Classic, Wave, Formant, Super, Sample
    let osc_type = f(0x8d, 6, 3);
    match osc_type {
        1 | 2 => {
            let w = if osc_type == 1 { f(0x8e, 4, 6) } else { f(0x8e, 6, 4) };
            let table = if osc_type == 2 {
                // vogais (Aaa, Eee, Iii, Ooo, Uuu, Yyy, AO, AE, OE) na família de formantes
                2 * 8 + (w.min(8) * 8 / 9)
            } else {
                let &(a, z, fam) = NS3_WAVE_GROUPS.iter().find(|g| w <= g.1).unwrap_or(&NS3_WAVE_GROUPS[6]);
                let w = w.clamp(a, z);
                fam * 8 + ((w - a) * 8 / (z - a + 1)).min(7)
            };
            v.push(("OscMode", 1.0));
            v.push(("Wavetable", table as f32));
        }
        3 => {
            v.push(("OscMode", 0.0));
            v.push(("Waveform", 1.0));
        }
        _ => {
            // Classic: Sine, Triangle, Saw, Square, Pulse 33, Pulse 10, ESaw, ESquare
            // -> KV 0 Saw, 1 SuperSaw, 2 Pulse, 3 Triangle, 4 Sine, 5 ESaw, 6 ESquare (MISC)
            // (a amostra também usa o filtro)
            let w = [4.0, 3.0, 0.0, 2.0, 2.0, 2.0, 5.0, 6.0][(f(0x8e, 7, 3) as usize).min(7)];
            v.push(("OscMode", 0.0));
            v.push(("Waveform", w));
        }
    }
    v.push(("OscCtrl", n7(0x90, 5)));
    // oitava do painel do synth (0x56, 4 bits, 6 = 0)
    v.push(("Pitch", ((f(0x56, 4, 4) as i32 - 6) * 12).clamp(-24, 24) as f32));
    // botões duplos (0..120, 60 = 0): à esquerda quantidade do LFO, à direita do envelope de modulação
    let dual = |x: usize, off: usize| {
        let d = f(x, off, 7).min(120) as f32;
        (((60.0 - d) / 60.0).max(0.0), ((d - 60.0) / 60.0).max(0.0))
    };
    let (osc_lfo, osc_env) = dual(0x94, 4);
    let (flt_lfo, flt_env) = dual(0xa4, 3);
    v.push(("OscEnvAmount", osc_env));
    // filtro: LP12, LP24, Mini Moog, LP+HP, BP24, HP24 (mesma ordem do Stage 4)
    let ftype = (f(0x98, 3, 3) as usize).min(5);
    v.push(("FilterOn", 1.0));
    v.push(("FilterType", [0.0, 1.0, 2.0, 1.0, 3.0, 4.0][ftype]));
    v.push(("Cutoff", curve(&CUTOFF_HZ, f(0x98, 6, 7)).clamp(20.0, 20000.0)));
    let res_raw = f(0x9c, 5, 7);
    if ftype == 3 {
        v.push(("Resonance", 0.0));
        v.push(("HpCutoff", curve(&CUTOFF_HZ, res_raw).clamp(20.0, 4000.0)));
    } else {
        v.push(("Resonance", res_raw as f32 / 127.0));
        v.push(("HpCutoff", 10.0));
    }
    v.push(("FilterEnv", flt_env));
    // LFO: o do filtro vale mais; sem ele, o do oscilador (OSC CTRL)
    let (dest, amt) = if flt_lfo > 0.0 { (0.0, flt_lfo) } else if osc_lfo > 0.0 { (2.0, osc_lfo) } else { (3.0, 0.0) };
    v.push(("LfoDest", dest));
    v.push(("LfoAmount", amt));
    // Triangle, Saw, Neg Saw, Square, S/H -> KV tri 0, desce 4, sobe 1, quadrada 2, S/H 3
    v.push(("LfoShape", [0.0, 4.0, 1.0, 2.0, 3.0][(f(0x86, 5, 3) as usize).min(4)]));
    v.push(("LfoRate", curve(&LFO_HZ, f(0x87, 1, 7)).clamp(0.05, 20.0)));
    // envelope do volume (decaimento 127 = segura)
    let (a, d, r) = (f(0xa5, 6, 7), f(0xa6, 5, 7), f(0xa7, 4, 7));
    v.push(("Attack", (curve(&ATTACK_MS, a) / 1000.0).min(10.0)));
    if d >= 127 {
        v.push(("Decay", 45.0));
        v.push(("Sustain", 1.0));
    } else {
        v.push(("Decay", (curve(&DECAY_MS, d) / 1000.0).min(45.0)));
        v.push(("Sustain", 0.0));
    }
    v.push(("Release", (curve(&DECAY_MS, r) / 1000.0).min(10.0)));
    // envelope de modulação -> envelope do filtro
    let (fa, fd, fr) = (f(0x8b, 0, 7), f(0x8b, 7, 7), f(0x8c, 6, 7));
    v.push(("FEnvOn", 1.0));
    v.push(("FEnvAttack", (curve(&ATTACK_MS, fa) / 1000.0).min(10.0)));
    if fd >= 127 {
        v.push(("FEnvDecay", 45.0));
        v.push(("FEnvSustain", 1.0));
    } else {
        v.push(("FEnvDecay", (curve(&DECAY_MS, fd) / 1000.0).min(45.0)));
        v.push(("FEnvSustain", 0.0));
    }
    v.push(("FEnvRelease", (curve(&DECAY_MS, fr) / 1000.0).min(10.0)));
    // vozes: Poly, Legato, Mono -> KV 0 Poly, 2 Legato, 1 Mono
    v.push(("VoiceMode", [0.0, 2.0, 1.0][(f(0x84, 7, 2) as usize).min(2)]));
    v.push(("Glide", n7(0x84, 9)));
    let uni = f(0x86, 0, 2) as usize;
    v.push(("Unison", uni as f32));
    v.push(("UniDetune", NORD_UNI_DETUNE[uni.min(3)]));
    // vibrato: Off, Delay 1-3, Wheel, AT -> KV 0, DLY 2, roda 3, A.T. 4
    v.push(("VibMode", [0.0, 2.0, 2.0, 2.0, 3.0, 4.0][(f(0x86, 2, 3) as usize).min(5)]));
    // arpejador: liga, Up/Down/Up-Down/Random (os mesmos do KV), oitavas 1-4, velocidade
    let arp_on = f(0x80, 1, 1) != 0;
    v.push(("ArpMode", if arp_on { 1.0 + f(0x80, 5, 2) as f32 } else { 0.0 }));
    v.push(("ArpRange", 1.0 + f(0x80, 3, 2) as f32));
    v.push(("ArpSyncMode", 0.0));
    // velocidade 0..127 -> 30..300 do KV (aproximado, como no Stage 4)
    v.push(("ArpRate", 30.0 + f(0x81, 0, 7) as f32 * 270.0 / 127.0));
    v
}

/// Programa do Stage 4, do Stage 3 ou dos outros teclados (nordoutros.rs).
pub fn parse_program(b: &[u8]) -> Option<Ns4Program> {
    let mut p = parse_ns4p(b).or_else(|| parse_ns3f(b)).or_else(|| crate::nordoutros::parse(b))?;
    // a oitava do programa anterior não pode ficar: quem não lê a sua volta para 0
    for k in ["PianoOctave", "OrganOctave"] {
        if !p.fx.iter().any(|x| x.0 == k) {
            p.fx.push((k.into(), 0.0));
        }
    }
    Some(p)
}
