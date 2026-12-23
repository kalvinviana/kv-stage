# Limites conhecidos do motor

O que se sabe que não está perfeito, medido, e o que fazer. Atualizar quando um item for resolvido.

| Onde | Limite | Medida | O que fazer |
|---|---|---|---|
| FM 4 op, algoritmo 1 (pilha de 4) | serrilha forte com OSC CTRL alto, já no A3 | -13 dB (A3), ECO -19 dB (`kv-aliasing`) | limitar o índice pela banda (muda o timbre: ouvir) ou usar MÁXIMA |
| GRANULAR no agudo | o grão é lido mais rápido que a fonte sem filtro antes | não dá para medir com o `kv-aliasing` (grãos aleatórios) | versões filtradas da fonte por oitava |
| ANALOG, LA, DCO no agudo | resto do polyBLEP | A6: -28 a -52 dB desligada | MÁXIMA (oscilador a 4x) |
| PPG | serrilhado do conversor de 8 bits | -54 dB no A6 | é de propósito (som do PPG) |
| WAVETABLE/VETOR/PPG sem sobreamostragem | mips de oitava: perde até meia oitava do topo | A5: até 13 kHz | ECO/MAX usam mips de meia oitava (até 19 kHz) |
| FÍSICO | filtros do laço afinados a 48 kHz | a 96 kHz, ~1,5 dB de diferença na cauda depois de 0,9 s | ok para uso; tocar a 48 kHz |
| FÍSICO, onda FLAUTA, com o REALISMO desligado | não toca a nota: oscila perto de 24 kHz | 90 a 100% da energia acima de 15 kHz na maioria das notas | corrigido com o REALISMO ligado (0.32.0); desligado fica como era |
| WURLITZER sem gravação Nord, com o REALISMO desligado | modelo quase sem harmônicos | 2 a 6 kHz abaixo de -58 dB | ligar o REALISMO, ou carregar a gravação Nord |
| CPU com MÁXIMA e todas as camadas | alguns blocos passam de 100% no PC | 6 em 138 s (0.18.0) | ECONÔMICA no show |
| Programas do Electro 6, Piano 4/5, Grand 2, Wave 2 | formato não decifrado | só pelos pacotes (`meta.xml`) | precisa de exemplos desses arquivos |
| SFZ e Decent Sampler | sem filtro por região (`fil_type`, `cutoff`), sem `group` / `off_by` (uma amostra cortando a outra, para baterias) e sem as curvas de força do arquivo | o resto do que ele lê está no CHANGELOG da 0.38.0 | fazer se um arquivo que você usa precisar |
| Amostras do piano | ficam inteiras na memória, sem leitura do disco aos poucos | | usar arquivos que caibam na memória do PC |
| Polifonia | quando falta voz, uma é roubada (cai em 3 ms) | `KvSynth::steals` | subir a POLIFONIA se `steals_held` subir tocando normal |
| Formatação do código | `cargo fmt` mudaria ~790 trechos | | um PR só de formatação quando não houver outro ramo aberto |

Ver também `docs/algoritmos.md` (ficha de cada motor) e `docs/relatorio-auditoria.md` (histórico de validação).
