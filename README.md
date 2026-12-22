# KV Stage

Instrumento de palco (piano, órgão e synth) feito no [HISE](https://hise.dev), inspirado no OD Stage,
que lê direto a sua biblioteca do Nord Stage 4 (e parte do Stage 3). Uso pessoal.

**Versão atual: 0.29.0** (22/12/2026). O que mudou em cada versão está no [CHANGELOG.md](CHANGELOG.md).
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
- **Parâmetros:** 892, listados em `tools/kv-nord/params.json`, cada um com o seu tier (macro do palco,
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

49 tarefas pendentes (38 no PC, 7 esperando decisão sua, 4 no repositório). Lista completa em [`docs/pendencias.md`](docs/pendencias.md); a fonte é a planilha [`docs/tarefas/KV-Stage-Tarefas.xlsx`](docs/tarefas/KV-Stage-Tarefas.xlsx). Da auditoria técnica, 24 itens estão em aberto ([relatório](docs/relatorio-auditoria.md)). Este trecho é gerado por `tools/tarefas/gerar.py`.

Prioridade alta:

- Oversampling nas saturações (guia 0.6.1): medir serrilhado e pôr 2x a 4x (ou ADAA) só onde serrilha (Testar no PC)
- Medir CPU no PC com o synth ativo: 12 vozes, buffer 128 e 256, CPU do HISE + LatencyMon + HWiNFO64 por 10-15 min (Em andamento)
- Fase 3: matriz de CPU no PC (buffers 64-512, 44,1/48 kHz, 1-16 vozes, camadas, vocoder, troca de preset), 10-15 min cada (Em andamento)
- Tocar o synth no teclado para confirmar que não está mudo (Testar no PC)
- Tocar as 4 camadas do synth (A, B, C, D) no teclado (Testar no PC)
- Fase 4: revisar wavetable (mipmaps, troca de quadro), FM, PD, granular e aditivo, com ficha por algoritmo (Testar no PC)
- Ouvir o FM 4 op por operador, PHASE DIST, ENSEMBLE, DCO e ANALOG novos (mudam o som) (Testar no PC)
- Decidir se o repositório kv-stage continua público (Aguardando você)
- FLAUTA do motor FÍSICO: corrigir (sai chiado perto de 24 kHz no lugar da nota) (A fazer)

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

Para ouvir, `kv-demos` grava uma música curta por motor (33: os 21 do synth, 7 pianos e 5 órgãos), com
efeitos e arpejador, tocada pelo próprio motor. Só para teste; os áudios não vão para o git:

```
cargo run --release --bin kv-demos -- pasta --piano piano.npno   # todas (o --piano é para a do piano acústico)
cargo run --release --bin kv-demos -- pasta 08                   # só uma
cargo run --release --bin kv-demos -- --lista                    # nome, motor, estilo e o que cada uma usa
```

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
