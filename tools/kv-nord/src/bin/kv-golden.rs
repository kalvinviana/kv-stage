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
//! `kv-golden relatorio <a> <b> [saida.md]`: relatório de uma mudança de som, cenário por cenário:
//! diferença amostra a amostra, a mesma depois de alinhar o atraso (até ±2048 amostras), volume
//! (RMS), maior diferença de banda e alertas (silêncio inesperado, NaN, pico acima de 0 dBFS).
//! `kv-golden verificar <pasta>`: só os alertas, numa renderização (sai com erro se houver).
//! `kv-golden medidas <pasta> [pasta_b] [saida.md]`: números de timbre por cenário (pico, RMS,
//! brilho = centroide espectral, ataque, cauda dos últimos 0,3 s, largura estéreo); com duas
//! pastas, a diferença de B para A nos cenários que mudaram.
//! KV_SIMD=4|8 renderiza com a simulação das vozes do synth juntas (src/synth_simd.rs), em
//! qualquer comando; `kv-golden simd [filtro]` confere que ela não muda o som, bit a bit.
//! Os cenários `troca_*` mudam parâmetros com notas soando (um efeito, motor, filtro ou onda depois do outro).
//! `kv-golden trocas [quantos] [primeiro]`: sorteia histórias (parâmetros, efeitos, motores, notas,
//! pedal, bend e tamanho de bloco mudando com o som tocando) e confere cada uma com o SIMD desligado, em
//! 4 e em 8: som igual bit a bit, sem NaN e sem passar de 0 dBFS. Quando uma falha, corta a história até
//! sobrar só o que causa o problema e mostra. O mesmo número é sempre a mesma história.
//! `kv-golden analisar <pasta> [pasta_b] [saida.md]`: volume percebido (LUFS), pico entre as amostras,
//! estéreo e soma em mono, nível parado, corte no teto e estalos. Com duas pastas, mostra o que mudou e
//! sai com erro se apareceu estalo, corte ou nível parado que não havia.
//! `kv-golden pagina <a> <b> <saida.html> [quantos]`: página para ouvir antes, depois e só a diferença, com a
//! forma da onda e o espectrograma dos cenários que mais mudaram (12, se não disser).
//! `kv-golden compare a b <limite>`: com o limite (dBFS, ex.: -100), sai com erro se passar dele.
//! `kv-golden sujeira [quantos] [filtro]`: abre o cenário num motor que já tocou de tudo e compara com um motor
//! novo (nota presa, volume e timbre); depois muda parâmetros de outra linha de execução enquanto toca.
//! `kv-golden midi <arquivo.mid> <saida.wav> [cenário] [Nome=valor...]`: toca um arquivo MIDI no motor.
//! `kv-golden ensaio`: como um som se comporta (força, faixa de teclas, soltura, pedais, repetição, timbre), no motor
//! ou em qualquer outro instrumento que toque o mesmo MIDI (src/ensaio.rs, docs/testes-audio.md):
//! `ensaio roteiro <saida.mid|.json> [partes]`, `ensaio tocar <saida.wav> [cenário] [Nome=valor...] [piano=arquivo]`,
//! `ensaio medir [tipo=acustico|eletrico|cp|wurlitzer|orgao|livre] <nome>=<a.wav> [<nome>=<b.wav>...] [saida.html|.md|.json...]`
//! (o primeiro é a referência dos outros) e `ensaio motores [filtro] [pasta]` (cada piano, órgão e motor de synth do KV).
//! Efeitos (src/efeito.rs): `ensaio efeitos [filtro]` (cada efeito do KV), `ensaio efeito <nome>=<sem.wav>,<com.wav> [...]`
//! (as duas gravações do roteiro `partes=efeitos`) e `ensaio ir <arquivo.wav|pasta>...`.
//! `partes=forca,pedais` faz só essas, e tem de ser igual ao tocar e ao medir.
//! `kv-golden cobertura [filtro]`: parâmetros do motor que nenhum cenário mexe.
//! `kv-golden sensibilidade [filtro] [todos]`: quanto cada parâmetro sem cenário (com "todos", cada
//! parâmetro) muda o som sozinho, num som de base da seção dele, ordenado do que mais muda.
//! `kv-golden efetivo [filtro] [detalhes]`: tira um parâmetro de cada vez de cada cenário e lista os
//! que não mudam o som de nenhum cenário (sai com erro se houver): um parâmetro assim está na lista,
//! mas não está sendo testado de verdade. Com "detalhes", também em quais cenários cada um não muda.
//! Roteiros (dez/2026): o pseudoparâmetro "Roteiro" de cada cenário escolhe o que se toca (arpejo,
//! pedal, nota repetida, curva de força, pontas do teclado, staccato, trilo, acordes; ver
//! `cenarios::ROTEIROS`) e "BancoTeste" abre no piano um banco de amostras gerado (piano de
//! amostras testável sem os arquivos da Nord). KV_GOLDEN_ROTEIRO=n|nome toca qualquer cenário com
//! outro roteiro (ex.: KV_GOLDEN_ROTEIRO=pedal kv-golden render pasta pno_m1).
use kv_nord::engine::*;
use std::io::Write;
fn idx(name: &str) -> usize { (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false)).unwrap_or_else(|| panic!("{name}")) }

use kv_nord::cenarios::{eventos_do, preparar, scenarios, tocar, ROTEIROS};

fn render(params: &[(String, f32)]) -> Vec<f32> {
    // KV_GOLDEN_OS=1|2: renderiza tudo com a SOBREAMOSTRAGEM ligada (para A/B com a desligada)
    let os = std::env::var("KV_GOLDEN_OS").ok().map(|v| v.parse().unwrap_or(0.0));
    render_cfg(params, 48_000, 256, os)
}

/// Mesmo roteiro com outra taxa, outro tamanho de bloco e, se pedir, a SOBREAMOSTRAGEM.
/// Com 48 kHz e blocos de 256 é exatamente o `render` de sempre.
fn render_cfg(params: &[(String, f32)], sr: usize, bloco: usize, os: Option<f32>) -> Vec<f32> {
    render_simd(params, sr, bloco, os, None).0
}

/// `render_cfg` com a simulação de SIMD escolhida aqui (vozes por vez) ou, com
/// `None`, a do KV_SIMD. Devolve também as amostras do synth feitas [uma voz por vez, em SIMD].
fn render_simd(params: &[(String, f32)], sr: usize, bloco: usize, os: Option<f32>, simd: Option<u8>) -> (Vec<f32>, [u64; 2]) {
    let mut e = KvEngine::new(sr as f32);
    match simd {
        Some(n) => e.set_simd(n),
        None => e.simd_do_ambiente(),
    };
    if let Some(v) = os { e.set_param(idx("OversampleMode"), v); }
    let rot = roteiro_de(&e, params);
    let total = sr * 3;
    let (mut l, mut r) = (vec![0f32; bloco], vec![0f32; bloco]);
    let mut out = Vec::with_capacity(total * 2 + bloco * 2);
    // os acontecimentos entram no começo do bloco em que caem (como sempre foi no kv-golden)
    let ev = eventos_do(params, rot, sr);
    let (mut c, mut j) = (0usize, 0usize);
    while c < total {
        while j < ev.len() && ev[j].0 <= c { tocar(&mut e, ev[j].1); j += 1; }
        l.fill(0.0); r.fill(0.0);
        e.render_add(&mut l, &mut r);
        for i in 0..bloco { out.push(l[i]); out.push(r[i]); }
        c += bloco;
    }
    let q = e.simd_quadros();
    (out, q)
}

/// Aplica os parâmetros do cenário (e abre o banco de teste, se pedir) e devolve o roteiro.
/// KV_GOLDEN_ROTEIRO=n (ou o nome, ex.: pedal) toca qualquer cenário com outro roteiro.
fn roteiro_de(e: &KvEngine, params: &[(String, f32)]) -> usize {
    let rot = preparar(e, params);
    match std::env::var("KV_GOLDEN_ROTEIRO") {
        Ok(v) => v.parse::<usize>().ok().or_else(|| ROTEIROS.iter().position(|n| *n == v)).unwrap_or_else(|| panic!("roteiro desconhecido: {v} (use 0..{} ou {:?})", ROTEIROS.len() - 1, ROTEIROS)).min(ROTEIROS.len() - 1),
        Err(_) => rot,
    }
}

/// Mesmo roteiro do `render_cfg`, mas com as notas na amostra exata: o bloco é cortado onde
/// cai cada nota, como o HISE faz com o MIDI. Assim o tamanho do bloco não muda o roteiro, e o
/// `blocos` pode comparar o som de um bloco com o de outro.
fn render_exato(params: &[(String, f32)], bloco: usize) -> Vec<f32> {
    let sr = 48_000usize;
    let mut e = KvEngine::new(sr as f32);
    e.simd_do_ambiente();
    let rot = roteiro_de(&e, params);
    let total = sr * 3;
    let ev = eventos_do(params, rot, sr);
    let (mut l, mut r) = (vec![0f32; bloco], vec![0f32; bloco]);
    let mut out = Vec::with_capacity(total * 2);
    let (mut c, mut j) = (0usize, 0usize);
    while c < total {
        while j < ev.len() && ev[j].0 <= c {
            tocar(&mut e, ev[j].1);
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
        // (as trocas também: o erro das notas roubadas com o REALISMO só aparecia com ela ligada)
        for (n, p) in base.iter().filter(|(n, _)| grupo(n) || n.starts_with("troca_")) { v.push((format!("{n}@{nome}"), p.clone(), 48_000, 256, Some(os))); }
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
    match a.get(1).map(String::as_str).unwrap_or("") {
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
            if let Some(lim) = a.get(4) {
                let lim: f64 = lim.parse().unwrap_or_else(|_| panic!("limite inválido: {lim}"));
                if !(worst <= lim) { println!("passa do limite de {lim} dBFS"); std::process::exit(1); }
            }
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
            // Roteiros novos (pedal, staccato...) com o CALOR ligado: o CALOR do piano e o do
            // master levam um resto de -180 dB, que depende do bloco em que uma corda simpática ou
            // a voz do Rhodes param de ser calculadas, até uns -83 dB do sinal no ataque seguinte
            // (medido em 21/12/2026: com os dois CALOR desligados fica abaixo de -90 dB). Até isso ser
            // resolvido (docs/piano-analise.md), esses cenários têm o limite LIMITE_ROTEIRO_DB e
            // aparecem à parte no resumo.
            const LIMITE_ROTEIRO_DB: f64 = -80.0;
            let (mut iguais, mut quase, mut falhas, mut tolerados) = (0, 0, 0, 0);
            let mut pior = (f64::NEG_INFINITY, String::new());
            for ((name, p), r) in lista.iter().zip(&res) {
                let roteiro_novo = kv_nord::cenarios::separar(p).0 != 0;
                for (db, bloco) in r.lock().unwrap().iter().zip(BLOCOS) {
                    if *db == f64::NEG_INFINITY { iguais += 1; continue; }
                    if *db > pior.0 { pior = (*db, format!("{name}, bloco {bloco}")); }
                    if *db <= LIMITE_DB { quase += 1; continue; }
                    if roteiro_novo && *db <= LIMITE_ROTEIRO_DB { tolerados += 1; continue; }
                    falhas += 1;
                    println!("FALHOU {name:32} bloco {bloco:3}: diferença de {db:.1} dB do sinal");
                }
            }
            println!("{} comparações com o bloco 256: {iguais} iguais bit a bit, {quase} só com arredondamento (abaixo de {LIMITE_DB} dB do sinal), {tolerados} entre {LIMITE_DB} e {LIMITE_ROTEIRO_DB} dB nos roteiros novos (CALOR), {falhas} acima", iguais + quase + tolerados + falhas);
            if pior.0 > f64::NEG_INFINITY { println!("maior diferença: {:.1} dB do sinal ({})", pior.0, pior.1); }
            if falhas > 0 { std::process::exit(1); }
        }
        "simd" => {
            // Simulação de SIMD (vozes do synth e contas dos efeitos juntas): em todos os cenários, o
            // som com 4 e com 8 por vez tem de ser igual, bit a bit, ao de sempre.
            let filt = a.get(2).cloned().unwrap_or_default();
            // cada cenário com a SOBREAMOSTRAGEM desligada, econômica e máxima (KV_GOLDEN_OS escolhe uma)
            let modos: Vec<f32> = std::env::var("KV_GOLDEN_OS").ok().and_then(|v| v.parse().ok()).map_or(vec![0.0, 1.0, 2.0], |v| vec![v]);
            let lista: Vec<_> = scenarios().into_iter().filter(|(n, _)| n.contains(&filt)).flat_map(|(n, p)| modos.iter().map(|&m| (format!("{n} [{}]", ["desligada", "econômica", "máxima"][m as usize]), p.clone(), m)).collect::<Vec<_>>()).collect();
            let nucleos = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).max(1);
            let prox = std::sync::atomic::AtomicUsize::new(0);
            // por cenário: amostras do synth em SIMD e as larguras em que o som mudou
            let res: Vec<std::sync::Mutex<(f64, Vec<u8>)>> = lista.iter().map(|_| Default::default()).collect();
            std::thread::scope(|sc| {
                for _ in 0..nucleos {
                    sc.spawn(|| loop {
                        let i = prox.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= lista.len() { break; }
                        let r = |n| render_simd(&lista[i].1, 48_000, 256, Some(lista[i].2), Some(n));
                        let (o8, q) = r(8);
                        let (o0, o4) = (r(0).0, r(4).0);
                        let igual = |x: &[f32]| x.len() == o0.len() && x.iter().zip(&o0).all(|(p, q)| p.to_bits() == q.to_bits());
                        let mudou = [(4u8, &o4), (8, &o8)].iter().filter(|(_, o)| !igual(o)).map(|(n, _)| *n).collect();
                        *res[i].lock().unwrap() = (q[1] as f64, mudou);
                    });
                }
            });
            let (mut cobertos, mut mudaram) = (0, 0);
            for ((nome, _, _), r) in lista.iter().zip(&res) {
                let r = r.lock().unwrap();
                if r.0 > 0.0 { cobertos += 1; }
                if !r.1.is_empty() { mudaram += 1; println!("MUDOU {nome:44} com {:?} vozes por vez", r.1); }
            }
            println!("{} casos (cenário x modo), {cobertos} com vozes do synth em SIMD; {} iguais bit a bit com 4 e com 8 por vez, {mudaram} mudaram", lista.len(), lista.len() - mudaram);
            if mudaram > 0 { std::process::exit(1); }
        }
        "trocas" => {
            // muitos motores ao mesmo tempo: cada um numa thread só
            std::env::set_var("KV_NUCLEOS", "1");
            let num = |i: usize, d: u32| a.get(i).map_or(d, |v| v.parse().unwrap_or_else(|_| panic!("número inválido: {v}")));
            let (n, ini) = (num(2, 200), num(3, 0));
            let nucleos = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).max(1);
            let prox = std::sync::atomic::AtomicU32::new(ini);
            let falhas = std::sync::Mutex::new(Vec::new());
            let mudas = std::sync::atomic::AtomicU32::new(0);
            std::thread::scope(|sc| {
                for _ in 0..nucleos {
                    sc.spawn(|| loop {
                        let caso = prox.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if caso >= ini + n { break; }
                        let h = kv_nord::trocas::historia(caso);
                        let (problema, soou) = h.problema();
                        if !soou { mudas.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
                        if let Some(p) = problema {
                            let curta = h.reduzir(std::time::Duration::from_secs(20));
                            falhas.lock().unwrap().push((caso, p, curta.texto()));
                        }
                    });
                }
            });
            let mut f = falhas.into_inner().unwrap();
            f.sort();
            for (caso, p, t) in &f { println!("FALHOU história {caso}: {p}\n    basta isto: {t}"); }
            println!("{n} histórias ({ini} a {}), {} mudas; {} certas, {} com problema", ini + n - 1, mudas.into_inner(), n as usize - f.len(), f.len());
            if !f.is_empty() { std::process::exit(1); }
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
        "relatorio" => {
            let saida = a.get(4).cloned();
            let txt = relatorio(&a[2], &a[3]);
            match saida {
                Some(f) => { std::fs::write(&f, &txt).unwrap(); println!("relatório em {f}"); }
                None => print!("{txt}"),
            }
        }
        "verificar" => {
            let mut names: Vec<_> = std::fs::read_dir(&a[2]).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            names.sort();
            let mut n_alertas = 0;
            for n in &names {
                let x = ler(&format!("{}/{n}", a[2]));
                for al in alertas(&x, None) { println!("{n:32} {al}"); n_alertas += 1; }
            }
            println!("{} cenários, {n_alertas} alertas", names.len());
            if n_alertas > 0 { std::process::exit(1); }
        }
        "medidas" => {
            // números de timbre de cada cenário (e a diferença, com duas pastas): para ouvir com
            // os olhos o que uma mudança de som fez (mais brilho? cauda mais curta? mais largo?)
            let txt = medidas(&a[2], a.get(3).filter(|x| !x.ends_with(".md")).map(|x| x.as_str()));
            match a.iter().skip(3).find(|x| x.ends_with(".md")) {
                Some(f) => { std::fs::write(f, &txt).unwrap(); println!("medidas em {f}"); }
                None => print!("{txt}"),
            }
        }
        "analisar" => {
            let db = a.get(3).filter(|x| !x.ends_with(".md")).map(|x| x.as_str());
            let (txt, novos) = analisar(&a[2], db);
            match a.iter().skip(3).find(|x| x.ends_with(".md")) {
                Some(f) => { std::fs::write(f, &txt).unwrap(); println!("análise em {f}"); }
                None => print!("{txt}"),
            }
            if novos > 0 { std::process::exit(1); }
        }
        "pagina" => {
            let quantos = a.get(5).map_or(12, |v| v.parse().unwrap_or_else(|_| panic!("número inválido: {v}")));
            pagina(&a[2], &a[3], &a[4], quantos);
        }
        "sujeira" => {
            std::env::set_var("KV_NUCLEOS", "1");
            let n: usize = a.get(2).map_or(60, |v| v.parse().unwrap_or_else(|_| panic!("número inválido: {v}")));
            let filt = a.get(3).cloned().unwrap_or_default();
            let todos: Vec<_> = scenarios().into_iter().filter(|(x, _)| x.contains(&filt) && !x.starts_with("troca_")).collect();
            // espalhados pela lista toda, para passar por todas as seções
            let lista: Vec<_> = (0..n.min(todos.len())).map(|i| &todos[i * todos.len() / n.min(todos.len())]).collect();
            use kv_nord::trocas::{historia, sujeira, Historia, Sujeira};
            let compara = |a: &Sujeira, b: &Sujeira| {
                let mut v = Vec::new();
                let vol = rms_dbfs(&b.som) - rms_dbfs(&a.som);
                if rms_dbfs(&a.som).max(rms_dbfs(&b.som)) > -80.0 && vol.abs() > SUJEIRA_VOLUME_DB { v.push(format!("volume {vol:+.1} dB")); }
                let (hz, d) = pior_banda(&a.som, &b.som, -50.0);
                if d.abs() > SUJEIRA_BANDA_DB { v.push(format!("{d:+.1} dB em {hz:.0} Hz")); }
                v
            };
            let res = em_paralelo(lista.len(), |i| {
                let p = &lista[i].1;
                let fase = sujeira_de_fase(p);
                let novo = sujeira(p, None, 0);
                // quanto o cenário já varia sozinho: só se precisar
                let outros = std::cell::OnceCell::new();
                let ve = |h: &Historia| {
                    let s = sujeira(p, Some(h), 0);
                    let mut v = Vec::new();
                    if let Some(k) = (0..NUM_PARAMS).find(|&k| s.valores[k] != novo.valores[k]) { v.push(format!("{} não voltou ao valor do programa", param_info(k).unwrap().0)); }
                    let outros = || outros.get_or_init(|| (1..9).map(|n| sujeira(p, None, n)).collect::<Vec<_>>());
                    // (um DELAY com a realimentação no máximo repete para sempre: aí o cenário também não cala sozinho)
                    if s.resto > -80.0 && outros().iter().all(|o| s.resto > o.resto + 12.0) { v.push(format!("não calou: {:.0} dBFS seis segundos depois de soltar tudo", s.resto)); }
                    let d = if fase.is_some() { Vec::new() } else { compara(&novo, &s) };
                    // fora do que o cenário já varia sozinho, e continua assim depois de outras notas (não foi
                    // só uma coincidência de fases): é sujeira
                    let fora = |s: &Sujeira| !outros().iter().chain([&novo]).any(|o| compara(o, s).is_empty());
                    if !d.is_empty() && fora(&s) && (1..7).all(|n| fora(&sujeira(p, Some(h), n))) { v.extend(d); }
                    v
                };
                let h = historia(i as u32);
                let mut v = ve(&h);
                if !v.is_empty() {
                    let c = h.reduzir_por(std::time::Duration::from_secs(40), |h| !ve(h).is_empty());
                    v.push(format!("\n    basta antes: {}", c.texto()));
                }
                v
            });
            let mut falhas = 0;
            for ((nome, _), v) in lista.iter().zip(&res) {
                if v.is_empty() { continue; }
                if let Some((_, por)) = SUJEIRA_CONHECIDA.iter().find(|c| c.0 == nome) { println!("conhecido {nome}: {por}"); continue; }
                falhas += 1;
                println!("SUJO {nome:32} {}", v.join("; "));
            }
            let mut livres = std::collections::BTreeMap::new();
            for (_, p) in &lista {
                if let Some(por) = sujeira_de_fase(p) { *livres.entry(por).or_insert(0) += 1; }
            }
            for (por, n) in &livres { println!("{n} com a fase livre, só os parâmetros e o silêncio conferidos: {por}"); }
            let linhas: Vec<_> = em_paralelo(24, |i| kv_nord::trocas::duas_linhas(i as u32)).into_iter().enumerate().filter_map(|(i, e)| e.map(|e| (i, e))).collect();
            for (i, e) in &linhas { println!("FALHOU duas linhas, caso {i}: {e}"); }
            println!("{} cenários depois de outro programa: {} soam como num motor novo, {falhas} não; 24 casos com a tela mudando parâmetros ao mesmo tempo: {} com problema", lista.len(), lista.len() - falhas, linhas.len());
            if falhas + linhas.len() > 0 { std::process::exit(1); }
        }
        "midi" => {
            const SR: usize = 48_000;
            let ev = kv_nord::analise::ler_midi(&std::fs::read(&a[2]).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", a[2]));
            let mut e = KvEngine::new(SR as f32);
            for p in a.iter().skip(4) {
                match p.split_once('=') {
                    Some((k, v)) => e.set_param(idx(k), v.parse().unwrap_or_else(|_| panic!("valor inválido: {p}"))),
                    None => { let (_, c) = scenarios().into_iter().find(|(n, _)| n == p).unwrap_or_else(|| panic!("cenário desconhecido: {p}")); preparar(&e, &c); }
                }
            }
            // o arquivo todo e mais 4 s de cauda (no máximo 20 minutos)
            let total = ((ev.last().map_or(0.0, |x| x.0) + 4.0).min(1200.0) * SR as f64) as usize;
            let (mut out, mut c, mut j) = (Vec::with_capacity(total * 2), 0usize, 0usize);
            let na = |j: usize| ev.get(j).map_or(usize::MAX, |x| (x.0 * SR as f64) as usize);
            while c < total {
                while na(j) <= c { tocar(&mut e, ev[j].1); j += 1; }
                let m = 256.min(total - c).min(na(j) - c);
                let (mut l, mut r) = ([0f32; 256], [0f32; 256]);
                e.render_add(&mut l[..m], &mut r[..m]);
                for i in 0..m { out.push(l[i]); out.push(r[i]); }
                c += m;
            }
            std::fs::write(&a[3], kv_nord::analise::wav16(&out, SR as u32)).unwrap();
            let m = kv_nord::analise::analisar(&out);
            println!("{} acontecimentos, {:.1} s em {}; {:.1} LUFS, pico real {:.1} dBTP", ev.len(), total as f64 / SR as f64, a[3], m.lufs, m.pico_real);
        }
        "ensaio" => ensaio(&a[2..]),
        "cobertura" => {
            // quais parâmetros do motor nenhum cenário mexe (o kv-golden não veria mudança neles)
            let lista = scenarios();
            let usados: std::collections::HashSet<String> = lista.iter().flat_map(|(_, p)| p.iter().map(|(k, _)| k.split('@').next().unwrap_or(k).to_string())).collect();
            let mut faltam: Vec<String> = Vec::new();
            let mut total = 0;
            for i in 0..NUM_PARAMS {
                let Some((nome, ..)) = param_info(i) else { continue };
                if nome.contains("Reserved") { continue; }
                total += 1;
                if !usados.contains(&nome) { faltam.push(nome); }
            }
            println!("{} cenários; {} de {total} parâmetros mexidos por algum cenário; {} nunca:", lista.len(), total - faltam.len(), faltam.len());
            let filt = a.get(2).cloned().unwrap_or_default();
            for n in faltam.iter().filter(|n| n.contains(&filt)) { println!("  {n}"); }
            println!("roteiros: {}", ROTEIROS.iter().enumerate().map(|(i, n)| format!("{i} {n}")).collect::<Vec<_>>().join(", "));
        }
        "sensibilidade" => {
            // quanto cada parâmetro sem cenário muda o som: cada um sozinho, num som de base da
            // seção dele, longe do padrão; ordenado do que mais muda para o que menos muda
            let lista = scenarios();
            let usados: std::collections::HashSet<String> = lista.iter().flat_map(|(_, p)| p.iter().map(|(k, _)| k.split('@').next().unwrap_or(k).to_string())).collect();
            let filt = a.get(2).cloned().unwrap_or_default();
            let todos = a.get(3).map(|x| x == "todos").unwrap_or(false);
            let nomes: Vec<(String, f32, f32, f32)> = (0..NUM_PARAMS).filter_map(param_info).filter(|p| !p.0.contains("Reserved") && p.0.contains(&filt) && (todos || !usados.contains(&p.0))).collect();
            let res = em_paralelo(nomes.len(), |i| {
                let (n, lo, hi, def) = &nomes[i];
                let Some(base) = base_sensibilidade(n) else { return (n.clone(), f32::NAN, f64::NAN, "sem base") };
                let x = longe_do_padrao(*lo, *hi, *def);
                let b = render(&base);
                let mut p = base.clone();
                p.retain(|(k, _)| k != n);
                p.push((n.clone(), x));
                let o = render(&p);
                let (mut se, mut sd) = (0f64, 0f64);
                for (u, w) in b.iter().zip(&o) { se += (*u as f64).powi(2); sd += ((*u - *w) as f64).powi(2); }
                let db = if !sd.is_finite() || o.iter().any(|v| !v.is_finite()) { f64::INFINITY } else if sd == 0.0 { f64::NEG_INFINITY } else { 10.0 * (sd / se.max(1e-30)).log10() };
                (n.clone(), x, db, "")
            });
            let mut r = res;
            r.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal));
            for (n, x, db, nota) in &r {
                if !nota.is_empty() { println!("{n:28} {nota}"); } else if db.is_infinite() && *db > 0.0 { println!("{n:28} = {x:<9} NÃO FINITO"); } else if *db == f64::NEG_INFINITY { println!("{n:28} = {x:<9} igual bit a bit"); } else { println!("{n:28} = {x:<9} {db:7.1} dB"); }
            }
        }
        "efetivo" => {
            // cada parâmetro dos cenários muda o som de pelo menos um deles? Tira o parâmetro de
            // um cenário (fica o padrão) e compara. Os que nunca mudam o som estão na lista, mas
            // não estão sendo testados de verdade.
            let filt = a.get(2).cloned().unwrap_or_default();
            let lista: Vec<_> = scenarios().into_iter().filter(|(n, _)| n.contains(&filt)).collect();
            let pseudo = |k: &str| k.contains('@') || k == "Roteiro" || k == "BancoTeste" || k == "Controles";
            let casos: Vec<(usize, String)> = lista.iter().enumerate().flat_map(|(c, (_, p))| {
                let mut ks: Vec<String> = p.iter().map(|(k, _)| k.clone()).filter(|k| !pseudo(k)).collect();
                ks.dedup();
                ks.into_iter().map(move |k| (c, k))
            }).collect();
            let bases = em_paralelo(lista.len(), |c| render(&lista[c].1));
            let res = em_paralelo(casos.len(), |i| {
                let (c, k) = &casos[i];
                let mut p = lista[*c].1.clone();
                p.retain(|(n, _)| n != k);
                render(&p) != bases[*c]
            });
            let mut muda: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
            let mut nao: std::collections::BTreeMap<&str, Vec<&str>> = std::collections::BTreeMap::new();
            for (i, &m) in res.iter().enumerate() {
                let (c, k) = &casos[i];
                if m { muda.entry(k).or_default().push(&lista[*c].0); } else { nao.entry(k).or_default().push(&lista[*c].0); }
            }
            let sem: Vec<_> = nao.iter().filter(|(k, _)| !muda.contains_key(*k)).collect();
            for (k, cs) in &sem { println!("{k:28} não muda o som em nenhum cenário ({})", cs.join(", ")); }
            if a.get(3).map(|x| x == "detalhes").unwrap_or(false) {
                for (k, cs) in &nao { if muda.contains_key(*k) { println!("{k:28} não muda o som em: {}", cs.join(", ")); } }
            }
            println!("{} cenários; {} parâmetros diferentes mudam o som de algum cenário; {} não mudam em nenhum", lista.len(), muda.len(), sem.len());
            if !sem.is_empty() { std::process::exit(1); }
        }
        _ => {
            eprintln!("uso: kv-golden render|compare|hashes|blocos|simd|trocas|sujeira|spectrum|relatorio|verificar|medidas|analisar|pagina|midi|ensaio|cobertura|sensibilidade|efetivo (ver o começo de kv-golden.rs)");
            std::process::exit(2);
        }
    }
}

/// Toca o ensaio no motor, com cada acontecimento na amostra exata.
fn toca_ensaio(e: &mut KvEngine, en: &kv_nord::ensaio::Ensaio) -> Vec<f32> {
    let sr = kv_nord::ensaio::SR;
    let total = (en.dur * sr as f64) as usize;
    let na = |j: usize| en.eventos.get(j).map_or(usize::MAX, |x| (x.0 * sr as f64).round() as usize);
    let (mut out, mut c, mut j) = (Vec::with_capacity(total * 2), 0, 0);
    while c < total {
        while na(j) <= c { tocar(e, en.eventos[j].1); j += 1; }
        let m = 256.min(total - c).min(na(j) - c);
        let (mut l, mut r) = ([0f32; 256], [0f32; 256]);
        e.render_add(&mut l[..m], &mut r[..m]);
        for i in 0..m { out.push(l[i]); out.push(r[i]); }
        c += m;
    }
    out
}

use kv_nord::ensaio::Tipo;
/// (nome, seção, parâmetro que escolhe o motor, valor, o que se espera dele)
const ENSAIO_MOTORES: [(&str, &str, &str, f32, Tipo); 41] = [
    ("piano-amostras", "Piano", "PianoModel", 0.0, Tipo::Acustico),
    ("piano-rhodes", "Piano", "PianoModel", 1.0, Tipo::Eletrico),
    ("piano-suitcase", "Piano", "PianoModel", 2.0, Tipo::Eletrico),
    ("piano-wurlitzer", "Piano", "PianoModel", 3.0, Tipo::Wurlitzer),
    ("piano-clavinet", "Piano", "PianoModel", 4.0, Tipo::Eletrico),
    ("piano-cp70", "Piano", "PianoModel", 5.0, Tipo::Cp),
    ("piano-cp80", "Piano", "PianoModel", 6.0, Tipo::Cp),
    ("piano-pianet", "Piano", "PianoModel", 7.0, Tipo::Eletrico),
    ("piano-cauda", "Piano", "PianoModel", 8.0, Tipo::Acustico),
    ("piano-armario", "Piano", "PianoModel", 9.0, Tipo::Acustico),
    // o RMI não sente a força, como um órgão; o CP-30 e o EP-30 sentem
    ("piano-rmi", "Piano", "PianoModel", 10.0, Tipo::Orgao),
    ("piano-cp30", "Piano", "PianoModel", 11.0, Tipo::Eletrico),
    ("piano-ep30", "Piano", "PianoModel", 12.0, Tipo::Eletrico),
    ("orgao-b3", "Organ", "OrganModel", 0.0, Tipo::Orgao),
    ("orgao-vox", "Organ", "OrganModel", 1.0, Tipo::Orgao),
    ("orgao-farfisa", "Organ", "OrganModel", 2.0, Tipo::Orgao),
    ("orgao-tubos1", "Organ", "OrganModel", 3.0, Tipo::Orgao),
    ("orgao-tubos2", "Organ", "OrganModel", 4.0, Tipo::Orgao),
    ("synth-analog", "Synth", "OscMode", 0.0, Tipo::Livre),
    ("synth-wavetable", "Synth", "OscMode", 1.0, Tipo::Livre),
    ("synth-fm2", "Synth", "OscMode", 2.0, Tipo::Livre),
    ("synth-fmx", "Synth", "OscMode", 3.0, Tipo::Livre),
    ("synth-pd", "Synth", "OscMode", 4.0, Tipo::Livre),
    ("synth-aditivo", "Synth", "OscMode", 5.0, Tipo::Livre),
    ("synth-granular", "Synth", "OscMode", 6.0, Tipo::Livre),
    ("synth-fisico", "Synth", "OscMode", 7.0, Tipo::Livre),
    ("synth-fm4", "Synth", "OscMode", 8.0, Tipo::Livre),
    ("synth-ring", "Synth", "OscMode", 9.0, Tipo::Livre),
    ("synth-dco", "Synth", "OscMode", 10.0, Tipo::Livre),
    ("synth-ppg", "Synth", "OscMode", 11.0, Tipo::Livre),
    ("synth-vetor", "Synth", "OscMode", 12.0, Tipo::Livre),
    ("synth-la", "Synth", "OscMode", 13.0, Tipo::Livre),
    ("synth-ipd", "Synth", "OscMode", 14.0, Tipo::Livre),
    ("synth-ensemble", "Synth", "OscMode", 15.0, Tipo::Livre),
    ("synth-formantes", "Synth", "OscMode", 16.0, Tipo::Livre),
    ("synth-banco", "Synth", "OscMode", 17.0, Tipo::Livre),
    ("synth-acoplados", "Synth", "OscMode", 18.0, Tipo::Livre),
    ("synth-ruido", "Synth", "OscMode", 19.0, Tipo::Livre),
    ("synth-ressintese", "Synth", "OscMode", 20.0, Tipo::Livre),
    ("synth-vcosub", "Synth", "OscMode", 21.0, Tipo::Livre),
    ("synth-vpm", "Synth", "OscMode", 22.0, Tipo::Livre),
];

/// Uma gravação em estéreo intercalado a 48 kHz.
fn le_estereo(f: &str) -> Result<Vec<f32>, String> {
    use kv_nord::ensaio::SR;
    let w = kv_nord::wav::read(std::path::Path::new(f))?;
    let c: Vec<Vec<f32>> = w.channels.iter().take(2).map(|c| if w.sample_rate as usize == SR { c.clone() } else { kv_nord::wav::resample(c, w.sample_rate, SR as u32) }).collect();
    let l = c.first().ok_or_else(|| format!("{f}: sem som"))?;
    Ok(l.iter().zip(c.get(1).unwrap_or(l)).flat_map(|(a, b)| [*a, *b]).collect())
}

/// Os efeitos do KV: (nome, parâmetros sem o prefixo da seção, o que cada um tem de fazer).
fn ensaio_efeitos() -> Vec<(String, Vec<(&'static str, f32)>, kv_nord::efeito::Espera)> {
    use kv_nord::efeito::Espera::*;
    let mut v = Vec::new();
    for (i, n) in ["tremolo", "autopan", "ringmod", "wah", "autowah", "pump", "suitcase"].iter().enumerate() {
        // o wah fica parado sem o pedal; o pump segue o andamento (120 BPM)
        let espera = match i { 2..=4 => Muda, 5 => Balanco(Some(2.0)), _ => Balanco(Some(3.0)) };
        v.push((format!("mod1-{n}"), vec![("Mod1On", 1.0), ("Mod1Type", i as f32), ("Mod1Rate", 3.0), ("Mod1Amount", 0.7)], espera));
    }
    for (i, n) in ["chorus", "flanger", "phaser", "vibe", "spin", "ensemble", "detune"].iter().enumerate() {
        v.push((format!("mod2-{n}"), vec![("Mod2On", 1.0), ("Mod2Type", i as f32), ("Mod2Rate", 0.8), ("Mod2Amount", 0.7)], if (1..=3).contains(&i) { Balanco(None) } else { Muda }));
    }
    for (i, n) in ["small", "jc", "twin", "rotary", "lp", "hp", "pedal"].iter().enumerate() {
        v.push((format!("amp-{n}"), vec![("AmpOn", 1.0), ("AmpType", i as f32), ("Drive", 0.4)], Muda));
    }
    for (n, p) in [("eq-graves", "Bass"), ("eq-medios", "Mid"), ("eq-agudos", "Treble")] { v.push((n.into(), vec![("AmpOn", 1.0), ("AmpType", 1.0), (p, 12.0)], Muda)); }
    for f in [0.0, 1.0] { v.push((if f > 0.0 { "comp-rapido" } else { "comp" }.into(), vec![("CompOn", 1.0), ("CompAmount", 0.8), ("CompFast", f)], Comprime)); }
    for (n, ms, pp) in [("delay-250", 250.0, 0.0), ("delay-600", 600.0, 0.0), ("delay-pingpong", 300.0, 1.0)] {
        v.push((n.into(), vec![("DelayOn", 1.0), ("DelayTime", ms), ("DelayFeedback", 0.5), ("DelayMix", 0.5), ("DelayPingPong", pp)], Eco(ms as f64)));
    }
    for (i, n) in ["booth", "room", "stage", "spring", "hall", "cathedral"].iter().enumerate() {
        v.push((format!("reverb-{n}"), vec![("ReverbOn", 1.0), ("ReverbType", i as f32), ("ReverbMix", 0.5)], Cauda));
    }
    v
}

fn ensaio(a: &[String]) {
    use kv_nord::ensaio::*;
    let sai = |m: String| -> ! { eprintln!("{m}"); std::process::exit(2) };
    let op = |n: &str| a.iter().find_map(|x| x.strip_prefix(n)?.strip_prefix('='));
    let partes: Vec<&str> = op("partes").map_or(vec![], |v| v.split(',').collect());
    if let Some(p) = partes.iter().find(|p| !PARTES.contains(p) && partes != ["efeitos"]) { sai(format!("parte desconhecida: {p} (use {}, ou só efeitos)", PARTES.join(", "))); }
    let en = if partes == ["efeitos"] { Ensaio::efeitos() } else { Ensaio::novo(&partes) };
    let saida = || a.get(1).filter(|x| !x.contains('=')).unwrap_or_else(|| sai("falta o arquivo de saída".into()));
    match a.first().map(String::as_str).unwrap_or("") {
        "roteiro" => {
            let s = saida();
            std::fs::write(s, if s.ends_with(".json") { en.json().into_bytes() } else { en.midi() }).unwrap_or_else(|e| sai(format!("{s}: {e}")));
            println!("{:.0} s de ensaio em {s}", en.dur);
        }
        "tocar" => {
            let s = saida();
            let mut e = KvEngine::new(SR as f32);
            for p in a[2..].iter().filter(|p| !p.starts_with("partes=")) {
                match p.split_once('=') {
                    Some(("piano", f)) => {
                        e.load_piano(std::path::Path::new(f));
                        let t0 = std::time::Instant::now();
                        while e.piano_status() != kv_nord::piano::STATUS_READY {
                            if e.piano_status() == kv_nord::piano::STATUS_ERROR || t0.elapsed().as_secs() > 120 { sai(format!("o piano não abriu: {f}")); }
                            std::thread::sleep(std::time::Duration::from_millis(5));
                        }
                    }
                    Some((k, v)) => e.set_param(idx(k), v.parse().unwrap_or_else(|_| sai(format!("valor inválido: {p}")))),
                    None => { let (_, c) = scenarios().into_iter().find(|(n, _)| n == p).unwrap_or_else(|| sai(format!("cenário desconhecido: {p}"))); preparar(&e, &c); }
                }
            }
            let o = toca_ensaio(&mut e, &en);
            let canal = |c: usize| o.iter().skip(c).step_by(2).copied().collect::<Vec<f32>>();
            kv_nord::wav::write_f32(std::path::Path::new(s), SR as u32, &[&canal(0), &canal(1)]).unwrap_or_else(|e| sai(format!("{s}: {e}")));
            println!("{:.0} s em {s}", en.dur);
        }
        "medir" => {
            let tipo = op("tipo").map_or(Tipo::Livre, |t| tipo_de(t).unwrap_or_else(|| sai(format!("tipo desconhecido: {t} (acustico, eletrico, cp, wurlitzer, orgao, livre)"))));
            let mut ms = Vec::new();
            for (n, f) in a[1..].iter().filter_map(|x| x.split_once('=')).filter(|x| x.0 != "tipo" && x.0 != "partes") {
                ms.push(medir(n, &le_estereo(f).unwrap_or_else(|e| sai(e)), &en).unwrap_or_else(|e| sai(e)));
            }
            if ms.is_empty() || ms.len() > 3 { sai("diga de um a três sons: nome=arquivo.wav".into()); }
            let g = grupos(&ms, tipo);
            println!("{}", texto(&g));
            for f in a[1..].iter().filter(|x| !x.contains('=')) {
                let t = if f.ends_with(".html") { pagina(&ms.iter().map(|m| m.nome.as_str()).collect::<Vec<_>>().join(" x "), &ms, &g) } else if f.ends_with(".json") { json(&ms, &g) } else { texto(&g) };
                std::fs::write(f, t).unwrap_or_else(|e| sai(format!("{f}: {e}")));
            }
        }
        "motores" => {
            std::env::set_var("KV_NUCLEOS", "1");
            let livres: Vec<&String> = a[1..].iter().filter(|x| !x.contains('=')).collect();
            let filt = livres.first().map_or("", |x| x.as_str());
            let pasta = livres.get(1);
            if let Some(p) = pasta { std::fs::create_dir_all(p).unwrap_or_else(|e| sai(format!("{p}: {e}"))); }
            let lista: Vec<_> = ENSAIO_MOTORES.iter().filter(|m| m.0.contains(filt)).collect();
            if lista.is_empty() { sai(format!("nenhum motor com \"{filt}\": {}", ENSAIO_MOTORES.map(|m| m.0).join(", "))); }
            let r = em_paralelo(lista.len(), |i| {
                let (nome, secao, param, valor, tipo) = *lista[i];
                let mut e = KvEngine::new(SR as f32);
                let mut p: Vec<(String, f32)> = ["Piano", "Synth", "Organ"].iter().map(|s| (format!("{s}On"), (*s == secao) as u8 as f32)).collect();
                p.push((param.into(), valor));
                if nome == "piano-amostras" { p.push(("BancoTeste".into(), 1.0)); }
                preparar(&e, &p);
                let m = match medir(nome, &toca_ensaio(&mut e, &en), &en) { Ok(m) => m, Err(e) => return format!("## {e}\n\n") };
                let g = grupos(std::slice::from_ref(&m), tipo);
                if let Some(p) = pasta { std::fs::write(format!("{p}/{nome}.html"), pagina(nome, &[m], &g)).unwrap_or_else(|e| sai(format!("{p}: {e}"))); }
                texto(&g)
            });
            println!("{}", r.concat());
        }
        "efeito" => {
            use kv_nord::efeito::{comparar, conferir, medir, Espera};
            let mut ms = Vec::new();
            for (n, f) in a[1..].iter().filter_map(|x| x.split_once('=')) {
                let Some((s, c)) = f.split_once(',') else { sai(format!("{n}: diga as duas gravações, sem e com o efeito: {n}=sem.wav,com.wav")) };
                let [s, c] = [s, c].map(|f| le_estereo(f).unwrap_or_else(|e| sai(e)));
                ms.push(medir(n, &s, &c).unwrap_or_else(|e| sai(e)));
            }
            if ms.is_empty() || ms.len() > 3 { sai("diga de um a três: nome=sem.wav,com.wav".into()); }
            let mut g: Vec<(String, Vec<Item>)> = ms.iter().map(|m| (m.nome.clone(), vec![conferir(m, Espera::Muda)])).collect();
            for m in &ms[1..] { g.push((format!("{} contra {}", m.nome, ms[0].nome), comparar(&ms[0], m))); }
            println!("{}", texto(&g));
        }
        "efeitos" => {
            use kv_nord::efeito::{conferir, medir};
            std::env::set_var("KV_NUCLEOS", "1");
            let filt = a.get(1).map_or("", String::as_str);
            let lista: Vec<_> = ensaio_efeitos().into_iter().filter(|x| x.0.contains(filt)).collect();
            if lista.is_empty() { sai(format!("nenhum efeito com \"{filt}\": {}", ensaio_efeitos().iter().map(|x| x.0.as_str()).collect::<Vec<_>>().join(", "))); }
            let en = Ensaio::efeitos();
            let toca = |p: &[(&str, f32)]| {
                let mut e = KvEngine::new(SR as f32);
                let mut v: Vec<(String, f32)> = [("PianoOn", 0.0), ("OrganOn", 0.0), ("SynthOn", 1.0), ("SynthGain", 0.5)].map(|x| (x.0.to_string(), x.1)).to_vec();
                v.extend(p.iter().map(|x| (format!("Synth{}", x.0), x.1)));
                preparar(&e, &v);
                toca_ensaio(&mut e, &en)
            };
            let seco = toca(&[]);
            let r = em_paralelo(lista.len(), |i| {
                let (nome, p, espera) = &lista[i];
                medir(nome, &seco, &toca(p)).map_or_else(|e| Item { teste: "Efeito", nota: Nota::Reprovado, texto: e }, |m| conferir(&m, *espera))
            });
            println!("{} de {} aprovados.\n\n| efeito | resultado | medido |\n|---|---|---|", r.iter().filter(|x| x.nota == Nota::Aprovado).count(), r.len());
            for (l, x) in lista.iter().zip(&r) { println!("| {} | {} | {} |", l.0, palavra(x.nota), x.texto); }
        }
        "ir" => {
            let mut fs: Vec<std::path::PathBuf> = Vec::new();
            for f in &a[1..] {
                let p = std::path::PathBuf::from(f);
                if p.is_dir() { fs.extend(kv_nord::kvfx::scan_irs(&[p])); } else { fs.push(p); }
            }
            if fs.is_empty() { sai("diga os arquivos de IR ou uma pasta".into()); }
            for f in fs {
                let r = kv_nord::wav::read(&f).and_then(|w| kv_nord::efeito::medir_ir(&w.channels, w.sample_rate));
                println!("{}: {}", f.display(), r.unwrap_or_else(|e| format!("ERRO: {e}")));
            }
        }
        x => sai(format!("ensaio: use roteiro, tocar, medir, motores, efeito, efeitos ou ir (veio \"{x}\")")),
    }
}

fn ler(p: &str) -> Vec<f32> {
    std::fs::read(p).unwrap().chunks(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

fn rms_dbfs(x: &[f32]) -> f64 {
    let s: f64 = x.iter().map(|v| (*v as f64).powi(2)).sum();
    10.0 * (s / x.len().max(1) as f64).max(1e-30).log10()
}

/// Alertas de uma renderização (estéreo intercalado, 3 s a 48 kHz). Com `antes`, o silêncio só é
/// alerta se antes não era silêncio (há cenários feitos para ficar mudos, como SOLO e camadas).
fn alertas(x: &[f32], antes: Option<&[f32]>) -> Vec<String> {
    let mut v = Vec::new();
    if x.iter().any(|s| !s.is_finite()) { v.push("NaN/infinito".into()); return v; }
    let pico = x.iter().fold(0f32, |m, s| m.max(s.abs()));
    if pico > 1.0 { v.push(format!("pico {:+.1} dBFS (passa de 0 dBFS)", 20.0 * pico.log10())); }
    let mudo = |y: &[f32]| rms_dbfs(&y[..y.len() * 2 / 3]) < -90.0;
    if mudo(x) && antes.map_or(true, |a| !mudo(a)) { v.push(format!("silêncio inesperado ({:.1} dBFS enquanto as teclas estão seguras)", rms_dbfs(&x[..x.len() * 2 / 3]))); }
    v
}

/// Diferença (dB do sinal) com `y` atrasado de `lag` amostras estéreo em relação a `x`.
fn dif_db(x: &[f32], y: &[f32], lag: isize) -> f64 {
    let (mut se, mut sd) = (0f64, 0f64);
    let n = x.len().min(y.len()) as isize;
    let mut i = 0isize;
    while i < n {
        let j = i + lag * 2;
        if j >= 0 && j < n {
            let (p, q) = (x[i as usize] as f64, y[j as usize] as f64);
            se += p * p;
            sd += (p - q) * (p - q);
        }
        i += 1;
    }
    if sd == 0.0 { f64::NEG_INFINITY } else { 10.0 * (sd / se.max(1e-30)).log10() }
}

/// Atraso (em amostras) que melhor alinha `y` com `x`: correlação do canal esquerdo em ±2048,
/// num trecho do meio (sem o começo, onde o atraso corta o ataque).
fn melhor_atraso(x: &[f32], y: &[f32]) -> isize {
    let l = |v: &[f32]| -> Vec<f32> { v.iter().step_by(2).copied().collect() };
    let (a, b) = (l(x), l(y));
    let (ini, fim) = (8192usize, (a.len().min(b.len())).saturating_sub(4096));
    if fim <= ini { return 0; }
    let mut best = (f64::NEG_INFINITY, 0isize);
    // grosso de 8 em 8, depois fino em volta
    let corr = |lag: isize| -> f64 {
        let mut c = 0f64;
        for i in (ini..fim).step_by(4) {
            let j = i as isize + lag;
            if j >= 0 && (j as usize) < b.len() { c += a[i] as f64 * b[j as usize] as f64; }
        }
        c
    };
    for lag in (-2048isize..=2048).step_by(8) { let c = corr(lag); if c > best.0 { best = (c, lag); } }
    let g = best.1;
    for lag in (g - 8)..=(g + 8) { let c = corr(lag); if c > best.0 { best = (c, lag); } }
    best.1
}

fn relatorio(da: &str, db: &str) -> String {
    use std::fmt::Write as _;
    let mut names: Vec<_> = std::fs::read_dir(da).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    let mut t = String::new();
    let (mut iguais, mut mudaram, mut n_alertas) = (0, Vec::new(), 0);
    let mut linhas = String::new();
    for n in &names {
        let x = ler(&format!("{da}/{n}"));
        let Ok(_) = std::fs::metadata(format!("{db}/{n}")) else {
            let _ = writeln!(linhas, "| {} | falta em B | | | | |", n.trim_end_matches(".f32"));
            continue;
        };
        let y = ler(&format!("{db}/{n}"));
        let al = alertas(&y, Some(&x));
        n_alertas += al.len();
        if x == y {
            iguais += 1;
            if !al.is_empty() { let _ = writeln!(linhas, "| {} | igual | | | | {} |", n.trim_end_matches(".f32"), al.join("; ")); }
            continue;
        }
        let d0 = dif_db(&x, &y, 0);
        let lag = melhor_atraso(&x, &y);
        let d1 = if lag == 0 { d0 } else { dif_db(&x, &y, lag) };
        let vol = rms_dbfs(&y) - rms_dbfs(&x);
        let (bx, by) = (bands(&x).0, bands(&y).0);
        let mut banda = (0f64, 0f64);
        for (p, q) in bx.iter().zip(&by) {
            if (p.0 > -70.0 || q.0 > -70.0) && (q.0 - p.0).abs() > banda.0.abs() { banda = (q.0 - p.0, p.1); }
        }
        mudaram.push((d1, n.clone()));
        let _ = writeln!(
            linhas,
            "| {} | {d0:.1} | {} | {vol:+.2} | {:+.2} dB em {:.0} Hz | {} |",
            n.trim_end_matches(".f32"),
            if lag == 0 { "mesmo".to_string() } else { format!("{d1:.1} (atraso {lag})") },
            banda.0,
            banda.1,
            al.join("; ")
        );
    }
    let _ = writeln!(t, "# kv-golden: {da} contra {db}\n");
    let _ = writeln!(t, "{} cenários: {iguais} iguais bit a bit, {} diferentes, {n_alertas} alertas.\n", names.len(), mudaram.len());
    if !mudaram.is_empty() {
        mudaram.sort_by(|a, b| b.0.total_cmp(&a.0));
        let _ = writeln!(t, "Maior diferença (depois de alinhar): {:.1} dB do sinal em {}. Abaixo de -80 dB não se ouve; -80 a -40 dB, ouvir; acima de -40 dB é outro som.\n", mudaram[0].0, mudaram[0].1.trim_end_matches(".f32"));
        let _ = writeln!(t, "| cenário | diferença (dB do sinal) | alinhada | volume (dB) | maior banda | alertas |\n|---|---|---|---|---|---|");
        t += &linhas;
    }
    t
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

/// Números de timbre de uma renderização (estéreo intercalado, 3 s a 48 kHz).
struct Medida {
    pico: f64,
    rms: f64,
    /// centroide espectral (Hz): sobe quando o som fica mais brilhante
    brilho: f64,
    /// ms do começo do som até o envelope chegar a 90% do máximo do primeiro meio segundo
    ataque: f64,
    /// dBFS dos últimos 0,3 s (soltura e cauda)
    cauda: f64,
    /// lados/meio em dB (mais alto = mais largo; -inf = mono)
    largura: f64,
}

fn medir(x: &[f32]) -> Medida {
    let sr = 48_000usize;
    let pico = 20.0 * (x.iter().fold(0f32, |m, s| m.max(s.abs())) as f64).max(1e-15).log10();
    let rms = rms_dbfs(x);
    let (b, _) = bands(x);
    let (mut se, mut sc) = (0f64, 0f64);
    for (db, c) in &b { let e = 10f64.powf(db / 10.0); se += e; sc += e * c; }
    let brilho = if se > 1e-20 { sc / se } else { 0.0 };
    // envelope do meio em janelas de 1 ms
    let n = x.len() / 2;
    let env: Vec<f64> = (0..n / 48).map(|w| {
        let mut s = 0f64;
        for i in w * 48..(w + 1) * 48 { let m = 0.5 * (x[2 * i] as f64 + x[2 * i + 1] as f64); s += m * m; }
        (s / 48.0).sqrt()
    }).collect();
    let ini = env.iter().position(|e| *e > 1e-4).unwrap_or(0);
    let fim = (ini + 500).min(env.len());
    let mx = env[ini..fim].iter().cloned().fold(0f64, f64::max);
    let ataque = env[ini..fim].iter().position(|e| *e >= 0.9 * mx).unwrap_or(0) as f64;
    let cauda = rms_dbfs(&x[n.saturating_sub(sr * 3 / 10) * 2..]);
    let (mut em, mut es) = (0f64, 0f64);
    for i in 0..n { let (l, r) = (x[2 * i] as f64, x[2 * i + 1] as f64); em += (l + r).powi(2); es += (l - r).powi(2); }
    let largura = if es == 0.0 { f64::NEG_INFINITY } else { 10.0 * (es / em.max(1e-30)).log10() };
    Medida { pico, rms, brilho, ataque, cauda, largura }
}

fn medidas(da: &str, db: Option<&str>) -> String {
    use std::fmt::Write as _;
    let mut names: Vec<_> = std::fs::read_dir(da).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    let mut t = String::new();
    match db {
        None => {
            let _ = writeln!(t, "# kv-golden medidas: {da}\n\n| cenário | pico dBFS | RMS dBFS | brilho Hz | ataque ms | cauda dBFS | largura dB |\n|---|---|---|---|---|---|---|");
            for n in &names {
                let m = medir(&ler(&format!("{da}/{n}")));
                let _ = writeln!(t, "| {} | {:.1} | {:.1} | {:.0} | {:.0} | {:.1} | {:.1} |", n.trim_end_matches(".f32"), m.pico, m.rms, m.brilho, m.ataque, m.cauda, m.largura);
            }
        }
        Some(db) => {
            let _ = writeln!(t, "# kv-golden medidas: {da} contra {db} (B - A)\n\nSó os cenários que mudaram.\n\n| cenário | pico dB | RMS dB | brilho Hz | ataque ms | cauda dB | largura dB |\n|---|---|---|---|---|---|---|");
            let mut iguais = 0;
            for n in &names {
                if std::fs::metadata(format!("{db}/{n}")).is_err() { continue; }
                let (x, y) = (ler(&format!("{da}/{n}")), ler(&format!("{db}/{n}")));
                if x == y { iguais += 1; continue; }
                let (p, q) = (medir(&x), medir(&y));
                let _ = writeln!(t, "| {} | {:+.1} | {:+.1} | {:+.0} ({:.0} → {:.0}) | {:+.0} | {:+.1} | {:+.1} |", n.trim_end_matches(".f32"), q.pico - p.pico, q.rms - p.rms, q.brilho - p.brilho, p.brilho, q.brilho, q.ataque - p.ataque, q.cauda - p.cauda, q.largura - p.largura);
            }
            let _ = writeln!(t, "\n{iguais} cenários iguais bit a bit (fora da tabela).");
        }
    }
    t
}

/// Quanto o volume e a pior banda podem andar entre um motor novo e um que já tocou outro programa.
/// LFO, motores aleatórios e efeitos de modulação começam em outro ponto, então o som nunca é igual; e, se
/// passar, ainda se compara com o próprio cenário depois de outras notas.
const SUJEIRA_VOLUME_DB: f64 = 1.5;
const SUJEIRA_BANDA_DB: f64 = 9.0;
/// O que já se sabe e ainda não foi resolvido (não reprova).
/// O mesmo som soando duas ou mais vezes na mesma nota, com a fase entre eles livre, como num
/// sintetizador de verdade: depois de outro programa a fase é outra, e o volume e as bandas mudam (as
/// oitavas somam ou se cancelam). Nestes cenários a SUJEIRA não confere o som; confere só se cada
/// parâmetro voltou ao valor do programa e se tudo calou depois de soltar as teclas.
fn sujeira_de_fase(p: &[(String, f32)]) -> Option<&'static str> {
    // ligado em algum momento do cenário (o @ é a hora da troca), ou o padrão quando o cenário não mexe
    let liga = |n: &str, padrao: bool| {
        let v: Vec<f32> = p.iter().filter(|(k, _)| k.split('@').next() == Some(n)).map(|(_, x)| *x).collect();
        if v.is_empty() { padrao } else { v.iter().any(|x| *x > 0.0) }
    };
    let camadas = ["SynthLayerAOn", "SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn"].iter().enumerate().filter(|(i, n)| liga(n, *i == 0)).count();
    if liga("SynthOn", false) && camadas > 1 { return Some("duas ou mais camadas do synth na mesma nota somam ou se cancelam conforme a fase entre elas"); }
    if liga("SynthOn", false) && p.iter().any(|(k, x)| k.split('@').next().is_some_and(|k| k.ends_with("VoiceMode")) && *x == 3.0) {
        return Some("no DUO com uma tecla só, os dois osciladores tocam a mesma nota e somam ou se cancelam conforme a fase entre eles");
    }
    if liga("OrganOn", false) && liga("OrganLayerBOn", false) { return Some("as rodas da camada B do órgão começam em outra fase quando ela é ligada depois (tarefa 123)"); }
    None
}

const SUJEIRA_CONHECIDA: [(&str, &str); 2] = [("syn_layers", "três camadas na mesma nota somam ou se cancelam conforme a fase entre elas"), ("org_layerB", "as rodas da camada B do órgão começam em outra fase quando ela é ligada depois (tarefa 123)")];

/// Um valor longe do padrão, dentro da faixa: a 3/4 do caminho para a ponta mais distante
/// (liga/desliga e listas curtas: inteiro).
fn longe_do_padrao(lo: f32, hi: f32, def: f32) -> f32 {
    let x = if def - lo <= hi - def { lo + 0.75 * (hi - lo) } else { lo + 0.25 * (hi - lo) };
    let inteiro = lo.fract() == 0.0 && hi.fract() == 0.0 && def.fract() == 0.0 && hi - lo <= 64.0;
    if hi - lo == 1.0 && inteiro { if def >= 0.5 { lo } else { hi } } else if inteiro { x.round() } else { x }
}

/// O som de base do `sensibilidade` para um parâmetro: a seção dele ligada (e a camada e o efeito
/// a que ele pertence), tocando o roteiro que o põe para trabalhar. None: não muda o som por si
/// (arquivos de IR, canais MIDI, pânico).
fn base_sensibilidade(n: &str) -> Option<Vec<(String, f32)>> {
    let pula = ["IR", "MidiMulti", "MidiCh", "Panic", "VocMicInput"];
    if pula.iter().any(|x| n.ends_with(x) || n.starts_with(x)) { return None; }
    let mut b: Vec<(String, f32)> = Vec::new();
    let mut liga = |k: &str, x: f32| b.push((k.to_string(), x));
    let so = |sec: &str, liga: &mut dyn FnMut(&str, f32)| for s in ["Piano", "Synth", "Organ"] { liga(&format!("{s}On"), if s == sec { 1.0 } else { 0.0 }); };
    // a seção, pela cara do nome
    let (sec, resto) = if let Some(r) = n.strip_prefix("Master") { ("Master", r) }
        else if let Some(r) = n.strip_prefix("Piano") { ("Piano", r) }
        else if let Some(r) = n.strip_prefix("Organ").or_else(|| n.strip_prefix("OrgB")).or_else(|| n.strip_prefix("Leslie")) { ("Organ", r) }
        else if n.starts_with("Drawbar") || n.starts_with("Perc") || n.starts_with("Rotary") || n.starts_with("Vib") && !n.starts_with("VibMode") && !n.starts_with("VibDepth") && !n.starts_with("VibRate") && !n.starts_with("VibDelay") { ("Organ", n) }
        else if n.starts_with("Ep") || n.starts_with("Clav") || n.starts_with("Rhodes") || n.starts_with("Wurli") { ("Piano", n) }
        else { ("Synth", n.strip_prefix("Synth").unwrap_or(n)) };
    match sec {
        "Master" => { so("Synth", &mut liga); liga("Waveform", 0.0); liga("Cutoff", 4000.0); liga("MasterFxOn", 1.0); }
        "Organ" => { so("Organ", &mut liga); if n.starts_with("Leslie") { liga("RotaryOn", 1.0); } liga("Roteiro", 7.0); }
        "Piano" => {
            so("Piano", &mut liga);
            if n.starts_with("Clav") { liga("PianoModel", 4.0); } else if n.starts_with("Ep") || n.starts_with("Rhodes") { liga("PianoModel", 1.0); } else if n.starts_with("Wurli") { liga("PianoModel", 3.0); }
            else { liga("PianoModel", 0.0); liga("BancoTeste", 1.0); }
            liga("Roteiro", 1.0);
        }
        _ => { so("Synth", &mut liga); liga("Roteiro", 7.0); liga("Controles", 15.0); }
    }
    // a camada dele
    for (pre, sec2) in [("SynB", "SynthLayerB"), ("SynC", "SynthLayerC"), ("SynD", "SynthLayerD"), ("OrgB", "OrganLayerB")] {
        if n.starts_with(pre) { liga(&format!("{sec2}On"), 1.0); liga(&format!("{}LayerAOn", &sec2[..sec2.len() - 6]), 0.0); }
    }
    for (l, s) in [("B", "Synth"), ("C", "Synth"), ("D", "Synth"), ("B", "Organ"), ("B", "Piano")] {
        if n.starts_with(&format!("{s}{l}")) && !n.starts_with(&format!("{s}{l}ass")) && !n.contains("Layer") {
            liga(&format!("{s}Layer{l}On"), 1.0); liga(&format!("{s}LayerAOn"), 0.0); liga(&format!("{s}FxLayers"), 1.0);
        }
    }
    // o efeito, o arpejo ou o vocoder a que ele pertence
    let r = resto.trim_start_matches(['B', 'C', 'D']);
    let fx = [("Mod1", "Mod1On"), ("Mod2", "Mod2On"), ("Amp", "AmpOn"), ("Drive", "AmpOn"), ("Bass", "AmpOn"), ("Mid", "AmpOn"), ("Treble", "AmpOn"), ("Comp", "CompOn"), ("Delay", "DelayOn"), ("Reverb", "ReverbOn"), ("Rig", "RigOn"), ("ModTrig", "Mod1On")];
    if sec != "Synth" || n.starts_with("Synth") {
        let pre = &n[..n.len() - r.len()];
        for (f, on) in fx { if r.starts_with(f) && !r.ends_with("On") { liga(&format!("{pre}{on}"), 1.0); if f == "ModTrig" { liga(&format!("{pre}Mod2On"), 1.0); } } }
    }
    if n.starts_with("Tape") { liga("TapeOn", 1.0); }
    if n.starts_with("Voc") { liga("VocOn", 1.0); liga("VocBands", 20.0); }
    let semcamada = n.trim_start_matches("SynB").trim_start_matches("SynC").trim_start_matches("SynD");
    if semcamada.starts_with("Arp") {
        let pre = &n[..n.len() - semcamada.len()];
        liga(&format!("{pre}ArpMode"), 1.0); liga(&format!("{pre}ArpRate"), 240.0); liga(&format!("{pre}ArpRange"), 2.0);
        if semcamada.starts_with("ArpStep") || semcamada.starts_with("ArpLen") { liga(&format!("{pre}ArpPattern"), 9.0); liga(&format!("{pre}ArpPatternLength"), 32.0); }
    }
    if semcamada.starts_with("Fm4") { let pre = &n[..n.len() - semcamada.len()]; liga(&format!("{pre}OscMode"), 8.0); liga(&format!("{pre}OscCtrl"), 0.6); }
    if semcamada.starts_with("Fm") && !semcamada.starts_with("Fm4") { let pre = &n[..n.len() - semcamada.len()]; liga(&format!("{pre}OscMode"), 3.0); }
    if semcamada.starts_with("Hp") || semcamada == "FilterOn" { }
    Some(b)
}

/// Faz `n` contas, uma por núcleo, e devolve na ordem.
fn em_paralelo<T: Send>(n: usize, f: impl Fn(usize) -> T + Sync) -> Vec<T> {
    let prox = std::sync::atomic::AtomicUsize::new(0);
    let res = std::sync::Mutex::new((0..n).map(|_| None).collect::<Vec<Option<T>>>());
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) {
            s.spawn(|| loop {
                let i = prox.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if i >= n { break; }
                let v = f(i);
                res.lock().unwrap()[i] = Some(v);
            });
        }
    });
    res.into_inner().unwrap().into_iter().map(|v| v.unwrap()).collect()
}

/// (Hz, dB) da banda de 1/3 de oitava que mais mudou, entre as que têm som acima de `piso` dBFS.
fn pior_banda(x: &[f32], y: &[f32], piso: f64) -> (f64, f64) {
    let mut p = (0.0, 0.0f64);
    for (a, b) in bands(x).0.iter().zip(&bands(y).0) {
        if a.0.max(b.0) > piso && (b.0 - a.0).abs() > p.1.abs() { p = (a.1, b.0 - a.0); }
    }
    p
}

fn arquivos(d: &str) -> Vec<String> {
    let mut v: Vec<_> = std::fs::read_dir(d).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).filter(|n| n.ends_with(".f32")).collect();
    v.sort();
    v
}

/// A tabela e quantos defeitos novos (estalo, corte, nível parado, cancelamento em mono) apareceram em `db`.
fn analisar(da: &str, db: Option<&str>) -> (String, usize) {
    use kv_nord::analise::{analisar, avisos, estalos_novos};
    use std::fmt::Write as _;
    let nomes = arquivos(da);
    let em = |v: &[usize]| v.iter().take(4).map(|i| format!("{:.3} s", *i as f64 / 48_000.0)).collect::<Vec<_>>().join(", ");
    let mut t = String::new();
    let Some(db) = db else {
        let l = em_paralelo(nomes.len(), |i| {
            let m = analisar(&ler(&format!("{da}/{}", nomes[i])));
            let mut av = avisos(&m);
            if !m.estalos.is_empty() { av.push(format!("salto isolado em {}", em(&m.estalos))); }
            format!("| {} | {:.1} | {:.1} | {:.1} | {:.2} | {:.1} | {:.0} | {} |\n", nomes[i].trim_end_matches(".f32"), m.lufs, m.lufs_max, m.pico_real, m.correlacao, m.perda_mono, m.dc, av.join("; "))
        });
        let _ = write!(t, "# kv-golden analisar: {da}\n\n| cenário | LUFS | LUFS (400 ms mais fortes) | pico real dBTP | correlação | perda em mono dB | nível parado dBFS | olhar |\n|---|---|---|---|---|---|---|---|\n{}", l.concat());
        return (t, 0);
    };
    let l = em_paralelo(nomes.len(), |i| {
        let Ok(_) = std::fs::metadata(format!("{db}/{}", nomes[i])) else { return Some((format!("| {} | falta em B | | | | |\n", nomes[i]), true)) };
        let (x, y) = (ler(&format!("{da}/{}", nomes[i])), ler(&format!("{db}/{}", nomes[i])));
        if x == y { return None; }
        let (p, q) = (analisar(&x), analisar(&y));
        // o mesmo aviso (sem os números) já existia antes: não é novo
        let chave = |s: &str| s.split(|c: char| c.is_ascii_digit() || c == '-').next().unwrap_or("").to_string();
        let ja: Vec<_> = avisos(&p).iter().map(|s| chave(s)).collect();
        let mut av: Vec<_> = avisos(&q).into_iter().filter(|s| !ja.contains(&chave(s))).collect();
        let e = estalos_novos(&p.estalos, &q.estalos);
        if !e.is_empty() { av.push(format!("estalo novo em {}", em(&e))); }
        Some((format!("| {} | {:+.1} ({:.1}) | {:+.1} | {:+.2} | {:+.1} | {} |\n", nomes[i].trim_end_matches(".f32"), q.lufs - p.lufs, q.lufs, q.pico_real - p.pico_real, q.correlacao - p.correlacao, q.perda_mono - p.perda_mono, av.join("; ")), !av.is_empty()))
    });
    let mudaram: Vec<_> = l.into_iter().flatten().collect();
    let novos = mudaram.iter().filter(|m| m.1).count();
    let _ = write!(t, "# kv-golden analisar: {da} contra {db} (B - A)\n\n{} cenários, {} iguais bit a bit, {novos} com defeito que não havia.\n\n", nomes.len(), nomes.len() - mudaram.len());
    if !mudaram.is_empty() {
        let _ = write!(t, "| cenário | LUFS | pico real dB | correlação | perda em mono dB | defeito novo |\n|---|---|---|---|---|---|\n{}", mudaram.iter().map(|m| m.0.as_str()).collect::<String>());
    }
    (t, novos)
}

fn pagina(da: &str, db: &str, saida: &str, quantos: usize) {
    let nomes = arquivos(da);
    let mut dif: Vec<(f64, usize)> = em_paralelo(nomes.len(), |i| {
        if std::fs::metadata(format!("{db}/{}", nomes[i])).is_err() { return None; }
        let d = dif_db(&ler(&format!("{da}/{}", nomes[i])), &ler(&format!("{db}/{}", nomes[i])), 0);
        (d > f64::NEG_INFINITY).then_some((d, i))
    }).into_iter().flatten().collect();
    dif.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mostra = &dif[..dif.len().min(quantos)];
    let cartoes = em_paralelo(mostra.len(), |k| {
        let (d, i) = mostra[k];
        let (x, y) = (ler(&format!("{da}/{}", nomes[i])), ler(&format!("{db}/{}", nomes[i])));
        // a diferença sobe até 0,5 de pico para se ouvir
        let r: Vec<f32> = x.iter().zip(&y).map(|(a, b)| b - a).collect();
        let g = 0.5 / r.iter().fold(1e-9f32, |m, v| m.max(v.abs()));
        let r: Vec<f32> = r.iter().map(|v| v * g).collect();
        let (p, q) = (kv_nord::analise::analisar(&x), kv_nord::analise::analisar(&y));
        let (hz, b) = pior_banda(&x, &y, -70.0);
        let texto = format!("Diferença de {d:.1} dB do sinal. Volume {:+.1} LU, maior mudança {b:+.1} dB em {hz:.0} Hz, estéreo {:+.2}.", q.lufs - p.lufs, q.correlacao - p.correlacao).replace("NaN", "0,0");
        kv_nord::analise::cartao(nomes[i].trim_end_matches(".f32"), &texto, &[("Antes", &x), ("Depois", &y), (&format!("Só a diferença ({:+.0} dB)", 20.0 * g.log10()), &r)])
    }).concat();
    let resumo = format!("{} cenários, {} iguais bit a bit, {} mudaram; aqui estão os {} que mais mudaram.", nomes.len(), nomes.len() - dif.len(), dif.len(), mostra.len());
    std::fs::write(saida, kv_nord::analise::pagina("O que mudou no som", &resumo, &cartoes)).unwrap();
    println!("{resumo} Página em {saida}");
}
