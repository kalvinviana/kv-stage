//! Núcleos extras do processador para o motor (0.18.0).
//!
//! O HISE chama o motor numa única thread de áudio. Com tudo ligado e a SOBREAMOSTRAGEM na MAX,
//! um núcleo só não dá conta em todos os blocos (o diag.txt mostrou blocos passando de 100%), e o
//! som sai com um chiado rápido. Aqui o bloco é dividido em trabalhos independentes (cada camada
//! do synth, o órgão, o piano) que rodam ao mesmo tempo em outros núcleos.
//!
//! Regras de tempo real:
//! - nada de memória pedida ou liberada durante o áudio (as threads nascem com o motor);
//! - a thread de áudio nunca espera um trabalho que ainda não começou: ela mesma pega os
//!   trabalhos que sobraram. Se o Windows atrasar os núcleos extras (navegador pesado), o bloco
//!   sai como antes, todo na thread de áudio; ela só espera um trabalho que outro núcleo já está
//!   fazendo;
//! - os núcleos extras dormem entre os blocos (não gastam processador nem bateria) e, no Windows,
//!   pedem a mesma prioridade de áudio do HISE (MMCSS "Pro Audio").
//!
//! Núcleos presos (KV_NUCLEOS_FIXOS=1, desligado se não tiver): cada núcleo extra fica preso num
//! núcleo físico diferente, pulando o primeiro (o Windows e o driver de áudio usam muito ele).
//! O Windows mostra cada núcleo físico como dois (Hyper-Threading); soltos, dois núcleos extras
//! podem cair no mesmo núcleo físico e um atrasa o outro. Presos, cada um tem o seu, mas não podem
//! fugir quando outro programa pesa naquele núcleo. Só medindo no PC para saber o que é melhor
//! (o build\Testar-KV.ps1 mede as duas formas). O som não muda.
//!
//! O resultado é o mesmo, bit a bit, com qualquer número de núcleos: cada trabalho mexe só nas
//! suas partes do motor e a soma das seções acontece depois, na ordem de sempre.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicPtr, AtomicU32, AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::{JoinHandle, Thread};

/// No máximo 3 núcleos extras (o motor tem até 6 trabalhos por bloco).
pub const MAX_WORKERS: usize = 3;

/// Testes: chamado com `true` antes e `false` depois de cada trabalho num núcleo extra (o teste
/// sem_alocacao conta a memória pedida também ali).
static JOB_HOOK: AtomicUsize = AtomicUsize::new(0);

pub fn set_job_hook(f: fn(bool)) {
    JOB_HOOK.store(f as usize, Ordering::Release);
}

fn job_hook(on: bool) {
    let h = JOB_HOOK.load(Ordering::Acquire);
    if h != 0 {
        // SAFETY: só `set_job_hook` grava aqui, sempre um `fn(bool)`
        let f: fn(bool) = unsafe { std::mem::transmute::<usize, fn(bool)>(h) };
        f(on);
    }
}

/// KV_NUCLEOS_FIXOS=1 (ou "sim"): prender cada núcleo extra num núcleo físico diferente.
pub fn fixos_pedido() -> bool {
    std::env::var("KV_NUCLEOS_FIXOS").map(|v| matches!(v.trim(), "1" | "sim" | "SIM" | "Sim")).unwrap_or(false)
}

/// Qual núcleo físico cada núcleo extra pega: pula o primeiro e dá um diferente a cada um; os que
/// sobrarem (processador com poucos núcleos físicos) ficam soltos. `fisicos` = máscara de cada
/// núcleo físico (os núcleos do Windows que são dele).
pub fn escolher_fixos(fisicos: &[usize], workers: usize) -> Vec<Option<usize>> {
    (0..workers).map(|w| fisicos.get(w + 1).copied()).collect()
}

/// Quantos núcleos extras usar: KV_NUCLEOS=n (total, contando o do áudio; 1 = como antes da
/// 0.18.0) ou o processador menos um, até `MAX_WORKERS`.
pub fn default_workers() -> usize {
    if let Some(n) = std::env::var("KV_NUCLEOS").ok().and_then(|v| v.trim().parse::<usize>().ok()) {
        return n.saturating_sub(1).min(MAX_WORKERS);
    }
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1).saturating_sub(1).min(MAX_WORKERS)
}

struct Shared {
    /// geração do bloco (32 bits altos), quantos trabalhos o bloco tem (16 bits) e o próximo
    /// trabalho a pegar (16 bits baixos), num número só: um núcleo atrasado do bloco anterior
    /// nunca vê a geração velha junto com a quantidade do bloco novo (antes eram dois atômicos,
    /// e um núcleo atrasado podia pegar um trabalho a mais, que rodava duas vezes ou depois de
    /// o bloco ter terminado, com os dados do bloco anterior)
    slot: AtomicU64,
    done: AtomicUsize,
    failed: AtomicBool,
    /// texto do último erro de um trabalho (vai para o diag.txt)
    erro: std::sync::Mutex<String>,
    stop: AtomicBool,
    ctx: AtomicPtr<()>,
    func: AtomicUsize,
    call: AtomicUsize,
    /// o MXCSR (FTZ/DAZ) da thread que pediu o bloco: os núcleos extras calculam igual a ela
    /// (antes só a thread de áudio tinha os denormais zerados, e os extras ficavam lentos no
    /// silêncio depois de um reverb ou delay)
    csr: AtomicU32,
}

type Call = unsafe fn(*const (), usize, usize);

/// SAFETY: `ctx` aponta para um `C` vivo e `f` é um `fn(&C, usize)` (ver `Pool::run`).
unsafe fn call_as<C>(ctx: *const (), f: usize, i: usize) {
    let f: fn(&C, usize) = std::mem::transmute::<usize, fn(&C, usize)>(f);
    f(&*(ctx as *const C), i)
}

impl Shared {
    fn claim(&self, gen: u64) -> Option<usize> {
        loop {
            let s = self.slot.load(Ordering::Acquire);
            if s >> 32 != gen {
                return None;
            }
            let n = (s >> 16) & 0xffff;
            let i = s & 0xffff;
            if i >= n {
                return None;
            }
            if self.slot.compare_exchange_weak(s, s + 1, Ordering::AcqRel, Ordering::Acquire).is_ok() {
                return Some(i as usize);
            }
        }
    }

    fn exec(&self, i: usize, worker: bool) {
        let ctx = self.ctx.load(Ordering::Acquire) as *const ();
        let f = self.func.load(Ordering::Acquire);
        let call = self.call.load(Ordering::Acquire);
        if worker {
            crate::ftz::define(self.csr.load(Ordering::Acquire));
            job_hook(true);
        }
        let r = catch_unwind(AssertUnwindSafe(|| {
            // SAFETY: gravados por `Pool::run` antes da geração; o `C` vive até todos terminarem
            let call: Call = unsafe { std::mem::transmute::<usize, Call>(call) };
            unsafe { call(ctx, f, i) }
        }));
        if worker {
            job_hook(false);
        }
        let conta = if worker { &crate::engine::diag::JOBS_EXTRA } else { &crate::engine::diag::JOBS_AUDIO };
        conta.fetch_add(1, Ordering::Relaxed);
        if let Err(p) = r {
            if let Ok(mut m) = self.erro.try_lock() {
                *m = crate::guard::texto(&*p);
            }
            self.failed.store(true, Ordering::Relaxed);
        }
        self.done.fetch_add(1, Ordering::Release);
    }
}

pub struct Pool {
    shared: Arc<Shared>,
    threads: Vec<(Thread, Option<JoinHandle<()>>)>,
}

impl Pool {
    pub fn new(workers: usize) -> Self {
        let shared = Arc::new(Shared {
            slot: AtomicU64::new(0),
            done: AtomicUsize::new(0),
            failed: AtomicBool::new(false),
            erro: std::sync::Mutex::new(String::new()),
            stop: AtomicBool::new(false),
            ctx: AtomicPtr::new(std::ptr::null_mut()),
            func: AtomicUsize::new(0),
            call: AtomicUsize::new(0),
            csr: AtomicU32::new(crate::ftz::atual()),
        });
        let mut threads = Vec::new();
        let n = workers.min(MAX_WORKERS);
        let fixos = if fixos_pedido() { escolher_fixos(&nucleos_fisicos(), n) } else { vec![None; n] };
        let presos = fixos.iter().filter(|m| m.is_some()).count();
        for (w, &mascara) in fixos.iter().enumerate() {
            let sh = shared.clone();
            let h = std::thread::Builder::new().name(format!("kv-nucleo-{}", w + 1)).spawn(move || worker(sh, mascara));
            if let Ok(h) = h {
                threads.push((h.thread().clone(), Some(h)));
            }
        }
        crate::engine::diag::NUCLEOS_EXTRAS.store(threads.len() as u32, Ordering::Relaxed);
        crate::engine::diag::NUCLEOS_PRESOS.store(presos.min(threads.len()) as u32, Ordering::Relaxed);
        Self { shared, threads }
    }

    /// O que disse o último trabalho que deu erro.
    pub fn erro(&self) -> String {
        self.shared.erro.lock().map(|m| m.clone()).unwrap_or_default()
    }

    /// Núcleos extras em uso.
    pub fn workers(&self) -> usize {
        self.threads.len()
    }

    /// Roda `f(ctx, 0..n)`, cada índice uma vez, dividido entre a thread que chama e os núcleos
    /// extras; volta quando todos terminaram. `false` se algum trabalho deu erro (pânico).
    pub fn run<C: Sync>(&self, n: usize, ctx: &C, f: fn(&C, usize)) -> bool {
        if n == 0 {
            return true;
        }
        // mais de 65535 trabalhos não cabem no `slot` (o motor usa no máximo uns 10 por bloco)
        if self.threads.is_empty() || n == 1 || n > 0xffff {
            for i in 0..n {
                f(ctx, i);
            }
            crate::engine::diag::JOBS_AUDIO.fetch_add(n as u64, Ordering::Relaxed);
            return true;
        }
        let sh = &*self.shared;
        sh.ctx.store(ctx as *const C as *mut (), Ordering::Relaxed);
        sh.func.store(f as usize, Ordering::Relaxed);
        sh.call.store(call_as::<C> as Call as usize, Ordering::Relaxed);
        sh.done.store(0, Ordering::Relaxed);
        sh.failed.store(false, Ordering::Relaxed);
        sh.csr.store(crate::ftz::atual(), Ordering::Relaxed);
        let gen = ((sh.slot.load(Ordering::Relaxed) >> 32) + 1) & 0xffff_ffff;
        sh.slot.store(gen << 32 | (n as u64) << 16, Ordering::Release);
        for (t, _) in &self.threads {
            t.unpark();
        }
        while let Some(i) = sh.claim(gen) {
            sh.exec(i, false);
        }
        // só falta o que outro núcleo já começou
        let mut spins = 0u32;
        while sh.done.load(Ordering::Acquire) < n {
            if spins < 4096 {
                std::hint::spin_loop();
                spins += 1;
            } else {
                std::thread::yield_now();
            }
        }
        !sh.failed.load(Ordering::Relaxed)
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Release);
        for (t, h) in &mut self.threads {
            t.unpark();
            if let Some(h) = h.take() {
                let _ = h.join();
            }
        }
    }
}

fn worker(sh: Arc<Shared>, mascara: Option<usize>) {
    audio_priority();
    if let Some(m) = mascara {
        prender(m);
    }
    let mut seen = sh.slot.load(Ordering::Acquire) >> 32;
    loop {
        if sh.stop.load(Ordering::Acquire) {
            break;
        }
        let gen = sh.slot.load(Ordering::Acquire) >> 32;
        if gen != seen {
            seen = gen;
            while let Some(i) = sh.claim(gen) {
                sh.exec(i, true);
            }
        }
        std::thread::park();
    }
}

/// Windows: a mesma classe de prioridade da thread de áudio (MMCSS "Pro Audio") e prioridade
/// crítica, para o Windows não tirar tempo destes núcleos quando outro programa pesa.
/// avrt.dll é aberta na hora (não precisa ligar a biblioteca no HISE).
#[cfg(windows)]
fn audio_priority() {
    type AvSet = unsafe extern "system" fn(*const u16, *mut u32) -> isize;
    extern "system" {
        fn LoadLibraryW(name: *const u16) -> isize;
        fn GetProcAddress(m: isize, name: *const u8) -> usize;
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(h: isize, p: i32) -> i32;
    }
    const AVRT: [u16; 9] = [b'a' as u16, b'v' as u16, b'r' as u16, b't' as u16, b'.' as u16, b'd' as u16, b'l' as u16, b'l' as u16, 0];
    const TASK: [u16; 10] = [b'P' as u16, b'r' as u16, b'o' as u16, b' ' as u16, b'A' as u16, b'u' as u16, b'd' as u16, b'i' as u16, b'o' as u16, 0];
    // SAFETY: funções do Windows com textos terminados em zero
    unsafe {
        let m = LoadLibraryW(AVRT.as_ptr());
        if m != 0 {
            let p = GetProcAddress(m, b"AvSetMmThreadCharacteristicsW\0".as_ptr());
            if p != 0 {
                let f: AvSet = std::mem::transmute::<usize, AvSet>(p);
                let mut idx = 0u32;
                f(TASK.as_ptr(), &mut idx);
            }
        }
        // THREAD_PRIORITY_TIME_CRITICAL
        SetThreadPriority(GetCurrentThread(), 15);
    }
}

#[cfg(not(windows))]
fn audio_priority() {}

/// Windows: a máscara de cada núcleo físico (os dois núcleos que o Windows mostra por núcleo
/// físico, ou um só sem Hyper-Threading), na ordem do processador. Vazio se não deu para saber.
#[cfg(all(windows, target_pointer_width = "64"))]
pub fn nucleos_fisicos() -> Vec<usize> {
    // SYSTEM_LOGICAL_PROCESSOR_INFORMATION (64 bits): máscara, tipo, e 16 bytes que variam
    #[repr(C)]
    struct Info {
        mascara: usize,
        tipo: u32,
        _resto: [u64; 2],
    }
    extern "system" {
        fn GetLogicalProcessorInformation(b: *mut Info, len: *mut u32) -> i32;
    }
    let tam = std::mem::size_of::<Info>();
    let mut len = 0u32;
    // SAFETY: a primeira chamada só pergunta o tamanho; a segunda escreve no máximo `len` bytes
    unsafe {
        GetLogicalProcessorInformation(std::ptr::null_mut(), &mut len);
        let n = len as usize / tam;
        if n == 0 {
            return Vec::new();
        }
        let mut v: Vec<Info> = Vec::with_capacity(n);
        if GetLogicalProcessorInformation(v.as_mut_ptr(), &mut len) == 0 {
            return Vec::new();
        }
        v.set_len((len as usize / tam).min(n));
        // RelationProcessorCore = 0
        v.iter().filter(|i| i.tipo == 0 && i.mascara != 0).map(|i| i.mascara).collect()
    }
}

#[cfg(not(all(windows, target_pointer_width = "64")))]
pub fn nucleos_fisicos() -> Vec<usize> {
    Vec::new()
}

#[cfg(windows)]
fn prender(mascara: usize) {
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadAffinityMask(h: isize, m: usize) -> usize;
    }
    // SAFETY: muda só a thread que chama
    unsafe {
        SetThreadAffinityMask(GetCurrentThread(), mascara);
    }
}

#[cfg(not(windows))]
fn prender(_mascara: usize) {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::UnsafeCell;

    struct Cells([UnsafeCell<u64>; 6]);
    // SAFETY: cada índice é usado por um trabalho só
    unsafe impl Sync for Cells {}

    #[test]
    fn fixos_pulam_o_primeiro_e_nao_repetem() {
        let quatro = [0b11, 0b1100, 0b11_0000, 0b1100_0000];
        assert_eq!(escolher_fixos(&quatro, 3), vec![Some(0b1100), Some(0b11_0000), Some(0b1100_0000)]);
        assert_eq!(escolher_fixos(&[0b11, 0b1100], 3), vec![Some(0b1100), None, None]);
        assert_eq!(escolher_fixos(&[], 2), vec![None, None]);
    }

    /// No Windows (o CI roda nele): cada núcleo físico tem o seu pedaço, sem repetir.
    #[cfg(windows)]
    #[test]
    fn nucleos_fisicos_do_windows() {
        let f = nucleos_fisicos();
        assert!(!f.is_empty());
        let mut visto = 0usize;
        for m in &f {
            assert_eq!(visto & m, 0, "{f:?}");
            visto |= m;
        }
        let logicos = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
        assert!(f.len() <= logicos, "{f:?}");
    }

    #[test]
    fn cada_trabalho_roda_uma_vez() {
        let p = Pool::new(3);
        let c = Cells([0, 0, 0, 0, 0, 0].map(UnsafeCell::new));
        for round in 0..2000u64 {
            let n = 2 + (round % 5) as usize;
            assert!(p.run(n, &c, |c, i| unsafe { *c.0[i].get() += 1 }));
        }
        let total: u64 = c.0.iter().map(|x| unsafe { *x.get() }).sum();
        assert_eq!(total, (0..2000u64).map(|r| 2 + r % 5).sum::<u64>());
    }

    /// O caso do defeito achado em 21/12/2026: blocos com poucos e com muitos trabalhos, um atrás do
    /// outro. Cada trabalho de cada bloco tem que rodar exatamente uma vez e antes de `run` voltar.
    #[test]
    fn bloco_pequeno_depois_grande_nao_repete_nem_atrasa() {
        use std::sync::atomic::AtomicU64;
        struct Contas([AtomicU64; 16]);
        let p = Pool::new(3);
        let c = Contas(std::array::from_fn(|_| AtomicU64::new(0)));
        for round in 0..30_000u64 {
            let n = if round % 2 == 0 { 2 } else { 16 };
            for x in &c.0 {
                x.store(0, Ordering::Relaxed);
            }
            assert!(p.run(n, &c, |c, i| {
                c.0[i].fetch_add(1, Ordering::Relaxed);
            }));
            for (i, x) in c.0.iter().enumerate() {
                let esperado = u64::from(i < n);
                assert_eq!(x.load(Ordering::Relaxed), esperado, "bloco {round}, trabalho {i} de {n}");
            }
        }
    }

    #[test]
    fn erro_num_trabalho_volta_false_e_segue() {
        let p = Pool::new(2);
        let c = Cells([0, 0, 0, 0, 0, 0].map(UnsafeCell::new));
        let ok = p.run(4, &c, |_, i| {
            if i == 2 {
                panic!("erro de teste num núcleo");
            }
        });
        assert!(!ok);
        assert!(p.run(4, &c, |c, i| unsafe { *c.0[i].get() += 1 }));
    }

    /// Os núcleos extras calculam com o mesmo FTZ/DAZ da thread que pediu o bloco: denormais
    /// viram zero em todos (antes só na thread de áudio) e o resultado não depende de quem pegou
    /// o trabalho.
    #[test]
    fn nucleos_extras_copiam_ftz_da_thread_do_audio() {
        use std::sync::atomic::AtomicU32;
        struct Vistos([AtomicU32; 32]);
        let p = Pool::new(3);
        let v = Vistos(std::array::from_fn(|_| AtomicU32::new(0)));
        let marca = |v: &Vistos, i: usize| {
            // espera um pouco, para os outros núcleos pegarem trabalhos também
            let t = std::time::Instant::now();
            while t.elapsed().as_micros() < 200 {
                std::hint::spin_loop();
            }
            v.0[i].store(crate::ftz::atual() | 1 << 31, Ordering::Relaxed);
        };
        {
            let _g = crate::ftz::Guard::on();
            let com = crate::ftz::atual();
            assert!(p.run(32, &v, marca));
            for x in &v.0 {
                assert_eq!(x.load(Ordering::Relaxed) & !(1 << 31), com & !0x3f, "um núcleo calculou sem o FTZ/DAZ");
            }
        }
        let sem = crate::ftz::atual();
        assert!(p.run(32, &v, marca));
        for x in &v.0 {
            assert_eq!(x.load(Ordering::Relaxed) & !(1 << 31), sem & !0x3f);
        }
    }
}
