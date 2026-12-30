// Programas de fábrica (bancos K1, K2..., KVPresets.js), fora do HISE.
// Confere: todo ajuste existe e está na faixa; juntos usam todos os motores, pianos, órgãos, filtros e efeitos;
// cada um abre igual, qualquer que seja o programa de antes, sem mexer nos ajustes do SETTINGS nem nos
// bancos A a H; o STORE copia para A a H e abre com o mesmo som; favoritos, lista, busca e LOAD acham o programa.
// uso: node tools/qa/testar-fabrica.js [pasta]     (com a pasta, grava os ajustes de cada programa para o kv-demos --eventos)
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const SIM = path.join(__dirname, '../../layout/boutique-tela/codigo/sim-telas.js');
const NV = 'C:/KV/KVStage/kvnord/';

module.exports = async ({ cfg, disco, recomecar, passar }) => {
  let erros = 0, casos = 0;
  const ok = (certo, nome) => { casos++; if (!certo) { erros++; console.log('  ERRO: ' + nome); } };
  let app = recomecar();
  passar(200000);  // passa o aviso da pasta NORD, que aqui não tem motor para responder
  const j = (e) => JSON.parse(app.eval(`JSON.stringify(${e})`));
  const fab = j('KV_FAB'), kvp = j('KVP'), rng = j('KVP_RANGE'), off = j('KVP_OFFSET'), L = j('LISTS'), sons = j('SYN_FACTORY');
  const synP = j('SYN_LAYER_P'), orgP = j('ORG_LAYER_P');
  const todos = fab.flatMap((b, i) => b.progs.map((p, n) => ({ ...p, b: i, n })));
  const de = 8 + app.eval('nordBanks()');

  // os dados
  const fora = [];
  const ve = (p, v, so) => { for (const [k, x] of Object.entries(v)) if (kvp[k] === undefined || (so && !so[k])) fora.push(`${p.nome}: ${k} não existe ali`); else if (x < rng[kvp[k]][0] || x > rng[kvp[k]][1]) fora.push(`${p.nome}: ${k} = ${x} fora da faixa`); };
  for (const p of todos) {
    ve(p, p.p);
    for (const c of p.syn || []) { ve(p, c.v, synP); if (c.som && !sons.some((s) => s.nome == c.som)) fora.push(`${p.nome}: som ${c.som} não existe`); if (!(c.g > 0 && c.g <= 1.4)) fora.push(`${p.nome}: volume ${c.g}`); }
    for (const c of p.org || []) { ve(p, c.v, orgP); if (!(c.g > 0 && c.g <= 1.4)) fora.push(`${p.nome}: volume ${c.g}`); }
    if (p.p.SynthOn != (p.syn ? 1 : undefined) || p.p.OrganOn != (p.org ? 1 : undefined)) fora.push(`${p.nome}: seção ligada sem camada, ou ao contrário`);
  }
  ok(fora.length == 0, `ajustes: ${fora.slice(0, 5).join(' | ')}`);
  ok(new Set(todos.map((p) => p.nome)).size == todos.length, 'nomes sem repetir');
  ok(fab.every((b) => b.progs.length == 10), 'todo banco tem 10 programas');

  // abrir: o estado de cada um, na ordem e de trás para a frente, com os ajustes do SETTINGS mexidos no meio
  const fica = [...j('SET_PARAMS'), ...j('FAB_FICA'), 'PianoModel'];
  const pos = (k) => kvp[k] - off;
  const estado = () => j('kvValues');
  const abre = (p) => app.eval(`openProgram(${de + p.b}, ${p.n})`);
  app.eval('kvSet("OutputBoost", 9); kvSet("Realism", 0.5); kvSet("MasterGain", 0.8); kvSet("OversampleMode", 1)');
  const ida = [], ruins = [];
  for (const p of todos) {
    abre(p); passar(1000);
    const e = estado(), tela = (l) => app.eval(`KV_TELA_RAW["Screen_1_L${l}"]`);
    ida.push(e);
    if (!tela(2).includes(p.nome) || tela(2).includes('*')) ruins.push(`${p.nome}: tela ${tela(2)}`);
    if (tela(6) != p.u) ruins.push(`${p.nome}: dica ${tela(6)}`);
    ['Piano', 'Synth', 'Organ'].forEach((s, i) => { const lig = e[pos(s + 'On')] > 0.5; if (lig != (i == 0 ? p.p.PianoOn === undefined : i == 1 ? !!p.syn : !!p.org) || lig == tela(3 + i).endsWith('– – –')) ruins.push(`${p.nome}: ${s} na tela ${tela(3 + i)}`); });
    if (e[pos('OutputBoost')] != 9 || e[pos('Realism')] != 0.5 || e[pos('MasterGain')] != 0.8 || e[pos('OversampleMode')] != 1) ruins.push(`${p.nome}: mexeu nos ajustes do SETTINGS`);
    if (p.p.PianoModel && app.eval('PIANOS[pianoIndex].model') != p.p.PianoModel) ruins.push(`${p.nome}: piano errado na tela`);
    e.forEach((v, i) => { const r = rng[i + off]; if (v < r[0] - 1e-6 || v > r[1] + 1e-6) ruins.push(`${p.nome}: valor ${i} fora da faixa`); });
  }
  ok(ruins.length == 0, `abrir: ${ruins.length} problemas. ${ruins.slice(0, 5).join(' | ')}`);
  const difer = [];
  for (const p of [...todos].reverse()) {
    app.eval('kvSet("Cutoff", 333); kvSet("Transpose", 5); kvSet("SynBCutoff", 444); kvSet("PianoBMod1On", 1); LAYER.syn = 2; LAYER.org = 1; kvSet("Cutoff", 555)');
    abre(p); passar(1000);
    const e = estado(), i = todos.indexOf(p), q = e.findIndex((v, k) => v != ida[i][k] && !fica.some((f) => pos(f) == k));
    if (q >= 0) difer.push(`${p.nome} (${Object.keys(kvp).find((k) => pos(k) == q)})`);
  }
  ok(difer.length == 0, `abre igual depois de qualquer outro: ${difer.slice(0, 5).join(' | ')}`);
  ok(!Object.keys(disco).some((f) => f.startsWith('PRESETS/')), 'abrir um programa de fábrica não grava nada nos bancos');

  // o EDITAR do piano abre a página do instrumento que está tocando (a cauda e o armário abriam a do piano elétrico)
  const pagina = (m) => { app.eval(`kvSet("PianoModel", ${m}); onEditButton(EditPiano, 1)`); return app.eval('EditPanel.data.title'); };
  const titulos = app.eval('PIANO_ENGINE').map((x, m) => { const t = pagina(m), quer = { piano: 'PIANO', clav: 'CLAVINET D6', cauda: 'PIANO DE CAUDA', armario: 'PIANO DE ARMARIO' }[x] || 'PIANO ELETRICO'; return t == quer ? '' : `${x}: ${t}`; }).filter(Boolean);
  const passam = app.eval('PIANO_ENGINE').filter((x, m) => { pagina(m); return j('EditPanel.data.boxes').some((c) => c[1] < 424 && c[1] + c[3] > 426); });
  app.eval('onEditClose(EditClose, 1)');
  ok(passam.length == 0, `blocos do EDITAR por cima do AMP: ${passam}`);
  const semIr = app.eval('PIANO_ENGINE.filter((x) => !ENGINE_WORDS[x])');
  ok(semIr.length == 0, `pianos sem as pastas de IR deles: ${semIr}`);
  ok(titulos.length == 0, `página do EDITAR de cada piano: ${titulos.join(' | ')}`);

  // todos os módulos: cada motor, piano, órgão, filtro e efeito aparece ligado em algum programa
  const v = (e, k) => e[pos(k)];
  const camadas = ida.flatMap((e) => ['', 'SynB', 'SynC', 'SynD'].map((x, l) => ({ e, x, on: v(e, 'SynthOn') && v(e, `SynthLayer${'ABCD'[l]}On`) }))).filter((c) => c.on);
  const falta = [];
  const cobre = (nome, n, tem, ini = 0) => { const s = []; for (let i = ini; i < n; i++) if (!tem(i)) s.push(i); if (s.length) falta.push(`${nome} ${s}`); };
  cobre('motor', L.osc.length, (i) => camadas.some((c) => v(c.e, c.x + 'OscMode') == i));
  cobre('filtro', L.filter.length, (i) => camadas.some((c) => v(c.e, c.x + 'FilterOn') && v(c.e, c.x + 'FilterType') == i));
  cobre('voz', L.voice.length, (i) => camadas.some((c) => v(c.e, c.x + 'VoiceMode') == i));
  cobre('piano', app.eval('MODELS.length') + 1, (i) => ida.some((e) => v(e, 'PianoOn') && v(e, 'PianoModel') == i), 1);
  cobre('órgão', L.model.length, (i) => ida.some((e) => v(e, 'OrganOn') && v(e, 'OrganModel') == i));
  const S = ['Piano', 'Synth', 'Organ'], fx = (liga, tipo, i) => ida.some((e) => S.some((s) => v(e, s + 'On') && v(e, s + liga) && v(e, s + tipo) == i));
  cobre('MOD 1', L.mod1.length, (i) => fx('Mod1On', 'Mod1Type', i));
  cobre('MOD 2', L.mod2.length, (i) => fx('Mod2On', 'Mod2Type', i));
  cobre('AMP', L.amp.length, (i) => fx('AmpOn', 'AmpType', i));
  cobre('reverb', L.reverb.length, (i) => fx('ReverbOn', 'ReverbType', i));
  for (const k of ['CompOn', 'DelayOn', 'RigOn']) if (!S.every((s) => ida.some((e) => v(e, s + 'On') && v(e, s + k))) && k != 'RigOn') falta.push(k);
  for (const k of ['SynthRigOn', 'PianoRigOn', 'VocOn', 'TapeOn', 'TrafoOn', 'RotaryFast', 'PercOn', 'SynthLayerDOn', 'OrganLayerBOn', 'ArpMode', 'MorphWheelCutoff', 'MorphAtCutoff', 'MorphPedalCutoff']) if (!ida.some((e) => v(e, k) > 0)) falta.push(k);
  if (!ida.some((e) => v(e, 'SynthKeyHigh') < 100) || !ida.some((e) => v(e, 'PianoKeyLow') > 21)) falta.push('divisão do teclado');
  ok(falta.length == 0, `módulos sem programa: ${falta.join(' | ')}`);

  // STORE copia para A a H, e a cópia abre com o mesmo som
  const copia = [];
  for (const p of todos.filter((_, i) => i % 7 == 0)) {
    abre(p); passar(1000);
    const antes = estado(), nomes = j('[NAMES.syn, NAMES.org]');
    app.eval('storeStart(""); bank = 2; storePick(4); progConfirm()');
    abre(todos[3]); passar(1000);
    app.eval('openProgram(2, 4)'); passar(1500);
    const depois = estado();
    if (depois.some((x, k) => Math.abs(x - antes[k]) > 1e-6) || JSON.stringify(j('[NAMES.syn, NAMES.org]')) != JSON.stringify(nomes)) copia.push(p.nome);
  }
  ok(copia.length == 0, `STORE de um programa de fábrica: ${copia.join(' | ')}`);
  // gravar por cima da fábrica não: o SAVE PROG avisa
  abre(todos[12]);
  const btn = (id) => app.eval(`onProgramCmd(Content.getComponent("${id}"), 1)`);
  btn('Btn_SAVE_PROG_1');
  ok(app.eval('KV_TELA_RAW["Screen_1_L6"]').includes('de fábrica') && app.eval('PST.mode') == '', 'SAVE PROG avisa que o banco é de fábrica');
  app.eval('kvSet("PianoWidth", 0.1)'); btn('Btn_LOAD_1');
  ok(app.eval('kvGet("PianoWidth")') == 1, 'LOAD desfaz as mudanças');
  // setas: do A para trás cai no último banco de fábrica
  app.eval('bank = 0; progBank(-1)');
  ok(app.eval('KV_TELA_RAW["Screen_1_L1"]').includes(`K${fab.length} ${fab[fab.length - 1].nome}`), 'a seta para trás, do banco A, abre a fábrica');
  // favorito, lista e busca
  const id = app.eval(`progName(${de + 1}, 2)`);
  app.eval(`tlFavToggle("prog|${id}")`);
  ok(id == 'K0013' && j('tlFavRows("prog")')[0][1] == todos[12].nome, `favorito ${id} acha o programa`);
  ok(j('tlBanks()').filter((r) => /^K\d/.test(r[1])).length == fab.length && j('tlBanks()').some((r) => r[1] == 'FABRICA'), 'a lista mostra os bancos de fábrica');
  app.eval('TL_ST.screen = 0; tlPool(); TL_ST.q = "gospel"');
  ok(j('tlSearchRows()').filter((r) => /Gospel/.test(r[1])).length >= 2, 'a busca acha os programas de fábrica');

  // com a pasta NORD importada, os bancos N ficam antes e nenhum dos dois muda de nome
  cfg.arquivos = { [NV + 'nord-programas.json']: JSON.stringify({ lista: Array.from({ length: 23 }, (_, i) => ({ nome: `Nord ${i}`, origem: 'x' })) }) };
  app = recomecar();
  passar(3000);
  ok(app.eval('bankName(10)') == 'N3' && app.eval('bankName(11)') == 'K1' && app.eval('progName(11, 0)') == 'K0001' && app.eval('progLabel(10, 2)') == 'Nord 22' && app.eval('progLabel(11, 0)') == todos[0].nome && app.eval('progSlots(10)') == 3 && app.eval('progSlots(11)') == 10, 'com a pasta NORD, os bancos N e K convivem');

  if (cfg.saida) {
    const nome = Object.keys(kvp).filter((k) => kvp[k] >= off);
    todos.forEach((p, i) => fs.writeFileSync(path.join(cfg.saida, `K${String(i + 1).padStart(4, '0')}.txt`), `# ${p.nome}\n` + nome.filter((k) => ida[i][pos(k)] != rng[kvp[k]][2] && !fica.slice(0, -1).includes(k)).map((k) => `param ${k} ${ida[i][pos(k)]}`).join('\n') + '\n'));
  }
  console.log(`${casos} conferências dos programas de fábrica (${todos.length} em ${fab.length} bancos), ${erros} problema(s)`);
  if (erros) process.exitCode = 1;
};
if (require.main === module) {
  const dir = fs.mkdtempSync(path.join(require('os').tmpdir(), 'kv-fab-'));
  const cfg = path.join(dir, 'cfg.json');
  const saida = process.argv[2] ? path.resolve(process.argv[2]) : '';
  if (saida) fs.mkdirSync(saida, { recursive: true });
  fs.writeFileSync(cfg, JSON.stringify({ roteiro: __filename, saida }));
  try { execFileSync('node', [SIM, path.join(__dirname, '../../hise/Scripts'), '/dev/null', '@' + cfg], { stdio: 'inherit', env: { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') } }); } catch (e) { process.exitCode = 1; }
  fs.rmSync(dir, { recursive: true });
}
