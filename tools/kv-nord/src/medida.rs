//! Medida de CPU que aguenta um computador ocupado (navegador aberto, processador mudando de velocidade),
//! usada pelo `kv-bench simd` (o motor que toca não usa nada daqui).
//!
//! O som de um cenário é sempre o mesmo, então o bloco 17 faz a mesma conta em toda passada. Quando ele
//! demora mais numa delas, a culpa é do resto do computador. Por isso:
//! - cada bloco guarda o MENOR tempo que já fez, e o custo é a soma desses menores. Uma interrupção estraga um
//!   bloco de uma passada, e não a passada inteira;
//! - as variantes (1, 4 e 8 por vez, rápido) trocam de ordem a cada passada: a que vem depois não herda
//!   sempre o processador mais quente ou mais lento;
//! - as medidas de uma linha ficam espalhadas pela rodada inteira (em voltas pela lista), e não todas juntas;
//! - as passadas se dividem em duas metades, em voltas alternadas, que fazem a mesma conta em separado. O quanto
//!   elas discordam é a margem da linha: um número medido, e não um palpite;
//! - a linha repete até a margem ficar pequena ou até o limite de voltas.

/// Velocidade do núcleo agora, em GHz: cronometra uma fila de multiplicações em que cada uma espera a
/// anterior. Cada uma leva 3 ciclos nos Intel desde 2008 e nos AMD Zen, então o tempo dá a velocidade real
/// (a que cai com o calor), sem sensor nem permissão. Leva uns 40 µs; fica a melhor de 3 (NaN fora do x86-64).
pub fn ghz() -> f64 {
    #[cfg(target_arch = "x86_64")]
    {
        const VOLTAS: u64 = 256;
        let uma = || {
            let t = std::time::Instant::now();
            // SAFETY: só mexe nos registradores declarados
            unsafe {
                std::arch::asm!(
                    "2:",
                    "imul {x}, {x}", "imul {x}, {x}", "imul {x}, {x}", "imul {x}, {x}",
                    "imul {x}, {x}", "imul {x}, {x}", "imul {x}, {x}", "imul {x}, {x}",
                    "imul {x}, {x}", "imul {x}, {x}", "imul {x}, {x}", "imul {x}, {x}",
                    "imul {x}, {x}", "imul {x}, {x}", "imul {x}, {x}", "imul {x}, {x}",
                    "dec {n}",
                    "jnz 2b",
                    x = inout(reg) 3u64 => _,
                    n = inout(reg) VOLTAS => _,
                    options(nomem, nostack)
                );
            }
            t.elapsed().as_secs_f64()
        };
        let t = (0..3).map(|_| uma()).fold(f64::MAX, f64::min);
        (VOLTAS * 16 * 3) as f64 / t * 1e-9
    }
    #[cfg(not(target_arch = "x86_64"))]
    f64::NAN
}

/// Uma variante da mesma conta: o menor tempo de cada bloco, em cada metade das passadas.
#[derive(Default, Clone)]
pub struct Pisos {
    metade: [Vec<f64>; 2],
}

impl Pisos {
    /// Junta uma passada: `tempos` tem o tempo de cada bloco, sempre na mesma ordem.
    pub fn junta(&mut self, passada: usize, tempos: &[f64]) {
        let m = &mut self.metade[passada % 2];
        if m.is_empty() {
            m.extend_from_slice(tempos);
        } else {
            for (a, b) in m.iter_mut().zip(tempos) {
                *a = a.min(*b);
            }
        }
    }

    /// O custo: a soma do menor tempo de cada bloco, com todas as passadas.
    pub fn custo(&self) -> f64 {
        match (self.metade[0].is_empty(), self.metade[1].is_empty()) {
            (true, true) => f64::NAN,
            (false, true) => self.metade[0].iter().sum(),
            (true, false) => self.metade[1].iter().sum(),
            _ => self.metade[0].iter().zip(&self.metade[1]).map(|(a, b)| a.min(*b)).sum(),
        }
    }

    /// O custo de uma metade só.
    fn parte(&self, k: usize) -> f64 {
        self.metade[k].iter().sum()
    }

    /// Quanto as duas metades discordam no custo, em % (NaN com menos de duas passadas).
    pub fn margem(&self) -> f64 {
        if self.metade.iter().any(Vec::is_empty) {
            return f64::NAN;
        }
        let (a, b) = (self.parte(0), self.parte(1));
        100.0 * (a - b).abs() / a.min(b)
    }

    /// Quanto as duas metades discordam na diferença contra `base`, em pontos de %.
    pub fn margem_da_diferenca(&self, base: &Pisos) -> f64 {
        if self.metade.iter().chain(&base.metade).any(Vec::is_empty) {
            return f64::NAN;
        }
        100.0 * (self.parte(0) / base.parte(0) - self.parte(1) / base.parte(1)).abs()
    }
}

/// A ordem das `n` variantes na passada `p`: cada uma passa por todos os lugares, e a volta alterna.
pub fn ordem(n: usize, p: usize) -> Vec<usize> {
    let mut v: Vec<usize> = (0..n).map(|k| (k + p / 2) % n).collect();
    if p % 2 == 1 {
        v.reverse();
    }
    v
}

/// O valor do meio (NaN se vazio).
pub fn mediana(v: &[f64]) -> f64 {
    let mut v: Vec<f64> = v.iter().copied().filter(|x| x.is_finite()).collect();
    if v.is_empty() {
        return f64::NAN;
    }
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    if v.len() % 2 == 1 { v[m] } else { 0.5 * (v[m - 1] + v[m]) }
}

/// Tempos do computador inteiro, em segundos somados de todos os núcleos: (ocupado, total, deste programa).
#[derive(Clone, Copy)]
pub struct Uso {
    ocupado: f64,
    total: f64,
    nosso: f64,
}

impl Uso {
    /// % do processador inteiro que os OUTROS programas usaram desde `antes`.
    pub fn dos_outros(&self, antes: &Uso) -> f64 {
        let total = self.total - antes.total;
        if total <= 0.0 {
            return f64::NAN;
        }
        (100.0 * ((self.ocupado - antes.ocupado) - (self.nosso - antes.nosso)) / total).clamp(0.0, 100.0)
    }
}

#[cfg(windows)]
mod sistema {
    use super::Uso;
    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct FileTime {
        baixo: u32,
        alto: u32,
    }
    impl FileTime {
        fn seg(self) -> f64 {
            ((self.alto as u64) << 32 | self.baixo as u64) as f64 * 1e-7
        }
    }
    extern "system" {
        fn GetSystemTimes(parado: *mut FileTime, nucleo: *mut FileTime, usuario: *mut FileTime) -> i32;
        fn GetCurrentProcess() -> isize;
        fn GetProcessTimes(p: isize, criado: *mut FileTime, saiu: *mut FileTime, nucleo: *mut FileTime, usuario: *mut FileTime) -> i32;
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(t: isize, p: i32) -> i32;
    }
    pub fn uso() -> Option<Uso> {
        let z = FileTime::default();
        let (mut parado, mut nucleo, mut usuario) = (z, z, z);
        let (mut c, mut s, mut pn, mut pu) = (z, z, z, z);
        // SAFETY: todos os ponteiros são de variáveis locais vivas durante as chamadas
        let ok = unsafe { GetSystemTimes(&mut parado, &mut nucleo, &mut usuario) != 0 && GetProcessTimes(GetCurrentProcess(), &mut c, &mut s, &mut pn, &mut pu) != 0 };
        // o tempo de núcleo do Windows já inclui o parado
        let total = nucleo.seg() + usuario.seg();
        ok.then(|| Uso { ocupado: total - parado.seg(), total, nosso: pn.seg() + pu.seg() })
    }
    /// Passa na frente dos programas comuns (2 = THREAD_PRIORITY_HIGHEST; o áudio do KV toca acima disso).
    pub fn prioridade() -> bool {
        // SAFETY: a identificação da própria thread vale sempre
        unsafe { SetThreadPriority(GetCurrentThread(), 2) != 0 }
    }
}

#[cfg(not(windows))]
mod sistema {
    use super::Uso;
    pub fn uso() -> Option<Uso> {
        // em "tiques" de 10 ms (USER_HZ = 100, fixo no Linux)
        let geral = std::fs::read_to_string("/proc/stat").ok()?;
        let v: Vec<f64> = geral.lines().next()?.split_whitespace().skip(1).take(8).filter_map(|x| x.parse().ok()).collect();
        let eu = std::fs::read_to_string("/proc/self/stat").ok()?;
        let p: Vec<f64> = eu.rsplit(')').next()?.split_whitespace().skip(11).take(2).filter_map(|x| x.parse().ok()).collect();
        if v.len() < 5 || p.len() < 2 {
            return None;
        }
        let total: f64 = v.iter().sum();
        Some(Uso { ocupado: 0.01 * (total - v[3] - v[4]), total: 0.01 * total, nosso: 0.01 * (p[0] + p[1]) })
    }
    pub fn prioridade() -> bool {
        false
    }
}
pub use sistema::{prioridade, uso};

#[cfg(test)]
mod tests {
    use super::*;

    /// Uma interrupção num bloco de cada passada não muda o custo, porque nunca cai sempre no mesmo bloco.
    #[test]
    fn interrupcao_num_bloco_nao_conta() {
        let mut p = Pisos::default();
        for k in 0..6 {
            let mut t = vec![1.0; 10];
            t[k] += 50.0;
            p.junta(k, &t);
        }
        assert_eq!(p.custo(), 10.0);
        assert_eq!(p.margem(), 0.0);
    }

    /// Se uma metade foi mais lenta em tudo, a margem mostra.
    #[test]
    fn margem_mostra_a_discordancia() {
        let (mut a, mut b) = (Pisos::default(), Pisos::default());
        a.junta(0, &[2.0, 2.0]);
        assert!(a.margem().is_nan());
        a.junta(1, &[2.2, 2.2]);
        b.junta(0, &[1.0, 1.0]);
        b.junta(1, &[1.0, 1.0]);
        assert!((a.margem() - 10.0).abs() < 1e-9);
        assert_eq!(a.custo(), 4.0);
        assert!((b.margem_da_diferenca(&a) - 100.0 * (0.5 - 1.0 / 2.2)).abs() < 1e-9);
    }

    /// Cada variante passa por todos os lugares da fila o mesmo número de vezes.
    #[test]
    fn ordem_equilibrada() {
        for n in [3, 4] {
            let mut lugar = vec![vec![0; n]; n];
            for p in 0..2 * n {
                for (l, v) in ordem(n, p).into_iter().enumerate() {
                    lugar[v][l] += 1;
                }
            }
            assert!(lugar.iter().flatten().all(|x| *x == 2), "{n}: {lugar:?}");
        }
    }

    #[test]
    #[cfg(target_arch = "x86_64")]
    fn velocidade_possivel() {
        let g = (0..20).map(|_| ghz()).fold(0.0, f64::max);
        assert!(g > 0.5 && g < 8.0, "{g} GHz");
    }

    #[test]
    fn mediana_e_uso() {
        assert_eq!(mediana(&[3.0, 1.0, 2.0]), 2.0);
        assert_eq!(mediana(&[4.0, 1.0, 2.0, 3.0]), 2.5);
        assert!(mediana(&[]).is_nan());
        let (a, b) = (Uso { ocupado: 0.0, total: 0.0, nosso: 0.0 }, Uso { ocupado: 5.0, total: 10.0, nosso: 2.0 });
        assert_eq!(b.dos_outros(&a), 30.0);
        assert!(uso().is_some());
    }
}
