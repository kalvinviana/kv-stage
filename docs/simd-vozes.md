# Simulação: vozes do synth calculadas juntas (SIMD)

SIMD é o processador fazer a mesma conta em 4 números (SSE2, todo PC de 64 bits) ou em 8 (AVX2, o caso
do i7-8550U) de uma vez. As notas do synth são quase todo o trabalho do motor
([`cpu-ficha.md`](cpu-ficha.md)) e não dependem umas das outras, então 4 ou 8 delas podem ser calculadas
juntas.

**O KV Stage que toca não mudou.** Só as ferramentas de teste ligam a simulação
(`tools/kv-nord/src/synth_simd.rs`).

## Como usar

| Comando | O que faz |
|---|---|
| `kv-bench simd` | compara 1, 4 e 8 vozes por vez, no tempo e no som (uns 30 segundos) |
| `kv-golden simd` | confere, bit a bit, que o som é o mesmo nos cenários que o protótipo toca |
| `KV_SIMD=4` ou `KV_SIMD=8` | liga a simulação em qualquer outro comando do kv-bench e do kv-golden |

No PC, depois do `Atualizar-KV.ps1` e com o navegador fechado:

```powershell
C:\KV\ferramentas\avx2\kv-bench.exe simd
```

## Resultado na nuvem (22/12/2026)

Ferramenta compilada para AVX2, como a dll do PC. % de um núcleo, 48 kHz, bloco de 480, SOBREAMOSTRAGEM
desligada, sem efeitos, a menor de 5 medidas:

| Synth ANALOG | 1 por vez (hoje) | 4 por vez | 8 por vez |
|---|---|---|---|
| SAW, LP24, 1 nota | 1,37 | 1,26 (-8%) | 1,27 (-7%) |
| SAW, LP24, 4 notas | 3,40 | 1,28 (-62%) | 1,28 (-62%) |
| SAW, LP24, 8 notas | 6,18 | 2,01 (-67%) | 1,34 (-78%) |
| SAW, LP24, 12 notas | 9,39 | 2,46 (-74%) | 2,04 (-78%) |
| SAW, unison máximo, 12 notas | 9,35 | 2,99 (-68%) | 2,30 (-75%) |
| SUPER SAW, 12 notas | 12,12 | 3,68 (-70%) | 2,63 (-78%) |
| SAW, filtro escada, 12 notas | 15,83 | 4,48 (-72%) | 3,23 (-80%) |
| 4 camadas, unison máximo, 12 notas | 35,69 | 14,35 (-60%) | 9,98 (-72%) |

- **Tudo ligado:** no cenário "PC: TUDO + synth A-D, desligada" do kv-bench (piano, órgão, 4 camadas do
  synth e todos os efeitos), a menor de 3 medidas caiu de 38,0% para 24,6% (4 por vez) e 22,4% (8 por vez).
- **Som:** igual bit a bit. Dos 686 cenários do kv-golden, o protótipo toca 380, e os 380 saem iguais com
  4 e com 8. As contas são as mesmas e na mesma ordem (sem a instrução FMA, que mudaria o último bit).
- **Com uma nota só quase não há ganho:** ele aparece a partir de umas 4 notas.
- Testado e descartado: exponencial aproximada no filtro escada. Não ficou mais rápida e mudava o som (até
  -126 dBFS).
- Os números da nuvem variam de uma rodada para outra e o processador é outro. Falta medir no PC.

## O que o protótipo cobre

Motor ANALOG com SAW (e SYNC), SUPER SAW e PULSE; unison; DRIVE; filtros LP12, LP24 e escada; envelopes,
LFO, vibrato, MORPH, acento e glide; SOBREAMOSTRAGEM desligada.

O resto continua uma voz por vez, mesmo com `KV_SIMD`: SOBREAMOSTRAGEM ECONÔMICA e MÁXIMA, triângulo,
senoide, ESAW e ESQUARE, OSC 2, sub-oscilador, ruído, passa-altas, anel, arpejo, os outros filtros,
amostras Nord no synth e os outros 20 motores.

## Se for para o motor que toca

1. Medir no PC (`kv-bench simd`).
2. Ligar no ANALOG com a SOBREAMOSTRAGEM desligada. O som não muda, e o `kv-golden simd` do GitHub continua
   conferindo.
3. Levar para a ECONÔMICA e a MÁXIMA, que é onde o PC mais precisa de folga.
4. Depois, os outros motores, um por um, começando pelos que mais pesam (ADITIVO e FM 4 OP). Cada um precisa
   ser escrito de novo para SIMD, e o ganho de cada um só se sabe medindo.
