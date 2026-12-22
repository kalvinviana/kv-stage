# REALISMO

Parâmetro `Realism` (0 a 1), desde a 0.32.0. No motor o padrão é 0, que é o som de antes, bit a bit. No
SETTINGS nasce Cheio (1), igual para todos os programas.

## O que ele faz

| Onde | O quê | Código |
|---|---|---|
| Synth, 19 motores | duas cópias de cada nota, desafinadas de 0 a 9 cents, uma de cada lado; o som inteiro fica no centro e as cópias baixam no grave. O UNISON abre mais | `corpo_motor` em `synth.rs`, e o mesmo em `synth_simd.rs` |
| Synth, ANALOG | com um oscilador, mais um de cada lado | `osciladores` em `synth.rs` |
| Synth, FM-X | as cópias são da soma das notas, com atraso curto que anda devagar | `Abre` em `synth.rs` |
| Synth, cada nota | lugar no estéreo, volume (até 0,7 dB) e afinação (até 2 cents) próprios | `pan` e `desvio` em `Voice` |
| FÍSICO, FLAUTA | sinal do filtro do tubo corrigido e tubo afinado | `physical()` em `synth_engines.rs` |
| Rhodes e Wurlitzer sem gravação Nord | parciais e ataque medidos em gravações | `cp.rs`, `rhodes_data.bin`, `wurli_data.bin` |
| Mixagem (todos) | grave abaixo de 130 Hz no centro, harmônicos do grave, reflexões de 5 a 40 ms, brilho | `corpo.rs` |

Os dados do Rhodes e do Wurlitzer saem do `ep_analise.py`. Mudou a conta de uma voz em `synth.rs`, mude também em
`synth_simd.rs`: o teste `com_realismo_tambem_e_igual_bit_a_bit` compara os dois.

## Medidas (33 músicas do kv-demos, 22/12/2026)

- **Soma em mono:** o grave abaixo de 130 Hz perde até 0,3 dB; as outras faixas, até 2,5 dB (órgão B3, que já era assim
  por causa da Leslie).
- **CPU na nuvem, 12 notas, sem efeitos:** a maioria dos motores gasta até o dobro. As maiores: RESSÍNTESE 13,7%, VETOR 9,4%,
  BANCO DE FILTROS 9,0% de um núcleo. Refazer: `KV_REALISMO=1 KV_BENCH_FILTRO="VOZ " kv-bench ficha`.
- Tudo conferido por medida; ninguém ouviu ainda no PC.

## O que falta

- Clavinet, CP e órgãos só ganharam a parte da mixagem.
- As cópias da RESSÍNTESE custam caro; se pesar no PC, usar o REALISMO Médio não adianta (o custo é o mesmo): desligar.
