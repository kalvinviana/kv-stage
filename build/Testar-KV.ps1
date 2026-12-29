<#
Testar-KV.ps1 - testa o KV Stage neste PC com um comando so e grava um relatorio.

Uso (no PowerShell):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Testar-KV.ps1

Opcoes:
  -Limpar       antes de medir, fecha o que atrapalha: navegadores, Teams, Discord, Spotify,
                WhatsApp, Steam, OneDrive, Dropbox e Zoom (pergunta antes; o HISE e o KV Stage
                voce fecha), liga o plano Alto desempenho (Otimizar-Windows.ps1 -SemAbrir) e
                espera 20 s. Para voltar o plano de energia: Otimizar-Windows.ps1 -Desfazer
  -SemPerguntar com -Limpar, fecha sem perguntar (o build\Atualizar-Tudo.ps1 pergunta antes, no comeco)
  -Rapido       mede cada cenario de CPU por 2 s (o normal e 4 s) e pula o serrilhado
  -Raiz C:\KV   pasta do KV (padrao: KV_ROOT ou C:\KV)

O que ele faz, em ordem:
  1. Confere as ferramentas (o build\Atualizar-KV.ps1 baixa todas) e o que esta aberto no PC.
  2. Processador: tem AVX2? (kv-cpu.exe)
  3. Som: renderiza os cenarios fixos (e variacoes com a sobreamostragem, 44,1 e 96 kHz e blocos
     de 32 a 512) e compara, bit a bit, com o som oficial que o GitHub publica a cada build
     (golden-ref.txt). Diferente = o motor deste PC nao soa como o oficial.
  4. CPU: mede cada cenario do kv-bench (o mesmo codigo da dll instalada: AVX2 ou comum) e
     compara os nucleos extras soltos (o Windows escolhe) com presos (cada um num nucleo fisico)
     e compara com a rodada anterior. Cada cenario mostra a velocidade do processador e a temperatura
     daquele momento: quando o PC esquenta, ele fica mais lento e a mesma conta gasta mais.
     Depois mede o SIMD com tudo ligado (kv-bench simd tudo) e resume o calor e a ventoinha.
  5. Motor completo: kv-engine-teste (grava 4 WAV para ouvir).
  6. Serrilhado: kv-aliasing (informativo; os numeros sao do projeto, nao dependem do PC).
  7. O diag.txt do KV Stage (o que o programa mediu tocando) e a data do KVStage.exe.

Cada item sai como OK, ATENCAO ou FALHOU, e a linha diz o que fazer. O relatorio fica em
C:\KV\testes\relatorio.txt (o ultimo) e numa pasta com a data, junto com os WAV.
Nao muda nada no KV Stage, nos scripts, na dll nem no Windows.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$Rapido,
    [switch]$Limpar,
    [switch]$SemPerguntar
)
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$Ferramentas = Join-Path $Raiz 'ferramentas'
$Testes = Join-Path $Raiz 'testes'
$KV = Join-Path $Raiz 'KVStage'
$quando = Get-Date
$Pasta = Join-Path $Testes ($quando.ToString('yyyyMMdd-HHmm'))
New-Item -ItemType Directory -Force $Pasta | Out-Null

$linhas = New-Object System.Collections.Generic.List[string]
$resumo = New-Object System.Collections.Generic.List[string]
$conta = @{ 'OK' = 0; 'ATENCAO' = 0; 'FALHOU' = 0 }
$cores = @{ 'OK' = 'Green'; 'ATENCAO' = 'Yellow'; 'FALHOU' = 'Red' }

function Escrever($texto, $cor) { Write-Host $texto -ForegroundColor $cor; $linhas.Add($texto) }
function Passo($texto) { Write-Host ''; Write-Host "== $texto" -ForegroundColor Cyan; $linhas.Add(''); $linhas.Add("== $texto") }
function Nota($nivel, $texto) {
    $conta[$nivel]++
    Escrever ('   {0,-8} {1}' -f $nivel, $texto) $cores[$nivel]
    if ($nivel -ne 'OK') { $resumo.Add(('{0,-8} {1}' -f $nivel, $texto)) }
}
function Info($texto) { Escrever "            $texto" 'Gray' }
function Num($s) { [double]::Parse($s, [Globalization.CultureInfo]::InvariantCulture) }
function Fmt($x) { $x.ToString('0.0', [Globalization.CultureInfo]::InvariantCulture) }
# programas que disputam o processador (os nomes exatos: o msedgewebview2 e o chrome-native-host
# sao pecas que outros programas usam por dentro, nao o navegador)
$pesados = @('chrome', 'msedge', 'firefox', 'opera', 'brave', 'vivaldi', 'Teams', 'ms-teams', 'Discord', 'Spotify', 'WhatsApp', 'steam', 'steamwebhelper', 'OneDrive', 'Dropbox', 'Zoom')
function ProgramasPesados { @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -in $pesados }) }
function ProgramasKV { @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like 'HISE*' -or $_.ProcessName -like 'KV*Stage*' }) }
$otimizou = $false
# roda um programa e devolve as linhas (as que ele escreve no stderr tambem, sem parar o teste)
function Rodar($exe) {
    $ErrorActionPreference = 'Continue'
    @(& $exe @args 2>&1 | ForEach-Object { "$_" })
}

# calor e ventoinha: um segundo PowerShell anota a cada 2 s enquanto o teste roda (Sensores-KV.ps1)
$arqSensores = Join-Path $Pasta 'sensores.csv'
$anotador = $null
$temSensores = $false
$scriptSensores = Join-Path $PSScriptRoot 'Sensores-KV.ps1'
if (Test-Path $scriptSensores) {
    try {
        . $scriptSensores -SoFuncoes
        $temSensores = $true
        $anotador = Start-Process -PassThru -WindowStyle Hidden (Get-Process -Id $PID).Path -ArgumentList @('-NoProfile', '-ExecutionPolicy', 'Bypass', '-File', "`"$scriptSensores`"", '-Arquivo', "`"$arqSensores`"", '-Pai', "$PID")
    } catch { }
}

# os programas escrevem em UTF-8 (acentos)
$encAntigo = [Console]::OutputEncoding
[Console]::OutputEncoding = [Text.Encoding]::UTF8
foreach ($v in 'KV_GOLDEN_OS', 'KV_BENCH_FILTRO', 'KV_BENCH_SEG', 'KV_BENCH_CSV', 'KV_BENCH_VOLTAS') { Remove-Item "Env:$v" -ErrorAction SilentlyContinue }

try {
    $versaoFerr = ''
    $arqVersao = Join-Path $Ferramentas 'versao.txt'
    if (Test-Path $arqVersao) { $versaoFerr = (Get-Content $arqVersao -Raw).Trim() }
    $win = ''
    try { $os = Get-CimInstance Win32_OperatingSystem; $win = "$($os.Caption) ($($os.Version))" } catch { }
    Escrever "KV Stage - teste do PC ($($quando.ToString('dd/MM/yyyy HH:mm')))" 'White'
    Escrever "Computador: $env:COMPUTERNAME  $win" 'White'
    if ($versaoFerr) { Escrever "Ferramentas: $versaoFerr" 'White' }
    Write-Host 'Leva uns 9 minutos. Nao precisa mexer no PC enquanto roda.'

    # 1. Ferramentas e programas abertos
    Passo 'Ferramentas e programas abertos'
    $faltam = @('kv-cpu.exe', 'kv-golden.exe', 'kv-bench.exe', 'kv-engine-teste.exe', 'kv-aliasing.exe') | Where-Object { -not (Test-Path (Join-Path $Ferramentas $_)) }
    if ($faltam) {
        Nota 'FALHOU' ("faltam em ${Ferramentas}: " + ($faltam -join ', ') + '. Rode o build\Atualizar-KV.ps1 e teste de novo.')
        throw 'sem ferramentas'
    }
    Nota 'OK' "ferramentas em $Ferramentas"

    if ($Limpar) {
        Passo 'Limpando o PC antes de medir'
        if (@(ProgramasKV).Count -and -not $SemPerguntar) {
            Write-Host '   O HISE ou o KV Stage esta aberto. Feche voce mesmo (pode ter algo sem salvar) e aperte Enter.' -ForegroundColor Yellow
            [void](Read-Host '   Enter para continuar')
        }
        $lista = @(ProgramasPesados)
        if ($lista.Count) {
            $nomes = ($lista | ForEach-Object { $_.ProcessName } | Sort-Object -Unique) -join ', '
            Write-Host "   Vou fechar: $nomes" -ForegroundColor Yellow
            Write-Host '   Salve o que precisar antes. O navegador fecha inteiro, inclusive a conversa com o Claude: o teste' -ForegroundColor Yellow
            Write-Host '   continua sozinho e o relatorio fica em C:\KV\testes\relatorio.txt. O Chrome e o Edge oferecem reabrir as abas.' -ForegroundColor Yellow
            $r = if ($SemPerguntar) { '' } else { Read-Host '   Enter para fechar (ou N e Enter para nao fechar nada)' }
            if ($r -notmatch '^[nN]') {
                foreach ($p in $lista) { try { if ($p.MainWindowHandle -ne [IntPtr]::Zero) { [void]$p.CloseMainWindow() } } catch { } }
                $limite = (Get-Date).AddSeconds(10)
                while (@(ProgramasPesados).Count -and (Get-Date) -lt $limite) { Start-Sleep -Milliseconds 500 }
                foreach ($p in @(ProgramasPesados)) { try { Stop-Process -Id $p.Id -Force -ErrorAction Stop } catch { } }
                # o Windows leva alguns segundos para tirar da lista os processos fechados
                $limite = (Get-Date).AddSeconds(15)
                while (@(ProgramasPesados).Count -and (Get-Date) -lt $limite) { Start-Sleep -Milliseconds 500 }
                $resto = @(ProgramasPesados)
                if ($resto.Count) { Info ('ainda abertos depois de 15 s: ' + (($resto | ForEach-Object { $_.ProcessName } | Sort-Object -Unique) -join ', ') + ' (feche voce mesmo e rode o teste de novo)') }
                else { Info "fechados: $nomes" }
            } else { Info 'voce escolheu nao fechar nada' }
        } else { Info 'nenhum navegador ou programa pesado aberto' }
        $otim = Join-Path $PSScriptRoot 'Otimizar-Windows.ps1'
        if (Test-Path $otim) {
            Info 'plano de energia Alto desempenho e USB sem economia (Otimizar-Windows.ps1 -SemAbrir)'
            try { & powershell -NoProfile -ExecutionPolicy Bypass -File $otim -SemAbrir -Raiz $Raiz | Out-Null; $otimizou = ($LASTEXITCODE -eq 0); if (-not $otimizou) { Info 'o Otimizar-Windows.ps1 parou no meio (rode ele sozinho para ver o motivo)' } } catch { Info "o Otimizar-Windows.ps1 nao rodou: $($_.Exception.Message)" }
        }
        Write-Host '   Esperando 20 s para o Windows se acalmar...'
        Start-Sleep -Seconds 20
    }

    $abertos = @(@(ProgramasPesados) + @(ProgramasKV) | ForEach-Object { $_.ProcessName } | Sort-Object -Unique)
    if ($abertos.Count) { Nota 'ATENCAO' ("abertos: " + ($abertos -join ', ') + '. As medidas de CPU saem mais altas; feche e teste de novo, ou rode o teste com -Limpar.') }
    else { Nota 'OK' 'nenhum navegador, HISE, KV Stage ou programa pesado aberto (as medidas de CPU valem)' }
    if (@(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -in @('TiWorker', 'TrustedInstaller', 'MoUsoCoreWorker', 'wuauclt') }).Count) {
        Nota 'ATENCAO' 'o Windows Update esta trabalhando agora: as medidas de CPU saem mais altas. Espere ele terminar e teste de novo.'
    }
    try {
        $bateria = Get-CimInstance -ClassName Win32_Battery -ErrorAction Stop | Select-Object -First 1
        if ($bateria -and $bateria.BatteryStatus -eq 1) { Nota 'ATENCAO' 'o notebook esta na bateria: o processador fica mais lento. Ligue o carregador e teste de novo.' }
        elseif ($bateria) { Info 'carregador ligado' }
    } catch { }

    # 2. Processador
    Passo 'Processador'
    $cpuNome = 'processador'
    try { $cpuNome = ((Get-CimInstance Win32_Processor | Select-Object -First 1).Name).Trim() } catch { }
    $respCpu = ((Rodar (Join-Path $Ferramentas 'kv-cpu.exe')) -join ' ').Trim()
    $temAvx2 = ($LASTEXITCODE -eq 0)
    $pastaMedir = $Ferramentas
    if ($temAvx2 -and (Test-Path (Join-Path $Ferramentas 'avx2\kv-bench.exe')) -and (Test-Path (Join-Path $Ferramentas 'avx2\kv-golden.exe'))) {
        $pastaMedir = Join-Path $Ferramentas 'avx2'
        Nota 'OK' "$cpuNome; $respCpu (as medidas usam as ferramentas AVX2, o mesmo codigo da dll AVX2)"
    } elseif ($temAvx2) {
        Nota 'ATENCAO' "$cpuNome; $respCpu, mas faltam as ferramentas AVX2 em $Ferramentas\avx2: rode o build\Atualizar-KV.ps1 (por enquanto mede com as comuns)"
    } else {
        Nota 'OK' "$cpuNome; $respCpu (o KV usa a dll comum, as medidas tambem)"
    }
    $dllPC = Join-Path $KV 'kv_nord.dll'
    if (Test-Path $dllPC) { Info "dll instalada: $dllPC ($((Get-Item $dllPC).LastWriteTime.ToString('dd/MM/yyyy HH:mm')))" }
    $fixosUsuario = [Environment]::GetEnvironmentVariable('KV_NUCLEOS_FIXOS', 'User')
    if ($fixosUsuario -match '^(1|sim)$') { Info 'KV_NUCLEOS_FIXOS ligado: o KV Stage prende cada nucleo extra num nucleo fisico' }
    else { Info 'nucleos extras soltos (o Windows escolhe onde rodam; KV_NUCLEOS_FIXOS desligado)' }

    # 3. Som igual ao oficial
    Passo 'Som: comparando com o som oficial do GitHub (bit a bit)'
    $ref = Join-Path $Ferramentas 'golden-ref.txt'
    $t0 = Get-Date
    $totalRef = 0
    if (Test-Path $ref) { $totalRef = @(Get-Content $ref).Count }
    $feitos = 0
    # aqui sem o Rodar, para mostrar o andamento enquanto o kv-golden calcula
    $exeGolden = Join-Path $pastaMedir 'kv-golden.exe'
    $saidaGolden = @(& { $ErrorActionPreference = 'Continue'; & $exeGolden hashes 2>&1 } | ForEach-Object {
        $linha = "$_"
        if ($linha -match '^\S+ [0-9a-f]{16}$') {
            $feitos++
            if ($feitos % 5 -eq 0) { Write-Host -NoNewline ("`r            calculando o som: $feitos" + $(if ($totalRef) { " de $totalRef" } else { '' }) + ' cenarios') }
            $linha
        }
    })
    Write-Host ("`r" + (' ' * 60) + "`r") -NoNewline
    $saidaGolden | Set-Content -Encoding UTF8 (Join-Path $Pasta 'som-assinaturas.txt')
    $seg = [int]((Get-Date) - $t0).TotalSeconds
    if ($LASTEXITCODE -ne 0 -or $saidaGolden.Count -eq 0) {
        Nota 'FALHOU' 'o kv-golden nao rodou ate o fim (mande este relatorio no chat)'
    } elseif (-not (Test-Path $ref)) {
        Nota 'ATENCAO' "$($saidaGolden.Count) cenarios renderizados, mas falta a referencia golden-ref.txt: rode o build\Atualizar-KV.ps1"
    } else {
        $oficial = @{}
        foreach ($l in Get-Content $ref) { $p = $l.Trim() -split '\s+'; if ($p.Count -eq 2) { $oficial[$p[0]] = $p[1] } }
        $iguais = 0; $difs = @(); $novos = @()
        foreach ($l in $saidaGolden) {
            $p = $l.Trim() -split '\s+'
            if ($p.Count -ne 2) { continue }
            if (-not $oficial.ContainsKey($p[0])) { $novos += $p[0] }
            elseif ($oficial[$p[0]] -eq $p[1]) { $iguais++ }
            else { $difs += $p[0] }
        }
        $total = $saidaGolden.Count
        if ($difs.Count -eq 0 -and $novos.Count -eq 0) {
            Nota 'OK' "$iguais de $total cenarios iguais bit a bit ao som oficial ($seg s)"
        } else {
            $quais = (($difs + $novos) | Select-Object -First 8) -join ', '
            Nota 'FALHOU' "$($difs.Count + $novos.Count) de $total cenarios com som diferente do oficial ($quais). Rode o build\Atualizar-KV.ps1 e teste de novo; se continuar, mande este relatorio no chat."
        }
    }

    # 4. CPU por cenario
    $segBench = if ($Rapido) { 2 } else { 4 }
    Passo "CPU: cada cenario do kv-bench ($segBench s cada; % do tempo real com os nucleos que o motor usa, 100% = gastou o tempo todo)"
    $env:KV_BENCH_SEG = "$segBench"
    # a hora em que cada linha chega diz quando o cenario rodou (para juntar com a temperatura)
    $horaDaLinha = @{}
    $antesDaLinha = [int64]([DateTime]::UtcNow - [DateTime]'1970-01-01').TotalMilliseconds
    # (sem o Rodar, que so devolve as linhas quando o programa acaba)
    $exeBench = Join-Path $pastaMedir 'kv-bench.exe'
    $saidaBench = @(& { $ErrorActionPreference = 'Continue'; & $exeBench 2>&1 } | ForEach-Object {
        $linha = "$_"
        $agora = [int64]([DateTime]::UtcNow - [DateTime]'1970-01-01').TotalMilliseconds
        $horaDaLinha[$linha] = @($antesDaLinha, $agora)
        $antesDaLinha = $agora
        $linha
    })
    Remove-Item Env:KV_BENCH_SEG -ErrorAction SilentlyContinue
    $saidaBench | Set-Content -Encoding UTF8 (Join-Path $Pasta 'cpu-cenarios.txt')
    $anterior = @{}
    $ghzAnterior = @{}
    $arqAnterior = Join-Path $Testes 'ultimo-cpu.csv'
    $quandoAnterior = ''
    if (Test-Path $arqAnterior) {
        foreach ($r in Import-Csv $arqAnterior) { $anterior[$r.cenario] = Num $r.uso; if ($r.ghz) { $ghzAnterior[$r.cenario] = Num $r.ghz }; $quandoAnterior = $r.quando }
    }
    $medidas = @()
    $sensores = @(if ($temSensores) { LerArquivoSensores $arqSensores })
    foreach ($l in $saidaBench) {
        if ($l -match '^(.+?)\s+([0-9]+\.[0-9]+)% (de um|do tempo)') {
            $m = [pscustomobject]@{ cenario = $Matches[1].Trim(); uso = (Num $Matches[2]); ghz = $null; temp = $null }
            if ($l -match 'processador a ([0-9]+\.[0-9]+) GHz') { $m.ghz = Num $Matches[1] }
            if ($sensores.Count) { $m.temp = NoTrecho $sensores 'temp' $horaDaLinha[$l][0] $horaDaLinha[$l][1] }
            $medidas += $m
        }
    }
    if ($medidas.Count -eq 0) {
        Nota 'FALHOU' 'o kv-bench nao mediu nada (mande este relatorio no chat)'
    } else {
        # TAXA e BLOCO medem outras taxas e blocos menores que os do PC (48 kHz, 480): so informam
        $notas = @($medidas | Where-Object { $_.cenario -notmatch '^(TAXA|BLOCO):' })
        $pesado = $notas | Sort-Object uso -Descending | Select-Object -First 1
        $altos = @($notas | Where-Object { $_.uso -ge 80 })
        $medios = @($notas | Where-Object { $_.uso -ge 50 -and $_.uso -lt 80 })
        $subiu = @()
        $subiuCalor = @()
        foreach ($m in $medidas) {
            $txt = '{0,-55} {1,6}%' -f $m.cenario, (Fmt $m.uso)
            if ($anterior.ContainsKey($m.cenario)) {
                $d = $m.uso - $anterior[$m.cenario]
                $txt += '  ({0}{1} desde a rodada anterior)' -f $(if ($d -ge 0) { '+' } else { '' }), (Fmt $d)
                if ($d -ge 10) {
                    # na velocidade da rodada anterior, quanto daria? Se nao subiria, foi o PC mais lento
                    $igual = $d
                    if ($m.ghz -and $ghzAnterior[$m.cenario]) { $igual = $m.uso * $m.ghz / $ghzAnterior[$m.cenario] - $anterior[$m.cenario] }
                    if ($igual -ge 10) { $subiu += $m.cenario } else { $subiuCalor += $m.cenario }
                }
            }
            if ($m.ghz) { $txt += '  a {0} GHz' -f (Fmt $m.ghz) }
            if ($null -ne $m.temp) { $txt += ', {0:0} C' -f $m.temp }
            Info $txt
        }
        if ($altos.Count) {
            Nota 'FALHOU' ("$($altos.Count) cenario(s) acima de 80%: " + (($altos | ForEach-Object { $_.cenario }) -join '; ') + '. Tocando assim deve chiar: use a SOBREAMOSTRAGEM ECO ou DESLIGADA, feche o navegador e rode o build\Otimizar-Windows.ps1.')
        } elseif ($medios.Count) {
            Nota 'ATENCAO' ("$($medios.Count) cenario(s) entre 50% e 80%: " + (($medios | ForEach-Object { $_.cenario }) -join '; ') + $(if ($Limpar) { '. Da para tocar, com menos folga; se chiar, use a SOBREAMOSTRAGEM ECO nesses casos.' } else { '. Pode chiar com o navegador aberto; feche o navegador e rode o build\Otimizar-Windows.ps1 antes de tocar (ou teste com -Limpar).' }))
        } else {
            Nota 'OK' ("$($notas.Count) cenarios abaixo de 50%; o mais pesado: $($pesado.cenario) com $(Fmt $pesado.uso)%")
        }
        if ($notas.Count -lt $medidas.Count) { Info 'Os cenarios TAXA e BLOCO (outras taxas e blocos menores que os do PC) so informam: nao entram na nota.' }
        if ($subiu.Count) {
            Nota 'ATENCAO' ("ficou 10 pontos ou mais acima da rodada anterior ($quandoAnterior): " + ($subiu -join '; ') + '. Se o PC estava igual (navegador fechado, carregador ligado), mande este relatorio no chat.')
        }
        if ($subiuCalor.Count) {
            Info ("subiram 10 pontos ou mais porque o processador estava mais lento que na rodada anterior, e nao pelo programa: " + ($subiuCalor -join '; '))
        }
        $medidas | ForEach-Object { [pscustomobject]@{ cenario = $_.cenario; uso = (Fmt $_.uso); ghz = $(if ($_.ghz) { $_.ghz.ToString('0.00', [Globalization.CultureInfo]::InvariantCulture) } else { '' }); temp = $(if ($null -ne $_.temp) { Fmt $_.temp } else { '' }); quando = $quando.ToString('dd/MM/yyyy HH:mm') } } | Export-Csv -NoTypeInformation -Encoding UTF8 $arqAnterior
    }

    # 4b. Nucleos extras soltos x presos (KV_NUCLEOS_FIXOS), no cenario do PC mais pesado
    Passo 'Nucleos extras: soltos (o Windows escolhe) x presos (cada um num nucleo fisico)'
    $fixosAntes = $env:KV_NUCLEOS_FIXOS
    $comp = @{ '0' = @(); '1' = @() }
    $env:KV_BENCH_FILTRO = 'PC: TUDO + synth A-D, m'
    $env:KV_BENCH_SEG = "$segBench"
    foreach ($rodada in 1..2) {
        foreach ($modo in '0', '1') {
            $env:KV_NUCLEOS_FIXOS = $modo
            foreach ($l in (Rodar (Join-Path $pastaMedir 'kv-bench.exe'))) {
                if ($l -match '([0-9]+\.[0-9]+)% (de um|do tempo)') { $comp[$modo] += (Num $Matches[1]) }
            }
        }
    }
    Remove-Item Env:KV_BENCH_FILTRO, Env:KV_BENCH_SEG -ErrorAction SilentlyContinue
    if ($null -ne $fixosAntes) { $env:KV_NUCLEOS_FIXOS = $fixosAntes } else { Remove-Item Env:KV_NUCLEOS_FIXOS -ErrorAction SilentlyContinue }
    if ($comp['0'].Count -and $comp['1'].Count) {
        $solto = ($comp['0'] | Measure-Object -Average).Average
        $preso = ($comp['1'] | Measure-Object -Average).Average
        Info ('tudo + synth A-D na maxima, bloco 480 (media de 2 rodadas de cada): soltos {0}%, presos {1}%' -f (Fmt $solto), (Fmt $preso))
        $dif = $solto - $preso
        if ($dif -ge 3) {
            Nota 'OK' ("presos ganharam: $(Fmt $preso)% contra $(Fmt $solto)% soltos. Para o KV Stage usar assim: setx KV_NUCLEOS_FIXOS 1 e abra o KV Stage de novo (para voltar: setx KV_NUCLEOS_FIXOS 0)")
        } elseif ($dif -le -3) {
            Nota 'OK' ("soltos ganharam: $(Fmt $solto)% contra $(Fmt $preso)% presos. Deixe como esta (o Windows escolhe)" + $(if ($fixosUsuario -match '^(1|sim)$') { '; para desligar: setx KV_NUCLEOS_FIXOS 0 e abra o KV Stage de novo' } else { '' }))
        } else {
            Nota 'OK' "empate (diferenca menor que 3 pontos): soltos $(Fmt $solto)%, presos $(Fmt $preso)%. Tanto faz; deixe como esta"
        }
    } else {
        Info 'nao deu para comparar (o kv-bench desta versao nao tem o cenario do PC); rode o build\Atualizar-KV.ps1'
    }

    # 4c. SIMD com tudo ligado: a medida que se repete ate ficar firme
    if (-not $Rapido) {
        Passo 'SIMD com tudo ligado (kv-bench simd tudo; % de um nucleo; margem em pontos)'
        $env:KV_BENCH_CSV = Join-Path $Pasta 'simd.csv'
        $saidaSimd = Rodar (Join-Path $pastaMedir 'kv-bench.exe') simd tudo
        Remove-Item Env:KV_BENCH_CSV -ErrorAction SilentlyContinue
        $saidaSimd | Set-Content -Encoding UTF8 (Join-Path $Pasta 'simd.txt')
        $linhasSimd = @(); $difSimd = @()
        foreach ($l in $saidaSimd) {
            if ($l -match '^(.+?), (desligada|\S+mica|m\S+xima)\s+([0-9]+\.[0-9]+)\s') {
                $linhasSimd += $l
                if ($l -notmatch '\)\s+igual\s') { $difSimd += "$($Matches[1]), $($Matches[2])" }
                Info $l
            } elseif ($l -match '^(TUDO LIGADO|linhas firmes|  com "|velocidade do processador|durou)') { Info $l }
        }
        if ($linhasSimd.Count -eq 0) { Info 'nao deu para medir (o kv-bench desta versao nao tem a medida); rode o build\Atualizar-KV.ps1' }
        elseif ($difSimd.Count) { Nota 'FALHOU' ("o som com o SIMD ficou diferente em: " + ($difSimd -join '; ') + ' (mande este relatorio no chat)') }
        else { Nota 'OK' "som igual, bit a bit, com 1, 4 e 8 notas por vez ($($linhasSimd.Count) cenarios)" }
    }

    # 4d. Calor, velocidade do processador e ventoinha durante o teste
    Passo 'Calor, velocidade do processador e ventoinha'
    $sensores = @(if ($temSensores) { LerArquivoSensores $arqSensores })
    $temps = @($sensores | Where-Object { $null -ne $_.temp } | ForEach-Object { $_.temp })
    $rpms = @($sensores | Where-Object { $null -ne $_.rpm } | ForEach-Object { $_.rpm })
    $velocidades = @($medidas | Where-Object { $_.ghz } | ForEach-Object { $_.ghz })
    $quente = $null
    if ($temps.Count) {
        $e = $temps | Measure-Object -Average -Maximum
        $quente = $e.Maximum
        Info ('temperatura: {0:0} C no comeco, {1:0} C em media, {2:0} C no maximo ({3} leituras)' -f $temps[0], $e.Average, $e.Maximum, $temps.Count)
    } else { Info 'temperatura: este Windows nao mostrou' }
    if ($rpms.Count) {
        $e = $rpms | Measure-Object -Average -Maximum -Minimum
        Info ('ventoinha: de {0:0} a {1:0} RPM, {2:0} em media' -f $e.Minimum, $e.Maximum, $e.Average)
    } else { Info 'ventoinha: o notebook nao mostra a rotacao para o Windows. Para tentar ver, deixe o HWiNFO64 aberto (como ligar: no comeco do build\Sensores-KV.ps1)' }
    if ($velocidades.Count) {
        $e = $velocidades | Measure-Object -Average -Maximum -Minimum
        Info ('velocidade do processador nos cenarios: de {0} a {1} GHz, {2} em media' -f (Fmt $e.Minimum), (Fmt $e.Maximum), (Fmt $e.Average))
        if ($null -ne $quente -and $quente -ge 90 -and $e.Minimum -lt 0.85 * $e.Maximum) {
            Nota 'ATENCAO' ('o PC chegou a {0:0} C e o processador caiu de {1} para {2} GHz: a mesma musica gasta mais quando ele esquenta. Deixe a saida de ar livre (notebook levantado, longe de pano) e, se a ventoinha estiver com po, limpe.' -f $quente, (Fmt $e.Maximum), (Fmt $e.Minimum))
        } elseif ($null -ne $quente) {
            Nota 'OK' 'o calor nao derrubou a velocidade do processador durante o teste'
        }
    }

    # 5. Motor completo
    Passo 'Motor completo (kv-engine-teste, grava 4 WAV)'
    $saidaMotor = Rodar (Join-Path $Ferramentas 'kv-engine-teste.exe') $Pasta
    $usos = @()
    foreach ($l in $saidaMotor) {
        if ($l -match '^(.+?):\s+([0-9]+\.[0-9]+)% (de um|do tempo)') { $usos += (Num $Matches[2]); Info $l }
    }
    $wavs = @(Get-ChildItem $Pasta -Filter *.wav -ErrorAction SilentlyContinue)
    if ($usos.Count -eq 0 -or $wavs.Count -eq 0) {
        Nota 'FALHOU' 'o kv-engine-teste nao terminou (mande este relatorio no chat)'
    } else {
        $maior = ($usos | Measure-Object -Maximum).Maximum
        $nivel = if ($maior -ge 80) { 'FALHOU' } elseif ($maior -ge 50) { 'ATENCAO' } else { 'OK' }
        Nota $nivel "$($wavs.Count) WAV gravados em $Pasta (escute para ver se tem estalo); o mais pesado: $(Fmt $maior)%"
    }

    # 6. Serrilhado
    if (-not $Rapido) {
        Passo 'Serrilhado (kv-aliasing, informativo)'
        $saidaAlias = Rodar (Join-Path $Ferramentas 'kv-aliasing.exe')
        $saidaAlias | Set-Content -Encoding UTF8 (Join-Path $Pasta 'serrilhado.txt')
        if ($saidaAlias.Count -gt 5) { Nota 'OK' "medido e gravado em $Pasta\serrilhado.txt (os numeros sao do projeto, iguais em qualquer PC; servem para comparar versoes)" }
        else { Nota 'ATENCAO' 'o kv-aliasing nao mediu nada (mande este relatorio no chat)' }
    }

    # 7. O que o KV Stage mediu tocando, e o .exe
    Passo 'KV Stage: diag.txt e o programa (.exe)'
    $diag = Join-Path $KV 'kvnord\diag.txt'
    if (-not (Test-Path $diag)) {
        Nota 'ATENCAO' "nao achei $diag. Abra o KV Stage, toque um pouco e teste de novo."
    } else {
        $dt = @(Get-Content $diag)
        $quandoDiag = (Get-Item $diag).LastWriteTime
        Info "diag.txt de $($quandoDiag.ToString('dd/MM/yyyy HH:mm'))"
        $versaoDiag = ($dt | Where-Object { $_ -like 'versao:*' } | Select-Object -First 1)
        $buildFerr = if ($versaoFerr -match 'build (\d+)') { $Matches[1] } else { '' }
        $buildDiag = if ($versaoDiag -and $versaoDiag -match 'build (\d+)') { $Matches[1] } else { '' }
        if (-not $versaoDiag) {
            Nota 'ATENCAO' 'o diag.txt e de um motor antigo (sem a linha versao). Abra o KV Stage, toque um pouco e teste de novo.'
        } elseif ($buildFerr -and $buildDiag -and $buildFerr -ne $buildDiag) {
            Nota 'ATENCAO' "o diag.txt e da build $buildDiag e as ferramentas da build ${buildFerr}: abra o KV Stage, toque um pouco e teste de novo para o diag valer"
        }
        $uso = $dt | Where-Object { $_ -like 'uso do tempo do bloco*' } | Select-Object -First 1
        $tarde = $dt | Where-Object { $_ -like 'blocos que passaram de 100%*' } | Select-Object -First 1
        foreach ($l in $dt) { if ($l -match '^(versao:|processador:|simd:|uso do tempo do bloco|blocos que passaram|trabalhos no ultimo segundo)') { Info $l } }
        if ($uso -match 'medio ([0-9]+\.[0-9]+)%') {
            $media = Num $Matches[1]
            $n = 0; if ($tarde -match ': (\d+)') { $n = [int]$Matches[1] }
            if ($media -ge 80) { Nota 'FALHOU' "tocando, o motor usou em media $(Fmt $media)% do bloco: vai chiar. Use a SOBREAMOSTRAGEM ECO ou DESLIGADA." }
            elseif ($media -ge 50 -or $n -gt 20) { Nota 'ATENCAO' "tocando: media $(Fmt $media)% do bloco e $n bloco(s) acima de 100% desde que abriu. Feche o navegador e rode o build\Otimizar-Windows.ps1 antes de tocar." }
            elseif ($n -gt 0) { Nota 'OK' "tocando: media $(Fmt $media)% do bloco; $n bloco(s) acima de 100% desde que abriu (poucos: pode ter sido ao abrir ou ao trocar de som)" }
            else { Nota 'OK' "tocando: media $(Fmt $media)% do bloco e nenhum bloco acima de 100%" }
        }
    }
    $exe = Join-Path $KV 'Binaries\Compiled\App\KVStage.exe'
    # o script mais novo da pasta (as telas sao varios arquivos)
    $js = @(Get-ChildItem -File (Join-Path $KV 'Scripts') -Filter '*.js' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime | ForEach-Object { $_.FullName }) | Select-Object -Last 1
    if (Test-Path $exe) {
        $dExe = (Get-Item $exe).LastWriteTime
        Info "KVStage.exe de $($dExe.ToString('dd/MM/yyyy HH:mm'))"
        if ($js -and (Get-Item $js).LastWriteTime -gt $dExe.AddMinutes(1)) {
            $dJs = (Get-Item $js).LastWriteTime
            Nota 'ATENCAO' "os scripts sao de $($dJs.ToString('dd/MM/yyyy HH:mm')), mais novos que o KVStage.exe. Se o SETTINGS do programa nao mostra a versao de agora, gere o .exe de novo no HISE: Export > Compile DSP networks as dll, salve, feche e abra o HISE, e Export > Export as Standalone Application."
        } else {
            Nota 'OK' 'o KVStage.exe e mais novo que os scripts'
        }
    } else {
        Nota 'ATENCAO' "nao achei $exe (gere o .exe no HISE)"
    }
} catch {
    if ($_.Exception.Message -ne 'sem ferramentas') { Nota 'FALHOU' "o teste parou: $($_.Exception.Message) (mande este relatorio no chat)" }
} finally {
    if ($anotador) { try { Stop-Process -Id $anotador.Id -Force -ErrorAction Stop } catch { } }
    [Console]::OutputEncoding = $encAntigo
    Remove-Item Env:KV_BENCH_SEG, Env:KV_BENCH_FILTRO -ErrorAction SilentlyContinue
}

# Relatorio: resumo no topo, depois tudo
$topo = New-Object System.Collections.Generic.List[string]
$topo.Add("RESUMO: $($conta['OK']) OK, $($conta['ATENCAO']) ATENCAO, $($conta['FALHOU']) FALHOU")
if ($resumo.Count) { $topo.Add('O que pede atencao (a linha diz o que fazer):'); foreach ($r in $resumo) { $topo.Add("  $r") } }
else { $topo.Add('Tudo certo: nada a fazer.') }
$topo.Add('')
$texto = (@($topo) + @($linhas)) -join "`r`n"
$arqRel = Join-Path $Pasta 'relatorio.txt'
New-Item -ItemType Directory -Force $Testes | Out-Null
Set-Content -Encoding UTF8 -Path $arqRel -Value $texto
Copy-Item -Force $arqRel (Join-Path $Testes 'relatorio.txt')

Write-Host ''
$corFim = if ($conta['FALHOU']) { 'Red' } elseif ($conta['ATENCAO']) { 'Yellow' } else { 'Green' }
foreach ($l in $topo) { Write-Host $l -ForegroundColor $corFim }
Write-Host "Relatorio: $arqRel"
Write-Host "Para abrir: notepad $(Join-Path $Testes 'relatorio.txt')"
if ($otimizou) {
    Write-Host 'O Windows ficou no plano Alto desempenho (bom para tocar). Para voltar como estava:'
    Write-Host '  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Otimizar-Windows.ps1 -Desfazer'
}
