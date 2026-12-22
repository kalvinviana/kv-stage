## Contexto

Integra o pacote **KV Unified V4** (motor Rust unificado FM + tiers + macros multi-alvo, scripts HISE 4.1.0 UI-04/05 e assets do Esboço 3).

## Checklist de PR

- [ ] Branch criada a partir da `main` atual
- [ ] Commits com mensagem descritiva (`feat`, `fix`, `docs` ou `chore`)
- [ ] Sem `Samples/`, `target/`, binarios, `.log` ou credenciais/tokens no diff
- [ ] `README.md` atualizado junto com a mudança (versão, estado atual, passos do PC, pastas), ou nada nele mudou
- [ ] Planilha, README e relatório da auditoria atualizados juntos (`python3 tools/tarefas/gerar.py --planilha`)
- [ ] Motor Rust compila (`cargo build --release`, se aplicavel)
- [ ] HISE compila e abre sem erro de script (se aplicavel)
- [ ] Testado localmente (descrever o que foi verificado)

## Issues / itens relacionados

- `RUST-01`, `RUST-03`, `UI-04`, `UI-04b`, `UI-04c`, `UI-05`

## Como testar

1. Abrir o projeto no HISE 4.1.0 e compilar o script principal.
2. Abrir o modo Boutique e conferir os 8 slots contextuais na barra lateral direita.
3. Selecionar um knob, clicar em `PROMOVER SELECIONADO A MACRO DO STAGE` e testar o modal UI-05.
