<#
KV Stage - deixa o Windows pronto para tocar sem chiado, e desfaz depois.

Como rodar (PowerShell; nao precisa ser administrador):
  Antes de tocar:  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1
  Depois de tocar: powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1 -Desfazer

Opcoes:
  -Desfazer     volta o plano de energia e a economia do USB como estavam antes
  -SemAbrir     nao abre o KV Stage (so ajusta o Windows e a prioridade, se ele ja estiver aberto)
  -Exe <arq>    caminho do KV Stage.exe, se ele nao estiver dentro de C:\KV\KVStage
  -Raiz D:\KV   outra pasta do KV (padrao: KV_ROOT ou C:\KV)

O que faz:
  1. Guarda o plano de energia atual e a economia de energia do USB em C:\KV\backup\otimizar-estado.txt.
  2. Liga o plano "Alto desempenho" do Windows (o processador nao reduz a velocidade no meio do som).
  3. Desliga a "suspensao seletiva do USB" nesse plano (a UR22 nao e desligada para economizar energia).
  4. Avisa se o navegador, o Windows Update ou a bateria podem atrapalhar.
  5. Abre o KV Stage (ou acha o que ja esta aberto) e poe ele com prioridade ALTA.
-Desfazer volta 1 a 3 como estavam. A prioridade some sozinha quando o KV Stage fecha.
Nada e apagado e nenhum programa e fechado.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$Desfazer,
    [switch]$SemAbrir,
    [string]$Exe = ''
)

$ErrorActionPreference = 'Stop'

$KV = Join-Path $Raiz 'KVStage'
$PastaBackup = Join-Path $Raiz 'backup'
$Estado = Join-Path $PastaBackup 'otimizar-estado.txt'

# GUIDs fixos do Windows
$PlanoAlto = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'      # Alto desempenho
$UsbGrupo = '2a737441-1930-4402-8d77-b2bebba308a3'       # Configuracoes de USB
$UsbSuspensao = '48e6b7a6-50f5-4782-a5d4-53bb8f07e226'   # Suspensao seletiva do USB

function Passo($texto) { Write-Host ''; Write-Host "== $texto" -ForegroundColor Cyan }
function Ok($texto) { Write-Host "   OK: $texto" -ForegroundColor Green }
function Aviso($texto) { Write-Host "   ATENCAO: $texto" -ForegroundColor Yellow }
function Parar($texto) {
    Write-Host ''
    Write-Host "PAROU: $texto" -ForegroundColor Red
    Write-Host 'Mande esta tela no chat.'
    exit 1
}

function PlanoAtivo {
    $linha = (powercfg /getactivescheme) | Out-String
    if ($linha -match '([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})') { return $Matches[1].ToLower() }
    return $null
}

function PlanoExiste($guid) {
    $lista = (powercfg /list) | Out-String
    return $lista.ToLower().Contains($guid.ToLower())
}

# Le a suspensao seletiva do USB de um plano: devolve @(tomada, bateria), cada um 0 (desligada) ou 1 (ligada)
function LerUsb($plano) {
    $saida = (powercfg /query $plano $UsbGrupo $UsbSuspensao) | Out-String
    $valores = [regex]::Matches($saida, ':\s*0x([0-9a-fA-F]{8})\s*$', 'Multiline') | ForEach-Object { [Convert]::ToInt32($_.Groups[1].Value, 16) }
    # as duas ultimas linhas com 0x... sao o valor na tomada (AC) e na bateria (DC)
    if ($valores.Count -ge 2) { return @($valores[$valores.Count - 2], $valores[$valores.Count - 1]) }
    return $null
}

function GravarUsb($plano, $tomada, $bateria) {
    powercfg /setacvalueindex $plano $UsbGrupo $UsbSuspensao $tomada | Out-Null
    powercfg /setdcvalueindex $plano $UsbGrupo $UsbSuspensao $bateria | Out-Null
}

# ---------------------------------------------------------------- Desfazer
if ($Desfazer) {
    Passo 'Voltando o Windows como estava antes do otimizador'
    if (-not (Test-Path $Estado)) { Parar "nao achei $Estado (o otimizador nao foi rodado, ou ja foi desfeito)" }
    $e = @{}
    Get-Content $Estado | ForEach-Object { if ($_ -match '^(\w+)=(.*)$') { $e[$Matches[1]] = $Matches[2].Trim() } }

    if ($e['plano_mexido'] -and -not [string]::IsNullOrEmpty($e['usb_tomada']) -and -not [string]::IsNullOrEmpty($e['usb_bateria'])) {
        try { GravarUsb $e['plano_mexido'] ([int]$e['usb_tomada']) ([int]$e['usb_bateria']); Ok 'suspensao seletiva do USB como estava' }
        catch { Aviso "nao consegui voltar a economia do USB: $($_.Exception.Message)" }
    }
    if ($e['plano_antes'] -and (PlanoExiste $e['plano_antes'])) {
        powercfg /setactive $e['plano_antes'] | Out-Null
        Ok 'plano de energia como estava'
    } else {
        Aviso 'o plano de energia de antes nao existe mais; escolha um em Configuracoes > Sistema > Energia'
    }
    Remove-Item $Estado -Force
    Write-Host ''
    Write-Host 'Pronto. O Windows voltou como estava.' -ForegroundColor Green
    exit 0
}

# ---------------------------------------------------------------- Otimizar
Passo 'Guardando como o Windows esta agora'
$antes = PlanoAtivo
if (-not $antes) { Parar 'o Windows nao respondeu qual plano de energia esta ligado (powercfg /getactivescheme)' }
if (-not (Test-Path $PastaBackup)) { New-Item -ItemType Directory -Path $PastaBackup | Out-Null }
$jaGuardado = $false
$mexidoAntes = $null
if (Test-Path $Estado) {
    # ja foi otimizado e nao desfeito: mantem o estado mais antigo, que e o original
    Ok "ja estava guardado em $Estado (de uma rodada anterior sem -Desfazer)"
    $jaGuardado = $true
    $linhaMexido = Get-Content $Estado | Where-Object { $_ -match '^plano_mexido=(.+)$' } | Select-Object -First 1
    if ($linhaMexido -and $linhaMexido -match '^plano_mexido=(.+)$') { $mexidoAntes = $Matches[1].Trim() }
}

Passo 'Ligando o plano Alto desempenho'
$alvo = $null
if (PlanoExiste $PlanoAlto) {
    $alvo = $PlanoAlto
} elseif ($mexidoAntes -and (PlanoExiste $mexidoAntes)) {
    # a copia criada na rodada anterior: usa ela de novo, sem criar outra
    $alvo = $mexidoAntes
} else {
    # em muitos notebooks o plano vem escondido; o Windows deixa criar uma copia
    try {
        $saida = (powercfg /duplicatescheme $PlanoAlto) | Out-String
        if ($saida -match '([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})') { $alvo = $Matches[1].ToLower() }
    } catch { $alvo = $null }
}
if ($alvo) {
    powercfg /setactive $alvo | Out-Null
    if ((PlanoAtivo) -eq $alvo) { Ok 'Alto desempenho ligado' } else { Aviso 'o Windows nao trocou o plano'; $alvo = $antes }
} else {
    Aviso 'este PC nao tem o plano Alto desempenho. Em Configuracoes > Sistema > Energia, ponha o Modo de energia em "Melhor desempenho", com o carregador ligado.'
    $alvo = $antes
}

Passo 'Desligando a economia de energia do USB (suspensao seletiva)'
$usbAntes = $null
try { $usbAntes = LerUsb $alvo } catch { $usbAntes = $null }
if (-not $jaGuardado) {
    $linhas = @(
        "plano_antes=$antes",
        "plano_mexido=$alvo",
        "usb_tomada=$(if ($usbAntes) { $usbAntes[0] } else { '' })",
        "usb_bateria=$(if ($usbAntes) { $usbAntes[1] } else { '' })",
        "data=$(Get-Date -Format 'yyyy-MM-dd HH:mm')"
    )
    Set-Content -Path $Estado -Value $linhas -Encoding ASCII
    Ok "guardado em $Estado"
}
try {
    GravarUsb $alvo 0 0
    powercfg /setactive $alvo | Out-Null
    $usbAgora = LerUsb $alvo
    if ($usbAgora -and $usbAgora[0] -eq 0 -and $usbAgora[1] -eq 0) { Ok 'suspensao seletiva do USB desligada' }
    else { Aviso 'nao consegui conferir a economia do USB (o Windows pode esconder essa opcao neste PC)' }
} catch {
    Aviso "nao consegui mudar a economia do USB: $($_.Exception.Message)"
}

Passo 'Conferindo o que pode atrapalhar o som'
$navegadores = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -in @('chrome', 'msedge', 'firefox', 'opera', 'brave', 'vivaldi') }
if ($navegadores) {
    $nomes = ($navegadores | Select-Object -ExpandProperty ProcessName -Unique) -join ', '
    Aviso "navegador aberto ($nomes). Ele disputa o processador e pode segurar a UR22. Se puder, feche antes de tocar."
} else { Ok 'nenhum navegador aberto' }

$atualizando = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -in @('TiWorker', 'TrustedInstaller', 'MoUsoCoreWorker', 'wuauclt') }
if ($atualizando) { Aviso 'o Windows Update esta trabalhando agora. Se der chiado, espere ele terminar.' }
else { Ok 'Windows Update parado' }

try {
    $bateria = Get-CimInstance -ClassName Win32_Battery -ErrorAction Stop | Select-Object -First 1
    if ($bateria -and $bateria.BatteryStatus -eq 1) { Aviso 'o notebook esta na bateria. Ligue o carregador: na bateria o processador fica mais lento.' }
    elseif ($bateria) { Ok 'carregador ligado' }
} catch { }

Passo 'Abrindo o KV Stage com prioridade alta'
$proc = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like 'KV*Stage*' } | Select-Object -First 1
if (-not $proc -and -not $SemAbrir) {
    if (-not $Exe) {
        $achado = Get-ChildItem -Path $KV -Recurse -Filter '*.exe' -ErrorAction SilentlyContinue |
            Where-Object { $_.Name -like 'KV*Stage*.exe' } | Sort-Object LastWriteTime -Descending | Select-Object -First 1
        if ($achado) { $Exe = $achado.FullName }
    }
    if ($Exe -and (Test-Path $Exe)) {
        $proc = Start-Process -FilePath $Exe -WorkingDirectory (Split-Path $Exe) -PassThru
        Start-Sleep -Seconds 2
        Ok "aberto: $Exe"
    } else {
        Aviso "nao achei o KV Stage.exe dentro de $KV. Abra ele e rode este comando de novo, ou use -Exe com o caminho."
    }
}
if ($proc) {
    try {
        $proc.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::High
        Ok 'KV Stage com prioridade ALTA (volta ao normal quando ele fechar)'
    } catch {
        Aviso "nao consegui mudar a prioridade: $($_.Exception.Message)"
    }
} elseif ($SemAbrir) {
    Aviso 'o KV Stage nao esta aberto, entao a prioridade nao foi mudada'
}

Write-Host ''
Write-Host 'Pronto para tocar. Depois, para voltar o Windows como estava:' -ForegroundColor Green
Write-Host '  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1 -Desfazer'
