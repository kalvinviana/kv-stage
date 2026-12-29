//! Arquivos cortados e corrompidos nos leitores (portão "Fuzz").
//!
//! Cada leitor recebe versões estragadas de um arquivo bom: cortado em todo tamanho, com bytes
//! trocados ao acaso e com campos de 16 e 32 bits trocados por valores extremos (0, 1, máximo).
//! O leitor pode recusar o arquivo (é o esperado), mas nunca pode dar pânico nem pedir memória
//! absurda: um pânico no HISE é pego pelo `guard`, mas um pedido de memória impossível fecha o
//! programa. O sorteio é fixo (sempre os mesmos arquivos), então uma falha se repete igual.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;

/// Sorteio simples e fixo (xorshift64*).
struct Sorteio(u64);
impl Sorteio {
    fn prox(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn ate(&mut self, n: usize) -> usize {
        (self.prox() % n.max(1) as u64) as usize
    }
}

/// Versões estragadas de `bom`: todos os cortes (de `passo` em `passo` bytes, e os 64 últimos um
/// a um), `n` arquivos com 1 a 8 bytes trocados e `n` com um campo trocado por um valor extremo.
fn estragados(bom: &[u8], semente: u64, n: usize) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    let passo = (bom.len() / 400).max(1);
    let mut cortes: Vec<usize> = (0..bom.len()).step_by(passo).collect();
    cortes.extend(bom.len().saturating_sub(64)..bom.len());
    cortes.sort_unstable();
    cortes.dedup();
    for c in cortes {
        out.push((format!("cortado em {c}"), bom[..c].to_vec()));
    }
    let mut s = Sorteio(semente | 1);
    for k in 0..n {
        let mut b = bom.to_vec();
        for _ in 0..1 + s.ate(8) {
            let i = s.ate(b.len());
            b[i] = s.prox() as u8;
        }
        out.push((format!("bytes trocados #{k}"), b));
    }
    const EXTREMOS: [u32; 6] = [0, 1, 0x7F, 0xFFFF, 0x7FFF_FFFF, 0xFFFF_FFFF];
    for k in 0..n {
        let mut b = bom.to_vec();
        if b.len() < 4 {
            break;
        }
        let i = s.ate(b.len() - 3);
        let v = EXTREMOS[s.ate(EXTREMOS.len())];
        if s.ate(2) == 0 {
            b[i..i + 2].copy_from_slice(&(v as u16).to_be_bytes());
        } else {
            b[i..i + 4].copy_from_slice(&v.to_be_bytes());
        }
        if s.ate(2) == 0 {
            b[i..i + 4].reverse();
        }
        out.push((format!("campo extremo #{k} em {i}"), b));
    }
    out
}

thread_local! {
    /// Ligado só na thread deste teste, enquanto ele passa os arquivos estragados.
    static CALADO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Os pânicos esperados destes testes não escrevem nada; os de qualquer outro teste (que roda ao
/// mesmo tempo, em outra thread) continuam aparecendo como sempre.
fn calar_panicos_deste_teste() {
    static UMA_VEZ: std::sync::Once = std::sync::Once::new();
    UMA_VEZ.call_once(|| {
        let padrao = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if !CALADO.with(|c| c.get()) {
                padrao(info);
            }
        }));
    });
}

/// Roda `ler` em cada versão estragada e devolve as que deram pânico.
fn sem_panico(nome: &str, bom: &[u8], semente: u64, n: usize, ler: &dyn Fn(&[u8])) -> Vec<String> {
    calar_panicos_deste_teste();
    let mut falhas = Vec::new();
    CALADO.with(|c| c.set(true));
    for (como, b) in estragados(bom, semente, n) {
        if catch_unwind(AssertUnwindSafe(|| ler(&b))).is_err() {
            falhas.push(format!("{nome}: pânico com o arquivo {como}"));
        }
    }
    CALADO.with(|c| c.set(false));
    falhas
}

fn conferir(falhas: Vec<String>) {
    assert!(falhas.is_empty(), "{} falhas:\n{}", falhas.len(), falhas.join("\n"));
}

#[test]
fn piano_npno_estragado_nao_derruba() {
    let sinal: Vec<Vec<i64>> = (0..2).map(|c| (0..3000).map(|i| ((i * (7 + c)) % 4000) as i64 - 2000).collect()).collect();
    for (canais, ordem, bits) in [(1, 2, 12), (2, 3, 14)] {
        let bom = crate::nordfile::tests::synth_npno(canais, ordem, bits, &sinal[..canais]);
        assert!(crate::piano::Bank::from_npno_bytes(&bom).is_ok());
        conferir(sem_panico("npno", &bom, 11 + canais as u64, 1500, &|b| {
            let _ = crate::piano::Bank::from_npno_bytes(b);
            if let Ok(n) = crate::nordfile::Npno::parse(b) {
                for s in &n.strokes {
                    let _ = n.decode(s, b);
                }
                let _ = n.root_for(60);
            }
            let _ = crate::nordfile::describe(b);
        }));
    }
}

#[test]
fn amostra_nsmp_estragada_nao_derruba() {
    let bom = crate::engine::tests::tiny_nsmp();
    assert!(crate::piano::Bank::from_nsmp_bytes(&bom).is_ok());
    conferir(sem_panico("nsmp", &bom, 23, 3000, &|b| {
        let _ = crate::piano::Bank::from_nsmp_bytes(b);
    }));
}

#[test]
fn programas_estragados_nao_derrubam() {
    use crate::nordlib::tests::{ns3f, ns4p};
    for (nome, bom) in [("ns4p", ns4p("EP1 Deep Timbre Lrg 6.1", "Studio Strings 4.0")), ("ns3f", ns3f("Royal Grand 3D XL 6.0", "Strings 4.0"))] {
        assert!(crate::nordlib::parse_program(&bom).is_some(), "{nome}");
        conferir(sem_panico(nome, &bom, 37, 3000, &|b| {
            let _ = crate::nordlib::parse_program(b);
        }));
    }
    use crate::nordoutros::tests::{ne6p, np4p, np5p, nw2p};
    for (nome, bom) in [("ne6p", ne6p("A", "B")), ("np4p", np4p("A", "B")), ("np5p", np5p("A", "B")), ("nw2p", nw2p("A"))] {
        assert!(crate::nordlib::parse_program(&bom.b).is_some(), "{nome}");
        conferir(sem_panico(nome, &bom.b, 43, 3000, &|b| {
            let _ = crate::nordlib::parse_program(b);
        }));
    }
}

#[test]
fn soundfont_estragado_nao_derruba() {
    let bom = crate::fontes::tests::tiny_sf2();
    conferir(sem_panico("sf2", &bom, 41, 2000, &|b| {
        let _ = crate::fontes::sf2_read(b, 0);
    }));
}

/// Backups e pacotes (ZIP): o leitor abre o arquivo do disco, então cada versão estragada vai
/// para um arquivo temporário. Também passa o catálogo (`scan`) pela pasta.
#[test]
fn backup_zip_estragado_nao_derruba() {
    let sinal = vec![(0..2000).map(|i| (i % 300) as i64 - 150).collect::<Vec<i64>>()];
    let piano = crate::nordfile::tests::synth_npno(1, 1, 10, &sinal);
    let prog = crate::nordlib::tests::ns4p("Teste 6.0", "Studio Strings 4.0");
    let bom = crate::nordlib::tests::stored_zip(&[
        ("meta.xml", b"<backup file_version=\"1\"/>"),
        ("Piano/Grand/Teste 6.0.npno", &piano),
        ("Program/Bank A/Prog.ns4p", &prog),
    ]);
    let dir = std::env::temp_dir().join(format!("kv_fuzz_zip_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let arq = dir.join("Backup.ns4b");
    let entrada = format!("{}::Piano/Grand/Teste 6.0.npno", arq.display());
    std::fs::write(&arq, &bom).unwrap();
    assert!(crate::piano::load_bank(Path::new(&entrada)).is_ok());
    let falhas = sem_panico("ns4b", &bom, 53, 600, &|b| {
        std::fs::write(&arq, b).unwrap();
        if let Ok(es) = crate::nordlib::zip_entries(&arq) {
            for e in &es {
                let _ = crate::nordlib::read_entry(&arq, e, Some(4096));
            }
        }
        let _ = crate::piano::load_bank(Path::new(&entrada));
        let _ = crate::nordlib::verify_zip(&arq);
    });
    // o catálogo inteiro com alguns backups estragados na pasta
    let mut s = Sorteio(99);
    let amostra = estragados(&bom, 7, 40);
    for k in 0..30 {
        let (_, b) = &amostra[s.ate(amostra.len())];
        std::fs::write(dir.join(format!("B{k}.ns4b")), b).unwrap();
    }
    let falhas_scan = catch_unwind(AssertUnwindSafe(|| crate::nordlib::scan(&dir))).is_err();
    let _ = std::fs::remove_dir_all(&dir);
    conferir(falhas);
    assert!(!falhas_scan, "o catálogo deu pânico com backups estragados na pasta");
}

/// Um FLAC pequeno e válido, mono, 16 bits, um quadro sem compressão (VERBATIM). `total` é o
/// número de amostras que o cabeçalho promete (o certo é `sinal.len()`).
pub(crate) fn flac_pequeno(sinal: &[i16], total: u64) -> Vec<u8> {
    fn crc8(b: &[u8]) -> u8 {
        let mut c = 0u8;
        for &x in b {
            c ^= x;
            for _ in 0..8 {
                c = if c & 0x80 != 0 { (c << 1) ^ 0x07 } else { c << 1 };
            }
        }
        c
    }
    fn crc16(b: &[u8]) -> u16 {
        let mut c = 0u16;
        for &x in b {
            c ^= u16::from(x) << 8;
            for _ in 0..8 {
                c = if c & 0x8000 != 0 { (c << 1) ^ 0x8005 } else { c << 1 };
            }
        }
        c
    }
    let n = sinal.len() as u64;
    assert!((16..=256).contains(&n));
    let mut b = b"fLaC".to_vec();
    b.extend_from_slice(&[0x80, 0, 0, 34]); // último bloco, STREAMINFO, 34 bytes
    b.extend_from_slice(&(n as u16).to_be_bytes()); // menor bloco
    b.extend_from_slice(&(n as u16).to_be_bytes()); // maior bloco
    b.extend_from_slice(&[0; 6]); // tamanhos dos quadros: não informados
    let v: u64 = (44_100u64 << 44) | (15u64 << 36) | (total & 0xF_FFFF_FFFF); // 1 canal, 16 bits
    b.extend_from_slice(&v.to_be_bytes());
    b.extend_from_slice(&[0; 16]); // MD5 não informado
    let mut q = vec![0xFF, 0xF8, 0x69, 0x08, 0x00, (n - 1) as u8]; // bloco de n, 44,1 kHz, mono, 16 bits
    q.push(crc8(&q));
    q.push(0x02); // subquadro VERBATIM
    for s in sinal {
        q.extend_from_slice(&s.to_be_bytes());
    }
    let c = crc16(&q);
    q.extend_from_slice(&c.to_be_bytes());
    b.extend_from_slice(&q);
    b
}

fn wav_pequeno() -> Vec<u8> {
    let dir = std::env::temp_dir().join(format!("kv_fuzz_wav_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = dir.join("a.wav");
    let l: Vec<f32> = (0..600).map(|i| ((i % 50) as f32 - 25.0) / 30.0).collect();
    let r: Vec<f32> = l.iter().map(|v| -v).collect();
    crate::wav::write_f32(&p, 44_100, &[&l, &r]).unwrap();
    let b = std::fs::read(&p).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    b
}

#[test]
fn wav_e_flac_estragados_nao_derrubam() {
    let wav = wav_pequeno();
    assert_eq!(crate::wav::parse(&wav).unwrap().frames(), 600);
    let sinal: Vec<i16> = (0..64).map(|i| (i * 400 - 12_000) as i16).collect();
    let flac = flac_pequeno(&sinal, 64);
    let f = crate::wav::parse(&flac).unwrap();
    assert_eq!(f.frames(), 64);
    assert!((f.channels[0][1] - (-11_600.0 / 32_768.0)).abs() < 1e-6);
    let mut falhas = sem_panico("wav", &wav, 61, 3000, &|b| {
        if let Ok(w) = crate::wav::parse(b) {
            // reamostrar o que abriu também não pode pedir memória sem fim
            for c in w.channels.iter().take(2) {
                let _ = crate::wav::resample_ate(c, w.sample_rate, 48_000, 4096);
            }
        }
    });
    falhas.extend(sem_panico("flac", &flac, 67, 3000, &|b| {
        let _ = crate::wav::parse(b);
    }));
    conferir(falhas);
}

/// O cabeçalho do FLAC promete 64 bilhões de amostras num arquivo de 200 bytes: antes, o leitor
/// tentava reservar memória para todas e o programa fechava.
#[test]
fn flac_que_promete_amostras_demais_abre_com_o_que_tem() {
    let sinal: Vec<i16> = (0..32).map(|i| i * 100).collect();
    let f = crate::wav::parse(&flac_pequeno(&sinal, 0xF_FFFF_FFFF)).unwrap();
    assert_eq!(f.frames(), 32);
}

/// Taxa de amostragem estragada no WAV: recusa, em vez de reamostrar de 1 Hz para 48 kHz.
#[test]
fn wav_com_taxa_impossivel_e_recusado() {
    let mut wav = wav_pequeno();
    for sr in [0u32, 1, 999, 768_001, u32::MAX] {
        wav[24..28].copy_from_slice(&sr.to_le_bytes());
        assert!(crate::wav::parse(&wav).err().unwrap_or_default().contains("taxa"), "{sr}");
    }
    for sr in [8_000u32, 44_100, 192_000] {
        wav[24..28].copy_from_slice(&sr.to_le_bytes());
        assert_eq!(crate::wav::parse(&wav).unwrap().sample_rate, sr);
    }
}

#[test]
fn sfz_e_dspreset_estragados_nao_derrubam() {
    let sfz = b"#define $EXT wav\n<control> default_path=Samples/ note_offset=-12\n<global> ampeg_release=0.4\n<group> lovel=1 hivel=64 seq_length=2\n<region> sample=C4 pp.$EXT lokey=c4 hikey=d4 pitch_keycenter=60 seq_position=1 loop_mode=loop_continuous loop_start=10 loop_end=500\n<region> sample=C4 ff.$EXT key=61 offset=20 pan=-30 // fim\n/* bloco\ncomentado */\n";
    let ds = b"<DecentSampler><groups attack=\"0.01\"><group><sample path=\"a.wav\" rootNote=\"60\" loNote=\"0\" hiNote=\"127\" loVel=\"1\" hiVel=\"127\" start=\"0\" end=\"100\"/></group></groups></DecentSampler>";
    assert_eq!(crate::piano::parse_sfz(std::str::from_utf8(sfz).unwrap()).len(), 2);
    assert_eq!(crate::fontes::dspreset_regions(std::str::from_utf8(ds).unwrap()).len(), 1);
    let mut falhas = sem_panico("sfz", sfz, 71, 3000, &|b| {
        let _ = crate::piano::parse_sfz(&String::from_utf8_lossy(b));
    });
    falhas.extend(sem_panico("dspreset", ds, 73, 3000, &|b| {
        let _ = crate::fontes::dspreset_regions(&String::from_utf8_lossy(b));
    }));
    conferir(falhas);
}
