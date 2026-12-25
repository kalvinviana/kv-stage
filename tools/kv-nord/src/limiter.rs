//! PROTEÇÃO DE PICO no fim do master: com piano, synth e órgão tocando juntos e forte, a soma
//! passava de 0 dBFS (medido: +5 dBFS num acorde de 10 notas na força máxima) e a placa de som
//! cortava seco. Aqui o volume abaixa sozinho só enquanto a soma passa de -1 dBFS e volta devagar.
//!
//! - Abaixo de -1 dBFS não faz nada (a amostra sai idêntica, ganho exatamente 1).
//! - Sem atraso: o ganho desce em ~1 ms quando um pico chega e volta em ~150 ms.
//! - O que escapar nesse 1 ms passa por uma curva suave e nunca chega a 0 dBFS.
//! - Esquerdo e direito juntos (a imagem estéreo não anda).

/// Onde o volume começa a abaixar: -1 dBFS.
pub const THRESHOLD: f32 = 0.891_250_9;
/// Teto absoluto da saída: abaixo de 0 dBFS.
pub const CEILING: f32 = 0.999;

pub struct PeakGuard {
    gain: f32,
    att: f32,
    rel: f32,
}

impl PeakGuard {
    pub fn new(sr: f32) -> Self {
        Self { gain: 1.0, att: (-1.0 / (0.001 * sr)).exp(), rel: (-1.0 / (0.150 * sr)).exp() }
    }

    /// Ganho atual (1 = não está abaixando).
    pub fn gain(&self) -> f32 {
        self.gain
    }

    pub fn reset(&mut self) {
        self.gain = 1.0;
    }

    /// Devolve quantas amostras não eram número (NaN ou infinito) e saíram como silêncio.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32]) -> u32 {
        let mut g = self.gain;
        // caminho rápido: nada perto do limite e o ganho já está em 1 (o caso de sempre). Um NaN
        // falha a comparação e cai no caminho de baixo, que o troca por silêncio.
        if g == 1.0 && l.iter().chain(r.iter()).all(|x| x.abs() <= THRESHOLD) {
            return 0;
        }
        let (att, rel) = (self.att, self.rel);
        let mut ruins = 0u32;
        for i in 0..l.len().min(r.len()) {
            // NaN ou infinito nunca chega na placa de som (antes o NaN passava direto)
            if !l[i].is_finite() {
                l[i] = 0.0;
                ruins += 1;
            }
            if !r[i].is_finite() {
                r[i] = 0.0;
                ruins += 1;
            }
            let p = l[i].abs().max(r[i].abs());
            let want = if p > THRESHOLD { THRESHOLD / p } else { 1.0 };
            g = if want < g { want + (g - want) * att } else { want + (g - want) * rel };
            // a 0,999 (-0,009 dB) o ganho volta direto a 1: o passo não se ouve e daí em diante
            // a amostra sai idêntica
            if g > 0.999 {
                g = 1.0;
            }
            if g != 1.0 {
                l[i] = soft_ceiling(l[i] * g);
                r[i] = soft_ceiling(r[i] * g);
            } else {
                l[i] = soft_ceiling(l[i]);
                r[i] = soft_ceiling(r[i]);
            }
        }
        // por garantia: o ganho nunca guarda um NaN
        self.gain = if g.is_finite() { g } else { 1.0 };
        ruins
    }
}

/// Até THRESHOLD a amostra passa igual; acima, curva suave que nunca passa de CEILING.
#[inline]
fn soft_ceiling(x: f32) -> f32 {
    let a = x.abs();
    if a <= THRESHOLD {
        return x;
    }
    let room = CEILING - THRESHOLD;
    let y = THRESHOLD + room * ((a - THRESHOLD) / room).tanh();
    y.copysign(x)
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn sine(f: f32, a: f32, n: usize) -> Vec<f32> {
        (0..n).map(|i| (std::f32::consts::TAU * f * i as f32 / SR).sin() * a).collect()
    }

    #[test]
    fn below_threshold_is_bit_identical() {
        let mut p = PeakGuard::new(SR);
        let x = sine(440.0, 0.88, 48_128);
        let (mut l, mut r) = (x.clone(), x.clone());
        for c in (0..x.len()).step_by(256) {
            p.process(&mut l[c..c + 256], &mut r[c..c + 256]);
        }
        assert_eq!(l, x);
        assert_eq!(r, x);
        assert_eq!(p.gain(), 1.0);
    }

    #[test]
    fn never_reaches_full_scale() {
        let mut p = PeakGuard::new(SR);
        // +12 dBFS de repente, depois um estalo isolado ainda maior
        let mut l = sine(110.0, 4.0, 24_000);
        l[12_000] = 30.0;
        let mut r = l.clone();
        for c in (0..l.len()).step_by(64) {
            p.process(&mut l[c..c + 64], &mut r[c..c + 64]);
        }
        let pk = l.iter().chain(&r).fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(pk < 1.0, "pico {pk}");
        // depois do ataque, o grosso fica no limite (-1 dBFS), não esmagado
        let tail = l[18_000..].iter().fold(0.0f32, |a, x| a.max(x.abs()));
        assert!(tail > 0.85 && tail <= CEILING, "fim {tail}");
    }

    #[test]
    fn gain_comes_back_after_a_peak() {
        let mut p = PeakGuard::new(SR);
        let mut l = sine(440.0, 2.0, 4_800);
        let mut r = l.clone();
        p.process(&mut l, &mut r);
        assert!(p.gain() < 0.6);
        // ~1 s de sinal baixo: o ganho volta a 1 exatamente e a amostra sai igual
        let q = sine(440.0, 0.3, 60_000);
        let (mut l, mut r) = (q.clone(), q.clone());
        p.process(&mut l, &mut r);
        assert_eq!(p.gain(), 1.0);
        assert_eq!(&l[50_000..], &q[50_000..]);
    }

    #[test]
    fn stereo_image_stays() {
        let mut p = PeakGuard::new(SR);
        let mut l = sine(220.0, 3.0, 9_600);
        let mut r: Vec<f32> = l.iter().map(|x| x * 0.5).collect();
        p.process(&mut l, &mut r);
        // depois do ataque, a razão direita/esquerda continua 0,5 onde a curva final não age
        for i in 4_800..9_600 {
            if l[i].abs() > 0.2 && l[i].abs() < THRESHOLD {
                assert!((r[i] / l[i] - 0.5).abs() < 1e-3, "{i}: {} {}", l[i], r[i]);
            }
        }
    }

    /// Quanto a proteção suja uma nota segurada: energia fora da fundamental, em dB.
    #[test]
    fn segurar_um_som_continuo_quase_nao_distorce() {
        for (f, reforco_db, teto) in [(65.0f32, 3.0f32, -40.0f64), (65.0, 6.0, -38.0), (130.0, 3.0, -45.0), (130.0, 6.0, -42.0), (260.0, 6.0, -45.0)] {
            let mut p = PeakGuard::new(SR);
            let a = THRESHOLD * 10f32.powf(reforco_db / 20.0);
            let mut l = sine(f, a, 96_000);
            let mut r = l.clone();
            for c in (0..l.len()).step_by(256) {
                p.process(&mut l[c..c + 256], &mut r[c..c + 256]);
            }
            let x = &l[48_000..];
            let (mut re, mut im, mut e) = (0.0f64, 0.0f64, -40.0f64);
            for (i, s) in x.iter().enumerate() {
                let w = std::f64::consts::TAU * f as f64 * i as f64 / SR as f64;
                re += *s as f64 * w.cos();
                im += *s as f64 * w.sin();
                e += (*s as f64).powi(2);
            }
            let n = x.len() as f64;
            let fund = 2.0 * (re * re + im * im) / n;
            let d = 10.0 * ((e - fund).max(1e-12) / fund).log10();
            println!("{f} Hz +{reforco_db} dB: distorcao {d:.1} dB");
            assert!(d < teto, "{f} Hz +{reforco_db} dB: {d:.1} dB");
        }
    }

    /// Um NaN ou infinito no meio do bloco sai como silêncio; o resto do bloco sai igual ao de
    /// um bloco sem ele.
    #[test]
    fn nan_e_infinito_saem_como_silencio() {
        let base: Vec<f32> = (0..256).map(|i| 0.5 * (i as f32 * 0.05).sin()).collect();
        let mut p0 = PeakGuard::new(SR as f32);
        let (mut l0, mut r0) = (base.clone(), base.clone());
        assert_eq!(p0.process(&mut l0, &mut r0), 0);
        let mut p = PeakGuard::new(SR as f32);
        let (mut l, mut r) = (base.clone(), base.clone());
        l[10] = f32::NAN;
        r[20] = f32::INFINITY;
        l[30] = f32::NEG_INFINITY;
        assert_eq!(p.process(&mut l, &mut r), 3);
        assert!(l.iter().chain(&r).all(|x| x.is_finite()));
        assert_eq!((l[10], r[20], l[30]), (0.0, 0.0, 0.0));
        for i in (0..256).filter(|&i| i != 10 && i != 30) {
            assert_eq!(l[i].to_bits(), l0[i].to_bits(), "amostra {i}");
        }
        for i in (0..256).filter(|&i| i != 20) {
            assert_eq!(r[i].to_bits(), r0[i].to_bits(), "amostra {i}");
        }
        assert_eq!(p.gain(), 1.0);
    }
}
