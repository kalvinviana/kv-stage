//! Funções matemáticas rápidas para o áudio, com a mesma precisão das da biblioteca padrão.
//!
//! `tanh` aparece em quase toda saturação do motor (filtro escada, válvulas, fita, AMP,
//! CALOR...) e a versão da biblioteca C (`tanhf`) é lenta: passa por `expm1f`. Aqui ela é
//! feita com uma fração racional (abaixo de 2) e uma exponencial em f32 (acima), sem chamar
//! a biblioteca: erro de até ~2e-7 (3 ulp perto de ±1), da mesma ordem da `tanhf`. A diferença
//! no som fica abaixo de -130 dB: inaudível.

/// e^(2a) para 0 <= a <= 9,5, em f64 (erro relativo < 1e-13).
#[inline(always)]
fn exp_2a(a: f64) -> f64 {
    // e^(2a) = 2^y = 2^k · e^r, com k inteiro e |r| <= ln2/2
    let y = 2.0 * std::f64::consts::LOG2_E * a;
    // 1,5·2^52: somar e subtrair arredonda para o inteiro mais próximo sem chamar floor()
    const MAGIC: f64 = 6_755_399_441_055_744.0;
    let kb = y + MAGIC;
    let k = kb - MAGIC;
    let r = (y - k) * std::f64::consts::LN_2;
    // Taylor de grau 10 (|r| <= 0,347: erro < 1e-13)
    const C: [f64; 11] = [
        1.0 / 3_628_800.0,
        1.0 / 362_880.0,
        1.0 / 40_320.0,
        1.0 / 5_040.0,
        1.0 / 720.0,
        1.0 / 120.0,
        1.0 / 24.0,
        1.0 / 6.0,
        0.5,
        1.0,
        1.0,
    ];
    let mut p = C[0];
    for &c in &C[1..] {
        p = p * r + c;
    }
    // os 12 bits de baixo de kb guardam k (0..28); k + 1023 vira o expoente de 2^k
    p * f64::from_bits(kb.to_bits().wrapping_add(1023) << 52)
}

/// Tangente hiperbólica em f32, erro de no máximo ~2e-7 (3 ulp perto de ±1; -134 dB).
///
/// Abaixo de 2 usa uma fração racional (Padé 7/6: erro < 1,2e-8, sem exponencial); acima,
/// `1 - 2/(e^(2a)+1)` com uma exponencial em f32 (2^k · polinômio de grau 6). É ~2,5x mais
/// rápida que a versão em f64 que estava aqui, e a diferença no som fica abaixo de -130 dB.
/// As curvas com polarização continuam em f64 (`tanh64`, `tanh_offset`).
#[inline]
pub fn tanh(x: f32) -> f32 {
    let a = x.abs();
    if a < 2.0 {
        let x2 = x * x;
        let n = x * (135_135.0 + x2 * (17_325.0 + x2 * (378.0 + x2)));
        let d = 135_135.0 + x2 * (62_370.0 + x2 * (3_150.0 + x2 * 28.0));
        return n / d;
    }
    if !(a <= 9.0) {
        // NaN passa direto; acima de 9 tanh já é 1 em f32
        return if a.is_nan() { x } else { 1f32.copysign(x) };
    }
    // e^(2a) = 2^y = 2^k · e^r, com k = round(y) (y entre 5,7 e 26) e |r| <= ln2/2
    let y = 2.0 * std::f32::consts::LOG2_E * a;
    let k = (y + 0.5) as i32;
    let r = (y - k as f32) * std::f32::consts::LN_2;
    let p = 1.0 + r * (1.0 + r * (0.5 + r * (1.0 / 6.0 + r * (1.0 / 24.0 + r * (1.0 / 120.0 + r * (1.0 / 720.0))))));
    let e = p * f32::from_bits(((k + 127) as u32) << 23);
    (1.0 - 2.0 / (e + 1.0)).copysign(x)
}

/// Tangente hiperbólica em f64 (erro relativo < 1e-12), para as curvas com polarização.
#[inline]
pub fn tanh64(x: f64) -> f64 {
    let a = x.abs();
    if a.is_nan() {
        return x;
    }
    if a < 1e-4 {
        return x - x * x * x * (1.0 / 3.0) + x * x * x * x * x * (2.0 / 15.0);
    }
    if a > 19.0 {
        return 1f64.copysign(x);
    }
    (1.0 - 2.0 / (exp_2a(a) + 1.0)).copysign(x)
}

/// `tanh(x + b) - tanh(b)` (curva de válvula polarizada, zero no zero), com `tb = tanh64(b)`.
///
/// Em f32 essa diferença perde quase todos os dígitos quando o sinal é pequeno: com x = 0,001,
/// o erro de arredondamento das duas tanh vira ~-85 dB de ruído/distorção em cima do sinal.
/// Aqui a conta é feita em f64 e só o resultado vai para f32: ruído de cálculo abaixo de
/// -200 dB, com uma exponencial só (a `tanh(b)` fica guardada).
#[inline]
pub fn tanh_offset(x: f32, b: f32, tb: f64) -> f32 {
    (tanh64(f64::from(x) + f64::from(b)) - tb) as f32
}

/// `x.ftanh()`: troca direta de `x.tanh()`.
pub trait Tanh32 {
    fn ftanh(self) -> Self;
}
impl Tanh32 for f32 {
    #[inline(always)]
    fn ftanh(self) -> f32 {
        tanh(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tanh_is_close_to_exact() {
        let mut x = 1e-9f32;
        let mut worst = 0i64;
        while x < 20.0 {
            for v in [x, -x] {
                let want = f64::from(v).tanh() as f32;
                let got = tanh(v);
                worst = worst.max((i64::from(got.to_bits()) - i64::from(want.to_bits())).abs());
            }
            x *= 1.0003;
        }
        assert!(worst <= 4, "{worst} ulp");
        assert_eq!(tanh(0.0), 0.0);
        assert_eq!(tanh(f32::INFINITY), 1.0);
        assert_eq!(tanh(f32::NEG_INFINITY), -1.0);
        assert!(tanh(f32::NAN).is_nan());
    }

    #[test]
    fn tanh_offset_is_precise_for_small_signals() {
        for b in [0.0f32, 0.024, 0.3, 0.5] {
            let tb = tanh64(f64::from(b));
            for x in [1e-6f32, -3e-5, 1e-3, -0.02, 0.4, -2.0, 7.0] {
                let want = ((f64::from(x) + f64::from(b)).tanh() - f64::from(b).tanh()) as f32;
                let got = tanh_offset(x, b, tb);
                assert!((got - want).abs() <= want.abs() * 2e-7 + 1e-30, "b={b} x={x}: {got} vs {want}");
            }
        }
    }
}

/// 2^x em f32 sem a biblioteca C (erro relativo < 2e-7, ~1 ulp). Para |x| <= 120.
#[inline]
pub fn exp2(x: f32) -> f32 {
    let x = x.clamp(-120.0, 120.0);
    // 1,5·2^23: somar e subtrair arredonda para o inteiro mais próximo sem chamar round()
    const MAGIC: f32 = 12_582_912.0;
    let kb = x + MAGIC;
    let k = kb - MAGIC;
    let r = (x - k) * std::f32::consts::LN_2; // |r| <= 0,347
    // Taylor de e^r, grau 7 (erro < 6e-9)
    let p = 1.0 + r * (1.0 + r * (0.5 + r * (1.0 / 6.0 + r * (1.0 / 24.0 + r * (1.0 / 120.0 + r * (1.0 / 720.0 + r * (1.0 / 5040.0)))))));
    // os bits de baixo de kb guardam k (com sinal, em complemento de 2 dentro da mantissa)
    let ki = (kb.to_bits() as i32).wrapping_sub(MAGIC.to_bits() as i32);
    p * f32::from_bits(((ki + 127) as u32) << 23)
}

/// log2(x) em f32 para x > 0 normal (erro de ~1 ulp do resultado).
#[inline]
pub fn log2(x: f32) -> f32 {
    let b = x.to_bits();
    let mut e = ((b >> 23) & 0xff) as i32 - 127;
    let mut m = f32::from_bits((b & 0x007f_ffff) | 0x3f80_0000); // [1, 2)
    if m > std::f32::consts::SQRT_2 {
        m *= 0.5;
        e += 1;
    }
    // ln(m) = 2·atanh(s), s = (m-1)/(m+1), |s| <= 0,172 (série até s^9: erro < 3e-10)
    let s = (m - 1.0) / (m + 1.0);
    let s2 = s * s;
    let ln = 2.0 * s * (1.0 + s2 * (1.0 / 3.0 + s2 * (0.2 + s2 * (1.0 / 7.0 + s2 * (1.0 / 9.0)))));
    e as f32 + ln * std::f32::consts::LOG2_E
}

/// tan(x) em f32 para 0 <= x <= 1,5 (coeficiente dos filtros: tan(π·fc/taxa) com fc até 0,45
/// da taxa). Seno e cosseno por Taylor em f64 (erro de ~1 ulp em todo o trecho).
#[inline]
pub fn tan_filter(x: f32) -> f32 {
    // em f64: perto de 1,5 o cosseno é pequeno e em f32 perderia precisão
    let x = x as f64;
    let x2 = x * x;
    // sen até x^15 e cos até x^16 (|x| <= 1,5: termos seguintes < 3e-11)
    let s = x * (1.0 + x2 * (-1.0 / 6.0 + x2 * (1.0 / 120.0 + x2 * (-1.0 / 5040.0 + x2 * (1.0 / 362_880.0 + x2 * (-1.0 / 39_916_800.0 + x2 * (1.0 / 6_227_020_800.0 + x2 * (-1.0 / 1_307_674_368_000.0))))))));
    let c = 1.0 + x2 * (-0.5 + x2 * (1.0 / 24.0 + x2 * (-1.0 / 720.0 + x2 * (1.0 / 40_320.0 + x2 * (-1.0 / 3_628_800.0 + x2 * (1.0 / 479_001_600.0 + x2 * (-1.0 / 87_178_291_200.0 + x2 * (1.0 / 20_922_789_888_000.0))))))));
    (s / c) as f32
}

/// sen(2π·p) com a fase `p` em voltas (qualquer valor), sem a biblioteca C. Erro < 1e-7: para
/// LFOs e modulações (a senoide de um oscilador audível continua com a da biblioteca).
#[inline]
pub fn sin_turns(p: f32) -> f32 {
    const MAGIC: f32 = 12_582_912.0;
    // x em [-0,5, 0,5]
    let mut x = p - ((p + MAGIC) - MAGIC);
    // espelha para [-0,25, 0,25]: sen(π - a) = sen(a)
    if x > 0.25 {
        x = 0.5 - x;
    } else if x < -0.25 {
        x = -0.5 - x;
    }
    let a = x * std::f32::consts::TAU; // |a| <= π/2
    let a2 = a * a;
    a * (1.0 + a2 * (-1.0 / 6.0 + a2 * (1.0 / 120.0 + a2 * (-1.0 / 5040.0 + a2 * (1.0 / 362_880.0 + a2 * (-1.0 / 39_916_800.0))))))
}

#[cfg(test)]
mod testes_rapidas {
    use super::*;

    #[test]
    fn exp2_log2_tan_conferem_com_a_biblioteca() {
        let mut pior = [0f64; 3];
        for i in 0..200_000 {
            let x = -30.0 + 60.0 * i as f32 / 200_000.0;
            let r = (exp2(x) as f64 / (x as f64).exp2() - 1.0).abs();
            pior[0] = pior[0].max(r);
            let y = 1e-6 * 2f32.powf(40.0 * i as f32 / 200_000.0);
            pior[1] = pior[1].max((log2(y) as f64 - (y as f64).log2()).abs() / (y as f64).log2().abs().max(1.0));
            let t = 1.5 * i as f32 / 200_000.0;
            if t > 1e-6 {
                pior[2] = pior[2].max((tan_filter(t) as f64 / (t as f64).tan() - 1.0).abs());
            }
        }
        let mut ps = 0f64;
        for i in 0..200_000 {
            let p = -3.0 + 6.0 * i as f32 / 200_000.0;
            ps = ps.max((sin_turns(p) as f64 - (std::f64::consts::TAU * p as f64).sin()).abs());
        }
        assert!(ps < 3e-7, "sin {ps}");
        assert!(pior[0] < 4e-7, "exp2 {}", pior[0]);
        assert!(pior[1] < 2.5e-7, "log2 {}", pior[1]);
        assert!(pior[2] < 4e-7, "tan {}", pior[2]);
    }
}
