# Testes de áudio do motor

O que roda sozinho (no CI a cada PR e com `cargo test --release` aqui), sem o HISE e sem amostras.

| Teste | O que confere | Comando |
|---|---|---|
| unitários (`--lib`) | cada bloco: filtros, osciladores, efeitos, leitores Nord, matemática rápida | `cargo test --release --lib` |
| `sem_alocacao` | a thread de áudio não aloca nem libera memória em nenhum cenário | `cargo test --release --test sem_alocacao` |
| `simd_trocas` | o SIMD toca igual, bit a bit, nas 42 primeiras histórias do `kv-golden trocas`, e o FÍSICO não estoura com notas agudas | `cargo test --release --test simd_trocas` |
| `pilha` | o bloco de áudio, com tudo ligado e 12 notas, cabe em 256 KB de pilha | `cargo test --release --test pilha` |
| `matriz_audio` | matriz de filtros, envelopes, LFO e efeitos (abaixo) | `cargo test --release --test matriz_audio` |
| kv-golden | o som não mudou sem querer (cenários comparados bit a bit com o main) | `kv-golden render a`, `kv-golden compare a b` |
| kv-golden troca_* | cenários em que efeito, motor, filtro, onda, UNISON, REALISMO ou SOBREAMOSTRAGEM mudam com notas soando (entram em todos os comandos) | `kv-golden simd troca_` |
| kv-golden trocas | histórias sorteadas (parâmetros, notas, pedal, bend, taxa e tamanho de bloco): mesmo som com o SIMD desligado, em 4 e em 8, sem NaN e sem passar de 0 dBFS. Quando uma falha, corta a história até sobrar a causa | `kv-golden trocas 200` (`kv-golden trocas 1 57` repete a 57) |
| kv-golden simd | as vozes do synth e as contas dos efeitos calculadas juntas ([simd-vozes.md](simd-vozes.md)) dão o mesmo som, bit a bit, nos 3 modos da SOBREAMOSTRAGEM | `kv-golden simd` |
| kv-aliasing | serrilhado de cada estágio e de cada motor | `kv-aliasing <nota>` |
| kv-bench | CPU por cenário e por motor | `kv-bench` |

## Matriz (`tests/matriz_audio.rs`)

Em todos os casos: nada de NaN/infinito e pico abaixo de 8 (nada explode).

| Bloco | Casos | O que mais confere |
|---|---|---|
| Filtro | 14 tipos x qualidade LEVE/ALTA x ressonância 0 / 0,6 / 1 x corte 60 Hz / 1 kHz / 12 kHz, acorde de 3 oitavas | corte 400 Hz tem centro do espectro bem abaixo do de 6 kHz em todos os tipos |
| Envelope de volume | ataque 0,5 s; decaimento 0,15 s até sustentação 0,1; soltura 0,05 s e 2 s | ataque lento começa 12 dB abaixo; sustentação cai 10 dB; soltura curta para (-60 dB), longa continua |
| Envelope do filtro | quantidade 0 e 1 com corte 300 Hz | abre o filtro (centro do espectro 1,5x) |
| LFO | 5 formas x 3 destinos (corte, afinação, OSC CTRL), 20 Hz, quantidade 1 | não fica mudo; no corte muda o som |
| MOD 1 / MOD 2 | 7 tipos cada, quantidade e velocidade no máximo | toca e para depois de soltar |
| AMP | 6 tipos com drive, graves e agudos no máximo | toca, não explode, para |
| COMP | quantidade máxima, rápido | idem |
| REVERB | 6 tipos x 4 cores, mix 1 | cauda caindo 3 s depois de soltar |
| DELAY | realimentação 1, mix 1, 10 ms / 375 ms / 2 s, normal e pingue-pongue, 6 s | não explode |
| Master | todos os efeitos do master ligados no máximo, acorde de 6 notas | não explode |
| EFEITOS desligado | reverb e MOD 2 ligados com EffectsOn 0 | igual ao som sem efeito (-60 dB) |

Leva ~10 s. Para acrescentar um caso, é uma linha no teste do bloco.
