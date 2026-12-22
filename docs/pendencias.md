# O que falta

Gerado por `tools/tarefas/gerar.py` a partir da planilha [`docs/tarefas/KV-Stage-Tarefas.xlsx`](tarefas/KV-Stage-Tarefas.xlsx) (aba Tarefas). Não editar à mão: mude a planilha e rode o script.

Planilha: Atualizada em 22/12/2026 às 00:47 (telas da 0.29.0). A aba 'O que falta', o docs/pendencias.md e o README saem desta aba pelo tools/tarefas/gerar.py.

**44 pendentes.**

## No PC: tocar, ouvir e atualizar (36)

| # | Tarefa | Prioridade | Status | Fase | PR / versão | Observações |
|---|---|---|---|---|---|---|
| 48 | Oversampling nas saturações (guia 0.6.1): medir serrilhado e pôr 2x a 4x (ou ADAA) só onde serrilha | Alta | Testar no PC | 2 Oversampling | PR #26, #42, #44, #45, #57, #59 | Guia de síntese 15/12. Conferido no código: osciladores já são sem serrilhado na origem (polyBLEP), escada Moog a 2x, filtros de época LEVE 1x e ALTA 2x. Sem sobreamostragem: drive do filtro, SynthDrive/MasterDrive, fita, transformador, AMP, CALOR e FM. Fazer antes dos modos novos. Medir com seno agudo e drive alto; conferir kv-golden e kv-bench e ouvir (muda o som). Plano mestre: P0 / Fases 1-2, primeira entrega. 15/12: PR #26 juntado (OversampleMode no EDITAR > MASTER, padrão DESLIGADA; relatório docs/P0-sobreamostragem.md). Falta ouvir no PC e escolher o padrão. 21/12: também: válvula do AMP sempre 4x (0.17.0), seções alinhadas (0.17.1), trocar tocando sem estalo (0.17.2), mais leve (0.18.6/0.18.7). Falta ouvir ECO e MAX no PC. |
| 49 | Medir CPU no PC com o synth ativo: 12 vozes, buffer 128 e 256, CPU do HISE + LatencyMon + HWiNFO64 por 10-15 min | Alta | Em andamento | 3 Desempenho | PR #52, #54 | Guia de síntese 15/12. Medido na nuvem em 15/12 (kv-bench, 48 kHz, blocos de 256, não é o i7-8550U): synth unison 4,8%; TUDO 17,1%; TUDO + vocoder + polifonia 16 20,8%; TUDO + todas as camadas 32,9% (acima da meta de 30%). A origem do número de 44% não foi achada. 21/12: agora há o build/Testar-KV.ps1, que mede no PC (e KV_NUCLEOS_FIXOS). 21/12 Testar-KV.ps1: 9 OK, 2 ATENÇÃO, 0 falhas; tocando média 2,0%, pior 18,3%, nenhum bloco acima de 100%. Falta LatencyMon/HWiNFO64 por 10-15 min. |
| 71 | Fase 3: matriz de CPU no PC (buffers 64-512, 44,1/48 kHz, 1-16 vozes, camadas, vocoder, troca de preset), 10-15 min cada | Alta | Em andamento | 3 Desempenho | PR #47, #52, #54 | Plano mestre 15/12. Registrar CPU, RAM, Windows, UR22/driver, temperatura e clock (HWiNFO64), LatencyMon. 21/12: usar o build/Testar-KV.ps1 e o build/Otimizar-Windows.ps1. 21/12 Testar-KV.ps1: TUDO + VOCODER na MÁXIMA, bloco 480 = 51,1%; TUDO + synth A-D na MÁXIMA, bloco 128 = 65,2% (era 52,8%; bloco 64 54,0 → 53,1%). Faltam 44,1/48 kHz, vozes e troca de preset. |
| 6 | Tocar o synth no teclado para confirmar que não está mudo | Alta | Testar no PC | 4 Motores de síntese | — | No teste automático dentro do HISE o synth ficou mudo; o motor sozinho toca. Pode ser só o jeito do teste. |
| 7 | Tocar as 4 camadas do synth (A, B, C, D) no teclado | Alta | Testar no PC | 4 Motores de síntese | — |  |
| 73 | Fase 4: revisar wavetable (mipmaps, troca de quadro), FM, PD, granular e aditivo, com ficha por algoritmo | Alta | Testar no PC | 4 Motores de síntese | PR #74, #79 · 0.22-0.26 | Plano mestre 15/12.  21/12: no main: WAVETABLE sem degrau no glide (0.22.0), FM 4 op por operador (0.23.0), PHASE DIST sem serrilhado (0.24.0), ENSEMBLE/DCO (0.25.0), ANALOG polyBLEP 4 pontos e ANTI-SERRILHADO do FM 4 op (0.26.0). Mudam o som: ouvir no PC. Granular e aditivo: aditivo com metade da CPU (PR #30). |
| 85 | Ouvir o FM 4 op por operador, PHASE DIST, ENSEMBLE, DCO e ANALOG novos (mudam o som) | Alta | Testar no PC | 4 Motores de síntese | PR #79 · 0.23-0.26 | 21/12: o ANALOG é o motor padrão; mudou um pouco o som de quem usa ele. |
| 10 | Ouvir o timbre de cada AMP (piano, synth, órgão) | Média | Testar no PC | 5 Filtros e efeitos | PR #8, #10 |  |
| 11 | Ouvir IR de gabinete e da caixa Leslie | Média | Testar no PC | 5 Filtros e efeitos | PR #8 | Não há IRs nas pastas C:\KV\IR (listas irs-*.txt vazias). Colocar IRs para testar os de arquivo. |
| 12 | Conferir estalo ao trocar AMP ou reverb com nota tocando | Média | Testar no PC | 5 Filtros e efeitos | PR #10 | O PR #10 fez a troca em rampa de 10+10 ms. |
| 9 | Carregar um piano principal no preset (hoje está vazio; o EP do bundle não soou) | Média | A fazer | 6 Instrumentos | — |  |
| 13 | Conferir se o arpejador está no tempo (LIVRE e 1/4 a 1/32) | Média | Testar no PC | 6 Instrumentos | PR #18 |  |
| 14 | Conferir o volume com tudo ligado (no teste o pico foi 2,4: deve distorcer) | Média | Testar no PC | 6 Instrumentos | — |  |
| 75 | Fase 6: validar piano, piano elétrico, órgão/Leslie e vocoder (consoantes, sibilância, plosivas) | Média | Testar no PC | 6 Instrumentos | — | Plano mestre 15/12. |
| 89 | Ouvir o ano / modelo dos Rhodes, Wurlitzer e Clavinet | Média | Testar no PC | 6 Instrumentos | PR #81 · 0.28.0 | 22/12. |
| 8 | Subir os faders do preset: SYN A (0,10) e ORG A (0,06); ligar ORG A | Média | A fazer | 7 Performance e integração | — | Por isso o programa parece mudo ao abrir. Não é defeito da DLL. |
| 15 | Ver o EDITAR do synth e do órgão no exe novo | Média | Testar no PC | 7 Performance e integração | PR #7, #14, #20 | Não deu para abrir pelo controle remoto no teste de 14/12. |
| 76 | Fase 7: polifonia e roubo de vozes (preferir livre, depois release; não cortar sustentadas; estatística) | Média | Testar no PC | 7 Performance e integração | PR #64 | Plano mestre 15/12. Hoje a voz roubada some em 3 ms (PR #10). 21/12: no main: solta a mais baixa primeiro, o baixo do acorde fica. Tocar acordes no PC. |
| 77 | Fase 7: testar MIDI (CC64, CC11, CC7, CC1, pitch bend, aftertouch, clock, program change) e notas presas | Média | Testar no PC | 7 Performance e integração | — | Plano mestre 15/12. |
| 84 | Ver a tela Boutique (7 abas, todos os motores) no exe novo | Média | Testar no PC | 7 Performance e integração | PR #79 · 0.27.0 | 21/12: o que o motor ainda não faz aparece em cinza 'EM DESENVOLVIMENTO'. |
| 90 | O X do exe não fecha o programa (hoje: fechar pelo Gerenciador de Tarefas) | Média | A fazer | 7 Performance e integração | — | 22/12: em aberto no README. |
| 93 | Ver no exe novo as telas da 0.29.0: textos, rodapé do EDITAR do synth e o canto de arrastar da BOUTIQUE | Média | Testar no PC | 7 Performance e integração | PR #87 · 0.29.0 | 22/12: precisa atualizar os scripts e exportar o exe (não precisa recompilar o nó). |
| 51 | Latência do arpejador e do LFO (guia 0.6.3): documentar e ouvir com buffer 128 | Baixa | Testar no PC | 3 Desempenho | — | Guia de síntese 15/12. Conferido no código: arpejador e LFO andam amostra a amostra dentro do motor. A única latência é a do buffer de áudio (a nota MIDI entra no começo do bloco). Não precisa de pré-disparo, a não ser que se perceba no palco. |
| 24 | Ouvir os filtros ZDF antes de trocar a escada atual | Baixa | Testar no PC | 4 Motores de síntese | — | ZDF soa diferente da escada (-13,5 dB). Não trocar sem ouvir. |
| 20 | Conferir com o Nord a direção e as oitavas do arpejo dos programas Stage 4 | Baixa | Testar no PC | 6 Instrumentos | 0.11.0 | Hoje ficam neutras (para cima, 1 oitava). Escala da afinação fina e da velocidade do arpejo é aproximada. |
| 16 | Conferir se ainda há nomes cortados no EDITAR (VALV/FITA/TRAFO, CENTRO/BORDA, FILTRO LEVE/ALTA, CORNETA/TAMBOR) | Baixa | Testar no PC | 7 Performance e integração | PR #13 | O PR #13 (knobs menores) deve ter resolvido; o teste de 15/12 foi antes dele chegar ao PC. |
| 87 | Testar no PC: marcas de alteração (*), mesmo som com qualquer bloco, ASIO ocupado | Baixa | Testar no PC | 7 Performance e integração | PR #49, #55, #62 | 21/12: 0.18.2, 0.18.4 e 0.19.0 já no main. |
| 57 | Modo BELL do Nord | Baixa | Testar no PC | 8 Recursos novos | — | Guia de síntese 15/12. Coberto pelo ADITIVO (sino) e pelo FM/FM-X. Ouvir se chega perto dos Bell do Nord. |
| 58 | Modo NOISE do Nord como forma própria (ruído com cor) | Baixa | Testar no PC | 8 Recursos novos | PR #69 · 0.20.0 | Guia de síntese 15/12. Já existe ruído no mixer (NoiseLevel, 0.9.0), mas não como forma do oscilador. 21/12: motor RUÍDO no synth (OscMode 19). WAVs em /mnt/project-files/modos-novos/. |
| 59 | Modo MISC do Nord (outras formas analógicas) | Baixa | Testar no PC | 8 Recursos novos | PR #71 | Guia de síntese 15/12. Refinamento: levantar quais formas do MISC faltam. 21/12: formas ESaw e ESquare no ANALOG. WAVs em /mnt/project-files/misc-formas/. |
| 61 | [P0] Síntese por formantes: modo FORMANT do oscilador (vogais A-E-I-O-U, F1-F3, largura, mistura, excitação) | Baixa | Testar no PC | 8 Recursos novos | PR #69 · 0.20.0 | Guia de síntese 15/12. Divergência: o vocoder já tem o modo VOGAIS com 3 formantes A-E-I-O-U (vocoder.rs): reaproveitar a tabela. Entra como OscMode 16, parâmetros no fim da tabela (params.json/engine.rs). KVParams.js e kv_engine.h são gerados pelo gen_hise.py, não editar à mão. Plano mestre: Fase 8, só depois de estabilizar o motor. 21/12: motor FORMANTES (OscMode 16). |
| 62 | [P0] Síntese por banco de filtros: modo FILTERBANK (8-16 ressonadores; METAL, GLASS, BELL, HARMONIC, RANDOM) | Baixa | Testar no PC | 8 Recursos novos | PR #69 · 0.20.0 | Guia de síntese 15/12. Reaproveitar o banco de bandas do vocoder e os ressonadores do FÍSICO (marimba, metal). Medir CPU com 12 vozes. Plano mestre: Fase 8, só depois de estabilizar o motor. 21/12: motor BANCO DE FILTROS (OscMode 17). |
| 63 | [P0] Osciladores acoplados: modo COUPLED (2-3 osciladores, razão, intensidade, forma) | Baixa | Testar no PC | 8 Recursos novos | PR #69 · 0.20.0 | Guia de síntese 15/12. Saída com tanh rápida do motor (fastmath) e 2x só no acoplamento. Limitar a intensidade para não quebrar o som. Plano mestre: Fase 8, só depois de estabilizar o motor. 21/12: motor ACOPLADOS (OscMode 18). |
| 64 | [P1] Ressíntese híbrida: análise offline + tocar 16 (ao vivo) ou 32 (estúdio) parciais | Baixa | Testar no PC | 8 Recursos novos | PR #72 · 0.21.0 | Guia de síntese 15/12. Divergência: o Loris é do HISE, mas o motor é Rust na DLL. A análise vira um script offline (como o cp_analise.py do CP-80) que grava um .bin. O ADITIVO já toca 32 parciais e pode ser a base. Plano mestre: Fase 8, só depois de estabilizar o motor. 21/12: motor RESSÍNTESE (OscMode 20) com parciais de gravações livres. WAVs em /mnt/project-files/ressintese/. |
| 65 | [P2] Modelagem de circuitos: falta só um pedal de drive (estilo Tube Screamer) na cadeia do synth | Baixa | Testar no PC | 8 Recursos novos | PR #70 | Guia de síntese 15/12. Divergência: boa parte já existe: AMP com pré 12AX7 e transistor e amplificadores (ampsim.rs), fita, transformador Neve, CALOR e drive. Fica como efeito, não como modo do oscilador. Sobreamostragem obrigatória (1ª linha do guia). 21/12: AMP PEDAL OD estilo Tube Screamer (4x + ADAA). |
| 82 | Fase 9: teste prolongado de várias horas, regressão completa e versão candidata | Baixa | A fazer | 9 Homologação | — | Plano mestre 15/12. |

## Esperando uma decisão sua (5)

| # | Tarefa | Prioridade | Status | Fase | PR / versão | Observações |
|---|---|---|---|---|---|---|
| 92 | Telas sem textos colados e BOUTIQUE que se ajusta ao tamanho da janela | Média | Aguardando você | 7 Performance e integração | PR #87 · 0.29.0 | 22/12: conferido no simulador em janela pequena, normal e larga. Falta juntar o PR. |
| 28 | Criar as tags vX.Y.Z das versões no GitHub | Baixa | Aguardando você | 0 Preparação | — | O Claude não tem permissão para criar tags; o commit de cada versão está no CHANGELOG. |
| 60 | Modo EXTERN (controlar teclado/módulo MIDI externo) | Baixa | Aguardando você | 8 Recursos novos | — | Guia de síntese 15/12. Não é síntese. Decidir se entra. |
| 66 | [P3] Síntese neural (DDSP): só pesquisa, 1 voz ou tabela offline | Baixa | Aguardando você | 8 Recursos novos | — | Guia de síntese 15/12. A pesquisa de 14/12 já concluiu: só caixa-cinza (curva aprendida vira tabela) ou captura NAM, nunca por voz. Por voz no i7-8550U é inviável (12-60% de um núcleo). |
| 67 | Síntese espectral | Baixa | Aguardando você | 8 Recursos novos | — | Guia de síntese 15/12. O guia lista na lacuna, mas não tem seção sobre ela. Definir o que se quer antes de começar. |

## No repositório (dá para fazer sem o PC) (3)

| # | Tarefa | Prioridade | Status | Fase | PR / versão | Observações |
|---|---|---|---|---|---|---|
| 91 | Ver por que o bloco 128 subiu de 52,8% para 65,2% no Testar-KV (TUDO + synth A-D na MÁXIMA) | Média | A fazer | 3 Desempenho | main 0.28.0 | 22/12: aviso ATENÇÃO do Testar-KV.ps1 de 21/12. Na mesma rodada o bloco 64 caiu de 54,0% para 53,1%: pode ser oscilação do PC. Repetir o teste e comparar com kv-bench por bloco (callgrind) entre 0.19 e 0.28. |
| 22 | Ler programas do Electro 6, Piano 4/5, Grand 2 e Wave 2 | Baixa | A fazer | 7 Performance e integração | — | Formato dos programas não decifrado; hoje só pelos pacotes (meta.xml). |
| 23 | Refinar o visual do EDITAR (seletores em visor preto em vez de knobs) | Baixa | A fazer | 7 Performance e integração | — | Esboço v2 aprovado com 'mais pra frente vamos refinar'. |
