<#
KV Stage - ve o que esta pesando no PC e o que nao esta, para a tela SETTINGS > OTIMIZAR O PC.

O KV Stage roda este script sozinho, escondido. A mao (mostra a mesma lista na tela, sem mudar nada):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Analisar-PC.ps1

Opcoes:
  -Otimizar     antes de olhar, roda o build\Otimizar-Windows.ps1 -SemAbrir
  -Raiz D:\KV   outra pasta do KV (padrao: KV_ROOT ou C:\KV)
  -Segundos 4   por quanto tempo mede o processador

Le: energia, carregador, calor, navegador, antivirus, Windows Update, tarefas automaticas e outros programas.
Grava em C:\KV\KVStage\kvnord\pc-analise.json. O peso de cada linha: 0 leve, 1 atencao, 2 pesado.
Nada precisa de administrador, e sem -Otimizar nada e mudado.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$Otimizar,
    [int]$Segundos = 4
)
$ErrorActionPreference = 'Stop'
$PowerShellExe = Join-Path $env:SystemRoot 'System32\WindowsPowerShell\v1.0\powershell.exe'
$saida = Join-Path $Raiz 'KVStage\kvnord\pc-analise.json'
$itens = New-Object System.Collections.ArrayList
function Item($nome, $texto, $peso) { [void]$itens.Add([ordered]@{ n = $nome; v = $texto; p = $peso }) }
# % do processador inteiro: a partir de quanto comeca a atrapalhar o som
function PesoDe($pct) { if ($pct -ge 5) { 2 } elseif ($pct -ge 1.5) { 1 } else { 0 } }
function Pct($x) { if ($x -lt 1) { 'menos de 1%' } else { "$([Math]::Round($x))%" } }
. (Join-Path $PSScriptRoot 'Sensores-KV.ps1') -SoFuncoes

$otimizou = $true
if ($Otimizar) {
    & $PowerShellExe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'Otimizar-Windows.ps1') -SemAbrir -Raiz $Raiz | Out-Null
    $otimizou = $LASTEXITCODE -eq 0
}

# ---------------------------------------------------------------- quanto cada programa usa do processador
# (o contador do Windows mostra ate os processos do sistema, sem administrador)
try { (Get-Process -Id $PID).PriorityClass = 'BelowNormal' } catch { }   # nao disputa com o som
$usa = @{}
$mediu = $false
function Foto { $h = @{}; Get-CimInstance Win32_PerfRawData_PerfProc_Process | ForEach-Object { $h["$($_.IDProcess) $($_.Name)"] = $_ }; $h }
try {
    # este script e o vigia do Otimizar-Windows nao contam como peso
    $nossos = @(Get-CimInstance Win32_Process -Filter "Name='powershell.exe'" | Where-Object { $_.CommandLine -match 'Otimizar-Windows\.ps1|Analisar-PC\.ps1' } | ForEach-Object { $_.ProcessId })
    $a = Foto
    Start-Sleep -Seconds $Segundos
    $b = Foto
    foreach ($k in $b.Keys) {
        $x = $b[$k]; $y = $a[$k]
        # 0 = parado e total; quem le os contadores para nos tambem nao conta
        if (-not $y -or $x.IDProcess -eq 0 -or $nossos -contains $x.IDProcess -or $x.Name -like 'WmiPrvSE*') { continue }
        $tempo = [double]$x.Timestamp_Sys100NS - [double]$y.Timestamp_Sys100NS
        if ($tempo -le 0) { continue }
        $nome = $x.Name -replace '#\d+$', ''
        $usa[$nome] = [double]$usa[$nome] + 100 * ([double]$x.PercentProcessorTime - [double]$y.PercentProcessorTime) / $tempo / [Environment]::ProcessorCount
    }
    $mediu = $usa.Count -gt 0
} catch { }
function Soma($nomes) { $s = 0.0; foreach ($n in $nomes) { if ($usa.ContainsKey($n)) { $s += $usa[$n] } }; $s }

# ---------------------------------------------------------------- uma linha para cada coisa
$plano = (powercfg /getactivescheme) | Out-String
$estado = Join-Path $Raiz 'backup\otimizar-estado.txt'
$nosso = if (Test-Path $estado) { (Get-Content $estado | Where-Object { $_ -match '^plano_mexido=(.+)$' } | Select-Object -First 1) -replace '^plano_mexido=', '' }
if ($plano -match '8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c|\((Palco|KV Stage)\b' -or ($nosso -and $plano -match [regex]::Escape($nosso))) {
    $mhz = @([regex]::Matches(((powercfg /qh SCHEME_CURRENT 54533251-82be-4824-96c1-47b60b740d00 75b0ae3f-bce0-45a7-8c89-c9611c25e100) | Out-String), ':\s*0x([0-9a-fA-F]{8})\s*$', 'Multiline') | ForEach-Object { [Convert]::ToInt32($_.Groups[1].Value, 16) })
    $ate = if ($mhz.Count -ge 2) { $mhz[$mhz.Count - 2] } else { 0 }
    Item 'ENERGIA' $(if ($ate) { "alto desempenho, ate $(($ate / 1000).ToString('0.0', [Globalization.CultureInfo]::InvariantCulture)) GHz" } else { 'alto desempenho ligado' }) 0
}
else { Item 'ENERGIA' 'economia de energia ligada: aperte OTIMIZAR' 1 }

$bateria = $null
try { $bateria = Get-CimInstance Win32_Battery -ErrorAction Stop | Select-Object -First 1 } catch { }
if ($bateria -and $bateria.BatteryStatus -eq 1) { Item 'CARREGADOR' 'na bateria o processador fica lento: ligue o carregador' 2 }
else { Item 'CARREGADOR' 'ligado na tomada' 0 }

$t = LerTemperatura
if ($null -eq $t) { Item 'CALOR' 'o Windows nao mostra a temperatura neste PC' 0 }
elseif ($t -ge 90) { Item 'CALOR' "$([Math]::Round($t)) graus, perde velocidade: levante o notebook" 2 }
elseif ($t -ge 80) { Item 'CALOR' "$([Math]::Round($t)) graus: deixe o ar passar por baixo" 1 }
else { Item 'CALOR' "$([Math]::Round($t)) graus" 0 }

$navegadores = 'chrome', 'msedge', 'firefox', 'opera', 'brave', 'vivaldi'
$abertos = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $navegadores -contains $_.ProcessName } | Select-Object -ExpandProperty ProcessName -Unique)
$n = Soma $navegadores
if ($abertos.Count) { Item 'NAVEGADOR' "$($abertos -join ', ') aberto, usa $(Pct $n): feche antes de tocar" ([Math]::Max(1, (PesoDe $n))) }
else { Item 'NAVEGADOR' 'fechado' 0 }

$antivirus = 'MsMpEng', 'MpDefenderCoreService', 'NisSrv', 'MpCmdRun'
$n = Soma $antivirus
if ($mediu) { Item 'ANTIVIRUS' "usa $(Pct $n) agora" (PesoDe $n) } else { Item 'ANTIVIRUS' 'nao deu para medir' 0 }

$update = 'TiWorker', 'TrustedInstaller', 'MoUsoCoreWorker', 'wuauclt'
$n = Soma $update
if (@(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -in 'TiWorker', 'wuauclt' }).Count) { Item 'WINDOWS UPDATE' "trabalhando, usa $(Pct $n): espere terminar" ([Math]::Max(1, (PesoDe $n))) }
else { Item 'WINDOWS UPDATE' 'parado' 0 }

# tarefas suas (nao as do Windows) que rodam de 10 em 10 minutos ou menos
$rapidas = @()
try {
    $rapidas = @(Get-ScheduledTask -ErrorAction Stop | Where-Object { $_.TaskPath -notlike '\Microsoft\*' -and $_.State -ne 'Disabled' } | Where-Object {
        @($_.Triggers | Where-Object { $_.Repetition -and $_.Repetition.Interval } | Where-Object { [Xml.XmlConvert]::ToTimeSpan($_.Repetition.Interval).TotalMinutes -le 10 }).Count
    } | Select-Object -ExpandProperty TaskName)
} catch { }
$arqPausadas = Join-Path $Raiz 'backup\tarefas-pausadas.txt'
$pausadas = if (Test-Path $arqPausadas) { @(Get-Content $arqPausadas -Encoding UTF8 | Where-Object { $_ }) } else { @() }
if ($rapidas.Count) { Item 'TAREFAS AUTOMATICAS' "$($rapidas -join ', ') roda toda hora" 1 }
elseif ($pausadas.Count) { Item 'TAREFAS AUTOMATICAS' "$($pausadas.Count) em pausa ate o KV fechar" 0 }
else { Item 'TAREFAS AUTOMATICAS' 'nenhuma' 0 }

$ja = $navegadores + $antivirus + $update
$outros = @($usa.GetEnumerator() | Where-Object { $ja -notcontains $_.Key -and $_.Key -notlike 'KV*Stage*' } | Sort-Object Value -Descending)
$pesam = @($outros | Where-Object { $_.Value -ge 1.5 } | Select-Object -First 3)
if (-not $mediu) { Item 'OUTROS PROGRAMAS' 'nao deu para medir' 0 }
elseif ($pesam.Count) { Item 'OUTROS PROGRAMAS' (($pesam | ForEach-Object { "$($_.Key) $(Pct $_.Value)" }) -join ', ') (PesoDe $pesam[0].Value) }
else { Item 'OUTROS PROGRAMAS' 'nenhum pesando' 0 }

# ---------------------------------------------------------------- resumo
$pesados = @($itens | Where-Object { $_.p -eq 2 }).Count
$atencao = @($itens | Where-Object { $_.p -eq 1 }).Count
$resumo = if ($pesados) { "$pesados pesando" + $(if ($atencao) { " e $atencao para olhar" }) } elseif ($atencao) { "nada pesado, $atencao para olhar" } else { 'nada pesando: pronto para tocar' }
if (-not $otimizou) { $resumo = "o Windows nao aceitou tudo; $resumo" }
$json = [ordered]@{ hora = (Get-Date).ToString('HH:mm'); otimizado = [int]($Otimizar -and $otimizou); resumo = $resumo; itens = @($itens) } | ConvertTo-Json -Depth 4
if (Test-Path (Split-Path $saida)) {
    # grava ao lado e troca de nome: o KV nunca le pela metade
    [IO.File]::WriteAllText("$saida.novo", $json)
    Move-Item "$saida.novo" $saida -Force
}
foreach ($i in $itens) { Write-Host ('  {0,-8} {1,-20} {2}' -f @('leve', 'atencao', 'PESADO')[$i.p], $i.n, $i.v) -ForegroundColor @('Green', 'Yellow', 'Red')[$i.p] }
Write-Host "  $resumo"
