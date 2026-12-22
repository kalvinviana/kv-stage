# Contas do motor feitas juntas (SIMD)

SIMD é o processador fazer a mesma conta em 4 números (SSE2, todo PC de 64 bits) ou em 8 (AVX2, o caso
do i7-8550U) de uma vez. As notas do synth são quase todo o trabalho do motor
([`cpu-ficha.md`](cpu-ficha.md)) e não dependem umas das outras, então 4 ou 8 delas podem ser calculadas
juntas. Nos efeitos não há notas para juntar, mas alguns repetem a mesma conta (dois canais, bandas do
VOCODER, linhas do REVERB).

**Ligado no motor desde a 0.30.0.** O motor vê o processador e escolhe 4 ou 8 por vez; o `diag.txt` diz qual está em uso.
O som é igual, bit a bit, ao de uma nota por vez.

## Como usar

| Comando | O que faz |
|---|---|
| `kv-bench simd` | compara 1, 4 e 8 por vez, no tempo e no som (uns 2 minutos na nuvem) |
| `kv-bench simd vozes` (ou `motores`, `tudo`, `efeitos`) | só uma parte; um texto no fim filtra, ex.: `kv-bench simd motores FM` |
| `kv-golden simd` | confere, bit a bit, que o som é o mesmo em todos os cenários de teste, nos 3 modos da SOBREAMOSTRAGEM (`KV_GOLDEN_OS=0`, `1` ou `2` escolhe um) |
| `KV_SIMD=0`, `4` ou `8` | escolhe quantas por vez, no KV Stage e em qualquer comando das ferramentas (0 = uma por vez) |
| `KV_BENCH_NOTAS`, `KV_BENCH_BLOCO` | com `kv-bench simd motores`: quantas notas e o tamanho do bloco |
| `KV_SIMD_RAPIDO=1` | só para teste, desligado no KV Stage: seno, exponencial e potência por polinômio |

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

| Cenário | 1 por vez | 4 por vez | 8 por vez |
|---|---|---|---|
| só o synth A-D e os efeitos, desligada | 55,37 | 22,02 (-60%) | 18,51 (-67%) |
| piano, órgão, synth A-D e efeitos, desligada | 61,00 | 26,68 (-56%) | 23,28 (-62%) |
| só o synth A-D e os efeitos, econômica | 66,18 | 26,74 (-60%) | 22,27 (-66%) |
| piano, órgão, synth A-D e efeitos, econômica | 70,44 | 31,83 (-55%) | 27,05 (-62%) |
| só o synth A-D e os efeitos, máxima | 93,85 | 36,49 (-61%) | 28,95 (-69%) |
| piano, órgão, synth A-D e efeitos, máxima | 99,76 | 41,67 (-58%) | 34,23 (-66%) |

### Os 21 motores, 12 notas, filtro LP24 (1 → 8 por vez)

| Motor | DESLIGADA | ECONÔMICA | MÁXIMA | MÁXIMA com `KV_SIMD_RAPIDO` |
|---|---|---|---|---|
| ANALOG | 11,11 → 2,62 (-76%) | 13,66 → 3,44 (-75%) | 18,62 → 4,91 (-74%) | -73% |
| WAVETABLE | 10,97 → 3,78 (-66%) | 13,40 → 4,76 (-64%) | 15,45 → 5,38 (-65%) | -65% |
| FM 2 op | 11,17 → 3,66 (-67%) | 15,60 → 5,44 (-65%) | 19,93 → 7,48 (-62%) | -72% |
| FM-X | 13,24 → 6,95 (-48%) | 25,56 → 12,35 (-52%) | 25,21 → 12,37 (-51%) | -79% |
| PHASE DIST | 11,76 → 3,38 (-71%) | 15,30 → 4,96 (-68%) | 19,79 → 6,48 (-67%) | -74% |
| ADITIVO | 18,38 → 5,17 (-72%) | 20,74 → 6,02 (-71%) | 22,91 → 6,72 (-71%) | -71% |
| GRANULAR | 11,40 → 4,16 (-64%) | 13,76 → 5,01 (-64%) | 16,28 → 5,78 (-64%) | -65% |
| FÍSICO | 11,12 → 3,67 (-67%) | 13,54 → 4,48 (-67%) | 15,63 → 5,11 (-67%) | -67% |
| FM 4 op | 18,01 → 5,28 (-71%) | 26,39 → 8,58 (-67%) | 40,15 → 13,57 (-66%) | -75% |
| RING/AM | 11,09 → 3,50 (-68%) | 14,78 → 5,23 (-65%) | 19,44 → 7,03 (-64%) | -73% |
| DCO | 11,42 → 3,01 (-74%) | 15,13 → 4,11 (-73%) | 19,34 → 5,07 (-74%) | -74% |
| PPG | 11,10 → 3,78 (-66%) | 13,25 → 4,73 (-64%) | 15,57 → 5,41 (-65%) | -65% |
| VETOR | 14,06 → 5,72 (-59%) | 17,20 → 6,45 (-62%) | 18,99 → 7,20 (-62%) | -62% |
| LA | 11,02 → 3,43 (-69%) | 17,10 → 5,12 (-70%) | 22,16 → 7,38 (-67%) | -73% |
| iPD | 11,23 → 4,39 (-61%) | 16,73 → 6,83 (-59%) | 22,15 → 9,87 (-55%) | -74% |
| ENSEMBLE | 14,98 → 5,42 (-64%) | 22,66 → 8,29 (-63%) | 33,48 → 13,03 (-61%) | -76% |
| FORMANTES | 11,94 → 3,67 (-69%) | 14,14 → 4,52 (-68%) | 16,47 → 5,08 (-69%) | -69% |
| BANCO FILTROS | 14,53 → 6,12 (-58%) | 16,96 → 6,85 (-60%) | 19,11 → 7,64 (-60%) | -59% |
| ACOPLADOS | 12,31 → 3,18 (-74%) | 20,80 → 5,51 (-74%) | 35,38 → 8,51 (-76%) | -76% |
| RUÍDO | 10,87 → 2,81 (-74%) | 13,00 → 3,60 (-72%) | 15,25 → 4,37 (-71%) | -72% |
| RESSÍNTESE | 15,11 → 6,00 (-60%) | 17,69 → 6,85 (-61%) | 19,65 → 7,44 (-62%) | -64% |

Os que menos ganham são o FM-X, o VETOR e o iPD: passam boa parte do tempo em senos da biblioteca C ou
lendo tabelas, que continuam sendo feitos um por um.

### Efeitos

O custo de um efeito é o mesmo nos 3 modos: a SOBREAMOSTRAGEM só muda as vozes do synth, o órgão e o FM (a
válvula e o PEDAL do AMP já rodam sempre a 4x).

| Efeito | 1 por vez | 4 por vez | 8 por vez |
|---|---|---|---|
| AMP Small (válvula 4x) | 0,83 | 0,61 (-27%) | 0,66 (-21%) |
| AMP JC (válvula 4x) | 0,77 | 0,60 (-22%) | 0,65 (-16%) |
| AMP Twin (válvula 4x) | 0,84 | 0,60 (-28%) | 0,65 (-22%) |
| AMP Rotary (válvula 4x) | 0,84 | 0,60 (-28%) | 0,65 (-22%) |
| AMP LP | 0,26 | 0,18 (-33%) | 0,18 (-33%) |
| AMP HP | 0,28 | 0,18 (-36%) | 0,18 (-36%) |
| AMP PEDAL OD (4x) | 1,76 | 1,75 (-0%) | 1,76 (+0%) |
| RIG válvula | 0,98 | 0,80 (-19%) | 0,80 (-18%) |
| RIG transistor | 1,22 | 1,03 (-15%) | 1,04 (-15%) |
| REVERB Booth | 0,85 | 0,64 (-25%) | 0,63 (-26%) |
| REVERB Room | 0,88 | 0,64 (-27%) | 0,63 (-29%) |
| REVERB Stage | 0,84 | 0,63 (-26%) | 0,63 (-25%) |
| REVERB Hall | 0,85 | 0,63 (-26%) | 0,63 (-26%) |
| REVERB Cathedral | 0,85 | 0,64 (-24%) | 0,64 (-25%) |
| VOCODER 20 bandas | 0,85 | 0,29 (-66%) | 0,21 (-76%) |
| VOCODER 10 bandas | 0,42 | 0,17 (-59%) | 0,14 (-67%) |
| CALOR 0 | 0,29 | 0,22 (-26%) | 0,22 (-26%) |
| CALOR 1 | 0,34 | 0,25 (-25%) | 0,25 (-25%) |
| CALOR 2 | 0,29 | 0,22 (-26%) | 0,22 (-26%) |
| FITA | 0,23 | 0,11 (-50%) | 0,11 (-50%) |
| MOD2 Phaser | 0,46 | 0,35 (-25%) | 0,35 (-25%) |
| MOD2 Vibe | 0,53 | 0,49 (-9%) | 0,49 (-9%) |
| MOD2 Ensemble | 0,61 | 0,65 (+8%) | 0,37 (-40%) |
| MOD1 Wah | 0,20 | 0,19 (-3%) | 0,19 (-3%) |
| MOD1 AutoWah | 0,22 | 0,20 (-8%) | 0,20 (-8%) |

Ficaram como são, porque quase toda conta depende da amostra anterior ou é leitura de um atraso (% de um núcleo entre parênteses): REVERB Spring (0,47), MOD1 Tremolo (0,06), MOD1 AutoPan (0,10), MOD1 RingMod (0,14), MOD1 Pump (0,04), MOD1 Suitcase (0,25), MOD2 Chorus (0,23), MOD2 Flanger (0,68), MOD2 Spin (0,31), MOD2 Detune (0,34), COMP + DELAY (0,30).
No PEDAL OD só o EQ entrou no SIMD, e ele quase não pesa. A reverberação por IR não foi testada: o
compilador já faz as contas dela em SIMD.

### Quantas notas fazem diferença (ANALOG, DESLIGADA)

| Synth ANALOG | 1 por vez | 4 por vez | 8 por vez |
|---|---|---|---|
| ANALOG SAW, filtro LP24, 1 nota(s) | 1,64 | 1,69 (+3%) | 1,65 (+1%) |
| ANALOG SAW, filtro LP24, 4 nota(s) | 4,16 | 1,54 (-63%) | 1,56 (-62%) |
| ANALOG SAW, filtro LP24, 8 nota(s) | 7,65 | 2,54 (-67%) | 1,66 (-78%) |
| ANALOG SAW, filtro LP24, 12 nota(s) | 11,17 | 3,47 (-69%) | 2,65 (-76%) |
| ANALOG SAW, filtro LP24, 16 nota(s) | 11,16 | 3,57 (-68%) | 2,67 (-76%) |
| ANALOG SAW, unison máximo, 12 notas | 11,48 | 3,80 (-67%) | 2,94 (-74%) |
| ANALOG SUPER SAW, 12 notas | 12,73 | 4,26 (-67%) | 3,30 (-74%) |
| ANALOG SAW, filtro escada, 12 notas | 19,35 | 5,65 (-71%) | 4,14 (-79%) |
| 4 camadas do synth, unison máximo, 12 | 44,69 | 13,59 (-70%) | 9,92 (-78%) |

Uma nota sozinha segue o caminho de uma por vez: com o SIMD ela gastava até 36% mais na MÁXIMA, porque não há o que
juntar. Com 2 notas o ganho já é de 15% a 39%, e com 4, em blocos de 64, de 39% a 63%, conforme o motor.

## O som

- **4 e 8 por vez: igual bit a bit.** Os 2058 casos do kv-golden (686 cenários nos 3 modos) saem iguais com 4 e com 8. As 1766 assinaturas do
  `kv-golden hashes` são as mesmas da 0.29.0. Os testes da biblioteca
  conferem também os 21 motores com 5 combinações de filtro e OSC 2, os timbres de fábrica do FM-X e os
  36 casos de efeito. As contas são as mesmas e na mesma ordem (sem a instrução FMA, que mudaria o último bit).
- **`KV_SIMD_RAPIDO=1`: muda muito pouco.** A maior diferença medida nos motores foi de -120 dBFS e, nos
  efeitos, de -91 dBFS (RIG com transistor). Só vale a pena nos motores cheios de senos: no FM-X o ganho
  vai de uns 50% para uns 78%. Nos efeitos não ganhou nada, fora o VOCODER.

## O que o SIMD cobre

- **Synth:** os 21 motores, todas as ondas, OSC 2, sub-oscilador, ruído, passa-altas, anel, unison, DRIVE,
  todos os filtros, envelopes, LFO, vibrato, MORPH e glide, nos 3 modos da SOBREAMOSTRAGEM.
- **Uma voz por vez dentro do grupo:** os filtros de época (SEM, MS-20 e os outros) e, na ECONÔMICA e na
  MÁXIMA, a parte interna do GRANULAR, do FÍSICO e do FM 4 OP.
- **De fora:** uma nota sozinha, arpejo (no FM-X, só enquanto uma nota desliza) e amostras Nord no synth, piano e órgão.

Código: `tools/kv-nord/src/simd.rs` (as contas de 4 e 8), `synth_simd.rs`, `synth_engines_simd.rs`,
`fm_simd.rs`, `oversample_simd.rs` e `kvfx_simd.rs`; no VOCODER, CALOR, FITA e RIG, dentro do próprio arquivo.
O caminho de uma nota por vez (`render_frame`, `ExtVoice::tick` e o `process` de cada efeito) continua no código e é a
referência dos testes: quem mudar uma conta de um lado tem de mudar do outro, e o `kv-golden simd` acusa se esquecer.
O `kv-golden trocas` (e o teste `simd_trocas`, com 42 casos) troca parâmetros, efeitos e motores ao acaso com notas soando e exige o mesmo som com 0, 4
e 8. Foi ele, com a revisão de 22/12, que levou à 0.32.4: o ENSEMBLE depois do SPIN lia o lado direito com o atraso
errado. Os testes de antes não viam porque cada efeito começava do zero.

O teste `pilha` confere que o bloco cabe em 256 KB de pilha, e o `sem_alocacao`, que nada pede memória.

## O que falta

1. Medir no PC (`kv-bench simd`).
2. Decidir o `KV_SIMD_RAPIDO`: levaria o FM-X de uns 50% para uns 78% menos, mas muda o som (até -120 dBFS), então só
   depois de ouvir.
