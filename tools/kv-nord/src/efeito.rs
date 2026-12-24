//! Medidas de efeitos e de IRs, para o `kv-golden ensaio`. O mesmo som toca duas vezes, sem e com o efeito
//! (`Ensaio::efeitos`), e a diferença diz o que o efeito faz: volume, equalização, cauda (RT60), repetições
//! (delay), balanço de volume e de timbre (tremolo, phaser...), compressão e largura. Serve para o KV e para
//! qualquer outro instrumento, porque só lê as gravações. Só ferramentas: nada disso entra no motor.
use crate::ensaio::{alinhar, db, mediana, Item, Nota, Som, CHAO, SR};

/// Acorde curto e forte, com silêncio depois: mostra a cauda e as repetições.
pub const GOLPE: f64 = 4.5;
/// Acorde segurado: equalização e modulação.
pub const LONGO: f64 = 15.0;
/// A mesma nota cada vez mais forte: compressão.
pub const ESCADA: f64 = 28.0;
pub const ACORDE: [u8; 6] = [36, 48, 60, 64, 67, 72];
pub const ESCADA_FORCAS: [u8; 8] = [20, 35, 50, 65, 80, 95, 110, 127];
const BANDAS: usize = 27;

fn hz_banda(i: usize) -> f64 {
    40.0 * 2f64.powf(i as f64 / 3.0)
}

/// Balanço regular.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ritmo {
    pub hz: f64,
    /// do ponto mais baixo ao mais alto (dB)
    pub db: f64,
    /// quanto do balanço é regular (0 a 1)
    pub certeza: f64,
}

#[derive(Clone, Debug)]
pub struct Efeito {
    pub nome: String,
    /// quanto do som mudou (dB do sinal): -inf = nada
    pub diferenca: f64,
    pub volume: f64,
    /// mudança por 1/3 de oitava (dB, já sem a mudança de volume); None = sem som na banda
    pub eq: Vec<Option<f64>>,
    /// tempo da cauda até -60 dB (s): tudo, 250 Hz, 1 kHz, 4 kHz
    pub rt: [Option<f64>; 4],
    /// (ms da primeira repetição, dB de cada uma contra o som direto)
    pub eco: Option<(f64, Vec<f64>)>,
    pub balanco: Option<Ritmo>,
    /// lados opostos (auto-pan): -1; juntos (tremolo): 1
    pub lados: f64,
    /// o balanço da banda que mais mexe, contra as outras
    pub timbre: Option<Ritmo>,
    /// quanto o forte foi abaixado em relação ao fraco (dB)
    pub comprime: f64,
    /// mudança da largura estéreo (dB, de mono = -40)
    pub largura: f64,
}

fn tercos(s: &Som, t: f64, dur: f64) -> Vec<f64> {
    let (hz, p) = s.espectro(t, dur, 1 << 18);
    (0..BANDAS).map(|i| db(p[(hz_banda(i) * 0.8909 / hz) as usize..(hz_banda(i) * 1.1225 / hz) as usize].iter().sum())).collect()
}

fn canal(s: &Som, c: usize, a: f64, b: f64, passo: f64) -> Vec<f64> {
    let n = ((b - a) / passo) as usize;
    (0..n).map(|k| {
        let (i, j) = (s.i(a + k as f64 * passo), s.i(a + (k + 2) as f64 * passo));
        let v = (i..j).map(|q| (s.x[2 * q + c] as f64).powi(2)).sum::<f64>();
        db(v / (j - i).max(1) as f64)
    }).collect()
}

/// Procura um balanço regular em `y` (dB, um valor a cada `passo` s): tira a inclinação e varre até 14 Hz.
fn ritmo(y: &[f64], passo: f64) -> Ritmo {
    let n = y.len();
    if n < 20 { return Ritmo::default(); }
    let nf = n as f64;
    let (mt, my) = ((nf - 1.0) / 2.0, y.iter().sum::<f64>() / nf);
    let sxx: f64 = (0..n).map(|i| (i as f64 - mt).powi(2)).sum();
    let inc = y.iter().enumerate().map(|(i, v)| (i as f64 - mt) * (v - my)).sum::<f64>() / sxx;
    let z: Vec<f64> = y.iter().enumerate().map(|(i, v)| v - my - inc * (i as f64 - mt)).collect();
    let tot: f64 = z.iter().map(|v| v * v).sum();
    if tot < 1e-9 { return Ritmo::default(); }
    let forca = |hz: f64| {
        let (mut c, mut s) = (0.0, 0.0);
        let w = std::f64::consts::TAU * hz * passo;
        for (i, v) in z.iter().enumerate() { let (a, b) = (w * i as f64).sin_cos(); s += v * a; c += v * b; }
        2.0 * (c * c + s * s) / (nf * tot)
    };
    let mut m = (0.0, 0.0);
    let d = 0.2 / (nf * passo);
    // pelo menos duas voltas e meia na gravação: menos que isso é só o som caindo
    let mut hz = 2.5 / (nf * passo);
    while hz < 14.0f64.min(0.4 / passo) { let f = forca(hz); if f > m.0 { m = (f, hz); } hz += d; }
    // onda não senoidal: junta o segundo harmônico na certeza
    let certeza = (m.0 + if 2.0 * m.1 < 0.5 / passo { forca(2.0 * m.1) } else { 0.0 }).min(1.0);
    let mut o = z;
    o.sort_by(f64::total_cmp);
    Ritmo { hz: m.1, db: o[n * 97 / 100] - o[n * 3 / 100], certeza }
}

/// Tempo até -60 dB pela inclinação entre -5 e -35 dB do começo da cauda.
fn rt60(v: &[f64], passo: f64, fundo: f64) -> Option<f64> {
    let topo = *v.first()?;
    let i = v.iter().position(|x| *x < topo - 5.0)?;
    let j = v.iter().position(|x| *x < topo - 35.0 || *x < fundo + 6.0).unwrap_or(v.len());
    if j < i + 4 || topo - v[j - 1] < 15.0 { return None; }
    let (n, y) = ((j - i) as f64, &v[i..j]);
    let (mt, my) = ((n - 1.0) / 2.0, y.iter().sum::<f64>() / n);
    let sxx: f64 = (0..j - i).map(|k| (k as f64 - mt).powi(2)).sum();
    let inc = y.iter().enumerate().map(|(k, q)| (k as f64 - mt) * (q - my)).sum::<f64>() / sxx / passo;
    (inc < -0.5).then(|| -60.0 / inc)
}

/// A resposta do efeito ao golpe (deconvolução): um pico em cada repetição.
fn eco(seco: &Som, com: &Som) -> Option<(f64, Vec<f64>)> {
    let n = 1 << 19;
    let pega = |s: &Som, dur: f64| -> Vec<f32> {
        let (i, m) = (s.i(GOLPE - 0.01), (dur * SR as f64) as usize);
        (0..n).map(|k| if k < m { s.x.get(2 * (i + k)).zip(s.x.get(2 * (i + k) + 1)).map_or(0.0, |(a, b)| 0.5 * (a + b)) } else { 0.0 }).collect()
    };
    let (mut ar, mut br) = (pega(seco, 7.0), pega(com, 7.0));
    let (mut ai, mut bi) = (vec![0f32; n], vec![0f32; n]);
    let e: f64 = ar.iter().map(|v| (*v as f64).powi(2)).sum();
    if e < 1e-9 { return None; }
    crate::synth_engines::fft(&mut ar, &mut ai, false);
    crate::synth_engines::fft(&mut br, &mut bi, false);
    // divide um espectro pelo outro: sobra a resposta do efeito, e não a do instrumento
    let topo = ar.iter().zip(&ai).map(|(a, b)| a * a + b * b).fold(0f32, f32::max);
    for k in 0..n {
        let p = 1.0 / (ar[k] * ar[k] + ai[k] * ai[k] + 1e-8 * topo);
        let (r, i) = ((ar[k] * br[k] + ai[k] * bi[k]) * p, (ar[k] * bi[k] - ai[k] * br[k]) * p);
        (br[k], bi[k]) = (r, i);
    }
    crate::synth_engines::fft(&mut br, &mut bi, true);
    let maior = |a: usize, b: usize| (a..b.min(n / 2)).map(|i| (br[i].abs() as f64, i)).fold((0.0, 0), |m, v| if v.0 > m.0 { v } else { m });
    // de 20 ms em diante: antes disso é o som direto e as primeiras reflexões
    let direto = maior(0, 480).0;
    if direto <= 0.0 { return None; }
    let (p, d) = maior(SR / 50, SR * 21 / 10);
    // uma repetição se destaca do que há em volta; a cauda de um reverb, não
    let viz = SR * 6 / 1000;
    let longe = maior(d.saturating_sub(viz * 4).max(480), d - viz.min(d)).0.max(maior(d + viz, d + viz * 4).0);
    // no começo da busca ainda pode ser a ponta do som direto, que vai caindo: a repetição sobe de novo
    if p < maior(d - viz, d - viz / 4).0 * 2.0 { return None; }
    if p < direto * 0.03 || p < longe * 4.0 { return None; }
    let r = (1..=6).map(|k| 20.0 * (maior((d * k).saturating_sub(48), d * k + 48).0 / direto).max(1e-3).log10()).take_while(|v| *v > -40.0).collect();
    Some((d as f64 * 1000.0 / SR as f64, r))
}

/// Mede o efeito: a mesma sequência (`Ensaio::efeitos`) sem e com ele.
pub fn medir(nome: &str, seco: &[f32], com: &[f32]) -> Result<Efeito, String> {
    let min = 2 * ((ESCADA + 8.0) * SR as f64) as usize;
    if seco.len() < min || com.len() < min { return Err(format!("{nome}: gravação curta demais para o ensaio de efeitos")); }
    if seco.iter().chain(com).any(|v| !v.is_finite()) { return Err(format!("{nome}: a gravação tem NaN ou infinito")); }
    let s = alinhar(nome, seco)?;
    // o atraso do instrumento é o mesmo nos dois; um efeito pode mudar o começo da nota
    let c = Som { x: com, atraso: s.atraso };
    let (mut se, mut sd) = (0f64, 0f64);
    for (a, b) in seco.iter().zip(com) { se += (*a as f64).powi(2); sd += (*a as f64 - *b as f64).powi(2); }
    let (a, b) = (LONGO + 0.3, LONGO + 8.7);
    let volume = c.vol(a, b) - s.vol(a, b);
    let (ts, tc) = (tercos(&s, a, 5.0), tercos(&c, a, 5.0));
    let topo = ts.iter().copied().fold(CHAO, f64::max);
    let eq = ts.iter().zip(&tc).map(|(p, q)| (*p > topo - 30.0).then_some(q - p - volume)).collect();

    // cauda: potência por banda a cada 25 ms, a partir de 0,35 s depois do golpe (o seco já calou)
    let passo = 0.025;
    let faixas = [(40.0, 16_000.0), (177.0, 354.0), (707.0, 1414.0), (2828.0, 5657.0)];
    let mut v: [Vec<f64>; 4] = Default::default();
    let mut seca = [CHAO; 2];
    for k in 0..((LONGO - 0.2 - GOLPE - 0.35) / passo) as usize {
        let t = GOLPE + 0.35 + k as f64 * passo;
        let (hz, p) = c.espectro(t, 0.05, 4096);
        for (q, f) in v.iter_mut().zip(faixas) { q.push(db(p[(f.0 / hz) as usize..(f.1 / hz) as usize].iter().sum())); }
        if k == 0 || k == 6 { seca[k / 6] = s.vol(t, t + 0.05); }
    }
    // cauda: soa bem mais que o seco logo depois do golpe e continua assim 0,15 s depois (um tremolo só sobe a soltura do som)
    let tem = v[0][0] > -90.0 && v[0][0] > seca[0] + 6.0 && v[0][6] > -90.0 && v[0][6] > seca[1] + 10.0;
    // com repetições, a queda é a delas, em degraus
    let eco = eco(&s, &c);
    let delay = eco.is_some();
    let rt = [0, 1, 2, 3].map(|i| if tem && !delay { rt60(&v[i], passo, CHAO + 10.0) } else { None });

    // modulação: quanto o efeito levanta ou abaixa o som, de 10 em 10 ms, em cada lado
    let g: Vec<Vec<f64>> = (0..2).map(|q| canal(&c, q, a, b, 0.01).iter().zip(canal(&s, q, a, b, 0.01)).map(|(x, y)| x - y).collect()).collect();
    let r = [ritmo(&g[0], 0.01), ritmo(&g[1], 0.01)];
    let forte = if r[1].db > r[0].db { r[1] } else { r[0] };
    // repetição ou cauda enche as quedas do próprio acorde, e a conta veria um balanço que não existe
    let parado = delay || tem;
    let balanco = (forte.db > 1.0 && forte.certeza > 0.5 && !parado).then_some(forte);
    let lados = {
        let m = [0, 1].map(|q| g[q].iter().sum::<f64>() / g[q].len() as f64);
        let (mut ab, mut aa, mut bb) = (0.0, 1e-12, 1e-12);
        for (x, y) in g[0].iter().zip(&g[1]) { let (x, y) = (x - m[0], y - m[1]); ab += x * y; aa += x * x; bb += y * y; }
        ab / f64::sqrt(aa * bb)
    };
    // timbre: o mesmo por oitava, contra a média das oitavas
    let ho = 0.02;
    let nq = ((b - a - 0.05) / ho) as usize;
    let mut o: Vec<Vec<f64>> = vec![Vec::new(); 6];
    for k in 0..nq {
        let t = a + k as f64 * ho;
        let ((hz, p), (_, q)) = (c.espectro(t, 0.043, 2048), s.espectro(t, 0.043, 2048));
        for (i, l) in o.iter_mut().enumerate() {
            let f = 125.0 * 2f64.powi(i as i32);
            let (x, y) = ((f / hz) as usize, (2.0 * f / hz) as usize);
            // abaixo do piso os dois são silêncio, e a diferença não quer dizer nada
            l.push(db(p[x..y].iter().sum()).max(-90.0) - db(q[x..y].iter().sum()).max(-90.0));
        }
    }
    let medio: Vec<f64> = (0..nq).map(|k| o.iter().map(|l| l[k]).sum::<f64>() / o.len() as f64).collect();
    let timbre = o.iter().map(|l| ritmo(&l.iter().zip(&medio).map(|(x, y)| x - y).collect::<Vec<_>>(), ho)).filter(|r| r.db > 1.5 && r.certeza > 0.4 && !parado).max_by(|x, y| (x.db * x.certeza).total_cmp(&(y.db * y.certeza)));

    let ganho = |i: usize| { let t = ESCADA + i as f64; c.vol(t + 0.02, t + 0.7) - s.vol(t + 0.02, t + 0.7) };
    let larg = |s: &Som| {
        let (mut m, mut l) = (1e-12, 0f64);
        for q in s.x[2 * s.i(a)..2 * s.i(b)].chunks_exact(2) { m += (q[0] as f64 + q[1] as f64).powi(2); l += (q[0] as f64 - q[1] as f64).powi(2); }
        (10.0 * (l / m).max(1e-9).log10()).max(-40.0)
    };
    Ok(Efeito {
        nome: nome.into(),
        diferenca: if sd == 0.0 { f64::NEG_INFINITY } else { 10.0 * (sd / se.max(1e-30)).log10() },
        volume, eq, rt, eco, balanco, lados, timbre,
        comprime: (ganho(0) + ganho(1)) / 2.0 - (ganho(6) + ganho(7)) / 2.0,
        largura: larg(&c) - larg(&s),
    })
}

/// O que um efeito tem de fazer para passar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Espera {
    /// só mudar o som
    Muda,
    Cauda,
    /// repetir a tantos ms
    Eco(f64),
    /// balançar o volume ou o timbre; com a velocidade, se for fixa (Hz)
    Balanco(Option<f64>),
    Comprime,
}

/// O resultado de um efeito contra o que se espera dele.
pub fn conferir(e: &Efeito, espera: Espera) -> Item {
    let mut t: Vec<String> = Vec::new();
    if e.diferenca < -80.0 { return Item { teste: "Efeito", nota: Nota::Reprovado, texto: "não muda o som".into() }; }
    t.push(format!("volume {:+.1} dB", e.volume));
    if let Some((i, d)) = e.eq.iter().enumerate().filter_map(|(i, d)| Some((i, (*d)?))).max_by(|a, b| a.1.abs().total_cmp(&b.1.abs())) { if d.abs() > 1.0 { t.push(format!("maior mudança de timbre {d:+.1} dB em {:.0} Hz", hz_banda(i))); } }
    if let Some(r) = e.rt[0] { t.push(format!("cauda de {r:.1} s")); }
    if let Some((ms, r)) = &e.eco { t.push(format!("repete a cada {ms:.0} ms ({})", r.iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(", ") + " dB")); }
    if let Some(b) = e.balanco { t.push(format!("volume balança {:.1} dB a {:.2} Hz{}", b.db, b.hz, if e.lados < -0.3 { ", um lado contra o outro" } else { "" })); }
    if let Some(b) = e.timbre { t.push(format!("timbre balança {:.1} dB a {:.2} Hz", b.db, b.hz)); }
    if e.comprime.abs() > 1.0 { t.push(format!("abaixa o forte {:.1} dB em relação ao fraco", e.comprime)); }
    if e.largura.abs() > 3.0 { t.push(format!("largura {:+.0} dB", e.largura)); }
    let perto = |x: f64, y: f64| (x / y - 1.0).abs() < 0.08;
    let ok = match espera {
        Espera::Muda => true,
        Espera::Cauda => e.rt[0].is_some(),
        Espera::Eco(ms) => e.eco.as_ref().is_some_and(|x| (x.0 - ms).abs() < 3.0),
        Espera::Balanco(hz) => [e.balanco, e.timbre].iter().flatten().any(|b| hz.is_none_or(|h| perto(b.hz, h) || perto(b.hz, 2.0 * h))),
        Espera::Comprime => e.comprime > 1.0,
    };
    if !ok {
        t.push(match espera { Espera::Cauda => "não achei a cauda".into(), Espera::Eco(ms) => format!("devia repetir a {ms:.0} ms"), Espera::Balanco(Some(h)) => format!("devia balançar a {h:.2} Hz"), Espera::Balanco(None) => "não achei o balanço".into(), _ => "não comprime".into() });
    }
    Item { teste: "Efeito", nota: if ok { Nota::Aprovado } else { Nota::Ouvir }, texto: t.join("; ") }
}

/// O mesmo efeito em dois instrumentos: `a` é a referência.
pub fn comparar(a: &Efeito, b: &Efeito) -> Vec<Item> {
    use Nota::*;
    let mut r: Vec<Item> = Vec::new();
    let mut diz = |teste, nota, texto: String| r.push(Item { teste, nota, texto });
    let grau = |v: f64, bom: f64, ruim: f64| if v <= bom { Aprovado } else if v <= ruim { Ouvir } else { Reprovado };
    diz("Volume", grau((b.volume - a.volume).abs(), 1.0, 3.0), format!("muda {:+.1} dB, na referência {:+.1}", b.volume, a.volume));
    let d: Vec<(usize, f64)> = a.eq.iter().zip(&b.eq).enumerate().filter_map(|(i, (p, q))| Some((i, (*q)? - (*p)?))).collect();
    let med = mediana(d.iter().map(|q| q.1));
    if let Some((i, v)) = d.iter().map(|q| (q.0, q.1 - med)).max_by(|x, y| x.1.abs().total_cmp(&y.1.abs())) { diz("Equalização", grau(v.abs(), 2.0, 5.0), format!("maior diferença {v:+.1} dB em {:.0} Hz", hz_banda(i))); }
    let mut par = |teste, p: Option<f64>, q: Option<f64>, un: &str, bom: f64, ruim: f64| match (p, q) {
        (Some(p), Some(q)) => diz(teste, grau((q / p - 1.0).abs(), bom, ruim), format!("{q:.2} {un}, na referência {p:.2} {un}")),
        (None, None) => {}
        (p, _) => diz(teste, Reprovado, format!("{} tem e o outro não", if p.is_some() { &a.nome } else { &b.nome })),
    };
    for (i, n) in ["Cauda", "Cauda em 250 Hz", "Cauda em 1 kHz", "Cauda em 4 kHz"].into_iter().enumerate() { par(n, a.rt[i], b.rt[i], "s", 0.1, 0.25); }
    par("Tempo da repetição", a.eco.as_ref().map(|x| x.0), b.eco.as_ref().map(|x| x.0), "ms", 0.005, 0.03);
    par("Velocidade do volume", a.balanco.map(|x| x.hz), b.balanco.map(|x| x.hz), "Hz", 0.05, 0.15);
    par("Velocidade do timbre", a.timbre.map(|x| x.hz), b.timbre.map(|x| x.hz), "Hz", 0.05, 0.15);
    if let (Some(p), Some(q)) = (a.balanco, b.balanco) { diz("Tamanho do balanço", grau((p.db - q.db).abs(), 1.5, 4.0), format!("{:.1} dB, na referência {:.1} dB", q.db, p.db)); }
    if let (Some(p), Some(q)) = (&a.eco, &b.eco) { if let (Some(x), Some(y)) = (p.1.first(), q.1.first()) { diz("Volume da repetição", grau((x - y).abs(), 1.5, 4.0), format!("{y:.1} dB, na referência {x:.1} dB")); } }
    diz("Compressão", grau((a.comprime - b.comprime).abs(), 1.0, 3.0), format!("abaixa o forte {:.1} dB, na referência {:.1} dB", b.comprime, a.comprime));
    diz("Largura", grau((a.largura - b.largura).abs(), 3.0, 8.0), format!("{:+.0} dB, na referência {:+.0} dB", b.largura, a.largura));
    r
}

/// Um arquivo de IR (canais, taxa): tempo de cauda por banda, atraso inicial, brilho e largura.
pub fn medir_ir(canais: &[Vec<f32>], sr: u32) -> Result<String, String> {
    let n = canais.first().map_or(0, Vec::len);
    let pot: Vec<f64> = (0..n).map(|i| canais.iter().map(|c| (c[i] as f64).powi(2)).sum::<f64>() / canais.len() as f64).collect();
    let tot: f64 = pot.iter().sum();
    let pico = pot.iter().copied().fold(0.0, f64::max);
    if tot <= 0.0 || !tot.is_finite() { return Err("o IR está mudo".into()); }
    let ini = pot.iter().position(|p| *p > pico * 1e-3).unwrap_or(0);
    // integral de Schroeder: energia que ainda falta soar
    let rt = |x: &[f64]| -> Option<f64> {
        let e: f64 = x.iter().sum();
        let mut resta = e;
        let (mut t5, mut t25) = (None, None);
        for (i, p) in x.iter().enumerate() {
            resta -= p;
            if t5.is_none() && resta < e * 10f64.powf(-0.5) { t5 = Some(i); }
            if resta < e * 10f64.powf(-2.5) { t25 = Some(i); break; }
        }
        Some((t25? - t5?) as f64 * 3.0 / sr as f64)
    };
    let banda = |f: f64| -> Vec<f64> {
        // passa-banda de uma oitava (RBJ), duas vezes
        let w = std::f64::consts::TAU * f / sr as f64;
        let al = w.sin() * (std::f64::consts::LN_2 / 2.0 * w / w.sin()).sinh();
        let (b0, a0, a1, a2) = (al, 1.0 + al, -2.0 * w.cos(), 1.0 - al);
        let mut o = vec![0f64; n];
        for c in canais {
            let mut y: Vec<f64> = c.iter().map(|v| *v as f64).collect();
            for _ in 0..2 {
                let (mut x1, mut x2, mut y1, mut y2) = (0.0, 0.0, 0.0, 0.0);
                for v in &mut y { let x = *v; let r = (b0 * (x - x2) - a1 * y1 - a2 * y2) / a0; (x2, x1, y2, y1) = (x1, x, y1, r); *v = r; }
            }
            for (p, v) in o.iter_mut().zip(&y) { *p += v * v; }
        }
        o
    };
    let seg = |v: Option<f64>| v.map_or("-".to_string(), |x| if x < 1.0 { format!("{:.0} ms", x * 1000.0) } else { format!("{x:.2} s") });
    let cedo: f64 = pot[ini..].iter().take(sr as usize * 80 / 1000).sum();
    let largura = canais.get(1).map(|r| {
        let l = &canais[0];
        let (mut lr, mut ll, mut rr) = (0f64, 1e-20, 1e-20);
        for (a, b) in l.iter().zip(r) { lr += *a as f64 * *b as f64; ll += (*a as f64).powi(2); rr += (*b as f64).powi(2); }
        lr / f64::sqrt(ll * rr)
    });
    Ok(format!(
        "{:.2} s em {sr} Hz; começa em {:.1} ms; cauda até -60 dB: {} (125 Hz {}, 500 Hz {}, 2 kHz {}, 8 kHz {}); {:.0}% da energia nos primeiros 80 ms; {}",
        n as f64 / sr as f64, ini as f64 * 1000.0 / sr as f64, seg(rt(&pot)), seg(rt(&banda(125.0))), seg(rt(&banda(500.0))), seg(rt(&banda(2000.0))), if sr > 20_000 { seg(rt(&banda(8000.0))) } else { "-".into() }, 100.0 * cedo / tot,
        largura.map_or("mono".into(), |c| format!("semelhança entre os lados {c:.2} (1 = mono)"))
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ensaio::Ensaio;

    fn seco() -> Vec<f32> { toca(80.0, 0.0) }

    /// instrumento de mentira: velocidade com que cala ao soltar e com que cai segurado (1/s)
    fn toca(solta_k: f64, queda: f64) -> Vec<f32> {
        let e = Ensaio::efeitos();
        let n = (e.dur * SR as f64) as usize;
        let mut x = vec![0f32; 2 * n];
        for t in &e.toques {
            let w = std::f64::consts::TAU * 440.0 * 2f64.powf((t.nota as f64 - 69.0) / 12.0) / SR as f64;
            let (a, b) = ((t.t * SR as f64) as usize, ((t.solta + 8.0 / solta_k) * SR as f64) as usize);
            for i in a..b.min(n) {
                let q = (i - a) as f64;
                let solta = ((t.t - t.solta) * SR as f64 + q).max(0.0) / SR as f64;
                let y: f64 = (1..12).map(|h| (w * q * h as f64).sin() / h as f64).sum::<f64>() * 0.08 * (t.forca as f64 / 127.0).powi(2) * (-solta * solta_k - q / SR as f64 * queda).exp();
                x[2 * i] += y as f32;
                x[2 * i + 1] += y as f32;
            }
        }
        x
    }

    #[test]
    fn as_contas_acham_cada_efeito() {
        let s = seco();
        let t = |i: usize| (i / 2) as f64 / SR as f64;
        let sozinho = medir("nada", &s, &s).unwrap();
        assert_eq!(conferir(&sozinho, Espera::Muda).nota, Nota::Reprovado);
        assert!(sozinho.eco.is_none() && sozinho.balanco.is_none() && sozinho.timbre.is_none() && sozinho.rt[0].is_none());
        // delay de 250 ms, metade do volume a cada volta
        let mut d = s.clone();
        for i in 24_000..d.len() { d[i] += 0.5 * (d[i - 24_000]); }
        let m = medir("delay", &s, &d).unwrap();
        let (ms, r) = m.eco.clone().expect("eco");
        assert!((ms - 250.0).abs() < 0.1 && (r[0] + 6.0).abs() < 1.0 && (r[1] + 12.0).abs() < 1.5, "{ms} {r:?}");
        assert_eq!(conferir(&m, Espera::Eco(250.0)).nota, Nota::Aprovado);
        assert_eq!(conferir(&m, Espera::Eco(300.0)).nota, Nota::Ouvir);
        // tremolo de 3,3 Hz e auto-pan de 1 Hz
        let tr: Vec<f32> = s.iter().enumerate().map(|(i, v)| v * (1.0 + 0.5 * (std::f64::consts::TAU * 3.3 * t(i)).sin()) as f32).collect();
        let m = medir("trem", &s, &tr).unwrap();
        let b = m.balanco.unwrap();
        assert!((b.hz - 3.3).abs() < 0.05 && (b.db - 9.5).abs() < 0.8 && m.lados > 0.9, "{b:?} {}", m.lados);
        let ap: Vec<f32> = s.iter().enumerate().map(|(i, v)| v * (1.0 + if i % 2 == 0 { 0.5 } else { -0.5 } * (std::f64::consts::TAU * t(i)).sin()) as f32).collect();
        assert!(medir("pan", &s, &ap).unwrap().lados < -0.8);
        // reverb: ruído que cai 60 dB em 1,8 s, somado ao golpe
        let mut z: u32 = 1;
        let rv: Vec<f32> = s.iter().enumerate().map(|(i, v)| {
            z ^= z << 13; z ^= z >> 17; z ^= z << 5;
            let q = t(i) - GOLPE - 0.02;
            v + if q > 0.0 && t(i) < LONGO { (0.05 * 10f64.powf(-3.0 * q / 1.8) * (z as f64 / u32::MAX as f64 * 2.0 - 1.0)) as f32 } else { 0.0 }
        }).collect();
        let m = medir("reverb", &s, &rv).unwrap();
        assert!((m.rt[0].unwrap() - 1.8).abs() < 0.1 && m.eco.is_none(), "{:?} {:?}", m.rt, m.eco);
        // compressor: cada nota pela raiz do volume dela (metade da subida em dB)
        let cp: Vec<f32> = s.iter().enumerate().map(|(i, v)| if t(i) >= ESCADA && t(i) < ESCADA + 8.0 { v / (ESCADA_FORCAS[(t(i) - ESCADA) as usize] as f32 / 127.0) } else { *v }).collect();
        let c = medir("comp", &s, &cp).unwrap().comprime;
        assert!((c - 13.0).abs() < 1.0, "{c}");
        assert!(comparar(&medir("a", &s, &d).unwrap(), &medir("b", &s, &d).unwrap()).iter().all(|i| i.nota == Nota::Aprovado));
        assert!(medir("curta", &s[..1000], &s).is_err());
    }

    /// Um elétrico: cai enquanto segura e demora a calar. Nada disso é cauda nem balanço do efeito.
    #[test]
    fn som_que_cai_nao_vira_efeito() {
        let s = toca(8.0, 1.5);
        let t = |i: usize| (i / 2) as f64 / SR as f64;
        let mut y = [0f32; 2];
        let eq: Vec<f32> = s.iter().enumerate().map(|(i, v)| { y[i % 2] += 0.1 * (v - y[i % 2]); v + y[i % 2] }).collect();
        let m = medir("eq", &s, &eq).unwrap();
        assert!(m.rt[0].is_none() && m.balanco.is_none() && m.timbre.is_none(), "{m:?}");
        let tr: Vec<f32> = s.iter().enumerate().map(|(i, v)| v * (1.0 + 0.6 * (std::f64::consts::TAU * (0.8 * t(i) - 0.6)).sin()) as f32).collect();
        let m = medir("trem", &s, &tr).unwrap();
        assert!(m.eco.is_none() && m.rt[0].is_none() && m.timbre.is_none() && m.balanco.is_some_and(|b| (b.hz - 0.8).abs() < 0.03), "{m:?}");
    }

    /// Reverb de 0,35 s num som que cala rápido: ainda é cauda.
    #[test]
    fn reverb_curto_tem_cauda() {
        let s = seco();
        let mut z: u32 = 3;
        let rv: Vec<f32> = s.iter().enumerate().map(|(i, v)| {
            z ^= z << 13; z ^= z >> 17; z ^= z << 5;
            let q = (i / 2) as f64 / SR as f64 - GOLPE - 0.13;
            v + if q > 0.0 { (0.3 * 10f64.powf(-3.0 * q / 0.35) * (z as f64 / u32::MAX as f64 * 2.0 - 1.0)) as f32 } else { 0.0 }
        }).collect();
        let m = medir("curto", &s, &rv).unwrap();
        assert!(m.rt[0].is_some_and(|r| (r - 0.35).abs() < 0.05), "{:?}", m.rt);
    }

    #[test]
    fn ir_de_cauda_conhecida() {
        let mut z: u32 = 7;
        let mut g = || (0..96_000).map(|i| { z ^= z << 13; z ^= z >> 17; z ^= z << 5; if i < 480 { 0.0 } else { (10f64.powf(-3.0 * (i - 480) as f64 / 48_000.0 / 1.2) * (z as f64 / u32::MAX as f64 - 0.5)) as f32 } }).collect::<Vec<f32>>();
        let t = medir_ir(&[g(), g()], 48_000).unwrap();
        assert!(t.contains("começa em 10.0 ms") && (t.contains("dB: 1.2") || t.contains("dB: 1.19")), "{t}");
        assert!(medir_ir(&[vec![0.0; 100]], 48_000).is_err());
    }
}
