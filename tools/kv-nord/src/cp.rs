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

mod dados;
pub use dados::*;
mod cordas;
use cordas::*;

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
    /// RMI Electra-Piano: ondas quadradas de um gerador de tom (como num órgão) que passam por
    /// filtros e por um envelope que cai como a nota de um piano. Não sente a força da tecla.
    Rmi,
    /// Yamaha CP-30: um oscilador por tecla (dente de serra e pulso) com filtro que fecha
    /// enquanto a nota cai; a força abre o filtro e sobe o volume
    Cp30,
    /// Roland EP-30: divisores (quadrada e pulso) com filtro fixo e envelope de piano; a força
    /// muda o volume
    Ep30,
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
            CpModel::Rmi => BANCO_ELET,
            CpModel::Cp30 => BANCO_ELET + ELET_VOZES,
            CpModel::Ep30 => BANCO_ELET + 2 * ELET_VOZES,
        }
    }

    /// Piano eletrônico (os bancos são calculados, não gravados).
    fn eletronico(self) -> bool {
        matches!(self, CpModel::Rmi | CpModel::Cp30 | CpModel::Ep30)
    }

    /// Piano acústico: estéreo, sostenuto, una corda e afinação esticada.
    fn acustico(self) -> bool {
        matches!(self, CpModel::Cauda | CpModel::Armario)
    }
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
    /// decaimento natural de cada componente (o meio pedal abafa e devolve)
    t60n: [f32; MAXC],
    /// barulho da tecla voltando (piano acústico): baque grave e estalo, cada um com o seu fim
    tk: f32,
    tk_mul: f32,
    tk_ph: f32,
    tk_inc: f32,
    tk_c: f32,
    tk_cmul: f32,
    /// sorteio do estalo (separado do ruído do abafador: o som não depende do bloco)
    tk_rng: u32,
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
            t60n: [0.0; MAXC],
            tk: 0.0,
            tk_mul: 0.0,
            tk_ph: 0.0,
            tk_inc: 0.0,
            tk_c: 0.0,
            tk_cmul: 0.0,
            tk_rng: 1,
        }
    }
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
    /// Acústicos 2 (todos 0 = como a 0.44.0): ressonância das cordas soltas, cordas sem
    /// abafador do agudo tocando junto (duplex), tampo, barulho do pedal e da tecla, meio pedal
    pub simpatia: f32,
    pub duplex: f32,
    pub tampo: f32,
    pub ruido_pedal: f32,
    pub ruido_tecla: f32,
    pub meio_pedal: bool,
    /// Acústicos 3 (cauda e armário): desvio de cada nota da oitava (temperamento e tom, cents)
    pub desvio: [f32; 12],
    /// ajuste nota por nota, Lá 0 a Dó 8: volume (dB), afinação (cents), dureza do martelo (-1..1)
    pub nota_db: [f32; 88],
    pub nota_cents: [f32; 88],
    pub nota_dureza: [f32; 88],
    /// TAMPA: 0 fechada, 0,5 meia, 1 aberta (como era)
    pub tampa: f32,
    tampa_lp: [f32; 2],
    /// MICROFONE: 0 de quem toca (como era), 1 da plateia, 2 perto das cordas
    pub mic: u8,
    /// NOVO A VELHO: 0 novo (como era) .. 1 velho
    pub idade: f32,
    /// pedal da direita: 0 solto .. 1 no fundo (com o meio pedal ligado)
    pedal_level: f32,
    /// VOZ do piano eletrônico (RMI, CP-30, EP-30): 0..3
    pub voz_elet: u8,
    keys_held: [bool; 128],
    cordas: Vec<Corda>,
    dup_lp: f32,
    dup_a: f32,
    /// o som chega às outras cordas pelo cavalete e pelo tampo, um pouco depois: sem esse
    /// atraso a corda vizinha respondia em oposição e apagava um pouco a nota
    ent_buf: Vec<f32>,
    ent_w: usize,
    tabua: [Vec<f32>; 8],
    /// posição de escrita de cada linha do tampo (a leitura é a seguinte)
    tabua_w: [usize; 4],
    tabua_lp: [f32; 4],
    tabua_quieta: u32,
    ruido: crate::piano::PedalNoise,
}

/// primeira tecla sem abafador no CP-70/80 (Fá 6), como num piano de cauda
pub const CP_LIVRE_DE: u8 = 89;

impl KvCp {
    pub fn new(sample_rate: f32) -> Self {
        for i in 0..NUM_BANCOS {
            bank(i);
        }
        nivel_cp();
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
            simpatia: 0.0,
            duplex: 0.0,
            tampo: 0.0,
            ruido_pedal: 0.0,
            ruido_tecla: 0.0,
            meio_pedal: false,
            desvio: [0.0; 12],
            nota_db: [0.0; 88],
            nota_cents: [0.0; 88],
            nota_dureza: [0.0; 88],
            tampa: 1.0,
            tampa_lp: [0.0; 2],
            mic: 0,
            idade: 0.0,
            pedal_level: 0.0,
            voz_elet: 0,
            keys_held: [false; 128],
            cordas: make_cordas(sample_rate),
            dup_lp: 0.0,
            dup_a: 1.0 - (-TAU * 1500.0 / sample_rate).exp(),
            ent_buf: vec![0.0; (sample_rate * CORDA_ATRASO) as usize + 1],
            ent_w: 0,
            tabua: std::array::from_fn(|i| vec![0.0; (sample_rate * TAMPO_LINHAS[i / 4][i % 4]) as usize + 2]),
            tabua_w: [0; 4],
            tabua_lp: [0.0; 4],
            tabua_quieta: u32::MAX,
            ruido: crate::piano::PedalNoise::default(),
        };
        c.set_model(CpModel::Cp80);
        c
    }

    pub fn set_model(&mut self, m: CpModel) {
        if m != self.model {
            // outro piano: as cordas soltas e o tampo do anterior param (sem alocar)
            self.cala_acustico();
        }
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
            CpModel::Rmi | CpModel::Cp30 | CpModel::Ep30 => (0.0, 0.0),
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
        let camada = cortes(banco).iter().filter(|c| vel > **c).count() as i32;
        let dist = |e: &Entry| (i32::from(e.key) - i32::from(key)).abs();
        // sem gravação dessa força por perto, vale a força vizinha
        let i = (0..b.entries.len())
            .min_by_key(|&i| {
                let e = &b.entries[i];
                let dl = (i32::from(e.layer) - camada).abs();
                (dl * 7 + dist(e), std::cmp::Reverse(e.key))
            })
            .unwrap_or(0);
        (i, vel - layer_vel(banco)[b.entries[i].layer as usize])
    }

    /// A gravação mais próxima da tecla e da força: (entrada, distância da camada em velocity).
    fn pick(banco: usize, key: u8, vel: f32) -> (usize, f32) {
        let b = bank(banco);
        // empate: a de cima (como o mapa do SFZ original)
        let src = *b.keys.iter().min_by_key(|&&s| ((i32::from(s) - i32::from(key)).abs(), std::cmp::Reverse(s))).unwrap_or(&60);
        let mut best = (0usize, f32::MAX, 0f32);
        for (i, e) in b.entries.iter().enumerate().filter(|(_, e)| e.key == src) {
            let d = vel - layer_vel(banco)[e.layer as usize];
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
        let el = self.model.eletronico();
        let banco = self.model.banco() + if el { usize::from(self.voz_elet).min(ELET_VOZES - 1) } else { 0 };
        // o RMI não sente a força: toda tecla sai como uma batida média
        let vel = if self.model == CpModel::Rmi { 100.0 } else { vel };
        let (ei, dvel) = if self.realismo > 0.0 { Self::pick_forca(banco, k, vel) } else { Self::pick(banco, k, vel) };
        let b = bank(banco);
        let e = &b.entries[ei];
        let f_target = 440.0 * 2f32.powf((kf - 69.0) / 12.0) * (1.0 + 0.0005 * var * key_rand(k, 1));
        let f_target = if ac { f_target * 2f32.powf(esticada(kf, arm) / 1200.0) } else { f_target };
        // Acústicos 3: temperamento, afinação da tecla e idade
        let ct = if ac { self.cents_tecla(k) } else { 0.0 };
        let f_target = if ct != 0.0 { f_target * 2f32.powf(ct.clamp(-CORDA_CENTS, CORDA_CENTS) / 1200.0) } else { f_target };
        // força: volume contínuo; entre as camadas o brilho também anda (o feltro endurece)
        let level = if banco == 0 {
            (vel / 127.0).powf(2.0) * e.gain * ganho_cp(ei, vel, dvel / 30.0 * 0.15) * TRIM
        } else if el {
            (vel / 127.0).powf(1.5) * e.gain * TRIM_ELET[(banco - BANCO_ELET) / ELET_VOZES]
        } else {
            (vel / 127.0).powf(1.7) * e.gain * TRIM_EP * match banco {
                3 => TRIM_PIANET,
                4 => TRIM_ACUSTICO,
                _ => 1.0,
            }
        };
        let tilt = (dvel / 30.0) * 0.15 + (self.hardness - 0.5) * 1.4;
        // CP-30: a força abre o filtro (o VCF segue o toque); EP-30 um pouco
        let tilt = match self.model {
            CpModel::Cp30 => tilt + dvel / 127.0 * 0.8,
            CpModel::Ep30 => tilt + dvel / 127.0 * 0.25,
            _ => tilt,
        };
        // Acústicos 3: volume e dureza de cada tecla; o piano velho tem martelos duros e desiguais
        let (level, tilt) = if ac {
            let kd = usize::from(k - 21);
            let mut db = self.nota_db[kd];
            let mut dt = 0.5 * self.nota_dureza[kd];
            if self.idade > 0.0 {
                db += self.idade * IDADE_DB * key_rand(k, 12);
                dt += self.idade * (0.3 + 0.25 * key_rand(k, 13));
            }
            (if db != 0.0 { level * 10f32.powf(db / 20.0) } else { level }, if dt != 0.0 { tilt + dt } else { tilt })
        } else {
            (level, tilt)
        };
        let (level, tilt) = if uc { if arm { (level * 0.8, tilt - 0.12) } else { (level * 0.7, tilt - 0.25) } } else { (level, tilt) };
        // armário: tampo menor, a cauda acaba antes
        let sus = 2.5f32.powf((self.sustain - 0.5) * 2.0) * if cp70 { 0.8 } else if arm { 0.7 } else { 1.0 };
        // piano velho: tampo cansado, a nota acaba antes
        let sus = if ac && self.idade > 0.0 { sus * (1.0 - 0.3 * self.idade) } else { sus };
        let (level, tilt) = if self.realismo > 0.0 && banco == 0 { (level * (vel / 127.0).powf(-0.4), tilt + 0.1) } else { (level, tilt) };
        let beat = 2.0 * self.beat * if arm { 1.35 } else { 1.0 } * if uc && !arm { 0.7 } else { 1.0 };
        // piano velho: as cordas da mesma nota saem do uníssono
        let beat = if ac && self.idade > 0.0 { beat * (1.0 + 2.0 * self.idade) } else { beat };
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
        self.keys_held[k as usize] = true;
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
            v.t60n[nc] = t60;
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
        let el = self.voices[i].banco >= BANCO_ELET;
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
            // eletrônico: o envelope solta depressa e sem barulho de feltro
            b if b >= BANCO_ELET => 0.5,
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
        if el {
            return;
        }
        let soma: f32 = if self.realismo > 0.0 { v.y1[..v.nc].iter().map(|y| y.abs()).sum() } else { 0.0 };
        v.noise = v.noise.max(0.0015 * nl * TRIM * 8.0) + 0.02 * self.realismo * nl * soma.min(0.2);
        v.noise_mul = (-1.0 / (0.01 * sr)).exp();
    }

    pub fn note_off(&mut self, key: u8) {
        let k = key.clamp(21, 108);
        self.keys_held[k as usize] = false;
        let ac = self.model.acustico();
        let (tecla, arm, sr) = (self.ruido_tecla, self.model == CpModel::Armario, self.sr);
        for i in 0..self.voices.len() {
            let v = &mut self.voices[i];
            if v.active && v.key == k && v.held {
                if ac && tecla > 0.0 {
                    // a tecla volta: baque da madeira no feltro e o estalo da mecânica (no
                    // armário a mecânica é mais leve e mais perto)
                    v.tk = 0.006 * tecla;
                    v.tk_mul = (-1.0 / (0.025 * sr)).exp();
                    v.tk_ph = 0.0;
                    v.tk_inc = if arm { 95.0 } else { 70.0 } / sr;
                    v.tk_c = 0.003 * tecla * if arm { 1.3 } else { 1.0 };
                    v.tk_cmul = (-1.0 / (0.003 * sr)).exp();
                    v.tk_rng = v.rng ^ 0x5EED_7EC1;
                }
                if self.pedal || v.sost {
                    v.held = false;
                    v.sustained = true;
                    if ac && self.meio_pedal && self.pedal && !v.sost {
                        self.meio(i);
                    }
                } else {
                    self.damp(i);
                }
            }
        }
    }

    /// Meio pedal: os abafadores encostam de leve nas notas que o pedal segura (quanto mais
    /// fundo, mais elas duram); com o pedal no fundo elas voltam ao decaimento natural.
    fn meio(&mut self, i: usize) {
        let key = self.voices[i].key;
        if key == 255 || key >= ACUSTICO_LIVRE_DE {
            return;
        }
        let sr = self.sr;
        let h = self.pedal_level;
        let t = (f32::from(key) - 21.0) / 87.0;
        let td = (0.30 - 0.20 * t) * 3f32.powf((self.damper - 0.5) * 2.0) * if self.model == CpModel::Armario { 1.4 } else { 1.0 };
        let alvo_h = td * (1.0 + 25.0 * h * h * h);
        let v = &mut self.voices[i];
        for j in 0..v.nc {
            if v.life[j] == 0 {
                continue;
            }
            let alvo = if h >= 0.97 { v.t60n[j] } else { v.t60n[j].min(alvo_h) };
            if (v.t60[j] - alvo).abs() > 1e-4 * alvo {
                let (mut a1, mut a2) = (0.0, 0.0);
                Self::set_res(&mut a1, &mut a2, v.freq[j], alvo, sr);
                Self::set_radius(v, j, a1, a2);
                v.t60[j] = alvo;
            }
        }
    }

    /// Para as cordas soltas, o tampo e o barulho do pedal (troca de piano).
    fn cala_acustico(&mut self) {
        for c in self.cordas.iter_mut().filter(|c| !c.parada) {
            c.buf.fill(0.0);
            c.gin = 0.0;
            c.lp = 0.0;
            c.level = 0.0;
            c.parada = true;
        }
        if self.tabua_quieta < TAMPO_FIM {
            for l in self.tabua.iter_mut() {
                l.fill(0.0);
            }
            self.tabua_lp = [0.0; 4];
            self.tabua_quieta = u32::MAX;
        }
        // sempre: as linhas da cauda e do armário têm tamanhos diferentes
        self.tabua_w = [0; 4];
        self.dup_lp = 0.0;
        self.tampa_lp = [0.0; 2];
        self.ent_buf.fill(0.0);
        self.ruido = crate::piano::PedalNoise::default();
    }

    /// Desvio (cents) da tecla na cauda e no armário: temperamento, nota por nota e idade.
    fn cents_tecla(&self, k: u8) -> f32 {
        let k = k.clamp(21, 108);
        let mut c = self.desvio[usize::from(k % 12)] + self.nota_cents[usize::from(k - 21)];
        if self.idade > 0.0 {
            c += self.idade * IDADE_CENTS * key_rand(k, 11);
        }
        c
    }

    /// Afina as cordas soltas de novo (temperamento, tom ou idade mudou).
    pub fn afina_cordas(&mut self) {
        for i in 0..self.cordas.len() {
            self.afina_corda(i);
        }
    }

    /// Afina a corda solta `i` (0 = Lá 0) de novo.
    pub fn afina_corda(&mut self, i: usize) {
        let k = 21 + i.min(87) as u8;
        let cents = self.cents_tecla(k);
        let sr = self.sr;
        if let Some(c) = self.cordas.get_mut(i) {
            corda_afina(c, k, sr, cents);
        }
    }

    /// Ainda soam cordas soltas, tampo ou barulho do pedal (mesmo sem nenhuma nota)?
    fn acustico_vivo(&self) -> bool {
        self.tabua_quieta < TAMPO_FIM || self.ruido.active() || self.cordas.iter().any(|c| !c.parada) || self.ent_buf.iter().any(|x| *x != 0.0)
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        match number {
            64 if self.model.acustico() && self.meio_pedal => {
                // pedal contínuo, como no piano de amostras: abaixo de ~20 solto, entre 20 e 100
                // meio pedal; pedais de liga/desliga mandam só 0 ou 127
                let h = ((f32::from(value) - 20.0) / 80.0).clamp(0.0, 1.0);
                let down = value > 20;
                if down != self.pedal {
                    self.ruido.trigger(down, self.ruido_pedal, self.sr);
                }
                if self.pedal && !down {
                    for i in 0..self.voices.len() {
                        if self.voices[i].active && self.voices[i].sustained && !self.voices[i].sost {
                            self.damp(i);
                        }
                    }
                }
                self.pedal = down;
                self.pedal_level = h;
                if down {
                    for i in 0..self.voices.len() {
                        if self.voices[i].active && self.voices[i].sustained && !self.voices[i].sost {
                            self.meio(i);
                        }
                    }
                }
            }
            64 => {
                let down = value >= 64;
                if self.model.acustico() && down != self.pedal {
                    self.ruido.trigger(down, self.ruido_pedal, self.sr);
                }
                self.pedal_level = if down { 1.0 } else { 0.0 };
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
        if !self.voices.iter().any(|v| v.active) && self.dc[1].abs() < 1e-9 && !self.acustico_vivo() {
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
        if v.tk > 1e-7 || v.tk_c > 1e-7 {
            alive = true;
            for o in bus[..m].iter_mut() {
                if v.tk <= 1e-7 && v.tk_c <= 1e-7 {
                    break;
                }
                *o += (v.tk_ph * TAU).sin() * v.tk + noise(&mut v.tk_rng) * v.tk_c;
                v.tk_ph += v.tk_inc;
                v.tk *= v.tk_mul;
                v.tk_c *= v.tk_cmul;
            }
        }
        alive
    }

    /// Acústicos 2, por cima das notas (`mono` é a soma delas antes do estéreo): barulho do
    /// pedal, cordas soltas vibrando junto (com o duplex) e o tampo.
    fn acustico2(&mut self, mono: &mut [f32], bl: &mut [f32], br: &mut [f32]) {
        let n = mono.len();
        if self.ruido.active() {
            // para na amostra em que acaba: não depende do tamanho do bloco
            for i in 0..n {
                if !self.ruido.active() {
                    break;
                }
                let x = self.ruido.next();
                bl[i] += x;
                br[i] += x * 0.9;
                mono[i] += x;
            }
        }
        if self.simpatia > 0.0 || self.duplex > 0.0 || self.cordas.iter().any(|c| !c.parada) {
            self.ressoa(mono, bl, br);
        }
        self.tampo_soa(mono, bl, br);
    }

    /// Ressonância das cordas soltas e duplex.
    fn ressoa(&mut self, mono: &[f32], bl: &mut [f32], br: &mut [f32]) {
        let n = mono.len();
        let m = usize::from(self.model == CpModel::Armario);
        let mut ent = [0f32; 256];
        let mut dup = [0f32; 256];
        let mut any_in = false;
        let gs = self.simpatia * CORDA_IN;
        let nb = self.ent_buf.len();
        for i in 0..n {
            ent[i] = self.ent_buf[self.ent_w] * gs;
            self.ent_buf[self.ent_w] = mono[i];
            self.ent_w = if self.ent_w + 1 == nb { 0 } else { self.ent_w + 1 };
            any_in |= ent[i] != 0.0;
            // o duplex só recebe o brilho: o pedaço de corda além do cavalete é curto
            dup[i] = mono[i] - self.dup_lp;
            self.dup_lp += (mono[i] - self.dup_lp) * self.dup_a;
            any_in |= mono[i] != 0.0;
        }
        any_in |= self.ent_buf.iter().any(|x| *x != 0.0);
        if self.dup_lp.abs() < 1e-20 {
            self.dup_lp = 0.0;
        }
        let (mut soando, mut presa) = ([false; 128], [false; 128]);
        for v in self.voices.iter().filter(|v| v.active && v.key != 255) {
            if v.held || v.sustained {
                soando[v.key as usize & 127] = true;
            }
            if v.sost && self.sostenuto {
                presa[v.key as usize & 127] = true;
            }
        }
        let pedal = self.pedal;
        let lvl = if self.meio_pedal { self.pedal_level } else { 1.0 };
        let dupg = self.duplex * DUPLEX_IN * if m == 1 { 0.5 } else { 1.0 };
        for (j, s) in self.cordas.iter_mut().enumerate() {
            let key = 21 + j;
            let livre = key >= usize::from(ACUSTICO_LIVRE_DE);
            let solta = self.keys_held[key] || presa[key] || livre;
            let open = pedal || solta;
            let lift = if solta { 1.0 } else { lvl.max(0.05) };
            let target = if !open || gs == 0.0 {
                0.0
            } else if soando[key] {
                // a corda da própria nota já está nas medidas: somar de novo só a cancelaria
                0.0
            } else {
                lift
            };
            let dg = if livre { dupg } else { 0.0 };
            if (s.gin == 0.0 && target == 0.0 && dg == 0.0 || !any_in && s.gin == target) && s.level < CORDA_PARADA {
                // corda parada: zera o resto para ela voltar sempre do mesmo estado
                if !s.parada {
                    s.buf.fill(0.0);
                    s.lp = 0.0;
                    s.parada = true;
                }
                continue;
            }
            s.parada = false;
            let g = if open { s.g_open[m] } else { s.g_closed[m] };
            let len = s.buf.len();
            let di = s.len[m] as usize;
            let fr = s.len[m] - di as f32;
            let (gl, gr) = (1.0 - s.pan[m], 1.0 + s.pan[m]);
            let mut peak = 0f32;
            for i in 0..n {
                s.gin += (target - s.gin).clamp(-CORDA_PASSO, CORDA_PASSO);
                let ib = if s.w >= di { s.w - di } else { s.w + len - di };
                let ia = if ib == 0 { len - 1 } else { ib - 1 };
                let rd = s.buf[ia] * fr + s.buf[ib] * (1.0 - fr);
                s.lp = rd + (s.lp - rd) * CORDA_LP;
                let y = s.lp;
                let v = s.gin * ent[i] + dg * dup[i] + g * y;
                s.buf[s.w] = if v.abs() < 1e-20 { 0.0 } else { v };
                s.w = if s.w + 1 == len { 0 } else { s.w + 1 };
                bl[i] += y * gl;
                br[i] += y * gr;
                peak = peak.max(y.abs());
            }
            s.level = peak;
        }
    }

    /// Tampo: quatro linhas curtas realimentadas (a madeira, ~0,2 s), mistura leve.
    fn tampo_soa(&mut self, mono: &[f32], bl: &mut [f32], br: &mut [f32]) {
        if self.tampo <= 0.0 {
            if self.tabua_quieta < TAMPO_FIM {
                for l in self.tabua.iter_mut() {
                    l.fill(0.0);
                }
                self.tabua_lp = [0.0; 4];
                self.tabua_w = [0; 4];
                self.tabua_quieta = u32::MAX;
            }
            return;
        }
        let arm = self.model == CpModel::Armario;
        let base = if arm { 4 } else { 0 };
        let (g, a) = if arm { (0.68, 0.55) } else { (0.72, 0.45) };
        let mix = self.tampo * TAMPO_MIX;
        for i in 0..mono.len() {
            let x = mono[i];
            let mut o = [0f32; 4];
            let mut prox = [0usize; 4];
            for k in 0..4 {
                let line = &self.tabua[base + k];
                prox[k] = if self.tabua_w[k] + 1 == line.len() { 0 } else { self.tabua_w[k] + 1 };
                o[k] = line[prox[k]];
            }
            let h = [o[0] + o[1] + o[2] + o[3], o[0] - o[1] + o[2] - o[3], o[0] + o[1] - o[2] - o[3], o[0] - o[1] - o[2] + o[3]];
            let mut quieto = x == 0.0;
            for k in 0..4 {
                let v = h[k] * 0.5 * g + x * 0.5;
                self.tabua_lp[k] += (v - self.tabua_lp[k]) * a;
                let y = if self.tabua_lp[k].abs() < 1e-20 { 0.0 } else { self.tabua_lp[k] };
                self.tabua_lp[k] = y;
                quieto &= y == 0.0;
                self.tabua[base + k][self.tabua_w[k]] = y;
                self.tabua_w[k] = prox[k];
            }
            bl[i] += (o[0] - o[2]) * mix;
            br[i] += (o[1] - o[3]) * mix;
            self.tabua_quieta = if quieto { self.tabua_quieta.saturating_add(1) } else { 0 };
        }
    }

    /// Piano acústico: cada nota no seu lugar do estéreo (grave à esquerda), com o pré
    /// (CAPTADOR = microfone mais perto ou longe) e o EQ nos dois canais. Sem a saturação do
    /// piezo: um piano acústico não tem pré para saturar.
    fn render_add_estereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if !self.voices.iter().any(|v| v.active) && self.dc[1].abs() < 1e-9 && self.dc_r[1].abs() < 1e-9 && !self.acustico_vivo() {
            return;
        }
        let k_dc = 1.0 - TAU * 15.0 / self.sr;
        let ac = self.model.acustico();
        let tampa_k = if ac { TAMPA_CORTE * (1.0 - self.tampa.clamp(0.0, 1.0)) } else { 0.0 };
        let tampa_a = 1.0 - (-TAU * TAMPA_HZ / self.sr).exp();
        let tampa_g = 1.0 - 0.15 * (1.0 - self.tampa.clamp(0.0, 1.0));
        let mic = if ac { self.mic } else { 0 };
        let mut done = 0;
        while done < n {
            let m = (n - done).min(256);
            let (mut bl, mut br) = ([0f32; 256], [0f32; 256]);
            let ac2 = self.simpatia > 0.0 || self.duplex > 0.0 || self.tampo > 0.0 || self.acustico_vivo();
            let mut mono = [0f32; 256];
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
                if ac2 {
                    for i in 0..m {
                        mono[i] += vb[i];
                    }
                }
            }
            if ac2 {
                self.acustico2(&mut mono[..m], &mut bl[..m], &mut br[..m]);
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
                if tampa_k > 0.0 {
                    // tampa fechando: o agudo fica preso dentro da caixa
                    self.tampa_lp[0] += (ol - self.tampa_lp[0]) * tampa_a;
                    self.tampa_lp[1] += (or - self.tampa_lp[1]) * tampa_a;
                    ol = (ol - tampa_k * (ol - self.tampa_lp[0])) * tampa_g;
                    or = (or - tampa_k * (or - self.tampa_lp[1])) * tampa_g;
                }
                match mic {
                    // da plateia: o grave fica à direita, e o estéreo mais estreito
                    1 => {
                        let (m, s) = (0.5 * (ol + or), 0.5 * (or - ol) * 0.7);
                        ol = m + s;
                        or = m - s;
                    }
                    // perto das cordas: mais aberto
                    2 => {
                        let (m, s) = (0.5 * (ol + or), 0.5 * (ol - or) * 1.35);
                        ol = m + s;
                        or = m - s;
                    }
                    _ => {}
                }
                left[done + i] += ol;
                right[done + i] += or;
            }
            done += m;
        }
    }
}

#[cfg(test)]
mod tests;
