# Programas de fábrica (bancos K)

200 programas prontos em 20 bancos, para tocar todos os módulos do KV Stage: os 23 motores do synth, todos os pianos,
órgãos, filtros e efeitos. Os bancos K15 a K20 juntam motores: um banco para cada década, dos anos 80 a 2026, e um só de junções.

## Como usar

- Os bancos **K1 a K20** vêm depois dos bancos da pasta NORD (N1, N2...). Do banco A, a seta para a esquerda chega no último K.
  Também estão na lista de bancos, na busca e nos favoritos.
- A linha de baixo da tela PROGRAM diz o que ouvir ou mexer (por exemplo, "a roda abre o filtro").
- Os bancos K não recebem gravação. Para guardar uma mudança, use o **STORE** em A a H: ele copia o programa inteiro.
- Nada do SETTINGS muda ao abrir um deles (volume da saída, REALISMO, sobreamostragem, qualidade).
- Não são arquivos: ficam no `hise/Scripts/KVPresets.js`, então os seus bancos A a H não são tocados.
- Tocam os pianos e órgãos calculados pelo próprio KV, sem precisar da biblioteca Nord.

## Volume e CPU

Cada programa tocou uma frase do seu tipo (acordes, baixo, solo, arpejo) com o REALISMO no Cheio e a saída em +6 dB.
O volume foi igualado pelo pico de loudness de 400 ms, com alvo de -12 LUFS: 193 dos 200 ficam entre -13,5 e -10,5.
Os de fora são baixos e Clavinets de golpe curto, que batem no teto de pico antes de chegar no alvo.
Nenhum passa do teto, nenhum fica com som preso no fim.

Na nuvem, com um núcleo só, o programa mais pesado (Corda e Vidro) usou perto de 50% do núcleo, e a maioria fica abaixo de 20%.
No PC ainda não foi medido. O volume e o gosto de cada um ninguém ouviu ainda.

## Como mudar

A fonte é `tools/programas/programas.txt`, uma linha por programa, e `ganhos.json` tem o acerto de volume.
`python3 tools/programas/gerar.py` escreve o `KVPresets.js` e a lista abaixo; `node tools/qa/testar-fabrica.js` confere;
`tools/programas/medir.py` toca e mede. As músicas de exemplo saem de `tools/banda/decadas.py`.

## Lista

<!-- lista:inicio -->

### K1 PIANOS

| | Programa | O que ouvir |
|---|---|---|
| 1 | Cauda de Concerto | cauda aberta, ouvida da plateia |
| 2 | Cauda Intima | tampa quase fechada, toque leve |
| 3 | Cauda Pop | brilhante e firme, corta na banda |
| 4 | Cauda Barroca | afinacao Werckmeister III |
| 5 | Armario da Sala | piano de armario de casa |
| 6 | Armario Velho | gasto, com barulho de tecla e fita |
| 7 | Armario Feltro | toque bem de leve: feltro perto das cordas |
| 8 | Honky Tonk | bar antigo, cordas desafinadas |
| 9 | Piano Balada Fita | fita e coro leve |
| 10 | Piano Catedral | notas longas e pausas |

### K2 RHODES E WURLI

| | Programa | O que ouvir |
|---|---|---|
| 1 | Rhodes Mk I Limpo | Mk I 71-75, late quando toca forte |
| 2 | Rhodes Phaser 76 | phaser lento |
| 3 | Rhodes Mk II Coro | sino claro com chorus |
| 4 | Rhodes Sujo | pedal de drive, toque forte |
| 5 | Suitcase Estereo | o balanco estereo do Suitcase |
| 6 | Suitcase Noturno | macio, com eco em pingue-pongue |
| 7 | Wurli 200A Tremolo | tremolo do proprio Wurlitzer |
| 8 | Wurli Rock | amplificador forcado |
| 9 | Wurli 112 Antigo | pre a valvula, escuro |
| 10 | Pianet Compacto | Hohner Pianet T |

### K3 CLAV E ELETRICOS

| | Programa | O que ouvir |
|---|---|---|
| 1 | CP-70 Coro | o CP dos anos 80 |
| 2 | CP-80 Palco | CP-80 direto, com palco |
| 3 | CP-80 Eco | eco pontuado, toque em colcheias |
| 4 | Clav D6 Funk | seco, para groove |
| 5 | Clav Auto Wah | quanto mais forte, mais o wah abre |
| 6 | Clav Mute Phaser | cordas abafadas |
| 7 | RMI Electra | Electra-Piano, sem forca nas teclas |
| 8 | RMI Cravo | a voz CRAVO |
| 9 | CP-30 Eletronico | Yamaha CP-30 com ensemble |
| 10 | EP-30 Anos 70 | Roland EP-30 com phaser |

### K4 ORGAO B3

| | Programa | O que ouvir |
|---|---|---|
| 1 | B3 Jazz | percussao na 3a, Leslie lenta |
| 2 | B3 Gospel | Leslie rapida: troque para lenta no fim da frase |
| 3 | B3 Rock | Leslie forcada |
| 4 | B3 Balada | poucos registros |
| 5 | B3 Cheio | todos os registros abertos |
| 6 | B3 Assobio | grave e agudo, sem meio |
| 7 | B3 Reggae | toque no contratempo |
| 8 | B3 Dub Fase | sem Leslie, com phaser e eco |
| 9 | B3 Dois Teclados | camadas A e B somadas |
| 10 | B3 Coral Lento | acordes longos |

### K5 VOX, FARFISA E TUBOS

| | Programa | O que ouvir |
|---|---|---|
| 1 | Vox Continental 65 | rock dos anos 60 |
| 2 | Vox Ska | seco, no contratempo |
| 3 | Vox Psicodelico | vibe e eco |
| 4 | Farfisa Compacta | Farfisa direta |
| 5 | Farfisa Espacial | phaser, pan e eco |
| 6 | Farfisa e Vox | os dois juntos |
| 7 | Tubos Capela | poucos tubos |
| 8 | Tubos Pleno | todos os tubos |
| 9 | Tubos Grande Orgao | segundo orgao de tubos |
| 10 | Tubos Misterio | grave e escuro |

### K6 MOTORES 1

| | Programa | O que ouvir |
|---|---|---|
| 1 | Analog Super Serra | ANALOG: a roda abre o filtro |
| 2 | Wavetable Viajante | WAVETABLE: a roda anda na tabela |
| 3 | FM 2 Eletrico | FM 2 OP: eletrico de dois operadores |
| 4 | FM-X Tine | FM-X: 8 operadores |
| 5 | Phase Dist Resson | PHASE DIST: ressonancia do CZ |
| 6 | Aditivo Coral | ADITIVO: a roda da brilho |
| 7 | Granular Nuvem | GRANULAR: nuvem de vozes |
| 8 | Fisico Violao | FISICO: corda dedilhada |
| 9 | FM 4 Metalico | FM 4 OP: sino do TX81Z |
| 10 | Ring Robo | RING/AM: a roda muda o anel |

### K7 MOTORES 2

| | Programa | O que ouvir |
|---|---|---|
| 1 | DCO Coro 106 | DCO: o coro do Juno |
| 2 | PPG Azul | PPG: a tabela sobe com o envelope |
| 3 | Vetor Circular | VETOR: quatro ondas em circulo |
| 4 | LA Fantasia | LA: ataque de sino e corpo de synth |
| 5 | iPD Guitarra | iPD: o estilo do Casio VZ |
| 6 | Ensemble Solina | ENSEMBLE: maquina de cordas com phaser |
| 7 | Formantes Coro | FORMANTES: a roda vai de A a U |
| 8 | Banco de Filtros | BANCO DE FILTROS: 12 ressonadores |
| 9 | Acoplados Caos | ACOPLADOS: a roda aumenta o acoplamento |
| 10 | Ruido Afinado | RUIDO: sopro que toca notas |

### K8 MOTORES 3

| | Programa | O que ouvir |
|---|---|---|
| 1 | Ressintese Piano | RESSINTESE: 32 parciais de um piano real |
| 2 | Ressintese Wurli | RESSINTESE do Wurlitzer |
| 3 | Ressintese Gelo | o piano congelado no tempo |
| 4 | VCO Sub 101 | VCO SUB: o estilo do SH-101 |
| 5 | VCO Sub PWM | pulso que abre e fecha, em acordes |
| 6 | VPM Sino | VPM: o estilo do MOD-7 |
| 7 | VPM Anel | VPM com modelador em anel |
| 8 | FM-X Espectral | FM-X com forma espectral |
| 9 | Fisico Arco | FISICO: corda de arco |
| 10 | Fisico Marimba | FISICO: marimba |

### K9 BAIXOS

| | Programa | O que ouvir |
|---|---|---|
| 1 | Baixo Mini Gordo | escada Moog, dois osciladores e sub |
| 2 | Baixo Taurus | pedaleira de baixo |
| 3 | Baixo Acido 303 | a roda abre o filtro |
| 4 | Baixo Juno | DCO com sub |
| 5 | Baixo FM Solido | o baixo do DX7 |
| 6 | Baixo CZ | estalado, phase distortion |
| 7 | Baixo Lately | FM de 4 operadores |
| 8 | Baixo Dubstep | osciladores acoplados com wobble |
| 9 | Baixo de Corda | modelo fisico |
| 10 | Baixo MS-20 | filtro do MS-20 e amplificador |

### K10 SOLOS

| | Programa | O que ouvir |
|---|---|---|
| 1 | Solo Mini | a roda faz o vibrato |
| 2 | Solo Voyager | o aftertouch abre o filtro |
| 3 | Solo Sync P5 | a roda varre o sync |
| 4 | Solo MS-20 Grito | filtro no limite |
| 5 | Solo CS-80 | Yamaha CS-80, aftertouch no vibrato |
| 6 | Solo Odyssey Duo | duas notas, uma para cada oscilador |
| 7 | Solo Guitarra FM | FM com pedal e caixa |
| 8 | Solo Vocal | a roda muda a vogal |
| 9 | Solo Flauta | modelo fisico de flauta |
| 10 | Solo Trompete | modelo fisico de metal |

### K11 PADS E CORDAS

| | Programa | O que ouvir |
|---|---|---|
| 1 | Pad Jupiter | a roda abre o filtro |
| 2 | Pad Matrix | filtro que respira |
| 3 | Pad VS Vidro | Prophet VS |
| 4 | Pad D-50 Sopro | sopro no ataque |
| 5 | Pad Fairlight | vozes em graos |
| 6 | Pad SY Onda | wavetable lenta |
| 7 | Cordas Memory | analogicas grandes |
| 8 | Cordas Solina | maquina de cordas |
| 9 | Metais OB | metais do Oberheim |
| 10 | Metais Memory | metais do Memorymoog |

### K12 ARPEJOS

| | Programa | O que ouvir |
|---|---|---|
| 1 | Arpejo Sobe Desce | segure um acorde; a roda abre o filtro |
| 2 | Arpejo PPG Galope | segure um acorde |
| 3 | Arpejo Sinos | sinos aditivos com salto |
| 4 | Arpejo Clave Marimba | ritmo de clave |
| 5 | Arpejo Aleatorio | notas sorteadas |
| 6 | Portao Trance | GATE: o acorde pica no tempo |
| 7 | Portao Vetor | sequencia de ondas no estereo |
| 8 | Poly Stab | POLY: acorde inteiro em tresillo |
| 9 | Arpejo Acido | a roda abre o filtro |
| 10 | Arpejo com Pad | dedilhado na A, cordas na B |

### K13 EFEITOS

| | Programa | O que ouvir |
|---|---|---|
| 1 | Vocoder Vogais | VOCODER falando pelas vogais do KV |
| 2 | Anel Metalico | modulador em anel |
| 3 | Pump de Pista | o volume respira em 124 BPM |
| 4 | Orgao Rotativo | synth pela caixa giratoria |
| 5 | Filtro no Pedal | o pedal de expressao ou a roda abre o filtro |
| 6 | Radio Antigo | passa-altas e amplificador pequeno |
| 7 | Fita Gasta | fita forcada e transformador |
| 8 | Eco Infinito | uma nota e espere |
| 9 | Cabine Pequena | wah com a sala BOOTH |
| 10 | Giro Lento | o som gira devagar |

### K14 CAMADAS E DIVISOES

| | Programa | O que ouvir |
|---|---|---|
| 1 | Piano com Pad | piano na frente, pad atras |
| 2 | Rhodes com Cordas | anos 70 |
| 3 | Suitcase e Sinos | sino FM no ataque |
| 4 | Cauda e Coral | piano com vozes |
| 5 | Baixo e Rhodes | DIVIDIDO: baixo ate o Si 3, Rhodes do Do 4 em diante |
| 6 | Baixo e B3 | DIVIDIDO: baixo de corda e orgao |
| 7 | Clav e Solo | DIVIDIDO: Clavinet na esquerda, solo na direita |
| 8 | Quatro Camadas | SYN A, B, C e D juntos |
| 9 | Gospel Completo | piano, orgao e cordas |
| 10 | Tudo Ligado | as tres secoes: o teste de CPU |

### K15 ANOS 80

| | Programa | O que ouvir |
|---|---|---|
| 1 | Balada FM e Cauda | FM-X, piano de cauda e um fundo de DCO: a balada de 1986 |
| 2 | Synthpop 83 | DCO, PPG e ANALOG em acordes curtos ou longos |
| 3 | Metais de Arena | ANALOG, PHASE DIST e FM 4: acordes de arena |
| 4 | Cordas de Fita 84 | GRANULAR, ANALOG e ENSEMBLE: a orquestra dos primeiros samplers |
| 5 | Sino Digital 87 | LA, FM e VETOR: sino na frente e ar atras |
| 6 | Baixo e Metal 85 | DIVIDIDO: baixo FM com ANALOG, ate o Si 3 |
| 7 | Noite Neon | ANALOG, CS-80 e RESSINTESE: trilha de cidade a noite |
| 8 | CP e FM | CP-70 com FM 2 por cima |
| 9 | Solo de Teclado 82 | ANALOG em sync com PHASE DIST; a roda abre o sync |
| 10 | Orgao New Wave | Vox com PHASE DIST |

### K16 ANOS 90

| | Programa | O que ouvir |
|---|---|---|
| 1 | Piano House 91 | piano comprimido com ADITIVO: acordes no contratempo |
| 2 | Orgao Garage | B3 sem Leslie com FM 2: o baixo e o acorde da pista |
| 3 | Rave Hoover | DCO, ANALOG e ACOPLADOS: ligue as notas |
| 4 | Trance 98 | ANALOG, WAVETABLE e DCO; a roda fecha o filtro |
| 5 | Rhodes Acid Jazz | Rhodes e ENSEMBLE: acordes com nona |
| 6 | RnB Cristal | Suitcase, sino digital e cordas: a balada R&B |
| 7 | Trip Hop | Wurlitzer em fita, RESSINTESE e RUIDO |
| 8 | Coral de Workstation | piano, vozes e onda: o preset 1 de todo teclado dos anos 90 |
| 9 | Baixo Jungle | ANALOG, BANCO DE FILTROS e FM 4 |
| 10 | Eurodance 95 | ANALOG, FM 4 e PHASE DIST: riff de pista |

### K17 ANOS 2000

| | Programa | O que ouvir |
|---|---|---|
| 1 | Super Serra 2002 | ANALOG, PPG e pulso grave: acordes grandes |
| 2 | Electro Sujo 2006 | ANALOG e RING/AM com pedal |
| 3 | Rhodes Neo Soul | Rhodes macio e ANALOG escuro: acordes com nona e decima terceira |
| 4 | Piano Pop 2005 | piano, FORMANTES e DCO: refrao de radio |
| 5 | Worship 2008 | piano, ANALOG e GRANULAR |
| 6 | Minimal Dub | DCO e BANCO DE FILTROS: acorde curto e o eco faz o resto |
| 7 | Hip Hop Synth 2001 | FISICO, ANALOG e LA: corda beliscada seca |
| 8 | Trilha Hibrida | FISICO de arco, ANALOG, ACOPLADOS e RUIDO |
| 9 | Indie Rock 2004 | Farfisa com Wurlitzer sujo |
| 10 | Solo Serra Portamento | ANALOG com ADITIVO; a roda faz o vibrato |

### K18 ANOS 2010

| | Programa | O que ouvir |
|---|---|---|
| 1 | Queda Festival 2012 | quatro motores com o volume respirando em 128 BPM |
| 2 | Baixo Rosnado 2011 | ACOPLADOS, FORMANTES e grave ANALOG |
| 3 | Vocal Picado 2015 | FORMANTES, GRANULAR e flauta FISICA; a roda muda a vogal |
| 4 | Tropical 2016 | marimba e flauta FISICAS com LA |
| 5 | Future Bass 2017 | ANALOG tremulo, VETOR e ADITIVO |
| 6 | Synthwave 2014 | ANALOG e DCO em fita: os anos 80 vistos de 2014 |
| 7 | Piano Feltro e Ar | piano de feltro, GRANULAR e o piano congelado |
| 8 | Trap Sino 2016 | VPM, RESSINTESE e flauta FISICA: melodias menores |
| 9 | House Profundo 2013 | Suitcase, FM 2 e DCO |
| 10 | Indie Coro 2012 | DCO, FORMANTES e WAVETABLE com a afinacao balancando |

### K19 ANOS 2020 A 2026

| | Programa | O que ouvir |
|---|---|---|
| 1 | Pop Neon 2020 | ANALOG, DCO e FM 2: riff rapido e brilhante |
| 2 | Hyper Vidro | VETOR, FM 4 e ANALOG: brilhante e comprimido |
| 3 | Amapiano Log | FM 2 com marimba FISICA: baixo que parece tambor |
| 4 | Afro House Pluck | corda FISICA, ADITIVO e FORMANTES |
| 5 | Lo-Fi 2021 | piano velho e RESSINTESE do Wurlitzer em fita gasta |
| 6 | Melodic Techno 2022 | WAVETABLE, ACOPLADOS e ANALOG; a roda abre o filtro |
| 7 | Ambiente 2023 | GRANULAR, arco FISICO e RESSINTESE: notas longas |
| 8 | Baixo 808 e Fita | ANALOG com ataque de FM 2 e transformador |
| 9 | Drum and Bass 2024 | ACOPLADOS, WAVETABLE e grave ANALOG |
| 10 | Cinema 2026 | piano, tubos, arco FISICO, GRANULAR e ACOPLADOS |

### K20 JUNCOES

| | Programa | O que ouvir |
|---|---|---|
| 1 | Corda e Vidro | FISICO no ataque, ADITIVO no brilho, GRANULAR na cauda |
| 2 | FM com Fita Viva | FM-X, RESSINTESE do Wurlitzer e FM 2: um eletrico que nunca existiu |
| 3 | Muro de Motores | ANALOG, PPG, VETOR e DCO no mesmo acorde |
| 4 | Voz e Metal | FORMANTES, RING/AM e FM 4; a roda muda a vogal |
| 5 | Orgao Hibrido | B3 com ADITIVO e BANCO DE FILTROS |
| 6 | Marimba de Outro Mundo | FISICO, VETOR e BANCO DE FILTROS |
| 7 | Solo de Dois Mundos | metal FISICO com ANALOG |
| 8 | Rhodes com Alma FM | Rhodes, FM-X e ENSEMBLE |
| 9 | Baixo Tres Motores | ANALOG no peso, corda FISICA nos dedos, PHASE DIST no estalo |
| 10 | Nuvem de Caos | ACOPLADOS, GRANULAR e RUIDO afinado; a roda bagunca |

<!-- lista:fim -->
