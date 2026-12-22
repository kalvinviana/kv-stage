#!/usr/bin/env python3
"""Mantém a planilha de tarefas, o docs/pendencias.md, o README e o relatório da auditoria iguais.

Fontes:
  - docs/tarefas/KV-Stage-Tarefas.xlsx: abas "Tarefas", "Auditoria" e "Testes no PC";
  - CHANGELOG.md: versão, data, PR, commit e build de cada entrega;
  - hise/project_info.xml: a versão atual.

Daqui saem:
  - docs/pendencias.md (lista completa do que falta);
  - no README.md: a linha "Versão atual" e o trecho <!-- pendencias:inicio/fim -->;
  - no docs/relatorio-auditoria.md: cada trecho <!-- nome:inicio/fim --> (situação de hoje, progresso,
    achados, versões, testes no PC, etapas, correções, problemas, decisões e próximos passos). O texto fora
    dos trechos é escrito à mão;
  - na planilha (com --planilha): a aba "O que falta", a Situação da aba "Auditoria" e a data.

Uso:
  python3 tools/tarefas/gerar.py              # reescreve pendencias.md, README e relatório
  python3 tools/tarefas/gerar.py --planilha   # também atualiza a planilha
  python3 tools/tarefas/gerar.py --verificar  # só confere (CI): sai com 1 se algo estiver velho
"""
import os
import re
import sys
from datetime import datetime, timedelta, timezone

from openpyxl import load_workbook
from openpyxl.styles import Alignment, Border, Font, PatternFill, Side

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PLANILHA = os.path.join(RAIZ, "docs", "tarefas", "KV-Stage-Tarefas.xlsx")
PENDENCIAS = os.path.join(RAIZ, "docs", "pendencias.md")
README = os.path.join(RAIZ, "README.md")
RELATORIO = os.path.join(RAIZ, "docs", "relatorio-auditoria.md")
CHANGELOG = os.path.join(RAIZ, "CHANGELOG.md")
PROJETO = os.path.join(RAIZ, "hise", "project_info.xml")
DESDE = (0, 14, 0)  # primeira versão depois da auditoria
FECHADO = ("Feito", "Fechado por medição", "Cancelado", "Decidida")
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


def ler_arquivo(caminho):
    with open(caminho, encoding="utf-8") as f:
        return f.read()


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


def trecho_readme(grupos, itens):
    total = sum(len(l) for _, l in grupos)
    partes = ", ".join(f"{len(l)} {ROTULO[t]}" for t, l in grupos)
    L = [INI, "", "**O que falta (gerado da planilha):**", "",
         f"{total} tarefas pendentes ({partes}). Lista completa em "
         "[`docs/pendencias.md`](docs/pendencias.md); a fonte é a planilha "
         "[`docs/tarefas/KV-Stage-Tarefas.xlsx`](docs/tarefas/KV-Stage-Tarefas.xlsx). "
         f"Da auditoria técnica, {sum(aberto_md(i) for i in itens)} itens estão em aberto "
         "([relatório](docs/relatorio-auditoria.md)). "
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


def versao_atual():
    return re.search(r'<Version value="([^"]+)"', ler_arquivo(PROJETO))[1]


def ler_versoes():
    """Uma entrada por título "## ..." do CHANGELOG, da mais nova para a mais velha."""
    saida = []
    for linha in ler_arquivo(CHANGELOG).splitlines():
        if not linha.startswith("## "):
            continue
        m = re.match(r"## (.+?) \((.+?)\)(?:: (.+))?$", linha)
        if not m:
            sys.exit("CHANGELOG.md: título fora do formato \"## versão (data, PR, commit, build): o que entrou\":\n" + linha)
        nome, par, titulo = m.groups()
        num = re.match(r"\d+\.\d+\.\d+$", nome)
        if num and tuple(int(x) for x in nome.split(".")) < DESDE:
            break
        pega = lambda padrao: (re.search(padrao, par) or [None, "—"])[1]
        saida.append(dict(versao=nome if num else "sem versão", data=par.split(",")[0],
                          pr=pega(r"PRs? (#\d+(?:(?:, | e | a )#\d+)*)"),
                          commit=pega(r"commits? ([0-9a-f]{7,}(?: a [0-9a-f]{7,})?)"),
                          build=pega(r"build (\d+)"), titulo=titulo or "—"))
    return saida


def ler_auditoria(wb):
    status = {}
    ws = wb["Tarefas"]
    for r in range(5, ws.max_row + 1):
        if ws.cell(r, 2).value:
            status[str(ws.cell(r, 1).value)] = ws.cell(r, 4).value
    ws = wb["Auditoria"]
    itens = []
    for r in range(5, ws.max_row + 1):
        v = [str(ws.cell(r, c).value or "").strip() for c in range(1, 9)]
        if not v[1]:
            continue
        i = dict(zip(("tipo", "item", "oque", "sit", "versao", "tarefas", "base", "obs"), v), linha=r)
        i["abertas"] = []
        nums = re.findall(r"\d+", i["tarefas"])
        faltam = [n for n in nums if n not in status]
        if faltam:
            sys.exit(f"Aba Auditoria, item {i['item']}: tarefa {', '.join(faltam)} não existe na aba Tarefas.")
        if nums:
            i["abertas"] = [n for n in nums if status[n] not in ("Feito", "Cancelado")]
            sits = list(dict.fromkeys(status[n] for n in i["abertas"]))
            i["sit"] = " / ".join(sits) if sits else (
                "Feito" if any(status[n] == "Feito" for n in nums) else "Cancelado")
        elif not i["sit"]:
            sys.exit(f"Aba Auditoria, item {i['item']}: sem Situação e sem Tarefas.")
        i["aberto"] = i["sit"] not in FECHADO
        itens.append(i)
    return itens


def ler_testes(wb):
    ws = wb["Testes no PC"]
    linhas = [[ws.cell(r, c).value for c in range(1, 6)] for r in range(5, ws.max_row + 1)]
    return [l for l in linhas if l[2]]


def tabela(cab, linhas):
    L = ["| " + " | ".join(cab) + " |", "|" + "---|" * len(cab)]
    return "\n".join(L + ["| " + " | ".join(esc(c) or "—" for c in l) + " |" for l in linhas])


def aberto_md(i):
    """Conta como item em aberto (as etapas só agrupam os outros itens)."""
    return i["aberto"] and i["tipo"] != "Etapa"


def sit_md(i):
    t = f"**{i['sit']}**"
    if i["abertas"]:
        t += (" (tarefas " if len(i["abertas"]) > 1 else " (tarefa ") + ", ".join(i["abertas"]) + ")"
    return t


def progresso_md(itens):
    """Porcentagem da auditoria: itens fechados sobre o total, todos com o mesmo peso (sem as etapas)."""
    pct = lambda n, total: f"{100 * n / total:.0f}%" if total else "—"
    partes = [("Achados", "Achado"), ("Correções", "Correção"), ("Problemas no PC", "Problema"),
              ("Decisões do Kalvin", "Decisão")]
    linhas, contados = [], []
    for nome, t in partes:
        lst = [i for i in itens if i["tipo"] == t]
        contados += lst
        n = sum(not i["aberto"] for i in lst)
        linhas.append([nome, n, len(lst), pct(n, len(lst))])
    total, feitos = len(contados), sum(not i["aberto"] for i in contados)
    linhas.append(["**Total**", f"**{feitos}**", f"**{total}**", f"**{pct(feitos, total)}**"])
    L = [f"**Auditoria concluída: {pct(feitos, total)}** ({feitos} de {total} itens fechados).", "",
         tabela(["Parte", "Fechados", "Total", "Feito"], linhas), ""]
    pc = [i["item"] for i in contados if i["sit"] == "Testar no PC"]
    if pc:
        L += [f"Esperando só o teste no PC: {len(pc)} ({', '.join(pc)}). Com eles aprovados, o total "
              f"vai a {pct(feitos + len(pc), total)}.", ""]
    L.append("Cada item tem o mesmo peso, e os feitos em parte contam como abertos. As etapas e as tarefas de "
             "fora da auditoria não entram na conta.")
    return "\n".join(L)


def trechos_relatorio(data, grupos, itens, testes, versoes, versao):
    tipo = lambda t: [i for i in itens if i["tipo"] == t]
    abertos = [i for i in itens if aberto_md(i)]
    atual = next((v for v in versoes if v["versao"] == versao), None)
    if not atual:
        sys.exit(f"CHANGELOG.md não tem a versão {versao} do hise/project_info.xml.")
    conta = ", ".join(f"{sum(i['aberto'] for i in tipo(t))} de {len(tipo(t))} {nome}" for t, nome in
                      (("Achado", "achados"), ("Correção", "correções"), ("Problema", "problemas"), ("Decisão", "decisões")))
    t0 = testes[0]
    tarefas = [t for _, l in grupos for t in l]
    altas = [t for t in tarefas if t["prio"] == "Alta"]
    prox = [f"{n}. {esc(t['tarefa'])} ({esc(t['status'])}, tarefa {t['n']})" for n, t in enumerate(altas, 1)]
    dec = [i["item"] for i in tipo("Decisão") if i["aberto"]]
    if dec:
        prox.append(f"{len(prox) + 1}. Decisões da seção 9: {', '.join(dec)}")
    return {
        "situacao": tabela(["Hoje", ""], [
            ["Versão", f"{versao} ({atual['data']}, PR {atual['pr']}): {atual['titulo']}"],
            ["Último teste no PC", f"{t0[0]}, {t0[1]}, {t0[2]}: {t0[3]}"],
            ["Itens da auditoria em aberto", f"{len(abertos)} ({conta})"],
            ["Tarefas pendentes", f"{len(tarefas)}, {len(altas)} de prioridade alta ([lista completa](pendencias.md))"],
            ["Planilha", str(data).split(".  ")[0].split(". A aba")[0]]]),
        "progresso": progresso_md(itens),
        "achados": tabela(["#", "Achado", "Como foi confirmado", "O que foi feito", "Versão", "Situação"],
                          [[i["item"], i["oque"], i["base"], i["obs"], i["versao"], sit_md(i)] for i in tipo("Achado")]),
        "versoes": tabela(["Versão", "Data", "PR", "Commit", "Build", "O que entrou"],
                          [[v[k] for k in ("versao", "data", "pr", "commit", "build", "titulo")] for v in versoes]),
        "testes": tabela(["Data", "Versão", "Teste", "Resultado", "Situação"], testes),
        "etapas": tabela(["Etapa", "Descrição", "Situação", "Observação"],
                         [[i["item"], i["oque"], sit_md(i), i["obs"]] for i in tipo("Etapa")]),
        "correcoes": tabela(["Item", "O que é", "Precisa antes", "Situação", "Versão", "Observação"],
                            [[i["item"], i["oque"], i["base"], sit_md(i), i["versao"], i["obs"]] for i in tipo("Correção")]),
        "problemas": tabela(["#", "Problema", "Situação", "Versão", "Observação"],
                            [[i["item"], i["oque"], sit_md(i), i["versao"], i["obs"]] for i in tipo("Problema")]),
        "decisoes": tabela(["#", "Decisão", "Sugestão", "Situação", "Observação"],
                           [[i["item"], i["oque"], i["base"], sit_md(i), i["obs"]] for i in tipo("Decisão")]),
        "proximos": "\n".join(prox),
    }


def relatorio_novo(texto, trechos):
    for nome, corpo in trechos.items():
        ini, fim = f"<!-- {nome}:inicio -->", f"<!-- {nome}:fim -->"
        if texto.count(ini) != 1 or texto.count(fim) != 1:
            sys.exit(f"docs/relatorio-auditoria.md: falta (ou repete) o marcador {ini} / {fim}.")
        a, b = texto.index(ini) + len(ini), texto.index(fim)
        texto = texto[:a] + "\n\n" + corpo + "\n\n" + texto[b:]
    return texto


def readme_versao(texto, versoes, versao):
    data = next((v["data"] for v in versoes if v["versao"] == versao), "")
    novo, n = re.subn(r"\*\*Versão atual: [^*]+\*\* \([^)]*\)", f"**Versão atual: {versao}** ({data})", texto, count=1)
    if not n:
        sys.exit('README.md: não achei a linha "**Versão atual: x.y.z** (data)".')
    return novo


def valores(wb, aba):
    return [r for r in wb[aba].iter_rows(values_only=True) if any(c is not None for c in r)]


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


def atualizar_planilha(wb, data, grupos, itens):
    refazer_aba(wb, data, grupos)
    for i in itens:
        wb["Auditoria"].cell(i["linha"], 4).value = i["sit"]


def main():
    args = set(sys.argv[1:])
    wb = load_workbook(PLANILHA)
    versao, versoes = versao_atual(), ler_versoes()
    if "--planilha" in args:
        agora = datetime.now(timezone(timedelta(hours=-3)))  # horário de Brasília
        wb["Tarefas"]["A2"] = (
            f"Atualizada em {agora:%d/%m/%Y} às {agora:%H:%M} (versão {versao}). A aba 'O que falta', o "
            "docs/pendencias.md, o README e o docs/relatorio-auditoria.md saem daqui pelo tools/tarefas/gerar.py.")
    data, grupos = ler(wb)
    itens = ler_auditoria(wb)
    textos = {
        PENDENCIAS: pendencias_md(data, grupos),
        README: readme_versao(readme_novo(ler_arquivo(README), trecho_readme(grupos, itens)), versoes, versao),
        RELATORIO: relatorio_novo(ler_arquivo(RELATORIO), trechos_relatorio(
            data, grupos, itens, ler_testes(wb), versoes, versao)),
    }
    if "--verificar" in args:
        velhos = [os.path.relpath(c, RAIZ) for c, novo in textos.items()
                  if not os.path.exists(c) or ler_arquivo(c) != novo]
        abas = ("O que falta", "Auditoria")
        antes = [valores(wb, a) for a in abas]
        atualizar_planilha(wb, data, grupos, itens)
        velhos += [f"planilha (aba {a})" for a, v in zip(abas, antes) if valores(wb, a) != v]
        if velhos:
            print("Desatualizado: " + ", ".join(velhos))
            print("Rode: python3 tools/tarefas/gerar.py --planilha")
            sys.exit(1)
        print("Planilha, docs/pendencias.md, README e relatório da auditoria iguais.")
        return
    for caminho, novo in textos.items():
        with open(caminho, "w", encoding="utf-8") as f:
            f.write(novo)
    if "--planilha" in args:
        atualizar_planilha(wb, data, grupos, itens)
        wb.save(PLANILHA)
    print(f"{sum(len(l) for _, l in grupos)} tarefas pendentes, "
          f"{sum(aberto_md(i) for i in itens)} itens da auditoria em aberto; textos atualizados.")


if __name__ == "__main__":
    main()
