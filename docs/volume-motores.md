# Volume dos motores (22/12/2026, 0.31.0)

Medido com `kv-volume` (`tools/kv-nord/src/bin/kv-volume.rs`): acorde de 4 notas com força 100, fader da
camada no máximo e MASTER onde ele nasce no painel (-3,2 dB). Pico em dBFS; volume em LUFS (os 400 ms mais
fortes; mais perto de 0 é mais alto); "prot" é quanto a proteção de pico abaixa o som, em dB. O VCO SUB (motor 21) entrou na 0.59.0 e o VPM (motor 22) na 0.60.0, os dois medidos do mesmo jeito em 25/12/2026.

| Motor | pico em 0 dB | volume em 0 dB | volume em +6 | prot em +6 | volume em +9 | prot em +9 | volume em +12 | prot em +12 |
|---|---|---|---|---|---|---|---|---|
| Rhodes | -11,2 | -21,7 | -15,7 | 0,0 | -12,7 | 0,0 | -9,8 | 0,1 |
| Suitcase | -7,3 | -18,8 | -12,8 | 0,0 | -10,0 | 0,2 | -7,8 | 1,0 |
| Wurlitzer | -12,7 | -21,1 | -15,1 | 0,0 | -12,1 | 0,0 | -9,1 | 0,0 |
| Clavinet | -1,4 | -11,9 | -7,5 | 1,6 | -6,3 | 3,4 | -5,6 | 5,6 |
| CP-70 | -12,6 | -19,5 | -13,5 | 0,0 | -10,5 | 0,0 | -7,5 | 0,0 |
| CP-80 | -12,6 | -19,4 | -13,4 | 0,0 | -10,4 | 0,0 | -7,4 | 0,0 |
| ANALOG | -5,7 | -12,1 | -6,2 | 0,1 | -4,6 | 1,5 | -3,9 | 3,8 |
| WAVETABLE | -4,5 | -10,8 | -5,7 | 0,9 | -4,4 | 2,6 | -3,9 | 5,0 |
| FM 2 OP | -6,1 | -11,8 | -5,8 | 0,0 | -4,2 | 1,4 | -3,8 | 4,0 |
| FM-X | -1,6 | -11,2 | -6,8 | 1,7 | -5,6 | 3,4 | -4,8 | 5,6 |
| PHASE DIST | -5,8 | -11,7 | -5,7 | 0,0 | -4,2 | 1,5 | -3,7 | 4,0 |
| ADITIVO | -7,9 | -13,6 | -7,6 | 0,0 | -5,3 | 0,7 | -4,4 | 2,8 |
| GRANULAR | -8,4 | -15,9 | -9,9 | 0,0 | -7,0 | 0,1 | -5,1 | 1,2 |
| FISICO | -6,1 | -21,6 | -15,7 | 0,0 | -13,0 | 0,4 | -10,9 | 1,2 |
| FM 4 OP | -6,1 | -11,8 | -5,8 | 0,0 | -4,2 | 1,4 | -3,8 | 4,0 |
| RING/AM | -7,9 | -17,5 | -11,5 | 0,0 | -8,6 | 0,1 | -5,9 | 0,5 |
| DCO | -4,3 | -11,4 | -6,2 | 0,8 | -5,4 | 3,0 | -4,8 | 5,4 |
| PPG | -4,5 | -10,8 | -5,7 | 0,9 | -4,4 | 2,6 | -3,9 | 5,0 |
| VETOR | -6,1 | -13,1 | -7,1 | 0,0 | -4,8 | 0,7 | -3,8 | 2,7 |
| LA | -7,7 | -14,4 | -8,4 | 0,0 | -5,7 | 0,4 | -4,6 | 2,2 |
| iPD | -5,7 | -12,4 | -6,4 | 0,0 | -4,7 | 1,3 | -4,1 | 3,6 |
| ENSEMBLE | -10,3 | -16,7 | -10,7 | 0,0 | -7,7 | 0,0 | -5,2 | 0,5 |
| FORMANTES | -10,4 | -19,1 | -13,1 | 0,0 | -10,1 | 0,0 | -7,8 | 0,8 |
| BANCO FILTROS | -12,0 | -17,2 | -11,2 | 0,0 | -8,2 | 0,0 | -5,4 | 0,3 |
| ACOPLADOS | -9,6 | -14,4 | -8,4 | 0,0 | -5,4 | 0,0 | -4,0 | 1,6 |
| RUIDO | -8,2 | -13,8 | -7,8 | 0,0 | -4,8 | 0,0 | -2,8 | 1,0 |
| RESSINTESE | -8,2 | -18,4 | -12,4 | 0,0 | -9,6 | 0,2 | -7,8 | 1,4 |
| VCO SUB | -7,3 | -14,0 | -8,0 | 0,0 | -5,6 | 0,6 | -4,6 | 2,5 |
| VPM | -5,7 | -11,4 | -5,6 | 0,2 | -4,3 | 1,9 | -3,9 | 4,5 |
| B3 | -1,6 | -7,8 | -4,8 | 3,0 | -4,4 | 5,7 | -4,2 | 8,4 |
| VOX | -0,2 | -6,6 | -4,5 | 3,9 | -4,2 | 6,7 | -4,0 | 9,5 |
| FARFISA | -1,5 | -9,4 | -5,4 | 2,0 | -4,8 | 4,4 | -4,4 | 7,0 |
| TUBOS 1 | -1,0 | -8,7 | -5,1 | 2,4 | -4,7 | 5,0 | -4,5 | 7,8 |
| TUBOS 2 | -0,2 | -7,3 | -4,4 | 3,2 | -4,0 | 5,7 | -3,7 | 8,5 |

## O que isso mostra

- **Em 0 dB (como era)** os pianos (menos o Clavinet) ficam de 9 a 15 dB abaixo dos órgãos e quase todos têm sobra de pico: faltava
  ganho na saída, e não havia mais fader para subir.
- **+6 dB (o valor em que nasce)** dobra a amplitude. Os pianos (menos o Clavinet) e quase todo o synth sobem os
  6 dB inteiros. Clavinet e FM-X perdem uns 2 dB na proteção, e os órgãos 2 a 4 dB, porque já eram altos.
- **+9 e +12 dB** ainda ajudam os pianos sozinhos, mas o synth e o órgão passam a ser segurados o tempo todo.
- O piano de amostras da Nord não está na tabela: o nível depende dos arquivos, que só existem no PC.
- O VOLUME DA SAIDA não muda a diferença entre os motores. Igualar os pianos aos órgãos mudaria o equilíbrio dos
  programas já salvos, então não foi feito.
