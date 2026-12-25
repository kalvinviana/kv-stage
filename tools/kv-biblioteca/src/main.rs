//! KV Biblioteca – etapa 1: varre uma pasta, identifica cada fonte sonora, classifica
//! (Piano / Synth / Outros) e grava `biblioteca.json` e `relatorio.html`.
//!
//! Uso: kv-biblioteca.exe <pasta a ler> [pasta de saída]
//! Só lê os arquivos; nunca altera, move ou apaga nada na pasta lida.

mod nord;
use nord::{zip_entries, PianoCategory, PianoLabel};
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Serialize, Clone)]
struct Item {
    /// Caminho relativo à pasta lida.
    caminho: String,
    /// Nome mostrado.
    nome: String,
    /// Formato: "Nord piano (.npno)", "SFZ", ...
    formato: String,
    /// Destino sugerido: "Piano", "Synth", "Programas", "Efeitos", "Outros".
    destino: String,
    /// Categoria dentro do destino (Grand, Electric, Strings Ensemble...).
    categoria: String,
    /// Detalhes (tamanho do piano, autor, quantidade de amostras...).
    detalhes: String,
    /// "ok", "a importar", "não suportado", "erro".
    estado: String,
    tamanho_mb: f64,
}

fn read_prefix(path: &Path, n: usize) -> std::io::Result<Vec<u8>> {
    let mut f = File::open(path)?;
    let mut buf = Vec::with_capacity(n);
    (&mut f).take(n as u64).read_to_end(&mut buf)?;
    Ok(buf)
}

fn rel(root: &Path, p: &Path) -> String {
    p.strip_prefix(root).unwrap_or(p).to_string_lossy().replace('\\', "/")
}

fn folder_category(root: &Path, p: &Path) -> String {
    let r = rel(root, p.parent().unwrap_or(root));
    // tira pastas de "embalagem" do caminho (NORD/, Nova pasta/...)
    let parts: Vec<&str> = r.split('/').filter(|s| !s.is_empty()).collect();
    let skip = parts.iter().position(|s| !s.eq_ignore_ascii_case("nord")).unwrap_or(parts.len());
    parts[skip..].join(" / ")
}

fn stem(p: &Path) -> String {
    p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

fn mb(p: &Path) -> f64 {
    std::fs::metadata(p).map(|m| (m.len() as f64 / 1_048_576.0 * 10.0).round() / 10.0).unwrap_or(0.0)
}

fn guess_dest(text: &str) -> &'static str {
    let t = text.to_lowercase();
    const PIANO: [&str; 14] = ["piano", "grand", "upright", "rhodes", "wurli", "ep ", "epiano", "e-piano", "clav", "steinway", "bosendorfer", "yamaha c", "cp80", "cp-80"];
    if PIANO.iter().any(|k| t.contains(k)) { "Piano" } else { "Synth" }
}

/// Tipo de piano pelo nome das pastas ou do arquivo (o cabeçalho dos arquivos da Nord Piano Library
/// nem sempre traz o tipo certo: muitos pianos de cauda vêm marcados como Misc).
fn piano_type_from_text(t: &str) -> Option<PianoCategory> {
    let t = t.to_lowercase();
    let has = |k: &str| t.contains(k);
    if has("upright") { return Some(PianoCategory::Upright); }
    if has("clav") { return Some(PianoCategory::Clav); }
    if has("electric") || has("epiano") || has("e-piano") || has("wurli") || has("rhodes") || has("cp80") || has("egrand") { return Some(PianoCategory::Electric); }
    if has("digital") || has("digi") || has("dx7") || has("dx ") { return Some(PianoCategory::Digital); }
    if has("tuned percussion") || has("marimba") || has("vibraphone") || has("layer") { return Some(PianoCategory::Misc); }
    if has("grand") || has("forte") || has("steinway") || has("concert") { return Some(PianoCategory::Grand); }
    None
}

/// Nome a partir do arquivo: tira a versão do fim ("... Lrg 5.3" -> "... Lrg") e espaços repetidos.
fn name_from_file(p: &Path) -> String {
    let st = stem(p);
    let mut words: Vec<&str> = st.split_whitespace().collect();
    if let Some(last) = words.last() {
        if last.chars().all(|c| c.is_ascii_digit() || c == '.') && last.contains('.') { words.pop(); }
    }
    let joined = words.join(" ");
    // "Broadwood XL5.3" -> "Broadwood XL"
    let trimmed = joined.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    trimmed.trim().to_string()
}

fn npno(root: &Path, p: &Path) -> Item {
    let mut it = base(root, p, "Nord piano (.npno)", "Piano");
    it.estado = "a importar".into();
    it.nome = name_from_file(p);
    let folder = folder_category(root, p);
    match read_prefix(p, 0x80) {
        Ok(b) => {
            let header = PianoCategory::from_npno_header(&b);
            let cat = piano_type_from_text(&folder)
                .or_else(|| piano_type_from_text(&it.nome))
                .or(header)
                .unwrap_or(PianoCategory::Misc);
            it.categoria = cat.label().to_string();
            if b.len() >= 0x68 && &b[0..4] == b"CBIN" {
                let raw = String::from_utf8_lossy(&b[0x48..0x68]).trim_end_matches(['\0', ' ']).to_string();
                if raw.contains('#') {
                    let label = PianoLabel::parse(&raw);
                    if !label.model.is_empty() { it.nome = label.row_text(); }
                    it.detalhes = format!("modelo: {}", raw.replace('#', " · "));
                } else {
                    it.detalhes = "arquivo de geração anterior (5.x)".into();
                }
                if !folder.is_empty() { it.detalhes = format!("{} · pasta: {folder}", it.detalhes); }
            } else {
                it.estado = "erro".into();
                it.detalhes = "cabeçalho não reconhecido".into();
            }
        }
        Err(e) => { it.estado = "erro".into(); it.detalhes = e.to_string(); }
    }
    it
}

fn nsmp4(root: &Path, p: &Path) -> Item {
    let mut it = base(root, p, "Nord sample (.nsmp4)", "Synth");
    it.estado = "a importar".into();
    it.categoria = folder_category(root, p);
    match read_prefix(p, 1 << 20) {
        Ok(b) => {
            if b.len() >= 16 && &b[0..4] == b"CBIN" && it.categoria.is_empty() {
                it.categoria = format!("categoria Nord {}", u16::from_le_bytes([b[12], b[13]]));
            }
            if let Ok(chunks) = nord::nsmp_chunks(&b) {
                for (tag, payload) in chunks {
                    if &tag == b"\0hdr" && payload.len() >= 42 {
                        let ch = nord::Chunk { payload };
                        let s = &ch.payload[10..42];
                        let end = s.iter().position(|&x| x == 0).unwrap_or(s.len());
                        let n = String::from_utf8_lossy(&s[..end]).trim().to_string();
                        if !n.is_empty() { it.nome = n; }
                        if ch.payload.len() >= 106 {
                            let a = &ch.payload[74..106];
                            let end = a.iter().position(|&x| x == 0).unwrap_or(a.len());
                            let au = String::from_utf8_lossy(&a[..end]).trim().to_string();
                            if !au.is_empty() { it.detalhes = format!("autor: {au}"); }
                        }
                    }
                }
            }
        }
        Err(e) => { it.estado = "erro".into(); it.detalhes = e.to_string(); }
    }
    if it.categoria.is_empty() { it.categoria = "Sem categoria".into(); }
    it
}

fn nord_archive(root: &Path, p: &Path, formato: &str) -> Item {
    let mut it = base(root, p, formato, "Programas");
    it.categoria = "Pacotes e backups Nord".into();
    match zip_entries(p) {
        Ok(names) => {
            let mut count: BTreeMap<String, usize> = BTreeMap::new();
            for e in &names {
                let ext = Path::new(e).extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
                *count.entry(ext).or_default() += 1;
            }
            let pick = |k: &str| count.get(k).copied().unwrap_or(0);
            it.detalhes = format!(
                "{} programas, {} pianos, {} samples, {} presets de seção",
                pick("ns4p") + pick("ns3p"),
                pick("npno"),
                pick("nsmp4") + pick("nsmp3") + pick("nsmp"),
                pick("ns4n") + pick("ns4y") + pick("ns4o")
            );
            it.estado = "a importar".into();
        }
        Err(e) => {
            it.estado = "não suportado".into();
            it.detalhes = format!("não foi possível abrir: {e:?}").chars().take(160).collect();
        }
    }
    it
}

/// Texto de um .sfz ou .dspreset: UTF-8, ou Latin-1 (Windows antigo) quando não for UTF-8, para
/// um nome com acento não esvaziar o arquivo inteiro.
fn ler_texto(p: &Path) -> String {
    let b = std::fs::read(p).unwrap_or_default();
    let b = b.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(&b);
    match std::str::from_utf8(b) {
        Ok(t) => t.to_string(),
        Err(_) => b.iter().map(|&c| char::from(c)).collect(),
    }
}

fn sfz(root: &Path, p: &Path) -> Item {
    let txt = ler_texto(p);
    let regions = txt.matches("<region>").count();
    let mut missing = 0;
    let dir = p.parent().unwrap_or(root);
    for line in txt.lines() {
        if let Some(i) = line.find("sample=") {
            let s = line[i + 7..].trim();
            let s = s.split(" ").next().unwrap_or("").trim();
            if !s.is_empty() && !dir.join(s.replace('\\', "/")).exists() { missing += 1; }
        }
    }
    let name = stem(p);
    let mut it = base(root, p, "SFZ", guess_dest(&format!("{name} {}", folder_category(root, p))));
    it.categoria = folder_category(root, p);
    it.detalhes = format!("{regions} regiões{}", if missing > 0 { format!(", {missing} amostras não encontradas") } else { String::new() });
    it.estado = if regions == 0 { "erro".into() } else { "a importar".into() };
    it
}

fn sf2(root: &Path, p: &Path) -> Item {
    let mut it = base(root, p, "SoundFont (.sf2)", guess_dest(&stem(p)));
    it.categoria = folder_category(root, p);
    match std::fs::read(p) {
        Ok(b) if b.len() > 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"sfbk" => {
            let mut presets = Vec::new();
            if let Some(i) = b.windows(4).position(|w| w == b"phdr").filter(|&i| i + 8 <= b.len()) {
                let len = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
                let start = i + 8;
                let n = len / 38;
                for k in 0..n.saturating_sub(1) {
                    let o = start + k * 38;
                    if o + 20 > b.len() { break; }
                    let s = &b[o..o + 20];
                    let end = s.iter().position(|&x| x == 0).unwrap_or(20);
                    presets.push(String::from_utf8_lossy(&s[..end]).trim().to_string());
                }
            }
            it.detalhes = format!("{} timbres: {}", presets.len(), presets.iter().take(6).cloned().collect::<Vec<_>>().join(", "));
            it.estado = "a importar".into();
        }
        Ok(_) => { it.estado = "erro".into(); it.detalhes = "não é um SoundFont válido".into(); }
        Err(e) => { it.estado = "erro".into(); it.detalhes = e.to_string(); }
    }
    it
}

fn dspreset(root: &Path, p: &Path) -> Item {
    let txt = ler_texto(p);
    let n = txt.matches("<sample").count();
    let mut it = base(root, p, "Decent Sampler", guess_dest(&format!("{} {}", stem(p), folder_category(root, p))));
    it.categoria = folder_category(root, p);
    it.detalhes = format!("{n} amostras");
    it.estado = "a importar".into();
    it
}

fn base(root: &Path, p: &Path, formato: &str, destino: &str) -> Item {
    Item {
        caminho: rel(root, p),
        nome: stem(p),
        formato: formato.into(),
        destino: destino.into(),
        categoria: String::new(),
        detalhes: String::new(),
        estado: "ok".into(),
        tamanho_mb: mb(p),
    }
}

const AUDIO: [&str; 5] = ["wav", "aif", "aiff", "flac", "ogg"];
const LOCKED: [(&str, &str); 9] = [
    ("nki", "Kontakt"), ("nkx", "Kontakt"), ("nkc", "Kontakt"), ("nkr", "Kontakt"), ("ncw", "Kontakt"),
    ("nicnt", "Kontakt"), ("ufs", "UVI"), ("nksn", "Kontakt"), ("nkm", "Kontakt"),
];
const OTHER_NORD: [(&str, &str); 10] = [
    ("ns3fb", "Nord Stage 3"), ("ng2pbundle", "Nord Grand 2"), ("np5pbundle", "Nord Piano 5"),
    ("np4pbundle", "Nord Piano 4"), ("ne6pbundle", "Nord Electro 6"), ("nw2pbundle", "Nord Wave 2"),
    ("nw2p", "Nord Wave 2"), ("nlasbundle", "Nord Lead A1"), ("nlapbundle", "Nord Lead A1"), ("nlap", "Nord Lead A1"),
];

fn has_note_name(s: &str) -> bool {
    // C3, C#3, Db2, A0 ... ou número MIDI 21..108 isolado
    let b = s.as_bytes();
    for i in 0..b.len() {
        let c = b[i].to_ascii_uppercase();
        if (b'A'..=b'G').contains(&c) {
            let mut j = i + 1;
            if j < b.len() && (b[j] == b'#' || b[j] == b'b') { j += 1; }
            if j < b.len() && b[j] == b'-' { j += 1; }
            if j < b.len() && b[j].is_ascii_digit() {
                let before_ok = i == 0 || !b[i - 1].is_ascii_alphabetic();
                let after = j + 1;
                let after_ok = after >= b.len() || !b[after].is_ascii_digit();
                if before_ok && after_ok { return true; }
            }
        }
    }
    false
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // padrões: a pasta "Nova pasta" na área de trabalho do usuário e <raiz do KV>\Biblioteca
    // (raiz C:\KV, ou a da variável de ambiente KV_ROOT, a mesma do motor)
    let root = args.get(1).map(PathBuf::from).unwrap_or_else(|| {
        std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default().join("Desktop").join("Nova pasta")
    });
    let out = args.get(2).map(PathBuf::from).unwrap_or_else(|| {
        let kv = std::env::var_os("KV_ROOT").filter(|v| !v.is_empty()).map(PathBuf::from).unwrap_or_else(|| PathBuf::from(r"C:\KV"));
        kv.join("Biblioteca")
    });
    println!("KV Biblioteca – lendo {}", root.display());
    if !root.is_dir() {
        eprintln!("Pasta não encontrada: {}", root.display());
        pause();
        return;
    }
    std::fs::create_dir_all(&out).ok();

    let mut items: Vec<Item> = Vec::new();
    let mut audio_dirs: BTreeMap<PathBuf, (usize, usize, f64)> = BTreeMap::new(); // (arquivos, com nota, MB)
    let mut audio_names: BTreeMap<PathBuf, String> = BTreeMap::new();
    let mut locked: BTreeMap<String, (String, usize, f64)> = BTreeMap::new();
    let mut nam = 0usize;
    let mut done = 0usize;

    for e in WalkDir::new(&root).follow_links(false).into_iter().filter_map(|e| e.ok()) {
        if !e.file_type().is_file() { continue; }
        let p = e.path();
        let ext = p.extension().map(|x| x.to_string_lossy().to_lowercase()).unwrap_or_default();
        done += 1;
        if done % 200 == 0 { println!("  {done} arquivos..."); }
        let item = match ext.as_str() {
            "npno" => Some(npno(&root, p)),
            "nsmp4" | "nsmp3" | "nsmp" => Some(nsmp4(&root, p)),
            "ns4b" => Some(nord_archive(&root, p, "Backup Nord Stage 4 (.ns4b)")),
            "ns4pbundle" => Some(nord_archive(&root, p, "Pacote Nord Stage 4 (.ns4pbundle)")),
            "sfz" => Some(sfz(&root, p)),
            "sf2" => Some(sf2(&root, p)),
            "dspreset" => Some(dspreset(&root, p)),
            "nam" => { nam += 1; None }
            _ => None,
        };
        if let Some(i) = item { items.push(i); continue; }
        if let Some((_, who)) = OTHER_NORD.iter().find(|(x, _)| *x == ext) {
            let mut it = base(&root, p, &format!("Programas do {who}"), "Programas");
            it.categoria = format!("Outros teclados Nord ({who})");
            it.estado = "não suportado".into();
            it.detalhes = "programas de outro modelo de teclado; pianos e samples dentro deles podem ser aproveitados mais tarde".into();
            items.push(it);
            continue;
        }
        if let Some((_, who)) = LOCKED.iter().find(|(x, _)| *x == ext) {
            let top = rel(&root, p).split('/').take(2).collect::<Vec<_>>().join("/");
            let entry = locked.entry(top).or_insert((who.to_string(), 0, 0.0));
            entry.1 += 1;
            entry.2 += mb(p);
            continue;
        }
        let hidden = rel(&root, p).split('/').any(|c| c.starts_with('.'));
        if AUDIO.contains(&ext.as_str()) && !hidden {
            let d = p.parent().unwrap_or(&root).to_path_buf();
            let entry = audio_dirs.entry(d).or_insert((0, 0, 0.0));
            entry.0 += 1;
            if has_note_name(&stem(p)) { entry.1 += 1; }
            audio_names.entry(p.parent().unwrap_or(&root).to_path_buf()).or_insert_with(|| stem(p));
            entry.2 += mb(p);
        }
    }

    // pastas de áudio solto: multisample (nomes com nota), impulsos de reverb (IR) ou áudios avulsos
    for (d, (n, with_note, size)) in &audio_dirs {
        let r = rel(&root, d);
        let lower = r.to_lowercase();
        let (fmt, dest, estado, det) = if lower.contains("ir") && (lower.contains("ir'") || lower.contains("/ir") || lower.starts_with("ir") || lower.contains("impulse")) {
            ("Impulsos (IR)", "Efeitos", "a importar", "respostas de impulso: servem para reverb de convolução e caixas de amplificador".to_string())
        } else if *n >= 3 && *with_note * 2 >= *n {
            ("Multisample WAV/AIFF/FLAC", guess_dest(&format!("{r} {}", audio_names.get(d).cloned().unwrap_or_default())), "a importar", format!("{with_note} de {n} arquivos com nota no nome"))
        } else {
            ("Áudios avulsos", "Outros", "ok", format!("{n} arquivos sem nota no nome (não parece um instrumento)"))
        };
        items.push(Item {
            caminho: r.clone(),
            nome: d.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or(r.clone()),
            formato: fmt.into(),
            destino: dest.into(),
            categoria: folder_category(&root, &d.join("x")),
            detalhes: det,
            estado: estado.into(),
            tamanho_mb: (size * 10.0).round() / 10.0,
        });
    }
    for (top, (who, n, size)) in &locked {
        items.push(Item {
            caminho: top.clone(),
            nome: top.split('/').last().unwrap_or(top).to_string(),
            formato: format!("{who} (formato fechado)"),
            destino: "Outros".into(),
            categoria: format!("Bibliotecas {who}"),
            detalhes: format!("{n} arquivos protegidos; não dá para ler fora do {who}"),
            estado: "não suportado".into(),
            tamanho_mb: (size * 10.0).round() / 10.0,
        });
    }
    if nam > 0 {
        items.push(Item {
            caminho: String::new(), nome: format!("{nam} perfis NAM"), formato: "Neural Amp Modeler (.nam)".into(),
            destino: "Efeitos".into(), categoria: "Amplificadores".into(),
            detalhes: "capturas de amplificador; podem virar opções do AMP SIM no futuro".into(),
            estado: "ok".into(), tamanho_mb: 0.0,
        });
    }

    items.sort_by(|a, b| (dest_order(&a.destino), &a.categoria, &a.nome).cmp(&(dest_order(&b.destino), &b.categoria, &b.nome)));
    let json = serde_json::json!({ "pasta": root.to_string_lossy(), "itens": items });
    std::fs::write(out.join("biblioteca.json"), serde_json::to_string_pretty(&json).unwrap()).ok();
    let html = report(&root, &items);
    let rep = out.join("relatorio.html");
    std::fs::write(&rep, html).ok();

    println!();
    println!("Pronto: {} itens encontrados em {done} arquivos.", items.len());
    println!("Relatório: {}", rep.display());
    #[cfg(windows)]
    { let _ = std::process::Command::new("cmd").args(["/C", "start", "", &rep.to_string_lossy()]).spawn(); }
    pause();
}

fn dest_order(d: &str) -> u8 {
    match d { "Piano" => 0, "Synth" => 1, "Programas" => 2, "Efeitos" => 3, _ => 4 }
}

fn pause() {
    if std::env::var("KV_NO_PAUSE").is_ok() { return; }
    println!("Aperte Enter para fechar.");
    let _ = std::io::stdout().flush();
    let mut s = String::new();
    let _ = std::io::stdin().read_line(&mut s);
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn report(root: &Path, items: &[Item]) -> String {
    let mut groups: BTreeMap<(u8, String), BTreeMap<String, Vec<&Item>>> = BTreeMap::new();
    for it in items {
        groups.entry((dest_order(&it.destino), it.destino.clone())).or_default()
            .entry(it.categoria.clone()).or_default().push(it);
    }
    let count = |s: &str| items.iter().filter(|i| i.estado == s).count();
    let mut h = String::new();
    h.push_str("<!doctype html><html lang=\"pt-BR\"><head><meta charset=\"utf-8\"><title>KV Biblioteca – relatório</title><style>");
    h.push_str("body{font-family:Segoe UI,Arial,sans-serif;background:#141414;color:#eee;margin:0;padding:24px 32px}h1{color:#ff4040;margin:0 0 4px}h2{border-bottom:2px solid #c41f29;padding-bottom:4px;margin-top:32px}h3{color:#ff8080;margin:18px 0 6px;font-size:15px}table{border-collapse:collapse;width:100%;font-size:13px}td,th{padding:4px 8px;border-bottom:1px solid #2a2a2a;text-align:left;vertical-align:top}th{color:#aaa;font-weight:600}.ok{color:#5dff5d}.a{color:#ffd24a}.n{color:#888}.e{color:#ff5050}.sum span{display:inline-block;margin-right:18px;background:#222;padding:6px 10px;border-radius:6px}small{color:#999}");
    h.push_str("</style></head><body>");
    h.push_str(&format!("<h1>KV Biblioteca</h1><small>Pasta lida: {}</small>", esc(&root.to_string_lossy())));
    h.push_str(&format!("<p class=\"sum\"><span>{} itens</span><span class=\"ok\">{} prontos</span><span class=\"a\">{} para importar</span><span class=\"n\">{} não suportados</span><span class=\"e\">{} com erro</span></p>",
        items.len(), count("ok"), count("a importar"), count("não suportado"), count("erro")));
    for ((_, dest), cats) in &groups {
        let n: usize = cats.values().map(|v| v.len()).sum();
        h.push_str(&format!("<h2>{} <small>({n})</small></h2>", esc(dest)));
        for (cat, list) in cats {
            h.push_str(&format!("<h3>{} <small>({})</small></h3><table><tr><th>Nome</th><th>Formato</th><th>Detalhes</th><th>MB</th><th>Estado</th><th>Arquivo</th></tr>", esc(if cat.is_empty() { "—" } else { cat }), list.len()));
            for it in list {
                let cls = match it.estado.as_str() { "ok" => "ok", "a importar" => "a", "não suportado" => "n", _ => "e" };
                h.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td class=\"{cls}\">{}</td><td><small>{}</small></td></tr>",
                    esc(&it.nome), esc(&it.formato), esc(&it.detalhes), it.tamanho_mb, esc(&it.estado), esc(&it.caminho)));
            }
            h.push_str("</table>");
        }
    }
    h.push_str("</body></html>");
    h
}
