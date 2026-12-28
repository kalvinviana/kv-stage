// Sons de fábrica do synth e .kvsyn (EXPORTAR / IMPORTAR), fora do HISE.
// Confere: todo som usa parâmetros que existem e dentro da faixa; o instrumento (i) de cada som é o
// do motor e do filtro dele; os grupos ficam juntos; cada instrumento tem sons; o som abre o
// instrumento; exportar e importar devolvem o mesmo som; programa antigo acha o som pelo nome.
// uso: node tools/qa/testar-sons-synth.js
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const SIM = path.join(__dirname, '../../layout/boutique-tela/codigo/sim-telas.js');

const rs0 = () => fs.readFileSync(path.join(__dirname, '../kv-nord/src/cenarios.rs'), 'utf8');
module.exports = async ({ cfg, disco, recomecar, passar }) => {
  let erros = 0, casos = 0;
  const ok = (certo, nome) => { casos++; if (!certo) { erros++; console.log('  ERRO: ' + nome); } };
  const app = recomecar();
  passar(3000);
  // o que vem do simulador passa por JSON: os arrays de lá não são os daqui
  const j = (e) => JSON.parse(app.eval(`JSON.stringify(${e})`));
  const fab = j('SYN_FACTORY'), inst = j('SYN_INST'), lp = Object.keys(j('SYN_LAYER_P'));
  const kvp = j('KVP'), rng = j('KVP_RANGE');
  const fora = [];
  for (const s of fab) for (const [k, v] of Object.entries(s.v)) {
    if (!lp.includes(k) || kvp[k] === undefined) fora.push(`${s.nome}: ${k} não existe`);
    else if (v < rng[kvp[k]][0] || v > rng[kvp[k]][1]) fora.push(`${s.nome}: ${k} = ${v} fora da faixa`);
  }
  ok(fora.length == 0, `parâmetros dos sons de fábrica: ${fora.slice(0, 5).join(' | ')}`);
  const nomes = fab.map((s) => s.nome);
  ok(new Set(nomes).size == nomes.length, 'nomes de fábrica sem repetir');
  ok(fab[0].nome == 'Synth Init' && Object.keys(fab[0].v).length == 0, 'Synth Init é o primeiro e vazio');
  // grupos juntos: depois de sair de um grupo, ele não volta
  const vistos = [];
  let junto = true;
  fab.forEach((s, i) => { if (!s.g) junto = false; if (i == 0 || s.g != fab[i - 1].g) { if (vistos.includes(s.g)) junto = false; vistos.push(s.g); } });
  ok(junto, 'todo som de fábrica tem grupo e cada grupo fica junto na lista');
  const def = (k) => rng[kvp[k]][2];
  const ruins = [];
  for (const s of fab) if (s.i) {
    const c = inst.find((x) => x.n == s.i);
    const om = s.v.OscMode !== undefined ? s.v.OscMode : def('OscMode'), ft = s.v.FilterType !== undefined ? s.v.FilterType : def('FilterType');
    if (!c) ruins.push(`${s.nome}: instrumento ${s.i} não existe`);
    else if (c.e != om || c.f != ft) ruins.push(`${s.nome}: motor/filtro não são os do ${s.i}`);
  }
  ok(ruins.length == 0, `instrumento de cada som: ${ruins.join(' | ')}`);
  const poucos = inst.slice(1).filter((c) => fab.filter((s) => s.i == c.n).length < 3).map((c) => c.n);
  ok(poucos.length == 0, `cada instrumento tem 3 sons de fábrica ou mais (faltam: ${poucos.join(', ')})`);
  for (const n of ['VOYAGER', 'SUB 37', 'TAURUS', 'MEMORYMOOG', 'POLYMOOG']) ok(inst.some((c) => c.n == n), `instrumento ${n} na lista`);
  // os instrumentos de antes não mudam de lugar (o programa guarda o número)
  const antes = ['LIVRE', 'MINIMOOG', 'PROPHET-5', 'JUPITER-8', 'JUNO-106', 'OB-X', 'CS-80', 'MS-20', 'ARP ODYSSEY', 'TB-303', 'DX7', 'PPG WAVE', 'PROPHET VS', 'D-50', 'CASIO CZ', 'CASIO VZ', 'SOLINA'];
  ok(antes.every((n, i) => inst[i].n == n), 'instrumentos antigos no mesmo lugar');
  ok(inst.every((c) => c.b.length <= 16), 'no máximo 16 blocos por instrumento (vaga = instrumento * 16 + bloco)');
  // a página de cada instrumento cabe com as duas vagas do EMPRESTAR acima do rodapé
  const altos = inst.slice(1).filter((c, k) => app.eval(`synPlan(${k + 1}, ${c.e}, ${c.f}, [-1, -1], [-1, -1], [[], []]).rows`) > 3).map((c) => c.n);
  ok(altos.length == 0, `página do instrumento em até 3 fileiras (${altos.join(', ')})`);

  // o som abre o instrumento dele
  const idx = (n) => nomes.indexOf(n);
  app.eval(`selectLayer("Synth", 0); applySound("syn", ${idx('Voyager Lead')})`);
  ok(app.eval('SYN_INST[SYN_ED.inst[0]].n') == 'VOYAGER', 'Voyager Lead abre o VOYAGER');
  ok(app.eval('synDetect()') == inst.findIndex((c) => c.n == 'VOYAGER'), 'o EDITAR continua no VOYAGER (não volta para o MINIMOOG)');
  app.eval(`applySound("syn", ${idx('Polymoog Strings')})`);
  ok(app.eval('SYN_INST[SYN_ED.inst[0]].n') == 'POLYMOOG' && app.eval('kvGet("OscMode")') == 15, 'Polymoog Strings abre o POLYMOOG');
  ok(app.eval('soundGroup("syn", NAMES.synIdx[0])') == 'Moog', 'o grupo do som aparece como Moog');

  // EXPORTAR e IMPORTAR
  app.eval(`applySound("syn", ${idx('Sub 37 Bass')})`);
  const p = app.eval('synExportSound()');
  ok(p != '' && disco[p] !== undefined && p.includes('Biblioteca/Synth/Sub 37 Bass.kvsyn'), `EXPORTAR grava o .kvsyn na Biblioteca (${p})`);
  const arq = JSON.parse(disco[p] || '{}');
  ok(arq.formato == 'KV Stage synth' && arq.sons && arq.sons[0].i == 'SUB 37', 'o arquivo diz o formato e o instrumento');
  const nu = app.eval('SOUND_USER.syn.length');
  const n = app.eval(`synImportObject(${JSON.stringify(arq)})`);
  const u = j('SOUND_USER.syn[SOUND_USER.syn.length - 1]');
  ok(n == 1 && app.eval('SOUND_USER.syn.length') == nu + 1, 'IMPORTAR põe o som em Meus sons');
  ok(u.nome == 'Sub 37 Bass 2', `nome repetido ganha número (${u.nome})`);
  ok(u.i == 'SUB 37' && lp.every((k) => Math.abs((u.v[k] || 0) - (arq.sons[0].v[k] || 0)) < 1e-9), 'o som importado é o mesmo que foi exportado');
  ok(JSON.parse(disco['C:/KV/KVStage/kvnord/synth-sons.json']).lista.some((s) => s.nome == 'Sub 37 Bass 2'), 'Meus sons é gravado no disco');
  // arquivo estranho: parâmetro que não existe sai, valor fora da faixa fica na faixa
  app.eval('synImportObject({sons: [{nome: "Teste", i: "NAO EXISTE", v: {Cutoff: 99999, Inventado: 3, Resonance: 0.4}}]})');
  const t = j('SOUND_USER.syn[SOUND_USER.syn.length - 1]');
  ok(t.v.Cutoff == rng[kvp.Cutoff][1] && t.v.Inventado === undefined && t.v.Resonance == 0.4 && t.i === undefined, 'importar limpa o que não serve');
  ok(app.eval('synImportObject({nada: 1})') == 0, 'arquivo sem sons não importa nada');
  ok(app.eval('synImportObject({lista: [{nome: "Do outro PC", v: {Cutoff: 500}}]})') == 1, 'aceita o synth-sons.json de outro PC');
  // GRAVAR SOM guarda o instrumento
  app.eval(`applySound("syn", ${idx('Taurus Tuba')}); saveUserSound("syn")`);
  ok(app.eval('SOUND_USER.syn[SOUND_USER.syn.length - 1].i') == 'TAURUS', 'GRAVAR SOM guarda o instrumento');
  // GRAVAR SOM e APAGAR SOM com outra camada usando um som do usuário
  app.eval('SOUND_USER.syn = []; SOUND_FILE.syn.writeObject({lista: []}); LAYER.syn = 0');
  app.eval('saveUserSound("syn"); saveUserSound("syn")');
  ok(j('SOUND_USER.syn.map(function (s) { return s.nome; })').join('|') == 'Meu synth 1|Meu synth 2', 'GRAVAR SOM numera Meu synth 1, 2');
  const nf = app.eval('soundList("syn").length');
  app.eval(`LAYER.syn = 1; applySound("syn", ${nf + 1}); LAYER.syn = 0; applySound("syn", ${nf})`);
  ok(app.eval('soundAt("syn", NAMES.synIdx[1]).nome') == 'Meu synth 2', 'a camada B está no Meu synth 2');
  app.eval('editPage = "synth"; onSoundDel(null, 1)');
  ok(app.eval('SOUND_USER.syn.length') == 2 && app.eval('EditPanel.data.info').includes('de novo'), 'APAGAR SOM pede confirmação no primeiro toque');
  app.eval('onSoundDel(null, 1)');
  ok(j('SOUND_USER.syn.map(function (s) { return s.nome; })').join('|') == 'Meu synth 2' && app.eval('EditPanel.data.info') == 'Som apagado', 'o segundo toque apaga');
  ok(app.eval('soundAt("syn", NAMES.synIdx[1]).nome') == 'Meu synth 2', 'a camada B continua no Meu synth 2 depois de apagar o som de antes dele');
  ok(!JSON.parse(disco['C:/KV/KVStage/kvnord/synth-sons.json']).lista.some((s) => s.nome == 'Meu synth 1'), 'o som apagado sai do disco');
  app.eval('saveUserSound("syn")');
  ok(app.eval('SOUND_USER.syn[SOUND_USER.syn.length - 1].nome') == 'Meu synth 3', 'o nome do som novo não repete o de um som que já existe');
  app.eval(`LAYER.syn = 0; applySound("syn", ${nf}); onSoundDel(null, 1); applySound("syn", ${nf + 1}); onSoundDel(null, 1)`);
  ok(app.eval('SOUND_USER.syn.length') == 2, 'confirmar em outro som não apaga');
  app.eval('applySound("syn", 0); onSoundDel(null, 1)');
  ok(app.eval('EditPanel.data.info').includes('fabrica'), 'som de fábrica não se apaga');
  // disco que não grava: o som não entra em Meus sons e a tela avisa
  const nAntes = app.eval('SOUND_USER.syn.length');
  cfg.gravarFalha = true;
  app.eval('onSoundSave(null, 1)');
  ok(app.eval('SOUND_USER.syn.length') == nAntes && app.eval('EditPanel.data.info').includes('NAO GRAVOU'), 'GRAVAR SOM avisa quando não gravou');
  app.eval(`applySound("syn", ${nf}); onSoundDel(null, 1); onSoundDel(null, 1)`);
  ok(app.eval('SOUND_USER.syn.length') == nAntes && app.eval('EditPanel.data.info').includes('NAO APAGOU'), 'APAGAR SOM avisa quando não gravou e o som fica');
  cfg.gravarFalha = false;
  // DESFAZER da BOUTIQUE guarda as últimas 200 mexidas e não cresce sem fim
  app.eval('BQ.undo.clear(); for (var q = 0; q < 250; q++) bqSet("Resonance", (q % 50) / 100 + 0.01)');
  ok(app.eval('BQ.undo.length') == 200, `DESFAZER fica com as últimas 200 (${app.eval('BQ.undo.length')})`);
  // nome com barra vira nome de arquivo
  ok(app.eval('synFileName("Mono/Poly: A")') == 'Mono-Poly- A', 'nome de arquivo sem caracteres proibidos');

  // .syx (0.56.0): IMPORTAR pede ao motor, que responde em kvnord\\syx.json com o token
  const PEDIDO = 'C:/KV/KVStage/kvnord/piano.txt', RESP = 'C:/KV/KVStage/kvnord/syx.json';
  const resposta = fs.readFileSync(path.join(__dirname, 'dados/syx-resposta.json'), 'utf8');
  const nu2 = app.eval('SOUND_USER.syn.length');
  passar(200);
  app.eval('syxAsk("ler", "Meu Banco", "SYX|@|C:/KV/Biblioteca/Synth/Meu Banco.syx")');
  const tok = app.eval('SYX.token');
  ok(disco[PEDIDO] == `SCAN|SYX|${tok}|C:/KV/Biblioteca/Synth/Meu Banco.syx`, `IMPORTAR .syx pede a leitura ao motor (${disco[PEDIDO]})`);
  disco[RESP] = resposta.split('@TOKEN@').join('outro');
  passar(600);
  ok(app.eval('SOUND_USER.syn.length') == nu2, 'resposta de outro pedido não é usada');
  disco[RESP] = resposta.split('@TOKEN@').join(tok);
  passar(600);
  const novos = j(`SOUND_USER.syn.slice(${nu2})`);
  ok(novos.length == 2 && novos[0].nome == 'Meu Banco A12' && novos[0].i == 'JUNO-106' && novos[1].i == 'PROPHET-5', `os sons do .syx entram em Meus sons (${novos.map((x) => x.nome).join(', ')})`);
  ok(app.eval('SYN_INST[SYN_ED.inst[0]].n') == 'JUNO-106' && app.eval('kvGet("OscMode")') == 10 && app.eval('kvGet("Pitch")') == -12, 'o primeiro som do .syx toca e abre o JUNO-106');
  const fora2 = [];
  for (const s of novos) for (const [k, v] of Object.entries(s.v)) if (kvp[k] === undefined || v < rng[kvp[k]][0] || v > rng[kvp[k]][1]) fora2.push(`${s.nome}: ${k}=${v}`);
  ok(fora2.length == 0, `sons do .syx dentro das faixas (${fora2.join(' | ')})`);
  ok(app.eval('EditPanel.data.info').includes('2 sons importados'), 'a página avisa quantos sons vieram');
  // erro do motor (arquivo de outro instrumento) vira aviso, nada entra
  app.eval('syxAsk("ler", "x", "SYX|@|C:/x.syx")');
  disco[RESP] = JSON.stringify({ token: app.eval('SYX.token'), formato: 'KV Stage synth', erro: 'não é um som do Juno-106 nem do Prophet-5 Rev 4', sons: [] }, null, 1); // como o motor: "token": "..."

  passar(600);
  ok(app.eval('SOUND_USER.syn.length') == nu2 + 2 && app.eval('EditPanel.data.info').includes('Juno-106'), 'arquivo que não serve: só o aviso (' + app.eval('EditPanel.data.info') + ')');
  // motor antigo (sem resposta): avisa em 10 s (no simulador o token sorteado é sempre o mesmo)
  delete disco[RESP];
  app.eval('syxAsk("ler", "y", "SYX|@|C:/y.syx")');
  passar(11000);
  ok(app.eval('EditPanel.data.info').includes('kv_nord.dll'), 'sem resposta do motor: pede para atualizar a kv_nord.dll');
  // EXPORTAR no JUNO-106 grava também o .syx; no DX7 a voz do FM; nos outros só o .kvsyn
  app.eval(`applySound("syn", ${idx('Juno Bass')})`);
  passar(200);
  disco[PEDIDO] = '';
  app.eval('onSynExport(SynExport, 1)');
  const pj = disco[PEDIDO] || '';
  const tj = app.eval('SYX.token');
  ok(pj.startsWith(`SCAN|JUNO|${tj}|C:/KV/Biblioteca/Synth/Juno Bass.syx|`) && pj.includes('Waveform=0') && pj.includes('OscMode=10'), `EXPORTAR no JUNO-106 pede o .syx (${pj.slice(0, 90)})`);
  disco[RESP] = JSON.stringify({ token: tj, formato: 'KV Stage synth', erro: '', sons: [] }, null, 1);
  passar(600);
  ok(app.eval('EditPanel.data.info').includes('Juno Bass.syx'), 'a página diz os dois arquivos (' + app.eval('EditPanel.data.info') + ')');
  app.eval(`applySound("syn", ${idx('DX Solid Bass')})`);
  passar(200);
  app.eval('onSynExport(SynExport, 1)');
  delete disco[RESP];
  ok((disco[PEDIDO] || '').startsWith(`SCAN|DX7|${app.eval('SYX.token')}|C:/KV/Biblioteca/Synth/DX Solid Bass.syx|1`), `EXPORTAR no DX7 pede a voz do FM (${disco[PEDIDO]})`);
  passar(11000);
  app.eval(`applySound("syn", ${idx('Sub 37 Bass')})`);
  passar(200);
  disco[PEDIDO] = '';
  app.eval('onSynExport(SynExport, 1)');
  ok((disco[PEDIDO] || '') == '', 'nos outros instrumentos EXPORTAR grava só o .kvsyn');

  // os sons de teste dos .syx estão no kv-golden (cenários syx_ em src/syx.rs)
  const sx = fs.readFileSync(path.join(__dirname, '../kv-nord/src/syx.rs'), 'utf8');
  const ncen = (sx.match(/^    \("[a-z0-9_]+", \[/gm) || []).length + (sx.match(/^    \("[a-z0-9_]+", &\[/gm) || []).length;
  ok(ncen == 7 && rs0().includes('crate::syx::cenarios()'), `sons de teste dos .syx no kv-golden (${ncen})`);

  // programa antigo: o número do som mudou, o nome não
  app.eval('onNames(KVNames, {syn: ["Mini Bass", "Juno Pad", "Nao existe", "Synth Init"], synIdx: [11, 35, 5, 0], org: ["Farfisa", "Organ Init"], orgIdx: [7, 0]})');
  ok(app.eval('soundAt("syn", NAMES.synIdx[0]).nome') == 'Mini Bass' && app.eval('soundAt("syn", NAMES.synIdx[1]).nome') == 'Juno Pad', 'programa antigo acha o som pelo nome');
  ok(app.eval('NAMES.synIdx[2]') == 5 && app.eval('NAMES.orgIdx[0]') == 7, 'som que não existe mais fica no número gravado');

  // os sons novos da 0.42.0 também estão no kv-golden, com os mesmos valores (src/cenarios.rs)
  // (e os do VCO SUB, estilo SH-101, em FABRICA_SH101)
  // (e os do VPM, motor 22, em FABRICA_VPM)
  const rs = rs0();
  const slug = (s) => 'fab_' + s.normalize('NFKD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replace(/[^a-z0-9]+/g, '_').replace(/^_|_$/g, '');
  for (const [lista, quantos] of [['FABRICA_042', 37], ['FABRICA_SH101', 4], ['FABRICA_VPM', 3]]) {
    const bloco = rs.slice(rs.indexOf('pub const ' + lista), rs.indexOf('];', rs.indexOf('pub const ' + lista)));
    const golden = {};
    for (const m of bloco.matchAll(/\("(fab_[a-z0-9_]+)", &\[(.*?)\]\)/g)) {
      golden[m[1]] = {};
      for (const p of m[2].matchAll(/\("(\w+)", (-?[0-9.]+)\)/g)) golden[m[1]][p[1]] = parseFloat(p[2]);
    }
    const difGolden = Object.keys(golden).filter((g) => { const f = fab.find((x) => slug(x.nome) == g); return !f || JSON.stringify(Object.entries(f.v).map(([k, x]) => [k, +x])) != JSON.stringify(Object.entries(golden[g])); });
    ok(Object.keys(golden).length == quantos && difGolden.length == 0, `${lista}: sons novos no kv-golden com os mesmos valores (${Object.keys(golden).length}; diferentes: ${difGolden.join(', ')})`);
  }
  // VCO SUB (SH-101): o som abre o instrumento com o LFO TRIG; um instrumento sem o ajuste o desliga
  app.eval(`selectLayer("Synth", 0); applySound("syn", ${idx('101 LFO Gate')})`);
  ok(app.eval('SYN_INST[SYN_ED.inst[0]].n') == 'SH-101' && app.eval('kvGet("OscMode")') == 21 && app.eval('kvGet("EnvLfoTrigOn")') == 1, '101 LFO Gate abre o SH-101 com o LFO TRIG ligado');
  app.eval(`synSetInst(${inst.findIndex((c) => c.n == 'MINIMOOG')})`);
  ok(app.eval('kvGet("EnvLfoTrigOn")') == 0 && app.eval('kvGet("OscMode")') == 0, 'trocar para o MINIMOOG desliga o LFO TRIG');
  app.eval(`applySound("syn", ${idx('Mini Bass')})`);
  ok(app.eval('kvGet("EnvLfoTrigOn")') == 0 && app.eval('kvGet("VcoSawLevel")') == 1, 'um som antigo volta o VCO SUB ao padrão');

  console.log(`${casos} conferências dos sons do synth (${fab.length} de fábrica, ${inst.length} instrumentos), ${erros} problema(s)`);
  if (erros) process.exitCode = 1;
};
if (require.main === module) {
  const dir = fs.mkdtempSync(path.join(require('os').tmpdir(), 'kv-sons-'));
  const cfg = path.join(dir, 'cfg.json');
  fs.writeFileSync(cfg, JSON.stringify({ roteiro: __filename }));
  try { execFileSync('node', [SIM, path.join(__dirname, '../../hise/Scripts'), '/dev/null', '@' + cfg], { stdio: 'inherit', env: { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') } }); } catch (e) { process.exitCode = 1; }
  fs.rmSync(dir, { recursive: true });
}
