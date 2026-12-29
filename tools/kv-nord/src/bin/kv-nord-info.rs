//! Mostra o que há dentro de arquivos da Nord (para estudar formatos ainda não lidos, como os
//! pianos .npno da geração 5.x). Uso: kv-nord-info.exe <arquivo ou pasta> [mais...]
//! Backups e pacotes (.ns4b, .ns3b, .ns4pbundle...) são conferidos pelo CRC-32 de cada entrada:
//! o relatório diz quantas batem e lista as corrompidas (não muda nada nos arquivos).
//! Diz também se os timbres pedidos por cada programa do pacote são os da lista do meta.xml.
//! Grava também <raiz do KV>\Biblioteca\nord-info.txt (C:\KV, ou a variável KV_ROOT; fora do Windows, a pasta temporária).
use kv_nord::nordlib::{verify_zip, Conferencia, ARCHIVES};
use std::path::{Path, PathBuf};
fn ext(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}
fn collect(p: &Path, out: &mut Vec<PathBuf>) {
    if p.is_dir() {
        if let Ok(rd) = std::fs::read_dir(p) {
            let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            v.sort();
            for x in v { collect(&x, out); }
        }
    } else {
        let e = ext(p);
        if e == "npno" || e.starts_with("nsmp") || ARCHIVES.contains(&e.as_str()) {
            out.push(p.to_path_buf());
        }
    }
}
fn conferir(f: &Path) -> String {
    let lista = match verify_zip(f) {
        Ok(l) => l,
        Err(e) => return format!("== {}\nCRC: não deu para ler o pacote: {e}\n\n", f.display()),
    };
    let (mut ok, mut sem) = (0, 0);
    let mut ruins = String::new();
    for (nome, c) in &lista {
        match c {
            Conferencia::Ok => ok += 1,
            Conferencia::SemCrc => sem += 1,
            Conferencia::Errado { esperado, achado } => ruins += &format!("  CORROMPIDO: {nome} (CRC {achado:08x}, devia ser {esperado:08x})\n"),
            Conferencia::Ilegivel(e) => ruins += &format!("  ILEGIVEL: {nome} ({e})\n"),
        }
    }
    let total = lista.len();
    let resumo = if ruins.is_empty() { "OK" } else { "COM PROBLEMA" };
    let mut s = format!("== {}\nCRC: {resumo}: {ok} de {total} entradas conferidas", f.display());
    if sem > 0 {
        s += &format!(", {sem} sem CRC gravado (não dá para conferir)");
    }
    s += "\n";
    s += &ruins;
    s += "\n";
    s
}
fn main() {
    let mut files = Vec::new();
    for a in std::env::args().skip(1) { collect(Path::new(&a), &mut files); }
    let mut report = String::new();
    for f in &files {
        if ARCHIVES.contains(&ext(f).as_str()) {
            report += &conferir(f);
            if let Ok(s) = kv_nord::nordoutros::conferir_pacote(f) {
                report += &s;
                report += "\n";
            }
            continue;
        }
        let b = match std::fs::read(f) { Ok(b) => b, Err(e) => { report += &format!("== {}\nerro: {e}\n\n", f.display()); continue; } };
        report += &format!("== {}\n{}\n", f.display(), kv_nord::nordfile::describe(&b));
        if let Ok(n) = kv_nord::nordfile::Npno::parse(&b) {
            let ok = n.strokes.iter().take(5).all(|s| n.decode(s, &b).is_ok());
            report += &format!("decodificação das 5 primeiras amostras: {}\n\n", if ok { "ok" } else { "FALHOU" });
        }
    }
    print!("{report}");
    let out = kv_nord::paths::biblioteca().unwrap_or_else(std::env::temp_dir).join("nord-info.txt");
    let _ = std::fs::write(&out, &report);
    eprintln!("relatório: {}", out.display());
}
