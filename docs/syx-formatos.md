# Sons do synth em .syx (desde a 0.55.0)

Nas páginas do synth (EDITAR), **IMPORTAR SONS** abre também arquivos `.syx`, e **EXPORTAR SOM** grava um `.syx` ao lado do `.kvsyn` quando o instrumento da camada é o JUNO-106 ou o DX7. A leitura e a gravação são do motor (`tools/kv-nord/src/syx.rs`); o painel pede pelo mesmo caminho da leitura da pasta NORD (`kvnord\piano.txt`, pedidos `SCAN|SYX|…`, `SCAN|JUNO|…`, `SCAN|DX7|…`) e espera a resposta em `kvnord\syx.json`. Não precisa recompilar o nó do HISE.

Nenhum som de fábrica vem junto: cada um abre os arquivos que tem (do próprio aparelho, de um banco comprado ou de um VST compatível que grave `.syx`).

| Instrumento | Ler | Gravar | Mensagens aceitas |
|---|---|---|---|
| Roland Juno-106 (e DCO-106, Juno-106 do TAL e outros que usam o mesmo `.syx`) | sim | sim | `F0 41 30 0n pp [18 bytes] F7` e `F0 41 31 …`; várias seguidas no mesmo arquivo |
| Sequential Prophet-5 Rev 4 | sim | não | programa `F0 01 31 02 grupo prog [152] F7` e edição `F0 01 31 03 [152] F7` |
| Yamaha DX7 (Dexed) | já lia no FM > CARREGAR FM | sim (voz única) | `F0 43 00 00 01 1B [155] soma F7` |

Fontes dos formatos: artigo "The Juno-106 System Exclusive" (ST-Log) para o Juno-106; "Prophet-5 MIDI Implementation 1.4" (Sequential) para o Prophet-5 Rev 4; o formato do DX7 é o mesmo que o `fm.rs` já lia.

## Juno-106 → KV
Instrumento JUNO-106 (motor DCO, filtro IR3109), sem força da nota.
- **DCO:** serra, pulso e sub viram as cinco misturas do DCO do KV (serra+sub, pulso+sub, serra+pulso, os três, só o sub); com serra e pulso juntos, o sub entra se o SUB passar de 40. O DCO do KV tem o sub numa altura fixa. RANGE 16', 8', 4' = PITCH -12, 0, +12. PWM manual = OSC CTRL; PWM pelo LFO = metade no OSC CTRL e o LFO no OSC CTRL.
- **Filtro:** CUTOFF de 20 Hz a 20 kHz (curva exponencial), RES, ENV e KYBD de 0 a 1. HPF: 0 e 1 sem corte, 2 = 240 Hz, 3 = 720 Hz.
- **Envelope:** um só ADSR. ATTACK de 1,5 ms a 3 s, DECAY e RELEASE de 1,5 ms a 12 s (o RELEASE do KV vai até 10 s). Com o VCA em GATE, o volume fica reto e o ADSR vai para o envelope próprio do filtro. Envelope negativo = envelope do filtro INVERTIDO.
- **LFO:** triângulo de 0,1 a 20 Hz. O KV tem um destino só: vai o mais forte entre o filtro, o DCO e o PWM.
- **Ficam de fora:** o coro (no KV é da seção, não do som), o DELAY do LFO, o VCA LEVEL e o reforço de grave do HPF 0.
- **Nome:** o nome do arquivo e o número do som no painel (A11 a B88). Arquivo com um som só: só o nome do arquivo.

## KV → Juno-106 (EXPORTAR SOM)
O contrário do de cima: a mistura do DCO vira serra/pulso/sub, PITCH vira RANGE, o LFO vai para o controle do destino escolhido, e com o envelope próprio do filtro ligado o ADSR do Juno vem dele (o VCA vira GATE se o volume for reto). VCA LEVEL fica no meio e o coro desligado. O som vai como A11 do canal 1.

## Prophet-5 Rev 4 → KV
Instrumento PROPHET-5 (motor ANALOG), com o envelope próprio do filtro ligado.
- **Osciladores:** A é o oscilador do KV e B o 2º oscilador (nível de B em relação a A). FREQ em semitons, com 24 (C2) = afinação normal; o PITCH do KV vai de -24 a +24. FINE do B = DETUNE do 2º oscilador (±50 cents). Com A calado e B ligado, B vira o oscilador principal.
- **Pulso e sync:** no pulso, o OSC CTRL é a largura (60 = quadrada). Na serra com SYNC ligado, o OSC CTRL é a razão do sync (A preso ao B).
- **Filtro:** FILTER REV 0 = SSM (Rev 1/2), 1 = CEM (Rev 3). CUTOFF como no Juno, KEYBOARD OFF/HALF/FULL = 0, 0,5 e 1.
- **Envelopes:** filtro e volume de 1 ms a 10 s; RELEASE desligado = soltura curta. Força da nota no filtro e no volume, VINTAGE = ANALOG.
- **LFO:** forma (triângulo, serra ou quadrada) e o destino mais importante (filtro, altura, pulso). Sem INITIAL AMOUNT e com o LFO na altura: vibrato na roda de modulação.
- **POLY MOD:** só o envelope do filtro no pulso do A (ENV → OSC CTRL).
- **Unison:** MONO com UNISON 1 a 3 conforme o número de vozes.
- **Ficam de fora:** o resto do POLY MOD (osc B como fonte, altura e filtro), B LOW FREQ e B KEYBOARD, aftertouch e o glide só nas notas ligadas.
- **Nome:** o nome do arquivo e grupo/programa (ex. "Meu banco 308"); edição sem número fica com a posição no arquivo.
- O que o FILTER REV 0 e 1 querem dizer não está escrito no manual de MIDI; seguimos a ordem do painel (Rev 1/2 primeiro).

## DX7 (EXPORTAR SOM no DX7)
A voz do FM que a camada toca (FM PATCH) vira uma voz única do DX7, que o Dexed abre. Só as vozes de 6 operadores com senoides e algoritmos 1 a 32: as do KV de 8 operadores ("KV Brass 8op", "KV Wide Pad"...) não vão, e a página avisa. BRILHO, GRÃO e ALGORITMO trocado no EDITAR não vão no arquivo.

## Testes
- `cargo test --lib syx` (13 testes): leitura de mensagens seguidas, ida e volta KV → Juno → KV, GATE e envelope negativo, faixas com valores extremos, empacotamento da Sequential, programa e edição do Prophet-5, sync, voz do DX7 que volta igual pelo `fm.rs`, os três pedidos e a resposta do simulador igual à do motor.
- `kv-golden`: 7 cenários `syx_juno_*` e `syx_p5_*` (sons de teste feitos aqui, em `syx.rs`).
- `tools/qa/testar-sons-synth.js`: IMPORTAR com `.syx` (pedido, token, resposta de outro pedido ignorada, erro, motor antigo) e EXPORTAR no JUNO-106, no DX7 e nos outros. A resposta usada (`tools/qa/dados/syx-resposta.json`) é conferida contra o motor pelo `cargo test`.
