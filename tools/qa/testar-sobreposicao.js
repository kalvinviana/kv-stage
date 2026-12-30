// Nada do STAGE pode aparecer (nem receber clique) por cima do EDITAR, do SETTINGS, da BOUTIQUE ou de uma lista aberta.
// O simulador desenha na ordem dos scripts, mas o HISE não: a ordem vem do projeto salvo no PC, e peça nova vai para o
// fim, na frente de tudo. Aqui vale o pior caso: toda peça fica na frente da janela, a não ser que o setZLevel resolva.
// Todos os motores tocam, para as luzes estarem acesas. uso: node tools/qa/testar-sobreposicao.js
const path = require('path');
const { execFileSync } = require('child_process');
const SIM = path.join(__dirname, '../../layout/boutique-tela/codigo/sim-telas.js');
const NIVEL = { Back: -1, Default: 0, Front: 1, AlwaysOnTop: 2 };
// peças que ficam na frente de propósito: o canto de puxar a janela e, dentro da BOUTIQUE, a marca do arpejo
const DE_PROPOSITO = { BqArpMarca: 'BqPanel' };

module.exports = async ({ cfg, porId, recomecar, abrirTela, passar, G }) => {
  let erros = 0, casos = 0;
  const erro = (t) => { erros++; console.log('  ERRO: ' + t); };
  const area = (c) => c.props.width * c.props.height;
  const juntos = (a, b) => { const p = a.props, q = b.props; return p.x < q.x + q.width && p.x + p.width > q.x && p.y < q.y + q.height && p.y + p.height > q.y; };
  const cobre = (a, b) => { const p = a.props, q = b.props; return p.x <= q.x && p.y <= q.y && p.x + p.width >= q.x + q.width && p.y + p.height >= q.y + q.height; };
  const nivel = (c) => NIVEL[c.z || 'Default'];
  const confere = (nome) => {
    casos++;
    const topo = Object.values(porId).filter((c) => !c.props.parentComponent && c.props.visible !== false && c.props.width > 1 && c.props.height > 1);
    // janela = painel desenhado e que recebe clique, com três peças ou mais inteiras embaixo dele
    const janelas = topo.filter((c) => c.tipo == 'panel' && c.paint && c.props.enabled !== false && area(c) > 10000 && topo.filter((o) => o !== c && area(o) < area(c) && cobre(c, o)).length > 2);
    for (const j of janelas) for (const c of topo) {
      if (c === j || !juntos(c, j) || DE_PROPOSITO[c.id] == j.id) continue;
      if (janelas.includes(c) && nivel(c) != nivel(j)) continue; // uma janela por cima da outra
      if (c.id.startsWith('Luzes_')) erro(`${nome}: a luz ${c.id} continua ligada embaixo de ${j.id}`);
      else if (!janelas.includes(c) && nivel(c) >= nivel(j)) { erro(`${nome}: ${c.id} fica por cima de ${j.id}`); if (nivel(j) < 1) { console.log(`  (falta ${j.id}.setZLevel)`); break; } }
    }
    return janelas.map((j) => j.id).sort().join();
  };
  const tudo = { nivel: [1, 1, 1, 1, 1, 1, 1, 1] };
  const abre = (tela, js) => { Object.assign(cfg, { tela, vivo: tudo, vals: {}, bq: {} }); const app = recomecar(); abrirTela(app); if (js) app.eval(js); passar(300); return app; };
  const espera = (nome, tela, js, quais) => { const app = abre(tela, js), tem = confere(nome); if (tem != quais) erro(`${nome}: janelas abertas ${tem || 'nenhuma'}, esperado ${quais || 'nenhuma'}`); return app; };

  espera('STAGE', 'stage', '', '');
  for (const p of ['piano', 'acu', 'ep', 'clav', 'organ', 'synth', 'synthx', 'synthc', 'synthm', 'master']) espera('EDITAR ' + p, 'edit:' + p, '', 'EditPanel');
  espera('SETTINGS', 'stage', 'settingsShow();', 'SettingsPanel');
  espera('SETTINGS por cima do EDITAR', 'edit:synth', 'settingsShow();', 'EditPanel,SettingsPanel');
  for (let aba = 0; aba < 7; aba++) espera('BOUTIQUE aba ' + aba, 'boutique:' + aba, '', 'BqPanel');
  espera('BOUTIQUE com o arpejo', 'boutique:3', 'BQ.arp = 1;', 'BqPanel');
  espera('BOUTIQUE por cima do EDITAR', 'edit:synth', 'bqOpen(2);', 'BqPanel,EditPanel');
  for (const [l, n] of [['1_L1', 1], ['1_L2', 1], ['2_L1', 2], ['2_L2', 2], ['3_L1', 3], ['3_L2', 3], ['4_L1', 4], ['4_L2', 4]]) espera('lista ' + l, 'stage', `tlOpen("Screen_${l}");`, 'TelaLista' + n);

  // lista aberta no visor e a pessoa abre uma janela: a lista fecha e não volta quando a janela fecha
  for (const [l, n] of [['1_L2', 1], ['2_L1', 2], ['3_L1', 3], ['4_L1', 4]]) {
    const janelas = ['piano', 'acu', 'ep', 'clav', 'organ', 'synth', 'master'].map((p) => ['EDITAR ' + p, `editOpen("${p}");`, 'EditPanel']);
    janelas.push(['SETTINGS', 'settingsShow();', 'SettingsPanel'], ['BOUTIQUE', 'bqOpen(2);', 'BqPanel']);
    for (const [nome, js, painel] of janelas) {
      const app = espera(`${nome} com a lista ${l} aberta`, 'stage', `tlOpen("Screen_${l}");${js}`, painel);
      app.eval(`${painel}.set("visible", false);`); passar(300);
      if (porId['TelaLista' + n].props.visible !== false) erro(`${nome} fechado: a lista ${l} continua aberta`);
    }
  }

  // fechar devolve as luzes
  const app = abre('stage', 'settingsShow();');
  app.eval('SettingsPanel.set("visible", false);'); passar(300);
  for (let i = 1; i < 9; i++) if (porId['Luzes_' + i].props.visible === false) erro(`SETTINGS fechado: a luz Luzes_${i} não voltou`);

  console.log(`${casos} telas com tudo tocando, ${erros} sobreposição(ões)`);
  if (erros) process.exitCode = 1;
};
if (require.main === module) {
  try { execFileSync('node', [SIM, path.join(__dirname, '../../hise/Scripts'), '/dev/null', JSON.stringify({ roteiro: __filename })], { stdio: 'inherit', env: { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') } }); } catch (e) { process.exit(1); }
}
