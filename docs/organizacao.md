# Organização: onde fica cada coisa

Uma regra vale para os dois lugares: **a mudança entra primeiro no GitHub (ramo, PR, main) e só depois vai para o
PC**, pelo `build/Atualizar-Tudo.ps1` (que chama o `build/Atualizar-KV.ps1`).

## No GitHub

- As pastas do repositório estão na tabela "Pastas" do [README](../README.md).
- Na raiz ficam só pastas, `README.md`, `CHANGELOG.md` e os arquivos do Git. Coisa nova entra numa pasta que já existe.
- O que não é mais usado e só existe ali vai para `arquivo/`. O que tem cópia idêntica em outro lugar é apagado.
- Arquivo gerado (`Binaries/`, `target/`, `__pycache__/`, dll, exe, amostras) não entra: está no `.gitignore`.
- **Ramos:** `main` é o projeto e `builds` guarda a dll e as ferramentas prontas (o atualizador baixa de lá; não apagar).
  Os outros são de um PR cada, com nome `claude/<assunto>`, e podem sair depois que o PR entra no main.

## No PC: `C:\KV`

| Pasta | O que é |
|---|---|
| `kv-stage` | O repositório, sempre no main. Não editar aqui: a mudança vem pelo `git pull` |
| `KVStage` | O projeto do HISE: é o que se abre no HISE e onde sai o `KVStage.exe` |
| `hise410` | O HISE 4.1.0 usado para compilar o nó e o `.exe`, com correções nossas: o X fecha sem áudio, o programa abre com o driver ocupado, a tela acompanha o maximizar e cada tela aparece inteira ao trocar e as janelas ficam na frente (`build/Corrigir-HISE.ps1`) |
| `HISE` | Outra cópia do HISE (clone do Git). O último projeto gerado (21/12/2026) não usa esta |
| `ferramentas` | Programas de teste e atalhos do Modo Show |
| `Biblioteca` | Catálogo da biblioteca Nord e patches de DX7 |
| `testes` | Relatórios do `Testar-KV.ps1` (o último é `relatorio.txt`; cada pasta guarda também `sensores.csv` e `simd.csv`) e `organizacao.txt` |
| `backup` | O que o atualizador trocou, uma pasta por data. `otimizar-estado.txt` e `tarefas-pausadas.txt` são do `Otimizar-Windows.ps1`: não apagar |
| `pausar-ao-tocar.txt` (arquivo) | Tarefas agendadas do Windows que ficam em pausa com o KV Stage aberto, uma por linha |
| `limite-processador.txt` (arquivo) | Velocidade máxima do processador com o KV Stage aberto, em MHz (0 = sem limite). Só existe se você escolheu com `-Limite` |
| `arquivo` | O que o `Organizar-PC.ps1` tirou do caminho, com a lista de onde estava cada item |
| `.claude` | Configuração do Claude |

Dentro de `C:\KV\KVStage` ficam as pastas do HISE (`AdditionalSourceCode`, `AudioFiles`, `Binaries`, `Documentation`,
`DspNetworks`, `Expansions`, `Images`, `MidiFiles`, `PooledResources`, `Presets`, `SampleMaps`, `Samples`, `Scripts`,
`UserPresets`, `XmlPresetBackups`), a pasta `kvnord` (catálogos, estado e programas do KV Stage), a `kv_nord.dll` e os
arquivos `project_info.xml`, `expansion_info.xml` e `user_info.xml`.

## Arrumar o PC

O `build/Organizar-PC.ps1` compara o PC com este mapa. **Ele nunca apaga:** move para `C:\KV\arquivo\<data-hora>`.

```powershell
# só mostra o que é sobra
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Organizar-PC.ps1
# move as sobras (HISE e KV Stage fechados)
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Organizar-PC.ps1 -Aplicar
# põe tudo de volta
powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Organizar-PC.ps1 -Desfazer
```

O atualizador roda a conferência no fim. O resultado fica em `C:\KV\testes\organizacao.txt`.

O que ele reconhece como sobra:

| Onde | Padrão |
|---|---|
| `C:\KV` | `build_log.txt`, `kvstage_exe_log*.txt`, `node_build_log*.txt`, `troca_motor_log.txt`, `HISE-*-KV.zip`, `KVStage-*.zip`, `Compilar-HISE.bat`, `backup-antes-*` |
| `C:\KV\backup` | pastas com data além das 10 mais novas, `antigos`, `kv-stage-copia-*`, `no-hise-*`, `project_info-*.xml` |
| `C:\KV\testes` | pastas com data além das 5 mais novas |
| `C:\KV\KVStage` | `kv_nord_novo.dll`, `kv_nord_backup_*.dll`, `backup-*`, `LEIA-ME.txt`, `PASSO_A_PASSO_1_CLIQUE.txt`, `preparar_pr_v4.*`, `versao-build.txt` |
| `C:\KV\KVStage`, só se houver um `.git` ali | o clone velho do pacote V4: `.git`, `.github`, `.gitattributes`, `.gitignore`, `README.md`, `CHANGELOG.md`, `docs`, `tools`, `build`, `Layout` |
| `C:\KV\KVStage\Scripts` | o protótipo dos macros do V4 (`KV_MacroSlot.js`, `pill_*.svg` e outros) |

As cópias `C:\KV\backup\antes-*` ficam no lugar: são feitas antes de uma troca, e o atalho que desfaz a troca lê dali.

O que não está no mapa nem nesta lista ele só mostra, como "fora do mapa", e deixa onde está.

### Não mexer nos nós compilados

Em `KVStage\DspNetworks\Binaries\dll\Dynamic Library` ficam a `KVStage.dll`, a `KVStage2.dll` e assim por diante, uma
por compilação. **Não apague nem mova as antigas uma a uma.** O HISE 4.1.0 dá ao nó novo o primeiro número livre
(`getNonexistentSibling`, em `hi_backend/snex_workbench/WorkbenchProcessor.cpp`) e, pelo que vimos no PC, carrega o de número maior. Com um buraco
na numeração, o nó novo sairia com número baixo e o HISE continuaria carregando o antigo.
