//! Mostra o que há dentro de arquivos da Nord (para estudar formatos ainda não lidos, como os
//! pianos .npno da geração 5.x). Uso: kv-nord-info.exe <arquivo ou pasta> [mais...]
//! Grava também <raiz do KV>\Biblioteca\nord-info.txt (C:\KV, ou a variável KV_ROOT; fora do Windows, a pasta temporária).
use std::path::{Path, PathBuf};
fn collect(p: &Path, out: &mut Vec<PathBuf>) {
    if p.is_dir() {
        if let Ok(rd) = std::fs::read_dir(p) {
            let mut v: Vec<PathBuf> = rd.flatten().map(|e| e.path()).collect();
            v.sort();
            for x in v { collect(&x, out); }
        }
    } else if p.extension().is_some_and(|e| { let e = e.to_string_lossy().to_lowercase(); e == "npno" || e.starts_with("nsmp") }) {
        out.push(p.to_path_buf());
    }
}
fn main() {
    let mut files = Vec::new();
    for a in std::env::args().skip(1) { collect(Path::new(&a), &mut files); }
    let mut report = String::new();
    for f in &files {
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
