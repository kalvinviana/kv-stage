"""Checagem dos scripts do HISE (hise/Scripts/*.js) sem abrir o HISE.

O HISE recusa compilar o script quando:
  - um `var X` usa o mesmo nome de um `reg X` (ou `const var X`) do topo do script;
  - chaves, parênteses ou colchetes ficam desequilibrados;
  - uma `function` comum (também a que vai dentro de um FileSystem.browse) declara `local`, que só vale em
    `inline function` e nos callbacks do script (onNoteOn...).
Também confere se cada `KVP.Nome` usado existe no KVParams.js gerado.

Uso: python3 tools/hise-check/check_scripts.py [pasta hise]   (sai com erro se achar algo)
"""
import os, re, sys

hise = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), "..", "..", "hise")
scripts = os.path.join(hise, "Scripts")


def strip(src):
    """Tira comentários e textos entre aspas (deixa o mesmo número de linhas)."""
    out, i, n = [], 0, len(src)
    while i < n:
        c = src[i]
        if src.startswith("//", i):
            j = src.find("\n", i)
            i = n if j < 0 else j
        elif src.startswith("/*", i):
            j = src.find("*/", i + 2)
            j = n if j < 0 else j + 2
            out.append("\n" * src.count("\n", i, j))
            i = j
        elif c in "\"'":
            j = i + 1
            while j < n and src[j] != c and src[j] != "\n":
                j += 2 if src[j] == "\\" else 1
            out.append('""')
            i = j + 1
        else:
            out.append(c)
            i += 1
    return "".join(out)


erros = []
files = sorted(f for f in os.listdir(scripts) if f.endswith(".js"))
textos = {f: strip(open(os.path.join(scripts, f), encoding="utf-8", errors="replace").read()) for f in files}

# nomes do topo (reg e const var), de todos os scripts: o HISE junta os includes num só espaço
topo = {}
for f, t in textos.items():
    for m in re.finditer(r"^(?:reg|const\s+var|const)\s+([A-Za-z_]\w*)", t, re.M):
        topo.setdefault(m.group(1), (f, t.count("\n", 0, m.start()) + 1))

for f, t in textos.items():
    for m in re.finditer(r"\bvar\s+([A-Za-z_]\w*)", t):
        nome = m.group(1)
        linha = t.count("\n", 0, m.start()) + 1
        ini = t.rfind("\n", 0, m.start()) + 1
        if re.match(r"\s*const\s+var", t[ini:m.end()]):
            continue
        if nome in topo:
            of, ol = topo[nome]
            erros.append(f"{f}:{linha}: 'var {nome}' tem o mesmo nome de um reg/const de {of}:{ol}")
    for a, b in ("{}", "()", "[]"):
        if t.count(a) != t.count(b):
            erros.append(f"{f}: '{a}' {t.count(a)} vezes e '{b}' {t.count(b)} vezes")

# `local` fora de uma inline function: a exportação do HISE para em "Cannot define local variables outside of
# inline functions or callbacks" (28/12/2026)
for f, t in textos.items():
    pilha, espera = [], None
    for m in re.finditer(r"\binline\s+function\b|\bfunction\b|\blocal\b|[{}]", t):
        w = m.group(0)
        if w == "{":
            pilha.append(espera)
            espera = None
        elif w == "}":
            if pilha:
                pilha.pop()
        elif w == "local":
            if next((x for x in reversed(pilha) if x), None) == "comum":
                erros.append(f"{f}:{t.count(chr(10), 0, m.start()) + 1}: 'local' dentro de uma function comum (use var)")
        else:
            espera = "inline" if w.startswith("inline") else "comum"

kvp = os.path.join(scripts, "KVParams.js")
if os.path.exists(kvp):
    nomes = set(re.findall(r"^\s+([A-Za-z_]\w*):\s*\d+", open(kvp, encoding="utf-8").read(), re.M))
    for f, t in textos.items():
        if f == "KVParams.js":
            continue
        for m in re.finditer(r"\bKVP\.([A-Za-z_]\w*)", t):
            if m.group(1) not in nomes:
                erros.append(f"{f}:{t.count(chr(10), 0, m.start()) + 1}: KVP.{m.group(1)} não existe no KVParams.js")

for e in erros:
    print(e)
print(f"{len(files)} scripts, {len(erros)} problema(s)")
sys.exit(1 if erros else 0)
