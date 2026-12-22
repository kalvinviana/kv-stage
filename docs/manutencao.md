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
   vale é o de instruções, que não oscila:
   `KV_NUCLEOS=1 KV_BENCH_SEG=1 KV_BENCH_FILTRO="máxima, bloco 128" valgrind --tool=callgrind kv-bench`.
   Se subiu mais de 3% sem um motivo anotado no CHANGELOG, achar a causa.
4. **Testes:** o que mudou tem teste e cenário no `kv-golden`? Um motor, efeito ou modelo novo entrou também no
   `kv-bench ficha`?
5. **Documentos:** README, `docs/motores.md`, `docs/algoritmos.md`, `docs/limites-conhecidos.md`,
   `docs/arquitetura-audio.md`, planilha e relatório dizem o que o código faz hoje?
6. **Organização do GitHub** (pedido de 21/12/2026: "deixar tudo organizado", dentro da manutenção):
   `python3 tools/manutencao/organizar.py --ramos` mostra arquivos repetidos, gerados ou grandes demais, o que está
   na raiz e fora do README, links quebrados e ramos que já entraram no main. O script só mostra. Os arquivos se
   arrumam no PR da rodada. Um ramo só é apagado com o sim do Kalvin, e só se estiver na lista "já juntados".
   O acesso do Claude ao GitHub recusa apagar ramo: a resposta da rodada traz o comando para ele rodar no PC.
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
  linha da rodada na tabela abaixo e espera o sim do Kalvin para entrar no main.
- Sem nada para arrumar, o PR leva só a linha da tabela: é ela que mostra que a rodada foi feita.

## Rodadas

| Rodada | Data | Até o PR | Commit revisado | CPU (instruções) | O que mudou | O que ficou como tarefa |
|---|---|---|---|---|---|---|
| 1 | 21/12/2026 | #90 | f6ee5c9 | 11,38 bilhões na 0.19.1, 11,51 na 0.29.0 (+1,2%) | 5 funções sem uso tiradas do motor; os 5 motores novos do synth na ficha de CPU e em `docs/motores.md`; cópias antigas do pacote V4 apagadas da raiz (tarefa 97, com o sim do Kalvin) | nada |
| 2 | 22/12/2026 | #97 | cacbf08 | 7,37 bilhões na 0.31.0 (-36% que na 0.29.0, pelo SIMD); com `KV_SIMD=0`, 11,47 (igual à rodada 1) | 3 listas de nomes sem uso tiradas do motor; ficha de CPU com o synth medido de novo com o SIMD; arquitetura e memória do áudio em dia com o SIMD e o VOLUME DA SAIDA | nada |
