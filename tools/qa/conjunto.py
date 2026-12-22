#!/usr/bin/env python3
"""Junta ramos em um lugar temporário e diz o que daria errado ao juntar todos no main.

Cada PR passa nos testes sozinho; o problema costuma aparecer na soma. Este script mostra, na ordem dada:
  - conflitos de código (alguém tem de resolver) e de documentos (a planilha e o que sai dela);
  - versões repetidas ou fora de ordem;
  - linhas da planilha que o main mudou depois que o ramo saiu dele: se a planilha do ramo ganhar o
    conflito, a mudança do main se perde;
  - tarefas novas com o mesmo número e textos diferentes.
Não muda nenhum ramo.

Uso: python3 tools/qa/conjunto.py claude/ramo-1 claude/ramo-2 ...     (precisa do openpyxl)
"""
import io
import re
import subprocess
import sys
import tempfile

from openpyxl import load_workbook

PLANILHA = "docs/tarefas/KV-Stage-Tarefas.xlsx"
DOCS = ("docs/", "README.md", "CHANGELOG.md")
VERSAO = ("hise/project_info.xml", "tools/kv-nord/Cargo.toml", "tools/kv-nord/Cargo.lock")


def git(*a, onde=".", certo=True):
    r = subprocess.run(["git", "-C", onde, *a], capture_output=True)
    if certo and r.returncode:
        sys.exit(f"git {' '.join(a)}: {r.stderr.decode(errors='replace').strip()}")
    return r.stdout


def tarefas(ref):
    ws = load_workbook(io.BytesIO(git("show", f"{ref}:{PLANILHA}")), read_only=True)["Tarefas"]
    return {int(l[0]): l for l in ws.iter_rows(min_row=5, values_only=True) if l and isinstance(l[0], (int, float))}


def versao(ref):
    m = re.search(r'<Version value="([\d.]+)"', git("show", f"{ref}:hise/project_info.xml").decode())
    return tuple(int(x) for x in m.group(1).split("."))


def main():
    ramos = [r if r.startswith("origin/") else "origin/" + r for r in sys.argv[1:]]
    if not ramos:
        sys.exit(__doc__)
    git("fetch", "-q", "origin", "main", *[r[len("origin/"):] for r in ramos])
    problemas = 0
    principal, novas = tarefas("origin/main"), {}
    ultima = versao("origin/main")
    print("main:", ".".join(map(str, ultima)))
    with tempfile.TemporaryDirectory() as t:
        copia = t + "/junto"
        git("worktree", "add", "-q", "--detach", copia, "origin/main")
        try:
            for ramo in ramos:
                print(f"\n{ramo}")
                saida = git("merge-base", "origin/main", ramo).decode().strip()
                v = versao(ramo)
                if v < ultima and v != versao(saida):  # quem não muda a versão não conta
                    print(f"  versão {'.'.join(map(str, v))}, menor que a anterior ({'.'.join(map(str, ultima))}): confira a ordem")
                    problemas += 1
                ultima = max(ultima, v)
                git("-c", "user.name=qa", "-c", "user.email=qa@local", "merge", "-q", "--no-edit", ramo, onde=copia, certo=False)
                conflitos = [c for c in git("diff", "--name-only", "--diff-filter=U", onde=copia).decode().split("\n") if c]
                codigo = [c for c in conflitos if not c.startswith(DOCS) and c not in VERSAO]
                if codigo:
                    print("  conflito de CÓDIGO:", ", ".join(codigo))
                    problemas += 1
                if len(conflitos) > len(codigo):
                    print("  conflito de documentos ou versão:", ", ".join(c for c in conflitos if c not in codigo))
                if conflitos:
                    # segue com a versão do ramo, só para poder testar os próximos
                    git("checkout", "--theirs", "--", *conflitos, onde=copia, certo=False)
                    git("add", "-A", onde=copia)
                    git("-c", "user.name=qa", "-c", "user.email=qa@local", "commit", "-qm", "qa", onde=copia)
                base = tarefas(saida)
                do_ramo = tarefas(ramo)
                for n, linha in do_ramo.items():
                    if n in principal and n in base and base[n] != principal[n] and linha != principal[n]:
                        so_texto = principal[n][3] == linha[3]
                        print(f"  tarefa {n}: o main mudou depois deste ramo" + (" (só o texto)" if so_texto else f' (main: "{principal[n][3]}"; ramo: "{linha[3]}")'))
                        problemas += 1
                    if n not in principal:
                        if n in novas and novas[n][1] != linha[1]:
                            print(f"  tarefa nova {n}: mesmo número, com outro texto, em {novas[n][0]}")
                            problemas += 1
                        novas.setdefault(n, (ramo, linha[1]))
        finally:
            git("worktree", "remove", "--force", copia, certo=False)
    print(f"\n{problemas} ponto(s) para resolver antes de juntar" if problemas else "\nPode juntar nesta ordem")
    return 1 if problemas else 0


if __name__ == "__main__":
    sys.exit(main())
