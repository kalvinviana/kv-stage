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
