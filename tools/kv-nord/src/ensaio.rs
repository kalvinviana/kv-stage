//! Ensaio: uma sequência fixa de notas, controles e pedais que mostra como um som se comporta, e as
//! contas que leem o resultado numa gravação. Serve para qualquer som que toque MIDI (o motor do KV, um
//! VST, um teclado gravado pela placa): toca-se o mesmo arquivo em cada um, e as medidas são as mesmas.
//! Só ferramentas: nada disso entra no motor. Uso: `kv-golden ensaio` (ver docs/testes-audio.md).
//!
//! As partes do ensaio (`PARTES`), nesta ordem:
//! - forca: três teclas com 17 forças; volume, brilho, a primeira força que soa e o formato da curva
//! - pedais: sustain (antes e depois da nota), meio pedal, sostenuto e una corda
//! - repetida: a mesma tecla batida dez vezes
//! - timbre: três notas longas; queda, ataque, 1/3 de oitava e largura estéreo
//! - controles: roda de modulação e pedal de expressão
//! - soltura: a mesma tecla solta cedo e segurada; quanto demora a calar e quais não têm abafador
//! - faixa: as 88 teclas, uma por uma; onde o som começa e termina, buracos, volume e afinação de cada tecla
use crate::cenarios::Evento;
use std::fmt::Write as _;

pub const SR: usize = 48_000;
pub const PARTES: [&str; 7] = ["forca", "pedais", "repetida", "timbre", "controles", "soltura", "faixa"];
const FORCAS: [u8; 17] = [1, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 127];
const TECLAS_FORCA: [u8; 3] = [36, 60, 84];
/// 89 (Fá 6) é a primeira tecla sem abafador num piano de cauda.
const TECLAS_SOLTURA: [u8; 17] = [24, 36, 48, 60, 72, 80, 84, 86, 87, 88, 89, 90, 92, 96, 100, 104, 108];
const MEIO_PEDAL: [u8; 7] = [10, 25, 40, 55, 70, 90, 110];
/// Abaixo disto (dBFS) é silêncio.
pub(crate) const CHAO: f64 = -120.0;

/// O que se espera do som: muda o que é defeito e o que é só informação.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo {
    /// piano acústico: do Fá 6 para cima não há abafador, e os três pedais agem
    Acustico,
    /// elétrico, digital e Clavinet: toda tecla cala ao soltar
    Eletrico,
    /// CP-70/80: tem cordas, então do Fá 6 para cima não há abafador, mas sem pedal do meio nem da esquerda
    Cp,
    /// Wurlitzer 200/200A: como o elétrico, mas as cinco de cima (Sol# 6 a Dó 7) não têm abafador
    Wurlitzer,
    /// órgão: a força não muda o volume
    Orgao,
    /// synth, amostra ou o que for: só o que vale para todos
    Livre,
}

pub fn tipo_de(s: &str) -> Option<Tipo> {
    Some(match s {
        "acustico" => Tipo::Acustico,
        "eletrico" => Tipo::Eletrico,
        "cp" => Tipo::Cp,
        "wurlitzer" => Tipo::Wurlitzer,
        "orgao" => Tipo::Orgao,
        "livre" => Tipo::Livre,
        _ => return None,
    })
}

/// Uma nota do ensaio e o que ela testa.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Toque {
    /// começo e fim da tecla apertada, em segundos
    pub(crate) t: f64,
    pub(crate) solta: f64,
    pub(crate) nota: u8,
    pub(crate) forca: u8,
    pub(crate) caso: Caso,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Caso {
    /// notas dos ensaios de efeito (`crate::efeito`)
    Efeito,
    Marca,
    Forca,
    Faixa,
    /// solta cedo; segurada até o fim (para comparar)
    Curta,
    Longa,
    /// segurada, sem pedal: a referência dos pedais
    Segura,
    Sustain,
    SustainTarde,
    Meio(u8),
    Sostenuto,
    /// tecla tocada depois de prender a outra no sostenuto: não pode ficar presa
    Fora,
    SemSurdina,
    Surdina,
    Repetida,
    Timbre,
    Roda(u8),
    Expressao(u8),
}

pub struct Ensaio {
    pub eventos: Vec<(f64, Evento)>,
    pub dur: f64,
    pub(crate) toques: Vec<Toque>,
}

impl Ensaio {
    /// O ensaio com as partes pedidas (vazio = todas). Os tempos são múltiplos de 1 ms.
    pub fn novo(partes: &[&str]) -> Ensaio {
        let mut e = Ensaio { eventos: Vec::new(), dur: 0.0, toques: Vec::new() };
        let quer = |p: &str| partes.is_empty() || partes.contains(&p);
        let mut t = 1.0;
        for k in TECLAS_FORCA { e.toque(t, 0.5, k, 100, Caso::Marca); }
        t += 3.5;
        e.cala(t - 0.5);
        if quer("forca") {
            for k in TECLAS_FORCA {
                for v in FORCAS { e.toque(t, 0.5, k, v, Caso::Forca); t += 1.0; }
                t += 1.5;
            }
        }
        if quer("pedais") {
            const K: u8 = 55;
            e.toque(t, 1.5, K, 90, Caso::Segura);
            t += 3.0;
            for (caso, pisa) in [(Caso::Sustain, -0.1), (Caso::SustainTarde, 0.3)] {
                e.cc(t + pisa, 64, 127);
                e.toque(t, 0.5, K, 90, caso);
                e.cc(t + 1.5, 64, 0);
                t += 3.0;
            }
            for v in MEIO_PEDAL {
                e.cc(t - 0.1, 64, v);
                e.toque(t, 0.5, K, 90, Caso::Meio(v));
                e.cc(t + 1.5, 64, 0);
                t += 3.0;
            }
            e.toque(t, 0.5, K, 90, Caso::Sostenuto);
            e.cc(t + 0.3, 66, 127);
            e.toque(t + 1.5, 0.3, 72, 90, Caso::Fora);
            e.cc(t + 2.8, 66, 0);
            t += 4.5;
            e.toque(t, 0.6, 60, 80, Caso::SemSurdina);
            t += 2.0;
            e.cc(t - 0.2, 67, 127);
            e.toque(t, 0.6, 60, 80, Caso::Surdina);
            e.cc(t + 1.5, 67, 0);
            t += 2.5;
        }
        if quer("repetida") {
            for _ in 0..10 { e.toque(t, 0.1, 60, 90, Caso::Repetida); t += 0.15; }
            t += 2.0;
        }
        if quer("timbre") {
            for k in TECLAS_FORCA { e.toque(t, 6.0, k, 100, Caso::Timbre); t += 8.0; }
        }
        if quer("controles") {
            for v in [0, 127] {
                e.cc(t - 0.2, 1, v);
                e.toque(t, 1.5, 60, 100, Caso::Roda(v));
                t += 3.0;
            }
            e.cc(t - 1.0, 1, 0);
            for v in [127, 64, 0] {
                e.cc(t - 0.2, 11, v);
                e.toque(t, 0.6, 60, 100, Caso::Expressao(v));
                t += 2.0;
            }
            e.cc(t - 0.5, 11, 127);
        }
        // as duas que passam pelas teclas sem abafador ficam no fim: num som com laço que não cai, elas tocam para sempre
        if quer("soltura") {
            for k in TECLAS_SOLTURA {
                e.toque(t, 0.3, k, 90, Caso::Curta);
                t += 2.0;
                e.toque(t, 1.5, k, 90, Caso::Longa);
                t += 2.5;
                e.cala(t - 0.1);
            }
        }
        if quer("faixa") {
            for k in 21..=108 { e.toque(t, 0.3, k, 90, Caso::Faixa); t += 0.7; }
            t += 2.0;
            e.cala(t - 0.5);
        }
        e.eventos.sort_by(|a, b| a.0.total_cmp(&b.0));
        e.dur = t + 0.5;
        e
    }

    pub(crate) fn toque(&mut self, t: f64, dur: f64, nota: u8, forca: u8, caso: Caso) {
        self.eventos.push((t, Evento::On(nota, forca)));
        self.eventos.push((t + dur, Evento::Off(nota)));
        self.toques.push(Toque { t, solta: t + dur, nota, forca, caso });
    }

    fn cc(&mut self, t: f64, n: u8, v: u8) {
        self.eventos.push((t, Evento::Cc(n, v)));
    }

    /// "Cala tudo" do MIDI: uma nota sem abafador (ou com laço que não cai) não invade o teste seguinte.
    pub(crate) fn cala(&mut self, t: f64) {
        self.cc(t, 120, 0);
    }

    /// O ensaio dos efeitos (`crate::efeito`), que se toca duas vezes: sem e com o efeito.
    pub fn efeitos() -> Ensaio {
        let mut e = Ensaio { eventos: Vec::new(), dur: 37.0, toques: Vec::new() };
        for k in TECLAS_FORCA { e.toque(1.0, 0.5, k, 100, Caso::Marca); }
        e.cala(4.0);
        for k in crate::efeito::ACORDE {
            e.toque(crate::efeito::GOLPE, 0.12, k, 110, Caso::Efeito);
            e.toque(crate::efeito::LONGO, 9.0, k, 90, Caso::Efeito);
        }
        for (i, v) in crate::efeito::ESCADA_FORCAS.iter().enumerate() { e.toque(crate::efeito::ESCADA + i as f64, 0.8, 60, *v, Caso::Efeito); }
        e.eventos.sort_by(|a, b| a.0.total_cmp(&b.0));
        e
    }

    /// Arquivo MIDI de uma trilha, canal 1, 1 tique = 1 ms.
    pub fn midi(&self) -> Vec<u8> {
        let var = |mut n: u32, o: &mut Vec<u8>| {
            let mut b = vec![(n & 127) as u8];
            while n > 127 { n >>= 7; b.push((n & 127) as u8 | 128); }
            o.extend(b.iter().rev());
        };
        let mut trk = Vec::new();
        let mut ant = 0u32;
        for (t, ev) in &self.eventos {
            let ms = (t * 1000.0).round() as u32;
            let m = match *ev {
                Evento::On(k, v) => [0x90, k, v],
                Evento::Off(k) => [0x80, k, 0],
                Evento::Cc(n, v) => [0xB0, n, v],
                _ => continue,
            };
            var(ms - ant, &mut trk);
            trk.extend(m);
            ant = ms;
        }
        var(((self.dur * 1000.0) as u32).saturating_sub(ant), &mut trk);
        trk.extend([0xFF, 0x2F, 0]);
        // 500 tiques por tempo a 120 BPM (o andamento de um arquivo que não diz nenhum)
        let mut f = b"MThd\0\0\0\x06\0\0\0\x01\x01\xF4MTrk".to_vec();
        f.extend((trk.len() as u32).to_be_bytes());
        f.extend(trk);
        f
    }

    /// A mesma lista em JSON: [[segundos, 0 liga | 1 solta | 2 controle, nota ou número, valor], ...].
    pub fn json(&self) -> String {
        let l: Vec<String> = self.eventos.iter().filter_map(|(t, e)| match *e {
            Evento::On(k, v) => Some(format!("[{t:.3},0,{k},{v}]")),
            Evento::Off(k) => Some(format!("[{t:.3},1,{k},0]")),
            Evento::Cc(n, v) => Some(format!("[{t:.3},2,{n},{v}]")),
            _ => None,
        }).collect();
        format!("{{\"id\":\"ensaio\",\"dur\":{:.3},\"wav\":true,\"ev\":[{}]}}", self.dur, l.join(","))
    }
}

// ---------------- medidas ----------------

pub(crate) fn db(p: f64) -> f64 {
    (10.0 * p.max(1e-12).log10()).max(CHAO)
}

/// Nome da tecla com o Dó central = Dó 4 (60).
pub fn nome_tecla(k: u8) -> String {
    const N: [&str; 12] = ["Dó", "Dó#", "Ré", "Ré#", "Mi", "Fá", "Fá#", "Sol", "Sol#", "Lá", "Lá#", "Si"];
    format!("{} {}", N[k as usize % 12], k as i32 / 12 - 1)
}

/// A gravação, com o atraso entre o MIDI e o som já descontado.
pub(crate) struct Som<'a> {
    pub(crate) x: &'a [f32],
    pub(crate) atraso: f64,
}

impl Som<'_> {
    pub(crate) fn i(&self, t: f64) -> usize {
        (((t + self.atraso) * SR as f64).round().max(0.0) as usize).min(self.x.len() / 2)
    }
    /// volume (dBFS, média dos dois lados) entre dois instantes
    pub(crate) fn vol(&self, a: f64, b: f64) -> f64 {
        let v = &self.x[2 * self.i(a)..2 * self.i(b)];
        db(v.iter().map(|s| (*s as f64).powi(2)).sum::<f64>() / v.len().max(1) as f64)
    }
    /// espectro de potência (Hz por ponto, pontos) da janela que começa em `a`
    pub(crate) fn espectro(&self, a: f64, dur: f64, n: usize) -> (f64, Vec<f64>) {
        let (i, m) = (self.i(a), ((dur * SR as f64) as usize).min(n));
        let mut p = vec![0f64; n / 2];
        for c in 0..2 {
            let mut re: Vec<f32> = (0..n).map(|k| if k < m { self.x.get(2 * (i + k) + c).copied().unwrap_or(0.0) * (0.5 - 0.5 * (std::f32::consts::TAU * k as f32 / m as f32).cos()) } else { 0.0 }).collect();
            let mut im = vec![0f32; n];
            crate::synth_engines::fft(&mut re, &mut im, false);
            for k in 0..n / 2 { p[k] += (re[k] as f64).powi(2) + (im[k] as f64).powi(2); }
        }
        // meia potência por lado, janela de Hann (3/8) e as duas metades do espectro
        let g = 1.0 / (n as f64 * m.max(1) as f64 * 0.375);
        p.iter_mut().for_each(|v| *v *= g);
        (SR as f64 / n as f64, p)
    }
    fn brilho(&self, a: f64, dur: f64) -> f64 {
        let (hz, p) = self.espectro(a, dur, 16_384);
        let (s, c) = p.iter().enumerate().skip((30.0 / hz) as usize).fold((0.0, 0.0), |(s, c), (k, v)| (s + v, c + v * k as f64 * hz));
        if s > 1e-12 { c / s } else { 0.0 }
    }
    /// energia (dB) nos quatro primeiros harmônicos da tecla
    fn da_tecla(&self, k: u8, a: f64, dur: f64) -> f64 {
        let (hz, p) = self.espectro(a, dur, 16_384);
        let f0 = 440.0 * 2f64.powf((k as f64 - 69.0) / 12.0);
        db((1..=4).map(|h| {
            let (i, j) = ((h as f64 * f0 * 0.98 / hz) as usize, (h as f64 * f0 * 1.02 / hz) as usize + 1);
            p.get(i..=j.min(p.len() - 1)).map_or(0.0, |s| s.iter().sum::<f64>())
        }).sum())
    }
    /// afinação em cents contra o temperado, pelo harmônico mais forte dos quatro primeiros
    fn cents(&self, k: u8, a: f64, dur: f64) -> f64 {
        let n = 1 << 18;
        let (hz, p) = self.espectro(a, dur, n);
        let f0 = 440.0 * 2f64.powf((k as f64 - 69.0) / 12.0);
        let mut m = (0.0, 0.0);
        for h in 1..=4 {
            let h = h as f64;
            for i in (h * f0 * 0.965 / hz) as usize..=(h * f0 * 1.035 / hz) as usize {
                // um harmônico de cima só vale se for bem mais forte (os do piano são um pouco altos)
                let q = p.get(i).copied().unwrap_or(0.0) / if h > 1.0 { 4.0 } else { 1.0 };
                if q > m.0 { m = (q, 1200.0 * (i as f64 * hz / (h * f0)).log2()); }
            }
        }
        m.1
    }
    /// ms depois de `t` até ficar `queda` dB abaixo de `de` (None = não caiu até `fim`)
    fn cala(&self, t: f64, fim: f64, de: f64, queda: f64) -> Option<f64> {
        let mut a = t;
        while a + 0.02 <= fim {
            if self.vol(a, a + 0.02) < de - queda { return Some((a - t + 0.01) * 1000.0); }
            a += 0.005;
        }
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pedal {
    Funciona,
    NaoFaz,
    /// age, mas não solta (ou prende o que não devia)
    Prende,
}

#[derive(Clone, Debug)]
pub struct Soltura {
    pub nota: u8,
    /// ms até cair 20 dB depois de soltar (None = não caiu em 1,6 s)
    pub ms20: Option<f64>,
    /// None = a nota morre sozinha tão rápido que não dá para saber
    pub abafa: Option<bool>,
}

#[derive(Clone, Debug)]
pub struct Timbre {
    pub nota: u8,
    pub ataque_ms: f64,
    pub brilho: f64,
    /// dB por segundo entre 0,5 e 2 s, e entre 2 e 6 s
    pub queda: [f64; 2],
    /// 1/3 de oitava, de 40 Hz para cima, em dB do total
    pub bandas: Vec<f64>,
    /// lados contra o meio (dB): quanto mais alto, mais largo
    pub largura: f64,
}

#[derive(Default, Clone, Debug)]
pub struct Medidas {
    pub nome: String,
    pub atraso_ms: f64,
    pub fundo: f64,
    /// (tecla, [(força, volume dBFS, brilho Hz)])
    pub forca: Vec<(u8, Vec<(u8, f64, f64)>)>,
    /// (tecla, soa?, volume, cents)
    pub faixa: Vec<(u8, bool, f64, f64)>,
    pub soltura: Vec<Soltura>,
    pub sustain: Option<Pedal>,
    pub sustain_tarde: Option<Pedal>,
    /// (posição do pedal, dB abaixo da tecla segurada, até 40)
    pub meio: Vec<(u8, f64)>,
    pub sostenuto: Option<Pedal>,
    /// una corda: (mudança de volume em dB, mudança de brilho em %)
    pub surdina: Option<(f64, f64)>,
    pub repetida: Vec<f64>,
    pub timbre: Vec<Timbre>,
    /// mudança do som com a roda no máximo (dB na banda de 1/3 de oitava que mais mudou)
    pub roda: Option<f64>,
    /// volume com o pedal de expressão na metade e no zero, contra o do máximo
    pub expressao: Option<(f64, f64)>,
}

/// Acha o começo pela marca (três teclas em 1,0 s): o som passa de -30 dB do pico dela.
pub(crate) fn alinhar<'a>(nome: &str, x: &'a [f32]) -> Result<Som<'a>, String> {
    if x.len() < 5 * SR { return Err(format!("{nome}: a gravação é curta demais")); }
    let q = |a: f64, b: f64| &x[2 * (a * SR as f64) as usize..2 * (b * SR as f64) as usize];
    let pico = |v: &[f32]| v.iter().fold(0f32, |m, s| m.max(s.abs()));
    let (p, fundo) = (pico(q(1.0, 2.0)), pico(q(0.0, 0.9)));
    if p < 1e-4 || p < fundo * 3.0 { return Err(format!("{nome}: não achei a nota do começo (a gravação está muda ou não começa junto com o MIDI)")); }
    let lim = (p * 0.0316).max(fundo * 1.5);
    let ini = q(0.95, 2.0).iter().position(|s| s.abs() > lim).unwrap_or(0) / 2;
    Ok(Som { x, atraso: ini as f64 / SR as f64 - 0.05 })
}

/// Mede uma gravação do ensaio (estéreo intercalado, 48 kHz). Erro se não achar o começo.
pub fn medir(nome: &str, x: &[f32], e: &Ensaio) -> Result<Medidas, String> {
    if x.iter().any(|v| !v.is_finite()) { return Err(format!("{nome}: a gravação tem NaN ou infinito")); }
    if (x.len() / 2) as f64 / (SR as f64) < e.dur - 1.0 {
        return Err(format!("{nome}: a gravação tem {:.1} s e o ensaio, {:.1} s (as partes são as mesmas?)", (x.len() / 2) as f64 / SR as f64, e.dur));
    }
    let q = |a: f64, b: f64| &x[2 * (a * SR as f64) as usize..2 * (b * SR as f64) as usize];
    let s = alinhar(nome, x)?;
    let mut m = Medidas { nome: nome.into(), atraso_ms: s.atraso * 1000.0, fundo: db(q(0.0, 0.9).iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / q(0.0, 0.9).len() as f64), ..Default::default() };
    let acha = |c: Caso| e.toques.iter().find(|t| t.caso == c);

    for t in e.toques.iter().filter(|t| t.caso == Caso::Forca) {
        if m.forca.last().is_none_or(|l| l.0 != t.nota) { m.forca.push((t.nota, Vec::new())); }
        m.forca.last_mut().unwrap().1.push((t.forca, s.vol(t.t, t.t + 0.45), s.brilho(t.t, 0.34)));
    }
    let faixa: Vec<_> = e.toques.iter().filter(|t| t.caso == Caso::Faixa).collect();
    if !faixa.is_empty() {
        // soa = o volume sobe ou aparece a altura da tecla (a de antes pode continuar soando sem abafador)
        let v: Vec<_> = faixa.iter().map(|t| {
            let vol = s.vol(t.t, t.t + 0.25);
            let sobe = vol - s.vol(t.t - 0.06, t.t - 0.005) > 3.0;
            let aparece = s.da_tecla(t.nota, t.t, 0.29) - s.da_tecla(t.nota, t.t - 0.3, 0.29) > 10.0;
            (t.nota, vol, sobe || aparece)
        }).collect();
        let mut o: Vec<f64> = v.iter().filter(|q| q.2).map(|q| q.1).collect();
        o.sort_by(f64::total_cmp);
        let meio = o.get(o.len() / 2).copied().unwrap_or(CHAO);
        m.faixa = v.iter().zip(&faixa).map(|(q, t)| {
            let soa = q.2 && q.1 > (meio - 45.0).max(m.fundo + 6.0);
            (q.0, soa, q.1, if soa { s.cents(q.0, t.t + 0.04, 0.25) } else { 0.0 })
        }).collect();
    }
    for w in e.toques.windows(2).filter(|w| w[0].caso == Caso::Curta) {
        let (c, l) = (&w[0], &w[1]);
        let de = s.vol(c.solta - 0.04, c.solta);
        // a curta depois de solta contra a longa ainda segurada, no mesmo instante da nota
        // só na altura da tecla: a de antes pode continuar soando
        let j = |t: &Toque, a: f64| s.da_tecla(t.nota, t.t + a, 0.2);
        let (cj, lj) = (j(c, 0.75), j(l, 0.75));
        // a longa já caiu demais ou se confunde com o fundo: não dá para saber
        let sabe = lj > j(l, 0.1) - 45.0 && lj > m.fundo + 12.0 && de > -90.0;
        m.soltura.push(Soltura { nota: c.nota, ms20: if de > -90.0 { s.cala(c.solta, c.t + 1.9, de, 20.0) } else { None }, abafa: sabe.then_some(lj - cj > 6.0) });
    }
    if let Some(seg) = acha(Caso::Segura) {
        let j = |t: &Toque, a: f64| s.vol(t.t + a, t.t + a + 0.3);
        // quanto a nota perde depois de solta, contra o que perde segurada (cada batida pode sair um pouco diferente)
        let cai = |t: &Toque| s.vol(t.t + 0.3, t.t + 0.48) - j(t, 1.1);
        let perde = |t: &Toque| cai(t) - cai(seg);
        let solto = |t: &Toque| if perde(t) > 10.0 { Pedal::NaoFaz } else if j(t, 1.1) - j(t, 2.2) < 15.0 { Pedal::Prende } else { Pedal::Funciona };
        m.sustain = acha(Caso::Sustain).map(solto);
        m.sustain_tarde = acha(Caso::SustainTarde).map(solto);
        m.meio = e.toques.iter().filter_map(|t| if let Caso::Meio(v) = t.caso { Some((v, perde(t).clamp(0.0, 40.0))) } else { None }).collect();
        if let (Some(p), Some(f)) = (acha(Caso::Sostenuto), acha(Caso::Fora)) {
            // a de fora: a altura dela tem de sumir depois de solta; a presa, só quando o pedal sobe
            let fora = s.da_tecla(72, f.t, 0.28) - s.da_tecla(72, f.t + 0.9, 0.28) < 15.0;
            let presa = perde(p) < 10.0;
            let sobra = presa && s.da_tecla(p.nota, p.t + 1.1, 0.3) - s.da_tecla(p.nota, p.t + 3.7, 0.3) < 15.0;
            m.sostenuto = Some(if !presa { Pedal::NaoFaz } else if fora || sobra { Pedal::Prende } else { Pedal::Funciona });
        }
        if let (Some(a), Some(b)) = (acha(Caso::SemSurdina), acha(Caso::Surdina)) {
            let (ba, bb) = (s.brilho(a.t, 0.34), s.brilho(b.t, 0.34));
            m.surdina = Some((s.vol(b.t, b.t + 0.5) - s.vol(a.t, a.t + 0.5), if ba > 0.0 { 100.0 * (bb / ba - 1.0) } else { 0.0 }));
        }
    }
    m.repetida = e.toques.iter().filter(|t| t.caso == Caso::Repetida).map(|t| s.vol(t.t, t.t + 0.1)).collect();
    for t in e.toques.iter().filter(|t| t.caso == Caso::Timbre) {
        let env: Vec<f64> = (0..500).map(|i| s.vol(t.t + i as f64 * 0.001 - 0.002, t.t + i as f64 * 0.001 + 0.002)).collect();
        let mx = env.iter().copied().fold(CHAO, f64::max);
        let (a, b) = (env.iter().position(|v| *v > mx - 20.0).unwrap_or(0), env.iter().position(|v| *v > mx - 1.0).unwrap_or(0));
        let v = |a: f64| s.vol(t.t + a - 0.15, t.t + a + 0.15);
        let (hz, p) = s.espectro(t.t + 0.05, 1.3, 1 << 16);
        let tot = p.iter().sum::<f64>().max(1e-12);
        let bandas = (0..27).map(|i| {
            let c = 40.0 * 2f64.powf(i as f64 / 3.0);
            let (lo, hi) = ((c * 0.8909 / hz) as usize, (c * 1.1225 / hz) as usize);
            (10.0 * (p[lo..hi].iter().sum::<f64>() / tot).max(1e-10).log10()).max(-80.0)
        }).collect();
        let (mut em, mut es) = (0f64, 0f64);
        for q in x[2 * s.i(t.t)..2 * s.i(t.t + 1.5)].chunks_exact(2) {
            em += (q[0] as f64 + q[1] as f64).powi(2);
            es += (q[0] as f64 - q[1] as f64).powi(2);
        }
        m.timbre.push(Timbre { nota: t.nota, ataque_ms: b.saturating_sub(a) as f64, brilho: s.brilho(t.t + 0.05, 0.34), queda: [(v(2.0) - v(0.5)) / 1.5, (v(5.8) - v(2.0)) / 3.8], bandas, largura: (10.0 * (es.max(1e-9) / em.max(1e-9)).log10()).clamp(-60.0, 60.0) });
    }
    if let (Some(a), Some(b)) = (acha(Caso::Roda(0)), acha(Caso::Roda(127))) {
        let (pa, pb) = (tercos(&s, a.t), tercos(&s, b.t));
        let topo = pa.iter().chain(&pb).copied().fold(CHAO, f64::max);
        m.roda = Some(pa.iter().zip(&pb).filter(|(p, q)| p.max(**q) > topo - 40.0).map(|(p, q)| (p - q).abs()).fold(0.0, f64::max));
    }
    if let (Some(a), Some(b), Some(c)) = (acha(Caso::Expressao(127)), acha(Caso::Expressao(64)), acha(Caso::Expressao(0))) {
        let v = |t: &Toque| s.vol(t.t, t.t + 0.5);
        m.expressao = Some((v(b) - v(a), v(c) - v(a)));
    }
    Ok(m)
}

/// 1/3 de oitava (dBFS) de 1,2 s de uma nota
fn tercos(s: &Som, t: f64) -> Vec<f64> {
    let (hz, p) = s.espectro(t + 0.1, 1.2, 1 << 16);
    (0..27).map(|i| { let c = 40.0 * 2f64.powf(i as f64 / 3.0); db(p[(c * 0.8909 / hz) as usize..(c * 1.1225 / hz) as usize].iter().sum()) }).collect()
}

impl Medidas {
    /// Expoente da curva de força entre 40 e 127 (2 = o volume segue o quadrado da força).
    pub fn expoente(&self) -> Option<f64> {
        let pts: Vec<(f64, f64)> = self.forca.iter().flat_map(|(_, v)| {
            let topo = v.last().map_or(0.0, |q| q.1);
            v.iter().filter(|q| q.0 >= 40).map(move |q| (20.0 * (q.0 as f64 / 127.0).log10(), q.1 - topo)).collect::<Vec<_>>()
        }).collect();
        let sxx: f64 = pts.iter().map(|p| p.0 * p.0).sum();
        (sxx > 0.0).then(|| pts.iter().map(|p| p.0 * p.1).sum::<f64>() / sxx)
    }
    /// (primeira, última) tecla que soa
    pub fn extremos(&self) -> Option<(u8, u8)> {
        let s: Vec<u8> = self.faixa.iter().filter(|q| q.1).map(|q| q.0).collect();
        Some((*s.first()?, *s.last()?))
    }
    fn livres(&self) -> Vec<u8> {
        self.soltura.iter().filter(|q| q.abafa == Some(false)).map(|q| q.nota).collect()
    }
}

// ---------------- aprovação ----------------

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Nota {
    Aprovado,
    /// diferente do esperado, mas pode ser do próprio som: ouvir
    Ouvir,
    Reprovado,
    Info,
}

pub struct Item {
    pub teste: &'static str,
    pub nota: Nota,
    pub texto: String,
}

fn teclas(v: &[u8]) -> String {
    // junta as seguidas da lista: "Fá 6 a Dó 8"
    match v {
        [] => "nenhuma".into(),
        [a] => nome_tecla(*a),
        [a, .., b] if v.len() > 3 => format!("{} teclas entre {} e {}", v.len(), nome_tecla(*a), nome_tecla(*b)),
        _ => v.iter().map(|k| nome_tecla(*k)).collect::<Vec<_>>().join(", "),
    }
}

/// Confere um som sozinho contra o que se espera do tipo dele.
pub fn conferir(m: &Medidas, tipo: Tipo) -> Vec<Item> {
    use Nota::*;
    let mut r: Vec<Item> = Vec::new();
    let mut diz = |teste, nota, texto: String| r.push(Item { teste, nota, texto });
    if !m.forca.is_empty() {
        let (mut desce, mut salto) = ((0.0f64, String::new()), (0.0f64, String::new()));
        let mut faixa = 0f64;
        let mut primeira = 127;
        for (k, v) in &m.forca {
            for w in v.windows(2) {
                let d = w[1].1 - w[0].1;
                let onde = || format!("{} entre as forças {} e {}", nome_tecla(*k), w[0].0, w[1].0);
                if w[0].1 > m.fundo + 10.0 && -d > desce.0 { desce = (-d, onde()); }
                // embaixo a curva é mesmo íngreme: só conta da força 32 para cima
                if w[0].0 >= 32 && d > salto.0 { salto = (d, onde()); }
            }
            let (a, b) = (v.iter().find(|q| q.0 == 32).map_or(0.0, |q| q.1), v.last().map_or(0.0, |q| q.1));
            faixa = faixa.max(b - a);
            primeira = primeira.min(v.iter().find(|q| q.1 > (b - 60.0).max(m.fundo + 10.0)).map_or(127, |q| q.0));
        }
        let base = format!("da força 32 à 127 o volume sobe {faixa:.1} dB; a primeira força que soa é a {primeira}; expoente da curva {:.1}", m.expoente().unwrap_or(0.0));
        if tipo == Tipo::Orgao {
            diz("Força", if faixa > 2.0 { Ouvir } else { Aprovado }, base);
        } else if faixa < 1.0 {
            diz("Força", if tipo == Tipo::Livre { Info } else { Reprovado }, format!("a força não muda o volume ({base})"));
        } else if desce.0 > 2.0 {
            diz("Força", Ouvir, format!("mais força toca {:.1} dB mais baixo em {}; {base}", desce.0, desce.1));
        } else if salto.0 > 6.0 {
            diz("Força", Ouvir, format!("salto de {:.1} dB em {}; {base}", salto.0, salto.1));
        } else {
            diz("Força", Aprovado, base);
        }
    }
    if !m.faixa.is_empty() {
        match m.extremos() {
            None => diz("Faixa de teclas", Reprovado, "nenhuma tecla soou".into()),
            Some((a, b)) => {
                let mudas: Vec<u8> = m.faixa.iter().filter(|q| q.0 > a && q.0 < b && !q.1).map(|q| q.0).collect();
                let base = format!("soa de {} a {}", nome_tecla(a), nome_tecla(b));
                if mudas.is_empty() { diz("Faixa de teclas", Aprovado, base) } else { diz("Faixa de teclas", Reprovado, format!("{base}, mas há teclas mudas no meio: {}", teclas(&mudas))) }
                let s: Vec<_> = m.faixa.iter().filter(|q| q.1).collect();
                let pior = s.windows(2).map(|w| (w[1].2 - w[0].2, w[1].0)).max_by(|a, b| a.0.abs().total_cmp(&b.0.abs())).unwrap_or((0.0, a));
                diz("Volume entre as teclas", if pior.0.abs() > 6.0 { Ouvir } else { Aprovado }, format!("maior degrau de uma tecla para a vizinha: {:+.1} dB em {}", pior.0, nome_tecla(pior.1)));
                // só no meio do teclado: o piano estica as pontas de propósito
                let fora: Vec<u8> = s.iter().filter(|q| (48..=84).contains(&q.0) && q.3.abs() > 15.0).map(|q| q.0).collect();
                diz("Afinação", if fora.is_empty() { Aprovado } else { Ouvir }, if fora.is_empty() { "dentro de 15 cents entre Dó 3 e Dó 6".into() } else { format!("mais de 15 cents fora em {}", teclas(&fora)) });
            }
        }
    }
    if !m.soltura.is_empty() {
        let livres = m.livres();
        // a primeira tecla sem abafador: Fá 6 no piano de cauda, Sol# 6 na Wurlitzer
        let (livre_de, nome_livre) = match tipo { Tipo::Wurlitzer => (92, "Sol# 6"), _ => (89, "Fá 6") };
        let graves: Vec<u8> = livres.iter().copied().filter(|k| *k < livre_de).collect();
        let presas: Vec<u8> = m.soltura.iter().filter(|q| q.nota >= livre_de && q.abafa == Some(true)).map(|q| q.nota).collect();
        let mut t: Vec<f64> = m.soltura.iter().filter(|q| q.nota < livre_de).filter_map(|q| q.ms20).collect();
        t.sort_by(f64::total_cmp);
        let tempo = t.get(t.len() / 2).map_or(String::new(), |v| format!("; cai 20 dB em {v:.0} ms (tecla do meio)"));
        let (n, txt) = match tipo {
            Tipo::Livre => (Info, if livres.is_empty() { "toda tecla cala ao soltar".into() } else { format!("continuam soando depois de soltar: {}", teclas(&livres)) }),
            Tipo::Acustico if !graves.is_empty() => (Reprovado, format!("abaixo do Fá 6 deviam calar e continuam soando: {}", teclas(&graves))),
            Tipo::Acustico if !presas.is_empty() => (Reprovado, format!("do Fá 6 para cima não há abafador num piano, mas calam ao soltar: {}", teclas(&presas))),
            Tipo::Acustico => (Aprovado, "cala até o Mi 6 e soa livre do Fá 6 para cima".into()),
            Tipo::Cp if !graves.is_empty() => (Reprovado, format!("abaixo do Fá 6 deviam calar e continuam soando: {}", teclas(&graves))),
            Tipo::Cp if !presas.is_empty() => (Reprovado, format!("do Fá 6 para cima o CP não tem abafador, mas calam ao soltar: {}", teclas(&presas))),
            Tipo::Cp => (Aprovado, "cala até o Mi 6 e soa livre do Fá 6 para cima".into()),
            Tipo::Wurlitzer if !graves.is_empty() => (Reprovado, format!("abaixo do {nome_livre} deviam calar e continuam soando: {}", teclas(&graves))),
            Tipo::Wurlitzer if !presas.is_empty() => (Reprovado, format!("as cinco de cima da Wurlitzer não têm abafador, mas calam ao soltar: {}", teclas(&presas))),
            Tipo::Wurlitzer => (Aprovado, "cala até o Sol 6 e soa livre do Sol# 6 para cima".into()),
            _ if !livres.is_empty() => (Reprovado, format!("deviam calar ao soltar e continuam soando: {}", teclas(&livres))),
            _ => (Aprovado, "toda tecla cala ao soltar".into()),
        };
        diz("Soltura das teclas", n, txt + &tempo);
    }
    let pedal = |p: Pedal| match p { Pedal::Funciona => "funciona", Pedal::NaoFaz => "não faz nada", Pedal::Prende => "a nota fica presa" };
    if let (Some(a), Some(b)) = (m.sustain, m.sustain_tarde) {
        let ok = a == Pedal::Funciona && b == Pedal::Funciona;
        // órgão sem sustain é normal; nota presa, não
        let falta = tipo == Tipo::Orgao && a == Pedal::NaoFaz && b == Pedal::NaoFaz;
        diz("Pedal de sustain", if ok { Aprovado } else if falta { Info } else { Reprovado }, if a == b { pedal(a).into() } else { format!("pisado antes da nota: {}; pisado com a nota soando: {}", pedal(a), pedal(b)) });
        let (mn, mx) = m.meio.iter().fold((f64::MAX, 0f64), |(a, b), q| (a.min(q.1), b.max(q.1)));
        let entre: Vec<String> = m.meio.iter().filter(|q| q.1 > mn + 5.0 && q.1 < mx - 5.0).map(|q| q.0.to_string()).collect();
        diz("Meio pedal", Info, if entre.is_empty() { let liga = m.meio.iter().find(|q| q.1 < 10.0).map_or("nunca".into(), |q| format!("em {} (de 127)", q.0)); format!("só liga e desliga; liga {liga}") } else { format!("abafa aos poucos nas posições {}", entre.join(", ")) });
    }
    let so_acustico = |ok: bool| if ok { Aprovado } else if tipo == Tipo::Acustico { Reprovado } else { Info };
    if let Some(p) = m.sostenuto {
        diz("Pedal do meio (sostenuto)", if p == Pedal::Prende { Reprovado } else { so_acustico(p == Pedal::Funciona) }, if p == Pedal::Prende { "prende notas que não devia, ou não solta".into() } else { pedal(p).into() });
    }
    if let Some((v, b)) = m.surdina {
        let faz = v < -0.7 || b < -4.0;
        diz("Pedal da esquerda (una corda)", so_acustico(faz), if faz { format!("funciona: {v:+.1} dB e brilho {b:+.0}%") } else { "não faz nada".into() });
    }
    if let Some(&p) = m.repetida.first() {
        let menor = m.repetida.iter().copied().fold(f64::MAX, f64::min);
        diz("Nota repetida", if menor < p - 6.0 { Ouvir } else { Aprovado }, format!("a mais fraca das dez sai {:.1} dB abaixo da primeira", p - menor));
    }
    for t in &m.timbre {
        diz("Timbre", Info, format!("{}: ataque {:.0} ms, brilho {:.0} Hz, queda {:.1} e depois {:.1} dB/s, {}", nome_tecla(t.nota), t.ataque_ms, t.brilho, t.queda[0], t.queda[1], if t.largura < -50.0 { "mono".into() } else { format!("largura {:.0} dB", t.largura) }));
    }
    if let Some(d) = m.roda { diz("Roda de modulação", Info, if d > 1.0 { format!("muda o som em até {d:.0} dB") } else { "não faz nada".into() }); }
    if let Some((a, b)) = m.expressao { diz("Pedal de expressão", Info, if b < -3.0 { format!("na metade {a:+.1} dB, no zero {b:+.1} dB") } else { "não muda o volume".into() }); }
    r
}

/// Compara um som com a referência: quanto falta para ficar igual.
pub fn comparar(a: &Medidas, b: &Medidas) -> Vec<Item> {
    use Nota::*;
    let mut r: Vec<Item> = Vec::new();
    let mut diz = |teste, nota, texto: String| r.push(Item { teste, nota, texto });
    let grau = |v: f64, bom: f64, ruim: f64| if v <= bom { Aprovado } else if v <= ruim { Ouvir } else { Reprovado };
    // mesma lista de testes nos dois (as partes são as do mesmo ensaio)
    let pares: Vec<(u8, u8, f64)> = a.forca.iter().zip(&b.forca).flat_map(|(p, q)| p.1.iter().zip(&q.1).map(|(x, y)| (p.0, x.0, y.1 - x.1)).collect::<Vec<_>>()).filter(|q| q.1 >= 16).collect();
    if !pares.is_empty() {
        let med = mediana(pares.iter().map(|q| q.2));
        diz("Volume", grau(med.abs(), 1.0, 3.0), format!("{med:+.1} dB em relação à referência"));
        let p = pares.iter().max_by(|x, y| (x.2 - med).abs().total_cmp(&(y.2 - med).abs())).unwrap();
        diz("Sensibilidade à força", grau((p.2 - med).abs(), 2.0, 4.0), format!("tirando o volume, a maior diferença é {:+.1} dB em {} na força {} (expoente {:.1}, na referência {:.1})", p.2 - med, nome_tecla(p.0), p.1, b.expoente().unwrap_or(0.0), a.expoente().unwrap_or(0.0)));
    }
    if let (Some(p), Some(q)) = (a.extremos(), b.extremos()) {
        let dif: Vec<u8> = a.faixa.iter().zip(&b.faixa).filter(|(x, y)| x.1 != y.1).map(|(x, _)| x.0).collect();
        diz("Faixa de teclas", if dif.is_empty() { Aprovado } else { Reprovado }, format!("{} a {}, na referência {} a {}{}", nome_tecla(q.0), nome_tecla(q.1), nome_tecla(p.0), nome_tecla(p.1), if dif.is_empty() { String::new() } else { format!("; diferem: {}", teclas(&dif)) }));
        let v: Vec<(u8, f64, f64)> = a.faixa.iter().zip(&b.faixa).filter(|(x, y)| x.1 && y.1).map(|(x, y)| (x.0, y.2 - x.2, y.3 - x.3)).collect();
        if !v.is_empty() {
            let med = mediana(v.iter().map(|q| q.1));
            let p = v.iter().max_by(|x, y| (x.1 - med).abs().total_cmp(&(y.1 - med).abs())).unwrap();
            diz("Volume entre as teclas", grau((p.1 - med).abs(), 2.0, 4.0), format!("tirando o volume, a maior diferença é {:+.1} dB em {}", p.1 - med, nome_tecla(p.0)));
            // no grave a janela é curta demais para poucos cents
            if let Some(p) = v.iter().filter(|q| q.0 >= 48).max_by(|x, y| x.2.abs().total_cmp(&y.2.abs())) { diz("Afinação", grau(p.2.abs(), 6.0, 15.0), format!("maior diferença {:+.0} cents em {}", p.2, nome_tecla(p.0))); }
        }
    }
    if !a.soltura.is_empty() {
        let dif: Vec<u8> = a.soltura.iter().zip(&b.soltura).filter(|(x, y)| x.abafa.is_some() && y.abafa.is_some() && x.abafa != y.abafa).map(|(x, _)| x.nota).collect();
        let (la, lb) = (a.livres(), b.livres());
        diz("Teclas sem abafador", if dif.is_empty() { Aprovado } else { Reprovado }, if dif.is_empty() { format!("iguais à referência ({})", teclas(&la)) } else { format!("{}, na referência {}", teclas(&lb), teclas(&la)) });
        let raz: Vec<(u8, f64, f64)> = a.soltura.iter().zip(&b.soltura).filter(|(x, y)| x.abafa == Some(true) && y.abafa == Some(true)).filter_map(|(x, y)| Some((x.nota, x.ms20?, y.ms20?))).collect();
        if let Some(p) = raz.iter().max_by(|x, y| (x.2 - x.1).abs().total_cmp(&(y.2 - y.1).abs())) {
            diz("Tempo de soltura", grau((p.2 - p.1).abs(), 30.0, 100.0), format!("maior diferença em {}: cai 20 dB em {:.0} ms, na referência em {:.0} ms", nome_tecla(p.0), p.2, p.1));
        }
    }
    let ped = |p: Option<Pedal>| match p { Some(Pedal::Funciona) => "funciona", Some(Pedal::NaoFaz) => "não faz nada", Some(Pedal::Prende) => "prende", None => "" };
    for (nome, p, q) in [("Pedal de sustain", a.sustain, b.sustain), ("Sustain pisado com a nota soando", a.sustain_tarde, b.sustain_tarde), ("Pedal do meio (sostenuto)", a.sostenuto, b.sostenuto)] {
        if p.is_some() && q.is_some() { diz(nome, if p == q { Aprovado } else { Reprovado }, format!("{}, na referência {}", ped(q), ped(p))); }
    }
    if let Some(p) = a.meio.iter().zip(&b.meio).map(|(x, y)| (x.0, x.1, y.1)).max_by(|x, y| (x.2 - x.1).abs().total_cmp(&(y.2 - y.1).abs())) {
        diz("Meio pedal", grau((p.2 - p.1).abs(), 4.0, 10.0), format!("maior diferença na posição {}: a nota fica {:.0} dB abaixo da segurada, na referência {:.0} dB", p.0, p.2, p.1));
    }
    if let (Some(p), Some(q)) = (a.surdina, b.surdina) { diz("Pedal da esquerda (una corda)", grau((q.0 - p.0).abs().max((q.1 - p.1).abs() / 10.0), 1.0, 3.0), format!("{:+.1} dB e brilho {:+.0}%, na referência {:+.1} dB e {:+.0}%", q.0, q.1, p.0, p.1)); }
    for (p, q) in a.timbre.iter().zip(&b.timbre) {
        let k = nome_tecla(p.nota);
        let mut d = (0f64, 0usize);
        for i in 0..p.bandas.len() { if p.bandas[i].max(q.bandas[i]) > -35.0 && (q.bandas[i] - p.bandas[i]).abs() > d.0.abs() { d = (q.bandas[i] - p.bandas[i], i); } }
        let largo = |v: f64| v.max(-30.0);
        let l = q.largura - p.largura;
        diz("Timbre", grau(d.0.abs().max((largo(q.largura) - largo(p.largura)).abs() / 1.5), 3.0, 6.0), format!("{k}: maior diferença {:+.1} dB em {:.0} Hz, ataque {:.0} ms (referência {:.0}), largura {l:+.0} dB", d.0, 40.0 * 2f64.powf(d.1 as f64 / 3.0), q.ataque_ms, p.ataque_ms));
        let pior = (0..2).map(|i| (q.queda[i] - p.queda[i]).abs()).fold(0.0, f64::max);
        diz("Queda da nota", grau(pior, 1.0, 3.0), format!("{k}: {:.1} e depois {:.1} dB/s, na referência {:.1} e {:.1}", q.queda[0], q.queda[1], p.queda[0], p.queda[1]));
    }
    if let (Some(p), Some(q)) = (a.expressao, b.expressao) { diz("Pedal de expressão", grau((p.0 - q.0).abs(), 1.5, 4.0), format!("na metade {:+.1} dB, na referência {:+.1} dB", q.0, p.0)); }
    r
}

pub(crate) fn mediana(v: impl Iterator<Item = f64>) -> f64 {
    let mut v: Vec<f64> = v.collect();
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(0.0)
}

// ---------------- saídas ----------------

pub fn palavra(n: Nota) -> &'static str {
    match n { Nota::Aprovado => "APROVADO", Nota::Ouvir => "OUVIR", Nota::Reprovado => "REPROVADO", Nota::Info => "info" }
}

fn resumo(v: &[Item]) -> String {
    let c = |n: Nota| v.iter().filter(|i| i.nota == n).count();
    format!("{} de {} aprovados, {} para ouvir, {} reprovados", c(Nota::Aprovado), v.len() - c(Nota::Info), c(Nota::Ouvir), c(Nota::Reprovado))
}

/// Os grupos do relatório: cada som sozinho e, com mais de um, cada um contra o primeiro.
pub fn grupos(ms: &[Medidas], tipo: Tipo) -> Vec<(String, Vec<Item>)> {
    let mut g: Vec<_> = ms.iter().skip(1).map(|m| (format!("{} comparado com {}", m.nome, ms[0].nome), comparar(&ms[0], m))).collect();
    g.extend(ms.iter().map(|m| (format!("{} sozinho", m.nome), conferir(m, tipo))));
    g
}

pub fn reprovados(g: &[(String, Vec<Item>)]) -> usize {
    g.iter().flat_map(|x| &x.1).filter(|i| i.nota == Nota::Reprovado).count()
}

pub fn texto(g: &[(String, Vec<Item>)]) -> String {
    let mut t = String::new();
    for (n, v) in g {
        let _ = writeln!(t, "## {n}\n\n{}.\n\n| teste | resultado | medido |\n|---|---|---|", resumo(v));
        for i in v { let _ = writeln!(t, "| {} | {} | {} |", i.teste, palavra(i.nota), i.texto.replace('|', "/")); }
        t.push('\n');
    }
    t
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() { match c { '"' | '\\' => { o.push('\\'); o.push(c) } '<' => o.push_str("\\u003c"), c if c < ' ' => o.push(' '), c => o.push(c) } }
    o
}

/// Tudo que foi medido, para outros programas (e para a página).
pub fn json(ms: &[Medidas], g: &[(String, Vec<Item>)]) -> String {
    let op = |v: Option<f64>| v.map_or("null".to_string(), |x| format!("{x:.1}"));
    let lista = |v: Vec<String>| format!("[{}]", v.join(","));
    let sons = ms.iter().map(|m| format!(
        "{{\"nome\":\"{}\",\"atraso_ms\":{:.1},\"fundo\":{:.1},\"expoente\":{},\"forca\":{},\"faixa\":{},\"soltura\":{},\"meio\":{},\"timbre\":{},\"repetida\":{}}}",
        esc(&m.nome), m.atraso_ms, m.fundo, op(m.expoente()),
        lista(m.forca.iter().map(|(k, v)| format!("{{\"nota\":{k},\"pontos\":{}}}", lista(v.iter().map(|q| format!("[{},{:.1},{:.0}]", q.0, q.1, q.2)).collect()))).collect()),
        lista(m.faixa.iter().map(|q| format!("[{},{},{:.1},{:.1}]", q.0, q.1, q.2, q.3)).collect()),
        lista(m.soltura.iter().map(|q| format!("[{},{},{}]", q.nota, op(q.ms20), q.abafa.map_or("null".into(), |b| b.to_string()))).collect()),
        lista(m.meio.iter().map(|q| format!("[{},{:.1}]", q.0, q.1)).collect()),
        lista(m.timbre.iter().map(|t| format!("{{\"nota\":{},\"ataque_ms\":{:.0},\"brilho\":{:.0},\"queda\":[{:.1},{:.1}],\"largura\":{:.1},\"bandas\":{}}}", t.nota, t.ataque_ms, t.brilho, t.queda[0], t.queda[1], t.largura, lista(t.bandas.iter().map(|b| format!("{b:.1}")).collect()))).collect()),
        lista(m.repetida.iter().map(|q| format!("{q:.1}")).collect()),
    )).collect();
    let gs = g.iter().map(|(n, v)| format!("{{\"nome\":\"{}\",\"resumo\":\"{}\",\"itens\":{}}}", esc(n), resumo(v), lista(v.iter().map(|i| format!("[\"{}\",\"{}\",\"{}\"]", i.teste, palavra(i.nota), esc(&i.texto))).collect()))).collect();
    format!("{{\"sons\":{},\"grupos\":{}}}", lista(sons), lista(gs))
}

/// A página: a lista do que passou e os gráficos, num arquivo só.
pub fn pagina(titulo: &str, ms: &[Medidas], g: &[(String, Vec<Item>)]) -> String {
    let t = titulo.replace('&', "&amp;").replace('<', "&lt;");
    include_str!("ensaio.html").replace("{{TITULO}}", &t).replace("{{DADOS}}", &json(ms, g))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um instrumento de mentira com o comportamento escolhido, para conferir as contas.
    struct Falso {
        expoente: f64,
        livre_de: u8,
        ate: u8,
        sostenuto: bool,
        surdina: f64,
        /// quando o pedal só age por inteiro (64) ou aos poucos
        meio: bool,
        atraso: f64,
        ganho: f64,
    }

    const PIANO: Falso = Falso { expoente: 2.0, livre_de: 89, ate: 108, sostenuto: true, surdina: 0.6, meio: true, atraso: 0.0, ganho: 0.3 };

    fn toca(f: &Falso, e: &Ensaio) -> Vec<f32> {
        struct Voz { k: u8, fase: f64, a: f64, env: f64, tecla: bool, presa: bool }
        let n = (e.dur * SR as f64) as usize;
        let mut x = vec![0f32; n * 2];
        let (mut vozes, mut j): (Vec<Voz>, usize) = (Vec::new(), 0);
        let (mut ped, mut sos, mut una) = (0u8, false, false);
        for i in 0..n {
            while j < e.eventos.len() && ((e.eventos[j].0 + f.atraso) * SR as f64).round() as usize <= i {
                match e.eventos[j].1 {
                    Evento::On(k, v) if k <= f.ate => {
                        vozes.retain(|z| z.k != k);
                        vozes.push(Voz { k, fase: 0.0, a: f.ganho * (v as f64 / 127.0).powf(f.expoente) * if una { f.surdina } else { 1.0 }, env: 1.0, tecla: true, presa: false });
                    }
                    Evento::Off(k) => vozes.iter_mut().filter(|z| z.k == k).for_each(|z| z.tecla = false),
                    Evento::Cc(64, v) => ped = v,
                    Evento::Cc(66, v) => { sos = v > 63 && f.sostenuto; for z in &mut vozes { z.presa = sos && z.tecla; } }
                    Evento::Cc(67, v) => una = v > 63,
                    _ => {}
                }
                j += 1;
            }
            let _ = sos;
            // quanto o abafador encosta: 1 = todo
            let abafa = if f.meio { (1.0 - (ped as f64 / 90.0).min(1.0)).powi(3) } else if ped >= 64 { 0.0 } else { 1.0 };
            for z in &mut vozes {
                z.fase += 440.0 * 2f64.powf((z.k as f64 - 69.0) / 12.0) / SR as f64;
                let solta = !z.tecla && !z.presa && z.k < f.livre_de;
                // livre: -6 dB/s; abafada: -60 dB em 0,3 s
                z.env *= 10f64.powf(-(6.0 + if solta { 200.0 * abafa } else { 0.0 }) / 20.0 / SR as f64);
                let y = (z.a * z.env * ((std::f64::consts::TAU * z.fase).sin() + 0.3 * (2.0 * std::f64::consts::TAU * z.fase).sin())) as f32;
                x[2 * i] += y;
                x[2 * i + 1] += y;
            }
            vozes.retain(|z| z.env > 1e-6);
        }
        x
    }

    fn nota(v: &[Item], teste: &str) -> Nota {
        v.iter().find(|i| i.teste == teste).unwrap_or_else(|| panic!("sem o teste {teste}")).nota
    }

    #[test]
    fn piano_certo_passa_e_as_contas_batem() {
        let e = Ensaio::novo(&[]);
        let m = medir("piano", &toca(&Falso { atraso: 0.012, ..PIANO }, &e), &e).unwrap();
        assert!((m.atraso_ms - 12.0).abs() < 2.0, "{}", m.atraso_ms);
        assert!((m.expoente().unwrap() - 2.0).abs() < 0.05, "{:?}", m.expoente());
        assert_eq!(m.extremos(), Some((21, 108)));
        assert!(m.faixa.iter().filter(|q| q.0 >= 48).all(|q| q.3.abs() < 3.0), "{:?}", m.faixa);
        assert!((m.timbre[1].queda[0] + 6.0).abs() < 0.2, "{:?}", m.timbre[1]);
        let s = m.soltura.iter().find(|q| q.nota == 60).unwrap();
        assert!((s.ms20.unwrap() - 97.0).abs() < 15.0, "{s:?}");
        assert!((m.surdina.unwrap().0 + 4.4).abs() < 0.2);
        let r = conferir(&m, Tipo::Acustico);
        assert_eq!(reprovados(&[("x".into(), conferir(&m, Tipo::Acustico))]), 0, "{}", texto(&[("x".into(), r)]));
        // o mesmo som como piano elétrico: as teclas de cima deviam calar
        assert_eq!(nota(&conferir(&m, Tipo::Eletrico), "Soltura das teclas"), Nota::Reprovado);
        let r = conferir(&m, Tipo::Acustico);
        assert!(r.iter().any(|i| i.teste == "Meio pedal" && i.texto.contains("aos poucos")));
    }

    #[test]
    fn acha_cada_defeito_e_cada_diferenca() {
        let e = Ensaio::novo(&[]);
        let certo = medir("a", &toca(&PIANO, &e), &e).unwrap();
        let ruim = medir("b", &toca(&Falso { expoente: 1.2, livre_de: 128, ate: 96, sostenuto: false, surdina: 1.0, meio: false, ganho: 0.15, atraso: 0.3 }, &e), &e).unwrap();
        let c = conferir(&ruim, Tipo::Acustico);
        for t in ["Soltura das teclas", "Pedal do meio (sostenuto)", "Pedal da esquerda (una corda)"] { assert_eq!(nota(&c, t), Nota::Reprovado, "{t}"); }
        assert_eq!(nota(&c, "Pedal de sustain"), Nota::Aprovado);
        assert_eq!(ruim.extremos(), Some((21, 96)));
        let d = comparar(&certo, &ruim);
        for t in ["Volume", "Sensibilidade à força", "Faixa de teclas", "Teclas sem abafador", "Pedal do meio (sostenuto)", "Meio pedal", "Pedal da esquerda (una corda)"] { assert_ne!(nota(&d, t), Nota::Aprovado, "{t}"); }
        // o mesmo som mais baixo e com outro atraso: só o volume muda
        let baixo = medir("c", &toca(&Falso { ganho: 0.15, atraso: 0.2, ..PIANO }, &e), &e).unwrap();
        for i in comparar(&certo, &baixo) { assert_eq!(i.nota == Nota::Aprovado, i.teste != "Volume", "{}: {}", i.teste, i.texto); }
    }

    #[test]
    fn midi_do_ensaio_volta_igual_e_gravacao_errada_da_erro() {
        let e = Ensaio::novo(&["forca", "pedais"]);
        let v = crate::analise::ler_midi(&e.midi()).unwrap();
        assert_eq!(v.len(), e.eventos.len());
        for (a, b) in v.iter().zip(&e.eventos) { assert!((a.0 - b.0).abs() < 0.0006, "{a:?} {b:?}"); }
        assert!(medir("muda", &vec![0.0; (e.dur * SR as f64) as usize * 2], &e).is_err());
        assert!(medir("curta", &[0.1; 1000], &e).is_err());
        // só as partes pedidas são medidas
        let m = medir("p", &toca(&PIANO, &e), &e).unwrap();
        assert!(m.faixa.is_empty() && m.timbre.is_empty() && !m.meio.is_empty());
        assert!(json(&[m.clone()], &grupos(&[m], Tipo::Livre)).ends_with("]}"));
    }
}
