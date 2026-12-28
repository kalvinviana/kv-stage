//! As vozes juntas em SIMD guardam muitos números na pilha. A thread de áudio do Windows tem uma
//! pilha de 1 MB que é do programa, então o bloco tem de caber com folga: aqui, em 256 KB.
use kv_nord::engine::*;

fn idx(name: &str) -> usize {
    (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false)).unwrap_or_else(|| panic!("{name}"))
}

#[test]
fn render_cabe_numa_pilha_pequena() {
    // sem núcleos extras: tudo roda na thread da pilha pequena
    std::env::set_var("KV_NUCLEOS", "1");
    for modo in 0..22 {
        let mut e = Box::new(KvEngine::new(48_000.0));
        for (n, v) in [("PianoOn", 0.0), ("SynthOn", 1.0), ("OversampleMode", 2.0), ("Unison", 3.0), ("OscMode", modo as f32)] {
            e.set_param(idx(n), v);
        }
        for f in ["Mod1On", "Mod2On", "AmpOn", "CompOn", "DelayOn", "ReverbOn", "RigOn"] {
            e.set_param(idx(&format!("Synth{f}")), 1.0);
        }
        e.set_param(idx("VocOn"), 1.0);
        let t = std::thread::Builder::new().stack_size(256 * 1024).spawn(move || {
            let (mut l, mut r) = (vec![0f32; 512], vec![0f32; 512]);
            e.render_add(&mut l, &mut r);
            for n in 0..12 {
                e.note_on(40 + 3 * n, 100);
            }
            for _ in 0..20 {
                e.render_add(&mut l, &mut r);
            }
            l.iter().chain(&r).any(|x| x.abs() > 1e-4)
        });
        assert!(t.unwrap().join().unwrap(), "motor {modo} mudo");
    }
}
