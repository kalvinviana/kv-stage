// Abre todas as telas do KV Stage no simulador (layout/boutique-tela/codigo/sim-telas.js), fora do HISE.
// Falha se um script der erro ao abrir a tela, se um botão aparecer cortado (imagem maior que o espaço dele), ou se aparecerem textos colados no STAGE ou na BOUTIQUE.
// No EDITAR os textos colados não contam: o simulador vê também os do painel que está por baixo.
// uso: node tools/qa/testar-telas.js [pasta das imagens]
const fs = require('fs');
const os = require('os');
const path = require('path');
const { execFile } = require('child_process');

const RAIZ = path.join(__dirname, '../..');
const SIM = path.join(RAIZ, 'layout/boutique-tela/codigo/sim-telas.js');
const SCR = path.join(RAIZ, 'hise/Scripts');
const SAIDA = process.argv[2] || fs.mkdtempSync(path.join(os.tmpdir(), 'kv-telas-'));
fs.mkdirSync(SAIDA, { recursive: true });
const JANELAS = { pequena: [1000, 700], normal: [1540, 1236], larga: [2560, 1390] };
const EDITAR = ['piano', 'acu', 'ep', 'clav', 'organ', 'synth', 'synthx', 'synthc', 'synthm', 'master'];

const casos = [['stage', 'normal', {}]];
for (const p of EDITAR) casos.push([`edit:${p}`, 'normal', {}]);
for (let aba = 0; aba < 7; aba++) for (const j of Object.keys(JANELAS)) casos.push([`boutique:${aba}`, j, {}]);
// a aba do synth muda com o motor escolhido
for (let m = 1; m <= 20; m++) casos.push(['boutique:2', 'normal', { OscMode: m }]);
// a aba do piano muda com o modelo (o cauda e o armário têm o bloco CORDAS E TAMPO; o RMI, o
// CP-30 e o EP-30, o bloco PIANO ELETRONICO com a VOZ)
for (const m of [8, 9, 10, 11, 12]) for (const j of Object.keys(JANELAS)) casos.push(['boutique:0', j, { PianoModel: m }]);
// o editor de arpejo abre por cima da aba do movimento
for (const j of Object.keys(JANELAS)) casos.push(['boutique:3', j, { ArpMode: 1 }, { arp: 1 }]);

const env = { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') };
const abrir = ([tela, janela, vals, bq]) => new Promise((ok) => {
  const motor = vals.OscMode !== undefined ? `-motor${vals.OscMode}` : (vals.PianoModel !== undefined ? `-piano${vals.PianoModel}` : '');
  const nome = `${tela.replace(':', '-')}-${janela}${motor}${bq ? '-arpejo' : ''}`;
  const cfg = JSON.stringify({ tela, janela: JANELAS[janela], vals, bq, juntos: true });
  execFile(process.execPath, [SIM, SCR, path.join(SAIDA, nome + '.png'), cfg], { env }, (erro, out, err) => {
    if (erro) return ok(`${nome}: o script deu erro ao abrir\n${err.split('\n').filter((l) => /Error|^\s+at /.test(l)).slice(0, 4).join('\n')}`);
    const b = /botões cortados: (\d+)/.exec(out);
    if (!b || Number(b[1])) return ok(`${nome}: ${b ? b[1] : '?'} botões cortados\n${out.split('\n').slice(1, 6).join('\n').trimEnd()}`);
    const n = /textos juntos: (\d+)/.exec(out);
    if (!n) return ok(`${nome}: o simulador não disse se há textos colados`);
    ok(!tela.startsWith('edit') && Number(n[1]) ? `${nome}: ${n[1]} textos colados\n${out.split('\n').slice(1).join('\n').trimEnd()}` : '');
  });
});

(async () => {
  const fila = casos.slice(), erros = [];
  await Promise.all(Array.from({ length: Math.max(1, os.cpus().length) }, async () => {
    while (fila.length) { const e = await abrir(fila.shift()); if (e) erros.push(e); }
  }));
  erros.sort().forEach((e) => console.log(e));
  console.log(`${casos.length} telas abertas, ${erros.length} com problema. Imagens em ${SAIDA}`);
  process.exit(erros.length ? 1 : 0);
})();
