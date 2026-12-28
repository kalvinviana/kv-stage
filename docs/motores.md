# Os 23 motores do synth: o que cada um é e o que não tenta ser

Plano mestre, seção 9 ("documentar o que cada motor não tenta ser"). Escrito a partir do código
(`tools/kv-nord/src/synth.rs` e `synth_engines.rs`) em 21/12/2026, versão 0.19.1; os motores 16 a 20 entraram
na manutenção de 21/12/2026, versão 0.29.0, e o motor 21 (VCO SUB) na 0.59.0 e o motor 22 (VPM) na 0.60.0. Nada aqui muda o som:
é para saber o que esperar de cada motor e o que seria trabalho novo (Fase 1 do plano, "DAQUI + OUVIR").

O custo por voz é a CPU a mais que cada nota gasta, medida na nuvem com `kv-bench ficha` (um núcleo,
48 kHz, bloco 480, sem efeitos, sobreamostragem desligada; % do tempo real de um núcleo). No PC os
números ficam uns 1,2 vez maiores. A tabela completa, com os efeitos, está em [`cpu-ficha.md`](cpu-ficha.md).

## O que vale para todos

- **Só o ANALOG tem unison.** Os outros 22 tocam uma cópia por nota (as amostras Nord também têm unison).
- **Os motores saem em mono** por voz; o estéreo vem dos efeitos (chorus, ensemble, delay, reverb,
  Leslie). Inclusive GRANULAR, ENSEMBLE e VETOR, que nos aparelhos originais muitas vezes são estéreo.
- **Não são cópias dos aparelhos.** Os nomes (DCO, PPG, LA, iPD...) dizem a família de som; nenhum
  motor reproduz os circuitos, as tabelas de fábrica ou os presets do original.
- Depois do motor, todos passam pelo mesmo filtro, envelopes, LFO, MORPH e efeitos do synth.
- Com a SOBREAMOSTRAGEM ligada, os motores que serrilham no agudo (FM 2 op, FM 4 op, PHASE DIST,
  RING/AM, iPD, DCO, LA, ENSEMBLE, ACOPLADOS, VCO SUB, VPM) rodam a 2x na ECONÔMICA e a 4x na MÁXIMA.

## Motor por motor

| # | Motor | O que é | O que não tenta ser | Custo por voz |
|---|---|---|---|---|
| 0 | ANALOG | serra, super serra, pulso, triângulo e seno com polyBLEP; unison até 4 com DETUNE | um modelo de circuito de um synth específico (Minimoog, Prophet...). Desde a 0.26.0 as bordas usam o polyBLEP de 4 pontos; o salto do SYNC ainda não tem correção própria (serrilha mais que a serra) | 0,34% |
| 1 | WAVETABLE | 64 tabelas geradas pelo KV (8 famílias x 8), 8 quadros cada, sem serrilhado; OSC CTRL percorre os quadros; tabelas do usuário em `Biblioteca\Wavetables` | um editor de wavetables nem um Serum: 8 quadros por tabela, passagem linear entre eles (a cúbica é item da Fase 1) | 0,34% |
| 2 | FM 2 op | portadora + moduladora em seno; a forma escolhe a razão (1, 2, 3, 0,5 ou 3,5); OSC CTRL = índice | FM com envelopes por operador ou realimentação (é um "FM de um botão") | 0,33% |
| 3 | FM-X | 8 operadores: os 32 algoritmos do DX7 e 56 do KV (88, a mesma quantidade do FM-X da Yamaha MONTAGE M, mas desenhados aqui); abre os patches de DX7 (`FmPatch`); `FmAlgorithm` troca o algoritmo. FORMA ESPECTRAL por camada (`FmxForm`, `FmxSkirt`, `FmxResonance`, `FmxFormOps`): ALL 1/2, ODD 1/2 e RES 1/2, a técnica do FM-X da MONTAGE M com ondas calculadas pelo KV, sem serrilhado, em todos os operadores, só nos moduladores ou só nas portadoras | o chip do DX7: a opção GRÃO imita o conversor de 12 bits e as tabelas de seno, mas o cálculo é o do KV | 0,34% |
| 4 | PHASE DIST | Casio CZ: serra, quadrada, pulso, senoide dupla e ressonante; OSC CTRL = DCW | o CZ com os envelopes de 8 segmentos do DCW e do DCA; o DCW aqui é o OSC CTRL, que o envelope move pelo `EnvOscCtrl`. Desde a 0.24.0 a subida não fica mais curta que 4 amostras e a ressonância para abaixo de 0,4 da taxa (o CZ original serrilha nas notas agudas; o KV não) | 0,31% |
| 5 | ADITIVO | 32 parciais (todos, ímpares, órgão, sino, coral); OSC CTRL = brilho | síntese aditiva com envelope por parcial (K5, Kawai) nem ressíntese de amostras | 0,62% |
| 6 | GRANULAR | nuvem de grãos de fontes internas (vozes, vidro, cordas, ar) ou de `kvnord\granular.wav`; OSC CTRL = espalhamento | um granular de estúdio: uns 30 grãos por segundo, de 50 a 150 ms, sem controle de densidade nem de tamanho | 0,38% |
| 7 | FÍSICO | corda dedilhada, corda friccionada, flauta, metal (lábios) e marimba; OSC CTRL = brilho ou posição | um modelo físico completo de cada instrumento: as cordas são Karplus-Strong e cada instrumento tem um botão só (OSC CTRL) | 0,34% |
| 8 | FM 4 op | TX81Z/DX21: 8 algoritmos e 8 formas de onda (o número da tabela escolhe os dois); OSC CTRL = quanto os moduladores modulam | o TX81Z inteiro: desde a 0.23.0 cada operador tem nível, razão e envelope próprio (ataque, decaimento, nível de parada) e o OP4 tem realimentação fixa, mas não há o envelope de 5 estágios nem a escala de teclado por operador do original | 0,58% |
| 9 | RING/AM | anel, AM, serra e quadradas em anel, sino; OSC CTRL = razão do modulador (1 a 8) | um modulador em anel de entrada externa | 0,35% |
| 10 | DCO | Juno, JX-8P, Poly-61, DW-8000, Polysix: serra + pulso + sub do mesmo contador, afinação estável; OSC CTRL = largura do pulso | um Juno com o chorus dele (o chorus é o MOD2 Chorus da seção). Desde a 0.25.0 as bordas usam o polyBLEP de 4 pontos (serrilha uns 10 dB menos) | 0,33% |
| 11 | PPG | PPG Wave / Microwave: wavetable em degraus, conversor de 8 bits, o envelope anda pela tabela | as tabelas de fábrica do PPG nem o filtro analógico dele | 0,35% |
| 12 | VETOR | Prophet VS / Wavestation: 4 ondas misturadas num X/Y, que vem do OSC CTRL, do envelope ou de um movimento próprio | o joystick com envelope de vetor de vários pontos nem as sequências de ondas do Wavestation | 0,48% |
| 13 | LA | D-50 / MT-32: uns 100 ms de ataque (sopro, martelo, dedilhado, metal, sino) e depois a parte sintetizada; OSC CTRL = nível do ataque | as amostras de ataque do D-50 (o ataque aqui é sintetizado) | 0,26% |
| 14 | iPD | Casio VZ: pares de módulos senoidais em fase, anel, fase + anel, externo e mistura | o VZ com 8 módulos e envelopes de 8 pontos por módulo | 0,31% |
| 15 | ENSEMBLE | máquinas de cordas e metais de divisão de oitava (Solina, ARP Omni, Polymoog, Crumar, Elka), com o ensemble de 3 cópias moduladas já dentro; OSC CTRL = ensemble | um ensemble de BBD de verdade (linhas de atraso com ruído de chip): desde a 0.25.0 tem o filtro dos BBD (dois polos em 9 kHz), que deixa o som escuro como nas máquinas de cordas, e as bordas com o polyBLEP de 4 pontos | 0,49% |
| 16 | FORMANTES | uma excitação (serra, pulso glotal, sopro, sussurro ou coro) passa por 3 formantes de vogal; OSC CTRL vai de A a E, I, O e U; a tabela escolhe o tamanho da voz, de baixo a criança | um cantor nem um sintetizador de fala: são 3 formantes fixos por vogal, sem consoantes | 0,38% |
| 17 | BANCO DE FILTROS | 12 ressonadores (harmônico, metal, vidro, sino ou aleatório) tocados por serra e ruído; OSC CTRL = duração e brilho; a tabela muda o aleatório | um modelo físico de sino ou de metal: as afinações são fixas e a excitação é sempre a mesma | 0,38% |
| 18 | ACOPLADOS | 3 osciladores em que cada um modula a fase do seguinte, em anel; a tabela escolhe as razões, a forma escolhe a onda e OSC CTRL = acoplamento | um synth caótico: o acoplamento para em cerca de 1,2 rad, antes de virar ruído | 0,31% |
| 19 | RUÍDO | branco, rosa, marrom, azul e afinado na nota; OSC CTRL = volume no branco e ressonância no afinado | um segundo oscilador: para misturar ruído com outro motor existe o ruído do mixer | 0,28% |
| 20 | RESSÍNTESE | 32 parciais medidos em gravações reais (GRAND, CP-80, WURLI, PIANET), com 32, 16 ou 8 parciais, harmônico ou congelado ([detalhes](ressintese.md)) | a gravação: não tem o ruído do martelo nem camadas de velocidade | 0,39% |
| 21 | VCO SUB | um oscilador no estilo do SH-101 da Roland: serra e pulso na mesma fase, cada um com o seu volume (SERRA e PULSO), e o sub tirado do mesmo oscilador por divisão (1 oitava abaixo, 2 oitavas, 2 oitavas em pulso de 25% ou dois juntos; a forma escolhe); OSC CTRL = largura do pulso (de 50% a 5%), que o envelope (`EnvOscCtrl`) e o LFO movem como no PWM do original. O LFO pode disparar o envelope a cada volta (`EnvLfoTrigOn`, o LFO TRIG do SH-101) | o circuito do SH-101: as bordas são polyBLEP de 4 pontos, sem a curva do capacitor nem o deslize de afinação do aparelho (o REALISMO dá um pouco de deriva); o filtro é o IR3109 que o KV já tinha (FILTRO 6); sem sequenciador nem os sons de fábrica do original | 0,08% (ver abaixo) |
| 22 | VPM | fase variável com modelador, no estilo do MOD-7 do Kronos (e do Prophecy e do Z1): um modulador (seno, triângulo, serra ou quadrada, com 8 razões: 1, 2, 3, 0,5, 4, 1,5, 3,5 e 7) mexe na fase da portadora, e o resultado passa por um modelador de onda; a forma escolhe o modelador (seno, Chebyshev, dobra, corte ou anel), a tabela escolhe a razão e a onda do modulador (32 combinações), OSC CTRL = quanto o modulador mexe e quanto o modelador força, e o envelope abre os dois juntos | o MOD-7 inteiro: não tem os 6 operadores, a matriz de conexões, os envelopes por operador nem as amostras como modulador; é um operador VPM com o modelador logo depois | uns 0,37% (escalonado pelo FM 2 op, ver abaixo) |

Os motores 16 a 20 foram medidos em outra máquina da nuvem, que deu 0,34% para o ANALOG, o mesmo da tabela.
O VCO SUB (25/12/2026) foi medido com as vozes juntas (SIMD) já ligadas, que deixam os outros motores bem mais
baratos que na tabela: 0,083% por voz, contra 0,047% do DCO e 0,043% do ANALOG na mesma rodada. Ele não entra
nas vozes juntas (toca uma voz de cada vez, como o ANALOG com unison, o GRANULAR, o FÍSICO e a RESSÍNTESE).
O VPM (25/12/2026) foi medido numa terceira máquina, mais rápida: 0,122% por voz contra 0,108% do FM 2 op na
mesma rodada; na escala desta tabela, uns 0,37%. Ele não entra na simulação das vozes juntas (SIMD): toca uma
voz de cada vez, como o ANALOG com unison, o GRANULAR, o FÍSICO e a RESSÍNTESE.
As diferenças de custo abaixo de uns 0,05 ponto são ruído da medida na nuvem. Os mais pesados por
nota são o ADITIVO e o FM 4 op (uns 0,6%), depois ENSEMBLE e VETOR (uns 0,5%); com a SOBREAMOSTRAGEM
MÁXIMA, o ANALOG passa de 0,34% para uns 0,46% por voz.

## Serrilhado na nota aguda, com e sem DRIVE

`kv-aliasing` (parte B), nota 93 (1760 Hz) a 48 kHz, comparando com a mesma nota a 192 kHz: quanto
do som é serrilhado, em dB abaixo do sinal (mais negativo = melhor; -80 dB ou menos não se ouve).
"DRIVE 1" = o filtro aberto com o DRIVE no máximo, o pior caso de cada motor. Medido de novo em 28/12/2026 (0.61.1).

| Motor | Sem DRIVE (desligada / econômica) | DRIVE 1 (desligada / econômica) |
|---|---|---|
| ANALOG | -37 / -48 | -20 / -36 |
| WAVETABLE | -61 / -96 | -24 / -35 |
| FM 2 op | -87 / -127 | -30 / -50 |
| PHASE DIST | -75 / -94 | -38 / -67 |
| ADITIVO | -43 / -80 | -11 / -12 |
| FM 4 op | -16 / -31 | -8 / -15 |
| RING/AM | -43 / -123 | -20 / -33 |
| DCO | -64 / -72 | -33 / -50 |
| PPG | -54 / -56 | -23 / -36 |
| LA | -37 / -47 | -26 / -37 |
| iPD | -81 / -127 | -25 / -45 |
| ENSEMBLE | -80 / -104 | -51 / -73 |

- O DRIVE no máximo é o que mais serrilha em quase todos os motores, e a SOBREAMOSTRAGEM ECONÔMICA
  ajuda pouco nele (o DRIVE roda a 2x na econômica). Os piores com DRIVE são o FM 4 op e o ADITIVO.
- A medida não serve para GRANULAR e VETOR (têm sorteio, então a nota a 48 kHz e a 192 kHz não são
  o mesmo som) e dá o mesmo número com e sem DRIVE no FM-X (-118 dB) e no FÍSICO (silêncio na
  medida); esses dois ficam para estudar antes de qualquer mudança neles.
- Os motores 16 a 20 não estão nesta tabela: o serrilhado deles, sem DRIVE, está em [`algoritmos.md`](algoritmos.md).
- O VCO SUB (motor 21) também não: no `kv-aliasing`, na nota 93 e sem DRIVE (desligada / econômica), a serra
  com o pulso dá -37 / -43 dB (o mesmo do DCO), o pulso mais estreito -28 / -34 dB e a parte B, com o sub,
  -55 / -68 dB. Por isso ele roda a 2x na econômica e a 4x na máxima.
- O VPM (motor 22) também não: a parte B dá -72 / -114 dB com a forma seno, e a parte A mede quatro casos dele na nota 93, sem DRIVE
  (desligada / econômica): modelador seno -42 / -56, Chebyshev -27 / -48, dobra -33 / -51 e corte com o
  modulador em serra -38 / -55. Por isso ele roda a 2x na econômica e a 4x na máxima, como o FM 2 op.
- Mexer nisso muda o som (Fase 1, "DAQUI + OUVIR").

## Para mudar um motor

Cada mudança de som é uma PR só, com o `kv-golden` acusando a diferença de propósito, o `kv-aliasing`
e o `kv-bench` medidos antes e depois, e o Kalvin ouvindo no PC antes de juntar. Desde a 0.19.1 o
`kv-golden` tem um cenário por algoritmo do FM-X (40, e os 88 desde a 0.61.0, com as formas
espectrais) e do FM 4 op (8), mais os 7 conjuntos de formas do FM 4 op, para uma mudança no FM não
alterar outro algoritmo sem querer.
