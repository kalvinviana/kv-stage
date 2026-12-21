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
}

impl KvClav {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sr: sample_rate,
            // a nota mais grave (tecla 24, 32,7 Hz) é a corda mais longa
            voices: (0..MAX_VOICES).map(|_| Voice { buf: vec![0.0; (sample_rate / 32.0) as usize + 8], ..Default::default() }).collect(),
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
        // MUTE: a régua de feltro encurta o som e tira o brilho
        let mute = self.mute.clamp(0.0, 1.0);
        let lp_a = (lp_a + 0.45 * mute).min(0.92);
        // atraso total = comprimento + atraso do filtro (a/(1-a)) + passa-tudo fracionário
        let total = sr / f0 - lp_a / (1.0 - lp_a);
        let fl = total.floor().max(4.0);
        let (len, d) = if total - fl >= 0.5 { (fl as usize, total - fl) } else { (fl as usize - 1, total - fl + 1.0) };
        let frac_ap = (1.0 - d) / (1.0 + d);
        let t60 = (6.0 * (0.9f32 / 6.0).powf(t)) * 2.5f32.powf((self.sustain - 0.5) * 2.0) * (1.0 - 0.93 * mute) * cv.sustenta;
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
        let mut buf = std::mem::take(&mut self.voices[idx].buf);
        if buf.len() < len + 2 {
            // só se a taxa mudar ou a reserva for pequena (não acontece na thread de áudio)
            buf.resize(len + 2, 0.0);
        }
        buf[..len + 2].fill(0.0);
        let width = ((1.0 - 0.6 * v) * 0.18 + 0.02) * len as f32;
        let pos = 0.12 * len as f32;
        for (i, b) in buf.iter_mut().enumerate().take(len) {
            let x = (i as f32 - pos) / width.max(1.0);
            *b = (-x * x).exp() * v.powf(1.3) * 0.9;
        }
        // um pouco de ruído (ataque "duro" do Clavinet)
        let mut rng = self.seed();
        for b in buf.iter_mut().take(len) {
            *b += noise(&mut rng) * 0.05 * v * (0.5 + self.brightness) * cv.ruido;
        }
        let (pa, pb) = ((len as f32 * (0.07 * cv.cap_a)) as usize, (len as f32 * (0.16 * cv.cap_b)) as usize);
        let nl = self.noise_level * cv.ruido;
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
            ..Default::default()
        };
    }

    fn damp(&mut self, i: usize) {
        let nl = self.noise_level;
        let sr = self.sr;
        let v = &mut self.voices[i];
        v.damping = true;
        v.held = false;
        v.sustained = false;
        // soltura: a lã encosta (som curto)
        v.click = v.click.max(0.006 * 2.0 * nl);
        v.click_mul = (-1.0 / (0.004 * sr)).exp();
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
        for v in self.voices.iter_mut().filter(|v| v.active) {
            let len = v.len;
            let blen = v.blen;
            for o_i in out.iter_mut().take(n) {
                // laço: leitura no fim da corda, passa-baixas, passa-tudo (afinação fina), ganho
                let r = (v.w + blen - len) % blen;
                let x = v.buf[r];
                v.lp = x + (v.lp - x) * v.lp_a;
                let ap = v.frac_ap * v.lp + v.ap_x1 - v.frac_ap * v.ap_y1;
                v.ap_x1 = v.lp;
                v.ap_y1 = ap;
                let g = if v.damping { v.g_damped } else { v.g };
                let y = ap * g;
                v.buf[v.w] = if y.abs() < 1e-20 { 0.0 } else { y };
                // captadores perto do cavalete: diferença entre dois pontos da corda
                let at = |d: usize| v.buf[(v.w + blen - d.min(blen - 1)) % blen];
                let a = y - at(v.pick_a);
                let b = y - at(v.pick_b);
                let mut o = match pickup {
                    0 => b,
                    1 => a * 1.6,
                    3 => (b - a) * 1.4,
                    _ => a + b,
                };
                v.w = (v.w + 1) % blen;
                if v.click > 1e-6 {
                    o += noise(&mut v.rng) * v.click;
                    v.click *= v.click_mul;
                }
                // captador magnético: leve saturação
                *o_i += (o * drive).ftanh() / drive * 0.6;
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
