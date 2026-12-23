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
  const progs = JSON.parse(disco[NV + 'catalogo.json']).programas, num = (i) => 'N' + String(i + 1).padStart(4, '0');
  importar(app, progs.length);
  ok(!app.eval('NORD_IMPORT.on'), 'a importação termina');
  ok(progs.every((p, i) => arquivo(num(i))), 'todo programa importado vira um arquivo');
  const troc = progs.filter((p, i) => p.ns4 && p.ns4.secoes && arquivo(num(i)) && ['PianoOn', 'SynthOn', 'OrganOn'].some((s, k) => valor(app, num(i), s) != p.ns4.secoes[k]));
  ok(troc.length == 0, `cada arquivo tem o som do seu programa (${troc.length} trocados)`);
  ok(app.eval('program') === 0 && app.eval('kvGet("PianoOn")') == progs[0].ns4.secoes[0], 'no fim abre o primeiro importado');
  // de novo, por cima: sem janela do HISE no meio
  importar(app, progs.length);
  ok(janelas() == 0, 'importar de novo não abre janela de confirmação');

  // STORE num KV que nunca abriu programa, e gravar por cima
  app = recomecar();
  passar(3000);
  app.eval('kvSet("PianoOn", 1); KVState.setValue(kvValues); progSave(0, 1, "Teste")');
  ok(arquivo('A02') && valor(app, 'A02', 'PianoOn') == 1, 'STORE grava na hora, mesmo sem programa aberto');
  app.eval('kvSet("PianoOn", 0); KVState.setValue(kvValues); progSave(0, 1, "")');
  ok(valor(app, 'A02', 'PianoOn') == 0 && janelas() == 0, 'gravar por cima troca o programa sem janela');

  // disco que não grava: a tela avisa e o programa não aparece como gravado
  cfg.discoCheio = true;
  app = recomecar();
  passar(3000);
  app.eval('progSave(0, 2, "Perdido")');
  ok(app.eval('KV_TELA_RAW["Screen_1_L6"]').includes('NAO GRAVOU') && app.eval('PROG_NAMES.o["A03"]') === undefined, 'a tela avisa quando não gravou');
  importar(app, progs.length);
  ok(app.eval('KV_TELA_RAW["Screen_1_L6"]').includes('NAO foram gravados'), 'a importação avisa quando não gravou');

  console.log(`${casos} conferências de programas (${progs.length} importados), ${erros} problema(s)`);
  if (erros) process.exitCode = 1;
};
if (require.main === module) {
  const programa = (i) => ({
    nome: `Prog ${i}`, cat: 'Pop', origem: 'backup.ns4b', pianos: ['', ''], amostras: ['', '', ''], faltando: [], pianoCat: 'Grand',
    ns4: { secoes: [i % 2 ? 0 : 1, i % 3 ? 1 : 0, i % 5 ? 0 : 1], pno: [1, 0], syn: [1, 0, 0], niveis: [1, 1, 1, 1, 1, 1, 1], fx: {}, synv: [{}, {}, {}], org: [0, 1].map(() => ({ on: 0, model: 0, db: [8, 8, 8, 0, 0, 0, 0, 0, 0], vib: 0, perc: [0, 0, 0, 0] })) },
  });
  const cat = process.argv[2] ? fs.readFileSync(process.argv[2], 'utf8') : JSON.stringify({ token: 'x', pasta: 'C:/NORD', pianos: [], amostras: [], programas: Array.from({ length: 37 }, (_, i) => programa(i)), pacotes: [], erros: [] });
  const dir = fs.mkdtempSync(path.join(require('os').tmpdir(), 'kv-prog-'));
  // o catálogo de verdade não cabe na linha de comando: vai por um arquivo
  const cfg = path.join(dir, 'cfg.json');
  fs.writeFileSync(cfg, JSON.stringify({ roteiro: __filename, arquivos: { [NV + 'catalogo.json']: cat } }));
  try { execFileSync('node', [SIM, path.join(__dirname, '../../hise/Scripts'), '/dev/null', '@' + cfg], { stdio: 'inherit', env: { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') } }); } catch (e) { process.exitCode = 1; }
  fs.rmSync(dir, { recursive: true });
}
