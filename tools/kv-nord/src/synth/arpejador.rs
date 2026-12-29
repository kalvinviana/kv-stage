//! O arpejador: modos, padrões, desenho em passos e KB HOLD. As contas sem estado ficam em `arpejo.rs`.

use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arp {
    Off,
    Up,
    Down,
    UpDown,
    Random,
    Poly,
    Gate,
    // ordens dos VSTs (0.34.0), na ordem de `arpejo::casa_da_vez`
    UpDownPontas,
    DownUp,
    DownUpPontas,
    Tocada,
    DeFora,
    DeDentro,
    SemRepetir,
    Passeia,
    Duas,
    Quatro,
}

impl Arp {
    /// Valor do `ArpMode`
    pub fn do_valor(i: i32) -> Self {
        use Arp::*;
        [Off, Up, Down, UpDown, Random, Poly, Gate, UpDownPontas, DownUp, DownUpPontas, Tocada, DeFora, DeDentro, SemRepetir, Passeia, Duas, Quatro][i.clamp(0, 16) as usize]
    }

    /// direção em `arpejo::casa_da_vez`
    pub(super) fn direcao(self) -> u8 {
        match self {
            Arp::Down => 1,
            Arp::UpDown => 2,
            Arp::Random => 3,
            x if x as u8 > Arp::Gate as u8 => x as u8 - 3,
            _ => 0,
        }
    }
}

/// PATTERN do arpejador: 16 passos (0 = pausa, 1 = nota, 2 = acento, 3 = uma oitava acima).
/// O 0 é "sem padrão" (todos os passos tocam, sem acento). PTRN LNGTH escolhe quantos passos
/// do padrão se repetem.
pub const ARP_PATTERNS: [[u8; 16]; 9] = [
    [1; 16],
    [2, 1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1, 2, 1, 1, 1],
    [0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1, 0, 1],
    [2, 0, 1, 1, 2, 0, 1, 1, 2, 0, 1, 1, 2, 0, 1, 1],
    [2, 0, 0, 1, 0, 0, 1, 0, 2, 0, 0, 1, 0, 0, 1, 0],
    [2, 0, 0, 1, 0, 0, 1, 0, 0, 0, 1, 0, 1, 0, 0, 0],
    [1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3, 1, 3],
    [2, 1, 3, 1, 2, 1, 3, 1, 2, 1, 3, 1, 2, 1, 3, 1],
    [2, 0, 1, 0, 2, 0, 1, 0, 2, 0, 1, 0, 2, 0, 1, 0],
];
/// ArpPattern = 9: em vez de um ritmo pronto toca o DESENHO do editor de arpejo (`ArpPasso`).
pub const ARP_DESENHO: u8 = ARP_PATTERNS.len() as u8;
/// Passos do desenho (o tamanho usado é o ArpPatternLength). O Nord vai até 16.
pub const ARP_PASSOS: usize = 32;
/// Linhas do desenho: 0..=7 = notas do acorde da grave para a aguda (passando da última, repetem
/// uma oitava acima), 8 = BAIXO (a mais grave, uma oitava abaixo), 9 = ACORDE inteiro.
pub const ARP_L_BAIXO: u32 = 8;
pub const ARP_L_ACORDE: u32 = 9;
/// Um passo do desenho. Cada passo são três parâmetros, números inteiros que cabem sem perda num
/// f32 (menores que 2^24):
/// - `ArpStepNotes`: linhas acesas (bits 0..9), volume 0..100 (bits 10..16), repetir 1..4 (menos
///   1, bits 17..18) e quantos passos o BAIXO dura (bits 19..23; 0 = o mesmo dos outros);
/// - `ArpStepShape`: duração em vinte avos de passo (bits 0..9), altura + 24 (bits 10..15) e
///   chance 0..100 (bits 16..22);
/// - `ArpStepExtra`: linha ORDEM (bit 0: a próxima nota do arpejo, pela direção) e pan 0..100
///   (bits 1..7, 50 = meio); desde a 0.34.0 BRILHO -64..63 (bits 8..14, complemento de dois), DESLIZE
///   (bit 15), ATRASO em 32 avos de passo (bits 16..19) e CONDIÇÃO (bits 20..22, `arpejo::condicao`).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ArpPasso {
    pub linhas: u16,
    pub volume: f32,
    pub repete: u8,
    pub baixo: u8,
    /// em passos
    pub dura: f32,
    pub altura: i8,
    pub chance: f32,
    /// linha ORDEM acesa
    pub ordem: bool,
    /// 0 = esquerda, 0,5 = meio, 1 = direita
    pub pan: f32,
    /// corte do filtro, em oitavas (-4..+4)
    pub brilho: f32,
    /// a nota escorrega da anterior até a altura dela
    pub desliza: bool,
    /// quanto o passo entra depois da hora, em passos (0..15/32)
    pub atraso: f32,
    pub condicao: u8,
}

pub const ARP_NOTAS_MAX: f32 = 16_777_215.0;
pub const ARP_NOTAS_DEF: f32 = (80 << 10) as f32;
pub const ARP_FORMA_MAX: f32 = 8_388_607.0;
pub const ARP_FORMA_DEF: f32 = (16 + (24 << 10) + (100 << 16)) as f32;
pub const ARP_EXTRA_MAX: f32 = 16_777_215.0;
pub const ARP_EXTRA_DEF: f32 = (50 << 1) as f32;
impl ArpPasso {
    pub fn vazio() -> Self {
        let mut p = Self { linhas: 0, volume: 0.0, repete: 1, baixo: 0, dura: 0.0, altura: 0, chance: 0.0, ordem: false, pan: 0.5, brilho: 0.0, desliza: false, atraso: 0.0, condicao: 0 };
        p.set_notas(ARP_NOTAS_DEF);
        p.set_forma(ARP_FORMA_DEF);
        p.set_extra(ARP_EXTRA_DEF);
        p
    }

    /// Valor do `ArpStepNotes`: linhas (bits), volume e repetir (1..4) e passos do BAIXO (0..31)
    pub fn notas(linhas: u32, volume: u32, repete: u32, baixo: u32) -> f32 {
        ((linhas & 0x3FF) | volume.min(100) << 10 | (repete.clamp(1, 4) - 1) << 17 | baixo.min(31) << 19) as f32
    }

    /// Valor do `ArpStepShape`: duração em vinte avos de passo, altura em semitons e chance 0..100
    pub fn forma(dura: u32, altura: i32, chance: u32) -> f32 {
        (dura.clamp(1, 640) | ((altura.clamp(-24, 24) + 24) as u32) << 10 | chance.min(100) << 16) as f32
    }

    /// Valor do `ArpStepExtra`: linha ORDEM e pan 0..100
    pub fn extra(ordem: bool, pan: u32) -> f32 {
        (u32::from(ordem) | pan.min(100) << 1) as f32
    }

    /// Os ajustes da 0.34.0 no `ArpStepExtra`, para somar ao `extra`: brilho -64..63, deslize, atraso
    /// 0..15 e condição 0..7
    pub fn extra2(brilho: i32, desliza: bool, atraso: u32, condicao: u32) -> f32 {
        ((brilho.clamp(-64, 63) & 0x7F) as u32 * 256 + u32::from(desliza) * 32_768 + atraso.min(15) * 65_536 + condicao.min(7) * 1_048_576) as f32
    }

    /// Nada aceso: pausa
    pub fn pausa(&self) -> bool {
        self.linhas == 0 && !self.ordem
    }

    pub fn set_extra(&mut self, v: f32) {
        let x = v.round().clamp(0.0, ARP_EXTRA_MAX) as u32;
        self.ordem = x & 1 != 0;
        self.pan = ((x >> 1) & 0x7F).min(100) as f32 / 100.0;
        let b = ((x >> 8) & 0x7F) as i32;
        self.brilho = (if b > 63 { b - 128 } else { b }) as f32 / 16.0;
        self.desliza = (x >> 15) & 1 != 0;
        self.atraso = ((x >> 16) & 15) as f32 / 32.0;
        self.condicao = ((x >> 20) & 7) as u8;
    }

    pub fn set_notas(&mut self, v: f32) {
        let x = v.round().clamp(0.0, ARP_NOTAS_MAX) as u32;
        self.linhas = (x & 0x3FF) as u16;
        self.volume = ((x >> 10) & 0x7F).min(100) as f32 / 100.0;
        self.repete = ((x >> 17) & 3) as u8 + 1;
        self.baixo = ((x >> 19) & 31) as u8;
    }

    pub fn set_forma(&mut self, v: f32) {
        let x = v.round().clamp(0.0, ARP_FORMA_MAX) as u32;
        self.dura = (x & 0x3FF).max(1) as f32 / 20.0;
        self.altura = (((x >> 10) & 0x3F) as i32 - 24).clamp(-24, 24) as i8;
        self.chance = ((x >> 16) & 0x7F).min(100) as f32 / 100.0;
    }
}

/// Nota do desenho que está soando
#[derive(Clone, Copy)]
pub(super) struct ArpSom {
    pub(super) nota: u8,
    /// quanto falta, em passos
    pub(super) falta: f32,
    /// toque que a acendeu (duas linhas podem cair na mesma nota: ela toca uma vez só)
    pub(super) toque: u32,
}

/// Nota do ESPALHAR esperando a vez
#[derive(Clone, Copy)]
pub(super) struct ArpEspera {
    /// quanto falta, em passos
    pub(super) falta: f32,
    pub(super) nota: u8,
    pub(super) vel: f32,
    pub(super) dura: f32,
    pub(super) desliza: bool,
    pub(super) brilho: f32,
    pub(super) toque: u32,
}

/// O desenho como estava antes da troca de vaga: toca até a hora de entrar o novo.
#[derive(Clone)]
pub(super) struct ArpVelho {
    pub(super) passos: [ArpPasso; ARP_PASSOS],
    pub(super) plen: u8,
    pub(super) ini: u8,
    pub(super) faixas: [u8; ARP_FAIXAS],
}

/// Notas do desenho soando juntas; passando disso a mais antiga é solta.
pub(super) const ARP_SONS_MAX: usize = 64;
/// RANGE do arpejador: até 4 oitavas
pub(super) const ARP_MAX_RANGE: usize = 4;
/// O que o arpejador manda para o FM-X
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum ArpEv {
    On(u8, u8),
    Off(u8),
    /// a nota que acabou de entrar escorrega: de quantos semitons e em quanto tempo (s)
    Desliza(f32, f32),
    /// solta tudo (acorde do POLY/GATE, fim do arpejo)
    Solta,
}

/// Um passo gera no máximo 128 notas e 2 solturas; a fila é esvaziada a cada amostra.
pub(super) const ARP_EV_MAX: usize = 256;
/// SINCRONIA do arpejador: passos por tempo (0 = LIVRE, pelo RATE); 1/4, 1/8, 1/8T, 1/16, 1/16T, 1/32
/// e, desde a 0.33.0 (as que faltavam do Nord), 1/2, 1/2T e 1/4T
/// Desde a 0.34.0: 1/1, 1/1T, 1/1., 1/2., 1/4., 1/8., 1/16., 1/32., 1/32T, 1/64 e 1/64T
pub const ARP_SYNC_MAX: usize = 20;
pub(super) const ARP_SYNC_STEPS: [f32; ARP_SYNC_MAX + 1] = [
    0.0, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 0.5, 0.75, 1.5, 0.25, 0.375, 1.0 / 6.0, 1.0 / 3.0, 2.0 / 3.0, 4.0 / 3.0, 8.0 / 3.0, 16.0 / 3.0, 12.0, 16.0, 24.0,
];

impl KvSynth {
    /// O KB HOLD vale nesta camada?
    pub(super) fn arp_segurando(&self) -> bool {
        self.arp_hold && !self.arp_mais.fora_do_hold
    }

    /// Começa do primeiro passo, já; no RELÓGIO, entra no passo em que o relógio está.
    pub(super) fn arp_comeca(&mut self) {
        self.arp_i = -1;
        self.arp_dir = 1;
        self.arp_step = 0;
        self.arp_volta = 0;
        self.arp_rep = 4;
        self.arp_conta = 0;
        self.arp_total = 0;
        self.arp_t = if self.arp_desenhado() { self.arp_cheio() } else { 1.0 };
        self.arp_pos = 0;
        self.arp_parou = false;
        self.arp_solto = 0.0;
        self.arp_espera.clear();
        // o sorteio do arpejo começa igual em todas as camadas (GROUP) e muda a cada começo
        self.arp_inicios = self.arp_inicios.wrapping_add(1);
        self.arp_rng = self.arp_inicios.wrapping_mul(0x9E37_79B9) | 1;
        if self.arp_mais.gatilho == 2 {
            let n = self.arp_relogio.floor();
            self.arp_t = (self.arp_relogio - n) as f32;
            self.arp_total = (n as u64 % (1 << 24)) as u32 + 1;
            let t = u32::from(self.arp_tamanho().1);
            self.arp_step = self.arp_total % t;
            self.arp_volta = self.arp_total / t;
            // o suingue faz o passo par durar mais; a marca do passo seguinte é a mesma
            if self.arp_total % 2 == 0 {
                self.arp_t += self.arp_cheio() - 1.0;
            }
        }
    }

    /// As teclas que o arpejador está tocando.
    #[cfg(test)]
    pub fn teclas_do_arpejo(&self) -> Vec<u8> {
        self.held.iter().map(|x| x.0).collect()
    }

    pub(super) fn arp_sorte(&mut self) -> f32 {
        self.arp_rng ^= self.arp_rng << 13;
        self.arp_rng ^= self.arp_rng >> 17;
        self.arp_rng ^= self.arp_rng << 5;
        self.arp_rng as f32 / u32::MAX as f32
    }

    /// Põe um ajuste de `ARP_MAIS_PARAMS`.
    pub fn set_arp_mais(&mut self, k: usize, v: f32) {
        let n = v.round().max(0.0) as u8;
        match k {
            11 => self.arp_ini = n.min(ARP_PASSOS as u8 - 1),
            12 if n != self.arp_mais.vaga && self.arp_mais.troca > 0 && self.arp != Arp::Off && !self.held.is_empty() && self.arp_pattern == ARP_DESENHO => {
                // tocando: o desenho de agora continua até a hora de trocar (os passos novos chegam
                // logo depois deste número)
                if self.arp_velho.is_none() {
                    if let Some(mut b) = self.arp_velho_livre.take() {
                        *b = ArpVelho { passos: self.arp_desenho, plen: self.arp_plen, ini: self.arp_ini, faixas: self.arp_faixas };
                        self.arp_velho = Some(b);
                    }
                }
            }
            26.. => {
                if let Some(x) = self.arp_faixas.get_mut(k - 26) {
                    *x = n.min(ARP_PASSOS as u8);
                }
            }
            _ => {}
        }
        self.arp_mais.poe(k, v);
        let novo = self.arp_mais.age_no_ritmo();
        if novo != self.arp_ritmo_novo {
            let antes = self.arp_desenhado();
            self.arp_ritmo_novo = novo;
            if antes != self.arp_desenhado() {
                self.arp_stop();
                self.arp_rep = 4;
            }
        }
        if (k == 20 || k == 21) && self.arp != Arp::Off {
            self.arp_mudou = true;
        }
        if k == 23 && self.arp_mais.fora_do_hold && self.teclas == 0 {
            self.held.clear();
            self.arp_stop();
        }
    }

    /// Toca pelo caminho do desenho: o DESENHO ou um ritmo pronto com ordem ou ajuste novo.
    #[inline]
    pub(super) fn arp_desenhado(&self) -> bool {
        self.arp_pattern == ARP_DESENHO || self.arp_ritmo_novo || self.arp as u8 > Arp::Gate as u8
    }

    /// 1º passo e quantos passos o ritmo de agora tem
    pub(super) fn arp_tamanho(&self) -> (u8, u8) {
        let (ini, n) = match &self.arp_velho {
            _ if self.arp_pattern == 0 => (0, 1),
            _ if self.arp_pattern != ARP_DESENHO => (0, self.arp_plen),
            Some(v) => (v.ini, v.plen),
            None => (self.arp_ini, self.arp_plen),
        };
        let ini = ini.min(ARP_PASSOS as u8 - 1);
        (ini, n.clamp(1, ARP_PASSOS as u8 - ini))
    }

    /// O passo na posição `i`, com as faixas de tamanho próprio na posição delas.
    pub(super) fn arp_monta(&self, i: usize) -> ArpPasso {
        if self.arp_pattern != ARP_DESENHO {
            // ritmo pronto: pausa, nota, acento ou oitava acima, sempre na ORDEM
            let x = if self.arp_pattern == 0 { 2 } else { ARP_PATTERNS[usize::from(self.arp_pattern).min(ARP_PATTERNS.len() - 1)][i % 16] };
            let mut p = ArpPasso::vazio();
            p.ordem = x > 0;
            p.volume = if x == 2 { 1.0 } else { 0.75 };
            p.dura = 1.0;
            p.altura = if x == 3 { 12 } else { 0 };
            return p;
        }
        let (passos, faixas) = match &self.arp_velho {
            Some(v) => (&v.passos, &v.faixas),
            None => (&self.arp_desenho, &self.arp_faixas),
        };
        let mut p = passos[i];
        for (f, &n) in faixas.iter().enumerate() {
            if n == 0 {
                continue;
            }
            let q = &passos[self.arp_total as usize % usize::from(n)];
            match f {
                ARP_F_VOLUME => p.volume = q.volume,
                ARP_F_DURA => p.dura = q.dura,
                ARP_F_ALTURA => p.altura = q.altura,
                ARP_F_REPETE => p.repete = q.repete,
                ARP_F_CHANCE => p.chance = q.chance,
                ARP_F_LADO => p.pan = q.pan,
                ARP_F_BRILHO => p.brilho = q.brilho,
                _ => p.atraso = q.atraso,
            }
        }
        p
    }

    /// Quanto dura o passo de agora: com o SUINGUE, o ímpar dura mais e o par menos.
    pub(super) fn arp_cheio(&self) -> f32 {
        // (o total já conta o passo que está soando)
        let s = 0.5 * self.arp_mais.swing;
        if self.arp_total % 2 == 1 { 1.0 + s } else { 1.0 - s }
    }

    /// Nota do arpejador: nas vozes daqui ou, com `arp_fm`, para o FM-X.
    pub(super) fn arp_on(&mut self, note: u8, vel: f32) {
        if self.arp_fm {
            self.arp_manda(ArpEv::On(note, (vel * 127.0).round().clamp(1.0, 127.0) as u8));
        } else {
            self.voice_on(note, vel);
        }
    }

    pub(super) fn arp_off(&mut self, note: u8) {
        if self.arp_fm {
            self.arp_manda(ArpEv::Off(note));
        } else {
            self.voice_off(note);
        }
    }

    pub(super) fn arp_manda(&mut self, e: ArpEv) {
        // cheia, a fila não cresce (a thread de áudio não aloca)
        if self.arp_ev.len() < ARP_EV_MAX {
            self.arp_ev.push(e);
        }
    }

    /// Diz se a camada toca o FM-X. Na troca, a nota do arpejo que soava é solta no motor antigo;
    /// as teclas seguras continuam no arpejo.
    pub fn set_arp_fm(&mut self, on: bool, fm: &mut crate::fm::KvFm) {
        if on != self.arp_fm {
            self.arp_stop();
            self.arp_passa(fm);
            self.arp_fm = on;
            self.arp_mudou = true;
        }
    }

    /// FM-X com o arpejador ligado: anda uma amostra. Verdadeiro = há notas para `arp_passa`.
    #[inline]
    pub fn arp_anda(&mut self) -> bool {
        self.arp_tick();
        !self.arp_ev.is_empty()
    }

    /// Entrega ao FM-X as notas do arpejador que estavam na fila.
    pub fn arp_passa(&mut self, fm: &mut crate::fm::KvFm) {
        for e in self.arp_ev.drain(..) {
            match e {
                ArpEv::On(n, v) => fm.note_on(n, v),
                ArpEv::Off(n) => fm.solta(Some(n)),
                ArpEv::Desliza(semis, t) => fm.desliza(semis, t),
                ArpEv::Solta => fm.solta(None),
            }
        }
    }

    /// Troca o RITMO. Entrando no desenho ou saindo dele, o que soava é solto.
    pub fn set_arp_pattern(&mut self, p: u8) {
        if (p == ARP_DESENHO) != (self.arp_pattern == ARP_DESENHO) {
            self.arp_stop();
            self.arp_rep = 4;
            self.arp_mudou = true;
            self.arp_larga_velho();
        }
        self.arp_pattern = p;
    }

    /// Dureza do GATE (ENV do Nord): 0 = macio, 1 = duro. A passagem do volume vai de 120 ms a 1,5 ms.
    pub fn set_arp_dureza(&mut self, h: f32) {
        let t = 0.0015 * 80f32.powf(1.0 - h.clamp(0.0, 1.0));
        self.arp_lr_k = 1.0 - (-1.0 / (t * self.sr)).exp();
    }

    /// O desenho está mexendo no volume da camada?
    #[inline]
    pub fn arp_mexe(&self) -> bool {
        self.arp != Arp::Off && self.arp_desenhado() || self.arp_lr != [1.0; 2] || self.arp_bri_s != 0.0
    }

    /// Alguma voz ainda soa com o BRILHO ou o DESLIZE do arpejo? (O caminho em SIMD não os tem.)
    pub fn arp_nas_vozes(&self) -> bool {
        self.voices.iter().any(|v| v.active && (v.arp_cut != 0.0 || v.arp_gl != 0.0))
    }

    /// Fim da troca de vaga: vale o desenho novo.
    pub(super) fn arp_larga_velho(&mut self) {
        if let Some(v) = self.arp_velho.take() {
            self.arp_velho_livre = Some(v);
        }
    }

    /// Uma amostra do volume da camada: o corte do GATE e o pan do passo.
    pub(super) fn arp_lr_anda(&mut self) {
        let mut quer = [1.0f32; 2];
        let mut k = self.arp_pan_k;
        if self.arp != Arp::Off && self.arp_desenhado() {
            let p = &self.arp_passo;
            let mut v = 1.0;
            if self.arp == Arp::Gate {
                let rep = f32::from(p.repete);
                let t = self.arp_t - p.atraso;
                let k0 = (t.clamp(0.0, 0.9999) * rep).floor();
                let f = t * rep - k0;
                v = if self.arp_aberto && !self.arp_parou && t >= 0.0 && f < p.dura * self.arp_mais.dura { p.volume * self.arp_some(k0) } else { 0.0 };
                k = self.arp_lr_k;
            }
            quer = [v * (2.0 - 2.0 * p.pan).min(1.0), v * (2.0 * p.pan).min(1.0)];
        }
        let b = if self.arp == Arp::Off || !self.arp_fm { 0.0 } else { self.arp_bri };
        self.arp_bri_s += (b - self.arp_bri_s) * self.arp_pan_k;
        if (self.arp_bri_s - b).abs() < 1e-5 {
            self.arp_bri_s = b;
        }
        for (a, q) in self.arp_lr.iter_mut().zip(quer) {
            *a += (q - *a) * k;
            if (*a - q).abs() < 1e-5 {
                *a = q;
            }
        }
    }

    /// Volume da repetição `k` do passo (0 = a primeira), pelo SOME/CRESCE.
    pub(super) fn arp_some(&self, k: f32) -> f32 {
        let (x, n) = (self.arp_mais.rep_vol, f32::from(self.arp_passo.repete));
        if x < 0.0 { 1.0 + x * k / n } else { 1.0 - x * (n - 1.0 - k).max(0.0) / n }
    }

    pub(super) fn arp_stop(&mut self) {
        self.arp_mudou = true;
        self.arp_espera.clear();
        self.arp_antes = None;
        self.arp_bri = 0.0;
        while let Some(s) = self.arp_sons.pop() {
            self.arp_off(s.nota);
        }
        if let Some(n) = self.arp_note.take() {
            self.arp_off(n);
        }
        if self.arp_chord_on && self.arp_fm {
            self.arp_manda(ArpEv::Solta);
            self.arp_chord_on = false;
        }
        if self.arp_chord_on {
            for v in self.voices.iter_mut() {
                if v.gate {
                    v.gate = false;
                    v.amp.stage = 3;
                    v.fenv.stage = 3;
                }
            }
            self.arp_chord_on = false;
        }
    }

    /// Uma amostra do desenho: solta o que venceu, toca as repetições do passo e o passo seguinte.
    pub(super) fn arp_desenha(&mut self, anda: f32) {
        if self.arp == Arp::Gate {
            if self.arp_mudou {
                self.arp_segura();
            }
            let cheio = self.arp_cheio();
            if self.arp_t >= cheio {
                self.arp_t -= cheio;
                self.arp_proximo();
            }
            return;
        }
        let mut i = 0;
        while i < self.arp_sons.len() {
            self.arp_sons[i].falta -= anda;
            if self.arp_sons[i].falta <= 0.0 {
                let s = self.arp_sons.remove(i);
                self.arp_off(s.nota);
            } else {
                i += 1;
            }
        }
        self.arp_espalha_anda(anda);
        self.arp_repete();
        let cheio = self.arp_cheio();
        if self.arp_t < cheio {
            return;
        }
        self.arp_t -= cheio;
        self.arp_rep = if self.arp_proximo() { 0 } else { 4 };
        self.arp_repete();
    }

    /// Toca o passo e as repetições dele, cada uma na sua hora.
    pub(super) fn arp_repete(&mut self) {
        let rep = self.arp_passo.repete;
        // o ATRASO do passo e o HUMANO empurram todas juntas, sem sair do passo
        let atraso = self.arp_passo.atraso + self.arp_solto;
        let cheio = self.arp_cheio();
        if self.arp_rep < rep && self.arp_t < cheio && self.arp_t >= atraso + f32::from(self.arp_rep) * ((cheio - atraso) / f32::from(rep)) {
            self.arp_toca_passo();
            self.arp_rep += 1;
        }
    }

    /// Notas do ESPALHAR que chegaram na vez.
    pub(super) fn arp_espalha_anda(&mut self, anda: f32) {
        let mut i = 0;
        while i < self.arp_espera.len() {
            self.arp_espera[i].falta -= anda;
            if self.arp_espera[i].falta <= 0.0 {
                let e = self.arp_espera.remove(i);
                self.arp_acende(e);
            } else {
                i += 1;
            }
        }
    }

    /// Vai para o passo seguinte. Falso = pausa. A CHANCE vale para o passo inteiro, com as
    /// repetições.
    pub(super) fn arp_proximo(&mut self) -> bool {
        // hora de entrar o desenho da vaga nova? (0 já, 1 no passo, 2 a cada 4 passos, 3 no fim)
        if self.arp_velho.is_some() {
            let fim = self.arp_step >= u32::from(self.arp_tamanho().1);
            let sai = match self.arp_mais.troca {
                0 | 1 => true,
                2 => self.arp_total % 4 == 0,
                _ => fim,
            };
            if sai {
                self.arp_larga_velho();
                if self.arp_mais.troca != 1 {
                    self.arp_step = 0;
                    self.arp_volta = 0;
                }
            }
        }
        let (ini, n) = self.arp_tamanho();
        let n = u32::from(n);
        if self.arp_step >= n {
            self.arp_step = 0;
            self.arp_volta = self.arp_volta.wrapping_add(1);
        }
        let m = self.arp_mais;
        if m.voltas > 0 && self.arp_volta >= m.voltas {
            self.arp_parou = true;
        }
        let (c, casas) = (self.arp_step as usize, n as usize);
        // por onde o desenho anda: frente, ré, vai e volta (uma volta cada), sorteia, passeia
        let pos = match m.anda {
            0 => c,
            1 => casas - 1 - c,
            2 => casa_da_vez(2, self.arp_volta as usize % 1024 * casas + c, casas, 0, 0.0),
            3 => casa_da_vez(3, c, casas, 0, self.arp_sorte()),
            _ => {
                let s = self.arp_sorte();
                casa_da_vez(11, self.arp_total as usize, casas, self.arp_pos.min(casas - 1), s)
            }
        };
        self.arp_pos = pos;
        self.arp_passo = self.arp_monta(usize::from(ini) + pos);
        self.arp_step += 1;
        self.arp_total = self.arp_total.wrapping_add(1);
        let p = self.arp_passo;
        let chance = p.chance * m.chance;
        self.arp_solto = if m.humano > 0.0 { m.humano * 0.2 * self.arp_sorte() } else { 0.0 };
        self.arp_aberto = !self.arp_parou && !p.pausa() && condicao(p.condicao, self.arp_volta) && (chance >= 1.0 || self.arp_sorte() < chance);
        self.arp_bri = if self.arp_aberto { p.brilho * m.brilho } else { self.arp_bri };
        self.arp_aberto
    }

    /// As teclas seguras com o ACORDE POR TECLA, cada nota uma vez.
    pub(super) fn arp_junta(&self, notas: &mut Vec<(u8, f32)>) {
        notas.clear();
        let m = &self.arp_mais;
        if m.acorde == 0 {
            notas.extend_from_slice(&self.held);
            return;
        }
        let mut sai = [0i32; 4];
        for &(t, v) in &self.held {
            let n = acorde_da_tecla(t, m, &mut sai);
            for &x in &sai[..n] {
                if (0..=127).contains(&x) && !notas.iter().any(|y| i32::from(y.0) == x) && notas.len() < notas.capacity() {
                    notas.push((x as u8, v));
                }
            }
        }
    }

    /// GATE do desenho: as teclas seguras tocam sem parar (o passo só corta o volume).
    pub(super) fn arp_segura(&mut self) {
        self.arp_mudou = false;
        let mut notas = std::mem::take(&mut self.arp_notes);
        self.arp_junta(&mut notas);
        let mut i = 0;
        while i < self.arp_sons.len() {
            let n = self.arp_sons[i].nota;
            if notas.iter().any(|h| h.0 == n) {
                i += 1;
            } else {
                self.arp_sons.remove(i);
                self.arp_off(n);
            }
        }
        for &(n, v) in &notas {
            if self.arp_sons.len() < ARP_SONS_MAX && !self.arp_sons.iter().any(|s| s.nota == n) {
                self.arp_on(n, v);
                self.arp_sons.push(ArpSom { nota: n, falta: f32::INFINITY, toque: 0 });
            }
        }
        self.arp_notes = notas;
    }

    /// Linha ORDEM: a próxima nota do arpejo (ou, no POLY, a próxima inversão do acorde), pela
    /// direção, pelo ZIGZAG e pelas OITAVAS, como no Nord. `notas` = teclas seguras, da grave para
    /// a aguda (ou, na ordem TOCADA, na ordem das teclas).
    pub(super) fn arp_toca_ordem(&mut self, notas: &[(u8, f32)], p: &ArpPasso, dura: f32) {
        let mut seq = std::mem::take(&mut self.arp_seq);
        seq.clear();
        let r = self.arp_range.clamp(1.0, ARP_MAX_RANGE as f32 + 1.0);
        let (cheias, resto) = (r.floor() as i32, 12.0 * r.fract());
        let baixa = notas.iter().map(|x| i32::from(x.0)).min().unwrap_or(0);
        for o in 0..=cheias {
            for &(n, v) in notas {
                let (n, sobe) = (i32::from(n), 12 * o);
                if (o < cheias || ((n - baixa) as f32) < resto - 1e-3) && n + sobe <= 127 && seq.len() < seq.capacity() {
                    seq.push(((n + sobe) as u8, v));
                }
            }
        }
        // POLY: uma janela do tamanho do acorde que anda pela lista (as inversões)
        let poly = matches!(self.arp, Arp::Poly);
        let mut janela = 1;
        if poly {
            seq.sort_unstable_by_key(|x| x.0);
            seq.dedup_by_key(|x| x.0);
            janela = notas.len().min(seq.len());
        }
        let casas = seq.len() + 1 - janela;
        if self.arp_rep == 0 {
            let dir = if poly { self.arp_poly_dir } else { self.arp.direcao() };
            let c = self.arp_conta as usize + self.arp_mais.comeca;
            self.arp_conta = self.arp_conta.wrapping_add(1);
            // ZIGZAG: 0, 2, 1, 3, 2, 4...
            let c = if self.arp_zigzag { c / 2 + 2 * (c % 2) } else { c };
            let s = self.arp_sorte();
            self.arp_vez = casa_da_vez(dir, c, casas, self.arp_vez, s);
            if self.arp_mais.varia > 0.0 && self.arp_sorte() < self.arp_mais.varia {
                self.arp_vez = casa_da_vez(3, 0, casas, 0, self.arp_sorte());
            }
        }
        // (as teclas podem ter mudado entre duas repetições)
        let k = self.arp_vez.min(casas - 1);
        let sobe = i32::from(p.altura) + self.arp_desloca();
        for &(n, v) in &seq[k..k + janela] {
            self.arp_pede(i32::from(n) + sobe, v, dura);
        }
        self.arp_seq = seq;
    }

    /// Toca as linhas acesas do passo atual com as teclas seguras agora. ORDEM: DOWN conta as
    /// linhas da aguda para a grave e RND sorteia a nota de cada linha; as outras tocam como está
    /// desenhado. OITAVAS: cada volta do desenho sobe uma oitava.
    pub(super) fn arp_toca_passo(&mut self) {
        let p = self.arp_passo;
        let mut notes = std::mem::take(&mut self.arp_notes);
        self.arp_junta(&mut notes);
        let len = notes.len();
        let sobe = i32::from(p.altura) + self.arp_desloca() + 12 * (self.arp_volta % self.arp_range.clamp(1.0, ARP_MAX_RANGE as f32 + 1.0) as u32) as i32;
        let dura = p.dura * self.arp_mais.dura / f32::from(p.repete);
        self.arp_toque = self.arp_toque.wrapping_add(1);
        let espera = self.arp_espera.len();
        if len > 0 {
            if p.ordem && self.arp == Arp::Tocada {
                self.arp_toca_ordem(&notes, &p, dura);
            }
            // (as notas seguras não se repetem: a ordenação instável dá o mesmo resultado e não aloca)
            notes.sort_unstable_by_key(|x| x.0);
            if p.ordem && self.arp != Arp::Tocada {
                self.arp_toca_ordem(&notes, &p, dura);
            }
            for l in 0..ARP_L_BAIXO as usize {
                if p.linhas & (1 << l) == 0 {
                    continue;
                }
                // linha acima do acorde: sobe a oitava, repete no mesmo lugar, cala ou fica na última
                let (mut k, mut oit) = (l % len, 12 * (l / len) as i32);
                match self.arp_mais.sobra {
                    1 => oit = 0,
                    2 if l >= len => continue,
                    3 => (k, oit) = (l.min(len - 1), 0),
                    _ => {}
                }
                let varia = self.arp_mais.varia > 0.0 && self.arp_sorte() < self.arp_mais.varia;
                let ((n, v), oit) = match self.arp {
                    Arp::Down if !varia => (notes[len - 1 - k], -oit),
                    x if varia || x == Arp::Random => (notes[((self.arp_sorte() * len as f32) as usize).min(len - 1)], oit),
                    _ => (notes[k], oit),
                };
                self.arp_pede(i32::from(n) + oit + sobe, v, dura);
            }
            if p.linhas & (1 << ARP_L_ACORDE) != 0 {
                for &(n, v) in &notes {
                    self.arp_pede(i32::from(n) + sobe, v, dura);
                }
            }
            if p.linhas & (1 << ARP_L_BAIXO) != 0 && (p.baixo == 0 || self.arp_rep == 0) {
                let (n, v) = notes[0];
                let d = if p.baixo == 0 { dura } else { f32::from(p.baixo) };
                self.arp_pede(i32::from(n) - 12 + sobe, v, d);
            }
        }
        self.arp_notes = notes;
        self.arp_espalha(espera);
    }

    /// SOBE A CADA VOLTA: semitons a mais nesta volta do desenho.
    pub(super) fn arp_desloca(&self) -> i32 {
        self.arp_mais.sobe * (self.arp_volta % self.arp_mais.sobe_n) as i32
    }

    /// Uma nota do passo: volume, HUMANO e escala. Toca já ou, com o ESPALHAR, entra na fila.
    pub(super) fn arp_pede(&mut self, nota: i32, forca: f32, dura: f32) {
        let m = self.arp_mais;
        let p = self.arp_passo;
        let mut vel = (1.0 + (forca - 1.0) * m.forca) * p.volume;
        if m.rep_vol != 0.0 {
            vel *= self.arp_some(f32::from(self.arp_rep));
        }
        if m.humano > 0.0 {
            vel *= 1.0 - 0.35 * m.humano * self.arp_sorte();
        }
        let nota = afina(nota, m.escala, m.tom);
        // fora do teclado MIDI ou com volume 0: não toca
        if !(0..=127).contains(&nota) || vel <= 0.0 {
            return;
        }
        let e = ArpEspera { falta: 0.0, nota: nota as u8, vel, dura, desliza: p.desliza, brilho: p.brilho * m.brilho, toque: self.arp_toque };
        if m.espalha == 0.0 {
            self.arp_acende(e);
        } else if self.arp_espera.len() < self.arp_espera.capacity() {
            self.arp_espera.push(e);
        }
    }

    /// ESPALHAR: as notas deste toque (da fila `de` em diante) entram uma depois da outra.
    pub(super) fn arp_espalha(&mut self, de: usize) {
        let x = self.arp_mais.espalha;
        if x == 0.0 || self.arp_espera.len() <= de {
            return;
        }
        let fila = &mut self.arp_espera[de..];
        fila.sort_unstable_by_key(|e| if x > 0.0 { i32::from(e.nota) } else { -i32::from(e.nota) });
        // no máximo cabem no espaço da repetição
        let vao = (x.abs() * 0.25).min(0.9 / (f32::from(self.arp_passo.repete) * fila.len() as f32));
        for (i, e) in fila.iter_mut().enumerate() {
            e.falta = vao * i as f32;
        }
        self.arp_espalha_anda(0.0);
    }

    pub(super) fn arp_acende(&mut self, e: ArpEspera) {
        if let Some(i) = self.arp_sons.iter().position(|s| s.nota == e.nota) {
            if self.arp_sons[i].toque == e.toque {
                self.arp_sons[i].falta = self.arp_sons[i].falta.max(e.dura);
                return;
            }
            self.arp_sons.remove(i);
            self.arp_off(e.nota);
        } else if self.arp_sons.len() >= ARP_SONS_MAX {
            let s = self.arp_sons.remove(0);
            self.arp_off(s.nota);
        }
        let de = self.arp_antes.replace(e.nota).filter(|&n| e.desliza && n != e.nota);
        self.arp_on(e.nota, e.vel);
        self.arp_sons.push(ArpSom { nota: e.nota, falta: e.dura, toque: e.toque });
        let t = self.arp_mais.desliza_s;
        if self.arp_fm {
            if let Some(n) = de {
                self.arp_manda(ArpEv::Desliza(f32::from(n) - f32::from(e.nota), t));
            }
            return;
        }
        if de.is_none() && e.brilho == 0.0 && !self.mono {
            return;
        }
        let f = de.map(|n| self.note_freq(n));
        let k = 1.0 - (-1.0 / (t * self.sr * 0.3)).exp();
        // a voz que acabou de entrar
        if let Some(v) = self.voices.iter_mut().filter(|v| v.active && v.gate && v.note == e.nota).max_by_key(|v| v.age) {
            v.arp_cut = e.brilho;
            if let Some(f) = f {
                (v.freq, v.freq2, v.arp_gl) = (f, f, k);
            }
        }
    }

    /// Liga/desliga o KB HOLD; ao desligar sem teclas seguras, o arpejo para.
    pub fn set_arp_hold(&mut self, on: bool) {
        self.arp_hold = on;
        if !on && self.teclas == 0 {
            self.held.clear();
            self.arp_stop();
        }
    }

    pub(super) fn arp_tick(&mut self) {
        if self.arp_mexe() {
            self.arp_lr_anda();
        }
        if self.arp == Arp::Off || self.held.is_empty() && self.arp_mais.gatilho != 2 {
            return;
        }
        // colcheias no andamento
        let rate = match self.arp_sync as usize {
            0 => self.arp_bpm,
            k => self.tempo.clamp(30.0, 300.0) * ARP_SYNC_STEPS[k.min(ARP_SYNC_MAX)] * 0.5,
        };
        let anda = rate.max(1.0) / 60.0 * 2.0 / self.sr;
        if self.arp_mais.gatilho == 2 {
            self.arp_relogio += f64::from(anda);
            if self.held.is_empty() {
                return;
            }
        }
        self.arp_desde = self.arp_desde.saturating_add(1);
        self.arp_t += anda;
        if self.arp_desenhado() {
            self.arp_desenha(anda);
            return;
        }
        let gate_off = self.arp_t >= 0.5;
        if gate_off && matches!(self.arp, Arp::Gate | Arp::Poly) && self.arp_chord_on && self.arp == Arp::Gate {
            self.arp_stop();
        }
        if self.arp_t < 1.0 {
            return;
        }
        self.arp_t -= 1.0;
        // passo do PATTERN: pausa, nota, acento ou oitava acima
        let pat = (self.arp_pattern as usize).min(ARP_PATTERNS.len() - 1);
        let step = if pat == 0 { 1 } else { ARP_PATTERNS[pat][(self.arp_step % u32::from(self.arp_plen.clamp(1, ARP_PASSOS as u8))) as usize % 16] };
        self.arp_step = self.arp_step.wrapping_add(1);
        if step == 0 {
            self.arp_stop();
            return;
        }
        let vk = if pat == 0 || step == 2 { 1.0 } else { 0.75 };
        let up: i32 = if step == 3 { 12 } else { 0 };
        // listas reaproveitadas (sem alocar na thread de áudio)
        let mut notes = std::mem::take(&mut self.arp_notes);
        notes.clear();
        notes.extend_from_slice(&self.held);
        match self.arp {
            Arp::Poly | Arp::Gate => {
                self.arp_stop();
                for &(n, v) in &notes {
                    self.arp_on((i32::from(n) + up).min(127) as u8, v * vk);
                }
                self.arp_notes = notes;
                self.arp_chord_on = true;
                return;
            }
            _ => {}
        }
        // as notas seguras não se repetem: a ordenação instável dá o mesmo resultado e não aloca
        notes.sort_unstable_by_key(|x| x.0);
        let mut seq = std::mem::take(&mut self.arp_seq);
        seq.clear();
        for o in 0..self.arp_range.round().clamp(1.0, ARP_MAX_RANGE as f32) as i32 {
            for (n, v) in &notes {
                let nn = i32::from(*n) + 12 * o;
                if nn <= 127 {
                    seq.push((nn as u8, *v));
                }
            }
        }
        self.arp_notes = notes;
        if seq.is_empty() {
            self.arp_seq = seq;
            return;
        }
        let len = seq.len() as i32;
        let i = match self.arp {
            Arp::Up => (self.arp_i + 1).rem_euclid(len),
            Arp::Down => {
                if self.arp_i < 0 {
                    len - 1
                } else {
                    (self.arp_i - 1).rem_euclid(len)
                }
            }
            Arp::UpDown => {
                if len == 1 {
                    0
                } else {
                    let mut j = self.arp_i + self.arp_dir;
                    if j >= len {
                        self.arp_dir = -1;
                        j = len - 2;
                    } else if j < 0 {
                        self.arp_dir = 1;
                        j = 1.min(len - 1);
                    }
                    j
                }
            }
            _ => (self.rand() * len as f32) as i32 % len,
        };
        self.arp_i = i;
        if let Some(prev) = self.arp_note.take() {
            self.arp_off(prev);
        }
        let (n, v) = seq[i as usize];
        self.arp_seq = seq;
        let n = (i32::from(n) + up).min(127) as u8;
        self.arp_on(n, v * vk);
        self.arp_note = Some(n);
    }
}
