//! Filtros "de época" do synth, com o caráter dos filtros dos sintetizadores clássicos.
//!
//! A ideia vem dos sintetizadores modelados de alto nível (como o Diva): o circuito é resolvido
//! sem atraso na realimentação (ZDF, "zero-delay feedback") e cada estágio satura como o seu
//! componente (OTA, transistor, diodo). Para pesar menos na CPU, a não-linearidade é
//! linearizada em volta do ponto de trabalho ("método do pivô"): em vez de iterar até
//! convergir, cada estágio vira um ganho `a = tanh(z)/z` e o circuito inteiro é resolvido de
//! uma vez, como se fosse linear.
//!
//! - modo LEVE: duas passadas por amostra (a segunda corrige o ponto de trabalho com o
//!   resultado da primeira), sem sobreamostragem;
//! - modo ALTA: três passadas e 2x sobreamostrado, para ressonância alta e muita saturação.
//! Uma passada só fica longe demais do circuito resolvido até convergir quando a ressonância
//! é alta e o corte varre (medido: -21 dB com 1, -46 dB com 2), por isso o mínimo é 2.
//!
//! Os modelos são inspirados, não cópias: cada um é o mesmo solver com o lugar e a força da
//! saturação, o alcance da ressonância e o espalhamento dos polos de cada circuito.

use crate::fastmath::Tanh32;

/// tanh(z)/z, sem divisão por z (Padé 3/2 de tanh, exata nos dois extremos e contínua em |z| = 3).
#[inline(always)]
pub fn tanhc(z: f32) -> f32 {
    let z2 = z * z;
    if z2 < 9.0 {
        (27.0 + z2) / (27.0 + 9.0 * z2)
    } else {
        1.0 / z.abs()
    }
}

/// Cascata de 4 polos com realimentação da saída (OTA, escada de transistores ou de diodos).
#[derive(Clone, Copy, Debug)]
pub struct Cascade {
    /// ganho antes da saturação da entrada (0 = entrada linear)
    pub in_sat: f32,
    /// saturação de cada estágio (0 = linear, como um filtro digital)
    pub stage_sat: f32,
    /// realimentação com RESONANCE no máximo (~4 = auto-oscila)
    pub kmax: f32,
    /// quanto o volume perdido com ressonância é devolvido
    pub comp: f32,
    /// corte de cada estágio relativo ao do painel (a escada de diodos tem polos espalhados)
    pub pole: [f32; 4],
    /// peso de cada estágio na saída (y1..y4)
    pub out: [f32; 4],
}

/// Estado variável de 2 polos (SEM, MS-20, CS-80) com amortecimento não-linear.
#[derive(Clone, Copy, Debug)]
pub struct Svf2 {
    pub drive: f32,
    /// Q com RESONANCE em 0 e em 1
    pub q: [f32; 2],
    /// quanto a amplitude da banda aumenta o amortecimento (limita a ressonância como os OTAs)
    pub nl_damp: f32,
    /// passa-altas de 1 polo depois, relativo ao corte (CS-80); 0 = sem
    pub hp: f32,
    /// saturação na saída (o "grito" do MS-20)
    pub out_sat: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum Model {
    Cascade(Cascade),
    Svf2(Svf2),
}

const ALL: [f32; 4] = [1.0; 4];
const Y4: [f32; 4] = [0.0, 0.0, 0.0, 1.0];

/// Oberheim SEM (OB-X, Four/Eight Voice): estado variável de 12 dB, suave, não auto-oscila.
pub const SEM: Model = Model::Svf2(Svf2 { drive: 1.0, q: [0.55, 14.0], nl_damp: 0.6, hp: 0.0, out_sat: 0.0 });
/// Roland IR3109 (Jupiter-8, Juno-60/106, SH-101, JX-8P): 4 polos OTA, limpo e redondo.
pub const IR3109: Model = Model::Cascade(Cascade { in_sat: 0.8, stage_sat: 0.6, kmax: 4.3, comp: 0.3, pole: ALL, out: Y4 });
/// Korg MS-20 (Sallen-Key de 12 dB): ressonância que grita e distorce.
pub const MS20: Model = Model::Svf2(Svf2 { drive: 2.2, q: [0.6, 60.0], nl_damp: 0.12, hp: 0.0, out_sat: 1.6 });
/// Yamaha CS-80: 12 dB com um passa-altas em série, aveludado e largo.
pub const CS80: Model = Model::Svf2(Svf2 { drive: 1.1, q: [0.6, 11.0], nl_damp: 0.4, hp: 0.12, out_sat: 0.0 });
/// SSM 2040/2044 (Prophet-5 rev 2, Polysix, Mono/Poly, PPG): 4 polos OTA mais "gordo".
pub const SSM: Model = Model::Cascade(Cascade { in_sat: 1.1, stage_sat: 1.2, kmax: 4.1, comp: 0.45, pole: ALL, out: Y4 });
/// Curtis CEM 3320 (Prophet-5 rev 3, OB-Xa, OB-8, Memorymoog, Jupiter-6): firme, entrada que satura.
pub const CEM: Model = Model::Cascade(Cascade { in_sat: 1.4, stage_sat: 0.9, kmax: 4.15, comp: 0.5, pole: ALL, out: Y4 });
/// Escada de diodos (TB-303, EMS VCS3): polos espalhados, ressonância fina e ácida.
pub const DIODE: Model = Model::Cascade(Cascade { in_sat: 1.6, stage_sat: 1.6, kmax: 5.2, comp: 0.25, pole: [2.0, 1.0, 1.0, 0.55], out: Y4 });
/// ARP 4072/4075 (2600, Odyssey): escada que segura mais os graves com ressonância.
pub const ARP: Model = Model::Cascade(Cascade { in_sat: 1.2, stage_sat: 1.0, kmax: 4.0, comp: 0.65, pole: ALL, out: Y4 });
/// Digital (D-50, JD-800, M1, JV, Waldorf): 24 dB limpo, sem saturação, não auto-oscila.
pub const DIGITAL: Model = Model::Cascade(Cascade { in_sat: 0.0, stage_sat: 0.0, kmax: 3.7, comp: 0.5, pole: ALL, out: Y4 });

/// Estado de um canal: [integradores | saída anterior de cada estágio (ponto de trabalho)].
pub type State = [f32; 8];

/// Um canal, uma amostra. `g` = tan(pi*fc/sr) já com a taxa de trabalho; `passes` 1 ou 2.
#[inline]
pub fn run(m: &Model, st: &mut State, x: f32, g: f32, res: f32, passes: u32) -> f32 {
    match m {
        Model::Cascade(c) => cascade(c, st, x, g, res, passes),
        Model::Svf2(s) => svf2(s, st, x, g, res),
    }
}

#[inline]
fn cascade(c: &Cascade, st: &mut State, x: f32, g: f32, res: f32, passes: u32) -> f32 {
    let k = res.clamp(0.0, 1.0) * c.kmax;
    let gi = [g * c.pole[0], g * c.pole[1], g * c.pole[2], g * c.pole[3]];
    // ponto de trabalho: a saída de cada estágio na amostra anterior
    let mut y = [st[4], st[5], st[6], st[7]];
    let mut u = 0.0;
    // linear (digital): a solução já é exata na primeira passada
    let passes = if c.in_sat == 0.0 && c.stage_sat == 0.0 { 1 } else { passes.max(1) };
    for _ in 0..passes {
        let zin = x - k * y[3];
        let a0 = if c.in_sat > 0.0 { tanhc(zin * c.in_sat) } else { 1.0 };
        // cada estágio: y = (g a x + s) / (1 + g a)  ->  y = G x + B
        let mut gg = [0f32; 4];
        let mut bb = [0f32; 4];
        let mut prev = a0 * zin;
        for i in 0..4 {
            let a = if c.stage_sat > 0.0 { tanhc((prev - y[i]) * c.stage_sat) } else { 1.0 };
            let ga = gi[i] * a;
            let den = 1.0 / (1.0 + ga);
            gg[i] = ga * den;
            bb[i] = st[i] * den;
            prev = y[i];
        }
        // a cascata inteira: y4 = Gt u + St; com u = a0 (x - k y4), resolvida sem atraso
        let gt = gg[0] * gg[1] * gg[2] * gg[3];
        let s_t = ((bb[0] * gg[1] + bb[1]) * gg[2] + bb[2]) * gg[3] + bb[3];
        let y3 = (gt * a0 * x + s_t) / (1.0 + k * gt * a0);
        u = a0 * (x - k * y3);
        y[0] = gg[0] * u + bb[0];
        y[1] = gg[1] * y[0] + bb[1];
        y[2] = gg[2] * y[1] + bb[2];
        y[3] = gg[3] * y[2] + bb[3];
    }
    let _ = u;
    for i in 0..4 {
        let s = 2.0 * y[i] - st[i];
        st[i] = if s.abs() < 1e-20 { 0.0 } else { s };
        st[i + 4] = if y[i].abs() < 1e-20 { 0.0 } else { y[i] };
    }
    let out = c.out[0] * y[0] + c.out[1] * y[1] + c.out[2] * y[2] + c.out[3] * y[3];
    out * (1.0 + c.comp * k)
}

/// Q do filtro de 2 polos com o botão RESONANCE: cresce de forma exponencial (o fim do curso é
/// onde ele "canta").
#[inline]
pub fn svf2_q(s: &Svf2, res: f32) -> f32 {
    let r = res.clamp(0.0, 1.0);
    s.q[0] * (s.q[1] / s.q[0]).powf(r)
}

/// [lp, bp (integradores) | bp anterior | passa-altas | ...]
#[inline]
fn svf2(s: &Svf2, st: &mut State, x: f32, g: f32, res: f32) -> f32 {
    let q = svf2_q(s, res);
    let bp_prev = st[2];
    let k = 1.0 / q + s.nl_damp * bp_prev * bp_prev;
    let x = if s.drive != 1.0 { (x * s.drive * 0.5).ftanh() * 2.0 / s.drive.max(1.0) } else { x };
    let a1 = 1.0 / (1.0 + g * (g + k));
    let a2 = g * a1;
    let a3 = g * a2;
    let v3 = x - st[1];
    let v1 = a1 * st[0] + a2 * v3;
    let v2 = st[1] + a2 * st[0] + a3 * v3;
    st[0] = 2.0 * v1 - st[0];
    st[1] = 2.0 * v2 - st[1];
    if st[0].abs() < 1e-20 {
        st[0] = 0.0;
    }
    if st[1].abs() < 1e-20 {
        st[1] = 0.0;
    }
    st[2] = v1;
    let mut y = v2;
    if s.hp > 0.0 {
        // passa-altas de 1 polo (TPT) a hp * corte
        let gh = g * s.hp;
        let v = (y - st[3]) * gh / (1.0 + gh);
        let lp = v + st[3];
        st[3] = lp + v;
        y -= lp;
    }
    if s.out_sat > 0.0 {
        y = (y * s.out_sat).ftanh() / s.out_sat;
    }
    y
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::{PI, TAU};
    const SR: f32 = 48_000.0;

    fn tone(m: &Model, f: f32, fc: f32, res: f32, passes: u32) -> f32 {
        let g = (PI * fc / SR).tan();
        let mut st = [0f32; 8];
        let mut acc = 0.0;
        for i in 0..SR as usize {
            let x = (TAU * f * i as f32 / SR).sin() * 0.3;
            let y = run(m, &mut st, x, g, res, passes);
            assert!(y.is_finite());
            if i > SR as usize / 2 {
                acc += y * y;
            }
        }
        (acc / (SR / 2.0)).sqrt() / (0.3 / 2f32.sqrt())
    }

    #[test]
    fn tanhc_matches_tanh() {
        for i in -60..60 {
            let z = i as f32 * 0.1;
            let t = if z == 0.0 { 0.0 } else { z.tanh() };
            assert!((tanhc(z) * z - t).abs() < 0.03, "{z}");
        }
    }

    #[test]
    fn every_model_is_low_pass_and_stable() {
        for m in [SEM, IR3109, MS20, CS80, SSM, CEM, DIODE, ARP, DIGITAL] {
            for passes in [1, 2] {
                let pass = tone(&m, 200.0, 2000.0, 0.0, passes);
                let stop = tone(&m, 12_000.0, 1000.0, 0.0, passes);
                assert!(stop < pass * 0.2, "{m:?}: {pass} {stop}");
                // ressonância no máximo, sinal forte: não explode
                let r = tone(&m, 110.0, 800.0, 1.0, passes);
                assert!(r < 20.0, "{m:?} {r}");
            }
        }
    }

    #[test]
    fn resonance_makes_a_peak() {
        for m in [IR3109, SSM, CEM, ARP, SEM, MS20] {
            let flat = tone(&m, 1000.0, 1000.0, 0.0, 1);
            let peak = tone(&m, 1000.0, 1000.0, 0.85, 1);
            assert!(peak > flat * 1.5, "{m:?}: {flat} {peak}");
        }
    }
}
