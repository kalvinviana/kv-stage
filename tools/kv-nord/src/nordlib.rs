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

mod zip;
pub use zip::*;
mod programas;
pub use programas::*;
mod catalogo;
pub use catalogo::*;

/// Separa o arquivo de backup/pacote do timbre dentro dele.
pub const SEP: &str = "::";

/// Extensões de backups e pacotes da Nord (todos são ZIP).
pub const ARCHIVES: [&str; 14] = [
    "ns4b", "ns4pbundle", "ns3fb", "np4pbundle", "np5pbundle", "ne6pbundle", "ng2pbundle", "nw2pbundle", "ns3b", "ne6b", "np4b", "np5b", "ng2b", "nw2b",
];
/// Extensões de programas Nord (o Stage 4 primeiro).
pub const PROGRAMS: [&str; 8] = ["ns4p", "ns3p", "ns3f", "np4p", "np5p", "ne6p", "ng2p", "nw2p"];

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

#[cfg(test)]
pub(crate) mod tests;
