//! Mede os filtros de época: precisão contra o circuito resolvido até convergir (40 passadas)
//! e CPU (% de um núcleo a 48 kHz) do filtro sozinho e do synth com 8 vozes.
//! Uso: cargo run --release --bin kv-filtros
use kv_nord::synth::{Filter, KvSynth};
use kv_nord::vafilter::{self as vf, Model};
use std::f32::consts::PI;
use std::time::Instant;

const SR: f32 = 48_000.0;

/// serra rica com o corte varrendo 200 Hz..6 kHz e ressonância alta (o pior caso do solver)
fn render(m: &Model, passes: u32, os2: bool, n: usize) -> Vec<f32> {
    let mut st = [0f32; 8];
    let mut xp = 0f32;
    let mut ph = 0f32;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        ph = (ph + 110.0 / SR).fract();
        let x = (2.0 * ph - 1.0) * 0.8;
        let sweep = 0.5 - 0.5 * (2.0 * PI * 0.5 * i as f32 / SR).cos();
        let fc = 200.0 * 30f32.powf(sweep);
        let y = if os2 {
            let g = (PI * fc / (2.0 * SR)).tan();
            let a = vf::run(m, &mut st, 0.5 * (xp + x), g, 0.9, passes);
            let b = vf::run(m, &mut st, x, g, 0.9, passes);
            xp = x;
            0.5 * (a + b)
        } else {
            vf::run(m, &mut st, x, (PI * fc / SR).tan(), 0.9, passes)
        };
        out.push(y);
    }
    out
}

fn err_db(a: &[f32], r: &[f32]) -> f32 {
    let (mut e, mut p) = (0f64, 0f64);
    for (x, y) in a.iter().zip(r) {
        e += f64::from(x - y).powi(2);
        p += f64::from(*y).powi(2);
    }
    10.0 * (e / p.max(1e-30)).log10() as f32
}

fn cpu(m: &Model, passes: u32, os2: bool) -> f32 {
    let n = 480_000;
    let mut best = f32::MAX;
    for _ in 0..5 {
        let t = Instant::now();
        let y = render(m, passes, os2, n);
        std::hint::black_box(&y);
        best = best.min(t.elapsed().as_secs_f32() / (n as f32 / SR) * 100.0);
    }
    best
}

fn synth_cpu(f: Filter, hq: bool) -> f32 {
    let mut best = f32::MAX;
    for _ in 0..3 {
        let mut s = KvSynth::new(SR);
        s.filter = f;
        s.filter_hq = hq;
        s.cutoff = 1200.0;
        s.resonance = 0.7;
        s.filter_env = 0.5;
        for n in [48u8, 52, 55, 59, 60, 64, 67, 71] {
            s.note_on(n, 100);
        }
        let n = 96_000;
        let t = Instant::now();
        let mut acc = 0f32;
        for _ in 0..n {
            acc += s.render_frame()[0];
        }
        std::hint::black_box(acc);
        best = best.min(t.elapsed().as_secs_f32() / (n as f32 / SR) * 100.0);
    }
    best
}

fn main() {
    let models: [(&str, Model); 9] = [
        ("SEM", vf::SEM),
        ("IR3109", vf::IR3109),
        ("MS-20", vf::MS20),
        ("CS-80", vf::CS80),
        ("SSM", vf::SSM),
        ("CEM", vf::CEM),
        ("DIODO", vf::DIODE),
        ("ARP", vf::ARP),
        ("DIGITAL", vf::DIGITAL),
    ];
    println!("Precisão (erro contra 40 passadas, serra com corte varrendo e ressonância 0,9) e CPU de um canal");
    println!("{:<8} {:>9} {:>9} {:>9} | {:>8} {:>8} {:>8} {:>8}", "modelo", "1 pass.", "LEVE(2)", "3 pass.", "CPU 1p", "LEVE", "ALTA", "40 pass.");
    let n = 96_000;
    for (name, m) in models.iter() {
        let r = render(m, 40, false, n);
        let e1 = err_db(&render(m, 1, false, n), &r);
        let e2 = err_db(&render(m, 2, false, n), &r);
        let e3 = err_db(&render(m, 3, false, n), &r);
        println!(
            "{:<8} {:>7.1}dB {:>7.1}dB {:>7.1}dB | {:>7.3}% {:>7.3}% {:>7.3}% {:>7.3}%",
            name,
            e1,
            e2,
            e3,
            cpu(m, 1, false),
            cpu(m, 2, false),
            cpu(m, 3, true),
            cpu(m, 40, false)
        );
    }
    println!();
    println!("Synth com 8 vozes (serra, 2 canais por voz): CPU de um núcleo");
    for (name, f) in [("LP24 (atual)", Filter::Lp24), ("LADDER (atual)", Filter::Ladder), ("SSM", Filter::Ssm), ("IR3109", Filter::Ir3109), ("DIODO", Filter::Diode), ("MS-20", Filter::Ms20)] {
        println!("{:<15} LEVE {:>6.2}%   ALTA {:>6.2}%", name, synth_cpu(f, false), synth_cpu(f, true));
    }
}
