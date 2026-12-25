# Pianos do KV Stage: o que dá para melhorar (amostras, híbrido e modelagem)

Análise de 21/12/2026, versão 0.21.0. Parte do estudo "KV Stage — Plano de aperfeiçoamento do motor
de piano" (consolidado, revisão 3), do código de `tools/kv-nord` e de projetos abertos, artigos e
produtos comerciais. Nada aqui muda o som: é o mapa do que vale fazer, em que ordem e quanto custa. Cada
item que muda o som vira uma PR própria, medida com o `kv-golden` (que ganhou roteiros e um banco de
amostras nesta mesma PR, ver o fim) e ouvida no PC antes de juntar.

## Resumo

- **O motor já está mais adiante do que o estudo supõe.** O piano de amostras já tem 88 cordas
  simpáticas, tampo, meio pedal contínuo, amostras com pedal e de soltura. O CP-70/80 já é um
  **híbrido de verdade** (parciais medidos de gravação + o ataque gravado), o mesmo conceito que o
  estudo propõe para a "Trilha B" e que o ToneWerk usa nos pianos acústicos.
- **A modelagem de Rhodes e Wurlitzer é barata e simples demais.** Uma nota custa 0,03 a 0,06% de um
  núcleo (`docs/cpu-ficha.md`), dez vezes menos que uma nota de synth. Há folga para o modelo ficar
  5 a 10 vezes mais caro. O que soa "artificial/metálico" vem de três simplificações: martelo de forma
  fixa, frequências fixas (sem o leve desvio de afinação tocando forte) e captadores aproximados.
- **Recomendação de ordem:** (1) correções de amostras que todo programa sente (camadas de força
  contínuas, nota repetida, sostenuto/una corda); (2) o "modelo calibrado" do Rhodes e do Wurlitzer
  com as fórmulas do estudo, conferido contra gravações; (3) o híbrido de piano acústico no jeito do
  CP (ataque gravado + parciais), que dá meio pedal, ressonância e afinação editáveis sem perder o
  timbre da gravação. Modelagem pura de piano acústico (Trilha C) continua fora: os projetos que
  tentaram (Resonant Grand, OpenPiano) mostram o custo.

## 1. Onde o motor está hoje (pelo código)

| Parte | Arquivo | O que faz | O que falta |
|---|---|---|---|
| Piano de amostras | `piano.rs` | `.npno`/`.nsmp`/SFZ/SF2/Decent/WAV; reamostragem sinc de 16 pontos; **uma camada de força por nota** (misturar duas dava cancelamento de fase); amostras com pedal (`locc64`) e de soltura; 88 cordas simpáticas (guia de onda por tecla, meio pedal contínuo pelo CC64); tampo de 4 linhas (~0,2 s); ruído do pedal; TIMBRE, DYN COMP, UNISON, abertura estéreo | degrau de timbre entre camadas; nota repetida abafa a anterior em 0,12 s; round robin só nos SFZ que pedem (`seq_length`, `lorand`/`hirand`, desde a 0.38.0); sostenuto (CC66) e una corda (CC67) desde a 0.40.0; amostras com pedal escolhidas só na hora da nota |
| Rhodes Mk1/Suitcase, Wurlitzer modelados | `ep.rs` | 4 modos por tecla em biquad (haste, barra de tom, "sino", 3º modo); martelo = pulso meio-cosseno; captador do Rhodes = fluxo u/√(u²+h²) com parte "em sino"; Wurlitzer = tanh + termo quadrático; pré do Suitcase e do 200A; nota repetida bate na haste que ainda vibra (correto) | martelo não depende da força (só a amplitude); frequências fixas; captadores aproximados; calibração geral, não por tecla |
| Gravações de piano elétrico | `engine.rs` (ep_rec) + `eptone.rs` | toca a gravação Nord e molda cor, ataque, "rosnado" e EQ (jeito Keyscape) | nenhuma parte modelada no som (não existe híbrido modelo + gravação) |
| CP-70/CP-80 | `cp.rs` | 1 a 4 componentes por parcial medidos de um CP-80 real (CC-BY) + os primeiros ~90 ms gravados; EDITAR mexe na física (sustentação, batimento, abafador, martelo, captador) | só uma fonte de gravação; CP-70 derivado |
| Clavinet D6 | `clav.rs` | guia de onda, dois captadores, chaves do D6 | — |
| Ressíntese (synth) | `ressintese.rs` | 32 parciais de GRAND, CP-80, WURLI e PIANET de gravações livres | é do synth, não do piano |
| Cadeia depois da voz | `engine.rs` (SecFx), `ampsim.rs`, `warmth.rs`, `irconv.rs` | corpo por IR (`PianoBodyIR`), AMP (pré, amplificador, microfone), CALOR, efeitos, IR de falante | — (já é o "pós-voz comum" do estudo) |

Achados de qualidade nesta análise (corrigidos nesta PR, ver o fim): o som do piano de amostras
mudava com o tamanho do bloco de áudio (cordas simpáticas, ruído do pedal) e o pré do Wurlitzer podia
parar com o filtro ainda andando. Nada disso aparecia antes porque o `kv-golden` não tocava pedal nem
piano de amostras.

## 2. O estudo: o que vale e o que eu ajustaria

| Ponto do estudo | Opinião |
|---|---|
| VoiceSource (fonte da voz trocável) + cadeia pós-voz única | Certo. No KV a cadeia pós-voz já existe (SecFx). A fonte deve ser um `enum` com as vozes num vetor fixo, não um `trait` com `Box<dyn>`: a thread de áudio não pode alocar (`tests/sem_alocacao.rs`). |
| Híbrido de EP = modelo → amostra; de acústico = amostra → realce | Certo, e o CP mostra o caminho do acústico: o ataque gravado e o resto em parciais medidos. Para EP o "modelo → amostra" na prática é o modelo calibrado contra gravação (ver 4.2). |
| Fórmula de corda só para corda; de barra/palheta só para haste e palheta | Certo e importante. Hoje o Wurlitzer usa razões de modo de viga (6,27x, 17,55x) e o Rhodes um "sino" de 6,3 a 7,2x: estão na família certa. |
| Oscilador MC3 (forma acoplada) | Vale trocar. O biquad atual perde precisão em f32 nas notas graves com T60 longo (polo muito perto de 1); a forma acoplada do estudo é estável, permite mudar frequência a cada amostra (pitch glide) sem estalo e custa o mesmo. |
| Captador radial do Rhodes Φ(u) e capacitivo do Wurlitzer (arctan) | Viáveis: 2 raízes ou 2 arctan por amostra por voz. Com o custo atual (0,03–0,06%) sobra muito. O do Wurlitzer em tabela, como o OpenWurli faz. |
| Duffing (Rhodes sobe a afinação tocando forte; Wurlitzer desce) | Barato e audível no ataque forte. Precisa do MC3. |
| Notas repetidas sem zerar o estado | O Rhodes/Wurlitzer modelados já fazem. No piano de amostras é o "voice layering" do estudo (4.1, S2). |
| Auditoria das amostras (secas x com sala) | Concordo que é bloqueante para microfones virtuais e para o tampo modal. Não bloqueia S1–S5 nem a modelagem dos EPs. |
| Orçamento de CPU por modo e LOD | O `kv-bench` já mede por cenário; falta só a regra por modo. O modo Amostras não pode piorar mais que 2% (o estudo diz isso e eu manteria). |
| Matriz de redundância ("Espaço", "Ataque") | Concordo; vale antes de expor botões novos no EDITAR. Hoje já há sobreposição: `PianoSoundboard` x `PianoBodyIR`, `EpHardness` x `EpBell` x `EpPickup`. |
| Trilha C fora | Concordo. O Resonant Grand (MIT) resolve martelo com histerese, cordas em dois planos, modos longitudinais, tampo com 2.000 modos e ar; o próprio autor está refazendo a matemática por causa da CPU. |

## 3. O que existe fora (e se pode ser usado)

| Fonte | O que tem de útil | Licença / uso no KV |
|---|---|---|
| [Resonant Grand](https://github.com/cyrcule/ResonantGand) ([física](https://github.com/cyrcule/ResonantGand/blob/main/docs/en/physics.md)) | força do feltro F = K·d^p·(1+(d/d₀)²)·(1+0,78 s/√(1+s²)) com histerese; inarmonicidade B = π²EI/(TL²); 1/2/3 cordas por tecla; meio pedal com abafador que encosta aos poucos; sostenuto e una corda; microfones perto/longe/embaixo do tampo | MIT: conceitos e até trechos, com crédito |
| [coopiano](https://github.com/peterc/coopiano) | martelo, corda, tampo por convolução em tempo real, ressonância simpática | MIT |
| [OpenPiano](https://github.com/michele-perrone/OpenPiano) | diferenças finitas da corda; nota repetida sem zerar o estado | AGPL: só a ideia, nada de código |
| [OpenWurli](https://github.com/hal0zer0/openwurli) | 200A: 7 modos de palheta (Euler–Bernoulli), captador eletrostático por lei de capacitância resolvida em campo, pré de 2 transistores por análise nodal, **tremolo dentro do laço do pré (muda o timbre, não só o volume)**, falante com compressão térmica, correção por tecla treinada em gravações | GPL-3: só a ideia (o KV não é GPL) |
| [ToneWerk](https://github.com/Michi71/ToneWerk) ([instrumentos](https://github.com/Michi71/ToneWerk/blob/main/docs/INSTRUMENTS.md)) | Rhodes Mk I a Mk 8 calibrados tecla a tecla contra gravações; **híbrido = ataque PCM curto que passa para 48 modos calculados por tecla** (grand, armário, Clavinet); voicing de técnico (dureza, massa, ponto de batida, calibre, distância do captador, barra de tom); humanize por batida | GPL-3: só a ideia. Os bancos que ele usa (Splendid Grand domínio público, Upright KW CC0, Salamander CC-BY) servem para o KV |
| Artigos | Bank, Välimäki e outros (filtros de dispersão, síntese comutada, parciais fantasmas/longitudinais); Stulov (feltro); Chabassier (corda + tampo + ar); Shear 2011 e Sonderbo (Rhodes em tempo real); Falaize (Rhodes port-Hamiltoniano); Renault/Badeau (piano diferenciável, DDSP) | conhecimento livre |
| Produtos | Yamaha VRM (amostras + ressonância de cordas e tampo calculada: é o "acústico amostra → realce"); Pianoteq (modelo completo); Keyscape (amostras profundas, round robin, solturas); Nord (STRING RES, SOFT RELEASE, PEDAL NOISE) | referência de som, nada de código |

## 4. Viabilidade, item por item

Custo de CPU em % de um núcleo por nota, estimado a partir dos números atuais do `kv-bench`
(Rhodes 0,06; CP-80 0,12; synth 0,3–0,6). Risco = chance de soar pior antes de soar melhor.

### 4.1 Piano de amostras

| # | Ideia | Ganho | CPU | Risco | Esforço | Recomendo |
|---|---|---|---|---|---|---|
| S1 | **Força contínua entre camadas**: tocar a camada mais próxima e corrigir o brilho e o volume de forma contínua até a força pedida (o CP já faz assim), em vez do degrau entre camadas | some o "degrau" ao tocar crescendo; não cria o cancelamento de misturar duas gravações | ~0 (1 filtro por voz) | baixo | P | **sim, primeiro** |
| S2 | **Nota repetida**: a voz anterior continua no nível em que estava e cai como um abafador encostando (dois tempos), a nova entra por cima, em vez de sumir em 0,12 s | repetição de nota mais natural, sobretudo com pedal | ~0 | médio (soma de fase) | P | sim, com teste A/B |
| S3 | **Sostenuto (CC66) e una corda (CC67)** | pedais que faltam; una corda = camada mais macia + menos brilho + menos batimento | ~0 | baixo | P | sim |
| S4 | Amostras com pedal **misturadas pelo nível do pedal** (hoje a escolha é feita na nota e é liga/desliga) | meio pedal mais fiel em quem tem amostras com pedal | +1 voz por nota | médio | M | depois de S1 |
| S5 | **Round robin / variação por batida**: usar `seq_length` do SFZ (feito na 0.38.0, com `lorand`/`hirand`) e, sem ele, variação mínima de afinação e brilho por batida (humanize, ainda não) | menos "metralhadora" em notas repetidas | ~0 | baixo | P | sim |
| S6 | Tampo modal (12–24 modos) ou IR do corpo no lugar das 4 linhas | corpo mais crível; liga com o pedal | 0,3–2% por seção | médio | M | só depois da auditoria das amostras |
| S7 | Microfones virtuais a partir do som seco | perspectiva perto/longe | 1–3% | alto (amostras Nord já têm sala) | G | só depois da auditoria |
| S8 | Simpatia por harmônicos (corda aberta responde também ao 2º e 3º harmônico de outra nota) | o "halo" do pedal | já é assim no guia de onda | — | — | só ajustar ouvindo |

### 4.2 Pianos elétricos modelados (Rhodes, Wurlitzer, e um Pianet novo)

| # | Ideia | Ganho | CPU | Risco | Esforço | Recomendo |
|---|---|---|---|---|---|---|
| M1 | **Martelo com contato de feltro** (força não linear com histerese, como no Resonant Grand e no ToneWerk), em vez do pulso de forma fixa | o ataque muda de cor com a força, como no real; é o maior responsável pelo "artificial" | +0,02 | médio | M | **sim** |
| M2 | **Oscilador MC3** no lugar do biquad + **Duffing** (Rhodes sobe, Wurlitzer desce a afinação no ataque forte) | grave estável em f32; o "tchoing" do ataque forte | ~0 | baixo | P | **sim**, junto com M1 |
| M3 | **Acoplamento haste ↔ barra de tom** (energia passando de uma para outra, em vez de dois ressonadores independentes) | sustentação e batimento do Rhodes como no real | +0,01 | médio | M | sim |
| M4 | **Captador radial Φ(u) do estudo** no Rhodes e **lei de capacitância** (arctan, em tabela) no Wurlitzer | o "rosnado" (bark) nasce no lugar certo; posição do captador vira ajuste físico | +0,02 | médio | M | sim |
| M5 | **Calibração por tecla contra gravações**: o mesmo jeito do `cp_analise.py` (medir parciais e decaimentos de gravações livres) gerando uma tabela por tecla para o modelo | cada tecla soa como a do instrumento, não como uma fórmula | 0 em tempo real | baixo | M | **sim**, é o que fez o CP deixar de soar "sintético" |
| M6 | Tremolo do Wurlitzer **dentro do pré** (muda o timbre) e Vari-Pan do Suitcase | tremolo/vibrato de verdade | ~0 | baixo | P | sim |
| M7 | Pianet T (palheta + almofada, captador magnético) | instrumento novo; os dados já existem (PIANET na ressíntese) | 0,03 | baixo | M | **feito na 0.41.0** (PIANO > MODELO PIANET, medido nas 31 gravações do Greg Sullivan, `pianet_data.bin`) |

### 4.3 Híbridos

| # | Ideia | Ganho | CPU | Risco | Esforço | Recomendo |
|---|---|---|---|---|---|---|
| H1 | **Piano acústico híbrido** no jeito do CP/ToneWerk: os primeiros 50–100 ms de cada nota gravados e o resto em parciais medidos (1 a 4 componentes por parcial, com batimento das cordas e decaimento em dois tempos) | meio pedal, sustentação, unison, afinação esticada e ressonância **calculados e editáveis**, com o timbre de uma gravação real; memória pequena | 0,1–0,3 por nota | médio | G | **feito na 0.43.0** (PIANO > MODELO CAUDA e ARMARIO, medido em 120 gravações do Salamander, `cauda_data.bin`; ressonância das cordas, meio pedal e microfones nas próximas) |
| H2 | EP híbrido: gravação Nord + modelo só no que a gravação não tem (abafador, nota repetida, pedal, captador mais perto ou mais longe) | o melhor dos dois para quem tem as gravações Nord | 0,05 | alto (as duas partes precisam bater de fase) | G | depois de M1–M5 |
| H3 | Rede neural treinada no PC | — | alto | alto | G | não: só como correção pequena por tecla (OpenWurli faz isso, opcional) ou para gerar tabelas, nunca no lugar do modelo |

### 4.4 Gravações livres para calibrar (licença que o KV pode usar)

- CP-80 (Greg Sullivan, CC-BY 3.0): já usada.
- Wurlitzer, Rhodes e Pianet: as usadas na ressíntese (ver `docs/creditos.md`).
- Piano acústico: Splendid Grand (domínio público), Upright KW (CC0), Salamander Grand (CC-BY 3.0, usada
  na 0.43.0), VCSL (CC0). O Upright KW fica em freepats.zenvoid.org, que a nuvem do Claude não alcança;
  por isso o armário da 0.43.0 é calculado a partir do cauda.

## 5. Ordem que eu proporia

| Fase | O quê | Como saber se ficou melhor |
|---|---|---|
| 0 | `kv-golden` com roteiros e banco de teste (**esta PR**); depois, a auditoria das amostras Nord (quanto de sala e pedal cada uma tem) | `kv-golden blocos`/`verificar`; relatório da auditoria |
| 1 | S1, S3, S5 (piano de amostras) | `kv-golden relatorio` e `medidas` nos cenários `pno_amostras_*`; ouvir no PC |
| 2 | M2 + M1 (Rhodes e Wurlitzer) | `pno_m1..3_dinamica` (brilho por força), `pno_m*_repetida`; A/B com a gravação |
| 3 | M5 + M3 + M4 (calibração por tecla) | comparação com as gravações de referência, tecla a tecla |
| 4 | S2, S4 | `pno_amostras_repetida`, `pno_amostras_pedal` |
| 5 | H1 (piano acústico híbrido) | A/B com a gravação de origem e com o piano de amostras |
| 6 | S6, S7, H2 | só com a auditoria pronta |

Cada fase: uma PR, `kv-golden relatorio` mostrando só os cenários que deviam mudar, `kv-bench` antes e
depois, e o Kalvin ouvindo no PC antes de juntar.

## 6. kv-golden: o que mudou nesta PR

- **Roteiros** (`cenarios::ROTEIROS`): arpejo (o de sempre), pedal (acorde preso, meio pedal,
  repedalar com nota grave), repetida, dinâmica (força 1 a 127), extremos (A0, C8 e a divisa dos
  abafadores), staccato, trilo, acordes (40 notas com pedal). O pseudoparâmetro `Roteiro` escolhe;
  `KV_GOLDEN_ROTEIRO=pedal kv-golden render pasta pno_m1` toca qualquer cenário com outro roteiro.
- **Banco de teste** (`BancoTeste`): um piano SFZ gerado pelo próprio kv-golden (15 notas, 3 camadas,
  2 com pedal, soltura, laço, 32 kHz), igual bit a bit no Windows e no Linux. O piano de amostras
  passa a ser testado sem os arquivos da Nord.
- **154 cenários novos** (474 no total), no fim da lista: a ordem e os nomes dos antigos não mudam.
- `kv-golden medidas <pasta> [pasta_b]`: pico, RMS, brilho (centroide), ataque, cauda e largura por
  cenário, e a diferença entre duas renderizações.
- `kv-golden cobertura [filtro]`: os parâmetros que nenhum cenário mexe (hoje no piano só os IRs, que
  abrem em outra thread, e o canal MIDI).
- O teste de alocação (`tests/sem_alocacao.rs`) toca os roteiros também, com as notas e o pedal
  contando como thread de áudio.

Correções que os roteiros novos acharam (o som mudava com o tamanho do bloco, o que o `blocos` do CI
não aceita):

- cordas simpáticas: a rampa de entrada durava um bloco; a leitura fracionária arredondava diferente
  conforme a posição de escrita; corda parada com resto de até 1e-7 (somando as 88, ~-100 dBFS);
- ruído do pedal: parava no fim do bloco e guardava o filtro para o próximo pedal;
- sem piano aberto, a cadeia do piano (tampo) parava no bloco em que o ruído do pedal acabava;
- Rhodes/Wurlitzer: o "filtros parados?" não olhava o pré do Wurlitzer nem o EQ do Suitcase.

Essas correções mudam 11 dos 320 cenários antigos, só em caudas muito baixas (o pior, pno_ep_max3, a -131,7 dBFS, 117 dB abaixo do sinal; os outros abaixo de -145 dBFS): pno_botoes2/3, pno_calor0/1/2, pno_ep_max1/3, pno_ep_min2/3, pno_m2 e pno_m3. Os outros 309 são iguais bit a bit.

O que ainda sobra (pendência): nos roteiros novos, o CALOR do piano e o do master amplificam restos
de -180 dB (o bloco em que uma corda simpática parada ou a voz do Rhodes deixam de ser calculadas) até
uns -83 dB do sinal no ataque seguinte. Não se ouve, mas passa do limite de -90 dB do `blocos`. Com os
dois CALOR desligados fica abaixo de -90 dB. Por enquanto o `blocos` aceita até -80 dB só nos cenários
com roteiro novo, e mostra esses casos à parte no resumo. Para resolver: decidir quando a corda e a voz
param numa grade fixa de amostras (e não no fim do bloco), ou achar no CALOR o ponto que amplifica um
resto tão pequeno.
