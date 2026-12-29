//! Notas, pedais, rodas, canais MIDI e o PANIC.

use super::*;

impl KvEngine {
    pub(super) fn all_notes_off(&mut self, s: usize) {
        for k in 0..128 {
            let n = self.sec[s].held[k];
            if n >= 0 {
                self.section_note_off(s, n as u8);
                self.sec[s].held[k] = -1;
            }
        }
        self.sec[s].keys_down = 0;
    }

    pub(super) fn section_note_off(&mut self, s: usize, n: u8) {
        match s {
            SEC_PIANO => {
                self.piano.note_off(n);
                self.ep.note_off(n);
                for r in self.ep_rec.iter_mut() {
                    r.note_off(n);
                }
                self.clav.note_off(n);
                self.cp.note_off(n);
            }
            SEC_SYNTH => {
                // amostras: o pedal é tratado dentro do tocador
                for p in self.syn_smp.iter_mut() {
                    p.note_off(n);
                }
                // com o arpejador, quem solta as notas do FM-X é ele (a tecla sai em `syn_va_off`)
                if self.fm_mode && self.va.arp == ksyn::Arp::Off {
                    self.fm.note_off(n);
                }
                for l in 0..3 {
                    if self.fm_mode_l[l] && self.syn_l[l].arp == ksyn::Arp::Off {
                        self.fm_l[l].note_off(n);
                    }
                }
                if self.pedal {
                    self.synth_pedal_held[n as usize] = true;
                } else {
                    self.syn_va_off(n);
                }
            }
            _ => {
                self.b3.note_off(n);
                self.b3_b.note_off(n);
            }
        }
        if s == SEC_PIANO {
            self.piano_b.note_off(n);
        }
    }

    /// MORPH: valor de uma fonte (0 roda, 1 aftertouch, 2 pedal) em todas as camadas do synth.
    pub(super) fn set_morph_src(&mut self, src: usize, v: f32) {
        self.va.morph_src[src] = v;
        for l in 0..3 {
            self.syn_l[l].morph_src[src] = v;
        }
    }

    /// Solta a nota nas camadas do synth que tocam pelo synth (oscilador, amostra Nord ou arpejador; no
    /// FM-X sem arpejo a nota não está lá e soltar não muda nada).
    pub(super) fn syn_va_off(&mut self, n: u8) {
        self.va.note_off(n);
        for l in 0..3 {
            self.syn_l[l].note_off(n);
        }
    }

    /// A seção soa? (SOLO: só as que estão em solo)
    pub(super) fn audible(&self, s: usize) -> bool {
        self.solo == 0 || self.solo & (1 << s) != 0
    }

    /// Camada desligada: solta o que ela estava tocando.
    pub(super) fn layer_notes_off(&mut self, s: usize, l: usize) {
        match (s, l) {
            (SEC_PIANO, 1) => self.piano_b.all_notes_off(),
            (SEC_SYNTH, 1..=3) => {
                self.syn_l[l - 1].all_notes_off();
                self.fm_l[l - 1].all_notes_off();
                self.syn_smp[l].all_notes_off();
            }
            (SEC_ORGAN, 1) => self.b3_b.all_notes_off(),
            // camada A: só o que ela toca (antes soltava a seção inteira e as camadas B a D
            // paravam junto)
            (SEC_PIANO, 0) => {
                self.piano.all_notes_off();
                for r in self.ep_rec.iter_mut() {
                    r.all_notes_off();
                }
                for n in 0..128u8 {
                    self.ep.note_off(n);
                    self.clav.note_off(n);
                    self.cp.note_off(n);
                }
            }
            (SEC_SYNTH, 0) => {
                self.va.all_notes_off();
                self.fm.all_notes_off();
                self.syn_smp[0].all_notes_off();
            }
            (SEC_ORGAN, 0) => self.b3.all_notes_off(),
            _ => self.all_notes_off(s),
        }
    }

    /// Depois de um erro no meio do bloco: solta tudo e corta na hora as notas dos pianos, para a
    /// nota que causou o erro não repetir o erro no bloco seguinte.
    pub fn depois_do_erro(&mut self) {
        self.panic();
        self.piano.corta_tudo();
        self.piano_b.corta_tudo();
        for p in self.ep_rec.iter_mut().chain(self.syn_smp.iter_mut()) {
            p.corta_tudo();
        }
    }

    /// PANIC: solta todas as notas de todas as seções e camadas.
    pub fn panic(&mut self) {
        // os pedais saem antes: com o pedal no fundo, soltar as teclas não cala os pianos
        for cc in [64, 66] {
            self.aplica_cc(cc, 0);
        }
        for s in 0..3 {
            self.all_notes_off(s);
        }
        self.piano_b.all_notes_off();
        // a camada A também: com o KB HOLD ou o pedal, soltar as teclas não parava o som dela
        self.va.all_notes_off();
        self.fm.all_notes_off();
        for l in 0..3 {
            self.syn_l[l].all_notes_off();
            self.fm_l[l].all_notes_off();
        }
        self.b3_b.all_notes_off();
        for p in self.syn_smp.iter_mut() {
            p.all_notes_off();
        }
        self.synth_pedal_held = [false; 128];
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) {
        diag::NOTES_ON.fetch_add(1, Ordering::Relaxed);
        diag::LAST_NOTE.store(key as u32, Ordering::Relaxed);
        if velocity == 0 {
            return self.note_off(key);
        }
        self.apply_params();
        if self.mod_trig[FX_MASTER] {
            self.fx[FX_MASTER].retrigger();
        }
        for s in 0..3 {
            if !self.sec[s].on || !self.hears(s) || !self.audible(s) {
                continue;
            }
            // KEY ZONE: a seção só toca entre a nota mais grave e a mais aguda dela
            let [lo, hi] = self.key_zone[s];
            if key < lo.min(hi) || key > hi.max(lo) {
                continue;
            }
            let n = key as i32 + 12 * self.sec[s].octave + self.transpose;
            if !(0..=127).contains(&n) {
                continue;
            }
            // MIDI TRIG: os LFOs dos efeitos da seção (e das camadas) recomeçam
            for l in 0..4 {
                let c = if l == 0 { s } else if XFX_LAYER.contains(&(s, l)) { fx_chain_of(s, l) } else { continue };
                if self.mod_trig[c] {
                    self.fx[c].retrigger();
                }
            }
            let n = n as u8;
            let k = key as usize & 127;
            if self.sec[s].held[k] >= 0 {
                let old = self.sec[s].held[k] as u8;
                self.section_note_off(s, old);
            } else {
                self.sec[s].keys_down += 1;
            }
            self.sec[s].held[k] = n as i16;
            self.sec[s].held_ch[k] = self.event_ch;
            self.sec[s].sleeping = false;
            self.sec[s].quiet_frames = 0;
            let lon = self.layer_on[s];
            if s == SEC_PIANO && lon[1] {
                self.piano_b.note_on(n, velocity);
            }
            if s == SEC_SYNTH {
                self.synth_pedal_held[n as usize] = false;
                for l in 0..3 {
                    if lon[l + 1] {
                        if self.smp_live(l + 1) {
                            // amostra Nord: toca pelo synth (filtro, envelopes, LFO e vibrato)
                            self.syn_l[l].note_on(n, velocity);
                        } else if self.fm_mode_l[l] && self.syn_l[l].arp == ksyn::Arp::Off {
                            self.fm_l[l].note_on(n, velocity);
                        } else {
                            self.syn_l[l].note_on(n, velocity);
                        }
                    }
                }
            }
            if s == SEC_ORGAN && lon[1] {
                self.b3_b.note_on(n);
            }
            if !lon[0] {
                continue;
            }
            match s {
                SEC_PIANO if self.piano_model == 4 => match self.ep_rec_index().filter(|_| self.realismo > 0.0) {
                    Some(i) => self.ep_rec[i].note_on(n, velocity),
                    None => self.clav.note_on(n, velocity),
                },
                SEC_PIANO if self.piano_model >= 5 => match self.ep_rec_index() {
                    Some(i) => self.ep_rec[i].note_on(n, velocity),
                    None => self.cp.note_on(n, velocity),
                },
                SEC_PIANO if self.piano_model > 0 => match self.ep_rec_index() {
                    Some(i) => self.ep_rec[i].note_on(n, velocity),
                    None if self.realismo > 0.0 => self.cp.note_on(n, velocity),
                    None => self.ep.note_on(n, velocity),
                },
                SEC_PIANO => self.piano.note_on(n, velocity),
                SEC_SYNTH if self.smp_live(0) => {
                    self.synth_pedal_held[n as usize] = false;
                    self.va.note_on(n, velocity)
                }
                // FM-X; com o arpejador ligado a tecla vai para o synth, que tem o arpejo
                SEC_SYNTH if self.fm_mode && self.va.arp == ksyn::Arp::Off => self.fm.note_on(n, velocity),
                SEC_SYNTH => {
                    self.synth_pedal_held[n as usize] = false;
                    self.va.note_on(n, velocity)
                }
                _ => self.b3.note_on(n),
            }
        }
    }

    pub fn note_off(&mut self, key: u8) {
        diag::NOTES_OFF.fetch_add(1, Ordering::Relaxed);
        let k = key as usize & 127;
        for s in 0..3 {
            let n = self.sec[s].held[k];
            // MIDI por seção: o note-off de outro canal não solta a tecla (a mesma nota pode estar
            // segura em outro teclado)
            let ch = self.sec[s].held_ch[k];
            if n >= 0 && (!self.midi_multi || self.event_ch == 0 || ch == 0 || ch == self.event_ch) {
                self.sec[s].held[k] = -1;
                self.sec[s].keys_down = self.sec[s].keys_down.saturating_sub(1);
                self.section_note_off(s, n as u8);
            }
        }
    }

    /// Canal MIDI (1..16) dos próximos eventos; 0 = sem canal (todas as seções escutam).
    pub fn set_channel(&mut self, ch: u8) {
        self.event_ch = ch.min(16);
    }

    /// A seção `s` escuta o evento atual? (MIDI por seção ligado = só o canal dela)
    pub(super) fn hears(&self, s: usize) -> bool {
        !self.midi_multi || self.event_ch == 0 || self.midi_ch[s] == self.event_ch
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        diag::CCS.fetch_add(1, Ordering::Relaxed);
        self.apply_params();
        let [sus, pbmod, at, expr] = self.accept;
        match number {
            64 if !sus => return,
            1 if !pbmod => return,
            CC_AFTERTOUCH => {
                // aftertouch: vibrato do synth, como a roda
                if at {
                    self.aftertouch(value as f32 / 127.0);
                }
                return;
            }
            11 => {
                if expr {
                    self.expression = value as f32 / 127.0;
                    // o pedal de expressão também é fonte do MORPH
                    self.set_morph_src(2, self.expression);
                }
                return;
            }
            _ => {}
        }
        self.aplica_cc(number, value);
    }

    /// Aftertouch: vibrato do synth, como a roda.
    pub(super) fn aftertouch(&mut self, v: f32) {
        self.set_morph_src(1, v);
        self.va.vibrato_ctrl = v;
        self.fm.mod_wheel = v;
        for l in 0..3 {
            self.syn_l[l].vibrato_ctrl = v;
            self.fm_l[l].mod_wheel = v;
        }
    }

    /// O controlador já aceito (ver `accept`).
    pub(super) fn aplica_cc(&mut self, number: u8, value: u8) {
        match number {
            64 => {
                let down = value >= 64;
                self.pedal = down;
                if !down {
                    for n in 0..128 {
                        if self.synth_pedal_held[n] {
                            self.synth_pedal_held[n] = false;
                            self.syn_va_off(n as u8);
                        }
                    }
                }
                self.piano.controller(number, value);
                self.ep.controller(number, value);
                for r in self.ep_rec.iter_mut() {
                    r.controller(number, value);
                }
                self.clav.controller(number, value);
                self.cp.controller(number, value);
                self.fm.set_sustain(down);
                for l in 0..3 {
                    self.fm_l[l].set_sustain(down);
                }
                self.piano_b.controller(number, value);
                for p in self.syn_smp.iter_mut() {
                    p.controller(number, value);
                }
            }
            1 => {
                self.set_morph_src(0, value as f32 / 127.0);
                self.va.vibrato_ctrl = value as f32 / 127.0;
                self.fm.mod_wheel = value as f32 / 127.0;
                self.vocoder.wheel = value as f32 / 127.0;
                for l in 0..3 {
                    self.syn_l[l].vibrato_ctrl = value as f32 / 127.0;
                    self.fm_l[l].mod_wheel = value as f32 / 127.0;
                }
            }
            // ALL SOUND OFF / ALL NOTES OFF: como o pânico (antes ficavam soando o piano B, as camadas
            // do synth com KB HOLD ou pedal e o órgão B)
            120 | 123 => self.panic(),
            _ => {
                self.piano.controller(number, value);
                self.ep.controller(number, value);
                for r in self.ep_rec.iter_mut() {
                    r.controller(number, value);
                }
                self.clav.controller(number, value);
                self.cp.controller(number, value);
                self.piano_b.controller(number, value);
            }
        }
    }

    /// `value` de -1 a 1 (ponta a ponta); 2 semitons, como no Nord.
    pub fn pitch_bend(&mut self, value: f32) {
        if !self.accept[1] {
            return;
        }
        self.aplica_bend(value);
    }

    pub(super) fn aplica_bend(&mut self, value: f32) {
        // um NaN passaria pelo clamp e iria para a afinação de todas as vozes
        if !value.is_finite() {
            return;
        }
        let c = value.clamp(-1.0, 1.0) * 200.0;
        self.va.bend_cents = c;
        self.fm.bend_semis = c / 100.0;
        self.b3.set_bend_cents(c);
        self.b3_b.set_bend_cents(c);
        for l in 0..3 {
            self.syn_l[l].bend_cents = c;
            self.fm_l[l].bend_semis = c / 100.0;
        }
    }
}
