#!/usr/bin/env python3
"""Diz se já está na hora da manutenção: 5 PRs juntados no main desde a última rodada.

Os PRs da própria manutenção (ramo "claude/manutencao-...") marcam a rodada e não entram na
conta. A conta começa quando o último deles foi aberto, mesmo que ele não tenha sido juntado.
Com um PR de manutenção ainda aberto, espera: uma rodada de cada vez. Roteiro da rodada:
docs/manutencao.md.

Uso (precisa do gh com acesso ao repositório):
  python3 tools/manutencao/contar.py           # imprime RODAR, ESPERAR ou ABERTO e a lista
  python3 tools/manutencao/contar.py --teste   # confere a conta sem usar a rede
"""
import json
import subprocess
import sys

REPO = "kalvinviana/kv-stage"
RAMO = "claude/manutencao-"
A_CADA = 5


def decidir(prs):
    """prs: dicts com number, title, ramo, base, state, created_at e merged_at (datas ISO, UTC)."""
    rodadas = [p for p in prs if p["ramo"].startswith(RAMO)]
    ultima = max(rodadas, key=lambda p: p["created_at"], default=None)
    desde = ultima["created_at"] if ultima else ""
    novos = sorted((p for p in prs if p["merged_at"] and p["merged_at"] > desde
                    and p["base"] == "main" and not p["ramo"].startswith(RAMO)),
                   key=lambda p: p["merged_at"])
    if any(p["state"] == "open" for p in rodadas):
        return "ABERTO", ultima, novos
    return ("RODAR" if len(novos) >= A_CADA else "ESPERAR"), ultima, novos


def buscar():
    prs, pagina = [], 1
    while True:
        saida = subprocess.run(
            ["gh", "api", f"repos/{REPO}/pulls?state=all&per_page=100&page={pagina}"],
            check=True, capture_output=True, text=True, timeout=60).stdout
        lote = json.loads(saida)
        prs += [dict(number=p["number"], title=p["title"], ramo=p["head"]["ref"],
                     base=p["base"]["ref"], state=p["state"], created_at=p["created_at"],
                     merged_at=p["merged_at"]) for p in lote]
        if len(lote) < 100:
            return prs
        pagina += 1


def teste():
    def pr(n, ramo, criado, juntado=None, state="closed", base="main"):
        return dict(number=n, title=f"t{n}", ramo=ramo, base=base, state=state,
                    created_at=criado, merged_at=juntado)
    normais = [pr(n, f"claude/x{n}", "2026-01-01", f"2026-02-0{n}") for n in range(1, 6)]
    assert decidir(normais)[0] == "RODAR"
    assert decidir(normais[:4])[0] == "ESPERAR"
    # PR fechado sem juntar, ou juntado em outro ramo, não conta
    assert decidir(normais[:4] + [pr(9, "claude/y", "2026-01-01")])[0] == "ESPERAR"
    assert decidir(normais[:4] + [pr(9, "claude/y", "2026-01-01", "2026-02-05", base="claude/z")])[0] == "ESPERAR"
    # a manutenção zera a conta e ela mesma não conta
    m = pr(6, RAMO + "1", "2026-02-03T12", "2026-02-09")
    assert [p["number"] for p in decidir(normais + [m])[2]] == [4, 5]
    # com a manutenção aberta não começa outra, nem se ela estiver em cima de outro ramo
    aberta = pr(6, RAMO + "1", "2026-01-15", state="open", base="claude/z")
    assert decidir(normais + [aberta])[0] == "ABERTO"
    # manutenção recusada (fechada sem juntar) também marca a rodada
    assert decidir(normais + [pr(6, RAMO + "1", "2026-02-06")])[0] == "ESPERAR"
    print("conta certa")


def main():
    if "--teste" in sys.argv[1:]:
        return teste()
    estado, ultima, novos = decidir(buscar())
    print(f"{estado}: {len(novos)} de {A_CADA} PRs juntados desde a última manutenção "
          f"({'PR #%d' % ultima['number'] if ultima else 'nenhuma ainda'})")
    for p in novos[-30:]:
        print(f"  #{p['number']} {p['title']}")


if __name__ == "__main__":
    main()
