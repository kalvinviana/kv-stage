# KV Stage

Instrumento de palco (piano, órgão e synth) feito no [HISE](https://hise.dev), inspirado no OD Stage,
que lê direto a sua biblioteca do Nord Stage 4 (e parte do Stage 3). Uso pessoal.

**Versão atual: 0.13.0** (15/12/2026). O que mudou em cada versão está no [CHANGELOG.md](CHANGELOG.md).
A tela SETTINGS do programa mostra a versão e o build do motor que está rodando. As decisões de cada
parte estão em [`docs/decisoes.md`](docs/decisoes.md) e o andamento do plano mestre (STAGE e BOUTIQUE no
mesmo motor) em [`docs/plano-mestre-status.md`](docs/plano-mestre-status.md).

## Como funciona

- **Interface:** scripts do HISE (`hise/Scripts/KVMotor.js` e outros). O projeto de verdade fica no PC,
  em `C:\KV\KVStage`; o repositório guarda uma cópia.
- **Som:** motor próprio em Rust (`tools/kv-nord`), que vira a `kv_nord.dll` usada pelo HISE.
  Faz piano, pianos elétricos (incluindo CP-70 e CP-80), clavinet, órgão (B3, Vox, Farfisa e dois de
  tubos, com Leslie), synth com 16 motores (analógico, wavetable, FM de 2, 4 e 8 operadores e outros),
  efeitos, IRs, vocoder e leitura dos programas e amostras do Nord.
- **Parâmetros:** 801, listados em `tools/kv-nord/params.json`, cada um com o seu tier (macro do palco,
  painel do palco, só na edição fina ou escondido). A tabela só cresce no fim, para os presets antigos
  abrirem igual (um teste confere).
- **Pasta do KV:** `C:\KV`. Para usar outra, defina a variável de ambiente `KV_ROOT` (motor, módulo do
  HISE e ferramentas usam ela; no script é a constante `KV_ROOT` do topo do `KVMotor.js`).
- **Compilação automática:** o GitHub Actions "Ferramentas KV (Windows)" testa cada PR e, a cada mudança
  no main, publica a `kv_nord.dll` e as ferramentas no ramo `builds`. O `.exe` do KV Stage é gerado no
  HISE, no PC.

## Estado atual

- [x] HISE 4.1.0 compilado no PC (`build/Compilar-HISE.bat`)
- [x] Piano com amostras e efeitos em tempo real
- [x] Leitura direta da pasta NORD (programas, backups, amostras), sem converter
- [x] Synth com os clássicos dos anos 70 a 90, arpejador e MORPH
- [x] Órgão com cinco modelos e Leslie
- [x] Painel, programas com STORE / SAVE PROG / LOAD, listas com busca e favoritos
- [x] Versão e build do motor na tela SETTINGS
- [ ] Tela Boutique (edição completa): em esboço, ver abaixo
- [ ] Gerar o `.exe` no HISE com a `kv_nord.dll` mais recente
- [ ] Conferir o som com ASIO da UR22 e o fechar no X do `.exe`

## Testes

Para mudar o motor sem mudar o som:

```
cd tools/kv-nord
cargo test --release --lib
cargo run --release --bin kv-golden -- render antes     # antes da mudança
cargo run --release --bin kv-golden -- render depois    # depois
cargo run --release --bin kv-golden -- compare antes depois
```

`kv-aliasing` mede o serrilhado e `kv-bench` o uso de CPU.

## Tela Boutique (esboço)

A tela Boutique mostra todos os ajustes do motor, organizados por seção. O esboço 3 está em
`layout/boutique-esboco-3/`: seis telas, o parecer sobre a revisão do esboço 2 e o código Python que
desenha as telas. A legenda e o jeito de rodar estão no `LEIA-ME.txt` da pasta.

## Pastas

| Pasta | O que tem |
|---|---|
| `hise/` | Cópia do projeto HISE (scripts, redes DSP, imagens, `project_info.xml`) |
| `tools/kv-nord/` | Motor de som em Rust (vira a `kv_nord.dll`) e a lista de parâmetros |
| `tools/kv-biblioteca/` | Ferramenta que lê e organiza bibliotecas de sons (Nord, SFZ, SF2, Decent Sampler, WAV) |
| `tools/hise-check/` | Checagem dos scripts do HISE sem abrir o HISE |
| `tools/layout-gen/` | Gerador do painel |
| `tools/modo-show/` | Atalhos para o Modo Show do Windows |
| `tools/render-samples/` | Script antigo do primeiro teste de piano (não é mais usado) |
| `layout/` | Layout oficial do painel e os esboços da tela Boutique |
| `kvnord/` | Catálogos e listas que o programa lê (programas Nord, sons do synth, caminhos de IR) |
| `docs/` | Anotações: decisões, formato dos programas `.ns4p`, sobreamostragem e o quadro do plano mestre |
| `build/` | Script que compila o HISE no Windows |
| `SampleMaps/` | Mapas de amostras do piano |
| `Scripts/`, `Images/`, `Layout/`, `DspNetworks/`, `Presets/` e outras na raiz | Arquivos do pacote V4 (PR #31) |

As amostras de áudio (`Samples/`) ficam só no seu computador: são geradas a partir da sua
biblioteca Nord e não vão para o GitHub.

## Licença

Uso pessoal. O HISE gratuito é GPL. O motor e a leitura dos arquivos Nord são do KV: até 08/12/2026
o KV usava como dependência o código do ND Matrix 1 (fork `kalvinviana/nd-4-`, licença PolyForm
Noncommercial), que foi trocado por leitores próprios. A decisão sobre licença e distribuição está
em aberto (ver `docs/plano-mestre-status.md`).
