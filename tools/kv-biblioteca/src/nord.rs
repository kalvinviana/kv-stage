//! O que a biblioteca precisa saber dos arquivos da Nord, escrito pelo KV:
//! tipo do piano no cabeçalho, nome do modelo e tamanho, blocos dos .nsmp e a lista de
//! arquivos dentro dos pacotes/backups (que são arquivos ZIP).

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PianoCategory {
    Grand,
    Upright,
    Electric,
    Clav,
    Digital,
    Misc,
}

impl PianoCategory {
    const ALL: [PianoCategory; 6] = [Self::Grand, Self::Upright, Self::Electric, Self::Clav, Self::Digital, Self::Misc];

    /// Tipo gravado no cabeçalho CBIN do .npno (u16 LE no byte 12: Grand 0 .. Misc 5).
    pub fn from_npno_header(b: &[u8]) -> Option<Self> {
        if b.len() < 16 || &b[0..4] != b"CBIN" || &b[8..12] != b"npno" {
            return None;
        }
        Self::ALL.get(usize::from(u16::from_le_bytes([b[12], b[13]]))).copied()
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Grand => "Grand",
            Self::Upright => "Upright",
            Self::Electric => "Electric",
            Self::Clav => "Clav",
            Self::Digital => "Digital",
            Self::Misc => "Misc",
        }
    }
}

/// Nome do modelo e tamanho ("Royal Grand 3D#YaS6 XL" -> "Royal Grand 3D", XL).
pub struct PianoLabel {
    pub model: String,
    pub size: Option<&'static str>,
}

impl PianoLabel {
    pub fn parse(raw: &str) -> Self {
        let raw = raw.trim_end_matches(['\0', ' ']);
        let size = raw.split_whitespace().last().and_then(|t| match t {
            "Sml" => Some("S"),
            "Med" => Some("M"),
            "Lrg" => Some("L"),
            "XL" => Some("XL"),
            _ => None,
        });
        let model = match raw.split_once('#') {
            Some((m, _)) => m.to_string(),
            None => raw.to_string(),
        };
        Self { model: model.trim().to_string(), size }
    }

    pub fn row_text(&self) -> String {
        match self.size {
            Some(s) => format!("{}  {s}", self.model),
            None => self.model.clone(),
        }
    }
}

pub struct Chunk<'a> {
    pub payload: &'a [u8],
}

/// Blocos de um .nsmp (marca de 4 bytes, id, tamanho, conteúdo), a partir do byte 0x3C.
pub fn nsmp_chunks(b: &[u8]) -> Result<Vec<([u8; 4], &[u8])>, String> {
    if b.len() < 0x3C || &b[0x2C..0x30] != b"NSMP" {
        return Err("não é .nsmp".into());
    }
    let mut out = Vec::new();
    let mut p = 0x3C;
    while p + 12 <= b.len() {
        let tag = [b[p], b[p + 1], b[p + 2], b[p + 3]];
        let len = u32::from_be_bytes([b[p + 8], b[p + 9], b[p + 10], b[p + 11]]) as usize;
        let end = p + 12 + len;
        if end > b.len() {
            break; // só o começo do arquivo foi lido
        }
        out.push((tag, &b[p + 12..end]));
        p = end;
    }
    Ok(out)
}

/// Nomes dos arquivos dentro de um ZIP (pacotes e backups da Nord), pelo diretório central.
pub fn zip_entries(path: &Path) -> Result<Vec<String>, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let len = f.seek(SeekFrom::End(0)).map_err(|e| e.to_string())?;
    let tail_len = len.min(65_557 + 22);
    f.seek(SeekFrom::Start(len - tail_len)).map_err(|e| e.to_string())?;
    let mut tail = vec![0u8; tail_len as usize];
    f.read_exact(&mut tail).map_err(|e| e.to_string())?;
    let eocd = tail.windows(4).rposition(|w| w == b"PK\x05\x06").ok_or("não é um pacote ZIP")?;
    let e = &tail[eocd..];
    if e.len() < 22 {
        return Err("fim do ZIP cortado".into());
    }
    let le16 = |b: &[u8], i: usize| u16::from_le_bytes([b[i], b[i + 1]]) as usize;
    let le32 = |b: &[u8], i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]) as u64;
    let mut count = le16(e, 10);
    let mut dir_size = le32(e, 12);
    let mut dir_off = le32(e, 16);
    // ZIP64: os números de verdade estão no registro de 64 bits
    if dir_off == 0xFFFF_FFFF || count == 0xFFFF {
        if let Some(l) = tail[..eocd].windows(4).rposition(|w| w == b"PK\x06\x07") {
            let off64 = u64::from_le_bytes(tail[l + 8..l + 16].try_into().unwrap());
            f.seek(SeekFrom::Start(off64)).map_err(|e| e.to_string())?;
            let mut r = [0u8; 56];
            f.read_exact(&mut r).map_err(|e| e.to_string())?;
            count = u64::from_le_bytes(r[32..40].try_into().unwrap()) as usize;
            dir_size = u64::from_le_bytes(r[40..48].try_into().unwrap());
            dir_off = u64::from_le_bytes(r[48..56].try_into().unwrap());
        }
    }
    if dir_size > 64 << 20 {
        return Err("diretório do ZIP grande demais".into());
    }
    f.seek(SeekFrom::Start(dir_off)).map_err(|e| e.to_string())?;
    let mut d = vec![0u8; dir_size as usize];
    f.read_exact(&mut d).map_err(|e| e.to_string())?;
    // o número vem do arquivo: um ZIP estragado não pode pedir memória sem fim
    let mut names = Vec::with_capacity(count.min(100_000));
    let mut p = 0;
    while p + 46 <= d.len() && &d[p..p + 4] == b"PK\x01\x02" {
        let n = le16(&d, p + 28);
        let x = le16(&d, p + 30);
        let c = le16(&d, p + 32);
        if p + 46 + n > d.len() {
            break;
        }
        names.push(String::from_utf8_lossy(&d[p + 46..p + 46 + n]).to_string());
        p += 46 + n + x + c;
    }
    Ok(names)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_and_category() {
        let l = PianoLabel::parse("White Grand#Stw B     XL");
        assert_eq!(l.row_text(), "White Grand  XL");
        assert_eq!(PianoLabel::parse("EP5").row_text(), "EP5");
        let mut h = vec![0u8; 16];
        h[0..4].copy_from_slice(b"CBIN");
        h[8..12].copy_from_slice(b"npno");
        h[12] = 2;
        assert_eq!(PianoCategory::from_npno_header(&h), Some(PianoCategory::Electric));
    }

    #[test]
    fn lists_zip_entries() {
        // ZIP mínimo com dois arquivos guardados (sem compressão)
        let mut z = Vec::new();
        let mut central = Vec::new();
        for name in ["Piano/Grand/a.npno", "Program/b.ns4p"] {
            let off = z.len() as u32;
            z.extend_from_slice(b"PK\x03\x04");
            z.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]);
            z.extend_from_slice(&(name.len() as u16).to_le_bytes());
            z.extend_from_slice(&[0, 0]);
            z.extend_from_slice(name.as_bytes());
            z.push(b'x');
            central.extend_from_slice(b"PK\x01\x02");
            central.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0]);
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&[0; 12]);
            central.extend_from_slice(&off.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let dir_off = z.len() as u32;
        z.extend_from_slice(&central);
        z.extend_from_slice(b"PK\x05\x06\0\0\0\0\x02\0\x02\0");
        z.extend_from_slice(&(central.len() as u32).to_le_bytes());
        z.extend_from_slice(&dir_off.to_le_bytes());
        z.extend_from_slice(&[0, 0]);
        let p = std::env::temp_dir().join("kv_zip_test.ns4b");
        std::fs::write(&p, z).unwrap();
        assert_eq!(zip_entries(&p).unwrap(), vec!["Piano/Grand/a.npno".to_string(), "Program/b.ns4p".to_string()]);
    }
}
