//! Mede o volume de cada motor e quanto a PROTEÇÃO DE PICO trabalha, para acertar o VOLUME DA
//! SAIDA sem distorcer. Uso: kv-volume [dB da saída...]  (padrão: 0 6 9 12)
//!
//! Posição medida: a do painel com o fader da camada no máximo (1,4) e o MASTER onde ele nasce
//! (0,6945). Volume = RMS dos 400 ms mais fortes com a curva K do ITU-R BS.1770 (o ouvido escuta
//! menos o grave), em LUFS. "prot" = quanto a proteção abaixa, no volume, em dB.
use kv_nord::engine::*;

fn idx(n: &str) -> usize {
    (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == n).unwrap_or(false)).unwrap_or_else(|| panic!("{n}"))
}

/// Curva K a 48 kHz (BS.1770): prateleira de agudos e corta-graves.
fn curva_k(x: &[f32]) -> Vec<f64> {
    let bi = |x: Vec<f64>, b: [f64; 3], a: [f64; 2]| -> Vec<f64> {
        let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
        x.into_iter()
            .map(|v| {
                let y = b[0] * v + b[1] * x1 + b[2] * x2 - a[0] * y1 - a[1] * y2;
                (x2, x1, y2, y1) = (x1, v, y1, y);
                y
            })
            .collect()
    };
    let v = bi(x.iter().map(|&s| s as f64).collect(), [1.53512485958697, -2.69169618940638, 1.19839281085285], [-1.69065929318241, 0.73248077421585]);
    bi(v, [1.0, -2.0, 1.0], [-1.99004745483398, 0.99007225036621])
}

/// (pico dBFS, volume LUFS) dos 400 ms mais fortes.
fn medir(params: &[(&str, f32)], teclas: &[u8], vel: u8) -> (f32, f32) {
    let mut e = KvEngine::new(48_000.0);
    for (n, v) in params {
        e.set_param(idx(n), *v);
    }
    let (mut l, mut r) = (vec![0f32; 480], vec![0f32; 480]);
    for _ in 0..100 {
        l.fill(0.0);
        r.fill(0.0);
        e.render_add(&mut l, &mut r);
    }
    for &k in teclas {
        e.note_on(k, vel);
    }
    let (mut a, mut b) = (vec![], vec![]);
    for _ in 0..200 {
        l.fill(0.0);
        r.fill(0.0);
        e.render_add(&mut l, &mut r);
        a.extend_from_slice(&l);
        b.extend_from_slice(&r);
    }
    let pico = a.iter().chain(&b).fold(1e-9f32, |m, x| m.max(x.abs()));
    let (ka, kb) = (curva_k(&a), curva_k(&b));
    let pot: Vec<f64> = ka.chunks(480).zip(kb.chunks(480)).map(|(x, y)| x.iter().chain(y).map(|s| s * s).sum::<f64>() / 480.0).collect();
    let maior = pot.windows(40).map(|w| w.iter().sum::<f64>() / 40.0).fold(1e-18, f64::max);
    (20.0 * pico.log10(), (10.0 * maior.log10() - 0.691) as f32)
}

fn main() {
    let mut saidas: Vec<f32> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    if saidas.is_empty() {
        saidas = vec![0.0, 6.0, 9.0, 12.0];
    }
    let pianos = [(1, "Rhodes"), (2, "Suitcase"), (3, "Wurlitzer"), (4, "Clavinet"), (5, "CP-70"), (6, "CP-80"), (7, "Pianet T"), (8, "Piano de cauda"), (9, "Piano de armário"), (10, "RMI Electra-Piano"), (11, "Yamaha CP-30"), (12, "Roland EP-30")];
    let synths = ["ANALOG", "WAVETABLE", "FM 2 OP", "FM-X", "PHASE DIST", "ADITIVO", "GRANULAR", "FISICO", "FM 4 OP", "RING/AM", "DCO", "PPG", "VETOR", "LA", "iPD", "ENSEMBLE", "FORMANTES", "BANCO FILTROS", "ACOPLADOS", "RUIDO", "RESSINTESE", "VCO SUB", "VPM"];
    let orgaos = ["B3", "VOX", "FARFISA", "TUBOS 1", "TUBOS 2"];
    let mut casos: Vec<(String, [f32; 3], &str, f32, &str)> = vec![];
    casos.extend(pianos.iter().map(|(m, n)| (n.to_string(), [1.0, 0.0, 0.0], "PianoModel", *m as f32, "PianoLayerAGain")));
    casos.extend(synths.iter().enumerate().map(|(m, n)| (n.to_string(), [0.0, 1.0, 0.0], "OscMode", m as f32, "SynthLayerAGain")));
    casos.extend(orgaos.iter().enumerate().map(|(m, n)| (n.to_string(), [0.0, 0.0, 1.0], "OrganModel", m as f32, "OrganLayerAGain")));
    print!("{:14} | nota LUFS", "acorde v100");
    for s in &saidas {
        print!(" | +{s:<4} pico   LUFS  prot");
    }
    println!();
    // um motor por núcleo de cada vez; a ordem da tabela não muda
    let linha = |(nome, on, p, v, g): &(String, [f32; 3], &str, f32, &str)| -> String {
        let base = [("PianoOn", on[0]), ("SynthOn", on[1]), ("OrganOn", on[2]), (*p, *v), (*g, 1.4)];
        let com = |mg: f32, s: f32, t: &[u8]| {
            let mut x = base.to_vec();
            x.push(("MasterGain", mg));
            x.push(("OutputBoost", s));
            medir(&x, t, 100)
        };
        let mut o = format!("{nome:14} | {:9.1}", com(0.6945, 0.0, &[60]).1);
        // bem baixo a proteção não age: dali sai o volume que teria sem ela
        let livre = com(0.06945, 0.0, &[48, 60, 64, 67]).1 + 20.0;
        for s in &saidas {
            let (pk, lu) = com(0.6945, *s, &[48, 60, 64, 67]);
            o += &format!(" |     {pk:6.1} {lu:6.1} {:5.1}", (livre + s - lu).max(0.0));
        }
        o
    };
    let n = std::thread::available_parallelism().map_or(1, |n| n.get());
    for grupo in casos.chunks(n) {
        let linhas: Vec<String> = std::thread::scope(|sc| {
            let hs: Vec<_> = grupo.iter().map(|c| sc.spawn(|| linha(c))).collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        println!("{}", linhas.join("\n"));
    }
}
