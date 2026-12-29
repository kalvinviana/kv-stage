//! Aplica no som cada parâmetro que mudou.

use super::*;

impl KvEngine {
    pub fn set_bpm(&mut self, bpm: f32) {
        if bpm.is_finite() && bpm > 10.0 {
            self.bpm = bpm;
        }
    }

    pub(super) fn apply_params(&mut self) {
        let mut any = false;
        // a VAGA do arpejo entra antes dos passos dela: é o aviso de que o desenho de agora ainda toca
        for l in 0..4 {
            let i = X_ARP_MAIS + l * ARP_MAIS_N + 3 * ARP_N + 12;
            if self.shared.dirty[i / 64].load(Ordering::Acquire) >> (i % 64) & 1 != 0 {
                self.apply(i, self.shared.get(i));
            }
        }
        for w in 0..self.shared.dirty.len() {
            let mut bits = self.shared.dirty[w].swap(0, Ordering::Acquire);
            while bits != 0 {
                let b = bits.trailing_zeros() as usize;
                bits &= bits - 1;
                let i = w * 64 + b;
                if i < NUM_PARAMS {
                    self.apply(i, self.shared.get(i));
                    any = true;
                }
            }
        }
        let _ = any;
    }

    /// RITMO e PASSOS do arpejo em cada camada do synth.
    pub(super) fn arp_ritmos(&mut self) {
        let (r, p) = (self.arp_ritmo, self.arp_passos);
        for l in 0..4 {
            let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
            let g = self.arp_grupo;
            s.set_arp_pattern(if g || r[l] < 0 { r[0] } else { r[l] } as u8);
            s.arp_plen = if g || p[l] == 0 { p[0] } else { p[l] };
        }
    }

    pub(super) fn swap_syn(&mut self, l: usize) {
        std::mem::swap(&mut self.va, &mut self.syn_l[l]);
        std::mem::swap(&mut self.fm, &mut self.fm_l[l]);
        std::mem::swap(&mut self.fm_mode, &mut self.fm_mode_l[l]);
    }

    /// Valor de um parâmetro do órgão na camada em edição (A = principal, B = bloco OrgB).
    pub(super) fn org_get(&self, main: usize) -> f32 {
        if self.org_ctx_b {
            if let Some(k) = ORG_LAYER_IDX.iter().position(|&x| x == main) {
                return self.shared.get(E_ORG_B + k);
            }
        }
        self.shared.get(main)
    }

    pub(super) fn apply(&mut self, i: usize, v: f32) {
        if i == X_OVERSAMPLE {
            // tocando, a troca espera o volume descer (render_add); antes do 1º bloco vale na hora
            self.os_target = v.round().clamp(0.0, 2.0) as u8;
            if !self.os_started {
                self.set_oversample(self.os_target);
            }
            return;
        }
        if self.arp_grupo {
            if let Some((l, j)) = arp_lugar(i) {
                if l > 0 {
                    return;
                }
                for m in 1..4 {
                    self.apply_other(arp_indice(m, j), v);
                }
            }
        }
        self.apply_other(i, v);
    }

    /// GROUP ligado ou desligado: B, C e D recebem o arpejo da camada A ou voltam ao delas.
    pub(super) fn arp_todas(&mut self) {
        for l in 1..4 {
            for j in 0..ARP_CAMADA_N {
                let v = self.shared.get(arp_indice(if self.arp_grupo { 0 } else { l }, j));
                self.apply_other(arp_indice(l, j), v);
            }
        }
        self.arp_ritmos();
    }

    /// Quantas vozes do synth (e contas dos efeitos) são calculadas juntas em SIMD: 8 com AVX2, 4 sem.
    /// O motor já nasce com o melhor do processador; o som é igual, bit a bit, com 0 (uma por vez), 4
    /// e 8. Devolve o que vai ser usado mesmo (8 sem AVX2 vira 4; fora do x86-64, 0).
    pub fn set_simd(&mut self, vozes: u8) -> u8 {
        #[cfg(target_arch = "x86_64")]
        let v = match vozes {
            0 => 0,
            8.. if std::arch::is_x86_feature_detected!("avx2") => 8,
            _ => 4,
        };
        #[cfg(not(target_arch = "x86_64"))]
        let v = 0 * vozes;
        for s in std::iter::once(&mut *self.va).chain(self.syn_l.iter_mut().map(|b| &mut **b)) {
            s.simd = v;
        }
        for f in self.fx.iter_mut() {
            f.simd = v;
        }
        for a in self.amp.iter_mut().chain(self.amp_x.iter_mut()) {
            a.simd = v;
        }
        for w in self.warm.iter_mut().chain(self.warm_x.iter_mut()) {
            w.simd = v;
        }
        self.tape.simd = v;
        self.vocoder.simd = v;
        diag::SIMD.store(v, Ordering::Relaxed);
        v
    }

    /// Só nas ferramentas de teste: troca as funções da biblioteca C por polinômios (mais leve, mas o som deixa de ser
    /// igual bit a bit).
    pub fn set_simd_rapido(&mut self, on: bool) {
        for s in std::iter::once(&mut *self.va).chain(self.syn_l.iter_mut().map(|b| &mut **b)) {
            s.simd_rapido = on;
        }
        for f in self.fx.iter_mut() {
            f.simd_rapido = on;
        }
        for a in self.amp.iter_mut().chain(self.amp_x.iter_mut()) {
            a.simd_rapido = on;
        }
        self.vocoder.simd_rapido = on;
    }

    /// Lê o KV_SIMD do ambiente (0, 4 ou 8 vozes por vez; sem ele, o melhor do processador).
    /// KV_SIMD_RAPIDO=1 liga `set_simd_rapido` (ferramentas de teste).
    pub fn simd_do_ambiente(&mut self) -> u8 {
        self.set_simd_rapido(std::env::var("KV_SIMD_RAPIDO").is_ok_and(|v| v.trim() == "1"));
        self.set_simd(std::env::var("KV_SIMD").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(8))
    }

    /// Amostras do synth feitas [uma voz por vez, em SIMD] desde o começo, com o SIMD ligado.
    pub fn simd_quadros(&self) -> [u64; 2] {
        let mut t = self.va.simd_quadros;
        for s in &self.syn_l {
            t[0] += s.simd_quadros[0];
            t[1] += s.simd_quadros[1];
        }
        t
    }

    /// Troca a SOBREAMOSTRAGEM em todo o motor (0 desligada, 1 econômica, 2 máxima).
    pub(super) fn set_oversample(&mut self, lvl: u8) {
        self.os_level = lvl;
        {
            let on = lvl >= 1;
            self.va.oversample = lvl;
            for l in self.syn_l.iter_mut() {
                l.oversample = lvl;
            }
            self.b3.oversample = on;
            self.b3_b.oversample = on;
            self.fm.set_oversample(lvl);
            for f in self.fm_l.iter_mut() {
                f.set_oversample(lvl);
            }
        }
    }

    /// FORMA ESPECTRAL do FM-X da camada `l` (0 = A), com os 4 valores de agora.
    pub(super) fn apply_fmx(&mut self, l: usize) {
        let b = X_FMX_BASE + l * FMX_N;
        let g = |k: usize| self.shared.get(b + k);
        let (forma, skirt, res, alvo) = (g(0).round() as u8, g(1).round() as u8, g(2), g(3).round() as u8);
        let f = if l == 0 { &mut self.fm } else { &mut self.fm_l[l - 1] };
        f.set_espectro(forma, skirt, res, alvo);
    }

    pub(super) fn apply_other(&mut self, i: usize, v: f32) {
        if (X_FMX_BASE..NUM_PARAMS).contains(&i) {
            let l = (i - X_FMX_BASE) / FMX_N;
            self.apply_fmx(l);
            return;
        }
        if (X_RHODES_VAR..X_OUT_BOOST).contains(&i) {
            self.apply_ep_variant();
            return;
        }
        if (X_FM4_AA..X_RHODES_VAR).contains(&i) {
            let l = i - X_FM4_AA;
            let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
            s.fm4.anti_alias = v >= 0.5;
            return;
        }
        if (X_SYN3_BASE..X_FM4_AA).contains(&i) {
            let (l, k) = ((i - X_SYN3_BASE) / SYN3_N, (i - X_SYN3_BASE) % SYN3_N);
            let f = &mut if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] }.fm4;
            match k {
                0..=3 => f.level[k] = v.clamp(0.0, 1.0),
                4..=7 => f.ratio[k - 4] = v.clamp(0.0, 32.0),
                8..=11 => f.attack[k - 8] = v.clamp(0.0, 10.0),
                12..=15 => f.decay[k - 12] = v.clamp(0.0, 20.0),
                16..=19 => f.sustain[k - 16] = v.clamp(0.0, 1.0),
                _ => f.feedback = v.clamp(0.0, 1.0),
            }
            return;
        }
        if (X_SYN2_BASE..X_BODY_IR).contains(&i) {
            let (l, k) = ((i - X_SYN2_BASE) / SYN2_N, (i - X_SYN2_BASE) % SYN2_N);
            if l == 0 {
                self.apply_syn2(k, v);
            } else {
                self.swap_syn(l - 1);
                self.apply_syn2(k, v);
                self.swap_syn(l - 1);
            }
            return;
        }
        // camadas B/C do synth: o mesmo código da camada A, com a camada trocada de lugar
        for (l, base) in [(0usize, E_SYN_B), (1, E_SYN_C), (2, E_SYN_D)] {
            if (base..base + SYN_LAYER_IDX.len()).contains(&i) {
                self.swap_syn(l);
                self.apply_one(SYN_LAYER_IDX[i - base], v);
                self.swap_syn(l);
                return;
            }
        }
        if (E_ORG_B..E_ORG_B + ORG_LAYER_IDX.len()).contains(&i) {
            std::mem::swap(&mut self.b3, &mut self.b3_b);
            self.org_ctx_b = true;
            self.apply_one(ORG_LAYER_IDX[i - E_ORG_B], v);
            self.org_ctx_b = false;
            std::mem::swap(&mut self.b3, &mut self.b3_b);
            return;
        }
        self.apply_one(i, v);
        // o que vale para as duas camadas: Leslie e ajustes do órgão, toque e ajustes do piano,
        // e o synth inteiro para KB HOLD / ENVELOPE dos osciladores / roda
        let org_shared = matches!(i, P_ORG_ROT_ON | P_ORG_ROT_FAST | P_ORG_ROT_DRIVE)
            || matches!(i, E_LES_SLOW | E_LES_FAST | E_LES_ACCEL | E_LES_BALANCE | E_LES_MICS | X_LES_IR)
            || matches!(i, E_ORG_LEAK | E_ORG_PERC_LEVEL | E_ORG_PERC_DECAY);
        if org_shared {
            std::mem::swap(&mut self.b3, &mut self.b3_b);
            self.apply_one(i, v);
            std::mem::swap(&mut self.b3, &mut self.b3_b);
        }
        let pno_shared = (P_PNO_DYNCOMP..=P_PNO_RESONANCE).contains(&i)
            || matches!(i, E_PNO_RELEASE | E_PNO_REL_NOISE | E_PNO_SUSTAIN | E_PNO_WIDTH | E_PNO_BOARD);
        if pno_shared {
            std::mem::swap(&mut self.piano, &mut self.piano_b);
            self.apply_one(i, v);
            std::mem::swap(&mut self.piano, &mut self.piano_b);
        }
        // AMP e CALOR da seção valem também para as camadas que têm cadeia própria
        if let Some(s) = rig_section(i) {
            for (j, &(xs, _)) in XFX_LAYER.iter().enumerate() {
                if xs == s {
                    std::mem::swap(&mut self.amp[s], &mut self.amp_x[j]);
                    std::mem::swap(&mut self.warm[s], &mut self.warm_x[j]);
                    self.apply_one(i, v);
                    std::mem::swap(&mut self.amp[s], &mut self.amp_x[j]);
                    std::mem::swap(&mut self.warm[s], &mut self.warm_x[j]);
                }
            }
        }
    }

    /// Um ajuste do bloco dos clássicos (posição `k` em SYN2_PARAMS) no synth `va`.
    pub(super) fn apply_syn2(&mut self, k: usize, v: f32) {
        let s = &mut self.va;
        let on = v >= 0.5;
        let idx = v.round() as i32;
        match SYN2_PARAMS[k].name {
            "UniDetune" => s.uni_detune = v,
            "FEnvOn" => s.fenv_own = on,
            "FEnvAttack" => s.fenv_attack = v,
            "FEnvDecay" => s.fenv_decay = v,
            "FEnvSustain" => s.fenv_sustain = v,
            "FEnvRelease" => s.fenv_release = v,
            "FEnvInvertOn" => s.fenv_invert = on,
            "KeyTrack" => s.key_track = v,
            "VelAmp" => s.vel_amp = v,
            "VelFilter" => s.vel_filter = v,
            "EnvOscCtrl" => s.env_ctrl = v,
            "Osc2Level" => s.osc2_level = v,
            "Osc2Waveform" => {
                s.osc2_wave = match idx {
                    1 => ksyn::Osc2Wave::Pulse,
                    2 => ksyn::Osc2Wave::Triangle,
                    3 => ksyn::Osc2Wave::Sine,
                    4 => ksyn::Osc2Wave::Ring,
                    _ => ksyn::Osc2Wave::Saw,
                }
            }
            "Osc2Pitch" => s.osc2_semis = v,
            "Osc2Detune" => s.osc2_cents = v,
            "SubLevel" => s.sub_level = v,
            "NoiseLevel" => s.noise_level = v,
            "RingDepth" => s.ring_depth = v,
            "RingSpeed" => s.ring_speed = v,
            "RingEnv" => s.ring_env = v,
            "HpCutoff" => s.hp_cutoff = v,
            "HpRes" => s.hp_res = v,
            "GlideMode" => s.glide_legato_only = on,
            "NotePrioMode" => {
                s.priority = match idx {
                    1 => ksyn::Priority::Low,
                    2 => ksyn::Priority::High,
                    _ => ksyn::Priority::Last,
                }
            }
            "Accent" => s.accent = v,
            "FilterDrive" => s.drive = v,
            "FineTune" => s.fine_cents = v,
            "ArpSyncMode" => s.arp_sync = idx.clamp(0, crate::synth::ARP_SYNC_MAX as i32) as u8,
            n if n.starts_with("Morph") => {
                let src = if n.starts_with("MorphWheel") { 0 } else if n.starts_with("MorphAt") { 1 } else { 2 };
                let d = match n.trim_start_matches("MorphWheel").trim_start_matches("MorphAt").trim_start_matches("MorphPedal") {
                    "Cutoff" => ksyn::MORPH_CUTOFF,
                    "Res" => ksyn::MORPH_RES,
                    "Ctrl" => ksyn::MORPH_CTRL,
                    "FEnv" => ksyn::MORPH_FENV,
                    "Lfo" => ksyn::MORPH_LFO,
                    _ => ksyn::MORPH_VOL,
                };
                s.morph[src][d] = v;
            }
            _ => {}
        }
    }

    pub(super) fn apply_one(&mut self, i: usize, v: f32) {
        let on = v >= 0.5;
        let idx = v.round() as i32;
        match i {
            x if (E_AMP_BASE..E_AMP_BASE + 3 * AMP_STRIDE).contains(&x) => {
                let a = &mut self.amp[(x - E_AMP_BASE) / AMP_STRIDE];
                match (x - E_AMP_BASE) % AMP_STRIDE {
                    0 => a.on = on,
                    1 => a.pre = idx.clamp(0, 6) as u8,
                    2 => a.pre_drive = v,
                    3 => a.pre_tone = v,
                    4 => a.pre_mix = v,
                    5 => a.cab = idx.clamp(0, 6) as u8,
                    6 => a.amp_gain = v,
                    7 => a.cab_mix = v,
                    8 => a.mic = idx.clamp(0, 3) as u8,
                    9 => a.mic_pos = v,
                    10 => a.mic_mix = v,
                    _ => a.level_db = v,
                }
                a.update();
            }
            E_TAPE_ON => self.tape.on = on,
            E_TAPE_SPEED => {
                self.tape.ips30 = on;
                self.tape.update();
            }
            E_TAPE_DRIVE => {
                self.tape.drive_db = v;
                self.tape.update();
            }
            E_TAPE_MIX => self.tape.mix = v,
            E_VOC_ON => self.vocoder.on = on,
            E_VOC_SOURCE => self.vocoder.mic = on,
            E_VOC_VOWEL => self.vocoder.vowel = v,
            E_VOC_BANDS => {
                self.vocoder.bands = idx.clamp(8, 20) as usize;
                self.vocoder.update();
            }
            E_VOC_FORMANT => self.vocoder.formant = v,
            E_VOC_SIB => self.vocoder.sibilance = v,
            E_VOC_RESPONSE => {
                self.vocoder.response = v;
                self.vocoder.update();
            }
            E_VOC_MIX => self.vocoder.mix = v,
            E_SYN_POLY => {
                let n = idx.clamp(1, 16) as usize;
                self.va.max_voices = n;
                self.fm.max_voices = n;
                // as camadas B a D seguem a mesma POLIFONIA (antes ficavam sempre em 12)
                for l in 0..3 {
                    self.syn_l[l].max_voices = n;
                    self.fm_l[l].max_voices = n;
                }
            }
            E_MIDI_MULTI => self.midi_multi = on,
            P_TRANSPOSE => self.transpose = idx.clamp(-12, 12),
            P_SOLO => {
                self.solo = idx.clamp(0, 7) as u8;
                for s in 0..3 {
                    if !self.audible(s) {
                        self.all_notes_off(s);
                    } else {
                        self.sec[s].sleeping = false;
                    }
                }
            }
            P_MASTER_FX_ON => self.master_fx_on = on,
            E_FX_ALL_ON => self.fx_all_on = on,
            E_ARP_HOLD => {
                self.va.set_arp_hold(on);
                for l in self.syn_l.iter_mut() {
                    l.set_arp_hold(on);
                }
            }
            E_SYN_FILTER_HQ => {
                // 0 LEVE, 1 ALTA, 2 FIEL (os programas de antes só têm 0 e 1)
                let fiel = v >= 1.5;
                self.va.filter_hq = on;
                self.va.filter_fiel = fiel;
                for l in self.syn_l.iter_mut() {
                    l.filter_hq = on;
                    l.filter_fiel = fiel;
                }
            }
            E_OSC_ENV_ON => {
                self.va.osc_env_on = on;
                for l in self.syn_l.iter_mut() {
                    l.osc_env_on = on;
                }
            }
            E_PANIC => {
                if v != self.panic_seen {
                    self.panic_seen = v;
                    self.panic();
                }
            }
            E_TEMPO => {
                self.bpm = v.clamp(30.0, 300.0);
                self.va.tempo = self.bpm;
                for l in 0..3 {
                    self.syn_l[l].tempo = self.bpm;
                }
            }
            x if (E_LAYER_ON..E_LAYER_ON + 9).contains(&x) => {
                let (s, l) = ((x - E_LAYER_ON) / 3, (x - E_LAYER_ON) % 3);
                if self.layer_on[s][l] && !on {
                    self.layer_notes_off(s, l);
                }
                self.layer_on[s][l] = on;
                if on {
                    self.sec[s].sleeping = false;
                    self.sec[s].quiet_frames = 0;
                }
            }
            x if (E_LAYER_GAIN..E_LAYER_GAIN + 9).contains(&x) => {
                self.layer_gain[(x - E_LAYER_GAIN) / 3][(x - E_LAYER_GAIN) % 3] = v.clamp(0.0, 1.5);
            }
            X_SYN_D_ON => {
                if self.layer_on[SEC_SYNTH][3] && !on {
                    self.layer_notes_off(SEC_SYNTH, 3);
                }
                self.layer_on[SEC_SYNTH][3] = on;
                if on {
                    self.sec[SEC_SYNTH].sleeping = false;
                    self.sec[SEC_SYNTH].quiet_frames = 0;
                }
            }
            X_SYN_D_GAIN => self.layer_gain[SEC_SYNTH][3] = v.clamp(0.0, 1.5),
            x if (X_KEY_BASE..X_KEY_BASE + 6).contains(&x) => {
                let (s, hi) = ((x - X_KEY_BASE) / 2, (x - X_KEY_BASE) % 2);
                self.key_zone[s][hi] = idx.clamp(0, 127) as u8;
            }
            x if (X_FX_LAYERS..X_FX_LAYERS + 3).contains(&x) => self.fx_layers[x - X_FX_LAYERS] = on,
            X_ARP_PATTERN => {
                self.arp_ritmo[0] = idx.clamp(0, i32::from(crate::synth::ARP_DESENHO)) as i8;
                self.arp_ritmos();
            }
            X_ARP_PLEN => {
                self.arp_passos[0] = idx.clamp(1, crate::synth::ARP_PASSOS as i32) as u8;
                self.arp_ritmos();
            }
            X_ARP_GROUP => {
                self.arp_grupo = on;
                self.arp_todas();
            }
            X_PNO_TEMPER => {
                self.pno_temper = idx.clamp(0, TEMPERAMENTOS.len() as i32) as u8;
                self.cp_temper();
            }
            X_PNO_TEMPER_TOM => {
                self.pno_tom = idx.clamp(0, 11) as u8;
                self.cp_temper();
            }
            x if (X_PNO_TEMPER_CENTS..X_PNO_TAMPA).contains(&x) => {
                self.pno_scala[x - X_PNO_TEMPER_CENTS] = v;
                if usize::from(self.pno_temper) == TEMPERAMENTOS.len() {
                    self.cp_temper();
                }
            }
            X_PNO_TAMPA => self.cp.tampa = v.clamp(0.0, 1.0),
            X_PNO_MIC => self.cp.mic = idx.clamp(0, 2) as u8,
            X_PNO_IDADE => {
                self.cp.idade = v.clamp(0.0, 1.0);
                self.cp.afina_cordas();
            }
            X_PNO_NOTA_TECLA => {}
            x if (X_PNO_NOTA_DB..X_PNO_NOTA_CENTS).contains(&x) => self.cp.nota_db[x - X_PNO_NOTA_DB] = v,
            x if (X_PNO_NOTA_CENTS..X_PNO_NOTA_DUREZA).contains(&x) => {
                let k = x - X_PNO_NOTA_CENTS;
                self.cp.nota_cents[k] = v;
                self.cp.afina_corda(k);
            }
            x if (X_PNO_NOTA_DUREZA..X_PNO_ELET_VOZ).contains(&x) => self.cp.nota_dureza[x - X_PNO_NOTA_DUREZA] = v,
            X_PNO_ELET_VOZ => self.cp.voz_elet = idx.clamp(0, crate::cp::ELET_VOZES as i32 - 1) as u8,
            x if (X_VCO_BASE..X_FMX_BASE).contains(&x) => {
                let (l, k) = ((x - X_VCO_BASE) / VCO_N, (x - X_VCO_BASE) % VCO_N);
                let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
                match k {
                    0 => s.vco.saw = v.clamp(0.0, 1.0),
                    1 => s.vco.pulse = v.clamp(0.0, 1.0),
                    _ => s.env_lfo_trig = v >= 0.5,
                }
            }
            x if (X_MOOG_BASE..X_VCO_BASE).contains(&x) => {
                let (l, k) = ((x - X_MOOG_BASE) / MOOG_N, (x - X_MOOG_BASE) % MOOG_N);
                let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
                match k {
                    0 => s.osc3_level = v.clamp(0.0, 1.0),
                    1 => {
                        s.osc3_wave = match v.round() as i32 {
                            1 => ksyn::Osc2Wave::Pulse,
                            2 => ksyn::Osc2Wave::Triangle,
                            3 => ksyn::Osc2Wave::Sine,
                            _ => ksyn::Osc2Wave::Saw,
                        }
                    }
                    2 => s.osc3_semis = v.clamp(-24.0, 24.0),
                    3 => s.osc3_cents = v.clamp(-50.0, 50.0),
                    4 => s.ladder_slope = v.round().clamp(0.0, 3.0) as u8,
                    _ => s.overload = v.clamp(0.0, 1.0),
                }
            }
            X_MASTER_MONO => self.mono.mono = v,
            X_MASTER_GRAVE_MONO => self.mono.grave_hz = v,
            X_SYN_TOLER => {
                self.va.tolerancia = v.clamp(0.0, 1.0);
                for l in self.syn_l.iter_mut() {
                    l.tolerancia = v.clamp(0.0, 1.0);
                }
            }
            // faixas fechadas: um parâmetro novo no fim da tabela não cai aqui por engano (cairia
            // numa camada que não existe e o motor se calava)
            x if (X_ARP_MAIS..X_ARP_GROUP).contains(&x) => {
                let (l, k) = ((x - X_ARP_MAIS) / ARP_MAIS_N, (x - X_ARP_MAIS) % ARP_MAIS_N);
                let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
                match (k / ARP_N, k % ARP_N) {
                    (0, p) => s.arp_desenho[ARP_N + p].set_notas(v),
                    (1, p) => s.arp_desenho[ARP_N + p].set_forma(v),
                    (2, p) => s.arp_desenho[ARP_N + p].set_extra(v),
                    _ => s.set_arp_mais(k - 3 * ARP_N, v),
                }
            }
            x if (X_ARP_CAMADA..X_ARP_MAIS).contains(&x) => {
                let l = 1 + (x - X_ARP_CAMADA) / 2;
                if (x - X_ARP_CAMADA) % 2 == 0 {
                    self.arp_ritmo[l] = idx.clamp(-1, i32::from(crate::synth::ARP_DESENHO)) as i8;
                } else {
                    self.arp_passos[l] = idx.clamp(0, crate::synth::ARP_PASSOS as i32) as u8;
                }
                self.arp_ritmos();
            }
            X_MIC_INPUT => self.mic_input = v.round().clamp(0.0, 2.0) as u8,
            X_MIC_GAIN => self.mic_gain = 10f32.powf(v.clamp(0.0, 24.0) / 20.0),
            X_VIB_DELAY => {
                let d = v.clamp(0.0, 3.0);
                self.va.vib_delay = d;
                for l in self.syn_l.iter_mut() {
                    l.vib_delay = d;
                }
            }
            x if (X_CAB_IR..X_CAB_IR + 3).contains(&x) => {
                let a = &mut self.amp[x - X_CAB_IR];
                a.cab_ir = v.round().max(0.0) as usize;
                a.update();
            }
            X_LES_IR => self.b3.set_leslie_ir(v.round().max(0.0) as usize),
            X_BODY_IR => {
                let i = v.round().max(0.0) as usize;
                let key = (i >= 2).then_some(crate::irconv::IrKey::File(crate::irconv::IrKind::Body, i - 1));
                for b in self.body.iter_mut() {
                    b.set(key);
                }
            }
            X_BODY_MIX => self.body_mix = v.clamp(0.0, 1.0),
            x if (X_XFX_BASE..X_IR_BASE).contains(&x) => {
                let c = 4 + (x - X_XFX_BASE) / FX_STRIDE;
                self.apply_fx(c, (x - X_XFX_BASE) % FX_STRIDE);
            }
            x if (E_MIDI_CH_BASE..E_MIDI_CH_BASE + 3).contains(&x) => self.midi_ch[x - E_MIDI_CH_BASE] = idx.clamp(1, 16) as u8,
            x if (E_ACCEPT_SUS..=E_ACCEPT_EXPR).contains(&x) => {
                let era = std::mem::replace(&mut self.accept[x - E_ACCEPT_SUS], on);
                // deixou de aceitar: solta o que estava pisado ou puxado. O gesto de soltar não vai mais
                // chegar, e o pedal ou o bend ficavam presos (achado pelo `kv-golden sujeira`)
                match x {
                    E_ACCEPT_EXPR if !on => self.expression = 1.0,
                    E_ACCEPT_SUS if era && !on => self.aplica_cc(64, 0),
                    E_ACCEPT_PBMOD if era && !on => {
                        self.aplica_bend(0.0);
                        // (a aftertouch usa o mesmo vibrato: só mexe se a roda estava levantada)
                        if self.va.morph_src[0] != 0.0 {
                            self.aplica_cc(1, 0);
                        }
                    }
                    E_ACCEPT_AT if era && !on && self.va.morph_src[1] != 0.0 => self.aftertouch(0.0),
                    _ => {}
                }
            }
            E_TRAFO_ON => self.trafo.on = on,
            E_TRAFO_DRIVE => {
                self.trafo.drive_db = v;
                self.trafo.update();
            }
            P_MASTER_GAIN => self.master_gain = v,
            x if (X_ARP_DES..X_ARP_CAMADA).contains(&x) => {
                let (l, k) = ((x - X_ARP_DES) / ARP_DES_N, (x - X_ARP_DES) % ARP_DES_N);
                let s = if l == 0 { &mut self.va } else { &mut self.syn_l[l - 1] };
                match (k / ARP_N, k % ARP_N) {
                    (0, p) => s.arp_desenho[p].set_notas(v),
                    (1, p) => s.arp_desenho[p].set_forma(v),
                    (2, p) => s.arp_desenho[p].set_extra(v),
                    (_, 0) => s.arp_zigzag = on,
                    (_, 1) => s.set_arp_dureza(v),
                    _ => s.arp_poly_dir = idx.clamp(0, 3) as u8,
                }
            }
            X_REALISMO => {
                self.realismo = v.clamp(0.0, 1.0);
                self.corpo.amount = self.realismo;
                self.va.realismo = self.realismo;
                self.b3.set_realismo(self.realismo);
                self.b3_b.set_realismo(self.realismo);
                self.clav.realismo = self.realismo;
                self.cp.realismo = self.realismo;
                self.piano.realismo = self.realismo;
                self.piano_b.realismo = self.realismo;
                for r in self.ep_rec.iter_mut() {
                    r.realismo = self.realismo;
                }
                for s in self.syn_l.iter_mut() {
                    s.realismo = self.realismo;
                }
                self.apply_cp_model();
                self.apply_ep_variant();
            }
            X_OUT_BOOST => self.out_boost = 10f32.powf(v.clamp(0.0, 18.0) / 20.0),
            x if (P_SEC_BASE..P_SEC_BASE + 3 * SEC_STRIDE).contains(&x) => {
                let s = (x - P_SEC_BASE) / SEC_STRIDE;
                match (x - P_SEC_BASE) % SEC_STRIDE {
                    0 => {
                        if self.sec[s].on && !on {
                            self.all_notes_off(s);
                        }
                        self.sec[s].on = on;
                        if on {
                            self.sec[s].sleeping = false;
                            self.sec[s].quiet_frames = 0;
                        }
                    }
                    1 => self.sec[s].gain = v,
                    2 => self.sec[s].pan = v,
                    _ => self.sec[s].octave = idx,
                }
            }
            P_ORG_MODEL => {
                // todos os modelos agora são do órgão próprio do KV
                let m = match idx {
                    1 => OrganModel2::Vox,
                    2 => OrganModel2::Farfisa,
                    3 => OrganModel2::Pipe1,
                    4 => OrganModel2::Pipe2,
                    _ => OrganModel2::B3,
                };
                if m != self.b3.model {
                    self.b3.all_notes_off();
                }
                self.b3.set_model(m);
            }
            x if (P_ORG_DRAWBAR1..P_ORG_DRAWBAR1 + 9).contains(&x) => {
                self.b3.drawbars[x - P_ORG_DRAWBAR1] = v.clamp(0.0, 8.0);
            }
            P_ORG_PERC_ON => {
                self.b3.percussion = on;
            }
            P_ORG_PERC_THIRD => {
                self.b3.perc_third = on;
            }
            P_ORG_PERC_FAST => {
                self.b3.perc_fast = on;
            }
            P_ORG_PERC_SOFT => {
                self.b3.perc_soft = on;
            }
            P_ORG_VIB_ON | P_ORG_VIB_TYPE => {
                let on = self.org_get(P_ORG_VIB_ON) >= 0.5;
                let t = self.org_get(P_ORG_VIB_TYPE).round() as i32;
                self.b3.scanner = if !on {
                    Scanner::Off
                } else {
                    match t {
                        0 => Scanner::V1,
                        1 => Scanner::V2,
                        2 => Scanner::V3,
                        3 => Scanner::C1,
                        4 => Scanner::C2,
                        _ => Scanner::C3,
                    }
                };
            }
            P_ORG_ROT_ON => {
                self.b3.rotary = on;
            }
            P_ORG_ROT_FAST => {
                self.b3.rotary_fast = on;
            }
            P_ORG_ROT_DRIVE => {
                self.b3.drive = v;
            }
            P_ORG_CLICK => {
                self.b3.click = v;
            }
            P_ORG_WARMTH => self.warm[SEC_ORGAN].amount = v,
            P_SYN_OSC_MODE => {
                let fm = idx == 3;
                if fm != self.fm_mode {
                    // troca de motor: as notas do outro terminam
                    self.all_notes_off(SEC_SYNTH);
                    self.fm.all_notes_off();
                    self.fm_mode = fm;
                }
                // todos os motores do synth agora são próprios (o 3 é o FM-X de 8 operadores)
                let eng = match idx {
                    1 => ksyn::Engine::Wavetable,
                    2 => ksyn::Engine::Fm,
                    4 => ksyn::Engine::PhaseDist,
                    5 => ksyn::Engine::Additive,
                    6 => ksyn::Engine::Granular,
                    7 => ksyn::Engine::Physical,
                    8 => ksyn::Engine::Fm4,
                    9 => ksyn::Engine::RingAm,
                    10 => ksyn::Engine::Dco,
                    11 => ksyn::Engine::Ppg,
                    12 => ksyn::Engine::Vector,
                    13 => ksyn::Engine::La,
                    14 => ksyn::Engine::Ipd,
                    15 => ksyn::Engine::Ensemble,
                    16 => ksyn::Engine::Formant,
                    17 => ksyn::Engine::FilterBank,
                    18 => ksyn::Engine::Coupled,
                    19 => ksyn::Engine::Noise,
                    20 => ksyn::Engine::Resynth,
                    21 => ksyn::Engine::VcoSub,
                    22 => ksyn::Engine::Vpm,
                    _ => ksyn::Engine::Analog,
                };
                if eng != self.va.engine {
                    self.va.all_notes_off();
                }
                self.va.engine = eng;
            }
            P_SYN_WAVE => {
                self.va.wave = match idx {
                    1 => ksyn::Wave::SuperSaw,
                    2 => ksyn::Wave::Pulse,
                    3 => ksyn::Wave::Triangle,
                    4 => ksyn::Wave::Sine,
                    5 => ksyn::Wave::ESaw,
                    6 => ksyn::Wave::ESquare,
                    _ => ksyn::Wave::Saw,
                };
            }
            P_SYN_WAVETABLE => {
                self.va.table = idx.clamp(0, 127) as usize;
            }
            P_SYN_OSC_CTRL => {
                // um botão, quatro funções, como o OSC CTRL do Nord
                self.va.osc_ctrl = v;
            }
            P_SYN_PITCH => {
                self.va.pitch_semis = v;
            }
            P_SYN_OSC_ENV => {
                self.va.osc_env = v;
            }
            P_SYN_FILTER_ON => {
                self.va.filter_on = on;
            }
            P_SYN_FILTER_TYPE => {
                self.va.filter = match idx {
                    0 => ksyn::Filter::Lp12,
                    2 => ksyn::Filter::Ladder,
                    3 => ksyn::Filter::BandPass,
                    4 => ksyn::Filter::HighPass,
                    5 => ksyn::Filter::Sem,
                    6 => ksyn::Filter::Ir3109,
                    7 => ksyn::Filter::Ms20,
                    8 => ksyn::Filter::Cs80,
                    9 => ksyn::Filter::Ssm,
                    10 => ksyn::Filter::Cem,
                    11 => ksyn::Filter::Diode,
                    12 => ksyn::Filter::Arp,
                    13 => ksyn::Filter::Digital,
                    _ => ksyn::Filter::Lp24,
                };
            }
            P_SYN_CUTOFF => {
                self.va.cutoff = v;
            }
            P_SYN_RES => {
                self.va.resonance = v;
            }
            P_SYN_FENV => {
                self.va.filter_env = v;
            }
            P_SYN_ATTACK => {
                self.va.attack = v;
            }
            P_SYN_DECAY => {
                self.va.decay = v;
            }
            P_SYN_SUSTAIN => {
                self.va.sustain = v;
            }
            P_SYN_RELEASE => {
                self.va.release = v;
            }
            P_SYN_VOICE => {
                self.va.mono = idx >= 1;
                self.va.legato = idx == 2;
                self.va.duo = idx == 3;
            }
            P_SYN_GLIDE => {
                self.va.glide = v;
            }
            P_SYN_UNISON => {
                self.va.unison = idx.clamp(0, 3) as u8;
            }
            P_SYN_LFO_SHAPE => {
                self.va.lfo_shape = match idx {
                    1 => ksyn::LfoShape::SawUp,
                    2 => ksyn::LfoShape::Square,
                    3 => ksyn::LfoShape::SampleHold,
                    4 => ksyn::LfoShape::SawDown,
                    _ => ksyn::LfoShape::Triangle,
                };
            }
            P_SYN_LFO_RATE => {
                self.va.lfo_rate = v;
            }
            P_SYN_LFO_AMT => {
                self.va.lfo_amount = v;
            }
            P_SYN_LFO_DEST => {
                self.va.lfo_dest = match idx {
                    0 => ksyn::LfoDest::Cutoff,
                    1 => ksyn::LfoDest::Pitch,
                    2 => ksyn::LfoDest::OscCtrl,
                    _ => ksyn::LfoDest::Off,
                };
            }
            P_SYN_VIB_MODE => {
                self.va.vibrato = match idx {
                    1 => ksyn::Vibrato::On,
                    2 => ksyn::Vibrato::Delay,
                    3..=5 => ksyn::Vibrato::Ctrl,
                    _ => ksyn::Vibrato::Off,
                };
            }
            P_SYN_VIB_RATE => {
                self.va.vib_rate = v;
            }
            P_SYN_VIB_DEPTH => {
                self.va.vib_depth = v;
            }
            P_SYN_ARP_MODE => {
                let a = ksyn::Arp::do_valor(idx);
                if a != self.va.arp {
                    self.va.all_notes_off();
                    self.fm.solta(None);
                }
                self.va.arp = a;
            }
            P_SYN_ARP_RANGE => {
                self.va.arp_range = v.clamp(1.0, 5.0);
            }
            P_SYN_ARP_RATE => {
                self.va.arp_bpm = v;
            }
            P_SYN_ANALOG => {
                self.va.analog = v;
            }
            P_PNO_TIMBRE => {
                self.piano.set_timbre(idx.clamp(0, 4) as u8);
                self.apply_ep_voicing();
            }
            P_PNO_MODEL => {
                self.piano_model = idx.clamp(0, 12) as u8;
                self.apply_cp_model();
                self.ep.set_model(match self.piano_model {
                    2 => EpModel::RhodesSuitcase,
                    3 => EpModel::Wurlitzer,
                    _ => EpModel::RhodesMk1,
                });
                self.apply_ep_variant();
            }
            P_PNO_DYNCOMP => self.piano.dyn_comp = idx.clamp(0, 3) as u8,
            P_PNO_TOUCH => self.piano.touch = idx.clamp(0, 2) as u8,
            P_PNO_STRRES => {
                self.piano.str_res = on;
                self.cp_acustico2();
            }
            P_PNO_SOFTREL => self.piano.soft_release = on,
            P_PNO_UNISON => self.piano.set_unison(idx.clamp(0, 3) as u8),
            P_PNO_PEDALNOISE => {
                self.piano.pedal_noise = v;
                self.cp_acustico2();
            }
            P_PNO_RESONANCE => {
                self.piano.resonance = v;
                self.cp_acustico2();
            }
            P_FM_PATCH => match self.shared.fm_bank.try_lock() {
                Ok(g) => {
                    if let Some(p) = g.get(idx.max(0) as usize).or_else(|| g.first()) {
                        self.fm.set_patch(*p);
                    }
                }
                Err(_) => self.shared.mark(P_FM_PATCH), // tenta no próximo bloco
            },
            P_FM_BRIGHT => self.fm.brightness = v,
            P_FM_GRAIN => self.fm.grain = v,
            P_FM_ALGO => {
                self.fm.algo_override = idx.clamp(0, crate::fm::ALGORITHMS.len() as i32) as u8;
                self.fm.update_algo();
            }
            P_SYN_WARMTH => self.warm[SEC_SYNTH].amount = v,
            E_PNO_RELEASE => self.piano.release = v,
            E_PNO_REL_NOISE => {
                self.piano.release_noise = v;
                self.cp_acustico2();
            }
            E_PNO_SUSTAIN => self.piano.sustain = v,
            E_PNO_WIDTH => self.piano.width = v,
            E_PNO_BOARD => {
                self.piano.soundboard = v;
                self.cp_acustico2();
            }
            E_CLAV_PICKUP => self.clav.pickup = idx.clamp(0, 3) as u8,
            E_CLAV_BRILLIANT => self.clav.tone[0] = on,
            E_CLAV_TREBLE => self.clav.tone[1] = on,
            E_CLAV_MEDIUM => self.clav.tone[2] = on,
            E_CLAV_SOFT => self.clav.tone[3] = on,
            E_CLAV_MUTE => self.clav.mute = v,
            E_PNO_WARMTH => self.warm[SEC_PIANO].amount = v,
            E_MASTER_WARMTH => {
                self.warm[FX_MASTER].amount = v;
                self.warm[FX_MASTER].character = 1;
            }
            E_PNO_WARM_CHAR => self.warm[SEC_PIANO].character = idx.clamp(0, 2) as u8,
            E_SYN_WARM_CHAR => self.warm[SEC_SYNTH].character = idx.clamp(0, 2) as u8,
            E_ORG_WARM_CHAR => self.warm[SEC_ORGAN].character = idx.clamp(0, 2) as u8,
            E_PNO_BASS_MONO => self.warm[SEC_PIANO].bass_mono = v,
            E_EP_HARD | E_EP_BARK => self.apply_ep_voicing(),
            E_EP_PICKUP => {
                self.ep.pickup = v;
                self.ep_tone.pickup = v;
                self.cp.pickup = v;
                self.cp.update_pre();
            }
            E_EP_BELL => {
                self.ep.bell = v;
                self.ep_tone.attack = v;
                self.apply_ep_voicing();
            }
            E_EP_SUSTAIN => {
                self.ep.sustain = v;
                self.cp.sustain = v;
                self.clav.sustain = v;
                for r in self.ep_rec.iter_mut() {
                    r.sustain = (0.4 + 1.2 * v).min(1.0);
                }
            }
            E_EP_BEAT => {
                self.ep.beat = v;
                self.cp.beat = v;
            }
            E_EP_DAMPER => {
                self.ep.damper = v;
                self.clav.damper = v;
                self.cp.damper = v;
                for r in self.ep_rec.iter_mut() {
                    r.release = v;
                }
            }
            E_EP_NOISE => {
                self.ep.noise_level = v;
                self.clav.noise_level = v;
                self.cp.noise_level = v;
                for r in self.ep_rec.iter_mut() {
                    r.release_noise = v;
                }
            }
            E_EP_BASS | E_EP_TREBLE => {
                self.ep.set_eq(self.shared.get(E_EP_BASS), self.shared.get(E_EP_TREBLE));
                self.cp.set_eq(self.shared.get(E_EP_BASS), self.shared.get(E_EP_TREBLE));
                self.ep_tone.bass_db = self.shared.get(E_EP_BASS);
                self.ep_tone.treble_db = self.shared.get(E_EP_TREBLE);
                self.ep_tone.update();
            }
            E_EP_VARIATION => {
                self.ep.variation = v;
                self.cp.variation = v;
            }
            E_ORG_LEAK => self.b3.leak = v,
            E_ORG_PERC_LEVEL => self.b3.perc_level = v,
            E_ORG_PERC_DECAY => self.b3.perc_decay = v,
            E_LES_SLOW => self.b3.leslie_slow = v,
            E_LES_FAST => self.b3.leslie_fast = v,
            E_LES_ACCEL => self.b3.leslie_accel = v,
            E_LES_BALANCE => self.b3.leslie_balance = v,
            E_LES_MICS => self.b3.leslie_mics = v,
            x if (P_FX_BASE..P_EDIT_BASE).contains(&x) => {
                let c = (x - P_FX_BASE) / FX_STRIDE;
                self.apply_fx(c, (x - P_FX_BASE) % FX_STRIDE);
            }
            _ => {}
        }
    }

    pub(super) fn fxp(&self, chain: usize, k: usize) -> f32 {
        let base = if chain < 4 { P_FX_BASE + chain * FX_STRIDE } else { X_XFX_BASE + (chain - 4) * FX_STRIDE };
        self.shared.get(base + k)
    }

    pub(super) fn apply_fx(&mut self, c: usize, k: usize) {
        let g = |k: usize| self.fxp(c, k);
        let on = |k: usize| g(k) >= 0.5;
        let t = |k: usize| g(k).round() as i32;
        let (m1on, m1t, m2on, m2t, ampon, ampt) = (on(FX_MOD1_ON), t(FX_MOD1_TYPE), on(FX_MOD2_ON), t(FX_MOD2_TYPE), on(FX_AMP_ON), t(FX_AMP_TYPE));
        let (revon, revt, revc, ir) = (on(FX_REV_ON), t(FX_REV_TYPE), t(FX_REV_COLOR), g(FX_REV_IR).round().max(0.0) as usize);
        let v = g(k);
        let (drive, bass, mid, treble, midf) = (g(FX_DRIVE), g(FX_BASS), g(FX_MID), g(FX_TREBLE), g(FX_MID_FREQ));
        let f = &mut self.fx[c];
        match k {
            FX_MOD1_ON | FX_MOD1_TYPE => {
                f.mod1 = if !m1on {
                    Mod1::Off
                } else {
                    match m1t {
                        1 => Mod1::AutoPan,
                        2 => Mod1::RingMod,
                        3 => Mod1::Wah,
                        4 => Mod1::AutoWah,
                        5 => Mod1::Pump,
                        6 => Mod1::Lamp,
                        _ => Mod1::Tremolo,
                    }
                }
            }
            FX_MOD1_RATE => f.mod1_rate = v,
            FX_MOD1_AMT => f.mod1_amount = v,
            FX_MOD2_ON | FX_MOD2_TYPE => {
                f.mod2 = if !m2on {
                    Mod2::Off
                } else {
                    match m2t {
                        1 => Mod2::Flanger,
                        2 => Mod2::Phaser,
                        3 => Mod2::Vibe,
                        4 => Mod2::Spin,
                        5 => Mod2::Ensemble,
                        6 => Mod2::Detune,
                        _ => Mod2::Chorus,
                    }
                }
            }
            FX_MOD2_RATE => f.mod2_rate = v,
            FX_MOD2_AMT => f.mod2_amount = v,
            FX_AMP_ON | FX_AMP_TYPE | FX_DRIVE | FX_BASS | FX_MID | FX_TREBLE | FX_MID_FREQ => {
                f.amp = if !ampon {
                    Amp::Off
                } else {
                    match ampt {
                        1 => Amp::Jc,
                        2 => Amp::Twin,
                        3 => Amp::Rotary,
                        4 => Amp::LowPass,
                        5 => Amp::HighPass,
                        6 => Amp::Pedal,
                        _ => Amp::Small,
                    }
                };
                f.drive = drive;
                f.bass = bass;
                f.mid = mid;
                f.treble = treble;
                f.mid_freq = midf;
                f.amp_changed();
            }
            FX_COMP_ON => f.comp_on = v >= 0.5,
            FX_COMP_AMT => f.comp_amount = v,
            FX_COMP_FAST => f.comp_fast = v >= 0.5,
            FX_DELAY_ON => f.delay_on = v >= 0.5,
            FX_DELAY_TIME => f.delay_ms = v,
            FX_DELAY_FB => f.delay_fb = v,
            FX_DELAY_MIX => f.delay_mix = v,
            FX_DELAY_PP => f.delay_pp = v >= 0.5,
            FX_REV_ON | FX_REV_TYPE | FX_REV_COLOR | FX_REV_IR => {
                f.reverb = if !revon {
                    Reverb::Off
                } else {
                    match revt {
                        0 => Reverb::Booth,
                        1 => Reverb::Room,
                        3 => Reverb::Spring,
                        4 => Reverb::Hall,
                        5 => Reverb::Cathedral,
                        _ => Reverb::Stage,
                    }
                };
                f.color = match revc {
                    1 => Color::Bright,
                    2 => Color::Dark,
                    3 => Color::Chorale,
                    _ => Color::Normal,
                };
                f.set_ir(ir);
                f.reverb_changed();
            }
            FX_REV_MIX => f.reverb_mix = v,
            FX_MOD_TRIG => self.mod_trig[c] = v >= 0.5,
            _ => {}
        }
    }

    /// Temperamento e tom (Acústicos 3): o desvio de cada nota da oitava vai para a cauda e o armário.
    pub(super) fn cp_temper(&mut self) {
        let t = usize::from(self.pno_temper);
        let tab = if t < TEMPERAMENTOS.len() { TEMPERAMENTOS[t].1 } else { self.pno_scala };
        let tom = usize::from(self.pno_tom);
        let mut d = [0f32; 12];
        for (pc, x) in d.iter_mut().enumerate() {
            *x = tab[(pc + 12 - tom) % 12];
        }
        self.cp.desvio = d;
        self.cp.afina_cordas();
    }

    /// O piano de cauda e o de armário calculados usam os mesmos botões do piano de amostras:
    /// STR RES e RESONANCE (cordas soltas e duplex), SOUNDBOARD (tampo), ruído do pedal e da
    /// tecla. O meio pedal fica sempre ligado neles.
    pub(super) fn cp_acustico2(&mut self) {
        let res = if self.piano.str_res { self.piano.resonance } else { 0.0 };
        self.cp.simpatia = res;
        self.cp.duplex = res;
        self.cp.tampo = self.piano.soundboard;
        self.cp.ruido_pedal = self.piano.pedal_noise;
        self.cp.ruido_tecla = self.piano.release_noise;
    }

    /// O modelo que o `cp.rs` toca: CP-70/80 e, com o REALISMO, o Rhodes e o Wurlitzer medidos.
    pub(super) fn apply_cp_model(&mut self) {
        self.cp.set_model(match self.piano_model {
            5 => CpModel::Cp70,
            7 => CpModel::Pianet,
            8 => CpModel::Cauda,
            9 => CpModel::Armario,
            10 => CpModel::Rmi,
            11 => CpModel::Cp30,
            12 => CpModel::Ep30,
            1 if self.realismo > 0.0 => CpModel::Rhodes,
            2 if self.realismo > 0.0 => CpModel::Suitcase,
            3 if self.realismo > 0.0 => CpModel::Wurli,
            _ => CpModel::Cp80,
        });
    }

    /// ANO / MODELO: a variante da família do modelo de piano escolhido (Rhodes, Wurlitzer,
    /// Clavinet). Também desloca a cor e o rosnado das gravações de piano elétrico.
    pub(super) fn apply_ep_variant(&mut self) {
        let pick = |i: usize, n: usize| (self.shared.get(i).round().max(0.0) as usize).min(n - 1);
        let v = match self.piano_model {
            3 => WURLI_VARIANTES[pick(X_WURLI_VAR, WURLI_VARIANTES.len())],
            1 | 2 => RHODES_VARIANTES[pick(X_RHODES_VAR, RHODES_VARIANTES.len())],
            _ => EP_NEUTRA,
        };
        self.ep.set_variant(v);
        self.clav.set_variant(CLAV_VARIANTES[pick(X_CLAV_VAR, CLAV_VARIANTES.len())]);
        self.apply_ep_voicing();
    }

    /// TIMBRE no piano elétrico: dureza do martelo e o quanto o captador "rosna".
    pub(super) fn apply_ep_voicing(&mut self) {
        // TIMBRE desloca os ajustes finos (EDITAR) da dureza do martelo e do rosnado
        let t = self.shared.get(P_PNO_TIMBRE).round() as i32;
        let (dh, db) = match t {
            0 => (-0.35, -0.2),
            2 => (0.35, 0.05),
            3 => (0.1, 0.35),
            4 => (0.3, 0.5),
            _ => (0.0, 0.0),
        };
        self.ep.hardness = (self.shared.get(E_EP_HARD) + dh).clamp(0.0, 1.0);
        self.ep.bark = (self.shared.get(E_EP_BARK) + db).clamp(0.0, 1.0);
        // gravações: MARTELO vira COR do timbre e ROSNADO a saturação do captador
        self.ep_tone.color = (self.ep.hardness + self.ep.var.dureza).clamp(0.0, 1.0);
        self.ep_tone.bark = (self.ep.bark + self.ep.var.rosnado).clamp(0.0, 1.0);
        self.ep_tone.update();
        // Clavinet: as chaves (captadores, tom, mute) ficam na página EDITAR;
        // MARTELO = brilho da ponta, ROSNADO = saturação, TIMBRE soma brilho
        self.clav.brightness = (self.shared.get(E_EP_HARD) + dh).clamp(0.0, 1.0);
        self.clav.drive = self.shared.get(E_EP_BARK) * 0.6;
        // CP-70/80: MARTELO = feltro do martelo, ROSNADO = saturação do pré do piezo
        self.cp.hardness = self.ep.hardness;
        self.cp.bark = self.ep.bark;
        if self.realismo > 0.0 && (1..=3).contains(&self.piano_model) {
            // ANO / MODELO nas medidas de gravação: martelo, rosnado e sino da variante
            self.cp.hardness = (self.ep.hardness + 0.6 * self.ep.var.dureza).clamp(0.0, 1.0);
            self.cp.bark = (self.ep.bark + self.ep.var.rosnado).clamp(0.0, 1.0);
            self.cp.bell = (self.shared.get(E_EP_BELL) * self.ep.var.sino).clamp(0.0, 1.0);
        } else {
            self.cp.bell = self.shared.get(E_EP_BELL);
        }
    }
}
