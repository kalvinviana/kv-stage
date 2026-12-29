//! Motores extras do sintetizador do KV (todos próprios):
//! - WAVETABLE: 64 tabelas geradas pelo KV (8 famílias x 8), 8 quadros cada, sem serrilhado
//!   (uma versão por oitava; por meia oitava com a SOBREAMOSTRAGEM ligada); OSC CTRL percorre os quadros.
//! - FM 2 operadores: razão escolhida pela forma, OSC CTRL = índice.
//! - PHASE DIST (Casio CZ): serra, quadrada, pulso, senoide dupla, ressonante; OSC CTRL = DCW.
//! - ADITIVO: 32 parciais (todos, ímpares, órgão, sino, coral); OSC CTRL = brilho.
//! - GRANULAR: nuvem de grãos de fontes internas (vozes, vidro, cordas, ar) ou de
//!   C:\KV\KVStage\kvnord\granular.wav; OSC CTRL = espalhamento.
//! - FÍSICO: corda dedilhada, corda friccionada, flauta, metal (lábios), marimba;
//!   OSC CTRL = brilho/posição.

use crate::fastmath::Tanh32;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

/// Os motores em 4 ou 8 vozes de uma vez (ver `synth_simd.rs`).
#[cfg(target_arch = "x86_64")]
#[path = "synth_engines_simd.rs"]
pub(crate) mod simd;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Engine {
    Analog,
    Wavetable,
    Fm,
    PhaseDist,
    Additive,
    Granular,
    Physical,
    /// FM de 4 operadores com 8 formas de onda (estilo TX81Z/DX21)
    Fm4,
    /// ring mod e AM
    RingAm,
    // ---- motores dos clássicos (vintage) ----
    /// DCO (Juno-60/106, JX-8P, Poly-61, DW-8000, Polysix): serra + pulso + sub-oscilador,
    /// afinação estável; OSC CTRL = largura do pulso (PWM)
    Dco,
    /// PPG Wave / Microwave: wavetable em degraus de 8 bits, o envelope anda pela tabela
    Ppg,
    /// vetorial (Prophet VS, Wavestation): 4 ondas misturadas num "joystick" X/Y
    Vector,
    /// LA (D-50, MT-32): ataque curto "amostrado" + sustentação sintetizada
    La,
    /// iPD (Casio VZ): pares de módulos senoidais em fase, anel ou mistura
    Ipd,
    /// cordas e metais de divisão de oitava (Solina, ARP Omni, Polymoog, Crumar, Elka) com
    /// o ensemble (três cópias moduladas) já dentro do motor; OSC CTRL = ensemble
    Ensemble,
    // ---- modos novos (dez/2026) ----
    /// FORMANTES: excitação (serra, pulso glotal, sopro, sussurro, coro) por 3 formantes de
    /// vogal (F1-F3, a tabela do vocoder); OSC CTRL = vogal A-E-I-O-U; tabela = tamanho da voz
    Formant,
    /// BANCO DE FILTROS: 12 ressonadores (harmônico, metal, vidro, sino, aleatório) excitados por
    /// serra e ruído; OSC CTRL = brilho e duração das ressonâncias; tabela = variação
    FilterBank,
    /// ACOPLADOS: 3 osciladores que modulam a fase um do outro; OSC CTRL = intensidade do
    /// acoplamento (com teto); tabela = razões; forma = onda
    Coupled,
    /// RUÍDO como oscilador: branco, rosa, marrom, azul e ruído afinado na nota (OSC CTRL = cor
    /// ou ressonância)
    Noise,
    /// RESSÍNTESE: parciais medidos de gravações (banco do `ressintese.py`), tocados como
    /// senoides na altura da nota. Tabela = som; forma = 32 parciais (estúdio), 16 (ao vivo),
    /// 8, harmônico (razões inteiras) ou congelado; OSC CTRL = tempo mais lento (até 4x) ou,
    /// no congelado, o ponto do som que fica parado
    Resynth,
    /// VCO SUB (estilo do Roland SH-101): um VCO só, de onde saem juntos a serra, o pulso e o
    /// sub-oscilador (divisores do mesmo núcleo, na mesma fase), cada um com o seu volume no
    /// mixer. Forma = sub (quadrada 1 oitava abaixo, quadrada 2 oitavas abaixo, pulso estreito
    /// 2 oitavas abaixo, ou as duas oitavas juntas); OSC CTRL = largura do pulso (PWM, com o LFO ou o envelope no OSC CTRL);
    /// volumes em `VcoMix` (SERRA, PULSO e o SUB OSC da camada)
    VcoSub,
    /// VPM (modulação de fase variável, como no Prophecy, no Z1 e no MOD-7): um modulador mexe
    /// na fase de uma portadora senoidal e o resultado passa por um modelador de onda. Forma =
    /// modelador (seno, Chebyshev, dobra, corte ou anel); tabela = razão do modulador (t % 8) e
    /// a onda dele (t / 8: seno, triângulo, serra, quadrada); OSC CTRL = profundidade da
    /// modulação e força do modelador (com o envelope)
    Vpm,
}

impl Engine {
    /// Motores cujo som serrilha nas notas agudas e que rodam a 4x com a SOBREAMOSTRAGEM ligada
    /// (FM e distorções de fase; os de serra/pulso polyBLEP, que deixam resto no agudo).
    pub fn aliases(self) -> bool {
        matches!(self, Engine::Fm | Engine::Fm4 | Engine::PhaseDist | Engine::RingAm | Engine::Ipd | Engine::Dco | Engine::La | Engine::Ensemble | Engine::Coupled | Engine::VcoSub | Engine::Vpm)
    }
}

/// polyBLAMP: a correção de uma quina (mudança de inclinação) na fase 0, em unidades de "uma
/// inclinação de 1 por ciclo"; multiplique pela mudança de inclinação e por `dt`.
#[inline]
fn blamp(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt - 1.0;
        -x * x * x / 3.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt + 1.0;
        x * x * x / 3.0
    } else {
        0.0
    }
}

/// polyBLEP (borda de serra/pulso sem serrilhado)
#[inline]
fn blep(t: f32, dt: f32) -> f32 {
    if t < dt {
        let x = t / dt;
        x + x - x * x - 1.0
    } else if t > 1.0 - dt {
        let x = (t - 1.0) / dt;
        x * x + x + x + 1.0
    } else {
        0.0
    }
}

/// Corte do filtro dos chips BBD no ENSEMBLE.
const BBD_HZ: f32 = 9000.0;

/// polyBLEP de 4 pontos (B-spline cúbica, duas amostras de cada lado da borda): serrilha bem
/// menos que o de 2 pontos. Mesma convenção do `blep`. Só vale com 2·dt < 0,5; acima disso (notas
/// muito agudas) usa o de 2 pontos.
#[inline]
pub(crate) fn blep4(t: f32, dt: f32) -> f32 {
    if dt >= 0.25 {
        return blep(t, dt);
    }
    let r = if t < 2.0 * dt {
        let x = t / dt;
        if x < 1.0 {
            -(1.0 / 24.0 + (-4.0 * x + 2.0 * x * x * x - 0.75 * x * x * x * x + 2.75) / 6.0)
        } else {
            let u = 2.0 - x;
            -(u * u * u * u) / 24.0
        }
    } else if t > 1.0 - 2.0 * dt {
        let x = (t - 1.0) / dt;
        if x > -1.0 {
            1.0 / 24.0 + (4.0 * x - 2.0 * x * x * x - 0.75 * x * x * x * x + 2.75) / 6.0
        } else {
            let u = x + 2.0;
            u * u * u * u / 24.0
        }
    } else {
        return 0.0;
    };
    2.0 * r
}

#[inline]
fn saw_blep4(ph: f32, dt: f32) -> f32 {
    2.0 * ph - 1.0 - blep4(ph, dt)
}

#[inline]
fn pulse_blep4(ph: f32, dt: f32, pw: f32) -> f32 {
    let mut y = if ph < pw { 1.0 } else { -1.0 };
    y += blep4(ph, dt);
    let mut t2 = ph - pw;
    if t2 < 0.0 {
        t2 += 1.0;
    }
    y - blep4(t2, dt)
}

#[inline]
fn saw_blep(ph: f32, dt: f32) -> f32 {
    2.0 * ph - 1.0 - blep(ph, dt)
}

#[inline]
fn pulse_blep(ph: f32, dt: f32, pw: f32) -> f32 {
    let mut y = if ph < pw { 1.0 } else { -1.0 };
    y += blep(ph, dt);
    let mut t2 = ph - pw;
    if t2 < 0.0 {
        t2 += 1.0;
    }
    y - blep(t2, dt)
}

/// razões dos módulos do iPD (pares portadora/moduladora), escolhidas pela tabela % 8
const IPD_RATIO: [[f32; 4]; 8] = [
    [1.0, 1.0, 2.0, 1.0],
    [1.0, 2.0, 1.0, 3.0],
    [1.0, 3.0, 2.0, 5.0],
    [1.0, 0.5, 1.0, 1.5],
    [1.0, 1.41, 2.0, 2.82],
    [1.0, 3.5, 1.0, 7.0],
    [1.0, 4.0, 0.5, 1.0],
    [1.0, 1.0, 1.005, 0.995],
];

/// Ligado pela DLL (kve_new): no tempo real a thread de áudio nunca gera as tabelas; enquanto
/// a thread do `warm_up` não termina (~0,2-0,4 s depois de criar o motor), wavetable, PPG,
/// vetor e granular ficam mudos em vez de travar o áudio. Fora da DLL (testes, kv-golden,
/// kv-bench) as tabelas são geradas na hora, como antes, e o som não muda.
pub static REALTIME: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

static WAVETABLES: OnceLock<Wavetables> = OnceLock::new();
static GRAINS: OnceLock<GrainSources> = OnceLock::new();

/// Prepara as tabelas e as fontes do granular fora do áudio (chamar uma vez ao criar o motor).
pub fn warm_up() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        std::thread::spawn(|| {
            Wavetables::get();
            GrainSources::get();
            // nomes das wavetables do usuário para o painel (65 em diante)
            if crate::paths::root().is_some() {
                let _ = std::fs::write(crate::paths::kvnord().join("wavetables.txt"), user_wavetable_names().join("\r\n"));
            }
        });
    });
}

pub const TABLES: usize = 64;
const FRAMES: usize = 8;
const N: usize = 1024;
/// mips de meia oitava (511, 361, 255, 181, ... harmônicos): com mips de oitava inteira a nota
/// ficava com até a metade da banda a menos (no A5, 15 harmônicos = até 13 kHz só)
const MIPS: usize = 16;

/// Faixa da troca gradual de mip: um quarto de oitava (2^0,25).
const MIP_FADE: f32 = 1.189_207_1;

/// Harmônicos guardados no mip `m`.
#[inline]
fn mip_harmonics(m: usize) -> usize {
    const H: [usize; MIPS] = [511, 361, 255, 181, 127, 90, 63, 45, 31, 22, 15, 11, 7, 5, 3, 2];
    H[m]
}

// ---------------------------------------------------------------- FFT (para gerar tabelas)

/// FFT radix-2 (in-place), usada para gerar tabelas e nas ferramentas de medida.
pub fn fft(re: &mut [f32], im: &mut [f32], inverse: bool) {
    let n = re.len();
    let bits = n.trailing_zeros();
    for i in 0..n {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if j > i {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = if inverse { TAU } else { -TAU } / len as f32;
        for s in (0..n).step_by(len) {
            for k in 0..len / 2 {
                let (c, si) = ((ang * k as f32).cos(), (ang * k as f32).sin());
                let (a, b) = (s + k, s + k + len / 2);
                let tr = re[b] * c - im[b] * si;
                let ti = re[b] * si + im[b] * c;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
            }
        }
        len *= 2;
    }
}

/// Amplitude do harmônico `h` (1..) na tabela `t`, posição `x` (0..1).
fn spectrum(t: usize, x: f32, h: usize) -> f32 {
    let hf = h as f32;
    let fam = t / 8;
    let var = (t % 8) as f32 / 7.0;
    match fam {
        // serra -> quadrada, brilho pela variação
        0 => {
            let saw = 1.0 / hf;
            let sq = if h % 2 == 1 { 1.0 / hf } else { 0.0 };
            ((1.0 - x) * saw + x * sq) * (-(hf - 1.0) * 0.02 * var).exp()
        }
        // largura de pulso
        1 => {
            let pw = 0.5 - 0.47 * x * (0.5 + 0.5 * var);
            (PI * hf * pw).sin().abs() / hf * 1.6
        }
        // vogais (formantes): A E I O U
        2 => {
            const F: [[f32; 2]; 5] = [[730.0, 1090.0], [530.0, 1840.0], [270.0, 2290.0], [570.0, 840.0], [300.0, 870.0]];
            let p = x * 4.0;
            let i = (p as usize).min(3);
            let fr = p - i as f32;
            let base = 110.0 * (1.0 + var);
            let f = hf * base;
            let mut a = 0.0;
            for k in 0..2 {
                let c = F[i][k] * (1.0 - fr) + F[i + 1][k] * fr;
                a += (-((f - c) / (90.0 + 40.0 * k as f32)).powi(2)).exp() * if k == 0 { 1.0 } else { 0.6 };
            }
            a / hf.sqrt() + 0.02 / hf
        }
        // sync: espectro de serra sincronizada (pico na razão)
        3 => {
            let ratio = 1.0 + x * (3.0 + 6.0 * var);
            let d = hf - ratio;
            ((PI * d).sin() / (PI * d).max(1e-3).copysign(d)).abs().min(1.0) / hf.sqrt() * 0.9
        }
        // órgão: drawbars que mudam com a posição
        4 => {
            const H: [usize; 9] = [1, 2, 3, 4, 6, 8, 10, 12, 16];
            match H.iter().position(|&q| q == h) {
                Some(k) => {
                    let on = ((x * 9.0) as usize >= k) as i32 as f32;
                    (0.5 + 0.5 * on) * (1.0 - 0.05 * k as f32 * var) / (1.0 + k as f32 * 0.15)
                }
                None => 0.0,
            }
        }
        // metálico: picos que andam pelo espectro
        5 => {
            let c = 3.0 + x * (25.0 + 20.0 * var);
            let a = (-((hf - c) / (2.0 + 4.0 * var)).powi(2)).exp();
            a + 0.4 / hf * (h == 1) as i32 as f32 + 0.15 / hf
        }
        // filtro ressonante varrendo uma serra
        6 => {
            let c = 2.0 + x * (40.0 + 30.0 * var);
            let lp = 1.0 / (1.0 + (hf / c).powi(4));
            let res = 2.5 * (-((hf - c) / (1.0 + 0.1 * c)).powi(2)).exp();
            (lp + res) / hf
        }
        // digital: degraus pseudoaleatórios (estilo PPG)
        _ => {
            let seed = (t as u32).wrapping_mul(2_654_435_761) ^ (h as u32).wrapping_mul(0x85EB_CA6B) ^ ((x * 7.99) as u32).wrapping_mul(0x9E37_79B9);
            let mut z = seed;
            z ^= z >> 15;
            z = z.wrapping_mul(0x2C1B_3C6D);
            z ^= z >> 12;
            let r = z as f32 / u32::MAX as f32;
            if r < 0.35 + 0.3 * var { r / hf.powf(0.7) } else { 0.0 }
        }
    }
}

/// Lugares de cada mip: o ciclo e, no fim, a amostra 0 repetida (a leitura pega `i` e `i + 1` de
/// uma vez, sem dar a volta).
const PASSO_MIP: usize = N + 1;
/// Distância entre dois quadros e entre duas tabelas.
const PASSO_QUADRO: usize = MIPS * PASSO_MIP;
const PASSO_TABELA: usize = FRAMES * PASSO_QUADRO;

pub struct Wavetables {
    /// [tabela][quadro][mip][PASSO_MIP]
    data: Vec<f32>,
    count: usize,
}

/// Até 64 wavetables do usuário (depois das 64 do KV: número 65 em diante).
pub const USER_TABLES: usize = 64;

/// Pasta das wavetables do usuário: arquivos .wav com um ciclo, ou vários ciclos de 2048
/// amostras seguidos (formato do Serum/Vital).
pub fn wavetable_folder() -> std::path::PathBuf {
    match crate::paths::biblioteca() {
        Some(b) => b.join("Wavetables"),
        None => std::env::temp_dir().join("kv-wavetables"),
    }
}

fn user_wavetable_files() -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(wavetable_folder())
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav"))).collect())
        .unwrap_or_default();
    v.sort();
    v
}

/// Lê um WAV de wavetable e devolve 8 quadros (espectro de cada um).
fn user_table(path: &std::path::Path) -> Option<[Vec<(f32, f32)>; FRAMES]> {
    let w = crate::wav::read(path).ok()?;
    let x = w.channels.first()?;
    if x.len() < 16 {
        return None;
    }
    // tamanho do ciclo: 2048 (Serum/Vital) quando cabe, senão o arquivo inteiro é um ciclo
    let cyc = if x.len() >= 2048 && x.len() % 2048 == 0 { 2048 } else if x.len() <= 4096 { x.len() } else { 2048 };
    let ncyc = (x.len() / cyc).max(1);
    let mut re = vec![0f32; N];
    let mut im = vec![0f32; N];
    let frames: [Vec<(f32, f32)>; FRAMES] = std::array::from_fn(|f| {
        let c = if ncyc == 1 { 0 } else { f * (ncyc - 1) / (FRAMES - 1) };
        let src = &x[c * cyc..(c * cyc + cyc).min(x.len())];
        // reamostra o ciclo para N pontos (interpolação linear basta: o espectro é cortado depois)
        for i in 0..N {
            let p = i as f32 * src.len() as f32 / N as f32;
            let a = p as usize;
            let fr = p - a as f32;
            re[i] = src[a % src.len()] * (1.0 - fr) + src[(a + 1) % src.len()] * fr;
            im[i] = 0.0;
        }
        fft(&mut re, &mut im, false);
        (1..N / 2).map(|h| (re[h] / N as f32, im[h] / N as f32)).collect()
    });
    Some(frames)
}

/// Nomes das wavetables do usuário, na ordem (65 em diante).
pub fn user_wavetable_names() -> Vec<String> {
    user_wavetable_files().iter().take(USER_TABLES).map(|p| p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()).collect()
}

impl Wavetables {
    fn idx(t: usize, f: usize, m: usize) -> usize {
        t * PASSO_TABELA + f * PASSO_QUADRO + m * PASSO_MIP
    }

    /// Espectros (re, im por harmônico 1..N/2-1) de cada quadro: as 64 tabelas do KV e depois as
    /// tabelas do usuário (arquivos WAV na pasta de wavetables).
    fn spectra() -> Vec<[Vec<(f32, f32)>; FRAMES]> {
        let mut out: Vec<[Vec<(f32, f32)>; FRAMES]> = Vec::new();
        for t in 0..TABLES {
            out.push(std::array::from_fn(|f| {
                let x = f as f32 / (FRAMES - 1) as f32;
                // senos: X[h] = -i·a/2
                (1..N / 2).map(|h| (0.0, -spectrum(t, x, h) * 0.5)).collect()
            }));
        }
        for file in user_wavetable_files() {
            if out.len() >= TABLES + USER_TABLES {
                break;
            }
            if let Some(sp) = user_table(&file) {
                out.push(sp);
            }
        }
        out
    }

    fn build() -> Self {
        let spectra = Self::spectra();
        let count = spectra.len();
        let mut data = vec![0f32; count * PASSO_TABELA];
        let mut re = vec![0f32; N];
        let mut im = vec![0f32; N];
        for (t, frames) in spectra.iter().enumerate() {
            for (f, sp) in frames.iter().enumerate() {
                for m in 0..MIPS {
                    let maxh = mip_harmonics(m);
                    re.fill(0.0);
                    im.fill(0.0);
                    for h in 1..=maxh.min(N / 2 - 1) {
                        let (a, b) = sp[h - 1];
                        re[h] = a;
                        im[h] = b;
                        re[N - h] = a;
                        im[N - h] = -b;
                    }
                    fft(&mut re, &mut im, true);
                    let o = Self::idx(t, f, m);
                    data[o..o + N].copy_from_slice(&re);
                    data[o + N] = re[0];
                }
                // normaliza o quadro pelo pico do mip 0
                let o0 = Self::idx(t, f, 0);
                let pk = data[o0..o0 + N].iter().fold(0f32, |a, v| a.max(v.abs())).max(1e-6);
                for m in 0..MIPS {
                    let o = Self::idx(t, f, m);
                    for v in &mut data[o..=o + N] {
                        *v /= pk;
                    }
                }
            }
        }
        Self { data, count }
    }

    pub fn get() -> &'static Wavetables {
        WAVETABLES.get_or_init(Wavetables::build)
    }

    /// Para a thread de áudio: no tempo real devolve None enquanto as tabelas não estão prontas.
    #[inline]
    pub fn try_get() -> Option<&'static Wavetables> {
        if REALTIME.load(std::sync::atomic::Ordering::Relaxed) {
            WAVETABLES.get()
        } else {
            Some(Self::get())
        }
    }

    /// O `sample` como era antes da troca gradual de mip (só para o teste comparar).
    #[cfg(test)]
    fn sample_sem_fade(&self, t: usize, pos: f32, phase: f32, dt: f32) -> f32 {
        let maxh = (0.45 / dt.max(1e-6)).max(1.0);
        let mut m = 0;
        while m + 2 < MIPS && mip_harmonics(m) as f32 > maxh {
            m += 2;
        }
        let p = pos.clamp(0.0, 1.0) * (FRAMES - 1) as f32;
        let f0 = (p as usize).min(FRAMES - 2);
        let fr = p - f0 as f32;
        let ph = phase * N as f32;
        let i = ph as usize % N;
        let a = ph - ph.floor();
        let rd = |f: usize| {
            let o = Self::idx(t, f, m);
            self.data[o + i] * (1.0 - a) + self.data[o + i + 1] * a
        };
        rd(f0) * (1.0 - fr) + rd(f0 + 1) * fr
    }

    #[inline]
    pub fn sample(&self, t: usize, pos: f32, phase: f32, dt: f32, half: bool) -> f32 {
        let t = t.min(self.count - 1);
        // mip: harmônicos que cabem abaixo de ~0,45 da taxa. (Deixar passar do Nyquist o que
        // dobraria acima de 20 kHz não serve: a saturação depois do oscilador mistura esses
        // restos e o produto cai no audível.) Com mips de oitava a nota perde até meia oitava
        // do topo (A5 a 48 kHz: 15 harmônicos, até 13 kHz); os de meia oitava chegam a 19 kHz,
        // mas o circuito de saída a 1x serrilha mais com isso: só com a sobreamostragem ligada.
        let maxh = (0.45 / dt.max(1e-6)).max(1.0);
        // mips de oitava (os pares) ou de meia oitava (todos)
        let step = if half { 1 } else { 2 };
        let mut m = 0;
        while m + step < MIPS && mip_harmonics(m) as f32 > maxh {
            m += step;
        }
        let p = pos.clamp(0.0, 1.0) * (FRAMES - 1) as f32;
        let f0 = (p as usize).min(FRAMES - 2);
        let fr = p - f0 as f32;
        let ph = phase * N as f32;
        let i = ph as usize % N;
        let a = ph - ph.floor();
        let rd = |f: usize, m: usize| {
            let o = Self::idx(t, f, m);
            self.data[o + i] * (1.0 - a) + self.data[o + i + 1] * a
        };
        let y = rd(f0, m) * (1.0 - fr) + rd(f0 + 1, m) * fr;
        // troca gradual de mip (dez/2026): no último quarto de oitava antes de este mip deixar de
        // caber, mistura o seguinte (com menos harmônicos), em vez de cortar os harmônicos de uma
        // vez no meio de um vibrato ou glide (o brilho dava um degrau). Fora dessa faixa o som é o
        // mesmo de antes, bit a bit; dentro dela só tira harmônicos, então não serrilha mais.
        let hm = mip_harmonics(m) as f32;
        if m + step < MIPS && maxh < hm * MIP_FADE {
            let w = (MIP_FADE - maxh / hm) / (MIP_FADE - 1.0);
            let w = w * w * (3.0 - 2.0 * w);
            let y2 = rd(f0, m + step) * (1.0 - fr) + rd(f0 + 1, m + step) * fr;
            return y + (y2 - y) * w;
        }
        y
    }
}

// ---------------------------------------------------------------- fontes do granular

struct GrainSources {
    /// fontes internas a 48 kHz, nota base C4
    src: Vec<Vec<f32>>,
}

const GRAIN_BASE: f32 = 261.63;
const GRAIN_SR: f32 = 48_000.0;

impl GrainSources {
    #[inline]
    fn try_get() -> Option<&'static GrainSources> {
        if REALTIME.load(std::sync::atomic::Ordering::Relaxed) {
            GRAINS.get()
        } else {
            Some(Self::get())
        }
    }

    fn get() -> &'static GrainSources {
        GRAINS.get_or_init(|| {
            let n = (GRAIN_SR * 2.0) as usize;
            let mut rng = 0x1357_9BDFu32;
            let mut rnd = move || {
                rng ^= rng << 13;
                rng ^= rng >> 17;
                rng ^= rng << 5;
                (rng as f32 / u32::MAX as f32) * 2.0 - 1.0
            };
            let mut src = Vec::new();
            // 0 vozes: pulsos glotais por formantes que mudam devagar
            let mut v = vec![0f32; n];
            let (mut s1, mut s2, mut s3, mut s4) = (0f32, 0f32, 0f32, 0f32);
            for (i, x) in v.iter_mut().enumerate() {
                let t = i as f32 / GRAIN_SR;
                let p = (GRAIN_BASE * t).fract();
                let g = if p < 0.4 { (PI * p / 0.4).sin().powi(2) } else { 0.0 };
                let f1 = 500.0 + 250.0 * (TAU * 0.3 * t).sin();
                let f2 = 1400.0 + 500.0 * (TAU * 0.21 * t).cos();
                let (k1, k2) = ((PI * f1 / GRAIN_SR).tan(), (PI * f2 / GRAIN_SR).tan());
                // dois passa-banda em paralelo
                let bp = |x: f32, k: f32, a: &mut f32, b: &mut f32| {
                    let q = 0.12;
                    let a1 = 1.0 / (1.0 + k * (k + q));
                    let v3 = x - *b;
                    let v1 = a1 * *a + k * a1 * v3;
                    let v2 = *b + k * v1;
                    *a = 2.0 * v1 - *a;
                    *b = 2.0 * v2 - *b;
                    v1
                };
                *x = bp(g + 0.02 * rnd(), k1, &mut s1, &mut s2) + 0.6 * bp(g, k2, &mut s3, &mut s4);
            }
            src.push(v);
            // 1 vidro: parciais de sino
            let mut v = vec![0f32; n];
            for (i, x) in v.iter_mut().enumerate() {
                let t = i as f32 / GRAIN_SR;
                for (k, r) in [1.0f32, 2.76, 5.40, 8.93, 13.34].iter().enumerate() {
                    *x += (TAU * GRAIN_BASE * r * t).sin() / (1.0 + k as f32) * (0.6 + 0.4 * (TAU * 0.5 * t * (k + 1) as f32).sin());
                }
            }
            src.push(v);
            // 2 cordas: serras desafinadas
            let mut v = vec![0f32; n];
            for (i, x) in v.iter_mut().enumerate() {
                let t = i as f32 / GRAIN_SR;
                for d in [-0.006f32, 0.0, 0.005, 0.011] {
                    *x += 2.0 * (GRAIN_BASE * (1.0 + d) * t).fract() - 1.0;
                }
                *x *= 0.25;
            }
            src.push(v);
            // 3 ar: ruído soprado com ressonância no tom
            let mut v = vec![0f32; n];
            let (mut a, mut b) = (0f32, 0f32);
            let k = (PI * GRAIN_BASE / GRAIN_SR).tan();
            for x in v.iter_mut() {
                let q = 0.02;
                let a1 = 1.0 / (1.0 + k * (k + q));
                let v3 = rnd() - b;
                let v1 = a1 * a + k * a1 * v3;
                let v2 = b + k * v1;
                a = 2.0 * v1 - a;
                b = 2.0 * v2 - b;
                *x = v1 * 0.2;
            }
            src.push(v);
            // 4 arquivo do usuário (se existir)
            let user = if crate::paths::root().is_some() { crate::paths::kvnord().join("granular.wav") } else { std::env::temp_dir().join("kv-granular.wav") };
            let w = crate::wav::read(&user).ok().and_then(|w| {
                let mono: Vec<f32> = (0..w.frames()).map(|i| w.channels.iter().map(|c| c[i]).sum::<f32>() / w.channels.len() as f32).collect();
                let r = crate::wav::resample(&mono, w.sample_rate, GRAIN_SR as u32);
                (r.len() > 4800).then_some(r)
            });
            src.push(w.unwrap_or_else(|| src[0].clone()));
            for s in src.iter_mut() {
                let pk = s.iter().fold(0f32, |a, v| a.max(v.abs())).max(1e-6);
                for v in s.iter_mut() {
                    *v /= pk;
                }
            }
            GrainSources { src }
        })
    }
}

#[derive(Clone, Copy, Default)]
struct Grain {
    on: bool,
    pos: f32,
    inc: f32,
    age: f32,
    len: f32,
    pan: f32,
}

// ---------------------------------------------------------------- voz

pub struct ExtVoice {
    buf: Vec<f32>,
    buf2: Vec<f32>,
    w: usize,
    w2: usize,
    lp: f32,
    lp2: f32,
    ap: [f32; 2],
    re: [f32; 32],
    im: [f32; 32],
    pamp: [f32; 32],
    /// ADITIVO: amplitude de cada parcial (pela forma, OSC CTRL e, nas vogais, pela altura),
    /// guardada até a entrada mudar; e a entrada que a gerou (sub, ctrl, f)
    add_amp: [f32; 32],
    add_key: (u8, u32, f32),
    pdec: [f32; 32],
    ph: f32,
    ph2: f32,
    fb: f32,
    grains: [Grain; 12],
    gclock: f32,
    gscan: f32,
    rng: u32,
    excite: f32,
    modes: [[f32; 4]; 4],
    held: bool,
    t: f32,
    op_ph: [f32; 4],
    op_fb: [f32; 2],
    /// ajustes por operador do FM 4 op (o synth copia os da camada antes de cada amostra)
    pub fm4: Fm4Op,
    /// mixer do VCO SUB (o synth copia o da camada antes de cada amostra)
    pub vco: VcoMix,
    /// quantas vezes a taxa de saída o motor está rodando (1, 2 ou 4: SOBREAMOSTRAGEM)
    pub os_fator: f32,
    /// ENSEMBLE: os dois polos do filtro dos chips BBD
    bbd: [f32; 2],
    /// FM 4 op: o teto do β (rad) e a entrada que o gerou (dt, tabela, forma, razões, realimentação)
    fm4_cap: (f32, [u32; 7], f32),
    /// coeficiente do filtro BBD e a taxa para a qual ele foi calculado
    bbd_a: (f32, f32),
    /// fases extras dos motores vintage (ensemble: 3 cópias x 2 pés; LA: parciais do ataque)
    vph: [f32; 6],
    /// LFOs internos (ensemble, vetor)
    vlfo: [f32; 2],
    /// passa-banda do ataque do LA
    vbp: [f32; 2],
    /// caminho aleatório do vetor
    vwalk: [f32; 2],
    /// decimação do motor rodando a 4x (SOBREAMOSTRAGEM)
    pub os: crate::oversample::Down4,
    pub os2: crate::oversample::Down2,
    /// mips de meia oitava nas wavetables (com a SOBREAMOSTRAGEM ligada: o circuito de saída
    /// roda a 2x/4x e aguenta o topo da banda; desligada fica como sempre, mips de oitava)
    pub wt_half: bool,
    /// modos novos: coeficientes (recalculados só quando nota, OSC CTRL, tipo ou tabela mudam)
    /// e estados dos ressonadores / formantes / filtros de ruído
    nk: (u32, u32, u32, u8, u16),
    nc: [[f32; 3]; 12],
    ns: [[f32; 2]; 12],
    /// coeficientes dos modos da marimba, recalculados só quando nota ou taxa mudam
    mar_key: (u32, u32),
    mar_c: [[f32; 3]; 4],
    /// RESSÍNTESE: zona tocando (e o som/forma que a escolheram), giro de cada parcial por
    /// amostra (cos, sen) e a frequência dele, amplitude atual e passo por amostra, posição no
    /// tempo do som (s) e amostras até o próximo ponto da rampa
    rs_zone: Option<crate::ressintese::Zone>,
    rs_key: (usize, u8),
    rs_rot: [[f32; 2]; 32],
    rs_f: f32,
    rs_amp: [f32; 32],
    rs_inc: [f32; 32],
    rs_pos: f32,
    rs_cnt: u32,
}

impl Default for ExtVoice {
    fn default() -> Self {
        Self {
            buf: vec![0.0; 4096],
            buf2: vec![0.0; 4096],
            w: 0,
            w2: 0,
            lp: 0.0,
            lp2: 0.0,
            ap: [0.0; 2],
            re: [0.0; 32],
            im: [0.0; 32],
            pamp: [0.0; 32],
            add_amp: [0.0; 32],
            add_key: (u8::MAX, 0, 0.0),
            pdec: [1.0; 32],
            ph: 0.0,
            ph2: 0.0,
            fb: 0.0,
            grains: [Grain::default(); 12],
            gclock: 0.0,
            gscan: 0.0,
            rng: 0x2468_ACE1,
            excite: 0.0,
            modes: [[0.0; 4]; 4],
            held: false,
            t: 0.0,
            op_ph: [0.0; 4],
            op_fb: [0.0; 2],
            fm4: Fm4Op::default(),
            vco: VcoMix::default(),
            os_fator: 1.0,
            bbd: [0.0; 2],
            fm4_cap: (0.0, [u32::MAX; 7], 0.0),
            bbd_a: (0.0, 0.0),
            vph: [0.0; 6],
            vlfo: [0.0; 2],
            vbp: [0.0; 2],
            vwalk: [0.0; 2],
            os: crate::oversample::Down4::default(),
            os2: crate::oversample::Down2::default(),
            wt_half: false,
            nk: (0, 0, 0, u8::MAX, 0),
            nc: [[0.0; 3]; 12],
            ns: [[0.0; 2]; 12],
            mar_key: (0, 0),
            mar_c: [[0.0; 3]; 4],
            rs_zone: None,
            rs_key: (usize::MAX, 0),
            rs_rot: [[1.0, 0.0]; 32],
            rs_f: 0.0,
            rs_amp: [0.0; 32],
            rs_inc: [0.0; 32],
            rs_pos: 0.0,
            rs_cnt: 0,
        }
    }
}

/// Teto da realimentação do operador 4 do FM 4 op, em unidades de `pm` (x0,25 ciclo): 0,9 =
/// 0,225 ciclo = 1,41 rad. Acima de ~1,5 rad a realimentação vira ruído.
const FM4_FB_MAX: f32 = 0.9;
/// β (rad) por unidade de índice do FM 4 op: a fase anda pm·0,25 ciclo (2π·0,25)
const FM4_RAD: f32 = TAU * 0.25;
/// Calibração do teto (medida com o kv-aliasing em 21/12/2026): a banda de cada operador cresce
/// `FM4_CASCATA` x β x a banda dos moduladores (Carson puro, 1,0, tirava o brilho até no C4) e
/// pode ir até `FM4_LIMITE` da taxa de saída.
const FM4_CASCATA: f32 = 0.5;
const FM4_LIMITE: f32 = 0.5;

/// Ajustes por operador do FM 4 op (como no TX81Z), um por camada do synth. Os padrões dão o som
/// de antes, bit a bit: nível 1, razão 0 (= a da forma), sem envelope próprio e realimentação
/// automática (0 = OSC CTRL x índice, como sempre).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fm4Op {
    /// nível de cada operador (0..1): na portadora é o volume, no modulador é quanto ele modula
    pub level: [f32; 4],
    /// razão de frequência de cada operador; 0 = a da forma (RATIO4)
    pub ratio: [f32; 4],
    /// envelope próprio de cada operador: ataque (s), decaimento (s; 0 = não decai) e o nível
    /// em que o decaimento para (0..1). A soltura segue o envelope do synth.
    pub attack: [f32; 4],
    pub decay: [f32; 4],
    pub sustain: [f32; 4],
    /// realimentação do OP4: 0 = automática (como antes); acima de 0 = fixa (1 = o teto)
    pub feedback: f32,
    /// ANTI-SERRILHADO: teto no índice para o som não dobrar no Nyquist (tira brilho do agudo)
    pub anti_alias: bool,
}

/// Mixer do VCO SUB (o synth copia os da camada antes de cada amostra). O padrão é a serra
/// sozinha, no volume cheio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VcoMix {
    /// volume da serra, do pulso e do sub (0..1)
    pub saw: f32,
    pub pulse: f32,
    pub sub: f32,
}

impl Default for VcoMix {
    fn default() -> Self {
        Self { saw: 1.0, pulse: 0.0, sub: 0.0 }
    }
}

impl Default for Fm4Op {
    fn default() -> Self {
        Self { level: [1.0; 4], ratio: [0.0; 4], attack: [0.0; 4], decay: [0.0; 4], sustain: [0.0; 4], feedback: 0.0, anti_alias: false }
    }
}

impl Fm4Op {
    /// Envelope próprio do operador `k` no tempo `t` desde a nota (1 quando não tem).
    #[inline]
    fn env(&self, k: usize, t: f32) -> f32 {
        let (a, d) = (self.attack[k], self.decay[k]);
        if a <= 0.0 && d <= 0.0 {
            return 1.0;
        }
        let mut g = 1.0;
        if a > 0.0 {
            g = (t / a).min(1.0);
        }
        if d > 0.0 {
            let td = (t - a.max(0.0)).max(0.0);
            let s = self.sustain[k];
            g *= s + (1.0 - s) * (-td / d).exp();
        }
        g
    }
}

/// Escala de teclado do índice do FM 2 e 4 op (como o "level scaling" do DX/TX): até o dó 5 (523 Hz)
/// fica igual; acima, os moduladores abrem menos (meia oitava de índice por oitava), senão as
/// bandas laterais passam muito da metade da taxa e voltam como chiado em qualquer taxa.
#[inline]
fn fm_key_scale(f: f32) -> f32 {
    if f <= FM_KEY_HZ { 1.0 } else { (FM_KEY_HZ / f).sqrt() }
}
const FM_KEY_HZ: f32 = 523.25;

/// Some com um parcial entre 16 e 20 kHz (em Hz, igual em qualquer taxa e sobreamostragem).
#[inline]
fn hz_fade(hz: f32) -> f32 {
    ((20_000.0 - hz) * (1.0 / 4_000.0)).clamp(0.0, 1.0)
}

/// As 8 formas de onda do TX81Z (W1 senoide ... W8), fase 0..1.
#[inline]
fn tx_wave(w: u8, p: f32) -> f32 {
    let s = (TAU * p).sin();
    let sq = |x: f32| x * x.abs();
    match w {
        1 => sq(s),
        2 => s.max(0.0),
        3 => sq(s).max(0.0),
        4 => if p < 0.5 { (TAU * 2.0 * p).sin() } else { 0.0 },
        5 => if p < 0.5 { sq((TAU * 2.0 * p).sin()) } else { 0.0 },
        6 => if p < 0.5 { (TAU * 2.0 * p).sin().abs() } else { 0.0 },
        7 => if p < 0.5 { sq((TAU * 2.0 * p).sin()).abs() } else { 0.0 },
        _ => s,
    }
}

/// Algoritmos de 4 operadores (DX21/TX81Z): para cada operador, quais o modulam; e quais saem.
const ALG4: [([u8; 4], u8); 8] = [
    // máscaras de moduladores de op1..op4 (bit k = operador k+1), saídas (bits)
    ([0b0010, 0b0100, 0b1000, 0], 0b0001),
    ([0b0010, 0b1100, 0, 0], 0b0001),
    ([0b1010, 0b0100, 0, 0], 0b0001),
    ([0b0110, 0, 0b1000, 0], 0b0001),
    ([0b0010, 0, 0b1000, 0], 0b0101),
    ([0b1000, 0b1000, 0b1000, 0], 0b0111),
    ([0, 0, 0b1000, 0], 0b0111),
    ([0, 0, 0, 0], 0b1111),
];
const RATIO4: [[f32; 4]; 5] = [[1.0, 1.0, 1.0, 1.0], [1.0, 2.0, 3.0, 4.0], [1.0, 3.5, 1.0, 7.0], [0.5, 1.0, 2.0, 1.0], [1.0, 1.41, 2.0, 3.17]];
/// formas de onda por operador para cada conjunto (tabela / 8)
const WAVESET: [[u8; 4]; 8] = [
    [0, 0, 0, 0],
    [0, 1, 1, 1],
    [0, 2, 2, 0],
    [1, 0, 0, 4],
    [4, 4, 0, 0],
    [2, 6, 0, 3],
    [6, 0, 5, 7],
    [7, 3, 1, 2],
];

/// VPM: razões do modulador (tabela % 8)
const VPM_RATIO: [f32; 8] = [1.0, 2.0, 3.0, 0.5, 4.0, 1.5, 3.5, 7.0];

const BELL: [f32; 8] = [1.0, 2.76, 5.40, 8.93, 13.34, 18.64, 24.84, 31.87];
const MARIMBA: [f32; 4] = [1.0, 3.99, 10.65, 20.3];

/// Corda dedilhada: o ruído do dedilhado sorteia também os primeiros harmônicos, e a mesma tecla saía
/// até 7 dB mais alta ou mais baixa de uma batida para a outra (a palheta de verdade não faz isso).
/// Os oito primeiros ficam com a força média do ruído filtrado (`a` = filtro) e a fase sorteada; os de
/// cima continuam do sorteio. Tira também a parte parada, que virava um degrau no grave.
fn iguala_dedilhado(b: &mut [f32], a: f32, vel: f32) {
    let n = b.len();
    let media = b.iter().sum::<f32>() / n as f32;
    b.iter_mut().for_each(|x| *x -= media);
    for h in 1..=8.min(n.saturating_sub(1) / 2) {
        let w = TAU * h as f32 / n as f32;
        let (sw, cw) = w.sin_cos();
        let (mut re, mut im, mut c, mut s) = (0f32, 0f32, 1f32, 0f32);
        for x in b.iter() {
            re += x * c;
            im += x * s;
            (c, s) = (c * cw - s * sw, s * cw + c * sw);
        }
        let tem = (re * re + im * im).sqrt();
        if tem < 1e-9 {
            continue;
        }
        // ruído uniforme (variância 1/3) pelo filtro de um polo; 0,75 = a mediana do sorteio de antes
        let filtro = a / (1.0 - 2.0 * (1.0 - a) * cw + (1.0 - a) * (1.0 - a)).sqrt();
        let quer = 0.75 * vel * (n as f32 / 3.0).sqrt() * filtro;
        let k = 2.0 / n as f32 * (quer / tem - 1.0);
        (c, s) = (1.0, 0.0);
        for x in b.iter_mut() {
            *x += k * (re * c + im * s);
            (c, s) = (c * cw - s * sw, s * cw + c * sw);
        }
    }
}

impl ExtVoice {
    fn rnd(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        (self.rng as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    pub fn start(&mut self, eng: Engine, sub: u8, f: f32, vel: f32, sr: f32, seed: u32) {
        self.rng = seed | 1;
        self.t = 0.0;
        self.held = true;
        self.fb = 0.0;
        self.bbd = [0.0; 2];
        match eng {
            Engine::Additive => {
                for k in 0..32 {
                    let r = if sub == 3 { BELL[k % 8] * (1 + k / 8) as f32 } else { (k + 1) as f32 };
                    let w = TAU * (f * r).min(sr * 0.45) / sr;
                    let p = self.rnd() * PI;
                    self.re[k] = p.cos();
                    self.im[k] = p.sin();
                    self.pamp[k] = if f * r < sr * 0.45 { 1.0 } else { 0.0 };
                    // parciais altos decaem mais depressa (como cordas e sinos)
                    let t60 = if sub == 3 { 6.0 / (1.0 + k as f32 * 0.6) } else { 60.0 / (1.0 + k as f32 * 0.15) };
                    self.pdec[k] = (-6.9 / (t60 * sr)).exp();
                    self.ap[0] = w; // reaproveitado: não usado depois
                }
            }
            Engine::Physical => {
                self.buf.iter_mut().for_each(|x| *x = 0.0);
                self.buf2.iter_mut().for_each(|x| *x = 0.0);
                self.lp = 0.0;
                self.lp2 = 0.0;
                self.ap = [0.0; 2];
                self.w = 0;
                self.w2 = 0;
                self.excite = vel;
                if sub == 0 {
                    // dedilhado: ruído filtrado (força = brilho) na corda inteira
                    let len = ((sr / f) as usize).clamp(2, 4000);
                    let mut s = 0.0;
                    for i in 0..len {
                        let x = self.rnd();
                        s += (x - s) * (0.2 + 0.7 * vel);
                        self.buf[i] = s * vel;
                    }
                    iguala_dedilhado(&mut self.buf[..len], 0.2 + 0.7 * vel, vel);
                    self.w = len;
                }
                if sub == 4 {
                    self.modes = [[0.0; 4]; 4];
                }
            }
            Engine::Formant | Engine::FilterBank | Engine::Coupled | Engine::Noise => {
                self.ns = [[0.0; 2]; 12];
                self.nk = (0, 0, 0, u8::MAX, 0);
                self.ph = 0.0;
                self.ph2 = 0.0;
                self.op_ph = [0.0, (self.rnd() * 0.5 + 0.5).fract(), (self.rnd() * 0.5 + 0.5).fract(), 0.0];
                if eng == Engine::Coupled {
                    // três osciladores em anel com sorteio na volta inteira: em razões iguais (1:1:1)
                    // uma nota em cada oito nascia com eles se cancelando, 14 dB mais baixa. O sorteio
                    // agora anda pouco, em volta de um quinto de volta: é o volume médio de antes
                    self.op_ph[1] = 0.2 + 0.08 * self.op_ph[1];
                    self.op_ph[2] = 0.2 + 0.08 * self.op_ph[2];
                }
                self.op_fb = [0.0; 2];
                self.vph = [0.0, 0.33, 0.67, 0.0, 0.0, 0.0];
                self.excite = vel;
            }
            Engine::Resynth => {
                // todos os parciais começam em fase de seno no zero: entrada sem estalo
                self.re = [1.0; 32];
                self.im = [0.0; 32];
                self.rs_zone = None;
                self.rs_f = 0.0;
                self.rs_amp = [0.0; 32];
                self.rs_inc = [0.0; 32];
                self.rs_pos = 0.0;
                self.rs_cnt = 0;
                let _ = vel;
            }
            Engine::Granular => {
                self.grains = [Grain::default(); 12];
                self.gclock = 1.0;
                self.gscan = self.rnd().abs() * 0.5;
            }
            Engine::VcoSub => {
                // VCO livre: o núcleo começa em qualquer ponto; os divisores do sub, do começo
                self.ph = (self.rnd() * 0.5 + 0.5).fract();
                self.ph2 = 0.0;
                self.vph[0] = 0.0;
                let _ = vel;
            }
            Engine::Ensemble | Engine::La | Engine::Vector | Engine::Dco => {
                // fases livres (cada cópia do ensemble começa num lugar), LFOs espalhados
                self.ph = (self.rnd() * 0.5 + 0.5).fract();
                self.ph2 = 0.0;
                for k in 0..6 {
                    self.vph[k] = self.rnd() * 0.5 + 0.5;
                }
                self.vlfo = [self.rnd() * 0.5 + 0.5, self.rnd() * 0.5 + 0.5];
                self.vbp = [0.0; 2];
                self.vwalk = [self.rnd() * 0.5 + 0.5, self.rnd() * 0.5 + 0.5];
                let _ = vel;
            }
            _ => {
                self.ph = 0.0;
                self.ph2 = 0.0;
                self.op_ph = [0.0; 4];
                self.op_fb = [0.0; 2];
            }
        }
    }

    pub fn release(&mut self) {
        self.held = false;
    }

    /// RESSÍNTESE: uma amostra. A amplitude de cada parcial anda em rampas de 16 amostras até o
    /// nível medido na gravação naquele ponto do tempo; o giro só é recalculado quando a altura
    /// anda mais de 0,05% (vibrato e glide em degraus de menos de 1 cent).
    fn resynth(&mut self, sub: u8, table: usize, f: f32, ctrl: f32, sr: f32) -> f32 {
        let n = self.resynth_prepara(sub, table, f, ctrl, sr);
        let mut y = 0.0;
        for k in 0..n {
            let [c, s] = self.rs_rot[k];
            let (a, b) = (self.re[k], self.im[k]);
            self.re[k] = a * c - b * s;
            self.im[k] = a * s + b * c;
            self.rs_amp[k] += self.rs_inc[k];
            y += self.im[k] * self.rs_amp[k];
        }
        y * 0.7
    }

    /// RESSÍNTESE: zona, giros e rampas antes de cada amostra; devolve quantos parciais tocam.
    #[inline]
    fn resynth_prepara(&mut self, sub: u8, table: usize, f: f32, ctrl: f32, sr: f32) -> usize {
        use crate::ressintese::{Zone, NP};
        const BLOCO: u32 = 16;
        let key = (table, sub);
        if self.rs_zone.is_none() || self.rs_key != key {
            self.rs_key = key;
            self.rs_zone = Some(Zone::nearest(table, f));
            self.rs_f = 0.0;
        }
        let Some(z) = self.rs_zone else { return 0 };
        let n = match sub {
            1 => 16,
            2 => 8,
            _ => NP,
        };
        if (f - self.rs_f).abs() > self.rs_f * 5e-4 {
            self.rs_f = f;
            for k in 0..n {
                let r = if sub == 3 { (k + 1) as f32 } else { z.ratio(k) };
                let w = TAU * f * r / sr;
                self.rs_rot[k] = if f * r < sr * 0.45 { [w.cos(), w.sin()] } else { [1.0, 0.0] };
            }
        }
        if self.rs_cnt == 0 {
            self.rs_cnt = BLOCO;
            // tempo do som no fim deste bloco: mais lento com OSC CTRL; no congelado, parado
            let t = if sub == 4 {
                0.02 + 1.5 * ctrl
            } else {
                self.rs_pos += BLOCO as f32 / (sr * (1.0 + 3.0 * ctrl));
                self.rs_pos
            };
            for k in 0..n {
                let r = if sub == 3 { (k + 1) as f32 } else { z.ratio(k) };
                let alvo = if f * r < sr * 0.45 {
                    // 10^(dB/20) = 2^(dB·log2(10)/20)
                    crate::fastmath::exp2(z.db_at(t, k).max(-120.0) * (std::f32::consts::LOG2_10 / 20.0))
                } else {
                    0.0
                };
                self.rs_inc[k] = (alvo - self.rs_amp[k]) / BLOCO as f32;
            }
            // giro em f32 perde módulo devagar: corrige a cada bloco
            for k in 0..n {
                let m = (self.re[k] * self.re[k] + self.im[k] * self.im[k]).sqrt().max(1e-9);
                self.re[k] /= m;
                self.im[k] /= m;
            }
        }
        self.rs_cnt -= 1;
        n
    }

    pub fn set_held(&mut self, h: bool) {
        self.held = h;
    }

    /// ADITIVO: a amplitude de cada parcial.
    #[inline]
    fn add_amplitudes(&mut self, sub: u8, f: f32, ctrl: f32) {
        // amplitudes: só recalculadas quando a forma ou o OSC CTRL mudam (nas vogais,
        // também quando a altura anda mais de 0,1%: o formante depende de f·r)
        let ck = ctrl.to_bits();
        let (ks, kc, kf) = self.add_key;
        if ks != sub || kc != ck || (sub == 4 && (f - kf).abs() > kf * 1e-3) {
            self.add_key = (sub, ck, f);
            let tilt = 2.0 - 1.8 * ctrl;
            for k in 0..32 {
                let r = if sub == 3 { BELL[k % 8] * (1 + k / 8) as f32 } else { (k + 1) as f32 };
                self.add_amp[k] = match sub {
                    0 => 1.0 / (k as f32 + 1.0).powf(tilt * 0.6),
                    1 => if k % 2 == 0 { 1.0 / (k as f32 + 1.0).powf(tilt * 0.6) } else { 0.0 },
                    2 => match k + 1 {
                        1 | 2 | 3 | 4 | 6 | 8 => 1.0 / (1.0 + k as f32 * (0.3 - 0.25 * ctrl)),
                        _ => 0.0,
                    },
                    3 => 1.0 / (1.0 + k as f32 * (1.5 - ctrl)),
                    _ => {
                        let fr = f * r;
                        let a = (-((fr - 650.0) / 220.0).powi(2)).exp() + 0.7 * (-((fr - 1100.0) / 260.0).powi(2)).exp() + 0.3 * (-((fr - 2600.0) / 400.0).powi(2)).exp();
                        a * (0.4 + ctrl) + 0.15 / (k as f32 + 1.0)
                    }
                };
            }
        }
    }

    /// Uma amostra (mono) do motor.
    #[allow(clippy::too_many_arguments)]
    #[inline]
    pub fn tick(&mut self, eng: Engine, sub: u8, table: usize, f: f32, ctrl: f32, env: f32, sr: f32) -> f32 {
        let dt = (f / sr).min(0.45);
        self.t += 1.0 / sr;
        match eng {
            Engine::Analog => 0.0,
            Engine::Wavetable => {
                let y = Wavetables::try_get().map_or(0.0, |w| w.sample(table, ctrl, self.ph, dt, self.wt_half));
                self.ph = (self.ph + dt).fract();
                y * 1.3
            }
            Engine::Fm => {
                const R: [f32; 5] = [1.0, 2.0, 3.0, 0.5, 3.5];
                let r = R[(sub as usize).min(4)];
                let idx = ctrl * 8.0 * (0.4 + 0.6 * env) * fm_key_scale(f);
                let m = (TAU * self.ph2).sin();
                let y = (TAU * self.ph + idx * m).sin();
                self.ph = (self.ph + dt).fract();
                self.ph2 = (self.ph2 + (dt * r).min(0.45)).fract();
                y
            }
            Engine::PhaseDist => {
                // o DCW deixa a subida da onda mais curta; abaixo de umas 4 amostras ela vira um
                // degrau e serrilha tudo (no pulso com DCW no máximo, a partir do C5 o som era quase
                // só serrilhado). Desde a 0.24.0 a subida nunca fica mais curta que 4 amostras (na taxa interna: com a
                // SOBREAMOSTRAGEM ligada isso dá 1 ou 2 amostras de saída): muda só
                // as notas agudas com o DCW alto (dez/2026)
                let d = (0.5 - 0.49 * ctrl.clamp(0.0, 1.0)).max((4.0 * dt).min(0.5));
                let p = self.ph;
                let y = match sub {
                    // serra
                    0 => {
                        let ph = if p < d { 0.5 * p / d } else { 0.5 + 0.5 * (p - d) / (1.0 - d) };
                        -(TAU * ph).cos()
                    }
                    // quadrada
                    1 => {
                        let q = (p * 2.0).fract();
                        let ph = if q < d { 0.5 * q / d } else { 0.5 };
                        let s = if p < 0.5 { 1.0 } else { -1.0 };
                        -(TAU * ph).cos() * s
                    }
                    // pulso
                    2 => {
                        let ph = if p < d { p / d } else { 1.0 };
                        -(TAU * ph).cos()
                    }
                    // senoide dupla
                    3 => {
                        let ph = if p < 0.5 { (p * 2.0).powf(1.0 + 3.0 * ctrl) * 0.5 } else { 0.5 + ((p - 0.5) * 2.0) * 0.5 };
                        -(2.0 * TAU * ph).cos()
                    }
                    // ressonante (CZ "reso"): seno rápido dentro de uma janela. A "ressonância" (k vezes
                    // a nota) para abaixo de 0,4 da taxa: acima disso ela dobrava no Nyquist e, nas
                    // notas agudas, o som era quase todo serrilhado (desde a 0.24.0)
                    _ => {
                        let k = (1.0 + 14.0 * ctrl).min((0.4 / (dt * self.os_fator)).max(1.0));
                        // a janela faz uma quina quando o ciclo recomeça: a inclinação vai de
                        // -sen(2πk) para 2πk. O polyBLAMP arredonda essa quina nas amostras em volta
                        let quina = TAU * k + (TAU * k).sin();
                        ((1.0 - p) * (TAU * p * k).sin() + quina * dt * blamp(p, dt)) * 1.3
                    }
                };
                self.ph = (self.ph + dt).fract();
                y
            }
            Engine::Additive => {
                let mut y = 0f32;
                self.add_amplitudes(sub, f, ctrl);
                // giro de cada parcial nesta amostra: nos harmônicos (r = k+1) o giro do parcial
                // k+1 é o do k vezes o da fundamental (uma multiplicação complexa em vez de um
                // seno e um cosseno por parcial); no sino (razões inarmônicas) seno e cosseno
                let w1 = TAU * f / sr;
                let (c1, s1) = (w1.cos(), w1.sin());
                let (mut ck_, mut sk_) = (1.0f32, 0.0f32);
                for k in 0..32 {
                    if sub != 3 {
                        let c = ck_ * c1 - sk_ * s1;
                        sk_ = sk_ * c1 + ck_ * s1;
                        ck_ = c;
                    }
                    if self.pamp[k] == 0.0 {
                        continue;
                    }
                    let amp = self.add_amp[k];
                    if amp == 0.0 {
                        continue;
                    }
                    let (c, s) = if sub == 3 {
                        let w = TAU * (f * BELL[k % 8] * (1 + k / 8) as f32) / sr;
                        (w.cos(), w.sin())
                    } else {
                        (ck_, sk_)
                    };
                    let (a, b) = (self.re[k], self.im[k]);
                    self.re[k] = a * c - b * s;
                    self.im[k] = a * s + b * c;
                    y += self.im[k] * amp * self.pamp[k];
                    self.pamp[k] *= self.pdec[k];
                }
                if (self.t * sr) as u32 % 2048 == 0 {
                    for k in 0..32 {
                        let m = (self.re[k] * self.re[k] + self.im[k] * self.im[k]).sqrt().max(1e-9);
                        self.re[k] /= m;
                        self.im[k] /= m;
                    }
                }
                y * 0.65
            }
            Engine::Granular => {
                let Some(gs) = GrainSources::try_get() else { return 0.0 };
                let src = &gs.src[(sub as usize).min(gs.src.len() - 1)];
                let ratio = f / GRAIN_BASE;
                // ~30 grãos por segundo, 50-150 ms, posição andando devagar + espalhamento
                self.gclock += 30.0 / sr;
                if self.gclock >= 1.0 {
                    self.gclock -= 1.0;
                    if let Some(g) = self.grains.iter().position(|g| !g.on) {
                        let spray = ctrl * 0.4 * self.rnd();
                        self.gscan = (self.gscan + 0.013).fract();
                        let len = (0.05 + 0.1 * (0.5 + 0.5 * self.rnd())) * sr;
                        let pos = ((self.gscan + spray).rem_euclid(1.0)) * (src.len() as f32 - len * ratio - 2.0).max(1.0);
                        let det = 1.0 + ctrl * 0.01 * self.rnd();
                        let pan = self.rnd() * ctrl;
                        self.grains[g] = Grain { on: true, pos, inc: ratio * det * GRAIN_SR / sr, age: 0.0, len, pan };
                    }
                }
                let mut y = 0f32;
                for g in self.grains.iter_mut().filter(|g| g.on) {
                    let i = g.pos as usize;
                    if i + 1 >= src.len() || g.age >= g.len {
                        g.on = false;
                        continue;
                    }
                    let fr = g.pos - i as f32;
                    let v = src[i] * (1.0 - fr) + src[i + 1] * fr;
                    let wdw = (PI * g.age / g.len).sin();
                    y += v * wdw * wdw * (1.0 - 0.3 * g.pan.abs());
                    g.pos += g.inc;
                    g.age += 1.0;
                }
                y * 1.0
            }
            Engine::Physical => self.physical(sub, f, ctrl, sr),
            Engine::Fm4 => {
                // tabela escolhe algoritmo (t % 8) e as formas de onda (t / 8); a forma escolhe
                // as razões; OSC CTRL = quanto os moduladores modulam (com o envelope)
                let (mods, outs) = ALG4[table % 8];
                let waves = WAVESET[(table / 8) % 8];
                let ratios = RATIO4[(sub as usize).min(4)];
                let op = self.fm4;
                let idx = ctrl * 5.0 * (0.35 + 0.65 * env) * fm_key_scale(f);
                // ANTI-SERRILHADO (opção, desde a 0.26.0): teto do índice para a banda do som (regra
                // de Carson, em cascata pelo algoritmo) caber abaixo do ponto em que dobraria. Tira
                // brilho das notas agudas com OSC CTRL alto; desligado, o som é o de antes
                let idx = if op.anti_alias { idx.min(self.fm4_beta_max(table, sub, dt, &ratios, &op) / FM4_RAD) } else { idx };
                let mut o = [0f32; 4];
                // de cima para baixo (op4 primeiro: ele só modula, com realimentação)
                for k in (0..4).rev() {
                    let mut pm = 0.0;
                    for j in 0..4 {
                        if mods[k] & (1 << j) != 0 {
                            pm += o[j];
                        }
                    }
                    if k == 3 {
                        // realimentação: a mesma de antes (OSC CTRL x índice), mas com teto de
                        // ~1,4 rad. Sem o teto ela passava de 4 rad com OSC CTRL alto e virava
                        // ruído caótico, que nenhuma sobreamostragem limpa.
                        let fb = if op.feedback > 0.0 { op.feedback.min(1.0) * FM4_FB_MAX } else { (ctrl * idx).min(FM4_FB_MAX) };
                        pm += 0.5 * (self.op_fb[0] + self.op_fb[1]) * fb;
                    }
                    let p = (self.op_ph[k] + pm * 0.25).rem_euclid(1.0);
                    let w = tx_wave(waves[k], p);
                    o[k] = w * if outs & (1 << k) != 0 { 1.0 } else { idx };
                    // nível e envelope do operador (padrão 1 e 1: o mesmo número de antes)
                    o[k] = o[k] * op.level[k] * op.env(k, self.t);
                    if k == 3 {
                        self.op_fb = [self.op_fb[1], w];
                    }
                    let r = if op.ratio[k] > 0.0 { op.ratio[k] } else { ratios[k] };
                    self.op_ph[k] = (self.op_ph[k] + (dt * r).min(0.45)).fract();
                }
                let n = outs.count_ones() as f32;
                (0..4).filter(|k| outs & (1 << k) != 0).map(|k| o[k]).sum::<f32>() / n.sqrt()
            }
            Engine::RingAm => {
                // OSC CTRL escolhe a razão do modulador (1 a 8, passa pelos inarmônicos)
                let r = 1.0 + 7.0 * ctrl;
                let p1 = self.op_ph[0];
                let p2 = self.op_ph[1];
                let y = match sub {
                    0 => (TAU * p1).sin() * (TAU * p2).sin(),
                    1 => (TAU * p1).sin() * (0.6 + 0.4 * (TAU * p2).sin()),
                    // serra e quadradas com polyBLEP (antes eram ingênuas: serrilhavam em qualquer taxa)
                    2 => saw_blep(p1, dt) * (TAU * p2).sin(),
                    3 => pulse_blep(p1, dt, 0.5) * pulse_blep(p2, (dt * r).min(0.45), 0.3) * 0.7,
                    // sino: o parcial de 2,76 some antes de passar de 20 kHz
                    _ => (TAU * p1).sin() * ((TAU * p2).sin() + 0.5 * hz_fade(2.76 * r * f) * (TAU * 2.76 * p2).sin()) * 0.8,
                };
                self.op_ph[0] = (p1 + dt).fract();
                self.op_ph[1] = (p2 + (dt * r).min(0.45)).fract();
                y
            }
            Engine::Dco => self.dco(sub, dt, ctrl),
            Engine::Ppg => {
                // posição: OSC CTRL + envelope (sobe, desce ou fixo), em degraus como o PPG
                let pos = match sub {
                    1 => ctrl + env * (1.0 - ctrl),
                    2 => ctrl * (1.0 - env),
                    3 => ctrl + 0.25 * env,
                    _ => ctrl,
                }
                .clamp(0.0, 1.0);
                let pos = if sub == 4 { pos } else { (pos * (FRAMES - 1) as f32).round() / (FRAMES - 1) as f32 };
                let y = Wavetables::try_get().map_or(0.0, |w| w.sample(table, pos, self.ph, dt, self.wt_half));
                self.ph = (self.ph + dt).fract();
                // conversor de 8 bits
                (y * 127.0).round() / 127.0 * 1.3
            }
            Engine::Vector => self.vector(sub, table, dt, ctrl, env, sr),
            Engine::La => self.la(sub, f, dt, ctrl, sr),
            Engine::Ipd => {
                let r = IPD_RATIO[table % 8];
                let idx = ctrl * 4.0 * (0.3 + 0.7 * env);
                let m1 = (TAU * self.op_ph[1]).sin();
                let m2 = (TAU * self.op_ph[3]).sin();
                let c1p = self.op_ph[0];
                let c2p = self.op_ph[2];
                let y = match sub {
                    // fase: M2 -> M1 e M4 -> M3, linhas somadas
                    0 => 0.6 * ((TAU * c1p + idx * m1).sin() + (TAU * c2p + idx * 0.6 * m2).sin()),
                    // anel: cada par multiplica (sino/metal)
                    1 => 0.8 * (TAU * c1p).sin() * (1.0 - ctrl + ctrl * m1) + 0.4 * (TAU * c2p).sin() * m2 * env,
                    // fase + anel
                    2 => {
                        let a = (TAU * c1p + idx * m1).sin();
                        a * (0.6 + 0.4 * m2 * ctrl)
                    }
                    // externo: a linha 2 modula a linha 1 (cascata longa, timbres agressivos)
                    3 => {
                        let b = (TAU * c2p + idx * 0.5 * m2).sin();
                        (TAU * c1p + idx * (m1 + b) * 0.6).sin()
                    }
                    // mistura dos quatro (órgão/coral digital)
                    _ => 0.45 * ((TAU * c1p).sin() + ctrl * m1 + (TAU * c2p).sin() * 0.7 + ctrl * 0.5 * m2),
                };
                for k in 0..4 {
                    self.op_ph[k] = (self.op_ph[k] + (dt * r[k]).min(0.45)).fract();
                }
                y
            }
            Engine::Ensemble => self.ensemble(sub, dt, ctrl, sr),
            Engine::Formant => self.formant(sub, table, f, dt, ctrl, sr),
            Engine::FilterBank => self.filter_bank(sub, table, f, dt, ctrl, sr),
            Engine::Coupled => self.coupled(sub, table, dt, ctrl),
            Engine::Noise => self.noise(sub, f, ctrl, sr),
            Engine::Resynth => self.resynth(sub, table, f, ctrl, sr),
            Engine::VcoSub => self.vco_sub(sub, dt, ctrl),
            Engine::Vpm => self.vpm(sub, table, f, dt, ctrl, env, sr),
        }
    }

    /// VPM: portadora senoidal com a fase mexida pelo modulador, depois o modelador de onda.
    /// O índice e a força do modelador abrem menos acima do dó 5 (como no FM), senão as bandas
    /// passam da metade da taxa e voltam como chiado.
    #[allow(clippy::too_many_arguments)]
    fn vpm(&mut self, sub: u8, table: usize, f: f32, dt: f32, ctrl: f32, env: f32, sr: f32) -> f32 {
        let c = ctrl.clamp(0.0, 1.0);
        let r = VPM_RATIO[table % 8];
        let ks = fm_key_scale(f);
        let pm = self.op_ph[1];
        let dm = (dt * r).min(0.45);
        let onda = (table / 8) % 4;
        let m = match onda {
            1 => 1.0 - 4.0 * (pm - 0.5).abs(),
            2 | 3 => {
                // serra e quadrada têm degraus, e um degrau na fase espalha bandas até muito
                // acima: um passa-baixa de 6 kHz (em Hz, igual em qualquer taxa) arredonda o degrau
                let d = if onda == 2 { saw_blep(pm, dm) } else { pulse_blep(pm, dm, 0.5) };
                self.op_fb[0] += (d - self.op_fb[0]) * (1.0 - (-TAU * 6_000.0 / sr).exp());
                self.op_fb[0]
            }
            _ => crate::fastmath::sin_turns(pm),
        };
        // serra e quadrada: no agudo modulam ainda menos
        let ki = if onda >= 2 { ks * ks } else { ks };
        let idx = c * 3.0 * (0.3 + 0.7 * env) * ki;
        let x = crate::fastmath::sin_turns(self.op_ph[0] + idx * m * (1.0 / TAU));
        // força do modelador: 1 (quase nada) a 4 (muitos harmônicos); no agudo cai mais depressa
        let g = 1.0 + 3.0 * c * (0.5 + 0.5 * env) * ks * ks;
        let y = match sub {
            // Chebyshev: harmônicos 2 a 5 somados à onda, mais fortes com a força
            1 => {
                let t2 = 2.0 * x * x - 1.0;
                let t3 = 2.0 * x * t2 - x;
                let t4 = 2.0 * x * t3 - t2;
                let t5 = 2.0 * x * t4 - t3;
                let a = (g - 1.0) * (1.0 / 3.0);
                (x + a * (0.7 * t2 + 0.5 * t3 + 0.35 * t4 + 0.25 * t5)) / (1.0 + 1.8 * a)
            }
            // dobra em triângulo (wavefolder) com as pontas arredondadas (sem quina, menos
            // harmônicos altos)
            2 => {
                let v = (g * x + 1.0) * 0.25;
                let d = 1.0 - 4.0 * (v - v.floor() - 0.5).abs();
                d * (1.5 - 0.5 * d * d)
            }
            // corte suave
            3 => (g * x).ftanh() / g.ftanh(),
            // anel: a onda modelada vezes o modulador
            4 => crate::fastmath::sin_turns(0.25 * g * x) * (0.35 + 0.65 * m),
            // seno: a curva de modelagem clássica do VPM
            _ => crate::fastmath::sin_turns(0.25 * g * x),
        };
        self.op_ph[0] = (self.op_ph[0] + dt).fract();
        self.op_ph[1] = (pm + dm).fract();
        y * 0.9
    }

    /// FM 4 op: o maior β (rad) com que a banda do som ainda não dobra. Banda de cada operador, em
    /// múltiplos da nota: a razão dele mais (0,5·β + 1) x a banda dos que o modulam (Carson em
    /// cascata, calibrado); a do OP4 conta a realimentação. O limite é metade da taxa de saída,
    /// também com a SOBREAMOSTRAGEM (o filtro dela não corta o bastante para dar folga).
    /// Guardado até a nota mudar mais de 0,5% ou o resto mudar.
    fn fm4_beta_max(&mut self, table: usize, sub: u8, dt: f32, ratios: &[f32; 4], op: &Fm4Op) -> f32 {
        let r: [f32; 4] = std::array::from_fn(|k| if op.ratio[k] > 0.0 { op.ratio[k] } else { ratios[k] });
        let key = [table as u32, u32::from(sub), r[0].to_bits(), r[1].to_bits(), r[2].to_bits(), r[3].to_bits(), op.feedback.to_bits()];
        let (dt0, k0, b0) = self.fm4_cap;
        if k0 == key && (dt - dt0).abs() <= 0.005 * dt0 {
            return b0;
        }
        let (mods, outs) = ALG4[table % 8];
        let fb = if op.feedback > 0.0 { op.feedback.min(1.0) * FM4_FB_MAX } else { FM4_FB_MAX };
        let limite = FM4_LIMITE / (dt * self.os_fator);
        let banda = |beta: f32| {
            let mut b = [0f32; 4];
            for k in (0..4).rev() {
                let mut m = 0.0;
                for j in 0..4 {
                    if mods[k] & (1 << j) != 0 {
                        m += b[j];
                    }
                }
                b[k] = r[k] + if m > 0.0 { (beta * FM4_CASCATA + 1.0) * m } else { 0.0 };
                if k == 3 {
                    b[k] += r[k] * FM4_RAD * fb;
                }
            }
            (0..4).filter(|k| outs & (1 << k) != 0).map(|k| b[k]).fold(0f32, f32::max)
        };
        let teto = 5.0 * FM4_RAD; // o maior β que o OSC CTRL pede
        let b = if banda(teto) <= limite {
            teto
        } else if banda(0.0) >= limite {
            0.0
        } else {
            let (mut lo, mut hi) = (0.0, teto);
            for _ in 0..14 {
                let mid = 0.5 * (lo + hi);
                if banda(mid) <= limite { lo = mid } else { hi = mid }
            }
            lo
        };
        self.fm4_cap = (dt, key, b);
        b
    }

    /// VCO SUB: serra e pulso do mesmo núcleo e o sub dos divisores dele (cada volta do núcleo
    /// conta no divisor, então as bordas do sub caem junto com as da serra). O pulso vai de 50%
    /// (OSC CTRL 0) a 5% (OSC CTRL 1). Os volumes somam como no mixer; acima de um volume cheio
    /// o total baixa aos poucos, para três no máximo não estourarem o filtro.
    fn vco_sub(&mut self, sub: u8, dt: f32, ctrl: f32) -> f32 {
        let m = self.vco;
        let ph = self.ph;
        let pw = 0.5 - 0.45 * ctrl.clamp(0.0, 1.0);
        let mut y = 0.0;
        if m.saw > 0.0 {
            y += m.saw * saw_blep4(ph, dt);
        }
        if m.pulse > 0.0 {
            y += m.pulse * pulse_blep4(ph, dt, pw);
        }
        // divisores do núcleo: por 2 (1 oitava) e por 4 (2 oitavas); o pulso de 25% fica alto numa
        // volta de 4. As formas 3 e 4 somam os dois divisores (não estão no SH-101: saem do mesmo
        // circuito e enchem o grave)
        if m.sub > 0.0 {
            let (s2, s4) = (((self.vph[0] % 2.0) + ph) * 0.5, (self.vph[0] + ph) * 0.25);
            let (d2, d4) = (dt * 0.5, dt * 0.25);
            let z = match sub {
                0 => pulse_blep4(s2, d2, 0.5),
                1 => pulse_blep4(s4, d4, 0.5),
                2 => pulse_blep4(s4, d4, 0.25),
                3 => 0.6 * (pulse_blep4(s2, d2, 0.5) + pulse_blep4(s4, d4, 0.5)),
                _ => 0.6 * (pulse_blep4(s2, d2, 0.5) + pulse_blep4(s4, d4, 0.25)),
            };
            y += m.sub * z;
        }
        self.ph += dt;
        if self.ph >= 1.0 {
            self.ph -= 1.0;
            self.vph[0] += 1.0;
            if self.vph[0] >= 4.0 {
                self.vph[0] = 0.0;
            }
        }
        let total = m.saw + m.pulse + m.sub;
        y * (0.75 / (0.5 + 0.5 * total).max(1.0))
    }

    /// DCO: serra, pulso e sub (quadrada uma oitava abaixo) do mesmo contador, estável.
    fn dco(&mut self, sub: u8, dt: f32, ctrl: f32) -> f32 {
        let ph = self.ph;
        let pw = 0.5 - 0.45 * ctrl.clamp(0.0, 1.0);
        // bordas com o polyBLEP de 4 pontos (desde a 0.25.0)
        let saw = saw_blep4(ph, dt);
        let pul = pulse_blep4(ph, dt, pw);
        // sub: fase de meia velocidade
        let sp = self.ph2;
        let subo = pulse_blep4(sp, dt * 0.5, 0.5);
        let y = match sub {
            0 => saw + 0.6 * subo,
            1 => pul + 0.6 * subo,
            2 => 0.75 * (saw + pul),
            3 => 0.6 * (saw + pul) + 0.5 * subo,
            _ => subo + 0.3 * saw,
        };
        self.ph += dt;
        if self.ph >= 1.0 {
            self.ph -= 1.0;
        }
        self.ph2 += dt * 0.5;
        if self.ph2 >= 1.0 {
            self.ph2 -= 1.0;
        }
        y * 0.75
    }

    /// Vetor: A, B, C, D = quatro tabelas (a escolhida e as de três famílias seguintes);
    /// X e Y saem do OSC CTRL, do envelope ou de um movimento próprio.
    fn vector(&mut self, sub: u8, table: usize, dt: f32, ctrl: f32, env: f32, sr: f32) -> f32 {
        let (x, y) = match sub {
            // X = OSC CTRL, Y = envelope
            0 => (ctrl, env),
            // círculo lento (OSC CTRL = velocidade)
            1 => {
                self.vlfo[0] = (self.vlfo[0] + (0.05 + 1.5 * ctrl) / sr).fract();
                let a = TAU * self.vlfo[0];
                (0.5 + 0.45 * a.cos(), 0.5 + 0.45 * a.sin())
            }
            // diagonal com o envelope
            2 => (env * (0.3 + 0.7 * ctrl), env),
            // fixo (OSC CTRL = X, Y no meio)
            3 => (ctrl, 0.5),
            // caminho aleatório lento
            _ => {
                if (self.t * sr) as u32 % 64 == 0 {
                    let (a, b) = (self.rnd(), self.rnd());
                    let k = (0.002 + 0.03 * ctrl) * 64.0 / (sr / 1000.0);
                    self.vwalk[0] = (self.vwalk[0] + a * k).clamp(0.0, 1.0);
                    self.vwalk[1] = (self.vwalk[1] + b * k).clamp(0.0, 1.0);
                }
                (self.vwalk[0], self.vwalk[1])
            }
        };
        let Some(w) = Wavetables::try_get() else {
            self.ph = (self.ph + dt).fract();
            return 0.0;
        };
        let t = table % TABLES;
        let a = w.sample(t, 0.2, self.ph, dt, self.wt_half);
        let b = w.sample((t + 8) % TABLES, 0.5, self.ph, dt, self.wt_half);
        let c = w.sample((t + 16) % TABLES, 0.3, self.ph, dt, self.wt_half);
        let d = w.sample((t + 40) % TABLES, 0.6, self.ph, dt, self.wt_half);
        self.ph = (self.ph + dt).fract();
        let (x, y) = (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0));
        ((a * (1.0 - x) + b * x) * (1.0 - y) + (c * (1.0 - x) + d * x) * y) * 1.2
    }

    /// LA: os primeiros ~100 ms são um transiente (sopro, martelo, dedilhado, metal, sino)
    /// e depois fica a parte sintetizada; OSC CTRL = nível do ataque.
    fn la(&mut self, sub: u8, f: f32, dt: f32, ctrl: f32, sr: f32) -> f32 {
        let t = self.t;
        let lvl = 0.3 + 1.2 * ctrl;
        // parte sintetizada
        let body = match sub {
            1 => pulse_blep(self.ph, dt, 0.3) * 0.7,
            4 => (TAU * self.ph).sin() * 0.8 + saw_blep(self.ph, dt) * 0.15,
            _ => saw_blep(self.ph, dt) * 0.7,
        };
        self.ph += dt;
        if self.ph >= 1.0 {
            self.ph -= 1.0;
        }
        let atk = match sub {
            // sopro: ruído num passa-banda em 2,5x a nota
            0 => {
                let e = (-t / 0.12).exp();
                if e < 1e-4 {
                    0.0
                } else {
                    let g = (std::f32::consts::PI * (f * 2.5).min(sr * 0.4) / sr).tan();
                    let k = 0.5;
                    let x = self.rnd();
                    let a1 = 1.0 / (1.0 + g * (g + k));
                    let v3 = x - self.vbp[1];
                    let v1 = a1 * self.vbp[0] + g * a1 * v3;
                    let v2 = self.vbp[1] + g * v1;
                    self.vbp = [2.0 * v1 - self.vbp[0], 2.0 * v2 - self.vbp[1]];
                    v1 * e * 1.5
                }
            }
            // martelo / dedilhado / metal / sino: parciais com queda rápida + clique
            _ => {
                const R: [[f32; 6]; 4] = [
                    [3.1, 5.7, 8.9, 1.0, 2.0, 12.3],
                    [1.0, 2.0, 3.0, 4.0, 5.0, 6.0],
                    [1.0, 2.76, 5.4, 8.93, 13.34, 3.9],
                    [1.0, 2.0, 3.01, 4.17, 5.43, 6.8],
                ];
                const T: [f32; 4] = [0.04, 0.03, 0.3, 1.2];
                let i = (sub as usize - 1).min(3);
                let e = (-t / T[i]).exp();
                if e < 1e-4 {
                    0.0
                } else {
                    let mut y = 0.0;
                    for k in 0..6 {
                        let fr = f * R[i][k];
                        if fr < sr * 0.45 {
                            y += (TAU * self.vph[k]).sin() / (1.0 + k as f32 * 0.7);
                        }
                        self.vph[k] = (self.vph[k] + (fr / sr).min(0.45)).fract();
                    }
                    let click = if t < 0.004 { self.rnd() * (1.0 - t / 0.004) * 0.5 } else { 0.0 };
                    (y * 0.6 + click) * e
                }
            }
        };
        // a sustentação entra enquanto o ataque some
        let fade = if sub == 4 { 1.0 } else { (t / 0.06).min(1.0) * 0.7 + 0.3 };
        body * fade + atk * lvl
    }

    /// Divisão de oitava + ensemble: 3 cópias de cada pé moduladas por dois LFOs (~0,6 e ~6 Hz),
    /// como o ensemble de BBD das máquinas de cordas.
    fn ensemble(&mut self, sub: u8, dt: f32, ctrl: f32, sr: f32) -> f32 {
        // pés: (relação de frequência, nível) de cada registro
        let feet: [(f32, f32); 2] = match sub {
            0 => [(1.0, 0.8), (2.0, 0.55)],  // violino 8' + 4'
            1 => [(1.0, 1.0), (2.0, 0.0)],   // viola 8'
            2 => [(0.5, 0.8), (1.0, 0.6)],   // cello 16' + 8'
            3 => [(0.5, 1.0), (1.0, 0.25)],  // contrabaixo 16'
            _ => [(1.0, 0.8), (1.0, 0.8)],   // metais: serra + pulso
        };
        self.vlfo[0] = (self.vlfo[0] + 0.63 / sr).fract();
        self.vlfo[1] = (self.vlfo[1] + 6.1 / sr).fract();
        let depth = 0.004 * ctrl;
        let mut y = 0.0;
        for c in 0..3 {
            let off = c as f32 / 3.0;
            let m = 1.0 + depth * ((TAU * (self.vlfo[0] + off)).sin() + 0.25 * (TAU * (self.vlfo[1] + off)).sin());
            for (j, &(r, lv)) in feet.iter().enumerate() {
                if lv == 0.0 {
                    continue;
                }
                let k = c * 2 + j;
                let d = (dt * r * m).min(0.45);
                let ph = self.vph[k];
                let w = if sub == 4 && j == 1 { pulse_blep4(ph, d, 0.25) } else { saw_blep4(ph, d) };
                y += w * lv;
                let mut p = ph + d;
                if p >= 1.0 {
                    p -= 1.0;
                }
                self.vph[k] = p;
            }
        }
        // o filtro dos chips BBD (dois polos em ~9 kHz): as máquinas de cordas passavam o som
        // pelo ensemble de BBD, e os filtros dele tiravam o topo; é o que as deixa "escuras"
        // (desde a 0.25.0)
        if self.bbd_a.1 != sr {
            self.bbd_a = (1.0 - (-TAU * BBD_HZ / sr).exp(), sr);
        }
        let a = self.bbd_a.0;
        self.bbd[0] += a * (y - self.bbd[0]);
        self.bbd[1] += a * (self.bbd[0] - self.bbd[1]);
        self.bbd[1] * 0.3
    }

    /// Chave dos coeficientes dos modos novos: muda quando nota, OSC CTRL, taxa, tipo ou tabela mudam.
    #[inline]
    fn new_key(&mut self, f: f32, ctrl: f32, sr: f32, sub: u8, table: usize) -> bool {
        let k = (f.to_bits(), ctrl.to_bits(), sr.to_bits(), sub, table as u16);
        if k == self.nk {
            return false;
        }
        self.nk = k;
        true
    }

    /// SVF (Simper) passa-banda com ganho de pico 1: coeficientes (g, k, ganho).
    fn bp_coefs(fc: f32, bw: f32, sr: f32, gain: f32) -> [f32; 3] {
        let fc = fc.clamp(20.0, sr * 0.45);
        let g = crate::fastmath::tan_filter(PI * fc / sr);
        let q = (fc / bw.max(0.5)).clamp(0.5, 500.0);
        [g, 1.0 / q, gain]
    }

    /// Um passo do SVF passa-banda (estado s = [ic1eq, ic2eq]); devolve a banda normalizada.
    #[inline]
    fn bp_run(s: &mut [f32; 2], c: &[f32; 3], x: f32) -> f32 {
        let (g, k) = (c[0], c[1]);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v1 = a1 * (s[0] + g * (x - s[1]));
        let v2 = s[1] + g * v1;
        s[0] = 2.0 * v1 - s[0];
        s[1] = 2.0 * v2 - s[1];
        v1 * k
    }

    /// FORMANTES: excitação + 3 formantes da vogal (tabela do vocoder).
    fn formant(&mut self, sub: u8, table: usize, f: f32, dt: f32, ctrl: f32, sr: f32) -> f32 {
        if self.new_key(f, ctrl, sr, sub, table) {
            let pos = ctrl.clamp(0.0, 1.0) * 4.0;
            let i = (pos as usize).min(3);
            let fr = pos - i as f32;
            // tamanho da voz: baixo (-0,35 oit.) .. criança (+0,45 oit.)
            let shift = crate::fastmath::exp2(-0.35 + 0.8 * (table % 8) as f32 / 7.0);
            for k in 0..3 {
                let (a, b) = (crate::vocoder::VOWELS[i][k], crate::vocoder::VOWELS[i + 1][k]);
                let fc = (a.0 + (b.0 - a.0) * fr) * shift;
                let bw = (a.1 + (b.1 - a.1) * fr) * shift * 1.3;
                self.nc[k] = Self::bp_coefs(fc, bw, sr, crate::vocoder::FORMANT_GAIN[k]);
            }
        }
        let ph = self.ph;
        let saw = saw_blep(ph, dt);
        let x = match sub {
            0 => saw,
            // pulso glotal: pulso estreito (mais rico, mais "voz")
            1 => pulse_blep(ph, dt, 0.12) * 0.8,
            // sopro: serra com ruído
            2 => saw * 0.7 + self.rnd() * 0.5,
            // sussurro: só ruído
            3 => self.rnd() * 1.2,
            // coro: três serras levemente desafinadas
            _ => {
                let mut y = saw * 0.6;
                for c in 0..2 {
                    let d = dt * (1.0 + [0.006, -0.0045][c]);
                    let p = self.vph[c];
                    y += saw_blep(p, d) * 0.5;
                    self.vph[c] = (p + d).fract();
                }
                y
            }
        };
        self.ph = (ph + dt).fract();
        let mut y = 0.0;
        for k in 0..3 {
            let c = self.nc[k];
            y += Self::bp_run(&mut self.ns[k], &c, x) * c[2];
        }
        y * 1.6
    }

    /// BANCO DE FILTROS: 12 ressonadores de 2 polos excitados por serra e ruído.
    fn filter_bank(&mut self, sub: u8, table: usize, f: f32, dt: f32, ctrl: f32, sr: f32) -> f32 {
        const METAL: [f32; 12] = [1.0, 1.59, 2.14, 2.30, 2.65, 2.92, 3.16, 3.50, 3.60, 4.06, 4.15, 4.60];
        const GLASS: [f32; 12] = [1.0, 2.32, 4.25, 6.63, 9.38, 12.5, 2.01, 4.6, 7.0, 10.1, 13.4, 16.0];
        const BELL: [f32; 12] = [0.5, 1.0, 1.19, 1.56, 2.0, 2.51, 2.66, 3.01, 4.1, 5.4, 6.8, 8.2];
        // (0x40: a conta do FORMANTES com a mesma nota não vale aqui, quando se troca de motor)
        if self.new_key(f, ctrl, sr, sub | 0x40, table) {
            let mut seed = 0x9E37_79B9u32 ^ (table as u32).wrapping_mul(2_654_435_761);
            // OSC CTRL: duração das ressonâncias (Q) e brilho (quanto os altos pesam)
            let q = 20.0 + 380.0 * ctrl.clamp(0.0, 1.0);
            let tilt = 0.35 + 0.6 * ctrl.clamp(0.0, 1.0);
            for k in 0..12 {
                let r = match sub {
                    0 => (k + 1) as f32,
                    1 => METAL[k],
                    2 => GLASS[k],
                    3 => BELL[k],
                    _ => {
                        seed ^= seed << 13;
                        seed ^= seed >> 17;
                        seed ^= seed << 5;
                        1.0 + 11.0 * (seed as f32 / u32::MAX as f32)
                    }
                };
                let fk = f * r;
                // parcial acima de ~18 kHz some (sem dobrar no Nyquist)
                let g = hz_fade(fk) * tilt.powi(k as i32) * if fk < sr * 0.45 { 1.0 } else { 0.0 };
                self.nc[k] = Self::bp_coefs(fk.min(sr * 0.45), fk / q, sr, g);
            }
        }
        let ph = self.ph;
        let x = saw_blep(ph, dt) * 0.5 + self.rnd() * 0.35;
        self.ph = (ph + dt).fract();
        let mut y = 0.0;
        for k in 0..12 {
            let c = self.nc[k];
            if c[2] > 0.0 {
                y += Self::bp_run(&mut self.ns[k], &c, x) * c[2];
            }
        }
        y * 1.1
    }

    /// ACOPLADOS: 3 osciladores em anel de modulação de fase, com teto no acoplamento.
    fn coupled(&mut self, sub: u8, table: usize, dt: f32, ctrl: f32) -> f32 {
        const RATIOS: [[f32; 3]; 8] = [
            [1.0, 1.0, 1.0],
            [1.0, 2.0, 3.0],
            [1.0, 1.5, 2.0],
            [1.0, 0.5, 1.5],
            [1.0, 1.007, 0.993],
            [1.0, 3.0, 5.0],
            [1.0, 1.414, 2.236],
            [1.0, 2.01, 0.499],
        ];
        let r = RATIOS[table % 8];
        // teto de ~1,2 rad no acoplamento: acima disso vira ruído caótico
        let amt = ctrl.clamp(0.0, 1.0) * 0.19;
        let w = |p: f32| -> f32 {
            match sub {
                0 => crate::fastmath::sin_turns(p),
                1 => 1.0 - 4.0 * (p - 0.5).abs(),
                2 => crate::fastmath::sin_turns(p) + 0.3 * crate::fastmath::sin_turns(2.0 * p),
                3 => (crate::fastmath::sin_turns(p) * 2.5).ftanh(),
                _ => crate::fastmath::sin_turns(p + 0.25 * crate::fastmath::sin_turns(p)),
            }
        };
        let mut out = [0f32; 3];
        for k in 0..3 {
            // cada um é modulado pelo anterior (o 1º pelo 3º do passo anterior)
            let m = if k == 0 { self.vph[5] } else { out[k - 1] };
            let p = (self.op_ph[k] + amt * m).rem_euclid(1.0);
            out[k] = w(p);
            self.op_ph[k] = (self.op_ph[k] + (dt * r[k]).min(0.45)).fract();
        }
        self.vph[5] = out[2];
        ((out[0] + 0.6 * out[1] + 0.4 * out[2]) * 0.55).ftanh()
    }

    /// RUÍDO: branco, rosa, marrom, azul e afinado na nota.
    fn noise(&mut self, sub: u8, f: f32, ctrl: f32, sr: f32) -> f32 {
        let w = self.rnd();
        let c = ctrl.clamp(0.0, 1.0);
        match sub {
            0 => w * (0.6 + 0.4 * c),
            // rosa (Paul Kellet, versão econômica)
            1 => {
                let s = &mut self.ns[0];
                s[0] = 0.99765 * s[0] + w * 0.099_046;
                s[1] = 0.963 * s[1] + w * 0.296_516_4;
                let s2 = &mut self.ns[1];
                s2[0] = 0.57 * s2[0] + w * 1.052_691_3;
                (self.ns[0][0] + self.ns[0][1] + self.ns[1][0] + w * 0.1848) * 0.25
            }
            // marrom: integrado com vazamento
            2 => {
                let s = &mut self.ns[0];
                s[0] = (s[0] * 0.997 + w * 0.06).clamp(-1.0, 1.0);
                s[0] * 2.5
            }
            // azul: diferença (mais agudo)
            3 => {
                let s = &mut self.ns[0];
                let y = w - s[0];
                s[0] = w;
                y * 0.5
            }
            // afinado: passa-banda na nota, OSC CTRL = ressonância
            _ => {
                if self.new_key(f, c, sr, sub | 0x80, 0) {
                    let q = 4.0 + 150.0 * c;
                    self.nc[0] = Self::bp_coefs(f, f / q, sr, 1.0);
                }
                let k = self.nc[0];
                Self::bp_run(&mut self.ns[0], &k, w) * (1.5 + 3.0 * c)
            }
        }
    }

    /// Coeficientes dos modos da marimba (eram powf/exp/cos/sin por amostra e por modo).
    fn marimba_coefs(&mut self, f: f32, sr: f32) {
        for (k, r) in MARIMBA.iter().enumerate() {
            let fk = (f * r).min(sr * 0.45);
            let t60 = if k == 0 { 1.6 } else { 0.5 / k as f32 } * (440.0 / f).powf(0.3);
            let rr = (-6.9 / (t60 * sr)).exp();
            let w = TAU * fk / sr;
            self.mar_c[k] = [2.0 * rr * w.cos(), rr * rr, w.sin()];
        }
    }

    fn physical(&mut self, sub: u8, f: f32, ctrl: f32, sr: f32) -> f32 {
        let blen = self.buf.len();
        let total = (sr / f).clamp(2.0, (blen - 4) as f32);
        match sub {
            // corda dedilhada / friccionada (Karplus-Strong com passa-tudo fracionário)
            0 | 1 => {
                let a = 0.1 + 0.6 * (1.0 - ctrl);
                // nas notas agudas demais (perto de 11 kHz) a corda não cabe no laço: com menos de 2
                // amostras o passa-tudo fica instável e o som vira NaN
                let tl = (total - a / (1.0 - a)).max(2.0);
                let len = tl.floor().max(2.0) as usize;
                let d = tl - len as f32;
                let c = (1.0 - d) / (1.0 + d);
                let r = (self.w + blen - len) % blen;
                let x = self.buf[r];
                self.lp = x + (self.lp - x) * a;
                let ap = c * self.lp + self.ap[0] - c * self.ap[1];
                self.ap = [self.lp, ap];
                let g = if self.held { if sub == 0 { 0.9985 } else { 0.9995 } } else { 0.97 };
                let mut y = ap * g;
                if sub == 1 && self.held {
                    // arco: o atrito (pega-solta) empurra a corda no tom dela a cada ciclo;
                    // a entrada cresce devagar como uma arcada
                    let swell = 1.0 - (-self.t * 6.0).exp();
                    self.ph = (self.ph + f / sr).fract();
                    let stick = 2.0 * self.ph - 1.0;
                    y += (0.012 * stick + 0.003 * self.rnd()) * self.excite * swell;
                }
                self.buf[self.w] = if y.abs() < 1e-20 { 0.0 } else { y };
                self.w = (self.w + 1) % blen;
                y * if sub == 0 { 4.0 } else { 5.0 }
            }
            // flauta (modelo de jato e tubo, como o da STK), afinada. Até a 0.61.0 só tocava assim com o
            // REALISMO: sem ele, o filtro tinha o sinal trocado e o tubo oscilava perto de 24 kHz. O
            // tubo sopra no modo 1,5x, por isso ele é 1,5 vez mais comprido; a leitura é fracionária
            // para afinar no agudo.
            2 => {
                // acima disto o jato fica curto demais e as notas graves pulam para outro modo do tubo
                let ctrl = ctrl.min(0.8);
                let w = TAU * f / sr;
                let polo = 0.7 - 0.1 * 22_050.0 / sr;
                // atraso do filtro do tubo na nota (amostras)
                let fase = (polo * w.sin()).atan2(1.0 - polo * w.cos()) / w;
                let tubo = (total * 1.5 * (1.0 + 0.003 + 0.0385 * ctrl) - fase + 0.1).clamp(2.0, (blen - 4) as f32);
                let ler = |b: &[f32], w: usize, d: f32| {
                    let i = d as usize;
                    let fr = d - i as f32;
                    let (x0, x1) = (b[(w + blen - i) % blen], b[(w + blen - i - 1) % blen]);
                    x0 + (x1 - x0) * fr
                };
                let bore = ler(&self.buf, self.w, tubo);
                self.lp = polo * self.lp - (1.0 - polo) * bore;
                let dc = self.lp - self.lp2 + 0.995 * self.fb;
                self.lp2 = self.lp;
                self.fb = dc;
                // (com menos de 0,9 de sopro as notas fracas não chegavam a soar)
                // sopro com um vibrato leve que entra depois do ataque, e o ar junto da nota
                let attack = 1.0 - (-self.t * 28.0).exp();
                let vib = 0.035 * (self.t * 1.6 - 0.4).clamp(0.0, 1.0) * (TAU * 5.1 * self.t).sin();
                let sopro = if self.held { (0.9 + 0.1 * self.excite + vib) * attack } else { 0.0 };
                let pd = sopro * (1.0 + (0.05 + 0.10 * ctrl) * self.rnd()) - 0.5 * dc;
                self.buf2[self.w2] = pd;
                let jato = ler(&self.buf2, self.w2, (tubo * (0.32 - 0.06 * (ctrl - 0.3))).max(1.0));
                self.w2 = (self.w2 + 1) % blen;
                let v = (jato * (jato * jato - 1.0)).clamp(-1.0, 1.0) + 0.5 * dc;
                self.buf[self.w] = v;
                self.w = (self.w + 1) % blen;
                bore * 0.9
            }
            // metal: lábios (reflexão saturada) + tubo
            3 => {
                // o tubo tem meia volta da nota menos o atraso do filtro dos lábios, com leitura
                // fracionária: em amostras inteiras, do Lá 3 para cima ficava até um semitom desafinado
                let p = 0.2 + 0.4 * (1.0 - ctrl);
                let w = TAU * f / sr;
                let fase = (p * w.sin()).atan2(1.0 - p * w.cos()) / w;
                let tubo = (total * 0.5 - fase).max(1.0);
                let i = tubo as usize;
                let (x0, x1) = (self.buf[(self.w + blen - i) % blen], self.buf[(self.w + blen - i - 1) % blen]);
                let back = x0 + (x1 - x0) * (tubo - i as f32);
                let press = if self.held { (0.4 + 0.6 * self.excite) * (1.0 - (-self.t * 30.0).exp()) } else { 0.0 };
                let lip = (press - back) * (0.8 + 1.2 * ctrl);
                let open = (lip * 3.0).ftanh().max(0.0);
                let y = open * press + back * (1.0 - open) * -0.97;
                self.lp = y + (self.lp - y) * p;
                self.buf[self.w] = self.lp.clamp(-2.0, 2.0);
                self.w = (self.w + 1) % blen;
                self.fb = self.fb * 0.995 + (self.lp - self.fb) * 0.005;
                (self.lp - self.fb) * 0.8
            }
            // marimba: 4 modos ressonantes batidos
            _ => {
                let strike = if self.excite > 0.0 {
                    let e = self.excite;
                    self.excite = 0.0;
                    e
                } else {
                    0.0
                };
                let key = (f.to_bits(), sr.to_bits());
                if key != self.mar_key {
                    self.mar_key = key;
                    self.marimba_coefs(f, sr);
                }
                let mut y = 0.0;
                for k in 0..MARIMBA.len() {
                    let [c1, c2, sw] = self.mar_c[k];
                    let m = &mut self.modes[k];
                    let amp = [1.0, 0.35 * (0.3 + ctrl), 0.12 * ctrl, 0.05 * ctrl][k];
                    let v = c1 * m[0] - c2 * m[1] + strike * amp * sw;
                    m[1] = m[0];
                    m[0] = v;
                    y += v;
                }
                y * 1.8
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn mag(x: &[f32], f: f32) -> f32 {
        let (mut a, mut b) = (0f32, 0f32);
        for (i, v) in x.iter().enumerate() {
            let p = TAU * f * i as f32 / SR;
            a += v * p.sin();
            b += v * p.cos();
        }
        (a * a + b * b).sqrt() / x.len() as f32
    }

    /// FORMANTES -> BANCO DE FILTROS na mesma nota: o banco tem de fazer as contas dele, e não usar os
    /// filtros que o FORMANTES deixou guardados.
    #[test]
    fn filter_bank_after_formant_uses_its_own_filters() {
        let mut novo = ExtVoice::default();
        novo.start(Engine::FilterBank, 0, 200.0, 0.8, SR, 1);
        novo.tick(Engine::FilterBank, 0, 0, 200.0, 0.5, 1.0, SR);
        let mut v = ExtVoice::default();
        v.start(Engine::Formant, 0, 200.0, 0.8, SR, 1);
        v.tick(Engine::Formant, 0, 0, 200.0, 0.5, 1.0, SR);
        v.tick(Engine::FilterBank, 0, 0, 200.0, 0.5, 1.0, SR);
        assert_eq!(v.nc, novo.nc);
    }

    #[test]
    fn resynthesis_follows_the_measured_partials() {
        use crate::ressintese::Zone;
        let f = 261.63;
        for sub in [0u8, 1] {
            let mut v = ExtVoice::default();
            v.start(Engine::Resynth, sub, f, 0.8, SR, 1);
            let x: Vec<f32> = (0..(SR as usize)).map(|_| v.tick(Engine::Resynth, sub, 0, f, 0.0, 1.0, SR)).collect();
            let z = Zone::nearest(0, f);
            // janela de 100 ms em torno de 0,5 s: cada parcial forte no nível medido (±2 dB)
            let seg = &x[(0.45 * SR) as usize..(0.55 * SR) as usize];
            let n = if sub == 1 { 16 } else { 32 };
            for k in 0..6 {
                let alvo = z.db_at(0.5, k);
                if alvo < -40.0 {
                    continue;
                }
                let medido = 20.0 * (2.0 * mag(seg, f * z.ratio(k)) / 0.7).log10();
                assert!((medido - alvo).abs() < 2.0, "forma {sub} parcial {}: {medido:.1} dB, gravação {alvo:.1} dB", k + 1);
            }
            // AO VIVO: parcial 20 não toca; ESTÚDIO toca se a gravação tiver
            let p20 = mag(seg, f * z.ratio(19));
            if n == 16 {
                assert!(p20 < 1e-4, "{p20}");
            }
            assert!(x.iter().all(|y| y.is_finite() && y.abs() < 2.0));
        }
        // CONGELADO: o nível fica parado
        let mut v = ExtVoice::default();
        v.start(Engine::Resynth, 4, f, 0.8, SR, 1);
        let x: Vec<f32> = (0..(2 * SR as usize)).map(|_| v.tick(Engine::Resynth, 4, 0, f, 0.3, 1.0, SR)).collect();
        let a = mag(&x[(0.5 * SR) as usize..(0.6 * SR) as usize], f);
        let b = mag(&x[(1.8 * SR) as usize..(1.9 * SR) as usize], f);
        assert!((a / b - 1.0).abs() < 0.02, "{a} {b}");
    }

    #[test]
    fn every_engine_plays_in_tune_and_finite() {
        let engines = [
            Engine::Wavetable, Engine::Fm, Engine::PhaseDist, Engine::Additive, Engine::Granular, Engine::Physical, Engine::Fm4, Engine::RingAm, Engine::Dco,
            Engine::Ppg, Engine::Vector, Engine::La, Engine::Ipd, Engine::Ensemble, Engine::Formant, Engine::FilterBank, Engine::Coupled, Engine::Noise,
            Engine::Resynth, Engine::VcoSub, Engine::Vpm,
        ];
        for e in engines {
            for sub in 0..5u8 {
                let mut v = ExtVoice::default();
                let f = 220.0;
                v.start(e, sub, f, 0.9, SR, 77);
                let x: Vec<f32> = (0..24_000).map(|_| v.tick(e, sub, (sub as usize) * 9, f, 0.5, 0.7, SR)).collect();
                assert!(x.iter().all(|s| s.is_finite()), "{e:?} {sub}");
                let pk = x.iter().fold(0f32, |a, s| a.max(s.abs()));
                assert!(pk > 0.01 && pk < 4.0, "{e:?} {sub}: {pk}");
                // afinação: os que têm altura definida (sino/metal podem ter parciais fora)
                // (formante com sussurro, banco de metal/vidro/sino/aleatório e o ruído não têm altura)
                let sem_altura = (e == Engine::Formant && sub == 3) || (e == Engine::FilterBank && sub >= 1) || (e == Engine::Noise && sub < 4);
                if !(e == Engine::Additive && sub == 3) && e != Engine::Granular && e != Engine::RingAm && !(e == Engine::Fm4 && sub >= 2) && !sem_altura {
                    let seg = &x[4800..];
                    let at = mag(seg, f) + mag(seg, 2.0 * f);
                    let off = mag(seg, f * 2f32.powf(0.5 / 12.0)) + mag(seg, 2.0 * f * 2f32.powf(0.5 / 12.0));
                    assert!(at > off * 3.0, "{e:?} {sub}: {at} {off}");
                }
            }
        }
    }

    #[test]
    fn wavetable_has_no_aliasing_up_high() {
        let mut v = ExtVoice::default();
        let f = 3000.0;
        v.start(Engine::Wavetable, 0, f, 1.0, SR, 3);
        let x: Vec<f32> = (0..24_000).map(|_| v.tick(Engine::Wavetable, 0, 0, f, 0.0, 1.0, SR)).collect();
        let alias = mag(&x, 48_000.0 - 3.0 * 3000.0 - 3000.0 * 4.0 + 700.0) + mag(&x, 5100.0);
        assert!(alias < mag(&x, f) * 0.02, "{alias}");
    }
}
#[cfg(test)]
mod user_tables {
    use super::*;
    #[test]
    fn imported_wavetable_matches_its_wave() {
        // um ciclo de serra de 2048 pontos vira a tabela 65 (índice 64)
        let dir = wavetable_folder();
        let _ = std::fs::create_dir_all(&dir);
        let saw: Vec<f32> = (0..2048).map(|i| 2.0 * i as f32 / 2048.0 - 1.0).collect();
        crate::wav::write_f32(&dir.join("aa_serra.wav"), 48_000, &[&saw]).unwrap();
        let sp = user_table(&dir.join("aa_serra.wav")).unwrap();
        // serra: harmônico h com amplitude ~1/h
        let mag = |h: usize| (sp[0][h - 1].0.powi(2) + sp[0][h - 1].1.powi(2)).sqrt();
        assert!((mag(1) / mag(2) - 2.0).abs() < 0.1, "{}", mag(1) / mag(2));
        assert!((mag(1) / mag(5) - 5.0).abs() < 0.3, "{}", mag(1) / mag(5));
        assert!(user_wavetable_names().iter().any(|n| n == "aa_serra"));
    }
}

#[cfg(test)]
mod timing {
    #[test]
    #[ignore]
    fn build_time() {
        let t = std::time::Instant::now();
        super::Wavetables::get();
        eprintln!("tabelas: {:?}", t.elapsed());
        let t = std::time::Instant::now();
        super::GrainSources::get();
        eprintln!("granular: {:?}", t.elapsed());
    }
}

#[cfg(test)]
mod testes_wavetable {
    use super::*;

    /// Um glide lento de uma oitava e meia, medindo a cada 50 ms o "brilho" (energia da diferença
    /// entre amostras sobre a energia do som, dividido pela frequência ao quadrado): com a troca de
    /// mip seca, ele dava um degrau quando o mip trocava; com a troca gradual, anda liso.
    fn maior_degrau_t(fade: bool, t: usize, pos: f32) -> f32 {
        let w = Wavetables::get();
        let sr = 48_000.0f32;
        let n = 480_000usize;
        let (mut ph, mut prev) = (0f32, 0f32);
        let (mut d2, mut e2) = (0f64, 0f64);
        let mut brilho = Vec::new();
        for k in 0..n {
            let f = 300.0 * 2f32.powf(1.5 * k as f32 / n as f32);
            let dt = f / sr;
            let y = if fade { w.sample(t, pos, ph, dt, false) } else { w.sample_sem_fade(t, pos, ph, dt) };
            ph = (ph + dt).fract();
            d2 += f64::from((y - prev) * (y - prev));
            e2 += f64::from(y * y);
            prev = y;
            if k % 2400 == 2399 {
                brilho.push(d2 / e2 / f64::from(f * f));
                d2 = 0.0;
                e2 = 0.0;
            }
        }
        // degrau = quanto o brilho muda de uma janela para a seguinte, além da tendência (média
        // das duas vizinhas)
        brilho.windows(3).map(|p| ((p[1] / ((p[0] * p[2]).sqrt())).ln().abs()) as f32).fold(0f32, f32::max)
    }

    /// `cargo test --release --lib varredura -- --ignored --nocapture`: o salto em cada tabela
    #[test]
    #[ignore]
    fn varredura() {
        for t in (0..64).step_by(4) { for pos in [0.0, 0.5, 1.0] {
            println!("t{t} p{pos}: seco {:.2}% gradual {:.2}%", 100.0 * maior_degrau_t(false, t, pos), 100.0 * maior_degrau_t(true, t, pos));
        }}
    }

    #[test]
    fn glide_nao_da_degrau_de_brilho() {
        // tabelas em que a troca seca dava os maiores saltos (medido em 21/12/2026: 22%, 271%, 56%)
        for (t, pos) in [(0, 0.0), (44, 1.0), (56, 0.0)] {
            let (seco, gradual) = (maior_degrau_t(false, t, pos), maior_degrau_t(true, t, pos));
            assert!(gradual < 0.3 * seco, "tabela {t}: troca seca {:.1}%, gradual {:.1}%", 100.0 * seco, 100.0 * gradual);
        }
    }
}

#[cfg(test)]
mod testes_fm4 {
    use super::*;
    const SR: f32 = 48_000.0;

    fn tocar(fm4: Fm4Op, table: usize, ctrl: f32, n: usize) -> Vec<f32> {
        let mut v = ExtVoice::default();
        v.start(Engine::Fm4, 0, 220.0, 1.0, SR, 1);
        v.fm4 = fm4;
        (0..n).map(|_| v.tick(Engine::Fm4, 0, table, 220.0, ctrl, 1.0, SR)).collect()
    }

    /// Moduladores com nível 0 = sem modulação: o mesmo som, bit a bit, do OSC CTRL em 0.
    #[test]
    fn nivel_zero_nos_moduladores_tira_a_modulacao() {
        let mut f = Fm4Op::default();
        f.level = [1.0, 0.0, 0.0, 0.0];
        assert_eq!(tocar(f, 0, 0.6, 4800), tocar(Fm4Op::default(), 0, 0.0, 4800));
    }

    /// Razão própria: no algoritmo 8 (os 4 saem, sem modulação), só o OP1 com razão 2 = uma oitava acima.
    #[test]
    fn razao_propria_muda_a_frequencia() {
        let mut f = Fm4Op::default();
        f.level = [1.0, 0.0, 0.0, 0.0];
        f.ratio[0] = 2.0;
        let y = tocar(f, 7, 0.0, 48_000);
        let subidas = y.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        assert!((438..=442).contains(&subidas), "{subidas} ciclos em 1 s");
    }

    /// Envelope próprio: decaimento de 0,1 s até 0 apaga o operador em menos de 1 s.
    #[test]
    fn envelope_proprio_decai() {
        let mut f = Fm4Op::default();
        f.decay = [0.1; 4];
        let y = tocar(f, 7, 0.0, 48_000);
        let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
        assert!(rms(&y[..2400]) > 0.3);
        assert!(rms(&y[43_200..]) < 1e-3 * rms(&y[..2400]));
        // e o ataque sobe devagar
        let mut g = Fm4Op::default();
        g.attack = [0.5; 4];
        let z = tocar(g, 7, 0.0, 48_000);
        assert!(rms(&z[..2400]) < 0.2 * rms(&z[36_000..38_400]));
    }
}

#[cfg(test)]
mod testes_phase_dist {
    use super::*;

    /// Com o DCW no máximo, numa nota aguda, nenhuma forma pode virar um degrau de uma amostra para
    /// a outra (antes, o pulso ia de -1 a 1 em menos de uma amostra e serrilhava quase tudo).
    #[test]
    fn dcw_maximo_nao_vira_degrau() {
        let sr = 48_000.0;
        // (a ressonante, forma 4, tem de propósito um seno rápido: o limite dela é a ressonância
        // abaixo de 0,4 da taxa, conferido pelo kv-aliasing)
        for sub in 0..4u8 {
            let mut v = ExtVoice::default();
            v.start(Engine::PhaseDist, sub, 2000.0, 1.0, sr, 1);
            let y: Vec<f32> = (0..4800).map(|_| v.tick(Engine::PhaseDist, sub, 0, 2000.0, 1.0, 1.0, sr)).collect();
            let salto = y.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0f32, f32::max);
            let pico = y.iter().fold(0f32, |m, x| m.max(x.abs()));
            assert!(salto < 0.75 * 2.0 * pico, "forma {sub}: salto {salto:.2} de uma amostra para a outra (pico {pico:.2})");
        }
    }
}

#[cfg(test)]
mod testes_blep4 {
    use super::*;

    /// O polyBLEP de 4 pontos é contínuo nas emendas (x = -2, -1, 0, 1, 2) e vale ±1 na borda.
    #[test]
    fn blep4_e_continuo() {
        let dt = 0.01;
        for &t in &[0.0f32, 1.0 * dt, 2.0 * dt, 1.0 - dt, 1.0 - 2.0 * dt] {
            let (a, b) = (blep4(t - 1e-6, dt), blep4(t + 1e-6, dt));
            let (a, b) = if t == 0.0 { (blep4(1.0 - 1e-6, dt), b) } else { (a, b) };
            if t == 0.0 {
                assert!((a - 1.0).abs() < 1e-3 && (b + 1.0).abs() < 1e-3, "borda: {a} {b}");
            } else {
                assert!((a - b).abs() < 1e-3, "emenda em {t}: {a} {b}");
            }
        }
    }

    /// A FLAUTA toca a nota (antes, sem o REALISMO, oscilava perto de 24 kHz), fraca ou forte, e o METAL afina até o Dó 7.
    #[test]
    fn flauta_e_metal_tocam_afinados() {
        const SR: f32 = 48_000.0;
        for (sub, k, vel) in [2u8, 3].into_iter().flat_map(|s| [60, 67, 72, 79, 84, 91].into_iter().flat_map(move |k| [0.25f32, 0.8].map(|v| (s, k, v)))) {
            let f = 440.0 * 2f32.powf((k as f32 - 69.0) / 12.0);
            let mut v = ExtVoice::default();
            v.start(Engine::Physical, sub, f, vel, SR, 77);
            v.set_held(true);
            let x: Vec<f32> = (0..60_000).map(|_| v.tick(Engine::Physical, sub, 0, f, 0.4, 1.0, SR)).skip(24_000).collect();
            let mag = |h: f32| {
                let (mut a, mut b) = (0f64, 0f64);
                for (i, y) in x.iter().enumerate() {
                    let p = std::f64::consts::TAU * h as f64 * i as f64 / SR as f64;
                    let w = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / x.len() as f64).cos();
                    a += *y as f64 * w * p.sin();
                    b += *y as f64 * w * p.cos();
                }
                (a * a + b * b).sqrt()
            };
            let melhor = (-60..=60).map(|c| c as f32 * 5.0).max_by(|a, b| mag(f * 2f32.powf(a / 1200.0)).total_cmp(&mag(f * 2f32.powf(b / 1200.0)))).unwrap();
            assert!(x.iter().map(|y| y * y).sum::<f32>() / x.len() as f32 > 0.01, "onda {sub}, nota {k}, força {vel}: quase muda");
            assert!(melhor.abs() <= 15.0, "onda {sub}, nota {k}, força {vel}: {melhor} cents");
        }
    }
}

#[cfg(test)]
mod testes_vco_sub {
    use super::*;
    const SR: f32 = 48_000.0;

    fn mag(x: &[f32], f: f32) -> f32 {
        let (mut a, mut b) = (0f32, 0f32);
        for (i, v) in x.iter().enumerate() {
            let p = TAU * f * i as f32 / SR;
            a += v * p.sin();
            b += v * p.cos();
        }
        (a * a + b * b).sqrt() * 2.0 / x.len() as f32
    }

    #[test]
    fn vco_sub_divide_o_nucleo_e_mistura() {
        // a serra sozinha (padrão) é a mesma em qualquer forma; com o sub, a onda repete a cada 2
        // ou 4 voltas do núcleo (o sub não escorrega da serra) e tem a fundamental 1 ou 2 oitavas abaixo
        let f = 187.5; // 256 amostras por volta a 48 kHz: as voltas caem na amostra exata
        let toca = |sub: u8, m: VcoMix, ctrl: f32| {
            let mut v = ExtVoice::default();
            v.start(Engine::VcoSub, sub, f, 0.9, SR, 5);
            v.vco = m;
            (0..48_000).map(|_| v.tick(Engine::VcoSub, sub, 0, f, ctrl, 0.7, SR)).collect::<Vec<f32>>()
        };
        let so_serra = toca(0, VcoMix::default(), 0.0);
        assert_eq!(so_serra, toca(3, VcoMix::default(), 0.0));
        for (sub, n) in [(0u8, 2usize), (1, 4), (2, 4), (3, 4), (4, 4)] {
            let x = toca(sub, VcoMix { saw: 1.0, pulse: 0.0, sub: 1.0 }, 0.0);
            assert!(x.iter().all(|s| s.is_finite() && s.abs() < 1.5), "sub {sub}");
            let p = 256 * n;
            let dif = (4800..4800 + p).map(|k| (x[k] - x[k + p]).abs()).fold(0f32, f32::max);
            assert!(dif < 1e-3, "sub {sub}: repete a cada {n} voltas ({dif})");
            let baixo = f / n as f32;
            let seg = &x[4800..];
            assert!(mag(seg, baixo) > 0.05, "sub {sub}: {} Hz", baixo);
        }
        // pulso: o OSC CTRL estreita (menos fundamental, a onda fica mais tempo embaixo)
        let largo = toca(0, VcoMix { saw: 0.0, pulse: 1.0, sub: 0.0 }, 0.0);
        let estreito = toca(0, VcoMix { saw: 0.0, pulse: 1.0, sub: 0.0 }, 1.0);
        let media = |x: &[f32]| x[4800..].iter().sum::<f32>() / (x.len() - 4800) as f32;
        assert!(media(&largo).abs() < 0.02 && media(&estreito) < -0.4, "{} {}", media(&largo), media(&estreito));
        // os três no máximo não passam do dobro de um só
        let tudo = toca(1, VcoMix { saw: 1.0, pulse: 1.0, sub: 1.0 }, 0.3);
        let pk = |x: &[f32]| x.iter().fold(0f32, |a, s| a.max(s.abs()));
        assert!(pk(&tudo) < 2.0 * pk(&so_serra), "{} {}", pk(&tudo), pk(&so_serra));
    }

    /// Volume (dB) dos primeiros 0,4 s de cada uma de 24 batidas na mesma tecla.
    fn batidas(eng: Engine, table: usize, f: f32) -> Vec<f32> {
        (0..24u32)
            .map(|i| {
                let mut v = ExtVoice::default();
                v.start(eng, 0, f, 0.8, SR, 0x1234_5677 ^ i.wrapping_mul(0x9E37_79B9));
                let e: f32 = (0..19_200).map(|_| v.tick(eng, 0, table, f, 0.3, 0.7, SR).powi(2)).sum();
                10.0 * (e / 19_200.0 + 1e-12).log10()
            })
            .collect()
    }

    #[test]
    fn a_mesma_tecla_sai_com_o_mesmo_volume() {
        for f in [65.4f32, 130.8, 261.6, 523.3, 1046.5, 2093.0] {
            for (eng, tabelas, teto) in [(Engine::Physical, 1, 3.0f32), (Engine::Coupled, 8, 3.0)] {
                for t in 0..tabelas {
                    let b = batidas(eng, t, f);
                    let (lo, hi) = b.iter().fold((f32::MAX, f32::MIN), |a, &x| (a.0.min(x), a.1.max(x)));
                    println!("{eng:?} tabela {t} {f} Hz: {lo:.1} a {hi:.1} dB");
                    assert!(hi - lo < teto, "{eng:?} tabela {t} {f} Hz: de {lo:.1} a {hi:.1} dB");
                }
            }
        }
    }
}
