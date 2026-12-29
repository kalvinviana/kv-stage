//! Wavetables: as de fábrica, as do usuário e as versões sem serrilhado.

use super::*;

pub const TABLES: usize = 64;
pub(super) const FRAMES: usize = 8;
pub(super) const N: usize = 1024;
/// mips de meia oitava (511, 361, 255, 181, ... harmônicos): com mips de oitava inteira a nota
/// ficava com até a metade da banda a menos (no A5, 15 harmônicos = até 13 kHz só)
pub(super) const MIPS: usize = 16;
/// Faixa da troca gradual de mip: um quarto de oitava (2^0,25).
pub(super) const MIP_FADE: f32 = 1.189_207_1;
/// Harmônicos guardados no mip `m`.
#[inline]
pub(super) fn mip_harmonics(m: usize) -> usize {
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
pub(super) fn spectrum(t: usize, x: f32, h: usize) -> f32 {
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
pub(super) const PASSO_MIP: usize = N + 1;
/// Distância entre dois quadros e entre duas tabelas.
pub(super) const PASSO_QUADRO: usize = MIPS * PASSO_MIP;
pub(super) const PASSO_TABELA: usize = FRAMES * PASSO_QUADRO;
pub struct Wavetables {
    /// [tabela][quadro][mip][PASSO_MIP]
    pub(super) data: Vec<f32>,
    pub(super) count: usize,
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

pub(super) fn user_wavetable_files() -> Vec<std::path::PathBuf> {
    let mut v: Vec<_> = std::fs::read_dir(wavetable_folder())
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav"))).collect())
        .unwrap_or_default();
    v.sort();
    v
}

/// Lê um WAV de wavetable e devolve 8 quadros (espectro de cada um).
pub(super) fn user_table(path: &std::path::Path) -> Option<[Vec<(f32, f32)>; FRAMES]> {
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
    pub(super) fn idx(t: usize, f: usize, m: usize) -> usize {
        t * PASSO_TABELA + f * PASSO_QUADRO + m * PASSO_MIP
    }

    /// Espectros (re, im por harmônico 1..N/2-1) de cada quadro: as 64 tabelas do KV e depois as
    /// tabelas do usuário (arquivos WAV na pasta de wavetables).
    pub(super) fn spectra() -> Vec<[Vec<(f32, f32)>; FRAMES]> {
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

    pub(super) fn build() -> Self {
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
    pub(super) fn sample_sem_fade(&self, t: usize, pos: f32, phase: f32, dt: f32) -> f32 {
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
