"""Mede os parciais do órgão de tubos (VSCO 2 CE, CC0) e grava src/tubo_data.bin.
Uso: python3 tubo_analise.py <pasta do VSCO 2 CE com os .sfz>
Formato: 2 registros (0 suave, 1 cheio) x 21 notas (MIDI 36, 39 .. 96) x 24 parciais, f32, RMS 1."""
import re, sys, numpy as np, soundfile as sf
R = sys.argv[1].rstrip('/') + '/'
T = np.zeros((2, 21, 24), 'f4')
for j, L in enumerate(('Quiet', 'Loud')):
    for r in re.split('<region>', open(R + f'Organ{L}.sfz', encoding='latin1').read())[1:]:
        s = re.search(r'sample=(.*?\.wav)', r)[1].strip().split('\\')[-1]
        k = int(re.search(r'pitch_keycenter=(\d+)', r)[1])
        x, fs = sf.read(R + f'Keys/Organ/{L}/' + s)
        N = 1 << 19
        p = 0
        for c in range(2):  # energia dos dois microfones: menos buracos da sala
            y = x[:, c]
            e = np.sqrt(np.convolve(y**2, np.ones(441) / 441, 'same')); on = np.argmax(e > .05 * e.max())
            p = p + np.abs(np.fft.rfft(y[on + fs:on + 4 * fs] * np.hanning(3 * fs), N))**2
        f0 = 440 * 2**((k - 69) / 12)
        a, b = int(f0 * .97 * N / fs), int(f0 * 1.03 * N / fs)
        f = a + np.argmax(p[a:b])
        for n in range(1, 25):
            if n * f * 1.006 < len(p) - 2:
                T[j, (k - 36) // 3, n - 1] = p[int(n * f * .995):int(n * f * 1.005) + 2].max()
    # média com as notas vizinhas: tira os buracos da sala, guarda o registro
    P = T[j].copy()
    for i in range(21):
        w = [(P[q], g) for q, g in ((i - 1, .5), (i, 1), (i + 1, .5)) if 0 <= q < 21]
        T[j, i] = sum(a * g for a, g in w) / sum(g for _, g in w)
T = np.sqrt(T)
T /= np.sqrt((T**2).sum(2, keepdims=True) / 2)
T.astype('<f4').tofile('src/tubo_data.bin')
print(T.shape, np.round(T[:, 8, :8], 2))
