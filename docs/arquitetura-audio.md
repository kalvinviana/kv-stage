# Arquitetura do áudio

## Peças

- **HISE** (pasta `hise/`): telas, scripts (`KVMotor.js`, `KVInterface.js`), presets e o nó que chama o motor.
- **Motor** (`tools/kv-nord`, compilado como `kv_nord.dll`): todo o som. A tabela de parâmetros (`engine.rs`) é a única fonte; `params.json`, `kv_engine.h` e `KVParams.js` são gerados dela.
- **kv-biblioteca** (`tools/kv-biblioteca`): leitura da pasta NORD e dos backups para os painéis.

## Caminho do som (um bloco)

Antes do motor, a força de cada nota passa pela curva do teclado escolhido no SETTINGS (`kvForcaNota`, no `KVMotor.js`;
[`curvas-de-forca.md`](curvas-de-forca.md)). No Padrao ela não muda.

`KvEngine::render_add` corta o bloco onde há rampa de volume ou troca de SOBREAMOSTRAGEM e chama `render_block`:

1. **Trabalhos independentes, divididos entre os núcleos** (desde a 0.18.0): cada camada do synth, o órgão inteiro e o piano inteiro rodam em paralelo (`pool.rs`). A soma é feita depois, sempre na mesma ordem, então o som é o mesmo bit a bit com qualquer número de núcleos.
2. **Cada seção**: piano (amostras Nord ou modelos Rhodes/Wurli/Clav/CP), synth (até 4 camadas, 22 motores, `synth.rs` e `synth_engines.rs`; com 2 notas ou mais, 4 ou 8 são calculadas juntas em SIMD, `synth_simd.rs`, [`simd-vozes.md`](simd-vozes.md)), órgão (`organ.rs`, Leslie).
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
4. O fim do `KVBoutique.js` lê o quadro a cada 33 ms e redesenha só as luzes que mudaram ou os visores da página aberta.
   Com um nó anterior à 0.35.0, sem DisplayBuffer, nada disso liga.
