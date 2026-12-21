# Compara as assinaturas do som deste build com as do último publicado e escreve o resumo.
# Uso: python som_mudou.py anterior.txt atual.txt [arquivo do resumo]
import sys
def ler(p):
    d = {}
    for l in open(p, encoding="utf-8", errors="replace"):
        x = l.split()
        if len(x) == 2:
            d[x[0]] = x[1]
    return d
a, b = ler(sys.argv[1]), ler(sys.argv[2])
mudou = [k for k in b if k in a and a[k] != b[k]]
novos = [k for k in b if k not in a]
sairam = [k for k in a if k not in b]
linhas = ["### Som comparado com o último build publicado", "",
          f"- {len(b)} cenários: {len(b) - len(mudou) - len(novos)} iguais bit a bit, {len(mudou)} mudaram, {len(novos)} novos, {len(sairam)} saíram"]
if mudou:
    linhas += ["", "Mudaram (confira se era de propósito):", ""] + [f"- `{k}`" for k in mudou[:200]]
if sairam:
    linhas += ["", "Saíram (um cenário nunca deve sair: os do PC são comparados pelo nome):", ""] + [f"- `{k}`" for k in sairam[:200]]
texto = "\n".join(linhas) + "\n"
print(texto)
if len(sys.argv) > 3 and sys.argv[3]:
    open(sys.argv[3], "a", encoding="utf-8").write(texto)
