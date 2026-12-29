//! Programas de teste montados campo a campo, e três programas de verdade do Grand 2.
use super::*;
use crate::nordlib::{parse_program, scan, tests::stored_zip};

/// Arquivo vazio de um modelo (cabeçalho novo), com os tamanhos de bloco no lugar.
pub struct Arquivo {
    pub b: Vec<u8>,
    inicio: Vec<usize>,
}

impl Arquivo {
    pub fn novo(tag: &[u8; 4], tamanhos: &[usize]) -> Self {
        let mut b = vec![0u8; 44];
        b[0..4].copy_from_slice(b"CBIN");
        b[4] = 1;
        b[8..12].copy_from_slice(tag);
        b.extend([0, 0, 0, 100]);
        let mut inicio = Vec::new();
        for &t in tamanhos {
            b.push(t as u8);
            inicio.push(b.len());
            b.resize(b.len() + t, 0);
        }
        Self { b, inicio }
    }
    /// Escreve `v` (com sinal, se for negativo) nos `n` bits da posição `at` do bloco.
    pub fn poe(&mut self, bloco: usize, at: usize, n: usize, v: i64) {
        let base = self.inicio[bloco] * 8 + at;
        for i in 0..n {
            let bit = (v >> (n - 1 - i)) & 1;
            let (byte, m) = ((base + i) / 8, 0x80u8 >> ((base + i) % 8));
            if bit != 0 { self.b[byte] |= m } else { self.b[byte] &= !m }
        }
    }
    /// O mesmo programa no cabeçalho antigo (24 bytes na frente e 2 de conferência no fim).
    fn antigo(&self) -> Vec<u8> {
        let mut v = self.b[..24].to_vec();
        v[4] = 0;
        v.extend(&self.b[44..]);
        v.extend([0, 0]);
        v
    }
}

fn tamanhos_wave2() -> Vec<usize> {
    std::iter::once(WAVE2_COMUM).chain((0..4).flat_map(|_| WAVE2_SLOT)).collect()
}

fn tamanhos_wave2_antigo() -> Vec<usize> {
    std::iter::once(WAVE2_ANTIGO_COMUM).chain((0..4).flat_map(|_| WAVE2_ANTIGO_SLOT)).collect()
}

fn hash(n: &str) -> i64 {
    i64::from(name_hash(n))
}

pub fn ne6p(piano: &str, amostra: &str) -> Arquivo {
    let mut a = Arquivo::novo(b"ne6p", &ELECTRO6);
    a.poe(0, 13, 2, 3); // Leslie rápida
    a.poe(1, 0, 1, 1);
    a.poe(1, 3, 7, 100);
    a.poe(1, 10, 4, -1);
    a.poe(1, 16, 3, 2); // Electric
    a.poe(1, 26, 32, hash(piano));
    a.poe(2, 0, 1, 1);
    a.poe(2, 3, 7, 64);
    a.poe(2, 10, 4, 1);
    a.poe(2, 25, 32, hash(amostra));
    a.poe(2, 63, 7, 127);
    a.poe(2, 86, 7, 60); // solta devagar
    // Panning 3 no piano, delay no synth, Rotary no órgão, reverb Hall Bright
    for (at, n, v) in [(0, 1, 1), (1, 2, 1), (3, 3, 5), (6, 7, 127), (28, 1, 1), (29, 2, 2), (53, 2, 3), (86, 1, 1), (87, 2, 2), (89, 1, 1), (90, 7, 127), (97, 1, 1), (98, 7, 127), (107, 3, 4)] {
        a.poe(3, at, n, v);
    }
    a.poe(4, 0, 1, 1);
    a.poe(7, 0, 7, 127);
    a.poe(8, 0, 1, 1); // manual A no preset II
    for (i, d) in [8, 5, 7, 0, 5, 0, 0, 0, 1].iter().enumerate() {
        a.poe(10, 4 * i, 4, *d);
    }
    a.poe(10, 36, 5, 0b11100); // vibrato, percussão, terceira
    a
}

pub fn np4p(piano: &str, amostra: &str) -> Arquivo {
    let mut a = Arquivo::novo(b"np4p", &PIANO4);
    a.poe(1, 0, 1, 1);
    a.poe(1, 16, 3, 2);
    a.poe(1, 26, 32, hash(piano));
    a.poe(2, 25, 32, hash(amostra)); // synth desligado, com a amostra gravada
    // MOD 2 com a fonte 0, que no Piano 4 é o piano
    a.poe(3, 14, 1, 1);
    a.poe(3, 17, 3, 5);
    a
}

pub fn np5p(piano: &str, amostra: &str) -> Arquivo {
    let mut a = Arquivo::novo(b"np5p", &PIANO5);
    a.poe(0, 2, 2, 0b10); // só o piano B
    a.poe(0, 4, 2, 0b01); // só o synth A
    a.poe(3, 9, 4, 1);
    a.poe(3, 26, 32, hash(piano));
    a.poe(4, 31, 32, hash(amostra));
    a.poe(4, 70, 7, -30);
    a.poe(1, 90, 1, 1); // reverb Cathedral, Dark
    a.poe(1, 91, 3, 4);
    a.poe(1, 94, 2, 1);
    a
}

pub fn nw2p(amostra: &str) -> Arquivo {
    nw2p_com(amostra, &tamanhos_wave2())
}

/// Um programa do Wave 2 na divisão de blocos pedida (a de agora ou a do sistema antigo).
fn nw2p_com(amostra: &str, tamanhos: &[usize]) -> Arquivo {
    let mut a = Arquivo::novo(b"nw2p", tamanhos);
    let n = (tamanhos.len() - 1) / 4;
    a.poe(0, 2, 4, 0b1010 - 1); // slots B e D (o arquivo guarda a máscara menos 1)
    a.poe(0, 52 + 47 * 3, 7, 127);
    for s in 0..4 {
        let c = 1 + n * s;
        for at in [15, 23, 31] {
            for (bloco, campo) in [(0, 52 + 47 * s), (c, 90), (c + 2, 61), (c + 3, 8), (c + 3, 55), (c + 3, 112)] {
                a.poe(bloco, campo + at, 8, 127);
            }
        }
    }
    let (b, d) = (1 + n, 1 + 3 * n);
    a.poe(b, 71, 3, 4); // slot B: amostra
    a.poe(b, 387, 32, hash(amostra));
    a.poe(d, 74, 16, 1); // slot D: triângulo
    a.poe(d, 184, 7, -12);
    a.poe(d + 3, 1, 3, 1);
    a.poe(d + 3, 352, 1, 1);
    a.poe(d + 3, 112, 7, 0);
    a.poe(d + 3, 112 + 15, 8, 127 + 64); // a roda abre o envelope do filtro
    a.poe(d + 4, 98, 7, 127);
    a.poe(d + 5, 103, 1, 1); // Ensemble
    a.poe(d + 5, 2, 3, 4);
    a
}

fn fx(p: &Ns4Program, k: &str) -> f32 {
    p.fx.iter().find(|x| x.0 == k).unwrap_or_else(|| panic!("sem {k}")).1
}

fn syn(p: &Ns4Program, l: usize, k: &str) -> f32 {
    p.synth_kv[l].iter().find(|x| x.0 == k).unwrap_or_else(|| panic!("sem {k}")).1
}

/// Os números gravados em programas de verdade (Piano 4, Piano 5 e Grand 2) são os dos nomes que o
/// `meta.xml` dos pacotes diz: é a prova de que o cálculo do Stage 4 vale nesses teclados.
#[test]
fn numeros_de_programas_de_verdade() {
    for (nome, n) in [
        ("EP1 Deep Timbre Lrg 6.0", 3_456_736_737),
        ("EP4 Mk5 80s Lrg 6.0", 27_369_483),
        ("EP5 BrightTines XL 6.0", 1_691_162_699),
        ("EP8 Nefertiti XL 6.0", 401_488_166),
        ("Wurlitzer 2  6.1", 2_126_320_162),
        ("Clavinet D6  6.1", 550_238_836),
        ("White Grand XL 6.3", 1_209_279_823),
        ("DigiGrand 2 Sml 6.0", 1_885_350_104),
    ] {
        assert_eq!(name_hash(nome), n, "{nome}");
    }
}

#[test]
fn electro6() {
    let a = ne6p("EP1 Deep Timbre Lrg 6.0", "Cordas 3.0");
    assert_eq!(a.b.len(), 255); // o tamanho do arquivo de verdade
    let p = parse_program(&a.b).unwrap();
    assert!(p.pno_on && p.syn_on && p.org_on && p.som_na_amostra);
    assert_eq!(p.piano[0], (true, 2, name_hash("EP1 Deep Timbre Lrg 6.0")));
    assert_eq!(p.synth[0], (true, name_hash("Cordas 3.0")));
    assert_eq!((fx(&p, "PianoOctave"), syn(&p, 0, "Pitch"), fx(&p, "OrganOctave")), (-1.0, 12.0, 0.0));
    assert_eq!(p.organ[0].drawbars, [8, 5, 7, 0, 5, 0, 0, 0, 1]);
    assert_eq!((p.organ[0].vib, p.organ[0].perc), (true, [true, true, false, false]));
    assert!(p.organ[0].on && !p.organ[1].on);
    // cada efeito só na seção da fonte dele
    assert_eq!((fx(&p, "PianoMod1On"), fx(&p, "SynthMod1On"), fx(&p, "OrganMod1On")), (1.0, 0.0, 0.0));
    assert_eq!((fx(&p, "PianoMod1Type"), fx(&p, "PianoMod1Amount")), (1.0, 1.0));
    assert!((fx(&p, "PianoMod1Rate") - 12.0).abs() < 0.01);
    assert_eq!((fx(&p, "SynthDelayOn"), fx(&p, "PianoDelayOn"), fx(&p, "SynthDelayFeedback")), (1.0, 0.0, 0.75));
    assert_eq!((fx(&p, "OrganReverbOn"), fx(&p, "OrganReverbType"), fx(&p, "OrganReverbColor")), (1.0, 4.0, 1.0));
    // o Rotary do órgão é a Leslie, não o AMP
    assert_eq!((fx(&p, "RotaryOn"), fx(&p, "RotaryFast"), fx(&p, "OrganAmpOn")), (1.0, 1.0, 0.0));
    assert_eq!((syn(&p, 0, "Sustain"), syn(&p, 0, "Release")), (1.0, 10.0));
    // o mesmo programa no cabeçalho antigo
    let velho = a.antigo();
    assert_eq!(velho.len(), 237);
    assert_eq!(parse_program(&velho), Some(p));
}

#[test]
fn piano4_e_piano5() {
    let a = np4p("EP5 BrightTines XL 6.0", "Pad 3.0");
    assert_eq!(a.b.len(), 134);
    let p = parse_program(&a.b).unwrap();
    assert!(p.pno_on && !p.syn_on && !p.org_on);
    assert_eq!((fx(&p, "PianoMod2On"), fx(&p, "PianoMod2Type"), fx(&p, "SynthMod2On")), (1.0, 3.0, 0.0));

    let a = np5p("White Grand XL 6.3", "Silk 4.1");
    assert_eq!(a.b.len(), 281);
    let p = parse_program(&a.b).unwrap();
    assert_eq!((p.piano[0].0, p.piano[1].0, p.synth[0].0, p.synth[1].0), (false, true, true, false));
    assert_eq!(p.piano[1].2, name_hash("White Grand XL 6.3"));
    assert_eq!(p.synth[0].1, name_hash("Silk 4.1"));
    assert_eq!(fx(&p, "PianoOctave"), 1.0, "a oitava é a da camada ligada");
    assert_eq!((fx(&p, "SynthReverbType"), fx(&p, "SynthReverbColor")), (5.0, 2.0));
    // para a esquerda o botão faz a nota cair
    assert_eq!(syn(&p, 0, "Sustain"), 0.0);
    assert!(syn(&p, 0, "Decay") > 0.5 && syn(&p, 0, "Decay") < 5.0);
}

/// Programa de fábrica do Grand 2 e dois salvos no teclado com um ajuste mudado, de
/// DelphiXE5/Clavia-Nord-Parser (o corpo do arquivo, com os campos que mudam trocados aqui).
#[test]
fn grand2_de_verdade() {
    const FABRICA: &str = "000000660a181006000000000000000520000000000dfe8400240a12a7b400000000000dfe8400240a12a7b400000000001540800810000000080ac020000000132600000000001540800810000000080ac0200000001326000000000005000000000014fe0c80f21f35ba85100019a0320600000000000014fe0c80f21f35ba85100019a032060000000000001540800810000000080ac020000000132600000000001540800810000000080ac02000000013260000000000";
    let abre = |corpo: &str| {
        let mut b = vec![0u8; 44];
        b[0..4].copy_from_slice(b"CBIN");
        b[4] = 1;
        b[8..12].copy_from_slice(b"ng2p");
        b.extend((0..corpo.len() / 2).map(|i| u8::from_str_radix(&corpo[2 * i..2 * i + 2], 16).unwrap()));
        assert_eq!(b.len(), 229);
        parse_program(&b).unwrap()
    };
    let p = abre(FABRICA);
    assert_eq!((p.pno_on, p.syn_on), (true, false));
    // só o piano A, com o White Grand
    let branco = name_hash("White Grand XL 6.3");
    assert_eq!(p.piano, [(true, 0, branco), (false, 0, branco)]);
    assert_eq!((p.levels[0], p.levels[2]), (1.0, 1.0));
    assert_eq!((fx(&p, "PianoDelayOn"), fx(&p, "PianoReverbOn"), fx(&p, "PianoOctave")), (0.0, 0.0, 0.0));
    // "Unnamed (8)": o mesmo com o reverb ligado
    let p = abre(&FABRICA.replacen("0a181006", "0a181206", 1));
    assert_eq!((fx(&p, "PianoReverbOn"), fx(&p, "PianoReverbType")), (0.0, 2.0));
    // "Unnamed (9)" e "(3)": delay do piano A no tempo máximo, e com a mistura no máximo
    let p = abre(&FABRICA.replacen("080ac020000000", "081fffe0000000", 1));
    assert!((fx(&p, "PianoDelayTime") - 20.0).abs() < 0.1 && fx(&p, "PianoDelayOn") == 1.0);
    let p = abre(&FABRICA.replacen("080ac020000000", "081ac02007f000", 1));
    assert_eq!((fx(&p, "PianoDelayOn"), fx(&p, "PianoDelayFeedback")), (1.0, 1.0));
}

#[test]
fn wave2_quatro_slots() {
    // o sistema antigo tem blocos mais curtos e os mesmos campos nas mesmas posições
    for (t, tamanho) in [(tamanhos_wave2(), 1088), (tamanhos_wave2_antigo(), 1051)] {
        let a = nw2p_com("Coro 4.1", &t);
        assert_eq!(a.b.len(), tamanho);
        confere_wave2(&parse_program(&a.b).unwrap());
    }
}

fn confere_wave2(p: &Ns4Program) {
    // os slots ligados (B e D) viram as camadas A e B
    assert_eq!(p.synth, [(true, name_hash("Coro 4.1")), (true, 0), (false, 0)]);
    assert_eq!((syn(p, 1, "Waveform"), syn(p, 1, "Pitch"), syn(p, 1, "FilterType")), (3.0, -12.0, 1.0));
    assert!((syn(p, 1, "MorphWheelFEnv") - 64.0 / 127.0).abs() < 1e-6);
    assert_eq!((syn(p, 1, "MorphAtFEnv"), syn(p, 1, "MorphWheelCutoff")), (0.0, 0.0));
    assert_eq!((fx(p, "SynthFxLayers"), fx(p, "SynthMod2On"), fx(p, "SynthBMod2On"), fx(p, "SynthBMod2Type")), (1.0, 0.0, 1.0, 5.0));
}

/// Slots ligados: o arquivo guarda a máscara menos 1. Os valores são de programas de
/// verdade do sistema antigo (só o slot A; A e B; A, B e C; B e C; C e D).
#[test]
fn wave2_slots_ligados() {
    for (byte, ligados) in [(0x00u8, vec![0]), (0x48, vec![0, 1]), (0x58, vec![0, 1, 2]), (0x94, vec![1, 2]), (0xAF, vec![2, 3])] {
        let t = tamanhos_wave2_antigo();
        let mut a = Arquivo::novo(b"nw2p", &t);
        a.b[a.inicio[0]] = byte;
        for s in 0..4 {
            a.poe(1 + 9 * s, 71, 3, 4);
            a.poe(1 + 9 * s, 387, 32, s as i64 + 1);
        }
        let p = parse_program(&a.b).unwrap();
        let v: Vec<u32> = p.synth.iter().filter(|x| x.0).map(|x| x.1 - 1).collect();
        assert_eq!(v, ligados, "{byte:02x}");
    }
}

/// Outra divisão de blocos (Electro 6 antigo): não lê, e o programa fica com a lista do pacote.
#[test]
fn outra_versao_nao_e_lida() {
    let mut a = ne6p("A", "B").b;
    a[48] = 13;
    assert!(parse_program(&a).is_none());
    assert!(parse_program(&ne6p("A", "B").b[..200]).is_none());
}

/// Todo valor lido existe na tabela do motor e cabe na faixa dele.
#[test]
fn valores_dentro_da_faixa() {
    let tabela: std::collections::HashMap<String, (f32, f32)> = (0..).map_while(crate::engine::param_info).map(|q| (q.0, (q.1, q.2))).collect();
    for (tag, t) in [(b"ne6p", ELECTRO6.to_vec()), (b"np4p", PIANO4.to_vec()), (b"np5p", PIANO5.to_vec()), (b"ng2p", GRAND2.to_vec()), (b"nw2p", tamanhos_wave2()), (b"nw2p", tamanhos_wave2_antigo())] {
        for cheio in [0u8, 0x55, 0xAA, 0xFF] {
            let mut a = Arquivo::novo(tag, &t);
            for (i, &n) in t.iter().enumerate() {
                let ini = a.inicio[i];
                a.b[ini..ini + n].fill(cheio);
            }
            let p = parse_program(&a.b).unwrap();
            for (k, v) in p.fx.iter().map(|x| (x.0.as_str(), x.1)).chain(p.synth_kv.iter().flatten().copied()) {
                let (min, max) = tabela.get(k).unwrap_or_else(|| panic!("{k} não existe"));
                assert!(v >= *min && v <= *max, "{k} = {v}, fora de {min} a {max}");
            }
        }
    }
}

/// O pacote inteiro: timbres pelo número; o que não está na pasta sai com o nome da lista; o mesmo
/// som em outra versão serve; e a conferência com o meta.xml bate.
#[test]
fn pacote_com_o_nome_da_lista() {
    let dir = std::env::temp_dir().join(format!("kv_outros_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("EP1 Deep Timbre Lrg 6.1.npno"), b"x").unwrap();
    let meta = "<bundle version=\"1\"><file name=\"Program/Bank A/Um.ne6p\" depCnt=\"2\" dep0=\"Piano/Electric/EP1 Deep Timbre Lrg 6.0.npno\" dep1=\"Samp Lib/Strings/Cordas 3.0.nsmp3\"/><file name=\"Program/Bank A/Dois.nw2p\" depCnt=\"1\" dep0=\"Samp Lib/Vocal/Coro 4.1.nsmp4\"/></bundle>";
    let zip = stored_zip(&[
        ("meta.xml", meta.as_bytes()),
        ("Program/Bank A/Um.ne6p", &ne6p("EP1 Deep Timbre Lrg 6.0", "Cordas 3.0").b),
        ("Program/Bank A/Dois.nw2p", &nw2p("Coro 4.1").b),
        ("Samp Lib/Vocal/Coro 4.1.nsmp4", b"nada"),
    ]);
    let arq = dir.join("Banco.ne6pbundle");
    std::fs::write(&arq, zip).unwrap();
    let cat = scan(&dir);
    let rel = conferir_pacote(&arq).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    let um = cat.programas.iter().find(|p| p.nome == "Um").unwrap();
    assert!(um.pianos[0].ends_with("EP1 Deep Timbre Lrg 6.1.npno"), "{:?}", um.pianos);
    assert_eq!(um.faltando, ["Cordas"]);
    assert_eq!(um.piano_cat, "Electric");
    let dois = cat.programas.iter().find(|p| p.nome == "Dois").unwrap();
    assert!(dois.amostras[0].ends_with("Banco.ne6pbundle::Samp Lib/Vocal/Coro 4.1.nsmp4"));
    assert!(cat.to_json("1").contains("\"somNaAmostra\": 1"));
    assert!(rel.starts_with("PROGRAMAS: 2 de 2 lidos, 3 de 3 timbres iguais"), "{rel}");
}
