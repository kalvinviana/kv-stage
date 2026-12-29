//! Pianos elétricos de cordas Yamaha CP-70 e CP-80, recriados a partir de gravações reais.
//!
//! O CP é um piano de cauda em miniatura: o martelo bate num par de cordas e um captador
//! piezoelétrico embaixo do cavalete lê a força delas, sem tampo harmônico. Para soar como o
//! instrumento (e não "sintético"), o modelo não inventa o timbre: ele toca o que foi medido em
//! gravações de um CP-80 de verdade (Greg Sullivan, CC-BY 3.0; ver `cp_analise.py`):
//!
//! - cada parcial de cada nota/força gravada virou de 1 a 4 componentes (frequência, amplitude,
//!   fase e decaimento próprios). Juntos eles refazem o batimento das duas cordas, o decaimento
//!   em dois tempos e a cor do piezo exatamente como estão na gravação;
//! - os primeiros ~90 ms que os parciais não explicam (batida do martelo, mecânica, transiente
//!   do piezo) são tocados como gravados, por cima dos parciais;
//! - entre as notas gravadas (a cada 2–5 semitons) usa a mais próxima transposta; entre as
//!   forças, a camada mais próxima com o brilho e o volume ajustados de forma contínua.
//!
//! Por ser um modelo (e não um tocador de amostras) os ajustes do EDITAR mexem na física:
//! sustentação, batimento entre as cordas, abafador, dureza do martelo, ataque, captador.
//! O CP-70 sai do mesmo material com as diferenças do instrumento menor: cordas mais curtas
//! (mais inarmônico, menos fundamental no grave), cauda um pouco mais curta e o médio mais nasal.
//!
//! Créditos das gravações: Yamaha CP80 Electric Grand Piano, Greg Sullivan (sullivang.net),
//! mapeado por kinwie (github.com/sfzinstruments/GregSullivan.E-Pianos), CC-BY 3.0.
//!
//! Com o REALISMO o mesmo motor toca também o Rhodes (jRhodes3d, Jeff Learman, CC-BY 4.0) e o
//! Wurlitzer (EP200, Greg Sullivan, CC-BY 3.0), medidos do mesmo jeito (`ep_analise.py`).

use crate::piano::Biquad;
use std::f32::consts::TAU;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CpModel {
    Cp70,
    Cp80,
    /// Rhodes Mark I Stage de 1977 (jRhodes3d, Jeff Learman, CC-BY 4.0; ver `ep_analise.py`)
    Rhodes,
    /// a mesma haste pelo pré do Suitcase: graves e agudos cheios, satura antes
    Suitcase,
    /// Wurlitzer EP200 (Greg Sullivan, CC-BY 3.0)
    Wurli,
    /// Hohner Pianet T (Greg Sullivan, CC-BY 3.0): palheta puxada por uma almofada de silicone,
    /// captador magnético; a almofada volta e cala a palheta ao soltar a tecla
    Pianet,
    /// Piano de cauda (Salamander Grand V3, Yamaha C5, Alexander Holm, CC-BY 3.0; ver
    /// `piano_analise.py`): ataque gravado e parciais medidos; afinação esticada, abafadores,
    /// sostenuto, una corda e abertura estéreo calculados
    Cauda,
    /// Piano de armário calculado a partir das mesmas medidas: cordas mais curtas (mais
    /// inarmônico, afinação mais esticada, menos fundamental no grave), tampo menor (cauda mais
    /// curta), mais batimento entre as cordas, abafadores mais lentos e o médio "de caixa"
    Armario,
    /// RMI Electra-Piano: ondas quadradas de um gerador de tom (como num órgão) que passam por
    /// filtros e por um envelope que cai como a nota de um piano. Não sente a força da tecla.
    Rmi,
    /// Yamaha CP-30: um oscilador por tecla (dente de serra e pulso) com filtro que fecha
    /// enquanto a nota cai; a força abre o filtro e sobe o volume
    Cp30,
    /// Roland EP-30: divisores (quadrada e pulso) com filtro fixo e envelope de piano; a força
    /// muda o volume
    Ep30,
}

impl CpModel {
    /// Banco de medidas que o modelo toca.
    fn banco(self) -> usize {
        match self {
            CpModel::Cp70 | CpModel::Cp80 => 0,
            CpModel::Rhodes | CpModel::Suitcase => 1,
            CpModel::Wurli => 2,
            CpModel::Pianet => 3,
            CpModel::Cauda | CpModel::Armario => 4,
            CpModel::Rmi => BANCO_ELET,
            CpModel::Cp30 => BANCO_ELET + ELET_VOZES,
            CpModel::Ep30 => BANCO_ELET + 2 * ELET_VOZES,
        }
    }

    /// Piano eletrônico (os bancos são calculados, não gravados).
    fn eletronico(self) -> bool {
        matches!(self, CpModel::Rmi | CpModel::Cp30 | CpModel::Ep30)
    }

    /// Piano acústico: estéreo, sostenuto, una corda e afinação esticada.
    fn acustico(self) -> bool {
        matches!(self, CpModel::Cauda | CpModel::Armario)
    }
}

static DATA: [&[u8]; 5] = [
    include_bytes!("cp80_data.bin"),
    include_bytes!("rhodes_data.bin"),
    include_bytes!("wurli_data.bin"),
    include_bytes!("pianet_data.bin"),
    include_bytes!("cauda_data.bin"),
];
const DATA_SR: f32 = 48_000.0;
/// componentes por voz (o grave gravado tem até ~85)
const MAXC: usize = 96;
const MAX_VOICES: usize = 48;
/// centro de cada camada de força (PP, MP, F, FF) na escala de velocity do SFZ original
const LAYER_VEL_DATA: [&[f32]; 5] = [&[25.0, 66.0, 93.0, 116.0], &[20.0, 50.0, 76.0, 100.0, 120.0], &[20.0, 52.0, 80.0, 112.0], &[48.0, 108.0], &[30.0, 53.0, 84.0, 116.0]];
/// última força de cada camada, como nos mapas SFZ das gravações (no Rhodes, o meio da passagem)
const CORTES_DATA: [&[f32]; 5] = [&[49.0, 81.0, 103.0], &[42.0, 72.0, 94.0, 111.0], &[37.0, 65.0, 89.0], &[82.0], &[41.0, 68.0, 100.0]];
/// força e cortes de camada de cada banco; os eletrônicos têm uma camada só (a força muda o
/// volume e o filtro no cálculo)
fn layer_vel(banco: usize) -> &'static [f32] {
    if banco < BANCO_ELET { LAYER_VEL_DATA[banco] } else { &[100.0] }
}
fn cortes(banco: usize) -> &'static [f32] {
    if banco < BANCO_ELET { CORTES_DATA[banco] } else { &[] }
}

/// nível de saída (casado com os outros pianos elétricos modelados)
const TRIM: f32 = 0.28;
/// os bancos do Rhodes e do Wurlitzer vêm com o volume igualado (0,1 de RMS)
const TRIM_EP: f32 = 1.1;
/// O Pianet T medido sai ~5 dB acima dos outros elétricos (palheta curta, quase sem ataque):
/// fica perto do Suitcase.
const TRIM_PIANET: f32 = 0.6;
/// Piano acústico medido (volume igualado como no Rhodes): uns 2 dB acima do CP-80, como um
/// piano de cauda ao lado de um elétrico.
const TRIM_ACUSTICO: f32 = 0.6;
/// pianos eletrônicos calculados (volume de cada tecla igualado em 0,1 de RMS): RMI, CP-30 e
/// EP-30 casados com o CP-80 e a cauda (perto de -24 LUFS na nota do `kv-volume`)
const TRIM_ELET: [f32; 3] = [0.88, 0.85, 0.72];
/// primeira tecla sem abafador no piano de cauda e no de armário: o Fá 6, como no CP
pub const ACUSTICO_LIVRE_DE: u8 = 89;

/// Afinação esticada (cents) de um piano de cauda, como a do Yamaha C5 medido: o grave cai até
/// ~20 cents no Lá 0 e o agudo sobe ~2,5 vezes por oitava a partir do Dó 4 (≈ +37 no Dó 8). O
/// armário, mais inarmônico, estica 40% a mais.
pub fn esticada(key: f32, armario: bool) -> f32 {
    let c = if key < 57.0 {
        -20.0 * ((57.0 - key) / 36.0).powf(1.6)
    } else if key > 60.0 {
        2.4 * 2.5f32.powf((key - 72.0) / 12.0) - 0.96
    } else {
        0.0
    };
    if armario {
        c * 1.4
    } else {
        c
    }
}

#[derive(Clone, Copy)]
struct Comp {
    ratio: f32,
    amp: f32,
    t60: f32,
    phase: f32,
    n: f32,
    /// centro (média ponderada) dos componentes do mesmo parcial: referência do BATIMENTO
    center: f32,
}

struct Entry {
    key: u8,
    layer: u8,
    gain: f32,
    b: f32,
    comps: Vec<Comp>,
    res: Vec<f32>,
}

struct Bank {
    entries: Vec<Entry>,
    keys: Vec<u8>,
}

fn bank(i: usize) -> &'static Bank {
    static B: [OnceLock<Bank>; NUM_BANCOS] = [const { OnceLock::new() }; NUM_BANCOS];
    B[i].get_or_init(|| if i < BANCO_ELET { parse(DATA[i]) } else { gera_eletronico(i - BANCO_ELET) })
}

/// Volume das gravações do CP-80, por tecla e por camada. As quatro camadas foram gravadas com volumes
/// diferentes, e a troca de uma para a outra dava um degrau de até 10 dB com um ponto a mais de força;
/// uma ou outra gravação também saiu fora do lugar (o Fá# 7 médio 9 dB acima do forte).
struct Nivel {
    /// quanto falta em cada gravação para ela ficar no volume da tecla na camada mais forte (dB)
    acerto: Vec<f32>,
    /// volume de cada camada em relação à mais forte (dB), medido nas teclas que têm as duas
    camada: Vec<f32>,
}

/// Janela em que o volume de uma gravação é medido (s)
const NIVEL_S: f32 = 0.3;

/// Energia dos parciais no começo da nota, com o brilho `tilt` (só para comparar um brilho com outro).
fn energia(e: &Entry, tilt: f32) -> f32 {
    e.comps.iter().map(|c| {
        let x = 13.815_51 * NIVEL_S / c.t60.max(0.002);
        (c.amp * c.n.powf(tilt)).powi(2) * (1.0 - (-x).exp()) / x
    }).sum()
}

/// Volume (dB) do começo de uma gravação, tocada de verdade: parciais e ataque somados (um pode
/// cancelar parte do outro, por isso não basta somar as energias).
fn volume_gravado(e: &Entry) -> f32 {
    let n = (DATA_SR * NIVEL_S) as usize;
    let mut y: Vec<f32> = e.res.iter().map(|x| 2.0 * x).chain(std::iter::repeat(0.0)).take(n).collect();
    let f0 = 440.0 * 2f32.powf((f32::from(e.key) - 69.0) / 12.0);
    for c in &e.comps {
        let f = c.ratio * f0;
        if f >= DATA_SR * 0.45 {
            continue;
        }
        let w = TAU * f / DATA_SR;
        let r = (-6.907_755 / (c.t60.max(0.002) * DATA_SR)).exp();
        let (a1, a2) = (2.0 * r * w.cos(), -r * r);
        let (mut y1, mut y2) = (c.amp * (c.phase - w).cos() / r, c.amp * (c.phase - 2.0 * w).cos() / (r * r));
        // até cair 60 dB
        for o in y.iter_mut().take((c.t60 * DATA_SR) as usize + 1) {
            let v = a1 * y1 + a2 * y2;
            (y1, y2) = (v, y1);
            *o += v;
        }
    }
    10.0 * (y.iter().map(|v| v * v).sum::<f32>() / n as f32 * e.gain * e.gain + 1e-12).log10()
}

fn nivel_cp() -> &'static Nivel {
    static N: OnceLock<Nivel> = OnceLock::new();
    N.get_or_init(|| {
        let b = bank(0);
        let vol: Vec<f32> = b.entries.iter().map(volume_gravado).collect();
        let mediana = |mut v: Vec<f32>| {
            v.sort_by(f32::total_cmp);
            if v.is_empty() { 0.0 } else { 0.5 * (v[(v.len() - 1) / 2] + v[v.len() / 2]) }
        };
        let de = |key: u8, l: u8| b.entries.iter().position(|e| e.key == key && e.layer == l).map(|i| vol[i]);
        let top = layer_vel(0).len() as u8 - 1;
        let camada: Vec<f32> = (0..=top).map(|l| mediana(b.keys.iter().filter_map(|&k| Some(de(k, l)? - de(k, top)?)).collect())).collect();
        // volume da tecla: o do meio entre as gravações dela
        let acerto = b.entries.iter().zip(&vol).map(|(e, v)| mediana((0..=top).filter_map(|l| Some(de(e.key, l)? - camada[l as usize])).collect()) - v).collect();
        Nivel { acerto, camada }
    })
}

/// CP-80: o ganho que põe a gravação `ei` no volume da tecla nessa força, andando sem degrau de uma
/// camada para a outra. `tilt` é o brilho que a força dá dentro da camada: ele também muda o volume.
fn ganho_cp(ei: usize, vel: f32, tilt: f32) -> f32 {
    let (n, c, e) = (nivel_cp(), layer_vel(0), &bank(0).entries[ei]);
    let i = c.iter().filter(|x| vel > **x).count().clamp(1, c.len() - 1);
    let x = ((vel - c[i - 1]) / (c[i] - c[i - 1])).clamp(0.0, 1.0);
    let brilho = (energia(e, 0.0) / energia(e, tilt).max(1e-20)).sqrt();
    brilho * 10f32.powf((n.acerto[ei] + n.camada[i - 1] + (n.camada[i] - n.camada[i - 1]) * x) / 20.0)
}

// ---------------- Pianos eletrônicos: RMI Electra-Piano, Yamaha CP-30, Roland EP-30 ----------------

/// primeiro banco calculado (os anteriores vêm das gravações)
const BANCO_ELET: usize = 5;
/// timbres (VOZ) de cada piano eletrônico
pub const ELET_VOZES: usize = 4;
const NUM_BANCOS: usize = BANCO_ELET + 3 * ELET_VOZES;

#[derive(Clone, Copy)]
enum Onda {
    /// só os harmônicos ímpares (1/n)
    Quadrada,
    /// pulso com a largura dada (0..0,5)
    Pulso(f32),
    /// dente de serra (todos, 1/n)
    Serra,
}

/// Um timbre de piano eletrônico: a onda e o filtro de cada tom (8', 4'...) e como a nota cai.
#[derive(Clone, Copy)]
struct ElVoz {
    /// (pé: 1 = 8', 2 = 4', 0,5 = 16'; nível; onda)
    tons: [(f32, f32, Onda); 2],
    /// passa-baixa de 2 polos: corte (Hz) e Q; `segue` faz o corte andar com a tecla (0 fixo,
    /// 1 acompanha a nota)
    fc: f32,
    q: f32,
    segue: f32,
    /// realce do formante (Hz, dB, Q): o "nasal" do alaúde e do clavi
    pico: (f32, f32, f32),
    /// decaimento (s, t60 da fundamental no Dó 4) e quanto o agudo cai antes (Hz onde o t60 cai
    /// à metade: é o filtro do envelope fechando)
    t: f32,
    fd: f32,
    /// segundo oscilador desafinado (cents; 0 = um só): o coro do CP-30
    coro: f32,
}

const fn vz(tons: [(f32, f32, Onda); 2], fc: f32, q: f32, segue: f32, pico: (f32, f32, f32), t: f32, fd: f32, coro: f32) -> ElVoz {
    ElVoz { tons, fc, q, segue, pico, t, fd, coro }
}

const SEM: (f32, f32, Onda) = (1.0, 0.0, Onda::Quadrada);
const SEM_PICO: (f32, f32, f32) = (1000.0, 0.0, 1.0);

/// [RMI, CP-30, EP-30] × VOZ. O RMI soma o pé de 4' (como os tabs do Electra-Piano); o CP-30
/// tem o dente de serra e o filtro que acompanha a tecla; o EP-30 é quadrada com pulso, filtro
/// fixo.
const ELET: [[ElVoz; ELET_VOZES]; 3] = [
    [
        // PIANO: 8' e 4' quadradas, filtro escuro
        vz([(1.0, 1.0, Onda::Quadrada), (2.0, 0.45, Onda::Quadrada)], 1600.0, 0.7, 0.3, SEM_PICO, 3.2, 1800.0, 0.0),
        // CRAVO: pulso estreito, filtro aberto, cai depressa
        vz([(1.0, 1.0, Onda::Pulso(0.18)), (2.0, 0.5, Onda::Pulso(0.18))], 6500.0, 1.1, 0.2, SEM_PICO, 1.3, 3500.0, 0.0),
        // ALAUDE: quadrada com o formante do meio
        vz([(1.0, 1.0, Onda::Quadrada), SEM], 2600.0, 0.8, 0.2, (1200.0, 8.0, 2.2), 1.7, 2200.0, 0.0),
        // CELESTA: 4' e 2' redondos, curtos
        vz([(2.0, 1.0, Onda::Quadrada), (4.0, 0.35, Onda::Quadrada)], 1100.0, 0.6, 0.5, SEM_PICO, 1.1, 1500.0, 0.0),
    ],
    [
        // PIANO 1: dente de serra, o filtro fecha enquanto cai
        vz([(1.0, 1.0, Onda::Serra), SEM], 1100.0, 0.8, 0.5, SEM_PICO, 4.0, 1200.0, 0.0),
        // PIANO 2: serra e pulso com o segundo oscilador desafinado
        vz([(1.0, 1.0, Onda::Serra), (1.0, 0.6, Onda::Pulso(0.3))], 3200.0, 1.0, 0.6, SEM_PICO, 3.5, 1600.0, 6.0),
        // CRAVO: pulso brilhante e curto
        vz([(1.0, 1.0, Onda::Pulso(0.25)), (2.0, 0.3, Onda::Serra)], 7000.0, 1.2, 0.3, SEM_PICO, 1.4, 4000.0, 0.0),
        // CLAVI: pulso fino com o filtro ressonante
        vz([(1.0, 1.0, Onda::Pulso(0.1)), SEM], 3000.0, 3.0, 0.5, (1500.0, 4.0, 1.5), 1.0, 2500.0, 0.0),
    ],
    [
        // PIANO: quadrada e pulso, filtro fixo médio
        vz([(1.0, 1.0, Onda::Quadrada), (1.0, 0.5, Onda::Pulso(0.25))], 2000.0, 0.75, 0.1, SEM_PICO, 3.0, 1700.0, 0.0),
        // PIANO BRILHANTE: o mesmo com o filtro aberto
        vz([(1.0, 1.0, Onda::Quadrada), (1.0, 0.5, Onda::Pulso(0.25))], 4500.0, 0.9, 0.1, SEM_PICO, 2.8, 2600.0, 0.0),
        // CRAVO: pulso e 4'
        vz([(1.0, 1.0, Onda::Pulso(0.2)), (2.0, 0.4, Onda::Pulso(0.2))], 6000.0, 1.1, 0.1, SEM_PICO, 1.3, 3500.0, 0.0),
        // VIBRAFONE: quase seno, longo
        vz([(1.0, 1.0, Onda::Quadrada), (4.0, 0.12, Onda::Quadrada)], 700.0, 0.55, 0.6, SEM_PICO, 5.0, 900.0, 0.0),
    ],
];

/// Amplitude do harmônico `n` da onda.
fn onda_amp(o: Onda, n: usize) -> f32 {
    let nf = n as f32;
    match o {
        Onda::Quadrada => if n % 2 == 1 { 1.0 / nf } else { 0.0 },
        Onda::Serra => 1.0 / nf,
        Onda::Pulso(d) => (std::f32::consts::PI * nf * d).sin().abs() / nf,
    }
}

/// Banco calculado de um piano eletrônico: uma entrada por tecla (Lá 0 a Dó 8), harmônicos
/// exatos da onda, filtrados; o agudo de cada nota cai antes (o envelope fecha o filtro).
fn gera_eletronico(i: usize) -> Bank {
    let vz = ELET[i / ELET_VOZES][i % ELET_VOZES];
    let mut entries = Vec::with_capacity(88);
    for key in 21u8..=108 {
        let kf = f32::from(key);
        let f0 = 440.0 * 2f32.powf((kf - 69.0) / 12.0);
        let fc = vz.fc * (f0 / 261.6).powf(vz.segue);
        let tk = (vz.t * 2f32.powf(-(kf - 60.0) / 18.0)).clamp(0.3, 14.0);
        let mut comps: Vec<Comp> = Vec::new();
        for (pe, nivel, onda) in vz.tons {
            if nivel <= 0.0 {
                continue;
            }
            for n in 1..=MAXC {
                let ratio = pe * n as f32;
                let f = ratio * f0;
                if f > 20_000.0 {
                    break;
                }
                let mut a = nivel * onda_amp(onda, n);
                if a <= 0.0 {
                    continue;
                }
                let x = f / fc;
                a /= ((1.0 - x * x).powi(2) + (x / vz.q).powi(2)).sqrt();
                if vz.pico.1 != 0.0 {
                    let y = (f / vz.pico.0).ln() * vz.pico.2;
                    a *= 10f32.powf(vz.pico.1 * (-y * y).exp() / 20.0);
                }
                if a < 2e-4 {
                    continue;
                }
                let t60 = (tk / (1.0 + f / vz.fd)).max(0.3);
                let c = Comp { ratio, amp: a, t60, phase: -std::f32::consts::FRAC_PI_2, n: ratio, center: ratio };
                if vz.coro > 0.0 {
                    let d = 2f32.powf(vz.coro / 1200.0);
                    comps.push(Comp { amp: a * 0.7, ..c });
                    comps.push(Comp { ratio: ratio * d, amp: a * 0.7, ..c });
                } else {
                    comps.push(c);
                }
            }
        }
        // os mais fortes primeiro (a voz guarda até MAXC), e o volume de cada tecla igualado
        comps.sort_by(|a, b| b.amp.total_cmp(&a.amp));
        comps.truncate(MAXC);
        let rms = (comps.iter().map(|c| c.amp * c.amp).sum::<f32>() * 0.5).sqrt().max(1e-9);
        for c in comps.iter_mut() {
            c.amp *= 0.1 / rms;
        }
        entries.push(Entry { key, layer: 0, gain: 1.0, b: 0.0, comps, res: Vec::new() });
    }
    let keys = entries.iter().map(|e| e.key).collect();
    Bank { entries, keys }
}

fn parse(d: &[u8]) -> Bank {
    let mut p = 0usize;
    let mut rd = |n: usize| {
        let s = &d[p..p + n];
        p += n;
        s
    };
    let f32le = |s: &[u8]| f32::from_le_bytes([s[0], s[1], s[2], s[3]]);
    let u32le = |s: &[u8]| u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
    let u16le = |s: &[u8]| u16::from_le_bytes([s[0], s[1]]);
    assert_eq!(rd(4), b"KVCP");
    let ver = u32le(rd(4));
    assert_eq!(ver, 3, "cp80_data.bin: versão");
    let count = u32le(rd(4)) as usize;
    let mut entries = Vec::with_capacity(count);
    for _ in 0..count {
        let key = rd(1)[0];
        let layer = rd(1)[0];
        let vdb = f32le(rd(4));
        let f0 = f32le(rd(4));
        let b = f32le(rd(4));
        let nc = u16le(rd(2)) as usize;
        let nr = u16le(rd(2)) as usize;
        let scale = f32le(rd(4));
        let mut comps = Vec::with_capacity(nc);
        for _ in 0..nc {
            let c = rd(20);
            comps.push(Comp {
                ratio: f32le(&c[0..4]),
                amp: f32le(&c[4..8]),
                t60: f32le(&c[8..12]),
                phase: f32le(&c[12..16]),
                n: f32le(&c[16..20]),
                center: 0.0,
            });
        }
        // centro de cada parcial (para escalar o batimento sem mudar a afinação)
        for i in 0..comps.len() {
            let n = comps[i].n;
            let (mut s, mut w) = (0f32, 0f32);
            for c in comps.iter().filter(|c| c.n == n) {
                s += c.ratio * c.amp;
                w += c.amp;
            }
            comps[i].center = if w > 0.0 { s / w } else { comps[i].ratio };
        }
        comps.truncate(MAXC);
        let raw = rd(nr * 2);
        let res = raw.chunks(2).map(|c| f32::from(i16::from_le_bytes([c[0], c[1]])) * scale).collect();
        let _ = f0;
        entries.push(Entry { key, layer, gain: 10f32.powf(vdb / 20.0), b, comps, res });
    }
    let mut keys: Vec<u8> = entries.iter().map(|e| e.key).collect();
    keys.sort_unstable();
    keys.dedup();
    Bank { entries, keys }
}

#[derive(Clone)]
struct Voice {
    active: bool,
    key: u8,
    held: bool,
    sustained: bool,
    nc: usize,
    a1: [f32; MAXC],
    a2: [f32; MAXC],
    y1: [f32; MAXC],
    y2: [f32; MAXC],
    /// amostras até cada componente cair abaixo de 1e-6, quando para de ser calculado. Conta
    /// amostra a amostra: a corda para na mesma amostra com qualquer tamanho de bloco.
    life: [u32; MAXC],
    freq: [f32; MAXC],
    t60: [f32; MAXC],
    /// ataque gravado: qual entrada, posição e passo de leitura, ganho
    banco: usize,
    res_entry: usize,
    res_pos: f32,
    res_step: f32,
    res_gain: f32,
    noise: f32,
    noise_mul: f32,
    /// sorteio do ruído desta nota (cada nota tem o seu: o som não depende do tamanho do bloco)
    rng: u32,
    age: u64,
    /// piano acústico: posição no estéreo (-1 grave à esquerda .. 1) e presa pelo sostenuto
    pan: f32,
    sost: bool,
    /// decaimento natural de cada componente (o meio pedal abafa e devolve)
    t60n: [f32; MAXC],
    /// barulho da tecla voltando (piano acústico): baque grave e estalo, cada um com o seu fim
    tk: f32,
    tk_mul: f32,
    tk_ph: f32,
    tk_inc: f32,
    tk_c: f32,
    tk_cmul: f32,
    /// sorteio do estalo (separado do ruído do abafador: o som não depende do bloco)
    tk_rng: u32,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            key: 0,
            held: false,
            sustained: false,
            nc: 0,
            a1: [0.0; MAXC],
            a2: [0.0; MAXC],
            y1: [0.0; MAXC],
            y2: [0.0; MAXC],
            life: [0; MAXC],
            freq: [0.0; MAXC],
            t60: [0.0; MAXC],
            banco: 0,
            res_entry: 0,
            res_pos: 0.0,
            res_step: 1.0,
            res_gain: 0.0,
            noise: 0.0,
            noise_mul: 0.0,
            rng: 1,
            age: 0,
            pan: 0.0,
            sost: false,
            t60n: [0.0; MAXC],
            tk: 0.0,
            tk_mul: 0.0,
            tk_ph: 0.0,
            tk_inc: 0.0,
            tk_c: 0.0,
            tk_cmul: 0.0,
            tk_rng: 1,
        }
    }
}

// ---------------- Acústicos 2: cordas soltas, duplex e tampo ----------------

/// Uma corda por tecla (21..108) do piano de cauda e do de armário: com o abafador levantado
/// (pedal, tecla segura, sostenuto ou região sem abafador) ela vibra junto com o que soa.
struct Corda {
    buf: Vec<f32>,
    w: usize,
    /// atraso (amostras), decaimento solta e abafada: [cauda, armário] (afinações esticadas
    /// diferentes, e o armário tem tampo menor)
    len: [f32; 2],
    g_open: [f32; 2],
    g_closed: [f32; 2],
    gin: f32,
    lp: f32,
    level: f32,
    /// lugar no estéreo, igual ao da nota: [cauda, armário]
    pan: [f32; 2],
    /// parada (estado zerado) desde o último bloco calculado
    parada: bool,
}

const CORDA_LP: f32 = 0.3;
/// quanto do som entra nas cordas soltas (com a SIMPATIA no máximo)
const CORDA_IN: f32 = 0.0016 * CORDA_K;
/// atraso (s) do som até as outras cordas
const CORDA_ATRASO: f32 = 0.0053;
const CORDA_K: f32 = 8.0;
/// as cordas sem abafador do agudo recebendo o brilho (DUPLEX no máximo)
const DUPLEX_IN: f32 = 0.004;
/// nível abaixo do qual uma corda sem entrada para de ser calculada (e é zerada)
const CORDA_PARADA: f32 = 1e-9;
/// passo máximo da entrada da corda por amostra (0 a 1 em 256 amostras, ~5 ms)
const CORDA_PASSO: f32 = 1.0 / 256.0;
/// mistura do tampo com o TAMPO no máximo
const TAMPO_MIX: f32 = 0.3;
/// amostras em silêncio até o tampo parar de ser calculado (mais que a linha mais longa)
const TAMPO_FIM: u32 = 2048;

fn make_cordas(sr: f32) -> Vec<Corda> {
    (21u8..=108)
        .map(|k| {
            let kf = f32::from(k);
            let t = (kf - 21.0) / 87.0;
            let mut c = Corda { buf: Vec::new(), w: 0, len: [0.0; 2], g_open: [0.0; 2], g_closed: [0.0; 2], gin: 0.0, lp: 0.0, level: 0.0, pan: [0.0; 2], parada: true };
            corda_afina(&mut c, k, sr, 0.0);
            for m in 0..2 {
                c.pan[m] = ((kf - 64.5) / 43.5) * if m == 1 { 0.25 } else { 0.5 };
            }
            let _ = t;
            // espaço para afinar até CORDA_CENTS abaixo (temperamento, nota por nota, idade)
            let maior = c.len[0].max(c.len[1]) * 2f32.powf(CORDA_CENTS / 1200.0);
            c.buf = vec![0.0; maior.ceil() as usize + 4];
            c
        })
        .collect()
}

/// quanto (cents) uma corda solta pode ser afinada para baixo ou para cima
const CORDA_CENTS: f32 = 190.0;

/// Afina a corda da tecla `k` (atraso e decaimento) com `cents` de desvio da afinação esticada.
fn corda_afina(c: &mut Corda, k: u8, sr: f32, cents: f32) {
    let kf = f32::from(k);
    let t = (kf - 21.0) / 87.0;
    for m in 0..2 {
        let arm = m == 1;
        let f = 440.0 * 2f32.powf((kf - 69.0) / 12.0) * 2f32.powf(esticada(kf, arm) / 1200.0);
        let f = if cents != 0.0 { f * 2f32.powf(cents.clamp(-CORDA_CENTS, CORDA_CENTS) / 1200.0) } else { f };
        // atraso do filtro do laço (~a/(1-a)) descontado para manter a afinação
        c.len[m] = sr / f - CORDA_LP / (1.0 - CORDA_LP);
        let t60_open = 9.0 * (1.2f32 / 9.0).powf(t) * if arm { 0.7 } else { 1.0 };
        let g = |t60: f32| 10f32.powf(-3.0 * (sr / f) / (t60 * sr));
        c.g_open[m] = g(t60_open);
        c.g_closed[m] = g(if arm { 0.084 } else { 0.06 });
    }
}

/// Acústicos 3: NOVO A VELHO no máximo: desafinação de cada tecla (cents) e volume desigual (dB)
const IDADE_CENTS: f32 = 12.0;
const IDADE_DB: f32 = 1.5;
/// TAMPA fechada: corte do agudo (Hz) e quanto dele sai
const TAMPA_HZ: f32 = 1200.0;
const TAMPA_CORTE: f32 = 0.65;

/// Linhas do tampo (s): quatro linhas curtas realimentadas, a madeira do de cauda e a do
/// armário (menor: linhas mais curtas)
const TAMPO_LINHAS: [[f32; 4]; 2] = [[0.0071, 0.0113, 0.0167, 0.0229], [0.0053, 0.0083, 0.0121, 0.0163]];

fn noise(rng: &mut u32) -> f32 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 17;
    *rng ^= *rng << 5;
    (*rng as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// Variações fixas de cada tecla (o instrumento real não é perfeito): número pseudoaleatório.
/// `qual` separa os sorteios da mesma tecla.
fn key_rand(key: u8, qual: u32) -> f32 {
    let mut x = u32::from(key).wrapping_mul(2_246_822_519) ^ qual.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

pub struct KvCp {
    sr: f32,
    pub model: CpModel,
    voices: Vec<Voice>,
    pedal: bool,
    rng: u32,
    clock: u64,
    /// EDITAR (0,5 = como gravado)
    /// dureza do martelo: brilho dos parciais
    pub hardness: f32,
    /// saturação do pré do piezo
    pub bark: f32,
    /// presença do captador
    pub pickup: f32,
    /// batida do martelo (o ataque gravado)
    pub bell: f32,
    pub sustain: f32,
    /// batimento entre as duas cordas de cada nota (0,5 = como gravado)
    pub beat: f32,
    pub damper: f32,
    pub noise_level: f32,
    pub variation: f32,
    /// REALISMO: cada batida sai um pouco diferente e o abafador faz barulho (0 = como antes)
    pub realismo: f32,
    pre: [Biquad; 3],
    pre_on: bool,
    eq: [Biquad; 2],
    eq_on: bool,
    dc: [f32; 2],
    /// piano acústico: o canal direito (o esquerdo usa `dc`)
    dc_r: [f32; 2],
    /// pedais do meio e da esquerda (só no piano acústico)
    sostenuto: bool,
    una_corda: bool,
    /// Acústicos 2 (todos 0 = como a 0.44.0): ressonância das cordas soltas, cordas sem
    /// abafador do agudo tocando junto (duplex), tampo, barulho do pedal e da tecla, meio pedal
    pub simpatia: f32,
    pub duplex: f32,
    pub tampo: f32,
    pub ruido_pedal: f32,
    pub ruido_tecla: f32,
    pub meio_pedal: bool,
    /// Acústicos 3 (cauda e armário): desvio de cada nota da oitava (temperamento e tom, cents)
    pub desvio: [f32; 12],
    /// ajuste nota por nota, Lá 0 a Dó 8: volume (dB), afinação (cents), dureza do martelo (-1..1)
    pub nota_db: [f32; 88],
    pub nota_cents: [f32; 88],
    pub nota_dureza: [f32; 88],
    /// TAMPA: 0 fechada, 0,5 meia, 1 aberta (como era)
    pub tampa: f32,
    tampa_lp: [f32; 2],
    /// MICROFONE: 0 de quem toca (como era), 1 da plateia, 2 perto das cordas
    pub mic: u8,
    /// NOVO A VELHO: 0 novo (como era) .. 1 velho
    pub idade: f32,
    /// pedal da direita: 0 solto .. 1 no fundo (com o meio pedal ligado)
    pedal_level: f32,
    /// VOZ do piano eletrônico (RMI, CP-30, EP-30): 0..3
    pub voz_elet: u8,
    keys_held: [bool; 128],
    cordas: Vec<Corda>,
    dup_lp: f32,
    dup_a: f32,
    /// o som chega às outras cordas pelo cavalete e pelo tampo, um pouco depois: sem esse
    /// atraso a corda vizinha respondia em oposição e apagava um pouco a nota
    ent_buf: Vec<f32>,
    ent_w: usize,
    tabua: [Vec<f32>; 8],
    /// posição de escrita de cada linha do tampo (a leitura é a seguinte)
    tabua_w: [usize; 4],
    tabua_lp: [f32; 4],
    tabua_quieta: u32,
    ruido: crate::piano::PedalNoise,
}

/// primeira tecla sem abafador no CP-70/80 (Fá 6), como num piano de cauda
pub const CP_LIVRE_DE: u8 = 89;

impl KvCp {
    pub fn new(sample_rate: f32) -> Self {
        for i in 0..NUM_BANCOS {
            bank(i);
        }
        nivel_cp();
        let mut c = Self {
            sr: sample_rate,
            model: CpModel::Cp80,
            voices: vec![Voice::default(); MAX_VOICES],
            pedal: false,
            rng: 0xC970_0080,
            clock: 0,
            hardness: 0.5,
            bark: 0.5,
            pickup: 0.5,
            bell: 0.5,
            sustain: 0.5,
            beat: 0.5,
            damper: 0.5,
            noise_level: 0.5,
            variation: 0.5,
            realismo: 0.0,
            pre: [Biquad::flat(); 3],
            pre_on: false,
            eq: [Biquad::flat(); 2],
            eq_on: false,
            dc: [0.0; 2],
            dc_r: [0.0; 2],
            sostenuto: false,
            una_corda: false,
            simpatia: 0.0,
            duplex: 0.0,
            tampo: 0.0,
            ruido_pedal: 0.0,
            ruido_tecla: 0.0,
            meio_pedal: false,
            desvio: [0.0; 12],
            nota_db: [0.0; 88],
            nota_cents: [0.0; 88],
            nota_dureza: [0.0; 88],
            tampa: 1.0,
            tampa_lp: [0.0; 2],
            mic: 0,
            idade: 0.0,
            pedal_level: 0.0,
            voz_elet: 0,
            keys_held: [false; 128],
            cordas: make_cordas(sample_rate),
            dup_lp: 0.0,
            dup_a: 1.0 - (-TAU * 1500.0 / sample_rate).exp(),
            ent_buf: vec![0.0; (sample_rate * CORDA_ATRASO) as usize + 1],
            ent_w: 0,
            tabua: std::array::from_fn(|i| vec![0.0; (sample_rate * TAMPO_LINHAS[i / 4][i % 4]) as usize + 2]),
            tabua_w: [0; 4],
            tabua_lp: [0.0; 4],
            tabua_quieta: u32::MAX,
            ruido: crate::piano::PedalNoise::default(),
        };
        c.set_model(CpModel::Cp80);
        c
    }

    pub fn set_model(&mut self, m: CpModel) {
        if m != self.model {
            // outro piano: as cordas soltas e o tampo do anterior param (sem alocar)
            self.cala_acustico();
        }
        self.model = m;
        if !m.acustico() {
            // os pedais do meio e da esquerda só existem no piano acústico
            self.sostenuto = false;
            self.una_corda = false;
            for v in self.voices.iter_mut() {
                v.sost = false;
            }
        }
        self.update_pre();
    }

    /// Recalcula o pré (chamar quando o modelo ou o CAPTADOR mudam). O CP-80 com o CAPTADOR no
    /// meio é a gravação pura; o CP-70 ganha o médio nasal e perde um pouco de presença.
    pub fn update_pre(&mut self) {
        let sr = self.sr;
        let p = (self.pickup - 0.5) * 2.0; // -1..1
        let (nasal_db, pres_db) = match self.model {
            CpModel::Cp70 => (3.5, -1.5),
            CpModel::Cp80 | CpModel::Rhodes | CpModel::Suitcase | CpModel::Wurli | CpModel::Pianet | CpModel::Cauda => (0.0, 0.0),
            CpModel::Rmi | CpModel::Cp30 | CpModel::Ep30 => (0.0, 0.0),
            // armário: a caixa fechada realça o médio e o tampo menor tem menos grave
            CpModel::Armario => (2.5, -1.0),
        };
        self.pre = [
            Biquad::peak(sr, 1100.0, nasal_db + 1.5 * p, 0.9),
            Biquad::peak(sr, 3000.0, pres_db + 4.0 * p, 1.0),
            Biquad::shelf(sr, 140.0, -3.0 * p, false),
        ];
        if self.model == CpModel::Armario {
            self.pre[0] = Biquad::peak(sr, 800.0, nasal_db + 1.5 * p, 0.8);
            self.pre[2] = Biquad::shelf(sr, 140.0, -2.0 - 3.0 * p, false);
        }
        self.pre_on = nasal_db != 0.0 || pres_db != 0.0 || p.abs() > 1e-3;
        if self.model == CpModel::Suitcase {
            // pré Peterson: grave e topo realçados
            self.pre[2] = Biquad::shelf(sr, 180.0, 3.0 - 3.0 * p, false);
            self.pre[1] = Biquad::shelf(sr, 2500.0, 6.0 + 4.0 * p, true);
            self.pre_on = true;
        }
    }

    /// Graves (200 Hz) e agudos (3 kHz) em dB.
    pub fn set_eq(&mut self, bass: f32, treble: f32) {
        self.eq = [Biquad::shelf(self.sr, 200.0, bass, false), Biquad::shelf(self.sr, 3000.0, treble, true)];
        self.eq_on = bass.abs() > 0.05 || treble.abs() > 0.05;
    }

    /// Semente do ruído de uma nota nova: anda uma vez por nota, na ordem das notas.
    fn seed(&mut self) -> u32 {
        noise(&mut self.rng);
        self.rng
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    /// REALISMO: primeiro a força, depois a gravação mais perto da tecla dentro dessa força. As
    /// forças foram gravadas em teclas diferentes: escolher a tecla antes (`pick`) fazia teclas
    /// tocadas forte saírem com a gravação fraca.
    fn pick_forca(banco: usize, key: u8, vel: f32) -> (usize, f32) {
        let b = bank(banco);
        let camada = cortes(banco).iter().filter(|c| vel > **c).count() as i32;
        let dist = |e: &Entry| (i32::from(e.key) - i32::from(key)).abs();
        // sem gravação dessa força por perto, vale a força vizinha
        let i = (0..b.entries.len())
            .min_by_key(|&i| {
                let e = &b.entries[i];
                let dl = (i32::from(e.layer) - camada).abs();
                (dl * 7 + dist(e), std::cmp::Reverse(e.key))
            })
            .unwrap_or(0);
        (i, vel - layer_vel(banco)[b.entries[i].layer as usize])
    }

    /// A gravação mais próxima da tecla e da força: (entrada, distância da camada em velocity).
    fn pick(banco: usize, key: u8, vel: f32) -> (usize, f32) {
        let b = bank(banco);
        // empate: a de cima (como o mapa do SFZ original)
        let src = *b.keys.iter().min_by_key(|&&s| ((i32::from(s) - i32::from(key)).abs(), std::cmp::Reverse(s))).unwrap_or(&60);
        let mut best = (0usize, f32::MAX, 0f32);
        for (i, e) in b.entries.iter().enumerate().filter(|(_, e)| e.key == src) {
            let d = vel - layer_vel(banco)[e.layer as usize];
            if d.abs() < best.1 {
                best = (i, d.abs(), d);
            }
        }
        (best.0, best.2)
    }

    fn set_res(a1: &mut f32, a2: &mut f32, f: f32, t60: f32, sr: f32) {
        let w = TAU * f / sr;
        let r = (-6.907_755 / (t60.max(0.002) * sr)).exp();
        *a1 = 2.0 * r * w.cos();
        *a2 = -r * r;
    }

    /// Amostras até a amplitude `a` cair abaixo de 1e-6 com o raio r = √(−a2).
    fn life_of(a: f32, a2: f32) -> u32 {
        let lr = -(-a2).sqrt().ln();
        if a <= 1e-6 || lr <= 0.0 {
            return 0;
        }
        ((a / 1e-6).ln() / lr).ceil().min(u32::MAX as f32) as u32
    }

    /// Troca o raio do componente j mantendo a amplitude e a fase atuais, e refaz a vida dele.
    fn set_radius(v: &mut Voice, j: usize, a1: f32, a2: f32) {
        // y[n-2] = A·r^-1·cos(θ - w): só muda o raio
        let r_old = (-v.a2[j]).sqrt().max(1e-9);
        let r_new = (-a2).sqrt();
        v.y2[j] *= r_old / r_new;
        // o que faltava cair no raio velho, agora no novo: r_old^vida = r_new^vida_nova
        let (lo, ln) = (-r_old.ln(), -r_new.ln());
        if ln > 0.0 {
            v.life[j] = (v.life[j] as f32 * lo / ln).ceil().min(u32::MAX as f32) as u32;
        }
        v.a1[j] = a1;
        v.a2[j] = a2;
    }

    /// Para depressa a voz (nova batida na mesma tecla ou falta de vozes).
    fn choke(&mut self, i: usize, t: f32) {
        let sr = self.sr;
        let v = &mut self.voices[i];
        for j in 0..v.nc {
            if v.life[j] > 0 && v.t60[j] > t {
                v.t60[j] = t;
                let (mut a1, mut a2) = (0.0, 0.0);
                Self::set_res(&mut a1, &mut a2, v.freq[j], t, sr);
                Self::set_radius(v, j, a1, a2);
            }
        }
        v.held = false;
        v.sustained = false;
        v.key = 255;
        v.res_gain = 0.0;
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(key);
        }
        let sr = self.sr;
        let k = key.clamp(21, 108);
        let kf = f32::from(k);
        let vel = f32::from(velocity.clamp(1, 127));
        let var = 2.0 * self.variation;
        let cp70 = self.model == CpModel::Cp70;
        let ac = self.model.acustico();
        let arm = self.model == CpModel::Armario;
        // una corda: no de cauda o martelo pega uma corda a menos (mais macio e escuro, menos
        // batimento); no armário os martelos chegam perto das cordas (meia batida)
        let uc = ac && self.una_corda;
        // batida nova na mesma tecla: a anterior some depressa (o martelo para as cordas)
        // tecla tocada de novo com o abafador preso pelo sostenuto: continua presa
        let preso = self.sostenuto && self.voices.iter().any(|v| v.active && v.key == k && v.sost);
        for i in 0..self.voices.len() {
            if self.voices[i].active && self.voices[i].key == k {
                self.choke(i, 0.08);
            }
        }
        let idx = match self.voices.iter().position(|v| !v.active) {
            Some(i) => i,
            None => {
                // sem voz livre: a mais antiga que não está presa pela tecla, senão a mais antiga
                let i = self
                    .voices
                    .iter()
                    .enumerate()
                    .min_by_key(|(_, v)| (v.held, v.age))
                    .map(|(i, _)| i)
                    .unwrap_or(0);
                self.voices[i].active = false;
                i
            }
        };
        let el = self.model.eletronico();
        let banco = self.model.banco() + if el { usize::from(self.voz_elet).min(ELET_VOZES - 1) } else { 0 };
        // o RMI não sente a força: toda tecla sai como uma batida média
        let vel = if self.model == CpModel::Rmi { 100.0 } else { vel };
        let (ei, dvel) = if self.realismo > 0.0 { Self::pick_forca(banco, k, vel) } else { Self::pick(banco, k, vel) };
        let b = bank(banco);
        let e = &b.entries[ei];
        let f_target = 440.0 * 2f32.powf((kf - 69.0) / 12.0) * (1.0 + 0.0005 * var * key_rand(k, 1));
        let f_target = if ac { f_target * 2f32.powf(esticada(kf, arm) / 1200.0) } else { f_target };
        // Acústicos 3: temperamento, afinação da tecla e idade
        let ct = if ac { self.cents_tecla(k) } else { 0.0 };
        let f_target = if ct != 0.0 { f_target * 2f32.powf(ct.clamp(-CORDA_CENTS, CORDA_CENTS) / 1200.0) } else { f_target };
        // força: volume contínuo; entre as camadas o brilho também anda (o feltro endurece)
        let level = if banco == 0 {
            (vel / 127.0).powf(2.0) * e.gain * ganho_cp(ei, vel, dvel / 30.0 * 0.15) * TRIM
        } else if el {
            (vel / 127.0).powf(1.5) * e.gain * TRIM_ELET[(banco - BANCO_ELET) / ELET_VOZES]
        } else {
            (vel / 127.0).powf(1.7) * e.gain * TRIM_EP * match banco {
                3 => TRIM_PIANET,
                4 => TRIM_ACUSTICO,
                _ => 1.0,
            }
        };
        let tilt = (dvel / 30.0) * 0.15 + (self.hardness - 0.5) * 1.4;
        // CP-30: a força abre o filtro (o VCF segue o toque); EP-30 um pouco
        let tilt = match self.model {
            CpModel::Cp30 => tilt + dvel / 127.0 * 0.8,
            CpModel::Ep30 => tilt + dvel / 127.0 * 0.25,
            _ => tilt,
        };
        // Acústicos 3: volume e dureza de cada tecla; o piano velho tem martelos duros e desiguais
        let (level, tilt) = if ac {
            let kd = usize::from(k - 21);
            let mut db = self.nota_db[kd];
            let mut dt = 0.5 * self.nota_dureza[kd];
            if self.idade > 0.0 {
                db += self.idade * IDADE_DB * key_rand(k, 12);
                dt += self.idade * (0.3 + 0.25 * key_rand(k, 13));
            }
            (if db != 0.0 { level * 10f32.powf(db / 20.0) } else { level }, if dt != 0.0 { tilt + dt } else { tilt })
        } else {
            (level, tilt)
        };
        let (level, tilt) = if uc { if arm { (level * 0.8, tilt - 0.12) } else { (level * 0.7, tilt - 0.25) } } else { (level, tilt) };
        // armário: tampo menor, a cauda acaba antes
        let sus = 2.5f32.powf((self.sustain - 0.5) * 2.0) * if cp70 { 0.8 } else if arm { 0.7 } else { 1.0 };
        // piano velho: tampo cansado, a nota acaba antes
        let sus = if ac && self.idade > 0.0 { sus * (1.0 - 0.3 * self.idade) } else { sus };
        let (level, tilt) = if self.realismo > 0.0 && banco == 0 { (level * (vel / 127.0).powf(-0.4), tilt + 0.1) } else { (level, tilt) };
        let beat = 2.0 * self.beat * if arm { 1.35 } else { 1.0 } * if uc && !arm { 0.7 } else { 1.0 };
        // piano velho: as cordas da mesma nota saem do uníssono
        let beat = if ac && self.idade > 0.0 { beat * (1.0 + 2.0 * self.idade) } else { beat };
        // CP-70: cordas mais curtas, mais duras
        let b70 = if cp70 { e.b * 0.8 } else { 0.0 };
        // armário: cordas bem mais curtas no grave (bordões), um pouco no agudo
        let b_arm = if arm { e.b * (1.5 - 1.1 * (kf - 21.0) / 87.0) } else { 0.0 };
        let nyq = sr * 0.45;
        self.clock += 1;
        let seed = self.seed();
        let real = self.realismo;
        // o martelo nunca bate duas vezes igual: dureza e volume de cada batida, e o ponto da corda
        let mut dado = seed;
        let tilt = tilt + if real > 0.0 { 0.09 * real * noise(&mut dado) } else { 0.0 };
        let level = if real > 0.0 { level * 10f32.powf(0.6 * real * noise(&mut dado) / 20.0) * 10f32.powf(0.9 * real * key_rand(k, 5) / 20.0) } else { level };
        self.keys_held[k as usize] = true;
        let v = &mut self.voices[idx];
        *v = Voice::default();
        v.rng = seed;
        v.active = true;
        v.key = k;
        v.held = true;
        v.sost = preso;
        v.age = self.clock;
        if ac {
            // o grave à esquerda de quem toca, como os microfones em cima das cordas
            v.pan = ((kf - 64.5) / 43.5) * if arm { 0.25 } else { 0.5 };
        }
        let mut nc = 0;
        for c in e.comps.iter() {
            let mut ratio = c.center + (c.ratio - c.center) * beat;
            if cp70 {
                ratio *= ((1.0 + (e.b + b70) * c.n * c.n) / (1.0 + e.b * c.n * c.n)).sqrt();
            }
            if arm {
                ratio *= ((1.0 + (e.b + b_arm) * c.n * c.n) / (1.0 + e.b * c.n * c.n)).sqrt();
            }
            let f = ratio * f_target;
            if f >= nyq {
                continue;
            }
            let mut a = c.amp * level * c.n.powf(tilt);
            if real > 0.0 && c.n > 1.5 {
                a *= 10f32.powf(1.2 * real * noise(&mut dado) / 20.0);
            }
            if cp70 && f < 160.0 {
                // menos fundamental no grave (bordões curtos)
                a *= (f / 160.0).powf(0.8);
            }
            if arm && f < 110.0 {
                a *= (f / 110.0).powf(0.6);
            }
            let t60 = if c.t60 > 0.25 { (c.t60 * sus * if real > 0.0 && banco == 0 { c.n.powf(0.3) } else { 1.0 }).min(40.0) } else { c.t60 };
            let (mut a1, mut a2) = (0.0, 0.0);
            Self::set_res(&mut a1, &mut a2, f, t60, sr);
            // estado inicial de A·r^n·cos(w·n + fase): os valores em n = -1 e n = -2
            let w = TAU * f / sr;
            let r = (-a2).sqrt();
            v.a1[nc] = a1;
            v.a2[nc] = a2;
            v.y1[nc] = a * (c.phase - w).cos() / r;
            v.y2[nc] = a * (c.phase - 2.0 * w).cos() / (r * r);
            v.life[nc] = Self::life_of(a.abs().max(1e-9), a2);
            v.freq[nc] = f;
            v.t60[nc] = t60;
            v.t60n[nc] = t60;
            nc += 1;
        }
        v.nc = nc;
        // ataque gravado, transposto junto com a nota
        v.banco = banco;
        v.res_entry = ei;
        v.res_pos = 0.0;
        v.res_step = f_target / (440.0 * 2f32.powf((f32::from(e.key) - 69.0) / 12.0)) * DATA_SR / sr;
        v.res_gain = level * 2.0 * self.bell * 2f32.powf(tilt * 0.6);
    }

    fn damp(&mut self, i: usize) {
        let sr = self.sr;
        let key = self.voices[i].key;
        if key == 255 {
            return;
        }
        let kf = f32::from(key);
        let t = (kf - 21.0) / 87.0;
        self.voices[i].held = false;
        self.voices[i].sustained = false;
        // o Rhodes abafa todas as teclas; o CP-70/80 tem cordas e, como o piano de cauda, não tem
        // abafador do Fá 6 para cima; a Wurlitzer, só nas cinco de cima (Sol# 6 a Dó 7)
        let el = self.voices[i].banco >= BANCO_ELET;
        let livre_de = match self.voices[i].banco {
            0 => CP_LIVRE_DE,
            2 => crate::ep::WURLI_LIVRE_DE,
            4 => ACUSTICO_LIVRE_DE,
            _ => 255,
        };
        if key >= livre_de {
            return;
        }
        // a almofada do Pianet volta direto na palheta: cala mais depressa que um feltro
        // o feltro do armário encosta de lado, por cima das cordas: abafa mais devagar
        let td = (0.30 - 0.20 * t) * 3f32.powf((self.damper - 0.5) * 2.0) * match self.voices[i].banco {
            3 => 0.45,
            4 if self.model == CpModel::Armario => 1.4,
            // eletrônico: o envelope solta depressa e sem barulho de feltro
            b if b >= BANCO_ELET => 0.5,
            _ => 1.0,
        };
        let nl = 2.0 * self.noise_level;
        let v = &mut self.voices[i];
        for j in 0..v.nc {
            if v.life[j] > 0 && v.t60[j] > td {
                let (mut a1, mut a2) = (0.0, 0.0);
                Self::set_res(&mut a1, &mut a2, v.freq[j], td, sr);
                Self::set_radius(v, j, a1, a2);
                v.t60[j] = td;
            }
        }
        // feltro encostando
        if el {
            return;
        }
        let soma: f32 = if self.realismo > 0.0 { v.y1[..v.nc].iter().map(|y| y.abs()).sum() } else { 0.0 };
        v.noise = v.noise.max(0.0015 * nl * TRIM * 8.0) + 0.02 * self.realismo * nl * soma.min(0.2);
        v.noise_mul = (-1.0 / (0.01 * sr)).exp();
    }

    pub fn note_off(&mut self, key: u8) {
        let k = key.clamp(21, 108);
        self.keys_held[k as usize] = false;
        let ac = self.model.acustico();
        let (tecla, arm, sr) = (self.ruido_tecla, self.model == CpModel::Armario, self.sr);
        for i in 0..self.voices.len() {
            let v = &mut self.voices[i];
            if v.active && v.key == k && v.held {
                if ac && tecla > 0.0 {
                    // a tecla volta: baque da madeira no feltro e o estalo da mecânica (no
                    // armário a mecânica é mais leve e mais perto)
                    v.tk = 0.006 * tecla;
                    v.tk_mul = (-1.0 / (0.025 * sr)).exp();
                    v.tk_ph = 0.0;
                    v.tk_inc = if arm { 95.0 } else { 70.0 } / sr;
                    v.tk_c = 0.003 * tecla * if arm { 1.3 } else { 1.0 };
                    v.tk_cmul = (-1.0 / (0.003 * sr)).exp();
                    v.tk_rng = v.rng ^ 0x5EED_7EC1;
                }
                if self.pedal || v.sost {
                    v.held = false;
                    v.sustained = true;
                    if ac && self.meio_pedal && self.pedal && !v.sost {
                        self.meio(i);
                    }
                } else {
                    self.damp(i);
                }
            }
        }
    }

    /// Meio pedal: os abafadores encostam de leve nas notas que o pedal segura (quanto mais
    /// fundo, mais elas duram); com o pedal no fundo elas voltam ao decaimento natural.
    fn meio(&mut self, i: usize) {
        let key = self.voices[i].key;
        if key == 255 || key >= ACUSTICO_LIVRE_DE {
            return;
        }
        let sr = self.sr;
        let h = self.pedal_level;
        let t = (f32::from(key) - 21.0) / 87.0;
        let td = (0.30 - 0.20 * t) * 3f32.powf((self.damper - 0.5) * 2.0) * if self.model == CpModel::Armario { 1.4 } else { 1.0 };
        let alvo_h = td * (1.0 + 25.0 * h * h * h);
        let v = &mut self.voices[i];
        for j in 0..v.nc {
            if v.life[j] == 0 {
                continue;
            }
            let alvo = if h >= 0.97 { v.t60n[j] } else { v.t60n[j].min(alvo_h) };
            if (v.t60[j] - alvo).abs() > 1e-4 * alvo {
                let (mut a1, mut a2) = (0.0, 0.0);
                Self::set_res(&mut a1, &mut a2, v.freq[j], alvo, sr);
                Self::set_radius(v, j, a1, a2);
                v.t60[j] = alvo;
            }
        }
    }

    /// Para as cordas soltas, o tampo e o barulho do pedal (troca de piano).
    fn cala_acustico(&mut self) {
        for c in self.cordas.iter_mut().filter(|c| !c.parada) {
            c.buf.fill(0.0);
            c.gin = 0.0;
            c.lp = 0.0;
            c.level = 0.0;
            c.parada = true;
        }
        if self.tabua_quieta < TAMPO_FIM {
            for l in self.tabua.iter_mut() {
                l.fill(0.0);
            }
            self.tabua_lp = [0.0; 4];
            self.tabua_quieta = u32::MAX;
        }
        // sempre: as linhas da cauda e do armário têm tamanhos diferentes
        self.tabua_w = [0; 4];
        self.dup_lp = 0.0;
        self.tampa_lp = [0.0; 2];
        self.ent_buf.fill(0.0);
        self.ruido = crate::piano::PedalNoise::default();
    }

    /// Desvio (cents) da tecla na cauda e no armário: temperamento, nota por nota e idade.
    fn cents_tecla(&self, k: u8) -> f32 {
        let k = k.clamp(21, 108);
        let mut c = self.desvio[usize::from(k % 12)] + self.nota_cents[usize::from(k - 21)];
        if self.idade > 0.0 {
            c += self.idade * IDADE_CENTS * key_rand(k, 11);
        }
        c
    }

    /// Afina as cordas soltas de novo (temperamento, tom ou idade mudou).
    pub fn afina_cordas(&mut self) {
        for i in 0..self.cordas.len() {
            self.afina_corda(i);
        }
    }

    /// Afina a corda solta `i` (0 = Lá 0) de novo.
    pub fn afina_corda(&mut self, i: usize) {
        let k = 21 + i.min(87) as u8;
        let cents = self.cents_tecla(k);
        let sr = self.sr;
        if let Some(c) = self.cordas.get_mut(i) {
            corda_afina(c, k, sr, cents);
        }
    }

    /// Ainda soam cordas soltas, tampo ou barulho do pedal (mesmo sem nenhuma nota)?
    fn acustico_vivo(&self) -> bool {
        self.tabua_quieta < TAMPO_FIM || self.ruido.active() || self.cordas.iter().any(|c| !c.parada) || self.ent_buf.iter().any(|x| *x != 0.0)
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        match number {
            64 if self.model.acustico() && self.meio_pedal => {
                // pedal contínuo, como no piano de amostras: abaixo de ~20 solto, entre 20 e 100
                // meio pedal; pedais de liga/desliga mandam só 0 ou 127
                let h = ((f32::from(value) - 20.0) / 80.0).clamp(0.0, 1.0);
                let down = value > 20;
                if down != self.pedal {
                    self.ruido.trigger(down, self.ruido_pedal, self.sr);
                }
                if self.pedal && !down {
                    for i in 0..self.voices.len() {
                        if self.voices[i].active && self.voices[i].sustained && !self.voices[i].sost {
                            self.damp(i);
                        }
                    }
                }
                self.pedal = down;
                self.pedal_level = h;
                if down {
                    for i in 0..self.voices.len() {
                        if self.voices[i].active && self.voices[i].sustained && !self.voices[i].sost {
                            self.meio(i);
                        }
                    }
                }
            }
            64 => {
                let down = value >= 64;
                if self.model.acustico() && down != self.pedal {
                    self.ruido.trigger(down, self.ruido_pedal, self.sr);
                }
                self.pedal_level = if down { 1.0 } else { 0.0 };
                if self.pedal && !down {
                    for i in 0..self.voices.len() {
                        if self.voices[i].active && self.voices[i].sustained && !self.voices[i].sost {
                            self.damp(i);
                        }
                    }
                }
                self.pedal = down;
            }
            // sostenuto: prende só as teclas que estavam abaixadas (ou já presas) na hora
            66 if self.model.acustico() => {
                let down = value >= 64;
                if down && !self.sostenuto {
                    for v in self.voices.iter_mut().filter(|v| v.active && (v.held || v.sustained) && v.key != 255) {
                        v.sost = true;
                    }
                } else if !down && self.sostenuto {
                    for i in 0..self.voices.len() {
                        let v = &mut self.voices[i];
                        if v.sost {
                            v.sost = false;
                            if v.active && v.sustained && !self.pedal {
                                self.damp(i);
                            }
                        }
                    }
                }
                self.sostenuto = down;
            }
            67 if self.model.acustico() => self.una_corda = value >= 64,
            120 | 123 => {
                for i in 0..self.voices.len() {
                    if self.voices[i].active {
                        self.damp(i);
                    }
                }
            }
            _ => {}
        }
    }

    /// Soma o piano em `left`/`right` (mono, como a saída do CP).
    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if !self.voices.iter().any(|v| v.active) && self.dc[1].abs() < 1e-9 && !self.acustico_vivo() {
            return;
        }
        if self.model.acustico() {
            return self.render_add_estereo(left, right);
        }
        let mut done = 0;
        while done < n {
            let m = (n - done).min(256);
            let mut bus = [0f32; 256];
            for v in self.voices.iter_mut().filter(|v| v.active) {
                let mut alive = false;
                for j in 0..v.nc {
                    if v.life[j] == 0 {
                        continue;
                    }
                    alive = true;
                    let (a1, a2) = (v.a1[j], v.a2[j]);
                    let (mut y1, mut y2) = (v.y1[j], v.y2[j]);
                    let k = m.min(v.life[j] as usize);
                    v.life[j] -= k as u32;
                    for o in bus[..k].iter_mut() {
                        let y = a1 * y1 + a2 * y2;
                        y2 = y1;
                        y1 = y;
                        *o += y;
                    }
                    v.y1[j] = y1;
                    v.y2[j] = y2;
                }
                if v.res_gain > 0.0 {
                    let res = &bank(v.banco).entries[v.res_entry].res;
                    let last = res.len() as f32 - 1.0;
                    for o in bus[..m].iter_mut() {
                        if v.res_pos >= last {
                            v.res_gain = 0.0;
                            break;
                        }
                        let i0 = v.res_pos as usize;
                        let fr = v.res_pos - i0 as f32;
                        *o += (res[i0] + (res[i0 + 1] - res[i0]) * fr) * v.res_gain;
                        v.res_pos += v.res_step;
                    }
                    alive = true;
                }
                if v.noise > 1e-7 {
                    alive = true;
                    // amostra a amostra: o ruído acaba na mesma amostra com qualquer bloco
                    for o in bus[..m].iter_mut() {
                        if v.noise <= 1e-7 {
                            break;
                        }
                        *o += noise(&mut v.rng) * v.noise;
                        v.noise *= v.noise_mul;
                    }
                }
                if !alive {
                    v.active = false;
                }
            }
            // pré do piezo (cor do CP-70 / CAPTADOR), rosnado (saturação leve) e EQ
            let base = if self.model == CpModel::Suitcase { 0.15 } else { 0.0 };
            let drive_amt = ((self.bark - 0.5) * 2.0).max(0.0) + base;
            let drive = 1.0 + 4.0 * drive_amt;
            let bias = 0.15 * drive_amt;
            let b0 = bias.tanh();
            let k_dc = 1.0 - TAU * 15.0 / self.sr;
            for i in 0..m {
                let mut x = bus[i];
                if self.pre_on {
                    for f in self.pre.iter_mut() {
                        x = f.run(0, x);
                    }
                }
                if drive_amt > 1e-3 {
                    x = ((x * drive + bias).tanh() - b0) / drive * (1.0 + 0.5 * drive_amt);
                }
                let y = x - self.dc[0] + k_dc * self.dc[1];
                self.dc = [x, if y.abs() < 1e-20 { 0.0 } else { y }];
                let mut o = y;
                if self.eq_on {
                    for f in self.eq.iter_mut() {
                        o = f.run(0, o);
                    }
                }
                left[done + i] += o;
                right[done + i] += o;
            }
            done += m;
        }
    }

    /// Uma voz somada em `bus` (mono): cordas, ataque gravado e ruído do abafador. Devolve se
    /// ainda soa.
    fn voz(v: &mut Voice, bus: &mut [f32]) -> bool {
        let m = bus.len();
        let mut alive = false;
        for j in 0..v.nc {
            if v.life[j] == 0 {
                continue;
            }
            alive = true;
            let (a1, a2) = (v.a1[j], v.a2[j]);
            let (mut y1, mut y2) = (v.y1[j], v.y2[j]);
            let k = m.min(v.life[j] as usize);
            v.life[j] -= k as u32;
            for o in bus[..k].iter_mut() {
                let y = a1 * y1 + a2 * y2;
                y2 = y1;
                y1 = y;
                *o += y;
            }
            v.y1[j] = y1;
            v.y2[j] = y2;
        }
        if v.res_gain > 0.0 {
            let res = &bank(v.banco).entries[v.res_entry].res;
            let last = res.len() as f32 - 1.0;
            for o in bus[..m].iter_mut() {
                if v.res_pos >= last {
                    v.res_gain = 0.0;
                    break;
                }
                let i0 = v.res_pos as usize;
                let fr = v.res_pos - i0 as f32;
                *o += (res[i0] + (res[i0 + 1] - res[i0]) * fr) * v.res_gain;
                v.res_pos += v.res_step;
            }
            alive = true;
        }
        if v.noise > 1e-7 {
            alive = true;
            for o in bus[..m].iter_mut() {
                if v.noise <= 1e-7 {
                    break;
                }
                *o += noise(&mut v.rng) * v.noise;
                v.noise *= v.noise_mul;
            }
        }
        if v.tk > 1e-7 || v.tk_c > 1e-7 {
            alive = true;
            for o in bus[..m].iter_mut() {
                if v.tk <= 1e-7 && v.tk_c <= 1e-7 {
                    break;
                }
                *o += (v.tk_ph * TAU).sin() * v.tk + noise(&mut v.tk_rng) * v.tk_c;
                v.tk_ph += v.tk_inc;
                v.tk *= v.tk_mul;
                v.tk_c *= v.tk_cmul;
            }
        }
        alive
    }

    /// Acústicos 2, por cima das notas (`mono` é a soma delas antes do estéreo): barulho do
    /// pedal, cordas soltas vibrando junto (com o duplex) e o tampo.
    fn acustico2(&mut self, mono: &mut [f32], bl: &mut [f32], br: &mut [f32]) {
        let n = mono.len();
        if self.ruido.active() {
            // para na amostra em que acaba: não depende do tamanho do bloco
            for i in 0..n {
                if !self.ruido.active() {
                    break;
                }
                let x = self.ruido.next();
                bl[i] += x;
                br[i] += x * 0.9;
                mono[i] += x;
            }
        }
        if self.simpatia > 0.0 || self.duplex > 0.0 || self.cordas.iter().any(|c| !c.parada) {
            self.ressoa(mono, bl, br);
        }
        self.tampo_soa(mono, bl, br);
    }

    /// Ressonância das cordas soltas e duplex.
    fn ressoa(&mut self, mono: &[f32], bl: &mut [f32], br: &mut [f32]) {
        let n = mono.len();
        let m = usize::from(self.model == CpModel::Armario);
        let mut ent = [0f32; 256];
        let mut dup = [0f32; 256];
        let mut any_in = false;
        let gs = self.simpatia * CORDA_IN;
        let nb = self.ent_buf.len();
        for i in 0..n {
            ent[i] = self.ent_buf[self.ent_w] * gs;
            self.ent_buf[self.ent_w] = mono[i];
            self.ent_w = if self.ent_w + 1 == nb { 0 } else { self.ent_w + 1 };
            any_in |= ent[i] != 0.0;
            // o duplex só recebe o brilho: o pedaço de corda além do cavalete é curto
            dup[i] = mono[i] - self.dup_lp;
            self.dup_lp += (mono[i] - self.dup_lp) * self.dup_a;
            any_in |= mono[i] != 0.0;
        }
        any_in |= self.ent_buf.iter().any(|x| *x != 0.0);
        if self.dup_lp.abs() < 1e-20 {
            self.dup_lp = 0.0;
        }
        let (mut soando, mut presa) = ([false; 128], [false; 128]);
        for v in self.voices.iter().filter(|v| v.active && v.key != 255) {
            if v.held || v.sustained {
                soando[v.key as usize & 127] = true;
            }
            if v.sost && self.sostenuto {
                presa[v.key as usize & 127] = true;
            }
        }
        let pedal = self.pedal;
        let lvl = if self.meio_pedal { self.pedal_level } else { 1.0 };
        let dupg = self.duplex * DUPLEX_IN * if m == 1 { 0.5 } else { 1.0 };
        for (j, s) in self.cordas.iter_mut().enumerate() {
            let key = 21 + j;
            let livre = key >= usize::from(ACUSTICO_LIVRE_DE);
            let solta = self.keys_held[key] || presa[key] || livre;
            let open = pedal || solta;
            let lift = if solta { 1.0 } else { lvl.max(0.05) };
            let target = if !open || gs == 0.0 {
                0.0
            } else if soando[key] {
                // a corda da própria nota já está nas medidas: somar de novo só a cancelaria
                0.0
            } else {
                lift
            };
            let dg = if livre { dupg } else { 0.0 };
            if (s.gin == 0.0 && target == 0.0 && dg == 0.0 || !any_in && s.gin == target) && s.level < CORDA_PARADA {
                // corda parada: zera o resto para ela voltar sempre do mesmo estado
                if !s.parada {
                    s.buf.fill(0.0);
                    s.lp = 0.0;
                    s.parada = true;
                }
                continue;
            }
            s.parada = false;
            let g = if open { s.g_open[m] } else { s.g_closed[m] };
            let len = s.buf.len();
            let di = s.len[m] as usize;
            let fr = s.len[m] - di as f32;
            let (gl, gr) = (1.0 - s.pan[m], 1.0 + s.pan[m]);
            let mut peak = 0f32;
            for i in 0..n {
                s.gin += (target - s.gin).clamp(-CORDA_PASSO, CORDA_PASSO);
                let ib = if s.w >= di { s.w - di } else { s.w + len - di };
                let ia = if ib == 0 { len - 1 } else { ib - 1 };
                let rd = s.buf[ia] * fr + s.buf[ib] * (1.0 - fr);
                s.lp = rd + (s.lp - rd) * CORDA_LP;
                let y = s.lp;
                let v = s.gin * ent[i] + dg * dup[i] + g * y;
                s.buf[s.w] = if v.abs() < 1e-20 { 0.0 } else { v };
                s.w = if s.w + 1 == len { 0 } else { s.w + 1 };
                bl[i] += y * gl;
                br[i] += y * gr;
                peak = peak.max(y.abs());
            }
            s.level = peak;
        }
    }

    /// Tampo: quatro linhas curtas realimentadas (a madeira, ~0,2 s), mistura leve.
    fn tampo_soa(&mut self, mono: &[f32], bl: &mut [f32], br: &mut [f32]) {
        if self.tampo <= 0.0 {
            if self.tabua_quieta < TAMPO_FIM {
                for l in self.tabua.iter_mut() {
                    l.fill(0.0);
                }
                self.tabua_lp = [0.0; 4];
                self.tabua_w = [0; 4];
                self.tabua_quieta = u32::MAX;
            }
            return;
        }
        let arm = self.model == CpModel::Armario;
        let base = if arm { 4 } else { 0 };
        let (g, a) = if arm { (0.68, 0.55) } else { (0.72, 0.45) };
        let mix = self.tampo * TAMPO_MIX;
        for i in 0..mono.len() {
            let x = mono[i];
            let mut o = [0f32; 4];
            let mut prox = [0usize; 4];
            for k in 0..4 {
                let line = &self.tabua[base + k];
                prox[k] = if self.tabua_w[k] + 1 == line.len() { 0 } else { self.tabua_w[k] + 1 };
                o[k] = line[prox[k]];
            }
            let h = [o[0] + o[1] + o[2] + o[3], o[0] - o[1] + o[2] - o[3], o[0] + o[1] - o[2] - o[3], o[0] - o[1] - o[2] + o[3]];
            let mut quieto = x == 0.0;
            for k in 0..4 {
                let v = h[k] * 0.5 * g + x * 0.5;
                self.tabua_lp[k] += (v - self.tabua_lp[k]) * a;
                let y = if self.tabua_lp[k].abs() < 1e-20 { 0.0 } else { self.tabua_lp[k] };
                self.tabua_lp[k] = y;
                quieto &= y == 0.0;
                self.tabua[base + k][self.tabua_w[k]] = y;
                self.tabua_w[k] = prox[k];
            }
            bl[i] += (o[0] - o[2]) * mix;
            br[i] += (o[1] - o[3]) * mix;
            self.tabua_quieta = if quieto { self.tabua_quieta.saturating_add(1) } else { 0 };
        }
    }

    /// Piano acústico: cada nota no seu lugar do estéreo (grave à esquerda), com o pré
    /// (CAPTADOR = microfone mais perto ou longe) e o EQ nos dois canais. Sem a saturação do
    /// piezo: um piano acústico não tem pré para saturar.
    fn render_add_estereo(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if !self.voices.iter().any(|v| v.active) && self.dc[1].abs() < 1e-9 && self.dc_r[1].abs() < 1e-9 && !self.acustico_vivo() {
            return;
        }
        let k_dc = 1.0 - TAU * 15.0 / self.sr;
        let ac = self.model.acustico();
        let tampa_k = if ac { TAMPA_CORTE * (1.0 - self.tampa.clamp(0.0, 1.0)) } else { 0.0 };
        let tampa_a = 1.0 - (-TAU * TAMPA_HZ / self.sr).exp();
        let tampa_g = 1.0 - 0.15 * (1.0 - self.tampa.clamp(0.0, 1.0));
        let mic = if ac { self.mic } else { 0 };
        let mut done = 0;
        while done < n {
            let m = (n - done).min(256);
            let (mut bl, mut br) = ([0f32; 256], [0f32; 256]);
            let ac2 = self.simpatia > 0.0 || self.duplex > 0.0 || self.tampo > 0.0 || self.acustico_vivo();
            let mut mono = [0f32; 256];
            for v in self.voices.iter_mut().filter(|v| v.active) {
                let mut vb = [0f32; 256];
                if !Self::voz(v, &mut vb[..m]) {
                    v.active = false;
                }
                let (gl, gr) = (1.0 - v.pan, 1.0 + v.pan);
                for i in 0..m {
                    bl[i] += vb[i] * gl;
                    br[i] += vb[i] * gr;
                }
                if ac2 {
                    for i in 0..m {
                        mono[i] += vb[i];
                    }
                }
            }
            if ac2 {
                self.acustico2(&mut mono[..m], &mut bl[..m], &mut br[..m]);
            }
            for i in 0..m {
                let (mut x, mut z) = (bl[i], br[i]);
                if self.pre_on {
                    for f in self.pre.iter_mut() {
                        x = f.run(0, x);
                        z = f.run(1, z);
                    }
                }
                let y = x - self.dc[0] + k_dc * self.dc[1];
                self.dc = [x, if y.abs() < 1e-20 { 0.0 } else { y }];
                let w = z - self.dc_r[0] + k_dc * self.dc_r[1];
                self.dc_r = [z, if w.abs() < 1e-20 { 0.0 } else { w }];
                let (mut ol, mut or) = (y, w);
                if self.eq_on {
                    for f in self.eq.iter_mut() {
                        ol = f.run(0, ol);
                        or = f.run(1, or);
                    }
                }
                if tampa_k > 0.0 {
                    // tampa fechando: o agudo fica preso dentro da caixa
                    self.tampa_lp[0] += (ol - self.tampa_lp[0]) * tampa_a;
                    self.tampa_lp[1] += (or - self.tampa_lp[1]) * tampa_a;
                    ol = (ol - tampa_k * (ol - self.tampa_lp[0])) * tampa_g;
                    or = (or - tampa_k * (or - self.tampa_lp[1])) * tampa_g;
                }
                match mic {
                    // da plateia: o grave fica à direita, e o estéreo mais estreito
                    1 => {
                        let (m, s) = (0.5 * (ol + or), 0.5 * (or - ol) * 0.7);
                        ol = m + s;
                        or = m - s;
                    }
                    // perto das cordas: mais aberto
                    2 => {
                        let (m, s) = (0.5 * (ol + or), 0.5 * (ol - or) * 1.35);
                        ol = m + s;
                        or = m - s;
                    }
                    _ => {}
                }
                left[done + i] += ol;
                right[done + i] += or;
            }
            done += m;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn render(c: &mut KvCp, n: usize) -> Vec<f32> {
        let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
        for s in (0..n).step_by(256) {
            let e = (s + 256).min(n);
            c.render_add(&mut l[s..e], &mut r[s..e]);
        }
        l
    }
    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }
    fn mag(x: &[f32], f: f32) -> f32 {
        let (mut a, mut b) = (0f32, 0f32);
        for (i, v) in x.iter().enumerate() {
            let p = TAU * f * i as f32 / SR;
            a += v * p.sin();
            b += v * p.cos();
        }
        (a * a + b * b).sqrt() / x.len() as f32
    }

    #[test]
    fn cp_sobe_com_a_forca_sem_degrau() {
        for cp70 in [false, true] {
            for key in (28..=103u8).step_by(5).chain([84, 85, 102]) {
                let v: Vec<f32> = (24..=126u8).step_by(6).map(|f| {
                    let mut c = KvCp::new(SR);
                    c.set_model(if cp70 { CpModel::Cp70 } else { CpModel::Cp80 });
                    c.note_on(key, f);
                    20.0 * rms(&render(&mut c, 14_400)).max(1e-9).log10()
                }).collect();
                for (i, w) in v.windows(2).enumerate() {
                    let d = w[1] - w[0];
                    let f = 24 + 6 * i;
                    // 6 pontos de força na curva valem de 0,8 a 3,9 dB; o resto é o timbre da camada
                    // (no topo a nota é quase só o ataque: folga maior)
                    let faixa = if key < 84 { -1.0..6.0 } else { -4.0..7.5 };
                    assert!(faixa.contains(&d), "cp70 {cp70} tecla {key}, da força {f} para {}: {d:.1} dB", f + 6);
                }
            }
        }
    }

    #[test]
    fn com_realismo_a_forca_escolhe_a_gravacao() {
        // no Wurlitzer nenhuma tecla do meio pode soar mais abafada tocada forte do que fraca
        for banco in [1usize, 2] {
            for key in 36..84u8 {
                let camada = |v: f32| bank(banco).entries[KvCp::pick_forca(banco, key, v).0].layer;
                assert!(camada(30.0) <= 1 && camada(120.0) >= 3, "banco {banco} tecla {key}: {} {}", camada(30.0), camada(120.0));
            }
        }
    }

    #[test]
    fn data_loads() {
        let b = bank(0);
        assert!(b.entries.len() >= 80, "{}", b.entries.len());
        assert!(b.keys.len() >= 20);
        assert!(b.entries.iter().all(|e| !e.comps.is_empty() && !e.res.is_empty()));
    }

    #[test]
    fn in_tune_across_keyboard() {
        for m in [CpModel::Cp70, CpModel::Cp80] {
            for key in [36u8, 48, 60, 72, 84, 96] {
                let mut c = KvCp::new(SR);
                c.set_model(m);
                c.note_on(key, 90);
                let x = render(&mut c, 48_000);
                let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
                let seg = &x[4800..];
                let q = 2f32.powf(0.5 / 12.0);
                let at: f32 = (1..4).map(|h| mag(seg, h as f32 * f0)).sum();
                let off: f32 = (1..4).map(|h| mag(seg, h as f32 * f0 * q) + mag(seg, h as f32 * f0 / q)).sum::<f32>() * 0.5;
                assert!(at > off * 3.0, "{m:?} {key}: {at} {off}");
                assert!(x.iter().all(|v| v.is_finite()));
            }
        }
    }

    #[test]
    fn loud_is_brighter_and_louder() {
        let probe = |vel: u8| {
            let mut c = KvCp::new(SR);
            c.note_on(57, vel);
            let x = render(&mut c, 24_000);
            let seg = &x[480..12_000];
            let f0 = 220.0;
            let hi: f32 = (4..10).map(|h| mag(seg, f0 * h as f32)).sum();
            (hi / mag(seg, f0).max(1e-9), rms(seg))
        };
        let (bs, ls) = probe(30);
        let (bl, ll) = probe(120);
        assert!(bl > bs * 1.3, "{bs} {bl}");
        assert!(ll > ls * 3.0, "{ls} {ll}");
        assert!(ll < 0.5, "{ll}");
    }

    #[test]
    fn damps_on_release_and_pedal_holds() {
        let mut c = KvCp::new(SR);
        c.note_on(60, 100);
        render(&mut c, 9600);
        let held = rms(&render(&mut c, 4800));
        c.note_off(60);
        render(&mut c, 24_000);
        let after = rms(&render(&mut c, 4800));
        assert!(held > 1e-3 && after < held * 0.02, "{held} {after}");
        render(&mut c, 96_000);
        assert_eq!(c.active_voices(), 0);
        let mut c = KvCp::new(SR);
        c.controller(64, 127);
        c.note_on(60, 100);
        render(&mut c, 9600);
        c.note_off(60);
        let a = rms(&render(&mut c, 4800));
        render(&mut c, 14_400);
        let b = rms(&render(&mut c, 4800));
        // a nota segue soando (só o decaimento natural da gravação, sem abafador)
        assert!(b > a * 0.1, "{a} {b}");
    }

    #[test]
    fn cp80_has_more_low_end_than_cp70() {
        let low = |m: CpModel| {
            let mut c = KvCp::new(SR);
            c.set_model(m);
            c.note_on(33, 100);
            let x = render(&mut c, 48_000);
            mag(&x[2400..], 55.0)
        };
        assert!(low(CpModel::Cp80) > low(CpModel::Cp70) * 1.2);
    }

    #[test]
    fn chords_stay_finite_and_bounded() {
        for m in [CpModel::Cp70, CpModel::Cp80] {
            let mut c = KvCp::new(SR);
            c.set_model(m);
            c.bark = 1.0;
            c.controller(64, 127);
            for _ in 0..4 {
                c.note_on(64, 127);
                render(&mut c, 2000);
            }
            for k in [21u8, 28, 36, 41, 48, 52, 55, 60, 64, 67, 71, 74, 79, 84, 91, 100, 108] {
                c.note_on(k, 127);
            }
            let x = render(&mut c, 48_000);
            assert!(x.iter().all(|v| v.is_finite()));
            let pk = x.iter().fold(0f32, |a, v| a.max(v.abs()));
            assert!(pk < 3.0 && pk > 0.05, "{m:?} {pk}");
        }
    }

    /// O CP-80 sem ajustes refaz a gravação: o envelope dos primeiros parciais bate com ela.
    #[test]
    fn cp80_follows_the_recording() {
        let b = bank(0);
        let e = b.entries.iter().find(|e| e.key == 60 && e.layer == 2).unwrap();
        let mut c = KvCp::new(SR);
        c.note_on(60, LAYER_VEL_DATA[0][2] as u8);
        let x = render(&mut c, 96_000);
        // a energia do 1º e do 2º parcial cai como nos componentes gravados
        let f0 = 440.0 * 2f32.powf((60.0 - 69.0) / 12.0);
        let ratio = |t: f32| {
            let a = (t * SR) as usize;
            mag(&x[a..a + 9600], f0) / mag(&x[4800..14_400], f0)
        };
        let expect = |t: f32| {
            let s: f32 = e.comps.iter().filter(|c| c.n == 1.0).map(|c| c.amp * 10f32.powf(-3.0 * t / c.t60)).sum();
            let s0: f32 = e.comps.iter().filter(|c| c.n == 1.0).map(|c| c.amp * 10f32.powf(-3.0 * 0.1 / c.t60)).sum();
            s / s0
        };
        let (got, want) = (ratio(1.0), expect(1.1));
        assert!((20.0 * (got / want).log10()).abs() < 6.0, "{got} {want}");
    }
    /// Hohner Pianet T (banco 3): afinado de ponta a ponta, mais brilhante forte, e a almofada
    /// cala toda tecla ao soltar (o Pianet não tem notas livres no agudo).
    #[test]
    fn pianet_afinado_brilha_forte_e_cala_ao_soltar() {
        for key in [29u8, 41, 53, 60, 65, 77, 89] {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Pianet);
            c.note_on(key, 90);
            let x = render(&mut c, 24_000);
            let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
            let seg = &x[2400..];
            let q = 2f32.powf(0.5 / 12.0);
            let at: f32 = (1..4).map(|h| mag(seg, h as f32 * f0)).sum();
            let off: f32 = (1..4).map(|h| mag(seg, h as f32 * f0 * q) + mag(seg, h as f32 * f0 / q)).sum::<f32>() * 0.5;
            assert!(at > off * 3.0, "Pianet {key}: {at} {off}");
            assert!(x.iter().all(|v| v.is_finite()));
            let held = rms(&x[19_200..]);
            c.note_off(key);
            render(&mut c, 9600);
            let after = rms(&render(&mut c, 4800));
            assert!(held > 1e-4 && after < held * 0.03, "Pianet {key}: {held} {after}");
        }
        let probe = |vel: u8| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Pianet);
            c.note_on(57, vel);
            let x = render(&mut c, 24_000);
            let seg = &x[480..12_000];
            let hi: f32 = (3..8).map(|h| mag(seg, 220.0 * h as f32)).sum();
            (hi / mag(seg, 220.0).max(1e-9), rms(seg))
        };
        let ((bs, ls), (bl, ll)) = (probe(30), probe(120));
        assert!(bl > bs * 1.2 && ll > ls * 2.0 && ll < 0.5, "{bs} {bl} {ls} {ll}");
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Pianet);
        for k in [29u8, 36, 41, 48, 53, 60, 65, 72, 77, 84, 89, 96] { c.note_on(k, 127); }
        let x = render(&mut c, 24_000);
        let pk = x.iter().fold(0f32, |a, v| a.max(v.abs()));
        assert!(x.iter().all(|v| v.is_finite()) && pk < 3.0, "{pk}");
    }

    const ELETRONICOS: [CpModel; 3] = [CpModel::Rmi, CpModel::Cp30, CpModel::Ep30];

    #[test]
    fn eletronicos_afinados_calam_ao_soltar_e_sem_estouro() {
        for m in ELETRONICOS {
            for voz in 0..ELET_VOZES as u8 {
                for key in [24u8, 36, 48, 57, 60, 69, 81, 96, 108] {
                    let mut c = KvCp::new(SR);
                    c.set_model(m);
                    c.voz_elet = voz;
                    c.note_on(key, 90);
                    let x = render(&mut c, 12_000);
                    assert!(x.iter().all(|v| v.is_finite()), "{m:?} voz {voz} tecla {key}");
                    let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
                    let seg = &x[1200..];
                    // os harmônicos da nota bem acima do que fica entre eles
                    let at: f32 = (1..7).map(|h| mag(seg, h as f32 * f0)).sum();
                    let off: f32 = (1..7).map(|h| mag(seg, (h as f32 + 0.5) * f0)).sum();
                    if key <= 96 {
                        assert!(at > off * 4.0, "{m:?} voz {voz} tecla {key}: {at} {off}");
                    }
                    let held = rms(&x[9600..]);
                    c.note_off(key);
                    render(&mut c, 4800);
                    let after = rms(&render(&mut c, 4800));
                    assert!(held > 1e-4 && after < held * 0.01, "{m:?} voz {voz} tecla {key}: {held} {after}");
                }
            }
            let mut c = KvCp::new(SR);
            c.set_model(m);
            for k in [24u8, 31, 36, 43, 48, 55, 60, 64, 67, 72, 76, 79, 84, 96] {
                c.note_on(k, 127);
            }
            let x = render(&mut c, 24_000);
            let pk = x.iter().fold(0f32, |a, v| a.max(v.abs()));
            assert!(x.iter().all(|v| v.is_finite()) && pk < 3.0, "{m:?} {pk}");
        }
    }

    #[test]
    fn eletronicos_a_forca_conforme_o_modelo() {
        let probe = |m: CpModel, vel: u8| {
            let mut c = KvCp::new(SR);
            c.set_model(m);
            c.note_on(57, vel);
            let x = render(&mut c, 12_000);
            let seg = &x[480..9600];
            let hi: f32 = (3..9).map(|h| mag(seg, 220.0 * h as f32)).sum();
            (hi / mag(seg, 220.0).max(1e-9), rms(seg))
        };
        // RMI: a força não muda nada
        let (a, b) = (probe(CpModel::Rmi, 30), probe(CpModel::Rmi, 127));
        assert!((a.1 / b.1 - 1.0).abs() < 1e-4 && (a.0 / b.0 - 1.0).abs() < 1e-3, "{a:?} {b:?}");
        // CP-30 e EP-30: mais forte, mais alto; o CP-30 abre o filtro bem mais que o EP-30
        let (cs, cl) = (probe(CpModel::Cp30, 30), probe(CpModel::Cp30, 127));
        let (es, elv) = (probe(CpModel::Ep30, 30), probe(CpModel::Ep30, 127));
        assert!(cl.1 > cs.1 * 3.0 && elv.1 > es.1 * 3.0, "{cs:?} {cl:?} {es:?} {elv:?}");
        assert!(cl.0 / cs.0 > 1.5 && elv.0 / es.0 > 1.05 && cl.0 / cs.0 > elv.0 / es.0, "{cs:?} {cl:?} {es:?} {elv:?}");
    }

    #[test]
    fn eletronicos_vozes_diferentes_e_o_agudo_cai_antes() {
        for m in ELETRONICOS {
            let brilho = |voz: u8, de: usize, ate: usize| {
                let mut c = KvCp::new(SR);
                c.set_model(m);
                c.voz_elet = voz;
                c.note_on(48, 100);
                let x = render(&mut c, ate);
                let seg = &x[de..ate];
                let f0 = 130.81;
                let hi: f32 = (4..16).map(|h| mag(seg, f0 * h as f32)).sum();
                hi / (1..4).map(|h| mag(seg, f0 * h as f32)).sum::<f32>().max(1e-9)
            };
            let b: Vec<f32> = (0..ELET_VOZES as u8).map(|v| brilho(v, 480, 4800)).collect();
            for i in 0..b.len() {
                for j in i + 1..b.len() {
                    assert!((b[i] / b[j] - 1.0).abs() > 0.05, "{m:?}: vozes {i} e {j} iguais ({b:?})");
                }
            }
            // a nota escurece enquanto cai (o envelope fecha o filtro)
            for voz in 0..ELET_VOZES as u8 {
                let (cedo, tarde) = (brilho(voz, 480, 4800), brilho(voz, 38_400, 48_000));
                assert!(tarde < cedo, "{m:?} voz {voz}: {cedo} {tarde}");
            }
        }
    }

    #[test]
    fn eletronicos_nao_mexem_nos_outros_bancos() {
        // os bancos gravados continuam os mesmos e o pedal segura o eletrônico
        assert_eq!(bank(0).entries.len(), parse(DATA[0]).entries.len());
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Ep30);
        c.controller(64, 127);
        c.note_on(60, 100);
        render(&mut c, 4800);
        c.note_off(60);
        let x = render(&mut c, 9600);
        assert!(rms(&x[4800..]) > 1e-3, "o pedal não segurou");
        c.controller(64, 0);
        render(&mut c, 9600);
        assert!(rms(&render(&mut c, 4800)) < 1e-4);
    }

    fn render2(c: &mut KvCp, n: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
        for s in (0..n).step_by(256) {
            let e = (s + 256).min(n);
            c.render_add(&mut l[s..e], &mut r[s..e]);
        }
        (l, r)
    }
    fn mid(l: &[f32], r: &[f32]) -> Vec<f32> {
        l.iter().zip(r).map(|(a, b)| 0.5 * (a + b)).collect()
    }

    /// Piano de cauda e de armário (banco 4): afinados na afinação esticada, abafados ao soltar
    /// (menos as teclas livres do agudo), mais brilhantes e fortes com força, finitos num acorde.
    #[test]
    fn acustico_afinado_abafa_e_brilha_forte() {
        for model in [CpModel::Cauda, CpModel::Armario] {
            let arm = model == CpModel::Armario;
            for key in [24u8, 33, 45, 57, 60, 69, 81, 88] {
                let mut c = KvCp::new(SR);
                c.set_model(model);
                c.note_on(key, 90);
                let (l, r) = render2(&mut c, 24_000);
                let x = mid(&l, &r);
                let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0 + esticada(f32::from(key), arm) / 1200.0);
                let seg = &x[4800..];
                let q = 2f32.powf(0.5 / 12.0);
                let at: f32 = (1..4).map(|h| mag(seg, h as f32 * f0)).sum();
                let off: f32 = (1..4).map(|h| mag(seg, h as f32 * f0 * q) + mag(seg, h as f32 * f0 / q)).sum::<f32>() * 0.5;
                assert!(at > off * 3.0, "{model:?} {key}: {at} {off}");
                assert!(l.iter().chain(&r).all(|v| v.is_finite()));
                let held = rms(&x[19_200..]);
                c.note_off(key);
                render2(&mut c, 9600);
                let (l2, r2) = render2(&mut c, 4800);
                let after = rms(&mid(&l2, &r2));
                assert!(held > 1e-4 && after < held * 0.05, "{model:?} {key}: {held} {after}");
            }
            // tecla livre do agudo: continua soando depois de soltar
            let livre = ACUSTICO_LIVRE_DE + 2;
            // (comparada com a mesma tecla segura: soltar quase não muda nada)
            let toca = |solta: bool| {
                let mut c = KvCp::new(SR);
                c.set_model(model);
                c.note_on(livre, 90);
                render2(&mut c, 9600);
                if solta { c.note_off(livre); }
                let (l, r) = render2(&mut c, 4800);
                rms(&mid(&l, &r))
            };
            assert!(toca(true) > toca(false) * 0.8, "{model:?} livre");
            let probe = |vel: u8| {
                let mut c = KvCp::new(SR);
                c.set_model(model);
                c.note_on(57, vel);
                let (l, r) = render2(&mut c, 24_000);
                let x = mid(&l, &r);
                let seg = &x[480..12_000];
                let hi: f32 = (3..8).map(|h| mag(seg, 220.0 * h as f32)).sum();
                (hi / mag(seg, 220.0).max(1e-9), rms(seg))
            };
            let ((bs, ls), (bl, ll)) = (probe(30), probe(120));
            assert!(bl > bs * 1.2 && ll > ls * 2.0 && ll < 0.5, "{model:?} {bs} {bl} {ls} {ll}");
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.controller(64, 127);
            for k in (21u8..=108).step_by(5) {
                c.note_on(k, 127);
            }
            let (l, r) = render2(&mut c, 24_000);
            let pk = l.iter().chain(&r).fold(0f32, |a, v| a.max(v.abs()));
            assert!(l.iter().chain(&r).all(|v| v.is_finite()) && pk < 3.0, "{model:?} {pk}");
        }
    }

    /// Grave à esquerda, agudo à direita; o armário, mais estreito, tem a cauda mais curta.
    #[test]
    fn acustico_estereo_e_armario_mais_curto() {
        let lado = |model: CpModel, key: u8| {
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.note_on(key, 90);
            let (l, r) = render2(&mut c, 9600);
            rms(&l) / rms(&r)
        };
        assert!(lado(CpModel::Cauda, 30) > 1.5 && lado(CpModel::Cauda, 100) < 0.67);
        assert!(lado(CpModel::Armario, 30) > 1.1 && lado(CpModel::Armario, 30) < lado(CpModel::Cauda, 30));
        let cauda = |model: CpModel| {
            let mut c = KvCp::new(SR);
            c.set_model(model);
            c.note_on(45, 90);
            let (l, r) = render2(&mut c, 4 * 48_000);
            let x = mid(&l, &r);
            rms(&x[3 * 48_000..]) / rms(&x[4800..14_400])
        };
        assert!(cauda(CpModel::Armario) < cauda(CpModel::Cauda) * 0.8, "{} {}", cauda(CpModel::Armario), cauda(CpModel::Cauda));
    }

    /// Sostenuto: prende só o que estava abaixado; una corda: mais macio e escuro. Nos pianos
    /// elétricos os dois pedais não mudam nada.
    #[test]
    fn acustico_sostenuto_e_una_corda() {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.note_on(48, 90);
        render2(&mut c, 4800);
        c.controller(66, 127);
        c.note_off(48);
        c.note_on(64, 90);
        render2(&mut c, 4800);
        c.note_off(64);
        render2(&mut c, 9600);
        let (l, r) = render2(&mut c, 9600);
        let x = mid(&l, &r);
        let f48 = 130.81 * 2f32.powf(esticada(48.0, false) / 1200.0);
        let f64_ = 329.63 * 2f32.powf(esticada(64.0, false) / 1200.0);
        let (preso, solto) = (mag(&x, f48) + mag(&x, 2.0 * f48), mag(&x, f64_) + mag(&x, 2.0 * f64_));
        assert!(preso > solto * 10.0, "{preso} {solto}");
        c.controller(66, 0);
        render2(&mut c, 9600);
        let (l, r) = render2(&mut c, 4800);
        assert!(rms(&mid(&l, &r)) < rms(&x) * 0.05);
        let um = |uc: bool| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Cauda);
            c.controller(67, if uc { 127 } else { 0 });
            c.note_on(57, 100);
            let (l, r) = render2(&mut c, 12_000);
            let x = mid(&l, &r);
            let hi: f32 = (3..8).map(|h| mag(&x[480..], 220.0 * h as f32)).sum();
            (rms(&x), hi / mag(&x[480..], 220.0).max(1e-9))
        };
        let ((ln, bn), (lu, bu)) = (um(false), um(true));
        assert!(lu < ln * 0.85 && bu < bn, "{ln} {lu} {bn} {bu}");
        // tecla presa tocada de novo continua presa; a voz que ela deixou, usada por outra tecla,
        // não leva a marca do sostenuto junto
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.note_on(60, 90);
        render2(&mut c, 2400);
        c.controller(66, 127);
        c.note_off(60);
        c.note_on(60, 90);
        render2(&mut c, 2400);
        c.note_off(60);
        render2(&mut c, 9600);
        assert!(c.voices.iter().any(|v| v.active && v.key == 60 && v.sost), "tocada de novo");
        c.note_on(64, 90);
        render2(&mut c, 2400);
        c.note_off(64);
        assert!(c.voices.iter().all(|v| !(v.key == 64 && v.sost)), "marca vazou");
        let (l, r) = render2(&mut c, 9600);
        let ref60 = {
            let mut d = KvCp::new(SR);
            d.set_model(CpModel::Cauda);
            d.note_on(60, 90);
            render2(&mut d, 2400);
            d.controller(66, 127);
            d.note_off(60);
            d.note_on(60, 90);
            render2(&mut d, 2400);
            d.note_off(60);
            render2(&mut d, 9600);
            render2(&mut d, 2400);
            let (l, r) = render2(&mut d, 9600);
            rms(&mid(&l, &r))
        };
        assert!(rms(&mid(&l, &r)) < ref60 * 1.3, "o Mi não abafou");
        for m in [CpModel::Cp80, CpModel::Rhodes, CpModel::Pianet] {
            let toca = |pedais: bool| {
                let mut c = KvCp::new(SR);
                c.set_model(m);
                if pedais {
                    c.controller(66, 127);
                    c.controller(67, 127);
                }
                c.note_on(60, 90);
                render2(&mut c, 2400);
                c.note_off(60);
                render2(&mut c, 9600).0
            };
            assert_eq!(toca(false), toca(true), "{m:?}");
        }
    }

    fn liga2(c: &mut KvCp) {
        c.simpatia = 0.5;
        c.duplex = 0.5;
        c.tampo = 0.3;
        c.ruido_pedal = 0.5;
        c.ruido_tecla = 0.5;
        c.meio_pedal = true;
    }

    fn em_blocos(c: &mut KvCp, n: usize, bloco: usize) -> (Vec<f32>, Vec<f32>) {
        let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
        let mut i = 0;
        while i < n {
            let k = bloco.min(n - i);
            c.render_add(&mut l[i..i + k], &mut r[i..i + k]);
            i += k;
        }
        (l, r)
    }

    #[test]
    fn acustico2_cordas_soltas_duplex_e_tampo() {
        // pedal pisado: as outras cordas vibram junto e a cauda fica mais cheia
        let cauda = |simpatia: f32, pedal: bool, nota: u8| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Cauda);
            c.simpatia = simpatia;
            if pedal {
                c.controller(64, 127);
            }
            c.note_on(nota, 100);
            render2(&mut c, 4800);
            c.note_off(nota);
            render2(&mut c, 24_000);
            let (l, r) = render2(&mut c, 24_000);
            rms(&mid(&l, &r))
        };
        let (com, sem) = (cauda(1.0, true, 48), cauda(0.0, true, 48));
        assert!(com > sem * 1.03 && com < sem * 2.0, "{com} {sem}");
        // pedal solto: a nota abafa, só as cordas do agudo sem abafador ficam
        let (com, sem) = (cauda(1.0, false, 48), cauda(0.0, false, 48));
        assert!(com < 1e-3 && sem < 1e-3, "{com} {sem}");
        // duplex: depois de abafar uma nota do meio, as cordas soltas do agudo ainda brilham
        let duplex = |d: f32| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Cauda);
            c.duplex = d;
            c.note_on(72, 110);
            render2(&mut c, 4800);
            c.note_off(72);
            render2(&mut c, 9600);
            let (l, r) = render2(&mut c, 9600);
            rms(&mid(&l, &r))
        };
        let (com, sem) = (duplex(1.0), duplex(0.0));
        assert!(com > sem * 1.5 && com > 1e-6, "{com} {sem}");
        // tampo: muda a cor sem subir muito o volume
        let tampo = |t: f32| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Cauda);
            c.tampo = t;
            c.note_on(45, 100);
            let (l, r) = render2(&mut c, 24_000);
            let x = mid(&l, &r);
            assert!(x.iter().all(|v| v.is_finite()));
            rms(&x)
        };
        let (com, sem) = (tampo(1.0), tampo(0.0));
        assert!(com != sem && com < sem * 1.4 && com > sem * 0.7, "{com} {sem}");
    }

    #[test]
    fn acustico2_meio_pedal() {
        let cauda = |v: u8, meio: bool| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Cauda);
            c.meio_pedal = meio;
            c.controller(64, v);
            c.note_on(55, 100);
            render2(&mut c, 2400);
            c.note_off(55);
            render2(&mut c, 9600);
            let (l, r) = render2(&mut c, 9600);
            rms(&mid(&l, &r))
        };
        let (fundo, meio, solto) = (cauda(127, true), cauda(60, true), cauda(0, true));
        assert!(fundo > meio * 1.5 && meio > solto * 3.0, "{fundo} {meio} {solto}");
        // sem o meio pedal ligado, 60 é pedal solto (como a 0.44.0)
        assert!(cauda(60, false) < meio * 0.5);
        // pisar até o fundo de novo devolve o decaimento natural
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.meio_pedal = true;
        c.controller(64, 127);
        c.note_on(55, 100);
        render2(&mut c, 2400);
        c.note_off(55);
        c.controller(64, 60);
        render2(&mut c, 480);
        c.controller(64, 127);
        let v = c.voices.iter().find(|v| v.active && v.key == 55).unwrap();
        assert!((0..v.nc).all(|j| v.life[j] == 0 || v.t60[j] == v.t60n[j]));
    }

    #[test]
    fn acustico2_ruidos() {
        // pedal sem nenhuma nota: baque e sopro, e depois silêncio de novo
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.ruido_pedal = 0.5;
        c.controller(64, 127);
        let (l, _) = render2(&mut c, 9600);
        assert!(rms(&l[..2400]) > 1e-4, "{}", rms(&l[..2400]));
        render2(&mut c, 96_000);
        let (l, _) = render2(&mut c, 4800);
        assert!(rms(&l) < 1e-6);
        assert!(!c.acustico_vivo());
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Cauda);
        c.controller(64, 127);
        let (l, _) = render2(&mut c, 9600);
        assert!(l.iter().all(|v| *v == 0.0), "sem RUÍDO DO PEDAL: silêncio");
        // tecla voltando
        let tecla = |t: f32| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Armario);
            c.ruido_tecla = t;
            c.note_on(50, 40);
            render2(&mut c, 48_000);
            c.note_off(50);
            let (l, r) = render2(&mut c, 960);
            rms(&mid(&l, &r))
        };
        assert!(tecla(1.0) > tecla(0.0) * 1.2, "{} {}", tecla(1.0), tecla(0.0));
    }

    #[test]
    fn acustico2_mesmo_som_com_qualquer_bloco_e_so_no_acustico() {
        let toca = |m: CpModel, bloco: usize, liga: bool| {
            let mut c = KvCp::new(SR);
            c.set_model(m);
            if liga {
                liga2(&mut c);
            }
            c.controller(64, 127);
            c.note_on(48, 100);
            c.note_on(64, 90);
            let (mut l, mut r) = em_blocos(&mut c, 7200, bloco);
            c.note_off(48);
            c.controller(64, 50);
            c.note_off(64);
            let (l2, r2) = em_blocos(&mut c, 9600, bloco);
            c.controller(64, 0);
            let (l3, r3) = em_blocos(&mut c, 24_000, bloco);
            l.extend(l2);
            l.extend(l3);
            r.extend(r2);
            r.extend(r3);
            (l, r)
        };
        for m in [CpModel::Cauda, CpModel::Armario] {
            let (a, b) = (toca(m, 64, true), toca(m, 480, true));
            let pico = a.0.iter().fold(0f32, |p, v| p.max(v.abs()));
            let dif = a.0.iter().zip(&b.0).chain(a.1.iter().zip(&b.1)).fold(0f32, |p, (x, y)| p.max((x - y).abs()));
            assert!(dif < pico * 1e-4, "{m:?} {dif} {pico}");
            assert!(a.0.iter().all(|v| v.is_finite()));
        }
        for m in [CpModel::Cp80, CpModel::Rhodes, CpModel::Wurli, CpModel::Pianet] {
            assert_eq!(toca(m, 480, false), toca(m, 480, true), "{m:?}");
        }
    }

    #[test]
    fn acustico3_temperamento_e_nota_por_nota_afinam() {
        for model in [CpModel::Cauda, CpModel::Armario] {
            let arm = model == CpModel::Armario;
            let pico = |desvio: f32, nota: f32, key: u8| {
                let mut c = KvCp::new(SR);
                c.set_model(model);
                c.desvio[usize::from(key % 12)] = desvio;
                c.nota_cents[usize::from(key - 21)] = nota;
                c.afina_cordas();
                c.note_on(key, 90);
                let (l, r) = render2(&mut c, 24_000);
                let x = mid(&l, &r);
                let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0 + esticada(f32::from(key), arm) / 1200.0);
                let seg = &x[4800..];
                let em = |c: f32| (1..3).map(|h| mag(seg, h as f32 * f0 * 2f32.powf(c / 1200.0))).sum::<f32>();
                (em(0.0), em(40.0))
            };
            for key in [48u8, 60, 67] {
                let (a0, a40) = pico(0.0, 0.0, key);
                assert!(a0 > a40 * 2.0, "{model:?} {key}: {a0} {a40}");
                let (b0, b40) = pico(25.0, 15.0, key);
                assert!(b40 > b0 * 2.0, "{model:?} {key}: {b0} {b40}");
            }
        }
    }

    #[test]
    fn acustico3_volume_da_tecla_e_tampa() {
        let toca = |f: &dyn Fn(&mut KvCp)| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Cauda);
            f(&mut c);
            c.note_on(72, 100);
            let (l, r) = render2(&mut c, 24_000);
            let x = mid(&l, &r);
            let f0 = 440.0 * 2f32.powf(3.0 / 12.0 + esticada(72.0, false) / 1200.0);
            let seg = &x[2400..14_400];
            let hi: f32 = (5..10).map(|h| mag(seg, f0 * h as f32)).sum();
            (rms(seg), hi / mag(seg, f0).max(1e-9))
        };
        let (v0, b0) = toca(&|_| {});
        let (v6, _) = toca(&|c| c.nota_db[72 - 21] = 6.0);
        assert!((v6 / v0 - 2.0).abs() < 0.2, "{v0} {v6}");
        let (_, fechada) = toca(&|c| c.tampa = 0.0);
        assert!(fechada < b0 * 0.8, "{b0} {fechada}");
        let (_, duro) = toca(&|c| c.nota_dureza[72 - 21] = 1.0);
        assert!(duro > b0 * 1.1, "{b0} {duro}");
    }

    #[test]
    fn acustico3_microfone_da_plateia_inverte_os_lados() {
        let lados = |mic: u8| {
            let mut c = KvCp::new(SR);
            c.set_model(CpModel::Cauda);
            c.mic = mic;
            c.note_on(33, 100);
            let (l, r) = render2(&mut c, 24_000);
            (rms(&l[2400..]), rms(&r[2400..]))
        };
        let (l0, r0) = lados(0);
        let (l1, r1) = lados(1);
        let (l2, r2) = lados(2);
        assert!(l0 > r0 && r1 > l1, "{l0} {r0} {l1} {r1}");
        assert!((l2 - r2).abs() > (l0 - r0).abs(), "{l0} {r0} {l2} {r2}");
    }

    #[test]
    fn acustico3_neutro_nao_muda_nada_e_so_no_acustico() {
        // afinar de novo com tudo zerado, e mexer nos controles em outros modelos, não muda nada
        for model in [CpModel::Cauda, CpModel::Armario, CpModel::Cp80, CpModel::Rhodes] {
            let toca = |mexe: bool| {
                let mut c = KvCp::new(SR);
                c.set_model(model);
                if mexe {
                    c.afina_cordas();
                    if !model.acustico() {
                        c.desvio = [30.0; 12];
                        c.nota_db = [6.0; 88];
                        c.nota_cents = [20.0; 88];
                        c.nota_dureza = [1.0; 88];
                        c.tampa = 0.0;
                        c.mic = 1;
                        c.idade = 1.0;
                        c.afina_cordas();
                    }
                }
                c.note_on(60, 90);
                c.note_on(64, 70);
                let (l, r) = render2(&mut c, 9600);
                l.into_iter().chain(r).map(f32::to_bits).collect::<Vec<_>>()
            };
            assert_eq!(toca(false), toca(true), "{model:?}");
        }
    }

    #[test]
    fn acustico3_piano_velho_desafina_e_fica_finito() {
        let mut c = KvCp::new(SR);
        c.set_model(CpModel::Armario);
        c.idade = 1.0;
        c.tampa = 0.0;
        c.mic = 2;
        c.afina_cordas();
        for k in [21u8, 40, 60, 61, 84, 108] {
            c.note_on(k, 127);
        }
        let (l, r) = render2(&mut c, 48_000);
        assert!(l.iter().chain(&r).all(|v| v.is_finite() && v.abs() < 4.0));
        // as teclas não desafinam todas para o mesmo lado
        let mut w = KvCp::new(SR);
        w.idade = 1.0;
        let d: Vec<f32> = (21u8..=108).map(|k| w.cents_tecla(k)).collect();
        assert!(d.iter().any(|x| *x > 3.0) && d.iter().any(|x| *x < -3.0), "{d:?}");
    }

    /// As linhas do tampo do armário são mais curtas: trocar de piano depois do silêncio não pode ler fora delas.
    #[test]
    fn da_cauda_para_o_armario_depois_do_silencio() {
        // vários tempos de silêncio: a posição na linha tem de cair além do fim da linha curta
        for resto in (0..2000).step_by(200) {
            let mut c = KvCp::new(SR);
            c.tampo = 1.0;
            c.set_model(CpModel::Cauda);
            c.note_on(60, 100);
            render(&mut c, 2400);
            c.note_off(60);
            render(&mut c, 480_000 + resto);
            c.set_model(CpModel::Armario);
            c.note_on(60, 100);
            assert!(rms(&render(&mut c, 2400)) > 1e-5);
        }
    }
}
