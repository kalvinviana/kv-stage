//! Qual build do motor está rodando: o build.rs grava o commit, a rodada do GitHub Actions e a data
//! na compilação. O motor escreve isso em `kvnord\versao-motor.txt` ao abrir, e a tela SETTINGS mostra.

/// Commit (7 letras) do código que gerou esta DLL, ou "local".
pub const SHA: &str = env!("KV_BUILD_SHA");
/// Número da rodada do GitHub Actions (vazio quando compilado fora dele).
pub const RUN: &str = env!("KV_BUILD_RUN");
/// Data e hora da compilação, horário de Brasília (dd/mm/aaaa hh:mm).
pub const DATE: &str = env!("KV_BUILD_DATE");

/// Uma linha para a tela: "motor 0.1.0  build 57 (abc1234)  15/12/2026 00:20  AVX2".
pub fn text() -> String {
    let build = if RUN.is_empty() { format!("build {SHA}") } else { format!("build {RUN} ({SHA})") };
    let cpu = if cfg!(target_feature = "avx2") { "AVX2" } else { "normal" };
    format!("motor {}  {}  {}  {}", env!("CARGO_PKG_VERSION"), build, DATE, cpu)
}

#[cfg(test)]
mod tests {
    #[test]
    fn texto_tem_commit_e_data() {
        let t = super::text();
        assert!(t.starts_with("motor "));
        assert!(t.contains(super::SHA));
        assert!(super::DATE.len() == 16, "{}", super::DATE);
        assert!(super::SHA.len() <= 7 && !super::SHA.is_empty());
    }

    /// A versão do programa (projeto do HISE) e a do motor andam juntas: mude as duas.
    #[test]
    fn versao_igual_a_do_programa() {
        let xml = include_str!("../../../hise/project_info.xml");
        let tag = format!("<Version value=\"{}\"/>", env!("CARGO_PKG_VERSION"));
        assert!(xml.contains(&tag), "hise/project_info.xml e tools/kv-nord/Cargo.toml com versões diferentes");
    }
}
