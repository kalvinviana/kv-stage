# Plano mestre: o que já existe e o que dá para fazer

Conferência dos dois documentos de 15/12/2026 ("Documento mestre de arquitetura" e "Plano de purga
total do ND") contra o código do principal em 15/12/2026 (commit 4ce0f19, versão 0.12.0; revisto depois do pacote V4, PRs #31 e #32), item por
item. Cópia dos documentos: pasta do projeto `kv-stage-planos/planos-kalvin.md`.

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

- **A purga do ND já foi feita em 08/12/2026.** O código do ND Matrix 1 nunca foi copiado para o
  repositório: o KV usava o ND como dependência do Cargo (`nord-core`, do fork `kalvinviana/nd-4-`).
  Os commits 13e1d17 e 77cac8e trocaram isso por leitores escritos pelo KV (`nordfile.rs`,
  `kv-biblioteca/src/nord.rs`), conferidos amostra por amostra (1372 amostras do Royal Grand 3D XL).
  O `nordlib.rs` (pasta NORD, backups, programas) veio depois, já sem o ND, e o `ns4p-formato.md`
  saiu dos seus 384 programas. Sobram só **textos e um script** com o nome do ND (lista na seção B).
- O que sobra do plano de purga é **uma decisão sua**: se o KV vai ser distribuído um dia, se precisa
  de uma reescrita "de sala limpa" (escrita por quem nunca viu o ND) e se o histórico do Git precisa
  ser limpo. Para uso pessoal, nada disso é necessário.
- Da Fase 0, o que dava para fazer daqui sem mudar o som foi feito na 0.13.0: tier em cada
  parâmetro, teste que impede preset antigo de quebrar, caminhos `C:\KV` restantes pela `KV_ROOT`,
  README novo e este quadro.
- Quase todo o refino de som (Fase 1) dá para escrever daqui, mas **muda o som**: cada item precisa
  do seu sim e de você ouvir no PC.
- Tudo o que é tela nova (modo STAGE / BOUTIQUE, macros no painel, Mod Matrix, setlist) precisa do
  HISE no PC para testar.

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

## A. Documento mestre

### Seções 1 a 4: arquitetura e tiers

| Item | Situação | Observação |
|---|---|---|
| Um motor só para STAGE e BOUTIQUE | FEITO (motor) / PC (telas) | o motor já é um só (`kv_nord.dll`); os dois modos de tela são trabalho no HISE |
| Botão EDIT / ADVANCED alternando os modos | PC | tela nova no HISE |
| Desenho da tela BOUTIQUE | FEITO (esboço) / FEITO 0.27.0 no HISE | esboço 3 em `layout/boutique-esboco-3/`; na 0.27.0 virou `hise/Scripts/KVBoutique.js`, igual ao esboço (7 abas; o que o motor ainda não faz em cinza); falta conferir no PC |
| Tabela de parâmetros única | FEITO | `engine.rs`; `params.json`, `kv_engine.h` e `KVParams.js` são gerados dela |
| Metadado "tier" em cada parâmetro | FEITO 0.13.0 | `src/param_meta.rs`; sai também no `params.json` |
| Marcar os tiers | FEITO 0.13.0 (primeira marcação) | macros = os 6 destinos do MORPH por camada do synth (OSC CTRL, corte, ressonância, envelope do filtro, LFO, volume); painel = `stage_visible`; EDITAR = `advanced_only`; vagas reservadas = `hidden`. Conta: 24 macros, 415 de palco, 344 avançados, 18 escondidos. Para mudar um, é uma linha em `OVERRIDES` |
| Exemplo FM4 do documento (Algoritmo, Feedback, Key-scale, ratio por operador) | DAQUI + OUVIR | o FM 4 op não tem esses parâmetros separados hoje (só OSC CTRL e o algoritmo do FM-X); criar os parâmetros muda o motor |
| Formato de preset versionado e migrável | FEITO 0.13.0 (parte do motor) / PC (parte do script) | a tabela só cresce no fim; o teste `nomes_antigos_no_mesmo_lugar` falha se um parâmetro antigo mudar de lugar (tabela congelada em `compat/nomes-0.12.0.txt`). Gravar um número de versão dentro do preset é no `KVMotor.js` e precisa ser testado no HISE |
| Regra de ouro: modos diferem só no que mostram | FEITO | o tier é só informação; nada nele muda o som |

### Seção 5: reescrever o que depende do ND

| Item | Situação | Observação |
|---|---|---|
| nordlib.rs / nordfile.rs derivados do ND | FEITO em 08/12 | escritos pelo KV depois de tirar a dependência do ND; ver Resumo |
| tools/render-samples (chama o `ns4` com caminho absoluto) | DECISÃO (apagar) | o script ainda está lá, mas não é mais usado: o motor toca os `.npno` direto do backup. Apagar espera o seu sim |
| docs/ns4p-formato.md | FEITO (é do KV) | foi feito lendo os seus 384 programas, não o ND. Recomendo **manter**: ele já é a especificação neutra do `.ns4p` |
| Tabelas Nord → KV | FEITO (do KV) | `synth_layer_kv`, `fx_block_kv` etc., escritas no KV a partir dos arquivos |
| Especificação neutra em docs/format/ | FEITO 0.19.1 | `docs/format/README.md`, escrita a partir do código do KV |
| Parser modular em src/format/ | DAQUI (mover) | mover o código atual para módulos separados, sem mudar o que ele faz. Para conferir que não mudou nada, o ideal é rodar os dumps nos seus arquivos (PC) |
| kv-nord-extract no lugar do ns4 | NÃO RECOMENDO | o KV não precisa mais extrair amostras: o motor lê os timbres direto do `.ns4b`. Só faz sentido se você quiser usar os Nord em outro programa |
| Validação (dumps, hashes, golden) | PC | precisa dos seus arquivos Nord |
| HISE continua GPL | FEITO | não muda |

### Seção 6: refino de som

Todos os itens abaixo dão para escrever daqui, mas mudam o som. Cada um precisa do seu sim e de
você ouvir no PC antes de juntar (o kv-golden vai acusar a diferença de propósito).

| Item | Situação | Observação |
|---|---|---|
| Phase Dist: anti-alias, ressonante estável, envelope no DCW | DAQUI + OUVIR | a sobreamostragem (0.12.0) já reduz o serrilhado quando ligada |
| Wavetable: interpolação cúbica | DAQUI + OUVIR | crossfade entre frames já existe |
| FM4: nível por operador como macro, nomes DX, golden por algoritmo | DAQUI + OUVIR | o golden por algoritmo foi feito na 0.19.1 (FM-X e FM 4 op) |
| Compensação de atraso entre seções com a sobreamostragem ligada | DAQUI + OUVIR | anotado como pendência no `P0-sobreamostragem.md`; com a sobreamostragem desligada (padrão) o som fica igual |
| Velocity e key-scale por motor | DAQUI + OUVIR | |
| Unison nos motores não-Analog | DAQUI + OUVIR | gasta mais CPU; medir no kv-bench |
| Saída estéreo real (Granular, Ensemble, Vetor) | DAQUI + OUVIR | hoje esses motores saem mono |
| Chorus/Ensemble BBD mais escuro | DAQUI + OUVIR | |
| Reverb por IR de palco (room/hall/plate) de fábrica | DAQUI + OUVIR | o reverb já aceita IR de arquivo; IRs de fábrica gerados pelo motor, como os de gabinete |
| Amp, calor, trafo, fita: ganho e folga | DAQUI + OUVIR | |
| Órgão: clique, percussão, vibrato/chorus, Leslie, vazamento, drive | FEITO (todos existem) / DAQUI + OUVIR (refino) | |
| Piano: camadas de força, solturas, pedal e ressonância | FEITO no motor / PC (amostras) | soltura gravada, ruído do pedal e ressonância das cordas existem; o refino depende das suas amostras |
| Ganho geral, bloqueio de DC, saturação final sem clipping | DAQUI + OUVIR | |
| Granular, Físico, Aditivo, PPG, Vetor, LA, iPD, DCO, FM2, Ring/AM, Ensemble (6.2) | DAQUI + OUVIR | um por PR, cada um com golden, kv-aliasing e kv-bench |

### Seções 7 e 8: o que é "pronto" para STAGE e BOUTIQUE

| Item | Situação | Observação |
|---|---|---|
| Programa carrega em menos de 1 s, sem corte de cauda | PC | medir no seu PC |
| Sem estalo, sem alocação no áudio | FEITO em boa parte / DAQUI (testes) | wavetables e granular já não geram na thread de áudio (0.12.0); dá para escrever um teste que conta alocações |
| 6–8 macros por motor com unidades reais | FEITO (lista) / PC (painel) | os macros agora estão marcados; mostrar no painel é HISE |
| MORPH 3x6 | FEITO no motor (roda, aftertouch, pedal x 6 destinos) / PC (painel central) | hoje fica na página MORPH / ARPEJO do EDITAR |
| Programas, favoritos, busca | FEITO (0.6.0 e 0.12.0) | |
| Setlist | PC | tela nova |
| Perfil de CPU (sobreamostragem) por programa | FEITO em parte | `OversampleMode` é um parâmetro, então já vai junto no programa; conferir no PC |
| Nenhum parâmetro escondido muda o som entre sessões | FEITO em parte | os ajustes do SETTINGS (MIDI, microfone) ficam fora do preset; o resto vai no preset |
| BOUTIQUE: Mod Matrix, LFOs e envelopes múltiplos, 2 filtros, editor de wavetable, cadeia de efeitos editável, osciloscópio, Undo/Redo, A/B, MIDI learn, MPE, Scala, 100–200 presets | PC (telas) + DAQUI + OUVIR (motor) | nada disso existe hoje (conferido: nenhum Undo, MIDI learn, MPE ou Scala no código). É a parte maior do plano |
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
| Dividir synth_engines.rs | NÃO RECOMENDO agora (o próprio documento diz "só no fim") |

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
| Big-bang do KVMotor.js | NÃO RECOMENDO | o documento concorda |

### Seção 12: portões de qualidade

| Item | Situação |
|---|---|
| kv-golden sempre verde | FEITO (rodado nesta versão: 159/159) |
| Aliasing e CPU por motor | FEITO em parte (kv-aliasing, kv-bench) |
| `guard::run` na fronteira com o HISE | FEITO (`lib.rs`) |
| Fuzz | FEITO 0.19.1 (`src/fuzz_leitores.rs`; achou e corrigiu um pedido de 8,7 GB num `.npno` estragado) |
| Preset nunca quebra | FEITO 0.13.0 (teste da tabela congelada) |
| Versão Rust e HISE iguais | FEITO (teste em `versao.rs`) |
| Zero código ND | FEITO (código) / DECISÃO (textos e histórico, seção B) |

### Seção 13: fases

| Fase | Situação |
|---|---|
| 0.1 tier na tabela | FEITO 0.13.0 |
| 0.2 marcar tiers | FEITO 0.13.0 (primeira marcação, para você revisar quando houver a tela) |
| 0.3 kv-golden idêntico | FEITO (159/159) |
| 0.4 preset versionado + teste de migração | FEITO 0.13.0 no motor; número de versão dentro do preset = PC |
| 0.5 extrair só o KVCore.js | DAQUI + PC (testar) |
| 0.6 reescrever a camada Nord | FEITO em 08/12 / DECISÃO (sala limpa) |
| 0.7 README atualizado | FEITO 0.13.0 |
| 0.8 decidir a licença | DECISÃO |
| Fase 1 (som) | DAQUI + OUVIR, item por item |
| Fase 2 (palco) | PC, com partes de motor DAQUI |
| Fase 3 e 4 (BOUTIQUE) | PC + DAQUI + OUVIR; o documento pede para não começar antes da Fase 2 |
| Fase 5 (limpeza final) | mistura: dividir arquivos é DAQUI; renomear componentes é PC; licença é DECISÃO |

## B. Plano de purga do ND

| Item | Situação | Observação |
|---|---|---|
| 2.1 remover nordlib.rs, nordfile.rs | NÃO RECOMENDO | já são do KV (ver Resumo); apagar tiraria a leitura dos arquivos Nord |
| 2.2 remover render_all.sh e chamadas ao ns4 | DECISÃO | o único lugar que chama o `ns4` é `tools/render-samples/render_all.sh`, que não é mais usado |
| 2.3 remover ns4p-formato.md | NÃO RECOMENDO | foi feito dos seus arquivos; "ns4" nele e no `KVMotor.js` quer dizer Nord Stage 4, não o programa do ND |
| 2.4 tirar menções ao ND Matrix 1, nd-4-, PolyForm | FEITO 0.13.0 no README (fica só uma nota de histórico) / DECISÃO no resto | sobram: `docs/decisoes.md` (linha da base do projeto), `SampleMaps/RoyalGrand.sfz` e `.xml` (o piano de teste do começo, gravado com o motor do ND; as amostras estão no seu PC), o comentário do `kv_piano.h` ("o motor de piano do ND"; o nó em si chama a `kv_nord.dll`, que é do KV, e está registrado no `AdditionalSourceCode/nodes/factory.cpp` do pacote V4, então **não** deve ser apagado) e `tools/render-samples` |
| 2.5 auditoria das palavras nd-4, ND Matrix, ns4, PolyForm | FEITO (esta lista) | |
| 2.6 histórico do Git limpo (ramo órfão ou repositório novo) | DECISÃO | o histórico tem o `Cargo.toml` antigo que apontava para o fork, mas nenhum arquivo de código do ND. Só importa se o repositório for publicado |
| Endereços do `.ns3f` conferidos com o ns3-program-viewer | DECISÃO | `nordlib.rs` diz "só consultado"; se for distribuir, vale ver a licença desse projeto |
| 3 nova arquitetura kv-nord-format / kv-nord-extract | DAQUI (só mover) / NÃO RECOMENDO (extract) | separar os leitores atuais numa biblioteca própria dá para fazer daqui; o extract não é necessário (ver seção A.5) |
| 3 sem panic, limites em todo campo, CRC32 do ZIP | FEITO 0.19.1 | pente fino pelos testes com arquivos estragados; o CRC é conferido pelo `kv-nord-info` (abrir um timbre não confere, para não ficar mais lento) |
| 4 validação: dumps JSON, SHA-256 das amostras, SampleMaps | PC | precisa dos seus arquivos Nord |
| 4.8 testes com arquivos cortados e corrompidos (fuzz) | FEITO 0.19.1 | |
| 5 detecção de versão, extração incremental, cache, CLI scan/dump/verify | DAQUI | o `kv-nord-info` já faz parte do "dump" |
| 6.14 limpar histórico | DECISÃO | |
| 7 licença depende só do HISE | DECISÃO | depende do ponto acima e da sala limpa |

## Espera o seu sim

1. **Apagar sobras do ND**: `tools/render-samples/` e os mapas de teste `hise/SampleMaps/RoyalGrand.*`
   (gravados com o motor do ND), e corrigir o comentário do `kv_piano.h`. Confira antes se o projeto
   do HISE no seu PC ainda usa o `RoyalGrand`.
2. **Sala limpa**: só se for distribuir. Reescrever os leitores Nord por alguém que nunca viu o ND.
3. **Histórico do Git**: limpar (ramo órfão ou repositório novo) só se for publicar.
4. **Licença** (Fase 0.8).
5. **Mudanças de som** da Fase 1: escolha por onde começar. Sugestão do documento: Wavetable,
   FM4, Phase Dist, Ensemble, DCO e a compensação de atraso entre seções.
