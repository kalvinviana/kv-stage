# Curvas de força por teclado (SETTINGS > SEU TECLADO)

Cada teclado manda a força de um jeito. Com a mesma mão, um chega fácil a 127 e outro para em 100. A curva
troca a força que o teclado manda pela que o KV Stage usa, para o som responder parecido em qualquer um.

## Como funciona

- **Onde entra:** no `onNoteOn` do `Interface.js`, que chama `kvForcaNota` (`KVSettings.js`) antes de a nota chegar ao
  motor. Vale para todos os sons e não mexe na resposta de cada um: é uma etapa antes dela.
- **Padrao:** a força passa como veio. É como o programa nasce.
- **Onde fica guardada:** no `settings.json`, pelo nome do teclado. Não é parâmetro do motor e não vai nos programas.
- **Entre os pontos** a curva é reta. Uma nota nunca vira força 0: a mais fraca ainda soa.
- **Outro:** "Sai forte demais" abaixa o meio da curva e "Sai fraco demais" levanta. São ajustes do KV Stage, para
  quem não achar o seu modelo.

## De onde vêm

Da página [Velocity curves for MIDI keyboards](https://www.modartt.com/velocity_curves), da Modartt (lida em
23/12/2026): 150 curvas de 113 modelos, medidas por usuários do Pianoteq. Aqui estão as dos modelos mais comuns, uma por
modelo. Ficaram de fora as que não chegam a 127 ou voltam para trás.

Limites: foram ajustadas de ouvido por pessoas diferentes, com o Pianoteq, e a página quase nunca diz qual ajuste de toque
o teclado usava. São um ponto de partida. Deixe o toque do teclado no normal de fábrica antes de escolher.

**Casio PX-330:** não há curva publicada para ele. Um dono relata que ele cobre de 1 a 127 de forma natural no ajuste de
fábrica ([fórum da Modartt](https://forum.modartt.com/viewtopic.php?id=2131)). A opção PX-330 usa a curva publicada para o
PX-200 e o PX-130, da mesma linha, que fica a no máximo 5 pontos do Padrao. Que os três têm a mesma resposta é
suposição, não foi medido.

## Teclados

| Marca | Modelos |
|---|---|
| Casio | PX-330, PX-130 / PX-200, PX-150 / PX-350, PX-750, PX-S1000, CDP-100, CDP-130 |
| Yamaha | CP33, CP88, MOX8, P-45, P-80, P-115, P-255, P-515, DGX-670, PSR-E343 |
| Roland | FP-7, FP-10, FP-90, FP-90X, RD-300GX, RD-700GX, RD-700NX, Juno-DS88, Juno Stage |
| Nord | Electro 3, Piano 2 HP |
| Korg | D1, Kronos, SP-170, SP-300 |
| Kawai | ES7, ES110, MP8, MP11, VPC1 |
| Kurzweil | PC3X |
| Studiologic | Numa Piano X GT, SL73 / SL88 Studio, SL-880, VMK-188 Plus |
| Arturia | KeyLab 88 MkII |
| M-Audio | Hammer 88, Keystation 88 MK3 |
| Akai | MPK88 |
| Alesis | Q49 |
| N. Instruments | Kontrol S88 MK3 |
| Outro | Sai forte demais, Sai fraco demais |

## Acrescentar um teclado

Uma linha em `TECLADOS` (`hise/Scripts/KVSettings.js`): marca, modelo, forças que o teclado manda e forças que o KV usa, sempre
subindo e terminando em 127. Depois `node tools/qa/testar-teclado.js`.
