# Simulação: contas do motor feitas juntas (SIMD)

SIMD é o processador fazer a mesma conta em 4 números (SSE2, todo PC de 64 bits) ou em 8 (AVX2, o caso
do i7-8550U) de uma vez. As notas do synth são quase todo o trabalho do motor
([`cpu-ficha.md`](cpu-ficha.md)) e não dependem umas das outras, então 4 ou 8 delas podem ser calculadas
juntas. Nos efeitos não há notas para juntar, mas alguns repetem a mesma conta (dois canais, bandas do
VOCODER, linhas do REVERB).

**O KV Stage que toca não mudou.** Só as ferramentas de teste ligam a simulação.

## Como usar

| Comando | O que faz |
|---|---|
| `kv-bench simd` | compara 1, 4 e 8 por vez, no tempo e no som (uns 2 minutos na nuvem) |
| `kv-bench simd vozes` (ou `motores`, `tudo`, `efeitos`) | só uma parte; um texto no fim filtra, ex.: `kv-bench simd motores FM` |
| `kv-golden simd` | confere, bit a bit, que o som é o mesmo em todos os cenários de teste, nos 3 modos da SOBREAMOSTRAGEM (`KV_GOLDEN_OS=0`, `1` ou `2` escolhe um) |
| `KV_SIMD=4` ou `KV_SIMD=8` | liga a simulação em qualquer outro comando do kv-bench e do kv-golden |
| `KV_SIMD_RAPIDO=1` | junto com o de cima: seno, exponencial e potência por polinômio |

No PC, depois do `Atualizar-KV.ps1` e com o navegador fechado:

```powershell
C:\KV\ferramentas\avx2\kv-bench.exe simd
```

## Resultado na nuvem (22/12/2026)

Ferramenta compilada para AVX2, como a dll do PC. % de um núcleo, 48 kHz, bloco de 480, a menor de várias
medidas. Os números da nuvem variam uns 10 a 20% de uma rodada para outra, e o processador é outro: vale a
proporção, e falta medir no PC.

### Tudo ligado, 12 notas

4 camadas do synth com unison máximo, 6 efeitos em cada seção e no master, RIG nas 3 seções e FITA:

| Cenário | hoje | 4 por vez | 8 por vez |
|---|---|---|---|
| só o synth A-D e os efeitos, desligada | 48,53 | 18,52 (-62%) | 16,02 (-67%) |
| piano, órgão, synth A-D e efeitos, desligada | 53,30 | 24,48 (-54%) | 20,38 (-62%) |
| só o synth A-D e os efeitos, econômica | 59,00 | 25,00 (-58%) | 20,16 (-66%) |
| piano, órgão, synth A-D e efeitos, econômica | 52,98 | 24,04 (-55%) | 20,83 (-61%) |
| só o synth A-D e os efeitos, máxima | 74,62 | 29,49 (-60%) | 24,46 (-67%) |
| piano, órgão, synth A-D e efeitos, máxima | 83,45 | 33,77 (-60%) | 26,28 (-69%) |

### Os 21 motores, 12 notas, filtro LP24 (hoje → 8 por vez)

| Motor | DESLIGADA | ECONÔMICA | MÁXIMA | MÁXIMA com `KV_SIMD_RAPIDO` |
|---|---|---|---|---|
| ANALOG | 9,04 → 2,25 (-75%) | 11,26 → 2,92 (-74%) | 14,97 → 4,15 (-72%) | -73% |
| WAVETABLE | 9,22 → 3,08 (-67%) | 10,54 → 3,70 (-65%) | 12,79 → 4,49 (-65%) | -65% |
| FM 2 op | 8,78 → 2,94 (-67%) | 12,88 → 4,50 (-65%) | 16,83 → 6,03 (-64%) | -73% |
| FM-X | 10,86 → 6,04 (-44%) | 21,80 → 10,47 (-52%) | 19,45 → 10,29 (-47%) | -78% |
| PHASE DIST | 9,56 → 2,81 (-71%) | 12,88 → 4,15 (-68%) | 16,62 → 5,31 (-68%) | -73% |
| ADITIVO | 14,51 → 4,41 (-70%) | 17,23 → 5,19 (-70%) | 20,51 → 6,68 (-67%) | -68% |
| GRANULAR | 10,06 → 3,71 (-63%) | 11,87 → 4,37 (-63%) | 13,08 → 4,85 (-63%) | -63% |
| FÍSICO | 9,35 → 2,99 (-68%) | 11,21 → 3,82 (-66%) | 13,04 → 4,35 (-67%) | -67% |
| FM 4 op | 16,66 → 5,26 (-68%) | 22,59 → 6,97 (-69%) | 33,03 → 10,97 (-67%) | -75% |
| RING/AM | 9,15 → 2,95 (-68%) | 11,82 → 4,29 (-64%) | 17,00 → 6,07 (-64%) | -74% |
| DCO | 8,78 → 2,41 (-73%) | 13,02 → 3,68 (-72%) | 16,48 → 4,18 (-75%) | -75% |
| PPG | 8,59 → 3,05 (-65%) | 11,21 → 3,92 (-65%) | 14,05 → 4,44 (-68%) | -67% |
| VETOR | 11,54 → 5,48 (-53%) | 14,50 → 6,52 (-55%) | 17,00 → 7,05 (-59%) | -58% |
| LA | 8,65 → 2,86 (-67%) | 15,10 → 4,63 (-69%) | 27,80 → 9,83 (-65%) | -73% |
| iPD | 12,28 → 5,35 (-56%) | 15,52 → 7,79 (-50%) | 23,77 → 10,23 (-57%) | -78% |
| ENSEMBLE | 13,21 → 4,59 (-65%) | 18,29 → 7,14 (-61%) | 28,37 → 10,66 (-62%) | -76% |
| FORMANTES | 9,70 → 2,89 (-70%) | 12,14 → 3,87 (-68%) | 13,54 → 4,25 (-69%) | -68% |
| BANCO FILTROS | 12,70 → 4,26 (-66%) | 14,76 → 4,74 (-68%) | 15,02 → 5,03 (-67%) | -66% |
| ACOPLADOS | 10,05 → 2,72 (-73%) | 16,57 → 4,30 (-74%) | 28,92 → 6,94 (-76%) | -76% |
| RUÍDO | 8,85 → 2,36 (-73%) | 11,66 → 3,13 (-73%) | 12,39 → 3,29 (-73%) | -71% |
| RESSÍNTESE | 12,68 → 5,11 (-60%) | 13,41 → 5,58 (-58%) | 16,54 → 6,44 (-61%) | -62% |

Os que menos ganham são o FM-X, o VETOR e o iPD: passam boa parte do tempo em senos da biblioteca C ou
lendo tabelas, que continuam sendo feitos um por um.

### Efeitos

O custo de um efeito é o mesmo nos 3 modos: a SOBREAMOSTRAGEM só muda as vozes do synth, o órgão e o FM (a
válvula e o PEDAL do AMP já rodam sempre a 4x).

| Efeito | hoje | 4 por vez | 8 por vez |
|---|---|---|---|
| AMP Small (válvula 4x) | 0,94 | 0,65 (-31%) | 0,69 (-27%) |
| AMP JC (válvula 4x) | 0,86 | 0,67 (-21%) | 0,66 (-23%) |
| AMP Twin (válvula 4x) | 0,88 | 0,63 (-29%) | 0,62 (-30%) |
| AMP Rotary (válvula 4x) | 0,71 | 0,50 (-30%) | 0,57 (-20%) |
| AMP LP | 0,22 | 0,14 (-35%) | 0,15 (-33%) |
| AMP HP | 0,23 | 0,15 (-35%) | 0,15 (-35%) |
| AMP PEDAL OD (4x) | 1,48 | 1,47 (-0%) | 1,48 (+0%) |
| RIG válvula | 0,94 | 0,71 (-25%) | 0,68 (-27%) |
| RIG transistor | 1,24 | 1,05 (-16%) | 1,07 (-14%) |
| REVERB Booth | 1,01 | 0,67 (-34%) | 0,68 (-32%) |
| REVERB Room | 0,90 | 0,64 (-29%) | 0,56 (-38%) |
| REVERB Stage | 0,94 | 0,65 (-32%) | 0,65 (-32%) |
| REVERB Hall | 0,96 | 0,65 (-32%) | 0,64 (-33%) |
| REVERB Cathedral | 0,97 | 0,66 (-31%) | 0,66 (-32%) |
| VOCODER 20 bandas | 1,06 | 0,44 (-58%) | 0,33 (-69%) |
| VOCODER 10 bandas | 0,49 | 0,20 (-59%) | 0,18 (-63%) |
| CALOR 0 | 0,31 | 0,20 (-35%) | 0,26 (-17%) |
| CALOR 1 | 0,36 | 0,28 (-21%) | 0,27 (-27%) |
| CALOR 2 | 0,33 | 0,24 (-28%) | 0,26 (-22%) |
| FITA | 0,22 | 0,11 (-52%) | 0,10 (-52%) |
| MOD2 Phaser | 0,49 | 0,32 (-34%) | 0,33 (-33%) |
| MOD2 Vibe | 0,52 | 0,45 (-14%) | 0,46 (-13%) |
| MOD2 Ensemble | 0,60 | 0,55 (-8%) | 0,34 (-44%) |
| MOD1 Wah | 0,20 | 0,19 (-5%) | 0,19 (-7%) |
| MOD1 AutoWah | 0,21 | 0,20 (-7%) | 0,20 (-8%) |

Ficaram como são, porque quase toda conta depende da amostra anterior ou é leitura de um atraso (% de um núcleo entre parênteses): REVERB Spring (0,54), MOD1 Tremolo (0,07), MOD1 AutoPan (0,11), MOD1 RingMod (0,17), MOD1 Pump (0,05), MOD1 Suitcase (0,23), MOD2 Chorus (0,26), MOD2 Flanger (0,69), MOD2 Spin (0,32), MOD2 Detune (0,33), COMP + DELAY (0,39).
No PEDAL OD só o EQ entrou no SIMD, e ele quase não pesa. A reverberação por IR não foi testada: o
compilador já faz as contas dela em SIMD.

### Quantas notas fazem diferença (ANALOG, DESLIGADA)

| Synth ANALOG | hoje | 4 por vez | 8 por vez |
|---|---|---|---|
| ANALOG SAW, filtro LP24, 1 nota(s) | 1,21 | 1,16 (-4%) | 1,14 (-6%) |
| ANALOG SAW, filtro LP24, 4 nota(s) | 3,40 | 1,30 (-62%) | 1,31 (-62%) |
| ANALOG SAW, filtro LP24, 8 nota(s) | 6,13 | 2,07 (-66%) | 1,39 (-77%) |
| ANALOG SAW, filtro LP24, 12 nota(s) | 8,25 | 2,93 (-64%) | 2,19 (-73%) |
| ANALOG SAW, filtro LP24, 16 nota(s) | 8,85 | 2,85 (-68%) | 2,20 (-75%) |
| ANALOG SAW, unison máximo, 12 notas | 9,29 | 3,15 (-66%) | 2,44 (-74%) |
| ANALOG SUPER SAW, 12 notas | 10,92 | 3,70 (-66%) | 3,03 (-72%) |
| ANALOG SAW, filtro escada, 12 notas | 16,23 | 4,72 (-71%) | 3,40 (-79%) |
| 4 camadas do synth, unison máximo, 12 | 37,06 | 11,99 (-68%) | 7,89 (-79%) |

Com uma nota só quase não há ganho: ele aparece a partir de umas 4 notas.

## O som

- **4 e 8 por vez: igual bit a bit.** Os 2058 casos do kv-golden (686 cenários nos 3 modos) saem iguais com 4 e com 8. Os testes da biblioteca
  conferem também os 21 motores com 5 combinações de filtro e OSC 2, os timbres de fábrica do FM-X e os
  36 casos de efeito. As contas são as mesmas e na mesma ordem (sem a instrução FMA, que mudaria o último bit).
- **`KV_SIMD_RAPIDO=1`: muda muito pouco.** A maior diferença medida nos motores foi de -120 dBFS e, nos
  efeitos, de -91 dBFS (RIG com transistor). Só vale a pena nos motores cheios de senos: no FM-X o ganho
  vai de uns 45% para uns 78%. Nos efeitos não ganhou nada, fora o VOCODER.

## O que a simulação cobre

- **Synth:** os 21 motores, todas as ondas, OSC 2, sub-oscilador, ruído, passa-altas, anel, unison, DRIVE,
  todos os filtros, envelopes, LFO, vibrato, MORPH e glide, nos 3 modos da SOBREAMOSTRAGEM.
- **Uma voz por vez dentro do grupo:** os filtros de época (SEM, MS-20 e os outros) e, na ECONÔMICA e na
  MÁXIMA, a parte interna do GRANULAR, do FÍSICO e do FM 4 OP.
- **De fora:** arpejo e amostras Nord no synth, piano e órgão.

Código: `tools/kv-nord/src/simd.rs` (as contas de 4 e 8), `synth_simd.rs`, `synth_engines_simd.rs`,
`fm_simd.rs`, `oversample_simd.rs` e `kvfx_simd.rs`; no VOCODER, CALOR, FITA e RIG, dentro do próprio arquivo.
Esse código vai junto na dll (uns 0,8 MB a mais na nuvem), desligado; ele não muda o tempo nem o som.

## Se for para o motor que toca

1. Medir no PC (`kv-bench simd`).
2. Ligar nas vozes do synth, nos 21 motores e nos 3 modos: é onde está quase todo o ganho.
3. Ligar no VOCODER, no REVERB e na válvula do AMP. Os outros efeitos economizam menos de 0,3% de um núcleo
   cada um.
4. Decidir o `KV_SIMD_RAPIDO` à parte, só para o FM-X e os outros FM, porque muda o som (abaixo do que se ouve).
