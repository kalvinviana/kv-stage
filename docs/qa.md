# QA: garantia da qualidade do KV Stage

Pedido do Kalvin (22/12/2026): ter no KV Stage QA, QC, testes, revisão de código, análise estática, regressão, CI/CD e SQA.
Este documento diz o que cada termo é aqui, onde roda e o que impede um erro de chegar ao PC.

## O que cobre cada termo

| Termo | No KV Stage | Quando roda | Barra o PR? |
|---|---|---|---|
| **SQA / QA** (o processo) | Este documento, as regras do PR (`.github/pull_request_template.md`) e a [manutenção a cada 5 PRs](manutencao.md) | sempre | — |
| **QC** (conferir a versão pronta) | Rodada de qualidade: os PRs abertos juntos, testados como uma versão só (abaixo). No PC, `build/Testar-KV.ps1` | antes de cada versão ir para o PC | é o sinal verde da versão |
| **Testing** (testes) | Testes do motor, matriz de filtros e efeitos, memória e pilha da rotina de áudio, `kv-biblioteca` ([lista](testes-audio.md)); as telas STAGE, EDITAR, SETTINGS e BOUTIQUE abertas no simulador, com um clique em cada botão | todo PR | sim |
| **Code review** (revisão) | Outra leitura do PR inteiro antes de juntar, com o resultado na seção "Revisão" do PR | todo PR de motor, scripts ou `build/` | pela regra, não por máquina |
| **Static analysis** (análise estática) | Clippy (Rust), ESLint e `hise-check` (scripts do HISE), ruff (Python), PSScriptAnalyzer (PowerShell), CodeQL e `cargo audit` (segurança), licenças | todo PR; segurança também às segundas | sim (o CodeQL mostra em Security) |
| **Regression testing** (regressão) | Som: `kv-golden` compara cada cenário, bit a bit, com o último build publicado. CPU: instruções do cenário mais pesado contra o main. Programas salvos: tabelas congeladas em `tools/kv-nord/compat/` | todo PR | sim |
| **CI/CD** | CI: "Ferramentas KV (Windows)", "QA", "Segurança (CodeQL)" e "tarefas". CD: com tudo verde no main, a `kv_nord.dll` e as ferramentas saem no ramo `builds`, e o `Atualizar-KV.ps1` leva para o PC | todo PR e todo main | sim |

**Trava do main** (decisão do Kalvin, 22/12/2026): o GitHub só junta um PR com `build`, `Scripts e telas`,
`Dependências, arquivos gerados e CPU` e `verificar` verdes. Num PR que não toca no código, o `build` é pulado e conta
como verde. Ligada em 22/12/2026, em Settings > Rules > Rulesets, sem exceção: enviar direto para o main
também é recusado. O arquivo [`trava-do-main.json`](trava-do-main.json) é a cópia da regra, para importar de novo se for
preciso. Só o Kalvin muda ou desliga a trava, na mesma tela.

O nó e o `KVStage.exe` só podem ser gerados no PC, onde está o HISE. O `build/Atualizar-Tudo.ps1` faz isso sem abrir o HISE,
junto com a atualização, os testes e a conferência; quem roda o comando é o Kalvin. O próprio comando é testado em todo PR
num Windows do GitHub (`tools/qa/testar-atualizar-tudo.ps1`, trabalho "Comando único do PC (Windows)"), com um HISE de mentira. No mesmo trabalho,
o `tools/qa/testar-sensores.ps1` roda o `Testar-KV.ps1` inteiro com programas e temperaturas de mentira,
e o `tools/qa/testar-otimizar.ps1` otimiza o Windows com um KV Stage de mentira e confere que tudo volta quando ele fecha.

## O que o CI passou a barrar

| Se o PR... | O que acontece | Quando é de propósito |
|---|---|---|
| muda o som de um cenário que já existia, ou tira um cenário | falha em "O som só muda com aviso" | escrever **O som muda** e o que mudou na entrada nova do CHANGELOG |
| gasta mais de 3% de CPU no cenário mais pesado, com o REALISMO desligado ou no Cheio | falha em "CPU do cenário mais pesado" | escrever **A CPU sobe** e o motivo na entrada nova do CHANGELOG |
| usa num script um nome que não existe, repete uma chave ou deixa código que nunca roda | falha em "Análise dos scripts do HISE" | — |
| faz uma tela dar erro ao abrir ou cola textos no STAGE ou na BOUTIQUE | falha em "Todas as telas abrem"; as imagens ficam no resultado da rodada | — |
| deixa um botão, knob, seletor ou lista sem efeito, coberto por outro, ou o STAGE mostrando um valor que não é o que vale | falha em "Todos os botões funcionam", com a tela e o botão | — |
| faz um programa abrir com o piano, a amostra ou o nome de outro | falha em "IMPORTAR TUDO, STORE e SAVE PROG gravam cada programa" | — |
| faz o KV não abrir no SETTINGS, ou a lista do OTIMIZAR O PC não aparecer | falha em "Abertura no SETTINGS, com o OTIMIZAR O PC" | — |
| faz uma curva de força calar uma nota, tocar mais fraco com mais força ou perder a escolha do teclado | falha em "Curva de força do SEU TECLADO" | — |
| faz as luzes ou os visores pararem, ou animarem na tela fechada | falha em "Luzes do STAGE e visores da BOUTIQUE ao vivo" | — |
| faz o IMPORTAR TUDO, o STORE ou o SAVE PROG perder ou trocar um programa | falha em "IMPORTAR TUDO, STORE e SAVE PROG gravam cada programa" | — |
| faz um botão aparecer cortado, porque a imagem é maior que o espaço dele | falha em "Todas as telas abrem", com o nome do botão | — |
| muda uma correção do HISE que não entra mais no código do 4.1.0 | falha em "Corrigir-HISE.ps1 no codigo do HISE 4.1.0" | — |
| corta a sombra ou o brilho de um botão | falha em "Nenhuma sombra ou brilho dos botões cortado" | — |
| muda a tabela do motor sem gerar de novo o `KVParams.js` e o `kv_engine.h` | falha em "iguais à tabela do motor" | rodar o `gen_hise.py` |
| usa uma dependência com falha de segurança conhecida | falha em `cargo audit` | — |

## Rodada de qualidade de uma versão

Cada PR passa sozinho; o defeito costuma aparecer na soma. Antes de levar uma versão ao PC:

1. `python3 tools/qa/conjunto.py claude/ramo-1 claude/ramo-2 ...` junta os ramos num lugar temporário, na ordem, e
   mostra conflitos, versões fora de ordem e linhas da planilha que voltariam atrás.
2. Com os ramos juntos: `kv-golden hashes` contra o main, `blocos`, `simd`, `trocas 200`, `cargo test --release`,
   `node tools/qa/testar-telas.js`, `node tools/qa/testar-botoes.js`, `tools/qa/cpu.sh` e `tools/qa/simd-inteiro.sh`.
3. Leitura do que os PRs mudam, procurando o que um estraga no outro.
4. O defeito achado vai para a conversa do PR dele e volta ao passo 1 depois de corrigido.
5. No PC: `build/Atualizar-Tudo.ps1`. O som e o toque quem aprova é o Kalvin.
6. A linha da rodada entra na tabela abaixo.

## Como rodar aqui

```
npm ci --prefix tools/qa                 # uma vez
node tools/qa/analisar-scripts.js        # scripts do HISE (nomes errados e as armadilhas do HISE que o .exe não acusa)
node tools/qa/testar-telas.js telas      # abre todas as telas e grava as imagens na pasta telas
node tools/qa/testar-botoes.js           # clica em tudo, em todas as telas (uns 2 minutos)
node tools/qa/testar-botoes.js organ     # só as telas com "organ" no nome
node tools/qa/testar-aovivo.js           # luzes do STAGE e visores da BOUTIQUE, com um motor de mentira
node tools/qa/testar-sobreposicao.js     # nada do STAGE por cima do EDITAR, do SETTINGS, da BOUTIQUE nem das listas, com tudo tocando
node tools/qa/testar-programas.js        # IMPORTAR TUDO, STORE e SAVE PROG gravam, e cada programa abre com os seus timbres
node tools/qa/testar-fabrica.js         # os programas de fábrica (bancos K): dados, módulos usados, abrir, STORE, lista e busca
node tools/qa/testar-abertura.js         # abre no SETTINGS, otimiza o PC e mostra o que pesa
node tools/qa/testar-teclado.js          # curvas de força do SEU TECLADO: tabela, listas e volta ao abrir
python3 tools/qa/sombras.py              # sombras e brilhos dos botões cortados (numpy e pillow)
powershell -File tools\qa\testar-corrigir-hise.ps1   # no Windows: as correções entram no HISE 4.1.0 e se desfazem
tools/qa/cpu.sh                          # CPU contra o main (precisa do valgrind)
tools/qa/simd-inteiro.sh                 # contas em SIMD dentro da rotina AVX2 (Linux)
```

## O que não é coberto

- **HISE de verdade:** o simulador roda os scripts e imita os cliques e o arrastar, mas não a janela, o
  desenho dos componentes prontos do HISE (lista do driver de áudio, por exemplo), o ASIO nem o `.exe`.
- **Ouvido:** a máquina diz se o som mudou, não se ficou melhor.
- **C++ do nó e do HISE:** só é compilado no PC.

## Alertas do CodeQL

Os alertas ficam em Security > Code scanning e não travam o PR. Cada um é lido no código antes de mexer:

- **Falha de verdade:** correção em PR, com teste.
- **Alarme falso:** se um nome ou um teste confunde a análise, ele muda, desde que o som fique igual bit a bit. Senão, o alerta
  é fechado no GitHub com o motivo escrito.

Em 22/12/2026 a primeira análise deu 8 alertas, todos falsos: 7 "Hard-coded cryptographic value" nos pianos elétricos
(`ep.rs`) e no CP-70/CP-80 (`cp.rs`), porque o número que separa os sorteios de cada tecla se chamava `salt`, e 1
"Access of invalid pointer" num teste (`lib.rs`) que não conferia se o motor abriu. Evitar `salt`, `key`, `password` e
`nonce` como nome de coisas do som.

## Rodadas

| Data | O que foi conferido | Resultado | Defeitos achados |
|---|---|---|---|
| 22/12/2026 | PRs #102, #103, #105 e #106 juntos, sobre a 0.32.0 (seria a 0.32.3) | 257 testes, 500 histórias sorteadas e 741 casos de SIMD certos; os 1797 cenários da 0.32.0 iguais bit a bit; nenhum tamanho de bloco fora da tolerância; CPU -0,1%; 51 telas sem erro. Falta o PC | Nenhum no motor nem nas telas. Conflitos só em documentos e no número da versão. O #103 e o #106 entraram no main no mesmo dia |
