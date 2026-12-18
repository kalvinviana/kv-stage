//! A thread de áudio não pode alocar nem liberar memória (pode travar o áudio esperando o
//! sistema). Este teste troca o alocador por um que conta as alocações e liberações feitas
//! *dentro* de `render_add`
//! e roda o motor em todos os cenários do kv-golden e em mais alguns (todos os motores do synth,
//! FM-X, arpejo, vocoder, camadas, sobreamostragem, troca de parâmetros tocando).
//! As wavetables são geradas fora do áudio (`REALTIME`), como no HISE.
//! Desde a 0.18.0 parte do bloco roda em núcleos extras: o que eles fazem também conta.
use kv_nord::engine::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Contador;
static ALOCACOES: AtomicUsize = AtomicUsize::new(0);
thread_local! {
    static NO_AUDIO: Cell<bool> = const { Cell::new(false) };
}

unsafe impl GlobalAlloc for Contador {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if NO_AUDIO.try_with(|c| c.get()).unwrap_or(false) {
            ALOCACOES.fetch_add(1, Ordering::Relaxed);
        }
        System.alloc(l)
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        // liberar também passa pelo alocador do sistema (pode esperar uma trava)
        if NO_AUDIO.try_with(|c| c.get()).unwrap_or(false) {
            ALOCACOES.fetch_add(1, Ordering::Relaxed);
        }
        System.dealloc(p, l)
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if NO_AUDIO.try_with(|c| c.get()).unwrap_or(false) {
            ALOCACOES.fetch_add(1, Ordering::Relaxed);
        }
        System.realloc(p, l, n)
    }
}

#[global_allocator]
static A: Contador = Contador;

fn idx(name: &str) -> usize {
    (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false)).unwrap_or_else(|| panic!("{name}"))
}

/// Roda o cenário e devolve quantas alocações aconteceram dentro de `render_add`.
fn conta(params: &[(String, f32)], mexer: &[(&str, f32)]) -> usize {
    // trabalhos do bloco feitos nos núcleos extras contam como áudio também
    kv_nord::pool::set_job_hook(|on| NO_AUDIO.with(|c| c.set(on)));
    let sr = 48_000usize;
    let e = KvEngine::new(sr as f32);
    for (k, x) in params {
        e.set_param(idx(k), *x);
    }
    let mut e = e;
    let (mut l, mut r) = (vec![0f32; 256], vec![0f32; 256]);
    // um bloco antes, fora da conta: as wavetables/granular começam a ser geradas fora do áudio
    e.render_add(&mut l, &mut r);
    std::thread::sleep(std::time::Duration::from_millis(30));
    let antes = ALOCACOES.load(Ordering::Relaxed);
    let keys = [36u8, 48, 55, 60, 64, 67, 72, 79, 84, 91, 96];
    for b in 0..(sr / 256) {
        if b % 8 == 0 && b / 8 < keys.len() {
            e.note_on(keys[b / 8], 50 + (b as u8 % 70));
        }
        if b == 120 {
            // parâmetros mudando enquanto toca (a mudança é aplicada dentro de render_add)
            for (k, x) in mexer {
                e.set_param(idx(k), *x);
            }
        }
        if b == 150 {
            for &k in &keys[..4] {
                e.note_off(k);
            }
        }
        l.fill(0.0);
        r.fill(0.0);
        NO_AUDIO.with(|c| c.set(true));
        e.render_add(&mut l, &mut r);
        NO_AUDIO.with(|c| c.set(false));
    }
    ALOCACOES.load(Ordering::Relaxed) - antes
}

#[test]
fn render_add_nao_aloca_nem_libera_memoria() {
    kv_nord::synth_engines::REALTIME.store(true, Ordering::Relaxed);
    let mut casos: Vec<(String, Vec<(String, f32)>)> = kv_nord::cenarios::scenarios();
    let synth = |x: &[(&str, f32)]| -> Vec<(String, f32)> {
        let mut v: Vec<(String, f32)> = vec![("PianoOn".into(), 0.0), ("SynthOn".into(), 1.0), ("OrganOn".into(), 0.0)];
        v.extend(x.iter().map(|(k, v)| (k.to_string(), *v)));
        v
    };
    for m in 0..16 {
        casos.push((format!("motor_{m}"), synth(&[("OscMode", m as f32), ("OscCtrl", 0.5)])));
        casos.push((format!("motor_{m}_eco"), synth(&[("OscMode", m as f32), ("OscCtrl", 0.5), ("OversampleMode", 1.0)])));
        casos.push((format!("motor_{m}_max"), synth(&[("OscMode", m as f32), ("OscCtrl", 0.5), ("OversampleMode", 2.0)])));
    }
    casos.push(("arpejo".into(), synth(&[("ArpMode", 1.0), ("ArpRate", 3.0)])));
    casos.push(("camadas_abcd".into(), synth(&[("SynthLayerBOn", 1.0), ("SynthLayerCOn", 1.0), ("SynthLayerDOn", 1.0), ("SynBOscMode", 3.0), ("SynCOscMode", 8.0)])));
    let mexer: &[(&str, f32)] = &[
        ("OscMode", 2.0),
        ("FilterType", 9.0),
        ("Unison", 3.0),
        ("SynthReverbOn", 1.0),
        ("SynthReverbType", 3.0),
        ("SynthAmpOn", 1.0),
        ("SynthAmpType", 2.0),
        ("OversampleMode", 2.0),
        ("SynthPolyphony", 16.0),
        ("VocOn", 1.0),
        // IR de gabinete e da Leslie gerados (pedidos ao fio dos IRs pelo canal)
        ("SynthRigOn", 1.0),
        ("SynthRigCabIR", 1.0),
        ("LeslieIR", 1.0),
    ];
    let mut ruins = Vec::new();
    for (nome, p) in &casos {
        let n = conta(p, mexer);
        if n > 0 {
            ruins.push(format!("{nome}: {n}"));
        }
    }
    assert!(ruins.is_empty(), "alocações ou liberações dentro de render_add em {} de {} cenários:\n{}", ruins.len(), casos.len(), ruins.join("\n"));
}
