# Threads e memória na thread de áudio

Revisão de 15/12/2026 (tarefa 72 da planilha, Fase 3 do plano mestre).

## Regra

Dentro de `KvEngine::render_add` (a thread de áudio do HISE) o motor não aloca nem libera
memória, não espera trava (`lock()`), não abre arquivo e não cria thread. Tudo isso pode
demorar o que o sistema quiser e o áudio estala.

## Como é conferido

`tools/kv-nord/tests/sem_alocacao.rs` troca o alocador por um que conta as alocações e
liberações feitas dentro de `render_add`. Roda os 159 cenários do `kv-golden` (lista em
`src/cenarios.rs`) e mais 50: os 16 motores do synth em DESLIGADA, ECO e MAX, arpejo,
camadas A–D, e em todos troca parâmetros tocando (motor, filtro, unison, reverb, AMP,
sobreamostragem, polifonia, vocoder, IR de gabinete e da Leslie). Roda no CI.

Para ver o teste falhar de propósito: pôr `let _t = std::hint::black_box(vec![0u8; 3]);` no
começo de `render_add` (209 de 209 cenários acusam).

## O que o teste achou e foi corrigido

- Pedidos e devoluções de IR (gabinete, Leslie, reverb) e devolução de pianos usavam canais
  sem limite (`mpsc::channel`): a cada ~31 mensagens o canal aloca um bloco novo, e o
  receptor libera os blocos usados. Agora são `sync_channel` com fila reservada na criação
  (64 pedidos) e `try_send` (não aloca). Se a fila estiver cheia, o pedido de IR é refeito na
  próxima escolha; uma devolução que não couber é liberada ali mesmo (não acontece na prática).

## Threads do motor

| Thread | Quantas | Quando trabalha |
|---|---|---|
| `kv-fx-ir` (IRs de reverb) | 1 por processo (antes 9 por motor, uma por cadeia de efeitos) | ao escolher um IR de reverb de arquivo |
| `kv-ir-gabinete` (IRs de gabinete e Leslie) | 1 por processo | ao escolher um IR de gabinete/Leslie |
| `kv-piano-loader` | 1 por tocador de amostras (11 por motor: piano A/B, 5 gravações de EP, 4 amostras do synth) | ao abrir um piano/amostra; separadas para abrirem em paralelo |
| wavetables e granular | 1, uma vez | ao criar o motor (~0,2–0,4 s); termina |
| diagnóstico | 1 por processo | grava o `diag.txt` (pasta do kvnord) uma vez por segundo |
| busca da pasta NORD (`lib.rs`) | 1 por pedido | ao pedir a lista; termina |

As paradas ficam esperando no canal (não gastam CPU). Pendente, se fizer diferença no PC:
juntar as 11 de piano numa fila só (abriria os pianos um de cada vez).
