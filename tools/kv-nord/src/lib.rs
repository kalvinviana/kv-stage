//! KV Nord – abre arquivos Nord (`.npno` pianos, `.nsmp4` samples) direto, sem converter.
//!
//! Interface em C (para o HISE/C++) e em Rust (para as ferramentas). O arquivo original é lido
//! uma vez para a memória (comprimido, como no Nord) e cada amostra ("stroke") é decodificada
//! quando é pedida.

pub mod ampsim;
pub mod analise;
pub mod ensaio;
pub mod efeito;
pub mod clav;
pub mod engine;
pub mod espectro;
pub mod fastmath;
pub mod ep;
pub mod eptone;
pub mod fm;
pub mod kvfx;
pub mod latcomp;
pub mod limiter;
pub mod mono;
pub mod nordfile;
pub mod oversample;
pub mod cenarios;
pub mod trocas;
pub mod efeitos_sim;
pub mod medida;
pub mod nordlib;
pub mod nordoutros;
#[cfg(test)]
mod fuzz_leitores;
pub mod fontes;
pub mod irconv;
pub mod organ;
pub mod piano;
pub mod pool;
#[cfg(target_arch = "x86_64")]
pub mod simd;
pub mod synth;
pub mod syx;
pub mod tape;
pub mod trafo;
pub mod vafilter;
pub mod versao;
pub mod visores;
pub mod vocoder;
pub mod corpo;
pub mod cp;
pub mod ressintese;
pub mod synth_engines;
pub mod param_meta;
pub mod paths;
pub mod warmth;
pub mod wav;

use nordfile::{Npno, Nsmp, NsmpStroke};
use std::ffi::{c_char, CStr};
use std::path::Path;

/// Uma amostra pronta para tocar.
#[derive(Clone, Debug, Default)]
pub struct Stroke {
    pub root_key: u8,
    pub vel_low: u8,
    /// 0 = toque normal, 2 = som de soltar a tecla (só pianos)
    pub kind: u8,
    pub channels: u8,
    pub sample_rate: u32,
    pub frames: usize,
    pub loop_start: i64,
    pub loop_end: i64,
    pub gain_db: f32,
}

pub enum Source {
    Piano { bytes: Vec<u8>, inst: Npno },
    /// `.nsmp4`: o formato guarda as amostras em blocos; decodificamos todas ao abrir
    /// (são arquivos pequenos, de 1 a 30 MB).
    Sample { strokes: Vec<NsmpStroke> },
}

pub struct NordFile {
    pub name: String,
    pub source: Source,
    pub strokes: Vec<Stroke>,
}

impl NordFile {
    pub fn open(path: &Path) -> Result<Self, String> {
        // arquivo solto ou timbre dentro de um backup/pacote ("backup.ns4b::Piano/X.npno")
        let bytes = nordlib::read_source(path)?;
        let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        let name = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
        match ext.as_str() {
            "npno" => {
                let inst = Npno::parse(&bytes)?;
                let ch = inst.channels as u8;
                let strokes = inst
                    .strokes
                    .iter()
                    .map(|s| Stroke {
                        root_key: s.root,
                        vel_low: s.att,
                        kind: s.kind,
                        channels: ch,
                        sample_rate: nordfile::NPNO_RATE,
                        frames: s.frames,
                        loop_start: s.loop_start.map(i64::from).unwrap_or(-1),
                        loop_end: s.loop_end.map(i64::from).unwrap_or(-1),
                        gain_db: 0.0,
                    })
                    .collect();
                Ok(Self { name, source: Source::Piano { bytes, inst }, strokes })
            }
            "nsmp4" | "nsmp3" | "nsmp" => {
                let dec = Nsmp::parse(&bytes)?.strokes;
                let strokes = dec
                    .iter()
                    .map(|s| Stroke {
                        root_key: s.root,
                        vel_low: 0,
                        kind: 0,
                        channels: if s.right.is_some() { 2 } else { 1 },
                        sample_rate: s.rate,
                        frames: s.left.len(),
                        loop_start: s.loop_start.map(|v| v as i64).unwrap_or(-1),
                        loop_end: s.loop_start.map(|_| s.left.len() as i64).unwrap_or(-1),
                        gain_db: s.gain_db,
                    })
                    .collect();
                Ok(Self { name, source: Source::Sample { strokes: dec }, strokes })
            }
            _ => Err(format!("formato não suportado: .{ext}")),
        }
    }

    /// Nota-raiz que o instrumento usa para a tecla `note` (pianos), se houver.
    pub fn root_for_key(&self, note: u8) -> Option<u8> {
        match &self.source {
            Source::Piano { inst, .. } => inst.root_for(note),
            Source::Sample { .. } => None,
        }
    }

    /// Decodifica a amostra `i` para PCM em ponto flutuante (esquerda, direita).
    pub fn decode(&self, i: usize) -> Result<(Vec<f32>, Option<Vec<f32>>), String> {
        match &self.source {
            Source::Piano { bytes, inst } => {
                let s = inst.strokes.get(i).ok_or("amostra inexistente")?;
                inst.decode(s, bytes)
            }
            Source::Sample { strokes } => {
                let s = strokes.get(i).ok_or("amostra inexistente")?;
                Ok((s.left.clone(), s.right.clone()))
            }
        }
    }
}

// ---------------- interface em C ----------------

/// Informação de uma amostra, para C.
#[repr(C)]
pub struct KvnStrokeInfo {
    pub root_key: u8,
    pub vel_low: u8,
    pub kind: u8,
    pub channels: u8,
    pub sample_rate: u32,
    pub frames: u64,
    pub loop_start: i64,
    pub loop_end: i64,
    pub gain_db: f32,
}

/// Abre um arquivo Nord. Devolve nulo se não conseguir.
///
/// # Safety
/// `path` precisa ser um texto C válido (UTF-8, terminado em zero).
#[no_mangle]
pub unsafe extern "C" fn kvn_open(path: *const c_char) -> *mut NordFile {
    guard::run("kvn_open", std::ptr::null_mut(), || {
        if path.is_null() {
            return std::ptr::null_mut();
        }
        let p = CStr::from_ptr(path).to_string_lossy().to_string();
        match NordFile::open(Path::new(&p)) {
            Ok(f) => Box::into_raw(Box::new(f)),
            Err(_) => std::ptr::null_mut(),
        }
    })
}

/// # Safety
/// `f` veio de `kvn_open` e ainda não foi fechado.
#[no_mangle]
pub unsafe extern "C" fn kvn_close(f: *mut NordFile) {
    guard::run("kvn_close", (), || {
        if !f.is_null() {
            drop(Box::from_raw(f));
        }
    })
}

/// # Safety
/// `f` veio de `kvn_open`.
#[no_mangle]
pub unsafe extern "C" fn kvn_stroke_count(f: *const NordFile) -> u32 {
    guard::run("kvn_stroke_count", 0, || {
        f.as_ref().map_or(0, |f| f.strokes.len() as u32)
    })
}

/// # Safety
/// `f` veio de `kvn_open`; `out` aponta para um `KvnStrokeInfo`.
#[no_mangle]
pub unsafe extern "C" fn kvn_stroke_info(f: *const NordFile, i: u32, out: *mut KvnStrokeInfo) -> i32 {
    guard::run("kvn_stroke_info", 0, || {
        let (Some(f), Some(out)) = (f.as_ref(), out.as_mut()) else { return 0 };
        let Some(s) = f.strokes.get(i as usize) else { return 0 };
        *out = KvnStrokeInfo {
            root_key: s.root_key,
            vel_low: s.vel_low,
            kind: s.kind,
            channels: s.channels,
            sample_rate: s.sample_rate,
            frames: s.frames as u64,
            loop_start: s.loop_start,
            loop_end: s.loop_end,
            gain_db: s.gain_db,
        };
        1
    })
}

/// Nota-raiz da tecla `note`, ou -1.
///
/// # Safety
/// `f` veio de `kvn_open`.
#[no_mangle]
pub unsafe extern "C" fn kvn_root_for_key(f: *const NordFile, note: u8) -> i32 {
    guard::run("kvn_root_for_key", -1, || {
        f.as_ref().and_then(|f| f.root_for_key(note)).map_or(-1, i32::from)
    })
}

/// Decodifica a amostra `i`. Escreve até `max_frames` em `left` (e `right`, se não for nulo e a
/// amostra for estéreo; em mono a direita recebe uma cópia). Devolve os quadros escritos, ou -1.
///
/// # Safety
/// `left` (e `right`, se não nulo) têm espaço para `max_frames` floats.
#[no_mangle]
pub unsafe extern "C" fn kvn_decode(f: *const NordFile, i: u32, left: *mut f32, right: *mut f32, max_frames: u64) -> i64 {
    guard::run("kvn_decode", -1, || {
        let Some(f) = f.as_ref() else { return -1 };
        if left.is_null() {
            return -1;
        }
        let Ok((l, r)) = f.decode(i as usize) else { return -1 };
        let n = l.len().min(max_frames as usize);
        std::ptr::copy_nonoverlapping(l.as_ptr(), left, n);
        if !right.is_null() {
            let src = r.as_ref().unwrap_or(&l);
            std::ptr::copy_nonoverlapping(src.as_ptr(), right, n.min(src.len()));
        }
        n as i64
    })
}


// ---------------- motor de piano, para C ----------------

/// Cria o motor de piano para a taxa de amostragem dada.
#[no_mangle]
pub extern "C" fn kvp_new(sample_rate: f64) -> *mut piano::KvPiano {
    guard::run("kvp_new", std::ptr::null_mut(), || {
        Box::into_raw(Box::new(piano::KvPiano::new(sample_rate as f32)))
    })
}

/// # Safety
/// `p` veio de `kvp_new` e ainda não foi liberado.
#[no_mangle]
pub unsafe extern "C" fn kvp_free(p: *mut piano::KvPiano) {
    guard::run("kvp_free", (), || {
        if !p.is_null() {
            drop(Box::from_raw(p));
        }
    })
}

/// Pede para abrir um piano (.npno ou .sfz). Volta na hora; abre em segundo plano.
///
/// # Safety
/// `p` veio de `kvp_new`; `path` é um texto C válido.
#[no_mangle]
pub unsafe extern "C" fn kvp_load(p: *mut piano::KvPiano, path: *const c_char) {
    guard::run("kvp_load", (), || {
        if let (Some(p), false) = (p.as_ref(), path.is_null()) {
            let s = CStr::from_ptr(path).to_string_lossy().to_string();
            p.load(Path::new(&s));
        }
    })
}

/// 0 vazio, 1 abrindo, 2 pronto, -1 erro.
///
/// # Safety
/// `p` veio de `kvp_new`.
#[no_mangle]
pub unsafe extern "C" fn kvp_status(p: *const piano::KvPiano) -> i32 {
    guard::run("kvp_status", piano::STATUS_ERROR, || {
        p.as_ref().map_or(piano::STATUS_ERROR, |p| p.status())
    })
}

/// # Safety
/// `p` veio de `kvp_new`.
#[no_mangle]
pub unsafe extern "C" fn kvp_note_on(p: *mut piano::KvPiano, note: u8, velocity: u8) {
    guard::run("kvp_note_on", (), || {
        if let Some(p) = p.as_mut() {
            p.note_on(note, velocity);
        }
    })
}

/// # Safety
/// `p` veio de `kvp_new`.
#[no_mangle]
pub unsafe extern "C" fn kvp_note_off(p: *mut piano::KvPiano, note: u8) {
    guard::run("kvp_note_off", (), || {
        if let Some(p) = p.as_mut() {
            p.note_off(note);
        }
    })
}

/// # Safety
/// `p` veio de `kvp_new`.
#[no_mangle]
pub unsafe extern "C" fn kvp_controller(p: *mut piano::KvPiano, number: u8, value: u8) {
    guard::run("kvp_controller", (), || {
        if let Some(p) = p.as_mut() {
            p.controller(number, value);
        }
    })
}

/// Soma `frames` quadros do piano em `left` e `right`.
///
/// # Safety
/// `p` veio de `kvp_new`; `left` e `right` têm `frames` floats.
#[no_mangle]
pub unsafe extern "C" fn kvp_render_add(p: *mut piano::KvPiano, left: *mut f32, right: *mut f32, frames: u32) {
    guard::run("kvp_render_add", (), || {
        let Some(p) = p.as_mut() else { return };
        if left.is_null() || right.is_null() {
            return;
        }
        let l = std::slice::from_raw_parts_mut(left, frames as usize);
        let r = std::slice::from_raw_parts_mut(right, frames as usize);
        p.render_add(l, r);
    })
}

// ---------------- motor completo (piano + órgão + synth + efeitos), para C ----------------

/// Procura os IRs (C:\\KV\\IR e as pastas que começam com "IR" dentro de C:\\KV), separa por tipo
/// (Reverb, Gabinete, Leslie, Corpo: pela pasta ou, fora delas, pela duração) e grava as listas
/// para a interface em `kvnord`: `irs.txt` (nomes do reverb, linha 1 = ReverbIR 1, como antes) e
/// `irs-<tipo>.txt` com "pasta|nome" (linha 1 = IR 1 do parâmetro do tipo).
fn start_ir_scan(dir: std::path::PathBuf) {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(move || {
        std::thread::spawn(move || {
            let base = dir.parent().and_then(|p| p.parent()).map(|p| p.to_path_buf()).unwrap_or_else(|| dir.clone());
            let folders = kvfx::find_ir_folders(&base);
            let all = irconv::classify(&folders, &irconv::wav_seconds);
            let _ = std::fs::create_dir_all(&dir);
            for kind in irconv::IrKind::ALL {
                let list: Vec<irconv::IrEntry> = all.iter().filter(|(k, _)| *k == kind).map(|(_, e)| e.clone()).collect();
                let _ = std::fs::write(dir.join(format!("irs-{}.txt", kind.file())), irconv::ui_lines(&list));
                if kind == irconv::IrKind::Reverb {
                    let names: Vec<String> = list.iter().map(|e| e.name.clone()).collect();
                    let paths: Vec<String> = list.iter().map(|e| e.path.to_string_lossy().to_string()).collect();
                    if let Ok(mut g) = kvfx::IR_LIST.lock() {
                        *g = list.iter().map(|e| e.path.clone()).collect();
                    }
                    let _ = std::fs::write(dir.join("irs.txt"), names.join("\r\n"));
                    let _ = std::fs::write(dir.join("irs-caminhos.txt"), paths.join("\r\n"));
                } else if let Some(m) = irconv::list_of(kind) {
                    if let Ok(mut g) = m.lock() {
                        *g = list;
                    }
                }
            }
        });
    });
}

/// Cria o motor completo.
#[no_mangle]
pub extern "C" fn kve_new(sample_rate: f64) -> *mut engine::KvEngine {
    guard::run("kve_new", std::ptr::null_mut(), || {
        engine::diag::ENGINES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = paths::kvnord();
        engine::diag::start(dir.join("diag.txt"), sample_rate as f32);
        // qual build está rodando, para a tela SETTINGS
        let _ = std::fs::create_dir_all(&dir);
        let _ = std::fs::write(dir.join("versao-motor.txt"), versao::text());
        start_ir_scan(dir);
        // tempo real: a thread de áudio não gera wavetables (ver synth_engines::REALTIME)
        synth_engines::REALTIME.store(true, std::sync::atomic::Ordering::Relaxed);
        Box::into_raw(Box::new(engine::KvEngine::new(sample_rate as f32)))
    })
}

/// # Safety
/// `e` veio de `kve_new` e ainda não foi liberado.
#[no_mangle]
pub unsafe extern "C" fn kve_free(e: *mut engine::KvEngine) {
    guard::run("kve_free", (), || {
        if !e.is_null() {
            drop(Box::from_raw(e));
        }
    })
}

/// Quantos parâmetros o motor tem.
#[no_mangle]
pub extern "C" fn kve_param_count() -> u32 {
    guard::run("kve_param_count", 0, || {
        engine::NUM_PARAMS as u32
    })
}

/// Muda um parâmetro (valor real: Hz, ms, dB...). Pode ser chamado de qualquer thread.
///
/// # Safety
/// `e` veio de `kve_new`.
#[no_mangle]
pub unsafe extern "C" fn kve_set_param(e: *const engine::KvEngine, index: u32, value: f32) {
    guard::run("kve_set_param", (), || {
        if let Some(e) = e.as_ref() {
            e.set_param(index as usize, value);
        }
    })
}

/// Abre um piano (.npno ou .sfz) em segundo plano.
///
/// # Safety
/// `e` veio de `kve_new`; `path` é um texto C válido.
#[no_mangle]
pub unsafe extern "C" fn kve_load_piano(e: *const engine::KvEngine, path: *const c_char) {
    guard::run("kve_load_piano", (), || {
        if let (Some(e), false) = (e.as_ref(), path.is_null()) {
            let s = CStr::from_ptr(path).to_string_lossy().to_string();
            // "SCAN|token|pasta": lê a pasta NORD e grava kvnord\catalogo.json (em segundo plano)
            // "SCAN|SYX|…", "SCAN|JUNO|…", "SCAN|DX7|…": sons do synth em .syx (syx.rs); vêm como
            // "SCAN|" para o nó do HISE não guardar nem repetir o pedido (sem recompilar o nó)
            if s.starts_with("SCAN|SYX|") || s.starts_with("SCAN|JUNO|") || s.starts_with("SCAN|DX7|") {
                let dir = paths::kvnord();
                let shared = e.shared.clone();
                std::thread::spawn(move || guard::run("SYX", (), || syx::pedido(&s, &dir, Some(&shared.fm_bank))));
                return;
            }
            if s.starts_with("SCAN|") {
                let dir = paths::kvnord();
                // um SCAN por vez: dois juntos gravavam o mesmo catalogo.tmp e podiam estragar o
                // catalogo.json
                static UM_POR_VEZ: std::sync::Mutex<()> = std::sync::Mutex::new(());
                std::thread::spawn(move || {
                    let _g = UM_POR_VEZ.lock().unwrap_or_else(|e| e.into_inner());
                    guard::run("SCAN", (), || nordlib::scan_request(&s, &dir));
                });
                return;
            }
            e.load_piano(Path::new(&s));
        }
    })
}

/// Lê a lista de bancos .syx do DX7 (arquivo de texto, um caminho por linha), troca o banco do
/// FM e grava os nomes das vozes em `names_out` (um por linha). Pode ser chamado de qualquer thread.
///
/// # Safety
/// `e` veio de `kve_new`; os dois caminhos são textos C válidos.
#[no_mangle]
pub unsafe extern "C" fn kve_load_fm_list(e: *const engine::KvEngine, list_file: *const c_char, names_out: *const c_char) -> i32 {
    guard::run("kve_load_fm_list", -1, || {
        let Some(e) = e.as_ref() else { return -1 };
        if list_file.is_null() || names_out.is_null() {
            return -1;
        }
        let lf = CStr::from_ptr(list_file).to_string_lossy().to_string();
        let no = CStr::from_ptr(names_out).to_string_lossy().to_string();
        let list = std::fs::read_to_string(&lf).unwrap_or_default();
        let names = e.shared.load_fm_list(&list);
        let n = names.lines().count() as i32;
        let _ = std::fs::write(no, names);
        n
    })
}

/// 0 vazio, 1 abrindo, 2 pronto, -1 erro.
///
/// # Safety
/// `e` veio de `kve_new`.
#[no_mangle]
pub unsafe extern "C" fn kve_piano_status(e: *const engine::KvEngine) -> i32 {
    guard::run("kve_piano_status", piano::STATUS_ERROR, || {
        e.as_ref().map_or(piano::STATUS_ERROR, |e| e.piano_status())
    })
}

/// # Safety
/// `e` veio de `kve_new`; chamar do mesmo thread do áudio.
#[no_mangle]
pub unsafe extern "C" fn kve_note_on(e: *mut engine::KvEngine, note: u8, velocity: u8) {
    guard::run("kve_note_on", (), || {
        if let Some(e) = e.as_mut() {
            e.note_on(note, velocity);
        }
    })
}

/// # Safety
/// `e` veio de `kve_new`; chamar do mesmo thread do áudio.
#[no_mangle]
pub unsafe extern "C" fn kve_note_off(e: *mut engine::KvEngine, note: u8) {
    guard::run("kve_note_off", (), || {
        if let Some(e) = e.as_mut() {
            e.note_off(note);
        }
    })
}

/// # Safety
/// `e` veio de `kve_new`; chamar do mesmo thread do áudio.
#[no_mangle]
pub unsafe extern "C" fn kve_controller(e: *mut engine::KvEngine, number: u8, value: u8) {
    guard::run("kve_controller", (), || {
        if let Some(e) = e.as_mut() {
            e.controller(number, value);
        }
    })
}

/// Canal MIDI (1..16) dos próximos eventos, para o MIDI por seção; 0 = sem canal.
///
/// # Safety
/// `e` veio de `kve_new`; chamar do mesmo thread do áudio.
#[no_mangle]
pub unsafe extern "C" fn kve_set_channel(e: *mut engine::KvEngine, ch: u8) {
    guard::run("kve_set_channel", (), || {
        if let Some(e) = e.as_mut() {
            e.set_channel(ch);
        }
    })
}

/// Pitch bend de -1 a 1.
///
/// # Safety
/// `e` veio de `kve_new`; chamar do mesmo thread do áudio.
#[no_mangle]
pub unsafe extern "C" fn kve_pitch_bend(e: *mut engine::KvEngine, value: f32) {
    guard::run("kve_pitch_bend", (), || {
        if let Some(e) = e.as_mut() {
            e.pitch_bend(value);
        }
    })
}

/// # Safety
/// `e` veio de `kve_new`; chamar do mesmo thread do áudio.
#[no_mangle]
pub unsafe extern "C" fn kve_set_bpm(e: *mut engine::KvEngine, bpm: f32) {
    guard::run("kve_set_bpm", (), || {
        if let Some(e) = e.as_mut() {
            e.set_bpm(bpm);
        }
    })
}

/// Passa `left`/`right` pelo motor: soma piano, órgão e synth (com os efeitos de cada um) ao que
/// já estava no buffer e aplica a cadeia master.
///
/// # Safety
/// `e` veio de `kve_new`; `left` e `right` têm `frames` floats.
#[no_mangle]
pub unsafe extern "C" fn kve_render(e: *mut engine::KvEngine, left: *mut f32, right: *mut f32, frames: u32) {
    render_guarded(e, left, right, frames, "kve_render", engine::KvEngine::render_add);
}

/// Como `kve_render`, mas o que chega no buffer é a entrada de áudio (microfone do VOCODER): o
/// motor lê, apaga e escreve o instrumento no lugar.
///
/// # Safety
/// `e` veio de `kve_new`; `left` e `right` têm `frames` floats.
#[no_mangle]
pub unsafe extern "C" fn kve_render_input(e: *mut engine::KvEngine, left: *mut f32, right: *mut f32, frames: u32) {
    render_guarded(e, left, right, frames, "kve_render_input", engine::KvEngine::render_with_input);
}

/// O que a tela quer ver ao vivo: 0 nada, 1 luzes do STAGE, 10 ou mais os visores da BOUTIQUE
/// (ver `visores`). Pode ser chamado de qualquer thread.
///
/// # Safety
/// `e` veio de `kve_new`.
#[no_mangle]
pub unsafe extern "C" fn kve_visores_modo(e: *const engine::KvEngine, modo: u32) {
    guard::run("kve_visores_modo", (), || {
        if let Some(e) = e.as_ref() {
            e.visores.pede(modo);
        }
    })
}

/// Depois de cada bloco de `frames` amostras: 1 se `out` (`tam` floats) recebeu um quadro novo.
///
/// # Safety
/// `e` veio de `kve_new`; chamar do mesmo thread do áudio; `out` tem `tam` floats.
#[no_mangle]
pub unsafe extern "C" fn kve_visores(e: *mut engine::KvEngine, frames: u32, out: *mut f32, tam: u32) -> i32 {
    guard::run("kve_visores", 0, || {
        let Some(e) = e.as_mut() else { return 0 };
        if out.is_null() || (tam as usize) < visores::QUADRO {
            return 0;
        }
        i32::from(e.visores.quadro(frames as usize, std::slice::from_raw_parts_mut(out, tam as usize)))
    })
}

/// Erros seguidos no áudio até o motor se calar por um tempo.
pub const MAX_RENDER_FAULTS: u32 = 3;
/// Quanto o motor calado espera até tentar de novo, em segundos. Antes ele ficava mudo até o
/// programa ser fechado e aberto.
pub const ESPERA_DEPOIS_DO_ERRO: f32 = 1.0;

/// Áudio protegido: se o motor der erro no meio do bloco, o bloco sai em silêncio (nada de lixo
/// pela metade), as notas são soltas e o HISE continua; com erros seguidos o motor se cala
/// por `ESPERA_DEPOIS_DO_ERRO` e tenta de novo.
unsafe fn render_guarded(e: *mut engine::KvEngine, left: *mut f32, right: *mut f32, frames: u32, onde: &'static str, f: fn(&mut engine::KvEngine, &mut [f32], &mut [f32])) {
    let Some(e) = e.as_mut() else { return };
    if left.is_null() || right.is_null() {
        return;
    }
    if e.render_faults >= MAX_RENDER_FAULTS && e.render_espera > 0 {
        e.render_espera = e.render_espera.saturating_sub(frames);
        return;
    }
    let l = std::slice::from_raw_parts_mut(left, frames as usize);
    let r = std::slice::from_raw_parts_mut(right, frames as usize);
    // números minúsculos (denormais) viram zero só enquanto o motor calcula este bloco
    let _ftz = ftz::Guard::on();
    // tempo deste bloco, para o diag.txt (Instant não pede memória nem espera trava)
    let t0 = std::time::Instant::now();
    let ok = guard::run(onde, false, || {
        f(e, l, r);
        true
    });
    engine::diag::block_time(t0.elapsed().as_nanos() as u64, frames, e.sample_rate());
    if ok {
        e.render_faults = 0;
        return;
    }
    l.fill(0.0);
    r.fill(0.0);
    e.render_faults = e.render_faults.saturating_add(1);
    if e.render_faults >= MAX_RENDER_FAULTS {
        e.render_espera = (e.sample_rate() * ESPERA_DEPOIS_DO_ERRO) as u32;
    }
    guard::run("panic", (), || e.depois_do_erro());
}

/// FTZ e DAZ do processador: números minúsculos (denormais, abaixo de ~1e-38) viram zero em vez
/// de serem calculados devagar. Sem isso, efeitos com realimentação (FITA, TRAFO) deixam o bloco
/// até 17 vezes mais lento no silêncio depois de tocar. Não muda o som: esses números estão uns
/// 760 dB abaixo do volume máximo. O estado antigo volta no fim do bloco, para não mexer no resto
/// do HISE.
pub mod ftz {
    pub struct Guard {
        #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
        old: u32,
    }

    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    #[allow(deprecated)]
    mod csr {
        #[cfg(target_arch = "x86")]
        pub use std::arch::x86::{_mm_getcsr as get, _mm_setcsr as set};
        #[cfg(target_arch = "x86_64")]
        pub use std::arch::x86_64::{_mm_getcsr as get, _mm_setcsr as set};
    }

    /// bits FTZ (15) e DAZ (6) do MXCSR
    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    const FTZ_DAZ: u32 = 0x8040;

    impl Guard {
        #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
        #[allow(deprecated)]
        pub fn on() -> Self {
            // SAFETY: só liga os dois bits de arredondamento de números minúsculos; o SSE é
            // obrigatório em x86_64 e o motor já exige SSE2 no x86
            unsafe {
                let old = csr::get();
                csr::set(old | FTZ_DAZ);
                Guard { old }
            }
        }
        #[cfg(not(any(target_arch = "x86_64", target_arch = "x86")))]
        pub fn on() -> Self {
            Guard {}
        }
    }

    /// O MXCSR desta thread (0 fora do x86).
    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    #[allow(deprecated)]
    pub fn atual() -> u32 {
        // SAFETY: só lê o registrador
        unsafe { csr::get() }
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86")))]
    pub fn atual() -> u32 {
        0
    }

    /// Põe nesta thread o MXCSR de outra (os núcleos extras copiam o da thread que pediu o
    /// bloco, para calcular igual a ela). Só serve para threads do próprio motor.
    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    #[allow(deprecated)]
    pub fn define(v: u32) {
        // SAFETY: `v` veio de `atual()` em outra thread do motor; só muda se for diferente
        unsafe {
            if csr::get() != v {
                csr::set(v)
            }
        }
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86")))]
    pub fn define(_v: u32) {}

    impl Drop for Guard {
        #[allow(deprecated)]
        fn drop(&mut self) {
            #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
            // SAFETY: devolve o valor que estava antes do bloco
            unsafe {
                csr::set(self.old)
            }
        }
    }
}

/// A fronteira com o HISE (C++): um pânico do Rust que atravessasse uma função `extern "C"`
/// fecharia o programa inteiro (o Rust aborta). Cada função exportada passa por aqui: o erro vira
/// o valor de "falhou" da função, conta no diag.txt e o HISE segue rodando.
/// Precisa de `panic = "unwind"` (o padrão; está fixo no Cargo.toml).
pub mod guard {
    use std::panic::{catch_unwind, AssertUnwindSafe};

    /// O texto de um pânico.
    pub fn texto(p: &(dyn std::any::Any + Send)) -> String {
        p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "?".into())
    }

    /// Para os fios que abrem arquivos (piano, IRs): um pânico ao ler um arquivo estragado vira
    /// um erro comum daquele arquivo, e o fio segue vivo para os próximos (antes o fio morria e
    /// o piano ficava "abrindo" até fechar o programa).
    pub fn tenta<T>(onde: &'static str, f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
        match catch_unwind(AssertUnwindSafe(f)) {
            Ok(v) => v,
            Err(p) => {
                let t = texto(&*p);
                crate::engine::diag::fault(onde, &t);
                Err(t)
            }
        }
    }

    pub fn run<R>(onde: &'static str, falhou: R, f: impl FnOnce() -> R) -> R {
        match catch_unwind(AssertUnwindSafe(f)) {
            Ok(v) => v,
            Err(p) => {
                crate::engine::diag::fault(onde, &texto(&*p));
                falhou
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(any(target_arch = "x86_64", target_arch = "x86"))]
    #[test]
    fn ftz_so_durante_o_bloco() {
        let tiny = std::hint::black_box(1e-30f32);
        let k = std::hint::black_box(1e-10f32);
        assert!((tiny * k).is_subnormal(), "sem a proteção o resultado é denormal");
        {
            let _g = ftz::Guard::on();
            assert_eq!(std::hint::black_box(tiny) * std::hint::black_box(k), 0.0);
        }
        // fora do bloco o processador volta como estava (o resto do HISE não muda)
        assert!((std::hint::black_box(tiny) * std::hint::black_box(k)).is_subnormal());
    }

    #[test]
    fn tempo_do_bloco_no_diag() {
        use engine::diag;
        // 64 amostras a 48 kHz = 1,333 ms; metade disso = 50%
        assert_eq!(diag::load_permille(666_667, 64, 48_000.0), 500);
        assert_eq!(diag::load_permille(1_333_333, 64, 48_000.0), 1000);
        assert_eq!(diag::load_permille(10, 0, 48_000.0), 0);
        assert_eq!(diag::load_permille(10, 64, 0.0), 0);
        // um bloco que passou do tempo entra na conta de atrasados
        let antes = diag::LATE.load(std::sync::atomic::Ordering::Relaxed);
        diag::block_time(2_000_000, 64, 48_000.0);
        assert!(diag::LATE.load(std::sync::atomic::Ordering::Relaxed) > antes);
        let t = diag::block_lines();
        assert!(t.contains("blocos que passaram de 100% desde que abriu:"), "{t}");
        assert!(t.contains("pior uso:"), "{t}");
    }

    /// 0.18.1: o diag.txt diz qual motor está rodando e se os núcleos extras ajudam.
    #[test]
    fn versao_e_nucleos_no_diag() {
        use engine::diag;
        let h = diag::header_lines(8, Some("2"));
        assert!(h.starts_with("versao: motor "), "{h}");
        assert!(h.contains(env!("CARGO_PKG_VERSION")), "{h}");
        assert!(h.contains("processador: 8 nucleos; o motor usa "), "{h}");
        assert!(h.contains("(KV_NUCLEOS=2)"), "{h}");
        assert!(h.contains("\r\nsimd: "), "{h}");
        assert!(!diag::header_lines(4, None).contains("KV_NUCLEOS"));
        // um bloco dividido entre núcleos aparece na conta de trabalhos
        let p = crate::pool::Pool::new(2);
        let c = std::sync::atomic::AtomicU32::new(0);
        assert!(p.run(4, &c, |c, _| {
            c.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        }));
        assert_eq!(c.load(std::sync::atomic::Ordering::Relaxed), 4);
        let t = diag::jobs_line();
        assert!(t.starts_with("trabalhos no ultimo segundo: "), "{t}");
        assert!(t.contains("nos nucleos extras ("), "{t}");
        assert!(!t.starts_with("trabalhos no ultimo segundo: 0 no nucleo do audio, 0 "), "{t}");
    }

    #[test]
    fn rejects_unknown_extension() {
        let dir = std::env::temp_dir().join("kvn_test.txt");
        std::fs::write(&dir, b"x").unwrap();
        assert!(NordFile::open(&dir).is_err());
    }

    #[test]
    fn panic_in_ffi_does_not_escape() {
        let before = engine::diag::FAULTS.load(std::sync::atomic::Ordering::Relaxed);
        let v = guard::run("teste", -7, || -> i32 { panic!("erro de teste") });
        assert_eq!(v, -7);
        assert!(engine::diag::FAULTS.load(std::sync::atomic::Ordering::Relaxed) > before);
    }

    #[test]
    fn render_survives_engine_panic_and_comes_back() {
        unsafe {
            let e = kve_new(48_000.0);
            // se o motor não abriu, o teste para aqui em vez de usar um ponteiro nulo
            let motor = || e.as_mut().expect("o motor não abriu");
            let mut l = vec![0.5f32; 256];
            let mut r = vec![0.5f32; 256];
            motor().test_panic = true;
            kve_render(e, l.as_mut_ptr(), r.as_mut_ptr(), 256);
            // o bloco com erro sai em silêncio
            assert!(l.iter().chain(&r).all(|x| *x == 0.0));
            assert_eq!(motor().render_faults, 1);
            // voltou ao normal: zera a contagem
            motor().test_panic = false;
            kve_render(e, l.as_mut_ptr(), r.as_mut_ptr(), 256);
            assert_eq!(motor().render_faults, 0);
            // erros seguidos: o motor se cala e não chama mais o render
            motor().test_panic = true;
            for _ in 0..MAX_RENDER_FAULTS {
                kve_render(e, l.as_mut_ptr(), r.as_mut_ptr(), 256);
            }
            assert_eq!(motor().render_faults, MAX_RENDER_FAULTS);
            l.fill(0.25);
            kve_render_input(e, l.as_mut_ptr(), r.as_mut_ptr(), 256);
            assert!(l.iter().all(|x| *x == 0.25));
            // passado o tempo de espera, tenta de novo; ainda com erro, cala outra vez
            for _ in 0..200 {
                kve_render(e, l.as_mut_ptr(), r.as_mut_ptr(), 256);
            }
            assert!(motor().render_faults > MAX_RENDER_FAULTS);
            // sem o erro, volta a tocar sozinho
            motor().test_panic = false;
            for _ in 0..200 {
                kve_render(e, l.as_mut_ptr(), r.as_mut_ptr(), 256);
            }
            assert_eq!(motor().render_faults, 0);
            kve_free(e);
        }
    }

    #[test]
    fn c_api_handles_null() {
        unsafe {
            assert!(kvn_open(std::ptr::null()).is_null());
            assert_eq!(kvn_stroke_count(std::ptr::null()), 0);
            assert_eq!(kvn_root_for_key(std::ptr::null(), 60), -1);
            kvn_close(std::ptr::null_mut());
        }
    }

    /// Com um piano de verdade (KVN_TEST_NPNO aponta para um .npno), abre e decodifica a 1ª amostra.
    #[test]
    fn decodes_real_piano_when_available() {
        let Ok(p) = std::env::var("KVN_TEST_NPNO") else { return };
        let f = NordFile::open(Path::new(&p)).unwrap();
        assert!(!f.strokes.is_empty());
        let (l, _) = f.decode(0).unwrap();
        assert_eq!(l.len(), f.strokes[0].frames);
        assert!(l.iter().any(|x| x.abs() > 1e-4));
    }
}
