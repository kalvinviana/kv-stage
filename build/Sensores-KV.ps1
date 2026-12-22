<#
Sensores-KV.ps1 - anota o calor do notebook e a rotacao da ventoinha enquanto outra coisa roda.

Uso sozinho (mostra na tela ate o Ctrl+C):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Sensores-KV.ps1

O build\Testar-KV.ps1 abre este script em segundo plano, com -Arquivo, e junta as leituras no relatorio.

De onde vem cada numero (nada precisa de administrador, nada e instalado nem mudado):
  - Temperatura: as zonas termicas que o proprio Windows le (Win32_PerfFormattedData_Counters_
    ThermalZoneInformation). No notebook do KV (Samsung 550XAA) elas acompanham o processador.
  - Ventoinha: a maioria dos notebooks nao mostra a rotacao para o Windows. Ela so aparece se um programa de
    sensores estiver aberto E conseguir ler a ventoinha: o HWiNFO64 (janela Sensors, engrenagem, aba HWiNFO
    Gadget, "Enable reporting to Gadget", e marcar a linha da ventoinha) ou o LibreHardwareMonitor.
A velocidade do processador nao sai daqui: o kv-bench mede em cada cenario.
#>
param(
    [string]$Arquivo = '',      # grava "hora em ms;temperatura;rotacao" (vazio = mostra na tela)
    [int]$Pai = 0,              # para quando este processo fechar
    [int]$Intervalo = 2,        # segundos entre as leituras
    [switch]$SoFuncoes          # so carrega as funcoes (para o Testar-KV.ps1 e os testes)
)

# a zona termica mais quente, em C ($null se o Windows nao mostra)
function LerTemperatura {
    try {
        $c = @(Get-CimInstance Win32_PerfFormattedData_Counters_ThermalZoneInformation -ErrorAction Stop | ForEach-Object {
            if ($_.HighPrecisionTemperature) { $_.HighPrecisionTemperature / 10 - 273.15 } elseif ($_.Temperature) { $_.Temperature - 273.15 }
        } | Where-Object { $_ -gt 5 -and $_ -lt 125 })
        if ($c.Count) { return [Math]::Round(($c | Measure-Object -Maximum).Maximum, 1) }
    } catch { }
    return $null
}
# rotacao da ventoinha mais rapida que um programa de sensores mostra, em RPM ($null se nenhum mostra)
function LerVentoinha($vsb = 'HKCU:\Software\HWiNFO64\VSB') {
    $rpm = @()
    try {
        $p = Get-ItemProperty $vsb -ErrorAction Stop
        foreach ($n in $p.PSObject.Properties) {
            if ($n.Name -match '^Value(\d+)$' -and "$($n.Value)" -match 'RPM') {
                # "2.950 RPM", "2,950 RPM" ou "2950 RPM": rotacao e sempre inteira
                $x = "$($n.Value)" -replace '[^0-9]', ''
                if ($x) { $rpm += [int]$x }
            }
        }
    } catch { }
    if (-not $rpm.Count -and -not $script:semLhm) {
        try {
            $rpm += @(Get-CimInstance -Namespace root/LibreHardwareMonitor -ClassName Sensor -Filter "SensorType='Fan'" -ErrorAction Stop | ForEach-Object { [int]$_.Value })
        } catch { $script:semLhm = $true }   # nao insiste: cada tentativa custa tempo de processador
    }
    if ($rpm.Count) { return ($rpm | Measure-Object -Maximum).Maximum }
    return $null
}
function AgoraMs { [int64]([DateTime]::UtcNow - [DateTime]'1970-01-01').TotalMilliseconds }
# le o arquivo gravado com -Arquivo
function LerArquivoSensores($arquivo) {
    if (-not (Test-Path $arquivo)) { return @() }
    $inv = [Globalization.CultureInfo]::InvariantCulture
    @(Get-Content $arquivo | ForEach-Object {
        $p = $_ -split ';'
        if ($p.Count -eq 3 -and $p[0] -match '^\d+$') {
            [pscustomobject]@{
                ms    = [int64]$p[0]
                temp  = $(if ($p[1]) { [double]::Parse($p[1], $inv) } else { $null })
                rpm   = $(if ($p[2]) { [int]$p[2] } else { $null })
            }
        }
    })
}
# o maior valor (temp ou rpm) entre dois momentos; sem leitura no meio, a mais perto (ate 6 s)
function NoTrecho($leituras, $campo, $de, $ate) {
    $com = @($leituras | Where-Object { $null -ne $_.$campo })
    $dentro = @($com | Where-Object { $_.ms -ge $de -and $_.ms -le $ate })
    if ($dentro.Count) { return ($dentro | Measure-Object -Property $campo -Maximum).Maximum }
    $perto = $com | Sort-Object { [Math]::Min([Math]::Abs($_.ms - $de), [Math]::Abs($_.ms - $ate)) } | Select-Object -First 1
    if ($perto -and [Math]::Min([Math]::Abs($perto.ms - $de), [Math]::Abs($perto.ms - $ate)) -le 6000) { return $perto.$campo }
    return $null
}
if ($SoFuncoes) { return }

# atras de tudo, para nao disputar com o que esta sendo medido
try { (Get-Process -Id $PID).PriorityClass = 'BelowNormal' } catch { }
$inv = [Globalization.CultureInfo]::InvariantCulture
while ($true) {
    $t = LerTemperatura
    $v = LerVentoinha
    $tt = if ($null -ne $t) { $t.ToString('0.0', $inv) } else { '' }
    if ($Arquivo) {
        try { [IO.File]::AppendAllText($Arquivo, "$(AgoraMs);$tt;$v`r`n") } catch { }
        if ($Pai -and -not (Get-Process -Id $Pai -ErrorAction SilentlyContinue)) { break }
    } else {
        Write-Host ('{0}  temperatura {1}  ventoinha {2}' -f (Get-Date).ToString('HH:mm:ss'), $(if ($tt) { "$tt C" } else { 'o Windows nao mostra' }), $(if ($null -ne $v) { "$v RPM" } else { 'nao aparece (ver o comeco deste script)' }))
    }
    Start-Sleep -Seconds $Intervalo
}
