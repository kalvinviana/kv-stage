//! Pianos elétricos de cordas Yamaha CP-70 e CP-80, recriados a partir de gravações reais.
//!
//! O CP é um piano de cauda em miniatura: o martelo bate num par de cordas e um captador
//! piezoelétrico embaixo do cavalete lê a força delas, sem tampo harmônico. Para soar como o
//! instrumento (e não "sintético"), o modelo não inventa o timbre: ele toca o que foi medido em
//! gravações de um CP-80 de verdade (Greg Sullivan, CC-BY 3.0; ver `cp_analise.py`):
//!
//! - cada parcial de cada nota/força gravada virou de 1 a 4 componentes (frequência, amplitude,
//!   fase e decaimento próprios). Juntos eles refazem o batimento das duas cordas, o decaimento
//!   em dois tempos e a cor do piezo exatamente como estão na gravação;
//! - os primeiros ~90 ms que os parciais não explicam (batida do martelo, mecânica, transiente
//!   do piezo) são tocados como gravados, por cima dos parciais;
//! - entre as notas gravadas (a cada 2–5 semitons) usa a mais próxima transposta; entre as
//!   forças, a camada mais próxima com o brilho e o volume ajustados de forma contínua.
//!
//! Por ser um modelo (e não um tocador de amostras) os ajustes do EDITAR mexem na física:
//! sustentação, batimento entre as cordas, abafador, dureza do martelo, ataque, captador.
//! O CP-70 sai do mesmo material com as diferenças do instrumento menor: cordas mais curtas
//! (mais inarmônico, menos fundamental no grave), cauda um pouco mais curta e o médio mais nasal.
//!
//! Créditos das gravações: Yamaha CP80 Electric Grand Piano, Greg Sullivan (sullivang.net),
//! mapeado por kinwie (github.com/sfzinstruments/GregSullivan.E-Pianos), CC-BY 3.0.
//!
//! Com o REALISMO o mesmo motor toca também o Rhodes (jRhodes3d, Jeff Learman, CC-BY 4.0) e o
//! Wurlitzer (EP200, Greg Sullivan, CC-BY 3.0), medidos do mesmo jeito (`ep_analise.py`).

use crate::piano::Biquad;
use std::f32::consts::TAU;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CpModel {
    Cp70,
    Cp80,
    /// Rhodes Mark I Stage de 1977 (jRhodes3d, Jeff Learman, CC-BY 4.0; ver `ep_analise.py`)
    Rhodes,
    /// a mesma haste pelo pré do Suitcase: graves e agudos cheios, satura antes
    Suitcase,
    /// Wurlitzer EP200 (Greg Sullivan, CC-BY 3.0)
    Wurli,
    /// Hohner Pianet T (Greg Sullivan, CC-BY 3.0): palheta puxada por uma almofada de silicone,
    /// captador magnético; a almofada volta e cala a palheta ao soltar a tecla
    Pianet,
    /// Piano de cauda (Salamander Grand V3, Yamaha C5, Alexander Holm, CC-BY 3.0; ver
    /// `piano_analise.py`): ataque gravado e parciais medidos; afinação esticada, abafadores,
    /// sostenuto, una corda e abertura estéreo calculados
    Cauda,
    /// Piano de armário calculado a partir das mesmas medidas: cordas mais curtas (mais
    /// inarmônico, afinação mais esticada, menos fundamental no grave), tampo menor (cauda mais
    /// curta), mais batimento entre as cordas, abafadores mais lentos e o médio "de caixa"
    Armario,
}

impl CpModel {
    /// Banco de medidas que o modelo toca.
    fn banco(self) -> usize {
        match self {
            CpModel::Cp70 | CpModel::Cp80 => 0,
            CpModel::Rhodes | CpModel::Suitcase => 1,
            CpModel::Wurli => 2,
            CpModel::Pianet => 3,
            CpModel::Cauda | CpModel::Armario => 4,
        }
    }

    /// Piano acústico: estéreo, sostenuto, una corda e afinação esticada.
    fn acustico(self) -> bool {
        matches!(self, CpModel::Cauda | CpModel::Armario)
    }
}

static DATA: [&[u8]; 5] = [
    include_bytes!("cp80_data.bin"),
    include_bytes!("rhodes_data.bin"),
    include_bytes!("wurli_data.bin"),
    include_bytes!("pianet_data.bin"),
    include_bytes!("cauda_data.bin"),
];
const DATA_SR: f32 = 48_000.0;
/// componentes por voz (o grave gravado tem até ~85)
const MAXC: usize = 96;
const MAX_VOICES: usize = 48;
/// centro de cada camada de força (PP, MP, F, FF) na escala de velocity do SFZ original
const LAYER_VEL: [&[f32]; 5] = [&[25.0, 66.0, 93.0, 116.0], &[20.0, 50.0, 76.0, 100.0, 120.0], &[20.0, 52.0, 80.0, 112.0], &[48.0, 108.0], &[30.0, 53.0, 84.0, 116.0]];
/// última força de cada camada, como nos mapas SFZ das gravações (no Rhodes, o meio da passagem)
const CORTES: [&[f32]; 5] = [&[49.0, 81.0, 103.0], &[42.0, 72.0, 94.0, 111.0], &[37.0, 65.0, 89.0], &[82.0], &[41.0, 68.0, 100.0]];
/// nível de saída (casado com os outros pianos elétricos modelados)
const TRIM: f32 = 0.28;
/// os bancos do Rhodes e do Wurlitzer vêm com o volume igualado (0,1 de RMS)
const TRIM_EP: f32 = 1.1;
/// O Pianet T medido sai ~5 dB acima dos outros elétricos (palheta curta, quase sem ataque):
/// fica perto do Suitcase.
const TRIM_PIANET: f32 = 0.6;
/// Piano acústico medido (volume igualado como no Rhodes): uns 2 dB acima do CP-80, como um
/// piano de cauda ao lado de um elétrico.
const TRIM_ACUSTICO: f32 = 0.6;
/// primeira tecla sem abafador no piano de cauda e no de armário: o Fá 6, como no CP
pub const ACUSTICO_LIVRE_DE: u8 = 89;

/// Afinação esticada (cents) de um piano de cauda, como a do Yamaha C5 medido: o grave cai até
/// ~20 cents no Lá 0 e o agudo sobe ~2,5 vezes por oitava a partir do Dó 4 (≈ +37 no Dó 8). O
/// armário, mais inarmônico, estica 40% a mais.
pub fn esticada(key: f32, armario: bool) -> f32 {
    let c = if key < 57.0 {
        -20.0 * ((57.0 - key) / 36.0).powf(1.6)
    } else if key > 60.0 {
        2.4 * 2.5f32.powf((key - 72.0) / 12.0) - 0.96
    } else {
        0.0
    };
    if armario {
        c * 1.4
    } else {
        c
    }
}

#[derive(Clone, Copy)]
struct Comp {
    ratio: f32,
    amp: f32,
    t60: f32,
    phase: f32,
    n: f32,
    /// centro (média ponderada) dos componentes do mesmo parcial: referência do BATIMENTO
    center: f32,
}

struct Entry {
    key: u8,
    layer: u8,
    gain: f32,
    b: f32,
    comps: Vec<Comp>,
    res: Vec<f32>,
}

struct Bank {
    entries: Vec<Entry>,
    keys: Vec<u8>,
}

fn bank(i: usize) -> &'static Bank {
    static B: [OnceLock<Bank>; 5] = [const { OnceLock::new() }; 5];
    B[i].get_or_init(|| parse(DATA[i]))
}

fn parse(d: &[u8]) -> Bank {
    let mut p = 0usize;
    let mut rd = |n: usize| {
        let s = &d[p..p + n];
        p += n;
        s
    };
    let f32le = |s: &[u8]| f32::from_le_bytes([s[0], s[1], s[2], s[3]]);
    let u32le = |s: &[u8]| u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
    let u16le = |s: &[u8]| u16::from_le_bytes([s[0], s[1]]);
    assert_eq!(rd(4), b"KVCP");
    let ver = u32le(rd(4));
    assert_eq!(ver, 3, "cp80_data.bin: versão");
    let count = u32le(rd(4)) as usize;
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let key = rd(1)[0];
        let layer = rd(1)[0];
        let vdb = f32le(rd(4));
        let f0 = f32le(rd(4));
        let b = f32le(rd(4));
        let nc = u16le(rd(2)) as usize;
        let nr = u16le(rd(2)) as usize;
        let scale = f32le(rd(4));
        let mut comps = Vec::with_capacity(nc);
        for _ in 0..nc {
            let c = rd(20);
            comps.push(Comp {
                ratio: f32le(&c[0..4]),
                amp: f32le(&c[4..8]),
                t60: f32le(&c[8..12]),
                phase: f32le(&c[12..16]),
                n: f32le(&c[16..20]),
                center: 0.0,
            });
        }
        // centro de cada parcial (para escalar o batimento sem mudar a afinação)
        for i in 0..comps.len() {
            let n = comps[i].n;
            let (mut s, mut w) = (0f32, 0f32);
            for c in comps.iter().filter(|c| c.n == n) {
                s += c.ratio * c.amp;
                w += c.amp;
            }
            comps[i].center = if w > 0.0 { s / w } else { comps[i].ratio };
        }
        comps.truncate(MAXC);
        let raw = rd(nr * 2);
        let res = raw.chunks(2).map(|c| f32::from(i16::from_le_bytes([c[0], c[1]])) * scale).collect();
        let _ = f0;
        entries.push(Entry { key, layer, gain: 10f32.powf(vdb / 20.0), b, comps, res });
    }
    let mut keys: Vec<u8> = entries.iter().map(|e| e.key).collect();
    keys.sort_unstable();
    keys.dedup();
    Bank { entries, keys }
}

#[derive(Clone)]
struct Voice {
    active: bool,
    key: u8,
    held: bool,
    sustained: bool,
    nc: usize,
    a1: [f32; MAXC],
    a2: [f32; MAXC],
    y1: [f32; MAXC],
    y2: [f32; MAXC],
    /// amostras até cada componente cair abaixo de 1e-6, quando para de ser calculado. Conta
    /// amostra a amostra: a corda para na mesma amostra com qualquer tamanho de bloco.
    life: [u32; MAXC],
    freq: [f32; MAXC],
    t60: [f32; MAXC],
    /// ataque gravado: qual entrada, posição e passo de leitura, ganho
    banco: usize,
    res_entry: usize,
    res_pos: f32,
    res_step: f32,
    res_gain: f32,
    noise: f32,
    noise_mul: f32,
    /// sorteio do ruído desta nota (cada nota tem o seu: o som não depende do tamanho do bloco)
    rng: u32,
    age: u64,
    /// piano acústico: posição no estéreo (-1 grave à esquerda .. 1) e presa pelo sostenuto
    pan: f32,
    sost: bool,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            key: 0,
            held: false,
            sustained: false,
            nc: 0,
            a1: [0.0; MAXC],
            a2: [0.0; MAXC],
            y1: [0.0; MAXC],
            y2: [0.0; MAXC],
            life: [0; MAXC],
            freq: [0.0; MAXC],
            t60: [0.0; MAXC],
            banco: 0,
            res_entry: 0,
            res_pos: 0.0,
            res_step: 1.0,
            res_gain: 0.0,
            noise: 0.0,
            noise_mul: 0.0,
            rng: 1,
            age: 0,
            pan: 0.0,
            sost: false,
        }
    }
}

fn noise(rng: &mut u32) -> f32 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 17;
    *rng ^= *rng << 5;
    (*rng as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// Variações fixas de cada tecla (o instrumento real não é perfeito): número pseudoaleatório.
/// `qual` separa os sorteios da mesma tecla.
fn key_rand(key: u8, qual: u32) -> f32 {
    let mut x = u32::from(key).wrapping_mul(2_246_822_519) ^ qual.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

pub struct KvCp {
    sr: f32,
    pub model: CpModel,
    voices: Vec<Voice>,
    pedal: bool,
    rng: u32,
    clock: u64,
    /// EDITAR (0,5 = como gravado)
    /// dureza do martelo: brilho dos parciais
    pub hardness: f32,
    /// saturação do pré do piezo
    pub bark: f32,
    /// presença do captador
    pub pickup: f32,
    /// batida do martelo (o ataque gravado)
    pub bell: f32,
    pub sustain: f32,
    /// batimento entre as duas cordas de cada nota (0,5 = como gravado)
    pub beat: f32,
    pub damper: f32,
    pub noise_level: f32,
    pub variation: f32,
    /// REALISMO: cada batida sai um pouco diferente e o abafador faz barulho (0 = como antes)
    pub realismo: f32,
    pre: [Biquad; 3],
    pre_on: bool,
    eq: [Biquad; 2],
    eq_on: bool,
    dc: [f32; 2],
    /// piano acústico: o canal direito (o esquerdo usa `dc`)
    dc_r: [f32; 2],
    /// pedais do meio e da esquerda (só no piano acústico)
    sostenuto: bool,
    una_corda: bool,
}

/// primeira tecla sem abafador no CP-70/80 (Fá 6), como num piano de cauda
pub const CP_LIVRE_DE: u8 = 89;

impl KvCp {
    pub fn new(sample_rate: f32) -> Self {
        for i in 0..DATA.len() {
            bank(i);
        }
        let mut c = Self {
            sr: sample_rate,
            model: CpModel::Cp80,
            voices: vec![Voice::default(); MAX_VOICES],
            pedal: false,
            rng: 0xC970_0080,
            clock: 0,
            hardness: 0.5,
            bark: 0.5,
            pickup: 0.5,
            bell: 0.5,
            sustain: 0.5,
            beat: 0.5,
            damper: 0.5,
            noise_level: 0.5,
            variation: 0.5,
            realismo: 0.0,
            pre: [Biquad::flat(); 3],
            pre_on: false,
            eq: [Biquad::flat(); 2],
            eq_on: false,
            dc: [0.0; 2],
            dc_r: [0.0; 2],
            sostenuto: false,
            una_corda: false,
        };
        c.set_model(CpModel::Cp80);
        c
    }

    pub fn set_model(&mut self, m: CpModel) {
        self.model = m;
        if !m.acustico() {
            // os pedais do meio e da esquerda só existem no piano acústico
            self.sostenuto = false;
            self.una_corda = false;
            for v in self.voices.iter_mut() {
                v.sost = false;
            }
        }
        self.update_pre();
    }

    /// Recalcula o pré (chamar quando o modelo ou o CAPTADOR mudam). O CP-80 com o CAPTADOR no
    /// meio é a gravação pura; o CP-70 ganha o médio nasal e perde um pouco de presença.
    pub fn update_pre(&mut self) {
        let sr = self.sr;
        let p = (self.pickup - 0.5) * 2.0; // -1..1
        let (nasal_db, pres_db) = match self.model {
            CpModel::Cp70 => (3.5, -1.5),
            CpModel::Cp80 | CpModel::Rhodes | CpModel::Suitcase | CpModel::Wurli | CpModel::Pianet | CpModel::Cauda => (0.0, 0.0),
            // armário: a caixa fechada realça o médio e o tampo menor tem menos grave
            CpModel::Armario => (2.5, -1.0),
        };
        self.pre = [
            Biquad::peak(sr, 1100.0, nasal_db + 1.5 * p, 0.9),
            Biquad::peak(sr, 3000.0, pres_db + 4.0 * p, 1.0),
            Biquad::shelf(sr, 140.0, -3.0 * p, false),
        ];
        if self.model == CpModel::Armario {
            self.pre[0] = Biquad::peak(sr, 800.0, nasal_db + 1.5 * p, 0.8);
            self.pre[2] = Biquad::shelf(sr, 140.0, -2.0 - 3.0 * p, false);
        }
        self.pre_on = nasal_db != 0.0 || pres_db != 0.0 || p.abs() > 1e-3;
        if self.model == CpModel::Suitcase {
            // pré Peterson: grave e topo realçados
            self.pre[2] = Biquad::shelf(sr, 180.0, 3.0 - 3.0 * p, false);
            self.pre[1] = Biquad::shelf(sr, 2500.0, 6.0 + 4.0 * p, true);
            self.pre_on = true;
        }
    }

    /// Graves (200 Hz) e agudos (3 kHz) em dB.
    pub fn set_eq(&mut self, bass: f32, treble: f32) {
        self.eq = [Biquad::shelf(self.sr, 200.0, bass, false), Biquad::shelf(self.sr, 3000.0, treble, true)];
        self.eq_on = bass.abs() > 0.05 || treble.abs() > 0.05;
    }

    /// Semente do ruído de uma nota nova: anda uma vez por nota, na ordem das notas.
    fn seed(&mut self) -> u32 {
        noise(&mut self.rng);
        self.rng
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// REALISMO: primeiro a força, depois a gravação mais perto da tecla dentro dessa força. As
    /// forças foram gravadas em teclas diferentes: escolher a tecla antes (`pick`) fazia teclas
    /// tocadas forte saírem com a gravação fraca.
    fn pick_forca(banco: usize, key: u8, vel: f32) -> (usize, f32) {
        let b = bank(banco);
        let camada = CORTES[banco].iter().filter(|c| vel > **c).count() as i32;
        let dist = |e: &Entry| (i32::from(e.key) - i32::from(key)).abs();
        // sem gravação dessa força por perto, vale a força vizinha
        let i = (0..b.entries.len())
            .min_by_key(|&i| {
                let e = &b.entries[i];
                let dl = (i32::from(e.layer) - camada).abs();
                (dl * 7 + dist(e), std::cmp::Reverse(e.key))
            })
            .unwrap_or(0);
        (i, vel - LAYER_VEL[banco][b.entries[i].layer as usize])
    }

    /// A gravação mais próxima da tecla e da força: (entrada, distância da camada em velocity).
    fn pick(banco: usize, key: u8, vel: f32) -> (usize, f32) {
        let b = bank(banco);
        // empate: a de cima (como o mapa do SFZ original)
        let src = *b.keys.iter().min_by_key(|&&s| ((i32::from(s) - i32::from(key)).abs(), std::cmp::Reverse(s))).unwrap_or(&60);
        let mut best = (0usize, f32::MAX, 0f32);
        for (i, e) in b.entries.iter().enumerate().filter(|(_, e)| e.key == src) {
            let d = vel - LAYER_VEL[banco][e.layer as usize];
            if d.abs() < best.1 {
                best = (i, d.abs(), d);
            }
        }
        (best.0, best.2)
    }

    fn set_res(a1: &mut f32, a2: &mut f32, f: f32, t60: f32, sr: f32) {
        let w = TAU * f / sr;
        let r = (-6.907_755 / (t60.max(0.002) * sr)).exp();
        *a1 = 2.0 * r * w.cos();
        *a2 = -r * r;
    }

    /// Amostras até a amplitude `a` cair abaixo de 1e-6 com o raio r = √(−a2).
    fn life_of(a: f32, a2: f32) -> u32 {
        let lr = -(-a2).sqrt().ln();
        if a <= 1e-6 || lr <= 0.0 {
            return 0;
        }
        ((a / 1e-6).ln() / lr).ceil().min(u32::MAX as f32) as u32
    }

    /// Troca o raio do componente j mantendo a amplitude e a fase atuais, e refaz a vida dele.
    fn set_radius(v: &mut Voice, j: usize, a1: f32, a2: f32) {
        // y[n-2] = A·r^-1·cos(θ - w): só muda o raio
        let r_old = (-v.a2[j]).sqrt().max(1e-9);
        let r_new = (-a2).sqrt();
        v.y2[j] *= r_old / r_new;
        // o que faltava cair no raio velho, agora no novo: r_old^vida = r_new^vida_nova
        let (lo, ln) = (-r_old.ln(), -r_new.ln());
        if ln > 0.0 {
            v.life[j] = (v.life[j] as f32 * lo / ln).ceil().min(u32::MAX as f32) as u32;
        }
        v.a1[j] = a1;
        v.a2[j] = a2;
    }

    /// Para depressa a voz (nova batida na mesma tecla ou falta de vozes).
    fn choke(&mut self, i: usize, t: f32) {
        let sr = self.sr;
        let v = &mut self.voices[i];
        for j in 0..v.nc {
            if v.life[j] > 0 && v.t60[j] > t {
                v.t60[j] = t;
                let (mut a1, mut a2) = (0.0, 0.0);
                Self::set_res(&mut a1, &mut a2, v.freq[j], t, sr);
                Self::set_radius(v, j, a1, a2);
            }
        }
        v.held = false;
        v.sustained = false;
        v.key = 255;
        v.res_gain = 0.0;
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(key);
        }
        let sr = self.sr;
        let k = key.clamp(21, 108);
        let kf = f32::from(k);
        let vel = f32::from(velocity.clamp(1, 127));
        let var = 2.0 * self.variation;
        let cp70 = self.model == CpModel::Cp70;
        let ac = self.model.acustico();
        let arm = self.model == CpModel::Armario;
        // una corda: no de cauda o martelo pega uma corda a menos (mais macio e escuro, menos
        // batimento); no armário os martelos chegam perto das cordas (meia batida)
        let uc = ac && self.una_corda;
        // batida nova na mesma tecla: a anterior some depressa (o martelo para as cordas)
        // tecla tocada de novo com o abafador preso pelo sostenuto: continua presa
        let preso = self.sostenuto && self.voices.iter().any(|v| v.active && v.key == k && v.sost);
        for i in 0..self.voices.len() {
            if self.voices[i].active && self.voices[i].key == k {
                self.choke(i, 0.08);
            }
        }
        let idx = match self.voices.iter().position(|v| !v.active) {
            Some(i) => i,
            None => {
                // sem voz livre: a mais antiga que não está presa pela tecla, senão a mais antiga
                let i = self
                    .voices
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, v)| (v.held, v.age))
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                self.voices[i].active = false;
                i
            }
        };
        let banco = self.model.banco();
        let (ei, dvel) = if self.realismo > 0.0 { Self::pick_forca(banco, k, vel) } else { Self::pick(banco, k, vel) };
        let b = bank(banco);
        let e = &b.entries[ei];
        let f_target = 440.0 * 2f32.powf((kf - 69.0) / 12.0) * (1.0 + 0.0005 * var * key_rand(k, 1));
        let f_target = if ac { f_target * 2f32.powf(esticada(kf, arm) / 1200.0) } else { f_target };
        // força: volume contínuo; entre as camadas o brilho também anda (o feltro endurece)
        let level = if banco == 0 {
            (vel / 127.0).powf(2.0) * e.gain * TRIM
        } else {
            (vel / 127.0).powf(1.7) * e.gain * TRIM_EP * match banco {
                3 => TRIM_PIANET,
                4 => TRIM_ACUSTICO,
                _ => 1.0,
            }
        };
        let tilt = (dvel / 30.0) * 0.15 + (self.hardness - 0.5) * 1.4;
        let (level, tilt) = if uc { if arm { (level * 0.8, tilt - 0.12) } else { (level * 0.7, tilt - 0.25) } } else { (level, tilt) };
        // armário: tampo menor, a cauda acaba antes
        let sus = 2.5f32.powf((self.sustain - 0.5) * 2.0) * if cp70 { 0.8 } else if arm { 0.7 } else { 1.0 };
        let (level, tilt) = if self.realismo > 0.0 && banco == 0 { (level * (vel / 127.0).powf(-0.4), tilt + 0.1) } else { (level, tilt) };
        let beat = 2.0 * self.beat * if arm { 1.35 } else { 1.0 } * if uc && !arm { 0.7 } else { 1.0 };
        // CP-70: cordas mais curtas, mais duras
        let b70 = if cp70 { e.b * 0.8 } else { 0.0 };
        // armário: cordas bem mais curtas no grave (bordões), um pouco no agudo
        let b_arm = if arm { e.b * (1.5 - 1.1 * (kf - 21.0) / 87.0) } else { 0.0 };
        let nyq = sr * 0.45;
        self.clock += 1;
        let seed = self.seed();
        let real = self.realismo;
        // o martelo nunca bate duas vezes igual: dureza e volume de cada batida, e o ponto da corda
        let mut dado = seed;
        let tilt = tilt + if real > 0.0 { 0.09 * real * noise(&mut dado) } else { 0.0 };
        let level = if real > 0.0 { level * 10f32.powf(0.6 * real * noise(&mut dado) / 20.0) * 10f32.powf(0.9 * real * key_rand(k, 5) / 20.0) } else { level };
        let v = &mut self.voices[idx];
        *v = Voice::default();
        v.rng = seed;
        v.active = true;
        v.key = k;
        v.held = true;
        v.sost = preso;
        v.age = self.clock;
        if ac {
            // o grave à esquerda de quem toca, como os microfones em cima das cordas
            v.pan = ((kf - 64.5) / 43.5) * if arm { 0.25 } else { 0.5 };
        }
        let mut nc = 0;
        for c in e.comps.iter() {
            let mut ratio = c.center + (c.ratio - c.center) * beat;
            if cp70 {
                ratio *= ((1.0 + (e.b + b70) * c.n * c.n) / (1.0 + e.b * c.n * c.n)).sqrt();
            }
            if arm {
                ratio *= ((1.0 + (e.b + b_arm) * c.n * c.n) / (1.0 + e.b * c.n * c.n)).sqrt();
            }
            let f = ratio * f_target;
            if f >= nyq {
                continue;
            }
            let mut a = c.amp * level * c.n.powf(tilt);
            if real > 0.0 && c.n > 1.5 {
                a *= 10f32.powf(1.2 * real * noise(&mut dado) / 20.0);
            }
            if cp70 && f < 160.0 {
                // menos fundamental no grave (bordões curtos)
                a *= (f / 160.0).powf(0.8);
            }
            if arm && f < 110.0 {
                a *= (f / 110.0).powf(0.6);
            }
            let t60 = if c.t60 > 0.25 { (c.t60 * sus * if real > 0.0 && banco == 0 { c.n.powf(0.3) } else { 1.0 }).min(40.0) } else { c.t60 };
            let (mut a1, mut a2) = (0.0, 0.0);
            Self::set_res(&mut a1, &mut a2, f, t60, sr);
            // estado inicial de A·r^n·cos(w·n + fase): os valores em n = -1 e n = -2
            let w = TAU * f / sr;
            let r = (-a2).sqrt();
            v.a1[nc] = a1;
            v.a2[nc] = a2;
            v.y1[nc] = a * (c.phase - w).cos() / r;
            v.y2[nc] = a * (c.phase - 2.0 * w).cos() / (r * r);
            v.life[nc] = Self::life_of(a.abs().max(1e-9), a2);
            v.freq[nc] = f;
            v.t60[nc] = t60;
            nc += 1;
        }
        v.nc = nc;
        // ataque gravado, transposto junto com a nota
        v.banco = banco;
        v.res_entry = ei;
        v.res_pos = 0.0;
        v.res_step = f_target / (440.0 * 2f32.powf((f32::from(e.key) - 69.0) / 12.0)) * DATA_SR / sr;
        v.res_gain = level * 2.0 * self.bell * 2f32.powf(tilt * 0.6);
    }

    fn damp(&mut self, i: usize) {
        let sr = self.sr;
        let key = self.voices[i].key;
        if key == 255 {
            return;
        }
        let kf = f32::from(key);
        let t = (kf - 21.0) / 87.0;
        self.voices[i].held = false;
        self.voices[i].sustained = false;
        // o Rhodes abafa todas as teclas; o CP-70/80 tem cordas e, como o piano de cauda, não tem
        // abafador do Fá 6 para cima; a Wurlitzer, só nas cinco de cima (Sol# 6 a Dó 7)
        let livre_de = match self.voices[i].banco {
            0 => CP_LIVRE_DE,
            2 => crate::ep::WURLI_LIVRE_DE,
            4 => ACUSTICO_LIVRE_DE,
            _ => 255,
        };
        if key >= livre_de {
            return;
        }
        // a almofada do Pianet volta direto na palheta: cala mais depressa que um feltro
        // o feltro do armário encosta de lado, por cima das cordas: abafa mais devagar
        let td = (0.30 - 0.20 * t) * 3f32.powf((self.damper - 0.5) * 2.0) * match self.voices[i].banco {
            3 => 0.45,
            4 if self.model == CpModel::Armario => 1.4,
            _ => 1.0,
        };
        let nl = 2.0 * self.noise_level;
        let v = &mut self.voices[i];
        for j in 0..v.nc {
            if v.life[j] > 0 && v.t60[j] > td {
                let (mut a1, mut a2) = (0.0, 0.0);
                Self::set_res(&mut a1, &mut a2, v.freq[j], td, sr);
                Self::set_radius(v, j, a1, a2);
                v.t60[j] = td;
            }
        }
        // feltro encostando
        let soma: f32 = if self.realismo > 0.0 { v.y1[..v.nc].iter().map(|y| y.abs()).sum() } else { 0.0 };
        v.noise = v.noise.max(0.0015 * nl * TRIM * 8.0) + 0.02 * self.realismo * nl * soma.min(0.2);
        v.noise_mul = (-1.0 / (0.01 * sr)).exp();
    }

    pub fn note_off(&mut self, key: u8) {
        let k = key.clamp(21, 108);
        for i in 0..self.voices.len() {
            let v = &mut self.voices[i];
            if v.active && v.key == k && v.held {
                if self.pedal || v.sost {
                    v.held = false;
                    v.sustained = true;
                } else {
                    self.damp(i);
                }
            }
        }
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        match number {
            64 => {
                let down = value >= 64;
                if self.pedal && !down {
                    for i in 0..self.voices.len() {
                        if self.voices[i].active && self.voices[i].sustained && !self.voices[i].sost {
                            self.damp(i);
                        }
                    }
                }
                self.pedal = down;
            }
            // sostenuto: prende só as teclas que estavam abaixadas (ou já presas) na hora
            66 if self.model.acustico() => {
                let down = value >= 64;
                if down && !self.sostenuto {
                    for v in self.voices.iter_mut().filter(|v| v.active && (v.held || v.sustained) && v.key != 255) {
                        v.sost = true;
                    }
                } else if !down && self.sostenuto {
                    for i in 0..self.voices.len() {
                        let v = &mut self.voices[i];
                        if v.sost {
                            v.sost = false;
                            if v.active && v.sustained && !self.pedal {
                                self.damp(i);
                            }
                        }
                    }
                }
                self.sostenuto = down;
            }
            67 if self.model.acustico() => self.una_corda = value >= 64,
            120 | 123 => {
                for i in 0..self.voices.len() {
                    if self.voices[i].active {
                        self.damp(i);
                    }
                }
            }
            _ => {}
        }
    }

    /// Soma o piano em `left`/`right` (mono, como a saída do CP).
    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if !self.voices.iter().any(|v| v.active) && self.dc[1].abs() < 1e-9 {
            return;
        }
        if self.model.acustico() {
            return self.render_add_estereo(left, right);
        }
        let mut done = 0;
        while done < n {
            let m = (n - done).min(256);
            let mut bus = [0f32; 256];
            for v in self.voices.iter_mut().filter(|v| v.active) {
                let mut alive = false;
                for j in 0..v.nc {
                    if v.life[j] == 0 {
                        continue;
                    }
                    alive = true;
                    let (a1, a2) = (v.a1[j], v.a2[j]);
                    let (mut y1, mut y2) = (v.y1[j], v.y2[j]);
                    let k = m.min(v.life[j] as usize);
                    v.life[j] -= k as u32;
                    for o in bus[..k].iter_mut() {
                        let y = a1 * y1 + a2 * y2;
                        y2 = y1;
                        y1 = y;
                        *o += y;
                    }
                    v.y1[j] = y1;
                    v.y2[j] = y2;
                }
                if v.res_gain > 0.0 {
                    let res = &bank(v.banco).entries[v.res_entry].res;
                    let last = res.len() as f32 - 1.0;
                    for o in bus[..m].iter_mut() {
                        if v.res_pos >= last {
                            v.res_gain = 0.0;
                            break;
                        }
                        let i0 = v.res_pos as usize;
                        let fr = v.res_pos - i0 as f32;
                        *o += (res[i0] + (res[i0 + 1] - res[i0]) * fr) * v.res_gain;
                        v.res_pos += v.res_step;
                    }
                    alive = true;
                }
                if v.noise > 1e-7 {
                    alive = true;
                    // amostra a amostra: o ruído acaba na mesma amostra com qualquer bloco
                    for o in bus[..m].iter_mut() {
                        if v.noise <= 1e-7 {
                            break;
                        }
                        *o += noise(&mut v.rng) * v.noise;
                        v.noise *= v.noise_mul;
                    }
                }
                if !alive {
                    v.active = false;
                }
            }
            // pré do piezo (cor do CP-70 / CAPTADOR), rosnado (saturação leve) e EQ
            let base = if self.model == CpModel::Suitcase { 0.15 } else { 0.0 };
            let drive_amt = ((self.bark - 0.5) * 2.0).max(0.0) + base;
            let drive = 1.0 + 4.0 * drive_amt;
            let bias = 0.15 * drive_amt;
            let b0 = bias.tanh();
            let k_dc = 1.0 - TAU * 15.0 / self.sr;
            for i in 0..m {
                let mut x = bus[i];
                if self.pre_on {
                    for f in self.pre.iter_mut() {
                        x = f.run(0, x);
                    }
                }
                if drive_amt > 1e-3 {
                    x = ((x * drive + bias).tanh() - b0) / drive * (1.0 + 0.5 * drive_amt);
                }
                let y = x - self.dc[0] + k_dc * self.dc[1];
                self.dc = [x, if y.abs() < 1e-20 { 0.0 } else { y }];
                let mut o = y;
                if self.eq_on {
                    for f in self.eq.iter_mut() {
                        o = f.run(0, o);
                    }
                }
                left[done + i] += o;
                right[done + i] += o;
            }
            done += m;
        }
    }

    /// Uma voz somada em `bus` (mono): cordas, ataque gravado e ruído do abafador. Devolve se
    /// ainda soa.
    fn voz(v: &mut Voice, bus: &mut [f32]) -> bool {
        let m = bus.len();
        let mut alive = false;
        for j in 0..v.nc {
            if v.life[j] == 0 {
                continue;
            }
            alive = true;
            let (a1, a2) = (v.a1[j], v.a2[j]);
            let (mut y1, mut y2) = (v.y1[j], v.y2[j]);
            let k = m.min(v.life[j] as usize);
            v.life[j] -= k as u32;
            for o in bus[..k].iter_mut() {
                let y = a1 * y1 + a2 * y2;
                y2 = y1;
                y1 = y;
                *o += y;
            }
            v.y1[j] = y1;
            v.y2[j] = y2;
        }
        if v.res_gain > 0.0 {
            let res = &bank(v.banco).entries[v.res_entry].res;
            let last = res.len() as f32 - 1.0;
            for o in bus[..m].iter_mut() {
                if v.res_pos >= last {
                    v.res_gain = 0.0;
                    break;
                }
                let i0 = v.res_pos as usize;
                let fr = v.res_pos - i0 as f32;
                *o += (res[i0] + (res[i0 + 1] - res[i0]) * fr) * v.res_gain;
                v.res_pos += v.res_step;
            }
            alive = true;
        }
        if v.noise > 1e-7 {
            alive = true;
            for o in bus[..m].iter_mut() {
                if v.noise <= 1e-7 {
                    break;
                }
                *o += noise(&mut v.rng) * v.noise;
                v.noise *= v.noise_mul;
            }
        }
        alive
    }

    /// Piano acústico: cada nota no seu lugar do estéreo (grave à esquerda), com o pré
    /// (CAPTADOR = microfone mais perto ou longe) e o EQ nos dois canais. Sem a saturação do
    /// piezo: um piano acústico não tem pré para saturar.
    fn render_add_estereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if !self.voices.iter().any(|v| v.active) && self.dc[1].abs() < 1e-9 && self.dc_r[1].abs() < 1e-9 {
            return;
        }
        let k_dc = 1.0 - TAU * 15.0 / self.sr;
        let mut done = 0;
        while done < n {
            let m = (n - done).min(256);
            let (mut bl, mut br) = ([0f32; 256], [0f32; 256]);
            for v in self.voices.iter_mut().filter(|v| v.active) {
                let mut vb = [0f32; 256];
                if !Self::voz(v, &mut vb[..m]) {
                    v.active = false;
                }
                let (gl, gr) = (1.0 - v.pan, 1.0 + v.pan);
                for i in 0..m {
                    bl[i] += vb[i] * gl;
                    br[i] += vb[i] * gr;
                }
            }
            for i in 0..m {
                let (mut x, mut z) = (bl[i], br[i]);
                if self.pre_on {
                    for f in self.pre.iter_mut() {
                        x = f.run(0, x);
                        z = f.run(1, z);
                    }
                }
                let y = x - self.dc[0] + k_dc * self.dc[1];
                self.dc = [x, if y.abs() < 1e-20 { 0.0 } else { y }];
                let w = z - self.dc_r[0] + k_dc * self.dc_r[1];
                self.dc_r = [z, if w.abs() < 1e-20 { 0.0 } else { w }];
                let (mut ol, mut or) = (y, w);
                if self.eq_on {
                    for f in self.eq.iter_mut() {
                        ol = f.run(0, ol);
                        or = f.run(1, or);
                    }
                }
                left[done + i] += ol;
                right[done + i] += or;
            }
            done += m;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn render(c: &mut KvCp, n: usize) -> Vec<f32> {
        let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
        for s in (0..n).step_by(256) {
            let e = (s + 256).min(n);
            c.render_add(&mut l[s..e], &mut r[s..e]);
        }
        l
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

    #[test]
    fn com_realismo_a_forca_escolhe_a_gravacao() {
        // no Wurlitzer nenhuma tecla do meio pode soar mais abafada tocada forte do que fraca
        for banco in [1usize, 2] {
            for key in 36..84u8 {
                let camada = |v: f32| bank(banco).entries[KvCp::pick_forca(banco, key, v).0].layer;
                assert!(camada(30.0) <= 1 && camada(120.0) >= 3, "banco {banco} tecla {key}: {} {}", camada(30.0), camada(120.0));
            }
        }
    }

    #[test]
    fn data_loads() {
        let b = bank(0);
        assert!(b.entries.len() >= 80, "{}", b.entries.len());
        assert!(b.keys.len() >= 20);
        assert!(b.entries.iter().all(|e| !e.comps.is_empty() && !e.res.is_empty()));
    }

    #[test]
    fn in_tune_across_keyboard() {
        for m in [CpModel::Cp70, CpModel::Cp80] {
            for key in [36u8, 48, 60, 72, 84, 96] {
                let mut c = KvCp::new(SR);
                c.set_model(m);
                c.note_on(key, 90);
                let x = render(&mut c, 48_000);
                let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
                let seg = &x[4800..];
                let q = 2f32.powf(0.5 / 12.0);
                let at: f32 = (1..4).map(|h| mag(seg, h as f32 * f0)).sum();
                let off: f32 = (1..4).map(|h| mag(seg, h as f32 * f0 * q) + mag(seg, h as f32 * f0 / q)).sum::<f32>() * 0.5;
                assert!(at > off * 3.0, "{m:?} {key}: {at} {off}");
                assert!(x.iter().all(|v| v.is_finite()));
            }
        }
    }

    #[test]
    fn loud_is_brighter_and_louder() {
        let probe = |vel: u8| {
            let mut c = KvCp::new(SR);
            c.note_on(57, vel);
            let x = render(&mut c, 24_000);
            let seg = &x[480..12_000];
            let f0 = 220.0;
            let hi: f32 = (4..10).map(|h| mag(seg, f0 * h as f32)).sum();
            (hi / mag(seg, f0).max(1e-9), rms(seg))
        };
        let (bs, ls) = probe(30);
        let (bl, ll) = probe(120);
        assert!(bl > bs * 1.3, "{bs} {bl}");
        assert!(ll > ls * 3.0, "{ls} {ll}");
        assert!(ll < 0.5, "{ll}");
    }

    #[test]
    fn damps_on_release_and_pedal_holds() {
        let mut c = KvCp::new(SR);
        c.note_on(60, 100);
        render(&mut c, 9600);
        let held = rms(&render(&mut c, 4800));
        c.note_off(60);
        render(&mut c, 24_000);
        let after = rms(&render(&mut c, 4800));
        assert!(held > 1e-3 && after < held * 0.02, "{held} {after}");
        render(&mut c, 96_000);
        assert_eq!(c.active_voices(), 0);
        let mut c = KvCp::new(SR);
        c.controller(64, 127);
        c.note_on(60, 100);
        render(&mut c, 9600);
        c.note_off(60);
        let a = rms(&render(&mut c, 4800));
        render(&mut c, 14_400);
        let b = rms(&render(&mut c, 4800));
        // a nota segue soando (só o decaimento natural da gravação, sem abafador)
        assert!(b > a * 0.1, "{a} {b}");
    }

    #[test]
    fn cp80_has_more_low_end_than_cp70() {
        let low = |m: CpModel| {
            let mut c = KvCp::new(SR);
            c.set_model(m);
            c.note_on(33, 100);
            let x = render(&mut c, 48_000);
            mag(&x[2400..], 55.0)
        };
        assert!(low(CpModel::Cp80) > low(CpModel::Cp70) * 1.2);
    }

    #[test]
    fn chords_stay_finite_and_bounded() {
        for m in [CpModel::Cp70, CpModel::Cp80] {
            let mut c = KvCp::new(SR);
            c.set_model(m);
            c.bark = 1.0;
            c.controller(64, 127);
            for _ in 0..4 {
                c.note_on(64, 127);
                render(&mut c, 2000);
            }
            for k in [21u8, 28, 36, 41, 48, 52, 55, 60, 64, 67, 71, 74, 79, 84, 91, 100, 108] {
                c.note_on(k, 127);
            }
            let x = render(&mut c, 48_000);
            assert!(x.iter().all(|v| v.is_finite()));
            let pk = x.iter().fold(0f32, |a, v| a.max(v.abs()));
            assert!(pk < 3.0 && pk > 0.05, "{m:?} {pk}");
        }
    }

    /// O CP-80 sem ajustes refaz a gravação: o envelope dos primeiros parciais bate com ela.
    #[test]
    fn cp80_follows_the_recording() {
        let b = bank(0);
        let e = b.entries.iter().find(|e| e.key == 60 && e.layer == 2).unwrap();
        let mut c = KvCp::new(SR);
        c.note_on(60, LAYER_VEL[0][2] as u8);
        let x = render(&mut c, 96_000);
        // a energia do 1º e do 2º parcial cai como nos componentes gravados
        let f0 = 440.0 * 2f32.powf((60.0 - 69.0) / 12.0);
        let ratio = |t: f32| {
            let a = (t * SR) as usize;
            mag(&x[a..a + 9600], f0) / mag(&x[4800..14_400], f0)
        };
        let expect = |t: f32| {
            let s: f32 = e.comps.iter().filter(|c| c.n == 1.0).map(|c| c.amp * 10f32.powf(-3.0 * t / c.t60)).sum();
            let s0: f32 = e.comps.iter().filter(|c| c.n == 1.0).map(|c| c.amp * 10f32.powf(-3.0 * 0.1 / c.t60)).sum();
            s / s0
        };
        let (got, want) = (ratio(1.0), expect(1.1));
        assert!((20.0 * (got / want).log10()).abs() < 6.0, "{got} {want}");
    }
    /// Hohner Pianet T (banco 3): afinado de ponta a ponta, mais brilhante forte, e a almofada
    /// cala toda tecla ao soltar (o Pianet não tem notas livres no agudo).
    #[test]
    fn pianet_afinado_brilha_forte_e_cala_ao_soltar() {
        for key in [29u8, 41, 53, 60, 65, 77, 89] {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Pianet);
            c.note_on(key, 90);
            let x = render(&mut c, 24_000);
            let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
            let seg = &x[2400..];
            let q = 2f32.powf(0.5 / 12.0);
            let at: f32 = (1..4).map(|h| mag(seg, h as f32 * f0)).sum();
            let off: f32 = (1..4).map(|h| mag(seg, h as f32 * f0 * q) + mag(seg, h as f32 * f0 / q)).sum::<f32>() * 0.5;
            assert!(at > off * 3.0, "Pianet {key}: {at} {off}");
            assert!(x.iter().all(|v| v.is_finite()));
            let held = rms(&x[19_200..]);
            c.note_off(key);
            render(&mut c, 9600);
            let after = rms(&render(&mut c, 4800));
            assert!(held > 1e-4 && after < held * 0.03, "Pianet {key}: {held} {after}");
        }
        let probe = |vel: u8| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Pianet);
            c.note_on(57, vel);
            let x = render(&mut c, 24_000);
            let seg = &x[480..12_000];
            let hi: f32 = (3..8).map(|h| mag(seg, 220.0 * h as f32)).sum();
            (hi / mag(seg, 220.0).max(1e-9), rms(seg))
        };
        let ((bs, ls), (bl, ll)) = (probe(30), probe(120));
        assert!(bl > bs * 1.2 && ll > ls * 2.0 && ll < 0.5, "{bs} {bl} {ls} {ll}");
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Pianet);
        for k in [29u8, 36, 41, 48, 53, 60, 65, 72, 77, 84, 89, 96] { c.note_on(k, 127); }
        let x = render(&mut c, 24_000);
        let pk = x.iter().fold(0f32, |a, v| a.max(v.abs()));
        assert!(x.iter().all(|v| v.is_finite()) && pk < 3.0, "{pk}");
    }

    fn render2(c: &mut KvCp, n: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
        for s in (0..n).step_by(256) {
            let e = (s + 256).min(n);
            c.render_add(&mut l[s..e], &mut r[s..e]);
        }
        (l, r)
    }
    fn mid(l: &[f32], r: &[f32]) -> Vec<f32> {
        l.iter().zip(r).map(|(a, b)| 0.5 * (a + b)).collect()
    }

    /// Piano de cauda e de armário (banco 4): afinados na afinação esticada, abafados ao soltar
    /// (menos as teclas livres do agudo), mais brilhantes e fortes com força, finitos num acorde.
    #[test]
    fn acustico_afinado_abafa_e_brilha_forte() {
        for model in [CpModel::Cauda, CpModel::Armario] {
            let arm = model == CpModel::Armario;
            for key in [24u8, 33, 45, 57, 60, 69, 81, 88] {
                let mut c = KvCp::new(SR);
                c.set_model(model);
                c.note_on(key, 90);
                let (l, r) = render2(&mut c, 24_000);
                let x = mid(&l, &r);
                let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0 + esticada(f32::from(key), arm) / 1200.0);
                let seg = &x[4800..];
                let q = 2f32.powf(0.5 / 12.0);
                let at: f32 = (1..4).map(|h| mag(seg, h as f32 * f0)).sum();
                let off: f32 = (1..4).map(|h| mag(seg, h as f32 * f0 * q) + mag(seg, h as f32 * f0 / q)).sum::<f32>() * 0.5;
                assert!(at > off * 3.0, "{model:?} {key}: {at} {off}");
                assert!(l.iter().chain(&r).all(|v| v.is_finite()));
                let held = rms(&x[19_200..]);
                c.note_off(key);
                render2(&mut c, 9600);
                let (l2, r2) = render2(&mut c, 4800);
                let after = rms(&mid(&l2, &r2));
                assert!(held > 1e-4 && after < held * 0.05, "{model:?} {key}: {held} {after}");
            }
            // tecla livre do agudo: continua soando depois de soltar
            let livre = ACUSTICO_LIVRE_DE + 2;
            // (comparada com a mesma tecla segura: soltar quase não muda nada)
            let toca = |solta: bool| {
                let mut c = KvCp::new(SR);
                c.set_model(model);
                c.note_on(livre, 90);
                render2(&mut c, 9600);
                if solta { c.note_off(livre); }
                let (l, r) = render2(&mut c, 4800);
                rms(&mid(&l, &r))
            };
            assert!(toca(true) > toca(false) * 0.8, "{model:?} livre");
            let probe = |vel: u8| {
                let mut c = KvCp::new(SR);
                c.set_model(model);
                c.note_on(57, vel);
                let (l, r) = render2(&mut c, 24_000);
                let x = mid(&l, &r);
                let seg = &x[480..12_000];
                let hi: f32 = (3..8).map(|h| mag(seg, 220.0 * h as f32)).sum();
                (hi / mag(seg, 220.0).max(1e-9), rms(seg))
            };
            let ((bs, ls), (bl, ll)) = (probe(30), probe(120));
            assert!(bl > bs * 1.2 && ll > ls * 2.0 && ll < 0.5, "{model:?} {bs} {bl} {ls} {ll}");
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.controller(64, 127);
            for k in (21u8..=108).step_by(5) {
                c.note_on(k, 127);
            }
            let (l, r) = render2(&mut c, 24_000);
            let pk = l.iter().chain(&r).fold(0f32, |a, v| a.max(v.abs()));
            assert!(l.iter().chain(&r).all(|v| v.is_finite()) && pk < 3.0, "{model:?} {pk}");
        }
    }

    /// Grave à esquerda, agudo à direita; o armário, mais estreito, tem a cauda mais curta.
    #[test]
    fn acustico_estereo_e_armario_mais_curto() {
        let lado = |model: CpModel, key: u8| {
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.note_on(key, 90);
            let (l, r) = render2(&mut c, 9600);
            rms(&l) / rms(&r)
        };
        assert!(lado(CpModel::Cauda, 30) > 1.5 && lado(CpModel::Cauda, 100) < 0.67);
        assert!(lado(CpModel::Armario, 30) > 1.1 && lado(CpModel::Armario, 30) < lado(CpModel::Cauda, 30));
        let cauda = |model: CpModel| {
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.note_on(45, 90);
            let (l, r) = render2(&mut c, 4 * 48_000);
            let x = mid(&l, &r);
            rms(&x[3 * 48_000..]) / rms(&x[4800..14_400])
        };
        assert!(cauda(CpModel::Armario) < cauda(CpModel::Cauda) * 0.8, "{} {}", cauda(CpModel::Armario), cauda(CpModel::Cauda));
    }

    /// Sostenuto: prende só o que estava abaixado; una corda: mais macio e escuro. Nos pianos
    /// elétricos os dois pedais não mudam nada.
    #[test]
    fn acustico_sostenuto_e_una_corda() {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.note_on(48, 90);
        render2(&mut c, 4800);
        c.controller(66, 127);
        c.note_off(48);
        c.note_on(64, 90);
        render2(&mut c, 4800);
        c.note_off(64);
        render2(&mut c, 9600);
        let (l, r) = render2(&mut c, 9600);
        let x = mid(&l, &r);
        let f48 = 130.81 * 2f32.powf(esticada(48.0, false) / 1200.0);
        let f64_ = 329.63 * 2f32.powf(esticada(64.0, false) / 1200.0);
        let (preso, solto) = (mag(&x, f48) + mag(&x, 2.0 * f48), mag(&x, f64_) + mag(&x, 2.0 * f64_));
        assert!(preso > solto * 10.0, "{preso} {solto}");
        c.controller(66, 0);
        render2(&mut c, 9600);
        let (l, r) = render2(&mut c, 4800);
        assert!(rms(&mid(&l, &r)) < rms(&x) * 0.05);
        let um = |uc: bool| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Cauda);
            c.controller(67, if uc { 127 } else { 0 });
            c.note_on(57, 100);
            let (l, r) = render2(&mut c, 12_000);
            let x = mid(&l, &r);
            let hi: f32 = (3..8).map(|h| mag(&x[480..], 220.0 * h as f32)).sum();
            (rms(&x), hi / mag(&x[480..], 220.0).max(1e-9))
        };
        let ((ln, bn), (lu, bu)) = (um(false), um(true));
        assert!(lu < ln * 0.85 && bu < bn, "{ln} {lu} {bn} {bu}");
        // tecla presa tocada de novo continua presa; a voz que ela deixou, usada por outra tecla,
        // não leva a marca do sostenuto junto
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.note_on(60, 90);
        render2(&mut c, 2400);
        c.controller(66, 127);
        c.note_off(60);
        c.note_on(60, 90);
        render2(&mut c, 2400);
        c.note_off(60);
        render2(&mut c, 9600);
        assert!(c.voices.iter().any(|v| v.active && v.key == 60 && v.sost), "tocada de novo");
        c.note_on(64, 90);
        render2(&mut c, 2400);
        c.note_off(64);
        assert!(c.voices.iter().all(|v| !(v.key == 64 && v.sost)), "marca vazou");
        let (l, r) = render2(&mut c, 9600);
        let ref60 = {
            let mut d = KvCp::new(SR);
            d.set_model(CpModel::Cauda);
            d.note_on(60, 90);
            render2(&mut d, 2400);
            d.controller(66, 127);
            d.note_off(60);
            d.note_on(60, 90);
            render2(&mut d, 2400);
            d.note_off(60);
            render2(&mut d, 9600);
            render2(&mut d, 2400);
            let (l, r) = render2(&mut d, 9600);
            rms(&mid(&l, &r))
        };
        assert!(rms(&mid(&l, &r)) < ref60 * 1.3, "o Mi não abafou");
        for m in [CpModel::Cp80, CpModel::Rhodes, CpModel::Pianet] {
            let toca = |pedais: bool| {
                let mut c = KvCp::new(SR);
                c.set_model(m);
                if pedais {
                    c.controller(66, 127);
                    c.controller(67, 127);
                }
                c.note_on(60, 90);
                render2(&mut c, 2400);
                c.note_off(60);
                render2(&mut c, 9600).0
            };
            assert_eq!(toca(false), toca(true), "{m:?}");
        }
    }
}
