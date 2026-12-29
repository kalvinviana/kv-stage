# Compatibilidade de presets

Regra: **um programa gravado em qualquer versão do KV Stage abre igual nas versões seguintes.**
O que garante isso, e o que fazer ao mexer na tabela de parâmetros.

## Como o programa é gravado

- O HISE grava os valores dos parâmetros do motor **pela posição na tabela** (`engine/parametros.rs`), mais o
  painel `KVNames` (o que cada camada toca e, desde a 0.18.8, a versão que gravou: campo `ver`).
- Um painel do HISE só devolve do programa números, listas e objetos: **texto solto volta como 0**. Por
  isso todo caminho ou nome vai dentro do objeto do `KVNames` (desde a 0.36.3 também o do piano da camada A,
  `pnoAPath`).
- Programa sem `ver` = gravado antes da 0.18.8; abre como sempre.
- Programa de versão mais nova que a instalada: abre, e a tela de programas avisa para atualizar
  (`presetVerAviso` no `KVSons.js`).

## O que pode e o que não pode mudar na tabela

| Mudança | Pode? | Por quê |
|---|---|---|
| parâmetro novo **no fim** da tabela (ou numa vaga `Reserved` reservada para isso) | sim | programas antigos não têm o valor e ele abre no padrão |
| padrão do parâmetro novo | **o padrão tem de soar como antes dele existir** | ex.: `OversampleMode` = 0 (desligada), `LeslieIR` = 0 (modelado) |
| mudar nome ou lugar de um parâmetro | não | o valor antigo cairia em outro parâmetro |
| mudar o padrão de um parâmetro que já existe | não | programas de antes dele existir abririam diferente |
| encolher a faixa (mín/máx) | não | valor gravado fora da faixa nova seria cortado |
| aumentar a faixa | sim | os valores antigos continuam dentro |
| tirar um parâmetro | não: vira vaga `Reserved` com o mesmo lugar | |
| mudar o que um valor quer dizer (ex.: o tipo 3 do filtro virar outro filtro) | não: o novo entra como valor novo no fim da lista | |

## Testes que seguram a regra (rodam no CI)

- `param_meta::tests::nomes_antigos_no_mesmo_lugar`: nome e lugar de cada parâmetro contra
  `compat/nomes-0.12.0.txt`.
- `param_meta::tests::faixas_e_padroes_antigos_valem`: nome, lugar, faixa e padrão contra
  todas as tabelas congeladas (`compat/tabela-X.Y.Z.txt`, da 0.19.0 à 0.61.0).
- kv-golden: os cenários tocam com os padrões; parâmetro novo com padrão que muda o som aparece ali.

Ao lançar uma versão que **acrescenta** parâmetros, gere a tabela congelada dela e ponha no teste:

```
cargo run --release --bin kv-params | python3 -c "import json,sys; print(''.join(f\"{p['name']}|{p['min']}|{p['max']}|{p['def']}\n\" for p in json.load(sys.stdin)), end='')" > compat/tabela-X.Y.Z.txt
```

## Migração

Até hoje nenhuma foi necessária: toda mudança seguiu a tabela acima. Se um dia um valor precisar
mudar de sentido, o caminho é: subir `PARAM_SCHEMA` (`param_meta.rs`), gravar o número no `KVNames`
junto com `ver`, e converter ao abrir no `KVSons.js` (programa com número menor passa pela
conversão). O programa original não é regravado sozinho.

## Cópia de segurança

O atualizador (`build/Atualizar-KV.ps1`) guarda a `kv_nord.dll` e os scripts trocados em
`C:\KV\backup\<data-hora>` e não apaga nada; os programas gravados não são tocados pela
atualização. Para voltar uma versão, é copiar de volta o que está no backup.
