<#
KV Stage - arruma a pasta C:\KV: tira as sobras do caminho sem apagar nada.

Como rodar (PowerShell, com o HISE e o KV Stage FECHADOS):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Organizar-PC.ps1            (so mostra)
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Organizar-PC.ps1 -Aplicar   (move)
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Organizar-PC.ps1 -Desfazer  (volta a ultima arrumacao)

Opcoes:
  -Backups 10   quantos backups do atualizador ficam em C:\KV\backup (os mais novos)
  -Testes 5     quantos testes ficam em C:\KV\testes (os mais novos)
  -Raiz D:\KV   outra pasta do KV (padrao: KV_ROOT ou C:\KV)

O que faz: move as sobras conhecidas para C:\KV\arquivo e anota cada uma em
C:\KV\arquivo\movidos-<data-hora>.csv. NADA E APAGADO. O que ele nao conhece fica onde esta,
e aparece numa lista a parte. Cada conferencia grava C:\KV\testes\organizacao.txt (o atualizador
roda essa conferencia no fim; a manutencao le esse arquivo).
O mapa das pastas esta em docs\organizacao.md.

Nao mexe em KVStage\DspNetworks\Binaries: o HISE da ao no novo o primeiro numero livre
(KVStage2, KVStage3...) e carrega o maior. Tirar os velhos faria o proximo no sair com um
numero baixo e o HISE continuaria usando o antigo.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$Aplicar,
    [switch]$Desfazer,
    [ValidateRange(1, 1000)][int]$Backups = 10,
    [ValidateRange(1, 1000)][int]$Testes = 5
)

$ErrorActionPreference = 'Stop'
$KV = Join-Path $Raiz 'KVStage'
$Repo = Join-Path $Raiz 'kv-stage'
$Arquivo = Join-Path $Raiz 'arquivo'

function Passo($texto) { Write-Host ''; Write-Host "== $texto" -ForegroundColor Cyan }
function Ok($texto) { Write-Host "   OK: $texto" -ForegroundColor Green }
function Aviso($texto) { Write-Host "   ATENCAO: $texto" -ForegroundColor Yellow }
function Parar($texto) { Write-Host ''; Write-Host "PAROU: $texto" -ForegroundColor Red; exit 1 }

if (-not (Test-Path -LiteralPath $KV)) { Parar "a pasta $KV nao existe" }
if ($Aplicar -and $Desfazer) { Parar 'use -Aplicar ou -Desfazer, um de cada vez' }
if ($Aplicar -or $Desfazer) {
    $abertos = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like 'HISE*' -or $_.ProcessName -like 'KV*Stage*' -or $_.ProcessName -like 'kv-*' }
    if ($abertos) { Parar ('feche estes programas e rode de novo: ' + (($abertos | ForEach-Object { $_.ProcessName }) -join ', ')) }
}

# Volta a ultima arrumacao, de tras para a frente
if ($Desfazer) {
    $lista = Get-ChildItem -LiteralPath $Arquivo -Filter 'movidos-*.csv' -File -ErrorAction SilentlyContinue | Sort-Object Name | Select-Object -Last 1
    if (-not $lista) { Parar "nao ha arrumacao para desfazer em $Arquivo" }
    Passo "Desfazendo $($lista.Name)"
    $linhas = @(Import-Csv -LiteralPath $lista.FullName -Encoding UTF8)
    [array]::Reverse($linhas)
    $falhas = 0
    foreach ($l in $linhas) {
        if (-not (Test-Path -LiteralPath $l.Para)) {
            if (Test-Path -LiteralPath $l.De) { Ok "ja esta no lugar: $($l.De)" } else { Aviso "nao achei $($l.Para)"; $falhas++ }
            continue
        }
        if (Test-Path -LiteralPath $l.De) { Aviso "ja existe $($l.De); deixei a copia em $($l.Para)"; $falhas++; continue }
        try {
            New-Item -ItemType Directory -Force (Split-Path $l.De) | Out-Null
            Move-Item -Force -LiteralPath $l.Para -Destination $l.De
            Ok $l.De
        } catch { Aviso "$($l.De) nao voltou ($($_.Exception.Message))"; $falhas++ }
    }
    if ($falhas) { Aviso "$falhas item(ns) nao voltaram; a lista continua em $($lista.FullName)"; exit 1 }
    Move-Item -LiteralPath $lista.FullName -Destination ($lista.FullName -replace '\.csv$', '.desfeito')
    Write-Host ''; Write-Host 'PRONTO: tudo voltou para o lugar.' -ForegroundColor Green
    exit 0
}

$plano = New-Object System.Collections.Generic.List[object]
function Guardar($item, $grupo, $motivo) {
    if ($null -eq $item) { return }
    $plano.Add([pscustomobject]@{ De = $item.FullName; Grupo = $grupo; Nome = $item.Name; Motivo = $motivo })
}
function Achar($pasta, $nome) {
    Get-ChildItem -LiteralPath $pasta -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -like $nome }
}
function MaisVelhos($pasta, $ficam) {
    Get-ChildItem -LiteralPath $pasta -Directory -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -match '^\d{8}-\d{4}$' } | Sort-Object Name -Descending | Select-Object -Skip $ficam
}

# 1. Soltos em C:\KV
foreach ($n in 'build_log.txt', 'kvstage_exe_log*.txt', 'node_build_log*.txt', 'troca_motor_log.txt') {
    foreach ($i in (Achar $Raiz $n)) { Guardar $i 'logs' 'registro de compilacao antigo' }
}
foreach ($n in 'HISE-*-KV.zip', 'KVStage-*.zip') {
    foreach ($i in (Achar $Raiz $n)) { Guardar $i 'pacotes' 'pacote ja usado' }
}
foreach ($i in (Achar $Raiz 'Compilar-HISE.bat')) { Guardar $i 'pacotes' 'copia; o atual e o kv-stage\build\Compilar-HISE.bat' }
foreach ($i in (Achar $Raiz 'backup-antes-*')) { Guardar $i 'backups' 'backup antigo' }

# 2. Backups e testes velhos. As copias backup\antes-* ficam: sao feitas antes de uma troca, e o atalho
# que desfaz a troca le dali.
$pastaBackup = Join-Path $Raiz 'backup'
foreach ($i in (MaisVelhos $pastaBackup $Backups)) { Guardar $i 'backups' "mais velho que os $Backups backups que ficam" }
foreach ($n in 'antigos', 'kv-stage-copia-*', 'no-hise-*', 'project_info-*.xml') {
    foreach ($i in (Achar $pastaBackup $n)) { Guardar $i 'backups' 'backup feito a mao' }
}
$pastaTestes = Join-Path $Raiz 'testes'
foreach ($i in (MaisVelhos $pastaTestes $Testes)) { Guardar $i 'testes' "mais velho que os $Testes testes que ficam" }

# 3. Sobras dentro do projeto do HISE
foreach ($n in 'kv_nord_novo.dll', 'kv_nord_backup_*.dll', 'backup-*', 'LEIA-ME.txt', 'PASSO_A_PASSO_1_CLIQUE.txt', 'preparar_pr_v4.*', 'versao-build.txt') {
    foreach ($i in (Achar $KV $n)) { Guardar $i 'KVStage' 'sobra de versao antiga' }
}
# Clone velho do repositorio misturado com o projeto (pacote V4, 16/12). So sai se o repositorio de
# verdade existir em C:\KV\kv-stage; o .git vai junto, com o historico.
if ((Test-Path -LiteralPath (Join-Path $KV '.git')) -and (Test-Path -LiteralPath (Join-Path $Repo '.git'))) {
    foreach ($n in '.git', '.github', '.gitattributes', '.gitignore', 'README.md', 'CHANGELOG.md', 'docs', 'tools', 'build', 'Layout') {
        foreach ($i in (Achar $KV $n)) { Guardar $i 'KVStage' 'clone velho; o repositorio e C:\KV\kv-stage' }
    }
}
foreach ($n in 'BoutiqueTheme_And_LAF.js', 'contextual_macros.json', 'estilo_macros_status.json', 'i18n_kv.json', 'KV_MacroSlot.js', 'KV_PromoteModal.js', 'MacroSidebarController.js', 'pill_*.svg') {
    foreach ($i in (Achar (Join-Path $KV 'Scripts') $n)) { Guardar $i 'KVStage\Scripts' 'prototipo do V4, sem uso' }
}

# 4. O que nao esta no mapa (docs\organizacao.md): so avisa
$mapaRaiz = 'kv-stage', 'KVStage', 'hise410', 'HISE', 'ferramentas', 'Biblioteca', 'testes', 'backup', 'arquivo', '.claude'
$mapaKV = 'AdditionalSourceCode', 'AudioFiles', 'Binaries', 'Documentation', 'DspNetworks', 'Expansions', 'Images', 'kvnord', 'MidiFiles', 'PooledResources', 'Presets', 'SampleMaps', 'Samples', 'Scripts', 'UserPresets', 'XmlPresetBackups', 'kv_nord.dll', 'project_info.xml', 'expansion_info.xml', 'user_info.xml'
$doPlano = @($plano | ForEach-Object { $_.De })
$fora = @(@(Get-ChildItem -LiteralPath $Raiz -Force | Where-Object { $mapaRaiz -notcontains $_.Name }) +
    @(Get-ChildItem -LiteralPath $KV -Force | Where-Object { $mapaKV -notcontains $_.Name }) |
    Where-Object { $doPlano -notcontains $_.FullName } | ForEach-Object { $_.FullName })

if (-not $Aplicar) {
    $rel = @("Organizacao de $Raiz em $(Get-Date -Format 'dd/MM/yyyy HH:mm')", "Sobras: $($plano.Count)", "Fora do mapa: $($fora.Count)", '')
    $rel += @($plano | ForEach-Object { "SOBRA  $($_.De)  [$($_.Motivo)]" })
    $rel += @($fora | ForEach-Object { "FORA DO MAPA  $_" })
    New-Item -ItemType Directory -Force $pastaTestes | Out-Null
    Set-Content -LiteralPath (Join-Path $pastaTestes 'organizacao.txt') -Value $rel -Encoding UTF8
}
if ($fora.Count) {
    Passo 'Fora do mapa das pastas (fica onde esta)'
    foreach ($f in $fora) { Aviso $f }
}

Passo $(if ($Aplicar) { 'Movendo as sobras' } else { 'O que seria movido (nada foi mexido)' })
if ($plano.Count -eq 0) { Ok 'nada para arrumar'; exit 0 }

$quando = Get-Date -Format 'yyyyMMdd-HHmmss'
$lote = Join-Path $Arquivo $quando
$csv = Join-Path $Arquivo "movidos-$quando.csv"
$movidos = 0; $falhas = 0
foreach ($g in ($plano | Group-Object Grupo)) {
    Write-Host ''
    Write-Host "   $($g.Name) ($($g.Count))" -ForegroundColor White
    foreach ($p in $g.Group) {
        $para = Join-Path (Join-Path $lote $p.Grupo) $p.Nome
        if (-not $Aplicar) { Write-Host "     $($p.De)  [$($p.Motivo)]"; continue }
        try {
            New-Item -ItemType Directory -Force (Split-Path $para) | Out-Null
            Move-Item -Force -LiteralPath $p.De -Destination $para
            [pscustomobject]@{ De = $p.De; Para = $para; Motivo = $p.Motivo } | Export-Csv -LiteralPath $csv -Append -NoTypeInformation -Encoding UTF8
            $movidos++
            Write-Host "     $($p.De)" -ForegroundColor Green
        } catch { $falhas++; Aviso "$($p.De) ficou onde estava ($($_.Exception.Message))" }
    }
}

Write-Host ''
if ($Aplicar) {
    Write-Host "PRONTO: $movidos item(ns) em $lote. Nada foi apagado." -ForegroundColor Green
    if ($falhas) { Aviso "$falhas item(ns) nao foram movidos" }
    Write-Host 'Abra o HISE e o KV Stage. Se algo faltar, rode de novo com -Desfazer.'
} else {
    Write-Host "$($plano.Count) item(ns). Para mover, rode de novo com -Aplicar. Nada sera apagado." -ForegroundColor Green
}
if ($falhas) { exit 1 }
