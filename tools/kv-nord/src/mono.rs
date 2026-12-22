//! MONO e GRAVE MONO do master, para tocar num som de palco em mono.
//!
//! - MONO: a saída esquerda e a direita recebem a mesma soma (E + D) / 2. Serve para quando a
//!   mesa ou o PA da casa só pega um cabo: o que estava só de um lado (o vai e vem da Leslie, o
//!   PING PONG do atraso) não some do som.
//! - GRAVE MONO: abaixo da frequência escolhida (40 a 300 Hz), o grave vai igual para os dois
//!   lados; acima dela, o estéreo continua como estava. É um passa-altas de 4ª ordem
//!   (Linkwitz-Riley, duas Butterworth) só na diferença entre os lados (E - D).
//!
//! Os dois desligados (o padrão) não mexem no sinal: o bloco passa intacto, bit a bit. Ligar ou
//! desligar cruza os dois sons em ~10 ms, sem estalo.

use std::f32::consts::{SQRT_2, TAU};

/// faixa do GRAVE MONO (Hz); 0 = desligado
pub const GRAVE_MIN: f32 = 40.0;
pub const GRAVE_MAX: f32 = 300.0;

#[derive(Clone, Copy, Default)]
struct Hp {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}

impl Hp {
    /// passa-altas de 2ª ordem (Butterworth, Q = 1/√2)
    fn ajusta(&mut self, sr: f32, f: f32) {
        let w = TAU * f / sr;
        let al = w.sin() / SQRT_2; // sin(w) / (2Q)
        let c = w.cos();
        let a0 = 1.0 + al;
        self.b = [(1.0 + c) / 2.0 / a0, -(1.0 + c) / a0, (1.0 + c) / 2.0 / a0];
        self.a = [-2.0 * c / a0, (1.0 - al) / a0];
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let z = &mut self.z;
        let y = self.b[0] * x + z[0];
        z[0] = self.b[1] * x - self.a[0] * y + z[1];
        z[1] = self.b[2] * x - self.a[1] * y;
        if z[0].abs() < 1e-20 {
            z[0] = 0.0;
        }
        if z[1].abs() < 1e-20 {
            z[1] = 0.0;
        }
        y
    }
}

pub struct MasterMono {
    sr: f32,
    /// MONO pedido (0 ou 1) e o que está soando, suavizado
    pub mono: f32,
    mono_s: f32,
    /// GRAVE MONO pedido (Hz, 0 = desligado), o que o filtro usa e quanto dele está soando
    pub grave_hz: f32,
    grave_f: f32,
    grave_s: f32,
    hp: [Hp; 2],
}

impl MasterMono {
    pub fn new(sample_rate: f32) -> Self {
        Self { sr: sample_rate, mono: 0.0, mono_s: 0.0, grave_hz: 0.0, grave_f: 0.0, grave_s: 0.0, hp: [Hp::default(); 2] }
    }

    /// `k` = passo da suavização por amostra (o mesmo ~10 ms do volume do master)
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], k: f32) {
        let mono_t = if self.mono > 0.5 { 1.0 } else { 0.0 };
        let grave_on = self.grave_hz >= GRAVE_MIN * 0.5;
        let grave_t = if grave_on { 1.0 } else { 0.0 };
        // desligado e já em silêncio de efeito: não mexe em nada (som igual ao de antes)
        if mono_t == 0.0 && grave_t == 0.0 && self.mono_s == 0.0 && self.grave_s == 0.0 {
            return;
        }
        if grave_on {
            let f = self.grave_hz.clamp(GRAVE_MIN, GRAVE_MAX).min(0.45 * self.sr);
            if f != self.grave_f {
                if self.grave_s == 0.0 {
                    // ligando agora: começa do zero
                    self.hp = [Hp::default(); 2];
                }
                for h in self.hp.iter_mut() {
                    h.ajusta(self.sr, f);
                }
                self.grave_f = f;
            }
        }
        let n = l.len().min(r.len());
        let (mut ms, mut gs) = (self.mono_s, self.grave_s);
        for i in 0..n {
            // em f32 o passo some perto do alvo antes de 1e-6; 1e-4 (-80 dB) já é inaudível
            ms += (mono_t - ms) * k;
            gs += (grave_t - gs) * k;
            if (ms - mono_t).abs() < 1e-4 {
                ms = mono_t;
            }
            if (gs - grave_t).abs() < 1e-4 {
                gs = grave_t;
            }
            let mid = 0.5 * (l[i] + r[i]);
            let mut side = 0.5 * (l[i] - r[i]);
            if gs > 0.0 {
                let a = self.hp[0].run(side);
                let sh = self.hp[1].run(a);
                side += (sh - side) * gs;
            }
            side *= 1.0 - ms;
            l[i] = mid + side;
            r[i] = mid - side;
        }
        self.mono_s = ms;
        self.grave_s = gs;
        if gs == 0.0 {
            self.grave_f = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;
    const K: f32 = 0.002;

    fn seno(f: f32, n: usize, fase: f32) -> Vec<f32> {
        (0..n).map(|i| (TAU * f * i as f32 / SR + fase).sin() * 0.5).collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn desligado_nao_mexe() {
        let mut m = MasterMono::new(SR);
        let (mut l, mut r) = (seno(220.0, 4800, 0.0), seno(330.0, 4800, 1.0));
        let (l0, r0) = (l.clone(), r.clone());
        m.process(&mut l, &mut r, K);
        assert_eq!(l, l0);
        assert_eq!(r, r0);
    }

    #[test]
    fn mono_deixa_os_lados_iguais() {
        let mut m = MasterMono::new(SR);
        m.mono = 1.0;
        let (mut l, mut r) = (seno(440.0, 48_000, 0.0), vec![0.0; 48_000]);
        m.process(&mut l, &mut r, K);
        // passada a troca, os dois lados são iguais e o som só da esquerda não sumiu
        let fim = 24_000..;
        assert!(l[fim.clone()].iter().zip(&r[fim.clone()]).all(|(a, b)| a == b));
        assert!(rms(&r[fim]) > 0.15);
    }

    #[test]
    fn grave_mono_junta_o_grave_e_mantem_o_agudo() {
        // grave e agudo em lados opostos (fase invertida): sem o GRAVE MONO, E e D se anulam
        let n = 96_000;
        let medir = |hz: f32, f: f32| {
            let mut m = MasterMono::new(SR);
            m.grave_hz = hz;
            let s = seno(f, n, 0.0);
            let (mut l, mut r): (Vec<f32>, Vec<f32>) = (s.clone(), s.iter().map(|v| -v).collect());
            m.process(&mut l, &mut r, K);
            let lado: Vec<f32> = l[n / 2..].iter().zip(&r[n / 2..]).map(|(a, b)| 0.5 * (a - b)).collect();
            rms(&lado) / rms(&s[n / 2..])
        };
        // 40 Hz com o GRAVE MONO em 150 Hz: quase nada sobra na diferença entre os lados
        assert!(medir(150.0, 40.0) < 0.06, "{}", medir(150.0, 40.0));
        // 2 kHz: o estéreo fica como estava
        assert!((medir(150.0, 2000.0) - 1.0).abs() < 0.01, "{}", medir(150.0, 2000.0));
        // desligado: tudo fica
        assert!((medir(0.0, 40.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn desligar_volta_ao_som_intacto() {
        let mut m = MasterMono::new(SR);
        m.mono = 1.0;
        m.grave_hz = 120.0;
        let (mut l, mut r) = (seno(100.0, 9600, 0.0), seno(150.0, 9600, 0.5));
        m.process(&mut l, &mut r, K);
        m.mono = 0.0;
        m.grave_hz = 0.0;
        let (mut l, mut r) = (seno(100.0, 48_000, 0.0), seno(150.0, 48_000, 0.5));
        m.process(&mut l, &mut r, K);
        // depois de cruzar, o bloco seguinte passa intacto
        let (mut l, mut r) = (seno(220.0, 480, 0.0), seno(330.0, 480, 1.0));
        let (l0, r0) = (l.clone(), r.clone());
        m.process(&mut l, &mut r, K);
        assert_eq!(l, l0);
        assert_eq!(r, r0);
    }
}
