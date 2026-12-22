#!/usr/bin/env bash
# Compara a CPU do motor de agora com a de outro commit, em instruções (callgrind): o número não oscila
# com a máquina. Falha se subir mais que o limite, a não ser que o CHANGELOG novo diga "A CPU sobe".
# Só conta a rotina de áudio (render_add): a thread que prepara as wavetables ao abrir faz mais ou menos
# contas conforme a máquina e já deu +49% falso.
# uso: tools/qa/cpu.sh [commit de base, padrão origin/main] [limite em %, padrão 3]
set -euo pipefail
BASE=${1:-origin/main}; LIMITE=${2:-3}
RAIZ=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
T=$(mktemp -d); trap 'git -C "$RAIZ" worktree remove --force "$T/base" 2>/dev/null || true; rm -rf "$T"' EXIT
git -C "$RAIZ" worktree add -q --detach "$T/base" "$BASE"
export KV_NUCLEOS=1 KV_BENCH_SEG=1 KV_BENCH_FILTRO="máxima, bloco 128"
medir() { # pasta do repositório, nome
  (cd "$1/tools/kv-nord" && cargo build -q --release --bin kv-bench)
  (cd "$T" && valgrind --tool=callgrind --toggle-collect='*KvEngine*render_add*' --callgrind-out-file="$2.cg" "$1/tools/kv-nord/target/release/kv-bench" > "$2.txt" 2> "$2.log") || { cat "$T/$2.log"; exit 1; }
  sed -n 's/^\(summary\|totals\): *\([0-9]*\).*/\2/p' "$T/$2.cg" | tail -1 > "$T/$2.n"
  [ "$(cat "$T/$2.n")" -gt 1000000 ] 2>/dev/null || { echo "callgrind não contou nada em $2: render_add mudou de nome?"; exit 1; }
}
medir "$T/base" antes & P=$!
medir "$RAIZ" agora
wait $P
AVISO=0
git -C "$RAIZ" diff "$BASE" -- CHANGELOG.md | grep -q '^+.*A CPU sobe' && AVISO=1
python3 - "$(cat "$T/antes.n")" "$(cat "$T/agora.n")" "$LIMITE" "$AVISO" <<'PY'
import os, sys
a, b, lim, aviso = int(sys.argv[1]), int(sys.argv[2]), float(sys.argv[3]), sys.argv[4] == "1"
d = (b / a - 1) * 100
texto = f"CPU no cenário mais pesado: {a/1e9:.2f} bilhões de instruções antes, {b/1e9:.2f} agora ({d:+.1f}%, limite +{lim:g}%)"
falhou = d > lim and not aviso
if falhou:
    texto += '\nSe for de propósito, escreva "A CPU sobe" e o motivo na entrada nova do CHANGELOG.'
print(texto)
if os.environ.get("GITHUB_STEP_SUMMARY"):
    open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8").write(texto + "\n")
sys.exit(falhou)
PY
