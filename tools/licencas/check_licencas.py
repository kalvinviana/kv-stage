"""Confere as licenças das dependências Rust (cargo metadata) contra uma lista de permitidas.

Uso: python tools/licencas/check_licencas.py tools/kv-nord tools/kv-biblioteca
Falha se alguma dependência tiver licença fora da lista ou sem licença declarada.
As licenças permitidas são as permissivas (não obrigam a abrir o código do KV Stage).
"""
import json
import re
import subprocess
import sys

PERMITIDAS = {"MIT", "Apache-2.0", "Unlicense", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unicode-3.0", "Unicode-DFS-2016", "0BSD", "CC0-1.0", "BSL-1.0"}


def aceita(expr):
    """Avalia uma expressão SPDX simples (AND, OR, parênteses, '/' antigo = OR)."""
    toks = re.findall(r"\(|\)|AND|OR|[A-Za-z0-9.\-+]+", expr.replace("/", " OR "))
    pos = 0

    def termo():
        nonlocal pos
        t = toks[pos]
        pos += 1
        if t == "(":
            v = ou()
            pos += 1  # ")"
            return v
        return t in PERMITIDAS

    def e():
        nonlocal pos
        v = termo()
        while pos < len(toks) and toks[pos] == "AND":
            pos += 1
            v = termo() and v
        return v

    def ou():
        nonlocal pos
        v = e()
        while pos < len(toks) and toks[pos] == "OR":
            pos += 1
            v = e() or v
        return v

    return ou()


def main(pastas):
    ruins = []
    total = 0
    for pasta in pastas:
        meta = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked"], cwd=pasta))
        locais = set(meta["workspace_members"])
        for p in meta["packages"]:
            if p["id"] in locais:
                continue
            total += 1
            lic = p.get("license")
            if not lic or not aceita(lic):
                ruins.append(f"{pasta}: {p['name']} {p['version']}: {lic or 'sem licença declarada'}")
    for r in ruins:
        print("NÃO PERMITIDA:", r)
    print(f"{total} dependências conferidas, {len(ruins)} fora da lista")
    return 1 if ruins else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
