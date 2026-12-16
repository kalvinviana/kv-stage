//! Demonstração do órgão B3 modelado. Uso: kv-organ-demo <saida.wav>
use kv_nord::organ::{KvOrgan, Scanner};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let sr = 48_000usize;
    let mut o = KvOrgan::new(sr as f32);
    o.drive = 0.35;
    let total = 26 * sr;
    let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
    // (tempo, ação): 0 nota liga, 1 solta, 2 leslie rápido, 3 lento, 4 registro
    let mut ev: Vec<(f32, u8, u8)> = Vec::new();
    let chord = |ev: &mut Vec<(f32, u8, u8)>, t: f32, d: f32, ns: &[u8]| for n in ns { ev.push((t, 0, *n)); ev.push((t + d, 1, *n)); };
    // 1) 888000000 com Leslie lento, depois rápido
    ev.push((0.0, 4, 0));
    chord(&mut ev, 0.2, 2.6, &[48, 55, 60, 64, 67]);
    chord(&mut ev, 3.0, 2.6, &[50, 57, 62, 65, 69]);
    ev.push((4.3, 2, 0));
    chord(&mut ev, 5.8, 3.0, &[52, 55, 60, 64, 71]);
    ev.push((7.8, 3, 0));
    // 2) percussão 3ª rápida, 888000000, chorus C3: frase de jazz
    ev.push((9.2, 4, 1));
    let mel = [72u8, 75, 77, 79, 82, 79, 77, 75, 72, 70, 72];
    for (i, n) in mel.iter().enumerate() { let t = 9.4 + i as f32 * 0.22; ev.push((t, 0, *n)); ev.push((t + 0.18, 1, *n)); }
    chord(&mut ev, 12.0, 1.2, &[60, 63, 67, 70]);
    // 3) tudo aberto (888888888), drive, Leslie rápido: rock
    ev.push((13.6, 4, 2));
    ev.push((13.6, 2, 0));
    for (i, ns) in [[48u8, 55, 60], [46, 53, 58], [43, 50, 55], [45, 52, 57]].iter().enumerate() {
        chord(&mut ev, 13.8 + i as f32 * 1.0, 0.9, ns);
    }
    ev.push((17.5, 3, 0));
    // 4) balada: 838000000 sem percussão, vibrato V3, Leslie lento
    ev.push((18.6, 4, 3));
    chord(&mut ev, 18.8, 3.0, &[53, 57, 60, 64]);
    chord(&mut ev, 21.9, 3.5, &[55, 59, 62, 65]);
    ev.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    let mut k = 0;
    for i in 0..total {
        while k < ev.len() && (ev[k].0 * sr as f32) as usize <= i {
            let (_, t, n) = ev[k];
            match t {
                0 => o.note_on(n),
                1 => o.note_off(n),
                2 => o.rotary_fast = true,
                3 => o.rotary_fast = false,
                _ => match n {
                    0 => { o.drawbars = [8.0, 8.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]; o.percussion = false; o.scanner = Scanner::Off; }
                    1 => { o.percussion = true; o.perc_third = true; o.perc_fast = true; o.scanner = Scanner::C3; }
                    2 => { o.drawbars = [8.0; 9]; o.percussion = false; o.scanner = Scanner::Off; o.drive = 0.75; }
                    _ => { o.drawbars = [8.0, 3.0, 8.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]; o.scanner = Scanner::V3; o.drive = 0.2; }
                },
            }
            k += 1;
        }
        let [x, y] = o.render_frame();
        l[i] = x;
        r[i] = y;
    }
    let peak = l.iter().chain(&r).fold(0f32, |m, x| m.max(x.abs()));
    let g = 0.9 / peak.max(1e-9);
    for v in l.iter_mut().chain(r.iter_mut()) { *v *= g; }
    kv_nord::wav::write_pcm(std::path::Path::new(&a[1]), 48_000, 16, &[&l, &r], None).unwrap();
    println!("pico {peak:.3}");
}
