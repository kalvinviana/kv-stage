# Decisões

- **Nome:** KV Stage. **Repositório:** privado.
- **Base:** HISE (mesma ferramenta do OD Stage), com o que o ND Matrix 1 já decifrou do formato Nord.
- **Começo:** seção de piano.
- **Versão do HISE:** 4.1.0 (estável). A versão em desenvolvimento exige Visual Studio 2026;
  a 4.1.0 compila com o Visual Studio 2022 já instalado.
- **Intel IPP:** desligado (`useIPP="Disabled"`, `USE_IPP=0`) para não precisar instalar.
- **Primeiro teste de som:** amostras renderizadas com o motor do ND (os efeitos do programa ficaram
  gravados nelas). Próximo passo: amostras secas e efeitos do KV Stage em tempo real.
- **Janela:** a interface continua desenhada em 1540 x 1236. Ao abrir, o KV Stage baixa o zoom
  para o maior valor que cabe na tela (sem a barra de tarefas), para a barra de título com X e
  minimizar ficar visível. O SETTINGS só oferece zooms que cabem (`KVMotor.js`, bloco JANELA).
