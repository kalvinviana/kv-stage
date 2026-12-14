"""Mede as gravações do Yamaha CP-80 (Greg Sullivan, CC-BY 3.0) e gera src/cp80_data.bin,
os dados que o modelo do CP-70/CP-80 (src/cp.rs) usa.

Para cada nota e força gravada:
- frequência e inarmonicidade de cada parcial (corda dura: f_n = n·f0·√(1+B·n²));
- cada parcial vira até 3 componentes (matrix pencil no envelope complexo): frequência,
  amplitude, fase e decaimento de cada um. Juntos dão o batimento das duas cordas e o
  decaimento em dois tempos (som "pronto" e cauda) do jeito que estão na gravação;
- o "resto" do ataque (gravação menos os parciais nos primeiros ~90 ms): batida do martelo,
  ruído da mecânica e o transiente do piezo. É ele que tira o som "sintético".

Uso: python3 cp_analise.py <pasta CP80 com CP80.sfz e Samples/*.flac>   (precisa de ffmpeg e numpy)
Fonte: https://github.com/sfzinstruments/GregSullivan.E-Pianos
"""
import os, re, struct, subprocess, sys
import numpy as np

SR = 48_000
RES_MS = 250         # duração do resto do ataque guardado
MAX_PART = 64
FMAX = 12_000.0
LAYERS = {"PP": 0, "MP": 1, "F": 2, "FF": 3}


def load(path):
    raw = subprocess.run(["ffmpeg", "-loglevel", "error", "-i", path, "-ac", "1", "-ar", str(SR), "-f", "f32le", "-"],
                         check=True, capture_output=True).stdout
    return np.frombuffer(raw, dtype=np.float32).astype(np.float64)


def sfz_volumes(sfz):
    vol = {}
    for line in open(sfz):
        m = re.search(r"volume=(-?[\d.]+) sample=([\w#-]+)\.", line)
        if m:
            vol[m.group(2)] = float(m.group(1))
    return vol


def peak_near(spec, df, f, width):
    lo, hi = int(max(1, (f - width) / df)), int((f + width) / df) + 1
    if hi >= len(spec) or lo >= hi:
        return None, 0.0
    i = lo + int(np.argmax(spec[lo:hi]))
    if 0 < i < len(spec) - 1:  # interpolação parabólica (em dB)
        a, b, c = np.log(spec[i - 1] + 1e-12), np.log(spec[i] + 1e-12), np.log(spec[i + 1] + 1e-12)
        d = 0.5 * (a - c) / (a - 2 * b + c) if (a - 2 * b + c) != 0 else 0.0
        return (i + d) * df, spec[i]
    return i * df, spec[i]


def fit_partials(x, f_nom):
    """Acha f0 e B a partir dos picos do espectro (janela longa depois do ataque)."""
    a, b = int(0.05 * SR), int(min(len(x), 1.55 * SR))
    seg = x[a:b] * np.hanning(b - a)
    nfft = 1 << int(np.ceil(np.log2(len(seg) * 4)))
    spec = np.abs(np.fft.rfft(seg, nfft))
    df = SR / nfft
    f0, B = f_nom, 1e-4
    for _ in range(3):
        ns, fs, ws = [], [], []
        for n in range(1, MAX_PART + 1):
            fe = n * f0 * np.sqrt(1 + B * n * n)
            if fe > FMAX:
                break
            f, m = peak_near(spec, df, fe, min(0.25 * f0, 40 + 0.02 * fe))
            if f is None:
                continue
            ns.append(n); fs.append(f); ws.append(m)
        ns, fs, ws = np.array(ns, float), np.array(fs), np.array(ws)
        keep = ws > ws.max() * 1e-3
        ns, fs = ns[keep], fs[keep]
        # (f_n/n)² = f0² + f0²·B·n²  -> regressão linear em n²
        y = (fs / ns) ** 2
        A = np.vstack([np.ones_like(ns), ns ** 2]).T
        c, *_ = np.linalg.lstsq(A, y, rcond=None)
        f0 = np.sqrt(max(c[0], 1.0))
        B = float(np.clip(c[1] / c[0], 0.0, 0.02))
    return f0, B, spec, df


def envelope(x, f, f0, hop):
    """Envelope complexo do parcial em f (heteródino + média móvel), uma amostra a cada `hop`."""
    t = np.arange(len(x)) / SR
    z = x * np.exp(-2j * np.pi * f * t)
    L = int(np.clip(round(2 * SR / f0), SR * 0.02, SR * 0.06))
    c = np.concatenate([[0], np.cumsum(z)])
    idx = np.arange(0, len(x), hop)
    lo = np.clip(idx - L // 2, 0, len(x))
    hi = np.clip(idx - L // 2 + L, 0, len(x))
    return (c[hi] - c[lo]) / np.maximum(hi - lo, 1) * 2.0


def pencil(y, dt, order):
    """Matrix pencil: y[k] ≈ Σ c_i·z_i^k. Devolve [(c_i, s_i)] com z_i = exp(s_i·dt)."""
    N = len(y)
    L = N // 3
    Y = np.array([y[i:i + L + 1] for i in range(N - L)])
    U, S, Vh = np.linalg.svd(Y, full_matrices=False)
    V = Vh[:order].T
    V1, V2 = V[:-1], V[1:]
    z = np.linalg.eigvals(np.linalg.pinv(V1) @ V2)
    s = np.log(z) / dt
    # não deixa crescer nem fugir da faixa do parcial (batimento até ~6 Hz)
    s = np.clip(s.real, -50, -0.05) + 1j * np.clip(s.imag, -2 * np.pi * 6, 2 * np.pi * 6)
    Z = np.exp(np.outer(np.arange(N) * dt, s))
    c, *_ = np.linalg.lstsq(Z, y, rcond=None)
    return list(zip(c, s))


def analyse(path, key):
    x = load(path)
    x = x[: int(9 * SR)]
    f_nom = 440.0 * 2 ** ((key - 69) / 12)
    f0, B, spec, df = fit_partials(x, f_nom)
    if abs(f0 / f_nom - 1) > 0.03:
        # agudo extremo: poucos parciais, a regressão erra; parte do pico perto da nota
        f0 = peak_near(spec, df, f_nom, 0.04 * f_nom)[0] or f_nom
        B = 4e-3
    hop = SR // 200
    dt0 = hop / SR
    t_start = 0.03
    comps = []
    top = 0.0
    # ruído de fundo da gravação: entre os parciais, no fim do arquivo
    fl = []
    for n in range(1, 9):
        fm = (n + 0.5) * f0
        if fm < FMAX:
            m = np.abs(envelope(x, fm, f0, hop))
            fl.append(np.median(m[-max(10, len(m) // 8):]))
    noise = float(np.median(fl)) if fl else 1e-6
    for n in range(1, MAX_PART + 1):
        f = n * f0 * np.sqrt(1 + B * n * n)
        if f > FMAX:
            break
        env = envelope(x, f, f0, hop)
        k0 = int(round(t_start / dt0))
        mag = np.abs(env)
        if mag[k0:].max() < 1e-7:
            continue
        # trecho útil: até cair perto do ruído (mín. 0,4 s)
        ok = np.where(mag > noise * 4)[0]
        k1 = max(k0 + 40, ok[-1] if len(ok) else k0 + 40)
        # no máximo ~300 pontos no ajuste (os parciais longos usam passo maior)
        q = max(1, int(np.ceil((k1 - k0) / 300)))
        y = env[k0:k1:q]
        dt = q * dt0
        t_max = max(4.0 * (k1 - k0) * dt0, 0.5)
        # ordem: a menor que chega perto do melhor ajuste; descarta ajustes mal condicionados
        # (componentes enormes que se cancelam soam errado fora do trecho medido)
        fits = []
        ymax = np.abs(y).max()
        for order in (1, 2, 3, 4):
            if len(y) < 3 * order + 6:
                continue
            cs = pencil(y, dt, order)
            if order > 1 and max(abs(c[0]) for c in cs) > 3.0 * ymax:
                continue
            Z = np.exp(np.outer(np.arange(len(y)) * dt, [c[1] for c in cs]))
            err = np.sum(np.abs(Z @ np.array([c[0] for c in cs]) - y) ** 2) / np.sum(np.abs(y) ** 2)
            fits.append((err, order, cs))
        if not fits:
            continue
        emin = min(f[0] for f in fits)
        best = min((f for f in fits if f[0] <= emin * 1.3 + 1e-4), key=lambda f: f[1])
        for c, sv in best[2]:
            # leva para t = 0 (o envelope começa em t_start) e vira componente real
            a = c * np.exp(-sv * k0 * dt0)
            amp = abs(a)
            if amp < 1e-6:
                continue
            fc = f + sv.imag / (2 * np.pi)
            t60 = 6.907755 / max(-sv.real, 0.05)
            comps.append([fc / f0, amp, min(t60, t_max, 60.0), float(np.angle(a)), float(n)])
            top = max(top, amp)
    comps = [c for c in comps if c[1] > top * 10 ** (-70 / 20)]
    # resto do ataque: gravação menos a soma dos componentes
    n_res = int(RES_MS / 1000 * SR)
    ts = np.arange(n_res) / SR
    def synth(t):
        y = np.zeros(len(t))
        for r, amp, t60, ph, _n in comps:
            y += amp * 10 ** (-3 * t / t60) * np.cos(2 * np.pi * r * f0 * t + ph)
        return y
    seg = x[:n_res]
    res = seg - synth(ts)
    nf = int(0.025 * SR)
    res[-nf:] *= 0.5 * (1 + np.cos(np.linspace(0, np.pi, nf)))
    err_db = 10 * np.log10(np.mean(res ** 2) / np.mean(seg ** 2) + 1e-12)
    # conferência: a cauda (0,1 a 2 s) resintetizada contra a gravação, amostra a amostra
    a, b = int(0.1 * SR), int(min(len(x), 2.0 * SR))
    tb = np.arange(a, b) / SR
    yb = synth(tb)
    # e o que o ouvido percebe: envelope dos 8 primeiros parciais (0,05 a 4 s), diferença média em dB
    tl = np.arange(int(min(len(x), 4 * SR))) / SR
    yl = synth(tl)
    dd, ww = 0.0, 0.0
    for n in range(1, 9):
        f = n * f0 * np.sqrt(1 + B * n * n)
        if f > FMAX:
            break
        er = np.abs(envelope(x[:len(tl)], f, f0, SR // 50))[3:]
        es = np.abs(envelope(yl, f, f0, SR // 50))[3:]
        w = er / er.max()
        m = er > er.max() * 0.01
        dd += np.sum(np.abs(20 * np.log10((es[m] + 1e-9) / er[m])) * w[m]) * er.max()
        ww += np.sum(w[m]) * er.max()
    env_db = dd / max(ww, 1e-12)
    return f0, B, comps, res, err_db, env_db


def main():
    folder = sys.argv[1]
    vol = sfz_volumes(os.path.join(folder, "CP80.sfz"))
    out = []
    for name in sorted(os.listdir(os.path.join(folder, "Samples"))):
        m = re.match(r"(\d+)-[A-G]#?\d-(PP|MP|F|FF)\.flac", name)
        if not m:
            continue
        key, layer = int(m.group(1)), LAYERS[m.group(2)]
        f0, B, comps, res, err_db, tail_db = analyse(os.path.join(folder, "Samples", name), key)
        stem = name[:-5]
        out.append((key, layer, vol.get(stem, 0.0), f0, B, comps, res))
        print(f"{name:20} f0 {f0:8.2f} (nominal {440 * 2 ** ((key - 69) / 12):8.2f}) B {B:.2e} componentes {len(comps):3}  resto do ataque {err_db:6.1f} dB  envelope ±{tail_db:4.1f} dB", flush=True)
    with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "src", "cp80_data.bin"), "wb") as f:
        f.write(b"KVCP")
        f.write(struct.pack("<II", 3, len(out)))
        for key, layer, vdb, f0, B, comps, res in out:
            scale = max(np.abs(res).max(), 1e-9) / 32767
            f.write(struct.pack("<BBfffHHf", key, layer, vdb, f0, B, len(comps), len(res), scale))
            for c in comps:  # razão da frequência, amplitude, T60 (s), fase (cosseno em t = 0), nº do parcial
                f.write(struct.pack("<5f", *c))
            f.write(np.round(res / scale).astype("<i2").tobytes())


if __name__ == "__main__":
    main()
