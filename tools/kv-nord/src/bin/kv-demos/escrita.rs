//! A escrita das demos: programas, acordes, baixos, melodias e bateria em textos curtos.
//! - Programa: "Param=valor" e efeitos "nome:ajustes" ("chorus:0.6:0.4 delay:0.75:0.4:0.3:1 hall:0.3").
//! - Acordes: "Am9 | Fmaj7,G7 | C/E" (um compasso por barra; a vírgula divide o compasso).
//! - Ritmo: um caractere por semicolcheia: x toca, o toca fraco, - segura, . pausa.
//! - Baixo: R r (fundamental forte/fraca), 3 5 7 (notas do acorde), 8 (oitava), n (passagem).
//! - Melodia: "E5:1 G5:.5 -:1.5 A4,C5:2" (nota:tempos; - é pausa; ! acentua; _ liga na próxima).

#[derive(Clone, Debug)]
pub enum Ev { On(u8, u8), Off(u8), Cc(u8, u8), Bend(f32), P(String, f32) }
impl Ev {
    /// no mesmo instante: ajustes, soltar, tocar
    pub fn ordem(&self) -> u8 { match self { Ev::On(..) => 2, Ev::Off(_) => 1, _ => 0 } }
}
pub type Evs = Vec<(f64, Ev)>;

pub struct Pista { pub nome: String, pub params: Vec<(String, f32)>, pub ev: Evs, pub nivel: f64, pub pico: bool }

#[derive(Clone, Copy)]
pub struct Tempo { pub bar: f64, pub swing: f64 }

pub struct Demo {
    pub nome: String, pub motor: String, pub estilo: String, pub usa: String,
    pub bpm: f64, pub tempo: Tempo, pub compassos: f64, pub pistas: Vec<Pista>, pub precisa_piano: bool,
}

/// Lê um programa. `sec` = Synth, Piano ou Organ (a seção que toca e onde entram os efeitos).
pub fn programa(sec: &str, bpm: f64, s: &str) -> Vec<(String, f32)> {
    let mut v: Vec<(String, f32)> = ["Piano", "Synth", "Organ"].iter().map(|n| (format!("{n}On"), f32::from(*n == sec))).collect();
    // folga: a PROTEÇÃO DE PICO de cada pista não pode agir (o volume é acertado na mixagem)
    v.push(("MasterGain".into(), 0.4));
    // pouca saturação somada: cada pista já tem o CALOR do motor e a mixagem junta todas
    for (n, x) in [("PianoWarmth", 0.2), ("SynthWarmth", 0.25), ("OrganWarmth", 0.3), ("MasterWarmth", 0.1)] { v.push((n.into(), x)); }
    const M1: [&str; 7] = ["trem", "pan", "ring", "wah", "awah", "pump", "lamp"];
    const M2: [&str; 7] = ["chorus", "flanger", "phaser", "vibe", "spin", "ensemble", "detune"];
    const AMP: [&str; 7] = ["small", "jc", "twin", "rotary", "lp", "hp", "pedal"];
    const REV: [&str; 6] = ["booth", "room", "stage", "spring", "hall", "cathedral"];
    for tok in s.split_whitespace() {
        if let Some((k, x)) = tok.split_once('=') {
            v.push((k.into(), x.parse().unwrap_or_else(|_| panic!("valor em {tok}"))));
            continue;
        }
        let mut it = tok.split(':');
        let (nome, a) = (it.next().unwrap(), it.map(|x| x.parse::<f32>().unwrap_or_else(|_| panic!("ajuste em {tok}"))).collect::<Vec<f32>>());
        let g = |i: usize, d: f32| a.get(i).copied().unwrap_or(d);
        // metade do DRIVE escrito na partitura: com todos no valor cheio as músicas soavam saturadas
        const D: f32 = 0.5;
        let mut p = |k: &str, x: f32| v.push((format!("{sec}{k}"), x));
        let em = |l: &[&str]| l.iter().position(|n| *n == nome).map(|i| i as f32);
        if let Some(t) = em(&M1) { p("Mod1On", 1.0); p("Mod1Type", t); p("Mod1Rate", g(0, 4.0)); p("Mod1Amount", g(1, 0.5)); }
        else if let Some(t) = em(&M2) { p("Mod2On", 1.0); p("Mod2Type", t); p("Mod2Rate", g(0, 0.7)); p("Mod2Amount", g(1, 0.4)); }
        else if let Some(t) = em(&AMP) { p("AmpOn", 1.0); p("AmpType", t); p("Drive", D * g(0, 0.3)); }
        else if let Some(t) = em(&REV) { p("ReverbOn", 1.0); p("ReverbType", t); p("ReverbMix", g(0, 0.25)); p("ReverbColor", g(1, 0.0)); }
        else {
            match nome {
                // delay em tempos (0.75 = colcheia pontuada)
                "delay" => { p("DelayOn", 1.0); p("DelayTime", (g(0, 0.75) as f64 * 60_000.0 / bpm) as f32); p("DelayFeedback", g(1, 0.35)); p("DelayMix", g(2, 0.25)); p("DelayPingPong", g(3, 1.0)); }
                "comp" => { p("CompOn", 1.0); p("CompAmount", g(0, 0.5)); p("CompFast", g(1, 0.0)); }
                // graves, médios e agudos do AMP: só agem com um AMP ligado
                "eq" => { assert!(["small", "jc", "twin", "rotary", "lp:", "hp:", "pedal"].iter().any(|a| s.contains(a)), "eq sem AMP: {s}"); p("Bass", g(0, 0.0)); p("Mid", g(1, 0.0)); p("Treble", g(2, 0.0)); }
                "rig" => { p("RigOn", 1.0); p("RigPreType", g(0, 1.0)); p("RigPreDrive", D * g(1, 0.3)); p("RigAmpType", g(2, 1.0)); p("RigAmpGain", D * g(3, 0.25)); p("RigMicType", g(4, 1.0)); }
                "fita" => { v.push(("TapeOn".into(), 1.0)); v.push(("TapeDrive".into(), D * g(0, 2.0))); }
                "trafo" => { v.push(("TrafoOn".into(), 1.0)); v.push(("TrafoDrive".into(), D * g(0, 2.0))); }
                _ => panic!("efeito {nome}?"),
            }
        }
    }
    v
}

pub fn nota(s: &str) -> u8 {
    let b = s.as_bytes();
    let base = match b[0] { b'C' => 0, b'D' => 2, b'E' => 4, b'F' => 5, b'G' => 7, b'A' => 9, b'B' => 11, _ => panic!("nota {s}") };
    let (ac, i) = match b.get(1) { Some(b'#') => (1, 2), Some(b'b') => (-1, 2), _ => (0, 1) };
    (base + ac + 12 * (s[i..].parse::<i32>().unwrap_or_else(|_| panic!("oitava em {s}")) + 1)) as u8
}

/// Acorde: (fundamental, baixo, intervalos), classes 0..11.
pub fn acorde(s: &str) -> (u8, u8, Vec<u8>) {
    let pc = |t: &str| nota(&format!("{t}4")) % 12;
    let (corpo, baixo) = s.split_once('/').map_or((s, None), |(a, b)| (a, Some(b)));
    let n = if corpo.len() > 1 && matches!(corpo.as_bytes()[1], b'#' | b'b') { 2 } else { 1 };
    let raiz = pc(&corpo[..n]);
    let iv: &[u8] = match &corpo[n..] {
        "" => &[0, 4, 7], "m" => &[0, 3, 7], "7" => &[0, 4, 7, 10], "maj7" => &[0, 4, 7, 11], "m7" => &[0, 3, 7, 10],
        "9" => &[0, 4, 7, 10, 2], "m9" => &[0, 3, 7, 10, 2], "maj9" => &[0, 4, 7, 11, 2], "add9" => &[0, 4, 7, 2], "madd9" => &[0, 3, 7, 2],
        "6" => &[0, 4, 7, 9], "69" => &[0, 4, 7, 9, 2], "m6" => &[0, 3, 7, 9], "sus2" => &[0, 2, 7], "sus4" => &[0, 5, 7], "7sus" => &[0, 5, 7, 10], "9sus" => &[0, 5, 7, 10, 2],
        "13" => &[0, 4, 9, 10, 2], "7#9" => &[0, 4, 7, 10, 3], "7b9" => &[0, 4, 7, 10, 1], "dim" => &[0, 3, 6], "dim7" => &[0, 3, 6, 9], "m7b5" => &[0, 3, 6, 10], "5" => &[0, 7],
        "m11" => &[0, 3, 7, 10, 5], "maj7#11" => &[0, 4, 7, 11, 6],
        q => panic!("acorde {q}?"),
    };
    (raiz, baixo.map_or(raiz, pc), iv.to_vec())
}

/// Notas do acorde na oitava a partir de `lo` (posição fechada: a condução das vozes sai
/// sozinha). Com 5 notas a fundamental fica só no baixo.
pub fn vozes(s: &str, lo: u8) -> Vec<u8> {
    let (raiz, _, iv) = acorde(s);
    let iv = if iv.len() >= 5 { &iv[1..] } else { &iv[..] };
    let mut v: Vec<u8> = iv.iter().map(|i| lo + (raiz + i + 120 - lo) % 12).collect();
    v.sort_unstable();
    v
}

/// Sorteio fixo de -1 a 1 (a mesma demo sai sempre igual).
fn sorteio(i: usize) -> f64 {
    let mut z = (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((z ^ (z >> 27)) % 20_001) as f64 / 10_000.0 - 1.0
}
fn forca(v: f64, i: usize) -> u8 { (v + 8.0 * sorteio(i)).round().clamp(1.0, 127.0) as u8 }

impl Tempo {
    /// Posição da semicolcheia `i` em tempos, com o balanço nas ímpares.
    fn passo(&self, i: usize) -> f64 { i as f64 * 0.25 + if i % 2 == 1 { self.swing * 0.25 } else { 0.0 } }
    fn passos(&self) -> usize { (self.bar * 4.0) as usize }
    fn prog<'a>(&self, p: &'a str) -> Vec<Vec<&'a str>> { p.split('|').map(|b| b.split(',').map(str::trim).collect()).collect() }
    fn no_passo<'a>(&self, pr: &[Vec<&'a str>], i: usize) -> &'a str {
        let n = self.passos();
        let b = &pr[(i / n) % pr.len()];
        b[(i % n) * b.len() / n]
    }
    /// (início, fim, caractere) de cada toque do ritmo entre os compassos `de` e `ate`
    fn toques(&self, rit: &str, de: usize, ate: usize) -> Vec<(usize, usize, char)> {
        let r: Vec<char> = rit.chars().filter(|c| !c.is_whitespace()).collect();
        let (n, a) = (self.passos(), de * self.passos());
        assert!(r.len() % n == 0, "ritmo com {} passos: {rit}", r.len());
        let total = (ate - de) * n;
        let mut v = Vec::new();
        for i in 0..total {
            let c = r[i % r.len()];
            if c == '.' || c == '-' { continue; }
            let mut f = i + 1;
            while f < total && r[f % r.len()] == '-' { f += 1; }
            v.push((a + i, a + f, c));
        }
        v
    }
    /// Acordes no ritmo; `rasgado` = atraso entre as notas, em tempos.
    pub fn acordes(&self, p: &str, rit: &str, lo: u8, vel: u8, rasgado: f64, de: usize, ate: usize) -> Evs {
        let pr = self.prog(p);
        let mut v = Vec::new();
        for (k, (i, f, c)) in self.toques(rit, de, ate).into_iter().enumerate() {
            let fv = f64::from(vel) * if c == 'o' { 0.68 } else { 1.0 };
            for (j, n) in vozes(self.no_passo(&pr, i), lo).into_iter().enumerate() {
                v.push((self.passo(i) + rasgado * j as f64, Ev::On(n, forca(fv, k * 7 + j))));
                v.push((self.passo(f) - 0.03, Ev::Off(n)));
            }
        }
        v
    }
    /// Acordes seguros até a troca (pad e arpejador).
    pub fn segura(&self, p: &str, lo: u8, vel: u8, de: usize, ate: usize) -> Evs {
        let pr = self.prog(p);
        let mut v = Vec::new();
        for b in de..ate {
            let c = &pr[b % pr.len()];
            let d = self.bar / c.len() as f64;
            for (j, a) in c.iter().enumerate() {
                let t = b as f64 * self.bar + d * j as f64;
                for n in vozes(a, lo) { v.push((t, Ev::On(n, vel))); v.push((t + d - 0.01, Ev::Off(n))); }
            }
        }
        v
    }
    pub fn baixo(&self, p: &str, rit: &str, lo: u8, vel: u8, de: usize, ate: usize) -> Evs {
        let pr = self.prog(p);
        let mut v = Vec::new();
        for (k, (i, f, c)) in self.toques(rit, de, ate).into_iter().enumerate() {
            let (raiz, b, iv) = acorde(self.no_passo(&pr, i));
            let grave = lo + (b + 120 - lo) % 12;
            let sobre = |x: u8| grave + (raiz + x + 120 - b) % 12;
            let n = match c {
                'R' | 'r' | 'x' | 'o' => grave,
                '3' => sobre(iv[1]),
                '5' => sobre(*iv.iter().find(|x| (6..=8).contains(*x)).unwrap_or(&7)),
                '7' => sobre(*iv.iter().find(|x| (9..=11).contains(*x)).unwrap_or(&10)),
                '8' => grave + 12,
                'n' => { let q = lo + (acorde(self.no_passo(&pr, f)).1 + 120 - lo) % 12; if q > lo { q - 1 } else { q + 11 } }
                _ => panic!("baixo {c}?"),
            };
            v.push((self.passo(i), Ev::On(n, forca(f64::from(vel) * if c == 'r' || c == 'o' { 0.7 } else { 1.0 }, k))));
            v.push((self.passo(f) - 0.04, Ev::Off(n)));
        }
        v
    }
    pub fn melodia(&self, m: &str, vel: u8, de: usize) -> Evs {
        let mut t = de as f64 * self.bar;
        let mut v = Vec::new();
        for (k, tok) in m.split_whitespace().enumerate() {
            if tok == "|" {
                assert!((t / self.bar).fract() < 1e-6 || (t / self.bar).fract() > 1.0 - 1e-6, "compasso {} não fecha: {m}", t / self.bar);
                continue;
            }
            let (ns, d) = tok.split_once(':').unwrap_or_else(|| panic!("melodia {tok}"));
            let liga = d.ends_with('_');
            let forte = d.contains('!');
            let d: f64 = d.trim_end_matches(['_', '!']).parse().unwrap_or_else(|_| panic!("duração em {tok}"));
            // o balanço vale também nas semicolcheias da melodia
            let sw = |x: f64| x + if ((x * 4.0).round() as i64) % 2 == 1 && ((x * 4.0).fract() < 0.01) { self.swing * 0.25 } else { 0.0 };
            if ns != "-" {
                for n in ns.split(',') {
                    let n = nota(n);
                    v.push((sw(t), Ev::On(n, forca(f64::from(vel) + if forte { 16.0 } else { 0.0 }, k))));
                    v.push((sw(t + d) + if liga { 0.04 } else { -0.05 * d.min(1.0) }, Ev::Off(n)));
                }
            }
            t += d;
        }
        v
    }
    pub fn bateria(&self, rit: &str, n: u8, vel: u8, de: usize, ate: usize) -> Evs {
        let mut v = Vec::new();
        for (k, (i, _, c)) in self.toques(rit, de, ate).into_iter().enumerate() {
            let t = self.passo(i);
            v.push((t, Ev::On(n, forca(f64::from(vel) * match c { 'X' => 1.15, 'o' => 0.55, _ => 0.9 }, k))));
            v.push((t + 0.12, Ev::Off(n)));
        }
        v
    }
    /// Um ajuste andando de `a` a `b` entre dois compassos (como girar o botão ou a roda).
    pub fn gira(&self, k: &str, a: f64, b: f64, de: f64, ate: f64) -> Evs {
        let n = ((ate - de) * self.bar * 8.0) as usize;
        (0..=n).map(|i| {
            let x = i as f64 / n as f64;
            let y = if a > 20.0 && b > 20.0 { a * (b / a).powf(x) } else { a + (b - a) * x };
            let e = match k { "RODA" => Ev::Cc(1, y as u8), "TOQUE" => Ev::Cc(kv_nord::engine::CC_AFTERTOUCH, y as u8), "BEND" => Ev::Bend(y as f32), "PEDAL" => Ev::Cc(11, y as u8), _ => Ev::P(k.into(), y as f32) };
            ((de + (ate - de) * x) * self.bar, e)
        }).collect()
    }
    /// Pedal de sustentação trocado a cada `n` tempos.
    pub fn pedal(&self, n: f64, de: usize, ate: usize) -> Evs {
        let (mut t, fim) = (de as f64 * self.bar, ate as f64 * self.bar);
        let mut v = Vec::new();
        while t < fim - 0.01 { v.push((t, Ev::Cc(64, 0))); v.push((t + 0.12, Ev::Cc(64, 127))); t += n; }
        v.push((fim + 2.0, Ev::Cc(64, 0)));
        v
    }
    /// Um ajuste que muda de uma vez no compasso `b`.
    pub fn muda(&self, k: &str, x: f32, b: f64) -> Evs { vec![(b * self.bar, Ev::P(k.into(), x))] }
}

impl Demo {
    pub fn nova(nome: &str, motor: &str, estilo: &str, bpm: f64, bar: f64, swing: f64, compassos: f64, usa: &str) -> Self {
        Self { nome: nome.into(), motor: motor.into(), estilo: estilo.into(), usa: usa.into(), bpm, tempo: Tempo { bar, swing }, compassos, pistas: Vec::new(), precisa_piano: false }
    }
    fn pista(&mut self, sec: &str, nome: &str, nivel: f64, pico: bool, prog: &str, ev: Vec<Evs>) {
        self.pistas.push(Pista { nome: nome.into(), params: programa(sec, self.bpm, prog), ev: ev.concat(), nivel, pico });
    }
    pub fn syn(&mut self, nome: &str, nivel: f64, prog: &str, ev: Vec<Evs>) { self.pista("Synth", nome, nivel, false, prog, ev); }
    pub fn pno(&mut self, nome: &str, nivel: f64, prog: &str, ev: Vec<Evs>) { self.pista("Piano", nome, nivel, false, prog, ev); }
    pub fn org(&mut self, nome: &str, nivel: f64, prog: &str, ev: Vec<Evs>) { self.pista("Organ", nome, nivel, false, prog, ev); }
    /// Bateria feita com o próprio synth do KV: bumbo e tons no ANALOG, caixa, palmas e pratos no RUÍDO.
    pub fn bumbo(&mut self, nivel: f64, rit: &str, de: usize, ate: usize) {
        let ev = self.tempo.bateria(rit, 33, 112, de, ate);
        self.pista("Synth", "bumbo", nivel, true, "Waveform=4 OscEnvAmount=1 FEnvOn=1 FEnvDecay=0.09 FEnvSustain=0 Decay=0.32 Sustain=0 Release=0.2 NoiseLevel=0.03 Analog=0 small:0.35 comp:0.4 trafo:3", vec![ev]);
    }
    pub fn caixa(&mut self, nivel: f64, rit: &str, de: usize, ate: usize) {
        let ev = self.tempo.bateria(rit, 55, 110, de, ate);
        self.pista("Synth", "caixa", nivel, true, "OscMode=19 Waveform=0 OscCtrl=0.7 Decay=0.17 Sustain=0 Release=0.12 HpCutoff=700 FilterType=0 Cutoff=9000 SynthLayerBOn=1 SynBWaveform=3 SynBOscEnvAmount=0.6 SynBFEnvOn=1 SynBFEnvDecay=0.05 SynBFEnvSustain=0 SynBDecay=0.12 SynBSustain=0 SynBRelease=0.08 SynthLayerBGain=1.2 room:0.18 comp:0.5:1", vec![ev]);
    }
    pub fn palmas(&mut self, nivel: f64, rit: &str, de: usize, ate: usize) {
        let mut ev = Vec::new();
        for (d, v) in [(0.0, 80), (0.022, 85), (0.046, 110)] { for (t, e) in self.tempo.bateria(rit, 60, v, de, ate) { ev.push((t + d, match e { Ev::Off(_) => Ev::Off(60), x => x })); } }
        self.pista("Synth", "palmas", nivel, true, "OscMode=19 Waveform=0 OscCtrl=0.8 FilterType=3 Cutoff=1500 Resonance=0.25 Decay=0.13 Sustain=0 Release=0.13 room:0.3", vec![ev]);
    }
    pub fn chimbal(&mut self, nivel: f64, rit: &str, de: usize, ate: usize) {
        let ev = self.tempo.bateria(rit, 72, 100, de, ate);
        self.pista("Synth", "chimbal", nivel, true, "OscMode=19 Waveform=3 OscCtrl=1 HpCutoff=4000 Decay=0.045 Sustain=0 Release=0.04 VelAmp=1 SynthPan=0.2 booth:0.12", vec![ev]);
    }
    pub fn aberto(&mut self, nivel: f64, rit: &str, de: usize, ate: usize) {
        let ev = self.tempo.bateria(rit, 72, 100, de, ate);
        self.pista("Synth", "aberto", nivel, true, "OscMode=19 Waveform=3 OscCtrl=1 HpCutoff=4000 Decay=0.22 Sustain=0 Release=0.15 SynthPan=0.2 booth:0.12", vec![ev]);
    }
    pub fn prato(&mut self, nivel: f64, compassos: &[usize]) {
        let ev = compassos.iter().flat_map(|b| { let t = *b as f64 * self.tempo.bar; [(t, Ev::On(72, 100)), (t + 0.5, Ev::Off(72))] }).collect();
        self.pista("Synth", "prato", nivel, true, "OscMode=19 Waveform=3 OscCtrl=1 HpCutoff=3000 Decay=1.8 Sustain=0 Release=1.8 SynthPan=-0.2 hall:0.25", vec![ev]);
    }
}
