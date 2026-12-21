# Ressíntese (OSC MODE 20)

## Como funciona
1. **Análise, fora do programa** (`tools/kv-nord/ressintese.py`, precisa de Python com numpy e de ffmpeg):
   para cada gravação (uma nota), acha a fundamental e os 32 primeiros parciais (com a inarmonicidade:
   no piano o 10º parcial fica ~1 a 4% acima de 10x), mede o nível de cada parcial ao longo do tempo
   (heteródino + média de 2 períodos) em 64 pontos (de 4 em 4 ms até 60 ms, depois espaçados até 10 s)
   e a queda depois do último ponto (dB/s). Grava tudo em `src/ressintese_data.bin` (~55 KB com 4 sons x 6 notas).
2. **Motor** (`synth_engines.rs`, `Engine::Resynth`, dados em `ressintese.rs`): escolhe a gravação mais
   perto da nota tocada e toca os parciais como senoides (giro complexo, sem seno por amostra). A
   amplitude de cada parcial anda em rampas de 16 amostras até o nível medido; depois do último
   ponto segue a queda medida. O envelope de volume do synth vale por cima (soltar a tecla etc.).
   Lê os bytes direto, sem alocar (pode rodar na thread de áudio).

## Painel
- TABELA escolhe o som: GRAND, CP-80, WURLI, PIANET.
- FORMA: **32 parc** (estúdio), **16 parc** (ao vivo, metade da CPU dos parciais), **8 parc**,
  **Harmon** (razões inteiras: tira a inarmonicidade, som mais "órgão"), **Congel** (congelado: o som
  fica parado no ponto escolhido pelo OSC CTRL, de 0,02 a 1,5 s).
- OSC CTRL (fora do congelado): tempo do som até 4x mais lento (ataque e queda esticados).
- Filtro, envelopes, LFO, unison e efeitos do synth funcionam como nos outros motores.

## Trocar ou aumentar o banco
```
cd tools/kv-nord
python3 ressintese.py fabrica                # baixa as gravações livres e refaz o banco de fábrica
python3 ressintese.py analisar src/ressintese_data.bin "MEUSOM|60|C:/sons/meusom-c4.wav" "MEUSOM|72|C:/sons/meusom-c5.wav"
```
Zonas com o mesmo nome viram um som. Depois de trocar o banco: recompilar a dll (o banco vai
dentro dela) e pôr os nomes, na mesma ordem, em `LISTS.rsSons` do `hise/Scripts/KVMotor.js`.
Ler arquivos do usuário direto de uma pasta (sem recompilar) fica para depois, se for útil.

## Limites
- Uma gravação por nota (uma camada de velocidade): a velocidade muda só o volume, pelo envelope.
- Ruídos (martelo, mecânica, pedal) não entram: só os parciais. É uma "fotografia harmônica" do instrumento.
- Notas longe das gravadas (até meia oitava) usam o timbre da mais perto.
