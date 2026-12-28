//! Histórias sorteadas para achar erros de passagem: parâmetros, efeitos e motores que mudam com notas
//! soando. Usadas pelo `kv-golden trocas` e pelo teste `simd_trocas`; não entram no som.
//!
//! O número do caso é a semente: a mesma história sempre. Uma história é certa quando o som sai
//! igual, bit a bit, com o SIMD desligado, em 4 e em 8, sem NaN e sem passar de 0 dBFS.
use crate::cenarios::{idx, tocar, Evento};
use crate::engine::{param_info, KvEngine, NUM_PARAMS};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug)]
pub enum Passo {
    Ev(Evento),
    /// renderiza tantas amostras
    Bloco(usize),
}

#[derive(Clone)]
pub struct Historia {
    pub taxa: f32,
    pub passos: Vec<Passo>,
}

struct Sorte(u32);
impl Sorte {
    fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }
    fn n(&mut self, n: usize) -> usize {
        (self.f() * n as f32) as usize
    }
}

/// A história do caso: 60 blocos, com um motor, um modo da SOBREAMOSTRAGEM e o REALISMO de partida
/// que rodam com o número (44 casos seguidos passam por todos os motores com e sem REALISMO).
pub fn historia(caso: u32) -> Historia {
    let mut s = Sorte(caso.wrapping_mul(0x9E37_79B9) | 1);
    let ix = |n: &str| idx(n).unwrap_or_else(|| panic!("{n}"));
    let infos: Vec<_> = (0..NUM_PARAMS).filter_map(|i| param_info(i).map(|p| (i, p))).filter(|(_, p)| !p.0.contains("Reserved")).collect();
    let synth: Vec<_> = infos.iter().filter(|(_, p)| !p.0.contains("Piano") && !p.0.contains("Organ")).collect();
    // (liga, tipo) que mais dividem estado entre um tipo e outro
    let tipos: Vec<(usize, usize, f32)> = ["SynthMod1", "SynthMod2", "SynthAmp", "SynthReverb", "MasterMod2", "MasterReverb"]
        .iter()
        .map(|n| (ix(&format!("{n}On")), ix(&format!("{n}Type"))))
        .map(|(l, t)| (l, t, param_info(t).unwrap().2))
        .collect();
    let mut v = Vec::new();
    let par = |v: &mut Vec<Passo>, i: usize, x: f32| v.push(Passo::Ev(Evento::Param(i, x)));
    for (n, x) in [
        ("PianoOn", (caso % 7 == 6) as u8),
        ("OrganOn", (caso % 5 == 4) as u8),
        ("SynthOn", 1),
        ("OscMode", (caso % 22) as u8),
        ("OversampleMode", (caso / 22 % 3) as u8),
        ("Realism", (caso % 2) as u8),
    ] {
        par(&mut v, ix(n), x as f32);
    }
    for _ in 0..60 {
        for _ in 0..s.n(12) {
            let (i, p) = if s.f() < 0.75 { synth[s.n(synth.len())] } else { &infos[s.n(infos.len())] };
            let x = p.1 + (p.2 - p.1) * s.f();
            // seletor: valor inteiro na maioria das vezes
            let x = if p.2 - p.1 > 1.5 && s.f() < 0.8 { x.round() } else { x };
            // os IRs (PianoBodyIR, LeslieIR, ...ReverbIR, ...RigCabIR) abrem o arquivo em outra linha de
            // execução, e o som muda na hora em que ela termina: a mesma história daria dois sons. Ficam de
            // fora, como nos cenários, mas o sorteio passa por eles igual, e as outras histórias não mudam
            if !p.0.ends_with("IR") {
                par(&mut v, *i, x);
            }
        }
        // são quase 900 parâmetros: sem estes empurrões os tipos e os motores quase nunca trocariam
        if s.f() < 0.5 {
            let (l, t, max) = tipos[s.n(tipos.len())];
            par(&mut v, l, 1.0);
            par(&mut v, t, (s.f() * (max + 1.0)).floor());
        }
        if s.f() < 0.1 {
            par(&mut v, ix("OscMode"), s.n(22) as f32);
        }
        if s.f() < 0.1 {
            par(&mut v, ix("Realism"), [0.0, 0.5, 1.0][s.n(3)]);
        }
        if s.f() < 0.2 {
            par(&mut v, ix("SynthOn"), 1.0);
        }
        for _ in 0..s.n(5) {
            let k = 28 + s.n(76) as u8;
            v.push(Passo::Ev(if s.f() < 0.6 { Evento::On(k, 1 + s.n(127) as u8) } else { Evento::Off(k) }));
        }
        if s.f() < 0.2 {
            v.push(Passo::Ev(Evento::Bend(s.f() * 2.0 - 1.0)));
        }
        if s.f() < 0.1 {
            v.push(Passo::Ev(Evento::Cc(64, if s.f() < 0.5 { 127 } else { 0 })));
        }
        v.push(Passo::Bloco([64, 128, 256, 37, 1, 480, 1024][s.n(7)]));
    }
    Historia { taxa: [48_000.0, 48_000.0, 44_100.0, 96_000.0][(caso / 3 % 4) as usize], passos: v }
}

impl Historia {
    /// O som (estéreo intercalado) com `simd` vozes por vez.
    pub fn som(&self, simd: u8) -> Vec<f32> {
        let mut e = Box::new(KvEngine::new(self.taxa));
        e.set_simd(simd);
        let mut som = Vec::new();
        for p in &self.passos {
            match *p {
                Passo::Ev(ev) => tocar(&mut e, ev),
                Passo::Bloco(n) => {
                    let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
                    e.render_add(&mut l, &mut r);
                    som.extend(l.iter().zip(&r).flat_map(|(a, b)| [*a, *b]));
                }
            }
        }
        som
    }

    /// O que há de errado (se houver) e se a história soou.
    pub fn problema(&self) -> (Option<String>, bool) {
        let a = self.som(0);
        let soou = a.iter().any(|x| x.abs() > 1e-3);
        let onde = |k: usize| format!("em {:.3} s", (k / 2) as f32 / self.taxa);
        if let Some(k) = a.iter().position(|x| !x.is_finite()) {
            return (Some(format!("som inválido (NaN ou infinito) {}", onde(k))), soou);
        }
        if let Some(k) = a.iter().position(|x| x.abs() > 1.0) {
            return (Some(format!("passa de 0 dBFS ({:.3}) {}", a[k], onde(k))), soou);
        }
        for simd in [4, 8] {
            let b = self.som(simd);
            if let Some(k) = a.iter().zip(&b).position(|(x, y)| x.to_bits() != y.to_bits()) {
                let pior = a.iter().zip(&b).fold(0f32, |m, (x, y)| m.max((x - y).abs()));
                return (Some(format!("com {simd} vozes por vez o som muda {} (maior diferença {:.0} dBFS)", onde(k), 20.0 * pior.log10())), soou);
            }
        }
        (None, soou)
    }

    /// Tira passos enquanto o problema continuar, até `limite` de tempo: sobra o que o causa.
    pub fn reduzir(&self, limite: Duration) -> Historia {
        self.reduzir_por(limite, |h| h.problema().0.is_some())
    }

    /// O mesmo, com outra pergunta: `falha` diz se a história ainda tem o problema.
    pub fn reduzir_por(&self, limite: Duration, falha: impl Fn(&Historia) -> bool) -> Historia {
        let t0 = Instant::now();
        let mut h = self.clone();
        let mut k = h.passos.len() / 2;
        while k > 0 {
            let mut i = 0;
            while i < h.passos.len() {
                if t0.elapsed() > limite {
                    return h;
                }
                let mut c = h.clone();
                c.passos.drain(i..(i + k).min(c.passos.len()));
                if falha(&c) {
                    h = c;
                } else {
                    i += k;
                }
            }
            k /= 2;
        }
        h
    }

    pub fn texto(&self) -> String {
        let p: Vec<String> = self
            .passos
            .iter()
            .map(|p| match p {
                Passo::Bloco(n) => format!("[{n} amostras]"),
                Passo::Ev(Evento::Param(i, x)) => format!("{}={x}", param_info(*i).map(|p| p.0).unwrap_or_default()),
                Passo::Ev(Evento::On(k, f)) => format!("nota {k} (força {f})"),
                Passo::Ev(Evento::Off(k)) => format!("solta {k}"),
                Passo::Ev(Evento::Cc(n, x)) => format!("CC{n}={x}"),
                Passo::Ev(Evento::Bend(x)) => format!("bend {x:.2}"),
                Passo::Ev(Evento::Canal(c)) => format!("canal {c}"),
            })
            .collect();
        format!("{} kHz, {}", self.taxa / 1000.0, p.join(", "))
    }
}

/// SUJEIRA: um programa aberto depois de outro tem de soar como aberto sozinho. O mesmo motor passa por
/// uma história sorteada, solta tudo, volta todos os parâmetros ao padrão, abre o cenário e espera
/// calar; aí toca uma frase de cinco notas, uma por vez (num acorde, as oitavas somam ou se cancelam
/// conforme a fase em que cada oscilador começa, e isso muda mesmo num sintetizador de verdade).
pub struct Sujeira {
    /// volume (dBFS) no fim da espera, com tudo solto: nota presa se não calou
    pub resto: f64,
    pub som: Vec<f32>,
    /// valor de cada parâmetro no fim
    pub valores: Vec<u32>,
}

/// A frase no cenário, depois da história (ou num motor novo).
/// `aquece` > 0 toca antes algumas notas soltas no próprio cenário (cada número, outras), para mudar a fase
/// dos osciladores e dos LFOs, que não recomeça a cada nota.
pub fn sujeira(params: &[(String, f32)], h: Option<&Historia>, aquece: u32) -> Sujeira {
    const SR: usize = 48_000;
    let bloco = |e: &mut KvEngine, m: usize, som: &mut Vec<f32>| {
        let (mut l, mut r) = ([0f32; 256], [0f32; 256]);
        e.render_add(&mut l[..m], &mut r[..m]);
        som.extend(l[..m].iter().zip(&r[..m]).flat_map(|(a, b)| [*a, *b]));
    };
    let mut e = Box::new(KvEngine::new(SR as f32));
    if let Some(h) = h {
        let mut lixo = Vec::new();
        for p in &h.passos {
            match *p {
                Passo::Ev(ev) => tocar(&mut e, ev),
                Passo::Bloco(mut n) => {
                    while n > 0 {
                        let m = n.min(256);
                        bloco(&mut e, m, &mut lixo);
                        n -= m;
                    }
                }
            }
        }
        for k in 0..128 {
            e.note_off(k);
        }
        tocar(&mut e, Evento::Cc(64, 0));
        tocar(&mut e, Evento::Bend(0.0));
        for i in 0..NUM_PARAMS {
            if let Some(p) = param_info(i) {
                e.set_param(i, p.3);
            }
        }
    }
    crate::cenarios::preparar(&e, params);
    let mut s = Vec::new();
    if aquece > 0 {
        let mut z = Sorte(aquece.wrapping_mul(0x51ED_270B) | 1);
        for _ in 0..4 + z.n(12) {
            let k = 28 + z.n(76) as u8;
            e.note_on(k, 90);
            for _ in 0..1 + z.n(12) {
                bloco(&mut e, 256, &mut s);
            }
            e.note_off(k);
        }
    }
    for _ in 0..SR * 6 / 256 {
        s.clear();
        bloco(&mut e, 256, &mut s);
    }
    let resto = 10.0 * (s.iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / s.len() as f64).max(1e-20).log10();
    let ev: Vec<(usize, Evento)> = [45u8, 60, 52, 67, 74].iter().enumerate().flat_map(|(i, &k)| [(SR * 6 / 10 * i, Evento::On(k, 90)), (SR * 6 / 10 * i + SR / 2, Evento::Off(k))]).collect();
    let (mut j, mut som) = (0, Vec::with_capacity(SR * 6 + 512));
    while som.len() < SR * 6 {
        while j < ev.len() && ev[j].0 <= som.len() / 2 {
            tocar(&mut e, ev[j].1);
            j += 1;
        }
        bloco(&mut e, 256, &mut som);
    }
    Sujeira { resto, som, valores: (0..NUM_PARAMS).map(|i| e.shared.get(i).to_bits()).collect() }
}

/// Parâmetros mudados por outra linha de execução (a tela) enquanto o som toca: sem NaN, sem passar de
/// 0 dBFS e sem erro do motor.
pub fn duas_linhas(caso: u32) -> Option<String> {
    let mut e = Box::new(KvEngine::new(48_000.0));
    let (sh, fim) = (e.shared.clone(), std::sync::atomic::AtomicBool::new(false));
    std::thread::scope(|s| {
        s.spawn(|| {
            let mut z = Sorte(caso.wrapping_mul(0x9E37_79B9) | 1);
            while !fim.load(std::sync::atomic::Ordering::Relaxed) {
                for _ in 0..8 {
                    let i = z.n(NUM_PARAMS);
                    if let Some((_, a, b, _)) = param_info(i) {
                        sh.set(i, a + (b - a) * z.f());
                    }
                }
                std::thread::sleep(Duration::from_micros(200));
            }
        });
        let mut z = Sorte(caso.wrapping_mul(0x51ED_270B) | 1);
        let mut erro = None;
        for b in 0..375 {
            let k = 28 + z.n(76) as u8;
            if z.f() < 0.4 { e.note_on(k, 1 + z.n(127) as u8) } else { e.note_off(k) }
            let (mut l, mut r) = ([0f32; 256], [0f32; 256]);
            e.render_add(&mut l, &mut r);
            if let Some(x) = l.iter().chain(&r).find(|x| !(x.abs() <= 1.0)) {
                erro = Some(format!("amostra {x} no bloco {b}"));
                break;
            }
        }
        fim.store(true, std::sync::atomic::Ordering::Relaxed);
        erro
    })
}
