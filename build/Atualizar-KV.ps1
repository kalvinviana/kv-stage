<#
KV Stage - atualiza o PC com a versao mais nova do GitHub (roteiro de teste base, passos 1 a 3).

Como rodar (PowerShell, com o HISE e o KV Stage FECHADOS):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-KV.ps1

Opcoes:
  -SemAvx2      usa a kv_nord.dll comum mesmo se o processador tiver AVX2
                (sem opcao, o atualizador confere o processador e usa a dll AVX2, mais
                rapida, quando ele tem AVX2; o som das duas e o mesmo)
  -SemScripts   nao copia os scripts do HISE (so o motor e as ferramentas)
  -SemGit       nao atualiza a pasta do repositorio (C:\KV\kv-stage)
  -Raiz D:\KV   outra pasta do KV (padrao: KV_ROOT ou C:\KV)

O que faz:
  1. Atualiza C:\KV\kv-stage com o main do GitHub (so se nao houver mudancas locais).
  2. Guarda a kv_nord.dll e os scripts atuais em C:\KV\backup\<data-hora>. Se o ultimo backup
     ja tem os mesmos arquivos, nao cria outro.
  3. Baixa a kv_nord.dll nova do ramo builds e poe em C:\KV\KVStage (a AVX2 se o
     processador tiver AVX2).
  4. Copia os scripts de kv-stage\hise\Scripts para C:\KV\KVStage\Scripts.
  5. Copia o project_info.xml (a versao) e o codigo do no (kv_engine.h e kv_piano.h), com backup.
  6. Poe a coluna SYN D antes do EDITAR e do SETTINGS na lista de pecas do projeto do HISE
     (XmlPresetBackups\KVStageUIData\KVStageDesktop.xml), para ela ficar atras dos menus.
  7. Corrige no codigo do HISE o X da janela e a abertura com o driver de audio ocupado
     (build\Corrigir-HISE.ps1); vale no proximo export.
  8. Baixa as ferramentas de teste para C:\KV\ferramentas.
  9. Mostra a versao baixada e avisa se o no do HISE precisa ser recompilado.
Nada e apagado: o que foi trocado fica no backup. Para guardar os backups velhos fora do caminho:
build\Organizar-PC.ps1.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$Avx2,
    [switch]$SemAvx2,
    [switch]$SemScripts,
    [switch]$SemGit
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Base = 'https://github.com/kalvinviana/kv-stage/raw/builds'
$Repo = Join-Path $Raiz 'kv-stage'
$KV = Join-Path $Raiz 'KVStage'
$Ferramentas = Join-Path $Raiz 'ferramentas'
$Backup = Join-Path (Join-Path $Raiz 'backup') (Get-Date -Format 'yyyyMMdd-HHmm')

function Passo($texto) { Write-Host ''; Write-Host "== $texto" -ForegroundColor Cyan }
function Ok($texto) { Write-Host "   OK: $texto" -ForegroundColor Green }
function Aviso($texto) { Write-Host "   ATENCAO: $texto" -ForegroundColor Yellow }
function Parar($texto) {
    Write-Host ''
    Write-Host "PAROU: $texto" -ForegroundColor Red
    Write-Host 'Nada foi trocado depois deste ponto. Mande esta tela no chat.'
    exit 1
}

function Baixar($caminho, $destino) {
    $tmp = "$destino.baixando"
    Invoke-WebRequest -UseBasicParsing -Uri "$Base/$caminho" -OutFile $tmp
    if ((Get-Item $tmp).Length -lt 1024) {
        Remove-Item $tmp -Force
        throw "o arquivo $caminho veio vazio"
    }
    Move-Item -Force $tmp $destino
}

function MesmoArquivo($a, $b) {
    (Test-Path $a) -and (Test-Path $b) -and ((Get-FileHash $a).Hash -eq (Get-FileHash $b).Hash)
}

# 0. O HISE e o KV Stage seguram a kv_nord.dll enquanto estao abertos
Passo 'Conferindo se o HISE e o KV Stage estao fechados'
$abertos = Get-Process -ErrorAction SilentlyContinue | Where-Object { $_.ProcessName -like 'HISE*' -or $_.ProcessName -like 'KV*Stage*' }
if ($abertos) { Parar ("feche estes programas e rode de novo: " + (($abertos | ForEach-Object { $_.ProcessName }) -join ', ')) }
if (-not (Test-Path $KV)) { Parar "a pasta $KV nao existe" }
Ok 'fechados'

# 1. Repositorio
if (-not $SemGit) {
    Passo "Atualizando $Repo com o main do GitHub"
    if (-not (Test-Path (Join-Path $Repo '.git'))) { Parar "$Repo nao e um repositorio git" }
    Push-Location $Repo
    try {
        $ramo = (git rev-parse --abbrev-ref HEAD).Trim()
        $mudancas = git status --porcelain
        if ($ramo -ne 'main') { Parar "o repositorio esta no ramo '$ramo', nao no main (veja a Etapa 1.1 do plano)" }
        if ($mudancas) { Parar "o repositorio tem mudancas locais (veja a Etapa 1.1 do plano): $($mudancas -join '; ')" }
        git pull --ff-only origin main
        if ($LASTEXITCODE -ne 0) { Parar 'o git pull falhou' }
        Ok ("main em " + (git log --oneline -1))
    } finally { Pop-Location }
}

# 2. Backup do que vai ser trocado
function MesmaPasta($a, $b) {
    if (-not ((Test-Path $a) -and (Test-Path $b))) { return ((Test-Path $a) -eq (Test-Path $b)) }
    $la = @(Get-ChildItem -Recurse -File $a | ForEach-Object { $_.FullName.Substring($a.Length) + ' ' + (Get-FileHash $_.FullName).Hash } | Sort-Object)
    $lb = @(Get-ChildItem -Recurse -File $b | ForEach-Object { $_.FullName.Substring($b.Length) + ' ' + (Get-FileHash $_.FullName).Hash } | Sort-Object)
    ($la -join '|') -eq ($lb -join '|')
}
function Guardar($arquivo) {
    # so para o que vai mesmo ser trocado; a pasta pode nao existir ainda
    New-Item -ItemType Directory -Force $Backup | Out-Null
    Copy-Item $arquivo $Backup -Force
}
Passo "Guardando a versao atual em $(Join-Path $Raiz 'backup')"
$dll = Join-Path $KV 'kv_nord.dll'
$scriptsKV = Join-Path $KV 'Scripts'
$ultimo = Get-ChildItem -Directory (Join-Path $Raiz 'backup') -ErrorAction SilentlyContinue | Where-Object { $_.Name -match '^\d{8}-\d{4}$' } | Sort-Object Name | Select-Object -Last 1
$igual = $false
if ($ultimo -and (Test-Path $dll)) {
    $igual = MesmoArquivo $dll (Join-Path $ultimo.FullName 'kv_nord.dll')
    if ($igual -and -not $SemScripts) { $igual = MesmaPasta $scriptsKV (Join-Path $ultimo.FullName 'Scripts') }
}
if ($igual) {
    Ok "o backup $($ultimo.Name) ja tem estes arquivos; nao criei outro"
} else {
    New-Item -ItemType Directory -Force $Backup | Out-Null
    if (Test-Path $dll) { Copy-Item $dll $Backup }
    if (-not $SemScripts -and (Test-Path $scriptsKV)) { Copy-Item -Recurse $scriptsKV (Join-Path $Backup 'Scripts') }
    foreach ($t in 'versao-motor.txt', 'diag.txt') {
        $f = Join-Path (Join-Path $KV 'kvnord') $t
        if (Test-Path $f) { Copy-Item $f $Backup }
    }
    Ok "backup feito em $Backup"
}

# 3. Motor
Passo 'Baixando a kv_nord.dll do ramo builds'
# AVX2: a dll feita para processadores com AVX2 (quase todos de 2013 em diante) e mais rapida
# e da o mesmo som bit a bit. Quem responde e o kv-cpu.exe, que pergunta direto ao processador
# (CPUID) e confere se o Windows aceita AVX. O IsProcessorFeaturePresent(40) do Windows so fica
# de reserva: em varias versoes do Windows 10 ele diz "nao" mesmo com AVX2 (aconteceu no i7-8550U).
$temAvx2 = $false
$cpuNome = 'processador'
try { $cpuNome = ((Get-CimInstance Win32_Processor | Select-Object -First 1).Name).Trim() } catch { }
New-Item -ItemType Directory -Force $Ferramentas | Out-Null
$kvCpu = Join-Path $Ferramentas 'kv-cpu.exe'
$respCpu = ''
try {
    Baixar 'kv-nord/kv-cpu.exe' $kvCpu
    $respCpu = ((& $kvCpu) | Out-String).Trim()
    $temAvx2 = ($LASTEXITCODE -eq 0)
} catch {
    try {
        Add-Type -Namespace KV -Name Cpu -MemberDefinition '[DllImport("kernel32.dll")] public static extern bool IsProcessorFeaturePresent(uint f);' -ErrorAction Stop
        $temAvx2 = [KV.Cpu]::IsProcessorFeaturePresent(40)
        $respCpu = "kv-cpu.exe nao rodou; o Windows respondeu avx2: $(if ($temAvx2) { 'sim' } else { 'nao' })"
    } catch { Aviso "nao consegui conferir o AVX2 do processador; usando a dll comum (para forcar: -Avx2)" }
}
if ($respCpu) { Ok "$cpuNome; $respCpu" }
$usarAvx2 = $Avx2 -or ($temAvx2 -and -not $SemAvx2)
if ($Avx2 -and -not $temAvx2) { Aviso 'voce pediu -Avx2, mas o teste diz que o processador nao tem AVX2; se o KV nao abrir, rode de novo com -SemAvx2' }
$origem = if ($usarAvx2) { 'kv-nord/avx2/kv_nord.dll' } else { 'kv-nord/kv_nord.dll' }
try { Baixar $origem $dll } catch { Parar "nao consegui baixar a kv_nord.dll ($($_.Exception.Message)); a antiga continua no lugar" }
$versao = (Invoke-WebRequest -UseBasicParsing -Uri "$Base/kv-nord/versao.txt").Content.Trim()
Ok "kv_nord.dll trocada: $versao$(if ($usarAvx2) { ' (AVX2)' } else { ' (comum)' })"

# 4. Scripts do HISE
if (-not $SemScripts) {
    Passo "Copiando os scripts para $scriptsKV"
    $novos = Join-Path (Join-Path $Repo 'hise') 'Scripts'
    if (-not (Test-Path $novos)) {
        Aviso "nao achei $novos; scripts nao copiados"
    } else {
        New-Item -ItemType Directory -Force $scriptsKV | Out-Null
        Copy-Item -Recurse -Force (Join-Path $novos '*') $scriptsKV
        Ok 'scripts copiados (os antigos estao no backup)'
    }
}

# 4a. Versao do projeto e codigo do no: antes isto era copiado a mao
Passo 'Copiando a versao do projeto e o codigo do no'
$hiseRepo = Join-Path $Repo 'hise'
$pares = @('DspNetworks\ThirdParty\kv_engine.h', 'DspNetworks\ThirdParty\kv_piano.h')
if (-not $SemScripts) { $pares = @('project_info.xml') + $pares }
foreach ($rel in $pares) {
    $novo = Join-Path $hiseRepo $rel
    $atual = Join-Path $KV $rel
    if (-not (Test-Path $novo)) { Aviso "nao achei $novo"; continue }
    if (MesmoArquivo $novo $atual) { Ok "$rel ja esta igual"; continue }
    if (Test-Path $atual) { Guardar $atual }
    New-Item -ItemType Directory -Force (Split-Path $atual) | Out-Null
    Copy-Item -Force $novo $atual
    # a data vira a da copia, para saber depois se o no foi compilado antes ou depois dela
    (Get-Item $atual).LastWriteTime = Get-Date
    Ok "$rel atualizado"
}

# 4b. Ordem das pecas do painel no projeto do HISE: a peca que vem depois na lista fica na frente.
# Pecas que nao estao na lista (as da coluna SYN D, de 17/12) o HISE poe no fim, na frente do SETTINGS.
if (-not $SemScripts) {
    Passo 'Conferindo a ordem das pecas do painel no projeto do HISE'
    $ui = Join-Path $KV 'XmlPresetBackups\KVStageUIData\KVStageDesktop.xml'
    if (-not (Test-Path $ui)) {
        Ok 'o projeto nao guarda lista de pecas; nada a mudar'
    } else {
        $doc = New-Object System.Xml.XmlDocument
        $doc.Load($ui)
        $raizUI = $doc.DocumentElement
        $topo = @($raizUI.ChildNodes | Where-Object { $_.LocalName -eq 'Component' })
        $marco = $topo | Where-Object { $_.GetAttribute('id') -eq 'EditPanel' } | Select-Object -First 1
        if ($null -eq $marco) { $marco = $topo | Where-Object { $_.GetAttribute('id') -eq 'SettingsPanel' } | Select-Object -First 1 }
        if ($null -eq $marco) {
            Ok 'o EDITAR e o SETTINGS nao estao na lista; nada a mudar'
        } else {
            $synD = @(@('ScriptSlider', 'Fader_8'), @('ScriptButton', 'Btn_ON_OFF_8'), @('ScriptButton', 'Led_36'), @('ScriptButton', 'Btn_SELECT_8'), @('ScriptButton', 'Led_37'))
            $mudou = 0
            foreach ($par in $synD) {
                $tipo = $par[0]; $id = $par[1]
                $no = $topo | Where-Object { $_.GetAttribute('id') -eq $id } | Select-Object -First 1
                if ($null -eq $no) {
                    $no = $doc.CreateElement('Component')
                    $no.SetAttribute('type', $tipo)
                    $no.SetAttribute('id', $id)
                    [void]$raizUI.InsertBefore($no, $marco)
                    $mudou++
                } else {
                    $depois = $false
                    $n = $marco.NextSibling
                    while ($n) { if ([object]::ReferenceEquals($n, $no)) { $depois = $true; break }; $n = $n.NextSibling }
                    if ($depois) { [void]$raizUI.InsertBefore($no, $marco); $mudou++ }
                }
            }
            if ($mudou -eq 0) {
                Ok 'a coluna SYN D ja esta antes do EDITAR e do SETTINGS'
            } else {
                Guardar $ui
                $cfg = New-Object System.Xml.XmlWriterSettings
                $cfg.Encoding = New-Object System.Text.UTF8Encoding($false)
                $cfg.Indent = $true
                $cfg.IndentChars = '  '
                $w = [System.Xml.XmlWriter]::Create($ui, $cfg)
                try { $doc.Save($w) } finally { $w.Close() }
                Ok "coluna SYN D posta antes do EDITAR e do SETTINGS ($mudou pecas; o arquivo antigo esta no backup)"
            }
        }
    }
}

# 4c. X da janela e driver ocupado: correcoes no codigo do HISE que entram no KVStage.exe (nao precisa compilar o HISE)
Passo 'Conferindo as correcoes no codigo do HISE (X da janela e driver ocupado)'
$corrigir = Join-Path $PSScriptRoot 'Corrigir-HISE.ps1'
if (-not (Test-Path $corrigir)) {
    Aviso "nao achei $corrigir"
} else {
    try { & $corrigir -Raiz $Raiz } catch { Aviso "nao consegui corrigir ($($_.Exception.Message))" }
}

# 5. Ferramentas de teste
Passo "Baixando as ferramentas de teste para $Ferramentas"
New-Item -ItemType Directory -Force $Ferramentas | Out-Null
foreach ($f in 'kv-engine-teste.exe', 'kv-bench.exe', 'kv-golden.exe', 'kv-aliasing.exe', 'kv-nord-info.exe', 'kv-nord-teste.exe', 'kv-cpu.exe') {
    try { Baixar "kv-nord/$f" (Join-Path $Ferramentas $f); Ok $f } catch { Aviso "$f nao baixou ($($_.Exception.Message))" }
}
# as mesmas ferramentas de medir feitas para AVX2 (o build\Testar-KV.ps1 usa estas quando o
# processador tem AVX2, para medir o mesmo codigo da dll) e a referencia do som oficial
$ferrAvx2 = Join-Path $Ferramentas 'avx2'
New-Item -ItemType Directory -Force $ferrAvx2 | Out-Null
foreach ($f in 'kv-golden.exe', 'kv-bench.exe') {
    try { Baixar "kv-nord/avx2/$f" (Join-Path $ferrAvx2 $f); Ok "avx2\$f" } catch { Aviso "avx2\$f nao baixou ($($_.Exception.Message))" }
}
try { Baixar 'kv-nord/golden-ref.txt' (Join-Path $Ferramentas 'golden-ref.txt'); Ok 'golden-ref.txt (assinaturas do som oficial)' } catch { Aviso "golden-ref.txt nao baixou ($($_.Exception.Message))" }
Set-Content -Encoding ASCII -Path (Join-Path $Ferramentas 'versao.txt') -Value $versao

# 6. No do HISE: compara a data do no compilado com a do codigo
Passo 'Conferindo o no do motor no HISE'
$pastaNo = Join-Path $KV 'DspNetworks\Binaries\dll\Dynamic Library'
$no = Get-ChildItem $pastaNo -Filter 'KVStage*.dll' -ErrorAction SilentlyContinue | Where-Object { $_.Name -match '^KVStage(\d*)\.dll$' } |
    Sort-Object { [int]('0' + ($_.Name -replace '\D', '')) } | Select-Object -Last 1
$codigo = @('kv_engine.h', 'kv_piano.h') | ForEach-Object { Join-Path $KV "DspNetworks\ThirdParty\$_" } | Where-Object { Test-Path $_ } | Get-Item | Sort-Object LastWriteTime | Select-Object -Last 1
$recompilar = $false
if (-not $no) {
    $recompilar = $true
    Aviso 'nao achei o no compilado'
} elseif ($codigo -and $no.LastWriteTime -lt $codigo.LastWriteTime) {
    $recompilar = $true
    Aviso "o no compilado ($($no.Name), $($no.LastWriteTime.ToString('dd/MM HH:mm'))) e mais velho que o codigo ($($codigo.LastWriteTime.ToString('dd/MM HH:mm')))"
} else {
    Ok "o no $($no.Name) foi compilado depois do codigo atual"
}
if ($recompilar) { Aviso 'no HISE, use Export > Compile DSP networks as dll; depois feche e abra o HISE e exporte o KVStage.exe' }

# 7. Sobras na pasta do KV: so confere (grava testes\organizacao.txt); nada e movido aqui
$organizar = Join-Path $PSScriptRoot 'Organizar-PC.ps1'
if (Test-Path $organizar) {
    Passo 'Conferindo a organizacao das pastas'
    try {
        & $organizar -Raiz $Raiz *> $null
        $sobras = (Get-Content (Join-Path $Raiz 'testes\organizacao.txt') | Select-String '^Sobras: (\d+)').Matches[0].Groups[1].Value
        if ($sobras -eq '0') { Ok 'sem sobras' } else { Ok "$sobras sobra(s). Para ver: build\Organizar-PC.ps1; para guardar: build\Organizar-PC.ps1 -Aplicar" }
    } catch { Aviso "nao consegui conferir ($($_.Exception.Message))" }
}

Write-Host ''
Write-Host "PRONTO. Versao baixada: $versao" -ForegroundColor Green
if (Test-Path $Backup) { Write-Host "Backup em: $Backup" }
Write-Host 'Agora abra o HISE (passo 4 do roteiro) e confira a versao em SETTINGS.'
Write-Host 'Para testar o PC: powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Testar-KV.ps1'
