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
| `kv-bench simd` | compara 1, 4 e 8 por vez, no tempo e no som, com a margem de cada linha e a velocidade do processador (uns 5 minutos) |
| `kv-bench simd vozes` (ou `motores`, `tudo`, `efeitos`) | só uma parte; um texto no fim filtra, ex.: `kv-bench simd motores FM` |
| `kv-golden simd` | confere, bit a bit, que o som é o mesmo em todos os cenários de teste, nos 3 modos da SOBREAMOSTRAGEM (`KV_GOLDEN_OS=0`, `1` ou `2` escolhe um) |
| `KV_SIMD=0`, `4` ou `8` | escolhe quantas por vez, no KV Stage e em qualquer comando das ferramentas (0 = uma por vez) |
| `KV_BENCH_NOTAS`, `KV_BENCH_BLOCO` | com `kv-bench simd motores`: quantas notas e o tamanho do bloco |
| `KV_SIMD_RAPIDO=1` | só para teste, desligado no KV Stage: seno, exponencial e potência por polinômio |

No PC, depois do `Atualizar-Tudo.ps1`, com o navegador fechado e o carregador ligado:

```powershell
C:\KV\ferramentas\avx2\kv-bench.exe simd
```

### Como a medida é feita

- **Voltas:** a lista inteira é medida várias vezes, e em cada volta 1, 4 e 8 por vez se alternam. Um período ruim do PC (outro
  programa, calor) cai sobre todos, e não sobre um só.
- **Pisos:** de cada bloco vale a passada mais rápida. Uma interrupção do Windows estraga um bloco, não a medida.
- **Margem (± pontos):** as voltas são separadas em duas metades, e a margem é quanto elas discordam. A linha é repetida até a
  margem ficar pequena, no máximo 10 voltas (`KV_BENCH_VOLTAS` muda). Acima de 3 pontos ela sai com `?`: feche programas e repita.
- **GHz:** a velocidade real do processador naquela hora, medida com uma conta de duração conhecida, sem sensor nem administrador.
  No fim ele diz quanto os outros programas gastaram.
- **Tabela para o Excel:** `KV_BENCH_CSV=arquivo.csv` grava tudo.

Conferido na nuvem, repetindo 3 vezes os 21 motores na DESLIGADA. Os números dizem quanto o ganho mudou de uma rodada para outra:

| Situação | Medida antiga: metade dos motores / o pior | Medida nova: metade dos motores / o pior |
|---|---|---|
| máquina livre | 1,3 / 5,2 pontos | 0,4 / 1,0 ponto |
| máquina ocupada de propósito (47% com outros programas) | 3,8 / 11,7 pontos | 1,2 / 2,7 pontos |

O custo absoluto ainda varia (até 8% livre, 13% ocupada): para comparar versões, vale o ganho, ou a CPU junto com os GHz.

## Resultado na nuvem (22/12/2026)

Ferramenta compilada para AVX2, como a dll do PC. % de um núcleo, 48 kHz, bloco de 480, a menor de várias
medidas. Os números da nuvem variam uns 10 a 20% de uma rodada para outra, e o processador é outro: vale a
proporção. A medida do PC está mais abaixo.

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
lendo tabelas, que continuam sendo feitos um por um. (A tabela é de antes da 0.61.2, que deixou a leitura das
tabelas do VETOR mais leve: [`cpu-ficha.md`](cpu-ficha.md).)

**Cuidado ao mexer:** conta com `V` (F4 ou F8) nunca vai dentro de uma closure. O compilador pode deixar a closure fora da
rotina AVX2, e aí cada conta vira uma chamada: o som é o mesmo, mas custa várias vezes mais. Use uma função
`#[inline(always)]` ou uma macro. O `tools/qa/simd-inteiro.sh` confere em todo PR.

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

## Resultado no PC de palco (22/12/2026)

i7-8550U, `C:\KV\ferramentas\avx2\kv-bench.exe simd` da 0.34.2 (build 300), 48 kHz, bloco de 480, **com o Chrome aberto** e com a
medida antiga. O navegador deixa os números absolutos mais altos e mais irregulares (há linhas em que 12 notas gastam mais que 16). A proporção
entre 1, 4 e 8 por vez vale, porque as medidas são alternadas.

- **O ganho da nuvem se confirma:** com 8 por vez, metade das medidas dos motores gasta 67% menos ou melhor; vai de 29% a 79% menos.
- **Tudo ligado na MÁXIMA:** de 145,8% para 51,5% de um núcleo. Sem o SIMD não cabia num núcleo só.
- **8 por vez é melhor que 4** em quase tudo, e é o que o motor escolhe sozinho neste PC.
- **Som:** igual bit a bit com 4 e com 8 em todas as linhas.
- **BANCO DE FILTROS é o que menos ganha:** 29% a 46% menos, contra 58% a 60% na nuvem, e com 8 não fica melhor que com 4. Uma
  causa provável, ainda não medida, é a potência da biblioteca C do Windows, chamada uma nota por vez (ver `synth_engines_simd.rs`).
- **PEDAL OD:** saiu 12% a 17% mais caro com o SIMD (0,3 a 0,4 ponto de um núcleo). Na nuvem dava igual; pode ser oscilação.

### Tudo ligado, 12 notas (PC)

| Cenário | 1 por vez | 4 por vez | 8 por vez |
|---|---|---|---|
| só o synth A-D e os efeitos, desligada | 69,25 | 30,75 (-56%) | 24,96 (-64%) |
| piano, órgão, synth A-D e efeitos, desligada | 78,01 | 37,37 (-52%) | 32,95 (-58%) |
| só o synth A-D e os efeitos, econômica | 83,05 | 38,33 (-54%) | 31,18 (-62%) |
| piano, órgão, synth A-D e efeitos, econômica | 99,20 | 44,89 (-55%) | 38,87 (-61%) |
| só o synth A-D e os efeitos, máxima | 136,39 | 51,13 (-63%) | 41,54 (-70%) |
| piano, órgão, synth A-D e efeitos, máxima | 145,77 | 58,13 (-60%) | 51,54 (-65%) |

### Os 21 motores, 12 notas, filtro LP24 (PC, 1 → 8 por vez)

| Motor | DESLIGADA | ECONÔMICA | MÁXIMA | MÁXIMA com `KV_SIMD_RAPIDO` |
|---|---|---|---|---|
| ANALOG | 14,86 → 3,60 (-76%) | 18,10 → 5,02 (-72%) | 25,37 → 6,07 (-76%) | -76% |
| WAVETABLE | 12,53 → 4,52 (-64%) | 16,91 → 5,52 (-67%) | 20,15 → 6,10 (-70%) | -70% |
| FM 2 op | 10,98 → 4,13 (-62%) | 18,23 → 6,19 (-66%) | 28,23 → 9,01 (-68%) | -77% |
| FM-X | 17,21 → 8,80 (-49%) | 36,12 → 18,30 (-49%) | 36,97 → 16,20 (-56%) | -83% |
| PHASE DIST | 11,44 → 3,47 (-70%) | 18,68 → 6,25 (-67%) | 28,80 → 7,40 (-74%) | -77% |
| ADITIVO | 20,30 → 5,98 (-71%) | 22,64 → 7,79 (-66%) | 26,68 → 8,97 (-66%) | -68% |
| GRANULAR | 13,67 → 5,47 (-60%) | 16,41 → 7,03 (-57%) | 21,85 → 7,79 (-64%) | -66% |
| FÍSICO | 12,45 → 5,03 (-60%) | 16,03 → 6,23 (-61%) | 20,63 → 7,23 (-65%) | -66% |
| FM 4 op | 20,75 → 6,40 (-69%) | 33,01 → 11,63 (-65%) | 59,39 → 17,24 (-71%) | -83% |
| RING/AM | 11,95 → 3,88 (-68%) | 18,41 → 6,58 (-64%) | 31,04 → 9,00 (-71%) | -80% |
| DCO | 10,95 → 2,98 (-73%) | 19,68 → 4,66 (-76%) | 26,57 → 5,52 (-79%) | -79% |
| PPG | 12,02 → 4,19 (-65%) | 17,64 → 5,17 (-71%) | 20,33 → 6,37 (-69%) | -71% |
| VETOR | 18,66 → 6,95 (-63%) | 22,01 → 8,35 (-62%) | 28,95 → 9,30 (-68%) | -64% |
| LA | 12,39 → 3,54 (-71%) | 20,57 → 6,44 (-69%) | 34,77 → 9,11 (-74%) | -80% |
| iPD | 16,09 → 5,35 (-67%) | 23,03 → 12,19 (-47%) | 39,11 → 16,75 (-57%) | -78% |
| ENSEMBLE | 20,15 → 7,97 (-60%) | 37,40 → 13,60 (-64%) | 59,00 → 22,34 (-62%) | -80% |
| FORMANTES | 13,39 → 3,82 (-71%) | 18,15 → 5,41 (-70%) | 21,53 → 6,19 (-71%) | -69% |
| BANCO FILTROS | 17,44 → 12,31 (-29%) | 22,20 → 13,71 (-38%) | 26,38 → 14,28 (-46%) | -49% |
| ACOPLADOS | 15,27 → 3,76 (-75%) | 26,92 → 6,16 (-77%) | 40,32 → 8,80 (-78%) | -79% |
| RUÍDO | 11,18 → 2,97 (-73%) | 14,44 → 4,98 (-66%) | 19,03 → 5,02 (-74%) | -72% |
| RESSÍNTESE | 18,11 → 8,09 (-55%) | 21,45 → 9,47 (-56%) | 26,02 → 9,80 (-62%) | -58% |

### Efeitos (PC)

| Efeito | 1 por vez | 4 por vez | 8 por vez |
|---|---|---|---|
| AMP Small (válvula 4x) | 1,21 | 0,82 (-32%) | 0,76 (-37%) |
| AMP JC (válvula 4x) | 1,10 | 0,85 (-23%) | 0,85 (-23%) |
| AMP Twin (válvula 4x) | 1,16 | 0,84 (-28%) | 0,77 (-34%) |
| AMP Rotary (válvula 4x) | 1,32 | 0,98 (-26%) | 0,94 (-29%) |
| AMP LP | 0,20 | 0,18 (-10%) | 0,18 (-10%) |
| AMP HP | 0,21 | 0,18 (-14%) | 0,20 (-5%) |
| AMP PEDAL OD (4x) | 2,35 | 2,62 (+11%) | 2,74 (+17%) |
| RIG válvula | 1,04 | 0,73 (-30%) | 0,71 (-32%) |
| RIG transistor | 1,67 | 1,23 (-26%) | 1,24 (-26%) |
| REVERB Booth | 1,17 | 0,76 (-35%) | 0,82 (-30%) |
| REVERB Room | 1,20 | 0,74 (-38%) | 0,74 (-38%) |
| REVERB Stage | 1,39 | 0,93 (-33%) | 0,94 (-32%) |
| REVERB Hall | 1,07 | 0,70 (-35%) | 0,75 (-30%) |
| REVERB Cathedral | 1,15 | 0,74 (-36%) | 0,79 (-31%) |
| VOCODER 20 bandas | 1,26 | 0,45 (-64%) | 0,31 (-75%) |
| VOCODER 10 bandas | 0,74 | 0,30 (-59%) | 0,22 (-70%) |
| CALOR 0 | 0,43 | 0,32 (-26%) | 0,32 (-26%) |
| CALOR 1 | 0,46 | 0,37 (-20%) | 0,35 (-24%) |
| CALOR 2 | 0,40 | 0,28 (-30%) | 0,30 (-25%) |
| FITA | 0,36 | 0,16 (-56%) | 0,16 (-56%) |
| MOD2 Phaser | 0,66 | 0,37 (-44%) | 0,39 (-41%) |
| MOD2 Vibe | 0,62 | 0,52 (-16%) | 0,52 (-16%) |
| MOD2 Ensemble | 0,80 | 0,59 (-26%) | 0,36 (-55%) |
| MOD1 Wah | 0,20 | 0,19 (-5%) | 0,18 (-10%) |
| MOD1 AutoWah | 0,30 | 0,24 (-20%) | 0,24 (-20%) |

### Quantas notas fazem diferença (PC, ANALOG, DESLIGADA)

| Synth ANALOG | 1 por vez | 4 por vez | 8 por vez |
|---|---|---|---|
| ANALOG SAW, filtro LP24, 1 nota(s) | 2,02 | 2,18 (+8%) | 2,12 (+5%) |
| ANALOG SAW, filtro LP24, 4 nota(s) | 4,63 | 1,85 (-60%) | 1,81 (-61%) |
| ANALOG SAW, filtro LP24, 8 nota(s) | 8,87 | 2,72 (-69%) | 2,31 (-74%) |
| ANALOG SAW, filtro LP24, 12 nota(s) | 14,73 | 4,77 (-68%) | 3,65 (-75%) |
| ANALOG SAW, filtro LP24, 16 nota(s) | 12,84 | 4,26 (-67%) | 3,12 (-76%) |
| ANALOG SAW, unison máximo, 12 notas | 13,06 | 4,36 (-67%) | 4,18 (-68%) |
| ANALOG SUPER SAW, 12 notas | 15,50 | 5,01 (-68%) | 4,07 (-74%) |
| ANALOG SAW, filtro escada, 12 notas | 26,06 | 7,88 (-70%) | 6,39 (-75%) |
| 4 camadas do synth, unison máximo, 12 | 55,91 | 15,28 (-73%) | 11,46 (-80%) |

### O motor inteiro, antes e depois

| Cenário do `Testar-KV.ps1` (o motor dividido em 4 núcleos), navegador fechado | 0.29.0, sem SIMD (21/12, 23:44) | 0.34.2, com SIMD (22/12, 19:37) |
|---|---|---|
| TUDO + synth A-D, máxima, bloco 480 | 58,8% | 31,1% |
| TUDO + synth A-D, econômica, bloco 480 | 40,5% | 27,6% |
| TUDO + synth A-D, desligada, bloco 480 | 35,9% | 25,7% |
| TUDO + VOCODER 20 bandas, máxima, bloco 480 | 52,5% | 30,3% |
| TUDO + synth A-D, máxima, bloco 128 | 50,9% | 31,8% |
| TUDO + synth A-D, máxima, bloco 64 | 53,3% | 36,0% |
| TUDO + synth A-D, máxima, 44,1 kHz | 46,0% | 30,3% |
| TUDO + synth A-D, máxima, 96 kHz | 101,2% | 62,5% |

As duas versões têm outras mudanças além do SIMD, mas ele é a que pesa na CPU.

**O calor atrapalha mais que o navegador.** Dez minutos depois, às 19:47, a mesma conta (0.35.0, também com o navegador fechado)
deu 43,2% no bloco 128, 50,7% no 64 e 96,9% a 96 kHz. Na mesma noite, com os testes rodando, o PC chegou a 93-94 °C e o
processador caiu de uns 3,9 GHz para 2,5 a 3,0 GHz. O calor explica bem a diferença, mas não ficou provado, porque aquela rodada não
anotava a temperatura. Desde então o `Testar-KV.ps1` anota.

## O som

- **4 e 8 por vez: igual bit a bit.** Os 2058 casos do kv-golden (686 cenários nos 3 modos) saem iguais com 4 e com 8. As 1766 assinaturas do
  `kv-golden hashes` são as mesmas da 0.29.0. Os testes da biblioteca
  conferem também os 21 motores com 5 combinações de filtro e OSC 2, os timbres de fábrica do FM-X e os
  36 casos de efeito. As contas são as mesmas e na mesma ordem (sem a instrução FMA, que mudaria o último bit).
- **`KV_SIMD_RAPIDO=1`: muda muito pouco.** A maior diferença medida nos motores foi de -120 dBFS e, nos
  efeitos, de -91 dBFS (RIG com transistor). Só vale a pena nos motores cheios de senos: no FM-X o ganho
  vai de uns 50% para uns 78%. Nos efeitos não ganhou nada, fora o VOCODER.

## O que o SIMD cobre

- **Synth:** os 23 motores, todas as ondas, OSC 2, sub-oscilador, ruído, passa-altas, anel, unison, DRIVE,
  todos os filtros, envelopes, LFO, vibrato, MORPH e glide, nos 3 modos da SOBREAMOSTRAGEM.
- **Filtros de época** (SEM, IR3109, MS-20, CS-80, SSM, CEM, DIODO, ARP, DIGITAL), em LEVE e ALTA: todas as
  vozes juntas desde a 0.43.0 (`vcascade` e `vsvf2` em `simd.rs`). Antes eram uma voz por vez dentro do grupo e
  pesavam mais que a escada; com 12 notas (nuvem, um núcleo) os de 4 polos foram de 8,5% para 3,3% em LEVE e de
  27,6% para 7% em ALTA, e os de 2 polos de 3,4-4,2% para 1,8-2,2%. A FIEL (0.46.0, `vepoca_fiel` e `vsvf2_ota`)
  também vai com todas as vozes juntas: 7,4% nos de 4 polos e 4,0-4,2% nos de 2 polos.
  A TOLERÂNCIA DAS VOZES (0.47.0) também: os tempos de envelope de cada placa (`venv_s`, as contas de
  `EnvK::escala`) e o corte de cada placa entram nas pistas, sem custo medido.
  A FIDELIDADE MOOG (0.57.0) também: o 3º oscilador (`vsimples`), a escada de 18, 12 e 6 dB (`vladder_tap`) e o
  OVERLOAD (a saída do filtro de cada pista volta na entrada). Com 12 notas (nuvem, um núcleo) pesa igual à escada
  de 24 dB: 5,4-5,8% contra 5,4%.
- **Uma voz por vez dentro do grupo:** na ECONÔMICA e na MÁXIMA, a parte interna do GRANULAR, do FÍSICO e do FM 4 OP;
  em todos os modos, a do VCO SUB (0.59.0) e a do VPM (0.60.0).
- **De fora:** uma nota sozinha, arpejo (no FM-X, só enquanto uma nota desliza), LFO DISPARA ENV e amostras Nord no synth, piano e órgão.

Código: `tools/kv-nord/src/simd.rs` (as contas de 4 e 8), `synth_simd.rs`, `synth_engines_simd.rs`,
`fm_simd.rs`, `oversample_simd.rs` e `kvfx_simd.rs`; no VOCODER, CALOR, FITA e RIG, dentro do próprio arquivo.
O caminho de uma nota por vez (`render_frame`, `ExtVoice::tick` e o `process` de cada efeito) continua no código e é a
referência dos testes: quem mudar uma conta de um lado tem de mudar do outro, e o `kv-golden simd` acusa se esquecer.
O `kv-golden trocas` (e o teste `simd_trocas`, com 42 casos) troca parâmetros, efeitos e motores ao acaso com notas soando e exige o mesmo som com 0, 4
e 8. Foi ele, com a revisão de 22/12, que levou à 0.32.4: o ENSEMBLE depois do SPIN lia o lado direito com o atraso
errado. Os testes de antes não viam porque cada efeito começava do zero.

O teste `pilha` confere que o bloco cabe em 256 KB de pilha, e o `sem_alocacao`, que nada pede memória.

## O que falta

1. Decidir o `KV_SIMD_RAPIDO`: levaria o FM-X de uns 50% para uns 80% menos (medido no PC), mas muda o som (até -120 dBFS), então só
   depois de ouvir.
2. Ver por que o BANCO DE FILTROS ganha menos no Windows.
