//! VOCODER do synth: o som do synth (portadora) passa por um banco de filtros cujo volume, banda a
//! banda, vem de uma "voz" (moduladora). Dois modos de voz:
//! - VOGAIS: sem microfone; os formantes de A-E-I-O-U (e as passagens entre eles) desenham as
//!   bandas; a roda de modulação também move a vogal.
//! - MICROFONE: a voz que entra pela interface (UR22); cada banda segue o envelope da voz, e a
//!   SIBILÂNCIA deixa passar o "s"/"t" da própria voz.
use crate::piano::Biquad;

pub const MAX_BANDS: usize = 20;
const F_LO: f32 = 120.0;
const F_HI: f32 = 7500.0;

/// Formantes (Hz) e larguras (Hz) de A, E, I, O, U (voz média) e o peso de cada formante.
pub(crate) const VOWELS: [[(f32, f32); 3]; 5] = [
    [(800.0, 80.0), (1150.0, 90.0), (2900.0, 120.0)],
    [(400.0, 70.0), (1600.0, 80.0), (2700.0, 100.0)],
    [(270.0, 60.0), (2300.0, 100.0), (3000.0, 120.0)],
    [(450.0, 70.0), (800.0, 80.0), (2830.0, 100.0)],
    [(325.0, 50.0), (700.0, 60.0), (2530.0, 170.0)],
];
pub(crate) const FORMANT_GAIN: [f32; 3] = [1.0, 0.5, 0.25];

pub struct Vocoder {
    sr: f32,
    pub on: bool,
    /// false = vogais, true = microfone
    pub mic: bool,
    /// 0 = A .. 1 = U (passando por E, I, O)
    pub vowel: f32,
    /// roda de modulação (soma na vogal)
    pub wheel: f32,
    pub bands: usize,
    /// desloca os formantes: -1 (voz grave) .. 1 (voz aguda), em oitavas
    pub formant: f32,
    pub sibilance: f32,
    /// resposta das bandas no modo microfone: 0 rápida .. 1 lenta
    pub response: f32,
    pub mix: f32,
    centers: Vec<f32>,
    ana: Vec<[Biquad; 2]>,
    syn: Vec<[Biquad; 2]>,
    env: Vec<f32>,
    vowel_gain: Vec<f32>,
    gain: Vec<f32>,
    sib_hp: Biquad,
    k_att: f32,
    k_rel: f32,
    k_smooth: f32,
    vowel_used: f32,
    makeup: f32,
    /// volume de volta em uso: segue `makeup` em rampa (trocar o nº de bandas não dá degrau)
    makeup_now: f32,
    /// ainda não tocou: os ajustes valem na hora, sem rampa
    fresh: bool,
    /// simulação das ferramentas de teste: 4 ou 8 bandas juntas (0 = como sempre)
    pub simd: u8,
    pub simd_rapido: bool,
}

impl Vocoder {
    pub fn new(sr: f32) -> Self {
        let mut v = Self {
            sr,
            on: false,
            mic: false,
            vowel: 0.0,
            wheel: 0.0,
            bands: 16,
            formant: 0.0,
            sibilance: 0.3,
            response: 0.3,
            mix: 1.0,
            // tamanho máximo já reservado: update() roda na thread de áudio e não pode alocar
            centers: vec![0.0; MAX_BANDS],
            ana: vec![[Biquad::flat(); 2]; MAX_BANDS],
            syn: vec![[Biquad::flat(); 2]; MAX_BANDS],
            env: vec![0.0; MAX_BANDS],
            vowel_gain: vec![0.0; MAX_BANDS],
            gain: vec![0.0; MAX_BANDS],
            sib_hp: Biquad::flat(),
            k_att: 0.0,
            k_rel: 0.0,
            k_smooth: 0.0,
            vowel_used: -1.0,
            makeup: 1.0,
            makeup_now: 1.0,
            fresh: true,
            simd: 0,
            simd_rapido: false,
        };
        v.update();
        v.makeup_now = v.makeup;
        v
    }

    /// Recalcula as bandas (chamar quando muda o número de bandas ou o formante).
    pub fn update(&mut self) {
        let sr = self.sr;
        let n = self.bands.clamp(8, MAX_BANDS);
        self.bands = n;
        let ratio = (F_HI / F_LO).powf(1.0 / (n - 1) as f32);
        // Q da banda: as vizinhas se cruzam perto de -3 dB
        let q = (ratio.sqrt() / (ratio - 1.0)) * 1.4;
        // só os coeficientes mudam: o estado dos filtros fica (trocar o nº de bandas não estala)
        self.centers.resize(n, 0.0);
        for b in 0..n {
            let f = F_LO * ratio.powi(b as i32);
            self.centers[b] = f;
            let bp = Biquad::bandpass(sr, f, q);
            for k in 0..2 {
                self.ana[b][k].coefs_from(&bp);
                self.syn[b][k].coefs_from(&bp);
            }
        }
        self.sib_hp.coefs_from(&Biquad::highpass(sr, 5000.0, 0.7));
        let resp = self.response.clamp(0.0, 1.0);
        self.k_att = 1.0 - (-1.0 / (0.002 * sr)).exp();
        self.k_rel = 1.0 - (-1.0 / ((0.015 + 0.25 * resp) * sr)).exp();
        self.k_smooth = 1.0 - (-1.0 / (0.03 * sr)).exp();
        // o banco de filtros tira energia (bandas estreitas, duas em série): volume de volta
        self.makeup = 6.0 * (16.0 / n as f32).sqrt();
        self.vowel_used = -1.0;
    }

    /// Volume de cada banda para a vogal (A..U contínuo), com o deslocamento de formante.
    fn vowel_gains(&mut self, pos: f32) {
        let x = pos.clamp(0.0, 1.0) * 4.0;
        let i = (x.floor() as usize).min(3);
        let t = x - i as f32;
        let shift = 2f32.powf(self.formant.clamp(-1.0, 1.0));
        for (b, &fc) in self.centers.iter().enumerate() {
            let mut g = 0.03; // um pouco de ar entre os formantes
            for k in 0..3 {
                let (f1, b1) = VOWELS[i][k];
                let (f2, b2) = VOWELS[i + 1][k];
                let f = (f1 + (f2 - f1) * t) * shift;
                let bw = (b1 + (b2 - b1) * t) * shift * 2.5;
                let d = (fc - f) / bw;
                g += FORMANT_GAIN[k] / (1.0 + d * d);
            }
            self.vowel_gain[b] = g.min(1.2);
        }
        // mesma energia para todas as vogais (o volume não muda ao trocar de vogal)
        let nb = self.centers.len();
        let e = (self.vowel_gain[..nb].iter().map(|g| g * g).sum::<f32>() / nb as f32).sqrt().max(1e-4);
        for g in self.vowel_gain[..nb].iter_mut() {
            *g *= 0.35 / e;
        }
    }

    /// `l`/`r`: o synth (portadora), trocado pelo resultado. `mic`: a voz (mono), se houver.
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], mic: Option<&[f32]>) {
        if !self.on {
            return;
        }
        if self.fresh {
            self.fresh = false;
            self.makeup_now = self.makeup;
        }
        let n = self.bands;
        let mic_mode = self.mic && mic.is_some();
        if !mic_mode {
            let pos = (self.vowel + self.wheel).clamp(0.0, 1.0);
            if (pos - self.vowel_used).abs() > 1e-4 {
                self.vowel_gains(pos);
                self.vowel_used = pos;
            }
        }
        let mix = self.mix.clamp(0.0, 1.0);
        #[cfg(target_arch = "x86_64")]
        if self.simd != 0 && !mic_mode {
            if self.simd >= 8 && std::arch::is_x86_feature_detected!("avx2") {
                // SAFETY: o processador tem AVX2 (conferido na linha de cima)
                unsafe { self.bandas8(l, r, mix) }
            } else {
                self.bandas::<crate::simd::F4>(l, r, mix);
            }
            return;
        }
        for i in 0..l.len() {
            let m = if mic_mode { mic.unwrap().get(i).copied().unwrap_or(0.0) } else { 0.0 };
            let (cl, cr) = (l[i], r[i]);
            let (mut wl, mut wr) = (0.0f32, 0.0f32);
            for b in 0..n {
                let target = if mic_mode {
                    let fb = &mut self.ana[b];
                    let a1 = fb[0].run(0, m);
                    let a = fb[1].run(0, a1).abs();
                    let k = if a > self.env[b] { self.k_att } else { self.k_rel };
                    self.env[b] += (a - self.env[b]) * k;
                    (self.env[b] * 6.0).min(1.5)
                } else {
                    self.vowel_gain[b]
                };
                self.gain[b] += (target - self.gain[b]) * if mic_mode { 1.0 } else { self.k_smooth };
                let g = self.gain[b];
                // os filtros andam sempre (banda que abre não estala)
                let fb = &mut self.syn[b];
                let yl = fb[0].run(0, cl);
                let yl = fb[1].run(0, yl);
                let yr = fb[0].run(1, cr);
                let yr = fb[1].run(1, yr);
                wl += yl * g;
                wr += yr * g;
            }
            if self.makeup_now != self.makeup {
                self.makeup_now += (self.makeup - self.makeup_now) * self.k_smooth;
                if (self.makeup - self.makeup_now).abs() < 1e-6 {
                    self.makeup_now = self.makeup;
                }
            }
            wl *= self.makeup_now;
            wr *= self.makeup_now;
            if mic_mode && self.sibilance > 0.0 {
                let s = self.sib_hp.run(0, m) * self.sibilance * 0.8;
                wl += s;
                wr += s;
            }
            l[i] = cl + (wl - cl) * mix;
            r[i] = cr + (wr - cr) * mix;
        }
    }
}

#[cfg(target_arch = "x86_64")]
impl Vocoder {
    #[target_feature(enable = "avx2")]
    unsafe fn bandas8(&mut self, l: &mut [f32], r: &mut [f32], mix: f32) {
        self.bandas::<crate::simd::F8>(l, r, mix);
    }

    /// SIMULAÇÃO: as bandas (modo VOGAIS) em grupos de 4 ou 8. A soma das bandas segue a ordem de
    /// sempre (igual bit a bit); com `simd_rapido` ela é feita por pistas.
    #[inline(always)]
    fn bandas<V: crate::simd::Vf>(&mut self, l: &mut [f32], r: &mut [f32], mix: f32) {
        use crate::simd::{limpa, pista, LMAX};
        const G: usize = MAX_BANDS.div_ceil(4);
        let c = V::s;
        let n = self.bands;
        let ng = n.div_ceil(V::N);
        // [grupo][filtro]: coeficientes e, por canal, os dois estados
        let mut k = [[[c(0.0); 5]; 2]; G];
        let mut z = [[[[c(0.0); 2]; 2]; 2]; G];
        let (mut ga, mut alvo) = ([c(0.0); G], [c(0.0); G]);
        macro_rules! junta {
            ($g:expr, $b:ident => $x:expr) => {{
                let mut a = [0f32; LMAX];
                for (j, y) in a[..V::N].iter_mut().enumerate() {
                    let $b = $g * V::N + j;
                    if $b < n {
                        *y = $x;
                    }
                }
                V::load(&a)
            }};
        }
        for g in 0..ng {
            ga[g] = junta!(g, b => self.gain[b]);
            alvo[g] = junta!(g, b => self.vowel_gain[b]);
            for e in 0..2 {
                for i in 0..5 {
                    k[g][e][i] = junta!(g, b => self.syn[b][e].partes().0[i]);
                }
                for ch in 0..2 {
                    for i in 0..2 {
                        z[g][e][ch][i] = junta!(g, b => self.syn[b][e].partes().1[ch][i]);
                    }
                }
            }
        }
        let ks = c(self.k_smooth);
        for (a, b) in l.iter_mut().zip(r.iter_mut()) {
            let x = [*a, *b];
            let mut s = [0f32; 2];
            let mut sv = [c(0.0); 2];
            for g in 0..ng {
                ga[g] = ga[g] + (alvo[g] - ga[g]) * ks;
                for ch in 0..2 {
                    let mut y = c(x[ch]);
                    for e in 0..2 {
                        let [b0, b1, b2, a1, a2] = k[g][e];
                        let q = &mut z[g][e][ch];
                        let o = b0 * y + q[0];
                        q[0] = limpa(b1 * y - a1 * o + q[1]);
                        q[1] = limpa(b2 * y - a2 * o);
                        y = o;
                    }
                    let y = y * ga[g];
                    if self.simd_rapido {
                        sv[ch] = sv[ch] + y;
                    } else {
                        let mut t = [0f32; LMAX];
                        y.store(&mut t);
                        for q in &t[..V::N.min(n - g * V::N)] {
                            s[ch] += q;
                        }
                    }
                }
            }
            if self.simd_rapido {
                for ch in 0..2 {
                    for j in 0..V::N {
                        s[ch] += pista(&sv[ch], j);
                    }
                }
            }
            if self.makeup_now != self.makeup {
                self.makeup_now += (self.makeup - self.makeup_now) * self.k_smooth;
                if (self.makeup - self.makeup_now).abs() < 1e-6 {
                    self.makeup_now = self.makeup;
                }
            }
            *a = x[0] + (s[0] * self.makeup_now - x[0]) * mix;
            *b = x[1] + (s[1] * self.makeup_now - x[1]) * mix;
        }
        for b in 0..n {
            let (g, j) = (b / V::N, b % V::N);
            self.gain[b] = pista(&ga[g], j);
            for e in 0..2 {
                let q = self.syn[b][e].partes().1;
                for ch in 0..2 {
                    for i in 0..2 {
                        q[ch][i] = pista(&z[g][e][ch][i], j);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    /// serra rica em harmônicos (portadora típica de vocoder)
    fn saw(f: f32, n: usize) -> Vec<f32> {
        (0..n).map(|i| ((i as f32 * f / SR).fract() * 2.0 - 1.0) * 0.3).collect()
    }
    fn band_energy(x: &[f32], lo: f32, hi: f32) -> f32 {
        // energia por DFT grosseira em passos de 25 Hz
        let mut e = 0.0;
        let mut f = lo;
        while f < hi {
            let (mut c, mut s) = (0.0f32, 0.0f32);
            for (i, v) in x.iter().enumerate() {
                let p = std::f32::consts::TAU * f * i as f32 / SR;
                c += v * p.cos();
                s += v * p.sin();
            }
            e += c * c + s * s;
            f += 25.0;
        }
        e
    }
    fn vowel_out(vowel: f32) -> Vec<f32> {
        let mut v = Vocoder::new(SR);
        v.on = true;
        v.vowel = vowel;
        v.update();
        let mut l = saw(110.0, 24_000);
        let mut r = l.clone();
        v.process(&mut l, &mut r, None);
        l[12_000..].to_vec()
    }

    #[test]
    fn vowels_have_their_formants() {
        // A: primeiro formante alto (~800 Hz); I: primeiro formante baixo (~270 Hz) e o segundo alto
        let a = vowel_out(0.0);
        let i = vowel_out(0.5);
        let a_ratio = band_energy(&a, 650.0, 950.0) / band_energy(&a, 200.0, 350.0);
        let i_ratio = band_energy(&i, 650.0, 950.0) / band_energy(&i, 200.0, 350.0);
        assert!(a_ratio > 3.0 * i_ratio, "A {a_ratio} I {i_ratio}");
        let i_f2 = band_energy(&i, 2100.0, 2500.0) / band_energy(&i, 1000.0, 1300.0);
        let a_f2 = band_energy(&a, 2100.0, 2500.0) / band_energy(&a, 1000.0, 1300.0);
        assert!(i_f2 > a_f2, "segundo formante do I {i_f2} vs A {a_f2}");
    }

    #[test]
    fn mic_mode_follows_the_voice() {
        // a voz tem energia só em ~1 kHz: a saída concentra lá; sem voz, quase silêncio
        let mut v = Vocoder::new(SR);
        v.on = true;
        v.mic = true;
        v.sibilance = 0.0;
        v.update();
        let n = 24_000;
        let mic: Vec<f32> = (0..n).map(|i| (std::f32::consts::TAU * 1000.0 * i as f32 / SR).sin() * 0.3).collect();
        let mut l = saw(110.0, n);
        let mut r = l.clone();
        v.process(&mut l, &mut r, Some(&mic));
        let y = &l[12_000..];
        let near = band_energy(y, 900.0, 1100.0);
        let far = band_energy(y, 200.0, 400.0) + band_energy(y, 3000.0, 3500.0);
        assert!(near > 10.0 * far, "perto {near} longe {far}");
        let silent = vec![0.0f32; n];
        let mut l = saw(110.0, n);
        let mut r = l.clone();
        let mut v2 = Vocoder::new(SR);
        v2.on = true;
        v2.mic = true;
        v2.update();
        v2.process(&mut l, &mut r, Some(&silent));
        let rms: f32 = (l[12_000..].iter().map(|x| x * x).sum::<f32>() / 12_000.0).sqrt();
        assert!(rms < 1e-3, "sem voz devia calar: {rms}");
    }

    #[test]
    fn level_stays_close_to_the_synth() {
        let x = saw(110.0, 24_000);
        let rin: f32 = (x[12_000..].iter().map(|v| v * v).sum::<f32>() / 12_000.0).sqrt();
        for vowel in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let y = vowel_out(vowel);
            let rout: f32 = (y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt();
            let db = 20.0 * (rout / rin).log10();
            println!("vogal {vowel}: {db:.1} dB");
            assert!(db.abs() < 6.0, "vogal {vowel}: {db:.1} dB");
        }
    }

    #[test]
    fn off_is_bit_exact() {
        let mut v = Vocoder::new(SR);
        let mut l = saw(220.0, 4800);
        let mut r = l.clone();
        let o = l.clone();
        v.process(&mut l, &mut r, None);
        assert_eq!(l, o);
    }

    #[test]
    fn changing_response_or_bands_while_playing_does_not_click() {
        for change in 0..2 {
            let mut v = Vocoder::new(SR);
            v.on = true;
            let cap = (v.ana.capacity(), v.syn.capacity(), v.centers.capacity());
            let x: Vec<f32> = (0..48_000).map(|i| (std::f32::consts::TAU * 220.0 * i as f32 / SR).sin() * 0.3).collect();
            let mut y = Vec::new();
            for (k, blk) in x.chunks(256).enumerate() {
                if k == 90 {
                    if change == 0 {
                        v.response = 0.9;
                    } else {
                        v.bands = 20;
                    }
                    v.update();
                }
                let mut l = blk.to_vec();
                let mut r = blk.to_vec();
                v.process(&mut l, &mut r, None);
                y.extend_from_slice(&l);
            }
            let step = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0f32, f32::max);
            let at = 90 * 256;
            let normal = step(&y[9600..at - 10]).max(step(&y[at + 4800..]));
            let around = step(&y[at - 10..at + 4800]);
            // antes os filtros voltavam a zero: ~25x o salto normal. Trocar o nº de bandas
            // reafina todos os filtros (sobra uma pequena ondulação, sem degrau)
            let limit = if change == 0 { 1.5 } else { 3.0 };
            assert!(around < normal * limit, "mudança {change}: salto {around} (normal {normal})");
            // nada foi realocado (update roda na thread de áudio)
            assert_eq!((v.ana.capacity(), v.syn.capacity(), v.centers.capacity()), cap);
        }
    }
}
