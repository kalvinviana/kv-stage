//! Renderiza cenários fixos (determinísticos) para comparar o som antes/depois de otimizar.
//! Uso: kv-golden render <pasta> [filtro]   |   kv-golden compare <pasta_a> <pasta_b>
//! Para otimizar sem mudar o som: renderize antes, mude o código, renderize de novo e compare.
//! KV_GOLDEN_OS=1 (ou 2) renderiza com a SOBREAMOSTRAGEM ECONÔMICA (ou MÁXIMA);
//! `kv-golden spectrum a b` compara o espectro em bandas (para mudanças de algoritmo).
//! `kv-golden hashes [filtro]` renderiza sem gravar e escreve uma linha "cenário assinatura" por
//! cenário: o GitHub publica a lista (kv-nord/golden-ref.txt) e o build\Testar-KV.ps1 compara a do PC
//! com ela para saber se o som do PC é o mesmo, bit a bit. Além dos cenários de sempre, ele faz
//! variações de um grupo deles com a SOBREAMOSTRAGEM, a 44,1 e 96 kHz e com blocos de 32 a 512.
//! `kv-golden blocos [filtro]` confere que o som é o mesmo com qualquer tamanho de bloco
//! (correção 6.5): cada cenário com blocos de 32 a 512 contra o de 256, com as notas na amostra exata.
use kv_nord::engine::*;
use std::io::Write;
fn idx(name: &str) -> usize { (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false)).unwrap_or_else(|| panic!("{name}")) }

use kv_nord::cenarios::scenarios;

fn render(params: &[(String, f32)]) -> Vec<f32> {
    // KV_GOLDEN_OS=1|2: renderiza tudo com a SOBREAMOSTRAGEM ligada (para A/B com a desligada)
    let os = std::env::var("KV_GOLDEN_OS").ok().map(|v| v.parse().unwrap_or(0.0));
    render_cfg(params, 48_000, 256, os)
}

/// Mesmo roteiro com outra taxa, outro tamanho de bloco e, se pedir, a SOBREAMOSTRAGEM.
/// Com 48 kHz e blocos de 256 é exatamente o `render` de sempre.
fn render_cfg(params: &[(String, f32)], sr: usize, bloco: usize, os: Option<f32>) -> Vec<f32> {
    let mut e = KvEngine::new(sr as f32);
    if let Some(v) = os { e.set_param(idx("OversampleMode"), v); }
    for (k, x) in params { e.set_param(idx(k), *x); }
    let total = sr * 3;
    let (mut l, mut r) = (vec![0f32; bloco], vec![0f32; bloco]);
    let mut out = Vec::with_capacity(total * 2 + bloco * 2);
    let keys = [36u8, 48, 55, 60, 64, 67, 72, 79, 84];
    let mut c = 0;
    let mut b = 0;
    let mut soltou = false;
    while c < total {
        if b < keys.len() && c >= b * 4096 { e.note_on(keys[b], 60 + (b as u8 * 7)); b += 1; }
        if !soltou && c >= sr * 2 { for &k in &keys { e.note_off(k); } soltou = true; }
        l.fill(0.0); r.fill(0.0);
        e.render_add(&mut l, &mut r);
        for i in 0..bloco { out.push(l[i]); out.push(r[i]); }
        c += bloco;
    }
    out
}

/// Mesmo roteiro do `render_cfg`, mas com as notas na amostra exata: o bloco é cortado onde
/// cai cada nota, como o HISE faz com o MIDI. Assim o tamanho do bloco não muda o roteiro, e o
/// `blocos` pode comparar o som de um bloco com o de outro.
fn render_exato(params: &[(String, f32)], bloco: usize) -> Vec<f32> {
    let sr = 48_000usize;
    let mut e = KvEngine::new(sr as f32);
    for (k, x) in params { e.set_param(idx(k), *x); }
    let total = sr * 3;
    let keys = [36u8, 48, 55, 60, 64, 67, 72, 79, 84];
    // (amostra, nota, velocidade); velocidade 0 = soltar
    let mut ev: Vec<(usize, u8, u8)> = keys.iter().enumerate().map(|(b, &k)| (b * 4096, k, 60 + b as u8 * 7)).collect();
    for &k in &keys { ev.push((sr * 2, k, 0)); }
    let (mut l, mut r) = (vec![0f32; bloco], vec![0f32; bloco]);
    let mut out = Vec::with_capacity(total * 2);
    let (mut c, mut j) = (0usize, 0usize);
    while c < total {
        while j < ev.len() && ev[j].0 <= c {
            if ev[j].2 > 0 { e.note_on(ev[j].1, ev[j].2) } else { e.note_off(ev[j].1) }
            j += 1;
        }
        let mut m = bloco.min(total - c);
        if j < ev.len() { m = m.min(ev[j].0 - c); }
        l[..m].fill(0.0); r[..m].fill(0.0);
        e.render_add(&mut l[..m], &mut r[..m]);
        for i in 0..m { out.push(l[i]); out.push(r[i]); }
        c += m;
    }
    out
}

/// Os cenários do `hashes`: cada cenário como sempre e, no fim, variações (SOBREAMOSTRAGEM
/// ECONÔMICA e MÁXIMA, outras taxas e outros tamanhos de bloco) num grupo que cobre cada parte
/// do motor. O nome da variação vem depois de "@". Só acrescentar no fim.
fn variacoes() -> Vec<(String, Vec<(String, f32)>, usize, usize, Option<f32>)> {
    let base = scenarios();
    let mut v: Vec<_> = base.iter().map(|(n, p)| (n.clone(), p.clone(), 48_000, 256, None)).collect();
    let grupo = |n: &str| {
        n == "tudo" || n == "tudo_camadas" || n.starts_with("syn_mode") || n.starts_with("syn_motor")
            || n.starts_with("org_m") && n.ends_with("_r1") || n.starts_with("pno_m") || n == "master_chain"
            || n == "syn_w0_f0_u3_c0.6" || n == "fx_amp_2" || n == "rig_p5_a2" || n == "syn_vocoder"
    };
    for (os, nome) in [(1.0f32, "os_eco"), (2.0, "os_max")] {
        for (n, p) in base.iter().filter(|(n, _)| grupo(n)) { v.push((format!("{n}@{nome}"), p.clone(), 48_000, 256, Some(os))); }
    }
    for sr in [44_100usize, 96_000] {
        for (n, p) in base.iter().filter(|(n, _)| grupo(n)) { v.push((format!("{n}@{}k", sr / 1000), p.clone(), sr, 256, None)); }
    }
    for bloco in [32usize, 64, 480, 512] {
        for (n, p) in base.iter().filter(|(n, _)| grupo(n)) { v.push((format!("{n}@bloco{bloco}"), p.clone(), 48_000, bloco, None)); }
    }
    v
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a[1].as_str() {
        "render" => {
            std::fs::create_dir_all(&a[2]).unwrap();
            let filt = a.get(3).cloned().unwrap_or_default();
            for (name, p) in scenarios() {
                if !name.contains(&filt) { continue; }
                let o = render(&p);
                let bytes: Vec<u8> = o.iter().flat_map(|x| x.to_le_bytes()).collect();
                std::fs::File::create(format!("{}/{name}.f32", a[2])).unwrap().write_all(&bytes).unwrap();
            }
        }
        "compare" => {
            let mut worst = -999f64;
            let mut names: Vec<_> = std::fs::read_dir(&a[2]).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            names.sort();
            let rd = |p: String| -> Vec<f32> { std::fs::read(p).unwrap().chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() };
            let mut exact = 0;
            for n in &names {
                let (x, y) = (rd(format!("{}/{n}", a[2])), rd(format!("{}/{n}", a[3])));
                let (mut se, mut sd, mut md) = (0f64, 0f64, 0f64);
                let mut nonfinite = false;
                for (p, q) in x.iter().zip(&y) {
                    if !q.is_finite() { nonfinite = true; }
                    se += (*p as f64).powi(2); let d = (*p - *q) as f64; sd += d * d; md = md.max(d.abs());
                }
                if sd == 0.0 { exact += 1; continue; }
                let db = 10.0 * (sd / se.max(1e-30)).log10();
                let dbfs = 10.0 * (sd / x.len() as f64).log10();
                worst = worst.max(dbfs);
                println!("{n:32} diferença {db:7.1} dB do sinal, {dbfs:7.1} dBFS (pico {:6.1} dBFS){}", 20.0 * md.log10(), if nonfinite { " NÃO FINITO!" } else { "" });
            }
            println!("{} cenários, {} idênticos bit a bit; pior diferença {:.1} dBFS", names.len(), exact, worst);
        }
        "hashes" => {
            // FNV-1a de 64 bits sobre os bytes da saída: basta para saber se é igual bit a bit
            let filt = a.get(2).cloned().unwrap_or_default();
            for (name, p, sr, bloco, os) in variacoes() {
                if !name.contains(&filt) { continue; }
                let mut h: u64 = 0xcbf2_9ce4_8422_2325;
                for x in render_cfg(&p, sr, bloco, os) {
                    for b in x.to_le_bytes() { h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3); }
                }
                println!("{name} {h:016x}");
            }
        }
        "blocos" => {
            // Correção 6.5: o som tem de ser o mesmo com qualquer tamanho de bloco (o HISE e o
            // Windows escolhem o bloco). Renderiza cada cenário com blocos de 32 a 512, com as notas
            // na amostra exata, e compara com o de 256. Passa se for igual bit a bit ou se a
            // diferença ficar abaixo de LIMITE_DB do sinal: sobra só arredondamento de conta e o
            // fim de sons abaixo de -100 dBFS (a seção em silêncio para de ser calculada no fim do
            // bloco). Termina com erro se algum passar do limite.
            const LIMITE_DB: f64 = -90.0;
            const BLOCOS: [usize; 6] = [32, 64, 100, 128, 480, 512];
            let filt = a.get(2).cloned().unwrap_or_default();
            let lista: Vec<_> = scenarios().into_iter().filter(|(n, _)| n.contains(&filt)).collect();
            // um cenário por núcleo, na ordem da lista
            let nucleos = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).max(1);
            let prox = std::sync::atomic::AtomicUsize::new(0);
            let res: Vec<std::sync::Mutex<Vec<f64>>> = lista.iter().map(|_| std::sync::Mutex::new(Vec::new())).collect();
            std::thread::scope(|sc| {
                for _ in 0..nucleos {
                    sc.spawn(|| loop {
                        let i = prox.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= lista.len() { break; }
                        let base = render_exato(&lista[i].1, 256);
                        let mut v = Vec::new();
                        for bloco in BLOCOS {
                            let o = render_exato(&lista[i].1, bloco);
                            let (mut se, mut sd) = (0f64, 0f64);
                            for (x, y) in base.iter().zip(&o) { se += (*x as f64).powi(2); sd += ((*x - *y) as f64).powi(2); }
                            v.push(if base.len() != o.len() || !sd.is_finite() { f64::INFINITY } else if sd == 0.0 { f64::NEG_INFINITY } else { 10.0 * (sd / se.max(1e-30)).log10() });
                        }
                        *res[i].lock().unwrap() = v;
                    });
                }
            });
            let (mut iguais, mut quase, mut falhas) = (0, 0, 0);
            let mut pior = (f64::NEG_INFINITY, String::new());
            for ((name, _), r) in lista.iter().zip(&res) {
                for (db, bloco) in r.lock().unwrap().iter().zip(BLOCOS) {
                    if *db == f64::NEG_INFINITY { iguais += 1; continue; }
                    if *db > pior.0 { pior = (*db, format!("{name}, bloco {bloco}")); }
                    if *db <= LIMITE_DB { quase += 1; continue; }
                    falhas += 1;
                    println!("FALHOU {name:32} bloco {bloco:3}: diferença de {db:.1} dB do sinal");
                }
            }
            println!("{} comparações com o bloco 256: {iguais} iguais bit a bit, {quase} só com arredondamento (abaixo de {LIMITE_DB} dB do sinal), {falhas} acima", iguais + quase + falhas);
            if pior.0 > f64::NEG_INFINITY { println!("maior diferença: {:.1} dB do sinal ({})", pior.0, pior.1); }
            if falhas > 0 { std::process::exit(1); }
        }
        "spectrum" => {
            // A/B quando o algoritmo muda de propósito (ex.: sobreamostragem): o atraso dos
            // filtros impede comparar amostra a amostra, então compara o espectro médio (Welch)
            // em bandas de 1/3 de oitava (40 Hz..20 kHz) e o volume total.
            let mut names: Vec<_> = std::fs::read_dir(&a[2]).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            names.sort();
            let rd = |p: String| -> Vec<f32> { std::fs::read(p).unwrap().chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect() };
            let mut worst = (0f64, String::new());
            for n in &names {
                let (x, y) = (rd(format!("{}/{n}", a[2])), rd(format!("{}/{n}", a[3])));
                let (bx, lx) = bands(&x);
                let (by, ly) = (bands(&y).0, bands(&y).1);
                let mut maxd = 0f64;
                let mut at = 0.0;
                for (k, (p, q)) in bx.iter().zip(&by).enumerate() {
                    // só bandas com sinal (acima de -70 dBFS)
                    if p.0 > -70.0 || q.0 > -70.0 {
                        let d = q.0 - p.0;
                        if d.abs() > maxd.abs() { maxd = d; at = bx[k].1; }
                    }
                }
                let ld = ly - lx;
                if maxd.abs() > worst.0.abs() { worst = (maxd, n.clone()); }
                println!("{n:32} volume {ld:+6.2} dB; maior diferença de banda {maxd:+6.2} dB em {at:6.0} Hz");
            }
            println!("pior banda: {:+.2} dB ({})", worst.0, worst.1);
        }
        _ => {}
    }
}

/// Bandas de 1/3 de oitava ((dBFS, centro Hz)) do canal esquerdo + volume total (dBFS).
fn bands(x: &[f32]) -> (Vec<(f64, f64)>, f64) {
    let n = 8192;
    let sr = 48_000.0f64;
    let l: Vec<f32> = x.iter().step_by(2).copied().collect();
    let mut acc = vec![0f64; n / 2];
    let mut frames = 0;
    let mut i = 0;
    while i + n <= l.len() {
        let mut re: Vec<f32> = (0..n).map(|k| l[i + k] * (0.5 - 0.5 * (std::f32::consts::TAU * k as f32 / n as f32).cos())).collect();
        let mut im = vec![0f32; n];
        kv_nord::synth_engines::fft(&mut re, &mut im, false);
        for k in 0..n / 2 { acc[k] += (re[k] * re[k] + im[k] * im[k]) as f64; }
        frames += 1;
        i += n / 2;
    }
    let norm = 1.0 / (frames.max(1) as f64 * n as f64 * 0.375 * n as f64 / 2.0);
    let mut out = Vec::new();
    let mut c = 40.0f64;
    while c < 20_000.0 {
        let (lo, hi) = (c / 2f64.powf(1.0 / 6.0), c * 2f64.powf(1.0 / 6.0));
        let (k0, k1) = ((lo * n as f64 / sr) as usize, ((hi * n as f64 / sr) as usize).min(n / 2));
        let e: f64 = acc[k0..k1.max(k0 + 1)].iter().sum::<f64>() * norm;
        out.push((10.0 * e.max(1e-30).log10(), c));
        c *= 2f64.powf(1.0 / 3.0);
    }
    let tot = l.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / l.len().max(1) as f64;
    (out, 10.0 * tot.max(1e-30).log10())
}
