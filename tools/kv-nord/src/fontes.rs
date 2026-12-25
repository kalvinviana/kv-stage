//! Outras fontes sonoras (além dos arquivos Nord e do SFZ): SoundFont 2 (.sf2), Decent Sampler
//! (.dspreset), WAV/FLAC soltos e pastas de amostras com o nome da nota no arquivo.
//!
//! Tudo vira a mesma lista de regiões do SFZ (opcode -> valor) e o piano/synth do KV monta o
//! instrumento do mesmo jeito. Leitores próprios, só leitura.

use crate::wav::Wav;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Uma região no formato do SFZ: "sample", "lokey", "hikey", "pitch_keycenter", "lovel"...
pub type Region = HashMap<String, String>;

pub const AUDIO_EXT: [&str; 2] = ["wav", "flac"];

/// Número MIDI pelo nome da nota no texto ("Piano C4.wav", "str_F#3_mf", "A#-1", "60"): c4 = 60.
pub fn note_in_name(name: &str) -> Option<u8> {
    let s = name.to_lowercase();
    let b = s.as_bytes();
    let mut best = None;
    for i in 0..b.len() {
        let c = b[i];
        if !(b'a'..=b'g').contains(&c) {
            continue;
        }
        // a letra não pode estar no meio de uma palavra ("grand" não é nota)
        if i > 0 && b[i - 1].is_ascii_alphabetic() {
            continue;
        }
        let mut j = i + 1;
        let mut acc = 0i32;
        if j < b.len() && (b[j] == b'#' || b[j] == b's') && j + 1 < b.len() && (b[j + 1].is_ascii_digit() || b[j + 1] == b'-') {
            acc = 1;
            j += 1;
        } else if j < b.len() && b[j] == b'b' && j + 1 < b.len() && (b[j + 1].is_ascii_digit() || b[j + 1] == b'-') {
            acc = -1;
            j += 1;
        }
        let neg = j < b.len() && b[j] == b'-';
        if neg {
            j += 1;
        }
        if j >= b.len() || !b[j].is_ascii_digit() {
            continue;
        }
        let oct = (b[j] - b'0') as i32 * if neg { -1 } else { 1 };
        // um número grande depois ("c400") não é oitava
        if j + 1 < b.len() && b[j + 1].is_ascii_digit() {
            continue;
        }
        let base = [9, 11, 0, 2, 4, 5, 7][(c - b'a') as usize];
        let n = 12 * (oct + 1) + base + acc;
        if (0..=127).contains(&n) {
            best = Some(n as u8);
        }
    }
    best
}

fn region(pairs: &[(&str, String)]) -> Region {
    pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
}

/// WAV/FLAC sozinho: a mesma amostra no teclado todo, com a nota do nome do arquivo (ou 60).
pub fn single_file_regions(path: &Path) -> Vec<Region> {
    let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let root = note_in_name(&name).unwrap_or(60);
    vec![region(&[("sample", name), ("pitch_keycenter", root.to_string())])]
}

/// Pasta com amostras que têm a nota no nome: cada amostra cobre do meio do caminho entre ela e
/// a vizinha de baixo até o meio do caminho com a de cima. Camadas de força pelo "pp/p/mp/mf/f/ff"
/// ou "v1, v2..." no nome.
pub fn folder_regions(dir: &Path) -> Vec<Region> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<(u8, u8, String)> = Vec::new();
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        let ext = Path::new(&n).extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        if !AUDIO_EXT.contains(&ext.as_str()) {
            continue;
        }
        if let Some(k) = note_in_name(Path::new(&n).file_stem().map(|s| s.to_string_lossy().to_string()).as_deref().unwrap_or("")) {
            files.push((velocity_layer(&n), k, n));
        }
    }
    files.sort();
    let mut layers: Vec<u8> = files.iter().map(|f| f.0).collect();
    layers.dedup();
    let mut out = Vec::new();
    for (li, &layer) in layers.iter().enumerate() {
        let mut notes: Vec<&(u8, u8, String)> = files.iter().filter(|f| f.0 == layer).collect();
        notes.dedup_by_key(|f| f.1);
        let lovel = if li == 0 { 1 } else { 1 + 127 * li / layers.len() };
        let hivel = 127 * (li + 1) / layers.len();
        for (i, f) in notes.iter().enumerate() {
            let lo = if i == 0 { 0 } else { (notes[i - 1].1 as u32 + f.1 as u32) / 2 + 1 };
            let hi = if i + 1 == notes.len() { 127 } else { (f.1 as u32 + notes[i + 1].1 as u32) / 2 };
            out.push(region(&[
                ("sample", f.2.clone()),
                ("pitch_keycenter", f.1.to_string()),
                ("lokey", lo.to_string()),
                ("hikey", hi.to_string()),
                ("lovel", lovel.to_string()),
                ("hivel", hivel.to_string()),
            ]));
        }
    }
    out
}

/// Lê um .sfz ou .dspreset: UTF-8 (sem a marca BOM), ou Latin-1 quando não for UTF-8. Muitas
/// bibliotecas feitas no Windows gravam os nomes com acento em Latin-1, e o arquivo inteiro era
/// recusado por causa de uma letra.
pub fn ler_texto(path: &Path) -> Result<String, String> {
    let b = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let b = b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&b);
    Ok(match std::str::from_utf8(b) {
        Ok(t) => t.to_string(),
        Err(_) => b.iter().map(|&c| char::from(c)).collect(),
    })
}

/// Ordem da camada de força pelo nome (0 = mais fraca).
fn velocity_layer(name: &str) -> u8 {
    let s = name.to_lowercase();
    let words: Vec<&str> = s.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect();
    for (k, w) in ["ppp", "pp", "p", "mp", "mf", "f", "ff", "fff"].iter().enumerate() {
        if words.contains(w) {
            return k as u8 * 10;
        }
    }
    for w in &words {
        if let Some(n) = w.strip_prefix("vel").or_else(|| w.strip_prefix('v')).and_then(|d| d.parse::<u8>().ok()) {
            return n.min(99);
        }
    }
    0
}

/// A pasta parece um instrumento (3 ou mais amostras com a nota no nome)?
pub fn is_sample_folder(dir: &Path) -> bool {
    folder_regions(dir).len() >= 3
}

// ---------------------------------------------------------------- Decent Sampler

/// Atributos de cada tag do XML: (nome da tag, atributos), na ordem; tags de fechamento viram
/// ("/nome", vazio). Leitor simples, suficiente para os .dspreset.
fn xml_tags(xml: &str) -> Vec<(String, HashMap<String, String>)> {
    let mut out = Vec::new();
    let b = xml.as_bytes();
    let mut i = 0;
    while let Some(p) = xml[i..].find('<') {
        let s = i + p + 1;
        if xml[s..].starts_with("!--") {
            i = xml[s..].find("-->").map_or(b.len(), |e| s + e + 3);
            continue;
        }
        let Some(e) = xml[s..].find('>') else { break };
        let body = &xml[s..s + e];
        i = s + e + 1;
        if body.starts_with('?') || body.starts_with('!') {
            continue;
        }
        let self_close = body.ends_with('/');
        let body = body.trim_end_matches('/');
        let name_end = body.find(|c: char| c.is_whitespace()).unwrap_or(body.len());
        let name = body[..name_end].to_string();
        let mut attrs = HashMap::new();
        let mut rest = &body[name_end..];
        while let Some(eq) = rest.find('=') {
            let key = rest[..eq].trim().to_string();
            let after = rest[eq + 1..].trim_start();
            let Some(q) = after.chars().next().filter(|c| *c == '"' || *c == '\'') else { break };
            let Some(end) = after[1..].find(q) else { break };
            let val = after[1..1 + end].replace("&amp;", "&").replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">");
            attrs.insert(key.to_lowercase(), val);
            rest = &after[end + 2..];
        }
        out.push((name.to_lowercase(), attrs));
        if self_close {
            out.push((format!("/{}", out.last().unwrap().0), HashMap::new()));
        }
    }
    out
}

fn db_value(v: &str) -> Option<f32> {
    let t = v.trim().to_lowercase();
    if let Some(d) = t.strip_suffix("db") {
        return d.trim().parse().ok();
    }
    // linear (0..1)
    t.parse::<f32>().ok().filter(|x| *x > 0.0).map(|x| 20.0 * x.log10())
}

/// Regiões de um .dspreset (as tags <groups>, <group> e <sample>; o que vem no grupo vale para as
/// amostras dele).
pub fn dspreset_regions(xml: &str) -> Vec<Region> {
    let mut out = Vec::new();
    let mut stack: Vec<HashMap<String, String>> = Vec::new();
    for (name, attrs) in xml_tags(xml) {
        match name.as_str() {
            "groups" | "group" => stack.push(attrs),
            "/groups" | "/group" => {
                stack.pop();
            }
            "sample" => {
                let mut a: HashMap<String, String> = HashMap::new();
                for g in &stack {
                    a.extend(g.iter().map(|(k, v)| (k.clone(), v.clone())));
                }
                a.extend(attrs);
                let Some(path) = a.get("path") else { continue };
                let mut r = region(&[("sample", path.replace('\\', "/"))]);
                let num = |k: &str| a.get(k).and_then(|v| v.trim().parse::<f32>().ok());
                let note = |k: &str| a.get(k).and_then(|v| v.trim().parse::<i32>().ok().map(|n| n.clamp(0, 127) as u8).or_else(|| note_in_name(v)));
                if let Some(n) = note("rootnote") {
                    r.insert("pitch_keycenter".into(), n.to_string());
                }
                if let Some(n) = note("lonote") {
                    r.insert("lokey".into(), n.to_string());
                }
                if let Some(n) = note("hinote") {
                    r.insert("hikey".into(), n.to_string());
                }
                for (k, sk) in [("lovel", "lovel"), ("hivel", "hivel"), ("loopstart", "loop_start")] {
                    if let Some(v) = num(k) {
                        r.insert(sk.into(), (v as i64).to_string());
                    }
                }
                // o loop_end do SFZ conta o último quadro do loop; o do Decent Sampler fica como
                // estava (o quadro seguinte)
                if let Some(v) = num("loopend") {
                    r.insert("loop_end".into(), (v as i64 - 1).max(0).to_string());
                }
                if let Some(t) = num("tuning") {
                    r.insert("tune".into(), (t * 100.0).to_string());
                }
                if let Some(db) = a.get("volume").and_then(|v| db_value(v)) {
                    r.insert("volume".into(), db.to_string());
                }
                match a.get("loopenabled").map(|v| v.to_lowercase()) {
                    Some(v) if v == "true" => {
                        r.insert("loop_mode".into(), "loop_continuous".into());
                    }
                    Some(v) if v == "false" => {
                        r.insert("loop_mode".into(), "no_loop".into());
                    }
                    _ => {}
                }
                if a.get("trigger").is_some_and(|t| t.eq_ignore_ascii_case("release")) {
                    r.insert("trigger".into(), "release".into());
                }
                // round robin, envelope, pan e começo da amostra, com os nomes do SFZ
                for (k, sk) in [("seqposition", "seq_position"), ("seqlength", "seq_length"), ("attack", "ampeg_attack"), ("release", "ampeg_release"), ("pan", "pan"), ("start", "offset")] {
                    if let Some(v) = num(k) {
                        r.insert(sk.into(), v.to_string());
                    }
                }
                out.push(r);
            }
            _ => {}
        }
    }
    out
}

// ---------------------------------------------------------------- SoundFont 2

fn le16(b: &[u8], i: usize) -> u16 {
    u16::from_le_bytes([b[i], b[i + 1]])
}
fn le32(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

/// Blocos RIFF dentro de `b` (id, corpo); LIST vira ("LIST:tipo", corpo sem o tipo).
fn chunks(b: &[u8]) -> Vec<(String, &[u8])> {
    let mut out = Vec::new();
    let mut i = 0;
    while i + 8 <= b.len() {
        let id = String::from_utf8_lossy(&b[i..i + 4]).to_string();
        let size = le32(b, i + 4) as usize;
        let s = i + 8;
        let e = (s + size).min(b.len());
        if id == "LIST" && e >= s + 4 {
            out.push((format!("LIST:{}", String::from_utf8_lossy(&b[s..s + 4])), &b[s + 4..e]));
        } else {
            out.push((id, &b[s..e]));
        }
        i = s + size + (size & 1);
    }
    out
}

#[derive(Clone, Copy, Default)]
struct Gens {
    key: Option<(u8, u8)>,
    vel: Option<(u8, u8)>,
    root: Option<u8>,
    coarse: Option<i16>,
    fine: Option<i16>,
    modes: Option<u16>,
    atten: Option<i16>,
    instrument: Option<u16>,
    sample: Option<u16>,
}

fn read_gens(gen: &[u8], from: usize, to: usize) -> Gens {
    let mut g = Gens::default();
    for k in from..to {
        let o = k * 4;
        if o + 4 > gen.len() {
            break;
        }
        let op = le16(gen, o);
        let (lo, hi) = (gen[o + 2], gen[o + 3]);
        let amt = le16(gen, o + 2);
        match op {
            43 => g.key = Some((lo, hi)),
            44 => g.vel = Some((lo, hi)),
            58 => g.root = Some(amt as u8),
            51 => g.coarse = Some(amt as i16),
            52 => g.fine = Some(amt as i16),
            54 => g.modes = Some(amt),
            48 => g.atten = Some(amt as i16),
            41 => g.instrument = Some(amt),
            53 => g.sample = Some(amt),
            _ => {}
        }
    }
    g
}

fn merge(local: Gens, global: Gens) -> Gens {
    Gens {
        key: local.key.or(global.key),
        vel: local.vel.or(global.vel),
        root: local.root.or(global.root),
        coarse: local.coarse.or(global.coarse),
        fine: local.fine.or(global.fine),
        modes: local.modes.or(global.modes),
        atten: local.atten.or(global.atten),
        instrument: local.instrument.or(global.instrument),
        sample: local.sample.or(global.sample),
    }
}

fn intersect(a: Option<(u8, u8)>, b: Option<(u8, u8)>) -> Option<(u8, u8)> {
    match (a, b) {
        (Some(x), Some(y)) => Some((x.0.max(y.0), x.1.min(y.1))),
        (x, None) => x,
        (None, y) => y,
    }
}

/// Uma SoundFont lida: regiões (amostra "sf2:N") e as amostras.
pub struct Sf2 {
    pub presets: Vec<String>,
    pub regions: Vec<Region>,
    pub samples: Vec<Wav>,
}

/// Lê o primeiro preset (ou o de número `want`, na ordem do arquivo) de uma SoundFont 2.
pub fn sf2_read(b: &[u8], want: usize) -> Result<Sf2, String> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"sfbk" {
        return Err("não é uma SoundFont 2 (.sf2)".into());
    }
    let top = chunks(&b[12..]);
    let sdta = top.iter().find(|c| c.0 == "LIST:sdta").ok_or("SF2 sem amostras")?.1;
    let pdta = top.iter().find(|c| c.0 == "LIST:pdta").ok_or("SF2 sem dados de preset")?.1;
    let smpl = chunks(sdta).into_iter().find(|c| c.0 == "smpl").ok_or("SF2 sem smpl")?.1;
    let pd = chunks(pdta);
    let get = |id: &str| pd.iter().find(|c| c.0 == id).map(|c| c.1).unwrap_or(&[]);
    let (phdr, pbag, pgen, inst, ibag, igen, shdr) = (get("phdr"), get("pbag"), get("pgen"), get("inst"), get("ibag"), get("igen"), get("shdr"));
    let np = phdr.len() / 38;
    if np < 2 {
        return Err("SF2 sem presets".into());
    }
    let name_at = |rec: &[u8]| String::from_utf8_lossy(&rec[..20]).trim_end_matches('\0').trim().to_string();
    let presets: Vec<String> = (0..np - 1).map(|i| name_at(&phdr[i * 38..])).collect();
    let p = want.min(np - 2);
    let bag_from = le16(phdr, p * 38 + 24) as usize;
    let bag_to = le16(phdr, (p + 1) * 38 + 24) as usize;
    let bag = |bags: &[u8], k: usize| le16(bags, k * 4) as usize;
    // zonas do preset -> instrumentos (com faixa de teclas/força do preset)
    let mut inst_zones: Vec<(u16, Gens)> = Vec::new();
    let mut pglobal = Gens::default();
    for z in bag_from..bag_to {
        if (z + 1) * 4 + 2 > pbag.len() {
            break;
        }
        let g = read_gens(pgen, bag(pbag, z), bag(pbag, z + 1));
        match g.instrument {
            Some(i) => inst_zones.push((i, merge(g, pglobal))),
            None if z == bag_from => pglobal = g,
            None => {}
        }
    }
    let ni = inst.len() / 22;
    let ns = shdr.len() / 46;
    let mut regions = Vec::new();
    let mut used: Vec<u16> = Vec::new();
    for (ii, pg) in inst_zones {
        let ii = ii as usize;
        if ii + 1 >= ni {
            continue;
        }
        let zf = le16(inst, ii * 22 + 20) as usize;
        let zt = le16(inst, (ii + 1) * 22 + 20) as usize;
        let mut iglobal = Gens::default();
        let mut zones = Vec::new();
        for z in zf..zt {
            if (z + 1) * 4 + 2 > ibag.len() {
                break;
            }
            let g = read_gens(igen, bag(ibag, z), bag(ibag, z + 1));
            match g.sample {
                Some(_) => zones.push(merge(g, iglobal)),
                None if z == zf => iglobal = g,
                None => {}
            }
        }
        let samples_here: Vec<u16> = zones.iter().filter_map(|g| g.sample).collect();
        for g in zones {
            let si = g.sample.unwrap() as usize;
            if si >= ns {
                continue;
            }
            let rec = &shdr[si * 46..];
            let (stype, link) = (le16(rec, 44), le16(rec, 42));
            // amostra da direita de um par estéreo: vai junto com a da esquerda
            if stype & 2 != 0 && samples_here.contains(&link) {
                continue;
            }
            let key = intersect(g.key, pg.key).unwrap_or((0, 127));
            let vel = intersect(g.vel, pg.vel).unwrap_or((0, 127));
            if key.0 > key.1 || vel.0 > vel.1 {
                continue;
            }
            let orig = rec[40];
            let root = g.root.filter(|r| *r <= 127).unwrap_or(if orig <= 127 { orig } else { 60 });
            let fine = g.fine.unwrap_or(0) as i32 + pg.fine.unwrap_or(0) as i32 + rec[41] as i8 as i32;
            let coarse = g.coarse.unwrap_or(0) as i32 + pg.coarse.unwrap_or(0) as i32;
            // atenuação em centibéis (0,1 dB); a maioria dos tocadores usa 0,04 dB por unidade
            let att = (g.atten.unwrap_or(0) as i32 + pg.atten.unwrap_or(0) as i32).max(0) as f32 * 0.04;
            let looped = matches!(g.modes.unwrap_or(0) & 3, 1 | 3);
            if !used.contains(&(si as u16)) {
                used.push(si as u16);
            }
            regions.push(region(&[
                ("sample", format!("sf2:{si}")),
                ("lokey", key.0.to_string()),
                ("hikey", key.1.to_string()),
                ("lovel", vel.0.max(1).to_string()),
                ("hivel", vel.1.to_string()),
                ("pitch_keycenter", root.to_string()),
                ("tune", (fine + 100 * coarse).to_string()),
                ("volume", (-att).to_string()),
                ("loop_mode", if looped { "loop_continuous" } else { "no_loop" }.to_string()),
            ]));
        }
    }
    if regions.is_empty() {
        return Err("SF2: o preset não tem amostras".into());
    }
    // amostras (16 bits, mono; par estéreo junta esquerda e direita)
    let pcm = |s: usize, e: usize| -> Vec<f32> {
        let (s, e) = (s.min(smpl.len() / 2), e.min(smpl.len() / 2));
        (s..e.max(s)).map(|k| le16(smpl, k * 2) as i16 as f32 / 32768.0).collect()
    };
    let mut samples: Vec<Wav> = (0..ns).map(|_| Wav { sample_rate: 44100, channels: vec![Vec::new()], looping: None }).collect();
    for &si in &used {
        let si = si as usize;
        let rec = &shdr[si * 46..];
        let (start, end, ls, le) = (le32(rec, 20) as usize, le32(rec, 24) as usize, le32(rec, 28) as usize, le32(rec, 32) as usize);
        let sr = le32(rec, 36).max(1);
        let mut ch = vec![pcm(start, end)];
        let (stype, link) = (le16(rec, 44), le16(rec, 42) as usize);
        if stype & 4 != 0 && link < ns {
            let r2 = &shdr[link * 46..];
            let right = pcm(le32(r2, 20) as usize, le32(r2, 24) as usize);
            if right.len() == ch[0].len() {
                ch.push(right);
            }
        }
        let looping = (le > ls && ls >= start && le <= end).then(|| (ls - start, le - start - 1));
        samples[si] = Wav { sample_rate: sr, channels: ch, looping };
    }
    // as regiões dizem o loop pelo modo; os pontos vêm da amostra
    for r in regions.iter_mut() {
        let si: usize = r["sample"][4..].parse().unwrap_or(0);
        if let Some((a, b)) = samples[si].looping {
            r.insert("loop_start".into(), a.to_string());
            // como no SFZ: o último quadro do loop
            r.insert("loop_end".into(), b.to_string());
        }
    }
    Ok(Sf2 { presets, regions, samples })
}

/// Caminho de amostra de uma região: arquivo (relativo à pasta do instrumento) ou "sf2:N".
pub fn sample_path(dir: &Path, sample: &str) -> PathBuf {
    if sample.starts_with("sf2:") {
        return PathBuf::from(sample);
    }
    dir.join(sample.replace('\\', "/"))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// .sfz gravado em Latin-1 (nome com acento): antes o arquivo inteiro era recusado.
    #[test]
    fn texto_em_latin1_e_com_bom_abre() {
        let dir = std::env::temp_dir().join(format!("kv_latin1_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("a.sfz");
        std::fs::write(&p, b"<region> sample=Pian\xe9 C4.wav\n").unwrap();
        assert_eq!(ler_texto(&p).unwrap(), "<region> sample=Pian\u{e9} C4.wav\n");
        std::fs::write(&p, "\u{feff}<region> sample=Pian\u{e9} C4.wav\n").unwrap();
        assert_eq!(ler_texto(&p).unwrap(), "<region> sample=Pian\u{e9} C4.wav\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// "vel3" era lido como "v" + "el3" e caía na camada 0.
    #[test]
    fn camada_vel_com_numero() {
        assert_eq!(velocity_layer("Piano C4 vel3.wav"), 3);
        assert_eq!(velocity_layer("Piano C4 v7.wav"), 7);
        assert!(velocity_layer("Piano_C4_vel12.wav") > velocity_layer("Piano_C4_vel2.wav"));
    }

    #[test]
    fn notas_no_nome() {
        assert_eq!(note_in_name("Piano C4"), Some(60));
        assert_eq!(note_in_name("str_F#3_mf"), Some(54));
        assert_eq!(note_in_name("Bb2"), Some(46));
        assert_eq!(note_in_name("Grand A0 pp"), Some(21));
        assert_eq!(note_in_name("Grand"), None);
        assert_eq!(velocity_layer("Piano C4 ff.wav") > velocity_layer("Piano C4 pp.wav"), true);
    }

    #[test]
    fn decent_sampler() {
        let xml = r#"<?xml version="1.0"?><DecentSampler><groups volume="-3dB"><group loopEnabled="true">
            <sample path="Samples/C3.wav" rootNote="48" loNote="0" hiNote="53" loVel="1" hiVel="127"/>
            <sample path="Samples/F#3.wav" rootNote="54" loNote="54" hiNote="127" tuning="0.1"/>
            </group><group trigger="release"><sample path="rel.wav" rootNote="60"/></group></groups></DecentSampler>"#;
        let r = dspreset_regions(xml);
        assert_eq!(r.len(), 3);
        assert_eq!(r[0]["sample"], "Samples/C3.wav");
        assert_eq!(r[0]["hikey"], "53");
        assert_eq!(r[0]["volume"], "-3");
        assert_eq!(r[0]["loop_mode"], "loop_continuous");
        assert_eq!(r[1]["tune"], "10");
        assert_eq!(r[2]["trigger"], "release");
    }

    /// SoundFont mínima: 1 preset, 1 instrumento, 2 zonas (C3 e C5), amostras senoidais.
    pub fn tiny_sf2() -> Vec<u8> {
        fn chunk(id: &[u8], body: &[u8]) -> Vec<u8> {
            let mut v = id.to_vec();
            v.extend((body.len() as u32).to_le_bytes());
            v.extend(body);
            if body.len() % 2 == 1 {
                v.push(0);
            }
            v
        }
        fn list(kind: &[u8], parts: &[Vec<u8>]) -> Vec<u8> {
            let mut body = kind.to_vec();
            for p in parts {
                body.extend(p);
            }
            chunk(b"LIST", &body)
        }
        fn name(s: &str) -> Vec<u8> {
            let mut v = s.as_bytes().to_vec();
            v.resize(20, 0);
            v
        }
        let n = 4410usize;
        let mut smpl = Vec::new();
        for f in [130.81f32, 523.25] {
            for i in 0..n {
                let v = (0.5 * (std::f32::consts::TAU * f * i as f32 / 44100.0).sin() * 32767.0) as i16;
                smpl.extend(v.to_le_bytes());
            }
            smpl.extend([0u8; 92]); // 46 pontos de silêncio entre amostras
        }
        let mut phdr = Vec::new();
        for (nm, bag) in [("Meu Piano", 0u16), ("EOP", 1)] {
            phdr.extend(name(nm));
            phdr.extend([0u8; 4]); // preset, bank
            phdr.extend(bag.to_le_bytes());
            phdr.extend([0u8; 12]);
        }
        let pbag: Vec<u8> = [0u16, 0, 1, 0].iter().flat_map(|x| x.to_le_bytes()).collect();
        let pgen: Vec<u8> = [41u16, 0, 0, 0].iter().flat_map(|x| x.to_le_bytes()).collect();
        let mut inst = Vec::new();
        for (nm, bag) in [("Inst", 0u16), ("EOI", 2)] {
            inst.extend(name(nm));
            inst.extend(bag.to_le_bytes());
        }
        let ibag: Vec<u8> = [0u16, 0, 2, 0, 4, 0].iter().flat_map(|x| x.to_le_bytes()).collect();
        let mut igen = Vec::new();
        for (lo, hi, s) in [(0u8, 59u8, 0u16), (60, 127, 1)] {
            igen.extend(43u16.to_le_bytes());
            igen.extend([lo, hi]);
            igen.extend(53u16.to_le_bytes());
            igen.extend(s.to_le_bytes());
        }
        igen.extend([0u8; 4]);
        let mut shdr = Vec::new();
        for (k, root) in [(0usize, 48u8), (1, 72)] {
            let start = (k * (n + 46)) as u32;
            shdr.extend(name(&format!("S{k}")));
            for v in [start, start + n as u32, start + 100, start + 200, 44100] {
                shdr.extend(v.to_le_bytes());
            }
            shdr.extend([root, 0]);
            shdr.extend(0u16.to_le_bytes());
            shdr.extend(1u16.to_le_bytes());
        }
        shdr.extend(name("EOS"));
        shdr.extend([0u8; 26]);
        let body = [
            b"sfbk".to_vec(),
            list(b"INFO", &[chunk(b"ifil", &[2, 0, 1, 0])]),
            list(b"sdta", &[chunk(b"smpl", &smpl)]),
            list(b"pdta", &[chunk(b"phdr", &phdr), chunk(b"pbag", &pbag), chunk(b"pmod", &[0; 10]), chunk(b"pgen", &pgen), chunk(b"inst", &inst), chunk(b"ibag", &ibag), chunk(b"imod", &[0; 10]), chunk(b"igen", &igen), chunk(b"shdr", &shdr)]),
        ]
        .concat();
        chunk(b"RIFF", &body)
    }

    #[test]
    fn soundfont() {
        let s = sf2_read(&tiny_sf2(), 0).unwrap();
        assert_eq!(s.presets, vec!["Meu Piano".to_string()]);
        assert_eq!(s.regions.len(), 2);
        assert_eq!(s.regions[0]["hikey"], "59");
        assert_eq!(s.regions[1]["pitch_keycenter"], "72");
        assert_eq!(s.samples[1].frames(), 4410);
    }

    pub fn wav16(path: &Path, freq: f32) {
        let n = 8820u32;
        let mut v = b"RIFF".to_vec();
        v.extend((36 + n * 2).to_le_bytes());
        v.extend(b"WAVEfmt ");
        v.extend(16u32.to_le_bytes());
        v.extend([1, 0, 1, 0]);
        v.extend(44100u32.to_le_bytes());
        v.extend(88200u32.to_le_bytes());
        v.extend([2, 0, 16, 0]);
        v.extend(b"data");
        v.extend((n * 2).to_le_bytes());
        for i in 0..n {
            v.extend((((std::f32::consts::TAU * freq * i as f32 / 44100.0).sin() * 16000.0) as i16).to_le_bytes());
        }
        std::fs::write(path, v).unwrap();
    }

    #[test]
    fn abre_cada_formato_no_piano() {
        let dir = std::env::temp_dir().join(format!("kv_fontes_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Pasta/Samples")).unwrap();
        for (n, f) in [("Pasta/Samples/Pad C3.wav", 130.81), ("Pasta/Samples/Pad C4.wav", 261.6), ("Pasta/Samples/Pad C5.wav", 523.3)] {
            wav16(&dir.join(n), f);
        }
        std::fs::write(dir.join("Pasta/x.dspreset"), r#"<DecentSampler><groups><group><sample path="Samples/Pad C4.wav" rootNote="60"/></group></groups></DecentSampler>"#).unwrap();
        std::fs::write(dir.join("m.sf2"), tiny_sf2()).unwrap();
        let bank = |p: PathBuf| crate::piano::load_bank(&p).map(|b| b.memory_bytes()).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        assert!(bank(dir.join("Pasta/x.dspreset")) > 0);
        assert!(bank(dir.join("m.sf2")) > 0);
        assert!(bank(dir.join("Pasta/Samples/Pad C4.wav")) > 0);
        assert!(bank(dir.join("Pasta/Samples")) > 0);
        assert!(is_sample_folder(&dir.join("Pasta/Samples")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
