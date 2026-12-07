//! Motor de piano do KV Stage: o piano do ND (`nord_core::piano::PianoLayer`) tocando os arquivos
//! originais (`.npno` ou `.sfz`), com
//! - carregamento em segundo plano (o som atual continua tocando enquanto o novo abre);
//! - troca sem corte: duas camadas; as notas novas vão para o piano novo e as que já soavam
//!   terminam no antigo, que só é liberado quando fica em silêncio.

use nord_core::piano::{NpnoSound, PianoLayer};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

/// Estado do carregamento (lido pela interface).
pub const STATUS_EMPTY: i32 = 0;
pub const STATUS_LOADING: i32 = 1;
pub const STATUS_READY: i32 = 2;
pub const STATUS_ERROR: i32 = -1;

/// Silêncio: abaixo disso (~ -96 dB) por 0,5 s a camada antiga é liberada.
const SILENCE_LEVEL: f32 = 1.6e-5;
const SILENCE_SECONDS: f32 = 0.5;

enum Job {
    Load(PathBuf),
    Drop(Arc<NpnoSound>),
}

pub struct KvPiano {
    layers: [PianoLayer; 2],
    loaded: [bool; 2],
    current: usize,
    old_active: bool,
    old_quiet_frames: usize,
    quiet_limit: usize,
    pedal_down: bool,
    jobs: Sender<Job>,
    ready: Receiver<Arc<NpnoSound>>,
    status: Arc<AtomicI32>,
}

pub fn load_sound(path: &Path) -> Result<NpnoSound, String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "npno" => {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            NpnoSound::from_npno_bytes(&bytes)
        }
        "sfz" => NpnoSound::from_sfz_path(path),
        _ => Err(format!("o piano não abre arquivos .{ext}")),
    }
}

impl KvPiano {
    pub fn new(sample_rate: f32) -> Self {
        let (jobs, job_rx) = channel::<Job>();
        let (ready_tx, ready) = channel::<Arc<NpnoSound>>();
        let status = Arc::new(AtomicI32::new(STATUS_EMPTY));
        let st = status.clone();
        std::thread::Builder::new()
            .name("kv-piano-loader".into())
            .spawn(move || {
                for job in job_rx {
                    match job {
                        Job::Load(p) => {
                            st.store(STATUS_LOADING, Ordering::Release);
                            match load_sound(&p) {
                                Ok(s) => {
                                    if ready_tx.send(Arc::new(s)).is_err() {
                                        break;
                                    }
                                    st.store(STATUS_READY, Ordering::Release);
                                }
                                Err(_) => st.store(STATUS_ERROR, Ordering::Release),
                            }
                        }
                        Job::Drop(s) => drop(s),
                    }
                }
            })
            .expect("thread do carregador");
        let mut a = PianoLayer::new(sample_rate);
        let mut b = PianoLayer::new(sample_rate);
        // sem som até o primeiro carregamento (o ND começa com um piano sintético de teste)
        a.set_sound(None);
        b.set_sound(None);
        Self {
            layers: [a, b],
            loaded: [false, false],
            current: 0,
            old_active: false,
            old_quiet_frames: 0,
            quiet_limit: (sample_rate * SILENCE_SECONDS) as usize,
            pedal_down: false,
            jobs,
            ready,
            status,
        }
    }

    /// Pede para abrir um piano; volta na hora (abre em segundo plano).
    pub fn load(&self, path: &Path) {
        let _ = self.jobs.send(Job::Load(path.to_path_buf()));
    }

    pub fn current_loaded(&self) -> bool {
        self.loaded[self.current]
    }

    pub fn status(&self) -> i32 {
        self.status.load(Ordering::Acquire)
    }

    /// Chamado no começo de cada bloco de áudio: troca para o piano novo, se ele ficou pronto.
    fn poll(&mut self) {
        if let Ok(sound) = self.ready.try_recv() {
            let next = 1 - self.current;
            // a camada que recebe o som novo é a mais antiga; ela já está (ou fica) em silêncio
            if let Some(old) = self.layers[next].replace_sound(Some(sound)) {
                let _ = self.jobs.send(Job::Drop(old));
            }
            self.loaded[next] = true;
            self.layers[next].set_damper_pedal(self.pedal_down, 64);
            self.old_active = true;
            self.old_quiet_frames = 0;
            self.current = next;
        }
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        if self.loaded[self.current] {
            self.layers[self.current].note_on(note, velocity);
        }
    }

    pub fn note_off(&mut self, note: u8) {
        self.layers[0].note_off(note);
        self.layers[1].note_off(note);
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        if number == 64 {
            let down = value >= 64;
            self.pedal_down = down;
            self.layers[0].set_damper_pedal(down, value);
            self.layers[1].set_damper_pedal(down, value);
        }
    }

    /// Soma o piano em `left`/`right` (não apaga o que já havia no buffer).
    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.poll();
        let n = left.len().min(right.len());
        let cur = self.current;
        let old = 1 - cur;
        if !self.loaded[cur] {
            return;
        }
        for i in 0..n {
            let [l, r] = self.layers[cur].render_frame();
            let (mut ol, mut or) = (0.0, 0.0);
            if self.old_active {
                let f = self.layers[old].render_frame();
                ol = f[0];
                or = f[1];
                if ol.abs() < SILENCE_LEVEL && or.abs() < SILENCE_LEVEL {
                    self.old_quiet_frames += 1;
                    if self.old_quiet_frames >= self.quiet_limit {
                        self.old_active = false;
                        self.loaded[old] = false;
                        if let Some(s) = self.layers[old].replace_sound(None) {
                            let _ = self.jobs.send(Job::Drop(s));
                        }
                    }
                } else {
                    self.old_quiet_frames = 0;
                }
            }
            left[i] += l + ol;
            right[i] += r + or;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn silent_until_loaded() {
        let mut p = KvPiano::new(48000.0);
        p.note_on(60, 100);
        let (mut l, mut r) = (vec![0.0; 512], vec![0.0; 512]);
        p.render_add(&mut l, &mut r);
        assert!(l.iter().chain(r.iter()).all(|x| x.abs() < 1e-6));
        assert_eq!(p.status(), STATUS_EMPTY);
    }

    #[test]
    fn bad_file_reports_error() {
        let p = KvPiano::new(48000.0);
        p.load(Path::new("/nao/existe.npno"));
        for _ in 0..200 {
            if p.status() == STATUS_ERROR {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("status = {}", p.status());
    }

    /// Com KVN_TEST_NPNO: abre o piano, toca um acorde e confere que soa.
    #[test]
    fn plays_real_piano_when_available() {
        let Ok(path) = std::env::var("KVN_TEST_NPNO") else { return };
        let mut p = KvPiano::new(48000.0);
        p.load(Path::new(&path));
        let (mut l, mut r) = (vec![0.0f32; 480], vec![0.0f32; 480]);
        for _ in 0..3000 {
            p.render_add(&mut l, &mut r);
            if p.status() == STATUS_READY {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        p.render_add(&mut l, &mut r); // recebe o som
        for n in [60, 64, 67] {
            p.note_on(n, 100);
        }
        let mut peak = 0.0f32;
        for _ in 0..100 {
            l.fill(0.0);
            r.fill(0.0);
            p.render_add(&mut l, &mut r);
            peak = l.iter().fold(peak, |a, &x| a.max(x.abs()));
        }
        assert!(peak > 0.01, "pico {peak}");
    }

    /// Com KVN_TEST_NPNO: nota segurada continua soando depois de trocar de piano.
    #[test]
    fn held_note_survives_switch_when_available() {
        let Ok(path) = std::env::var("KVN_TEST_NPNO") else { return };
        let mut p = KvPiano::new(48000.0);
        let (mut l, mut r) = (vec![0.0f32; 480], vec![0.0f32; 480]);
        let wait = |p: &mut KvPiano, l: &mut Vec<f32>, r: &mut Vec<f32>| {
            for _ in 0..3000 {
                p.render_add(l, r);
                if p.current_loaded() { break; }
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
        };
        p.load(Path::new(&path));
        wait(&mut p, &mut l, &mut r);
        p.note_on(48, 110);
        p.render_add(&mut l, &mut r);
        let first = p.current;
        p.load(Path::new(&path));
        for _ in 0..3000 {
            p.render_add(&mut l, &mut r);
            if p.current != first { break; }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_ne!(p.current, first, "não trocou");
        assert!(p.old_active, "camada antiga deveria seguir soando");
        let mut peak = 0.0f32;
        for _ in 0..20 {
            l.fill(0.0); r.fill(0.0);
            p.render_add(&mut l, &mut r);
            peak = l.iter().fold(peak, |a, &x| a.max(x.abs()));
        }
        assert!(peak > 0.005, "nota antiga sumiu: pico {peak}");
    }
}
