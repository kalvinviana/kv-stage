//! As formas de onda do ANALOG e o reforço do grave.

use super::*;

/// REALISMO: 2º e 3º harmônicos de uma nota grave, para ela aparecer também acima de 200 Hz.
#[inline(always)]
pub(super) fn enche_grave(x: f32, k: f32) -> f32 {
    x + k * x * x * (0.3 + 0.3 * x)
}

/// REALISMO: quanto cada motor abre (cents de cada lado e volume das cópias). Os motores de cordas,
/// vozes e tabelas abrem bastante; os de ataque percussivo (corda dedilhada, FM) pouco, para não
/// virar outro instrumento; a marimba não abre.
pub(super) fn corpo_motor(e: Engine, sub: u8) -> (f32, f32) {
    match e {
        Engine::Physical => match sub {
            0 => (2.5, 0.45),
            4 => (1.0, 0.25),
            _ => (7.0, 0.7),
        },
        Engine::Fm | Engine::Vpm => (4.0, 0.6),
        Engine::Fm4 => (4.5, 0.6),
        Engine::RingAm => (3.5, 0.5),
        Engine::Ipd => (5.0, 0.6),
        Engine::PhaseDist => (6.0, 0.65),
        Engine::Additive | Engine::Coupled => (5.5, 0.65),
        Engine::FilterBank => (3.5, 0.55),
        Engine::Resynth => (2.5, 0.45),
        Engine::Noise => (0.0, 0.8),
        Engine::Granular | Engine::Formant => (9.0, 0.8),
        Engine::Ensemble | Engine::La => (6.5, 0.7),
        Engine::Analog | Engine::Wavetable | Engine::Dco | Engine::Ppg | Engine::Vector | Engine::VcoSub => (8.0, 0.75),
    }
}

/// Formas MISC (como as "estendidas" do Nord: ESAW e ESQUARE). Cada uma soma à forma básica
/// cópias dela 2x e 3x (serra) ou 3x e 5x (quadrada) mais agudas, todas com polyBLEP e na mesma
/// fase (sem batimento): a serra ganha os harmônicos 2, 3, 4 e 6 (meio "metal") e a quadrada os
/// 3, 5, 9 e 15 (mais brilho). Uma cópia que passaria de 0,45 da taxa sai, para não serrilhar.
/// OSC CTRL leva a forma até a senoide (o SHAPE do Nord).
#[inline]
pub(super) fn misc_wave(wave: Wave, ph: f32, dt: f32, ctrl: f32) -> f32 {
    let saw = |m: f32| {
        let d = dt * m;
        if d > 0.45 {
            return 0.0;
        }
        let p = (ph * m).fract();
        2.0 * p - 1.0 - blep(p, d)
    };
    let sq = |m: f32| {
        let d = dt * m;
        if d > 0.45 {
            return 0.0;
        }
        let p = (ph * m).fract();
        let mut y = if p < 0.5 { 1.0 } else { -1.0 };
        y += blep(p, d);
        let mut t2 = p - 0.5;
        if t2 < 0.0 {
            t2 += 1.0;
        }
        y - blep(t2, d)
    };
    let y = if wave == Wave::ESaw {
        (saw(1.0) + 0.35 * saw(2.0) + 0.2 * saw(3.0)) * 0.72
    } else {
        (sq(1.0) + 0.3 * sq(3.0) + 0.15 * sq(5.0)) * 0.7
    };
    if ctrl > 0.0 {
        y + ((TAU * ph).sin() - y) * ctrl
    } else {
        y
    }
}

/// Osciladores do motor ANALOG de uma voz (unison/super-saw, 2º oscilador e sub), na taxa `sr`
/// (a base, ou 4x com a SOBREAMOSTRAGEM). `leak` = vazamento do integrador do triângulo.
#[allow(clippy::too_many_arguments)]
#[inline]
pub(super) fn analog_bank(
    v: &mut Voice,
    wave: Wave,
    uni: usize,
    ctrl: f32,
    f: f32,
    sr: f32,
    leak: f32,
    uni_det: &[f32; MAX_OSC],
    pan_g: &[(f32, f32); MAX_OSC],
    osc2_level: f32,
    osc2_wave: Osc2Wave,
    osc2_ratio: f32,
    duo: bool,
    sub_level: f32,
    osc3: (f32, Osc2Wave, f32),
) -> (f32, f32) {
        let mut l = 0f32;
        let mut rr = 0f32;
        let n_osc = if wave == Wave::SuperSaw { MAX_OSC.min(7) } else { uni };
        for k in 0..n_osc {
            // espalhamento: unison (ou as 7 serras do super-saw); o pan está em `pan_g`
            let det = if wave == Wave::SuperSaw {
                const D: [f32; 7] = [0.0, -0.11, 0.11, -0.063, 0.063, -0.019, 0.019];
                D[k] * (0.05 + 0.95 * ctrl) * (1.0 + 0.2 * (uni as f32 - 1.0))
            } else {
                uni_det[k]
            };
            let fk = f * (1.0 + det);
            let dt = (fk / sr).min(0.45);
            let o = &mut v.osc[k];
            let y = match wave {
                Wave::Saw => {
                    if ctrl < 0.02 {
                        let y = 2.0 * o.ph - 1.0 - blep(o.ph, dt);
                        o.ph += dt;
                        if o.ph >= 1.0 {
                            o.ph -= 1.0;
                        }
                        y
                    } else {
                        // sync: escravo 1..5x mais agudo, zerado pelo mestre
                        let ratio = 1.0 + 4.0 * ctrl;
                        let sdt = (dt * ratio).min(0.45);
                        o.ph += dt;
                        if o.ph >= 1.0 {
                            o.ph -= 1.0;
                            o.slave = o.ph * ratio;
                        }
                        let y = 2.0 * o.slave - 1.0 - blep(o.slave, sdt);
                        o.slave += sdt;
                        if o.slave >= 1.0 {
                            o.slave -= 1.0;
                        }
                        y
                    }
                }
                Wave::SuperSaw => {
                    let y = 2.0 * o.ph - 1.0 - blep(o.ph, dt);
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    // a do centro fica, as de lado entram com OSC CTRL
                    if k == 0 {
                        y
                    } else {
                        y * (0.25 + 0.6 * ctrl)
                    }
                }
                Wave::Pulse => {
                    let pw = 0.5 - 0.45 * ctrl;
                    let mut y = if o.ph < pw { 1.0 } else { -1.0 };
                    y += blep(o.ph, dt);
                    let mut t2 = o.ph - pw;
                    if t2 < 0.0 {
                        t2 += 1.0;
                    }
                    y -= blep(t2, dt);
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    y
                }
                Wave::Triangle => {
                    // quadrado integrado (com polyBLEP) = triângulo sem serrilhado
                    let mut sq = if o.ph < 0.5 { 1.0 } else { -1.0 };
                    sq += blep(o.ph, dt);
                    let mut t2 = o.ph - 0.5;
                    if t2 < 0.0 {
                        t2 += 1.0;
                    }
                    sq -= blep(t2, dt);
                    o.tri = o.tri * leak + sq * 4.0 * dt;
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    // OSC CTRL dobra a onda (mais harmônicos)
                    let g = 1.0 + 3.0 * ctrl;
                    (o.tri * g * PI * 0.5).sin()
                }
                Wave::ESaw | Wave::ESquare => {
                    let y = misc_wave(wave, o.ph, dt, ctrl);
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    y
                }
                Wave::Sine => {
                    // OSC CTRL = realimentação (de senoide até quase serra)
                    let y = (TAU * o.ph + o.fb * ctrl * 1.6).sin();
                    o.fb = 0.5 * (o.fb + y);
                    o.ph += dt;
                    if o.ph >= 1.0 {
                        o.ph -= 1.0;
                    }
                    y
                }
            };
            l += y * pan_g[k].0;
            rr += y * pan_g[k].1;
        }
        let norm = if wave == Wave::SuperSaw { 0.5 } else { 1.0 / (n_osc as f32).sqrt() };
        l *= norm * std::f32::consts::SQRT_2;
        rr *= norm * std::f32::consts::SQRT_2;
        // 2º oscilador (no DUO, na nota mais aguda) e sub-oscilador, no centro
        if osc2_level > 0.0 {
            let f2 = if duo { f * (v.freq2 / v.freq.max(1.0)) } else { f } * osc2_ratio;
            let dt2 = (f2 / sr).min(0.45);
            let y2 = if osc2_wave == Osc2Wave::Ring {
                // anel: OSC 1 vezes uma quadrada do OSC 2
                let q = simple_osc(&mut v.osc2, dt2, Osc2Wave::Pulse);
                (l + rr) * 0.5 * q
            } else {
                simple_osc(&mut v.osc2, dt2, osc2_wave)
            } * osc2_level;
            l += y2;
            rr += y2;
        }
        // 3º oscilador (Minimoog, Voyager): sempre na nota tocada, no centro
        let (osc3_level, osc3_wave, osc3_ratio) = osc3;
        if osc3_level > 0.0 {
            let y3 = simple_osc(&mut v.osc3, (f * osc3_ratio / sr).min(0.45), osc3_wave) * osc3_level;
            l += y3;
            rr += y3;
        }
        if sub_level > 0.0 {
            let mut o = Osc { ph: v.sub_ph, ..Default::default() };
            let y = simple_osc(&mut o, (f * 0.5 / sr).min(0.45), Osc2Wave::Pulse) * sub_level;
            v.sub_ph = o.ph;
            l += y;
            rr += y;
        }
        (l, rr)
}

/// Oscilador simples (2º oscilador e sub): serra, quadrada, triângulo ou senoide, sem serrilhado.
#[inline]
pub(super) fn simple_osc(o: &mut Osc, dt: f32, w: Osc2Wave) -> f32 {
    let p = o.ph;
    let y = match w {
        Osc2Wave::Saw => 2.0 * p - 1.0 - blep(p, dt),
        Osc2Wave::Pulse | Osc2Wave::Ring => {
            let mut y = if p < 0.5 { 1.0 } else { -1.0 };
            y += blep(p, dt);
            let t2 = if p < 0.5 { p + 0.5 } else { p - 0.5 };
            y - blep(t2, dt)
        }
        Osc2Wave::Triangle => {
            let mut sq = if p < 0.5 { 1.0 } else { -1.0 };
            sq += blep(p, dt);
            let t2 = if p < 0.5 { p + 0.5 } else { p - 0.5 };
            sq -= blep(t2, dt);
            o.tri = o.tri * 0.9995 + sq * 4.0 * dt;
            o.tri
        }
        Osc2Wave::Sine => (TAU * p).sin(),
    };
    o.ph += dt;
    if o.ph >= 1.0 {
        o.ph -= 1.0;
    }
    y
}
