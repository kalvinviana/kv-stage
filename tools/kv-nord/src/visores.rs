//! O que a tela mostra ao vivo (luzes dos faders do STAGE e visores da BOUTIQUE).
//!
//! A tela pede um modo (`modo`), a rotina de áudio mede só o que esse modo mostra e, umas 30
//! vezes por segundo, monta um quadro de `QUADRO` números que o nó do HISE entrega ao script.
//! Com o modo 0 nada é medido. Só lê o som: nunca o muda. Não pede memória no áudio.
//!
//! Quadro: 0 = 1 (quadro válido); 1 = modo; 2..10 = nível de cada camada (PNO A B, SYN A B C D,
//! ORG A B, depois do fader); 10..14 = nível de piano, synth, órgão e saída; 14..22 = `VisorSyn`;
//! 22 = número do quadro (parado = o áudio parou);
//! 64..320 = a onda, começando num cruzamento; 320..384 = espectro de 20 Hz a 20 kHz (0..1, de
//! -72 a 0 dB).
use std::sync::atomic::{AtomicU32, Ordering};

pub const QUADRO: usize = 1024;
pub const MODO_STAGE: u32 = 1;
/// BOUTIQUE: camada do synth (10..13), synth inteiro, piano, órgão, saída
pub const MODO_SYN: u32 = 10;
pub const MODO_SYN_TODO: u32 = 14;
pub const MODO_PIANO: u32 = 20;
pub const MODO_ORGAO: u32 = 30;
pub const MODO_SAIDA: u32 = 40;
pub const ONDA: usize = 64;
pub const ONDA_N: usize = 256;
pub const ESPECTRO: usize = ONDA + ONDA_N;
pub const FAIXAS: usize = 64;

const ANEL: usize = 8192;
const FFT: usize = 2048;
const QUADROS_POR_SEGUNDO: f32 = 30.0;
/// o nível sobe na hora e cai com esta constante de tempo (segundos)
const QUEDA: f32 = 0.19;

/// Estado da nota mais nova de uma camada do synth.
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct VisorSyn {
    /// corte do filtro agora, com envelope, LFO e teclado (Hz); 0 = sem nota
    pub corte: f32,
    /// envelopes: etapa (0 parado, 1 ataque, 2 decaimento, 3 soltura) e valor
    pub amp: (u8, f32),
    pub filtro: (u8, f32),
    pub lfo_fase: f32,
    pub lfo_valor: f32,
    pub freq: f32,
}

pub struct Visores {
    modo: AtomicU32,
    /// picos desde o último quadro
    pub camada: [[f32; 4]; 3],
    pub secao: [f32; 4],
    solta: [f32; 12],
    anel: Box<[f32; ANEL]>,
    pos: usize,
    desde: usize,
    conta: u32,
    sr: f32,
    janela: Box<[f32; FFT]>,
    giro: Box<[[f32; 2]; FFT / 2]>,
    re: Box<[f32; FFT]>,
    im: Box<[f32; FFT]>,
    pub syn: VisorSyn,
}

impl Visores {
    pub fn new(sr: f32) -> Self {
        let t = std::f32::consts::TAU / FFT as f32;
        Self {
            modo: AtomicU32::new(0),
            camada: [[0.0; 4]; 3],
            secao: [0.0; 4],
            solta: [0.0; 12],
            anel: Box::new([0.0; ANEL]),
            pos: 0,
            desde: 0,
            conta: 0,
            sr,
            janela: Box::new(std::array::from_fn(|i| 0.5 - 0.5 * (t * i as f32).cos())),
            giro: Box::new(std::array::from_fn(|i| [(t * i as f32).cos(), -(t * i as f32).sin()])),
            re: Box::new([0.0; FFT]),
            im: Box::new([0.0; FFT]),
            syn: VisorSyn::default(),
        }
    }

    /// Qualquer thread pode pedir.
    pub fn pede(&self, modo: u32) {
        self.modo.store(modo, Ordering::Relaxed);
    }

    #[inline]
    pub fn modo(&self) -> u32 {
        self.modo.load(Ordering::Relaxed)
    }

    /// Guarda no anel a média dos dois lados do som que o visor mostra.
    pub fn guarda(&mut self, l: &[f32], r: &[f32]) {
        for (a, b) in l.iter().zip(r) {
            self.anel[self.pos] = 0.5 * (a + b);
            self.pos = (self.pos + 1) % ANEL;
        }
    }

    /// Depois de cada bloco de `n` amostras: `true` quando `out` recebeu um quadro novo.
    pub fn quadro(&mut self, n: usize, out: &mut [f32]) -> bool {
        let modo = self.modo();
        if modo == 0 || out.len() < QUADRO {
            self.desde = 0;
            return false;
        }
        self.desde += n;
        if (self.desde as f32) < self.sr / QUADROS_POR_SEGUNDO {
            return false;
        }
        let cai = (-(self.desde as f32) / (QUEDA * self.sr)).exp();
        self.desde = 0;
        out[..QUADRO].fill(0.0);
        out[0] = 1.0;
        out[1] = modo as f32;
        self.conta = (self.conta + 1) % 100_000;
        out[22] = self.conta as f32;
        let picos = [
            self.camada[0][0], self.camada[0][1], self.camada[1][0], self.camada[1][1], self.camada[1][2], self.camada[1][3],
            self.camada[2][0], self.camada[2][1], self.secao[0], self.secao[1], self.secao[2], self.secao[3],
        ];
        for (i, p) in picos.into_iter().enumerate() {
            let p = if p.is_finite() { p } else { 0.0 };
            self.solta[i] = p.max(self.solta[i] * cai);
            out[2 + i] = self.solta[i];
        }
        self.camada = [[0.0; 4]; 3];
        self.secao = [0.0; 4];
        if modo >= MODO_SYN {
            let s = self.syn;
            out[14..22].copy_from_slice(&[s.corte, s.amp.0 as f32, s.amp.1, s.filtro.0 as f32, s.filtro.1, s.lfo_fase, s.lfo_valor, s.freq]);
            self.onda(&mut out[ONDA..ONDA + ONDA_N]);
            self.espectro(&mut out[ESPECTRO..ESPECTRO + FAIXAS]);
        }
        true
    }

    fn em(&self, atras: usize) -> f32 {
        self.anel[(self.pos + ANEL - atras) % ANEL]
    }

    /// Dois períodos da nota (ou 20 ms), começando onde a onda, já sem os agudos, sobe pelo zero:
    /// assim o desenho fica parado na tela em vez de correr.
    fn onda(&self, out: &mut [f32]) {
        let f = if self.syn.freq > 20.0 { self.syn.freq } else { 100.0 };
        let largura = ((2.0 * self.sr / f) as usize).clamp(64, ANEL / 4);
        let busca = largura.min(ANEL / 4);
        let inicio = largura + busca + 1;
        let (mut lp, mut antes, mut achou) = (0.0f32, 0.0f32, largura + 1);
        let k = (6.0 * f / self.sr).min(1.0);
        // aquece o filtro antes de procurar
        for i in 0..busca {
            lp += k * (self.em(inicio + busca - i) - lp);
        }
        for i in 0..busca {
            antes = if i == 0 { lp } else { antes };
            lp += k * (self.em(inicio - i) - lp);
            if antes < 0.0 && lp >= 0.0 {
                achou = inicio - i;
                break;
            }
            antes = lp;
        }
        let passo = largura as f32 / out.len() as f32;
        for (i, o) in out.iter_mut().enumerate() {
            let x = i as f32 * passo;
            let j = x as usize;
            let a = self.em(achou - j);
            let b = self.em(achou - j - 1);
            *o = a + (b - a) * (x - j as f32);
        }
    }

    fn espectro(&mut self, out: &mut [f32]) {
        for i in 0..FFT {
            let j = (i as u32).reverse_bits() >> (32 - FFT.trailing_zeros());
            self.re[j as usize] = self.em(FFT - i) * self.janela[i];
        }
        self.im.fill(0.0);
        let mut meio = 1;
        while meio < FFT {
            let pulo = FFT / 2 / meio;
            for ini in (0..FFT).step_by(2 * meio) {
                for k in 0..meio {
                    let [c, s] = self.giro[k * pulo];
                    let (a, b) = (ini + k, ini + k + meio);
                    let xr = self.re[b] * c - self.im[b] * s;
                    let xi = self.re[b] * s + self.im[b] * c;
                    self.re[b] = self.re[a] - xr;
                    self.im[b] = self.im[a] - xi;
                    self.re[a] += xr;
                    self.im[a] += xi;
                }
            }
            meio *= 2;
        }
        let mag = |i: usize| (self.re[i] * self.re[i] + self.im[i] * self.im[i]).sqrt();
        let n = out.len() as f32;
        for (b, o) in out.iter_mut().enumerate() {
            let em_hz = |x: f32| 20.0 * 1000f32.powf(x / n) * FFT as f32 / self.sr;
            let (a, z) = (em_hz(b as f32), em_hz(b as f32 + 1.0));
            let m = if z - a < 1.5 {
                // nos graves há mais faixas que pontos: caminha entre dois pontos
                let q = 0.5 * (a + z);
                let i = q as usize;
                mag(i) + (mag(i + 1) - mag(i)) * (q - i as f32)
            } else {
                (a as usize..=(z as usize).min(FFT / 2 - 1)).map(mag).fold(0.0, f32::max)
            };
            // seno de volume 1 dá FFT/4 com esta janela
            let db = 20.0 * (m / (FFT as f32 / 4.0) + 1e-7).log10();
            *o = ((db + 72.0) / 72.0).clamp(0.0, 1.0);
        }
    }
}

/// Maior valor dos dois lados.
#[inline]
pub fn pico(l: &[f32], r: &[f32]) -> f32 {
    l.iter().zip(r).fold(0.0f32, |m, (a, b)| m.max(a.abs()).max(b.abs()))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SR: f32 = 48_000.0;

    fn com_seno(f: f32, v: f32) -> (Visores, Vec<f32>) {
        let mut x = Visores::new(SR);
        x.pede(MODO_SAIDA);
        let s: Vec<f32> = (0..ANEL).map(|i| v * (std::f32::consts::TAU * f * i as f32 / SR).sin()).collect();
        x.guarda(&s, &s);
        x.syn.freq = f;
        x.secao[3] = v;
        let mut q = vec![0.0; QUADRO];
        assert!(x.quadro(1600, &mut q));
        (x, q)
    }

    #[test]
    fn espectro_acha_a_frequencia_e_o_nivel() {
        for f in [110.0f32, 1000.0, 8000.0] {
            let (_, q) = com_seno(f, 1.0);
            let e = &q[ESPECTRO..ESPECTRO + FAIXAS];
            let (i, m) = e.iter().enumerate().fold((0, 0.0), |a, (i, &v)| if v > a.1 { (i, v) } else { a });
            let esperada = (f / 20.0).ln() / 1000f32.ln() * FAIXAS as f32;
            assert!((i as f32 + 0.5 - esperada).abs() < 2.0, "{f} Hz caiu na faixa {i}, esperado {esperada}");
            assert!(m > 0.95, "{f} Hz: nivel {m}");
        }
    }

    #[test]
    fn onda_comeca_subindo_e_mostra_dois_periodos() {
        let (_, q) = com_seno(220.0, 0.5);
        let o = &q[ONDA..ONDA + ONDA_N];
        let sobe = (1..ONDA_N).filter(|&i| o[i - 1] < 0.0 && o[i] >= 0.0).count();
        assert!((1..=2).contains(&sobe), "{sobe}");
        assert!(o.iter().fold(0.0f32, |a, x| a.max(x.abs())) > 0.45);
    }

    #[test]
    fn nivel_sobe_na_hora_e_cai_devagar() {
        let (mut x, q) = com_seno(220.0, 0.8);
        assert_eq!(q[13], 0.8);
        let mut q = vec![0.0; QUADRO];
        assert!(!x.quadro(100, &mut q));
        assert!(x.quadro(1500, &mut q));
        assert!(q[13] < 0.8 && q[13] > 0.6, "{}", q[13]);
    }

    #[test]
    fn parado_nao_faz_quadro() {
        let mut x = Visores::new(SR);
        assert!(!x.quadro(48_000, &mut vec![0.0; QUADRO]));
    }
}
