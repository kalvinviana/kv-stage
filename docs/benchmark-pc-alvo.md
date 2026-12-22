# Medir a CPU no PC de palco

Os números da nuvem servem para comparar uma versão com a outra; o que vale é o PC de palco.

## Metas

| Situação | Meta |
|---|---|
| Tudo ligado, SOBREAMOSTRAGEM DESLIGADA | média abaixo de 30% do tempo real e **nenhum bloco acima de 100%** |
| ECONÔMICA | nenhum bloco acima de 100% tocando normal |
| MÁXIMA com todas as camadas | poucos blocos acima de 100% (cada um é um estalo); se houver, usar ECONÔMICA no show |

O que estala é o bloco que passa de 100% da duração dele, mesmo com a média baixa. Por isso o `diag.txt` e o `kv-bench` mostram o tempo por bloco.

## Como medir

1. No PC: `build\Testar-KV.ps1` (com `-Limpar` para fechar o que atrapalha). Ele confere que o som é o mesmo do oficial (bit a bit), roda cada cenário do `kv-bench` com a dll instalada (AVX2 ou comum) e junta o `diag.txt` num relatório. Anota também a temperatura, a velocidade do processador e, com o HWiNFO64 aberto, a ventoinha: só compare duas rodadas com velocidades parecidas.
2. Tocando: o `diag.txt` (pasta `kvnord`) registra taxa, bloco, tempo médio e pior bloco, e os blocos acima de 100%.
3. Na nuvem, para comparar versões sem o ruído da máquina: `valgrind --tool=callgrind --toggle-collect=*KvEngine*render_add*` com `KV_BENCH_SEG=4` conta as instruções só do áudio.

## Cenários do kv-bench

- `TUDO ...`: as 3 seções, AMP nas 3 e todos os efeitos (o pior caso de palco), com e sem camadas e vocoder.
- `MOTOR n ...`: cada motor do synth com 12 vozes (`docs/algoritmos.md`).
- `OS: ...`: a mesma coisa com ECONÔMICA e MÁXIMA.
- `TAXA:` e `BLOCO:`: 44,1/96 kHz e blocos de 32 a 512.

Cada linha traz a média e o tempo por bloco (mediana, 99% dos blocos e o pior).
