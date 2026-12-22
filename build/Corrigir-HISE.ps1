<#
KV Stage - corrige no codigo do HISE do PC o X da janela, que nao fechava o KVStage.exe sem audio.

Como rodar (o Atualizar-KV.ps1 ja roda este script sozinho):
  powershell -ExecutionPolicy Bypass -File C:\KV\kv-stage\build\Corrigir-HISE.ps1

Opcoes:
  -Raiz D:\KV   outra pasta do KV (padrao: KV_ROOT ou C:\KV)
  -Desfazer     volta o arquivo do HISE como era

O defeito: no Windows, o HISE 4.1.0 so fecha o programa depois que o audio baixa as notas, e quem
faz isso e a propria rotina de audio. Se a placa parou (ASIO ocupado, UR22 desligada), a rotina nao
roda mais e o X nao faz nada.
A correcao: o X continua esperando o audio baixar as notas (sem estalo), mas no maximo 0,7 s. Um
segundo clique no X fecha na hora.

So muda um arquivo, hise410\hi_core\hi_core\KillStateHandler.cpp. Nao precisa compilar o HISE de
novo: o codigo dele entra no KVStage.exe quando voce exporta. O original fica guardado ao lado,
com o nome KillStateHandler.cpp.original.
Sai com 0 se o arquivo esta certo (corrigido agora ou antes) e com 1 se nao deu para corrigir.
#>
param(
    [string]$Raiz = $(if ($env:KV_ROOT) { $env:KV_ROOT } else { 'C:\KV' }),
    [switch]$Desfazer
)

$ErrorActionPreference = 'Stop'
$arquivo = Join-Path $Raiz 'hise410/hi_core/hi_core/KillStateHandler.cpp'
$original = "$arquivo.original"
$marca = 'KV Stage: fechar no X sem audio'

$antes = @'
	if (allowGracefulExit())
	{
		currentState = State::ShutdownSignalReceived;
	}
'@ -replace "`r`n", "`n"

$depois = @'
	// KV Stage: fechar no X sem audio (build/Corrigir-HISE.ps1). Quem termina o fechamento e a
	// rotina de audio; com a placa parada ela nao roda, entao depois de 0,7 s fecha assim mesmo.
	if (allowGracefulExit() && !hasRequestedQuit())
	{
		currentState = State::ShutdownSignalReceived;
		Timer::callAfterDelay(700, []() { JUCEApplication::quit(); });
	}
'@ -replace "`r`n", "`n"

if (-not (Test-Path $arquivo)) { Write-Host "   ATENCAO: nao achei $arquivo" -ForegroundColor Yellow; exit 1 }

if ($Desfazer) {
    if (-not (Test-Path $original)) { Write-Host '   OK: nada para desfazer'; exit 0 }
    Copy-Item -Force $original $arquivo
    # data nova, para o Visual Studio compilar o arquivo de novo no proximo export
    (Get-Item $arquivo).LastWriteTime = Get-Date
    Remove-Item $original
    Write-Host '   OK: o arquivo do HISE voltou como era; exporte o KVStage.exe de novo'
    exit 0
}

$latin1 = [Text.Encoding]::GetEncoding(28591)   # le e grava os mesmos bytes, sem trocar acentos
$texto = $latin1.GetString([IO.File]::ReadAllBytes($arquivo))
if ($texto.Contains($marca)) { Write-Host '   OK: o X da janela ja esta corrigido no codigo do HISE' -ForegroundColor Green; exit 0 }

$crlf = $texto.Contains("`r`n")
if ($crlf) { $texto = $texto.Replace("`r`n", "`n") }
$pos = $texto.IndexOf($antes)
if ($pos -lt 0 -or $texto.IndexOf($antes, $pos + 1) -ge 0) {
    Write-Host '   ATENCAO: o codigo do HISE e diferente do 4.1.0 esperado; nao mudei nada (o X pode nao fechar sem audio)' -ForegroundColor Yellow
    exit 1
}
$texto = $texto.Substring(0, $pos) + $depois + $texto.Substring($pos + $antes.Length)
if ($crlf) { $texto = $texto.Replace("`n", "`r`n") }
Copy-Item -Force $arquivo $original
[IO.File]::WriteAllBytes($arquivo, $latin1.GetBytes($texto))
Write-Host '   OK: X da janela corrigido no codigo do HISE. Vale depois de exportar o KVStage.exe' -ForegroundColor Green
exit 0
