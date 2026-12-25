//! IR de gabinete (AMP de cada seção) e da caixa Leslie: convolução curta, sem atraso e sem
//! alocar memória na thread de áudio.
//!
//! - Convolução por partes: as primeiras 64 amostras do IR são feitas direto (FIR, atraso zero),
//!   de 64 a 2048 em blocos de 64 (FFT de 128) e o resto em blocos de 1024 (FFT de 2048). Cada
//!   parte entra no tempo certo, então o resultado é a convolução exata, sem latência.
//! - O IR é aberto, convertido para a taxa do áudio e preparado num fio separado; a thread de
//!   áudio só troca o ponteiro quando ele fica pronto, e o antigo volta para ser liberado lá.
//! - IRs de fábrica são gerados aqui (resposta de cada falante, fase mínima, reflexões da
//!   caixa): não dependem de arquivo nenhum nem de licença de terceiros.
//! - Corpo do piano (tampo/caixa): só arquivos, até 2 s, misturado antes do AMP da seção.
//! - Pasta organizada: `C:\KV\IR\<Tipo>\<Pasta>\arquivo.wav`, com Tipo = Reverb, Gabinete, Leslie
//!   ou Corpo; as pastas antigas "IR..." continuam valendo. Quem não está numa pasta de tipo é
//!   classificado pela duração (menos de 300 ms = gabinete, mais = reverb).

use std::path::{Path, PathBuf};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};

/// Capacidade dos canais com a thread de áudio: `sync_channel` reserva a fila na criação, e
/// `try_send` não aloca (o canal sem limite aloca um bloco novo a cada ~31 mensagens).
const FILA: usize = 64;
use std::sync::{Mutex, OnceLock};

// ---------------------------------------------------------------- FFT

/// FFT complexa radix-2 (tabelas prontas, sem alocar ao rodar).
pub(crate) struct Fft {
    rev: Vec<usize>,
    tw: Vec<(f32, f32)>,
}

impl Fft {
    pub(crate) fn new(n: usize) -> Self {
        let bits = n.trailing_zeros();
        let rev = (0..n).map(|i| i.reverse_bits() >> (usize::BITS - bits)).collect();
        let tw = (0..n / 2)
            .map(|k| {
                let a = -2.0 * std::f64::consts::PI * k as f64 / n as f64;
                (a.cos() as f32, a.sin() as f32)
            })
            .collect();
        Self { rev, tw }
    }
    /// FFT complexa no lugar; `inverse` usa os conjugados (sem dividir por n)
    pub(crate) fn run(&self, re: &mut [f32], im: &mut [f32], inverse: bool) {
        let n = re.len();
        for i in 0..n {
            let j = self.rev[i];
            if j > i {
                re.swap(i, j);
                im.swap(i, j);
            }
        }
        let mut len = 2;
        while len <= n {
            let half = len / 2;
            let step = n / len;
            for s in (0..n).step_by(len) {
                for k in 0..half {
                    let (c, mut si) = self.tw[k * step];
                    if inverse {
                        si = -si;
                    }
                    let (a, b) = (s + k, s + k + half);
                    let tr = re[b] * c - im[b] * si;
                    let ti = re[b] * si + im[b] * c;
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
            }
            len *= 2;
        }
    }
}

// ---------------------------------------------------------------- convolução sem atraso

/// Amostras feitas direto (FIR) e bloco da 1ª etapa por FFT.
const HEAD: usize = 64;
/// Onde começa a 2ª etapa (blocos maiores).
const SPLIT: usize = 2048;
const BIG: usize = 1024;

/// Uma etapa de convolução por blocos iguais (overlap-save), estéreo: entra L+iR numa FFT só.
struct Stage {
    l: usize,
    n: usize,
    bins: usize,
    parts: usize,
    /// primeira parte com conteúdo (as anteriores são feitas por outra etapa)
    first: usize,
    /// espectro do IR: [parte][canal][bin]
    h_re: Vec<f32>,
    h_im: Vec<f32>,
    /// entradas passadas no domínio da frequência: [parte][canal][bin]
    x_re: Vec<f32>,
    x_im: Vec<f32>,
    head: usize,
    fft: Fft,
    in_l: Vec<f32>,
    in_r: Vec<f32>,
    out_l: Vec<f32>,
    out_r: Vec<f32>,
    fill: usize,
    w_re: Vec<f32>,
    w_im: Vec<f32>,
    acc: [Vec<f32>; 4],
}

impl Stage {
    /// `g` = IR desta etapa já deslocado (a saída sai `l` amostras atrasada); as partes antes de
    /// `first` são zero.
    fn new(l: usize, g: [&[f32]; 2], first: usize) -> Self {
        let n = 2 * l;
        let bins = l + 1;
        let len = g[0].len().max(g[1].len());
        let parts = len.div_ceil(l).max(first + 1);
        let fft = Fft::new(n);
        let mut h_re = vec![0f32; parts * 2 * bins];
        let mut h_im = vec![0f32; parts * 2 * bins];
        let mut re = vec![0f32; n];
        let mut im = vec![0f32; n];
        for p in first..parts {
            for (c, src) in g.iter().enumerate() {
                re.fill(0.0);
                im.fill(0.0);
                for i in 0..l {
                    re[i] = src.get(p * l + i).copied().unwrap_or(0.0);
                }
                fft.run(&mut re, &mut im, false);
                let o = (p * 2 + c) * bins;
                h_re[o..o + bins].copy_from_slice(&re[..bins]);
                h_im[o..o + bins].copy_from_slice(&im[..bins]);
            }
        }
        Self {
            l,
            n,
            bins,
            parts,
            first,
            h_re,
            h_im,
            x_re: vec![0f32; parts * 2 * bins],
            x_im: vec![0f32; parts * 2 * bins],
            head: 0,
            fft,
            in_l: vec![0f32; n],
            in_r: vec![0f32; n],
            out_l: vec![0f32; l],
            out_r: vec![0f32; l],
            fill: 0,
            w_re: vec![0f32; n],
            w_im: vec![0f32; n],
            acc: [vec![0f32; bins], vec![0f32; bins], vec![0f32; bins], vec![0f32; bins]],
        }
    }

    #[inline]
    fn run(&mut self, x: [f32; 2]) -> [f32; 2] {
        let out = [self.out_l[self.fill], self.out_r[self.fill]];
        self.in_l[self.l + self.fill] = x[0];
        self.in_r[self.l + self.fill] = x[1];
        self.fill += 1;
        if self.fill == self.l {
            self.fill = 0;
            self.block();
        }
        out
    }

    fn block(&mut self) {
        let (n, l, bins) = (self.n, self.l, self.bins);
        // z = L + iR: uma FFT dá os dois espectros (simetria dos sinais reais)
        self.w_re.copy_from_slice(&self.in_l);
        self.w_im.copy_from_slice(&self.in_r);
        self.fft.run(&mut self.w_re, &mut self.w_im, false);
        self.head = (self.head + self.parts - 1) % self.parts;
        let o = self.head * 2 * bins;
        for k in 0..bins {
            let m = (n - k) % n;
            let (zr, zi, cr, ci) = (self.w_re[k], self.w_im[k], self.w_re[m], -self.w_im[m]);
            // XL = (Z + conj Z[-k]) / 2 ; XR = (Z - conj Z[-k]) / 2i
            self.x_re[o + k] = 0.5 * (zr + cr);
            self.x_im[o + k] = 0.5 * (zi + ci);
            self.x_re[o + bins + k] = 0.5 * (zi - ci);
            self.x_im[o + bins + k] = -0.5 * (zr - cr);
        }
        self.in_l.copy_within(l.., 0);
        self.in_r.copy_within(l.., 0);
        for a in self.acc.iter_mut() {
            a.fill(0.0);
        }
        let [ar_l, ai_l, ar_r, ai_r] = &mut self.acc;
        for p in self.first..self.parts {
            let xi = ((self.head + p) % self.parts) * 2 * bins;
            let hi = p * 2 * bins;
            let (xlr, xli) = (&self.x_re[xi..xi + bins], &self.x_im[xi..xi + bins]);
            let (xrr, xri) = (&self.x_re[xi + bins..xi + 2 * bins], &self.x_im[xi + bins..xi + 2 * bins]);
            let (hlr, hli) = (&self.h_re[hi..hi + bins], &self.h_im[hi..hi + bins]);
            let (hrr, hri) = (&self.h_re[hi + bins..hi + 2 * bins], &self.h_im[hi + bins..hi + 2 * bins]);
            for k in 0..bins {
                ar_l[k] += xlr[k] * hlr[k] - xli[k] * hli[k];
                ai_l[k] += xlr[k] * hli[k] + xli[k] * hlr[k];
                ar_r[k] += xrr[k] * hrr[k] - xri[k] * hri[k];
                ai_r[k] += xrr[k] * hri[k] + xri[k] * hrr[k];
            }
        }
        // W = YL + i·YR no espectro todo
        for k in 0..n {
            let (lr, li, rr, ri) = if k < bins {
                (ar_l[k], ai_l[k], ar_r[k], ai_r[k])
            } else {
                let m = n - k;
                (ar_l[m], -ai_l[m], ar_r[m], -ai_r[m])
            };
            self.w_re[k] = lr - ri;
            self.w_im[k] = li + rr;
        }
        self.fft.run(&mut self.w_re, &mut self.w_im, true);
        let s = 1.0 / n as f32;
        for i in 0..l {
            self.out_l[i] = self.w_re[l + i] * s;
            self.out_r[i] = self.w_im[l + i] * s;
        }
    }
}

/// O que um convolvedor carrega: gabinete de fábrica de um modelo, Leslie de fábrica ou um
/// arquivo da lista do tipo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IrKey {
    CabFactory(u8),
    LeslieFactory,
    File(IrKind, usize),
}

/// Convolução estéreo sem atraso (L com o IR esquerdo, R com o direito).
pub struct Convolver {
    pub key: IrKey,
    pub seconds: f32,
    /// primeiras amostras do IR, invertidas, por canal
    head_h: [[f32; HEAD]; 2],
    hist: [[f32; 2 * HEAD]; 2],
    hw: usize,
    mid: Option<Stage>,
    tail: Option<Stage>,
}

impl Convolver {
    /// `ir` = 1 ou 2 canais, já na taxa do áudio e no volume final.
    pub fn new(key: IrKey, ir: &[Vec<f32>], sr: f32) -> Self {
        let l = &ir[0];
        let r = ir.get(1).unwrap_or(l);
        let len = l.len().max(r.len());
        let at = |v: &Vec<f32>, i: usize| v.get(i).copied().unwrap_or(0.0);
        let mut head_h = [[0f32; HEAD]; 2];
        for (c, v) in [l, r].into_iter().enumerate() {
            for j in 0..HEAD {
                head_h[c][j] = at(v, HEAD - 1 - j);
            }
        }
        // etapa do meio: taps 64..2048, bloco 64 (sai 64 atrasado: g[n] = h[n + 64])
        let mid = (len > HEAD).then(|| {
            let end = len.min(SPLIT);
            let g: Vec<Vec<f32>> = [l, r].iter().map(|v| (HEAD..end).map(|i| at(v, i)).collect()).collect();
            Stage::new(HEAD, [&g[0], &g[1]], 0)
        });
        // cauda: taps 2048.., bloco 1024 (sai 1024 atrasado: g[n] = h[n + 1024], n >= 1024)
        let tail = (len > SPLIT).then(|| {
            let g: Vec<Vec<f32>> = [l, r].iter().map(|v| (0..len - BIG).map(|n| if n < BIG { 0.0 } else { at(v, n + BIG) }).collect()).collect();
            Stage::new(BIG, [&g[0], &g[1]], 1)
        });
        Self { key, seconds: len as f32 / sr, head_h, hist: [[0f32; 2 * HEAD]; 2], hw: 0, mid, tail }
    }

    /// Uma amostra estéreo.
    #[inline]
    pub fn run(&mut self, x: [f32; 2]) -> [f32; 2] {
        let w = self.hw;
        let mut y = [0f32; 2];
        for c in 0..2 {
            let h = &mut self.hist[c];
            h[w] = x[c];
            h[w + HEAD] = x[c];
            let s = &h[w + 1..w + 1 + HEAD];
            let k = &self.head_h[c];
            let mut a = [0f32; 8];
            for (sc, kc) in s.chunks_exact(8).zip(k.chunks_exact(8)) {
                for i in 0..8 {
                    a[i] += sc[i] * kc[i];
                }
            }
            y[c] = (a[0] + a[4]) + (a[1] + a[5]) + (a[2] + a[6]) + (a[3] + a[7]);
        }
        self.hw = (w + 1) % HEAD;
        if let Some(m) = &mut self.mid {
            let v = m.run(x);
            y[0] += v[0];
            y[1] += v[1];
        }
        if let Some(t) = &mut self.tail {
            let v = t.run(x);
            y[0] += v[0];
            y[1] += v[1];
        }
        y
    }
}

// ---------------------------------------------------------------- pastas e listas

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IrKind {
    Reverb,
    Cab,
    Leslie,
    Body,
}

impl IrKind {
    pub const ALL: [IrKind; 4] = [IrKind::Reverb, IrKind::Cab, IrKind::Leslie, IrKind::Body];
    /// nome da lista gravada para a interface (`irs-<arquivo>.txt`)
    pub fn file(self) -> &'static str {
        match self {
            IrKind::Reverb => "reverb",
            IrKind::Cab => "gabinete",
            IrKind::Leslie => "leslie",
            IrKind::Body => "corpo",
        }
    }
}

/// Um IR encontrado: caminho, pasta (instrumento/marca) e nome limpo para o visor.
#[derive(Clone, Debug, PartialEq)]
pub struct IrEntry {
    pub path: PathBuf,
    pub folder: String,
    pub name: String,
}

/// Listas por tipo (índice 1 do parâmetro = primeiro da lista).
pub static CAB_LIST: Mutex<Vec<IrEntry>> = Mutex::new(Vec::new());
pub static LESLIE_LIST: Mutex<Vec<IrEntry>> = Mutex::new(Vec::new());
pub static BODY_LIST: Mutex<Vec<IrEntry>> = Mutex::new(Vec::new());

/// Tipo pela pasta (qualquer parte do caminho abaixo da raiz).
pub fn kind_from_path(rel: &Path) -> Option<IrKind> {
    for comp in rel.parent().into_iter().flat_map(|p| p.components()) {
        let s = comp.as_os_str().to_string_lossy().to_uppercase();
        let has = |w: &[&str]| w.iter().any(|x| s.contains(x));
        if has(&["GABINETE", "CABINET", "CAB", "FALANTE", "SPEAKER"]) {
            return Some(IrKind::Cab);
        }
        if has(&["LESLIE", "ROTARY", "ROTATIV"]) {
            return Some(IrKind::Leslie);
        }
        if has(&["CORPO", "BODY", "TAMPO", "SOUNDBOARD"]) {
            return Some(IrKind::Body);
        }
        if has(&["REVERB", "SALA", "ROOM", "HALL", "PLATE", "PLACA", "MOLA", "SPRING", "IGREJA", "CHURCH"]) {
            return Some(IrKind::Reverb);
        }
    }
    None
}

/// Duração de um WAV lendo só o cabeçalho.
pub fn wav_seconds(path: &Path) -> Option<f32> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).ok()?;
    let mut b = vec![0u8; 65_536];
    let n = f.read(&mut b).ok()?;
    let b = &b[..n];
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let u32le = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let (mut rate, mut align) = (0u32, 0u32);
    let mut i = 12;
    while i + 8 <= b.len() {
        let size = u32le(i + 4) as usize;
        match &b[i..i + 4] {
            b"fmt " if i + 8 + 16 <= b.len() => {
                rate = u32le(i + 12);
                align = u16::from_le_bytes([b[i + 20], b[i + 21]]) as u32;
            }
            b"data" => {
                return (rate > 0 && align > 0).then(|| size as f32 / align as f32 / rate as f32);
            }
            _ => {}
        }
        i += 8 + size + (size & 1);
    }
    None
}

/// Nome para o visor: sem extensão, "_" e "-" viram espaço.
pub fn clean_name(stem: &str) -> String {
    let s: String = stem.chars().map(|c| if c == '_' { ' ' } else { c }).collect();
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.is_empty() {
        stem.to_string()
    } else {
        s
    }
}

/// Classifica os WAV de cada raiz (até 4 níveis) por tipo. `seconds` dá a duração de quem não
/// está numa pasta de tipo (menos de 0,3 s = gabinete). Em ordem alfabética, até 999 por tipo.
pub fn classify(roots: &[PathBuf], seconds: &dyn Fn(&Path) -> Option<f32>) -> Vec<(IrKind, IrEntry)> {
    fn walk(dir: &Path, depth: usize, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut items: Vec<_> = rd.flatten().map(|e| e.path()).collect();
        items.sort_by_key(|p| p.to_string_lossy().to_lowercase());
        for p in items {
            if p.is_dir() {
                if depth < 4 {
                    walk(&p, depth + 1, out);
                }
            } else if p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav")) {
                out.push(p);
            }
        }
    }
    let mut out: Vec<(IrKind, IrEntry)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for root in roots {
        let mut files = Vec::new();
        walk(root, 0, &mut files);
        // o nome da própria raiz também conta ("IR Gabinetes", "IR Leslie"...)
        let root_name = root.file_name().map(PathBuf::from).unwrap_or_default();
        for p in files {
            if !seen.insert(p.clone()) {
                continue;
            }
            let rel = p.strip_prefix(root).unwrap_or(&p).to_path_buf();
            let kind = kind_from_path(&rel)
                .or_else(|| kind_from_path(&root_name.join(&rel)))
                .unwrap_or_else(|| if seconds(&p).is_some_and(|s| s < 0.3) { IrKind::Cab } else { IrKind::Reverb });
            // pasta = a mais próxima do arquivo que não é a do tipo nem a raiz
            let folder = rel
                .parent()
                .and_then(|d| d.components().rev().map(|c| c.as_os_str().to_string_lossy().to_string()).find(|c| kind_from_path(&Path::new(c).join("x")).is_none()))
                .map(|s| clean_name(&s))
                .unwrap_or_else(|| "Geral".into());
            let name = clean_name(&p.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default());
            out.push((kind, IrEntry { path: p, folder, name }));
        }
    }
    // a ordem é a das pastas (alfabética, como antes): cada pasta fica junta na seleção
    let mut count = [0usize; 4];
    out.retain(|(k, _)| {
        let c = &mut count[*k as usize];
        *c += 1;
        *c <= 999
    });
    out
}

/// Lista de um tipo (a do reverb fica em `kvfx::IR_LIST`).
pub fn list_of(kind: IrKind) -> Option<&'static Mutex<Vec<IrEntry>>> {
    match kind {
        IrKind::Cab => Some(&CAB_LIST),
        IrKind::Leslie => Some(&LESLIE_LIST),
        IrKind::Body => Some(&BODY_LIST),
        IrKind::Reverb => None,
    }
}

/// Linhas para a interface: "pasta|nome", na ordem do parâmetro.
pub fn ui_lines(entries: &[IrEntry]) -> String {
    entries.iter().map(|e| format!("{}|{}", e.folder.replace('|', " "), e.name.replace('|', " "))).collect::<Vec<_>>().join("\r\n")
}

// ---------------------------------------------------------------- preparar o IR

/// Corta o silêncio do fim, limita a duração, suaviza o corte e acerta o volume para que a
/// faixa 200 Hz–4 kHz fique perto de 0 dB (trocar de IR não pula de volume).
pub fn prepare(mut ch: Vec<Vec<f32>>, sr: f32, max_seconds: f32) -> Vec<Vec<f32>> {
    ch.truncate(2);
    let peak = ch.iter().flatten().fold(0f32, |a, v| a.max(v.abs())).max(1e-9);
    let thr = peak * 3e-4; // -70 dB
    let mut end = ch.iter().map(|c| c.len()).max().unwrap_or(0);
    while end > 1 && ch.iter().all(|c| c.get(end - 1).map_or(0.0, |v| v.abs()) < thr) {
        end -= 1;
    }
    let end = end.min((max_seconds * sr) as usize).max(1);
    for c in ch.iter_mut() {
        c.resize(end, 0.0);
    }
    let fade = ((0.005 * sr) as usize).min(end / 4);
    for c in ch.iter_mut() {
        for i in 0..fade {
            c[end - fade + i] *= 1.0 - (i + 1) as f32 / fade as f32;
        }
    }
    // ganho médio na faixa do meio
    let n = (end * 2).next_power_of_two().max(1024);
    let fft = Fft::new(n);
    let mut sum = 0f64;
    let mut cnt = 0usize;
    for c in ch.iter() {
        let mut re = vec![0f32; n];
        let mut im = vec![0f32; n];
        re[..end].copy_from_slice(c);
        fft.run(&mut re, &mut im, false);
        for k in 1..n / 2 {
            let f = k as f32 * sr / n as f32;
            if (200.0..=4000.0).contains(&f) {
                sum += (re[k] * re[k] + im[k] * im[k]) as f64;
                cnt += 1;
            }
        }
    }
    let g = if cnt > 0 && sum > 0.0 { (cnt as f64 / sum).sqrt() as f32 } else { 1.0 };
    for c in ch.iter_mut() {
        for v in c.iter_mut() {
            *v *= g;
        }
    }
    ch
}

const CAB_MAX_SECONDS: f32 = 0.5;
const LESLIE_MAX_SECONDS: f32 = 1.5;
const BODY_MAX_SECONDS: f32 = 2.0;

fn load_file(kind: IrKind, index: usize, sr: f32) -> Result<Vec<Vec<f32>>, String> {
    let list = list_of(kind).ok_or("tipo")?;
    let path = list.lock().map_err(|_| "lista")?.get(index.wrapping_sub(1)).map(|e| e.path.clone()).ok_or("IR não existe")?;
    let w = crate::wav::read(&path)?;
    let target = sr.round() as u32;
    let max = match kind {
        IrKind::Leslie => LESLIE_MAX_SECONDS,
        IrKind::Body => BODY_MAX_SECONDS,
        _ => CAB_MAX_SECONDS,
    };
    // só o pedaço que o `prepare` usa: um arquivo longo não gasta tempo com o resto
    let n = (max * sr) as usize;
    let ch: Vec<Vec<f32>> = w.channels.iter().take(2).map(|c| crate::wav::resample_ate(c, w.sample_rate, target, n)).collect();
    if ch.is_empty() || ch[0].is_empty() {
        return Err("IR vazio".into());
    }
    Ok(prepare(ch, sr, max))
}

/// Monta o convolvedor (fora da thread de áudio).
pub fn build(key: IrKey, sr: f32) -> Result<Convolver, String> {
    let ir = match key {
        IrKey::CabFactory(m) => prepare(factory_cab(m, sr), sr, CAB_MAX_SECONDS),
        IrKey::LeslieFactory => prepare(factory_leslie(sr), sr, LESLIE_MAX_SECONDS),
        IrKey::File(kind, i) => load_file(kind, i, sr)?,
    };
    Ok(Convolver::new(key, &ir, sr))
}

// ---------------------------------------------------------------- fio que carrega

enum Job {
    Load(IrKey, f32, SyncSender<Box<Convolver>>),
    Drop(Box<Convolver>),
}

fn loader() -> &'static Mutex<SyncSender<Job>> {
    static L: OnceLock<Mutex<SyncSender<Job>>> = OnceLock::new();
    L.get_or_init(|| {
        let (tx, rx) = sync_channel::<Job>(FILA);
        std::thread::Builder::new()
            .name("kv-ir-gabinete".into())
            .spawn(move || {
                for job in rx {
                    match job {
                        Job::Load(key, sr, reply) => {
                            if let Ok(c) = crate::guard::tenta("kv-ir-gabinete", || build(key, sr)) {
                                let _ = reply.send(Box::new(c));
                            }
                        }
                        Job::Drop(c) => drop(c),
                    }
                }
            })
            .expect("fio dos IRs de gabinete");
        Mutex::new(tx)
    })
}

/// Lugar de um IR num módulo (AMP, Leslie): pede, recebe e troca sem travar o áudio.
pub struct IrSlot {
    sr: f32,
    want: Option<IrKey>,
    conv: Option<Box<Convolver>>,
    tx: SyncSender<Box<Convolver>>,
    rx: Receiver<Box<Convolver>>,
    jobs: SyncSender<Job>,
    /// Convolvedor que a fila cheia não aceitou: volta para a fila no próximo `poll`, para não
    /// ser liberado na thread de áudio.
    sobra: Option<Box<Convolver>>,
}

impl IrSlot {
    /// Chamar fora da thread de áudio (cria o fio na primeira vez).
    pub fn new(sr: f32) -> Self {
        let (tx, rx) = sync_channel(4);
        let jobs = loader().lock().map(|g| g.clone()).unwrap_or_else(|e| e.into_inner().clone());
        Self { sr, want: None, conv: None, tx, rx, jobs, sobra: None }
    }

    /// Escolhe o IR (None = modelado, sem convolução).
    pub fn set(&mut self, key: Option<IrKey>) {
        if key == self.want {
            return;
        }
        self.want = key;
        if let Some(k) = key {
            if self.conv.as_ref().map(|c| c.key) != Some(k) {
                if self.jobs.try_send(Job::Load(k, self.sr, self.tx.clone())).is_err() {
                    // fila cheia: pede de novo na próxima escolha
                    self.want = None;
                }
            }
        }
    }

    pub fn wanted(&self) -> Option<IrKey> {
        self.want
    }

    /// Recebe o que ficou pronto (barato: só olha o canal).
    #[inline]
    pub fn poll(&mut self) {
        if let Some(c) = self.sobra.take() {
            self.solta(c);
        }
        while let Ok(c) = self.rx.try_recv() {
            if Some(c.key) == self.want {
                if let Some(old) = self.conv.replace(c) {
                    self.solta(old);
                }
            } else {
                self.solta(c);
            }
        }
    }

    /// Manda o convolvedor para ser liberado fora do áudio; com a fila cheia, guarda para depois.
    fn solta(&mut self, c: Box<Convolver>) {
        if let Err(TrySendError::Full(Job::Drop(c))) = self.jobs.try_send(Job::Drop(c)) {
            if self.sobra.is_none() {
                self.sobra = Some(c);
            }
        }
    }

    /// O convolvedor, se o escolhido já estiver pronto.
    #[inline]
    pub fn active(&mut self) -> Option<&mut Convolver> {
        let w = self.want?;
        self.conv.as_deref_mut().filter(|c| c.key == w)
    }
}

impl Drop for IrSlot {
    fn drop(&mut self) {
        for c in [self.conv.take(), self.sobra.take()].into_iter().flatten() {
            let _ = self.jobs.try_send(Job::Drop(c));
        }
    }
}

// ---------------------------------------------------------------- IRs de fábrica

/// Pseudoaleatório determinístico.
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f32 / u32::MAX as f32
    }
}

/// Resposta (dB) de um falante/caixa: passa-altas da ressonância do cone, picos e vales
/// (log-gaussianos), queda dos agudos e o "relevo" irregular do cone quebrando.
struct Voice {
    /// ressonância do cone (Hz) e Q
    fr: f32,
    qr: f32,
    /// queda dos agudos (Hz) e Q, aplicada duas vezes (4ª ordem)
    fc: f32,
    qc: f32,
    /// (Hz, dB, largura em oitavas)
    bumps: &'static [(f32, f32, f32)],
    /// relevo do cone: quantos picos/vales, dB máximo, semente
    ripple: (usize, f32, u32),
}

fn voice_db(v: &Voice, f: f32, ripple: &[(f32, f32, f32)]) -> f32 {
    let f = f.max(1.0);
    let hp = {
        let x = f / v.fr;
        let m = x * x / ((1.0 - x * x).powi(2) + (x / v.qr).powi(2)).sqrt();
        20.0 * m.max(1e-6).log10()
    };
    let lp = {
        let x = f / v.fc;
        let m = 1.0 / ((1.0 - x * x).powi(2) + (x / v.qc).powi(2)).sqrt();
        40.0 * m.max(1e-6).log10()
    };
    let mut db = hp + lp;
    for &(f0, g, bw) in v.bumps.iter().chain(ripple) {
        let o = (f / f0).log2() / bw;
        db += g * (-0.5 * o * o).exp();
    }
    db
}

/// Resposta de fase mínima com a magnitude dada (cepstro), `len` amostras.
fn min_phase(db: &dyn Fn(f32) -> f32, sr: f32, len: usize) -> Vec<f32> {
    let n = (len * 4).next_power_of_two().max(4096);
    let fft = Fft::new(n);
    let mut re = vec![0f32; n];
    let mut im = vec![0f32; n];
    for k in 0..=n / 2 {
        let f = k as f32 * sr / n as f32;
        // log natural da magnitude
        let lm = db(f).max(-120.0) * std::f32::consts::LN_10 / 20.0;
        re[k] = lm;
        if k > 0 && k < n / 2 {
            re[n - k] = lm;
        }
    }
    fft.run(&mut re, &mut im, true);
    let s = 1.0 / n as f32;
    // cepstro dobrado (causal)
    for i in 0..n {
        let c = re[i] * s;
        re[i] = if i == 0 || i == n / 2 {
            c
        } else if i < n / 2 {
            2.0 * c
        } else {
            0.0
        };
        im[i] = 0.0;
    }
    fft.run(&mut re, &mut im, false);
    for k in 0..n {
        let (a, b) = (re[k].exp(), im[k]);
        re[k] = a * b.cos();
        im[k] = a * b.sin();
    }
    fft.run(&mut re, &mut im, true);
    re.truncate(len);
    for v in re.iter_mut() {
        *v *= s;
    }
    re
}

fn ripple(count: usize, max_db: f32, seed: u32) -> Vec<(f32, f32, f32)> {
    let mut r = Rng(seed.wrapping_mul(2_654_435_761).max(1));
    (0..count)
        .map(|_| {
            let f = 1200.0 * (6.0f32).powf(r.next()); // 1,2 k .. 7,2 k
            let g = max_db * (2.0 * r.next() - 1.0);
            let bw = 0.06 + 0.14 * r.next();
            (f, g, bw)
        })
        .collect()
}

/// Soma uma reflexão (atraso em ms, ganho, passa-baixas de 1 polo em Hz) de `src` em `dst`.
fn add_reflection(dst: &mut [f32], src: &[f32], ms: f32, g: f32, lp_hz: f32, sr: f32) {
    let d = (ms * 0.001 * sr) as usize;
    let a = 1.0 - (-std::f32::consts::TAU * lp_hz / sr).exp();
    let mut z = 0f32;
    for i in 0..src.len() {
        z += (src[i] - z) * a;
        if let Some(o) = dst.get_mut(i + d) {
            *o += g * z;
        }
    }
}

/// Gabinete de fábrica do modelo `m` (1..6, os mesmos do AMP), microfone dinâmico perto.
pub fn factory_cab(m: u8, sr: f32) -> Vec<Vec<f32>> {
    // (voz, caixa aberta atrás?, reflexão do chão em ms)
    let (v, open, floor_ms) = match m {
        // 4 falantes de 12" na caixa de madeira do Suitcase (fechada)
        1 => (Voice { fr: 85.0, qr: 1.1, fc: 5200.0, qc: 0.75, bumps: &[(180.0, 2.5, 0.8), (2200.0, 3.0, 0.6), (650.0, -1.5, 0.7)], ripple: (9, 3.0, 11) }, false, 2.6),
        // britânico 30W: 2x12 Alnico, aberto atrás, presença forte
        2 => (Voice { fr: 100.0, qr: 1.4, fc: 6000.0, qc: 0.9, bumps: &[(2500.0, 5.0, 0.5), (800.0, 1.5, 0.8), (4200.0, 2.0, 0.3)], ripple: (11, 4.0, 22) }, true, 2.2),
        // americano limpo: 2x12, aberto atrás, médios cavados
        3 => (Voice { fr: 75.0, qr: 1.0, fc: 6500.0, qc: 0.8, bumps: &[(120.0, 3.0, 0.6), (500.0, -4.0, 0.9), (4000.0, 2.5, 0.5)], ripple: (9, 3.0, 33) }, true, 2.4),
        // duo valvulado: macio
        4 => (Voice { fr: 70.0, qr: 0.9, fc: 6000.0, qc: 0.7, bumps: &[(200.0, 2.0, 0.8), (3500.0, -2.0, 1.0), (1200.0, 1.0, 0.6)], ripple: (8, 2.5, 44) }, true, 2.8),
        // combo transistor: falantes pequenos
        5 => (Voice { fr: 150.0, qr: 0.9, fc: 5000.0, qc: 0.85, bumps: &[(1500.0, 4.0, 0.6), (400.0, -1.0, 0.8)], ripple: (10, 3.5, 55) }, true, 1.6),
        // PA limpo: faixa larga, quase plano
        _ => (Voice { fr: 50.0, qr: 0.7, fc: 14000.0, qc: 0.7, bumps: &[(3000.0, 1.0, 1.0)], ripple: (6, 1.0, 66) }, false, 3.5),
    };
    let rp = ripple(v.ripple.0, v.ripple.1, v.ripple.2);
    let len = (0.04 * sr) as usize;
    let h = min_phase(&|f| voice_db(&v, f, &rp), sr, len);
    let mut out = h.clone();
    // aberto atrás: a onda de trás volta invertida pela parede; fechado: a caixa ressoa
    if open {
        add_reflection(&mut out, &h, 1.9, -0.28, 2500.0, sr);
    } else {
        add_reflection(&mut out, &h, 1.1, 0.12, 900.0, sr);
    }
    add_reflection(&mut out, &h, floor_ms, 0.12, 4000.0, sr);
    // fim suave
    let fade = len / 4;
    for i in 0..fade {
        out[len - fade + i] *= 1.0 - i as f32 / fade as f32;
    }
    vec![out]
}

/// Caixa Leslie de fábrica: madeira da caixa, corneta, dois microfones (L/R) e a sala do
/// estúdio, curta. Estéreo.
pub fn factory_leslie(sr: f32) -> Vec<Vec<f32>> {
    let v = Voice {
        fr: 45.0,
        qr: 0.8,
        fc: 6800.0,
        qc: 0.9,
        bumps: &[(95.0, 3.0, 0.5), (400.0, -2.5, 0.8), (1800.0, 3.0, 0.7), (3200.0, -1.5, 0.4)],
        ripple: (7, 2.0, 77),
    };
    let rp = ripple(v.ripple.0, v.ripple.1, v.ripple.2);
    let len = (0.42 * sr) as usize;
    let h = min_phase(&|f| voice_db(&v, f, &rp), sr, (0.03 * sr) as usize);
    let mut out = Vec::new();
    for (c, refl) in [[4.1f32, 7.9, 12.3, 18.7, 26.0], [5.3, 9.4, 14.1, 21.2, 29.5]].iter().enumerate() {
        let mut y = vec![0f32; len];
        y[..h.len()].copy_from_slice(&h);
        // primeiras reflexões (paredes, teto), cada vez mais escuras
        for (j, &ms) in refl.iter().enumerate() {
            let g = 0.32 * 0.72f32.powi(j as i32) * if j % 2 == 1 { -1.0 } else { 1.0 };
            add_reflection(&mut y, &h, ms, g, 6000.0 / (1.0 + j as f32 * 0.6), sr);
        }
        // cauda difusa da sala (RT60 ~0,35 s), escura
        let mut r = Rng(1234 + c as u32 * 77);
        let start = (0.02 * sr) as usize;
        let k = (-6.91 / (0.35 * sr)).exp();
        let a = 1.0 - (-std::f32::consts::TAU * 3500.0 / sr).exp();
        let (mut env, mut z) = (0.05f32, 0f32);
        for i in start..len {
            z += ((r.next() - 0.5) * env - z) * a;
            y[i] += z;
            env *= k;
        }
        out.push(y);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn noise(n: usize, seed: u32) -> Vec<f32> {
        let mut r = Rng(seed);
        (0..n).map(|_| r.next() - 0.5).collect()
    }

    #[test]
    fn convolution_is_exact_and_without_delay() {
        // IR estéreo de 5000 amostras: passa pelas três etapas
        let hl: Vec<f32> = (0..5000).map(|i| ((i as f32) * 0.37).sin() * (-(i as f32) / 900.0).exp()).collect();
        let hr: Vec<f32> = (0..5000).map(|i| ((i as f32) * 0.21).cos() * (-(i as f32) / 700.0).exp()).collect();
        let mut c = Convolver::new(IrKey::LeslieFactory, &[hl.clone(), hr.clone()], SR);
        let xl = noise(9000, 3);
        let xr = noise(9000, 9);
        let mut err = 0f32;
        let mut peak = 0f32;
        for t in 0..xl.len() {
            let y = c.run([xl[t], xr[t]]);
            for (ch, (x, h)) in [(&xl, &hl), (&xr, &hr)].into_iter().enumerate() {
                let mut d = 0f32;
                for (j, hv) in h.iter().enumerate().take(t + 1) {
                    d += hv * x[t - j];
                }
                err = err.max((y[ch] - d).abs());
                peak = peak.max(d.abs());
            }
        }
        assert!(err < 1e-4 * peak.max(1.0), "erro {err} pico {peak}");
    }

    #[test]
    fn short_ir_has_no_extra_stage() {
        let c = Convolver::new(IrKey::CabFactory(1), &[vec![1.0, 0.5]], SR);
        assert!(c.mid.is_none() && c.tail.is_none());
    }

    #[test]
    fn factory_irs_are_sane() {
        for m in 1..=6u8 {
            let ir = prepare(factory_cab(m, SR), SR, CAB_MAX_SECONDS);
            assert!(ir[0].iter().all(|v| v.is_finite()));
            // energia concentrada no começo (fase mínima)
            let e: f32 = ir[0].iter().map(|v| v * v).sum();
            let e5: f32 = ir[0][..(0.005 * SR) as usize].iter().map(|v| v * v).sum();
            assert!(e5 > 0.7 * e, "modelo {m}: {e5}/{e}");
        }
        let l = prepare(factory_leslie(SR), SR, LESLIE_MAX_SECONDS);
        assert_eq!(l.len(), 2);
        assert_ne!(l[0], l[1]);
        assert!(l[0].len() > SPLIT, "a Leslie usa a cauda");
    }

    #[test]
    fn classify_by_folder_and_duration() {
        let dir = std::env::temp_dir().join("kv_ir_classify");
        let _ = std::fs::remove_dir_all(&dir);
        let mk = |rel: &str, secs: f32| {
            let p = dir.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            let x = vec![0.1f32; (secs * 48_000.0) as usize];
            crate::wav::write_pcm(&p, 48_000, 16, &[&x], None).unwrap();
        };
        mk("IR/Gabinete/Rhodes Suitcase/SM57_centro.wav", 0.1);
        mk("IR/Leslie/122/Estudio.wav", 0.8);
        mk("IR/Reverb/Salas/Sala_grande.wav", 2.0);
        mk("IR/Corpo/Piano/Tampo.wav", 0.2);
        mk("IR antigo/curto.wav", 0.1);
        mk("IR antigo/longo.wav", 1.0);
        let roots = vec![dir.join("IR"), dir.join("IR antigo")];
        let got = classify(&roots, &wav_seconds);
        let find = |n: &str| got.iter().find(|(_, e)| e.name == n).unwrap().clone();
        let (k, e) = find("SM57 centro");
        assert_eq!((k, e.folder.as_str()), (IrKind::Cab, "Rhodes Suitcase"));
        assert_eq!(find("Estudio").0, IrKind::Leslie);
        assert_eq!(find("Estudio").1.folder, "122");
        assert_eq!(find("Sala grande").0, IrKind::Reverb);
        assert_eq!(find("Tampo").0, IrKind::Body);
        assert_eq!(find("curto").0, IrKind::Cab);
        assert_eq!(find("longo").0, IrKind::Reverb);
        assert_eq!(find("curto").1.folder, "Geral");
        assert!((wav_seconds(&dir.join("IR/Leslie/122/Estudio.wav")).unwrap() - 0.8).abs() < 1e-3);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn slot_loads_in_background() {
        let mut s = IrSlot::new(SR);
        s.set(Some(IrKey::CabFactory(2)));
        for _ in 0..500 {
            s.poll();
            if s.active().is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(s.active().is_some());
        s.set(None);
        assert!(s.active().is_none());
    }
}
