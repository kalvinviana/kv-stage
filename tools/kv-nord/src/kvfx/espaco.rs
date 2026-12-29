//! Eco e reverb.

use super::*;

// ---------------------------------------------------------------- DELAY

pub(super) struct Echo {
    pub(super) d: [Delay; 2],
    pub(super) time: f32,
    pub(super) lp: [OnePole; 2],
    pub(super) hp: [OnePole; 2],
    /// deslize do tempo (4 Hz) e o tom da repetição (6,5 kHz / 90 Hz), fixos pela taxa
    pub(super) k_time: f32,
    pub(super) a_lp: f32,
    pub(super) a_hp: f32,
}

impl Echo {
    pub(super) fn new(sr: f32) -> Self {
        let n = (sr * 2.6) as usize;
        Self {
            d: [Delay::new(n), Delay::new(n)],
            time: 375.0,
            lp: [OnePole::default(); 2],
            hp: [OnePole::default(); 2],
            k_time: 1.0 - pole(sr, 4.0),
            a_lp: pole(sr, 6500.0),
            a_hp: pole(sr, 90.0),
        }
    }
    pub(super) fn clear(&mut self) {
        self.d[0].clear();
        self.d[1].clear();
    }
    #[inline]
    pub(super) fn run(&mut self, x: [f32; 2], ms: f32, fb: f32, mix: f32, pp: bool, sr: f32) -> [f32; 2] {
        // tempo muda deslizando (como fita), sem estalos
        self.time += (ms - self.time) * self.k_time;
        let d = self.time * sr / 1000.0;
        let wl = self.d[0].read(d);
        let wr = self.d[1].read(d);
        let (a_lp, a_hp) = (self.a_lp, self.a_hp);
        let tone = |c: usize, v: f32, s: &mut Self| {
            let l = s.lp[c].lp(v, a_lp);
            let h = s.hp[c].lp(l, a_hp);
            l - h
        };
        let fl = tone(0, wl, self);
        let fr = tone(1, wr, self);
        let fb = fb.min(0.98);
        if pp {
            let mono = 0.5 * (x[0] + x[1]);
            self.d[0].push((mono + fr * fb).ftanh());
            self.d[1].push((fl * fb).ftanh());
        } else {
            self.d[0].push((x[0] + fl * fb).ftanh());
            self.d[1].push((x[1] + fr * fb).ftanh());
        }
        let dg = (2.0 * (1.0 - mix)).min(1.0);
        let wg = (2.0 * mix).min(1.0);
        [x[0] * dg + wl * wg, x[1] * dg + wr * wg]
    }
}

// ---------------------------------------------------------------- REVERB algorítmico

pub(super) const FDN_N: usize = 8;
pub(super) const FDN_BASE: [usize; FDN_N] = [1499, 1693, 1879, 2083, 2269, 2459, 2687, 2903];
pub(super) const DIFF_BASE: [usize; 4] = [142, 107, 379, 277];
pub(super) const ER_TAPS: [(f32, f32, f32); 10] = [
    (4.3, 0.84, 0.62),
    (6.9, 0.71, 0.80),
    (9.8, 0.66, 0.52),
    (12.2, 0.58, 0.71),
    (15.7, 0.47, 0.49),
    (19.1, 0.44, 0.55),
    (23.8, 0.36, 0.41),
    (28.4, 0.30, 0.38),
    (33.0, 0.24, 0.29),
    (39.6, 0.19, 0.22),
];
pub(super) struct Plate {
    pub(super) sr: f32,
    pub(super) pre: Delay,
    pub(super) er: Delay,
    pub(super) diff: [Delay; 4],
    pub(super) lines: [Delay; FDN_N],
    pub(super) damp: [OnePole; FDN_N],
    pub(super) len: [f32; FDN_N],
    /// atraso das linhas sem modulação já repartido (`Delay::fixed`)
    pub(super) len_fixed: [(usize, f32); FDN_N],
    pub(super) g: [f32; FDN_N],
    pub(super) damp_a: f32,
    pub(super) mod_lfo: Lfo,
    pub(super) mod_depth: f32,
    pub(super) predelay: f32,
    pub(super) er_scale: f32,
    pub(super) er_level: f32,
    pub(super) size: f32,
    pub(super) out_lp: [OnePole; 2],
    pub(super) out_lp_a: f32,
    pub(super) out_shelf: [Biquad; 2],
    // mola
    pub(super) spring: bool,
    pub(super) chirp: [[Ap1; 12]; 2],
    pub(super) spring_d: [Delay; 2],
    pub(super) spring_lp: [OnePole; 2],
    pub(super) spring_hp: [Biquad; 2],
    pub rt60: f32,
    // pré-calculados em `configure` (antes eram refeitos a cada amostra)
    pub(super) er_idx: [(usize, usize); 10],
    pub(super) diff_len: [usize; 4],
    pub(super) spring_len: [f32; 2],
    pub(super) spring_g: f32,
    pub(super) spring_lp_a: f32,
}

impl Plate {
    pub(super) fn new(sr: f32) -> Self {
        let k = sr / 44_100.0;
        let maxs = 1.6 * k;
        Self {
            sr,
            pre: Delay::new((sr * 0.12) as usize),
            er: Delay::new((sr * 0.12) as usize),
            diff: DIFF_BASE.map(|n| Delay::new((n as f32 * maxs) as usize + 8)),
            lines: FDN_BASE.map(|n| Delay::new((n as f32 * maxs) as usize + 64)),
            damp: [OnePole::default(); FDN_N],
            len: [0.0; FDN_N],
            len_fixed: [(0, 0.0); FDN_N],
            g: [0.0; FDN_N],
            damp_a: 0.3,
            mod_lfo: Lfo::default(),
            mod_depth: 0.0,
            predelay: 0.0,
            er_scale: 1.0,
            er_level: 0.4,
            size: 1.0,
            out_lp: [OnePole::default(); 2],
            out_lp_a: 0.0,
            out_shelf: [Biquad::flat(); 2],
            spring: false,
            chirp: [[Ap1::default(); 12]; 2],
            spring_d: [Delay::new((sr * 0.08) as usize), Delay::new((sr * 0.08) as usize)],
            spring_lp: [OnePole::default(); 2],
            spring_hp: [Biquad::hp(sr, 180.0, 0.7); 2],
            rt60: 1.0,
            er_idx: [(0, 0); 10],
            diff_len: [2; 4],
            spring_len: [0.0331 * sr, 0.0377 * sr],
            spring_g: 0.0,
            spring_lp_a: pole(sr, 4200.0),
        }
    }

    pub(super) fn clear(&mut self) {
        self.pre.clear();
        self.er.clear();
        for d in self.diff.iter_mut().chain(self.lines.iter_mut()).chain(self.spring_d.iter_mut()) {
            d.clear();
        }
    }

    pub(super) fn configure(&mut self, t: Reverb, color: Color) {
        // (tamanho, RT60 s, pré-atraso ms, reflexões, amortecimento dos agudos)
        let (size, rt, pre, er, damp): (f32, f32, f32, f32, f32) = match t {
            Reverb::Booth => (0.38, 0.55, 2.0, 0.55, 0.35),
            Reverb::Room => (0.55, 0.95, 6.0, 0.5, 0.40),
            Reverb::Spring => (0.6, 2.2, 0.0, 0.0, 0.5),
            Reverb::Hall => (1.05, 2.6, 22.0, 0.28, 0.45),
            Reverb::Cathedral => (1.5, 5.2, 34.0, 0.2, 0.5),
            _ => (0.8, 1.6, 12.0, 0.36, 0.38), // Stage
        };
        let damp = match color {
            Color::Bright => damp * 0.45,
            Color::Dark => (damp * 1.7).min(0.85),
            _ => damp,
        };
        self.spring = t == Reverb::Spring;
        self.size = size;
        self.rt60 = rt;
        self.damp_a = damp;
        self.predelay = pre * self.sr / 1000.0;
        self.er_scale = size.max(0.3);
        self.er_level = er;
        self.mod_depth = if color == Color::Chorale { 14.0 } else { 3.0 } * self.sr / 44_100.0;
        self.out_lp_a = if color == Color::Dark { pole(self.sr, 4200.0) } else { 0.0 };
        let sh = if color == Color::Bright { Biquad::shelf(self.sr, 5000.0, 2.5, true) } else { Biquad::flat() };
        self.out_shelf = [sh, sh];
        let k = self.sr / 44_100.0;
        for i in 0..FDN_N {
            self.len[i] = FDN_BASE[i] as f32 * size * k;
            self.len_fixed[i] = self.lines[i].fixed(self.len[i]);
            self.g[i] = 10f32.powf(-3.0 * self.len[i] / (rt * self.sr));
        }
        let ms = self.sr / 1000.0;
        for (e, &(t, _, _)) in self.er_idx.iter_mut().zip(ER_TAPS.iter()) {
            *e = ((t * self.er_scale * ms) as usize, ((t * 1.13 + 0.9) * self.er_scale * ms) as usize);
        }
        let k = self.sr / 44_100.0 * self.size.clamp(0.5, 1.4);
        for (l, &b) in self.diff_len.iter_mut().zip(DIFF_BASE.iter()) {
            *l = (b as f32 * k).max(2.0) as usize;
        }
        self.spring_g = 10f32.powf(-3.0 * self.spring_len[0] / (self.rt60 * self.sr));
    }

    #[inline]
    pub(super) fn run(&mut self, x: [f32; 2]) -> [f32; 2] {
        let mono = 0.5 * (x[0] + x[1]);
        if self.spring {
            return self.run_spring(mono);
        }
        self.pre.push(mono);
        let input = if self.predelay >= 1.0 { self.pre.read(self.predelay) } else { mono };
        // reflexões iniciais
        self.er.push(input);
        let (mut el, mut er) = (0.0, 0.0);
        for (&(il, ir), &(_, gl, gr)) in self.er_idx.iter().zip(ER_TAPS.iter()) {
            el += self.er.tap(il) * gl;
            er += self.er.tap(ir) * gr;
        }
        // difusão de entrada
        let mut d = input;
        for (i, line) in self.diff.iter_mut().enumerate() {
            let len = self.diff_len[i];
            let z = line.tap(len);
            let v = d + 0.62 * z;
            line.push(v);
            d = z - 0.62 * v;
        }
        // FDN 8 linhas com Hadamard
        let ph = self.mod_lfo.tick(0.6, self.sr);
        let mut o = [0f32; FDN_N];
        for i in 0..FDN_N {
            // só 1 linha em 3 tem o atraso modulado; as outras leem num ponto fixo
            let v = if i % 3 == 0 {
                self.lines[i].read(self.len[i] + self.mod_depth * sin1(ph + i as f32 * 0.13))
            } else {
                self.lines[i].read_fixed(self.len_fixed[i])
            };
            o[i] = self.damp[i].lp(v, self.damp_a) * self.g[i];
        }
        let mut h = o;
        let mut step = 1;
        while step < FDN_N {
            for i in (0..FDN_N).step_by(step * 2) {
                for j in i..i + step {
                    let (a, b) = (h[j], h[j + step]);
                    h[j] = a + b;
                    h[j + step] = a - b;
                }
            }
            step *= 2;
        }
        let norm = 1.0 / (FDN_N as f32).sqrt();
        for i in 0..FDN_N {
            let inj = if i % 2 == 0 { d } else { -d };
            self.lines[i].push(flush(h[i] * norm + inj * 0.5));
        }
        let ll = o[0] - o[2] + o[4] + o[6] * 0.7 - o[7] * 0.4;
        let lr = o[1] + o[3] - o[5] + o[7] * 0.7 + o[6] * 0.4;
        let mut wl = ll * 0.5 + el * self.er_level;
        let mut wr = lr * 0.5 + er * self.er_level;
        if self.out_lp_a > 0.0 {
            wl = self.out_lp[0].lp(wl, self.out_lp_a);
            wr = self.out_lp[1].lp(wr, self.out_lp_a);
        }
        [self.out_shelf[0].run(wl), self.out_shelf[1].run(wr)]
    }

    #[inline]
    pub(super) fn run_spring(&mut self, mono: f32) -> [f32; 2] {
        // mola: cadeia de passa-tudo forte (o "chirp") com realimentação, banda limitada
        let mut out = [0.0; 2];
        let len = self.spring_len;
        let g = self.spring_g;
        for c in 0..2 {
            let back = self.spring_d[c].read(len[c]);
            let mut y = mono + back * g;
            let a = if c == 0 { 0.62 } else { 0.58 };
            for s in self.chirp[c].iter_mut() {
                y = s.run(y, a);
            }
            let y = self.spring_lp[c].lp(y, self.spring_lp_a);
            let y = self.spring_hp[c].run(y);
            self.spring_d[c].push(flush(y.ftanh()));
            out[c] = y * 0.6;
        }
        out
    }
}
