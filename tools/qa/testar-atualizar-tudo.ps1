# Testa o build\Atualizar-Tudo.ps1 inteiro num Windows de verdade (PowerShell 5.1), numa pasta temporaria
# que imita o C:\KV: um "GitHub" local (repositorio e ramo builds) e um HISE e um KVStage.exe de mentira.
# O que ele prova: a ordem dos passos, o que e pulado, o que e copiado e o que acontece quando algo falha.
# O que ele nao prova: o HISE e o Visual Studio de verdade (so o PC tem).
# Uso: powershell -ExecutionPolicy Bypass -File tools\qa\testar-atualizar-tudo.ps1
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$fonte = (Get-Item (Join-Path $PSScriptRoot '..\..')).FullName
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('kv-tudo-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$raiz = Join-Path $tmp 'KV'
$origem = Join-Path $tmp 'origem'
$builds = Join-Path $tmp 'builds'
$chamadas = Join-Path $tmp 'chamadas.txt'
$KV = Join-Path $raiz 'KVStage'
$exe = Join-Path $KV 'Binaries\Compiled\App\KVStage.exe'
foreach ($p in $origem, "$builds\kv-nord\avx2", "$KV\XmlPresetBackups", "$KV\Images\kv", "$KV\DspNetworks\Binaries\dll\Dynamic Library", "$KV\Binaries\Compiled\App", "$KV\kvnord", "$raiz\backup") { New-Item -ItemType Directory -Force $p | Out-Null }
$env:KV_ROOT = $raiz
$env:KV_TESTE_CHAMADAS = $chamadas
$env:KV_TESTE_FALHA = ''
$falhas = 0
function Confere($texto, $ok) {
    if ($ok) { Write-Host "  ok      $texto" -ForegroundColor Green } else { Write-Host "  FALHOU  $texto" -ForegroundColor Red; $script:falhas++ }
}
function Git { $ErrorActionPreference = 'Continue'; & git.exe @args 2>&1 | Out-Null; if ($LASTEXITCODE -ne 0) { throw "git $args" } }
function Chamadas { if (Test-Path $chamadas) { @(Get-Content $chamadas) } else { @() } }

# programas de mentira
$csHise = @'
using System; using System.IO; using System.Text; using System.Text.RegularExpressions;
class P { static int Main(string[] a) {
  string raiz = Environment.GetEnvironmentVariable("KV_ROOT"), kv = Path.Combine(raiz, "KVStage");
  string proj = Path.Combine(raiz, "projeto-hise.txt"), falha = Environment.GetEnvironmentVariable("KV_TESTE_FALHA");
  if (a[0] == "get_project_folder") { Console.WriteLine("Current project folder:\n" + (File.Exists(proj) ? File.ReadAllText(proj) : "C:\\outro")); return 0; }
  File.AppendAllText(Environment.GetEnvironmentVariable("KV_TESTE_CHAMADAS"), "HISE " + string.Join(" ", a) + "\r\n");
  if (a[0] == "set_project_folder") { File.WriteAllText(proj, a[1].Substring(3)); return 0; }
  bool no = a[0] == "compile_networks";
  string pasta = Path.Combine(kv, no ? "DspNetworks\\Binaries" : "Binaries");
  var nomes = new StringBuilder();
  foreach (Match m in Regex.Matches(File.ReadAllText(Path.Combine(kv, "DspNetworks\\ThirdParty\\kv_engine.h")), "data p\\(\"(\\w+)\"")) nomes.Append(m.Groups[1].Value + "\0");
  File.WriteAllText(Path.Combine(pasta, "nomes.bin"), "\0" + nomes, Encoding.ASCII);
  if (!no) {   // como o HISE de verdade: nao exporta se o projeto salvo nao tem algum parametro
    string xml = File.ReadAllText(Path.Combine(kv, "XmlPresetBackups\\KVStage.xml"));
    foreach (string s in nomes.ToString().Split('\0')) if (s != "" && !xml.Contains(" " + s + "=\"")) { Console.WriteLine("ERROR: Missing parameter: " + s); return 1; }
  }
  string bat = "@echo off\r\ncd /d \"" + pasta + "\"\r\n";
  if (falha == (no ? "no" : "exe")) bat += "echo arquivo.cpp(10): error C2065: erro de mentira\r\nexit 1\r\n";
  if (no) { int n = 1; string d = Path.Combine(pasta, "dll\\Dynamic Library"); while (File.Exists(Path.Combine(d, "KVStage" + (n == 1 ? "" : n.ToString()) + ".dll"))) n++;
    bat += "copy /b nomes.bin+nomes.bin \"dll\\Dynamic Library\\KVStage" + (n == 1 ? "" : n.ToString()) + ".dll\" >nul\r\n"; }
  else bat += "copy /b \"" + Path.Combine(raiz, "programa.exe") + "\"+nomes.bin Compiled\\App\\KVStage.exe >nul\r\n";
  File.WriteAllText(Path.Combine(pasta, "batchCompile.bat"), bat + "pause\r\n");
  return 0; } }
'@
$csPrograma = @'
using System; using System.IO; using System.Windows.Forms;
class P { [STAThread] static void Main() {
  string raiz = Environment.GetEnvironmentVariable("KV_ROOT");
  if (Environment.GetEnvironmentVariable("KV_TESTE_FALHA") == "abrir") return;
  File.WriteAllText(Path.Combine(raiz, "KVStage\\kvnord\\versao-motor.txt"), File.ReadAllText(Path.Combine(raiz, "ferramentas\\versao.txt")).Replace("KV Stage", "motor"));
  Application.Run(new Form()); } }
'@
$hise = Join-Path $raiz 'hise410\projects\standalone\Builds\VisualStudio2022\x64\Release\App\HISE.exe'
New-Item -ItemType Directory -Force (Split-Path $hise) | Out-Null
Add-Type -TypeDefinition $csHise -OutputAssembly $hise -OutputType ConsoleApplication
Add-Type -TypeDefinition $csPrograma -OutputAssembly (Join-Path $raiz 'programa.exe') -OutputType WindowsApplication -ReferencedAssemblies System.Windows.Forms
Add-Type -TypeDefinition 'class C { static int Main() { System.Console.WriteLine("avx2: sim"); return 0; } }' -OutputAssembly "$builds\kv-nord\kv-cpu.exe" -OutputType ConsoleApplication

# o "GitHub": os scripts de verdade, menos os dois que medem e mexem no Windows
foreach ($p in 'build', 'hise', '.gitattributes') { Copy-Item -Recurse (Join-Path $fonte $p) $origem }
New-Item -ItemType Directory -Force "$origem\tools\kv-nord" | Out-Null
Set-Content "$origem\tools\kv-nord\versao.txt" '1'
Set-Content -Encoding ASCII "$origem\build\Testar-KV.ps1" 'param([string]$Raiz, [switch]$Rapido, [switch]$Limpar, [switch]$SemPerguntar)
Add-Content $env:KV_TESTE_CHAMADAS "TESTAR rapido=$Rapido limpar=$Limpar semperguntar=$SemPerguntar"
Set-Content "$Raiz\testes\relatorio.txt" "RESUMO: 9 OK, 0 ATENCAO, 0 FALHOU"
if ($env:KV_TESTE_SAIU) { git -C $env:KV_TESTE_SAIU commit -q --allow-empty -m "saiu no meio"; Set-Content -Encoding ASCII "$env:KV_TESTE_SAIU\..\builds\kv-nord\versao.txt" "KV Stage 9.9.9  build 99 (abcdef0)" }'
Set-Content -Encoding ASCII "$origem\build\Otimizar-Windows.ps1" 'param([string]$Raiz, [string]$Exe)
Add-Content $env:KV_TESTE_CHAMADAS "OTIMIZAR"'
Git init -q -b main $origem
Git -C $origem config user.name teste
Git -C $origem config user.email teste@example.com
function Commit($texto) { Git -C $origem add -A; Git -C $origem commit -q -m $texto; (& git.exe -C $origem rev-parse --short=7 HEAD).Trim() }
$script:rodada = 0
function Publicar($sha) { $script:rodada++; Set-Content -Encoding ASCII "$builds\kv-nord\versao.txt" "KV Stage 9.9.9  build $script:rodada ($sha)" }
$cheio = 'x' * 2000
foreach ($f in 'kv_nord.dll', 'avx2\kv_nord.dll', 'avx2\kv-golden.exe', 'avx2\kv-bench.exe', 'golden-ref.txt', 'kv-engine-teste.exe', 'kv-bench.exe', 'kv-golden.exe', 'kv-aliasing.exe', 'kv-nord-info.exe', 'kv-nord-teste.exe') { Set-Content "$builds\kv-nord\$f" $cheio }
Publicar (Commit 'primeira')
Git clone -q $origem (Join-Path $raiz 'kv-stage')
# projeto salvo por uma versao antiga: so tem dois parametros, um deles com valor mudado
Set-Content -Encoding ASCII "$KV\XmlPresetBackups\KVStage.xml" '<?xml version="1.0"?><Processor Type="SynthChain" ID="KVStage"><Processor Type="Hardcoded Master FX" ID="HardcodedMasterFX1"
  Network="kv_engine" CarregarPiano="7.0" MasterGain="0.69"><EditorStates/></Processor></Processor>'
Set-Content "$KV\Images\kv\bg.png" 'imagem antiga'

$porta = 8000 + (Get-Random -Maximum 900)
$servidor = Start-Process python -ArgumentList '-m', 'http.server', $porta, '--bind', '127.0.0.1', '--directory', "`"$builds`"" -PassThru -WindowStyle Hidden
$env:KV_BUILDS_URL = "http://127.0.0.1:$porta"
Start-Sleep -Seconds 2

function Rodar {
    $ErrorActionPreference = 'Continue'
    Remove-Item $chamadas -ErrorAction SilentlyContinue
    $script:saida = @(& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $raiz 'kv-stage\build\Atualizar-Tudo.ps1') -Raiz $raiz @args 2>&1 | ForEach-Object { "$_" })
    $script:codigo = $LASTEXITCODE
}
function Mostrar { if ($script:falhas -gt $script:antes) { $script:saida | ForEach-Object { Write-Host "      | $_" } } ; $script:antes = $script:falhas }
$antes = 0

try {
    Write-Host '1. -SoVer num PC desatualizado: mostra e nao muda nada'
    Rodar -SoVer
    Confere 'sai com 1' ($codigo -eq 1)
    Confere 'nao copiou os scripts' (-not (Test-Path "$KV\Scripts"))
    Confere 'nao chamou o HISE' (@(Chamadas).Count -eq 0)
    Mostrar

    Write-Host '2. Tudo, do zero'
    Rodar -SemPerguntar -Rapido
    $c = @(Chamadas)
    Confere 'sai com 0' ($codigo -eq 0)
    Confere 'ordem: projeto, no, exe, testes, otimizar' (($c -join '|') -match '^HISE set_project_folder.*\|HISE compile_networks -c:Release\|HISE export_ci XmlPresetBackups/KVStage.xml -t:standalone -a:x64\|TESTAR rapido=True limpar=True semperguntar=True\|OTIMIZAR$')
    Confere 'KVStage.exe gerado' (Test-Path $exe)
    $x = [xml](Get-Content "$KV\XmlPresetBackups\KVStage.xml" -Raw)
    $fx = $x.Processor.Processor
    Confere 'projeto completado sem mudar o que ja tinha' ($fx.MasterGain -eq '0.69' -and $fx.PianoOn -eq '1.0' -and $fx.Attributes.Count -gt 1000)
    Confere 'projeto antigo no backup' (@(Get-ChildItem -Recurse "$raiz\backup" -Filter KVStage.xml).Count -eq 1)
    Confere 'imagem do painel trocada' ((Get-Item "$KV\Images\kv\bg.png").Length -gt 1000)
    Confere 'imagem antiga no backup' (@(Get-ChildItem -Recurse "$raiz\backup" -Filter bg.png).Count -eq 1)
    Confere 'o programa que abriu para conferir foi fechado' (@(Get-Process KVStage -ErrorAction SilentlyContinue).Count -eq 0)
    Confere 'resumo gravado, sem pendencia' ((Get-Content "$raiz\testes\atualizar-tudo.txt" -Raw) -notmatch 'PENDENTE|PAROU')
    Mostrar

    Write-Host '3. -SoVer depois: nada pendente'
    Rodar -SoVer
    Confere 'sai com 0' ($codigo -eq 0)
    Mostrar

    Write-Host '4. De novo, sem novidade: nao recompila'
    Rodar -SemPerguntar -NaoAbrir
    Confere 'sai com 0' ($codigo -eq 0)
    Confere 'so testou' ((@(Chamadas) -join '|') -eq 'TESTAR rapido=False limpar=True semperguntar=True')
    Mostrar

    Write-Host '5. Mudou so um script da tela, e o proprio comando: recomeca, gera o .exe e nao mexe no no'
    Add-Content "$origem\hise\Scripts\KVMotor.js" '// mudou'
    Add-Content "$origem\build\Atualizar-Tudo.ps1" '# mudou'
    Publicar (Commit 'script')
    Rodar -SemPerguntar -SemTestar -NaoAbrir
    Confere 'sai com 0' ($codigo -eq 0)
    Confere 'recomecou com a versao nova' (($saida -join "`n") -match 'recomecando')
    Confere 'so o .exe' ((@(Chamadas) -join '|') -match '^HISE export_ci[^|]*$')
    Mostrar

    Write-Host '6. O GitHub ainda nao gerou a dll: para antes de trocar qualquer coisa'
    Add-Content "$origem\tools\kv-nord\versao.txt" '2'
    Add-Content "$origem\hise\Scripts\KVMotor.js" '// so com a dll nova'
    $h = "$origem\hise\DspNetworks\ThirdParty\kv_engine.h"
    Add-Content $h "`r`n// parameter::data p(`"ParametroDeTeste`", { 0.0, 1.0, 0.0 }); p.setDefaultValue(0.5);"
    $sha = Commit 'motor'
    Git -C (Join-Path $raiz 'kv-stage') pull -q --ff-only origin main
    $ErrorActionPreference = 'Continue'
    $saida = @(& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $raiz 'kv-stage\build\Atualizar-KV.ps1') -Raiz $raiz -SemEsperar 2>&1 | ForEach-Object { "$_" })
    $codigo = $LASTEXITCODE
    $ErrorActionPreference = 'Stop'
    Confere 'sai com 1' ($codigo -eq 1)
    Confere 'nao copiou o script novo' ((Get-Content "$KV\Scripts\KVMotor.js" -Raw) -notmatch 'so com a dll nova')
    Mostrar

    Write-Host '7. A dll saiu, mas a compilacao do no falha: para e mostra o erro'
    Publicar $sha
    $env:KV_TESTE_FALHA = 'no'
    Rodar -SemPerguntar -SemTestar -NaoAbrir
    Confere 'sai com 1' ($codigo -eq 1)
    Confere 'mostra o erro do compilador' (($saida -join "`n") -match 'error C2065')
    Confere 'nao tentou gerar o .exe' ((@(Chamadas) -join '|') -notmatch 'export_ci')
    Mostrar

    Write-Host '8. Resolvido: continua de onde parou'
    $env:KV_TESTE_FALHA = ''
    Rodar -SemPerguntar -SemTestar -NaoAbrir
    Confere 'sai com 0' ($codigo -eq 0)
    Confere 'compila o no e o .exe' ((@(Chamadas) -join '|') -match '^HISE compile_networks[^|]*\|HISE export_ci[^|]*$')
    Confere 'parametro novo no projeto, com o valor padrao' ((Get-Content "$KV\XmlPresetBackups\KVStage.xml" -Raw) -match ' ParametroDeTeste="0.5"')
    Confere 'no novo com numero novo' (Test-Path "$KV\DspNetworks\Binaries\dll\Dynamic Library\KVStage2.dll")
    Mostrar

    Write-Host '9. O .exe fecha sozinho ao abrir: avisa'
    # e com backup ja feito neste minuto: tem de criar outro, sem misturar nem parar
    foreach ($i in 0, 1) { New-Item -ItemType Directory -Force ("$raiz\backup\" + (Get-Date).AddMinutes($i).ToString('yyyyMMdd-HHmm') + '\Scripts\Scripts') | Out-Null }
    $env:KV_TESTE_FALHA = 'abrir'
    Rodar -SemPerguntar -SemTestar -NaoAbrir -Refazer
    Confere 'sai com 1' ($codigo -eq 1)
    Confere 'diz o motivo' (($saida -join "`n") -match 'fechou sozinho')
    Mostrar

    Write-Host '10. O GitHub publica outra versao durante os testes: avisa, sem acusar pendencia'
    $env:KV_TESTE_FALHA = ''
    $env:KV_TESTE_SAIU = $origem
    Rodar -SemPerguntar -NaoAbrir
    $env:KV_TESTE_SAIU = ''
    Confere 'sai com 0' ($codigo -eq 0)
    $r = Get-Content "$raiz\testes\atualizar-tudo.txt" -Raw
    Confere 'resumo sem pendencia e com os dois avisos' ($r -notmatch 'PENDENTE' -and $r -match 'build 99' -and $r -match '1 mudanca')
    Rodar -SoVer
    Confere 'o -SoVer seguinte mostra o que falta' ($codigo -eq 1 -and ($saida -join "`n") -match 'PENDENTE  Repositorio')
    Mostrar
} finally {
    Stop-Process -Id $servidor.Id -Force -ErrorAction SilentlyContinue
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
Write-Host ''
if ($falhas) { Write-Host "$falhas conferencia(s) falharam" -ForegroundColor Red; exit 1 }
Write-Host 'Atualizar-Tudo.ps1: tudo certo' -ForegroundColor Green
