// Curva de força do SETTINGS > SEU TECLADO, fora do HISE: a tabela, a força de cada nota, a escolha nas
// duas listas e a volta dela na abertura seguinte.
// uso: node tools/qa/testar-teclado.js
const fs = require('fs');
const path = require('path');
const { execFileSync } = require('child_process');
const SIM = path.join(__dirname, '../../layout/boutique-tela/codigo/sim-telas.js');
const SCR = path.join(__dirname, '../../hise/Scripts');
const AJUSTES = 'C:/KV/KVStage/kvnord/settings.json';

module.exports = ({ cfg, amb, porId, disco, recomecar }) => {
  let erros = 0, casos = 0, forca = 0;
  const ok = (certo, nome) => { casos++; if (!certo) { erros++; console.log('  ERRO: ' + nome); } };
  const aperta = (id, v) => { const c = porId[id]; c.v = v; c.cb.call(c, c, v); };
  amb.Message = { getVelocity: () => forca, setVelocity: (v) => { forca = v; } };
  let app;
  const nota = (v) => { forca = v; app.eval('kvForcaNota()'); return forca; };
  const todas = () => Array.from({ length: 127 }, (_, i) => nota(i + 1));
  const direto = (l) => l.every((v, i) => v === i + 1);
  const abrir = (ajustes) => { if (ajustes) cfg.arquivos[AJUSTES] = ajustes; else delete cfg.arquivos[AJUSTES]; app = recomecar(); app.eval('settingsShow()'); };

  // o Interface.js não roda no simulador: ao menos a chamada tem de estar no onNoteOn
  const inter = fs.readFileSync(path.join(SCR, 'ScriptProcessors/KVStage/Interface.js'), 'utf8');
  ok(/function onNoteOn\(\)\s*\{[^}]*kvForcaNota\(\);/.test(inter), 'o onNoteOn do Interface.js chama kvForcaNota');

  abrir();
  ok(direto(todas()), 'sem escolha, a força passa como veio');
  ok(porId.SetTecMarca.v === 1 && porId.SetTecModelo.props.enabled === false, 'nasce em Padrao, sem modelo');
  const tab = app.eval('TECLADOS'), nomes = tab.map((t) => t[0] + ' ' + t[1]);
  ok(new Set(nomes).size === nomes.length, 'nenhum teclado repetido');
  for (const [i, t] of tab.entries()) {
    const [, , xs, ys] = t, n = nomes[i];
    ok(xs.length === ys.length && xs.length > 1, `${n}: mesma quantidade de pontos`);
    ok(xs.every((x, k) => x >= 0 && x <= 127 && (!k || x > xs[k - 1])), `${n}: entrada sempre subindo`);
    app.eval(`tecladoUsar(${i})`);
    const l = todas();
    ok(l.every((v, k) => Number.isInteger(v) && v >= 1 && v <= 127 && (!k || v >= l[k - 1])), `${n}: mais força nunca toca mais fraco, e nenhuma nota some`);
    ok(l[126] === 127, `${n}: a força máxima chega a 127`);
    ok(xs.every((x, k) => x < 1 || l[x - 1] === Math.max(1, ys[k])), `${n}: passa pelos pontos da tabela`);
  }

  // pelas listas, como na tela
  abrir();
  const marcas = porId.SetTecMarca.props.items.split('\n');
  ok(marcas[0] === 'Padrao' && marcas.length === new Set(tab.map((t) => t[0])).size + 1, 'a lista tem o Padrao e todas as marcas');
  aperta('SetTecMarca', marcas.indexOf('Casio') + 1);
  const modelos = porId.SetTecModelo.props.items.split('\n');
  ok(modelos[0] === 'PX-330' && modelos.length === tab.filter((t) => t[0] === 'Casio').length, 'escolher a marca mostra os modelos dela');
  aperta('SetTecModelo', modelos.indexOf('PX-S1000') + 1);
  ok(nota(25) === 13 && nota(89) === 100, 'a curva do modelo escolhido vale na hora');
  const guardado = disco[AJUSTES];
  ok(JSON.parse(guardado).Teclado === 'Casio PX-S1000', 'a escolha vai para o settings.json pelo nome');
  abrir(guardado);
  ok(nota(25) === 13 && porId.SetTecMarca.v === marcas.indexOf('Casio') + 1 && porId.SetTecModelo.v === modelos.indexOf('PX-S1000') + 1, 'volta na abertura seguinte, no som e nas listas');
  aperta('SetTecMarca', 1);
  ok(direto(todas()) && JSON.parse(disco[AJUSTES]).Teclado === '' && porId.SetTecModelo.props.enabled === false, 'Padrao volta a força de antes');
  abrir('{"Teclado":"Marca Que Saiu 1"}');
  ok(direto(todas()), 'teclado que não está na tabela: fica no Padrao');
  abrir('{"OutputBoost":6}');
  ok(direto(todas()), 'settings.json antigo: fica no Padrao');
  console.log(`teclado: ${tab.length} curvas, ${casos} casos, ${erros} erro(s)`);
  if (erros) process.exitCode = 1;
};

if (require.main === module) {
  const cfg = JSON.stringify({ tela: 'stage', roteiro: __filename });
  try { process.stdout.write(execFileSync(process.execPath, [SIM, SCR, '/dev/null', cfg], { env: { ...process.env, NODE_PATH: path.join(__dirname, 'node_modules') } })); }
  catch (e) { process.stdout.write(String(e.stdout || '') + String(e.stderr || '')); process.exit(1); }
}
