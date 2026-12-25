"""Mede as gravações do Rhodes Mark I (jRhodes3d, Jeff Learman, CC-BY 4.0), do Wurlitzer EP200 e do
Hohner Pianet T (Greg Sullivan, CC-BY 3.0) e gera src/rhodes_data.bin, src/wurli_data.bin e
src/pianet_data.bin, no mesmo formato e com
a mesma análise do CP-80 (cp_analise.py). Quem toca é o src/cp.rs.

O que muda em relação ao CP: o resto do ataque é mais longo, porque o "sino" da haste do Rhodes não é
harmônico e fica nele; e o volume de cada gravação é igualado (as gravações do Rhodes foram feitas com
volume parecido em todas as forças), para a força da nota mandar no volume.

Uso: python3 ep_analise.py rhodes <pasta jRhodes3d-mono>
     python3 ep_analise.py wurli  <pasta "Wurlitzer EP200/Samples">     (precisa de ffmpeg e numpy)
     python3 ep_analise.py pianet <pasta "Pianet T/Samples">
Fontes: https://github.com/sfzinstruments/jlearman.jRhodes3d
        https://github.com/sfzinstruments/GregSullivan.E-Pianos
"""
import multiprocessing, os, re, struct, sys
import numpy as np
import cp_analise as cp

NOTA = {n: i for i, n in enumerate(["c", "db", "d", "eb", "e", "f", "gb", "g", "ab", "a", "bb", "b"])}


def lista(tipo, pasta):
    for nome in sorted(os.listdir(pasta)):
        if tipo == "rhodes":
            m = re.match(r"A_(\d+)__\w+_(\d)\.flac$", nome)
            if m:  # _5 é a mais fraca, _1 a mais forte
                yield os.path.join(pasta, nome), int(m[1]), 5 - int(m[2])
        elif tipo == "pianet":
            m = re.match(r"(\d+)_[A-G]#?\d_(P|FF)\.flac$", nome)
            if m:  # P é a fraca, FF a forte (as de soltura ficam de fora)
                yield os.path.join(pasta, nome), int(m[1]), ["P", "FF"].index(m[2])
        else:
            m = re.match(r"([a-g]b?)(\d)(pp|mp|f|ff)\.flac$", nome)
            if m:
                yield os.path.join(pasta, nome), 12 * (int(m[2]) + 1) + NOTA[m[1]], ["pp", "mp", "f", "ff"].index(m[3])


def um(a):
    arq, key, layer = a
    f0, B, comps, res, err, env = cp.analyse(arq, key)
    x = cp.load(arq)
    pico = np.abs(x).max()
    i = int(np.argmax(np.abs(x) > pico * 0.05))
    rms = np.sqrt(np.mean(x[i:i + int(0.4 * cp.SR)] ** 2))
    return key, layer, -20 * np.log10(rms / 0.1), f0, B, comps, res, err, env, os.path.basename(arq), i


def main():
    tipo, pasta = sys.argv[1:3]
    cp.RES_MS = {"rhodes": 450, "pianet": 250}.get(tipo, 300)
    with multiprocessing.Pool() as p:
        out = p.map(um, list(lista(tipo, pasta)), chunksize=1)
    out.sort(key=lambda o: (o[0], o[1]))
    aqui = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(aqui, "src", tipo + "_data.bin"), "wb") as f:
        f.write(b"KVCP" + struct.pack("<II", 3, len(out)))
        for key, layer, vdb, f0, B, comps, res, err, env, nome, ini in out:
            nominal = 440 * 2 ** ((key - 69) / 12)
            print(f"{nome:18} tecla {key:3} força {layer} f0 {1200 * np.log2(f0 / nominal):+6.1f} cents  B {B:.1e} comp {len(comps):3} resto {err:6.1f} dB envelope ±{env:4.1f} dB ganho {vdb:5.1f} início {ini}")
            comps = sorted(comps, key=lambda c: -c[1])[:96]
            scale = max(np.abs(res).max(), 1e-9) / 32767
            f.write(struct.pack("<BBfffHHf", key, layer, vdb, f0, B, len(comps), len(res), scale))
            for c in comps:
                f.write(struct.pack("<5f", *c))
            f.write(np.round(res / scale).astype("<i2").tobytes())


if __name__ == "__main__":
    main()
