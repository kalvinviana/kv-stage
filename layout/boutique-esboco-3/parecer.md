# Parecer sobre a revisão do esboço 2 e o esboço 3

Esboço de tela, sem mudança no código. Conferido contra o main em 4ce0f19 e a PR #27 (tiers).

## Bom e entra no esboço 3
- Modo final sem tracejados: o que o motor ainda não faz fica cinza, com aviso "em desenvolvimento" (tela 1).
- Preset alterado com `*`, setas < > no preset, busca, A/B, desfazer (tela 1).
- FM 4 OP: os 8 algoritmos já existem no motor (ALG4), então os mapinhas são só tela (tela 2).
- Mudo / solo e envelope por operador: precisam de motor, ficam como proposto (tela 2).
- Órgão por modelo: Farfisa com abas no lugar dos drawbars. O motor já usa os mesmos 9 ajustes nos modelos que não são B3, então é só tela. Percussão, clique e vazamento são só do B3 e somem (tela 6).
- Leslie como seção própria com os ajustes que já existem (LeslieSlow, LeslieFast, LeslieAccel, LeslieBalance, LeslieMics, RotaryDrive). Freio e distância do mic são propostos (tela 6).
- Efeitos: liga/desliga por efeito já existe (parâmetros On). Mistura e saída por efeito, solo, série/paralelo/envio, IR por categoria com escuta, tempo do delay em nota e mais ajustes do reverb são propostos (tela 4). "Salvar cadeia como preset" é só tela.
- Matriz: barras de base + faixa, seletor de destino em árvore com busca, aviso quando o destino também está no MORPH (tela 5).
- Wavetable ganhou página própria com o que já existe: TABELA, POSIÇÃO (OscCtrl), ENV NA POSIÇÃO, LFO 1 em OSC CTRL (tela 3).
- Modo palco (gráficos param, CPU menor) e telemetria sem trava: concordo.

## Ressalvas
- FB por operador: no TX81Z original só o OP4 tem realimentação, e o motor faz igual. Sugiro manter só no OP4.
- A revisão trata como prontos itens que o esboço 2 marcava PROPOSTO (tabela por operador, matriz, cadeia arrastável, medidores ao vivo). Esses continuam precisando de som novo no motor.
- Só o espectro e os medidores precisam de dados ao vivo do motor. As outras figuras podem ser desenhadas a partir dos valores, o que gasta menos CPU.
- LFO 4 a 8, ENV 5 a 8, três filtros, MPE e microafinação: deixaria para depois. O esboço mostra LFO 2/3, ENV 3/4 e dois filtros.
- Piano: nome da biblioteca e da SampleMap o script já sabe; quantas camadas de força tem cada amostra precisa o motor informar.
- "FM-X 80P" na revisão é "8 OP". A fonte de largura fixa deixa a letra O parecida com zero; no esboço 3 o nome ficou "8 OP" com espaço.

## Arquivos
1-modo-final-synth, 2-synth-fm4op, 3-synth-wavetable, 4-efeitos-cadeia, 5-synth-modulacao, 6-orgao-farfisa (1920x1080).
