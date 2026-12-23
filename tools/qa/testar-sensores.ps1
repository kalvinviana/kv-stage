# Testa o calor e a velocidade no build\Testar-KV.ps1 e as funcoes do build\Sensores-KV.ps1, com programas de
# mentira numa pasta temporaria: uma rodada com o PC frio e outra com ele quente. Prova as contas e as frases
# do relatorio; nao prova o que cada notebook mostra (isso so no PC).
# Uso: powershell -ExecutionPolicy Bypass -File tools\qa\testar-sensores.ps1
$ErrorActionPreference = 'Stop'
$fonte = (Get-Item (Join-Path $PSScriptRoot '../..')).FullName
$tmp = Join-Path ([IO.Path]::GetTempPath()) ('kv-sens-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$ferr = Join-Path $tmp 'ferramentas'
New-Item -ItemType Directory -Force $ferr | Out-Null
$falhas = 0
function Confere($texto, $ok) {
    if ($ok) { Write-Host "  ok      $texto" -ForegroundColor Green } else { Write-Host "  FALHOU  $texto" -ForegroundColor Red; $script:falhas++ }
}

# --- as funcoes, com leituras de mentira
. (Join-Path $fonte 'build/Sensores-KV.ps1') -SoFuncoes
function Get-CimInstance {
    param($ClassName, $Namespace, $Filter, $ErrorAction)
    if ($ClassName -like '*ThermalZone*') { $script:zonas; return }
    if ($Namespace -eq 'root/LibreHardwareMonitor' -and $script:lhm) { $script:lhm; return }
    throw 'nao tem'
}
$zonas = @([pscustomobject]@{ HighPrecisionTemperature = 3672; Temperature = 367 }, [pscustomobject]@{ HighPrecisionTemperature = 3482; Temperature = 348 })
$x = LerTemperatura
Confere "a zona mais quente, em C ($x)" ([Math]::Abs($x - 94.05) -lt 0.1)
$zonas = @([pscustomobject]@{ HighPrecisionTemperature = 0; Temperature = 0 })
Confere 'sensor zerado nao vira -273 C' ($null -eq (LerTemperatura))
$lhm = $null; $semLhm = $false
Confere 'sem programa de sensores, a ventoinha fica vazia' ($null -eq (LerVentoinha 'HKCU:\nao-existe'))
$lhm = @([pscustomobject]@{ Value = 2950.4 }, [pscustomobject]@{ Value = 0 }); $semLhm = $false
Confere 'ventoinha pelo LibreHardwareMonitor' ((LerVentoinha 'HKCU:\nao-existe') -eq 2950)
function Get-ItemProperty { param($p, $ErrorAction) [pscustomobject]@{ Label0 = 'CPU'; Value0 = '94 C'; Label1 = 'Fan'; Value1 = '3,120 RPM'; ValueRaw1 = '3120' } }
Confere 'ventoinha pelo HWiNFO64' ((LerVentoinha) -eq 3120)
Remove-Item Function:Get-CimInstance, Function:Get-ItemProperty
$l = @([pscustomobject]@{ ms = 1000; temp = 50.0; rpm = $null }, [pscustomobject]@{ ms = 3000; temp = 70.0; rpm = $null }, [pscustomobject]@{ ms = 5000; temp = 60.0; rpm = $null })
Confere 'o maior do trecho' ((NoTrecho $l 'temp' 900 3100) -eq 70)
Confere 'sem leitura no trecho, a mais perto' ((NoTrecho $l 'temp' 5200 5300) -eq 60)
Confere 'longe demais fica vazio' ($null -eq (NoTrecho $l 'temp' 20000 20100))
Confere 'sem leitura da ventoinha fica vazio' ($null -eq (NoTrecho $l 'rpm' 0 9000))

# --- o Testar-KV.ps1 inteiro, com programas de mentira. O kv-bench de mentira tambem escreve as leituras.
$cs = @"
using System; using System.IO; using System.Linq; using System.Text;
class P { static int Main(string[] a) {
  Console.OutputEncoding = new UTF8Encoding(false);
  string eu = Path.GetFileNameWithoutExtension(System.Reflection.Assembly.GetExecutingAssembly().Location);
  string dados = Environment.GetEnvironmentVariable("KV_TESTE_DADOS");
  if (eu == "kv-cpu") { Console.WriteLine("avx2: nao"); return 1; }
  if (eu == "kv-golden") { Console.WriteLine("cena 0123456789abcdef"); return 0; }
  if (eu != "kv-bench") return 0;
  string qual = a.Length > 0 ? "simd.txt" : Environment.GetEnvironmentVariable("KV_BENCH_FILTRO") != null ? "nada.txt" : "bench.txt";
  if (qual == "bench.txt") {
    string pasta = new DirectoryInfo(Path.Combine(dados, "..", "testes")).GetDirectories().OrderBy(d => d.Name).Last().FullName;
    long ms = (long)(DateTime.UtcNow - new DateTime(1970, 1, 1)).TotalMilliseconds;
    File.WriteAllText(Path.Combine(pasta, "sensores.csv"), ms + ";" + File.ReadAllText(Path.Combine(dados, "temp.txt")).Trim() + ";3100\r\n");
  }
  string f = Path.Combine(dados, qual);
  if (File.Exists(f)) foreach (string l in File.ReadAllLines(f, Encoding.UTF8)) Console.WriteLine(l);
  return 0; } }
"@
$sh = @'
#!/bin/bash
eu=$(basename "$0" .exe); d=$KV_TESTE_DADOS
case $eu in
 kv-cpu) echo "avx2: nao"; exit 1;;
 kv-golden) echo "cena 0123456789abcdef";;
 kv-bench)
  if [ -n "$1" ]; then cat $d/simd.txt; elif [ -z "$KV_BENCH_FILTRO" ]; then
   p=$(ls -d $d/../testes/*/ | tail -1); echo "$(date +%s%3N);$(cat $d/temp.txt);3100" > "$p/sensores.csv"; cat $d/bench.txt; fi;;
esac
'@
$noWindows = $env:OS -eq 'Windows_NT'
$molde = Join-Path $tmp 'molde.exe'
if ($noWindows) { Add-Type -TypeDefinition $cs -OutputAssembly $molde -OutputType ConsoleApplication -ReferencedAssemblies System.Core }
else { [IO.File]::WriteAllText($molde, $sh.Replace("`r", '')); & chmod +x $molde }
foreach ($f in 'kv-cpu', 'kv-golden', 'kv-bench', 'kv-engine-teste', 'kv-aliasing') { Copy-Item $molde (Join-Path $ferr "$f.exe") }
Set-Content (Join-Path $ferr 'golden-ref.txt') 'cena 0123456789abcdef'
$dados = Join-Path $tmp 'dados'
New-Item -ItemType Directory -Force $dados | Out-Null
$env:KV_TESTE_DADOS = $dados
$utf8 = New-Object Text.UTF8Encoding($false)
function Linha($nome, $uso, $ghz) { '{0,-55} {1}% do tempo real (100% = o motor gastou o tempo todo); por bloco: mediana 1.0%, 99% 2.0%, pior 3.0%; processador a {2} GHz' -f $nome, $uso, $ghz }
$simd = "TUDO LIGADO (12 notas)    1   4   8`nsó o synth A-D e os efeitos, desligada       48.52  19.20 ( -60%)  16.14 ( -67%)  16.08 ( -67%)      igual     igual  ± 0.9    14      3.3`npiano, órgão, synth A-D e efeitos, máxima    86.81  35.78 ( -59%)  29.92 ( -66%)  29.85 ( -66%)      SOM  -90 dBFS  ± 0.8    18      3.3`nlinhas firmes (margem de até 3 pontos): 2 de 2"
function Rodada($temp, $linhas, $som) {
    [IO.File]::WriteAllText((Join-Path $dados 'temp.txt'), $temp)
    [IO.File]::WriteAllText((Join-Path $dados 'bench.txt'), ($linhas -join "`n") + "`n", $utf8)
    [IO.File]::WriteAllText((Join-Path $dados 'simd.txt'), $simd.Replace('SOM', $som) + "`n", $utf8)
    $eu = (Get-Process -Id $PID).Path
    & $eu -NoProfile -ExecutionPolicy Bypass -File (Join-Path $fonte 'build/Testar-KV.ps1') -Raiz $tmp | Out-Null
    Get-Content -Raw -Encoding UTF8 (Join-Path $tmp 'testes/relatorio.txt')
}
$frio = Rodada '61.0' @((Linha 'CENA A' '20.0' '3.80'), (Linha 'CENA B' '20.0' '3.80')) 'igual'
Confere 'cada cenario traz a velocidade e a temperatura' ($frio -match 'CENA A\s+20\.0%  a 3\.8 GHz, 61 C')
Confere 'frio: OK' ($frio -match 'OK\s+o calor nao derrubou')
Confere 'ventoinha no resumo' ($frio -match 'ventoinha: de 3100 a 3100 RPM')
Confere 'SIMD com o som igual: OK' ($frio -match 'OK\s+som igual, bit a bit, com 1, 4 e 8 notas por vez \(2 cenarios\)')
$quente = Rodada '94.0' @((Linha 'CENA A' '38.0' '2.00'), (Linha 'CENA B' '45.0' '3.80')) '-50 dBFS'
Confere 'quente: avisa e diz de quanto para quanto' ($quente -match 'ATENCAO\s+o PC chegou a 94 C e o processador caiu de 3\.8 para 2\.0 GHz')
Confere 'o que subiu so pelo calor nao vira aviso' ($quente -match 'nao pelo programa: CENA A\r?\n')
Confere 'o que subiu de verdade vira aviso' ($quente -match 'acima da rodada anterior \([^)]+\): CENA B\. Se')
Confere 'SIMD com o som diferente: FALHOU' ($quente -match 'FALHOU\s+o som com o SIMD ficou diferente em: piano')
Confere 'o teste foi ate o fim' ($frio -notmatch 'o teste parou' -and $quente -notmatch 'o teste parou')
Start-Sleep -Seconds 3
if ($noWindows) { Confere 'o anotador fechou' (-not @(Get-WmiObject Win32_Process -Filter "Name='powershell.exe'" | Where-Object { $_.CommandLine -like "*$($tmp | Split-Path -Leaf)*" }).Count) }
if ($falhas) { Write-Host $quente; Write-Host "$falhas falha(s)" -ForegroundColor Red; exit 1 }
Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
Write-Host 'tudo certo' -ForegroundColor Green
