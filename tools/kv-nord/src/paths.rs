//! Pastas do KV Stage. A raiz é C:\KV no Windows; a variável de ambiente KV_ROOT troca a raiz
//! (por exemplo D:\KV), para o KV não depender de estar instalado em C:. Fora do Windows, sem
//! KV_ROOT, cada função cai na pasta temporária, como antes.
use std::path::PathBuf;

/// Raiz do KV (KV_ROOT ou C:\KV no Windows). None fora do Windows sem KV_ROOT.
pub fn root() -> Option<PathBuf> {
    match std::env::var_os("KV_ROOT") {
        Some(v) if !v.is_empty() => Some(PathBuf::from(v)),
        _ if cfg!(windows) => Some(PathBuf::from("C:\\KV")),
        _ => None,
    }
}

/// Pasta de trabalho do motor (catálogo, listas, diag): <raiz>\KVStage\kvnord.
pub fn kvnord() -> PathBuf {
    root().map(|r| r.join("KVStage").join("kvnord")).unwrap_or_else(std::env::temp_dir)
}

/// Pasta da biblioteca: <raiz>\Biblioteca (None fora do Windows sem KV_ROOT).
pub fn biblioteca() -> Option<PathBuf> {
    root().map(|r| r.join("Biblioteca"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn raiz_padrao() {
        if std::env::var_os("KV_ROOT").is_none() {
            assert_eq!(super::root().is_some(), cfg!(windows));
            if !cfg!(windows) {
                assert_eq!(super::kvnord(), std::env::temp_dir());
            }
        }
    }
}
