# Polifonia e roubo de vozes (synth)

Cada camada do synth tem até 16 vozes; POLIFONIA (`SynthPolyphony`, padrão 12) limita quantas
tocam juntas para dosar a CPU. O botão vale nas quatro camadas (até a 0.57.0 só valia na A, e as
outras ficavam em 12). Quando chega uma nota e todas estão ocupadas, uma voz é roubada.

## Ordem de escolha (desde dez/2026)

1. **Voz livre**, se ainda não chegou no limite.
2. **Voz já solta mais baixa** (a que está mais no fim da soltura): é a que menos se ouve sumir.
   Antes era a solta mais antiga, que pode ainda estar forte se foi solta por último.
3. **Tecla segura mais antiga**, menos a nota mais grave quando há 3 ou mais seguras: o baixo do
   acorde fica (antes ele era o primeiro a sair, porque costuma ser tocado primeiro).

A voz roubada não some de uma vez: o que ela estava somando na saída cai a zero em ~3 ms
(`steal_tail`), sem estalo.

## Contagem

`KvSynth::steals` conta as vozes roubadas e `steals_held` quantas delas com a tecla ainda segura
(a que se ouve cortar). Se `steals_held` sobe tocando normal, vale subir a POLIFONIA.

## Testes

- `synth::tests::voice_stealing_prefers_quiet_released_and_keeps_the_bass`: as três regras.
- `synth::tests::stolen_voice_fades_instead_of_clicking`: sem estalo no roubo.
- kv-golden `syn_roubo_poly4`: muda com esta regra (de propósito); os outros cenários ficam iguais.
