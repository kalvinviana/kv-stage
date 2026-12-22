"""Uma frase por teclado, sem mais nada em volta. Uso: python3 solos.py <pasta de saída> (KV_BANDA_KV=outro kv-demos)"""
import sys
import musica
from musica import *
if os.environ.get('KV_BANDA_KV'): musica.KV = os.environ['KV_BANDA_KV']; musica.TMP = '/tmp/banda_antes/'; os.makedirs(musica.TMP, exist_ok=True)
def r(x): return np.random.default_rng(x)
def frase(bpm, pr, pad, v, mel='', vm=88, rola=.004, pedal=False, sus=0):
    g = r(11); b = Livre(bpm, 8, g); p = prog(pr); vz = conduz([c for _, _, c in p], 50, 67, 58); m = Mao(b, g)
    n_ = max(q for q, _, _ in p) // 16
    acomp(m, p, vz, pad, v, rola, 0, n_); m.bloco(n_ * 16, 14, vz[-1], v, .02)
    if mel:
        x = 0
        for l in mel.split('|'): m.frase(x, l, vm); x += 16
    if pedal: m.pedal([(q, q + d - .3) for q, d, _ in p])
    return m, b, b.t(n_ * 16 + 16) + 1.5
A = 'Am9 | D13 | Am9 | D13 | Am9'
S = {}
def clav():
    g = r(12); b = Livre(104, 8, g); m = Mao(b, g)
    a = 'A2/1> r/1 A3/1 G3/1< r/1 A2/1 C3/1 D3/1> r/1 A2/1< C4/1 A3/1 G3/1> E3/1 G3/1 r/1'; d = 'D3/1> r/1 D4/1 C4/1< r/1 D3/1 F3/1 F#3/1> r/1 D3/1< A3/1 C4/1 D4/1> C4/1 A3/1 G3/1'
    x = 0
    for l in (a, d, a, d, 'A2/3>'): m.frase(x, l, 96); x += 16
    for c, k in ((1, (60, 66)), (3, (60, 66, 69)), (2, (60, 64, 67))): m.bloco(c * 16 + 6, 1, k, 100); m.bloco(c * 16 + 14, 1.5, k, 88)
    return dict(sec='Piano', PianoModel=4, ClavTreble=1), m, b.t(80) + 1
def org(mod, bpm, pr, pad, mel, **k):
    m, b, D = frase(bpm, pr, pad, 90, mel, 95); return dict(sec='Organ', OrganModel=mod, **k), m, D
S['clavinet'] = clav
S['b3'] = lambda: org(0, 84, 'C9 | F13 | C9 | G9sus | C6', '0/15.5', 'r/4 G5/4 A5/4 C6/4|Eb6/6 D6/2 C6/4 A5/4|G5/2 A5/2 C6/8~ E6/4|D6/8 C6/4 A5/4|G5/14', Drawbar1=8, Drawbar2=8, Drawbar3=8, Drawbar4=4, PercOn=1, PercThird=1, PercFast=1, VibOn=1, VibType=5, RotaryOn=1, RotaryDrive=.1)
S['vox'] = lambda: org(1, 126, 'Am | G | F | E7b9 | Am', '0/1.5> 4/1.5 6/1.5< 8/1.5> 12/1.5 14/1.5<', 'A5/4 C6/4 B5/2 A5/2 E5/4|D6/6 B5/2 G5/8|A5/4 C6/4 F6/4 E6/4|E6/8 D6/4 B5/4|A5/12', Drawbar1=6, Drawbar2=8, Drawbar3=6, Drawbar4=5, RotaryOn=0, VibOn=0)
S['farfisa'] = lambda: org(2, 112, 'Dm7 | G | Dm7 | G | Dm7', '2/1.5 6/1.5> 10/1.5 14/1.5>', 'D5/4 F5/2 G5/2 A5/8|B5/6 A5/2 G5/8|A5/2 C6/2 D6/8 C6/4|B5/4 A5/4 G5/4 F5/4|D5/12', RotaryOn=0, VibOn=0)
S['tubos-flauta'] = lambda: org(3, 66, 'F | Dm | Bb | C | F', '0/15.8', 'A5/6 Bb5/2 C6/8|F5/6 G5/2 A5/8|D5/4 F5/4 A5/6 G5/2|Bb5/4 A5/4 G5/8|F5/15', RotaryOn=0, VibOn=0, Drawbar1=0, Drawbar2=0, Drawbar3=8, Drawbar4=5)
S['tubos-cheio'] = lambda: org(4, 60, 'Dm | Gm | A7 | Dm/F | D', '0/15.8', 'D5/2 E5/2 F5/2 G5/2 A5/4 D6/4|Bb5/2 A5/2 G5/2 F5/2 G5/8|C#6/4 A5/4 G5/2 F5/2 E5/4|F5/4 A5/4 D6/8|D6/15', RotaryOn=0, VibOn=0, Drawbar1=8, Drawbar2=0, Drawbar3=8, Drawbar4=6)
def pno(mod, bpm, pr, pad, mel, **k):
    m, b, D = frase(bpm, pr, pad, 72, mel, 88, .008, True); return dict(sec='Piano', PianoModel=mod, **k), m, D
S['rhodes'] = lambda: pno(1, 76, 'Fm9 | Bb13 | Ebmaj9 | Abmaj9 | Fm9', ['0/6 10/4<', '0/4 7/2< 10/5'], 'r/4 C5/2 Eb5/2 G5/6 F5/2|D5/3 C5/1 G4/4 r/4 F5/2 G5/2|Bb5/6 G5/2 F5/2 D5/2 Bb4/4|C5/4 Eb5/4 G5/8|G5/14')
S['wurlitzer'] = lambda: pno(3, 96, 'Gm7 | C9 | Gm7 | C9 | Gm7', ['0/2> 4/1.5< 6/2 10/1.5 12/3>', '2/2 6/2> 10/3'], 'r/4 D5/2 F5/2 G5/4 Bb5/4|A5/3 G5/1 E5/4 r/2 G5/2 Bb5/4|C6/4> Bb5/2 G5/2 F5/4 D5/4|E5/4 G5/2 A5/2 Bb5/8|D5/12')
S['cp80'] = lambda: pno(6, 80, 'D | A/C# | Bm7 | G | D', '0/3 4/3 8/3< 12/3', 'F#5/8 A5/4 D6/4|C#6/6 A5/2 E5/8|D5/4 F#5/4 A5/6 G5/2|B5/8 A5/4 G5/4|F#5/14')
def syn(bpm, pr, mel, **k):
    m, b, D = frase(bpm, pr, '0/15.6', 78, mel, 100); return dict(sec='Synth', Attack=.04, Release=.5, **k), m, D
S['synth-analogico'] = lambda: syn(72, 'Am9 | Fmaj9 | Dm9 | E7b9 | Am9', 'r/8 E5/4 A5/4|G5/8 E5/8|F5/4 A5/4 C6/8|B5/8 G#5/8|A5/14', Waveform=0, FilterType=2, Cutoff=1300, FilterEnv=.15, Decay=1.2, Sustain=.6)
S['synth-dco'] = lambda: syn(72, 'Am9 | Fmaj9 | Dm9 | E7b9 | Am9', 'r/8 E5/4 A5/4|G5/8 E5/8|F5/4 A5/4 C6/8|B5/8 G#5/8|A5/14', OscMode=10, OscCtrl=.5, FilterType=6, Cutoff=1500)
REV = lambda t, m: dict(ReverbOn=1, ReverbType=t, ReverbMix=m)
CHO = lambda r, a: dict(Mod2On=1, Mod2Type=0, Mod2Rate=r, Mod2Amount=a)
ORG = lambda m: REV(1, m)
EFEITOS = {  # KV_BANDA_FX=1: os efeitos do painel do KV que cada teclado costuma usar
    'rhodes': {**REV(2, .18), 'Mod1On': 1, 'Mod1Type': 6, 'Mod1Rate': 4.4, 'Mod1Amount': .35, 'DelayOn': 1, 'DelayTime': 592, 'DelayFeedback': .2, 'DelayMix': .08},
    'wurlitzer': {**REV(1, .15), 'Mod1On': 1, 'Mod1Type': 0, 'Mod1Rate': 5.6, 'Mod1Amount': .3, 'CompOn': 1, 'CompAmount': .3},
    'clavinet': {**REV(1, .12), 'Mod2On': 1, 'Mod2Type': 2, 'Mod2Rate': .35, 'Mod2Amount': .25, 'CompOn': 1, 'CompAmount': .35},
    'cp80': {**REV(4, .2), **CHO(.6, .3)},
    'tubos-cheio': REV(5, .35), 'tubos-flauta': REV(5, .35),
    'synth-analogico': {**REV(4, .22), 'DelayOn': 1, 'DelayTime': 625, 'DelayFeedback': .3, 'DelayMix': .14, 'DelayPingPong': 1},
    'synth-dco': {**REV(4, .22), **CHO(.7, .4)},
    'b3': ORG(.14), 'vox': ORG(.14), 'farfisa': ORG(.14)}
if __name__ == '__main__':
    os.makedirs(sys.argv[1], exist_ok=True)
    G = {}
    if NORD:  # o mesmo toque, com as gravações da Nord no lugar do modelo
        ig = 'Organ/'
        G = {'clavinet': CLAV, 'rhodes': RH, 'wurlitzer': WU, 'cp80': CP, 'tubos-flauta': SN(ig + 'Rorflojt 4_ST 4.1'), 'tubos-cheio': SN(ig + 'Cathedral Organ All Stops_SR 4.1'),
             'synth-analogico': {**SN('Synth/Synth Pad/Sweet Saw Pad 1_CL 4.1'), 'Release': .8}, 'synth-dco': {**SN('Synth/Synth Pad/Super 12 Pad_CL 4.1'), 'Release': .8}}
    for nm, f in S.items():
        if NORD and nm not in G: continue
        par, m, D = f(); par = G.get(nm, par)
        if FX: par = {**par, **{par['sec'] + k: v for k, v in EFEITOS[nm].items()}}
        x = kv('solo_' + nm, par, m.ev, D, m.cc)
        x = x + 0 if par['sec'] == 'Organ' and par.get('RotaryOn') else x
        if FX: x = np.asarray(x)
        h = sala_ir(r(1), 2.4 if 'tubos' in nm else .8); s = np.stack([fftconvolve(x[:, c], h[:, c])[:len(x)] for c in (0, 1)], 1); x = x + s * (0 if FX else .35 if 'tubos' in nm else .08)
        x = x * 10**((-20 - nivel(x)) / 20); x *= min(1, .9 / np.abs(x).max()); q = int(1.2 * SR); x[-q:] *= np.linspace(1, 0, q)[:, None]
        sf.write(f'{sys.argv[1]}/{nm}.wav', x, SR, subtype='PCM_24'); print(nm, '%.1f s pico %.2f' % (len(x) / SR, np.abs(x).max()))
