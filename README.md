# KV Stage

Instrumento de palco (piano, synth e órgão) feito no [HISE](https://hise.dev), inspirado no OD Stage,
usando a sua biblioteca do Nord Stage 4 e o conhecimento do formato Nord do projeto ND Matrix 1
(fork `kalvinviana/nd-4-`). Uso pessoal.

## Estado atual

- [x] Visual Studio 2022 instalado no notebook
- [x] HISE 4.1.0 baixado em `C:\KV\hise410` (Intel IPP desligado, SDKs ASIO e VST3 extraídos)
- [x] Compilar o HISE (`build/Compilar-HISE.bat`) — HISE.exe gerado sem erros
- [x] Primeiro teste do piano: Royal Grand 3D, 30 notas x 4 intensidades (`SampleMaps/`)
- [x] Projeto HISE do KV Stage com o piano (C:\KV\KVStage, Sampler com o mapa RoyalGrand)
- [x] Piano seco (sem efeitos): 44 notas x 5 intensidades (`SampleMaps/RoyalGrandDry.xml`)
- [x] Efeitos do HISE no piano: Parametric EQ, Chorus, Delay, Simple Reverb (em tempo real)
- [ ] Painel com botões para os efeitos
- [ ] Leitura direta dos arquivos Nord (sem converter)
- [ ] Synth e órgão
- [ ] Painel, programas, favoritos e busca

## Pastas

| Pasta | O que tem |
|---|---|
| `build/` | Script que compila o HISE no Windows |
| `SampleMaps/` | Mapas de amostras (HISE `.xml` e `.sfz`) |
| `tools/render-samples/` | Script que gera as amostras a partir do backup Nord com o `ns4` do ND Matrix 1 |
| `hise/` | Cópia do projeto HISE (`project_info.xml` e `XmlPresetBackups/KVStage.xml`); o projeto de verdade fica em `C:\KV\KVStage` |
| `docs/` | Anotações do projeto |

As amostras de áudio (`Samples/`) ficam só no seu computador: são geradas a partir da sua
biblioteca Nord e não vão para o GitHub.

## Licença

O HISE gratuito é GPL. O código do ND Matrix 1 é PolyForm Noncommercial. Por isso o KV Stage
é, por enquanto, só para uso pessoal: para distribuir, as partes vindas do ND precisam ser reescritas.
