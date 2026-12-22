# KV Stage: relatório de andamento da auditoria técnica

| | |
|---|---|
| **Projeto** | KV Stage (instrumento de palco em HISE 4.1.0 com motor próprio em Rust) |
| **Repositório** | `kalvinviana/kv-stage` |
| **Data** | 21/12/2026 (horário de Brasília), atualizado a cada entrega |
| **Versão no main** | 0.29.0 (PR #87, commit 52312dd); a última publicada é a 0.28.0 (build 196) |
| **Base do trabalho** | Auditoria técnica consolidada v2.0, tabela "KV Stage: tarefas comparadas com o Git" e o plano em 9 etapas "KV Stage: plano para concluir a auditoria e as tarefas" (17/12/2026) |
| **Elaborado por** | Claude (código, medições e documentação), com os testes no PC feitos por Kalvin Viana |

---

## 1. Resumo executivo

Desde a auditoria v2.0 (16/12/2026), o KV Stage passou da versão 0.13.0 para a 0.29.0 (22/12), com as entregas listadas na seção 4. Os problemas reais que a auditoria, as medições e os testes no PC acharam no motor de som estão corrigidos:

1. **Lentidão no silêncio (denormais):** com a FITA ou o TRAFO ligados, o motor ficava até 17 vezes mais lento depois de soltar as notas. Corrigido na 0.14.0: de cerca de 183 para 12 µs por bloco.
2. **Pico sem proteção:** um acorde forte com piano, synth e órgão chegava a +5 dBFS e a placa cortava seco. Corrigido na 0.14.0: a saída nunca passa de 0 dBFS.
3. **Chiado metálico do AMP nos agudos:** com a SOBREAMOSTRAGEM DESLIGADA (o padrão), a válvula do AMP dos efeitos serrilhava nas notas agudas. Corrigido na 0.17.0: de -66 para -90 dB abaixo da nota, ou seja, inaudível.
4. **Seções fora de tempo:** com a sobreamostragem ou o AMP, cada seção saía com um atraso diferente e a soma perdia médio (-3 dB em 403 Hz). Corrigido na 0.17.1 (correção 6.2).
5. **Estalo ao trocar a SOBREAMOSTRAGEM tocando** (achado no PC em 18/12). Corrigido na 0.17.2: a troca acontece num silêncio de ~13 ms.
6. **Chiado rápido na MAX com tudo ligado** (achado no PC em 18/12). O `diag.txt` mostrou 101 blocos de áudio passando de 100% do tempo (pior 167%), mais quando o navegador pesa. O motor rodava num núcleo só. Na 0.18.0 (PR #46, juntada) ele se divide entre os núcleos: o mesmo cenário cai de 68% para 28% do tempo real na nuvem, com o som idêntico bit a bit.

No PC de palco, a última versão conferida é a 0.18.7 (build 153, em 20/12); as medidas deste parágrafo são da 0.18.0 (`kv_nord.dll` build 127, commit 6e38142, 18/12). Com a SOBREAMOSTRAGEM DESLIGADA e tudo ligado, o motor usa 26,6% de um núcleo e nenhum bloco atrasa. Na MAX com todas as camadas, os blocos acima de 100% caíram de 101 em 176 s (0.17.2) para 6 em 138 s (0.18.0); a média ficou parecida (43,1%), e a 0.18.1 mostra no `diag.txt` se os núcleos extras estão trabalhando. O `.exe` do PC ainda é o de 15/12 (a tela mostra 0.11) e precisa ser gerado de novo no HISE. O som com o ASIO da UR22 voltou a funcionar.

Ainda faltam: as outras correções da Etapa 6 (6.1 e 6.2 feitas), o X que não fecha o programa (depende da sessão do Claude no PC, a partir de 21/12/2026), os testes de escuta e de longa duração no PC e as decisões listadas na seção 9.

---

## 2. Escopo e método

**Escopo.** Todos os achados da auditoria v2.0 e as 34 tarefas que faltavam na tabela de tarefas, organizados em 9 etapas: preparar o PC, destravar, ferramentas de teste, pendências antigas, medições no PC, correções de código, escuta, decisões e teste de várias horas.

**Regras de trabalho.**
- Cada correção de código é uma PR separada, com versão nova, testes automáticos e build no GitHub, e só entra no main com o "Sim, junta" do Kalvin.
- Depois de cada mudança juntada, o PC é atualizado com os comandos da seção 11, e a saída é conferida para pegar erros de sincronização.
- Mudanças que alteram o som precisam ser ouvidas no PC.

**Como as medições foram feitas.**
- **Na nuvem (máquina de 4 núcleos):** testes automáticos do motor (185 testes, mais o teste de "nenhuma alocação no áudio" com 209 cenários), `kv-golden` (159 cenários gravados e comparados bit a bit e por banda de frequência), `kv-aliasing` (serrilhado de cada estágio), `kv-bench` e `kv-engine-teste` (uso de CPU). Os números de CPU daqui não valem para o PC de palco, só para comparar uma versão com a outra.
- **No PC de palco:** `diag.txt` do programa (taxa, bloco, tempo por bloco), `kv-engine-teste.exe` e a escuta dos arquivos WAV que ele grava.

---

## 3. Achados da auditoria e situação de cada um

| # | Achado | Como foi confirmado | O que foi feito | Versão | Situação |
|---|---|---|---|---|---|
| A1 | Denormais na FITA e no TRAFO deixam o motor lento no silêncio | Medido: FITA 161 µs e TRAFO 135 µs por bloco no silêncio, contra 9 µs sem eles | FTZ/DAZ só durante o bloco do motor e limpeza nos filtros da fita e do trafo | 0.14.0 | **Feito** |
| A2 | Soma das camadas sem limitador | Medido: piano + synth + órgão, acorde de 10 notas na força máxima, pico +5,0 dBFS, 3,6% das amostras acima de 0 dBFS | PROTEÇÃO DE PICO no fim do master (age acima de -1 dBFS) | 0.14.0 | **Feito.** Baixar os volumes internos é a decisão 8.11 |
| A3 | Serrilhado do AMP dos efeitos com a SOBREAMOSTRAGEM DESLIGADA | Medido: -57 dB a 3520 Hz e -66 dB a 1760 Hz com drive alto | Válvula do AMP sempre a 4x | 0.17.0 | **Feito** (detalhes na seção 6) |
| A4 | Serrilhado da FITA com drive alto em notas agudas | Medido: -65 dB a 1760 Hz e -26 dB a 3520 Hz com +12 dB de drive | Curva da fita a 2x (correção 6.4) | — | **Pendente** |
| A5 | Seções com atrasos diferentes (sobreamostragem) | Leitura do código: 36 amostras a 4x e 31 a 2x, a 48 kHz | Alinhar o atraso entre as seções (correção 6.2) | 0.17.1 | **Feito** |
| A10 | Estalo ao trocar a SOBREAMOSTRAGEM tocando (achado no PC) | Medido: salto de ~8 vezes o passo normal da onda; já existia na 0.17.0 | Volume desce, troca no silêncio, espera os filtros e volta (~13 ms) | 0.17.2 | **Feito** |
| A11 | Chiado rápido na MAX com tudo ligado (achado no PC) | `diag.txt` do PC: 101 blocos acima de 100%, pior 167%; nuvem: o synth com 4 camadas é 58% de 69% | Motor dividido entre os núcleos do processador | 0.18.0 | **Feito** (no PC: 6 blocos acima de 100% em 138 s; a 0.18.1 confere os núcleos) |
| A6 | Troca de IR pode estalar | Leitura do código | Troca de IR suave (correção 6.3) | — | **Pendente** (precisa dos IRs em `C:\KV\IR`) |
| A7 | Medir o tempo por bloco em vez da média de CPU | Pedido da auditoria | Tempo médio e pior bloco no `diag.txt` | 0.15.0 | **Feito** |
| A8 | Alocações e travas no áudio | Leitura e teste automático | Motor sem pedir memória durante o som, teste de 209 cenários no GitHub | 0.13.0 | **Feito** (antes da auditoria) |
| A9 | TRAFO, CALOR, DELAY e ring mod com sobreamostragem | Medido: já ficam entre -80 e -104 dB sem ela | Nenhuma mudança necessária | — | **Fechado por medição** (decisão 8.6) |

**Pontos em que a auditoria errou**, confirmados por medição: as estimativas de CPU estavam de 20 a 50 vezes altas (a fita custa cerca de 0,1% de um núcleo, não 5 a 20%). O teste mínimo sugerido (440 Hz, harmônicos 2 a 5) não acha o serrilhado, que só aparece em notas agudas. O atraso da sobreamostragem não é N/8. O coeficiente do integrador a 4x é a^(1/4), não a^4. O comparativo completo, item por item, fica fora do repositório, na pasta do projeto `kv-stage-auditoria/`.

---

## 4. Versões entregues desde a auditoria

| Versão | Data | PR | Commit | Build | O que entrou |
|---|---|---|---|---|---|
| 0.14.0 | 16/12 | #35 | 727397a | 104 | Fim da lentidão no silêncio (A1) e proteção de pico (A2) |
| 0.15.0 | 17/12 | #36 | 4a0dbb6 | 106 | Ferramentas de medir no PC (`kv-bench`, `kv-golden`, `kv-aliasing`), tempo por bloco no `diag.txt`, atualizador `build/Atualizar-KV.ps1` |
| 0.15.1 | 17/12 | #37 | e39f6ff | — | Teclado de 88 teclas ocupando o quadro inteiro; botões de efeito que não mudavam nada |
| 0.16.0 | 17/12 | #38 | ac442ab | 111 | Synth com 4 colunas (SYN A a D) |
| 0.16.1 | 17/12 | #39 | 95aa694 | 113 | SETTINGS sempre na frente (primeira tentativa para a coluna SYN D) |
| 0.16.2 | 17/12 | #40 | 9688bc3 | 115 | Coluna SYN D escondida com os menus abertos (segunda tentativa) |
| 0.16.3 | 17/12 | #41 | 9d08a17 | 117 | Coluna SYN D atrás dos menus, pela ordem das peças no projeto do PC (causa real) |
| 0.17.0 | 17/12 | #42 | 158bcb8 | 119 | Válvula do AMP sempre a 4x (A3, correção 6.1) |
| 0.17.1 | 18/12 | #44 | 418daca | 121 | Seções e camadas alinhadas no tempo (A5, correção 6.2) |
| 0.17.2 | 18/12 | #45 | a73d7b1 | 123 | Sem estalo ao trocar a SOBREAMOSTRAGEM tocando (A10, achado no PC) |
| 0.18.0 | 18/12 | #46 | d45bf3a | 125 | Motor dividido entre os núcleos do processador (A11, chiado na MAX) |
| sem versão | 18/12 | #47 | 6e38142 | 127 | Otimizador do Windows (`build/Otimizar-Windows.ps1`) |
| 0.18.1 | 19/12 | #48 | 2a28dc6 | 129 | `diag.txt` com versão, núcleos e trabalhos dos núcleos extras |
| 0.18.2 | 19/12 | #49 | 1a95dfe | 131 | ASIO ocupado pelo navegador: tenta de novo e passa para o Windows Audio com aviso |
| sem versão | 19/12 | #50 | b34ba3a | 133 | Atualizador instala a dll AVX2 quando o processador tem AVX2 (mesmo som, até 11% mais rápida) |
| sem versão | 19/12 | #51 | dd9b029 | 135 | AVX2 conferido direto no processador (`kv-cpu.exe`), com a pergunta ao Windows de reserva |
| sem versão | 19/12 | #52 | 6e9d34f | 139 | Um comando para testar o PC (`build/Testar-KV.ps1`): som igual ao oficial bit a bit, CPU por cenário, diag.txt e .exe, num relatório só |
| sem versão | 19/12 | #53 | 42c2bbd | 141 | `Testar-KV.ps1 -Limpar`: fecha o que atrapalha antes de medir; aviso falso do navegador corrigido; avisos de Windows Update e bateria |
| 0.18.3 | 19/12 | #54 | 779856a | 143 | Núcleos extras presos em núcleos físicos diferentes (`KV_NUCLEOS_FIXOS`, desligado), com a medida soltos x presos no teste do PC (no PC, soltos ganharam) |
| 0.18.4 | 19/12 | #55 | caad722 | 145 | Mesmo som com qualquer tamanho de bloco (correção 6.5): rampa das camadas na grade de 256 e ruído do Rhodes/Wurlitzer por nota, conferido pelo `kv-golden blocos` no GitHub |
| 0.18.5 | 19/12 | #56 | 29928c7 | 147 | 75 cenários novos (CP-70 e CP-80, botões do piano, Rhodes, Wurlitzer e Clavinet, registros e percussão do órgão, efeitos do piano e do órgão), 510 assinaturas; CP e Clavinet corrigidos para soar igual com qualquer bloco |
| 0.18.6 | 19/12 | #57 | 31f35b5 | 149 | Synth uns 15% mais leve na SOBREAMOSTRAGEM MÁXIMA (canais esquerdo e direito juntos nos pontos a 4x de cada voz), mesmo som nas 510 assinaturas; no PC, o cenário mais pesado de 52,3% para 44,7% |
| sem versão | 19/12 | #58 | 02552ca | 151 | `Testar-KV.ps1 -Limpar` espera até 15 s antes de dizer que um programa não fechou (o aviso "nao fecharam: chrome" aparecia com o Chrome já fechado) |
| 0.18.7 | 19/12 | #59 | ed3bbb7 | 153 | Válvula do AMP e synth na ECONÔMICA com os canais esquerdo e direito juntos: ECONÔMICA uns 11% mais leve, MÁXIMA uns 3%, mesmo som nas 510 assinaturas; no PC, a ECONÔMICA de 40,0% para 35,3% |
| sem versão | 20/12 | #60 | 0aa7a6d | — | Item 6.7 fechado por medição: o CALOR pesa uns 1% de um núcleo no total e a FITA uns 0,15% (só documentos) |
| 0.18.8 | 20/12 | #61 | c400010 | 155 | Versão do KV Stage gravada dentro de cada programa, com aviso ao abrir um programa de versão mais nova (6.9) |
| 0.19.0 | 20/12 | #62 | 0e9ff7f | 157 | Marcas de alteração (*) no programa, nas seções e nas camadas |
| 0.19.1 | 21/12 | #73 | 0942520 | 169 | O que dava para fazer sem o PC: defeito dos núcleos corrigido, leitores de arquivos Nord blindados, CRC dos backups, texto do SETTINGS, ficha de CPU (6.8), comparação do som a cada build (6.6) |
| sem versão | 21/12 | #63 a #68 | d8d4d5f a 11f18a0 | — | Matriz de testes, roubo de vozes, política de compatibilidade de presets, CI com clippy e licenças, relatório do kv-golden, documentos do plano |
| 0.20.0 | 21/12 | #69 | 77c9ecc | — | Motores FORMANTES, BANCO DE FILTROS, ACOPLADOS e RUÍDO (publicada junto com a 0.21.0) |
| 0.21.0 | 21/12 | #72 | 07b02f6 | 178 | Motor RESSÍNTESE (parciais de gravações reais) |
| sem versão | 21/12 | #70 e #71 | 9d29058 | 181 | Pedal de overdrive no AMP (PEDAL OD) e formas MISC ESaw e ESquare no ANALOG |
| 0.21.1 | 21/12 | #80 | b3e1ba3 | 189 | `kv-golden` com roteiros e piano de amostras; análise dos pianos |
| 0.22.0 a 0.26.0 | 21/12 | #74 a #78 | 0a8055e | 194 | WAVETABLE sem degrau de brilho, FM 4 op com ajustes por operador, PHASE DIST, ENSEMBLE e DCO, ANALOG com menos serrilhado (entraram no main junto com a PR #79) |
| 0.27.0 | 21/12 | #79 | 0a8055e | 194 | Tela Boutique igual ao esboço 3 (6.12) |
| 0.28.0 | 21/12 | #81 | 76100d9 | 196 | Ano / modelo dos Rhodes, Wurlitzer e Clavinet (3 parâmetros novos; recompilar o nó) |
| sem versão | 21 e 22/12 | #83 a #86 | 026a28d a b0a9716 | — | Pendências, planilha de tarefas e README (só documentos) |
| 0.29.0 | 22/12 | #87 | 52312dd | — | Telas sem textos colados e BOUTIQUE que se ajusta à janela (só scripts; gerar o .exe) |

O histórico completo, com cada detalhe, está no [CHANGELOG.md](../CHANGELOG.md).

**Sobre a coluna SYN D (0.16.1 a 0.16.3).** A coluna aparecia por cima do menu SETTINGS no PC. A causa estava fora do repositório: o projeto do HISE no PC guarda a lista das peças da tela em `XmlPresetBackups/KVStageUIData/KVStageDesktop.xml`, e essa lista era de 15/12, sem as 5 peças da coluna nova. O HISE põe as peças que faltam no fim da lista, ou seja, na frente de tudo. A 0.16.3 corrige a lista pelo atualizador (com cópia de segurança), e o Kalvin confirmou no PC que a coluna ficou atrás do menu.

---

## 5. Testes no PC de palco

| Teste | Resultado | Situação |
|---|---|---|
| Versão instalada | `kv_nord.dll` 0.18.2 build 131 (1a95dfe), atualizada em 19/12 (backup em `C:\KV\backup\20261218-2218`). `.exe` gerado de novo no HISE em 19/12 | Ok; falta conferir a versão na tela e o `diag.txt` na MAX |
| Gerar o `.exe` no HISE (2.3, 19/12) | O export parou em "Hardcoded FX Sanity check failed / Missing parameter: PianoBodyIR": o projeto tinha aberto sem a dll do efeito compilada, e o HISE guardou os parâmetros antigos. Compilar a dll, salvar, fechar e abrir o HISE de novo resolveu | Ok |
| `build/Otimizar-Windows.ps1` (18/12) | Ligou o Alto desempenho, desligou a suspensão do USB, avisou do Chrome e do Edge abertos e abriu o KV Stage com prioridade alta; `-Desfazer` voltou tudo | Ok |
| Som com o ASIO da UR22 | Toca normalmente ("Ouço o som") | Ok (pendência antiga resolvida) |
| `diag.txt` | 48 kHz, bloco de 480 amostras (10 ms), pior bloco 33% do tempo disponível, 6% com piano tocando, nenhum bloco atrasado | Ok |
| Alinhamento das seções (0.17.1) | Atualizado e tocando | Ok |
| Trocar a SOBREAMOSTRAGEM tocando | Na 0.17.1 estalava; na 0.17.2 se ouve só uma pausa curta | Ok (pausa esperada) |
| MAX com todas as camadas de cada seção (18/12) | Chiado rápido às vezes, mais ao usar o navegador. `diag.txt` (176 s, 16 notas): média 40,6%, pior do último segundo 53,5%, 101 blocos acima de 100% desde que abriu, pior 167% | **Melhorou muito na 0.18.0**: `diag.txt` na MAX com tudo (138 s, 281 notas): média 43,1%, pior do último segundo 79,2%, 6 blocos acima de 100%, pior 114,6%. A 0.18.1 mostra se os núcleos extras estão trabalhando |
| Coluna SYN D | Atrás do EDITAR e do SETTINGS | Ok |
| Teclado da tela | 88 teclas no quadro inteiro | Ok |
| `kv-engine-teste.exe` (Etapa 5.1) | Tudo ligado 26,6% de um núcleo (24,8% na segunda rodada); órgão B3 5,7%; pad do synth 14,4%; FM de 8 operadores 10,4%, no pior caso 26,1% | Ok, com folga |
| Escuta dos 4 WAV do teste | Nenhum estalo, corte ou chiado | Ok |
| ASIO com o navegador usando a UR22 | "ASIO could not be opened" e o programa não fecha no X; em 19/12 de novo, com o navegador aberto | **Na 0.18.2**: tenta o ASIO de novo e passa para o Windows Audio com aviso (falta o `.exe` novo e conferir no PC). O X é a 4.2 |

---

## 6. Correção 6.1 em detalhe: válvula do AMP sempre a 4x (0.17.0)

**Problema.** A válvula do AMP das cadeias de efeitos só rodava a 4x com a SOBREAMOSTRAGEM em ECONÔMICA ou MÁXIMA. Com a chave DESLIGADA, que é o padrão, as notas agudas com drive alto ganhavam um chiado metálico (serrilhado).

**Mudança.** A válvula passa a rodar sempre a 4x, com qualquer valor da SOBREAMOSTRAGEM. O pré-filtro, o gabinete e o EQ continuam na taxa normal, porque são lineares e não serrilham. Só a `kv_nord.dll` muda; os scripts e os 801 parâmetros são os mesmos.

| Medição | Antes | Depois |
|---|---|---|
| Serrilhado, lá 6 (1760 Hz), drive no máximo, SOBREAMOSTRAGEM DESLIGADA | -65,8 dB | **-90,1 dB** |
| Serrilhado, AMP SMALL | -93,1 dB | -93,7 dB |
| `kv-golden`, cenários idênticos bit a bit | — | 154 de 159 |
| `kv-golden`, os 5 cenários com o AMP | — | Diferem só pelo atraso; volume +0,00 dB; maior diferença em qualquer banda 0,03 dB |
| CPU com as 4 cadeias de efeitos cheias (nuvem) | ~14% | ~15% de um núcleo |
| Testes automáticos | — | 185 testes e o teste sem alocação passaram; scripts do HISE sem problemas |

**Efeito colateral conhecido.** A cadeia com o AMP ligado sai 36 amostras (0,75 ms a 48 kHz) depois das outras. Isso já acontecia com a SOBREAMOSTRAGEM ligada. A correção 6.2 (0.17.1) alinha esse atraso com as outras cadeias em uso.

**Teste no PC.** Depois de atualizar: synth com AMP, drive alto, SOBREAMOSTRAGEM DESLIGADA, tocar o lá 6. Passa se o chiado metálico some e o som do AMP continua o mesmo nas notas médias e graves.

---

## 7. Situação do plano por etapa

| Etapa | Descrição | Situação |
|---|---|---|
| 1 | Preparar o PC uma vez | **Feita em parte.** Cópias antigas movidas para `C:\KV\backup\antigos`; o projeto do HISE passou a usar `hise/Scripts`. Falta anotar o PC (1.4) |
| 2 | Destravar: sincronizar, recompilar, gerar o .exe | **Em parte.** Sincronização feita (0.16.3) e `.exe` novo gerado (2.3, 19/12). Falta conferir tudo no `.exe` (2.4) e levar para o Git o que só existe no PC (2.5) |
| 3 | Ferramentas para testar sem o Claude | **Feita** (0.15.0). Desde 19/12 um comando só roda todas e dá a nota: `build/Testar-KV.ps1` |
| 4 | Pendências antigas | 4.1 som no ASIO: **resolvido**; conflito com o navegador: contorno conhecido. 4.2 X que não fecha: **espera 21/12**. 4.3 synth mudo e 4.4 tirar a UR22 tocando: **testes pendentes** |
| 5 | Medir no PC | 5.1 **feita**. 5.2 CPU no HISE: **começada** (MAX com tudo ligado, 18/12: blocos atrasados, levou à 0.18.0). 5.3 silêncio, 5.4 pico, 5.5 taxas: **pendentes**. 5.6 `kv-bench` e `kv-aliasing`: o `build/Testar-KV.ps1` roda os dois e grava no relatório; primeira rodada no PC em 19/12 (build 139, com o Chrome aberto): som igual nos 419 cenários, tudo na MAX com bloco 480 a 56%, 96 kHz a 114%; repetido com `-Limpar` (build 141): o mais pesado 54% (antes 73% com o Chrome aberto); na 0.18.3 (build 143, `-Limpar`): 9 OK, 2 ATENCAO, 0 FALHOU, núcleos soltos 61% contra 64% presos, e tocando na MAX com o `.exe` novo nenhum bloco acima de 100% (o pior 85,8%), som limpo no ouvido do Kalvin |
| 6 | Correções de código, uma PR por vez | 6.1 **feita** (0.17.0), 6.2 **feita** (0.17.1). Fora da lista, achados no PC: estalo da troca (0.17.2) e núcleos (0.18.0). As outras na seção 8 |
| 7 | Ouvir e conferir | **Pendente** |
| 8 | Decisões | **Pendentes** (seção 9) |
| 9 | Teste de várias horas e versão candidata | **Pendente** (é a última) |

---

## 8. Pendências e próximos passos

### Correções de código (Etapa 6)

| Item | O que é | Precisa antes | Situação |
|---|---|---|---|
| 6.1 | Válvula do AMP sempre a 4x (A3) | Nada | **Feita** na 0.17.0 |
| 6.2 | Alinhar o atraso entre as seções (36 amostras) | Nada | **Feita** na 0.17.1 |
| extra | Troca da SOBREAMOSTRAGEM sem estalo (A10) | Nada | **Feita** na 0.17.2 |
| extra | Motor dividido entre os núcleos (A11) | Nada | **Feito** (0.18.0) |
| extra | Otimizador do Windows (`build/Otimizar-Windows.ps1`) | Nada | **Feito** (PR #47, 6e38142; testado no PC) |
| extra | Um comando de testes com relatório (`build/Testar-KV.ps1`) e o som do PC comparado com o oficial, bit a bit | Nada | **Feito**. Rodado no PC em 19/12: 7 OK, 2 ATENCAO, 0 FALHOU; com `-Limpar` (build 141) 8 OK, 2 ATENCAO, 0 FALHOU |
| 6.3 | Troca de IR suave, sem estalo | IRs em `C:\KV\IR` (7.1) | Espera os IRs |
| 6.4 | Curva da fita a 2x (A4) | Medição 5.2 | Espera a 5.2 |
| 6.5 | Testes automáticos com buffers de 32 a 512 e taxas de 44,1 a 96 kHz | Nada | **Feita** (PR #52 e 0.18.4): o `kv-golden hashes` e o kv-bench rodam com 44,1 e 96 kHz e blocos de 32 a 512; o `kv-golden blocos` confere no GitHub que o som é o mesmo entre blocos diferentes (1026 comparações, a pior a -95,7 dB do sinal); dois casos que mudavam com o bloco foram corrigidos (rampa das camadas e ruído do Rhodes/Wurlitzer); na 0.18.5, com 75 cenários novos de todos os instrumentos (1476 comparações), mais dois (CP-70/CP-80 e Clavinet) |
| 6.6 | Testes que não mudam o som (limites, roubo de vozes, comparação com o som anterior) | Nada | **Feita** (PR #52 e 0.19.1): cenários de limites e de roubo de vozes no kv-golden e no kv-bench; um cenário por algoritmo do FM; a cada build o GitHub lista os cenários cujo som mudou desde o último publicado; leitores testados com arquivos estragados |
| 6.7 | Pequenos ganhos de CPU no CALOR e na FITA, com som idêntico | Etapa 3 (feita) | **Fechado por medição** (20/12): o CALOR gasta uns 0,25% de um núcleo em cada um dos 4 lugares onde vem ligado (piano, synth, órgão e master), uns 1% no total, e a FITA uns 0,15% quando ligada; deixar os dois mais leves ganharia no máximo meio ponto. O mesmo tipo de ganho foi feito onde pesava: no synth da MÁXIMA (0.18.6, uns 15% a menos) e no AMP e na ECONÔMICA (0.18.7, uns 11% a menos na ECONÔMICA), com som idêntico |
| 6.8 | Medir e anotar a CPU de cada efeito e de cada voz | Etapa 3 (feita) | **Feita na nuvem** (0.19.1): `kv-bench ficha`, resultado em `docs/cpu-ficha.md`; falta rodar no PC (uns 30 min) |
| 6.9 | Versão gravada dentro do preset | Nada | **Feita** na 0.18.8 (cada programa guarda a versão que o gravou; aviso ao abrir um programa de versão mais nova); falta o teste no PC |
| 6.10 | Registrar as decisões e o atraso de cada seção em `docs/decisoes.md` | Decisões da seção 9 | Espera decisões |
| 6.11 | Visual do EDITAR (seletores e visor preto) | Foto ou desenho do Kalvin | Espera material |
| 6.12 | Tela Boutique a partir do esboço 3 | Decisão sobre a Boutique | **Feita** (0.27.0, igual ao esboço 3, `KVBoutique.js`, o que o motor não faz em cinza); falta conferir no PC |
| 6.13 | Ler presets do Electro 6, Piano 4/5, Grand 2 e Wave 2 | Arquivos de exemplo | Espera arquivos |
| 6.14 | Direção e oitavas do arpejo e afinação fina do `.ns4p` | 2 ou 3 arquivos `.ns4p` | Espera arquivos |
| 6.15 | Correções que saírem das Etapas 4 e 5 | Dados do PC | Espera testes |
| 6.16 | Juntar as duas cópias dos scripts (`Scripts/` e `hise/Scripts/`) | Decisão 8.10 | Espera decisão |
| 6.17 | Modos novos de síntese | Etapa 5 e decisão 8.5 | **Começada** a pedido do Kalvin (0.20.0 e 0.21.0): FORMANTES, BANCO DE FILTROS, ACOPLADOS, RUÍDO e RESSÍNTESE; falta ouvir no PC |

### Problemas em aberto no PC

- **Navegador pesando durante o show.** Trocar de página no navegador tira tempo do processador; na 0.17.2 isso fazia blocos atrasarem na MAX. A 0.18.0 dá aos núcleos extras a prioridade de áudio do Windows. Mesmo assim, o melhor no palco é deixar o navegador fechado e o Windows em "Melhor desempenho" com o carregador ligado. O `build/Otimizar-Windows.ps1` faz esses ajustes de energia e USB, avisa do navegador e abre o KV Stage com prioridade alta; `-Desfazer` volta tudo.
- **ASIO ocupado pelo navegador.** Se o navegador estiver tocando som pela UR22 quando o KV abre, o ASIO não abre. Na 0.18.2 o KV tenta de novo e, se não der, toca pelo Windows Audio na UR22 (um pouco mais de atraso) e avisa; SETTINGS > TENTAR ASIO volta. Para evitar de vez: escolher outro aparelho na saída de som do Windows, ou deixar a UR22 a 48000 Hz sem modo exclusivo.
- **O X não fecha o programa** (4.2). A correção é no HISE compilado no PC e depende da sessão do Claude no PC, que volta em 21/12/2026. Contorno: fechar pelo Gerenciador de Tarefas.
- **Texto do SETTINGS que confunde.** Corrigido na 0.19.1: o aviso diz se o velho é o programa (gerar o `.exe` no HISE) ou o motor (rodar o `Atualizar-KV.ps1`). Falta gerar o `.exe` para aparecer.

- **Núcleos extras repetindo um trabalho** (achado em 21/12, corrigido na 0.19.1): um núcleo atrasado podia rodar uma parte do som duas vezes no mesmo bloco, ou depois do bloco. Falta só gerar o `.exe` com a dll nova; vale prestar atenção se algum estalo que aparecia de vez em quando sumiu.

### Riscos

- Os números de CPU da nuvem não valem para o PC de palco (o notebook mediu cerca de 1,2 vez a nuvem). Toda decisão de CPU usa as medições do PC (Etapa 5).
- Cada mudança nos scripts do HISE só chega ao programa de palco quando o `.exe` é gerado de novo no HISE (como na 2.3, feita em 19/12).
- Com a proteção de pico sempre ligada, 72 de 159 cenários de teste passam de -1 dBFS e são segurados por ela. O som fica protegido, mas baixar os volumes internos (8.11) deixaria o som mais aberto.

---

## 9. Decisões pendentes do Kalvin

| # | Decisão | Sugestão |
|---|---|---|
| 8.1 | Quais motores do synth ganham melhorias de som primeiro | **Feito** a pedido do Kalvin: Wavetable, FM 4 op e Phase Dist (0.22.0 a 0.24.0), depois ENSEMBLE, DCO e ANALOG (0.25.0 e 0.26.0) |
| 8.2 | Ajustes próprios de cada filtro | Depois da Etapa 5 |
| 8.3 | Sobras do ND, sala limpa, histórico e licença | Conversar antes de apagar qualquer coisa |
| 8.4 | Marcas de versão (tags) no GitHub | Criar na versão candidata da Etapa 9 (só pelo site, o Claude não consegue) |
| 8.5 | Modos novos de síntese e ideias maiores | O Kalvin pediu os modos novos antes da Etapa 5 (6.17); ideias maiores ficam para depois |
| 8.6 | Itens fechados por medição | Aceitar como estão |
| 8.7 | Desejos da Boutique (EQ dinâmico, compressor de grupo, M/S) | Depois da tela montada (6.12) |
| 8.8 | Padrão da SOBREAMOSTRAGEM e do ZDF | Depois de ouvir (7.3) |
| 8.9 | AMP sempre a 4x | **Decidida: sim** (feito na 0.17.0) |
| 8.10 | Qual cópia dos scripts é a oficial | `hise/Scripts/` (já é a usada no PC) |
| 8.11 | Baixar os volumes internos | Ouvir o teste 5.4 antes |

---

## 10. Próximos passos, em ordem

O Kalvin pediu (21/12) fechar primeiro o que falta desta lista e só depois fazer os ajustes finos na modulação dos instrumentos.

1. Atualizar o PC para a versão do main, recompilar o nó no HISE (Export > Compile DSP networks as dll, salvar e reabrir) e gerar o `.exe` (2.3); conferir as marcas (*), a versão no programa (6.9) e a tela Boutique (6.12).
2. Rodar o `build/Testar-KV.ps1 -Limpar` e colar o relatório; a ficha de CPU no PC (6.8, uns 30 min) quando der.
3. Testes 4.2 a 4.4 e medições 5.2 a 5.6 no PC; com a 5.2, a correção 6.4 (fita a 2x).
4. Material do Kalvin: IRs em `C:\KV\IR` (6.3), arquivos de exemplo (6.13 e 6.14), foto ou desenho do EDITAR (6.11).
5. Decisões da seção 9 (PR #9, sobras do ND e licença) e o `docs/decisoes.md` (6.10).
6. Escuta e conferência (2.4 e Etapa 7), teste de várias horas e versão candidata (Etapa 9).

---

## 11. Como atualizar o PC depois de cada mudança

Feche o HISE e rode no PowerShell:

```powershell
cd C:\KV\kv-stage; git pull --ff-only origin main; if ($?) { powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-KV.ps1 }
```

O `git pull` vem antes porque o PowerShell lê o script inteiro ao começar: sem ele, a versão nova do atualizador só valeria na rodada seguinte. O atualizador guarda uma cópia do que existe em `C:\KV\backup`, baixa a `kv_nord.dll` do ramo `builds`, copia os scripts para `C:\KV\KVStage` e baixa as ferramentas para `C:\KV\ferramentas`. Depois, abra o HISE e confira a versão no SETTINGS. Cole a saída no chat para conferir se houve erro de sincronização.

---

## 12. Referências

- [CHANGELOG.md](../CHANGELOG.md): o que mudou em cada versão, com PR e commit.
- [docs/P0-sobreamostragem.md](P0-sobreamostragem.md): onde há sobreamostragem e quanto serrilhado cada estágio tem.
- [docs/threads-e-alocacoes.md](threads-e-alocacoes.md): motor sem pedir memória durante o som.
- [docs/plano-mestre-status.md](plano-mestre-status.md): quadro do plano mestre (STAGE e BOUTIQUE).
- [docs/decisoes.md](decisoes.md): decisões de cada parte.
- [build/Atualizar-KV.ps1](../build/Atualizar-KV.ps1): atualizador do PC.
- [build/Otimizar-Windows.ps1](../build/Otimizar-Windows.ps1): prepara o Windows para tocar (e `-Desfazer`).
- Ferramentas no ramo `builds`: `kv_nord.dll`, `kv-engine-teste.exe`, `kv-bench.exe`, `kv-golden.exe`, `kv-aliasing.exe`, `kv-nord-teste.exe`, `kv-nord-info.exe`, `kv-biblioteca.exe`.
