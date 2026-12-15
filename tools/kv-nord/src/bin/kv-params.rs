//! Imprime a tabela de parâmetros do motor (JSON), para gerar o módulo do HISE e o script.
//! Cada parâmetro leva também o tier (onde aparece: stage_macro, stage_visible, advanced_only, hidden).
fn main() {
    let mut out = String::from("[\n");
    for i in 0..kv_nord::engine::NUM_PARAMS {
        let (name, min, max, def) = kv_nord::engine::param_info(i).unwrap();
        let tier = kv_nord::param_meta::param_tier(i).unwrap().name();
        out += &format!(
            "  {{\"index\": {i}, \"name\": \"{name}\", \"min\": {min}, \"max\": {max}, \"def\": {def}, \"tier\": \"{tier}\"}}{}\n",
            if i + 1 < kv_nord::engine::NUM_PARAMS { "," } else { "" }
        );
    }
    out += "]\n";
    print!("{out}");
}
