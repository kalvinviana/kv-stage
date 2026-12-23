// Abertura do KV Stage, fora do HISE: ele abre no SETTINGS, pede ao build/Analisar-PC.ps1 para otimizar o PC e
// mostra o que pesa. As duas coisas se desligam no próprio SETTINGS e a escolha volta na abertura seguinte.
// uso: node tools/qa/testar-abertura.js
const path = require('path');
const { execFileSync } = require('child_process');
const SIM = path.join(__dirname, '../../layout/boutique-tela/codigo/sim-telas.js');
const NV = 'C:/KV/KVStage/kvnord/', SCRIPT = 'C:/KV/kv-stage/build/Analisar-PC.ps1';
const ANALISE = { hora: '11:45', otimizado: 1, resumo: '1 pesando e 1 para olhar', itens: [
  { n: 'ENERGIA', v: 'alto desempenho ligado', p: 0 }, { n: 'CARREGADOR', v: 'ligado na tomada', p: 0 },
  { n: 'CALOR', v: '93 graus, perde velocidade: levante o notebook', p: 2 }, { n: 'NAVEGADOR', v: 'chrome aberto, usa 3%: feche antes de tocar', p: 1 },
  { n: 'ANTIVIRUS', v: 'usa menos de 1% agora', p: 0 }, { n: 'WINDOWS UPDATE', v: 'parado', p: 0 },
  { n: 'TAREFAS AUTOMATICAS', v: '1 em pausa ate o KV fechar', p: 0 }, { n: 'OUTROS PROGRAMAS', v: 'nenhum pesando', p: 0 }] };

module.exports = ({ cfg, porId, disco, chamados, recomecar, passar }) => {
  let erros = 0, casos = 0;
  const ok = (certo, nome) => { casos++; if (!certo) { erros++; console.log('  ERRO: ' + nome); } };
  const pedidos = () => chamados.filter((c) => c.startsWith('programa: '));
  const aberto = () => !!porId.SettingsPanel.props.visible;
  const aperta = (id, v) => { const c = porId[id]; c.v = v; c.cb.call(c, c, v); };
  const abrir = (escolha) => { cfg.arquivos[NV + 'abertura.json'] = escolha; return recomecar(); };

  let app = abrir('{}'); // sem escolha guardada: liga as duas
  ok(aberto(), 'abre no SETTINGS');
  ok(pedidos().length == 1 && pedidos()[0].startsWith('programa: powershell.exe') && pedidos()[0].includes(SCRIPT) && pedidos()[0].endsWith('-Otimizar'), 'pede para otimizar ao abrir');
  aperta('SetPcoOtim', 1);
  ok(pedidos().length == 1, 'não pede de novo enquanto espera');
  passar(3000);
  ok(app.eval('PCO.fase') == 2, 'espera a resposta');
  disco[NV + 'pc-analise.json'] = JSON.stringify(ANALISE);
  passar(1000);
  ok(app.eval('PCO.fase') == 0 && app.eval('PCO.itens').length == 8 && app.eval('PCO.resumo') == ANALISE.resumo, 'mostra o que o programa achou');
  aperta('SetPcoVer', 1);
  ok(pedidos().length == 2 && !pedidos()[1].includes('-Otimizar') && !(NV + 'pc-analise.json' in disco), 'VER DE NOVO só olha, e não usa a resposta velha');
  passar(100000);
  ok(app.eval('PCO.fase') == 0 && app.eval('PCO.resumo').includes('nao respondeu'), 'desiste se o Windows não responde');
  disco[NV + 'pc-analise.json'] = '{}';
  aperta('SetPcoVer', 1); disco[NV + 'pc-analise.json'] = '{}'; passar(1000);
  ok(app.eval('PCO.resumo').includes('nao consegui ler'), 'avisa quando a resposta veio ruim');
  aperta('SetPcoAuto', 0); aperta('SetPcoTela', 0);
  const guardado = disco[NV + 'abertura.json'];

  abrir(guardado);
  ok(!aberto() && pedidos().length == 0, 'desligadas: abre no STAGE e não pede nada');
  abrir('{"tela":1,"otimizar":0}');
  ok(aberto() && pedidos().length == 1 && !pedidos()[0].includes('-Otimizar'), 'só a tela: abre no SETTINGS e só olha');
  abrir('{"tela":0,"otimizar":1}');
  ok(!aberto() && pedidos()[0].endsWith('-Otimizar'), 'só otimizar: abre no STAGE com o PC pronto');
  delete cfg.arquivos[SCRIPT];
  app = abrir('{}');
  ok(pedidos().length == 0 && app.eval('PCO.resumo').includes('falta a pasta'), 'sem o script no PC, avisa em vez de esperar');
  console.log(`abertura: ${casos} casos, ${erros} erro(s)`);
  if (erros) process.exitCode = 1;
};
module.exports.ANALISE = ANALISE;

if (require.main === module) {
  const cfg = JSON.stringify({ tela: 'stage', roteiro: __filename, arquivos: { [SCRIPT]: '' } });
  try { process.stdout.write(execFileSync(process.execPath, [SIM, path.join(__dirname, '../../hise/Scripts'), '/dev/null', cfg], { env: { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') } })); }
  catch (e) { process.stdout.write(String(e.stdout || '')); process.exit(1); }
}
