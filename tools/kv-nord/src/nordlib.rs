//! Biblioteca Nord do usuário: acha a pasta NORD, lê o que há nela (arquivos soltos e o que está
//! dentro de backups `.ns4b` e pacotes `.ns4pbundle` / `.np4pbundle` ...) e grava o catálogo que os
//! painéis do KV Stage usam para trocar de timbre.
//!
//! - Pianos: `.npno` (soltos ou dentro de backups e pacotes) e `.sfz`.
//! - Amostras do synth: `.nsmp4` / `.nsmp3` / `.nsmp`.
//! - Programas: `.ns4p` (e os de outros teclados Nord). Os pacotes trazem no `meta.xml` o piano e
//!   as amostras de cada programa: com isso o KV cria um programa novo com o mesmo som.
//!
//! Um timbre dentro de um backup tem o caminho `C:\…\Backup.ns4b::Piano/Grand/X.npno` (`::` não
//! aparece em caminhos do Windows). Os backups da Nord são ZIP sem compressão: o timbre é lido
//! direto do backup, sem extrair nem converter nada.

use crate::synth::{ArpPasso, ARP_DESENHO, ARP_MAIS_PARAMS, ARP_PASSOS};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Separa o arquivo de backup/pacote do timbre dentro dele.
pub const SEP: &str = "::";

/// Extensões de backups e pacotes da Nord (todos são ZIP).
pub const ARCHIVES: [&str; 14] = [
    "ns4b", "ns4pbundle", "ns3fb", "np4pbundle", "np5pbundle", "ne6pbundle", "ng2pbundle", "nw2pbundle", "ns3b", "ne6b", "np4b", "np5b", "ng2b", "nw2b",
];
/// Extensões de programas Nord (o Stage 4 primeiro).
pub const PROGRAMS: [&str; 8] = ["ns4p", "ns3p", "ns3f", "np4p", "np5p", "ne6p", "ng2p", "nw2p"];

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

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}
fn le64(b: &[u8], i: usize) -> u64 {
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
fn data_start(f: &mut File, e: &ZipEntry) -> Result<u64, String> {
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

/// Separa "backup.ns4b::Piano/X.npno" em (backup, Some(entrada)).
pub fn split(path: &str) -> (&str, Option<&str>) {
    match path.find(SEP) {
        Some(i) => (&path[..i], Some(&path[i + SEP.len()..])),
        None => (path, None),
    }
}

/// Lê um timbre: arquivo comum ou "backup::entrada".
pub fn read_source(path: &Path) -> Result<Vec<u8>, String> {
    let s = path.to_string_lossy();
    match split(&s) {
        (file, Some(inner)) => {
            let archive = Path::new(file);
            let entries = zip_entries(archive)?;
            let e = entries
                .iter()
                .find(|e| e.name.eq_ignore_ascii_case(inner))
                .ok_or_else(|| format!("'{inner}' não está em {}", archive.display()))?;
            read_entry(archive, e, None)
        }
        (file, None) => std::fs::read(file).map_err(|e| format!("{file}: {e}")),
    }
}

// ------------------------------------------------------------------ pasta NORD

/// Lugares onde a pasta NORD costuma estar (a do usuário fica na área de trabalho, em
/// "Nova pasta\NORD"; o Windows às vezes põe a área de trabalho dentro do OneDrive).
pub fn default_folders() -> Vec<PathBuf> {
    let mut homes = Vec::new();
    for v in ["USERPROFILE", "HOME"] {
        if let Some(h) = std::env::var_os(v) {
            homes.push(PathBuf::from(h));
        }
    }
    let mut out = Vec::new();
    for h in &homes {
        for desk in ["Desktop", "Área de Trabalho", "OneDrive/Desktop", "OneDrive/Área de Trabalho", "Documents", "Documentos", "Music", "Downloads"] {
            for sub in ["Nova pasta/NORD", "NORD", "Nord", "Nova pasta"] {
                out.push(h.join(desk).join(sub));
            }
        }
    }
    if let Some(r) = crate::paths::root() {
        out.push(r.join("NORD"));
        out.push(r.join("Biblioteca").join("NORD"));
    }
    out.push(PathBuf::from("C:/NORD"));
    out
}

/// A primeira pasta da lista que tem algum timbre ou backup Nord.
pub fn find_nord_folder() -> Option<PathBuf> {
    default_folders().into_iter().find(|d| d.is_dir() && has_nord_files(d, 4))
}

fn has_nord_files(dir: &Path, depth: u32) -> bool {
    let Ok(rd) = std::fs::read_dir(dir) else { return false };
    for e in rd.flatten() {
        let p = e.path();
        let Ok(t) = e.file_type() else { continue };
        if t.is_dir() {
            if depth > 0 && has_nord_files(&p, depth - 1) {
                return true;
            }
        } else if matches!(kind_of(&p), Some(_)) {
            return true;
        }
    }
    false
}

// ------------------------------------------------------------------ programas do Stage 4

/// Hash do nome do timbre que o programa guarda (MurmurHash2 com leitura big-endian de 4 bytes,
/// semente = tamanho do nome, 0 vira 1). O programa não guarda o nome, só este número.
pub fn name_hash(stem: &str) -> u32 {
    const M: u32 = 0x5bd1_e995;
    let d = stem.as_bytes();
    let mut h = d.len() as u32;
    let mut chunks = d.chunks_exact(4);
    for c in &mut chunks {
        let mut k = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        k = k.wrapping_mul(M);
        k ^= k >> 24;
        k = k.wrapping_mul(M);
        h = h.wrapping_mul(M) ^ k;
    }
    let r = chunks.remainder();
    if r.len() == 3 {
        h ^= u32::from(r[2]) << 16;
    }
    if r.len() >= 2 {
        h ^= u32::from(r[1]) << 8;
    }
    if !r.is_empty() {
        h ^= u32::from(r[0]);
        h = h.wrapping_mul(M);
    }
    h ^= h >> 13;
    h = h.wrapping_mul(M);
    h ^= h >> 15;
    if h == 0 { 1 } else { h }
}

/// Bits lidos do mais significativo para o menos (como o Nord grava os programas).
pub(crate) fn bits(b: &[u8], at: usize, n: usize) -> u32 {
    let mut v = 0u32;
    for i in at..at + n {
        let byte = b.get(i / 8).copied().unwrap_or(0);
        v = (v << 1) | u32::from((byte >> (7 - i % 8)) & 1);
    }
    v
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct OrganLayer {
    pub on: bool,
    /// 0 B3, 1 Vox, 2 Farfisa, 3 Pipe 1, 4 Pipe 2 (o "B3 Bass" do Nord vira B3)
    pub model: u8,
    pub drawbars: [u8; 9],
    pub vib: bool,
    /// percussão: ligada, terceira, rápida, suave
    pub perc: [bool; 4],
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ns4Program {
    /// seções ligadas: órgão, piano, synth
    pub org_on: bool,
    pub pno_on: bool,
    pub syn_on: bool,
    /// camadas A/B do piano: ligada, tipo (0 Grand .. 5 Misc), hash do nome do .npno
    pub piano: [(bool, u8, u32); 2],
    /// camadas A/B/C do synth: ligada, hash da amostra (0 = oscilador, sem amostra)
    pub synth: [(bool, u32); 3],
    pub organ: [OrganLayer; 2],
    /// som de cada camada do synth já nos parâmetros do synth do KV (nome, valor)
    pub synth_kv: [Vec<(&'static str, f32)>; 3],
    /// volume das camadas (0..1): piano A/B, synth A/B/C, órgão A/B
    pub levels: [f32; 7],
    /// efeitos de cada seção já nos parâmetros do KV ("PianoDelayOn", "OrganRotaryFast"...)
    pub fx: Vec<(String, f32)>,
    /// os valores de `synth_kv` valem também na camada com amostra (teclados em que o synth é só
    /// de amostras: oitava, ataque, queda, filtro)
    pub som_na_amostra: bool,
}

/// Bloco de efeitos de uma camada do Nord (0x36, 55 bytes: MOD 1, MOD 2, AMP/EQ, compressor,
/// delay, reverb) -> parâmetros da cadeia de efeitos da seção `sec` do KV.
fn fx_block_kv(b: &[u8], sec: &str, out: &mut Vec<(String, f32)>) {
    let mut put = |k: &str, v: f32| out.push((format!("{sec}{k}"), v));
    let n7 = |at: usize| bits(b, at, 7) as f32 / 127.0;
    // velocidade dos MOD: 0,05..12 Hz em escala logarítmica
    let rate = |x: f32| 0.05 * 240f32.powf(x);
    // MOD 1: Nord AutoPan x2, Trem x2, RingMod x2, A-Wah x2, Wah x2, Pump x2
    // -> KV 0 Trem, 1 AutoPan, 2 Ring, 3 Wah, 4 A-Wah, 5 Pump
    put("Mod1On", bits(b, 8, 1) as f32);
    put("Mod1Type", [1.0, 1.0, 0.0, 0.0, 2.0, 2.0, 4.0, 4.0, 3.0, 3.0, 5.0, 5.0][(bits(b, 72, 4) as usize).min(11)]);
    put("Mod1Rate", rate(n7(10)));
    put("Mod1Amount", n7(41));
    // MOD 2: Nord Phaser x2, Flanger x2, Chorus, Vibe x2, Ensemble x2, Spin x3
    // -> KV 0 Chorus, 1 Flanger, 2 Phaser, 3 Vibe, 4 Spin, 5 Ensemble
    put("Mod2On", bits(b, 76, 1) as f32);
    put("Mod2Type", [2.0, 2.0, 1.0, 1.0, 0.0, 3.0, 3.0, 5.0, 5.0, 4.0, 4.0, 4.0][(bits(b, 139, 4) as usize).min(11)]);
    put("Mod2Rate", rate(n7(77)));
    put("Mod2Amount", n7(108));
    // AMP/EQ: Nord off, Twin, Twin II, JC, JC II, Small, Small II, To Rotary, LP24, HP24
    // -> KV 0 Small, 1 JC, 2 Twin, 3 Rotary, 4 LP, 5 HP
    let amp = bits(b, 413, 4) as usize;
    put("AmpOn", bits(b, 143, 1) as f32);
    put("AmpType", [0.0, 2.0, 2.0, 1.0, 1.0, 0.0, 0.0, 3.0, 4.0, 5.0][amp.min(9)]);
    let db = |at: usize| (signed(bits(b, at, 7), 7) as f32 * 0.25).clamp(-15.0, 15.0);
    put("Treble", db(144));
    put("Mid", db(151));
    put("Bass", db(158));
    put("MidFreq", 200.0 * 40f32.powf(n7(165)));
    put("Drive", n7(196));
    put("CompOn", bits(b, 231, 1) as f32);
    put("CompAmount", n7(232));
    put("CompFast", bits(b, 239, 1) as f32);
    // delay: 128 passos de 1500 ms a 20 ms (os 7 bits de cima do campo de 14 bits)
    put("DelayOn", bits(b, 240, 1) as f32);
    let step = bits(b, 242, 7) as f32 / 127.0;
    put("DelayTime", 1500.0 * (20.0f32 / 1500.0).powf(step));
    put("DelayMix", n7(301));
    put("DelayPingPong", bits(b, 333, 1) as f32);
    put("DelayFeedback", n7(336));
    // reverb: Nord Spring, Booth, Room, Stage, Hall, Cathedral -> KV Booth 0, Room 1, Stage 2,
    // Spring 3, Hall 4, Cathedral 5; cor Normal/Dark/Bright -> KV Normal 0, Bright 1, Dark 2;
    // a variação "Chorale" de Stage/Hall/Cathedral vira a cor Chorale (3) do KV
    put("ReverbOn", bits(b, 371, 1) as f32);
    put("ReverbMix", n7(372));
    let rt = (bits(b, 405, 3) as usize).min(5);
    put("ReverbType", [3.0, 0.0, 1.0, 2.0, 4.0, 5.0][rt]);
    let chorale = rt >= 3 && bits(b, 408, 1) == 1;
    put("ReverbColor", if chorale { 3.0 } else { [0.0, 2.0, 1.0, 0.0][bits(b, 403, 2) as usize] });
}

/// Curva de 128 passos por pontos a cada 16 (interpolação logarítmica), como os botões do Nord:
/// ataque 0,5 ms..45 s, decaimento/soltura 3 ms..45 s, corte 14 Hz..32 kHz, LFO 0,03..523 Hz.
pub(crate) fn curve(anchors: &[f32; 9], raw: u32) -> f32 {
    let x = (raw.min(127) as f32) / 16.0;
    let i = (x.floor() as usize).min(7);
    let t = if i == 7 { (raw.min(127) as f32 - 112.0) / 15.0 } else { x - i as f32 };
    (anchors[i].ln() + (anchors[i + 1].ln() - anchors[i].ln()) * t).exp()
}
pub(crate) const ATTACK_MS: [f32; 9] = [0.5, 7.3, 54.0, 269.0, 1020.0, 3210.0, 8720.0, 21000.0, 45000.0];
pub(crate) const DECAY_MS: [f32; 9] = [3.0, 23.0, 120.0, 467.0, 1490.0, 4100.0, 10000.0, 23000.0, 45000.0];
pub(crate) const CUTOFF_HZ: [f32; 9] = [14.0, 35.0, 87.0, 220.0, 554.0, 1400.0, 3500.0, 8900.0, 32000.0];
pub(crate) const LFO_HZ: [f32; 9] = [0.03, 0.1, 0.35, 1.2, 4.1, 14.0, 48.0, 165.0, 523.0];
/// tamanhos das categorias WAVE do Nord (Bells/Tines, Acoustic, Digital, Organ, Keys)
const WAVE_CATS: [u32; 5] = [6, 6, 14, 10, 10];
/// família de wavetables do KV mais parecida com cada categoria WAVE do Nord (as ondas do Nord
/// não vêm junto): sinos -> metálica (5), acústicas -> formantes (2), digitais -> estilo PPG
/// (7), órgão -> drawbars (4), teclados -> serra com filtro ressonante (6)
const WAVE_CAT_FAMILY: [u32; 5] = [5, 2, 7, 4, 6];
/// DETUNE (cents de ponta a ponta) de cada nível de UNISON do Nord: aproximado, na faixa dos
/// analógicos (5 a 15)
pub(crate) const NORD_UNI_DETUNE: [f32; 4] = [crate::synth::UNI_DETUNE_DEFAULT, 6.0, 10.0, 15.0];

pub(crate) fn signed(v: u32, n: usize) -> i32 {
    let sh = 32 - n as u32;
    ((v << sh) as i32) >> sh
}

/// Camada do synth do Nord (blocos 0x32 "layer" e 0x2F "sound") -> parâmetros do synth do KV.
fn synth_layer_kv(syn: &[u8], l: usize) -> Vec<(&'static str, f32)> {
    let ly = 248 + 408 * l;
    let sd = 1472 + 384 * l;
    let mut v: Vec<(&'static str, f32)> = Vec::new();
    // oscilador: ANALOG (forma pela categoria), WAVE (wavetable), FM-H/FM-I (FM 2 operadores)
    let osc_type = bits(syn, sd + 10, 2);
    let cat = bits(syn, sd + 15, 3);
    let wave = bits(syn, sd + 19, 6);
    match osc_type {
        1 | 2 => {
            v.push(("OscMode", 2.0));
            v.push(("Waveform", 4.0));
        }
        3 => {
            // a onda dentro da categoria escolhe a variação (0..7) da família parecida do KV
            let c = (cat as usize).min(4);
            let w = wave.min(WAVE_CATS[c] - 1);
            let table = WAVE_CAT_FAMILY[c] * 8 + (w * 8 / WAVE_CATS[c]).min(7);
            v.push(("OscMode", 1.0));
            v.push(("Wavetable", table as f32));
        }
        _ => {
            // KV: 0 Saw, 1 SuperSaw, 2 Pulse, 3 Triangle, 4 Sine
            let w = match (cat, wave) {
                (0, 0) | (4, _) => 4.0,
                (0, 1) | (3, 0) => 3.0,
                (0, 3..=5) | (3, 2) => 2.0,
                (5, _) | (6, _) => 1.0,
                _ => 0.0,
            };
            v.push(("OscMode", 0.0));
            v.push(("Waveform", w));
        }
    }
    v.push(("OscCtrl", bits(syn, sd + 25, 7) as f32 / 127.0));
    let octave = signed(bits(syn, ly + 62, 4), 4);
    let coarse = signed(bits(syn, sd + 63, 6), 6);
    v.push(("Pitch", (coarse + 12 * octave).clamp(-24, 24) as f32));
    let env_amt = signed(bits(syn, sd + 92, 7), 7) as f32 / 6.0;
    v.push(("OscEnvAmount", (env_amt.abs() / 10.0).min(1.0)));
    // filtro: Nord LP12, LP24, LPM, LP+HP, BP, HP -> KV LP12, LP24, Ladder, LP24 + passa-altas, BP, HP
    v.push(("FilterOn", bits(syn, sd + 340, 1) as f32));
    let ftype = (bits(syn, sd + 218, 3) as usize).min(5);
    v.push(("FilterType", [0.0, 1.0, 2.0, 1.0, 3.0, 4.0][ftype]));
    v.push(("Cutoff", curve(&CUTOFF_HZ, bits(syn, sd + 221, 7)).clamp(20.0, 20000.0)));
    let res_raw = bits(syn, sd + 252, 7);
    if ftype == 3 {
        // LP+HP: o botão RES do Nord vira o corte do passa-altas (aproximado)
        v.push(("Resonance", 0.0));
        v.push(("HpCutoff", curve(&CUTOFF_HZ, res_raw).clamp(20.0, 4000.0)));
    } else {
        v.push(("Resonance", res_raw as f32 / 127.0));
        v.push(("HpCutoff", 10.0));
    }
    v.push(("FilterEnv", bits(syn, sd + 287, 7) as f32 / 127.0));
    // envelope do volume: A, D (127 = segura), R
    let (a, d, r) = (bits(syn, sd + 195, 7), bits(syn, sd + 202, 7), bits(syn, sd + 209, 7));
    v.push(("Attack", (curve(&ATTACK_MS, a) / 1000.0).min(10.0)));
    if d >= 127 {
        v.push(("Decay", 45.0));
        v.push(("Sustain", 1.0));
    } else {
        v.push(("Decay", (curve(&DECAY_MS, d) / 1000.0).min(45.0)));
        v.push(("Sustain", 0.0));
    }
    v.push(("Release", (curve(&DECAY_MS, r) / 1000.0).min(10.0)));
    // LFO: Nord off, OSC CTRL, PITCH, FILTER -> KV Cutoff 0, Pitch 1, OscCtrl 2, Off 3
    v.push(("LfoDest", [3.0, 2.0, 1.0, 0.0][bits(syn, sd + 127, 2) as usize]));
    // Nord tri, saw (desce), saw (sobe), quadrada, S/H -> KV tri 0, sobe 1, quadrada 2, S/H 3, desce 4
    v.push(("LfoShape", [0.0, 4.0, 1.0, 2.0, 3.0][(bits(syn, sd + 129, 3) as usize).min(4)]));
    v.push(("LfoRate", curve(&LFO_HZ, bits(syn, sd + 133, 7)).clamp(0.05, 20.0)));
    v.push(("LfoAmount", bits(syn, sd + 164, 7) as f32 / 127.0));
    // vozes
    let mono = bits(syn, ly + 78, 1) != 0;
    let legato = bits(syn, ly + 77, 1) != 0;
    v.push(("VoiceMode", if mono && legato { 2.0 } else if mono { 1.0 } else { 0.0 }));
    v.push(("Glide", bits(syn, ly + 81, 7) as f32 / 127.0));
    let uni = bits(syn, ly + 306, 2) as usize;
    v.push(("Unison", uni as f32));
    v.push(("UniDetune", NORD_UNI_DETUNE[uni.min(3)]));
    // vibrato: mesmos modos (desligado, ON, DLY, roda, A.T., pedal)
    v.push(("VibMode", (bits(syn, ly + 72, 3) as f32).min(5.0)));
    v.push(("VibRate", (2.0 + 6.0 * bits(syn, sd + 341, 7) as f32 / 127.0).clamp(0.5, 10.0)));
    v.push(("VibDepth", (bits(syn, sd + 348, 6) as f32 * 1.6).min(100.0)));
    // envelope do filtro (o de modulação do Nord: ataque, decaimento, soltura; decaimento 127
    // segura), na mesma escala de tempo do envelope de volume (docs/ns4p-formato.md, seção 2)
    let (fa, fd, fr) = (bits(syn, sd + 318, 7), bits(syn, sd + 325, 7), bits(syn, sd + 332, 7));
    v.push(("FEnvOn", 1.0));
    v.push(("FEnvAttack", (curve(&ATTACK_MS, fa) / 1000.0).min(10.0)));
    if fd >= 127 {
        v.push(("FEnvDecay", 45.0));
        v.push(("FEnvSustain", 1.0));
    } else {
        v.push(("FEnvDecay", (curve(&DECAY_MS, fd) / 1000.0).min(45.0)));
        v.push(("FEnvSustain", 0.0));
    }
    v.push(("FEnvRelease", (curve(&DECAY_MS, fr) / 1000.0).min(10.0)));
    // afinação fina: 7 bits com sinal (-64..63); a unidade não foi conferida no teclado, então
    // a faixa inteira vira -50..+50 cents (aproximado)
    v.push(("FineTune", (signed(bits(syn, sd + 56, 7), 7) as f32 * 50.0 / 64.0).clamp(-50.0, 50.0)));
    arpejo_ns4(syn, ly, &mut v);
    // MORPH: cada parâmetro morfável tem o valor (7 bits) e três campos de 8 bits (roda,
    // aftertouch, pedal) com 127 + deslocamento; 127 = sem morph (seção 4)
    let lp_hp = bits(syn, sd + 218, 3) == 3;
    let morph = |at: usize, src: usize| -> (u32, i32) {
        let val = bits(syn, at, 7);
        let field = bits(syn, at + 7 + 8 * src, 8) as i32;
        let target = (val as i32 + field - 127).clamp(0, 127);
        (val, target - val as i32)
    };
    for (src, pre) in ["Wheel", "At", "Pedal"].iter().enumerate() {
        let lin = |at: usize| morph(at, src).1 as f32 / 127.0;
        // corte: em oitavas pela curva do Nord; no KV o MORPH do corte vai até 5 oitavas
        let (cv, cd) = morph(sd + 221, src);
        let oct = if cd == 0 { 0.0 } else { (curve(&CUTOFF_HZ, (cv as i32 + cd) as u32) / curve(&CUTOFF_HZ, cv)).log2() };
        v.push((morph_name(pre, "Cutoff"), (oct / 5.0).clamp(-1.0, 1.0)));
        // no LP+HP o RES do Nord é o corte do passa-altas: o morph dele não tem destino no KV
        v.push((morph_name(pre, "Res"), if lp_hp { 0.0 } else { lin(sd + 252) }));
        v.push((morph_name(pre, "Ctrl"), lin(sd + 25)));
        v.push((morph_name(pre, "FEnv"), lin(sd + 287)));
        v.push((morph_name(pre, "Lfo"), lin(sd + 164)));
        // volume da camada: na mesma unidade do fader (0..1)
        v.push((morph_name(pre, "Vol"), lin(18 + 31 * l)));
    }
    v
}

/// Nome do passo `s` (0..15) do desenho do arpejo; k = 0 Notes, 1 Shape, 2 Extra.
fn arp_passo_nome(k: usize, s: usize) -> &'static str {
    static N: std::sync::LazyLock<Vec<String>> = std::sync::LazyLock::new(|| {
        ["ArpStepNotes", "ArpStepShape", "ArpStepExtra"].iter().flat_map(|n| (1..=ARP_PASSOS).map(move |s| format!("{n}{s}"))).collect()
    });
    &N[k * ARP_PASSOS + s]
}

/// Passos do padrão no Stage 4
const NORD_PASSOS: usize = 16;

/// Arpejador do Stage 4 (docs/ns4p-formato.md, seção 3) -> DESENHO do arpejo do KV. Sem PATTERN é
/// um passo só, que se repete. Os passos ficam no arquivo de trás para a frente.
fn arpejo_ns4(syn: &[u8], ly: usize, v: &mut Vec<(&'static str, f32)>) {
    let b = |at: usize, n: usize| bits(syn, ly + at, n);
    if b(135, 1) == 0 {
        v.push(("ArpMode", 0.0));
        return;
    }
    // o que o Nord não tem (suingue, escala...) volta ao neutro
    v.extend(ARP_MAIS_PARAMS.iter().map(|q| (q.0, q.3)));
    let modo = b(136, 2);
    let dir = b(171, 2) as f32; // Up, Down, Up/Down, Random: a ordem do KV
    v.push(("ArpMode", match modo { 1 => 5.0, 2 => 6.0, _ => 1.0 + dir }));
    v.push(("ArpPolyDir", dir));
    v.push(("ArpZigzag", b(173, 1) as f32));
    // o mesmo botão é RANGE (0 a 4 oitavas) no Arp/Poly e ENV (dureza) no Gate
    let botao = b(140, 7) as f32 / 127.0;
    if modo == 2 {
        v.push(("ArpRange", 1.0));
        v.push(("ArpGateHard", botao));
    } else {
        // "2 oitavas" no Nord vai até a nota mais grave duas oitavas acima, inclusive
        let semis = (botao * 48.0).round();
        v.push(("ArpRange", if semis > 0.0 { ((semis + 1.0) / 12.0).max(1.0) } else { 1.0 }));
    }
    // MST CLK: o botão anda por nove divisões (1/2, 1/2T, 1/4, 1/4T, 1/8, 1/8T, 1/16, 1/16T, 1/32)
    let rate = b(175, 7);
    let sync = if b(174, 1) != 0 { [7.0, 8.0, 1.0, 9.0, 2.0, 3.0, 4.0, 5.0, 6.0][(rate as usize * 9 / 128).min(8)] } else { 0.0 };
    v.push(("ArpSyncMode", sync));
    // sem o clock: 0..127 -> 30..300 do KV (aproximado: a escala do Nord não foi conferida)
    v.push(("ArpRate", 30.0 + rate as f32 * 270.0 / 127.0));
    let padrao = b(138, 1) != 0;
    let n = if padrao { (b(206, 4) as usize + 2).min(NORD_PASSOS) } else { 1 };
    v.push(("ArpPattern", f32::from(ARP_DESENHO)));
    v.push(("ArpPatternLength", n as f32));
    let campo = |at: usize, s: usize| if padrao { b(at + 2 * (15 - s), 2) } else { 0 };
    let acentos = (0..n).any(|s| campo(210, s) != 0);
    for s in 0..NORD_PASSOS {
        let (acento, corte, pan) = (campo(210, s) != 0, campo(242, s), campo(274, s));
        // 0 = colcheia (padrão), 1 = semínima curta, 2 = semínima ligada ao próximo passo, 3 = pausa
        let dura = [10, 18, 20, 10][corte as usize];
        // sem nenhum acento a força é a tocada; com acentos, os outros passos descem
        let vol = if acento || !acentos { 100 } else { 75 };
        v.push((arp_passo_nome(0, s), ArpPasso::notas(0, vol, 1, 0)));
        v.push((arp_passo_nome(1, s), ArpPasso::forma(dura, 0, 100)));
        v.push((arp_passo_nome(2, s), ArpPasso::extra(corte != 3, [50, 0, 100, 50][pan as usize])));
    }
}

/// Nome do parâmetro de MORPH do KV (fonte Wheel/At/Pedal + destino).
pub(crate) fn morph_name(src: &str, dest: &str) -> &'static str {
    const N: [[&str; 6]; 3] = [
        ["MorphWheelCutoff", "MorphWheelRes", "MorphWheelCtrl", "MorphWheelFEnv", "MorphWheelLfo", "MorphWheelVol"],
        ["MorphAtCutoff", "MorphAtRes", "MorphAtCtrl", "MorphAtFEnv", "MorphAtLfo", "MorphAtVol"],
        ["MorphPedalCutoff", "MorphPedalRes", "MorphPedalCtrl", "MorphPedalFEnv", "MorphPedalLfo", "MorphPedalVol"],
    ];
    let s = match src {
        "Wheel" => 0,
        "At" => 1,
        _ => 2,
    };
    let d = ["Cutoff", "Res", "Ctrl", "FEnv", "Lfo", "Vol"].iter().position(|x| *x == dest).unwrap_or(5);
    N[s][d]
}

/// Lê o essencial de um programa do Nord Stage 4 (`.ns4p`, 868 bytes): que seções e camadas
/// tocam, que piano e que amostras usam (pelo hash do nome) e o órgão (modelo, drawbars,
/// percussão, vibrato). Posições dos blocos: global 0x2C (45 B), órgão 0x11 (135 B),
/// piano 0x0C (147 B), synth 0x1E (493 B), nessa ordem depois do cabeçalho de 48 bytes.
pub fn parse_ns4p(b: &[u8]) -> Option<Ns4Program> {
    if b.len() < 48 + 820 || &b[0..4] != b"CBIN" || !(&b[8..12] == b"ns4p" || &b[8..12] == b"ns4l") {
        return None;
    }
    let pl = &b[48..48 + 820];
    let (glob, org, pno, syn) = (&pl[0..45], &pl[45..180], &pl[180..327], &pl[327..820]);
    if glob[0] != 0x2C || org[0] != 0x11 || pno[0] != 0x0C || syn[0] != 0x1E {
        return None;
    }
    let sec = bits(glob, 284, 3);
    let mut p = Ns4Program { org_on: sec & 4 != 0, pno_on: sec & 2 != 0, syn_on: sec & 1 != 0, ..Default::default() };
    let pe = bits(pno, 9, 2);
    for (l, at) in [104usize, 200].iter().enumerate() {
        p.piano[l] = (pe >> l & 1 != 0, bits(pno, at + 18, 3) as u8, bits(pno, at + 28, 32));
    }
    let se = bits(syn, 10, 3);
    for (l, at) in [248usize, 656, 1064].iter().enumerate() {
        let sample = bits(syn, at + 8, 1) == 0;
        p.synth[l] = (se >> l & 1 != 0, if sample { bits(syn, at + 26, 32) } else { 0 });
    }
    let oe = bits(org, 9, 2);
    for (l, at) in [144usize, 392].iter().enumerate() {
        let mut d = [0u8; 9];
        for (i, x) in d.iter_mut().enumerate() {
            *x = (bits(org, at + 40 + i * 19, 4) as u8).min(8);
        }
        let model = match bits(org, at + 17, 3) as u8 {
            m @ 0..=4 => m,
            _ => 0,
        };
        let pc = bits(org, at + 233, 4);
        p.organ[l] = OrganLayer {
            on: oe >> l & 1 != 0,
            model,
            drawbars: d,
            vib: bits(org, at + 232, 1) != 0,
            perc: [pc & 8 != 0, pc & 4 != 0, pc & 2 != 0, pc & 1 != 0],
        };
    }
    for l in 0..3 {
        p.synth_kv[l] = synth_layer_kv(syn, l);
    }
    // volumes: o valor base (7 bits) do parâmetro "morph" de cada camada
    let lv = |b: &[u8], at: usize| bits(b, at, 7) as f32 / 127.0;
    p.levels = [lv(pno, 14), lv(pno, 45), lv(syn, 18), lv(syn, 49), lv(syn, 80), lv(org, 14), lv(org, 45)];
    // efeitos: cada camada tem o seu bloco; no KV a camada A usa a cadeia da seção e as outras
    // a delas (LAYER SLCT por camada quando as camadas ligadas têm efeitos diferentes)
    let pno_fx: Vec<&[u8]> = (0..2).map(|l| &pno[37 + 55 * l..92 + 55 * l]).collect();
    let syn_fx: Vec<&[u8]> = (0..3).map(|l| &syn[328 + 55 * l..383 + 55 * l]).collect();
    // o órgão do Stage 4 tem um bloco de efeitos para as duas camadas
    let org_fx: Vec<&[u8]> = vec![&org[80..135], &org[80..135]];
    let org_on = [p.organ[0].on, p.organ[1].on];
    for (sec, blocks, on, names) in [
        ("Piano", &pno_fx, &[p.piano[0].0, p.piano[1].0][..], &["Piano", "PianoB"][..]),
        ("Synth", &syn_fx, &[p.synth[0].0, p.synth[1].0, p.synth[2].0][..], &["Synth", "SynthB", "SynthC"][..]),
        ("Organ", &org_fx, &org_on[..], &["Organ", "OrganB"][..]),
    ] {
        for (l, b) in blocks.iter().enumerate() {
            fx_block_kv(b, names[l], &mut p.fx);
        }
        let lit: Vec<&[u8]> = blocks.iter().zip(on).filter(|(_, &o)| o).map(|(b, _)| *b).collect();
        let differ = lit.windows(2).any(|w| w[0] != w[1]);
        p.fx.push((format!("{sec}FxLayers"), if differ { 1.0 } else { 0.0 }));
        // com uma cadeia só (TODAS), vale a da primeira camada ligada
        if !differ {
            if let Some(first) = on.iter().position(|&x| x).filter(|&f| f > 0) {
                let mut tmp = Vec::new();
                fx_block_kv(blocks[first], sec, &mut tmp);
                for (k, v) in tmp {
                    if let Some(e) = p.fx.iter_mut().find(|e| e.0 == k) {
                        e.1 = v;
                    }
                }
            }
        }
    }
    // Leslie do órgão: ligada, rápida (Nord: 0/2 parada, 1 lenta, 3 rápida), drive
    p.fx.push(("RotaryOn".into(), bits(org, 80, 1) as f32));
    p.fx.push(("RotaryFast".into(), if bits(org, 81, 2) == 3 { 1.0 } else { 0.0 }));
    p.fx.push(("RotaryDrive".into(), bits(org, 92, 7) as f32 / 127.0));
    Some(p)
}

/// Hash do nome no formato do Stage 4 a partir do número que o Stage 3 guarda (o Stage 3 grava o
/// mesmo hash com o bit de cima invertido e menos 1; 0 = sem arquivo).
fn ns3_hash(id: u32) -> u32 {
    if id == 0 { 0 } else { id.wrapping_add(1) ^ 0x8000_0000 }
}

/// Lê o essencial de um programa do Nord Stage 3 (`.ns3f`, 574 ou 592 bytes) no mesmo formato
/// do Stage 4: o painel A vira a camada A de cada seção e o painel B a camada B (quando o
/// painel B está ligado). Piano e amostra do synth pelo hash do nome; órgão (modelo, drawbars
/// do preset em uso, vibrato, percussão), volumes e efeitos do painel A (a "fonte" de cada efeito
/// diz em que seção ele fica; reverb e compressor valem para todas). O synth de cada painel
/// também é traduzido (`ns3_synth_kv`): oscilador, filtro, envelopes, LFO, vozes, vibrato e
/// arpejo.
pub fn parse_ns3f(b: &[u8]) -> Option<Ns4Program> {
    if b.len() < 574 || &b[0..4] != b"CBIN" || !(&b[8..12] == b"ns3f" || &b[8..12] == b"ns3l") {
        return None;
    }
    // cabeçalho antigo (sem os 20 bytes de 0x18..0x2B): todos os endereços 20 bytes antes
    let vo: isize = if b[4] == 1 { 0 } else { -20 };
    let version = u16::from_le_bytes([b[0x14], b[0x15]]);
    let at = |x: usize, panel: usize| ((x as isize + panel as isize * 263 + vo) as usize) * 8;
    if at(0x144, 1) / 8 >= b.len() {
        return None;
    }
    let panels = bits(b, at(0x31, 0) + 1, 2);
    let dual = bits(b, at(0x3a, 0) + 4, 1) != 0;
    let panel_on = [dual || panels == 0 || panels == 2, dual || panels == 1 || panels == 2];
    let mut p = Ns4Program::default();
    let vol = |x: usize, l: usize| bits(b, at(x, l) + 5, 7) as f32 / 127.0;
    for l in 0..2 {
        let on = |x: usize| panel_on[l] && bits(b, at(x, l), 1) != 0;
        p.piano[l] = (on(0x43), (bits(b, at(0x48, l) + 2, 3) as u8).min(5), ns3_hash(bits(b, at(0x49, l) + 4, 32)));
        let sample = bits(b, at(0x8d, l) + 6, 3) == 4;
        p.synth[l] = (on(0x52), if sample { ns3_hash(bits(b, at(0xa5, l) + 29, 32)) } else { 0 });
        let model = bits(b, at(0xbb, l) + 1, 3) as u8;
        let preset2 = bits(b, at(0xbb, l) + 5, 1) != 0;
        let (dbar, flags) = if preset2 { (0xd9, 0xee) } else { (0xbe, 0xd3) };
        let mut d = [0u8; 9];
        for (i, x) in d.iter_mut().enumerate() {
            *x = (bits(b, at(dbar, l) + i * 19, 4) as u8).min(8);
        }
        let fl = bits(b, at(flags, l), 8);
        let b3 = model == 0;
        p.organ[l] = OrganLayer {
            on: on(0xb6),
            model: model.min(4),
            drawbars: d,
            vib: fl & 0x10 != 0,
            perc: [b3 && fl & 8 != 0, b3 && fl & 4 != 0, b3 && fl & 2 != 0, b3 && fl & 1 != 0],
        };
        p.synth_kv[l] = ns3_synth_kv(b, &|x| at(x, l));
        p.levels[l] = vol(0x43, l);
        p.levels[2 + l] = vol(0x52, l);
        p.levels[5 + l] = vol(0xb6, l);
    }
    p.pno_on = p.piano.iter().any(|x| x.0);
    p.syn_on = p.synth.iter().any(|x| x.0);
    p.org_on = p.organ.iter().any(|x| x.on);
    // efeitos do painel A; cada um tem uma fonte (0 órgão, 1 piano, 2 synth)
    let secs = ["Organ", "Piano", "Synth"];
    let bit = |x: usize, off: usize, n: usize| bits(b, at(x, 0) + off, n);
    let n7 = |x: usize, off: usize| bit(x, off, 7) as f32 / 127.0;
    let rate = |x: f32| 0.05 * 240f32.powf(x);
    for (s, sec) in secs.iter().enumerate() {
        let mut put = |k: &str, v: f32| p.fx.push((format!("{sec}{k}"), v));
        let src = |x: usize, off: usize| bit(x, off, 2) as usize == s;
        // MOD 1: Nord Panning, Tremolo, Ring Mod, Wah, A-Wah 1, A-Wah 2
        // -> KV 0 Trem, 1 AutoPan, 2 Ring, 3 Wah, 4 A-Wah, 5 Pump
        put("Mod1On", (bit(0x10b, 3, 1) != 0 && src(0x10b, 4)) as u8 as f32);
        put("Mod1Type", [1.0, 0.0, 2.0, 3.0, 4.0, 4.0][(bit(0x10b, 6, 3) as usize).min(5)]);
        put("Mod1Rate", rate(n7(0x10c, 2)));
        put("Mod1Amount", n7(0x110, 1));
        // MOD 2: Nord Phaser 1/2, Flanger, Vibe, Chorus 1/2
        // -> KV 0 Chorus, 1 Flanger, 2 Phaser, 3 Vibe, 4 Spin, 5 Ensemble
        put("Mod2On", (bit(0x114, 0, 1) != 0 && src(0x114, 1)) as u8 as f32);
        put("Mod2Type", [2.0, 2.0, 1.0, 3.0, 0.0, 0.0][(bit(0x114, 3, 3) as usize).min(5)]);
        put("Mod2Rate", rate(n7(0x114, 6)));
        put("Mod2Amount", n7(0x115, 5));
        // AMP/EQ: Nord Off, Twin, JC, Small, LP24, HP24 -> KV 0 Small, 1 JC, 2 Twin, 4 LP, 5 HP
        let amp = (bit(0x12a, 0, 3) as usize).min(5);
        put("AmpOn", (bit(0x129, 5, 1) != 0 && amp != 0 && src(0x129, 6)) as u8 as f32);
        put("AmpType", [0.0, 2.0, 1.0, 0.0, 4.0, 5.0][amp]);
        // delay: tempo de 1500 ms a 20 ms (411 ms no meio do botão)
        let t = if version <= 300 { bit(0x11a, 7, 7) } else { bit(0x11a, 0, 7) } as f32;
        let ms = if t <= 64.0 { 1500.0 * (411.0f32 / 1500.0).powf(t / 64.0) } else { 411.0 * (20.0f32 / 411.0).powf((t - 64.0) / 63.0) };
        put("DelayOn", (bit(0x119, 4, 1) != 0 && src(0x119, 5)) as u8 as f32);
        put("DelayTime", ms);
        put("DelayMix", n7(0x121, 3));
        put("DelayFeedback", n7(0x125, 5));
        // compressor e reverb são do painel todo
        put("CompOn", bit(0x139, 2, 1) as f32);
        put("CompAmount", n7(0x139, 3));
        // reverb: Nord Room 1/2, Stage 1/2, Hall 1/2 -> KV Room 1, Stage 2, Hall 4
        put("ReverbOn", bit(0x134, 6, 1) as f32);
        put("ReverbMix", n7(0x135, 3));
        put("ReverbType", [1.0, 1.0, 2.0, 2.0, 4.0, 4.0][(bit(0x134, 7, 3) as usize).min(5)]);
        put("FxLayers", 0.0);
    }
    // Leslie: só no órgão do KV
    p.fx.push(("RotaryOn".into(), (bit(0x10b, 0, 1) != 0 && bit(0x10b, 1, 2) == 0) as u8 as f32));
    p.fx.push(("RotaryFast".into(), bit(0x34, 7, 1) as f32));
    Some(p)
}

/// Faixas das ondas WAVE do Stage 3 (início, fim, família de wavetables do KV mais parecida):
/// harmônicos -> estilo PPG (7), órgão/flautas -> drawbars (4), clarinete/sax -> formantes (2),
/// spectra -> PPG (7), serras/quadradas -> serra com filtro (6), pianos/DX/clavinet -> 6,
/// sinos/barras/marimba -> metálica (5). As ondas do Nord não vêm junto: é a mais parecida.
const NS3_WAVE_GROUPS: [(u32, u32, u32); 7] = [(0, 6, 7), (7, 11, 4), (12, 15, 2), (16, 22, 7), (23, 26, 6), (27, 38, 6), (39, 45, 5)];

/// Synth de um painel do Stage 3 nos parâmetros do synth do KV. `at(x)` é o endereço em bits
/// do byte x do painel. Endereços conferidos com Chris55/ns3-program-viewer (só consultado).
fn ns3_synth_kv(b: &[u8], at: &dyn Fn(usize) -> usize) -> Vec<(&'static str, f32)> {
    let f = |x: usize, off: usize, n: usize| bits(b, at(x) + off, n);
    let n7 = |x: usize, off: usize| f(x, off, 7) as f32 / 127.0;
    let mut v: Vec<(&'static str, f32)> = Vec::new();
    // oscilador: Classic, Wave, Formant, Super, Sample
    let osc_type = f(0x8d, 6, 3);
    match osc_type {
        1 | 2 => {
            let w = if osc_type == 1 { f(0x8e, 4, 6) } else { f(0x8e, 6, 4) };
            let table = if osc_type == 2 {
                // vogais (Aaa, Eee, Iii, Ooo, Uuu, Yyy, AO, AE, OE) na família de formantes
                2 * 8 + (w.min(8) * 8 / 9)
            } else {
                let &(a, z, fam) = NS3_WAVE_GROUPS.iter().find(|g| w <= g.1).unwrap_or(&NS3_WAVE_GROUPS[6]);
                let w = w.clamp(a, z);
                fam * 8 + ((w - a) * 8 / (z - a + 1)).min(7)
            };
            v.push(("OscMode", 1.0));
            v.push(("Wavetable", table as f32));
        }
        3 => {
            v.push(("OscMode", 0.0));
            v.push(("Waveform", 1.0));
        }
        _ => {
            // Classic: Sine, Triangle, Saw, Square, Pulse 33, Pulse 10, ESaw, ESquare
            // -> KV 0 Saw, 1 SuperSaw, 2 Pulse, 3 Triangle, 4 Sine, 5 ESaw, 6 ESquare (MISC)
            // (a amostra também usa o filtro)
            let w = [4.0, 3.0, 0.0, 2.0, 2.0, 2.0, 5.0, 6.0][(f(0x8e, 7, 3) as usize).min(7)];
            v.push(("OscMode", 0.0));
            v.push(("Waveform", w));
        }
    }
    v.push(("OscCtrl", n7(0x90, 5)));
    // oitava do painel do synth (0x56, 4 bits, 6 = 0)
    v.push(("Pitch", ((f(0x56, 4, 4) as i32 - 6) * 12).clamp(-24, 24) as f32));
    // botões duplos (0..120, 60 = 0): à esquerda quantidade do LFO, à direita do envelope de modulação
    let dual = |x: usize, off: usize| {
        let d = f(x, off, 7).min(120) as f32;
        (((60.0 - d) / 60.0).max(0.0), ((d - 60.0) / 60.0).max(0.0))
    };
    let (osc_lfo, osc_env) = dual(0x94, 4);
    let (flt_lfo, flt_env) = dual(0xa4, 3);
    v.push(("OscEnvAmount", osc_env));
    // filtro: LP12, LP24, Mini Moog, LP+HP, BP24, HP24 (mesma ordem do Stage 4)
    let ftype = (f(0x98, 3, 3) as usize).min(5);
    v.push(("FilterOn", 1.0));
    v.push(("FilterType", [0.0, 1.0, 2.0, 1.0, 3.0, 4.0][ftype]));
    v.push(("Cutoff", curve(&CUTOFF_HZ, f(0x98, 6, 7)).clamp(20.0, 20000.0)));
    let res_raw = f(0x9c, 5, 7);
    if ftype == 3 {
        v.push(("Resonance", 0.0));
        v.push(("HpCutoff", curve(&CUTOFF_HZ, res_raw).clamp(20.0, 4000.0)));
    } else {
        v.push(("Resonance", res_raw as f32 / 127.0));
        v.push(("HpCutoff", 10.0));
    }
    v.push(("FilterEnv", flt_env));
    // LFO: o do filtro vale mais; sem ele, o do oscilador (OSC CTRL)
    let (dest, amt) = if flt_lfo > 0.0 { (0.0, flt_lfo) } else if osc_lfo > 0.0 { (2.0, osc_lfo) } else { (3.0, 0.0) };
    v.push(("LfoDest", dest));
    v.push(("LfoAmount", amt));
    // Triangle, Saw, Neg Saw, Square, S/H -> KV tri 0, desce 4, sobe 1, quadrada 2, S/H 3
    v.push(("LfoShape", [0.0, 4.0, 1.0, 2.0, 3.0][(f(0x86, 5, 3) as usize).min(4)]));
    v.push(("LfoRate", curve(&LFO_HZ, f(0x87, 1, 7)).clamp(0.05, 20.0)));
    // envelope do volume (decaimento 127 = segura)
    let (a, d, r) = (f(0xa5, 6, 7), f(0xa6, 5, 7), f(0xa7, 4, 7));
    v.push(("Attack", (curve(&ATTACK_MS, a) / 1000.0).min(10.0)));
    if d >= 127 {
        v.push(("Decay", 45.0));
        v.push(("Sustain", 1.0));
    } else {
        v.push(("Decay", (curve(&DECAY_MS, d) / 1000.0).min(45.0)));
        v.push(("Sustain", 0.0));
    }
    v.push(("Release", (curve(&DECAY_MS, r) / 1000.0).min(10.0)));
    // envelope de modulação -> envelope do filtro
    let (fa, fd, fr) = (f(0x8b, 0, 7), f(0x8b, 7, 7), f(0x8c, 6, 7));
    v.push(("FEnvOn", 1.0));
    v.push(("FEnvAttack", (curve(&ATTACK_MS, fa) / 1000.0).min(10.0)));
    if fd >= 127 {
        v.push(("FEnvDecay", 45.0));
        v.push(("FEnvSustain", 1.0));
    } else {
        v.push(("FEnvDecay", (curve(&DECAY_MS, fd) / 1000.0).min(45.0)));
        v.push(("FEnvSustain", 0.0));
    }
    v.push(("FEnvRelease", (curve(&DECAY_MS, fr) / 1000.0).min(10.0)));
    // vozes: Poly, Legato, Mono -> KV 0 Poly, 2 Legato, 1 Mono
    v.push(("VoiceMode", [0.0, 2.0, 1.0][(f(0x84, 7, 2) as usize).min(2)]));
    v.push(("Glide", n7(0x84, 9)));
    let uni = f(0x86, 0, 2) as usize;
    v.push(("Unison", uni as f32));
    v.push(("UniDetune", NORD_UNI_DETUNE[uni.min(3)]));
    // vibrato: Off, Delay 1-3, Wheel, AT -> KV 0, DLY 2, roda 3, A.T. 4
    v.push(("VibMode", [0.0, 2.0, 2.0, 2.0, 3.0, 4.0][(f(0x86, 2, 3) as usize).min(5)]));
    // arpejador: liga, Up/Down/Up-Down/Random (os mesmos do KV), oitavas 1-4, velocidade
    let arp_on = f(0x80, 1, 1) != 0;
    v.push(("ArpMode", if arp_on { 1.0 + f(0x80, 5, 2) as f32 } else { 0.0 }));
    v.push(("ArpRange", 1.0 + f(0x80, 3, 2) as f32));
    v.push(("ArpSyncMode", 0.0));
    // velocidade 0..127 -> 30..300 do KV (aproximado, como no Stage 4)
    v.push(("ArpRate", 30.0 + f(0x81, 0, 7) as f32 * 270.0 / 127.0));
    v
}

/// Programa do Stage 4, do Stage 3 ou dos outros teclados (nordoutros.rs).
pub fn parse_program(b: &[u8]) -> Option<Ns4Program> {
    let mut p = parse_ns4p(b).or_else(|| parse_ns3f(b)).or_else(|| crate::nordoutros::parse(b))?;
    // a oitava do programa anterior não pode ficar: quem não lê a sua volta para 0
    for k in ["PianoOctave", "OrganOctave"] {
        if !p.fx.iter().any(|x| x.0 == k) {
            p.fx.push((k.into(), 0.0));
        }
    }
    Some(p)
}

const PIANO_TYPES: [&str; 6] = ["Grand", "Upright", "Electric", "Clav", "Digital", "Misc"];

// ------------------------------------------------------------------ catálogo

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Piano,
    Sample,
    Program,
    Archive,
    /// SoundFont, Decent Sampler, WAV/FLAC: piano ou synth conforme o nome
    Other,
}

fn ext_of(name: &str) -> String {
    Path::new(name).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

fn kind_of(p: &Path) -> Option<Kind> {
    let e = ext_of(&p.to_string_lossy());
    match e.as_str() {
        "npno" | "sfz" => Some(Kind::Piano),
        "nsmp4" | "nsmp3" | "nsmp" => Some(Kind::Sample),
        "sf2" | "dspreset" | "wav" | "flac" => Some(Kind::Other),
        x if PROGRAMS.contains(&x) => Some(Kind::Program),
        x if ARCHIVES.contains(&x) => Some(Kind::Archive),
        _ => None,
    }
}

#[derive(Debug, Clone, Default)]
pub struct Sound {
    pub nome: String,
    pub cat: String,
    pub path: String,
    /// pasta ou backup de onde veio
    pub origem: String,
}

#[derive(Debug, Clone, Default)]
pub struct Program {
    pub nome: String,
    pub cat: String,
    pub origem: String,
    /// pianos e amostras que o programa usa (caminhos que o motor abre); vazio = não se sabe
    pub pianos: Vec<String>,
    pub amostras: Vec<String>,
    /// nomes dos timbres que o programa pede e não estão na pasta (o painel usa a modelagem)
    pub faltando: Vec<String>,
    /// programa do Stage 4 lido por dentro (seções, camadas, órgão)
    pub ns4: Option<Ns4Program>,
    /// tipo do piano A quando o arquivo não está na pasta (para escolher o modelo)
    pub piano_cat: String,
}

#[derive(Debug, Clone, Default)]
pub struct Pack {
    pub nome: String,
    pub path: String,
    pub pianos: usize,
    pub amostras: usize,
    pub programas: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Catalog {
    pub pasta: String,
    pub pianos: Vec<Sound>,
    pub amostras: Vec<Sound>,
    pub programas: Vec<Program>,
    pub pacotes: Vec<Pack>,
    pub erros: Vec<String>,
}

/// Nome do timbre sem tamanho/versão no fim: "EP1 Deep Timbre Lrg 6.1" -> "EP1 Deep Timbre Lrg".
pub fn display_name(stem: &str) -> String {
    let mut words: Vec<&str> = stem.split_whitespace().collect();
    if let Some(last) = words.last() {
        if last.contains('.') && last.chars().all(|c| c.is_ascii_digit() || c == '.') {
            words.pop();
        } else if let Some(sz) = ["XL", "Lrg", "Med", "Sml"].iter().find(|s| last.starts_with(**s)) {
            let rest = &last[sz.len()..];
            if !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit() || c == '.') {
                let n = words.len();
                words[n - 1] = sz;
            }
        }
    }
    words.join(" ")
}

/// Chave para achar o mesmo som em outro tamanho/versão (como o Nord Sound Manager faz).
pub fn match_key(stem: &str) -> String {
    let mut words: Vec<String> = display_name(stem).split_whitespace().map(|w| w.to_lowercase()).collect();
    if words.last().is_some_and(|w| ["xl", "lrg", "med", "sml"].contains(&w.as_str())) {
        words.pop();
    }
    words.join(" ")
}

pub(crate) fn stem_of(name: &str) -> String {
    Path::new(name).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

/// Tipo do piano pelo nome das pastas/arquivo ou, se não der, pelo cabeçalho do .npno.
pub(crate) fn piano_category(text: &str, header: &[u8]) -> String {
    let t = text.to_lowercase();
    let has = |k: &str| t.contains(k);
    let by_text = if has("upright") {
        Some("Upright")
    } else if has("clav") {
        Some("Clav")
    } else if has("electric") || has("epiano") || has("e-piano") || has("wurli") || has("rhodes") || has("cp80")
        || has("cp70") || has("cp-80") || has("cp-70") || has("egrand") || has("suitcase") || has("ep1") || has("ep2")
        || has("ep3") || has("ep4") || has("ep5")
    {
        Some("Electric")
    } else if has("digital") || has("dx7") {
        Some("Digital")
    } else if has("grand") || has("steinway") || has("concert") || has("bösendorfer") || has("bosendorfer") {
        Some("Grand")
    } else {
        None
    };
    if let Some(c) = by_text {
        return c.into();
    }
    if header.len() >= 14 && &header[0..4] == b"CBIN" && &header[8..12] == b"npno" {
        return match le16(header, 12) {
            0 => "Grand",
            1 => "Upright",
            2 => "Electric",
            3 => "Clav",
            4 => "Digital",
            _ => "Misc",
        }
        .into();
    }
    if t.ends_with(".sfz") { "SFZ" } else { "Misc" }.into()
}

/// Fonte de outro formato com cara de piano (pelo nome do arquivo e das pastas)?
fn looks_like_piano(rel: &str) -> bool {
    let t = rel.to_lowercase();
    ["piano", "grand", "upright", "rhodes", "wurli", "epiano", "e-piano", "clav", "steinway", "bosendorfer", "cp70", "cp80", "cp-70", "cp-80", "suitcase"]
        .iter()
        .any(|k| t.contains(k))
}

const OTHER_FORMATS: [&str; 3] = ["sfz", "dspreset", "sf2"];

/// Nome dentro do .nsmp (bloco `\0hdr`), se houver.
fn nsmp_name(b: &[u8]) -> Option<String> {
    if b.len() < 0x3C || &b[0x2C..0x30] != b"NSMP" {
        return None;
    }
    let mut p = 0x3C;
    while p + 12 <= b.len() {
        let len = u32::from_be_bytes([b[p + 8], b[p + 9], b[p + 10], b[p + 11]]) as usize;
        if &b[p..p + 4] == b"\0hdr" {
            let pl = b.get(p + 12..(p + 12 + len).min(b.len()))?;
            if pl.len() >= 42 {
                let s = &pl[10..42];
                let end = s.iter().position(|&c| c == 0).unwrap_or(s.len());
                let n = String::from_utf8_lossy(&s[..end]).trim().to_string();
                return (!n.is_empty()).then_some(n);
            }
            return None;
        }
        p = p.checked_add(12 + len)?;
    }
    None
}

/// Categoria pela pasta: "Sample/Strings/x.nsmp4" -> "Strings".
fn folder_cat(rel: &str) -> String {
    let parts: Vec<&str> = rel.split(['/', '\\']).collect();
    if parts.len() < 2 {
        return String::new();
    }
    let skip = ["nord", "nova pasta", "sample", "samples", "samp lib", "piano", "pianos", "program", "programs"];
    parts[..parts.len() - 1]
        .iter()
        .rev()
        .find(|p| !p.is_empty() && !skip.contains(&p.to_lowercase().as_str()))
        .map(|s| s.to_string())
        .unwrap_or_default()
}

fn read_prefix(path: &Path, n: usize) -> Vec<u8> {
    let mut buf = Vec::new();
    if let Ok(f) = File::open(path) {
        let _ = f.take(n as u64).read_to_end(&mut buf);
    }
    buf
}

/// `meta.xml` dos pacotes: programa -> timbres que ele usa.
pub(crate) fn bundle_deps(xml: &str) -> Vec<(String, Vec<String>)> {
    let mut out = Vec::new();
    for part in xml.split("<file ").skip(1) {
        let tag = part.split('>').next().unwrap_or("");
        let attr = |k: &str| -> Option<String> {
            let key = format!("{k}=\"");
            let i = tag.find(&key)? + key.len();
            let j = tag[i..].find('"')? + i;
            Some(xml_unescape(&tag[i..j]))
        };
        let Some(name) = attr("name") else { continue };
        let n: usize = attr("depCnt").and_then(|v| v.parse().ok()).unwrap_or(0);
        let deps = (0..n.min(64)).filter_map(|k| attr(&format!("dep{k}"))).collect();
        out.push((name, deps));
    }
    out
}

fn xml_unescape(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

struct Walk<'a> {
    root: &'a Path,
    cat: Catalog,
    /// programas e os timbres que pedem (resolvidos no fim, quando o catálogo está completo)
    pending: Vec<(Program, Vec<String>, String)>,
    /// bytes de cada programa pendente (para ler os do Stage 4 por dentro)
    pending_bytes: Vec<Vec<u8>>,
    /// backup/pacote de cada programa pendente ("" = arquivo solto)
    pending_base: Vec<String>,
}

impl Walk<'_> {
    fn rel(&self, p: &Path) -> String {
        p.strip_prefix(self.root).unwrap_or(p).to_string_lossy().replace('\\', "/")
    }

    fn dir(&mut self, d: &Path, depth: u32) {
        let Ok(rd) = std::fs::read_dir(d) else {
            self.cat.erros.push(format!("não deu para ler {}", d.display()));
            return;
        };
        let mut list: Vec<_> = rd.flatten().collect();
        list.sort_by_key(|e| e.file_name());
        // WAV/FLAC: uma pasta com 3 ou mais amostras com a nota no nome vira um instrumento; soltos
        // só entram em pastas pequenas e que não são de outro instrumento (SFZ, Decent Sampler,
        // amostras de uma biblioteca, IRs do reverb)
        let has_format = |dir: &Path, fmts: &[&str]| {
            std::fs::read_dir(dir).map(|rd| rd.flatten().any(|e| fmts.contains(&ext_of(&e.file_name().to_string_lossy()).as_str()))).unwrap_or(false)
        };
        let dname = d.file_name().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        let audio: Vec<PathBuf> = list
            .iter()
            .map(|e| e.path())
            .filter(|p| crate::fontes::AUDIO_EXT.contains(&ext_of(&p.to_string_lossy()).as_str()))
            .collect();
        let owned = has_format(d, &OTHER_FORMATS) || d.parent().is_some_and(|p| has_format(p, &["sfz", "dspreset"])) || dname.starts_with("ir") || dname == "samples";
        let mut skip_audio = owned || audio.len() > 12;
        if !audio.is_empty() && !owned && crate::fontes::is_sample_folder(d) {
            self.other(d);
            skip_audio = true;
        }
        for e in list {
            let p = e.path();
            let hidden = e.file_name().to_string_lossy().starts_with('.');
            let Ok(t) = e.file_type() else { continue };
            if t.is_dir() {
                if depth < 16 && !hidden {
                    self.dir(&p, depth + 1);
                }
            } else if t.is_file() && !hidden {
                if skip_audio && crate::fontes::AUDIO_EXT.contains(&ext_of(&p.to_string_lossy()).as_str()) {
                    continue;
                }
                self.file(&p);
            }
        }
    }

    /// SoundFont, Decent Sampler, WAV/FLAC ou pasta de amostras: no piano se o nome for de piano,
    /// senão nas amostras do synth.
    fn other(&mut self, p: &Path) {
        let rel = self.rel(p);
        let path = p.to_string_lossy().replace('\\', "/");
        let stem = if p.is_dir() { p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default() } else { stem_of(&rel) };
        let origem = Path::new(&rel).parent().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
        if looks_like_piano(&rel) {
            self.cat.pianos.push(Sound { nome: stem, cat: piano_category(&rel, &[]), path, origem });
        } else {
            let cat = folder_cat(&rel);
            self.cat.amostras.push(Sound { nome: stem, cat: if cat.is_empty() { "Outras fontes".into() } else { cat }, path, origem });
        }
    }

    fn file(&mut self, p: &Path) {
        let Some(kind) = kind_of(p) else { return };
        let rel = self.rel(p);
        let path = p.to_string_lossy().replace('\\', "/");
        let stem = stem_of(&rel);
        let origem = Path::new(&rel).parent().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
        match kind {
            Kind::Piano => {
                let head = read_prefix(p, 64);
                self.cat.pianos.push(Sound {
                    nome: display_name(&stem),
                    cat: piano_category(&rel, &head),
                    path,
                    origem,
                });
            }
            Kind::Sample => {
                let head = read_prefix(p, 4096);
                self.cat.amostras.push(Sound {
                    nome: nsmp_name(&head).unwrap_or_else(|| display_name(&stem)),
                    cat: folder_cat(&rel),
                    path,
                    origem,
                });
            }
            Kind::Program => {
                let prog = Program { nome: stem, cat: folder_cat(&rel), origem, ..Default::default() };
                self.pending.push((prog, Vec::new(), String::new()));
                self.pending_bytes.push(read_prefix(p, 1024));
                self.pending_base.push(String::new());
            }
            Kind::Archive => self.archive(p, &rel),
            Kind::Other => self.other(p),
        }
    }

    fn archive(&mut self, p: &Path, rel: &str) {
        let entries = match zip_entries(p) {
            Ok(e) => e,
            Err(e) => {
                self.cat.erros.push(format!("{rel}: {e}"));
                return;
            }
        };
        let base = p.to_string_lossy().replace('\\', "/");
        let nome = stem_of(rel);
        let mut pack = Pack { nome: nome.clone(), path: base.clone(), ..Default::default() };
        let mut meta = None;
        for e in &entries {
            let full = format!("{base}{SEP}{}", e.name);
            let stem = stem_of(&e.name);
            let ext = ext_of(&e.name);
            if e.name.eq_ignore_ascii_case("meta.xml") {
                meta = read_entry(p, e, Some(4 << 20)).ok();
                continue;
            }
            match kind_of(Path::new(&e.name)) {
                Some(Kind::Piano) if ext == "npno" => {
                    let head = read_entry(p, e, Some(64)).unwrap_or_default();
                    pack.pianos += 1;
                    self.cat.pianos.push(Sound {
                        nome: display_name(&stem),
                        cat: piano_category(&e.name, &head),
                        path: full,
                        origem: nome.clone(),
                    });
                }
                Some(Kind::Sample) => {
                    let head = read_entry(p, e, Some(4096)).unwrap_or_default();
                    pack.amostras += 1;
                    self.cat.amostras.push(Sound {
                        nome: nsmp_name(&head).unwrap_or_else(|| display_name(&stem)),
                        cat: folder_cat(&e.name),
                        path: full,
                        origem: nome.clone(),
                    });
                }
                Some(Kind::Program) => {
                    pack.programas += 1;
                    let prog = Program { nome: stem, cat: folder_cat(&e.name), origem: nome.clone(), ..Default::default() };
                    self.pending.push((prog, Vec::new(), e.name.clone()));
                    self.pending_bytes.push(read_entry(p, e, Some(1024)).unwrap_or_default());
                    self.pending_base.push(base.clone());
                }
                _ => {}
            }
        }
        // pacotes: o meta.xml diz que piano/amostras cada programa usa
        if let Some(xml) = meta {
            let xml = String::from_utf8_lossy(&xml);
            let deps = bundle_deps(&xml);
            let start = self.pending.len() - pack.programas;
            for (prog, d, entry) in self.pending[start..].iter_mut() {
                if let Some((_, list)) = deps.iter().find(|(n, _)| n.eq_ignore_ascii_case(entry)) {
                    *d = list
                        .iter()
                        .map(|x| {
                            if entries.iter().any(|e| e.name.eq_ignore_ascii_case(x)) {
                                format!("{base}{SEP}{x}")
                            } else {
                                x.clone()
                            }
                        })
                        .collect();
                }
                let _ = prog;
            }
        }
        self.cat.pacotes.push(pack);
    }

    /// Liga cada programa aos timbres. Programas lidos por dentro: pelo hash do nome guardado no
    /// programa (o do mesmo backup/pacote primeiro). Os que não foram lidos, e o timbre que não
    /// está na pasta: pela lista do `meta.xml`, achando o mesmo som em outro tamanho/versão em
    /// qualquer lugar da pasta.
    fn resolve(&mut self) {
        use std::collections::HashMap;
        let index = |list: &[Sound]| {
            let mut m: HashMap<u32, Vec<String>> = HashMap::new();
            for s in list {
                let st = stem_of(split(&s.path).1.unwrap_or(&s.path));
                for h in [name_hash(&st), name_hash(&st.to_ascii_uppercase())] {
                    let v = m.entry(h).or_default();
                    if !v.contains(&s.path) {
                        v.push(s.path.clone());
                    }
                }
            }
            m
        };
        let (pi, si) = (index(&self.cat.pianos), index(&self.cat.amostras));
        let pick = |m: &HashMap<u32, Vec<String>>, h: u32, base: &str| -> Option<String> {
            let v = m.get(&h)?;
            let same = v.iter().find(|p| !base.is_empty() && p.starts_with(&format!("{base}{SEP}")));
            Some(same.unwrap_or(&v[0]).clone())
        };
        let pending = std::mem::take(&mut self.pending);
        let bytes = std::mem::take(&mut self.pending_bytes);
        let bases = std::mem::take(&mut self.pending_base);
        for (((mut prog, deps, _), b), base) in pending.into_iter().zip(bytes).zip(bases) {
            // timbre da lista do pacote: o próprio arquivo, ou o mesmo som em outro tamanho/versão
            let da_lista = |d: &str| -> Option<String> {
                if d.contains(SEP) {
                    return Some(d.to_string());
                }
                let list = if ext_of(d) == "npno" { &self.cat.pianos } else { &self.cat.amostras };
                let key = match_key(&stem_of(d));
                list.iter().find(|s| match_key(&stem_of(split(&s.path).1.unwrap_or(&s.path))) == key).map(|s| s.path.clone())
            };
            if let Some(ns4) = parse_program(&b) {
                // o timbre que o número pede não está na pasta: o meta.xml do pacote diz o nome
                // (um timbre só desse tipo na lista: é ele, mesmo com o nome trocado)
                let pelo_pacote = |h: u32, ext: &str| -> Option<&String> {
                    let do_tipo: Vec<&String> = deps.iter().filter(|d| ext_of(d).starts_with(ext)).collect();
                    do_tipo.iter().find(|d| name_hash(&stem_of(d)) == h).or(if do_tipo.len() == 1 { do_tipo.first() } else { None }).copied()
                };
                // uma entrada por camada ("" = camada sem arquivo), na ordem A, B (, C)
                for (on, cat, h) in ns4.piano {
                    let dep = if on && h != 0 { pelo_pacote(h, "npno") } else { None };
                    let f = if on && h != 0 { pick(&pi, h, &base).or_else(|| da_lista(dep?)) } else { None };
                    if on && f.is_none() {
                        prog.faltando.push(dep.map_or_else(|| format!("piano {}", PIANO_TYPES[(cat as usize).min(5)]), |d| display_name(&stem_of(d))));
                    }
                    prog.pianos.push(f.unwrap_or_default());
                }
                if ns4.piano[0].0 {
                    prog.piano_cat = PIANO_TYPES[(ns4.piano[0].1 as usize).min(5)].into();
                }
                for (on, h) in ns4.synth {
                    let dep = if on && h != 0 { pelo_pacote(h, "nsmp") } else { None };
                    let f = if on && h != 0 { pick(&si, h, &base).or_else(|| da_lista(dep?)) } else { None };
                    if on && h != 0 && f.is_none() {
                        prog.faltando.push(dep.map_or_else(|| "amostra do synth".to_string(), |d| display_name(&stem_of(d))));
                    }
                    prog.amostras.push(f.unwrap_or_default());
                }
                prog.ns4 = Some(ns4);
                self.cat.programas.push(prog);
                continue;
            }
            for d in deps {
                let ext = ext_of(&d);
                let is_piano = ext == "npno";
                let is_sample = ext.starts_with("nsmp");
                if !is_piano && !is_sample {
                    continue;
                }
                let found = da_lista(&d);
                match (found, is_piano) {
                    (Some(f), true) => prog.pianos.push(f),
                    (Some(f), false) => prog.amostras.push(f),
                    (None, _) => prog.faltando.push(display_name(&stem_of(&d))),
                }
                if is_piano && prog.piano_cat.is_empty() {
                    prog.piano_cat = piano_category(&d, &[]);
                }
            }
            self.cat.programas.push(prog);
        }
    }
}

/// Lê a pasta inteira (arquivos soltos primeiro, depois o que está dentro dos backups/pacotes).
/// O mesmo timbre em mais de um lugar aparece uma vez só (fica o arquivo solto).
pub fn scan(root: &Path) -> Catalog {
    let mut w = Walk {
        root,
        cat: Catalog { pasta: root.to_string_lossy().replace('\\', "/"), ..Default::default() },
        pending: Vec::new(),
        pending_bytes: Vec::new(),
        pending_base: Vec::new(),
    };
    if root.is_dir() {
        w.dir(root, 0);
    } else if root.is_file() {
        // um backup ou pacote escolhido sozinho
        w.file(root);
    } else {
        w.cat.erros.push(format!("pasta não encontrada: {}", root.display()));
    }
    for list in [&mut w.cat.pianos, &mut w.cat.amostras] {
        // soltos antes dos que estão em backups
        list.sort_by_key(|s| s.path.contains(SEP));
        let mut seen = std::collections::HashSet::new();
        // só os timbres da Nord (.npno, .nsmp) repetem de um backup para outro; SFZ e pastas de
        // amostras de bibliotecas diferentes podem ter o mesmo nome (ex. "Piano.sfz") e ficam todos
        list.retain(|s| {
            let nome = split(&s.path).1.unwrap_or(&s.path);
            let ext = ext_of(nome);
            let chave = if ext == "npno" || ext.starts_with("nsmp") { stem_of(nome).to_lowercase() } else { s.path.to_lowercase() };
            seen.insert(chave)
        });
        list.sort_by(|a, b| (cat_order(&a.cat), a.cat.to_lowercase(), a.nome.to_lowercase()).cmp(&(cat_order(&b.cat), b.cat.to_lowercase(), b.nome.to_lowercase())));
    }
    w.resolve();
    w.cat
}

fn cat_order(c: &str) -> u8 {
    match c {
        "Grand" => 0,
        "Upright" => 1,
        "Electric" => 2,
        "Clav" => 3,
        "Digital" => 4,
        "Misc" => 5,
        "SFZ" => 6,
        _ => 7,
    }
}

// ------------------------------------------------------------------ JSON

fn js(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 0x20 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
    o
}

fn js_list(v: &[String]) -> String {
    format!("[{}]", v.iter().map(|s| js(s)).collect::<Vec<_>>().join(", "))
}

fn sound_json(s: &Sound) -> String {
    format!("{{\"nome\": {}, \"cat\": {}, \"path\": {}, \"origem\": {}}}", js(&s.nome), js(&s.cat), js(&s.path), js(&s.origem))
}

impl Catalog {
    /// JSON que o script do painel lê (`kvnord\catalogo.json`).
    pub fn to_json(&self, token: &str) -> String {
        let mut o = String::new();
        o.push_str("{\n");
        o.push_str(&format!("\"token\": {},\n\"pasta\": {},\n", js(token), js(&self.pasta)));
        let list = |v: &[Sound]| v.iter().map(sound_json).collect::<Vec<_>>().join(",\n  ");
        o.push_str(&format!("\"pianos\": [\n  {}\n],\n", list(&self.pianos)));
        o.push_str(&format!("\"amostras\": [\n  {}\n],\n", list(&self.amostras)));
        let progs: Vec<String> = self
            .programas
            .iter()
            .map(|p| {
                let ns4 = match &p.ns4 {
                    None => "{}".to_string(),
                    Some(n) => {
                        let b = |x: bool| if x { 1 } else { 0 };
                        let org: Vec<String> = n
                            .organ
                            .iter()
                            .map(|o| {
                                format!(
                                    "{{\"on\": {}, \"model\": {}, \"db\": [{}], \"vib\": {}, \"perc\": [{}]}}",
                                    b(o.on),
                                    o.model,
                                    o.drawbars.iter().map(|d| d.to_string()).collect::<Vec<_>>().join(", "),
                                    b(o.vib),
                                    o.perc.iter().map(|&x| b(x).to_string()).collect::<Vec<_>>().join(", ")
                                )
                            })
                            .collect();
                        let synv: Vec<String> = n
                            .synth_kv
                            .iter()
                            .map(|l| format!("{{{}}}", l.iter().map(|(k, v)| format!("\"{k}\": {v}")).collect::<Vec<_>>().join(", ")))
                            .collect();
                        let lv = n.levels.iter().map(|x| format!("{x:.3}")).collect::<Vec<_>>().join(", ");
                        let fx = n.fx.iter().map(|(k, v)| format!("{}: {v}", js(k))).collect::<Vec<_>>().join(", ");
                        format!(
                            "{{\"secoes\": [{}, {}, {}], \"pno\": [{}, {}], \"syn\": [{}, {}, {}], \"org\": [{}], \"synv\": [{}], \"niveis\": [{}], \"fx\": {{{}}}, \"somNaAmostra\": {}}}",
                            b(n.pno_on),
                            b(n.syn_on),
                            b(n.org_on),
                            b(n.piano[0].0),
                            b(n.piano[1].0),
                            b(n.synth[0].0),
                            b(n.synth[1].0),
                            b(n.synth[2].0),
                            org.join(", "),
                            synv.join(", "),
                            lv,
                            fx,
                            b(n.som_na_amostra)
                        )
                    }
                };
                format!(
                    "{{\"nome\": {}, \"cat\": {}, \"origem\": {}, \"pianos\": {}, \"amostras\": {}, \"faltando\": {}, \"pianoCat\": {}, \"ns4\": {}}}",
                    js(&p.nome),
                    js(&p.cat),
                    js(&p.origem),
                    js_list(&p.pianos),
                    js_list(&p.amostras),
                    js_list(&p.faltando),
                    js(&p.piano_cat),
                    ns4
                )
            })
            .collect();
        o.push_str(&format!("\"programas\": [\n  {}\n],\n", progs.join(",\n  ")));
        let packs: Vec<String> = self
            .pacotes
            .iter()
            .map(|p| {
                format!(
                    "{{\"nome\": {}, \"path\": {}, \"pianos\": {}, \"amostras\": {}, \"programas\": {}}}",
                    js(&p.nome),
                    js(&p.path),
                    p.pianos,
                    p.amostras,
                    p.programas
                )
            })
            .collect();
        o.push_str(&format!("\"pacotes\": [\n  {}\n],\n", packs.join(",\n  ")));
        o.push_str(&format!("\"erros\": {}\n}}\n", js_list(&self.erros)));
        o
    }
}

/// Pedido do painel: "SCAN|token|pasta" (pasta vazia = procura a pasta NORD sozinho).
/// Grava `catalogo.json` em `out_dir` (primeiro num arquivo temporário, depois troca de nome,
/// para o painel nunca ler um catálogo pela metade).
pub fn scan_request(req: &str, out_dir: &Path) {
    let mut parts = req.splitn(3, '|');
    let _ = parts.next();
    let token = parts.next().unwrap_or("").to_string();
    let folder = parts.next().unwrap_or("").trim().to_string();
    let root = if folder.is_empty() { find_nord_folder() } else { Some(PathBuf::from(&folder)) };
    let mut cat = match root {
        Some(r) => scan(&r),
        None => Catalog {
            erros: vec!["pasta NORD não encontrada: escolha com o botão PASTA NORD".into()],
            ..Default::default()
        },
    };
    // outras fontes (SoundFont, Decent Sampler, SFZ, WAV/FLAC) em C:\KV\Biblioteca\Fontes
    let fontes_dir = crate::paths::biblioteca().map(|b| b.join("Fontes")).unwrap_or_else(|| PathBuf::from("/nao/existe"));
    let fontes = fontes_dir.as_path();
    if fontes.is_dir() {
        let extra = scan(fontes);
        cat.pianos.extend(extra.pianos);
        cat.amostras.extend(extra.amostras);
        cat.erros.extend(extra.erros);
    }
    let _ = std::fs::create_dir_all(out_dir);
    let tmp = out_dir.join("catalogo.tmp");
    if std::fs::write(&tmp, cat.to_json(&token)).is_ok() {
        let _ = std::fs::rename(&tmp, out_dir.join("catalogo.json"));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Duas bibliotecas diferentes com um "Piano.sfz" cada: as duas aparecem no catálogo (antes,
    /// só a primeira, porque a repetição era conferida só pelo nome).
    #[test]
    fn sfz_de_bibliotecas_diferentes_com_o_mesmo_nome_aparecem_os_dois() {
        let dir = std::env::temp_dir().join(format!("kv_scan_sfz_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        for lib in ["Grand A", "Grand B"] {
            std::fs::create_dir_all(dir.join(lib)).unwrap();
            std::fs::write(dir.join(lib).join("Piano.sfz"), "<region> sample=a.wav\n").unwrap();
        }
        let cat = scan(&dir);
        let _ = std::fs::remove_dir_all(&dir);
        let sfz: Vec<&Sound> = cat.pianos.iter().chain(&cat.amostras).filter(|s| s.path.ends_with("Piano.sfz")).collect();
        assert_eq!(sfz.len(), 2, "{:?}", sfz.iter().map(|s| &s.path).collect::<Vec<_>>());
    }

    /// O índice do ZIP diz que a entrada tem 4 GB num pacote de poucos bytes: erro, sem tentar
    /// reservar a memória.
    #[test]
    fn entrada_maior_que_o_pacote_da_erro() {
        let dir = std::env::temp_dir().join(format!("kv_zip_grande_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let arq = dir.join("B.ns4b");
        std::fs::write(&arq, stored_zip(&[("a.txt", b"oi")])).unwrap();
        let mut e = zip_entries(&arq).unwrap().remove(0);
        assert_eq!(read_entry(&arq, &e, None).unwrap(), b"oi");
        e.size = u64::from(u32::MAX);
        let erro = read_entry(&arq, &e, None).err().unwrap_or_default();
        e.size = u64::MAX;
        let erro2 = read_entry(&arq, &e, None).err().unwrap_or_default();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(erro.contains("passa do fim"), "{erro}");
        assert!(erro2.contains("passa do fim"), "{erro2}");
    }

    /// ZIP sem compressão (como os backups da Nord).
    pub fn stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut central = Vec::new();
        for (name, data) in entries {
            let off = out.len() as u32;
            out.extend_from_slice(b"PK\x03\x04");
            out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            out.extend_from_slice(&0u32.to_le_bytes()); // crc (não conferido)
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(name.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(data);
            central.extend_from_slice(b"PK\x01\x02");
            central.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            central.extend_from_slice(&0u32.to_le_bytes());
            central.extend_from_slice(&(data.len() as u32).to_le_bytes());
            central.extend_from_slice(&(data.len() as u32).to_le_bytes());
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&[0u8; 12]);
            central.extend_from_slice(&off.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let cd = out.len() as u32;
        out.extend_from_slice(&central);
        out.extend_from_slice(b"PK\x05\x06\0\0\0\0");
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        out.extend_from_slice(&(central.len() as u32).to_le_bytes());
        out.extend_from_slice(&cd.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out
    }

    fn npno_head(kind: u16) -> Vec<u8> {
        let mut h = vec![0u8; 64];
        h[0..4].copy_from_slice(b"CBIN");
        h[8..12].copy_from_slice(b"npno");
        h[12..14].copy_from_slice(&kind.to_le_bytes());
        h
    }

    fn put(b: &mut [u8], at: usize, n: usize, v: u32) {
        for i in 0..n {
            let bit = (v >> (n - 1 - i)) & 1;
            let k = at + i;
            if bit == 1 {
                b[k / 8] |= 0x80 >> (k % 8);
            } else {
                b[k / 8] &= !(0x80 >> (k % 8));
            }
        }
    }

    /// Programa do Stage 4 com piano A (EP1), amostra no synth A e órgão B tocando 888000000.
    pub fn ns4p(piano: &str, sample: &str) -> Vec<u8> {
        let mut f = vec![0u8; 868];
        f[0..4].copy_from_slice(b"CBIN");
        f[8..12].copy_from_slice(b"ns4p");
        let pl = &mut f[48..];
        pl[0] = 0x2C;
        pl[45] = 0x11;
        pl[180] = 0x0C;
        pl[327] = 0x1E;
        put(&mut pl[0..45], 284, 3, 0b111);
        let pno = &mut pl[180..327];
        put(pno, 9, 2, 0b01);
        put(pno, 104 + 18, 3, 2);
        put(pno, 104 + 28, 32, name_hash(piano));
        // efeitos da camada A: MOD 1 Trem, delay ligado (passo 0 = 1500 ms), reverb Hall,
        // EQ com +3 dB de agudos
        let fx = &mut pno[37..92];
        put(fx, 8, 1, 1);
        put(fx, 72, 4, 2);
        put(fx, 144, 7, 12);
        put(fx, 240, 1, 1);
        put(fx, 371, 1, 1);
        put(fx, 405, 3, 4);
        let syn = &mut pl[327..820];
        put(syn, 10, 3, 0b011);
        put(syn, 248 + 8, 1, 0); // camada A: amostra
        put(syn, 248 + 26, 32, name_hash(sample));
        put(syn, 656 + 8, 1, 1); // camada B: oscilador
        // som da camada B: ANALOG triângulo, LP24 a 554 Hz, decaimento "segura", LFO no filtro
        let sd = 1472 + 384;
        put(syn, sd + 10, 2, 0);
        put(syn, sd + 15, 3, 0);
        put(syn, sd + 19, 6, 1);
        put(syn, sd + 218, 3, 1);
        put(syn, sd + 221, 7, 64);
        put(syn, sd + 340, 1, 1);
        put(syn, sd + 195, 7, 0);
        put(syn, sd + 202, 7, 127);
        put(syn, sd + 127, 2, 3);
        put(syn, sd + 63, 6, 0b111_011); // -5 semitons
        put(syn, 18, 7, 100); // volume da camada A
        // camada C: WAVE, categoria Digital (2), onda 3 -> família PPG do KV (7), variação 1;
        // filtro LP+HP com RES 64 (o passa-altas) e UNISON 2
        let sc = 1472 + 2 * 384;
        put(syn, sc + 10, 2, 3);
        put(syn, sc + 15, 3, 2);
        put(syn, sc + 19, 6, 3);
        put(syn, sc + 218, 3, 3);
        put(syn, sc + 252, 7, 64);
        put(syn, 248 + 2 * 408 + 306, 2, 2);
        let org = &mut pl[45..180];
        put(org, 9, 2, 0b10);
        for (i, d) in [8u32, 8, 8, 0, 0, 0, 0, 0, 0].iter().enumerate() {
            put(org, 392 + 40 + i * 19, 4, *d);
        }
        put(org, 392 + 17, 3, 1);
        put(org, 392 + 232, 1, 1);
        put(org, 392 + 233, 4, 0b1100);
        put(org, 80, 1, 1); // Leslie ligada, rápida
        put(org, 81, 2, 3);
        f
    }

    /// Programa do Stage 3 (cabeçalho novo, 592 bytes): painel A com piano e amostra no synth,
    /// painel B com órgão B3 (888000000, percussão); reverb Hall e Leslie rápido no órgão.
    pub fn ns3f(piano: &str, sample: &str) -> Vec<u8> {
        let mut f = vec![0u8; 592];
        f[0..4].copy_from_slice(b"CBIN");
        f[4] = 1;
        f[8..12].copy_from_slice(b"ns3f");
        f[0x14] = 0x30;
        f[0x15] = 0x01;
        let ns3 = |n: &str| (name_hash(n) ^ 0x8000_0000).wrapping_sub(1);
        put(&mut f, 0x31 * 8 + 1, 2, 2); // painéis A e B
        put(&mut f, 0x43 * 8, 1, 1);
        put(&mut f, 0x43 * 8 + 5, 7, 100);
        put(&mut f, 0x48 * 8 + 2, 3, 2); // Electric
        put(&mut f, 0x49 * 8 + 4, 32, ns3(piano));
        put(&mut f, 0x52 * 8, 1, 1);
        put(&mut f, 0x8d * 8 + 6, 3, 4); // oscilador = amostra
        put(&mut f, 0xa5 * 8 + 29, 32, ns3(sample));
        let b = 263;
        put(&mut f, (0xb6 + b) * 8, 1, 1);
        for (i, d) in [8, 8, 8, 0, 0, 0, 0, 0, 0].iter().enumerate() {
            put(&mut f, (0xbe + b) * 8 + i * 19, 4, *d);
        }
        f[0xd3 + b] = 0x08 | 0x04; // percussão, terceira
        put(&mut f, 0x134 * 8 + 6, 1, 1);
        put(&mut f, 0x134 * 8 + 7, 3, 4); // Hall 1
        put(&mut f, 0x10b * 8, 3, 0b100); // Leslie ligado, fonte órgão
        put(&mut f, 0x34 * 8 + 7, 1, 1);
        f
    }

    #[test]
    fn stage3_synth_oscilador() {
        // painel A: Classic Saw, LP24, corte 64 (554 Hz), RES 50, envelope do filtro +50%,
        // volume A 32 (54 ms) D 127 (segura) R 64, Mono, unison 2, arpejo Down 2 oitavas, +1 oitava
        let mut f = ns3f("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0");
        let a = |x: usize| x * 8;
        put(&mut f, a(0x8d) + 6, 3, 0);
        put(&mut f, a(0x8e) + 7, 3, 2);
        put(&mut f, a(0x98) + 3, 3, 1);
        put(&mut f, a(0x98) + 6, 7, 64);
        put(&mut f, a(0x9c) + 5, 7, 50);
        put(&mut f, a(0xa4) + 3, 7, 90);
        put(&mut f, a(0xa5) + 6, 7, 32);
        put(&mut f, a(0xa6) + 5, 7, 127);
        put(&mut f, a(0xa7) + 4, 7, 64);
        put(&mut f, a(0x84) + 7, 2, 2);
        put(&mut f, a(0x86), 2, 2);
        put(&mut f, a(0x80) + 1, 1, 1);
        put(&mut f, a(0x80) + 5, 2, 1);
        put(&mut f, a(0x80) + 3, 2, 1);
        put(&mut f, a(0x56) + 4, 4, 7);
        // painel B: WAVE "Wave Marimba" (44) -> família metálica
        put(&mut f, (0x8d + 263) * 8 + 6, 3, 1);
        put(&mut f, (0x8e + 263) * 8 + 4, 6, 44);
        let p = parse_ns3f(&f).unwrap();
        let get = |l: usize, k: &str| p.synth_kv[l].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
        assert_eq!(get(0, "OscMode"), 0.0);
        assert_eq!(get(0, "Waveform"), 0.0);
        assert_eq!(get(0, "FilterType"), 1.0);
        assert!((get(0, "Cutoff") - 554.0).abs() < 1.0);
        assert!((get(0, "Resonance") - 50.0 / 127.0).abs() < 1e-6);
        assert!((get(0, "FilterEnv") - 0.5).abs() < 1e-6);
        assert!((get(0, "Attack") - 0.054).abs() < 1e-3);
        assert_eq!(get(0, "Sustain"), 1.0);
        assert!((get(0, "Release") - 1.49).abs() < 0.01);
        assert_eq!(get(0, "VoiceMode"), 1.0);
        assert_eq!(get(0, "Unison"), 2.0);
        assert_eq!(get(0, "ArpMode"), 2.0);
        assert_eq!(get(0, "ArpRange"), 2.0);
        assert_eq!(get(0, "Pitch"), 12.0);
        assert_eq!(get(1, "OscMode"), 1.0);
        assert_eq!(get(1, "Wavetable"), (5 * 8 + 5) as f32);
    }

    #[test]
    fn stage3_program() {
        // o Stage 3 guarda o mesmo hash do nome com o bit de cima invertido e menos 1
        assert_eq!(ns3_hash(0xbf61_a63f), name_hash("Italian Grand Faz Sml 5.3"));
        assert_eq!(ns3_hash(0xd85c_2ebf), name_hash("Almglocken_ST Stereo 3.1"));
        let f = ns3f("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0");
        let p = parse_program(&f).unwrap();
        assert_eq!(p.piano[0], (true, 2, name_hash("EP1 Deep Timbre Lrg 6.1")));
        assert!(!p.piano[1].0);
        assert_eq!(p.synth[0], (true, name_hash("Studio Strings 4.0")));
        assert!(p.organ[1].on && !p.organ[0].on);
        assert_eq!(p.organ[1].drawbars, [8, 8, 8, 0, 0, 0, 0, 0, 0]);
        assert_eq!(p.organ[1].perc, [true, true, false, false]);
        assert!(p.pno_on && p.syn_on && p.org_on);
        assert!((p.levels[0] - 100.0 / 127.0).abs() < 1e-6);
        let fx = |k: &str| p.fx.iter().find(|e| e.0 == k).map(|e| e.1);
        assert_eq!(fx("PianoReverbOn"), Some(1.0));
        assert_eq!(fx("OrganReverbType"), Some(4.0));
        assert_eq!(fx("RotaryOn"), Some(1.0));
        assert_eq!(fx("RotaryFast"), Some(1.0));
        assert_eq!(fx("SynthMod1On"), Some(0.0));
        // cabeçalho antigo: tudo 20 bytes antes
        let mut old = f[..20].to_vec();
        old.extend_from_slice(&f[40..]);
        old[4] = 0;
        old.resize(574, 0);
        assert_eq!(parse_ns3f(&old).unwrap().piano[0], p.piano[0]);
        assert!(parse_ns3f(b"CBINxxxxns3f").is_none());
    }

    #[test]
    fn hash_and_stage4_program() {
        // valores conhecidos do Nord (programas de fábrica)
        assert_eq!(name_hash("Astoria Grand Lrg 6.1"), 0x444e_bb81);
        assert_eq!(name_hash("Ac Guitar Finger_ST Mart 4.1"), 0xa281_b28c);
        let p = parse_ns4p(&ns4p("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0")).unwrap();
        assert!(p.pno_on && p.syn_on && p.org_on);
        assert_eq!(p.piano[0], (true, 2, name_hash("EP1 Deep Timbre Lrg 6.1")));
        assert!(!p.piano[1].0);
        assert_eq!(p.synth[0], (true, name_hash("Studio Strings 4.0")));
        assert_eq!(p.synth[1], (true, 0));
        assert!(!p.organ[0].on && p.organ[1].on);
        assert_eq!(p.organ[1].drawbars, [8, 8, 8, 0, 0, 0, 0, 0, 0]);
        assert_eq!(p.organ[1].model, 1);
        assert!(p.organ[1].vib);
        assert_eq!(p.organ[1].perc, [true, true, false, false]);
        let get = |l: usize, k: &str| p.synth_kv[l].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
        assert_eq!(get(1, "OscMode"), 0.0);
        assert_eq!(get(1, "Waveform"), 3.0);
        assert_eq!(get(1, "FilterType"), 1.0);
        assert!((get(1, "Cutoff") - 554.0).abs() < 1.0);
        assert_eq!(get(1, "Sustain"), 1.0);
        assert!((get(1, "Attack") - 0.0005).abs() < 1e-6);
        assert_eq!(get(1, "LfoDest"), 0.0);
        assert_eq!(get(1, "Pitch"), -5.0);
        assert_eq!(get(2, "OscMode"), 1.0);
        // WAVE digital (categoria 2, onda 3) -> família PPG do KV, variação 1
        assert_eq!(get(2, "Wavetable"), 57.0);
        assert_eq!(get(1, "HpCutoff"), 10.0);
        assert_eq!(get(2, "FilterType"), 1.0);
        assert_eq!(get(2, "Resonance"), 0.0);
        assert!((get(2, "HpCutoff") - 554.0).abs() < 1.0);
        assert_eq!(get(2, "Unison"), 2.0);
        assert_eq!(get(2, "UniDetune"), 10.0);
        assert_eq!(get(1, "UniDetune"), crate::synth::UNI_DETUNE_DEFAULT);
        assert!((p.levels[2] - 100.0 / 127.0).abs() < 1e-6);
        assert!(curve(&ATTACK_MS, 127) > 44_000.0 && curve(&CUTOFF_HZ, 0) < 14.1);
        let fx = |k: &str| p.fx.iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
        assert_eq!(fx("PianoMod1On"), 1.0);
        assert_eq!(fx("PianoMod1Type"), 0.0);
        assert_eq!(fx("PianoTreble"), 3.0);
        assert_eq!(fx("PianoDelayOn"), 1.0);
        assert!((fx("PianoDelayTime") - 1500.0).abs() < 0.01);
        assert_eq!(fx("PianoReverbOn"), 1.0);
        assert_eq!(fx("PianoReverbType"), 4.0);
        assert_eq!(fx("SynthDelayOn"), 0.0);
        assert_eq!(fx("PianoBDelayOn"), 0.0);
        assert_eq!(fx("PianoFxLayers"), 0.0); // só a camada A do piano está ligada
        assert_eq!(fx("SynthFxLayers"), 0.0);
        assert_eq!(fx("RotaryOn"), 1.0);
        assert_eq!(fx("RotaryFast"), 1.0);
        assert!(parse_ns4p(b"CBINxxxxns4p").is_none());
    }

    #[test]
    fn stage4_envelope_do_filtro_afinacao_arpejo_e_morph() {
        let mut f = ns4p("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0");
        let syn = &mut f[48 + 327..48 + 820];
        let (ly, sd) = (248 + 408, 1472 + 384); // camada B
        // sem morph em nenhum parâmetro morfável da camada B (127 = sem deslocamento)
        for at in [sd + 25, sd + 164, sd + 221, sd + 252, sd + 287, 18 + 31] {
            for k in 0..3 {
                put(syn, at + 7 + 8 * k, 8, 127);
            }
        }
        // envelope do filtro: ataque 11, decaimento 33, soltura 30 (Lush Pluck Whl)
        put(syn, sd + 318, 7, 11);
        put(syn, sd + 325, 7, 33);
        put(syn, sd + 332, 7, 30);
        // afinação fina -8
        put(syn, sd + 56, 7, (-8i32 as u32) & 0x7f);
        // arpejo ligado, modo Poly, velocidade 54, sem PATTERN, sem clock
        put(syn, ly + 135, 1, 1);
        put(syn, ly + 136, 2, 1);
        put(syn, ly + 138, 1, 0);
        put(syn, ly + 171, 4, 0);
        put(syn, ly + 175, 7, 54);
        // roda abre o corte de 64 para 80 (uma faixa da curva = 1,34 oitava); volume 0 -> 126
        // na roda (Strings Trem Whl); aftertouch baixa o OSC CTRL em 85
        put(syn, sd + 221 + 7, 8, 127 + 16);
        put(syn, 18 + 31, 7, 0);
        put(syn, 18 + 31 + 7, 8, 253);
        put(syn, sd + 25, 7, 102);
        put(syn, sd + 25 + 15, 8, 42);
        let p = parse_ns4p(&f).unwrap();
        let get = |l: usize, k: &str| p.synth_kv[l].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
        assert_eq!(get(1, "FEnvOn"), 1.0);
        assert!((get(1, "FEnvAttack") - curve(&ATTACK_MS, 11) / 1000.0).abs() < 1e-6);
        assert!((get(1, "FEnvDecay") - curve(&DECAY_MS, 33) / 1000.0).abs() < 1e-6);
        assert_eq!(get(1, "FEnvSustain"), 0.0);
        assert!((get(1, "FEnvRelease") - curve(&DECAY_MS, 30) / 1000.0).abs() < 1e-6);
        assert!((get(1, "FineTune") + 6.25).abs() < 1e-6);
        assert_eq!(get(1, "ArpMode"), 5.0);
        assert!((get(1, "ArpRate") - (30.0 + 54.0 * 270.0 / 127.0)).abs() < 1e-3);
        assert_eq!(get(1, "ArpSyncMode"), 0.0);
        assert_eq!((get(1, "ArpPattern"), get(1, "ArpPatternLength"), get(1, "ArpStepExtra1")), (9.0, 1.0, ArpPasso::extra(true, 50)));
        let oct = (curve(&CUTOFF_HZ, 80) / curve(&CUTOFF_HZ, 64)).log2();
        assert!((get(1, "MorphWheelCutoff") - oct / 5.0).abs() < 1e-5);
        assert!((get(1, "MorphWheelVol") - 126.0 / 127.0).abs() < 1e-6);
        assert!((get(1, "MorphAtCtrl") + 85.0 / 127.0).abs() < 1e-6);
        for k in ["MorphWheelRes", "MorphWheelCtrl", "MorphAtCutoff", "MorphAtVol", "MorphPedalCutoff", "MorphPedalVol", "MorphWheelFEnv", "MorphWheelLfo"] {
            assert_eq!(get(1, k), 0.0, "{k}");
        }
        // decaimento 127 segura; arpejo desligado = OFF
        let syn = &mut f[48 + 327..48 + 820];
        put(syn, sd + 325, 7, 127);
        put(syn, ly + 135, 1, 0);
        let p = parse_ns4p(&f).unwrap();
        let get = |l: usize, k: &str| p.synth_kv[l].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
        assert_eq!(get(1, "FEnvSustain"), 1.0);
        assert_eq!(get(1, "FEnvDecay"), 45.0);
        assert_eq!(get(1, "ArpMode"), 0.0);
    }

    #[test]
    fn stage4_padrao_do_arpejo() {
        let mut f = ns4p("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0");
        let syn = &mut f[48 + 327..48 + 820];
        let ly = 248;
        put(syn, ly + 135, 1, 1);
        put(syn, ly + 136, 2, 0); // Arp
        put(syn, ly + 138, 1, 1); // PATTERN ligado
        put(syn, ly + 140, 7, 77); // RANGE: 29 semitons (2 oitavas e uma quarta)
        put(syn, ly + 171, 2, 2); // Up/Down
        put(syn, ly + 173, 1, 1); // ZIGZAG
        put(syn, ly + 174, 1, 1); // MST CLK
        put(syn, ly + 175, 7, 82); // 1/8T
        put(syn, ly + 206, 4, 3); // 5 passos
        for at in [210, 242, 274] {
            for k in 0..4 {
                put(syn, ly + at + 8 * k, 8, 0);
            }
        }
        // o passo 1 é o último do arquivo
        put(syn, ly + 210 + 30, 2, 1); // acento no 1
        put(syn, ly + 242 + 28, 2, 3); // pausa no 2
        put(syn, ly + 242 + 26, 2, 2); // 3 ligado ao 4
        put(syn, ly + 242 + 24, 2, 1); // 4 inteiro, mas curto
        put(syn, ly + 274 + 26, 2, 1); // 3 na esquerda
        put(syn, ly + 274 + 24, 2, 2); // 4 na direita
        let p = parse_ns4p(&f).unwrap();
        let get = |k: &str| p.synth_kv[0].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
        for (k, x) in [("ArpMode", 3.0), ("ArpZigzag", 1.0), ("ArpRange", 2.5), ("ArpSyncMode", 3.0), ("ArpPattern", 9.0), ("ArpPatternLength", 5.0)] {
            assert_eq!(get(k), x, "{k}");
        }
        let quer = [(100, 10, true, 50), (75, 10, false, 50), (75, 20, true, 0), (75, 18, true, 100), (75, 10, true, 50)];
        for (s, (vol, dura, toca, pan)) in quer.into_iter().enumerate() {
            assert_eq!(get(&format!("ArpStepNotes{}", s + 1)), ArpPasso::notas(0, vol, 1, 0), "volume {s}");
            assert_eq!(get(&format!("ArpStepShape{}", s + 1)), ArpPasso::forma(dura, 0, 100), "duração {s}");
            assert_eq!(get(&format!("ArpStepExtra{}", s + 1)), ArpPasso::extra(toca, pan), "nota e pan {s}");
        }
        // todos os nomes existem no KV
        for (k, x) in &p.synth_kv[0] {
            let q = (0..crate::engine::NUM_PARAMS).filter_map(crate::engine::param_info).find(|q| q.0 == *k).unwrap_or_else(|| panic!("{k}"));
            assert!((q.1..=q.2).contains(x), "{k} = {x}");
        }
        // GATE: o mesmo botão vira a dureza
        put(&mut f[48 + 327..48 + 820], ly + 136, 2, 2);
        let p = parse_ns4p(&f).unwrap();
        let get = |k: &str| p.synth_kv[0].iter().find(|x| x.0 == k).map(|x| x.1).unwrap();
        assert_eq!((get("ArpMode"), get("ArpRange")), (6.0, 1.0));
        assert!((get("ArpGateHard") - 77.0 / 127.0).abs() < 1e-6);
    }

    #[test]
    fn names_and_match_keys() {
        assert_eq!(display_name("EP1 Deep Timbre Lrg 6.1"), "EP1 Deep Timbre Lrg");
        assert_eq!(display_name("Royal Grand 3D XL5.3"), "Royal Grand 3D XL");
        assert_eq!(match_key("Royal Grand 3D XL5.3"), match_key("Royal Grand 3D Med 6.0"));
        assert_eq!(match_key("Wurlitzer 1  6.3"), "wurlitzer 1");
        assert_ne!(match_key("EP1 Deep Timbre Lrg 6.1"), match_key("EP2 Ideal Timbre Lrg 6.1"));
    }

    #[test]
    fn crc_do_zip_confere_e_acusa_arquivo_estragado() {
        assert_eq!(crc32(0, b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(crc32(0, b"1234"), b"56789"), 0xCBF4_3926);
        let dados = vec![7u8; 3_000_000]; // mais de um pedaço de 1 MB
        let mut z = stored_zip(&[("a.npno", b"abc"), ("b.npno", &dados), ("c.npno", b"sem")]);
        // grava o CRC de a e b no diretório (o c fica sem CRC, como o stored_zip faz)
        let cd = z.windows(4).position(|w| w == b"PK\x01\x02").unwrap();
        z[cd + 16..cd + 20].copy_from_slice(&crc32(0, b"abc").to_le_bytes());
        let cd2 = cd + 4 + z[cd + 4..].windows(4).position(|w| w == b"PK\x01\x02").unwrap();
        z[cd2 + 16..cd2 + 20].copy_from_slice(&crc32(0, &dados).to_le_bytes());
        let dir = std::env::temp_dir().join(format!("kv_crc_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let arq = dir.join("x.ns4b");
        std::fs::write(&arq, &z).unwrap();
        let r = verify_zip(&arq).unwrap();
        assert_eq!(r[0].1, Conferencia::Ok);
        assert_eq!(r[1].1, Conferencia::Ok);
        assert_eq!(r[2].1, Conferencia::SemCrc);
        // um byte trocado no meio do b
        let meio = z.windows(4).position(|w| w == [7, 7, 7, 7]).unwrap() + 1_500_000;
        z[meio] = 8;
        std::fs::write(&arq, &z).unwrap();
        let r = verify_zip(&arq).unwrap();
        assert_eq!(r[0].1, Conferencia::Ok);
        assert!(matches!(r[1].1, Conferencia::Errado { .. }), "{:?}", r[1]);
        // cortado no meio do b
        std::fs::write(&arq, &z[..meio]).unwrap();
        assert!(verify_zip(&arq).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_loose_files_backups_and_bundles() {
        let dir = std::env::temp_dir().join(format!("kv_nordlib_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Pianos/Grand")).unwrap();
        std::fs::write(dir.join("Pianos/Grand/Royal Grand 3D XL 6.0.npno"), npno_head(5)).unwrap();
        std::fs::write(dir.join("solto.ns4p"), b"x").unwrap();
        let ep = npno_head(2);
        let backup = stored_zip(&[
            ("meta.xml", b"<backup file_version=\"1\"/>"),
            ("Piano/Electric/EP1 Deep Timbre Lrg 6.1.npno", &ep),
            ("Piano/Grand/Royal Grand 3D XL 6.0.npno", &npno_head(0)),
            ("Program/Bank A/Rhodes Ballad.ns4p", &ns4p("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0")),
        ]);
        std::fs::write(dir.join("Meu backup.ns4b"), &backup).unwrap();
        let meta = "<bundle version=\"1\"><file name=\"Program/Bank I/Suitcase Strings.ns4p\" depCnt=\"3\" dep0=\"Piano/Electric/EP2 Ideal Timbre Lrg 6.1.npno\" dep1=\"Samp Lib/Strings/Studio Strings 4.0.nsmp4\" dep2=\"Piano/Grand/Royal Grand 3D Sml 6.0.npno\"/></bundle>";
        let bundle = stored_zip(&[
            ("meta.xml", meta.as_bytes()),
            ("Program/Bank I/Suitcase Strings.ns4p", b"p"),
            ("Samp Lib/Strings/Studio Strings 4.0.nsmp4", b"nada"),
        ]);
        std::fs::write(dir.join("Pacote.ns4pbundle"), &bundle).unwrap();
        // outras fontes: SoundFont de piano, pasta de amostras com a nota no nome, IR que não entra
        std::fs::create_dir_all(dir.join("Fontes/Cordas Quentes")).unwrap();
        std::fs::create_dir_all(dir.join("IR")).unwrap();
        std::fs::write(dir.join("Fontes/Upright Piano.sf2"), crate::fontes::tests::tiny_sf2()).unwrap();
        for n in ["Str C2.wav", "Str C3.wav", "Str C4.wav"] {
            crate::fontes::tests::wav16(&dir.join("Fontes/Cordas Quentes").join(n), 220.0);
        }
        crate::fontes::tests::wav16(&dir.join("IR/sala.wav"), 220.0);

        let cat = scan(&dir);
        let names: Vec<&str> = cat.pianos.iter().map(|p| p.nome.as_str()).collect();
        // o Royal Grand solto e o do backup são o mesmo arquivo: fica o solto
        assert_eq!(names, ["Royal Grand 3D XL", "Upright Piano", "EP1 Deep Timbre Lrg"]);
        assert_eq!(cat.pianos[0].cat, "Grand");
        assert!(!cat.pianos[0].path.contains(SEP));
        assert_eq!(cat.pianos[1].cat, "Upright");
        assert_eq!(cat.pianos[2].cat, "Electric");
        assert!(cat.pianos[2].path.ends_with("Meu backup.ns4b::Piano/Electric/EP1 Deep Timbre Lrg 6.1.npno"));
        let am: Vec<(&str, &str)> = cat.amostras.iter().map(|a| (a.nome.as_str(), a.cat.as_str())).collect();
        assert_eq!(am, [("Cordas Quentes", "Fontes"), ("Studio Strings", "Strings")]);
        assert!(cat.amostras[0].path.ends_with("Fontes/Cordas Quentes"));
        assert_eq!(cat.pacotes.len(), 2);
        // o programa do pacote: amostra de dentro do pacote, o grand em outro tamanho (solto)
        // e o EP2, que não está em lugar nenhum
        let p = cat.programas.iter().find(|p| p.nome == "Suitcase Strings").unwrap();
        assert_eq!(p.amostras.len(), 1);
        assert!(p.amostras[0].contains("Pacote.ns4pbundle::Samp Lib/"));
        assert_eq!(p.pianos.len(), 1);
        assert!(p.pianos[0].ends_with("Royal Grand 3D XL 6.0.npno"));
        assert_eq!(p.faltando, ["EP2 Ideal Timbre Lrg"]);
        // programa do Stage 4 dentro do backup: piano pelo hash (no mesmo backup), amostra pelo
        // hash (no pacote), camada B do synth no oscilador (sem arquivo)
        let rb = cat.programas.iter().find(|p| p.nome == "Rhodes Ballad").unwrap();
        assert_eq!(rb.cat, "Bank A");
        assert!(rb.pianos[0].ends_with("Meu backup.ns4b::Piano/Electric/EP1 Deep Timbre Lrg 6.1.npno"));
        assert_eq!(rb.pianos[1], "");
        assert!(rb.amostras[0].contains("Pacote.ns4pbundle::"));
        assert_eq!(rb.amostras[1], "");
        assert_eq!(rb.piano_cat, "Electric");
        assert!(rb.faltando.is_empty(), "{:?}", rb.faltando);
        assert!(cat.programas.iter().any(|p| p.nome == "solto"));

        // o timbre é lido direto do backup
        let b = read_source(Path::new(&cat.pianos[2].path)).unwrap();
        assert_eq!(b, ep);

        // e o catálogo sai em JSON
        scan_request(&format!("SCAN|42|{}", dir.display()), &dir.join("out"));
        let j = std::fs::read_to_string(dir.join("out/catalogo.json")).unwrap();
        assert!(j.contains("\"token\": \"42\""));
        assert!(j.contains("EP1 Deep Timbre Lrg"));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
