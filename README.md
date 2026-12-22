# KV Stage

Instrumento de palco (piano, órgão e synth) feito no [HISE](https://hise.dev), inspirado no OD Stage,
que lê direto a sua biblioteca do Nord Stage 4 (e parte do Stage 3). Uso pessoal.

**Versão atual: 0.28.0** (21/12/2026). O que mudou em cada versão está no [CHANGELOG.md](CHANGELOG.md).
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
  Faz piano, pianos elétricos (incluindo CP-70 e CP-80), clavinet, órgão (B3, Vox, Farfisa e dois de
  tubos, com Leslie), synth com 16 motores (analógico, wavetable, FM de 2, 4 e 8 operadores e outros),
  efeitos, IRs, vocoder e leitura dos programas e amostras do Nord.
- **Parâmetros:** 892, listados em `tools/kv-nord/params.json`, cada um com o seu tier (macro do palco,
  painel do palco, só na edição fina ou escondido). A tabela só cresce no fim, para os presets antigos
  abrirem igual (um teste confere).
- **Pasta do KV:** `C:\KV`. Para usar outra, defina a variável de ambiente `KV_ROOT` (motor, módulo do
  HISE e ferramentas usam ela; no script é a constante `KV_ROOT` do topo do `KVMotor.js`).
- **Compilação automática:** o GitHub Actions "Ferramentas KV (Windows)" testa cada PR e, a cada mudança
  no main, publica a `kv_nord.dll` e as ferramentas no ramo `builds`. O `.exe` do KV Stage é gerado no
  HISE, no PC.

## Estado atual

- [x] HISE 4.1.0 compilado no PC (`build/Compilar-HISE.bat`)
- [x] Piano com amostras e efeitos em tempo real
- [x] Leitura direta da pasta NORD (programas, backups, amostras), sem converter
- [x] Synth com os clássicos dos anos 70 a 90, arpejador e MORPH, em 4 colunas (SYN A a D)
- [x] Órgão com cinco modelos e Leslie
- [x] Painel, programas com STORE / SAVE PROG / LOAD, listas com busca e favoritos
- [x] Marcas de alteração (*) no nome do programa, nas seções e na camada escolhida (0.19.0)
- [x] Versão e build do motor na tela SETTINGS, dizendo qual dos dois está velho quando não batem (0.19.1)
- [x] Arquivos Nord estragados não derrubam o KV; o `kv-nord-info` confere o CRC dos backups (0.19.1)
- [x] Som com o ASIO da UR22 (conferido no PC em 17/12/2026)
- [x] Motor sem lentidão no silêncio e com proteção de pico no master (0.14.0)
- [x] Válvula do AMP sem chiado nos agudos com qualquer SOBREAMOSTRAGEM (0.17.0)
- [x] Seções e camadas alinhadas no tempo quando alguma passa pela sobreamostragem ou pelo AMP (0.17.1)
- [x] Trocar a SOBREAMOSTRAGEM tocando sem estalo (0.17.2)
- [x] Motor dividido entre os núcleos do processador: tudo ligado na MAX sem chiado por falta de tempo (0.18.0)
- [x] Ferramentas para medir no PC e atualizador `build/Atualizar-KV.ps1` (0.15.0)
- [x] Otimizador do Windows para tocar `build/Otimizar-Windows.ps1`, com `-Desfazer`
- [x] Um comando para testar o PC `build/Testar-KV.ps1`, com relatório em `C:\KV\testes\relatorio.txt`
- [ ] Fechar no X do `.exe` (espera a sessão do Claude no PC, a partir de 21/12/2026)
- [ ] ASIO quando o navegador está usando a UR22: na 0.18.2 o KV tenta o ASIO de novo e, se não abrir, toca pelo Windows Audio na UR22 e avisa (SETTINGS > TENTAR ASIO volta); falta conferir no PC com o `.exe` novo
- [ ] Gerar o `.exe` no HISE com a `kv_nord.dll` mais recente
- [x] Tela Boutique (edição completa) igual ao esboço 3, com o que o motor já tem e o resto em cinza (0.27.0, `hise/Scripts/KVBoutique.js`); falta conferir no PC

A lista completa do que falta, com quem faz e como testar, está na seção 8 do
[relatório da auditoria](docs/relatorio-auditoria.md).

## Atualizar o PC

Depois de cada mudança juntada no main, feche o HISE e rode no PowerShell:

```powershell
cd C:\KV\kv-stage; git pull --ff-only origin main; if ($?) { powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-KV.ps1 }
```

O atualizador guarda uma cópia do que existe em `C:\KV\backup`, baixa a `kv_nord.dll` do ramo `builds`
(a versão AVX2, mais rápida, quando o processador tem AVX2; `-SemAvx2` usa a comum),
copia os scripts para `C:\KV\KVStage` e baixa as ferramentas para `C:\KV\ferramentas`. Depois, abra o
HISE e confira a versão no SETTINGS.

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
```

`kv-aliasing` mede o serrilhado e `kv-bench` o uso de CPU (`kv-bench ficha`: o custo de cada efeito e de
cada voz, em [`docs/cpu-ficha.md`](docs/cpu-ficha.md)). No PC, as mesmas ferramentas vêm prontas do
ramo `builds` (o atualizador baixa para `C:\KV\ferramentas`), junto com o `kv-engine-teste.exe`, que mede a
CPU do motor sem o HISE e grava 4 sons para ouvir. O programa também escreve um `diag.txt` com a versão do
motor, a taxa, o tamanho do bloco, o tempo que o motor leva em cada bloco de áudio e quantos núcleos ele usa.

## Tela Boutique (esboço)

A tela Boutique mostra todos os ajustes do motor, organizados por seção. O esboço 3 está em
`layout/boutique-esboco-3/`: seis telas, o parecer sobre a revisão do esboço 2 e o código Python que
desenha as telas. A legenda e o jeito de rodar estão no `LEIA-ME.txt` da pasta.

## Pastas

| Pasta | O que tem |
|---|---|
| `hise/` | Cópia do projeto HISE (scripts, redes DSP, imagens, `project_info.xml`) |
| `tools/kv-nord/` | Motor de som em Rust (vira a `kv_nord.dll`) e a lista de parâmetros |
| `tools/kv-biblioteca/` | Ferramenta que lê e organiza bibliotecas de sons (Nord, SFZ, SF2, Decent Sampler, WAV) |
| `tools/hise-check/` | Checagem dos scripts do HISE sem abrir o HISE |
| `tools/layout-gen/` | Gerador do painel |
| `tools/modo-show/` | Atalhos para o Modo Show do Windows |
| `tools/render-samples/` | Script antigo do primeiro teste de piano (não é mais usado) |
| `layout/` | Layout oficial do painel e os esboços da tela Boutique |
| `kvnord/` | Catálogos e listas que o programa lê (programas Nord, sons do synth, caminhos de IR) |
| `docs/` | Anotações: relatório da auditoria, decisões, formato dos programas `.ns4p`, sobreamostragem, tempo real, o quadro do plano mestre e as pendências |
| `build/` | Scripts do Windows: compilar o HISE (`Compilar-HISE.bat`), atualizar o PC (`Atualizar-KV.ps1`), testar o PC (`Testar-KV.ps1`) e preparar o Windows para tocar (`Otimizar-Windows.ps1`) |
| `SampleMaps/` | Mapas de amostras do piano |
| `Scripts/`, `Images/`, `DspNetworks/`, `Presets/` e outras na raiz | Arquivos do pacote V4 (PR #31) |

As amostras de áudio (`Samples/`) ficam só no seu computador: são geradas a partir da sua
biblioteca Nord e não vão para o GitHub.

## Licença

Uso pessoal. O HISE gratuito é GPL. O motor e a leitura dos arquivos Nord são do KV: até 08/12/2026
o KV usava como dependência o código do ND Matrix 1 (fork `kalvinviana/nd-4-`, licença PolyForm
Noncommercial), que foi trocado por leitores próprios. A decisão sobre licença e distribuição está
em aberto (ver `docs/plano-mestre-status.md`).
