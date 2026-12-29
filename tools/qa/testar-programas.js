// Gravar e abrir programas, fora do HISE: IMPORTAR TUDO, STORE e SAVE PROG. O simulador grava como o HISE
// 4.1.0 (com um nome em vez do arquivo ele espera 300 ms e grava ao lado do último programa aberto).
// uso: node tools/qa/testar-programas.js [catalogo.json de verdade]
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const SIM = path.join(__dirname, '../../layout/boutique-tela/codigo/sim-telas.js');
const NV = 'C:/KV/KVStage/kvnord/';

module.exports = async ({ cfg, disco, chamados, recomecar, passar }) => {
  let erros = 0, casos = 0;
  const ok = (certo, nome) => { casos++; if (!certo) { erros++; console.log('  ERRO: ' + nome); } };
  const arquivo = (p) => disco['PRESETS/' + p + '.preset'];
  const janelas = () => chamados.filter((c) => c.startsWith('janela')).length;
  // valor de um parâmetro dentro de um programa gravado
  const valor = (app, p, nome) => arquivo(p) && JSON.parse(arquivo(p)).KVState[app.eval(`KVP["${nome}"] - KVP_OFFSET`)];
  const importar = (app, n) => { app.eval('onProgAll(ProgAll, 1)'); passar(60 * (n + 5) + 1000); };

  let app = recomecar();
  passar(3000);
  ok(app.eval('PROG_BTN.every((b) => Content.getComponent(b).getValue() == 0)'), 'nenhum botão PROGRAM nasce apertado (o primeiro clique vale)');
  app.eval('kvSet("PianoOn", 1); kvSet("PianoLayerAOn", 1); NAMES.pnoA = "Teste"; updateScreens()');
  ok(app.eval('KV_TELA_RAW["Screen_1_L3"]').includes('Teste'), 'PIANO ligado mostra o nome');
  app.eval('Content.getComponent("Piano_OnOff").setValue(0); onControl(Content.getComponent("Piano_OnOff"), 0)');
  ok(!app.eval('KV_TELA_RAW["Screen_1_L3"]').includes('Teste'), 'PIANO desligado no botão apaga o nome na hora');
  app = recomecar();
  passar(3000);
  const progs = JSON.parse(disco[NV + 'catalogo.json']).programas, num = (i) => 'N' + String(i + 1).padStart(4, '0');
  importar(app, progs.length);
  ok(!app.eval('NORD_IMPORT.on'), 'a importação termina');
  ok(progs.every((p, i) => arquivo(num(i))), 'todo programa importado vira um arquivo');
  const troc = progs.filter((p, i) => p.ns4 && p.ns4.secoes && arquivo(num(i)) && ['PianoOn', 'SynthOn', 'OrganOn'].some((s, k) => valor(app, num(i), s) != p.ns4.secoes[k]));
  ok(troc.length == 0, `cada arquivo tem o som do seu programa (${troc.length} trocados)`);
  // teclados em que o synth é só de amostras (somNaAmostra): a oitava do programa vale na amostra
  if (progs.some((p) => p.ns4 && p.ns4.somNaAmostra)) {
    const comSom = progs.map((p, i) => [p, i]).filter(([p]) => p.ns4 && p.ns4.synv && p.amostras[0] && app.eval(`nordFindSample(${JSON.stringify(p.amostras[0])})`) >= 0 && p.ns4.synv[0].Pitch);
    const tortos = comSom.filter(([p, i]) => valor(app, num(i), 'Pitch') != (p.ns4.somNaAmostra ? p.ns4.synv[0].Pitch : 0));
    ok(comSom.length > 0 && tortos.length == 0, `a amostra toca na oitava do programa só nos teclados de amostras (${tortos.length} errados)`);
  }
  ok(app.eval('program') === 0 && app.eval('kvGet("PianoOn")') == progs[0].ns4.secoes[0], 'no fim abre o primeiro importado');
  // de novo, por cima: sem janela do HISE no meio
  importar(app, progs.length);
  ok(janelas() == 0, 'importar de novo não abre janela de confirmação');

  // ABRIR: cada programa põe no motor o piano e as amostras dele e mostra o nome certo na tela
  const nomeP = (c) => c.split('/').pop();
  const abre = (n) => { app.eval(`openProgram(${8 + Math.floor(n / 10)}, ${n % 10})`); passar(1500); };
  const pianos = app.eval('PIANOS'), estado = () => app.eval('({a: ABERTO.pnoA, b: ABERTO.pnoB, smp: ABERTO.smp.slice(), l2: KV_TELA_RAW["Screen_2_L2"], m: kvGet("PianoModel"), pno: kvGet("PianoOn"), bOn: kvGet("PianoLayerBOn")})');
  const confere = (de, passo) => {
    const ruins = [];
    for (let i = 0; i < progs.length; i += passo) {
      const p = progs[i], pa = p.pianos[0] || '', pb = p.pianos[1] || '';
      abre(i);
      const e = estado(), tem = (x) => x && pianos.find((q) => q.path == x);
      if (tem(pa) && (e.a != pa || e.m != 0 || !e.l2.includes(tem(pa).nome))) ruins.push(`${i} ${p.nome}: piano ${nomeP(pa)}, motor ${nomeP(e.a)}, tela ${e.l2}`);
      const ns4 = p.ns4 && p.ns4.secoes;
      if (tem(pb) && e.b != pb || (tem(pb) && ns4 ? e.bOn != p.ns4.pno[1] : e.bOn > 0)) ruins.push(`${i} ${p.nome}: piano B`);
      if (ns4 && e.pno != p.ns4.secoes[0]) ruins.push(`${i} ${p.nome}: seção piano`);
      // tela principal: seção desligada não mostra nome
      ['Piano', 'Synth', 'Organ'].forEach((s, k) => { if (app.eval(`kvGet("${s}On")`) < 0.5 && !app.eval(`KV_TELA_RAW["Screen_1_L${3 + k}"]`).endsWith('– – –')) ruins.push(`${i} ${p.nome}: ${s} desligado com nome na tela`); });
      for (let l = 0; l < 3; l++) if ((p.amostras[l] || '') != e.smp[l] && app.eval(`nordFindSample(${JSON.stringify(p.amostras[l] || '')})`) >= 0) ruins.push(`${i} ${p.nome}: amostra ${l}`);
    }
    ok(ruins.length == 0, `${de}: ${ruins.length} programas errados. ${ruins.slice(0, 4).join(' | ')}`);
  };
  const passo = Math.max(1, Math.floor(progs.length / 120));
  confere('abrir programa gravado', passo);
  // de volta para o mesmo programa: o piano que já está aberto não é lido de novo do disco
  const comPiano = progs.findIndex((p) => pianos.some((q) => q.path && q.path == p.pianos[0]));
  if (comPiano >= 0) {
    abre(comPiano); disco[NV + 'piano-a.txt'] = 'marca'; abre(comPiano);
    ok(disco[NV + 'piano-a.txt'] == 'marca', 'o piano já aberto não é pedido de novo');
  }
  // lista importada sem os arquivos (importação de antes da 0.36.2): o som sai do catálogo
  for (const k of Object.keys(disco)) if (/PRESETS\/N\d+/.test(k)) delete disco[k];
  confere('abrir programa sem arquivo', passo);

  // STORE num KV que nunca abriu programa, e gravar por cima
  app = recomecar();
  passar(3000);
  app.eval('kvSet("PianoOn", 1); KVState.setValue(kvValues); progSave(0, 1, "Teste")');
  ok(arquivo('A02') && valor(app, 'A02', 'PianoOn') == 1, 'STORE grava na hora, mesmo sem programa aberto');
  app.eval('kvSet("PianoOn", 0); KVState.setValue(kvValues); progSave(0, 1, "")');
  ok(valor(app, 'A02', 'PianoOn') == 0 && janelas() == 0, 'gravar por cima troca o programa sem janela');

  // o piano escolhido volta com o programa, e o modelado também
  // os modelados vêm primeiro na lista; o primeiro piano de amostras vem logo depois deles
  const nm = app.eval('MODELS.length');
  if (pianos.length > nm + 1) {
    app.eval(`selectLayer("Piano", 0); pianoIndex = ${nm - 1}; pianoStep(1)`); passar(1500);
    const quer = app.eval(`PIANOS[${nm}].path`);
    app.eval('progSave(0, 3, "Amostra"); pianoIndex = 0; pianoStep(-1); pianoStep(1)'); passar(1500);
    app.eval(`progSave(0, 4, "Modelo"); pianoIndex = ${nm}; pianoStep(1)`); passar(1500);
    app.eval('openProgram(0, 3)'); passar(1500);
    ok(estado().a == quer && estado().m == 0 && estado().l2.includes(app.eval(`PIANOS[${nm}].nome`)), 'STORE guarda o piano de amostras e o LOAD devolve');
    app.eval('openProgram(0, 4)'); passar(1500);
    ok(estado().m == 1, 'STORE guarda o piano modelado e o LOAD devolve');
  }

  // ESCALA .SCL da cauda e do armário: um .scl de 12 notas vira o temperamento SCALA (em cents ou em
  // razões); um de outro tamanho é recusado e não mexe no que estava
  app = recomecar();
  passar(3000);
  const scl = (nome, notas) => `! ${nome}.scl\n!\n${nome}\n ${notas.length}\n!\n${notas.join('\n')}\n`;
  const aplica = (txt) => app.eval(`scalaAplica(${JSON.stringify(txt)}, "x.scl")`);
  const cents = (i) => app.eval(`kvGet("PianoTemperCents${i}")`);
  ok(aplica(scl('Werckmeister III', ['90.225', '192.18', '294.135', '390.225', '498.045', '588.27', '696.09', '792.18', '888.27', '996.09', '1092.18', '2/1'])) === true && app.eval('kvGet("PianoTemper")') == 7, 'um .scl de 12 notas abre no temperamento SCALA');
  ok(Math.abs(cents(1) + 9.775) < 0.02 && Math.abs(cents(7) + 3.91) < 0.02 && cents(0) == 0, 'os cents do .scl chegam ao motor');
  ok(aplica(scl('Justa', ['16/15', '9/8', '6/5', '5/4  terca', '4/3', '45/32', '3/2', '8/5', '5/3', '9/5', '15/8', '2'])) === true && Math.abs(cents(1) - 11.73) < 0.02 && Math.abs(cents(4) + 13.69) < 0.02, 'um .scl em razões também abre');
  ok(aplica(scl('19 notas', Array.from({ length: 19 }, (_, i) => String(((i + 1) * 1200 / 19).toFixed(3))))) === false && Math.abs(cents(4) + 13.69) < 0.02 && app.eval('BQ.msg').includes('19 notas'), 'um .scl de 19 notas é recusado e não muda nada');
  ok(aplica(scl('torta', ['100.', '200.', '300.', '400.', '500.', '600.', '700.', '800.', '900.', '1000.', '1100.', '1250.'])) === false, 'um .scl que não fecha na oitava é recusado');

  // disco que não grava: a tela avisa e o programa não aparece como gravado
  cfg.discoCheio = true;
  app = recomecar();
  passar(3000);
  app.eval('progSave(0, 2, "Perdido")');
  ok(app.eval('KV_TELA_RAW["Screen_1_L6"]').includes('NAO GRAVOU') && app.eval('PROG_NAMES.o["A03"]') === undefined, 'a tela avisa quando não gravou');
  // gravar por cima com o disco cheio: o programa antigo continua lá, igual
  cfg.discoCheio = false;
  app.eval('progSave(0, 5, "Velho")');
  const velho = app.eval('progFile(0, 5).loadAsString()');
  cfg.discoCheio = true;
  app.eval('progSave(0, 5, "Novo")');
  ok(app.eval('progFile(0, 5).isFile()') && app.eval('progFile(0, 5).loadAsString()') === velho && app.eval('PROG_NAMES.o["A06"]') === 'Velho', 'gravar por cima sem conseguir deixa o programa antigo');
  ok(!app.eval('progFile(0, 5).getParentDirectory().getChildFile("A06.preset.bak").isFile()'), 'a cópia .bak não fica sobrando');
  cfg.discoCheio = false;
  app.eval('progSave(0, 5, "Novo")');
  ok(app.eval('PROG_NAMES.o["A06"]') === 'Novo' && !app.eval('progFile(0, 5).getParentDirectory().getChildFile("A06.preset.bak").isFile()'), 'gravar por cima com o disco bom troca o programa e não deixa .bak');
  cfg.discoCheio = true;
  importar(app, progs.length);
  ok(app.eval('KV_TELA_RAW["Screen_1_L6"]').includes('NAO foram gravados'), 'a importação avisa quando não gravou');

  console.log(`${casos} conferências de programas (${progs.length} importados), ${erros} problema(s)`);
  if (erros) process.exitCode = 1;
};
if (require.main === module) {
  const programa = (i) => ({
    nome: `Prog ${i}`, cat: 'Pop', origem: 'backup.ns4b', pianos: [i % 4 ? `C:/NORD/P${i % 4}.npno` : '', i % 3 == 1 ? 'C:/NORD/P4.npno' : ''], amostras: [i % 2 ? `C:/NORD/S${i % 5}.nsmp` : '', '', ''], faltando: [], pianoCat: 'Grand',
    ns4: { secoes: [i % 2 ? 0 : 1, i % 3 ? 1 : 0, i % 5 ? 0 : 1], pno: [1, i % 3 ? 1 : 0], syn: [1, 0, 0], niveis: [1, 1, 1, 1, 1, 1, 1], fx: {}, somNaAmostra: i % 3 ? 0 : 1, synv: [{ Pitch: 12 }, {}, {}], org: [0, 1].map(() => ({ on: 0, model: 0, db: [8, 8, 8, 0, 0, 0, 0, 0, 0], vib: 0, perc: [0, 0, 0, 0] })) },
  });
  const cat = process.argv[2] ? fs.readFileSync(process.argv[2], 'utf8') : JSON.stringify({ token: 'x', pasta: 'C:/NORD', pianos: [1, 2, 3, 4].map((i) => ({ nome: `Piano ${i}`, cat: 'Grand', path: `C:/NORD/P${i}.npno` })), amostras: [0, 1, 2, 3, 4].map((i) => ({ nome: `Cordas ${i}`, cat: 'Strings', path: `C:/NORD/S${i}.nsmp` })), programas: Array.from({ length: 37 }, (_, i) => programa(i)), pacotes: [], erros: [] });
  const dir = fs.mkdtempSync(path.join(require('os').tmpdir(), 'kv-prog-'));
  // o catálogo de verdade não cabe na linha de comando: vai por um arquivo
  const cfg = path.join(dir, 'cfg.json');
  fs.writeFileSync(cfg, JSON.stringify({ roteiro: __filename, arquivos: { [NV + 'catalogo.json']: cat } }));
  try { execFileSync('node', [SIM, path.join(__dirname, '../../hise/Scripts'), '/dev/null', '@' + cfg], { stdio: 'inherit', env: { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') } }); } catch (e) { process.exitCode = 1; }
  fs.rmSync(dir, { recursive: true });
}
