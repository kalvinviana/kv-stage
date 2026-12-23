# Testa o build\Otimizar-Windows.ps1 num Windows de verdade: o atalho, e a pausa das tarefas agendadas enquanto o
# KV Stage esta aberto. Usa uma tarefa e um KVStage.exe de mentira numa pasta temporaria.
# Uso: powershell -ExecutionPolicy Bypass -File tools\qa\testar-otimizar.ps1
$ErrorActionPreference = 'Stop'
$script = (Get-Item (Join-Path $PSScriptRoot '..\..\build\Otimizar-Windows.ps1')).FullName
$raiz = Join-Path ([IO.Path]::GetTempPath()) ('kv otim ' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$app = Join-Path $raiz 'KVStage\Binaries'
New-Item -ItemType Directory -Force $app, "$raiz\backup" | Out-Null
$exe = Join-Path $app 'KVStage.exe'
Add-Type -OutputAssembly $exe -OutputType WindowsApplication -ReferencedAssemblies System.Windows.Forms -TypeDefinition 'class P { [System.STAThread] static void Main() { System.Windows.Forms.Application.Run(new System.Windows.Forms.Form()); } }'
$tarefa = 'kv-teste-' + (Split-Path $raiz -Leaf).Split(' ')[2]
$desligada = "$tarefa-desligada"
$acao = New-ScheduledTaskAction -Execute 'cmd.exe' -Argument '/c exit 0'
$hora = New-ScheduledTaskTrigger -Once -At (Get-Date).AddDays(30)
foreach ($n in $tarefa, $desligada) { Register-ScheduledTask -TaskName $n -Action $acao -Trigger $hora | Out-Null }
Disable-ScheduledTask -TaskName $desligada | Out-Null
$falhas = 0
$planoAntes = (powercfg /getactivescheme) | Out-String
function Confere($texto, $ok) {
    if ($ok) { Write-Host "  ok      $texto" -ForegroundColor Green } else { Write-Host "  FALHOU  $texto" -ForegroundColor Red; $script:falhas++ }
}
function Rodar { $ErrorActionPreference = 'Continue'; $script:tela = (& powershell -NoProfile -ExecutionPolicy Bypass -File $script -Raiz $raiz @args 2>&1 | Out-String) }
function Estado($n) { "$((Get-ScheduledTask -TaskName $n).State)" }
function Espera($cond) { $fim = (Get-Date).AddSeconds(30); while (-not (& $cond) -and (Get-Date) -lt $fim) { Start-Sleep -Milliseconds 500 }; [bool](& $cond) }
function Fechar { Get-Process KVStage -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force }
$runOnce = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce'
function Marca { (Get-ItemProperty $runOnce -ErrorAction SilentlyContinue).KVStageReligarTarefas }
$pausadas = "$raiz\backup\tarefas-pausadas.txt"
$atalho = Join-Path ([Environment]::GetFolderPath('Desktop')) 'KV Stage.lnk'
$tinhaAtalho = Test-Path $atalho
if ($tinhaAtalho) { Write-Host 'ja ha um atalho KV Stage na area de trabalho: rode este teste em outro PC' -ForegroundColor Yellow; exit 1 }
try {
    Rodar -Instalar -Pausar "$tarefa,$desligada,nao-existe-$tarefa"
    Confere 'atalho criado' (Test-Path $atalho)
    $a = (New-Object -ComObject WScript.Shell).CreateShortcut($atalho)
    Confere 'atalho roda o otimizador' ($a.Arguments -match 'Otimizar-Windows\.ps1' -and $a.IconLocation -like '*KVStage.exe,0')
    Confere 'lista so com as tarefas que existem' (((Get-Content "$raiz\pausar-ao-tocar.txt") -join ',') -eq "$tarefa,$desligada")
    Confere 'instalar nao abre o KV Stage nem pausa' (-not (Get-Process KVStage -ErrorAction SilentlyContinue) -and (Estado $tarefa) -eq 'Ready')

    Rodar
    Confere 'abriu o KV Stage' (@(Get-Process KVStage -ErrorAction SilentlyContinue).Count -eq 1)
    Confere 'tarefa pausada com ele aberto' ((Estado $tarefa) -eq 'Disabled')
    Confere 'marcada para voltar no proximo inicio do Windows' ("$(Marca)" -match '-Religar')
    Rodar
    Confere 'rodar de novo nao abre outro' (@(Get-Process KVStage -ErrorAction SilentlyContinue).Count -eq 1)
    Fechar
    Confere 'fechou: a tarefa volta sozinha' (Espera { (Estado $tarefa) -eq 'Ready' })
    Confere 'a que ja estava desligada continua desligada' ((Estado $desligada) -eq 'Disabled')
    Confere 'nada fica anotado' (Espera { -not (Test-Path $pausadas) -and -not (Marca) })

    # o PC desligou no meio: sem o vigia, o comando guardado no Windows religa
    Rodar
    Get-CimInstance Win32_Process -Filter "Name='powershell.exe'" | Where-Object { $_.CommandLine -like '*-Vigiar*' -and $_.CommandLine -like "*$raiz*" } | ForEach-Object { Stop-Process -Id $_.ProcessId -Force }
    Fechar
    Start-Sleep -Seconds 5
    Confere 'sem o vigia, continua pausada e anotada' ((Estado $tarefa) -eq 'Disabled' -and (Test-Path $pausadas))
    $c = Marca
    cmd /c $c
    Confere 'o comando do proximo inicio religa' (Espera { (Estado $tarefa) -eq 'Ready' })

    Rodar
    Rodar -Desfazer
    Confere 'desfazer religa' ((Estado $tarefa) -eq 'Ready')
    Confere 'desfazer volta o plano de energia' (((powercfg /getactivescheme) | Out-String) -eq $planoAntes)
} finally {
    Fechar
    if ($falhas) { Write-Host $tela }
    foreach ($n in $tarefa, $desligada) { Unregister-ScheduledTask -TaskName $n -Confirm:$false -ErrorAction SilentlyContinue }
    Remove-Item $atalho -Force -ErrorAction SilentlyContinue
    Remove-ItemProperty $runOnce KVStageReligarTarefas -ErrorAction SilentlyContinue
}
Start-Sleep -Seconds 4
Remove-Item -Recurse -Force $raiz -ErrorAction SilentlyContinue
if ($falhas) { Write-Host "$falhas falha(s)" -ForegroundColor Red; exit 1 }
Write-Host 'tudo certo' -ForegroundColor Green
