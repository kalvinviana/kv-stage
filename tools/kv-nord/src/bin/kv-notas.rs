//! Notas secas do Clavinet e do órgão, para comparar com gravações (`motor_x_gravacao.py`).
//! Uso: kv-notas <pasta> clav <captador 0..3> <nota,nota..> <força,força..>
//!      kv-notas <pasta> <b3|vox|farfisa> <9 registros, ex.: 008000000> <nota,nota..>
//! Cada nota sai em <pasta>/<nome>_<nota>_<força>.f32: mono, 48 kHz, 2 s tocada e 0,5 s solta.
use kv_nord::clav::KvClav;
use kv_nord::organ::{KvOrgan, OrganModel, Scanner};

const SR: usize = 48_000;

fn lista(s: &str) -> Vec<u8> {
    s.split(',').filter_map(|x| x.parse().ok()).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 5 {
        eprintln!("uso: kv-notas <pasta> clav <captador> <notas> <forças> | <b3|vox|farfisa> <registros> <notas>");
        std::process::exit(2);
    }
    let real: f32 = std::env::var("KV_REALISMO").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0);
    std::fs::create_dir_all(&a[1]).expect("pasta de saída");
    // KV_CURTO: só o começo de cada nota, para ajustes repetidos
    let (solta, total) = if std::env::var("KV_CURTO").is_ok() { (SR / 8, SR / 6) } else { (2 * SR, 5 * SR / 2) };
    let grava = |nome: String, x: &[f32]| {
        let b: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect();
        std::fs::write(std::path::Path::new(&a[1]).join(nome), b).expect("gravar a nota");
    };
    let forcas = if a.len() > 5 { lista(&a[5]) } else { vec![100] };
    for n in lista(&a[4]) {
        if a[2] == "clav" {
            for &f in &forcas {
                let mut c = KvClav::new(SR as f32);
                c.realismo = real;
                c.pickup = a[3].parse().unwrap_or(2);
                let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
                c.note_on(n, f);
                c.render_add(&mut l[..solta], &mut r[..solta]);
                c.note_off(n);
                c.render_add(&mut l[solta..], &mut r[solta..]);
                grava(format!("clav_{n}_{f}.f32"), &l);
            }
            continue;
        }
        let mut o = KvOrgan::new(SR as f32);
        o.set_model(match a[2].as_str() {
            "vox" => OrganModel::Vox,
            "farfisa" => OrganModel::Farfisa,
            _ => OrganModel::B3,
        });
        o.set_realismo(real);
        o.rotary = false;
        o.scanner = Scanner::Off;
        o.drive = 0.0;
        for (d, c) in o.drawbars.iter_mut().zip(a[3].chars()) {
            *d = c.to_digit(10).unwrap_or(0) as f32;
        }
        o.note_on(n);
        let mut x = vec![0f32; total];
        for (i, v) in x.iter_mut().enumerate() {
            if i == solta {
                o.note_off(n);
            }
            *v = o.render_frame()[0];
        }
        grava(format!("{}_{n}_{}.f32", a[2], a[3]), &x);
    }
}
