<#
KV Stage - deixa o Windows pronto para tocar sem chiado, e desfaz sozinho quando o KV Stage fecha.

O KV Stage chama este script sozinho ao abrir (SETTINGS > OTIMIZAR AO ABRIR) e no botao OTIMIZAR AGORA, pelo
build\Analisar-PC.ps1. A mao (PowerShell; nao precisa ser administrador):
  Antes de tocar:  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1
  Desfazer ja:     powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1 -Desfazer

Opcoes:
  -Desfazer     volta o plano de energia e a economia do USB como estavam antes, e religa as tarefas pausadas
  -SemAbrir     nao abre o KV Stage (so ajusta o Windows e a prioridade, se ele ja estiver aberto)
  -Exe <arq>    caminho do KV Stage.exe, se ele nao estiver dentro de C:\KV\KVStage
  -Raiz D:\KV   outra pasta do KV (padrao: KV_ROOT ou C:\KV)
Uma vez so (guardam a escolha e saem, sem otimizar nem abrir nada):
  -Pausar nome        tarefa agendada do Windows para pausar enquanto o KV Stage estiver aberto (pode repetir com
                      virgula). A lista fica em C:\KV\pausar-ao-tocar.txt, um nome por linha
  -Antivirus ignorar  o antivirus do Windows deixa de olhar a pasta do KV, e continua ligado para todo o resto.
                      So este pede administrador. "-Antivirus normal" volta a olhar a pasta
  -Limite 2400        velocidade maxima do processador com o KV Stage aberto, em MHz (0 = sem limite). Fica em
                      C:\KV\limite-processador.txt. Sem escolher, um notebook com processador lento de fabrica usa 2400

O que faz:
  1. Guarda o plano de energia atual e a economia de energia do USB em C:\KV\backup\otimizar-estado.txt.
  2. Liga o plano "Alto desempenho" do Windows (o processador nao reduz a velocidade no meio do som). Se o Windows
     esconde esse plano, cria uma copia so, chamada "KV Stage", e usa sempre a mesma. Se ja estiver ligado um plano
     de palco ("Palco - ..."), fica nele.
  3. Desliga a "suspensao seletiva do USB" nesse plano (a UR22 nao e desligada para economizar energia).
  4. Em notebook, limita a velocidade do processador (ver -Limite): sem isso ele esquenta e cai sozinho.
  5. Avisa se o navegador, o Windows Update ou a bateria podem atrapalhar.
  6. Abre o KV Stage (ou acha o que ja esta aberto) e poe ele com prioridade ALTA.
  7. Pausa as tarefas agendadas de C:\KV\pausar-ao-tocar.txt, se houver.
Com o KV Stage aberto, tudo volta como estava quando ele fecha. Se o PC desligar no meio, volta na proxima vez que
voce entrar no Windows. Sem o KV Stage aberto (-SemAbrir), fica assim ate o -Desfazer.
Nada e apagado e nenhum programa e fechado.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$Desfazer,
    [switch]$SemAbrir,
    [string]$Exe = '',
    [string[]]$Pausar = @(),
    [ValidateSet('', 'ignorar', 'normal')][string]$Antivirus = '',
    [int]$Limite = -1,          # velocidade maxima do processador com o KV Stage aberto, em MHz (0 = sem limite)
    [int]$Vigiar = 0            # uso interno: espera este processo fechar e desfaz
)

$ErrorActionPreference = 'Stop'

$KV = Join-Path $Raiz 'KVStage'
$PastaBackup = Join-Path $Raiz 'backup'
$Estado = Join-Path $PastaBackup 'otimizar-estado.txt'

# GUIDs fixos do Windows
$PlanoAlto = '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'      # Alto desempenho
$PlanoKV = '4b565374-6167-4500-8000-4b5653746167'         # a copia nossa, quando o Alto desempenho vem escondido
$UsbGrupo = '2a737441-1930-4402-8d77-b2bebba308a3'       # Configuracoes de USB
$UsbSuspensao = '48e6b7a6-50f5-4782-a5d4-53bb8f07e226'   # Suspensao seletiva do USB

$ProcGrupo = '54533251-82be-4824-96c1-47b60b740d00'      # Gerenciamento de energia do processador
$ProcMHz = '75b0ae3f-bce0-45a7-8c89-c9611c25e100'        # Frequencia maxima do processador (MHz, 0 = sem limite)

function Passo($texto) { Write-Host ''; Write-Host "== $texto" -ForegroundColor Cyan }
function Ok($texto) { Write-Host "   OK: $texto" -ForegroundColor Green }
function Aviso($texto) { Write-Host "   ATENCAO: $texto" -ForegroundColor Yellow }
function Parar($texto) {
    Write-Host ''
    Write-Host "PAROU: $texto" -ForegroundColor Red
    Write-Host 'Mande esta tela no chat.'
    exit 1
}

# ---------------------------------------------------------------- Tarefas agendadas pausadas enquanto toca
$ListaPausar = Join-Path $Raiz 'pausar-ao-tocar.txt'
$Pausadas = Join-Path $PastaBackup 'tarefas-pausadas.txt'
$ChaveVoltar = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce'
$NomeVoltar = 'KVStageVoltarWindows'
$PowerShellExe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'

function LinhasDe($arquivo) {
    if (Test-Path $arquivo) { Get-Content $arquivo -Encoding UTF8 | ForEach-Object { $_.Trim() } | Where-Object { $_ -and $_ -notmatch '^#' } }
}
function KVAberto { @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like 'KV*Stage*' }) }
# para o proximo inicio do Windows, se o PC desligar com o KV Stage aberto
function ComandoVoltar { '"{0}" -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File "{1}" -Desfazer -Raiz "{2}"' -f $PowerShellExe, $PSCommandPath, $Raiz }

function VoltarNoInicio {
    if (-not (Test-Path $ChaveVoltar)) { New-Item $ChaveVoltar -Force | Out-Null }
    Set-ItemProperty $ChaveVoltar $NomeVoltar (ComandoVoltar)
}

# Pausa as tarefas da lista. Anota antes de pausar, para nenhuma ficar parada para sempre.
function PausarTarefas {
    foreach ($nome in @(LinhasDe $ListaPausar)) {
        $t = @(Get-ScheduledTask -TaskName $nome -ErrorAction SilentlyContinue)
        if ($t.Count -ne 1) { Aviso "a tarefa '$nome' (de $ListaPausar) nao existe neste PC, ou ha mais de uma com esse nome"; continue }
        if ($t[0].State -eq 'Disabled') { continue }   # ja pausada por nos, ou desligada por voce: nao mexe
        if (@(LinhasDe $Pausadas) -notcontains $nome) { Add-Content $Pausadas $nome -Encoding UTF8 }
        try {
            $t[0] | Disable-ScheduledTask -ErrorAction Stop | Out-Null
            Ok "tarefa '$nome' pausada; volta sozinha quando o KV Stage fechar"
        } catch { Aviso "nao consegui pausar a tarefa '$nome': $($_.Exception.Message)" }
    }
}
# Religa so o que nos pausamos. O que nao voltar continua anotado, para tentar de novo.
function ReligarTarefas {
    $faltou = @()
    foreach ($nome in @(LinhasDe $Pausadas)) {
        $t = @(Get-ScheduledTask -TaskName $nome -ErrorAction SilentlyContinue)
        if ($t.Count -eq 0) { continue }
        try { $t | Enable-ScheduledTask -ErrorAction Stop | Out-Null; Ok "tarefa '$nome' ligada de novo" }
        catch { $faltou += $nome; Aviso "nao consegui religar a tarefa '$nome': $($_.Exception.Message). Ligue no Agendador de Tarefas do Windows" }
    }
    if ($faltou.Count) { Set-Content $Pausadas $faltou -Encoding UTF8 }
    else { Remove-Item $Pausadas -Force -ErrorAction SilentlyContinue }
}

function PlanoAtivo {
    $linha = (powercfg /getactivescheme) | Out-String
    if ($linha -match '([0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12})') { return $Matches[1].ToLower() }
    return $null
}

# So um de cada vez mexe no plano e no arquivo de estado: o vigia pode estar desfazendo na hora em que o KV abre de
# novo. O Windows solta a vez sozinho quando este script termina.
function EsperarVez {
    $script:vez = New-Object System.Threading.Mutex($false, 'Local\KVStageOtimizarWindows')
    try { if (-not $vez.WaitOne(60000)) { Aviso 'outro otimizador nao terminou em 1 minuto; seguindo assim mesmo' } }
    catch [System.Threading.AbandonedMutexException] { }   # o outro fechou no meio: a vez e nossa
}
function SoltarVez { try { $vez.ReleaseMutex() } catch { } }
function DonoDoEstado { if (Test-Path $Estado) { (Get-Content $Estado | Where-Object { $_ -match '^dono=\d+$' } | Select-Object -Last 1) -replace '^dono=', '' } }

function PlanoExiste($guid) {
    $lista = (powercfg /list) | Out-String
    return $lista.ToLower().Contains($guid.ToLower())
}

# o KV Stage.exe mais novo ($null se nao houver)
function AcharExe {
    Get-ChildItem -Path $KV -Recurse -Filter '*.exe' -ErrorAction SilentlyContinue |
        Where-Object { $_.Name -like 'KV*Stage*.exe' } | Sort-Object LastWriteTime -Descending | Select-Object -First 1 -ExpandProperty FullName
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

# Limite de velocidade do processador num plano: @(tomada, bateria), em MHz. O Windows esconde esta opcao: por isso /qh.
function LerMHz($plano) {
    $saida = (powercfg /qh $plano $ProcGrupo $ProcMHz) | Out-String
    $valores = @([regex]::Matches($saida, ':\s*0x([0-9a-fA-F]{8})\s*$', 'Multiline') | ForEach-Object { [Convert]::ToInt32($_.Groups[1].Value, 16) })
    if ($valores.Count -ge 2) { return @($valores[$valores.Count - 2], $valores[$valores.Count - 1]) }
    return $null
}
function GravarMHz($plano, $tomada, $bateria) {
    powercfg /setacvalueindex $plano $ProcGrupo $ProcMHz $tomada | Out-Null
    powercfg /setdcvalueindex $plano $ProcGrupo $ProcMHz $bateria | Out-Null
}
# Sem limite, o notebook dispara, chega a 94 C e perde velocidade sozinho. Medido no PC do KV (i7-8550U) com o
# build\Medir-Calor.ps1: em 2400 MHz, 13 a 16 C a menos tocando, com o mesmo uso do processador.
$ArqLimite = Join-Path $Raiz 'limite-processador.txt'
function LimiteEscolhido {
    foreach ($l in @(LinhasDe $ArqLimite)) { if ($l -match '^\d+$') { return [int]$l } }
    # sem escolha: so em notebook, e so se o processador de fabrica for mais lento que o limite
    try {
        $base = (Get-CimInstance Win32_Processor -ErrorAction Stop | Select-Object -First 1).MaxClockSpeed
        if (@(Get-CimInstance Win32_Battery -ErrorAction Stop).Count -and $base -gt 0 -and $base -lt 2400) { return 2400 }
    } catch { }
    return 0
}

if ($Vigiar) {
    # escondido, atras do KV Stage: espera ele fechar (e se foi so fechar e abrir de novo, continua esperando)
    Wait-Process -Id $Vigiar -ErrorAction SilentlyContinue
    while ($true) {
        do { Start-Sleep -Seconds 3 } while (@(KVAberto).Count)
        EsperarVez
        if (-not @(KVAberto).Count) { break }
        SoltarVez   # abriu de novo enquanto esperava a vez
    }
    # alguem otimizou de novo depois (um teste, ou voce a mao): o plano agora e dele, e so as tarefas voltam
    $dono = DonoDoEstado
    if ($dono -ne "$Vigiar") {
        if (Test-Path $Pausadas) { ReligarTarefas }
        if ($dono -eq '0' -and -not (Test-Path $Pausadas)) { Remove-ItemProperty $ChaveVoltar $NomeVoltar -ErrorAction SilentlyContinue }
        exit 0
    }
    $Desfazer = $true
}

# ---------------------------------------------------------------- Escolhas de uma vez so
if ($Pausar.Count) {
    Passo 'Tarefas para pausar enquanto o KV Stage estiver aberto'
    # -File entrega "a,b" como um texto so
    foreach ($nome in @($Pausar | ForEach-Object { $_ -split ',' } | ForEach-Object { $_.Trim() } | Where-Object { $_ })) {
        if (-not (Get-ScheduledTask -TaskName $nome -ErrorAction SilentlyContinue)) { Aviso "nao existe a tarefa '$nome' neste PC; nao entrou na lista"; continue }
        if (@(LinhasDe $ListaPausar) -notcontains $nome) { Add-Content $ListaPausar $nome -Encoding UTF8 }
        Ok $nome
    }
}
if ($Antivirus) {
    Passo $(if ($Antivirus -eq 'ignorar') { "Antivirus do Windows: ignorar so a pasta $Raiz" } else { "Antivirus do Windows: voltar a olhar a pasta $Raiz" })
    Write-Host '   O Windows vai perguntar se pode: responda Sim.'
    $pasta = $Raiz.TrimEnd('\') -replace "'", "''"
    # quem nao e administrador nao enxerga a lista: a janela com permissao muda, confere e responde pelo codigo de saida
    $faz = if ($Antivirus -eq 'ignorar') { "Add-MpPreference -ExclusionPath '$pasta' -ErrorAction Stop; if (@((Get-MpPreference).ExclusionPath) -notcontains '$pasta') { exit 1 }" }
           else { "Remove-MpPreference -ExclusionPath '$pasta' -ErrorAction Stop; if (@((Get-MpPreference).ExclusionPath) -contains '$pasta') { exit 1 }" }
    $codigo = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes("try { $faz; exit 0 } catch { exit 1 }"))
    try {
        $adm = Start-Process $PowerShellExe -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ArgumentList "-NoProfile -EncodedCommand $codigo"
        if ($adm.ExitCode -eq 0) { Ok 'feito e conferido' } else { Aviso 'o Windows nao aceitou (outro antivirus, ou uma regra deste PC). Nada mudou.' }
    } catch { Aviso 'sem a permissao de administrador, nada mudou' }
}
if ($Limite -ge 0) {
    Passo 'Velocidade maxima do processador enquanto o KV Stage estiver aberto'
    if ($Limite -gt 0 -and $Limite -lt 1500) { Parar 'abaixo de 1500 MHz o som pode chiar; escolha um valor maior, ou 0 para nao limitar' }
    Set-Content $ArqLimite $Limite -Encoding ASCII
    Ok $(if ($Limite) { "$Limite MHz, a partir da proxima vez que o KV Stage abrir" } else { 'sem limite' })
}
if ($Pausar.Count -or $Antivirus -or $Limite -ge 0) { exit 0 }

# ---------------------------------------------------------------- Desfazer
if ($Desfazer) {
    if (-not $Vigiar) { EsperarVez }
    Passo 'Voltando o Windows como estava antes do otimizador'
    if (Test-Path $Pausadas) { ReligarTarefas }
    # o que nao religou tenta de novo no proximo inicio do Windows
    if (Test-Path $Pausadas) { VoltarNoInicio } else { Remove-ItemProperty $ChaveVoltar $NomeVoltar -ErrorAction SilentlyContinue }
    if (-not (Test-Path $Estado)) { Parar "nao achei $Estado (o otimizador nao foi rodado, ou ja foi desfeito)" }
    $e = @{}
    Get-Content $Estado | ForEach-Object { if ($_ -match '^(\w+)=(.*)$') { $e[$Matches[1]] = $Matches[2].Trim() } }

    if ($e['plano_mexido'] -and -not [string]::IsNullOrEmpty($e['usb_tomada']) -and -not [string]::IsNullOrEmpty($e['usb_bateria'])) {
        try { GravarUsb $e['plano_mexido'] ([int]$e['usb_tomada']) ([int]$e['usb_bateria']); Ok 'suspensao seletiva do USB como estava' }
        catch { Aviso "nao consegui voltar a economia do USB: $($_.Exception.Message)" }
    }
    if ($e['plano_mexido'] -and -not [string]::IsNullOrEmpty($e['mhz_tomada']) -and -not [string]::IsNullOrEmpty($e['mhz_bateria'])) {
        try { GravarMHz $e['plano_mexido'] ([int]$e['mhz_tomada']) ([int]$e['mhz_bateria']); Ok 'velocidade do processador como estava' }
        catch { Aviso "nao consegui voltar a velocidade do processador: $($_.Exception.Message)" }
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
EsperarVez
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
if ((powercfg /getactivescheme | Out-String) -match '\(Palco\b') {
    $alvo = $antes   # plano de palco, mais forte que o Alto desempenho
} elseif (PlanoExiste $PlanoAlto) {
    $alvo = $PlanoAlto
} elseif (PlanoExiste $PlanoKV) {
    $alvo = $PlanoKV
} elseif ($mexidoAntes -and (PlanoExiste $mexidoAntes)) {
    $alvo = $mexidoAntes
} else {
    # em muitos notebooks o plano vem escondido; o Windows deixa criar uma copia
    try {
        # sem o original nem escondido, a copia sai do plano ligado agora, com o processador sempre no maximo
        foreach ($origem in $PlanoAlto, $antes) {
            powercfg /duplicatescheme $origem $PlanoKV | Out-Null
            if (-not (PlanoExiste $PlanoKV)) { continue }
            powercfg /changename $PlanoKV 'KV Stage' 'Para tocar; criado pelo Otimizar-Windows.ps1' | Out-Null
            if ($origem -eq $antes) { powercfg /setacvalueindex $PlanoKV SUB_PROCESSOR PROCTHROTTLEMIN 100 | Out-Null }
            $alvo = $PlanoKV
            break
        }
    } catch { $alvo = $null }
}
if ($alvo) {
    powercfg /setactive $alvo | Out-Null
    if ((PlanoAtivo) -eq $alvo) { Ok $(if ($alvo -eq $antes) { 'ja estava ligado' } else { 'Alto desempenho ligado' }) } else { Aviso 'o Windows nao trocou o plano'; $alvo = $antes }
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

$limiteMHz = LimiteEscolhido
if ($limiteMHz) {
    Passo "Limitando o processador a $limiteMHz MHz, para o PC nao esquentar e perder velocidade"
    try {
        $mhzAntes = LerMHz $alvo
        if (-not $mhzAntes) { Aviso 'este Windows nao mostra o limite de velocidade; nada mudou' }
        else {
            # anota antes de mudar; se ja estava anotado, vale o mais antigo, que e o original
            if (-not (Get-Content $Estado | Where-Object { $_ -match '^mhz_tomada=' })) { Add-Content $Estado "mhz_tomada=$($mhzAntes[0])", "mhz_bateria=$($mhzAntes[1])" -Encoding ASCII }
            # um limite menor, escolhido por voce no Windows, continua valendo
            $novo = @($mhzAntes | ForEach-Object { if ($_ -gt 0 -and $_ -lt $limiteMHz) { $_ } else { $limiteMHz } })
            GravarMHz $alvo $novo[0] $novo[1]
            powercfg /setactive $alvo | Out-Null
            if ((LerMHz $alvo)[0] -eq $novo[0]) { Ok "ate $($novo[0]) MHz; volta sozinho quando o KV Stage fechar" } else { Aviso 'o Windows nao aceitou o limite de velocidade' }
        }
    } catch { Aviso "nao consegui limitar o processador: $($_.Exception.Message)" }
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
    if (-not $Exe) { $Exe = AcharExe }
    if ($Exe -and (Test-Path $Exe)) {
        $proc = Start-Process -FilePath $Exe -WorkingDirectory (Split-Path $Exe) -PassThru
        Start-Sleep -Seconds 2
        Ok "aberto: $Exe"
    } else {
        Aviso "nao achei o KV Stage.exe dentro de $KV. Abra ele e rode este comando de novo, ou use -Exe com o caminho."
    }
}
# de quem e a otimizacao: do KV Stage aberto agora, ou sua (0), ate o -Desfazer
Set-Content $Estado (@(Get-Content $Estado | Where-Object { $_ -notmatch '^dono=' }) + "dono=$(if ($proc) { $proc.Id } else { 0 })") -Encoding ASCII
if ($proc) {
    try {
        $proc.PriorityClass = [System.Diagnostics.ProcessPriorityClass]::High
        Ok 'KV Stage com prioridade ALTA (volta ao normal quando ele fechar)'
    } catch {
        Aviso "nao consegui mudar a prioridade: $($_.Exception.Message)"
    }
    if (@(LinhasDe $ListaPausar).Count) {
        Passo 'Pausando as tarefas automaticas enquanto o KV Stage estiver aberto'
        PausarTarefas
    }
    # quem desfaz tudo quando o KV Stage fechar (um so, mesmo rodando de novo)
    try { VoltarNoInicio } catch { Aviso "nao consegui marcar a volta no proximo inicio do Windows: $($_.Exception.Message)" }
    $vigia = @(Get-CimInstance Win32_Process -Filter "Name='powershell.exe'" -ErrorAction SilentlyContinue | Where-Object { $_.CommandLine -like "*-Vigiar $($proc.Id) *" })
    if (-not $vigia.Count) {
        Start-Process $PowerShellExe -WindowStyle Hidden -ArgumentList ('-NoProfile -ExecutionPolicy Bypass -File "{0}" -Vigiar {1} -Raiz "{2}"' -f $PSCommandPath, $proc.Id, $Raiz)
    }
} elseif ($SemAbrir) {
    Aviso 'o KV Stage nao esta aberto, entao a prioridade nao foi mudada'
}

Write-Host ''
if ($proc) { Write-Host 'Pronto para tocar. Quando o KV Stage fechar, o Windows volta sozinho como estava.' -ForegroundColor Green }
else {
    Write-Host 'Pronto para tocar. Depois, para voltar o Windows como estava:' -ForegroundColor Green
    Write-Host '  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1 -Desfazer'
}
