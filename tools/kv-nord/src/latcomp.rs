//! Alinhamento do atraso entre as seções (correção 6.2 do plano da auditoria).
//!
//! A sobreamostragem atrasa o som (filtros de fase linear): o pré do órgão a 4x, os estágios do
//! synth a 2x/4x e a válvula do AMP das cadeias de efeitos (sempre a 4x desde a 0.17.0). Sem
//! alinhar, o piano saía antes do órgão e do synth, e uma cadeia com o AMP ligado saía depois das
//! outras. Cada caminho ganha o atraso que falta para chegar no mais lento: o som de todos sai no
//! mesmo instante. Quando nada está sobreamostrado, nada é atrasado.
//!
//! Quando o atraso pedido muda (ligar o AMP, mudar a SOBREAMOSTRAGEM), a leitura passa do atraso
//! antigo para o novo cruzando os dois em ~10 ms, sem estalo.

/// maior atraso que um caminho pode receber (amostras da taxa base)
pub const MAX_DELAY: usize = 255;
const LEN: usize = 256;

/// Atrasos medidos (amostras da taxa base, 48 kHz ou qualquer taxa: o filtro é o mesmo).
pub mod lat {
    /// subir e descer 4x (`Os4`)
    pub const OS4: f32 = crate::oversample::LATENCY as f32;
    /// subir e descer 2x (`Os2`)
    pub const OS2: f32 = crate::oversample::LATENCY2 as f32;
    /// só descer 4x (`Down4`, oscilador gerado a 4x)
    pub const DOWN4: f32 = 17.75;
    /// só descer 2x (`Down2`, oscilador gerado a 2x)
    pub const DOWN2: f32 = 15.5;
}

/// Linha de atraso estéreo com troca suave do atraso.
#[derive(Clone)]
pub struct LatComp {
    buf: Box<[[f32; LEN]; 2]>,
    w: usize,
    cur: usize,
    prev: usize,
    fade: u32,
    fade_len: u32,
}

impl LatComp {
    pub fn new(sr: f32) -> Self {
        LatComp {
            buf: Box::new([[0.0; LEN]; 2]),
            w: 0,
            cur: 0,
            prev: 0,
            fade: 0,
            fade_len: ((sr * 0.01) as u32).max(1),
        }
    }

    /// Atraso que este caminho está usando agora (amostras).
    pub fn delay(&self) -> usize {
        self.cur
    }

    /// Atrasa `l` e `r` em `d` amostras (limitado a `MAX_DELAY`).
    pub fn process(&mut self, l: &mut [f32], r: &mut [f32], d: usize) {
        let d = d.min(MAX_DELAY);
        if d != self.cur {
            // começa a cruzar do atraso que está tocando agora para o novo
            self.prev = if self.fade > 0 { self.prev } else { self.cur };
            self.cur = d;
            self.fade = self.fade_len;
        }
        if self.cur == 0 && self.fade == 0 {
            // sem atraso: só guarda o histórico, para uma troca futura começar do som certo
            for i in 0..l.len() {
                self.buf[0][self.w] = l[i];
                self.buf[1][self.w] = r[i];
                self.w = (self.w + 1) % LEN;
            }
            return;
        }
        for i in 0..l.len() {
            self.buf[0][self.w] = l[i];
            self.buf[1][self.w] = r[i];
            let rc = (self.w + LEN - self.cur) % LEN;
            let (mut a, mut b) = (self.buf[0][rc], self.buf[1][rc]);
            if self.fade > 0 {
                let t = self.fade as f32 / self.fade_len as f32;
                let rp = (self.w + LEN - self.prev) % LEN;
                a = a * (1.0 - t) + self.buf[0][rp] * t;
                b = b * (1.0 - t) + self.buf[1][rp] * t;
                self.fade -= 1;
            }
            l[i] = a;
            r[i] = b;
            self.w = (self.w + 1) % LEN;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sem_atraso_passa_igual() {
        let mut c = LatComp::new(48_000.0);
        let mut l: Vec<f32> = (0..100).map(|i| i as f32).collect();
        let mut r = l.clone();
        let orig = l.clone();
        c.process(&mut l, &mut r, 0);
        assert_eq!(l, orig);
        assert_eq!(r, orig);
    }

    #[test]
    fn atrasa_o_numero_certo_de_amostras() {
        let mut c = LatComp::new(48_000.0);
        // começa já no atraso 36 (o cruzamento sai de 0 para 36; depois dele, só o atraso)
        let mut l = vec![0.0f32; 1000];
        let mut r = vec![0.0f32; 1000];
        c.process(&mut l, &mut r, 36);
        let mut l: Vec<f32> = (0..200).map(|i| (i as f32 * 0.1).sin()).collect();
        let mut r = l.clone();
        let orig = l.clone();
        c.process(&mut l, &mut r, 36);
        for i in 36..200 {
            assert_eq!(l[i], orig[i - 36]);
            assert_eq!(r[i], orig[i - 36]);
        }
    }

    #[test]
    fn troca_de_atraso_sem_salto() {
        // senoide de 440 Hz; troca de 0 para 72 amostras no meio: o maior passo entre amostras
        // vizinhas não pode passar muito do passo da própria senoide
        let sr = 48_000.0;
        let mut c = LatComp::new(sr);
        let n = 4800;
        let x: Vec<f32> = (0..n).map(|i| (i as f32 * 440.0 * std::f32::consts::TAU / sr).sin()).collect();
        let mut out = Vec::new();
        for (k, ch) in x.chunks(480).enumerate() {
            let mut l = ch.to_vec();
            let mut r = ch.to_vec();
            c.process(&mut l, &mut r, if k < 5 { 0 } else { 72 });
            out.extend_from_slice(&l);
        }
        let passo_seno = 440.0 * std::f32::consts::TAU / sr;
        let pior = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(pior < passo_seno * 1.6, "salto {pior} > {}", passo_seno * 1.6);
    }
}
