# KV Stage: relatório de andamento da auditoria técnica

| | |
|---|---|
| **Projeto** | KV Stage (instrumento de palco em HISE 4.1.0 com motor próprio em Rust) |
| **Repositório** | `kalvinviana/kv-stage` |
| **Base do trabalho** | Auditoria técnica consolidada v2.0, tabela "KV Stage: tarefas comparadas com o Git" e o plano em 9 etapas "KV Stage: plano para concluir a auditoria e as tarefas" (17/12/2026) |
| **Elaborado por** | Claude (código, medições e documentação), com os testes no PC feitos por Kalvin Viana |

As tabelas entre `<!-- nome:inicio -->` e `<!-- nome:fim -->` são geradas por `tools/tarefas/gerar.py` a partir da [planilha](tarefas/KV-Stage-Tarefas.xlsx) (abas Tarefas, Auditoria e Testes no PC) e do [CHANGELOG](../CHANGELOG.md). Não editar à mão. O resto do texto é escrito.

<!-- situacao:inicio -->

| Hoje |  |
|---|---|
| Versão | 0.31.0 (22/12/2026, PR #97): mais volume, com o VOLUME DA SAIDA |
| Último teste no PC | 21/12/2026, 0.28.0 build 196, build/Testar-KV.ps1 (21:23): 9 OK, 2 ATENÇÃO, 0 FALHOU; som igual ao oficial em 1766 de 1766 cenários. Tocando: média 2,0%, pior bloco 18,3%, nenhum acima de 100%. TUDO + vocoder na MÁXIMA, bloco 480: 51,1%. TUDO + synth A-D na MÁXIMA, bloco 128: 65,2% (era 52,8%) |
| Itens da auditoria em aberto | 26 (2 de 11 achados, 12 de 23 correções, 4 de 6 problemas, 8 de 12 decisões) |
| Tarefas pendentes | 49, 9 de prioridade alta ([lista completa](pendencias.md)) |
| Planilha | Atualizada em 22/12/2026 às 00:41 (versão 0.31.0) |

<!-- situacao:fim -->

---

## 1. Resumo executivo

Desde a auditoria v2.0 (16/12/2026), o KV Stage saiu da versão 0.13.0 e recebeu as entregas listadas na seção 4. Os problemas reais que a auditoria, as medições e os testes no PC acharam no motor de som estão corrigidos:

1. **Lentidão no silêncio (denormais):** com a FITA ou o TRAFO ligados, o motor ficava até 17 vezes mais lento depois de soltar as notas. Corrigido na 0.14.0: de cerca de 183 para 12 µs por bloco.
2. **Pico sem proteção:** um acorde forte com piano, synth e órgão chegava a +5 dBFS e a placa cortava seco. Corrigido na 0.14.0: a saída nunca passa de 0 dBFS.
3. **Chiado metálico do AMP nos agudos:** com a SOBREAMOSTRAGEM DESLIGADA (o padrão), a válvula do AMP dos efeitos serrilhava nas notas agudas. Corrigido na 0.17.0: de -66 para -90 dB abaixo da nota, ou seja, inaudível.
4. **Seções fora de tempo:** com a sobreamostragem ou o AMP, cada seção saía com um atraso diferente e a soma perdia médio (-3 dB em 403 Hz). Corrigido na 0.17.1 (correção 6.2).
5. **Estalo ao trocar a SOBREAMOSTRAGEM tocando** (achado no PC em 18/12). Corrigido na 0.17.2: a troca acontece num silêncio de ~13 ms.
6. **Chiado rápido na MAX com tudo ligado** (achado no PC em 18/12). O `diag.txt` mostrou 101 blocos de áudio passando de 100% do tempo (pior 167%), mais quando o navegador pesa. O motor rodava num núcleo só. Na 0.18.0 (PR #46, juntada) ele se divide entre os núcleos: o mesmo cenário cai de 68% para 28% do tempo real na nuvem, com o som idêntico bit a bit.

No PC de palco, com a SOBREAMOSTRAGEM DESLIGADA e tudo ligado, o motor usou 26,6% de um núcleo e nenhum bloco atrasou (18/12). Na MAX com todas as camadas, os blocos acima de 100% caíram de 101 em 176 s (0.17.2) para 6 em 138 s (0.18.0). Os testes seguintes estão na seção 5.

Uma simulação de 22/12, só nas ferramentas de teste, calculou 4 ou 8 notas do synth juntas (SIMD) nos 21 motores e nos 3 modos da SOBREAMOSTRAGEM, e também as contas dos efeitos. Na nuvem, com 8 por vez, 12 notas gastaram de 44% a 76% menos, conforme o motor, e o caso "tudo ligado" caiu de 53% para 20% de um núcleo na DESLIGADA e de 83% para 26% na MÁXIMA, com o som igual bit a bit. O motor que toca não mudou. Falta medir no PC (tarefa 95) e decidir (tarefa 96). Detalhes no fim da seção 6, correção 6.18.

O que ainda falta está nas seções 7 a 10: a escuta e os testes de longa duração no PC, as correções que esperam medição ou material e as decisões do Kalvin.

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

<!-- achados:inicio -->

| # | Achado | Como foi confirmado | O que foi feito | Versão | Situação |
|---|---|---|---|---|---|
| A1 | Denormais na FITA e no TRAFO deixam o motor lento no silêncio | Medido: FITA 161 µs e TRAFO 135 µs por bloco no silêncio, contra 9 µs sem eles | FTZ/DAZ só durante o bloco do motor e limpeza nos filtros da fita e do trafo | 0.14.0 | **Feito** |
| A2 | Soma das camadas sem limitador | Medido: piano + synth + órgão, acorde de 10 notas na força máxima, pico +5,0 dBFS, 3,6% das amostras acima de 0 dBFS | PROTEÇÃO DE PICO no fim do master (age acima de -1 dBFS). Baixar os volumes internos é a decisão 8.11 | 0.14.0 | **Feito** |
| A3 | Serrilhado do AMP dos efeitos com a SOBREAMOSTRAGEM DESLIGADA | Medido: -57 dB a 3520 Hz e -66 dB a 1760 Hz com drive alto | Válvula do AMP sempre a 4x | 0.17.0 | **Feito** |
| A4 | Serrilhado da FITA com drive alto em notas agudas | Medido: -65 dB a 1760 Hz e -26 dB a 3520 Hz com +12 dB de drive | Curva da fita a 2x (correção 6.4) | — | **Pendente** |
| A5 | Seções com atrasos diferentes (sobreamostragem) | Leitura do código: 36 amostras a 4x e 31 a 2x, a 48 kHz | Alinhar o atraso entre as seções (correção 6.2) | 0.17.1 | **Feito** |
| A6 | Troca de IR pode estalar | Leitura do código | No AMP, a troca de IR passa pelo som seco em rampa de 10 + 10 ms (PR #10). Nos IRs da Leslie e do corpo do piano ainda é direta (correção 6.3) | 0.3.0 | **Em parte** |
| A7 | Medir o tempo por bloco em vez da média de CPU | Pedido da auditoria | Tempo médio e pior bloco no diag.txt | 0.15.0 | **Feito** |
| A8 | Alocações e travas no áudio | Leitura e teste automático | Motor sem pedir memória durante o som, teste de 209 cenários no GitHub (antes da auditoria) | 0.13.0 | **Feito** |
| A9 | TRAFO, CALOR, DELAY e ring mod com sobreamostragem | Medido: já ficam entre -80 e -104 dB sem ela | Nenhuma mudança necessária (decisão 8.6) | — | **Fechado por medição** |
| A10 | Estalo ao trocar a SOBREAMOSTRAGEM tocando (achado no PC) | Medido: salto de ~8 vezes o passo normal da onda; já existia na 0.17.0 | Volume desce, troca no silêncio, espera os filtros e volta (~13 ms) | 0.17.2 | **Feito** |
| A11 | Chiado rápido na MAX com tudo ligado (achado no PC) | diag.txt do PC: 101 blocos acima de 100%, pior 167%; nuvem: o synth com 4 camadas é 58% de 69% | Motor dividido entre os núcleos do processador. No PC, na 0.18.0: 6 blocos acima de 100% em 138 s (eram 101 em 176 s) | 0.18.0 | **Feito** |

<!-- achados:fim -->

**Pontos em que a auditoria errou**, confirmados por medição: as estimativas de CPU estavam de 20 a 50 vezes altas (a fita custa cerca de 0,1% de um núcleo, não 5 a 20%). O teste mínimo sugerido (440 Hz, harmônicos 2 a 5) não acha o serrilhado, que só aparece em notas agudas. O atraso da sobreamostragem não é N/8. O coeficiente do integrador a 4x é a^(1/4), não a^4. O comparativo completo, item por item, fica fora do repositório, na pasta do projeto `kv-stage-auditoria/`.

---

## 4. Versões entregues desde a auditoria

<!-- versoes:inicio -->

| Versão | Data | PR | Commit | Build | O que entrou |
|---|---|---|---|---|---|
| 0.31.0 | 22/12/2026 | #97 | — | — | mais volume, com o VOLUME DA SAIDA |
| sem versão | 22/12/2026 | #91 | — | — | simulação de SIMD nos 21 motores do synth e nos efeitos, nas ferramentas de teste |
| sem versão | 22/12/2026 | #94 | — | — | repositório e PC organizados |
| sem versão | 21/12/2026 | #92 | — | — | manutenção a cada 5 PRs, primeira rodada |
| sem versão | 21/12/2026 | #90 | — | — | uma cópia só dos scripts, em `hise/Scripts/` |
| 0.29.0 | 22/12/2026 | #87 | 52312dd | — | telas sem textos colados e BOUTIQUE que se ajusta à janela |
| sem versão | 21 e 22/12/2026 | #83 a #86 | 026a28d a b0a9716 | — | pendências, planilha de tarefas e README |
| 0.28.0 | 21/12/2026 | #81 | 76100d9 | 196 | ano / modelo dos Rhodes, Wurlitzer e Clavinet |
| 0.27.0 | 21/12/2026 | #79 | 0a8055e | 194 | tela Boutique igual ao esboço 3 |
| 0.26.0 | 21/12/2026 | #78 | 0a8055e | 194 | refino dos motores, ANALOG com menos serrilhado e mais cenários no kv-golden |
| 0.25.0 | 21/12/2026 | #77 | 0a8055e | 194 | ENSEMBLE mais escuro e DCO com menos serrilhado |
| 0.24.0 | 21/12/2026 | #76 | 0a8055e | 194 | PHASE DIST sem serrilhado nas notas agudas |
| 0.23.0 | 21/12/2026 | #75 | 0a8055e | 194 | FM 4 op com ajustes por operador |
| 0.22.0 | 21/12/2026 | #74 | 0a8055e | 194 | WAVETABLE sem degrau de brilho no glide e no vibrato |
| 0.21.1 | 21/12/2026 | #80 | b3e1ba3 | 189 | kv-golden com roteiros e piano de amostras; análise dos pianos |
| sem versão | 21/12/2026 | #70 e #71 | 9d29058 | 181 | pedal de overdrive e formas MISC |
| 0.21.0 | 21/12/2026 | #72 | 07b02f6 | 178 | RESSÍNTESE |
| sem versão | 21/12/2026 | #63 a #68 | d8d4d5f a 11f18a0 | — | testes, CI e documentos |
| 0.20.0 | 21/12/2026 | #69 | 77c9ecc | — | quatro motores novos no synth |
| 0.19.1 | 21/12/2026 | #73 | 0942520 | 169 | o que dava para fazer sem o PC |
| 0.19.0 | 20/12/2026 | #62 | 0e9ff7f | 157 | marcas de alteração (*) |
| 0.18.8 | 20/12/2026 | #61 | c400010 | 155 | versão gravada dentro de cada programa (correção 6.9) |
| sem versão | 20/12/2026 | #60 | 0aa7a6d | — | item 6.7 fechado por medição |
| 0.18.7 | 19/12/2026 | #59 | ed3bbb7 | 153 | AMP e SOBREAMOSTRAGEM ECONÔMICA mais leves, com o mesmo som |
| sem versão | 19/12/2026 | #58 | 02552ca | 151 | aviso do Chrome no `Testar-KV.ps1 -Limpar` |
| 0.18.6 | 19/12/2026 | #57 | 31f35b5 | 149 | synth mais leve na SOBREAMOSTRAGEM MÁXIMA, com o mesmo som |
| 0.18.5 | 19/12/2026 | #56 | 29928c7 | 147 | cenários de teste para todos os instrumentos |
| 0.18.4 | 19/12/2026 | #55 | caad722 | 145 | o mesmo som com qualquer tamanho de bloco (correção 6.5) |
| 0.18.3 | 19/12/2026 | #54 | 779856a | 143 | escolher os núcleos do processador (`KV_NUCLEOS_FIXOS`) |
| sem versão | 19/12/2026 | #53 | 42c2bbd | 141 | o teste limpa o PC antes de medir (`Testar-KV.ps1 -Limpar`) |
| sem versão | 19/12/2026 | #52 | 6e9d34f | 139 | um comando para testar o PC (`build/Testar-KV.ps1`) |
| sem versão | 19/12/2026 | #51 | dd9b029 | 135 | teste de AVX2 direto no processador |
| sem versão | 19/12/2026 | #50 | b34ba3a | 133 | dll AVX2 automática no atualizador |
| 0.18.2 | 19/12/2026 | #49 | 1a95dfe | 131 | ASIO ocupado pelo navegador: tenta de novo e passa para o Windows Audio com aviso |
| 0.18.1 | 19/12/2026 | #48 | 2a28dc6 | 129 | `diag.txt` com versão, núcleos e trabalhos dos núcleos extras |
| sem versão | 18/12/2026 | #47 | 6e38142 | 127 | otimizador do Windows |
| 0.18.0 | 18/12/2026 | #46 | d45bf3a | 125 | Motor dividido entre os núcleos do processador (A11, chiado na MAX) |
| 0.17.2 | 18/12/2026 | #45 | a73d7b1 | 123 | Sem estalo ao trocar a SOBREAMOSTRAGEM tocando (A10, achado no PC) |
| 0.17.1 | 18/12/2026 | #44 | 418daca | 121 | Seções e camadas alinhadas no tempo (A5, correção 6.2) |
| 0.17.0 | 17/12/2026 | #42 | 158bcb8 | 119 | Válvula do AMP sempre a 4x (A3, correção 6.1) |
| 0.16.3 | 17/12/2026 | #41 | 9d08a17 | 117 | Coluna SYN D atrás dos menus, pela ordem das peças no projeto do PC (causa real) |
| 0.16.2 | 17/12/2026 | #40 | 9688bc3 | 115 | Coluna SYN D escondida com os menus abertos (segunda tentativa) |
| 0.16.1 | 17/12/2026 | #39 | 95aa694 | 113 | SETTINGS sempre na frente (primeira tentativa para a coluna SYN D) |
| 0.16.0 | 17/12/2026 | #38 | ac442ab | 111 | Synth com 4 colunas (SYN A a D) |
| 0.15.1 | 17/12/2026 | #37 | e39f6ff | — | Teclado de 88 teclas ocupando o quadro inteiro; botões de efeito que não mudavam nada |
| 0.15.0 | 17/12/2026 | #36 | 4a0dbb6 | 106 | Ferramentas de medir no PC (`kv-bench`, `kv-golden`, `kv-aliasing`), tempo por bloco no `diag.txt`, atualizador `build/Atualizar-KV.ps1` |
| 0.14.0 | 16/12/2026 | #35 | 727397a | 104 | Fim da lentidão no silêncio (A1) e proteção de pico (A2) |

<!-- versoes:fim -->

O histórico completo, com cada detalhe, está no [CHANGELOG.md](../CHANGELOG.md).

**Sobre a coluna SYN D (0.16.1 a 0.16.3).** A coluna aparecia por cima do menu SETTINGS no PC. A causa estava fora do repositório: o projeto do HISE no PC guarda a lista das peças da tela em `XmlPresetBackups/KVStageUIData/KVStageDesktop.xml`, e essa lista era de 15/12, sem as 5 peças da coluna nova. O HISE põe as peças que faltam no fim da lista, ou seja, na frente de tudo. A 0.16.3 corrige a lista pelo atualizador (com cópia de segurança), e o Kalvin confirmou no PC que a coluna ficou atrás do menu.

---

## 5. Testes no PC de palco

<!-- testes:inicio -->

| Data | Versão | Teste | Resultado | Situação |
|---|---|---|---|---|
| 21/12/2026 | 0.28.0 build 196 | build/Testar-KV.ps1 (21:23) | 9 OK, 2 ATENÇÃO, 0 FALHOU; som igual ao oficial em 1766 de 1766 cenários. Tocando: média 2,0%, pior bloco 18,3%, nenhum acima de 100%. TUDO + vocoder na MÁXIMA, bloco 480: 51,1%. TUDO + synth A-D na MÁXIMA, bloco 128: 65,2% (era 52,8%) | Ok; ver o bloco 128 (tarefa 91) |
| 21/12/2026 | 0.28.0 build 196 | Atualizar o PC | Motor e scripts atualizados, nó do HISE compilado (20:57) e KVStage.exe gerado (21:18) | Ok |
| 19/12/2026 | 0.18.3 build 143 | build/Testar-KV.ps1 -Limpar | 9 OK, 2 ATENÇÃO, 0 FALHOU. Núcleos soltos 61% contra 64% presos. Na MAX com o .exe novo, nenhum bloco acima de 100% (pior 85,8%), som limpo no ouvido do Kalvin | Ok |
| 19/12/2026 | build 141 | build/Testar-KV.ps1 -Limpar | 8 OK, 2 ATENÇÃO, 0 FALHOU. O cenário mais pesado em 54% (73% com o Chrome aberto) | Ok |
| 19/12/2026 | build 139 | build/Testar-KV.ps1, com o Chrome aberto | 7 OK, 2 ATENÇÃO, 0 FALHOU. Som igual nos 419 cenários; tudo na MAX com bloco 480 a 56%, 96 kHz a 114% | Ok; 96 kHz não cabe na MAX |
| 19/12/2026 | 0.18.2 | Gerar o .exe no HISE | O export parou em "Hardcoded FX Sanity check failed / Missing parameter: PianoBodyIR": o projeto tinha aberto sem a dll do efeito compilada, e o HISE guardou os parâmetros antigos. Compilar a dll, salvar, fechar e abrir o HISE de novo resolveu | Ok |
| 19/12/2026 | 0.18.2 | ASIO com o navegador usando a UR22 | "ASIO could not be opened" e o programa não fecha no X; em 19/12 de novo, com o navegador aberto | Na 0.18.2: tenta o ASIO de novo e passa para o Windows Audio com aviso (falta conferir no PC). |
| 18/12/2026 | build 127 | build/Otimizar-Windows.ps1 | Ligou o Alto desempenho, desligou a suspensão do USB, avisou do Chrome e do Edge abertos e abriu o KV Stage com prioridade alta; -Desfazer voltou tudo | Ok |
| 18/12/2026 | 0.17.1 | Alinhamento das seções (0.17.1) | Atualizado e tocando | Ok |
| 18/12/2026 | 0.17.2 | Trocar a SOBREAMOSTRAGEM tocando | Na 0.17.1 estalava; na 0.17.2 se ouve só uma pausa curta | Ok (pausa esperada) |
| 18/12/2026 | 0.17.2 e 0.18.0 | MAX com todas as camadas de cada seção | Chiado rápido às vezes, mais ao usar o navegador. diag.txt (176 s, 16 notas): média 40,6%, pior do último segundo 53,5%, 101 blocos acima de 100% desde que abriu, pior 167% | Melhorou muito na 0.18.0: diag.txt na MAX com tudo (138 s, 281 notas): média 43,1%, pior do último segundo 79,2%, 6 blocos acima de 100%, pior 114,6%. A 0.18.1 mostra se os núcleos extras estão trabalhando |
| 17/12/2026 | 0.16.3 | Coluna SYN D | Atrás do EDITAR e do SETTINGS | Ok |
| — | — | Som com o ASIO da UR22 | Toca normalmente ("Ouço o som") | Ok (pendência antiga resolvida) |
| — | — | diag.txt | 48 kHz, bloco de 480 amostras (10 ms), pior bloco 33% do tempo disponível, 6% com piano tocando, nenhum bloco atrasado | Ok |
| — | — | Teclado da tela | 88 teclas no quadro inteiro | Ok |
| — | — | kv-engine-teste.exe (Etapa 5.1) | Tudo ligado 26,6% de um núcleo (24,8% na segunda rodada); órgão B3 5,7%; pad do synth 14,4%; FM de 8 operadores 10,4%, no pior caso 26,1% | Ok, com folga |
| — | — | Escuta dos 4 WAV do teste | Nenhum estalo, corte ou chiado | Ok |

<!-- testes:fim -->

---

## 6. Correção 6.1 em detalhe: válvula do AMP sempre a 4x (0.17.0)

**Problema.** A válvula do AMP das cadeias de efeitos só rodava a 4x com a SOBREAMOSTRAGEM em ECONÔMICA ou MÁXIMA. Com a chave DESLIGADA, que é o padrão, as notas agudas com drive alto ganhavam um chiado metálico (serrilhado).

**Mudança.** A válvula passa a rodar sempre a 4x, com qualquer valor da SOBREAMOSTRAGEM. O pré-filtro, o gabinete e o EQ continuam na taxa normal, porque são lineares e não serrilham. Só a `kv_nord.dll` muda; os scripts e os parâmetros são os mesmos.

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

### Correção 6.18 em detalhe: simulação de SIMD (sem versão nova)

**Problema.** As notas do synth são quase todo o trabalho do motor, e ele calcula uma por vez. Na MÁXIMA com tudo ligado sobra pouca folga no PC de palco.

**Ideia.** SIMD é o processador fazer a mesma conta em 4 números (SSE2) ou em 8 (AVX2, o caso do i7-8550U) de uma vez. As notas não dependem umas das outras, então 4 ou 8 podem ser calculadas juntas. Nos efeitos, o que se repete são os dois canais, as bandas do VOCODER, as linhas do REVERB e as subamostras da válvula do AMP.

**O que foi feito.** Uma simulação que só as ferramentas de teste ligam (`KV_SIMD=4` ou `8`, `kv-bench simd`, `kv-golden simd`). O motor que toca não mudou: as 1766 assinaturas do `kv-golden hashes` são as mesmas. A dll cresce uns 0,8 MB com o código desligado.

**Como foi medido.** Na nuvem, ferramenta compilada para AVX2, 48 kHz, bloco de 480, 12 notas, em % de um núcleo, a menor de várias medidas alternadas. Os números variam entre rodadas, então vale a proporção.

Tudo ligado:

| Cenário | Hoje | 4 por vez | 8 por vez |
|---|---|---|---|
| só o synth A-D e os efeitos, desligada | 48,53 | 18,52 (-62%) | 16,02 (-67%) |
| piano, órgão, synth A-D e efeitos, desligada | 53,30 | 24,48 (-54%) | 20,38 (-62%) |
| só o synth A-D e os efeitos, econômica | 59,00 | 25,00 (-58%) | 20,16 (-66%) |
| piano, órgão, synth A-D e efeitos, econômica | 52,98 | 24,04 (-55%) | 20,83 (-61%) |
| só o synth A-D e os efeitos, máxima | 74,62 | 29,49 (-60%) | 24,46 (-67%) |
| piano, órgão, synth A-D e efeitos, máxima | 83,45 | 33,77 (-60%) | 26,28 (-69%) |

Motores do synth, de hoje para 8 por vez:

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

Efeitos (o custo é o mesmo nos 3 modos):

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

Ficaram como são, porque há pouca conta para juntar: REVERB Spring, MOD1 Tremolo, MOD1 AutoPan, MOD1 RingMod, MOD1 Pump, MOD1 Suitcase, MOD2 Chorus, MOD2 Flanger, MOD2 Spin, MOD2 Detune, COMP + DELAY.

**Som.** Igual bit a bit com 4 e com 8 por vez nos 2058 casos do `kv-golden simd` (686 cenários nos 3 modos), conferidos na nuvem. O modo rápido opcional (`KV_SIMD_RAPIDO=1`) muda o som em até -120 dBFS nos motores e -91 dBFS nos efeitos, e só compensa nos motores com muitos senos, como o FM-X.

**Achado no caminho.** O GitHub, que compila para Windows, acusou o BANCO DE FILTROS diferente no último bit: lá a potência inteira usa outra função. A simulação passou a chamar a mesma função do motor.

**Limites.** Fora da simulação: arpejo, amostras Nord no synth, piano e órgão. Com uma nota só quase não há ganho; ele aparece a partir de umas 4.

**O que falta.** Medir no PC com `C:\KV\ferramentas\avx2\kv-bench.exe simd` (tarefa 95) e decidir se entra no motor (decisão 8.12, tarefa 96).

---

## 7. Situação do plano por etapa

<!-- etapas:inicio -->

| Etapa | Descrição | Situação | Observação |
|---|---|---|---|
| 1 | Preparar o PC uma vez | **Em parte** | Cópias antigas em C:\KV\backup\antigos e o projeto do HISE usando hise/Scripts. Falta anotar o PC (1.4) |
| 2 | Destravar: sincronizar, recompilar, gerar o .exe | **Em parte** | Em 21/12 o PC recebeu o motor 0.28.0 (build 196), o nó do HISE foi compilado e o .exe foi gerado. Falta conferir tudo no .exe (2.4) |
| 3 | Ferramentas para testar sem o Claude | **Feito** | Um comando só roda todas e dá a nota: build/Testar-KV.ps1 |
| 4 | Pendências antigas | **Em parte** | 4.1 som no ASIO: resolvido. 4.2 X que não fecha: tarefa 90. 4.3 synth mudo: tarefa 6. 4.4 tirar a UR22 tocando: não testado |
| 5 | Medir no PC | **Em parte** | 5.1 e 5.6 feitas (Testar-KV.ps1). 5.2 CPU no HISE: tarefas 49 e 71. 5.3 silêncio, 5.4 pico e 5.5 taxas: pendentes |
| 6 | Correções de código, uma PR por vez | **Em parte** | Ver a seção 8 |
| 7 | Ouvir e conferir | **Pendente** | As tarefas "Testar no PC" da planilha |
| 8 | Decisões | **Em parte** | Ver a seção 9 |
| 9 | Teste de várias horas e versão candidata | **A fazer** (tarefa 82) | É a última |

<!-- etapas:fim -->

---

## 8. Pendências e próximos passos

### Correções de código (Etapa 6)

<!-- correcoes:inicio -->

| Item | O que é | Precisa antes | Situação | Versão | Observação |
|---|---|---|---|---|---|
| 6.1 | Válvula do AMP sempre a 4x (A3) | — | **Feito** | 0.17.0 | — |
| 6.2 | Alinhar o atraso entre as seções (36 amostras) | — | **Feito** | 0.17.1 | — |
| extra 1 | Troca da SOBREAMOSTRAGEM sem estalo (A10) | — | **Feito** | 0.17.2 | — |
| extra 2 | Motor dividido entre os núcleos (A11) | — | **Feito** | 0.18.0 | — |
| extra 3 | Otimizador do Windows (build/Otimizar-Windows.ps1) | — | **Feito** | — | PR #47; testado no PC |
| extra 4 | Um comando de testes com relatório (build/Testar-KV.ps1) e o som do PC comparado com o oficial, bit a bit | — | **Feito** | — | PR #52. As rodadas no PC estão na seção 5 |
| 6.3 | Troca de IR suave, sem estalo | IRs em C:\KV\IR (7.1) | **Em parte** | 0.3.0 | AMP feito (rampa de 10 + 10 ms, PR #10). Faltam os IRs da Leslie e do corpo do piano. O estalo no PC é a tarefa 12 |
| 6.4 | Curva da fita a 2x (A4) | Medição 5.2 | **Esperando medição** | — | Espera a CPU no PC (tarefas 49 e 71) |
| 6.5 | Testes automáticos com buffers de 32 a 512 e taxas de 44,1 a 96 kHz | — | **Feito** | 0.18.4 | PR #52 e 0.18.4: o kv-golden hashes e o kv-bench rodam com 44,1 e 96 kHz e blocos de 32 a 512; o kv-golden blocos confere no GitHub que o som é o mesmo entre blocos diferentes (1026 comparações, a pior a -95,7 dB do sinal); dois casos que mudavam com o bloco foram corrigidos (rampa das camadas e ruído do Rhodes/Wurlitzer); na 0.18.5, com 75 cenários novos de todos os instrumentos (1476 comparações), mais dois (CP-70/CP-80 e Clavinet) |
| 6.6 | Testes que não mudam o som (limites, roubo de vozes, comparação com o som anterior) | — | **Feito** | 0.19.1 | PR #52 e 0.19.1: cenários de limites e de roubo de vozes no kv-golden e no kv-bench; um cenário por algoritmo do FM; a cada build o GitHub lista os cenários cujo som mudou desde o último publicado; leitores testados com arquivos estragados |
| 6.7 | Pequenos ganhos de CPU no CALOR e na FITA, com som idêntico | Etapa 3 (feita) | **Fechado por medição** | — | 20/12: o CALOR gasta uns 0,25% de um núcleo em cada um dos 4 lugares onde vem ligado (piano, synth, órgão e master), uns 1% no total, e a FITA uns 0,15% quando ligada; deixar os dois mais leves ganharia no máximo meio ponto. O mesmo tipo de ganho foi feito onde pesava: no synth da MÁXIMA (0.18.6, uns 15% a menos) e no AMP e na ECONÔMICA (0.18.7, uns 11% a menos na ECONÔMICA), com som idêntico |
| 6.8 | Medir e anotar a CPU de cada efeito e de cada voz | Etapa 3 (feita) | **Em parte** | — | Feita na nuvem: kv-bench ficha, resultado em docs/cpu-ficha.md. Falta rodar no PC (uns 30 min) |
| 6.9 | Versão gravada dentro do preset | — | **Feito** | 0.18.8 | Cada programa guarda a versão que o gravou e avisa ao abrir um de versão mais nova. Falta conferir no PC |
| 6.10 | Registrar as decisões e o atraso de cada seção em docs/decisoes.md | Decisões da seção 9 | **Em parte** | — | CPU, atrasos e onde ficam a fita e o trafo já estão no docs/decisoes.md (PR #68). As decisões da seção 9 entram quando forem tomadas |
| 6.11 | Visual do EDITAR (seletores e visor preto) | Foto ou desenho do Kalvin | **A fazer** (tarefa 23) | — | — |
| 6.12 | Tela Boutique a partir do esboço 3 | Decisão sobre a Boutique | **Testar no PC** (tarefa 84) | 0.27.0 | Igual ao esboço 3 (KVBoutique.js); desde a 0.29.0 se ajusta à janela |
| 6.13 | Ler presets do Electro 6, Piano 4/5, Grand 2 e Wave 2 | Arquivos de exemplo | **A fazer** (tarefa 22) | — | — |
| 6.14 | Direção e oitavas do arpejo e afinação fina do .ns4p | 2 ou 3 arquivos .ns4p | **Testar no PC** (tarefa 20) | — | — |
| 6.15 | Correções que saírem das Etapas 4 e 5 | Dados do PC | **Esperando testes** | — | Sai do que os testes no PC acharem |
| 6.16 | Juntar as duas cópias dos scripts (Scripts/ e hise/Scripts/) | Decisão 8.10 | **Feito** | — | PR #90: os scripts ficam só em hise/Scripts/; o protótipo dos macros foi para layout/macros-v4/. O PC já usava hise/Scripts (conferido em 21/12) |
| 6.17 | Modos novos de síntese | Etapa 5 e decisão 8.5 | **Testar no PC** (tarefas 58, 61, 62, 63, 64) | 0.20.0 e 0.21.0 | FORMANTES, BANCO DE FILTROS, ACOPLADOS, RUÍDO e RESSÍNTESE no synth |
| 6.18 | Simulação de SIMD: várias notas do synth e contas dos efeitos calculadas juntas | Medida no PC (tarefa 95) | **Testar no PC / Aguardando você** (tarefas 95, 96) | — | PR #91: 21 motores e efeitos, nos 3 modos; na nuvem 44% a 76% menos por motor, som igual bit a bit. Só nas ferramentas de teste. Números no fim da seção 6 |
| 6.19 | Volume baixo com os faders no máximo | Decisão 8.11 | **Testar no PC** (tarefa 106) | 0.31.0 | PR #97: VOLUME DA SAIDA no SETTINGS (0 a +12 dB, nasce em +6). O padrão do motor é 0 e as assinaturas antigas são as mesmas |

<!-- correcoes:fim -->

### Problemas no PC

<!-- problemas:inicio -->

| # | Problema | Situação | Versão | Observação |
|---|---|---|---|---|
| P1 | O X não fecha o programa (4.2) | **A fazer** (tarefa 90) | — | A correção é no HISE compilado no PC. Contorno: fechar pelo Gerenciador de Tarefas |
| P2 | ASIO ocupado pelo navegador | **Testar no PC** (tarefa 87) | 0.18.2 | O KV tenta de novo e, se não der, toca pelo Windows Audio na UR22 e avisa; SETTINGS > TENTAR ASIO volta. Para evitar: outro aparelho na saída de som do Windows, ou a UR22 a 48000 Hz sem modo exclusivo |
| P3 | Navegador pesando durante o show | **Contorno** | 0.18.0 | Tirar tempo do processador faz blocos atrasarem na MAX. No palco: navegador fechado, carregador ligado e build/Otimizar-Windows.ps1 (-Desfazer volta tudo) |
| P4 | Bloco 128 mais pesado na 0.28.0 (52,8% para 65,2%) | **Testar no PC** (tarefa 91) | — | TUDO + synth A-D na MÁXIMA, no Testar-KV.ps1 de 21/12; o bloco 64 não subiu |
| P5 | Texto do SETTINGS que confunde | **Feito** | 0.19.1 | O aviso diz se o velho é o programa (gerar o .exe) ou o motor (rodar o Atualizar-KV.ps1) |
| P6 | Núcleos extras repetindo um trabalho | **Feito** | 0.19.1 | Um núcleo atrasado podia rodar uma parte do som duas vezes no mesmo bloco, ou depois do bloco. No PC desde 21/12; vale notar se algum estalo ocasional sumiu |

<!-- problemas:fim -->

### Riscos

- Os números de CPU da nuvem não valem para o PC de palco (o notebook mediu cerca de 1,2 vez a nuvem). Toda decisão de CPU usa as medições do PC (Etapa 5).
- Cada mudança nos scripts do HISE só chega ao programa de palco quando o `.exe` é gerado de novo no HISE.
- Com a proteção de pico sempre ligada, 72 de 159 cenários de teste passam de -1 dBFS e são segurados por ela. O som fica protegido, e baixar os volumes internos (8.11) deixaria o som mais aberto. O pedido do Kalvin em 22/12 foi o contrário, mais volume: a 0.31.0 põe +6 dB na saída (6.19). Num acorde de força 100, com o fader no máximo, nenhum piano fora o Clavinet chega à proteção; Clavinet e FM-X perdem uns 2 dB nela e os órgãos, que já eram altos, 2 a 4 dB.

---

## 9. Decisões do Kalvin

<!-- decisoes:inicio -->

| # | Decisão | Sugestão | Situação | Observação |
|---|---|---|---|---|
| 8.1 | Quais motores do synth ganham melhorias de som primeiro | Wavetable, FM4 e Phase Dist | **Decidida** | Wavetable, FM 4 op e Phase Dist (0.22.0 a 0.24.0), depois ENSEMBLE, DCO e ANALOG (0.25.0 e 0.26.0). Falta ouvir: tarefas 73 e 85 |
| 8.2 | Ajustes próprios de cada filtro | Depois da Etapa 5 | **Aguardando você** | — |
| 8.3 | Sobras do ND, sala limpa, histórico e licença | Conversar antes de apagar qualquer coisa | **Aguardando você** | — |
| 8.4 | Marcas de versão (tags) no GitHub | Criar na versão candidata da Etapa 9 (só pelo site, o Claude não consegue) | **Aguardando você** (tarefa 28) | — |
| 8.5 | Modos novos de síntese e ideias maiores | Só depois da Etapa 5 | **Decidida em parte** | Os modos novos entraram a pedido do Kalvin (6.17). Faltam as ideias maiores: tarefas 60, 66 e 67 |
| 8.6 | Itens fechados por medição | Aceitar como estão | **Aguardando você** | — |
| 8.7 | Desejos da Boutique (EQ dinâmico, compressor de grupo, M/S) | Depois da tela montada (6.12) | **Aguardando você** | — |
| 8.8 | Padrão da SOBREAMOSTRAGEM e do ZDF | Depois de ouvir (7.3) | **Aguardando você** | — |
| 8.9 | AMP sempre a 4x | — | **Decidida** | Sim, feito na 0.17.0 |
| 8.10 | Qual cópia dos scripts é a oficial | hise/Scripts/ (já é a usada no PC) | **Decidida** | hise/Scripts/, decidido em 21/12 e feito no PR #90 |
| 8.11 | Baixar os volumes internos | Subir a saída em vez de baixar | **Decidida** | 22/12: o Kalvin pediu mais volume, o contrário de baixar. Feito com o VOLUME DA SAIDA (6.19) |
| 8.12 | SIMD no motor que toca | Depois de medir no PC: sim para as vozes do synth, se o ganho se confirmar | **Aguardando você** (tarefa 96) | O som não muda. Correção 6.18 |

<!-- decisoes:fim -->

---

## 10. Próximos passos, em ordem

O Kalvin pediu (21/12) fechar primeiro o que falta desta lista e só depois fazer os ajustes finos na modulação dos instrumentos. Pela planilha, na frente estão as tarefas de prioridade alta:

<!-- proximos:inicio -->

1. Oversampling nas saturações (guia 0.6.1): medir serrilhado e pôr 2x a 4x (ou ADAA) só onde serrilha (Testar no PC, tarefa 48)
2. Medir CPU no PC com o synth ativo: 12 vozes, buffer 128 e 256, CPU do HISE + LatencyMon + HWiNFO64 por 10-15 min (Em andamento, tarefa 49)
3. Fase 3: matriz de CPU no PC (buffers 64-512, 44,1/48 kHz, 1-16 vozes, camadas, vocoder, troca de preset), 10-15 min cada (Em andamento, tarefa 71)
4. Tocar o synth no teclado para confirmar que não está mudo (Testar no PC, tarefa 6)
5. Tocar as 4 camadas do synth (A, B, C, D) no teclado (Testar no PC, tarefa 7)
6. Fase 4: revisar wavetable (mipmaps, troca de quadro), FM, PD, granular e aditivo, com ficha por algoritmo (Testar no PC, tarefa 73)
7. Ouvir o FM 4 op por operador, PHASE DIST, ENSEMBLE, DCO e ANALOG novos (mudam o som) (Testar no PC, tarefa 85)
8. Ouvir o VOLUME DA SAIDA em +6 dB (SETTINGS) e escolher o valor (Testar no PC, tarefa 106)
9. Decidir se o repositório kv-stage continua público (Aguardando você, tarefa 102)
10. Decisões da seção 9: 8.2, 8.3, 8.4, 8.5, 8.6, 8.7, 8.8, 8.12

<!-- proximos:fim -->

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
