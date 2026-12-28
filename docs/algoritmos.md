# Ficha dos motores do synth

Uma linha por motor do OSC MODE: como funciona, o que segura o serrilhado, quanto custa e o que
ainda falta. Medido em dezembro de 2026 (fase 4 do plano). Para medir de novo:

- CPU: `KV_BENCH_FILTRO="MOTOR" cargo run --release --bin kv-bench` (12 vozes, OSC CTRL 0,5, % de um núcleo na nuvem; no PC o número muda, a proporção entre motores não).
- Serrilhado: `cargo run --release --bin kv-aliasing -- <nota>`, parte B, linhas "motor N". Compara a nota a 48 kHz com a mesma nota a 192 kHz e soma o que a 48 kHz tem a mais, banda a banda até 20 kHz. Quanto mais negativo, melhor; -80 dB ou menos não se ouve.

## Tabela

Serrilhado em dB, sobreamostragem DESLIGADA / ECONÔMICA, notas 57 (A3, 220 Hz), 81 (A5, 880 Hz) e 93 (A6, 1760 Hz).

| # | Motor | Técnica | CPU 12 vozes | A3 | A5 | A6 | Situação |
|---|---|---|---|---|---|---|---|
| 0 | ANALOG | serra/pulso polyBLEP, unison, OSC 2, sync | 7,5% | -61 / -72 | -42 / -53 | -37 / -48 | resto do polyBLEP no agudo; MÁXIMA roda o oscilador a 4x |
| 1 | WAVETABLE | 64 tabelas x 8 quadros, mips por FFT | 8,3% | -90 / -100 | -69 / -99 | -61 / -96 | ok (ver "topo cortado") |
| 2 | FM 2 op | seno x seno, razão pela forma | 7,8% | -109 / -300 | -112 / -112 | -87 / -127 | ok |
| 3 | FM-X | 8 operadores, patches de fábrica | 7,8% | -108 / -102 | -124 / -142 | -118 / -118 | ok |
| 4 | PHASE DIST | distorção de fase estilo CZ | 7,8% | -117 / -300 | -94 / -115 | -75 / -94 | ok |
| 5 | ADITIVO | 32 parciais, rotação complexa | 24% → 12% | -102 / -102 | -54 / -94 | -43 / -80 | CPU pela metade nesta revisão |
| 6 | GRANULAR | até 12 grãos de 50-150 ms | 8,3% | (não mede) | | | aleatório: a medida não vale; ver pendências |
| 7 | FÍSICO | Karplus-Strong, flauta, lábios, marimba | 7,7% | (não mede) | -107 / -111 | sem resto | dedilhado começa com ruído aleatório; os 8 primeiros harmônicos têm força fixa (0.61.1) |
| 8 | FM 4 op | 4 operadores, 8 algoritmos | 11,8% | -13 / -18 | -5 / -18 | -16 / -31 | algoritmo 1 (pilha) serrilha; ver pendências |
| 9 | RING/AM | anel e AM, polyBLEP na serra/pulso | 7,9% | -111 / -119 | -300 / -144 | -43 / -123 | ok com ECO no agudo |
| 10 | DCO | serra + pulso + sub, polyBLEP | 7,6% | -84 / -92 | -77 / -84 | -64 / -72 | ok |
| 11 | PPG | wavetable em degraus, 8 bits | 8,5% | -69 / -66 | -58 / -59 | -54 / -56 | o 8 bits é de propósito (ECO não muda) |
| 12 | VETOR | 4 tabelas misturadas em X/Y | 11,4% | -94 / -94 | -23 / -31 | -24 / -24 | ver "topo cortado" |
| 13 | LA | ataque curto + sustentação polyBLEP | 7,4% | -47 / -54 | -41 / -48 | -37 / -47 | ataque com ruído filtrado; MÁXIMA ajuda |
| 14 | iPD | pares de senoides em fase/anel | 8,7% | -110 / -113 | -111 / -110 | -81 / -127 | ok |
| 15 | ENSEMBLE | divisão de oitava + 3 cópias moduladas | 9,5% | sem resto | -103 / -300 | -80 / -104 | ok com ECO |
| 16 | FORMANTES | excitação + 3 formantes de vogal (SVF passa-banda) | 6,8%* | -300 / -116 | -82 / -82 | -77 / -77 | novo (0.20.0) |
| 17 | BANCO DE FILTROS | 12 ressonadores, serra + ruído | 9,4%* | (não mede: ruído) | | | novo (0.20.0) |
| 18 | ACOPLADOS | 3 osciladores em anel de modulação de fase, teto de 1,2 rad | 6,2%* | -119 / -118 | -126 / -126 | -92 / -120 | novo (0.20.0) |
| 19 | RUÍDO | branco, rosa, marrom, azul, afinado | 4,8%* | (não mede: ruído) | | | novo (0.20.0) |
| 20 | RESSÍNTESE | 32 parciais, 16 (ao vivo), 8, harmônico, congelado | 8,8%* (12 vozes; ADITIVO 9,4%) | (não serrilha: senoides abaixo de 0,45 da taxa) | | | novo (0.21.0), ver docs/ressintese.md |
| 21 | VCO SUB | serra e pulso polyBLEP na mesma fase, sub por divisão (estilo SH-101) | 1,7%† | -79 / -86 | -64 / -72 | -55 / -68 | 0.59.0; ECO e MÁXIMA ajudam no agudo |
| 22 | VPM | fase modulada por outro oscilador e modelador de onda (estilo MOD-7) | 2,9%† | -130 / -129 | -102 / -111 | -72 / -114 | 0.60.0; medido com a forma seno, os outros modeladores serrilham mais (`docs/motores.md`) |

\* medido em 21/12 noutra máquina da nuvem (a 0.18 divide o motor entre os núcleos): comparar só entre si.

† medido em 28/12 (0.61.1) com várias notas calculadas juntas (SIMD), que não havia nas outras linhas; na mesma
rodada o ANALOG deu 1,9%, o DCO 1,6% e o FM 2 op 2,0%. O serrilhado de todos os motores foi medido de novo nesse dia.

"sem resto" = nada a mais que a versão a 192 kHz. "(não mede)" = o motor usa números aleatórios por nota e a comparação entre duas taxas mede a diferença do sorteio, não serrilhado.

## O que mudou nesta revisão

- **ADITIVO, metade da CPU** (24% → 12% com 12 vozes): as amplitudes dos 32 parciais só são recalculadas quando o tipo, o OSC CTRL ou a nota mudam; a rotação de cada parcial sai da rotação da fundamental (recorrência complexa) em vez de seno e cosseno por parcial. Diferença no kv-golden: -89,8 dBFS no cenário do aditivo, os outros 158 idênticos bit a bit.
- **WAVETABLE, VETOR e PPG, topo cortado**: as versões sem serrilhado eram uma por oitava. A nota ficava com até meia oitava do topo a menos: no A5 a 48 kHz, 15 harmônicos (até 13 kHz) quando caberiam 24. Nas tabelas com pico alto (família "metálico", usada pelo VETOR) o pico sumia e o timbre mudava. Agora há versões por meia oitava (22 harmônicos no A5, até 19 kHz). Só valem com a SOBREAMOSTRAGEM ligada: com ela desligada o circuito de saída do synth (saturação leve) roda a 1x e mistura esse topo, e o resultado serrilha mais (-54 dB contra -69 dB no A5). Com ECO a mesma nota fica em -99 dB. Desligada fica bit a bit como antes. Custo: as tabelas ocupam 34 MB em vez de 17 MB e levam ~0,5 s em vez de 0,2 s para gerar (em segundo plano, uma vez).
- **FÍSICO, marimba**: os coeficientes dos 4 modos (powf, exp, cos, sin por amostra e por modo) agora só são recalculados quando a nota ou a taxa mudam. Som idêntico bit a bit.
- **Ferramentas**: kv-bench mede cada motor ("MOTOR n ...") e kv-aliasing tem uma linha por motor na parte B.

## Achados e pendências

- **FM 4 op, algoritmo 1 (pilha de 4)**: com OSC CTRL 0,5 cada modulador chega a ~3,9 rad, e em pilha a banda multiplica (≈5x por estágio). Já no A3 passa da metade da taxa. ECO melhora pouco (-19 dB); precisa de um limite de índice pela banda estimada (como o "level scaling" do DX, mas pelo algoritmo) ou de MÁXIMA. Mexe no timbre, então fica para decidir ouvindo. Os outros algoritmos (moduladores em paralelo) estão bem.
- **GRANULAR**: o grão é lido mais rápido que a fonte nas notas agudas (A5 = 3,4x) sem filtro antes, então dobra o que a fonte tem acima de 7 kHz. Remédio: versões filtradas da fonte por oitava, como nas wavetables. A medida automática não separa isso do sorteio dos grãos; falta uma medida com semente fixa.
- **FÍSICO**: os filtros do laço são por amostra, afinados a 48 kHz. A 44,1 ou 96 kHz a corda muda um pouco de brilho e de duração (~1,5 dB depois de 0,9 s a 96 kHz). Foi testado levar os cortes para Hz e o resultado não ficou mais perto do de 48 kHz, por isso não entrou.
- **VETOR no A6**: o "-24 dB" que fica com ECO não é serrilhado: a tabela 41 (metálico) tem o pico no harmônico 18, que no A6 passa de 30 kHz. A versão a 192 kHz guarda esse pico ultrassônico, a de 48 kHz não, e isso muda o ganho do que vem depois. Limite da medida.
- **ANALOG, LA, DCO**: o resto é do polyBLEP (borda de 2ª ordem). Com MÁXIMA o oscilador roda a 4x.
- **Troca de quadro da wavetable**: interpolação linear entre os dois quadros vizinhos, sem degrau; o PPG anda em degraus de propósito (menos o 5º tipo, que é contínuo).
