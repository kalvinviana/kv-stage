"""Mede as gravações do Salamander Grand Piano V3 (Yamaha C5, Alexander Holm, CC-BY 3.0) e gera
src/cauda_data.bin, no mesmo formato e com a mesma análise do CP-80 (cp_analise.py). Quem toca é o
src/cp.rs (PIANO > MODELO CAUDA e ARMÁRIO; o armário sai destas medidas com a física de um piano
vertical calculada no próprio cp.rs).

O que muda em relação aos pianos elétricos:
- as gravações começam com um trecho de silêncio (o "offset" do SFZ original): ele é cortado antes
  da medida, senão o piano ficaria atrasado;
- mais parciais por nota (o grave de um piano acústico tem dezenas de parciais fortes);
- quatro das 16 forças gravadas (v2, v7, v11, v15), com o volume igualado como no Rhodes: a força
  da nota manda no volume e o brilho sai da camada.

Uso: OMP_NUM_THREADS=1 python3 piano_analise.py <pasta com Samples/*.flac>   (precisa de ffmpeg e numpy)
Fonte: https://github.com/sfzinstruments/SalamanderGrandPiano
"""
import multiprocessing, os, re, struct, sys
import numpy as np
import cp_analise as cp

NOTA = {"C": 0, "C#": 1, "D": 2, "D#": 3, "E": 4, "F": 5, "F#": 6, "G": 7, "G#": 8, "A": 9, "A#": 10, "B": 11}
CAMADAS = {2: 0, 7: 1, 11: 2, 15: 3}
_load = cp.load


def load_cortado(path):
    """A gravação a partir do ataque (2 ms antes de passar de 1% do pico)."""
    x = _load(path)
    pico = np.abs(x).max()
    i = int(np.argmax(np.abs(x) > pico * 0.01))
    return x[max(0, i - int(0.002 * cp.SR)):]


def lista(pasta):
    for nome in sorted(os.listdir(pasta)):
        m = re.match(r"([A-G]#?)(\d)v(\d+)\.flac$", nome)
        if m and int(m[3]) in CAMADAS:
            yield os.path.join(pasta, nome), 12 * (int(m[2]) + 1) + NOTA[m[1]], CAMADAS[int(m[3])]


_fit = cp.fit_partials
FORCA_B = {}  # arquivo -> B tirado da curva das teclas vizinhas (quando a regressão da nota errou)


def fit_b_fixo(B):
    """Como cp.fit_partials, mas com B fixo: só acha o f0 (picos na série f_n = n·f0·√(1+B·n²))."""
    def fit(x, f_nom):
        _f0, _B, spec, df = _fit(x, f_nom)
        f0 = f_nom
        for _ in range(4):
            ys, ws = [], []
            for n in range(1, cp.MAX_PART + 1):
                fe = n * f0 * np.sqrt(1 + B * n * n)
                if fe > cp.FMAX:
                    break
                f, m = cp.peak_near(spec, df, fe, min(0.25 * f0, 40 + 0.02 * fe))
                if f is not None:
                    ys.append((f / n) ** 2 / (1 + B * n * n)); ws.append(m)
            ys, ws = np.array(ys), np.array(ws)
            keep = ws > ws.max() * 1e-2
            f0 = float(np.sqrt(np.average(ys[keep], weights=ws[keep])))
        return f0, B, spec, df
    return fit


def afina(f0, B, comps):
    """Deixa a fundamental do som exatamente na razão 1 (a afinação esticada é calculada no
    cp.rs): o f0 estimado a partir dos parciais mais fortes até o 8º, pela série n·√(1+B·n²)."""
    ests, ws = [], []
    for r, amp, _t, _ph, n in comps:
        if n <= 8:
            ests.append(r / (n * np.sqrt(1 + B * n * n))); ws.append(amp)
    if not ests:
        return f0, comps
    o = np.argsort(ests)
    c = np.cumsum(np.array(ws)[o])
    k = float(np.array(ests)[o][np.searchsorted(c, c[-1] / 2)])
    return f0 * k, [[r / k, amp, t, ph, n] for r, amp, t, ph, n in comps]


def um(a):
    arq, key, layer = a
    # o agudo de cima quase só tem ataque e poucos parciais: guarda mais da gravação
    cp.RES_MS = 800 if key >= 96 else 250
    cp.fit_partials = fit_b_fixo(FORCA_B[arq]) if arq in FORCA_B else _fit
    f0, B, comps, res, err, env = cp.analyse(arq, key)
    f0, comps = afina(f0, B, comps)
    x = cp.load(arq)
    rms = np.sqrt(np.mean(x[: int(0.4 * cp.SR)] ** 2))
    return key, layer, -20 * np.log10(rms / 0.1), f0, B, comps, res, err, env, os.path.basename(arq)


def prepara():
    cp.load = load_cortado
    cp.RES_MS = 250
    cp.MAX_PART = 80


def prepara_com(forca):
    prepara()
    FORCA_B.update(forca)


def curva_b(out):
    """B de cada tecla pela mediana das forças, depois alisado entre teclas vizinhas (log B
    cresce quase em reta com a tecla)."""
    por = {}
    for o in out:
        por.setdefault(o[0], []).append(o[4])
    ks = sorted(por)
    med = np.array([np.log(np.median(por[k])) for k in ks])
    lis = [float(np.median(med[max(0, i - 2):i + 3])) for i in range(len(ks))]
    return {k: float(np.exp(v)) for k, v in zip(ks, lis)}


def main():
    pasta = sys.argv[1]
    prepara()
    tarefas = list(lista(os.path.join(pasta, "Samples")))
    with multiprocessing.Pool(initializer=prepara) as p:
        out = p.map(um, tarefas, chunksize=1)
        # 2ª passada: as notas em que a regressão errou o B (longe da curva das vizinhas) são
        # medidas de novo com o B da curva
        curva = curva_b(out)
        refazer = {t[0]: curva[t[1]] for t, o in zip(tarefas, out) if abs(np.log(o[4] / curva[t[1]])) > np.log(1.6)}
        for arq, b in refazer.items():
            print(f"refazendo {os.path.basename(arq)} com B {b:.1e}")
        FORCA_B.update(refazer)
        p2 = multiprocessing.Pool(initializer=prepara_com, initargs=(refazer,))
        novos = dict(zip(refazer, p2.map(um, [t for t in tarefas if t[0] in refazer], chunksize=1)))
        p2.close()
        out = [novos.get(t[0], o) for t, o in zip(tarefas, out)]
    out.sort(key=lambda o: (o[0], o[1]))
    aqui = os.path.dirname(os.path.abspath(__file__))
    with open(os.path.join(aqui, "src", "cauda_data.bin"), "wb") as f:
        f.write(b"KVCP" + struct.pack("<II", 3, len(out)))
        for key, layer, vdb, f0, B, comps, res, err, env, nome in out:
            nominal = 440 * 2 ** ((key - 69) / 12)
            print(f"{nome:12} tecla {key:3} força {layer} f0 {1200 * np.log2(f0 / nominal):+6.1f} cents  B {B:.1e} comp {len(comps):3} resto {err:6.1f} dB envelope ±{env:4.1f} dB ganho {vdb:5.1f}")
            comps = sorted(comps, key=lambda c: -c[1])[:96]
            scale = max(np.abs(res).max(), 1e-9) / 32767
            f.write(struct.pack("<BBfffHHf", key, layer, vdb, f0, B, len(comps), len(res), scale))
            for c in comps:
                f.write(struct.pack("<5f", *c))
            f.write(np.round(res / scale).astype("<i2").tobytes())


if __name__ == "__main__":
    main()
