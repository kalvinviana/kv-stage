# Esboço 2 da tela BOUTIQUE: aplica a revisão profissional onde dá.
# Verde/âmbar/azul = tier. Contorno tracejado ciano = NOVO NA TELA (só interface/HISE).
# Contorno tracejado lilás = PROPOSTO · MOTOR (precisa de DSP/parâmetros novos).
import json, math, sys, os
from PIL import Image, ImageDraw, ImageFont

AQUI = os.path.dirname(os.path.abspath(__file__))
P = {p['name']: p for p in json.load(open(os.path.join(AQUI, 'params.json'), encoding='utf-8'))}
OUT = sys.argv[1] if len(sys.argv) > 1 else os.path.join(AQUI, 'saida')
# Fontes: Linux (Liberation/DejaVu) ou Windows (Arial/Consolas/Segoe).
def _fonte(*nomes):
    pastas = ['/usr/share/fonts/truetype/', 'C:/Windows/Fonts/', '/Library/Fonts/', '/System/Library/Fonts/']
    for n in nomes:
        for p in pastas:
            if os.path.exists(p + n): return p + n
    return None
_FB = _fonte('liberation/LiberationSans-Bold.ttf', 'arialbd.ttf')
_FR = _fonte('liberation/LiberationSans-Regular.ttf', 'arial.ttf')
_FM = _fonte('dejavu/DejaVuSansMono.ttf', 'consola.ttf')
_FMB = _fonte('dejavu/DejaVuSansMono-Bold.ttf', 'consolab.ttf')
_FDB = _fonte('dejavu/DejaVuSans-Bold.ttf', 'seguisym.ttf', 'arialbd.ttf')
def _tt(f, s): return ImageFont.truetype(f, s) if f else ImageFont.load_default()
B = lambda s: _tt(_FB, s)
R = lambda s: _tt(_FR, s)
M = lambda s: _tt(_FM, s)
MB = lambda s: _tt(_FMB, s)
DB = lambda s: _tt(_FDB, s)
CX0 = 234

W, H = 1920, 1080
RED, RED2, REDD, ACC = (220, 47, 53), (184, 30, 37), (125, 18, 22), (255, 96, 86)
BG, PANEL, PANEL2, LINE = (16, 16, 17), (30, 30, 33), (40, 40, 44), (72, 72, 78)
TXT, TXT2, TXT3 = (250, 250, 250), (214, 214, 220), (160, 160, 168)
TC = {'stage_macro': (255, 176, 32), 'stage_visible': (60, 203, 106), 'advanced_only': (74, 155, 255)}
TT = {'stage_macro': 'MACRO DO STAGE', 'stage_visible': 'PAINEL DO STAGE', 'advanced_only': 'SO NO BOUTIQUE'}
NEW, PROP = (80, 220, 210), (190, 140, 255)

def ctext(d, x, y, t, f, c): d.text((x - d.textlength(t, font=f) / 2, y), t, font=f, fill=c)
def rr(d, b, r, **k): d.rounded_rectangle(b, r, **k)
def wrap(d, text, f, mw):
    out, cur = [], ''
    for w in text.split(' '):
        t = (cur + ' ' + w).strip()
        if d.textlength(t, font=f) <= mw or not cur: cur = t
        else: out.append(cur); cur = w
    return out + ([cur] if cur else [])
DEV = True
def dashed_rect(d, b, col, dash=9, gap=6, w=2):
    if not DEV and col in (NEW, PROP): return
    x0, y0, x1, y1 = b
    for (a, c) in (((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))):
        L = math.hypot(c[0] - a[0], c[1] - a[1]); n = int(L // (dash + gap)) + 1
        for i in range(n):
            s = i * (dash + gap) / L; e = min(1, (i * (dash + gap) + dash) / L)
            d.line((a[0] + (c[0] - a[0]) * s, a[1] + (c[1] - a[1]) * s, a[0] + (c[0] - a[0]) * e, a[1] + (c[1] - a[1]) * e), fill=col, width=w)
def grad(img, b, c1, c2):
    d = ImageDraw.Draw(img); x0, y0, x1, y1 = b
    for y in range(y0, y1):
        t = (y - y0) / max(1, y1 - y0 - 1); d.line((x0, y, x1, y), fill=tuple(int(c1[i] + (c2[i] - c1[i]) * t) for i in range(3)))
def tag(d, x, y, t, col, right=False):
    if not DEV and col in (NEW, PROP): return 0
    f = B(11); w = d.textlength(t, font=f) + 12
    if right: x -= w
    rr(d, (x, y, x + w, y + 17), 3, fill=(12, 12, 12), outline=col); d.text((x + 6, y + 2), t, font=f, fill=col)
    return w

# ---------- unidades reais ----------
def db(v): return '-inf dB' if v <= 0.0005 else ('%+.1f dB' % (20 * math.log10(v)))
def tm(v): return ('%d ms' % round(v * 1000)) if v < 1 else ('%.2f s' % v if v < 10 else '%.1f s' % v)
def hz(v): return ('%.1f kHz' % (v / 1000)) if v >= 1000 else ('%.0f Hz' % v if v >= 10 else '%.2f Hz' % v)
def pct(v): return '%d %%' % round(v * 100)
def pan(v): return 'C' if abs(v) < 0.01 else ('L%d' % round(-v * 100) if v < 0 else 'R%d' % round(v * 100))
UNIT = {'db': db, 'tm': tm, 'hz': hz, 'pct': pct, 'pan': pan,
        'semi': lambda v: '%+d semi' % v, 'cent': lambda v: '%+d cent' % v if v else '0 cent', 'cents': lambda v: '%d cent' % v,
        'bpm': lambda v: '%d bpm' % v, 'ms': lambda v: '%d ms' % v, 'dbr': lambda v: '%+.1f dB' % v,
        'int': lambda v: '%d' % v, 'oct': lambda v: '%d oct' % v}

# ---------- células ----------
CW, CH = 100, 124
def knob(d, x, y, frac, val, label, tier=None, show_tier=False, sel=False, unit_ok=True):
    cx, cy, r = x + CW // 2, y + 38, 24
    if sel: rr(d, (x + 3, y + 3, x + CW - 3, y + CH - 3), 7, outline=(255, 255, 255), width=2)
    d.ellipse((cx - r - 6, cy - r - 6, cx + r + 6, cy + r + 6), fill=(10, 10, 10))
    d.arc((cx - r - 3, cy - r - 3, cx + r + 3, cy + r + 3), 135, 405, fill=(64, 64, 70), width=5)
    if frac > 0.002: d.arc((cx - r - 3, cy - r - 3, cx + r + 3, cy + r + 3), 135, 135 + 270 * frac, fill=RED, width=5)
    d.ellipse((cx - r + 5, cy - r + 5, cx + r - 5, cy + r - 5), fill=(54, 54, 58), outline=(90, 90, 96))
    a = math.radians(135 + 270 * frac)
    d.line((cx + math.cos(a) * 5, cy + math.sin(a) * 5, cx + math.cos(a) * (r - 7), cy + math.sin(a) * (r - 7)), fill=TXT, width=3)
    ctext(d, cx, y + 72, val, MB(13), (255, 214, 120) if not unit_ok else TXT2)
    for i, ln in enumerate(wrap(d, label, B(14), CW - 6)[:2]): ctext(d, cx, y + 90 + i * 15, ln, B(14), TXT)
    if tier and (show_tier or sel): d.ellipse((x + CW - 15, y + 7, x + CW - 6, y + 16), fill=TC[tier])
def sel_box(d, x, y, val, label, tier=None, show_tier=False, sel=False):
    cx = x + CW // 2
    if sel: rr(d, (x + 3, y + 3, x + CW - 3, y + CH - 3), 7, outline=(255, 255, 255), width=2)
    rr(d, (x + 6, y + 22, x + CW - 6, y + 54), 4, fill=(4, 4, 4), outline=(84, 84, 90))
    f = MB(15)
    while d.textlength(val, font=f) > CW - 30 and f.size > 9: f = MB(f.size - 1)
    ctext(d, cx, y + 38 - f.size // 2 - 1, val, f, TXT)
    d.text((x + 10, y + 30), '<', font=MB(12), fill=TXT3); d.text((x + CW - 18, y + 30), '>', font=MB(12), fill=TXT3)
    for i, ln in enumerate(wrap(d, label, B(14), CW - 6)[:3]): ctext(d, cx, y + 66 + i * 15, ln, B(14), TXT)
    if tier and (show_tier or sel): d.ellipse((x + CW - 15, y + 7, x + CW - 6, y + 16), fill=TC[tier])
def button(d, x, y, on, label, tier=None, show_tier=False, sel=False):
    cx = x + CW // 2
    if sel: rr(d, (x + 3, y + 3, x + CW - 3, y + CH - 3), 7, outline=(255, 255, 255), width=2)
    d.ellipse((cx - 6, y + 12, cx + 6, y + 24), fill=(255, 60, 50) if on else (78, 24, 24))
    rr(d, (cx - 32, y + 30, cx + 32, y + 56), 4, fill=(8, 8, 8), outline=(84, 84, 90))
    ctext(d, cx, y + 35, 'ON' if on else 'OFF', MB(13), TXT if on else TXT3)
    for i, ln in enumerate(wrap(d, label, B(14), CW - 6)[:3]): ctext(d, cx, y + 66 + i * 15, ln, B(14), TXT)
    if tier and (show_tier or sel): d.ellipse((x + CW - 15, y + 7, x + CW - 6, y + 16), fill=TC[tier])

def cell(d, x, y, it, show_tier=False, sel_name=None):
    # it = (param, rótulo, valor, unidade|lista|'b')
    name, label, v, u = it
    p = P.get(name); tier = p['tier'] if p else None
    sel = name == sel_name
    if u == 'b': return button(d, x, y, v >= 0.5, label, tier, show_tier, sel)
    if isinstance(u, list): return sel_box(d, x, y, u[int(v)], label, tier, show_tier, sel)
    if isinstance(u, str) and u.startswith('txt:'): return sel_box(d, x, y, u[4:], label, tier, show_tier, sel)
    lo, hi = (p['min'], p['max']) if p else (0, 1)
    frac = (v - lo) / (hi - lo) if hi > lo else 0
    if u == 'tm' and hi > 1: frac = math.log1p(v * 20) / math.log1p(hi * 20)      # curva exp de tempo
    if u == 'hz' and lo > 0: frac = math.log(v / lo) / math.log(hi / lo)        # curva log de frequência
    knob(d, x, y, frac, UNIT[u](v) if u in UNIT else str(v), label, tier, show_tier, sel)

def block(d, x, y, title, items, cols=None, kind=None, show_tier=False, sel=None, collapsed=False, note=None, w=None):
    cols = cols or len(items)
    bw = w or (cols * CW + 20); rows = math.ceil(len(items) / cols) if items else 0
    bh = 34 if collapsed else 36 + rows * CH + 8
    rr(d, (x, y, x + bw, y + bh), 7, fill=PANEL, outline=LINE)
    if kind == 'new': dashed_rect(d, (x, y, x + bw, y + bh), NEW)
    if kind == 'prop': dashed_rect(d, (x, y, x + bw, y + bh), PROP)
    d.text((x + 28, y + 8), title, font=B(15), fill=ACC)
    d.text((x + 9, y + 6), '▸' if collapsed else '▾', font=DB(15), fill=TXT3)
    rx = x + bw - 10
    if kind == 'new': rx -= tag(d, rx, y + 8, 'NOVO NA TELA', NEW, right=True) + 6
    if kind == 'prop': rx -= tag(d, rx, y + 8, 'PROPOSTO · MOTOR', PROP, right=True) + 6
    if note: tag(d, rx, y + 8, note, TXT3, right=True)
    if collapsed: return bw, bh
    d.line((x + 8, y + 32, x + bw - 8, y + 32), fill=LINE)
    for i, it in enumerate(items):
        cell(d, x + 10 + (i % cols) * CW, y + 36 + (i // cols) * CH, it, show_tier, sel)
    return bw, bh

# ---------- moldura comum ----------
TABS = ['PIANO', 'ORGAO', 'SYNTH · SOM', 'SYNTH · MOVIMENTO', 'SYNTH · SAIDA', 'EFEITOS', 'AMP · MASTER · MIDI']
def frame(title, tab, left_title, left_items, left_sel, edit_tier=False, ab='A', dev=True, dirty=False, tag_txt='ESBOCO 2'):
    img = Image.new('RGB', (W, H), BG); d = ImageDraw.Draw(img)
    grad(img, (0, 0, W, 64), RED, RED2); d.line((0, 64, W, 64), fill=REDD, width=2)
    rr(d, (14, 12, 196, 52), 6, fill=(14, 14, 14)); ctext(d, 105, 22, '<  VOLTAR AO STAGE', B(16), TXT)
    d.text((214, 9), 'BOUTIQUE', font=B(32), fill=(255, 255, 255))
    d.text((392, 21), title, font=B(18), fill=(255, 232, 230))
    if dev:
        rr(d, (1398, 12, 1660, 52), 4, fill=(8, 8, 8)); d.text((1410, 22), 'PROG A 3: Royal Grand Stage', font=M(14), fill=TXT)
    else:
        rr(d, (1290, 12, 1660, 52), 4, fill=(8, 8, 8)); d.text((1302, 22), '<', font=MB(16), fill=TXT); d.text((1640, 22), '>', font=MB(16), fill=TXT)
        d.text((1326, 22), 'PROG A 3: Royal Grand Stage' + (' *' if dirty else ''), font=M(14), fill=TXT)
        if dirty: d.text((1326, 38), 'alterado, nao salvo', font=R(10), fill=(255, 214, 120))
    rr(d, (1670, 12, 1790, 52), 4, fill=(8, 8, 8)); d.text((1682, 22), 'CPU 18%', font=MB(14), fill=(120, 230, 140))
    d.text((1802, 21), tag_txt, font=B(16), fill=(255, 232, 230))
    d.rectangle((0, 66, W, 108), fill=(24, 24, 27))
    x = 14
    for t in TABS:
        tw = d.textlength(t, font=B(14)) + 26; act = t == tab
        rr(d, (x, 72, x + tw, 104), 5, fill=RED if act else (44, 44, 48)); ctext(d, x + tw / 2, 80, t, B(14), TXT if act else TXT2); x += tw + 5
    # barra de ferramentas (só tela)
    x = 1120
    for t in ('DESFAZER', 'REFAZER'):
        tw = d.textlength(t, font=B(13)) + 20; rr(d, (x, 72, x + tw, 104), 5, fill=(10, 10, 10), outline=LINE); ctext(d, x + tw / 2, 81, t, B(13), TXT); x += tw + 5
    rr(d, (x, 72, x + 64, 104), 5, fill=(10, 10, 10), outline=LINE)
    rr(d, (x + 3, 75, x + 31, 101), 4, fill=RED if ab == 'A' else (10, 10, 10)); ctext(d, x + 17, 81, 'A', B(14), TXT)
    rr(d, (x + 33, 75, x + 61, 101), 4, fill=RED if ab == 'B' else (10, 10, 10)); ctext(d, x + 47, 81, 'B', B(14), TXT); x += 69
    for t in ('COPIAR', 'COLAR'):
        tw = d.textlength(t, font=B(13)) + 20; rr(d, (x, 72, x + tw, 104), 5, fill=(10, 10, 10), outline=LINE); ctext(d, x + tw / 2, 81, t, B(13), TXT); x += tw + 5
    rr(d, (x, 72, x + 200, 104), 5, fill=(6, 6, 6), outline=LINE); d.text((x + 10, 80), 'BUSCAR ajuste...', font=M(13), fill=TXT3); x += 205
    rr(d, (x, 72, W - 14, 104), 5, fill=(TC['stage_macro'] if edit_tier else (10, 10, 10)), outline=LINE)
    ctext(d, (x + W - 14) / 2, 81, 'EDITAR TIER: ' + ('LIGADO' if edit_tier else 'DESL'), B(13), (0, 0, 0) if edit_tier else TXT)
    if dev: dashed_rect(d, (1116, 69, W - 11, 107), NEW, w=1)
    # coluna esquerda
    rr(d, (12, 118, 222, H - 46), 7, fill=PANEL, outline=LINE)
    d.text((24, 128), left_title, font=B(15), fill=ACC); d.line((24, 150, 210, 150), fill=LINE)
    ly, step = 158, min(54, (H - 60 - 158) // max(1, len(left_items)))
    for i, (n, note) in enumerate(left_items):
        if i == left_sel: rr(d, (18, ly - 4, 216, ly + step - 8), 5, fill=RED)
        d.text((28, ly), '%2d  %s' % (i + 1, n), font=MB(15), fill=TXT)
        if note and step >= 38: d.text((58, ly + 19), note, font=R(13), fill=(255, 232, 230) if i == left_sel else TXT3)
        ly += step
    # legenda de baixo
    d.rectangle((0, H - 38, W, H), fill=(24, 24, 27)); x = 16
    for t in ('stage_macro', 'stage_visible', 'advanced_only'):
        d.ellipse((x, H - 26, x + 11, H - 15), fill=TC[t]); d.text((x + 17, H - 28), TT[t], font=B(13), fill=TXT); x += 180
    if dev:
        dashed_rect(d, (x, H - 30, x + 26, H - 12), NEW); d.text((x + 34, H - 28), 'NOVO NA TELA: so interface, da para fazer no HISE', font=B(13), fill=NEW); x += 420
        dashed_rect(d, (x, H - 30, x + 26, H - 12), PROP); d.text((x + 34, H - 28), 'PROPOSTO · MOTOR: precisa de som novo no motor', font=B(13), fill=PROP); x += 400
    else:
        rr(d, (x, H - 31, x + 26, H - 11), 3, fill=(60, 60, 64)); d.text((x + 34, H - 28), 'cinza = em desenvolvimento (nao toca ainda)', font=B(13), fill=TXT3); x += 380
        rr(d, (x, H - 33, x + 150, H - 8), 4, fill=(10, 10, 10), outline=LINE); d.text((x + 10, H - 28), 'MODO DEV: DESL', font=B(12), fill=TXT3); x += 170
    d.text((x, H - 28), 'Valores de exemplo.', font=R(13), fill=TXT3)
    return img, d

# ---------- painel direito (tier contextual) ----------
def tier_panel(d, ctx_title, sel_block, sel_label, sel_name, sel_val, macros, slots_used, counts, macros_kind=None, edit=False):
    x0, x1 = 1612, W - 12
    rr(d, (x0, 118, x1, H - 46), 7, fill=PANEL, outline=LINE)
    d.text((x0 + 14, 128), 'TIER / EXPOSICAO NO STAGE', font=B(15), fill=ACC); d.line((x0 + 14, 150, x1 - 14, 150), fill=LINE)
    rr(d, (x0 + 14, 160, x1 - 14, 228), 5, fill=(4, 4, 4))
    d.text((x0 + 24, 166), sel_block, font=B(13), fill=TXT3)
    d.text((x0 + 24, 184), sel_label, font=MB(17), fill=TXT)
    d.text((x0 + 24, 207), sel_val, font=M(13), fill=TXT2)
    y = 238; st = P[sel_name]['tier'] if sel_name in P else 'advanced_only'
    for t in ('stage_macro', 'stage_visible', 'advanced_only'):
        d.ellipse((x0 + 18, y + 1, x0 + 34, y + 17), outline=TXT2, width=2)
        if t == st: d.ellipse((x0 + 23, y + 6, x0 + 29, y + 12), fill=TXT)
        d.ellipse((x0 + 44, y + 4, x0 + 54, y + 14), fill=TC[t]); d.text((x0 + 62, y), TT[t], font=B(14), fill=TXT); y += 26
    y += 6
    d.text((x0 + 14, y), ctx_title, font=B(13), fill=TXT3)
    if macros_kind == 'prop': tag(d, x1 - 14, y - 2, 'PROPOSTO', PROP, right=True)
    if macros_kind == 'new': tag(d, x1 - 14, y - 2, 'NOVO', NEW, right=True)
    y += 22
    for i in range(8):
        lab = macros[i] if i < len(macros) else None
        rr(d, (x0 + 14, y, x1 - 14, y + 26), 4, fill=(14, 14, 14) if lab else (22, 22, 24), outline=LINE)
        d.text((x0 + 22, y + 5), '%d' % (i + 1), font=MB(13), fill=TC['stage_macro'] if lab else TXT3)
        if lab:
            d.text((x0 + 42, y + 5), lab[0], font=B(13), fill=TXT)
            d.text((x1 - 22 - d.textlength(lab[1], font=M(11)), y + 7), lab[1], font=M(11), fill=TXT3)
        else: d.text((x0 + 42, y + 5), 'vaga livre', font=R(13), fill=TXT3)
        y += 30
    d.text((x0 + 14, y + 2), 'clique: renomear, faixa, curva, tirar', font=R(12), fill=TXT3); y += 24
    d.text((x0 + 14, y), 'NESTA PAGINA (clique para filtrar)', font=B(13), fill=TXT3); y += 20
    for t in ('stage_macro', 'stage_visible', 'advanced_only'):
        rr(d, (x0 + 14, y, x1 - 14, y + 24), 4, fill=(14, 14, 14), outline=LINE)
        d.ellipse((x0 + 22, y + 7, x0 + 32, y + 17), fill=TC[t]); d.text((x0 + 40, y + 4), TT[t], font=B(13), fill=TXT)
        d.text((x1 - 40, y + 4), '%3d' % counts.get(t, 0), font=MB(13), fill=TXT); y += 28
    by = H - 46 - 4 * 44 - 70
    rr(d, (x0 + 14, by, x1 - 14, by + 58), 6, fill=RED)
    ctext(d, (x0 + x1) / 2, by + 9, 'PROMOVER SELECIONADO', B(15), TXT); ctext(d, (x0 + x1) / 2, by + 31, 'A MACRO DO STAGE', B(15), TXT)
    by += 68
    for t in ('TESTAR ALIAS', 'BENCH CPU', 'SALVAR PRESET', 'RESTAURAR ORIGINAL'):
        rr(d, (x0 + 14, by, x1 - 14, by + 36), 5, fill=(10, 10, 10), outline=LINE); ctext(d, (x0 + x1) / 2, by + 9, t, B(14), TXT); by += 44

def count(items):
    c = {}
    for it in items:
        if it[0] in P: c[P[it[0]]['tier']] = c.get(P[it[0]]['tier'], 0) + 1
    return c

def header(d, chips, chip_label, inst=None, text=''):
    x0, x1, y = CX0, 1600, 118
    rr(d, (x0, y, x1, y + 46), 7, fill=PANEL2); x = x0 + 12
    if chips:
        d.text((x, y + 14), chip_label, font=B(14), fill=TXT3); x += d.textlength(chip_label, font=B(14)) + 10
        for i, n in enumerate(chips):
            tw = d.textlength(n, font=B(14)) + 22
            rr(d, (x, y + 8, x + tw, y + 38), 5, fill=RED if i == 0 else (10, 10, 10), outline=LINE); ctext(d, x + tw / 2, y + 15, n, B(14), TXT); x += tw + 5
        x += 12
    if inst:
        d.text((x, y + 14), 'INSTRUMENTO', font=B(14), fill=TXT3); x += 108
        rr(d, (x, y + 8, x + 170, y + 38), 4, fill=(4, 4, 4)); d.text((x + 12, y + 14), '<  ' + inst + '  >', font=MB(15), fill=TXT); x += 184
    for i, ln in enumerate(wrap(d, text, R(14), x1 - x - 12)[:2]):
        d.text((x, y + (15 if len(wrap(d, text, R(14), x1 - x - 12)) == 1 else 6) + i * 18), ln, font=R(14), fill=TXT2)

# ---------- visualização ----------
def viz_panel(d, x, y, w, h, title, kind, live=False):
    rr(d, (x, y, x + w, y + h), 7, fill=(8, 10, 10), outline=LINE)
    dashed_rect(d, (x, y, x + w, y + h), PROP if live else NEW)
    d.text((x + 10, y + 7), title, font=B(13), fill=TXT2)
    tag(d, x + w - 8, y + 6, 'AO VIVO · MOTOR' if live else 'DESENHADO', PROP if live else NEW, right=True)
    gx0, gy0, gx1, gy1 = x + 10, y + 30, x + w - 10, y + h - 10
    for i in range(1, 4): d.line((gx0, gy0 + (gy1 - gy0) * i / 4, gx1, gy0 + (gy1 - gy0) * i / 4), fill=(30, 36, 36))
    for i in range(1, 6): d.line((gx0 + (gx1 - gx0) * i / 6, gy0, gx0 + (gx1 - gx0) * i / 6, gy1), fill=(30, 36, 36))
    G = (110, 240, 160); pts = []
    if kind == 'saw':
        for i in range(200):
            t = i / 199 * 2.0; ph = t % 1
            s = (1 - 2 * ph) * 0.8 + 0.35 * (1 if ph < 0.35 else -1) * 0.5
            pts.append((gx0 + (gx1 - gx0) * i / 199, (gy0 + gy1) / 2 - s * (gy1 - gy0) * 0.42))
    elif kind == 'filter':
        fc, q = 1200, 0.35
        for i in range(200):
            f = 20 * (1000 ** (i / 199)); r = f / fc
            mag = 1 / math.sqrt((1 - r * r) ** 2 + (r / (0.707 - 0.6 * q + 0.05)) ** 2); mag = mag ** 2
            dbv = max(-48, 20 * math.log10(mag + 1e-9))
            pts.append((gx0 + (gx1 - gx0) * i / 199, gy0 + (gy1 - gy0) * (1 - (dbv + 48) / 66)))
        d.text((gx0 + 4, gy1 - 16), '20 Hz', font=M(11), fill=TXT3); d.text((gx1 - 50, gy1 - 16), '20 kHz', font=M(11), fill=TXT3)
        d.text((gx0 + (gx1 - gx0) * math.log(1200 / 20) / math.log(1000) - 20, gy0 + 2), '1.2 kHz', font=M(11), fill=(255, 214, 120))
    elif kind == 'env':
        A, D_, S, Rl = 0.005, 0.6, 0.6, 0.4; tot = A + D_ + 0.6 + Rl
        def X(t): return gx0 + (gx1 - gx0) * t / tot
        def Y(v): return gy1 - (gy1 - gy0) * v * 0.92
        pts = [(X(0), Y(0)), (X(A), Y(1))]
        for i in range(1, 30): t = A + D_ * i / 29; pts.append((X(t), Y(S + (1 - S) * math.exp(-4 * i / 29))))
        pts += [(X(A + D_ + 0.6), Y(S))]
        for i in range(1, 20): pts.append((X(A + D_ + 0.6 + Rl * i / 19), Y(S * math.exp(-4 * i / 19))))
        fe = [(x_, y_ + (gy1 - y_) * 0.45) for (x_, y_) in pts]
        d.line(fe, fill=(255, 176, 32), width=2)
        for px, lab in ((A, 'A'), (A + D_, 'D'), (A + D_ + 0.6, 'S'), (tot, 'R')):
            d.ellipse((X(px) - 5, Y(S if lab in 'S' else (1 if lab == 'A' else S if lab == 'D' else 0)) - 5, X(px) + 5, Y(S if lab in 'S' else (1 if lab == 'A' else S if lab == 'D' else 0)) + 5), outline=TXT, width=2)
        d.text((gx1 - 150, gy0 + 2), 'volume', font=M(11), fill=G); d.text((gx1 - 90, gy0 + 2), 'filtro', font=M(11), fill=(255, 176, 32))
    elif kind == 'fft':
        import random; random.seed(3)
        for i in range(120):
            xf = i / 119; f = 20 * 1000 ** xf; h_ = 0
            for k in range(1, 40):
                hf = 110 * k
                if abs(math.log(f / hf)) < 0.04: h_ = max(h_, 1 / k ** 0.8)
            dbv = max(-72, 20 * math.log10(h_ + 0.002 + random.random() * 0.002) - (12 if f > 1200 else 0) * math.log2(max(1, f / 1200)))
            x_ = gx0 + (gx1 - gx0) * xf; d.line((x_, gy1, x_, gy1 - (gy1 - gy0) * (dbv + 72) / 72), fill=(70, 170, 120), width=3)
        return
    elif kind == 'lfo':
        for i in range(200):
            t = i / 199 * 2; v = 1 - 4 * abs((t % 1) - 0.5)
            pts.append((gx0 + (gx1 - gx0) * i / 199, (gy0 + gy1) / 2 - v * (gy1 - gy0) * 0.4))
        d.ellipse((gx0 + (gx1 - gx0) * 0.3 - 5, (gy0 + gy1) / 2 - 0.2 * (gy1 - gy0) * 0.4 * 2 - 5, gx0 + (gx1 - gx0) * 0.3 + 5, (gy0 + gy1) / 2 - 0.2 * (gy1 - gy0) * 0.8 + 5), fill=(255, 214, 120))
    elif kind == 'touch':
        for c, g, lab in (((120, 200, 255), 0.6, 'LIGHT'), (G, 1.0, 'MEDIUM'), ((255, 176, 32), 1.6, 'HEAVY')):
            q = [(gx0 + (gx1 - gx0) * i / 99, gy1 - (gy1 - gy0) * (i / 99) ** g) for i in range(100)]
            d.line(q, fill=c, width=3 if lab == 'MEDIUM' else 2)
        d.text((gx0 + 4, gy0 + 2), 'forca da nota  ->  volume', font=M(11), fill=TXT3)
        return
    elif kind == 'meter':
        labs = ['PIANO', 'SYNTH', 'ORGAO', 'MASTER']; vals = [0.62, 0.81, 0.0, 0.74]
        bw = (gx1 - gx0) / len(labs)
        for i, (l, v) in enumerate(zip(labs, vals)):
            bx = gx0 + i * bw + 10
            d.rectangle((bx, gy0 + 4, bx + 26, gy1 - 18), fill=(20, 24, 24))
            top = gy1 - 18 - (gy1 - 22 - gy0) * v
            d.rectangle((bx, top, bx + 26, gy1 - 18), fill=(90, 220, 120) if v < 0.85 else (255, 80, 60))
            d.text((bx + 34, top - 6), '%+.0f dB' % (20 * math.log10(v) if v else -99) if v else '-inf', font=M(11), fill=TXT3)
            d.text((bx, gy1 - 14), l, font=B(11), fill=TXT3)
        return
    if pts: d.line(pts, fill=G, width=2)

def save(img, name):
    os.makedirs(OUT, exist_ok=True); fn = os.path.join(OUT, name); img.save(fn, optimize=True); print(fn); return fn

MOTORS = [("ANALOG", "subtrativo classico"), ("WAVETBL", "tabelas de onda"), ("FM 2OP", "FM simples"),
          ("FM-X 8OP", "vozes do DX7 (6 op.)"), ("PHASE DIST", "fase, estilo CZ"), ("ADITIVO", "harmonicos"),
          ("GRANULAR", "graos de som"), ("FISICO", "corda, arco, sopro"), ("FM 4OP", "4 op., estilo TX81Z"),
          ("RING/AM", "anel e AM"), ("DCO", "Juno-106"), ("PPG WAVE", "PPG Wave"), ("VETOR", "Prophet VS"),
          ("LA", "Roland D-50"), ("iPD", "Casio VZ"), ("ENSEMBLE", "Solina, cordas")]

# ================= 1. SYNTH SOM · ANALOG =================
def page_synth_analog(edit_tier=False, ab='A', fn='1-synth-analog.png'):
    img, d = frame('SYNTH · SOM DA CAMADA', 'SYNTH · SOM', 'MOTORES DO SYNTH', MOTORS, 0, edit_tier, ab)
    header(d, ['A', 'B', 'C', 'D'], 'CAMADA', 'LIVRE', 'Motor ANALOG. So aparecem os blocos que este motor usa. Blocos de outro instrumento ficam em EXTRAS.')
    x0, y = CX0, 176
    vw = (1600 - x0 - 3 * 10) // 4
    for i, (t, k) in enumerate((('FORMA DE ONDA', 'saw'), ('CURVA DO FILTRO', 'filter'), ('ENVELOPES', 'env'))):
        viz_panel(d, x0 + i * (vw + 10), y, vw, 138, t, k)
    viz_panel(d, x0 + 3 * (vw + 10), y, vw, 138, 'ESPECTRO DA SAIDA', 'fft', live=True)
    y += 148
    WV = ['Saw', 'SuperSaw', 'Pulse', 'Triangle', 'Sine']
    osc = [('OscMode', 'MOTOR', 0, ['ANALOG']), ('Waveform', 'FORMA', 0, WV), ('OscCtrl', 'OSC CTRL', 0.35, 'pct'), ('Pitch', 'AFINACAO', 0, 'semi'),
           ('FineTune', 'AFINACAO FINA', 0, 'cent'), ('OscEnvAmount', 'ENV NO OSC', 0, 'pct'), ('Analog', 'DERIVA ANALOG.', 0.5, 'pct')]
    o2 = [('Osc2Level', 'OSC 2 NIVEL', 0.5, 'pct'), ('Osc2Waveform', 'OSC 2 FORMA', 1, ['SERRA', 'PULSO', 'TRI', 'SENO', 'ANEL']),
          ('Osc2Pitch', 'OSC 2 SEMITONS', -12, 'txt:-12 semi'), ('Osc2Detune', 'OSC 2 FINO', 7, 'cent'), ('SubLevel', 'SUB OSC', 0.3, 'pct'), ('NoiseLevel', 'RUIDO', 0, 'pct')]
    flt = [('FilterOn', 'LIGA', 1, 'b'), ('FilterType', 'TIPO', 1, ['LP12', 'LP24']), ('Cutoff', 'CORTE', 1200, 'hz'), ('Resonance', 'RESSONANCIA', 0.35, 'pct'),
           ('FilterEnv', 'ENV AMT', 0.45, 'pct'), ('FilterDrive', 'DRIVE', 0.2, 'pct'), ('KeyTrack', 'TECLADO', 0.5, 'pct'), ('VelFilter', 'FORCA NO FILTRO', 0.25, 'pct'),
           ('HpCutoff', 'PASSA-ALTAS', 10, 'hz'), ('HpRes', 'RES. P-ALTAS', 0, 'pct')]
    env = [('Attack', 'ATTACK', 0.005, 'tm'), ('Decay', 'DECAY', 0.6, 'tm'), ('Sustain', 'SUSTAIN', 0.6, 'pct'), ('Release', 'RELEASE', 0.4, 'tm'), ('VelAmp', 'FORCA NO VOLUME', 0.5, 'pct')]
    fe = [('FEnvOn', 'ENV PROPRIO', 0, 'b'), ('FEnvAttack', 'ATTACK', 0.01, 'tm'), ('FEnvDecay', 'DECAY', 0.8, 'tm'), ('FEnvSustain', 'SUSTAIN', 0.2, 'pct'), ('FEnvRelease', 'RELEASE', 0.5, 'tm'), ('FEnvInvertOn', 'INVERTIDO', 0, 'b')]
    st = edit_tier; sel = 'Cutoff'
    bw, bh = block(d, x0, y, 'OSCILADOR', osc, show_tier=st, sel=sel)
    block(d, x0 + bw + 10, y, 'OSC 2 / SUB / RUIDO', o2, show_tier=st, sel=sel); y += bh + 10
    bw, bh = block(d, x0, y, 'FILTRO', flt, show_tier=st, sel=sel); y += bh + 10
    bw, bh = block(d, x0, y, 'ENVELOPE DO VOLUME', env, show_tier=st, sel=sel)
    block(d, x0 + bw + 10, y, 'ENVELOPE DO FILTRO', fe, show_tier=st, sel=sel); y += bh + 10
    voz = [('VoiceMode', 'MODO DE VOZ', 0, ['POLY', 'MONO', 'LEGATO', 'DUO']), ('Unison', 'UNISON', 2, ['OFF', '1', '2', '3']), ('UniDetune', 'DETUNE', 12, 'cents'), ('Glide', 'GLIDE', 0.0, 'tm'),
           ('GlideMode', 'GLIDE SO LIGADO', 0, 'b'), ('NotePrioMode', 'PRIORIDADE', 0, ['ULTIMA', 'GRAVE', 'AGUDA'])]
    bw, bh = block(d, x0, y, 'VOZ E UNISON', voz, show_tier=st, sel=sel)
    rx = x0 + bw + 10; rw = 1600 - rx
    block(d, rx, y, 'EXTRAS: ANEL (CS-80)', [], collapsed=True, w=rw, note='EMPRESTADO')
    block(d, rx, y + 44, 'FM-X, TABELA, VARIACOES: escondidos (outro motor)', [], collapsed=True, w=rw)
    rr(d, (rx, y + 88, rx + rw, y + bh), 7, fill=(20, 20, 22), outline=LINE)
    d.text((rx + 14, y + 98), 'Blocos fechados abrem com um clique, e a tela lembra o que', font=R(14), fill=TXT3)
    d.text((rx + 14, y + 118), 'voce deixou aberto em cada motor.', font=R(14), fill=TXT3)
    allit = osc + o2 + flt + env + fe + voz
    tier_panel(d, 'MACROS DO STAGE · SYNTH A (6/8)', 'FILTRO', 'CORTE', 'Cutoff', 'Cutoff = 1.2 kHz  (curva log)',
               [('OSC CTRL', 'existe'), ('CORTE', 'existe'), ('RESSONANCIA', 'existe'), ('ENV DO FILTRO', 'existe'), ('LFO AMOUNT', 'existe'), ('VOLUME DA CAMADA', 'existe')],
               6, count(allit))
    return save(img, fn)

# ================= 2. SYNTH SOM · FM 4OP =================
def page_synth_fm4():
    img, d = frame('SYNTH · SOM DA CAMADA', 'SYNTH · SOM', 'MOTORES DO SYNTH', MOTORS, 8)
    header(d, ['A', 'B', 'C', 'D'], 'CAMADA', 'LIVRE', 'FM 4OP, estilo TX81Z: 8 algoritmos e 8 jogos de formas na TABELA, 5 razoes na VARIACAO. Diferente do FM-X 8OP.')
    x0, y = CX0, 176
    V8 = ['1:1:1:1', '1:2:3:4', 'Sino', 'Sub', 'Metal']
    hoje = [('OscMode', 'MOTOR', 8, ['', '', '', '', '', '', '', '', 'FM 4OP']), ('Waveform', 'VARIACAO (RAZOES)', 1, V8), ('Wavetable', 'ALGORITMO E FORMAS', 0, 'txt:A5 W1'),
            ('OscCtrl', 'QUANTO MODULA', 0.4, 'pct'), ('Pitch', 'AFINACAO', 0, 'semi'), ('FineTune', 'AFINACAO FINA', 0, 'cent'), ('OscEnvAmount', 'ENV NA MODULACAO', 0.3, 'pct'), ('NoiseLevel', 'RUIDO', 0, 'pct')]
    bw, bh = block(d, x0, y, 'O QUE O MOTOR TEM HOJE', hoje, note='EXISTE', sel='Wavetable')
    # diagrama do algoritmo (desenhado a partir da TABELA: so tela)
    ax = x0 + bw + 10; aw = 1600 - ax
    rr(d, (ax, y, ax + aw, y + bh), 7, fill=(8, 10, 10), outline=LINE); dashed_rect(d, (ax, y, ax + aw, y + bh), NEW)
    d.text((ax + 10, y + 7), 'ALGORITMO 5 (desenho)', font=B(13), fill=TXT2); tag(d, ax + aw - 8, y + 6, 'DESENHADO', NEW, right=True)
    cxm = ax + aw / 2
    pos = {2: (cxm - 70, y + 52), 1: (cxm - 70, y + 112), 4: (cxm + 70, y + 52), 3: (cxm + 70, y + 112)}
    for a, b_ in ((2, 1), (4, 3)): d.line((pos[a][0], pos[a][1] + 16, pos[b_][0], pos[b_][1] - 16), fill=TXT2, width=3)
    for k in (1, 3): d.line((pos[k][0], pos[k][1] + 16, pos[k][0], y + 150), fill=TXT2, width=3)
    d.line((pos[1][0], y + 150, pos[3][0], y + 150), fill=TXT2, width=3); ctext(d, cxm, y + 153, 'SAIDA', B(12), TXT3)
    for k, (px, py) in pos.items():
        rr(d, (px - 26, py - 16, px + 26, py + 16), 5, fill=RED if k in (1, 3) else (40, 40, 44), outline=TXT2); ctext(d, px, py - 8, 'OP%d' % k, B(14), TXT)
    d.arc((pos[4][0] + 18, pos[4][1] - 30, pos[4][0] + 44, pos[4][1] - 4), 180, 90, fill=(255, 176, 32), width=2)
    d.text((pos[4][0] + 40, pos[4][1] - 34), 'FB', font=B(11), fill=(255, 176, 32))
    y += bh + 10
    # operadores propostos
    ow = 1600 - x0; oh = 318
    rr(d, (x0, y, x0 + ow, y + oh), 7, fill=PANEL, outline=LINE); dashed_rect(d, (x0, y, x0 + ow, y + oh), PROP)
    d.text((x0 + 28, y + 8), 'AJUSTE POR OPERADOR', font=B(15), fill=ACC); d.text((x0 + 9, y + 6), '▾', font=DB(15), fill=TXT3)
    tag(d, x0 + ow - 10, y + 8, 'PROPOSTO · MOTOR', PROP, right=True)
    d.text((x0 + 240, y + 9), 'Hoje os 4 operadores dividem o mesmo envelope e o mesmo OSC CTRL. Aqui cada um teria os seus.', font=R(13), fill=TXT3)
    d.line((x0 + 8, y + 32, x0 + ow - 8, y + 32), fill=LINE)
    cols = ['NIVEL', 'RAZAO', 'DETUNE', 'FORMA', 'ATTACK', 'DECAY', 'SUSTAIN', 'RELEASE', 'TECLADO', 'FORCA']
    vals = [['99', '1.00', '+0', 'SENO', '1 ms', '1.2 s', '70 %', '300 ms', '0', '50 %'],
            ['72', '2.00', '+3', 'SENO', '1 ms', '400 ms', '0 %', '200 ms', '20', '80 %'],
            ['85', '3.00', '-3', 'TRI', '5 ms', '2.0 s', '60 %', '400 ms', '0', '40 %'],
            ['64', '4.00', '+0', 'SERRA', '1 ms', '150 ms', '0 %', '100 ms', '40', '90 %']]
    tx, ty = x0 + 14, y + 40; cw = (x0 + ow - 14 - tx - 80) / len(cols)
    for j, c in enumerate(cols): ctext(d, tx + 80 + cw * j + cw / 2, ty, c, B(13), TXT3)
    for i in range(4):
        ry = ty + 24 + i * 56
        rr(d, (tx, ry, x0 + ow - 14, ry + 50), 5, fill=(12, 12, 12), outline=LINE)
        d.text((tx + 14, ry + 15), 'OP%d' % (i + 1), font=B(16), fill=ACC if i in (0, 2) else TXT)
        for j, v in enumerate(vals[i]):
            cx = tx + 80 + cw * j + cw / 2
            d.arc((cx - 15, ry + 6, cx + 15, ry + 36), 135, 405, fill=(64, 64, 70), width=3)
            d.arc((cx - 15, ry + 6, cx + 15, ry + 36), 135, 135 + 270 * (0.2 + 0.07 * ((i + j) % 9)), fill=RED, width=3)
            ctext(d, cx, ry + 36, v, MB(11), TXT2)
    d.text((tx + 4, ty + 252), 'Realimentacao do OP4 propria (hoje segue o OSC CTRL)  ·  o NIVEL de cada operador pode virar macro do Stage', font=R(13), fill=TXT3)
    y += oh + 10
    flt = [('FilterOn', 'LIGA', 1, 'b'), ('FilterType', 'TIPO', 0, ['LP12']), ('Cutoff', 'CORTE', 6000, 'hz'), ('Resonance', 'RESSONANCIA', 0.1, 'pct'), ('FilterEnv', 'ENV AMT', 0.1, 'pct')]
    env = [('Attack', 'ATTACK', 0.001, 'tm'), ('Decay', 'DECAY', 2.0, 'tm'), ('Sustain', 'SUSTAIN', 0.5, 'pct'), ('Release', 'RELEASE', 0.4, 'tm')]
    bw, bh = block(d, x0, y, 'FILTRO', flt); bw2, _ = block(d, x0 + bw + 10, y, 'ENVELOPE DO VOLUME', env)
    rx = x0 + bw + bw2 + 20
    block(d, rx, y, 'OSC 2 / SUB / UNISON: so no ANALOG', [], collapsed=True, w=1600 - rx)
    block(d, rx, y + 44, 'VOZ DX7 (FM-X): so no FM-X 8OP', [], collapsed=True, w=1600 - rx)
    tier_panel(d, 'MACROS DO STAGE · SYNTH A (6/8)', 'O QUE O MOTOR TEM HOJE', 'ALGORITMO E FORMAS', 'Wavetable', 'Wavetable = 4  (A5 W1)',
               [('OSC CTRL', 'existe'), ('CORTE', 'existe'), ('RESSONANCIA', 'existe'), ('ENV DO FILTRO', 'existe'), ('LFO AMOUNT', 'existe'), ('VOLUME DA CAMADA', 'existe')],
               6, count(hoje + flt + env))
    return save(img, '2-synth-fm4op.png')

# ================= 3. PIANO acústico (dinâmico) =================
def page_piano():
    models = [("PIANO", "acustico"), ("RHODES", "-> piano eletrico"), ("SUITCASE", "-> piano eletrico"), ("WURLI", "-> piano eletrico"),
              ("CLAVINET", "-> blocos do D6"), ("CP-70", "-> piano eletrico"), ("CP-80", "-> piano eletrico")]
    img, d = frame('PIANO', 'PIANO', 'MODELOS DO PIANO', models, 0)
    header(d, ['A', 'B', 'C'], 'CAMADA', None, 'Piano acustico: so os blocos dele. Rhodes, Wurli e CP mostram PIANO ELETRICO; Clavinet mostra o D6.')
    x0, y = CX0, 176
    vw = (1600 - x0 - 10) // 2
    viz_panel(d, x0, y, vw, 150, 'CURVA DE TOQUE (TOUCH)', 'touch')
    viz_panel(d, x0 + vw + 10, y, vw, 150, 'NIVEL POR SECAO (folga ate o corte)', 'meter', live=True); y += 162
    sec = [('PianoOn', 'LIGA', 1, 'b'), ('PianoGain', 'VOLUME', 1.0, 'db'), ('PianoPan', 'PAN', 0, 'pan'), ('PianoOctave', 'OITAVA', 0, 'txt:+0 oct'),
           ('PianoModel', 'MODELO', 0, ['PIANO']), ('PianoTimbre', 'TIMBRE', 1, ['SOFT', 'MID']), ('PianoKeyLow', 'TECLA GRAVE', 21, 'txt:A0'), ('PianoKeyHigh', 'TECLA AGUDA', 108, 'txt:C8')]
    toq = [('PianoTouch', 'TOQUE', 1, ['LIGHT', 'MEDIUM']), ('PianoDynComp', 'COMP. DINAMICA', 0, ['OFF']), ('PianoUnison', 'UNISON', 0, ['OFF']),
           ('PianoStrRes', 'RESS. CORDAS', 1, 'b'), ('PianoSoftRel', 'SOLTURA SUAVE', 0, 'b'), ('PianoPedalNoise', 'RUIDO PEDAL', 0.5, 'pct')]
    sol = [('PianoRelease', 'RELEASE', 0.5, 'pct'), ('PianoSustain', 'CAUDA', 1, 'pct'), ('PianoReleaseNoise', 'SOM SOLTURA', 0.5, 'pct')]
    cor = [('PianoResonance', 'RESSONANCIA', 0.5, 'pct'), ('PianoSoundboard', 'TAMPO', 0.3, 'pct'), ('PianoBodyIR', 'IR DO CORPO', 0, 'txt:nenhum'), ('PianoBodyMix', 'MISTURA CORPO', 0.5, 'pct')]
    img_ = [('PianoWidth', 'ESTEREO', 1, 'pct'), ('PianoBassMono', 'GRAVE CENTRO', 1, 'pct')]
    cal = [('PianoWarmth', 'CALOR', 0.5, 'pct'), ('PianoWarmthChar', 'VALV / FITA / TRAFO', 0, ['VALVULA'])]
    sel = 'PianoResonance'
    bw, bh = block(d, x0, y, 'SECAO', sec, sel=sel); y += bh + 10
    bw, bh = block(d, x0, y, 'TOQUE E ACUSTICA', toq, sel=sel); block(d, x0 + bw + 10, y, 'SOLTURA', sol, sel=sel); y += bh + 10
    bw, bh = block(d, x0, y, 'CORPO', cor, sel=sel); bw2, _ = block(d, x0 + bw + 10, y, 'IMAGEM', img_, sel=sel)
    block(d, x0 + bw + bw2 + 20, y, 'CALOR', cal, sel=sel); y += bh + 10
    bw, _ = block(d, x0, y, 'CAMADAS A / B / C (volumes)', [], collapsed=True, w=440)
    block(d, x0 + bw + 10, y, 'MICROFONES E CAMADAS DE FORCA DA AMOSTRA', [], collapsed=True, w=1600 - x0 - bw - 10, kind='prop')
    tier_panel(d, 'MACROS · PIANO A (2/8)', 'CORPO', 'RESSONANCIA', 'PianoResonance', 'PianoResonance = 50 %',
               [('VOLUME', 'novo'), ('CALOR', 'novo')], 2, count(sec + toq + sol + cor + img_ + cal), macros_kind='new')
    return save(img, '3-piano-acustico.png')

# ================= 4. ÓRGÃO com EDITAR TIER e conflito de macro =================
def page_organ():
    models = [("B3", "Hammond"), ("VOX", "Continental"), ("FARFISA", "Compact"), ("PIPE 1", "tubos"), ("PIPE 2", "tubos")]
    img, d = frame('ORGAO', 'ORGAO', 'MODELOS DO ORGAO', models, 0, edit_tier=True)
    header(d, ['A', 'B'], 'CAMADA', None, 'EDITAR TIER ligado: as bolinhas aparecem em todos os ajustes. Clique numa bolinha para trocar o tier.')
    x0, y = CX0, 176
    sec = [('OrganOn', 'LIGA', 1, 'b'), ('OrganGain', 'VOLUME', 1.0, 'db'), ('OrganPan', 'PAN', 0, 'pan'), ('OrganOctave', 'OITAVA', 0, 'txt:+0 oct'), ('OrganModel', 'MODELO', 0, ['B3'])]
    bw, bh = block(d, x0, y, 'SECAO', sec, show_tier=True)
    # drawbars
    dx = x0 + bw + 10; dw = 1600 - dx; rr(d, (dx, y, dx + dw, y + bh), 7, fill=PANEL, outline=LINE)
    d.text((dx + 28, y + 8), 'DRAWBARS', font=B(15), fill=ACC); d.text((dx + 9, y + 6), '▾', font=DB(15), fill=TXT3); d.line((dx + 8, y + 32, dx + dw - 8, y + 32), fill=LINE)
    fts = ["16'", "5 1/3'", "8'", "4'", "2 2/3'", "2'", "1 3/5'", "1 1/3'", "1'"]; vals = [8, 8, 8, 6, 0, 0, 0, 0, 3]
    step = (dw - 20) / 9
    for i in range(9):
        cx = dx + 10 + step * i + step / 2
        rr(d, (cx - 6, y + 44, cx + 6, y + 120), 3, fill=(4, 4, 4), outline=(84, 84, 90))
        hy = y + 44 + 64 * vals[i] / 8
        col = (130, 75, 35) if i < 2 else (25, 25, 25) if i in (4, 6, 7) else (240, 240, 240)
        rr(d, (cx - 17, hy - 2, cx + 17, hy + 12), 3, fill=col, outline=(160, 160, 160))
        ctext(d, cx, y + 126, str(vals[i]), MB(13), TXT2); ctext(d, cx, y + 142, fts[i], B(14), TXT)
        d.ellipse((cx + 14, y + 40, cx + 23, y + 49), fill=TC['stage_visible'])
    y += bh + 10
    perc = [('PercOn', 'LIGA', 1, 'b'), ('PercThird', '3a HARM.', 1, 'b'), ('PercFast', 'RAPIDA', 1, 'b'), ('PercSoft', 'SUAVE', 0, 'b'), ('OrganPercLevel', 'PERC VOLUME', 0.5, 'pct'), ('OrganPercDecay', 'PERC DECAY', 0.5, 'pct')]
    les = [('RotaryOn', 'LIGA', 1, 'b'), ('RotaryFast', 'RAPIDO', 0, 'b'), ('RotaryDrive', 'SATURACAO', 0.2, 'pct'), ('LeslieSlow', 'LENTO', 0.83, 'txt:0.83 Hz'), ('LeslieFast', 'RAPIDO', 6.7, 'txt:6.70 Hz'),
           ('LeslieAccel', 'ACELERACAO', 0.5, 'txt:1950 ms'), ('LeslieBalance', 'CORNETA / TAMBOR', 0.5, 'pct'), ('LeslieMics', 'MICROFONES', 0.5, 'pct')]
    bw, bh = block(d, x0, y, 'PERCUSSAO (so B3)', perc, show_tier=True, sel='OrganPercLevel')
    roda = [('OrganClick', 'CLIQUE', 1, 'pct'), ('OrganLeak', 'VAZAMENTO', 0.5, 'pct'), ('VibOn', 'VIBRATO', 1, 'b'), ('VibType', 'V/C', 5, ['V1', 'V2', 'V3', 'C1', 'C2', 'C3'])]
    block(d, x0 + bw + 10, y, 'RODA DE TONS E VIBRATO', roda, show_tier=True, sel='OrganPercLevel'); y += bh + 10
    block(d, x0, y, 'LESLIE', les, show_tier=True, sel='OrganPercLevel'); y += bh + 10
    # diálogo de conflito
    dx0, dy0, dx1, dy1 = 700, 600, 1500, 1000
    rr(d, (dx0 + 8, dy0 + 8, dx1 + 8, dy1 + 8), 12, fill=(0, 0, 0))
    rr(d, (dx0, dy0, dx1, dy1), 12, fill=(26, 26, 30), outline=(255, 255, 255), width=2)
    dashed_rect(d, (dx0 + 6, dy0 + 6, dx1 - 6, dy1 - 6), NEW)
    d.text((dx0 + 24, dy0 + 18), 'PROMOVER "PERC VOLUME" A MACRO DO STAGE', font=B(20), fill=TXT)
    d.text((dx0 + 24, dy0 + 48), 'As 8 vagas de macro do orgao estao cheias. Escolha uma para substituir ou arraste para a vaga.', font=R(15), fill=TXT2)
    labs = ['VOLUME', 'DRAWBAR 16\'', 'DRAWBAR 8\'', 'DRAWBAR 4\'', 'LESLIE RAPIDO', 'SATURACAO', 'CLIQUE', 'VIBRATO']
    for i, l in enumerate(labs):
        cx = dx0 + 24 + (i % 4) * 190; cy = dy0 + 84 + (i // 4) * 62
        rr(d, (cx, cy, cx + 178, cy + 52), 6, fill=RED if i == 6 else (12, 12, 12), outline=LINE)
        d.text((cx + 10, cy + 6), 'MACRO %d' % (i + 1), font=B(12), fill=(255, 232, 230) if i == 6 else TC['stage_macro'])
        d.text((cx + 10, cy + 24), l, font=B(15), fill=TXT)
    fy = dy0 + 220
    for k, (lab, v) in enumerate((('NOME NO STAGE', 'PERC VOL'), ('FAIXA', '20 % a 90 %'), ('CURVA', 'linear  /  log  /  exp'))):
        d.text((dx0 + 24, fy + k * 40 + 6), lab, font=B(14), fill=TXT3)
        rr(d, (dx0 + 200, fy + k * 40, dx1 - 24, fy + k * 40 + 30), 4, fill=(4, 4, 4), outline=LINE); d.text((dx0 + 212, fy + k * 40 + 6), v, font=MB(14), fill=TXT)
    rr(d, (dx1 - 420, dy1 - 56, dx1 - 230, dy1 - 18), 6, fill=(12, 12, 12), outline=LINE); ctext(d, dx1 - 325, dy1 - 46, 'CANCELAR', B(15), TXT)
    rr(d, (dx1 - 220, dy1 - 56, dx1 - 24, dy1 - 18), 6, fill=RED); ctext(d, dx1 - 122, dy1 - 46, 'TROCAR CLIQUE', B(15), TXT)
    tier_panel(d, 'MACROS · ORGAO A (8/8)', 'PERCUSSAO', 'PERC VOLUME', 'OrganPercLevel', 'OrganPercLevel = 50 %',
               [(l, '') for l in labs], 8, count(sec + perc + les + roda), macros_kind='new', edit=True)
    return save(img, '4-orgao-editar-tier.png')

# ================= 5. SYNTH MOVIMENTO: matriz de modulação =================
def page_mod():
    img, d = frame('SYNTH · MOVIMENTO E MODULACAO', 'SYNTH · MOVIMENTO', 'MOTORES DO SYNTH', MOTORS, 0)
    header(d, ['A', 'B', 'C', 'D'], 'CAMADA', 'LIVRE', 'O MORPH 3x6 continua (Stage). A matriz livre e os LFOs/envelopes extras sao propostos.')
    x0, y = CX0, 176
    viz_panel(d, x0, y, 420, 150, 'LFO 1 (forma e fase)', 'lfo')
    # medidor de modulação proposto
    mx = x0 + 430; mw = 1600 - mx
    rr(d, (mx, y, mx + mw, y + 150), 7, fill=(8, 10, 10), outline=LINE); dashed_rect(d, (mx, y, mx + mw, y + 150), PROP)
    d.text((mx + 10, y + 7), 'MODULACAO AGORA (valor que chega em cada destino)', font=B(13), fill=TXT2); tag(d, mx + mw - 8, y + 6, 'AO VIVO · MOTOR', PROP, right=True)
    for i, (l, v) in enumerate((('CORTE', 0.62), ('RESSONANCIA', 0.1), ('OSC CTRL', 0.35), ('PITCH', 0.05), ('DELAY TEMPO', 0.4), ('VOLUME', 0.9))):
        yy = y + 36 + i * 18
        d.text((mx + 14, yy), l, font=B(12), fill=TXT3); d.rectangle((mx + 140, yy + 3, mx + mw - 20, yy + 13), fill=(24, 28, 28))
        d.rectangle((mx + 140, yy + 3, mx + 140 + (mw - 160) * v, yy + 13), fill=(120, 200, 255))
    y += 162
    lfo = [('LfoShape', 'FORMA', 0, ['triangle']), ('LfoRate', 'RATE', 6, 'txt:6.00 Hz'), ('LfoAmount', 'AMOUNT', 0.3, 'pct'), ('LfoDest', 'DESTINO', 0, ['CUTOFF'])]
    vib = [('VibMode', 'MODO', 1, ['none', 'ON']), ('VibRate', 'RATE', 5.4, 'txt:5.40 Hz'), ('VibDepth', 'DEPTH', 15, 'cents'), ('VibDelay', 'DELAY', 0.4, 'tm')]
    bw, bh = block(d, x0, y, 'LFO 1', lfo); bw2, _ = block(d, x0 + bw + 10, y, 'VIBRATO', vib)
    block(d, x0 + bw + bw2 + 20, y, 'MORPH 3x6 (roda, aftertouch, pedal)', [], collapsed=True, w=1600 - x0 - bw - bw2 - 20, note='EXISTE')
    bw3, _ = block(d, x0 + bw + bw2 + 20, y + 44, 'LFO 2, LFO 3, ENV 3, ENV 4', [], collapsed=True, w=1600 - x0 - bw - bw2 - 20, kind='prop')
    block(d, x0 + bw + bw2 + 20, y + 88, 'SEQUENCIA DE PASSOS / ARPEJO COM LINHAS', [], collapsed=True, w=1600 - x0 - bw - bw2 - 20, kind='prop')
    y += bh + 10
    # matriz
    mh = H - 46 - 10 - y
    rr(d, (x0, y, 1600, y + mh), 7, fill=PANEL, outline=LINE); dashed_rect(d, (x0, y, 1600, y + mh), PROP)
    d.text((x0 + 28, y + 8), 'MATRIZ DE MODULACAO (16 vagas)', font=B(15), fill=ACC); d.text((x0 + 9, y + 6), '▾', font=DB(15), fill=TXT3)
    tag(d, 1590, y + 8, 'PROPOSTO · MOTOR', PROP, right=True)
    d.line((x0 + 8, y + 32, 1592, y + 32), fill=LINE)
    cols = [('#', 40), ('LIGA', 70), ('FONTE', 220), ('DESTINO (qualquer ajuste)', 360), ('QUANTO', 300), ('CURVA', 130), ('POLARIDADE', 130)]
    cx = x0 + 14
    for t, w_ in cols: d.text((cx, y + 40), t, font=B(13), fill=TXT3); cx += w_
    rows = [('RODA', 'SYNTH A · CORTE', 0.6, 'LOG', 'UNI'), ('AFTERTOUCH', 'SYNTH A · RESSONANCIA', 0.25, 'LIN', 'UNI'),
            ('LFO 2', 'EFEITO SYNTH A · DELAY TEMPO', -0.3, 'LIN', 'BI'), ('FORCA DA NOTA', 'SYNTH A · OSC CTRL', 0.45, 'EXP', 'UNI'),
            ('ENV 3', 'SYNTH A · AFINACAO', 0.08, 'LIN', 'BI'), ('PEDAL', 'MASTER · FITA MISTURA', 0.5, 'LIN', 'UNI'),
            ('MACRO 7', 'SYNTH A · ANEL', 0.7, 'LIN', 'UNI')]
    ry = y + 62; nrows = int((mh - 70) // 34)
    for i in range(nrows):
        rr(d, (x0 + 10, ry, 1590, ry + 30), 4, fill=(14, 14, 14) if i < len(rows) else (22, 22, 24), outline=LINE)
        cx = x0 + 14
        d.text((cx + 4, ry + 6), '%d' % (i + 1), font=MB(14), fill=TXT2); cx += 40
        if i < len(rows):
            s, t, v, c, pol = rows[i]
            d.ellipse((cx + 10, ry + 9, cx + 22, ry + 21), fill=(255, 60, 50)); cx += 70
            for txt, w_ in ((s, 220), (t, 360)):
                rr(d, (cx, ry + 3, cx + w_ - 14, ry + 27), 3, fill=(4, 4, 4)); d.text((cx + 8, ry + 6), txt, font=MB(13), fill=TXT); cx += w_
            mid = cx + 140; d.line((cx, ry + 15, cx + 280, ry + 15), fill=(64, 64, 70), width=6)
            d.line((mid, ry + 15, mid + 140 * v, ry + 15), fill=RED, width=6); d.text((cx + 284 - 50, ry + 6), '', font=M(12)); cx += 300
            d.text((cx, ry + 6), c, font=MB(13), fill=TXT2); cx += 130; d.text((cx, ry + 6), pol, font=MB(13), fill=TXT2)
        else: d.text((cx + 70, ry + 6), 'vaga livre', font=R(13), fill=TXT3)
        ry += 34
    tier_panel(d, 'MACROS DO STAGE · SYNTH A (7/8)', 'LFO 1', 'AMOUNT', 'LfoAmount', 'LfoAmount = 30 %',
               [('OSC CTRL', 'existe'), ('CORTE', 'existe'), ('RESSONANCIA', 'existe'), ('ENV DO FILTRO', 'existe'), ('LFO AMOUNT', 'existe'), ('VOLUME DA CAMADA', 'existe'), ('ANEL (macro 7)', 'proposto')],
               7, count(lfo + vib))
    return save(img, '5-synth-modulacao.png')

# ================= 6. EFEITOS: cadeia =================
def page_fx():
    chains = [("PIANO A", ""), ("PIANO B", ""), ("SYNTH A", ""), ("SYNTH B", ""), ("SYNTH C", ""), ("SYNTH D", ""), ("ORGAO A", ""), ("ORGAO B", ""), ("MASTER", "")]
    img, d = frame('EFEITOS DA CADEIA', 'EFEITOS', 'CADEIAS DE EFEITO', chains, 2)
    header(d, None, '', None, 'Cadeia SYNTH A. Hoje a ordem e fixa (MOD 1 > MOD 2 > AMP/EQ > COMP > DELAY > REVERB). Mudar a ordem e somar efeitos e proposto.')
    x0, y = CX0, 176
    # tira da cadeia
    rr(d, (x0, y, 1600, y + 118), 7, fill=PANEL, outline=LINE)
    d.text((x0 + 14, y + 8), 'CADEIA', font=B(15), fill=ACC)
    slots = [('MOD 1', 'TREM', 0), ('MOD 2', 'CHORUS', 1), ('AMP / EQ', 'SMALL', 0), ('COMP', 'SLOW', 1), ('DELAY', '375 ms', 1), ('REVERB', 'STAGE', 1)]
    sx = x0 + 14; sw = 150
    for i, (n, t, on) in enumerate(slots):
        rr(d, (sx, y + 38, sx + sw, y + 104), 6, fill=RED if n == 'REVERB' else (12, 12, 12), outline=LINE)
        d.ellipse((sx + 10, y + 46, sx + 20, y + 56), fill=(255, 60, 50) if on else (78, 24, 24))
        d.text((sx + 28, y + 42), n, font=B(15), fill=TXT); d.text((sx + 12, y + 68), t, font=MB(14), fill=TXT2)
        d.text((sx + sw - 20, y + 42), '≡', font=B(16), fill=TXT3)
        if i < len(slots) - 1: d.text((sx + sw + 4, y + 60), '>', font=B(18), fill=TXT3)
        sx += sw + 22
    rr(d, (sx, y + 38, sx + 150, y + 104), 6, fill=(18, 18, 20)); dashed_rect(d, (sx, y + 38, sx + 150, y + 104), PROP)
    ctext(d, sx + 75, y + 50, '+ EFEITO', B(16), PROP); ctext(d, sx + 75, y + 74, 'phaser, crusher,', R(12), TXT3); ctext(d, sx + 75, y + 88, 'multibanda...', R(12), TXT3)
    sx += 160
    dashed_rect(d, (x0 + 10, y + 32, sx - 4, y + 110), PROP, w=1)
    tag(d, 1590, y + 8, 'ARRASTAR PARA MUDAR A ORDEM · PROPOSTO · MOTOR', PROP, right=True)
    y += 128
    vw = (1600 - x0 - 10) // 2
    viz_panel(d, x0, y, vw, 140, 'NIVEL POR SECAO (folga ate o corte)', 'meter', live=True)
    viz_panel(d, x0 + vw + 10, y, vw, 140, 'ESPECTRO DA SAIDA DA CADEIA', 'fft', live=True); y += 150
    rev = [('SynthReverbOn', 'LIGA', 1, 'b'), ('SynthReverbType', 'TIPO', 2, ['BOOTH', 'ROOM', 'STAGE']), ('SynthReverbMix', 'MISTURA', 0.2, 'pct'),
           ('SynthReverbColor', 'COR', 1, 'txt:1 de 3'), ('SynthReverbIR', 'IR DA PASTA', 0, 'txt:nenhum')]
    dly = [('SynthDelayOn', 'LIGA', 1, 'b'), ('SynthDelayTime', 'TEMPO', 375, 'ms'), ('SynthDelayFeedback', 'REPETICOES', 0.35, 'pct'), ('SynthDelayMix', 'MISTURA', 0.25, 'pct'), ('SynthDelayPingPong', 'PING-PONG', 0, 'b')]
    eq = [('SynthAmpOn', 'LIGA', 0, 'b'), ('SynthAmpType', 'TIPO', 0, ['SMALL']), ('SynthDrive', 'DRIVE', 0, 'pct'), ('SynthBass', 'GRAVES', 0, 'dbr'), ('SynthMid', 'MEDIOS', 0, 'dbr'), ('SynthMidFreq', 'FREQ. MEDIOS', 1000, 'hz'), ('SynthTreble', 'AGUDOS', 0, 'dbr')]
    sel = 'SynthReverbMix'
    bw, bh = block(d, x0, y, 'REVERB (selecionado)', rev, sel=sel)
    block(d, x0 + bw + 10, y, 'DELAY', dly, sel=sel); y += bh + 10
    bw, bh = block(d, x0, y, 'AMP / EQ', eq, sel=sel)
    pre = [('', 'PRE-ESCUTA DO IR', 0, 'txt:ouvir'), ('', 'SINCRONIA NO TEMPO', 0, 'txt:1/8'), ('', 'SIDECHAIN', 0, 'txt:DESL')]
    block(d, x0 + bw + 10, y, 'EXTRAS', pre, kind='prop'); y += bh + 10
    block(d, x0, y, 'MOD 1, MOD 2, COMP  ·  recolhidos', [], collapsed=True, w=1600 - x0)
    tier_panel(d, 'MACROS · EFEITOS SYNTH A (0/8)', 'REVERB', 'MISTURA', 'SynthReverbMix', 'SynthReverbMix = 20 %', [], 0, count(rev + dly + eq), macros_kind='new')
    return save(img, '6-efeitos-cadeia.png')

if __name__ == '__main__':
    files = [page_synth_analog(), page_synth_fm4(), page_piano(), page_organ(), page_mod(), page_fx()]
    # prova de legibilidade em 1280x720
    im = Image.open(files[0]).resize((1280, 720), Image.LANCZOS); im.save(os.path.join(OUT, '7-teste-1280x720.png'), optimize=True)
    print(os.path.join(OUT, '7-teste-1280x720.png'))
