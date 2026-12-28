//! O que cada parâmetro do motor é para a interface (plano mestre, Fase 0). Só informação:
//! nada aqui muda o som. A tabela de parâmetros continua sendo a do `engine.rs`.
//!
//! **Tier** (exposição): onde o parâmetro aparece quando houver os dois modos do mesmo motor,
//! STAGE (palco) e BOUTIQUE (edição fina). A diferença entre os modos é só o que se mostra.
//! - `stage_macro`: knob do STAGE e destino do MORPH (no máximo 8 por camada do synth). Hoje são os
//!   6 destinos do MORPH em cada camada: OSC CTRL, corte, ressonância, envelope do filtro, LFO e
//!   volume da camada.
//! - `stage_visible`: aparece no painel de palco (botões, faders, visores, efeitos da seção,
//!   ajustes do SETTINGS).
//! - `advanced_only`: só no BOUTIQUE / EDITAR (ajustes finos, AMP, IRs, cadeias por camada).
//! - `hidden`: vagas reservadas, existem só para os presets antigos abrirem igual.
//!
//! Primeira marcação, feita pelas regras abaixo (nome e faixa de índice). Para mudar o tier de
//! um parâmetro, mude a regra ou ponha o nome em `OVERRIDES`.
//!
//! **Presets**: os presets guardam os valores na ordem da tabela. Por isso a tabela só cresce no
//! fim e nenhum parâmetro muda de lugar ou de nome. O teste `nomes_antigos_no_mesmo_lugar`
//! confere isso contra a tabela congelada de cada versão (`compat/nomes-x.y.z.txt`), e o
//! `faixas_e_padroes_antigos_valem` confere também faixa e padrão (`compat/tabela-x.y.z.txt`).
//! Política completa: `docs/compatibilidade-presets.md`.

use crate::engine::{param_info, NUM_PARAMS, P_EDIT_BASE, P_FX_BASE};
use std::sync::OnceLock;

/// Versão do arranjo da tabela de parâmetros (sobe quando a tabela cresce; a ordem antiga nunca muda).
pub const PARAM_SCHEMA: u32 = 1;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    StageMacro,
    StageVisible,
    AdvancedOnly,
    Hidden,
}

impl Tier {
    pub fn name(self) -> &'static str {
        match self {
            Tier::StageMacro => "stage_macro",
            Tier::StageVisible => "stage_visible",
            Tier::AdvancedOnly => "advanced_only",
            Tier::Hidden => "hidden",
        }
    }
}

/// Camadas do synth e do órgão com prefixo no nome (a camada A não tem prefixo).
const LAYER_PREFIX: [&str; 4] = ["SynB", "SynC", "SynD", "OrgB"];
/// Destinos do MORPH em cada camada do synth: os macros do STAGE.
const MACRO_BASE: [&str; 5] = ["OscCtrl", "Cutoff", "Resonance", "FilterEnv", "LfoAmount"];
/// Ajustes do painel de palco e do SETTINGS que ficam fora da faixa principal da tabela.
const STAGE_EXTRA: [&str; 18] = [
    "TempoBpm",
    "Panic",
    "SynthPolyphony",
    "EffectsOn",
    "ArpHold",
    "ArpPattern",
    "ArpPatternLength",
    "ArpSyncMode",
    "VibDelay",
    "VocOn",
    "VocMicInput",
    "VocMicGain",
    "OutputBoost",
    "Realism",
    "MidiMulti",
    "OversampleMode",
    "SynthFilterQuality",
    "OscEnvOn",
];
/// Exceções às regras (nome exato, tier).
const OVERRIDES: [(&str, Tier); 0] = [];

fn tiers() -> &'static [Tier] {
    static T: OnceLock<Vec<Tier>> = OnceLock::new();
    T.get_or_init(|| {
        let names: Vec<String> = (0..NUM_PARAMS).map(|i| param_info(i).unwrap().0).collect();
        let main_idx = |n: &str| names.iter().position(|x| x == n);
        (0..NUM_PARAMS).map(|i| tier_of(i, &names[i], &main_idx)).collect()
    })
}

fn tier_of(i: usize, name: &str, main_idx: &dyn Fn(&str) -> Option<usize>) -> Tier {
    if let Some(&(_, t)) = OVERRIDES.iter().find(|o| o.0 == name) {
        return t;
    }
    if name.contains("Reserved") {
        return Tier::Hidden;
    }
    // nome sem o prefixo da camada (SynBCutoff -> Cutoff)
    let (base, layered) = match LAYER_PREFIX.iter().find(|p| name.starts_with(*p)) {
        Some(p) => (&name[p.len()..], true),
        None => (name, false),
    };
    let synth_layer = !name.starts_with("OrgB");
    if synth_layer && MACRO_BASE.contains(&base) {
        return Tier::StageMacro;
    }
    if name.starts_with("SynthLayer") && name.ends_with("Gain") {
        return Tier::StageMacro;
    }
    if i < P_FX_BASE || (P_FX_BASE..P_EDIT_BASE).contains(&i) {
        return Tier::StageVisible;
    }
    // camadas B/C/D: o mesmo que o ajuste da camada A no painel
    if layered && main_idx(base).is_some_and(|a| a < P_FX_BASE) {
        return Tier::StageVisible;
    }
    if base.starts_with("Morph") || STAGE_EXTRA.contains(&base) {
        return Tier::StageVisible;
    }
    if name.contains("Layer") && (name.ends_with("On") || name.ends_with("Gain")) {
        return Tier::StageVisible;
    }
    if name.ends_with("KeyLow") || name.ends_with("KeyHigh") || name.ends_with("FxLayers") {
        return Tier::StageVisible;
    }
    if name.starts_with("Midi") || name.starts_with("Accept") {
        return Tier::StageVisible;
    }
    Tier::AdvancedOnly
}

/// Tier do parâmetro `i` (None fora da tabela).
pub fn param_tier(i: usize) -> Option<Tier> {
    tiers().get(i).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idx(n: &str) -> usize {
        (0..NUM_PARAMS).find(|&i| param_info(i).unwrap().0 == n).unwrap_or_else(|| panic!("{n}"))
    }

    #[test]
    fn todo_parametro_tem_tier() {
        for i in 0..NUM_PARAMS {
            assert!(param_tier(i).is_some(), "{i}");
        }
        assert!(param_tier(NUM_PARAMS).is_none());
    }

    #[test]
    fn macros_por_camada_do_synth() {
        for (pre, gain) in [("", "SynthLayerAGain"), ("SynB", "SynthLayerBGain"), ("SynC", "SynthLayerCGain"), ("SynD", "SynthLayerDGain")] {
            let n = (0..NUM_PARAMS)
                .filter(|&i| param_tier(i) == Some(Tier::StageMacro))
                .map(|i| param_info(i).unwrap().0)
                .filter(|n| if pre.is_empty() { MACRO_BASE.contains(&n.as_str()) } else { n.starts_with(pre) } || n == gain)
                .count();
            assert!((6..=8).contains(&n), "camada {pre:?}: {n} macros");
        }
        // e nenhum macro fora do synth
        for i in 0..NUM_PARAMS {
            if param_tier(i) == Some(Tier::StageMacro) {
                let n = param_info(i).unwrap().0;
                assert!(!n.starts_with("Piano") && !n.starts_with("Organ") && !n.starts_with("OrgB"), "{n}");
            }
        }
    }

    #[test]
    fn exemplos() {
        assert_eq!(param_tier(idx("Cutoff")), Some(Tier::StageMacro));
        assert_eq!(param_tier(idx("SynCResonance")), Some(Tier::StageMacro));
        assert_eq!(param_tier(idx("Drawbar3")), Some(Tier::StageVisible));
        assert_eq!(param_tier(idx("OrgBDrawbar3")), Some(Tier::StageVisible));
        assert_eq!(param_tier(idx("SynBMorphWheelCutoff")), Some(Tier::StageVisible));
        assert_eq!(param_tier(idx("EpBark")), Some(Tier::AdvancedOnly));
        assert_eq!(param_tier(idx("LeslieIR")), Some(Tier::AdvancedOnly));
        assert_eq!(param_tier(idx("Reserved404")), Some(Tier::Hidden));
        assert_eq!(param_tier(idx("SynthReserved29")), Some(Tier::Hidden));
    }

    /// Presets antigos guardam os valores na ordem da tabela: nenhum nome antigo pode mudar de lugar.
    #[test]
    fn nomes_antigos_no_mesmo_lugar() {
        for (ver, txt) in [("0.12.0", include_str!("../compat/nomes-0.12.0.txt"))] {
            let old: Vec<&str> = txt.lines().collect();
            assert!(old.len() <= NUM_PARAMS, "{ver}: a tabela encolheu");
            for (i, n) in old.iter().enumerate() {
                assert_eq!(param_info(i).unwrap().0, *n, "{ver}: o parâmetro {i} mudou de nome ou de lugar");
            }
        }
    }

    /// Tabela congelada com faixa e padrão (`nome|mín|máx|padrão`). O padrão não pode mudar: um
    /// preset de antes do parâmetro existir abre com ele. A faixa só pode crescer (um valor gravado
    /// fora da faixa nova seria cortado).
    #[test]
    fn faixas_e_padroes_antigos_valem() {
        for (ver, txt) in [("0.19.0", include_str!("../compat/tabela-0.19.0.txt")), ("0.23.0", include_str!("../compat/tabela-0.23.0.txt")), ("0.26.0", include_str!("../compat/tabela-0.26.0.txt")), ("0.28.0", include_str!("../compat/tabela-0.28.0.txt")), ("0.31.0", include_str!("../compat/tabela-0.31.0.txt")), ("0.32.0", include_str!("../compat/tabela-0.32.0.txt")), ("0.33.0", include_str!("../compat/tabela-0.33.0.txt")), ("0.34.0", include_str!("../compat/tabela-0.34.0.txt")), ("0.36.0", include_str!("../compat/tabela-0.36.0.txt")), ("0.47.0", include_str!("../compat/tabela-0.47.0.txt")), ("0.49.0", include_str!("../compat/tabela-0.49.0.txt")), ("0.55.0", include_str!("../compat/tabela-0.55.0.txt")), ("0.57.0", include_str!("../compat/tabela-0.57.0.txt")), ("0.59.0", include_str!("../compat/tabela-0.59.0.txt")), ("0.61.0", include_str!("../compat/tabela-0.61.0.txt"))] {
            let old: Vec<&str> = txt.lines().collect();
            assert!(old.len() <= NUM_PARAMS, "{ver}: a tabela encolheu");
            for (i, l) in old.iter().enumerate() {
                let c: Vec<&str> = l.split('|').collect();
                let num = |k: usize| c[k].parse::<f32>().unwrap();
                let (n, lo, hi, def) = param_info(i).unwrap();
                assert_eq!(n, c[0], "{ver}: o parâmetro {i} mudou de nome ou de lugar");
                assert!(lo <= num(1) && hi >= num(2), "{ver}: a faixa de {n} encolheu ({lo}..{hi}, era {}..{})", c[1], c[2]);
                assert_eq!(def, num(3), "{ver}: o padrão de {n} mudou (presets antigos abririam diferente)");
            }
        }
    }
}
