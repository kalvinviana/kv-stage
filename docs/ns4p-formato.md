# Formato do programa do Nord Stage 4 (`.ns4p`): envelope do filtro, arpejador, morphs e afinação fina

Levantamento feito comparando os **384 programas `.ns4p`** de `Downloads/KV/meta/Program` (bancos A–F e a
pasta solta), só lendo os arquivos, sem alterar nenhum. Complementa o que `tools/kv-nord/src/nordlib/programas.rs`
(`parse_ns4p`, `synth_layer_kv`, `fx_block_kv`) já lê.

Legenda de confiança: **confirmado** = bate com nomes de programas e/ou com o que o código já usa;
**provável** = padrão claro nos dados, mas o significado de cada valor não foi conferido no teclado.

## 1. Como ler as posições

- Todo `.ns4p` tem 868 bytes: cabeçalho de 48 bytes (`CBIN` em 0x00, `ns4p` em 0x08) e depois 820 bytes
  em quatro blocos, nesta ordem:

  | bloco | marcador (1º byte) | início no arquivo | tamanho |
  |---|---|---|---|
  | global | 0x2C | 0x030 (48) | 45 B |
  | órgão (`org`) | 0x11 | 0x05D (93) | 135 B |
  | piano (`pno`) | 0x0C | 0x0E4 (228) | 147 B |
  | synth (`syn`) | 0x1E | 0x177 (375) | 493 B |

- Os campos não ficam alinhados em bytes: são **campos de bits, lidos do bit mais significativo para o
  menos** (a função `bits(b, at, n)` do `nordlib/programas.rs`). Neste documento "`syn+N`" é o bit N contado desde o
  primeiro bit do bloco do synth. Para achar no arquivo: byte = início do bloco + N / 8, e dentro do byte
  o bit N % 8 contado a partir do mais significativo (bit 0 = 0x80).
- Dentro do bloco do synth, cada camada A/B/C tem dois sub-blocos (os dois marcadores foram conferidos
  nos 384 arquivos):
  - **layer** (marcador 0x32, 51 B = 408 bits): começa em `syn + 248 + 408·L` → chamado `ly+N` abaixo;
  - **sound** (marcador 0x2F, 48 B = 384 bits): começa em `syn + 1472 + 384·L` → chamado `sd+N`;
  - depois vêm os blocos de efeitos (55 B = 440 bits) em `syn + 2624 + 440·L`.
  (L = 0 para A, 1 para B, 2 para C.)

## 2. Envelope de modulação do filtro (ataque, decaimento, soltura)

**Confirmado** (pelos sons; a escala de tempo é a mesma do envelope de volume):

| campo | posição | bits | camada A no arquivo |
|---|---|---|---|
| ataque | `sd+318` | 7 (0–127) | 0x256, bit 6 |
| decaimento | `sd+325` | 7 (0–127; 127 = segura) | 0x257, bit 5 |
| soltura | `sd+332` | 7 (0–127) | 0x258, bit 4 |
| (vel. do envelope?) | `sd+339` | 1 | provável |

Camada B: some 384 bits (48 bytes) a cada posição → 0x286/0x287/0x288; camada C: 0x2B6/0x2B7/0x2B8.

Ficam logo depois da quantidade do envelope do filtro (`sd+287`, morfável, que o código já lê) e não são
morfáveis. O envelope de volume continua em `sd+195/202/209` (A/D/R), como no `nordlib/programas.rs`.

Exemplos (A / D / R, e quantidade do envelope em `sd+287`):

| programa | A | D | R | quant. |
|---|---|---|---|---|
| Lush Pluck Whl (pluck) | 11 | 33 | 30 | 101 |
| Oo Pad Whl (pad lento) | 95 | 127 | 80 | 15 |
| Vintage OB Pad | 73 | 127 | 65 | 16 |
| Aeon Pad Whl | 0 | 126 | 127 | 60 |
| Soul Bass Split, 16th Note Bass (filtro desligado) | 0 | 67 | 0 | 0 |

`0 / 67 / 0` é o valor de fábrica: aparece em quase todas as camadas com o filtro desligado
(`sd+340` = 0), ou seja, envelope nunca mexido.

## 3. Arpejador (por camada do synth, no sub-bloco layer)

Refeito em 22/12/2026 com **639 programas** (123 camadas com o arpejo ligado). A ordem dos campos segue a do
painel. `ly+138` não é a direção, como se pensava, e `ly+206` não são as oitavas.

| campo | posição | bits | valores | confiança |
|---|---|---|---|---|
| liga | `ly+135` | 1 | | **confirmado** |
| modo | `ly+136` | 2 | 0 Arp, 1 Poly, 2 Gate | **confirmado** pelos nomes |
| PATTERN ligado | `ly+138` | 1 | ligado em 93% das camadas com desenho e em 13% das sem | **confirmado** pelos dados |
| KB SYNC | `ly+139` | 1 | raro | provável |
| RANGE / ENV | `ly+140` | 7, **morfável** | 0–127 = 0 a 4 oitavas; no Gate, a dureza | provável |
| direção | `ly+171` | 2 | 0 Up, 1 Down, 2 Up/Down, 3 Random | provável (ordem do painel) |
| ZIGZAG | `ly+173` | 1 | | provável |
| MST CLK | `ly+174` | 1 | 0 em *Unclocked Pad* | **confirmado** pelos nomes |
| velocidade (RATE) | `ly+175` | 7, **morfável** | ver abaixo | **confirmado** |
| tamanho do padrão | `ly+206` | 4 | passos − 2 (6 = 8 passos, 14 = 16) | **confirmado** |
| acento | `ly+210` | 16 × 2 | 0 sem, o resto com | provável |
| duração | `ly+242` | 16 × 2 | 0 = colcheia (padrão), 1 = curta, 2 = inteira, ligada à próxima, 3 = vazio | vazio **confirmado**; 1 e 2 prováveis |
| lado (pan) | `ly+274` | 16 × 2 | 0 centro, 1 esquerda, 2 direita | provável (os lados podem estar trocados) |

- **Os passos são gravados de trás para a frente:** o passo 1 é o último par de bits de cada campo e o 16 é o
  primeiro. Conferido nos padrões curtos, em que só os últimos pares têm desenho.
- **RATE com o MST CLK ligado:** o curso do knob é dividido em nove partes iguais: 1/2, 1/2T, 1/4, 1/4T, 1/8,
  1/8T, 1/16, 1/16T e 1/32. Bate com os nomes: *TripletGroove* 82 = 1/8T, *16th Note Bass* 89 a 92 = 1/16.
- **RATE com o MST CLK desligado:** o KV usa 30 a 300 BPM no curso do knob; é aproximado.
- **O andamento do programa** (BPM do MST CLK) não foi achado no arquivo: o KV usa o TEMPO dele.
- Camada B: some 408 bits; camada C: 816. O arpejo é guardado mesmo com a camada desligada (*Dual Gates*, camada
  C): o código olha também `syn+10..12`.

No KV (`arpejo_ns4`, em `nordlib/programas.rs`) o padrão vira o DESENHO do editor, na linha PROXIMA: acento = volume 100 e
sem acento = 75; colcheia = metade do passo, curta = 90%, inteira = 100%. Com o PATTERN desligado, um passo só.
Os passos 17 a 32 e os ajustes que o Nord não tem (0.34.0: suingue, escala, deslize...) entram neutros. O KB SYNC
(`ly+139`, raro) ainda não é usado: no KV o arpejo recomeça na primeira tecla.

## 4. Morphs (roda, aftertouch, pedal)

Todo parâmetro morfável é gravado como **31 bits**:

```
[valor 7 bits][roda 8 bits][aftertouch 8 bits][pedal 8 bits]
```

- Cada campo de morph guarda `127 + deslocamento`: **127 = sem morph**. O alvo do morph é
  `valor + (campo − 127)` (pode ir de −127 a +128; o Nord limita ao 0–127). Ex.: *Strings Trem Whl*,
  volume da camada B: valor 0, roda 253 → a roda leva o volume de 0 a 126. *Cassette Pad AT*, volume
  da camada A: valor 102, aftertouch 42 → o aftertouch baixa 85.
- **Ordem confirmada**: 1º campo = roda (é o que todos os programas "…Whl" usam); 2º = aftertouch (os
  quatro programas "… AT" — *Flammable AT*, *Cassette Pad AT*, *Clean Marimba AT*, *Scream Lead AT* —
  usam só esse); 3º = pedal, por eliminação: **nenhum dos 384 programas usa morph de pedal**.
- 122 dos 384 programas têm algum morph.

### O que cada morph pode mexer (posições do valor)

Synth, por camada (L = 0, 1, 2):

| alvo | posição | usos roda / AT nos 384 (A+B+C) |
|---|---|---|
| volume da camada | `syn+18`, `syn+49`, `syn+80` (A, B, C) | 46 / 2 |
| OSC CTRL | `sd+25` | 23 / 1 |
| LFO rate | `sd+133` | 1 / 2 |
| LFO quantidade | `sd+164` | 4 / 0 |
| corte do filtro | `sd+221` | **104** / 3 |
| ressonância | `sd+252` | 8 / 0 |
| quantidade do env. do filtro | `sd+287` | 23 / 0 |
| velocidade do arpejo | `ly+175` | 0 / 0 |
| RANGE / ENV do arpejo | `ly+140` | 1 / 0 |
| não identificado | `ly+308`, `ly+339` (valor 0) | 0 / 0 |

Efeitos (mesma estrutura em cada bloco de efeitos de 55 B: 3 do synth, 2 do piano em `pno+296+440·L`,
1 do órgão em `org+640`); posição dentro do bloco:

| alvo | posição no bloco |
|---|---|
| MOD 1 rate / quantidade | +10 / +41 |
| MOD 2 rate / quantidade | +77 / +108 |
| EQ freq. do médio | +165 |
| drive (AMP) | +196 |
| delay mix / feedback | +301 / +336 |
| reverb mix | +372 |

Piano e órgão: volume das camadas A/B em `pno+14`/`pno+45` e `org+14`/`org+45`.

Os mais usados: corte do filtro na roda (104 camadas), volume das camadas do synth (46), OSC CTRL e
quantidade do envelope do filtro (23 cada).


## 5. Afinação fina do oscilador

**Confirmado:**

| campo | posição | bits | camada A no arquivo |
|---|---|---|---|
| afinação fina | `sd+56` | 7, com sinal (−64..+63) | 0x236, bit 0 |
| semitons (já usado no código) | `sd+63` | 6, com sinal | 0x236, bit 7 |

Camada B: 0x266 bit 0; camada C: 0x296 bit 0.

Exemplos (camadas A / B / C):
- *Detuned Fanfare*: +8 / −8 / 0
- *4 Osc Funk Bass*: +5 / −8 / 0
- *Phat 3 Osc MiniM*: 0 / +14 / +7

Nos 384 programas os valores vão de −10 a +14 e 0 é de longe o mais comum. O bit `sd+55`, logo antes, é
sempre 1 (não faz parte do campo). A unidade (centésimos de semitom ou passos do Nord) não foi conferida.
*Slightly Detuned* tem fina 0 em todas as camadas: o desafinado dele vem de outro lugar (unison ou piano).

## 6. O que ficou em aberto

- No arpejo: a duração curta contra a ligada, os lados do pan, a ordem da direção, o Run (latch), a escala do RATE
  sem o MST CLK e o andamento do programa.
- Os parâmetros morfáveis em `ly+308` e `ly+339`.
- `sd+339` (1 bit logo depois do envelope do filtro).
- O jeito de confirmar: salvar no Stage 4 dois programas iguais mudando só um botão e comparar os bits.
