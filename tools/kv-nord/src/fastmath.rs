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
