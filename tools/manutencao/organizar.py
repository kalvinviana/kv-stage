#!/usr/bin/env python3
"""Confere se o repositório está organizado. Só mostra; não muda nem apaga nada.

  - arquivos repetidos (mesmo conteúdo em dois lugares);
  - arquivos gerados, cópias soltas ou grandes demais;
  - o que está na raiz e não aparece no README;
  - links quebrados nos documentos;
  - ramos do GitHub que já entraram no main (com --ramos, precisa do gh).

Uso:
  python3 tools/manutencao/organizar.py            # só os arquivos
  python3 tools/manutencao/organizar.py --ramos    # os arquivos e os ramos do GitHub
"""
import json
import os
import re
import subprocess
import sys

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
REPO = "kalvinviana/kv-stage"
GRANDE = 3 * 1024 * 1024
# grandes que têm motivo
GRANDES_OK = {"arquivo/kvnord-pc-22-12/catalogo.json", "tools/kv-nord/src/cauda_data.bin"}
GERADO = re.compile(r"(?i)\.(exe|dll|log|tmp|bak|old|orig|rej|pyc|pdb|obj)$|(^|/)(__pycache__|target|node_modules)/"
                    r"|(^|/)(Thumbs\.db|desktop\.ini|\.DS_Store)$|(^|/)autosave_|[ _-](copia|cópia|copy|backup)\b")
FICAM = {"main", "builds"}


def git(*args):
    return subprocess.run(["git", "-c", "core.quotePath=false", *args], cwd=RAIZ, check=True,
                          capture_output=True, text=True, encoding="utf-8").stdout


def gh(caminho):
    itens, pagina = [], 1
    while True:
        sep = "&" if "?" in caminho else "?"
        lote = json.loads(subprocess.run(
            ["gh", "api", f"repos/{REPO}/{caminho}{sep}per_page=100&page={pagina}"],
            check=True, capture_output=True, text=True, timeout=60).stdout)
        itens += lote
        if len(lote) < 100:
            return itens
        pagina += 1


def repetidos():
    iguais = {}
    for linha in git("ls-files", "-s").splitlines():
        info, nome = linha.split("\t", 1)
        iguais.setdefault(info.split()[1], []).append(nome)
    # arquivo vazio repetido não é cópia: vários .txt do kvnord começam vazios
    return [" = ".join(n) for n in iguais.values()
            if len(n) > 1 and os.path.getsize(os.path.join(RAIZ, n[0])) > 0]


def suspeitos(arquivos):
    saida = [f"{a} (gerado ou cópia solta)" for a in arquivos if GERADO.search(a)]
    for a in arquivos:
        t = os.path.getsize(os.path.join(RAIZ, a))
        if t > GRANDE and a not in GRANDES_OK:
            saida.append(f"{a} ({t / 1048576:.1f} MB)")
    return saida


def fora_do_readme(arquivos):
    with open(os.path.join(RAIZ, "README.md"), encoding="utf-8") as f:
        readme = f.read()
    raiz = sorted({a.split("/")[0] + ("/" if "/" in a else "") for a in arquivos})
    return [r for r in raiz if not r.startswith(".") and r != "README.md" and r not in readme]


def links_quebrados(arquivos):
    saida = []
    for a in arquivos:
        if not a.endswith(".md"):
            continue
        with open(os.path.join(RAIZ, a), encoding="utf-8") as f:
            texto = re.sub(r"```.*?```", "", f.read(), flags=re.S)
        for alvo in re.findall(r"\]\(([^)\s]+)\)", texto):
            alvo = alvo.split("#")[0]
            if not alvo or "://" in alvo or alvo.startswith("mailto:"):
                continue
            if not os.path.exists(os.path.join(RAIZ, os.path.dirname(a), alvo)):
                saida.append(f"{a}: {alvo}")
    return saida


def ramos():
    """Ramos cujo último commit é o de um PR já juntado e que nenhum PR aberto usa.

    Compara o commit, não só o nome: se alguém continuou no ramo depois do PR, ele não aparece
    como juntado, porque tem trabalho que não está no main."""
    prs = gh("pulls?state=all")
    abertos = {p[lado]["ref"] for p in prs if p["state"] == "open" for lado in ("head", "base")}
    juntados = {(p["head"]["ref"], p["head"]["sha"]): p["number"] for p in prs if p["merged_at"]}
    prontos, outros = [], []
    for b in gh("branches"):
        nome = b["name"]
        if nome in FICAM or nome in abertos:
            continue
        n = juntados.get((nome, b["commit"]["sha"]))
        if n:
            prontos.append(f"{nome} (PR #{n})")
        else:
            outros.append(nome)
    return prontos, outros


def main():
    arquivos = [a for a in git("ls-files").splitlines() if os.path.exists(os.path.join(RAIZ, a))]
    blocos = [("Arquivos repetidos", repetidos()),
              ("Arquivos gerados, cópias soltas ou grandes", suspeitos(arquivos)),
              ("Na raiz e fora do README", fora_do_readme(arquivos)),
              ("Links quebrados", links_quebrados(arquivos))]
    if "--ramos" in sys.argv[1:]:
        prontos, outros = ramos()
        blocos += [("Ramos já juntados no main", prontos),
                   ("Ramos sem PR juntado nem aberto (olhar antes)", outros)]
    for titulo, itens in blocos:
        print(f"{titulo}: {len(itens) or 'nada'}")
        for i in itens:
            print(f"  {i}")


if __name__ == "__main__":
    main()
