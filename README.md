# KV Stage

Instrumento de palco (piano, órgão e synth) feito no [HISE](https://hise.dev), inspirado no OD Stage,
que lê direto a sua biblioteca do Nord Stage 4, e também programas do Stage 3, Electro 6, Piano 4/5, Grand 2 e Wave 2. Uso pessoal.

**Versão atual: 0.65.1** (30/12/2026). O que mudou em cada versão está no [CHANGELOG.md](CHANGELOG.md).
A tela SETTINGS do programa mostra a versão e o build do motor que está rodando. As decisões de cada
parte estão em [`docs/decisoes.md`](docs/decisoes.md) e o andamento do plano mestre (STAGE e BOUTIQUE no
mesmo motor) em [`docs/plano-mestre-status.md`](docs/plano-mestre-status.md). O andamento da auditoria
técnica (o que foi achado, medido, corrigido e o que falta) está no
[relatório da auditoria](docs/relatorio-auditoria.md). O que ainda falta fazer (no PC, nas suas decisões e
no repositório) está em [`docs/pendencias.md`](docs/pendencias.md).

## Como funciona

- **Interface:** scripts do HISE (`hise/Scripts/`, um arquivo por assunto; mapa em [`docs/arquitetura-audio.md`](docs/arquitetura-audio.md#onde-está-cada-parte-do-código)). O projeto de verdade fica no PC,
  em `C:\KV\KVStage`; o repositório guarda uma cópia.
- **Som:** motor próprio em Rust (`tools/kv-nord`), que vira a `kv_nord.dll` usada pelo HISE.
  Faz piano, pianos elétricos (Rhodes, Suitcase, Wurlitzer, CP-70, CP-80 e Pianet T), pianos eletrônicos
  (RMI Electra-Piano, Yamaha CP-30 e Roland EP-30), Clavinet, órgão (B3, Vox,
  Farfisa e dois de tubos, com Leslie), synth, efeitos, IRs, vocoder e leitura dos programas e amostras
  do Nord. Rhodes, Wurlitzer e Clavinet têm escolha de ano / modelo
  ([`docs/pianos-variantes.md`](docs/pianos-variantes.md)).
- **Synth, 23 motores:** ANALOG, WAVETABLE, FM 2 OP, FM-X (8 operadores, abre patches de DX7), PHASE DIST,
  ADITIVO, GRANULAR, FÍSICO, FM 4 OP, RING/AM, DCO, PPG, VETOR, LA, iPD, ENSEMBLE, FORMANTES, BANCO DE
  FILTROS, ACOPLADOS, RUÍDO, RESSÍNTESE ([`docs/ressintese.md`](docs/ressintese.md)), VCO SUB (serra, pulso
  e sub de 1 ou 2 oitavas, no estilo do SH-101 da Roland) e VPM (fase variável
  com modelador, no estilo do MOD-7 do Korg Kronos). Todos
  estão explicados em [`docs/motores.md`](docs/motores.md).
- **Programas de fábrica:** 200, nos bancos K1 a K20 da tela PROGRAM, para tocar todos os módulos. Seis bancos juntam motores,
  com um para cada década, dos anos 80 a 2026 ([`docs/programas-de-fabrica.md`](docs/programas-de-fabrica.md)).
- **Telas:** STAGE (o painel de tocar), EDITAR (ajustes finos de cada seção, com as escolhas em visor preto e o
  valor embaixo de cada knob) e BOUTIQUE (todos os ajustes
  do motor, em 7 abas; abre pelo botão ABRIR BOUTIQUE no rodapé do EDITAR).
  As luzes dos faders do STAGE e os visores da BOUTIQUE se movem com o som; só a tela aberta anima.
- **Tamanho da janela:** arraste o canto de baixo à direita (três riscos). O STAGE cresce por inteiro, com
  a mesma proporção; a BOUTIQUE redistribui os blocos conforme a largura e a altura. Ao maximizar, a tela
  cresce até caber e fica no centro. A borda normal da janela não dá para puxar (limite do HISE).
- **Volume:** em SETTINGS, o VOLUME DA SAIDA sobe todos os programas por igual (0 a +12 dB, nasce em +6), sem
  mexer no equilíbrio entre eles. O nível de cada motor está em [`docs/volume-motores.md`](docs/volume-motores.md).
- **Seu teclado:** em SETTINGS, SEU TECLADO escolhe a curva de força do modelo que você usa (48 teclados, mais dois
  ajustes para quem não achar o seu). No Padrao a força passa como o teclado manda
  ([`docs/curvas-de-forca.md`](docs/curvas-de-forca.md)).
- **Realismo:** em SETTINGS, o REALISMO (Desligado, Médio, Cheio; nasce Cheio) dá corpo, estéreo e variação entre
  as notas em todos os motores e usa mais CPU. Com ele ligado, os pianos da Nord tocam a gravação certa para cada
  força, e o Clavinet também toca a gravação ([`docs/realismo.md`](docs/realismo.md)).
- **Parâmetros:** 1771, listados em `tools/kv-nord/params.json`, cada um com o seu tier (macro do palco,
  painel do palco, só na edição fina ou escondido). A tabela só cresce no fim, para os presets antigos
  abrirem igual (um teste confere; regras em
  [`docs/compatibilidade-presets.md`](docs/compatibilidade-presets.md)).
- **Pasta do KV:** `C:\KV`. Para usar outra, defina a variável de ambiente `KV_ROOT` (motor, módulo do
  HISE e ferramentas usam ela; no script é a constante `KV_ROOT` do topo do `KVMotor.js`).
- **Manutenção a cada 5 PRs:** uma rodada automática procura sobras, código sem uso, perda de CPU e documentos
  velhos, sem mudar o som, e abre um PR ([`docs/manutencao.md`](docs/manutencao.md)).
  Na última (28/12/2026, 0.58.0) a CPU do cenário mais pesado ficou quase igual à da 0.39.0 (+0,8%): 46% menos que na 0.29.0 com o
  REALISMO desligado, e 39% menos com ele no Cheio.
- **QA:** o que cobre testes, revisão, análise estática, regressão e CI/CD, e o que barra um PR, está em
  [`docs/qa.md`](docs/qa.md). Os alertas de segurança do GitHub (CodeQL) também são explicados lá.
- **Compilação automática:** o GitHub Actions "Ferramentas KV (Windows)" testa cada PR e, a cada mudança
  no main, publica a `kv_nord.dll` e as ferramentas no ramo `builds`. O `.exe` do KV Stage é gerado no
  HISE, no PC.

## Estado atual

Pronto:

- [x] Piano, pianos elétricos, Clavinet, órgão e synth em 4 colunas (SYN A a D), com efeitos em tempo real
- [x] Leitura direta da pasta NORD (programas, backups, amostras), sem converter
- [x] Programas com STORE / SAVE PROG / LOAD, listas com busca e favoritos, marcas de alteração (*)
- [x] Cada programa guarda a versão que o gravou e avisa se for mais nova que a instalada (0.18.8)
- [x] Arpejador e MORPH (roda, aftertouch e pedal)
- [x] Som com o ASIO da UR22, proteção de pico no master e motor dividido entre os núcleos do processador
- [x] SOBREAMOSTRAGEM (desligada, econômica e máxima), que troca tocando sem estalo
- [x] Um comando só para atualizar, compilar, testar e conferir o PC (`build/Atualizar-Tudo.ps1`)
- [x] Botões inteiros no EDITAR, tela que acompanha o maximizar e botões de texto legíveis (0.36.1, conferido no PC em 23/12)
- [x] Abrir direto nas configurações, com o PC já otimizado e a lista do que pesa (0.37.0, conferido no PC em 23/12)
- [x] BOUTIQUE com cada fileira de blocos no seu lugar (0.38.1) e trocas de tela inteiras, sem pedaços da anterior (0.38.4), conferidas no PC em 23/12
- [x] Trocar de programa e de timbre no painel com o piano, as amostras e os ajustes certos, sem importar a pasta de novo (0.36.3, informado pelo Kalvin em 28/12)
- [x] Listas das telas pretas, botões do SETTINGS, PROGRAM 1 no primeiro clique e nada do STAGE por cima das janelas (0.38.2 a 0.38.5, informado pelo Kalvin em 28/12)

Pronto no código, falta ouvir ou conferir no PC com o `.exe` novo:

- [ ] Programas do Electro 6, Piano 4/5, Grand 2 e Wave 2 com volumes, efeitos e órgão do próprio arquivo (0.63.0 e 0.63.1; timbres conferidos no PC em 29/12, falta ouvir; [`docs/format/outros-nord.md`](docs/format/outros-nord.md)); precisa reler a pasta NORD
- [ ] EDITAR do piano de cauda e do armário calculados com página própria, e troca da pasta de IR nos pianos novos (0.65.1)
- [ ] 200 programas de fábrica nos bancos K1 a K20: todos os módulos, junções de motores e um banco por década, dos anos 80 a 2026 (0.65.0; [`docs/programas-de-fabrica.md`](docs/programas-de-fabrica.md))
- [ ] Lista do visor (programas, pianos, synth e órgão) fechando ao abrir o EDITAR, o SETTINGS ou a BOUTIQUE (0.64.1)
- [ ] EDITAR com seletores em visor preto, lista ao clicar no meio e régua MUTE no Clavinet (0.62.0)
- [ ] Instrumento SH-101 no synth (motor VCO SUB) e os sons 101 Sub Bass, 101 Saw Lead, 101 PWM Sweep e 101 LFO Gate (0.59.0); precisa recompilar o nó
- [ ] Clavinet e B3 ajustados por gravações reais, com o REALISMO ligado (0.64.0)
- [ ] FM-X com formas espectrais e os algoritmos 41 a 88 (0.61.0); precisa recompilar o nó
- [ ] Pianos calculados: Pianet T (0.41.0), cauda e armário (0.44.0 a 0.49.0), RMI, CP-30 e EP-30 (0.55.0); precisa recompilar o nó
- [ ] Moogs novos, sons de fábrica por synth e IMPORTAR / EXPORTAR SONS, também em `.syx` (0.42.0, 0.56.0 e 0.57.0); qualidade FIEL e TOLERÂNCIA DAS VOZES (0.46.0 e 0.47.0); precisa recompilar o nó
- [ ] Abafadores, sostenuto e una corda como nos instrumentos (0.40.0); precisa recompilar o nó
- [ ] Órgão com as camadas A e B juntas e o volume igual de nota para nota (0.61.3)
- [ ] Gerar o `KVStage.exe` com os scripts divididos em vários arquivos e abrir o EDITAR, a BOUTIQUE e o SETTINGS (nada muda nas telas)
- [ ] Trocar o piano calculado de CAUDA para ARMARIO depois de uns segundos sem tocar, sem o som falhar (0.61.5)
- [ ] PANIC com o pedal no fundo calando todos os pianos, e o KB HOLD do arpejo começando um acorde novo depois de repetir notas com o pedal (0.61.4)
- [ ] CP-70 e CP-80 sem degrau de volume do fraco ao forte, e a corda, a FLAUTA e o METAL do motor FÍSICO (0.61.1)
- [ ] Motor VPM (estilo MOD-7 do Kronos) e os sons VPM Bell, VPM Fold Bass e VPM Ring Lead (0.60.0); precisa recompilar o nó
- [ ] Abrir um SFZ ou Decent Sampler com round robin e ouvir as gravações se revezando, a subida e a soltura do arquivo (0.38.0)
- [ ] Trocar de piano tocando sem o som sumir, e IMPORTAR TUDO, STORE e SAVE PROG gravando de verdade (0.36.2)
- [ ] MONO e GRAVE MONO no master, para PA ou mesa de um cabo só (0.36.0); precisa recompilar o nó
- [ ] Recursos de arpejo do Nord e dos VSTs: 32 passos, vagas, suingue, deslize, escala, gravar tocando (0.34.0); precisa recompilar o nó
- [ ] Editor de arpejo em passos, que também lê o arpejo dos programas do Stage 4 (0.33.0); precisa recompilar o nó
- [ ] Arpejador no motor FM-X (0.32.5)
- [ ] REALISMO em todos os motores, com o Rhodes, o Wurlitzer, o Clavinet e os órgãos refeitos (0.32.0)
- [ ] VOLUME DA SAIDA em +6 dB (0.31.0)
- [ ] Telas sem textos colados e BOUTIQUE que se ajusta à janela (0.29.0)
- [ ] Ano / modelo dos Rhodes, Wurlitzer e Clavinet (0.28.0)
- [ ] Tela Boutique (0.27.0); o que o motor ainda não faz aparece em cinza, "EM DESENVOLVIMENTO"
- [ ] Refino de som do ANALOG, DCO, ENSEMBLE, PHASE DIST, WAVETABLE, PPG e VETOR, e ajustes por operador
  do FM 4 OP (0.22.0 a 0.26.0)
- [ ] Motores FORMANTES, BANCO DE FILTROS, ACOPLADOS, RUÍDO e RESSÍNTESE (0.20.0 e 0.21.0)
- [ ] Tocar com a UR22 ocupada por outro programa, pelo Windows Audio, sem aviso preso na abertura (0.32.3)
- [ ] O X fecha o programa mesmo com o áudio parado (vale depois de atualizar o PC e exportar o `.exe`)

Em aberto:

- [ ] Mais adiante: comparar os motores com VSTs externos no PC (tarefa 117)

As pendências da auditoria estão nas seções 8 e 9 do [relatório da auditoria](docs/relatorio-auditoria.md) e o
que se sabe que não está perfeito no motor em [`docs/limites-conhecidos.md`](docs/limites-conhecidos.md).

<!-- pendencias:inicio -->

**O que falta (gerado da planilha):**

74 tarefas pendentes (69 no PC, 5 esperando decisão sua, 0 no repositório). Lista completa em [`docs/pendencias.md`](docs/pendencias.md); a fonte é a planilha [`docs/tarefas/KV-Stage-Tarefas.xlsx`](docs/tarefas/KV-Stage-Tarefas.xlsx). Da auditoria técnica, 33 itens estão em aberto ([relatório](docs/relatorio-auditoria.md)). Este trecho é gerado por `tools/tarefas/gerar.py`.

Prioridade alta:

- Oversampling nas saturações (guia 0.6.1): medir serrilhado e pôr 2x a 4x (ou ADAA) só onde serrilha (Testar no PC)
- Medir CPU no PC com o synth ativo: 12 vozes, buffer 128 e 256, CPU do HISE + LatencyMon + HWiNFO64 por 10-15 min (Em andamento)
- Fase 3: matriz de CPU no PC (buffers 64-512, 44,1/48 kHz, 1-16 vozes, camadas, vocoder, troca de preset), 10-15 min cada (Em andamento)
- Tocar o synth no teclado para confirmar que não está mudo (Testar no PC)
- Tocar as 4 camadas do synth (A, B, C, D) no teclado (Testar no PC)
- Fase 4: revisar wavetable (mipmaps, troca de quadro), FM, PD, granular e aditivo, com ficha por algoritmo (Testar no PC)
- Ouvir o FM 4 op por operador, PHASE DIST, ENSEMBLE, DCO e ANALOG novos (mudam o som) (Testar no PC)
- Ouvir o REALISMO em todos os motores e dizer quais ainda soam magros ou sintéticos (Aguardando você)
- Revisão de todos os motores: tocar o CP-70 e o CP-80 do fraco ao forte (sem degrau de volume), e no synth a corda dedilhada do FÍSICO e o ACOPLADOS repetindo a mesma nota (Testar no PC)
- Ouvir o VOLUME DA SAIDA em +6 dB (SETTINGS) e escolher o valor (Testar no PC)
- Importar de novo a pasta NORD (SETTINGS > IMPORTAR TUDO) e conferir se os programas dos bancos N abrem; gravar um com o STORE (Testar no PC)
- Atualização do PC: o HISE parava ao preparar o KVStage.exe (script do importar .syx do EDITAR). Rodar o Atualizar-Tudo de novo (Testar no PC)
- PANIC com o pedal no fundo: tem de calar qualquer piano na hora. KB HOLD do arpejo: depois de repetir notas com o pedal, um acorde novo troca o antigo (Testar no PC)
- Trocar o piano calculado de CAUDA para ARMARIO depois de uns segundos sem tocar: o som não pode falhar (Testar no PC)
- Código dividido em arquivos por assunto: gerar o KVStage.exe com o Atualizar-Tudo e abrir o programa, o EDITAR, a BOUTIQUE e o SETTINGS (Testar no PC)
- Lista do visor aberta por cima do EDITAR: abrir a lista do piano, do synth, do órgão e da tela principal e tocar em EDITAR, SETTINGS e BOUTIQUE; a lista tem de fechar (Testar no PC)
- Programas de fábrica (bancos K1 a K20): gerar o KVStage.exe, abrir os bancos pela seta e pela lista, ouvir e dizer quais ficam, quais mudam e quais saem (Testar no PC)

<!-- pendencias:fim -->

## Atualizar o PC

**Um comando só faz tudo.** Feche o HISE e o KV Stage, ligue o carregador e rode no PowerShell:

```powershell
cd C:\KV\kv-stage; git pull --ff-only origin main; if ($?) { powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-Tudo.ps1 }
```

Ele pergunta tudo no começo e depois trabalha sozinho: atualiza o motor, os scripts, as imagens e as ferramentas,
compila o nó, gera o `KVStage.exe`, abre o programa para ver se o motor carrega, otimiza o Windows, testa som e CPU,
confere tudo e deixa o KV Stage aberto. O que já está em dia ele pula. Se algo falha, ele para e diz o que fazer; rode
o mesmo comando para continuar de onde parou. Se o motor ganhou parâmetros, ele também completa o projeto do HISE, que
senão recusa gerar o `.exe` ("Missing parameter"). O resumo fica em `C:\KV\testes\atualizar-tudo.txt`.

Para só ver se ficou algo pendente, sem mudar nada, ponha `-SoVer` no fim:

```powershell
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-Tudo.ps1 -SoVer
```

| Opção | O que faz |
|---|---|
| `-SoVer` | só mostra o que está em dia e o que falta |
| `-Rapido` | teste mais curto |
| `-SemTestar` | não testa som e CPU |
| `-SemPerguntar` | não pergunta nada; fecha os navegadores na hora de medir |
| `-Refazer` | refaz tudo, mesmo o que já está em dia |
| `-NaoAbrir` | não deixa o KV Stage aberto no fim |

O resto desta seção explica cada passo, para fazer à mão se o comando parar em algum.

O KV Stage tem três peças, e as três precisam ser da mesma versão:

| Peça | O que é | Como atualiza |
|---|---|---|
| `kv_nord.dll` e scripts | o motor e as telas | `Atualizar-KV.ps1` (passo 1) |
| Nó do HISE | a ligação entre o HISE e o motor | compilar no HISE (passo 2) |
| `KVStage.exe` | o programa de tocar | exportar no HISE (passo 3) |

**Se a tabela de parâmetros cresceu e o nó ou o `.exe` continuam antigos, o KV Stage fica sem som.** O
[CHANGELOG](CHANGELOG.md) diz "recompilar o nó do HISE" nas versões em que isso é preciso. Na dúvida,
faça os três passos.

### 1. Motor e scripts

O comando único lá de cima já faz este passo. Para fazer só este (sem compilar o nó nem gerar o `.exe`), feche o HISE e o KV Stage e rode no PowerShell:

```powershell
cd C:\KV\kv-stage; git pull --ff-only origin main; if ($?) { powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-KV.ps1 }
```

O atualizador guarda uma cópia do que existe em `C:\KV\backup`, baixa a `kv_nord.dll` do ramo `builds`
(a versão AVX2, mais rápida, quando o processador tem AVX2; `-SemAvx2` usa a comum),
copia os scripts e as imagens para `C:\KV\KVStage` e baixa as ferramentas para `C:\KV\ferramentas`. Se o GitHub ainda
estiver gerando a dll desta versão, ele espera antes de trocar qualquer coisa. Se nada mudou desde o
último backup, não cria outro. Ele também corrige doze arquivos do HISE em `C:\KV\hise410`, para o X fechar o programa sem áudio e para o
programa abrir com som quando o driver está ocupado, a tela acompanhar o maximizar e cada tela aparecer inteira ao trocar e as janelas ficarem sempre na frente (`build/Corrigir-HISE.ps1`; `-Desfazer` volta como era). Ele não compila o nó nem gera o `.exe`.

### 2. Nó do HISE

O atualizador copia também o código do nó (`kv_engine.h`) e a versão do projeto (`project_info.xml`), e no fim diz
se o nó compilado é mais velho que o código. Se for, no HISE abra o projeto `C:\KV\KVStage` e use
**Export > Compile DSP networks as dll**. Quando terminar, salve, **feche e abra o HISE de novo**: sem isso, o
passo 3 para com "Missing parameter".

### 3. Programa (`.exe`)

No HISE, use **Export > Export as Standalone Application** (64 bit). O programa sai em
`C:\KV\KVStage\Binaries\Compiled\App\KVStage.exe`. Mudança nos scripts também só chega ao `.exe` assim.

### 4. Conferir

Abra o `KVStage.exe`, toque uma nota e veja a versão no SETTINGS. Quando o programa e o motor não batem,
ele diz qual dos dois está velho.

## Arrumar o PC

O mapa de `C:\KV` e do repositório está em [`docs/organizacao.md`](docs/organizacao.md). Este comando mostra o que é
sobra (backups automáticos velhos, registros, cópias antigas; as cópias `backup\antes-*` ficam); com `-Aplicar` ele move tudo para `C:\KV\arquivo`, sem apagar
nada, e com `-Desfazer` põe de volta:

```powershell
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Organizar-PC.ps1
```

## Testar o PC

Depois de atualizar, feche o navegador e o HISE e rode no PowerShell. Leva uns 9 minutos
(`-Rapido` leva menos):

```powershell
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Testar-KV.ps1
```

Para ele mesmo limpar o PC antes de medir, use `-Limpar`: ele pergunta e fecha navegadores, Teams,
Discord, Spotify, WhatsApp, Steam, OneDrive, Dropbox e Zoom (o HISE e o KV Stage você fecha, porque podem
ter algo sem salvar), liga o plano "Alto desempenho" e espera 20 s. Fechar o navegador fecha também a
conversa com o Claude; o teste continua sozinho e o relatório fica salvo:

```powershell
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Testar-KV.ps1 -Limpar
```

Ele confere se o som deste PC é igual, bit a bit, ao som oficial que o GitHub publica, mede a CPU de
cada cenário e compara com a rodada anterior, roda o motor completo (grava 4 WAV para ouvir), lê o
`diag.txt` do KV Stage e avisa se o `.exe` está mais velho que os scripts. Cada item sai como OK,
ATENCAO ou FALHOU, com o que fazer, e tudo fica em `C:\KV\testes\relatorio.txt`
(`notepad C:\KV\testes\relatorio.txt` abre). Ele também avisa se o Windows Update está
trabalhando ou se o notebook está na bateria. Sem `-Limpar`, ele não muda nada no KV Stage nem no Windows.

**Calor, velocidade e ventoinha.** O teste anota a temperatura a cada 2 segundos e a velocidade real do processador em cada
cenário. No fim, avisa se o PC esquentou a ponto de ficar mais lento, e separa o que subiu pelo calor do que subiu pelo programa.
A temperatura vem do Windows, sem instalar nada. A ventoinha o Windows não mostra neste notebook: ela só aparece com o
[HWiNFO64](https://www.hwinfo.com/) aberto (Sensors > Configure > HWiNFO Gadget > Report value in Gadget na linha da ventoinha) ou com o
LibreHardwareMonitor, e só se eles conseguirem ler a do seu modelo. Para ver ao vivo, sem teste:

```powershell
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Sensores-KV.ps1
```

### SIMD (vozes juntas)

**O que é.** SIMD é o processador fazer a mesma conta em vários números de uma vez: 4 em qualquer PC de 64 bits
(SSE2) e 8 nos que têm AVX2, como o i7-8550U do PC de palco. As notas do synth não dependem umas das outras, então
o motor calcula 4 ou 8 juntas. Nos efeitos não há notas para juntar, mas alguns repetem a mesma conta: os dois
canais, as bandas do VOCODER, as linhas do REVERB.

**Situação.** Ligado no motor desde a 0.30.0, sem nada para configurar: ele vê o processador e escolhe 4 ou 8. O
`diag.txt` diz qual está em uso (`simd: 8 vozes do synth por vez`). No PC de palco (22/12, com o Chrome aberto), 12 notas gastam de 29% a 79% menos conforme o motor, e o caso "tudo ligado" caiu de 78% para 33% de um núcleo na DESLIGADA e de 146% para 52% na MÁXIMA.

**O som.** Igual, bit a bit, ao de uma nota por vez: as 1766 assinaturas do `kv-golden hashes` não mudaram, e os 2058
casos do `kv-golden simd` (686 cenários nos 3 modos da SOBREAMOSTRAGEM) saem iguais. A revisão de 22/12 achou
dois casos que escapavam, corrigidos na 0.32.4: o ENSEMBLE logo depois do SPIN e notas roubadas com o REALISMO.
O `kv-golden trocas` agora muda parâmetros, efeitos e motores ao acaso com notas soando e confere o som.

**O que ele cobre.** Os 23 motores do synth, todas as ondas e filtros, nos 3 modos da SOBREAMOSTRAGEM, e os efeitos
da tabela abaixo. O GRANULAR, o FÍSICO, o VCO SUB e o VPM entram no grupo, mas a conta própria do motor é feita
uma nota de cada vez. Uma nota sozinha, o arpejo (menos no FM-X) e as amostras Nord no synth seguem uma por vez. O piano e o órgão não
usam.

**Como medir no PC** (uns 5 minutos, depois do `Atualizar-KV.ps1` e com o navegador fechado):

```powershell
C:\KV\ferramentas\avx2\kv-bench.exe simd
```

| Comando | O que faz |
|---|---|
| `kv-bench simd` | compara tempo e som com 1, 4 e 8 por vez; mostra a margem de cada linha e a velocidade do processador |
| `kv-bench simd motores` (ou `vozes`, `tudo`, `efeitos`) | só uma parte |
| `kv-golden simd` | confere o som bit a bit em todos os cenários |
| `kv-golden trocas 200` | sorteia 200 histórias com tudo mudando enquanto as notas soam; se uma falha, mostra só o que causa o erro |
| `kv-golden sujeira 150` | abre cada programa depois de outro e confere se soa como num motor novo |
| `KV_SIMD=0` | variável de ambiente que desliga o SIMD, no KV Stage e nas ferramentas (4 e 8 escolhem quantas por vez) |
| `KV_SIMD_RAPIDO=1` | seno e exponencial por aproximação: ajuda o FM-X, mas muda o som em até -120 dBFS nos motores. Desligado |

**Resultado no PC de palco (22/12/2026, 0.34.2, com o Chrome aberto).** Em % de um núcleo, com 12 notas. O navegador aberto
aumenta os números, então vale a proporção:

| Cenário | 1 por vez | 4 por vez | 8 por vez |
|---|---|---|---|
| só o synth A-D e os efeitos, desligada | 69,25 | 30,75 (-56%) | 24,96 (-64%) |
| piano, órgão, synth A-D e efeitos, desligada | 78,01 | 37,37 (-52%) | 32,95 (-58%) |
| só o synth A-D e os efeitos, econômica | 83,05 | 38,33 (-54%) | 31,18 (-62%) |
| piano, órgão, synth A-D e efeitos, econômica | 99,20 | 44,89 (-55%) | 38,87 (-61%) |
| só o synth A-D e os efeitos, máxima | 136,39 | 51,13 (-63%) | 41,54 (-70%) |
| piano, órgão, synth A-D e efeitos, máxima | 145,77 | 58,13 (-60%) | 51,54 (-65%) |

O motor que menos ganha é o BANCO DE FILTROS (29% a 46% menos). As tabelas completas do PC estão em
[`docs/simd-vozes.md`](docs/simd-vozes.md).

**Resultado na nuvem (22/12/2026).** Em % de um núcleo, com 12 notas, a 48 kHz. Os números variam entre
rodadas e o processador é outro, então vale a proporção.

Tudo ligado (4 camadas do synth com unison máximo, todos os efeitos, RIG e FITA):

| Cenário | Uma por vez (até a 0.29.0) | 4 por vez | 8 por vez |
|---|---|---|---|
| só o synth A-D e os efeitos, desligada | 55,37 | 22,02 (-60%) | 18,51 (-67%) |
| piano, órgão, synth A-D e efeitos, desligada | 61,00 | 26,68 (-56%) | 23,28 (-62%) |
| só o synth A-D e os efeitos, econômica | 66,18 | 26,74 (-60%) | 22,27 (-66%) |
| piano, órgão, synth A-D e efeitos, econômica | 70,44 | 31,83 (-55%) | 27,05 (-62%) |
| só o synth A-D e os efeitos, máxima | 93,85 | 36,49 (-61%) | 28,95 (-69%) |
| piano, órgão, synth A-D e efeitos, máxima | 99,76 | 41,67 (-58%) | 34,23 (-66%) |

Cada motor do synth, de uma nota por vez para 8:

| Motor | DESLIGADA | ECONÔMICA | MÁXIMA |
|---|---|---|---|
| ANALOG | 11,11 → 2,62 (-76%) | 13,66 → 3,44 (-75%) | 18,62 → 4,91 (-74%) |
| WAVETABLE | 10,97 → 3,78 (-66%) | 13,40 → 4,76 (-64%) | 15,45 → 5,38 (-65%) |
| FM 2 op | 11,17 → 3,66 (-67%) | 15,60 → 5,44 (-65%) | 19,93 → 7,48 (-62%) |
| FM-X | 13,24 → 6,95 (-48%) | 25,56 → 12,35 (-52%) | 25,21 → 12,37 (-51%) |
| PHASE DIST | 11,76 → 3,38 (-71%) | 15,30 → 4,96 (-68%) | 19,79 → 6,48 (-67%) |
| ADITIVO | 18,38 → 5,17 (-72%) | 20,74 → 6,02 (-71%) | 22,91 → 6,72 (-71%) |
| GRANULAR | 11,40 → 4,16 (-64%) | 13,76 → 5,01 (-64%) | 16,28 → 5,78 (-64%) |
| FÍSICO | 11,12 → 3,67 (-67%) | 13,54 → 4,48 (-67%) | 15,63 → 5,11 (-67%) |
| FM 4 op | 18,01 → 5,28 (-71%) | 26,39 → 8,58 (-67%) | 40,15 → 13,57 (-66%) |
| RING/AM | 11,09 → 3,50 (-68%) | 14,78 → 5,23 (-65%) | 19,44 → 7,03 (-64%) |
| DCO | 11,42 → 3,01 (-74%) | 15,13 → 4,11 (-73%) | 19,34 → 5,07 (-74%) |
| PPG | 11,10 → 3,78 (-66%) | 13,25 → 4,73 (-64%) | 15,57 → 5,41 (-65%) |
| VETOR | 14,06 → 5,72 (-59%) | 17,20 → 6,45 (-62%) | 18,99 → 7,20 (-62%) |
| LA | 11,02 → 3,43 (-69%) | 17,10 → 5,12 (-70%) | 22,16 → 7,38 (-67%) |
| iPD | 11,23 → 4,39 (-61%) | 16,73 → 6,83 (-59%) | 22,15 → 9,87 (-55%) |
| ENSEMBLE | 14,98 → 5,42 (-64%) | 22,66 → 8,29 (-63%) | 33,48 → 13,03 (-61%) |
| FORMANTES | 11,94 → 3,67 (-69%) | 14,14 → 4,52 (-68%) | 16,47 → 5,08 (-69%) |
| BANCO FILTROS | 14,53 → 6,12 (-58%) | 16,96 → 6,85 (-60%) | 19,11 → 7,64 (-60%) |
| ACOPLADOS | 12,31 → 3,18 (-74%) | 20,80 → 5,51 (-74%) | 35,38 → 8,51 (-76%) |
| RUÍDO | 10,87 → 2,81 (-74%) | 13,00 → 3,60 (-72%) | 15,25 → 4,37 (-71%) |
| RESSÍNTESE | 15,11 → 6,00 (-60%) | 17,69 → 6,85 (-61%) | 19,65 → 7,44 (-62%) |

Cada efeito (o custo é o mesmo nos 3 modos da SOBREAMOSTRAGEM):

| Efeito | Até a 0.29.0 | 4 por vez | 8 por vez |
|---|---|---|---|
| AMP Small (válvula 4x) | 0,83 | 0,61 (-27%) | 0,66 (-21%) |
| AMP JC (válvula 4x) | 0,77 | 0,60 (-22%) | 0,65 (-16%) |
| AMP Twin (válvula 4x) | 0,84 | 0,60 (-28%) | 0,65 (-22%) |
| AMP Rotary (válvula 4x) | 0,84 | 0,60 (-28%) | 0,65 (-22%) |
| AMP LP | 0,26 | 0,18 (-33%) | 0,18 (-33%) |
| AMP HP | 0,28 | 0,18 (-36%) | 0,18 (-36%) |
| AMP PEDAL OD (4x) | 1,76 | 1,75 (-0%) | 1,76 (+0%) |
| RIG válvula | 0,98 | 0,80 (-19%) | 0,80 (-18%) |
| RIG transistor | 1,22 | 1,03 (-15%) | 1,04 (-15%) |
| REVERB Booth | 0,85 | 0,64 (-25%) | 0,63 (-26%) |
| REVERB Room | 0,88 | 0,64 (-27%) | 0,63 (-29%) |
| REVERB Stage | 0,84 | 0,63 (-26%) | 0,63 (-25%) |
| REVERB Hall | 0,85 | 0,63 (-26%) | 0,63 (-26%) |
| REVERB Cathedral | 0,85 | 0,64 (-24%) | 0,64 (-25%) |
| VOCODER 20 bandas | 0,85 | 0,29 (-66%) | 0,21 (-76%) |
| VOCODER 10 bandas | 0,42 | 0,17 (-59%) | 0,14 (-67%) |
| CALOR 0 | 0,29 | 0,22 (-26%) | 0,22 (-26%) |
| CALOR 1 | 0,34 | 0,25 (-25%) | 0,25 (-25%) |
| CALOR 2 | 0,29 | 0,22 (-26%) | 0,22 (-26%) |
| FITA | 0,23 | 0,11 (-50%) | 0,11 (-50%) |
| MOD2 Phaser | 0,46 | 0,35 (-25%) | 0,35 (-25%) |
| MOD2 Vibe | 0,53 | 0,49 (-9%) | 0,49 (-9%) |
| MOD2 Ensemble | 0,61 | 0,65 (+8%) | 0,37 (-40%) |
| MOD1 Wah | 0,20 | 0,19 (-3%) | 0,19 (-3%) |
| MOD1 AutoWah | 0,22 | 0,20 (-8%) | 0,20 (-8%) |

Estes ficaram como são, porque há pouca conta para juntar: REVERB Spring, MOD1 Tremolo, MOD1 AutoPan, MOD1 RingMod, MOD1 Pump, MOD1 Suitcase, MOD2 Chorus, MOD2 Flanger, MOD2 Spin, MOD2 Detune, COMP + DELAY.

**O que falta.** Ouvir se nada mudou tocando. Mais detalhes, como o ganho por quantidade de
notas e os arquivos do código, em [`docs/simd-vozes.md`](docs/simd-vozes.md).

### Núcleos do processador

O motor usa até 4 núcleos: o do áudio e 3 extras. Um processador de 4 núcleos físicos aparece no
Windows como 8 (Hyper-Threading), e por padrão o Windows escolhe onde cada núcleo extra roda. Desde a
0.18.3 dá para prender cada núcleo extra num núcleo físico diferente (pulando o primeiro). O teste do
PC mede as duas formas no cenário mais pesado e diz qual ganhou. Para ligar, rode no PowerShell e
abra o KV Stage de novo (o som não muda, só onde ele é calculado):

```powershell
setx KV_NUCLEOS_FIXOS 1
```

Para voltar ao padrão: `setx KV_NUCLEOS_FIXOS 0`. Ligado, o `diag.txt` mostra "extras presos" na
linha do processador.

## Antes de tocar

Desde a 0.37.0 basta abrir o KV Stage. Ele abre no SETTINGS, com a placa de áudio e o MIDI à mão, e já deixa o
Windows pronto: plano de energia "Alto desempenho" (ou o seu plano "Palco - ...", se já estiver ligado), USB sem economia (a UR22 não é desligada), prioridade alta,
tarefas automáticas em pausa e, em notebook, o processador limitado a 2,4 GHz (medido no PC: 13 a 16 °C a menos tocando,
com o mesmo uso). O bloco OTIMIZAR O PC mostra o que está pesando e o que não está. Quando o KV Stage
fecha, tudo volta como estava. OTIMIZAR AO ABRIR e ABRIR NESTA TELA, no mesmo bloco, desligam cada parte.

Uma vez só, se quiser, diga qual tarefa agendada do Windows pausar enquanto toca e faça o antivírus do Windows
ignorar a pasta do KV (só isto pede administrador):

```powershell
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1 -Pausar "nome da tarefa" -Antivirus ignorar
```

Para trocar o limite do processador, use `-Limite 2800` (em MHz); `-Limite 0` tira. O `build/Medir-Calor.ps1` compara o
calor com cada ajuste em uns 20 minutos, sem mexer no seu plano de energia.

O `build/Otimizar-Windows.ps1` sem opções otimiza e abre o KV Stage; com `-Desfazer`, volta o Windows na hora. O
`build/Analisar-PC.ps1` mostra a mesma lista no PowerShell.

Se outro programa (o navegador, por exemplo) estiver usando a UR22, o ASIO pode não abrir. Desde a 0.32.3 o
KV Stage já abre tocando pelo Windows Audio na UR22 (com um pouco mais de atraso) e mostra o aviso na tela. Se
o áudio parar no meio do uso, ele troca em uns 6 segundos. Se outro programa travou a UR22 só para ele (modo
exclusivo), o som sai por outra saída do Windows. Com a placa livre, SETTINGS > TENTAR ASIO volta para o ASIO,
e a próxima abertura também tenta o ASIO primeiro. Para o navegador nunca
pegar a UR22, escolha outro aparelho em Configurações > Sistema > Som > Saída.

## Testes

Para mudar o motor sem mudar o som:

```
cd tools/kv-nord
cargo test --release --lib
cargo run --release --bin kv-golden -- render antes     # antes da mudança
cargo run --release --bin kv-golden -- render depois    # depois
cargo run --release --bin kv-golden -- compare antes depois
cargo run --release --bin kv-golden -- analisar antes depois            # volume, pico, estéreo, estalos
cargo run --release --bin kv-golden -- pagina antes depois mudou.html  # ouvir e ver o que mudou
cargo run --release --bin kv-golden -- ensaio motores    # força, soltura, pedais e faixa de teclas de cada motor
cargo run --release --bin kv-golden -- blocos           # mesmo som com qualquer tamanho de bloco
```

`kv-aliasing` mede o serrilhado e `kv-bench` o uso de CPU (`kv-bench ficha`: o custo de cada efeito e de
cada voz, em [`docs/cpu-ficha.md`](docs/cpu-ficha.md)). No PC, as mesmas ferramentas vêm prontas do
ramo `builds` (o atualizador baixa para `C:\KV\ferramentas`), junto com o `kv-engine-teste.exe`, que mede a
CPU do motor sem o HISE e grava 4 sons para ouvir. O programa também escreve um `diag.txt` com a versão do
motor, a taxa, o tamanho do bloco, o tempo que o motor leva em cada bloco de áudio e quantos núcleos ele usa.

Para ouvir, `kv-demos` grava uma música curta por motor (35: os 23 do synth, 7 pianos e 5 órgãos), com
efeitos e arpejador, tocada pelo próprio motor. Só para teste; os áudios não vão para o git
(`KV_REALISMO=0` grava com o som antigo):

```
cargo run --release --bin kv-demos -- pasta --piano piano.npno   # todas (o --piano é para a do piano acústico)
cargo run --release --bin kv-demos -- pasta 08                   # só uma
cargo run --release --bin kv-demos -- --lista                    # nome, motor, estilo e o que cada uma usa
```

Para músicas em banda, com bateria e baixo gravados e o KV nos teclados, veja [`tools/banda`](tools/banda/README.md).

## Tela Boutique

O código está em `hise/Scripts/KVBoutique*.js`. As imagens de cada aba, em janela normal, larga e pequena,
estão em `layout/boutique-tela/`, desenhadas pelos próprios scripts num simulador (`sim-telas.js`, que também
desenha o STAGE e o EDITAR e aponta textos colados), e o esboço que serviu de modelo em
`layout/boutique-esboco-3/`. Cada pasta tem um `LEIA-ME.txt` (na primeira, dentro de `codigo/`).

**Editor de arpejo** (0.33.0 e 0.34.0): em SYNTH · MOVIMENTO, no bloco ARPEJO, botão EDITAR PASSOS
([imagem](layout/boutique-tela/21-editor-arpejo.png)). São até 32 passos e 12 vagas de desenho por camada. A linha
escolhe a nota do acorde (1 a 8, BAIXO, ACORDE ou PROXIMA, que segue a ORDEM) e cada passo tem volume, duração,
altura, repetição, chance, lado, brilho, atraso, deslize e em que volta toca. As abas ORDEM, TEMPO, NOTAS e PASSOS
têm os ajustes gerais (suingue, escala, acorde por tecla, espalhar, grupo e outros), e há EUCLIDES, GROOVE, SORTEAR
com TRAVAR e GRAVAR tocando. O arpejo dos programas `.ns4p` do Nord Stage 4 abre nele e pode ser mudado; o que foi conferido e o que é
aproximado está em [`docs/ns4p-formato.md`](docs/ns4p-formato.md).

## Pastas

| Pasta | O que tem |
|---|---|
| `hise/` | Cópia do projeto HISE (scripts, redes DSP, imagens, mapas de amostras do piano, `project_info.xml`) |
| `tools/kv-nord/` | Motor de som em Rust (vira a `kv_nord.dll`) e a lista de parâmetros |
| `tools/kv-biblioteca/` | Ferramenta que lê e organiza bibliotecas de sons (Nord, SFZ, SF2, Decent Sampler, WAV) |
| `tools/hise-check/` | Checagem dos scripts do HISE sem abrir o HISE (nomes repetidos, chaves, parâmetros e `local` fora do lugar) |
| `tools/qa/` | QA: análise dos scripts do HISE, abertura de todas as telas, clique em todos os botões (`testar-botoes.js`), luzes e visores ao vivo (`testar-aovivo.js`), peças do STAGE por cima das janelas (`testar-sobreposicao.js`), abertura no SETTINGS com o OTIMIZAR O PC (`testar-abertura.js`), curvas de força (`testar-teclado.js`), sombras cortadas (`sombras.py`), gravação e abertura dos programas (`testar-programas.js`), CPU contra o main e conferência de vários PRs juntos ([`docs/qa.md`](docs/qa.md)) |
| `tools/licencas/` | Checagem das licenças das dependências |
| `tools/tarefas/` | `gerar.py --planilha`: a partir da planilha de tarefas (abas Tarefas, Auditoria e Testes no PC) e do CHANGELOG, atualiza juntos o `docs/pendencias.md`, a versão e o trecho "O que falta" deste README, as tabelas do `docs/relatorio-auditoria.md` e a aba "O que falta"; o CI acusa quando ficam diferentes |
| `tools/manutencao/` | `contar.py`: diz se já são 5 PRs juntados desde a última manutenção; `organizar.py`: mostra arquivos repetidos ou gerados, links quebrados e ramos já juntados (roteiro em [`docs/manutencao.md`](docs/manutencao.md)) |
| `tools/programas/` | Programas de fábrica (bancos K): a lista em `programas.txt`, o acerto de volume e o `gerar.py`, que escreve o `KVPresets.js` |
| `tools/banda/` | Músicas de teste em banda: o KV toca com bateria e baixo gravados |
| `tools/modo-show/` | Atalhos para o Modo Show do Windows |
| `layout/` | Layout oficial do painel, imagens, esboço da tela Boutique e o simulador das telas que o QA usa (`boutique-tela/codigo/sim-telas.js`) |
| `docs/` | Anotações: relatório da auditoria, decisões, formato dos programas `.ns4p`, sobreamostragem, tempo real, o quadro do plano mestre, as pendências e a planilha de tarefas (`docs/tarefas/`) |
| `build/` | Scripts do Windows: compilar o HISE (`Compilar-HISE.bat`), fazer tudo de uma vez (`Atualizar-Tudo.ps1`), só atualizar os arquivos (`Atualizar-KV.ps1`), corrigir no HISE o X da janela, a abertura com o driver ocupado e o maximizar (`Corrigir-HISE.ps1`), testar o PC (`Testar-KV.ps1`), ver a temperatura e a ventoinha ao vivo (`Sensores-KV.ps1`), comparar o calor com ajustes de energia diferentes (`Medir-Calor.ps1`), arrumar as pastas do PC (`Organizar-PC.ps1`) e preparar o Windows para tocar (`Otimizar-Windows.ps1`) |
| `arquivo/` | O que não é mais usado e só existe ali: a cópia do projeto do HISE do pacote V4 (PR #31), o gerador antigo do painel, o protótipo dos macros do V4 e uma cópia da pasta `kvnord` do PC de 22/12 ([`arquivo/LEIA-ME.md`](arquivo/LEIA-ME.md)) |

As amostras de áudio (`Samples/`) ficam só no seu computador: são geradas a partir da sua
biblioteca Nord e não vão para o GitHub.

## Licença

Uso pessoal. O HISE gratuito é GPL. O motor e a leitura dos arquivos Nord são do KV. A decisão sobre licença e distribuição está
em aberto (ver `docs/plano-mestre-status.md`).
