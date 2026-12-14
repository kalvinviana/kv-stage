# Decisões

- **Nome:** KV Stage. **Repositório:** privado.
- **Base:** HISE (mesma ferramenta do OD Stage), com o que o ND Matrix 1 já decifrou do formato Nord.
- **Começo:** seção de piano.
- **Versão do HISE:** 4.1.0 (estável). A versão em desenvolvimento exige Visual Studio 2026;
  a 4.1.0 compila com o Visual Studio 2022 já instalado.
- **Intel IPP:** desligado (`useIPP="Disabled"`, `USE_IPP=0`) para não precisar instalar.
- **Primeiro teste de som:** amostras renderizadas com o motor do ND (os efeitos do programa ficaram
  gravados nelas). Próximo passo: amostras secas e efeitos do KV Stage em tempo real.
- **Janela:** a interface continua desenhada em 1540 x 1236. Ao abrir, o KV Stage baixa o zoom
  para o maior valor que cabe na tela (sem a barra de tarefas), para a barra de título com X e
  minimizar ficar visível. O SETTINGS só oferece zooms que cabem (`KVMotor.js`, bloco JANELA).
- **Pasta NORD nos painéis:** o motor (`tools/kv-nord/src/nordlib.rs`) lê a pasta NORD inteira,
  inclusive o que está dentro dos backups `.ns4b` e pacotes `.ns4pbundle` (ZIP sem compressão:
  o timbre é lido direto do backup, sem extrair), e grava `kvnord\catalogo.json`. Sem pasta
  escolhida, procura sozinho (área de trabalho\Nova pasta\NORD, também dentro do OneDrive).
  Piano: `.npno`/`.sfz`; synth: amostras `.nsmp4`/`.nsmp3` nas camadas A/B/C (pedido `SLn|`);
  sem arquivo, toca o motor/modelo do KV. Timbre dentro de backup: `backup.ns4b::Piano/X.npno`.
- **Programas Nord → programas do KV:** do `.ns4p` do Stage 4 o motor lê seções e camadas
  ligadas, piano e amostras (pelo hash do nome que o programa guarda) e o órgão (modelo,
  drawbars, percussão, vibrato), o synth de oscilador (tipo/forma, filtro, envelopes, LFO,
  vibrato, unison, glide, já nos parâmetros do synth do KV), o volume das camadas e os efeitos
  (MOD 1/2, AMP/EQ, compressor, delay, reverb e a Leslie do órgão). O KV tem uma cadeia de
  efeitos por seção: vale a da primeira camada ligada de cada seção. Em SETTINGS: CRIAR PROGRAMA põe o som nos painéis e arma o STORE;
  IMPORTAR TUDO grava todos os programas da pasta nos bancos N1, N2... (depois do H), 10 por
  banco, arquivos N0001.preset..., nomes em kvnord\nord-programas.json.
- **Tarefas sem PC (dez/2026):** parâmetros novos ficam depois dos 410 antigos (610 no total;
  presets antigos abrem com os novos no padrão). LAYER SLCT: TODAS = uma cadeia de efeitos por
  seção (som igual ao de antes, conferido bit a bit), ou cada camada com a sua cadeia e o seu
  AMP/CALOR (cadeias PianoB, SynthB/C/D, OrganB). KEY ZONE por seção (visores A0/C8). 4ª camada
  do synth (D): a 3ª coluna de fader/ON/SELECT é da C ou da D (SELECT da C de novo passa para a
  D), até o layout novo ter lugar para um 4º fader. Arpejador com 8 padrões (pausa, acento,
  oitava) e PTRN LNGTH 1..16; DLY TIME do vibrato 0..3 s; MIDI TRIG recomeça os LFOs do MOD 1/2.
  Programas Nord com efeitos diferentes por camada ligam o LAYER SLCT por camada.
- **Outras fontes (dez/2026):** o motor abre SoundFont 2 (.sf2, o 1º preset), Decent Sampler
  (.dspreset), WAV/FLAC sozinho (nota pelo nome do arquivo, ou C4) e pastas de amostras com a nota
  no nome ("Cordas C3.wav", camadas de força por pp/mf/ff ou v1/v2); tudo vira regiões no formato
  do SFZ (src/fontes.rs). Entram nos painéis pela pasta NORD ou por C:\KV\Biblioteca\Fontes:
  nome de piano (piano, grand, rhodes, wurli, clav...) vai para o piano, o resto para as amostras
  do synth. WAV soltos só em pastas pequenas que não são de outro instrumento nem de IRs.
- **Programas do Stage 3** (dez/2026): `.ns3f` lido como o `.ns4p` (painel A = camada A, painel B = camada B). Piano e amostra pelo hash do nome (o Stage 3 grava o hash do Stage 4 com o bit 31 invertido e menos 1), órgão, volumes e efeitos do painel A pela fonte de cada efeito. O oscilador do synth ainda não é traduzido. Electro 6, Piano 4/5, Grand 2 e Wave 2 continuam só pelos pacotes (`meta.xml`): o formato dos programas deles não está decifrado.
- **Microfone do VOCODER** (dez/2026): o HISE não deixa escolher a entrada de áudio pelo script (o CustomSettings só tem saída). O mic é a entrada do dispositivo escolhido em AUDIO; no SETTINGS dá para escolher entradas 1+2, só a 1 ou só a 2 (`VocMicInput`) e ganho de 0 a +24 dB (`VocMicGain`). Os dois, como os ajustes de MIDI, ficam no arquivo de ajustes e não mudam ao trocar de preset.
- **EDITAR por módulo** (dez/2026): o EDITAR de cada seção abre uma página só daquele módulo, por cima, no topo (1170 x 700, efeitos à direita continuam à vista): ajustes finos em blocos com os knobs do painel, o resumo dos efeitos do módulo (a coluna EFFECTS passa a mostrar a cadeia dele) e o AMP / MICROFONE embaixo. Piano abre Piano, Piano elétrico ou Clavinet conforme o timbre; o vocoder fica na página do synth; MASTER abre pelo botão de cada página. Esboço aprovado: artifact "KV Stage – painel EDITAR (esboço)".
