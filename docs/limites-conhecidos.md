# Limites conhecidos do motor

O que se sabe que não está perfeito, medido, e o que fazer. Atualizar quando um item for resolvido.

| Onde | Limite | Medida | O que fazer |
|---|---|---|---|
| FM 4 op, algoritmo 1 (pilha de 4) | serrilha forte com OSC CTRL alto, já no A3 | -13 dB (A3), ECO -19 dB (`kv-aliasing`) | limitar o índice pela banda (muda o timbre: ouvir) ou usar MÁXIMA |
| GRANULAR no agudo | o grão é lido mais rápido que a fonte sem filtro antes | não dá para medir com o `kv-aliasing` (grãos aleatórios) | versões filtradas da fonte por oitava |
| ANALOG, LA, DCO no agudo | resto do polyBLEP | A6: -37 a -64 dB desligada | MÁXIMA (oscilador a 4x) |
| PPG | serrilhado do conversor de 8 bits | -54 dB no A6 | é de propósito (som do PPG) |
| WAVETABLE/VETOR/PPG sem sobreamostragem | mips de oitava: perde até meia oitava do topo | A5: até 13 kHz | ECO/MAX usam mips de meia oitava (até 19 kHz) |
| FÍSICO | filtros do laço afinados a 48 kHz | a 96 kHz, ~1,5 dB de diferença na cauda depois de 0,9 s | ok para uso; tocar a 48 kHz |
| FÍSICO, corda dedilhada, última oitava | a corda tem só uns 12 pontos no laço: o volume salta de uma tecla para a vizinha | até 11 dB no Si 7 (`kv-golden ensaio`) | corda calculada a 2x no agudo |
| FÍSICO, FLAUTA, abaixo do Lá 3 e acima do Fá 7 | o tubo pula para outro modo no grave e quase não sopra no topo | mais de 15 cents entre Dó 3 e Sol# 3; 14 dB mais baixa no Sol 7 | fora do alcance de uma flauta (Dó 4 ao Dó 7) |
| ENSEMBLE, VETOR (círculo e caminho), GRANULAR | o volume do começo da nota muda de uma batida para a outra | 4 a 8 dB | é do instrumento: as cópias, o caminho e os grãos começam em pontos sorteados |
| FORMANTES no agudo | a nota entra e sai das vogais | 12 dB entre Dó 7 e Dó# 7 | é do instrumento: acima das vogais sobra quase só a fundamental |
| WURLITZER sem gravação Nord, com o REALISMO desligado | modelo quase sem harmônicos | 2 a 6 kHz abaixo de -58 dB | ligar o REALISMO, ou carregar a gravação Nord |
| CPU com MÁXIMA e todas as camadas | alguns blocos passam de 100% no PC | 6 em 138 s (0.18.0) | ECONÔMICA no show |
| Programas do Electro 6, Piano 4/5, Grand 2, Wave 2 | não lidos: divisão do teclado, transposição, toque e timbre do piano, vibrato e tempo. Efeito do Piano 5 vale na seção inteira, não só na camada. Prováveis: o filtro e a queda do Electro 6. Wave 2: 3 dos 4 slots, e as ondas fora do primeiro banco saem como serra. Electro 6 de sistema 1.xx: só pelo pacote | [`docs/format/outros-nord.md`](format/outros-nord.md) | timbres conferidos com os 83 programas do PC em 29/12; falta ouvir (tarefa 22) |
| SFZ e Decent Sampler | sem filtro por região (`fil_type`, `cutoff`), sem `group` / `off_by` (uma amostra cortando a outra, para baterias) e sem as curvas de força do arquivo | o resto do que ele lê está no CHANGELOG da 0.38.0 | fazer se um arquivo que você usa precisar |
| Amostras do piano | ficam inteiras na memória, sem leitura do disco aos poucos | | usar arquivos que caibam na memória do PC |
| Polifonia | quando falta voz, uma é roubada (cai em 3 ms) | `KvSynth::steals` | subir a POLIFONIA se `steals_held` subir tocando normal |
| Formatação do código | `cargo fmt` mudaria ~790 trechos | | um PR só de formatação quando não houver outro ramo aberto |

Ver também `docs/algoritmos.md` (ficha de cada motor) e `docs/relatorio-auditoria.md` (histórico de validação).
