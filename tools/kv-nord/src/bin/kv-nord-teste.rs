//! KV Nord – teste de desempenho: abre pianos e samples Nord e mede, neste computador,
//! quanto tempo leva para abrir, decodificar tudo e quanta memória ocupa.
//!
//! Uso: kv-nord-teste.exe <arquivo ou pasta> [mais arquivos/pastas] [--saida relatorio.txt]

use kv_nord::NordFile;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn collect(p: &Path, out: &mut Vec<PathBuf>) {
    if p.is_dir() {
        if let Ok(rd) = std::fs::read_dir(p) {
            let mut v: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).collect();
            v.sort();
            for x in v {
                collect(&x, out);
            }
        }
    } else if let Some(e) = p.extension() {
        let e = e.to_string_lossy().to_lowercase();
        if e == "npno" || e == "nsmp4" {
            out.push(p.to_path_buf());
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out_path = kv_nord::paths::biblioteca().unwrap_or_else(std::env::temp_dir).join("teste-desempenho.txt");
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--saida" && i + 1 < args.len() {
            out_path = PathBuf::from(&args[i + 1]);
            i += 2;
            continue;
        }
        collect(Path::new(&args[i]), &mut files);
        i += 1;
    }
    let mut rep = String::new();
    let mut line = |s: String| {
        println!("{s}");
        rep.push_str(&s);
        rep.push('\n');
    };
    line(format!("KV Nord – teste de desempenho ({} arquivos)", files.len()));
    line("arquivo | amostras | abrir (s) | decodificar tudo (s) | áudio (min) | velocidade (x tempo real) | comprimido (MB) | aberto (MB)".into());

    let (mut tot_dec, mut tot_audio, mut tot_comp, mut tot_open) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for f in &files {
        let comp_mb = std::fs::metadata(f).map(|m| m.len() as f64 / 1_048_576.0).unwrap_or(0.0);
        let t0 = Instant::now();
        let nf = match NordFile::open(f) {
            Ok(n) => n,
            Err(e) => {
                line(format!("{} | ERRO ao abrir: {e}", f.display()));
                continue;
            }
        };
        let t_open = t0.elapsed().as_secs_f64();
        let t1 = Instant::now();
        let mut frames = 0usize;
        let mut open_bytes = 0usize;
        let mut sr = 48000u32;
        for k in 0..nf.strokes.len() {
            if let Ok((l, r)) = nf.decode(k) {
                frames += l.len();
                open_bytes += 4 * (l.len() + r.as_ref().map_or(0, |x| x.len()));
                sr = nf.strokes[k].sample_rate.max(1);
            }
        }
        let t_dec = t1.elapsed().as_secs_f64();
        let audio_s = frames as f64 / sr as f64;
        let speed = if t_dec > 0.0 { audio_s / t_dec } else { 0.0 };
        let open_mb = open_bytes as f64 / 1_048_576.0;
        tot_dec += t_dec;
        tot_audio += audio_s;
        tot_comp += comp_mb;
        tot_open += open_mb;
        line(format!(
            "{} | {} | {:.2} | {:.2} | {:.1} | {:.0}x | {:.0} | {:.0}",
            f.file_name().unwrap_or_default().to_string_lossy(),
            nf.strokes.len(),
            t_open,
            t_dec,
            audio_s / 60.0,
            speed,
            comp_mb,
            open_mb
        ));
    }
    line(format!(
        "TOTAL | decodificar: {tot_dec:.1} s | áudio: {:.0} min | velocidade média: {:.0}x tempo real | comprimido: {tot_comp:.0} MB | aberto: {tot_open:.0} MB",
        tot_audio / 60.0,
        if tot_dec > 0.0 { tot_audio / tot_dec } else { 0.0 }
    ));
    if let Some(d) = out_path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::write(&out_path, &rep);
    println!("\nResultado salvo em {}", out_path.display());
    if std::env::var("KV_NO_PAUSE").is_err() {
        println!("Aperte Enter para fechar.");
        let _ = std::io::stdout().flush();
        let mut s = String::new();
        let _ = std::io::stdin().read_line(&mut s);
    }
}
