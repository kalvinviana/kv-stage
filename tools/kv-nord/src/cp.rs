//! Pianos elétricos de cordas Yamaha CP-70 e CP-80 modelados (síntese modal, sem amostras).
//!
//! São pianos de cauda de verdade, em miniatura: o martelo de feltro bate num par de cordas
//! (bicorde) que vibra nos seus parciais, levemente inarmônicos porque a corda é curta e dura.
//! Não há tampo harmônico: um captador piezoelétrico embaixo do cavalete lê a força que as
//! cordas fazem nele. Por isso o som é direto, brilhante e "nasal", com pouco grave de
//! verdade, ataque marcado e cauda mais curta que a de um piano acústico.
//!
//! - Parciais da corda dura: f_n = n·f0·√(1 + B·n²) (B maior nas cordas curtas do CP-70).
//! - Martelo: batida a 1/8 da corda (sen(nπ/8) some o 8º parcial) e feltro que filtra os
//!   agudos (mais forte = feltro mais duro = mais brilho).
//! - Bicorde: as duas cordas um pouco desafinadas dão o batimento e o decaimento em dois
//!   tempos (som "pronto" que cai depressa e a cauda que fica).
//! - Piezo + pré: corta o grave, realça os médios (o "nasal" do CP), tira o topo.
//! - CP-80: 88 teclas, cordas mais longas, mais grave e sustentação; CP-70: 73 teclas,
//!   cordas mais curtas, mais inarmônico e mais nasal.
//!
//! Uma voz por tecla: tocar de novo a mesma tecla bate nas cordas que ainda vibram.

use crate::piano::Biquad;
use std::f32::consts::{PI, TAU};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CpModel {
    Cp70,
    Cp80,
}

/// parciais por corda (no máximo; os agudos usam menos, até ~12 kHz)
const MAX_PARTIALS: usize = 24;
/// parciais que ganham a segunda corda (batimento e decaimento em dois tempos)
const PAIRED: usize = 8;
const NRES: usize = MAX_PARTIALS + PAIRED;

#[derive(Clone, Copy, Default)]
struct Voice {
    active: bool,
    held: bool,
    sustained: bool,
    n: usize,
    a1: [f32; NRES],
    a2: [f32; NRES],
    y1: [f32; NRES],
    y2: [f32; NRES],
    /// estimativa da amplitude de cada ressonador (para parar os que já sumiram)
    amp: [f32; NRES],
    /// decaimento por bloco de 256 amostras
    blk: [f32; NRES],
    freq: [f32; NRES],
    t60: [f32; NRES],
    noise: f32,
    noise_mul: f32,
    thump: f32,
    thump_mul: f32,
    thump_ph: f32,
    thump_w: f32,
}

/// Variações fixas de cada tecla (o instrumento real não é perfeito): número pseudoaleatório.
fn key_rand(key: u8, salt: u32) -> f32 {
    let mut x = u32::from(key).wrapping_mul(2_246_822_519) ^ salt.wrapping_mul(0x85EB_CA6B);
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
    /// EDITAR (0,5 = original)
    /// dureza do feltro do martelo (brilho)
    pub hardness: f32,
    /// saturação do pré do piezo
    pub bark: f32,
    /// presença do captador (médios/agudos do piezo)
    pub pickup: f32,
    /// realce do ataque (os parciais altos no começo da nota)
    pub bell: f32,
    pub sustain: f32,
    /// desafinação entre as duas cordas de cada nota
    pub beat: f32,
    pub damper: f32,
    pub noise_level: f32,
    pub variation: f32,
    pre: [Biquad; 4],
    eq: [Biquad; 2],
    eq_on: bool,
    dc: [f32; 2],
}

impl KvCp {
    pub fn new(sample_rate: f32) -> Self {
        let mut c = Self {
            sr: sample_rate,
            model: CpModel::Cp80,
            voices: vec![Voice::default(); 128],
            pedal: false,
            rng: 0xC970_0080,
            hardness: 0.5,
            bark: 0.5,
            pickup: 0.5,
            bell: 0.5,
            sustain: 0.5,
            beat: 0.5,
            damper: 0.5,
            noise_level: 0.5,
            variation: 0.5,
            pre: [Biquad::flat(); 4],
            eq: [Biquad::flat(); 2],
            eq_on: false,
            dc: [0.0; 2],
        };
        c.set_model(CpModel::Cp80);
        c
    }

    pub fn set_model(&mut self, m: CpModel) {
        self.model = m;
        self.update_pre();
    }

    /// Recalcula o pré do piezo (chamar quando o modelo ou o CAPTADOR mudam).
    pub fn update_pre(&mut self) {
        let sr = self.sr;
        let p = (self.pickup - 0.5) * 2.0; // -1..1
        // piezo: quase nada de grave abaixo do corte; médios realçados; topo cortado
        let (hp, nasal_f, nasal_db, pres_db, lp) = match self.model {
            CpModel::Cp70 => (95.0, 1100.0, 4.5, 2.0, 8500.0),
            CpModel::Cp80 => (65.0, 1300.0, 3.0, 3.0, 9500.0),
        };
        self.pre = [
            Biquad::highpass(sr, hp, 0.75),
            Biquad::peak(sr, nasal_f, nasal_db + 2.0 * p, 0.9),
            Biquad::peak(sr, 2800.0, pres_db + 3.0 * p, 1.1),
            Biquad::lowpass(sr, lp * 1.25f32.powf(p), 0.7),
        ];
    }

    /// Graves (200 Hz) e agudos (3 kHz) em dB.
    pub fn set_eq(&mut self, bass: f32, treble: f32) {
        self.eq = [Biquad::shelf(self.sr, 200.0, bass, false), Biquad::shelf(self.sr, 3000.0, treble, true)];
        self.eq_on = bass.abs() > 0.05 || treble.abs() > 0.05;
    }

    fn rand(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    fn coefs(f: f32, t60: f32, sr: f32) -> (f32, f32, f32) {
        let w = TAU * f / sr;
        let r = (-6.907_755 / (t60.max(0.002) * sr)).exp();
        (2.0 * r * w.cos(), -r * r, r)
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(key);
        }
        let sr = self.sr;
        let k = key.clamp(21, 108);
        let kf = f32::from(k);
        let t = (kf - 21.0) / 87.0; // 0 grave .. 1 agudo
        let v = f32::from(velocity.clamp(1, 127)) / 127.0;
        let var = 2.0 * self.variation;
        let cp70 = self.model == CpModel::Cp70;
        let f0 = 440.0 * 2f32.powf((kf - 69.0) / 12.0) * (1.0 + 0.0006 * var * key_rand(k, 1));
        // inarmonicidade: cresce no agudo e nos bordões curtos do grave
        let b_mid = if cp70 { 3.2e-4 } else { 2.0e-4 };
        let b_bass = if cp70 { 2.5e-3 } else { 1.0e-3 };
        let inh = b_mid * (0.085 * (kf - 60.0)).exp() + b_bass * (-0.11 * (kf - 21.0)).exp();
        let norm = (1.0 + inh).sqrt();
        // sustentação: cordas curtas, sem tampo (o CP-80 sustenta mais)
        let sus = 2.5f32.powf((self.sustain - 0.5) * 2.0);
        let base_t60 = if cp70 { 11.0 * (1.1f32 / 11.0).powf(t) } else { 15.0 * (1.4f32 / 15.0).powf(t) } * sus;
        // feltro: corte do martelo sobe com a força, com a dureza e no agudo
        let hard = self.hardness;
        let fc = (280.0 + 3200.0 * v.powf(2.0)) * 2f32.powf((hard - 0.5) * 2.0) * (1.0 + 2.0 * t);
        let strike = 1.0 / 8.0 + 0.004 * var * key_rand(k, 2);
        let fmax = (sr * 0.45).min(12_000.0);
        let det_cents = 1.6 * self.beat * (0.6 + 0.4 * var * key_rand(k, 3).abs()) + 0.15;
        let det = 2f32.powf(det_cents / 1200.0);
        let level = v.powf(1.35);
        let vc = &mut self.voices[k as usize];
        let was_active = vc.active;
        if !was_active {
            *vc = Voice::default();
        }
        vc.active = true;
        vc.held = true;
        vc.sustained = false;
        let mut n = 0;
        // grave tem só uma corda (bordão): a segunda corda entra a partir de ~Fá1
        let pair = if kf >= 41.0 { 1.0 } else { 0.0 };
        let bell = 2.0 * self.bell;
        for p in 0..MAX_PARTIALS {
            let h = (p + 1) as f32;
            let f = f0 * h * (1.0 + inh * h * h).sqrt() / norm;
            if f > fmax {
                break;
            }
            // perdas crescem com a frequência (ar + atrito interno)
            let t60 = base_t60 / (1.0 + f / 1800.0 + (f / 5000.0).powi(2));
            // ponto de batida, feltro (passa-baixas de 2ª ordem) e força no cavalete
            let felt = 1.0 / (1.0 + (f / fc).powi(2));
            // h^-0,25: o cavalete pesado deixa passar menos os parciais altos
            let mut a = (PI * h * strike).sin().abs() * felt * h.powf(-0.25);
            // SINO: um pouco mais (ou menos) dos parciais altos no ataque
            a *= 1.0 + (bell - 1.0) * (h / 6.0).min(1.0) * 0.8;
            let g = a * level * (1.0 + 0.08 * var * key_rand(k, 10 + p as u32));
            let (a1, a2, r) = Self::coefs(f, if p < PAIRED && pair > 0.0 { t60 * 0.55 } else { t60 }, sr);
            vc.a1[n] = a1;
            vc.a2[n] = a2;
            vc.blk[n] = r.powi(256);
            vc.freq[n] = f;
            vc.t60[n] = if p < PAIRED && pair > 0.0 { t60 * 0.55 } else { t60 };
            // impulso: entra como velocidade (o estado anterior continua: re-batida)
            let s = (TAU * f / sr).sin();
            let gi = g * if p < PAIRED && pair > 0.0 { 0.55 } else { 1.0 };
            vc.y1[n] += gi * s;
            vc.amp[n] = (vc.amp[n] + gi).min(10.0);
            n += 1;
            if p < PAIRED && pair > 0.0 {
                // segunda corda: um pouco mais aguda, cauda mais longa
                let f2 = f * det;
                let t2 = t60 * 1.5;
                let (a1, a2, r) = Self::coefs(f2, t2, sr);
                let j = MAX_PARTIALS + p;
                vc.a1[j] = a1;
                vc.a2[j] = a2;
                vc.blk[j] = r.powi(256);
                vc.freq[j] = f2;
                vc.t60[j] = t2;
                let s = (TAU * f2 / sr).sin();
                vc.y1[j] += g * 0.45 * s;
                vc.amp[j] = (vc.amp[j] + g * 0.45).min(10.0);
            }
        }
        // ressonadores acima de n não existem nesta tecla
        for j in n..MAX_PARTIALS {
            vc.amp[j] = 0.0;
        }
        if pair == 0.0 {
            for j in MAX_PARTIALS..NRES {
                vc.amp[j] = 0.0;
            }
        }
        vc.n = n;
        // batida do martelo e da mecânica: ruído curto + "tum" grave
        let nl = 2.0 * self.noise_level;
        vc.noise = 0.012 * v * v * nl;
        vc.noise_mul = (-1.0 / (0.003 * sr)).exp();
        vc.thump = 0.02 * v * nl;
        vc.thump_mul = (-1.0 / (0.012 * sr)).exp();
        vc.thump_ph = 0.0;
        vc.thump_w = TAU * 140.0 / sr;
    }

    fn damp(&mut self, key: u8) {
        let sr = self.sr;
        let kf = f32::from(key.clamp(21, 108));
        let t = (kf - 21.0) / 87.0;
        // as últimas ~1,5 oitavas não têm abafador (como num piano de cauda)
        if kf >= 89.0 {
            let v = &mut self.voices[key as usize];
            v.held = false;
            v.sustained = false;
            return;
        }
        let td = (0.35 - 0.25 * t) * 3f32.powf((self.damper - 0.5) * 2.0);
        let nl = 2.0 * self.noise_level;
        let vc = &mut self.voices[key as usize];
        if !vc.active {
            return;
        }
        vc.held = false;
        vc.sustained = false;
        for j in 0..NRES {
            if vc.amp[j] > 0.0 {
                let tt = td.min(vc.t60[j]);
                let (a1, a2, r) = Self::coefs(vc.freq[j], tt, sr);
                vc.a1[j] = a1;
                vc.a2[j] = a2;
                vc.blk[j] = r.powi(256);
                vc.t60[j] = tt;
            }
        }
        // feltro encostando
        vc.noise = vc.noise.max(0.002 * nl);
        vc.noise_mul = (-1.0 / (0.01 * sr)).exp();
    }

    pub fn note_off(&mut self, key: u8) {
        let k = key & 127;
        let v = &mut self.voices[k as usize];
        if !v.active || !v.held {
            return;
        }
        v.held = false;
        if self.pedal {
            v.sustained = true;
        } else {
            self.damp(k);
        }
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        match number {
            64 => {
                let down = value >= 64;
                if self.pedal && !down {
                    for k in 0..128u8 {
                        let v = &self.voices[k as usize];
                        if v.active && v.sustained && !v.held {
                            self.damp(k);
                        }
                    }
                }
                self.pedal = down;
            }
            120 | 123 => {
                for k in 0..128u8 {
                    if self.voices[k as usize].active {
                        self.damp(k);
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
        let mut done = 0;
        while done < n {
            let m = (n - done).min(256);
            let mut bus = [0f32; 256];
            let mut nz = [0f32; 256];
            let need_noise = self.voices.iter().any(|v| v.active && v.noise > 1e-6);
            if need_noise {
                for x in nz[..m].iter_mut() {
                    *x = self.rand();
                }
            }
            for v in self.voices.iter_mut().filter(|v| v.active) {
                let mut alive = false;
                for j in 0..NRES {
                    if v.amp[j] < 1e-6 {
                        continue;
                    }
                    alive = true;
                    let (a1, a2) = (v.a1[j], v.a2[j]);
                    let (mut y1, mut y2) = (v.y1[j], v.y2[j]);
                    for o in bus[..m].iter_mut() {
                        let y = a1 * y1 + a2 * y2;
                        y2 = y1;
                        y1 = y;
                        *o += y;
                    }
                    v.y1[j] = y1;
                    v.y2[j] = y2;
                    v.amp[j] *= v.blk[j];
                    if v.amp[j] < 1e-6 {
                        v.y1[j] = 0.0;
                        v.y2[j] = 0.0;
                        v.amp[j] = 0.0;
                    }
                }
                if v.noise > 1e-6 || v.thump > 1e-6 {
                    alive = true;
                    for (i, o) in bus[..m].iter_mut().enumerate() {
                        *o += nz[i] * v.noise + v.thump * v.thump_ph.sin();
                        v.noise *= v.noise_mul;
                        v.thump *= v.thump_mul;
                        v.thump_ph += v.thump_w;
                    }
                    if v.noise <= 1e-6 {
                        v.noise = 0.0;
                    }
                    if v.thump <= 1e-6 {
                        v.thump = 0.0;
                    }
                }
                if !alive {
                    v.active = false;
                }
            }
            // pré do piezo, rosnado (saturação leve, assimétrica) e EQ
            let drive = 1.0 + 3.0 * self.bark * self.bark;
            let bias = 0.12 * self.bark;
            let b0 = bias.tanh();
            let k_dc = 1.0 - TAU * 15.0 / self.sr;
            for i in 0..m {
                let mut x = bus[i] * 0.085;
                for f in self.pre.iter_mut() {
                    x = f.run(0, x);
                }
                x = ((x * drive + bias).tanh() - b0) / drive;
                let y = x - self.dc[0] + k_dc * self.dc[1];
                self.dc = [x, if y.abs() < 1e-20 { 0.0 } else { y }];
                let mut o = y * 1.1;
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
    fn in_tune_across_keyboard() {
        for m in [CpModel::Cp70, CpModel::Cp80] {
            for key in [36u8, 48, 60, 72, 84, 96] {
                let mut c = KvCp::new(SR);
                c.set_model(m);
                c.note_on(key, 90);
                let x = render(&mut c, 48_000);
                let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
                let seg = &x[4800..];
                let at = mag(seg, f0) + mag(seg, 2.0 * f0);
                let off = mag(seg, f0 * 2f32.powf(0.5 / 12.0)) + mag(seg, 2.0 * f0 * 2f32.powf(-0.5 / 12.0));
                assert!(at > off * 5.0, "{m:?} {key}: {at} {off}");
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
        assert!(bl > bs * 1.5, "{bs} {bl}");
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
        // pedal
        let mut c = KvCp::new(SR);
        c.controller(64, 127);
        c.note_on(60, 100);
        render(&mut c, 9600);
        c.note_off(60);
        let a = rms(&render(&mut c, 4800));
        render(&mut c, 14_400);
        let b = rms(&render(&mut c, 4800));
        assert!(b > a * 0.3, "{a} {b}");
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
}
