# P0 — Serrilhado (aliasing) e sobreamostragem

Entrega P0 do plano mestre (15/12/2026): inventário das não linearidades do motor, medição de
serrilhado e THD, sobreamostragem seletiva, A/B de som e CPU antes/depois. Sem modos de síntese
novos nesta entrega (ficam para a fase 8).

Base: `main` 0.11.0 (b165579). Medições na nuvem (4 núcleos, ruidosas: CPU ±3 pontos).

## Como medir de novo

```
cd tools/kv-nord
cargo run --release --bin kv-aliasing -- 93 48000     # nota MIDI e taxa (44100, 48000, 96000...)
cargo run --release --bin kv-bench                     # CPU (cenários "OS:" = sobreamostragem)
cargo run --release --bin kv-golden -- render antes    # som de referência
KV_GOLDEN_OS=1 cargo run --release --bin kv-golden -- render eco
cargo run --release --bin kv-golden -- compare antes depois     # bit a bit (otimização)
cargo run --release --bin kv-golden -- spectrum antes eco       # bandas de 1/3 de oitava (mudança de algoritmo)
```

`kv-aliasing` parte A: senoide limpa no synth, liga só o estágio, mede a energia fora dos
harmônicos (o que dobrou no Nyquist) e o THD (harmônicos 2..20). Parte B (pianos, clavinet, CP,
órgão, que têm parciais não harmônicos): compara a nota renderizada na taxa normal com a mesma
nota a 4x a taxa e soma o que a normal tem a mais, banda a banda (estimativa).

## O que mudou

Parâmetro novo **OversampleMode** (no fim da tabela, presets antigos abrem com 0), botão
QUALIDADE no EDITAR do MASTER:

| Nível | O que faz | CPU extra (pior caso, todas as camadas) |
|---|---|---|
| 0 DESLIGADA (padrão) | exatamente como antes (kv-golden 159/159 bit a bit) | 0 |
| 1 ECONÔMICA | válvula do AMP e pré do órgão a 4x; DRIVE, saturação final do synth e motores FM 2/4 op, PHASE DIST, RING, iPD, DCO, LA, ENSEMBLE a 2x | ~+9 pontos (35% → 44%) |
| 2 MÁXIMA | tudo a 4x, inclusive os osciladores do ANALOG (menos a senoide) | ~+22 pontos (35% → 57%) |

- `src/oversample.rs`: meia banda FIR de fase linear (Kaiser β 9, ~90 dB): 2x→1x passa até
  20 kHz e corta a partir de 28 kHz; 4x→2x corta a partir de 76 kHz. Interpolação polifásica
  (só as amostras reais). **Atraso inteiro**: 31 amostras (2x) e 36 (4x) a 48 kHz; as fases da
  decimação foram escolhidas para isso (com meio passo os ataques tocavam com "ringing").
- O volume de cada voz do synth é atrasado junto com a saturação final, para o ataque cair no
  mesmo ponto do envelope.
- **ADAA (antiderivada) foi medido e descartado**: tira serrilhado barato, mas o de 1ª ordem
  abaixa os agudos (-6 dB em 16 kHz a 48 kHz) e muda o brilho. Ficou em `oversample.rs` só
  para comparação.

## Inventário das não linearidades

Serrilhado em dB abaixo do sinal, nota 93 (1760 Hz), 48 kHz: desligada / econômica / máxima.
"OK" = abaixo de -76 dB já a 1x (nada a fazer). Medido com `kv-aliasing`.

| Estágio (arquivo) | Curva | Taxa antes | Serrilhado 1x | ECO | MAX | Decisão |
|---|---|---|---|---|---|---|
| Oscilador ANALOG serra/pulso (synth.rs) | polyBLEP | 1x | -27 | -32 | -40 | 4x só na MÁXIMA (custa caro); o resto do 1x vinha da saturação final |
| Serra com SYNC (synth.rs) | polyBLEP no escravo | 1x | -22 | -25 | -45 | idem |
| DRIVE antes do filtro (synth.rs) | tanh | 1x | -38 | -68 | -68 | **2x/4x** |
| Saturação final do synth "circuito" (synth.rs) | tanh(0,8x) | 1x | parte dos -27 acima | 2x | 4x | **2x/4x** |
| LADDER (synth.rs) | tanh por estágio | 2x interno | -115 | | | OK |
| LP24 (synth.rs) | tanh na saída | 1x | -115 | | | OK |
| Filtros de época LEVE/ALTA (vafilter.rs) | tanhc por estágio | 1x / 2x | -83 | -89 | -89 | OK |
| CALOR synth/master (warmth.rs) | válvula em banda 80–1100 Hz | 1x | -90 | | | OK (banda limitada) |
| AMP dos efeitos, válvula (kvfx.rs AmpEq) | tanh_offset | 1x | -66 | -88 | -89 | **4x** (uma por cadeia, barato) |
| AMP dos efeitos SMALL drive 0,5 | idem | 1x | -93 | | | OK |
| AMP rig pré 12AX7 + britânico (ampsim.rs) | tanh_offset / x/(1+|x|^2,5) | 1x | -90 | | | OK |
| AMP rig pré transistor (ampsim.rs) | x/(1+|x|^2,5)^0,4 | 1x | -80 | | | OK (a 44,1 kHz: -75; pendente se ouvir) |
| FITA (tape.rs) | ímpar com joelho | 1x | -77 | | | OK no limite (a 96 kHz -69: é a curva, não dobra) |
| TRANSFORMADOR (trafo.rs) | fluxo ~1/f² | 1x | -81 | | | OK (distorção só no grave) |
| Pré do órgão / Leslie drive (organ.rs) | tanh_offset | 1x | B3 -64, Vox -52 (parte B) | 4x | 4x | **4x** (mono, barato) |
| Delay com realimentação (kvfx.rs) | tanh na volta | 1x | -30 | -30 | -30 | não é serrilhado: é o deslize do tempo (efeito de fita) no começo; sem mudança |
| Flanger/chorus/spring (kvfx.rs) | tanh na realimentação | 1x | não medido | | | pendente |
| FM 2 op (synth_engines.rs) | seno modulado | 1x | -31 | -48 | -48 | **2x/4x** |
| FM 4 op (synth_engines.rs) | idem + realimentação | 1x | -0,4 (ctrl 0,6) | -1 | -3 | **defeito**: realimentação do op4 cresce com o índice e vira ruído (caos), não é serrilhado. Pendente de decisão (muda o som dos presets FM 4 op) |
| FM-X DX7 (fm.rs) | 8 op | 1x | -25 a 1760 Hz, -89 a 440 Hz | | | pendente: o DX7 original também serrilha (parte do caráter); 2x exige refazer os envelopes |
| PHASE DIST (synth_engines.rs) | fase dobrada | 1x | -14 | -30 | -31 | **2x/4x** |
| RING/AM (synth_engines.rs) | produto | 1x | -23 | -39 | -41 | **2x/4x** |
| iPD (synth_engines.rs) | fase + anel | 1x | -30 | -49 | -49 | **2x/4x** |
| DCO, LA, ENSEMBLE (synth_engines.rs) | polyBLEP | 1x | -28 | -41 | -40 | **2x/4x** |
| WAVETABLE / PPG (synth_engines.rs) | tabelas por oitava | 1x | -54 | -67 | -67 | OK (PPG 8 bits é proposital) |
| Pianos elétricos, CP, clavinet (ep.rs, eptone.rs, cp.rs, clav.rs) | captador/tanh | 1x | -100 a -122 (parte B) | | | OK |
| Órgão Vox (organ.rs, divisores polyBLEP) | | 1x | -52 (parte B) | | | pendente: osciladores por nota |

Em 44,1 kHz tudo piora 2 a 7 dB (DRIVE -33, PHASE DIST -7); em 96 kHz melhora (DRIVE -68,
FM 2 op -61). Arquivos completos: `kv-aliasing 93 44100`, `93 48000`, `93 96000`.

## A/B de som

- DESLIGADA: `kv-golden compare` 159/159 cenários idênticos bit a bit ao main.
- ECONÔMICA x main (`kv-golden spectrum`): volume igual (±0,1 dB, pior -0,35 dB num triângulo
  com passa-altas); bandas iguais a ±0,4 dB, menos FM 4 op (-9 dB em 16 kHz: é o ruído/serrilhado
  que sai) e "tudo" (-3 dB em 403 Hz: as três seções tocam as mesmas notas e cada uma ganha um
  atraso diferente, 0,65–0,75 ms, o que muda a soma de parciais iguais; ver Pendências).
- MÁXIMA x main: igual à ECONÔMICA mais o triângulo dobrado (-2 dB em 6 kHz, serrilhado que sai).
- Testes novos: `sobreamostragem_tira_serrilhado_do_agudo`, `sobreamostragem_nao_muda_o_volume`
  (±0,3 dB), `sobreamostragem_motores_fm_e_pd_finitos_e_no_tom`,
  `trocar_a_sobreamostragem_tocando_nao_estala`, e os de `oversample.rs` (passagem até 20 kHz,
  rejeição > 80 dB, atraso inteiro, ganho 1).

## CPU (kv-bench, % de um núcleo, nuvem)

| Cenário | Antes | ECO | MAX |
|---|---|---|---|
| Synth analógico + DRIVE, 12 vozes | 6 | 11–12 | 17–18 |
| Synth FM 4 op, 12 vozes | 7–8 | 13 | 19–20 |
| Órgão B3 + Leslie | 3,5 | — | 3,5 |
| TUDO + todas as camadas | 34–35 | 44 | 57 |
| idem, DLL AVX2 | 31–33 | 41–43 | 55–58 |

O pior caso já estava acima da meta de 30% antes desta entrega; a sobreamostragem fica
DESLIGADA por padrão até a medição no PC (CPU meter do HISE, buffer 128 e 256, LatencyMon,
HWiNFO64 depois de 15 min).

## Pendências (não feitas nesta entrega)

1. Decidir o padrão: DESLIGADA (hoje) ou ECONÔMICA, depois de ouvir e medir no PC.
2. FM 4 op: realimentação vira ruído com OSC CTRL alto (defeito confirmado, muda o som).
3. FM-X (DX7) sem sobreamostragem.
4. Atraso diferente entre seções com a sobreamostragem ligada (compensar alinhando as seções).
5. Osciladores do Vox/Farfisa, flanger/chorus/spring: medir e decidir.
6. Validação auditiva e no computador-alvo (i7-8550U): nada aqui substitui ouvir e medir lá.
