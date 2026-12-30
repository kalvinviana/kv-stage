# Versões do KV Stage

Como numerar: o número do meio (0.**X**.0) sobe a cada conjunto de mudanças juntado no principal, e o último (0.X.**Y**) nas correções. A versão fica em `hise/project_info.xml` e em `tools/kv-nord/Cargo.toml`, sempre iguais (um teste confere). O commit de cada versão no principal está ao lado do número (as tags `vX.Y.Z` no GitHub ainda não foram criadas: a criação de tags não é permitida pelo acesso que o Claude tem ao repositório). A tela SETTINGS mostra a versão do programa e o build do motor (rodada do GitHub, commit e data).

## 0.65.1 (30/12/2026, PR #190): EDITAR certo para o piano de cauda e o de armário
- Achado no PC, ao conferir os bancos K: com o piano de cauda calculado, o EDITAR abria a página PIANO ELETRICO, com MARTELO, ROSNADO e CAPTADOR.
- **Página nova** para a cauda e o armário calculados, com o nome do piano no título: DUREZA, BATIDA, MICROFONE, cordas, TAMPO, TAMPA, idade, ruídos e tom. Os outros pianos abrem a mesma página de antes.
- **IR DO FALANTE:** com Pianet, cauda, armário, RMI, CP-30 e EP-30, trocar a pasta do IR no EDITAR dava erro no script. Esses pianos não tinham a lista de pastas deles.
- **Teste novo** em `testar-fabrica.js`: a página de cada um dos 13 pianos, os blocos sem cair por cima do AMP e as pastas de IR. A página nova também entra nos testes de telas, botões e sobreposição.
- Som, CPU, parâmetros e programas salvos não mudam.
- **No PC:** rodar o Atualizar-Tudo (tarefa 166).

## Sem versão nova (29/12/2026, PR #189): manutenção, décima rodada
- Rodada automática depois dos PRs #181, #183 e #186 a #188. Só documentos: som, CPU, parâmetros, telas e programas salvos não mudam.
- **CPU comparada com a 0.63.1:** 3,88 bilhões de instruções com o REALISMO desligado (igual) e 4,37 no Cheio (+0,2%).
- **Documentos em dia com a divisão do código:** `docs/realismo.md`, `docs/P0-sobreamostragem.md` e `docs/plano-mestre-status.md` apontam para os arquivos novos. `tools/programas/` entrou na tabela de pastas do README.
- **Commits** das versões 0.61.3 a 0.65.0 anotados aqui, e a aba PRs da planilha em dia. A nona rodada (PR #185, commit 30e8a95) só acrescentou a linha dela em `docs/manutencao.md`.

## 0.65.0 (29/12/2026, PR #188, commit 13b7a49): 200 programas de fábrica, com motores juntos e um banco por década
- Pedidos do Kalvin de 29/12: "criar presets de todos modulos", "faça junçoes dos motores" e "se inspire dos anos 80 ate 2026".
- **Bancos K1 a K20 na tela PROGRAM**, depois dos bancos da pasta NORD, com 10 programas cada. Juntos usam os 23 motores do synth e todos os pianos, órgãos, filtros e efeitos.
- **Junções:** nos bancos K15 a K20, quase todos os programas somam de 2 a 5 motores. São um banco para os anos 80, 90, 2000, 2010 e 2020 a 2026, e um só de junções.
- **Como abrem:** pela seta, pela lista, pela busca e pelos favoritos. A linha de baixo da tela diz o que ouvir ou mexer. Os bancos K não recebem gravação; o STORE copia o programa para A a H.
- **Volume igualado pela medida:** 193 dos 200 ficam entre -13,5 e -10,5 LUFS no pico de 400 ms. Lista, medidas e uso em `docs/programas-de-fabrica.md`.
- **Músicas de teste:** `tools/banda/decadas.py` toca uma música por década só com esses programas, com bateria gravada e batida de bateristas de verdade.
- **Teste novo** `testar-fabrica.js`: dados, módulos usados, cada programa abrindo igual depois de qualquer outro, STORE, LOAD, favoritos, lista e busca.
- Som dos motores, parâmetros e programas salvos não mudam. O motor não muda, então a CPU de quem não usa os bancos K é a mesma.
- **No PC:** rodar o Atualizar-Tudo, que copia o script novo e gera o `KVStage.exe` (tarefa 165). Ninguém ouviu os programas ainda.

## 0.64.1 (29/12/2026, PR #187, commit a297377): a lista do visor fecha quando uma janela abre
- Pedido do Kalvin de 29/12, com foto: a lista de pianos ficava aberta por cima do EDITAR do piano e cobria os efeitos.
- **Causa:** a lista fica na frente de tudo para cobrir os textos do visor, e nada a fechava quando outra janela abria.
- **Correção em todos os módulos:** a lista da tela principal, do piano, do synth e do órgão fecha ao abrir o EDITAR de qualquer módulo, o SETTINGS ou a BOUTIQUE. Também não volta quando a janela fecha.
- **Teste novo** em `testar-sobreposicao.js`: as 4 listas com cada uma das 8 janelas. Antes da correção, as 32 combinações falhavam.
- Som, CPU, parâmetros e programas salvos não mudam.
- **No PC:** rodar o Atualizar-Tudo (tarefa 164). A correção passou no simulador das telas; falta ver no `KVStage.exe`.

## Sem versão nova (29/12/2026, PR #186, commit bd7e5b0): a gravação livre do Vox não serve de referência
- Tarefa 162. O Kalvin liberou o download da gravação do Wikimedia Commons, que o site recusava para a nuvem. Antes de ajustar o motor, a gravação foi conferida.
- **Resultado:** as 15 notas medidas seguem o temperamento igual com erro de até 0,03 cent, e a fase delas não anda em 24 s. Um Vox Continental dos anos 60 tem 12 osciladores analógicos, que variam sozinhos bem mais que isso. O som parece vir de um instrumento digital, embora a página diga que é um Vox original.
- **O motor não muda:** copiar essa gravação seria copiar uma imitação. O Vox e o Farfisa continuam pela física do instrumento.
- **Hammond conferido do mesmo jeito:** nas gravações usadas no B3 (0.64.0) os harmônicos fogem do temperamento por alguns cents, cada um para um lado. Não há sinal de relógio digital.
- **Regra nova em `docs/realismo.md`:** conferir a afinação e a fase de uma gravação antes de usá-la.
- Só documentos: som, CPU, telas e programas salvos são os mesmos.

## Sem versão nova (29/12/2026, PR #183, commit 964bc18): código dividido em arquivos por assunto
- Pedido do Kalvin (29/12): "Revisar o código deixar estruturado organizado". Só muda o lugar do código: motor, som, CPU, parâmetros, telas e programas salvos são os da 0.64.0.
- **Motor:** os 7 maiores arquivos viraram um arquivo principal e uma pasta de partes. O `engine.rs` foi de 5456 linhas para 443, o `synth.rs` de 4317 para 1552 e o `nordlib.rs` de 2218 para 110.
- **Telas:** o `KVMotor.js` (7175 linhas) virou 10 arquivos e o `KVBoutique.js` (3762) virou 6, incluídos pelo `Interface.js` na mesma ordem. O maior tem 993 linhas.
- **Onde está cada parte:** mapa novo em `docs/arquitetura-audio.md`.
- **Conferido:** as mesmas linhas antes e depois, os 4178 cenários do `kv-golden` iguais bit a bit, e todas as telas e botões no simulador.
- **Testes:** a análise dos scripts e o simulador das telas leem a lista de arquivos do `Interface.js`. O `Testar-KV.ps1` compara o `KVStage.exe` com o script mais novo da pasta, e não só com o `KVMotor.js`.
- **No PC:** rodar o Atualizar-Tudo, que copia os scripts novos e gera o `KVStage.exe`. O HISE de verdade ainda não leu os arquivos divididos: só o PC confere isso.

## 0.64.0 (29/12/2026, PR #181, commit 9679bbb): Clavinet e órgão B3 comparados com gravações reais
- Tarefa 116, pedido do Kalvin de 29/12. Os dois motores tinham sido feitos pela física, sem gravação livre para comparar. Só valem as mudanças com o REALISMO ligado: com ele desligado, o som é o de antes, bit a bit.
- **O som muda** no Clavinet e no B3 com o REALISMO ligado (o programa já abre no Cheio).
- **Clavinet,** contra um Hohner D6 gravado (73 teclas): a posição dos captadores, a duração de cada harmônico, a pancada e o volume por tecla seguem a gravação. A diferença média de timbre caiu de 12,3 para 6,0 dB. A nota aguda dura uns 2 s em vez de 1 s (a gravação, 3 s).
- **B3,** contra 13 notas de órgãos Hammond gravados: o clique da tecla dura uns 12 ms em vez de 4 e é mais macio, as rodas graves da mesma nota vazam a uns -35 dB, cada roda balança um pouco a cada volta do eixo e o 2º harmônico das rodas agudas segue o medido.
- **Limites da medida:** a gravação do Clavinet tem uma força só, então a mudança de timbre com a força não foi conferida. As do órgão são de um Hammond sem modelo informado e de um M100, não de um B3 confirmado, e foram medidas nas prévias em mp3.
- **Vox e Farfisa não mudam:** a única gravação livre do Vox que achei não pôde ser baixada, e do Farfisa não achei nenhuma (tarefa 162).
- **CPU:** 0,3% a mais com o REALISMO desligado e 0,4% no Cheio, no cenário mais pesado.
- **Ferramentas:** `kv-notas` grava notas secas do Clavinet e dos órgãos; `motor_x_gravacao.py` compara o Clavinet com a gravação. As fontes estão em `docs/creditos.md`.
- **No PC:** só o motor (`kv_nord.dll`); nenhum parâmetro novo. Falta o Kalvin ouvir.

## 0.63.1 (29/12/2026, PR #184, commit c44baca): programas do Wave 2 lidos certo
- Conferido no PC do Kalvin em 29/12, com os 6 pacotes da pasta NORD que não são de Stage (108 programas). **Electro 6, Piano 4, Piano 5 e Grand 2:** os 83 programas foram lidos, e os 256 timbres são os da lista de cada pacote.
- **Wave 2:** nenhum dos 25 programas era lido. Os arquivos são de um sistema mais antigo do teclado, com blocos mais curtos. Agora o KV lê as duas divisões.
- **Slots ligados do Wave 2:** a lista de slots era lida com um número a menos, e o programa abriria com os slots errados. Valia também para os arquivos do sistema novo, na 0.63.0.
- **Efeitos do Piano 5:** a divisão entre piano e synth, que era provável, bate com os programas em que só uma das seções está ligada.
- Som dos motores, parâmetros e telas não mudam.
- **No PC:** atualizar e usar IMPORTAR TUDO para reler a pasta NORD (tarefa 22). Falta ouvir.

## 0.63.0 (29/12/2026, PR #177, commit 77350e1): programas do Electro 6, Piano 4/5, Grand 2 e Wave 2
- Pedido do Kalvin (29/12), tarefa 22, correção 6.13 da auditoria. Antes, desses teclados o KV só sabia quais timbres o pacote trazia (`meta.xml`), e o resto ficava neutro.
- **Agora o KV lê o programa por dentro** (`src/nordoutros.rs`): seções e camadas ligadas, piano e amostra de cada camada, volumes, oitava, ataque, queda, unison, efeitos, órgão do Electro 6 (modelo, drawbars, percussão, vibrato, Leslie) e osciladores, filtro, envelopes, LFO, arpejo e MORPH do Wave 2.
- **Synth de amostras:** nesses teclados a oitava, o ataque, a queda e o filtro do programa passam a valer também na amostra.
- **Pacotes do Wave 2** (`.nw2pbundle`) e backups `.np4b`, `.np5b`, `.ng2b` e `.nw2b` entram na leitura.
- **Timbre que falta na pasta:** aparece com o nome dele, quando o pacote diz qual é.
- **Também nos Stage 3 e 4:** o programa que não traz a oitava do piano ou do órgão volta para 0, em vez de ficar com a do programa anterior.
- **Conferido:** o número dos pianos em programas de verdade do Piano 4, do Piano 5 e do Grand 2 bate com nomes de pianos da pasta. **Ainda não:** Electro 6, Wave 2, as amostras e o som de todos eles (tarefa 22). O que é provável ou não é lido está em `docs/format/outros-nord.md`.
- Som dos motores, parâmetros e telas não mudam.
- **No PC:** atualizar e usar IMPORTAR TUDO para reler a pasta NORD. O `kv-nord-info` num pacote mostra quantos timbres batem com a lista dele.

## 0.62.0 (29/12/2026, PR #178, commit 1d696c0): EDITAR com seletores em visor preto
- Esboço aprovado pelo Kalvin em 29/12 (tarefa 23, correção 6.11 da auditoria). O motor, o som, os parâmetros e os programas salvos não mudam.
- **Escolhas em visor preto:** ano e modelo, tipo de calor, forma, destino, motor, filtro e o TIPO do pré, do amplificador e do microfone deixam de ser knobs. As pontas < > trocam, e o meio abre a lista por cima da página.
- **Liga e desliga em visor com luz verde:** FITA, TRAFO, MONO, vocoder, envelope próprio do filtro, HOLD e o LIGADO do AMP, com um clique (antes era preciso arrastar o knob).
- **Valor embaixo de cada knob** em todas as páginas (só a do synth tinha), com a unidade certa (%, dB, Hz, ms), e knobs maiores onde cabe.
- **MUTE do Clavinet:** régua desenhada, no lugar do deslizador padrão do HISE.
- **Knobs no ponto certo:** depois de abrir a página do synth, alguns knobs das outras páginas ficavam com a agulha fora do lugar.
- **Testes:** o `testar-botoes.js` clica nas pontas, na lista e no liga/desliga de cada visor. As 10 páginas também foram abertas no KVStage de verdade, na versão para Linux, sem erro de script.
- **No PC:** exportar o `.exe` (o Atualizar-Tudo faz isso) e olhar as páginas do EDITAR.

## 0.61.5 (29/12/2026, PR #182, commit 6f6eb29): trocar a cauda pelo armário depois do silêncio
- Defeito antigo, achado em 29/12 na medida do Clavinet e do B3: com o SOUNDBOARD ligado, tocar o piano calculado CAUDA, ficar uns segundos em silêncio, trocar para o ARMARIO e tocar fazia o motor falhar. A proteção segurava o programa aberto, mas cortava o som.
- **Causa:** o tampo do armário usa uma memória mais curta que o da cauda, e a posição de leitura não voltava ao começo na troca. Agora volta sempre.
- Teste automático novo, que falhava antes. O som, a CPU, os parâmetros, as telas e os programas salvos não mudam.
- **No PC:** atualizar o motor (sem parâmetro novo).

## 0.61.4 (29/12/2026, PR #176, commit 11ddbb8): revisão do código do motor
- Pedido do Kalvin (29/12): "Revisar o código deixar estruturado organizado". Esta parte corrige os defeitos achados na leitura do motor; a divisão dos arquivos grandes vem em outro PR, sem mudar nada do som.
- **PANIC com o pedal no fundo:** os 12 pianos calculados continuavam soando até acabar sozinhos. Agora o PANIC (também o que chega do teclado, CC 120 e 123) levanta o pedal de sustain e o sostenuto antes de soltar as notas. O pedal volta a valer quando for pisado de novo.
- **KB HOLD do arpejo:** repetir uma nota com o pedal no fundo deixava o synth contando uma tecla a mais, e daí em diante um acorde novo se somava ao antigo em vez de trocar. Agora cada tecla conta uma vez só.
- **Achados lendo, sem ter acontecido em teste:** um piano grande podia ser apagado da memória na hora do áudio, com a fila cheia; as gravações dos pianos elétricos não eram cortadas depois de um erro do motor; e um erro ao ler um `.syx` agora vai para o diário, como nos outros pedidos.
- **Limpeza:** uma função repetida no órgão, uma conta que não fazia nada no FM e comentários que estavam em cima da função errada.
- **O som muda** só no PANIC: dos 4176 cenários do `kv-golden`, 4174 saem iguais bit a bit e mudam os 2 que mandam CC 120 e CC 123 com o pedal pisado. A CPU, os parâmetros, as telas e os programas salvos não mudam.
- **No PC:** atualizar o motor (sem parâmetro novo). Tocar um piano calculado com o pedal pisado e apertar PANIC: tem de calar na hora.

## 0.61.3 (29/12/2026, PR #179, commit 8950c4c): órgão com o mesmo volume nas camadas A e B juntas
- Tarefa 123, achada em 22/12 pelo `kv-golden sujeira`; pedido do Kalvin de 29/12.
- **O que acontecia:** com as duas camadas do órgão na mesma nota, o volume mudava de uma nota para a outra, até 6,5 dB, conforme a hora em que a segunda camada foi ligada. As rodas dela ficavam paradas enquanto estava desligada e entravam em outra fase: em umas notas as camadas somavam, em outras se cancelavam.
- **Agora:** a camada que entra pega a fase da que já toca, como num órgão de verdade, em que as rodas são as mesmas. Vale para o B3 (rodas), para o Vox, o Farfisa e os tubos (divisores), e também para o vibrato/chorus e o giro da Leslie. Vale nos dois sentidos (a B entrando na A ou a A na B) e quando o modelo muda.
- **Medido:** as duas camadas juntas variam no máximo 0,6 dB a mais que um órgão sozinho, que já mexe um pouco por causa do vento, dos contatos e da Leslie (de 0,2 a 1,5 dB).
- **O som muda** quando a segunda camada é ligada com o órgão já em uso: as duas somam sempre, então ficam em média uns 2 dB mais fortes que antes (medido no B3). Abrindo o programa com as duas ligadas num motor novo, o som é o de antes: os 4176 cenários do `kv-golden` saem iguais bit a bit.
- **O que não muda:** o B3 numa camada e o Vox, o Farfisa ou os tubos na outra continuam dois instrumentos, com afinações um pouco diferentes, e batem devagar entre si.
- **Testes:** um que liga a segunda camada em horas diferentes e compara o volume; dois cenários novos no `kv-golden`; o `sujeira` volta a conferir o som do órgão com as duas camadas.
- **No PC:** só o motor (`kv_nord.dll`); nenhum parâmetro novo.

## 0.61.2 (29/12/2026, PR #180, commit 3a5fa50): VETOR, PPG e WAVETABLE mais leves
- Tarefa 125, pedida na manutenção de 22/12: o VETOR e o PPG eram os motores que mais pesavam com o REALISMO ligado.
- **O som é igual, bit a bit:** as 4176 assinaturas do `kv-golden hashes` são as da 0.61.1, e os 4608 casos do `kv-golden simd` saem iguais com 1, 4 e 8 notas por vez.
- **Causa:** não era espera pela memória, como se pensava. A leitura das tabelas estava num trecho que o compilador deixava fora da rotina AVX2 na dll comum, e cada conta virava uma chamada de função. Com o REALISMO, cada nota lê as tabelas 3 vezes.
- **CPU na nuvem, 12 notas, REALISMO no Cheio, dll comum:** VETOR de 7,98% para 3,51% de um núcleo, PPG de 6,86% para 3,12% e WAVETABLE de 6,76% para 2,94%.
- **Na dll AVX2, que é a do PC do Kalvin,** esse trecho já saía certo: o ganho é só do VETOR, de 5,10% para 3,41% (agora lê os dois pontos vizinhos de cada tabela de uma vez). PPG e WAVETABLE ficam como estavam (diferença de até 0,1 ponto).
- **Teste novo no GitHub:** `tools/qa/simd-inteiro.sh` acusa em todo PR se alguma conta voltar a sair da rotina AVX2.
- **No PC:** atualizar o motor quando quiser; nada para ouvir, nenhum parâmetro novo.

## Sem versão nova (28/12/2026, PR #175, commit 18cd00d): a atualização do PC parava ao gerar o KVStage.exe
- Achado no PC do Kalvin em 28/12, às 22:05: o Atualizar-Tudo parou em "o HISE nao preparou o codigo". O HISE recusava o `KVMotor.js`, na parte do EDITAR que importa um som `.syx` do synth, porque uma variável estava declarada de um jeito que ele só aceita em outro tipo de função.
- O erro estava no principal desde a 0.43.0 (25/12). Nenhuma atualização feita depois dela conseguia gerar o `KVStage.exe`.
- **`hise-check`:** passa a acusar esse caso em todo PR.
- O motor, o som, os parâmetros e as telas não mudam (0.61.1).
- **No PC:** rodar o Atualizar-Tudo de novo (tarefa 159, correção 6.40 da auditoria).

## Sem versão nova (28/12/2026, PR #174, commit f4a2cf5): manutenção, oitava rodada
- Rodada automática depois de 6 PRs juntados (#166, #167, #169, #171, #172 e #173). O som, os parâmetros e as telas não mudam.
- **CPU:** o cenário mais pesado gasta 0,1% mais instruções que na 0.58.0, com o REALISMO desligado e no Cheio (o limite é 3%).
- **Motores novos nas fichas:** o VCO SUB e o VPM entraram na ficha de CPU (também com o REALISMO) e na tabela de `docs/algoritmos.md`, e a parte B do `kv-aliasing` passa a medir o VPM.
- **Serrilhado medido de novo em todos os motores:** o ANALOG, o DCO e o ENSEMBLE estão melhores que na tabela antiga (na nota 93: ANALOG de -28 para -37 dB, DCO de -52 para -64, ENSEMBLE de -49 para -80).
- **Documentos:** o que o SIMD calcula uma nota de cada vez (VCO SUB, VPM e o LFO disparando o envelope) e o REALISMO em 21 motores.
- **No PC:** nada a fazer. O GitHub gera o motor de novo por causa da ferramenta e de dois comentários no código; o som é o mesmo da 0.61.1.

## Sem versão nova (28/12/2026, PR #173, commit 45d61af): curva de força do teclado conferida
- Nada do programa muda: motor, som, parâmetros e telas são os da 0.61.1.
- **Feito, informado pelo Kalvin em 28/12 ("Aqui deu certinho"):** a curva de força do teclado em SETTINGS > SEU TECLADO (tarefa 143, correção 6.37 da auditoria, 0.39.0). Ele não disse se ficou com a curva do PX-330 ou com o Padrao.
- **README, planilha e relatório:** o item saiu da lista do que falta conferir; PR #172 como juntado.
- **No PC:** nada a fazer.

## Sem versão nova (28/12/2026, PR #171, commit 5a94a3a): documentos e planilha no estado atual (0.61.0)
- Pedido do Kalvin (28/12): "Tem que atualizar o estão atual do git". Nada do programa muda: motor, som, parâmetros e telas são os da 0.61.0.
- **Feito, informado pelo Kalvin em 28/12:** trocar de programa e de timbre (tarefa 135), telas depois da revisão (139), PROGRAM 1 e tela principal (140), nada do STAGE por cima das janelas (144) e a música longa com o limite de 2,4 GHz (142). Na auditoria, as correções 6.30, 6.33, 6.34, 6.35 e 6.38.
- **README:** esses itens saíram da lista do que falta conferir, junto com dois que já estavam conferidos no PC desde 23/12. Entraram na lista os sons novos da 0.40.0 à 0.61.0 que ainda falta ouvir.
- **Planilha:** PRs #166, #167, #169 e #170 como juntados.
- **Documentos:** 23 motores no `docs/simd-vozes.md` e no `docs/threads-e-alocacoes.md`, e os números de hoje no `docs/plano-mestre-status.md`.
- **No PC:** nada a fazer.

## 0.61.1 (28/12/2026, PR #172, commit a979242): revisão de todos os motores (CP-70/80, FÍSICO e ACOPLADOS)
- Pedido do Kalvin (28/12): "Revisa os motores todos eles" e "Chegar mais fiel possível". Os 41 motores (pianos, órgãos e synth) passaram pelo `kv-golden ensaio`: força, teclas, afinação, soltura, pedais e nota repetida. Os de synth, nas 5 formas de onda cada um.
- **CP-70 e CP-80:** as quatro forças gravadas tinham volumes diferentes e a troca de uma para a outra dava um degrau (no Dó 6, 9 a 10 dB entre as forças 40 e 48). Agora cada gravação entra no volume da tecla e o volume sobe contínuo com a força. O timbre de cada força continua o gravado.
- **FÍSICO, FLAUTA:** toca a nota também com o REALISMO desligado (antes oscilava perto de 24 kHz) e com pouca força (antes o sopro fraco quase não soava).
- **FÍSICO, METAL:** afinado; do Lá 3 para cima ficava fora do tom, até mais de um semitom no agudo. Ainda sobe ou desce até uns 45 cents na última oitava, com muita força.
- **FÍSICO, corda dedilhada:** a mesma tecla saía até 7 dB mais alta ou mais baixa de uma batida para a outra; agora varia no máximo 3 dB. O ruído do dedilhado continua diferente a cada nota.
- **ACOPLADOS:** com razões iguais, uma nota ou outra saía 14 dB mais baixa, porque os osciladores nasciam se cancelando. Agora varia menos de 2 dB.
- **O que é do instrumento e ficou como estava** (em `docs/limites-conhecidos.md`): o volume que respira no ENSEMBLE, no VETOR em movimento e no GRANULAR, e as vogais do FORMANTES no agudo.
- **O som muda** nos sons com CP-70, CP-80, FÍSICO (corda dedilhada, FLAUTA e METAL) e ACOPLADOS: 187 dos 4176 cenários do `kv-golden`, todos desses motores. Os outros 3989 saem iguais bit a bit. Medido na nuvem; falta ouvir no PC.
- **Testes:** um para cada correção; o `kv-golden ensaio motores` ganhou o VCO SUB e o VPM.
- **No PC:** só o motor (`kv_nord.dll`); nenhum parâmetro novo.

## 0.61.0 (28/12/2026, PR #166, commit 613dc78): FM-X como o da Yamaha MONTAGE M, com formas espectrais e 88 algoritmos
- Pedido do Kalvin (25/12): "MOTORES DA YAMAHA MONTAGE X". A Yamaha não tem um "Montage X"; o mais novo é a MONTAGE M, com três motores: AWM2 (amostras), FM-X (8 operadores) e AN-X (analógico virtual). Esta é a primeira parte: o que faltava no FM-X. Só a técnica: nenhuma amostra, timbre, lista ou desenho da Yamaha.
- **FORMA ESPECTRAL (BOUTIQUE > SYNTH · SOM, motor FM-X 8 OP):** cada operador pode trocar o seno por ALL 1 ou ALL 2 (todos os harmônicos), ODD 1 ou ODD 2 (só os ímpares), RES 1 ou RES 2 (um pico de harmônicos, como uma ressonância). SKIRT (0 a 7) abre os harmônicos; RESSONANCIA leva o pico das formas RES para o agudo; OPERADORES escolhe se a forma vale em todos, só nos moduladores ou só nas portadoras. As ondas são calculadas pelo KV, sem serrilhado no agudo. Uma por camada (A a D). DA VOZ, o padrão, é o som de antes.
- **88 algoritmos:** os 32 do DX7, os 8 do KV e 48 novos desenhados aqui (pilhas com portadoras soltas, duas e três pilhas, vários moduladores numa portadora, um modulador em várias, diamantes e quase aditivo). É a mesma quantidade da MONTAGE M, sem copiar a lista da Yamaha.
- **EDITAR > FM-X:** o ALGORITMO mostra DA VOZ no 0 e o número certo nos outros (antes mostrava um a mais).
- **Som:** os 3964 sons antigos iguais bit a bit, os dos Moogs e os das correções da 0.58.0 também; 101 cenários novos no kv-golden (os 48 algoritmos, cada forma em cada grupo de operadores, SKIRT, RESSONANCIA, algoritmos com forma, camadas B, C e D, e trocas com o som tocando). As vozes juntas (SIMD) dão o mesmo som de uma por vez, bit a bit.
- **No PC:** precisa recompilar o nó (16 parâmetros novos, 1771 no total, com a tabela congelada `compat/tabela-0.61.0.txt`, e a faixa do ALGORITMO cresceu de 40 para 88) e exportar o `.exe`. O comando único faz tudo.

## 0.60.0 (28/12/2026, PR #167, commit 220ec16): motor VPM no synth, no estilo do MOD-7 do Korg Kronos
- Pedido do Kalvin (25/12): "MOTORES DE SYNTH KORG KRONOS 3". Primeira das seis partes que faltavam (comparação na página da Korg): o jeito de fazer som do MOD-7.
- **Motor novo, o 23º (MOTOR = VPM):** fase variável com modelador de onda, como no MOD-7 (e no Prophecy e no Z1). Um modulador mexe na fase da onda principal, e o resultado passa por um modelador.
  - **FORMA** escolhe o modelador: SENO, CHEBY (harmônicos somados), DOBRA (a onda dobra quando passa do teto), CORTE (satura) e ANEL (multiplica pelo modulador).
  - **TABELA** escolhe a razão do modulador (x1, x2, x3, x0.5, x4, x1.5, x3.5 e x7) e a onda dele (seno, triângulo, serra e quadrada): 32 combinações, com o nome na tela (ex.: "Dobra x2 TRI").
  - **OSC CTRL** = quanto o modulador mexe e quanto o modelador força; o ENVELOPE do OSC CTRL abre os dois juntos.
  - Vale nas 4 camadas (SYN A a D), no EDITAR e na BOUTIQUE. Com a SOBREAMOSTRAGEM ligada, roda a 2x na ECONÔMICA e a 4x na MÁXIMA, como o FM 2 OP.
- **Sons novos (grupo Korg):** VPM Bell, VPM Fold Bass e VPM Ring Lead.
- **O que ele não é:** o MOD-7 inteiro. Não tem os 6 operadores, a matriz de conexões, os envelopes por operador nem as amostras como modulador. Nada foi copiado da Korg (amostras, timbres ou desenhos): só a técnica.
- **Medidas:** uns 0,37% de um núcleo por nota (na escala de `docs/motores.md`); volume parecido com o ANALOG e o FM 2 OP (`docs/volume-motores.md`); serrilhado na nota aguda na ECONÔMICA entre -48 e -56 dB do sinal.
- **Testes:** 56 cenários novos no `kv-golden` (cada modelador, razão e onda do modulador, envelope, agudo nos 3 modos da SOBREAMOSTRAGEM, camada B, glide, vibrato, trocas de motor com notas soando e os 3 sons novos); uma música do VPM no `kv-demos`; as histórias sorteadas do `kv-golden trocas` passam a usar o VPM.
- **Achado de antes:** com os cenários novos, o `kv-golden sujeira` passou a conferir o cenário do modo DUO com outra história e achou que, com uma tecla só, os dois osciladores tocam a mesma nota e somam ou se cancelam conforme a fase que o ANALOG sorteia. Isso já acontecia antes (o principal dá o mesmo resultado com a mesma história) e é como num synth de verdade; corrigir mudaria o som do DUO, e o `sujeira` já não compara o som desses casos desde a 0.59.0.
- **Ordem no motor:** o VPM é o motor 22, depois do VCO SUB (21), que entrou antes.
- **Som:** os 3964 sons antigos iguais bit a bit (com os pianos eletrônicos da 0.55.0, os sons dos .syx da 0.56.0, os efeitos da 0.56.1, os Moogs da 0.57.0 e as correções da 0.58.0); `blocos`, `simd`, `trocas`, `sujeira` e `verificar` passam.
- **No PC:** precisa recompilar o nó (a lista do MOTOR cresceu) e exportar o `.exe`. O comando único faz os dois.

## 0.59.0 (28/12/2026, PR #169, commit dc95561): instrumento SH-101 no synth (motor VCO SUB)
- Pedido do Kalvin (25/12): "Fazer os modelos no KV", os modelos da Roland FANTOM EX que o KV ainda não tinha, uma PR por modelo. Este é o primeiro, o SH-101. Feito do jeito que o SH-101 gera o som; nenhuma amostra, som de fábrica ou desenho da Roland.
- **Motor novo VCO SUB** (motor 21 do synth): um oscilador com serra e pulso na mesma fase, cada um com o seu volume, e o sub tirado do mesmo oscilador, como no SH-101. A FORMA escolhe o sub: 1 oitava abaixo, 2 oitavas, 2 oitavas em pulso estreito, ou dois juntos. OSC CTRL é a largura do pulso (de 50% a 5%), e o envelope e o LFO mexem nela (o PWM do original).
- **LFO dispara o envelope** (`EnvLfoTrigOn`, o LFO TRIG do SH-101): com a tecla segurada, o envelope começa de novo a cada volta do LFO. Vale em qualquer motor, e fica desligado nos sons que já existiam.
- **Instrumento SH-101** na página do synth, com os blocos VCO, SOURCE MIXER, filtro IR3109 (o FILTRO 6, que já existia), ENV, MODULATOR, PORTAMENTO e ARPEGGIO. Na BOUTIQUE, com o motor VCO SUB, o bloco VCO SUB (SH-101) mostra SERRA, PULSO, SUB OSC, RUIDO, ENV NO PULSO e LFO DISPARA ENV.
- **4 sons de fábrica:** 101 Sub Bass, 101 Saw Lead (com portamento), 101 PWM Sweep (o LFO na largura do pulso) e 101 LFO Gate (o LFO disparando o envelope).
- **Parâmetros novos** no fim da tabela (1755): `VcoSawLevel`, `VcoPulseLevel` e `EnvLfoTrigOn`, nas 4 camadas. A faixa do OSC MODE foi de 0-20 para 0-21, com a tabela congelada `compat/tabela-0.59.0.txt`.
- **Volume e CPU:** acorde a -14,0 LUFS (ANALOG -12,1, DCO -11,4). Cada nota gasta 0,083% de um núcleo na nuvem (DCO 0,047%, ANALOG 0,043% na mesma rodada, os dois já com as vozes juntas). O VCO SUB toca uma voz de cada vez. Serrilha como o DCO (-37 dB na nota 93 sem SOBREAMOSTRAGEM) e roda a 2x na ECONÔMICA e a 4x na MÁXIMA.
- **Sons antigos:** iguais bit a bit. As 3964 assinaturas do `kv-golden` do main com a 0.58.0 (ea69b43) são as mesmas.
- **Testes novos no `kv-golden`:** 47 cenários (55 assinaturas): cada modo do sub com a serra, o pulso e o sub em volumes diferentes, a largura do pulso no mínimo e no máximo (à mão, pelo envelope e pelo LFO), as notas agudas nos 3 modos da SOBREAMOSTRAGEM, o REALISMO, as camadas B, C e D, portamento, vibrato, o LFO disparando o envelope (também no ANALOG e no FM 2 op), os 4 sons de fábrica e as trocas de motor, forma, volumes e LFO TRIG com notas soando. 0 alertas no `verificar`, mesmo som no SIMD e com qualquer tamanho de bloco.
- **Testes novos do motor:** o sub divide o oscilador certo em cada modo; o `sem_alocacao` e o `pilha` com os 22 motores; a SOBREAMOSTRAGEM do VCO SUB fica afinada e sem estouro. `tools/qa/testar-sons-synth.js` confere os 4 sons e o LFO TRIG desligando ao trocar de instrumento. `kv-demos` tem a música 34 (electro anos 80) e o `kv-aliasing` e o `kv-bench` medem o motor novo.
- **Testes sorteados mais firmes (nenhum som muda):** o `kv-golden sujeira` (um programa aberto depois de outro) não confere mais o som dos cenários com duas ou mais camadas do synth ligadas, com o DUO ou com a camada B do órgão: nesses, a fase entre as camadas ou entre os dois osciladores é livre, como num sintetizador de verdade, e muda depois de outro programa. Neles continua conferindo se cada parâmetro volta ao valor do programa e se tudo cala depois de soltar as teclas. Com a 0.58.0, o `syn_poly2_camadas` caía nisso. As histórias sorteadas do `trocas` e da `sujeira` deixam de mexer nos IRs, que abrem o arquivo em outra linha de execução (a mesma história dava dois sons). Passam 1000 cenários na `sujeira` e 200 histórias no `trocas`.
- **Desfeito:** o commit "Fix synth state leaking after all notes stop" (f8b3ab7, feito no ramo pelo Copilot) zerava o sorteio, o LFO e o roubo de vozes do synth a cada vez que a última tecla era solta. Mudava 138 sons antigos (o LFO recomeçava ao soltar as teclas) e quebrava 2 testes do motor. O que ele queria consertar era o teste da sujeira, consertado acima sem mudar som.
- **No PC:** precisa recompilar o nó (parâmetros novos) e exportar o `.exe` (telas). O comando único faz tudo.

## Sem versão nova (28/12/2026, PR #170, commit 160c337): manutenção, sétima rodada
- Rodada automática depois de 21 PRs juntados (#146 a #165 e #168). O motor, o som, os parâmetros e as telas não mudam.
- **CPU:** o cenário mais pesado gasta 0,8% mais instruções que na 0.39.0, com o REALISMO desligado e no Cheio (o limite é 3%).
- **PC:** o `Organizar-PC.ps1` não move mais as cópias `C:\KV\backup\antes-*`. Elas são feitas antes de uma troca, e o atalho que desfaz a troca lê dali. Conferido numa pasta de teste: simular, mover e desfazer.
- **Documentos:** a aba PRs da planilha lista até o PR #169; o README diz 1743 parâmetros (dizia 1435); a ficha de CPU ganhou os pianos calculados novos; POLIFONIA nas quatro camadas, núcleos extras e tabelas congeladas descritos como estão no código.
- **No PC:** nada a fazer agora. O script novo chega com o comando único de sempre.

## 0.58.0 (25/12/2026, PR #165, commit ea69b43): correções que mudam o som
- Pedido do Kalvin (25/12): "faça revisao de codigo e falhas no programa inteiro" e, sobre esta parte, "Faz as seis também". É a última parte da revisão: as correções que mudam um pouco o som.
- **Amostras com o loop até o fim:** no piano de amostras, uma nota cujo loop vai até o último quadro da amostra (todas as amostras Nord e muitos SFZ) parava quando chegava no fim. Agora continua dando a volta no loop, sem degrau.
- **loop_end do SFZ:** o número do loop_end passa a contar o último quadro do loop, como no SFZ e no WAV. SF2 e Decent Sampler continuam iguais; um loop_end escrito como o tamanho da amostra vai até o fim.
- **POLIFONIA nas camadas B a D:** o botão só valia na camada A; as outras ficavam sempre em 12 vozes. Agora vale em todas.
- **Desligar a camada A:** soltava as notas da seção inteira, e as camadas B a D paravam junto. Agora só a camada A para.
- **MIDI por seção:** um note-off que chegava por outro canal soltava a mesma tecla segura em outro teclado. Agora só o canal que tocou solta.
- **CC 120 e CC 123 (ALL SOUND OFF e ALL NOTES OFF):** deixavam soando o piano B, as camadas do synth presas pelo pedal ou KB HOLD e o órgão B. Agora param tudo, como o pânico.
- **Passa-altas do FM:** a ressonância era mais fraca que a do mesmo filtro nas vozes; agora é a mesma.
- **Elétricos no agudo:** as ressonâncias acima de 45% da taxa tocavam um apito fixo em vez de ficarem mudas. Agora ficam mudas.
- **Transformador e fita:** com um sinal muito forte o transformador podia estourar; agora o núcleo satura. A fita, acima de um ponto, ficava mais fraca quanto mais forte o sinal; agora para no máximo.
- **O som muda** só nestes casos: das 3949 assinaturas antigas do `kv-golden`, 40 mudaram e 3909 continuam iguais bit a bit. Mudaram: fita e cadeia do master (`cob_fita`, `fx_limites`, `master_chain` e variações), agudos dos elétricos modelos 1 a 3 (`pno_m1/m2/m3_extremos` e variações) `cob_tol_camada_b` e `cob_moog_camada_b` (a camada B agora usa as 16 vozes da POLIFONIA).
- **Testes novos:** 15 cenários no `kv-golden` (loop até o fim, POLIFONIA nas camadas, camada A desligada no piano, synth e órgão, CC 120 e 123, canais MIDI, passa-altas do FM), 2 testes novos do motor e 1 ampliado. A pasta do banco de teste mudou de nome (`kv-golden-banco-1b`), para um kv-golden de outra versão rodando ao mesmo tempo não trocar o banco. Passam em `blocos`, `simd`, `trocas` e `sujeira`.
- **No PC:** o comando único atualiza o motor. As telas e os parâmetros não mudam.

## 0.57.0 (25/12/2026, PR #168, commit 3229a0d): fidelidade dos Moogs (3º oscilador, escada de 24/18/12/6 dB e OVERLOAD)
- Pedido do Kalvin (25/12): "ver se tem a parte tecnica desses synth dos motores e suas caracteristicas deles e colocar tambem, refianmento e fidelidade deles com sons caracteriscos". Terceira das três PRs dos Moogs (as outras foram a 0.42.0 e a 0.56.0).
- **3º oscilador** (Minimoog, Voyager, Memorymoog): nível, forma (SERRA, PULSO, TRI, SENO), afinação em semitons e fino em cents. Só no motor ANALOG, sempre na nota tocada e no centro.
- **Inclinação da escada** (Voyager, Sub 37, Moog One): 24 dB (como antes), 18, 12 ou 6 dB. Com menos, passa mais agudo, e a ressonância fica mais mansa, como no circuito.
- **OVERLOAD** (Minimoog): a saída do filtro volta na entrada e satura, como o cabo do fone ligado na entrada externa. Engrossa o grave e deixa a ressonância mais suja. O MULTIDRIVE do Sub 37 é o DRIVE que já existia.
- **Na tela:** em EDITAR > SYNTH, o MINIMOOG ganhou o bloco OSC 3 / OVERLOAD, o VOYAGER e o MEMORYMOOG o OSC 3, e o SUB 37 o FILTER SLOPE / MULTIDRIVE (os outros instrumentos podem pegar esses blocos no EMPRESTAR). Na BOUTIQUE, aba SYNTH · SOM, o motor ANALOG mostra o bloco OSC 3 / ESCADA MOOG. Valem nas 4 camadas e entram no .kvsyn.
- **CPU:** igual ao som de antes. Com 12 notas (nuvem, um núcleo): 5,4% com a escada de 24 dB, 5,4-5,8% com o 3º oscilador, a escada de 12 dB, o OVERLOAD ou tudo junto (as vozes continuam juntas no SIMD).
- **Sons antigos:** iguais bit a bit. Os 6 parâmetros novos de cada camada (24 no total) entraram no fim da tabela, com o padrão desligado, e a tabela ficou congelada em `compat/tabela-0.57.0.txt`. Os sons de fábrica não mudaram. Conferido contra o principal com a 0.56.1.
- **Testes novos no `kv-golden`:** 17 cenários `cob_moog_...`: as 4 formas do 3º oscilador (afinado e desafinado, com o OSC 2), a escada de 18, 12 e 6 dB (com ressonância alta também), o OVERLOAD fraco, forte e num filtro que não é a escada, tudo junto na SOBREAMOSTRAGEM MÁXIMA, no MONO, na qualidade FIEL, num motor que não é o ANALOG e a camada B sozinha.
- **Testes novos do motor:** padrão desligado; a escada de 18, 12 e 6 dB deixa passar cada vez mais agudo; o OVERLOAD acrescenta harmônicos e fica estável com ressonância no máximo; o 3º oscilador toca na afinação pedida e só no ANALOG; as vozes juntas iguais bit a bit nos 3 modos da SOBREAMOSTRAGEM (9 casos); o `sem_alocacao` com os três ligados.
- **No PC:** precisa recompilar o nó (parâmetros novos) e exportar o `.exe` (telas). O comando único faz tudo.

## 0.56.1 (25/12/2026, PR #163, commit 6350e2e): efeitos da camada param e voltam na nota certa, com qualquer bloco
- Tarefa 148, achada pelo `kv-golden blocos` (PR #147): com o staccato ou o pedal, os efeitos da camada (AMP, MOD 1 e MOD 2) dormiam e acordavam no fim do bloco. O LFO do MOD 2 voltava num ponto que dependia do tamanho do bloco, e o som do piano B mudava com o bloco de 480 contra o de 256 (o MOD 2 até -55 dB do sinal, o AMP perto de -80 dB).
- **Agora** os efeitos param e voltam na amostra exata em que o som some ou volta, em qualquer tamanho de bloco (`KvFx::process_block`, em `kvfx.rs`). Nenhum trabalho a mais: o trecho em silêncio continua sem conta.
- **O som muda, muito pouco:** 20 assinaturas do `kv-golden` mudam (AMP, MOD 1, MOD 2 e COMP dos efeitos do piano e do synth). A diferença fica abaixo de -208 dBFS, muito abaixo do que se ouve: é o resto da cauda, menor que 1e-7, que antes passava sem conta no fim do bloco. O Kalvin disse sim a juntar mesmo assim (25/12). Os outros sons ficam iguais bit a bit.
- **Testes novos no `kv-golden`:** 15 cenários `blc_` (piano B com cada tipo do MOD 2 no staccato, MOD 1 e MOD 2 no pedal e no staccato, camada A e synth). O `blocos` passa em todos: a maior diferença entre blocos fica em -81 dB do sinal.
- **No PC:** o comando único atualiza o nó; não precisa exportar o `.exe` (as telas não mudaram).

## 0.56.0 (25/12/2026, PR #152, commit 9c0cfe0): sons do synth em .syx (Juno-106, Prophet-5, DX7)
- Pedido do Kalvin (25/12): "forma de importar e exportar esses timbres, veja se tem arquivos oficiais ou vst que tambem imitam eles e que seja compativeis". Segunda das três PRs (a primeira foi a 0.42.0; a próxima é a fidelidade dos Moogs). Feita como 0.43.0 e renumerada para 0.56.0: entrou depois das outras PRs do dia.
- **IMPORTAR SONS abre `.syx`:** sons do **Roland Juno-106** (também os do DCO-106 e de outros que gravam o mesmo formato; um ou vários no arquivo) e programas do **Sequential Prophet-5 Rev 4** (programa ou edição). Cada som vira um som em Meus sons, com o nome do arquivo e o número do programa, e abre a página do JUNO-106 ou do PROPHET-5. O primeiro toca na hora.
- **EXPORTAR SOM grava também `.syx`:** no JUNO-106, um som do Juno-106 (o aparelho e o DCO-106 abrem); no DX7, a voz do FM da camada como voz única do DX7 (o Dexed abre). As vozes de 8 operadores do KV não vão, e a página avisa.
- **Como cada controle vira ajuste do KV, e o que fica de fora** (coro do Juno, que no KV é da seção; LFO com um destino só; parte do POLY MOD do Prophet): `docs/syx-formatos.md`. Arquivo de outro instrumento (ou banco do DX7, que abre em FM > CARREGAR FM) só dá um aviso.
- **Nenhum som de fábrica vem junto:** quem tem os arquivos (do aparelho, de um banco comprado ou de um VST compatível) abre os dele.
- **O som do motor não muda; o nó do HISE também não** (os pedidos novos usam o caminho da leitura da pasta NORD). A `kv_nord.dll` nova precisa entrar (o comando de sempre faz isso); com a antiga, IMPORTAR de `.syx` avisa em 10 s para atualizar.
- **`kv-golden`: 7 cenários novos** (`syx_juno_*`, `syx_p5_*`, no fim da lista), feitos dos sons de teste lidos pelo motor. Passam no `verificar` (0 alertas), no `blocos` (42 comparações, pior -181,7 dB) e no `simd` (21 casos iguais bit a bit). As assinaturas antigas continuam as mesmas.
- **Testes novos:** 13 no `cargo test` (`syx.rs`: leitura, ida e volta do Juno, GATE e envelope negativo, faixas com valores extremos, empacotamento da Sequential, sync, DX7 que volta igual pelo leitor do FM, pedidos e a resposta usada no simulador). `tools/qa/testar-sons-synth.js` ganhou 13 conferências (57 no total) (IMPORTAR com `.syx`, resposta de outro pedido, erro, motor antigo, EXPORTAR no JUNO-106, no DX7 e nos outros).

## 0.55.0 (25/12/2026, PR #159, commit e13644d): pianos eletrônicos RMI Electra-Piano, Yamaha CP-30 e Roland EP-30
- Pedido do Kalvin (24/12): "criar modelagem de pianos acusticos e eletricos e eletronicos" e "todos com ajustes finos e colocar os testes no kv golden". Esta é a família dos eletrônicos, a última das três.
- **Três modelos novos** em PIANO > MODELO (11 RMI, 12 CP-30, 13 EP-30), calculados por fórmula, sem gravação: ondas quadradas, de pulso e serra em pés diferentes, filtradas como nos circuitos de cada um, com o agudo caindo antes do grave e a nota parando ao soltar a tecla.
- **RMI Electra-Piano:** não sente a força da tecla (como o original, que só liga e desliga). Vozes PIANO, CRAVO, ALAUDE e CELESTA.
- **Yamaha CP-30:** sente a força (cerca de 19 dB do toque leve ao forte, com o som abrindo junto). Vozes PIANO 1, PIANO 2 (com coro), CRAVO e CLAVI. O botão CORO (o mesmo do Rhodes) aparece só nele.
- **Roland EP-30:** sente pouco a força. Vozes PIANO, PIANO BRILHANTE, CRAVO e VIBRAFONE.
- **Botão novo VOZ** (`PianoElecVoice`) escolhe a voz. DUREZA, LATIDO, CAPTADOR, SUSTAIN, ABAFADOR, GRAVES, AGUDOS e VARIACAO, que já existiam nos elétricos, valem também aqui.
- **Na tela:** na BOUTIQUE, aba PIANO, os três aparecem na lista de modelos; com um deles escolhido, o bloco PIANO ELETRONICO mostra a VOZ e os ajustes. No STAGE, os três entram na lista de pianos como "Eletronico modelado".
- **Volume e CPU:** acorde a -24,6 LUFS no RMI e no CP-30 e -24,3 no EP-30 (junto da cauda, -24,0). Cada nota gasta menos que a cauda: 0,054% de um núcleo no RMI, 0,058% no CP-30 e 0,092% no EP-30 (cauda: 0,134%).
- **Sons antigos:** iguais bit a bit. As 3265 assinaturas do `kv-golden` são as mesmas. O parâmetro novo entrou no fim da tabela (1719 parâmetros) e a faixa do MODELO foi de 0-9 para 0-12, com a tabela congelada `compat/tabela-0.55.0.txt`.
- **Testes novos no `kv-golden`:** 75 cenários (645 assinaturas) nos três: todos os roteiros, as 4 vozes de cada um com notas e acordes, DUREZA, LATIDO, ABAFADOR e SUSTAIN no mínimo e no máximo, o CORO do CP-30 e a troca de modelo e de voz com notas soando (`troca_pno_eletronicos`). 0 alertas no `verificar`, mesmo som com qualquer tamanho de bloco (`blocos`, abaixo de -80 dB) e o `ensaio motores` passa nos 7 testes nos três (`piano-rmi`, `piano-cp30`, `piano-ep30`).
- **Testes novos do motor:** os três afinados, param ao soltar e sem estouro; a força conforme o modelo (o RMI igual em qualquer força); vozes diferentes entre si com o agudo caindo antes; os bancos antigos não mudam. Também o `sem_alocacao` com a VOZ mudando enquanto toca e o `testar-telas` com a aba PIANO dos três modelos (69 telas).
- **No PC:** precisa recompilar o nó (parâmetro novo e faixa do MODELO maior) e exportar o `.exe` (telas). O comando único faz tudo.

## 0.54.0 (25/12/2026, PR #164, commit 7fd55b2): pastas organizadas, mesmo som
- Pedido do Kalvin (25/12): "aquilo que estiver desorganizado arrume". Quinta parte da revisão: o que não é mais usado foi para `arquivo/`.
- **Para o `arquivo/`:** o gerador antigo do painel (`tools/layout-gen`), o protótipo dos macros do pacote V4 (`layout/macros-v4`) e a cópia da pasta `kvnord` do PC de 22/12 (estava na raiz e o programa não lê dali). O `arquivo/LEIA-ME.md` diz o que é cada um.
- **README:** a tabela de pastas está certa; o passo do Atualizar-KV diz que o comando único já faz ele; o Corrigir-HISE muda doze arquivos (dizia onze).
- **Pequenos:** o cabeçalho do `KVInterface.js` aponta para o gerador no `arquivo/`; a conferência do Python no GitHub olha todo o `tools/` (o gerador antigo saiu de lá).
- **Som:** igual. Nada do programa mudou.
- **No PC:** o comando único de sempre.

## 0.53.0 (25/12/2026, PR #162, commit bdfbfab): scripts do PC e do GitHub mais firmes, mesmo som
- Pedido do Kalvin (25/12): "faça revisao de codigo e falhas no programa inteiro". Quarta parte da revisão: os scripts do PC (`build\*.ps1`) e os do GitHub.
- **Atualizar-KV.ps1:** quando o `Corrigir-HISE.ps1` não consegue mudar todos os arquivos do HISE, agora avisa que o `.exe` pode sair sem essas correções (antes seguia calado).
- **Atualizar-Tudo.ps1:** também olha os arquivos do HISE corrigidos em `hise410\hi_scripting` para saber se o `.exe` precisa ser gerado de novo (antes só olhava `hi_core` e `hi_frontend`).
- **Testar-KV.ps1 e Medir-Calor.ps1:** usam a pasta do `KV_ROOT` quando ela existe, como os outros scripts (o padrão continua `C:\KV`).
- **GitHub:** a compilação do Windows para em 90 minutos se travar (antes podia ficar 6 horas); só o main publica o `kv-biblioteca.exe` no ramo "builds"; a conferência do som não quebra quando o `versao.txt` publicado não diz o commit; a conferência dos `.ps1` passa a olhar todas as pastas e a avisar o que só funciona no PowerShell 7 (o PC usa o 5.1).
- **Som:** igual (o motor não mudou).
- **No PC:** nada de diferente. O comando único de sempre.

## 0.52.0 (25/12/2026, PR #161, commit bbeaf3a): telas do HISE mais seguras ao gravar e apagar, mesmo som
- Pedido do Kalvin (25/12): "faça revisao de codigo e falhas no programa inteiro". Terceira parte da revisão: os scripts das telas do HISE.
- **Gravar um programa por cima não perde o antigo:** o programa antigo vira uma cópia (.bak) e só é apagado depois que o novo ficou no disco. Se a gravação falhar (disco cheio, pasta sem permissão), o antigo volta.
- **Disco que não grava avisa:** ao gravar um som, um AMP do usuário, um nome de programa ou apagar um som, a tela escreve "NAO GRAVOU: confira o disco" em vez de fingir que gravou. Um pedido ao motor que não gravou (antivírus segurando o arquivo) é tentado de novo a cada 80 ms, por até 2 segundos.
- **APAGAR SOM pede confirmação:** o primeiro toque pergunta o nome, o segundo (em até 4 segundos, no mesmo som) apaga.
- **Depois de gravar ou apagar um som**, cada camada acha o seu som de novo pelo nome (antes podia pular para o vizinho), e o "Meu synth N" novo não repete um número que já existe.
- **DESFAZER da BOUTIQUE** guarda as últimas 200 mexidas também nas mudanças em grupo (antes crescia sem fim).
- **Pequenos:** um wavetables.txt com mais de 64 nomes não passa do limite do motor; o LED da Leslie segue o botão sozinho; o texto do SETTINGS manda rodar o Atualizar-Tudo.ps1; `KVPolifonia.js` (sem uso) saiu; o cabeçalho do `KVInterface.js` diz que ele é editado à mão.
- **Som:** igual (o motor não mudou). Testes novos no simulador das telas: disco que não grava, programa gravado por cima e apagar com confirmação.
- **No PC:** precisa exportar o `.exe` (o comando único faz). Não precisa recompilar o nó.

## 0.51.0 (25/12/2026, PR #160, commit 497df79): leitura de arquivos mais segura, mesmo som
- Pedido do Kalvin (25/12): "faça revisao de codigo e falhas no programa inteiro". Segunda parte da revisão: os leitores de arquivo (WAV, FLAC, SFZ, Decent Sampler, SoundFont, backups e pacotes da Nord).
- **Arquivo estragado não trava nem derruba o programa:** um WAV ou FLAC com a taxa de amostragem impossível no cabeçalho, um FLAC que promete mais amostras do que tem, ou um pacote ZIP (.ns4b, .nsmp) que diz ter gigabytes a mais pedia memória sem fim. Agora o arquivo dá erro e o resto continua.
- **IR longo abre mais rápido:** ao trocar a taxa de um IR de gabinete ou reverb, só a parte que vai ser usada é calculada.
- **SFZ:** comentários em bloco (`/* ... */`) são ignorados; `vel` não é mais confundido com `v`; um arquivo salvo no Windows antigo (Latin-1, com acento) ou com BOM abre. Uma amostra que falta não impede o instrumento de abrir: ele abre sem ela, e o `diag.txt` conta quantas foram puladas e qual foi a última.
- **Catálogo da biblioteca:** duas bibliotecas diferentes com um "Piano.sfz" cada agora aparecem as duas (antes só a primeira). Só os timbres da Nord continuam sem repetição.
- **kv-biblioteca:** lê nomes com acento (Latin-1) e confere os limites dos presets do SoundFont.
- **Som:** igual bit a bit nas assinaturas do `kv-golden`. Testes novos: leitores recebendo arquivos estragados de vários jeitos sem travar.
- **No PC:** o comando único atualiza o motor. Não precisa recompilar o nó.

## 0.50.0 (25/12/2026, PR #155, commit f180d2b): proteções do motor, mesmo som
- Pedido do Kalvin (25/12): "faça revisao de codigo e falhas no programa inteiro por completo e testes de tudo aquilo que estiver desorganizado arrume, tem que estar bem copilado". A revisão achou falhas em seis grupos; esta é a primeira parte: proteções do motor que não mudam o som.
- **Núcleos extras com o mesmo ajuste de números da thread de áudio:** o motor liga o "zera números minúsculos" (FTZ/DAZ) na thread de áudio, mas os 3 núcleos extras não copiavam esse ajuste. Agora copiam a cada bloco. Isso evita que uma nota sumindo bem devagar fique muito mais pesada só nos núcleos extras.
- **NaN vira silêncio na saída:** se alguma conta der um número inválido (NaN ou infinito), a proteção de pico troca essa amostra por silêncio em vez de mandar um estouro para a placa de som, e o `diag.txt` conta quantas foram trocadas. Um bend inválido vindo do MIDI é ignorado.
- **Carregamento que dá erro não derruba o programa:** o piano de amostras, o IR do gabinete e o IR do reverb abrem em threads separadas; se um arquivo com defeito desse erro numa delas, a thread parava e nada mais carregava até reabrir. Agora o erro é anotado no `diag.txt` e a próxima escolha carrega normalmente. Duas buscas na biblioteca ao mesmo tempo também passam a rodar uma de cada vez.
- **Piano da camada B desligada:** quando a camada B estava desligada, o piano que terminava de abrir ficava parado na fila. Agora ele é recebido do mesmo jeito.
- **Sem liberar memória na thread de áudio com a fila cheia:** um IR ou piano trocado vai para a fila de liberação; se a fila estivesse cheia, ele era liberado no meio do áudio (pode estalar). Agora espera o próximo bloco.
- **Som:** igual bit a bit. As 3265 assinaturas do `kv-golden` são as mesmas do principal (com a cauda e o armário da 0.49.0); `blocos`, `simd`, `trocas` e `sujeira` passam. Os 329 testes do motor passam, com 2 novos (núcleos extras copiam o ajuste; NaN e infinito saem como silêncio, e o resto fica igual bit a bit).
- **No PC:** o comando único atualiza o motor. As telas e os parâmetros não mudam, e não precisa recompilar o nó.

## 0.49.0 (25/12/2026, PR #158, commit ee8eb8a): cauda e armário com temperamentos, escala .scl, tampa, microfone, novo a velho e nota por nota
- Pedido do Kalvin (24/12): "criar modelagem de pianos acusticos e eletricos e eletronicos" e "todos com ajustes finos e colocar os testes no kv golden". Terceira e última das versões dos acústicos: os ajustes finos de afinador e de técnico de piano. Tudo vale só na cauda e no armário (PIANO > MODELO CAUDA e ARMARIO).
- **Temperamento:** IGUAL (o de sempre), WERCKMEISTER III, VALLOTTI, KIRNBERGER III, MESOTONICO (1/4 de coma), JUSTA e PITAGORICA, com o TOM (Dó a Si) de onde o temperamento parte. A afinação esticada de cada piano continua por cima. As cordas soltas que ressoam são afinadas junto, então o pedal soa no mesmo temperamento.
- **Escala .scl (Scala):** na BOUTIQUE, ABRIR .SCL lê um arquivo do Scala de 12 notas (em cents ou em razões, como 3/2) e põe no temperamento SCALA (12 ajustes de -100 a +100 cents, um por nota da oitava, que também dá para mexer um a um). Um arquivo de outro tamanho, que não fecha na oitava ou com nota a mais de 100 cents do igual é recusado, com o motivo na tela, sem mexer no que estava.
- **Tampa:** de aberta (100%, como era) a fechada; fechando, o agudo fica preso dentro da caixa e o volume cai um pouco (até 1,4 dB).
- **Microfone:** DE QUEM TOCA (como era), DA PLATEIA (os lados trocam, o grave vai para a direita e o estéreo fica mais estreito) e PERTO DAS CORDAS (estéreo mais aberto).
- **Novo a velho:** de 0 (novo, como era) a 100%: cada tecla sai até 12 cents da afinação e até 1,5 dB do volume das outras, sempre do mesmo jeito em cada tecla, os martelos ficam mais duros e desiguais, as cordas da mesma nota batem mais e a nota acaba antes.
- **Nota por nota:** escolha a TECLA (Lá 0 a Dó 8) e ajuste o VOLUME (±12 dB), a AFINACAO (±50 cents) e a DUREZA do martelo dela, como um técnico regulando o piano. Cada tecla guarda o seu ajuste no programa.
- **Na tela:** na BOUTIQUE, aba PIANO com o modelo CAUDA ou ARMARIO, dois blocos novos: AFINACAO, TAMPA E MICROFONE e NOTA POR NOTA, e a linha ESCALA .SCL com o botão ABRIR .SCL.
- **CPU:** a mesma (uma nota da cauda, um núcleo, na nuvem: 0,127% sem nada, 0,119% velha, com a tampa a meio, o microfone da plateia e o Werckmeister III).
- **Sons antigos:** iguais bit a bit. Todos os ajustes novos começam no jeito de antes (temperamento IGUAL, tampa aberta, microfone de quem toca, piano novo, nenhuma tecla mexida), e as 2953 assinaturas do `kv-golden` são as mesmas. Os 282 parâmetros novos entraram no fim da tabela (1718 parâmetros) com a tabela congelada `compat/tabela-0.49.0.txt`.
- **Testes novos no `kv-golden`:** 36 cenários (312 assinaturas) nos dois pianos: os 6 temperamentos, um com o TOM em Sol, uma escala SCALA, a tampa fechada e a meio, os dois microfones, o piano meio velho e velho, uma tecla com volume, afinação e dureza mexidos, cordas que ressoam afinadas fora, tudo junto, e o temperamento, a tampa, a idade e o microfone mudando com o pedal pisado (`troca_pno_m8_afinacao`, `troca_pno_m9_afinacao`). 0 alertas no `verificar`, mesmo som com qualquer tamanho de bloco (`blocos`, abaixo de -80 dB), todos os ajustes novos mudam o som (`efetivo`) e o `ensaio motores` passa nos 9 testes nos dois pianos.
- **Testes novos do motor:** temperamento e nota por nota afinam (e as cordas soltas junto); volume da tecla, dureza e tampa; o microfone da plateia troca os lados; tudo no padrão não muda nada e nada vale fora dos acústicos; o piano velho desafina para os dois lados e fica sem estouro. Também o `sem_alocacao` com os ajustes novos mudando enquanto toca, e o `testar-programas` com a leitura de 5 arquivos `.scl`.
- **No PC:** precisa recompilar o nó (parâmetros novos) e exportar o `.exe` (telas da BOUTIQUE). O comando único faz tudo.

## 0.48.0 (25/12/2026, PR #157, commit d585c1a): cauda e armário com cordas que ressoam, duplex, tampo, meio pedal e ruídos
- Pedido do Kalvin (24/12): "criar modelagem de pianos acusticos e eletricos e eletronicos" e "todos com ajustes finos e colocar os testes no kv golden". Segunda das três versões dos acústicos. Em 25/12 ele respondeu "Pode mudar a cauda": as melhorias entram no som da cauda e do armário da 0.44.0, em vez de ficar num botão novo desligado.
- **Cordas que ressoam:** cada tecla do Lá 0 ao Dó 8 tem uma corda que vibra com o som das outras quando o abafador dela está aberto: todas com o pedal de sustain, ou só as teclas abaixadas sem tocar. Com o pedal, um acorde fica mais cheio (cerca de 19% mais forte no primeiro segundo com a RESSONANCIA em 50%); a corda da própria nota não ressoa contra ela.
- **Duplex:** no agudo sem abafador (do Fá 6 para cima), as cordas soltas respondem ao brilho de tudo que se toca, como o trecho de corda depois da ponte num cauda.
- **Tampo:** quatro linhas curtas realimentadas fazem a madeira (cerca de 0,2 s), mais curta e mais fechada no armário.
- **Meio pedal:** o pedal de sustain (CC 64) é contínuo nos dois pianos, como no piano de amostras: com o pedal a meio, as notas soltas caem devagar em vez de parar.
- **Ruídos:** o pedal faz barulho ao descer e subir (o mesmo do piano de amostras), e a tecla voltando faz um toque curto de madeira.
- **Botões:** os que o piano de amostras já tinha passam a valer na cauda e no armário: RESS. CORDAS (liga as cordas), RESSONANCIA, TAMPO, RUIDO PEDAL e SOM SOLTURA. Na BOUTIQUE, a aba PIANO mostra o bloco CORDAS E TAMPO quando o modelo é CAUDA ou ARMARIO.
- **Volume e CPU:** acorde a -24,0 LUFS no cauda e -23,4 no armário (junto do Suitcase); cerca de 0,14% de um núcleo por nota, mais as cordas soltas (só calculadas enquanto soam).
- **O som muda** só no piano de cauda e no de armário (PIANO > MODELO CAUDA e ARMARIO), como o Kalvin aprovou: das assinaturas antigas, 2359 continuam iguais bit a bit e as 416 dos dois pianos mudaram. 22 cenários novos (168 assinaturas): RESS. CORDAS desligada, RESSONANCIA, TAMPO, RUIDO PEDAL e SOM SOLTURA no mínimo e no máximo, e a RESSONANCIA mudando com as notas soando (`troca_pno_m8_res`, `troca_pno_m9_res`). 0 alertas no `verificar`, mesmo som com qualquer tamanho de bloco (`blocos`, abaixo de -80 dB) e o `ensaio motores` passa nos 9 testes nos dois pianos.
- **Testes novos do motor:** cordas soltas, duplex e tampo; meio pedal; ruídos do pedal e da tecla; mesmo som com qualquer bloco e nenhum efeito fora dos pianos acústicos.
- **No PC:** precisa recompilar o nó (o som da cauda mudou) e exportar o `.exe` (tela da BOUTIQUE). O comando único faz tudo.

## 0.47.0 (25/12/2026, PR #156): TOLERÂNCIA DAS VOZES no synth
- Pedido do Kalvin (25/12): "faz as 3 mais deixa a opçao pra deixar mais fiel no conceito de qualidade do kv". Esta é a terceira das três partes: a imperfeição de cada voz, como as placas de voz de um synth polifônico de verdade, que nunca saem iguais da fábrica.
- **O controle:** TOLERANCIA VOZES, em EDITAR > SYNTH - SAIDA (grupo CARATER, ao lado do ANALOGICO) e na BOUTIQUE (VOZ E UNISON). Vai de 0 (todas as vozes iguais, o padrão) a 100%. Vale para as 4 camadas do synth e para todos os motores dele, menos o FM-X de 8 operadores.
- **O que muda:** cada uma das 16 posições de voz tem a sua diferença fixa, sempre a mesma: afinação (até 3 cents), corte do filtro (até 0,12 oitava), tempos dos dois envelopes (até 12% mais rápidos ou mais lentos) e volume (até 0,5 dB), tudo no máximo com 100%. Num acorde cada nota cai numa placa e ganha um jeito próprio; uma nota sozinha cai sempre na mesma placa e soa sempre igual, como num synth real. É diferente do ANALOGICO, que sorteia a deriva a cada nota.
- **CPU:** a mesma (12 notas, um núcleo, na nuvem: 1,43% sem e com a TOLERÂNCIA; IR3109 na ALTA, 5,59% nos dois casos). As contas são as mesmas com as vozes juntas em SIMD.
- **Sons antigos:** iguais bit a bit (o padrão é 0). As 2775 assinaturas do `kv-golden` são as mesmas. O parâmetro entrou no fim da tabela (`SynthVoiceTolerance`, 1436 parâmetros) com a tabela congelada `compat/tabela-0.47.0.txt`.
- **Testes novos no `kv-golden`:** 10 cenários `cob_tol_...` com acordes: meia e cheia, sem o ANALOGICO, com o REALISMO, num filtro de época na FIEL, na SOBREAMOSTRAGEM MÁXIMA, no motor FM, com envelopes lentos, no MONO e na camada B. Passam no `simd` (30 casos iguais bit a bit com 4 e 8 vozes juntas), no `blocos` (maior diferença -201 dB), no `verificar` (sem alertas) e no `efetivo` (a TOLERÂNCIA muda o som de todos). O teste das vozes juntas ganhou 4 casos, e o synth ganhou 3 testes (as 16 placas diferentes entre si, a mudança pequena e no mesmo volume, a mesma voz igual de uma nota para a outra).
- **No PC:** precisa recompilar o nó (parâmetro novo) e exportar o `.exe` (telas). O comando único faz tudo.

## 0.46.0 (25/12/2026, PR #153, commit 5d62ba2): qualidade FIEL nos filtros de época
- Pedido do Kalvin (25/12): "faz as 3 mais deixa a opçao pra deixar mais fiel no conceito de qualidade do kv". Esta é a segunda das três partes: uma terceira opção em EDITAR > SYNTH (FILTRO LEVE / ALTA / FIEL) e na BOUTIQUE (QUALIDADE > FILTRO), que vale para os 9 filtros de época.
- **O que a FIEL faz:** a mesma conta da ALTA (2x, 3 passadas), com a saturação que o LEVE e a ALTA deixam de fora, dentro do laço. Nos filtros de 2 polos (SEM, MS-20, CS-80), cada OTA satura na entrada do seu integrador e o circuito é resolvido sem atraso; a ressonância forte fica mais redonda e o pico não cresce sem limite. Nos de 4 polos (IR3109, SSM, CEM, DIODO, ARP), o caminho da ressonância também satura, o que muda o timbre quando o filtro canta forte. O DIGITAL não tem saturação e soa igual à ALTA.
- **Medido** (`kv-filtros`, serra com o corte varrendo e ressonância 0,9): a FIEL com 3 passadas fica a -64 a -123 dB do mesmo circuito resolvido até o fim; o volume fica igual ao da ALTA (diferença de 0,2 dB no máximo); baixinho, a FIEL e a ALTA soam quase iguais, e a diferença aparece com o sinal forte. CPU com 12 notas, um núcleo, na nuvem: 4 polos de 6,6% na ALTA para 7,4% na FIEL; 2 polos de 2,6% para 4,0-4,2%. Serrilhado igual ao da ALTA (`kv-aliasing`, nota 93: -83 dB no MS-20, -121 dB no DIODO).
- **Sons antigos:** iguais bit a bit (LEVE continua o padrão; programas com ALTA continuam na ALTA). As 2345 assinaturas do `kv-golden` são as mesmas.
- **Testes novos no `kv-golden`:** 14 cenários `cob_epoca_..._fiel` (os 9 filtros com acordes cheios, 3 na SOBREAMOSTRAGEM MÁXIMA e 2 bem fortes, MS-20 e SSM). Passam no `simd` (iguais bit a bit com 4 e 8 vozes juntas), no `blocos` e no `verificar`. O teste das vozes juntas ganhou 6 casos com a FIEL, e o `vafilter` ganhou 2 testes (estável, igual à ALTA baixinho, diferente forte, e os OTAs segurando o pico).
- **No PC:** precisa recompilar o nó (a faixa do parâmetro de qualidade do filtro foi de 0-1 para 0-2) e exportar o `.exe` (telas). O comando único faz tudo.

## 0.44.0 (25/12/2026, PR #151, a4d9a64): piano de cauda e de armário calculados
- Pedido do Kalvin (24/12): "criar modelagem de pianos acusticos e eletricos e eletronicos" e "todos com ajustes finos e colocar os testes no kv golden"; em 25/12, sobre a lista de recursos de um piano calculado: "sim podemos colocar isso tambem". Os acústicos vêm em três versões; esta é a primeira. A 0.42.0 ficou com os Moog (PR #149) e a 0.43.0 com os filtros de época (PR #150).
- **PIANO > MODELO > CAUDA (piano de cauda):** cada tecla é refeita de 120 gravações livres do Salamander Grand (Yamaha C5, 30 notas a cada 3 semitons, 4 forças): os parciais de cada corda, com o decaimento em dois tempos e o batimento entre as cordas da mesma nota, mais o começo da gravação, o martelo batendo (`cauda_data.bin`, feito pelo `piano_analise.py`). A inarmonicidade de cada tecla é medida e alisada de tecla em tecla.
- **Afinação esticada:** como um afinador faz no piano real, o grave desce até uns 20 cents e o agudo sobe até uns 60 cents no Dó 8, medidos na gravação. Do Dó 3 ao Dó 6 fica a 15 cents da nota.
- **PIANO > MODELO > ARMARIO (piano de armário):** calculado a partir do cauda: cordas mais curtas e mais rígidas (mais inarmonicidade), menos fundamental no grave, sustentação mais curta, batimento maior, afinação esticada 40% a mais e um estéreo mais estreito. O Upright KW (gravação livre de um armário) fica num site que a nuvem do Claude não alcança; com ele o armário poderia ser medido também.
- **Como no instrumento:** abafador em todas as teclas até o Mi 6, e do Fá 6 para cima as cordas soam livres. Pedal do meio (CC 66) é sostenuto: segura só as notas que estavam abaixadas ou soando quando ele desceu. Pedal da esquerda (CC 67) é una corda: no cauda, batida mais leve e menos brilhante (-3,5 dB, brilho -10%); no armário, só a meia batida (-2,3 dB). Os dois pedais só valem nos pianos acústicos; os elétricos não mudam.
- **Estéreo:** grave à esquerda e agudo à direita, como quem senta ao piano (os elétricos continuam no centro).
- **EDITAR:** DUREZA do martelo, SINO (quanto do começo gravado entra), CAPTADOR (o microfone, perto ou longe), ABAFADOR, BATIMENTO e SUSTAIN valem para os dois. O texto da BOUTIQUE diz "piano acústico calculado".
- **Volume:** casado com os outros pianos (acorde a -24,1 LUFS, junto do Suitcase).
- **CPU:** cerca de 0,18% de um núcleo por nota (o CP-80 gasta 0,14%).
- **Sons de teste:** as 2345 assinaturas antigas continuam iguais bit a bit; 416 novas dos dois pianos (cada roteiro, REALISMO, EDITAR no mínimo e no máximo (com o CAPTADOR), una corda e sostenuto, nas várias taxas, blocos e sobreamostragens). O pseudoparâmetro `Controles` ganhou o 16 (una corda) e o 32 (sostenuto). O `kv-golden ensaio motores` ganhou `piano-cauda` e `piano-armario`, que passam nos 9 testes (força, faixa, volume entre teclas, afinação, soltura, sustain, sostenuto, una corda e nota repetida).
- **Testes novos do motor:** os dois pianos ficam afinados com a afinação esticada, abafam ao soltar abaixo do Fá 6 e soam livres acima, brilham mais tocados forte, abrem no estéreo, o armário cai mais rápido, e o sostenuto e a una corda funcionam só nos acústicos.
- **Próximas versões dos acústicos:** ressonância das cordas, duplex, tampo, meio pedal e ruídos; depois ajuste nota por nota, microfones e tampa, temperamentos e Scala, e piano de novo a velho.
- **Precisa recompilar o nó no HISE** (a faixa do MODELO do piano cresceu: Export > Compile DSP networks as dll) e exportar o `.exe`.

## 0.43.0 (25/12/2026, PR #150, commit a6ec6cc): filtros de época mais leves, mesmo som
- Pedido do Kalvin (25/12), depois de perguntar o que deixa o Diva quente: "poderia colocar esses recursos mas mais refinados e eficientes" e "faz as 3 mais deixa a opçao pra deixar mais fiel no conceito de qualidade do kv". Esta é a primeira das três partes: deixar mais leve o que já existe, sem mudar o som. As outras duas (qualidade FIEL e imperfeição por voz) vêm em PRs separadas.
- **O que foi medido:** os filtros de época já resolvem o circuito sem atraso, com saturação em cada estágio, e o LEVE fica a -64 a -71 dB do circuito resolvido até o fim (`kv-filtros`). O que pesava era outra coisa: com as vozes juntas em SIMD, esses filtros ainda eram calculados uma voz por vez.
- **Agora todas as vozes juntas**, em LEVE e ALTA (`vcascade` e `vsvf2` em `simd.rs`). Com 12 notas, um núcleo, 48 kHz, medido na nuvem: IR3109, SSM, CEM e DIODO de 8,5% para 3,0-3,6% em LEVE e de 27,6% para 6,3-7,2% em ALTA; SEM, MS-20 e CS-80 de 3,4-4,2% para 1,8-2,2%. No PC os números são outros, mas a proporção deve ser parecida.
- **Som:** igual bit a bit. As 2324 assinaturas do `kv-golden` são as mesmas do principal (Pianet e Moogs incluídos), e o teste `vozes_juntas_soam_iguais_bit_a_bit` ganhou 7 casos com os filtros de época (LEVE e ALTA, nos 3 modos da SOBREAMOSTRAGEM, com 4 e 8 vozes juntas).
- **Testes novos no `kv-golden`** (pedido do Kalvin, 25/12: "tudo que esta sendo feito refina o kv golden tambem os testes"): 21 cenários `cob_epoca_...` no fim da lista, os 9 filtros de época em LEVE e ALTA com acordes cheios, ressonância alta e DRIVE, e 3 na ALTA com a SOBREAMOSTRAGEM MÁXIMA. Passam no `simd` (63 casos iguais bit a bit com 4 e 8 vozes juntas), no `blocos` (maior diferença -201 dB) e no `verificar` (sem alertas).
- **No PC:** o comando único atualiza o motor. As telas e os parâmetros não mudam.

## 0.42.0 (25/12/2026, PR #149, f7e7ead): Moogs novos, sons de fábrica por synth, exportar e importar sons
- Pedido do Kalvin (25/12): colocar os Moogs que faltavam, cada synth com os sons originais dele na lista do motor, e um jeito de importar e exportar esses timbres. É a primeira de três PRs (as outras: ler `.syx` do Juno-106 e do Prophet-5, e a fidelidade dos Moogs).
- **Instrumentos novos no EDITAR do synth:** VOYAGER, SUB 37, TAURUS, MEMORYMOOG e POLYMOOG, com os blocos e os nomes do painel de cada um (ex. Voyager: DUAL FILTER, MOD BUSSES; Sub 37: GLIDE / DUO; Taurus: VCO 2 (BEAT), LOUDNESS CONTOUR). Entram no fim da lista, para os programas antigos continuarem abrindo no mesmo instrumento. Taurus e Memorymoog vêm sem força da nota, como os originais; Voyager, Sub 37 e Taurus com prioridade da nota grave.
- **Sons de fábrica do synth:** 37 sons novos (113 no total), agrupados por marca no seletor de sons. Todo instrumento tem pelo menos 3 (Voyager Lead, Sub 37 Bass, Taurus Beat Bass, Memory Poly Brass, Polymoog Strings, Solina Ensemble, Odyssey Bass, 303 Slide Bass, D-50 Choir Pad...). Os sons são recriados no KV com nomes próprios: os bancos de fábrica dos aparelhos e dos VSTs não podem ser copiados para cá.
- **Escolher um som abre o instrumento dele** (ex. "Voyager Lead" abre a página do VOYAGER). GRAVAR SOM guarda também o instrumento.
- **EXPORTAR SOM e IMPORTAR SONS** nas páginas do synth: exporta o som da camada para `C:\KV\Biblioteca\Synth\<nome>.kvsyn`; importa `.kvsyn` ou `.json` com um ou vários sons. Ajuste que o synth não tem é ignorado e valor fora da faixa é limitado. Nome repetido ganha número.
- **Os 76 sons de fábrica antigos têm os mesmos valores.** A lista mudou de ordem (grupos), então programas e sons gravados acham o som pelo nome ao abrir. Um programa antigo com "Polymoog Vox" e sem instrumento escolhido agora abre na página do POLYMOOG (o som é o mesmo).
- **Correção:** nas páginas do synth, o botão VOLTAR ficava por cima de GRAVAR SOM.
- **O som do motor não muda** (nem o nó do HISE); as assinaturas antigas do `kv-golden` continuam as mesmas.
- **`kv-golden`: 37 cenários novos** (`fab_...`, no fim da lista), um para cada som de fábrica novo, com os valores do seletor de sons. Passam no `verificar` (sem mudo, NaN ou pico), no `blocos` (iguais em qualquer bloco) e no `simd` (iguais bit a bit com 4 e 8 vozes juntas). Pedido do Kalvin (25/12): "tudo que esta sendo feito refina o kv golden tambem os testes".
- **Teste novo:** `tools/qa/testar-sons-synth.js` (32 conferências: parâmetros e faixas, nomes, grupos, instrumento de cada som, 3 sons por instrumento, ordem dos instrumentos antigos, página em até 3 fileiras, exportar/importar ida e volta, limites e chaves desconhecidas, GRAVAR SOM com instrumento, reencontrar pelo nome, sons novos do `kv-golden` iguais aos do seletor). Entrou no QA do GitHub.

## Sem versão nova (24/12/2026, PR #147, 2725730): kv-golden cobre quase todos os parâmetros
- Pedido do Kalvin (24/12): "Aumenta a cobertura". Antes, 361 dos 1417 parâmetros tinham algum cenário no `kv-golden`; agora são 1378. O motor, o som, os parâmetros e as telas não mudam.
- **252 cenários novos** (`cob_...`, 1011 no total, 2133 assinaturas), no fim da lista: a ordem e os nomes dos antigos não mudam, e as **1881 assinaturas de antes são as mesmas, bit a bit**.
- **O que eles cobrem:** no synth, envelopes, afinação, filtro e envelope do filtro, força, MONO, LEGATO, DUO, GLIDE só ligado, LFO (formas e destino), vibrato (com atraso), UNISON, SUB e ruído, RING, passa-altas, OSC 2, wavetable, FM-X, FM4, MORPH pela roda, aftertouch e pedal, e o arpejo (ajustes gerais, ordem, escala, HOLD, GATE, desenho de 32 passos e faixas). Cada grupo vale nas camadas A, B, C e D. Também a qualidade do filtro, o volume das camadas, a divisão do teclado, o SOLO, o que o teclado aceita (pedal, roda, aftertouch, expressão), o andamento, os efeitos na cadeia de cada camada e no master, o Leslie (lento, rápido, aceleração), a camada B do órgão, a fita e o vocoder.
- **Pseudoparâmetro novo `Controles`:** mexe na roda, no aftertouch, no pedal de expressão e no bend em rampas durante o roteiro (1, 2, 4 e 8, somados). Até aqui nenhum cenário mexia neles, e o MORPH não tinha como ser testado.
- **Comandos novos:** `kv-golden sensibilidade [filtro] [todos]` mede quanto cada parâmetro sem cenário muda o som sozinho (para escolher os primeiros); `kv-golden efetivo [filtro] [detalhes]` tira cada parâmetro de cada cenário e diz quais não mudam o som em nenhum (sai com erro se houver). Nos 252 novos, todos mudam.
- **Ficam sem cenário (39):** os IRs (abrem arquivo em outra thread), o banco de patches do FM-X, o microfone do vocoder (sibilância, resposta e fonte), os canais MIDI, o PANIC, a vaga e a troca de vaga do arpejo (quem guarda é a tela) e `OrganLayerC`, que não existe no motor.
- **Achado:** o piano B com AMP ou MOD 2, nos roteiros do pedal e do staccato, muda com o tamanho do bloco (até -55 dB do sinal no MOD 2, com bloco de 480), acima do que o `kv-golden blocos` aceita. Os cenários novos do piano B usam o arpejo; a correção ficou como tarefa 148.
- **Testes:** os novos passam no `blocos`, no `simd` (iguais bit a bit com 4 e 8 vozes juntas) e no `verificar` (sem NaN, mudo ou pico). O teste de alocação toca também os cenários com `Controles`.

## 0.41.0 (25/12/2026, PR #148, 212ec3e): pianos elétricos, Hohner Pianet T novo
- Pedido do Kalvin (24/12): "criar modelagem de pianos acusticos e eletricos e eletronicos", depois "todos com ajustes finos e colocar os testes no kv golden". Uma versão por família; esta é a dos elétricos. Os acústicos e os eletrônicos vêm nas próximas.
- **PIANO > MODELO > PIANET (Hohner Pianet T):** instrumento novo. Palheta de aço puxada por uma almofada e solta, com captador magnético. Cada tecla é refeita das 31 gravações livres do Greg Sullivan (camadas fraca e forte, a cada 4 semitons do Fá 1 ao Mi 6): os parciais e o decaimento de cada um medidos, mais o começo da gravação, como o CP-80 e o Wurlitzer com o REALISMO (`pianet_data.bin`, feito pelo `ep_analise.py pianet`). Afinação medida: até 7 cents da nota.
- **Como no instrumento:** a almofada cala a palheta ao soltar a tecla, em todas as teclas (não há notas livres no agudo); o pedal de sustain segura. O EDITAR (dureza, rosnado, sino, abafador) vale para ele como para o CP. O ANO / MODELO e o IR DO CORPO não aparecem.
- **Volume:** casado com os outros elétricos (acorde a -23,6 LUFS, entre o Suitcase e o CP-70).
- **CPU:** cerca de 0,15% de um núcleo por nota, igual ao CP-80.
- **Sons de teste:** os 2133 sons antigos continuam iguais bit a bit; 154 novos do Pianet (cada roteiro, REALISMO, EDITAR no mínimo e no máximo, nas várias taxas, blocos e sobreamostragens). O `kv-golden ensaio motores` ganhou o `piano-pianet`, que passa nos 7 testes (força, faixa, volume entre teclas, afinação, soltura, sustain e nota repetida).
- **Teste novo do motor:** o Pianet fica afinado do grave ao agudo, brilha mais tocado forte, cala ao soltar e não passa do limite com 12 notas fortes.
- Os outros elétricos não mudam: o Rhodes, o Suitcase e o Wurlitzer já tocam medidos de gravações reais com o REALISMO ligado.
- **Precisa recompilar o nó no HISE** (a faixa do MODELO do piano cresceu: Export > Compile DSP networks as dll) e exportar o `.exe`.

## 0.40.0 (24/12/2026, PR #146, ae0291d): abafadores e pedais como nos instrumentos reais
- Pedido do Kalvin (24/12): "verifica o funcionamento do pedal de piano de cauda, piano de armário, Rhodes, CP-70 e Wurlitzer e faz a mesma coisa com KV", na internet. Fecha as tarefas 146 e 147. **O som muda** no agudo do Rhodes e da Wurlitzer e com os pedais do meio e da esquerda: ouvir no PC antes de juntar.
- **O que diz a pesquisa:**
  - piano de cauda e de armário: as teclas do topo não têm abafador (no KV, do Fá 6 para cima, como o piano de amostras já fazia). No cauda, o pedal do meio (sostenuto) segura só os abafadores que estavam levantados quando ele desceu, e o da esquerda (una corda) faz o martelo bater em menos cordas. No armário, o da esquerda só aproxima os martelos (meia batida) e o do meio costuma ser surdina de estudo ([Wikipedia, pedais do piano](https://en.wikipedia.org/wiki/Piano_pedals));
  - Rhodes: abafador em todas as teclas, com feltros curtos e estreitos no agudo ([manual de serviço da Rhodes](https://www.fenderrhodes.com/org/manual2.pdf));
  - Wurlitzer 200 e 200A: as cinco de cima (Sol# 6 a Dó 7) não têm feltro e soam livres, de fábrica ([Jupiter Vintage Pianos](https://www.jupitervintagepianos.com/help-guides/wurlitzer-help/top-five-keys-of-my-wurlitzer-piano-always-sustain/));
  - CP-70 e CP-80: têm cordas e, como o piano de cauda, as últimas 18 a 20 teclas não têm abafador (texto que o Kalvin mandou em 24/12; não achei fonte original). Num CP-80 de 88 teclas, as últimas 20 começam no Fá 6.
- **CP-70 e CP-80:** continuam soando livres do Fá 6 para cima, como antes. O `kv-golden ensaio` ganhou o tipo `cp`, que cobra isso sem cobrar os pedais do meio e da esquerda.
- **Rhodes e Suitcase:** abafam todas as teclas (antes, do Dó 7 para cima o abafador era fraco, 0,9 s).
- **Wurlitzer:** do Sol# 6 para cima soa livre, como a 200A (antes só o Dó 7, e com abafador fraco). Vale para o modelo e para o REALISMO.
- **Piano de amostras, pedal do meio (CC 66):** sostenuto. Segura as teclas abaixadas quando ele desce (e, com o pedal da direita pisado, as notas que ele segura); as tocadas depois abafam normalmente. Soltar o pedal da direita não abafa as que o do meio segura, e as cordas delas continuam abertas para a ressonância.
- **Piano de amostras, pedal da esquerda (CC 67):** una corda. A nota tocada com ele no fundo sai como uma batida mais leve (gravação e volume da força × 0,75, cerca de 3 dB a menos). Num piano de armário (Upright pelo nome ou pelo tipo do `.npno`) é a meia batida, mais leve (× 0,87). Soltar o pedal não muda a nota que já soa.
- **No piano de armário o pedal do meio também é sostenuto**, e não surdina: é o que um teclado de palco manda no CC 66.
- **Sons de teste:** 1863 de 1881 assinaturas iguais. Mudaram só os cenários de teclas extremas do Rhodes e do Suitcase (`pno_m1/m2_extremos`, nas 9 variações de cada), por causa do abafador do agudo. Nenhum cenário antigo usa o CC 66 ou o CC 67.
- **Ensaio dos motores:** os 7 pianos passam na soltura; o piano de amostras passa nos três pedais (una corda -3,1 dB). O `kv-golden ensaio` ganhou os tipos `wurlitzer` e `cp`.
- **Testes novos:** sostenuto segura só a tecla abaixada e resiste ao pedal da direita; sostenuto solto com o pedal da direita pisado; una corda mais baixa e só nas notas tocadas com ele; meia batida do armário mais leve que a una corda.
- Os parâmetros e as telas não mudam. **Precisa recompilar o nó no HISE** (Export > Compile DSP networks as dll) e exportar o `.exe`.

## Sem versão nova (24/12/2026, PR #145): manutenção, sexta rodada
- Rodada automática depois de 11 PRs juntados (#132, #134 e #136 a #144). O motor, o som, os parâmetros e as telas não mudam.
- **CPU:** o cenário mais pesado gasta o mesmo que na 0.38.2, com o REALISMO desligado e no Cheio.
- **Código:** saiu uma variável vazia da BOUTIQUE, e a explicação do PANIC no motor voltou para o lugar dela.
- **Documentos:** `docs/arquitetura-audio.md` mostra onde entra a curva de força do teclado (0.39.0).
- **Regra nova, combinada com o Kalvin em 23/12:** a manutenção apaga os ramos que já entraram no main e junta o próprio PR sem pedir, com os testes passados e o som igual (`docs/manutencao.md`).

## Sem versão nova (24/12/2026, PR #144): repetição e cauda curta certas no ensaio de efeitos
- Medido de novo com as gravações do PC: o `kv-golden ensaio efeito` ainda via uma repetição de 10 ms no tremolo e no compressor do Rhodes, e por isso não media o tremolo; um reverb de 0,3 s ficava sem cauda.
- **Agora:** repetição só conta a partir de 20 ms e se o som sobe de novo; a cauda é conferida 0,15 s depois, e não 0,3 s. O tremolo do Rhodes aparece com 6,1 dB a 0,80 Hz.
- **Teste novo:** reverb de 0,35 s. Os 35 efeitos do KV continuam passando.
- O motor, o som e os parâmetros não mudam.

## Sem versão nova (23/12/2026, PR #143): medida de modulação sem engano em som que cai
- Na primeira rodada no PC (Royal, Rhodes, Clavinet e CP, e 17 efeitos no Rhodes), o `kv-golden ensaio efeito` via um balanço de 0,18 Hz até em equalizador e amplificador, e não via o tremolo num elétrico que demora a calar.
- **Causa:** a nota caindo até o silêncio contava como balanço, e a soltura do elétrico contava como cauda de reverb. Agora o silêncio não entra na conta, o balanço precisa de duas voltas e meia na gravação e a cauda precisa continuar depois que o som seco calou.
- **Teste novo:** um elétrico de mentira com equalizador (nenhum balanço) e com tremolo (0,8 Hz achado). Os 35 efeitos do KV continuam passando.
- O motor, o som e os parâmetros não mudam.

## 0.39.0 (23/12/2026, PR #139): curva de força para cada teclado
- Pedido do Kalvin (23/12): ver na internet a curva de força dos teclados e deixar o usuário escolher a do teclado dele nas configurações, com uma opção padrão.
- **SETTINGS > SEU TECLADO:** a marca e o modelo, 48 teclados de 13 marcas, mais "Outro" para quem não achar o seu (sai forte demais ou fraco demais). Ao lado aparece no que viram três forças.
- **Padrao** (como nasce): a força passa como o teclado manda, igual a antes. O som não muda para quem não escolher nada.
- A curva entra uma vez só, na chegada da nota, e vale para todos os sons. A escolha fica no `settings.json`: vale para todos os programas e não vai dentro deles.
- **Origem das curvas:** medidas por usuários do Pianoteq e publicadas pela Modartt ([docs/curvas-de-forca.md](docs/curvas-de-forca.md)). São um ponto de partida. Para o Casio PX-330 não há curva publicada: usa a do PX-130 e do PX-200, que muda no máximo 5 pontos de força.
- **Conferido** no KVStage compilado para Linux: tocando no teclado da tela, a força que chega ao motor é a da curva, e o Padrao a deixa como veio.
- **Teste:** o `tools/qa/testar-teclado.js` confere as 50 curvas (mais força nunca toca mais fraco, nenhuma nota some, o máximo chega a 127), as duas listas e a volta da escolha ao abrir.
- O motor e os parâmetros não mudam. **Precisa exportar o `.exe`**; o nó continua o mesmo.

## Sem versão nova (23/12/2026, PR #140): testes programados para qualquer som
- Pedido do Kalvin (23/12): testes programados para saber como o motor de som funciona, que sirvam para comparar com qualquer outro instrumento.
- **`kv-golden ensaio`:** toca sempre a mesma sequência de notas, forças e pedais e mede volume por força, faixa de teclas, soltura tecla a tecla, os três pedais e o meio pedal, nota repetida, ataque, queda, timbre e afinação. Cada teste sai APROVADO, OUVIR ou REPROVADO.
- **Fora do motor também:** a sequência sai em MIDI, e o mesmo medidor lê a gravação de um VST ou de um teclado e compara com o KV, numa página com gráficos.
- **Efeitos e IRs:** `ensaio efeitos` toca o mesmo som sem e com cada um dos 35 efeitos do KV e mede volume, equalização, cauda, repetições, modulação, compressão e largura; `ensaio efeito` faz o mesmo com gravações de fora, e `ensaio ir` mede arquivos de IR. Os efeitos do KV passaram todos.
- **Medido nos 33 motores:** no CP-70 e no CP-80 as teclas do Fá 6 para cima continuam soando depois de soltar (no Wurlitzer, o Dó 7), e o piano de amostras não tem sostenuto nem una corda. Viraram as tarefas 146 e 147; nada disso foi mudado aqui.
- O motor, o som e os parâmetros não mudam.

## 0.38.5 (23/12/2026, PR #141): nada do STAGE por cima das janelas
- Pedido do Kalvin (23/12), com foto da luz do PNO A por cima do SETTINGS: revisar todos os painéis e as sobreposições.
- **Causa geral:** ao montar a tela, o HISE esquecia quais painéis ficam sempre na frente (`setZLevel`). Valia então a ordem do projeto salvo, e nela toda peça criada depois vai para a frente de tudo. Por isso o defeito voltava a cada peça nova.
- **Correção no HISE** (`build/Corrigir-HISE.ps1`, em dois arquivos do `hise410`): a ordem pedida pelos scripts é aplicada quando a tela é montada. As quatro listas das telas pretas também passaram a pedir a frente.
- **Não eram só as luzes:** as áreas de clique do STAGE também ficavam por cima, invisíveis. No SETTINGS, o botão "<" dos PROGRAMAS NORD trocava o ACENTO do arpejo do synth que estava atrás; no EDITAR do piano, dois knobs do AMP abriam outra coisa.
- **Luzes dos faders:** a que tem uma janela por cima (EDITAR, SETTINGS ou BOUTIQUE) sai da tela, pela posição dela, e volta quando a janela fecha.
- **Revisão:** 101 janelas e abas abertas no KVStage compilado para Linux, com todas as peças do STAGE pintadas de rosa. Antes, o rosa aparecia em todas as páginas do EDITAR e no SETTINGS; agora, em nenhuma.
- **Teste novo, em todo PR:** `tools/qa/testar-sobreposicao.js` abre 29 telas com tudo tocando, supõe a pior ordem possível e acusa qualquer peça que possa ficar por cima.
- O motor, o som e os parâmetros não mudam. **Precisa exportar o `.exe`** (a primeira exportação demora mais, porque recompila o HISE); o nó continua o mesmo.

## Sem versão nova (23/12/2026, PR #136): som mudo ao trocar de piano conferido
- A tarefa 133 (correção da 0.36.2, PR #125) está feita. O motor, o som, os parâmetros e as telas não mudam.
- **Na nuvem:** com o KVStage completo e a 0.37.1, 24 trocas de piano pela tela com notas presas, sem erro do motor e sem o som parar. O STORE gravou A03 e A04, e os dois voltaram com o piano certo depois de fechar e abrir.
- **No PC:** cerca de 300 trocas de programa com nota soando, direto no motor, sem queda nem erro.
- A tarefa 134 continua aberta: falta importar de novo a pasta NORD.

## Sem versão nova (23/12/2026, PR #138): menos calor com o KV Stage aberto
- Pedido do Kalvin (23/12): "Como podemos melhorar o calor".
- **Limite de velocidade:** com o KV Stage aberto, o otimizador limita o processador do notebook a 2,4 GHz, e tira o limite quando ele fecha. Sem limite, o processador dispara, chega a 94 °C e perde velocidade sozinho.
- **Medido no PC (0.38.3, i7-8550U), no ritmo de tocar o cenário mais pesado, 2,5 minutos cada, duas rodadas:** de 85,7 para 72,7 °C e de 84,1 para 67,8 °C em média; pico de 94 para 82 a 88 °C. O uso do processador ficou igual (31% a 32%). Em 2,0 GHz esfria só mais 3 °C e o pior bloco chega a 93,5%: por isso ficou em 2,4.
- Refrigeração "Ativa" já estava ligada no plano dele. O estado mínimo de 5%, sozinho, não baixou o calor.
- Vale sozinho só em notebook com processador de até 2,4 GHz de fábrica. `Otimizar-Windows.ps1 -Limite 2800` troca o valor e `-Limite 0` desliga. O SETTINGS mostra o limite na linha ENERGIA.
- `build/Medir-Calor.ps1` (novo): repete a comparação numa cópia do plano de energia e volta tudo no fim.
- **Teste:** o `tools/qa/testar-otimizar.ps1` confere que o limite entra, aparece na lista e sai ao fechar.
- Só mudam scripts do PC: não precisa de `.exe` nem de nó novos.

## 0.38.4 (23/12/2026, PR #137): cada tela aparece inteira ao trocar
- Pedido do Kalvin (23/12): ao trocar de tela, pedaços da anterior ficavam um instante e depois saíam. As trocas foram gravadas a 60 quadros por segundo no KVStage compilado para Linux, antes e depois.
- **Causa:** o HISE mudava os botões e textos numa batida do relógio e o desenho de cada painel chegava em outra. Entre as duas aparecia uma mistura das duas telas.
- **Correção no HISE** (`build/Corrigir-HISE.ps1`, mais seis arquivos do `hise410`): a tela espera os scripts terminarem (no máximo 0,15 s) e mostra tudo de uma vez.
- **BOUTIQUE:** o visor ao vivo da aba anterior sai junto com ela (ficava até 0,45 s por cima da nova). O STAGE atrás dela não é mais desenhado, e o número da CPU tem um painel só dele: antes a página inteira era redesenhada a cada mudança.
- **EDITAR:** só redesenha quando algum valor muda (eram 4 vezes por segundo, sempre, até com a BOUTIQUE por cima).
- **Medido (antes e depois):** voltar do MASTER, resto de 15% da tela por 0,35 s, agora sem resto; abrir a BOUTIQUE, 0,17 s e agora 0,08 s; aba SYNTH SOM, resto por 0,45 s, agora sem resto. Parado, sem tocar, desenhar o EDITAR gastava 25,7% de um núcleo e agora gasta 1%; a BOUTIQUE, 72% e agora 24%.
- **Teste:** o `testar-aovivo.js` confere que nenhum visor da aba anterior fica por cima.
- O motor, o som e os parâmetros não mudam. **Precisa exportar o `.exe`** (a primeira exportação demora mais, porque recompila o HISE); o nó continua o mesmo.

## Sem versão nova (23/12/2026, PR #132): o otimizador não perde mais o plano de energia
- Achados no PC, no primeiro uso da 0.37.0. Abrir, otimizar, pausar a tarefa e voltar ao fechar funcionaram.
- **Plano de energia esquecido:** otimizar de novo logo depois de fechar o KV Stage podia apagar a anotação do plano original. Agora um espera o outro, e só desfaz quem otimizou por último.
- **Planos repetidos:** nos notebooks em que o Windows esconde o "Alto desempenho", cada rodada podia criar outro plano. Agora existe um só, chamado "KV Stage". Os que já foram criados continuam lá.
- **Plano de palco:** se já estiver ligado um plano "Palco - ...", o otimizador fica nele em vez de trocar pelo Alto desempenho.
- **Teste:** os três casos entraram no `tools/qa/testar-otimizar.ps1`.
- **Medido no PC (0.37.0 build 349):** 11 OK, 1 ATENÇÃO (calor), 0 FALHOU; cenário mais pesado com 32,2% do bloco. Com o KV Stage aberto e sem tocar, 80 °C de média em 3 minutos e 0,8% de CPU.
- Só mudam scripts do PC: não precisa de `.exe` nem de nó novos.

## Sem versão nova (23/12/2026, PR #133): manutenção, quinta rodada
- Rodada automática depois de 9 PRs juntados (#123 a #131). O motor, o som, os parâmetros e as telas não mudam.
- **CPU:** o cenário mais pesado gasta o mesmo que na 0.36.0, com o REALISMO desligado e no Cheio.
- **Sobras:** nenhum arquivo repetido, gerado ou sem uso.
- **Documentos:** o README dizia 894 parâmetros e são 1435. `docs/arquitetura-audio.md` explica o que o motor faz depois de um erro e na troca de piano (0.36.2), e `docs/limites-conhecidos.md` traz o que falta no SFZ (0.38.0).

## 0.38.3 (23/12/2026, PR #134): PROGRAM 1 no primeiro clique e tela principal certa
- A troca de programas foi conferida na janela do `KVStage.exe` 0.37.0 no PC: 9 programas dos bancos N trocaram piano, timbres, órgão, efeitos e nome, e H09 e H10, gravados com o STORE, reabriram com o piano certo. Três defeitos de tela apareceram no teste:
- **PROGRAM 1:** o botão nascia apertado, e o primeiro clique nele depois de abrir o KV Stage não fazia nada.
- **Tela principal:** mostrava o nome do piano, do synth ou do órgão mesmo com a seção desligada (só olhava as camadas). Agora mostra "– – –", e muda na hora ao ligar e desligar a seção.
- **BOUTIQUE:** as luzes dos faders do STAGE apareciam paradas por cima da página. A 0.38.2 resolvia as do PIANO e do SYNTH; as do ORGAN continuavam.
- **Teste:** o `testar-programas.js` e o `testar-aovivo.js` conferem os três casos.
- O motor, o som e os parâmetros não mudam. **Precisa exportar o `.exe`; o nó continua o mesmo.**

## 0.38.2 (23/12/2026, PR #131): revisão de todas as telas e botões
- Pedido do Kalvin (23/12): "revisar todas telas pra achar defeitos e botões". As 129 telas e estados do teste foram abertas no KVStage compilado para Linux, e os botões e knobs de cada tipo de tela foram clicados com o mouse de verdade.
- **Listas das telas pretas (STAGE):** clicar no meio de uma frase abria uma busca com "undefined" e "nada encontrado", em vez da lista de bancos, pianos, sons e motores. O teclado também não buscava. O HISE lia uma variável da raiz com o mesmo nome (`k`) no lugar da tecla. Agora a lista abre no item atual, e digitar busca.
- **Camadas SYN B, SYN C e ORGAN B ao abrir o programa:** vinham com valores trocados (CORTE em 0 Hz, LFO em 0 Hz, modelo do órgão vazio), herdados do estado antigo guardado dentro do projeto. Camada com valor fora da faixa volta inteira para o som de fábrica. Programas gravados certos não mudam.
- **EDITAR do CP-70 e do CP-80:** IR DO CORPO caía em cima de AMP / MICROFONE.
- **EDITAR aberto:** as luzes dos faders do STAGE apareciam por cima da página.
- **SETTINGS:** os botões eram quase da cor do fundo; agora são cinza, com contorno. O aviso de pasta NORD não encontrada cabe inteiro, em duas linhas.
- **Números com casas demais** (como "RATE 33.8544%") no resumo dos efeitos do EDITAR: arredondados.
- **BOUTIQUE:** o botão EUCLIDES do arpejo mostra a conta certa, e três textos que deviam ficar à esquerda ou à direita saíam centralizados.
- **Teste:** o `tools/qa/analisar-scripts.js` acusa as armadilhas que causaram isso e que o `.exe` esconde: nome igual ao de uma variável da raiz, `inline function` chamada no meio dos próprios argumentos e alinhamento que o HISE não conhece. O simulador arredonda como o HISE, e o `testar-aovivo.js` confere as luzes com o EDITAR aberto.
- O motor e os parâmetros não mudam. **Precisa exportar o `.exe`; o nó continua o mesmo.**

## 0.38.1 (23/12/2026, PR #129): BOUTIQUE com as fileiras no lugar
- **Defeito:** no `.exe`, as páginas da BOUTIQUE com mais de uma fileira de blocos desenhavam todas na mesma altura. Na aba PIANO, CORPO, IMAGEM e CALOR tapavam SECAO, TOQUE E ACUSTICA e SOLTURA, que não dava para ver nem usar.
- **Causa:** a função que desenha as fileiras mudava o próprio parâmetro (`y += h + 10`). No HISE, parâmetro de `inline function` é só leitura: dentro do HISE isso dá erro, e no `.exe` a conta é ignorada sem aviso. Agora a altura fica numa variável local. O arrastar dos knobs da BOUTIQUE tinha o mesmo uso e foi corrigido junto.
- **Teste:** `tools/qa/analisar-scripts.js` acusa qualquer `inline function` que mude um parâmetro. O simulador não via o defeito, porque o JavaScript comum aceita essa conta.
- **Conferido** com o KVStage compilado para Linux: a falha aparece com os scripts da 0.37.0 e some com estes, nas 7 abas da BOUTIQUE.
- O motor, o som e os parâmetros não mudam. **Precisa exportar o `.exe`; o nó continua o mesmo.**

## 0.38.0 (23/12/2026, PR #130): SFZ mais completo e plano mestre revisto
- Pedido do Kalvin ("Os dois"): os dois itens que sobraram do roteiro 0.34.0, o SFZ mais completo e o `docs/plano-mestre-status.md` atualizado.
- **SFZ (e Decent Sampler) no piano de amostras**, além de tecla, força, loop, soltura e pedal:
  - **round robin:** `seq_length` / `seq_position` (as gravações da mesma camada se revezam a cada vez que a tecla toca) e `lorand` / `hirand` (sorteio). Vale também para o som de soltar a tecla. Sem esses opcodes, continua uma gravação por camada;
  - **envelope:** `ampeg_attack` (subida do volume) e `ampeg_release` (soltura do arquivo no lugar da de piano; o RELEASE do EDITAR continua valendo por cima);
  - `pan`, `offset` (começa adiante na amostra), `loop_mode=one_shot` (toca até o fim mesmo soltando a tecla) e `pitch_keytrack` (0 = a mesma altura em todas as teclas);
  - `key=` numa região agora vale por `lokey`, `hikey` e `pitch_keycenter` também quando o grupo tem outra faixa;
  - no Decent Sampler: `seqPosition`, `seqLength`, `attack`, `release`, `pan` e `start`.
- Ficaram de fora: filtro por região (`fil_type`, `cutoff`), `group` / `off_by` (uma amostra cortando a outra, para baterias), curvas de força do arquivo e leitura do disco aos poucos (tudo continua carregado na memória).
- **Os sons de antes não mudam:** as 1881 assinaturas do `kv-golden hashes` são as mesmas, bit a bit (o banco de teste não usa os opcodes novos). Os parâmetros não mudam (1435), então **não precisa recompilar o nó do HISE**; basta o `Atualizar-KV.ps1` trazer a `kv_nord.dll` nova.
- Testes novos: `sfz_round_robin_envelope_pan` (as três gravações na ordem e de volta à primeira, o sorteio, a subida, a soltura longa, o `one_shot`, o pan, o `pitch_keytrack` e o `offset`) e `decent_sampler_round_robin_e_envelope`.
- **Plano mestre:** `docs/plano-mestre-status.md` revisto contra a 0.37.0 e esta versão: o que entrou de cada item entre a 0.13.0 e a 0.37.0, os números de hoje e o que ainda espera o Kalvin (ouvir a Fase 1 no PC, medir o SIMD, escolher o que sai do cinza na BOUTIQUE).
- Falta abrir um SFZ com round robin no PC e ouvir.

## 0.37.0 (23/12/2026, PR #128): abre nas configurações e deixa o PC pronto para tocar
- Pedidos do Kalvin (23/12): "um comando quando abrir o kv-stage otimiza tudo" e "já abre a página de configurações [...] e o programa analisa o que está sendo pesado ou não".
- **Abre no SETTINGS:** placa de áudio, MIDI e biblioteca ficam à mão antes de tocar. FECHAR vai para o STAGE. O botão ABRIR NESTA TELA desliga isso.
- **Bloco OTIMIZAR O PC, no SETTINGS:** uma linha para energia, carregador, calor, navegador, antivírus, Windows Update, tarefas automáticas e outros programas, cada uma com o peso (LEVE, ATENCAO ou PESADO) e o que fazer. VER DE NOVO só mede.
- **OTIMIZAR AO ABRIR (nasce ligado) e OTIMIZAR AGORA:** plano de energia "Alto desempenho", USB sem economia, KV Stage com prioridade alta e tarefas escolhidas em pausa. Não precisa de administrador.
- **Volta sozinho:** quando o KV Stage fecha, o Windows fica como estava. Se o PC desligar no meio, volta no próximo início.
- `build/Otimizar-Windows.ps1`: `-Pausar nome` guarda a tarefa agendada que fica em pausa enquanto o KV Stage está aberto; `-Antivirus ignorar` faz o antivírus do Windows deixar de olhar só a pasta do KV (pede administrador uma vez; `-Antivirus normal` desfaz). Aberto pelo script, o KV Stage também desfaz tudo ao fechar: antes o plano de energia ficava ligado até o `-Desfazer`.
- `build/Analisar-PC.ps1` (novo): a mesma lista no PowerShell, sem mudar nada.
- **Testes:** `tools/qa/testar-abertura.js` (tela) e `tools/qa/testar-otimizar.ps1` (num Windows de verdade), em todo PR.
- **Medido no PC em 23/12 (9:46), com o navegador e o KV Stage fechados:** 11 OK, 1 ATENÇÃO, 0 FALHOU; o cenário mais pesado usa 31,4% do bloco. O calor de 90 a 94 °C vem do próprio teste. Com o PC sem uso, uma tarefa automática que roda a cada minuto levava o processador a 94 °C; com ela em pausa, o pico de cada minuto sumiu (média de 63 para 57 °C, 3 minutos de cada jeito, uma rodada).
- O motor, o som e os parâmetros não mudam. **Precisa exportar o `.exe`; o nó continua o mesmo.**

## Sem versão nova (22/12/2026, PR #122): manutenção, quarta rodada
- Rodada automática depois de 12 PRs juntados (#102, #105, #111 e #113 a #121). O motor, o som, os parâmetros e as telas não mudam.
- **Sobras:** saiu a pasta `telas/` da raiz, com 54 imagens (18 MB) que o teste das telas grava. Ela entrou por engano no PR #116. O teste refaz as imagens quando roda, e o Git passa a ignorar a pasta.
- **CPU:** o cenário mais pesado gasta o mesmo que na 0.32.3, com o REALISMO desligado e no Cheio.
- **Documentos:** `docs/arquitetura-audio.md` mostra onde entram o MONO e o GRAVE MONO.

## 0.36.3 (22/12/2026, PR #126): trocar de programa troca também o piano
- Relato do Kalvin: "o painel principal não puxa os presets e não programa o KV de forma automática na troca do preset ou timbres". Os presets não apareciam porque nunca tinham sido gravados no disco (corrigido na 0.36.2). Ao abrir um programa havia mais este defeito.
- **O piano do programa se perdia:** o caminho do piano da camada A ia num campo de texto, e o HISE devolve esse tipo de campo como zero. O motor continuava com o piano anterior e a tela mostrava o nome errado. Agora o caminho vai junto com os nomes das camadas e volta certo.
- **Programas da lista sem arquivo:** um programa Nord que aparece nos bancos N, mas ficou sem arquivo na importação antiga, abre direto do catálogo da pasta. **Não é preciso importar de novo para tocar os bancos N.**
- **Troca mais rápida:** piano e amostras que já estão abertos não são lidos de novo do disco.
- **Camadas do programa anterior:** a camada B do piano fica desligada quando o piano dela não está na pasta. Programas de pacotes que só trazem a lista de timbres ligam só a camada A, sem herdar as camadas do anterior.
- **Piano fora da pasta NORD:** a tela mostra o nome dele e "fora da pasta NORD".
- **Teste:** o `tools/qa/testar-programas.js` abre os programas e confere piano, amostras e nome na tela. O simulador passou a devolver os valores como o HISE. Com o catálogo do Kalvin, 134 dos 936 programas foram conferidos (um a cada sete): antes 97 abriam com o piano errado, agora nenhum.
- O motor e os parâmetros não mudam. **Precisa exportar o `.exe`.**

## 0.36.2 (22/12/2026, PR #125): o som não some mais ao trocar de piano, e os programas importados são gravados
- Relato do Kalvin: "importei tudo que esta pasta nord e ficou mudo". Eram dois defeitos.
- **Motor mudo:** trocar de piano duas vezes com uma nota ainda soando fazia a nota antiga ser lida no piano novo. Se ele tivesse menos gravações, o motor dava 3 erros seguidos e se calava até o programa ser reaberto. Agora a nota antiga some em uns 30 ms e só então o piano novo entra. Vale também para a camada B.
- **Motor que se recupera:** se um erro repetido acontecer de novo, por qualquer motivo, o motor corta as notas e tenta voltar a cada segundo, em vez de ficar mudo. O `diag.txt` passa a dizer qual foi o erro.
- **Tecla sem gravação:** uma tecla que no arquivo só tem o som de soltar fica muda, sem erro.
- **Programas que não eram gravados:** o IMPORTAR TUDO, o STORE e o SAVE PROG diziam que gravaram, mas no `.exe` o arquivo não ia para a pasta de programas. Agora cada um é gravado na hora, no lugar certo, e a tela avisa se não gravou. **Os programas gravados antes pelo `.exe` se perderam: é preciso importar a pasta de novo.**
- **Teste:** `tools/qa/testar-programas.js` importa, grava e abre programas em todo PR. Com o catálogo real do Kalvin, os 936 foram gravados, cada um com as suas seções.
- O som só é diferente nas trocas em que antes dava erro. Nenhum parâmetro novo. **Precisa da `kv_nord.dll` nova e de exportar o `.exe`; o nó continua o mesmo.**

## Sem versão nova (22/12/2026, PR #123): o comando único não acusa mais pendência falsa
- O `build/Atualizar-Tudo.ps1` foi até o fim no PC pela primeira vez (21:29): nó e `KVStage.exe` da 0.36.0, 10 OK e 0 falhou em 15 minutos. Mas terminou em amarelo, porque o GitHub publicou outro motor enquanto ele trabalhava.
- Agora a conferência do fim compara com o que entrou naquela rodada. O que saiu depois aparece só como aviso e entra na próxima.
- O motor, o som, os parâmetros e as telas não mudam.

## 0.36.1 (22/12/2026, PR #124): falhas de desenho das telas
- Achadas pelo Kalvin no primeiro `.exe` da 0.36.0, em duas capturas de tela.
- **Botões cortados no EDITAR:** nas 9 páginas aparecia só o quarto de cima de cada botão giratório. O HISE desenha a imagem no tamanho fixo dela, sem olhar o espaço do botão: 74 pontos num espaço de 46 a 64. Agora a imagem acompanha o tamanho.
- **Maximizar e restaurar:** maximizada, a tela ficava no canto esquerdo com o resto preto; ao restaurar, ela saía cortada. Agora a tela cresce até caber na janela, fica no centro e volta inteira. O painel do STAGE tem proporção fixa, então sobra uma faixa preta de cada lado na tela larga. A correção é no código do HISE (`build/Corrigir-HISE.ps1`) e entra no `.exe` ao exportar.
- **Botões de texto apagados:** EDITAR, o rodapé do EDITAR e os botões do SETTINGS usavam o desenho padrão do HISE, com a letra quase transparente. Agora são pretos com letra branca, e as chaves do SETTINGS ficam verdes quando ligadas.
- **Testes:** o simulador desenhava a imagem já no tamanho certo e por isso escondia o erro. Agora imita o HISE, e o `testar-telas.js` falha se um botão sair cortado. Novo `tools/qa/testar-corrigir-hise.ps1`: confere que as correções entram no HISE 4.1.0 e se desfazem.
- Conferido na nuvem com o KVStage de verdade compilado para Linux; falta ver no Windows.
- O motor, o som e os parâmetros não mudam. **Precisa exportar o `.exe`;** o nó do HISE não precisa ser recompilado.

## Sem versão nova (22/12/2026, PR #119): teste do PC mais preciso, com calor e ventoinha
- Pedidos do Kalvin: dados mais concretos no teste, e medir o calor e a velocidade da ventoinha.
- **Calor e velocidade:** o `build/Testar-KV.ps1` anota a temperatura a cada 2 segundos e a velocidade real do processador em cada cenário. Avisa quando o PC esquenta a ponto de ficar mais lento e separa o que subiu pelo calor do que subiu pelo programa.
- **Ventoinha:** o Windows não mostra a deste notebook. O teste lê a do HWiNFO64 ou do LibreHardwareMonitor, se um deles estiver aberto e mostrar.
- **`kv-bench simd` refeito:** mede em voltas alternadas, descarta interrupções, repete até firmar e diz a margem de cada linha. Repetido 3 vezes na nuvem, o ganho mudou no máximo 1 ponto (antes, 5,2). O `Testar-KV.ps1` roda a parte "tudo ligado" e guarda `simd.txt` e `simd.csv`.
- **SIMD medido no PC de palco:** 12 notas gastam de 29% a 79% menos conforme o motor. Com o navegador fechado, tudo ligado na MÁXIMA caiu de 58,8% (0.29.0) para 31,1% (0.34.2). Tabelas em `docs/simd-vozes.md`.
- **Testes:** `tools/qa/testar-sensores.ps1` roda o `Testar-KV.ps1` inteiro no Windows do GitHub, com programas e temperaturas de mentira, em todo PR.
- O motor, o som, os parâmetros e as telas não mudam.

## Sem versão nova (22/12/2026, PR #121): o comando único completa o projeto do HISE
- Na primeira rodada no PC o `build/Atualizar-Tudo.ps1` atualizou e compilou o nó, mas o HISE recusou gerar o `.exe`: "Missing parameter: OutputBoost". O projeto salvo no PC não tinha os parâmetros novos do motor. À mão, isso se resolve salvando, fechando e abrindo o HISE.
- Agora o comando põe no projeto os parâmetros que faltam, com o valor padrão do motor, sem mudar os que já existem, e guarda o projeto de antes no backup. O teste imita essa recusa do HISE.
- O motor, o som, os parâmetros e as telas não mudam.

## Sem versão nova (22/12/2026, PR #118): alertas de segurança do GitHub
- Pedido do Kalvin: analisar os alertas do code scanning. Eram 8, todos alarme falso; o motivo de cada um está em `docs/qa.md`.
- Sete vinham do nome `salt` no sorteio que dá a cada tecla dos pianos elétricos e do CP-70/CP-80 a sua pequena diferença. O nome mudou, a conta é a mesma.
- Um vinha de um teste que usava o motor sem conferir se ele abriu. Agora confere.
- O som, os parâmetros e as telas não mudam. Não precisa atualizar o PC.

## Sem versão nova (22/12/2026, PR #120): um comando só para atualizar, compilar, testar e conferir o PC
- Pedido do Kalvin: "um comando só faz tudo". O `build/Atualizar-Tudo.ps1` atualiza o repositório, o motor, os scripts e as ferramentas, compila o nó e gera o `KVStage.exe` pelo HISE sem abrir a janela dele, abre o programa para ver se o motor carrega, otimiza o Windows, testa som e CPU e confere tudo no fim. Ele pula o que já está em dia e, se algo falha, continua de onde parou.
- **O que falta:** com `-SoVer` ele só mostra o que está em dia e o que ficou pendente, sem mudar nada.
- **Imagens do painel:** o atualizador não copiava `hise/Images`, então os botões corrigidos na 0.35.0 não chegavam ao PC. Agora copia, com backup.
- **Dll da versão certa:** logo depois de uma junção o GitHub leva de 25 a 40 minutos para gerar a `kv_nord.dll`. O atualizador instalava os scripts novos com a dll velha; agora espera, sem trocar nada enquanto isso.
- **Teste:** `tools/qa/testar-atualizar-tudo.ps1` roda o comando inteiro num Windows do GitHub, com um HISE de mentira, em todo PR. Falta provar no PC, com o HISE de verdade.
- **Backup:** duas atualizações no mesmo minuto usavam a mesma pasta de backup e a segunda parava. Agora cada uma tem a sua.
- O motor, o som, os parâmetros e as telas não mudam.

## 0.36.0 (22/12/2026, PR #117): MONO e GRAVE MONO no master
- Pedido do Kalvin ("Começar pelo mono"), primeiro item do roteiro 0.34.0 que ainda faltava.
- **MONO:** junta esquerdo e direito no fim de tudo, para PA ou mesa que só pega um cabo. O efeito estéreo (chorus, Leslie, reverb) vira um som só, sem sumir nada.
- **GRAVE MONO:** deixa no centro só o grave abaixo da frequência escolhida (40 a 300 Hz, 0 = desligado), com o agudo ainda aberto. Corte de 24 dB por oitava (Linkwitz-Riley).
- Onde fica: EDITAR > MASTER, bloco MONO, e BOUTIQUE > AMP · MASTER, bloco MONO. Os dois nascem desligados e ligam ou desligam tocando sem estalo (rampa de uns 10 ms). Como dependem do PA e não do som, valem para todos os programas e voltam ao abrir o KV (ficam no `settings.json`, como o VOLUME DA SAIDA).
- **O som não muda** com os dois desligados: as 1876 assinaturas do `kv-golden hashes` são as mesmas, bit a bit; 5 cenários novos (`master_mono`, `master_grave_mono` e `troca_master_mono_troca` nos três modos).
- **CPU:** cerca de 0,03% de um núcleo ligado e nada desligado (medido na nuvem, 48 kHz, bloco 480).
- **2 parâmetros novos no fim da tabela (agora 1435)**; tabela congelada em `compat/tabela-0.36.0.txt`. **Precisa recompilar o nó do HISE e exportar o `.exe`.**

## 0.35.0 (22/12/2026, PR #116): luzes do STAGE e visores da BOUTIQUE ao vivo
- Pedido do Kalvin, com esboço aprovado: as luzes ao lado dos faders eram só pintura e os visores eram calculados dos ajustes. Agora o motor manda o som para a tela.
- **STAGE:** uma coluna verde por fader, que cresce com o volume da camada, com uma barrinha laranja na ponta que guarda o ponto mais alto e desce atrasada. Com a camada ou o motor desligado, ela cai devagar até o final.
- **BOUTIQUE:** a forma de onda é a do som que está tocando; a curva do filtro anda com o envelope, o LFO e o teclado, com o espectro atrás; um ponto percorre os envelopes e o LFO; o ESPECTRO é medido; os quadros de nível, que eram cinza, mostram piano, synth, órgão e master com o pico em laranja e um osciloscópio. Sem som, volta o desenho calculado.
- **Só a tela aberta anima:** com a BOUTIQUE aberta as luzes do STAGE param, e o contrário. O MODO PALCO desliga tudo. Sons e funções seguem iguais nas duas.
- Continuam parados: operadores do FM, tabela de formas, drawbars, curva de toque e faixas do teclado. Nas camadas em FM-X, o ponto do envelope e o do filtro não aparecem.
- **Botões:** a borda direita dos faders saía cortada; a sombra de uma posição vazava para a seguinte (sombra solta no alto do SYN D e risco escuro em cima dos botões apertados); a sombra dos knobs girava junto com eles. As 12 tiras de imagem foram refeitas e `tools/qa/sombras.py` confere todas em todo PR.
- **CPU do motor:** com a animação ligada, 0,15 a 0,2 ponto de um núcleo a mais (medido na nuvem). Desenhar a tela só dá para medir no PC.
- **O som não muda** e nenhum parâmetro novo entra nos programas: o "Visores" existe só no nó do HISE. Novo teste `tools/qa/testar-aovivo.js`. **Precisa recompilar o nó do HISE e exportar o `.exe`.** Com o nó antigo, as telas ficam como antes.

## 0.34.2 (22/12/2026, PR #115): kv-golden com o melhor das outras ferramentas, e bend e pedal que ficavam presos
- Pedido do Kalvin: "pega o que tem de melhor de cada ferramenta de análise e vamos colocar dentro do KV Gold". O que cada comando faz está em `docs/testes-audio.md`.
- **Bend, roda e pedal presos (erro antigo, corrigido):** ao abrir um programa com ACEITAR BEND ou ACEITAR SUSTAIN desligado enquanto o bend estava puxado ou o pedal pisado, a afinação ficava torta ou as notas não paravam. O gesto de soltar era ignorado. Agora o motor solta sozinho. O aftertouch tinha o mesmo problema.
- **`kv-golden sujeira`:** abre cada cenário num motor que já tocou de tudo e compara com um motor novo: nota presa, volume e timbre. Mostra só o que causa a diferença. Foi ele que achou o erro acima.
- **`kv-golden analisar`:** volume percebido (LUFS), pico entre as amostras, estéreo, perda em mono, nível parado, corte no teto e estalos. Com duas pastas, sai com erro se apareceu um defeito que não havia.
- **`kv-golden pagina`:** uma página para ouvir antes, depois e só a diferença, com a forma da onda e o espectrograma.
- **`kv-golden midi`:** toca um arquivo MIDI em qualquer cenário e grava um WAV. **`kv-golden compare a b -100`:** falha se a diferença passar do limite.
- O som não muda: todas as assinaturas do `kv-golden hashes` são as mesmas. Só a `kv_nord.dll` muda, sem parâmetro novo.

## 0.34.1 (22/12/2026, PR #113): todos os botões e telas testados e corrigidos
- Pedido do Kalvin: testar todos os botões de todas as telas (STAGE e BOUTIQUE), ver se está tudo bem espaçado e corrigir o que não funciona. Um teste novo clica em cada botão, knob, seletor, lista e visor de 129 telas (STAGE, EDITAR, SETTINGS e BOUTIQUE, com o editor de arpejo da 0.34.0): 8.535 ações, nenhuma com defeito depois das correções. Ele roda em todo PR.
- **Duplo clique:** nas listas pulava um passo a mais ou abria a coisa errada; na BOUTIQUE, o duplo clique que volta o knob ao padrão, o do canto da janela e o do arpejo não funcionavam no HISE.
- **O STAGE mostra o que está valendo:** depois de abrir um programa Nord ou de mexer na BOUTIQUE ou no EDITAR, os botões (ROTARY, por exemplo), os knobs e os visores do STAGE ficavam com o valor antigo.
- **Piano na camada B:** a tela mostra a categoria e a posição na lista, e escolher um piano na A e outro na B em seguida não perde mais o primeiro.
- **Modelo do piano e do órgão:** a troca pela lista ou pela BOUTIQUE volta os IRs do motor escolhido, como no STAGE, e o DESFAZER devolve tudo junto.
- **BOUTIQUE:** IR DO CORPO, MISTURA CORPO, GRAVE CENTRO e COMP. DINAMICA agora funcionam; os seletores só oferecem vozes, tabelas e IRs que existem; a lista de IRs rola ao arrastar; VARIACAO só aparece nos motores em que muda o som; os ajustes de MIDI ficam guardados ao fechar.
- **AMP:** quando os ajustes não são de nenhum preset, aparece "Ajuste livre" em vez do nome errado, e cada seção tem a sua posição na lista.
- **LEDs:** clicar em cima da luz agora aciona o botão; antes ela acendia ou apagava sozinha, sem mudar nada.
- **Espaço e textos:** luzes, visores e nomes do STAGE afastados (havia texto debaixo de knob e um PAN repetido); o EDITAR cobre as seções de baixo até a borda; o SETTINGS não deixa ver o painel atrás; na BOUTIQUE as fileiras vão até a borda e os visores do AMP ficaram maiores.
- **O som não muda** e a `kv_nord.dll` é igual, fora o número da versão. Nenhum parâmetro novo. **Precisa exportar o `.exe` de novo.** O teste roda num simulador: falta ver no HISE de verdade.

## Sem versão nova (22/12/2026, PR #112): manutenção, terceira rodada
- Rodada automática depois de 9 PRs juntados (#99, #101, #103, #104 e #106 a #110). O motor, o som, os parâmetros e as telas não mudam.
- **Conta de CPU dos PRs:** `tools/qa/cpu.sh` mede também com o REALISMO no Cheio, que é como o programa nasce. Antes, um PR podia deixar o REALISMO mais pesado sem o teste acusar.
- **CPU:** o cenário mais pesado gasta 1,4% mais que na 0.31.0 com o REALISMO desligado e 14% mais com ele no Cheio, custo já esperado da 0.32.0.
- **Correção de números:** as rodadas 1 e 2 contavam também a preparação das wavetables, que oscila. Só com a rotina de áudio, o ganho do SIMD no cenário mais pesado é de 47%, e não 36%. Da 0.19.1 para a 0.29.0 a diferença é de 0,4%: a conclusão da tarefa 91 não muda.
- **Documentos:** a ficha de CPU ganhou os motores com o REALISMO; VETOR e PPG são os que mais pesam com ele (tarefa 125). A trava do main está anotada como ligada.

## 0.34.0 (22/12/2026, PR #114): todos os recursos de arpejo do Nord e dos VSTs
- Pedido do Kalvin: "colocar os parâmetros" do Nord e "todos os recursos referente a arpejador" dos VSTs do mercado. A lista saiu do Nord Stage 4, Omnisphere, Serum 2, Pigments, Cthulhu, Stepic, Avenger, Cream, Spire e Hydrasynth. Tudo em BOUTIQUE > SYNTH · MOVIMENTO > EDITAR PASSOS, um por camada, e vale também no FM-X.
- **Desenho:** até 32 passos (duas páginas) e 12 vagas por camada, gravadas com o programa. A troca de vaga tocando espera o passo, o tempo ou o fim do desenho.
- **Por passo, além do que já havia:** BRILHO (abre ou fecha o filtro), ATRASO, DESLIZE e QUANDO (toca em voltas alternadas, uma volta de cada quatro ou só na primeira). Cada faixa pode ter um tamanho diferente do desenho.
- **ORDEM:** mais 10 (UP/DN +, DN/UP, DN/UP +, TOCADA, DE FORA, DE DENTRO, RND sem repetir, PASSEIA, 2 VEZES, 4 VEZES), também no painel do Stage. Desenho para a frente, para trás, vai e volta, sorteado ou passeando, a partir de qualquer passo.
- **TEMPO:** mais 11 divisões, de 1/1 a 1/64, com ponto e tercina. SUINGUE, DURACAO, ESPALHAR o acorde, HUMANO e RECOMECA (na 1ª tecla, em cada tecla ou seguindo o RELOGIO).
- **NOTAS:** ACORDE POR TECLA com inversões, ESCALA (12) e TOM, SOBE POR VOLTA, VARIAR, FORCA DA TECLA, COMECA NA NOTA e o que fazer quando o desenho pede uma nota que falta no acorde.
- **Mais:** VOLTAS antes de parar, SOME / CRESCE nas repetições, SEGURA E SOMA, FORA DO SEGURA (o EXCLUDE do Nord) e GRUPO (as quatro camadas tocam o arpejo da A, o GROUP do Nord).
- **Ferramentas:** EUCLIDES, GROOVE, DOBRAR, SORTEAR por faixa e TRAVAR, GRAVAR tocando (uma nota ou acorde por passo) e a marca do passo que está soando. A marca é calculada pela tela e some no RELOGIO e nas ordens sorteadas de passo.
- **O som muda** só nos desenhos com CHANCE ou ORDEM RND da 0.33.0: o sorteio do desenho agora é próprio do arpejo, para sair igual nas camadas em GRUPO (`syn_arp_desenho`, `syn_arp_desenho_rnd` e `syn_fmx_arp_desenho`). As outras 1866 assinaturas do `kv-golden hashes` são as mesmas, bit a bit.
- **329 parâmetros novos no fim da tabela (agora 1433)**; tabela congelada em `compat/tabela-0.34.0.txt`. **Precisa recompilar o nó do HISE e exportar o `.exe`.**
- Ficou de fora: ler e gravar o desenho em arquivo MIDI, e trocar de vaga por uma tecla do teclado. Falta tocar no PC.

## 0.33.0 (22/12/2026, PR #111): editor de arpejo em passos, compatível com o Nord
- Pedido do Kalvin: um editor de arpejo no KV, "tem que ser compatível com os teclados" Nord, com recursos a mais.
- **Editor (BOUTIQUE > SYNTH · MOVIMENTO > ARPEJO > EDITAR PASSOS):** grade de 16 passos por camada (A a D). Cada linha é uma nota do acorde, da 1ª (a mais grave) à 8ª, e há mais três: BAIXO (uma oitava abaixo), ACORDE (todas) e PROXIMA (a seguinte pela ORDEM, como no arpejo comum). Puxar a nota para o lado alonga.
- **Ajuste de cada passo:** VOLUME, DURACAO, ALTURA (-24 a +24), REPETIR (1 a 4), CHANCE e LADO. TAMANHO de 1 a 16. Começa de um dos 8 ritmos que já existiam. GIRAR, SORTEAR, LIMPAR, COPIAR e COLAR (também entre camadas), com DESFAZER.
- **Compatível com o arpejo do Nord Stage 4:** RANGE de 0 a 4 oitavas com valores quebrados (o KV vai a 5), ZIGZAG, POLY com inversões, GATE que corta a nota segura com a dureza do RANGE/ENV, acento, nota curta, longa e ligada, lado esquerdo e direito, e 1/2, 1/2T e 1/4T no tempo.
- **Programas `.ns4p`:** o arpejo inteiro passa a ser lido (direção, zigzag, oitavas, tempo, tamanho e os 16 passos) e abre no editor. Antes a direção e as oitavas ficavam neutras. Levantamento em 639 programas: `docs/ns4p-formato.md`.
- **Muda ao usar:** o RITMO e os PASSOS passam a ser de cada camada (B, C e D seguem a A até serem mexidos), carregar um som no synth zera o ritmo daquela camada, e camadas com amostra Nord também arpejam quando o programa pede. Para trazer o arpejo novo, os programas Nord já importados precisam do IMPORTAR TUDO outra vez.
- **O resto não muda:** as 1861 assinaturas antigas do `kv-golden hashes` são as mesmas, bit a bit; CPU do cenário mais pesado +0,1%. 8 cenários novos (`*_arp_desenho*` e `*_arp_nord_*`), iguais com e sem o SIMD.
- **210 parâmetros novos no fim da tabela (agora 1104)**; tabela congelada em `compat/tabela-0.33.0.txt`. **Precisa recompilar o nó do HISE e exportar o `.exe`.**
- Falta conferir ao lado de um Nord: nota curta contra ligada, esquerda contra direita, a velocidade fora do MST CLK e o andamento do programa, que não foi achado no arquivo. Ficam para depois: 32 passos, vagas de padrão, deslize, brilho, gravar tocando e a marca do passo que está soando.

## 0.32.5 (22/12/2026, PR #105): o arpejador funciona no FM-X
- Pedido do Kalvin (tarefa 105). Com o motor FM-X, ligar o arpejador não mudava nada: as notas iam direto para o FM. Agora passam pelo mesmo arpejador dos outros motores, nas camadas A a D: UP, DOWN, UP/DN, RND, POLY, GATE, RANGE, RATE, NO TEMPO, PATTERN e KB HOLD.
- O pedal de sustain segura o acorde que está sendo arpejado, e não cada nota do arpejo, como nos outros motores.
- **PANIC (erro antigo, em todos os motores do synth):** na camada A ele não parava o arpejo preso pelo KB HOLD. Agora para.
- Programas em FM-X gravados com o arpejador ligado soavam sem ele; agora vão arpejar.
- **O resto do som não muda:** as 1797 assinaturas do `kv-golden hashes` são as mesmas, bit a bit. 4 cenários novos (`syn_fmx_arp_*`), iguais com e sem o SIMD.
- Só a `kv_nord.dll` muda. Nenhum parâmetro novo. Falta o Kalvin tocar no PC.

## 0.32.4 (22/12/2026, PR #102): correções da revisão do SIMD
- Pedido do Kalvin: "passar por revisão". O código do SIMD (PRs #91 e #96) foi relido e um teste novo troca parâmetros, efeitos e motores ao acaso com notas soando, e compara o som com o SIMD desligado, em 4 e em 8.
- **ENSEMBLE logo depois do SPIN (erro do SIMD, desde a 0.30.0):** o lado direito tocava com o atraso errado e podia estalar.
- **REALISMO com a SOBREAMOSTRAGEM ligada:** ao ligar o REALISMO ou trocar de motor com notas soando, a nota que roubava o lugar de outra começava um pouco diferente com o SIMD. Diferença pequena, só no começo da nota.
- **FÍSICO com notas muito agudas (erro antigo):** a corda ficava instável perto de 11 kHz (oitava +2 com transpose e bend) e o som virava um número inválido. Agora ela para no limite.
- **Do FORMANTES para o BANCO DE FILTROS com notas soando (erro antigo, pequeno):** o fim das notas que estavam soando saía com os filtros do FORMANTES. O RUÍDO afinado tinha o mesmo problema.
- **O resto do som não muda:** as 1766 assinaturas de referência do `kv-golden hashes` são as mesmas, bit a bit. Teste novo `simd_trocas`, também no GitHub.
- **`kv-golden` mais fino** (pedido do Kalvin: "coloca esses parâmetros no kv golden, deixar mais refinado"): 20 cenários novos `troca_*`, em que o som muda com notas soando (os quatro casos acima e a passagem por todos os efeitos, motores, filtros e ondas), e o comando `kv-golden trocas`, que sorteia essas mudanças e, quando algo falha, mostra só o que causa o erro.
- **Troca da SOBREAMOSTRAGEM tocando:** acontece na mesma amostra com qualquer tamanho de bloco (antes andava até 64 amostras, dentro do silêncio da troca). Achado pelos cenários novos.
- **Troca da SOBREAMOSTRAGEM com o órgão e a LESLIE:** podia dar um estalo pequeno logo depois da volta do som, porque as reflexões da caixa (até 18 ms) repetiam o degrau da troca. O silêncio da troca passou de 3 para 22 ms (a pausa inteira, de ~13 para ~32 ms). Antes o estalo aparecia ou não conforme o momento da troca; o teste agora troca em 12 momentos diferentes.
- **Ajustar um parâmetro não aloca memória** (`Shared::set` montava o nome do parâmetro só para ler a faixa).
- Só a `kv_nord.dll` muda. Nenhum parâmetro novo em relação à 0.32.0.

## Sem versão nova (22/12/2026, PR #110): sobras do começo do projeto retiradas
- Pedido do Kalvin. Saíram o script `tools/render-samples/` e os textos sobre o programa usado no começo, no README, nos documentos e nos comentários do código.
- O motor já era todo do KV desde 08/12. Nada muda no som, nas telas, nos programas nem na leitura dos arquivos Nord.
- Os mapas do piano Royal Grand (`hise/SampleMaps/`) ficam, por decisão do Kalvin.

## Sem versão nova (22/12/2026, PR #107): QA completo no GitHub
- Pedido do Kalvin: QA, QC, testes, revisão de código, análise estática, regressão, CI/CD e SQA no KV Stage. O processo está em `docs/qa.md`.
- **Som e CPU barram o PR:** se o som de um cenário mudar, ou a CPU do cenário mais pesado passar de +3%, o PR falha, a não ser que esta lista de versões avise. As frases que o teste procura estão em `docs/qa.md`.
- **Scripts e telas:** o ESLint confere os scripts do HISE, e 51 telas (STAGE, EDITAR e BOUTIQUE) são abertas no simulador em cada PR.
- **Segurança:** CodeQL e `cargo audit` em cada PR e toda segunda. O `serde` do `kv-biblioteca` foi atualizado: a versão em uso tinha sido retirada pelos autores.
- `tools/qa/conjunto.py` mostra o que daria errado ao juntar vários PRs. O motor, os scripts e o som não mudam.

## 0.32.3 (22/12/2026, PR #106): o KV toca com o driver de áudio ocupado
- Pedido do Kalvin: "Faz o kv funcionar com drive ja ocupado".
- **Defeito:** a troca automática para o Windows Audio, da 0.18.2, não acontecia na abertura. Com o driver fechado, o HISE não diz qual era, e o script esperava ler "ASIO". O KV ficava mudo e preso no aviso "could not be opened".
- **Na abertura:** se o ASIO não abrir, o programa já abre tocando pelo Windows Audio: primeiro na UR22, depois na saída padrão e nas outras. O aviso que prendia a tela saiu (duas correções novas no `build/Corrigir-HISE.ps1`).
- **Durante o uso:** se o áudio fechar, a troca é na conferência seguinte (até 1,5 s); se o driver continuar aberto mas parar, em uns 6 a 8 s. Sem nenhuma saída livre, tenta de novo a cada 9 s.
- **Volta ao ASIO:** SETTINGS > TENTAR ASIO, ou a próxima abertura. Ele não volta sozinho no meio do uso, para não cortar o som. As listas de SETTINGS > AUDIO passam a mostrar o driver certo depois da troca.
- Quem escolhe o Windows Audio por conta própria não é mudado.
- Testado na nuvem com o programa compilado no Linux e placas simuladas. Falta conferir no PC com a UR22. **Precisa exportar o `.exe`**; esta versão não muda o motor nem o nó.

## Sem versão nova (22/12/2026, PR #103): o X fecha o programa mesmo com o áudio parado
- **Defeito:** com o ASIO ocupado ou a placa parada, o X da janela não fechava o `KVStage.exe` e só o Gerenciador de Tarefas resolvia. No Windows, o HISE 4.1.0 só termina de fechar dentro da rotina de áudio, que nesse caso não roda.
- **Correção:** o X espera o áudio baixar as notas por no máximo 0,7 s e fecha. Um segundo clique fecha na hora.
- **`build/Corrigir-HISE.ps1`** (novo) faz a mudança em um arquivo do `C:\KV\hise410`, guarda o original e tem `-Desfazer`. O `Atualizar-KV.ps1` roda ele sozinho.
- **Precisa exportar o `.exe`**, mas não recompilar o HISE nem o nó. O motor, o som e as telas não mudam.
- Na nuvem, com o programa compilado no Linux e o áudio parado, antes não fechava e agora fecha em 1,1 s. Falta conferir no PC com a UR22.

## 0.32.0 (22/12/2026, PR #99): REALISMO, corpo e estéreo em todos os motores
- Pedido do Kalvin depois de ouvir as demos: "tudo está sintético, precisamos de mais realismo, o som está magro, tem grave mas não enche" e "também técnicas de estéreo e mono". Causa principal: em 20 dos 21 motores do synth cada nota era um oscilador só, em mono, e o UNISON não fazia nada neles; o Rhodes e o Wurlitzer modelados quase não tinham harmônicos.
- **Novo no SETTINGS: REALISMO** (Desligado, Médio ou Cheio; nasce **Cheio**), igual para todos os programas e guardado no `settings.json`. O que ele faz está em `docs/realismo.md`.
- **Synth:** cada nota ganha duas cópias desafinadas, uma de cada lado, mais baixas no grave, e sai de um lugar, com volume e afinação um pouco diferentes da anterior. O UNISON passa a abrir as cópias. No FM-X as cópias são da soma das notas.
- **Rhodes e Wurlitzer sem gravação Nord:** timbre medido em gravações reais (Rhodes Mk I de 1977 e Wurlitzer EP200), como já era no CP-80. Créditos em `docs/creditos.md`. Com a gravação Nord carregada, toca ela.
- **Mixagem:** grave abaixo de 130 Hz no centro, primeiras reflexões curtas e um pouco mais de corpo (200 a 500 Hz) e de presença, tudo linear. A primeira versão saturava a mixagem e o Kalvin ouviu: "faixas que parece que está com ruído ou saturado"; medido, 20% de distorção no grave. Agora os harmônicos do grave nascem em cada nota do synth, e um teste confere que a mixagem não distorce. Clavinet, CP e órgãos só ganharam esta parte.
- **Todos os motores, 2ª parte** (pedido do Kalvin: "precisamos mais realismo nos motores", "todos"): órgãos de tubos medidos em gravações, Leslie, B3, Vox, Farfisa e Clavinet refeitos; Rhodes, Wurlitzer e CP com cada batida diferente; nos synths a afinação e o filtro andam devagar e tocar forte abre o som. Lista em `docs/realismo.md`.
- **Bibliotecas Nord, 3ª parte** (pedido do Kalvin: "precisa ser mais realista"). Comparado com as gravações da Nord dele:
  - **Força e timbre juntos:** a nota saía forte com a gravação de um toque fraco, e o som ficava abafado em todos os pianos. Com o REALISMO, toca a gravação feita no volume em que a nota sai, e nos SFZ valem as faixas de força do arquivo.
  - **Nota segura que emudecia:** as amostras `.nsmp4` cujo loop vai até o fim calavam ao chegar lá (o Basic Saw do Minimoog, em 0,5 s). Corrigido sempre, também com o REALISMO desligado.
  - **Clavinet com gravação:** com o REALISMO ligado, o modelo 4 toca o Clavinet da biblioteca Nord (`EP4|arquivo`); as chaves do EDITAR só mexem no modelo. O CP-80 procura primeiro o EGrand 3.
  - **Modelos mais perto das gravações:** Clavinet com mais diferença entre fraco e forte, menos estalo agudo e mais sustentação; CP-80 menos abafado. No CP, no Rhodes e no Wurlitzer, a força escolhe a gravação certa em todas as teclas.
- **FLAUTA do FÍSICO** corrigida com o REALISMO ligado: antes oscilava perto de 24 kHz.
- **Soma em mono medida em 33 músicas:** o grave perde até 0,3 dB e as outras faixas até 2,5 dB.
- **CPU na nuvem, 12 notas, sem efeitos:** a maioria dos motores gasta até o dobro; a RESSÍNTESE, 4 vezes (3,5% para 13,7% de um núcleo). As cópias também usam o SIMD, iguais bit a bit ao caminho de uma voz por vez. Falta medir no PC.
- **1 parâmetro novo no fim da tabela (agora 894):** `Realism`, de 0 a 1. No motor o padrão é 0: as 1768 assinaturas antigas do `kv-golden hashes` são as mesmas. 29 cenários novos e tabela congelada em `compat/tabela-0.32.0.txt`. **Precisa recompilar o nó do HISE e exportar o `.exe`.**
- **Ferramenta nova `kv-demos`:** 33 músicas curtas, uma por motor, com efeitos e arpejador, só para teste (`KV_REALISMO=0` grava o som antigo). Os áudios não vão para o git.
- **Músicas de teste em banda (`tools/banda`):** o Kalvin ouviu as 33 demos e disse que "parece toque de celular". São 11 músicas novas, com bateria e baixo gravados, batida de bateristas de verdade e o KV nos teclados, cordas e synths. O `kv-demos` ganhou `--eventos` (toca uma lista de notas) e aceita gravações com `--piano "EPn|arquivo"` e `--piano "SL1|arquivo"`.
- O arpejador não age no FM-X (tarefa 105). Falta o Kalvin ouvir tudo.

## Sem versão nova (22/12/2026, PR #100): manutenção, segunda rodada
- Rodada automática depois de 5 PRs juntados (#91, #93, #94, #96 e #97). O som, os parâmetros e as telas não mudam: as assinaturas do `kv-golden hashes` são as mesmas, bit a bit.
- **CPU:** o cenário mais pesado (TUDO + synth A-D na MÁXIMA, bloco 128) gasta 36% menos instruções que na 0.29.0, por causa do SIMD. Com o SIMD desligado, o número é o da rodada anterior.
- **Código sem uso:** saíram do motor 3 listas de nomes do AMP, que já existem no script do painel.
- **Documentos:** `docs/cpu-ficha.md` tem o synth medido de novo com o SIMD; `docs/arquitetura-audio.md` e `docs/threads-e-alocacoes.md` citam o SIMD e o VOLUME DA SAIDA.

## 0.31.0 (22/12/2026, PR #97): mais volume, com o VOLUME DA SAIDA
- Pedido do Kalvin: "os motores estão com o volume baixo mesmo deixando os faders no máximo". Medido: num acorde de força 100, com o fader no máximo e o MASTER onde ele nasce (-3,2 dB), os pianos elétricos e o CP ficam perto de -20 LUFS e sobra pico de 7 a 13 dB. Faltava ganho na saída.
- **Novo no SETTINGS: VOLUME DA SAIDA** (0, +3, +6, +9 ou +12 dB; nasce em **+6 dB**). Vem depois do MASTER e antes da proteção de pico, vale para todos os programas e fica guardado no `settings.json`. O equilíbrio entre os motores e entre os programas não muda.
- **1 parâmetro novo no fim da tabela (agora 893):** `OutputBoost`, em dB. No motor o padrão é 0, o som de antes: as 1766 assinaturas antigas do `kv-golden hashes` são as mesmas, bit a bit. 2 cenários novos (`saida_6db_rhodes`, `saida_12db_b3`). Tabela congelada em `compat/tabela-0.31.0.txt`. **Precisa recompilar o nó do HISE** e exportar o `.exe`.
- **Proteção de pico segurando um som contínuo:** distorção medida de -42 dB (menos de 1%) no pior caso testado, 65 Hz com 6 dB de excesso. Um teste novo guarda esse limite.
- Ferramenta nova `kv-volume`: mede o volume de cada motor e quanto a proteção trabalha. Resultado em `docs/volume-motores.md`.
- O simulador das telas passou a desenhar o SETTINGS. Falta ouvir no PC.

## 0.30.0 (22/12/2026, PR #96): SIMD no motor, várias notas do synth calculadas juntas
- Pedido do Kalvin: "vamos implementar o SIMD com refinamento de todos os motores". O motor calcula 8 notas do synth por vez nos processadores com AVX2 (o i7-8550U do PC de palco) e 4 nos outros, nos 21 motores e nos 3 modos da SOBREAMOSTRAGEM, e junta as contas que se repetem nos efeitos. Ele escolhe sozinho; não há nada para configurar.
- **O som não muda:** as 1766 assinaturas do `kv-golden hashes` são as mesmas da 0.29.0, bit a bit.
- **CPU na nuvem, 12 notas:** cada motor gasta de 48% (FM-X) a 76% (ANALOG e ACOPLADOS) menos. Tudo ligado: de 61% para 23% de um núcleo na DESLIGADA e de 100% para 34% na MÁXIMA. Falta medir no PC.
- **Cuidado com cada motor:** os 21 foram medidos com 1, 2, 4 e 12 notas. Uma nota sozinha segue o caminho de antes, porque com SIMD gastava até 36% mais na MÁXIMA. O FM-X só refaz a exponencial de cada operador quando o nível muda, e o VETOR calcula uma vez só o lugar nas 4 tabelas que lê.
- **`diag.txt` e `Testar-KV.ps1`** mostram `simd: 8 vozes do synth por vez`. A variável `KV_SIMD=0` desliga, para comparar.
- **Teste novo** `pilha`: o bloco de áudio cabe em 256 KB de pilha. Os testes de memória, matriz e som passaram a rodar com o SIMD ligado.
- Só a `kv_nord.dll` muda. Nenhum parâmetro novo: não precisa recompilar o nó do HISE.

## Sem versão nova (22/12/2026, PR #91): simulação de SIMD nos 21 motores do synth e nos efeitos, nas ferramentas de teste
- Pedido do Kalvin: mais um parâmetro nas ferramentas de teste para simular SIMD, depois com todos os motores, na ECONÔMICA e na MÁXIMA, e com os efeitos. **O KV Stage que toca não muda:** o motor só usa isso quando uma ferramenta liga. As 1766 assinaturas do `kv-golden hashes` são as mesmas.
- **`KV_SIMD=4` ou `KV_SIMD=8`** no kv-bench e no kv-golden: calcula 4 ou 8 notas do synth de uma vez, nos 21 motores e nos 3 modos da SOBREAMOSTRAGEM, e junta as contas que se repetem nos efeitos (válvula do AMP, REVERB, VOCODER, PHASER, ENSEMBLE, CALOR, FITA, RIG). `KV_SIMD_RAPIDO=1` troca seno, exponencial e potência por polinômios.
- **`kv-bench simd`** compara tempo e som. Na nuvem, com 8 por vez, 12 notas gastam de 44% (FM-X) a 76% (ACOPLADOS) menos; o VOCODER de 20 bandas, 69% menos; o REVERB e a válvula do AMP, de 20% a 38% menos. Tudo ligado: de 53% para 20% de um núcleo na DESLIGADA e de 83% para 26% na MÁXIMA. Falta medir no PC.
- **`kv-golden simd`** confere o som bit a bit: 2058 casos (686 cenários nos 3 modos), todos iguais. No GitHub roda na DESLIGADA em cada PR; os testes da biblioteca conferem os outros modos.
- Detalhes, limites e próximos passos em `docs/simd-vozes.md`.

## Sem versão nova (22/12/2026, PR #94): repositório e PC organizados
- Pedido do Kalvin: "deixar tudo organizado tanto no pc como no github, deixa de modo profissional". O som, os parâmetros e as telas não mudam.
- **PC:** `build/Organizar-PC.ps1` mostra as sobras de `C:\KV`; com `-Aplicar` move para `C:\KV\arquivo` e com `-Desfazer` põe de volta. Nunca apaga.
- **Atualizador:** copia também o `project_info.xml` e o código do nó (`kv_engine.h`, `kv_piano.h`), que antes eram copiados à mão; diz se o nó compilado é mais velho que o código, pela data; não repete um backup igual ao último; e confere a organização no fim.
- **Repositório:** `docs/organizacao.md` tem o mapa do GitHub e do PC. O resto do pacote V4 saiu da raiz para `arquivo/pacote-v4/`, os mapas de amostras foram para `hise/SampleMaps/`, e saíram o `project_info.xml` da raiz (igual ao de `hise/`) e dois arquivos gerados pelo Python.

## Sem versão nova (21/12/2026, PR #92): manutenção a cada 5 PRs, primeira rodada
- Pedido do Kalvin: "a cada 5 pr fazer manutençao automaticamente". `tools/manutencao/contar.py` conta os PRs juntados no main e `docs/manutencao.md` tem o roteiro, as regras e a tabela das rodadas. O som, os parâmetros e as telas não mudam.
- **Organização na manutenção** (pedido do Kalvin): `tools/manutencao/organizar.py` mostra arquivos repetidos ou gerados, links quebrados e ramos já juntados, e o roteiro passa a conferir também o `C:\KV`. Nada é apagado sozinho.
- **Código sem uso:** saíram 5 funções do motor que nada chamava. As 1766 assinaturas do `kv-golden hashes` são as mesmas, bit a bit.
- **CPU:** o cenário mais pesado (TUDO + synth A-D na MÁXIMA, bloco 128) gasta 1,2% mais instruções na 0.29.0 que na 0.19.1. A subida de 52,8% para 65,2% vista no teste do PC (tarefa 91) não vem do código.
- **Cópias antigas apagadas** (escolha do Kalvin): `Images/`, `DspNetworks/`, `AdditionalSourceCode/` e `Presets/Autosave_*.hip` da raiz, do pacote V4 (PR #31). As imagens eram iguais às de `hise/Images/` e o `kv_engine.h` era de versões velhas. As etiquetas dos macros foram para `layout/macros-v4/`. O projeto usado, em `hise/`, não mudou.
- **Ficha de CPU:** `kv-bench ficha` mede também FORMANTES, BANCO DE FILTROS, ACOPLADOS, RUÍDO e RESSÍNTESE, e aceita `KV_BENCH_FILTRO`. Os cinco entraram em `docs/motores.md` e `docs/cpu-ficha.md`.

## Sem versão nova (21/12/2026, PR #90): uma cópia só dos scripts, em `hise/Scripts/`
- Decisão 8.10 e correção 6.16 da auditoria: a pasta `Scripts/` da raiz (pacote V4, parada em 15/12) saiu, e os scripts do HISE ficam só em `hise/Scripts/`. As partes que só existiam nela, o protótipo dos macros do Stage, foram para `layout/macros-v4/`.
- `build/Atualizar-KV.ps1`: saiu a trava que conferia a cópia antiga. Ele já copiava de `hise/Scripts/`.
- O programa, o som e o motor não mudam. Não precisa recompilar o nó nem exportar o `.exe`.

## 0.29.0 (22/12/2026, PR #87, commit 52312dd): telas sem textos colados e BOUTIQUE que se ajusta à janela
- Pedido do Kalvin: "otimizar as telas para telas maiores, tem coisas juntas" e "o app fazer ajustes automáticos quando deixa a janela grande e quando diminui". Só as telas mudam: som, parâmetros (892) e programas salvos continuam iguais. Não precisa recompilar o nó do HISE; precisa atualizar os scripts e exportar o `.exe`.
- **BOUTIQUE:** cada página distribui os blocos sozinha conforme o tamanho da janela (mais blocos lado a lado na janela larga, mais fileiras na alta), com espaço entre os nomes. Ganhou o canto de arrastar embaixo à direita, que antes ficava escondido por trás dela; duplo clique volta ao tamanho do STAGE. Ao voltar ao STAGE, a janela volta ao tamanho que tinha.
- **EDITAR:** os botões do rodapé da página do synth não ficam mais um em cima do outro (SAIDA, MORPH, ABRIR BOUTIQUE e RESTAURAR); a linha de ajuda não passa mais por baixo do botão CLASSICOS; as colunas se abrem até usar a largura da fileira; nomes compridos do CLASSICOS quebram em duas linhas.
- **STAGE:** continua crescendo por inteiro, com a mesma proporção, pelo canto de arrastar.
- A versão mostrada na BOUTIQUE agora é a do programa (estava fixa em 0.27.0).
- Simulador novo `layout/boutique-tela/codigo/sim-telas.js` (no lugar do `sim.js`): desenha STAGE, EDITAR e BOUTIQUE em qualquer tamanho de janela e lista textos que se encostam. Conferido só no simulador; falta ver no PC.

## Sem versão nova (21 e 22/12/2026, PRs #83 a #86, commits 026a28d a b0a9716): pendências, planilha de tarefas e README
- Só documentos e a planilha de tarefas: `docs/pendencias.md`, README na 0.28.0 com os passos para atualizar o PC, planilha, pendências e README gerados juntos, e o teste do PC de 21/12 (0.28.0 build 196) anotado na planilha. O som e o motor não mudam.

## 0.28.0 (21/12/2026, PR #81, commit 76100d9, build 196): ano / modelo dos Rhodes, Wurlitzer e Clavinet
- Pedido do Kalvin: "todos os modelos" de Rhodes, Wurlitzer e Clavinet; escolhido "variante dentro de cada modelo". A lista de modelos do piano não muda e os programas salvos abrem iguais.
- **3 parâmetros novos no fim da tabela (agora 892):** `RhodesVariant` (Sparkletop, Mk I 71-75 e 76-79, Mk II, Mk V, Mk 7, Mk 8, Piano Bass), `WurliVariant` (112, 120, 140, 140B, 200, 200A tardio, 270, 206/214) e `ClavVariant` (D6, C, E7, Duo, I/II). Mudam martelo, sino, rosnado, sustentação, captador, pré e alto-falante do modelo físico; o Piano Bass toca só de E1 a B3. Detalhes e fontes em `docs/pianos-variantes.md`.
- Na tela: EDITAR do piano elétrico (bloco ANO / MODELO) e do Clavinet (MODELO); na Boutique, nos blocos PIANO ELETRICO e CLAVINET D6. **Precisa recompilar o nó do HISE** (o `kv_engine.h` mudou). Tabela congelada em `compat/tabela-0.28.0.txt`.
- O valor 0 é o som de antes: as assinaturas dos cenários antigos do `kv-golden hashes` são as mesmas, bit a bit. 24 cenários novos (`pno_rhodes_var*`, `pno_suitcase_var*`, `pno_wurli_var*`, `pno_clav_var*`).
- Os números são um primeiro acerto por descrição dos instrumentos: falta ouvir no PC e comparar com Pianoteq/Kontakt.
- `kv-golden` sem nenhum comando agora mostra o uso em vez de fechar com erro.

## 0.27.0 (21/12/2026, PR #79, commit 0a8055e, build 194): tela Boutique igual ao esboço 3
- Pedido do Kalvin: "eu quero igual ao esboço que nós fizemos, com todos os motores, com todas as edições". A primeira tentativa (páginas no estilo do EDITAR) foi trocada pela tela do esboço 3. Só o script do HISE muda; o motor e o som são os da 0.26.0. **Precisa gerar o `.exe` no HISE e conferir no PC** (daqui não dá para abrir o HISE).
- **Novo `hise/Scripts/KVBoutique.js`**: um painel do tamanho da janela, desenhado como o esboço 3 (1920 x 1080 posto em escala na janela de 1540 x 1236, com a altura esticada para não sobrar faixa preta). Abre pelo botão **ABRIR BOUTIQUE** no rodapé de qualquer página do EDITAR, na aba daquela página; **VOLTAR AO STAGE** fecha.
- Moldura do esboço: faixa vermelha com o programa (< > troca), CPU e versão; abas **PIANO, ORGAO, SYNTH · SOM, SYNTH · MOVIMENTO, SYNTH · SAIDA, EFEITOS, AMP · MASTER · MIDI**; **DESFAZER / REFAZER**, **A / B** (compara duas versões do som), **COPIAR / COLAR** (os ajustes da página, para outra camada ou cadeia), **BUSCAR** ajuste, **EDITAR TIER**; lista da esquerda (motores, modelos, cadeias); painel **TIER / EXPOSICAO NO STAGE** com o ajuste escolhido, os macros do Stage da página e a contagem por tier; legenda e **MODO DEV** (mostra as marcas do esboço no lugar do cinza).
- Knob: arrastar para cima/baixo (com Shift, fino), duplo clique volta ao padrão. Seletor: metade esquerda volta, direita avança. Tudo vale para a camada escolhida (A, B, C, D no alto).
- **SYNTH · SOM** muda com o motor escolhido na lista: ANALOG igual à tela 1 (oscilador, OSC 2/sub/ruído, filtro, roteamento em cinza, envelopes, qualidade, voz e unison, ANEL num bloco que abre); **WAVETBL / PPG / VETOR** igual à tela 3; **FM 4 OP** igual à tela 2 com os 8 algoritmos clicáveis, jogo de formas e o ajuste por operador do motor 0.23.0 (nível, razão, ataque, decaimento, sustain, FB no OP4) e o envelope de cada operador; **FM-X** com voz DX7, algoritmo, brilho e grão; os outros motores com forma, variação e OSC CTRL do motor.
- **SYNTH · MOVIMENTO:** LFO 1, vibrato, arpejo, acento e o MORPH 3 x 6 inteiro (roda, aftertouch e pedal). **SYNTH · SAIDA:** seção, camadas A-D, calor e vocoder. **EFEITOS:** as 9 cadeias, a tira com ON/OFF de cada efeito, o efeito escolhido aberto, o delay/reverb e a lista de IRs da pasta. **ORGAO:** igual à tela 6 (abas do FARFISA; drawbars arrastáveis nos outros; percussão, roda de tons e calor no B3). **PIANO:** acústico, piano elétrico ou Clavinet D6, com todos os ajustes. **AMP · MASTER · MIDI:** pré, gabinete e microfone de cada seção; master, fita e trafo; canais MIDI e ACEITA.
- Visores calculados dos ajustes (forma de onda, curva do filtro, envelopes, espectro, tabela, LFO, toque, teclado, EQ, harmônicos dos drawbars). Os que precisam do som do motor (nível ao vivo, modulação agora) ficam em cinza.
- O que o motor ainda não faz aparece em **cinza "EM DESENVOLVIMENTO"** e não responde: roteamento dos filtros, editor de formas, detune/release/teclado/força e mudo/solo por operador, LFO 2/ENV 3/matriz, série/paralelo/envio e mix/saída por efeito, mais ajustes do reverb e do delay, freio da Leslie, microfones do piano, limitador, MIDI learn.
- `gen_hise.py` grava `KVP_TIER` (tier de cada parâmetro) no `KVParams.js`. `layout/boutique-0.27.0/` (a tentativa anterior) saiu; as prévias novas estão em `layout/boutique-tela/`, desenhadas pelo próprio script num simulador (`layout/boutique-tela/codigo/sim.js`).

## 0.26.0 (21/12/2026, PR #78, entrou no main junto com a PR #79, commit 0a8055e, build 194): refino dos motores, ANALOG com menos serrilhado e mais cenários no kv-golden
- Pedido do Kalvin ("todos refinamento, se der coloca mais parâmetros do kv-golden"). **Muda um pouco o som do ANALOG** (o motor padrão do synth) e de tudo que usa o oscilador dele: ouvir no PC antes de juntar.
- **ANALOG e OSC 2:** as bordas da serra, do pulso, da super-serra, do triângulo e do OSC 2 passaram para o polyBLEP de 4 pontos (o mesmo do DCO na 0.25.0). Serrilhado na nota 93 (1760 Hz), SOBREAMOSTRAGEM desligada: serra -27 → -34 dB, pulso -28 → -35 dB, SYNC -22 → -29 dB, o motor no geral -28 → -37 dB. O topo escurece uns 2,5 dB só na banda de 16 kHz (pior caso 3,4 dB); volume e CPU iguais.
- Tentado e desfeito: correção do salto do SYNC quando o mestre reinicia o escravo. Piorou nas razões não inteiras (a borda do escravo confunde o reinício com uma volta dele); fazer direito pede reescrever o oscilador do SYNC.
- **FM 4 op: ANTI-SERRILHADO opcional** (`Fm4AntiAlias`, um por camada, desligado por padrão: o som de antes não muda). Nos algoritmos em cascata com OSC CTRL alto, a banda das laterais passa da metade da taxa mesmo nas notas médias: com OSC CTRL 0,6 no algoritmo 1, o som era mais serrilhado que nota já no C4 (-7 dB), e nem a SOBREAMOSTRAGEM MÁXIMA resolvia (-22 dB). Ligado, ele limita o índice pela banda calculada em cascata pelo algoritmo (Carson, calibrado por medida). É uma troca, por isso é opção:

  | Algoritmo 1, OSC CTRL 0,6 | serrilhado desligado → ANTI | com ECONÔMICA | harmônicos (THD) |
  |---|---|---|---|
  | C4 | -7 → -21 dB | -18 → -43 dB | +8,7 → +5,4 dB |
  | C5 | -2 → -48 dB | -8 → -59 dB | +8,4 → -6,6 dB |
  | C6 | -3 → -86 dB | -7 → -91 dB | +6,9 → -15 dB |

  Nas notas agudas o som fica bem mais escuro com ele ligado. Testado e descartado: o teto sempre ligado (Carson puro tirava o brilho até do C4).
- **`kv-golden`: 134 cenários novos** (agora 508 cenários, 772 assinaturas): as 5 formas de cada motor que ainda não tinha cenário por forma (ADITIVO, GRANULAR, FÍSICO, RING/AM, PPG, VETOR, LA, iPD, FORMANTES, BANCO DE FILTROS, ACOPLADOS e RUÍDO), com OSC CTRL baixo e alto; o SYNC com razões inteiras e não inteiras; as 5 formas do OSC 2; e o FM 4 op com o ANTI-SERRILHADO. `kv-golden blocos` com todos: nenhuma diferença acima de -90 dB.
- Das assinaturas antigas mudaram 129: as do ANALOG (`syn_w*`, `syn_motor0`, `syn_misc*`...) e as de efeitos, rig, calor e `tudo`, que usam o ANALOG como fonte.
- 4 parâmetros novos no fim da tabela (889 no total); tabela congelada em `compat/tabela-0.26.0.txt`. **Recompilar o nó do HISE.**
- Teste `sobreamostragem_tira_serrilhado_do_agudo` ajustado: a desligada melhorou com o polyBLEP de 4 pontos, então a diferença para a MÁXIMA caiu de uns 23 para 20 dB; agora ele confere também que a MÁXIMA fica abaixo de -38 dB.

## 0.25.0 (21/12/2026, PR #77, entrou no main junto com a PR #79, commit 0a8055e, build 194): ENSEMBLE mais escuro e DCO com menos serrilhado
- Pedido do Kalvin (melhorias dos motores). **Muda o som do ENSEMBLE (mais escuro) e um pouco o do DCO**: ouvir no PC antes de juntar.
- **ENSEMBLE:** as máquinas de cordas (Solina, ARP Omni...) passavam o som pelo ensemble de chips BBD, e os filtros desses chips tiravam o topo. Agora o motor tem esse filtro (dois polos em 9 kHz): -12 dB em 16 kHz, uns -4 dB em 7 kHz, volume -0,24 dB. As bordas das serras e do pulso passaram para o polyBLEP de 4 pontos.
- **DCO:** serra, pulso e sub com o polyBLEP de 4 pontos (B-spline cúbica, duas amostras de cada lado da borda) no lugar do de 2 pontos. O topo escurece pouco: -2,75 dB só na banda de 16 kHz, volume igual.
- `kv-aliasing` (serrilhado, SOBREAMOSTRAGEM desligada, mais negativo = melhor):

  | | antes | agora |
  |---|---|---|
  | DCO, nota 93 | -52 dB | -64 dB |
  | DCO, nota 100 | -47 dB | -60 dB |
  | DCO serra+pulso, nota 93 | -28 dB | -37 dB |
  | DCO com DRIVE, nota 93 | -30 dB | -33 dB |
  | ENSEMBLE, nota 93 | -49 dB | -80 dB |
  | ENSEMBLE com DRIVE, nota 93 | -33 dB | -51 dB |

- CPU: DCO igual; ENSEMBLE uns 0,3 ponto a mais com 12 vozes (o filtro).
- Testes: `blep4_e_continuo`; `kv-golden`: 16 cenários novos (as 5 formas do DCO com o pulso largo e estreito e com o LFO no PWM, as 5 do ENSEMBLE com o ensemble no máximo). Das assinaturas antigas só mudaram `syn_motor10` (DCO) e `syn_motor15` (ENSEMBLE) e as variações deles.

## 0.24.0 (21/12/2026, PR #76, entrou no main junto com a PR #79, commit 0a8055e, build 194): PHASE DIST sem serrilhado nas notas agudas
- Pedido do Kalvin (melhorias dos motores). **Muda o som do PHASE DIST só nas notas agudas com o DCW (OSC CTRL) alto e na forma ressonante**: ouvir no PC antes de juntar. Os cenários antigos do `kv-golden` não mudaram (nenhum chegava a esses extremos).
- O DCW deixa a subida de cada ciclo mais curta. Com ele no máximo, a partir de umas notas médias a subida ficava menor que uma amostra e virava um degrau: no pulso, o som era quase todo serrilhado. Agora a subida nunca fica mais curta que 4 amostras (com a SOBREAMOSTRAGEM ligada isso vale na taxa interna, então ela fica mais curta e mais brilhante).
- Forma ressonante: a "ressonância" (até 15 vezes a nota) agora para abaixo de 0,4 da taxa de saída, e a quina da janela quando o ciclo recomeça é arredondada (polyBLAMP).
- `kv-aliasing` (serrilhado em dB abaixo do som, SOBREAMOSTRAGEM desligada; mais negativo = melhor):

  | Forma, DCW no máximo | nota 84 (C6) antes → agora | nota 100 antes → agora |
  |---|---|---|
  | serra | -20 → -59 | -15 → -56 |
  | quadrada | -18 → -32 | -15 → -32 |
  | pulso | -1 → -27 | -1 → -27 |
  | ressonante | -23 → -25 | -0,1 → -23 (ECONÔMICA: -11 → -38) |

  O brilho cai pouco (THD da serra na nota 84: -6,1 → -6,8 dB). CPU igual.
- O "envelope no DCW" do plano já existia: o `EnvOscCtrl` (envelope do filtro movendo o OSC CTRL). Agora há cenários dele no `kv-golden`.
- Testes: `dcw_maximo_nao_vira_degrau` (nenhuma forma salta de uma amostra para a outra); `kv-aliasing` com as 5 formas e o DCW no máximo; `kv-golden`: 9 cenários novos (as 5 formas com DCW 1, o DCW pelo envelope e a ressonante com a SOBREAMOSTRAGEM).

## 0.23.0 (21/12/2026, PR #75, entrou no main junto com a PR #79, commit 0a8055e, build 194): FM 4 op com ajustes por operador
- Pedido do Kalvin (melhorias dos motores). Como no TX81Z, cada um dos 4 operadores do FM 4 op agora tem ajuste próprio, em cada camada do synth (A sem prefixo, B/C/D com SynB/SynC/SynD):
  - `Fm4Op1Level` a `Fm4Op4Level` (0 a 1): na portadora é o volume; no modulador, quanto ele modula;
  - `Fm4Op1Ratio` a `Fm4Op4Ratio` (0 a 32): a razão de frequência; 0 = a da forma, como antes;
  - `Fm4Op1Attack`, `...Decay` e `...Sustain`: envelope próprio do operador (ataque e decaimento em segundos, e o nível em que o decaimento para); decaimento 0 = sem envelope próprio, como antes. A soltura segue o envelope do synth;
  - `Fm4Feedback` (0 a 1): realimentação do OP4 fixa; 0 = automática (OSC CTRL x índice), como antes. Para quase nenhuma, use 0,01.
- **Os sons de antes não mudam:** com os padrões, as 602 assinaturas do `kv-golden` são as mesmas, bit a bit. São 84 parâmetros novos no fim da tabela (agora 885); tabela congelada em `compat/tabela-0.23.0.txt`. **Precisa recompilar o nó do HISE** (o `kv_engine.h` mudou).
- Ainda não há botões para eles: entram na tela Boutique (página FM 4 OP do esboço 3). Até lá, dá para mexer pelo HISE.
- Testes novos (`testes_fm4`): moduladores com nível 0 dão o mesmo som, bit a bit, do OSC CTRL em 0; razão 2 toca uma oitava acima; o envelope próprio decai e sobe. `kv-golden`: 11 cenários novos (níveis, razões, envelopes e realimentação nos algoritmos 1 e 5, e na camada B); `blocos` sem nada acima de -90 dB. CPU igual dentro da variação da medida.

## 0.22.0 (21/12/2026, PR #74, entrou no main junto com a PR #79, commit 0a8055e, build 194): WAVETABLE sem degrau de brilho no glide e no vibrato
- Pedido do Kalvin (melhorias dos motores, começando pelo Wavetable). **Muda um pouco o som** do WAVETABLE, do PPG e do VETOR (os três leem as mesmas tabelas): ouvir no PC antes de juntar.
- Cada tabela tem versões com menos harmônicos para as notas agudas (mips). Até aqui a troca de uma para a outra era seca: num glide ou num vibrato largo, quando a nota passava do ponto, os harmônicos de cima sumiam de uma vez e o brilho dava um degrau. Agora, no último quarto de oitava antes do ponto, o motor mistura as duas versões e a troca fica gradual. Só tira harmônicos (não serrilha mais), e fora dessa faixa o som é o mesmo de antes, bit a bit.
- Medido (teste novo `glide_nao_da_degrau_de_brilho`, um glide de 1,5 oitava medindo o brilho a cada 50 ms): o maior salto caiu de 22% para 3% (tabela 0), de 271% para 18% (tabela 44) e de 56% para 4% (tabela 56).
- Com nota parada: diferença de no máximo 0,67 dB numa banda de 16 kHz (PPG), volume igual. CPU igual (WAVETABLE com 12 vozes: 11,3% contra 11,4%). Serrilhado (`kv-aliasing`, ECONÔMICA): WAVETABLE de -88 para -96 dB, PPG com DRIVE de -33 para -36 dB.
- Testado e descartado: interpolação cúbica entre as amostras da tabela. Não mudou nada mensurável (a tabela tem 1024 pontos) e gastava CPU.
- `kv-golden`: 18 cenários novos (glide e vibrato de um semitom no WAVETABLE, PPG e VETOR, nas tabelas 0, 44 e 56). Das assinaturas antigas, só mudaram as do WAVETABLE, PPG e VETOR (`syn_mode1`, `syn_motor11`, `syn_motor12` e as variações deles).

## 0.21.1 (21/12/2026, PR #80, commit b3e1ba3, build 189): kv-golden com roteiros e piano de amostras; análise dos pianos
- Pedido do Kalvin: estudar o que dá para melhorar nos pianos (amostras, híbrido, modelagem; Rhodes, Wurlitzer, CP, acústico), com o estudo "Plano de aperfeiçoamento do motor de piano" e projetos abertos, e pôr mais testes no `kv-golden`. A análise está em [`docs/piano-analise.md`](docs/piano-analise.md): o que o motor já faz, o que vale do estudo, o que existe fora (licença de cada um), viabilidade item por item e a ordem proposta.
- **kv-golden com roteiros.** Até aqui todo cenário tocava o mesmo arpejo. Agora há 8 roteiros: arpejo (o de sempre), pedal (com meio pedal), nota repetida, curva de força, pontas do teclado, staccato, trilo e acordes com pedal. `KV_GOLDEN_ROTEIRO=pedal` toca qualquer cenário com outro roteiro.
- **Piano de amostras testável sem os arquivos da Nord:** o `kv-golden` gera um banco SFZ próprio (15 notas, 3 camadas, amostras com pedal e de soltura), igual bit a bit no Windows e no Linux.
- 154 cenários novos no fim (474 ao todo): piano de amostras em todos os roteiros e com cada botão, os 6 modelos de piano em cada roteiro, cada botão do EDITAR do Rhodes e do Wurlitzer sozinho, camadas e efeitos da camada B, synth e órgão no pedal, trilo e acordes. Com 256 amostras por bloco, 309 dos 320 cenários antigos continuam iguais bit a bit.
- Comandos novos: `kv-golden medidas` (pico, volume, brilho, ataque, cauda e largura por cenário, e a diferença entre duas renderizações) e `kv-golden cobertura` (parâmetros que nenhum cenário mexe).
- O teste de alocação toca os roteiros também, com as notas e o pedal contando como thread de áudio.
- **Correções que os roteiros novos acharam** (o som mudava com o tamanho do bloco de áudio): rampa e leitura das cordas simpáticas do piano de amostras, ruído do pedal (filtro e fim), a cadeia do piano sem piano aberto (cortava a cauda do tampo), e o "filtros parados?" do Rhodes/Wurlitzer (não olhava o pré do Wurlitzer nem o EQ do Suitcase). Por essas correções, 11 cenários antigos mudaram muito pouco, só em caudas muito baixas (o pior, pno_ep_max3, -131,7 dBFS, 117 dB abaixo do sinal; os outros abaixo de -145 dBFS): pno_botoes2/3, pno_calor0/1/2, pno_ep_max1/3, pno_ep_min2/3, pno_m2, pno_m3. Não se ouve; as assinaturas deles no `kv-golden hashes` mudam. Pendência: ver "O que ainda sobra" no fim de `docs/piano-analise.md`.

## Sem versão nova (21/12/2026, PRs #70 e #71, commit 9d29058, build 181): pedal de overdrive e formas MISC
- PR #70: pedal de overdrive no estilo Tube Screamer no AMP (PEDAL OD).
- PR #71: formas MISC ESaw e ESquare no motor ANALOG do synth.
- A versão continua 0.21.0 (a build 181 é a 0.21.0 com essas duas PRs).

## 0.21.0 (21/12/2026, PR #72, commit 07b02f6, build 178): RESSÍNTESE
- Pedido do Kalvin (lista "O que falta", item 64, e "faz tudo que não precisa do PC"): motor novo RESSÍNTESE no seletor de motor (OSC MODE 20), em todas as camadas.
- Os parciais vêm de gravações reais, medidos fora do programa pelo `tools/kv-nord/ressintese.py`: frequência de cada um dos 32 primeiros parciais (com a inarmonicidade das cordas), nível ao longo do tempo (64 pontos, de 4 em 4 ms no ataque até 10 s) e a queda depois disso. O motor toca esses parciais como senoides na altura da nota, usando a gravação mais perto da nota.
- Banco de fábrica: GRAND (Salamander Grand Piano), CP-80, WURLI (Wurlitzer EP200) e PIANET (Hohner Pianet T), 6 notas de cada. Gravações livres CC-BY 3.0, créditos em docs/creditos.md.
- FORMA: 32 parciais (estúdio), 16 (ao vivo), 8, harmônico (razões inteiras, sem a inarmonicidade) e congelado (o som fica parado no ponto do OSC CTRL). OSC CTRL nas outras formas deixa o tempo do som até 4x mais lento.
- CPU parecida com o ADITIVO (12 vozes: 8,8% contra 9,4%). kv-golden: os sons antigos não mudam; 6 cenários novos `syn_ressintese_*`.
- O nó do HISE precisa ser recompilado (tabela de parâmetros: OscMode vai até 20).

## Sem versão nova (21/12/2026, PRs #63 a #68, commits d8d4d5f a 11f18a0): testes, CI e documentos
- PR #63: matriz de testes de filtros, envelopes, LFO e efeitos.
- PR #64: o roubo de vozes tira primeiro a nota já solta mais baixa e mantém o baixo do acorde.
- PR #65: política de compatibilidade de presets e tabela de parâmetros congelada da 0.19.0.
- PR #66: o GitHub roda o clippy e confere as licenças das dependências.
- PR #67: relatório do `kv-golden` com alinhamento e alertas; `kv-bench` com o tempo por bloco.
- PR #68: documentos do plano (arquitetura, limites, CPU no PC e respostas do guia).

## 0.20.0 (21/12/2026, PR #69, commit 77c9ecc, sem build própria; publicada junto com a 0.21.0): quatro motores novos no synth
- Pedido do Kalvin (lista "O que falta", modos novos por último): FORMANTES, BANCO DE FILTROS, ACOPLADOS e RUÍDO entram no seletor de motor (OSC MODE 16 a 19), em todas as camadas.
  - FORMANTES: uma excitação (serra, pulso glotal, sopro, sussurro ou coro) passa por 3 formantes de vogal (a tabela do vocoder). OSC CTRL vai de A a E, I, O e U; a tabela escolhe o tamanho da voz (de baixo a criança).
  - BANCO DE FILTROS: 12 ressonadores (harmônico, metal, vidro, sino ou aleatório) tocados por serra e ruído. OSC CTRL = duração e brilho das ressonâncias; a tabela muda o aleatório.
  - ACOPLADOS: 3 osciladores que modulam a fase um do outro, com teto para não virar ruído; a tabela escolhe as razões e a forma escolhe a onda. Roda a 2x/4x com a SOBREAMOSTRAGEM ligada.
  - RUÍDO: branco, rosa, marrom, azul e afinado na nota (OSC CTRL = cor ou ressonância).
- Os sons que já existiam não mudam (kv-golden: os 246 cenários iguais bit a bit; 8 cenários novos para os motores novos). CPU com 12 vozes: 5 a 9% de um núcleo na nuvem, como os outros motores.
- A faixa do OSC MODE foi de 0-15 para 0-19: **recompilar o nó do HISE** (o `kv_engine.h` mudou). Os programas antigos abrem iguais.

## 0.19.1 (21/12/2026, PR #73, commit 0942520, build 169): o que dava para fazer sem o PC
- Pedido do Kalvin ("Faz tudo que nao precisa de pc"). O som não muda: as 510 assinaturas do `kv-golden hashes` são as mesmas, bit a bit.
- **Defeito nos núcleos do processador (desde a 0.18.0), corrigido.** O teste do GitHub desta PR falhou num teste antigo (`pool::tests::cada_trabalho_roda_uma_vez`), e ele falha também no main (20 de 120 rodadas aqui). A causa: quando um núcleo extra se atrasava (o Windows tirou ele por um momento) e o bloco seguinte tinha mais trabalhos que o anterior (por exemplo, uma camada do synth começando a soar depois de um silêncio), esse núcleo podia pegar um trabalho "a mais" com a numeração velha. O trabalho rodava duas vezes no bloco (uma camada calculada em dobro: estalo) ou depois de o bloco ter terminado, com os dados do bloco anterior (podia até fechar o programa). Agora a geração do bloco, a quantidade de trabalhos e o próximo trabalho ficam num número só, que muda de uma vez. Teste novo (`bloco_pequeno_depois_grande_nao_repete_nem_atrasa`, 30 000 blocos alternando 2 e 16 trabalhos): no código antigo falha em 17 de 30 rodadas ("trabalho 2 rodou duas vezes"); no novo, 0 de 150. O som é o mesmo (565 assinaturas iguais, também com 4 núcleos). Não dá para saber daqui se algum estalo já ouvido no PC veio disso.
- **Arquivos Nord estragados não derrubam mais o KV.** Testes novos (`src/fuzz_leitores.rs`) passam pelos leitores milhares de versões estragadas de pianos `.npno`, amostras `.nsmp`, programas `.ns4p` e `.ns3f`, SoundFonts e backups ZIP (cortados em todo tamanho, com bytes e campos trocados) e conferem que nenhum dá pânico nem pede memória absurda. Eles acharam um caso real: um `.npno` com o número de quadros estragado pedia 8,7 GB de memória ao abrir, e o Windows fecharia o KV Stage (o `guard` só pega pânicos, não falta de memória). Agora a reserva fica limitada ao que o arquivo consegue ter. O catálogo (`scan`) também passa sem pânico com backups estragados na pasta.
- **CRC dos backups.** O `kv-nord-info` (vem no `C:\KV\ferramentas`) agora confere o CRC-32 de cada entrada dos backups e pacotes (`.ns4b`, `.ns4pbundle`...) e lista as corrompidas: `C:\KV\ferramentas\kv-nord-info.exe "<pasta NORD>"`. Abrir um timbre continua sem conferir o CRC, para não ficar mais lento.
- **Texto do SETTINGS (pendência da auditoria).** Quando o programa e o motor são de versões diferentes, o aviso agora diz qual dos dois está velho: "o programa e o velho: gere o .exe de novo no HISE" ou "o motor e o velho: rode o build\Atualizar-KV.ps1". Antes mandava sempre atualizar a dll. Só muda o script do HISE; falta gerar o `.exe`.
- **Ficha de CPU (correção 6.8).** `kv-bench ficha` mede cada efeito sozinho e cada voz de cada motor e instrumento; o resultado da nuvem está em [`docs/cpu-ficha.md`](docs/cpu-ficha.md). Nenhum efeito sozinho passa de uns 1,1 ponto de um núcleo; uma nota do synth custa de 0,3 a 0,6 ponto, umas 5 a 10 vezes uma de piano modelado ou de órgão. Não entra no `Testar-KV.ps1` (leva uns 30 minutos).
- **`kv-golden` com um cenário por algoritmo do FM** (plano mestre, seção 9): os 40 do FM-X, os 8 do FM 4 op e os 7 conjuntos de formas do FM 4 op, no fim da lista (agora 301 cenários, 565 assinaturas). O `syn_fmx_alg5` dá o mesmo som do `syn_mode3`, porque o patch padrão já usa esse algoritmo. `kv-golden blocos` com os novos: 330 comparações, nenhuma acima de -90 dB.
- **GitHub compara o som com o último build (correção 6.6).** Cada rodada lista, no resumo, os cenários cujo som mudou desde o último publicado no ramo `builds` (`tools/kv-nord/som_mudou.py`). Só informa: mudança de som de propósito não para o build.
- **`kv-aliasing` com cada motor do synth com o DRIVE no máximo** (plano mestre, seção 9), na nota aguda. Os piores são o FM 4 op e o ADITIVO; os números estão em `docs/motores.md`.
- **Documentos novos:** [`docs/format/README.md`](docs/format/README.md) (formato dos arquivos Nord, escrito a partir do código do KV) e [`docs/motores.md`](docs/motores.md) (o que cada um dos 16 motores do synth é, o que não tenta ser e quanto custa por voz).

## 0.19.0 (20/12/2026, PR #62, commit 0e9ff7f, build 157): marcas de alteração (*)
- Pedido do Kalvin: copiar o conceito das páginas 7 a 9 do manual do OD Stage (seção de programa); ele escolheu começar pelas marcas ("Começa pelas marcas").
- Depois de abrir ou gravar um programa, o KV Stage compara o que está tocando com o programa como foi aberto e marca o que mudou com um asterisco:
  - nome do programa (tela de programas, linha 2): um * por seção mudada (*** = piano, synth e órgão);
  - linhas Piano / Synth / Organ da tela de programas: um * por camada mudada (ou um só, quando mudou algo da seção toda, como ligar/desligar a seção ou os efeitos dela);
  - nome do som da camada escolhida (SELECT) na tela do piano, do synth e do órgão: * quando aquela camada mudou.
- Conta como mudança ligar ou desligar a seção ou a camada, trocar o som ou instrumento dela, ou mexer em qualquer ajuste dela. MASTER LEVEL, efeitos do master, TRANSPOSE, tempo, SOBREAMOSTRAGEM e os ajustes do SETTINGS não contam.
- As marcas somem ao abrir um programa (inclusive LOAD, que desfaz as mudanças) ou gravar (STORE e SAVE PROG).
- Só o script do HISE muda; o motor é o mesmo da 0.18.8 (a dll só muda de número), e o som também.

## 0.18.8 (20/12/2026, PR #61, commit c400010, build 155): versão gravada dentro de cada programa (correção 6.9)
- Pedido do Kalvin ("Pode estudar" o 6.9, depois "Faz a PR").
- Cada programa gravado (STORE, SAVE PROG e IMPORTAR TUDO dos programas Nord) guarda a versão do KV Stage que gravou, junto com os nomes das camadas (painel `KVNames`, campo `ver`). Até aqui o programa não sabia de qual versão vinha: o KV Stage adivinhava pela quantidade de valores salvos (200 antes dos ajustes finos, menos de 410 antes das camadas), o que continua valendo para os programas antigos.
- Ao abrir um programa gravado numa versão mais nova que a instalada, a linha de baixo da tela de programas diz "gravado na versao X: atualize o KV Stage". Os programas de antes da 0.18.8, sem versão, abrem como antes, sem aviso. Gravar de novo um programa antigo põe a versão atual nele.
- Só o script do HISE muda; o motor é o mesmo da 0.18.7 (a dll só muda de número), e o som também.

## Sem versão nova (20/12/2026, PR #60, commit 0aa7a6d): item 6.7 fechado por medição
- Pedido do Kalvin ("Pode estudar" o 6.7, depois "Faz a PR" para fechar por medição). Só documentos: o programa e a dll não mudam.
- Medido na nuvem (dll AVX2, 48 kHz, bloco 480, duas rodadas): o CALOR gasta uns 0,25% de um núcleo (de 0,23% a 0,32%, com qualquer um dos 3 tipos e com os graves no centro) em cada lugar onde está ligado. Ele vem ligado por padrão em 4 lugares (piano, synth, órgão e master), uns 1% no total. A FITA gasta uns 0,15% a 0,20%, e só quando está ligada.
- No PC a SOBREAMOSTRAGEM ECONÔMICA fica em uns 35%: deixar o CALOR e a FITA mais leves com o mesmo som ganharia no máximo meio ponto, então o 6.7 fica fechado por medição, como o A9. Esses números são o começo do 6.8 (CPU de cada efeito e de cada voz).

## 0.18.7 (19/12/2026, PR #59, commit ed3bbb7, build 153): AMP e SOBREAMOSTRAGEM ECONÔMICA mais leves, com o mesmo som
- Teste no PC (20/12, build 153 AVX2, sem `-Limpar` e com o Chrome aberto): som igual nos 510 cenários; 9 OK, 2 ATENCAO (o Chrome aberto e o `diag.txt` ainda da build 149), 0 FALHOU. Comparado com a rodada da 0.18.6 também com o Chrome aberto: tudo + synth A-D na ECONÔMICA, bloco 480, de 40,0% para 35,3%; na MÁXIMA de 44,7% para 47,2% (variação da medida, o notebook esquenta); núcleos soltos 49,5% contra 51,3% presos (empate).
- Pedido do Kalvin ("Pode estudar" deixar os efeitos mais leves do mesmo jeito do synth, depois "Faz a PR").
- A válvula do AMP (sempre a 4x, uma por cadeia) agora faz os canais esquerdo e direito juntos, e o synth na SOBREAMOSTRAGEM ECONÔMICA também (DRIVE e a saturação do circuito a 2x). É a mesma conta, na mesma ordem, em cada canal: as 510 assinaturas do `kv-golden hashes` não mudaram, também na dll AVX2. O órgão tem um canal só nesse ponto e ficou como estava.
- Ganho medido na nuvem, num núcleo, dll AVX2 (média de duas rodadas): tudo + synth A-D na ECONÔMICA, bloco 480, de 36,3% para 32,4% (uns 11% a menos); o mesmo na MÁXIMA, de 43,5% para 42,2% (uns 3%); tudo com o AMP nas 3 seções, de 15,2% para 14,5%. A DESLIGADA não muda.

## Sem versão nova (19/12/2026, PR #58, commit 02552ca, build 151): aviso do Chrome no `Testar-KV.ps1 -Limpar`
- O `-Limpar` escrevia "nao fecharam: chrome" mesmo quando o Chrome fechava: ele olhava a lista de programas só 1 segundo depois de fechar, e o Windows ainda não tinha tirado o Chrome dela. Agora ele espera até 15 segundos, e só avisa "ainda abertos depois de 15 s" se o programa continuar aberto de verdade.

## 0.18.6 (19/12/2026, PR #57, commit 31f35b5, build 149): synth mais leve na SOBREAMOSTRAGEM MÁXIMA, com o mesmo som
- Teste no PC (19/12, build 149 AVX2, com `-Limpar`): som igual nos 510 cenários; 9 OK, 2 ATENCAO, 0 FALHOU. O mais pesado (tudo + synth A-D na máxima, bloco 480) deu 44,7% na primeira rodada (52,3% na 0.18.5); numa segunda rodada logo depois, com o notebook quente, 58,1%. Tocando o som pesado na MÁXIMA, o Kalvin disse que "pode tocar", "tranquilo".
- Pedido do Kalvin (estalo no som pesado com a MÁXIMA; "Pode começar" para o estudo, depois "Faz a PR"). No PC, tocando 24 minutos com tudo ligado e o synth A-D na MÁXIMA, o `diag.txt` deu média de 52% e 3025 blocos acima de 100% (o pior 168%).
- O que o estudo mediu (na nuvem, cenário "PC: TUDO + synth A-D, máxima, bloco 480"): as 4 camadas do synth são quase 70% do trabalho e pesam quase igual. Os picos não vêm das notas novas: nos piores blocos um dos núcleos atrasa e o trabalho dele leva de 2 a 3 vezes mais. Dividir o synth em pedaços menores entre os núcleos ganharia só uns 4% do bloco, então ficou de fora.
- A maior parte isolada é a decimação 4x de cada voz (16% do trabalho). Agora o synth faz os canais esquerdo e direito juntos nos três pontos a 4x de cada voz (osciladores ANALOG, DRIVE e a saturação do circuito), com a mesma conta e na mesma ordem em cada canal. O som é o mesmo, bit a bit: as 510 assinaturas do `kv-golden hashes` não mudaram, também na dll AVX2.
- Ganho medido na nuvem, num núcleo: de 58% para 52% do tempo real; na dll AVX2 (a do PC), de 58,5% para 49,6%, uns 15% a menos. Com os 4 núcleos a medida varia muito na nuvem, de 27% para 22% na média de três rodadas (AVX2). A ECONÔMICA e a DESLIGADA não mudam.
- Sozinho, isso não acaba com o estalo nesse som: no PC a média deve cair de 52% para uns 44%, e os piores blocos ainda passam de 100%. Para esse som, a SOBREAMOSTRAGEM ECO (52% para 42% no teste do PC) ou o buffer de 960 na UR22 continuam valendo.

## 0.18.5 (19/12/2026, PR #56, commit 29928c7, build 147): cenários de teste para todos os instrumentos
- Teste no PC (19/12, build 147, com `-Limpar`): som igual nos 510 cenários; 9 OK, 1 ATENCAO, 0 FALHOU. O mais pesado (tudo + synth A-D na máxima, bloco 480) deu 52,3%, a econômica 42,0% e a desligada 33,9%; núcleos soltos 66,5% contra 73,8% presos.
- Pedido do Kalvin ("podemos colocar mais cenarios para todos instrumentos", depois "Faz a PR"). O `kv-golden` ganhou 75 cenários no fim da lista (agora 246; com as variações, 510 assinaturas, antes 419): os pianos CP-70 e CP-80, que não tinham nenhum; os botões do piano (timbre, compressor, toque, unison, largura, soltura, ressonância, tampo) em cada modelo; os botões do Rhodes e do Wurlitzer no máximo e no mínimo; os captadores e as chaves de tom e a régua MUTE do Clavinet; o calor do piano e do órgão; seis registros de drawbars, as oito combinações da percussão, o clique, o vazamento e os outros quatro órgãos (Vox, Farfisa, Pipe 1 e 2) com tudo puxado; e os efeitos das cadeias do piano e do órgão (modulação, AMP, compressor, delay, reverb e rig), que até aqui só eram testados na do synth. Os 419 de antes ficam onde estavam, e o `Testar-KV.ps1` passa a comparar os 510 (uns 30 s a mais).
- O que os cenários novos acharam (correção 6.5): o CP-70 e o CP-80 mudavam muito com o tamanho do bloco (com bloco 32, a -13 dB do som). Cada parcial da corda parava de ser calculado quando uma estimativa da amplitude caía abaixo de 1e-6, e a estimativa descia sempre o equivalente a 256 amostras por pedaço, mesmo nos pedaços menores; com blocos pequenos as cordas eram cortadas cedo. Agora cada parcial sabe quantas amostras faltam e para na amostra certa com qualquer bloco. O ruído do feltro ao soltar também passou a ser sorteado por nota, como o do Rhodes na 0.18.4. O CP não tinha assinatura antes, então nenhuma assinatura velha muda por isso.
- Clavinet: com a régua MUTE ele mudava com o bloco (-55 dB): o ruído do ataque vinha de um sorteio só que andava 256 números por pedaço, e quando todas as notas silenciavam o sorteio parava, num ponto que dependia do bloco. Agora cada nota tem o seu sorteio, e a nota desliga na amostra em que fica em silêncio. O ruído do ataque é outro: o volume é o mesmo (+0,01 dB), e uma banda muda até 1,5 dB (perto de 4 kHz). Por isso as 9 assinaturas do pno_m4 mudaram; as outras 410 de antes são as mesmas, bit a bit.
- `kv-golden blocos` com os cenários novos: 1476 comparações, nenhuma acima de -90 dB (a pior continua -95,7 dB). Leva 1 min e 10 s.

## 0.18.4 (19/12/2026, PR #55, commit caad722, build 145): o mesmo som com qualquer tamanho de bloco (correção 6.5)
- O HISE e o Windows escolhem o tamanho do bloco (no PC, 480 amostras). O teste novo `kv-golden blocos` renderiza cada um dos 171 cenários com blocos de 32, 64, 100, 128, 480 e 512, com as notas na amostra exata, e compara com o de 256. Antes desta versão, 18 cenários mudavam de verdade com o bloco; o pior, o Rhodes Mk1, a -42 dB do som.
- Volume das camadas: a rampa curta de 10 ms ao ligar, desligar ou mexer no fader de uma camada (piano B, synth B a D, órgão B) andava um passo por bloco, então a forma da rampa mudava com o bloco. Agora ela anda numa grade fixa de 256 amostras contadas desde o início: com blocos de 256 é a rampa de sempre, bit a bit, e com qualquer outro bloco o volume de cada amostra é o mesmo.
- Rhodes Mk1, Suitcase e Wurlitzer (modelados): o ruído curto do martelo e do feltro vinha de um sorteio só para todas as notas, e a ordem em que cada nota pegava os números mudava com o bloco. Agora cada nota tem o seu ruído, e a nota desliga na amostra em que fica em silêncio (antes, no fim de um pedaço de 256). O ruído é outro, com o mesmo volume e o mesmo timbre (diferença de até 0,14 dB por banda), por isso 45 dos 419 cenários do `kv-golden hashes` mudaram de assinatura (os do Rhodes e do Wurlitzer: pno_m1 a pno_m3, tudo e tudo_camadas). O GitHub publica a referência nova junto com a dll, e o resto do som é o mesmo bit a bit.
- Resultado: 1026 comparações, 201 iguais bit a bit e as outras com diferença de no máximo -95,7 dB do sinal (arredondamento de conta e o fim de sons abaixo de -100 dBFS quando uma seção em silêncio para de ser calculada), abaixo do que se ouve. O GitHub roda o teste a cada build e falha se alguma passar de -90 dB.
- Pedido do Kalvin ("Faz a PR", depois do teste da 0.18.3 no PC). A CPU é a mesma.

## 0.18.3 (19/12/2026, PR #54, commit 779856a, build 143): escolher os núcleos do processador (`KV_NUCLEOS_FIXOS`)
- Teste no PC (19/12, build 143, com `-Limpar`): 9 OK, 2 ATENCAO, 0 FALHOU, som igual nos 419 cenários; núcleos soltos 61,1% contra 64,9% presos, então fica desligado (o Windows escolhe). Tocando na MAX com o `.exe` novo: nenhum bloco acima de 100% (o pior chegou a 85,8%), e o Kalvin ouviu tudo limpo. As linhas TAXA (44,1 e 96 kHz) subiram 13 e 28 pontos no fim do teste: o notebook esquenta depois de uns 5 minutos de carga (o mesmo cenário deu 55,9% no começo e 61,1% depois).
- Pedido do Kalvin ("teria como nós decidir quais núcleos vai"). O i7-8550U tem 4 núcleos físicos que o Windows mostra como 8; o motor usa 4 (o do áudio e 3 extras), e o Windows escolhe onde cada um roda, às vezes dois no mesmo núcleo físico.
- `KV_NUCLEOS_FIXOS=1` (desligado se não tiver): cada núcleo extra fica preso num núcleo físico diferente, pulando o primeiro (o Windows e o driver de áudio usam muito ele). O núcleo do áudio continua com o driver e o HISE. O som é o mesmo, bit a bit; muda só onde é calculado. Ligar: `setx KV_NUCLEOS_FIXOS 1` e abrir o KV Stage de novo; desligar: `setx KV_NUCLEOS_FIXOS 0`. Ligado, o `diag.txt` diz "extras presos" na linha do processador.
- `build/Testar-KV.ps1` mede o cenário do PC mais pesado (tudo + synth A-D na máxima, bloco 480) com os núcleos soltos e presos, duas vezes cada, e diz qual ganhou (diferença de 3 pontos ou mais) e o comando para ligar. Também diz se o `KV_NUCLEOS_FIXOS` está ligado.
- Textos corrigidos: o kv-bench, o kv-engine-teste e o relatório diziam "% de um núcleo", mas desde a 0.18.0 o motor usa até 4; agora é "% do tempo real" (100% = gastou o tempo todo). Com `-Limpar`, o aviso dos cenários entre 50% e 80% não manda mais fechar o navegador (já fechou).

## Sem versão nova (19/12/2026, PR #53, commit 42c2bbd, build 141): o teste limpa o PC antes de medir (`Testar-KV.ps1 -Limpar`)
- Pedido do Kalvin depois do primeiro teste no PC (19/12, build 139: 7 OK, 2 ATENCAO, 0 FALHOU, som igual nos 419 cenários, com o Chrome aberto).
- `-Limpar` (novo): antes de medir, ele lista e, depois do Enter, fecha os programas que disputam o processador (navegadores, Teams, Discord, Spotify, WhatsApp, Steam, OneDrive, Dropbox e Zoom), primeiro pedindo para fechar e, depois de 10 s, à força. O HISE e o KV Stage ele não fecha: pede para você fechar, porque podem ter algo sem salvar. Depois liga o plano "Alto desempenho" e o USB sem economia (`Otimizar-Windows.ps1 -SemAbrir`, que `-Desfazer` volta) e espera 20 s. Avisa antes que fechar o navegador fecha também a conversa com o Claude e que o relatório fica salvo.
- Aviso falso corrigido: o teste dizia que o navegador estava aberto por causa do `msedgewebview2` e do `chrome-native-host`, peças que outros programas usam por dentro. Agora ele procura os nomes exatos.
- Novos avisos: Windows Update trabalhando e notebook na bateria (as duas coisas deixam a CPU mais alta).
- Durante o som ele mostra quantos cenários já calculou ("calculando o som: 120 de 419"), porque a etapa leva uns 2 minutos e meio sem mostrar nada.

## Sem versão nova (19/12/2026, PR #52, commit 6e9d34f, build 139): um comando para testar o PC (`build/Testar-KV.ps1`)
- `build/Testar-KV.ps1` roda os testes do PC em ordem e grava um relatório só, `C:\KV\testes\relatorio.txt` (o último), com o resumo no topo e cada item marcado OK, ATENCAO ou FALHOU com o que fazer; a cópia de cada rodada fica numa pasta com a data, junto com os 4 WAV do motor para ouvir. `-Rapido` mede a CPU em 2 s por cenário e pula o serrilhado. Ele não muda nada no KV Stage nem no Windows.
- O que ele confere: as ferramentas e os programas abertos (navegador e HISE deixam as medidas mais altas); o processador (`kv-cpu.exe`); o som deste PC contra o som oficial, bit a bit, em 419 cenários (veja abaixo); a CPU de cada cenário do kv-bench (abaixo de 50% OK, de 50% a 80% ATENCAO, a partir de 80% FALHOU) e quanto subiu desde a rodada anterior (`C:\KV\testes\ultimo-cpu.csv`); o motor completo (kv-engine-teste); o serrilhado (kv-aliasing, só informativo); o `diag.txt` (média de uso do bloco, blocos acima de 100% e se é da mesma build das ferramentas); e se o `KVStage.exe` é mais velho que os scripts (sinal de que falta gerar o `.exe` no HISE).
- Com AVX2 ele mede com o kv-bench e o kv-golden feitos para AVX2, o mesmo código da dll que o atualizador instala.
- `kv-golden hashes` (novo) escreve uma assinatura (FNV-1a de 64 bits) do som de cada cenário. O GitHub gera a referência a cada build, confere que a versão AVX2 dá exatamente as mesmas assinaturas e publica `kv-nord/golden-ref.txt` e `kv-nord/avx2/kv-golden.exe` e `kv-bench.exe`. O atualizador baixa esses três e grava `C:\KV\ferramentas\versao.txt`, e no fim mostra o comando do teste.
- Mais cenários (pedido do Kalvin): o kv-golden ganhou 12 cenários no fim da lista (os 7 motores do synth que faltavam, roubo de vozes com POLIFONIA 4, synth, órgão e efeitos com os valores no limite, e tudo com todas as camadas, synth A-D incluído), agora 171. O `kv-golden hashes` também faz variações de 31 deles (tudo, motores do synth, órgão com Leslie, pianos, AMP, VOCODER, master) com a SOBREAMOSTRAGEM ECO e MAX, a 44,1 e 96 kHz e com blocos de 32, 64, 480 e 512: 419 no total, 1 min e meio na nuvem. Os 159 cenários de antes dão as mesmas assinaturas de antes, e a dll AVX2 dá o mesmo som nos 419.
- O kv-bench ganhou 9 cenários no fim: tudo com o synth A-D a 48 kHz com blocos de 480 (como o PC toca) na MAX, ECO e DESLIGADA e com o VOCODER; a 44,1 e 96 kHz; com blocos de 64 e 128; e 32 notas em 16 vozes (roubo). Os cenários de antes medem o mesmo de antes. No relatório, os de outra taxa e de bloco menor (TAXA e BLOCO) só informam e não entram na nota.
- GitHub: `actions/checkout@v5` e `actions/upload-artifact@v6`, que rodam no Node.js 24 (o aviso "Node.js 20 is deprecated" sai do build; o Node.js 20 foi tirado dos runners em 23/09/2026).
- O programa e o som são os mesmos, por isso a versão continua 0.18.2.

## Sem versão nova (19/12/2026, PR #51, commit dd9b029, build 135): teste de AVX2 direto no processador
- O atualizador da PR #50 perguntava ao Windows (`IsProcessorFeaturePresent(40)`) se o processador tem AVX2. No PC (Intel Core i7-8550U) o Windows respondeu sim e a dll AVX2 foi instalada, mas essa pergunta diz "não" em algumas versões antigas do Windows 10 mesmo quando o processador tem AVX2. Agora quem responde é um programa novo, `kv-cpu.exe` (publicado junto com as ferramentas no ramo `builds`), que pergunta direto ao processador (CPUID) e confere se o Windows aceita AVX (XGETBV). Ele confere tudo o que a dll AVX2 usa (AVX, AVX2, FMA, BMI1/2, F16C, LZCNT, MOVBE, XSAVE) e escreve `avx2: sim` ou `avx2: nao (falta ...)`. O atualizador mostra o nome do processador e essa resposta antes de trocar a dll; a pergunta ao Windows fica só de reserva, se o `kv-cpu.exe` não baixar ou não rodar. O GitHub roda o `kv-cpu.exe` a cada build. O programa e o som são os mesmos, por isso a versão continua 0.18.2.

## Sem versão nova (19/12/2026, PR #50, commit b34ba3a, build 133): dll AVX2 automática no atualizador
- `build/Atualizar-KV.ps1` confere se o processador tem AVX2 (pergunta ao Windows) e, se tiver, instala a `kv_nord.dll` feita para AVX2, que o GitHub já publicava em `kv-nord/avx2/` mas só era usada com a opção `-Avx2`. Medido na nuvem num núcleo (`KV_NUCLEOS=1`): "TUDO + todas as camadas" de 30,2% para 27,9%, "IR: TUDO + IR nos 3 AMPs e na Leslie" de 21,2% para 18,8%, "OS: só órgão, máxima" de 11,3% para 10,2%; os cenários leves ficam iguais. O som é o mesmo bit a bit: kv-golden 159 de 159 idênticos entre as duas dlls, com a SOBREAMOSTRAGEM DESLIGADA e na MÁXIMA. `-SemAvx2` volta para a dll comum; `-Avx2` continua forçando a AVX2. A linha da dll na saída do atualizador diz qual foi instalada, e o `diag.txt` e o SETTINGS mostram "AVX2" no fim da linha do motor. O programa e o som são os mesmos, por isso a versão continua 0.18.2.
- Avaliação do documento "KV Stage — Instruções de Implementação (Performance + Qualidade)": medido com o kv-bench e o callgrind no cenário "só synth (A-D), máxima". O tempo de áudio vai para os efeitos de cada seção (AMP sobreamostrado, atrasos) e para as vozes do synth; misturar, aplicar ganho e zerar buffers não aparecem na medição (o compilador já faz isso com SIMD na dll AVX2). As bandas do EQ e do AMP ficam em série (a saída de uma entra na outra), então não dá para calcular 4 ou 8 bandas juntas como o documento sugere. Somar o filtro da sobreamostragem em 8 partes (SIMD) não ganhou tempo medido e mudaria o som no último bit, por isso ficou de fora. Unison (até 4 vozes com DETUNE), IR de corpo do piano e do CP (`PianoBodyIR`) e o equilíbrio dos microfones da Leslie (`LeslieMics`) já existem.

## 0.18.2 (19/12/2026, PR #49, commit 1a95dfe, build 131): ASIO ocupado pelo navegador: tenta de novo e passa para o Windows Audio com aviso
- ASIO ocupado sem deixar o KV Stage mudo. No PC, com o navegador usando a UR22 pelo Windows, o driver ASIO não abre ("ASIO could not be opened") e o programa ficava sem som até fechar o navegador e abrir o KV de novo. Agora o script confere a cada 1,5 s se o áudio está aberto. Se o ASIO falhar, ele tenta o ASIO mais uma vez; se falhar de novo, passa para o "Windows Audio" (que divide a placa com o navegador) na UR22 (ou outra placa Steinberg/Yamaha), a 48000 Hz e com bloco de 480 quando a placa oferece, e mostra o aviso na tela do programa. Na próxima abertura ele tenta o ASIO primeiro. No SETTINGS, ao lado de AUDIO, aparece o driver e a placa em uso (ou o aviso), e o botão TENTAR ASIO volta para o ASIO quando o navegador largar a placa. Quem escolhe o Windows Audio no SETTINGS por conta própria não é mudado. O Windows Audio tem um pouco mais de atraso que o ASIO, por isso é só a reserva. Só os scripts do HISE mudam (`hise/Scripts/KVMotor.js`); entram no programa quando o `.exe` é gerado de novo no HISE. O motor e o som são os mesmos.

## 0.18.1 (19/12/2026, PR #48, commit 2a28dc6, build 129): `diag.txt` com versão, núcleos e trabalhos dos núcleos extras
- O `diag.txt` passa a dizer qual motor está rodando e se os núcleos extras ajudam. Duas linhas novas logo abaixo da primeira: `versao:` (a mesma linha da tela SETTINGS: versão do motor, build do GitHub, commit, data e AVX2) e `processador:` (quantos núcleos o Windows mostra e quantos o motor usa, 1 do áudio mais os extras; com `KV_NUCLEOS` ligado, o valor aparece entre parênteses). E uma linha nova no fim: `trabalhos no ultimo segundo:`, com quantos trabalhos do bloco (camadas do synth, órgão, piano) a thread de áudio fez e quantos os núcleos extras fizeram. Se os extras ficarem em 0%, o Windows não está dando tempo a eles e o motor roda como antes, num núcleo só. O motivo: no PC, na 0.18.0 e na MAX com tudo ligado (138 s), os blocos acima de 100% caíram de 101 para 6, mas a média ficou em 43,1% (na 0.17.2 era 40,6%), e o `diag.txt` não mostrava se a divisão estava ligada. Contar os trabalhos é só somar um número por trabalho, sem pedir memória na thread de áudio. O som não muda; teste novo `versao_e_nucleos_no_diag`. Só a `kv_nord.dll` muda.

## Sem versão nova (18/12/2026, PR #47, commit 6e38142, build 127): otimizador do Windows
- `build/Otimizar-Windows.ps1`: comando para rodar antes de tocar no PC. Guarda como o Windows está, liga o plano de energia "Alto desempenho", desliga a suspensão seletiva do USB nesse plano (a UR22 não é desligada para economizar energia), avisa se o navegador, o Windows Update ou a bateria podem atrapalhar, e abre o KV Stage com prioridade ALTA. Com `-Desfazer` volta o plano de energia e o USB como estavam. Não precisa ser administrador, não fecha nenhum programa e não apaga nada. O GitHub agora confere a sintaxe de todos os scripts `.ps1` de `build/`. O programa e o som são os mesmos, por isso a versão continua 0.18.0.

## 0.18.0 (18/12/2026, PR #46, commit d45bf3a, build 125): Motor dividido entre os núcleos do processador (A11, chiado na MAX)
- Motor dividido entre os núcleos do processador. No PC, com a SOBREAMOSTRAGEM na MAX e todas as camadas de cada seção ligadas, às vezes saía um chiado rápido, mais quando o navegador pesava. O `diag.txt` do PC mostrou o motivo: o motor rodava num núcleo só, e 101 blocos de áudio passaram de 100% do tempo (o pior chegou a 167%). Agora cada bloco é dividido em trabalhos que rodam ao mesmo tempo: cada camada do synth (A a D), o órgão inteiro e o piano inteiro. O resto do synth (VOCODER, AMP, efeitos) e o master continuam na thread de áudio do HISE, que também pega trabalhos e nunca espera um trabalho que ainda não começou: se o Windows atrasar os núcleos extras, o bloco sai como antes. Os núcleos extras (até 3: o processador menos um) dormem entre os blocos e, no Windows, pedem a prioridade de áudio (MMCSS "Pro Audio"). Medido na nuvem (4 núcleos), em % do tempo real: tudo com as 4 camadas do synth na MAX, de 68,0% para 27,8%; "TUDO + todas as camadas", MAX de 54,2% para 23,9% e ECO de 41,6% para 21,6%; "TUDO" sem sobreamostragem de 20,5% para 13,7%. No cenário mais leve (só o piano elétrico) a divisão custa 0,4 ponto (1,0% para 1,4%). O som é o mesmo bit a bit: kv-golden 159 de 159 idênticos à 0.17.2 com a SOBREAMOSTRAGEM DESLIGADA, ECO e MAX, e o teste novo `nucleos_extras_dao_o_mesmo_som_bit_a_bit` compara 0, 1 e 3 núcleos extras com tudo ligado. O teste sem alocação passa a contar também o que os núcleos extras fazem. Para medir num núcleo só (como antes): `KV_NUCLEOS=1` no kv-bench. Cenários novos no kv-bench: "OS: TUDO + synth A-D, máxima" e cada seção sozinha no mesmo cenário. Só a `kv_nord.dll` muda; os scripts e os 801 parâmetros são os mesmos.

## 0.17.2 (18/12/2026, PR #45, commit a73d7b1, build 123): Sem estalo ao trocar a SOBREAMOSTRAGEM tocando (A10, achado no PC)
- Sem estalo ao trocar a SOBREAMOSTRAGEM tocando (DESL / ECO / MAX, em EDITAR > MASTER > QUALIDADE). Quem ouviu foi o Kalvin no PC, na 0.17.1; o estalo já existia antes (0.17.0 igual). A causa: a troca muda o caminho do som de uma vez (outros filtros, outro atraso) e os filtros novos começam vazios, então a onda pulava. Medido com o synth tocando um acorde: trocar de ECO ou MAX para DESLIGADA saltava cerca de 8 vezes o passo normal da onda. Agora o motor abaixa o volume em 5 ms, faz a troca no silêncio, espera 3 ms os filtros novos encherem e volta o volume em 5 ms (uma pausa de ~13 ms, sem estalo). Teste novo `trocar_a_sobreamostragem_tocando_nao_estala_no_motor` (synth e órgão, 6 trocas seguidas: nenhum salto maior que 1,5 vez o normal). Fora da troca, nada muda: kv-golden 159 de 159 idênticos bit a bit à 0.17.1, com a SOBREAMOSTRAGEM desligada e em ECO; CPU igual. Só a `kv_nord.dll` muda.

## 0.17.1 (18/12/2026, PR #44, commit 418daca, build 121): Seções e camadas alinhadas no tempo (A5, correção 6.2)
- Seções e camadas alinhadas no tempo (correção 6.2 do plano da auditoria). A sobreamostragem e a válvula do AMP atrasam o som um pouco (36 amostras a 4x, 31 a 2x, 0,65 a 0,75 ms a 48 kHz), e esse atraso varia por caminho: o órgão com a SOBREAMOSTRAGEM ligada, cada camada do synth conforme o motor, o DRIVE e a saída, e cada cadeia de efeitos com o AMP ligado. Antes, quando piano, órgão e synth tocavam as mesmas notas, cada um saía num tempo diferente e a soma ficava com buracos no médio (no kv-golden, cenário "tudo" com ECONÔMICA: -3 dB em 403 Hz). Agora o motor mede o atraso de cada caminho ligado e segura os mais rápidos até o mais lento, separado em duas partes: as fontes (cada camada antes dos efeitos) e as cadeias de efeitos. Só os caminhos que tocam contam, então uma seção sozinha ou tudo DESLIGADO sem AMP não ganha atraso nenhum. Quando o atraso precisa mudar (ligar uma camada, trocar a SOBREAMOSTRAGEM, ligar o AMP), a troca é feita com uma passagem suave de 10 ms, sem estalo. Medido: SOBREAMOSTRAGEM DESLIGADA, 159 de 159 cenários do kv-golden idênticos bit a bit ao 0.17.0; ECONÔMICA, 158 de 159 idênticos e o "tudo" sem os buracos no médio (+3,3 dB em 403 Hz, de volta). CPU igual (kv-bench "TUDO, máxima" 47,6% antes, 47,8% depois). Testes novos: `atraso_alinha_as_secoes_pelo_caminho_mais_lento`, `atraso_alinha_as_cadeias_com_amp` e os de `latcomp.rs`. Só a `kv_nord.dll` muda; os scripts e os 801 parâmetros são os mesmos.

## 0.17.0 (17/12/2026, PR #42, commit 158bcb8, build 119): Válvula do AMP sempre a 4x (A3, correção 6.1)
- Válvula do AMP das cadeias de efeitos sempre a 4x (correção 6.1 do plano da auditoria): antes ela só rodava a 4x com a SOBREAMOSTRAGEM em ECONÔMICA ou MÁXIMA, e com a SOBREAMOSTRAGEM DESLIGADA (o padrão) as notas agudas com drive alto ganhavam um chiado metálico (serrilhado). Medido com o kv-aliasing, lá 6 (1760 Hz) a 48 kHz, válvula com drive no máximo: de -66 dB para -90 dB abaixo do sinal (inaudível). O volume e o timbre ficam iguais: no kv-golden, os cenários com o AMP mudam menos de 0,03 dB em qualquer banda, e os outros 154 de 159 saem idênticos bit a bit. Custo: com as 4 cadeias de efeitos cheias, cerca de 1 ponto a mais de um núcleo (o `kv-engine-teste` foi de ~14% para ~15% aqui). A cadeia com o AMP ligado passa a sair 36 amostras (0,75 ms a 48 kHz) depois das outras, o mesmo que já acontecia com a SOBREAMOSTRAGEM ligada; alinhar esse atraso entre as seções é a correção 6.2. Só a `kv_nord.dll` muda; os scripts e os 801 parâmetros são os mesmos.

## 0.16.3 (17/12/2026, PR #41, commit 9d08a17, build 117): Coluna SYN D atrás dos menus, pela ordem das peças no projeto do PC (causa real)
- Coluna SYN D atrás do EDITAR e do SETTINGS, sem sumir. A causa: o projeto do HISE no PC guarda a lista das peças do painel em `XmlPresetBackups/KVStageUIData/KVStageDesktop.xml` (a peça que vem depois na lista fica na frente). Essa lista é de 15/12 e não tem as 5 peças da coluna SYN D (fader, ON/OFF, SELECT e os 2 LEDs), então o HISE as punha no fim, depois do SETTINGS. O `build/Atualizar-KV.ps1` agora põe essas 5 peças logo antes do EDITAR nessa lista (guarda o arquivo antigo no backup; não mexe se já estiverem no lugar). O esconder da 0.16.2 saiu: a coluna continua visível, atrás dos menus. Só os scripts e o atualizador mudam; o som e o motor são os mesmos.

## 0.16.2 (17/12/2026, PR #40, commit 9688bc3, build 115): Coluna SYN D escondida com os menus abertos (segunda tentativa)
- Coluna SYN D escondida enquanto o EDITAR ou o SETTINGS está aberto: no PC, mesmo com a 0.16.1, a coluna SYN D (fader, ON/OFF, SELECT e LEDs) continuava aparecendo na frente do menu. Agora essas 5 peças somem quando um dos dois painéis abre e voltam quando fecha, seja qual for a ordem guardada no projeto do HISE. O fader e os botões guardam o valor; só deixam de aparecer. Só os scripts mudam; o som e o motor são os mesmos.

## 0.16.1 (17/12/2026, PR #39, commit 95aa694, build 113): SETTINGS sempre na frente (primeira tentativa para a coluna SYN D)
- SETTINGS por cima de tudo: no PC, a coluna SYN D (fader, ON/OFF, SELECT e LEDs) aparecia na frente do menu SETTINGS, porque o projeto do HISE no PC guardou essas peças numa ordem antiga. Agora o SETTINGS fica sempre na frente (`setZLevel("AlwaysOnTop")`) e as páginas EDITAR na frente do painel (`setZLevel("Front")`), seja qual for a ordem guardada. Só os scripts mudam; o som e o motor são os mesmos.

## 0.16.0 (17/12/2026, PR #38, commit ac442ab, build 111): Synth com 4 colunas (SYN A a D)
- Painel do synth com 4 colunas: SYN A, B, C e D, cada uma com fader, ON/OFF e SELECT (LED vermelho e verde). Era a versão feita só no PC em 15/12 (estava no pacote V4 da raiz, `Scripts/KVInterface.js` e `Images/kv/bg.png`), agora no projeto do HISE (`hise/`). O fundo `bg.png` passa a ter as 4 colunas (só a área das colunas do synth muda). Antes, a camada D dividia a 3ª coluna com a C (apertar SELECT da C de novo trocava a coluna para a D); isso saiu, cada camada tem a sua coluna. Os programas Nord continuam abrindo com a D desligada. O som e o motor não mudam.

## 0.15.1 (17/12/2026, PR #37, commit e39f6ff): Teclado de 88 teclas ocupando o quadro inteiro; botões de efeito que não mudavam nada
- Teclado da tela: o HISE desenhava um teclado menor (6 oitavas, baixo) no meio do quadro, por cima das 88 teclas do desenho do fundo. Era a opção `DefaultAppearance` ligada, que faz o HISE ignorar o tamanho pedido. Agora o teclado de 88 teclas ocupa o quadro inteiro, e a altura subiu de 119 para 122 para cobrir a faixa do desenho que aparecia embaixo. Testado no PC em 16/12. Só o desenho muda; o som e o motor são os mesmos.
- Botões de efeito e arrastar valor nas telas: não mudavam nada e o console do HISE enchia de "KVMotor.js (607): Cannot assign to this expression". A conta que passa a posição do botão para o valor mudava um parâmetro da própria função, o que o HISE não deixa. Agora ela usa uma cópia local. Vinha desde a primeira versão no Git (já estava assim no PC).

## 0.15.0 (17/12/2026, PR #36, commit 4a0dbb6, build 106): Ferramentas de medir no PC (`kv-bench`, `kv-golden`, `kv-aliasing`), tempo por bloco no `diag.txt`, atualizador `build/Atualizar-KV.ps1`
- Ferramentas de medir no PC publicadas no ramo `builds`, ao lado da `kv-engine-teste.exe`: `kv-bench.exe` (quanto de um núcleo o motor usa em cada cenário pesado), `kv-golden.exe` (grava cenários fixos e compara o som de duas versões) e `kv-aliasing.exe` (mede o serrilhado de cada estágio). São as da Etapa 5 do plano da auditoria.
- O `diag.txt` mostra o tempo que o motor leva em cada bloco de áudio: médio e pior do último segundo, quanto isso é do tempo que o bloco tinha (100% = o motor sozinho gastou o bloco todo, sem sobrar nada para o HISE) e quantos blocos passaram de 100% desde que o programa abriu, com o pior uso. Medido na fronteira com o HISE, sem pedir memória na thread de áudio. O som não muda.
- `build/Atualizar-KV.ps1`: atualiza o PC de uma vez (puxa o main em `C:\KV\kv-stage`, guarda a dll e os scripts atuais em `C:\KV\backup`, baixa a `kv_nord.dll` do ramo `builds`, copia os scripts do HISE, baixa as ferramentas para `C:\KV\ferramentas` e avisa se o nó do HISE precisa ser recompilado). Para se algo estiver fora do lugar, sem apagar nada. O GitHub confere a sintaxe do script a cada PR.

## 0.14.0 (16/12/2026, PR #35, commit 727397a, build 104): Fim da lentidão no silêncio (A1) e proteção de pico (A2)
- Motor mais leve no silêncio: com a FITA ou o TRAFO ligados no master, depois de soltar as notas, cada bloco de áudio levava até 17 vezes mais tempo (números minúsculos, os "denormais", que o processador calcula devagar). Agora o processador zera esses números enquanto o motor calcula (FTZ/DAZ, só durante o bloco do motor) e os filtros da fita e do trafo também os limpam. Medido: silêncio depois de tocar com FITA, TRAFO e CALOR ligados, de ~183 para ~12 µs por bloco de 64. O som não muda: no kv-golden, todos os cenários que ficam abaixo de -1 dBFS saem idênticos ou com diferença abaixo de -149 dB.
- PROTEÇÃO DE PICO no fim do master: quando a soma passa de -1 dBFS, o volume abaixa sozinho (sem atraso; desce em ~1 ms e volta em ~150 ms) e a saída nunca chega a 0 dBFS. Abaixo de -1 dBFS não faz nada. Fica sempre ligada e não tem parâmetro novo (continuam 801). Antes, um acorde de 10 notas forte com piano, synth e órgão chegava a +5 dBFS e a placa cortava seco. Custo: 0,006% de um núcleo quando não age e 0,05% quando está segurando.

## 0.13.0 (15/12/2026, PR #27, commit 973f7b8)
- Plano mestre: quadro do que já existe e do que dá para fazer, item por item, em `docs/plano-mestre-status.md`.
- Cada parâmetro do motor tem um tier (macro do palco, painel do palco, só na edição fina, escondido), em `tools/kv-nord/src/param_meta.rs` e no `params.json`. Só informação: o som é o mesmo (kv-golden 159/159 idênticos).
- Teste que impede preset antigo de quebrar: a tabela de parâmetros da 0.12.0 fica congelada em `tools/kv-nord/compat/` e nenhum parâmetro pode mudar de nome ou de lugar.
- As ferramentas `kv-biblioteca`, `kv-nord-info` e `kv-nord-teste` usam a pasta do KV pela `KV_ROOT` (padrão `C:\KV`), sem caminho fixo do seu usuário.
- README novo, com o que o KV Stage é hoje.

## 0.12.0 (15/12/2026, PRs #24, #25, #26 e #9, commit 4ce0f19)
- Listas nas telas, como no OD Stage: clicar no meio de uma frase abre a lista dentro da própria tela, no nível daquela linha (bancos e programas, bibliotecas e pianos, grupos e sons do synth e do órgão, motores, vozes FM e modelos). ◀ volta um nível, a lupa busca em tudo da seção mostrando de onde é cada item (banco, biblioteca, bundle, grupo), o item que está tocando fica aceso e a estrela marca favoritos, que aparecem no alto da lista. As pontas da frase continuam sendo as setas < >.
- EDITAR com knobs maiores: cada página usa o maior tamanho que cabe sem cortar nada (master 64, piano elétrico 60, piano e órgão 58, com o IR do corpo ao lado; as páginas muito cheias ficam como antes).
- Rodas de pitch e mod com marca da posição e seta para onde a roda de pitch está indo.
- Teclado de 88 teclas (A0 a C8) no lugar das teclas desenhadas, sem a caixa cinza.
- SOBREAMOSTRAGEM no EDITAR do master (DESLIGADA, ECONÔMICA, MÁXIMA) contra o serrilhado, com medidas em `docs/P0-sobreamostragem.md`; correções no FM 2 e 4 op (#26).
- IRs no EDITAR de cada motor, com o IR do corpo do piano (#9).
- Pasta do KV pela variável `KV_ROOT`, checagem dos scripts do HISE no GitHub, wavetables e granular sem travar o áudio e o synth dos programas do Stage 3 (#25).

## 0.11.0 (15/12/2026, PR #22, commit c1dbf91)
- Programas do Stage 4 trazem o envelope do filtro (ataque, decaimento, soltura), a afinação fina, o arpejador (liga, modo Arp/Poly/Gate e velocidade) e os morphs da roda, do aftertouch e do pedal (corte, ressonância, OSC CTRL, envelope do filtro, LFO e volume da camada), pelo levantamento dos 384 programas em `docs/ns4p-formato.md`. Direção e oitavas do arpejo ficam neutras (para cima, 1 oitava) até serem conferidas; a escala da afinação fina e da velocidade do arpejo é aproximada.
- O MORPH do volume agora soma ao fader da camada (como no Nord: leva o volume de um valor a outro, inclusive a partir de zero).

## 0.10.0 (15/12/2026, PR #20, commit 35c628d)
- As páginas de cada instrumento no EDITAR do synth ganharam os ajustes novos do motor, com os nomes do painel original: anel do CS-80 (RING MODULATOR), passa-altas (CS-80, MS-20, Jupiter-8, Juno-106, Odyssey), 2º oscilador e ruído (Minimoog, Prophet-5, Jupiter-8, OB-X, MS-20, Odyssey), envelope próprio do filtro, acompanhamento do teclado, DETUNE do uníssono, TOUCH RESPONSE do CS-80, ACCENT e slide só ligado do 303, arpejo no TEMPO.
- EMPRESTAR também oferece esses blocos (o anel do CS-80 vai para qualquer instrumento); ao TIRAR, o ajuste emprestado volta ao neutro.
- Escolher o instrumento põe o que o original tinha: sem força da nota nos que não tinham, prioridade da nota grave no Minimoog, slide só nas notas ligadas no 303. Dá para mudar depois.

## 0.9.0 (15/12/2026, PRs #15 e #18, commit b3e29a2)
- Synth com o que os clássicos têm: DETUNE do uníssono (5 a 15 cents), envelope do filtro separado, anel do CS-80, sync do P5 pelo envelope, acento e slide do 303, DUO do Odyssey, 2º oscilador, sub, ruído, passa-altas, drive, acompanhamento do teclado, força da nota e afinação fina; grão do FM ligado nos DX (#15).
- Leitura dos programas do Stage 4 corrigida: ondas WAVE, filtro LP+HP e uníssono (#15).
- Página CLASSICOS no EDITAR do synth (#15).
- Amostras Nord do synth passam pelo filtro, envelopes, LFO, vibrato, glide e uníssono, como no Stage 4 (#18).
- Arpejador no TEMPO (1/4 a 1/32) e MORPH: roda, aftertouch e pedal movem corte, ressonância, OSC CTRL, envelope do filtro, LFO e volume; página MORPH / ARPEJO (#18).

## 0.8.0 (15/12/2026, PR #16, commit 3809cc3)
- SETTINGS mostra a versão do programa e o build do motor que está rodando, e avisa quando a `kv_nord.dll` é de outra versão.
- Começa a numeração das versões, com este histórico.

## 0.7.0 (15/12/2026, PR #14, commit 1f45dba)
- EDITAR do synth por instrumento: seletor INSTRUMENTO com LIVRE e 16 clássicos, nomes do painel original e bloco do filtro conforme o modelo.
- EMPRESTAR: duas vagas para blocos de outro instrumento, com a etiqueta de origem, a marca HIBRIDO e o botão TIRAR.
- Caráter, vocoder, AMP e efeitos do synth na página SAIDA / AMP / VOCODER.

## 0.6.0 (14/12/2026, PR #13, commit 3df45cb)
- STORE, SAVE PROG e LOAD com confirmação, como no Nord, e nome em cada programa.
- Knobs menores nas páginas EDITAR, com os nomes inteiros.

## 0.5.0 (14/12/2026, PR #12, commit 1ea9fa8)
- Janela ajustável arrastando o canto de baixo à direita.
- Letreiro das telas maior e em negrito.

## 0.4.0 (14/12/2026, PR #11, commit 91bfb0e)
- As setas das telas trocam banco, programa, timbre e biblioteca.

## 0.3.0 (14/12/2026, PR #10, commit 6692308)
- Mais robustez: testes em cada PR, erros do motor sem fechar o programa e menos estalos.

## 0.2.0 (14/12/2026, PRs #2 a #8, commit fdb23b9)
- Pianos elétricos Yamaha CP-70 e CP-80 (#2).
- Pasta NORD nos painéis: timbres, backups, amostras no synth e programas Nord (#3).
- Synth com filtros e motores dos clássicos dos anos 70 a 90 e 66 presets (#4).
- Efeito por camada, zonas, 4ª camada do synth, arpejador, outras fontes de amostras, programas do Stage 3 e microfone do vocoder (#5).
- Motor mais leve no synth (#6).
- EDITAR com uma página para cada módulo (#7).
- IR de gabinete e da Leslie, com pastas de IR organizadas (#8).

## 0.1.0 (até 14/12/2026, PR #1, commit 20c5bd6)
- Base do KV Stage: piano, órgão, synth (com FM-X de 8 operadores e bancos do DX7), efeitos e Modo Show.
- Motor com cerca de 1/3 menos CPU nos efeitos e timbres (#1).
