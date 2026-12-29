//! O banco de amostras: abrir .npno, .nsmp4, SFZ e outros formatos, e escolher a gravação.

use super::*;

/// O que um SFZ (ou Decent Sampler) pode pedir além de tecla, força e loop. O padrão é o
/// comportamento de sempre, então os arquivos Nord e os SFZ antigos tocam igual.
#[derive(Clone, Copy)]
pub(super) struct SfzExtra {
    /// `offset`: começa a tocar deste quadro
    pub(super) offset: usize,
    /// `ampeg_attack`: subida do volume, em segundos (0 = na hora)
    pub(super) attack: f32,
    /// `ampeg_release`: soltura em segundos, no lugar da soltura de piano do KV
    pub(super) release: Option<f32>,
    /// `pitch_keytrack`: cents por tecla (100 = normal, 0 = a mesma altura em todas)
    pub(super) keytrack: f32,
    /// `loop_mode=one_shot`: toca até o fim, mesmo soltando a tecla
    pub(super) one_shot: bool,
    /// `seq_position` (1..): a vez desta amostra no round robin; 0 = sem round robin
    pub(super) seq: u8,
    /// `seq_length`: quantas amostras o round robin tem
    pub(super) seq_len: u8,
    /// `lorand`/`hirand`: faixa do sorteio (0..1)
    pub(super) rand: (f32, f32),
}

impl Default for SfzExtra {
    fn default() -> Self {
        Self { offset: 0, attack: 0.0, release: None, keytrack: 100.0, one_shot: false, seq: 0, seq_len: 0, rand: (0.0, 1.0) }
    }
}

impl SfzExtra {
    pub(super) fn alterna(&self) -> bool {
        self.seq_len > 1 || self.rand != (0.0, 1.0)
    }
}

#[derive(Default, Clone)]
pub(super) struct KeyMap {
    pub(super) root: Option<u8>,
    pub(super) cents: f32,
    /// índices de amostras, da mais forte (att 0) para a mais fraca
    pub(super) normal: Vec<u16>,
    pub(super) damper: Vec<u16>,
    pub(super) release: Vec<u16>,
    /// round robin: amostra escolhida -> todas as que se alternam com ela (SFZ `seq_length` ou
    /// `lorand`/`hirand`); vazio na maioria dos arquivos
    pub(super) alt: Vec<(u16, Box<[u16]>)>,
}

pub struct Bank {
    pub name: String,
    pub(super) strokes: Vec<Stroke>,
    pub(super) keys: Vec<KeyMap>,
    /// as camadas dizem até que força (MIDI) cada uma vale (arquivos SFZ): `att` = 127 - última força
    pub(super) faixas: bool,
    /// piano de armário (Upright): o pedal da esquerda só aproxima os martelos (meia batida)
    pub armario: bool,
}

impl Bank {
    pub fn from_npno_bytes(bytes: &[u8]) -> Result<Self, String> {
        let inst = Npno::parse(bytes)?;
        let n = inst.strokes.len();
        // decodifica em paralelo
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16);
        let mut slots: Vec<Option<Result<Stroke, String>>> = (0..n).map(|_| None).collect();
        std::thread::scope(|sc| {
            let chunk = n.div_ceil(threads).max(1);
            for (ci, out) in slots.chunks_mut(chunk).enumerate() {
                let inst = &inst;
                sc.spawn(move || {
                    for (j, slot) in out.iter_mut().enumerate() {
                        let s = &inst.strokes[ci * chunk + j];
                        *slot = Some(inst.decode(s, bytes).map(|(l, r)| {
                            let frames = l.len();
                            let r = r.as_deref().unwrap_or(&l);
                            let mut pcm = vec![0i16; (frames + PAD) * 2];
                            for i in 0..frames {
                                pcm[2 * i] = (l[i] * 8192.0).round().clamp(-32768.0, 32767.0) as i16;
                                pcm[2 * i + 1] = (r[i] * 8192.0).round().clamp(-32768.0, 32767.0) as i16;
                            }
                            let looping = match (s.loop_start, s.loop_end) {
                                (Some(a), Some(b)) if (b as usize) > (a as usize) + 8 && (b as usize) <= frames => {
                                    Some((a as usize, b as usize))
                                }
                                _ => None,
                            };
                            pad_do_loop(&mut pcm, frames, looping);
                            Stroke {
                                att: s.att,
                                sr: NPNO_RATE as f32,
                                frames,
                                pcm: pcm.into_boxed_slice(),
                                looping,
                                loop_x: 2.0 * f64::from(s.loop_decay.min(0).unsigned_abs()) / 16_777_216.0,
                                root: None,
                                tune: 0.0,
                                sfz: SfzExtra::default(),
                            }
                        }));
                    }
                });
            }
        });
        let mut strokes = Vec::with_capacity(n);
        let mut meta = Vec::with_capacity(n);
        for (i, slot) in slots.into_iter().enumerate() {
            let s = slot.ok_or("amostra não decodificada")??;
            meta.push((inst.strokes[i].root, inst.strokes[i].kind, s.att));
            strokes.push(s);
        }
        let mut keys = vec![KeyMap::default(); 128];
        for note in 0..128u8 {
            let Some(root) = inst.root_for(note) else { continue };
            let pick = |kind: u8| {
                let mut v: Vec<(u8, u16)> = meta
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| m.0 == root && m.1 == kind)
                    .map(|(i, m)| (m.2, i as u16))
                    .collect();
                v.sort();
                v.into_iter().map(|x| x.1).collect::<Vec<_>>()
            };
            let mut normal = pick(KIND_NORMAL);
            let damper = pick(KIND_DAMPER);
            if normal.is_empty() {
                normal = damper.clone();
            }
            keys[note as usize] = KeyMap {
                root: Some(root),
                cents: f32::from(inst.cents[note as usize]),
                normal,
                damper,
                release: pick(KIND_RELEASE),
                alt: Vec::new(),
            };
        }
        if keys.iter().all(|k| k.normal.is_empty()) {
            return Err("o arquivo não tem notas".into());
        }
        let name = if inst.long_name.is_empty() { inst.name.split('#').next().unwrap_or("").trim().to_string() } else { inst.long_name.clone() };
        Ok(Self { name, strokes, keys, faixas: false, armario: false })
    }

    /// Amostras da Nord Sample Library (`.nsmp4`/`.nsmp3`): as zonas dizem que teclas e que faixa
    /// de força cada amostra cobre; cada amostra tem a própria nota de origem e o loop até o fim.
    pub fn from_nsmp_bytes(bytes: &[u8]) -> Result<Self, String> {
        let smp = crate::nordfile::Nsmp::parse(bytes)?;
        let mut strokes = Vec::with_capacity(smp.strokes.len());
        for s in &smp.strokes {
            let frames = s.left.len();
            let r = s.right.as_deref().unwrap_or(&s.left);
            let g = 8192.0 * 10f32.powf(s.gain_db.clamp(-40.0, 24.0) / 20.0);
            let mut pcm = vec![0i16; (frames + PAD) * 2];
            for i in 0..frames {
                pcm[2 * i] = (s.left[i] * g).round().clamp(-32768.0, 32767.0) as i16;
                pcm[2 * i + 1] = (r[i] * g).round().clamp(-32768.0, 32767.0) as i16;
            }
            let looping = s.loop_start.filter(|&a| frames > a + 8).map(|a| (a, frames));
            pad_do_loop(&mut pcm, frames, looping);
            strokes.push(Stroke {
                att: 0,
                sr: s.rate.max(1) as f32,
                frames,
                pcm: pcm.into_boxed_slice(),
                looping,
                loop_x: 0.0,
                root: Some(s.root),
                tune: 0.0,
                sfz: SfzExtra::default(),
            });
        }
        // zona -> amostra (pelo id); sem mapa, cada amostra cobre as teclas até a próxima
        let mut zones: Vec<(u8, u8, u8, usize)> = smp
            .zones
            .iter()
            .filter_map(|z| {
                let i = smp.strokes.iter().position(|s| s.id == z.stroke_id)?;
                let (lo, hi) = (z.lo.min(z.hi), z.lo.max(z.hi));
                Some((lo, hi, z.vel_hi.max(z.vel_lo), i))
            })
            .collect();
        if zones.is_empty() {
            let mut order: Vec<usize> = (0..smp.strokes.len()).collect();
            order.sort_by_key(|&i| smp.strokes[i].root);
            for (k, &i) in order.iter().enumerate() {
                let lo = if k == 0 { 0 } else { smp.strokes[order[k - 1]].root.saturating_add(1) };
                let hi = if k + 1 == order.len() { 127 } else { smp.strokes[i].root };
                zones.push((lo, hi.max(lo), 127, i));
            }
        }
        for (_, _, vel, i) in &zones {
            let s = &mut strokes[*i];
            // camada de força: a amostra da faixa mais alta é a "mais forte" (att 0)
            s.att = s.att.max(127 - (*vel).min(127));
        }
        let mut keys = vec![KeyMap::default(); 128];
        for note in 0..128u8 {
            let mut v: Vec<(u8, u16)> =
                zones.iter().filter(|z| z.0 <= note && note <= z.1).map(|z| (127 - z.2.min(127), z.3 as u16)).collect();
            v.sort();
            v.dedup_by_key(|x| x.0);
            let normal: Vec<u16> = v.into_iter().map(|x| x.1).collect();
            if normal.is_empty() {
                continue;
            }
            let root = strokes[normal[0] as usize].root;
            keys[note as usize] = KeyMap { root, cents: 0.0, normal, damper: Vec::new(), release: Vec::new(), alt: Vec::new() };
        }
        if keys.iter().all(|k| k.normal.is_empty()) {
            return Err("as amostras não cobrem nenhuma tecla".into());
        }
        let name = if smp.name.is_empty() { "Amostra Nord".to_string() } else { smp.name.clone() };
        Ok(Self { name, strokes, keys, faixas: false, armario: false })
    }

    pub fn memory_bytes(&self) -> usize {
        self.strokes.iter().map(|s| s.pcm.len() * 2).sum()
    }
}

pub fn load_bank(path: &Path) -> Result<Bank, String> {
    let mut b = abre_banco(path)?;
    // armário pelo nome (pastas e arquivo); o .npno já olhou também o tipo gravado no cabeçalho
    b.armario |= crate::nordlib::piano_category(&path.to_string_lossy(), &[]) == "Upright";
    Ok(b)
}

pub(super) fn abre_banco(path: &Path) -> Result<Bank, String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        // arquivo solto ou timbre dentro de um backup/pacote Nord ("backup.ns4b::Piano/X.npno")
        "npno" => {
            let bytes = crate::nordlib::read_source(path)?;
            let mut b = Bank::from_npno_bytes(&bytes)?;
            b.armario = crate::nordlib::piano_category(&path.to_string_lossy(), &bytes[..bytes.len().min(16)]) == "Upright";
            Ok(b)
        }
        "nsmp4" | "nsmp3" | "nsmp" => Bank::from_nsmp_bytes(&crate::nordlib::read_source(path)?),
        "sfz" => Bank::from_sfz(path),
        "dspreset" => {
            let xml = crate::fontes::ler_texto(path)?;
            let regions = crate::fontes::dspreset_regions(&xml);
            Bank::from_regions(stem(path), &regions, path.parent().unwrap_or(Path::new(".")), &|p| crate::wav::read(p))
        }
        "sf2" => {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            let sf = crate::fontes::sf2_read(&bytes, 0)?;
            let samples = &sf.samples;
            Bank::from_regions(stem(path), &sf.regions, Path::new(""), &|p| {
                let i: usize = p.to_string_lossy().trim_start_matches("sf2:").parse().map_err(|_| "SF2: amostra".to_string())?;
                samples.get(i).cloned().ok_or_else(|| "SF2: amostra".to_string())
            })
        }
        "wav" | "flac" => {
            let regions = crate::fontes::single_file_regions(path);
            Bank::from_regions(stem(path), &regions, path.parent().unwrap_or(Path::new(".")), &|p| crate::wav::read(p))
        }
        "" if path.is_dir() => {
            let regions = crate::fontes::folder_regions(path);
            if regions.is_empty() {
                return Err("a pasta não tem amostras com a nota no nome (ex.: Piano C4.wav)".into());
            }
            let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            Bank::from_regions(name, &regions, path, &|p| crate::wav::read(p))
        }
        _ => Err(format!("o piano do KV ainda não abre arquivos .{ext}")),
    }
}

// ---------------- SFZ ----------------

#[derive(Clone, Default)]
pub(crate) struct SfzRegion {
    pub(super) op: std::collections::HashMap<String, String>,
}

pub(super) fn note_number(v: &str) -> Option<u8> {
    let v = v.trim();
    if let Ok(n) = v.parse::<i32>() {
        return u8::try_from(n.clamp(0, 127)).ok();
    }
    // nomes como c4, f#3, eb2 (c4 = 60)
    let b = v.to_lowercase();
    let mut it = b.chars();
    let base = match it.next()? {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'b' => 11,
        _ => return None,
    };
    let rest: String = it.collect();
    let (acc, oct) = if let Some(r) = rest.strip_prefix('#') {
        (1, r)
    } else if let Some(r) = rest.strip_prefix('b') {
        (-1, r)
    } else {
        (0, rest.as_str())
    };
    let o: i32 = oct.parse().ok()?;
    u8::try_from((12 * (o + 1) + base + acc).clamp(0, 127)).ok()
}

/// Lê o texto SFZ e devolve as regiões com os opcodes herdados (<control>, <global>,
/// <master>, <group>).
pub(crate) fn parse_sfz(text: &str) -> Vec<SfzRegion> {
    use std::collections::HashMap;
    // tira comentários e aplica os #define ($NOME valor), como no SFZ v2 / ARIA
    let mut clean = String::with_capacity(text.len());
    let mut defines: Vec<(String, String)> = Vec::new();
    // comentário de bloco /* ... */ (pode ocupar várias linhas): some, ficam só as quebras de linha
    let mut sem_bloco = String::with_capacity(text.len());
    let mut resto = text;
    while let Some(a) = resto.find("/*") {
        sem_bloco.push_str(&resto[..a]);
        let fim = resto[a + 2..].find("*/").map_or(resto.len(), |e| a + 2 + e + 2);
        sem_bloco.extend(resto[a..fim].chars().filter(|&c| c == '\n'));
        resto = &resto[fim..];
    }
    sem_bloco.push_str(resto);
    for line in sem_bloco.lines() {
        let l = match line.find("//") {
            Some(i) => &line[..i],
            None => line,
        };
        let t = l.trim_start();
        if let Some(d) = t.strip_prefix("#define") {
            let mut it = d.split_whitespace();
            if let (Some(k), Some(v)) = (it.next(), it.next()) {
                defines.push((k.to_string(), v.to_string()));
                // o nome mais longo primeiro ($EXT2 antes de $EXT)
                defines.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
            }
            clean.push('\n');
            continue;
        }
        let mut l = l.to_string();
        if l.contains('$') {
            for (k, v) in &defines {
                l = l.replace(k.as_str(), v);
            }
        }
        clean.push_str(&l);
        clean.push('\n');
    }
    let mut control: HashMap<String, String> = HashMap::new();
    let mut global: HashMap<String, String> = HashMap::new();
    let mut master: HashMap<String, String> = HashMap::new();
    let mut group: HashMap<String, String> = HashMap::new();
    let mut cur: Option<HashMap<String, String>> = None;
    let mut level = "";
    let mut out = Vec::new();
    let flush_region = |cur: &mut Option<HashMap<String, String>>, out: &mut Vec<SfzRegion>| {
        if let Some(r) = cur.take() {
            out.push(SfzRegion { op: r });
        }
    };
    // separa em cabeçalhos <x> e pares chave=valor (valores podem ter espaços: sample=)
    let mut i = 0;
    let b = clean.as_bytes();
    while i < b.len() {
        if b[i] == b'<' {
            let Some(j) = clean[i..].find('>') else { break };
            let h = clean[i + 1..i + j].trim().to_lowercase();
            flush_region(&mut cur, &mut out);
            match h.as_str() {
                "region" => {
                    let mut r = control.clone();
                    r.extend(global.clone());
                    r.extend(master.clone());
                    r.extend(group.clone());
                    cur = Some(r);
                    level = "region";
                }
                "group" => {
                    group.clear();
                    level = "group";
                }
                "master" => {
                    master.clear();
                    group.clear();
                    level = "master";
                }
                "global" => {
                    global.clear();
                    master.clear();
                    group.clear();
                    level = "global";
                }
                "control" => {
                    level = "control";
                }
                _ => level = "other",
            }
            i += j + 1;
            continue;
        }
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        // chave
        let start = i;
        while i < b.len() && b[i] != b'=' && !b[i].is_ascii_whitespace() && b[i] != b'<' {
            i += 1;
        }
        if i >= b.len() || b[i] != b'=' {
            continue;
        }
        let key = clean[start..i].trim().to_lowercase();
        i += 1;
        // valor: até o próximo "chave=" ou "<" ou fim da linha
        let vstart = i;
        let mut vend = i;
        let mut k = i;
        while k < b.len() && b[k] != b'<' && b[k] != b'\n' {
            if b[k] == b'=' {
                // volta até o espaço antes da chave seguinte
                let mut s = k;
                while s > vstart && !b[s - 1].is_ascii_whitespace() {
                    s -= 1;
                }
                vend = s;
                break;
            }
            k += 1;
            vend = k;
        }
        let val = clean[vstart..vend].trim().to_string();
        i = vend.max(vstart);
        let target = match level {
            "region" => cur.as_mut(),
            "group" => Some(&mut group),
            "master" => Some(&mut master),
            "global" => Some(&mut global),
            "control" => Some(&mut control),
            _ => None,
        };
        if let Some(t) = target {
            // `key` vale por lokey, hikey e pitch_keycenter juntos, no mesmo nível (uma região com
            // key=64 dentro de um grupo com lokey=62 toca só na 64)
            if key == "key" {
                for k in ["lokey", "hikey", "pitch_keycenter"] {
                    t.insert(k.into(), val.clone());
                }
            }
            t.insert(key, val);
        }
    }
    flush_region(&mut cur, &mut out);
    out
}

pub(super) fn stem(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

impl Bank {
    pub fn from_sfz(path: &Path) -> Result<Self, String> {
        let text = crate::fontes::ler_texto(path)?;
        let regions: Vec<crate::fontes::Region> = parse_sfz(&text).into_iter().map(|r| r.op).collect();
        if regions.is_empty() {
            return Err("SFZ sem regiões".into());
        }
        let dir = path.parent().unwrap_or(Path::new("."));
        Self::from_regions(stem(path), &regions, dir, &|p| crate::wav::read(p))
    }

    /// Monta o instrumento a partir de regiões no formato do SFZ (SFZ, Decent Sampler, SoundFont,
    /// WAV/FLAC). `load` abre cada amostra pelo caminho (pasta `dir` + "sample").
    pub fn from_regions(name: String, regions: &[crate::fontes::Region], dir: &Path, load: &(dyn Fn(&Path) -> Result<crate::wav::Wav, String> + Sync)) -> Result<Self, String> {
        if regions.is_empty() {
            return Err("instrumento sem regiões".into());
        }
        struct R {
            file: PathBuf,
            lo: u8,
            hi: u8,
            root: u8,
            lovel: u8,
            hivel: u8,
            kind: u8,
            tune: f32,
            gain: f32,
            lp: Option<(usize, usize)>,
            lp_on: Option<bool>,
            pan: f32,
            sfz: SfzExtra,
        }
        let mut list = Vec::new();
        for r in regions {
            let get = |k: &str| r.get(k).map(|s| s.as_str());
            let Some(sample) = get("sample") else { continue };
            let default_path = get("default_path").unwrap_or("");
            let file = crate::fontes::sample_path(dir, &format!("{default_path}{sample}"));
            let key = get("key").and_then(note_number);
            let lo = get("lokey").and_then(note_number).or(key).unwrap_or(0);
            let hi = get("hikey").and_then(note_number).or(key).unwrap_or(127);
            let root = get("pitch_keycenter").and_then(note_number).or(key).unwrap_or(60);
            let num = |k: &str, d: f32| get(k).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(d);
            let trigger = get("trigger").unwrap_or("attack").to_lowercase();
            if trigger == "first" || trigger == "legato" {
                continue;
            }
            let locc64 = num("locc64", 0.0);
            let kind = if trigger.starts_with("release") {
                KIND_RELEASE
            } else if locc64 >= 64.0 {
                KIND_DAMPER
            } else {
                KIND_NORMAL
            };
            let modo = get("loop_mode").or(get("loopmode")).map(str::to_lowercase);
            let lp_on = modo.as_deref().map(|m| matches!(m, "loop_continuous" | "loop_sustain"));
            let segundos = |k: &str| get(k).and_then(|v| v.trim().parse::<f32>().ok()).filter(|t| t.is_finite()).map(|t| t.clamp(0.0, 100.0));
            let seq_len = num("seq_length", 1.0).clamp(1.0, 100.0) as u8;
            let sfz = SfzExtra {
                offset: num("offset", 0.0).max(0.0) as usize,
                attack: segundos("ampeg_attack").unwrap_or(0.0),
                release: segundos("ampeg_release"),
                keytrack: num("pitch_keytrack", 100.0).clamp(-1200.0, 1200.0),
                one_shot: modo.as_deref() == Some("one_shot"),
                seq: if seq_len > 1 { num("seq_position", 1.0).clamp(1.0, 100.0) as u8 } else { 0 },
                seq_len,
                rand: (num("lorand", 0.0).clamp(0.0, 1.0), num("hirand", 1.0).clamp(0.0, 1.0)),
            };
            // no SFZ (e no Decent Sampler) loop_end é o último quadro do loop, como no smpl do WAV:
            // aqui o fim é o quadro seguinte
            let lp = match (get("loop_start").and_then(|v| v.parse().ok()), get("loop_end").and_then(|v| v.parse::<usize>().ok())) {
                (Some(a), Some(b)) if b >= a => Some((a, b + 1)),
                _ => None,
            };
            list.push(R {
                file,
                lo,
                hi,
                root,
                lovel: num("lovel", 1.0).clamp(0.0, 127.0) as u8,
                hivel: num("hivel", 127.0).clamp(0.0, 127.0) as u8,
                kind,
                tune: num("tune", 0.0) + 100.0 * num("transpose", 0.0),
                gain: 10f32.powf(num("volume", 0.0) / 20.0) * num("amplitude", 100.0) / 100.0,
                lp,
                lp_on,
                pan: num("pan", 0.0).clamp(-100.0, 100.0),
                sfz,
            });
        }
        if list.is_empty() {
            return Err("SFZ sem amostras".into());
        }
        // cada arquivo é lido uma vez só (várias regiões podem usar o mesmo)
        let mut files: Vec<PathBuf> = list.iter().map(|r| r.file.clone()).collect();
        files.sort();
        files.dedup();
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16);
        let mut wavs: Vec<Option<Result<crate::wav::Wav, String>>> = (0..files.len()).map(|_| None).collect();
        std::thread::scope(|sc| {
            let chunk = files.len().div_ceil(threads).max(1);
            for (ci, out) in wavs.chunks_mut(chunk).enumerate() {
                let files = &files;
                sc.spawn(move || {
                    for (j, slot) in out.iter_mut().enumerate() {
                        *slot = Some(load(&files[ci * chunk + j]));
                    }
                });
            }
        });
        let wavs: Vec<Result<crate::wav::Wav, String>> = wavs
            .into_iter()
            .map(|w| match w {
                Some(Ok(w)) if w.frames() < 8 => Err("amostra vazia".to_string()),
                Some(w) => w,
                None => Err("não lida".to_string()),
            })
            .collect();
        // uma amostra que falta ou não abre não derruba o instrumento: as regiões dela ficam de
        // fora (anotadas no diag.txt); só sem nenhuma amostra boa é erro
        let mut primeiro_erro = None;
        for (f, w) in files.iter().zip(&wavs) {
            if let Err(e) = w {
                let msg = if e.contains(&*f.to_string_lossy()) { e.clone() } else { format!("{}: {e}", f.display()) };
                primeiro_erro.get_or_insert_with(|| msg.clone());
                crate::engine::diag::AMOSTRAS_PULADAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if let Ok(mut g) = crate::engine::diag::ULTIMA_PULADA.lock() {
                    *g = msg;
                }
            }
        }
        list.retain(|r| wavs[files.binary_search(&r.file).unwrap()].is_ok());
        if list.is_empty() {
            return Err(primeiro_erro.unwrap_or_else(|| "SFZ sem amostras".into()));
        }
        let mut strokes = Vec::with_capacity(list.len());
        for r in &list {
            let fi = files.binary_search(&r.file).unwrap();
            let Ok(w) = &wavs[fi] else { unreachable!() };
            let frames = w.frames();
            let l = &w.channels[0];
            let rr = w.channels.get(1).unwrap_or(l);
            let mut pcm = vec![0i16; (frames + PAD) * 2];
            let g = 8192.0 * r.gain;
            // `pan` (-100 esquerda .. 100 direita): potência constante, o centro fica como está
            let (gl, gr) = if r.pan == 0.0 {
                (g, g)
            } else {
                let a = (r.pan + 100.0) / 200.0 * std::f32::consts::FRAC_PI_2;
                (g * std::f32::consts::SQRT_2 * a.cos(), g * std::f32::consts::SQRT_2 * a.sin())
            };
            for i in 0..frames {
                pcm[2 * i] = (l[i] * gl).round().clamp(-32768.0, 32767.0) as i16;
                pcm[2 * i + 1] = (rr[i] * gr).round().clamp(-32768.0, 32767.0) as i16;
            }
            let looping = if r.lp_on == Some(false) || r.kind == KIND_RELEASE || r.sfz.one_shot {
                None
            } else {
                r.lp.or(if r.lp_on == Some(true) || r.lp_on.is_none() { w.looping.map(|(a, b)| (a, b + 1)) } else { None })
                    // loop_end escrito como o número de quadros (um além do último): o loop vai até o fim
                    .map(|(a, b)| (a, if b == frames + 1 { frames } else { b }))
                    .filter(|&(a, b)| b > a + 8 && b <= frames)
            };
            pad_do_loop(&mut pcm, frames, looping);
            strokes.push(Stroke {
                att: 127 - r.hivel,
                sr: w.sample_rate as f32,
                frames,
                pcm: pcm.into_boxed_slice(),
                looping,
                loop_x: 0.0,
                root: Some(r.root),
                tune: r.tune,
                sfz: SfzExtra { offset: r.sfz.offset.min(frames.saturating_sub(16)), ..r.sfz },
            });
        }
        let mut keys = vec![KeyMap::default(); 128];
        for note in 0..128u8 {
            let pick = |kind: u8| {
                let mut v: Vec<(u8, u16)> = list
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.kind == kind && r.lo <= note && note <= r.hi)
                    .map(|(i, r)| (127 - r.hivel, i as u16))
                    .collect();
                v.sort();
                // uma amostra por camada de força; as outras da mesma camada só entram como round
                // robin (`seq_length`, `lorand`/`hirand`), e microfones extras ficam de fora
                let mut alts: Vec<(u16, Box<[u16]>)> = Vec::new();
                for grupo in v.chunk_by(|a, b| a.0 == b.0) {
                    let mut g: Vec<u16> = grupo.iter().map(|x| x.1).filter(|&i| list[i as usize].sfz.alterna()).collect();
                    if g.len() > 1 {
                        g.sort_by_key(|&i| (list[i as usize].sfz.seq, list[i as usize].sfz.rand.0.to_bits(), i));
                        alts.push((grupo[0].1, g.into_boxed_slice()));
                    }
                }
                v.dedup_by_key(|x| x.0);
                (v.into_iter().map(|x| x.1).collect::<Vec<_>>(), alts)
            };
            let (mut normal, mut alt) = pick(KIND_NORMAL);
            let (damper, alt_d) = pick(KIND_DAMPER);
            let (release, alt_r) = pick(KIND_RELEASE);
            if normal.is_empty() {
                normal = damper.clone();
            }
            if normal.is_empty() {
                continue;
            }
            alt.extend(alt_d);
            alt.extend(alt_r);
            let _ = list[normal[0] as usize].lovel;
            keys[note as usize] = KeyMap { root: Some(list[normal[0] as usize].root), cents: 0.0, normal, damper, release, alt };
        }
        if keys.iter().all(|k| k.normal.is_empty()) {
            return Err("o SFZ não tem notas".into());
        }
        Ok(Self { name, strokes, keys, faixas: true, armario: false })
    }
}

impl Bank {
    /// Começa a nota `note` com a força `vel` (0..1): escolhe a camada de força e a amostra.
    pub fn smp_start(&self, note: u8, vel: f32, out_sr: f32) -> SmpVoice {
        let Some(km) = self.keys.get(note as usize & 127) else { return SmpVoice::default() };
        let Some(root) = km.root else { return SmpVoice::default() };
        if km.normal.is_empty() {
            return SmpVoice::default();
        }
        let loud = vel.clamp(0.0, 1.0).powf(1.6);
        let [(stroke, _), _] = KvPiano::layers(&km.normal, &self.strokes, loud);
        let s = &self.strokes[stroke as usize];
        let (root, cents) = match s.root {
            Some(r) => (r, s.tune),
            None => (root, km.cents),
        };
        let semis = if s.sfz.keytrack == 100.0 {
            f64::from(note) - f64::from(root) + f64::from(cents) / 100.0
        } else {
            (f64::from(note) - f64::from(root)) * f64::from(s.sfz.keytrack) / 100.0 + f64::from(cents) / 100.0
        };
        let nominal = 440.0 * 2f64.powf((f64::from(note) - 69.0) / 12.0);
        SmpVoice { stroke, pos: [0.0; 4], base: f64::from(s.sr) / f64::from(out_sr) * 2f64.powf(semis / 12.0) / nominal, ok: true }
    }

    /// Lê a cópia `k` da nota tocada em `hz` (interpolação de Hermite, estéreo) e avança.
    #[inline]
    pub fn smp_read(&self, v: &mut SmpVoice, k: usize, hz: f32) -> [f32; 2] {
        if !v.ok {
            return [0.0; 2];
        }
        let Some(s) = self.strokes.get(v.stroke as usize) else {
            v.ok = false;
            return [0.0; 2];
        };
        let p = v.pos[k];
        let i = p as usize;
        // no fim do loop o vizinho seguinte é o começo do loop (nas amostras Nord o loop vai até o
        // último quadro: sem isto a nota segura ficava muda ao chegar lá)
        let volta = s.looping.filter(|&(ls, le)| le > ls && i + 2 >= le);
        if volta.is_none() && i + 2 >= s.frames {
            return [0.0; 2];
        }
        let t = (p - i as f64) as f32;
        let pcm = &s.pcm;
        let at = |j: usize, c: usize| {
            let j = match volta {
                Some((ls, le)) if j >= le => ls + (j - le) % (le - ls),
                _ => j,
            };
            f32::from(pcm[2 * j + c])
        };
        let i0 = i.saturating_sub(1);
        let mut out = [0f32; 2];
        for (c, o) in out.iter_mut().enumerate() {
            let (y0, y1, y2, y3) = (at(i0, c), at(i, c), at(i + 1, c), at(i + 2, c));
            let c1 = 0.5 * (y2 - y0);
            let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
            let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
            *o = (((c3 * t + c2) * t + c1) * t + y1) * (MASTER / 8192.0);
        }
        let mut np = p + v.base * f64::from(hz.max(1.0));
        if let Some((ls, le)) = s.looping {
            if le > ls && np >= le as f64 {
                np = ls as f64 + (np - le as f64) % (le - ls) as f64;
            }
        }
        v.pos[k] = np;
        out
    }
}
