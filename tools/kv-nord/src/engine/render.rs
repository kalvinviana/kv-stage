//! O bloco de áudio: camadas, seções, MASTER e atraso informado ao HISE.

use super::*;

impl KvEngine {
    /// Como `render_add`, mas o que chega em `left`/`right` é a entrada de áudio (microfone para
    /// o VOCODER): ela é lida, apagada e o instrumento é escrito no lugar.
    /// Sem o vocoder em modo microfone, é igual a `render_add` (o buffer é preservado).
    pub fn render_with_input(&mut self, left: &mut [f32], right: &mut [f32]) {
        if !(self.vocoder.on && self.vocoder.mic) {
            self.render_add(left, right);
            return;
        }
        let n = left.len().min(right.len());
        let mut done = 0;
        while done < n {
            let m = (n - done).min(self.mic.len());
            let (l, r) = (&mut left[done..done + m], &mut right[done..done + m]);
            let g = self.mic_gain;
            for i in 0..m {
                self.mic[i] = g * match self.mic_input {
                    1 => l[i],
                    2 => r[i],
                    _ => 0.5 * (l[i] + r[i]),
                };
            }
            l.fill(0.0);
            r.fill(0.0);
            self.mic_on = true;
            self.render_add(l, r);
            self.mic_on = false;
            done += m;
        }
    }

    /// Taxa de amostragem com que o motor foi criado.
    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    /// Soma tudo em `left`/`right` (não apaga o que já havia).
    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        #[cfg(test)]
        if self.test_panic {
            panic!("erro de teste no render");
        }
        self.apply_params();
        let n = left.len().min(right.len());
        diag::RENDERS.fetch_add(1, Ordering::Relaxed);
        diag::FRAMES.fetch_add(n as u64, Ordering::Relaxed);
        diag::peak(&diag::PEAK_IN, left[..n].iter().fold(0.0f32, |a, x| a.max(x.abs())));
        let mut done = 0;
        while done < n {
            let mut m = (n - done).min(MAX_CHUNK);
            // rampa de volume de camada andando: o pedaço termina no fim do trecho da grade, para
            // o volume de cada amostra não depender do tamanho do bloco (correção 6.5)
            if self.layer_rampando() {
                m = m.min(RAMPA - self.layer_pos);
            }
            // troca da SOBREAMOSTRAGEM tocando: o caminho do som muda de atraso de uma vez, o que
            // estalava. O volume desce em 5 ms, a troca acontece no silêncio, espera 22 ms (os
            // filtros novos começam vazios e a caixa da Leslie ainda repete o degrau) e volta em 5 ms.
            let fading = self.os_target != self.os_level || self.os_gain < 1.0;
            if fading {
                if self.os_target != self.os_level && self.os_gain <= 0.0 {
                    self.set_oversample(self.os_target);
                    self.os_hold = (OS_HOLD_SECONDS * self.sample_rate) as usize;
                }
                m = m.min(64);
                // descendo: o pedaço acaba onde o volume chega a zero, para a troca cair sempre na
                // mesma amostra, com qualquer tamanho de bloco (6.5; achado pelo kv-golden troca_*)
                if self.os_target != self.os_level && self.os_gain > 0.0 {
                    let faltam = (self.os_gain * OS_FADE_SECONDS * self.sample_rate) as usize;
                    m = m.min(faltam.saturating_sub(1).max(1));
                }
            }
            self.render_block(&mut left[done..done + m], &mut right[done..done + m]);
            if fading {
                let step = 1.0 / (OS_FADE_SECONDS * self.sample_rate).max(1.0);
                let down = self.os_target != self.os_level;
                let mut g = self.os_gain;
                for i in done..done + m {
                    if down {
                        g = (g - step).max(0.0);
                    } else if self.os_hold > 0 {
                        self.os_hold -= 1;
                    } else {
                        g = (g + step).min(1.0);
                    }
                    left[i] *= g;
                    right[i] *= g;
                }
                self.os_gain = g;
            }
            self.os_started = true;
            done += m;
        }
        diag::peak(&diag::PEAK_OUT, left[..n].iter().chain(&right[..n]).fold(0.0f32, |a, x| a.max(x.abs())));
        diag::PIANO_STATUS.store(self.piano.status(), Ordering::Relaxed);
        let mut bits = 0u32;
        for i in 0..3 {
            bits |= (self.sec[i].on as u32) << i;
            bits |= (self.sec[i].sleeping as u32) << (3 + i);
        }
        diag::SECTIONS.store(bits, Ordering::Relaxed);
    }

    /// Atraso de cada caminho para todos saírem juntos (6.2): cada camada é atrasada até a camada
    /// mais lenta (sobreamostragem do órgão e do synth) e cada cadeia de efeitos até a mais lenta
    /// (válvula do AMP a 4x). Só conta o que está ligado; sem sobreamostragem nada é atrasado.
    pub(super) fn update_latency(&mut self) {
        let nl = [2usize, 4, 2];
        let mut src = [[0.0f32; 4]; 3];
        let mut on = [[false; 4]; 3];
        for s in 0..3 {
            for l in 0..nl[s] {
                on[s][l] = self.sec[s].on && self.layer_on[s][l];
                src[s][l] = match s {
                    SEC_ORGAN => {
                        let o = if l == 0 { &self.b3 } else { &self.b3_b };
                        if o.oversample { crate::latcomp::lat::OS4 } else { 0.0 }
                    }
                    SEC_SYNTH => {
                        if l == 0 {
                            self.va.latency(self.fm_mode)
                        } else {
                            self.syn_l[l - 1].latency(self.fm_mode_l[l - 1])
                        }
                    }
                    _ => 0.0,
                };
            }
        }
        let top = (0..3).flat_map(|s| (0..4).map(move |l| (s, l))).filter(|&(s, l)| on[s][l]).map(|(s, l)| src[s][l]).fold(0.0f32, f32::max);
        for s in 0..3 {
            for l in 0..4 {
                self.lat_src_d[s][l] = (top - src[s][l]).max(0.0).round() as usize;
            }
        }
        // cadeias em uso: a da seção, ou a de cada camada com LAYER SLCT
        let mut chain_lat = [0.0f32; 9];
        let mut used = [false; 9];
        if self.fx_all_on {
            for s in 0..3 {
                for l in 0..nl[s] {
                    if on[s][l] {
                        let c = if self.fx_layers[s] { fx_chain_of(s, l) } else { s };
                        used[c] = true;
                    }
                }
            }
            for c in 0..9 {
                if c != FX_MASTER {
                    chain_lat[c] = self.fx[c].latency();
                }
            }
        }
        let ctop = (0..9).filter(|&c| used[c]).map(|c| chain_lat[c]).fold(0.0f32, f32::max);
        for c in 0..9 {
            self.lat_chain_d[c] = (ctop - chain_lat[c]).max(0.0).round() as usize;
        }
    }

    /// Volume que a camada quer agora (fader, liga/desliga e MORPH do volume do synth).
    pub(super) fn layer_target(&self, s: usize, l: usize) -> f32 {
        let mut t = if self.layer_on[s][l] { self.layer_gain[s][l] } else { 0.0 };
        // MORPH do volume das camadas do synth: soma ao fader (o fader vale 1,4 no ganho)
        if s == SEC_SYNTH && self.layer_on[s][l] {
            let mv = if l == 0 { self.va.morph_volume() } else { self.syn_l[l - 1].morph_volume() };
            if mv != 0.0 {
                t = morph_layer_gain(t, mv);
            }
        }
        t
    }

    /// Quanto a rampa das camadas anda em cada trecho de RAMPA amostras (10 ms).
    pub(super) fn k_rampa(&self) -> f32 {
        1.0 - (-(RAMPA as f32) / (0.01 * self.sample_rate)).exp()
    }

    /// Alguma rampa de volume de camada ainda anda (ou vai andar no próximo trecho)? Parada é
    /// quando o trecho começa e termina no mesmo valor e o próximo também daria o mesmo.
    pub(super) fn layer_rampando(&self) -> bool {
        let k = self.k_rampa();
        for s in 0..3 {
            for l in 0..4 {
                let (a, b) = (self.layer_seg_a[s][l], self.layer_smooth[s][l]);
                if a != b || b + (self.layer_target(s, l) - b) * k != b {
                    return true;
                }
            }
        }
        false
    }

    pub(super) fn render_block(&mut self, out_l: &mut [f32], out_r: &mut [f32]) {
        let n = out_l.len();
        let quiet_limit = (self.sample_rate * QUIET_SECONDS) as usize;
        self.update_latency();
        let k_smooth = 1.0 - (-1.0 / (0.01 * self.sample_rate)).exp();
        // volume de cada camada (rampa curta ao mexer no fader / ligar e desligar)
        // na grade de RAMPA amostras: no começo de cada trecho calcula o valor do fim dele; o
        // render_add corta o bloco no fim do trecho enquanto alguma rampa anda
        let pos = self.layer_pos;
        let k_rampa = self.k_rampa();
        let mut lg = [[Rampa { a: 0.0, b: 0.0, p: 0 }; 4]; 3];
        for s in 0..3 {
            for l in 0..4 {
                if pos == 0 {
                    let t = self.layer_target(s, l);
                    let a = self.layer_smooth[s][l];
                    self.layer_seg_a[s][l] = a;
                    self.layer_smooth[s][l] = a + (t - a) * k_rampa;
                }
                lg[s][l] = Rampa { a: self.layer_seg_a[s][l], b: self.layer_smooth[s][l], p: pos as u32 };
            }
        }
        self.layer_pos = (pos + n) % RAMPA;
        // amostras Nord das camadas do synth: o synth da camada lê a amostra no lugar do
        // oscilador (o banco novo entra assim que abrir; o anterior é liberado fora do áudio)
        let mut smp = [false; 4];
        for l in 0..4 {
            let bank = if self.syn_smp_on[l].load(Ordering::Acquire) { self.syn_smp[l].current_bank() } else { None };
            smp[l] = bank.is_some();
            let syn = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
            syn.smp_gain = SMP_TRIM / 0.33;
            if let Some(old) = syn.set_sample(bank) {
                self.syn_smp[l].recycle(old);
            }
        }
        let solo = self.solo;
        let target_of = |sec: &Section, s: usize| if sec.on && (solo == 0 || solo & (1 << s) != 0) { sec.gain } else { 0.0 };
        let piano_target = target_of(&self.sec[SEC_PIANO], SEC_PIANO) * PIANO_TRIM;
        let organ_target = target_of(&self.sec[SEC_ORGAN], SEC_ORGAN);
        // synth: deixa de ser calculado quando fica em silêncio sem teclas
        let syn_target = target_of(&self.sec[SEC_SYNTH], SEC_SYNTH);
        let syn_skip = self.sec[SEC_SYNTH].sleeping;
        let mut syn_live = [false; 4];
        for l in 0..4 {
            syn_live[l] = !syn_skip && lg[SEC_SYNTH][l].viva();
            if !syn_live[l] {
                self.work[SEC_SYNTH].lay[2 * l][..n].fill(0.0);
                self.work[SEC_SYNTH].lay[2 * l + 1][..n].fill(0.0);
            }
        }
        // ---- trabalhos independentes do bloco, divididos entre os núcleos (0.18.0): cada camada
        // do synth (só o som da camada), o órgão inteiro e o piano inteiro. A soma na saída fica
        // para depois, na ordem de sempre (piano, synth, órgão): o som é o mesmo bit a bit. ----
        let visor = self.visores.modo();
        let ok = {
            let [z0, _, z2] = &mut self.visores.camada;
            let luz = visor == crate::visores::MODO_STAGE;
            let [a0, _, a2] = &mut self.amp;
            let [x0, _, _, _, x4] = &mut self.amp_x;
            let [w0, _, w2, _] = &mut self.warm;
            let [y0, _, _, _, y4] = &mut self.warm_x;
            let [f0, _, f2, _, f4, _, _, _, f8] = &mut self.fx;
            let [c0, _, c2, _, c4, _, _, _, c8] = &mut self.lat_chain;
            let [s0, _, s2] = &mut self.sec;
            let [k0, k1, k2] = &mut self.work;
            let [ls0, _, ls2] = &mut self.lat_src;
            let lcd = self.lat_chain_d;
            let piano = PianoJob {
                fx: SecFx {
                    s: SEC_PIANO,
                    nl: 2,
                    sec: s0,
                    w: k0,
                    amp: [Some(&mut **a0), Some(&mut **x0), None, None],
                    warm: [Some(&mut **w0), Some(&mut **y0), None, None],
                    fx: [Some(&mut **f0), Some(&mut **f4), None, None],
                    lat: [Some(c0), Some(c4), None, None],
                    lat_d: [lcd[0], lcd[4], 0, 0],
                    fx_layers: self.fx_layers[SEC_PIANO],
                    fx_all_on: self.fx_all_on,
                    bpm: self.bpm,
                    body: Some(&mut self.body),
                    body_mix: self.body_mix,
                    voc: None,
                    mic: None,
                    luz: luz.then_some(z0),
                },
                piano: &mut self.piano,
                ep: &mut self.ep,
                ep_rec: &mut self.ep_rec,
                ep_tone: &mut self.ep_tone,
                ep_buf: &mut self.ep_buf,
                clav: &mut self.clav,
                cp: &mut self.cp,
                piano_b: &mut self.piano_b,
                lat_src: ls0,
                lat_src_d: self.lat_src_d[SEC_PIANO],
                lg: lg[SEC_PIANO],
                n,
                target: piano_target,
                k_smooth,
            };
            let organ = OrganJob {
                fx: SecFx {
                    s: SEC_ORGAN,
                    nl: 2,
                    sec: s2,
                    w: k2,
                    amp: [Some(&mut **a2), Some(&mut **x4), None, None],
                    warm: [Some(&mut **w2), Some(&mut **y4), None, None],
                    fx: [Some(&mut **f2), Some(&mut **f8), None, None],
                    lat: [Some(c2), Some(c8), None, None],
                    lat_d: [lcd[2], lcd[8], 0, 0],
                    fx_layers: self.fx_layers[SEC_ORGAN],
                    fx_all_on: self.fx_all_on,
                    bpm: self.bpm,
                    body: None,
                    body_mix: 0.0,
                    voc: None,
                    mic: None,
                    luz: luz.then_some(z2),
                },
                b3: &mut self.b3,
                b3_b: &mut self.b3_b,
                lat_src: ls2,
                lat_src_d: self.lat_src_d[SEC_ORGAN],
                lg: lg[SEC_ORGAN],
                n,
                target: organ_target,
                k_smooth,
                quiet_limit,
            };
            let mut jobs = Jobs([0, 1, 2, 3, 4, 5].map(|_| std::cell::UnsafeCell::new(None)));
            let mut nj = 0;
            {
                let [la, ra, lb, rb, lc, rc, ld, rd] = &mut k1.lay;
                let [sb, sc, sd] = &mut self.syn_l;
                let [fb, fc, fd] = &mut self.fm_l;
                let fml = self.fm_mode_l;
                let layers: [(&mut KvSynth, &mut KvFm, bool, &mut Vec<f32>, &mut Vec<f32>); 4] = [
                    (&mut self.va, &mut self.fm, self.fm_mode && !smp[0], la, ra),
                    (&mut **sb, &mut **fb, fml[0] && !smp[1], lb, rb),
                    (&mut **sc, &mut **fc, fml[1] && !smp[2], lc, rc),
                    (&mut **sd, &mut **fd, fml[2] && !smp[3], ld, rd),
                ];
                for (l, (syn, fm, use_fm, bl, br)) in layers.into_iter().enumerate() {
                    if syn_live[l] {
                        *jobs.0[nj].get_mut() = Some(Job::Syn(SynJob { syn, fm, use_fm, l: bl, r: br, g: lg[SEC_SYNTH][l], n }));
                        nj += 1;
                    }
                }
            }
            *jobs.0[nj].get_mut() = Some(Job::Organ(organ));
            *jobs.0[nj + 1].get_mut() = Some(Job::Piano(piano));
            nj += 2;
            self.pool.run(nj, &jobs, run_job)
        };
        if !ok {
            panic!("erro num trabalho do bloco: {}", self.pool.erro());
        }
        // ---- synth: volume nas camadas, silêncio, atraso, AMP/efeitos ----
        {
            let keys = self.sec[SEC_SYNTH].keys_down;
            let mut quiet = self.sec[SEC_SYNTH].quiet_frames;
            let w = &mut self.work[SEC_SYNTH];
            if !syn_skip {
                for i in 0..n {
                    let mut acc = [0.0f32; 2];
                    for l in 0..4 {
                        if syn_live[l] {
                            acc[0] += w.lay[2 * l][i];
                            acc[1] += w.lay[2 * l + 1][i];
                        }
                    }
                    if keys == 0 && acc[0].abs() < QUIET_LEVEL && acc[1].abs() < QUIET_LEVEL {
                        quiet += 1;
                    } else {
                        quiet = 0;
                    }
                }
            }
            for l in 0..4 {
                let (a, b) = w.lay.split_at_mut(2 * l + 1);
                self.lat_src[SEC_SYNTH][l].process(&mut a[2 * l][..n], &mut b[0][..n], self.lat_src_d[SEC_SYNTH][l]);
            }
            let [_, a1, _] = &mut self.amp;
            let [_, x1, x2, x3, _] = &mut self.amp_x;
            let [_, w1, _, _] = &mut self.warm;
            let [_, y1, y2, y3, _] = &mut self.warm_x;
            let [_, f1, _, _, _, f5, f6, f7, _] = &mut self.fx;
            let [_, c1, _, _, _, c5, c6, c7, _] = &mut self.lat_chain;
            let lcd = self.lat_chain_d;
            let mut fx = SecFx {
                s: SEC_SYNTH,
                nl: 4,
                sec: &mut self.sec[SEC_SYNTH],
                w: &mut self.work[SEC_SYNTH],
                amp: [Some(&mut **a1), Some(&mut **x1), Some(&mut **x2), Some(&mut **x3)],
                warm: [Some(&mut **w1), Some(&mut **y1), Some(&mut **y2), Some(&mut **y3)],
                fx: [Some(&mut **f1), Some(&mut **f5), Some(&mut **f6), Some(&mut **f7)],
                lat: [Some(c1), Some(c5), Some(c6), Some(c7)],
                lat_d: [lcd[1], lcd[5], lcd[6], lcd[7]],
                fx_layers: self.fx_layers[SEC_SYNTH],
                fx_all_on: self.fx_all_on,
                bpm: self.bpm,
                body: None,
                body_mix: 0.0,
                voc: Some(&mut self.vocoder),
                mic: if self.mic_on { Some(&self.mic[..n]) } else { None },
                luz: (visor == crate::visores::MODO_STAGE).then_some(&mut self.visores.camada[SEC_SYNTH]),
            };
            fx.process(n, syn_target, k_smooth, syn_live, syn_skip);
            let sec = &mut self.sec[SEC_SYNTH];
            sec.quiet_frames = quiet;
            if !syn_skip && (quiet >= quiet_limit || (!sec.on && sec.smooth < 1e-4)) {
                sec.sleeping = true;
            }
        }
        if visor >= crate::visores::MODO_SYN {
            self.visor_secoes(visor, n);
        }
        // soma das seções na saída, na ordem de sempre
        for s in [SEC_PIANO, SEC_SYNTH, SEC_ORGAN] {
            self.work[s].add_to(n, out_l, out_r);
        }
        // ---- master ----
        let target = self.master_gain * self.expression * self.out_boost;
        let mut sm = self.master_smooth;
        // REALISMO: ambiente curto, brilho e grave no centro
        self.corpo.process(&mut out_l[..n], &mut out_r[..n]);
        // mixagem -> transformador (console) -> efeitos do master -> fita -> CALOR do master
        self.trafo.process(&mut out_l[..n], &mut out_r[..n]);
        if self.fx_all_on && self.master_fx_on {
            self.fx[FX_MASTER].process_block(&mut out_l[..n], &mut out_r[..n], self.bpm);
        }
        self.tape.process(&mut out_l[..n], &mut out_r[..n]);
        self.warm[FX_MASTER].process(&mut out_l[..n], &mut out_r[..n]);
        // MONO e GRAVE MONO (desligados: o bloco passa intacto)
        self.mono.process(&mut out_l[..n], &mut out_r[..n], k_smooth);
        for i in 0..n {
            sm += (target - sm) * k_smooth;
            out_l[i] *= sm;
            out_r[i] *= sm;
        }
        self.master_smooth = sm;
        // por último: a soma não passa de 0 dBFS (piano + synth + órgão juntos e forte)
        let ruins = self.peak.process(&mut out_l[..n], &mut out_r[..n]);
        if ruins > 0 {
            diag::NAO_NUMEROS.fetch_add(ruins as u64, Ordering::Relaxed);
        }
        if visor >= crate::visores::MODO_SYN {
            let v = &mut self.visores;
            v.secao[3] = v.secao[3].max(crate::visores::pico(&out_l[..n], &out_r[..n]));
            if visor == crate::visores::MODO_SAIDA {
                v.guarda(&out_l[..n], &out_r[..n]);
            }
        }
    }

    /// Visores da BOUTIQUE: nível de cada seção e o som que o visor da onda mostra.
    pub(super) fn visor_secoes(&mut self, modo: u32, n: usize) {
        use crate::visores::*;
        let v = &mut self.visores;
        for s in [SEC_PIANO, SEC_SYNTH, SEC_ORGAN] {
            let w = &self.work[s];
            let deste = matches!((modo, s), (MODO_PIANO, SEC_PIANO) | (MODO_SYN_TODO, SEC_SYNTH) | (MODO_ORGAO, SEC_ORGAN));
            // a seção pode ter as camadas somadas ou cada uma com a sua cadeia
            const PEDACO: usize = 64;
            let (mut a, mut b) = ([0.0f32; PEDACO], [0.0f32; PEDACO]);
            for ini in (0..n).step_by(PEDACO) {
                let m = PEDACO.min(n - ini);
                a[..m].fill(0.0);
                b[..m].fill(0.0);
                let mut soma = |l: &[f32], r: &[f32]| {
                    for i in 0..m {
                        a[i] += l[ini + i];
                        b[i] += r[ini + i];
                    }
                };
                if w.add_buf {
                    soma(&w.buf[0], &w.buf[1]);
                }
                for l in (0..4).filter(|l| w.add_lay & (1 << l) != 0) {
                    soma(&w.lay[2 * l], &w.lay[2 * l + 1]);
                }
                v.secao[s] = v.secao[s].max(pico(&a[..m], &b[..m]));
                if deste {
                    v.guarda(&a[..m], &b[..m]);
                }
            }
        }
        if (MODO_SYN..MODO_SYN + 4).contains(&modo) {
            let l = (modo - MODO_SYN) as usize;
            let w = &self.work[SEC_SYNTH];
            v.guarda(&w.lay[2 * l][..n], &w.lay[2 * l + 1][..n]);
            let (syn, fm) = if l == 0 { (&self.va, self.fm_mode) } else { (&self.syn_l[l - 1], self.fm_mode_l[l - 1]) };
            v.syn = if fm { VisorSyn::default() } else { syn.visor() };
        } else {
            v.syn = VisorSyn::default();
        }
    }
}
