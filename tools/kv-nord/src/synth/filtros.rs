//! Filtros do synth: tipos, estado variável, LADDER e os de época.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    Lp12,
    Lp24,
    Ladder,
    BandPass,
    HighPass,
    // filtros de época (vafilter.rs): solver sem atraso, saturação em cada estágio
    /// Oberheim SEM, 12 dB
    Sem,
    /// Roland IR3109 (Jupiter, Juno, SH-101), 24 dB OTA
    Ir3109,
    /// Korg MS-20, 12 dB que grita
    Ms20,
    /// Yamaha CS-80, 12 dB + passa-altas
    Cs80,
    /// SSM 2040/2044 (Prophet-5 rev 2, Polysix, PPG)
    Ssm,
    /// CEM 3320 (Prophet-5 rev 3, OB-Xa, Memorymoog)
    Cem,
    /// escada de diodos (TB-303, VCS3)
    Diode,
    /// ARP 4075 (2600, Odyssey)
    Arp,
    /// digital limpo (D-50, JD-800, M1, Waldorf)
    Digital,
}

impl Filter {
    /// Modelo do filtro de época (None = um dos filtros originais).
    pub fn vintage(self) -> Option<&'static crate::vafilter::Model> {
        use crate::vafilter as vf;
        Some(match self {
            Filter::Sem => &vf::SEM,
            Filter::Ir3109 => &vf::IR3109,
            Filter::Ms20 => &vf::MS20,
            Filter::Cs80 => &vf::CS80,
            Filter::Ssm => &vf::SSM,
            Filter::Cem => &vf::CEM,
            Filter::Diode => &vf::DIODE,
            Filter::Arp => &vf::ARP,
            Filter::Digital => &vf::DIGITAL,
            _ => return None,
        })
    }
}

/// Filtro de época em um canal: LEVE = 2 passadas a 1x; ALTA = 3 passadas a 2x (entrada
/// interpolada, saída com média das duas subamostras); FIEL = como a ALTA, com `run_fiel`.
/// Coeficiente dos filtros de época: calculado uma vez por voz e usado nos dois canais.
#[inline]
pub(super) fn vintage_g(fc: f32, sr: f32, hq: bool) -> f32 {
    if hq {
        crate::fastmath::tan_filter((PI * fc / (2.0 * sr)).min(1.5))
    } else {
        svf_g(fc, sr)
    }
}

#[inline]
pub(super) fn vintage_run(m: &crate::vafilter::Model, st: &mut crate::vafilter::State, xp: &mut f32, x: f32, g: f32, res: f32, hq: bool, fiel: bool) -> f32 {
    if fiel {
        let a = crate::vafilter::run_fiel(m, st, 0.5 * (*xp + x), g, res, 3);
        let b = crate::vafilter::run_fiel(m, st, x, g, res, 3);
        *xp = x;
        0.5 * (a + b)
    } else if hq {
        let a = crate::vafilter::run(m, st, 0.5 * (*xp + x), g, res, 3);
        let b = crate::vafilter::run(m, st, x, g, res, 3);
        *xp = x;
        0.5 * (a + b)
    } else {
        *xp = x;
        crate::vafilter::run(m, st, x, g, res, 2)
    }
}

/// Coeficientes do filtro de estado variável (Simper) para um corte e um Q.
#[derive(Clone, Copy)]
pub(super) struct SvfCoef {
    pub(super) k: f32,
    pub(super) a1: f32,
    pub(super) a2: f32,
    pub(super) a3: f32,
}

#[inline]
pub(super) fn svf_g(f: f32, sr: f32) -> f32 {
    crate::fastmath::tan_filter(PI * f / sr)
}

#[inline]
pub(super) fn svf_coef(g: f32, q: f32) -> SvfCoef {
    let k = 1.0 / q;
    let a1 = 1.0 / (1.0 + g * (g + k));
    let a2 = g * a1;
    let a3 = g * a2;
    SvfCoef { k, a1, a2, a3 }
}

/// Estado variável (Simper): (passa-baixas, passa-banda, passa-altas).
#[inline]
pub(super) fn svf_run(st: &mut [f32; 2], x: f32, c: SvfCoef) -> (f32, f32, f32) {
    let v3 = x - st[1];
    let v1 = c.a1 * st[0] + c.a2 * v3;
    let v2 = st[1] + c.a2 * st[0] + c.a3 * v3;
    st[0] = 2.0 * v1 - st[0];
    st[1] = 2.0 * v2 - st[1];
    if st[0].abs() < 1e-20 {
        st[0] = 0.0;
    }
    if st[1].abs() < 1e-20 {
        st[1] = 0.0;
    }
    (v2, v1, x - c.k * v1 - v2)
}

/// Escada do Moog (4 estágios com saturação, modelo de Huovilainen), 2x sobreamostrado.
/// `s` = [estado dos 4 estágios | tanh de cada estado]. A tanh de cada estágio é calculada
/// uma vez só (logo depois de atualizado) e reaproveitada pelo estágio seguinte e pela
/// próxima passada: 5 tanh por passada em vez de 9, com o resultado idêntico bit a bit.
/// Coeficiente da escada (a 2x): uma vez por voz, usado nos dois canais.
#[inline]
pub(super) fn ladder_g(fc: f32, sr: f32) -> f32 {
    let sr2 = sr * 2.0;
    let fcn = (fc / sr2).min(0.45);
    // ajuste de frequência e de ganho da realimentação (compensa a defasagem)
    1.0 - (-TAU * fcn).exp()
}

#[inline]
pub(super) fn ladder(s: &mut [f32; 8], x: f32, g: f32, res: f32) -> f32 {
    let k = 4.0 * res * 0.98;
    let [mut s0, mut s1, mut s2, mut s3, mut t0, mut t1, mut t2, mut t3] = *s;
    for _ in 0..2 {
        let input = (x - k * s3).ftanh();
        s0 += g * (input - t0);
        t0 = s0.ftanh();
        s1 += g * (t0 - t1);
        t1 = s1.ftanh();
        s2 += g * (t1 - t2);
        t2 = s2.ftanh();
        s3 += g * (t2 - t3);
        t3 = s3.ftanh();
    }
    let y = s3;
    // tira denormais (tanh(0) = 0: o cache continua igual ao estado)
    let mut out = [s0, s1, s2, s3, t0, t1, t2, t3];
    for i in 0..4 {
        if out[i].abs() < 1e-20 {
            out[i] = 0.0;
            out[i + 4] = 0.0;
        }
    }
    *s = out;
    // compensa a perda de volume com ressonância (como o Minimoog com o "loudness")
    y * (1.0 + 0.6 * k)
}

/// A mesma escada com a saída num estágio antes do último (Voyager, Sub 37, Moog One): 1 = 18 dB
/// (3º estágio), 2 = 12 dB (2º), 3 = 6 dB (1º). A ressonância continua vindo do 4º estágio, como
/// no circuito, por isso ela fica mais mansa nas inclinações menores.
#[inline]
pub(super) fn ladder_tap(s: &mut [f32; 8], x: f32, g: f32, res: f32, slope: u8) -> f32 {
    let k = 4.0 * res * 0.98;
    let [mut s0, mut s1, mut s2, mut s3, mut t0, mut t1, mut t2, mut t3] = *s;
    for _ in 0..2 {
        let input = (x - k * s3).ftanh();
        s0 += g * (input - t0);
        t0 = s0.ftanh();
        s1 += g * (t0 - t1);
        t1 = s1.ftanh();
        s2 += g * (t1 - t2);
        t2 = s2.ftanh();
        s3 += g * (t2 - t3);
        t3 = s3.ftanh();
    }
    let y = match slope {
        1 => s2,
        2 => s1,
        _ => s0,
    };
    let mut out = [s0, s1, s2, s3, t0, t1, t2, t3];
    for i in 0..4 {
        if out[i].abs() < 1e-20 {
            out[i] = 0.0;
            out[i + 4] = 0.0;
        }
    }
    *s = out;
    y * (1.0 + 0.6 * k)
}
