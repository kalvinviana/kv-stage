//! MOD 1 e MOD 2.

use super::*;

// ---------------------------------------------------------------- EFFECT 1

pub(super) struct Effect1 {
    pub(super) lfo: Lfo,
    pub(super) ring: Lfo,
    pub(super) svf: [Svf; 2],
    pub(super) env: f32,
    pub(super) pos: f32,
    /// temperatura do filamento de cada lâmpada (0..1)
    pub(super) lamp_t: [f32; 2],
    /// condutância de cada fotocélula (0..1)
    pub(super) ldr: [f32; 2],
    /// coeficientes que só dependem da taxa (antes um exp() por amostra cada)
    pub(super) k: E1Consts,
}

#[derive(Clone, Copy)]
pub(super) struct E1Consts {
    pub(super) env_up: f32,
    pub(super) env_down: f32,
    pub(super) wah_glide: f32,
    pub(super) heat: f32,
    pub(super) cool: f32,
    pub(super) on: f32,
    pub(super) off: f32,
}

impl E1Consts {
    pub(super) fn new(sr: f32) -> Self {
        Self {
            env_up: 1.0 - pole(sr, 300.0),
            env_down: 1.0 - pole(sr, 6.0),
            wah_glide: 1.0 - pole(sr, 40.0),
            heat: 1.0 - pole(sr, 1.0 / (TAU * 0.012)),
            cool: 1.0 - pole(sr, 1.0 / (TAU * 0.040)),
            on: 1.0 - pole(sr, 1.0 / (TAU * 0.006)),
            off: 1.0 - pole(sr, 1.0 / (TAU * 0.035)),
        }
    }
}

impl Effect1 {
    pub(super) fn new(sr: f32) -> Self {
        Self { lfo: Lfo::default(), ring: Lfo::default(), svf: [Svf::default(); 2], env: 0.0, pos: 0.0, lamp_t: [0.5; 2], ldr: [0.5; 2], k: E1Consts::new(sr) }
    }
    #[inline]
    pub(super) fn run(&mut self, t: Mod1, x: [f32; 2], rate: f32, amt: f32, bpm: f32, sr: f32) -> [f32; 2] {
        match t {
            Mod1::Off => x,
            Mod1::Tremolo => {
                let p = self.lfo.tick(rate, sr);
                // forma do trem do Rhodes: senoide um pouco "achatada" no alto
                let s = 0.5 + 0.5 * sin1(p);
                let g = 1.0 - amt * (1.0 - s * s * (3.0 - 2.0 * s));
                [x[0] * g, x[1] * g]
            }
            Mod1::AutoPan => {
                let p = self.lfo.tick(rate, sr);
                let pan = amt * sin1(p);
                let a = (pan + 1.0) * PI / 4.0;
                let (gl, gr) = (a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2);
                [x[0] * gl, x[1] * gr]
            }
            Mod1::RingMod => {
                // RATE escolhe a portadora (40 Hz .. 2,5 kHz), AMOUNT a mistura
                let norm = ((rate / 0.05).ln() / (240f32).ln()).clamp(0.0, 1.0);
                let f = 40.0 * 64f32.powf(norm);
                let c = sin1(self.ring.tick(f, sr));
                [x[0] * (1.0 - amt) + x[0] * c * amt, x[1] * (1.0 - amt) + x[1] * c * amt]
            }
            Mod1::Wah | Mod1::AutoWah => {
                let target = if t == Mod1::Wah {
                    amt
                } else {
                    let lvl = x[0].abs().max(x[1].abs());
                    let k = if lvl > self.env { self.k.env_up } else { self.k.env_down };
                    self.env += (lvl - self.env) * k;
                    (self.env * (2.0 + 30.0 * amt)).min(1.0)
                };
                self.pos += (target - self.pos) * self.k.wah_glide;
                let f = 380.0 * (2300.0f32 / 380.0).powf(self.pos);
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let (_, bp, _) = self.svf[c].run(x[c], f, 5.0, sr);
                    out[c] = bp * 1.9 + x[c] * 0.15;
                }
                out
            }
            Mod1::Lamp => {
                // Peterson: o oscilador acende uma lâmpada em cada meio ciclo; o filamento
                // aquece rápido e esfria devagar, a luz cresce ~ T³, e a fotocélula (LDR)
                // clareia rápido e "lembra" o escuro devagar. Resultado: tremolo macio,
                // lados opostos ("olho de gato") e perde profundidade acima de ~10 Hz.
                let p = self.lfo.tick(rate, sr);
                let s = sin1(p);
                let drive = [0.5 + 0.5 * s, 0.5 - 0.5 * s];
                let E1Consts { heat: k_heat, cool: k_cool, on: k_on, off: k_off, .. } = self.k;
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let target = drive[c] * drive[c];
                    let k = if target > self.lamp_t[c] { k_heat } else { k_cool };
                    self.lamp_t[c] += (target - self.lamp_t[c]) * k;
                    let light = self.lamp_t[c].clamp(0.0, 1.0).powf(1.5);
                    let k = if light > self.ldr[c] { k_on } else { k_off };
                    self.ldr[c] += (light - self.ldr[c]) * k;
                    // compensação: a fotocélula só atenua; o volume médio fica igual ao seco
                    let g = (1.0 - amt * (1.0 - self.ldr[c])) / (1.0 - 0.45 * amt);
                    out[c] = x[c] * g;
                }
                out
            }
            Mod1::Pump => {
                // "sidechain" no tempo: abaixa no começo de cada tempo e volta
                let p = self.lfo.tick(bpm.max(20.0) / 60.0, sr);
                let rec = (p * 3.2).min(1.0);
                let g = 1.0 - amt * (1.0 - rec * rec * (3.0 - 2.0 * rec));
                [x[0] * g, x[1] * g]
            }
        }
    }
}

// ---------------------------------------------------------------- EFFECT 2

pub(super) struct Effect2 {
    pub(super) d: [Delay; 2],
    pub(super) lfo: Lfo,
    pub(super) lfo2: Lfo,
    pub(super) ap: [[Ap1; 6]; 2],
    pub(super) fb: [f32; 2],
    pub(super) tone: [OnePole; 2],
    // spin
    pub(super) horn: Lfo,
    pub(super) drum: Lfo,
    pub(super) speed: f32,
    pub(super) xover: [Biquad; 4],
    pub(super) det_ph: [f32; 2],
    /// 1 - pole(9 kHz) do chorus e 1 - pole(0,7 Hz) da inércia do spin (fixos pela taxa)
    pub(super) k_chorus: f32,
    pub(super) k_spin: f32,
    /// razões de afinação do detune para o AMOUNT atual (recalculadas só quando ele muda)
    pub(super) det_amt: f32,
    pub(super) det_r: [f32; 2],
}

impl Effect2 {
    pub(super) fn new(sr: f32) -> Self {
        let n = (sr * 0.06) as usize;
        Self {
            d: [Delay::new(n), Delay::new(n)],
            lfo: Lfo::default(),
            lfo2: Lfo { phase: 0.37 },
            ap: [[Ap1::default(); 6]; 2],
            fb: [0.0; 2],
            tone: [OnePole::default(); 2],
            horn: Lfo::default(),
            drum: Lfo { phase: 0.25 },
            speed: 0.8,
            xover: [Biquad::lp(sr, 800.0, 0.707), Biquad::lp(sr, 800.0, 0.707), Biquad::hp(sr, 800.0, 0.707), Biquad::hp(sr, 800.0, 0.707)],
            det_ph: [0.0, 0.5],
            k_chorus: 1.0 - pole(sr, 9000.0),
            k_spin: 1.0 - pole(sr, 0.7),
            det_amt: f32::NAN,
            det_r: [1.0; 2],
        }
    }
    pub(super) fn clear(&mut self) {
        self.d[0].clear();
        self.d[1].clear();
        self.fb = [0.0; 2];
    }
    #[inline]
    pub(super) fn run(&mut self, t: Mod2, x: [f32; 2], rate: f32, amt: f32, sr: f32) -> [f32; 2] {
        let ms = sr / 1000.0;
        match t {
            Mod2::Off => x,
            Mod2::Chorus => {
                // BBD de dois lados: atraso ~7 ms, profundidade pelo AMOUNT
                let p = self.lfo.tick(rate, sr);
                let depth = (0.6 + 3.0 * amt) * ms;
                let center = 7.0 * ms;
                let a = self.k_chorus;
                self.d[0].push(x[0]);
                self.d[1].push(x[1]);
                let wl = self.tone[0].lp(self.d[0].read(center + depth * sin1(p)), 1.0 - a);
                let wr = self.tone[1].lp(self.d[1].read(center + depth * sin1(p + 0.25)), 1.0 - a);
                let (dg, wg) = (0.78, 0.62);
                [x[0] * dg + wl * wg, x[1] * dg + wr * wg]
            }
            Mod2::Flanger => {
                let p = self.lfo.tick(rate, sr);
                let fbk = 0.25 + 0.6 * amt;
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let m = 0.5 + 0.5 * tri1(p + c as f32 * 0.25);
                    let d = (0.25 + 4.0 * m * m) * ms;
                    let w = self.d[c].read(d);
                    self.d[c].push(x[c] + (w * fbk).ftanh() * 0.98);
                    out[c] = (x[c] + w) * 0.6;
                }
                out
            }
            Mod2::Phaser => {
                let p = self.lfo.tick(rate, sr);
                let fbk = 0.15 + 0.6 * amt;
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let m = 0.5 + 0.5 * sin1(p + c as f32 * 0.25);
                    let f = 180.0 * (2600.0f32 / 180.0).powf(m);
                    let a = ap_coef(f, sr);
                    let mut y = x[c] + self.fb[c] * fbk;
                    for s in self.ap[c].iter_mut().take(4) {
                        y = s.run(y, a);
                    }
                    self.fb[c] = flush(y);
                    out[c] = (x[c] + y) * 0.62;
                }
                out
            }
            Mod2::Vibe => {
                // Uni-Vibe: 4 estágios desiguais, lâmpada com resposta assimétrica, um pouco de pulsação
                let p = self.lfo.tick(rate, sr);
                let lamp = {
                    let s = 0.5 + 0.5 * sin1(p);
                    s.powf(1.8)
                };
                let base = 120.0 * (12.0f32).powf(lamp);
                const RATIO: [f32; 4] = [1.0, 1.9, 3.3, 5.7];
                // os dois lados usam a mesma lâmpada: coeficientes calculados uma vez
                let a = RATIO.map(|r| ap_coef(base * r, sr));
                let mut out = [0.0; 2];
                for c in 0..2 {
                    let mut y = x[c];
                    for (k, s) in self.ap[c].iter_mut().take(4).enumerate() {
                        y = s.run(y, a[k]);
                    }
                    let throb = 1.0 - 0.12 * amt * lamp;
                    out[c] = (x[c] * (1.0 - 0.5 * amt) + y * (0.5 * amt + 0.25)) * throb;
                }
                out
            }
            Mod2::Spin => {
                // alto-falante giratório: corneta (agudos, Doppler + volume) e tambor (graves)
                self.speed += (rate - self.speed) * self.k_spin;
                let ph = self.horn.tick(self.speed, sr);
                let pd = self.drum.tick(self.speed * 0.86, sr);
                let mono = 0.5 * (x[0] + x[1]);
                let lo0 = self.xover[0].run(mono);
                let lo = self.xover[1].run(lo0);
                let hi0 = self.xover[2].run(mono);
                let hi = self.xover[3].run(hi0);
                self.d[0].push(hi);
                let depth = (0.05 + 0.3 * amt) * ms;
                let hl = self.d[0].read(1.2 * ms + depth * sin1(ph));
                let hr = self.d[0].read(1.2 * ms + depth * sin1(ph + 0.25));
                let am = 0.35 + 0.35 * amt;
                let hgl = 1.0 - am * (0.5 + 0.5 * sin1(ph + 0.25));
                let hgr = 1.0 - am * (0.5 + 0.5 * sin1(ph + 0.5));
                let dgl = 1.0 - 0.3 * am * (0.5 + 0.5 * sin1(pd + 0.25));
                let dgr = 1.0 - 0.3 * am * (0.5 + 0.5 * sin1(pd + 0.5));
                [hl * hgl * 1.3 + lo * dgl, hr * hgr * 1.3 + lo * dgr]
            }
            Mod2::Detune => {
                // AMOUNT: 3 a 25 cents para cima à esquerda e para baixo à direita
                let cents = 3.0 + 22.0 * amt;
                let win = 0.03 * sr;
                if self.det_amt != amt {
                    self.det_amt = amt;
                    self.det_r = [2f32.powf(cents / 1200.0), 2f32.powf(-cents / 1200.0)];
                }
                let mut out = [0.0; 2];
                for c in 0..2 {
                    self.d[c].push(x[c]);
                    let r = self.det_r[c];
                    self.det_ph[c] = (self.det_ph[c] + (1.0 - r) / win).rem_euclid(1.0);
                    let mut w = 0.0;
                    for k in 0..2 {
                        let p = (self.det_ph[c] + 0.5 * k as f32).fract();
                        let g = (PI * p).sin();
                        w += self.d[c].read(2.0 + p * win) * g * g;
                    }
                    out[c] = x[c] * 0.75 + w * 0.6;
                }
                out
            }
            Mod2::Ensemble => {
                // três vozes (lenta + rápida) a 120°, como os ensembles de cordas
                let p1 = self.lfo.tick(rate.max(0.05) * 0.8, sr);
                let p2 = self.lfo2.tick(6.1, sr);
                let center = 9.0 * ms;
                let ds = (1.2 + 2.0 * amt) * ms;
                let df = 0.25 * ms;
                self.d[0].push(x[0]);
                self.d[1].push(x[1]);
                let mut wl = 0.0;
                let mut wr = 0.0;
                for k in 0..3 {
                    let o = k as f32 / 3.0;
                    let d = center + ds * sin1(p1 + o) + df * sin1(p2 + o);
                    let d2 = center + ds * sin1(p1 + o + 0.5) + df * sin1(p2 + o + 0.5);
                    wl += self.d[0].read(d);
                    wr += self.d[1].read(d2);
                }
                let mix = 0.35 + 0.4 * amt;
                [x[0] * (1.0 - mix * 0.6) + wl * mix * 0.45, x[1] * (1.0 - mix * 0.6) + wr * mix * 0.45]
            }
        }
    }
}
