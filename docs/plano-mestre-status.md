# Plano mestre: o que já existe e o que dá para fazer

Conferência do "Documento mestre de arquitetura", de 15/12/2026, contra o código, item por item. A primeira conferência
foi na 0.12.0 (commit 4ce0f19, 15/12/2026). **Revisto em 23/12/2026 contra o principal na 0.37.0 (commit de7d943) e a
0.38.0 (SFZ mais completo)**: as marcas "FEITO 0.x" dizem em que versão cada item entrou, e o CHANGELOG tem o
detalhe. Cópia dos documentos: pasta do projeto `kv-stage-planos/planos-kalvin.md`.

## Como ler

| Marca | Quer dizer |
|---|---|
| **FEITO** | já está no código |
| **FEITO 0.13.0** | feito agora, nesta versão |
| **DAQUI** | dá para fazer sem o seu PC, sem mudar o som (testes e kv-golden conferem) |
| **DAQUI + OUVIR** | dá para escrever sem o seu PC, mas muda o som: precisa do seu sim e de você ouvir antes de juntar |
| **PC** | precisa do HISE, das amostras ou dos arquivos Nord do seu PC |
| **DECISÃO** | só você decide |
| **NÃO RECOMENDO** | dá, mas não vale a pena agora (o motivo está ao lado) |

## Resumo

- **Os leitores dos arquivos Nord são do KV** (`nordfile.rs`, `nordlib.rs`, `kv-biblioteca/src/nord.rs`), conferidos
  amostra por amostra (1372 amostras do Royal Grand 3D XL). O `ns4p-formato.md` saiu dos seus 384 programas.
- Falta **uma decisão sua**: se o KV vai ser distribuído um dia, com que licença, e se o histórico do Git
  precisa ser limpo. Para uso pessoal, nada disso é necessário.
- Da Fase 0, o que dava para fazer daqui sem mudar o som foi feito na 0.13.0: tier em cada
  parâmetro, teste que impede preset antigo de quebrar, caminhos `C:\KV` restantes pela `KV_ROOT`,
  README novo e este quadro. Falta só o `KVCore.js` (0.5) e a licença (0.8).
- **O refino de som da Fase 1 está quase todo feito** (0.22.0 a 0.32.0): WAVETABLE, FM 4 op, PHASE DIST,
  ENSEMBLE, DCO e ANALOG, a compensação de atraso entre seções (0.17.1), e o REALISMO com estéreo, corpo e
  unison em todos os motores (0.32.0). O que falta é **você ouvir no PC** essas versões.
- **A tela BOUTIQUE existe** (0.27.0), com DESFAZER / REFAZER, A / B, COPIAR / COLAR e BUSCAR. A matriz de
  modulação, o LFO 2, os envelopes extras e o MIDI learn aparecem em cinza ("em desenvolvimento"). MPE,
  Scala e setlist ainda não existem.
- **Motor de hoje:** 23 motores no synth, 1771 parâmetros, várias notas calculadas juntas (SIMD, 0.30.0),
  MONO e GRAVE MONO no master (0.36.0) e o SFZ com round robin, envelope e pan (0.38.0).

## Números do documento conferidos

| O documento diz | No código | |
|---|---|---|
| versão ~0.12.0 | 0.12.0 | certo |
| 15 motores (1 + 14) | 16 no seletor (`OscMode` 0–15): Analog, Wavetable, FM 2 op, **FM-X 8 op**, Phase Dist, Aditivo, Granular, Físico, FM 4 op, Ring/AM, DCO, PPG, Vetor, LA, iPD, Ensemble | o documento esqueceu o FM-X (DX7) |
| KVMotor.js ~5200 linhas | 5257 | certo |
| synth.rs ~2112, synth_engines.rs ~1300 | 2112 e 1322 | certo |
| ~800 parâmetros | 801 | certo |
| kv-golden ~159 cenários bit a bit | 159, todos iguais na 0.13.0 | certo |
| kv-aliasing, kv-bench | existem (`tools/kv-nord/src/bin`) | certo |
| esqueleto KVCore.js em `/home/workdir/artifacts/kv-stage-refactor` | não existe no repositório nem aqui | não dá para usar |
| caminhos C:/KV espalhados | já estavam quase todos na `KV_ROOT` desde a PR #25; os últimos foram na 0.13.0 | |
| Phase Dist ressonante `(1-p)*sin(k*p)` | é isso mesmo (`synth_engines.rs`) | certo |
| Wavetable sem crossfade entre frames | já tem crossfade linear entre os 8 frames; falta a interpolação cúbica | meio certo |
| Granular ~30 grãos/s, 50–150 ms fixos | é isso mesmo | certo |
| Unison só no Analog, motores não-Analog mono | é isso mesmo | certo |

### Os mesmos números em 23/12 e em 28/12/2026

| | 15/12 (0.12.0) | 23/12 (0.38.0) | 28/12 (0.61.0) |
|---|---|---|---|
| motores do synth | 16 | 21 (`OscMode` 0–20: + FORMANTES, BANCO DE FILTROS, ACOPLADOS e RUÍDO na 0.20.0, RESSÍNTESE na 0.21.0) | 23 (+ VCO SUB na 0.59.0 e VPM na 0.60.0) |
| parâmetros | 801 | 1435 | 1771 |
| `KVMotor.js` | 5257 linhas | 6083, mais `KVBoutique.js` com 3530 | 6912, e 3762 |
| `synth.rs` / `synth_engines.rs` | 2112 / 1322 | 4001 / 2252 | 4312 / 2444 |
| kv-golden | 159 cenários | 1881 assinaturas, comparadas no GitHub a cada build (o som só muda com "O som muda" no CHANGELOG) | 4176 assinaturas |
| tabelas congeladas | `compat/nomes-0.12.0.txt` | uma por versão que mudou a tabela, até `compat/tabela-0.36.0.txt` | até `compat/tabela-0.61.0.txt` |

Em 29/12/2026 (PR #183) os arquivos grandes foram divididos por assunto. O mapa está em [`arquitetura-audio.md`](arquitetura-audio.md).

## A. Documento mestre

### Seções 1 a 4: arquitetura e tiers

| Item | Situação | Observação |
|---|---|---|
| Um motor só para STAGE e BOUTIQUE | FEITO (motor) / PC (telas) | o motor já é um só (`kv_nord.dll`); os dois modos de tela são trabalho no HISE |
| Botão EDIT / ADVANCED alternando os modos | PC | tela nova no HISE |
| Desenho da tela BOUTIQUE | FEITO (esboço) / FEITO 0.27.0 no HISE | esboço 3 em `layout/boutique-esboco-3/`; na 0.27.0 virou `hise/Scripts/KVBoutique.js`, igual ao esboço (7 abas; o que o motor ainda não faz em cinza); falta conferir no PC |
| Tabela de parâmetros única | FEITO | `engine/parametros.rs`; `params.json`, `kv_engine.h` e `KVParams.js` são gerados dela |
| Metadado "tier" em cada parâmetro | FEITO 0.13.0 | `src/param_meta.rs`; sai também no `params.json` |
| Marcar os tiers | FEITO 0.13.0 (primeira marcação) | macros = os 6 destinos do MORPH por camada do synth (OSC CTRL, corte, ressonância, envelope do filtro, LFO, volume); painel = `stage_visible`; EDITAR = `advanced_only`; vagas reservadas = `hidden`. Conta: 24 macros, 415 de palco, 344 avançados, 18 escondidos. Para mudar um, é uma linha em `OVERRIDES` |
| Exemplo FM4 do documento (Algoritmo, Feedback, Key-scale, ratio por operador) | FEITO 0.23.0 (motor) / FEITO 0.27.0 (tela) | nível, razão e envelope por operador e `Fm4Feedback`; página FM 4 OP da BOUTIQUE. Key-scale por operador não entrou |
| Formato de preset versionado e migrável | FEITO 0.13.0 (parte do motor) / PC (parte do script) | a tabela só cresce no fim; o teste `nomes_antigos_no_mesmo_lugar` falha se um parâmetro antigo mudar de lugar (tabela congelada em `compat/nomes-0.12.0.txt`). A versão gravada dentro de cada programa entrou na 0.18.8 (`NAMES.ver`), com aviso ao abrir um programa de versão mais nova |
| Regra de ouro: modos diferem só no que mostram | FEITO | o tier é só informação; nada nele muda o som |

### Seção 5: leitura dos arquivos Nord

| Item | Situação | Observação |
|---|---|---|
| nordlib.rs / nordfile.rs | FEITO em 08/12 | escritos pelo KV; ver Resumo |
| docs/ns4p-formato.md | FEITO (é do KV) | foi feito lendo os seus 384 programas. Recomendo **manter**: ele já é a especificação neutra do `.ns4p` |
| Tabelas Nord → KV | FEITO (do KV) | `synth_layer_kv`, `fx_block_kv` etc., escritas no KV a partir dos arquivos |
| Especificação neutra em docs/format/ | FEITO 0.19.1 | `docs/format/README.md`, escrita a partir do código do KV |
| Parser modular em src/format/ | DAQUI (mover) | mover o código atual para módulos separados, sem mudar o que ele faz. Para conferir que não mudou nada, o ideal é rodar os dumps nos seus arquivos (PC) |
| kv-nord-extract no lugar do ns4 | NÃO RECOMENDO | o KV não precisa mais extrair amostras: o motor lê os timbres direto do `.ns4b`. Só faz sentido se você quiser usar os Nord em outro programa |
| Validação (dumps, hashes, golden) | PC | precisa dos seus arquivos Nord |
| HISE continua GPL | FEITO | não muda |

### Seção 6: refino de som

Todos os itens abaixo mudam o som. A maior parte já foi feita daqui; o que falta em todos é você ouvir
no PC.

| Item | Situação | Observação |
|---|---|---|
| Phase Dist: anti-alias, ressonante estável, envelope no DCW | FEITO 0.24.0 | subida mínima de 4 amostras e ressonante abaixo de 0,4 da taxa; o envelope no DCW já existia (`EnvOscCtrl`) |
| Wavetable: interpolação cúbica | FEITO 0.22.0 de outro jeito | o degrau de brilho vinha da troca de tabelas no glide e no vibrato, que agora é gradual; a cúbica foi testada e não mudou nada mensurável |
| FM4: nível por operador como macro, nomes DX, golden por algoritmo | FEITO 0.23.0 (nível por operador) / FEITO 0.19.1 (golden) | ANTI-SERRILHADO opcional na 0.26.0; os nomes DX não entraram |
| Compensação de atraso entre seções com a sobreamostragem ligada | FEITO 0.17.1 | `latcomp.rs`: seções e camadas alinhadas no tempo |
| Velocity e key-scale por motor | FEITO em parte 0.32.0 | com o REALISMO, tocar forte abre o som nos synths; key-scale por motor não existe |
| Unison nos motores não-Analog | FEITO 0.32.0 | o UNISON abre as duas cópias desafinadas de cada nota em todos os motores |
| Saída estéreo real (Granular, Ensemble, Vetor) | FEITO 0.32.0 | cada nota tem uma cópia de cada lado, em todos os motores |
| Chorus/Ensemble BBD mais escuro | FEITO 0.25.0 | filtro dos chips BBD no ENSEMBLE |
| Reverb por IR de palco (room/hall/plate) de fábrica | DAQUI + OUVIR | o reverb já aceita IR de arquivo; IRs de fábrica gerados pelo motor, como os de gabinete |
| Amp, calor, trafo, fita: ganho e folga | DAQUI + OUVIR | |
| Órgão: clique, percussão, vibrato/chorus, Leslie, vazamento, drive | FEITO (todos existem) / FEITO 0.32.0 (refino) | órgãos de tubos medidos em gravações, Leslie, B3, Vox e Farfisa refeitos |
| Piano: camadas de força, solturas, pedal e ressonância | FEITO no motor / PC (amostras) | soltura gravada, ruído do pedal e ressonância das cordas existem; força e timbre juntos na 0.32.0; SFZ com round robin, `ampeg_attack`/`ampeg_release`, `pan`, `offset`, `one_shot` e `pitch_keytrack` na 0.38.0 |
| Ganho geral, bloqueio de DC, saturação final sem clipping | FEITO em parte | proteção de pico (0.14.0), VOLUME DA SAIDA (0.31.0) e mixagem do REALISMO testada sem distorção (0.32.0) |
| Granular, Físico, Aditivo, PPG, Vetor, LA, iPD, DCO, FM2, Ring/AM, Ensemble (6.2) | FEITO em parte | DCO e ENSEMBLE na 0.25.0, cenários por forma de todos na 0.26.0, REALISMO em todos na 0.32.0; os refinos próprios de cada um (lista da seção 9) seguem abertos |

### Seções 7 e 8: o que é "pronto" para STAGE e BOUTIQUE

| Item | Situação | Observação |
|---|---|---|
| Programa carrega em menos de 1 s, sem corte de cauda | PC | medir no seu PC |
| Sem estalo, sem alocação no áudio | FEITO | `tests/sem_alocacao.rs` conta as alocações da thread de áudio e roda no GitHub |
| 6–8 macros por motor com unidades reais | FEITO (lista) / PC (painel) | os macros agora estão marcados; mostrar no painel é HISE |
| MORPH 3x6 | FEITO no motor (roda, aftertouch, pedal x 6 destinos) / PC (painel central) | hoje fica na página MORPH / ARPEJO do EDITAR |
| Programas, favoritos, busca | FEITO (0.6.0 e 0.12.0) | |
| Setlist | PC | tela nova |
| Perfil de CPU (sobreamostragem) por programa | FEITO em parte | `OversampleMode` é um parâmetro, então já vai junto no programa; conferir no PC |
| Nenhum parâmetro escondido muda o som entre sessões | FEITO em parte | os ajustes do SETTINGS (MIDI, microfone) ficam fora do preset; o resto vai no preset |
| BOUTIQUE: Mod Matrix, LFOs e envelopes múltiplos, 2 filtros, editor de wavetable, cadeia de efeitos editável, osciloscópio, Undo/Redo, A/B, MIDI learn, MPE, Scala, 100–200 presets | FEITO em parte 0.27.0 | DESFAZER / REFAZER, A / B, COPIAR / COLAR e BUSCAR existem; visores ao vivo na 0.35.0. Matriz, LFO 2, envelopes extras, roteamento dos filtros e MIDI learn estão em cinza (o motor não faz). MPE, Scala e editor de wavetable não existem. Continua a parte maior do plano |
| Botão PROMOVER A MACRO | PC | depende do tier (feito) e da tela |

### Seção 9: os 16 motores

Todos os itens por motor (PolyBLEP de 2ª ordem no Analog, cúbica no Wavetable, feedback no FM2,
nível por operador no FM4, anti-alias no Phase Dist, fases do Aditivo, densidade do Granular,
dedilho do Físico, 3ª portadora do Ring/AM, sub e PWM do DCO, 8 bits do PPG, tabelas do Vetor,
corpo do LA, key-scale do iPD, BBD do Ensemble) são **DAQUI + OUVIR**. Itens que não mudam o som:

| Item | Situação |
|---|---|
| Teste de serrilhado por motor em nota aguda com drive | FEITO 0.19.1 (`kv-aliasing`, resultado em `docs/motores.md`) |
| CPU por motor no kv-bench | FEITO (cenários MOTOR) / FEITO 0.19.1 (custo por voz no `kv-bench ficha`, `docs/cpu-ficha.md`) |
| Documentar o que cada motor não tenta ser | FEITO 0.19.1 (`docs/motores.md`) |
| Nomes dos sub-modos (sub0...) | PC (aparecem na tela) |
| Dividir synth_engines.rs | FEITO (29/12/2026, PR #183): tabelas e GRANULAR em arquivos próprios, com o mesmo código |

### Seção 10: efeitos

| Item | Situação |
|---|---|
| Medir CPU dos efeitos no kv-bench | FEITO 0.19.1 (`kv-bench ficha`: cada efeito sozinho, `docs/cpu-ficha.md`) |
| Golden dos efeitos: bypass bit a bit | FEITO (cenários `fx_*`, `rig_*`, `master_chain`) |
| Golden: mudança sem clique, troca de IR sem estalo | DAQUI |
| Reverb IR de palco, chorus mais escuro, delay no tempo, latência total | DAQUI + OUVIR |
| Cadeia editável e efeitos novos no BOUTIQUE | PC + DAQUI + OUVIR |

### Seção 11: scripts do HISE

| Item | Situação | Observação |
|---|---|---|
| Trocar C:/KV por KV_ROOT | FEITO (PR #25) / FEITO 0.13.0 (sobras) | sobra o `kv_piano.h` (nó do piano, `C:\KV\KVStage` fixo); como ele entra no projeto do HISE, mudar é DAQUI + PC (testar) |
| Extrair só o KVCore.js | DAQUI (escrever) + PC (testar) | não dá para conferir sem o HISE; vai numa PR que você testa antes de juntar |
| Renomear Btn_12, Disp_37... | NÃO RECOMENDO agora | o próprio documento diz para esperar o gerador |
| Big-bang do KVMotor.js | FEITO de outro jeito (29/12/2026) | não foi reescrito: foi cortado em 10 arquivos por assunto, com o mesmo texto e na mesma ordem |

### Seção 12: portões de qualidade

| Item | Situação |
|---|---|
| kv-golden sempre verde | FEITO (2133 assinaturas de 1011 cenários, com 1378 dos 1417 parâmetros mexidos desde 24/12, comparadas no GitHub a cada build; SIMD e bloco de qualquer tamanho iguais bit a bit) |
| Aliasing e CPU por motor | FEITO em parte (kv-aliasing, kv-bench) |
| `guard::run` na fronteira com o HISE | FEITO (`lib.rs`) |
| Fuzz | FEITO 0.19.1 (`src/fuzz_leitores.rs`; achou e corrigiu um pedido de 8,7 GB num `.npno` estragado) |
| Preset nunca quebra | FEITO 0.13.0 (teste da tabela congelada) |
| Versão Rust e HISE iguais | FEITO (teste em `versao.rs`) |
| Código próprio | FEITO |

### Seção 13: fases

| Fase | Situação |
|---|---|
| 0.1 tier na tabela | FEITO 0.13.0 |
| 0.2 marcar tiers | FEITO 0.13.0 (primeira marcação, para você revisar quando houver a tela) |
| 0.3 kv-golden idêntico | FEITO (no GitHub a cada build) |
| 0.4 preset versionado + teste de migração | FEITO 0.13.0 no motor; número de versão dentro do preset = PC |
| 0.5 extrair só o KVCore.js | DAQUI + PC (testar) |
| 0.6 reescrever a camada Nord | FEITO em 08/12 |
| 0.7 README atualizado | FEITO 0.13.0 |
| 0.8 decidir a licença | DECISÃO |
| Fase 1 (som) | FEITO em boa parte (0.22.0 a 0.32.0); falta ouvir no PC |
| Fase 2 (palco) | PC, com partes de motor DAQUI |
| Fase 3 e 4 (BOUTIQUE) | PC + DAQUI + OUVIR; o documento pede para não começar antes da Fase 2 |
| Fase 5 (limpeza final) | mistura: dividir arquivos é DAQUI; renomear componentes é PC; licença é DECISÃO |

## B. Leitores dos arquivos Nord

| Item | Situação | Observação |
|---|---|---|
| Endereços do `.ns3f` conferidos com o ns3-program-viewer | DECISÃO | `nordlib.rs` diz "só consultado"; se for distribuir, vale ver a licença desse projeto |
| 3 nova arquitetura kv-nord-format / kv-nord-extract | DAQUI (só mover) / NÃO RECOMENDO (extract) | separar os leitores atuais numa biblioteca própria dá para fazer daqui; o extract não é necessário (ver seção A.5) |
| 3 sem panic, limites em todo campo, CRC32 do ZIP | FEITO 0.19.1 | pente fino pelos testes com arquivos estragados; o CRC é conferido pelo `kv-nord-info` (abrir um timbre não confere, para não ficar mais lento) |
| 4 validação: dumps JSON, SHA-256 das amostras, SampleMaps | PC | precisa dos seus arquivos Nord |
| 4.8 testes com arquivos cortados e corrompidos (fuzz) | FEITO 0.19.1 | |
| 5 detecção de versão, extração incremental, cache, CLI scan/dump/verify | DAQUI | o `kv-nord-info` já faz parte do "dump" |

## Espera o seu sim

1. **Histórico do Git**: limpar (ramo órfão ou repositório novo) só se for preciso para distribuir.
2. **Licença** (Fase 0.8).
3. **Ouvir no PC** as mudanças de som da Fase 1 (0.22.0 a 0.32.0) e medir o SIMD no PC
   (`C:\KV\ferramentas\avx2\kv-bench.exe simd`, ver `docs/simd-vozes.md`).
4. **Próximo passo da BOUTIQUE**: escolher o que sai do cinza primeiro (matriz de modulação, LFO 2,
   MIDI learn).
