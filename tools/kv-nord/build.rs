//! Marca a versão do motor no momento da compilação: commit, número da rodada do GitHub Actions e
//! a data, para a tela SETTINGS mostrar qual build está rodando (ver src/versao.rs).
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    println!("cargo:rerun-if-env-changed=GITHUB_RUN_NUMBER");
    println!("cargo:rerun-if-changed=build.rs");
    // commit: o do GitHub Actions; fora dele, o do git local; sem git, "local"
    let sha = std::env::var("GITHUB_SHA")
        .ok()
        .filter(|s| !s.is_empty())
        .or_else(|| {
            Command::new("git")
                .args(["rev-parse", "HEAD"])
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        })
        .unwrap_or_else(|| "local".to_string());
    let sha: String = sha.chars().take(7).collect();
    let run = std::env::var("GITHUB_RUN_NUMBER").unwrap_or_default();
    // data e hora de Brasília (UTC-3), sem dependências
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0) - 3 * 3600;
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    let date = format!("{:02}/{:02}/{} {:02}:{:02}", d, m, y, rem / 3600, (rem % 3600) / 60);
    println!("cargo:rustc-env=KV_BUILD_SHA={sha}");
    println!("cargo:rustc-env=KV_BUILD_RUN={run}");
    println!("cargo:rustc-env=KV_BUILD_DATE={date}");
}

/// Dias desde 1970-01-01 para (ano, mês, dia) no calendário gregoriano (algoritmo de H. Hinnant).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}
