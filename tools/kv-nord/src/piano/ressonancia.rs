//! Filtros, ruído do pedal e as cordas que ressoam.

// ---------------- filtros do timbre e efeitos internos ----------------

#[derive(Clone, Copy, Default)]
pub(crate) struct Biquad {
    pub(super) b: [f32; 3],
    pub(super) a: [f32; 2],
    pub(super) z: [[f32; 2]; 2],
}

impl Biquad {
    pub(crate) fn flat() -> Self {
        Self { b: [1.0, 0.0, 0.0], a: [0.0, 0.0], z: [[0.0; 2]; 2] }
    }
    pub(crate) fn shelf(sr: f32, f: f32, db: f32, high: bool) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = std::f32::consts::TAU * f / sr;
        let (c, s) = (w.cos(), w.sin());
        let alpha = s / 2.0 * std::f32::consts::SQRT_2;
        let sa = 2.0 * a.sqrt() * alpha;
        let (b0, b1, b2, a0, a1, a2) = if high {
            (
                a * ((a + 1.0) + (a - 1.0) * c + sa),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
                a * ((a + 1.0) + (a - 1.0) * c - sa),
                (a + 1.0) - (a - 1.0) * c + sa,
                2.0 * ((a - 1.0) - (a + 1.0) * c),
                (a + 1.0) - (a - 1.0) * c - sa,
            )
        } else {
            (
                a * ((a + 1.0) - (a - 1.0) * c + sa),
                2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                a * ((a + 1.0) - (a - 1.0) * c - sa),
                (a + 1.0) + (a - 1.0) * c + sa,
                -2.0 * ((a - 1.0) + (a + 1.0) * c),
                (a + 1.0) + (a - 1.0) * c - sa,
            )
        };
        Self { b: [b0 / a0, b1 / a0, b2 / a0], a: [a1 / a0, a2 / a0], z: [[0.0; 2]; 2] }
    }
    pub(crate) fn peak(sr: f32, f: f32, db: f32, q: f32) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = std::f32::consts::TAU * f / sr;
        let alpha = w.sin() / (2.0 * q);
        let c = w.cos();
        let a0 = 1.0 + alpha / a;
        Self {
            b: [(1.0 + alpha * a) / a0, -2.0 * c / a0, (1.0 - alpha * a) / a0],
            a: [-2.0 * c / a0, (1.0 - alpha / a) / a0],
            z: [[0.0; 2]; 2],
        }
    }
    /// passa-baixa de 2ª ordem (RBJ)
    pub(crate) fn lowpass(sr: f32, f: f32, q: f32) -> Self {
        let w = std::f32::consts::TAU * f.min(sr * 0.45) / sr;
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q));
        let a0 = 1.0 + alpha;
        let b1 = (1.0 - c) / a0;
        Self { b: [b1 * 0.5, b1, b1 * 0.5], a: [-2.0 * c / a0, (1.0 - alpha) / a0], z: [[0.0; 2]; 2] }
    }
    /// passa-banda de 2ª ordem com 0 dB no centro (RBJ)
    pub(crate) fn bandpass(sr: f32, f: f32, q: f32) -> Self {
        let w = std::f32::consts::TAU * f.min(sr * 0.45) / sr;
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q));
        let a0 = 1.0 + alpha;
        Self { b: [alpha / a0, 0.0, -alpha / a0], a: [-2.0 * c / a0, (1.0 - alpha) / a0], z: [[0.0; 2]; 2] }
    }
    /// passa-alta de 2ª ordem (RBJ)
    pub(crate) fn highpass(sr: f32, f: f32, q: f32) -> Self {
        let w = std::f32::consts::TAU * f / sr;
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q));
        let a0 = 1.0 + alpha;
        let b0 = (1.0 + c) / 2.0 / a0;
        Self { b: [b0, -2.0 * b0, b0], a: [-2.0 * c / a0, (1.0 - alpha) / a0], z: [[0.0; 2]; 2] }
    }
    /// Os dois canais nas pistas (e a volta do estado).
    #[cfg(target_arch = "x86_64")]
    pub(crate) fn em_pistas(&self) -> crate::simd::Bi2 {
        crate::simd::Bi2::novo(self.b, self.a, self.z)
    }
    #[cfg(target_arch = "x86_64")]
    pub(crate) fn das_pistas(&mut self, o: &crate::simd::Bi2) {
        self.z = o.estado();
    }
    /// Coeficientes e estado, para o vocoder juntar as bandas.
    #[cfg(target_arch = "x86_64")]
    pub(crate) fn partes(&mut self) -> ([f32; 5], &mut [[f32; 2]; 2]) {
        ([self.b[0], self.b[1], self.b[2], self.a[0], self.a[1]], &mut self.z)
    }
    /// Copia só os coeficientes de `o`, guardando o estado (trocar o ajuste sem estalar).
    pub(crate) fn coefs_from(&mut self, o: &Biquad) {
        self.b = o.b;
        self.a = o.a;
    }
    #[inline]
    pub(crate) fn run(&mut self, ch: usize, x: f32) -> f32 {
        let z = &mut self.z[ch];
        let y = self.b[0] * x + z[0];
        z[0] = self.b[1] * x - self.a[0] * y + z[1];
        z[1] = self.b[2] * x - self.a[1] * y;
        // tira denormais: no silêncio o estado cai até números minúsculos que deixam o cálculo
        // dezenas de vezes mais lento (FITA e TRAFO no master); abaixo de 1e-20 (-400 dB) não se ouve
        if z[0].abs() < 1e-20 {
            z[0] = 0.0;
        }
        if z[1].abs() < 1e-20 {
            z[1] = 0.0;
        }
        y
    }
}

// ---------------- ruído do pedal ----------------

/// Barulho do pedal de sustentação (também usado pelo piano de cauda e de armário calculados).
#[derive(Default)]
pub(crate) struct PedalNoise {
    pub(super) rng: u32,
    pub(super) n_env: f32,
    pub(super) n_mul: f32,
    pub(super) t_env: f32,
    pub(super) t_mul: f32,
    pub(super) t_ph: f32,
    pub(super) t_inc: f32,
    pub(super) bp_g: f32,
    pub(super) ic1: f32,
    pub(super) ic2: f32,
}

impl PedalNoise {
    /// `down`: pisou (abafadores sobem: baque surdo e um "sopro" das cordas); senão soltou
    /// (o feltro volta: um "tchf" curto).
    pub(crate) fn trigger(&mut self, down: bool, level: f32, sr: f32) {
        if level <= 0.0 {
            return;
        }
        let (n, nd, bp, t, tf, td) = if down { (0.010, 0.16, 650.0, 0.016, 52.0, 0.08) } else { (0.008, 0.06, 1100.0, 0.010, 68.0, 0.05) };
        self.n_env = n * level;
        self.n_mul = (-1.0 / (nd * sr)).exp();
        self.t_env = t * level;
        self.t_mul = (-1.0 / (td * sr)).exp();
        self.t_ph = 0.0;
        self.t_inc = tf / sr;
        self.bp_g = (std::f32::consts::PI * bp / sr).tan();
        // o filtro começa parado: o resto da vez anterior ficava congelado num ponto que
        // dependia do tamanho do bloco
        self.ic1 = 0.0;
        self.ic2 = 0.0;
        if self.rng == 0 {
            self.rng = 0x9E37_79B9;
        }
    }

    pub(crate) fn active(&self) -> bool {
        self.n_env > 1e-7 || self.t_env > 1e-7
    }

    #[inline]
    pub(crate) fn next(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let w = (self.rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
        // passa-banda (estado variável), Q ~0,8
        let (g, k) = (self.bp_g, 1.25f32);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = w - self.ic2;
        let v1 = a1 * self.ic1 + g * a1 * v3;
        let v2 = self.ic2 + g * v1;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        let thump = (self.t_ph * std::f32::consts::TAU).sin() * self.t_env;
        self.t_ph += self.t_inc;
        let y = v1 * 2.0 * self.n_env + thump;
        self.n_env *= self.n_mul;
        self.t_env *= self.t_mul;
        y
    }
}

// ---------------- ressonância das cordas ----------------

/// Uma corda por tecla (21..108): quando o abafador está levantado (pedal, tecla segura ou região
/// sem abafador) ela vibra junto com o que está soando (ressonância simpática).
pub(super) struct Resonator {
    pub(super) buf: Vec<f32>,
    pub(super) w: usize,
    pub(super) len: f32,
    pub(super) g_open: f32,
    pub(super) g_closed: f32,
    pub(super) gin: f32,
    pub(super) lp: f32,
    pub(super) level: f32,
    pub(super) pan: (f32, f32),
    /// parada (estado zerado) desde o último bloco calculado
    pub(super) parada: bool,
}

pub(super) const RES_LP: f32 = 0.3;
pub(super) const RES_IN: f32 = 0.0016;
pub(super) const RES_OUT: f32 = 1.0;
/// nível abaixo do qual uma corda sem entrada para de ser calculada (e é zerada). Era 1e-7: com
/// 88 cordas o resto somado chegava a ~-100 dBFS e mudava com o tamanho do bloco
pub(super) const RES_PARADA: f32 = 1e-9;
/// passo máximo da entrada da corda por amostra (rampa de 0 a 1 em 256 amostras, ~5 ms)
pub(super) const RES_PASSO: f32 = 1.0 / 256.0;
pub(super) fn make_resonators(sr: f32) -> Vec<Resonator> {
    (21u8..=108)
        .map(|k| {
            let f = 440.0 * 2f32.powf((f32::from(k) - 69.0) / 12.0);
            // atraso do filtro do laço (~a/(1-a)) descontado para manter a afinação
            let len = sr / f - RES_LP / (1.0 - RES_LP);
            let t = (f32::from(k) - 21.0) / 87.0;
            let t60_open = 9.0 * (1.2f32 / 9.0).powf(t);
            let g = |t60: f32| 10f32.powf(-3.0 * (sr / f) / (t60 * sr));
            let a = t * std::f32::consts::FRAC_PI_2 * 0.6 + std::f32::consts::FRAC_PI_4 * 0.4;
            Resonator {
                buf: vec![0.0; len.ceil() as usize + 4],
                w: 0,
                len,
                g_open: g(t60_open),
                g_closed: g(0.06),
                gin: 0.0,
                lp: 0.0,
                level: 0.0,
                parada: true,
                pan: (a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2),
            }
        })
        .collect()
}
