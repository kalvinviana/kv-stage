// Clica em todos os botões, knobs, seletores e listas de todas as telas do KV Stage (STAGE, EDITAR,
// SETTINGS e BOUTIQUE), fora do HISE, e falha se algum não fizer nada, der erro no script, ficar
// coberto por outro, ou deixar o STAGE mostrando uma coisa diferente do que está valendo.
// uso: node tools/qa/testar-botoes.js [parte do nome da tela]
const fs = require('fs');
const os = require('os');
const path = require('path');
const { execFile } = require('child_process');

const RAIZ = path.join(__dirname, '../..');
const SIM = path.join(RAIZ, 'layout/boutique-tela/codigo/sim-telas.js');
const SCR = path.join(RAIZ, 'hise/Scripts');
const filtro = process.argv[2] || '';

// disco de mentira: um pouco de cada coisa que o KV lê, para as listas não ficarem vazias
const NV = 'C:/KV/KVStage/kvnord/', linhas = (n, f) => Array.from({ length: n }, (_, i) => f(i + 1)).join('\n');
const piano = (n, cat) => ({ nome: n, cat, path: `C:/NORD/${n}.npno` });
const ns4 = {
  secoes: [1, 1, 1], pno: [1, 1], syn: [1, 1, 0], niveis: [0.7, 0.6, 0.5, 0.4, 0.3, 0.6, 0.5], fx: { PianoReverbOn: 1, PianoReverbMix: 0.4, RotaryOn: 1, RotaryFast: 1 },
  synv: [{ Cutoff: 900, ArpMode: 1 }, { OscMode: 1 }, {}], org: [{ model: 0, db: [8, 8, 8, 0, 0, 0, 0, 0, 0], perc: [1, 1, 0, 0], vib: 1, on: 1 }, { model: 1, db: [8, 0, 8, 0, 8, 0, 0, 0, 0], perc: [0, 0, 0, 0], vib: 0, on: 0 }],
};
const programa = (n, i) => ({ nome: n, cat: 'Pop', origem: 'backup.ns4b', pianos: [i % 2 ? 'C:/NORD/Royal Grand.npno' : '', 'C:/NORD/White Grand.npno'], amostras: ['C:/NORD/Strings.nsmp', '', ''], faltando: i % 2 ? [] : ['Wurlitzer'], pianoCat: 'Grand', ns4 });
const ARQUIVOS = {
  [NV + 'irs.txt']: linhas(60, (i) => `Sala ${i}`), [NV + 'wavetables.txt']: linhas(6, (i) => `Tabela ${i}`), [NV + 'fm-nomes.txt']: linhas(40, (i) => `VOZ DX ${i}`),
  [NV + 'irs-gabinete.txt']: linhas(6, (i) => `${i < 4 ? 'Rhodes' : 'Guitarra'}|Falante ${i}`), [NV + 'irs-leslie.txt']: linhas(4, (i) => `Leslie 122|Caixa ${i}`), [NV + 'irs-corpo.txt']: linhas(4, (i) => `Piano|Corpo ${i}`),
  'C:/KV/kv-stage/build/Analisar-PC.ps1': '', [NV + 'versao-motor.txt']: 'motor 0.0.0 abc1234 teste', [NV + 'piano-a.txt']: '', [NV + 'settings.json']: '{}',
  [NV + 'synth-sons.json']: JSON.stringify({ lista: [{ nome: 'Meu synth 1', v: { Cutoff: 800 } }] }), [NV + 'orgao-sons.json']: JSON.stringify({ lista: [{ nome: 'Meu orgao 1', v: { Drawbar4: 5 } }] }),
  [NV + 'nord-programas.json']: JSON.stringify({ lista: Array.from({ length: 13 }, (_, i) => ({ nome: `Nord ${i + 1}`, origem: 'x' })) }),
  [NV + 'catalogo.json']: JSON.stringify({ token: 'x', pasta: 'C:/NORD', pianos: [piano('Royal Grand', 'Grand'), piano('White Grand', 'Grand'), piano('Black Upright', 'Upright'), piano('Bright Tack', 'Upright'), piano('EP1 Deep Timbre', 'Electric')], amostras: [{ nome: 'Strings', cat: 'Strings', path: 'C:/NORD/Strings.nsmp' }, { nome: 'Choir', cat: 'Choir', path: 'C:/NORD/Choir.nsmp' }], programas: [programa('Balada', 1), programa('Funk', 2), programa('Pad', 3)], pacotes: ['backup.ns4b'], erros: [] }),
};
// abre com um piano escolhido nas duas camadas, como no uso de verdade
const PIANOS = 'pianoIndex = 6; showPiano(PIANOS[6].nome, PIANOS[6].cat); loadPianoPath(PIANOS[6].path); HOOK.pianoLayer();';
const PAGINA = '^(?!back|prog|tab|undo|redo|ab|copy|paste|find|etier|motor|chain|amsec|dev|def|save|store|restore)'; // sem a moldura, igual em todas as abas
const casos = [['stage', {}, {}, '']]; // [nome, valores, estado da BOUTIQUE, preparo, tela, só estes alvos]
// STAGE com cada seção na outra camada, com o foco em cada cadeia, o envelope e os motores
casos.push(['stage camada B', {}, {}, 'selectLayer("Piano", 1); selectLayer("Synth", 1); selectLayer("Organ", 1);', 'stage']);
casos.push(['stage envelope', {}, {}, 'CONTROL["Btn_16"](1); Content.getComponent("Btn_16").setValue(1); Content.getComponent("Btn_21").setValue(1);', 'stage', '^Disp_(37|38|39|40)_|^Btn_(16|21)$']);
for (const f of ['Master', 'Synth', 'Organ']) casos.push([`stage efeitos ${f}`, {}, {}, `onFocus(Content.getComponent("Focus_${f}"), 1);`, 'stage', '^(Mod|Amp|Comp|Delay|Reverb|Focus)|^Disp_5[1-8]_']);
for (let m = 1; m <= 20; m++) casos.push([`stage motor ${m}`, {}, {}, `kvSet("OscMode", ${m}); syncSynthPanel();`, 'stage', '^Disp_(15|33|35|36)_|^Screen_3']);
for (const l of ['1_L1', '1_L2', '2_L1', '2_L2', '3_L1', '3_L2', '3_L3', '4_L1', '4_L2']) casos.push([`lista ${l}`, {}, {}, `tlOpen("Screen_${l}");`, 'stage', '^nada$']);
for (const p of ['piano', 'acu', 'ep', 'clav', 'organ', 'synth', 'synthx', 'synthc', 'synthm', 'master']) {
  const modelo = { acu: 'kvSet("PianoModel", 8);', ep: 'kvSet("PianoModel", 1);', clav: 'kvSet("PianoModel", 4);', master: 'editBack = "piano";' }[p] || '';
  casos.push([`edit:${p}`, {}, {}, modelo]);
}
casos.push(['edit:ep CP-80', {}, {}, 'kvSet("PianoModel", 6);', 'edit:ep'], ['edit:synth instrumento', {}, {}, 'SYN_ED.pick[0] = -1; synLoad(); SYN_ED.inst[0] = 2; kvSet("OscMode", SYN_INST[2].e); kvSet("FilterType", SYN_INST[2].f); synSave();', 'edit:synth']);
casos.push(['settings', {}, {}, 'settingsShow();', 'stage', '^(Set|Prog)'], ['settings midi', {}, {}, 'kvSet("MidiMulti", 1); settingsShow();', 'stage', '^SetCh']);
for (let aba = 0; aba < 7; aba++) casos.push([`boutique:${aba}`, {}, {}, '']);
for (let m = 1; m <= 20; m++) casos.push([`boutique:2 motor ${m}`, { OscMode: m }, {}, '', 'boutique:2', PAGINA]);
for (let c = 0; c < 9; c++) casos.push([`boutique:5 cadeia ${c}`, {}, { fxChain: c }, '', 'boutique:5', PAGINA]);
for (let s = 1; s < 5; s++) casos.push([`boutique:6 secao ${s}`, {}, { amSec: s }, '', 'boutique:6', PAGINA]);
casos.push(['boutique:0 camada B', {}, {}, 'selectLayer("Piano", 1);', 'boutique:0'], ['boutique:1 camada B', {}, {}, 'selectLayer("Organ", 1);', 'boutique:1'], ['boutique:2 camada C', {}, {}, 'selectLayer("Synth", 2);', 'boutique:2']);
casos.push(['boutique:3 arpejo', { ArpMode: 1 }, { arp: 1 }, '', 'boutique:3']);
for (let a = 1; a < 4; a++) casos.push([`boutique:3 arpejo gerais ${a}`, { ArpMode: 1 }, { arp: 1, arpGer: a }, '', 'boutique:3', PAGINA]);
for (let a = 1; a < 10; a++) casos.push([`boutique:3 arpejo faixa ${a}`, { ArpMode: 1, ArpPattern: 9 }, { arp: 1, arpAba: a }, '', 'boutique:3', '^ar[av]$']);
casos.push(['boutique:3 arpejo passos 17-32', { ArpMode: 1, ArpPattern: 9, ArpPatternLength: 32 }, { arp: 1, arpPag: 1 }, '', 'boutique:3', '^ar']);
casos.push(['boutique:3 arpejo camada C', { ArpMode: 1 }, { arp: 1 }, 'selectLayer("Synth", 2);', 'boutique:3', PAGINA]);
casos.push(['boutique:3 arpejo gravando', { ArpMode: 1 }, { arp: 1 }, 'BqPanel.set("visible", true); ardGrava(true);', 'boutique:3', '^ar[fa]$']);
for (const [j, w, h] of [['pequena', 900, 640], ['larga', 1880, 950], ['alta', 900, 1000]]) casos.push([`boutique:3 arpejo janela ${j}`, { ArpMode: 1 }, { arp: 1 }, `BQG.jw = ${w}; BQG.jh = ${h};`, 'boutique:3', '']);
for (const [j, w, h] of [['pequena', 900, 640], ['larga', 1880, 950], ['alta', 900, 1000]]) for (const aba of [0, 2, 3, 5, 6]) casos.push([`boutique:${aba} janela ${j}`, {}, {}, `BQG.jw = ${w}; BQG.jh = ${h};`, `boutique:${aba}`, '']);
casos.push(['boutique:5 tier', {}, { editTier: true }, '', 'boutique:5']);
for (const p of ['ring', 'voz', 'pnolay']) casos.push([`boutique popup ${p}`, {}, { pop: p, popTitle: p }, '', `boutique:${p == 'pnolay' ? 0 : 2}`]);

const env = { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') };
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'kv-botoes-'));
const rodar = ([nome, vals, bq, js, tela, so]) => new Promise((ok) => {
  const cfg = JSON.stringify({ tela: tela || nome, vals, bq, js: PIANOS + js, so, soArea: / janela /.test(nome), arquivos: ARQUIVOS, roteiro: path.join(__dirname, 'cliques.js') });
  execFile(process.execPath, [SIM, SCR, path.join(tmp, 'x.png'), cfg], { env, maxBuffer: 1 << 26 }, (erro, out, err) => {
    let r = null; try { r = JSON.parse(out.trim().split('\n').pop()); } catch (e) { /* sem resposta */ }
    ok({ nome, total: r ? r.total : 0, erros: r ? r.erros : [`o teste parou: ${(err || String(erro)).split('\n').filter((l) => /Error|^\s+at /.test(l)).slice(0, 4).join(' ')}`] });
  });
});

(async () => {
  const fila = casos.filter((c) => c[0].includes(filtro)), n = fila.length, res = [];
  await Promise.all(Array.from({ length: Math.max(1, os.cpus().length) }, async () => { while (fila.length) res.push(await rodar(fila.shift())); }));
  fs.rmSync(tmp, { recursive: true, force: true });
  res.sort((a, b) => a.nome.localeCompare(b.nome, 'pt', { numeric: true }));
  let erros = 0;
  for (const r of res) if (r.erros.length) { erros += r.erros.length; console.log(`\n${r.nome}\n  ${r.erros.join('\n  ')}`); }
  console.log(`\n${res.reduce((s, r) => s + r.total, 0)} ações em ${n} telas, ${erros} problemas`);
  process.exit(erros ? 1 : 0);
})();
