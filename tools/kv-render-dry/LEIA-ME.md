# kv_render_dry

Gera as amostras **secas** (sem efeitos) de um programa de piano Nord, nota por nota, usando o motor
do ND Matrix 1. Os efeitos ficam por conta do KV Stage (HISE), em tempo real.

Como usar (no clone do `nd-4-`):

1. Copie `kv_render_dry.rs` para `crates/nord-core/examples/`.
2. `cargo build --release -p nord-core --example kv_render_dry`
3. `kv_render_dry <backup.ns4b> "Program/Bank C/Royal Grand 3D.ns4p" saida 21:108:2 30,55,80,105,127 6 1.5`
   (notas de 21 a 108 de 2 em 2, 5 intensidades, 6 s segurando a tecla, 1,5 s de cauda).

Desliga em todas as camadas: Mod 1, Mod 2, amp/EQ/drive, compressor, delay e reverb.
Licença: depende do `nord-core` (PolyForm Noncommercial), uso pessoal.
