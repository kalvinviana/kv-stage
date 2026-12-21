# Ano / modelo dos pianos elétricos (0.28.0)

Pedido do Kalvin (21/12/2026): todos os modelos de Rhodes, Wurlitzer e Clavinet. Escolha feita: uma
**variante dentro de cada modelo**. A lista de modelos do piano continua a mesma (PIANO, RHODES,
SUITCASE, WURLI, CLAVINET, CP-70, CP-80), e os programas salvos abrem iguais. Três parâmetros novos,
no fim da tabela:

| Parâmetro | Vale para | Valores |
| --- | --- | --- |
| `RhodesVariant` | RHODES e SUITCASE | 0 PADRAO, 1 SPARKLETOP 69-70, 2 MK I 71-75, 3 MK I 76-79, 4 MK II 79-83, 5 MK V 84, 6 MK 7, 7 MK 8, 8 PIANO BASS |
| `WurliVariant` | WURLI | 0 PADRAO (200A), 1 112 / 112A, 2 120, 3 140 / 140A, 4 140B, 5 200, 6 200A TARDIO, 7 270, 8 206 / 214 ESCOLA |
| `ClavVariant` | CLAVINET | 0 D6, 1 C, 2 E7, 3 DUO, 4 I / II |

O valor 0 dá o som de antes, bit a bit: as assinaturas do `kv-golden hashes` dos cenários antigos não
mudam. Onde ficam na tela: EDITAR do piano elétrico (bloco ANO / MODELO) e do Clavinet (MODELO), e na
Boutique, no bloco PIANO ELETRICO e no CLAVINET D6. O CP-70 e o CP-80 já eram dois modelos na lista.

## O que cada variante muda no modelo físico

A variante mexe nos mesmos pontos do modelo que o EDITAR (martelo, rosnado, sino, sustentação,
captador), por cima dos botões. Os números são um primeiro acerto por descrição dos instrumentos;
**precisam ser ouvidos e comparados** (ver os testes auditivos com Pianoteq e Kontakt).

| Variante | Diferença real (fonte) | No modelo |
| --- | --- | --- |
| Sparkletop 69-70 | martelo de feltro, ataque mais escuro e macio ([linha do tempo](https://chicagoelectricpiano.com/rhodes/the-ultimate-fender-rhodes-timeline/)) | martelo mais macio e contato mais longo, menos sino |
| Mk I 71-75 | neoprene: graves fundos, agudos claros, o "latido" do Mk I ([Mk I x Mk II](https://chicagoelectricpiano.com/blogs/news/fender-rhodes-mark-i-vs-rhodes-mark-ii)) | mais rosnado e força na haste |
| Mk I 76-79 | martelo afunilado (1976), hastes de outro fornecedor | martelo mais duro, contato mais curto |
| Mk II 79-83 | mais sino, menos latido; sem as presilhas dos agudos, menos sustentação no topo ([Logic](https://help.apple.com/logicpro/mac/10.4/en.lproj/lgsifc1ba3ec.html)) | mais sino, menos rosnado, agudos mais curtos |
| Mk V 84 | parecido com o Mk II, mais claro | captador mais aberto, menos ruído e variação |
| Mk 7 / Mk 8 | fabricação moderna: afinação e voicing mais certos | pouca variação entre teclas, menos ruído, mais claro |
| Piano Bass | só os graves (32 teclas) | toca só de E1 a B3, mais rosnado e sustentação |
| Wurli 112 / 112A | pré a válvula ([Wikipedia](https://en.wikipedia.org/wiki/Wurlitzer_electronic_piano)) | harmônicos pares no pré, mais saturação, alto-falante escuro |
| Wurli 120 | primeiro transistor, sem tremolo interno | pré limpo, mais escuro |
| Wurli 140 / 140A / 140B | transistor, tremolo interno | mais rosnado e saturação |
| Wurli 200 | alnico, mais escuro e "sujo", pré ruidoso ([200 x 200A](https://chicagoelectricpiano.com/blogs/news/wurlitzer-200-vs-200a)) | alto-falante escuro, mais saturação e ruído |
| Wurli 200A tardio | mais claro e articulado | martelo e captador mais claros |
| Wurli 270 | o 200A com 4 alto-falantes | alto-falante mais aberto |
| Wurli 206 / 214 | modelos de escola, alto-falante pequeno | corta graves (300 Hz) e agudos (3 kHz) |
| Clavinet C | captadores com dois ímãs ([clavinet.com](https://clavinet.com/ident.php)) | captadores em outro ponto, mais cheio e escuro |
| Clavinet E7 / Duo | blindagem e filtro de ruído | menos ruído e saturação |
| Clavinet I / II | amplificador e alto-falante embutidos ([Wikipedia](https://en.wikipedia.org/wiki/Clavinet)) | alto-falante, mais saturação e sustentação |

O tremolo dos Wurlitzer e o Vari-Pan do Suitcase continuam no MOD 1 (TREM, AUTOPAN, SUITCASE): a
variante não liga efeito sozinha. Com as gravações de piano elétrico (.npno) abertas, a variante
muda só a cor e o rosnado delas (MARTELO e ROSNADO), porque o som vem da gravação.

## Medidas (kv-golden, roteiro "dinamica")

Energia acima de 5 kHz em relação ao total, no `kv-golden render pasta _var`: Rhodes padrão -41,9 dB,
Sparkletop -46,8 dB, Mk I 71-75 -37,6 dB, Mk II -39,3 dB, Mk 8 -35,6 dB; Wurlitzer padrão -47,6 dB,
112 -57,2 dB, 200 -55,9 dB, 200A tardio -45,2 dB. Clavinet I/II 2 dB mais baixo que o D6.

## O que fica para depois (piano-analise.md, M1 a M5)

Martelo com contato real (mola não linear), afinação que muda com a força (Duffing), captador com a
geometria real e calibração por tecla a partir de gravações. A variante já separa o que muda de um
modelo para outro, então essas melhorias valem para todas as variantes de uma vez.
