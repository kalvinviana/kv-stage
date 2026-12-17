<#
KV Stage - atualiza o PC com a versao mais nova do GitHub (roteiro de teste base, passos 1 a 3).

Como rodar (PowerShell, com o HISE e o KV Stage FECHADOS):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Atualizar-KV.ps1

Opcoes:
  -Avx2         usa a kv_nord.dll mais rapida (PCs de 2013 em diante)
  -SemScripts   nao copia os scripts do HISE (so o motor e as ferramentas)
  -SemGit       nao atualiza a pasta do repositorio (C:\KV\kv-stage)
  -Raiz D:\KV   outra pasta do KV (padrao: KV_ROOT ou C:\KV)

O que faz:
  1. Atualiza C:\KV\kv-stage com o main do GitHub (so se nao houver mudancas locais).
  2. Guarda a kv_nord.dll e os scripts atuais em C:\KV\backup\<data-hora>.
  3. Baixa a kv_nord.dll nova do ramo builds e poe em C:\KV\KVStage.
  4. Copia os scripts de kv-stage\hise\Scripts para C:\KV\KVStage\Scripts.
  5. Baixa as ferramentas de teste para C:\KV\ferramentas.
  6. Mostra a versao baixada e avisa se o no do HISE precisa ser recompilado.
Nada e apagado: o que foi trocado fica no backup.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$Avx2,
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
$origem = if ($Avx2) { 'kv-nord/avx2/kv_nord.dll' } else { 'kv-nord/kv_nord.dll' }
try { Baixar $origem $dll } catch { Parar "nao consegui baixar a kv_nord.dll ($($_.Exception.Message)); a antiga continua no lugar" }
$versao = (Invoke-WebRequest -UseBasicParsing -Uri "$Base/kv-nord/versao.txt").Content.Trim()
Ok "kv_nord.dll trocada: $versao$(if ($Avx2) { ' (AVX2)' })"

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

# 5. Ferramentas de teste
Passo "Baixando as ferramentas de teste para $Ferramentas"
New-Item -ItemType Directory -Force $Ferramentas | Out-Null
foreach ($f in 'kv-engine-teste.exe', 'kv-bench.exe', 'kv-golden.exe', 'kv-aliasing.exe', 'kv-nord-info.exe', 'kv-nord-teste.exe') {
    try { Baixar "kv-nord/$f" (Join-Path $Ferramentas $f); Ok $f } catch { Aviso "$f nao baixou ($($_.Exception.Message))" }
}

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
