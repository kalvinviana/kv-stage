//! Leitura e conferência dos pacotes ZIP da Nord.

use super::*;

// ------------------------------------------------------------------ ZIP (sem compressão)

#[derive(Debug, Clone)]
pub struct ZipEntry {
    pub name: String,
    pub method: u16,
    pub size: u64,
    /// posição do cabeçalho local
    pub local: u64,
    /// CRC-32 que o diretório do ZIP diz que os dados têm (conferido só pelo `verify_zip`)
    pub crc: u32,
}

pub(super) fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}

pub(super) fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

pub(super) fn le64(b: &[u8], i: usize) -> u64 {
    u64::from_le_bytes(b[i..i + 8].try_into().unwrap())
}

/// Lista as entradas de um ZIP (com ZIP64, para backups maiores que 4 GB).
pub fn zip_entries(path: &Path) -> Result<Vec<ZipEntry>, String> {
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let len = f.metadata().map_err(|e| e.to_string())?.len();
    let tail_len = len.min(65_557 + 20);
    f.seek(SeekFrom::Start(len - tail_len)).map_err(|e| e.to_string())?;
    let mut tail = vec![0u8; tail_len as usize];
    f.read_exact(&mut tail).map_err(|e| e.to_string())?;
    let eocd = tail.windows(4).rposition(|w| w == b"PK\x05\x06").ok_or("não é um pacote ZIP")?;
    if eocd + 22 > tail.len() {
        return Err("fim do ZIP cortado".into());
    }
    let mut count = u64::from(le16(&tail, eocd + 10));
    let mut cd_size = u64::from(le32(&tail, eocd + 12));
    let mut cd_off = u64::from(le32(&tail, eocd + 16));
    // ZIP64: o localizador fica 20 bytes antes do fim normal
    if eocd >= 20 && &tail[eocd - 20..eocd - 16] == b"PK\x06\x07" {
        let at = le64(&tail, eocd - 20 + 8);
        let mut z = [0u8; 56];
        f.seek(SeekFrom::Start(at)).map_err(|e| e.to_string())?;
        f.read_exact(&mut z).map_err(|e| e.to_string())?;
        if &z[0..4] == b"PK\x06\x06" {
            count = le64(&z, 32);
            cd_size = le64(&z, 40);
            cd_off = le64(&z, 48);
        }
    }
    if cd_size > 64 << 20 || cd_off.checked_add(cd_size).map_or(true, |e| e > len) {
        return Err("diretório do ZIP inválido".into());
    }
    let mut d = vec![0u8; cd_size as usize];
    f.seek(SeekFrom::Start(cd_off)).map_err(|e| e.to_string())?;
    f.read_exact(&mut d).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(count.min(100_000) as usize);
    let mut p = 0usize;
    while p + 46 <= d.len() && &d[p..p + 4] == b"PK\x01\x02" {
        let method = le16(&d, p + 10);
        let crc = le32(&d, p + 16);
        let mut size = u64::from(le32(&d, p + 24));
        let n = le16(&d, p + 28) as usize;
        let x = le16(&d, p + 30) as usize;
        let c = le16(&d, p + 32) as usize;
        let mut local = u64::from(le32(&d, p + 42));
        if p + 46 + n + x > d.len() {
            break;
        }
        let name = String::from_utf8_lossy(&d[p + 46..p + 46 + n]).replace('\\', "/");
        // campo extra ZIP64: tamanhos/posição que não couberam em 32 bits, nesta ordem
        let mut q = p + 46 + n;
        let end = q + x;
        while q + 4 <= end {
            let id = le16(&d, q);
            let sz = le16(&d, q + 2) as usize;
            if id == 1 {
                let mut r = q + 4;
                let comp_size_full = le32(&d, p + 20) == u32::MAX;
                if size == u64::from(u32::MAX) && r + 8 <= end {
                    size = le64(&d, r);
                    r += 8;
                }
                if comp_size_full && r + 8 <= end {
                    r += 8;
                }
                if local == u64::from(u32::MAX) && r + 8 <= end {
                    local = le64(&d, r);
                }
            }
            q += 4 + sz;
        }
        if !name.ends_with('/') {
            out.push(ZipEntry { name, method, size, local, crc });
        }
        p += 46 + n + x + c;
    }
    Ok(out)
}

/// Posição dos dados de uma entrada (depois do cabeçalho local).
pub(super) fn data_start(f: &mut File, e: &ZipEntry) -> Result<u64, String> {
    let mut h = [0u8; 30];
    f.seek(SeekFrom::Start(e.local)).map_err(|x| x.to_string())?;
    f.read_exact(&mut h).map_err(|x| x.to_string())?;
    if &h[0..4] != b"PK\x03\x04" {
        return Err("cabeçalho local do ZIP inválido".into());
    }
    Ok(e.local + 30 + u64::from(le16(&h, 26)) + u64::from(le16(&h, 28)))
}

/// Lê `max` bytes (ou tudo) de uma entrada guardada sem compressão.
pub fn read_entry(archive: &Path, e: &ZipEntry, max: Option<usize>) -> Result<Vec<u8>, String> {
    if e.method != 0 {
        return Err(format!("'{}' está comprimido no pacote (método {}); a Nord grava sem compressão", e.name, e.method));
    }
    let mut f = File::open(archive).map_err(|x| x.to_string())?;
    let at = data_start(&mut f, e)?;
    // o tamanho vem do índice do ZIP: um pacote estragado pode dizer gigabytes a mais do que o
    // arquivo tem, e reservar isso antes de ler derrubaria o programa
    let len = f.metadata().map_err(|x| x.to_string())?.len();
    if at.checked_add(e.size).is_none_or(|fim| fim > len) {
        return Err(format!("'{}' passa do fim do pacote (pacote incompleto ou estragado)", e.name));
    }
    let n = max.map_or(e.size, |m| (m as u64).min(e.size)) as usize;
    let mut buf = vec![0u8; n];
    f.seek(SeekFrom::Start(at)).map_err(|x| x.to_string())?;
    f.read_exact(&mut buf).map_err(|x| x.to_string())?;
    Ok(buf)
}

/// CRC-32 (o do ZIP, polinômio 0xEDB88320), continuando de `crc` (comece com 0).
pub fn crc32(crc: u32, dados: &[u8]) -> u32 {
    const T: [u32; 256] = {
        let mut t = [0u32; 256];
        let mut i = 0;
        while i < 256 {
            let mut c = i as u32;
            let mut k = 0;
            while k < 8 {
                c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
                k += 1;
            }
            t[i] = c;
            i += 1;
        }
        t
    };
    let mut c = !crc;
    for &b in dados {
        c = T[((c ^ u32::from(b)) & 0xFF) as usize] ^ (c >> 8);
    }
    !c
}

/// Resultado do `verify_zip` para uma entrada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Conferencia {
    /// os dados batem com o CRC do diretório
    Ok,
    /// o diretório não traz CRC (zero) para dados que não são vazios: não dá para conferir
    SemCrc,
    /// os dados não batem com o CRC: o arquivo está corrompido
    Errado { esperado: u32, achado: u32 },
    /// não deu para ler (cortado, comprimido, cabeçalho estragado)
    Ilegivel(String),
}

/// Confere o CRC-32 de cada entrada de um backup ou pacote (`kv-nord-info verificar`). Lê em
/// pedaços de 1 MB, então serve para backups de vários GB. Só para conferir: abrir um timbre
/// (`read_source`) não confere o CRC, para não deixar a abertura mais lenta.
pub fn verify_zip(path: &Path) -> Result<Vec<(String, Conferencia)>, String> {
    let entries = zip_entries(path)?;
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let mut out = Vec::with_capacity(entries.len());
    let mut buf = vec![0u8; 1 << 20];
    for e in entries {
        let r = (|| -> Result<Conferencia, String> {
            if e.method != 0 {
                return Err(format!("comprimido (método {})", e.method));
            }
            let at = data_start(&mut f, &e)?;
            f.seek(SeekFrom::Start(at)).map_err(|x| x.to_string())?;
            let (mut falta, mut c) = (e.size, 0u32);
            while falta > 0 {
                let n = falta.min(buf.len() as u64) as usize;
                f.read_exact(&mut buf[..n]).map_err(|_| "entrada cortada no fim do arquivo".to_string())?;
                c = crc32(c, &buf[..n]);
                falta -= n as u64;
            }
            Ok(if c == e.crc {
                Conferencia::Ok
            } else if e.crc == 0 {
                Conferencia::SemCrc
            } else {
                Conferencia::Errado { esperado: e.crc, achado: c }
            })
        })();
        out.push((e.name, r.unwrap_or_else(Conferencia::Ilegivel)));
    }
    Ok(out)
}
