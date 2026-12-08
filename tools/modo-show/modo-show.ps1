# KV Stage - MODO SHOW
# Deixa o PC em desempenho maximo para tocar e pausa servicos que causam estalos no audio.
# Nada e apagado nem desinstalado. Para voltar ao normal: "Modo Normal.bat".
$ErrorActionPreference = 'SilentlyContinue'
$estado = 'C:\KV\Ferramentas\modo-show-estado.json'
Write-Host ''
Write-Host '=== KV Stage: ligando o MODO SHOW ===' -ForegroundColor Red

# 1) guarda o estado atual (so na primeira vez, para nao perder o original)
if (-not (Test-Path $estado)) {
    $planoAtual = $null
    if ((powercfg /getactivescheme | Out-String) -match '([0-9a-fA-F]{8}-[0-9a-fA-F-]{27})') { $planoAtual = $matches[1] }
    $servicos = @('WSearch','SysMain','wuauserv','BITS','DoSvc','DiagTrack','MapsBroker','WerSvc','Spooler','TabletInputService')
    $rodando = @()
    foreach ($s in $servicos) {
        $sv = Get-Service -Name $s
        if ($sv -and $sv.Status -eq 'Running') { $rodando += $s }
    }
    @{ plano = $planoAtual; servicos = $rodando } | ConvertTo-Json | Set-Content -Path $estado -Encoding UTF8
}
$salvo = Get-Content $estado -Raw | ConvertFrom-Json

# 2) plano de energia de desempenho maximo
$ultimate = 'e9a42b02-d5df-448d-aa00-03f14749eb61'
$alto = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'
$kv = $null
foreach ($linha in (powercfg /list)) { if ($linha -match '([0-9a-fA-F-]{36}).*KV Stage Show') { $kv = $matches[1] } }
if (-not $kv) {
    $saida = powercfg /duplicatescheme $ultimate | Out-String
    if (-not ($saida -match '([0-9a-fA-F-]{36})')) { $saida = powercfg /duplicatescheme $alto | Out-String }
    if ($saida -match '([0-9a-fA-F-]{36})') {
        $kv = $matches[1]
        powercfg /changename $kv 'KV Stage Show' 'Desempenho maximo para tocar' | Out-Null
    }
}
if ($kv) {
    # processador sempre no maximo, sem suspender USB (teclado MIDI / interface), sem desligar disco
    powercfg /setacvalueindex $kv SUB_PROCESSOR PROCTHROTTLEMIN 100 | Out-Null
    powercfg /setdcvalueindex $kv SUB_PROCESSOR PROCTHROTTLEMIN 100 | Out-Null
    powercfg /setacvalueindex $kv 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0 | Out-Null
    powercfg /setdcvalueindex $kv 2a737441-1930-4402-8d77-b2bebba308a3 48e6b7a6-50f5-4782-a5d4-53bb8f07e226 0 | Out-Null
    powercfg /setacvalueindex $kv SUB_DISK DISKIDLE 0 | Out-Null
    powercfg /setacvalueindex $kv SUB_SLEEP STANDBYIDLE 0 | Out-Null
    powercfg /setactive $kv | Out-Null
    Write-Host '[ok] Energia: desempenho maximo (KV Stage Show)' -ForegroundColor Green
} else {
    Write-Host '[!] Nao consegui criar o plano de energia' -ForegroundColor Yellow
}

# 3) pausa servicos de fundo (so ate voltar ao normal ou reiniciar o PC)
$nomes = @{ WSearch='Indexacao de pesquisa'; SysMain='SysMain (pre-carregamento)'; wuauserv='Windows Update'; BITS='Transferencias em segundo plano'; DoSvc='Otimizacao de entrega'; DiagTrack='Telemetria'; MapsBroker='Mapas'; WerSvc='Relatorio de erros'; Spooler='Impressao'; TabletInputService='Teclado virtual/caneta' }
foreach ($s in $salvo.servicos) {
    Stop-Service -Name $s -Force
    Write-Host ('[ok] Pausado: ' + $nomes[$s]) -ForegroundColor Green
}

# 4) HISE com prioridade alta
$hise = Get-Process -Name 'HISE','hise' -ErrorAction SilentlyContinue
if ($hise) { $hise | ForEach-Object { $_.PriorityClass = 'High' }; Write-Host '[ok] HISE com prioridade alta' -ForegroundColor Green }
else { Write-Host '[i] HISE nao esta aberto (abra o HISE e rode de novo para dar prioridade alta)' -ForegroundColor Yellow }

# 5) programas de fundo que mais pesam (so mostra; voce decide fechar)
$pesados = Get-Process | Where-Object { $_.ProcessName -match '^(chrome|msedge|Teams|ms-teams|OneDrive|Discord|Spotify|steam|EpicGamesLauncher|Dropbox|WhatsApp|Telegram)$' } | Select-Object -ExpandProperty ProcessName -Unique
if ($pesados) {
    Write-Host ''
    Write-Host 'Feche, se puder, antes de tocar:' -ForegroundColor Yellow
    $pesados | ForEach-Object { Write-Host ('   - ' + $_) }
}
Write-Host ''
Write-Host 'MODO SHOW ligado. Para voltar ao normal: "Modo Normal.bat".' -ForegroundColor Red
Write-Host ''
Read-Host 'Aperte Enter para fechar'
