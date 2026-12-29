use super::*;

const SR: f32 = 48_000.0;

fn noise(n: usize, seed: u32) -> Vec<f32> {
    let mut s = seed;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s as f32 / u32::MAX as f32) * 2.0 - 1.0
        })
        .collect()
}

fn run(fx: &mut KvFx, l: &[f32], r: &[f32]) -> (Vec<f32>, Vec<f32>) {
    let (mut a, mut b) = (l.to_vec(), r.to_vec());
    for c in (0..a.len()).step_by(256) {
        let e = (c + 256).min(a.len());
        let (x, y) = (&mut a[c..e], &mut b[c..e]);
        fx.process_block(x, y, 120.0);
    }
    (a, b)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// ganho do vibrato Suitcase ao longo do tempo (entrada constante) nos dois lados
fn lamp_gains(rate: f32, secs: f32) -> (Vec<f32>, Vec<f32>) {
    let mut fx = KvFx::new(SR);
    fx.mod1 = Mod1::Lamp;
    fx.mod1_rate = rate;
    fx.mod1_amount = 1.0;
    let n = (SR * secs) as usize;
    let x = vec![0.5f32; n];
    let (a, b) = run(&mut fx, &x, &x);
    let skip = (SR * 1.0) as usize; // deixa as lâmpadas esquentarem
    (a[skip..].iter().map(|v| v / 0.5).collect(), b[skip..].iter().map(|v| v / 0.5).collect())
}
fn depth(g: &[f32]) -> f32 {
    let mx = g.iter().cloned().fold(f32::MIN, f32::max);
    let mn = g.iter().cloned().fold(f32::MAX, f32::min);
    (mx - mn) / mx
}

#[test]
fn lamp_vibrato_loses_depth_above_10_hz() {
    // fontes: fotocélulas são lentas; acima de ~10 Hz o efeito cai muito (uso típico 3–7 Hz)
    let d5 = depth(&lamp_gains(5.0, 3.0).0);
    let d15 = depth(&lamp_gains(15.0, 3.0).0);
    assert!(d5 > 0.5, "a 5 Hz o vibrato tem de ser fundo: {d5}");
    assert!(d15 < 0.5 * d5, "5 Hz {d5:.2} vs 15 Hz {d15:.2}");
}

#[test]
fn lamp_vibrato_sides_are_opposite() {
    // "olho de gato": quando um lado sobe o outro desce
    let (l, r) = lamp_gains(4.0, 3.0);
    let ml = l.iter().sum::<f32>() / l.len() as f32;
    let mr = r.iter().sum::<f32>() / r.len() as f32;
    let cov: f32 = l.iter().zip(&r).map(|(a, b)| (a - ml) * (b - mr)).sum::<f32>();
    assert!(cov < 0.0);
}

#[test]
fn lamp_vibrato_rises_faster_than_it_falls() {
    // lâmpada aquece/fotocélula clareia rápido; esfria/escurece devagar
    let (l, _) = lamp_gains(3.0, 3.0);
    let mx = l.iter().cloned().fold(f32::MIN, f32::max);
    let mn = l.iter().cloned().fold(f32::MAX, f32::min);
    let lo = mn + 0.2 * (mx - mn);
    let hi = mn + 0.8 * (mx - mn);
    // mede um ciclo: tempo subindo de lo a hi e descendo de hi a lo
    let (mut up, mut down) = (0usize, 0usize);
    for w in l.windows(2).take((SR / 3.0) as usize * 2) {
        if w[1] > w[0] && w[0] > lo && w[0] < hi { up += 1; }
        if w[1] < w[0] && w[0] > lo && w[0] < hi { down += 1; }
    }
    assert!(up < down, "subida {up} amostras, descida {down}");
}

#[test]
fn all_off_is_bit_exact() {
    let mut fx = KvFx::new(SR);
    let x = noise(10_000, 3);
    let (a, b) = run(&mut fx, &x, &x);
    assert_eq!(a, x);
    assert_eq!(b, x);
}

#[test]
fn every_effect_is_finite_and_sane() {
    let x: Vec<f32> = noise(48_000, 7).iter().map(|v| v * 0.3).collect();
    let in_rms = rms(&x);
    let mods1 = [Mod1::Tremolo, Mod1::AutoPan, Mod1::RingMod, Mod1::Wah, Mod1::AutoWah, Mod1::Lamp];
    let mods2 = [Mod2::Chorus, Mod2::Flanger, Mod2::Phaser, Mod2::Vibe, Mod2::Detune, Mod2::Ensemble];
    let amps = [Amp::Small, Amp::Jc, Amp::Twin, Amp::Rotary, Amp::LowPass, Amp::HighPass];
    let revs = [Reverb::Booth, Reverb::Room, Reverb::Stage, Reverb::Spring, Reverb::Hall, Reverb::Cathedral];
    for amt in [0.0, 0.5, 1.0] {
        for k in 0..6 {
            let mut fx = KvFx::new(SR);
            fx.mod1 = mods1[k];
            fx.mod1_amount = amt;
            fx.mod2 = mods2[k];
            fx.mod2_amount = amt;
            fx.amp = amps[k];
            fx.drive = amt;
            fx.bass = 6.0 * amt;
            fx.treble = -6.0 * amt;
            fx.amp_changed();
            fx.comp_on = true;
            fx.comp_amount = amt;
            fx.delay_on = true;
            fx.delay_fb = amt * 0.98;
            fx.reverb = revs[k];
            fx.reverb_mix = amt;
            fx.color = [Color::Normal, Color::Bright, Color::Dark, Color::Chorale][k % 4];
            fx.reverb_changed();
            let (a, b) = run(&mut fx, &x, &x);
            assert!(a.iter().chain(&b).all(|v| v.is_finite()), "{k} {amt}");
            let o = rms(&a).max(rms(&b));
            assert!(o < in_rms * 8.0 && o > in_rms * 0.02, "{k} {amt}: {o} vs {in_rms}");
        }
    }
}

#[test]
fn delay_time_is_right() {
    let mut fx = KvFx::new(SR);
    fx.delay_on = true;
    fx.delay_ms = 250.0;
    fx.echo.time = 250.0;
    fx.delay_fb = 0.0;
    fx.delay_mix = 0.5;
    let mut x = vec![0.0; 24_000];
    x[0] = 1.0;
    let (a, _) = run(&mut fx, &x, &x);
    let (pos, _) = a[100..].iter().enumerate().fold((0, 0f32), |m, (i, v)| if v.abs() > m.1 { (i, v.abs()) } else { m });
    assert!(((pos + 100) as i64 - 12_000).abs() <= 2, "{}", pos + 100);
}

#[test]
fn reverb_decays_like_its_rt60() {
    for (t, rt) in [(Reverb::Room, 0.95f32), (Reverb::Hall, 2.6)] {
        let mut fx = KvFx::new(SR);
        fx.reverb = t;
        fx.reverb_mix = 1.0;
        fx.rev_smooth = 1.0;
        fx.reverb_changed();
        let n = (SR * (rt * 1.5 + 0.5)) as usize;
        let mut x = vec![0.0; n];
        x[..2400].copy_from_slice(&noise(2400, 9));
        let (a, _) = run(&mut fx, &x, &x);
        // nível entre 0,3 s e 0,3 s + RT/3: deve cair ~20 dB
        let w = (0.05 * SR) as usize;
        let s0 = (0.3 * SR) as usize;
        let s1 = s0 + (rt / 3.0 * SR) as usize;
        let d = 20.0 * (rms(&a[s1..s1 + w]) / rms(&a[s0..s0 + w])).log10();
        assert!(d < -14.0 && d > -28.0, "{t:?}: {d} dB");
    }
}

#[test]
fn convolution_matches_direct() {
    // IR curto e estéreo: compara com a convolução direta
    let ir_l: Vec<f32> = (0..1500).map(|i| ((i as f32) * 0.37).sin() * (-(i as f32) / 300.0).exp()).collect();
    let ir_r: Vec<f32> = (0..1500).map(|i| ((i as f32) * 0.21).cos() * (-(i as f32) / 250.0).exp()).collect();
    let mut k = IrKernel::build(1, &[ir_l.clone(), ir_r.clone()], SR);
    let energy = (ir_l.iter().map(|v| v * v).sum::<f32>() + ir_r.iter().map(|v| v * v).sum::<f32>()) * 0.5;
    let norm = 0.5 / energy.sqrt();
    let x = noise(4000, 5);
    let mut got = [vec![], vec![]];
    for &v in &x {
        let o = k.run(v);
        got[0].push(o[0]);
        got[1].push(o[1]);
    }
    for (c, ir) in [&ir_l, &ir_r].into_iter().enumerate() {
        for n in [600usize, 1700, 3000] {
            let mut want = 0.0f32;
            for (j, h) in ir.iter().enumerate() {
                if n >= j {
                    want += x[n - j] * h * norm;
                }
            }
            let g = got[c][n + IrKernel::LATENCY];
            assert!((g - want).abs() < 1e-3 * want.abs().max(1.0), "c{c} n{n}: {g} vs {want}");
        }
    }
}

#[test]
fn ir_loads_from_file_in_background() {
    let dir = std::env::temp_dir().join("kv_ir_test");
    let _ = std::fs::create_dir_all(&dir);
    let p = dir.join("sala.wav");
    let ir: Vec<f32> = noise(22_050, 11).iter().enumerate().map(|(i, v)| v * (-(i as f32) / 4000.0).exp()).collect();
    crate::wav::write_pcm(&p, 44_100, 24, &[&ir, &ir], None).unwrap();
    *IR_LIST.lock().unwrap() = scan_irs(&[dir.clone()]);
    let idx = IR_LIST.lock().unwrap().iter().position(|q| *q == p).unwrap() + 1;
    let mut fx = KvFx::new(SR);
    fx.reverb = Reverb::Hall;
    fx.reverb_mix = 0.5;
    fx.reverb_changed();
    fx.set_ir(idx);
    let mut l = vec![0f32; 256];
    let mut r = vec![0f32; 256];
    for _ in 0..400 {
        fx.process_block(&mut l, &mut r, 120.0);
        if fx.ir_loaded().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let (i, s) = fx.ir_loaded().expect("IR carregado");
    assert_eq!(i, idx);
    assert!((s - 0.5).abs() < 0.1, "{s}");
    let x = noise(24_000, 2);
    let (a, b) = run(&mut fx, &x, &x);
    assert!(a.iter().chain(&b).all(|v| v.is_finite()));
}

#[test]
fn detune_shifts_the_pitch() {
    let mut fx = KvFx::new(SR);
    fx.mod2 = Mod2::Detune;
    fx.mod2_amount = 1.0;
    let x: Vec<f32> = (0..96_000).map(|i| (TAU * 440.0 * i as f32 / SR).sin() * 0.5).collect();
    let (l, _) = run(&mut fx, &x, &x);
    let seg = &l[9600..];
    let mag = |f: f32| {
        let (mut a, mut b) = (0f32, 0f32);
        for (i, v) in seg.iter().enumerate() {
            let p = TAU * f * i as f32 / SR;
            a += v * p.sin();
            b += v * p.cos();
        }
        (a * a + b * b).sqrt()
    };
    let up = 440.0 * 2f32.powf(25.0 / 1200.0);
    assert!(mag(up) > mag(up + 15.0) * 4.0, "{} {}", mag(up), mag(up + 15.0));
}
