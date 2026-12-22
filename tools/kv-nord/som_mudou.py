# Compara as assinaturas do som deste build com as do último publicado e escreve o resumo.
# Uso: python som_mudou.py anterior.txt atual.txt [arquivo do resumo] [--changelog antes.md agora.md]
# Com --changelog, sai com erro se um som que já existia mudou (ou um cenário saiu) e nenhuma linha
# nova do CHANGELOG diz "O som muda". É o que impede uma mudança de som sem querer.
import sys
AVISO = "o som muda"
args = sys.argv[1:]
changelog = None
if "--changelog" in args:
    i = args.index("--changelog")
    changelog = args[i + 1:i + 3]
    del args[i:i + 3]
def ler(p):
    d = {}
    for l in open(p, encoding="utf-8", errors="replace"):
        x = l.split()
        if len(x) == 2:
            d[x[0]] = x[1]
    return d
a, b = ler(args[0]), ler(args[1])
mudou = [k for k in b if k in a and a[k] != b[k]]
novos = [k for k in b if k not in a]
sairam = [k for k in a if k not in b]
linhas = ["### Som comparado com o último build publicado", "",
          f"- {len(b)} cenários: {len(b) - len(mudou) - len(novos)} iguais bit a bit, {len(mudou)} mudaram, {len(novos)} novos, {len(sairam)} saíram"]
if mudou:
    linhas += ["", "Mudaram (confira se era de propósito):", ""] + [f"- `{k}`" for k in mudou[:200]]
if sairam:
    linhas += ["", "Saíram (um cenário nunca deve sair: os do PC são comparados pelo nome):", ""] + [f"- `{k}`" for k in sairam[:200]]
falhou = False
if changelog and (mudou or sairam):
    antes, agora = ([l.strip() for l in open(p, encoding="utf-8", errors="replace")] for p in changelog)
    velhas = set(antes)
    avisado = any(AVISO in l.lower() for l in agora if l not in velhas)
    falhou = not avisado
    linhas += ["", "O CHANGELOG avisa que o som muda." if avisado else
               '**Falhou:** o som mudou e o CHANGELOG não avisa. Se for de propósito, escreva "O som muda" e o que mudou na entrada nova.']
texto = "\n".join(linhas) + "\n"
print(texto)
if len(args) > 2 and args[2]:
    open(args[2], "a", encoding="utf-8").write(texto)
sys.exit(1 if falhou else 0)
