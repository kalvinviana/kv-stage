//! Várias vozes do synth calculadas juntas (SIMD): 4 (SSE2) ou 8 (AVX2) por vez.
//!
//! É o caminho normal do motor desde a 0.30.0 (`KvEngine::set_simd`). O `render_frame`, uma voz por
//! vez, continua valendo para uma voz só, arpejo e amostras Nord, e é a referência dos testes
//! (KV_SIMD=0): mudou a conta de um lado, tem de mudar do outro.
//!
//! Como funciona: a cada `CHUNK` amostras as vozes que estão tocando são copiadas para grupos de
//! 4 ou 8 "pistas", cada conta do `render_frame` é feita nas pistas todas de uma vez e, no fim, o
//! estado volta para as vozes. As contas são as mesmas e na mesma ordem (sem FMA), então o som
//! tem de sair idêntico bit a bit; o `kv-golden simd` confere.
//!
//! Cobre os 23 motores (o FM-X em `fm_simd.rs`), todas as formas e filtros e a SOBREAMOSTRAGEM
//! desligada, ECONÔMICA e MÁXIMA. Ficam uma voz por vez, dentro do grupo: os motores GRANULAR,
//! FÍSICO e VCO SUB, os filtros de época e o FM 4 op com ANTI-SERRILHADO. Só o arpejador ligado, a
//! amostra Nord no lugar do oscilador e o envelope disparado pelo LFO (LFO TRIG) continuam no
//! caminho de sempre.
//!
//! `simd_rapido` (KV_SIMD_RAPIDO=1): seno, exponencial e potência por polinômio em vez da biblioteca C.
//! Fica mais leve, mas o som deixa de ser igual bit a bit (a diferença é medida).
use super::*;
use crate::oversample::simd::{Desce2, Desce4, Satura2, Satura4};
use crate::simd::*;
use crate::synth_engines::simd::{self as motores, Fixo, Motor};

/// amostras calculadas entre uma cópia do estado das vozes e a seguinte
const CHUNK: usize = 128;
/// Envelope de todas as pistas; `st` guarda o estágio (0 a 3) como número.
#[inline(always)]
fn venv<V: Vf>(v: &mut V, st: &mut V, k: &EnvK) -> V {
    venv_k(v, st, k, [V::s(k.a), V::s(k.d), V::s(k.r)])
}
/// O mesmo, com os tempos de cada pista `s` vezes mais rápidos (TOLERÂNCIA das vozes; as mesmas
/// contas de `EnvK::escala`).
#[inline(always)]
fn venv_s<V: Vf>(v: &mut V, st: &mut V, k: &EnvK, s: V) -> V {
    let c = V::s;
    venv_k(v, st, k, [(c(k.a) * s).min(c(1.0)), (c(k.d) * s).min(c(1.0)), (c(k.r) * s).min(c(1.0))])
}
#[inline(always)]
fn venv_k<V: Vf>(v: &mut V, st: &mut V, k: &EnvK, [ka, kd, kr]: [V; 3]) -> V {
    let c = V::s;
    let x = *v;
    let (e1, e2, e3) = (st.ge(c(0.5)).and(st.lt(c(1.5))), st.ge(c(1.5)).and(st.lt(c(2.5))), st.ge(c(2.5)));
    let a = x + (c(1.35) - x) * ka;
    let cheio = a.ge(c(1.0));
    let a = cheio.sel(c(1.0), a);
    let d = if !k.hold { x + (c(k.s) - x) * kd } else { x + (c(k.s).max(x.min(c(1.0))) - x) * c(0.001) };
    let r = x - x * kr;
    let fim = r.lt(c(1e-5));
    let r = r.sem(fim);
    *v = e1.sel(a, e2.sel(d, e3.sel(r, x)));
    *st = e1.and(cheio).sel(c(2.0), *st).sem(e3.and(fim));
    *v
}

/// O que vale para todas as vozes em uma amostra.
#[derive(Clone, Copy, Default)]
struct Quadro {
    vib_wave: f32,
    cents_lfo: f32,
    ctrl: f32,
    cut_oct: f32,
    res: f32,
    fenv_amt: f32,
    acc_cap_k: f32,
}

/// O que não muda dentro do bloco.
struct Bloco {
    uni: usize,
    pan_g: [(f32, f32); MAX_OSC],
    uni_det: [f32; MAX_OSC],
    glide_k: f32,
    bend: f32,
    amp_k: EnvK,
    fenv_k: EnvK,
    fe_sign: f32,
    kt: f32,
    kt_lim: f32,
    vel_amp: f32,
    vel_filter: f32,
    drive: f32,
    acc_k: f32,
    hp: Option<SvfCoef>,
    osc2_level: f32,
    osc2_wave: Osc2Wave,
    osc2_ratio: f32,
    duo: bool,
    /// FIDELIDADE MOOG (0.57.0): 3º oscilador (nível, forma, razão), OVERLOAD e inclinação da escada
    osc3: (f32, Osc2Wave, f32),
    overload: f32,
    slope: u8,
}

/// Osciladores do motor ANALOG nas pistas.
struct Banco<V: Vf> {
    ph: [V; MAX_OSC],
    slave: [V; MAX_OSC],
    tri: [V; MAX_OSC],
    fb: [V; MAX_OSC],
    ph2: V,
    tri2: V,
    ph3: V,
    tri3: V,
    sub_ph: V,
}

/// O que os osciladores precisam saber e não muda no bloco.
struct BancoK<'a> {
    wave: Wave,
    n_osc: usize,
    uni: usize,
    sr: f32,
    leak: f32,
    uni_det: &'a [f32; MAX_OSC],
    pan: &'a [(f32, f32); MAX_OSC],
    sub_level: f32,
    rapido: bool,
}

/// `misc_wave`
#[inline(always)]
fn vmisc<V: Vf>(wave: Wave, ph: V, dt: V, ctrl: V, rapido: bool) -> V {
    let c = V::s;
    macro_rules! copia {
        ($m:expr, $serra:expr) => {{
            let d = dt * c($m);
            let p = vfract(ph * c($m));
            let y = if $serra { vserra(p, d, true) } else { vpulso(p, d, c(0.5), true) };
            y.sem(c(0.45).lt(d))
        }};
    }
    let y = if wave == Wave::ESaw {
        (copia!(1.0, true) + c(0.35) * copia!(2.0, true) + c(0.2) * copia!(3.0, true)) * c(0.72)
    } else {
        (copia!(1.0, false) + c(0.3) * copia!(3.0, false) + c(0.15) * copia!(5.0, false)) * c(0.7)
    };
    let m = c(0.0).lt(ctrl);
    if m.bits() == 0 {
        return y;
    }
    m.sel(y + (vsin_fase(ph, rapido) - y) * ctrl, y)
}

/// `simple_osc`: (som, fase nova)
#[inline(always)]
fn vsimples<V: Vf>(p: V, tri: &mut V, dt: V, w: Osc2Wave, rapido: bool) -> (V, V) {
    let c = V::s;
    let quadrada = p.lt(c(0.5));
    macro_rules! quad {
        () => {{
            let t2 = quadrada.sel(p + c(0.5), p - c(0.5));
            quadrada.sel(c(1.0), c(-1.0)) + vblep(p, dt) - vblep(t2, dt)
        }};
    }
    let y = match w {
        Osc2Wave::Saw => vserra(p, dt, true),
        Osc2Wave::Pulse | Osc2Wave::Ring => quad!(),
        Osc2Wave::Triangle => {
            *tri = *tri * c(0.9995) + quad!() * c(4.0) * dt;
            *tri
        }
        Osc2Wave::Sine => vsin_fase(p, rapido),
    };
    (y, passo(p, dt).0)
}

impl<V: Vf> Banco<V> {
    /// `analog_bank`: uma amostra de todas as vozes, na taxa `k.sr`.
    #[inline(always)]
    fn passo(&mut self, k: &BancoK, b: &Bloco, ctrl: V, f: V, freq: V, freq2: V) -> (V, V) {
        let c = V::s;
        let wave = k.wave;
        let (mut l, mut rr) = (c(0.0), c(0.0));
        let sem_sync = ctrl.lt(c(0.02));
        let tem_sync = wave == Wave::Saw && sem_sync.bits() != cheia::<V>();
        for i in 0..k.n_osc {
            let det = if wave == Wave::SuperSaw {
                const D: [f32; 7] = [0.0, -0.11, 0.11, -0.063, 0.063, -0.019, 0.019];
                c(D[i]) * (c(0.05) + c(0.95) * ctrl) * c(1.0 + 0.2 * (k.uni as f32 - 1.0))
            } else {
                c(k.uni_det[i])
            };
            let fk = f * (c(1.0) + det);
            let dt = (fk / c(k.sr)).min(c(0.45));
            let p = self.ph[i];
            let (p_novo, volta) = passo(p, dt);
            self.ph[i] = p_novo;
            let y = match wave {
                Wave::Pulse => vpulso(p, dt, c(0.5) - c(0.45) * ctrl, true),
                Wave::Triangle => {
                    let sq = vpulso(p, dt, c(0.5), true);
                    self.tri[i] = self.tri[i] * c(k.leak) + sq * c(4.0) * dt;
                    vsin(self.tri[i] * (c(1.0) + c(3.0) * ctrl) * c(PI) * c(0.5), k.rapido)
                }
                Wave::ESaw | Wave::ESquare => vmisc(wave, p, dt, ctrl, k.rapido),
                Wave::Sine => {
                    let y = vsin(c(TAU) * p + self.fb[i] * ctrl * c(1.6), k.rapido);
                    self.fb[i] = c(0.5) * (self.fb[i] + y);
                    y
                }
                _ if !tem_sync => {
                    let y = vserra(p, dt, true);
                    if wave == Wave::SuperSaw && i > 0 { y * (c(0.25) + c(0.6) * ctrl) } else { y }
                }
                _ => {
                    // SYNC: o mestre zera o escravo
                    let ratio = c(1.0) + c(4.0) * ctrl;
                    let sdt = (dt * ratio).min(c(0.45));
                    let e = volta.sel(p_novo * ratio, self.slave[i]);
                    // nas pistas sem SYNC toca a própria fase (e o escravo não anda)
                    let (o, od) = (sem_sync.sel(p, e), sem_sync.sel(dt, sdt));
                    let y = vserra(o, od, true);
                    self.slave[i] = sem_sync.sel(self.slave[i], passo(e, sdt).0);
                    y
                }
            };
            l = l + y * c(k.pan[i].0);
            rr = rr + y * c(k.pan[i].1);
        }
        let norm = c((if wave == Wave::SuperSaw { 0.5 } else { 1.0 / (k.n_osc as f32).sqrt() }) * std::f32::consts::SQRT_2);
        l = l * norm;
        rr = rr * norm;
        if b.osc2_level > 0.0 {
            let f2 = if b.duo { f * (freq2 / freq.max(c(1.0))) } else { f } * c(b.osc2_ratio);
            let dt2 = (f2 / c(k.sr)).min(c(0.45));
            let (y, p) = vsimples(self.ph2, &mut self.tri2, dt2, b.osc2_wave, k.rapido);
            self.ph2 = p;
            let y = if b.osc2_wave == Osc2Wave::Ring { (l + rr) * c(0.5) * y } else { y } * c(b.osc2_level);
            l = l + y;
            rr = rr + y;
        }
        // 3º oscilador (`analog_bank`): na nota tocada, no centro
        let (osc3_level, osc3_wave, osc3_ratio) = b.osc3;
        if osc3_level > 0.0 {
            let dt3 = (f * c(osc3_ratio) / c(k.sr)).min(c(0.45));
            let (y, p) = vsimples(self.ph3, &mut self.tri3, dt3, osc3_wave, k.rapido);
            self.ph3 = p;
            let y = y * c(osc3_level);
            l = l + y;
            rr = rr + y;
        }
        if k.sub_level > 0.0 {
            let (y, p) = vsimples(self.sub_ph, &mut c(0.0), (f * c(0.5) / c(k.sr)).min(c(0.45)), Osc2Wave::Pulse, false);
            self.sub_ph = p;
            let y = y * c(k.sub_level);
            l = l + y;
            rr = rr + y;
        }
        (l, rr)
    }
}

/// Os filtros de subir e descer das saturações das vozes (os dois canais).
enum Sat<V: Vf> {
    Nao,
    Eco([Satura2<V>; 2]),
    Max([Satura4<V>; 2]),
}

/// A curva `tanh(x·a)·b` na taxa de saída, a 2x ou a 4x.
#[inline(always)]
fn satura<V: Vf>(o: &mut Sat<V>, x: V, ch: usize, a: V, b: V) -> V {
    match o {
        Sat::Nao => vtanh(x * a) * b,
        Sat::Eco(o) => {
            let u = o[ch].sobe(x);
            o[ch].down.run([vtanh(u[0] * a) * b, vtanh(u[1] * a) * b])
        }
        Sat::Max(o) => {
            let u = o[ch].up.run(x);
            o[ch].down.run([vtanh(u[0] * a) * b, vtanh(u[1] * a) * b, vtanh(u[2] * a) * b, vtanh(u[3] * a) * b])
        }
    }
}

/// Decimação do motor (um canal) ou dos osciladores (dois).
enum Desce<V: Vf> {
    Nao,
    Eco(Desce2<V>),
    Max(Desce4<V>),
}

/// Vozes -> pistas: um campo de cada voz do grupo (as que sobram copiam a primeira).
#[inline(always)]
fn junta<V: Vf>(vz: &[Voice; MAX_VOICES], ids: &[usize], f: impl Fn(&Voice) -> f32) -> V {
    // (as pistas vazias copiam a primeira voz: contas com 0 dariam NaN e tirariam atalhos)
    let mut a = [f(&vz[ids[0]]); LMAX];
    for (x, &i) in a.iter_mut().zip(ids) {
        *x = f(&vz[i]);
    }
    V::load(&a)
}

/// Pistas -> vozes.
#[inline(always)]
fn solta<V: Vf>(x: V, vz: &mut [Voice; MAX_VOICES], ids: &[usize], f: impl Fn(&mut Voice, f32)) {
    let mut a = [0f32; LMAX];
    x.store(&mut a);
    for (x, &i) in a.iter().zip(ids) {
        f(&mut vz[i], *x);
    }
}

impl KvSynth {
    /// O som de agora pode ser tocado com as vozes juntas?
    pub fn simd_serve(&self) -> bool {
        // (o ENV PELO LFO mexe nos envelopes no meio do bloco: uma voz por vez)
        self.smp.is_none() && self.arp == Arp::Off && !self.arp_mexe() && !self.arp_nas_vozes() && !self.env_lfo_trig
    }

    /// Bloco estéreo com as vozes em grupos de `self.simd` (ou uma por vez, se o som não servir).
    pub fn render_block_simd(&mut self, l: &mut [f32], r: &mut [f32]) {
        if self.simd == 0 || !self.simd_serve() {
            for (a, b) in l.iter_mut().zip(r.iter_mut()) {
                [*a, *b] = self.render_frame();
            }
            self.simd_quadros[0] += l.len() as u64;
            return;
        }
        for (a, b) in l.chunks_mut(CHUNK).zip(r.chunks_mut(CHUNK)) {
            // uma voz só: não há o que juntar, e o caminho de uma por vez é mais leve (o som é o mesmo)
            if self.voices.iter().filter(|v| v.active).count() == 1 {
                for (a, b) in a.iter_mut().zip(b.iter_mut()) {
                    [*a, *b] = self.render_frame();
                }
            } else {
                self.pedaco(a, b);
            }
        }
        self.simd_quadros[1] += l.len() as u64;
    }

    fn pedaco(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = out_l.len();
        let sr = self.sr;
        let uni = self.unison.min(3) as usize + 1;
        // ---- por amostra, igual para todas as vozes (as mesmas contas do `render_frame`) ----
        let mk = self.memo.get(M_MK, [sr, 0.0, 0.0, 0.0], || 1.0 - (-1.0 / (0.005 * sr)).exp());
        let mut q = [Quadro::default(); CHUNK];
        for x in q[..n].iter_mut() {
            let lfo = self.lfo();
            self.vib_ph = (self.vib_ph + self.vib_rate / sr).fract();
            x.vib_wave = (self.vib_ph * TAU).sin();
            let mut mo = [0f32; MORPH_N];
            for src in 0..3 {
                self.morph_s[src] += (self.morph_src[src].clamp(0.0, 1.0) - self.morph_s[src]) * mk;
                let y = self.morph_s[src];
                if y > 1e-4 {
                    for (d, m) in mo.iter_mut().enumerate() {
                        *m += y * self.morph[src][d];
                    }
                }
            }
            let res = (self.resonance + mo[MORPH_RES]).clamp(0.0, 1.0);
            x.res = res;
            x.fenv_amt = self.filter_env + mo[MORPH_FENV];
            let lfo_amt = self.lfo_amount + mo[MORPH_LFO];
            x.ctrl = (self.osc_ctrl + mo[MORPH_CTRL]).clamp(0.0, 1.0);
            x.cut_oct = mo[MORPH_CUTOFF] * 5.0;
            match self.lfo_dest {
                LfoDest::Pitch => x.cents_lfo = lfo * lfo_amt * 1200.0,
                LfoDest::OscCtrl => x.ctrl = (x.ctrl + lfo * lfo_amt * 0.5).clamp(0.0, 1.0),
                LfoDest::Cutoff => x.cut_oct += lfo * lfo_amt * 4.0,
                LfoDest::Off => {}
            }
            x.acc_cap_k = self.memo.get(M_ACC_CAP, [res, sr, 0.0, 0.0], || 1.0 - (-1.0 / ((0.005 + 0.06 * res) * sr)).exp());
        }
        let glide = self.glide;
        let (a, d, s, r) = (self.attack, self.decay, self.sustain, self.release);
        let (fa, fd, fs, fr) = if self.fenv_own { (self.fenv_attack, self.fenv_decay, self.fenv_sustain, self.fenv_release) } else { (a, d, s, r) };
        let bc = self.bend_cents;
        let kt = self.key_track.clamp(0.0, 1.0);
        // 2º oscilador: no DUO sem nível ajustado, com o nível e a forma do OSC 1
        let (osc2_level, osc2_wave) = if self.mono && self.duo && self.osc2_level <= 0.0 {
            (1.0, match self.wave {
                Wave::Saw | Wave::SuperSaw | Wave::ESaw => Osc2Wave::Saw,
                Wave::Pulse | Wave::ESquare => Osc2Wave::Pulse,
                Wave::Triangle => Osc2Wave::Triangle,
                Wave::Sine => Osc2Wave::Sine,
            })
        } else {
            (self.osc2_level.clamp(0.0, 1.0), self.osc2_wave)
        };
        let (o2s, o2c) = (self.osc2_semis, self.osc2_cents);
        self.atualiza_pan(uni);
        let (uni, pan_g, uni_det) = self.osciladores(uni, true);
        let b = Bloco {
            uni,
            pan_g,
            uni_det,
            glide_k: if glide > 0.0 { self.memo.get(M_GLIDE, [glide, sr, 0.0, 0.0], || 1.0 - (-1.0 / (glide * sr * 0.3)).exp()) } else { 1.0 },
            bend: self.memo.get(M_BEND, [bc, 0.0, 0.0, 0.0], || 2f32.powf(bc / 1200.0)),
            amp_k: self.memo.env(0, a, d, s, r, sr),
            fenv_k: self.memo.env(1, fa, fd, fs, fr, sr),
            fe_sign: if self.fenv_invert { -1.0 } else { 1.0 },
            kt,
            kt_lim: self.memo.get(M_KT, [kt, 0.0, 0.0, 0.0], || 16f32.powf(kt)),
            vel_amp: self.vel_amp.clamp(0.0, 1.0),
            vel_filter: self.vel_filter.clamp(0.0, 1.0),
            drive: self.drive.clamp(0.0, 1.0),
            acc_k: self.memo.get(M_ACC, [sr, 0.0, 0.0, 0.0], || (-1.0 / (0.15 * sr)).exp()),
            hp: if self.hp_cutoff > 12.0 { Some(svf_coef(svf_g(self.hp_cutoff.min(sr * 0.45), sr), 0.5 + self.hp_res.clamp(0.0, 1.0) * 8.0)) } else { None },
            osc2_level,
            osc2_wave,
            osc2_ratio: self.memo.get(M_OSC2, [o2s, o2c, 0.0, 0.0], || 2f32.powf((o2s + o2c / 100.0) / 12.0)),
            duo: self.mono && self.duo,
            osc3: if self.osc3_level > 0.0 {
                let (o3s, o3c) = (self.osc3_semis, self.osc3_cents);
                (self.osc3_level.min(1.0), self.osc3_wave, self.memo.get(M_OSC3, [o3s, o3c, 0.0, 0.0], || 2f32.powf((o3s + o3c / 100.0) / 12.0)))
            } else {
                (0.0, Osc2Wave::Saw, 1.0)
            },
            overload: self.overload.clamp(0.0, 1.0),
            slope: self.ladder_slope.min(3),
        };
        // ---- as vozes, em grupos, na ordem de sempre (a soma sai igual) ----
        out_l.fill(0.0);
        out_r.fill(0.0);
        let mut ids = [0usize; MAX_VOICES];
        let mut nv = 0;
        for (i, v) in self.voices.iter().enumerate() {
            if v.active {
                ids[nv] = i;
                nv += 1;
            }
        }
        if self.simd >= 8 && std::arch::is_x86_feature_detected!("avx2") {
            // SAFETY: o processador tem AVX2 (conferido na linha de cima)
            unsafe { self.rodar8(&ids[..nv], &q[..n], &b, out_l, out_r) }
        } else {
            for g in ids[..nv].chunks(4) {
                self.grupo::<F4>(g, &q[..n], &b, out_l, out_r);
            }
        }
        // ---- sobra da voz roubada e bloqueio de corrente contínua ----
        let k = 1.0 - TAU * 8.0 / sr;
        for (l, r) in out_l.iter_mut().zip(out_r.iter_mut()) {
            if self.steal_tail != [0.0; 2] {
                *l += self.steal_tail[0];
                *r += self.steal_tail[1];
                for t in self.steal_tail.iter_mut() {
                    *t *= self.steal_k;
                    if t.abs() < 1e-7 {
                        *t = 0.0;
                    }
                }
            }
            let yl = *l - self.dc[0] + k * self.dc[1];
            let yr = *r - self.dc[2] + k * self.dc[3];
            self.dc = [*l, if yl.abs() < 1e-20 { 0.0 } else { yl }, *r, if yr.abs() < 1e-20 { 0.0 } else { yr }];
            [*l, *r] = [yl, yr];
        }
    }

    #[target_feature(enable = "avx2")]
    unsafe fn rodar8(&mut self, ids: &[usize], q: &[Quadro], b: &Bloco, out_l: &mut [f32], out_r: &mut [f32]) {
        for g in ids.chunks(8) {
            // a sobra de até 4 vozes vai num grupo menor
            if g.len() > 4 {
                self.grupo::<F8>(g, q, b, out_l, out_r);
            } else {
                self.grupo::<F4>(g, q, b, out_l, out_r);
            }
        }
    }

    #[inline(always)]
    fn grupo<V: Vf>(&mut self, ids: &[usize], q: &[Quadro], b: &Bloco, out_l: &mut [f32], out_r: &mut [f32]) {
        let c = V::s;
        let sr = self.sr;
        let rapido = self.simd_rapido;
        let wave = self.wave;
        let os = self.oversample.min(2);
        let sub = self.sub();
        let n_osc = if wave == Wave::SuperSaw { MAX_OSC } else { b.uni };
        let analog = self.engine == Engine::Analog;
        // ---- vozes -> pistas ----
        let vz = &mut self.voices;
        let ext = &mut self.ext;
        let ext_lados = &mut self.ext_lados;
        macro_rules! pega {
            ($($c:ident),*) => { $(let $c: V = junta(vz, ids, |v| v.$c);)* };
        }
        macro_rules! pega_mut {
            ($($c:ident),*) => { $(let mut $c: V = junta(vz, ids, |v| v.$c);)* };
        }
        /// as vozes do grupo, para juntar os filtros de meia banda
        macro_rules! refs {
            ($de:expr, $v:ident => $c:expr) => {{
                let mut r = [{ let $v = &$de[ids[0]]; &$c }; LMAX];
                for (x, &i) in r.iter_mut().zip(ids) {
                    let $v = &$de[i];
                    *x = &$c;
                }
                r
            }};
        }
        let todas = (1u32 << ids.len()) - 1;
        pega!(vel, target_freq, target_freq2, cut_var, tol_oct);
        // TOLERÂNCIA das vozes: tempos dos envelopes de cada placa (`EnvK::escala`)
        let tol = self.tolerancia > 0.0;
        let tol_s: V = c(1.0) + junta(vz, ids, |v| v.tol_env);
        pega_mut!(freq, freq2, drift, drift_target, vib_time, acc_env, acc_cap, ring_ph);
        let (mut amp_v, mut amp_s): (V, V) = (junta(vz, ids, |v| v.amp.v), junta(vz, ids, |v| v.amp.stage as f32));
        let (mut fe_v, mut fe_s): (V, V) = (junta(vz, ids, |v| v.fenv.v), junta(vz, ids, |v| v.fenv.stage as f32));
        let mut vivas = todas;
        // osciladores (ANALOG) ou motor
        let mut banco = Banco::<V> { ph: [c(0.0); MAX_OSC], slave: [c(0.0); MAX_OSC], tri: [c(0.0); MAX_OSC], fb: [c(0.0); MAX_OSC], ph2: c(0.0), tri2: c(0.0), ph3: c(0.0), tri3: c(0.0), sub_ph: c(0.0) };
        let osc4 = analog && os >= 2 && wave != Wave::Sine;
        let mut desce = [Desce::<V>::Nao, Desce::Nao];
        let serve = motores::serve(self.engine, &self.fm4);
        let vco = crate::synth_engines::VcoMix { sub: self.sub_level, ..self.vco };
        let mut motor = None;
        // REALISMO: as cópias de cada lado, com o mesmo estado e a mesma decimação do centro
        let copias = !analog && self.realismo > 0.0 && ids.iter().any(|&i| vz[i].lados);
        let mut motor_l = [None, None];
        let mut desce_l = [Desce::<V>::Nao, Desce::Nao];
        if analog {
            for k in 0..n_osc {
                banco.ph[k] = junta(vz, ids, |v| v.osc[k].ph);
                banco.slave[k] = junta(vz, ids, |v| v.osc[k].slave);
                banco.tri[k] = junta(vz, ids, |v| v.osc[k].tri);
                banco.fb[k] = junta(vz, ids, |v| v.osc[k].fb);
            }
            banco.ph2 = junta(vz, ids, |v| v.osc2.ph);
            banco.tri2 = junta(vz, ids, |v| v.osc2.tri);
            if b.osc3.0 > 0.0 {
                banco.ph3 = junta(vz, ids, |v| v.osc3.ph);
                banco.tri3 = junta(vz, ids, |v| v.osc3.tri);
            }
            banco.sub_ph = junta(vz, ids, |v| v.sub_ph);
            if osc4 {
                let r = refs!(vz, v => v.os_osc);
                desce = [Desce::Max(Desce4::junta2(&r[..ids.len()], 0)), Desce::Max(Desce4::junta2(&r[..ids.len()], 1))];
            }
        } else {
            let [la, lb] = ext_lados;
            for (k, ext) in [&mut *ext, la, lb].into_iter().enumerate() {
                for &i in ids.iter().take(if k == 0 || copias { ids.len() } else { 0 }) {
                    let ex = &mut ext[i];
                    ex.set_held(vz[i].gate);
                    ex.wt_half = os >= 1;
                    if self.engine == Engine::Fm4 {
                        ex.fm4 = self.fm4;
                    }
                    if self.engine == Engine::VcoSub {
                        ex.vco = vco;
                    }
                    ex.os_fator = if self.engine.aliases() { [1.0, 2.0, 4.0][os as usize] } else { 1.0 };
                }
            }
            if serve {
                motor = Some(Motor::<V>::junta(self.engine, ext, ids));
                if self.engine.aliases() && os == 1 {
                    let r = refs!(ext, v => v.os2);
                    desce[0] = Desce::Eco(Desce2::junta1(&r[..ids.len()]));
                } else if self.engine.aliases() && os == 2 {
                    let r = refs!(ext, v => v.os);
                    desce[0] = Desce::Max(Desce4::junta1(&r[..ids.len()]));
                }
                if copias {
                    for k in 0..2 {
                        let ext = &mut ext_lados[k];
                        motor_l[k] = Some(Motor::<V>::junta(self.engine, ext, ids));
                        if self.engine.aliases() && os == 1 {
                            let r = refs!(ext, v => v.os2);
                            desce_l[k] = Desce::Eco(Desce2::junta1(&r[..ids.len()]));
                        } else if self.engine.aliases() && os == 2 {
                            let r = refs!(ext, v => v.os);
                            desce_l[k] = Desce::Max(Desce4::junta1(&r[..ids.len()]));
                        }
                    }
                }
            }
        }
        let vezes = if osc4 || (!analog && self.engine.aliases() && os == 2) { 4 } else if !analog && self.engine.aliases() && os == 1 { 2 } else { 1 };
        let fixo = Fixo { eng: self.engine, sub, table: self.table, sr: sr * vezes as f32, half: os >= 1, os_fator: vezes as f32, rapido };
        let banco_k = BancoK {
            wave,
            n_osc,
            uni: b.uni,
            sr: fixo.sr,
            leak: if osc4 { 0.999875 } else { 0.9995 },
            uni_det: &b.uni_det,
            pan: &b.pan_g,
            sub_level: self.sub_level,
            rapido,
        };
        // DRIVE e saturação do circuito
        macro_rules! sat {
            ($quatro:ident, $dois:ident, $usa:expr) => {
                match os {
                    1 if $usa => {
                        let r = refs!(vz, v => v.$dois);
                        Sat::Eco([Satura2::junta(&r[..ids.len()], 0), Satura2::junta(&r[..ids.len()], 1)])
                    }
                    2 if $usa => {
                        let r = refs!(vz, v => v.$quatro);
                        Sat::Max([Satura4::junta(&r[..ids.len()], 0), Satura4::junta(&r[..ids.len()], 1)])
                    }
                    _ => Sat::<V>::Nao,
                }
            };
        }
        let mut sat_drive = sat!(os_drive, os2_drive, b.drive > 0.0);
        let mut sat_out = sat!(os_out, os2_out, true);
        let atraso = [0, crate::oversample::LATENCY2 as usize, crate::oversample::LATENCY as usize][os as usize];
        // filtros
        let escada = self.filter_on && self.filter == Filter::Ladder;
        let epoca = if self.filter_on { self.filter.vintage() } else { None };
        let n_svf = match self.filter {
            Filter::Lp12 | Filter::BandPass | Filter::HighPass if self.filter_on => 2,
            Filter::Lp24 if self.filter_on => 4,
            _ => 0,
        };
        // filtros de época: todas as vozes juntas, como os outros filtros
        let mut lad = [[c(0.0); 8]; 2];
        let mut ep_xp = [c(0.0); 2];
        let mut svf = [[c(0.0); 2]; 4];
        let mut hp = [[c(0.0); 2]; 2];
        // OVERLOAD: a última saída do filtro de cada voz
        let mut ov_fb = [c(0.0); 2];
        if b.overload > 0.0 {
            for ch in 0..2 {
                ov_fb[ch] = junta(vz, ids, |v| v.ov_fb[ch]);
            }
        }
        let (ov_k, ov_gi, ov_go) = (c(1.5 * b.overload), c(1.0 + 2.0 * b.overload), c(1.0 / (1.0 + 0.6 * b.overload)));
        if escada || epoca.is_some() {
            for ch in 0..2 {
                for k in 0..8 {
                    lad[ch][k] = junta(vz, ids, |v| v.s[ch][k]);
                }
            }
        }
        if epoca.is_some() {
            for ch in 0..2 {
                ep_xp[ch] = junta(vz, ids, |v| v.xp[ch]);
            }
        }
        for j in 0..n_svf {
            for k in 0..2 {
                svf[j][k] = junta(vz, ids, |v| v.svf[j][k]);
            }
        }
        if b.hp.is_some() {
            for j in 0..2 {
                for k in 0..2 {
                    hp[j][k] = junta(vz, ids, |v| v.hp[j][k]);
                }
            }
        }
        let mut last = [c(0.0); 2];
        // últimos volumes (o `g_hist` das vozes): a posição 0 é a primeira amostra do bloco
        let mut gh = [c(0.0); G_HIST];
        if atraso > 0 {
            for (d, g) in gh.iter_mut().enumerate() {
                *g = junta(vz, ids, |v| v.g_hist[(v.g_w as usize + d) % G_HIST]);
            }
        }
        // a deriva muda de alvo a cada ~0,4 s, em horas diferentes: conta até a próxima
        let dr_max = (sr * 0.4) as u32;
        let falta = |vz: &[Voice; MAX_VOICES], ja: u32| ids.iter().map(|&i| (dr_max + 1).saturating_sub(vz[i].drift_t + ja).max(1)).min().unwrap_or(u32::MAX);
        let mut dr_ja = 0u32;
        let mut dr_falta = falta(vz, 0);

        // ---- constantes ----
        let (glide_k, bend, acc_k) = (c(b.glide_k), c(b.bend), c(b.acc_k));
        let dr_k = c(1.0 / (sr * 0.5));
        let usa_env_osc = self.osc_env_on;
        let (drive_g, drive_out) = (c(1.0 + 5.0 * b.drive), c(1.5 / (1.5 + 5.0 * b.drive)));
        let mut soma = [0f32; LMAX];
        // REALISMO: lugar, volume e afinação de cada nota; quanto as cópias abrem
        let real = self.realismo > 0.0;
        let desvio: V = junta(vz, ids, |v| v.desvio);
        let pan: [V; 2] = [junta(vz, ids, |v| v.pan[0]), junta(vz, ids, |v| v.pan[1])];
        let com_lados: V = c(0.5).lt(junta(vz, ids, |v| v.lados as u8 as f32));
        let com_copias = com_lados.bits();
        let (abre, nivel) = {
            let (cents, nivel) = corpo_motor(self.engine, sub);
            let u = self.unison.min(3) as f32;
            (cents * (1.0 + 0.6 * u) * (1.0 / 1200.0) * std::f32::consts::LN_2, (nivel * (1.0 + 0.15 * u)).min(1.0) * self.realismo)
        };

        // devolve o motor da voz da pista `j` (no fim do bloco, ou quando a voz acaba)
        macro_rules! solta_motor {
            ($j:expr) => {
                if let Some(m) = &motor {
                    let ex = &mut ext[ids[$j]];
                    m.solta(self.engine, ex, $j);
                    match &desce[0] {
                        Desce::Eco(d) => d.solta1(&mut ex.os2, $j),
                        Desce::Max(d) => d.solta1(&mut ex.os, $j),
                        Desce::Nao => {}
                    }
                }
                // (as notas sem cópias passam pelas contas do grupo, mas o estado delas não anda)
                for k in 0..if vz[ids[$j]].lados { 2 } else { 0 } {
                    if let Some(m) = &motor_l[k] {
                        let ex = &mut ext_lados[k][ids[$j]];
                        m.solta(self.engine, ex, $j);
                        match &desce_l[k] {
                            Desce::Eco(d) => d.solta1(&mut ex.os2, $j),
                            Desce::Max(d) => d.solta1(&mut ex.os, $j),
                            Desce::Nao => {}
                        }
                    }
                }
            };
        }

        for (t, x) in q.iter().enumerate() {
            let (amp, fe) = if tol {
                (venv_s(&mut amp_v, &mut amp_s, &b.amp_k, tol_s), venv_s(&mut fe_v, &mut fe_s, &b.fenv_k, tol_s))
            } else {
                (venv(&mut amp_v, &mut amp_s, &b.amp_k), venv(&mut fe_v, &mut fe_s, &b.fenv_k))
            };
            // voz que acabou agora: não soa mais e o motor dela para onde está
            let agora = amp_s.ge(c(0.5)).bits() & todas;
            if agora != vivas {
                let mut acabou = vivas & !agora;
                while acabou != 0 {
                    let j = acabou.trailing_zeros() as usize;
                    solta_motor!(j);
                    acabou &= acabou - 1;
                }
                vivas = agora;
                if vivas == 0 {
                    break;
                }
            }
            freq = freq + (target_freq - freq) * glide_k;
            freq2 = freq2 + (target_freq2 - freq2) * glide_k;
            acc_env = acc_env * acc_k;
            acc_cap = acc_cap + (acc_env - acc_cap) * c(x.acc_cap_k);
            // deriva analógica
            dr_ja += 1;
            dr_falta -= 1;
            if dr_falta == 0 {
                let mut a = [0f32; LMAX];
                drift_target.store(&mut a);
                for (j, &i) in ids.iter().enumerate() {
                    let v = &mut vz[i];
                    v.drift_t += dr_ja;
                    if v.drift_t > dr_max {
                        v.drift_t = 0;
                        v.rng ^= v.rng << 13;
                        v.rng ^= v.rng >> 17;
                        v.rng ^= v.rng << 5;
                        a[j] = (v.rng as f32 / u32::MAX as f32) * 2.0 - 1.0;
                    }
                }
                drift_target = V::load(&a);
                dr_ja = 0;
                dr_falta = falta(vz, 0);
            }
            drift = drift + (drift_target - drift) * dr_k;
            // vibrato
            vib_time = vib_time + c(1.0 / sr);
            let vib_amt = match self.vibrato {
                Vibrato::Off => c(0.0),
                Vibrato::On => c(1.0),
                Vibrato::Delay => ((vib_time - c(self.vib_delay)) / c(0.6)).max(c(0.0)).min(c(1.0)),
                Vibrato::Ctrl => c(self.vibrato_ctrl),
            };
            let env_osc = if usa_env_osc { c(self.osc_env) * fe * c(1200.0) } else { c(0.0) };
            let cents = desvio + c(self.analog * 4.0 + self.realismo * 1.6) * drift + vib_amt * c(self.vib_depth) * c(x.vib_wave) + env_osc;
            let cents = if self.lfo_dest == LfoDest::Pitch { cents + c(x.cents_lfo) } else { cents };
            let ctrl = if self.env_ctrl != 0.0 { (c(x.ctrl) + c(self.env_ctrl) * fe).max(c(0.0)).min(c(1.0)) } else { c(x.ctrl) };
            let f = freq * bend * vexp2(cents * c(1.0 / 1200.0));

            // ---- osciladores ou motor ----
            let (mut l, mut rr);
            if analog {
                let mut s = [[c(0.0); 4]; 2];
                for j in 0..vezes {
                    let (p, q) = banco.passo(&banco_k, b, ctrl, f, freq, freq2);
                    (s[0][j], s[1][j]) = (p, q);
                }
                let [d0, d1] = &mut desce;
                (l, rr) = match (d0, d1) {
                    (Desce::Max(a), Desce::Max(b)) => (a.run(s[0]), b.run(s[1])),
                    _ => (s[0][0], s[1][0]),
                };
            } else {
                let env = fe.max(amp * c(0.5));
                // uma amostra do motor (o centro ou a cópia de um lado) em todas as pistas
                macro_rules! passo_motor {
                    ($motor:expr, $desce:expr, $ext:expr, $f:expr, $vivas:expr) => {
                        if let Some(m) = &mut $motor {
                            let mut s = [c(0.0); 4];
                            for z in s[..vezes].iter_mut() {
                                *z = m.tick(&fixo, $ext, ids, $vivas, $f, ctrl, env);
                            }
                            match &mut $desce {
                                Desce::Nao => s[0],
                                Desce::Eco(d) => d.run([s[0], s[1]]),
                                Desce::Max(d) => d.run(s),
                            }
                        } else {
                            // uma voz por vez
                            let (mut fa, mut ca, mut ea, mut y) = ([0f32; LMAX], [0f32; LMAX], [0f32; LMAX], [0f32; LMAX]);
                            $f.store(&mut fa);
                            ctrl.store(&mut ca);
                            env.store(&mut ea);
                            for (j, &i) in ids.iter().enumerate() {
                                if $vivas >> j & 1 == 0 {
                                    continue;
                                }
                                let ex = &mut $ext[i];
                                if self.engine == Engine::Resynth {
                                    y[j] = motores::ressintese::<V>(ex, &fixo, fa[j], ca[j]);
                                    continue;
                                }
                                let mut s = [0f32; 4];
                                for z in s[..vezes].iter_mut() {
                                    *z = ex.tick(self.engine, sub, self.table, fa[j], ca[j], ea[j], fixo.sr);
                                }
                                y[j] = match vezes {
                                    4 => ex.os.run(s),
                                    2 => ex.os2.run([s[0], s[1]]),
                                    _ => s[0],
                                };
                            }
                            V::load(&y)
                        }
                    };
                }
                let y = passo_motor!(motor, desce[0], ext, f, vivas);
                (l, rr) = (y, y);
                if copias {
                    // corpo: duas cópias desafinadas, uma de cada lado, com o som inteiro no centro
                    let [xa, xb] = &mut *ext_lados;
                    let sa = passo_motor!(motor_l[0], desce_l[0], xa, f * c(1.0 - abre), vivas & com_copias);
                    let sb = passo_motor!(motor_l[1], desce_l[1], xb, f * c(1.0 + abre * 0.83), vivas & com_copias);
                    let g = c(nivel) * (c(0.3) + c(0.7) * ((f - c(70.0)) * c(1.0 / 180.0)).max(c(0.0)).min(c(1.0)));
                    let n = c(1.0) / (c(1.0) + c(0.7) * g * g).raiz();
                    l = com_lados.sel((y + g * (c(0.92) * sa + c(0.25) * sb)) * n, y);
                    rr = com_lados.sel((y + g * (c(0.92) * sb + c(0.25) * sa)) * n, y);
                }
            }
            // ruído (todos os motores)
            if self.noise_level > 0.0 {
                let mut a = [0f32; LMAX];
                for (z, &i) in a.iter_mut().zip(ids) {
                    let v = &mut vz[i];
                    v.rng ^= v.rng << 13;
                    v.rng ^= v.rng >> 17;
                    v.rng ^= v.rng << 5;
                    *z = ((v.rng as f32 / u32::MAX as f32) * 2.0 - 1.0) * self.noise_level;
                }
                let n = V::load(&a);
                l = l + n;
                rr = rr + n;
            }
            // passa-altas antes do filtro
            if let Some(k) = &b.hp {
                let k = [c(k.k), c(k.a1), c(k.a2), c(k.a3)];
                l = vsvf3(&mut hp[0], l, &k).2;
                rr = vsvf3(&mut hp[1], rr, &k).2;
            }
            // DRIVE antes do filtro
            if b.drive > 0.0 {
                l = satura(&mut sat_drive, l, 0, drive_g, drive_out);
                rr = satura(&mut sat_drive, rr, 1, drive_g, drive_out);
            }
            // OVERLOAD: a última saída do filtro volta na entrada e satura (o laço do Minimoog)
            if b.overload > 0.0 {
                l = vtanh((l + ov_k * ov_fb[0]) * ov_gi) * ov_go;
                rr = vtanh((rr + ov_k * ov_fb[1]) * ov_gi) * ov_go;
            }
            // ---- filtro ----
            if self.filter_on {
                let keytrack = vexp2(c(b.kt) * vlog2(f * c(1.0 / 261.6)));
                let env_oct = c(x.fenv_amt) * fe * c(b.fe_sign) * c(7.0);
                let vel_oct = (vel - c(0.7)) * c(0.6) * c(b.vel_filter) + ((vel - c(0.75)) * c(self.realismo * 0.8) + drift * c(self.realismo * 0.07));
                let acc_oct = c(self.accent) * acc_cap * c(2.5);
                let fc = (c(self.cutoff) * keytrack.min(c(b.kt_lim)).max(c(1.0 / b.kt_lim)) * vexp2(env_oct + c(x.cut_oct) + vel_oct + acc_oct + c(self.analog * 0.08 + self.realismo * 0.1) * cut_var + tol_oct))
                    .max(c(20.0))
                    .min(c(sr * 0.45));
                let g = c(PI) * fc / c(sr);
                match self.filter {
                    Filter::Ladder => {
                        let g = c(1.0) - vexp(c(-TAU) * (fc / c(sr * 2.0)).min(c(0.45)), rapido);
                        if b.slope == 0 {
                            l = vladder(&mut lad[0], l, g, x.res);
                            rr = vladder(&mut lad[1], rr, g, x.res);
                        } else {
                            l = vladder_tap(&mut lad[0], l, g, x.res, b.slope);
                            rr = vladder_tap(&mut lad[1], rr, g, x.res, b.slope);
                        }
                    }
                    Filter::Lp24 => {
                        let g = g.tan_filter();
                        let k1 = vcoef(g, c(0.54));
                        let k2 = vcoef(g, c(0.7 + x.res * 12.0));
                        let y = vsvf3(&mut svf[0], l, &k1).0;
                        l = vtanh(vsvf3(&mut svf[1], y, &k2).0 * c(0.9)) / c(0.9);
                        let y = vsvf3(&mut svf[2], rr, &k1).0;
                        rr = vtanh(vsvf3(&mut svf[3], y, &k2).0 * c(0.9)) / c(0.9);
                    }
                    Filter::Lp12 => {
                        let k = vcoef(g.tan_filter(), c(0.6 + x.res * 9.0));
                        l = vsvf3(&mut svf[0], l, &k).0;
                        rr = vsvf3(&mut svf[1], rr, &k).0;
                    }
                    Filter::BandPass => {
                        let k = vcoef(g.tan_filter(), c(0.9 + x.res * 12.0));
                        l = vsvf3(&mut svf[0], l, &k).1 * c(1.5);
                        rr = vsvf3(&mut svf[1], rr, &k).1 * c(1.5);
                    }
                    Filter::HighPass => {
                        let k = vcoef(g.tan_filter(), c(0.6 + x.res * 12.0));
                        l = vsvf3(&mut svf[0], l, &k).2;
                        rr = vsvf3(&mut svf[1], rr, &k).2;
                    }
                    _ => {
                        // filtros de época (vafilter.rs)
                        let m = epoca.unwrap();
                        let (hq, fiel) = (self.filter_hq || self.filter_fiel, self.filter_fiel);
                        let g = if hq { (c(PI) * fc / c(2.0 * sr)).min(c(1.5)).tan_filter() } else { g.tan_filter() };
                        l = vepoca_run(m, &mut lad[0], &mut ep_xp[0], l, g, x.res, hq, fiel);
                        rr = vepoca_run(m, &mut lad[1], &mut ep_xp[1], rr, g, x.res, hq, fiel);
                    }
                }
            }
            if b.overload > 0.0 {
                ov_fb = [l.sem(vabs(l).lt(c(1e-20))), rr.sem(vabs(rr).lt(c(1e-20)))];
            }
            // modulador em anel depois do filtro (CS-80)
            if self.ring_depth > 0.0 {
                let depth = self.ring_depth.clamp(0.0, 1.0);
                let e = if self.ring_env != 0.0 { vpow2(c(self.ring_env) * fe * c(4.0), rapido) } else { c(1.0) };
                let speed = (c(self.ring_speed) * e).min(c(RING_MAX_HZ));
                ring_ph = vfract(ring_ph + speed / c(sr));
                let m = c(1.0 - depth) + c(depth) * vsin_fase(ring_ph, rapido);
                l = l * m;
                rr = rr * m;
            }
            // circuito: satura de leve os picos da ressonância
            l = satura(&mut sat_out, l, 0, c(0.8), c(1.25));
            rr = satura(&mut sat_out, rr, 1, c(0.8), c(1.25));
            if real {
                // `enche_grave`
                let k = c(self.realismo) * ((c(210.0) - f) * c(1.0 / 130.0)).max(c(0.0)).min(c(1.0));
                l = l + k * l * l * (c(0.3) + c(0.3) * l);
                rr = rr + k * rr * rr * (c(0.3) + c(0.3) * rr);
            }
            let acc_g = c(1.0) + c(self.accent * 0.9) * acc_env;
            let g = amp * (c(1.0 - b.vel_amp) + c(b.vel_amp) * vel) * c(0.33) * acc_g;
            gh[t % G_HIST] = g;
            let g = gh[(t + G_HIST - atraso) % G_HIST];
            if real || tol {
                l = l * pan[0];
                rr = rr * pan[1];
            }
            last = [l * g, rr * g];
            // soma na ordem das vozes, como o motor de sempre (assim sai igual bit a bit)
            last[0].store(&mut soma);
            for (j, z) in soma[..ids.len()].iter().enumerate() {
                if vivas >> j & 1 != 0 {
                    out_l[t] += z;
                }
            }
            last[1].store(&mut soma);
            for (j, z) in soma[..ids.len()].iter().enumerate() {
                if vivas >> j & 1 != 0 {
                    out_r[t] += z;
                }
            }
        }

        // ---- pistas -> vozes (o resto do estado de quem acabou é zerado na próxima nota) ----
        macro_rules! devolve {
            ($($c:ident),*) => { $(solta($c, vz, ids, |v, x| v.$c = x);)* };
        }
        devolve!(freq, freq2, drift, drift_target, vib_time, acc_env, acc_cap, ring_ph);
        solta(amp_v, vz, ids, |v, x| v.amp.v = x);
        solta(amp_s, vz, ids, |v, x| v.amp.stage = x as u8);
        solta(fe_v, vz, ids, |v, x| v.fenv.v = x);
        solta(fe_s, vz, ids, |v, x| v.fenv.stage = x as u8);
        if analog {
            for k in 0..n_osc {
                solta(banco.ph[k], vz, ids, |v, x| v.osc[k].ph = x);
                solta(banco.slave[k], vz, ids, |v, x| v.osc[k].slave = x);
                solta(banco.tri[k], vz, ids, |v, x| v.osc[k].tri = x);
                solta(banco.fb[k], vz, ids, |v, x| v.osc[k].fb = x);
            }
            solta(banco.ph2, vz, ids, |v, x| v.osc2.ph = x);
            solta(banco.tri2, vz, ids, |v, x| v.osc2.tri = x);
            if b.osc3.0 > 0.0 {
                solta(banco.ph3, vz, ids, |v, x| v.osc3.ph = x);
                solta(banco.tri3, vz, ids, |v, x| v.osc3.tri = x);
            }
            solta(banco.sub_ph, vz, ids, |v, x| v.sub_ph = x);
        }
        if b.overload > 0.0 {
            for ch in 0..2 {
                solta(ov_fb[ch], vz, ids, |v, x| v.ov_fb[ch] = x);
            }
        }
        if escada || epoca.is_some() {
            for ch in 0..2 {
                for k in 0..8 {
                    solta(lad[ch][k], vz, ids, |v, x| v.s[ch][k] = x);
                }
            }
        }
        if epoca.is_some() {
            for ch in 0..2 {
                solta(ep_xp[ch], vz, ids, |v, x| v.xp[ch] = x);
            }
        }
        for j in 0..n_svf {
            for k in 0..2 {
                solta(svf[j][k], vz, ids, |v, x| v.svf[j][k] = x);
            }
        }
        if b.hp.is_some() {
            for j in 0..2 {
                for k in 0..2 {
                    solta(hp[j][k], vz, ids, |v, x| v.hp[j][k] = x);
                }
            }
        }
        solta(last[0], vz, ids, |v, x| v.last[0] = x);
        solta(last[1], vz, ids, |v, x| v.last[1] = x);
        let n = q.len();
        for t in n.saturating_sub(G_HIST)..n {
            solta(gh[t % G_HIST], vz, ids, |v, x| v.g_hist[(v.g_w as usize + t) % G_HIST] = x);
        }
        for (j, &i) in ids.iter().enumerate() {
            if vivas >> j & 1 != 0 {
                solta_motor!(j);
            }
            let v = &mut vz[i];
            for ch in 0..2 {
                if osc4 {
                    if let Desce::Max(d) = &desce[ch] {
                        d.solta2(&mut v.os_osc, j, ch);
                    }
                }
                match &sat_drive {
                    Sat::Eco(o) => o[ch].solta(&mut v.os2_drive, j, ch),
                    Sat::Max(o) => o[ch].solta(&mut v.os_drive, j, ch),
                    Sat::Nao => {}
                }
                match &sat_out {
                    Sat::Eco(o) => o[ch].solta(&mut v.os2_out, j, ch),
                    Sat::Max(o) => o[ch].solta(&mut v.os_out, j, ch),
                    Sat::Nao => {}
                }
            }
            v.g_w = ((v.g_w as usize + n) % G_HIST) as u8;
            v.drift_t += dr_ja;
            v.active = v.amp.stage != 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Toca notas que entram, saem e roubam vozes, em blocos de tamanhos diferentes.
    fn toca(simd: u8, ajuste: &dyn Fn(&mut KvSynth)) -> (Vec<f32>, [u64; 2]) {
        let mut s = KvSynth::new(48_000.0);
        s.cutoff = 1800.0;
        s.resonance = 0.6;
        s.filter_env = 0.4;
        s.attack = 0.01;
        s.decay = 0.3;
        s.sustain = 0.6;
        s.release = 0.08;
        ajuste(&mut s);
        s.simd = simd;
        let mut som = Vec::new();
        let (mut l, mut r) = ([0f32; 480], [0f32; 480]);
        for b in 0..160usize {
            if b % 7 == 0 {
                s.note_on(30 + (b * 11 % 70) as u8, 40 + (b % 80) as u8);
            }
            if b % 7 == 5 && b % 3 != 0 {
                s.note_off(30 + ((b - 5) * 11 % 70) as u8);
            }
            let n = [480, 64, 129, 37][b % 4];
            s.render_block_simd(&mut l[..n], &mut r[..n]);
            som.extend_from_slice(&l[..n]);
            som.extend_from_slice(&r[..n]);
        }
        (som, s.simd_quadros)
    }

    #[test]
    fn vozes_juntas_soam_iguais_bit_a_bit() {
        type Ajuste = (&'static str, fn(&mut KvSynth));
        let casos: Vec<Ajuste> = vec![
            ("saw lp24", |_| {}),
            ("saw unison lp12", |s| { s.unison = 3; s.filter = Filter::Lp12; }),
            ("escada com drive", |s| { s.filter = Filter::Ladder; s.drive = 0.8; s.resonance = 1.0; }),
            ("sem filtro", |s| s.filter_on = false),
            ("pulse com lfo", |s| { s.wave = Wave::Pulse; s.lfo_dest = LfoDest::OscCtrl; s.lfo_amount = 0.9; }),
            ("super saw com lfo no corte", |s| { s.wave = Wave::SuperSaw; s.osc_ctrl = 0.7; s.lfo_dest = LfoDest::Cutoff; s.lfo_amount = 0.5; s.lfo_shape = LfoShape::SampleHold; }),
            ("sync com envelope", |s| { s.env_ctrl = 0.8; s.unison = 1; }),
            ("sync fixo", |s| s.osc_ctrl = 0.45),
            ("vibrato, glide e bend", |s| { s.vibrato = Vibrato::Delay; s.vib_delay = 0.1; s.glide = 0.1; s.mono = true; s.bend_cents = 130.0; s.osc_env = 0.3; }),
            ("acento e envelope proprio", |s| { s.accent = 0.8; s.fenv_own = true; s.fenv_decay = 0.1; s.fenv_sustain = 0.1; s.fenv_invert = true; }),
            ("morph", |s| { s.morph_src = [1.0, 0.4, 0.0]; s.morph[0] = [0.5, 0.3, 0.4, 0.2, 0.3, 0.0]; s.morph[1][MORPH_CUTOFF] = -0.6; }),
            ("triangulo, bp", |s| { s.wave = Wave::Triangle; s.osc_ctrl = 0.4; s.filter = Filter::BandPass; }),
            ("seno com realimentacao, hp", |s| { s.wave = Wave::Sine; s.osc_ctrl = 0.7; s.filter = Filter::HighPass; s.cutoff = 300.0; }),
            ("esaw com osc 2 e sub", |s| { s.wave = Wave::ESaw; s.osc_ctrl = 0.3; s.osc2_level = 0.6; s.osc2_wave = Osc2Wave::Triangle; s.sub_level = 0.5; }),
            ("esquare com anel", |s| { s.wave = Wave::ESquare; s.osc2_level = 0.6; s.osc2_wave = Osc2Wave::Ring; s.ring_depth = 0.7; s.ring_speed = 90.0; s.ring_env = 0.4; }),
            ("ruido, passa-altas e filtro de epoca", |s| { s.noise_level = 0.4; s.hp_cutoff = 200.0; s.filter = Filter::Ms20; s.drive = 0.5; }),
            ("duo", |s| { s.mono = true; s.duo = true; s.glide = 0.05; }),
            ("ssm leve com drive", |s| { s.filter = Filter::Ssm; s.drive = 0.6; s.resonance = 0.9; }),
            ("cem alta", |s| { s.filter = Filter::Cem; s.filter_hq = true; s.resonance = 1.0; }),
            ("ir3109 leve", |s| { s.filter = Filter::Ir3109; s.filter_env = 0.8; }),
            ("diodo alta com acento", |s| { s.filter = Filter::Diode; s.filter_hq = true; s.accent = 0.7; s.resonance = 0.95; }),
            ("arp leve", |s| { s.filter = Filter::Arp; s.lfo_dest = LfoDest::Cutoff; s.lfo_amount = 0.6; }),
            ("digital alta", |s| { s.filter = Filter::Digital; s.filter_hq = true; }),
            ("sem e cs80 alta", |s| { s.filter = Filter::Cs80; s.filter_hq = true; }),
            ("ms20 fiel", |s| { s.filter = Filter::Ms20; s.filter_hq = true; s.filter_fiel = true; s.resonance = 0.9; s.drive = 0.6; }),
            ("sem fiel", |s| { s.filter = Filter::Sem; s.filter_hq = true; s.filter_fiel = true; s.filter_env = 0.7; }),
            ("cs80 fiel", |s| { s.filter = Filter::Cs80; s.filter_hq = true; s.filter_fiel = true; s.resonance = 1.0; }),
            ("ssm fiel", |s| { s.filter = Filter::Ssm; s.filter_hq = true; s.filter_fiel = true; s.resonance = 1.0; s.drive = 0.5; }),
            ("diodo fiel com acento", |s| { s.filter = Filter::Diode; s.filter_hq = true; s.filter_fiel = true; s.accent = 0.7; s.resonance = 0.95; }),
            ("digital fiel", |s| { s.filter = Filter::Digital; s.filter_hq = true; s.filter_fiel = true; }),
            ("tolerancia das vozes", |s| { s.tolerancia = 1.0; s.filter_env = 0.6; }),
            ("tolerancia com realismo e escada", |s| { s.tolerancia = 0.7; s.realismo = 0.6; s.filter = Filter::Ladder; s.resonance = 0.8; }),
            ("tolerancia com filtro de epoca fiel", |s| { s.tolerancia = 1.0; s.filter = Filter::Ir3109; s.filter_hq = true; s.filter_fiel = true; }),
            ("tolerancia com envelope parado", |s| { s.tolerancia = 0.5; s.fenv_own = true; s.fenv_decay = 45.0; s.unison = 2; }),
        ];
        for (nome, f) in &casos {
            for os in 0..3 {
                confere(nome, &|s| { f(s); s.oversample = os; });
            }
        }
    }

    fn confere(nome: &str, f: &dyn Fn(&mut KvSynth)) {
        {
            let (base, q) = toca(0, f);
            assert_eq!(q[1], 0);
            assert!(base.iter().any(|x| x.abs() > 0.01), "{nome}: mudo");
            for n in [4, 8] {
                let (som, q) = toca(n, f);
                assert!(q[1] > 0 && q[0] == 0, "{nome}: o SIMD não entrou");
                let dif = base.iter().zip(&som).position(|(a, b)| a.to_bits() != b.to_bits());
                assert_eq!(dif, None, "{nome}, {n} vozes por vez");
            }
        }
    }

    const MOTORES: [Engine; 21] = [
        Engine::Wavetable, Engine::Fm, Engine::PhaseDist, Engine::Additive, Engine::Granular, Engine::Physical, Engine::Fm4,
        Engine::RingAm, Engine::Dco, Engine::Ppg, Engine::Vector, Engine::La, Engine::Ipd, Engine::Ensemble, Engine::Formant,
        Engine::FilterBank, Engine::Coupled, Engine::Noise, Engine::Resynth, Engine::VcoSub, Engine::Vpm,
    ];

    #[test]
    fn todos_os_motores_soam_iguais_bit_a_bit_nos_tres_modos() {
        std::thread::scope(|sc| {
            for eng in MOTORES {
                sc.spawn(move || {
                    for (i, w) in [Wave::Saw, Wave::SuperSaw, Wave::Pulse, Wave::Triangle, Wave::Sine].into_iter().enumerate() {
                        for os in 0..3 {
                            confere(&format!("{eng:?}, forma {i}, sobreamostragem {os}"), &|s| {
                                s.engine = eng;
                                s.wave = w;
                                s.table = [0, 3, 21, 45, 62][i];
                                s.osc_ctrl = [0.3, 0.9, 0.55, 0.7, 0.15][i];
                                s.env_ctrl = [0.0, 0.3][i % 2];
                                s.oversample = os;
                            });
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn com_realismo_tambem_e_igual_bit_a_bit() {
        std::thread::scope(|sc| {
            for eng in MOTORES.into_iter().chain([Engine::Analog]) {
                sc.spawn(move || {
                    for os in 0..3 {
                        for uni in [0, 2] {
                            confere(&format!("{eng:?}, sobreamostragem {os}, unison {uni}"), &|s| {
                                s.engine = eng;
                                s.wave = Wave::Saw;
                                s.realismo = 0.8;
                                s.unison = uni;
                                s.osc_ctrl = 0.4;
                                s.oversample = os;
                            });
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn modo_rapido_muda_pouco() {
        for eng in [Engine::Fm, Engine::RingAm, Engine::Ipd, Engine::PhaseDist, Engine::Ensemble] {
            let f = |s: &mut KvSynth| { s.engine = eng; s.osc_ctrl = 0.4; };
            let (a, _) = toca(0, &f);
            let (b, _) = toca(8, &|s| { f(s); s.simd_rapido = true; });
            let d = a.iter().zip(&b).fold(0f32, |m, (x, y)| m.max((x - y).abs()));
            assert!(d < 1e-3, "{eng:?}: {d}");
        }
    }

    #[test]
    fn fora_do_prototipo_toca_uma_voz_por_vez() {
        let f = |s: &mut KvSynth| s.arp = Arp::Up;
        let (base, _) = toca(0, &f);
        let (som, q) = toca(8, &f);
        assert_eq!(q[1], 0);
        assert!(base == som);
    }

    /// FIDELIDADE MOOG (0.57.0): o 3º oscilador (cada forma), a escada de 18/12/6 dB e o OVERLOAD
    /// vão com as vozes juntas, iguais bit a bit ao caminho de uma voz, nos três modos da
    /// SOBREAMOSTRAGEM
    #[test]
    fn fidelidade_moog_vozes_juntas_iguais_bit_a_bit() {
        type Ajuste = (&'static str, fn(&mut KvSynth));
        let casos: [Ajuste; 9] = [
            ("3o oscilador serra", |s| { s.osc3_level = 0.8; s.osc3_semis = 7.0; s.osc3_cents = 5.0; }),
            ("3o oscilador pulso", |s| { s.osc3_level = 0.8; s.osc3_wave = Osc2Wave::Pulse; s.osc3_semis = -12.0; }),
            ("3o oscilador tri", |s| { s.osc3_level = 1.0; s.osc3_wave = Osc2Wave::Triangle; s.osc2_level = 0.5; }),
            ("3o oscilador seno", |s| { s.osc3_level = 0.6; s.osc3_wave = Osc2Wave::Sine; s.osc3_semis = 24.0; }),
            ("escada de 18 dB", |s| { s.filter = Filter::Ladder; s.ladder_slope = 1; s.resonance = 0.8; }),
            ("escada de 12 dB", |s| { s.filter = Filter::Ladder; s.ladder_slope = 2; }),
            ("escada de 6 dB", |s| { s.filter = Filter::Ladder; s.ladder_slope = 3; s.resonance = 1.0; }),
            ("overload", |s| { s.filter = Filter::Ladder; s.overload = 0.8; s.resonance = 0.9; }),
            ("tudo com drive", |s| { s.osc3_level = 0.6; s.filter = Filter::Ladder; s.ladder_slope = 1; s.overload = 0.5; s.drive = 0.4; }),
        ];
        std::thread::scope(|sc| {
            for (nome, f) in casos {
                sc.spawn(move || {
                    for os in 0..3u8 {
                        let g = |s: &mut KvSynth| { f(s); s.oversample = os; };
                        let (base, _) = toca(0, &g);
                        for n in [4u8, 8] {
                            let (som, q) = toca(n, &g);
                            assert!(q[1] > 0, "{nome} {os}: não juntou as vozes");
                            assert!(base == som, "{nome} ({n} pistas, modo {os}): som diferente");
                        }
                    }
                });
            }
        });
        // no motor WAVETABLE o 3º oscilador não toca, e o som é o mesmo
        let (a, _) = toca(8, &|s: &mut KvSynth| s.engine = Engine::Wavetable);
        let (b, _) = toca(8, &|s: &mut KvSynth| { s.engine = Engine::Wavetable; s.osc3_level = 1.0; });
        assert!(a == b);
    }
}
