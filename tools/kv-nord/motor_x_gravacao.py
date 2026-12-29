"""Compara o Clavinet do KV com uma gravação de um Hohner D6 (medidas de docs/realismo.md).

A gravação é a "Lith's Realistic Clavinet" (Lithalean/Mike77154, CC BY 3.0), lida do banco que o
ToneWerk montou com ela: 73 teclas, 80 a 320 ms de som gravado por tecla e a queda de cada parcial.
O banco não entra no repositório. Para baixar:
  git clone --depth 1 https://github.com/Michi71/ToneWerk
  python3 motor_x_gravacao.py ToneWerk/engine/hybrid/banks/clav.bank [pasta do kv-notas]
Precisa de numpy e de `cargo build --release --bin kv-notas`.
"""
import struct, subprocess, sys, tempfile
import numpy as np

TERCOS = [31.5 * 2 ** (i / 3) for i in range(28)]
NOTAS = sorted(list(range(28, 95, 6)) + [31, 43, 55, 67, 79])


def banco(caminho):
    """Tecla -> f0, som gravado na força 106, frequência (Hz), queda (1/s) e nível de cada parcial."""
    d = open(caminho, "rb").read()
    u = lambda o: struct.unpack_from("<I", d, o)[0]
    primeira, ultima, camadas, forcas = u(20), u(24), u(28), u(44)
    o_tecla, o_polo, o_estado, o_som = (u(112 + 4 * i) for i in range(4))
    r, pos = {}, 0
    for i in range(ultima - primeira + 1):
        b = o_tecla + 64 * i
        modos, f0 = struct.unpack_from("<H", d, b)[0], struct.unpack_from("<f", d, b + 4)[0]
        n = u(b + 60)
        polo = np.frombuffer(d, "<f8", 96, o_polo + 768 * i).reshape(48, 2)[:modos]
        z = np.frombuffer(d, "<f4", forcas * 96, o_estado + 384 * forcas * i).reshape(forcas, 48, 2)[2, :modos]
        som = np.frombuffer(d, "<i2", camadas * n, o_som + 2 * pos).reshape(camadas, n)[2].astype(float)
        pos += camadas * n
        r[primeira + i] = (f0, som, polo[:, 1] / 2 / np.pi, polo[:, 0], np.hypot(z[:, 0], z[:, 1]))
    return r


def tercos(x, sr):
    e = np.abs(x)
    i = np.argmax(e > 0.05 * e[: int(0.09 * sr)].max())
    x = x[i + int(0.005 * sr) : i + int(0.075 * sr)]
    p = np.abs(np.fft.rfft(x * np.hanning(len(x)), 1 << 16)) ** 2
    f = np.fft.rfftfreq(1 << 16, 1 / sr)
    return 10 * np.log10(np.array([p[(f >= c * 2 ** (-1 / 6)) & (f < c * 2 ** (1 / 6))].sum() for c in TERCOS]) + 1e-12)


def main():
    real = banco(sys.argv[1])
    programa = (sys.argv[2] if len(sys.argv) > 2 else "target/release") + "/kv-notas"
    dif = []
    with tempfile.TemporaryDirectory() as t:
        subprocess.run([programa, t, "clav", "2", ",".join(map(str, NOTAS)), "106"], check=True)
        for k in NOTAS:
            f0, som, *_ = real[k]
            a, b = tercos(som, 44100), tercos(np.fromfile(f"{t}/clav_{k}_106.f32", "<f4"), 48000)
            vale = np.array([f0 * 0.8 < c < 9000 for c in TERCOS]) & (a > a.max() - 35)
            peso = 10 ** (a / 20) * vale
            d = np.clip(b - a - ((b - a) * peso).sum() / peso.sum(), -30, 30)
            dif.append(np.where(vale, d, np.nan))
    dif = np.array(dif)
    print(f"diferença de timbre (terços de oitava): {np.sqrt(np.nanmean(dif**2)):.1f} dB")
    print("por tecla:", " ".join(f"{k}:{np.sqrt(np.nanmean(x**2)):.1f}" for k, x in zip(NOTAS, dif)))


if __name__ == "__main__":
    main()
