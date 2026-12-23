// Luzes do STAGE e visores da BOUTIQUE ao vivo, fora do HISE: um motor de mentira manda os quadros e o
// teste confere o que a tela faz com eles. uso: node tools/qa/testar-aovivo.js
const path = require('path');
const { execFileSync } = require('child_process');
const SIM = path.join(__dirname, '../../layout/boutique-tela/codigo/sim-telas.js');

module.exports = async ({ cfg, porId, chamados, recomecar, abrirTela, passar, G }) => {
  let erros = 0, casos = 0;
  const ok = (certo, nome) => { casos++; if (!certo) { erros++; console.log('  ERRO: ' + nome); } };
  let app;
  const modos = () => chamados.filter((c) => c.startsWith(`motor ${app.eval('KVP_VISORES')} = `)).map((c) => Number(c.split('= ')[1]));
  const pintaPagina = () => porId.BqPanel.paint.call(porId.BqPanel, G);
  const visiveis = () => [1, 2, 3, 4].filter((i) => porId['BqVivo' + i].props.visible);
  const abre = (tela, vivo, vals) => { Object.assign(cfg, { tela, vivo, vals: vals || {} }); app = recomecar(); abrirTela(app); return app; };

  // STAGE: a luz segue o nível, a barrinha segura e cai; desligada, cai mais devagar
  app = abre('stage', { nivel: [1, 0, 0.5, 0, 0, 0, 0.1, 0] });
  const luz = () => app.eval('LUZ');
  passar(200);
  ok(modos().join() == '1', 'o STAGE pede só as luzes');
  ok(luz().fila[0] == 11 && luz().fila[1] == 0, 'nível cheio acende tudo e zero não acende nada');
  ok(luz().fila[2] > luz().fila[6] && luz().fila[6] > 0, 'mais volume, mais luzes');
  const cai = (ligada) => {
    app = abre('stage', { nivel: [1, 0, 0, 0, 0, 0, 0, 0] }, { PianoOn: 1, PianoLayerAOn: ligada });
    passar(200); cfg.vivo.nivel = [0, 0, 0, 0, 0, 0, 0, 0]; passar(400);
    ok(luz().pico[0] == 11 && luz().fila[0] == 0, 'a barrinha segura depois que o som some');
    passar(1200); return 11 - luz().pico[0];
  };
  const on = cai(1), off = cai(0);
  ok(on > 6 && on < 8, `ligada cai perto de 6,5 luzes por segundo (${on.toFixed(1)} em 1,1 s)`);
  ok(off > 2.5 && off < 4, `desligada cai devagar (${off.toFixed(1)} em 1,1 s)`);
  passar(6000);
  ok(luz().pico[0] == 0, 'a barrinha chega ao final');
  let pinturas = 0; porId.Luzes_1.repaint = () => pinturas++;
  passar(1000);
  ok(pinturas == 0, 'parada não redesenha');
  cfg.vivo.nivel = [1, 0, 0, 0, 0, 0, 0, 0]; cfg.vivo.parado = 1; passar(1000);
  ok(luz().fila[0] == 0, 'áudio parado apaga as luzes');

  // o EDITAR cobre o PIANO e o SYNTH: as luzes de lá somem, as do ORGAN continuam, e tudo volta ao fechar
  app = abre('stage', { nivel: [1, 1, 1, 1, 1, 1, 1, 1] }); passar(200);
  const luzesVistas = () => [1, 2, 3, 4, 5, 6, 7, 8].filter((i) => porId['Luzes_' + i].props.visible !== false).join('');
  ok(luzesVistas() == '12345678', 'STAGE: as oito colunas aparecem');
  app.eval('editOpen("synth")'); passar(100);
  ok(luzesVistas() == '78', 'EDITAR aberto: nenhuma luz por cima da página (' + luzesVistas() + ')');
  app.eval('onEditClose(EditClose, 1)'); passar(100);
  ok(luzesVistas() == '12345678', 'EDITAR fechado: as luzes voltam');
  // a BOUTIQUE cobre tudo, também quando abre por cima do EDITAR; ao fechar, o EDITAR continua aberto
  app.eval('editOpen("synth")'); passar(100);
  app.eval('bqOpen(2)'); passar(100);
  ok(luzesVistas() == '', 'BOUTIQUE aberta: nenhuma luz por cima (' + luzesVistas() + ')');
  app.eval('bqClose()'); passar(100);
  ok(luzesVistas() == '78', 'BOUTIQUE fechada com o EDITAR aberto: só as do ORGAN (' + luzesVistas() + ')');
  app.eval('onEditClose(EditClose, 1)'); passar(100);
  ok(luzesVistas() == '12345678', 'tudo fechado: as luzes voltam');

  // BOUTIQUE: cada aba pede o som certo, só ela anima, e sem som fica o desenho calculado
  const abas = [[0, {}, 20], [1, {}, 30], [2, {}, 10], [3, {}, 10], [4, {}, 14], [5, { fxChain: 0 }, 20], [5, { fxChain: 2 }, 10], [5, { fxChain: 5 }, 13], [5, { fxChain: 7 }, 30], [5, { fxChain: 8 }, 40], [6, { amSec: 0 }, 20], [6, { amSec: 1 }, 14], [6, { amSec: 2 }, 30], [6, { amSec: 3 }, 40]];
  for (const [aba, bq, modo] of abas) {
    cfg.bq = bq; app = abre('boutique:' + aba, {}); pintaPagina(); passar(200);
    ok(modos().pop() == modo, `aba ${aba} ${JSON.stringify(bq)}: modo ${modos().pop()}, esperado ${modo}`);
    ok(visiveis().length == app.eval('VIVO.vis.length') && visiveis().length > 0, `aba ${aba}: visores animando (${visiveis().length} de ${app.eval('VIVO.vis.length')})`);
    ok(app.eval('LUZ').fila.every((f) => f == 0), `aba ${aba}: as luzes do STAGE ficam paradas`);
    for (const i of visiveis()) porId['BqVivo' + i].paint.call(porId['BqVivo' + i], G);
    ok(app.eval('VIVO.vis.length') <= 4, `aba ${aba}: cabe nos 4 painéis`);
  }
  cfg.bq = {}; app = abre('boutique:2', {}); pintaPagina(); passar(200);
  ok(visiveis().length == 4, 'SOM: onda, filtro, envelopes e espectro');
  // troca de tela inteira (0.38.4): o visor da página anterior sai no mesmo desenho, sem esperar o relógio
  app.eval('BQ.tab = 0'); pintaPagina();
  ok(visiveis().every((i) => { const d = app.eval('VIVO.vis')[i - 1], v = app.eval('VIVO_P')[i - 1].data.d; return d && d.tipo == v.tipo && d.x == v.x; }), 'trocar de aba: nenhum visor da aba anterior fica por cima');
  app.eval('BQ.tab = 2'); pintaPagina(); passar(200);
  app.eval('BQ.pop = "voz"'); pintaPagina(); passar(100);
  ok(visiveis().length == 0, 'com uma janela aberta por cima os visores saem da frente');
  app.eval('BQ.pop = ""; BQ.palco = true'); pintaPagina(); passar(100);
  ok(visiveis().length == 0 && modos().pop() == 0, 'MODO PALCO desliga a animação');
  app.eval('BQ.palco = false'); pintaPagina(); passar(100); app.eval('bqClose()'); passar(100);
  ok(modos().pop() == 1 && visiveis().length == 0, 'ao fechar a BOUTIQUE só o STAGE anima');
  app = abre('boutique:2', { onda: 0, corte: 0, env: [0, 0], fenv: [0, 0] }); pintaPagina(); passar(2000);
  ok(visiveis().length == 0, 'sem som fica o desenho calculado');

  // o HISE mudou o tamanho do quadro: o script pede de novo e segue
  app = abre('stage', { nivel: [1, 0, 0, 0, 0, 0, 0, 0] }); passar(200); cfg.tamVivo = 512; passar(200);
  ok(cfg.tamVivo == 1024 && luz().fila[0] == 11, 'tamanho do quadro trocado volta ao certo');

  // nó antigo (sem DisplayBuffer): nada liga, nada quebra
  cfg.noVelho = true; app = abre('stage', {}); passar(500);
  ok(modos().length == 0 && app.eval('VIVO.novo') === false, 'com o nó antigo nada muda');

  console.log(`${casos} conferências ao vivo, ${erros} problema(s)`);
  if (erros) process.exitCode = 1;
};
if (require.main === module) {
  try { execFileSync('node', [SIM, path.join(__dirname, '../../hise/Scripts'), '/dev/null', JSON.stringify({ roteiro: __filename })], { stdio: 'inherit', env: { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') } }); } catch (e) { process.exit(1); }
}
