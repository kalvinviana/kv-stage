//! Programas do Electro 6 (`.ne6p`), Piano 4 (`.np4p`), Piano 5 (`.np5p`), Grand 2 (`.ng2p`) e
//! Wave 2 (`.nw2p`), lidos no mesmo formato do Stage 4 (`Ns4Program`).
//!
//! O arquivo: cabeçalho `CBIN` (44 bytes no novo; 24 no antigo, que tem 2 bytes de conferência no
//! fim), a versão do formato em 4 bytes e uma fila de blocos, cada um com 1 byte de tamanho e os
//! campos em bits, do mais significativo para o menos. As posições estão em
//! docs/format/outros-nord.md, com a origem e o que foi conferido. Um arquivo com outra divisão de
//! blocos (versões antigas do Electro 6, por exemplo) é recusado, e o programa fica com a lista de
//! timbres do pacote, como antes.
use crate::nordlib::{bits, bundle_deps, curve, morph_name, name_hash, signed, stem_of, Ns4Program, OrganLayer, ATTACK_MS, CUTOFF_HZ, DECAY_MS, LFO_HZ, NORD_UNI_DETUNE};
use std::path::Path;

type Valores = Vec<(&'static str, f32)>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Modelo {
    Electro6,
    Piano4,
    Piano5,
    Grand2,
    Wave2,
}

/// Tamanho de cada bloco, na ordem do arquivo. No Wave 2 é o começo comum e a parte de um slot,
/// que se repete quatro vezes.
const ELECTRO6: [usize; 14] = [14, 17, 23, 31, 9, 9, 9, 9, 8, 14, 14, 8, 14, 14];
const PIANO4: [usize; 4] = [11, 17, 23, 31];
const PIANO5: [usize; 6] = [12, 39, 31, 31, 57, 57];
const GRAND2: [usize; 11] = [10, 5, 13, 13, 21, 21, 5, 20, 20, 21, 21];
const WAVE2_COMUM: usize = 63;
const WAVE2_SLOT: [usize; 10] = [54, 32, 14, 45, 25, 14, 11, 27, 9, 3];
/// O Wave 2 de sistema antigo (formato 2.01): sem o último bloco do slot e com três blocos mais
/// curtos no fim. As posições dos campos que o KV lê são as mesmas.
const WAVE2_ANTIGO_COMUM: usize = 58;
const WAVE2_ANTIGO_SLOT: [usize; 9] = [54, 29, 14, 45, 25, 14, 11, 26, 9];

/// Um bloco já separado: `n(posição, bits)`.
#[derive(Clone, Copy)]
struct Bloco<'a>(&'a [u8]);

impl Bloco<'_> {
    fn n(&self, at: usize, n: usize) -> u32 {
        bits(self.0, at, n)
    }
    fn liga(&self, at: usize) -> bool {
        self.n(at, 1) != 0
    }
    /// 7 bits, 0..127 -> 0..1
    fn n7(&self, at: usize) -> f32 {
        self.n(at, 7) as f32 / 127.0
    }
    fn sinal(&self, at: usize, n: usize) -> i32 {
        signed(self.n(at, n), n)
    }
}

/// Divisões de blocos conhecidas de cada modelo, e o modelo.
fn divisoes(tipo: &[u8]) -> Option<(Modelo, Vec<Vec<usize>>)> {
    let wave2 = |comum: usize, slot: &[usize]| std::iter::once(comum).chain((0..4).flat_map(|_| slot.iter().copied())).collect();
    Some(match tipo {
        b"ne6" => (Modelo::Electro6, vec![ELECTRO6.to_vec()]),
        b"np4" => (Modelo::Piano4, vec![PIANO4.to_vec()]),
        b"np5" => (Modelo::Piano5, vec![PIANO5.to_vec()]),
        b"ng2" => (Modelo::Grand2, vec![GRAND2.to_vec()]),
        b"nw2" => (Modelo::Wave2, vec![wave2(WAVE2_COMUM, &WAVE2_SLOT), wave2(WAVE2_ANTIGO_COMUM, &WAVE2_ANTIGO_SLOT)]),
        _ => return None,
    })
}

/// Modelo e blocos do programa (ou do Live, que tem o mesmo corpo).
fn separar(b: &[u8]) -> Option<(Modelo, Vec<Bloco<'_>>)> {
    if b.len() < 12 || &b[0..4] != b"CBIN" || !matches!(b[11], b'p' | b'l') {
        return None;
    }
    let (modelo, conhecidas) = divisoes(&b[8..11])?;
    let corpo = if b[4] == 0 { b.get(24..b.len().checked_sub(2)?)? } else { b.get(44..)? };
    let tamanhos = conhecidas.into_iter().find(|d| corpo.len() == 4 + d.iter().map(|t| t + 1).sum::<usize>())?;
    let mut at = 4;
    let mut blocos = Vec::with_capacity(tamanhos.len());
    for t in tamanhos {
        if corpo[at] as usize != t {
            return None;
        }
        blocos.push(Bloco(&corpo[at + 1..at + 1 + t]));
        at += 1 + t;
    }
    Some((modelo, blocos))
}

pub fn parse(b: &[u8]) -> Option<Ns4Program> {
    let (modelo, bl) = separar(b)?;
    let mut p = Ns4Program { som_na_amostra: true, ..Default::default() };
    match modelo {
        Modelo::Electro6 | Modelo::Piano4 => uma_camada(&mut p, modelo == Modelo::Electro6, &bl),
        Modelo::Piano5 => piano5(&mut p, &bl),
        Modelo::Grand2 => grand2(&mut p, &bl),
        Modelo::Wave2 => wave2(&mut p, &bl),
    }
    Some(p)
}

// ------------------------------------------------------------------ partes comuns

/// Botão único de DECAY/RELEASE: no meio a nota segura e solta seca; para a esquerda ela cai
/// (quanto mais longe, mais depressa); para a direita segura e demora a soltar.
fn queda_ou_soltura(x: i32, v: &mut Valores) {
    let x = x.clamp(-60, 60);
    let raw = if x < 0 { 60 + x } else { x } * 127 / 60;
    let s = curve(&DECAY_MS, raw as u32) / 1000.0;
    v.push(("Decay", s.min(45.0)));
    v.push(("Sustain", if x < 0 { 0.0 } else { 1.0 }));
    v.push(("Release", s.min(10.0)));
}

fn ataque(raw: u32) -> (&'static str, f32) {
    ("Attack", (curve(&ATTACK_MS, raw) / 1000.0).min(10.0))
}

/// Filtro na ordem do Nord: LP12, LP24, Mini Moog, LP+HP, BP, HP.
fn filtro(tipo: u32, corte: u32, res: u32, v: &mut Valores) {
    let t = (tipo as usize).min(5);
    v.push(("FilterType", [0.0, 1.0, 2.0, 1.0, 3.0, 4.0][t]));
    v.push(("Cutoff", curve(&CUTOFF_HZ, corte).clamp(20.0, 20000.0)));
    // no LP+HP o RES é o corte do passa-altas (como no Stage)
    v.push(("Resonance", if t == 3 { 0.0 } else { res as f32 / 127.0 }));
    v.push(("HpCutoff", if t == 3 { curve(&CUTOFF_HZ, res).clamp(20.0, 4000.0) } else { 10.0 }));
}

/// Vozes na ordem Poly, Legato, Mono -> KV 0 Poly, 2 Legato, 1 Mono.
fn vozes(modo: u32, glide: f32, v: &mut Valores) {
    v.push(("VoiceMode", [0.0, 2.0, 1.0][(modo as usize).min(2)]));
    v.push(("Glide", glide));
}

fn unison(n: u32, v: &mut Valores) {
    v.push(("Unison", n as f32));
    v.push(("UniDetune", NORD_UNI_DETUNE[(n as usize).min(3)]));
}

/// Um efeito de cada tipo já nas unidades do KV; `escreve` põe na cadeia de uma seção.
#[derive(Clone, Copy, Default, PartialEq)]
struct Efeitos {
    mod1: Option<(f32, f32, f32)>, // tipo, velocidade 0..1, quanto
    mod2: Option<(f32, f32, f32)>,
    amp: Option<(f32, f32)>,          // tipo, drive
    eq: Option<(f32, f32, f32, f32)>, // agudos, médios, graves (dB), frequência dos médios 0..1
    comp: Option<f32>,
    delay: Option<(f32, f32, f32, bool)>, // tempo 0..1, mistura, repetições, ping-pong
    reverb: Option<(f32, f32, f32)>,      // tipo, cor, mistura
}

impl Efeitos {
    fn escreve(&self, sec: &str, out: &mut Vec<(String, f32)>) {
        let mut put = |k: &str, v: f32| out.push((format!("{sec}{k}"), v));
        let liga = |x: bool| f32::from(u8::from(x));
        let rate = |x: f32| 0.05 * 240f32.powf(x);
        for (nome, m) in [("Mod1", self.mod1), ("Mod2", self.mod2)] {
            let (t, r, a) = m.unwrap_or((0.0, 0.5, 0.5));
            put(&format!("{nome}On"), liga(m.is_some()));
            put(&format!("{nome}Type"), t);
            put(&format!("{nome}Rate"), rate(r));
            put(&format!("{nome}Amount"), a);
        }
        // no KV o AMP e o EQ ligam juntos: só o EQ fica no tipo 0 com o drive em zero (como no Stage)
        let (tipo, drive) = self.amp.unwrap_or((0.0, 0.0));
        let (agudo, medio, grave, freq) = self.eq.unwrap_or((0.0, 0.0, 0.0, 0.5));
        put("AmpOn", liga(self.amp.is_some() || (agudo, medio, grave) != (0.0, 0.0, 0.0)));
        put("AmpType", tipo);
        put("Drive", drive);
        put("Treble", agudo);
        put("Mid", medio);
        put("Bass", grave);
        put("MidFreq", 200.0 * 40f32.powf(freq));
        put("CompOn", liga(self.comp.is_some()));
        put("CompAmount", self.comp.unwrap_or(0.3));
        let (tempo, mix, fb, pp) = self.delay.unwrap_or((0.5, 0.5, 0.35, false));
        put("DelayOn", liga(self.delay.is_some()));
        put("DelayTime", 1500.0 * (20.0f32 / 1500.0).powf(tempo));
        put("DelayMix", mix);
        put("DelayFeedback", fb);
        put("DelayPingPong", liga(pp));
        let (t, cor, m) = self.reverb.unwrap_or((2.0, 0.0, 0.3));
        put("ReverbOn", liga(self.reverb.is_some()));
        put("ReverbType", t);
        put("ReverbColor", cor);
        put("ReverbMix", m);
    }
}

/// Cadeias das camadas de uma seção: iguais nas camadas ligadas = uma só (a da seção).
fn cadeias(sec: &str, fx: &[Efeitos], ligadas: &[bool], out: &mut Vec<(String, f32)>) {
    let lit: Vec<Efeitos> = fx.iter().zip(ligadas).filter(|(_, &o)| o).map(|(f, _)| *f).collect();
    let diferem = lit.windows(2).any(|w| w[0] != w[1]);
    for (l, f) in fx.iter().enumerate() {
        let f = if diferem { f } else { lit.first().unwrap_or(f) };
        f.escreve(&format!("{sec}{}", ["", "B", "C"][l]), out);
    }
    out.push((format!("{sec}FxLayers"), f32::from(u8::from(diferem))));
}

/// EQ de ±60 passos (0,25 dB cada): devolve dB.
fn db(x: i32) -> f32 {
    (x as f32 * 0.25).clamp(-15.0, 15.0)
}

/// MOD 1 do Electro 6 e dos Piano: Tremolo 1-3, Panning 1-3, Wah-Wah, Ring Mod.
fn mod1_rack(t: u32) -> (f32, f32) {
    match t {
        0..=2 => (0.0, (t + 1) as f32 / 3.0),
        3..=5 => (1.0, (t - 2) as f32 / 3.0),
        6 => (3.0, 0.5),
        _ => (2.0, 0.5),
    }
}

/// MOD 2: Phaser 1/2, Flanger, Chorus 1/2, Vibe.
const MOD2_KV: [f32; 6] = [2.0, 2.0, 1.0, 0.0, 0.0, 3.0];

fn cor_reverb(cor: u32, chorale: bool) -> f32 {
    if chorale { 3.0 } else { [0.0, 2.0, 1.0, 0.0][cor as usize & 3] }
}

#[derive(Clone, Copy)]
enum Caixa {
    /// sem efeito aqui: Clean, ou o Rotary do órgão (que é a Leslie)
    Nada,
    Amp(f32),
    Comp,
}

const REPETICOES: [f32; 4] = [0.15, 0.35, 0.55, 0.75];

fn mod2_rack(tipo: u32, rate: f32, fundo: bool) -> (f32, f32, f32) {
    (MOD2_KV[(tipo as usize).min(5)], rate, if fundo { 0.85 } else { 0.5 })
}

/// Efeitos do Electro 6 e do Piano 4 que agem na seção `fonte` (0 órgão, 1 piano, 2 synth). O
/// Piano 4 não tem órgão e grava a fonte menos 1. O reverb é um só, para tudo.
fn rack_electro(b: Bloco, electro: bool, fonte: u32) -> Efeitos {
    let on = |liga: usize, src: usize| b.liga(liga) && b.n(src, 2) + u32::from(!electro) == fonte;
    let mut e = Efeitos::default();
    if on(0, 1) {
        let (t, a) = mod1_rack(b.n(3, 3));
        e.mod1 = Some((t, b.n7(6), a));
    }
    if on(14, 15) {
        e.mod2 = Some(mod2_rack(b.n(17, 3), b.n7(20), b.liga(27)));
    }
    if on(28, 29) {
        // tempo de 14 bits: os 7 de cima bastam (como no Stage 4)
        e.delay = Some((b.n7(31), b.n7(45), REPETICOES[b.n(53, 2) as usize], b.liga(52)));
    }
    if on(55, 56) {
        e.eq = Some((db(b.sinal(58, 7)), db(b.sinal(65, 7)), db(b.sinal(72, 7)), b.n7(79)));
    }
    if b.liga(86) {
        e.reverb = Some(([1.0, 2.0, 4.0, 4.0][b.n(87, 2) as usize], b.n(89, 1) as f32, b.n7(90)));
    }
    if on(97, 105) {
        use Caixa::*;
        // Electro 6: Clean, Small, JC, Twin, Rotary, Comp; Piano 4: Small, JC, Twin, Dist, Comp
        let rotary = if fonte == 0 { Nada } else { Amp(3.0) };
        let caixas = if electro { [Nada, Amp(0.0), Amp(1.0), Amp(2.0), rotary, Comp] } else { [Amp(0.0), Amp(1.0), Amp(2.0), Amp(6.0), Comp, Comp] };
        e.caixa(caixas[(b.n(107, 3) as usize).min(5)], b.n7(98));
    }
    e
}

/// Efeitos do Piano 5 que agem na seção (`synth` ou piano). A ordem das fontes (0..5, e 6 = todas
/// no delay e no EQ) ainda não foi conferida num arquivo: 0 a 2 = piano, 3 a 5 = synth. Com uma
/// seção só ligada (`sozinha`), o efeito vai para ela.
fn rack_piano5(b: Bloco, synth: bool, sozinha: bool) -> Efeitos {
    let on = |liga: usize| {
        let f = b.n(liga + 1, 3);
        b.liga(liga) && (sozinha || f >= 6 || (f >= 3) == synth)
    };
    let mut e = Efeitos::default();
    if on(0) {
        let (t, a) = mod1_rack(b.n(4, 3));
        e.mod1 = Some((t, b.n7(7), a));
    }
    if on(15) {
        e.mod2 = Some(mod2_rack(b.n(19, 3), b.n7(22), b.liga(29)));
    }
    if on(30) {
        e.delay = Some((b.n7(34), b.n7(48), REPETICOES[b.n(55, 2) as usize], b.liga(57)));
    }
    if on(58) {
        e.eq = Some((db(b.sinal(62, 7)), db(b.sinal(76, 7)), db(b.sinal(69, 7)), b.n7(83)));
    }
    if b.liga(90) {
        e.reverb = Some((REVERB5[(b.n(91, 3) as usize).min(4)], cor_reverb(b.n(94, 2), b.liga(103)), b.n7(96)));
    }
    if on(104) {
        use Caixa::*;
        let caixas = [Amp(0.0), Amp(1.0), Amp(2.0), Amp(6.0), Comp];
        e.caixa(caixas[(b.n(115, 3) as usize).min(4)], b.n7(108));
    }
    e
}

/// Booth, Room, Stage, Hall, Cathedral (Piano 5 e Wave 2) -> tipos do KV.
const REVERB5: [f32; 5] = [0.0, 1.0, 2.0, 4.0, 5.0];

impl Efeitos {
    fn caixa(&mut self, c: Caixa, quanto: f32) {
        match c {
            Caixa::Nada => {}
            Caixa::Amp(t) => self.amp = Some((t, quanto)),
            Caixa::Comp => self.comp = Some(quanto),
        }
    }
}

// ------------------------------------------------------------------ Electro 6 e Piano 4

/// Um piano e uma amostra; o Electro 6 tem também o órgão, com dois manuais de dois presets.
fn uma_camada(p: &mut Ns4Program, electro: bool, bl: &[Bloco]) {
    let (com, pno, syn, fx) = (bl[0], bl[1], bl[2], bl[3]);
    p.pno_on = pno.liga(0);
    p.piano[0] = (p.pno_on, pno.n(16, 3) as u8, pno.n(26, 32));
    p.levels[0] = pno.n7(3);
    p.fx.push(("PianoOctave".into(), oitava(pno.sinal(10, 4))));

    p.syn_on = syn.liga(0);
    p.synth[0] = (p.syn_on, syn.n(25, 32));
    p.levels[2] = syn.n7(3);
    let v = &mut p.synth_kv[0];
    v.push(("Pitch", semitons(12 * syn.sinal(10, 4))));
    v.push(("FilterOn", f32::from(u8::from(syn.n(63, 7) < 127))));
    filtro(syn.n(58, 3), syn.n(63, 7), 0, v);
    v.push(ataque(syn.n(77, 7)));
    queda_ou_soltura(syn.sinal(86, 7), v);

    for (fonte, sec) in ["Organ", "Piano", "Synth"].iter().enumerate() {
        cadeias(sec, &[rack_electro(fx, electro, fonte as u32)], &[true], &mut p.fx);
    }
    // Leslie: o tipo ROTARY do efeito de alto-falante, com o órgão como fonte
    let leslie = electro && fx.liga(97) && fx.n(105, 2) == 0 && fx.n(107, 3) == 4;
    p.fx.push(("RotaryOn".into(), f32::from(u8::from(leslie))));
    if !electro {
        return;
    }
    p.fx.push(("RotaryFast".into(), f32::from(u8::from(com.n(13, 2) == 3))));
    if leslie {
        p.fx.push(("RotaryDrive".into(), fx.n7(98)));
    }
    let (org, manual) = (bl[4], bl[7]);
    p.org_on = org.liga(0);
    let model = match manual.n(7, 3) as u8 {
        m @ 0..=4 => m,
        _ => 0, // "B3 Bass"
    };
    for l in 0..2 {
        // manual A: blocos 8 (qual preset), 9 e 10; manual B: 11, 12 e 13
        let base = 8 + 3 * l;
        let pr = bl[base + 1 + bl[base].n(0, 1) as usize];
        let mut d = [0u8; 9];
        for (i, x) in d.iter_mut().enumerate() {
            *x = (pr.n(4 * i, 4) as u8).min(8);
        }
        let b3 = model == 0;
        p.organ[l] = OrganLayer {
            // o manual B só toca num segundo teclado ou numa parte da divisão, que o KV não lê
            on: p.org_on && l == 0,
            model,
            drawbars: d,
            vib: pr.liga(36),
            perc: [b3 && pr.liga(37), b3 && pr.liga(38), b3 && pr.liga(39), b3 && pr.liga(40)],
        };
        p.levels[5 + l] = manual.n7(0);
    }
    p.fx.push(("OrganOctave".into(), oitava(bl[5].sinal(2, 4))));
}

fn oitava(x: i32) -> f32 {
    x.clamp(-2, 2) as f32
}

fn semitons(x: i32) -> f32 {
    x.clamp(-24, 24) as f32
}

/// A oitava do piano no KV é uma só para as duas camadas: vale a da primeira ligada.
fn oitava_do_piano(p: &mut Ns4Program, oit: [i32; 2]) {
    let l = usize::from(!p.piano[0].0 && p.piano[1].0);
    p.fx.push(("PianoOctave".into(), oitava(oit[l])));
}

// ------------------------------------------------------------------ Piano 5

fn piano5(p: &mut Ns4Program, bl: &[Bloco]) {
    let (com, fx) = (bl[0], bl[1]);
    // bit de baixo = camada A
    let (pe, se) = (com.n(2, 2), com.n(4, 2));
    for l in 0..2 {
        let pno = bl[2 + l];
        p.piano[l] = (pe >> l & 1 != 0, pno.n(16, 3) as u8, pno.n(26, 32));
        p.levels[l] = pno.n7(2);
        let syn = bl[4 + l];
        p.synth[l] = (se >> l & 1 != 0, syn.n(31, 32));
        p.levels[2 + l] = syn.n7(2);
        let v = &mut p.synth_kv[l];
        v.push(("Pitch", semitons(12 * syn.sinal(9, 4))));
        v.push(ataque(syn.n(63, 7)));
        queda_ou_soltura(syn.sinal(70, 7), v);
        unison(syn.n(79, 2), v);
        vozes(syn.n(103, 2), syn.n(105, 2) as f32 * 0.15, v);
    }
    p.pno_on = pe != 0;
    p.syn_on = se != 0;
    oitava_do_piano(p, [bl[2].sinal(9, 4), bl[3].sinal(9, 4)]);
    let sozinha = p.pno_on != p.syn_on;
    cadeias("Piano", &[rack_piano5(fx, false, sozinha)], &[true], &mut p.fx);
    cadeias("Synth", &[rack_piano5(fx, true, sozinha)], &[true], &mut p.fx);
}

// ------------------------------------------------------------------ Grand 2

fn grand2(p: &mut Ns4Program, bl: &[Bloco]) {
    let com = bl[0];
    let (pe, se) = (bl[1].n(1, 2), bl[6].n(1, 2));
    // reverb: um só para o programa, com a quantidade de cada camada.
    // Spring, Booth, Room, Stage, Hall, Cathedral -> KV
    let reverb = com.liga(17).then(|| ([3.0, 0.0, 1.0, 2.0, 4.0, 5.0][(com.n(20, 3) as usize).min(5)], cor_reverb(com.n(18, 2), com.liga(24))));
    let cadeia = |b: Bloco| {
        let mut e = Efeitos::default();
        if b.liga(0) {
            // Tremolo, Pan suave, Pan forte, Spin, Wah, Ring Mod
            let t = [0.0, 1.0, 1.0, 1.0, 3.0, 2.0][(b.n(15, 3) as usize).min(5)];
            e.mod1 = Some((t, b.n7(1), b.n7(8)));
        }
        if b.liga(19) {
            e.mod2 = Some((MOD2_KV[(b.n(34, 3) as usize).min(5)], b.n7(20), b.n7(27)));
        }
        if b.liga(38) {
            e.eq = Some((db(b.sinal(39, 7)), db(b.sinal(46, 7)), db(b.sinal(53, 7)), b.n7(60)));
        }
        if b.liga(67) {
            e.delay = Some((b.n7(68), b.n7(82), b.n7(93), b.n(89, 2) != 0));
        }
        if b.liga(101) {
            // Clean, Twin, JC, Small
            let tipo = [0.0, 2.0, 1.0, 0.0][b.n(109, 3) as usize & 3];
            e.amp = Some((tipo, b.n7(102)));
        }
        if b.liga(113) {
            e.comp = Some(b.n7(114));
        }
        e.reverb = reverb.map(|(t, c)| (t, c, b.n7(121)));
        e
    };
    for l in 0..2 {
        let pno = bl[2 + l];
        p.piano[l] = (pe >> l & 1 != 0, pno.n(15, 3) as u8, pno.n(25, 32));
        p.levels[l] = pno.n7(0);
        let syn = bl[7 + l];
        p.synth[l] = (se >> l & 1 != 0, syn.n(23, 32));
        p.levels[2 + l] = syn.n7(0);
        let v = &mut p.synth_kv[l];
        v.push(("Pitch", semitons(12 * syn.sinal(57, 4))));
        v.push(ataque(syn.n(74, 7)));
        queda_ou_soltura(syn.sinal(81, 7), v);
        unison(syn.n(72, 2), v);
        vozes(syn.n(68, 2), syn.n(70, 2) as f32 * 0.15, v);
    }
    p.pno_on = pe != 0;
    p.syn_on = se != 0;
    oitava_do_piano(p, [bl[2].sinal(9, 4), bl[3].sinal(9, 4)]);
    cadeias("Piano", &[cadeia(bl[4]), cadeia(bl[5])], &[p.piano[0].0, p.piano[1].0], &mut p.fx);
    cadeias("Synth", &[cadeia(bl[9]), cadeia(bl[10])], &[p.synth[0].0, p.synth[1].0], &mut p.fx);
}

// ------------------------------------------------------------------ Wave 2

/// Quatro slots de synth. O KV recebe três camadas de um programa Nord: entram os três primeiros
/// slots ligados, na ordem (e, com menos de três, os desligados completam).
fn wave2(p: &mut Ns4Program, bl: &[Bloco]) {
    let com = bl[0];
    // blocos por slot: 10, ou 9 no sistema antigo
    let n = (bl.len() - 1) / 4;
    // gravado como 0..14 = 1..15 (sempre há um slot ligado); bit de baixo = slot A
    let mask = com.n(2, 4) + 1;
    let ligado = |s: usize| mask >> s & 1 != 0;
    let ordem: Vec<usize> = (0..4).filter(|&s| ligado(s)).chain((0..4).filter(|&s| !ligado(s))).take(3).collect();
    let mut fx = Vec::new();
    for (l, &s) in ordem.iter().enumerate() {
        let slot = &bl[1 + n * s..1 + n * (s + 1)];
        // banco 4 = Sample Library
        let hash = if slot[0].n(71, 3) == 4 { slot[0].n(387, 32) } else { 0 };
        p.synth[l] = (ligado(s), hash);
        let nivel = 52 + 47 * s;
        p.levels[2 + l] = com.n7(nivel);
        p.synth_kv[l] = wave2_synth(slot, com, nivel);
        fx.push(wave2_efeitos(slot));
    }
    p.syn_on = true;
    let on: Vec<bool> = p.synth.iter().map(|x| x.0).collect();
    cadeias("Synth", &fx, &on, &mut p.fx);
}

fn wave2_synth(slot: &[Bloco], com: Bloco, nivel: usize) -> Valores {
    let (c, arp, lfo, flt, amp) = (slot[0], slot[1], slot[2], slot[3], slot[4]);
    let mut v: Valores = Vec::new();
    // oscilador: só as ondas do primeiro banco têm nome conhecido (seno, triângulo, serra,
    // quadrada e pulsos); as dos outros bancos saem como serra
    let onda = c.n(74, 16);
    let w = match (c.n(71, 3), onda) {
        (0, 0) => 4.0,
        (0, 1) => 3.0,
        (0, 3..=5) => 2.0,
        _ => 0.0,
    };
    v.push(("OscMode", 0.0));
    v.push(("Waveform", w));
    v.push(("OscCtrl", c.n7(90)));
    v.push(("Pitch", semitons(12 * c.sinal(0, 4) + c.sinal(184, 7))));
    v.push(("FineTune", c.sinal(137, 7).clamp(-50, 50) as f32));
    vozes(c.n(19, 2), c.n7(24), &mut v);
    v.push(("FilterOn", f32::from(u8::from(flt.liga(352)))));
    let lp_hp = flt.n(1, 3) == 3;
    filtro(flt.n(1, 3), flt.n(8, 7), flt.n(55, 7), &mut v);
    v.push(("FilterEnv", flt.n7(112)));
    v.push(("FEnvOn", 1.0));
    v.push(("FEnvInvertOn", f32::from(u8::from(flt.liga(348)))));
    let seg = |raw: u32, teto: f32| (curve(&DECAY_MS, raw) / 1000.0).min(teto);
    v.push(("FEnvAttack", (curve(&ATTACK_MS, flt.n(159, 7)) / 1000.0).min(10.0)));
    v.push(("FEnvDecay", seg(flt.n(206, 7), 45.0)));
    v.push(("FEnvSustain", flt.n7(253)));
    v.push(("FEnvRelease", seg(flt.n(300, 7), 10.0)));
    v.push(ataque(amp.n(1, 7)));
    v.push(("Decay", seg(amp.n(51, 7), 45.0)));
    v.push(("Sustain", amp.n7(98)));
    v.push(("Release", seg(amp.n(145, 7), 10.0)));
    // LFO: destino e formas na ordem do Stage 4
    v.push(("LfoDest", [3.0, 2.0, 1.0, 0.0][lfo.n(0, 2) as usize]));
    v.push(("LfoShape", [0.0, 4.0, 1.0, 2.0, 3.0][(lfo.n(6, 3) as usize).min(4)]));
    v.push(("LfoRate", curve(&LFO_HZ, lfo.n(14, 7)).clamp(0.05, 20.0)));
    v.push(("LfoAmount", lfo.n7(61)));
    // arpejo: o básico (sem o desenho de passos do Gate)
    let dir = arp.n(62, 2) as f32;
    v.push(("ArpMode", match (arp.liga(0), arp.n(4, 2)) {
        (false, _) => 0.0,
        (_, 1) => 5.0,
        (_, 2) => 6.0,
        _ => 1.0 + dir,
    }));
    if arp.liga(0) {
        v.push(("ArpPolyDir", dir));
        v.push(("ArpZigzag", arp.n(67, 1) as f32));
        v.push(("ArpRange", 1.0 + (arp.n7(15) * 3.0).round()));
        v.push(("ArpSyncMode", 0.0));
        v.push(("ArpRate", 30.0 + arp.n(71, 7) as f32 * 270.0 / 127.0));
    }
    // MORPH: depois do valor (7 bits) vêm o do Impulse e o da roda, do pedal e do aftertouch, de 8
    // bits, com 127 + deslocamento (127 = sem morph)
    for (pre, at) in [("Wheel", 15), ("Pedal", 23), ("At", 31)] {
        let desloc = |b: Bloco, campo: usize| {
            let val = b.n(campo, 7) as i32;
            (val, (val + b.n(campo + at, 8) as i32 - 127).clamp(0, 127) - val)
        };
        let lin = |b: Bloco, campo: usize| desloc(b, campo).1 as f32 / 127.0;
        let (cv, cd) = desloc(flt, 8);
        let oitavas = if cd == 0 { 0.0 } else { (curve(&CUTOFF_HZ, (cv + cd) as u32) / curve(&CUTOFF_HZ, cv as u32)).log2() };
        v.push((morph_name(pre, "Cutoff"), (oitavas / 5.0).clamp(-1.0, 1.0)));
        v.push((morph_name(pre, "Res"), if lp_hp { 0.0 } else { lin(flt, 55) }));
        v.push((morph_name(pre, "Ctrl"), lin(c, 90)));
        v.push((morph_name(pre, "FEnv"), lin(flt, 112)));
        v.push((morph_name(pre, "Lfo"), lin(lfo, 61)));
        v.push((morph_name(pre, "Vol"), lin(com, nivel)));
    }
    v
}

fn wave2_efeitos(slot: &[Bloco]) -> Efeitos {
    let (fx, eq, dl, rv) = (slot[5], slot[6], slot[7], slot[8]);
    let mut e = Efeitos::default();
    if fx.liga(103) {
        // Tremolo, Ring Mod (MOD 1 do KV); Phaser, Chorus, Ensemble, Vibe (MOD 2). O sétimo tipo
        // não tem nome conhecido e fica de fora
        let (r, a) = (fx.n7(9), fx.n7(56));
        match fx.n(2, 3) {
            0 => e.mod1 = Some((0.0, r, a)),
            1 => e.mod1 = Some((2.0, r, a)),
            t @ 2..=5 => e.mod2 = Some(([2.0, 0.0, 5.0, 3.0][t as usize - 2], r, a)),
            _ => {}
        }
    }
    if eq.liga(77) {
        let freq = (eq.sinal(16, 7) as f32 + 60.0) / 120.0;
        e.eq = Some((db(eq.sinal(2, 7)), db(eq.sinal(23, 7)), db(eq.sinal(9, 7)), freq.clamp(0.0, 1.0)));
        if eq.n(30, 7) > 0 {
            e.amp = Some((0.0, eq.n7(30)));
        }
    }
    if dl.liga(204) {
        e.delay = Some((dl.n7(2), dl.n7(91), dl.n7(149), dl.liga(141)));
    }
    if rv.liga(63) {
        e.reverb = Some((REVERB5[(rv.n(1, 3) as usize).min(4)], cor_reverb(rv.n(8, 2), false), rv.n7(16)));
    }
    e
}

// ------------------------------------------------------------------ conferência

/// Compara os timbres que cada programa de um pacote pede (pelo número gravado) com a lista do
/// `meta.xml` do mesmo pacote. Para o `kv-nord-info`: diz se as posições lidas estão certas num
/// arquivo de verdade.
pub fn conferir_pacote(path: &Path) -> Result<String, String> {
    use crate::nordlib::{parse_program, read_entry, zip_entries};
    let entradas = zip_entries(path)?;
    let meta = entradas.iter().find(|e| e.name.eq_ignore_ascii_case("meta.xml")).map(|e| read_entry(path, e, Some(4 << 20))).transpose()?.unwrap_or_default();
    let deps = bundle_deps(&String::from_utf8_lossy(&meta));
    let (mut lidos, mut achados, mut pedidos) = (0, 0, 0);
    let mut s = String::new();
    for (nome, lista) in &deps {
        let Some(e) = entradas.iter().find(|e| e.name.eq_ignore_ascii_case(nome)) else { continue };
        if !e.name.to_lowercase().ends_with('p') {
            continue;
        }
        let b = read_entry(path, e, Some(2048))?;
        let Some(p) = parse_program(&b) else {
            s += &format!("  NAO LIDO: {nome} ({} bytes)\n", b.len());
            continue;
        };
        lidos += 1;
        let camadas = p.piano.iter().map(|x| ("piano", x.0, x.2)).chain(p.synth.iter().map(|x| ("amostra", x.0, x.1)));
        let mut linha = String::new();
        for (tipo, on, h) in camadas.filter(|c| c.2 != 0) {
            let dep = lista.iter().find(|d| name_hash(&stem_of(d)) == h);
            // camada desligada pode apontar para um timbre que o pacote não lista
            if on || dep.is_some() {
                pedidos += 1;
                achados += usize::from(dep.is_some());
            }
            linha += &format!(" | {tipo} {} {}", if on { "ligado" } else { "desligado" }, dep.map_or(format!("{h:08x} NAO ACHADO"), |d| stem_of(d)));
        }
        s += &format!("  {}{linha}{}\n", stem_of(nome), fontes_piano5(&b));
    }
    Ok(format!("PROGRAMAS: {lidos} de {} lidos, {achados} de {pedidos} timbres iguais aos do meta.xml\n{s}", deps.len()))
}

/// No Piano 5, as seções ligadas e a fonte de cada efeito ligado (a ordem das fontes é provável).
fn fontes_piano5(b: &[u8]) -> String {
    match separar(b) {
        Some((Modelo::Piano5, bl)) => {
            let (com, fx) = (bl[0], bl[1]);
            let f: Vec<String> = [("mod1", 0), ("mod2", 15), ("delay", 30), ("eq", 58), ("amp", 104)]
                .iter()
                .filter(|x| fx.liga(x.1))
                .map(|x| format!("{}={}", x.0, fx.n(x.1 + 1, 3)))
                .collect();
            format!(" | camadas piano {} synth {}, fontes: {}", com.n(2, 2), com.n(4, 2), f.join(" "))
        }
        _ => String::new(),
    }
}

#[cfg(test)]
#[path = "nordoutros_testes.rs"]
pub(crate) mod tests;
