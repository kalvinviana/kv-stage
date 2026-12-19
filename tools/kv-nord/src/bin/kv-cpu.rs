//! Diz se o processador (e o Windows) aceitam a kv_nord.dll AVX2 (compilada com target-cpu=x86-64-v3).
//! O atualizador (build\Atualizar-KV.ps1) roda este programa antes de escolher a dll.
//! Saída: uma linha "avx2: sim" ou "avx2: nao (falta ...)"; código de saída 0 = pode usar a AVX2.
//! A pergunta vai direto ao processador (CPUID) e confere se o Windows salva os registradores AVX
//! (XGETBV), então não depende da versão do Windows.
fn main() {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    let falta: Vec<&str> = [
        ("avx", std::arch::is_x86_feature_detected!("avx")),
        ("avx2", std::arch::is_x86_feature_detected!("avx2")),
        ("fma", std::arch::is_x86_feature_detected!("fma")),
        ("bmi1", std::arch::is_x86_feature_detected!("bmi1")),
        ("bmi2", std::arch::is_x86_feature_detected!("bmi2")),
        ("f16c", std::arch::is_x86_feature_detected!("f16c")),
        ("lzcnt", std::arch::is_x86_feature_detected!("lzcnt")),
        ("movbe", std::arch::is_x86_feature_detected!("movbe")),
        ("xsave", std::arch::is_x86_feature_detected!("xsave")),
    ]
    .iter()
    .filter(|(_, tem)| !tem)
    .map(|(n, _)| *n)
    .collect();
    #[cfg(not(any(target_arch = "x86", target_arch = "x86_64")))]
    let falta: Vec<&str> = vec!["x86"];
    if falta.is_empty() {
        println!("avx2: sim");
    } else {
        println!("avx2: nao (falta {})", falta.join(", "));
        std::process::exit(1);
    }
}
