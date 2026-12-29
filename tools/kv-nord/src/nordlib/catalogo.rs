//! O catálogo da pasta NORD (catalogo.json) e os pedidos da tela.

use super::*;

pub(super) const PIANO_TYPES: [&str; 6] = ["Grand", "Upright", "Electric", "Clav", "Digital", "Misc"];
// ------------------------------------------------------------------ catálogo

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Piano,
    Sample,
    Program,
    Archive,
    /// SoundFont, Decent Sampler, WAV/FLAC: piano ou synth conforme o nome
    Other,
}

pub(super) fn ext_of(name: &str) -> String {
    Path::new(name).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

pub(super) fn kind_of(p: &Path) -> Option<Kind> {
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
pub(super) fn looks_like_piano(rel: &str) -> bool {
    let t = rel.to_lowercase();
    ["piano", "grand", "upright", "rhodes", "wurli", "epiano", "e-piano", "clav", "steinway", "bosendorfer", "cp70", "cp80", "cp-70", "cp-80", "suitcase"]
        .iter()
        .any(|k| t.contains(k))
}

pub(super) const OTHER_FORMATS: [&str; 3] = ["sfz", "dspreset", "sf2"];
/// Nome dentro do .nsmp (bloco `\0hdr`), se houver.
pub(super) fn nsmp_name(b: &[u8]) -> Option<String> {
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
pub(super) fn folder_cat(rel: &str) -> String {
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

pub(super) fn read_prefix(path: &Path, n: usize) -> Vec<u8> {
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

pub(super) fn xml_unescape(s: &str) -> String {
    s.replace("&quot;", "\"").replace("&apos;", "'").replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&")
}

pub(super) struct Walk<'a> {
    pub(super) root: &'a Path,
    pub(super) cat: Catalog,
    /// programas e os timbres que pedem (resolvidos no fim, quando o catálogo está completo)
    pub(super) pending: Vec<(Program, Vec<String>, String)>,
    /// bytes de cada programa pendente (para ler os do Stage 4 por dentro)
    pub(super) pending_bytes: Vec<Vec<u8>>,
    /// backup/pacote de cada programa pendente ("" = arquivo solto)
    pub(super) pending_base: Vec<String>,
}

impl Walk<'_> {
    pub(super) fn rel(&self, p: &Path) -> String {
        p.strip_prefix(self.root).unwrap_or(p).to_string_lossy().replace('\\', "/")
    }

    pub(super) fn dir(&mut self, d: &Path, depth: u32) {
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
    pub(super) fn other(&mut self, p: &Path) {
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

    pub(super) fn file(&mut self, p: &Path) {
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

    pub(super) fn archive(&mut self, p: &Path, rel: &str) {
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
    pub(super) fn resolve(&mut self) {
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

pub(super) fn cat_order(c: &str) -> u8 {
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

pub(super) fn js(s: &str) -> String {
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

pub(super) fn js_list(v: &[String]) -> String {
    format!("[{}]", v.iter().map(|s| js(s)).collect::<Vec<_>>().join(", "))
}

pub(super) fn sound_json(s: &Sound) -> String {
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
