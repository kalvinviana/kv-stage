//! Diário do motor: o que entra em diagnostico.txt.

use std::sync::atomic::{AtomicI32, AtomicU32, AtomicU64, AtomicU8, Ordering};
pub static RENDERS: AtomicU64 = AtomicU64::new(0);
pub static FRAMES: AtomicU64 = AtomicU64::new(0);
pub static NOTES_ON: AtomicU64 = AtomicU64::new(0);
pub static NOTES_OFF: AtomicU64 = AtomicU64::new(0);
pub static CCS: AtomicU64 = AtomicU64::new(0);
pub static PEAK_IN: AtomicU32 = AtomicU32::new(0);
pub static PEAK_OUT: AtomicU32 = AtomicU32::new(0);
pub static PIANO_STATUS: AtomicI32 = AtomicI32::new(0);
pub static SECTIONS: AtomicU32 = AtomicU32::new(0);
pub static LAST_NOTE: AtomicU32 = AtomicU32::new(0);
pub static ENGINES: AtomicU32 = AtomicU32::new(0);
/// erros do motor pegos na fronteira com o HISE (ver `crate::guard`)
pub static FAULTS: AtomicU32 = AtomicU32::new(0);
/// amostras da saída que não eram número (NaN/infinito) e a proteção de pico trocou por silêncio
pub static NAO_NUMEROS: AtomicU64 = AtomicU64::new(0);
/// Amostras de SFZ / Decent Sampler / SoundFont que faltavam ou não abriram: o instrumento
/// abre sem elas (fica o nome da última para o diag.txt).
pub static AMOSTRAS_PULADAS: AtomicU64 = AtomicU64::new(0);
pub static ULTIMA_PULADA: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
pub static LAST_FAULT: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Tempo que o motor leva em cada bloco de áudio (medido na fronteira com o HISE, em
/// `kve_render`): soma e pior do último segundo, e o tempo que o bloco tinha (o "orçamento":
/// quantas amostras / taxa). Uso = tempo gasto / tempo do bloco; 100% = o motor sozinho
/// gastou todo o tempo do bloco (o HISE também precisa de uma parte).
pub static BLOCK_N: AtomicU64 = AtomicU64::new(0);
pub static BLOCK_NS_SUM: AtomicU64 = AtomicU64::new(0);
pub static BLOCK_NS_MAX: AtomicU64 = AtomicU64::new(0);
pub static BUDGET_NS_SUM: AtomicU64 = AtomicU64::new(0);
/// pior uso de um bloco no último segundo, em décimos de por cento (1000 = 100%)
pub static LOAD_MAX: AtomicU32 = AtomicU32::new(0);
/// pior uso desde que o programa abriu, em décimos de por cento
pub static LOAD_MAX_EVER: AtomicU32 = AtomicU32::new(0);
/// blocos em que o motor sozinho passou de 100% do tempo do bloco, desde que abriu
pub static LATE: AtomicU64 = AtomicU64::new(0);

/// Núcleos extras que o motor abriu (0.18.0, `crate::pool`), gravado quando o motor nasce.
pub static NUCLEOS_EXTRAS: AtomicU32 = AtomicU32::new(0);
/// Quantos núcleos extras estão presos num núcleo físico (KV_NUCLEOS_FIXOS, `crate::pool`).
pub static NUCLEOS_PRESOS: AtomicU32 = AtomicU32::new(0);
/// Vozes do synth por vez em SIMD (0, 4 ou 8; `KvEngine::set_simd`).
pub static SIMD: AtomicU8 = AtomicU8::new(0);
/// Trabalhos do bloco feitos no último segundo pela thread de áudio e pelos núcleos extras:
/// mostra se os núcleos extras estão mesmo ajudando no PC.
pub static JOBS_AUDIO: AtomicU64 = AtomicU64::new(0);
pub static JOBS_EXTRA: AtomicU64 = AtomicU64::new(0);

/// Linhas fixas do topo do diag.txt: versão do motor e núcleos.
pub fn header_lines(cpus: usize, kv_nucleos: Option<&str>) -> String {
    let extras = NUCLEOS_EXTRAS.load(Ordering::Relaxed);
    let mut t = format!("versao: {}\r\n", crate::versao::text());
    t.push_str(&format!("processador: {} nucleos; o motor usa {} (1 do audio + {} extras)", cpus, extras + 1, extras));
    if let Some(v) = kv_nucleos {
        t.push_str(&format!(" (KV_NUCLEOS={})", v.trim()));
    }
    let presos = NUCLEOS_PRESOS.load(Ordering::Relaxed);
    if presos > 0 {
        t.push_str(&format!("; {} extras presos, cada um num nucleo fisico (KV_NUCLEOS_FIXOS)", presos));
    }
    t.push_str("\r\n");
    let simd = SIMD.load(Ordering::Relaxed);
    t.push_str(&if simd > 0 { format!("simd: {simd} vozes do synth por vez\r\n") } else { "simd: desligado (uma voz por vez)\r\n".into() });
    t
}

/// Linha dos trabalhos do último segundo; zera os números.
pub fn jobs_line() -> String {
    let a = JOBS_AUDIO.swap(0, Ordering::Relaxed);
    let x = JOBS_EXTRA.swap(0, Ordering::Relaxed);
    let tot = a + x;
    let pct = if tot > 0 { x as f64 * 100.0 / tot as f64 } else { 0.0 };
    format!("trabalhos no ultimo segundo: {} no nucleo do audio, {} nos nucleos extras ({:.0}% nos extras)\r\n", a, x, pct)
}

/// Uso do tempo do bloco em décimos de por cento: `ns` gastos num bloco de `frames` amostras
/// a `sample_rate` Hz. 1000 = 100%.
pub fn load_permille(ns: u64, frames: u32, sample_rate: f32) -> u32 {
    if frames == 0 || sample_rate.is_nan() || sample_rate <= 0.0 {
        return 0;
    }
    let budget = frames as f64 * 1e9 / sample_rate as f64;
    (ns as f64 * 1000.0 / budget).round().min(u32::MAX as f64) as u32
}

/// Anota o tempo de um bloco (thread de áudio: só atômicos, sem trava nem memória nova).
pub fn block_time(ns: u64, frames: u32, sample_rate: f32) {
    if frames == 0 || sample_rate.is_nan() || sample_rate <= 0.0 {
        return;
    }
    BLOCK_N.fetch_add(1, Ordering::Relaxed);
    BLOCK_NS_SUM.fetch_add(ns, Ordering::Relaxed);
    BLOCK_NS_MAX.fetch_max(ns, Ordering::Relaxed);
    BUDGET_NS_SUM.fetch_add((frames as f64 * 1e9 / sample_rate as f64) as u64, Ordering::Relaxed);
    let load = load_permille(ns, frames, sample_rate);
    LOAD_MAX.fetch_max(load, Ordering::Relaxed);
    LOAD_MAX_EVER.fetch_max(load, Ordering::Relaxed);
    if load > 1000 {
        LATE.fetch_add(1, Ordering::Relaxed);
    }
}

/// Linhas do tempo por bloco no diag.txt; zera os números "do último segundo".
pub fn block_lines() -> String {
    let n = BLOCK_N.swap(0, Ordering::Relaxed);
    let sum = BLOCK_NS_SUM.swap(0, Ordering::Relaxed);
    let max = BLOCK_NS_MAX.swap(0, Ordering::Relaxed);
    let budget = BUDGET_NS_SUM.swap(0, Ordering::Relaxed);
    let load_max = LOAD_MAX.swap(0, Ordering::Relaxed);
    let ever = LOAD_MAX_EVER.load(Ordering::Relaxed);
    let late = LATE.load(Ordering::Relaxed);
    let mut t = String::new();
    if n == 0 {
        t.push_str("tempo do motor por bloco no ultimo segundo: sem blocos\r\n");
    } else {
        let avg_load = if budget > 0 { sum as f64 * 100.0 / budget as f64 } else { 0.0 };
        t.push_str(&format!(
            "tempo do motor por bloco no ultimo segundo: medio {:.0} us, pior {:.0} us\r\nuso do tempo do bloco no ultimo segundo: medio {:.1}%, pior {:.1}% (100% = o motor sozinho gastou o bloco todo)\r\n",
            sum as f64 / n as f64 / 1000.0,
            max as f64 / 1000.0,
            avg_load,
            load_max as f64 / 10.0,
        ));
    }
    t.push_str(&format!("blocos que passaram de 100% desde que abriu: {} (pior uso: {:.1}%)\r\n", late, ever as f64 / 10.0));
    t
}

/// Anota um erro (pânico) do motor; aparece no diag.txt.
pub fn fault(onde: &str, msg: &str) {
    FAULTS.fetch_add(1, Ordering::Relaxed);
    // try_lock: pode ser a thread de áudio, que não espera
    if let Ok(mut g) = LAST_FAULT.try_lock() {
        g.clear();
        g.push_str(onde);
        g.push_str(": ");
        g.push_str(msg);
    }
}

pub fn peak(a: &AtomicU32, v: f32) {
    let old = f32::from_bits(a.load(Ordering::Relaxed));
    if v > old {
        a.store(v.to_bits(), Ordering::Relaxed);
    }
}

pub fn start(path: std::path::PathBuf, sample_rate: f32) {
    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(move || {
        std::thread::spawn(move || {
            let t0 = std::time::Instant::now();
            let cpus = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
            let kv_nucleos = std::env::var("KV_NUCLEOS").ok();
            loop {
                std::thread::sleep(std::time::Duration::from_secs(1));
                let pin = f32::from_bits(PEAK_IN.swap(0, Ordering::Relaxed));
                let pout = f32::from_bits(PEAK_OUT.swap(0, Ordering::Relaxed));
                let sec = SECTIONS.load(Ordering::Relaxed);
                let txt = format!(
                    "KV Stage diagnostico ({:.0} s)\r\nmotores criados: {}\r\ntaxa: {} Hz\r\nblocos de audio recebidos: {}\r\namostras: {}\r\nnotas ligadas: {} (ultima {})\r\nnotas soltas: {}\r\ncontroles MIDI: {}\r\npico de entrada no ultimo segundo: {:.4}\r\npico de saida no ultimo segundo: {:.4}\r\npiano: {} (0 vazio, 1 abrindo, 2 pronto, -1 erro)\r\nsecoes ligadas: piano {} synth {} orgao {}\r\nsecoes dormindo: piano {} synth {} orgao {}\r\n",
                    t0.elapsed().as_secs_f32(),
                    ENGINES.load(Ordering::Relaxed),
                    sample_rate,
                    RENDERS.load(Ordering::Relaxed),
                    FRAMES.load(Ordering::Relaxed),
                    NOTES_ON.load(Ordering::Relaxed),
                    LAST_NOTE.load(Ordering::Relaxed),
                    NOTES_OFF.load(Ordering::Relaxed),
                    CCS.load(Ordering::Relaxed),
                    pin,
                    pout,
                    PIANO_STATUS.load(Ordering::Relaxed),
                    sec & 1, (sec >> 1) & 1, (sec >> 2) & 1,
                    (sec >> 3) & 1, (sec >> 4) & 1, (sec >> 5) & 1,
                );
                let mut txt = txt;
                txt.insert_str(txt.find("\r\n").map(|i| i + 2).unwrap_or(0), &header_lines(cpus, kv_nucleos.as_deref()));
                txt.push_str(&block_lines());
                txt.push_str(&jobs_line());
                let faults = FAULTS.load(Ordering::Relaxed);
                if faults > 0 {
                    let last = LAST_FAULT.lock().map(|g| g.clone()).unwrap_or_default();
                    txt.push_str(&format!("erros do motor (o programa seguiu): {faults} (ultimo: {last})\r\n"));
                }
                let nn = NAO_NUMEROS.load(Ordering::Relaxed);
                if nn > 0 {
                    txt.push_str(&format!("amostras sem numero (NaN) trocadas por silencio na saida: {nn}\r\n"));
                }
                let pul = AMOSTRAS_PULADAS.load(Ordering::Relaxed);
                if pul > 0 {
                    let ult = ULTIMA_PULADA.lock().map(|g| g.clone()).unwrap_or_default();
                    txt.push_str(&format!("amostras que faltavam ou nao abriram (o instrumento abriu sem elas): {pul} (ultima: {ult})\r\n"));
                }
                let _ = std::fs::write(&path, txt);
            }
        });
    });
}
