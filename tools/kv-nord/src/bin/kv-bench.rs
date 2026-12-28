//! Mede o custo de CPU do motor no pior caso (tudo ligado). Uso: kv-bench [npno_ep]
//! `kv-bench ficha` mede, em vez disso, o custo de cada efeito e de cada voz (item 6.8): cada
//! efeito sozinho contra o mesmo som sem ele, e cada motor com 1 e com 12 vozes. Não entra no
//! build\Testar-KV.ps1 (leva uns 30 minutos; KV_BENCH_SEG=n muda os segundos de cada medida).
//! KV_NUCLEOS=1 mede num núcleo só (como antes da 0.18.0); sem ele usa os núcleos extras.
//! KV_NUCLEOS_FIXOS=1 prende cada núcleo extra num núcleo físico diferente (só no Windows).
//! `kv-bench simd [vozes|motores|efeitos] [filtro]` simula SIMD: vozes do synth calculadas juntas (4 ou
//! 8 por vez), nos 23 motores e nos 3 modos da SOBREAMOSTRAGEM, e as contas dos efeitos, contra o
//! jeito como o KV Stage toca: tempo e diferença no som. KV_SIMD=4|8 (e KV_SIMD_RAPIDO=1) liga a
//! mesma simulação em qualquer outro cenário. Cada linha se repete até ficar firme e traz a margem medida (o
//! método está em `src/medida.rs`); KV_BENCH_CSV=arquivo grava a tabela, KV_BENCH_VOLTAS=n muda o limite de voltas.
//! Cada linha traz também o tempo por bloco (mediana, 99% dos blocos e o pior, em % da duração do
//! bloco): o que estala é o bloco que passa de 100%, mesmo com a média baixa. E a velocidade do processador
//! naquele momento: quando ele esquenta, ela cai e a mesma conta gasta mais do bloco.
use kv_nord::{efeitos_sim, engine::*, medida::{self, Pisos}};
use std::path::Path;
use std::time::Instant;
fn idx(name: &str) -> usize {
    (0..NUM_PARAMS).find(|&i| param_info(i).map(|p| p.0 == name).unwrap_or(false)).unwrap_or_else(|| panic!("{name}"))
}
fn run(label: &str, setup: &dyn Fn(&KvEngine), notes: usize) { run_cfg(label, setup, notes, 48_000, 256) }
fn run_cfg(label: &str, setup: &dyn Fn(&KvEngine), notes: usize, sr: usize, bloco: usize) {
    // KV_BENCH_FILTRO=texto: só os cenários cujo nome tem o texto
    if let Ok(f) = std::env::var("KV_BENCH_FILTRO") {
        if !label.contains(&f) { return; }
    }
    let ([pct, mediana, p99, pior], ghz) = medir(setup, notes, sr, bloco, 20);
    println!("{label:55} {pct:5.1}% do tempo real (100% = o motor gastou o tempo todo); por bloco: mediana {mediana:.1}%, 99% {p99:.1}%, pior {pior:.1}%; processador a {ghz:.2} GHz");
}
// a medida, com qualquer taxa e tamanho de bloco (o PC toca a 48 kHz com blocos de 480);
// devolve a % do tempo real e, por bloco, a mediana, os 99% e o pior (em % da duração do bloco).
// A segunda parte é a velocidade média do processador, medida durante o cenário (fora do tempo contado).
// `seg_padrao` vale quando KV_BENCH_SEG não está definido.
fn medir(setup: &dyn Fn(&KvEngine), notes: usize, sr: usize, bloco: usize, seg_padrao: usize) -> ([f64; 4], f64) {
    let mut e = KvEngine::new(sr as f32);
    e.simd_do_ambiente();
    setup(&e);
    // KV_REALISMO=0 a 1: mede com o REALISMO ligado
    if let Some(v) = std::env::var("KV_REALISMO").ok().and_then(|v| v.parse().ok()) { e.set_param(idx("Realism"), v); }
    // acordes grandes segurados (notas espalhadas), como tocar com pedal
    let keys: Vec<u8> = (0..notes).map(|i| 36 + (i as u8 * 5) % 60).collect();
    // KV_BENCH_SEG=n: segundos de áudio por cenário (padrão 20; menos para medir com o callgrind)
    let secs: usize = std::env::var("KV_BENCH_SEG").ok().and_then(|v| v.parse().ok()).unwrap_or(seg_padrao);
    let total = secs * sr;
    let (mut l, mut r) = (vec![0f32; bloco], vec![0f32; bloco]);
    // aquece (carrega coisas, wavetables etc.)
    for _ in 0..(200 * 256 / bloco).max(1) { e.render_add(&mut l, &mut r); }
    // tempo de cada bloco (para o pior bloco e o percentil 99: é o bloco lento que estala)
    let mut tempos: Vec<f64> = Vec::with_capacity(total / bloco + 1);
    // a velocidade do processador, 10 vezes por segundo de som
    let (mut ghz, mut fora, mut conferir) = (Vec::with_capacity(10 * secs + 1), 0.0, 0);
    let t = Instant::now();
    let mut c = 0;
    let mut k = 0;
    let mut trocou = false;
    while c < total {
        // uma nota a cada 4 s (com 48 kHz e blocos de 256 é o mesmo de antes) e, na metade, todas juntas
        if k < keys.len() && c >= k * 4 * sr { e.note_on(keys[k], 100); k += 1; }
        if !trocou && c >= total / 2 { trocou = true; for &n in &keys { e.note_off(n); } for &n in &keys { e.note_on(n, 110); } }
        l.fill(0.0); r.fill(0.0);
        let tb = Instant::now();
        e.render_add(&mut l, &mut r);
        tempos.push(tb.elapsed().as_secs_f64());
        if c >= conferir {
            let i = Instant::now();
            ghz.push(medida::ghz());
            fora += i.elapsed().as_secs_f64();
            conferir += sr / 10;
        }
        c += bloco;
    }
    let el = t.elapsed().as_secs_f64() - fora;
    // por bloco, em % da duração do bloco: mediana, 99% dos blocos e o pior
    let dur = bloco as f64 / sr as f64;
    tempos.sort_by(|a, b| a.total_cmp(b));
    let pc = |q: f64| 100.0 * tempos[((tempos.len() - 1) as f64 * q) as usize] / dur;
    ([100.0 * el / secs as f64, pc(0.5), pc(0.99), pc(1.0)], medida::mediana(&ghz))
}

/// `kv-bench ficha`: custo de cada efeito (sozinho, na cadeia do synth e no master) e de cada voz.
/// Cada medida é feita 3 vezes e fica a menor (a que sofreu menos com o resto do computador).
fn ficha() {
    let on = |e: &KvEngine, n: &str, v: f32| e.set_param(idx(n), v);
    let m3 = |setup: &dyn Fn(&KvEngine), notas: usize| (0..3).map(|_| medir(setup, notas, 48_000, 480, 5).0[0]).fold(f64::MAX, f64::min);
    // base: só o synth analógico, 8 notas, sem nenhum efeito, sem CALOR, sem sobreamostragem
    let base = |e: &KvEngine| {
        on(e, "PianoOn", 0.0); on(e, "OrganOn", 0.0); on(e, "SynthOn", 1.0);
        on(e, "SynthWarmth", 0.0); on(e, "MasterWarmth", 0.0); on(e, "OversampleMode", 0.0);
    };
    println!("FICHA DE CPU (48 kHz, bloco 480; custo = efeito - base, medidos alternando, a menor de 4 de cada)");
    println!("os números da nuvem valem para comparar um efeito com outro; no PC eles ficam ~1,2x maiores");
    let b = m3(&base, 8);
    println!("{:55} {b:5.2}%", "BASE: synth analógico, 8 notas, sem efeitos");
    // a base é medida de novo junto de cada efeito, alternando (base, efeito) 4 vezes: a nuvem
    // muda de velocidade de um minuto para outro, e assim a diferença sai do mesmo momento
    // KV_BENCH_FILTRO=texto: só as linhas cujo nome tem o texto (ex.: "VOZ synth")
    let fora = |nome: &str| std::env::var("KV_BENCH_FILTRO").is_ok_and(|f| !nome.contains(&f));
    let linha = |nome: String, setup: &dyn Fn(&KvEngine)| {
        if fora(&nome) { return; }
        let (mut mb, mut mv) = (f64::MAX, f64::MAX);
        for _ in 0..4 {
            mb = mb.min(medir(&base, 8, 48_000, 480, 4).0[0]);
            mv = mv.min(medir(&|e: &KvEngine| { base(e); setup(e); }, 8, 48_000, 480, 4).0[0]);
        }
        println!("{nome:55} {mv:5.2}%   custo {:+5.2}", mv - mb);
    };
    let mods1 = ["Tremolo", "AutoPan", "RingMod", "Wah", "AutoWah", "Pump", "Suitcase"];
    let mods2 = ["Chorus", "Flanger", "Phaser", "Vibe", "Spin", "Ensemble", "Detune"];
    let amps = ["Small", "JC", "Twin", "ToRotary", "LP", "HP"];
    let revs = ["Booth", "Room", "Stage", "Spring", "Hall", "Cathedral"];
    let calor = ["normal", "char 1", "char 2"];
    for (t, n) in mods1.iter().enumerate() { linha(format!("EFEITO synth MOD1 {n}"), &|e| { on(e, "SynthMod1On", 1.0); on(e, "SynthMod1Type", t as f32); }); }
    for (t, n) in mods2.iter().enumerate() { linha(format!("EFEITO synth MOD2 {n}"), &|e| { on(e, "SynthMod2On", 1.0); on(e, "SynthMod2Type", t as f32); }); }
    for (t, n) in amps.iter().enumerate() { linha(format!("EFEITO synth AMP {n}"), &|e| { on(e, "SynthAmpOn", 1.0); on(e, "SynthAmpType", t as f32); }); }
    linha("EFEITO synth COMPRESSOR".into(), &|e| on(e, "SynthCompOn", 1.0));
    linha("EFEITO synth DELAY".into(), &|e| on(e, "SynthDelayOn", 1.0));
    linha("EFEITO synth DELAY ping-pong".into(), &|e| { on(e, "SynthDelayOn", 1.0); on(e, "SynthDelayPingPong", 1.0); });
    for (t, n) in revs.iter().enumerate() { linha(format!("EFEITO synth REVERB {n}"), &|e| { on(e, "SynthReverbOn", 1.0); on(e, "SynthReverbType", t as f32); }); }
    linha("EFEITO synth RIG (pré, amp, mic)".into(), &|e| { on(e, "SynthRigOn", 1.0); on(e, "SynthRigPreType", 5.0); on(e, "SynthRigAmpType", 2.0); on(e, "SynthRigMicType", 1.0); });
    linha("EFEITO synth RIG com IR de gabinete (fábrica)".into(), &|e| { on(e, "SynthRigOn", 1.0); on(e, "SynthRigCabIR", 1.0); });
    for (t, n) in calor.iter().enumerate() { linha(format!("EFEITO synth CALOR {n}"), &|e| { on(e, "SynthWarmth", 0.5); on(e, "SynthWarmthChar", t as f32); }); }
    linha("EFEITO master CALOR".into(), &|e| on(e, "MasterWarmth", 0.25));
    linha("EFEITO master FITA".into(), &|e| on(e, "TapeOn", 1.0));
    linha("EFEITO master REVERB Hall".into(), &|e| { on(e, "MasterReverbOn", 1.0); on(e, "MasterReverbType", 4.0); });
    linha("EFEITO VOCODER 20 bandas".into(), &|e| { on(e, "VocOn", 1.0); on(e, "VocBands", 20.0); });
    linha("SOBREAMOSTRAGEM econômica (sem efeitos)".into(), &|e| on(e, "OversampleMode", 1.0));
    linha("SOBREAMOSTRAGEM máxima (sem efeitos)".into(), &|e| on(e, "OversampleMode", 2.0));
    println!();
    println!("CUSTO POR VOZ (sem efeitos): (12 vozes - 1 voz) / 11");
    let voz = |nome: String, setup: &dyn Fn(&KvEngine)| {
        if fora(&nome) { return; }
        let s = |e: &KvEngine| { base(e); setup(e); };
        let (um, doze) = (m3(&s, 1), m3(&s, 12));
        println!("{nome:55} 1 voz {um:5.2}%  12 vozes {doze:5.2}%  por voz {:5.3}", (doze - um) / 11.0);
    };
    for (m, n) in ["ANALOG", "WAVETABLE", "FM 2 op", "FM-X", "PHASE DIST", "ADITIVO", "GRANULAR", "FÍSICO", "FM 4 op", "RING/AM", "DCO", "PPG", "VETOR", "LA", "iPD", "ENSEMBLE",
        "FORMANTES", "BANCO DE FILTROS", "ACOPLADOS", "RUÍDO", "RESSÍNTESE", "VCO SUB", "VPM"].iter().enumerate() {
        voz(format!("VOZ synth {m:2} {n}"), &|e| { on(e, "OscMode", m as f32); on(e, "OscCtrl", 0.5); });
    }
    voz("VOZ synth ANALOG, unison máximo".into(), &|e| on(e, "Unison", 3.0));
    voz("VOZ synth ANALOG, máxima".into(), &|e| on(e, "OversampleMode", 2.0));
    let so = |e: &KvEngine, p: bool, o: bool| { on(e, "SynthOn", 0.0); on(e, "PianoOn", p as u8 as f32); on(e, "OrganOn", o as u8 as f32); on(e, "PianoWarmth", 0.0); on(e, "OrganWarmth", 0.0); };
    for (m, n) in [(1, "Rhodes Mk1"), (2, "Rhodes Suitcase"), (3, "Wurlitzer"), (4, "Clavinet"), (5, "CP-70"), (6, "CP-80"), (7, "Pianet T"), (8, "Piano de cauda"), (9, "Piano de armário"), (10, "RMI Electra-Piano"), (11, "Yamaha CP-30"), (12, "Roland EP-30")] {
        voz(format!("VOZ piano {n} (modelado)"), &|e| { so(e, true, false); on(e, "PianoModel", m as f32); });
    }
    // Acústicos 3: piano velho, tampa a meio, microfone da plateia e um temperamento
    voz("VOZ piano de cauda velho, tampa a meio, plateia".into(), &|e| {
        so(e, true, false);
        on(e, "PianoModel", 8.0);
        on(e, "PianoAge", 1.0);
        on(e, "PianoLid", 0.5);
        on(e, "PianoMicPos", 1.0);
        on(e, "PianoTemper", 1.0);
    });
    for (m, n) in ["B3", "Vox", "Farfisa", "Pipe 1", "Pipe 2"].iter().enumerate() {
        voz(format!("VOZ órgão {n} (com Leslie)"), &|e| { so(e, false, true); on(e, "OrganModel", m as f32); });
    }
}

/// Motores do synth na ordem do OscMode.
const MOTORES: [&str; 23] = [
    "ANALOG", "WAVETABLE", "FM 2 op", "FM-X", "PHASE DIST", "ADITIVO", "GRANULAR", "FÍSICO", "FM 4 op", "RING/AM", "DCO",
    "PPG", "VETOR", "LA", "iPD", "ENSEMBLE", "FORMANTES", "BANCO FILTROS", "ACOPLADOS", "RUÍDO", "RESSÍNTESE", "VCO SUB", "VPM",
];

/// O que uma passada devolve: o tempo de cada bloco, em % da duração do trecho inteiro, e o som.
type Passada = (Vec<f64>, Vec<f32>);

/// Uma linha do `kv-bench simd`: o que tocar e o que já foi medido.
struct Linha<'a> {
    grupo: String,
    nome: String,
    /// alguma conta dela é feita em SIMD (as outras só têm "1 por vez")
    coberta: bool,
    toca: Box<dyn Fn(u8, bool) -> Passada + 'a>,
    /// 1, 4 e 8 por vez e rápido
    pisos: [Pisos; 4],
    /// maior diferença no som contra "1 por vez": 4/8 e rápido
    dif: [f64; 2],
    passadas: usize,
    /// velocidade do processador em cada passada
    ghz: Vec<f64>,
}

impl Linha<'_> {
    fn custo(&self, k: usize) -> f64 { self.pisos[k].custo() }
    /// quanto a coluna `k` gasta a menos que "1 por vez", em %
    fn ganho(&self, k: usize) -> f64 { 100.0 * (1.0 - self.custo(k) / self.custo(0)) }
    /// margem da diferença, em pontos: a pior entre 4, 8 e rápido
    fn margem(&self) -> f64 {
        (1..4).filter(|&k| !self.custo(k).is_nan()).map(|k| self.pisos[k].margem_da_diferenca(&self.pisos[0])).fold(0.0, f64::max)
    }
    /// as duas metades concordam: 3% no custo e 1,5 ponto em cada diferença
    fn pronta(&self) -> bool { self.pisos[0].margem() <= 3.0 && self.margem() <= 1.5 }

    /// Uma volta: duas passadas de cada variante, em ordem trocada.
    fn volta(&mut self, volta: usize, oito: bool) {
        let todas: &[(usize, u8, bool)] = if oito { &[(0, 0, false), (1, 4, false), (2, 8, false), (3, 8, true)] } else { &[(0, 0, false), (1, 4, false), (3, 4, true)] };
        let variantes = if self.coberta { todas } else { &todas[..1] };
        for _ in 0..2 {
            let mut sons: [Vec<f32>; 4] = Default::default();
            for v in medida::ordem(variantes.len(), self.passadas) {
                let (k, simd, rapido) = variantes[v];
                let g = medida::ghz();
                let (tempos, som) = (self.toca)(simd, rapido);
                self.ghz.push(0.5 * (g + medida::ghz()));
                // metades por volta, e não por passada: assim cada uma tem os seus momentos da medida
                self.pisos[k].junta(volta, &tempos);
                sons[k] = som;
            }
            // o som é sempre o mesmo: basta conferir uma vez
            if self.passadas == 0 {
                for (k, _, rapido) in variantes.iter().skip(1) {
                    let pico = sons[0].iter().zip(&sons[*k]).fold(0f64, |p, (a, b)| p.max((*a as f64 - *b as f64).abs()));
                    let d = &mut self.dif[*rapido as usize];
                    *d = d.max(pico);
                }
            }
            self.passadas += 1;
        }
    }

    fn mostra(&self) {
        if !self.coberta {
            return println!("{:42} {:7.2}  fica como é (quase tudo depende da amostra anterior)", self.nome, self.custo(0));
        }
        let col = |k: usize| if self.custo(k).is_nan() { format!("{:>14}", "-") } else { format!("{:6.2} ({:+4.0}%)", self.custo(k), -self.ganho(k)) };
        let som = |d: f64| if d == 0.0 { "igual".to_string() } else { format!("{:.0} dBFS", 20.0 * d.log10()) };
        println!("{:42} {:7.2} {:>14} {:>14} {:>14}  {:>9} {:>9}  ±{:4.1}{} {:4}      {:.1}", self.nome, self.custo(0), col(1), col(2), col(3), som(self.dif[0]), som(self.dif[1]),
            self.margem(), if self.margem() > FIRME { "?" } else { " " }, self.passadas, medida::mediana(&self.ghz));
    }
}

/// Põe uma linha na lista, se o nome tem o texto do filtro.
fn poe<'a>(linhas: &std::cell::RefCell<Vec<Linha<'a>>>, filtro: &str, grupo: &str, nome: &str, coberta: bool, toca: Box<dyn Fn(u8, bool) -> Passada + 'a>) {
    if nome.contains(filtro) {
        linhas.borrow_mut().push(Linha { grupo: grupo.into(), nome: nome.into(), coberta, toca, pisos: Default::default(), dif: [0.0; 2], passadas: 0, ghz: Vec::new() });
    }
}

/// Margem acima disto (em pontos) sai com "?": o número não está firme.
const FIRME: f64 = 3.0;

/// Mede todas as linhas em voltas: cada volta passa pela lista inteira, então as medidas de uma linha ficam
/// espalhadas no tempo e um minuto ruim do computador não estraga nenhuma. Depois de 4 voltas só repetem as
/// que ainda não estão firmes.
fn mede(linhas: &mut [Linha], oito: bool, max: usize) {
    use std::io::{IsTerminal, Write};
    let tela = std::io::stderr().is_terminal();
    for volta in 0..max {
        let faltam: Vec<usize> = (0..linhas.len()).filter(|&i| volta < 4 || !linhas[i].pronta()).collect();
        if faltam.is_empty() { break; }
        for (n, &i) in faltam.iter().enumerate() {
            if tela { eprint!("\rvolta {} (no máximo {max}): {} de {} linhas   ", volta + 1, n + 1, faltam.len()); let _ = std::io::stderr().flush(); }
            linhas[i].volta(volta, oito);
        }
    }
    if tela { eprint!("\r{:60}\r", ""); }
}

fn resumo(linhas: &[Linha], oito: bool) {
    println!("\nRESUMO");
    let col = if oito { 2 } else { 1 };
    let mut m: Vec<&Linha> = linhas.iter().filter(|l| l.grupo.starts_with("MOTORES")).collect();
    if m.len() >= 6 {
        m.sort_by(|a, b| a.ganho(col).total_cmp(&b.ganho(col)));
        let lista = |l: &[&Linha]| l.iter().map(|l| format!("{} {:.0}%", l.nome, l.ganho(col))).collect::<Vec<_>>().join("; ");
        let meio = |k: usize| medida::mediana(&m.iter().map(|l| l.ganho(k)).collect::<Vec<_>>());
        println!("motores, quanto gastam a menos com {} por vez: {:.0}% no meio (com 4: {:.0}%; rápido: {:.0}%)", if oito { 8 } else { 4 }, meio(col), meio(1), meio(3));
        println!("  menor ganho: {}", lista(&m[..3]));
        println!("  maior ganho: {}", lista(&m[m.len() - 3..]));
    }
    let c: Vec<&Linha> = linhas.iter().filter(|l| l.coberta).collect();
    let moles: Vec<&str> = c.iter().filter(|l| l.margem() > FIRME).map(|l| l.nome.as_str()).collect();
    println!("linhas firmes (margem de até {FIRME:.0} pontos): {} de {}; margem no meio: {:.1} ponto", c.len() - moles.len(), c.len(), medida::mediana(&c.iter().map(|l| l.margem()).collect::<Vec<_>>()));
    if !moles.is_empty() { println!("  com \"?\", meça de novo com o PC mais livre: {}", moles.join("; ")); }
}

/// Uma tabela que o Excel abre (ponto e vírgula entre as colunas, vírgula nos números).
fn csv(linhas: &[Linha], outros: f64) -> String {
    let n = |v: f64| if v.is_finite() { format!("{v:.3}").replace('.', ",") } else { String::new() };
    let mut t = String::from("\u{feff}parte;linha;1 por vez;4 por vez;8 por vez;rápido;margem 1 (%);margem 4 (pontos);margem 8 (pontos);margem rápido (pontos);passadas;GHz (meio);GHz (menor);GHz (maior);outros programas (%);versão\r\n");
    for l in linhas {
        let nums: Vec<String> = (0..4).map(|k| n(l.custo(k))).chain((0..4).map(|k| n(if k == 0 { l.pisos[0].margem() } else { l.pisos[k].margem_da_diferenca(&l.pisos[0]) }))).collect();
        let (menor, maior) = (l.ghz.iter().copied().fold(f64::NAN, f64::min), l.ghz.iter().copied().fold(f64::NAN, f64::max));
        t += &format!("{};{};{};{};{};{};{};{};{}\r\n", l.grupo, l.nome, nums.join(";"), l.passadas, n(medida::mediana(&l.ghz)), n(menor), n(maior), n(outros), kv_nord::versao::text());
    }
    t
}

/// `kv-bench simd [vozes|motores|efeitos] [filtro]`: simulação de vozes (e contas dos efeitos) juntas.
fn simd() {
    // num núcleo só: aqui interessa o trabalho total, não a divisão entre núcleos
    if std::env::var_os("KV_NUCLEOS").is_none() { std::env::set_var("KV_NUCLEOS", "1"); }
    let parte = std::env::args().nth(2).unwrap_or_default();
    let filt = std::env::args().nth(3).unwrap_or_default();
    // décimos de segundo de som medidos em cada passada
    let seg: usize = std::env::var("KV_BENCH_SEG").ok().and_then(|v| v.parse().ok()).unwrap_or(1);
    // KV_BENCH_NOTAS (só em "motores") e KV_BENCH_BLOCO: quantas notas e o tamanho do bloco
    let num = |n: &str, padrao: usize| std::env::var(n).ok().and_then(|v| v.parse().ok()).unwrap_or(padrao);
    let (notas, bloco) = (num("KV_BENCH_NOTAS", 12), num("KV_BENCH_BLOCO", 480).clamp(1, 4_800));
    let on = |e: &KvEngine, n: &str, v: f32| e.set_param(idx(n), v);
    let synth = |e: &KvEngine| {
        on(e, "PianoOn", 0.0); on(e, "OrganOn", 0.0); on(e, "SynthOn", 1.0);
        on(e, "SynthWarmth", 0.0); on(e, "MasterWarmth", 0.0); on(e, "OversampleMode", 0.0);
        on(e, "SynthPolyphony", 16.0); on(e, "Cutoff", 3000.0); on(e, "Resonance", 0.4);
    };
    // as 4 camadas do synth, com unison máximo
    let camadas = |e: &KvEngine| {
        on(e, "Unison", 3.0);
        for n in ["SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn"] { on(e, n, 1.0); }
        for n in ["SynBUnison", "SynCUnison", "SynDUnison"] { on(e, n, 3.0); }
    };
    // todas as notas soando do começo ao fim
    let toca = |setup: &dyn Fn(&KvEngine), notas: usize, decimos: usize, vozes: u8, rapido: bool| {
        let mut e = KvEngine::new(48_000.0);
        e.set_simd(vozes);
        e.set_simd_rapido(rapido);
        setup(&e);
        let (mut l, mut r) = (vec![0f32; bloco], vec![0f32; bloco]);
        for _ in 0..14_400 / bloco { e.render_add(&mut l, &mut r); }
        for i in 0..notas { e.note_on(36 + (i as u8 * 5) % 60, 100); }
        let mut som = Vec::with_capacity(decimos * 9_600);
        let blocos = decimos * 4_800 / bloco;
        let mut tempos = Vec::with_capacity(blocos);
        for _ in 0..blocos {
            l.fill(0.0); r.fill(0.0);
            let i = Instant::now();
            e.render_add(&mut l, &mut r);
            tempos.push(1000.0 * i.elapsed().as_secs_f64() / decimos as f64);
            som.extend_from_slice(&l); som.extend_from_slice(&r);
        }
        (tempos, som)
    };
    let oito = KvEngine::new(48_000.0).set_simd(8) == 8;
    let alta = medida::prioridade();
    println!("SIMD: vozes juntas contra uma por vez (48 kHz, bloco {bloco}, % de um núcleo, soma do menor tempo de cada bloco)");
    println!("{}{}", kv_nord::versao::text(), if alta { "; prioridade alta" } else { "" });
    if let Some(a) = medida::uso() {
        std::thread::sleep(std::time::Duration::from_secs(1));
        if let Some(d) = medida::uso() {
            let x = d.dos_outros(&a);
            println!("antes de começar, os outros programas usam {x:.0}% do processador{}", if x > 10.0 { " (feche o navegador para números mais firmes)" } else { "" });
        }
    }
    println!("processador com AVX2 (8 por vez): {}; ferramenta compilada {}", if oito { "sim" } else { "não, só 4 por vez" }, if cfg!(target_feature = "avx2") { "para AVX2" } else { "comum" });
    println!("\"rápido\": 8 por vez e seno, exponencial etc. por polinômio (o som muda um pouco; a diferença é o maior pico)");
    println!("\"margem\": quanto duas metades das passadas, contadas em separado, discordam na diferença (pontos; \"?\" = não ficou firme)");
    let [el, er] = efeitos_sim::entrada(48_000.0, 48_000 * seg);
    let linhas = std::cell::RefCell::new(Vec::<Linha>::new());
    if parte.is_empty() || parte == "vozes" {
        let mut casos: Vec<(String, Box<dyn Fn(&KvEngine) + '_>, usize)> = Vec::new();
        for n in [1, 4, 8, 12, 16] { casos.push((format!("ANALOG SAW, filtro LP24, {n} nota(s)"), Box::new(synth), n)); }
        casos.push(("ANALOG SAW, unison máximo, 12 notas".into(), Box::new(|e| { synth(e); on(e, "Unison", 3.0); }), 12));
        casos.push(("ANALOG SUPER SAW, 12 notas".into(), Box::new(|e| { synth(e); on(e, "Waveform", 1.0); on(e, "OscCtrl", 0.5); }), 12));
        casos.push(("ANALOG SAW, filtro escada, 12 notas".into(), Box::new(|e| { synth(e); on(e, "FilterType", 2.0); }), 12));
        casos.push(("4 camadas do synth, unison máximo, 12".into(), Box::new(|e| { synth(e); camadas(e); }), 12));
        for (nome, setup, notas) in casos {
            let toca = &toca;
            poe(&linhas, &filt, "VOZES (sobreamostragem desligada)", &nome, true, Box::new(move |v, q| toca(&*setup, notas, 5 * seg, v, q)));
        }
    }
    if parte.is_empty() || parte == "motores" {
        let grupo = format!("MOTORES ({notas} nota(s), filtro LP24)");
        for (m, motor) in MOTORES.iter().enumerate() {
            for (os, modo) in ["desligada", "econômica", "máxima"].iter().enumerate() {
                let (toca, synth, on) = (&toca, &synth, &on);
                let setup = move |e: &KvEngine| { synth(e); on(e, "OscMode", m as f32); on(e, "OversampleMode", os as f32); };
                poe(&linhas, &filt, &grupo, &format!("{motor}, {modo}"), true, Box::new(move |v, q| toca(&setup, notas, 3 * seg, v, q)));
            }
        }
    }
    if parte.is_empty() || parte == "tudo" {
        for (os, modo) in ["desligada", "econômica", "máxima"].iter().enumerate() {
            let todos = move |e: &KvEngine| {
                for p in ["Piano", "Synth", "Organ", "Master"] {
                    for f in ["Mod1On", "Mod2On", "AmpOn", "CompOn", "DelayOn", "ReverbOn"] { on(e, &format!("{p}{f}"), 1.0); }
                }
                for p in ["Piano", "Synth", "Organ"] {
                    on(e, &format!("{p}RigOn"), 1.0); on(e, &format!("{p}RigPreType"), 5.0);
                    on(e, &format!("{p}RigAmpType"), 2.0); on(e, &format!("{p}RigMicType"), 1.0);
                }
                on(e, "TapeOn", 1.0); on(e, "OversampleMode", os as f32);
            };
            let nomes = [format!("só o synth A-D e os efeitos, {modo}"), format!("piano, órgão, synth A-D e efeitos, {modo}")];
            for (k, nome) in nomes.iter().enumerate() {
                let (toca, synth) = (&toca, &synth);
                let setup = move |e: &KvEngine| {
                    synth(e); camadas(e); todos(e);
                    if k == 1 { on(e, "PianoOn", 1.0); on(e, "PianoModel", 1.0); on(e, "OrganOn", 1.0); }
                };
                poe(&linhas, &filt, "TUDO LIGADO (12 notas)", nome, true, Box::new(move |v, q| toca(&setup, 12, 5 * seg, v, q)));
            }
        }
    }
    if parte.is_empty() || parte == "efeitos" {
        for e in &efeitos_sim::EFEITOS {
            let (el, er) = (&el, &er);
            poe(&linhas, &filt, "EFEITOS (custo igual nos 3 modos)", e.nome, e.coberto, Box::new(move |v, q| {
                let mut f = e.novo(48_000.0, v, q);
                let (mut l, mut r) = (el.clone(), er.clone());
                // 5 blocos por medida: um efeito leve gasta poucos µs num bloco só
                let mut tempos = Vec::with_capacity(20 * seg);
                for (l, r) in l.chunks_mut(2_400).zip(r.chunks_mut(2_400)) {
                    let i = Instant::now();
                    for (a, b) in l.chunks_mut(480).zip(r.chunks_mut(480)) { f(a, b); }
                    tempos.push(100.0 * i.elapsed().as_secs_f64() / seg as f64);
                }
                l.extend_from_slice(&r);
                (tempos, l)
            }));
        }
    }
    let mut linhas = linhas.take();
    if linhas.is_empty() { return println!("nenhuma linha tem \"{filt}\" no nome"); }
    let (antes, inicio) = (medida::uso(), Instant::now());
    mede(&mut linhas, oito, num("KV_BENCH_VOLTAS", 10).max(2));
    let outros = match (antes, medida::uso()) { (Some(a), Some(b)) => b.dos_outros(&a), _ => f64::NAN };
    let mut grupo = "";
    for l in &linhas {
        if l.grupo != grupo {
            grupo = &l.grupo;
            println!("\n{grupo:42} {:>7} {:>14} {:>14} {:>14}  {:>9} {:>9}  margem  passadas  GHz", "1", "4", "8", "rápido", "som 4/8", "rápido");
        }
        l.mostra();
    }
    resumo(&linhas, oito);
    let mut g: Vec<f64> = linhas.iter().flat_map(|l| l.ghz.iter().copied()).filter(|g| g.is_finite()).collect();
    g.sort_by(f64::total_cmp);
    if !g.is_empty() {
        // 5% e 95%: sem as poucas leituras em que o computador interrompeu
        let q = |x: f64| g[((g.len() - 1) as f64 * x) as usize];
        println!("velocidade do processador: {:.1} GHz no meio, de {:.1} a {:.1} (cai com o calor e o limite de energia)", q(0.5), q(0.05), q(0.95));
    }
    println!("durou {:.0} s, com os outros programas usando {outros:.0}% do processador", inicio.elapsed().as_secs_f64());
    if let Ok(arquivo) = std::env::var("KV_BENCH_CSV") {
        match std::fs::write(&arquivo, csv(&linhas, outros)) {
            Ok(()) => println!("tabela gravada em {arquivo}"),
            Err(e) => println!("não deu para gravar {arquivo}: {e}"),
        }
    }
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("simd") {
        return simd();
    }
    if std::env::args().nth(1).as_deref() == Some("ficha") {
        return ficha();
    }
    let ep = std::env::args().nth(1);
    let on = |e: &KvEngine, n: &str, v: f32| e.set_param(idx(n), v);
    let all_fx = |e: &KvEngine| {
        for p in ["Piano", "Synth", "Organ", "Master"] {
            for f in ["Mod1On", "Mod2On", "AmpOn", "CompOn", "DelayOn", "ReverbOn"] { on(e, &format!("{p}{f}"), 1.0); }
        }
    };
    let rigs = |e: &KvEngine| {
        for p in ["Piano", "Synth", "Organ"] {
            on(e, &format!("{p}RigOn"), 1.0); on(e, &format!("{p}RigPreType"), 5.0);
            on(e, &format!("{p}RigAmpType"), 2.0); on(e, &format!("{p}RigMicType"), 1.0); on(e, &format!("{p}RigMicPos"), 0.6);
        }
    };
    let sec = |e: &KvEngine, p: bool, s: bool, o: bool| { on(e, "PianoOn", p as u8 as f32); on(e, "SynthOn", s as u8 as f32); on(e, "OrganOn", o as u8 as f32); };
    let load_ep = |e: &KvEngine| {
        if let Some(f) = &ep {
            on(e, "PianoModel", 2.0);
            e.load_piano(Path::new(&format!("EP2|{f}")));
            while e.ep_rec_status(1) != 2 && e.ep_rec_status(1) != -1 { std::thread::sleep(std::time::Duration::from_millis(50)); }
        } else { on(e, "PianoModel", 1.0); }
    };
    run("Piano elétrico (gravação), sem efeitos", &|e| { sec(e, true, false, false); load_ep(e); }, 10);
    run("Synth analógico, unison máximo", &|e| { sec(e, false, true, false); on(e, "Unison", 3.0); }, 10);
    run("Órgão B3 + Leslie", &|e| { sec(e, false, false, true); }, 10);
    run("Piano + AMP + CALOR + 6 efeitos", &|e| { sec(e, true, false, false); load_ep(e); all_fx(e); rigs(e); }, 10);
    run("TUDO: 3 seções juntas + AMP nas 3 + todos efeitos", &|e| {
        sec(e, true, true, true); load_ep(e); on(e, "Unison", 3.0); all_fx(e); rigs(e);
    }, 10);
    run("Synth + VOCODER (vogais, 20 bandas)", &|e| { sec(e, false, true, false); on(e, "VocOn", 1.0); on(e, "VocBands", 20.0); }, 10);
    run("TUDO + VOCODER 20 bandas, POLIFONIA 16", &|e| {
        sec(e, true, true, true); load_ep(e); on(e, "Unison", 3.0); all_fx(e); rigs(e);
        on(e, "VocOn", 1.0); on(e, "VocBands", 20.0); on(e, "SynthPolyphony", 16.0);
    }, 16);
    run("TUDO + todas as camadas (piano B, synth B/C, órgão B)", &|e| {
        sec(e, true, true, true); load_ep(e); on(e, "Unison", 3.0); all_fx(e); rigs(e);
        for n in ["PianoLayerBOn", "SynthLayerBOn", "SynthLayerCOn", "OrganLayerBOn"] { on(e, n, 1.0); }
        on(e, "SynBUnison", 3.0); on(e, "SynCUnison", 3.0);
    }, 12);
    run("TUDO com 20 notas", &|e| {
        sec(e, true, true, true); load_ep(e); on(e, "Unison", 3.0); all_fx(e); rigs(e);
    }, 20);
    // IR de gabinete / Leslie: comparar com o mesmo cenário modelado
    let cab_ir = |e: &KvEngine, v: f32| { for p in ["Piano", "Synth", "Organ"] { on(e, &format!("{p}RigCabIR"), v); } };
    run("IR: piano + AMP com gabinete modelado", &|e| { sec(e, true, false, false); load_ep(e); rigs(e); }, 10);
    run("IR: piano + AMP com IR de gabinete (fábrica)", &|e| { sec(e, true, false, false); load_ep(e); rigs(e); cab_ir(e, 1.0); }, 10);
    run("IR: órgão B3 + Leslie modelada", &|e| { sec(e, false, false, true); }, 10);
    run("IR: órgão B3 + Leslie com IR (fábrica, 0,42 s)", &|e| { sec(e, false, false, true); on(e, "LeslieIR", 1.0); }, 10);
    run("IR: TUDO + IR nos 3 AMPs e na Leslie", &|e| {
        sec(e, true, true, true); load_ep(e); on(e, "Unison", 3.0); all_fx(e); rigs(e); cab_ir(e, 1.0); on(e, "LeslieIR", 1.0);
    }, 10);
    run("IR: TUDO modelado (mesmo cenário)", &|e| {
        sec(e, true, true, true); load_ep(e); on(e, "Unison", 3.0); all_fx(e); rigs(e);
    }, 10);
    // SOBREAMOSTRAGEM 4x (OversampleMode 1): mesmos cenários, para comparar o custo
    let os = |e: &KvEngine| on(e, "OversampleMode", 2.0);
    let eco = |e: &KvEngine| on(e, "OversampleMode", 1.0);
    run("OS: synth analógico + DRIVE, 12 vozes, econômica", &|e| { sec(e, false, true, false); on(e, "FilterDrive", 0.6); eco(e); }, 12);
    run("OS: synth FM 4 op, 12 vozes, econômica", &|e| { sec(e, false, true, false); on(e, "OscMode", 8.0); eco(e); }, 12);
    run("OS: TUDO + todas as camadas, econômica", &|e| {
        sec(e, true, true, true); load_ep(e); on(e, "Unison", 3.0); all_fx(e); rigs(e);
        for n in ["PianoLayerBOn", "SynthLayerBOn", "SynthLayerCOn", "OrganLayerBOn"] { on(e, n, 1.0); }
        on(e, "SynBUnison", 3.0); on(e, "SynCUnison", 3.0); eco(e);
    }, 12);
    run("OS: synth analógico, unison máximo, máxima", &|e| { sec(e, false, true, false); on(e, "Unison", 3.0); os(e); }, 10);
    run("OS: synth analógico + DRIVE, 12 vozes", &|e| { sec(e, false, true, false); on(e, "FilterDrive", 0.6); }, 12);
    run("OS: synth analógico + DRIVE, 12 vozes, máxima", &|e| { sec(e, false, true, false); on(e, "FilterDrive", 0.6); os(e); }, 12);
    run("OS: synth FM 4 op, 12 vozes", &|e| { sec(e, false, true, false); on(e, "OscMode", 8.0); }, 12);
    run("OS: synth FM 4 op, 12 vozes, máxima", &|e| { sec(e, false, true, false); on(e, "OscMode", 8.0); os(e); }, 12);
    // ficha por motor: custo de cada motor do synth com 12 vozes (sem efeitos)
    for (m, n) in ["ANALOG", "WAVETABLE", "FM 2 op", "FM-X", "PHASE DIST", "ADITIVO", "GRANULAR", "FÍSICO", "FM 4 op", "RING/AM", "DCO", "PPG", "VETOR", "LA", "iPD", "ENSEMBLE", "FORMANTES", "BANCO FILTROS", "ACOPLADOS", "RUÍDO", "RESSÍNTESE", "VCO SUB", "VPM"].iter().enumerate() {
        run(&format!("MOTOR {m:2} {n}, 12 vozes"), &|e| { sec(e, false, true, false); on(e, "OscMode", m as f32); on(e, "OscCtrl", 0.5); }, 12);
    }
    run("OS: synth FM-X 8 op, 12 vozes", &|e| { sec(e, false, true, false); on(e, "OscMode", 3.0); }, 12);
    run("OS: synth FM-X 8 op, 12 vozes, econômica", &|e| { sec(e, false, true, false); on(e, "OscMode", 3.0); eco(e); }, 12);
    run("OS: órgão B3 + Leslie, máxima", &|e| { sec(e, false, false, true); os(e); }, 10);
    run("OS: TUDO + todas as camadas, máxima", &|e| {
        sec(e, true, true, true); load_ep(e); on(e, "Unison", 3.0); all_fx(e); rigs(e);
        for n in ["PianoLayerBOn", "SynthLayerBOn", "SynthLayerCOn", "OrganLayerBOn"] { on(e, n, 1.0); }
        on(e, "SynBUnison", 3.0); on(e, "SynCUnison", 3.0); os(e);
    }, 12);
    // como no PC: as 4 camadas do synth (A-D) com unison máximo, todas as seções e efeitos, máxima;
    // e cada seção sozinha no mesmo cenário (o pior bloco depende da seção mais pesada)
    let full = |e: &KvEngine, p: bool, s: bool, o: bool| {
        sec(e, p, s, o); load_ep(e); on(e, "Unison", 3.0); all_fx(e); rigs(e);
        for n in ["PianoLayerBOn", "SynthLayerBOn", "SynthLayerCOn", "SynthLayerDOn", "OrganLayerBOn"] { on(e, n, 1.0); }
        for n in ["SynBUnison", "SynCUnison", "SynDUnison"] { on(e, n, 3.0); }
        os(e);
    };
    run("OS: TUDO + synth A-D, máxima", &|e| full(e, true, true, true), 12);
    run("OS: só piano (A+B), mesmo cenário, máxima", &|e| full(e, true, false, false), 12);
    run("OS: só synth (A-D), mesmo cenário, máxima", &|e| full(e, false, true, false), 12);
    run("OS: só órgão (A+B), mesmo cenário, máxima", &|e| full(e, false, false, true), 12);
    // acrescentados em 19/12/2026 (PR #52): como o PC toca (48 kHz, blocos de 480), outras taxas,
    // blocos pequenos e roubo de vozes
    let sobre = |e: &KvEngine, v: f32| on(e, "OversampleMode", v);
    run_cfg("PC: TUDO + synth A-D, máxima, bloco 480", &|e| full(e, true, true, true), 12, 48_000, 480);
    run_cfg("PC: TUDO + synth A-D, econômica, bloco 480", &|e| { full(e, true, true, true); sobre(e, 1.0); }, 12, 48_000, 480);
    run_cfg("PC: TUDO + synth A-D, desligada, bloco 480", &|e| { full(e, true, true, true); sobre(e, 0.0); }, 12, 48_000, 480);
    run_cfg("PC: TUDO + VOCODER 20 bandas, máxima, bloco 480", &|e| { full(e, true, true, true); on(e, "VocOn", 1.0); on(e, "VocBands", 20.0); }, 12, 48_000, 480);
    run_cfg("TAXA: TUDO + synth A-D, máxima, 44,1 kHz", &|e| full(e, true, true, true), 12, 44_100, 256);
    run_cfg("TAXA: TUDO + synth A-D, máxima, 96 kHz", &|e| full(e, true, true, true), 12, 96_000, 256);
    run_cfg("BLOCO: TUDO + synth A-D, máxima, bloco 64", &|e| full(e, true, true, true), 12, 48_000, 64);
    run_cfg("BLOCO: TUDO + synth A-D, máxima, bloco 128", &|e| full(e, true, true, true), 12, 48_000, 128);
    run("VOZES: synth analógico, 32 notas em 16 vozes (roubo)", &|e| { sec(e, false, true, false); on(e, "SynthPolyphony", 16.0); on(e, "Unison", 3.0); }, 32);
}
