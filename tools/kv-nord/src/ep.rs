//! Pianos elétricos modelados (modelagem física, sem amostras).
//!
//! Rhodes: o martelo (feltro/neoprene) bate na haste ("tine"); a haste vibra nos seus modos
//! (fundamental + o "sino" inarmônico ~6-7x, que some depressa) acoplada à barra de tom
//! ("tonebar"), que sustenta a fundamental e dá o leve batimento. O captador magnético vê a
//! posição da haste por uma curva não linear (é ela que dá o "rosnado" tocando forte) e gera
//! tensão proporcional à velocidade. Abafador de feltro ao soltar a tecla, ruídos mecânicos,
//! pré-amplificador do Suitcase.
//!
//! Uma voz por tecla: tocar de novo a mesma tecla bate na haste que ainda vibra (como no real).

use crate::fastmath::Tanh32;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EpModel {
    /// Rhodes Mark I Stage (passivo)
    RhodesMk1,
    /// Rhodes Mark II / Suitcase (martelo mais duro, pré-amplificador)
    RhodesSuitcase,
    /// Wurlitzer 200A: palheta de aço e captador eletrostático
    Wurlitzer,
}

const NMODES: usize = 4;
/// Wurlitzer 200/200A: a primeira tecla sem abafador (Sol# 6); dela para cima soam livres.
pub const WURLI_LIVRE_DE: u8 = 92;

/// Variante (ano/modelo) de uma família: diferenças reais entre os modelos, aplicadas por cima do
/// modelo físico. Os valores neutros (`EP_NEUTRA`) dão exatamente o som de antes, bit a bit.
#[derive(Clone, Copy, Debug)]
pub struct EpVar {
    pub nome: &'static str,
    /// somados à dureza do martelo e ao rosnado (0..1)
    pub dureza: f32,
    pub rosnado: f32,
    /// multiplicam: nível do sino, tempo do sino, sustentação (e só nos agudos), batimento da
    /// barra de tom, força na haste, contato do martelo, ruído mecânico, corte do captador
    pub sino: f32,
    pub sino_t60: f32,
    pub sustenta: f32,
    pub sustenta_agudo: f32,
    pub batimento: f32,
    pub forca: f32,
    pub contato: f32,
    pub ruido: f32,
    pub captador: f32,
    /// somados: razão do sino (inarmônico) e a parte "em sino" do fluxo do captador
    pub sino_razao: f32,
    pub fluxo_sino: f32,
    /// multiplica a variação entre teclas (afinação e voicing mais certos nos modernos)
    pub variacao: f32,
    /// pré do Wurlitzer: ganho da saturação, harmônicos pares (válvula) e o corte de graves
    pub pre_ganho: f32,
    pub pre_par: f32,
    pub pre_hp: f32,
    /// alto-falante/gabinete: passa-altas e passa-baixas (Hz, 0 = sem) e nível
    pub falante_hp: f32,
    pub falante_lp: f32,
    pub nivel: f32,
    /// faixa do teclado (o Piano Bass só tem os graves)
    pub tecla_min: u8,
    pub tecla_max: u8,
}

pub const EP_NEUTRA: EpVar = EpVar {
    nome: "PADRAO",
    dureza: 0.0,
    rosnado: 0.0,
    sino: 1.0,
    sino_t60: 1.0,
    sustenta: 1.0,
    sustenta_agudo: 1.0,
    batimento: 1.0,
    forca: 1.0,
    contato: 1.0,
    ruido: 1.0,
    captador: 1.0,
    sino_razao: 0.0,
    fluxo_sino: 0.0,
    variacao: 1.0,
    pre_ganho: 1.0,
    pre_par: 0.0,
    pre_hp: 0.995,
    falante_hp: 0.0,
    falante_lp: 0.0,
    nivel: 1.0,
    tecla_min: 0,
    tecla_max: 127,
};

const fn ep(nome: &'static str) -> EpVar {
    EpVar { nome, ..EP_NEUTRA }
}

/// RhodesVariant (vale no Rhodes Mk1 e no Suitcase). Fontes em docs/pianos-variantes.md:
/// feltro até 1970 (ataque escuro), neoprene a partir de 1971 (graves fundos, agudos claros, o
/// "latido" do Mk I), martelo afunilado em 1976, Mk II mais sino e menos latido (sem as presilhas
/// dos agudos: menos sustentação no topo), Mk V mais claro, Mk 7/8 com afinação e voicing certos.
pub const RHODES_VARIANTES: [EpVar; 9] = [
    EP_NEUTRA,
    EpVar { dureza: -0.3, rosnado: -0.15, sino: 0.55, sino_t60: 0.8, contato: 1.5, sustenta: 0.9, captador: 0.85, ..ep("SPARKLETOP 69-70") },
    EpVar { dureza: 0.05, rosnado: 0.15, sino: 1.05, fluxo_sino: 0.05, forca: 1.08, ..ep("MK I 71-75") },
    EpVar { dureza: 0.12, rosnado: 0.1, sino: 1.15, contato: 0.85, ..ep("MK I 76-79") },
    EpVar { dureza: 0.1, rosnado: -0.12, sino: 1.3, sino_t60: 1.15, sustenta_agudo: 0.75, fluxo_sino: -0.04, ..ep("MK II 79-83") },
    EpVar { dureza: 0.15, rosnado: 0.0, sino: 1.25, captador: 1.15, ruido: 0.8, variacao: 0.8, ..ep("MK V 84") },
    EpVar { dureza: 0.08, rosnado: 0.05, sino: 1.15, captador: 1.2, ruido: 0.6, variacao: 0.5, batimento: 0.8, ..ep("MK 7") },
    EpVar { dureza: 0.1, rosnado: 0.1, sino: 1.2, captador: 1.25, ruido: 0.5, variacao: 0.4, forca: 1.1, batimento: 0.8, ..ep("MK 8") },
    EpVar { dureza: 0.1, rosnado: 0.25, sino: 0.7, sustenta: 1.2, forca: 1.15, tecla_min: 28, tecla_max: 59, ..ep("PIANO BASS") },
];

/// WurliVariant. Mesma palheta e captador eletrostático em todos; mudam o pré (válvula até o
/// 112/145, transistor do 120/140 em diante), o alto-falante e a palheta. O 200 é mais escuro e
/// "sujo" (alto-falantes alnico, pré ruidoso); o 200A (o padrão) mais claro; os de escola têm
/// alto-falante pequeno.
pub const WURLI_VARIANTES: [EpVar; 9] = [
    EP_NEUTRA,
    EpVar { dureza: -0.1, rosnado: 0.05, captador: 0.8, sustenta: 1.2, pre_ganho: 1.6, pre_par: 0.4, pre_hp: 0.997, falante_lp: 3200.0, ..ep("112 / 112A") },
    EpVar { dureza: -0.05, rosnado: -0.1, captador: 0.85, sustenta: 1.1, pre_ganho: 1.1, pre_hp: 0.996, falante_lp: 4000.0, ..ep("120") },
    EpVar { rosnado: 0.2, captador: 0.9, pre_ganho: 1.4, sino: 1.05, falante_lp: 5000.0, ..ep("140 / 140A") },
    EpVar { dureza: 0.1, rosnado: 0.25, captador: 0.95, pre_ganho: 1.5, sino: 1.1, falante_lp: 5500.0, ..ep("140B") },
    EpVar { rosnado: 0.15, captador: 0.82, pre_ganho: 1.6, falante_lp: 3000.0, ruido: 1.3, ..ep("200") },
    EpVar { dureza: 0.15, captador: 1.3, sino: 1.25, ..ep("200A TARDIO") },
    EpVar { captador: 1.05, falante_lp: 5000.0, falante_hp: 90.0, ..ep("270") },
    EpVar { rosnado: -0.1, captador: 0.95, falante_hp: 300.0, falante_lp: 3000.0, nivel: 1.3, ..ep("206 / 214 ESCOLA") },
];

#[derive(Clone, Copy, Default)]
struct Res {
    a1: f32,
    a2: f32,
    b: f32,
    y1: f32,
    y2: f32,
}

impl Res {
    fn tune(&mut self, f: f32, t60: f32, sr: f32) {
        let w = TAU * f.min(sr * 0.45) / sr;
        let r = (-6.907_755 / (t60.max(0.002) * sr)).exp();
        self.a1 = 2.0 * r * w.cos();
        self.a2 = -r * r;
        // resposta ao impulso com amplitude 1; um modo acima de 0,45 da taxa fica mudo (antes
        // tocava em 0,45, um apito que a nota não tem)
        self.b = if f > sr * 0.45 { 0.0 } else { w.sin() };
    }
    #[inline]
    fn run(&mut self, x: f32) -> f32 {
        let y = self.a1 * self.y1 + self.a2 * self.y2 + self.b * x;
        self.y2 = self.y1;
        self.y1 = if y.abs() < 1e-20 { 0.0 } else { y };
        y
    }
}

#[derive(Clone, Copy, Default)]
struct Voice {
    active: bool,
    held: bool,
    sustained: bool,
    damped: bool,
    f0: f32,
    modes: [Res; NMODES],
    gain: [f32; NMODES],
    t60: [f32; NMODES],
    freq: [f32; NMODES],
    /// pulso do martelo em andamento: posição e duração (amostras), amplitude
    pulse_pos: f32,
    pulse_len: f32,
    pulse_amp: f32,
    /// curva do captador
    off: f32,
    h: f32,
    drive: f32,
    out_gain: f32,
    prev_flux: f32,
    bell_mix: f32,
    env: f32,
    /// amostras seguidas em silêncio (a voz desliga depois de QUIET_AMOSTRAS)
    quiet: u32,
    /// ruído do martelo e do feltro: cada voz tem o seu, para o som não depender do tamanho do
    /// bloco (com um ruído só para todas, a ordem das amostras mudava com o bloco; correção 6.5)
    rng: u32,
    /// palheta do Wurlitzer (captador eletrostático, sem derivada)
    wurli: bool,
    noise: f32,
    noise_mul: f32,
}

/// Amostras seguidas com a haste parada (abaixo de 2e-5) para a voz desligar: 5 pedaços de 256,
/// como antes, mas contadas amostra a amostra para não depender do bloco.
const QUIET_AMOSTRAS: u32 = 5 * 256;

/// Ruído branco de -1 a 1 (xorshift de 32 bits).
fn noise(rng: &mut u32) -> f32 {
    *rng ^= *rng << 13;
    *rng ^= *rng >> 17;
    *rng ^= *rng << 5;
    (*rng as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// Variações fixas de cada tecla (o instrumento real não é perfeito): número pseudoaleatório.
/// `qual` separa os sorteios da mesma tecla.
fn key_rand(key: u8, qual: u32) -> f32 {
    let mut x = u32::from(key).wrapping_mul(2_654_435_761) ^ qual.wrapping_mul(0x9E37_79B9);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x as f32 / u32::MAX as f32) * 2.0 - 1.0
}

pub struct KvEp {
    sr: f32,
    pub model: EpModel,
    voices: Vec<Voice>,
    pedal: bool,
    rng: u32,
    /// filtro do captador/cabo (2 polos) e pré-amp
    pk_a: [f32; 2],
    pk_b: f32,
    pk_x: [f32; 2],
    pre_lo: [f32; 2],
    pre_lo_s: [f32; 2],
    dc: [f32; 2],
    pre_hi_s: [f32; 2],
    /// 0..1: quanto a haste está alinhada para "rosnar" (0 = limpo, 1 = muito sujo)
    pub bark: f32,
    /// 0..1: dureza do martelo (brilho do ataque)
    pub hardness: f32,
    /// EDITAR (0,5 = original): distância do captador, nível do sino, sustentação,
    /// batimento da barra de tom, tempo do abafador, ruídos mecânicos, variação entre teclas
    pub pickup: f32,
    pub bell: f32,
    pub sustain: f32,
    pub beat: f32,
    pub damper: f32,
    pub noise_level: f32,
    pub variation: f32,
    eq: [[f32; 5]; 2],
    eq_z: [[f32; 2]; 2],
    eq_on: bool,
    /// variante (ano/modelo) da família tocando
    pub var: EpVar,
    /// alto-falante da variante: passa-altas e passa-baixas de 1 polo (coeficientes e estados)
    fal_hp_a: f32,
    fal_lp_a: f32,
    fal_hp: [f32; 2],
    fal_lp: f32,
}

impl KvEp {
    pub fn new(sample_rate: f32) -> Self {
        let mut e = Self {
            sr: sample_rate,
            model: EpModel::RhodesMk1,
            voices: vec![Voice::default(); 128],
            pedal: false,
            rng: 0x1234_5678,
            pk_a: [0.0; 2],
            pk_b: 0.0,
            pk_x: [0.0; 2],
            pre_lo: [0.0; 2],
            pre_lo_s: [0.0; 2],
            dc: [0.0; 2],
            pre_hi_s: [0.0; 2],
            bark: 0.5,
            hardness: 0.5,
            pickup: 0.5,
            bell: 0.5,
            sustain: 0.5,
            beat: 0.5,
            damper: 0.5,
            noise_level: 0.5,
            variation: 0.5,
            eq: [[1.0, 0.0, 0.0, 0.0, 0.0]; 2],
            eq_z: [[0.0; 2]; 2],
            eq_on: false,
            var: EP_NEUTRA,
            fal_hp_a: 0.0,
            fal_lp_a: 0.0,
            fal_hp: [0.0; 2],
            fal_lp: 0.0,
        };
        e.set_model(EpModel::RhodesMk1);
        e
    }

    pub fn set_model(&mut self, m: EpModel) {
        self.model = m;
        // bobina + cabo: passa-baixas ressonante leve (presença do captador)
        let (fc, q) = match m {
            EpModel::RhodesMk1 => (5200.0, 1.1),
            EpModel::RhodesSuitcase => (6800.0, 0.9),
            EpModel::Wurlitzer => (6000.0, 0.8),
        };
        let w = TAU * (fc * self.var.captador) / self.sr;
        let al = w.sin() / (2.0 * q);
        let c = w.cos();
        let a0 = 1.0 + al;
        self.pk_a = [-2.0 * c / a0, (1.0 - al) / a0];
        self.pk_b = (1.0 - c) / 2.0 / a0;
    }

    /// Troca a variante (ano/modelo). Vale para as notas novas; o captador e o alto-falante na hora.
    pub fn set_variant(&mut self, v: EpVar) {
        self.var = v;
        self.set_model(self.model);
        let coef = |f: f32| if f > 0.0 { (-TAU * f / self.sr).exp() } else { 0.0 };
        self.fal_hp_a = coef(v.falante_hp);
        self.fal_lp_a = coef(v.falante_lp);
    }

    /// Graves (200 Hz) e agudos (3 kHz) em dB.
    pub fn set_eq(&mut self, bass: f32, treble: f32) {
        let sr = self.sr as f64;
        let shelf = |f: f64, db: f64, high: bool| -> [f32; 5] {
            let a = 10f64.powf(db / 40.0);
            let w = 2.0 * std::f64::consts::PI * f / sr;
            let c = w.cos();
            let sa = 2.0 * a.sqrt() * w.sin() / 2.0 * std::f64::consts::SQRT_2;
            let (b0, b1, b2, a0, a1, a2) = if high {
                (a * ((a + 1.0) + (a - 1.0) * c + sa), -2.0 * a * ((a - 1.0) + (a + 1.0) * c), a * ((a + 1.0) + (a - 1.0) * c - sa),
                 (a + 1.0) - (a - 1.0) * c + sa, 2.0 * ((a - 1.0) - (a + 1.0) * c), (a + 1.0) - (a - 1.0) * c - sa)
            } else {
                (a * ((a + 1.0) - (a - 1.0) * c + sa), 2.0 * a * ((a - 1.0) - (a + 1.0) * c), a * ((a + 1.0) - (a - 1.0) * c - sa),
                 (a + 1.0) + (a - 1.0) * c + sa, -2.0 * ((a - 1.0) + (a + 1.0) * c), (a + 1.0) + (a - 1.0) * c - sa)
            };
            [(b0 / a0) as f32, (b1 / a0) as f32, (b2 / a0) as f32, (a1 / a0) as f32, (a2 / a0) as f32]
        };
        self.eq = [shelf(200.0, f64::from(bass), false), shelf(3000.0, f64::from(treble), true)];
        self.eq_on = bass.abs() > 0.05 || treble.abs() > 0.05;
    }

    /// Semente do ruído de uma nota nova: anda uma vez por nota, na ordem das notas.
    fn seed(&mut self) -> u32 {
        noise(&mut self.rng);
        self.rng
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    pub fn note_on(&mut self, key: u8, velocity: u8) {
        if velocity == 0 {
            return self.note_off(key);
        }
        let sr = self.sr;
        let vr = self.var;
        if key < vr.tecla_min || key > vr.tecla_max {
            return;
        }
        let k = key.clamp(21, 108);
        let kf = f32::from(k);
        let var = 2.0 * self.variation * vr.variacao;
        let f0 = 440.0 * 2f32.powf((kf - 69.0) / 12.0) * (1.0 + 0.0009 * var * key_rand(k, 1));
        let t = (kf - 21.0) / 87.0; // 0 grave .. 1 agudo
        let v = f32::from(velocity.clamp(1, 127)) / 127.0;
        let suitcase = self.model == EpModel::RhodesSuitcase;
        // modos: [haste fundamental, barra de tom, "sino" da haste, 3º modo]
        let bell_ratio = 6.3 + 0.9 * t + 0.25 * var * key_rand(k, 2) + vr.sino_razao;
        let beat = 2.0 * self.beat;
        let freqs = [f0, f0 * (1.0 + 0.0011 * beat * (0.6 + 0.4 * var * key_rand(k, 3))), f0 * bell_ratio, f0 * 17.4];
        let wurli = self.model == EpModel::Wurlitzer;
        let sus = 2.5f32.powf((self.sustain - 0.5) * 2.0);
        // haste do Rhodes sustenta muito (medido nas gravações: o grave quase não cai em 2–3 s);
        // o brilho é que morre depressa, porque vem da saturação do captador
        let sus = sus * vr.sustenta * (1.0 + (vr.sustenta_agudo - 1.0) * t);
        let fund_t60 = 30.0 * (6.0f32 / 30.0).powf(t.powf(1.5)) * sus;
        let mut t60 = [fund_t60, fund_t60 * 1.25, (0.55 - 0.4 * t).max(0.08) * vr.sino_t60, 0.06];
        let hard = ((self.hardness + vr.dureza).clamp(0.0, 1.0) + if suitcase { 0.2 } else { 0.0 }).min(1.0);
        let bark = (self.bark + vr.rosnado).clamp(0.0, 1.0);
        let mut gain = [
            1.0,
            0.55 * (0.4 + 1.2 * self.beat) * vr.batimento,
            (0.22 + 0.25 * hard) * (1.0 - 0.45 * t) * 2.0 * self.bell * vr.sino,
            0.05 + 0.08 * hard,
        ];
        let mut freqs = freqs;
        if wurli {
            // palheta (viga engastada): 2º modo ~6,3x com a solda de afinação, 3º ~17,5x;
            // decai mais depressa que o Rhodes e não tem barra de tom
            let r2 = 6.27 + 0.5 * t + 0.2 * var * key_rand(k, 5) + vr.sino_razao;
            freqs = [f0, f0 * (1.0 + 0.0004 * beat), f0 * r2, f0 * 17.55];
            let ft = 5.5 * (0.7f32 / 5.5).powf(t.powf(0.9)) * sus;
            t60 = [ft, ft * 0.7, (0.3 - 0.2 * t).max(0.06) * vr.sino_t60, 0.04];
            gain = [1.0, 0.12 * self.beat * 2.0 * vr.batimento, (0.12 + 0.2 * hard) * 2.0 * self.bell * vr.sino, 0.03 + 0.05 * hard];
        }
        let seed = self.seed();
        let vc = &mut self.voices[key as usize];
        let was_active = vc.active;
        if !was_active {
            *vc = Voice::default();
        }
        vc.active = true;
        vc.held = true;
        vc.sustained = false;
        vc.damped = false;
        vc.f0 = f0;
        vc.gain = gain;
        vc.t60 = t60;
        vc.freq = freqs;
        for i in 0..NMODES {
            vc.modes[i].tune(freqs[i], t60[i], sr);
        }
        // martelo: contato mais curto tocando forte e nos agudos (mais brilho)
        let contact_ms = (2.2 - 1.3 * v - 0.6 * hard) * (0.55 + 0.45 * (1.0 - t)) * vr.contato;
        vc.pulse_len = (contact_ms.max(0.25) * sr / 1000.0).max(2.0);
        vc.pulse_pos = 0.0;
        // amplitude da haste: fraco quase senoidal, forte entra na curva do captador
        // (ajustado contra gravações de Rhodes Mk1 e Suitcase: harmônicos por tecla e força)
        let (ds, kt) = if suitcase { (1.0, 0.7) } else { (0.6, 1.0) };
        let disp = (0.03 + ds * v.powf(1.5)) * (1.0 - kt * t) * vr.forca;
        vc.pulse_amp = disp;
        // captador: deslocamento da haste (voicing) e distância; os médios "rosnam" mais
        let mid = 1.0 - ((t - 0.42) * 2.0).powi(2).min(1.0);
        vc.off = 0.12 * bark * (0.6 + 0.4 * mid) + 0.03 * var * key_rand(k, 4);
        vc.h = 0.3 - 0.12 * bark * mid;
        // o fluxo também tem uma parte "em sino" (máximo com a haste no centro do polo):
        // é ela que dá o 2º harmônico forte e o rosnado do Rhodes
        vc.bell_mix = (if suitcase { 0.35 } else { 0.2 }) + vr.fluxo_sino;
        // captador mais perto: mais sinal e mais saturação
        vc.drive = 0.6 + 0.8 * self.pickup;
        vc.wurli = wurli;
        if wurli {
            // capacitor variável: saída ~ x/(1 - k·x), assimétrica; forte = "rosnado" do Wurli
            vc.h = 0.3 + 0.5 * bark * (0.7 + 0.3 * mid);
            vc.off = 0.0;
        }
        if !was_active {
            // fluxo com a haste parada: sem degrau no começo
            let u = vc.off;
            vc.prev_flux = (u * (1.0 - vc.bell_mix) + vc.h * vc.bell_mix) / (u * u + vc.h * vc.h).sqrt();
        }
        // a tensão é proporcional à velocidade (cresce com a frequência): compensa para a
        // fundamental ter volume parecido no teclado, deixando o grave um pouco mais cheio
        let w0 = TAU * f0 / sr;
        vc.out_gain = if wurli {
            0.22 * (220.0 / f0).powf(0.15) / vc.drive.powf(0.6)
        } else {
            // nível casado com a versão anterior tocando forte; v^0,57 devolve a dinâmica
            // e, no Mk1, os agudos sobem um pouco (a haste curta mexe menos)
            let (g, tilt_db) = if suitcase { (0.48, 0.0) } else { (0.62, 5.6) };
            let tilt = 10f32.powf(tilt_db * ((t - 0.45) / 0.3).clamp(0.0, 1.3) / 20.0);
            g * tilt * v.powf(0.57) * 0.022 / w0.sin() / vc.h * (220.0 / f0).powf(0.12) / vc.drive.powf(0.6)
        };
        vc.quiet = 0;
        vc.rng = seed;
        // batida do martelo (ruído mecânico curto)
        vc.noise = 0.015 * v * v * 2.0 * self.noise_level * vr.ruido;
        vc.noise_mul = (-1.0 / (0.004 * sr)).exp();
    }

    fn damp(&mut self, key: u8) {
        let sr = self.sr;
        let k = f32::from(key.clamp(21, 108));
        let t = (k - 21.0) / 87.0;
        let livre = self.model == EpModel::Wurlitzer && key >= WURLI_LIVRE_DE;
        let vc = &mut self.voices[key as usize];
        if !vc.active {
            return;
        }
        vc.held = false;
        vc.sustained = false;
        // Wurlitzer 200/200A: as cinco de cima (Sol# 6 a Dó 7) não têm feltro no abafador e soam
        // livres, como no instrumento (o braço é curto e sem feltro). O Rhodes abafa todas.
        if livre {
            return;
        }
        vc.damped = true;
        // feltro do abafador: o grave demora um pouco mais
        let td = (0.32 - 0.22 * t) * 3f32.powf((self.damper - 0.5) * 2.0);
        let nl = self.noise_level;
        for i in 0..NMODES {
            vc.modes[i].tune(vc.freq[i], td.min(vc.t60[i]), sr);
        }
        // som do feltro encostando
        vc.noise = vc.noise.max(0.004 * nl);
        vc.noise_mul = (-1.0 / (0.012 * sr)).exp();
    }

    pub fn note_off(&mut self, key: u8) {
        let v = &mut self.voices[key as usize & 127];
        if !v.active {
            return;
        }
        v.held = false;
        if self.pedal {
            v.sustained = true;
        } else {
            self.damp(key & 127);
        }
    }

    pub fn controller(&mut self, number: u8, value: u8) {
        match number {
            64 => {
                let down = value >= 64;
                if self.pedal && !down {
                    for k in 0..128u8 {
                        if self.voices[k as usize].sustained {
                            self.damp(k);
                        }
                    }
                }
                self.pedal = down;
            }
            120 | 123 => {
                for k in 0..128u8 {
                    if self.voices[k as usize].active {
                        self.damp(k);
                    }
                }
            }
            _ => {}
        }
    }

    /// Soma o piano elétrico em `left`/`right`.
    pub fn render_add(&mut self, left: &mut [f32], right: &mut [f32]) {
        let n = left.len().min(right.len());
        if !self.voices.iter().any(|v| v.active) && self.lp_quiet() {
            return;
        }
        let mut bus = [0f32; 256];
        let mut done = 0;
        while done < n {
            let m = (n - done).min(256);
            bus[..m].fill(0.0);
            for ki in 0..128 {
                if !self.voices[ki].active {
                    continue;
                }
                let v = &mut self.voices[ki];
                let mut peak = 0f32;
                for out in bus[..m].iter_mut() {
                    // força do martelo: meio cosseno (área 1)
                    let force = if v.pulse_pos < v.pulse_len {
                        let p = v.pulse_pos / v.pulse_len;
                        v.pulse_pos += 1.0;
                        v.pulse_amp * (1.0 - (TAU * p).cos()) / v.pulse_len
                    } else {
                        0.0
                    };
                    let mut x = 0.0;
                    for m in 0..NMODES {
                        x += v.modes[m].run(force * v.gain[m]);
                    }
                    // captador magnético: fluxo não linear na posição da haste
                    let mut y = if v.wurli {
                        // a palheta entra e sai entre os dentes do captador: a capacitância
                        // "achata" nas pontas (ímpares) e é assimétrica (pares)
                        let u = (x * v.drive * v.h * 8.5).ftanh();
                        (u + 0.55 * u * u) * v.out_gain / (v.h * 8.5).min(3.2)
                    } else {
                        let u = x * v.drive + v.off;
                        let r = 1.0 / (u * u + v.h * v.h).sqrt();
                        let flux = (u * (1.0 - v.bell_mix) + v.h * v.bell_mix) * r;
                        let vel = flux - v.prev_flux;
                        v.prev_flux = flux;
                        vel * v.out_gain
                    };
                    if v.noise > 1e-6 {
                        // tirado só quando usado: o ruído da voz não depende do bloco
                        y += noise(&mut v.rng) * v.noise;
                        v.noise *= v.noise_mul;
                    }
                    *out += y;
                    peak = peak.max(x.abs());
                    // desliga na amostra em que a haste ficou parada tempo bastante
                    if x.abs() < 2e-5 && v.pulse_pos >= v.pulse_len && v.noise < 1e-6 {
                        v.quiet += 1;
                        if v.quiet >= QUIET_AMOSTRAS {
                            v.active = false;
                            break;
                        }
                    } else {
                        v.quiet = 0;
                    }
                }
                v.env = peak;
            }
            // bobina/cabo e pré-amplificador
            let suitcase = self.model == EpModel::RhodesSuitcase;
            let a_lo = (-TAU * 180.0 / self.sr).exp();
            let a_hi = (-TAU * 2500.0 / self.sr).exp();
            for i in 0..m {
                let x = bus[i];
                let y = self.pk_b * x + self.pk_x[0] * 2.0 * self.pk_b + self.pk_x[1] * self.pk_b - self.pk_a[0] * self.pre_lo[0] - self.pk_a[1] * self.pre_lo[1];
                self.pk_x[1] = self.pk_x[0];
                self.pk_x[0] = x;
                self.pre_lo[1] = self.pre_lo[0];
                self.pre_lo[0] = if y.abs() < 1e-20 { 0.0 } else { y };
                let mut o = y;
                if self.model == EpModel::Wurlitzer {
                    // pré transistorizado do 200A: corta graves, satura de leve (as válvulas dos
                    // primeiros modelos somam harmônicos pares; o corte de graves tira o DC)
                    let vr = &self.var;
                    if vr.pre_par != 0.0 {
                        o += vr.pre_par * o * o * 8.0;
                    }
                    let hp = o - self.dc[0] + vr.pre_hp * self.dc[1];
                    self.dc = [o, if hp.abs() < 1e-20 { 0.0 } else { hp }];
                    let g = 1.4 * vr.pre_ganho;
                    o = (hp * g).ftanh() / g;
                }
                if suitcase {
                    // EQ do Suitcase (graves e agudos um pouco realçados) e válvula leve
                    self.pre_lo_s[0] = o + (self.pre_lo_s[0] - o) * a_lo;
                    self.pre_hi_s[0] = o + (self.pre_hi_s[0] - o) * a_hi;
                    let hi = o - self.pre_hi_s[0];
                    o = o + 0.35 * self.pre_lo_s[0] + 0.25 * hi;
                    // +2,5 dB: soa com o mesmo volume do Mk1 ao trocar de modelo (comparado de ouvido)
                    o = (o * 1.6).ftanh() / 1.6 * 1.4;
                }
                if self.fal_hp_a > 0.0 {
                    let y = o - self.fal_hp[0] + self.fal_hp_a * self.fal_hp[1];
                    self.fal_hp = [o, if y.abs() < 1e-20 { 0.0 } else { y }];
                    o = y;
                }
                if self.fal_lp_a > 0.0 {
                    self.fal_lp = o + (self.fal_lp - o) * self.fal_lp_a;
                    if self.fal_lp.abs() < 1e-20 {
                        self.fal_lp = 0.0;
                    }
                    o = self.fal_lp;
                }
                o *= self.var.nivel;
                if self.eq_on {
                    for b in 0..2 {
                        let c = self.eq[b];
                        let z = &mut self.eq_z[b];
                        let y = c[0] * o + z[0];
                        z[0] = c[1] * o - c[3] * y + z[1];
                        z[1] = c[2] * o - c[4] * y;
                        o = y;
                    }
                }
                left[done + i] += o;
                right[done + i] += o;
            }
            done += m;
        }
    }

    /// Os filtros depois das hastes estão parados? Conta todos os estados (pré do Wurlitzer, EQ
    /// do Suitcase, EQ do EDITAR): parar com um deles ainda andando congelava o estado num ponto
    /// que dependia do tamanho do bloco, e a nota seguinte começava com um resto diferente.
    fn lp_quiet(&self) -> bool {
        self.pk_x.iter().chain(&self.pre_lo).chain(&self.dc).chain(&self.pre_lo_s).chain(&self.pre_hi_s).chain(self.eq_z.iter().flatten()).chain(&self.fal_hp).chain([&self.fal_lp]).all(|v| v.abs() < 1e-9)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f32 = 48_000.0;

    fn render(e: &mut KvEp, n: usize) -> Vec<f32> {
        let (mut l, mut r) = (vec![0f32; n], vec![0f32; n]);
        for c in (0..n).step_by(256) {
            let m = (c + 256).min(n);
            e.render_add(&mut l[c..m], &mut r[c..m]);
        }
        l
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
    }

    /// energia relativa do harmônico `h` (projeção em seno/cosseno)
    fn harmonic(x: &[f32], f: f32) -> f32 {
        let (mut s, mut c) = (0f32, 0f32);
        for (i, v) in x.iter().enumerate() {
            let p = TAU * f * i as f32 / SR;
            s += v * p.sin();
            c += v * p.cos();
        }
        (s * s + c * c).sqrt() / x.len() as f32
    }

    #[test]
    #[ignore]
    fn debug_levels() {
        let mut e = KvEp::new(SR);
        e.note_on(60, 90);
        for i in 0..10 {
            if i == 4 { e.note_off(60); }
            let x = render(&mut e, 4800);
            eprintln!("{i} rms {} peak {} vozes {}", rms(&x), x.iter().fold(0f32, |a, v| a.max(v.abs())), e.active_voices());
        }
        for v in [20u8, 64, 100, 127] {
            let mut e = KvEp::new(SR);
            e.note_on(60, v);
            let x = render(&mut e, 9600);
            eprintln!("vel {v} peak {}", x.iter().fold(0f32, |a, v| a.max(v.abs())));
        }
    }

    #[test]
    fn plays_in_tune_across_the_keyboard() {
        for key in [33u8, 48, 60, 72, 84, 96] {
            let mut e = KvEp::new(SR);
            e.note_on(key, 80);
            let x = render(&mut e, 96_000);
            let f0 = 440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0);
            let seg = &x[12_000..];
            let at = harmonic(seg, f0);
            let off = harmonic(seg, f0 * 2f32.powf(0.5 / 12.0)).max(harmonic(seg, f0 * 2f32.powf(-0.5 / 12.0)));
            assert!(at > off * 5.0, "{key}: {at} {off}");
            assert!(x.iter().all(|v| v.is_finite()));
        }
    }

    #[test]
    fn soft_is_round_loud_barks() {
        // tocando forte o captador cria harmônicos (o "rosnado"); fraco é quase senoidal
        let ratio = |vel: u8| {
            let mut e = KvEp::new(SR);
            e.note_on(57, vel);
            let x = render(&mut e, 24_000);
            let seg = &x[2400..14_400];
            let f0 = 220.0;
            let h1 = harmonic(seg, f0);
            let h2 = harmonic(seg, 2.0 * f0) + harmonic(seg, 3.0 * f0);
            (h2 / h1, rms(seg))
        };
        let (soft, ls) = ratio(25);
        let (loud, ll) = ratio(120);
        assert!(loud > soft * 2.5, "{soft} {loud}");
        assert!(ll > ls * 4.0, "{ls} {ll}");
        assert!(ll < 0.5, "{ll}");
    }

    #[test]
    fn sustains_while_held_and_damps_on_release() {
        let mut e = KvEp::new(SR);
        e.note_on(60, 90);
        render(&mut e, 24_000);
        let held = rms(&render(&mut e, 4800));
        e.note_off(60);
        render(&mut e, 24_000);
        let after = rms(&render(&mut e, 4800));
        assert!(after < held * 0.02, "{held} {after}");
        // com o pedal ela continua
        let mut e = KvEp::new(SR);
        e.controller(64, 127);
        e.note_on(60, 90);
        render(&mut e, 24_000);
        e.note_off(60);
        let a = rms(&render(&mut e, 4800));
        render(&mut e, 19_200);
        let b = rms(&render(&mut e, 4800));
        assert!(b > a * 0.2, "{a} {b}");
        e.controller(64, 0);
        render(&mut e, 48_000);
        assert_eq!(e.active_voices(), 0);
    }

    #[test]
    fn variantes_mudam_o_som_e_ficam_finitas() {
        let toca = |m: EpModel, v: EpVar| {
            let mut e = KvEp::new(SR);
            e.set_model(m);
            e.set_variant(v);
            for k in [40u8, 52, 60, 67, 76] {
                e.note_on(k, 110);
            }
            render(&mut e, 24_000)
        };
        for (m, tabela) in [(EpModel::RhodesMk1, &RHODES_VARIANTES[..]), (EpModel::RhodesSuitcase, &RHODES_VARIANTES[..]), (EpModel::Wurlitzer, &WURLI_VARIANTES[..])] {
            let base = toca(m, EP_NEUTRA);
            for v in &tabela[1..] {
                let x = toca(m, *v);
                assert!(x.iter().all(|s| s.is_finite()), "{m:?} {}", v.nome);
                assert!(x.iter().fold(0f32, |a, s| a.max(s.abs())) < 3.0, "{m:?} {}", v.nome);
                let d = x.iter().zip(&base).map(|(a, b)| (a - b).abs()).fold(0f32, f32::max);
                assert!(d > 1e-3, "{m:?} {} igual ao padrão", v.nome);
            }
        }
        // o Piano Bass só tem os graves
        let mut e = KvEp::new(SR);
        e.set_variant(RHODES_VARIANTES[8]);
        e.note_on(72, 100);
        assert_eq!(e.active_voices(), 0);
        e.note_on(40, 100);
        assert_eq!(e.active_voices(), 1);
    }

    #[test]
    fn repeated_note_keeps_ringing_and_models_are_finite() {
        for m in [EpModel::RhodesMk1, EpModel::RhodesSuitcase, EpModel::Wurlitzer] {
            let mut e = KvEp::new(SR);
            e.set_model(m);
            for _ in 0..5 {
                e.note_on(64, 127);
                render(&mut e, 3000);
            }
            for k in [41u8, 48, 52, 55, 60, 64, 67, 71, 74, 79] {
                e.note_on(k, 127);
            }
            let x = render(&mut e, 24_000);
            assert!(x.iter().all(|v| v.is_finite()));
            assert!(x.iter().fold(0f32, |a, v| a.max(v.abs())) < 3.0);
        }
    }
}
#[cfg(test)]
mod probe_w {
    use super::*;
    #[test]
    #[ignore]
    fn wurli_harmonics() {
        for m in [EpModel::RhodesMk1, EpModel::Wurlitzer] {
        for vel in [40u8, 90, 127] {
            let mut e = KvEp::new(48_000.0);
            e.set_model(m);
            e.note_on(57, vel);
            let (mut l, mut r) = (vec![0f32; 24_000], vec![0f32; 24_000]);
            e.render_add(&mut l, &mut r);
            let seg = &l[4800..19_200];
            let h = |k: f32| { let (mut s, mut c) = (0f32, 0f32); for (i, v) in seg.iter().enumerate() { let p = TAU * 220.0 * k * i as f32 / 48_000.0; s += v * p.sin(); c += v * p.cos(); } (s * s + c * c).sqrt() };
            let h1 = h(1.0);
            eprintln!("{m:?} vel {vel}: h1 {:.4} h2 {:.1} h3 {:.1} h4 {:.1} h5 {:.1} h7 {:.1}", h1 / seg.len() as f32, 20.0*(h(2.0)/h1).log10(), 20.0*(h(3.0)/h1).log10(), 20.0*(h(4.0)/h1).log10(), 20.0*(h(5.0)/h1).log10(), 20.0*(h(7.0)/h1).log10());
        }}
    }
}
