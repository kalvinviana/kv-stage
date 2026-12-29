//! Clavinet D6 modelado (guia de onda), sem amostras.
//!
//! A tecla aperta uma ponta de borracha contra a corda, sobre uma bigorna: a corda soa entre
//! a ponta e o cavalete enquanto a tecla está abaixada. Ao soltar, a parte da corda com lã
//! abafa o som quase na hora ("tchk" característico). Dois captadores magnéticos perto do
//! cavalete; a posição deles define o timbre (o seletor do D6: só um, os dois, fora de fase).

use crate::fastmath::Tanh32;
use std::f32::consts::TAU;

const MAX_VOICES: usize = 24;

/// Variante (modelo) do Clavinet, por cima do D6. `CLAV_NEUTRA` = o D6 de antes, bit a bit.
#[derive(Clone, Copy, Debug)]
pub struct ClavVar {
    pub nome: &'static str,
    /// somado ao filtro do laço (mais = mais escuro)
    pub escuro: f32,
    /// multiplicam a posição dos dois captadores, a sustentação, o ruído, a saturação e o nível
    pub cap_a: f32,
    pub cap_b: f32,
    pub sustenta: f32,
    pub ruido: f32,
    pub sat: f32,
    pub nivel: f32,
    /// amplificador e alto-falante embutidos (Clavinet I): passa-altas/baixas em Hz (0 = sem)
    pub falante_hp: f32,
    pub falante_lp: f32,
}

pub const CLAV_NEUTRA: ClavVar = ClavVar { nome: "D6", escuro: 0.0, cap_a: 1.0, cap_b: 1.0, sustenta: 1.0, ruido: 1.0, sat: 1.0, nivel: 1.0, falante_hp: 0.0, falante_lp: 0.0 };

/// ClavVariant: D6 (padrão), C (captadores com dois ímãs, timbre mais cheio), E7 (blindado e
/// com filtro de ruído: mais limpo e um pouco mais claro), Duo (a parte Clavinet do Duo, base
/// E7, mais escura) e Clavinet I/II (amplificador e alto-falante embutidos, mais sustentação).
pub const CLAV_VARIANTES: [ClavVar; 5] = [
    CLAV_NEUTRA,
    ClavVar { nome: "C", escuro: 0.04, cap_a: 1.25, cap_b: 1.2, nivel: 1.1, ..CLAV_NEUTRA },
    ClavVar { nome: "E7", escuro: -0.02, ruido: 0.5, sat: 0.8, ..CLAV_NEUTRA },
    ClavVar { nome: "DUO", escuro: 0.03, ruido: 0.5, sat: 0.8, cap_b: 1.1, ..CLAV_NEUTRA },
    ClavVar { nome: "I / II", escuro: 0.02, sustenta: 1.2, sat: 1.6, falante_hp: 120.0, falante_lp: 5000.0, ..CLAV_NEUTRA },
];

#[derive(Clone, Default)]
struct Voice {
    active: bool,
    key: u8,
    held: bool,
    sustained: bool,
    /// corda (guia de onda): reservada uma vez com o tamanho da nota mais grave; a nota usa só
    /// as `blen` primeiras posições (antes cada nota criava um vetor novo na thread de áudio)
    buf: Vec<f32>,
    blen: usize,
    w: usize,
    len: usize,
    frac_ap: f32,
    ap_x1: f32,
    ap_y1: f32,
    lp: f32,
    lp_a: f32,
    g: f32,
    g_damped: f32,
    damping: bool,
    /// captadores: atraso (amostras) entre os dois pontos de leitura
    pick_a: usize,
    pick_b: usize,
    /// amostras seguidas em silêncio (a voz desliga com QUIET_AMOSTRAS)
    quiet: u32,
    age: u64,
    click: f32,
    click_mul: f32,
    /// REALISMO: a mesma corda vibrando no outro plano (afinação e sustentação um pouco diferentes)
    b2: Vec<f32>,
    w2: usize,
    len2: usize,
    frac2: f32,
    g2: f32,
    lp2: f32,
    ap2: [f32; 2],
    /// rigidez da corda (passa-tudo no laço): os parciais agudos ficam mais altos
    rig: f32,
    rz: [[f32; 4]; 2],
    /// pancada da ponta na bigorna e corda solta ao tirar o dedo: fase, passo, volume, queda
    bate: [f32; 4],
    ruido_lp: f32,
    ruido_a: f32,
    /// volume da nota depois da saturação do captador (REALISMO; sem ele fica em 1)
    vol: f32,
    /// sorteio do ruído desta nota (cada nota tem o seu: o som não depende do tamanho do bloco)
    rng: u32,
}

/// Amostras em silêncio até a voz desligar (eram 4 pedaços de 256).
const QUIET_AMOSTRAS: u32 = 4 * 256;

fn noise(rng: &mut u32) -> f32 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 17;
    *rng ^= *rng << 5;
    (*rng as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// Perda da corda com a frequência (REALISMO), medida num D6: ver `docs/realismo.md`.
const PERDA: f32 = 7.0e-9;
/// Metade da distância entre os dois captadores, em relação ao centro deles.
const AFASTA: f32 = 0.03;

/// Centro dos captadores, em fração da corda, por tecla (REALISMO). Medido num D6 pelos parciais
/// que somem: o captador fica reto e a corda encurta, então ele anda para o meio dela no agudo.
fn captador(tecla: f32) -> f32 {
    const P: [(f32, f32); 6] = [(28.0, 0.182), (46.0, 0.19), (58.0, 0.218), (72.0, 0.252), (86.0, 0.333), (96.0, 0.335)];
    let i = P.iter().rposition(|p| tecla >= p.0).unwrap_or(0).min(P.len() - 2);
    let x = ((tecla - P[i].0) / (P[i + 1].0 - P[i].0)).clamp(0.0, 1.0);
    P[i].1 + (P[i + 1].1 - P[i].1) * x
}

/// Dois passa-tudo iguais em série: atraso menor nos agudos, como na corda rígida.
#[inline]
fn rigidez(c: f32, z: &mut [f32; 4], x: f32) -> f32 {
    let a = c * x + z[0] - c * z[1];
    z[0] = x;
    z[1] = a;
    let b = c * a + z[2] - c * z[3];
    z[2] = a;
    z[3] = b;
    b
}

pub struct KvClav {
    sr: f32,
    voices: Vec<Voice>,
    pedal: bool,
    clock: u64,
    rng: u32,
    /// 0..1 brilho da ponta de borracha
    pub brightness: f32,
    /// 0 = captador do braço, 1 = do cavalete, 2 = os dois, 3 = os dois fora de fase
    pub pickup: u8,
    /// tempo do abafamento ao soltar (0,5 = original)
    pub damper: f32,
    /// sustentação da corda (0,5 = original)
    pub sustain: f32,
    /// ruído da tecla (0,5 = original)
    pub noise_level: f32,
    pub drive: f32,
    /// chaves de tom do D6: [Brilliant, Treble, Medium, Soft] (combináveis)
    pub tone: [bool; 4],
    /// régua de abafamento (mute) do D6: 0 solta .. 1 encostada
    pub mute: f32,
    tone_f: [[f32; 5]; 4],
    tone_z: [[f32; 2]; 4],
    hp: [f32; 2],
    /// modelo (variante) e o alto-falante dele: coeficientes e estados de 1 polo
    pub var: ClavVar,
    fal_hp_a: f32,
    fal_lp_a: f32,
    fal_hp: [f32; 2],
    fal_lp: f32,
    /// REALISMO (0 = o Clavinet de antes, bit a bit)
    pub realismo: f32,
    /// ressonância da bobina dos captadores com o cabo
    bob: [f32; 5],
    bob_z: [f32; 2],
}

impl KvClav {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sr: sample_rate,
            // a nota mais grave (tecla 24, 32,7 Hz) é a corda mais longa
            voices: (0..MAX_VOICES).map(|_| Voice { buf: vec![0.0; (sample_rate / 32.0) as usize + 8], b2: vec![0.0; (sample_rate / 32.0) as usize + 8], ..Default::default() }).collect(),
            pedal: false,
            clock: 0,
            rng: 0xC1A7_0001,
            brightness: 0.5,
            pickup: 2,
            damper: 0.5,
            sustain: 0.5,
            noise_level: 0.5,
            drive: 0.3,
            tone: [false; 4],
            mute: 0.0,
            tone_f: Self::tone_filters(sample_rate),
            tone_z: [[0.0; 2]; 4],
            hp: [0.0; 2],
            var: CLAV_NEUTRA,
            fal_hp_a: 0.0,
            fal_lp_a: 0.0,
            fal_hp: [0.0; 2],
            fal_lp: 0.0,
            realismo: 0.0,
            bob: {
                // passa-baixas largo em 2,8 kHz (medido contra gravações de um D6)
                let w = TAU * 2800.0 / sample_rate;
                let (c, al) = (w.cos(), w.sin() / (2.0 * 0.6));
                let a0 = 1.0 + al;
                [(1.0 - c) / 2.0 / a0, (1.0 - c) / a0, (1.0 - c) / 2.0 / a0, -2.0 * c / a0, (1.0 - al) / a0]
            },
            bob_z: [0.0; 2],
        }
    }

    /// Troca o modelo: vale para as notas novas; o alto-falante na hora.
    pub fn set_variant(&mut self, v: ClavVar) {
        self.var = v;
        let coef = |f: f32| if f > 0.0 { (-TAU * f / self.sr).exp() } else { 0.0 };
        self.fal_hp_a = coef(v.falante_hp);
        self.fal_lp_a = coef(v.falante_lp);
    }

    /// Os 4 filtros das chaves de tom (circuitos RC do D6, em biquads):
    /// Brilliant = passa-altas alto, Treble = passa-altas baixo, Medium = passa-baixas médio,
    /// Soft = passa-baixas forte.
    fn tone_filters(sr: f32) -> [[f32; 5]; 4] {
        let make = |f: f32, q: f32, high: bool| -> [f32; 5] {
            let w = TAU * f / sr;
            let (c, al) = (w.cos(), w.sin() / (2.0 * q));
            let a0 = 1.0 + al;
            let (b0, b1, b2) = if high { ((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0) } else { ((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0) };
            [b0 / a0, b1 / a0, b2 / a0, -2.0 * c / a0, (1.0 - al) / a0]
        };
        [make(900.0, 0.9, true), make(260.0, 0.7, true), make(2600.0, 0.8, false), make(850.0, 0.7, false)]
    }

    /// Semente do ruído de uma nota nova: anda uma vez por nota, na ordem das notas.
    fn seed(&mut self) -> u32 {
        noise(&mut self.rng);
        self.rng
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(key);
        }
        let sr = self.sr;
        let v = f32::from(velocity.min(127)) / 127.0;
        let kf = f32::from(key.clamp(24, 108));
        let t = (kf - 24.0) / 84.0;
        let f0 = 440.0 * 2f32.powf((kf - 69.0) / 12.0);
        // filtro do laço: brilho cai do grave ao agudo; mais forte = mais brilho na excitação
        let cv = self.var;
        let lp_a = (0.07 + 0.3 * t - 0.1 * self.brightness + cv.escuro).clamp(0.01, 0.8);
        let lp_a = if self.realismo > 0.0 {
            // medido num D6: a queda de cada parcial depende da frequência dele, não da tecla. O
            // filtro age uma vez por volta, então na nota aguda ele tem de ser mais fraco
            let x = PERDA * sr * sr / f0 * 4f32.powf(0.5 - self.brightness);
            ((1.0 + 2.0 * x - (1.0 + 4.0 * x).sqrt()) / (2.0 * x) + cv.escuro).clamp(0.002, 0.8)
        } else {
            lp_a
        };
        // MUTE: a régua de feltro encurta o som e tira o brilho
        let mute = self.mute.clamp(0.0, 1.0);
        let lp_a = (lp_a + 0.45 * mute).min(0.92);
        // atraso total = comprimento + atraso do filtro (a/(1-a)) + passa-tudo fracionário
        let total = sr / f0 - lp_a / (1.0 - lp_a);
        let fl = total.floor().max(4.0);
        let (len, d) = if total - fl >= 0.5 { (fl as usize, total - fl) } else { (fl as usize - 1, total - fl + 1.0) };
        let frac_ap = (1.0 - d) / (1.0 + d);
        let t60 = (if self.realismo > 0.0 { 8.0 * 0.3f32.powf(t) } else { 6.0 * (0.9f32 / 6.0).powf(t) }) * 2.5f32.powf((self.sustain - 0.5) * 2.0) * (1.0 - 0.93 * mute) * cv.sustenta;
        let g = 10f32.powf(-3.0 / (t60 * f0));
        let td = 0.05 * 3f32.powf((self.damper - 0.5) * 2.0);
        let g_damped = 10f32.powf(-3.0 / (td * f0));
        // voz: a mesma tecla, senão livre, senão a mais antiga
        let idx = self
            .voices
            .iter()
            .position(|x| x.active && x.key == key)
            .or_else(|| self.voices.iter().position(|x| !x.active))
            .unwrap_or_else(|| self.voices.iter().enumerate().min_by_key(|(_, x)| x.age).map(|(i, _)| i).unwrap_or(0));
        self.clock += 1;
        // excitação: a ponta bate e prende a corda: pulso curto e brilhante, mais forte = mais curto
        let mut b2 = std::mem::take(&mut self.voices[idx].b2);
        let mut buf = std::mem::take(&mut self.voices[idx].buf);
        if buf.len() < len + 2 {
            // só se a taxa mudar ou a reserva for pequena (não acontece na thread de áudio)
            buf.resize(len + 2, 0.0);
        }
        buf[..len + 2].fill(0.0);
        let width = ((1.0 - 0.6 * v) * 0.18 + 0.02) * len as f32;
        let (width, ex) = if self.realismo > 0.0 { ((0.035 + 0.12 * (1.0 - v).powf(1.5)) * (440.0 / f0).powf(0.3) * sr / 1000.0, 2.3) } else { (width, 1.3) };
        let pos = 0.12 * len as f32;
        // a volta com REALISMO é uns 3 pontos mais curta que a reserva: a pancada não pode cair nesse pedaço
        let pos = if self.realismo > 0.0 { pos.max(5.5 + 1.5 * width).min(0.6 * len as f32) } else { pos };
        for (i, b) in buf.iter_mut().enumerate().take(len) {
            let x = (i as f32 - pos) / width.max(1.0);
            *b = (-x * x).exp() * v.powf(ex) * 0.9;
        }
        // um pouco de ruído (ataque "duro" do Clavinet)
        let mut rng = self.seed();
        let ruido = if self.realismo > 0.0 { 0.0075 * v } else { 0.05 };
        for b in buf.iter_mut().take(len) {
            *b += noise(&mut rng) * ruido * if self.realismo > 0.0 { 0.35 } else { 1.0 } * v * (0.5 + self.brightness) * cv.ruido;
        }
        let (pa, pb) = if self.realismo > 0.0 {
            let c = captador(kf);
            let l = sr / f0;
            ((l * c * (1.0 - AFASTA) * (0.5 + 0.5 * cv.cap_a)).round() as usize, (l * c * (1.0 + AFASTA) * (0.5 + 0.5 * cv.cap_b)).round() as usize)
        } else {
            ((len as f32 * (0.07 * cv.cap_a)) as usize, (len as f32 * (0.16 * cv.cap_b)) as usize)
        };
        let nl = self.noise_level * cv.ruido;
        let mut nova = Voice::default();
        if self.realismo > 0.0 {
            let r = self.realismo;
            if b2.len() < len + 10 {
                b2.resize(len + 10, 0.0);
            }
            let w0 = TAU * f0 / sr;
            // corda grave encapada: mais rígida
            let rig = -(0.6 - 0.75 * t).max(0.02) * r;
            // atraso exato de um passa-tudo de 1 polo nesta nota, em amostras
            let pd_ap = |c: f32| ((w0.sin() * (1.0 - c * c)).atan2((1.0 + c * c) * w0.cos() + 2.0 * c)) / w0;
            let pd_lp = (lp_a * w0.sin()).atan2(1.0 - lp_a * w0.cos()) / w0;
            // duas cordas do mesmo laço: a segunda até 1,2 cent mais alta, conforme a tecla
            let sorte = |k: u32| ((u32::from(key) * 2_654_435_761u32.wrapping_mul(k)) >> 16 & 255) as f32 / 255.0;
            let calc = |cents: f32| {
                let tt = (sr / (f0 * 2f32.powf(cents / 1200.0)) - pd_lp - 2.0 * pd_ap(rig)).max(5.2);
                let l = (tt - 0.5).floor();
                let mut c = (1.0 - (tt - l)) / (1.0 + (tt - l));
                for _ in 0..4 {
                    // acerta o passa-tudo na frequência da nota (nas agudas a conta simples erra)
                    c = (c + (pd_ap(c) - (tt - l)) * 0.4).clamp(-0.5, 0.5);
                }
                (l as usize, c)
            };
            let (l1, c1) = calc(0.0);
            let (l2, c2) = calc((0.5 + 0.7 * sorte(3)) * r);
            let ciclo = 1.0 / f0;
            nova.len = l1.min(len + 1);
            nova.frac_ap = c1;
            // cai depressa no começo e devagar depois: a soma dos dois planos
            nova.g = 10f32.powf(-3.0 * ciclo / (t60 * (1.0 - 0.45 * r)));
            nova.g2 = 10f32.powf(-3.0 * ciclo / (t60 * (1.0 + 0.5 * r)));
            nova.len2 = l2.min(len + 1);
            nova.frac2 = c2;
            nova.rig = rig;
            let vol = 1.0 + 0.12 * r * (sorte(7) - 0.5);
            // a ponta de borracha não bate sempre igual
            let agora = 1.0 + 0.1 * r * noise(&mut rng);
            for i in 0..len {
                b2[i] = buf[i] * 0.38 * r * vol * agora;
                buf[i] *= vol * (1.0 - 0.1 * r);
            }
            b2[len..].fill(0.0);
            nova.bate = [0.0, 165.0 + 60.0 * sorte(5), 0.05 * v * v.sqrt() * r * 2.0 * nl, (-1.0 / (0.011 * sr)).exp()];
            nova.bate[1] /= sr;
            nova.ruido_a = 1.0 - (-TAU * (900.0 + 2600.0 * v) / sr).exp();
        }
        let (nova_len, nova_ap, nova_g) = (nova.len, nova.frac_ap, nova.g);
        let vc = &mut self.voices[idx];
        *vc = Voice {
            active: true,
            key,
            held: true,
            sustained: false,
            buf,
            blen: len + 2,
            w: 0,
            len,
            frac_ap,
            lp_a,
            g,
            g_damped,
            pick_a: pa.max(1),
            pick_b: pb.max(2),
            age: self.clock,
            click: 0.02 * v * 2.0 * nl,
            click_mul: (-1.0 / (0.002 * sr)).exp(),
            rng,
            b2,
            vol: 1.0,
            ..nova
        };
        if self.realismo > 0.0 {
            // os campos que o REALISMO muda voltam por cima
            vc.len = nova_len;
            vc.frac_ap = nova_ap;
            vc.g = nova_g;
            // a pancada curta deixa o grave mais fraco: devolve o volume por tecla e por força de antes
            vc.vol = 10f32.powf((11.0 - 0.136 * (kf - 28.0)) / 20.0) * v.powf(0.6);
        }
    }

    fn damp(&mut self, i: usize) {
        let nl = self.noise_level;
        let sr = self.sr;
        let r = self.realismo;
        let v = &mut self.voices[i];
        v.damping = true;
        v.held = false;
        v.sustained = false;
        // soltura: a lã encosta (som curto)
        v.click = v.click.max(0.006 * 2.0 * nl);
        v.click_mul = (-1.0 / (0.004 * sr)).exp();
        if r > 0.0 {
            // a corda descola da bigorna e soa inteira, com a lã: um "tchk" mais grave que a nota
            let f = (440.0 * 2f32.powf((f32::from(v.key) - 69.0) / 12.0) * 0.62).clamp(70.0, 900.0);
            v.bate = [0.0, f / sr, 0.022 * r * 2.0 * nl, (-1.0 / (0.016 * sr)).exp()];
            v.click = v.click.max(0.014 * 2.0 * nl * r);
            v.click_mul = (-1.0 / (0.009 * sr)).exp();
        }
    }

    pub fn note_off(&mut self, key: u8) {
        for i in 0..self.voices.len() {
            if self.voices[i].active && self.voices[i].key == key && self.voices[i].held {
                if self.pedal {
                    self.voices[i].held = false;
                    self.voices[i].sustained = true;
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
                        if self.voices[i].sustained {
                            self.damp(i);
                        }
                    }
                }
                self.pedal = down;
            }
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

    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if !self.voices.iter().any(|v| v.active) && self.hp[1].abs() < 1e-9 && self.fal_hp[1].abs() < 1e-9 && self.fal_lp.abs() < 1e-9 {
            return;
        }
        let mut done = 0;
        while done < n {
            let m = (n - done).min(256);
            let mut bus = [0f32; 256];
            self.render_chunk(&mut bus[..m]);
            for i in 0..m {
                left[done + i] += bus[i];
                right[done + i] += bus[i];
            }
            done += m;
        }
    }

    fn render_chunk(&mut self, out: &mut [f32]) {
        let n = out.len();
        let pickup = self.pickup;
        let drive = 1.0 + 6.0 * self.drive * self.var.sat;
        let real = self.realismo;
        for v in self.voices.iter_mut().filter(|v| v.active) {
            let len = v.len;
            let blen = v.blen;
            for o_i in out.iter_mut().take(n) {
                // laço: leitura no fim da corda, passa-baixas, passa-tudo (afinação fina), ganho
                let r = (v.w + blen - len) % blen;
                let x = v.buf[r];
                v.lp = x + (v.lp - x) * v.lp_a;
                let ent = if real > 0.0 { rigidez(v.rig, &mut v.rz[0], v.lp) } else { v.lp };
                let ap = v.frac_ap * ent + v.ap_x1 - v.frac_ap * v.ap_y1;
                v.ap_x1 = ent;
                v.ap_y1 = ap;
                let g = if v.damping { v.g_damped } else { v.g };
                let y = ap * g;
                v.buf[v.w] = if y.abs() < 1e-20 { 0.0 } else { y };
                // captadores perto do cavalete: diferença entre dois pontos da corda
                let at = |d: usize| v.buf[(v.w + blen - d.min(blen - 1)) % blen];
                // no REALISMO os dois leem a mesma corda parada, centrados no mesmo instante
                let ce = if real > 0.0 { (v.pick_b - v.pick_a.min(v.pick_b)) / 2 } else { 0 };
                let a = if real > 0.0 { at(ce) - at(ce + v.pick_a) } else { y - at(v.pick_a) };
                let b = y - at(v.pick_b);
                let mut o = match pickup {
                    0 => b,
                    1 => a * 1.6,
                    3 => (b - a) * 1.4,
                    _ => a + b,
                };
                if real > 0.0 && v.len2 > 0 {
                    let x = v.b2[(v.w2 + blen - v.len2) % blen];
                    v.lp2 = x + (v.lp2 - x) * v.lp_a;
                    let e = rigidez(v.rig, &mut v.rz[1], v.lp2);
                    let ap = v.frac2 * e + v.ap2[0] - v.frac2 * v.ap2[1];
                    v.ap2 = [e, ap];
                    let y2 = ap * if v.damping { v.g_damped } else { v.g2 };
                    v.b2[v.w2] = if y2.abs() < 1e-20 { 0.0 } else { y2 };
                    let at = |d: usize| v.b2[(v.w2 + blen - d.min(blen - 1)) % blen];
                    let (a, b) = (at(ce) - at(ce + v.pick_a), y2 - at(v.pick_b));
                    o += match pickup {
                        0 => b,
                        1 => a * 1.6,
                        3 => (b - a) * 1.4,
                        _ => a + b,
                    };
                    v.w2 = (v.w2 + 1) % blen;
                    // a corda anda perto do ímã: a volta de cima e a de baixo não são iguais
                    o += 0.45 * real * o * o;
                    if v.bate[2] > 1e-6 {
                        v.bate[0] = (v.bate[0] + v.bate[1]).fract();
                        o += (TAU * v.bate[0]).sin() * v.bate[2];
                        v.bate[2] *= v.bate[3];
                    }
                }
                v.w = (v.w + 1) % blen;
                if v.click > 1e-6 {
                    let mut c = noise(&mut v.rng) * v.click;
                    if real > 0.0 && v.ruido_a > 0.0 {
                        v.ruido_lp += (c - v.ruido_lp) * v.ruido_a;
                        c = v.ruido_lp * 1.6;
                    }
                    o += c;
                    v.click *= v.click_mul;
                }
                // captador magnético: leve saturação
                *o_i += (o * drive).ftanh() / drive * 0.6 * v.vol;
                // silêncio contado amostra a amostra: a voz desliga na mesma amostra com qualquer bloco
                if y.abs() < 1e-5 && v.click < 1e-6 {
                    v.quiet += 1;
                    if v.quiet >= QUIET_AMOSTRAS {
                        v.active = false;
                        break;
                    }
                } else {
                    v.quiet = 0;
                }
            }
        }
        // corta graves abaixo de ~40 Hz (como a saída do D6)
        let k = 1.0 - TAU * 40.0 / self.sr;
        for o in out.iter_mut() {
            let x = *o;
            let y = x - self.hp[0] + k * self.hp[1];
            self.hp = [x, if y.abs() < 1e-20 { 0.0 } else { y }];
            let mut y = y;
            if real > 0.0 {
                let (k, z) = (self.bob, &mut self.bob_z);
                let v = k[0] * y + z[0];
                z[0] = k[1] * y - k[3] * v + z[1];
                z[1] = k[2] * y - k[4] * v;
                y += (v * 0.85 - y) * real;
            }
            // chaves de tom (em série, como no D6)
            for k in 0..4 {
                if !self.tone[k] {
                    continue;
                }
                let c = self.tone_f[k];
                let z = &mut self.tone_z[k];
                let v = c[0] * y + z[0];
                z[0] = c[1] * y - c[3] * v + z[1];
                z[1] = c[2] * y - c[4] * v;
                y = v * if k == 0 { 1.6 } else { 1.0 };
            }
            if self.fal_hp_a > 0.0 {
                let h = y - self.fal_hp[0] + self.fal_hp_a * self.fal_hp[1];
                self.fal_hp = [y, if h.abs() < 1e-20 { 0.0 } else { h }];
                y = h;
            }
            if self.fal_lp_a > 0.0 {
                self.fal_lp = y + (self.fal_lp - y) * self.fal_lp_a;
                if self.fal_lp.abs() < 1e-20 {
                    self.fal_lp = 0.0;
                }
                y = self.fal_lp;
            }
            *o = y * self.var.nivel;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn render(c: &mut KvClav, n: usize) -> Vec<f32> {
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
    #[test]
    fn realismo_afinado_e_a_nota_acaba() {
        for key in [29u8, 40, 52, 64, 76, 88] {
            let mut c = KvClav::new(SR);
            c.realismo = 1.0;
            c.note_on(key, 100);
            render(&mut c, 4800);
            let x = render(&mut c, 48_000 / 3);
            let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
            let j: Vec<f32> = x.iter().enumerate().map(|(i, v)| v * (0.5 - 0.5 * (TAU * i as f32 / x.len() as f32).cos())).collect();
            let c_max: i32 = (-30..=30).max_by(|a, b| mag(&j, f0 * 2f32.powf(*a as f32 / 1200.0)).total_cmp(&mag(&j, f0 * 2f32.powf(*b as f32 / 1200.0)))).unwrap();
            assert!(c_max.abs() <= 6, "tecla {key}: {c_max} cents");
            c.note_off(key);
            render(&mut c, 48_000);
            assert_eq!(c.active_voices(), 0, "tecla {key} não parou");
        }
    }

    #[test]
    fn realismo_segue_as_medidas_do_d6() {
        let nota = |key: u8| {
            let mut c = KvClav::new(SR);
            c.realismo = 1.0;
            c.drive = 0.0;
            c.note_on(key, 100);
            render(&mut c, 48_000)
        };
        let f = |key: u8| 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
        // Sib 4: o captador fica a 1/4 da corda e o 4º parcial quase some (-34 dB na gravação)
        let x = &nota(70)[2400..12_000];
        let (p2, p4) = (mag(x, 2.0 * f(70)), mag(x, 4.0 * f(70)));
        assert!(p4 < p2 * 0.15, "{p2} {p4}");
        // Mi 6: a fundamental ainda soa depois de 0,8 s (T60 de 2 a 3 s; antes era 1 s)
        let x = nota(88);
        let (a, b) = (mag(&x[4800..9600], f(88)), mag(&x[38_400..43_200], f(88)));
        assert!(b > a * 0.05, "{a} {b}");
    }

    #[test]
    fn realismo_toca_em_todas_as_teclas_modelos_e_taxas() {
        for sr in [44_100.0, 96_000.0] {
            for v in &CLAV_VARIANTES {
                let mut c = KvClav::new(sr);
                c.realismo = 1.0;
                c.set_variant(*v);
                for key in (24u8..=108).step_by(3) {
                    for (forca, mute, brilho) in [(127u8, 0.0, 1.0), (20, 1.0, 0.0)] {
                        (c.mute, c.brightness) = (mute, brilho);
                        c.note_on(key, forca);
                        let x = render(&mut c, 2400);
                        let pico = x.iter().fold(0f32, |a, v| a.max(v.abs()));
                        assert!(pico.is_finite() && pico < 1.5 && pico > 1e-4, "{} {sr} tecla {key} força {forca}: {pico}", v.nome);
                        c.note_off(key);
                        render(&mut c, 9600);
                    }
                }
            }
        }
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
    fn in_tune_and_bright() {
        for key in [36u8, 48, 60, 72, 84] {
            let mut c = KvClav::new(SR);
            c.note_on(key, 100);
            let x = render(&mut c, 24_000);
            let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
            let seg = &x[2400..];
            let at = mag(seg, f0) + mag(seg, 2.0 * f0);
            let off = mag(seg, f0 * 2f32.powf(0.5 / 12.0)) + mag(seg, 2.0 * f0 * 2f32.powf(0.5 / 12.0));
            assert!(at > off * 5.0, "{key}: {at} {off}");
            assert!(x.iter().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn release_mutes_fast() {
        let mut c = KvClav::new(SR);
        c.note_on(60, 110);
        render(&mut c, 9600);
        let held = rms(&render(&mut c, 2400));
        c.note_off(60);
        render(&mut c, 4800);
        let after = rms(&render(&mut c, 2400));
        assert!(held > 0.005 && after < held * 0.05, "{held} {after}");
        render(&mut c, 24_000);
        assert_eq!(c.active_voices(), 0);
    }

    #[test]
    fn pickups_change_tone_and_stay_finite() {
        let mut lv = vec![];
        for p in 0..4u8 {
            let mut c = KvClav::new(SR);
            c.pickup = p;
            for k in [40u8, 52, 59, 64, 71] {
                c.note_on(k, 127);
            }
            let x = render(&mut c, 12_000);
            assert!(x.iter().all(|v| v.is_finite()));
            let pk = x.iter().fold(0f32, |a, v| a.max(v.abs()));
            assert!(pk < 3.0 && pk > 0.01, "{p}: {pk}");
            lv.push(rms(&x));
        }
        assert!((lv[0] - lv[3]).abs() > 1e-4);
    }

    #[test]
    fn modelos_mudam_o_som() {
        let toca = |v: ClavVar| {
            let mut c = KvClav::new(SR);
            c.set_variant(v);
            for k in [40u8, 52, 64] {
                c.note_on(k, 120);
            }
            render(&mut c, 12_000)
        };
        let base = toca(CLAV_NEUTRA);
        for v in &CLAV_VARIANTES[1..] {
            let x = toca(*v);
            assert!(x.iter().all(|s| s.is_finite()), "{}", v.nome);
            let d = x.iter().zip(&base).map(|(a, b)| (a - b).abs()).fold(0f32, f32::max);
            assert!(d > 1e-3, "{} igual ao D6", v.nome);
        }
    }

    #[test]
    fn tone_switches_and_mute() {
        let hf = |tone: [bool; 4], mute: f32| {
            let mut c = KvClav::new(SR);
            c.tone = tone;
            c.mute = mute;
            c.note_on(48, 110);
            let x = render(&mut c, 24_000);
            let d: f32 = x.windows(2).map(|w| (w[1] - w[0]).powi(2)).sum::<f32>();
            (d.sqrt() / rms(&x).max(1e-9) / x.len() as f32, rms(&x[12_000..]))
        };
        let (open, tail) = hf([false; 4], 0.0);
        let (soft, _) = hf([false, false, false, true], 0.0);
        let (brill, _) = hf([true, false, false, false], 0.0);
        let (_, muted) = hf([false; 4], 1.0);
        assert!(soft < open * 0.8 && brill > open * 1.1, "{soft} {open} {brill}");
        assert!(muted < tail * 0.3, "{muted} {tail}");
    }

}
