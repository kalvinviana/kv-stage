//! Leitor de arquivos WAV (PCM 8/16/24/32 bits, ponto flutuante 32/64, WAVE_FORMAT_EXTENSIBLE),
//! com os pontos de loop do bloco `smpl`, e de FLAC. Usado pelos IRs do reverb e pelos pianos SFZ.

use std::path::Path;

#[derive(Clone)]
pub struct Wav {
    pub sample_rate: u32,
    /// um vetor por canal, valores em -1..1
    pub channels: Vec<Vec<f32>>,
    /// (início, fim) inclusive em amostras, do bloco `smpl`
    pub looping: Option<(usize, usize)>,
}

impl Wav {
    pub fn frames(&self) -> usize {
        self.channels.first().map_or(0, |c| c.len())
    }
}

fn u16le(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn u32le(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

pub fn read(path: &Path) -> Result<Wav, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&bytes).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn parse(b: &[u8]) -> Result<Wav, String> {
    if b.starts_with(b"fLaC") {
        return parse_flac(b);
    }
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return Err("não é um arquivo WAV".into());
    }
    let mut fmt: Option<(u16, u16, u32, u16)> = None; // formato, canais, taxa, bits
    let mut data: Option<&[u8]> = None;
    let mut looping = None;
    let mut i = 12;
    while i + 8 <= b.len() {
        let id = &b[i..i + 4];
        let size = u32le(b, i + 4) as usize;
        let start = i + 8;
        let end = (start + size).min(b.len());
        let body = &b[start..end];
        match id {
            b"fmt " if body.len() >= 16 => {
                let mut tag = u16le(body, 0);
                if tag == 0xFFFE && body.len() >= 26 {
                    tag = u16le(body, 24);
                }
                fmt = Some((tag, u16le(body, 2), u32le(body, 4), u16le(body, 14)));
            }
            b"data" => data = Some(body),
            b"smpl" if body.len() >= 36 => {
                let n = u32le(body, 28) as usize;
                if n > 0 && body.len() >= 36 + 24 {
                    let a = u32le(body, 36 + 8) as usize;
                    let e = u32le(body, 36 + 12) as usize;
                    if e > a {
                        looping = Some((a, e));
                    }
                }
            }
            _ => {}
        }
        i = start + size + (size & 1);
    }
    let (tag, nch, sr, bits) = fmt.ok_or("WAV sem bloco fmt")?;
    let data = data.ok_or("WAV sem dados")?;
    taxa_valida(sr)?;
    let nch = nch.max(1) as usize;
    let bps = (bits as usize).div_ceil(8);
    if bps == 0 {
        return Err("WAV com 0 bits".into());
    }
    let frames = data.len() / (bps * nch);
    let mut channels = vec![Vec::with_capacity(frames); nch];
    for f in 0..frames {
        for (c, ch) in channels.iter_mut().enumerate() {
            let o = (f * nch + c) * bps;
            let s = &data[o..o + bps];
            let v = match (tag, bps) {
                (1, 1) => (f32::from(s[0]) - 128.0) / 128.0,
                (1, 2) => f32::from(i16::from_le_bytes([s[0], s[1]])) / 32768.0,
                (1, 3) => (i32::from_le_bytes([0, s[0], s[1], s[2]]) >> 8) as f32 / 8_388_608.0,
                (1, 4) => i32::from_le_bytes([s[0], s[1], s[2], s[3]]) as f32 / 2_147_483_648.0,
                (3, 4) => f32::from_le_bytes([s[0], s[1], s[2], s[3]]),
                (3, 8) => f64::from_le_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]) as f32,
                _ => return Err(format!("formato WAV não suportado ({tag}, {bits} bits)")),
            };
            ch.push(if v.is_finite() { v } else { 0.0 });
        }
    }
    Ok(Wav { sample_rate: sr, channels, looping })
}

/// Taxa de amostragem que um arquivo de áudio de verdade pode ter. Fora disso o cabeçalho está
/// estragado, e reamostrar a partir dele pediria memória e tempo sem fim.
fn taxa_valida(sr: u32) -> Result<(), String> {
    if (1000..=768_000).contains(&sr) {
        Ok(())
    } else {
        Err(format!("taxa de amostragem inválida ({sr} Hz)"))
    }
}

/// Grava um WAV de 32 bits em ponto flutuante (para testes e ferramentas).
pub fn write_f32(path: &Path, sr: u32, channels: &[&[f32]]) -> std::io::Result<()> {
    let nch = channels.len() as u16;
    let frames = channels.first().map_or(0, |c| c.len());
    let data_len = frames * channels.len() * 4;
    let mut b = Vec::with_capacity(44 + data_len);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&((36 + data_len) as u32).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&3u16.to_le_bytes());
    b.extend_from_slice(&nch.to_le_bytes());
    b.extend_from_slice(&sr.to_le_bytes());
    b.extend_from_slice(&(sr * 4 * u32::from(nch)).to_le_bytes());
    b.extend_from_slice(&(4 * nch).to_le_bytes());
    b.extend_from_slice(&32u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data_len as u32).to_le_bytes());
    for f in 0..frames {
        for c in channels {
            b.extend_from_slice(&c[f].to_le_bytes());
        }
    }
    std::fs::write(path, b)
}

/// Grava um WAV PCM de 16 ou 24 bits (para testes).
pub fn write_pcm(path: &Path, sr: u32, bits: u16, channels: &[&[f32]], looping: Option<(u32, u32)>) -> std::io::Result<()> {
    let nch = channels.len() as u16;
    let frames = channels.first().map_or(0, |c| c.len());
    let bps = usize::from(bits / 8);
    let data_len = frames * channels.len() * bps;
    let mut b = Vec::new();
    b.extend_from_slice(b"RIFF\0\0\0\0WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&nch.to_le_bytes());
    b.extend_from_slice(&sr.to_le_bytes());
    b.extend_from_slice(&(sr * bps as u32 * u32::from(nch)).to_le_bytes());
    b.extend_from_slice(&(bps as u16 * nch).to_le_bytes());
    b.extend_from_slice(&bits.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&(data_len as u32).to_le_bytes());
    for f in 0..frames {
        for c in channels {
            let v = c[f].clamp(-1.0, 1.0);
            if bits == 16 {
                b.extend_from_slice(&((v * 32767.0).round() as i16).to_le_bytes());
            } else {
                let x = (v * 8_388_607.0).round() as i32;
                b.extend_from_slice(&x.to_le_bytes()[..3]);
            }
        }
    }
    if let Some((a, e)) = looping {
        b.extend_from_slice(b"smpl");
        b.extend_from_slice(&60u32.to_le_bytes());
        let mut s = vec![0u8; 60];
        s[28..32].copy_from_slice(&1u32.to_le_bytes());
        s[44..48].copy_from_slice(&a.to_le_bytes());
        s[48..52].copy_from_slice(&e.to_le_bytes());
        b.extend_from_slice(&s);
    }
    let riff = (b.len() - 8) as u32;
    b[4..8].copy_from_slice(&riff.to_le_bytes());
    std::fs::write(path, b)
}

/// Reamostra um sinal com sinc janelado (para IRs: qualidade alta, fora do áudio).
pub fn resample(x: &[f32], from: u32, to: u32) -> Vec<f32> {
    resample_ate(x, from, to, usize::MAX)
}

/// Como `resample`, mas calcula só as primeiras `max` amostras da saída (as mesmas, bit a bit).
/// Para IRs que vão ser cortados depois: um arquivo longo não gasta tempo com o que é jogado fora.
pub fn resample_ate(x: &[f32], from: u32, to: u32, max: usize) -> Vec<f32> {
    if from == to || x.is_empty() || from == 0 || to == 0 {
        return x[..x.len().min(max)].to_vec();
    }
    let ratio = f64::from(to) / f64::from(from);
    let n = (((x.len() as f64) * ratio).ceil() as usize).min(max);
    let cutoff = ratio.min(1.0) * 0.94;
    let half = 24i64;
    let scale = (half as f64 / cutoff).ceil() as i64;
    let mut out = Vec::with_capacity(n);
    for j in 0..n {
        let t = j as f64 / ratio;
        let c = t.floor() as i64;
        let mut acc = 0.0f64;
        for k in (c - scale)..=(c + scale) {
            if k < 0 || k as usize >= x.len() {
                continue;
            }
            let d = (t - k as f64) * cutoff;
            if d.abs() >= half as f64 {
                continue;
            }
            let sinc = if d.abs() < 1e-9 { 1.0 } else { (std::f64::consts::PI * d).sin() / (std::f64::consts::PI * d) };
            let w = 0.5 + 0.5 * (std::f64::consts::PI * d / half as f64).cos();
            acc += f64::from(x[k as usize]) * sinc * w * cutoff;
        }
        out.push(acc as f32);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_16_24_float_and_loop() {
        let dir = std::env::temp_dir();
        let l: Vec<f32> = (0..1000).map(|i| (i as f32 * 0.05).sin() * 0.5).collect();
        let r: Vec<f32> = l.iter().map(|v| -v).collect();
        for bits in [16u16, 24] {
            let p = dir.join(format!("kv_wav_{bits}.wav"));
            write_pcm(&p, 44100, bits, &[&l, &r], Some((100, 900))).unwrap();
            let w = read(&p).unwrap();
            assert_eq!(w.sample_rate, 44100);
            assert_eq!(w.channels.len(), 2);
            assert_eq!(w.frames(), 1000);
            assert_eq!(w.looping, Some((100, 900)));
            let tol = if bits == 16 { 1e-4 } else { 1e-6 };
            assert!(w.channels[0].iter().zip(&l).all(|(a, b)| (a - b).abs() < tol));
            assert!(w.channels[1].iter().zip(&r).all(|(a, b)| (a - b).abs() < tol));
        }
        let p = dir.join("kv_wav_f.wav");
        write_f32(&p, 48000, &[&l]).unwrap();
        let w = read(&p).unwrap();
        assert_eq!(w.channels[0], l);
    }

    #[test]
    fn resample_keeps_pitch_and_level() {
        let f = 1000.0;
        let x: Vec<f32> = (0..44100).map(|i| (std::f32::consts::TAU * f * i as f32 / 44100.0).sin()).collect();
        let y = resample(&x, 44100, 48000);
        assert!((y.len() as i64 - 48000).abs() <= 1);
        // passagens por zero subindo no meio do sinal
        let mid = &y[4800..43200];
        let crossings = mid.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count();
        let est = crossings as f32 / (mid.len() as f32 / 48000.0);
        assert!((est - f).abs() < 3.0, "{est}");
        let peak = mid.iter().fold(0f32, |a, v| a.max(v.abs()));
        assert!((peak - 1.0).abs() < 0.02, "{peak}");
    }
}

/// FLAC (sem loop): bibliotecas SFZ distribuídas em .flac.
pub fn parse_flac(b: &[u8]) -> Result<Wav, String> {
    let mut r = claxon::FlacReader::new(std::io::Cursor::new(b)).map_err(|e| format!("FLAC: {e}"))?;
    let info = r.streaminfo();
    taxa_valida(info.sample_rate)?;
    let ch = (info.channels as usize).max(1);
    let scale = 1.0 / (1u64 << (info.bits_per_sample.clamp(1, 32) - 1)) as f32;
    // o cabeçalho pode prometer mais amostras do que o arquivo tem: reservar só o que cabe nele
    // (o FLAC comprime, então a reserva é só um começo e o vetor cresce se precisar)
    let cabe = (b.len() as u64).saturating_mul(2) / ch as u64;
    let mut channels = vec![Vec::with_capacity(info.samples.unwrap_or(0).min(cabe) as usize); ch];
    for (i, s) in r.samples().enumerate() {
        let s = s.map_err(|e| format!("FLAC: {e}"))?;
        channels[i % ch].push(s as f32 * scale);
    }
    Ok(Wav { sample_rate: info.sample_rate, channels, looping: None })
}
