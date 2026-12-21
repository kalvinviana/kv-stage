#!/usr/bin/env python3
"""Ressíntese do KV Stage: análise offline de gravações -> src/ressintese_data.bin.

Cada som vira algumas zonas (uma nota gravada cada). Em cada zona, os 32 primeiros parciais:
  - razão de frequência medida (parcial / fundamental medida): guarda a inarmonicidade;
  - amplitude ao longo do tempo em 64 quadros (5 ms no ataque, espaçados até 10 s);
  - queda depois do último quadro (dB/s).
O motor (OscMode RESSÍNTESE) toca os parciais como osciladores senoidais, na altura da nota,
com 32 (ESTÚDIO), 16 (AO VIVO) ou 8 parciais.

Uso:
  python3 ressintese.py fabrica [pasta_cache]      baixa as gravações livres e gera o banco de fábrica
  python3 ressintese.py analisar saida.bin "Nome|nota midi|arquivo" ["Nome|nota|arquivo" ...]
     (zonas com o mesmo Nome formam um som; precisa de ffmpeg e numpy)

Fontes do banco de fábrica (licenças na pasta compat/ e em docs/ressintese.md):
  - Salamander Grand Piano V3, Alexander Holm, CC-BY 3.0
    https://github.com/sfzinstruments/SalamanderGrandPiano
  - Greg Sullivan's E-Pianos (Yamaha CP80, Hohner Pianet T, Wurlitzer EP200), CC-BY 3.0
    https://github.com/sfzinstruments/GregSullivan.E-Pianos
"""
import os
import re
import struct
import subprocess
import sys
import urllib.parse
import urllib.request

import numpy as np

SR = 48000
NP = 32  # parciais
NF = 64  # quadros
# tempos dos quadros (s): 16 a cada 4 ms, depois geométricos até 10 s
TIMES = [0.004 * i for i in range(16)] + [0.064 * (10.0 / 0.064) ** ((i - 16) / (NF - 17)) for i in range(16, NF)]
MAGIC = b"KVRS"
VERSAO = 1


def load(path):
    raw = subprocess.run(["ffmpeg", "-loglevel", "error", "-i", path, "-ac", "1", "-ar", str(SR), "-f", "f32le", "-"],
                         check=True, capture_output=True).stdout
    return np.frombuffer(raw, dtype=np.float32).astype(np.float64)


def midi_hz(m):
    return 440.0 * 2.0 ** ((m - 69) / 12.0)


def onset(x):
    """começo do som: primeira amostra acima de -40 dB do pico, menos 2 ms"""
    a = np.abs(x)
    i = int(np.argmax(a > a.max() * 0.01))
    return max(0, i - int(0.002 * SR))


def peak_hz(x, f_guess, rel=0.03):
    """pico do espectro perto de f_guess (janela de Hann, interpolação parabólica)"""
    n = len(x)
    nfft = 1 << int(np.ceil(np.log2(n * 4)))
    spec = np.abs(np.fft.rfft(x * np.hanning(n), nfft))
    lo = max(1, int(f_guess * (1 - rel) * nfft / SR))
    hi = min(len(spec) - 2, int(f_guess * (1 + rel) * nfft / SR) + 1)
    if hi <= lo:
        return f_guess, 0.0
    k = lo + int(np.argmax(spec[lo:hi]))
    a, b, c = np.log(spec[k - 1] + 1e-30), np.log(spec[k] + 1e-30), np.log(spec[k + 1] + 1e-30)
    d = 0.5 * (a - c) / (a - 2 * b + c) if (a - 2 * b + c) != 0 else 0.0
    return (k + d) * SR / nfft, spec[k]


def analisar_zona(path, nota):
    x = load(path)
    x = x[onset(x):]
    x = x / max(1e-9, np.abs(x).max())
    f_nom = midi_hz(nota)
    # trecho de análise das frequências: 50 ms a 1,05 s depois do ataque (ou o que houver)
    seg = x[int(0.05 * SR):int(1.05 * SR)]
    f1, _ = peak_hz(seg, f_nom, 0.04)
    # parciais: procura cada um perto da previsão com a inarmonicidade estimada até ali
    freqs = [f1]
    b_inh = 0.0
    for k in range(2, NP + 1):
        guess = k * f1 * np.sqrt(1 + b_inh * k * k)
        if guess > SR * 0.45:
            freqs.append(guess)
            continue
        fk, _ = peak_hz(seg, guess, min(0.03, 0.4 / k))
        freqs.append(fk)
        # B pela razão medida (piano: f_k = k f1 sqrt(1+B k^2)/sqrt(1+B)), média suave
        r = fk / (k * f1)
        bk = max(0.0, (r * r - 1) / (k * k - r * r)) if k * k > r * r else 0.0
        b_inh = 0.7 * b_inh + 0.3 * min(bk, 1e-3) if k > 2 else min(bk, 1e-3)
    freqs = np.array(freqs)
    ratios = freqs / f1
    # parcial que a busca não achou (mais de 5% fora do harmônico): fica no harmônico
    k_ = np.arange(1, NP + 1)
    ruim = np.abs(ratios / k_ - 1) > 0.05
    ratios[ruim] = k_[ruim]
    freqs = ratios * f1
    # amplitude de cada parcial: heterodino + média móvel de 2 períodos da fundamental
    n = len(x)
    t = np.arange(n) / SR
    win = max(int(round(2 * SR / f1)), int(0.005 * SR))
    ker = np.ones(win) / win
    amps = np.zeros((NF, NP))
    decay = np.zeros(NP)
    for k in range(NP):
        if freqs[k] > SR * 0.45:
            continue
        z = x * np.exp(-2j * np.pi * freqs[k] * t)
        env = 2 * np.abs(np.convolve(z, ker, mode="same"))
        for i, ti in enumerate(TIMES):
            j = int(ti * SR + win / 2)
            amps[i, k] = env[j] if j < n else 0.0
        # queda depois do último quadro que existe na gravação: inclinação dos últimos quadros
        last = [i for i, ti in enumerate(TIMES) if ti * SR + win < n]
        tail = last[-8:]
        if len(tail) >= 2:
            ys = 20 * np.log10(amps[tail, k] + 1e-9)
            ts = np.array([TIMES[i] for i in tail])
            slope = np.polyfit(ts, ys, 1)[0]
        else:
            slope = -60.0
        decay[k] = float(np.clip(slope, -200.0, 0.0))
        # quadros depois do fim da gravação: segue a queda
        if last:
            il = last[-1]
            for i in range(il + 1, NF):
                amps[i, k] = amps[il, k] * 10 ** (decay[k] * (TIMES[i] - TIMES[il]) / 20)
    db = 20 * np.log10(np.maximum(amps, 1e-7))
    q = np.clip(np.round(-db * 2), 0, 255).astype(np.uint8)  # 0,5 dB por passo, 0 = 0 dB
    return ratios.astype(np.float32), decay.astype(np.float32), q


def gravar(saida, sons):
    """sons: lista de (nome, [(nota, ratios, decay, q), ...])"""
    out = bytearray(MAGIC)
    out += struct.pack("<HHHH", VERSAO, len(sons), NP, NF)
    out += struct.pack(f"<{NF}f", *TIMES)
    for nome, zonas in sons:
        nb = nome.encode("utf-8")[:23]
        out += nb + b"\0" * (24 - len(nb))
        out += struct.pack("<H", len(zonas))
        for nota, ratios, decay, q in sorted(zonas, key=lambda z: z[0]):
            out += struct.pack("<H", nota)
            out += ratios.tobytes() + decay.tobytes() + q.tobytes()
    with open(saida, "wb") as f:
        f.write(out)
    print(f"{saida}: {len(sons)} sons, {sum(len(z) for _, z in sons)} zonas, {len(out)} bytes")


def analisar(saida, specs):
    sons = {}
    for s in specs:
        nome, nota, arq = s.split("|", 2)
        ratios, decay, q = analisar_zona(arq, int(nota))
        print(f"  {nome} {nota}: parcial 10 = {ratios[9]:.4f}  fundamental no 3º quadro {-int(q[2, 0]) / 2:.1f} dB")
        sons.setdefault(nome, []).append((int(nota), ratios, decay, q))
    gravar(saida, list(sons.items()))


# ------------------------------------------------------------------ banco de fábrica

NOMES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def nota_midi(nome):
    """'D#4', 'Db4', 'db4', 'a1' -> número MIDI (C4 = 60)"""
    m = re.fullmatch(r"([A-Ga-g])([#b]?)(-?\d)", nome)
    n = NOMES[m.group(1).upper()] + {"#": 1, "b": -1, "": 0}[m.group(2)]
    return n + 12 * (int(m.group(3)) + 1)


GITHUB = "https://raw.githubusercontent.com/sfzinstruments"
FABRICA = [
    # (nome, repositório, pasta, regex da amostra -> nota, notas desejadas)
    ("GRAND", "SalamanderGrandPiano", "Samples", r"([A-G]#?\d)v10\.flac", [36, 48, 60, 72, 84, 96]),
    ("CP-80", "GregSullivan.E-Pianos", "CP80/Samples", r"\d+-([A-G]#?\d)-MP\.flac", [34, 46, 60, 72, 84, 96]),
    ("WURLI", "GregSullivan.E-Pianos", "Wurlitzer EP200/Samples", r"([a-g]b?\d)mp\.flac", [33, 45, 57, 69, 81, 92]),
    ("PIANET", "GregSullivan.E-Pianos", "Pianet T/Samples", r"\d+_([A-G]#?\d)_FF\.flac", [33, 45, 57, 69, 81, 88]),
]
SFZ = {
    "CP80/Samples": "CP80/CP80.sfz",
    "Wurlitzer EP200/Samples": "Wurlitzer EP200/Wurlitzer EP200.sfz",
    "Pianet T/Samples": "Pianet T/Pianet T.sfz",
}


def baixar(url, dest):
    if not os.path.exists(dest):
        with urllib.request.urlopen(url) as r, open(dest, "wb") as f:
            f.write(r.read())
    return dest


def fabrica(cache):
    os.makedirs(cache, exist_ok=True)
    specs = []
    for nome, repo, pasta, rx, alvo in FABRICA:
        if pasta in SFZ:
            sfz = baixar(f"{GITHUB}/{repo}/master/{urllib.parse.quote(SFZ[pasta])}", os.path.join(cache, f"{nome}.sfz"))
            texto = open(sfz, encoding="utf-8", errors="replace").read().replace("$EXT", "flac")
            nomes = set(re.findall(r"sample=(\S+\.flac)", texto))
        else:
            # Salamander: o .sfz monta os nomes por include; as notas são A, C, D# e F# de A0 a C8
            nomes = {f"{n}{o}v10.flac" for o in range(0, 9) for n in ("C", "D#", "F#", "A")}
        amostras = {}
        for s in nomes:
            m = re.fullmatch(rx, os.path.basename(s))
            if m:
                amostras[nota_midi(m.group(1))] = os.path.basename(s)
        for a in alvo:
            nota = min(amostras, key=lambda m: abs(m - a))
            arq = amostras[nota]
            dest = os.path.join(cache, f"{nome}-{arq}")
            baixar(f"{GITHUB}/{repo}/master/{urllib.parse.quote(pasta + '/' + arq)}", dest)
            specs.append(f"{nome}|{nota}|{dest}")
    aqui = os.path.dirname(os.path.abspath(__file__))
    analisar(os.path.join(aqui, "src", "ressintese_data.bin"), specs)


if __name__ == "__main__":
    if len(sys.argv) >= 2 and sys.argv[1] == "fabrica":
        fabrica(sys.argv[2] if len(sys.argv) > 2 else "/tmp/kv-ressintese")
    elif len(sys.argv) >= 4 and sys.argv[1] == "analisar":
        analisar(sys.argv[2], sys.argv[3:])
    else:
        print(__doc__)
        sys.exit(1)
