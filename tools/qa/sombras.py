#!/usr/bin/env python3
"""Confere as tiras de imagem dos botões (hise/Images/kv): nenhuma sombra ou brilho pode encostar na
borda do quadro, senão aparece cortado, ou vazar para o quadro vizinho (risco escuro em cima do botão).

Uso: python3 tools/qa/sombras.py [pasta]
"""
import glob, os, re, sys
import numpy as np
from PIL import Image

RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..')
PASTA = sys.argv[1] if len(sys.argv) > 1 else os.path.join(RAIZ, 'hise/Images/kv')
LIMITE = 12  # opacidade na borda, de 0 a 255; menos que isso não se vê


def quadro(nome):
    """altura do quadro em pontos (a imagem tem o dobro), a mesma conta do gen2.py"""
    n = re.sub(r'\D+', ' ', nome).split()
    if nome.startswith('button'):
        return int(n[1]) + 6
    if nome.startswith('knob'):
        return int(n[0]) + 18
    if nome.startswith('fader'):
        return int(n[0]) + 12
    return {'led': 15, 'dra': 150}[nome[:3]]


erros = 0
for f in sorted(glob.glob(PASTA + '/*.png')):
    nome = os.path.basename(f)[:-4]
    if nome == 'bg':
        continue
    a = np.array(Image.open(f).convert('RGBA'))[:, :, 3]
    h = quadro(nome) * 2
    if a.shape[0] % h:
        print(f'{nome}: altura {a.shape[0]} não é múltipla do quadro ({h})')
        erros += 1
        continue
    q = a.reshape(a.shape[0] // h, h, -1)
    lados = {'em cima': q[:, 0], 'embaixo': q[:, -1], 'à esquerda': q[:, :, 0], 'à direita': q[:, :, -1]}
    ruins = [f'{k} (quadro {int(v.max(1).argmax())}, opacidade {v.max()})' for k, v in lados.items() if v.max() > LIMITE]
    print(f'{nome}: ' + ('corta ' + '; '.join(ruins) if ruins else f'{len(q)} quadros, sem corte'))
    erros += len(ruins)
sys.exit(1 if erros else 0)
