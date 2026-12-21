//! Banco da RESSÍNTESE (OscMode 20): parciais medidos de gravações pelo `ressintese.py`.
//!
//! Formato de `ressintese_data.bin` (little-endian):
//! "KVRS", versão u16, sons u16, parciais u16 (32), quadros u16 (64), tempos dos quadros f32[64];
//! por som: nome (24 bytes, UTF-8 com zeros), zonas u16; por zona: nota MIDI u16,
//! razões f32[32], queda depois do último quadro (dB/s) f32[32], amplitudes u8[64][32]
//! (0,5 dB por passo abaixo de 0 dB = pico da gravação).
//!
//! Tudo é lido direto dos bytes (sem alocar): pode ser chamado na thread de áudio.

const DATA: &[u8] = include_bytes!("ressintese_data.bin");
pub const NP: usize = 32;
pub const NF: usize = 64;
const HEAD: usize = 4 + 8 + NF * 4;
const ZONE: usize = 2 + NP * 4 + NP * 4 + NF * NP;
const SOUND_HEAD: usize = 24 + 2;

fn u16_at(o: usize) -> usize {
    u16::from_le_bytes([DATA[o], DATA[o + 1]]) as usize
}
fn f32_at(o: usize) -> f32 {
    f32::from_le_bytes([DATA[o], DATA[o + 1], DATA[o + 2], DATA[o + 3]])
}

/// Quantos sons o banco tem.
pub fn sounds() -> usize {
    u16_at(6)
}

/// Tempo (s) do quadro `i`.
#[inline]
pub fn time(i: usize) -> f32 {
    f32_at(12 + i * 4)
}

/// Começo do som `s` nos bytes.
fn sound_off(s: usize) -> usize {
    let mut o = HEAD;
    for _ in 0..s.min(sounds().saturating_sub(1)) {
        o += SOUND_HEAD + u16_at(o + 24) * ZONE;
    }
    o
}

/// Nome do som `s`.
pub fn name(s: usize) -> &'static str {
    let o = sound_off(s);
    let b = &DATA[o..o + 24];
    let n = b.iter().position(|&c| c == 0).unwrap_or(24);
    std::str::from_utf8(&b[..n]).unwrap_or("?")
}

/// Uma zona (uma nota gravada) de um som.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Zone(usize);

impl Zone {
    /// Zona do som `s` (módulo a quantidade de sons) mais perto da frequência `f`.
    pub fn nearest(s: usize, f: f32) -> Zone {
        let o = sound_off(s % sounds().max(1));
        let nz = u16_at(o + 24).max(1);
        let nota = 69.0 + 12.0 * (f.max(1.0) / 440.0).log2();
        let mut best = (f32::MAX, o + SOUND_HEAD);
        for z in 0..nz {
            let zo = o + SOUND_HEAD + z * ZONE;
            let d = (u16_at(zo) as f32 - nota).abs();
            if d < best.0 {
                best = (d, zo);
            }
        }
        Zone(best.1)
    }
    pub fn note(self) -> usize {
        u16_at(self.0)
    }
    /// Razão de frequência do parcial `k` (a fundamental = 1).
    #[inline]
    pub fn ratio(self, k: usize) -> f32 {
        f32_at(self.0 + 2 + k * 4)
    }
    /// Queda do parcial `k` depois do último quadro (dB/s, <= 0).
    #[inline]
    pub fn decay(self, k: usize) -> f32 {
        f32_at(self.0 + 2 + NP * 4 + k * 4)
    }
    /// Nível do parcial `k` no quadro `i` (dB).
    #[inline]
    pub fn db(self, i: usize, k: usize) -> f32 {
        -0.5 * DATA[self.0 + 2 + NP * 8 + i * NP + k] as f32
    }
    /// Nível do parcial `k` no tempo `t` (s): reta em dB entre os quadros; depois do último,
    /// segue a queda medida.
    #[inline]
    pub fn db_at(self, t: f32, k: usize) -> f32 {
        let last = time(NF - 1);
        if t >= last {
            return self.db(NF - 1, k) + self.decay(k) * (t - last);
        }
        // quadros: 16 a cada 4 ms, depois geométricos (busca curta)
        let mut i = 0;
        while i + 2 < NF && time(i + 1) <= t {
            i += 1;
        }
        let (t0, t1) = (time(i), time(i + 1));
        let a = ((t - t0) / (t1 - t0)).clamp(0.0, 1.0);
        self.db(i, k) + (self.db(i + 1, k) - self.db(i, k)) * a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn banco_le_e_tem_os_sons_de_fabrica() {
        assert_eq!(&DATA[0..4], b"KVRS");
        assert_eq!(u16_at(4), 1, "versão");
        assert_eq!((u16_at(8), u16_at(10)), (NP, NF));
        assert_eq!(sounds(), 4);
        assert_eq!([name(0), name(1), name(2), name(3)], ["GRAND", "CP-80", "WURLI", "PIANET"]);
        // fim do último som = fim dos bytes
        let o = sound_off(3);
        assert_eq!(o + SOUND_HEAD + u16_at(o + 24) * ZONE, DATA.len());
        for i in 1..NF {
            assert!(time(i) > time(i - 1));
        }
        // zona mais perto: dó central do piano é a 60
        assert_eq!(Zone::nearest(0, 261.6).note(), 60);
        let z = Zone::nearest(0, 261.6);
        assert!((z.ratio(0) - 1.0).abs() < 1e-6);
        // piano: parciais um pouco acima do harmônico (inarmonicidade das cordas)
        assert!(z.ratio(9) > 10.0 && z.ratio(9) < 10.5, "{}", z.ratio(9));
        // o som cai com o tempo
        assert!(z.db_at(3.0, 0) < z.db_at(0.1, 0) - 6.0);
    }
}
