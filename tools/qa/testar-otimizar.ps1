# Testa o build\Otimizar-Windows.ps1 num Windows de verdade: a pausa das tarefas agendadas enquanto o KV Stage
# esta aberto, a volta quando ele fecha, e a lista do build\Analisar-PC.ps1. Usa uma tarefa e um KVStage.exe de mentira numa pasta temporaria.
# Uso: powershell -ExecutionPolicy Bypass -File tools\qa\testar-otimizar.ps1
$ErrorActionPreference = 'Stop'
$script = (Get-Item (Join-Path $PSScriptRoot '..\..\build\Otimizar-Windows.ps1')).FullName
$raiz = Join-Path ([IO.Path]::GetTempPath()) ('kv otim ' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$app = Join-Path $raiz 'KVStage\Binaries'
New-Item -ItemType Directory -Force $app, "$raiz\backup", "$raiz\KVStage\kvnord" | Out-Null
$exe = Join-Path $app 'KVStage.exe'
Add-Type -OutputAssembly $exe -OutputType WindowsApplication -ReferencedAssemblies System.Windows.Forms -TypeDefinition 'class P { [System.STAThread] static void Main() { System.Windows.Forms.Application.Run(new System.Windows.Forms.Form()); } }'
$tarefa = 'kv-teste-' + (Split-Path $raiz -Leaf).Split(' ')[2]
$desligada = "$tarefa-desligada"
$acao = New-ScheduledTaskAction -Execute 'cmd.exe' -Argument '/c exit 0'
$hora = New-ScheduledTaskTrigger -Once -At (Get-Date).AddDays(30) -RepetitionInterval (New-TimeSpan -Minutes 1)
foreach ($n in $tarefa, $desligada) { Register-ScheduledTask -TaskName $n -Action $acao -Trigger $hora | Out-Null }
Disable-ScheduledTask -TaskName $desligada | Out-Null
$falhas = 0
$planoDoPC = if ((powercfg /getactivescheme | Out-String) -match '([0-9a-f]{8}(-[0-9a-f]{4}){3}-[0-9a-f]{12})') { $Matches[1] }
powercfg /setactive 381b4222-f694-41f0-9685-ff5bb260df2e | Out-Null   # Equilibrado, para a troca de plano aparecer
$planoAntes = (powercfg /getactivescheme) | Out-String
function Confere($texto, $ok) {
    if ($ok) { Write-Host "  ok      $texto" -ForegroundColor Green } else { Write-Host "  FALHOU  $texto" -ForegroundColor Red; $script:falhas++ }
}
function Rodar { $ErrorActionPreference = 'Continue'; $script:tela = (& powershell -NoProfile -ExecutionPolicy Bypass -File $script -Raiz $raiz @args 2>&1 | Out-String) }
function Estado($n) { "$((Get-ScheduledTask -TaskName $n).State)" }
function Espera($cond) { $fim = (Get-Date).AddSeconds(30); while (-not (& $cond) -and (Get-Date) -lt $fim) { Start-Sleep -Milliseconds 500 }; [bool](& $cond) }
function Fechar { Get-Process KVStage -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe } | Stop-Process -Force }
$runOnce = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\RunOnce'
function Marca { (Get-ItemProperty $runOnce -ErrorAction SilentlyContinue).KVStageVoltarWindows }
$pausadas = "$raiz\backup\tarefas-pausadas.txt"
function Plano { (powercfg /getactivescheme) | Out-String }
$analise = "$raiz\KVStage\kvnord\pc-analise.json"
function Analisar {
    $ErrorActionPreference = 'Continue'
    Remove-Item $analise -Force -ErrorAction SilentlyContinue
    $script:tela = (& powershell -NoProfile -ExecutionPolicy Bypass -File ($script -replace 'Otimizar-Windows', 'Analisar-PC') -Raiz $raiz -Segundos 2 @args 2>&1 | Out-String)
    Write-Host $tela
    if (Test-Path $analise) { Get-Content $analise -Raw | ConvertFrom-Json }
}
try {
    Rodar -Pausar "$tarefa,$desligada,nao-existe-$tarefa"
    Confere 'lista so com as tarefas que existem' (((Get-Content "$raiz\pausar-ao-tocar.txt") -join ',') -eq "$tarefa,$desligada")
    Confere 'guardar a lista nao abre o KV Stage nem pausa' (-not (Get-Process KVStage -ErrorAction SilentlyContinue) -and (Estado $tarefa) -eq 'Ready')

    $r = Analisar
    Confere 'analise sem otimizar: 8 linhas, sem mudar nada' ($r -and @($r.itens).Count -eq 8 -and $r.otimizado -eq 0 -and ($r.itens | Where-Object { $_.n -eq 'ENERGIA' }).p -eq 1 -and (Plano) -eq $planoAntes -and (Estado $tarefa) -eq 'Ready')
    Confere 'toda linha tem nome, texto e peso' (@($r.itens | Where-Object { $_.n -and $_.v -and $_.p -in 0, 1, 2 }).Count -eq 8)
    Confere 'mostra a tarefa que roda toda hora' ("$(($r.itens | Where-Object { $_.n -eq 'TAREFAS AUTOMATICAS' }).v)" -like "*$tarefa*")
    Confere 'mediu o processador' ("$(($r.itens | Where-Object { $_.n -eq 'ANTIVIRUS' }).v)" -like 'usa *')

    # como o KV Stage faz: ele ja aberto, a analise otimiza e nao abre outro
    Start-Process $exe
    $r = Analisar -Otimizar
    Confere 'analise com otimizar: plano e tarefas' ($r.otimizado -eq 1 -and (Plano) -ne $planoAntes -and ($r.itens | Where-Object { $_.n -eq 'ENERGIA' }).p -eq 0 -and (Estado $tarefa) -eq 'Disabled')
    Confere 'KV Stage aberto com prioridade alta' ("$(@(Get-Process KVStage)[0].PriorityClass)" -eq 'High' -and @(Get-Process KVStage).Count -eq 1)
    Fechar
    Confere 'fechou: tarefa e plano voltam sozinhos' (Espera { (Estado $tarefa) -eq 'Ready' -and (Plano) -eq $planoAntes })
    Espera { -not (Marca) } | Out-Null

    Rodar
    Confere 'abriu o KV Stage' (@(Get-Process KVStage -ErrorAction SilentlyContinue).Count -eq 1)
    Confere 'tarefa pausada com ele aberto' ((Estado $tarefa) -eq 'Disabled')
    Confere 'marcada para voltar no proximo inicio do Windows' ("$(Marca)" -match '-Desfazer')
    Rodar
    $vigias = @(Get-CimInstance Win32_Process -Filter "Name='powershell.exe'" | Where-Object { $_.CommandLine -like '*-Vigiar*' -and $_.CommandLine -like "*$raiz*" })
    Confere 'rodar de novo nao abre outro KV Stage nem outro vigia' (@(Get-Process KVStage -ErrorAction SilentlyContinue).Count -eq 1 -and $vigias.Count -eq 1)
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
    Confere 'o comando do proximo inicio religa e volta o plano' (Espera { (Estado $tarefa) -eq 'Ready' -and (Plano) -eq $planoAntes })

    Rodar
    Rodar -Desfazer
    Confere 'desfazer religa' ((Estado $tarefa) -eq 'Ready')
    Confere 'desfazer volta o plano de energia' ((Plano) -eq $planoAntes)

    # otimizar de novo logo depois de fechar: o vigia do KV que fechou nao pode levar o plano novo nem o original
    Rodar
    Fechar
    Rodar -SemAbrir
    Start-Sleep -Seconds 12
    Confere 'fechar e otimizar em seguida: o plano fica' ((Plano) -ne $planoAntes -and (Estado $tarefa) -eq 'Ready' -and -not (Marca))
    Rodar -Desfazer
    Confere 'e o desfazer ainda sabe o plano original' ((Plano) -eq $planoAntes)

    # limite de velocidade do processador: entra com o KV Stage e sai com ele
    function MHz { (@([regex]::Matches(((powercfg /qh SCHEME_CURRENT 54533251-82be-4824-96c1-47b60b740d00 75b0ae3f-bce0-45a7-8c89-c9611c25e100) | Out-String), ':\s*0x([0-9a-fA-F]{8})\s*$', 'Multiline') | ForEach-Object { [Convert]::ToInt32($_.Groups[1].Value, 16) }) | Select-Object -Last 2) -join ',' }
    $mhzAlto = ''
    powercfg /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c | Out-Null; $mhzAlto = MHz
    powercfg /setactive 381b4222-f694-41f0-9685-ff5bb260df2e | Out-Null
    Rodar -Limite 2400
    Confere 'guardar o limite nao mexe no plano' ((Plano) -eq $planoAntes -and (Get-Content "$raiz\limite-processador.txt") -eq '2400')
    Rodar
    Confere 'limite de 2400 MHz com o KV Stage aberto' ((MHz) -eq '2400,2400')
    Confere 'a analise mostra o limite' (((Analisar).itens | Where-Object { $_.n -eq 'ENERGIA' }).v -like '*2.4 GHz')
    Rodar
    Fechar
    Confere 'fechou: o plano volta' (Espera { (Plano) -eq $planoAntes })
    powercfg /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c | Out-Null
    Confere 'e o Alto desempenho fica sem o limite, como era' ($mhzAlto -and (MHz) -eq $mhzAlto)
    powercfg /setactive 381b4222-f694-41f0-9685-ff5bb260df2e | Out-Null
    Rodar -Limite 0
    Rodar -SemAbrir
    Confere 'com -Limite 0 nao limita' ((MHz) -eq $mhzAlto)
    Rodar -Desfazer

    # ja num plano de palco: fica nele
    $palco = [Guid]::NewGuid().ToString()
    powercfg /duplicatescheme 381b4222-f694-41f0-9685-ff5bb260df2e $palco | Out-Null
    powercfg /changename $palco 'Palco - teste' | Out-Null
    powercfg /setactive $palco | Out-Null
    Rodar -SemAbrir
    Confere 'plano de palco ligado continua' ((Plano) -match $palco)
    Rodar -Desfazer
    Confere 'e continua depois de desfazer' ((Plano) -match $palco)
    powercfg /setactive 381b4222-f694-41f0-9685-ff5bb260df2e | Out-Null
    powercfg /delete $palco | Out-Null

    # Windows sem o plano Alto desempenho, como em muitos notebooks (so no GitHub: aqui ele apaga o plano)
    if ($env:GITHUB_ACTIONS) {
        powercfg /delete 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c | Out-Null
        $planos = @(powercfg /list | Where-Object { $_ -match '[0-9a-f]{8}-' }).Count
        1..2 | ForEach-Object { Rodar -SemAbrir; $p = Plano; $t = $tela; Rodar -Desfazer }
        $tela = $t
        Write-Host "  plano criado: $p"
        Write-Host $tela
        powercfg /list | Out-Host
        Confere 'sem o Alto desempenho: cria um plano KV Stage' ($p -match '\(KV Stage\)')
        Confere 'e so um, mesmo rodando duas vezes' (@(powercfg /list | Where-Object { $_ -match '[0-9a-f]{8}-' }).Count -eq $planos + 1)
        powercfg /restoredefaultschemes | Out-Null
    }

    # antivirus: so onde o Defender deixa mexer na lista
    $temDefender = $false
    try { Add-MpPreference -ExclusionPath "$raiz-teste" -ErrorAction Stop; $temDefender = @((Get-MpPreference).ExclusionPath) -contains "$raiz-teste"; Remove-MpPreference -ExclusionPath "$raiz-teste" -ErrorAction Stop } catch { }
    if ($temDefender) {
        Rodar -Antivirus ignorar
        Confere 'antivirus ignora a pasta do KV' (@((Get-MpPreference).ExclusionPath) -contains $raiz)
        Rodar -Antivirus normal
        Confere 'antivirus volta a olhar a pasta' (@((Get-MpPreference).ExclusionPath) -notcontains $raiz)
    } else { Write-Host '  pulado  antivirus: este Windows nao deixa mexer no Defender' -ForegroundColor Yellow }
} finally {
    Fechar
    if ($planoDoPC) { powercfg /setactive $planoDoPC | Out-Null }
    if ($falhas) { Write-Host $tela }
    foreach ($n in $tarefa, $desligada) { Unregister-ScheduledTask -TaskName $n -Confirm:$false -ErrorAction SilentlyContinue }
    Remove-ItemProperty $runOnce KVStageVoltarWindows -ErrorAction SilentlyContinue
}
Start-Sleep -Seconds 4
Remove-Item -Recurse -Force $raiz -ErrorAction SilentlyContinue
if ($falhas) { Write-Host "$falhas falha(s)" -ForegroundColor Red; exit 1 }
Write-Host 'tudo certo' -ForegroundColor Green
