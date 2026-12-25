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

/// o que a tela pede ao vivo, trocando enquanto toca
const VISORES: [u32; 7] = [0, 1, 10, 13, 20, 30, 40];

/// Roda o cenário e devolve quantas alocações aconteceram dentro de `render_add`.
fn conta(params: &[(String, f32)], mexer: &[(&str, f32)]) -> usize {
    // trabalhos do bloco feitos nos núcleos extras contam como áudio também
    kv_nord::pool::set_job_hook(|on| NO_AUDIO.with(|c| c.set(on)));
    let sr = 48_000usize;
    let e = KvEngine::new(sr as f32);
    // parâmetros do cenário (e o banco de teste no piano, se o cenário pede)
    let rot = kv_nord::cenarios::preparar(&e, params);
    let mut e = e;
    let (mut l, mut r) = (vec![0f32; 256], vec![0f32; 256]);
    // um bloco antes, fora da conta: as wavetables/granular começam a ser geradas fora do áudio
    e.render_add(&mut l, &mut r);
    std::thread::sleep(std::time::Duration::from_millis(30));
    let mut quadro = vec![0f32; kv_nord::visores::QUADRO];
    let antes = ALOCACOES.load(Ordering::Relaxed);
    let keys = [36u8, 48, 55, 60, 64, 67, 72, 79, 84, 91, 96];
    // cenários com roteiro próprio (pedal, nota repetida, acordes...): tocam o roteiro, com os
    // acontecimentos no começo do bloco em que caem, e as mesmas trocas de parâmetro no bloco 120
    // (e os que mexem na roda, no aftertouch, no pedal de expressão e no bend, pseudoparâmetro "Controles")
    if rot != 0 || params.iter().any(|(k, _)| k.contains('@') || k == kv_nord::cenarios::CONTROLES) {
        let ev = kv_nord::cenarios::eventos_do(params, rot, sr);
        let mut j = 0;
        for b in 0..(sr * 3 / 256) {
            // as notas e o pedal chegam na thread de áudio (no HISE, dentro do callback): contam
            NO_AUDIO.with(|c| c.set(true));
            while j < ev.len() && ev[j].0 <= b * 256 {
                kv_nord::cenarios::tocar(&mut e, ev[j].1);
                j += 1;
            }
            NO_AUDIO.with(|c| c.set(false));
            if b == 120 {
                for (k, x) in mexer {
                    e.set_param(idx(k), *x);
                }
            }
            l.fill(0.0);
            r.fill(0.0);
            e.visores.pede(VISORES[(b / 16) % VISORES.len()]);
            NO_AUDIO.with(|c| c.set(true));
            e.render_add(&mut l, &mut r);
            e.visores.quadro(256, &mut quadro);
            NO_AUDIO.with(|c| c.set(false));
        }
        return ALOCACOES.load(Ordering::Relaxed) - antes;
    }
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
        e.visores.pede(VISORES[(b / 16) % VISORES.len()]);
        NO_AUDIO.with(|c| c.set(true));
        e.render_add(&mut l, &mut r);
        e.visores.quadro(256, &mut quadro);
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
    for m in 0..21 {
        casos.push((format!("motor_{m}"), synth(&[("OscMode", m as f32), ("OscCtrl", 0.5)])));
        casos.push((format!("motor_{m}_eco"), synth(&[("OscMode", m as f32), ("OscCtrl", 0.5), ("OversampleMode", 1.0)])));
        casos.push((format!("motor_{m}_max"), synth(&[("OscMode", m as f32), ("OscCtrl", 0.5), ("OversampleMode", 2.0)])));
    }
    casos.push(("arpejo".into(), synth(&[("ArpMode", 1.0), ("ArpRate", 3.0)])));
    // FM-X: o arpejador entrega as notas por uma fila que não pode crescer
    for m in 1..7 {
        casos.push((format!("arpejo_fmx_{m}"), synth(&[("OscMode", 3.0), ("ArpMode", m as f32), ("ArpRate", 300.0), ("ArpRange", 4.0)])));
    }
    // DESENHO do editor: todas as linhas, 4x por passo, notas que duram mais que o desenho
    for (m, modo) in [(0.0, 1.0), (3.0, 1.0), (0.0, 5.0), (3.0, 6.0), (0.0, 6.0)] {
        let mut c = synth(&[("OscMode", m), ("ArpMode", modo), ("ArpRate", 300.0), ("ArpRange", 5.0), ("ArpPattern", 9.0), ("ArpPatternLength", 16.0)]);
        for i in 1..=16 {
            c.push((format!("ArpStepNotes{i}"), kv_nord::synth::ArpPasso::notas(0x3FF, 100, 4, 31)));
            c.push((format!("ArpStepShape{i}"), kv_nord::synth::ArpPasso::forma(640, i - 8, 90)));
            c.push((format!("ArpStepExtra{i}"), kv_nord::synth::ArpPasso::extra(true, 6 * i as u32)));
        }
        casos.push((format!("arpejo_desenho_{m}_{modo}"), c));
    }
    // tudo o que a 0.34.0 põe na fila: acorde por tecla, espalhar, deslize, 32 passos e GROUP
    for (m, modo) in [(0.0, 7.0), (3.0, 11.0), (0.0, 14.0), (3.0, 5.0)] {
        let mut c = synth(&[("OscMode", m), ("ArpMode", modo), ("ArpRate", 300.0), ("ArpRange", 5.0), ("ArpPattern", 9.0), ("ArpPatternLength", 32.0), ("ArpChord", 9.0), ("ArpStrum", 1.0), ("ArpSwing", 1.0), ("ArpHuman", 1.0), ("ArpVary", 0.5), ("ArpScale", 1.0), ("ArpLenVol", 5.0), ("ArpLength", 2.0), ("ArpGroup", 1.0), ("SynthLayerBOn", 1.0), ("ArpHold", 1.0), ("ArpHoldAdd", 1.0)]);
        for i in 1..=32 {
            c.push((format!("ArpStepNotes{i}"), kv_nord::synth::ArpPasso::notas(0x3FF, 100, 4, 31)));
            c.push((format!("ArpStepShape{i}"), kv_nord::synth::ArpPasso::forma(640, i - 16, 90)));
            c.push((format!("ArpStepExtra{i}"), kv_nord::synth::ArpPasso::extra(true, 3 * i as u32) + kv_nord::synth::ArpPasso::extra2(i - 16, true, 3, 0)));
        }
        casos.push((format!("arpejo_completo_{m}_{modo}"), c));
    }
    casos.push(("camadas_abcd".into(), synth(&[("SynthLayerBOn", 1.0), ("SynthLayerCOn", 1.0), ("SynthLayerDOn", 1.0), ("SynBOscMode", 3.0), ("SynCOscMode", 8.0)])));
    // FM-X com as formas espectrais (0.5x.0), na sobreamostragem máxima e numa camada de trás
    for f in 1..7 {
        casos.push((format!("fmx_forma{f}_max"), synth(&[("OscMode", 3.0), ("FmxForm", f as f32), ("FmxResonance", 0.8), ("FmAlgorithm", 88.0), ("OversampleMode", 2.0)])));
    }
    casos.push(("fmx_forma_camada_d".into(), synth(&[("SynthLayerDOn", 1.0), ("SynDOscMode", 3.0), ("SynDFmxForm", 5.0), ("SynDFmxFormOps", 2.0)])));
    let mexer: &[(&str, f32)] = &[
        ("ArpSlot", 3.0),
        ("ArpMode", 9.0),
        ("ArpSwing", 0.5),
        ("ArpScale", 4.0),
        ("ArpChord", 2.0),
        ("ArpMode", 0.0),
        ("ArpHold", 0.0),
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
        // MONO e GRAVE MONO do master (0.36.0)
        ("MasterMonoOn", 1.0),
        ("MasterBassMonoHz", 120.0),
        // TOLERÂNCIA DAS VOZES do synth (0.47.0)
        ("SynthVoiceTolerance", 1.0),
        // FIDELIDADE MOOG do synth (0.56.0): 3º oscilador, escada de 12 dB e OVERLOAD
        ("Osc3Level", 0.8),
        ("LadderSlopeMode", 2.0),
        ("FilterOverload", 0.7),
        // Acústicos 3: temperamento, tampa, microfone, idade e nota por nota (afinam as cordas soltas)
        ("PianoTemper", 3.0),
        ("PianoTemperKey", 2.0),
        ("PianoTemperCents4", -14.0),
        ("PianoLid", 0.3),
        ("PianoMicPos", 1.0),
        ("PianoAge", 0.7),
        ("PianoNoteCents60", 20.0),
        ("PianoNoteDb60", 3.0),
        ("PianoNoteHard60", 0.5),
        ("PianoElecVoice", 2.0),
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
