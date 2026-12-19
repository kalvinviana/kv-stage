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
  2. Guarda a kv_nord.dll e os scripts atuais em C:\KV\backup\<data-hora>.
  3. Baixa a kv_nord.dll nova do ramo builds e poe em C:\KV\KVStage (a AVX2 se o
     processador tiver AVX2).
  4. Copia os scripts de kv-stage\hise\Scripts para C:\KV\KVStage\Scripts.
  5. Poe a coluna SYN D antes do EDITAR e do SETTINGS na lista de pecas do projeto do HISE
     (XmlPresetBackups\KVStageUIData\KVStageDesktop.xml), para ela ficar atras dos menus.
  6. Baixa as ferramentas de teste para C:\KV\ferramentas.
  7. Mostra a versao baixada e avisa se o no do HISE precisa ser recompilado.
Nada e apagado: o que foi trocado fica no backup.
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
Passo "Guardando a versao atual em $Backup"
New-Item -ItemType Directory -Force $Backup | Out-Null
$dll = Join-Path $KV 'kv_nord.dll'
if (Test-Path $dll) { Copy-Item $dll $Backup }
$scriptsKV = Join-Path $KV 'Scripts'
if (-not $SemScripts -and (Test-Path $scriptsKV)) { Copy-Item -Recurse $scriptsKV (Join-Path $Backup 'Scripts') }
foreach ($t in 'versao-motor.txt', 'diag.txt') {
    $f = Join-Path (Join-Path $KV 'kvnord') $t
    if (Test-Path $f) { Copy-Item $f $Backup }
}
Ok 'backup feito'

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
    $antigos = Join-Path $Repo 'Scripts'
    $atual = Join-Path $scriptsKV 'KVMotor.js'
    if (-not (Test-Path $novos)) {
        Aviso "nao achei $novos; scripts nao copiados"
    } elseif ((MesmoArquivo $atual (Join-Path $antigos 'KVMotor.js')) -and -not (MesmoArquivo $atual (Join-Path $novos 'KVMotor.js'))) {
        Aviso 'o projeto do PC usa a copia antiga dos scripts (pasta Scripts da raiz). Nao copiei nada: veja a Etapa 1.3 e a decisao 8.10 do plano.'
    } else {
        New-Item -ItemType Directory -Force $scriptsKV | Out-Null
        Copy-Item -Recurse -Force (Join-Path $novos '*') $scriptsKV
        Ok 'scripts copiados (os antigos estao no backup)'
    }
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
                Copy-Item $ui (Join-Path $Backup 'KVStageDesktop.xml')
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

# 6. No do HISE
Passo 'Conferindo o no do motor no HISE'
$noNovo = Join-Path $Repo 'hise\DspNetworks\ThirdParty\kv_engine.h'
$noPC = Join-Path $KV 'DspNetworks\ThirdParty\kv_engine.h'
if ((Test-Path $noNovo) -and (Test-Path $noPC) -and -not (MesmoArquivo $noNovo $noPC)) {
    Aviso 'o no do motor (kv_engine.h) do GitHub e diferente do que esta no projeto. Copie os arquivos de hise\DspNetworks\ThirdParty e, no HISE, use Export > Compile DSP networks as dll.'
} else {
    Ok 'nao precisa recompilar o no por causa do motor'
}

Write-Host ''
Write-Host "PRONTO. Versao baixada: $versao" -ForegroundColor Green
Write-Host "Backup em: $Backup"
Write-Host 'Agora abra o HISE (passo 4 do roteiro) e confira a versao em SETTINGS.'
Write-Host 'Para testar o PC: powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Testar-KV.ps1'
