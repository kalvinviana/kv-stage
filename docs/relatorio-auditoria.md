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
| Versão | 0.65.1 (30/12/2026, PR #190): EDITAR certo para o piano de cauda e o de armário |
| Último teste no PC | 29/12/2026, motor da 0.63.0 (kv-nord-info, build 548), kv-nord-info nos 6 pacotes da pasta NORD que não são de Stage: 83 de 83 programas do Electro 6, Piano 4, Piano 5 e Grand 2 lidos e 256 de 256 timbres iguais; Wave 2: 0 de 25, corrigido na 0.63.1. Só leitura, ninguém ouviu |
| Itens da auditoria em aberto | 33 (2 de 11 achados, 21 de 47 correções, 3 de 6 problemas, 7 de 12 decisões) |
| Tarefas pendentes | 74, 17 de prioridade alta ([lista completa](pendencias.md)) |
| Planilha | Atualizada em 29/12/2026 às 22:34 (versão 0.65.1) |

<!-- situacao:fim -->

### Quanto da auditoria está feito

<!-- progresso:inicio -->

**Auditoria concluída: 57%** (43 de 76 itens fechados).

| Parte | Fechados | Total | Feito |
|---|---|---|---|
| Achados | 9 | 11 | 82% |
| Correções | 26 | 47 | 55% |
| Problemas no PC | 3 | 6 | 50% |
| Decisões do Kalvin | 5 | 12 | 42% |
| **Total** | **43** | **76** | **57%** |

Esperando só o teste no PC: 17 (6.11, 6.12, 6.13, 6.14, 6.17, 6.19, 6.22, 6.24, 6.29, 6.39, 6.40, 6.41, 6.42, 6.43, 6.44, P1, P2). Com eles aprovados, o total vai a 79%.

Cada item tem o mesmo peso, e os feitos em parte contam como abertos. As etapas e as tarefas de fora da auditoria não entram na conta.

<!-- progresso:fim -->

---

## 1. Resumo executivo

Desde a auditoria v2.0 (16/12/2026), o KV Stage saiu da versão 0.13.0 e recebeu as entregas listadas na seção 4. Os problemas reais que a auditoria, as medições e os testes no PC acharam no motor de som estão corrigidos:

1. **Lentidão no silêncio (denormais):** com a FITA ou o TRAFO ligados, o motor ficava até 17 vezes mais lento depois de soltar as notas. Corrigido na 0.14.0: de cerca de 183 para 12 µs por bloco.
2. **Pico sem proteção:** um acorde forte com piano, synth e órgão chegava a +5 dBFS e a placa cortava seco. Corrigido na 0.14.0: a saída nunca passa de 0 dBFS.
3. **Chiado metálico do AMP nos agudos:** com a SOBREAMOSTRAGEM DESLIGADA (o padrão), a válvula do AMP dos efeitos serrilhava nas notas agudas. Corrigido na 0.17.0: de -66 para -90 dB abaixo da nota, ou seja, inaudível.
4. **Seções fora de tempo:** com a sobreamostragem ou o AMP, cada seção saía com um atraso diferente e a soma perdia médio (-3 dB em 403 Hz). Corrigido na 0.17.1 (correção 6.2).
5. **Estalo ao trocar a SOBREAMOSTRAGEM tocando** (achado no PC em 18/12). Corrigido na 0.17.2: a troca acontece num silêncio de ~13 ms (~32 ms desde a 0.32.4, por causa da LESLIE).
6. **Chiado rápido na MAX com tudo ligado** (achado no PC em 18/12). O `diag.txt` mostrou 101 blocos de áudio passando de 100% do tempo (pior 167%), mais quando o navegador pesa. O motor rodava num núcleo só. Na 0.18.0 (PR #46, juntada) ele se divide entre os núcleos: o mesmo cenário cai de 68% para 28% do tempo real na nuvem, com o som idêntico bit a bit.

No PC de palco, com a SOBREAMOSTRAGEM DESLIGADA e tudo ligado, o motor usou 26,6% de um núcleo e nenhum bloco atrasou (18/12). Na MAX com todas as camadas, os blocos acima de 100% caíram de 101 em 176 s (0.17.2) para 6 em 138 s (0.18.0). Os testes seguintes estão na seção 5.

Na 0.30.0 o motor passou a calcular 4 ou 8 notas do synth juntas (SIMD), nos 21 motores e nos 3 modos da SOBREAMOSTRAGEM, e também as contas repetidas dos efeitos. Na nuvem, com 12 notas, cada motor gasta de 48% a 76% menos, e o caso "tudo ligado" caiu de 61% para 23% de um núcleo na DESLIGADA e de 100% para 34% na MÁXIMA, com o som igual bit a bit. No PC de palco (22/12, com o Chrome aberto), 12 notas gastam de 29% a 79% menos conforme o motor, e o caso "tudo ligado" caiu de 78% para 33% de um núcleo na DESLIGADA e de 146% para 52% na MÁXIMA. Detalhes no fim da seção 6, correção 6.18.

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
| 0.65.1 | 30/12/2026 | #190 | — | — | EDITAR certo para o piano de cauda e o de armário |
| sem versão | 29/12/2026 | #189 | — | — | manutenção, décima rodada |
| 0.65.0 | 29/12/2026 | #188 | 13b7a49 | — | 200 programas de fábrica, com motores juntos e um banco por década |
| 0.64.1 | 29/12/2026 | #187 | a297377 | — | a lista do visor fecha quando uma janela abre |
| sem versão | 29/12/2026 | #186 | bd7e5b0 | — | a gravação livre do Vox não serve de referência |
| sem versão | 29/12/2026 | #183 | 964bc18 | — | código dividido em arquivos por assunto |
| 0.64.0 | 29/12/2026 | #181 | 9679bbb | — | Clavinet e órgão B3 comparados com gravações reais |
| 0.63.1 | 29/12/2026 | #184 | c44baca | — | programas do Wave 2 lidos certo |
| 0.63.0 | 29/12/2026 | #177 | 77350e1 | — | programas do Electro 6, Piano 4/5, Grand 2 e Wave 2 |
| 0.62.0 | 29/12/2026 | #178 | 1d696c0 | — | EDITAR com seletores em visor preto |
| 0.61.5 | 29/12/2026 | #182 | 6f6eb29 | — | trocar a cauda pelo armário depois do silêncio |
| 0.61.4 | 29/12/2026 | #176 | 11ddbb8 | — | revisão do código do motor |
| 0.61.3 | 29/12/2026 | #179 | 8950c4c | — | órgão com o mesmo volume nas camadas A e B juntas |
| 0.61.2 | 29/12/2026 | #180 | 3a5fa50 | — | VETOR, PPG e WAVETABLE mais leves |
| sem versão | 28/12/2026 | #175 | 18cd00d | — | a atualização do PC parava ao gerar o KVStage.exe |
| sem versão | 28/12/2026 | #174 | f4a2cf5 | — | manutenção, oitava rodada |
| sem versão | 28/12/2026 | #173 | 45d61af | — | curva de força do teclado conferida |
| sem versão | 28/12/2026 | #171 | 5a94a3a | — | documentos e planilha no estado atual (0.61.0) |
| 0.61.1 | 28/12/2026 | #172 | a979242 | — | revisão de todos os motores (CP-70/80, FÍSICO e ACOPLADOS) |
| 0.61.0 | 28/12/2026 | #166 | 613dc78 | — | FM-X como o da Yamaha MONTAGE M, com formas espectrais e 88 algoritmos |
| 0.60.0 | 28/12/2026 | #167 | 220ec16 | — | motor VPM no synth, no estilo do MOD-7 do Korg Kronos |
| 0.59.0 | 28/12/2026 | #169 | dc95561 | — | instrumento SH-101 no synth (motor VCO SUB) |
| sem versão | 28/12/2026 | #170 | 160c337 | — | manutenção, sétima rodada |
| 0.58.0 | 25/12/2026 | #165 | ea69b43 | — | correções que mudam o som |
| 0.57.0 | 25/12/2026 | #168 | 3229a0d | — | fidelidade dos Moogs (3º oscilador, escada de 24/18/12/6 dB e OVERLOAD) |
| 0.56.1 | 25/12/2026 | #163 | 6350e2e | — | efeitos da camada param e voltam na nota certa, com qualquer bloco |
| 0.56.0 | 25/12/2026 | #152 | 9c0cfe0 | — | sons do synth em .syx (Juno-106, Prophet-5, DX7) |
| 0.55.0 | 25/12/2026 | #159 | e13644d | — | pianos eletrônicos RMI Electra-Piano, Yamaha CP-30 e Roland EP-30 |
| 0.54.0 | 25/12/2026 | #164 | 7fd55b2 | — | pastas organizadas, mesmo som |
| 0.53.0 | 25/12/2026 | #162 | bdfbfab | — | scripts do PC e do GitHub mais firmes, mesmo som |
| 0.52.0 | 25/12/2026 | #161 | bbeaf3a | — | telas do HISE mais seguras ao gravar e apagar, mesmo som |
| 0.51.0 | 25/12/2026 | #160 | 497df79 | — | leitura de arquivos mais segura, mesmo som |
| 0.50.0 | 25/12/2026 | #155 | f180d2b | — | proteções do motor, mesmo som |
| 0.49.0 | 25/12/2026 | #158 | ee8eb8a | — | cauda e armário com temperamentos, escala .scl, tampa, microfone, novo a velho e nota por nota |
| 0.48.0 | 25/12/2026 | #157 | d585c1a | — | cauda e armário com cordas que ressoam, duplex, tampo, meio pedal e ruídos |
| 0.47.0 | 25/12/2026 | #156 | — | — | TOLERÂNCIA DAS VOZES no synth |
| 0.46.0 | 25/12/2026 | #153 | 5d62ba2 | — | qualidade FIEL nos filtros de época |
| 0.44.0 | 25/12/2026 | #151 | — | — | piano de cauda e de armário calculados |
| 0.43.0 | 25/12/2026 | #150 | a6ec6cc | — | filtros de época mais leves, mesmo som |
| 0.42.0 | 25/12/2026 | #149 | — | — | Moogs novos, sons de fábrica por synth, exportar e importar sons |
| sem versão | 24/12/2026 | #147 | — | — | kv-golden cobre quase todos os parâmetros |
| 0.41.0 | 25/12/2026 | #148 | — | — | pianos elétricos, Hohner Pianet T novo |
| 0.40.0 | 24/12/2026 | #146 | — | — | abafadores e pedais como nos instrumentos reais |
| sem versão | 24/12/2026 | #145 | — | — | manutenção, sexta rodada |
| sem versão | 24/12/2026 | #144 | — | — | repetição e cauda curta certas no ensaio de efeitos |
| sem versão | 23/12/2026 | #143 | — | — | medida de modulação sem engano em som que cai |
| 0.39.0 | 23/12/2026 | #139 | — | — | curva de força para cada teclado |
| sem versão | 23/12/2026 | #140 | — | — | testes programados para qualquer som |
| 0.38.5 | 23/12/2026 | #141 | — | — | nada do STAGE por cima das janelas |
| sem versão | 23/12/2026 | #136 | — | — | som mudo ao trocar de piano conferido |
| sem versão | 23/12/2026 | #138 | — | — | menos calor com o KV Stage aberto |
| 0.38.4 | 23/12/2026 | #137 | — | — | cada tela aparece inteira ao trocar |
| sem versão | 23/12/2026 | #132 | — | — | o otimizador não perde mais o plano de energia |
| sem versão | 23/12/2026 | #133 | — | — | manutenção, quinta rodada |
| 0.38.3 | 23/12/2026 | #134 | — | — | PROGRAM 1 no primeiro clique e tela principal certa |
| 0.38.2 | 23/12/2026 | #131 | — | — | revisão de todas as telas e botões |
| 0.38.1 | 23/12/2026 | #129 | — | — | BOUTIQUE com as fileiras no lugar |
| 0.38.0 | 23/12/2026 | #130 | — | — | SFZ mais completo e plano mestre revisto |
| 0.37.0 | 23/12/2026 | #128 | — | — | abre nas configurações e deixa o PC pronto para tocar |
| sem versão | 22/12/2026 | #122 | — | — | manutenção, quarta rodada |
| 0.36.3 | 22/12/2026 | #126 | — | — | trocar de programa troca também o piano |
| 0.36.2 | 22/12/2026 | #125 | — | — | o som não some mais ao trocar de piano, e os programas importados são gravados |
| sem versão | 22/12/2026 | #123 | — | — | o comando único não acusa mais pendência falsa |
| 0.36.1 | 22/12/2026 | #124 | — | — | falhas de desenho das telas |
| sem versão | 22/12/2026 | #119 | — | — | teste do PC mais preciso, com calor e ventoinha |
| sem versão | 22/12/2026 | #121 | — | — | o comando único completa o projeto do HISE |
| sem versão | 22/12/2026 | #118 | — | — | alertas de segurança do GitHub |
| sem versão | 22/12/2026 | #120 | — | — | um comando só para atualizar, compilar, testar e conferir o PC |
| 0.36.0 | 22/12/2026 | #117 | — | — | MONO e GRAVE MONO no master |
| 0.35.0 | 22/12/2026 | #116 | — | — | luzes do STAGE e visores da BOUTIQUE ao vivo |
| 0.34.2 | 22/12/2026 | #115 | — | — | kv-golden com o melhor das outras ferramentas, e bend e pedal que ficavam presos |
| 0.34.1 | 22/12/2026 | #113 | — | — | todos os botões e telas testados e corrigidos |
| sem versão | 22/12/2026 | #112 | — | — | manutenção, terceira rodada |
| 0.34.0 | 22/12/2026 | #114 | — | — | todos os recursos de arpejo do Nord e dos VSTs |
| 0.33.0 | 22/12/2026 | #111 | — | — | editor de arpejo em passos, compatível com o Nord |
| 0.32.5 | 22/12/2026 | #105 | — | — | o arpejador funciona no FM-X |
| 0.32.4 | 22/12/2026 | #102 | — | — | correções da revisão do SIMD |
| sem versão | 22/12/2026 | #110 | — | — | sobras do começo do projeto retiradas |
| sem versão | 22/12/2026 | #107 | — | — | QA completo no GitHub |
| 0.32.3 | 22/12/2026 | #106 | — | — | o KV toca com o driver de áudio ocupado |
| sem versão | 22/12/2026 | #103 | — | — | o X fecha o programa mesmo com o áudio parado |
| 0.32.0 | 22/12/2026 | #99 | — | — | REALISMO, corpo e estéreo em todos os motores |
| sem versão | 22/12/2026 | #100 | — | — | manutenção, segunda rodada |
| 0.31.0 | 22/12/2026 | #97 | — | — | mais volume, com o VOLUME DA SAIDA |
| 0.30.0 | 22/12/2026 | #96 | — | — | SIMD no motor, várias notas do synth calculadas juntas |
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
| 29/12/2026 | motor da 0.63.0 (kv-nord-info, build 548) | kv-nord-info nos 6 pacotes da pasta NORD que não são de Stage | 83 de 83 programas do Electro 6, Piano 4, Piano 5 e Grand 2 lidos e 256 de 256 timbres iguais; Wave 2: 0 de 25, corrigido na 0.63.1. Só leitura, ninguém ouviu | Ok; Wave 2 a repetir |
| 24/12/2026 | 0.39.0 build 401 | build/Atualizar-Tudo.ps1 (01:50), com o PC sem nada aberto | Som igual em 1881 de 1881 cenários; 12 OK, 0 ATENÇÃO, 0 FALHOU; mais pesado: 31,4%. Ninguém ouviu o som nem olhou a janela do KV | Ok; falta ouvir |
| 24/12/2026 | 0.39.0 | kv-golden ensaio (01:20 a 02:23): IRs da pasta NORD | As 15 IRs da pasta NORD abrem bem. Só medidas, ninguém ouviu | Ok; falta ouvir |
| 23/12/2026 | 0.38.3 build 372 | build/Medir-Calor.ps1, duas rodadas (17:27 e 20:03), KV aberto no SETTINGS | No ritmo de tocar o cenário mais pesado. Como hoje: 85,7 e 84,1 °C em média, pico de 94 °C. Limite de 2,4 GHz: 72,7 e 67,8 °C, pico de 88 e 82 °C, mesmo uso (32%). Limite de 2,0 GHz: 64,4 °C, uso de 38,5% e pior bloco de 93,5%. Mínimo de 5% sem limite: 87,4 °C | Ok: 2,4 GHz é o melhor |
| 23/12/2026 | 0.38.3 build 372 | build/Atualizar-Tudo.ps1 (16:39) e telas na janela do KVStage.exe (19:15) | Comando único até o fim em 17 min. 11 OK, 1 ATENÇÃO (calor), 0 FALHOU; mais pesado: 32,9%; até 94 °C, de 2,7 para 2,1 GHz. Fechar e abrir o KV em 2 segundos: tudo voltou como estava. Listas do STAGE, botões do SETTINGS e as 7 abas da BOUTIQUE certos | Ok; calor |
| 23/12/2026 | 0.37.0 build 349 | build/Atualizar-Tudo.ps1 (13:20) e abertura com o OTIMIZAR | Comando único até o fim em 35 min. Som igual em 1881 de 1881 cenários; 11 OK, 1 ATENÇÃO (calor), 0 FALHOU. Média de 93 °C, 2,1 a 2,9 GHz. Mais pesado: 32,2%. TUDO + synth A-D na MÁXIMA: bloco 480 com 32,0%, bloco 128 com 32,2% e bloco 64 com 33,3%. O KV abriu no SETTINGS, otimizou e voltou tudo ao fechar; aberto sem tocar, 80 °C de média e 0,8% de CPU | Ok; calor |
| 23/12/2026 | 0.37.0 build 349 | Janela do KVStage.exe, com clique de verdade (13:41) | Troca de programa certa em 9 programas dos bancos N (piano, timbres, órgão, efeitos e nome); STORE em H09 e H10 gravou e reabriu com o piano certo. Luzes dos faders e espectro da BOUTIQUE se mexem com notas do teclado da tela. O som não foi ouvido. Três defeitos de tela, corrigidos na 0.38.3 | Ok; falta ouvir |
| 23/12/2026 | 0.36.3 build 342 | build/Testar-KV.ps1 (9:46), navegador e KV Stage fechados | Som igual em 1881 de 1881 cenários; 11 OK, 1 ATENÇÃO, 0 FALHOU. 90 a 94 °C e 2,0 a 2,8 GHz: o calor vem do próprio teste. TUDO + synth A-D na MÁXIMA: bloco 480 com 30,7%, bloco 128 com 30,6%, bloco 64 com 34,5% e 96 kHz com 58,6%. SIMD com tudo ligado: 64% a 68% menos na MÁXIMA. Parado, o PC fica em 54 a 61 °C | Ok; calor |
| 23/12/2026 | 0.36.3 build 342 | build/Atualizar-Tudo.ps1 (8:57) | Comando único até o fim em 21 min; programa abriu com o motor novo. Som igual em 1881 de 1881 cenários; 10 OK, 3 ATENÇÃO, 0 FALHOU. PC a 94 °C e processador de 3,0 para 2,0 GHz. TUDO + synth A-D na MÁXIMA: bloco 480 com 31,0%, bloco 128 com 42,7% (a 2,0 GHz), bloco 64 com 38,5% e 96 kHz com 62,5%. Telas vistas na janela do .exe: EDITAR do SYNTH, maximizar e restaurar certos | Ok; calor |
| 22/12/2026 | 0.36.0 build 317 | build/Atualizar-Tudo.ps1 (21:29), navegador fechado | Comando único até o fim em 15 min: nó KVStage23, KVStage.exe das 21:28, programa abriu com o motor novo. Som igual em 1881 de 1881 cenários; 10 OK, 0 ATENÇÃO, 0 FALHOU. TUDO + synth A-D na MÁXIMA: bloco 480 com 29,2%, bloco 128 com 29,2%, bloco 64 com 31,5% e 96 kHz com 56,7% | Ok |
| 22/12/2026 | 0.35.0 build 303 | build/Testar-KV.ps1 (19:47), navegador fechado | Som igual em 1876 de 1876 cenários. TUDO + synth A-D na MÁXIMA: bloco 480 com 29,7%, mas bloco 128 com 43,2%, bloco 64 com 50,7% e 96 kHz com 96,9%, mais que dez minutos antes. Com os testes rodando, na mesma noite: 93-94 °C e processador de uns 3,9 para 2,5 a 3,0 GHz | Calor provável; o teste novo anota (tarefa 131) |
| 22/12/2026 | 0.34.2 build 300 | build/Testar-KV.ps1 (19:37), navegador fechado | Som igual em 1876 de 1876 cenários. TUDO + synth A-D na MÁXIMA, bloco 480: 31,1% (58,8% na 0.29.0); bloco 128: 31,8% (50,9%); 96 kHz: 62,5% (101,2%) | Ok |
| 22/12/2026 | 0.34.2 build 300 | build/Testar-KV.ps1 (19:10), Chrome aberto | 8 OK, 3 ATENÇÃO, 0 FALHOU; som igual ao oficial em 1876 de 1876 cenários. TUDO + synth A-D na MÁXIMA, bloco 480: 40,9% (58,8% na 0.29.0); bloco 128: 39,5% (50,9%). O KV Stage ainda não foi aberto com este motor: o diag.txt é do build 202 | Ok; falta gerar o .exe novo e tocar |
| 22/12/2026 | 0.34.2 build 300 | kv-bench simd, Chrome aberto | SIMD com 8 por vez: 29% a 79% menos CPU conforme o motor; tudo ligado na MÁXIMA, de 145,8% para 51,5% de um núcleo; som igual bit a bit | Ok (tarefa 95) |
| 21/12/2026 | 0.29.0 build 202 | build/Testar-KV.ps1 -Limpar (23:44) | 8 OK, 3 ATENÇÃO, 0 FALHOU; som igual em 1766 de 1766 cenários. TUDO + synth A-D na MÁXIMA, bloco 480: 58,8%; bloco 128: 50,9% | Ok (tarefa 91) |
| 21/12/2026 | 0.28.0 build 196 | build/Testar-KV.ps1 (21:23) | 9 OK, 2 ATENÇÃO, 0 FALHOU; som igual ao oficial em 1766 de 1766 cenários. Tocando: média 2,0%, pior bloco 18,3%, nenhum acima de 100%. TUDO + vocoder na MÁXIMA, bloco 480: 51,1%. TUDO + synth A-D na MÁXIMA, bloco 128: 65,2% (era 52,8%) | Ok; ver o bloco 128 (tarefa 91) |
| 21/12/2026 | 0.28.0 build 196 | Atualizar o PC | Motor e scripts atualizados, nó do HISE compilado (20:57) e KVStage.exe gerado (21:18) | Ok |
| 19/12/2026 | 0.18.3 build 143 | build/Testar-KV.ps1 -Limpar | 9 OK, 2 ATENÇÃO, 0 FALHOU. Núcleos soltos 61% contra 64% presos. Na MAX com o .exe novo, nenhum bloco acima de 100% (pior 85,8%), som limpo no ouvido do Kalvin | Ok |
| 19/12/2026 | build 141 | build/Testar-KV.ps1 -Limpar | 8 OK, 2 ATENÇÃO, 0 FALHOU. O cenário mais pesado em 54% (73% com o Chrome aberto) | Ok |
| 19/12/2026 | build 139 | build/Testar-KV.ps1, com o Chrome aberto | 7 OK, 2 ATENÇÃO, 0 FALHOU. Som igual nos 419 cenários; tudo na MAX com bloco 480 a 56%, 96 kHz a 114% | Ok; 96 kHz não cabe na MAX |
| 19/12/2026 | 0.18.2 | Gerar o .exe no HISE | O export parou em "Hardcoded FX Sanity check failed / Missing parameter: PianoBodyIR": o projeto tinha aberto sem a dll do efeito compilada, e o HISE guardou os parâmetros antigos. Compilar a dll, salvar, fechar e abrir o HISE de novo resolveu | Ok |
| 19/12/2026 | 0.18.2 | ASIO com o navegador usando a UR22 | "ASIO could not be opened" e o programa não fecha no X; em 19/12 de novo, com o navegador aberto | A troca da 0.18.2 não acontecia na abertura; refeita na 0.32.3 (falta conferir no PC). |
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

### Correção 6.18 em detalhe: SIMD, várias notas juntas (0.30.0)

**Problema.** As notas do synth são quase todo o trabalho do motor, e ele calculava uma por vez. Na MÁXIMA com tudo ligado sobra pouca folga no PC de palco.

**Ideia.** SIMD é o processador fazer a mesma conta em 4 números (SSE2) ou em 8 (AVX2, o caso do i7-8550U) de uma vez. As notas não dependem umas das outras, então 4 ou 8 podem ser calculadas juntas. Nos efeitos, o que se repete são os dois canais, as bandas do VOCODER, as linhas do REVERB e as subamostras da válvula do AMP.

**O que foi feito.** Primeiro uma simulação, só nas ferramentas de teste (PR #91). Depois, com o "vamos implementar" do Kalvin (22/12), o motor passou a usar (PR #96): ele vê o processador e escolhe 4 ou 8 por vez. `KV_SIMD=0` desliga. O `diag.txt` diz o que está em uso.

**Cuidado com cada motor.** Os 21 foram medidos com 1, 2, 4 e 12 notas, em blocos de 64 e de 480. Dali saíram três ajustes: com uma nota só o SIMD gastava até 36% mais na MÁXIMA, então uma nota sozinha segue o caminho de antes; o FM-X só refaz a exponencial de cada operador quando o nível muda; o VETOR calcula uma vez só o lugar nas 4 tabelas que lê.

**Como foi medido.** Na nuvem, ferramenta compilada para AVX2, 48 kHz, bloco de 480, 12 notas, em % de um núcleo, a menor de várias medidas alternadas. Os números variam entre rodadas, então vale a proporção.

Tudo ligado:

| Cenário | Uma por vez (até a 0.29.0) | 4 por vez | 8 por vez |
|---|---|---|---|
| só o synth A-D e os efeitos, desligada | 55,37 | 22,02 (-60%) | 18,51 (-67%) |
| piano, órgão, synth A-D e efeitos, desligada | 61,00 | 26,68 (-56%) | 23,28 (-62%) |
| só o synth A-D e os efeitos, econômica | 66,18 | 26,74 (-60%) | 22,27 (-66%) |
| piano, órgão, synth A-D e efeitos, econômica | 70,44 | 31,83 (-55%) | 27,05 (-62%) |
| só o synth A-D e os efeitos, máxima | 93,85 | 36,49 (-61%) | 28,95 (-69%) |
| piano, órgão, synth A-D e efeitos, máxima | 99,76 | 41,67 (-58%) | 34,23 (-66%) |

Motores do synth, de uma nota por vez para 8:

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

Efeitos (o custo é o mesmo nos 3 modos):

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

Ficaram como são, porque há pouca conta para juntar: REVERB Spring, MOD1 Tremolo, MOD1 AutoPan, MOD1 RingMod, MOD1 Pump, MOD1 Suitcase, MOD2 Chorus, MOD2 Flanger, MOD2 Spin, MOD2 Detune, COMP + DELAY.

**Som.** Igual bit a bit: as 1766 assinaturas do `kv-golden hashes` são as de antes, e os 2058 casos do `kv-golden simd` (686 cenários nos 3 modos) saem iguais com 1, 4 e 8 por vez. O modo rápido opcional, desligado, (`KV_SIMD_RAPIDO=1`) muda o som em até -120 dBFS nos motores e -91 dBFS nos efeitos, e só compensa nos motores com muitos senos, como o FM-X.

**Revisão (22/12, PR #102, 0.32.4).** O código foi relido e um teste novo (`simd_trocas`) passou a trocar parâmetros, efeitos e motores ao acaso com notas soando. Achou dois erros do SIMD: o ENSEMBLE logo depois do SPIN lia o lado direito com o atraso errado, porque o SPIN só escreve no atraso da esquerda; e, com o REALISMO e a SOBREAMOSTRAGEM, o estado das cópias andava também nas notas que não têm cópias. Achou também dois erros antigos, que valiam com e sem SIMD: o FÍSICO virava um número inválido com notas perto de 11 kHz, e, ao trocar do FORMANTES para o BANCO DE FILTROS com notas soando, o fim dessas notas saía com os filtros errados. Os quatro estão corrigidos, e a troca da SOBREAMOSTRAGEM com o órgão ganhou um silêncio maior (~32 ms no total), porque a caixa da LESLIE repetia o degrau da troca depois da volta do som; 1000 sorteios saíram iguais com 0, 4 e 8 por vez. As trocas entraram no `kv-golden`: 20 cenários fixos `troca_*` e o comando `kv-golden trocas`, que sorteia histórias e mostra a causa quando uma falha.

**Outras ferramentas (22/12, PR #115, 0.34.2).** O `kv-golden` ganhou o que havia de melhor em Audio Attest, pluginval, AudioSnapshotTesting, insta-fun e DawDreamer ([lista](testes-audio.md)). O comando novo `sujeira`, que abre um programa num motor que já tocou outro, achou um erro antigo: o bend, a roda e o pedal ficavam presos ao abrir um programa que não os aceita. Corrigido. Achou também que a camada B do órgão soa com volume diferente conforme a hora em que é ligada (tarefa 123, precisa ser ouvida antes).

**Achado no caminho.** O GitHub, que compila para Windows, acusou o BANCO DE FILTROS diferente no último bit: lá a potência inteira usa outra função. O SIMD passou a chamar a mesma função do motor.

**Limites.** Arpejo e amostras Nord no synth seguem uma nota por vez, e o piano e o órgão não usam. O ganho aparece a partir de duas notas.

**Medida no PC de palco (22/12, 0.34.2 build 300, tarefa 95).** Feita com o Chrome aberto, que aumenta os números; vale a proporção. O ganho da nuvem se confirma: com 8 por vez, de 29% a 79% menos por motor, som igual bit a bit.

| Cenário | 1 por vez | 4 por vez | 8 por vez |
|---|---|---|---|
| só o synth A-D e os efeitos, desligada | 69,25 | 30,75 (-56%) | 24,96 (-64%) |
| piano, órgão, synth A-D e efeitos, desligada | 78,01 | 37,37 (-52%) | 32,95 (-58%) |
| só o synth A-D e os efeitos, econômica | 83,05 | 38,33 (-54%) | 31,18 (-62%) |
| piano, órgão, synth A-D e efeitos, econômica | 99,20 | 44,89 (-55%) | 38,87 (-61%) |
| só o synth A-D e os efeitos, máxima | 136,39 | 51,13 (-63%) | 41,54 (-70%) |
| piano, órgão, synth A-D e efeitos, máxima | 145,77 | 58,13 (-60%) | 51,54 (-65%) |

No `Testar-KV.ps1` do mesmo dia, "TUDO + synth A-D" na MÁXIMA, bloco 480, ficou em 31,1% com o navegador fechado, contra 58,8% na 0.29.0 nas mesmas condições (bloco 128: 31,8% contra 50,9%). O BANCO DE FILTROS é o que menos ganha (29% a 46% menos, contra 58% a 60% na nuvem). Todas as tabelas do PC estão em [`simd-vozes.md`](simd-vozes.md).

**Medida refeita e calor (tarefa 131, PR #119).** O `kv-bench simd` ganhou uma medida que se repete melhor (na nuvem, o ganho muda no máximo 1 ponto entre rodadas, contra 5,2 antes) e diz a margem de cada linha. O `Testar-KV.ps1` anota temperatura, velocidade do processador e, se um programa de sensores mostrar, a ventoinha. No PC de palco, com os testes rodando, a temperatura chegou a 93-94 °C e o processador caiu de uns 3,9 para 2,5 a 3,0 GHz.

**O que falta.** Ver por que o BANCO DE FILTROS ganha menos no Windows, e decidir o modo rápido, que muda o som e precisa ser ouvido. A decisão 8.12 está tomada.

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
| 6.11 | Visual do EDITAR (seletores e visor preto) | PR #178 | **Testar no PC** (tarefa 23) | 0.62.0 | 29/12: esboço aprovado pelo Kalvin; o som não muda |
| 6.12 | Tela Boutique a partir do esboço 3 | Decisão sobre a Boutique | **Testar no PC** (tarefa 84) | 0.27.0 | Igual ao esboço 3 (KVBoutique.js); desde a 0.29.0 se ajusta à janela |
| 6.13 | Ler presets do Electro 6, Piano 4/5, Grand 2 e Wave 2 | PR #177 e #184 | **Testar no PC** (tarefa 22) | 0.63.1 | Timbres conferidos no PC em 29/12 (83 programas, 256 timbres). Wave 2 corrigido na 0.63.1. Falta ouvir. |
| 6.14 | Direção e oitavas do arpejo e afinação fina do .ns4p | 2 ou 3 arquivos .ns4p | **Testar no PC** (tarefa 20) | — | — |
| 6.15 | Correções que saírem das Etapas 4 e 5 | Dados do PC | **Esperando testes** | — | Sai do que os testes no PC acharem |
| 6.16 | Juntar as duas cópias dos scripts (Scripts/ e hise/Scripts/) | Decisão 8.10 | **Feito** | — | PR #90: os scripts ficam só em hise/Scripts/; o protótipo dos macros foi para layout/macros-v4/. O PC já usava hise/Scripts (conferido em 21/12) |
| 6.17 | Modos novos de síntese | Etapa 5 e decisão 8.5 | **Testar no PC** (tarefas 58, 61, 62, 63, 64) | 0.20.0 e 0.21.0 | FORMANTES, BANCO DE FILTROS, ACOPLADOS, RUÍDO e RESSÍNTESE no synth |
| 6.18 | SIMD: várias notas do synth e contas dos efeitos calculadas juntas | Medida no PC feita (tarefa 95) | **Feito** | 0.30.0 | PR #91 (simulação) e #96 (no motor): 21 motores e efeitos, nos 3 modos; 48% a 76% menos por motor na nuvem e 29% a 79% no PC de palco (22/12, Chrome aberto), som igual bit a bit. Números no fim da seção 6 |
| 6.19 | Volume baixo com os faders no máximo | Decisão 8.11 | **Testar no PC** (tarefa 106) | 0.31.0 | PR #97: VOLUME DA SAIDA no SETTINGS (0 a +12 dB, nasce em +6). O padrão do motor é 0 e as assinaturas antigas são as mesmas |
| 6.20 | Comparar os motores com VSTs externos, no PC | Ouvir o REALISMO (tarefa 115) e escolher os VSTs | **A fazer** (tarefa 117) | — | Pedido do Kalvin de 22/12, para mais adiante. Continua a comparação com as bibliotecas Nord (docs/realismo.md) |
| 6.21 | Revisão do SIMD: ENSEMBLE depois do SPIN, REALISMO com notas roubadas, FÍSICO agudo e FORMANTES para BANCO DE FILTROS | PR #102 | **Feito** | 0.32.4 | 22/12: achados na revisão do código e nas trocas sorteadas do kv-golden; o resto do som é igual bit a bit |
| 6.22 | Botões, listas e visores do STAGE, EDITAR, SETTINGS e BOUTIQUE: duplo clique, LEDs, valores velhos no STAGE e espaçamento | PR #113 | **Testar no PC** (tarefa 126) | 0.34.1 | 22/12: achados pelo teste que clica em tudo; o som não muda |
| 6.23 | Bend, roda e pedal presos ao abrir um programa que não os aceita | PR #115 | **Feito** | 0.34.2 | 22/12: achado pelo kv-golden sujeira. O gesto de soltar era ignorado; agora o motor solta sozinho quando o programa deixa de aceitar. |
| 6.24 | Botões do painel: borda do fader cortada, sombra de um quadro vazando no seguinte, sombra girando com o knob | PR #116 | **Testar no PC** (tarefa 127) | 0.35.0 | 22/12: achados pelo Kalvin no fader do SYN D; tools/qa/sombras.py confere todas as tiras em todo PR |
| 6.26 | Atualizador: imagens do painel não chegavam ao PC, e scripts novos entravam com a dll velha enquanto o GitHub gerava a nova | PR #120 | **Feito** | sem versão | 22/12: as 12 tiras de imagem da 0.35.0 estavam faltando em C:\KV\KVStage\Images; agora o atualizador copia as imagens e espera a dll da versão certa |
| 6.27 | Telas: botões do EDITAR cortados, janela que não acompanhava o maximizar e o restaurar, e botões de texto apagados | PR #124 | **Feito** | 0.36.1 | 22/12: achados pelo Kalvin em duas capturas. O simulador escondia o corte; agora o testar-telas.js acusa. 23/12: conferido no PC. |
| 6.28 | Motor mudo até reabrir depois de duas trocas de piano com notas soando | PR #125 | **Feito** | 0.36.2 | 22/12: a nota antiga era lida no piano novo, que tem menos gravações. Agora ela some antes de o piano novo entrar, e um motor calado tenta de novo a cada segundo |
| 6.29 | IMPORTAR TUDO, STORE e SAVE PROG diziam que gravaram, mas o arquivo não ia para a pasta de programas | PR #125 | **Testar no PC** (tarefa 134) | 0.36.2 | 22/12: agora grava na hora, no arquivo certo, confere no disco e avisa se falhou; tools/qa/testar-programas.js em todo PR |
| 6.30 | Ao abrir um programa, o piano da camada A não trocava e a tela mostrava o nome errado | PR #126 | **Feito** | 0.36.3 | 22/12: o HISE devolve texto solto como zero; agora o caminho vai no objeto do KVNames. Conferido com o catálogo real em tools/qa/testar-programas.js 28/12: o Kalvin informou que já foi feito. |
| 6.31 | BOUTIQUE: fileiras de blocos desenhadas na mesma altura, uma tapando a outra | PR #129 | **Feito** | 0.38.1 | 23/12: visto numa foto do PC. O simulador não via; agora o analisar-scripts.js acusa em todo PR. Conferido no PC em 23/12 com a 0.38.3. |
| 6.32 | Listas das telas pretas abriam numa busca vazia ("undefined"), sem mostrar bancos, pianos, sons e motores | PR #131 | **Feito** | 0.38.2 | 23/12: um "reg k" da raiz tapava a tecla recebida. O simulador não via; agora o analisar-scripts.js acusa em todo PR. Conferido no PC em 23/12 com a 0.38.3. |
| 6.33 | SYN B, SYN C e ORGAN B com valores fora da faixa ao abrir o programa | PR #131 | **Feito** | 0.38.2 | 23/12: estado antigo guardado no projeto, de antes da ordem atual dos parâmetros. A camada com valor impossível volta ao som de fábrica. 28/12: o Kalvin informou que já foi feito. |
| 6.34 | Desenho: luzes por cima do EDITAR, IR DO CORPO sobre AMP / MICROFONE no CP-70/CP-80, botões do SETTINGS quase invisíveis, textos cortados ou fora do lugar | PR #131 | **Feito** | 0.38.2 | 23/12: achados na revisão das 129 telas e estados com o programa de verdade. 28/12: o Kalvin informou que já foi feito. |
| 6.35 | Tela principal: primeiro clique no PROGRAM 1 sem efeito, nome de seção desligada na tela e luzes dos faders por cima da BOUTIQUE | PR #134 | **Feito** | 0.38.3 | 23/12: vistos no PC com a 0.37.0. testar-programas.js e testar-aovivo.js conferem os três em todo PR. 28/12: o Kalvin informou que já foi feito. |
| 6.36 | Troca de tela em pedaços: botões e textos mudavam antes ou depois do desenho do painel, e o visor da aba anterior ficava por cima | PR #137 | **Feito** | 0.38.4 | 23/12: o HISE aplicava as mudanças e os desenhos em momentos diferentes. Agora espera os scripts e mostra de uma vez; a BOUTIQUE e o EDITAR redesenham menos. Conferido no PC em 23/12 com a 0.38.4, sem notas tocando. |
| 6.38 | Peças do STAGE por cima das janelas: luz do PNO A no SETTINGS e áreas de clique invisíveis no SETTINGS e no EDITAR | PR #141 | **Feito** | 0.38.5 | 23/12: o HISE esquecia, ao montar a tela, quais painéis ficam na frente. Corrigido no HISE; testar-sobreposicao.js confere em todo PR. 28/12: o Kalvin informou que já foi feito. |
| 6.37 | Força das notas igual para qualquer teclado: não havia como compensar um teclado que manda forte ou fraco demais | PR #139 | **Feito** | 0.39.0 | 23/12: SETTINGS > SEU TECLADO, com 48 modelos e o Padrao, que não muda nada. testar-teclado.js confere em todo PR. 28/12: o Kalvin testou e respondeu "Aqui deu certinho" (não disse se ficou com a curva do PX-330 ou com o Padrao). |
| 6.39 | Volume e afinação dos motores: degrau de força no CP-70/80, FLAUTA e METAL desafinados ou mudos, corda dedilhada e ACOPLADOS com volume sorteado a cada nota | PR #172 | **Testar no PC** (tarefa 158) | 0.61.1 | 28/12: achado pelo kv-golden ensaio nos 41 motores; um teste automático para cada correção. |
| 6.40 | Script que o HISE recusa: local dentro de uma function comum (importar .syx) parava a geração do KVStage.exe | PR #175 | **Testar no PC** (tarefa 159) | 0.61.1 | 28/12: achado na atualização do PC. O hise-check passa a acusar esse caso em todo PR. |
| 6.41 | PANIC não calava os pianos calculados com o pedal no fundo, e o KB HOLD do arpejo contava uma tecla a mais ao repetir notas com o pedal | PR #176 | **Testar no PC** (tarefa 160) | 0.61.4 | 29/12: achado na revisão do código do motor. Um teste automático para cada defeito. |
| 6.42 | O motor falhava ao trocar o piano calculado de CAUDA para ARMARIO depois de uns segundos de silêncio | PR #182 | **Testar no PC** (tarefa 161) | 0.61.5 | 29/12: a posição de leitura do tampo não voltava ao começo na troca. Um teste automático para o caso. |
| 6.43 | A lista do visor continuava aberta por cima do EDITAR, do SETTINGS e da BOUTIQUE | PR #187 | **Testar no PC** (tarefa 164) | 0.64.1 | 29/12: visto pelo Kalvin no PC. A lista fecha quando uma janela abre; testar-sobreposicao.js confere as 4 listas com as 8 janelas. |
| 6.44 | O EDITAR da cauda e do armário calculados abria a página do piano elétrico, e trocar a pasta do IR dava erro em 6 pianos | PR #190 | **Testar no PC** (tarefa 166) | 0.65.1 | 30/12: visto no PC. Página própria para os dois; teste automático com os 13 pianos. |

<!-- correcoes:fim -->

### Problemas no PC

<!-- problemas:inicio -->

| # | Problema | Situação | Versão | Observação |
|---|---|---|---|---|
| P1 | O X não fecha o programa (4.2) | **Testar no PC** (tarefa 90) | — | O HISE só fechava dentro da rotina de áudio. O build/Corrigir-HISE.ps1 (o atualizador roda ele) põe um limite de 0,7 s. Falta exportar o .exe e conferir |
| P2 | ASIO ocupado pelo navegador | **Testar no PC** (tarefa 87) | 0.32.3 | A troca da 0.18.2 não acontecia na abertura. Na 0.32.3 o programa já abre tocando pelo Windows Audio (UR22, saída padrão ou outra), sem o aviso que prendia a tela, e troca sozinho se o áudio parar; SETTINGS > TENTAR ASIO volta. Falta conferir no PC |
| P3 | Navegador pesando durante o show | **Contorno** | 0.18.0 | Tirar tempo do processador faz blocos atrasarem na MAX. No palco: navegador fechado, carregador ligado e build/Otimizar-Windows.ps1 (-Desfazer volta tudo) |
| P4 | Bloco 128 mais pesado na 0.28.0 (52,8% para 65,2%) | **Feito** | — | TUDO + synth A-D na MÁXIMA, no Testar-KV.ps1 de 21/12; o bloco 64 não subiu |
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
| 8.3 | Histórico do Git e licença | Só importa se o KV for distribuído | **Aguardando você** | — |
| 8.4 | Marcas de versão (tags) no GitHub | Criar na versão candidata da Etapa 9 (só pelo site, o Claude não consegue) | **Aguardando você** (tarefa 28) | — |
| 8.5 | Modos novos de síntese e ideias maiores | Só depois da Etapa 5 | **Decidida em parte** | Os modos novos entraram a pedido do Kalvin (6.17). Faltam as ideias maiores: tarefas 60, 66 e 67 |
| 8.6 | Itens fechados por medição | Aceitar como estão | **Aguardando você** | — |
| 8.7 | Desejos da Boutique (EQ dinâmico, compressor de grupo, M/S) | Depois da tela montada (6.12) | **Aguardando você** | — |
| 8.8 | Padrão da SOBREAMOSTRAGEM e do ZDF | Depois de ouvir (7.3) | **Aguardando você** | — |
| 8.9 | AMP sempre a 4x | — | **Decidida** | Sim, feito na 0.17.0 |
| 8.10 | Qual cópia dos scripts é a oficial | hise/Scripts/ (já é a usada no PC) | **Decidida** | hise/Scripts/, decidido em 21/12 e feito no PR #90 |
| 8.11 | Baixar os volumes internos | Subir a saída em vez de baixar | **Decidida** | 22/12: o Kalvin pediu mais volume, o contrário de baixar. Feito com o VOLUME DA SAIDA (6.19) |
| 8.12 | SIMD no motor que toca | Sim, para todos os motores do synth | **Decidida** | Decidido em 22/12, feito na 0.30.0 (6.18) |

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
8. Ouvir o REALISMO em todos os motores e dizer quais ainda soam magros ou sintéticos (Aguardando você, tarefa 115)
9. Revisão de todos os motores: tocar o CP-70 e o CP-80 do fraco ao forte (sem degrau de volume), e no synth a corda dedilhada do FÍSICO e o ACOPLADOS repetindo a mesma nota (Testar no PC, tarefa 158)
10. Ouvir o VOLUME DA SAIDA em +6 dB (SETTINGS) e escolher o valor (Testar no PC, tarefa 106)
11. Importar de novo a pasta NORD (SETTINGS > IMPORTAR TUDO) e conferir se os programas dos bancos N abrem; gravar um com o STORE (Testar no PC, tarefa 134)
12. Atualização do PC: o HISE parava ao preparar o KVStage.exe (script do importar .syx do EDITAR). Rodar o Atualizar-Tudo de novo (Testar no PC, tarefa 159)
13. PANIC com o pedal no fundo: tem de calar qualquer piano na hora. KB HOLD do arpejo: depois de repetir notas com o pedal, um acorde novo troca o antigo (Testar no PC, tarefa 160)
14. Trocar o piano calculado de CAUDA para ARMARIO depois de uns segundos sem tocar: o som não pode falhar (Testar no PC, tarefa 161)
15. Código dividido em arquivos por assunto: gerar o KVStage.exe com o Atualizar-Tudo e abrir o programa, o EDITAR, a BOUTIQUE e o SETTINGS (Testar no PC, tarefa 163)
16. Lista do visor aberta por cima do EDITAR: abrir a lista do piano, do synth, do órgão e da tela principal e tocar em EDITAR, SETTINGS e BOUTIQUE; a lista tem de fechar (Testar no PC, tarefa 164)
17. Programas de fábrica (bancos K1 a K20): gerar o KVStage.exe, abrir os bancos pela seta e pela lista, ouvir e dizer quais ficam, quais mudam e quais saem (Testar no PC, tarefa 165)
18. Decisões da seção 9: 8.2, 8.3, 8.4, 8.5, 8.6, 8.7, 8.8

<!-- proximos:fim -->

---

## 11. Como atualizar o PC depois de cada mudança

Feche o HISE e o KV Stage e rode no PowerShell. Este comando faz tudo: atualiza, compila o nó, gera o `KVStage.exe`, testa e confere (com `-SoVer` no fim, só mostra o que falta):

```powershell
cd C:\KV\kv-stage; git pull --ff-only origin main; if ($?) { powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-Tudo.ps1 }
```

O `git pull` vem antes porque o PowerShell lê o script inteiro ao começar: sem ele, a versão nova do atualizador só valeria na rodada seguinte. O atualizador (`build/Atualizar-KV.ps1`, que o comando único chama) guarda uma cópia do que existe em `C:\KV\backup`, baixa a `kv_nord.dll` do ramo `builds`, copia os scripts e as imagens para `C:\KV\KVStage` e baixa as ferramentas para `C:\KV\ferramentas`. O resumo de tudo fica em `C:\KV\testes\atualizar-tudo.txt`; cole no chat se algo ficar pendente.

---

## 12. Referências

- [CHANGELOG.md](../CHANGELOG.md): o que mudou em cada versão, com PR e commit.
- [docs/P0-sobreamostragem.md](P0-sobreamostragem.md): onde há sobreamostragem e quanto serrilhado cada estágio tem.
- [docs/threads-e-alocacoes.md](threads-e-alocacoes.md): motor sem pedir memória durante o som.
- [docs/plano-mestre-status.md](plano-mestre-status.md): quadro do plano mestre (STAGE e BOUTIQUE).
- [docs/decisoes.md](decisoes.md): decisões de cada parte.
- [build/Atualizar-Tudo.ps1](../build/Atualizar-Tudo.ps1): um comando só para atualizar, compilar, testar e conferir.
- [build/Atualizar-KV.ps1](../build/Atualizar-KV.ps1): atualizador do PC.
- [build/Otimizar-Windows.ps1](../build/Otimizar-Windows.ps1): prepara o Windows para tocar (e `-Desfazer`).
- [build/Medir-Calor.ps1](../build/Medir-Calor.ps1): compara o calor do notebook com ajustes de energia diferentes.
- [build/Analisar-PC.ps1](../build/Analisar-PC.ps1): o que pesa no PC, para o SETTINGS > OTIMIZAR O PC.
- Ferramentas no ramo `builds`: `kv_nord.dll`, `kv-engine-teste.exe`, `kv-bench.exe`, `kv-golden.exe`, `kv-aliasing.exe`, `kv-nord-teste.exe`, `kv-nord-info.exe`, `kv-biblioteca.exe`.
