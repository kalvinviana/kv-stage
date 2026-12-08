# KV Stage - volta ao normal tudo o que o MODO SHOW mudou.
$ErrorActionPreference = 'SilentlyContinue'
$estado = 'C:\KV\Ferramentas\modo-show-estado.json'
Write-Host ''
Write-Host '=== KV Stage: voltando ao MODO NORMAL ===' -ForegroundColor Cyan
if (-not (Test-Path $estado)) {
    Write-Host '[i] O modo show nao estava ligado. Nada para desfazer.' -ForegroundColor Yellow
    Read-Host 'Aperte Enter para fechar'
    exit
}
$salvo = Get-Content $estado -Raw | ConvertFrom-Json
if ($salvo.plano) { powercfg /setactive $salvo.plano | Out-Null; Write-Host '[ok] Plano de energia original de volta' -ForegroundColor Green }
foreach ($s in $salvo.servicos) { Start-Service -Name $s; Write-Host ('[ok] Servico de volta: ' + $s) -ForegroundColor Green }
Get-Process -Name 'HISE','hise' -ErrorAction SilentlyContinue | ForEach-Object { $_.PriorityClass = 'Normal' }
Remove-Item $estado
Write-Host ''
Write-Host 'Tudo como estava antes.' -ForegroundColor Cyan
Write-Host ''
Read-Host 'Aperte Enter para fechar'
