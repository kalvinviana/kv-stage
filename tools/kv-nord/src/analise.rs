//! Medidas de uma gravação do kv-golden (estéreo intercalado, 48 kHz), feitas a partir do que as
//! ferramentas conhecidas de análise medem: volume percebido (LUFS, ITU-R BS.1770) e pico verdadeiro,
//! estéreo e soma em mono, estalos, nível parado (DC) e corte. Também a página com o desenho do som e
//! o leitor de MIDI. Só ferramentas: nada disso entra no motor. Código escrito aqui (ver
//! docs/testes-audio.md, "De onde vieram as ideias").
use crate::cenarios::Evento;

const SR: f64 = 48_000.0;

fn db(p: f64) -> f64 {
    10.0 * p.max(1e-20).log10()
}

/// Curva K a 48 kHz (BS.1770): prateleira de agudos e corta-graves.
pub fn curva_k(x: impl Iterator<Item = f32>) -> Vec<f64> {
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
    let v = bi(x.map(|s| s as f64).collect(), [1.53512485958697, -2.69169618940638, 1.19839281085285], [-1.69065929318241, 0.73248077421585]);
    bi(v, [1.0, -2.0, 1.0], [-1.99004745483398, 0.99007225036621])
}

pub struct Analise {
    /// volume percebido da gravação toda, com as portas do BS.1770 (LUFS)
    pub lufs: f64,
    /// os 400 ms mais fortes (LUFS)
    pub lufs_max: f64,
    /// pico entre as amostras (dBTP): o que o conversor da placa toca
    pub pico_real: f64,
    /// -1 (lados invertidos) a 1 (mono)
    pub correlacao: f64,
    /// quanto o som abaixa somado em mono (dB): 0 = nada, 3 = lados independentes, muito = cancela
    pub perda_mono: f64,
    /// nível parado (dBFS): empurra o alto-falante sem fazer som
    pub dc: f64,
    /// amostras (quadros) em que há um salto isolado
    pub estalos: Vec<usize>,
    /// trechos com 4 ou mais amostras seguidas presas no teto
    pub cortes: usize,
}

pub fn analisar(x: &[f32]) -> Analise {
    let canal = |c: usize| x.iter().skip(c).step_by(2).copied();
    let n = x.len() / 2;
    // potência por passo de 100 ms, janelas de 400 ms
    let (ka, kb) = (curva_k(canal(0)), curva_k(canal(1)));
    let passo = 4800;
    let pot: Vec<f64> = ka.chunks_exact(passo).zip(kb.chunks_exact(passo)).map(|(a, b)| a.iter().chain(b).map(|s| s * s).sum::<f64>() / passo as f64).collect();
    let jan: Vec<f64> = pot.windows(4).map(|w| w.iter().sum::<f64>() / 4.0).collect();
    let l = |p: f64| db(p) - 0.691;
    let media = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
    let abre: Vec<f64> = jan.iter().copied().filter(|p| l(*p) > -70.0).collect();
    let porta = l(media(&abre)) - 10.0;
    let dentro: Vec<f64> = abre.iter().copied().filter(|p| l(*p) > porta).collect();
    let (mut ll, mut rr, mut lr, mut sl, mut sr) = (0f64, 0f64, 0f64, 0f64, 0f64);
    for q in x.chunks_exact(2) {
        let (a, b) = (q[0] as f64, q[1] as f64);
        ll += a * a;
        rr += b * b;
        lr += a * b;
        sl += a;
        sr += b;
    }
    let nf = n.max(1) as f64;
    let mut cortes = 0;
    for c in 0..2 {
        let mut seg = 0;
        let mut ant = 0f32;
        for v in canal(c) {
            seg = if v.abs() >= 0.99 && v == ant { seg + 1 } else { 0 };
            if seg == 3 {
                cortes += 1;
            }
            ant = v;
        }
    }
    Analise {
        lufs: if dentro.is_empty() { f64::NEG_INFINITY } else { l(media(&dentro)) },
        lufs_max: l(jan.iter().copied().fold(0.0, f64::max)).max(-120.0),
        pico_real: pico_real(x),
        correlacao: if ll * rr > 1e-16 { lr / (ll * rr).sqrt() } else { 1.0 },
        // potência média dos lados contra a da soma (L+R)/2
        perda_mono: if ll + rr > 1e-12 { (db((ll + rr) / 2.0) - db((ll + rr + 2.0 * lr) / 4.0)).max(0.0) } else { 0.0 },
        dc: 20.0 * ((sl.abs().max(sr.abs()) / nf).max(1e-10)).log10(),
        estalos: estalos(x),
        cortes,
    }
}

/// Pico entre as amostras: 4 vezes a taxa, com 24 pontos de seno cardinal janelado por fase.
fn pico_real(x: &[f32]) -> f64 {
    const M: usize = 12;
    let mut fir = [[0f64; 2 * M]; 3];
    for (f, linha) in fir.iter_mut().enumerate() {
        let frac = (f + 1) as f64 / 4.0;
        for (k, h) in linha.iter_mut().enumerate() {
            let t = k as f64 - (M as f64 - 1.0) - frac;
            let w = 0.5 + 0.5 * (std::f64::consts::PI * t / M as f64).cos();
            *h = (std::f64::consts::PI * t).sin() / (std::f64::consts::PI * t) * w;
        }
        let s: f64 = linha.iter().sum();
        linha.iter_mut().for_each(|h| *h /= s);
    }
    let mut p = x.iter().fold(0f64, |m, v| m.max(v.abs() as f64));
    let n = x.len() / 2;
    for c in 0..2 {
        for i in M..n.saturating_sub(M) {
            // só perto de um pico alto a conta entre as amostras pode passar dele
            if (x[2 * i + c].abs() as f64) < 0.5 * p {
                continue;
            }
            for h in &fir {
                let y: f64 = h.iter().enumerate().map(|(k, h)| h * x[2 * (i + k + 1 - M) + c] as f64).sum();
                p = p.max(y.abs());
            }
        }
    }
    20.0 * p.max(1e-10).log10()
}

/// Saltos isolados: a dobra da onda (segunda diferença) é 6 vezes maior que a maior dos 30 ms antes
/// e dos 30 ms depois. Uma dente de serra dobra a cada volta e um ruído o tempo todo, então não
/// contam; um ataque continua dobrando depois. A batida de tecla de alguns motores conta: por isso
/// a comparação entre duas versões só mostra os que apareceram.
fn estalos(x: &[f32]) -> Vec<usize> {
    let n = x.len() / 2;
    let mut v: Vec<usize> = Vec::new();
    let viz = 1440; // 30 ms
    let guarda = 96; // 2 ms: o próprio estalo, já passado pelos filtros
    for c in 0..2 {
        let d: Vec<f32> = (0..n).map(|i| if i < 2 { 0.0 } else { (x[2 * i + c] - 2.0 * x[2 * i - 2 + c] + x[2 * i - 4 + c]).abs() }).collect();
        // o maior de cada bloco de 48 amostras
        let b: Vec<f32> = d.chunks(48).map(|k| k.iter().fold(0f32, |m, v| m.max(*v))).collect();
        for (k, &m) in b.iter().enumerate() {
            if m < 0.004 || k * 48 < viz || (k + 1) * 48 + viz > n {
                continue;
            }
            let (g, j) = (guarda / 48, viz / 48);
            let fora = b[k - j..k - g].iter().chain(&b[k + g + 1..(k + j + 1).min(b.len())]).fold(0f32, |a, v| a.max(*v));
            if m > 6.0 * fora {
                let i = k * 48 + d[k * 48..((k + 1) * 48).min(n)].iter().position(|v| *v == m).unwrap_or(0);
                if !v.iter().any(|o| o.abs_diff(i) < 2 * guarda) {
                    v.push(i);
                }
            }
        }
    }
    v.sort_unstable();
    v
}

/// Estalos de `b` que não existem em `a` (a menos de 5 ms).
pub fn estalos_novos(a: &[usize], b: &[usize]) -> Vec<usize> {
    b.iter().copied().filter(|i| !a.iter().any(|j| j.abs_diff(*i) < 240)).collect()
}

/// O que há de errado nas medidas (sem comparar com nada).
pub fn avisos(a: &Analise) -> Vec<String> {
    let mut v = Vec::new();
    if a.dc > -50.0 {
        v.push(format!("nível parado de {:.0} dBFS", a.dc));
    }
    if a.cortes > 0 {
        v.push(format!("som cortado no teto em {} trechos", a.cortes));
    }
    if a.perda_mono > 6.0 {
        v.push(format!("em mono o som perde {:.1} dB", a.perda_mono));
    }
    v
}

/// WAV de 16 bits.
pub fn wav16(x: &[f32], sr: u32) -> Vec<u8> {
    let mut w = Vec::with_capacity(44 + x.len() * 2);
    w.extend(b"RIFF");
    w.extend((36 + x.len() as u32 * 2).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend([1, 0, 2, 0]);
    w.extend(sr.to_le_bytes());
    w.extend((sr * 4).to_le_bytes());
    w.extend([4, 0, 16, 0]);
    w.extend(b"data");
    w.extend((x.len() as u32 * 2).to_le_bytes());
    w.extend(x.iter().flat_map(|v| ((v.clamp(-1.0, 1.0) * 32767.0).round() as i16).to_le_bytes()));
    w
}

fn base64(b: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(b.len() * 4 / 3 + 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for k in 0..4 {
            s.push(if k <= c.len() { T[(n >> (18 - 6 * k)) as usize & 63] as char } else { '=' });
        }
    }
    s
}

const LARG: usize = 360;
const ALT: usize = 120;

/// Forma de onda: o menor e o maior de cada coluna.
fn onda_svg(x: &[f32]) -> String {
    let n = x.len() / 2;
    let mut d = String::new();
    for c in 0..LARG {
        let t = &x[2 * (c * n / LARG)..2 * ((c + 1) * n / LARG)];
        let (a, b) = t.iter().fold((0f32, 0f32), |(a, b), v| (a.min(*v), b.max(*v)));
        d += &format!("M{c} {:.1}V{:.1}", 40.0 - 39.0 * b.min(1.0), 40.4 - 39.0 * a.max(-1.0));
    }
    format!("<svg viewBox=\"0 0 {LARG} 80\" preserveAspectRatio=\"none\"><path d=\"{d}\"/></svg>")
}

/// Espectrograma (40 Hz a 20 kHz, escala de oitavas, -90 a 0 dB) como imagem BMP embutida.
fn espectro_img(x: &[f32]) -> String {
    let n = 4096;
    let q = x.len() / 2;
    let mono: Vec<f32> = x.chunks_exact(2).map(|p| 0.5 * (p[0] + p[1])).collect();
    let mut px = vec![0u8; LARG * ALT * 3];
    for c in 0..LARG {
        let meio = c * q / LARG;
        let mut re: Vec<f32> = (0..n)
            .map(|k| (meio + k).checked_sub(n / 2).and_then(|i| mono.get(i)).unwrap_or(&0.0) * (0.5 - 0.5 * (std::f32::consts::TAU * k as f32 / n as f32).cos()))
            .collect();
        let mut im = vec![0f32; n];
        crate::synth_engines::fft(&mut re, &mut im, false);
        for y in 0..ALT {
            let f = |y: f64| 40.0 * 500f64.powf(y / ALT as f64) * n as f64 / SR;
            let (a, b) = (f(y as f64) as usize, (f(y as f64 + 1.0) as usize).min(n / 2 - 1));
            let p = (a..=b.max(a)).map(|k| (re[k] * re[k] + im[k] * im[k]) as f64).fold(0.0, f64::max) / (n as f64 / 4.0).powi(2);
            let v = ((db(p) + 90.0) / 90.0).clamp(0.0, 1.0);
            // preto, roxo, laranja, amarelo claro
            let cor = [(3.0 * v - 0.5).clamp(0.0, 1.0), (2.0 * v - 0.9).clamp(0.0, 1.0), if v < 0.5 { 1.4 * v } else { (0.7 - 1.6 * (v - 0.5)).max(2.5 * v - 1.8).max(0.0) }];
            let o = (y * LARG + c) * 3;
            for k in 0..3 {
                px[o + k] = (cor[2 - k] * 255.0) as u8;
            }
        }
    }
    let mut w = b"BM".to_vec();
    w.extend((54 + px.len() as u32).to_le_bytes());
    w.extend([0; 4]);
    w.extend(54u32.to_le_bytes());
    w.extend(40u32.to_le_bytes());
    w.extend((LARG as u32).to_le_bytes());
    w.extend((ALT as u32).to_le_bytes());
    w.extend([1, 0, 24, 0]);
    w.extend([0; 24]);
    w.extend(px); // LARG é múltiplo de 4: as linhas não precisam de enchimento
    format!("<img alt=\"espectrograma\" src=\"data:image/bmp;base64,{}\">", base64(&w))
}

/// Um cartão da página: o nome, o que mudou e, para cada som (nome, amostras), o tocador e os desenhos.
pub fn cartao(nome: &str, texto: &str, sons: &[(&str, &[f32])]) -> String {
    let mut s = format!("<section><h2>{nome}</h2><p>{texto}</p><div class=\"g\">");
    for (n, x) in sons {
        s += &format!("<figure><figcaption>{n}</figcaption><audio controls preload=\"none\" src=\"data:audio/wav;base64,{}\"></audio>{}{}</figure>", base64(&wav16(x, 48_000)), onda_svg(x), espectro_img(x));
    }
    s + "</div></section>\n"
}

pub fn pagina(titulo: &str, resumo: &str, cartoes: &str) -> String {
    format!(
        "<!DOCTYPE html><html lang=\"pt-BR\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{titulo}</title><style>\
body{{margin:0 auto;max-width:1200px;padding:20px 16px;font:15px/1.5 system-ui,sans-serif;background:#15171a;color:#e8e6e1}}\
h1{{font-size:22px;margin:0 0 4px}}h2{{font-size:16px;margin:0}}p{{margin:2px 0 10px;color:#b5b2aa}}\
section{{border-top:1px solid #33363b;padding:16px 0}}.g{{display:grid;gap:14px;grid-template-columns:repeat(auto-fit,minmax(260px,1fr))}}\
figure{{margin:0;min-width:0}}figcaption{{font-weight:600;margin-bottom:4px}}audio,svg,img{{display:block;width:100%}}\
svg{{height:80px;background:#1d2024;margin:6px 0 2px}}path{{stroke:#e0a34a;stroke-width:1;fill:none}}img{{height:150px}}</style>\
<h1>{titulo}</h1><p>{resumo}</p><p>Em cada som: a forma da onda e o espectrograma (grave embaixo, agudo em cima, de 40 Hz a 20 kHz).</p>\n{cartoes}</html>"
    )
}

/// Lê um arquivo MIDI (formatos 0 e 1): (segundos, evento), em ordem. Todos os canais tocam juntos.
pub fn ler_midi(b: &[u8]) -> Result<Vec<(f64, Evento)>, String> {
    let u32b = |i: usize| b.get(i..i + 4).map(|x| u32::from_be_bytes([x[0], x[1], x[2], x[3]]) as usize).ok_or("arquivo MIDI cortado");
    if b.get(..4) != Some(b"MThd") || b.len() < 14 {
        return Err("não é um arquivo MIDI".into());
    }
    let div = u16::from_be_bytes([b[12], b[13]]);
    if div & 0x8000 != 0 || div == 0 {
        return Err("tempo em SMPTE não é aceito".into());
    }
    let mut ev: Vec<(u64, Evento)> = Vec::new();
    let mut tempos: Vec<(u64, f64)> = vec![(0, 0.5)];
    let mut p = 8 + u32b(4)?;
    while p + 8 <= b.len() {
        let fim = p.saturating_add(8).saturating_add(u32b(p + 4)?).min(b.len());
        let trilha = &b[p..p + 4] == b"MTrk";
        let mut i = p + 8;
        p = fim;
        if !trilha {
            continue;
        }
        let (mut t, mut st) = (0u64, 0u8);
        let var = |i: &mut usize| -> Option<u64> {
            let mut v = 0u64;
            for _ in 0..4 {
                let c = *b[..fim].get(*i)?;
                *i += 1;
                v = v << 7 | (c & 127) as u64;
                if c < 128 {
                    return Some(v);
                }
            }
            Some(v)
        };
        while i < fim {
            let Some(d) = var(&mut i) else { break };
            t += d;
            let Some(&c) = b[..fim].get(i) else { break };
            if c == 0xFF || c == 0xF0 || c == 0xF7 {
                i += 1;
                let tipo = if c == 0xFF { i += 1; b.get(i - 1).copied().unwrap_or(0) } else { 0 };
                let Some(n) = var(&mut i) else { break };
                let dados = b[..fim].get(i..i + n as usize).unwrap_or(&[]);
                if c == 0xFF && tipo == 0x51 && dados.len() == 3 {
                    tempos.push((t, (((dados[0] as u32) << 16) | ((dados[1] as u32) << 8) | dados[2] as u32) as f64 / 1e6));
                }
                i += n as usize;
                continue;
            }
            if c >= 128 {
                st = c;
                i += 1;
            }
            let n = if matches!(st >> 4, 0xC | 0xD) { 1 } else { 2 };
            let Some(d) = b[..fim].get(i..i + n) else { break };
            i += n;
            let e = match st >> 4 {
                9 if d[1] > 0 => Evento::On(d[0] & 127, d[1] & 127),
                8 | 9 => Evento::Off(d[0] & 127),
                0xB => Evento::Cc(d[0] & 127, d[1] & 127),
                0xE => Evento::Bend((((d[1] & 127) as i32 * 128 + (d[0] & 127) as i32 - 8192) as f32 / 8192.0).clamp(-1.0, 1.0)),
                _ => continue,
            };
            ev.push((t, e));
        }
    }
    ev.sort_by_key(|e| e.0);
    tempos.sort_by_key(|e| e.0);
    // tiques em segundos, trecho por trecho de andamento
    let (mut k, mut t0, mut s0, mut seg) = (0, 0u64, 0f64, 0.5);
    Ok(ev
        .into_iter()
        .map(|(t, e)| {
            while k < tempos.len() && tempos[k].0 <= t {
                s0 += (tempos[k].0 - t0) as f64 / div as f64 * seg;
                (t0, seg) = tempos[k];
                k += 1;
            }
            (s0 + (t - t0) as f64 / div as f64 * seg, e)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seno(f: f64, a: f64, seg: f64, lados: [f64; 2]) -> Vec<f32> {
        (0..(SR * seg) as usize).flat_map(|i| { let v = a * (std::f64::consts::TAU * f * i as f64 / SR).sin(); [(v * lados[0]) as f32, (v * lados[1]) as f32] }).collect()
    }

    #[test]
    fn volume_e_estereo_batem_com_valores_conhecidos() {
        // BS.1770: seno de 997 Hz a 0 dBFS num canal só = -3,01 LUFS
        let a = analisar(&seno(997.0, 1.0, 3.0, [1.0, 0.0]));
        assert!((a.lufs + 3.01).abs() < 0.05 && (a.lufs_max + 3.01).abs() < 0.05, "{} {}", a.lufs, a.lufs_max);
        let m = analisar(&seno(440.0, 0.5, 1.0, [1.0, 1.0]));
        assert!((m.correlacao - 1.0).abs() < 1e-6 && m.perda_mono < 0.01);
        assert!(m.estalos.is_empty() && m.cortes == 0 && m.dc < -80.0 && avisos(&m).is_empty());
        let i = analisar(&seno(440.0, 0.5, 1.0, [1.0, -1.0]));
        assert!(i.correlacao < -0.999 && i.perda_mono > 40.0 && !avisos(&i).is_empty());
    }

    #[test]
    fn a_porta_ignora_o_silencio() {
        let mut x = seno(997.0, 0.1, 2.0, [1.0, 1.0]);
        let antes = analisar(&x).lufs;
        x.extend(vec![0f32; 48_000 * 4]);
        assert!((analisar(&x).lufs - antes).abs() < 0.8);
        assert_eq!(analisar(&vec![0f32; 96_000]).lufs, f64::NEG_INFINITY);
    }

    #[test]
    fn pico_entre_as_amostras() {
        // fs/4 com 45 graus: as amostras ficam em 0,707 e a onda chega a 1
        let x: Vec<f32> = (0..48_000).flat_map(|i| [(std::f64::consts::TAU * 0.25 * i as f64 + std::f64::consts::FRAC_PI_4).sin() as f32; 2]).collect();
        assert!(analisar(&x).pico_real.abs() < 0.2, "{}", analisar(&x).pico_real);
    }

    #[test]
    fn acha_o_estalo_e_nao_a_dente_de_serra() {
        let serra: Vec<f32> = (0..96_000).flat_map(|i| [((i as f32 * 55.0 / 48_000.0).fract() - 0.5) * 0.4; 2]).collect();
        assert!(estalos(&serra).is_empty());
        let mut x = seno(220.0, 0.3, 2.0, [1.0, 1.0]);
        for v in &mut x[2 * 50_000..] { *v += 0.03; }
        let e = estalos(&x);
        assert_eq!(e.len(), 1);
        assert!(e[0].abs_diff(50_000) < 3);
        assert_eq!(estalos_novos(&[], &e), e);
        assert!(estalos_novos(&e, &e).is_empty());
        assert!(analisar(&x).dc > -50.0);
        let cortado: Vec<f32> = seno(220.0, 2.0, 1.0, [1.0, 1.0]).iter().map(|v| v.clamp(-1.0, 1.0)).collect();
        assert!(analisar(&cortado).cortes > 100);
    }

    #[test]
    fn le_midi_com_troca_de_andamento() {
        // 96 tiques por tempo; 120 BPM, e 60 BPM a partir do 2o tempo; nota com running status
        let trk: Vec<u8> = vec![0, 0x90, 60, 100, 96, 0xFF, 0x51, 3, 0x0F, 0x42, 0x40, 96, 60, 0, 0, 0xE0, 0, 64, 0, 0xFF, 0x2F, 0];
        let mut b = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec();
        b.extend((trk.len() as u32).to_be_bytes());
        b.extend(&trk);
        let v = ler_midi(&b).unwrap();
        assert_eq!(v.len(), 3);
        assert!(matches!(v[0], (t, Evento::On(60, 100)) if t == 0.0));
        assert!(matches!(v[1], (t, Evento::Off(60)) if (t - 1.5).abs() < 1e-9));
        assert!(matches!(v[2].1, Evento::Bend(x) if x == 0.0));
        // arquivo estragado: erro ou lista curta, nunca pânico
        for n in 0..b.len() { let _ = ler_midi(&b[..n]); }
        assert!(ler_midi(b"RIFF").is_err());
    }
}
