# Banda: músicas de teste com bateria e baixo gravados

Só para teste, não faz parte do KV Stage. Cada música é uma função de `cancoes.py`. O KV toca os teclados, as cordas e os synths (`kv-demos --eventos`); a bateria e o baixo são gravações livres, e a batida vem de bateristas de verdade.

    cd tools/kv-nord && cargo build --release --bin kv-demos && cd ../banda
    pip install numpy scipy soundfile mido
    KV_BANDA_REF=/pasta/das/gravacoes KV_BANDA_PIANO=/pasta/piano.sfz python3 cancoes.py soul jazz

Saída em `/tmp/novas/`. Músicas: soul, samba, funk, gospel, jazz, balada, sintese, cinema, noturno, preludio, orgao.

`python3 solos.py pasta` grava uma frase por teclado, sem mais nada em volta; `KV_BANDA_KV=` escolhe outro `kv-demos`, para comparar versões.

`decadas.py` toca uma música por década (avenida_80, soul_90, janela_2000, farol_2010, feltro_2026) só com os programas de fábrica do KV. Antes, grave os ajustes deles numa pasta:

    node ../qa/testar-fabrica.js /tmp/est
    KV_BANDA_EST=/tmp/est KV_BANDA_REF=/pasta/das/gravacoes python3 decadas.py avenida_80 soul_90

Com `KV_BANDA_NORD=/pasta/NORD` os teclados, as cordas, as trompas e o órgão de igreja tocam a biblioteca Nord do dono dela, nas pastas que o Nord Sound Manager usa (`Electric Piano`, `Clavinet`, `Organ`, `Strings`...). As músicas feitas assim são só para ele ouvir.

Com `KV_BANDA_FX=1` os teclados tocam com o REVERB e os efeitos do próprio KV, sem a sala feita por fora, que fica só na bateria e no baixo.

Nada das gravações vai para o git. Pastas esperadas em `KV_BANDA_REF`:

| Pasta | O que é | Licença |
|---|---|---|
| `virtuosity_drums` | bateria (sfzinstruments) | CC0 |
| `karoryfer.black-and-blue-basses` | baixo elétrico (sfzinstruments) | CC0 |
| `dsmolken.double-bass` | contrabaixo (sfzinstruments) | CC0 |
| `vsco` | VSCO 2 CE: cordas, trompas e órgão de tubos (sgossner), com os `.sfz` do ramo SFZ na raiz | CC0 |
| `jlearman.jRhodes3d` | Rhodes Mk I | CC-BY 4.0 |
| `GregSullivan.E-Pianos` | Wurlitzer EP200 e CP-80 | CC-BY 3.0 |
| `groove/groove` | Groove MIDI Dataset (Google) | CC-BY 4.0 |
| `maestro/maestro-v3.0.0` | MAESTRO, MIDI de pianistas (Google) | CC BY-NC-SA 4.0: noturno, preludio e orgao não podem ter uso comercial |

O piano é o Salamander Grand Piano V3, de Alexander Holm (CC-BY 3.0).
