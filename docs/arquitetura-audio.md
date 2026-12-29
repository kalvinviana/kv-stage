# Arquitetura do áudio

## Peças

- **HISE** (pasta `hise/`): telas, scripts (mapa abaixo), presets e o nó que chama o motor.
- **Motor** (`tools/kv-nord`, compilado como `kv_nord.dll`): todo o som. A tabela de parâmetros (`engine/parametros.rs`) é a única fonte; `params.json`, `kv_engine.h` e `KVParams.js` são gerados dela.
- **kv-biblioteca** (`tools/kv-biblioteca`): leitura da pasta NORD e dos backups para os painéis.

## Caminho do som (um bloco)

Antes do motor, a força de cada nota passa pela curva do teclado escolhido no SETTINGS (`kvForcaNota`, no `KVSettings.js`;
[`curvas-de-forca.md`](curvas-de-forca.md)). No Padrao ela não muda.

`KvEngine::render_add` corta o bloco onde há rampa de volume ou troca de SOBREAMOSTRAGEM e chama `render_block`:

1. **Trabalhos independentes, divididos entre os núcleos** (desde a 0.18.0): cada camada do synth, o órgão inteiro e o piano inteiro rodam em paralelo (`pool.rs`). A soma é feita depois, sempre na mesma ordem, então o som é o mesmo bit a bit com qualquer número de núcleos.
2. **Cada seção**: piano (amostras Nord ou modelos Rhodes/Wurli/Clav/CP), synth (até 4 camadas, 23 motores, `synth.rs` e `synth_engines.rs`; com 2 notas ou mais, 4 ou 8 são calculadas juntas em SIMD, `synth_simd.rs`, [`simd-vozes.md`](simd-vozes.md)), órgão (`organ.rs`, Leslie).
3. **Atraso de alinhamento**: com a sobreamostragem ligada, cada caminho é atrasado até o mais lento, para tudo sair junto.
4. **AMP e efeitos de cada seção** (`ampsim.rs`, `kvfx.rs`, IRs em `irconv.rs`), depois o **master**: corpo e estéreo do REALISMO (`corpo.rs`, [`realismo.md`](realismo.md)), transformador (`trafo.rs`), efeitos, fita (`tape.rs`), CALOR (`warmth.rs`), MONO e GRAVE MONO (`mono.rs`), volume (MASTER e VOLUME DA SAIDA, `OutputBoost`) e proteção de pico (`limiter.rs`).

## Regras da thread de áudio

Sem alocar memória, sem travas que possam esperar, sem disco: o que precisa disso (IRs, amostras, wavetables) é preparado em outras threads e entregue pronto (`docs/threads-e-alocacoes.md`). O teste `sem_alocacao` confere no CI.

## Se algo dá errado no meio do som (0.36.2)

- **Erro no motor:** o bloco sai em silêncio, as notas são soltas e o HISE continua. Com 3 erros seguidos o motor se
  cala por 1 segundo e tenta de novo sozinho (`render_guarded`, em `lib.rs`).
- **Troca de piano:** o piano novo entra numa segunda vaga, e as notas que soam terminam no antigo. Se a vaga ainda
  tem notas (duas trocas seguidas), elas somem em uns 30 ms e só então o piano novo entra (`poll`, em `piano.rs`).

## Como se confere

`docs/testes-audio.md` (testes), `docs/algoritmos.md` (motores), `docs/compatibilidade-presets.md` (presets), `docs/benchmark-pc-alvo.md` (CPU no PC), `docs/limites-conhecidos.md`.

## Som para a tela (0.35.0)

As luzes do STAGE e os visores da BOUTIQUE recebem do motor um quadro de 1024 números, umas 30 vezes por segundo.

1. O script diz o que quer ver pelo parâmetro "Visores" do nó, que não faz parte da tabela do motor nem dos programas:
   0 nada, 1 luzes do STAGE, 10 a 13 uma camada do synth, 14 synth inteiro, 20 piano, 30 órgão, 40 saída.
2. `tools/kv-nord/src/visores.rs` mede e monta o quadro (posições no alto do arquivo) sem alocar memória. No modo 0
   não faz conta; no modo 1 mede só o nível de cada camada.
3. O nó (`kv_engine.h`) grava o quadro no DisplayBuffer 0 do HISE. O nó troca o tipo padrão do DisplayBuffer, que não
   aceita menos de 4096 números e giraria o quadro.
4. O fim do `KVBoutiqueTela.js` lê o quadro a cada 33 ms e redesenha só as luzes que mudaram ou os visores da página aberta.
   Com um nó anterior à 0.35.0, sem DisplayBuffer, nada disso liga.

## Onde está cada parte do código

Desde 29/12/2026 os arquivos grandes são divididos por assunto. O motor fica em `tools/kv-nord/src`: cada arquivo
da primeira coluna tem uma pasta com o mesmo nome, e as partes privadas continuam vistas só dentro dela.

| Arquivo | O que ficou nele | Na pasta |
|---|---|---|
| `engine.rs` | o motor (`KvEngine`), criar e carregar | `parametros` (a tabela), `aplica` (cada parâmetro no som), `notas` (notas, pedais, PANIC), `secoes` (piano, órgão, synth e efeitos de cada um), `render` (o bloco de áudio), `diag` |
| `synth.rs` | o synth (`KvSynth`), vozes e o som de cada amostra | `arpejador`, `filtros`, `ondas` (ANALOG), `voz` (envelope e oscilador) |
| `synth_engines.rs` | os motores do synth além do ANALOG | `tabelas` (wavetables), `graos` (GRANULAR) |
| `piano.rs` | o tocador de amostras (`KvPiano`) | `banco` (abrir `.npno`, `.nsmp4`, SFZ...), `ressonancia` (pedal e cordas soltas) |
| `cp.rs` | os pianos calculados (`KvCp`) | `dados` (gravações analisadas e vozes eletrônicas), `cordas` (cordas soltas, tampo e tampa) |
| `kvfx.rs` | a cadeia de efeitos (`KvFx`) | `modulacao`, `amp`, `espaco` (eco e reverb), `ir`, `filtros` |
| `nordlib.rs` | achar e abrir a pasta NORD | `zip`, `programas` (Stage 3 e 4), `catalogo` |

Os testes de cada um estão em `tests.rs`, na mesma pasta.

As telas ficam em `hise/Scripts`. Para o HISE é um script só: o `Interface.js` inclui os arquivos nesta ordem, e um
nome só pode ser usado depois do arquivo que o cria. Arquivo novo entra lá, e os testes seguem a mesma lista.

| Arquivo | O que tem |
|---|---|
| `KVInterface.js` | o painel do STAGE: botões, faders e luzes |
| `KVParams.js` | a tabela de parâmetros (gerado, não editar) |
| `KVMotor.js` | a ligação do painel com o motor: valores, listas, camadas e visores |
| `KVSons.js` | sons do synth e do órgão, coluna de efeitos e escolha do piano |
| `KVNord.js` | catálogo da pasta NORD, abrir um programa e a marca de alteração (*) |
| `KVEditar.js`, `KVEditarSynth.js`, `KVEditarPagina.js` | o painel EDITAR |
| `KVPresets.js` | os programas de fábrica, bancos K (gerado por `tools/programas/gerar.py`, não editar) |
| `KVProgramas.js` | sons em arquivo e os PROGRAMAS dos bancos A a H, N (pasta NORD) e K (fábrica) |
| `KVListas.js` | setas e listas das telas |
| `KVTeclado.js` | rodas, teclado da tela e programas da pasta NORD |
| `KVSettings.js` | SETTINGS, SEU TECLADO, OTIMIZAR O PC, janela e driver de áudio |
| `KVBoutique.js` | a BOUTIQUE: medidas, valores, células e moldura |
| `KVBoutiqueVisores.js`, `KVBoutiqueSynth.js`, `KVBoutiquePassos.js`, `KVBoutiquePaginas.js` | visores, páginas do SYNTH, EDITAR PASSOS e as outras páginas |
| `KVBoutiqueTela.js` | desenho da tela, ações, tamanho da janela e o que se mexe com o som |
