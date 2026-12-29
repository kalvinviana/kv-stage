//! Uma nota do synth: envelope, oscilador e as contas guardadas de um bloco para o outro.

use super::*;

/// Correção das bordas dos osciladores do ANALOG e do OSC 2: desde a 0.26.0 o polyBLEP de 4
/// pontos (B-spline cúbica, `synth_engines::blep4`), que serrilha bem menos que o de 2 pontos.
#[inline]
pub(super) fn blep(t: f32, dt: f32) -> f32 {
    crate::synth_engines::blep4(t, dt)
}

#[derive(Clone, Copy, Default)]
pub(super) struct Osc {
    pub(super) ph: f32,
    pub(super) slave: f32,
    pub(super) tri: f32,
    pub(super) fb: f32,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Env {
    pub(super) v: f32,
    pub(super) stage: u8, // 0 parado, 1 ataque, 2 decaimento/sustentação, 3 soltura
}

/// Coeficientes do envelope (ataque, decaimento, soltura), calculados uma vez por quadro para
/// todas as vozes (antes eram 2 a 3 exp por voz por amostra).
#[derive(Clone, Copy)]
pub(super) struct EnvK {
    pub(super) a: f32,
    pub(super) d: f32,
    pub(super) r: f32,
    /// DECAY no máximo (45 s) = sem decaimento
    pub(super) hold: bool,
    pub(super) s: f32,
}

impl EnvK {
    #[inline]
    pub(super) fn new(a: f32, d: f32, s: f32, r: f32, sr: f32) -> Self {
        Self {
            a: 1.0 - (-1.0 / (a.max(0.0005) * sr * 0.6)).exp(),
            d: 1.0 - (-1.0 / (d.max(0.001) * sr * 0.25)).exp(),
            r: 1.0 - (-1.0 / (r.max(0.001) * sr * 0.25)).exp(),
            hold: d >= 44.0,
            s,
        }
    }
    /// os mesmos tempos `s` vezes mais rápidos (TOLERÂNCIA das vozes)
    #[inline]
    pub(super) fn escala(&self, s: f32) -> Self {
        Self { a: (self.a * s).min(1.0), d: (self.d * s).min(1.0), r: (self.r * s).min(1.0), ..*self }
    }
}

/// Diferença fixa de cada placa de voz (posição 0..16), de -1 a 1: afinação, corte, tempos dos
/// envelopes e volume. Fixa como as peças de um synth de verdade: a mesma voz soa sempre igual.
pub fn cartao_da_voz(i: usize) -> [f32; 4] {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    [0; 4].map(|_| {
        h ^= h >> 15;
        h = h.wrapping_mul(0x2C1B_3C6D);
        h ^= h >> 12;
        h = h.wrapping_mul(0x297A_2D39);
        h ^= h >> 15;
        (h >> 8) as f32 * (2.0 / 16_777_216.0) - 1.0
    })
}

impl Env {
    #[inline]
    pub(super) fn run(&mut self, k: &EnvK) -> f32 {
        // curvas de capacitor: o ataque mira acima de 1 (fica "quase linear" e rápido no fim)
        match self.stage {
            1 => {
                self.v += (1.35 - self.v) * k.a;
                if self.v >= 1.0 {
                    self.v = 1.0;
                    self.stage = 2;
                }
            }
            2 => {
                if !k.hold {
                    self.v += (k.s - self.v) * k.d;
                } else {
                    self.v += (k.s.max(self.v.min(1.0)) - self.v) * 0.001;
                }
            }
            3 => {
                self.v -= self.v * k.r;
                if self.v < 1e-5 {
                    self.v = 0.0;
                    self.stage = 0;
                }
            }
            _ => {}
        }
        self.v
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Voice {
    /// REALISMO: cópias dos lados tocando, volume de cada lado e afinação fixa desta nota (cents)
    pub(super) lados: bool,
    pub(super) pan: [f32; 2],
    pub(super) desvio: f32,
    pub(super) active: bool,
    pub(super) note: u8,
    pub(super) gate: bool,
    pub(super) vel: f32,
    pub(super) freq: f32,
    pub(super) target_freq: f32,
    pub(super) osc: [Osc; MAX_OSC],
    pub(super) amp: Env,
    pub(super) fenv: Env,
    // filtro: estados
    /// escada: [estado 0..4 | tanh do estado 4..8] por canal
    pub(super) s: [[f32; 8]; 2],
    pub(super) svf: [[f32; 2]; 4],
    /// entrada anterior do filtro de época (modo ALTA, 2x)
    pub(super) xp: [f32; 2],
    // "analog"
    pub(super) drift: f32,
    pub(super) drift_target: f32,
    pub(super) drift_t: u32,
    pub(super) cut_var: f32,
    /// TOLERÂNCIA das vozes: quanto o corte desta placa de voz sai do lugar (oitavas) e quanto
    /// os envelopes dela andam mais rápido ou mais devagar (0 = igual às outras)
    pub(super) tol_oct: f32,
    pub(super) tol_env: f32,
    pub(super) age: u64,
    pub(super) vib_time: f32,
    pub(super) rng: u32,
    /// o que a voz somou na saída no último quadro (para tirá-la sem estalo ao roubar a voz)
    pub(super) last: [f32; 2],
    /// 2º oscilador, sub-oscilador e anel (CS-80)
    pub(super) osc2: Osc,
    /// 3º oscilador (Minimoog, Voyager) e a última saída do filtro, que o OVERLOAD devolve na entrada
    pub(super) osc3: Osc,
    pub(super) ov_fb: [f32; 2],
    pub(super) sub_ph: f32,
    pub(super) ring_ph: f32,
    /// passa-altas antes do filtro (Juno, Jupiter, CS-80, MS-20)
    pub(super) hp: [[f32; 2]; 2],
    /// DUO: o 2º oscilador toca a nota mais aguda
    pub(super) freq2: f32,
    pub(super) target_freq2: f32,
    /// ACCENT (TB-303): envelope do acento e o capacitor que o suaviza (o "uau" de acentos seguidos)
    pub(super) acc_env: f32,
    pub(super) acc_cap: f32,
    /// arpejo: filtro mais aberto ou fechado nesta nota (oitavas) e quanto o deslize anda por amostra
    pub(super) arp_cut: f32,
    pub(super) arp_gl: f32,
    /// amostra Nord tocada como oscilador (camada do synth com amostra)
    pub(super) smp: SmpVoice,
    /// DRIVE sobreamostrado 4x (os dois canais juntos)
    pub(super) os_drive: crate::oversample::Os4x2,
    /// osciladores ANALOG a 4x e a saturação final do circuito (SOBREAMOSTRAGEM)
    pub(super) os_osc: crate::oversample::Down4x2,
    pub(super) os_out: crate::oversample::Os4x2,
    /// volume dos últimos quadros (para atrasar junto com a saturação sobreamostrada)
    pub(super) g_hist: GHist,
    pub(super) g_w: u8,
    /// nível ECONÔMICO: DRIVE e saída a 2x (os dois canais juntos)
    pub(super) os2_drive: crate::oversample::Os2x2,
    pub(super) os2_out: crate::oversample::Os2x2,
}

/// Guarda o último valor de cada coeficiente do quadro e a entrada que o gerou: recalcula só
/// quando a entrada muda (resultado idêntico bit a bit).
#[derive(Clone, Copy)]
pub(super) struct Memo {
    pub(super) k: [[u32; 4]; MEMO_N],
    pub(super) v: [f32; MEMO_N],
    pub(super) env: [([u32; 5], EnvK); 2],
}

pub(super) const MEMO_N: usize = 8;
pub(super) const M_MK: usize = 0;
pub(super) const M_GLIDE: usize = 1;
pub(super) const M_BEND: usize = 2;
pub(super) const M_KT: usize = 3;
pub(super) const M_ACC: usize = 4;
pub(super) const M_ACC_CAP: usize = 5;
pub(super) const M_OSC2: usize = 6;
pub(super) const M_OSC3: usize = 7;
impl Default for Memo {
    fn default() -> Self {
        let nan = f32::NAN.to_bits();
        Self {
            k: [[nan; 4]; MEMO_N],
            v: [0.0; MEMO_N],
            env: [([nan; 5], EnvK { a: 0.0, d: 0.0, r: 0.0, hold: false, s: 0.0 }); 2],
        }
    }
}

impl Memo {
    #[inline]
    pub(super) fn get(&mut self, i: usize, x: [f32; 4], f: impl FnOnce() -> f32) -> f32 {
        let k = x.map(f32::to_bits);
        if self.k[i] != k {
            self.k[i] = k;
            self.v[i] = f();
        }
        self.v[i]
    }
    #[inline]
    pub(super) fn env(&mut self, i: usize, a: f32, d: f32, s: f32, r: f32, sr: f32) -> EnvK {
        let k = [a, d, s, r, sr].map(f32::to_bits);
        if self.env[i].0 != k {
            self.env[i] = (k, EnvK::new(a, d, s, r, sr));
        }
        self.env[i].1
    }
}
