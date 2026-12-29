# Formatos dos arquivos Nord que o KV Stage lê

Especificação neutra dos arquivos, escrita a partir do código do próprio KV (`tools/kv-nord/src/nordfile.rs`
e `nordlib.rs`), que foi feito lendo os arquivos do Kalvin (ver `docs/plano-mestre-status.md`, seção A.5).
Ela descreve só o que o KV usa; o resto dos bytes fica como "não usado". Os testes com arquivos estragados
(`src/fuzz_leitores.rs`) conferem que nenhum leitor dá pânico nem pede memória absurda com dados fora do que
está aqui.

Convenções: endereços em hexadecimal a partir do início do arquivo; `be16`/`be32` = inteiro sem sinal de
16/32 bits big-endian (o mais significativo primeiro); `le` = little-endian. "Bit N de um bloco" conta do
bit mais significativo do primeiro byte (bit 0 = 0x80 do byte 0).

## 1. O contêiner CBIN (todos os arquivos de som e de programa)

| Endereço | Tamanho | O que é |
|---|---|---|
| 0x00 | 4 | `CBIN` |
| 0x04 | 4 (le) | versão do contêiner (1 = cabeçalho novo, de 0x2C bytes; outro valor = cabeçalho antigo, 20 bytes menor) |
| 0x08 | 4 | tipo: `npno`, `nsmp`, `ns4p`, `ns4l`, `ns3f`, `ns3l`... |
| 0x0C | 0x20 | não usado pelo KV (no `.npno`, o `le16` em 0x0C é a categoria do piano) |
| 0x2C | ... | conteúdo (no cabeçalho antigo, em 0x18) |

## 2. Piano (`.npno`)

Conteúdo começa no bloco `CNSP`: em 0x2C (versão 6.x) ou 0x18 (versão 5.x, mesmo conteúdo). Abaixo, os
endereços são os da versão 6.x; na 5.x, subtraia 0x14.

| Endereço | Tamanho | O que é |
|---|---|---|
| 0x2C | 4 | `CNSP` |
| 0x48 | 0x20 | nome curto (texto terminado em zero) |
| 0x68 | 0x20 | nome longo |
| 0xB8 | 128 | para cada tecla MIDI 0–127, a tecla da amostra que ela toca (0xFF = nenhuma) |
| 0x1B8 | 128 | afinação fina de cada tecla, em cents (com sinal) |
| 0x64A | be16 | canais: 2 = estéreo, outro valor = mono |
| 0x64C | be16 | quantidade de amostras ("strokes") |
| 0x64E | 128 × be16 | quantas amostras há para cada tecla (as amostras vêm em ordem de tecla) |
| 0x756 | 0x76 × n | tabela das amostras, 0x76 bytes cada |

Cada registro da tabela de amostras:

| Posição no registro | Tamanho | O que é |
|---|---|---|
| 0x08 | be32 | onde começa o áudio, contado a partir do `CNSP` |
| 0x0C | be16 | byte alto = tipo (0 normal, 1 com o abafador levantado, 2 soltura); byte baixo = atenuação da camada de força (0 = a mais forte) |
| 0x0E | be32 | quadros (amostras por canal) |
| 0x12 | be16 | páginas de áudio |
| 0x14 | 4 × be16 | histórico inicial do preditor, canal esquerdo |
| 0x1C | 4 × be16 | histórico inicial do preditor, canal direito |
| 0x24 | be32 | início do loop (quadro) |
| 0x28 | be32 | tamanho do loop (0 = sem loop; só vale se início + tamanho ≤ quadros) |
| 0x38 | be16 (com sinal) | decaimento dentro do loop |

O áudio é de 35 000 Hz, em páginas de 1022 bytes por canal (uma página estéreo tem 2044 bytes, com as
amostras dos dois canais intercaladas uma a uma). Em cada
página: byte 1 = ordem do preditor (3 bits altos, 0 a 4) e bits por resíduo (4 bits baixos, 1 a 15); do
byte 2 em diante, os resíduos com sinal, em palavras de 16 bits big-endian lidas do bit menos
significativo. Cada amostra = previsão + resíduo, com o preditor polinomial fixo:

| Ordem | Previsão (h3 = a amostra anterior, h0 = a de 4 atrás) |
|---|---|
| 0 | 0 |
| 1 | h3 |
| 2 | 2·h3 − h2 |
| 3 | 3·(h3 − h2) + h1 |
| 4 | 4·(h3 + h1) − 6·h2 − h0 |

Páginas seguidas se sobrepõem em 64 quadros: da segunda página em diante, os 64 primeiros quadros são
descartados, e o histórico de cada página recomeça das 4 amostras antes da sobreposição da anterior. A
escala é 8192 = 1,0.

## 3. Amostras do synth (`.nsmp4`, `.nsmp3`, `.nsmp`)

Depois do cabeçalho CBIN (`NSMP` em 0x2C), a partir de 0x3C, uma sequência de blocos: 4 bytes de marca,
4 não usados, `be32` com o tamanho e o conteúdo.

- `\0hdr`: nome em 0x0A–0x29 do conteúdo.
- `\0map`: zonas de 16 bytes a partir de 0x524 do conteúdo. Em cada zona: força máxima (1), nota de
  origem (2), tecla mais alta (3), tecla mais baixa (4), amostra (`be32` em 10; 0 = zona vazia), força
  mínima (15).
- `\0stk`: uma amostra. Identificação (`be32` em 0), nota de origem (5), taxa (`be16` em 6), canais (8:
  1 ou 2), começo do loop (a diferença entre os `be32` em 0x24 e 0x12, em palavras de 4 bytes contadas do
  início do áudio; o loop vale quando os bytes 0x29 e 0x2A são zero e vai até o fim), ganho em dB (`float` big-endian em 0x39). O áudio começa em 0x44, depois das palavras
  zeradas, em quadros: uma palavra de 32 bits com a quantidade de amostras (14 bits baixos, total dos
  canais), a ordem do preditor (3 bits) e os bits por resíduo menos 1 (4 bits), seguida dos resíduos em
  palavras de 32 bits big-endian lidas do bit mais significativo, canais intercalados palavra a palavra.
  O preditor é o mesmo do `.npno`.

## 4. Backups e pacotes (`.ns4b`, `.ns4pbundle`, `.ns3b`, `.ns3fb`, `.np4pbundle`, `.np5pbundle`, `.ne6pbundle`, `.ng2pbundle`, `.nw2pbundle`, `.ne6b`, `.np4b`, `.np5b`, `.ng2b`, `.nw2b`)

São arquivos ZIP comuns, sem compressão (método 0), com ZIP64 quando passam de 4 GB. O KV lê o
diretório central no fim do arquivo e abre cada timbre direto de dentro do pacote, sem extrair. O
caminho de um timbre dentro de um pacote é `Pacote.ns4b::Piano/Grand/X.npno`.

- O CRC-32 de cada entrada (no diretório central) não é conferido ao abrir um timbre, para não deixar a
  abertura mais lenta; o `kv-nord-info` confere todos quando recebe um backup ou uma pasta.
- O `meta.xml` dos pacotes lista, para cada programa (`<file name="...">`), os timbres que ele usa
  (`depCnt` e `dep0`, `dep1`...). É assim que o KV acha o piano e as amostras de um programa de pacote.

## 5. Programas

- **Stage 4 (`.ns4p`, `.ns4l`)**: 868 bytes, campos de bits em quatro blocos (global, órgão, piano,
  synth). O mapa completo está em [`docs/ns4p-formato.md`](../ns4p-formato.md).
- **Stage 3 (`.ns3f`, `.ns3l`)**: dois painéis de 263 bytes cada, campos de bits; no cabeçalho antigo,
  todos os endereços ficam 20 bytes antes. Os campos que o KV usa estão em `parse_ns3f` e `ns3_synth_kv`
  (`nordlib.rs`).
- **Electro 6, Piano 4/5, Grand 2 e Wave 2**: uma fila de blocos com campos de bits; mapa em
  [`outros-nord.md`](outros-nord.md), leitura em `nordoutros.rs`.
- O programa não guarda o nome do piano ou da amostra, só um número de 32 bits calculado do nome do
  arquivo sem a extensão: MurmurHash2 com os blocos de 4 bytes lidos em big-endian e a semente igual ao
  tamanho do nome (um resultado 0 vira 1). No Stage 3, o número passa por mais uma mistura (`ns3_hash`).
  O KV calcula o número de cada timbre da biblioteca e procura o que bate.
