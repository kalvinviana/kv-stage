#!/usr/bin/env bash
# Compara a CPU do motor de agora com a de outro commit, em instruções (callgrind): o número não oscila
# com a máquina. Falha se subir mais que o limite, a não ser que o CHANGELOG novo diga "A CPU sobe".
# Só conta a rotina de áudio (render_add): a thread que prepara as wavetables ao abrir faz mais ou menos
# contas conforme a máquina e já deu +49% falso.
# Mede com o REALISMO desligado (o padrão do motor) e no Cheio (como o programa nasce).
# Um commit de base anterior à 0.32.0 não tem o REALISMO: ali a segunda conta mostra o que ele custa.
# uso: tools/qa/cpu.sh [commit de base, padrão origin/main] [limite em %, padrão 3]
set -euo pipefail
BASE=${1:-origin/main}; LIMITE=${2:-3}
RAIZ=$(git -C "$(dirname "$0")" rev-parse --show-toplevel)
T=$(mktemp -d); trap 'git -C "$RAIZ" worktree remove --force "$T/base" 2>/dev/null || true; rm -rf "$T"' EXIT
git -C "$RAIZ" worktree add -q --detach "$T/base" "$BASE"
export KV_NUCLEOS=1 KV_BENCH_SEG=1 KV_BENCH_FILTRO="máxima, bloco 128"
medir() { # pasta do repositório, nome
  (cd "$1/tools/kv-nord" && cargo build -q --release --bin kv-bench)
  local r n
  for r in 0 1; do
    n="$2$r"
    (cd "$T" && KV_REALISMO=$r valgrind --tool=callgrind --toggle-collect='*KvEngine*render_add*' --callgrind-out-file="$n.cg" "$1/tools/kv-nord/target/release/kv-bench" > "$n.txt" 2> "$n.log") || { cat "$T/$n.log"; exit 1; }
    sed -n 's/^\(summary\|totals\): *\([0-9]*\).*/\2/p' "$T/$n.cg" | tail -1 > "$T/$n.n"
    [ "$(cat "$T/$n.n")" -gt 1000000 ] 2>/dev/null || { echo "callgrind não contou nada em $n: render_add mudou de nome?"; exit 1; }
  done
}
medir "$T/base" antes & P=$!
medir "$RAIZ" agora
wait $P
AVISO=0
git -C "$RAIZ" diff "$BASE" -- CHANGELOG.md | grep -q '^+.*A CPU sobe' && AVISO=1
python3 - "$LIMITE" "$AVISO" "$(cat "$T/antes0.n")" "$(cat "$T/agora0.n")" "$(cat "$T/antes1.n")" "$(cat "$T/agora1.n")" <<'PY'
import os, sys
lim, aviso = float(sys.argv[1]), sys.argv[2] == "1"
n = [int(x) for x in sys.argv[3:7]]
linhas, falhou = ["CPU no cenário mais pesado, em bilhões de instruções (limite +%g%%):" % lim], False
for nome, a, b in (("REALISMO desligado", n[0], n[1]), ("REALISMO Cheio", n[2], n[3])):
    d = (b / a - 1) * 100
    falhou = falhou or (d > lim and not aviso)
    linhas.append(f"- {nome}: {a/1e9:.2f} antes, {b/1e9:.2f} agora ({d:+.1f}%)")
texto = "\n".join(linhas)
if falhou:
    texto += '\nSe for de propósito, escreva "A CPU sobe" e o motivo na entrada nova do CHANGELOG.'
print(texto)
if os.environ.get("GITHUB_STEP_SUMMARY"):
    open(os.environ["GITHUB_STEP_SUMMARY"], "a", encoding="utf-8").write(texto + "\n")
sys.exit(falhou)
PY
