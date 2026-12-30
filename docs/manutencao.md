# Manutenção a cada 5 PRs

Pedido do Kalvin (21/12/2026): a cada 5 PRs juntados no main, uma rodada de manutenção automática, para o
projeto, no GitHub e no PC, continuar organizado e leve antes da próxima atualização.

## Quando roda

`python3 tools/manutencao/contar.py` conta os PRs juntados no main desde a última rodada. Uma rotina do
Claude roda essa conta algumas vezes por dia:

- **RODAR:** já são 5 ou mais. Faz a rodada abaixo.
- **ESPERAR:** ainda não são 5. Não faz nada.
- **ABERTO:** a manutenção anterior ainda está esperando para ser juntada. Não começa outra.

Os PRs da manutenção usam o ramo `claude/manutencao-<número da rodada>`. Eles marcam a rodada e não entram na
conta, senão uma manutenção chamaria a outra.

## O que a rodada faz

O foco são os arquivos que mudaram desde a rodada anterior (`git diff <commit da última rodada>..origin/main`).

1. **Sobras:** arquivos repetidos (`git ls-files -s | sort -k2`), cópias velhas, arquivos que ninguém usa.
2. **Código:** funções e constantes sem uso, trechos repetidos, `allow(dead_code)`, avisos do `cargo clippy`.
3. **CPU:** compilar o commit da última rodada e o de agora e comparar os dois na mesma máquina. O número que
   vale é o de instruções da rotina de áudio, que não oscila: `tools/qa/cpu.sh <commit da última rodada>`. Ele mede com o
   REALISMO desligado e no Cheio. Não conte o programa inteiro: a preparação das wavetables muda de uma vez para outra.
   Se subiu mais de 3% sem um motivo anotado no CHANGELOG, achar a causa.
4. **Testes:** o que mudou tem teste e cenário no `kv-golden`? Um motor, efeito ou modelo novo entrou também no
   `kv-bench ficha`?
5. **Documentos:** README, `docs/motores.md`, `docs/algoritmos.md`, `docs/limites-conhecidos.md`,
   `docs/arquitetura-audio.md`, planilha e relatório dizem o que o código faz hoje?
6. **Organização do GitHub** (pedido de 21/12/2026: "deixar tudo organizado", dentro da manutenção):
   `python3 tools/manutencao/organizar.py --ramos` mostra arquivos repetidos, gerados ou grandes demais, o que está
   na raiz e fora do README, links quebrados e ramos que já entraram no main. O script só mostra. Os arquivos se
   arrumam no PR da rodada. Desde 23/12/2026 os ramos "já juntados" são apagados sem perguntar ("vamos combinar fazer
   isso sem mais autorizaçao"), se o ramo está no mesmo commit do PR e inteiro no main, e guardando antes a lista com
   os commits. Ramo sem PR juntado não se apaga. O acesso do Claude ao GitHub recusa apagar ramo: isso é feito pelo PC
   do Kalvin, quando está ligado.
7. **Organização do PC** (`C:\KV`): a rotina roda na nuvem e só enxerga o PC quando ele está ligado e a pasta foi
   liberada. Se enxergar, compara o que existe com a lista de `docs/organizacao.md`, sem mudar nada, e diz o que
   sobra. Quem arruma é o `build/Organizar-PC.ps1`, que o Kalvin roda: sem opção ele só simula. Se não enxergar, a
   resposta da rodada diz que o PC não foi conferido e traz o comando da simulação. Nada no PC é apagado nem movido
   sem o sim do Kalvin.
   Cuidado: nunca sugerir tirar uma `KVStageNN.dll` de `DspNetworks\Binaries\dll\Dynamic Library`. Com um buraco na
   numeração, o HISE pode gravar o nó novo com número baixo e continuar usando o velho.

## Regras

- **O som não muda.** `kv-golden hashes` antes e depois tem de dar igual, bit a bit. O que mudaria o som vira
  tarefa na planilha.
- **Nenhum parâmetro muda de lugar** e nenhum recurso novo entra.
- **Não apaga arquivo sem o sim do Kalvin** quando ele tem algo que não existe em outro lugar ou quando há dúvida
  se o PC usa. Vira tarefa "Aguardando você".
- **Não mexe em arquivo que outro PR aberto está mudando.**
- Um PR só, pequeno. O que não couber vira tarefa na planilha.
- O PR atualiza README, planilha e relatório juntos (`python3 tools/tarefas/gerar.py --planilha`), acrescenta a
  linha da rodada na tabela abaixo. Desde 23/12/2026 ele entra no main sozinho ("Juntar sozinho daqui em diante"), com
  todos os testes do GitHub passados e o som igual; o Kalvin é avisado depois. Vale só para o PR da manutenção. Na
  dúvida, ou se o som, a CPU ou os parâmetros mudarem, pergunta antes.
- Sem nada para arrumar, o PR leva só a linha da tabela: é ela que mostra que a rodada foi feita.

## Rodadas

| Rodada | Data | Até o PR | Commit revisado | CPU (instruções) | O que mudou | O que ficou como tarefa |
|---|---|---|---|---|---|---|
| 1 | 21/12/2026 | #90 | f6ee5c9 | 7,11 bilhões na 0.19.1, 7,14 na 0.29.0 (+0,4%) | 5 funções sem uso tiradas do motor; os 5 motores novos do synth na ficha de CPU e em `docs/motores.md`; cópias antigas do pacote V4 apagadas da raiz (tarefa 97, com o sim do Kalvin) | nada |
| 2 | 22/12/2026 | #97 | cacbf08 | 3,79 bilhões na 0.31.0 (-47% que na 0.29.0, pelo SIMD); com `KV_SIMD=0`, 7,19 | 3 listas de nomes sem uso tiradas do motor; ficha de CPU com o synth medido de novo com o SIMD; arquitetura e memória do áudio em dia com o SIMD e o VOLUME DA SAIDA | nada |
| 3 | 22/12/2026 | #110 | cb9f45e | 3,84 bilhões na 0.32.3 com o REALISMO desligado (+1,4%); 4,33 com ele no Cheio (+14%, motivo no CHANGELOG da 0.32.0) | a conta de CPU do PR mede também com o REALISMO; ficha de CPU com ele; números das rodadas 1 e 2 refeitos só com a rotina de áudio | 125 |
| 4 | 22/12/2026 | #119 | c010f6b | 3,85 bilhões na 0.36.0 com o REALISMO desligado e 4,33 no Cheio (iguais à rodada 3) | pasta `telas/` tirada (54 imagens do teste das telas, 18 MB, que entraram por engano no PR #116); MONO na arquitetura do áudio | tirar `BQI_ROUTE`, sem uso no `KVBoutique.js`, junto com a próxima mudança de tela (sozinha, só faria o GitHub gerar o motor de novo) |
| 5 | 23/12/2026 | #131 | 0199a64 | 3,85 bilhões na 0.38.2 com o REALISMO desligado e 4,33 no Cheio (iguais à rodada 4) | documentos em dia: número de parâmetros no README, erro no motor e troca de piano na arquitetura do áudio, limites do SFZ | tirar `BQI_ROUTE` do `KVBoutique.js` e pôr o comentário do PANIC de volta em cima de `panic` no `engine.rs`, junto com a próxima mudança de tela ou de motor |
| 6 | 24/12/2026 | #144 | 9e0e0a0 | 3,85 bilhões na 0.39.0 com o REALISMO desligado e 4,33 no Cheio (iguais à rodada 5) | variável vazia `BQI_ROUTE` tirada do `KVBoutique.js`; comentário do PANIC no lugar no `engine.rs`; curva de força do teclado na arquitetura do áudio; regra dos ramos e de juntar o PR da rodada | nada |
| 7 | 28/12/2026 | #165 | ea69b43 | 3,88 bilhões na 0.58.0 com o REALISMO desligado e 4,36 no Cheio (+0,8%) | o `Organizar-PC.ps1` deixa as cópias `backup\antes-*` no lugar; pianos calculados na ficha de CPU; documentos em dia (número de parâmetros, POLIFONIA nas quatro camadas, núcleos extras, tabelas congeladas) | nada |
| 8 | 28/12/2026 | #173 | 45d61af | 3,88 bilhões na 0.61.1 com o REALISMO desligado e 4,36 no Cheio (+0,1%) | VCO SUB e VPM na ficha de CPU e em `docs/algoritmos.md`; VPM na parte B do `kv-aliasing`; serrilhado de todos os motores medido de novo; documentos e comentários do SIMD em dia | nada |
| 9 | 29/12/2026 | #184 | c44baca | 3,88 bilhões na 0.63.0 com o REALISMO desligado e 4,36 no Cheio (iguais à rodada 8); a 0.63.1 só mudou a leitura de programas do Wave 2 | nada para arrumar no código nem nos documentos; o PR leva só esta linha, para não dar conflito com os PRs #181 e #183, abertos | passar o #184 (e o #181 e o #183, se entrarem) para "Juntado" na planilha e pôr os commits das versões 0.61.3 a 0.63.1 no CHANGELOG (feito na rodada 10) |
| 10 | 29/12/2026 | #188 | 13b7a49 | 3,88 bilhões na 0.65.0 com o REALISMO desligado (igual à rodada 9) e 4,37 no Cheio (+0,2%) | documentos em dia com a divisão do código (PR #183); `tools/programas/` na tabela de pastas do README; commits das versões 0.61.3 a 0.65.0 no CHANGELOG | em `src/cenarios.rs`, três comentários dizem que `SYN_FACTORY` está no `KVMotor.js`, e agora está no `KVSons.js`: acertar junto com a próxima mudança de motor (sozinhos, só fariam o GitHub gerar o motor de novo) |
