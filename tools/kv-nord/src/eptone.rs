//! Moldagem das gravações de piano elétrico (Rhodes, Suitcase, Wurlitzer).
//! A ideia é a do Keyscape: o som é a gravação; os ajustes mudam cor, ataque,
//! o "rosnado" do captador/pré e os graves e agudos. Tudo no meio (0,5 / 0 dB) = gravação pura.
use crate::fastmath::Tanh32;
use crate::piano::Biquad;

/// pico típico de uma nota forte das gravações neste ponto do caminho
const FULL: f32 = 1.3;

pub struct EpTone {
    sr: f32,
    /// COR: escurece (<0,5) ou abre (>0,5) o timbre
    pub color: f32,
    /// ROSNADO: saturação assimétrica do captador (0,5 = gravação)
    pub bark: f32,
    /// CAPTADOR: mais perto = mais sinal no pré (0,5 = gravação)
    pub pickup: f32,
    /// ATAQUE (sino): realça ou suaviza o começo da nota (0,5 = gravação)
    pub attack: f32,
    pub bass_db: f32,
    pub treble_db: f32,
    eq: [Biquad; 5],
    env_fast: f32,
    env_slow: f32,
    dc: [f32; 4],
    k_fast: f32,
    k_slow: f32,
    k_rel: f32,
}

impl EpTone {
    pub fn new(sr: f32) -> Self {
        let mut t = Self {
            sr,
            color: 0.5,
            bark: 0.5,
            pickup: 0.5,
            attack: 0.5,
            bass_db: 0.0,
            treble_db: 0.0,
            eq: [Biquad::flat(), Biquad::flat(), Biquad::flat(), Biquad::flat(), Biquad::flat()],
            env_fast: 0.0,
            env_slow: 0.0,
            dc: [0.0; 4],
            k_fast: 1.0 - (-1.0 / (0.0015 * sr)).exp(),
            k_slow: 1.0 - (-1.0 / (0.040 * sr)).exp(),
            k_rel: 1.0 - (-1.0 / (0.080 * sr)).exp(),
        };
        t.update();
        t
    }

    /// Recalcula os filtros (chamar quando um ajuste muda).
    pub fn update(&mut self) {
        let sr = self.sr;
        let c = (self.color - 0.5) * 2.0; // -1..1
        let bark_cut = ((0.5 - self.bark) * 2.0).max(0.0); // abaixo do meio: menos "rosnado" nos médios
        self.eq = [
            // COR: inclinação suave em torno de 800 Hz
            Biquad::shelf(sr, 2200.0, 6.0 * c, true),
            Biquad::shelf(sr, 250.0, -2.5 * c, false),
            Biquad::peak(sr, 1400.0, -5.0 * bark_cut, 0.9),
            Biquad::shelf(sr, 180.0, self.bass_db, false),
            Biquad::shelf(sr, 3500.0, self.treble_db, true),
        ];
    }

    fn neutral(&self) -> bool {
        (self.color - 0.5).abs() < 1e-3
            && (self.bark - 0.5).abs() < 1e-3
            && (self.pickup - 0.5).abs() < 1e-3
            && (self.attack - 0.5).abs() < 1e-3
            && self.bass_db.abs() < 1e-3
            && self.treble_db.abs() < 1e-3
    }

    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) {
        if self.neutral() {
            return;
        }
        // rosnado: quanto acima do meio; captador: ganho de entrada no pré
        let drive_amt = ((self.bark - 0.5) * 2.0).max(0.0) + ((self.pickup - 0.5) * 1.2).max(0.0);
        let pre = 10f32.powf((self.pickup - 0.5) * 12.0 / 20.0); // ±6 dB
        let drive = 1.0 + 2.0 * drive_amt;
        let bias = 0.25 * drive_amt.min(1.0);
        let b0 = bias.ftanh();
        let tb0 = crate::fastmath::tanh64(f64::from(bias));
        // ganho de sinal pequeno = 1: notas fracas não mudam de volume, as fortes ganham rosnado
        let makeup = 1.0 / (1.0 - b0 * b0);
        let shape_k = (self.attack - 0.5) * 2.0 * 0.9; // expoente do realce de ataque
        for i in 0..l.len() {
            let (mut x, mut y) = (l[i], r[i]);
            // ATAQUE: envelope rápido vs lento (o começo da nota fica acima do lento)
            if shape_k.abs() > 1e-3 {
                let m = x.abs().max(y.abs());
                self.env_fast += (m - self.env_fast) * if m > self.env_fast { self.k_fast } else { self.k_rel };
                self.env_slow += (m - self.env_slow) * self.k_slow;
                let ratio = (self.env_fast + 1e-5) / (self.env_slow + 1e-5);
                let g = ratio.max(1.0).powf(shape_k).clamp(0.3, 3.0);
                x *= g;
                y *= g;
            }
            x *= pre;
            y *= pre;
            if drive_amt > 1e-3 {
                // captador/pré: saturação assimétrica (pares + ímpares), nível compensado
                // as gravações chegam aqui com pico ~1,3 nas notas fortes: a curva é medida nessa escala
                let sat = |v: f32| crate::fastmath::tanh_offset(v * drive / FULL, bias, tb0) * FULL / drive;
                let mix = drive_amt.min(1.0);
                x = x * (1.0 - mix) + sat(x) * mix * makeup;
                y = y * (1.0 - mix) + sat(y) * mix * makeup;
                // tira o deslocamento DC da assimetria
                let k = 0.9995;
                let nx = x - self.dc[0] + k * self.dc[1];
                self.dc[0] = x;
                self.dc[1] = nx;
                let ny = y - self.dc[2] + k * self.dc[3];
                self.dc[2] = y;
                self.dc[3] = ny;
                x = nx;
                y = ny;
            }
            for f in self.eq.iter_mut() {
                x = f.run(0, x);
                y = f.run(1, y);
            }
            l[i] = x;
            r[i] = y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neutral_is_bit_exact() {
        let mut t = EpTone::new(48_000.0);
        let mut l: Vec<f32> = (0..512).map(|i| (i as f32 * 0.05).sin() * 0.3).collect();
        let mut r = l.clone();
        let orig = l.clone();
        t.process(&mut l, &mut r);
        assert_eq!(l, orig);
    }
    #[test]
    fn bark_adds_harmonics() {
        let mut t = EpTone::new(48_000.0);
        t.bark = 1.0;
        t.update();
        let f = 220.0;
        let mut l: Vec<f32> = (0..48_000).map(|i| (std::f32::consts::TAU * f * i as f32 / 48_000.0).sin() * 0.5).collect();
        let mut r = l.clone();
        t.process(&mut l, &mut r);
        // energia do 2º harmônico (correlação simples)
        let h2: f32 = l[4800..].iter().enumerate().map(|(i, v)| v * (std::f32::consts::TAU * 2.0 * f * (i + 4800) as f32 / 48_000.0).sin()).sum::<f32>().abs()
            + l[4800..].iter().enumerate().map(|(i, v)| v * (std::f32::consts::TAU * 2.0 * f * (i + 4800) as f32 / 48_000.0).cos()).sum::<f32>().abs();
        assert!(h2 > 100.0, "h2 {h2}");
    }
}
