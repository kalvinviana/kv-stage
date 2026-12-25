//! Motor de piano próprio do KV Stage. Toca as amostras originais dos arquivos `.npno` da Nord
//! (lidas pelo leitor do KV, `nordfile.rs`).
//!
//! - Reamostragem de qualidade (sinc com janela de Kaiser) de 35 kHz para a taxa do áudio:
//!   não abafa os agudos nem cria chiado acima de 17 kHz.
//! - Camadas de força: no arquivo, a camada 0 é a mais forte; a força tocada escolhe duas
//!   camadas vizinhas e mistura as duas (transição suave, sem degrau).
//! - Pedal: com o pedal pisado (e STR RES ligado) a nota usa as amostras gravadas com o abafador
//!   levantado (ressonância real das cordas); ao soltar a tecla toca a soltura gravada.
//! - Abafadores: o tempo de abafar depende da região; as teclas mais agudas não têm abafador.
//! - Loop do fim da amostra com o decaimento do arquivo (notas longas continuam soando).
//! - TIMBRE, DYN COMP, KB TOUCH, ACOUSTICS (STR RES, SOFT REL) e UNISON.
//! - Carrega em segundo plano e troca de piano sem cortar as notas que estão soando.

use crate::nordfile::{Npno, NPNO_RATE};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI32, Ordering};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender, TrySendError};

/// Capacidade dos canais com a thread de áudio: `sync_channel` reserva a fila na criação, e
/// `try_send` não aloca (o canal sem limite aloca um bloco novo a cada ~31 mensagens).
const FILA: usize = 64;
use std::sync::Arc;

pub const STATUS_EMPTY: i32 = 0;
pub const STATUS_LOADING: i32 = 1;
pub const STATUS_READY: i32 = 2;
pub const STATUS_ERROR: i32 = -1;

const KIND_NORMAL: u8 = 0;
const KIND_DAMPER: u8 = 1;
const KIND_RELEASE: u8 = 2;

/// Amostras a mais no fim de cada amostra (zeros) para o filtro de reamostragem.
const PAD: usize = 16;

/// Loop que termina no último quadro (todas as amostras Nord e os SFZ com o loop no fim): o espaço
/// depois do fim recebe o começo do loop, para a leitura (16 pontos) continuar sem degrau ao dar a volta.
fn pad_do_loop(pcm: &mut [i16], frames: usize, looping: Option<(usize, usize)>) {
    if let Some((ls, le)) = looping {
        if le == frames && le > ls && pcm.len() >= (frames + PAD) * 2 {
            for j in 0..PAD {
                let o = ls + j % (le - ls);
                pcm[2 * (frames + j)] = pcm[2 * o];
                pcm[2 * (frames + j) + 1] = pcm[2 * o + 1];
            }
        }
    }
}
const MAX_VOICES: usize = 160;
/// Atualizações por segundo do decaimento do loop (firmware da Nord: metade de 43402,34375 Hz).
const LOOP_UPDATES_PER_SECOND: f64 = 43_402.343_75 / 2.0;
/// Nível geral do piano (as amostras vêm com pico perto de 0,65).
const MASTER: f32 = 0.5;
/// Passo do `att` das gravações Nord, em dB (ver `camada_do_nivel`).
const PASSO_ATT_DB: f32 = 0.375;
/// una corda: a força que a nota passa a ter (o martelo pega menos cordas). Cerca de 3 a 4 dB
/// mais baixo e com a gravação de uma batida mais leve, mais escura.
const UNA_CORDA: f32 = 0.75;
/// piano de armário: o pedal da esquerda aproxima os martelos (meia batida), sem mudar de corda
const MEIA_BATIDA: f32 = 0.87;

// ---------------- reamostragem ----------------

const TAPS: usize = 16; // 8 de cada lado
const PHASES: usize = 256;

/// Tabela do filtro: para cada fase (0..PHASES) os TAPS coeficientes.
fn sinc_table() -> Vec<f32> {
    fn bessel_i0(x: f64) -> f64 {
        let mut s = 1.0;
        let mut t = 1.0;
        for k in 1..30 {
            t *= (x / (2.0 * k as f64)).powi(2);
            s += t;
        }
        s
    }
    let beta = 7.0;
    let cutoff = 0.92; // fração do Nyquist da amostra (~16 kHz numa amostra de 35 kHz)
    let half = (TAPS / 2) as f64;
    let mut t = vec![0f32; (PHASES + 1) * TAPS];
    for p in 0..=PHASES {
        let frac = p as f64 / PHASES as f64;
        let mut sum = 0.0;
        let mut row = [0f64; TAPS];
        for (k, c) in row.iter_mut().enumerate() {
            // posição do tap em relação ao ponto lido: taps em -7..=8
            let x = (k as f64 - (half - 1.0)) - frac;
            let s = if x.abs() < 1e-9 { cutoff } else { (std::f64::consts::PI * cutoff * x).sin() / (std::f64::consts::PI * x) };
            let w = x / half;
            let win = if w.abs() >= 1.0 { 0.0 } else { bessel_i0(beta * (1.0 - w * w).sqrt()) / bessel_i0(beta) };
            *c = s * win;
            sum += *c;
        }
        for k in 0..TAPS {
            t[p * TAPS + k] = (row[k] / sum) as f32;
        }
    }
    t
}

// ---------------- banco de amostras ----------------

struct Stroke {
    att: u8,
    sr: f32,
    frames: usize,
    /// estéreo intercalado, `(frames + PAD) * 2` amostras, escala 8192 = 1.0
    pcm: Box<[i16]>,
    looping: Option<(usize, usize)>,
    /// decaimento por atualização dentro do loop
    loop_x: f64,
    /// nota de origem própria (SFZ); `None` = a da tecla (Nord)
    root: Option<u8>,
    tune: f32,
    /// opcodes do SFZ que mudam como a amostra toca (os arquivos Nord não têm)
    sfz: SfzExtra,
}

/// O que um SFZ (ou Decent Sampler) pode pedir além de tecla, força e loop. O padrão é o
/// comportamento de sempre, então os arquivos Nord e os SFZ antigos tocam igual.
#[derive(Clone, Copy)]
struct SfzExtra {
    /// `offset`: começa a tocar deste quadro
    offset: usize,
    /// `ampeg_attack`: subida do volume, em segundos (0 = na hora)
    attack: f32,
    /// `ampeg_release`: soltura em segundos, no lugar da soltura de piano do KV
    release: Option<f32>,
    /// `pitch_keytrack`: cents por tecla (100 = normal, 0 = a mesma altura em todas)
    keytrack: f32,
    /// `loop_mode=one_shot`: toca até o fim, mesmo soltando a tecla
    one_shot: bool,
    /// `seq_position` (1..): a vez desta amostra no round robin; 0 = sem round robin
    seq: u8,
    /// `seq_length`: quantas amostras o round robin tem
    seq_len: u8,
    /// `lorand`/`hirand`: faixa do sorteio (0..1)
    rand: (f32, f32),
}

impl Default for SfzExtra {
    fn default() -> Self {
        Self { offset: 0, attack: 0.0, release: None, keytrack: 100.0, one_shot: false, seq: 0, seq_len: 0, rand: (0.0, 1.0) }
    }
}

impl SfzExtra {
    fn alterna(&self) -> bool {
        self.seq_len > 1 || self.rand != (0.0, 1.0)
    }
}

#[derive(Default, Clone)]
struct KeyMap {
    root: Option<u8>,
    cents: f32,
    /// índices de amostras, da mais forte (att 0) para a mais fraca
    normal: Vec<u16>,
    damper: Vec<u16>,
    release: Vec<u16>,
    /// round robin: amostra escolhida -> todas as que se alternam com ela (SFZ `seq_length` ou
    /// `lorand`/`hirand`); vazio na maioria dos arquivos
    alt: Vec<(u16, Box<[u16]>)>,
}

pub struct Bank {
    pub name: String,
    strokes: Vec<Stroke>,
    keys: Vec<KeyMap>,
    /// as camadas dizem até que força (MIDI) cada uma vale (arquivos SFZ): `att` = 127 - última força
    faixas: bool,
    /// piano de armário (Upright): o pedal da esquerda só aproxima os martelos (meia batida)
    pub armario: bool,
}

impl Bank {
    pub fn from_npno_bytes(bytes: &[u8]) -> Result<Self, String> {
        let inst = Npno::parse(bytes)?;
        let n = inst.strokes.len();
        // decodifica em paralelo
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16);
        let mut slots: Vec<Option<Result<Stroke, String>>> = (0..n).map(|_| None).collect();
        std::thread::scope(|sc| {
            let chunk = n.div_ceil(threads).max(1);
            for (ci, out) in slots.chunks_mut(chunk).enumerate() {
                let inst = &inst;
                sc.spawn(move || {
                    for (j, slot) in out.iter_mut().enumerate() {
                        let s = &inst.strokes[ci * chunk + j];
                        *slot = Some(inst.decode(s, bytes).map(|(l, r)| {
                            let frames = l.len();
                            let r = r.as_deref().unwrap_or(&l);
                            let mut pcm = vec![0i16; (frames + PAD) * 2];
                            for i in 0..frames {
                                pcm[2 * i] = (l[i] * 8192.0).round().clamp(-32768.0, 32767.0) as i16;
                                pcm[2 * i + 1] = (r[i] * 8192.0).round().clamp(-32768.0, 32767.0) as i16;
                            }
                            let looping = match (s.loop_start, s.loop_end) {
                                (Some(a), Some(b)) if (b as usize) > (a as usize) + 8 && (b as usize) <= frames => {
                                    Some((a as usize, b as usize))
                                }
                                _ => None,
                            };
                            pad_do_loop(&mut pcm, frames, looping);
                            Stroke {
                                att: s.att,
                                sr: NPNO_RATE as f32,
                                frames,
                                pcm: pcm.into_boxed_slice(),
                                looping,
                                loop_x: 2.0 * f64::from(s.loop_decay.min(0).unsigned_abs()) / 16_777_216.0,
                                root: None,
                                tune: 0.0,
                                sfz: SfzExtra::default(),
                            }
                        }));
                    }
                });
            }
        });
        let mut strokes = Vec::with_capacity(n);
        let mut meta = Vec::with_capacity(n);
        for (i, slot) in slots.into_iter().enumerate() {
            let s = slot.ok_or("amostra não decodificada")??;
            meta.push((inst.strokes[i].root, inst.strokes[i].kind, s.att));
            strokes.push(s);
        }
        let mut keys = vec![KeyMap::default(); 128];
        for note in 0..128u8 {
            let Some(root) = inst.root_for(note) else { continue };
            let pick = |kind: u8| {
                let mut v: Vec<(u8, u16)> = meta
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| m.0 == root && m.1 == kind)
                    .map(|(i, m)| (m.2, i as u16))
                    .collect();
                v.sort();
                v.into_iter().map(|x| x.1).collect::<Vec<_>>()
            };
            let mut normal = pick(KIND_NORMAL);
            let damper = pick(KIND_DAMPER);
            if normal.is_empty() {
                normal = damper.clone();
            }
            keys[note as usize] = KeyMap {
                root: Some(root),
                cents: f32::from(inst.cents[note as usize]),
                normal,
                damper,
                release: pick(KIND_RELEASE),
                alt: Vec::new(),
            };
        }
        if keys.iter().all(|k| k.normal.is_empty()) {
            return Err("o arquivo não tem notas".into());
        }
        let name = if inst.long_name.is_empty() { inst.name.split('#').next().unwrap_or("").trim().to_string() } else { inst.long_name.clone() };
        Ok(Self { name, strokes, keys, faixas: false, armario: false })
    }

    /// Amostras da Nord Sample Library (`.nsmp4`/`.nsmp3`): as zonas dizem que teclas e que faixa
    /// de força cada amostra cobre; cada amostra tem a própria nota de origem e o loop até o fim.
    pub fn from_nsmp_bytes(bytes: &[u8]) -> Result<Self, String> {
        let smp = crate::nordfile::Nsmp::parse(bytes)?;
        let mut strokes = Vec::with_capacity(smp.strokes.len());
        for s in &smp.strokes {
            let frames = s.left.len();
            let r = s.right.as_deref().unwrap_or(&s.left);
            let g = 8192.0 * 10f32.powf(s.gain_db.clamp(-40.0, 24.0) / 20.0);
            let mut pcm = vec![0i16; (frames + PAD) * 2];
            for i in 0..frames {
                pcm[2 * i] = (s.left[i] * g).round().clamp(-32768.0, 32767.0) as i16;
                pcm[2 * i + 1] = (r[i] * g).round().clamp(-32768.0, 32767.0) as i16;
            }
            let looping = s.loop_start.filter(|&a| frames > a + 8).map(|a| (a, frames));
            pad_do_loop(&mut pcm, frames, looping);
            strokes.push(Stroke {
                att: 0,
                sr: s.rate.max(1) as f32,
                frames,
                pcm: pcm.into_boxed_slice(),
                looping,
                loop_x: 0.0,
                root: Some(s.root),
                tune: 0.0,
                sfz: SfzExtra::default(),
            });
        }
        // zona -> amostra (pelo id); sem mapa, cada amostra cobre as teclas até a próxima
        let mut zones: Vec<(u8, u8, u8, usize)> = smp
            .zones
            .iter()
            .filter_map(|z| {
                let i = smp.strokes.iter().position(|s| s.id == z.stroke_id)?;
                let (lo, hi) = (z.lo.min(z.hi), z.lo.max(z.hi));
                Some((lo, hi, z.vel_hi.max(z.vel_lo), i))
            })
            .collect();
        if zones.is_empty() {
            let mut order: Vec<usize> = (0..smp.strokes.len()).collect();
            order.sort_by_key(|&i| smp.strokes[i].root);
            for (k, &i) in order.iter().enumerate() {
                let lo = if k == 0 { 0 } else { smp.strokes[order[k - 1]].root.saturating_add(1) };
                let hi = if k + 1 == order.len() { 127 } else { smp.strokes[i].root };
                zones.push((lo, hi.max(lo), 127, i));
            }
        }
        for (_, _, vel, i) in &zones {
            let s = &mut strokes[*i];
            // camada de força: a amostra da faixa mais alta é a "mais forte" (att 0)
            s.att = s.att.max(127 - (*vel).min(127));
        }
        let mut keys = vec![KeyMap::default(); 128];
        for note in 0..128u8 {
            let mut v: Vec<(u8, u16)> =
                zones.iter().filter(|z| z.0 <= note && note <= z.1).map(|z| (127 - z.2.min(127), z.3 as u16)).collect();
            v.sort();
            v.dedup_by_key(|x| x.0);
            let normal: Vec<u16> = v.into_iter().map(|x| x.1).collect();
            if normal.is_empty() {
                continue;
            }
            let root = strokes[normal[0] as usize].root;
            keys[note as usize] = KeyMap { root, cents: 0.0, normal, damper: Vec::new(), release: Vec::new(), alt: Vec::new() };
        }
        if keys.iter().all(|k| k.normal.is_empty()) {
            return Err("as amostras não cobrem nenhuma tecla".into());
        }
        let name = if smp.name.is_empty() { "Amostra Nord".to_string() } else { smp.name.clone() };
        Ok(Self { name, strokes, keys, faixas: false, armario: false })
    }

    pub fn memory_bytes(&self) -> usize {
        self.strokes.iter().map(|s| s.pcm.len() * 2).sum()
    }
}

pub fn load_bank(path: &Path) -> Result<Bank, String> {
    let mut b = abre_banco(path)?;
    // armário pelo nome (pastas e arquivo); o .npno já olhou também o tipo gravado no cabeçalho
    b.armario |= crate::nordlib::piano_category(&path.to_string_lossy(), &[]) == "Upright";
    Ok(b)
}

fn abre_banco(path: &Path) -> Result<Bank, String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        // arquivo solto ou timbre dentro de um backup/pacote Nord ("backup.ns4b::Piano/X.npno")
        "npno" => {
            let bytes = crate::nordlib::read_source(path)?;
            let mut b = Bank::from_npno_bytes(&bytes)?;
            b.armario = crate::nordlib::piano_category(&path.to_string_lossy(), &bytes[..bytes.len().min(16)]) == "Upright";
            Ok(b)
        }
        "nsmp4" | "nsmp3" | "nsmp" => Bank::from_nsmp_bytes(&crate::nordlib::read_source(path)?),
        "sfz" => Bank::from_sfz(path),
        "dspreset" => {
            let xml = crate::fontes::ler_texto(path)?;
            let regions = crate::fontes::dspreset_regions(&xml);
            Bank::from_regions(stem(path), &regions, path.parent().unwrap_or(Path::new(".")), &|p| crate::wav::read(p))
        }
        "sf2" => {
            let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
            let sf = crate::fontes::sf2_read(&bytes, 0)?;
            let samples = &sf.samples;
            Bank::from_regions(stem(path), &sf.regions, Path::new(""), &|p| {
                let i: usize = p.to_string_lossy().trim_start_matches("sf2:").parse().map_err(|_| "SF2: amostra".to_string())?;
                samples.get(i).cloned().ok_or_else(|| "SF2: amostra".to_string())
            })
        }
        "wav" | "flac" => {
            let regions = crate::fontes::single_file_regions(path);
            Bank::from_regions(stem(path), &regions, path.parent().unwrap_or(Path::new(".")), &|p| crate::wav::read(p))
        }
        "" if path.is_dir() => {
            let regions = crate::fontes::folder_regions(path);
            if regions.is_empty() {
                return Err("a pasta não tem amostras com a nota no nome (ex.: Piano C4.wav)".into());
            }
            let name = path.file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            Bank::from_regions(name, &regions, path, &|p| crate::wav::read(p))
        }
        _ => Err(format!("o piano do KV ainda não abre arquivos .{ext}")),
    }
}

// ---------------- SFZ ----------------

#[derive(Clone, Default)]
pub(crate) struct SfzRegion {
    op: std::collections::HashMap<String, String>,
}

fn note_number(v: &str) -> Option<u8> {
    let v = v.trim();
    if let Ok(n) = v.parse::<i32>() {
        return u8::try_from(n.clamp(0, 127)).ok();
    }
    // nomes como c4, f#3, eb2 (c4 = 60)
    let b = v.to_lowercase();
    let mut it = b.chars();
    let base = match it.next()? {
        'c' => 0,
        'd' => 2,
        'e' => 4,
        'f' => 5,
        'g' => 7,
        'a' => 9,
        'b' => 11,
        _ => return None,
    };
    let rest: String = it.collect();
    let (acc, oct) = if let Some(r) = rest.strip_prefix('#') {
        (1, r)
    } else if let Some(r) = rest.strip_prefix('b') {
        (-1, r)
    } else {
        (0, rest.as_str())
    };
    let o: i32 = oct.parse().ok()?;
    u8::try_from((12 * (o + 1) + base + acc).clamp(0, 127)).ok()
}

/// Lê o texto SFZ e devolve as regiões com os opcodes herdados (<control>, <global>,
/// <master>, <group>).
pub(crate) fn parse_sfz(text: &str) -> Vec<SfzRegion> {
    use std::collections::HashMap;
    // tira comentários e aplica os #define ($NOME valor), como no SFZ v2 / ARIA
    let mut clean = String::with_capacity(text.len());
    let mut defines: Vec<(String, String)> = Vec::new();
    // comentário de bloco /* ... */ (pode ocupar várias linhas): some, ficam só as quebras de linha
    let mut sem_bloco = String::with_capacity(text.len());
    let mut resto = text;
    while let Some(a) = resto.find("/*") {
        sem_bloco.push_str(&resto[..a]);
        let fim = resto[a + 2..].find("*/").map_or(resto.len(), |e| a + 2 + e + 2);
        sem_bloco.extend(resto[a..fim].chars().filter(|&c| c == '\n'));
        resto = &resto[fim..];
    }
    sem_bloco.push_str(resto);
    for line in sem_bloco.lines() {
        let l = match line.find("//") {
            Some(i) => &line[..i],
            None => line,
        };
        let t = l.trim_start();
        if let Some(d) = t.strip_prefix("#define") {
            let mut it = d.split_whitespace();
            if let (Some(k), Some(v)) = (it.next(), it.next()) {
                defines.push((k.to_string(), v.to_string()));
                // o nome mais longo primeiro ($EXT2 antes de $EXT)
                defines.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
            }
            clean.push('\n');
            continue;
        }
        let mut l = l.to_string();
        if l.contains('$') {
            for (k, v) in &defines {
                l = l.replace(k.as_str(), v);
            }
        }
        clean.push_str(&l);
        clean.push('\n');
    }
    let mut control: HashMap<String, String> = HashMap::new();
    let mut global: HashMap<String, String> = HashMap::new();
    let mut master: HashMap<String, String> = HashMap::new();
    let mut group: HashMap<String, String> = HashMap::new();
    let mut cur: Option<HashMap<String, String>> = None;
    let mut level = "";
    let mut out = Vec::new();
    let flush_region = |cur: &mut Option<HashMap<String, String>>, out: &mut Vec<SfzRegion>| {
        if let Some(r) = cur.take() {
            out.push(SfzRegion { op: r });
        }
    };
    // separa em cabeçalhos <x> e pares chave=valor (valores podem ter espaços: sample=)
    let mut i = 0;
    let b = clean.as_bytes();
    while i < b.len() {
        if b[i] == b'<' {
            let Some(j) = clean[i..].find('>') else { break };
            let h = clean[i + 1..i + j].trim().to_lowercase();
            flush_region(&mut cur, &mut out);
            match h.as_str() {
                "region" => {
                    let mut r = control.clone();
                    r.extend(global.clone());
                    r.extend(master.clone());
                    r.extend(group.clone());
                    cur = Some(r);
                    level = "region";
                }
                "group" => {
                    group.clear();
                    level = "group";
                }
                "master" => {
                    master.clear();
                    group.clear();
                    level = "master";
                }
                "global" => {
                    global.clear();
                    master.clear();
                    group.clear();
                    level = "global";
                }
                "control" => {
                    level = "control";
                }
                _ => level = "other",
            }
            i += j + 1;
            continue;
        }
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        // chave
        let start = i;
        while i < b.len() && b[i] != b'=' && !b[i].is_ascii_whitespace() && b[i] != b'<' {
            i += 1;
        }
        if i >= b.len() || b[i] != b'=' {
            continue;
        }
        let key = clean[start..i].trim().to_lowercase();
        i += 1;
        // valor: até o próximo "chave=" ou "<" ou fim da linha
        let vstart = i;
        let mut vend = i;
        let mut k = i;
        while k < b.len() && b[k] != b'<' && b[k] != b'\n' {
            if b[k] == b'=' {
                // volta até o espaço antes da chave seguinte
                let mut s = k;
                while s > vstart && !b[s - 1].is_ascii_whitespace() {
                    s -= 1;
                }
                vend = s;
                break;
            }
            k += 1;
            vend = k;
        }
        let val = clean[vstart..vend].trim().to_string();
        i = vend.max(vstart);
        let target = match level {
            "region" => cur.as_mut(),
            "group" => Some(&mut group),
            "master" => Some(&mut master),
            "global" => Some(&mut global),
            "control" => Some(&mut control),
            _ => None,
        };
        if let Some(t) = target {
            // `key` vale por lokey, hikey e pitch_keycenter juntos, no mesmo nível (uma região com
            // key=64 dentro de um grupo com lokey=62 toca só na 64)
            if key == "key" {
                for k in ["lokey", "hikey", "pitch_keycenter"] {
                    t.insert(k.into(), val.clone());
                }
            }
            t.insert(key, val);
        }
    }
    flush_region(&mut cur, &mut out);
    out
}

fn stem(path: &Path) -> String {
    path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default()
}

impl Bank {
    pub fn from_sfz(path: &Path) -> Result<Self, String> {
        let text = crate::fontes::ler_texto(path)?;
        let regions: Vec<crate::fontes::Region> = parse_sfz(&text).into_iter().map(|r| r.op).collect();
        if regions.is_empty() {
            return Err("SFZ sem regiões".into());
        }
        let dir = path.parent().unwrap_or(Path::new("."));
        Self::from_regions(stem(path), &regions, dir, &|p| crate::wav::read(p))
    }

    /// Monta o instrumento a partir de regiões no formato do SFZ (SFZ, Decent Sampler, SoundFont,
    /// WAV/FLAC). `load` abre cada amostra pelo caminho (pasta `dir` + "sample").
    pub fn from_regions(name: String, regions: &[crate::fontes::Region], dir: &Path, load: &(dyn Fn(&Path) -> Result<crate::wav::Wav, String> + Sync)) -> Result<Self, String> {
        if regions.is_empty() {
            return Err("instrumento sem regiões".into());
        }
        struct R {
            file: PathBuf,
            lo: u8,
            hi: u8,
            root: u8,
            lovel: u8,
            hivel: u8,
            kind: u8,
            tune: f32,
            gain: f32,
            lp: Option<(usize, usize)>,
            lp_on: Option<bool>,
            pan: f32,
            sfz: SfzExtra,
        }
        let mut list = Vec::new();
        for r in regions {
            let get = |k: &str| r.get(k).map(|s| s.as_str());
            let Some(sample) = get("sample") else { continue };
            let default_path = get("default_path").unwrap_or("");
            let file = crate::fontes::sample_path(dir, &format!("{default_path}{sample}"));
            let key = get("key").and_then(note_number);
            let lo = get("lokey").and_then(note_number).or(key).unwrap_or(0);
            let hi = get("hikey").and_then(note_number).or(key).unwrap_or(127);
            let root = get("pitch_keycenter").and_then(note_number).or(key).unwrap_or(60);
            let num = |k: &str, d: f32| get(k).and_then(|v| v.trim().parse::<f32>().ok()).unwrap_or(d);
            let trigger = get("trigger").unwrap_or("attack").to_lowercase();
            if trigger == "first" || trigger == "legato" {
                continue;
            }
            let locc64 = num("locc64", 0.0);
            let hicc64 = num("hicc64", 127.0);
            let kind = if trigger.starts_with("release") {
                KIND_RELEASE
            } else if locc64 >= 64.0 {
                KIND_DAMPER
            } else {
                let _ = hicc64;
                KIND_NORMAL
            };
            let modo = get("loop_mode").or(get("loopmode")).map(str::to_lowercase);
            let lp_on = modo.as_deref().map(|m| matches!(m, "loop_continuous" | "loop_sustain"));
            let segundos = |k: &str| get(k).and_then(|v| v.trim().parse::<f32>().ok()).filter(|t| t.is_finite()).map(|t| t.clamp(0.0, 100.0));
            let seq_len = num("seq_length", 1.0).clamp(1.0, 100.0) as u8;
            let sfz = SfzExtra {
                offset: num("offset", 0.0).max(0.0) as usize,
                attack: segundos("ampeg_attack").unwrap_or(0.0),
                release: segundos("ampeg_release"),
                keytrack: num("pitch_keytrack", 100.0).clamp(-1200.0, 1200.0),
                one_shot: modo.as_deref() == Some("one_shot"),
                seq: if seq_len > 1 { num("seq_position", 1.0).clamp(1.0, 100.0) as u8 } else { 0 },
                seq_len,
                rand: (num("lorand", 0.0).clamp(0.0, 1.0), num("hirand", 1.0).clamp(0.0, 1.0)),
            };
            // no SFZ (e no Decent Sampler) loop_end é o último quadro do loop, como no smpl do WAV:
            // aqui o fim é o quadro seguinte
            let lp = match (get("loop_start").and_then(|v| v.parse().ok()), get("loop_end").and_then(|v| v.parse::<usize>().ok())) {
                (Some(a), Some(b)) if b >= a => Some((a, b + 1)),
                _ => None,
            };
            list.push(R {
                file,
                lo,
                hi,
                root,
                lovel: num("lovel", 1.0).clamp(0.0, 127.0) as u8,
                hivel: num("hivel", 127.0).clamp(0.0, 127.0) as u8,
                kind,
                tune: num("tune", 0.0) + 100.0 * num("transpose", 0.0),
                gain: 10f32.powf(num("volume", 0.0) / 20.0) * num("amplitude", 100.0) / 100.0,
                lp,
                lp_on,
                pan: num("pan", 0.0).clamp(-100.0, 100.0),
                sfz,
            });
        }
        if list.is_empty() {
            return Err("SFZ sem amostras".into());
        }
        // cada arquivo é lido uma vez só (várias regiões podem usar o mesmo)
        let mut files: Vec<PathBuf> = list.iter().map(|r| r.file.clone()).collect();
        files.sort();
        files.dedup();
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(1, 16);
        let mut wavs: Vec<Option<Result<crate::wav::Wav, String>>> = (0..files.len()).map(|_| None).collect();
        std::thread::scope(|sc| {
            let chunk = files.len().div_ceil(threads).max(1);
            for (ci, out) in wavs.chunks_mut(chunk).enumerate() {
                let files = &files;
                sc.spawn(move || {
                    for (j, slot) in out.iter_mut().enumerate() {
                        *slot = Some(load(&files[ci * chunk + j]));
                    }
                });
            }
        });
        let wavs: Vec<Result<crate::wav::Wav, String>> = wavs
            .into_iter()
            .map(|w| match w {
                Some(Ok(w)) if w.frames() < 8 => Err("amostra vazia".to_string()),
                Some(w) => w,
                None => Err("não lida".to_string()),
            })
            .collect();
        // uma amostra que falta ou não abre não derruba o instrumento: as regiões dela ficam de
        // fora (anotadas no diag.txt); só sem nenhuma amostra boa é erro
        let mut primeiro_erro = None;
        for (f, w) in files.iter().zip(&wavs) {
            if let Err(e) = w {
                let msg = if e.contains(&*f.to_string_lossy()) { e.clone() } else { format!("{}: {e}", f.display()) };
                primeiro_erro.get_or_insert_with(|| msg.clone());
                crate::engine::diag::AMOSTRAS_PULADAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                if let Ok(mut g) = crate::engine::diag::ULTIMA_PULADA.lock() {
                    *g = msg;
                }
            }
        }
        list.retain(|r| wavs[files.binary_search(&r.file).unwrap()].is_ok());
        if list.is_empty() {
            return Err(primeiro_erro.unwrap_or_else(|| "SFZ sem amostras".into()));
        }
        let mut strokes = Vec::with_capacity(list.len());
        for r in &list {
            let fi = files.binary_search(&r.file).unwrap();
            let Ok(w) = &wavs[fi] else { unreachable!() };
            let frames = w.frames();
            let l = &w.channels[0];
            let rr = w.channels.get(1).unwrap_or(l);
            let mut pcm = vec![0i16; (frames + PAD) * 2];
            let g = 8192.0 * r.gain;
            // `pan` (-100 esquerda .. 100 direita): potência constante, o centro fica como está
            let (gl, gr) = if r.pan == 0.0 {
                (g, g)
            } else {
                let a = (r.pan + 100.0) / 200.0 * std::f32::consts::FRAC_PI_2;
                (g * std::f32::consts::SQRT_2 * a.cos(), g * std::f32::consts::SQRT_2 * a.sin())
            };
            for i in 0..frames {
                pcm[2 * i] = (l[i] * gl).round().clamp(-32768.0, 32767.0) as i16;
                pcm[2 * i + 1] = (rr[i] * gr).round().clamp(-32768.0, 32767.0) as i16;
            }
            let looping = if r.lp_on == Some(false) || r.kind == KIND_RELEASE || r.sfz.one_shot {
                None
            } else {
                r.lp.or(if r.lp_on == Some(true) || r.lp_on.is_none() { w.looping.map(|(a, b)| (a, b + 1)) } else { None })
                    // loop_end escrito como o número de quadros (um além do último): o loop vai até o fim
                    .map(|(a, b)| (a, if b == frames + 1 { frames } else { b }))
                    .filter(|&(a, b)| b > a + 8 && b <= frames)
            };
            pad_do_loop(&mut pcm, frames, looping);
            strokes.push(Stroke {
                att: 127 - r.hivel,
                sr: w.sample_rate as f32,
                frames,
                pcm: pcm.into_boxed_slice(),
                looping,
                loop_x: 0.0,
                root: Some(r.root),
                tune: r.tune,
                sfz: SfzExtra { offset: r.sfz.offset.min(frames.saturating_sub(16)), ..r.sfz },
            });
        }
        let mut keys = vec![KeyMap::default(); 128];
        for note in 0..128u8 {
            let pick = |kind: u8| {
                let mut v: Vec<(u8, u16)> = list
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| r.kind == kind && r.lo <= note && note <= r.hi)
                    .map(|(i, r)| (127 - r.hivel, i as u16))
                    .collect();
                v.sort();
                // uma amostra por camada de força; as outras da mesma camada só entram como round
                // robin (`seq_length`, `lorand`/`hirand`), e microfones extras ficam de fora
                let mut alts: Vec<(u16, Box<[u16]>)> = Vec::new();
                for grupo in v.chunk_by(|a, b| a.0 == b.0) {
                    let mut g: Vec<u16> = grupo.iter().map(|x| x.1).filter(|&i| list[i as usize].sfz.alterna()).collect();
                    if g.len() > 1 {
                        g.sort_by_key(|&i| (list[i as usize].sfz.seq, list[i as usize].sfz.rand.0.to_bits(), i));
                        alts.push((grupo[0].1, g.into_boxed_slice()));
                    }
                }
                v.dedup_by_key(|x| x.0);
                (v.into_iter().map(|x| x.1).collect::<Vec<_>>(), alts)
            };
            let (mut normal, mut alt) = pick(KIND_NORMAL);
            let (damper, alt_d) = pick(KIND_DAMPER);
            let (release, alt_r) = pick(KIND_RELEASE);
            if normal.is_empty() {
                normal = damper.clone();
            }
            if normal.is_empty() {
                continue;
            }
            alt.extend(alt_d);
            alt.extend(alt_r);
            let _ = list[normal[0] as usize].lovel;
            keys[note as usize] = KeyMap { root: Some(list[normal[0] as usize].root), cents: 0.0, normal, damper, release, alt };
        }
        if keys.iter().all(|k| k.normal.is_empty()) {
            return Err("o SFZ não tem notas".into());
        }
        Ok(Self { name, strokes, keys, faixas: true, armario: false })
    }
}

// ---------------- vozes ----------------

#[derive(Clone, Copy, Default)]
struct Voice {
    active: bool,
    slot: usize,
    stroke: u16,
    key: u8,
    pos: f64,
    inc: f64,
    gain: f32,
    /// tecla ainda abaixada
    held: bool,
    /// tecla solta, mas o pedal segura
    sustained: bool,
    /// é uma amostra de soltura (não abafa, só termina)
    is_release: bool,
    releasing: bool,
    rel_gain: f32,
    rel_mul: f32,
    loop_gain: f32,
    loop_mul: f32,
    /// volume da nota (força), guardado para a soltura
    note_amp: f32,
    loudness: f32,
    age: u64,
    /// cauda encurtada pelo ajuste SUSTAIN (1 = natural)
    extra: f32,
    extra_mul: f32,
    /// subida do volume do SFZ (`ampeg_attack`): 1 = já no volume cheio
    atk: f32,
    atk_inc: f32,
}

/// Uma nota do banco tocada como oscilador do synth (amostra Nord numa camada do synth): a voz do
/// synth lê a amostra na altura dela (glide, vibrato, LFO e bend mudam a velocidade de leitura) e
/// passa pelo filtro, envelopes e AMP do synth, como no Nord Stage 4.
#[derive(Clone, Copy, Default)]
pub struct SmpVoice {
    stroke: u16,
    /// posição de cada cópia do unison
    pos: [f64; 4],
    /// passo de leitura por Hz tocado
    base: f64,
    pub ok: bool,
}

impl Bank {
    /// Começa a nota `note` com a força `vel` (0..1): escolhe a camada de força e a amostra.
    pub fn smp_start(&self, note: u8, vel: f32, out_sr: f32) -> SmpVoice {
        let Some(km) = self.keys.get(note as usize & 127) else { return SmpVoice::default() };
        let Some(root) = km.root else { return SmpVoice::default() };
        if km.normal.is_empty() {
            return SmpVoice::default();
        }
        let loud = vel.clamp(0.0, 1.0).powf(1.6);
        let [(stroke, _), _] = KvPiano::layers(&km.normal, &self.strokes, loud);
        let s = &self.strokes[stroke as usize];
        let (root, cents) = match s.root {
            Some(r) => (r, s.tune),
            None => (root, km.cents),
        };
        let semis = if s.sfz.keytrack == 100.0 {
            f64::from(note) - f64::from(root) + f64::from(cents) / 100.0
        } else {
            (f64::from(note) - f64::from(root)) * f64::from(s.sfz.keytrack) / 100.0 + f64::from(cents) / 100.0
        };
        let nominal = 440.0 * 2f64.powf((f64::from(note) - 69.0) / 12.0);
        SmpVoice { stroke, pos: [0.0; 4], base: f64::from(s.sr) / f64::from(out_sr) * 2f64.powf(semis / 12.0) / nominal, ok: true }
    }

    /// Lê a cópia `k` da nota tocada em `hz` (interpolação de Hermite, estéreo) e avança.
    #[inline]
    pub fn smp_read(&self, v: &mut SmpVoice, k: usize, hz: f32) -> [f32; 2] {
        if !v.ok {
            return [0.0; 2];
        }
        let Some(s) = self.strokes.get(v.stroke as usize) else {
            v.ok = false;
            return [0.0; 2];
        };
        let p = v.pos[k];
        let i = p as usize;
        // no fim do loop o vizinho seguinte é o começo do loop (nas amostras Nord o loop vai até o
        // último quadro: sem isto a nota segura ficava muda ao chegar lá)
        let volta = s.looping.filter(|&(ls, le)| le > ls && i + 2 >= le);
        if volta.is_none() && i + 2 >= s.frames {
            return [0.0; 2];
        }
        let t = (p - i as f64) as f32;
        let pcm = &s.pcm;
        let at = |j: usize, c: usize| {
            let j = match volta {
                Some((ls, le)) if j >= le => ls + (j - le) % (le - ls),
                _ => j,
            };
            f32::from(pcm[2 * j + c])
        };
        let i0 = i.saturating_sub(1);
        let mut out = [0f32; 2];
        for (c, o) in out.iter_mut().enumerate() {
            let (y0, y1, y2, y3) = (at(i0, c), at(i, c), at(i + 1, c), at(i + 2, c));
            let c1 = 0.5 * (y2 - y0);
            let c2 = y0 - 2.5 * y1 + 2.0 * y2 - 0.5 * y3;
            let c3 = 0.5 * (y3 - y0) + 1.5 * (y1 - y2);
            *o = (((c3 * t + c2) * t + c1) * t + y1) * (MASTER / 8192.0);
        }
        let mut np = p + v.base * f64::from(hz.max(1.0));
        if let Some((ls, le)) = s.looping {
            if le > ls && np >= le as f64 {
                np = ls as f64 + (np - le as f64) % (le - ls) as f64;
            }
        }
        v.pos[k] = np;
        out
    }
}

// ---------------- filtros do timbre e efeitos internos ----------------

#[derive(Clone, Copy, Default)]
pub(crate) struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [[f32; 2]; 2],
}

impl Biquad {
    pub(crate) fn flat() -> Self {
        Self { b: [1.0, 0.0, 0.0], a: [0.0, 0.0], z: [[0.0; 2]; 2] }
    }
    pub(crate) fn shelf(sr: f32, f: f32, db: f32, high: bool) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = std::f32::consts::TAU * f / sr;
        let (c, s) = (w.cos(), w.sin());
        let alpha = s / 2.0 * std::f32::consts::SQRT_2;
        let sa = 2.0 * a.sqrt() * alpha;
        let (b0, b1, b2, a0, a1, a2) = if high {
            (
                a * ((a + 1.0) + (a - 1.0) * c + sa),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
                a * ((a + 1.0) + (a - 1.0) * c - sa),
                (a + 1.0) - (a - 1.0) * c + sa,
                2.0 * ((a - 1.0) - (a + 1.0) * c),
                (a + 1.0) - (a - 1.0) * c - sa,
            )
        } else {
            (
                a * ((a + 1.0) - (a - 1.0) * c + sa),
                2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                a * ((a + 1.0) - (a - 1.0) * c - sa),
                (a + 1.0) + (a - 1.0) * c + sa,
                -2.0 * ((a - 1.0) + (a + 1.0) * c),
                (a + 1.0) + (a - 1.0) * c - sa,
            )
        };
        Self { b: [b0 / a0, b1 / a0, b2 / a0], a: [a1 / a0, a2 / a0], z: [[0.0; 2]; 2] }
    }
    pub(crate) fn peak(sr: f32, f: f32, db: f32, q: f32) -> Self {
        let a = 10f32.powf(db / 40.0);
        let w = std::f32::consts::TAU * f / sr;
        let alpha = w.sin() / (2.0 * q);
        let c = w.cos();
        let a0 = 1.0 + alpha / a;
        Self {
            b: [(1.0 + alpha * a) / a0, -2.0 * c / a0, (1.0 - alpha * a) / a0],
            a: [-2.0 * c / a0, (1.0 - alpha / a) / a0],
            z: [[0.0; 2]; 2],
        }
    }
    /// passa-baixa de 2ª ordem (RBJ)
    pub(crate) fn lowpass(sr: f32, f: f32, q: f32) -> Self {
        let w = std::f32::consts::TAU * f.min(sr * 0.45) / sr;
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q));
        let a0 = 1.0 + alpha;
        let b1 = (1.0 - c) / a0;
        Self { b: [b1 * 0.5, b1, b1 * 0.5], a: [-2.0 * c / a0, (1.0 - alpha) / a0], z: [[0.0; 2]; 2] }
    }
    /// passa-banda de 2ª ordem com 0 dB no centro (RBJ)
    pub(crate) fn bandpass(sr: f32, f: f32, q: f32) -> Self {
        let w = std::f32::consts::TAU * f.min(sr * 0.45) / sr;
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q));
        let a0 = 1.0 + alpha;
        Self { b: [alpha / a0, 0.0, -alpha / a0], a: [-2.0 * c / a0, (1.0 - alpha) / a0], z: [[0.0; 2]; 2] }
    }
    /// passa-alta de 2ª ordem (RBJ)
    pub(crate) fn highpass(sr: f32, f: f32, q: f32) -> Self {
        let w = std::f32::consts::TAU * f / sr;
        let (c, alpha) = (w.cos(), w.sin() / (2.0 * q));
        let a0 = 1.0 + alpha;
        let b0 = (1.0 + c) / 2.0 / a0;
        Self { b: [b0, -2.0 * b0, b0], a: [-2.0 * c / a0, (1.0 - alpha) / a0], z: [[0.0; 2]; 2] }
    }
    /// Os dois canais nas pistas (e a volta do estado).
    #[cfg(target_arch = "x86_64")]
    pub(crate) fn em_pistas(&self) -> crate::simd::Bi2 {
        crate::simd::Bi2::novo(self.b, self.a, self.z)
    }
    #[cfg(target_arch = "x86_64")]
    pub(crate) fn das_pistas(&mut self, o: &crate::simd::Bi2) {
        self.z = o.estado();
    }
    /// Coeficientes e estado, para o vocoder juntar as bandas.
    #[cfg(target_arch = "x86_64")]
    pub(crate) fn partes(&mut self) -> ([f32; 5], &mut [[f32; 2]; 2]) {
        ([self.b[0], self.b[1], self.b[2], self.a[0], self.a[1]], &mut self.z)
    }
    /// Copia só os coeficientes de `o`, guardando o estado (trocar o ajuste sem estalar).
    pub(crate) fn coefs_from(&mut self, o: &Biquad) {
        self.b = o.b;
        self.a = o.a;
    }
    #[inline]
    pub(crate) fn run(&mut self, ch: usize, x: f32) -> f32 {
        let z = &mut self.z[ch];
        let y = self.b[0] * x + z[0];
        z[0] = self.b[1] * x - self.a[0] * y + z[1];
        z[1] = self.b[2] * x - self.a[1] * y;
        // tira denormais: no silêncio o estado cai até números minúsculos que deixam o cálculo
        // dezenas de vezes mais lento (FITA e TRAFO no master); abaixo de 1e-20 (-400 dB) não se ouve
        if z[0].abs() < 1e-20 {
            z[0] = 0.0;
        }
        if z[1].abs() < 1e-20 {
            z[1] = 0.0;
        }
        y
    }
}

// ---------------- o piano ----------------

enum Job {
    Load(PathBuf),
    Drop(Arc<Bank>),
}

pub struct KvPiano {
    sr: f32,
    table: Vec<f32>,
    banks: [Option<Arc<Bank>>; 2],
    current: usize,
    voices: Vec<Voice>,
    clock: u64,
    pedal_down: bool,
    jobs: SyncSender<Job>,
    ready: Receiver<Arc<Bank>>,
    /// piano novo já aberto, esperando as notas da vaga dele acabarem
    chegou: Option<Arc<Bank>>,
    /// Banco velho que a fila cheia não aceitou: volta para a fila no próximo bloco.
    sobra: Option<Arc<Bank>>,
    status: Arc<AtomicI32>,
    // ajustes do painel
    /// 0 LIGHT, 1 MEDIUM, 2 HEAVY
    pub touch: u8,
    /// 0 SOFT, 1 MID (natural), 2 BRIGHT, 3 DYNO 1, 4 DYNO 2
    timbre: u8,
    /// 0 OFF, 1..3
    pub dyn_comp: u8,
    pub str_res: bool,
    pub soft_release: bool,
    /// 0 OFF, 1..3
    unison: u8,
    eq: [Biquad; 3],
    comp_env: f32,
    uni_buf: Vec<[f32; 2]>,
    uni_w: usize,
    uni_phase: f32,
    /// ruído mecânico do pedal (0..1)
    pub pedal_noise: f32,
    /// ressonância das cordas soltas (0..1), com STR RES ligado
    pub resonance: f32,
    /// EDITAR: soltura (0 seca .. 0,5 natural .. 1 longa)
    pub release: f32,
    /// EDITAR: volume do som de soltar a tecla (0,5 = natural)
    pub release_noise: f32,
    /// EDITAR: cauda com a tecla segura (1 = natural, menor = mais curta)
    pub sustain: f32,
    /// EDITAR: abertura estéreo (1 = natural, 0 = mono)
    pub width: f32,
    /// EDITAR: ressonância do tampo/caixa (0..1)
    pub soundboard: f32,
    /// pedal de sustentação contínuo: 0 solto .. 1 no fundo (meio pedal no meio)
    pedal_level: f32,
    board: [Vec<f32>; 4],
    board_w: usize,
    board_lp: [f32; 4],
    keys_held: [bool; 128],
    noise: PedalNoise,
    res: Vec<Resonator>,
    /// amostras seguidas de saída em silêncio (abaixo de 1e-9)
    mudo: u32,
    /// REALISMO: acima de 0, as gravações SFZ seguem as faixas de força do arquivo
    pub realismo: f32,
    /// round robin do SFZ: quantas vezes cada tecla já tocou, e o sorteio do `lorand`/`hirand`
    rr_conta: [u8; 128],
    rr_rng: u32,
    /// pedal do meio (sostenuto, CC 66) pisado
    sos_down: bool,
    /// teclas que estavam abaixadas quando o sostenuto desceu: o abafador delas fica levantado
    /// até o pedal subir
    sos_keys: [bool; 128],
    /// pedal da esquerda (una corda, CC 67) pisado: vale para as notas tocadas com ele no fundo
    una_corda: bool,
}

// ---------------- ruído do pedal ----------------

/// Barulho do pedal de sustentação (também usado pelo piano de cauda e de armário calculados).
#[derive(Default)]
pub(crate) struct PedalNoise {
    rng: u32,
    n_env: f32,
    n_mul: f32,
    t_env: f32,
    t_mul: f32,
    t_ph: f32,
    t_inc: f32,
    bp_g: f32,
    ic1: f32,
    ic2: f32,
}

impl PedalNoise {
    /// `down`: pisou (abafadores sobem: baque surdo e um "sopro" das cordas); senão soltou
    /// (o feltro volta: um "tchf" curto).
    pub(crate) fn trigger(&mut self, down: bool, level: f32, sr: f32) {
        if level <= 0.0 {
            return;
        }
        let (n, nd, bp, t, tf, td) = if down { (0.010, 0.16, 650.0, 0.016, 52.0, 0.08) } else { (0.008, 0.06, 1100.0, 0.010, 68.0, 0.05) };
        self.n_env = n * level;
        self.n_mul = (-1.0 / (nd * sr)).exp();
        self.t_env = t * level;
        self.t_mul = (-1.0 / (td * sr)).exp();
        self.t_ph = 0.0;
        self.t_inc = tf / sr;
        self.bp_g = (std::f32::consts::PI * bp / sr).tan();
        // o filtro começa parado: o resto da vez anterior ficava congelado num ponto que
        // dependia do tamanho do bloco
        self.ic1 = 0.0;
        self.ic2 = 0.0;
        if self.rng == 0 {
            self.rng = 0x9E37_79B9;
        }
    }

    pub(crate) fn active(&self) -> bool {
        self.n_env > 1e-7 || self.t_env > 1e-7
    }

    #[inline]
    pub(crate) fn next(&mut self) -> f32 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let w = (self.rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
        // passa-banda (estado variável), Q ~0,8
        let (g, k) = (self.bp_g, 1.25f32);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = w - self.ic2;
        let v1 = a1 * self.ic1 + g * a1 * v3;
        let v2 = self.ic2 + g * v1;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        let thump = (self.t_ph * std::f32::consts::TAU).sin() * self.t_env;
        self.t_ph += self.t_inc;
        let y = v1 * 2.0 * self.n_env + thump;
        self.n_env *= self.n_mul;
        self.t_env *= self.t_mul;
        y
    }
}

// ---------------- ressonância das cordas ----------------

/// Uma corda por tecla (21..108): quando o abafador está levantado (pedal, tecla segura ou região
/// sem abafador) ela vibra junto com o que está soando (ressonância simpática).
struct Resonator {
    buf: Vec<f32>,
    w: usize,
    len: f32,
    g_open: f32,
    g_closed: f32,
    gin: f32,
    lp: f32,
    level: f32,
    pan: (f32, f32),
    /// parada (estado zerado) desde o último bloco calculado
    parada: bool,
}

const RES_LP: f32 = 0.3;
const RES_IN: f32 = 0.0016;
const RES_OUT: f32 = 1.0;
/// nível abaixo do qual uma corda sem entrada para de ser calculada (e é zerada). Era 1e-7: com
/// 88 cordas o resto somado chegava a ~-100 dBFS e mudava com o tamanho do bloco
const RES_PARADA: f32 = 1e-9;
/// passo máximo da entrada da corda por amostra (rampa de 0 a 1 em 256 amostras, ~5 ms)
const RES_PASSO: f32 = 1.0 / 256.0;

fn make_resonators(sr: f32) -> Vec<Resonator> {
    (21u8..=108)
        .map(|k| {
            let f = 440.0 * 2f32.powf((f32::from(k) - 69.0) / 12.0);
            // atraso do filtro do laço (~a/(1-a)) descontado para manter a afinação
            let len = sr / f - RES_LP / (1.0 - RES_LP);
            let t = (f32::from(k) - 21.0) / 87.0;
            let t60_open = 9.0 * (1.2f32 / 9.0).powf(t);
            let g = |t60: f32| 10f32.powf(-3.0 * (sr / f) / (t60 * sr));
            let a = t * std::f32::consts::FRAC_PI_2 * 0.6 + std::f32::consts::FRAC_PI_4 * 0.4;
            Resonator {
                buf: vec![0.0; len.ceil() as usize + 4],
                w: 0,
                len,
                g_open: g(t60_open),
                g_closed: g(0.06),
                gin: 0.0,
                lp: 0.0,
                level: 0.0,
                parada: true,
                pan: (a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2),
            }
        })
        .collect()
}

impl KvPiano {
    pub fn new(sample_rate: f32) -> Self {
        let (jobs, job_rx) = sync_channel::<Job>(FILA);
        let (ready_tx, ready) = sync_channel::<Arc<Bank>>(2);
        let status = Arc::new(AtomicI32::new(STATUS_EMPTY));
        let st = status.clone();
        std::thread::Builder::new()
            .name("kv-piano-loader".into())
            .spawn(move || {
                for job in job_rx {
                    match job {
                        Job::Load(p) => {
                            st.store(STATUS_LOADING, Ordering::Release);
                            match crate::guard::tenta("kv-piano-loader", || load_bank(&p)) {
                                Ok(b) => {
                                    if ready_tx.send(Arc::new(b)).is_err() {
                                        return;
                                    }
                                    st.store(STATUS_READY, Ordering::Release);
                                }
                                Err(_) => st.store(STATUS_ERROR, Ordering::Release),
                            }
                        }
                        Job::Drop(b) => drop(b),
                    }
                }
            })
            .expect("fio de carregamento do piano");
        let mut p = Self {
            sr: sample_rate,
            table: sinc_table(),
            banks: [None, None],
            current: 0,
            voices: vec![Voice::default(); MAX_VOICES],
            clock: 0,
            pedal_down: false,
            jobs,
            ready,
            chegou: None,
            sobra: None,
            status,
            touch: 1,
            timbre: 1,
            dyn_comp: 0,
            str_res: true,
            soft_release: false,
            unison: 0,
            eq: [Biquad::flat(); 3],
            comp_env: 0.0,
            uni_buf: vec![[0.0; 2]; (sample_rate * 0.05) as usize],
            uni_w: 0,
            uni_phase: 0.0,
            pedal_noise: 0.5,
            resonance: 0.5,
            release: 0.5,
            release_noise: 0.5,
            sustain: 1.0,
            width: 1.0,
            soundboard: 0.3,
            pedal_level: 0.0,
            board: [
                vec![0.0; (sample_rate * 0.0071) as usize + 2],
                vec![0.0; (sample_rate * 0.0113) as usize + 2],
                vec![0.0; (sample_rate * 0.0167) as usize + 2],
                vec![0.0; (sample_rate * 0.0229) as usize + 2],
            ],
            board_w: 0,
            board_lp: [0.0; 4],
            keys_held: [false; 128],
            noise: PedalNoise::default(),
            res: make_resonators(sample_rate),
            mudo: u32::MAX,
            realismo: 0.0,
            rr_conta: [0; 128],
            rr_rng: 0x2545_f491,
            sos_down: false,
            sos_keys: [false; 128],
            una_corda: false,
        };
        p.set_timbre(1);
        p
    }

    pub fn load(&self, path: &Path) {
        let _ = self.jobs.send(Job::Load(path.to_path_buf()));
    }

    pub fn status(&self) -> i32 {
        self.status.load(Ordering::Acquire)
    }

    /// O banco que está tocando (recebe o novo, se acabou de carregar), para o synth ler.
    pub fn current_bank(&mut self) -> Option<Arc<Bank>> {
        self.poll();
        self.banks[self.current].clone()
    }

    /// Devolve um banco que o synth largou: é liberado fora da thread de áudio.
    pub fn recycle(&self, bank: Arc<Bank>) {
        let _ = self.jobs.try_send(Job::Drop(bank));
    }

    pub fn current_loaded(&self) -> bool {
        self.banks[self.current].is_some()
    }

    pub fn set_timbre(&mut self, t: u8) {
        self.timbre = t.min(4);
        let sr = self.sr;
        self.eq = match self.timbre {
            0 => [Biquad::shelf(sr, 2500.0, -5.0, true), Biquad::peak(sr, 5000.0, -2.0, 0.8), Biquad::flat()],
            2 => [Biquad::shelf(sr, 3000.0, 4.0, true), Biquad::peak(sr, 6000.0, 2.0, 0.9), Biquad::shelf(sr, 150.0, -1.5, false)],
            3 => [Biquad::peak(sr, 1500.0, 4.0, 1.0), Biquad::shelf(sr, 6000.0, 2.0, true), Biquad::flat()],
            4 => [Biquad::peak(sr, 900.0, 5.0, 0.9), Biquad::shelf(sr, 4000.0, 3.0, true), Biquad::shelf(sr, 120.0, -2.0, false)],
            _ => [Biquad::flat(); 3],
        };
    }

    pub fn set_unison(&mut self, u: u8) {
        self.unison = u.min(3);
    }

    /// Manda o banco para ser liberado fora do áudio; com a fila cheia, guarda para depois.
    fn solta(&mut self, b: Arc<Bank>) {
        if let Err(TrySendError::Full(Job::Drop(b))) = self.jobs.try_send(Job::Drop(b)) {
            if self.sobra.is_none() {
                self.sobra = Some(b);
            }
        }
    }

    /// Recebe o piano que terminou de abrir sem tocar nada (camada desligada).
    pub fn recebe(&mut self) {
        self.poll();
    }

    fn poll(&mut self) {
        if let Some(b) = self.sobra.take() {
            self.solta(b);
        }
        if self.chegou.is_none() {
            self.chegou = self.ready.try_recv().ok();
        }
        if self.chegou.is_none() {
            return;
        }
        let next = 1 - self.current;
        // a vaga ainda pode ter vozes do piano que estava nela (duas trocas com a nota soando). Elas
        // somem depressa (~30 ms) e só então o piano novo entra: lidas no piano novo, elas pediam
        // amostras que ele não tem e derrubavam o motor
        let mut soando = false;
        for v in self.voices.iter_mut().filter(|v| v.active && v.slot == next) {
            v.held = false;
            v.sustained = false;
            v.releasing = true;
            v.rel_mul = v.rel_mul.min(0.995);
            soando = true;
        }
        if soando {
            return;
        }
        if let Some(bank) = self.chegou.take() {
            if let Some(old) = self.banks[next].replace(bank) {
                // libera fora do áudio
                self.solta(old);
            }
            self.current = next;
        }
    }

    /// Para todas as notas na hora, sem cauda: só depois de um erro do motor, em que o bloco já
    /// saiu em silêncio e uma nota com defeito daria o mesmo erro no bloco seguinte.
    pub fn corta_tudo(&mut self) {
        self.keys_held = [false; 128];
        self.sos_down = false;
        self.sos_keys = [false; 128];
        for v in self.voices.iter_mut() {
            v.active = false;
        }
    }

    /// Força tocada (1..127) -> 0..1 conforme o KB TOUCH.
    fn loudness(&self, velocity: u8) -> f32 {
        let v = f32::from(velocity.clamp(1, 127)) / 127.0;
        // escolhe a camada: no MEDIUM, força 83 cai na camada gravada para força média; as
        // camadas brilhantes só entram tocando forte (como no piano de verdade)
        match self.touch {
            0 => v.powf(1.1),
            2 => v.powf(2.2),
            _ => v.powf(1.6),
        }
    }

    fn release_seconds(&self, key: u8) -> Option<f32> {
        if key >= 89 {
            return None; // sem abafador
        }
        let k = f32::from(key.clamp(21, 88));
        let t = 0.55 - (k - 21.0) / (88.0 - 21.0) * 0.42; // 0,55 s no grave .. 0,13 s no agudo
        // RELEASE (EDITAR): 0,3x (seco) .. 1x .. 3x
        let t = t * 3f32.powf((self.release - 0.5) * 2.0);
        Some(if self.soft_release { t * 2.8 } else { t })
    }

    fn free_voice(&mut self) -> usize {
        if let Some(i) = self.voices.iter().position(|v| !v.active) {
            return i;
        }
        // rouba a mais fraca entre as soltas, senão a mais antiga
        let mut best = 0;
        let mut score = f32::MAX;
        for (i, v) in self.voices.iter().enumerate() {
            let s = if v.releasing || v.is_release { v.rel_gain * v.gain } else { 10.0 + v.age as f32 * 1e-9 };
            if s < score {
                score = s;
                best = i;
            }
        }
        best
    }

    fn start(&mut self, stroke: u16, key: u8, cents: f32, root: u8, amp: f32, loud: f32, is_release: bool) {
        let Some(bank) = self.banks[self.current].as_ref() else { return };
        let s = &bank.strokes[stroke as usize];
        let (root, cents) = match s.root {
            Some(r) => (r, s.tune),
            None => (root, cents),
        };
        let semis = if s.sfz.keytrack == 100.0 {
            f64::from(key) - f64::from(root) + f64::from(cents) / 100.0
        } else {
            (f64::from(key) - f64::from(root)) * f64::from(s.sfz.keytrack) / 100.0 + f64::from(cents) / 100.0
        };
        let inc = f64::from(s.sr) / f64::from(self.sr) * 2f64.powf(semis / 12.0);
        let (pos0, atk_inc) = (s.sfz.offset as f64, if s.sfz.attack > 0.0 { 1.0 / (s.sfz.attack * self.sr) } else { 0.0 });
        let loop_mul = (-s.loop_x * LOOP_UPDATES_PER_SECOND / f64::from(self.sr)).exp() as f32;
        // SUSTAIN: 1 natural; 0 = a nota some em ~0,6 s mesmo segurando
        let extra_mul = if self.sustain >= 0.999 || is_release {
            1.0
        } else {
            let t60 = 0.6 * 40f32.powf(self.sustain);
            (-6.907_755 / (t60 * self.sr)).exp()
        };
        let i = self.free_voice();
        self.clock += 1;
        self.voices[i] = Voice {
            active: true,
            slot: self.current,
            stroke,
            key,
            pos: pos0,
            inc,
            gain: amp,
            held: !is_release,
            sustained: false,
            is_release,
            releasing: false,
            rel_gain: 1.0,
            rel_mul: 1.0,
            loop_gain: 1.0,
            loop_mul,
            note_amp: amp,
            loudness: loud,
            age: self.clock,
            extra: 1.0,
            extra_mul,
            atk: if atk_inc > 0.0 { 0.0 } else { 1.0 },
            atk_inc,
        };
    }

    /// Escolhe as duas camadas vizinhas para a força e devolve (amostra, peso).
    fn layers(list: &[u16], strokes: &[Stroke], loud: f32) -> [(u16, f32); 2] {
        if list.len() == 1 {
            return [(list[0], 1.0), (list[0], 0.0)];
        }
        let max_att = f32::from(strokes[*list.last().unwrap() as usize].att).max(1.0);
        let target = (1.0 - loud) * max_att;
        let mut i = 0;
        while i + 1 < list.len() && f32::from(strokes[list[i + 1] as usize].att) <= target {
            i += 1;
        }
        if i + 1 >= list.len() {
            return [(list[i], 1.0), (list[i], 0.0)];
        }
        // uma camada só (a mais próxima): misturar duas gravações diferentes da mesma nota cria
        // cancelamentos de fase ("som de chorus") e muda o decaimento
        let a0 = f32::from(strokes[list[i] as usize].att);
        let a1 = f32::from(strokes[list[i + 1] as usize].att);
        let pick = if target - a0 <= a1 - target { list[i] } else { list[i + 1] };
        [(pick, 1.0), (pick, 0.0)]
    }

    /// Volume da nota pela força, com o REALISMO: um pouco mais de diferença entre fraco e forte, e
    /// o KB TOUCH mexe no volume e no timbre juntos.
    fn nivel_da_forca(&self, vn: f32) -> f32 {
        let e = match self.touch {
            0 => 1.3,
            2 => 2.2,
            _ => 1.7,
        };
        0.012 + 0.988 * vn.powf(e)
    }

    /// Com o REALISMO, a gravação escolhida é a que foi tocada no volume em que a nota sai. `att` é
    /// quanto a gravação ficou abaixo da mais forte, em passos de 0,375 dB (medido: o 2.º harmônico
    /// do Rhodes, que cresce junto com a força, sobe 0,30 a 0,38 dB por passo). Sem isto a nota
    /// saía forte com o timbre de uma nota fraca, e o piano ficava abafado.
    fn camada_do_nivel(list: &[u16], strokes: &[Stroke], nivel: f32) -> u16 {
        let alvo = -20.0 * nivel.clamp(1e-4, 1.0).log10() / PASSO_ATT_DB;
        let d = |s: u16| (f32::from(strokes[s as usize].att) - alvo).abs();
        list.iter().copied().min_by(|&a, &b| d(a).total_cmp(&d(b))).unwrap_or(0)
    }

    /// A camada que o próprio arquivo manda tocar nesta força (`hivel` do SFZ). O KB TOUCH só
    /// desloca a força; no MEDIUM vale a do arquivo.
    fn camada_do_arquivo(&self, list: &[u16], strokes: &[Stroke], velocity: u8) -> u16 {
        let v = f32::from(velocity.clamp(1, 127)) / 127.0;
        let v = match self.touch {
            0 => v.powf(0.7),
            2 => v.powf(1.4),
            _ => v,
        };
        let v = (v * 127.0).round() as u8;
        // da mais forte para a mais fraca: a última que ainda cobre a força
        list.iter().rev().copied().find(|&s| 127 - strokes[s as usize].att >= v).unwrap_or(list[0])
    }

    pub fn note_on(&mut self, note: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(note);
        }
        // una corda: o martelo desliza e bate em menos cordas; a nota sai mais baixa e mais
        // escura, como uma batida mais leve (escolhe a gravação e o volume dessa força)
        // no piano de armário o pedal só aproxima os martelos das cordas: efeito mais leve
        let velocity = if self.una_corda {
            let f = if self.banks[self.current].as_ref().is_some_and(|b| b.armario) { MEIA_BATIDA } else { UNA_CORDA };
            ((f32::from(velocity) * f).round() as u8).max(1)
        } else {
            velocity
        };
        self.keys_held[note as usize & 127] = true;
        let Some(bank) = self.banks[self.current].clone() else { return };
        let km = &bank.keys[note as usize & 127];
        let Some(root) = km.root else { return };
        if km.normal.is_empty() {
            return; // o arquivo tem a tecla, mas só com o som de soltar
        }
        // a mesma tecla tocada de novo: a nota anterior é abafada depressa
        for v in self.voices.iter_mut().filter(|v| v.active && v.key == note && !v.is_release) {
            v.releasing = true;
            v.held = false;
            v.sustained = false;
            // a corda ainda vibra quando o martelo bate de novo: some mais devagar com o pedal
            let t = if self.pedal_down { 0.3 } else { 0.12 };
            v.rel_mul = v.rel_mul.min((-1.0 / (t * self.sr)).exp());
        }
        let loud = self.loudness(velocity);
        // volume pela força (as camadas já trazem o timbre); de ~-30 dB a 0 dB
        let vn = f32::from(velocity.clamp(1, 127)) / 127.0;
        let amp = MASTER * if self.realismo > 0.0 { self.nivel_da_forca(vn) } else { 0.03 + 0.97 * vn.powf(1.5) };
        let list = if self.pedal_down && self.str_res && !km.damper.is_empty() { &km.damper } else { &km.normal };
        let camadas = if self.realismo > 0.0 {
            let s = if bank.faixas { self.camada_do_arquivo(list, &bank.strokes, velocity) } else { Self::camada_do_nivel(list, &bank.strokes, amp / MASTER) };
            [(s, 1.0), (list[0], 0.0)]
        } else {
            Self::layers(list, &bank.strokes, loud)
        };
        let mut conta = true;
        for (stroke, w) in camadas {
            if w > 0.02 {
                let stroke = if km.alt.is_empty() { stroke } else { self.rodizio(&km.alt, &bank.strokes, stroke, note, std::mem::take(&mut conta)) };
                self.start(stroke, note, km.cents, root, amp * w, loud, false);
            }
        }
    }

    /// Soltura de uma voz: a do arquivo (`ampeg_release`, com o RELEASE do EDITAR por cima) ou a
    /// de piano do KV; `None` = segue tocando (sem abafador, ou `one_shot`).
    fn soltura(&self, v: &Voice) -> Option<f32> {
        let sfz = self.banks[v.slot].as_ref().and_then(|b| b.strokes.get(v.stroke as usize)).map(|s| s.sfz);
        match sfz {
            Some(x) if x.one_shot => None,
            Some(SfzExtra { release: Some(t), .. }) => Some((t * 3f32.powf((self.release - 0.5) * 2.0)).max(0.002)),
            _ => self.release_seconds(v.key),
        }
    }

    /// O round robin do SFZ: troca a amostra escolhida pela vez dela na tecla (`seq_position`)
    /// ou pelo sorteio (`lorand`/`hirand`). Sem round robin no arquivo, devolve a mesma.
    fn rodizio(&mut self, alt: &[(u16, Box<[u16]>)], strokes: &[Stroke], s: u16, key: u8, conta: bool) -> u16 {
        let Some((_, g)) = alt.iter().find(|(p, _)| *p == s) else { return s };
        let k = key as usize & 127;
        let n = self.rr_conta[k];
        if conta {
            self.rr_conta[k] = n.wrapping_add(1);
        }
        let x = strokes[g[0] as usize].sfz;
        if x.seq_len > 1 {
            let vez = (n % x.seq_len) + 1;
            return g.iter().copied().find(|&i| strokes[i as usize].sfz.seq == vez).unwrap_or(g[n as usize % g.len()]);
        }
        // xorshift: sem alocar e sem relógio, o mesmo a cada vez que o KV abre
        let mut r = self.rr_rng;
        r ^= r << 13;
        r ^= r >> 17;
        r ^= r << 5;
        self.rr_rng = r;
        let u = (r >> 8) as f32 / 16_777_216.0;
        g.iter().copied().find(|&i| {
            let (lo, hi) = strokes[i as usize].sfz.rand;
            lo <= u && u < hi
        }).unwrap_or(g[0])
    }

    fn release_voice(&mut self, i: usize) {
        let rel = self.soltura(&self.voices[i]);
        let v = &mut self.voices[i];
        v.held = false;
        v.sustained = false;
        if let Some(t) = rel {
            v.releasing = true;
            v.rel_mul = (-(1000f32.ln()) / (t * self.sr)).exp();
        }
    }

    fn release_sound(&mut self, key: u8, loud: f32, amp: f32) {
        let Some(bank) = self.banks[self.current].clone() else { return };
        let km = &bank.keys[key as usize & 127];
        if km.release.is_empty() || key >= 89 {
            return;
        }
        let Some(root) = km.root else { return };
        let [(s, w), _] = if self.realismo > 0.0 && !bank.faixas {
            [(Self::camada_do_nivel(&km.release, &bank.strokes, 0.7 * amp / MASTER), 1.0), (0, 0.0)]
        } else {
            Self::layers(&km.release, &bank.strokes, loud * 0.85)
        };
        let level = if self.soft_release { 0.45 } else { 0.8 } * 2.0 * self.release_noise;
        if level <= 0.001 {
            return;
        }
        let s = if km.alt.is_empty() { s } else { self.rodizio(&km.alt, &bank.strokes, s, key, false) };
        self.start(s, key, km.cents, root, amp * w * level, loud, true);
    }

    /// A tecla está presa pelo pedal do meio (sostenuto)? Então o pedal da direita não a abafa.
    fn preso_no_meio(&self, key: u8) -> bool {
        self.sos_down && self.sos_keys[key as usize & 127]
    }

    /// Solta todas as notas (e o pedal).
    pub fn all_notes_off(&mut self) {
        self.controller(64, 0);
        self.controller(66, 0);
        for n in 0..128 {
            self.note_off(n);
        }
    }

    pub fn note_off(&mut self, note: u8) {
        self.keys_held[note as usize & 127] = false;
        let mut released: Option<(f32, f32)> = None;
        for i in 0..self.voices.len() {
            let v = self.voices[i];
            if v.active && v.held && v.key == note && !v.is_release {
                if self.pedal_down || self.sos_down && self.sos_keys[note as usize & 127] {
                    self.voices[i].held = false;
                    self.voices[i].sustained = true;
                } else {
                    released = Some((v.loudness, v.note_amp.max(released.map_or(0.0, |r| r.1))));
                    self.release_voice(i);
                }
            }
        }
        if let Some((loud, amp)) = released {
            self.release_sound(note, loud, amp);
        }
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        match number {
            64 => {
                // pedal contínuo: abaixo de ~20 solto; entre 20 e 100 meio pedal (os abafadores
                // encostam de leve); pedais de liga/desliga mandam só 0 ou 127
                let h = ((f32::from(value) - 20.0) / 80.0).clamp(0.0, 1.0);
                self.pedal_level = h;
                let down = value > 20;
                if down && self.pedal_down && h < 0.97 {
                    let sr = self.sr;
                    for i in 0..self.voices.len() {
                        let v = self.voices[i];
                        if v.active && v.sustained && !self.preso_no_meio(v.key) {
                            if let Some(t) = self.soltura(&v) {
                                let t = t * (1.0 + 25.0 * h * h * h);
                                let vm = &mut self.voices[i];
                                vm.releasing = true;
                                vm.rel_mul = (-(1000f32.ln()) / (t * sr)).exp();
                            }
                        }
                    }
                } else if down && h >= 0.97 {
                    // pedal no fundo de novo: as notas seguras voltam a soar livres
                    for v in self.voices.iter_mut().filter(|v| v.active && v.sustained) {
                        v.releasing = false;
                    }
                }
                if down != self.pedal_down {
                    self.noise.trigger(down, self.pedal_noise, self.sr);
                }
                if self.pedal_down && !down {
                    // solta o pedal: abafa as notas que ele segurava (soltura mais discreta)
                    // lista fixa (no máximo uma entrada por tecla), na ordem em que as vozes
                    // aparecem: um Vec aqui alocava na thread de áudio a cada vez que o pedal subia
                    let mut keys = [(0u8, 0f32, 0f32); 128];
                    let mut nk = 0;
                    for i in 0..self.voices.len() {
                        let v = self.voices[i];
                        if v.active && v.sustained && !self.preso_no_meio(v.key) {
                            if !keys[..nk].iter().any(|k| k.0 == v.key) && nk < keys.len() {
                                keys[nk] = (v.key, v.loudness, v.note_amp);
                                nk += 1;
                            }
                            self.release_voice(i);
                        }
                    }
                    for &(k, l, a) in &keys[..nk] {
                        self.release_sound(k, l, a * 0.6);
                    }
                }
                self.pedal_down = down;
            }
            66 => {
                let down = value >= 64;
                if down && !self.sos_down {
                    // prende os abafadores levantados agora: as teclas abaixadas e, com o pedal
                    // da direita pisado, as notas que ele segura (como no piano de cauda)
                    self.sos_keys = self.keys_held;
                    if self.pedal_down {
                        for v in self.voices.iter().filter(|v| v.active && v.sustained) {
                            self.sos_keys[v.key as usize & 127] = true;
                        }
                    }
                } else if !down && self.sos_down {
                    // solta: abafa as que ele segurava, se o pedal da direita não estiver pisado
                    self.sos_down = false;
                    if !self.pedal_down {
                        let mut keys = [(0u8, 0f32, 0f32); 128];
                        let mut nk = 0;
                        for i in 0..self.voices.len() {
                            let v = self.voices[i];
                            if v.active && v.sustained && self.sos_keys[v.key as usize & 127] {
                                if !keys[..nk].iter().any(|k| k.0 == v.key) && nk < keys.len() {
                                    keys[nk] = (v.key, v.loudness, v.note_amp);
                                    nk += 1;
                                }
                                self.release_voice(i);
                            }
                        }
                        for &(k, l, a) in &keys[..nk] {
                            self.release_sound(k, l, a * 0.6);
                        }
                    }
                    self.sos_keys = [false; 128];
                }
                self.sos_down = down;
            }
            67 => self.una_corda = value >= 64,
            120 | 123 => {
                self.sos_down = false;
                self.sos_keys = [false; 128];
                self.keys_held = [false; 128];
                for v in self.voices.iter_mut().filter(|v| v.active) {
                    v.releasing = true;
                    v.rel_mul = (-1.0 / (0.02 * self.sr)).exp();
                }
            }
            _ => {}
        }
    }

    /// Soma o piano em `left`/`right` (não apaga o que já havia no buffer).
    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        self.poll();
        let n = left.len().min(right.len());
        // sem piano aberto, só o ruído do pedal passa pela cadeia (cordas, tampo, unison); ela só
        // para depois de meio segundo em silêncio, contado amostra a amostra: parar no bloco em
        // que o ruído acabava cortava a cauda do tampo num ponto que dependia do tamanho do bloco
        if self.banks.iter().all(|b| b.is_none()) && !self.noise.active() && self.mudo >= self.sr as u32 / 2 {
            return;
        }
        let mut bus_l = [0f32; 512];
        let mut bus_r = [0f32; 512];
        let mut done = 0;
        while done < n {
            let m = (n - done).min(512);
            bus_l[..m].fill(0.0);
            bus_r[..m].fill(0.0);
            self.render_voices(&mut bus_l[..m], &mut bus_r[..m]);
            if self.noise.active() {
                // para na amostra em que acaba (não no fim do bloco): o filtro do ruído guarda o
                // estado até o próximo pedal, e ele não pode depender do tamanho do bloco
                for i in 0..m {
                    if !self.noise.active() {
                        break;
                    }
                    let v = self.noise.next();
                    bus_l[i] += v;
                    bus_r[i] += v * 0.9;
                }
            }
            if self.str_res && self.resonance > 0.0 {
                self.resonate(&mut bus_l[..m], &mut bus_r[..m]);
            }
            if self.soundboard > 0.0 {
                self.board(&mut bus_l[..m], &mut bus_r[..m]);
            }
            self.post(&mut bus_l[..m], &mut bus_r[..m]);
            for i in 0..m {
                left[done + i] += bus_l[i];
                right[done + i] += bus_r[i];
                self.mudo = if bus_l[i].abs() < 1e-9 && bus_r[i].abs() < 1e-9 { self.mudo.saturating_add(1) } else { 0 };
            }
            done += m;
        }
    }

    fn render_voices(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let table = &self.table;
        let banks = [self.banks[0].as_deref(), self.banks[1].as_deref()];
        let half = TAPS / 2 - 1;
        for v in self.voices.iter_mut() {
            if !v.active {
                continue;
            }
            let Some(bank) = banks[v.slot] else {
                v.active = false;
                continue;
            };
            let s = &bank.strokes[v.stroke as usize];
            let pcm = &s.pcm;
            let scale = v.gain / 8192.0;
            for i in 0..out_l.len() {
                let ip = v.pos as usize;
                // com o loop indo até o último quadro a nota continua (dá a volta antes do fim); sem
                // isto ela morria ao chegar lá
                let fim = match s.looping {
                    Some((_, le)) if le >= s.frames => s.frames,
                    _ => s.frames - 1,
                };
                if ip >= fim || ip + TAPS > s.frames + PAD {
                    v.active = false;
                    break;
                }
                let frac = v.pos - ip as f64;
                let ph = (frac * PHASES as f64) as usize;
                let coef = &table[ph * TAPS..ph * TAPS + TAPS];
                let base = ip.saturating_sub(half);
                let (mut l, mut r) = (0f32, 0f32);
                if ip >= half {
                    let src = &pcm[base * 2..(base + TAPS) * 2];
                    for k in 0..TAPS {
                        l += f32::from(src[2 * k]) * coef[k];
                        r += f32::from(src[2 * k + 1]) * coef[k];
                    }
                } else {
                    for k in 0..TAPS {
                        let idx = ip as isize + k as isize - half as isize;
                        if idx >= 0 {
                            l += f32::from(pcm[2 * idx as usize]) * coef[k];
                            r += f32::from(pcm[2 * idx as usize + 1]) * coef[k];
                        }
                    }
                }
                let mut g = scale * v.rel_gain * v.loop_gain * v.extra;
                if v.atk < 1.0 {
                    g *= v.atk;
                    v.atk = (v.atk + v.atk_inc).min(1.0);
                }
                v.extra *= v.extra_mul;
                out_l[i] += l * g;
                out_r[i] += r * g;
                v.pos += v.inc;
                if let Some((ls, le)) = s.looping {
                    if v.pos >= ls as f64 {
                        v.loop_gain *= v.loop_mul;
                    }
                    if v.pos >= le as f64 {
                        v.pos -= (le - ls) as f64;
                    }
                }
                if v.releasing {
                    v.rel_gain *= v.rel_mul;
                    if v.rel_gain < 1e-3 {
                        v.active = false;
                        break;
                    }
                }
                if v.loop_gain < 1e-4 || v.extra < 1e-3 {
                    v.active = false;
                    break;
                }
            }
        }
    }

    /// Ressonância simpática: as cordas com abafador levantado recebem o som e vibram junto.
    fn resonate(&mut self, l: &mut [f32], r: &mut [f32]) {
        let n = l.len();
        let mut mono = [0f32; 512];
        let mut any_in = false;
        for i in 0..n {
            mono[i] = (l[i] + r[i]) * 0.5 * RES_IN * self.resonance;
            any_in |= mono[i] != 0.0;
        }
        let pedal = self.pedal_down;
        let out_g = RES_OUT;
        // a corda da própria nota já está na amostra: a dela entra bem pouco (evita "dobrar")
        let mut sounding = [false; 128];
        for v in self.voices.iter().filter(|v| v.active && !v.is_release && !v.releasing) {
            sounding[v.key as usize & 127] = true;
        }
        for (j, s) in self.res.iter_mut().enumerate() {
            let key = 21 + j;
            let sos = self.sos_down && self.sos_keys[key];
            let open = pedal || self.keys_held[key] || sos || key >= 89;
            let lift = if self.keys_held[key] || sos || key >= 89 { 1.0 } else { self.pedal_level.max(0.05) };
            let target = if !open {
                0.0
            } else if sounding[key] {
                0.15 * lift
            } else {
                lift
            };
            if (s.gin == 0.0 && target == 0.0 || !any_in && s.gin == target) && s.level < RES_PARADA {
                // corda parada: zera o resto (abaixo de -180 dB) para ela voltar sempre do mesmo
                // estado, qualquer que tenha sido o bloco em que parou
                if !s.parada {
                    s.buf.fill(0.0);
                    s.lp = 0.0;
                    s.parada = true;
                }
                continue;
            }
            s.parada = false;
            let g = if open { s.g_open } else { s.g_closed };
            // a entrada vai até o alvo a um passo fixo por amostra (de 0 a 1 em RES_RAMPA
            // amostras): antes a rampa durava um bloco, e o som mudava com o tamanho do bloco
            let len = s.buf.len();
            let mut peak = 0f32;
            // atraso fracionário: parte inteira e fração fixas da corda (antes a fração saía de
            // w + len - atraso em f32, e o arredondamento mudava com a posição de escrita, que
            // por sua vez dependia de quantos blocos a corda tinha ficado parada)
            let di = s.len as usize;
            let fr = s.len - di as f32;
            for i in 0..n {
                s.gin += (target - s.gin).clamp(-RES_PASSO, RES_PASSO);
                // leitura com atraso fracionário (linear): entre w - di - 1 e w - di
                // (di < len: o "if" faz o papel do %)
                let ib = if s.w >= di { s.w - di } else { s.w + len - di };
                let ia = if ib == 0 { len - 1 } else { ib - 1 };
                let rd = s.buf[ia] * fr + s.buf[ib] * (1.0 - fr);
                s.lp = rd + (s.lp - rd) * RES_LP;
                let y = s.lp;
                let v = s.gin * mono[i] + g * y;
                s.buf[s.w] = if v.abs() < 1e-20 { 0.0 } else { v };
                s.w = if s.w + 1 == len { 0 } else { s.w + 1 };
                let o = y * out_g;
                l[i] += o * s.pan.0;
                r[i] += o * s.pan.1;
                peak = peak.max(y.abs());
            }
            s.level = peak;
        }
    }

    /// Tampo/caixa: quatro linhas curtas realimentadas (corpo de madeira, ~0,2 s), mistura leve.
    fn board(&mut self, l: &mut [f32], r: &mut [f32]) {
        let g = 0.72;
        let mix = self.soundboard * 0.35;
        for i in 0..l.len() {
            let x = 0.5 * (l[i] + r[i]);
            let mut o = [0f32; 4];
            for (k, line) in self.board.iter().enumerate() {
                let n = line.len();
                o[k] = line[(self.board_w + 1) % n];
            }
            // Hadamard 4x4
            let h = [o[0] + o[1] + o[2] + o[3], o[0] - o[1] + o[2] - o[3], o[0] + o[1] - o[2] - o[3], o[0] - o[1] - o[2] + o[3]];
            for k in 0..4 {
                let n = self.board[k].len();
                let v = h[k] * 0.5 * g + x * 0.5;
                self.board_lp[k] += (v - self.board_lp[k]) * 0.45;
                let y = self.board_lp[k];
                self.board[k][self.board_w % n] = if y.abs() < 1e-20 { 0.0 } else { y };
            }
            l[i] += (o[0] - o[2]) * mix;
            r[i] += (o[1] - o[3]) * mix;
            self.board_w = self.board_w.wrapping_add(1);
        }
    }

    fn post(&mut self, l: &mut [f32], r: &mut [f32]) {
        // abertura estéreo (meio/lados)
        if self.width < 0.999 {
            let w = self.width.max(0.0);
            for i in 0..l.len() {
                let m = 0.5 * (l[i] + r[i]);
                let sd = 0.5 * (l[i] - r[i]) * w;
                l[i] = m + sd;
                r[i] = m - sd;
            }
        }
        // TIMBRE
        if self.timbre != 1 {
            for i in 0..l.len() {
                let (mut a, mut b) = (l[i], r[i]);
                for f in self.eq.iter_mut() {
                    a = f.run(0, a);
                    b = f.run(1, b);
                }
                l[i] = a;
                r[i] = b;
            }
        }
        // DYN COMP: compressor suave que aproxima o tocar fraco do forte
        if self.dyn_comp > 0 {
            let ratio: f32 = [1.0, 2.0, 3.0, 4.5][self.dyn_comp as usize];
            let thr: f32 = [1.0, 0.18, 0.14, 0.11][self.dyn_comp as usize];
            let makeup = (1.0 / thr).powf(1.0 - 1.0 / ratio) * 0.55;
            let att = (-1.0 / (0.004 * self.sr)).exp();
            let rel = (-1.0 / (0.15 * self.sr)).exp();
            for i in 0..l.len() {
                let x = l[i].abs().max(r[i].abs());
                let k = if x > self.comp_env { att } else { rel };
                self.comp_env = x + (self.comp_env - x) * k;
                let g = if self.comp_env > thr { (self.comp_env / thr).powf(1.0 / ratio - 1.0) } else { 1.0 };
                l[i] *= g * makeup;
                r[i] *= g * makeup;
            }
        }
        // UNISON: duas cópias levemente desafinadas (atraso que varia devagar), abertas no estéreo
        if self.unison > 0 {
            let mix = [0.0, 0.3, 0.42, 0.55][self.unison as usize];
            let depth = [0.0, 0.00035, 0.0006, 0.0009][self.unison as usize] * self.sr;
            let len = self.uni_buf.len();
            let center = 0.012 * self.sr;
            for i in 0..l.len() {
                self.uni_buf[self.uni_w] = [l[i], r[i]];
                self.uni_phase = (self.uni_phase + 0.31 / self.sr).fract();
                let m = (self.uni_phase * std::f32::consts::TAU).sin();
                let read = |buf: &Vec<[f32; 2]>, d: f32, ch: usize| {
                    let p = (self.uni_w as f32 - d).rem_euclid(len as f32);
                    let a = p as usize;
                    let f = p - a as f32;
                    buf[a][ch] * (1.0 - f) + buf[(a + 1) % len][ch] * f
                };
                let c1 = read(&self.uni_buf, center + depth * m, 0);
                let c2 = read(&self.uni_buf, center - depth * m, 1);
                l[i] = l[i] * (1.0 - mix * 0.5) + c1 * mix;
                r[i] = r[i] * (1.0 - mix * 0.5) + c2 * mix;
                self.uni_w = (self.uni_w + 1) % len;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Uma amostra que falta no SFZ não derruba o instrumento: as outras abrem, e só sem nenhuma
    /// boa é erro.
    #[test]
    fn comentario_de_bloco_no_sfz_e_ignorado() {
        let r = parse_sfz("<region> sample=a.wav key=60\n/* <region> sample=b.wav\n key=61 */\n<region> sample=c.wav /* x */ key=62\n/* sem fim <region> sample=d.wav");
        let s: Vec<&str> = r.iter().filter_map(|r| r.op.get("sample").map(String::as_str)).collect();
        assert_eq!(s, ["a.wav", "c.wav"]);
        assert_eq!(r[1].op.get("key").map(String::as_str), Some("62"));
    }

    #[test]
    fn amostra_que_falta_nao_derruba_o_instrumento() {
        let reg = |s: &str, k: &str| -> crate::fontes::Region { [("sample", s), ("key", k)].iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() };
        let load = |p: &Path| -> Result<crate::wav::Wav, String> {
            if p.to_string_lossy().contains("falta") {
                return Err(format!("{}: não existe", p.display()));
            }
            Ok(crate::wav::Wav { sample_rate: 48_000, channels: vec![(0..4800).map(|i| (i as f32 * 0.05).sin() * 0.5).collect()], looping: None })
        };
        let antes = crate::engine::diag::AMOSTRAS_PULADAS.load(std::sync::atomic::Ordering::Relaxed);
        let b = Bank::from_regions("t".into(), &[reg("boa.wav", "60"), reg("falta.wav", "62")], Path::new("/x"), &load).unwrap();
        assert_eq!(b.strokes.len(), 1);
        assert!(crate::engine::diag::AMOSTRAS_PULADAS.load(std::sync::atomic::Ordering::Relaxed) > antes);
        let e = Bank::from_regions("t".into(), &[reg("falta.wav", "62")], Path::new("/x"), &load).err().unwrap_or_default();
        assert!(e.contains("falta.wav"), "{e}");
    }

    #[test]
    fn silent_until_loaded() {
        let mut p = KvPiano::new(48000.0);
        p.note_on(60, 100);
        let (mut l, mut r) = (vec![0.0; 512], vec![0.0; 512]);
        p.render_add(&mut l, &mut r);
        assert!(l.iter().chain(r.iter()).all(|x| x.abs() < 1e-6));
        assert_eq!(p.status(), STATUS_EMPTY);
    }

    #[test]
    fn bad_file_reports_error() {
        let p = KvPiano::new(48000.0);
        p.load(Path::new("/nao/existe.npno"));
        for _ in 0..100 {
            if p.status() == STATUS_ERROR {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("erro não informado");
    }

    #[test]
    fn sinc_table_is_normalized_and_passes_audio() {
        let t = sinc_table();
        for p in 0..=PHASES {
            let s: f32 = t[p * TAPS..p * TAPS + TAPS].iter().sum();
            assert!((s - 1.0).abs() < 1e-4);
        }
        // fase 0 é praticamente a própria amostra
        assert!(t[TAPS / 2 - 1] > 0.85);
    }

    /// Banco sintético: tecla 60 com 3 camadas (att 0, 40, 80), seno de 261,6 Hz a 35 kHz.
    fn fake_bank() -> Bank {
        let sr = 35_000.0;
        let mut strokes = Vec::new();
        for (i, att) in [0u8, 40, 80].iter().enumerate() {
            let frames = 35_000;
            let mut pcm = vec![0i16; (frames + PAD) * 2];
            let amp = 4000.0 / (1.0 + i as f32);
            for k in 0..frames {
                let x = (std::f32::consts::TAU * 261.63 * k as f32 / sr).sin() * amp;
                pcm[2 * k] = x as i16;
                pcm[2 * k + 1] = x as i16;
            }
            strokes.push(Stroke { att: *att, sr, frames, pcm: pcm.into(), looping: Some((20_000, 34_000)), loop_x: 1e-5, root: None, tune: 0.0, sfz: SfzExtra::default() });
        }
        let mut keys = vec![KeyMap::default(); 128];
        keys[60] = KeyMap { root: Some(60), cents: 0.0, normal: vec![0, 1, 2], damper: vec![], release: vec![], alt: Vec::new() };
        keys[62] = KeyMap { root: Some(60), cents: 0.0, normal: vec![0, 1, 2], damper: vec![], release: vec![], alt: Vec::new() };
        Bank { name: "teste".into(), strokes, keys, faixas: false, armario: false }
    }

    fn with_bank() -> KvPiano {
        let mut p = KvPiano::new(48_000.0);
        p.banks[0] = Some(Arc::new(fake_bank()));
        p
    }

    /// Banco com uma camada só: menos amostras que o `fake_bank`.
    fn banco_pequeno() -> Bank {
        let mut b = fake_bank();
        b.strokes.truncate(1);
        for k in b.keys.iter_mut().filter(|k| k.root.is_some()) {
            k.normal = vec![0];
        }
        b
    }

    #[test]
    fn trocar_de_piano_duas_vezes_com_nota_soando_nao_da_erro() {
        let mut p = with_bank();
        // força baixa: toca a amostra 2, que o piano pequeno não tem
        p.note_on(60, 1);
        render(&mut p, 512);
        assert!(p.voices.iter().any(|v| v.active && v.stroke == 2));
        let (tx, rx) = sync_channel(2);
        p.ready = rx;
        // a nota continua segura enquanto dois pianos novos ficam prontos
        tx.send(Arc::new(banco_pequeno())).unwrap();
        render(&mut p, 512);
        tx.send(Arc::new(banco_pequeno())).unwrap();
        for _ in 0..20 {
            render(&mut p, 512);
        }
        // o segundo piano entrou, e a nota velha sumiu sem estalo
        assert!(p.voices.iter().all(|v| !v.active));
        p.note_on(60, 100);
        assert!(rms(&render(&mut p, 4096)) > 1e-4, "o piano novo toca");
    }

    #[test]
    fn tecla_sem_amostra_fica_muda_sem_erro() {
        let mut b = fake_bank();
        b.keys[64] = KeyMap { root: Some(60), ..KeyMap::default() };
        let mut p = KvPiano::new(48_000.0);
        p.banks[0] = Some(Arc::new(b));
        for real in [0.0, 1.0] {
            p.realismo = real;
            p.note_on(64, 100);
            p.note_off(64);
        }
        assert!(p.voices.iter().all(|v| !v.active));
    }

    fn render(p: &mut KvPiano, n: usize) -> Vec<f32> {
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        p.render_add(&mut l, &mut r);
        l
    }

    #[test]
    fn loop_ate_o_ultimo_quadro_continua_soando() {
        // como nas amostras Nord: o loop vai até o último quadro (antes a nota morria ali)
        let mut b = fake_bank();
        for s in b.strokes.iter_mut() {
            let mut pcm = s.pcm.to_vec();
            s.looping = Some((20_000, s.frames));
            pad_do_loop(&mut pcm, s.frames, s.looping);
            // o espaço depois do fim repete o começo do loop
            assert_eq!(pcm[2 * s.frames], pcm[2 * 20_000]);
            s.pcm = pcm.into();
        }
        let mut p = KvPiano::new(48_000.0);
        p.banks[0] = Some(Arc::new(b));
        p.note_on(60, 100);
        // 2,5 s: a amostra tem 1 s
        let mut fim = 0f32;
        for _ in 0..(120_000 / 480) {
            let x = render(&mut p, 480);
            fim = x.iter().fold(0.0, |m, v| m.max(v.abs()));
        }
        assert!(p.voices.iter().any(|v| v.active), "a nota parou no fim da amostra");
        assert!(fim > 1e-3, "a nota ficou muda: {fim}");
    }

    fn freq(x: &[f32]) -> f32 {
        let mut c = vec![];
        for i in 1..x.len() {
            if x[i - 1] < 0.0 && x[i] >= 0.0 {
                c.push(i as f32 - 1.0 + x[i - 1] / (x[i - 1] - x[i]));
            }
        }
        (c.len() - 1) as f32 * 48_000.0 / (c[c.len() - 1] - c[0])
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    // ---- amostra Nord tocada pelo synth (filtro, envelopes, LFO, vibrato, MORPH) ----

    fn synth_with_sample() -> crate::synth::KvSynth {
        let mut s = crate::synth::KvSynth::new(48_000.0);
        s.analog = 0.0;
        s.filter_on = false;
        s.release = 0.05;
        s.set_sample(Some(Arc::new(fake_bank())));
        s
    }

    fn synth_render(s: &mut crate::synth::KvSynth, n: usize) -> Vec<f32> {
        (0..n).map(|_| s.render_frame()[0]).collect()
    }

    #[test]
    fn amostra_no_synth_toca_na_altura_certa() {
        let mut s = synth_with_sample();
        s.note_on(62, 100);
        let x = synth_render(&mut s, 24_000);
        let f = freq(&x[4800..]);
        assert!((f - 293.66).abs() < 1.0, "{f}");
        // bend de uma oitava: a leitura acompanha
        s.bend_cents = 1200.0;
        let x = synth_render(&mut s, 24_000);
        let f = freq(&x[4800..]);
        assert!((f - 587.33).abs() < 2.0, "{f}");
    }

    #[test]
    fn nota_segura_nao_emudece_quando_o_loop_vai_ate_o_fim() {
        // como nas amostras Nord (.nsmp4): o loop termina no último quadro
        let mut b = fake_bank();
        for s in b.strokes.iter_mut() {
            s.looping = s.looping.map(|(a, _)| (a, s.frames));
        }
        let dura = b.strokes.iter().map(|s| s.frames).max().unwrap();
        let mut s = synth_with_sample();
        s.set_sample(Some(Arc::new(b)));
        s.note_on(60, 100);
        let x = synth_render(&mut s, 4 * dura);
        let pico = |v: &[f32]| v.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!(pico(&x[3 * dura..]) > 0.5 * pico(&x[..dura / 2]), "{} {}", pico(&x[3 * dura..]), pico(&x[..dura / 2]));
    }

    #[test]
    fn com_realismo_o_timbre_acompanha_o_volume() {
        let st = |att: u8| Stroke { att, sr: 35_000.0, frames: 8, pcm: vec![0; (8 + PAD) * 2].into_boxed_slice(), looping: None, loop_x: 0.0, root: None, tune: 0.0, sfz: SfzExtra::default() };
        let v = [st(0), st(20), st(48), st(90)];
        let l = [0u16, 1, 2, 3];
        // 0 dB, -7,5 dB, -18 dB e -34 dB: a gravação feita naquele volume
        for (nivel, quer) in [(1.0, 0), (0.42, 1), (0.126, 2), (0.02, 3)] {
            assert_eq!(KvPiano::camada_do_nivel(&l, &v, nivel), quer, "{nivel}");
        }
        // SFZ: vale a faixa de força do arquivo (até 49, até 81, até 127)
        let f = [st(0), st(127 - 81), st(127 - 49)];
        let p = KvPiano::new(48_000.0);
        for (forca, quer) in [(30, 2), (49, 2), (50, 1), (81, 1), (82, 0), (127, 0)] {
            assert_eq!(p.camada_do_arquivo(&l[..3], &f, forca), quer, "{forca}");
        }
    }

    #[test]
    fn amostra_passa_pelo_filtro_e_pelo_envelope() {
        let mut s = synth_with_sample();
        s.note_on(60, 127);
        let open = rms(&synth_render(&mut s, 24_000)[4800..]);
        assert!(open > 0.01, "{open}");
        // filtro fechado em 60 Hz: a nota de 261 Hz quase some
        s.filter_on = true;
        s.cutoff = 60.0;
        s.key_track = 0.0;
        let closed = rms(&synth_render(&mut s, 24_000)[4800..]);
        assert!(closed < open * 0.2, "{closed} {open}");
        // soltou: o envelope do synth (release curto) apaga a amostra
        s.filter_on = false;
        s.note_off(60);
        synth_render(&mut s, 24_000);
        let after = rms(&synth_render(&mut s, 4800));
        assert!(after < open * 0.01, "{after}");
        // ataque lento: começa baixo
        let mut s = synth_with_sample();
        s.attack = 1.0;
        s.note_on(60, 127);
        let start = rms(&synth_render(&mut s, 960));
        assert!(start < open * 0.1, "{start}");
    }

    #[test]
    fn morph_da_roda_move_volume_e_corte() {
        let mut s = synth_with_sample();
        s.note_on(60, 127);
        let base = rms(&synth_render(&mut s, 24_000)[4800..]);
        assert!(base > 0.01);
        // roda no fundo com MORPH VOL +1: o volume da camada sobe um fader inteiro (o motor soma)
        s.morph[0][crate::synth::MORPH_VOL] = 1.0;
        s.morph_src[0] = 1.0;
        assert!((s.morph_volume() - 1.0).abs() < 1e-6);
        assert!((crate::engine::morph_layer_gain(0.0, s.morph_volume()) - 1.4).abs() < 1e-6);
        assert_eq!(crate::engine::morph_layer_gain(1.0, -1.0), 0.0);
        // roda abre o filtro: fechado em 60 Hz sem roda, aberto 5 oitavas acima com ela
        s.morph[0][crate::synth::MORPH_VOL] = 0.0;
        s.morph[0][crate::synth::MORPH_CUTOFF] = 1.0;
        s.filter_on = true;
        s.cutoff = 60.0;
        s.key_track = 0.0;
        let with_wheel = rms(&synth_render(&mut s, 24_000)[4800..]);
        s.morph_src[0] = 0.0;
        let without = rms(&synth_render(&mut s, 24_000)[4800..]);
        assert!(with_wheel > without * 3.0, "{with_wheel} {without}");
    }

    #[test]
    fn volume_da_amostra_no_synth_igual_ao_tocador() {
        // mesmo nível de antes (tocador de amostras) com força máxima e o envelope aberto
        let mut p = with_bank();
        p.note_on(60, 127);
        let old = rms(&render(&mut p, 24_000)[4800..]);
        let mut s = synth_with_sample();
        s.smp_gain = 1.0 / 0.33;
        s.note_on(60, 127);
        let new = rms(&synth_render(&mut s, 24_000)[4800..]);
        assert!((new / old - 1.0).abs() < 0.35, "{new} {old}");
    }

    #[test]
    fn plays_at_the_right_pitch_after_resampling() {
        let mut p = with_bank();
        p.note_on(60, 100);
        let x = render(&mut p, 24_000);
        assert!((freq(&x[2400..]) - 261.63).abs() < 0.3, "{}", freq(&x[2400..]));
        p.note_on(62, 100); // tecla 62 transposta da raiz 60
        let x = render(&mut p, 24_000);
        let _ = x;
    }

    #[test]
    fn velocity_is_monotonic_and_smooth() {
        let mut last = 0.0;
        for v in (10..=127).step_by(9) {
            let mut p = with_bank();
            p.note_on(60, v);
            let l = rms(&render(&mut p, 9_600)[2400..]);
            assert!(l > last, "força {v} não ficou mais forte");
            last = l;
        }
    }

    #[test]
    fn key_up_damps_and_pedal_holds() {
        let mut p = with_bank();
        p.note_on(60, 100);
        render(&mut p, 4800);
        p.note_off(60);
        let x = render(&mut p, 48_000);
        assert!(rms(&x[40_000..]) < 1e-4, "não abafou");
        let mut p = with_bank();
        p.controller(64, 127);
        p.note_on(60, 100);
        render(&mut p, 4800);
        p.note_off(60);
        let x = render(&mut p, 24_000);
        assert!(rms(&x[20_000..]) > 1e-3, "pedal não segurou");
        p.controller(64, 0);
        let x = render(&mut p, 48_000);
        assert!(rms(&x[40_000..]) < 1e-4, "pedal solto não abafou");
    }

    #[test]
    fn sostenuto_prende_so_a_tecla_que_estava_abaixada() {
        let mut p = with_bank();
        p.note_on(60, 100);
        render(&mut p, 4800);
        p.controller(66, 127);
        p.note_off(60);
        // tocada depois de pisar: abafa ao soltar
        p.note_on(62, 100);
        render(&mut p, 4800);
        p.note_off(62);
        render(&mut p, 24_000);
        assert!(p.voices.iter().any(|v| v.active && v.key == 60 && !v.releasing), "sostenuto não segurou o Dó");
        assert!(!p.voices.iter().any(|v| v.active && v.key == 62 && !v.is_release && !v.releasing), "sostenuto prendeu a tecla de fora");
        let x = render(&mut p, 24_000);
        assert!(rms(&x[20_000..]) > 1e-3, "o Dó não ficou soando");
        // o pedal da direita pisado e solto não abafa o que o do meio segura
        p.controller(64, 127);
        p.controller(64, 0);
        assert!(p.voices.iter().any(|v| v.active && v.key == 60 && !v.releasing), "o pedal da direita soltou o Dó preso no meio");
        p.controller(66, 0);
        let x = render(&mut p, 48_000);
        assert!(rms(&x[40_000..]) < 1e-4, "sostenuto solto não abafou");
    }

    #[test]
    fn sostenuto_solto_com_o_pedal_da_direita_pisado_deixa_soando() {
        let mut p = with_bank();
        p.note_on(60, 100);
        p.controller(66, 127);
        p.controller(64, 127);
        p.note_off(60);
        p.controller(66, 0);
        let x = render(&mut p, 24_000);
        assert!(rms(&x[20_000..]) > 1e-3, "o pedal da direita devia continuar segurando");
        p.controller(64, 0);
        let x = render(&mut p, 48_000);
        assert!(rms(&x[40_000..]) < 1e-4, "não abafou");
    }

    #[test]
    fn piano_de_armario_tem_pedal_da_esquerda_mais_leve() {
        let toca = |armario: bool, pedal: bool| {
            let mut b = fake_bank();
            b.armario = armario;
            let mut p = KvPiano::new(48_000.0);
            p.banks[0] = Some(Arc::new(b));
            if pedal {
                p.controller(67, 127);
            }
            p.note_on(60, 100);
            rms(&render(&mut p, 9600)[480..])
        };
        let (sem, cauda, armario) = (toca(false, false), toca(false, true), toca(true, true));
        assert!(cauda < armario && armario < sem, "{cauda} {armario} {sem}");
    }

    #[test]
    fn una_corda_toca_mais_baixo() {
        let mut p = with_bank();
        p.note_on(60, 100);
        let sem = rms(&render(&mut p, 9600)[480..]);
        let mut p = with_bank();
        p.controller(67, 127);
        p.note_on(60, 100);
        let com = rms(&render(&mut p, 9600)[480..]);
        assert!(com < sem * 0.85, "{com} {sem}");
        // vale para a nota tocada com o pedal no fundo: soltar o pedal não muda a que já soa
        let mut p = with_bank();
        p.controller(67, 127);
        p.controller(67, 0);
        p.note_on(60, 100);
        let x = rms(&render(&mut p, 9600)[480..]);
        assert!((x / sem - 1.0).abs() < 1e-6, "{x} {sem}");
    }

    #[test]
    fn long_note_loops_instead_of_cutting() {
        let mut p = with_bank();
        p.note_on(60, 100);
        let x = render(&mut p, 48_000 * 3); // amostra tem 1 s; o loop segura
        assert!(rms(&x[48_000 * 2..]) > 1e-3);
    }

    #[test]
    fn timbre_comp_unison_are_finite() {
        for t in 0..5 {
            let mut p = with_bank();
            p.set_timbre(t);
            p.dyn_comp = t.min(3);
            p.set_unison(t.min(3));
            p.note_on(60, 120);
            let x = render(&mut p, 9600);
            assert!(x.iter().all(|v| v.is_finite() && v.abs() < 4.0));
        }
    }

    #[test]
    fn real_npno_if_present() {
        let Ok(path) = std::env::var("KV_NPNO") else { return };
        let b = load_bank(Path::new(&path)).unwrap();
        assert!(b.strokes.len() > 10);
        eprintln!("{}: {} amostras, {:.0} MB", b.name, b.strokes.len(), b.memory_bytes() as f64 / 1e6);
    }

    #[test]
    fn sfz_loads_and_plays_in_tune() {
        let dir = std::env::temp_dir().join("kv_sfz_test");
        let _ = std::fs::create_dir_all(dir.join("smp"));
        let sr = 44_100u32;
        for (name, f, amp) in [("c4_p.wav", 261.63f32, 0.2f32), ("c4_f.wav", 261.63, 0.8), ("g4_f.wav", 392.0, 0.8), ("rel.wav", 0.0, 0.05)] {
            let x: Vec<f32> = (0..sr as usize)
                .map(|i| if f > 0.0 { (std::f32::consts::TAU * f * i as f32 / sr as f32).sin() * amp } else { amp * ((i * 7919) % 97) as f32 / 97.0 })
                .collect();
            crate::wav::write_pcm(&dir.join("smp").join(name), sr, 24, &[&x, &x], Some((20_000, 40_000))).unwrap();
        }
        let sfz = "// teste\n<control> default_path=smp/\n<global> loop_mode=loop_continuous\n<group> lokey=48 hikey=64 pitch_keycenter=c4\n<region> sample=c4_p.wav lovel=1 hivel=80\n<region> sample=c4_f.wav lovel=81 hivel=127\n<group> lokey=65 hikey=80\n<region> sample=g4_f.wav pitch_keycenter=67\n<group> trigger=release lokey=48 hikey=80 pitch_keycenter=60\n<region> sample=rel.wav\n";
        let path = dir.join("piano.sfz");
        std::fs::write(&path, sfz).unwrap();
        let bank = Bank::from_sfz(&path).unwrap();
        assert_eq!(bank.keys[60].normal.len(), 2);
        assert_eq!(bank.keys[70].normal.len(), 1);
        assert_eq!(bank.keys[60].release.len(), 1);
        assert!(bank.strokes[bank.keys[60].normal[0] as usize].looping.is_some());
        let mut p = KvPiano::new(48_000.0);
        p.banks[0] = Some(Arc::new(bank));
        // D4 a partir de C4 e A4 a partir de G4
        for (note, want) in [(62u8, 293.66f32), (69, 440.0)] {
            p.controller(123, 0);
            render(&mut p, 4800);
            p.note_on(note, 100);
            let x = render(&mut p, 24_000);
            let got = freq(&x[4800..]);
            assert!((got - want).abs() < want * 0.004, "{note}: {got} vs {want}");
            p.note_off(note);
        }
        // força: piano (camada fraca) mais baixo que forte
        p.controller(123, 0);
        render(&mut p, 9600);
        p.note_on(60, 30);
        let soft = rms(&render(&mut p, 9600));
        p.note_off(60);
        p.controller(123, 0);
        render(&mut p, 9600);
        p.note_on(60, 120);
        let loud = rms(&render(&mut p, 9600));
        assert!(loud > soft * 4.0, "{loud} {soft}");
    }

    /// Toca a nota e devolve a altura medida (e os dois canais).
    fn toca(p: &mut KvPiano, note: u8, n: usize) -> (f32, Vec<f32>, Vec<f32>) {
        p.controller(123, 0);
        let (mut l, mut r) = (vec![0.0; 9600], vec![0.0; 9600]);
        p.render_add(&mut l, &mut r);
        p.note_on(note, 100);
        let (mut l, mut r) = (vec![0.0; n], vec![0.0; n]);
        p.render_add(&mut l, &mut r);
        (freq(&l[2400..]), l, r)
    }

    #[test]
    fn sfz_round_robin_envelope_pan() {
        let dir = std::env::temp_dir().join(format!("kv_sfz_rr_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let sr = 48_000u32;
        for (name, f) in [("a.wav", 220.0f32), ("b.wav", 330.0), ("c.wav", 440.0)] {
            let x: Vec<f32> = (0..sr as usize).map(|i| (std::f32::consts::TAU * f * i as f32 / sr as f32).sin() * 0.5).collect();
            crate::wav::write_pcm(&dir.join(name), sr, 24, &[&x, &x], Some((10_000, 40_000))).unwrap();
        }
        let sfz = "<global> loop_mode=loop_continuous pitch_keycenter=60\n\
            <group> lokey=60 hikey=60 seq_length=3\n<region> sample=a.wav seq_position=1\n<region> sample=b.wav seq_position=2\n<region> sample=c.wav seq_position=3\n\
            <group> lokey=62 hikey=62 pitch_keycenter=62\n<region> sample=a.wav lorand=0 hirand=0.5\n<region> sample=c.wav lorand=0.5 hirand=1\n\
            <region> key=64 pitch_keycenter=64 sample=a.wav ampeg_attack=0.1 ampeg_release=1\n\
            <region> key=65 pitch_keycenter=65 sample=a.wav loop_mode=one_shot pan=-100\n\
            <region> lokey=66 hikey=80 pitch_keycenter=66 sample=a.wav pitch_keytrack=0 offset=1000\n\
            <region> key=81 pitch_keycenter=81 sample=a.wav\n";
        let path = dir.join("rr.sfz");
        std::fs::write(&path, sfz).unwrap();
        let bank = Bank::from_sfz(&path).unwrap();
        assert_eq!(bank.keys[60].normal.len(), 1);
        assert_eq!(bank.keys[60].alt.len(), 1);
        let mut p = KvPiano::new(48_000.0);
        p.banks[0] = Some(Arc::new(bank));
        // seq_length=3: as três amostras na ordem, e volta à primeira
        let f: Vec<f32> = (0..4).map(|_| toca(&mut p, 60, 12_000).0).collect();
        for (got, want) in f.iter().zip([220.0f32, 330.0, 440.0, 220.0]) {
            assert!((got - want).abs() < want * 0.01, "{f:?}");
        }
        // lorand/hirand: as duas aparecem
        let f: Vec<f32> = (0..30).map(|_| toca(&mut p, 62, 6000).0).collect();
        assert!(f.iter().any(|x| (x - 220.0).abs() < 5.0) && f.iter().any(|x| (x - 440.0).abs() < 5.0), "{f:?}");
        // ampeg_attack=0.1: o começo é baixo; ampeg_release=1: a nota segue depois de soltar
        let (_, l, _) = toca(&mut p, 64, 9600);
        assert!(rms(&l[..480]) < 0.2 * rms(&l[7200..9600]), "{} {}", rms(&l[..480]), rms(&l[7200..]));
        p.note_off(64);
        let depois = rms(&render(&mut p, 14_400)[12_000..]);
        assert!(depois > 0.05 * rms(&l[7200..9600]), "{depois}");
        // a mesma nota sem ampeg_release (soltura de piano, ~0,3 s) já calou
        let (_, l, _) = toca(&mut p, 81, 9600);
        p.note_off(81);
        assert!(rms(&render(&mut p, 14_400)[12_000..]) < 0.01 * rms(&l[7200..]));
        // one_shot segue depois de soltar; pan=-100 quase só na esquerda (o tampo espalha um pouco)
        let (_, l, r) = toca(&mut p, 65, 9600);
        assert!(rms(&r) < 0.1 * rms(&l), "{} {}", rms(&l), rms(&r));
        p.note_off(65);
        assert!(rms(&render(&mut p, 9600)) > 0.5 * rms(&l[4800..]));
        // pitch_keytrack=0: todas as teclas na mesma altura; offset começa adiante
        let (f72, _, _) = toca(&mut p, 72, 12_000);
        assert!((f72 - 220.0).abs() < 2.5, "{f72}");
        p.controller(123, 0);
        render(&mut p, 9600);
        p.note_on(70, 100);
        let v = p.voices.iter().find(|v| v.active && v.key == 70).unwrap();
        assert_eq!(v.pos, 1000.0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn decent_sampler_round_robin_e_envelope() {
        let r = crate::fontes::dspreset_regions(r#"<DecentSampler><groups attack="0.2" release="1.5"><group seqLength="2"><sample path="a.wav" rootNote="60" seqPosition="1" pan="-50" start="100"/><sample path="b.wav" rootNote="60" seqPosition="2"/></group></groups></DecentSampler>"#);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0]["seq_position"], "1");
        assert_eq!(r[1]["seq_length"], "2");
        assert_eq!(r[0]["ampeg_attack"], "0.2");
        assert_eq!(r[0]["ampeg_release"], "1.5");
        assert_eq!(r[0]["pan"], "-50");
        assert_eq!(r[0]["offset"], "100");
    }

    #[test]
    fn sfz_define_macros() {
        let r = parse_sfz("#define $EXT flac\n#define $EXTRA 9\n<control> default_path=Samples/\n<region> sample=027-D#1-PP.$EXT volume=$EXTRA\n");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].op.get("sample").map(String::as_str), Some("027-D#1-PP.flac"));
        assert_eq!(r[0].op.get("volume").map(String::as_str), Some("9"));
    }

    #[test]
    fn note_names_in_sfz() {
        assert_eq!(note_number("c4"), Some(60));
        assert_eq!(note_number("C#4"), Some(61));
        assert_eq!(note_number("eb3"), Some(51));
        assert_eq!(note_number("a-1"), Some(9));
        assert_eq!(note_number("72"), Some(72));
    }

    #[test]
    fn pedal_makes_a_soft_mechanical_noise() {
        let mut p = with_bank();
        render(&mut p, 2000);
        p.controller(64, 127);
        let x = render(&mut p, 9600);
        let peak = x.iter().fold(0f32, |a, v| a.max(v.abs()));
        assert!(peak > 1e-3 && peak < 0.05, "{peak}");
        p.pedal_noise = 0.0;
        p.controller(64, 0);
        let y = render(&mut p, 9600);
        // sem ruído no soltar (só a ressonância que sobrou, bem baixa)
        assert!(rms(&y) < rms(&x) * 0.5);
    }

    #[test]
    fn strings_resonate_with_the_pedal_down() {
        let level = |res: f32, pedal: bool| {
            let mut p = with_bank();
            p.pedal_noise = 0.0;
            p.soundboard = 0.0;
            p.resonance = res;
            if pedal {
                p.controller(64, 127);
            }
            p.note_on(60, 110);
            render(&mut p, 12_000);
            p.note_off(60);
            p.controller(123, 0); // corta as amostras: sobra só a ressonância
            render(&mut p, 14_400);
            let tail = render(&mut p, 9600);
            (rms(&tail), tail.iter().all(|v| v.is_finite()))
        };
        let (with, ok) = level(1.0, true);
        let (none, _) = level(0.0, true);
        let (up, _) = level(1.0, false);
        assert!(ok);
        assert!(none < 1e-6, "{none}");
        // cordas vibrando depois que a nota parou: audível mas discreto
        assert!(with > 2e-4 && with < 0.05, "{with}");
        // com o pedal solto só as cordas sem abafador (agudas) respondem: bem menos
        assert!(up < with * 0.5, "{up} {with}");
    }


    #[test]
    fn release_and_sustain_edits_make_it_drier() {
        let tail = |release: f32, sustain: f32| {
            let mut p = with_bank();
            p.pedal_noise = 0.0;
            p.resonance = 0.0;
            p.release = release;
            p.sustain = sustain;
            p.note_on(60, 100);
            let held = rms(&render(&mut p, 24_000)[19_200..]);
            p.note_off(60);
            render(&mut p, 4800);
            (held, rms(&render(&mut p, 4800)))
        };
        let (h_nat, dry) = tail(0.0, 1.0);
        let (_, nat) = tail(0.5, 1.0);
        let (_, long) = tail(1.0, 1.0);
        assert!(dry < nat * 0.5 && nat < long * 0.8, "{dry} {nat} {long}");
        let (h_short, _) = tail(0.5, 0.0);
        assert!(h_short < h_nat * 0.2, "{h_short} {h_nat}");
    }


    #[test]
    fn half_pedal_damps_partially() {
        let tail = |pedal: u8| {
            let mut p = with_bank();
            p.pedal_noise = 0.0;
            p.resonance = 0.0;
            p.soundboard = 0.0;
            p.controller(64, 127);
            p.note_on(60, 100);
            render(&mut p, 9600);
            p.note_off(60);
            p.controller(64, pedal);
            render(&mut p, 24_000);
            rms(&render(&mut p, 4800))
        };
        let (full, half, up) = (tail(127), tail(60), tail(0));
        assert!(full > half * 1.5 && half > up * 1.5, "{full} {half} {up}");
    }

}
