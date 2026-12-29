//! As gravações analisadas (CP-80, Rhodes, Wurlitzer, Pianet, cauda) e as vozes eletrônicas.

use super::*;

pub(super) static DATA: [&[u8]; 5] = [
    include_bytes!("../cp80_data.bin"),
    include_bytes!("../rhodes_data.bin"),
    include_bytes!("../wurli_data.bin"),
    include_bytes!("../pianet_data.bin"),
    include_bytes!("../cauda_data.bin"),
];
pub(super) const DATA_SR: f32 = 48_000.0;
/// componentes por voz (o grave gravado tem até ~85)
pub(super) const MAXC: usize = 96;
pub(super) const MAX_VOICES: usize = 48;
/// centro de cada camada de força (PP, MP, F, FF) na escala de velocity do SFZ original
pub(super) const LAYER_VEL_DATA: [&[f32]; 5] = [&[25.0, 66.0, 93.0, 116.0], &[20.0, 50.0, 76.0, 100.0, 120.0], &[20.0, 52.0, 80.0, 112.0], &[48.0, 108.0], &[30.0, 53.0, 84.0, 116.0]];
/// última força de cada camada, como nos mapas SFZ das gravações (no Rhodes, o meio da passagem)
pub(super) const CORTES_DATA: [&[f32]; 5] = [&[49.0, 81.0, 103.0], &[42.0, 72.0, 94.0, 111.0], &[37.0, 65.0, 89.0], &[82.0], &[41.0, 68.0, 100.0]];
/// força e cortes de camada de cada banco; os eletrônicos têm uma camada só (a força muda o
/// volume e o filtro no cálculo)
pub(super) fn layer_vel(banco: usize) -> &'static [f32] {
    if banco < BANCO_ELET { LAYER_VEL_DATA[banco] } else { &[100.0] }
}

pub(super) fn cortes(banco: usize) -> &'static [f32] {
    if banco < BANCO_ELET { CORTES_DATA[banco] } else { &[] }
}

/// nível de saída (casado com os outros pianos elétricos modelados)
pub(super) const TRIM: f32 = 0.28;
/// os bancos do Rhodes e do Wurlitzer vêm com o volume igualado (0,1 de RMS)
pub(super) const TRIM_EP: f32 = 1.1;
/// O Pianet T medido sai ~5 dB acima dos outros elétricos (palheta curta, quase sem ataque):
/// fica perto do Suitcase.
pub(super) const TRIM_PIANET: f32 = 0.6;
/// Piano acústico medido (volume igualado como no Rhodes): uns 2 dB acima do CP-80, como um
/// piano de cauda ao lado de um elétrico.
pub(super) const TRIM_ACUSTICO: f32 = 0.6;
/// pianos eletrônicos calculados (volume de cada tecla igualado em 0,1 de RMS): RMI, CP-30 e
/// EP-30 casados com o CP-80 e a cauda (perto de -24 LUFS na nota do `kv-volume`)
pub(super) const TRIM_ELET: [f32; 3] = [0.88, 0.85, 0.72];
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
pub(super) struct Comp {
    pub(super) ratio: f32,
    pub(super) amp: f32,
    pub(super) t60: f32,
    pub(super) phase: f32,
    pub(super) n: f32,
    /// centro (média ponderada) dos componentes do mesmo parcial: referência do BATIMENTO
    pub(super) center: f32,
}

pub(super) struct Entry {
    pub(super) key: u8,
    pub(super) layer: u8,
    pub(super) gain: f32,
    pub(super) b: f32,
    pub(super) comps: Vec<Comp>,
    pub(super) res: Vec<f32>,
}

pub(super) struct Bank {
    pub(super) entries: Vec<Entry>,
    pub(super) keys: Vec<u8>,
}

pub(super) fn bank(i: usize) -> &'static Bank {
    static B: [OnceLock<Bank>; NUM_BANCOS] = [const { OnceLock::new() }; NUM_BANCOS];
    B[i].get_or_init(|| if i < BANCO_ELET { parse(DATA[i]) } else { gera_eletronico(i - BANCO_ELET) })
}

/// Volume das gravações do CP-80, por tecla e por camada. As quatro camadas foram gravadas com volumes
/// diferentes, e a troca de uma para a outra dava um degrau de até 10 dB com um ponto a mais de força;
/// uma ou outra gravação também saiu fora do lugar (o Fá# 7 médio 9 dB acima do forte).
pub(super) struct Nivel {
    /// quanto falta em cada gravação para ela ficar no volume da tecla na camada mais forte (dB)
    pub(super) acerto: Vec<f32>,
    /// volume de cada camada em relação à mais forte (dB), medido nas teclas que têm as duas
    pub(super) camada: Vec<f32>,
}

/// Janela em que o volume de uma gravação é medido (s)
pub(super) const NIVEL_S: f32 = 0.3;
/// Energia dos parciais no começo da nota, com o brilho `tilt` (só para comparar um brilho com outro).
pub(super) fn energia(e: &Entry, tilt: f32) -> f32 {
    e.comps.iter().map(|c| {
        let x = 13.815_51 * NIVEL_S / c.t60.max(0.002);
        (c.amp * c.n.powf(tilt)).powi(2) * (1.0 - (-x).exp()) / x
    }).sum()
}

/// Volume (dB) do começo de uma gravação, tocada de verdade: parciais e ataque somados (um pode
/// cancelar parte do outro, por isso não basta somar as energias).
pub(super) fn volume_gravado(e: &Entry) -> f32 {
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

pub(super) fn nivel_cp() -> &'static Nivel {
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
pub(super) fn ganho_cp(ei: usize, vel: f32, tilt: f32) -> f32 {
    let (n, c, e) = (nivel_cp(), layer_vel(0), &bank(0).entries[ei]);
    let i = c.iter().filter(|x| vel > **x).count().clamp(1, c.len() - 1);
    let x = ((vel - c[i - 1]) / (c[i] - c[i - 1])).clamp(0.0, 1.0);
    let brilho = (energia(e, 0.0) / energia(e, tilt).max(1e-20)).sqrt();
    brilho * 10f32.powf((n.acerto[ei] + n.camada[i - 1] + (n.camada[i] - n.camada[i - 1]) * x) / 20.0)
}

// ---------------- Pianos eletrônicos: RMI Electra-Piano, Yamaha CP-30, Roland EP-30 ----------------

/// primeiro banco calculado (os anteriores vêm das gravações)
pub(super) const BANCO_ELET: usize = 5;
/// timbres (VOZ) de cada piano eletrônico
pub const ELET_VOZES: usize = 4;
pub(super) const NUM_BANCOS: usize = BANCO_ELET + 3 * ELET_VOZES;
#[derive(Clone, Copy)]
pub(super) enum Onda {
    /// só os harmônicos ímpares (1/n)
    Quadrada,
    /// pulso com a largura dada (0..0,5)
    Pulso(f32),
    /// dente de serra (todos, 1/n)
    Serra,
}

/// Um timbre de piano eletrônico: a onda e o filtro de cada tom (8', 4'...) e como a nota cai.
#[derive(Clone, Copy)]
pub(super) struct ElVoz {
    /// (pé: 1 = 8', 2 = 4', 0,5 = 16'; nível; onda)
    pub(super) tons: [(f32, f32, Onda); 2],
    /// passa-baixa de 2 polos: corte (Hz) e Q; `segue` faz o corte andar com a tecla (0 fixo,
    /// 1 acompanha a nota)
    pub(super) fc: f32,
    pub(super) q: f32,
    pub(super) segue: f32,
    /// realce do formante (Hz, dB, Q): o "nasal" do alaúde e do clavi
    pub(super) pico: (f32, f32, f32),
    /// decaimento (s, t60 da fundamental no Dó 4) e quanto o agudo cai antes (Hz onde o t60 cai
    /// à metade: é o filtro do envelope fechando)
    pub(super) t: f32,
    pub(super) fd: f32,
    /// segundo oscilador desafinado (cents; 0 = um só): o coro do CP-30
    pub(super) coro: f32,
}

pub(super) const fn vz(tons: [(f32, f32, Onda); 2], fc: f32, q: f32, segue: f32, pico: (f32, f32, f32), t: f32, fd: f32, coro: f32) -> ElVoz {
    ElVoz { tons, fc, q, segue, pico, t, fd, coro }
}

pub(super) const SEM: (f32, f32, Onda) = (1.0, 0.0, Onda::Quadrada);
pub(super) const SEM_PICO: (f32, f32, f32) = (1000.0, 0.0, 1.0);
/// [RMI, CP-30, EP-30] × VOZ. O RMI soma o pé de 4' (como os tabs do Electra-Piano); o CP-30
/// tem o dente de serra e o filtro que acompanha a tecla; o EP-30 é quadrada com pulso, filtro
/// fixo.
pub(super) const ELET: [[ElVoz; ELET_VOZES]; 3] = [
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
pub(super) fn onda_amp(o: Onda, n: usize) -> f32 {
    let nf = n as f32;
    match o {
        Onda::Quadrada => if n % 2 == 1 { 1.0 / nf } else { 0.0 },
        Onda::Serra => 1.0 / nf,
        Onda::Pulso(d) => (std::f32::consts::PI * nf * d).sin().abs() / nf,
    }
}

/// Banco calculado de um piano eletrônico: uma entrada por tecla (Lá 0 a Dó 8), harmônicos
/// exatos da onda, filtrados; o agudo de cada nota cai antes (o envelope fecha o filtro).
pub(super) fn gera_eletronico(i: usize) -> Bank {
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

pub(super) fn parse(d: &[u8]) -> Bank {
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
