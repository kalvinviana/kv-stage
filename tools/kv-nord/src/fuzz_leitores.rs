//! Arquivos cortados e corrompidos nos leitores (plano de purga, itens 3 e 4.8; portão "Fuzz").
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
