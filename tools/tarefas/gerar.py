#!/usr/bin/env python3
"""Mantém a planilha de tarefas, o docs/pendencias.md e o README iguais.

A fonte é a aba "Tarefas" de docs/tarefas/KV-Stage-Tarefas.xlsx. Daqui saem:
  - docs/pendencias.md (lista completa do que falta);
  - o trecho do README.md entre <!-- pendencias:inicio --> e <!-- pendencias:fim -->;
  - a aba "O que falta" da própria planilha (com --planilha).

Uso:
  python3 tools/tarefas/gerar.py              # reescreve pendencias.md e o README
  python3 tools/tarefas/gerar.py --planilha   # também refaz a aba "O que falta"
  python3 tools/tarefas/gerar.py --verificar  # só confere (CI): sai com 1 se algo estiver velho
"""
import os
import sys

from openpyxl import load_workbook
from openpyxl.styles import Alignment, Border, Font, PatternFill, Side

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PLANILHA = os.path.join(RAIZ, "docs", "tarefas", "KV-Stage-Tarefas.xlsx")
PENDENCIAS = os.path.join(RAIZ, "docs", "pendencias.md")
README = os.path.join(RAIZ, "README.md")
INI, FIM = "<!-- pendencias:inicio -->", "<!-- pendencias:fim -->"
ROTULO = {"No PC: tocar, ouvir e atualizar": "no PC", "Esperando uma decisão sua": "esperando decisão sua",
          "No repositório (dá para fazer sem o PC)": "no repositório"}
PRI = {"Alta": 0, "Média": 1, "Baixa": 2}
GRUPOS = [
    ("No PC: tocar, ouvir e atualizar",
     lambda t: t["onde"] in ("PC", "Ouvir / teclado") or t["status"] == "Testar no PC"),
    ("Esperando uma decisão sua", lambda t: t["status"] == "Aguardando você"),
    ("No repositório (dá para fazer sem o PC)", lambda t: True),
]


def ler(wb):
    ws = wb["Tarefas"]
    data = str(ws["A2"].value or "")
    tarefas = []
    for r in range(5, ws.max_row + 1):
        v = [ws.cell(r, c).value for c in range(1, 10)]
        if not v[1] or v[3] in ("Feito", "Cancelado"):
            continue
        tarefas.append(dict(n=v[0], tarefa=v[1], area=v[2], status=v[3], prio=v[4],
                            onde=v[5], pr=v[6], obs=v[7], fase=v[8]))
    grupos, usados = [], set()
    for titulo, cond in GRUPOS:
        lst = [t for t in tarefas if t["n"] not in usados and cond(t)]
        lst.sort(key=lambda t: (PRI.get(t["prio"], 3), str(t["fase"] or ""), t["n"] or 0))
        usados.update(t["n"] for t in lst)
        grupos.append((titulo, lst))
    return data, grupos


def esc(s):
    return str(s if s is not None else "").replace("|", "/").replace("\n", " ").strip()


def pendencias_md(data, grupos):
    total = sum(len(l) for _, l in grupos)
    L = ["# O que falta", "",
         "Gerado por `tools/tarefas/gerar.py` a partir da planilha "
         "[`docs/tarefas/KV-Stage-Tarefas.xlsx`](tarefas/KV-Stage-Tarefas.xlsx) (aba Tarefas). "
         "Não editar à mão: mude a planilha e rode o script.", "",
         f"Planilha: {esc(data)}", "", f"**{total} pendentes.**"]
    for titulo, lst in grupos:
        L += ["", f"## {titulo} ({len(lst)})", "",
              "| # | Tarefa | Prioridade | Status | Fase | PR / versão | Observações |",
              "|---|---|---|---|---|---|---|"]
        for t in lst:
            L.append("| " + " | ".join(esc(t[k]) for k in
                     ("n", "tarefa", "prio", "status", "fase", "pr", "obs")) + " |")
    return "\n".join(L) + "\n"


def trecho_readme(grupos):
    total = sum(len(l) for _, l in grupos)
    partes = ", ".join(f"{len(l)} {ROTULO[t]}" for t, l in grupos)
    L = [INI, "", "**O que falta (gerado da planilha):**", "",
         f"{total} tarefas pendentes ({partes}). Lista completa em "
         "[`docs/pendencias.md`](docs/pendencias.md); a fonte é a planilha "
         "[`docs/tarefas/KV-Stage-Tarefas.xlsx`](docs/tarefas/KV-Stage-Tarefas.xlsx). "
         "Este trecho é gerado por `tools/tarefas/gerar.py`.", ""]
    altas = [t for _, l in grupos for t in l if t["prio"] == "Alta"]
    if altas:
        L.append("Prioridade alta:")
        L.append("")
        L += [f"- {esc(t['tarefa'])} ({esc(t['status'])})" for t in altas]
        L.append("")
    L.append(FIM)
    return "\n".join(L)


def readme_novo(texto, trecho):
    if INI in texto and FIM in texto:
        a = texto.index(INI)
        b = texto.index(FIM) + len(FIM)
        return texto[:a] + trecho + texto[b:]
    # primeira vez: logo antes da primeira seção "## "
    i = texto.find("\n## ")
    if i < 0:
        return texto.rstrip("\n") + "\n\n" + trecho + "\n"
    return texto[:i + 1] + trecho + "\n\n" + texto[i + 1:]


def refazer_aba(wb, data, grupos):
    F = "Arial"
    thin = Side(style="thin", color="D0D0D0")
    B = Border(top=thin, bottom=thin, left=thin, right=thin)
    W = Alignment(wrap_text=True, vertical="top")
    RED = PatternFill("solid", fgColor="B3121D")
    H = Font(name=F, bold=True, color="FFFFFF")
    if "O que falta" in wb.sheetnames:
        del wb["O que falta"]
    o = wb.create_sheet("O que falta", 0)
    o["A1"] = "KV Stage – o que falta"
    o["A1"].font = Font(name=F, bold=True, size=14, color="B3121D")
    o["A2"] = ("Gerada da aba Tarefas por tools/tarefas/gerar.py (o mesmo que faz o docs/pendencias.md "
               "e o README). " + esc(data))
    o["A2"].font = Font(name=F, italic=True, size=9, color="555555")
    row = 4
    for titulo, lst in grupos:
        o.cell(row, 1, f"{titulo} ({len(lst)})").font = Font(name=F, bold=True, size=12, color="B3121D")
        row += 1
        for c, h in enumerate(["#", "Tarefa", "Prioridade", "Status", "Fase do plano", "Observações"], 1):
            x = o.cell(row, c, h)
            x.font, x.fill, x.border = H, RED, B
        row += 1
        for t in lst:
            for c, k in enumerate(["n", "tarefa", "prio", "status", "fase", "obs"], 1):
                v = t[k]
                alta = c == 3 and v == "Alta"
                x = o.cell(row, c, v)
                x.font = Font(name=F, size=10, bold=alta, color="B3121D" if alta else "000000")
                x.alignment, x.border = W, B
            row += 1
        row += 1
    for col, w in zip("ABCDEF", [5, 70, 11, 16, 22, 70]):
        o.column_dimensions[col].width = w
    o.freeze_panes = "A4"
    wb.active = 0


def main():
    args = set(sys.argv[1:])
    wb = load_workbook(PLANILHA)
    data, grupos = ler(wb)
    md = pendencias_md(data, grupos)
    with open(README, encoding="utf-8") as f:
        rd = f.read()
    rd2 = readme_novo(rd, trecho_readme(grupos))
    atual = open(PENDENCIAS, encoding="utf-8").read() if os.path.exists(PENDENCIAS) else ""
    if "--verificar" in args:
        velhos = [n for n, ok in (("docs/pendencias.md", atual == md), ("README.md", rd == rd2)) if not ok]
        if velhos:
            print("Desatualizado em relação à planilha: " + ", ".join(velhos))
            print("Rode: python3 tools/tarefas/gerar.py")
            sys.exit(1)
        print("Planilha, docs/pendencias.md e README iguais.")
        return
    with open(PENDENCIAS, "w", encoding="utf-8") as f:
        f.write(md)
    with open(README, "w", encoding="utf-8") as f:
        f.write(rd2)
    if "--planilha" in args:
        refazer_aba(wb, data, grupos)
        wb.save(PLANILHA)
    print(f"{sum(len(l) for _, l in grupos)} pendentes; pendencias.md e README atualizados.")


if __name__ == "__main__":
    main()
