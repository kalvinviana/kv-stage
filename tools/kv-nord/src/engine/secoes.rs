//! O que cada seção faz no bloco: piano, órgão, synth e a cadeia de efeitos de cada uma.

use super::*;

pub(super) struct Section {
    pub(super) on: bool,
    pub(super) gain: f32,
    pub(super) pan: f32,
    pub(super) octave: i32,
    pub(super) smooth: f32,
    /// Notas tocadas (com a oitava aplicada) por tecla, para soltar a nota certa.
    pub(super) held: [i16; 128],
    /// Canal MIDI de cada tecla segurada (0 = sem canal), para o note-off de outro canal não soltar.
    pub(super) held_ch: [u8; 128],
    pub(super) keys_down: usize,
    pub(super) quiet_frames: usize,
    pub(super) sleeping: bool,
}

impl Section {
    pub(super) fn new() -> Self {
        Self {
            on: false,
            gain: 1.0,
            pan: 0.0,
            octave: 0,
            smooth: 0.0,
            held: [-1; 128],
            held_ch: [0; 128],
            keys_down: 0,
            quiet_frames: 0,
            sleeping: true,
        }
    }

    pub(super) fn gains(&self) -> (f32, f32) {
        let a = (self.pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
        (a.cos() * std::f32::consts::SQRT_2, a.sin() * std::f32::consts::SQRT_2)
    }
}

/// Maior pedaço de áudio calculado de uma vez (o resto vem em pedaços).
pub(super) const MAX_CHUNK: usize = 4096;
/// Passo da rampa de volume das camadas, em amostras. A rampa anda numa grade fixa de 256
/// amostras contadas desde o início, e não por bloco: assim o volume de cada amostra é o mesmo
/// com qualquer tamanho de bloco (correção 6.5). Com blocos de 256 é a rampa de sempre.
pub(super) const RAMPA: usize = 256;
/// Rampa de volume de uma camada num trecho da grade: vai de `a` (começo do trecho de 256) a
/// `b` (fim dele); `p` é onde o bloco começa dentro do trecho.
#[derive(Clone, Copy)]
pub(super) struct Rampa {
    pub(super) a: f32,
    pub(super) b: f32,
    pub(super) p: u32,
}

impl Rampa {
    #[inline(always)]
    pub(super) fn em(self, i: usize) -> f32 {
        self.a + (self.b - self.a) * ((self.p as usize + i) as f32 + 1.0) / RAMPA as f32
    }

    pub(super) fn viva(self) -> bool {
        self.a > 1e-5 || self.b > 1e-5
    }
}

/// Área de trabalho de uma seção: som de cada camada, volume amostra a amostra e o que entra na
/// saída. Uma por seção, para as seções poderem ser calculadas ao mesmo tempo (0.18.0).
pub(super) struct SecWork {
    /// som de cada camada antes de somar (camada l nas posições 2l e 2l+1)
    pub(super) lay: [Vec<f32>; 8],
    /// camadas somadas (TODAS)
    pub(super) buf: [Vec<f32>; 2],
    /// volume da seção amostra a amostra (rampa do fader)
    pub(super) gbuf: Vec<f32>,
    /// o que somar na saída: `buf` (camadas somadas) e/ou cada camada com a sua cadeia
    pub(super) add_buf: bool,
    pub(super) add_lay: u8,
}

impl SecWork {
    pub(super) fn new() -> Self {
        Self {
            lay: [0, 1, 2, 3, 4, 5, 6, 7].map(|_| vec![0.0; MAX_CHUNK]),
            buf: [vec![0.0; MAX_CHUNK], vec![0.0; MAX_CHUNK]],
            gbuf: vec![0.0; MAX_CHUNK],
            add_buf: false,
            add_lay: 0,
        }
    }

    /// Soma a seção na saída (depois de calculada, na mesma ordem de antes da 0.18.0).
    pub(super) fn add_to(&self, n: usize, out_l: &mut [f32], out_r: &mut [f32]) {
        if self.add_buf {
            for i in 0..n {
                out_l[i] += self.buf[0][i];
                out_r[i] += self.buf[1][i];
            }
        }
        for l in 0..4 {
            if self.add_lay & (1 << l) != 0 {
                for i in 0..n {
                    out_l[i] += self.lay[2 * l][i];
                    out_r[i] += self.lay[2 * l + 1][i];
                }
            }
        }
    }
}

/// Partes do motor que o fim de uma seção usa: a seção, a sua área de trabalho e, por camada
/// (posição 0 = camada A / seção toda), o AMP, o CALOR, a cadeia de efeitos e o atraso da cadeia.
pub(super) struct SecFx<'a> {
    pub(super) s: usize,
    pub(super) nl: usize,
    pub(super) sec: &'a mut Section,
    pub(super) w: &'a mut SecWork,
    pub(super) amp: [Option<&'a mut AmpSim>; 4],
    pub(super) warm: [Option<&'a mut Warmth>; 4],
    pub(super) fx: [Option<&'a mut KvFx>; 4],
    pub(super) lat: [Option<&'a mut crate::latcomp::LatComp>; 4],
    pub(super) lat_d: [usize; 4],
    pub(super) fx_layers: bool,
    pub(super) fx_all_on: bool,
    pub(super) bpm: f32,
    /// IR do corpo do piano (camadas A e B)
    pub(super) body: Option<&'a mut [Box<crate::irconv::IrSlot>; 2]>,
    pub(super) body_mix: f32,
    /// VOCODER do synth e a voz do bloco
    pub(super) voc: Option<&'a mut Vocoder>,
    pub(super) mic: Option<&'a [f32]>,
    /// luzes dos faders do STAGE: pico de cada camada (só com a tela pedindo)
    pub(super) luz: Option<&'a mut [f32; 4]>,
}

impl SecFx<'_> {
    /// Fim de uma seção: camadas somadas (TODAS) ou cada uma com o seu AMP/CALOR e a sua cadeia
    /// de efeitos (LAYER SLCT por camada), volume/pan da seção. A soma na saída é `SecWork::add_to`.
    pub(super) fn process(&mut self, n: usize, target: f32, k_smooth: f32, live: [bool; 4], skip: bool) {
        let (s, nl) = (self.s, self.nl);
        let (gl, gr) = self.sec.gains();
        let w = &mut *self.w;
        let mut sm = self.sec.smooth;
        for i in 0..n {
            sm += (target - sm) * k_smooth;
            w.gbuf[i] = sm;
        }
        self.sec.smooth = sm;
        let trim = match s {
            SEC_SYNTH => SYNTH_TRIM,
            SEC_ORGAN => ORGAN_TRIM,
            _ => 1.0, // o do piano já está no volume da seção
        };
        w.add_buf = false;
        w.add_lay = 0;
        // depois do fader da camada e do volume da seção, antes dos efeitos
        if let Some(luz) = self.luz.as_deref_mut() {
            for l in (0..nl).filter(|&l| live[l]) {
                let p = crate::visores::pico(&w.lay[2 * l][..n], &w.lay[2 * l + 1][..n]);
                luz[l] = luz[l].max(p * trim * sm);
            }
        }
        if !self.fx_layers {
            let [bl, br] = &mut w.buf;
            for i in 0..n {
                let (mut a, mut b) = (0.0f32, 0.0f32);
                for l in 0..nl {
                    a += w.lay[2 * l][i];
                    b += w.lay[2 * l + 1][i];
                }
                if s != SEC_PIANO {
                    a *= trim;
                    b *= trim;
                }
                bl[i] = a;
                br[i] = b;
            }
            if !skip {
                if let Some(v) = self.voc.as_deref_mut() {
                    v.process(&mut bl[..n], &mut br[..n], self.mic);
                }
                if let Some(b) = self.body.as_deref_mut() {
                    body_ir(&mut b[0], self.body_mix, &mut bl[..n], &mut br[..n]);
                }
                // AMP (pré → amplificador → microfone), depois o CALOR; os dois antes do volume
                // da seção, então o caráter não muda com o fader
                if let Some(a) = self.amp[0].as_deref_mut() {
                    a.process(&mut bl[..n], &mut br[..n]);
                }
                if let Some(a) = self.warm[0].as_deref_mut() {
                    a.process(&mut bl[..n], &mut br[..n]);
                }
            }
            for i in 0..n {
                bl[i] *= w.gbuf[i] * gl;
                br[i] *= w.gbuf[i] * gr;
            }
            if self.fx_all_on {
                if let Some(f) = self.fx[0].as_deref_mut() {
                    f.process_block(&mut bl[..n], &mut br[..n], self.bpm);
                }
            }
            if let Some(d) = self.lat[0].as_deref_mut() {
                d.process(&mut bl[..n], &mut br[..n], self.lat_d[0]);
            }
            w.add_buf = true;
            return;
        }
        for l in 0..nl {
            if !live[l] && self.fx[l].as_deref().map_or(true, |f| f.sleeping()) {
                continue;
            }
            let (a, b) = w.lay.split_at_mut(2 * l + 1);
            let (xl, xr) = (&mut a[2 * l][..n], &mut b[0][..n]);
            if !live[l] {
                xl.fill(0.0);
                xr.fill(0.0);
            } else {
                if s != SEC_PIANO {
                    for i in 0..n {
                        xl[i] *= trim;
                        xr[i] *= trim;
                    }
                }
                if l == 0 {
                    if let Some(v) = self.voc.as_deref_mut() {
                        v.process(xl, xr, self.mic);
                    }
                }
                if l < 2 {
                    if let Some(b) = self.body.as_deref_mut() {
                        body_ir(&mut b[l], self.body_mix, xl, xr);
                    }
                }
                if let Some(a) = self.amp[l].as_deref_mut() {
                    a.process(xl, xr);
                }
                if let Some(a) = self.warm[l].as_deref_mut() {
                    a.process(xl, xr);
                }
            }
            for i in 0..n {
                xl[i] *= w.gbuf[i] * gl;
                xr[i] *= w.gbuf[i] * gr;
            }
            if self.fx_all_on {
                if let Some(f) = self.fx[l].as_deref_mut() {
                    f.process_block(xl, xr, self.bpm);
                }
            }
            if let Some(d) = self.lat[l].as_deref_mut() {
                d.process(xl, xr, self.lat_d[l]);
            }
            w.add_lay |= 1 << l;
        }
    }
}

/// Piano inteiro (camada A: amostras ou modelos; camada B: outro piano de amostras).
pub(super) struct PianoJob<'a> {
    pub(super) fx: SecFx<'a>,
    pub(super) piano: &'a mut KvPiano,
    pub(super) ep: &'a mut KvEp,
    pub(super) ep_rec: &'a mut [KvPiano; EP_REC_SLOTS],
    pub(super) ep_tone: &'a mut EpTone,
    pub(super) ep_buf: &'a mut [Vec<f32>; 2],
    pub(super) clav: &'a mut KvClav,
    pub(super) cp: &'a mut KvCp,
    pub(super) piano_b: &'a mut KvPiano,
    pub(super) lat_src: &'a mut [crate::latcomp::LatComp; 4],
    pub(super) lat_src_d: [usize; 4],
    pub(super) lg: [Rampa; 4],
    pub(super) n: usize,
    pub(super) target: f32,
    pub(super) k_smooth: f32,
}

impl PianoJob<'_> {
    pub(super) fn run(mut self) {
        let n = self.n;
        let lg = self.lg;
        {
            let w = &mut *self.fx.w;
            let (a, b) = w.lay.split_at_mut(2);
            let (al, ar) = a.split_at_mut(1);
            let (al, ar) = (&mut al[0][..n], &mut ar[0][..n]);
            let (bl, br) = b.split_at_mut(1);
            let (bl, br) = (&mut bl[0][..n], &mut br[0][..n]);
            al.fill(0.0);
            ar.fill(0.0);
            self.piano.render_add(al, ar);
            self.ep.render_add(al, ar);
            {
                let [el, er] = &mut *self.ep_buf;
                el[..n].fill(0.0);
                er[..n].fill(0.0);
                for r in self.ep_rec.iter_mut() {
                    r.render_add(&mut el[..n], &mut er[..n]);
                }
                self.ep_tone.process(&mut el[..n], &mut er[..n]);
                // as gravações vêm normalizadas bem mais altas que o modelo: mesmo nível ao trocar
                for i in 0..n {
                    al[i] += el[i] * EP_REC_TRIM;
                    ar[i] += er[i] * EP_REC_TRIM;
                }
            }
            self.clav.render_add(al, ar);
            self.cp.render_add(al, ar);
            bl.fill(0.0);
            br.fill(0.0);
            if lg[1].viva() {
                self.piano_b.render_add(bl, br);
            } else {
                // a camada B desligada ainda recebe o piano que terminou de abrir: sem isso a fila
                // enchia e o fio de carregamento parava (o piano ficava "abrindo")
                self.piano_b.recebe();
            }
            self.lat_src[0].process(al, ar, self.lat_src_d[0]);
            self.lat_src[1].process(bl, br, self.lat_src_d[1]);
            for i in 0..n {
                let (ga, gb) = (lg[0].em(i), lg[1].em(i));
                al[i] *= ga;
                ar[i] *= ga;
                bl[i] *= gb;
                br[i] *= gb;
            }
        }
        self.fx.process(n, self.target, self.k_smooth, [lg[0].viva(), lg[1].viva(), false, false], false);
    }
}

/// Órgão inteiro (camadas A e B); deixa de ser calculado quando fica em silêncio sem teclas.
pub(super) struct OrganJob<'a> {
    pub(super) fx: SecFx<'a>,
    pub(super) b3: &'a mut KvOrgan,
    pub(super) b3_b: &'a mut KvOrgan,
    pub(super) lat_src: &'a mut [crate::latcomp::LatComp; 4],
    pub(super) lat_src_d: [usize; 4],
    pub(super) lg: [Rampa; 4],
    pub(super) n: usize,
    pub(super) target: f32,
    pub(super) k_smooth: f32,
    pub(super) quiet_limit: usize,
}

impl OrganJob<'_> {
    pub(super) fn run(mut self) {
        let n = self.n;
        let g = self.lg;
        let skip = self.fx.sec.sleeping;
        let mut quiet = self.fx.sec.quiet_frames;
        let keys = self.fx.sec.keys_down;
        let mut live = [false; 4];
        for l in 0..2 {
            live[l] = !skip && g[l].viva();
        }
        KvOrgan::acerta_fases(self.b3, self.b3_b, [live[0], live[1]]);
        {
            let w = &mut *self.fx.w;
            for l in 0..2 {
                if !live[l] {
                    w.lay[2 * l][..n].fill(0.0);
                    w.lay[2 * l + 1][..n].fill(0.0);
                }
            }
            for i in 0..n {
                let mut acc = [0.0f32; 2];
                for l in 0..2 {
                    if !live[l] {
                        continue;
                    }
                    let [a, b] = if l == 0 { self.b3.render_frame() } else { self.b3_b.render_frame() };
                    let k = g[l].em(i);
                    let (x, y) = (a * k, b * k);
                    w.lay[2 * l][i] = x;
                    w.lay[2 * l + 1][i] = y;
                    acc[0] += x;
                    acc[1] += y;
                }
                if !skip {
                    if keys == 0 && acc[0].abs() < QUIET_LEVEL && acc[1].abs() < QUIET_LEVEL {
                        quiet += 1;
                    } else {
                        quiet = 0;
                    }
                }
            }
            for l in 0..2 {
                let (a, b) = w.lay.split_at_mut(2 * l + 1);
                self.lat_src[l].process(&mut a[2 * l][..n], &mut b[0][..n], self.lat_src_d[l]);
            }
        }
        self.fx.process(n, self.target, self.k_smooth, live, skip);
        let sec = &mut *self.fx.sec;
        sec.quiet_frames = quiet;
        if !skip && (quiet >= self.quiet_limit || (!sec.on && sec.smooth < 1e-4)) {
            sec.sleeping = true;
        }
    }
}

/// Som de uma camada do synth (A..D), com o volume da camada; o resto do synth vem depois.
pub(super) struct SynJob<'a> {
    pub(super) syn: &'a mut KvSynth,
    pub(super) fm: &'a mut KvFm,
    pub(super) use_fm: bool,
    pub(super) l: &'a mut Vec<f32>,
    pub(super) r: &'a mut Vec<f32>,
    pub(super) g: Rampa,
    pub(super) n: usize,
}

impl SynJob<'_> {
    pub(super) fn run(self) {
        let n = self.n;
        self.syn.set_arp_fm(self.use_fm, self.fm);
        // FM-X com o arpejador: o relógio do arpejo é o do synth, e as notas dele vão para o FM-X
        let arp = self.use_fm && (self.syn.arp != ksyn::Arp::Off || self.syn.arp_mexe());
        // vozes juntas em SIMD: o caminho normal. O de baixo, uma voz por vez, serve de referência
        // para os testes (KV_SIMD=0) e para processadores que não são x86-64
        #[cfg(target_arch = "x86_64")]
        if self.syn.simd != 0 {
            if self.use_fm {
                let (simd, rapido) = (self.syn.simd, self.syn.simd_rapido);
                // com o arpejo o bloco vai em pedaços, para guardar o volume do desenho por amostra
                const PEDACO: usize = 64;
                let mut lr = [[1.0f32; 2]; PEDACO];
                let mut bri = [0f32; PEDACO];
                let mut ini = 0;
                while ini < n {
                    let fim = if arp { (ini + PEDACO).min(n) } else { n };
                    let mut feito = ini;
                    if arp {
                        // o bloco é cortado na amostra em que o arpejo toca ou solta uma nota
                        for i in ini..fim {
                            if self.syn.arp_anda() {
                                self.fm.render_block_simd(&mut self.l[feito..i], simd, rapido);
                                feito = i;
                                self.syn.arp_passa(self.fm);
                            }
                            lr[i - ini] = self.syn.arp_lr;
                            bri[i - ini] = self.syn.arp_bri_s;
                        }
                    }
                    self.fm.render_block_simd(&mut self.l[feito..fim], simd, rapido);
                    for i in ini..fim {
                        let a = self.l[i];
                        if arp {
                            self.syn.arp_bri_s = bri[i - ini];
                        }
                        let [a, b] = self.syn.abre_fm([a, a]);
                        [self.l[i], self.r[i]] = self.syn.post_filter(a, b);
                        if arp && lr[i - ini] != [1.0; 2] {
                            self.l[i] *= lr[i - ini][0];
                            self.r[i] *= lr[i - ini][1];
                        }
                    }
                    ini = fim;
                }
                self.syn.simd_quadros[1] += n as u64;
            } else {
                self.syn.render_block_simd(&mut self.l[..n], &mut self.r[..n]);
            }
            for i in 0..n {
                let k = self.g.em(i);
                self.l[i] *= k;
                self.r[i] *= k;
            }
            return;
        }
        for i in 0..n {
            let [a, b] = if self.use_fm {
                if arp && self.syn.arp_anda() {
                    self.syn.arp_passa(self.fm);
                }
                let x = self.fm.render_frame();
                let [a, b] = self.syn.abre_fm(x);
                let [a, b] = self.syn.post_filter(a, b);
                if arp && self.syn.arp_lr != [1.0; 2] {
                    [a * self.syn.arp_lr[0], b * self.syn.arp_lr[1]]
                } else {
                    [a, b]
                }
            } else {
                self.syn.render_frame()
            };
            let k = self.g.em(i);
            self.l[i] = a * k;
            self.r[i] = b * k;
        }
    }
}

pub(super) enum Job<'a> {
    Piano(PianoJob<'a>),
    Organ(OrganJob<'a>),
    Syn(SynJob<'a>),
}

// os trabalhos vão para outros núcleos: tudo o que eles levam tem de poder mudar de thread
const _: fn() = || {
    fn send<T: Send>() {}
    send::<Job<'static>>();
};
/// Trabalhos de um bloco; `Pool::run` entrega cada posição a um núcleo só.
pub(super) struct Jobs<'a>(pub(super) [std::cell::UnsafeCell<Option<Job<'a>>>; 6]);
// SAFETY: cada posição é pega por um único núcleo (`Pool::run` dá cada índice uma vez) e cada
// trabalho mexe em partes diferentes do motor (a separação é conferida pelo compilador ao montar).
unsafe impl Sync for Jobs<'_> {}

pub(super) fn run_job(j: &Jobs<'_>, i: usize) {
    // SAFETY: ver `Jobs`
    if let Some(job) = unsafe { (*j.0[i].get()).take() } {
        match job {
            Job::Piano(p) => p.run(),
            Job::Organ(o) => o.run(),
            Job::Syn(s) => s.run(),
        }
    }
}
