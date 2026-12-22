# Arquitetura do áudio

## Peças

- **HISE** (pasta `hise/`): telas, scripts (`KVMotor.js`, `KVInterface.js`), presets e o nó que chama o motor.
- **Motor** (`tools/kv-nord`, compilado como `kv_nord.dll`): todo o som. A tabela de parâmetros (`engine.rs`) é a única fonte; `params.json`, `kv_engine.h` e `KVParams.js` são gerados dela.
- **kv-biblioteca** (`tools/kv-biblioteca`): leitura da pasta NORD e dos backups para os painéis.

## Caminho do som (um bloco)

`KvEngine::render_add` corta o bloco onde há rampa de volume ou troca de SOBREAMOSTRAGEM e chama `render_block`:

1. **Trabalhos independentes, divididos entre os núcleos** (desde a 0.18.0): cada camada do synth, o órgão inteiro e o piano inteiro rodam em paralelo (`pool.rs`). A soma é feita depois, sempre na mesma ordem, então o som é o mesmo bit a bit com qualquer número de núcleos.
2. **Cada seção**: piano (amostras Nord ou modelos Rhodes/Wurli/Clav/CP), synth (até 4 camadas, 21 motores, `synth.rs` e `synth_engines.rs`; com 2 notas ou mais, 4 ou 8 são calculadas juntas em SIMD, `synth_simd.rs`, [`simd-vozes.md`](simd-vozes.md)), órgão (`organ.rs`, Leslie).
3. **Atraso de alinhamento**: com a sobreamostragem ligada, cada caminho é atrasado até o mais lento, para tudo sair junto.
4. **AMP e efeitos de cada seção** (`ampsim.rs`, `kvfx.rs`, IRs em `irconv.rs`), depois o **master**: corpo e estéreo do REALISMO (`corpo.rs`, [`realismo.md`](realismo.md)), transformador (`trafo.rs`), efeitos, fita (`tape.rs`), CALOR (`warmth.rs`), volume (MASTER e VOLUME DA SAIDA, `OutputBoost`) e proteção de pico (`limiter.rs`).

## Regras da thread de áudio

Sem alocar memória, sem travas que possam esperar, sem disco: o que precisa disso (IRs, amostras, wavetables) é preparado em outras threads e entregue pronto (`docs/threads-e-alocacoes.md`). O teste `sem_alocacao` confere no CI.

## Como se confere

`docs/testes-audio.md` (testes), `docs/algoritmos.md` (motores), `docs/compatibilidade-presets.md` (presets), `docs/benchmark-pc-alvo.md` (CPU no PC), `docs/limites-conhecidos.md`.
