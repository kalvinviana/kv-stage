#!/usr/bin/env bash
# Confere que as contas em SIMD das vozes foram compiladas inteiras dentro da rotina AVX2 (`rodar8`).
# Uma closure com contas de `V` (F4/F8) fica fora dela: cada instrução AVX vira uma chamada de função. O som
# sai igual e nenhum teste acusa, mas a conta custa várias vezes mais (foi o caso do WAVETABLE, do PPG e do
# VETOR até a 0.61.1, tarefa 125). O conserto é trocar a closure por uma função #[inline(always)] ou macro.
# uso: tools/qa/simd-inteiro.sh   (só no Linux: usa o nm)
set -euo pipefail
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)/tools/kv-nord"
cargo build -q --release --bin kv-golden
nomes=$(nm -C target/release/kv-golden)
grep -q 'KvSynth.*rodar8' <<< "$nomes" || { echo "não achei a rotina AVX2 (rodar8 mudou de nome?)"; exit 1; }
fora=$(grep -E ' [tT] .*(core_arch::x86::avx2?::_mm256_|kv_nord::simd::F[48]\b)' <<< "$nomes" || true)
if [ -n "$fora" ]; then
  echo "Contas em SIMD compiladas fora da rotina AVX2 (closure com V?):"; echo "$fora" | cut -c1-240; exit 1
fi
echo "SIMD inteiro dentro da rotina AVX2"
