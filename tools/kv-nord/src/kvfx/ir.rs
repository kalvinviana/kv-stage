//! Reverb por gravação (IR): leitura do arquivo e convolução.

use super::*;

// ---------------------------------------------------------------- REVERB por IR (convolução)

pub(super) const B: usize = 512;
pub(super) const NFFT: usize = 2 * B;
pub(super) const BINS: usize = B + 1;
/// IR mais longo aceito (segundos)
pub(super) const IR_MAX_SECONDS: f32 = 6.0;
/// IR pronto para tocar: espectro de cada pedaço e a memória dos blocos de entrada.
pub struct IrKernel {
    pub index: usize,
    pub seconds: f32,
    pub(super) parts: usize,
    /// [pedaço][canal][bin] (re, im)
    pub(super) h_re: Vec<f32>,
    pub(super) h_im: Vec<f32>,
    pub(super) x_re: Vec<f32>,
    pub(super) x_im: Vec<f32>,
    pub(super) head: usize,
    pub(super) fft: Fft,
    pub(super) inbuf: Vec<f32>,
    pub(super) outbuf: [Vec<f32>; 2],
    pub(super) fill: usize,
    pub(super) work_re: Vec<f32>,
    pub(super) work_im: Vec<f32>,
    pub(super) acc: [Vec<f32>; 4],
}

impl IrKernel {
    /// `ch` = 1 ou 2 canais já na taxa do áudio.
    pub fn build(index: usize, ch: &[Vec<f32>], sr: f32) -> Self {
        let maxn = (IR_MAX_SECONDS * sr) as usize;
        let mut l = ch[0].clone();
        let mut r = ch.get(1).cloned().unwrap_or_else(|| ch[0].clone());
        // corta o silêncio do fim
        let thr = 1e-5 * l.iter().chain(&r).fold(0f32, |a, v| a.max(v.abs())).max(1e-9);
        let mut end = l.len().max(r.len());
        while end > 1 && l.get(end - 1).map_or(0.0, |v| v.abs()) < thr && r.get(end - 1).map_or(0.0, |v| v.abs()) < thr {
            end -= 1;
        }
        let end = end.min(maxn).max(1);
        l.resize(end, 0.0);
        r.resize(end, 0.0);
        // fade-out curto no corte e normaliza a energia (som cheio sem estourar)
        let fade = (0.05 * sr) as usize;
        if end > fade * 2 && end == maxn {
            for i in 0..fade {
                let g = 1.0 - i as f32 / fade as f32;
                l[end - fade + i] *= g;
                r[end - fade + i] *= g;
            }
        }
        let energy = (l.iter().map(|v| v * v).sum::<f32>() + r.iter().map(|v| v * v).sum::<f32>()) * 0.5;
        let norm = 0.5 / energy.sqrt().max(1e-9);
        let parts = end.div_ceil(B).max(1);
        let fft = Fft::new(NFFT);
        let mut h_re = vec![0f32; parts * 2 * BINS];
        let mut h_im = vec![0f32; parts * 2 * BINS];
        let mut re = vec![0f32; NFFT];
        let mut im = vec![0f32; NFFT];
        for p in 0..parts {
            for (c, src) in [&l, &r].into_iter().enumerate() {
                re.fill(0.0);
                im.fill(0.0);
                for i in 0..B {
                    re[i] = src.get(p * B + i).copied().unwrap_or(0.0) * norm;
                }
                fft.run(&mut re, &mut im, false);
                let o = (p * 2 + c) * BINS;
                h_re[o..o + BINS].copy_from_slice(&re[..BINS]);
                h_im[o..o + BINS].copy_from_slice(&im[..BINS]);
            }
        }
        Self {
            index,
            seconds: end as f32 / sr,
            parts,
            h_re,
            h_im,
            x_re: vec![0f32; parts * BINS],
            x_im: vec![0f32; parts * BINS],
            head: 0,
            fft,
            inbuf: vec![0f32; NFFT],
            outbuf: [vec![0f32; B], vec![0f32; B]],
            fill: 0,
            work_re: vec![0f32; NFFT],
            work_im: vec![0f32; NFFT],
            acc: [vec![0f32; BINS], vec![0f32; BINS], vec![0f32; BINS], vec![0f32; BINS]],
        }
    }

    /// Atraso do som molhado (amostras): um bloco.
    pub const LATENCY: usize = B;

    #[inline]
    pub(super) fn run(&mut self, mono: f32) -> [f32; 2] {
        let out = [self.outbuf[0][self.fill], self.outbuf[1][self.fill]];
        self.inbuf[B + self.fill] = mono;
        self.fill += 1;
        if self.fill == B {
            self.fill = 0;
            self.block();
        }
        out
    }

    pub(super) fn block(&mut self) {
        // entrada: [bloco anterior | bloco atual]
        self.work_re.copy_from_slice(&self.inbuf);
        self.work_im.fill(0.0);
        self.fft.run(&mut self.work_re, &mut self.work_im, false);
        self.head = (self.head + self.parts - 1) % self.parts;
        let o = self.head * BINS;
        self.x_re[o..o + BINS].copy_from_slice(&self.work_re[..BINS]);
        self.x_im[o..o + BINS].copy_from_slice(&self.work_im[..BINS]);
        let (inb_l, inb_r) = self.inbuf.split_at_mut(B);
        inb_l.copy_from_slice(inb_r);
        for a in self.acc.iter_mut() {
            a.fill(0.0);
        }
        let [ar_l, ai_l, ar_r, ai_r] = &mut self.acc;
        for p in 0..self.parts {
            let xi = ((self.head + p) % self.parts) * BINS;
            let xr = &self.x_re[xi..xi + BINS];
            let xm = &self.x_im[xi..xi + BINS];
            let hl = (p * 2) * BINS;
            let hr = (p * 2 + 1) * BINS;
            let (hlr, hli) = (&self.h_re[hl..hl + BINS], &self.h_im[hl..hl + BINS]);
            let (hrr, hri) = (&self.h_re[hr..hr + BINS], &self.h_im[hr..hr + BINS]);
            for k in 0..BINS {
                let (a, b) = (xr[k], xm[k]);
                ar_l[k] += a * hlr[k] - b * hli[k];
                ai_l[k] += a * hli[k] + b * hlr[k];
                ar_r[k] += a * hrr[k] - b * hri[k];
                ai_r[k] += a * hri[k] + b * hrr[k];
            }
        }
        // Z = YL + i·YR no espectro todo (simetria dos sinais reais)
        for k in 0..NFFT {
            let (lr, li, rr, ri) = if k < BINS {
                (ar_l[k], ai_l[k], ar_r[k], ai_r[k])
            } else {
                let m = NFFT - k;
                (ar_l[m], -ai_l[m], ar_r[m], -ai_r[m])
            };
            self.work_re[k] = lr - ri;
            self.work_im[k] = li + rr;
        }
        self.fft.run(&mut self.work_re, &mut self.work_im, true);
        let s = 1.0 / NFFT as f32;
        for i in 0..B {
            self.outbuf[0][i] = self.work_re[B + i] * s;
            self.outbuf[1][i] = self.work_im[B + i] * s;
        }
    }
}

pub(super) enum Job {
    Load(usize, f32, SyncSender<Box<IrKernel>>),
    Drop(Box<IrKernel>),
}

/// Um só fio abre os IRs de reverb de todas as cadeias de efeitos (antes era um por cadeia:
/// 9 fios por motor, parados quase sempre).
pub(super) fn loader() -> SyncSender<Job> {
    static L: std::sync::OnceLock<std::sync::Mutex<SyncSender<Job>>> = std::sync::OnceLock::new();
    let m = L.get_or_init(|| {
        let (tx, rx) = sync_channel::<Job>(FILA);
        std::thread::Builder::new()
            .name("kv-fx-ir".into())
            .spawn(move || {
                for job in rx {
                    match job {
                        Job::Load(i, sr, reply) => {
                            if let Ok(k) = crate::guard::tenta("kv-fx-ir", || load_ir(i, sr)) {
                                let _ = reply.send(Box::new(k));
                            }
                        }
                        Job::Drop(k) => drop(k),
                    }
                }
            })
            .expect("fio dos IRs");
        std::sync::Mutex::new(tx)
    });
    m.lock().map(|g| g.clone()).unwrap_or_else(|e| e.into_inner().clone())
}

pub(super) fn load_ir(index: usize, sr: f32) -> Result<IrKernel, String> {
    let path = IR_LIST.lock().map_err(|_| "lista")?.get(index - 1).cloned().ok_or("IR não existe")?;
    let w = crate::wav::read(&path)?;
    let target = sr.round() as u32;
    // só o pedaço que o `IrKernel::build` usa: um arquivo longo não gasta tempo com o resto
    let n = (IR_MAX_SECONDS * sr) as usize;
    let chans: Vec<Vec<f32>> = w.channels.iter().take(2).map(|c| crate::wav::resample_ate(c, w.sample_rate, target, n)).collect();
    if chans.is_empty() || chans[0].is_empty() {
        return Err("IR vazio".into());
    }
    Ok(IrKernel::build(index, &chans, sr))
}
