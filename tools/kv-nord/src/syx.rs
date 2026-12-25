//! Sons de synth em `.syx` de outros instrumentos (0.43.0).
//!
//! - Roland Juno-106 (e o DCO-106 e outros clones): mensagem de um som só,
//!   `F0 41 30|31 0n pp d0..d15 sw1 sw2 F7` (16 controles de 0 a 127 e duas chaves).
//!   Lê e grava.
//! - Sequential Prophet-5 Rev 4: programa `F0 01 31 02 grupo prog [152] F7` ou edição
//!   `F0 01 31 03 [152] F7`, com os 128 bytes na ordem dos NRPN 0-53 (manual "Prophet-5 MIDI
//!   Implementation 1.4"), empacotados de 7 em 7 com o bit mais alto num byte à frente. Só lê.
//! - Yamaha DX7: uma voz do banco do FM vira uma mensagem de voz única (formato 0, 155 bytes),
//!   que o Dexed e o DX7 abrem. Só grava (a leitura é a de `fm.rs`).
//!
//! Os sons lidos viram sons do synth do KV (parâmetros do EDITAR) com nome do arquivo e número do
//! programa; o que o KV não tem fica de fora e está escrito em docs/syx-formatos.md. Nenhum dado
//! de fábrica vem junto: o usuário abre os arquivos que ele tem.

use crate::fm::FmPatch;

/// Um som lido: nome, instrumento do EDITAR e parâmetros (nome do parâmetro, valor).
#[derive(Clone, Debug, PartialEq)]
pub struct SomLido {
    pub nome: String,
    pub inst: &'static str,
    pub v: Vec<(&'static str, f32)>,
}

// ---------------- curvas (as mesmas na leitura e na gravação) ----------------

fn n127(x: u8) -> f32 {
    x.min(127) as f32 / 127.0
}
fn para127(x: f32) -> u8 {
    (x.clamp(0.0, 1.0) * 127.0).round() as u8
}
/// x de 0 a `top` numa curva exponencial de `lo` a `lo * razao`
fn expo(x: u8, top: f32, lo: f32, razao: f32) -> f32 {
    lo * razao.powf(x.min(top as u8) as f32 / top)
}
fn expo_inv(v: f32, top: f32, lo: f32, razao: f32) -> u8 {
    if v <= lo {
        return 0;
    }
    ((v / lo).ln() / razao.ln() * top).round().clamp(0.0, top) as u8
}
/// arredonda a 4 casas: o mesmo número no JSON, no kv-golden e no teste
fn r4(v: f32) -> f32 {
    (v * 10000.0).round() / 10000.0
}

// ---------------- Juno-106 ----------------

/// Os 18 bytes de um som do Juno-106 (d0..d15, sw1, sw2).
pub type JunoPatch = [u8; 18];

const J_CUT: (f32, f32, f32) = (127.0, 20.0, 1000.0); // 20 Hz a 20 kHz
const J_ATK: (f32, f32, f32) = (127.0, 0.0015, 2000.0); // 1,5 ms a 3 s
const J_DR: (f32, f32, f32) = (127.0, 0.0015, 8000.0); // 1,5 ms a 12 s
const J_LFO: (f32, f32, f32) = (127.0, 0.1, 200.0); // 0,1 a 20 Hz
const J_NOISE: f32 = 0.7;
const J_LFO_PITCH: f32 = 0.5; // LFO no DCO no máximo = meia oitava para cada lado
const J_LFO_CUT: f32 = 0.5;

/// Acha as mensagens de som do Juno-106 num arquivo (podem vir várias seguidas).
pub fn juno_parse(bytes: &[u8]) -> Vec<(u8, JunoPatch)> {
    let mut out = Vec::new();
    let mut i = 0;
    // F0 41 30|31 0n pp, 18 bytes, F7 = 24 bytes
    while i + 24 <= bytes.len() {
        let m = &bytes[i..i + 24];
        if m[0] == 0xF0 && m[1] == 0x41 && (m[2] == 0x30 || m[2] == 0x31) && m[3] < 16 && m[23] == 0xF7 && m[4..23].iter().all(|&b| b < 128) {
            let mut p = [0u8; 18];
            p.copy_from_slice(&m[5..23]);
            out.push((m[4], p));
            i += 24;
        } else {
            i += 1;
        }
    }
    out
}

/// Número do som no painel do Juno-106: A/B, banco 1-8, som 1-8 ("A11" a "B88").
pub fn juno_numero(pp: u8) -> String {
    let pp = pp & 127;
    format!("{}{}{}", if pp < 64 { 'A' } else { 'B' }, (pp % 64) / 8 + 1, pp % 8 + 1)
}

/// Um som do Juno-106 nos parâmetros do synth do KV (motor DCO, filtro IR3109).
pub fn juno_to_kv(p: &JunoPatch) -> Vec<(&'static str, f32)> {
    let d = |k: usize| p[k];
    let (sw1, sw2) = (p[16], p[17]);
    let mut v: Vec<(&'static str, f32)> = vec![("OscMode", 10.0), ("FilterType", 6.0), ("Analog", 0.1), ("VelAmp", 0.0), ("VelFilter", 0.0)];
    // DCO: serra, pulso e sub do mesmo contador (as cinco misturas do motor DCO do KV)
    let (saw, pulse, sub) = (sw1 & 16 != 0, sw1 & 8 != 0, d(15));
    let wave = match (saw, pulse) {
        (true, true) => if sub >= 40 { 3.0 } else { 2.0 },
        (true, false) => 0.0,
        (false, true) => 1.0,
        (false, false) => 4.0,
    };
    v.push(("Waveform", wave));
    let pitch = if sw1 & 2 != 0 { 0.0 } else if sw1 & 1 != 0 { -12.0 } else if sw1 & 4 != 0 { 12.0 } else { 0.0 };
    v.push(("Pitch", pitch));
    // PWM: manual (sw2 bit 0 = 1) ou pelo LFO
    let pwm_lfo = sw2 & 1 == 0;
    v.push(("OscCtrl", r4(if pwm_lfo { 0.5 * n127(d(3)) } else { n127(d(3)) })));
    v.push(("NoiseLevel", r4(J_NOISE * n127(d(4)))));
    // HPF de 4 posições: 0 (reforço de grave) e 1 ficam sem corte
    let hpf = 3 - ((sw2 >> 3) & 3);
    v.push(("HpCutoff", [10.0, 10.0, 240.0, 720.0][hpf as usize]));
    v.push(("Cutoff", r4(expo(d(5), J_CUT.0, J_CUT.1, J_CUT.2))));
    v.push(("Resonance", r4(n127(d(6)))));
    v.push(("FilterEnv", r4(n127(d(7)))));
    v.push(("KeyTrack", r4(n127(d(9)))));
    // um só envelope (ADSR) para o filtro e o volume
    let a = r4(expo(d(11), J_ATK.0, J_ATK.1, J_ATK.2));
    let dd = r4(expo(d(12), J_DR.0, J_DR.1, J_DR.2));
    let s = r4(n127(d(13)));
    // o RELEASE do KV vai até 10 s
    let r = r4(expo(d(14), J_DR.0, J_DR.1, J_DR.2).min(10.0));
    let gate = sw2 & 4 != 0;
    let neg = sw2 & 2 != 0;
    if gate {
        v.extend([("Attack", 0.002), ("Decay", 0.002), ("Sustain", 1.0), ("Release", 0.01)]);
    } else {
        v.extend([("Attack", a), ("Decay", dd), ("Sustain", s), ("Release", r)]);
    }
    if gate || neg {
        v.extend([("FEnvOn", 1.0), ("FEnvAttack", a), ("FEnvDecay", dd), ("FEnvSustain", s), ("FEnvRelease", r)]);
        if neg {
            v.push(("FEnvInvertOn", 1.0));
        }
    }
    // LFO (triângulo): o KV tem um destino só, vai o mais forte (filtro, DCO ou PWM)
    let cand = [(0.0, n127(d(8)), J_LFO_CUT), (1.0, n127(d(2)), J_LFO_PITCH), (2.0, if pwm_lfo { n127(d(3)) } else { 0.0 }, 1.0)];
    let best = cand.iter().fold(None, |b: Option<&(f32, f32, f32)>, c| match b {
        Some(x) if x.1 >= c.1 => Some(x),
        _ if c.1 > 0.0 => Some(c),
        _ => b,
    });
    if let Some(&(dest, amt, k)) = best {
        v.push(("LfoShape", 0.0));
        v.push(("LfoDest", dest));
        v.push(("LfoAmount", r4(amt * k)));
        v.push(("LfoRate", r4(expo(d(0), J_LFO.0, J_LFO.1, J_LFO.2))));
    }
    v
}

/// O som do KV de volta num som do Juno-106 (`get` dá o valor de cada parâmetro do synth).
pub fn kv_to_juno(get: &dyn Fn(&str) -> f32) -> JunoPatch {
    let mut p = [0u8; 18];
    let dest = get("LfoDest").round() as i32;
    let amt = get("LfoAmount");
    p[0] = expo_inv(get("LfoRate"), J_LFO.0, J_LFO.1, J_LFO.2);
    p[2] = if dest == 1 { para127(amt / J_LFO_PITCH) } else { 0 };
    let pwm_lfo = dest == 2;
    p[3] = if pwm_lfo { para127(amt) } else { para127(get("OscCtrl")) };
    p[4] = para127(get("NoiseLevel") / J_NOISE);
    p[5] = expo_inv(get("Cutoff"), J_CUT.0, J_CUT.1, J_CUT.2);
    p[6] = para127(get("Resonance"));
    p[7] = para127(get("FilterEnv"));
    p[8] = if dest == 0 { para127(amt / J_LFO_CUT) } else { 0 };
    p[9] = para127(get("KeyTrack"));
    p[10] = 64;
    // com o envelope próprio do filtro, o ADSR do Juno vem dele (o volume vira GATE se for reto)
    let fenv = get("FEnvOn") >= 0.5;
    let (a, d, s, r) = if fenv {
        (get("FEnvAttack"), get("FEnvDecay"), get("FEnvSustain"), get("FEnvRelease"))
    } else {
        (get("Attack"), get("Decay"), get("Sustain"), get("Release"))
    };
    p[11] = expo_inv(a, J_ATK.0, J_ATK.1, J_ATK.2);
    p[12] = expo_inv(d, J_DR.0, J_DR.1, J_DR.2);
    p[13] = para127(s);
    p[14] = expo_inv(r, J_DR.0, J_DR.1, J_DR.2);
    let wave = get("Waveform").round() as i32;
    let (saw, pulse, sub) = match wave {
        0 => (true, false, 77),
        1 => (false, true, 77),
        2 => (true, true, 0),
        3 => (true, true, 77),
        _ => (false, false, 127),
    };
    p[15] = sub;
    let pitch = get("Pitch");
    let range = if pitch <= -6.0 { 1 } else if pitch >= 6.0 { 4 } else { 2 };
    // coro desligado: o coro do KV é da seção, não vai no som
    p[16] = range | if pulse { 8 } else { 0 } | if saw { 16 } else { 0 } | 32 | 64;
    let hp = get("HpCutoff");
    let hpf: u8 = if hp <= 30.0 { 1 } else if hp < 450.0 { 2 } else { 3 };
    let gate = fenv && get("Attack") <= 0.005 && get("Sustain") >= 0.99 && get("Release") <= 0.02;
    let neg = fenv && get("FEnvInvertOn") >= 0.5;
    p[17] = if pwm_lfo { 0 } else { 1 } | if neg { 2 } else { 0 } | if gate { 4 } else { 0 } | ((3 - hpf) << 3);
    p
}

/// Mensagem `.syx` de um som do Juno-106 (canal 1, som A11), que o Juno-106 e o DCO-106 abrem.
pub fn juno_syx(p: &JunoPatch) -> Vec<u8> {
    let mut m = vec![0xF0, 0x41, 0x30, 0x00, 0x00];
    m.extend(p.iter().map(|b| b & 127));
    m.push(0xF7);
    m
}

// ---------------- Prophet-5 Rev 4 ----------------

/// Desempacota o formato da Sequential: a cada 8 bytes, o primeiro tem os bits 7 dos 7 seguintes.
pub fn unpack_ms(d: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(d.len() * 7 / 8);
    for ch in d.chunks(8) {
        let ms = ch[0];
        for (k, &b) in ch[1..].iter().enumerate() {
            out.push((b & 127) | if ms >> k & 1 == 1 { 128 } else { 0 });
        }
    }
    out
}

/// O contrário de `unpack_ms` (para os testes).
pub fn pack_ms(d: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for ch in d.chunks(7) {
        let ms = ch.iter().enumerate().fold(0u8, |m, (k, &b)| m | ((b >> 7) << k));
        out.push(ms);
        out.extend(ch.iter().map(|b| b & 127));
    }
    out
}

/// Acha os programas do Prophet-5 Rev 4 num arquivo: (número "grupo-programa" ou "", 128 bytes).
pub fn p5_parse(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 5 <= bytes.len() {
        if bytes[i] == 0xF0 && bytes[i + 1] == 0x01 && bytes[i + 2] == 0x31 {
            let (head, num) = match bytes[i + 3] {
                0x02 if i + 6 <= bytes.len() => (6, format!("{}{:02}", bytes[i + 4] as u32 + 1, bytes[i + 5] as u32 + 1)),
                0x03 => (4, String::new()),
                _ => {
                    i += 1;
                    continue;
                }
            };
            if let Some(end) = bytes[i + head..].iter().position(|&b| b == 0xF7) {
                let data = &bytes[i + head..i + head + end];
                if data.len() >= 152 && data.iter().all(|&b| b < 128) {
                    let mut u = unpack_ms(&data[..152]);
                    u.truncate(128);
                    out.push((num, u));
                }
                i += head + end + 1;
                continue;
            }
        }
        i += 1;
    }
    out
}

const P_ATK: (f32, f32, f32) = (127.0, 0.001, 10000.0); // 1 ms a 10 s
const P_LFO: (f32, f32, f32) = (120.0, 0.05, 400.0); // 0,05 a 20 Hz

/// Um programa do Prophet-5 Rev 4 (128 bytes na ordem dos NRPN) nos parâmetros do synth do KV.
pub fn p5_to_kv(d: &[u8]) -> Vec<(&'static str, f32)> {
    let g = |k: usize| d.get(k).copied().unwrap_or(0);
    let on = |k: usize| g(k) != 0;
    // filtro: 0 = Rev 1/2 (SSM), 1 = Rev 3 (CEM 3320)
    let ft = if g(20) == 0 { 9.0 } else { 10.0 };
    let mut v: Vec<(&'static str, f32)> = vec![("OscMode", 0.0), ("FilterType", ft)];
    // oscilador A = o do KV; B = o 2º oscilador. Com A calado e B ligado, B vira o principal.
    let (la, lb) = (g(14), g(15));
    let a_wave = |saw: bool, sq: bool| if sq && !saw { 2.0 } else { 0.0 };
    // FREQ em semitons; 24 (C2) = afinação normal do teclado
    let fa = g(0).min(120) as f32;
    let fb = g(1).min(120) as f32;
    let fine = (g(2).min(127) as f32 - 64.0) * 50.0 / 64.0;
    let pw = |x: u8| r4((x.min(120) as f32 - 60.0).abs() / 60.0);
    // OSC CTRL: no pulso é a largura; na serra é o SYNC (A preso ao B: razão 1 + 4 x OSC CTRL)
    if la < 8 && lb >= 8 {
        let w = if on(6) && !on(5) && !on(7) { 3.0 } else { a_wave(on(5), on(7)) };
        v.push(("Waveform", w));
        v.push(("Pitch", (fb - 24.0).clamp(-24.0, 24.0)));
        v.push(("FineTune", r4(fine)));
        v.push(("OscCtrl", if w == 2.0 { pw(g(9)) } else { 0.0 }));
    } else {
        let w = a_wave(on(3), on(4));
        v.push(("Waveform", w));
        v.push(("Pitch", (fa - 24.0).clamp(-24.0, 24.0)));
        let sync = if on(10) && fa > fb { r4(((2f32.powf((fa - fb) / 12.0) - 1.0) / 4.0).min(1.0)) } else { 0.0 };
        v.push(("OscCtrl", if w == 2.0 { pw(g(8)) } else { sync }));
        if lb > 0 {
            let w2 = if on(5) { 0.0 } else if on(7) { 1.0 } else if on(6) { 2.0 } else { 0.0 };
            v.push(("Osc2Level", r4((lb as f32 / la.max(1) as f32).min(1.0))));
            v.push(("Osc2Waveform", w2));
            v.push(("Osc2Pitch", (fb - fa).clamp(-24.0, 24.0)));
            v.push(("Osc2Detune", r4(fine)));
        }
    }
    if g(16) > 0 {
        v.push(("NoiseLevel", r4(0.7 * n127(g(16)))));
    }
    if g(13) > 0 {
        v.push(("Glide", r4(g(13).min(120) as f32 / 120.0)));
    }
    v.push(("Cutoff", r4(expo(g(17), J_CUT.0, J_CUT.1, J_CUT.2))));
    v.push(("Resonance", r4(n127(g(18)))));
    v.push(("KeyTrack", [0.0, 0.5, 1.0][g(19).min(2) as usize]));
    v.push(("FilterEnv", r4(n127(g(40)))));
    // envelopes: filtro (43, 45, 47, 49) e volume (44, 46, 48, 50); RELEASE desligado = corte curto
    let rel = on(51);
    let t = |k: usize| r4(expo(g(k), P_ATK.0, P_ATK.1, P_ATK.2));
    let tr = |k: usize| if rel { t(k).min(10.0) } else { 0.005 };
    v.extend([("FEnvOn", 1.0), ("FEnvAttack", t(43)), ("FEnvDecay", t(45)), ("FEnvSustain", r4(n127(g(47)))), ("FEnvRelease", tr(49))]);
    v.extend([("Attack", t(44)), ("Decay", t(46)), ("Sustain", r4(n127(g(48)))), ("Release", tr(50))]);
    v.push(("VelFilter", r4(n127(g(41)))));
    v.push(("VelAmp", r4(n127(g(42)))));
    v.push(("Analog", r4(n127(g(37)))));
    // POLY MOD: envelope do filtro no pulso do A
    if on(35) && g(32) > 0 {
        v.push(("EnvOscCtrl", r4(n127(g(32)))));
    }
    // LFO: forma (triângulo, serra, quadrada) e o destino mais importante (filtro, altura, pulso)
    let shape = if on(24) { 0.0 } else if on(23) { 1.0 } else if on(25) { 2.0 } else { 0.0 };
    let dest = if on(31) { Some((0.0, 0.5)) } else if on(27) || on(28) { Some((1.0, 0.25)) } else if on(29) || on(30) { Some((2.0, 1.0)) } else { None };
    if let Some((dd, k)) = dest {
        let amt = n127(g(22));
        v.push(("LfoShape", shape));
        v.push(("LfoRate", r4(expo(g(21), P_LFO.0, P_LFO.1, P_LFO.2))));
        if amt > 0.0 {
            v.push(("LfoDest", dd));
            v.push(("LfoAmount", r4(amt * k)));
        } else if dd == 1.0 {
            // só pela roda: vibrato na roda de modulação
            v.push(("VibMode", 3.0));
            v.push(("VibRate", r4(expo(g(21), P_LFO.0, P_LFO.1, P_LFO.2).clamp(0.5, 10.0))));
        }
    }
    if on(52) {
        let n = g(53).min(10);
        v.push(("VoiceMode", 1.0));
        v.push(("Unison", if n <= 2 { 1.0 } else if n <= 5 { 2.0 } else { 3.0 }));
    }
    v
}

// ---------------- DX7 (voz única para o Dexed) ----------------

/// A voz do FM numa mensagem de voz única do DX7 (155 bytes e soma de conferência).
/// Só vozes de 6 operadores com senoides e algoritmos do DX7 (1 a 32).
pub fn dx7_voice_syx(p: &FmPatch) -> Result<Vec<u8>, String> {
    use crate::fm::OpWave;
    if p.algorithm >= 32 || p.ops[6].output_level > 0 || p.ops[7].output_level > 0 || p.ops[..6].iter().any(|o| o.wave != OpWave::Sine) {
        return Err("esta voz usa recursos do FM do KV que o DX7 não tem (8 operadores, outras ondas ou algoritmo 33-40)".into());
    }
    let mut d = Vec::with_capacity(155);
    for k in 0..6 {
        // no arquivo o primeiro é o OP6
        let o = &p.ops[5 - k];
        d.extend(o.rates.iter().map(|x| x.min(&99)));
        d.extend(o.levels.iter().map(|x| x.min(&99)));
        d.extend([o.break_point.min(99), o.left_depth.min(99), o.right_depth.min(99), o.left_curve & 3, o.right_curve & 3, o.rate_scaling & 7, o.amp_mod_sens & 3, o.vel_sens & 7, o.output_level.min(99), o.fixed as u8, o.coarse & 31, o.fine.min(99), o.detune.min(14)]);
    }
    d.extend(p.pitch_rates.iter().map(|x| x.min(&99)));
    d.extend(p.pitch_levels.iter().map(|x| x.min(&99)));
    d.extend([p.algorithm & 31, p.feedback & 7, p.osc_sync as u8, p.lfo_speed.min(99), p.lfo_delay.min(99), p.lfo_pmd.min(99), p.lfo_amd.min(99), p.lfo_sync as u8, p.lfo_wave.min(5), p.lfo_pms & 7, p.transpose.min(48)]);
    d.extend(p.name.iter().take(10).map(|b| if (32..127).contains(b) { *b } else { b' ' }));
    debug_assert_eq!(d.len(), 155);
    let sum = d.iter().fold(0u32, |s, &b| s + b as u32);
    let mut m = vec![0xF0, 0x43, 0x00, 0x00, 0x01, 0x1B];
    m.extend(&d);
    m.push(((128 - (sum & 127)) & 127) as u8);
    m.push(0xF7);
    Ok(m)
}

// ---------------- arquivo inteiro → sons do KV ----------------

/// Lê um `.syx` e devolve os sons para o KV (`base` = nome do arquivo sem extensão).
pub fn ler_arquivo(bytes: &[u8], base: &str) -> Result<Vec<SomLido>, String> {
    let juno = juno_parse(bytes);
    let p5 = p5_parse(bytes);
    let mut out = Vec::new();
    let um = juno.len() + p5.len() == 1;
    for (pp, p) in &juno {
        let nome = if um { base.to_string() } else { format!("{} {}", base, juno_numero(*pp)) };
        out.push(SomLido { nome, inst: "JUNO-106", v: juno_to_kv(p) });
    }
    for (k, (num, p)) in p5.iter().enumerate() {
        let num = if num.is_empty() { format!("{}", k + 1) } else { num.clone() };
        let nome = if um { base.to_string() } else { format!("{} {}", base, num) };
        out.push(SomLido { nome, inst: "PROPHET-5", v: p5_to_kv(p) });
    }
    out.truncate(512);
    if !out.is_empty() {
        return Ok(out);
    }
    if crate::fm::parse_syx(bytes).is_ok() {
        return Err("é um banco do DX7: abra em FM > CARREGAR FM".into());
    }
    Err("não é um som do Juno-106 nem do Prophet-5 Rev 4".into())
}

fn js(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn num(v: f32) -> String {
    let s = format!("{}", r4(v));
    if s == "-0" { "0".into() } else { s }
}

/// JSON do resultado (o mesmo formato do .kvsyn, com o token do pedido e a mensagem).
pub fn resultado_json(token: &str, r: &Result<Vec<SomLido>, String>) -> String {
    let (sons, msg) = match r {
        Ok(v) => (v.clone(), String::new()),
        Err(e) => (Vec::new(), e.clone()),
    };
    let lista: Vec<String> = sons
        .iter()
        .map(|s| {
            let v: Vec<String> = s.v.iter().map(|(k, x)| format!("{}: {}", js(k), num(*x))).collect();
            format!("{{\"nome\": {}, \"i\": {}, \"v\": {{{}}}}}", js(&s.nome), js(s.inst), v.join(", "))
        })
        .collect();
    format!(
        "{{\"token\": {}, \"formato\": \"KV Stage synth\", \"erro\": {}, \"sons\": [\n  {}\n]}}\n",
        js(token),
        js(&msg),
        lista.join(",\n  ")
    )
}

fn grava(out_dir: &std::path::Path, json: &str) {
    let _ = std::fs::create_dir_all(out_dir);
    let tmp = out_dir.join("syx.tmp");
    if std::fs::write(&tmp, json).is_ok() {
        let _ = std::fs::rename(&tmp, out_dir.join("syx.json"));
    }
}

fn status(token: &str, erro: &str) -> String {
    format!("{{\"token\": {}, \"formato\": \"KV Stage synth\", \"erro\": {}, \"sons\": []}}\n", js(token), js(erro))
}

/// Pedidos do painel (chegam pelo mesmo caminho do "SCAN|", em segundo plano):
/// - `SCAN|SYX|token|arquivo.syx`: lê os sons e grava `syx.json` em `out_dir`;
/// - `SCAN|JUNO|token|saida.syx|Nome=valor;Nome=valor...`: grava o som como Juno-106;
/// - `SCAN|DX7|token|saida.syx|n`: grava a voz n do banco do FM como voz do DX7 (`bank`).
pub fn pedido(req: &str, out_dir: &std::path::Path, bank: Option<&std::sync::Mutex<Vec<FmPatch>>>) {
    let p: Vec<&str> = req.splitn(5, '|').collect();
    let cmd = p.get(1).copied().unwrap_or("");
    let token = p.get(2).copied().unwrap_or("");
    let arq = p.get(3).copied().unwrap_or("").trim();
    let resto = p.get(4).copied().unwrap_or("");
    match cmd {
        "SYX" => {
            let base = std::path::Path::new(arq).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_else(|| "Importado".into());
            let r = std::fs::read(arq).map_err(|_| "não abriu o arquivo".to_string()).and_then(|b| ler_arquivo(&b, &base));
            grava(out_dir, &resultado_json(token, &r));
        }
        "JUNO" => {
            let mut vals: Vec<(String, f32)> = Vec::new();
            for kv in resto.split(';') {
                if let Some((k, x)) = kv.split_once('=') {
                    if let Ok(x) = x.trim().parse::<f32>() {
                        vals.push((k.trim().to_string(), x));
                    }
                }
            }
            let get = |n: &str| vals.iter().find(|(k, _)| k == n).map(|x| x.1).unwrap_or_else(|| padrao(n));
            let ok = std::fs::write(arq, juno_syx(&kv_to_juno(&get))).is_ok();
            grava(out_dir, &status(token, if ok { "" } else { "não gravou o arquivo" }));
        }
        "DX7" => {
            let n: usize = resto.trim().parse().unwrap_or(0);
            let voz = bank.and_then(|b| b.lock().ok().and_then(|g| g.get(n).copied()));
            let r = match voz {
                Some(v) => dx7_voice_syx(&v).and_then(|m| std::fs::write(arq, m).map_err(|_| "não gravou o arquivo".to_string())),
                None => Err("voz do FM não encontrada".to_string()),
            };
            grava(out_dir, &status(token, r.err().as_deref().unwrap_or("")));
        }
        _ => {}
    }
}

/// Valor padrão dos parâmetros que o pedido não mandou.
fn padrao(n: &str) -> f32 {
    faixa(n).map_or(0.0, |p| p.2)
}

/// (mínimo, máximo, padrão) do parâmetro do synth com esse nome.
pub fn faixa(n: &str) -> Option<(f32, f32, f32)> {
    (0..crate::engine::NUM_PARAMS).find_map(|i| crate::engine::param_info(i).filter(|p| p.0 == n).map(|p| (p.1, p.2, p.3)))
}

// ---------------- sons de teste (kv-golden e simulador) ----------------
// Valores feitos aqui para testar a leitura; não são sons de fábrica de nenhum instrumento.

/// Sons do Juno-106 para o kv-golden (cenários "syx_juno_*").
pub const JUNO_TESTES: &[(&str, JunoPatch)] = &[
    // serra + pulso + sub, 8', PWM pelo LFO, HPF 1, coro I
    ("pwm_pad", [60, 0, 0, 70, 0, 50, 40, 70, 0, 64, 64, 10, 60, 70, 40, 90, 2 | 8 | 16 | 64, 2 << 3]),
    // pulso 16', sub cheio, envelope curto no filtro: baixo
    ("pulse_bass", [40, 0, 0, 30, 0, 40, 60, 90, 0, 80, 64, 0, 45, 20, 10, 127, 1 | 8 | 32, 1]),
    // serra 8', VCA em GATE, envelope negativo, LFO no DCO
    ("gate_neg", [70, 0, 30, 0, 0, 80, 20, 60, 0, 40, 64, 30, 70, 50, 50, 0, 2 | 16 | 32, 1 | 2 | 4 | (3 << 3)]),
    // só o sub e ruído, 4', LFO no filtro, HPF 3
    ("sub_noise", [90, 0, 0, 0, 80, 70, 90, 40, 60, 127, 64, 60, 90, 100, 70, 100, 4 | 64, 1]),
];

/// Programas do Prophet-5 Rev 4 para o kv-golden (cenários "syx_p5_*"): (nome, [(byte, valor)]).
pub const P5_TESTES: &[(&str, &[(usize, u8)])] = &[
    // serra A uma quinta acima do B com SYNC, quadrada no B, Rev 3, LFO no filtro
    ("sync_fifth", &[(0, 31), (1, 24), (10, 1), (2, 70), (3, 1), (7, 1), (9, 60), (14, 120), (15, 90), (17, 70), (18, 30), (19, 2), (20, 1), (21, 60), (22, 20), (24, 1), (31, 1), (37, 40), (40, 80), (43, 10), (44, 5), (45, 70), (46, 60), (47, 50), (48, 110), (49, 60), (50, 60), (51, 1)]),
    // metais: duas serras desafinadas, Rev 1/2, envelope lento
    ("brass_rev2", &[(0, 24), (1, 24), (2, 72), (3, 1), (5, 1), (14, 110), (15, 100), (17, 45), (18, 15), (19, 1), (20, 0), (37, 60), (40, 90), (42, 40), (43, 45), (44, 40), (45, 75), (46, 70), (47, 60), (48, 100), (49, 55), (50, 55), (51, 1)]),
    // baixo em unison, pulso estreito, glide, release desligado
    ("unison_bass", &[(0, 12), (1, 12), (2, 60), (4, 1), (8, 20), (14, 127), (13, 30), (16, 20), (17, 30), (18, 50), (19, 1), (20, 1), (40, 100), (43, 0), (44, 0), (45, 50), (46, 60), (47, 0), (48, 90), (52, 1), (53, 4)]),
];

/// Os 128 bytes de um programa de teste do Prophet-5.
pub fn p5_bytes(v: &[(usize, u8)]) -> Vec<u8> {
    let mut d = vec![0u8; 128];
    for &(k, x) in v {
        d[k] = x;
    }
    d
}

/// Cenários do kv-golden com os sons lidos dos .syx de teste.
pub fn cenarios() -> Vec<(String, Vec<(&'static str, f32)>)> {
    let mut v = Vec::new();
    for (n, p) in JUNO_TESTES {
        v.push((format!("syx_juno_{n}"), juno_to_kv(p)));
    }
    for (n, b) in P5_TESTES {
        v.push((format!("syx_p5_{n}"), p5_to_kv(&p5_bytes(b))));
    }
    v
}

/// O arquivo de teste do simulador: um som do Juno-106 (A12) e um programa do Prophet-5 (1-01).
pub fn arquivo_teste() -> Vec<u8> {
    let mut f = juno_syx(&JUNO_TESTES[1].1);
    f[4] = 1;
    let mut pk = pack_ms(&p5_bytes(P5_TESTES[1].1));
    pk.resize(152, 0);
    f.extend([0xF0, 0x01, 0x31, 0x02, 0, 0]);
    f.extend(pk);
    f.push(0xF7);
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    fn val(v: &[(&str, f32)], n: &str) -> Option<f32> {
        v.iter().find(|x| x.0 == n).map(|x| x.1)
    }

    /// som de teste: serra + pulso, sub, 8', PWM pelo LFO, HPF 1, coro I
    pub const JUNO_TESTE: JunoPatch = [60, 0, 0, 70, 0, 50, 40, 70, 0, 64, 64, 10, 60, 70, 40, 90, 2 | 8 | 16 | 64, 2 << 3];

    #[test]
    fn juno_le_mensagens_seguidas() {
        let mut f = Vec::new();
        for pp in [0u8, 9, 127] {
            let mut m = juno_syx(&JUNO_TESTE);
            m[4] = pp;
            f.extend(m);
        }
        f.extend([0xF0, 0x41, 0x30]); // pedaço no fim: ignorado
        let v = juno_parse(&f);
        assert_eq!(v.len(), 3);
        assert_eq!(v[1].0, 9);
        assert_eq!(v[0].1, JUNO_TESTE);
        assert_eq!(juno_numero(0), "A11");
        assert_eq!(juno_numero(9), "A22");
        assert_eq!(juno_numero(127), "B88");
    }

    #[test]
    fn juno_para_kv() {
        let v = juno_to_kv(&JUNO_TESTE);
        assert_eq!(val(&v, "OscMode"), Some(10.0));
        assert_eq!(val(&v, "FilterType"), Some(6.0));
        assert_eq!(val(&v, "Waveform"), Some(3.0)); // serra + pulso + sub
        assert_eq!(val(&v, "Pitch"), Some(0.0));
        assert_eq!(val(&v, "LfoDest"), Some(2.0)); // PWM pelo LFO
        assert_eq!(val(&v, "HpCutoff"), Some(10.0));
        let c = val(&v, "Cutoff").unwrap();
        assert!(c > 300.0 && c < 400.0, "{c}");
        assert!(val(&v, "FEnvOn").is_none());
    }

    #[test]
    fn juno_ida_e_volta() {
        // KV -> Juno -> KV dá o mesmo som
        let v1 = juno_to_kv(&JUNO_TESTE);
        let get = |n: &str| val(&v1, n).unwrap_or_else(|| padrao(n));
        let p2 = kv_to_juno(&get);
        let v2 = juno_to_kv(&p2);
        for (k, x) in &v1 {
            let y = val(&v2, k).unwrap_or(f32::NAN);
            let tol = if *k == "Cutoff" || k.contains("Attack") || k.contains("Decay") || k.contains("Release") || *k == "LfoRate" { 0.06 * x.abs() + 0.002 } else { 0.01 };
            assert!((x - y).abs() <= tol, "{k}: {x} -> {y}");
        }
        // chaves: mesma onda, mesma oitava e mesmo HPF
        assert_eq!(p2[16] & 31, JUNO_TESTE[16] & 31);
        assert_eq!(p2[17] & !4, JUNO_TESTE[17] & !4);
    }

    #[test]
    fn juno_gate_e_envelope_negativo() {
        let mut p = JUNO_TESTE;
        p[17] |= 4 | 2;
        let v = juno_to_kv(&p);
        assert_eq!(val(&v, "Sustain"), Some(1.0));
        assert_eq!(val(&v, "FEnvOn"), Some(1.0));
        assert_eq!(val(&v, "FEnvInvertOn"), Some(1.0));
        let get = |n: &str| val(&v, n).unwrap_or_else(|| padrao(n));
        let p2 = kv_to_juno(&get);
        assert_eq!(p2[17] & 6, 6);
    }

    #[test]
    fn juno_faixas_validas() {
        // todos os 128 valores de cada controle dão parâmetros dentro da faixa do motor
        for k in 0..16 {
            for x in [0u8, 1, 63, 64, 126, 127] {
                for sw in [0u8, 255] {
                    let mut p = JUNO_TESTE;
                    p[k] = x;
                    p[16] = sw & 127;
                    p[17] = sw & 31;
                    for (n, y) in juno_to_kv(&p) {
                        let (lo, hi, _) = faixa(n).unwrap_or_else(|| panic!("{n}"));
                        assert!(y >= lo && y <= hi, "{n}={y}");
                    }
                }
            }
        }
    }

    pub fn p5_teste() -> Vec<u8> {
        let mut d = vec![0u8; 128];
        d[0] = 24; // A em C2
        d[1] = 31; // B uma quinta acima
        d[2] = 70;
        d[3] = 1; // A serra
        d[7] = 1; // B quadrada
        d[9] = 60;
        d[14] = 120;
        d[15] = 90;
        d[17] = 70;
        d[18] = 30;
        d[19] = 2;
        d[20] = 1;
        d[21] = 60;
        d[22] = 20;
        d[24] = 1; // LFO triângulo
        d[31] = 1; // LFO no filtro
        d[37] = 40;
        d[40] = 80;
        d[43] = 10;
        d[44] = 5;
        d[45] = 70;
        d[46] = 60;
        d[47] = 50;
        d[48] = 110;
        d[49] = 60;
        d[50] = 60;
        d[51] = 1;
        d
    }

    #[test]
    fn p5_empacotado() {
        let d: Vec<u8> = (0..128).map(|i| (i * 37 % 256) as u8).collect();
        let pk = pack_ms(&d);
        assert_eq!(pk.len(), 147);
        let mut pk152 = pk.clone();
        pk152.resize(152, 0);
        assert_eq!(&unpack_ms(&pk152)[..128], &d[..]);
    }

    #[test]
    fn p5_le_programa_e_edicao() {
        let mut pk = pack_ms(&p5_teste());
        pk.resize(152, 0);
        let mut f = vec![0xF0, 0x01, 0x31, 0x02, 2, 7];
        f.extend(&pk);
        f.push(0xF7);
        f.extend([0xF0, 0x01, 0x31, 0x03]);
        f.extend(&pk);
        f.push(0xF7);
        let v = p5_parse(&f);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].0, "308");
        assert_eq!(v[1].0, "");
        assert_eq!(v[0].1, p5_teste());
        let s = ler_arquivo(&f, "Meu P5").unwrap();
        assert_eq!(s[0].nome, "Meu P5 308");
        assert_eq!(s[1].nome, "Meu P5 2");
        assert_eq!(s[0].inst, "PROPHET-5");
    }

    #[test]
    fn p5_para_kv() {
        let v = p5_to_kv(&p5_teste());
        assert_eq!(val(&v, "FilterType"), Some(10.0));
        assert_eq!(val(&v, "Waveform"), Some(0.0));
        assert_eq!(val(&v, "Pitch"), Some(0.0));
        assert_eq!(val(&v, "Osc2Pitch"), Some(7.0));
        assert_eq!(val(&v, "Osc2Waveform"), Some(1.0));
        assert_eq!(val(&v, "KeyTrack"), Some(1.0));
        assert_eq!(val(&v, "LfoDest"), Some(0.0));
        assert_eq!(val(&v, "FEnvOn"), Some(1.0));
        // RELEASE desligado: corte curto
        let mut d = p5_teste();
        d[51] = 0;
        assert_eq!(val(&p5_to_kv(&d), "Release"), Some(0.005));
        // só B ligado: B vira o oscilador principal
        d[14] = 0;
        let w = p5_to_kv(&d);
        assert_eq!(val(&w, "Pitch"), Some(7.0));
        assert!(val(&w, "Osc2Level").is_none());
    }

    #[test]
    fn p5_faixas_validas() {
        for k in 0..54 {
            for x in [0u8, 1, 2, 60, 120, 127] {
                let mut d = p5_teste();
                d[k] = x;
                for (n, y) in p5_to_kv(&d) {
                    let (lo, hi, _) = faixa(n).unwrap_or_else(|| panic!("{n}"));
                    assert!(y >= lo && y <= hi, "{n}={y} (byte {k}={x})");
                }
            }
        }
    }

    #[test]
    fn dx7_voz_unica_volta_igual() {
        let bank = crate::fm::presets();
        let mut feitos = 0;
        for p in &bank {
            if let Ok(m) = dx7_voice_syx(p) {
                assert_eq!(m.len(), 163);
                let sum = m[6..161].iter().fold(0u32, |s, &b| s + b as u32);
                assert_eq!((sum + m[161] as u32) & 127, 0);
                let back = crate::fm::parse_syx(&m).unwrap();
                assert_eq!(back.len(), 1);
                let q = &back[0];
                assert_eq!(q.algorithm, p.algorithm);
                assert_eq!(q.name(), p.name().chars().take(10).collect::<String>().trim());
                for k in 0..6 {
                    assert_eq!(q.ops[k].output_level, p.ops[k].output_level);
                    assert_eq!(q.ops[k].coarse, p.ops[k].coarse);
                    assert_eq!(q.ops[k].rates, p.ops[k].rates);
                    assert_eq!(q.ops[k].detune, p.ops[k].detune);
                }
                feitos += 1;
            }
        }
        assert!(feitos >= 3, "{feitos}");
        // voz de 8 operadores: não vai
        assert!(bank.iter().any(|p| dx7_voice_syx(p).is_err()));
    }

    /// a resposta que o simulador usa (tools/qa/dados/syx-resposta.json) é a que o motor dá
    #[test]
    fn resposta_do_simulador_igual() {
        let r = ler_arquivo(&arquivo_teste(), "Meu Banco");
        let j = resultado_json("@TOKEN@", &r);
        let f = concat!(env!("CARGO_MANIFEST_DIR"), "/../qa/dados/syx-resposta.json");
        if std::env::var("KV_GRAVAR_SYX").is_ok() {
            std::fs::write(f, &j).unwrap();
        }
        assert_eq!(std::fs::read_to_string(f).unwrap_or_default(), j, "rode com KV_GRAVAR_SYX=1 para refazer");
        assert_eq!(r.unwrap().len(), 2);
    }

    #[test]
    fn cenarios_do_golden() {
        let c = cenarios();
        assert_eq!(c.len(), 7);
        let sync = c.iter().find(|x| x.0 == "syx_p5_sync_fifth").unwrap();
        let oc = sync.1.iter().find(|x| x.0 == "OscCtrl").unwrap().1;
        assert!((oc - 0.1241).abs() < 0.001, "SYNC uma quinta acima: {oc}");
        for (n, v) in &c {
            for (k, y) in v {
                let (lo, hi, _) = faixa(k).unwrap_or_else(|| panic!("{n}: {k}"));
                assert!(*y >= lo && *y <= hi, "{n}: {k}={y}");
            }
        }
    }

    #[test]
    fn pedido_grava_json_e_syx() {
        let dir = std::env::temp_dir().join(format!("kv-syx-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let f = dir.join("som.syx");
        std::fs::write(&f, juno_syx(&JUNO_TESTE)).unwrap();
        pedido(&format!("SCAN|SYX|t1|{}", f.display()), &dir, None);
        let j = std::fs::read_to_string(dir.join("syx.json")).unwrap();
        assert!(j.contains("\"token\": \"t1\""));
        assert!(j.contains("\"nome\": \"som\""));
        assert!(j.contains("\"i\": \"JUNO-106\""));
        // gravar como Juno-106 e ler de volta
        let o = dir.join("saida.syx");
        pedido(&format!("SCAN|JUNO|t2|{}|Waveform=1;Cutoff=1000;Pitch=-12", o.display()), &dir, None);
        let back = juno_parse(&std::fs::read(&o).unwrap());
        assert_eq!(back.len(), 1);
        assert_eq!(back[0].1[16] & 31, 1 | 8);
        assert!(std::fs::read_to_string(dir.join("syx.json")).unwrap().contains("\"t2\""));
        // DX7 a partir do banco
        let bank = std::sync::Mutex::new(crate::fm::presets());
        let o7 = dir.join("dx7.syx");
        pedido(&format!("SCAN|DX7|t3|{}|0", o7.display()), &dir, Some(&bank));
        assert_eq!(crate::fm::parse_syx(&std::fs::read(&o7).unwrap()).unwrap().len(), 1);
        // arquivo que não é de nenhum dos dois
        let x = dir.join("x.syx");
        std::fs::write(&x, [0xF0, 0x7E, 0xF7]).unwrap();
        pedido(&format!("SCAN|SYX|t4|{}", x.display()), &dir, None);
        assert!(std::fs::read_to_string(dir.join("syx.json")).unwrap().contains("Prophet-5"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
