@echo off
REM KV Stage - compila o HISE 4.1.0 (sem Intel IPP) com o Visual Studio 2022.
REM Leva de 30 a 90 minutos. Deixe o notebook na tomada e nao feche esta janela.

cd /d C:\KV\hise410
if errorlevel 1 (
  echo Pasta C:\KV\hise410 nao encontrada.
  pause
  exit /b 1
)

echo [1/2] Gerando o projeto do Visual Studio...
"tools\projucer\Projucer.exe" --resave "projects\standalone\HISE Standalone.jucer" > C:\KV\build_log.txt 2>&1
if errorlevel 1 (
  echo Erro ao gerar o projeto. Veja C:\KV\build_log.txt
  pause
  exit /b 1
)

echo [2/2] Compilando o HISE (demora)...
"C:\Program Files\Microsoft Visual Studio\2022\Community\MSBuild\Current\Bin\MSBuild.exe" "projects\standalone\Builds\VisualStudio2022\HISE Standalone.sln" /t:Build /p:Configuration=Release;Platform=x64 /m /v:m >> C:\KV\build_log.txt 2>&1
if errorlevel 1 (
  echo Erro na compilacao. Veja C:\KV\build_log.txt
  echo ERRO >> C:\KV\build_log.txt
  pause
  exit /b 1
)

echo PRONTO >> C:\KV\build_log.txt
echo.
echo HISE compilado com sucesso!
echo Ele fica em: C:\KV\hise410\projects\standalone\Builds\VisualStudio2022\x64\Release\App\HISE.exe
pause
