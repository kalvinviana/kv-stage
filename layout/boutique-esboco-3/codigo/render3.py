# Esboço 3 da Boutique: aplica a 2a revisão onde vale a pena.
import sys, os, math
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import render2 as R2
from render2 import *
from PIL import ImageEnhance

OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(R2.AQUI, '..'); os.makedirs(OUT, exist_ok=True); R2.OUT = OUT
TAGV = 'ESBOCO 3'
R2.MOTORS = [(n.replace('2OP', '2 OP').replace('8OP', '8 OP').replace('4OP', '4 OP'), t) for n, t in R2.MOTORS]

def grey(d, box, label='EM DESENVOLVIMENTO'):
    img = d._image
    box = tuple(int(v) for v in box)
    reg = img.crop(box)
    reg = ImageEnhance.Color(reg).enhance(0.0); reg = ImageEnhance.Brightness(reg).enhance(0.42)
    img.paste(reg, box[:2])
    f = B(12); w = d.textlength(label, font=f) + 14
    rr(d, (box[2] - w - 10, box[3] - 27, box[2] - 10, box[3] - 8), 4, fill=(60, 60, 64)); d.text((box[2] - w - 3, box[3] - 24), label, font=f, fill=(225, 225, 230))

def tooltip(d, x, y, lines, w=330):
    h = 14 + 19 * len(lines)
    rr(d, (x + 4, y + 4, x + w + 4, y + h + 4), 6, fill=(0, 0, 0))
    rr(d, (x, y, x + w, y + h), 6, fill=(250, 248, 236), outline=(0, 0, 0))
    for i, l in enumerate(lines): d.text((x + 10, y + 7 + i * 19), l, font=B(14) if i == 0 else R(13), fill=(20, 20, 20))

WV = ['Saw', 'SuperSaw', 'Pulse', 'Triangle', 'Sine']
def analog_lists():
    osc = [('OscMode', 'MOTOR', 0, ['ANALOG']), ('Waveform', 'FORMA', 0, WV), ('OscCtrl', 'OSC CTRL', 0.35, 'pct'), ('Pitch', 'AFINACAO', 0, 'semi'),
           ('FineTune', 'AFINACAO FINA', 0, 'cent'), ('OscEnvAmount', 'ENV NO OSC', 0, 'pct'), ('Analog', 'DERIVA ANALOG.', 0.5, 'pct')]
    o2 = [('Osc2Level', 'OSC 2 NIVEL', 0.5, 'pct'), ('Osc2Waveform', 'OSC 2 FORMA', 1, ['SERRA', 'PULSO', 'TRI', 'SENO', 'ANEL']),
          ('Osc2Pitch', 'OSC 2 SEMITONS', -12, 'txt:-12 semi'), ('Osc2Detune', 'OSC 2 FINO', 7, 'cent'), ('SubLevel', 'SUB OSC', 0.3, 'pct'), ('NoiseLevel', 'RUIDO', 0, 'pct')]
    flt = [('FilterOn', 'LIGA', 1, 'b'), ('FilterType', 'TIPO', 1, ['LP12', 'LP24']), ('Cutoff', 'CORTE', 1200, 'hz'), ('Resonance', 'RESSONANCIA', 0.35, 'pct'),
           ('FilterEnv', 'ENV AMT', 0.45, 'pct'), ('FilterDrive', 'DRIVE', 0.2, 'pct'), ('KeyTrack', 'TECLADO', 0.5, 'pct'), ('VelFilter', 'FORCA NO FILTRO', 0.25, 'pct'),
           ('HpCutoff', 'PASSA-ALTAS', 10, 'hz'), ('HpRes', 'RES. P-ALTAS', 0, 'pct')]
    env = [('Attack', 'ATTACK', 0.005, 'tm'), ('Decay', 'DECAY', 0.6, 'tm'), ('Sustain', 'SUSTAIN', 0.6, 'pct'), ('Release', 'RELEASE', 0.4, 'tm'), ('VelAmp', 'FORCA NO VOLUME', 0.5, 'pct')]
    fe = [('FEnvOn', 'ENV PROPRIO', 0, 'b'), ('FEnvAttack', 'ATTACK', 0.01, 'tm'), ('FEnvDecay', 'DECAY', 0.8, 'tm'), ('FEnvSustain', 'SUSTAIN', 0.2, 'pct'), ('FEnvRelease', 'RELEASE', 0.5, 'tm'), ('FEnvInvertOn', 'INVERTIDO', 0, 'b')]
    voz = [('VoiceMode', 'MODO DE VOZ', 0, ['POLY', 'MONO', 'LEGATO', 'DUO']), ('Unison', 'UNISON', 2, ['OFF', '1', '2', '3']), ('UniDetune', 'DETUNE', 12, 'cents'), ('Glide', 'GLIDE', 0.0, 'tm'),
           ('GlideMode', 'GLIDE SO LIGADO', 0, 'b'), ('NotePrioMode', 'PRIORIDADE', 0, ['ULTIMA', 'GRAVE', 'AGUDA'])]
    return osc, o2, flt, env, fe, voz
SYN_MACROS = [('OSC CTRL', 'existe'), ('CORTE', 'existe'), ('RESSONANCIA', 'existe'), ('ENV DO FILTRO', 'existe'), ('LFO AMOUNT', 'existe'), ('VOLUME DA CAMADA', 'existe')]

def filter_routing(d, x, y, w, h):
    rr(d, (x, y, x + w, y + h), 7, fill=PANEL, outline=LINE)
    d.text((x + 28, y + 8), 'ROTEAMENTO', font=B(15), fill=ACC); d.text((x + 9, y + 6), '▾', font=DB(15), fill=TXT3)
    d.line((x + 8, y + 32, x + w - 8, y + 32), fill=LINE)
    for i, t in enumerate(('SERIE', 'PARALELO', 'POR OSC')):
        bx = x + 14 + i * 100; rr(d, (bx, y + 42, bx + 92, y + 66), 4, fill=RED if i == 1 else (10, 10, 10), outline=LINE); ctext(d, bx + 46, y + 47, t, B(12), TXT)
    yy = y + 86
    for i, (a, b_) in enumerate((('OSC 1', 'FILTRO 1'), ('OSC 2', 'FILTRO 2'))):
        by = yy + i * 36
        rr(d, (x + 14, by, x + 84, by + 26), 4, fill=(40, 40, 44)); ctext(d, x + 49, by + 5, a, B(12), TXT)
        d.line((x + 84, by + 13, x + 120, by + 13), fill=TXT2, width=2)
        rr(d, (x + 120, by, x + 210, by + 26), 4, fill=(70, 30, 30)); ctext(d, x + 165, by + 5, b_, B(12), TXT)
        d.line((x + 210, by + 13, x + 240, by + 13), fill=TXT2, width=2)
    d.line((x + 240, yy + 13, x + 240, yy + 49), fill=TXT2, width=2)
    rr(d, (x + 248, yy + 18, x + 310, yy + 44), 4, fill=(40, 40, 44)); ctext(d, x + 279, yy + 23, 'MIX', B(12), TXT)
    d.line((x + 240, yy + 31, x + 248, yy + 31), fill=TXT2, width=2)

# ================= 1. modo final (sem marcas de desenvolvimento) =================
def p1_final():
    R2.DEV = False
    img, d = frame('SYNTH · SOM DA CAMADA', 'SYNTH · SOM', 'MOTORES DO SYNTH', R2.MOTORS, 0, dev=False, dirty=True, tag_txt=TAGV)
    header(d, ['A', 'B', 'C', 'D'], 'CAMADA', 'LIVRE', 'Assim fica no programa final: sem tracejados. O que o motor ainda nao faz aparece em cinza e nao responde.')
    x0, y = CX0, 176
    vw = (1600 - x0 - 30) // 4
    for i, (t, k) in enumerate((('FORMA DE ONDA', 'saw'), ('CURVA DO FILTRO', 'filter'), ('ENVELOPES', 'env'))):
        viz_panel(d, x0 + i * (vw + 10), y, vw, 138, t, k)
    viz_panel(d, x0 + 3 * (vw + 10), y, vw, 138, 'ESPECTRO DA SAIDA', 'fft', live=True)
    y += 148
    osc, o2, flt, env, fe, voz = analog_lists()
    sel = 'Cutoff'
    bw, bh = block(d, x0, y, 'OSCILADOR', osc, sel=sel); block(d, x0 + bw + 10, y, 'OSC 2 / SUB / RUIDO', o2, sel=sel); y += bh + 10
    bw, bh = block(d, x0, y, 'FILTRO 1', flt, sel=sel)
    rx = x0 + bw + 10; filter_routing(d, rx, y, 1600 - rx, bh); grey(d, (rx, y, 1600, y + bh))
    tipy = y + bh + 18
    y += bh + 10
    bw, bh = block(d, x0, y, 'ENVELOPE DO VOLUME', env, sel=sel); bw2, _ = block(d, x0 + bw + 10, y, 'ENVELOPE DO FILTRO', fe, sel=sel)
    tx_ = x0 + bw + bw2 + 24
    d.polygon([(tx_ + 110, tipy - 12), (tx_ + 124, tipy), (tx_ + 96, tipy)], fill=(250, 248, 236))
    tooltip(d, tx_, tipy, ['Roteamento dos filtros', 'em desenvolvimento.', 'O motor ainda tem um', 'filtro so. Aparece para', 'voce saber que vem,', 'mas ainda nao toca.'], w=1600 - tx_ - 4)
    y += bh + 10
    bw, bh = block(d, x0, y, 'VOZ E UNISON', voz, sel=sel)
    rx = x0 + bw + 10; rw = 1600 - rx
    block(d, rx, y, 'EXTRAS: ANEL (CS-80)', [], collapsed=True, w=rw, note='EMPRESTADO')
    block(d, rx, y + 44, 'LFO 2 / ENV 3 / MATRIZ: na pagina MOVIMENTO', [], collapsed=True, w=rw)
    rr(d, (rx, y + 88, rx + rw, y + bh), 7, fill=(20, 20, 22), outline=LINE)
    d.text((rx + 14, y + 98), 'MODO PALCO: graficos param, CPU menor', font=B(14), fill=TXT2)
    rr(d, (rx + rw - 120, y + 96, rx + rw - 14, y + 122), 4, fill=(10, 10, 10), outline=LINE); ctext(d, rx + rw - 67, y + 101, 'DESLIGADO', B(12), TXT)
    d.text((rx + 14, y + 124), 'O preset mostra * quando muda e pergunta antes de trocar.', font=R(13), fill=TXT3)
    tier_panel(d, 'MACROS DO STAGE · SYNTH A (6/8)', 'FILTRO 1', 'CORTE', 'Cutoff', 'Cutoff = 1.2 kHz  (curva log)', SYN_MACROS, 6, count(osc + o2 + flt + env + fe + voz))
    R2.DEV = True
    return save(img, '1-modo-final-synth.png')

# ================= 2. FM 4OP v3 =================
ALG4 = [([0b0010, 0b0100, 0b1000, 0], 0b0001), ([0b0010, 0b1100, 0, 0], 0b0001), ([0b1010, 0b0100, 0, 0], 0b0001), ([0b0110, 0, 0b1000, 0], 0b0001),
        ([0b0010, 0, 0b1000, 0], 0b0101), ([0b1000, 0b1000, 0b1000, 0], 0b0111), ([0, 0, 0b1000, 0], 0b0111), ([0, 0, 0, 0], 0b1111)]
def mini_alg(d, x, y, w, h, a, selected):
    mods, outs = ALG4[a]
    lvl = [0 if outs & (1 << k) else None for k in range(4)]
    for _ in range(4):
        for k in range(4):
            for j in range(4):
                if mods[k] & (1 << j) and lvl[k] is not None:
                    v = lvl[k] + 1
                    if lvl[j] is None or v > lvl[j]: lvl[j] = v
    lvl = [l if l is not None else 0 for l in lvl]
    rr(d, (x, y, x + w, y + h), 5, fill=(70, 22, 26) if selected else (14, 14, 14), outline=RED if selected else LINE, width=2 if selected else 1)
    d.text((x + 6, y + 4), str(a + 1), font=MB(12), fill=TXT if selected else TXT3)
    ml = max(lvl); pos = {}
    for L in range(ml + 1):
        ks = [k for k in range(4) if lvl[k] == L]
        for i, k in enumerate(ks):
            px = x + w / 2 + (i - (len(ks) - 1) / 2) * 26
            py = y + h - 14 - L * ((h - 26) / max(1, ml)) if ml else y + h / 2 + 4
            pos[k] = (px, py)
    for k in range(4):
        for j in range(4):
            if mods[k] & (1 << j): d.line((pos[j][0], pos[j][1], pos[k][0], pos[k][1]), fill=TXT2, width=2)
    for k, (px, py) in pos.items():
        d.rectangle((px - 9, py - 7, px + 9, py + 7), fill=RED if outs & (1 << k) else (60, 60, 66), outline=TXT2)
        ctext(d, px, py - 6, str(k + 1), B(10), TXT)
    px, py = pos[3]; d.arc((px + 4, py - 16, px + 16, py - 4), 180, 90, fill=(255, 176, 32), width=2)

def p2_fm4():
    img, d = frame('SYNTH · SOM DA CAMADA', 'SYNTH · SOM', 'MOTORES DO SYNTH', R2.MOTORS, 8, tag_txt=TAGV)
    header(d, ['A', 'B', 'C', 'D'], 'CAMADA', 'LIVRE', 'FM 4OP, estilo TX81Z (4 operadores). O FM-X 8OP e outra pagina: vozes do DX7 com 6 operadores.')
    x0, y = CX0, 176
    V8 = ['1:1:1:1', '1:2:3:4', 'Sino', 'Sub', 'Metal']
    hoje = [('OscMode', 'MOTOR', 8, ['', '', '', '', '', '', '', '', 'FM 4 OP']), ('Waveform', 'VARIACAO (RAZOES)', 1, V8), ('Wavetable', 'JOGO DE FORMAS', 0, 'txt:W1'),
            ('OscCtrl', 'QUANTO MODULA', 0.4, 'pct'), ('Pitch', 'AFINACAO', 0, 'semi'), ('OscEnvAmount', 'ENV NA MODULACAO', 0.3, 'pct')]
    bw, bh = block(d, x0, y, 'O QUE O MOTOR TEM HOJE', hoje, note='EXISTE', sel='Wavetable')
    ax = x0 + bw + 10; aw = 1600 - ax; ah = 236
    rr(d, (ax, y, ax + aw, y + ah), 7, fill=PANEL, outline=LINE); dashed_rect(d, (ax, y, ax + aw, y + ah), NEW)
    d.text((ax + 28, y + 8), 'ALGORITMO (os 8 que o motor ja tem)', font=B(15), fill=ACC); d.text((ax + 9, y + 6), '▾', font=DB(15), fill=TXT3)
    tag(d, ax + aw - 10, y + 8, 'NOVO NA TELA', NEW, right=True); d.line((ax + 8, y + 32, ax + aw - 8, y + 32), fill=LINE)
    mw = (aw - 20 - 30) / 4; mh = (ah - 50) / 2
    for a in range(8):
        mini_alg(d, ax + 10 + (a % 4) * (mw + 10), y + 40 + (a // 4) * (mh + 6), mw, mh, a, a == 4)
    block(d, x0, y + bh + 10, 'VOZ DX7 (FM-X 8 OP): outra pagina', [], collapsed=True, w=bw)
    bh = ah
    y += bh + 10
    # operadores
    ow = 1600 - x0; oh = 392
    rr(d, (x0, y, x0 + ow, y + oh), 7, fill=PANEL, outline=LINE); dashed_rect(d, (x0, y, x0 + ow, y + oh), PROP)
    d.text((x0 + 28, y + 8), 'AJUSTE POR OPERADOR', font=B(15), fill=ACC); d.text((x0 + 9, y + 6), '▾', font=DB(15), fill=TXT3)
    tag(d, x0 + ow - 10, y + 8, 'PROPOSTO · MOTOR', PROP, right=True)
    d.text((x0 + 240, y + 9), 'Clique na linha para ver o envelope do operador. M = mudo, S = ouvir so ele.', font=R(13), fill=TXT3)
    d.line((x0 + 8, y + 32, x0 + ow - 8, y + 32), fill=LINE)
    cols = ['NIVEL', 'RAZAO', 'DETUNE', 'FORMA', 'FB', 'ATTACK', 'DECAY', 'SUSTAIN', 'RELEASE', 'TECLADO', 'FORCA']
    vals = [['99', '1.00', '+0', 'SENO', '-', '1 ms', '1.2 s', '70 %', '300 ms', '0', '50 %'],
            ['72', '2.00', '+3', 'SENO', '-', '1 ms', '400 ms', '0 %', '200 ms', '20', '80 %'],
            ['85', '3.00', '-3', 'TRI', '-', '5 ms', '2.0 s', '60 %', '400 ms', '0', '40 %'],
            ['64', '4.00', '+0', 'SERRA', '3', '1 ms', '150 ms', '0 %', '100 ms', '40', '90 %']]
    tx, ty = x0 + 14, y + 40; lead = 150; cw = (x0 + ow - 14 - tx - lead) / len(cols)
    for j, c in enumerate(cols): ctext(d, tx + lead + cw * j + cw / 2, ty, c, B(13), TXT3)
    ry = ty + 22
    for i in range(4):
        selrow = i == 1
        rr(d, (tx, ry, x0 + ow - 14, ry + 46), 5, fill=(40, 22, 24) if selrow else (12, 12, 12), outline=(255, 255, 255) if selrow else LINE)
        d.text((tx + 12, ry + 13), 'OP%d' % (i + 1), font=B(16), fill=ACC if i in (0, 2) else TXT)
        for k, t in enumerate(('M', 'S')):
            bx = tx + 64 + k * 36; on = (t == 'S' and i == 1)
            rr(d, (bx, ry + 11, bx + 28, ry + 35), 4, fill=(255, 176, 32) if on else (30, 30, 34), outline=LINE); ctext(d, bx + 14, ry + 15, t, B(13), (0, 0, 0) if on else TXT2)
        for j, v in enumerate(vals[i]):
            cx = tx + lead + cw * j + cw / 2
            if v == '-': ctext(d, cx, ry + 14, '-', MB(13), (90, 90, 96)); continue
            d.arc((cx - 14, ry + 4, cx + 14, ry + 32), 135, 405, fill=(64, 64, 70), width=3)
            d.arc((cx - 14, ry + 4, cx + 14, ry + 32), 135, 135 + 270 * (0.2 + 0.07 * ((i + j) % 9)), fill=RED, width=3)
            ctext(d, cx, ry + 32, v, MB(11), TXT2)
        ry += 52
        if selrow:
            # envelope do OP2 aberto
            ex0, ex1 = tx + lead, x0 + ow - 14
            rr(d, (tx, ry - 4, ex1, ry + 92), 5, fill=(8, 10, 10), outline=LINE)
            d.text((tx + 12, ry + 4), 'ENVELOPE OP2', font=B(13), fill=TXT2)
            d.text((tx + 12, ry + 24), 'arraste os pontos', font=R(12), fill=TXT3)
            gx0, gy0, gx1, gy1 = ex0, ry + 4, ex1 - 10, ry + 84
            pts = [(gx0, gy1), (gx0 + 6, gy0)]
            for k in range(1, 30): pts.append((gx0 + 6 + (gx1 - gx0) * 0.3 * k / 29, gy0 + (gy1 - gy0) * (1 - math.exp(-4 * k / 29))))
            pts.append((gx0 + (gx1 - gx0) * 0.7, gy1)); d.line(pts, fill=(110, 240, 160), width=2)
            for p in (pts[1], pts[-2]): d.ellipse((p[0] - 5, p[1] - 5, p[0] + 5, p[1] + 5), outline=TXT, width=2)
            ry += 98
    d.text((tx + 4, ry + 2), 'FB so no OP4, como no TX81Z original.', font=R(13), fill=TXT3)
    y += oh + 10
    flt = [('FilterOn', 'LIGA', 1, 'b'), ('FilterType', 'TIPO', 0, ['LP12']), ('Cutoff', 'CORTE', 6000, 'hz'), ('Resonance', 'RESSONANCIA', 0.1, 'pct')]
    env = [('Attack', 'ATTACK', 0.001, 'tm'), ('Decay', 'DECAY', 2.0, 'tm'), ('Sustain', 'SUSTAIN', 0.5, 'pct'), ('Release', 'RELEASE', 0.4, 'tm')]
    bw, bh = block(d, x0, y, 'FILTRO', flt); bw2, _ = block(d, x0 + bw + 10, y, 'ENVELOPE GERAL DO VOLUME', env)
    rx = x0 + bw + bw2 + 20
    block(d, rx, y, 'OSC 2 / SUB / UNISON: so no ANALOG', [], collapsed=True, w=1600 - rx)
    tier_panel(d, 'MACROS DO STAGE · SYNTH A (6/8)', 'O QUE O MOTOR TEM HOJE', 'JOGO DE FORMAS', 'Wavetable', 'Wavetable = 4  (alg. 5)', SYN_MACROS, 6, count(hoje + flt + env))
    return save(img, '2-synth-fm4op.png')

# ================= 3. WAVETABLE =================
def viz_frames(d, x, y, w, h, pos):
    rr(d, (x, y, x + w, y + h), 7, fill=(8, 10, 10), outline=LINE)
    d.text((x + 10, y + 7), 'TABELA: 64 FORMAS (posicao em amarelo)', font=B(13), fill=TXT2); tag(d, x + w - 8, y + 6, 'DESENHADO', NEW, right=True)
    dashed_rect(d, (x, y, x + w, y + h), NEW)
    n = 16
    for i in range(n):
        ox = x + 20 + i * (w - 300) / n; oy = y + h - 20 - i * (h - 60) / n
        t = i / (n - 1); pts = []
        for k in range(120):
            ph = k / 119
            v = (1 - t) * math.sin(2 * math.pi * ph) + t * ((2 * ph - 1) if ph < 0.98 else -1) + 0.3 * t * math.sin(6 * math.pi * ph)
            pts.append((ox + ph * 240, oy - v * 14))
        col = (255, 214, 120) if abs(t - pos) < 0.04 else (60 + int(60 * t), 140, 110)
        d.line(pts, fill=col, width=3 if col[0] == 255 else 1)

def p3_wavetable():
    img, d = frame('SYNTH · SOM DA CAMADA', 'SYNTH · SOM', 'MOTORES DO SYNTH', R2.MOTORS, 1, tag_txt=TAGV)
    header(d, ['A', 'B', 'C', 'D'], 'CAMADA', 'LIVRE', 'Motor WAVETBL: tabelas da pasta Wavetables. OSC CTRL vira POSICAO na tabela. Pagina nova, quase toda com o que ja existe.')
    x0, y = CX0, 176
    viz_frames(d, x0, y, 640, 150, 0.4)
    vw = (1600 - x0 - 650 - 10) // 2
    viz_panel(d, x0 + 650, y, vw, 150, 'FORMA NA POSICAO', 'saw')
    viz_panel(d, x0 + 660 + vw, y, vw, 150, 'ESPECTRO DA SAIDA', 'fft', live=True); y += 160
    osc = [('OscMode', 'MOTOR', 1, ['', 'WAVETBL']), ('Wavetable', 'TABELA', 0, 'txt:Vocal 03'), ('OscCtrl', 'POSICAO', 0.4, 'pct'), ('OscEnvAmount', 'ENV NA POSICAO', 0.5, 'pct'),
           ('Pitch', 'AFINACAO', 0, 'semi'), ('FineTune', 'AFINACAO FINA', 0, 'cent'), ('NoiseLevel', 'RUIDO', 0, 'pct')]
    lfo = [('LfoDest', 'LFO 1 NA POSICAO', 2, ['CUTOFF', 'PITCH', 'OSC CTRL']), ('LfoRate', 'RATE', 0.3, 'txt:0.30 Hz'), ('LfoAmount', 'AMOUNT', 0.4, 'pct')]
    bw, bh = block(d, x0, y, 'OSCILADOR WAVETABLE', osc, sel='OscCtrl'); block(d, x0 + bw + 10, y, 'MOVIMENTO NA TABELA', lfo, sel='OscCtrl'); y += bh + 10
    prop = [('', 'INTERPOL.', 0, 'txt:CUBICA'), ('', 'SUAVIZAR', 0.3, 'txt:30 %'), ('', 'UNISON', 0, 'txt:3 vozes'), ('', 'DETUNE', 0, 'txt:15 cent'), ('', 'ESTEREO', 0, 'txt:80 %')]
    bw, bh = block(d, x0, y, 'QUALIDADE E UNISON', prop, kind='prop')
    rx = x0 + bw + 10; rw = 1600 - rx
    rr(d, (rx, y, rx + rw, y + bh), 7, fill=PANEL, outline=LINE); dashed_rect(d, (rx, y, rx + rw, y + bh), PROP)
    d.text((rx + 28, y + 8), 'EDITOR DE FORMAS', font=B(15), fill=ACC); d.text((rx + 9, y + 6), '▾', font=DB(15), fill=TXT3)
    tag(d, rx + rw - 10, y + 8, 'PROPOSTO · MOTOR', PROP, right=True); d.line((rx + 8, y + 32, rx + rw - 8, y + 32), fill=LINE)
    for i in range(8):
        fx = rx + 14 + i * (rw - 28) / 8; fw = (rw - 28) / 8 - 8
        rr(d, (fx, y + 44, fx + fw, y + 110), 4, fill=(70, 22, 26) if i == 3 else (12, 12, 12), outline=LINE)
        t = i / 7; pts = [(fx + 6 + k / 59 * (fw - 12), y + 77 - 22 * ((1 - t) * math.sin(2 * math.pi * k / 59) + t * (2 * k / 59 - 1))) for k in range(60)]
        d.line(pts, fill=(110, 240, 160), width=2); ctext(d, fx + fw / 2, y + 114, 'forma %d' % (i * 9 + 1), R(11), TXT3)
    d.text((rx + 14, y + 136), 'Desenhar, importar .wav e misturar formas. Hoje as tabelas vem prontas da pasta.', font=R(13), fill=TXT3)
    y += bh + 10
    _, _, flt, env, _, _ = analog_lists()
    flt = flt[:6]
    bw, bh = block(d, x0, y, 'FILTRO', flt); block(d, x0 + bw + 10, y, 'ENVELOPE DO VOLUME', env[:4]); y += bh + 10
    block(d, x0, y, 'OSC 2 / SUB / UNISON DO ANALOG, OPERADORES FM: escondidos (outro motor)', [], collapsed=True, w=1600 - x0)
    tier_panel(d, 'MACROS DO STAGE · SYNTH A (6/8)', 'OSCILADOR WAVETABLE', 'POSICAO', 'OscCtrl', 'OscCtrl = 40 %  (frame 26 de 64)', SYN_MACROS, 6, count(osc + lfo + flt + env[:4]))
    return save(img, '3-synth-wavetable.png')

# ================= 4. EFEITOS v3 =================
def p4_fx():
    chains = [("PIANO A", ""), ("PIANO B", ""), ("SYNTH A", ""), ("SYNTH B", ""), ("SYNTH C", ""), ("SYNTH D", ""), ("ORGAO A", ""), ("ORGAO B", ""), ("MASTER", "")]
    img, d = frame('EFEITOS DA CADEIA', 'EFEITOS', 'CADEIAS DE EFEITO', chains, 2, tag_txt=TAGV)
    header(d, None, '', None, 'Cadeia SYNTH A (cada camada tem a sua). LIGA/DESLIGA de cada efeito ja existe; mistura, saida e ouvir so este sao propostos.')
    x0, y = CX0, 176
    rr(d, (x0, y, 1600, y + 150), 7, fill=PANEL, outline=LINE)
    d.text((x0 + 14, y + 8), 'CADEIA', font=B(15), fill=ACC)
    mx = x0 + 100
    for i, t in enumerate(('SERIE', 'PARALELO', 'ENVIO')):
        bx = mx + i * 96; rr(d, (bx, y + 6, bx + 88, y + 28), 4, fill=RED if i == 0 else (10, 10, 10), outline=LINE); ctext(d, bx + 44, y + 10, t, B(12), TXT)
    dashed_rect(d, (mx - 4, y + 3, mx + 288, y + 31), PROP, w=1)
    rr(d, (1340, y + 6, 1590, y + 28), 4, fill=(10, 10, 10), outline=LINE); ctext(d, 1465, y + 10, 'SALVAR CADEIA COMO PRESET', B(12), TXT)
    dashed_rect(d, (1337, y + 3, 1593, y + 31), NEW, w=1)
    slots = [('MOD 1', 'TREM', 0), ('MOD 2', 'CHORUS', 1), ('AMP / EQ', 'SMALL', 0), ('COMP', 'SLOW', 1), ('DELAY', '375 ms', 1), ('REVERB', 'STAGE', 1)]
    sx = x0 + 14; sw = 176
    for i, (n, t, on) in enumerate(slots):
        top = y + 40
        rr(d, (sx, top, sx + sw, top + 100), 6, fill=(60, 18, 22) if n == 'REVERB' else (12, 12, 12), outline=(255, 255, 255) if n == 'REVERB' else LINE)
        rr(d, (sx + 8, top + 8, sx + 44, top + 28), 3, fill=(255, 60, 50) if on else (60, 20, 20)); ctext(d, sx + 26, top + 11, 'ON' if on else 'OFF', B(11), TXT)
        d.text((sx + 52, top + 8), n, font=B(15), fill=TXT); d.text((sx + 52, top + 28), t, font=MB(12), fill=TXT2)
        # mistura e saida (proposto)
        for k, (lab, v) in enumerate((('MIX', 0.7), ('SAIDA', 0.5))):
            by = top + 52 + k * 20
            d.text((sx + 8, by), lab, font=B(11), fill=TXT3); d.rectangle((sx + 52, by + 5, sx + sw - 40, by + 11), fill=(40, 40, 44))
            d.rectangle((sx + 52, by + 5, sx + 52 + (sw - 92) * v, by + 11), fill=PROP)
        rr(d, (sx + sw - 32, top + 54, sx + sw - 8, top + 90), 3, fill=(30, 30, 34), outline=LINE); ctext(d, sx + sw - 20, top + 64, 'S', B(13), TXT2)
        if i < len(slots) - 1: d.text((sx + sw + 3, top + 38), '>', font=B(16), fill=TXT3)
        sx += sw + 16
    rr(d, (sx, y + 40, 1590, y + 140), 6, fill=(18, 18, 20)); dashed_rect(d, (sx, y + 40, 1590, y + 140), PROP)
    ctext(d, (sx + 1590) / 2, y + 66, '+ EFEITO', B(16), PROP); ctext(d, (sx + 1590) / 2, y + 92, 'phaser, crusher, comb', R(12), TXT3)
    d.text((x0 + 14, y + 128 + 0), '', font=R(12))
    y += 160
    # reverb aberto
    rev = [('SynthReverbOn', 'LIGA', 1, 'b'), ('SynthReverbType', 'TIPO', 2, ['BOOTH', 'ROOM', 'STAGE']), ('SynthReverbMix', 'MISTURA', 0.2, 'pct'), ('SynthReverbColor', 'COR', 1, 'txt:1 de 3')]
    revp = [('', 'TAMANHO', 0, 'txt:2.4 s'), ('', 'PRE-DELAY', 0, 'txt:20 ms'), ('', 'AMORTECER', 0, 'txt:40 %'), ('', 'LARGURA', 0, 'txt:100 %')]
    bw, bh = block(d, x0, y, 'REVERB (selecionado)', rev, note='EXISTE', sel='SynthReverbMix')
    bw2, _ = block(d, x0 + bw + 10, y, 'REVERB: MAIS AJUSTES', revp, kind='prop')
    # navegador de IR
    ix = x0 + bw + bw2 + 20; iw = 1600 - ix
    ih = bh * 2 + 20 + 130
    rr(d, (ix, y, ix + iw, y + ih), 7, fill=PANEL, outline=LINE); dashed_rect(d, (ix, y, ix + iw, y + ih), PROP)
    d.text((ix + 28, y + 8), 'IR DA PASTA', font=B(15), fill=ACC); d.text((ix + 9, y + 6), '▾', font=DB(15), fill=TXT3)
    tag(d, ix + iw - 10, y + 8, 'CATEGORIAS E ESCUTA: PROPOSTO', PROP, right=True); d.line((ix + 8, y + 32, ix + iw - 8, y + 32), fill=LINE)
    cats = ['SALA', 'HALL', 'PLACA', 'MOLA', 'AMP', 'CAIXA']
    for i, c in enumerate(cats):
        bx = ix + 12 + (i % 3) * ((iw - 24) / 3); by = y + 42 + (i // 3) * 30; bwc = (iw - 24) / 3 - 6
        rr(d, (bx, by, bx + bwc, by + 24), 4, fill=RED if c == 'PLACA' else (10, 10, 10), outline=LINE); ctext(d, bx + bwc / 2, by + 4, c, B(12), TXT)
    ly = y + 110
    for i, (nm, dur) in enumerate((('Placa EMT curta', '1.2 s'), ('Placa EMT longa', '3.4 s'), ('Placa estudio B', '2.1 s'), ('Placa brilhante', '1.8 s'))):
        rr(d, (ix + 12, ly, ix + iw - 12, ly + 28), 4, fill=(60, 18, 22) if i == 1 else (14, 14, 14), outline=LINE)
        d.text((ix + 22, ly + 6), nm, font=M(13), fill=TXT); d.text((ix + iw - 140, ly + 6), dur, font=M(13), fill=TXT2)
        d.text((ix + iw - 70, ly + 4), '▶', font=DB(15), fill=PROP); ly += 34
    gx0, gy0, gx1, gy1 = ix + 14, ly + 14, ix + iw - 14, ly + 110
    rr(d, (gx0 - 4, gy0 - 4, gx1 + 4, gy1 + 4), 4, fill=(8, 10, 10))
    import random; random.seed(5)
    for k in range(int(gx1 - gx0)):
        a = math.exp(-3.2 * k / (gx1 - gx0)) * (0.3 + 0.7 * random.random())
        cy = (gy0 + gy1) / 2; d.line((gx0 + k, cy - a * 44, gx0 + k, cy + a * 44), fill=(70, 170, 120))
    d.text((gx0, gy1 + 12), 'Placa EMT longa · 3.4 s · estereo', font=M(12), fill=TXT3)
    y += bh + 10
    dly = [('SynthDelayOn', 'LIGA', 1, 'b'), ('SynthDelayTime', 'TEMPO', 375, 'ms'), ('SynthDelayFeedback', 'REPETICOES', 0.35, 'pct'), ('SynthDelayMix', 'MISTURA', 0.25, 'pct')]
    dlyp = [('', 'NO TEMPO', 0, 'txt:1/8 pont.'), ('', 'FILTRO NAS REPET.', 0, 'txt:3 kHz'), ('', 'LARGURA', 0, 'txt:70 %')]
    bw, bh2 = block(d, x0, y, 'DELAY', dly, note='EXISTE'); block(d, x0 + bw + 10, y, 'DELAY: MAIS', dlyp, kind='prop'); y += bh2 + 10
    vw = (ix - 10 - x0 - 10) // 2
    viz_panel(d, x0, y, vw, 130, 'NIVEL E FOLGA POR SECAO', 'meter', live=True)
    viz_panel(d, x0 + vw + 10, y, vw, 130, 'ESPECTRO DA CADEIA', 'fft', live=True)
    y += 140
    block(d, x0, y, 'MOD 1, MOD 2, AMP/EQ, COMP: fechados', [], collapsed=True, w=1600 - x0)
    tier_panel(d, 'MACROS · EFEITOS SYNTH A (0/8)', 'REVERB', 'MISTURA', 'SynthReverbMix', 'SynthReverbMix = 20 %', [], 0, count(rev + dly), macros_kind='new')
    return save(img, '4-efeitos-cadeia.png')

# ================= 5. MODULAÇÃO v3 =================
def p5_mod():
    img, d = frame('SYNTH · MOVIMENTO E MODULACAO', 'SYNTH · MOVIMENTO', 'MOTORES DO SYNTH', R2.MOTORS, 0, tag_txt=TAGV)
    header(d, ['A', 'B', 'C', 'D'], 'CAMADA', 'LIVRE', 'MORPH (Stage) e matriz somam no mesmo destino. Um M laranja avisa quando o destino ja tem MORPH.')
    x0, y = CX0, 176
    # modulação agora: base + faixa
    mw = 1600 - x0
    rr(d, (x0, y, x0 + mw, y + 150), 7, fill=(8, 10, 10), outline=LINE); dashed_rect(d, (x0, y, x0 + mw, y + 150), PROP)
    d.text((x0 + 10, y + 7), 'MODULACAO AGORA: base (branco), faixa (azul escuro), valor agora (azul claro)', font=B(13), fill=TXT2)
    tag(d, x0 + mw - 8, y + 6, 'AO VIVO · MOTOR', PROP, right=True)
    rows = [('CORTE', 0.35, 0.35, 0.8, 0.62, True), ('RESSONANCIA', 0.35, 0.3, 0.45, 0.38, False), ('OSC CTRL', 0.3, 0.3, 0.75, 0.5, False),
            ('AFINACAO', 0.5, 0.45, 0.55, 0.51, False), ('DELAY TEMPO', 0.4, 0.25, 0.4, 0.31, False), ('VOLUME', 0.9, 0.9, 0.9, 0.9, True)]
    for i, (l, base, lo, hi, now, morph) in enumerate(rows):
        yy = y + 32 + i * 19; bx0, bx1 = x0 + 160, x0 + mw - 30
        d.text((x0 + 14, yy), l, font=B(12), fill=TXT3)
        if morph: d.text((x0 + 128, yy - 1), 'M', font=B(13), fill=(255, 150, 60))
        d.rectangle((bx0, yy + 3, bx1, yy + 13), fill=(24, 28, 28))
        d.rectangle((bx0 + (bx1 - bx0) * lo, yy + 3, bx0 + (bx1 - bx0) * hi, yy + 13), fill=(40, 70, 110))
        d.rectangle((bx0 + (bx1 - bx0) * min(base, now), yy + 6, bx0 + (bx1 - bx0) * max(base, now), yy + 10), fill=(120, 200, 255))
        bx = bx0 + (bx1 - bx0) * base; d.line((bx, yy, bx, yy + 16), fill=(255, 255, 255), width=3)
    y += 160
    # LFO 2 editor
    lfo2 = [('', 'FORMA', 0, 'txt:SENO'), ('', 'RATE', 0, 'txt:1/4'), ('', 'NO TEMPO', 0, 'txt:LIGADO'), ('', 'FASE', 0, 'txt:90 graus'),
            ('', 'REINICIA', 0, 'txt:NA NOTA'), ('', 'ENTRADA', 0, 'txt:300 ms')]
    lfo1 = [('LfoShape', 'FORMA', 0, ['triangle']), ('LfoRate', 'RATE', 6, 'txt:6.00 Hz'), ('LfoAmount', 'AMOUNT', 0.3, 'pct'), ('LfoDest', 'DESTINO', 0, ['CUTOFF'])]
    bw, bh = block(d, x0, y, 'LFO 1', lfo1, note='EXISTE')
    # abas de moduladores
    tx = x0 + bw + 10
    rr(d, (tx, y, 1600, y + bh), 7, fill=PANEL, outline=LINE); dashed_rect(d, (tx, y, 1600, y + bh), PROP)
    for i, t in enumerate(('LFO 2', 'LFO 3', 'ENV 3', 'ENV 4', 'PASSOS')):
        bx = tx + 12 + i * 78; rr(d, (bx, y + 6, bx + 72, y + 28), 4, fill=RED if i == 0 else (10, 10, 10), outline=LINE); ctext(d, bx + 36, y + 10, t, B(12), TXT)
    tag(d, 1590, y + 8, 'PROPOSTO · MOTOR', PROP, right=True); d.line((tx + 8, y + 34, 1592, y + 34), fill=LINE)
    for i, it in enumerate(lfo2): cell(d, tx + 10 + i * CW, y + 38, it)
    y += bh + 10
    # matriz
    mh = H - 46 - 10 - y
    rr(d, (x0, y, 1600, y + mh), 7, fill=PANEL, outline=LINE); dashed_rect(d, (x0, y, 1600, y + mh), PROP)
    d.text((x0 + 28, y + 8), 'MATRIZ DE MODULACAO (16 vagas)', font=B(15), fill=ACC); d.text((x0 + 9, y + 6), '▾', font=DB(15), fill=TXT3)
    tag(d, 1590, y + 8, 'PROPOSTO · MOTOR', PROP, right=True); d.line((x0 + 8, y + 32, 1592, y + 32), fill=LINE)
    cols = [('#', 36), ('LIGA', 56), ('FONTE', 190), ('DESTINO', 330), ('QUANTO', 300), ('CURVA', 150), ('POLAR.', 100)]
    cx = x0 + 14
    for t, w_ in cols: d.text((cx, y + 40), t, font=B(13), fill=TXT3); cx += w_
    mrows = [('RODA', 'SYNTH A · FILTRO · CORTE', 0.6, 'log', 'UNI', True), ('AFTERTOUCH', 'SYNTH A · FILTRO · RESSONANCIA', 0.25, 'lin', 'UNI', False),
             ('LFO 2', 'EFEITO SYNTH A · DELAY · TEMPO', -0.3, 'lin', 'BI', False), ('FORCA DA NOTA', 'SYNTH A · OSCILADOR · OSC CTRL', 0.45, 'exp', 'UNI', False),
             ('ENV 3', 'SYNTH A · OSCILADOR · AFINACAO', 0.08, 'lin', 'BI', False)]
    ry = y + 62
    for i in range(int((mh - 70) // 36)):
        rr(d, (x0 + 10, ry, 1590, ry + 32), 4, fill=(14, 14, 14) if i < len(mrows) else (22, 22, 24), outline=LINE)
        cx = x0 + 14; d.text((cx + 4, ry + 7), '%d' % (i + 1), font=MB(14), fill=TXT2); cx += 36
        if i < len(mrows):
            s, t, v, c, pol, mo = mrows[i]
            d.ellipse((cx + 10, ry + 10, cx + 22, ry + 22), fill=(255, 60, 50)); cx += 56
            rr(d, (cx, ry + 4, cx + 176, ry + 28), 3, fill=(4, 4, 4)); d.text((cx + 8, ry + 8), s, font=MB(13), fill=TXT); cx += 190
            rr(d, (cx, ry + 4, cx + 316, ry + 28), 3, fill=(4, 4, 4)); d.text((cx + 8, ry + 8), t, font=MB(12), fill=TXT)
            if mo: d.text((cx + 296, ry + 6), 'M', font=B(14), fill=(255, 150, 60))
            cx += 330
            mid = cx + 140; d.line((cx, ry + 16, cx + 280, ry + 16), fill=(64, 64, 70), width=6); d.line((mid, ry + 16, mid + 140 * v, ry + 16), fill=RED, width=6); cx += 300
            # mini curva
            q = [(cx + k / 19 * 40, ry + 26 - 20 * ((k / 19) ** (2.2 if c == 'exp' else 0.45 if c == 'log' else 1))) for k in range(20)]
            d.line(q, fill=(110, 240, 160), width=2); d.text((cx + 50, ry + 8), c.upper(), font=MB(12), fill=TXT2); cx += 150
            d.text((cx, ry + 8), pol, font=MB(13), fill=TXT2)
        else: d.text((cx + 56, ry + 8), 'vaga livre', font=R(13), fill=TXT3)
        ry += 36
    # seletor de destino aberto
    px, py, pw, ph = x0 + 300, y + 190, 560, 290
    rr(d, (px + 6, py + 6, px + pw + 6, py + ph + 6), 8, fill=(0, 0, 0)); rr(d, (px, py, px + pw, py + ph), 8, fill=(26, 26, 30), outline=(255, 255, 255), width=2)
    dashed_rect(d, (px + 5, py + 5, px + pw - 5, py + ph - 5), NEW)
    d.text((px + 16, py + 12), 'ESCOLHER DESTINO DA VAGA 6', font=B(16), fill=TXT)
    rr(d, (px + 16, py + 40, px + pw - 16, py + 68), 4, fill=(4, 4, 4), outline=LINE); d.text((px + 26, py + 46), 'mist|', font=M(14), fill=TXT)
    tree = [(0, 'SYNTH A', False), (1, 'EFEITOS SYNTH A', False), (2, 'REVERB · MISTURA', True), (2, 'DELAY · MISTURA', False),
            (0, 'PIANO A', False), (1, 'EFEITOS PIANO A', False), (2, 'REVERB · MISTURA', False)]
    ty = py + 80
    for lv, t, s_ in tree:
        if s_: rr(d, (px + 16, ty - 3, px + pw - 16, ty + 21), 4, fill=RED)
        d.text((px + 24 + lv * 22, ty), ('▾ ' if lv < 2 else '') + t, font=DB(13) if lv < 2 else B(14), fill=TXT if lv == 2 or s_ else TXT2); ty += 26
    d.text((px + 16, py + ph - 26), 'Busca em todos os 783 ajustes: secao > camada > bloco > ajuste', font=R(12), fill=TXT3)
    tier_panel(d, 'MACROS DO STAGE · SYNTH A (6/8)', 'LFO 1', 'AMOUNT', 'LfoAmount', 'LfoAmount = 30 %', SYN_MACROS, 6, count(lfo1))
    return save(img, '5-synth-modulacao.png')

# ================= 6. ORGÃO FARFISA =================
def p6_farfisa():
    models = [("B3", "Hammond"), ("VOX", "Continental"), ("FARFISA", "Compact"), ("PIPE 1", "tubos"), ("PIPE 2", "tubos")]
    img, d = frame('ORGAO', 'ORGAO', 'MODELOS DO ORGAO', models, 2, tag_txt=TAGV)
    header(d, ['A', 'B'], 'CAMADA', None, 'FARFISA: abas no lugar dos drawbars (o motor usa os mesmos 9 ajustes). Percussao, clique e vazamento sao so do B3 e somem.')
    x0, y = CX0, 176
    sec = [('OrganOn', 'LIGA', 1, 'b'), ('OrganGain', 'VOLUME', 1.0, 'db'), ('OrganPan', 'PAN', 0, 'pan'), ('OrganOctave', 'OITAVA', 0, 'txt:+0 oct'), ('OrganModel', 'MODELO', 2, ['B3', 'VOX', 'FARFISA'])]
    bw, bh = block(d, x0, y, 'SECAO', sec)
    tx = x0 + bw + 10; tw = 1600 - tx
    rr(d, (tx, y, tx + tw, y + bh), 7, fill=PANEL, outline=LINE); dashed_rect(d, (tx, y, tx + tw, y + bh), NEW)
    d.text((tx + 28, y + 8), 'REGISTROS (ABAS)', font=B(15), fill=ACC); d.text((tx + 9, y + 6), '▾', font=DB(15), fill=TXT3)
    tag(d, tx + tw - 10, y + 8, 'NOVO NA TELA', NEW, right=True); d.line((tx + 8, y + 32, tx + tw - 8, y + 32), fill=LINE)
    fts = ["16'", "5 1/3'", "8'", "4'", "2 2/3'", "2'", "1 3/5'", "1 1/3'", "1'"]; on = [1, 0, 1, 1, 0, 1, 0, 0, 0]
    cols_ = [(240, 240, 235), (240, 240, 235), (40, 40, 40), (40, 40, 40), (220, 120, 40), (220, 120, 40), (240, 240, 235), (40, 40, 40), (220, 120, 40)]
    step = (tw - 20) / 9
    for i in range(9):
        cx = tx + 10 + step * i + step / 2; c = cols_[i]
        top = y + 46 if on[i] else y + 54
        rr(d, (cx - 22, top, cx + 22, top + 64), 5, fill=c, outline=(150, 150, 150))
        d.rectangle((cx - 22, top + (50 if on[i] else 0), cx + 22, top + (64 if on[i] else 14)), fill=tuple(max(0, v - 50) for v in c))
        ctext(d, cx, y + 124, fts[i], B(14), TXT); ctext(d, cx, y + 142, 'LIGADA' if on[i] else 'desl', R(12), TXT2 if on[i] else TXT3)
    y += bh + 10
    vib = [('VibOn', 'LIGA', 1, 'b'), ('VibType', 'TIPO', 1, ['V1', 'V2', 'V3', 'C1', 'C2', 'C3'])]
    bw, bh = block(d, x0, y, 'VIBRATO', vib)
    les = [('RotaryOn', 'LIGA', 1, 'b'), ('RotaryFast', 'RAPIDO', 0, 'b'), ('LeslieSlow', 'LENTO', 0.83, 'txt:0.83 Hz'), ('LeslieFast', 'RAPIDO HZ', 6.7, 'txt:6.70 Hz'),
           ('LeslieAccel', 'ACELERACAO', 0.5, 'txt:1950 ms'), ('LeslieBalance', 'CORNETA / TAMBOR', 0.5, 'pct'), ('LeslieMics', 'MICROFONES', 0.5, 'pct'), ('RotaryDrive', 'SATURACAO', 0.2, 'pct')]
    block(d, x0 + bw + 10, y, 'LESLIE', les); y += bh + 10
    lp = [('', 'FREIO', 0, 'txt:DESL'), ('', 'DISTANCIA DO MIC', 0, 'txt:60 cm')]
    bw, bh = block(d, x0, y, 'FREIO E MIC', lp, kind='prop')
    rx = x0 + bw + 10; rw = 1600 - rx
    block(d, rx, y, 'PERCUSSAO, CLIQUE, VAZAMENTO: so no B3 (escondidos)', [], collapsed=True, w=rw)
    rr(d, (rx, y + 44, rx + rw, y + bh), 7, fill=(20, 20, 22), outline=LINE)
    d.text((rx + 14, y + 56), 'Como fica cada modelo:', font=B(14), fill=TXT2)
    for i, t in enumerate(('B3: 9 drawbars, percussao, roda de tons, clique', 'VOX: drawbars no estilo do Continental', 'FARFISA: abas liga/desliga (aba ligada = drawbar no 8)',
                           'PIPE 1 e 2: registros com nomes de tubos (bordao, principal, flauta)')):
        d.text((rx + 14, y + 78 + i * 18), '- ' + t, font=R(13), fill=TXT3)
    allit = sec + vib + les
    tier_panel(d, 'MACROS · ORGAO A (5/8)', 'SECAO', 'VOLUME', 'OrganGain', 'OrganGain = 0.0 dB',
               [('VOLUME', ''), ('ABA 16\'', ''), ('ABA 8\'', ''), ('LESLIE RAPIDO', ''), ('SATURACAO', '')], 5, count(allit), macros_kind='new')
    return save(img, '6-orgao-farfisa.png')

if __name__ == '__main__':
    for f in (p1_final, p2_fm4, p3_wavetable, p4_fx, p5_mod, p6_farfisa): print(f())
