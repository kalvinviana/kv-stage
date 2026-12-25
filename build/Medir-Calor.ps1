<#
Medir-Calor.ps1 - compara o calor do notebook com ajustes de energia diferentes, com o KV Stage aberto.

  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Medir-Calor.ps1            mede (uns 27 minutos)
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Medir-Calor.ps1 -Voltar    se parou no meio: volta o plano

O plano de energia de voce nao e editado: os ajustes entram numa copia, apagada no fim.
#>
param([switch]$Voltar, [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }), [int]$SegParado = 90, [int]$SegTocando = 150, [string]$Casos = '')   # -Casos '1|3' mede so esses
$ErrorActionPreference = 'Stop'
$inv = [Globalization.CultureInfo]::InvariantCulture
$Pasta = Join-Path $Raiz 'testes\calor'
$Guardado = Join-Path $Pasta 'plano-original.txt'
$Copia = '4b565374-6167-4500-8000-63616c6f7200'
$Exe = Join-Path $Raiz 'KVStage\Binaries\Compiled\App\KVStage.exe'
$EstadoOtim = Join-Path $Raiz 'backup\otimizar-estado.txt'
$Proc = '54533251-82be-4824-96c1-47b60b740d00'
$MinP = '893dee8e-2bef-41e0-89c6-b55d0929964c'       # estado minimo do processador (%)
$MaxP = 'bc5038f7-23e0-4960-96da-33abaf5935ec'       # estado maximo (%)
$MaxMHz = '75b0ae3f-bce0-45a7-8c89-c9611c25e100'     # frequencia maxima (MHz, 0 = sem limite)
$Refr = '94d3a615-a899-4ac5-ae2b-e4d8f634367f'       # refrigeracao (0 passiva, 1 ativa)
$Epp = '36687f9e-e3a5-4dbf-b1dc-15eb381c6863'        # preferencia desempenho x economia
$Turbo = 'be337238-0d82-4146-a960-4f3749d470c7'

function PlanoAtivo { if (((powercfg /getactivescheme) | Out-String) -match '([0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12})') { return $Matches[1].ToLower() } }
function Existe($g) { return ((powercfg /list) | Out-String).ToLower().Contains($g) }
function Ler($plano, $o) {
    $v = @([regex]::Matches(((powercfg /qh $plano $Proc $o) | Out-String), ':\s*0x([0-9a-fA-F]{8})\s*$', 'Multiline') | ForEach-Object { [Convert]::ToInt64($_.Groups[1].Value, 16) })
    if ($v.Count -ge 2) { return $v[$v.Count - 2] }     # na tomada
    return $null
}
function Gravar($o, $v) { if ($null -ne $v) { powercfg /setacvalueindex $Copia $Proc $o $v | Out-Null } }
function VoltarPlano {
    if (-not (Test-Path $Guardado)) { Write-Host 'nada para voltar'; return }
    $o = (Get-Content $Guardado -Raw).Trim()
    powercfg /setactive $o | Out-Null
    if ((PlanoAtivo) -ne $o) { Write-Host "ATENCAO: nao consegui voltar ao plano $o"; return }
    if (Existe $Copia) { powercfg /delete $Copia | Out-Null }
    Remove-Item $Guardado -Force
    Write-Host "plano de energia de volta: $o"
}
if ($Voltar) { VoltarPlano; exit 0 }

New-Item -ItemType Directory -Force $Pasta | Out-Null
if (Test-Path $Guardado) { throw 'uma medida anterior parou no meio: rode com -Voltar' }
if (@(Get-Process | Where-Object { $_.ProcessName -like 'KV*Stage*' -or $_.ProcessName -like 'HISE*' }).Count) { throw 'feche o KV Stage e o HISE' }
if (Test-Path $EstadoOtim) { throw 'o otimizador ficou ligado: rode Otimizar-Windows.ps1 -Desfazer' }
. (Join-Path $Raiz 'kv-stage\build\Sensores-KV.ps1') -SoFuncoes
if ($null -eq (LerTemperatura)) { throw 'o Windows nao mostrou a temperatura' }
$bench = Join-Path $Raiz 'ferramentas\avx2\kv-bench.exe'
if (-not (Test-Path $bench)) { throw "nao achei $bench" }

$original = PlanoAtivo
$hoje = [ordered]@{ min = (Ler $original $MinP); max = (Ler $original $MaxP); mhz = (Ler $original $MaxMHz); refr = (Ler $original $Refr); epp = (Ler $original $Epp); turbo = (Ler $original $Turbo) }
$saida = New-Object System.Collections.Generic.List[string]
function Diz($t) { $saida.Add($t); Write-Host $t; Set-Content (Join-Path $Pasta 'resultado.txt') $saida -Encoding UTF8 }
Diz ('plano: ' + ((powercfg /getactivescheme) | Out-String).Trim())
Diz ('hoje: ' + (($hoje.Keys | ForEach-Object { "$_=$($hoje[$_])" }) -join '  '))

# cada um muda so o que esta escrito; o resto fica como hoje
if ($null -eq $hoje.mhz) { $hoje.mhz = 0 }
$lista = @(@{ n = '1 como hoje' })
if ($hoje.refr -ne 1) { $lista += @{ n = '2 refrigeracao ativa'; refr = 1 } }
$lista += @{ n = '3 descansa parado'; min = 5; refr = 1 }
$lista += @{ n = '4 limite 2,4 GHz'; min = 5; mhz = 2400; refr = 1 }
$lista += @{ n = '5 limite 2,0 GHz'; min = 5; mhz = 2000; refr = 1 }
$lista += @{ n = '6 como hoje, de novo' }
if ($Casos) { $lista = @($lista | Where-Object { $_.n -match "^($Casos) " }) }

function Velocidade { try { (Get-CimInstance Win32_PerfFormattedData_Counters_ProcessorInformation -Filter "Name='_Total'").PercentProcessorPerformance } catch { $null } }
function Media($l) { $l = @($l | Where-Object { $null -ne $_ }); if ($l.Count) { [Math]::Round(($l | Measure-Object -Average).Average, 1) } }
function Maior($l) { $l = @($l | Where-Object { $null -ne $_ }); if ($l.Count) { [Math]::Round(($l | Measure-Object -Maximum).Maximum, 1) } }

$kv = $null
$linhas = @()
try {
    Set-Content $Guardado $original -Encoding ASCII
    if (Existe $Copia) { powercfg /delete $Copia | Out-Null }
    powercfg /duplicatescheme $original $Copia | Out-Null
    if (-not (Existe $Copia)) { throw 'o Windows nao deixou copiar o plano' }
    # "Palco" no nome: o otimizador do KV Stage mantem este plano ao abrir
    powercfg /changename $Copia 'Palco - teste de calor' | Out-Null
    powercfg /setactive $Copia | Out-Null
    $kv = Start-Process $Exe -WorkingDirectory (Split-Path $Exe) -PassThru
    Start-Sleep -Seconds 60
    if ($kv.HasExited) { throw 'o KV Stage fechou sozinho' }
    if ((PlanoAtivo) -ne $Copia) { throw 'o plano de teste nao ficou ligado depois de abrir o KV Stage' }
    foreach ($c in $lista) {
        $v = @{}; foreach ($k in $hoje.Keys) { $v[$k] = if ($c.ContainsKey($k)) { $c[$k] } else { $hoje[$k] } }
        Gravar $MinP $v.min; Gravar $MaxP $v.max; Gravar $MaxMHz $v.mhz; Gravar $Refr $v.refr; Gravar $Epp $v.epp; Gravar $Turbo $v.turbo
        powercfg /setactive $Copia | Out-Null
        if ($null -ne $v.min -and (Ler $Copia $MinP) -ne $v.min) { throw "o ajuste do minimo nao entrou no caso $($c.n)" }
        $lido = "min=$(Ler $Copia $MinP) max=$(Ler $Copia $MaxP) mhz=$(Ler $Copia $MaxMHz) refr=$(Ler $Copia $Refr)"
        # KV Stage aberto, sem tocar
        $t = @(); $f = @(); $t0 = Get-Date
        while (((Get-Date) - $t0).TotalSeconds -lt $SegParado) {
            Start-Sleep -Seconds 3
            if (((Get-Date) - $t0).TotalSeconds -ge $SegParado - 45) { $t += LerTemperatura; $f += Velocidade }
        }
        $r = [ordered]@{ caso = $c.n; parado_c = (Media $t); parado_max = (Maior $t); parado_veloc_pct = (Media $f) }
        # no ritmo de tocar: 6 s de som do cenario mais pesado a cada 6 s
        $env:KV_BENCH_SEG = '6'; $env:KV_BENCH_FILTRO = 'OS: TUDO + synth A-D'
        $t = @(); $uso = @(); $p99 = @(); $pior = @(); $ghz = @(); $t0 = Get-Date
        while (((Get-Date) - $t0).TotalSeconds -lt $SegTocando) {
            $volta = Get-Date
            $fim = ($volta - $t0).TotalSeconds -ge $SegTocando - 75
            foreach ($l in @(& $bench)) {
                if ($fim -and $l -match '([0-9.]+)% do tempo real.*99% ([0-9.]+)%, pior ([0-9.]+)%; processador a ([0-9.]+) GHz') {
                    $uso += [double]::Parse($Matches[1], $inv); $p99 += [double]::Parse($Matches[2], $inv)
                    $pior += [double]::Parse($Matches[3], $inv); $ghz += [double]::Parse($Matches[4], $inv)
                }
            }
            if ($fim) { $t += LerTemperatura }
            $falta = 6 - ((Get-Date) - $volta).TotalSeconds
            if ($falta -gt 0) { Start-Sleep -Milliseconds ([int]($falta * 1000)) }
            if ($fim) { $t += LerTemperatura }
        }
        $r.tocando_c = Media $t; $r.tocando_max = Maior $t; $r.uso_pct = Media $uso; $r.bloco99_pct = Media $p99
        $r.pior_bloco_pct = Maior $pior; $r.ghz = $(if ($ghz.Count) { [Math]::Round(($ghz | Measure-Object -Average).Average, 2) }); $r.medidas = $uso.Count; $r.ajustes = $lido
        $linhas += [pscustomobject]$r
        Diz ("$(Get-Date -Format 'HH:mm') " + (($r.Keys | ForEach-Object { "$_=$($r[$_])" }) -join '  '))
        if ($kv.HasExited) { throw 'o KV Stage foi fechado no meio' }
        if ((PlanoAtivo) -ne $Copia) { throw 'alguem trocou o plano de energia no meio' }
    }
    $linhas | Export-Csv (Join-Path $Pasta 'resultado.csv') -NoTypeInformation -Encoding UTF8
} catch { Diz "PAROU: $($_.Exception.Message)" }
finally {
    Remove-Item Env:KV_BENCH_SEG, Env:KV_BENCH_FILTRO -ErrorAction SilentlyContinue
    if ($kv -and -not $kv.HasExited) { [void]$kv.CloseMainWindow(); [void]$kv.WaitForExit(15000) }
    # o vigia do otimizador devolve USB e tarefas; so depois o plano de voce volta
    for ($i = 0; $i -lt 40 -and (Test-Path $EstadoOtim); $i++) { Start-Sleep -Seconds 1 }
    VoltarPlano
    Diz "fim: plano $(PlanoAtivo); copia apagada: $(-not (Existe $Copia)); estado do otimizador limpo: $(-not (Test-Path $EstadoOtim)); KV fechado: $(-not $kv -or $kv.HasExited)"
}
