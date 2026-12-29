# Programas do Electro 6, Piano 4, Piano 5, Grand 2 e Wave 2

O que o KV lê de `.ne6p`, `.np4p`, `.np5p`, `.ng2p` e `.nw2p` (`tools/kv-nord/src/nordoutros.rs`). Tudo vira
o mesmo formato interno do Stage 4.

## De onde veio

Fatos do formato (posições e tamanhos) publicados por três projetos, sem copiar código deles:
[rsteel1/opennord](https://github.com/rsteel1/opennord) (mapa dos campos),
[DelphiXE5/Clavia-Nord-Parser](https://github.com/DelphiXE5/Clavia-Nord-Parser) (mapa independente do Grand 2, com
programas de exemplo) e [jmoo/drawbar](https://github.com/jmoo/drawbar) (tamanhos dos arquivos).

| Teclado | O que foi conferido no PC do Kalvin (29/12/2026) | O que falta |
|---|---|---|
| Electro 6 | 32 programas de 2 pacotes: os 64 timbres são os da lista | ouvir |
| Piano 4 | 6 programas: os 12 timbres | ouvir |
| Piano 5 | 25 programas: os 100 timbres; efeitos do piano (fontes 0 a 2) e do synth (3 a 5) | ouvir |
| Grand 2 | 20 programas: os 80 timbres | ouvir |
| Wave 2 | 25 programas, todos da divisão antiga: posição do timbre e slots ligados | reler com a 0.63.1 e ouvir; um arquivo de verdade da divisão nova |

Para conferir num pacote: `kv-nord-info ARQUIVO`. Ele compara os timbres que cada programa pede com a lista do
`meta.xml` do mesmo pacote.

## O arquivo

Contêiner `CBIN` ([README.md](README.md), seção 1). No cabeçalho antigo (24 bytes) há 2 bytes de conferência no
fim. O corpo é: versão do formato (`be32`) e uma fila de blocos, cada um com 1 byte de tamanho e os dados.

| Teclado | Corpo (bytes) | Blocos |
|---|---|---|
| Electro 6 | 211 | 14, 17, 23, 31, 9, 9, 9, 9, 8, 14, 14, 8, 14, 14 |
| Piano 4 | 90 | 11, 17, 23, 31 |
| Piano 5 | 237 | 12, 39, 31, 31, 57, 57 |
| Grand 2 | 185 | 10, 5, 13, 13, 21, 21, 5, 20, 20, 21, 21 |
| Wave 2 | 1044 | 63, e quatro vezes: 54, 32, 14, 45, 25, 14, 11, 27, 9, 3 |
| Wave 2, sistema antigo (formato 2.01) | 1007 | 58, e quatro vezes: 54, 29, 14, 45, 25, 14, 11, 26, 9 |

Outra divisão = arquivo recusado (Electro 6 de sistema 1.xx, por exemplo); fica valendo o `meta.xml`.

Nas tabelas abaixo, `b0` é o primeiro bloco e `posição:bits` conta do bit mais significativo do bloco. `s` = com
sinal. Timbre = o número de 32 bits calculado do nome (README, seção 5).

## Electro 6 e Piano 4

| Bloco | Campos |
|---|---|
| b0, geral | velocidade da Leslie 13:2 (3 = rápida; só Electro 6) |
| b1, piano | liga 0, volume 3:7, oitava 10:4s, categoria 16:3, timbre 26:32 |
| b2, synth | liga 0, volume 3:7, oitava 10:4s, timbre 25:32, filtro tipo 58:3 e corte 63:7 (127 = aberto), ataque 77:7, DECAY/RELEASE 86:7s |
| b3, efeitos | MOD 1 liga 0, fonte 1:2, tipo 3:3, velocidade 6:7; MOD 2 liga 14, fonte 15:2, tipo 17:3, velocidade 20:7, fundo 27; DELAY liga 28, fonte 29:2, tempo 31:14, mistura 45:7, ping-pong 52, repetições 53:2; EQ liga 55, fonte 56:2, agudos 58:7s, médios 65:7s, graves 72:7s, frequência 79:7; REVERB liga 86, tipo 87:2, brilho 89, mistura 90:7; AMP liga 97, drive 98:7, fonte 105:2, tipo 107:3 |

Fonte: 0 órgão, 1 piano, 2 synth no Electro 6; 0 piano, 1 synth no Piano 4.

Órgão do Electro 6: b4 liga 0; b5 oitava 2:4s; b7 volume 0:7 e modelo 7:3. Manual A em b8 (preset em uso, 0:1),
b9 e b10; manual B em b11, b12 e b13. Em cada preset: 9 drawbars de 4 bits a partir de 0, vibrato 36, percussão
37 a 40 (liga, terceira, rápida, suave). O manual B é lido e fica desligado: ele só toca num segundo teclado ou numa
divisão, que o KV não lê.

## Piano 5

| Bloco | Campos |
|---|---|
| b0, geral | camadas de piano 2:2, camadas de synth 4:2 (bit de baixo = camada A) |
| b1, efeitos | MOD 1 liga 0, fonte 1:3, tipo 4:3, velocidade 7:7; MOD 2 liga 15, fonte 16:3, tipo 19:3, velocidade 22:7, fundo 29; DELAY liga 30, fonte 31:3, tempo 34:14, mistura 48:7, repetições 55:2, ping-pong 57; EQ liga 58, fonte 59:3, agudos 62:7s, graves 69:7s, médios 76:7s, frequência 83:7; REVERB liga 90, tipo 91:3, cor 94:2, mistura 96:7, chorale 103; AMP liga 104, fonte 105:3, drive 108:7, tipo 115:3 |
| b2 e b3, pianos A e B | volume 2:7, oitava 9:4s, categoria 16:3, timbre 26:32 |
| b4 e b5, synths A e B | volume 2:7, oitava 9:4s, timbre 31:32, ataque 63:7, DECAY/RELEASE 70:7s, unison 79:2, vozes 103:2, glide 105:2 |

Fontes dos efeitos: 0 a 2 piano, 3 a 5 synth, 6 todas. A separação entre piano e synth bate com os programas de uma
seção só; qual camada é cada número ainda é provável, e o KV aplica o efeito na seção inteira. Com uma seção só ligada, o efeito
vai para ela.

## Grand 2

| Bloco | Campos |
|---|---|
| b0, geral | REVERB liga 17, cor 18:2, tipo 20:3, chorale 24 |
| b1 e b6 | camadas ligadas de piano e de synth, 1:2 |
| b2 e b3, pianos | volume 0:7, oitava 9:4s, categoria 15:3, timbre 25:32 |
| b7 e b8, synths | volume 0:7, timbre 23:32, oitava 57:4s, vozes 68:2, glide 70:2, unison 72:2, ataque 74:7, DECAY/RELEASE 81:7s |
| b4, b5, b9 e b10, efeitos de cada camada | MOD 1 liga 0, velocidade 1:7, quanto 8:7, tipo 15:3; MOD 2 liga 19, velocidade 20:7, quanto 27:7, tipo 34:3; EQ liga 38, agudos 39:7s, médios 46:7s, graves 53:7s, frequência 60:7; DELAY liga 67, tempo 68:14, mistura 82:7, ping-pong 89:2, repetições 93:7; AMP liga 101, drive 102:7, tipo 109:3; COMP liga 113, quanto 114:7; REVERB mistura 121:7 |

## Wave 2

As posições valem para as duas divisões.

Bloco geral: slot em foco 0:2, slots ligados 2:4 (gravado como máscara menos 1; bit de baixo da máscara = slot A) e volume de cada slot em 52 + 47 × slot. Cada slot tem 10
blocos:

| Bloco do slot | Campos |
|---|---|
| 0, som | oitava 0:4s, vozes 19:2, glide 24:7, banco 71:3 (4 = Sample Library), onda 74:16, OSC CTRL 90:7, afinação fina 137:7s, semitons 184:7s, timbre 387:32 |
| 1, arpejo | liga 0, modo 4:2, alcance 15:7, direção 62:2, zigue-zague 67, velocidade 71:7 |
| 2, LFO | destino 0:2, forma 6:3, velocidade 14:7, quanto 61:7 |
| 3, filtro | tipo 1:3, corte 8:7, ressonância 55:7, envelope 112:7, ataque 159:7, queda 206:7, sustain 253:7, soltura 300:7, inverte 348, liga 352 |
| 4, volume | ataque 1:7, queda 51:7, sustain 98:7, soltura 145:7 |
| 5, efeito | tipo 2:3, velocidade 9:7, quanto 56:7, liga 103 |
| 6, EQ | agudos 2:7s, graves 9:7s, frequência 16:7s, médios 23:7s, drive 30:7, liga 77 |
| 7, delay | tempo 2:14, mistura 91:7, ping-pong 141, repetições 149:7, liga 204 |
| 8, reverb | tipo 1:3, cor 8:2, mistura 16:7, liga 63 |

MORPH: 15, 23 e 31 bits depois do valor vêm, em 8 bits cada, a roda, o pedal e o aftertouch, gravados como
127 + deslocamento.

O KV recebe três camadas de um programa Nord, então entram os três primeiros slots ligados. As ondas fora do
primeiro banco saem como serra.

## O que não é lido

Divisão do teclado, transposição, toque e timbre do piano (KBD TOUCH, TIMBRE, DYN COMP), vibrato, tempo, o desenho
de passos do Gate e o sétimo tipo de efeito do Wave 2 (sem nome conhecido). A escala do DECAY/RELEASE de botão único
e a ordem dos filtros do Electro 6 são prováveis: vêm da ordem usada nos Stage.
