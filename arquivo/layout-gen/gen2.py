"""KV Stage – gera o layout oficial para o HISE.
Saída em /home/claude/kvexport/layout-oficial/:
  Images/kv/bg.png            fundo 2x (só o que não se mexe)
  Images/kv/*.png             filmstrips (knobs, botões, LEDs, faders, drawbars)
  Scripts/KVInterface.js      script que cria a interface no HISE
  componentes.json            posição de cada peça
  preview.png                 painel completo, como deve ficar
"""
import json, os, re, sys
from playwright.sync_api import sync_playwright

OUT = '/home/claude/kvexport/layout-oficial'
IMG = OUT + '/Images/kv'
os.makedirs(IMG, exist_ok=True); os.makedirs(OUT + '/Scripts', exist_ok=True)
exec(open('/home/claude/kvgen/css.py').read())  # define css
BW, BH = 1540, 1236
SCALE = 2

H = []          # html do fundo
P = []          # html das partes móveis (só para a prévia)
COMP = []       # componentes
counters = {}
last_led = [None]

def a(x): H.append(x)
def nid(base):
    base = re.sub(r'[^A-Za-z0-9]+', '_', base).strip('_') or 'C'
    counters[base] = counters.get(base, 0) + 1
    return f'{base}_{counters[base]}'

def fxid(t):
    return {'MOD 1': 'Mod1', 'MOD 2': 'Mod2', 'AMP SIM / EQ': 'AmpEq', 'COMP': 'Comp', 'DELAY': 'Delay', 'REVERB': 'Reverb'}[t]

def lbl(x, y, t, w=None, align='left', size=10, color='#ffe9ea', weight=600):
    ws = f'width:{w}px;' if w else ''
    a(f'<div style="position:absolute;left:{x}px;top:{y}px;{ws}text-align:{align};font-size:{size}px;font-weight:{weight};letter-spacing:.4px;color:{color};white-space:nowrap;text-shadow:0 1px 0 rgba(0,0,0,.35)">{t}</div>')

def disp(x, y, w, h, t, size=12, align='left'):
    a(f'<div class="disp" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"></div>')
    P.append(f'<div class="disp" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;font-size:{size}px;justify-content:{"center" if align=="center" else "flex-start"};background:transparent;box-shadow:none;border-color:transparent">{t}</div>')
    COMP.append(dict(type='label', id=nid('Disp'), x=x, y=y, w=w, h=h, text=t, size=size, align='centred' if align == 'center' else 'left'))

def screen(x, y, w, h, lines):
    a(f'<div class="disp screen" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"></div>')
    P.append(f'<div class="disp screen" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px;flex-direction:column;align-items:stretch;justify-content:flex-start;padding:10px 14px;gap:6px;background:transparent;box-shadow:none;border-color:transparent">{lines}</div>')
    parts = [re.sub(r'<[^>]+>', ' ', p) for p in re.split(r'</div>', lines)]
    parts = [re.sub(r'\s+', ' ', p.replace('&nbsp;', ' ')).strip() for p in parts]
    parts = [p for p in parts if p]
    sid = nid('Screen')
    yy = y + 8
    for i, t in enumerate(parts):
        big = i < 2 and len(parts) > 3 or i == 0
        hh = 24 if big else 18
        COMP.append(dict(type='label', id=f'{sid}_L{i+1}', x=x + 12, y=yy, w=w - 24, h=hh, text=t, size=16 if big else 12, align='left'))
        yy += hh + 4

def led(x, y, on=True, c='r', id=None):
    a(f'<div class="ledoff led{c}" style="left:{x}px;top:{y}px"></div>')
    lid = id or nid('Led')
    COMP.append(dict(type='led', id=lid, x=x - 4, y=y - 4, w=15, h=15, color=c, on=bool(on)))
    if on:
        P.append(f'<div class="ledon led{c}" style="left:{x}px;top:{y}px"></div>')
    last_led[0] = (lid, x, y)
    return lid

def btn(x, y, w=48, h=22, id=None, label=None, pair=None):
    bid = id or nid('Btn_' + (label or ''))
    if pair is None and last_led[0] and abs(last_led[0][1] - x) < 70 and abs(last_led[0][2] - y) < 40:
        pair = last_led[0][0]
    last_led[0] = None
    COMP.append(dict(type='button', id=bid, x=x - 3, y=y - 3, w=w + 6, h=h + 6, size=f'{w}x{h}', led=pair))
    P.append(f'<div class="btn" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"></div>')
    return bid

def btnl(x, y, label, ledon=None, c='r', lab_below=True, w=48):
    bid = btn(x, y, w, label=label, pair=False)
    lbl(x - 14, y + 27, label, w=w + 28 - (10 if ledon is not None else 0), align='center')
    if ledon is not None:
        lid = led(x + w + 2, y + 30, ledon, c)
        for cpt in COMP:
            if cpt['id'] == bid: cpt['led'] = lid
    last_led[0] = None

def knob(cx, cy, size, rot, id=None):
    o = size + 18
    kid = id or nid('Knob')
    COMP.append(dict(type='knob', id=kid, x=cx - o / 2, y=cy - o / 2, w=o, h=o, size=size, value=round((rot + 135) / 270, 3)))
    P.append(knob_html(cx - o / 2, cy - o / 2, size, rot))

# só o risco e a serrilha giram; a sombra e o brilho ficam parados, como a luz
def knob_html(l, t, size, rot):
    o = size + 18; arc = rot + 135
    return (f'<div style="position:absolute;left:{l}px;top:{t}px;width:{o}px;height:{o}px"><div class="ring" style="background:conic-gradient(from 225deg,#ff2a2a 0deg {arc}deg,#4a0b10 {arc}deg 270deg,transparent 270deg)"></div>'
            f'<div class="knob" style="left:9px;top:9px;width:{size}px;height:{size}px"><div class="gira serra" style="transform:rotate({rot}deg)"></div><div class="tampa"></div>'
            f'<div class="gira" style="transform:rotate({rot}deg)"><div class="ind" style="height:{max(8, size // 3)}px"></div></div></div></div>')

def box(x, y, w, h, title=None):
    a(f'<div class="box" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"></div>')
    if title:
        lbl(x, y - 7, f'<span style="background:#b81c26;padding:0 6px;border-radius:3px">{title}</span>', w=w, align='center', size=11, weight=700, color='#fff')

def section(x, y, w, h):
    a(f'<div class="sec" style="left:{x}px;top:{y}px;width:{w}px;height:{h}px"></div>')

FADERS = []
def fader(x, top, bot, cap, meter=True, lit=0):
    a(f'<div class="ftrack" style="left:{x}px;top:{top}px;height:{bot-top}px"></div>')
    if meter:
        n = int((bot - top) / 12)
        for i in range(n):
            a(f'<div style="position:absolute;left:{x+24}px;top:{bot-(i+1)*12+2}px;width:12px;height:8px;border-radius:1px;background:#111;box-shadow:inset 0 0 0 1px #000"></div>')
    cmin, cmax = top - 4, bot - 20   # cap top: valor 1 em cima, 0 embaixo
    v = round(1 - (cap - cmin) / (cmax - cmin), 3)
    v = max(0, min(1, v))
    fid = nid('Fader')
    COMP.append(dict(type='fader', id=fid, x=x - 15, y=top - 6, w=38, h=(bot - top) + 12, travel=bot - top, value=v))
    FADERS.append((x, top, bot))
    P.append(f'<div class="fcap" style="left:{x-13}px;top:{cap}px"></div>')

def drawbar(x, col, pull, i):
    a(f'<div class="ftrack" style="left:{x+9}px;top:824px;height:216px;width:8px"></div>')
    COMP.append(dict(type='drawbar', id=f'Drawbar_{i+1}', x=x - 4, y=818, w=50, h=150, color=col, value=pull))
    P.append(drawbar_html(x - 4, 818, col, pull))

def drawbar_html(l, t, col, pull):
    x = l + 4
    top = 826 + pull * 14
    hb = top - 820 + 20
    s = (f'<div style="position:absolute;left:{l}px;top:{t}px;width:50px;height:150px">'
         f'<div style="position:absolute;left:2px;top:2px;width:30px;height:{hb}px;border-radius:0 0 4px 4px;background:linear-gradient(90deg,rgba(0,0,0,.4),rgba(255,255,255,.28) 40%,rgba(0,0,0,.4)),{col};box-shadow:0 2px 2px rgba(0,0,0,.6),inset 0 -3px 0 rgba(0,0,0,.35)"></div>')
    for k in range(8):
        on = k < pull
        s += f'<div style="position:absolute;left:35px;top:{10+k*14}px;width:11px;height:10px;border-radius:1px;background:{"#ff2a2a" if on else "#160606"};box-shadow:inset 0 0 0 1px #000{",0 0 4px #ff2a2a" if on else ""};font:8px/10px Inter;color:{"#fff" if on else "#555"};text-align:center">{k+1}</div>'
    return s + '</div>'

def secheader(x, y, w, name, onx, solox):
    lbl(x + 14, y + 10, name, size=19, weight=800, color='#fff')
    lbl(onx - 58, y + 14, 'ON/OFF', size=10); led(onx - 10, y + 16, True, id=name.title() + '_OnOff_Led'); btn(onx, y + 9, 48, 22, id=name.title() + '_OnOff')
    lbl(solox - 40, y + 14, 'SOLO', size=10); led(solox - 10, y + 16, False, id=name.title() + '_Solo_Led'); btn(solox, y + 9, 48, 22, id=name.title() + '_Solo')

def keyzone_oct(y, x0=828):
    disp(x0, y, 26, 20, 'A0', 11, 'center'); lbl(x0 + 32, y + 4, 'KEY ZONE'); disp(x0 + 92, y, 26, 20, 'C8', 11, 'center')
    btn(x0 + 162, y - 1, label='OctDown'); disp(x0 + 218, y, 68, 20, 'OCT:0'); btn(x0 + 292, y - 1, label='OctUp')

calls = open('/home/claude/kvgen/layout_calls2.py').read()
exec(calls)

# teclado: fica desenhado no fundo; no HISE vai um teclado tocável por cima
COMP.append(dict(type='keyboard', id='Keyboard', x=94, y=1098, w=1090, h=122))

extra_css = '''
.ledoff,.ledon{position:absolute;width:7px;height:7px;border-radius:50%;box-shadow:inset 0 1px 1px rgba(255,255,255,.45)}
.ledoff.ledr{background:#4a1010}.ledoff.ledg{background:#123d12}
.ledon.ledr{background:#ff2a2a;box-shadow:0 0 4px #ff2a2a,inset 0 1px 1px rgba(255,255,255,.45)}
.ledon.ledg{background:#5dff5d;box-shadow:0 0 4px #5dff5d,inset 0 1px 1px rgba(255,255,255,.45)}
.btn.down{background:linear-gradient(180deg,#151515 0%,#262626 100%);box-shadow:inset 0 2px 3px rgba(0,0,0,.8),0 1px 1px rgba(0,0,0,.6)}
'''
CSS = css + extra_css
FRAME_BG = 'linear-gradient(90deg,#2a1a10 0,#4a2c18 6px,#141414 8px,#141414 calc(100% - 8px),#4a2c18 calc(100% - 6px),#2a1a10 100%)'
def page(inner, w, h, bg=FRAME_BG):
    return (f'<!doctype html><html><head><meta charset="utf-8"><style>html,body{{margin:0;background:transparent}}{CSS}</style></head>'
            f'<body><div id="root" style="position:relative;width:{w}px;height:{h}px;background:{bg};font-family:Inter,system-ui,sans-serif;overflow:hidden">{inner}</div></body></html>')

# cada quadro é cortado no próprio tamanho: sem isso a sombra de um quadro aparecia no alto do seguinte
# (risco escuro em cima do botão). As sombras têm de caber na folga do quadro: tools/qa/sombras.py confere
def strip_page(frames, fw, fh):
    inner = ''.join(f'<div style="position:absolute;left:0;top:{i*fh}px;width:{fw}px;height:{fh}px;overflow:hidden">{f}</div>' for i, f in enumerate(frames))
    return page(inner, fw, fh * len(frames), bg='transparent')

def shoot(browser, html, path):
    p = browser.new_page(device_scale_factor=SCALE, viewport={'width': 1600, 'height': 1300})
    p.set_content(html); p.wait_for_timeout(300)
    p.locator('#root').screenshot(path=path, omit_background=True)
    p.close()

KNOB_FRAMES = 101
with sync_playwright() as pw:
    b = pw.chromium.launch()
    shoot(b, page(''.join(H), BW, BH), IMG + '/bg.png')
    shoot(b, page(''.join(H) + ''.join(P), BW, BH), OUT + '/preview.png')
    # knobs
    for size in sorted({c['size'] for c in COMP if c['type'] == 'knob'}):
        o = size + 18
        frames = [knob_html(0, 0, size, -135 + 270 * i / (KNOB_FRAMES - 1)) for i in range(KNOB_FRAMES)]
        shoot(b, strip_page(frames, o, o), IMG + f'/knob{size}.png')
    # botões: quadro 0 solto, quadro 1 apertado
    for sz in sorted({c['size'] for c in COMP if c['type'] == 'button'}):
        w, h = map(int, sz.split('x'))
        f0 = f'<div class="btn" style="left:3px;top:3px;width:{w}px;height:{h}px"></div>'
        f1 = f'<div class="btn down" style="left:3px;top:4px;width:{w}px;height:{h}px"></div>'
        shoot(b, strip_page([f0, f1], w + 6, h + 6), IMG + f'/button{sz}.png')
    # LEDs
    for c in ('r', 'g'):
        f0 = f'<div class="ledoff led{c}" style="left:4px;top:4px"></div>'
        f1 = f'<div class="ledon led{c}" style="left:4px;top:4px"></div>'
        shoot(b, strip_page([f0, f1], 15, 15), IMG + f'/led_{c}.png')
    # faders (um filmstrip por comprimento de trilho); a peça tem 34 px com a borda, no meio dos 38:
    # cabe inteira na imagem e sobra um vão até as luzes ao lado
    for travel in sorted({c['travel'] for c in COMP if c['type'] == 'fader'}):
        n = 48; frames = []
        for i in range(n):
            v = i / (n - 1)
            cap = 2 + (1 - v) * (travel - 20)   # relativo ao topo do componente
            frames.append(f'<div class="fcap" style="left:2px;top:{cap:.2f}px"></div>')
        shoot(b, strip_page(frames, 38, travel + 12), IMG + f'/fader{travel}.png')
    # drawbars (9 posições, 0 a 8), um por cor
    names = {'#7a4a2a': 'brown', '#f2f2f2': 'white', '#202020': 'black'}
    for col, nm in names.items():
        frames = [drawbar_html(0, 0, col, k).replace('left:0px;top:0px', 'left:0;top:0') for k in range(9)]
        shoot(b, strip_page(frames, 50, 150), IMG + f'/drawbar_{nm}.png')
    b.close()

json.dump(dict(width=BW, height=BH, components=COMP), open(OUT + '/componentes.json', 'w'), ensure_ascii=False, indent=1)
print(len(COMP), 'componentes')
