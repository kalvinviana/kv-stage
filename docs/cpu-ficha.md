# Ficha de CPU: cada efeito e cada voz (item 6.8)

Medido na nuvem em 21/12/2026 (versão 0.19.1, dll comum, um núcleo: `KV_NUCLEOS=1`) com
`kv-bench ficha`. Os números são % do tempo real de um núcleo, a 48 kHz com blocos de 480 (como o PC
toca). No PC eles ficam uns 1,2 vez maiores; para medir lá, rode no PowerShell (leva uns 30 minutos,
com o navegador fechado):

```powershell
C:\KV\ferramentas\kv-bench.exe ficha
```

Para medir só uma parte, ponha antes `$env:KV_BENCH_FILTRO = "VOZ synth"` (só as linhas com esse texto).

## Como ler

- **Efeito**: o synth analógico com 8 notas e mais nada (sem efeitos, sem CALOR, sem sobreamostragem)
  é a base (uns 3,6%). Cada efeito é ligado sozinho na cadeia do synth (ou no master) e medido
  alternando com a base, 4 vezes cada, ficando a menor de cada lado. O custo é a diferença.
- **A medida na nuvem varia uns ±0,4 ponto** de uma rodada para outra (três efeitos deram custo
  negativo, o que só pode ser ruído). Então a ficha serve para separar o que é leve (perto de 0) do
  que pesa (perto de 1 ponto ou mais), não para comparar dois efeitos leves entre si.
- **Voz**: o mesmo motor com 1 e com 12 notas; o custo por voz é a diferença dividida por 11.

## Efeitos (custo de cada um ligado sozinho, uma cadeia)

| Efeito | Custo | | Efeito | Custo |
|---|---|---|---|---|
| MOD1 Tremolo, AutoPan, Pump, Suitcase | 0,05 a 0,15 | | AMP (os 6 tipos) | 0,3 a 0,8 |
| MOD1 Wah / AutoWah | 0,2 / 0,4 | | COMPRESSOR | 0,1 |
| MOD1 RingMod | 0,8 | | DELAY (normal ou ping-pong) | 0,1 a 0,2 |
| MOD2 Chorus, Flanger, Phaser, Spin | 0,15 a 0,45 | | REVERB (os 6 tipos) | 0,6 a 0,85 |
| MOD2 Vibe, Detune | ruído (perto de 0) | | RIG (pré, amp e microfone) | 0,9 |
| MOD2 Ensemble | 1,1 | | RIG com IR de gabinete de fábrica | ruído (perto de 0) |
| CALOR (os 3 tipos) | 0,2 a 0,6 | | VOCODER 20 bandas | 1,1 |
| CALOR do master | 0,6 | | FITA do master | 0,5 |
| REVERB Hall do master | 0,4 | | | |
| SOBREAMOSTRAGEM ECONÔMICA (8 notas) | 0,8 | | SOBREAMOSTRAGEM MÁXIMA (8 notas) | 2,1 |

Primeira rodada do mesmo dia, sem alternar com a base: os mesmos efeitos ficaram entre -0,8 e +1,1,
por isso a ficha passou a medir em pares.

Resumo: nenhum efeito sozinho passa de uns 1,1 ponto de um núcleo. Os que mais pesam são o MOD2
Ensemble, o VOCODER, o RIG, os REVERB e os AMP (uns 0,5 a 1 ponto cada); MOD1, DELAY e COMPRESSOR
são quase de graça. O CALOR e a FITA já
tinham sido medidos no 6.7 (fechado: deixar os dois mais leves ganharia no máximo meio ponto); esta
medida, mais ruidosa, dá a mesma ordem.

## Vozes (custo de cada nota a mais, sem efeitos)

| Instrumento | Por voz | | Instrumento | Por voz |
|---|---|---|---|---|
| synth ANALOG | 0,34 | | synth iPD | 0,31 |
| synth ANALOG, unison máximo | 0,35 | | synth ENSEMBLE | 0,49 |
| synth ANALOG, SOBREAMOSTRAGEM MÁXIMA | 0,46 | | piano Rhodes Mk1 (modelado) | 0,06 |
| synth WAVETABLE | 0,34 | | piano Rhodes Suitcase | 0,04 |
| synth FM 2 op | 0,33 | | piano Wurlitzer | 0,03 |
| synth FM-X | 0,34 | | piano Clavinet | 0,03 |
| synth PHASE DIST | 0,31 | | piano CP-70 | 0,08 |
| synth ADITIVO | 0,62 | | piano CP-80 | 0,12 |
| synth GRANULAR | 0,38 | | órgão B3 (com Leslie) | 0,05 |
| synth FÍSICO | 0,34 | | órgão Vox | 0,07 |
| synth FM 4 op | 0,58 | | órgão Farfisa | 0,06 |
| synth RING/AM | 0,35 | | órgão Pipe 1 | 0,22 |
| synth DCO | 0,33 | | órgão Pipe 2 | 0,07 |
| synth PPG | 0,35 | | | |
| synth VETOR | 0,48 | | | |
| synth LA | 0,26 | | synth FORMANTES * | 0,38 |
| synth BANCO DE FILTROS * | 0,38 | | synth ACOPLADOS * | 0,31 |
| synth RUÍDO * | 0,28 | | synth RESSÍNTESE * | 0,39 |

\* medidos depois, na 0.29.0 (manutenção de 21/12/2026), em outra máquina da nuvem, onde o ANALOG também deu 0,34.

**Esta tabela é de antes do SIMD** (0.30.0): vale para o piano, o órgão e uma nota de synth calculada sozinha. Para
várias notas juntas, veja a tabela abaixo.

### Synth com o SIMD (0.31.0)

Medido na nuvem em 22/12/2026 (manutenção, rodada 2), com `KV_BENCH_FILTRO="VOZ"`, na dll comum e um núcleo: %
de um núcleo, sem efeitos. "Uma por vez" é a mesma versão com `KV_SIMD=0`. A medida varia de uma rodada para outra,
então vale a proporção. O custo por voz deixou de ser fixo, porque as notas são calculadas em grupos.

| Motor | 1 nota | 12 notas, uma por vez | 12 notas, SIMD |
|---|---|---|---|
| ANALOG | 1,78 | 5,44 | 2,02 (-63%) |
| WAVETABLE | 1,46 | 5,78 | 2,61 (-55%) |
| FM 2 op | 1,45 | 4,86 | 2,39 (-51%) |
| FM-X | 2,49 | 5,79 | 3,57 (-38%) |
| PHASE DIST | 1,52 | 6,34 | 2,14 (-66%) |
| ADITIVO | 1,95 | 8,42 | 3,37 (-60%) |
| GRANULAR | 1,47 | 5,61 | 2,93 (-48%) |
| FÍSICO | 1,41 | 6,08 | 2,45 (-60%) |
| FM 4 op | 2,10 | 8,76 | 4,27 (-51%) |
| RING/AM | 1,80 | 6,02 | 3,13 (-48%) |
| DCO | 1,92 | 6,20 | 2,72 (-56%) |
| PPG | 1,98 | 7,48 | 3,10 (-59%) |
| VETOR | 1,66 | 9,70 | 4,98 (-49%) |
| LA | 1,71 | 6,87 | 2,80 (-59%) |
| iPD | 1,90 | 6,21 | 3,57 (-43%) |
| ENSEMBLE | 2,13 | 7,66 | 4,27 (-44%) |
| FORMANTES | 1,60 | 5,98 | 2,28 (-62%) |
| BANCO DE FILTROS | 1,82 | 7,65 | 3,90 (-49%) |
| ACOPLADOS | 1,51 | 4,99 | 2,80 (-44%) |
| RUÍDO | 1,79 | 5,73 | 2,40 (-58%) |
| RESSÍNTESE | 2,59 | 7,66 | 5,63 (-27%) |
| ANALOG, unison máximo | 1,87 | 5,35 | 2,15 (-60%) |
| ANALOG, máxima | 2,69 | 8,77 | 4,48 (-49%) |

### VCO SUB e VPM (0.61.1)

Medido na nuvem em 28/12/2026 (manutenção, rodada 8), na dll comum, um núcleo, sem efeitos: % de um núcleo com 12
notas, o valor do meio de 3 rodadas. Os outros três são de motores antigos, na mesma rodada, para comparar.

| Motor | 12 notas, REALISMO desligado | 12 notas, REALISMO Cheio |
|---|---|---|
| VCO SUB | 1,74 | 2,76 |
| VPM | 2,91 | 5,14 |
| ANALOG | 1,92 | 2,37 |
| DCO | 1,64 | 2,35 |
| FM 2 op | 2,00 | 3,17 |

Os dois são calculados uma voz de cada vez dentro do grupo. O REALISMO Cheio leva o VCO SUB a
1,6x e o VPM a 1,8x.

### Pianos calculados (0.58.0)

Medido na nuvem em 28/12/2026 (manutenção, rodada 7), na dll comum, um núcleo, sem efeitos e com o REALISMO desligado: o
valor do meio de 5 rodadas. O custo por voz varia uns 20% de uma rodada para outra. Entram os modelos novos da 0.41.0 à
0.55.0; o CP-80 está ali para comparar. Para repetir: `KV_NUCLEOS=1 KV_BENCH_FILTRO="VOZ piano" kv-bench ficha`.

| Instrumento | Por voz | 12 notas |
|---|---|---|
| CP-80 | 0,12 | 1,96 |
| Pianet T | 0,10 | 1,91 |
| Piano de cauda | 0,17 | 3,46 |
| Piano de cauda velho, tampa a meio, microfone na plateia | 0,15 | 3,25 |
| Piano de armário | 0,14 | 3,26 |
| RMI Electra-Piano | 0,06 | 1,37 |
| Yamaha CP-30 | 0,07 | 1,39 |
| Roland EP-30 | 0,08 | 1,83 |

O cauda e o armário são os pianos que mais pesam, e mesmo assim ficam abaixo de uma nota de synth.

### Com o REALISMO (0.32.3)

Medido na nuvem em 22/12/2026 (manutenção, rodada 3), na dll comum e um núcleo, sem efeitos, com o SIMD: % de um
núcleo. O programa nasce com o REALISMO Cheio. Para repetir: `KV_NUCLEOS=1 KV_REALISMO=1 KV_BENCH_FILTRO="VOZ" kv-bench ficha`.

| Instrumento | 12 notas, desligado | 12 notas, Cheio |
|---|---|---|
| synth ANALOG | 1,61 | 1,86 (1,2x) |
| synth WAVETABLE (0.61.2) | 1,91 | 2,94 (1,5x) |
| synth FM 2 op | 1,98 | 3,19 (1,6x) |
| synth FM-X | 2,88 | 4,40 (1,5x) |
| synth PHASE DIST | 1,78 | 3,03 (1,7x) |
| synth ADITIVO | 2,82 | 6,20 (2,2x) |
| synth GRANULAR | 2,21 | 4,73 (2,1x) |
| synth FÍSICO | 1,92 | 5,12 (2,7x) |
| synth FM 4 op | 2,85 | 5,85 (2,1x) |
| synth RING/AM | 1,99 | 3,30 (1,7x) |
| synth DCO | 1,62 | 2,09 (1,3x) |
| synth PPG (0.61.2) | 1,96 | 3,12 (1,6x) |
| synth VETOR (0.61.2) | 2,10 | 3,51 (1,7x) |
| synth LA | 1,84 | 4,11 (2,2x) |
| synth iPD | 2,24 | 4,07 (1,8x) |
| synth ENSEMBLE | 2,63 | 5,26 (2,0x) |
| synth FORMANTES | 1,89 | 3,20 (1,7x) |
| synth BANCO DE FILTROS | 3,05 | 7,19 (2,4x) |
| synth ACOPLADOS | 1,79 | 2,85 (1,6x) |
| synth RUÍDO | 1,57 | 2,01 (1,3x) |
| synth RESSÍNTESE | 3,10 | 6,53 (2,1x) |
| synth ANALOG, unison máximo | 1,65 | 2,09 (1,3x) |
| synth ANALOG, máxima | 2,62 | 2,90 (1,1x) |
| piano Rhodes Mk1 (modelado) | 0,46 | 1,87 (4,1x) |
| piano Rhodes Suitcase (modelado) | 0,48 | 1,95 (4,1x) |
| piano Wurlitzer (modelado) | 0,55 | 2,17 (3,9x) |
| piano Clavinet (modelado) | 0,55 | 0,88 (1,6x) |
| piano CP-70 (modelado) | 1,83 | 2,24 (1,2x) |
| piano CP-80 (modelado) | 1,95 | 2,28 (1,2x) |
| órgão B3 (com Leslie) | 2,74 | 2,94 (1,1x) |
| órgão Vox (com Leslie) | 4,03 | 3,72 (0,9x) |
| órgão Farfisa (com Leslie) | 2,24 | 3,16 (1,4x) |
| órgão Pipe 1 (com Leslie) | 4,64 | 4,75 (1,0x) |
| órgão Pipe 2 (com Leslie) | 3,49 | 5,09 (1,5x) |

O VETOR e o PPG eram os que mais pesavam com ele. A 0.61.2 (tarefa 125) corrigiu a causa: a leitura das tabelas estava numa
closure do Rust, que o compilador deixava fora da rotina AVX2 na dll comum, e cada conta virava uma chamada de função. Não era
espera pela memória: mudar a distância entre as tabelas não fez diferença. Antes e agora, medidos juntos em 29/12/2026 (nuvem, 12
notas, um núcleo, o menor de 6 medidas):

| Synth | dll comum, desligado | dll comum, Cheio | dll AVX2, desligado | dll AVX2, Cheio |
|---|---|---|---|---|
| WAVETABLE | 3,11 → 1,91 | 6,76 → 2,94 (-57%) | 1,86 → 1,88 | 2,87 → 2,91 |
| PPG | 3,13 → 1,96 | 6,86 → 3,12 (-55%) | 1,87 → 1,87 | 2,96 → 3,06 |
| VETOR | 3,49 → 2,10 | 7,98 → 3,51 (-56%) | 2,58 → 2,04 | 5,10 → 3,41 (-33%) |

O PC do Kalvin usa a dll AVX2: ali o ganho é do VETOR. As outras linhas da tabela de cima ainda são as de 22/12.

Resumo (sem o SIMD): uma nota do synth custa de 0,3 a 0,6 ponto, umas 5 a 10 vezes uma nota de piano modelado
ou de órgão. Por isso o pior caso do PC é o synth com as 4 camadas (A a D), cada uma com até 12 notas
e unison: as notas do synth são quase todo o trabalho (o estudo da 0.18.6 já tinha medido uns 70%).
O "unison máximo" deu quase o mesmo custo por voz que sem unison; o motivo ainda não foi estudado.

## Para repetir

```
cd tools/kv-nord
cargo build --release --bin kv-bench
KV_NUCLEOS=1 ./target/release/kv-bench ficha
```

`KV_BENCH_SEG=n` muda os segundos de cada medida (padrão: 4 nos efeitos, 5 nas vozes).
