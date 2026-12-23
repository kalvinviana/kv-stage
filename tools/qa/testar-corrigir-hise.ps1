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
if (@($arquivos | Select-Object -Unique).Count -ne $arquivos.Count) { throw 'dois itens mudam o mesmo arquivo: o .original do segundo guardaria o arquivo ja mudado' }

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
        Invoke-WebRequest -UseBasicParsing ($base + $a) -OutFile $destino
    }
    $antes = Marcas
    Rodar 'corrigir'
    $depois = Marcas
    for ($i = 0; $i -lt $arquivos.Count; $i++) { if ($antes[$i] -eq $depois[$i]) { throw "$($arquivos[$i]) nao mudou" } }
    Rodar 'corrigir de novo'
    if (Compare-Object $depois (Marcas) -SyncWindow 0) { throw 'rodar de novo mudou algum arquivo' }
    Rodar 'desfazer' -Desfazer
    if (Compare-Object $antes (Marcas) -SyncWindow 0) { throw 'desfazer nao voltou os arquivos como eram' }
    Write-Host "OK: $($arquivos.Count) correcoes entram no HISE 4.1.0 e se desfazem"
} finally {
    if (Test-Path $raiz) { Remove-Item -Recurse -Force $raiz }
}
exit 0
