# Os 16 motores do synth: o que cada um é e o que não tenta ser

Plano mestre, seção 9 ("documentar o que cada motor não tenta ser"). Escrito a partir do código
(`tools/kv-nord/src/synth.rs` e `synth_engines.rs`) em 21/12/2026, versão 0.19.1. Nada aqui muda o som:
é para saber o que esperar de cada motor e o que seria trabalho novo (Fase 1 do plano, "DAQUI + OUVIR").

O custo por voz é a CPU a mais que cada nota gasta, medida na nuvem com `kv-bench ficha` (um núcleo,
48 kHz, bloco 480, sem efeitos, sobreamostragem desligada; % do tempo real de um núcleo). No PC os
números ficam uns 1,2 vez maiores. A tabela completa, com os efeitos, está em [`cpu-ficha.md`](cpu-ficha.md).

## O que vale para todos

- **Só o ANALOG tem unison.** Os outros 15 tocam uma cópia por nota.
- **Os motores saem em mono** por voz; o estéreo vem dos efeitos (chorus, ensemble, delay, reverb,
  Leslie). Inclusive GRANULAR, ENSEMBLE e VETOR, que nos aparelhos originais muitas vezes são estéreo.
- **Não são cópias dos aparelhos.** Os nomes (DCO, PPG, LA, iPD...) dizem a família de som; nenhum
  motor reproduz os circuitos, as tabelas de fábrica ou os presets do original.
- Depois do motor, todos passam pelo mesmo filtro, envelopes, LFO, MORPH e efeitos do synth.
- Com a SOBREAMOSTRAGEM ligada, os motores que serrilham no agudo (FM 2 op, FM 4 op, PHASE DIST,
  RING/AM, iPD, DCO, LA, ENSEMBLE) rodam a 4x.

## Motor por motor

| # | Motor | O que é | O que não tenta ser | Custo por voz |
|---|---|---|---|---|
| 0 | ANALOG | serra, super serra, pulso, triângulo e seno com polyBLEP; unison até 4 com DETUNE | um modelo de circuito de um synth específico (Minimoog, Prophet...) | 0,34% |
| 1 | WAVETABLE | 64 tabelas geradas pelo KV (8 famílias x 8), 8 quadros cada, sem serrilhado; OSC CTRL percorre os quadros; tabelas do usuário em `Biblioteca\Wavetables` | um editor de wavetables nem um Serum: 8 quadros por tabela, passagem linear entre eles (a cúbica é item da Fase 1) | 0,34% |
| 2 | FM 2 op | portadora + moduladora em seno; a forma escolhe a razão (1, 2, 3, 0,5 ou 3,5); OSC CTRL = índice | FM com envelopes por operador ou realimentação (é um "FM de um botão") | 0,33% |
| 3 | FM-X | 8 operadores: os 32 algoritmos do DX7 e 8 do KV; abre os patches de DX7 (`FmPatch`); `FmAlgorithm` troca o algoritmo | o chip do DX7: a opção GRÃO imita o conversor de 12 bits e as tabelas de seno, mas o cálculo é o do KV | 0,34% |
| 4 | PHASE DIST | Casio CZ: serra, quadrada, pulso, senoide dupla e ressonante; OSC CTRL = DCW | o CZ com os envelopes de 8 segmentos do DCW e do DCA; o DCW aqui é o OSC CTRL | 0,31% |
| 5 | ADITIVO | 32 parciais (todos, ímpares, órgão, sino, coral); OSC CTRL = brilho | síntese aditiva com envelope por parcial (K5, Kawai) nem ressíntese de amostras | 0,62% |
| 6 | GRANULAR | nuvem de grãos de fontes internas (vozes, vidro, cordas, ar) ou de `kvnord\granular.wav`; OSC CTRL = espalhamento | um granular de estúdio: uns 30 grãos por segundo, de 50 a 150 ms, sem controle de densidade nem de tamanho | 0,38% |
| 7 | FÍSICO | corda dedilhada, corda friccionada, flauta, metal (lábios) e marimba; OSC CTRL = brilho ou posição | um modelo físico completo de cada instrumento: as cordas são Karplus-Strong e cada instrumento tem um botão só (OSC CTRL) | 0,34% |
| 8 | FM 4 op | TX81Z/DX21: 8 algoritmos e 8 formas de onda (o número da tabela escolhe os dois); OSC CTRL = quanto os moduladores modulam | o TX81Z com nível, envelope e afinação por operador (cada operador não tem botão próprio) | 0,58% |
| 9 | RING/AM | anel, AM, serra e quadradas em anel, sino; OSC CTRL = razão do modulador (1 a 8) | um modulador em anel de entrada externa | 0,35% |
| 10 | DCO | Juno, JX-8P, Poly-61, DW-8000, Polysix: serra + pulso + sub do mesmo contador, afinação estável; OSC CTRL = largura do pulso | um Juno com o chorus dele (o chorus é o MOD2 Chorus da seção) | 0,33% |
| 11 | PPG | PPG Wave / Microwave: wavetable em degraus, conversor de 8 bits, o envelope anda pela tabela | as tabelas de fábrica do PPG nem o filtro analógico dele | 0,35% |
| 12 | VETOR | Prophet VS / Wavestation: 4 ondas misturadas num X/Y, que vem do OSC CTRL, do envelope ou de um movimento próprio | o joystick com envelope de vetor de vários pontos nem as sequências de ondas do Wavestation | 0,48% |
| 13 | LA | D-50 / MT-32: uns 100 ms de ataque (sopro, martelo, dedilhado, metal, sino) e depois a parte sintetizada; OSC CTRL = nível do ataque | as amostras de ataque do D-50 (o ataque aqui é sintetizado) | 0,26% |
| 14 | iPD | Casio VZ: pares de módulos senoidais em fase, anel, fase + anel, externo e mistura | o VZ com 8 módulos e envelopes de 8 pontos por módulo | 0,31% |
| 15 | ENSEMBLE | máquinas de cordas e metais de divisão de oitava (Solina, ARP Omni, Polymoog, Crumar, Elka), com o ensemble de 3 cópias moduladas já dentro; OSC CTRL = ensemble | um ensemble de BBD com o escurecimento e o ruído do chip (é item da Fase 1: "chorus/ensemble BBD mais escuro") | 0,49% |

As diferenças de custo abaixo de uns 0,05 ponto são ruído da medida na nuvem. Os mais pesados por
nota são o ADITIVO e o FM 4 op (uns 0,6%), depois ENSEMBLE e VETOR (uns 0,5%); com a SOBREAMOSTRAGEM
MÁXIMA, o ANALOG passa de 0,34% para uns 0,46% por voz.

## Para mudar um motor

Cada mudança de som é uma PR só, com o `kv-golden` acusando a diferença de propósito, o `kv-aliasing`
e o `kv-bench` medidos antes e depois, e o Kalvin ouvindo no PC antes de juntar. Desde a 0.19.1 o
`kv-golden` tem um cenário por algoritmo do FM-X (40) e do FM 4 op (8), mais os 7 conjuntos de formas
do FM 4 op, para uma mudança no FM não alterar outro algoritmo sem querer.
