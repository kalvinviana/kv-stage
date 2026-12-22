# KV Stage

Instrumento de palco (piano, órgão e synth) feito no [HISE](https://hise.dev), inspirado no OD Stage,
que lê direto a sua biblioteca do Nord Stage 4 (e parte do Stage 3). Uso pessoal.

**Versão atual: 0.31.0** (22/12/2026). O que mudou em cada versão está no [CHANGELOG.md](CHANGELOG.md).
A tela SETTINGS do programa mostra a versão e o build do motor que está rodando. As decisões de cada
parte estão em [`docs/decisoes.md`](docs/decisoes.md) e o andamento do plano mestre (STAGE e BOUTIQUE no
mesmo motor) em [`docs/plano-mestre-status.md`](docs/plano-mestre-status.md). O andamento da auditoria
técnica (o que foi achado, medido, corrigido e o que falta) está no
[relatório da auditoria](docs/relatorio-auditoria.md). O que ainda falta fazer (no PC, nas suas decisões e
no repositório) está em [`docs/pendencias.md`](docs/pendencias.md).

## Como funciona

- **Interface:** scripts do HISE (`hise/Scripts/KVMotor.js` e outros). O projeto de verdade fica no PC,
  em `C:\KV\KVStage`; o repositório guarda uma cópia.
- **Som:** motor próprio em Rust (`tools/kv-nord`), que vira a `kv_nord.dll` usada pelo HISE.
  Faz piano, pianos elétricos (Rhodes, Suitcase, Wurlitzer, CP-70 e CP-80), Clavinet, órgão (B3, Vox,
  Farfisa e dois de tubos, com Leslie), synth, efeitos, IRs, vocoder e leitura dos programas e amostras
  do Nord. Rhodes, Wurlitzer e Clavinet têm escolha de ano / modelo
  ([`docs/pianos-variantes.md`](docs/pianos-variantes.md)).
- **Synth, 21 motores:** ANALOG, WAVETABLE, FM 2 OP, FM-X (8 operadores, abre patches de DX7), PHASE DIST,
  ADITIVO, GRANULAR, FÍSICO, FM 4 OP, RING/AM, DCO, PPG, VETOR, LA, iPD, ENSEMBLE, FORMANTES, BANCO DE
  FILTROS, ACOPLADOS, RUÍDO e RESSÍNTESE ([`docs/ressintese.md`](docs/ressintese.md)). Todos
  estão explicados em [`docs/motores.md`](docs/motores.md).
- **Telas:** STAGE (o painel de tocar), EDITAR (ajustes finos de cada seção) e BOUTIQUE (todos os ajustes
  do motor, em 7 abas; abre pelo botão ABRIR BOUTIQUE no rodapé do EDITAR).
- **Tamanho da janela:** arraste o canto de baixo à direita (três riscos). O STAGE cresce por inteiro, com
  a mesma proporção; a BOUTIQUE redistribui os blocos conforme a largura e a altura. A borda normal da
  janela não dá para puxar (limite do HISE).
- **Volume:** em SETTINGS, o VOLUME DA SAIDA sobe todos os programas por igual (0 a +12 dB, nasce em +6), sem
  mexer no equilíbrio entre eles. O nível de cada motor está em [`docs/volume-motores.md`](docs/volume-motores.md).
- **Parâmetros:** 893, listados em `tools/kv-nord/params.json`, cada um com o seu tier (macro do palco,
  painel do palco, só na edição fina ou escondido). A tabela só cresce no fim, para os presets antigos
  abrirem igual (um teste confere; regras em
  [`docs/compatibilidade-presets.md`](docs/compatibilidade-presets.md)).
- **Pasta do KV:** `C:\KV`. Para usar outra, defina a variável de ambiente `KV_ROOT` (motor, módulo do
  HISE e ferramentas usam ela; no script é a constante `KV_ROOT` do topo do `KVMotor.js`).
- **Manutenção a cada 5 PRs:** uma rodada automática procura sobras, código sem uso, perda de CPU e documentos
  velhos, sem mudar o som, e abre um PR ([`docs/manutencao.md`](docs/manutencao.md)).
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
- [x] Scripts para atualizar, testar e preparar o PC (`build/`)

Pronto no código, falta ouvir ou conferir no PC com o `.exe` novo:

- [ ] VOLUME DA SAIDA em +6 dB (0.31.0)
- [ ] Telas sem textos colados e BOUTIQUE que se ajusta à janela (0.29.0)
- [ ] Ano / modelo dos Rhodes, Wurlitzer e Clavinet (0.28.0)
- [ ] Tela Boutique (0.27.0); o que o motor ainda não faz aparece em cinza, "EM DESENVOLVIMENTO"
- [ ] Refino de som do ANALOG, DCO, ENSEMBLE, PHASE DIST, WAVETABLE, PPG e VETOR, e ajustes por operador
  do FM 4 OP (0.22.0 a 0.26.0)
- [ ] Motores FORMANTES, BANCO DE FILTROS, ACOPLADOS, RUÍDO e RESSÍNTESE (0.20.0 e 0.21.0)
- [ ] ASIO quando o navegador está usando a UR22 (0.18.2)

Em aberto:

- [ ] O X do `.exe` não fecha o programa (por enquanto, feche pelo Gerenciador de Tarefas)

As pendências da auditoria estão nas seções 8 e 9 do [relatório da auditoria](docs/relatorio-auditoria.md) e o
que se sabe que não está perfeito no motor em [`docs/limites-conhecidos.md`](docs/limites-conhecidos.md).

<!-- pendencias:inicio -->

**O que falta (gerado da planilha):**

49 tarefas pendentes (40 no PC, 7 esperando decisão sua, 2 no repositório). Lista completa em [`docs/pendencias.md`](docs/pendencias.md); a fonte é a planilha [`docs/tarefas/KV-Stage-Tarefas.xlsx`](docs/tarefas/KV-Stage-Tarefas.xlsx). Da auditoria técnica, 26 itens estão em aberto ([relatório](docs/relatorio-auditoria.md)). Este trecho é gerado por `tools/tarefas/gerar.py`.

Prioridade alta:

- Oversampling nas saturações (guia 0.6.1): medir serrilhado e pôr 2x a 4x (ou ADAA) só onde serrilha (Testar no PC)
- Medir CPU no PC com o synth ativo: 12 vozes, buffer 128 e 256, CPU do HISE + LatencyMon + HWiNFO64 por 10-15 min (Em andamento)
- Fase 3: matriz de CPU no PC (buffers 64-512, 44,1/48 kHz, 1-16 vozes, camadas, vocoder, troca de preset), 10-15 min cada (Em andamento)
- Tocar o synth no teclado para confirmar que não está mudo (Testar no PC)
- Tocar as 4 camadas do synth (A, B, C, D) no teclado (Testar no PC)
- Fase 4: revisar wavetable (mipmaps, troca de quadro), FM, PD, granular e aditivo, com ficha por algoritmo (Testar no PC)
- Ouvir o FM 4 op por operador, PHASE DIST, ENSEMBLE, DCO e ANALOG novos (mudam o som) (Testar no PC)
- Ouvir o VOLUME DA SAIDA em +6 dB (SETTINGS) e escolher o valor (Testar no PC)
- Decidir se o repositório kv-stage continua público (Aguardando você)

<!-- pendencias:fim -->

## Atualizar o PC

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

Feche o HISE e o KV Stage e rode no PowerShell:

```powershell
cd C:\KV\kv-stage; git pull --ff-only origin main; if ($?) { powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-KV.ps1 }
```

O atualizador guarda uma cópia do que existe em `C:\KV\backup`, baixa a `kv_nord.dll` do ramo `builds`
(a versão AVX2, mais rápida, quando o processador tem AVX2; `-SemAvx2` usa a comum),
copia os scripts para `C:\KV\KVStage` e baixa as ferramentas para `C:\KV\ferramentas`. Se nada mudou desde o
último backup, não cria outro. Ele não compila o nó nem gera o `.exe`.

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
sobra (backups velhos, registros, cópias antigas); com `-Aplicar` ele move tudo para `C:\KV\arquivo`, sem apagar
nada, e com `-Desfazer` põe de volta:

```powershell
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Organizar-PC.ps1
```

## Testar o PC

Depois de atualizar, feche o navegador e o HISE e rode no PowerShell. Leva uns 6 minutos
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

### Simulação de SIMD (vozes juntas)

**O que é.** SIMD é o processador fazer a mesma conta em vários números de uma vez: 4 em qualquer PC de 64 bits
(SSE2) e 8 nos que têm AVX2, como o i7-8550U do PC de palco. Hoje o motor calcula uma nota por vez. As notas do
synth não dependem umas das outras, então dá para calcular 4 ou 8 juntas. Nos efeitos não há notas para juntar,
mas alguns repetem a mesma conta: os dois canais, as bandas do VOCODER, as linhas do REVERB.

**Situação.** É só simulação: **o KV Stage que toca não usa SIMD**. O código vai junto na dll, desligado, e só as
ferramentas de teste ligam. Falta medir no PC e decidir se entra no motor.

**O som.** Igual, bit a bit, com 4 e com 8 por vez: 2058 casos do `kv-golden simd` (686 cenários nos 3 modos da
SOBREAMOSTRAGEM), conferidos na nuvem.

**O que a simulação cobre.** Os 21 motores do synth, todas as ondas e filtros, nos 3 modos da SOBREAMOSTRAGEM, e os
efeitos da tabela abaixo. Ficam de fora o arpejo, as amostras Nord no synth, o piano e o órgão.

**Como medir no PC** (uns 2 a 4 minutos, depois do `Atualizar-KV.ps1` e com o navegador fechado):

```powershell
C:\KV\ferramentas\avx2\kv-bench.exe simd
```

| Comando | O que faz |
|---|---|
| `kv-bench simd` | compara tempo e som com 1, 4 e 8 por vez |
| `kv-bench simd motores` (ou `vozes`, `tudo`, `efeitos`) | só uma parte |
| `kv-golden simd` | confere o som bit a bit em todos os cenários |
| `KV_SIMD=4` ou `KV_SIMD=8` | liga a simulação nos outros comandos do kv-bench e do kv-golden |
| `KV_SIMD_RAPIDO=1` | junto com o de cima, faz seno e exponencial por aproximação: ajuda o FM-X (de 44% para 77% menos), mas muda o som em até -120 dBFS nos motores |

**Resultado na nuvem (22/12/2026).** Em % de um núcleo, com 12 notas, a 48 kHz. Os números variam entre
rodadas e o processador é outro, então vale a proporção.

Tudo ligado (4 camadas do synth com unison máximo, todos os efeitos, RIG e FITA):

| Cenário | Hoje | 4 por vez | 8 por vez |
|---|---|---|---|
| só o synth A-D e os efeitos, desligada | 48,53 | 18,52 (-62%) | 16,02 (-67%) |
| piano, órgão, synth A-D e efeitos, desligada | 53,30 | 24,48 (-54%) | 20,38 (-62%) |
| só o synth A-D e os efeitos, econômica | 59,00 | 25,00 (-58%) | 20,16 (-66%) |
| piano, órgão, synth A-D e efeitos, econômica | 52,98 | 24,04 (-55%) | 20,83 (-61%) |
| só o synth A-D e os efeitos, máxima | 74,62 | 29,49 (-60%) | 24,46 (-67%) |
| piano, órgão, synth A-D e efeitos, máxima | 83,45 | 33,77 (-60%) | 26,28 (-69%) |

Cada motor do synth, de hoje para 8 por vez:

| Motor | DESLIGADA | ECONÔMICA | MÁXIMA |
|---|---|---|---|
| ANALOG | 9,04 → 2,25 (-75%) | 11,26 → 2,92 (-74%) | 14,97 → 4,15 (-72%) |
| WAVETABLE | 9,22 → 3,08 (-67%) | 10,54 → 3,70 (-65%) | 12,79 → 4,49 (-65%) |
| FM 2 op | 8,78 → 2,94 (-67%) | 12,88 → 4,50 (-65%) | 16,83 → 6,03 (-64%) |
| FM-X | 10,86 → 6,04 (-44%) | 21,80 → 10,47 (-52%) | 19,45 → 10,29 (-47%) |
| PHASE DIST | 9,56 → 2,81 (-71%) | 12,88 → 4,15 (-68%) | 16,62 → 5,31 (-68%) |
| ADITIVO | 14,51 → 4,41 (-70%) | 17,23 → 5,19 (-70%) | 20,51 → 6,68 (-67%) |
| GRANULAR | 10,06 → 3,71 (-63%) | 11,87 → 4,37 (-63%) | 13,08 → 4,85 (-63%) |
| FÍSICO | 9,35 → 2,99 (-68%) | 11,21 → 3,82 (-66%) | 13,04 → 4,35 (-67%) |
| FM 4 op | 16,66 → 5,26 (-68%) | 22,59 → 6,97 (-69%) | 33,03 → 10,97 (-67%) |
| RING/AM | 9,15 → 2,95 (-68%) | 11,82 → 4,29 (-64%) | 17,00 → 6,07 (-64%) |
| DCO | 8,78 → 2,41 (-73%) | 13,02 → 3,68 (-72%) | 16,48 → 4,18 (-75%) |
| PPG | 8,59 → 3,05 (-65%) | 11,21 → 3,92 (-65%) | 14,05 → 4,44 (-68%) |
| VETOR | 11,54 → 5,48 (-53%) | 14,50 → 6,52 (-55%) | 17,00 → 7,05 (-59%) |
| LA | 8,65 → 2,86 (-67%) | 15,10 → 4,63 (-69%) | 27,80 → 9,83 (-65%) |
| iPD | 12,28 → 5,35 (-56%) | 15,52 → 7,79 (-50%) | 23,77 → 10,23 (-57%) |
| ENSEMBLE | 13,21 → 4,59 (-65%) | 18,29 → 7,14 (-61%) | 28,37 → 10,66 (-62%) |
| FORMANTES | 9,70 → 2,89 (-70%) | 12,14 → 3,87 (-68%) | 13,54 → 4,25 (-69%) |
| BANCO FILTROS | 12,70 → 4,26 (-66%) | 14,76 → 4,74 (-68%) | 15,02 → 5,03 (-67%) |
| ACOPLADOS | 10,05 → 2,72 (-73%) | 16,57 → 4,30 (-74%) | 28,92 → 6,94 (-76%) |
| RUÍDO | 8,85 → 2,36 (-73%) | 11,66 → 3,13 (-73%) | 12,39 → 3,29 (-73%) |
| RESSÍNTESE | 12,68 → 5,11 (-60%) | 13,41 → 5,58 (-58%) | 16,54 → 6,44 (-61%) |

Cada efeito (o custo é o mesmo nos 3 modos da SOBREAMOSTRAGEM):

| Efeito | Hoje | 4 por vez | 8 por vez |
|---|---|---|---|
| AMP Small (válvula 4x) | 0,94 | 0,65 (-31%) | 0,69 (-27%) |
| AMP JC (válvula 4x) | 0,86 | 0,67 (-21%) | 0,66 (-23%) |
| AMP Twin (válvula 4x) | 0,88 | 0,63 (-29%) | 0,62 (-30%) |
| AMP Rotary (válvula 4x) | 0,71 | 0,50 (-30%) | 0,57 (-20%) |
| AMP LP | 0,22 | 0,14 (-35%) | 0,15 (-33%) |
| AMP HP | 0,23 | 0,15 (-35%) | 0,15 (-35%) |
| AMP PEDAL OD (4x) | 1,48 | 1,47 (-0%) | 1,48 (+0%) |
| RIG válvula | 0,94 | 0,71 (-25%) | 0,68 (-27%) |
| RIG transistor | 1,24 | 1,05 (-16%) | 1,07 (-14%) |
| REVERB Booth | 1,01 | 0,67 (-34%) | 0,68 (-32%) |
| REVERB Room | 0,90 | 0,64 (-29%) | 0,56 (-38%) |
| REVERB Stage | 0,94 | 0,65 (-32%) | 0,65 (-32%) |
| REVERB Hall | 0,96 | 0,65 (-32%) | 0,64 (-33%) |
| REVERB Cathedral | 0,97 | 0,66 (-31%) | 0,66 (-32%) |
| VOCODER 20 bandas | 1,06 | 0,44 (-58%) | 0,33 (-69%) |
| VOCODER 10 bandas | 0,49 | 0,20 (-59%) | 0,18 (-63%) |
| CALOR 0 | 0,31 | 0,20 (-35%) | 0,26 (-17%) |
| CALOR 1 | 0,36 | 0,28 (-21%) | 0,27 (-27%) |
| CALOR 2 | 0,33 | 0,24 (-28%) | 0,26 (-22%) |
| FITA | 0,22 | 0,11 (-52%) | 0,10 (-52%) |
| MOD2 Phaser | 0,49 | 0,32 (-34%) | 0,33 (-33%) |
| MOD2 Vibe | 0,52 | 0,45 (-14%) | 0,46 (-13%) |
| MOD2 Ensemble | 0,60 | 0,55 (-8%) | 0,34 (-44%) |
| MOD1 Wah | 0,20 | 0,19 (-5%) | 0,19 (-7%) |
| MOD1 AutoWah | 0,21 | 0,20 (-7%) | 0,20 (-8%) |

Estes ficaram como são, porque há pouca conta para juntar: REVERB Spring, MOD1 Tremolo, MOD1 AutoPan, MOD1 RingMod, MOD1 Pump, MOD1 Suitcase, MOD2 Chorus, MOD2 Flanger, MOD2 Spin, MOD2 Detune, COMP + DELAY.

**Próximos passos.** Medir no PC (tarefa 95) e decidir (tarefa 96). Se entrar no motor, a ordem sugerida é: as vozes
do synth, onde está quase todo o ganho; depois o VOCODER, o REVERB e a válvula do AMP. Mais detalhes, como o ganho por
quantidade de notas e os arquivos do código, em [`docs/simd-vozes.md`](docs/simd-vozes.md).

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

Rode no PowerShell (não precisa ser administrador). Ele liga o plano de energia "Alto desempenho",
desliga a economia de energia do USB (a UR22 não é desligada), avisa se o navegador, o Windows Update
ou a bateria podem atrapalhar e abre o KV Stage com prioridade alta:

```powershell
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1
```

Depois de tocar, para voltar o Windows como estava:

```powershell
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1 -Desfazer
```

Se o navegador estiver usando a UR22, o ASIO pode não abrir. Desde a 0.18.2 o KV Stage tenta de novo e,
se não der, passa sozinho para o Windows Audio na UR22 (com um pouco mais de atraso) e mostra o aviso
na tela. Com o navegador fechado, SETTINGS > TENTAR ASIO volta para o ASIO. Para o navegador nunca
pegar a UR22, escolha outro aparelho em Configurações > Sistema > Som > Saída.

## Testes

Para mudar o motor sem mudar o som:

```
cd tools/kv-nord
cargo test --release --lib
cargo run --release --bin kv-golden -- render antes     # antes da mudança
cargo run --release --bin kv-golden -- render depois    # depois
cargo run --release --bin kv-golden -- compare antes depois
cargo run --release --bin kv-golden -- blocos           # mesmo som com qualquer tamanho de bloco
```

`kv-aliasing` mede o serrilhado e `kv-bench` o uso de CPU (`kv-bench ficha`: o custo de cada efeito e de
cada voz, em [`docs/cpu-ficha.md`](docs/cpu-ficha.md)). No PC, as mesmas ferramentas vêm prontas do
ramo `builds` (o atualizador baixa para `C:\KV\ferramentas`), junto com o `kv-engine-teste.exe`, que mede a
CPU do motor sem o HISE e grava 4 sons para ouvir. O programa também escreve um `diag.txt` com a versão do
motor, a taxa, o tamanho do bloco, o tempo que o motor leva em cada bloco de áudio e quantos núcleos ele usa.

## Tela Boutique

O código está em `hise/Scripts/KVBoutique.js`. As imagens de cada aba, em janela normal, larga e pequena,
estão em `layout/boutique-tela/`, desenhadas pelos próprios scripts num simulador (`sim-telas.js`, que também
desenha o STAGE e o EDITAR e aponta textos colados), e o esboço que serviu de modelo em
`layout/boutique-esboco-3/`. Cada pasta tem um `LEIA-ME.txt` (na primeira, dentro de `codigo/`).

## Pastas

| Pasta | O que tem |
|---|---|
| `hise/` | Cópia do projeto HISE (scripts, redes DSP, imagens, mapas de amostras do piano, `project_info.xml`) |
| `tools/kv-nord/` | Motor de som em Rust (vira a `kv_nord.dll`) e a lista de parâmetros |
| `tools/kv-biblioteca/` | Ferramenta que lê e organiza bibliotecas de sons (Nord, SFZ, SF2, Decent Sampler, WAV) |
| `tools/hise-check/` | Checagem dos scripts do HISE sem abrir o HISE |
| `tools/licencas/` | Checagem das licenças das dependências |
| `tools/tarefas/` | `gerar.py --planilha`: a partir da planilha de tarefas (abas Tarefas, Auditoria e Testes no PC) e do CHANGELOG, atualiza juntos o `docs/pendencias.md`, a versão e o trecho "O que falta" deste README, as tabelas do `docs/relatorio-auditoria.md` e a aba "O que falta"; o CI acusa quando ficam diferentes |
| `tools/manutencao/` | `contar.py`: diz se já são 5 PRs juntados desde a última manutenção; `organizar.py`: mostra arquivos repetidos ou gerados, links quebrados e ramos já juntados (roteiro em [`docs/manutencao.md`](docs/manutencao.md)) |
| `tools/layout-gen/` | Gerador do painel |
| `tools/modo-show/` | Atalhos para o Modo Show do Windows |
| `tools/render-samples/` | Script antigo do primeiro teste de piano (não é mais usado) |
| `layout/` | Layout oficial do painel, imagens, esboço da tela Boutique e protótipo dos macros do pacote V4 (`macros-v4/`, sem uso no programa) |
| `kvnord/` | Catálogos e listas que o programa lê (programas Nord, sons do synth, caminhos de IR) |
| `docs/` | Anotações: relatório da auditoria, decisões, formato dos programas `.ns4p`, sobreamostragem, tempo real, o quadro do plano mestre, as pendências e a planilha de tarefas (`docs/tarefas/`) |
| `build/` | Scripts do Windows: compilar o HISE (`Compilar-HISE.bat`), atualizar o PC (`Atualizar-KV.ps1`), testar o PC (`Testar-KV.ps1`), arrumar as pastas do PC (`Organizar-PC.ps1`) e preparar o Windows para tocar (`Otimizar-Windows.ps1`) |
| `arquivo/` | O que não é mais usado e só existe ali: a cópia do projeto do HISE do pacote V4, de 15/12 (PR #31) |

As amostras de áudio (`Samples/`) ficam só no seu computador: são geradas a partir da sua
biblioteca Nord e não vão para o GitHub.

## Licença

Uso pessoal. O HISE gratuito é GPL. O motor e a leitura dos arquivos Nord são do KV: até 08/12/2026
o KV usava como dependência o código do ND Matrix 1 (fork `kalvinviana/nd-4-`, licença PolyForm
Noncommercial), que foi trocado por leitores próprios. A decisão sobre licença e distribuição está
em aberto (ver `docs/plano-mestre-status.md`).
