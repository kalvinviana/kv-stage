# KV Stage

Instrumento de palco (piano, synth, órgão e efeitos) feito no [HISE](https://hise.dev), inspirado no
OD Stage, que lê direto a sua biblioteca do Nord Stage 4 (e parte do Stage 3). Uso pessoal.

A versão está em `hise/project_info.xml` e `tools/kv-nord/Cargo.toml` (sempre iguais); o histórico
fica no [`CHANGELOG.md`](CHANGELOG.md). As decisões de cada parte estão em
[`docs/decisoes.md`](docs/decisoes.md) e o andamento do plano mestre em
[`docs/plano-mestre-status.md`](docs/plano-mestre-status.md).

## Como funciona

- **Interface** no HISE 4.1.0 (Visual Studio 2022): painel de 1540 x 1236 com telas, listas,
  favoritos, programas (STORE / SAVE PROG / LOAD) e páginas EDITAR por módulo.
- **Motor** próprio em Rust (`tools/kv-nord`), compilado como `kv_nord.dll` e carregado pelo nó
  `kv_engine` do HISE. Tudo o que soa está nele:
  - piano: pianos `.npno` da Nord lidos direto (soltos ou dentro dos backups `.ns4b`), SFZ,
    SoundFont, Decent Sampler e WAV/FLAC; modelos de piano elétrico, CP-70/80 e Clavinet;
  - synth: 4 camadas, 16 motores (Analog, Wavetable, FM 2 op, FM-X 8 op do DX7, Phase Dist,
    Aditivo, Granular, Físico, FM 4 op, Ring/AM, DCO, PPG, Vetor, LA, iPD, Ensemble), páginas dos
    16 clássicos com EMPRESTAR, MORPH, arpejador e vocoder; amostras `.nsmp4` da Nord no lugar do
    oscilador;
  - órgão: B3, Vox, Farfisa e tubos, com Leslie;
  - efeitos por seção e por camada, AMP com IR de gabinete, reverb (algorítmico ou IR), fita,
    transformador e sobreamostragem seletiva.
- **Programas Nord**: `.ns4p` (Stage 4) e `.ns3f` (Stage 3) viram programas do KV (CRIAR PROGRAMA e
  IMPORTAR TUDO no SETTINGS).
- **Pasta do KV**: `C:\KV` (projeto do HISE em `C:\KV\KVStage`). Para usar outra pasta, defina a
  variável de ambiente `KV_ROOT` (o motor e o módulo do HISE usam ela; no script é a constante
  `KV_ROOT` do topo do `KVMotor.js`).

## Pastas

| Pasta | O que tem |
|---|---|
| `hise/` | Cópia do projeto HISE: scripts (`KVMotor.js`, gerados `KVParams.js` e `KVInterface.js`), imagens, nós (`DspNetworks/ThirdParty/kv_engine.h`, gerado) e `project_info.xml`. O projeto de verdade fica em `C:\KV\KVStage` |
| `tools/kv-nord/` | O motor (Rust): `src/` com o som e a leitura dos arquivos Nord, `src/bin/` com as ferramentas de teste, `params.json` (tabela de parâmetros, com o tier de cada um) e `gen_hise.py` (gera o `kv_engine.h` e o `KVParams.js`) |
| `tools/kv-biblioteca/` | `kv-biblioteca.exe`: lê uma pasta de sons e cataloga (piano, synth, outros) em `biblioteca.json` e `relatorio.html` |
| `tools/hise-check/` | Checagem dos scripts do HISE, rodada no GitHub a cada mudança |
| `tools/layout-gen/` | Gerador do painel (`KVInterface.js` e imagens) |
| `tools/modo-show/` | MODO SHOW: deixa o Windows em desempenho máximo para tocar (e Modo Normal para voltar) |
| `tools/render-samples/` | Script antigo do primeiro teste de piano (não é mais usado) |
| `layout/` | Desenho do painel e lista de componentes |
| `SampleMaps/` | Mapas de amostras do primeiro teste de piano |
| `docs/` | Decisões, formato do `.ns4p`, sobreamostragem e o quadro do plano mestre |

As amostras de áudio e a biblioteca Nord ficam só no seu computador e não vão para o GitHub.

## Testes e build

A cada mudança, o GitHub Actions ("Ferramentas KV (Windows)") checa os scripts do HISE, compila e
roda os testes do motor e do kv-biblioteca. No principal, publica a `kv_nord.dll` (normal e AVX2) e
as ferramentas no ramo `builds`. O `.exe` do KV Stage é exportado pelo HISE no seu PC.

Para mudar o motor sem mudar o som:

```
cd tools/kv-nord
cargo test --release --lib
cargo run --release --bin kv-golden -- render antes     # antes da mudança
cargo run --release --bin kv-golden -- render depois    # depois
cargo run --release --bin kv-golden -- compare antes depois
```

`kv-aliasing` mede o serrilhado e `kv-bench` o uso de CPU.

## Licença

Uso pessoal. O HISE gratuito é GPL. O motor e a leitura dos arquivos Nord são do KV: até 08/12/2026
o KV usava como dependência o código do ND Matrix 1 (fork `kalvinviana/nd-4-`, licença PolyForm
Noncommercial), que foi trocado por leitores próprios. A decisão sobre licença e distribuição está
em aberto (ver `docs/plano-mestre-status.md`).
