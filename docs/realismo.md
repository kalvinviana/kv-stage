# REALISMO

Parâmetro `Realism` (0 a 1), desde a 0.32.0. No motor o padrão é 0, que é o som de antes, bit a bit. No
SETTINGS nasce Cheio (1), igual para todos os programas.

## O que ele faz

| Onde | O quê | Código |
|---|---|---|
| Synth, 21 motores | duas cópias de cada nota, desafinadas de 0 a 9 cents, uma de cada lado; o som inteiro fica no centro e as cópias baixam no grave. O UNISON abre mais | `corpo_motor` em `synth.rs`, e o mesmo em `synth_simd.rs` |
| Synth, ANALOG | com um oscilador, mais um de cada lado | `osciladores` em `synth.rs` |
| Synth, FM-X | as cópias são da soma das notas, com atraso curto que anda devagar | `Abre` em `synth.rs` |
| Synth, cada nota | lugar no estéreo, volume (até 0,7 dB) e afinação (até 2 cents) próprios | `pan` e `desvio` em `Voice` |
| FÍSICO, FLAUTA | sinal do filtro do tubo corrigido e tubo afinado (desde a 0.61.1 também com o REALISMO desligado) | `physical()` em `synth_engines.rs` |
| Rhodes e Wurlitzer sem gravação Nord | parciais e ataque medidos em gravações | `cp.rs`, `rhodes_data.bin`, `wurli_data.bin` |
| Pianet T (0.41.0) | sempre medido em gravações, com ou sem o REALISMO | `cp.rs`, `pianet_data.bin` |
| Piano de cauda e de armário (0.44.0) | sempre medidos em gravações, com ou sem o REALISMO | `cp.rs`, `cauda_data.bin` |
| Piano de cauda e de armário (2ª parte) | cordas soltas que ressoam com o pedal e com as teclas abaixadas, duplex no agudo, tampo (madeira), meio pedal, barulho do pedal e da tecla voltando; com ou sem o REALISMO | `ressoa`, `tampo_soa` e `meio` em `cp.rs` |
| Piano de cauda e de armário (3ª parte) | NOVO A VELHO: cada tecla desafina e muda de volume do seu jeito, martelos mais duros, cordas que batem mais e notas mais curtas; só quando o ajuste sai do 0 (com ou sem o REALISMO) | `cents_tecla` e `idade` em `cp.rs` |
| RMI Electra-Piano, Yamaha CP-30 e Roland EP-30 (0.55.0) | calculados: ondas quadradas, de pulso e serra filtradas, sem gravação; os mesmos com ou sem o REALISMO | `gera_eletronico` e `ELET` em `cp.rs` |
| Synth, notas abaixo de 210 Hz | 2º e 3º harmônicos de cada nota, para o grave encher | `enche_grave` em `synth.rs` |
| Synth, cada nota | corte do filtro até 0,1 oitava diferente | `cut_var` em `synth.rs` |
| Synth, cada nota (2ª parte) | afinação anda devagar (até 1,6 cent), o corte do filtro respira e tocar forte abre o filtro | `cents` e `vel_oct` em `synth.rs` e `synth_simd.rs` |
| Rhodes, Wurlitzer e CP | cada batida tem dureza, volume e parciais um pouco diferentes; o abafador faz barulho conforme a corda ainda soa | `note_on` e `damp` em `cp.rs` |
| Clavinet | segunda corda por nota (queda em dois tempos), rigidez da corda, pancada da ponta, corda solta ao tirar o dedo, bobina do captador | `clav.rs` |
| Pianos Nord (`.npno`) | a gravação escolhida é a que foi tocada no volume da nota: `att` conta quantos passos de 0,375 dB ela está abaixo da mais forte. O KB TOUCH muda volume e timbre juntos | `nivel_da_forca` e `camada_do_nivel` em `piano.rs` |
| Pianos e elétricos em SFZ | valem as faixas de força do arquivo | `camada_do_arquivo` em `piano.rs` |
| Clavinet com gravação Nord | toca a gravação no lugar do modelo; as chaves de captador e tom não mexem nela | `ep_rec_slot` em `engine.rs` |
| Órgãos de tubos | parciais medidos em 42 tubos gravados, ar no ataque, tubo grave que demora a encher, vento e lugar no estéreo (sem a Leslie) | `tubo_data.bin`, `dividers` em `organ.rs` |
| B3 | mais vazamento entre rodas, teclas que dividem o sinal, corneta da Leslie com 5 caminhos dentro da caixa, cada um com o seu Doppler | `leslie` em `organ.rs` |
| Vox e Farfisa | 12 osciladores com divisores presos na fase, pares baixos no Vox, filtros fixos no Farfisa | `vida` e `dividers` em `organ.rs` |
| Mixagem (todos) | grave abaixo de 130 Hz no centro, reflexões de 5 a 40 ms, corpo (200 a 500 Hz) e presença. Só contas lineares: saturar a mixagem inteira distorce os acordes | `corpo.rs` |

Os dados do Rhodes e do Wurlitzer saem do `ep_analise.py`, e os dos tubos, do `tubo_analise.py`. Mudou a conta de uma voz em `synth.rs`, mude também em
`synth_simd.rs`: o teste `com_realismo_tambem_e_igual_bit_a_bit` compara os dois.

## Medidas (33 músicas do kv-demos, 22/12/2026)

- **Soma em mono:** o grave abaixo de 130 Hz perde até 0,3 dB; as outras faixas, até 2,5 dB (órgão B3, que já era assim
  por causa da Leslie).
- **CPU na nuvem, 12 notas, sem efeitos:** a maioria dos motores gasta até o dobro. As maiores: RESSÍNTESE 13,7% e
  BANCO DE FILTROS 9,0% de um núcleo (o VETOR gastava 9,4%; a 0.61.2 cortou mais da metade, ver [`cpu-ficha.md`](cpu-ficha.md)). Refazer: `KV_REALISMO=1 KV_BENCH_FILTRO="VOZ " kv-bench ficha`.
- **Distorção da mixagem:** abaixo de -140 dB (a primeira versão tinha -14 dB no grave, e o Kalvin ouviu como ruído).
- O Kalvin ouviu a primeira versão nas demos em 22/12: "melhorou, mas precisamos de mais realismo". Falta ouvir a segunda e tocar no PC.

## Modelo contra gravação

Erro médio por terço de oitava contra as gravações Nord do Kalvin (8 teclas, 3 forças, ataque, corpo e cauda), só para
regular os modelos: nenhum dado delas entra no repositório. Clavinet de 10,1 para 7,3 dB; CP-80 de 6,6 para 6,1 dB.
O passo de 0,375 dB do `att` saiu do 2º harmônico do Rhodes, que cresce com a força: 0,30 a 0,38 dB por passo.

## O que falta

- B3, Vox e Farfisa seguem a física do instrumento, sem gravação para comparar.
- As chaves do Clavinet (captadores, tom, mute) não agem na gravação.
- As cópias da RESSÍNTESE custam caro; se pesar no PC, usar o REALISMO Médio não adianta (o custo é o mesmo): desligar.
- Mais adiante: comparar os motores com VSTs externos no PC, com a mesma frase MIDI e o mesmo volume (tarefa 117).
