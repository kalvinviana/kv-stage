<#
Testar-KV.ps1 - testa o KV Stage neste PC com um comando so e grava um relatorio.

Uso (no PowerShell):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Testar-KV.ps1

Opcoes:
  -Rapido       mede cada cenario de CPU por 2 s (o normal e 4 s) e pula o serrilhado
  -Raiz C:\KV   pasta do KV (padrao C:\KV)

O que ele faz, em ordem:
  1. Confere as ferramentas (o build\Atualizar-KV.ps1 baixa todas) e o que esta aberto no PC.
  2. Processador: tem AVX2? (kv-cpu.exe)
  3. Som: renderiza os cenarios fixos (e variacoes com a sobreamostragem, 44,1 e 96 kHz e blocos
     de 32 a 512) e compara, bit a bit, com o som oficial que o GitHub publica a cada build
     (golden-ref.txt). Diferente = o motor deste PC nao soa como o oficial.
  4. CPU: mede cada cenario do kv-bench (o mesmo codigo da dll instalada: AVX2 ou comum)
     e compara com a rodada anterior.
  5. Motor completo: kv-engine-teste (grava 4 WAV para ouvir).
  6. Serrilhado: kv-aliasing (informativo; os numeros sao do projeto, nao dependem do PC).
  7. O diag.txt do KV Stage (o que o programa mediu tocando) e a data do KVStage.exe.

Cada item sai como OK, ATENCAO ou FALHOU, e a linha diz o que fazer. O relatorio fica em
C:\KV\testes\relatorio.txt (o ultimo) e numa pasta com a data, junto com os WAV.
Nao muda nada no KV Stage, nos scripts, na dll nem no Windows.
#>
param(
    [string]$Raiz = 'C:\KV',
    [switch]$Rapido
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
# roda um programa e devolve as linhas (as que ele escreve no stderr tambem, sem parar o teste)
function Rodar($exe) {
    $ErrorActionPreference = 'Continue'
    @(& $exe @args 2>&1 | ForEach-Object { "$_" })
}

# os programas escrevem em UTF-8 (acentos)
$encAntigo = [Console]::OutputEncoding
[Console]::OutputEncoding = [Text.Encoding]::UTF8
foreach ($v in 'KV_GOLDEN_OS', 'KV_BENCH_FILTRO', 'KV_BENCH_SEG') { Remove-Item "Env:$v" -ErrorAction SilentlyContinue }

try {
    $versaoFerr = ''
    $arqVersao = Join-Path $Ferramentas 'versao.txt'
    if (Test-Path $arqVersao) { $versaoFerr = (Get-Content $arqVersao -Raw).Trim() }
    $win = ''
    try { $os = Get-CimInstance Win32_OperatingSystem; $win = "$($os.Caption) ($($os.Version))" } catch { }
    Escrever "KV Stage - teste do PC ($($quando.ToString('dd/MM/yyyy HH:mm')))" 'White'
    Escrever "Computador: $env:COMPUTERNAME  $win" 'White'
    if ($versaoFerr) { Escrever "Ferramentas: $versaoFerr" 'White' }
    Write-Host 'Leva uns 5 minutos. Nao precisa mexer no PC enquanto roda.'

    # 1. Ferramentas e programas abertos
    Passo 'Ferramentas e programas abertos'
    $faltam = @('kv-cpu.exe', 'kv-golden.exe', 'kv-bench.exe', 'kv-engine-teste.exe', 'kv-aliasing.exe') | Where-Object { -not (Test-Path (Join-Path $Ferramentas $_)) }
    if ($faltam) {
        Nota 'FALHOU' ("faltam em ${Ferramentas}: " + ($faltam -join ', ') + '. Rode o build\Atualizar-KV.ps1 e teste de novo.')
        throw 'sem ferramentas'
    }
    Nota 'OK' "ferramentas em $Ferramentas"
    $abertos = @(Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -match '^(HISE|KV.*Stage|chrome|msedge|firefox|opera|brave)' } | ForEach-Object { $_.ProcessName } | Sort-Object -Unique)
    if ($abertos) { Nota 'ATENCAO' ("abertos: " + ($abertos -join ', ') + '. As medidas de CPU saem mais altas; feche e teste de novo para comparar.') }
    else { Nota 'OK' 'nenhum navegador nem o HISE/KV Stage aberto (as medidas de CPU valem)' }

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

    # 3. Som igual ao oficial
    Passo 'Som: comparando com o som oficial do GitHub (bit a bit)'
    $ref = Join-Path $Ferramentas 'golden-ref.txt'
    $t0 = Get-Date
    $saidaGolden = @(Rodar (Join-Path $pastaMedir 'kv-golden.exe') hashes | Where-Object { $_ -match '^\S+ [0-9a-f]{16}$' })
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
    Passo "CPU: cada cenario do kv-bench ($segBench s cada; % de um nucleo, 100% = o motor sozinho gastou o tempo todo)"
    $env:KV_BENCH_SEG = "$segBench"
    $saidaBench = Rodar (Join-Path $pastaMedir 'kv-bench.exe')
    Remove-Item Env:KV_BENCH_SEG -ErrorAction SilentlyContinue
    $saidaBench | Set-Content -Encoding UTF8 (Join-Path $Pasta 'cpu-cenarios.txt')
    $anterior = @{}
    $arqAnterior = Join-Path $Testes 'ultimo-cpu.csv'
    $quandoAnterior = ''
    if (Test-Path $arqAnterior) {
        foreach ($r in Import-Csv $arqAnterior) { $anterior[$r.cenario] = Num $r.uso; $quandoAnterior = $r.quando }
    }
    $medidas = @()
    foreach ($l in $saidaBench) {
        if ($l -match '^(.+?)\s+([0-9]+\.[0-9]+)% de um') { $medidas += [pscustomobject]@{ cenario = $Matches[1].Trim(); uso = (Num $Matches[2]) } }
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
        foreach ($m in $medidas) {
            $txt = '{0,-55} {1,6}%' -f $m.cenario, (Fmt $m.uso)
            if ($anterior.ContainsKey($m.cenario)) {
                $d = $m.uso - $anterior[$m.cenario]
                $txt += '  ({0}{1} desde a rodada anterior)' -f $(if ($d -ge 0) { '+' } else { '' }), (Fmt $d)
                if ($d -ge 10) { $subiu += $m.cenario }
            }
            Info $txt
        }
        if ($altos.Count) {
            Nota 'FALHOU' ("$($altos.Count) cenario(s) acima de 80%: " + (($altos | ForEach-Object { $_.cenario }) -join '; ') + '. Tocando assim deve chiar: use a SOBREAMOSTRAGEM ECO ou DESLIGADA, feche o navegador e rode o build\Otimizar-Windows.ps1.')
        } elseif ($medios.Count) {
            Nota 'ATENCAO' ("$($medios.Count) cenario(s) entre 50% e 80%: " + (($medios | ForEach-Object { $_.cenario }) -join '; ') + '. Pode chiar com o navegador aberto; feche o navegador e rode o build\Otimizar-Windows.ps1 antes de tocar.')
        } else {
            Nota 'OK' ("$($notas.Count) cenarios abaixo de 50%; o mais pesado: $($pesado.cenario) com $(Fmt $pesado.uso)%")
        }
        if ($notas.Count -lt $medidas.Count) { Info 'Os cenarios TAXA e BLOCO (outras taxas e blocos menores que os do PC) so informam: nao entram na nota.' }
        if ($subiu.Count) {
            Nota 'ATENCAO' ("ficou 10 pontos ou mais acima da rodada anterior ($quandoAnterior): " + ($subiu -join '; ') + '. Se o PC estava igual (navegador fechado, carregador ligado), mande este relatorio no chat.')
        }
        $medidas | ForEach-Object { [pscustomobject]@{ cenario = $_.cenario; uso = (Fmt $_.uso); quando = $quando.ToString('dd/MM/yyyy HH:mm') } } | Export-Csv -NoTypeInformation -Encoding UTF8 $arqAnterior
    }

    # 5. Motor completo
    Passo 'Motor completo (kv-engine-teste, grava 4 WAV)'
    $saidaMotor = Rodar (Join-Path $Ferramentas 'kv-engine-teste.exe') $Pasta
    $usos = @()
    foreach ($l in $saidaMotor) {
        if ($l -match '^(.+?):\s+([0-9]+\.[0-9]+)% de um') { $usos += (Num $Matches[2]); Info $l }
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
        foreach ($l in $dt) { if ($l -match '^(versao:|processador:|uso do tempo do bloco|blocos que passaram|trabalhos no ultimo segundo)') { Info $l } }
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
    $js = Join-Path $KV 'Scripts\KVMotor.js'
    if (Test-Path $exe) {
        $dExe = (Get-Item $exe).LastWriteTime
        Info "KVStage.exe de $($dExe.ToString('dd/MM/yyyy HH:mm'))"
        if ((Test-Path $js) -and (Get-Item $js).LastWriteTime -gt $dExe.AddMinutes(1)) {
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
    [Console]::OutputEncoding = $encAntigo
    Remove-Item Env:KV_BENCH_SEG -ErrorAction SilentlyContinue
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
