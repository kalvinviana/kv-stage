<#
KV Stage - um comando so: atualiza, compila o no, gera o KVStage.exe, otimiza, testa e confere tudo.

Como rodar (PowerShell, com o HISE e o KV Stage fechados e o carregador ligado):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-Tudo.ps1

So para ver se ficou algo pendente, sem mudar nada:
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-Tudo.ps1 -SoVer

Opcoes:
  -SoVer         so mostra o que esta em dia e o que falta; nao muda nada
  -Refazer       refaz tudo, mesmo o que ja esta em dia
  -Rapido        teste mais curto (Testar-KV.ps1 -Rapido)
  -SemTestar     nao roda os testes de som e CPU
  -SemPerguntar  nao pergunta nada; na hora de medir fecha os navegadores e os programas pesados
  -NaoAbrir      nao deixa o KV Stage aberto no fim
  -Raiz D:\KV    outra pasta do KV (padrao: KV_ROOT ou C:\KV)

O que faz, em ordem (o que ja esta em dia ele pula):
  1. Pergunta tudo no comeco (depois pode sair de perto) e confere se os programas necessarios existem.
  2. Atualiza o repositorio C:\KV\kv-stage. Se este comando mudou, recomeca com a versao nova.
  3. Motor, scripts, imagens, codigo do no e ferramentas: Atualizar-KV.ps1. Ele espera o GitHub
     terminar de gerar a kv_nord.dll e guarda o que troca em C:\KV\backup.
  4. Compila o no do motor com o HISE (o mesmo que Export > Compile DSP networks as dll).
  5. Gera o KVStage.exe com o HISE (o mesmo que Export > Export as Standalone Application). O
     KVStage.exe de antes fica em C:\KV\backup\<data-hora>. Se o motor ganhou parametros, antes
     ele completa o projeto do HISE com eles.
  6. Abre o KVStage.exe por alguns segundos e confere se ele carregou o motor novo.
  7. Otimiza o Windows e testa som e CPU: Testar-KV.ps1 -Limpar.
  8. Confere tudo de novo (o que o GitHub publicou durante a rodada so avisa), mostra o resumo e deixa o KV Stage aberto com prioridade alta.

Se algo falhar ele para, diz o que fazer, e ao rodar de novo continua de onde parou. O resumo fica
em C:\KV\testes\atualizar-tudo.txt e os registros da compilacao em C:\KV\testes\compilar-*.txt.
Sai com 0 se ficou tudo em dia e com 1 se sobrou algo pendente ou com falha.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$SoVer,
    [switch]$Refazer,
    [switch]$Rapido,
    [switch]$SemTestar,
    [switch]$SemPerguntar,
    [switch]$NaoAbrir,
    [switch]$JaAtualizado,
    [string]$Fechar = ''
)
# -JaAtualizado e -Fechar sao internos: o comando usa quando recomeca com a versao nova dele mesmo

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

# KV_BUILDS_URL so e usado pelo teste (tools\qa\testar-atualizar-tudo.ps1)
$Base = if ($env:KV_BUILDS_URL) { $env:KV_BUILDS_URL } else { 'https://github.com/kalvinviana/kv-stage/raw/builds' }
$Repo = Join-Path $Raiz 'kv-stage'
$KV = Join-Path $Raiz 'KVStage'
$Testes = Join-Path $Raiz 'testes'
$HISE = Join-Path $Raiz 'hise410\projects\standalone\Builds\VisualStudio2022\x64\Release\App\HISE.exe'
$PastaNo = Join-Path $KV 'DspNetworks\Binaries\dll\Dynamic Library'
$Exe = Join-Path $KV 'Binaries\Compiled\App\KVStage.exe'
$Projeto = Join-Path $KV 'XmlPresetBackups\KVStage.xml'
$PowerShellExe = (Get-Process -Id $PID).Path
$inicio = Get-Date
$notas = New-Object System.Collections.Generic.List[string]

function Passo($texto) { Write-Host ''; Write-Host "== $texto" -ForegroundColor Cyan }
function Ok($texto) { Write-Host "   OK: $texto" -ForegroundColor Green }
function Info($texto) { Write-Host "   $texto" -ForegroundColor Gray }
function Aviso($texto) { Write-Host "   ATENCAO: $texto" -ForegroundColor Yellow }
function ProgramasKV { @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like 'HISE*' -or $_.ProcessName -like 'KV*Stage*' }) }
function Hash($arquivo) { (Get-FileHash $arquivo).Hash }

# ---------------------------------------------------------------- O que esta em dia e o que falta
function PastaIgual($de, $para) {
    if (-not (Test-Path $de)) { return $true }
    $de = (Get-Item $de).FullName
    foreach ($f in Get-ChildItem -Recurse -File $de) {
        $destino = Join-Path $para $f.FullName.Substring($de.Length + 1)
        if (-not (Test-Path $destino) -or (Hash $f.FullName) -ne (Hash $destino)) { return $false }
    }
    return $true
}

# Os nomes dos parametros do motor ficam escritos dentro do no e do KVStage.exe. Se falta algum do
# codigo de agora, o arquivo e de uma versao velha, seja qual for a data dele.
function FaltamNomes($arquivo) {
    $codigo = Join-Path $KV 'DspNetworks\ThirdParty\kv_engine.h'
    if (-not (Test-Path $codigo)) { return 0 }
    $texto = [Text.Encoding]::GetEncoding(28591).GetString([IO.File]::ReadAllBytes($arquivo))
    $tem = New-Object System.Collections.Generic.HashSet[string]
    foreach ($m in [regex]::Matches($texto, '[A-Za-z_][A-Za-z0-9_]+(?=\x00)')) { [void]$tem.Add($m.Value) }
    $faltam = 0
    foreach ($m in [regex]::Matches([IO.File]::ReadAllText($codigo), 'parameter::data p\("(\w+)"')) {
        if (-not $tem.Contains($m.Groups[1].Value)) { $faltam++ }
    }
    return $faltam
}

function NoAtual {
    Get-ChildItem $PastaNo -Filter 'KVStage*.dll' -ErrorAction SilentlyContinue | Where-Object { $_.Name -match '^KVStage(\d*)\.dll$' } |
        Sort-Object { [int]('0' + ($_.Name -replace '\D', '')) } | Select-Object -Last 1
}

function Quando($d) { $d.ToString('dd/MM HH:mm') }

function VersaoPublicada {
    try {
        $v = (Invoke-WebRequest -UseBasicParsing -Uri "$Base/kv-nord/versao.txt").Content
        if ($v -is [byte[]]) { $v = [Text.Encoding]::UTF8.GetString($v) }
        return "$v".Trim()
    } catch { return '' }
}

function VersaoInstalada {
    $f = Join-Path $Raiz 'ferramentas\versao.txt'
    if (Test-Path $f) { return (Get-Content $f -Raw).Trim() }
    return ''
}

# O GitHub pode publicar outra versao enquanto este comando trabalha. Depois de atualizar, a conferencia
# do fim compara com a versao que entrou nesta rodada; o que saiu depois so vira um aviso.
$MotorDaRodada = ''
$CommitDaRodada = ''

# Cada peca: Nome, Ok, Texto. O -SoVer, os passos e o resumo do fim usam esta mesma conta.
function EstadoRepo {
    $e = @{ Nome = 'Repositorio'; Ok = $false; Texto = '' }
    $ErrorActionPreference = 'Continue'   # no PowerShell 5.1 o stderr do git viraria erro
    git -C $Repo fetch -q origin main 2>$null
    if ($LASTEXITCODE -ne 0) { $e.Texto = 'nao consegui falar com o GitHub (sem internet?)'; return $e }
    $faltam = "$(git -C $Repo rev-list --count HEAD..origin/main 2>$null)".Trim()
    if ($faltam -eq '0') { $e.Ok = $true; $e.Texto = 'igual ao main do GitHub (' + (git -C $Repo log -1 --format=%h) + ')' }
    elseif ($CommitDaRodada -and "$(git -C $Repo rev-parse HEAD 2>$null)".Trim() -eq $CommitDaRodada) {
        $e.Ok = $true
        $e.Texto = 'em ' + (git -C $Repo log -1 --format=%h) + "; $faltam mudanca(s) do GitHub sairam durante a rodada e entram na proxima"
    }
    else { $e.Texto = "$faltam mudanca(s) do GitHub ainda nao baixada(s)" }
    return $e
}

function EstadoMotor {
    $e = @{ Nome = 'Motor e scripts'; Ok = $false; Texto = '' }
    $aqui = VersaoInstalada
    $la = VersaoPublicada
    $falta = @()
    $saiu = ''
    if (-not (Test-Path (Join-Path $KV 'kv_nord.dll'))) { $falta += 'falta a kv_nord.dll' }
    if (-not $la) { $falta += 'nao consegui ver a versao publicada no GitHub' }
    elseif ($aqui -ne $la -and $MotorDaRodada -and $aqui -eq $MotorDaRodada) { $saiu = "; no GitHub saiu $la durante a rodada, entra na proxima" }
    elseif ($aqui -ne $la) { $falta += "instalado: $(if ($aqui) { $aqui } else { 'nada' }); no GitHub: $la" }
    $h = Join-Path $Repo 'hise'
    if (-not (PastaIgual (Join-Path $h 'Scripts') (Join-Path $KV 'Scripts'))) { $falta += 'ha scripts diferentes dos do repositorio' }
    if (-not (PastaIgual (Join-Path $h 'Images') (Join-Path $KV 'Images'))) { $falta += 'ha imagens do painel diferentes das do repositorio' }
    foreach ($rel in 'project_info.xml', 'DspNetworks\ThirdParty\kv_engine.h', 'DspNetworks\ThirdParty\kv_piano.h') {
        $a = Join-Path $h $rel; $b = Join-Path $KV $rel
        if ((Test-Path $a) -and (-not (Test-Path $b) -or (Hash $a) -ne (Hash $b))) { $falta += "$rel antigo" }
    }
    $e.Ok = ($falta.Count -eq 0)
    $e.Texto = if ($e.Ok) { "$aqui$saiu" } else { $falta -join '; ' }
    return $e
}

function EstadoNo {
    $e = @{ Nome = 'No do HISE'; Ok = $false; Texto = '' }
    $no = NoAtual
    if (-not $no) { $e.Texto = 'nao existe no compilado'; return $e }
    $codigo = @('kv_engine.h', 'kv_piano.h') | ForEach-Object { Join-Path $KV "DspNetworks\ThirdParty\$_" } | Where-Object { Test-Path $_ } |
        Get-Item | Sort-Object LastWriteTime | Select-Object -Last 1
    $nomes = FaltamNomes $no.FullName
    if ($codigo -and $no.LastWriteTime -lt $codigo.LastWriteTime) { $e.Texto = "$($no.Name) de $(Quando $no.LastWriteTime), mais velho que o codigo do motor ($(Quando $codigo.LastWriteTime))" }
    elseif ($nomes) { $e.Texto = "$($no.Name) nao tem $nomes parametro(s) do motor de agora" }
    else { $e.Ok = $true; $e.Texto = "$($no.Name) de $(Quando $no.LastWriteTime)" }
    return $e
}

function EstadoExe {
    $e = @{ Nome = 'KVStage.exe'; Ok = $false; Texto = '' }
    if (-not (Test-Path $Exe)) { $e.Texto = 'ainda nao foi gerado'; return $e }
    $exeData = (Get-Item $Exe).LastWriteTime
    # tudo o que entra dentro do .exe
    $entra = @()
    foreach ($p in 'Scripts', 'Images', 'XmlPresetBackups') { $entra += @(Get-ChildItem -Recurse -File (Join-Path $KV $p) -ErrorAction SilentlyContinue) }
    foreach ($p in (Join-Path $KV 'project_info.xml'), (Join-Path $KV 'DspNetworks\ThirdParty\kv_engine.h'), (Join-Path $KV 'DspNetworks\ThirdParty\kv_piano.h')) {
        if (Test-Path $p) { $entra += Get-Item $p }
    }
    # os arquivos do HISE que o Corrigir-HISE.ps1 mudou (tem o .original ao lado)
    $entra += @(Get-ChildItem -Recurse -File (Join-Path $Raiz 'hise410\hi_core'), (Join-Path $Raiz 'hise410\hi_frontend'), (Join-Path $Raiz 'hise410\hi_scripting') -Filter '*.original' -ErrorAction SilentlyContinue |
        ForEach-Object { $_.FullName -replace '\.original$', '' } | Where-Object { Test-Path $_ } | Get-Item)
    $no = NoAtual
    if ($no) { $entra += $no }
    $novo = $entra | Sort-Object LastWriteTime | Select-Object -Last 1
    $nomes = FaltamNomes $Exe
    if ($novo -and $exeData -lt $novo.LastWriteTime) { $e.Texto = "de $(Quando $exeData), mais velho que $($novo.Name) ($(Quando $novo.LastWriteTime))" }
    elseif ($nomes) { $e.Texto = "nao tem $nomes parametro(s) do motor de agora" }
    else { $e.Ok = $true; $e.Texto = "de $(Quando $exeData)" }
    return $e
}

# O motor grava versao-motor.txt quando abre de verdade dentro do KV Stage
function EstadoProva {
    $e = @{ Nome = 'Programa abrindo'; Ok = $false; Texto = '' }
    $f = Join-Path $KV 'kvnord\versao-motor.txt'
    if (-not (Test-Path $f)) { $e.Texto = 'o KV Stage ainda nao abriu com este motor'; return $e }
    $texto = (Get-Content $f -Raw).Trim()
    $quer = if ((VersaoInstalada) -match 'build (\d+)') { $Matches[1] } else { '' }
    $tem = if ($texto -match 'build (\d+)') { $Matches[1] } else { '' }
    if ($quer -and $tem -ne $quer) { $e.Texto = "a ultima vez que abriu foi com outro motor: $texto" }
    elseif ((Test-Path $Exe) -and (Get-Item $f).LastWriteTime -lt (Get-Item $Exe).LastWriteTime) { $e.Texto = 'ainda nao abriu depois que o KVStage.exe foi gerado' }
    else { $e.Ok = $true; $e.Texto = "abriu com o $texto" }
    return $e
}

function VerTudo { @((EstadoRepo), (EstadoMotor), (EstadoNo), (EstadoExe), (EstadoProva)) }

function Resumo($titulo, $pecas) {
    $linhas = New-Object System.Collections.Generic.List[string]
    $linhas.Add("$titulo ($(Get-Date -Format 'dd/MM/yyyy HH:mm'))")
    Write-Host ''
    Write-Host $titulo -ForegroundColor White
    foreach ($p in $pecas) {
        $l = '   {0,-9} {1,-17} {2}' -f $(if ($p.Ok) { 'OK' } else { 'PENDENTE' }), $p.Nome, $p.Texto
        $linhas.Add($l)
        Write-Host $l -ForegroundColor $(if ($p.Ok) { 'Green' } else { 'Yellow' })
    }
    foreach ($n in $notas) { $linhas.Add("   $n"); Write-Host "   $n" }
    New-Item -ItemType Directory -Force $Testes | Out-Null
    Set-Content -Encoding UTF8 -Path (Join-Path $Testes 'atualizar-tudo.txt') -Value $linhas
}

function Parar($texto) {
    Write-Host ''
    Write-Host "PAROU: $texto" -ForegroundColor Red
    Write-Host 'Depois de resolver, rode o mesmo comando: ele continua de onde parou. Na duvida, mande esta tela no chat.'
    New-Item -ItemType Directory -Force $Testes | Out-Null
    Set-Content -Encoding UTF8 -Path (Join-Path $Testes 'atualizar-tudo.txt') -Value "PAROU em $(Get-Date -Format 'dd/MM/yyyy HH:mm'): $texto"
    exit 1
}

# ---------------------------------------------------------------- So ver
if ($SoVer) {
    Passo 'Vendo o que esta em dia (nada vai ser mudado)'
    $pecas = VerTudo
    Resumo 'KV Stage: o que esta em dia e o que falta' $pecas
    $faltam = @($pecas | Where-Object { -not $_.Ok }).Count
    Write-Host ''
    if ($faltam) {
        Write-Host "$faltam item(ns) pendente(s). Para resolver tudo de uma vez, feche o HISE e o KV Stage e rode:" -ForegroundColor Yellow
        Write-Host "  powershell -ExecutionPolicy Bypass -File $PSCommandPath"
        exit 1
    }
    Write-Host 'Tudo em dia, nada pendente.' -ForegroundColor Green
    exit 0
}

# ---------------------------------------------------------------- 1. Perguntas e conferencias
Write-Host 'KV Stage: atualizar, compilar, otimizar, testar e conferir' -ForegroundColor White
if (-not $JaAtualizado) {
    Write-Host 'A primeira vez leva uns 30 minutos. Pergunto tudo agora; depois pode deixar o PC trabalhando.'
    Passo 'Conferindo o que e preciso'
    if (-not (Get-Command git -ErrorAction SilentlyContinue)) { Parar 'nao achei o git neste PC' }
    foreach ($f in @($HISE, 'o HISE compilado (build\Compilar-HISE.bat compila)'), @($Projeto, 'o projeto do KV Stage'), @((Join-Path $Repo '.git'), 'o repositorio')) {
        if (-not (Test-Path $f[0])) { Parar "nao achei $($f[1]): $($f[0])" }
    }
    $livre = (Get-Item $Raiz).PSDrive.Free
    if ($livre -and $livre -lt 3GB) { Parar "so ha $([math]::Round($livre / 1GB, 1)) GB livres no disco; libere pelo menos 3 GB" }
    try {
        $bateria = Get-CimInstance -ClassName Win32_Battery -ErrorAction Stop | Select-Object -First 1
        if ($bateria -and $bateria.BatteryStatus -eq 1) { Aviso 'o notebook esta na bateria: ligue o carregador (compilar demora mais e o teste de CPU sai pior)' }
    } catch { }
    while (@(ProgramasKV).Count) {
        $nomes = (@(ProgramasKV) | ForEach-Object { $_.ProcessName } | Sort-Object -Unique) -join ', '
        if ($SemPerguntar) { Parar "feche estes programas e rode de novo: $nomes" }
        Aviso "aberto: $nomes. Salve o que precisar e feche voce mesmo."
        [void](Read-Host '   Depois de fechar, aperte Enter')
    }
    if ($SemTestar -or $SemPerguntar) { $Fechar = 'sim' }
    else {
        Write-Host '   Antes de medir a CPU preciso fechar navegadores, Teams, Discord, Spotify, WhatsApp, Steam, OneDrive,'
        Write-Host '   Dropbox e Zoom (o Chrome oferece reabrir as abas depois). O resultado fica salvo em C:\KV\testes.'
        $r = Read-Host '   Enter = pode fechar quando chegar a hora; N = nao fechar nada'
        $Fechar = if ($r -match '^\s*[nN]') { 'nao' } else { 'sim' }
    }
    Ok 'tudo certo para comecar'
}

# o Windows nao pode dormir no meio (volta ao normal sozinho quando este comando termina)
try {
    Add-Type -Namespace KV -Name Energia -MemberDefinition '[DllImport("kernel32.dll")] public static extern uint SetThreadExecutionState(uint f);' -ErrorAction Stop
    [void][KV.Energia]::SetThreadExecutionState([uint32]2147483649)
} catch { }

# ---------------------------------------------------------------- 2. Repositorio
if (-not $JaAtualizado) {
    Passo 'Repositorio'
    $antes = Hash $PSCommandPath
    $ErrorActionPreference = 'Continue'
    $ramo = "$(git -C $Repo rev-parse --abbrev-ref HEAD 2>$null)".Trim()
    $mudancas = @(git -C $Repo status --porcelain 2>$null)
    $ErrorActionPreference = 'Stop'
    if ($ramo -ne 'main') { Parar "o repositorio $Repo esta no ramo '$ramo', nao no main" }
    if ($mudancas.Count) { Parar "o repositorio $Repo tem mudancas locais: $($mudancas -join '; ')" }
    $ErrorActionPreference = 'Continue'
    git -C $Repo pull -q --ff-only origin main 2>&1 | ForEach-Object { Info "$_" }
    $deu = ($LASTEXITCODE -eq 0)
    $ErrorActionPreference = 'Stop'
    if (-not $deu) { Parar 'o git pull falhou (sem internet, ou o GitHub fora do ar)' }
    Ok ('main em ' + (git -C $Repo log --oneline -1))
    if ((Hash $PSCommandPath) -ne $antes) {
        Info 'este comando mudou; recomecando com a versao nova'
        $repassar = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', $PSCommandPath, '-Raiz', $Raiz, '-JaAtualizado', '-Fechar', $Fechar)
        foreach ($o in 'Refazer', 'Rapido', 'SemTestar', 'SemPerguntar', 'NaoAbrir') { if ($PSBoundParameters[$o]) { $repassar += "-$o" } }
        & $PowerShellExe @repassar
        exit $LASTEXITCODE
    }
}

# ---------------------------------------------------------------- 3. Motor, scripts e ferramentas
$motor = EstadoMotor
if ($motor.Ok -and -not $Refazer) {
    Passo 'Motor e scripts'
    Ok "ja estao em dia: $($motor.Texto)"
} else {
    & $PowerShellExe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'Atualizar-KV.ps1') -Raiz $Raiz
    if ($LASTEXITCODE -ne 0) { Parar 'o Atualizar-KV.ps1 parou (o motivo esta logo acima)' }
    $motor = EstadoMotor
    if (-not $motor.Ok) { Parar "atualizei, mas a conferencia nao bateu: $($motor.Texto)" }
}
$MotorDaRodada = VersaoInstalada
$CommitDaRodada = "$(git -C $Repo rev-parse HEAD)".Trim()

# ---------------------------------------------------------------- 4 e 5. No e KVStage.exe
# Espera um programa que este comando abriu, mostrando o tempo. No limite, fecha so esse programa.
function Esperar($proc, $minutos, $oque) {
    $t0 = Get-Date
    $mostrar = 1
    while (-not $proc.WaitForExit(2000)) {
        $min = ((Get-Date) - $t0).TotalMinutes
        if ($min -ge $mostrar) { Info "$oque... $([int]$min) min"; $mostrar++ }
        if ($min -ge $minutos) {
            & taskkill.exe /PID $proc.Id /T /F 2>&1 | Out-Null
            return $false
        }
    }
    $proc.WaitForExit()
    return $true
}

function FimDoRegistro($arquivos) {
    $linhas = @($arquivos | Where-Object { Test-Path $_ } | ForEach-Object { Get-Content $_ })
    $erros = @($linhas | Where-Object { $_ -match '(?i)\berror\b|\berro\b' } | Select-Object -First 8)
    $(if ($erros.Count) { $erros } else { $linhas | Select-Object -Last 8 }) | ForEach-Object { Write-Host "      $_" -ForegroundColor DarkYellow }
}

# O HISE so prepara o codigo (sem abrir a janela dele); quem compila e o batchCompile.bat que ele
# gera, o mesmo de quando se exporta pelo menu. Aqui o bat roda a parte para dar para ver o erro.
function CompilarComHISE($nome, $argumentos, $pasta, $minutos, $manual) {
    New-Item -ItemType Directory -Force $Testes | Out-Null
    $logHise = Join-Path $Testes "compilar-$nome-hise.txt"
    $logBat = Join-Path $Testes "compilar-$nome.txt"
    $bat = Join-Path $pasta 'batchCompile.bat'
    $t0 = (Get-Date).AddSeconds(-2)
    Info 'o HISE esta preparando o codigo'
    $p = Start-Process -FilePath $HISE -ArgumentList $argumentos -RedirectStandardOutput $logHise -RedirectStandardError "$logHise.erros" -PassThru
    [void]$p.Handle   # sem isto o PowerShell 5.1 perde o codigo de saida
    if (-not (Esperar $p 8 'o HISE esta preparando')) {
        FimDoRegistro @($logHise, "$logHise.erros")
        Parar "o HISE nao terminou em 8 minutos (deve ter aberto uma janela de aviso). Faca pelo menu dele: $manual"
    }
    if ($p.ExitCode -ne 0 -or -not (Test-Path $bat) -or (Get-Item $bat).LastWriteTime -lt $t0) {
        FimDoRegistro @($logHise, "$logHise.erros")
        Parar "o HISE nao preparou o codigo (registro: $logHise). Da para fazer pelo menu dele: $manual"
    }
    Info 'compilando (o Visual Studio usa o processador todo)'
    $env:MSBUILDDISABLENODEREUSE = '1'   # senao o compilador fica aberto e atrapalha o teste de CPU
    $p = Start-Process -FilePath "$env:SystemRoot\System32\cmd.exe" -ArgumentList "/d /c call `"$bat`" < nul > `"$logBat`" 2>&1" -PassThru -WindowStyle Hidden
    [void]$p.Handle
    if (-not (Esperar $p $minutos 'compilando')) { FimDoRegistro @($logBat); Parar "a compilacao passou de $minutos minutos (registro: $logBat)" }
    if ($p.ExitCode -ne 0) { FimDoRegistro @($logBat); Parar "a compilacao falhou (registro completo: $logBat)" }
}

function ProjetoDoHISE {
    # o HISE trabalha no ultimo projeto aberto nele; confere se e o KVStage e, se nao for, troca
    $log = Join-Path $Testes 'compilar-projeto.txt'
    New-Item -ItemType Directory -Force $Testes | Out-Null
    $p = Start-Process -FilePath $HISE -ArgumentList 'get_project_folder' -RedirectStandardOutput $log -PassThru
    [void]$p.Handle
    if (-not (Esperar $p 3 'abrindo o HISE')) { Parar 'o HISE nao respondeu em 3 minutos. Abra ele uma vez, feche e rode de novo' }
    $quer = (Get-Item $KV).FullName.TrimEnd('\')
    if (@(Get-Content $log | ForEach-Object { "$_".Trim().TrimEnd('\') }) -contains $quer) { return }
    Info "o HISE estava em outro projeto; trocando para $quer"
    $p = Start-Process -FilePath $HISE -ArgumentList 'set_project_folder', "`"-p:$quer`"" -PassThru
    [void]$p.Handle
    if (-not (Esperar $p 3 'trocando o projeto') -or $p.ExitCode -ne 0) { Parar "nao consegui por o HISE no projeto $quer. Abra ele nesse projeto, feche e rode de novo" }
}

# O HISE nao gera o .exe se o projeto salvo nao tem algum parametro do motor ("Missing parameter").
# Isso acontece sempre que o motor ganha parametros. Pela tela dele resolve salvar, fechar e abrir;
# aqui os que faltam entram no projeto com o valor padrao do motor, o mesmo que o HISE usaria.
function CompletarProjeto {
    $codigo = [IO.File]::ReadAllText((Join-Path $KV 'DspNetworks\ThirdParty\kv_engine.h'))
    $texto = [IO.File]::ReadAllText($Projeto)
    $m = [regex]::Match($texto, '<Processor\b[^>]*\bNetwork="kv_engine"[^>]*>')
    if (-not $m.Success) { return }
    $tem = New-Object System.Collections.Generic.HashSet[string]
    foreach ($a in [regex]::Matches($m.Value, '([A-Za-z_]\w*)="')) { [void]$tem.Add($a.Groups[1].Value) }
    $novos = New-Object System.Text.StringBuilder
    $quantos = 0
    foreach ($p in [regex]::Matches($codigo, 'parameter::data p\("(\w+)"[^\r\n]*?setDefaultValue\(([-0-9.]+)\)')) {
        if ($tem.Add($p.Groups[1].Value)) { [void]$novos.Append(" $($p.Groups[1].Value)=`"$($p.Groups[2].Value)`""); $quantos++ }
    }
    if (-not $quantos) { return }
    $guardar = Join-Path (Join-Path $Raiz 'backup') (Get-Date -Format 'yyyyMMdd-HHmm')
    New-Item -ItemType Directory -Force $guardar | Out-Null
    Copy-Item -Force $Projeto $guardar
    $fim = $m.Index + $m.Length - $(if ($m.Value.EndsWith('/>')) { 2 } else { 1 })
    [IO.File]::WriteAllText($Projeto, $texto.Insert($fim, $novos.ToString()), (New-Object System.Text.UTF8Encoding($false)))
    Info "$quantos parametro(s) novo(s) do motor postos no projeto do HISE (o projeto de antes esta em $guardar)"
}

$no = EstadoNo
$refazNo = $Refazer -or -not $no.Ok
$refazExe = $refazNo -or -not (EstadoExe).Ok
if ($refazNo -or $refazExe) { Passo 'Preparando o HISE'; ProjetoDoHISE; Ok 'HISE no projeto KVStage' }

Passo 'No do motor no HISE'
if (-not $refazNo) { Ok "ja esta em dia: $($no.Texto)" }
else {
    Info "motivo: $(if ($no.Ok) { 'pedido com -Refazer' } else { $no.Texto })"
    $menu = 'Export > Compile DSP networks as dll'
    $noAntes = NoAtual
    CompilarComHISE 'no' @('compile_networks', '-c:Release') (Join-Path $KV 'DspNetworks\Binaries') 30 $menu
    $no = EstadoNo
    if (-not $no.Ok) { Parar "compilei, mas o no nao ficou certo: $($no.Texto). Da para fazer pelo menu do HISE: $menu" }
    if ($noAntes -and (NoAtual).Name -eq $noAntes.Name) { Parar "a compilacao terminou, mas nao apareceu um no novo (o ultimo ainda e o $($noAntes.Name))" }
    Ok "compilado: $($no.Texto)"
}

Passo 'KVStage.exe'
if (-not $refazExe) { Ok "ja esta em dia: $((EstadoExe).Texto)" }
else {
    if (Test-Path $Exe) {
        $guardar = Join-Path (Join-Path $Raiz 'backup') (Get-Date -Format 'yyyyMMdd-HHmm')
        New-Item -ItemType Directory -Force $guardar | Out-Null
        Copy-Item -Force $Exe $guardar
        Info "o KVStage.exe de antes esta em $guardar"
    }
    CompletarProjeto
    $menu = 'Export > Export as Standalone Application'
    $tExe = Get-Date
    CompilarComHISE 'exe' @('export_ci', 'XmlPresetBackups/KVStage.xml', '-t:standalone', '-a:x64') (Join-Path $KV 'Binaries') 45 $menu
    if (-not (Test-Path $Exe) -or (Get-Item $Exe).LastWriteTime -lt $tExe) { Parar "a compilacao terminou, mas o KVStage.exe nao e novo (registro: $(Join-Path $Testes 'compilar-exe.txt'))" }
    $e = EstadoExe
    if (-not $e.Ok) { Parar "gerei o KVStage.exe, mas ele nao ficou certo: $($e.Texto). Da para fazer pelo menu do HISE: $menu" }
    Ok "gerado: $($e.Texto)"
}

# ---------------------------------------------------------------- 6. Abre de verdade?
Passo 'Abrindo o KV Stage para conferir se ele carrega o motor novo'
$prova = EstadoProva
if ($prova.Ok -and -not $Refazer) { Ok "ja conferido: $($prova.Texto)" }
else {
    $arq = Join-Path $KV 'kvnord\versao-motor.txt'
    $t0 = Get-Date
    $p = Start-Process -FilePath $Exe -WorkingDirectory (Split-Path $Exe) -PassThru
    [void]$p.Handle
    $gravou = $false
    while (-not $p.HasExited -and ((Get-Date) - $t0).TotalSeconds -lt 90) {
        Start-Sleep -Seconds 1
        if ((Test-Path $arq) -and (Get-Item $arq).LastWriteTime -ge $t0) { $gravou = $true; break }
    }
    if ($gravou) { Start-Sleep -Seconds 8 }   # se for cair logo depois de abrir, cai aqui
    $caiu = $p.HasExited
    if (-not $caiu) {
        [void]$p.CloseMainWindow()
        if (-not $p.WaitForExit(10000)) { Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue; [void]$p.WaitForExit(5000) }
    }
    if ($caiu) { Parar 'o KVStage.exe fechou sozinho ao abrir. O de antes esta em C:\KV\backup' }
    if (-not $gravou) { Parar 'o KVStage.exe abriu, mas o motor nao carregou (ficaria sem som). O de antes esta em C:\KV\backup' }
    $prova = EstadoProva
    if (-not $prova.Ok) { Parar $prova.Texto }
    Ok $prova.Texto
}

# ---------------------------------------------------------------- 7. Otimizar e testar
$falhouTeste = $false
if ($SemTestar) { $notas.Add('Testes: nao rodados (-SemTestar)') }
else {
    $testar = @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', (Join-Path $PSScriptRoot 'Testar-KV.ps1'), '-Raiz', $Raiz)
    if ($Rapido) { $testar += '-Rapido' }
    if ($Fechar -ne 'nao') { $testar += @('-Limpar', '-SemPerguntar') }
    $rel = Join-Path $Testes 'relatorio.txt'
    $t0 = Get-Date
    & $PowerShellExe @testar
    if (-not (Test-Path $rel) -or (Get-Item $rel).LastWriteTime -lt $t0) { $falhouTeste = $true; $notas.Add('Testes: FALHOU, o Testar-KV.ps1 nao chegou ao fim') }
    else {
        $linhaResumo = "$(Get-Content $rel -TotalCount 1)"
        $falhouTeste = ($linhaResumo -notmatch ' 0 FALHOU')
        $notas.Add("Testes: $($linhaResumo -replace '^RESUMO: ', '') (notepad $rel)")
    }
}

# ---------------------------------------------------------------- 8. Conferencia final
Passo 'Conferindo tudo de novo'
$pecas = VerTudo
$notas.Add("Tempo total: $([int]((Get-Date) - $inicio).TotalMinutes) min")
Resumo 'KV Stage: resultado' $pecas
$faltam = @($pecas | Where-Object { -not $_.Ok }).Count
if (-not $NaoAbrir) {
    try { & $PowerShellExe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'Otimizar-Windows.ps1') -Raiz $Raiz -Exe $Exe } catch { Aviso "nao consegui abrir o KV Stage: $($_.Exception.Message)" }
}
Write-Host ''
if ($faltam -or $falhouTeste) {
    Write-Host 'TERMINOU, mas algo pede atencao (veja acima). Mande esta tela no chat.' -ForegroundColor Yellow
    exit 1
}
Write-Host 'TUDO PRONTO: atualizado, compilado e conferido.' -ForegroundColor Green
exit 0
