# Prévia das páginas da Boutique (0.27.0), imitando o EditPanel do KVMotor.js: placa vermelha,
# knobs do filmstrip knob56.png, nomes embaixo e blocos cinza "EM DESENVOLVIMENTO".
import json, sys
from PIL import Image, ImageDraw, ImageFont
R = "/home/claude/kv-stage/"
P = {p["name"]: p for p in json.load(open(R + "tools/kv-nord/params.json"))}
strip = Image.open(R + "hise/Images/kv/knob56.png").convert("RGBA")
FH = strip.size[1] // 101
LS = "/usr/share/fonts/truetype/liberation/LiberationSans-"
def F(sz, b=True): return ImageFont.truetype(LS + ("Bold" if b else "Regular") + ".ttf", sz)
MONO = ImageFont.truetype("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf", 11)
S = 2  # supersample

ops = []
for k in range(1, 5):
    ops.append(("OPERADOR %d%s" % (k, " (REALIMENTACAO)" if k == 4 else ""), [("Fm4Op%dLevel" % k, "NIVEL"), ("Fm4Op%dRatio" % k, "RAZAO (0 = DA FORMA)"),
        ("Fm4Op%dAttack" % k, "ATAQUE"), ("Fm4Op%dDecay" % k, "DECAIMENTO (0 = SEM)"), ("Fm4Op%dSustain" % k, "PARADA")]))
PAGES = {
 "bfm4": ("BOUTIQUE - FM 4 OP", "FM 4 OP estilo TX81Z, na camada em edicao. Cada operador: nivel, razao e envelope proprio. Cinza = ainda nao toca.",
   [("GERAL", [("OscMode", "MOTOR (8 = FM 4 OP)"), ("Wavetable", "ALGORITMO E FORMAS (TABELA)"), ("Waveform", "RAZOES DA FORMA"), ("OscCtrl", "QUANTO MODULA"),
     ("Fm4Feedback", "REALIM. OP4 (0 = AUTO)"), ("Fm4AntiAlias", "ANTI-SERRILHADO")])] + ops +
   [("POR OPERADOR", "EM DESENVOLVIMENTO: MUDO / SOLO, DETUNE, FORMA E ESCALA DE TECLADO DE CADA OPERADOR")], {"OscMode": 8, "OscCtrl": 0.5, "Fm4Op2Ratio": 2, "Fm4Op2Decay": 0.6, "Fm4Op2Sustain": 0.3, "Fm4Op3Level": 0.7}),
 "bwt": ("BOUTIQUE - WAVETABLE", "Tabela, posicao e o que move a posicao (envelope e LFO), na camada em edicao.",
   [("WAVETABLE", [("OscMode", "MOTOR (1 = WAVETABLE)"), ("Wavetable", "TABELA"), ("OscCtrl", "POSICAO"), ("EnvOscCtrl", "ENV NA POSICAO")]),
    ("LFO NA POSICAO", [("LfoDest", "DESTINO (2 = OSC CTRL)"), ("LfoShape", "FORMA"), ("LfoRate", "VELOCIDADE"), ("LfoAmount", "QUANTIDADE")]),
    ("ENVELOPE QUE MOVE A POSICAO", [("FEnvOn", "ENV PROPRIO"), ("FEnvAttack", "ATTACK"), ("FEnvDecay", "DECAY"), ("FEnvSustain", "SUSTAIN"), ("FEnvRelease", "RELEASE")]),
    ("FORMAS", "EM DESENVOLVIMENTO: EDITOR DE FORMAS E VISOR DOS QUADROS DA TABELA")], {"OscMode": 1, "Wavetable": 44, "OscCtrl": 0.6, "EnvOscCtrl": 0.4}),
 "bmod": ("BOUTIQUE - MODULACAO", "LFO, vibrato, envelope no oscilador e glide da camada em edicao.",
   [("LFO", [("LfoShape", "FORMA"), ("LfoRate", "VELOCIDADE"), ("LfoAmount", "QUANTIDADE"), ("LfoDest", "DESTINO")]),
    ("VIBRATO", [("VibMode", "MODO"), ("VibRate", "VELOCIDADE"), ("VibDepth", "PROFUNDIDADE")]),
    ("ENVELOPE NO OSCILADOR", [("OscEnvAmount", "ENV NA AFINACAO"), ("EnvOscCtrl", "ENV NO OSC CTRL")]),
    ("GLIDE", [("Glide", "TEMPO"), ("GlideMode", "SEMPRE / LIGADO")]),
    ("MATRIZ", "EM DESENVOLVIMENTO: LFO 2, ENVELOPES 3 E 4 E A MATRIZ DE MODULACAO (O MORPH ESTA NA PAGINA MORPH / ARPEJO)")], {}),
 "bfx": ("BOUTIQUE - EFEITOS DO SYNTH", "A cadeia de efeitos do synth inteiro (camadas com cadeia propria: coluna EFFECTS).",
   [("MOD 1", [("SynthMod1On", "LIGA"), ("SynthMod1Type", "TIPO"), ("SynthMod1Rate", "RATE"), ("SynthMod1Amount", "AMOUNT")]),
    ("MOD 2", [("SynthMod2On", "LIGA"), ("SynthMod2Type", "TIPO"), ("SynthMod2Rate", "RATE"), ("SynthMod2Amount", "AMOUNT")]),
    ("AMP / EQ", [("SynthAmpOn", "LIGA"), ("SynthAmpType", "TIPO"), ("SynthDrive", "DRIVE"), ("SynthBass", "GRAVES"), ("SynthMid", "MEDIOS"), ("SynthMidFreq", "FREQ MEDIOS"), ("SynthTreble", "AGUDOS")]),
    ("COMPRESSOR", [("SynthCompOn", "LIGA"), ("SynthCompAmount", "QUANTIDADE"), ("SynthCompFast", "RAPIDO")]),
    ("DELAY", [("SynthDelayOn", "LIGA"), ("SynthDelayTime", "TEMPO (MS)"), ("SynthDelayFeedback", "REPETICOES"), ("SynthDelayMix", "MISTURA"), ("SynthDelayPingPong", "PING-PONG")]),
    ("REVERB", [("SynthReverbOn", "LIGA"), ("SynthReverbType", "TIPO"), ("SynthReverbMix", "MISTURA"), ("SynthReverbColor", "COR")]),
    ("CADEIA", "EM DESENVOLVIMENTO: SERIE / PARALELO / ENVIO, MISTURA E SAIDA POR EFEITO, IR POR CATEGORIA COM ESCUTA")], {"SynthMod2On": 1, "SynthMod2Type": 0, "SynthReverbOn": 1}),
 "borg": ("BOUTIQUE - ORGAO", "Modelo, abas / drawbars, vibrato e percussao da camada em edicao.",
   [("MODELO", [("OrganModel", "B3 / VOX / FARFISA / TUBOS 1 / 2")]),
    ("ABAS / DRAWBARS", [("Drawbar%d" % i, n) for i, n in enumerate(["16'", "5 1/3'", "8'", "4'", "2 2/3'", "2'", "1 3/5'", "1 1/3'", "1'"], 1)]),
    ("VIBRATO / CHORUS", [("VibOn", "LIGA"), ("VibType", "V1 V2 V3 C1 C2 C3")]),
    ("PERCUSSAO (SO NO B3)", [("PercOn", "LIGA"), ("PercThird", "2a / 3a"), ("PercFast", "RAPIDA"), ("PercSoft", "SUAVE")]),
    ("LESLIE E ABAS", "EM DESENVOLVIMENTO: NOMES DAS ABAS DE CADA MODELO (FARFISA, VOX), FREIO DA LESLIE E DISTANCIA DO MICROFONE. A LESLIE ESTA NA PAGINA DO ORGAO")],
   {"OrganModel": 2, "Drawbar1": 8, "Drawbar2": 8, "Drawbar3": 8, "Drawbar4": 4, "VibOn": 1}),
}
W, H = 1170, 700
def wrap(d, txt, font, w, maxl):
    words, lines, cur = txt.split(), [], ""
    for wd in words:
        t = (cur + " " + wd).strip()
        if d.textlength(t, font=font) <= w: cur = t
        else: lines.append(cur); cur = wd
    lines.append(cur)
    return lines[:maxl]
def render(key):
    title, sub, groups, vals = PAGES[key]
    img = Image.new("RGBA", (W * S, H * S)); d = ImageDraw.Draw(img)
    for y in range(H * S):  # gradiente DC2F35 -> B81E25
        t = y / (H * S); c = tuple(int(a + (b - a) * t) for a, b in zip((0xDC, 0x2F, 0x35), (0xB8, 0x1E, 0x25)))
        d.line([(0, y), (W * S, y)], fill=c)
    d.rectangle([0, 82 * S, W * S, 84 * S], fill=(0x7D, 0x12, 0x16))
    d.rounded_rectangle([28 * S, 26 * S, 98 * S, 52 * S], 4 * S, fill=(17, 17, 17))
    d.text((63 * S, 39 * S), "EDITAR", font=F(12 * S), fill=(255, 90, 80), anchor="mm")
    d.text((112 * S, 18 * S), title, font=F(26 * S), fill=(0, 0, 0, 64))
    d.text((112 * S, 16 * S), title, font=F(26 * S), fill="white")
    d.text((112 * S, 52 * S), sub, font=F(13 * S, False), fill=(255, 227, 225))
    ks, kc, x, y, rowH = 64, 88, 28, 96, 0
    for name, items in groups:
        grey = isinstance(items, str)
        bw, bh = (330, 96) if grey else (len(items) * kc + 16, ks + 68)
        if x + bw > 1142: x, y, rowH = 28, y + rowH + 12, 0
        X, Y = x * S, y * S
        ov = Image.new("RGBA", img.size); od = ImageDraw.Draw(ov)
        if grey:
            od.rounded_rectangle([X, Y, X + bw * S, Y + bh * S], 8 * S, fill=(0, 0, 0, 36), outline=(255, 255, 255, 144), width=2 * S)
        else:
            od.rounded_rectangle([X, Y, X + bw * S, Y + bh * S], 8 * S, fill=(0, 0, 0, 36), outline=(255, 255, 255, 72), width=S)
        img.alpha_composite(ov); d = ImageDraw.Draw(img)
        if grey:
            d.text((X + bw * S // 2, Y + 14 * S), name, font=F(12 * S), fill="white", anchor="mm")
            ls = wrap(d, items, F(12 * S), (bw - 16) * S, 3)
            for i, l in enumerate(ls):
                d.text((X + bw * S // 2, Y + (40 + i * 16) * S), l, font=F(12 * S), fill=(240, 220, 220), anchor="mm")
        else:
            d.text((X + bw * S // 2, Y + 14 * S), name, font=F(12 * S), fill="white", anchor="mm")
            for j, (pn, lab) in enumerate(items):
                p = P[pn]; v = vals.get(pn, p["def"]); fr = (v - p["min"]) / max(1e-9, p["max"] - p["min"])
                frame = strip.crop((0, int(round(fr * 100)) * FH, strip.size[0], (int(round(fr * 100)) + 1) * FH)).resize((ks * S, ks * S), Image.LANCZOS)
                cx, cy = x + 8 + j * kc, y + 26
                img.alpha_composite(frame, ((cx + (kc - ks) // 2) * S, (cy + 2) * S))
                for i, l in enumerate(wrap(d, lab, F(11 * S), (kc - 4) * S, 2)):
                    d.text(((cx + kc // 2) * S, (cy + ks + 12 + i * 13) * S), l, font=F(11 * S), fill="white", anchor="mm")
        x += bw + 12; rowH = max(rowH, bh)
    btns = [(28, 130, "VOLTAR")]
    if key != "borg":
        btns += [(170 + i * 158, 150, ("> " if t == {"bfm4": "FM 4 OP", "bwt": "WAVETABLE", "bmod": "MODULACAO", "bfx": "EFEITOS"}[key] else "") + t) for i, t in enumerate(["FM 4 OP", "WAVETABLE", "MODULACAO", "EFEITOS"])]
    btns += [(812, 180, "RESTAURAR ORIGINAL"), (1004, 138, "FECHAR")]
    for bx, bw, t in btns:
        d.rounded_rectangle([bx * S, 642 * S, (bx + bw) * S, 678 * S], 4 * S, fill=(40, 40, 42), outline=(90, 90, 90), width=S)
        d.text(((bx + bw / 2) * S, 660 * S), t, font=F(12 * S), fill="white", anchor="mm")
    out = img.resize((W, H), Image.LANCZOS).convert("RGB")
    out.save(R + "layout/boutique-0.27.0/" + {"bfm4": "1-fm4op", "bwt": "2-wavetable", "bmod": "3-modulacao", "bfx": "4-efeitos", "borg": "5-orgao"}[key] + ".png")
import os; os.makedirs(R + "layout/boutique-0.27.0", exist_ok=True)
for k in PAGES: render(k)
print("ok")
