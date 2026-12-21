//! Leitor próprio do KV para os arquivos da Nord (nada do ND):
//!
//! - `.npno` (pianos): cabeçalho CBIN, nomes, mapa de teclas, afinação fina por tecla, tabela de
//!   "strokes" (amostras: tecla, camada de força, tipo normal/abafador levantado/soltura, loop e
//!   decaimento no loop) e o áudio em páginas comprimidas (preditor polinomial fixo de ordem
//!   0..4 + resíduos de N bits, páginas de 1022 bytes por canal com 64 quadros de sobreposição).
//! - `.nsmp4`/`.nsmp3` (Nord Sample Library): blocos marcados (`\0hdr`, `\0map`, `\0stk`...), zonas
//!   de tecla/força e o áudio em quadros (mesmo preditor, palavras de 32 bits).
//!
//! Também diz o que achou num arquivo que não sabe abrir (`describe`), para estudar formatos
//! novos (ex.: os pianos da geração 5.x).

use std::fmt::Write as _;

pub const NPNO_RATE: u32 = 35_000;
pub const KIND_NORMAL: u8 = 0;
pub const KIND_DAMPER: u8 = 1;
pub const KIND_RELEASE: u8 = 2;

const CNSP_BASE: usize = 0x2C;
const KEY_COUNTS: usize = 0x064E;
const STROKES_AT: usize = 0x0756;
const STROKE_SIZE: usize = 0x76;
const PAGE: usize = 1022;
const OVERLAP: usize = 64;

#[inline]
fn be16(b: &[u8], i: usize) -> u16 {
    u16::from_be_bytes([b[i], b[i + 1]])
}
#[inline]
fn be32(b: &[u8], i: usize) -> u32 {
    u32::from_be_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}
fn text(b: &[u8]) -> String {
    let end = b.iter().position(|&c| c == 0).unwrap_or(b.len());
    String::from_utf8_lossy(&b[..end]).trim().to_string()
}

/// Preditor polinomial fixo (diferenças de ordem 0..4), histórico do mais antigo ao mais novo.
#[inline]
fn predict(order: u8, h: &[i64; 4]) -> i64 {
    match order {
        1 => h[3],
        2 => 2 * h[3] - h[2],
        3 => 3 * (h[3] - h[2]) + h[1],
        4 => 4 * (h[3] + h[1]) - 6 * h[2] - h[0],
        _ => 0,
    }
}

#[derive(Debug, Clone)]
pub struct Stroke {
    pub offset: usize,
    pub pages: usize,
    pub root: u8,
    pub kind: u8,
    /// atenuação da camada (0 = a mais forte)
    pub att: u8,
    pub frames: usize,
    pub init: [[i16; 4]; 2],
    pub loop_start: Option<u32>,
    pub loop_end: Option<u32>,
    pub loop_decay: i16,
}

#[derive(Debug, Clone)]
pub struct Npno {
    pub name: String,
    pub long_name: String,
    pub version: u32,
    pub channels: usize,
    pub key_map: [u8; 128],
    pub cents: [i8; 128],
    pub strokes: Vec<Stroke>,
}

impl Npno {
    pub fn parse(b: &[u8]) -> Result<Self, String> {
        if b.len() < STROKES_AT {
            return Err("arquivo .npno curto demais".into());
        }
        if &b[0..4] != b"CBIN" {
            return Err("não é um arquivo da Nord (falta CBIN)".into());
        }
        let version = u32::from_le_bytes([b[4], b[5], b[6], b[7]]);
        if &b[8..12] != b"npno" {
            return Err(format!("não é um piano (.npno): tipo '{}'", String::from_utf8_lossy(&b[8..12])));
        }
        // 6.x: bloco CNSP em 0x2C; 5.x: o mesmo conteúdo, com o cabeçalho 20 bytes menor (0x18)
        let base = if &b[0x2C..0x30] == b"CNSP" {
            0x2C
        } else if &b[0x18..0x1C] == b"CNSP" {
            0x18
        } else {
            return Err(format!("formato de piano ainda não conhecido (versão {version}, sem CNSP)"));
        };
        let o = |x: usize| x + base - CNSP_BASE;
        if b.len() < o(STROKES_AT) {
            return Err("arquivo .npno curto demais".into());
        }
        let mut key_map = [0u8; 128];
        key_map.copy_from_slice(&b[o(0xB8)..o(0x138)]);
        let mut cents = [0i8; 128];
        for (i, c) in b[o(0x1B8)..o(0x238)].iter().enumerate() {
            cents[i] = *c as i8;
        }
        let channels = match be16(b, o(0x064A)) {
            2 => 2,
            _ => 1,
        };
        let count = be16(b, o(0x064C)) as usize;
        // as amostras vêm em ordem de tecla: a tabela diz quantas há para cada tecla
        let mut root_of = Vec::with_capacity(count);
        for key in 0..128 {
            for _ in 0..be16(b, o(KEY_COUNTS) + key * 2) {
                root_of.push(key as u8);
            }
        }
        let mut strokes = Vec::with_capacity(count);
        for k in 0..count {
            let r = o(STROKES_AT) + k * STROKE_SIZE;
            if r + STROKE_SIZE > b.len() {
                break;
            }
            let rec = &b[r..r + STROKE_SIZE];
            let offset = base + be32(rec, 8) as usize;
            let flags = be16(rec, 12);
            let frames = be32(rec, 14) as usize;
            let pages = be16(rec, 18) as usize;
            let mut init = [[0i16; 4]; 2];
            for i in 0..4 {
                init[0][i] = be16(rec, 0x14 + 2 * i) as i16;
                init[1][i] = be16(rec, 0x1C + 2 * i) as i16;
            }
            let ls = be32(rec, 0x24);
            let ll = be32(rec, 0x28);
            let looped = ll > 0 && (ls as u64 + ll as u64) <= frames as u64;
            if pages == 0 || offset >= b.len() {
                continue;
            }
            strokes.push(Stroke {
                offset,
                pages,
                root: root_of.get(k).copied().unwrap_or(60),
                kind: (flags >> 8) as u8,
                att: (flags & 0xFF) as u8,
                frames,
                init,
                loop_start: looped.then_some(ls),
                loop_end: looped.then_some(ls + ll),
                loop_decay: if looped { be16(rec, 0x38) as i16 } else { 0 },
            });
        }
        if strokes.is_empty() {
            return Err("o piano não tem amostras".into());
        }
        Ok(Self {
            name: text(&b[o(0x48)..o(0x68)]),
            long_name: text(&b[o(0x68)..o(0x88)]),
            version,
            channels,
            key_map,
            cents,
            strokes,
        })
    }

    pub fn root_for(&self, note: u8) -> Option<u8> {
        let r = self.key_map[note as usize & 127];
        (r != 0xFF).then_some(r)
    }

    /// Decodifica uma amostra: (esquerdo, direito se estéreo), escala 8192 = 1.0.
    pub fn decode(&self, s: &Stroke, b: &[u8]) -> Result<(Vec<f32>, Option<Vec<f32>>), String> {
        let ch = self.channels;
        let page_bytes = PAGE * ch;
        let end = s.offset + s.pages * page_bytes;
        if end > b.len() {
            return Err("amostra cortada no fim do arquivo".into());
        }
        let mut hist = [s.init[0].map(i64::from), s.init[1].map(i64::from)];
        // o número de quadros vem do arquivo: num arquivo estragado ele pode pedir GB de memória
        // e fechar o programa; reserva no máximo o que as páginas conseguem ter (1 bit por amostra)
        let cap = s.frames.min(s.pages * (PAGE - 2) * 8);
        let mut out: [Vec<i64>; 2] = [Vec::with_capacity(cap), Vec::with_capacity(if ch == 2 { cap } else { 0 })];
        let mut page_out: [Vec<i64>; 2] = [Vec::new(), Vec::new()];
        for p in 0..s.pages {
            let page = &b[s.offset + p * page_bytes..s.offset + (p + 1) * page_bytes];
            let order = page[1] >> 5;
            let nbits = u32::from(page[1] & 0x0F);
            if order > 4 || nbits == 0 {
                return Err(format!("página inválida ({:#04x})", page[1]));
            }
            let data = &page[2..];
            let n = data.len() * 8 / ch / nbits as usize;
            // bits em palavras de 16 bits big-endian, lidos do menos significativo
            let mut acc = 0u64;
            let mut have = 0u32;
            let mut wi = 0usize;
            let shift = 64 - nbits;
            page_out[0].clear();
            page_out[1].clear();
            for _ in 0..n {
                for c in 0..ch {
                    while have < nbits {
                        if wi + 1 >= data.len() {
                            return Err("página terminou antes da hora".into());
                        }
                        acc |= u64::from(be16(data, wi)) << have;
                        have += 16;
                        wi += 2;
                    }
                    let raw = acc & ((1u64 << nbits) - 1);
                    acc >>= nbits;
                    have -= nbits;
                    let res = ((raw << shift) as i64) >> shift;
                    let y = predict(order, &hist[c]) + res;
                    hist[c] = [hist[c][1], hist[c][2], hist[c][3], y];
                    page_out[c].push(y);
                }
            }
            let skip = if p == 0 { 0 } else { OVERLAP.min(n) };
            for c in 0..ch {
                out[c].extend_from_slice(&page_out[c][skip..]);
            }
            // a página seguinte recomeça das 4 amostras antes da sobreposição
            if p + 1 < s.pages && n >= OVERLAP + 4 {
                let t = n - OVERLAP;
                for c in 0..ch {
                    let v = &page_out[c];
                    hist[c] = [v[t - 4], v[t - 3], v[t - 2], v[t - 1]];
                }
            }
        }
        let to_f = |v: &mut Vec<i64>| -> Vec<f32> {
            if s.frames > 0 {
                v.truncate(s.frames);
            }
            v.iter().map(|&x| x as f32 / 8192.0).collect()
        };
        let l = to_f(&mut out[0]);
        let r = (ch == 2).then(|| to_f(&mut out[1]));
        Ok((l, r))
    }
}

// ---------------------------------------------------------------- .nsmp4

#[derive(Debug, Clone)]
pub struct Zone {
    pub root: u8,
    pub lo: u8,
    pub hi: u8,
    pub vel_lo: u8,
    pub vel_hi: u8,
    pub stroke_id: u32,
}

#[derive(Debug, Clone)]
pub struct NsmpStroke {
    pub id: u32,
    pub root: u8,
    pub rate: u32,
    pub gain_db: f32,
    pub left: Vec<f32>,
    pub right: Option<Vec<f32>>,
    pub loop_start: Option<usize>,
}

#[derive(Debug, Clone)]
pub struct Nsmp {
    pub name: String,
    pub zones: Vec<Zone>,
    pub strokes: Vec<NsmpStroke>,
}

fn chunks(b: &[u8]) -> Result<Vec<([u8; 4], &[u8])>, String> {
    if b.len() < 0x3C || &b[0..4] != b"CBIN" || &b[0x2C..0x30] != b"NSMP" {
        return Err("não é um arquivo de samples da Nord (.nsmp)".into());
    }
    let mut out = Vec::new();
    let mut p = 0x3C;
    while p + 12 <= b.len() {
        let tag = [b[p], b[p + 1], b[p + 2], b[p + 3]];
        let len = be32(b, p + 8) as usize;
        let end = (p + 12).checked_add(len).filter(|&e| e <= b.len()).ok_or("bloco cortado")?;
        out.push((tag, &b[p + 12..end]));
        p = end;
    }
    Ok(out)
}

fn decode_words(w: &[u8], stride: usize, words: usize, n: usize, order: u8, nbits: u32, h: &mut [i64; 4], out: &mut Vec<f32>) {
    // palavras de 32 bits big-endian, lidas do mais significativo
    let mut acc = 0u64;
    let mut have = 0u32;
    let mut i = 0usize;
    let shift = 64 - nbits;
    for _ in 0..n {
        while have < nbits && i < words {
            acc = (acc << 32) | u64::from(be32(w, i * stride));
            have += 32;
            i += 1;
        }
        have = have.saturating_sub(nbits);
        let raw = (acc >> have) & ((1u64 << nbits) - 1);
        acc &= if have > 0 { (1u64 << have) - 1 } else { 0 };
        let res = ((raw << shift) as i64) >> shift;
        let y = predict(order, h) + res;
        *h = [h[1], h[2], h[3], y];
        out.push(y as f32 / 8192.0);
    }
}

fn decode_stk(p: &[u8]) -> Result<NsmpStroke, String> {
    if p.len() < 0x44 {
        return Err("amostra .nsmp curta".into());
    }
    let ch = p[8] as usize;
    if ch != 1 && ch != 2 {
        return Err(format!("{ch} canais"));
    }
    let w1 = be32(p, 0x12);
    let w3 = be32(p, 0x24);
    let sustained = p[0x29] == 0 && p[0x2A] == 0;
    let gain_db = f32::from_be_bytes([p[0x39], p[0x3A], p[0x3B], p[0x3C]]);
    let mut i = 0x44;
    while i + 4 <= p.len() && p[i..i + 4] == [0, 0, 0, 0] {
        i += 4;
    }
    let data_start = i;
    let loop_at = (sustained && w3 > w1).then(|| (w3 - w1) as usize * 4);
    let mut left = Vec::new();
    let mut right = (ch == 2).then(Vec::new);
    let (mut hl, mut hr) = ([0i64; 4], [0i64; 4]);
    let mut loop_start = None;
    while i + 4 < p.len() {
        if loop_at == Some(i - data_start) && loop_start.is_none() {
            loop_start = Some(left.len());
        }
        let w = be32(p, i);
        i += 4;
        let n = ((w & 0x3FFF) as usize) / ch;
        let order = ((w >> 14) & 7) as u8;
        let nbits = ((w >> 19) & 0xF) + 1;
        if n == 0 || order > 4 {
            return Err(format!("quadro inválido ({w:#010x})"));
        }
        let words = (n * nbits as usize).div_ceil(32);
        let bytes = words * ch * 4;
        if i + bytes > p.len() {
            return Err("quadro cortado".into());
        }
        let stride = 4 * ch;
        decode_words(&p[i..i + bytes], stride, words, n, order, nbits, &mut hl, &mut left);
        if let Some(r) = right.as_mut() {
            decode_words(&p[i + 4..i + bytes], stride, words, n, order, nbits, &mut hr, r);
        }
        i += bytes;
    }
    let loop_start = loop_start.filter(|&s| s < left.len());
    Ok(NsmpStroke { id: be32(p, 0), root: p[5], rate: u32::from(be16(p, 6)), gain_db, left, right, loop_start })
}

impl Nsmp {
    pub fn parse(b: &[u8]) -> Result<Self, String> {
        let mut name = String::new();
        let mut zones = Vec::new();
        let mut strokes = Vec::new();
        for (tag, pl) in chunks(b)? {
            match &tag {
                b"\0hdr" if pl.len() >= 42 => name = text(&pl[10..42]),
                b"\0map" => {
                    let mut q = 0x524;
                    while q + 16 <= pl.len() {
                        let r = &pl[q..q + 16];
                        let id = be32(r, 10);
                        if id > 0 {
                            zones.push(Zone { root: r[2], lo: r[4], hi: r[3], vel_lo: r[15], vel_hi: r[1], stroke_id: id });
                        }
                        q += 16;
                    }
                }
                b"\0stk" => strokes.push(decode_stk(pl)?),
                _ => {}
            }
        }
        if strokes.is_empty() {
            return Err("arquivo sem amostras".into());
        }
        Ok(Self { name, zones, strokes })
    }
}

/// Descreve o que há num arquivo da Nord (para estudar formatos que ainda não abrimos).
pub fn describe(b: &[u8]) -> String {
    let mut s = String::new();
    let _ = writeln!(s, "tamanho: {} bytes", b.len());
    if b.len() < 0x40 {
        return s;
    }
    let _ = writeln!(s, "assinatura: {:?}", String::from_utf8_lossy(&b[0..4]));
    let _ = writeln!(s, "versão (LE): {}", u32::from_le_bytes([b[4], b[5], b[6], b[7]]));
    let _ = writeln!(s, "tipo: {:?}", String::from_utf8_lossy(&b[8..12]));
    let _ = writeln!(s, "0x0C..0x2C: {:02x?}", &b[0x0C..0x2C]);
    let _ = writeln!(s, "0x2C: {:?}", String::from_utf8_lossy(&b[0x2C..0x30]));
    // marcas de 4 letras no começo do arquivo
    let mut marks = Vec::new();
    for i in 0..b.len().min(0x4000).saturating_sub(4) {
        let w = &b[i..i + 4];
        if w.iter().all(|c| c.is_ascii_alphanumeric()) && w.iter().any(|c| c.is_ascii_uppercase()) {
            marks.push(format!("{i:#06x}:{}", String::from_utf8_lossy(w)));
        }
    }
    marks.dedup();
    let _ = writeln!(s, "marcas: {}", marks.iter().take(40).cloned().collect::<Vec<_>>().join(" "));
    match Npno::parse(b) {
        Ok(n) => {
            let _ = writeln!(s, "piano: {} ({}), {} canais, {} amostras", n.name, n.long_name, n.channels, n.strokes.len());
        }
        Err(e) => {
            let _ = writeln!(s, "não abre como piano conhecido: {e}");
        }
    }
    for line in b[..b.len().min(0x200)].chunks(16).enumerate() {
        let (i, c) = line;
        let _ = writeln!(s, "{:06x}  {:02x?}", i * 16, c);
    }
    s
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Monta um .npno sintético com uma amostra (codificando com o mesmo preditor).
    pub(crate) fn synth_npno(channels: usize, order: u8, nbits: u32, signal: &[Vec<i64>]) -> Vec<u8> {
        let mut b = vec![0u8; STROKES_AT + STROKE_SIZE];
        b[0..4].copy_from_slice(b"CBIN");
        b[4..8].copy_from_slice(&1u32.to_le_bytes());
        b[8..12].copy_from_slice(b"npno");
        b[0x2C..0x30].copy_from_slice(b"CNSP");
        b[0x48..0x4D].copy_from_slice(b"Teste");
        for k in 0..128 {
            b[0xB8 + k] = 60;
        }
        b[0x064A..0x064C].copy_from_slice(&(channels as u16).to_be_bytes());
        b[0x064C..0x064E].copy_from_slice(&1u16.to_be_bytes());
        b[KEY_COUNTS + 60 * 2 + 1] = 1;
        // codifica páginas (cada página recomeça 64 quadros antes)
        let per_page = (PAGE * channels - 2) * 8 / channels / nbits as usize;
        let frames = signal[0].len();
        let mut pages = Vec::new();
        let mut start = 0usize;
        let mut hist: Vec<[i64; 4]> = vec![[0; 4]; channels];
        loop {
            let mut page = vec![0u8; PAGE * channels];
            page[1] = (order << 5) | nbits as u8;
            let mut acc = 0u64;
            let mut have = 0u32;
            let mut w = 2usize;
            for f in 0..per_page {
                for c in 0..channels {
                    let x = signal[c].get(start + f).copied().unwrap_or(0);
                    let res = x - predict(order, &hist[c]);
                    hist[c] = [hist[c][1], hist[c][2], hist[c][3], x];
                    acc |= ((res as u64) & ((1 << nbits) - 1)) << have;
                    have += nbits;
                    while have >= 16 {
                        page[w..w + 2].copy_from_slice(&((acc & 0xFFFF) as u16).to_be_bytes());
                        w += 2;
                        acc >>= 16;
                        have -= 16;
                    }
                }
            }
            if have > 0 && w + 1 < page.len() {
                page[w..w + 2].copy_from_slice(&((acc & 0xFFFF) as u16).to_be_bytes());
            }
            pages.push(page);
            let next = start + per_page - OVERLAP;
            if start + per_page >= frames {
                break;
            }
            for c in 0..channels {
                let t = next;
                hist[c] = [signal[c][t - 4], signal[c][t - 3], signal[c][t - 2], signal[c][t - 1]];
            }
            start = next;
        }
        let data_rel = (b.len() - CNSP_BASE) as u32;
        let r = STROKES_AT;
        b[r + 8..r + 12].copy_from_slice(&data_rel.to_be_bytes());
        b[r + 12..r + 14].copy_from_slice(&0u16.to_be_bytes());
        b[r + 14..r + 18].copy_from_slice(&(frames as u32).to_be_bytes());
        b[r + 18..r + 20].copy_from_slice(&(pages.len() as u16).to_be_bytes());
        for p in pages {
            b.extend_from_slice(&p);
        }
        b
    }

    #[test]
    fn npno_roundtrip_mono_and_stereo() {
        for ch in [1usize, 2] {
            for order in [0u8, 2, 4] {
                let n = 2500;
                let sig: Vec<Vec<i64>> = (0..ch)
                    .map(|c| (0..n).map(|i| ((i as f64 * (0.02 + 0.01 * c as f64)).sin() * 3000.0) as i64).collect())
                    .collect();
                let bytes = synth_npno(ch, order, 15, &sig);
                let p = Npno::parse(&bytes).unwrap();
                assert_eq!(p.name, "Teste");
                assert_eq!(p.channels, ch);
                assert_eq!(p.root_for(64), Some(60));
                let (l, r) = p.decode(&p.strokes[0], &bytes).unwrap();
                assert_eq!(l.len(), n);
                for i in 0..n {
                    assert!((l[i] * 8192.0 - sig[0][i] as f32).abs() < 0.5, "ch{ch} o{order} i{i}: {} vs {} (prev {} {})", l[i] * 8192.0, sig[0][i], l[i - 1] * 8192.0, sig[0][i - 1]);
                }
                if ch == 2 {
                    let r = r.unwrap();
                    assert!((r[1234] * 8192.0 - sig[1][1234] as f32).abs() < 0.5);
                }
            }
        }
    }

    #[test]
    fn rejects_other_files() {
        assert!(Npno::parse(&[0u8; 4000]).is_err());
        let mut b = vec![0u8; 4000];
        b[0..4].copy_from_slice(b"CBIN");
        b[8..12].copy_from_slice(b"npno");
        assert!(Npno::parse(&b).unwrap_err().contains("ainda não conhecido"));
        assert!(describe(&b).contains("npno"));
    }

    #[test]
    fn real_piano_if_present() {
        let Ok(p) = std::env::var("KV_NPNO") else { return };
        let b = std::fs::read(p).unwrap();
        let n = Npno::parse(&b).unwrap();
        let (l, _) = n.decode(&n.strokes[0], &b).unwrap();
        assert!(l.iter().any(|v| v.abs() > 0.01));
    }
}
