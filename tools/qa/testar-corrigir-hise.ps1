<#
Confere o build/Corrigir-HISE.ps1 no codigo de verdade do HISE 4.1.0 (baixado do GitHub): todas as correcoes entram,
rodar de novo nao muda nada, e -Desfazer volta os arquivos como eram.
uso: powershell -NoProfile -ExecutionPolicy Bypass -File tools\qa\testar-corrigir-hise.ps1
#>
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$script = Join-Path $PSScriptRoot '..\..\build\Corrigir-HISE.ps1'
$raiz = Join-Path ([IO.Path]::GetTempPath()) ('kv-corrigir-' + [Guid]::NewGuid().ToString('N'))
$base = 'https://raw.githubusercontent.com/christophhart/HISE/4.1.0/'

$arquivos = @([regex]::Matches([IO.File]::ReadAllText($script), "Arquivo = 'hise410/([^']+)'") | ForEach-Object { $_.Groups[1].Value })
if ($arquivos.Count -lt 5) { throw "esperava 5 arquivos ou mais no Corrigir-HISE.ps1, achei $($arquivos.Count)" }
$itens = $arquivos.Count
$marcas = @([regex]::Matches([IO.File]::ReadAllText($script), "Arquivo = 'hise410/([^']+)'\s+Marca\s+= '([^']+)'") | ForEach-Object { $_.Groups[1].Value + ' ' + $_.Groups[2].Value })
if ($marcas.Count -ne $itens -or @($marcas | Select-Object -Unique).Count -ne $itens) { throw 'dois itens do mesmo arquivo com a mesma marca: o segundo nunca entraria' }
$arquivos = @($arquivos | Select-Object -Unique)

function Marcas { $arquivos | ForEach-Object { (Get-FileHash (Join-Path $raiz "hise410/$_")).Hash } }
function Rodar([string]$oque, [switch]$Desfazer) {
    $global:LASTEXITCODE = 0
    & $script -Raiz $raiz -Desfazer:$Desfazer
    if ($LASTEXITCODE -ne 0) { throw "$oque saiu com $LASTEXITCODE" }
}
try {
    foreach ($a in $arquivos) {
        $destino = Join-Path $raiz "hise410/$a"
        New-Item -ItemType Directory -Force (Split-Path $destino) | Out-Null
        # o servidor do GitHub às vezes responde 503 (ocupado): tenta de novo até 5 vezes
        for ($t = 1; ; $t++) {
            try { Invoke-WebRequest -UseBasicParsing ($base + $a) -OutFile $destino; break }
            catch { if ($t -ge 5) { throw }; Write-Host "  baixar $a falhou ($t), tentando de novo"; Start-Sleep -Seconds (10 * $t) }
        }
    }
    $antes = Marcas
    Rodar 'corrigir'
    $depois = Marcas
    for ($i = 0; $i -lt $arquivos.Count; $i++) { if ($antes[$i] -eq $depois[$i]) { throw "$($arquivos[$i]) nao mudou" } }
    foreach ($m in $marcas) { $f, $marca = $m -split ' ', 2; if (-not [IO.File]::ReadAllText((Join-Path $raiz "hise410/$f")).Contains($marca)) { throw "faltou '$marca' em $f" } }
    Rodar 'corrigir de novo'
    if (Compare-Object $depois (Marcas) -SyncWindow 0) { throw 'rodar de novo mudou algum arquivo' }
    Rodar 'desfazer' -Desfazer
    if (Compare-Object $antes (Marcas) -SyncWindow 0) { throw 'desfazer nao voltou os arquivos como eram' }
    Write-Host "OK: $itens correcoes em $($arquivos.Count) arquivos entram no HISE 4.1.0 e se desfazem"
} finally {
    if (Test-Path $raiz) { Remove-Item -Recurse -Force $raiz }
}
exit 0
