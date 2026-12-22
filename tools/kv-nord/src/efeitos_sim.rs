//! Os efeitos sozinhos, fora do motor, para a simulação de SIMD (`kv-bench simd efeitos` e testes).
//!
//! O custo de um efeito não depende da SOBREAMOSTRAGEM: ela muda só as vozes do synth, o órgão e o
//! FM (a válvula e o pedal do AMP rodam sempre a 4x). Por isso aqui há um caso só, e não três.
use crate::{ampsim::AmpSim, kvfx::*, tape::Tape, vocoder::Vocoder, warmth::Warmth};

/// Um efeito ligado: recebe os dois canais e devolve por cima.
pub type Toca = Box<dyn FnMut(&mut [f32], &mut [f32])>;

pub struct Efeito {
    pub nome: &'static str,
    /// a simulação calcula alguma coisa dele em SIMD (os outros ficam como são)
    pub coberto: bool,
    monta: fn(f32, u8, bool) -> Toca,
}

impl Efeito {
    /// `simd`: 0 (como o motor toca), 4 ou 8; `rapido`: seno, exponencial etc. por polinômio.
    pub fn novo(&self, sr: f32, simd: u8, rapido: bool) -> Toca {
        (self.monta)(sr, simd, rapido)
    }
}

fn kvfx(sr: f32, simd: u8, rapido: bool, liga: impl FnOnce(&mut KvFx)) -> Toca {
    let mut f = KvFx::new(sr);
    (f.simd, f.simd_rapido) = (simd, rapido);
    liga(&mut f);
    f.amp_changed();
    f.reverb_changed();
    Box::new(move |l, r| f.process_block(l, r, 120.0))
}
fn mod1(sr: f32, s: u8, q: bool, t: Mod1) -> Toca {
    kvfx(sr, s, q, |f| (f.mod1, f.mod1_rate, f.mod1_amount) = (t, 3.0, 0.7))
}
fn mod2(sr: f32, s: u8, q: bool, t: Mod2) -> Toca {
    kvfx(sr, s, q, |f| (f.mod2, f.mod2_rate, f.mod2_amount) = (t, 0.9, 0.7))
}
fn amp(sr: f32, s: u8, q: bool, t: Amp) -> Toca {
    kvfx(sr, s, q, |f| (f.amp, f.drive, f.bass, f.mid, f.treble) = (t, 0.6, 0.3, -0.2, 0.4))
}
fn reverb(sr: f32, s: u8, q: bool, t: Reverb) -> Toca {
    kvfx(sr, s, q, |f| (f.reverb, f.reverb_mix) = (t, 0.5))
}
fn rig(sr: f32, simd: u8, rapido: bool, pre: u8, cab: u8) -> Toca {
    let mut a = AmpSim::new(sr);
    (a.simd, a.simd_rapido) = (simd, rapido);
    (a.on, a.pre, a.pre_drive, a.cab, a.amp_gain, a.mic) = (true, pre, 0.5, cab, 0.6, 1);
    a.update();
    Box::new(move |l, r| a.process(l, r))
}
fn calor(sr: f32, simd: u8, carater: u8) -> Toca {
    let mut w = Warmth::new(sr);
    (w.simd, w.amount, w.character) = (simd, 0.6, carater);
    Box::new(move |l, r| w.process(l, r))
}
fn fita(sr: f32, simd: u8) -> Toca {
    let mut t = Tape::new(sr);
    (t.simd, t.on, t.drive_db) = (simd, true, 6.0);
    t.update();
    Box::new(move |l, r| t.process(l, r))
}
fn vocoder(sr: f32, simd: u8, rapido: bool, bandas: usize) -> Toca {
    let mut v = Vocoder::new(sr);
    (v.simd, v.simd_rapido) = (simd, rapido);
    (v.on, v.bands, v.vowel, v.mix) = (true, bandas, 0.4, 0.9);
    v.update();
    Box::new(move |l, r| v.process(l, r, None))
}

macro_rules! ef {
    ($n:expr, $c:expr, $f:expr) => {
        Efeito { nome: $n, coberto: $c, monta: $f }
    };
}

pub const EFEITOS: [Efeito; 36] = [
    ef!("AMP Small (válvula 4x)", true, |a, b, c| amp(a, b, c, Amp::Small)),
    ef!("AMP JC (válvula 4x)", true, |a, b, c| amp(a, b, c, Amp::Jc)),
    ef!("AMP Twin (válvula 4x)", true, |a, b, c| amp(a, b, c, Amp::Twin)),
    ef!("AMP Rotary (válvula 4x)", true, |a, b, c| amp(a, b, c, Amp::Rotary)),
    ef!("AMP LP", true, |a, b, c| amp(a, b, c, Amp::LowPass)),
    ef!("AMP HP", true, |a, b, c| amp(a, b, c, Amp::HighPass)),
    ef!("AMP PEDAL OD (4x)", true, |a, b, c| amp(a, b, c, Amp::Pedal)),
    ef!("RIG válvula", true, |a, b, c| rig(a, b, c, 5, 2)),
    ef!("RIG transistor", true, |a, b, c| rig(a, b, c, 1, 1)),
    ef!("REVERB Booth", true, |a, b, c| reverb(a, b, c, Reverb::Booth)),
    ef!("REVERB Room", true, |a, b, c| reverb(a, b, c, Reverb::Room)),
    ef!("REVERB Stage", true, |a, b, c| reverb(a, b, c, Reverb::Stage)),
    ef!("REVERB Hall", true, |a, b, c| reverb(a, b, c, Reverb::Hall)),
    ef!("REVERB Cathedral", true, |a, b, c| reverb(a, b, c, Reverb::Cathedral)),
    ef!("REVERB Spring", false, |a, b, c| reverb(a, b, c, Reverb::Spring)),
    ef!("VOCODER 20 bandas", true, |a, b, c| vocoder(a, b, c, 20)),
    ef!("VOCODER 10 bandas", true, |a, b, c| vocoder(a, b, c, 10)),
    ef!("CALOR 0", true, |a, b, _| calor(a, b, 0)),
    ef!("CALOR 1", true, |a, b, _| calor(a, b, 1)),
    ef!("CALOR 2", true, |a, b, _| calor(a, b, 2)),
    ef!("FITA", true, |a, b, _| fita(a, b)),
    ef!("MOD2 Phaser", true, |a, b, c| mod2(a, b, c, Mod2::Phaser)),
    ef!("MOD2 Vibe", true, |a, b, c| mod2(a, b, c, Mod2::Vibe)),
    ef!("MOD2 Ensemble", true, |a, b, c| mod2(a, b, c, Mod2::Ensemble)),
    ef!("MOD1 Wah", true, |a, b, c| mod1(a, b, c, Mod1::Wah)),
    ef!("MOD1 AutoWah", true, |a, b, c| mod1(a, b, c, Mod1::AutoWah)),
    ef!("MOD1 Tremolo", false, |a, b, c| mod1(a, b, c, Mod1::Tremolo)),
    ef!("MOD1 AutoPan", false, |a, b, c| mod1(a, b, c, Mod1::AutoPan)),
    ef!("MOD1 RingMod", false, |a, b, c| mod1(a, b, c, Mod1::RingMod)),
    ef!("MOD1 Pump", false, |a, b, c| mod1(a, b, c, Mod1::Pump)),
    ef!("MOD1 Suitcase", false, |a, b, c| mod1(a, b, c, Mod1::Lamp)),
    ef!("MOD2 Chorus", false, |a, b, c| mod2(a, b, c, Mod2::Chorus)),
    ef!("MOD2 Flanger", false, |a, b, c| mod2(a, b, c, Mod2::Flanger)),
    ef!("MOD2 Spin", false, |a, b, c| mod2(a, b, c, Mod2::Spin)),
    ef!("MOD2 Detune", false, |a, b, c| mod2(a, b, c, Mod2::Detune)),
    ef!("COMP + DELAY", false, |a, b, c| kvfx(a, b, c, |f| {
        (f.comp_on, f.comp_amount) = (true, 0.6);
        (f.delay_on, f.delay_ms, f.delay_fb, f.delay_mix) = (true, 300.0, 0.4, 0.4);
    })),
];

/// Som de teste: dois acordes dente de serra diferentes por canal, com chiado, e um trecho de
/// silêncio no fim (para as caudas).
pub fn entrada(sr: f32, n: usize) -> [Vec<f32>; 2] {
    let mut semente = 0x1234_5678u32;
    let mut canal = |k: f32| -> Vec<f32> {
        (0..n)
            .map(|i| {
                semente = semente.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                if i > n * 4 / 5 {
                    return 0.0;
                }
                let t = i as f32 / sr;
                let forca = 0.25 * (1.0 - (t * 2.0).fract() * 0.8);
                let onda: f32 = [110.0, 138.6, 164.8, 220.0].iter().map(|f| (f * k * t).fract() - 0.5).sum();
                forca * onda + 0.01 * (semente as f32 / u32::MAX as f32 - 0.5)
            })
            .collect()
    };
    [canal(1.0), canal(1.007)]
}

#[cfg(all(test, target_arch = "x86_64"))]
mod tests {
    use super::*;

    fn som(e: &Efeito, sr: f32, simd: u8, rapido: bool) -> [Vec<f32>; 2] {
        let [mut l, mut r] = entrada(sr, sr as usize * 2);
        let mut f = e.novo(sr, simd, rapido);
        let (mut i, mut k) = (0, 0);
        // blocos de tamanhos variados
        while i < l.len() {
            let n = [256, 1, 480, 37, 1024][k % 5].min(l.len() - i);
            f(&mut l[i..i + n], &mut r[i..i + n]);
            i += n;
            k += 1;
        }
        [l, r]
    }

    #[test]
    fn simd_efeitos_iguais_bit_a_bit() {
        for e in &EFEITOS {
            for sr in [44_100.0, 48_000.0] {
                let a = som(e, sr, 0, false);
                assert!(a[0].iter().any(|x| x.abs() > 0.01), "{} mudo", e.nome);
                for simd in [4, 8] {
                    let b = som(e, sr, simd, false);
                    for c in 0..2 {
                        let d = a[c].iter().zip(&b[c]).position(|(x, y)| x.to_bits() != y.to_bits());
                        assert!(d.is_none(), "{} simd {simd} {sr}: canal {c}, amostra {d:?}", e.nome);
                    }
                }
            }
        }
    }

    #[test]
    fn simd_rapido_dos_efeitos_muda_pouco() {
        for e in &EFEITOS {
            let (a, b) = (som(e, 48_000.0, 0, false), som(e, 48_000.0, 8, true));
            let d = (0..2).flat_map(|c| a[c].iter().zip(&b[c])).fold(0f32, |m, (x, y)| m.max((x - y).abs()));
            assert!(d < 1e-3, "{}: diferença {:.0} dBFS", e.nome, 20.0 * d.log10());
        }
    }
}
