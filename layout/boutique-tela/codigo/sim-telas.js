// Simulador das telas do KV Stage (STAGE, EDITAR e BOUTIQUE) fora do HISE, em qualquer tamanho
// de janela. Roda os scripts de verdade (KVInterface, KVMotor e KVBoutique) com um HISE de mentira
// e desenha no canvas do Node.
// uso: node sim-telas.js <pasta Scripts> <saida.png> '<json>'
//   json: tela   "stage", "edit:piano" (ou outra página do EDITAR) ou "boutique:2" (número da aba)
//         janela [largura, altura] da janela em pontos (só a BOUTIQUE muda de proporção)
//         vivo   {} liga um som de mentira nas luzes e nos visores (ver quadroVivo)
//         vals   {parâmetro: valor}   bq {estado da BOUTIQUE}   js 'código antes de abrir'   monitor [largura, altura]
//         juntos true = conta os textos que encostam um no outro (sem desenhar por cima)
//         arquivos {caminho: conteúdo} arquivos de mentira que o script encontra no disco
//         roteiro  um .js que recebe o simulador e clica na tela (ver tools/qa/testar-botoes.js)
const fs = require('fs');
const path = require('path');
const { createCanvas, GlobalFonts, loadImage } = require('@napi-rs/canvas');
const F = '/usr/share/fonts/truetype/';
GlobalFonts.registerFromPath(F + 'liberation/LiberationSans-Regular.ttf', 'KvArial');
GlobalFonts.registerFromPath(F + 'liberation/LiberationSans-Bold.ttf', 'KvArialBold');
GlobalFonts.registerFromPath(F + 'dejavu/DejaVuSansMono.ttf', 'KvMono');
GlobalFonts.registerFromPath(F + 'dejavu/DejaVuSansMono-Bold.ttf', 'KvMonoBold');

const [, , SCR, OUT, CFG] = process.argv;
const VERSAO = (/<Version value="([^"]+)/.exec(fs.readFileSync(path.join(__dirname, '../../../hise/project_info.xml'), 'utf8')) || [])[1] || '0';
const cfg = Object.assign({ tela: 'stage', janela: [1540, 1236], monitor: [2576, 1488], vals: {}, bq: {}, js: '', arquivos: {}, roteiro: '' }, JSON.parse(CFG && CFG[0] == '@' ? fs.readFileSync(CFG.slice(1), 'utf8') : CFG || '{}'));
const IMG = path.join(SCR, '..', 'Images', 'kv');
let ui = [1540, 1236], zoom = 1;
let ctx = createCanvas(8, 8).getContext('2d');

const argb = (c) => { c = Number(c) >>> 0; return `rgba(${(c >>> 16) & 255},${(c >>> 8) & 255},${c & 255},${((c >>> 24) & 255) / 255})`; };
let font = { name: 'Arial', size: 12 };
const cssFont = (n, s) => `${s}px ${/Consolas|Source Code|Mono/i.test(n) ? (/Bold/i.test(n) ? 'KvMonoBold' : 'KvMono') : (/Bold/i.test(n) ? 'KvArialBold' : 'KvArial')}`;
let textos = [], origem = [0, 0];
function textIn(t, a, al, lines, minSc) {
  t = String(t); ctx.font = cssFont(font.name, font.size); ctx.textBaseline = 'middle';
  const [x, y, w, h] = a;
  let rows = [t];
  if (lines > 1) {
    rows = []; let cur = '';
    for (const word of t.split(' ')) { const tt = (cur + ' ' + word).trim(); if (ctx.measureText(tt).width <= w || !cur) cur = tt; else { rows.push(cur); cur = word; } }
    if (cur) rows.push(cur);
    rows = rows.slice(0, lines);
  }
  const lh = font.size * 1.1, y0 = /Top/.test(al) ? y + lh / 2 : y + h / 2 - (rows.length - 1) * lh / 2;
  rows.forEach((s, i) => {
    const tw = ctx.measureText(s).width;
    const sc = lines >= 1 && minSc && tw > w ? Math.max(minSc, w / tw) : 1;
    const xx = /left/i.test(al) ? x : (/right/i.test(al) ? x + w - tw * sc : x + w / 2 - tw * sc / 2);
    ctx.save(); ctx.translate(xx, y0 + i * lh); ctx.scale(sc, 1); ctx.textAlign = 'left'; ctx.fillText(s, 0, 0); ctx.restore();
    if (s.trim()) textos.push({ t: s, x0: origem[0] + xx, x1: origem[0] + xx + tw * sc, y: origem[1] + y0 + i * lh, h: font.size });
  });
}
class Path {
  constructor() { this.segs = []; }
  clear() { this.segs = []; }
  startNewSubPath(x, y) { this.segs.push([[x, y]]); }
  lineTo(x, y) { if (!this.segs.length) this.segs.push([]); this.segs[this.segs.length - 1].push([x, y]); }
  closeSubPath() {}
  addArc(a, f, t) { const [x, y, w, h] = a, s = []; for (let i = 0; i <= 48; i++) { const n = f + (t - f) * i / 48; s.push([x + w / 2 + Math.sin(n) * w / 2, y + h / 2 - Math.cos(n) * h / 2]); } this.segs.push(s); }
  bounds() { let b = [1e9, 1e9, -1e9, -1e9]; for (const s of this.segs) for (const [x, y] of s) b = [Math.min(b[0], x), Math.min(b[1], y), Math.max(b[2], x), Math.max(b[3], y)]; return b; }
}
const pathTo = (p, a) => {
  const [x0, y0, x1, y1] = p.bounds(), sx = a[2] / Math.max(1e-9, x1 - x0), sy = a[3] / Math.max(1e-9, y1 - y0);
  ctx.beginPath();
  for (const s of p.segs) if (s.length > 1) s.forEach(([x, y], i) => ctx[i ? 'lineTo' : 'moveTo'](a[0] + (x - x0) * sx, a[1] + (y - y0) * sy));
};
const G = {
  setColour(c) { ctx.fillStyle = argb(c); ctx.strokeStyle = argb(c); },
  setGradientFill(a) { const g = ctx.createLinearGradient(a[1], a[2], a[4], a[5]); g.addColorStop(0, argb(a[0])); g.addColorStop(1, argb(a[3])); ctx.fillStyle = g; },
  fillAll(c) { ctx.fillStyle = argb(c); ctx.fillRect(0, 0, 9999, 9999); },
  fillRect(a) { ctx.fillRect(...a); },
  drawRect(a, t) { ctx.lineWidth = t; ctx.strokeRect(...a); },
  fillRoundedRectangle(a, r) { ctx.beginPath(); ctx.roundRect(...a, Math.max(0, r)); ctx.fill(); },
  drawRoundedRectangle(a, r, t) { ctx.lineWidth = t; ctx.beginPath(); ctx.roundRect(a[0] + t / 2, a[1] + t / 2, a[2] - t, a[3] - t, r); ctx.stroke(); },
  fillEllipse(a) { ctx.beginPath(); ctx.ellipse(a[0] + a[2] / 2, a[1] + a[3] / 2, a[2] / 2, a[3] / 2, 0, 0, 7); ctx.fill(); },
  drawEllipse(a, t) { ctx.lineWidth = t; ctx.beginPath(); ctx.ellipse(a[0] + a[2] / 2, a[1] + a[3] / 2, Math.max(0, a[2] / 2 - t / 2), Math.max(0, a[3] / 2 - t / 2), 0, 0, 7); ctx.stroke(); },
  drawLine(x1, x2, y1, y2, t) { ctx.lineWidth = t; ctx.beginPath(); ctx.moveTo(x1, y1); ctx.lineTo(x2, y2); ctx.stroke(); },
  setFont(n, s) { font = { name: n, size: s }; },
  drawAlignedText(t, a, al) { textIn(t, a, al, 1); },
  drawText(t, a) { textIn(t, a, 'centred', 1); },
  drawMultiLineText: (t, p, w, al) => textIn(t, [p[0], p[1] - font.size, w, 400], (al || 'left') + 'Top', 9),
  drawFittedText(t, a, al, lines, sc) { textIn(t, a, al, lines, sc); },
  drawPath(p, a, t) { pathTo(p, a); ctx.lineWidth = t; ctx.lineJoin = ctx.lineCap = 'round'; ctx.stroke(); },
  fillPath(p, a) { pathTo(p, a); ctx.fill(); },
  fillTriangle(a, ang) { ctx.save(); ctx.translate(a[0] + a[2] / 2, a[1] + a[3] / 2); ctx.rotate(ang); ctx.beginPath(); ctx.moveTo(0, -a[3] / 2); ctx.lineTo(a[2] / 2, a[3] / 2); ctx.lineTo(-a[2] / 2, a[3] / 2); ctx.fill(); ctx.restore(); },
};

// o que o script pedir e não existir aqui não faz nada (e devolve um objeto igual)
const nada = (nome) => new Proxy(function () {}, { get: (o, k) => k === Symbol.toPrimitive ? () => 0 : k === Symbol.iterator ? undefined : (k in o && k !== 'name' && k !== 'length' ? o[k] : nada(k)), apply: () => undefined });
const lista = [];
const porId = {};
// relógio de mentira: os timers só andam quando o roteiro chama passar(ms)
const timers = new Map();
let agora = 0;
const ligaTimer = (dono, f, ms) => timers.set(dono, { f, ms, prox: agora + ms });
const desligaTimer = (dono) => timers.delete(dono);
function passar(ms) {
  const fim = agora + ms;
  for (;;) {
    let dono = null;
    for (const [d, t] of timers) if (t.prox <= fim && (!dono || t.prox < timers.get(dono).prox)) dono = d;
    if (!dono) break;
    const t = timers.get(dono);
    agora = t.prox; t.prox += t.ms;
    const f = t.f(); if (f) f.call(dono);
  }
  agora = fim;
}
function comp(id, tipo, x, y) {
  if (porId[id]) return porId[id];
  const c = {
    id, tipo, props: { x: x || 0, y: y || 0, width: 128, height: 48, visible: true, text: '', parentComponent: '', fontName: 'Arial', fontSize: 13, min: 0, max: 1 }, data: {}, v: 0,
    set(k, v) { this.props[k] = v; }, get(k) { return k == 'id' ? id : this.props[k]; },
    setPosition(px, py, w, h) { Object.assign(this.props, { x: px, y: py, width: w, height: h }); },
    getWidth() { return this.props.width; }, getHeight() { return this.props.height; },
    setValue(v) { this.v = v; }, getValue() { return this.v; },
    setZLevel(z) { this.z = z; }, setPaintRoutine(f) { this.paint = f; }, setMouseCallback(f) { this.mouse = f; }, setTimerCallback(f) { this.timer = f; }, setControlCallback(f) { this.cb = f; },
    startTimer(ms) { ligaTimer(px, () => c.timer, ms); }, stopTimer() { desligaTimer(px); }, isTimerRunning() { return timers.has(px); },
    setLocalLookAndFeel(l) { this.laf = l; }, setKeyPressCallback(f) { this.tecla = f; }, repaint() {}, grabFocus() {}, loseFocus() {}, addItem(t) { this.props.items = (this.props.items || '') + '\n' + t; }, changed() {}, sendRepaintMessage() {},
  };
  const px = new Proxy(c, { get: (o, k) => k in o ? o[k] : (typeof k == 'string' && /^(set|get|is|load|register|add|show|fade|start|stop|update|link|attach|create)/.test(k) ? () => undefined : undefined) });
  porId[id] = px; lista.push(px);
  return px;
}
const mk = (t) => (id, x, y) => comp(id, t, x, y);
const Content = {
  addPanel: mk('panel'), addLabel: mk('label'), addButton: mk('button'), addKnob: mk('knob'), addImage: mk('image'), addComboBox: mk('combo'), addFloatingTile: mk('tile'),
  createLocalLookAndFeel: () => ({ registerFunction(n, f) { this[n] = f; } }),
  createPath: () => new Path(), getComponent: (id) => comp(id, 'panel'), makeFrontInterface(w, h) { ui = [w, h]; }, setWidth(w) { ui[0] = w; }, setHeight(h) { ui[1] = h; },
  getScreenBounds: () => [0, 0, cfg.monitor[0], cfg.monitor[1]],
};
// disco de mentira: o que está em cfg.arquivos e o que o script gravar
// (o KV abre no SETTINGS; aqui ele abre no STAGE, a não ser que o teste diga outra coisa no abertura.json)
const discoInicial = () => Object.assign({ 'C:/KV/KVStage/kvnord/abertura.json': '{"tela":0,"otimizar":0}' }, cfg.arquivos);
const disco = discoInicial(), limpo = (p) => String(p).replace(/\\/g, '/');
const semNada = { get: (o, k) => k in o ? o[k] : () => undefined };
const arquivo = (p = '') => new Proxy({
  isFile: () => limpo(p) in disco, isDirectory: () => Object.keys(disco).some((k) => k.startsWith(limpo(p) + '/')),
  loadAsString: () => String(disco[limpo(p)] === undefined ? '' : disco[limpo(p)]), loadAsObject: () => limpo(p) in disco ? JSON.parse(disco[limpo(p)]) : undefined,
  toString: (f) => f === 1 ? path.basename(limpo(p)).replace(/\.[^.]*$/, '') : limpo(p), getChildFile: (n) => arquivo(limpo(p) + '/' + n), createDirectory: (n) => arquivo(limpo(p) + '/' + n),
  writeString: (t) => { if (cfg.gravarFalha) return false; disco[limpo(p)] = String(t); return true; }, writeObject: (o) => { if (cfg.gravarFalha) return false; disco[limpo(p)] = JSON.stringify(o); return true; },
  deleteFileOrDirectory: () => delete disco[limpo(p)],
  getParentDirectory: () => arquivo(path.dirname(limpo(p))),
  move: (alvo) => { const a = limpo(alvo.toString(0)); if (!(limpo(p) in disco) || cfg.moverFalha) return false; disco[a] = disco[limpo(p)]; delete disco[limpo(p)]; return true; },
}, semNada);
Math.range = (v, a, b) => Math.min(b, Math.max(a, v)); Math.randInt = (a) => a;
Array.prototype.clear = function () { this.length = 0; };
Array.prototype.removeElement = function (i) { this.splice(i, 1); };
Array.prototype.remove = function (v) { const i = this.indexOf(v); if (i >= 0) this.splice(i, 1); };
Array.prototype.insert = function (i, v) { this.splice(i, 0, v); };
Array.prototype.contains = function (v) { return this.indexOf(v) >= 0; };
Array.prototype.reserve = function () {};
Array.prototype.clone = function () { return this.slice(); };
String.prototype.contains = function (v) { return this.indexOf(v) >= 0; };
for (const p of [Array.prototype, String.prototype]) for (const k of ['clear', 'removeElement', 'remove', 'insert', 'contains', 'reserve', 'clone']) if (Object.getOwnPropertyDescriptor(p, k)) Object.defineProperty(p, k, { enumerable: false });
const cronometro = () => { const t = { setTimerCallback(f) { t.cb = f; }, startTimer(ms) { ligaTimer(t, () => t.cb, ms); }, stopTimer() { desligaTimer(t); }, isTimerRunning: () => timers.has(t) }; return t; };
// preset do HISE: os componentes com saveInPreset, gravados e devolvidos com o callback
const copia = (v) => v === undefined ? undefined : JSON.parse(JSON.stringify(v));
const chamados = []; // o que o script pediu ao HISE (parâmetros do motor, janelas de escolher arquivo...)
// como no HISE 4.1.0: com um arquivo grava na hora; com um nome, 300 ms depois e ao lado do último programa
// aberto ou gravado (sem nenhum, o arquivo se perde). Gravar por cima abre uma janela de confirmação.
let ultimoPreset = '';
function gravaEm(alvo) {
  if (alvo in disco) chamados.push('janela: gravar por cima?');
  const o = {}; for (const c of lista) if (c.props.saveInPreset !== false) o[c.id] = copia(c.v);
  disco[alvo] = JSON.stringify(o); ultimoPreset = alvo;
}
function gravarPreset(f) {
  if (typeof f !== 'string') return cfg.discoCheio ? undefined : gravaEm(f.toString(0));
  const t = cronometro(); t.setTimerCallback(() => { t.stopTimer(); if (ultimoPreset) gravaEm(path.dirname(ultimoPreset) + '/' + f + '.preset'); }); t.startTimer(300);
}
// como no HISE 4.1 (ScriptingApiContent.cpp, getCleanedComponentValue): fora dos rótulos, texto volta como número (0);
// primeiro voltam todos os valores e só depois rodam os callbacks
function abrirPreset(f) {
  ultimoPreset = f.toString(0);
  const o = f.loadAsObject(), voltam = lista.filter((c) => o[c.id] !== undefined);
  for (const c of voltam) { const v = copia(o[c.id]); c.v = v !== null && typeof v == 'object' || c.tipo == 'label' ? v : Number.parseFloat(v) || 0; }
  for (const c of voltam) if (c.cb) c.cb.call(c, c, c.v);
}
// o quadro que o motor manda para a tela (tools/kv-nord/src/visores.rs). cfg.vivo = {nivel: [8], secao: [4], corte, env: [estágio, valor], fenv, lfo: [fase, valor], hz}
const atributos = {};
let nQuadro = 0;
function quadroVivo(b) {
  const v = cfg.vivo; if (!v) return;
  b.fill(0); b[0] = 1; b[1] = atributos[novoModo()]; b[22] = v.parado ? 7 : ++nQuadro % 1000;
  (v.nivel || [.5, .3, .6, .4, .2, .1, .5, .3]).forEach((x, i) => { b[2 + i] = x; }); (v.secao || [.3, .5, .2, .6]).forEach((x, i) => { b[10 + i] = x; });
  b[14] = v.corte === undefined ? 1500 : v.corte; [b[15], b[16]] = v.env || [2, .8]; [b[17], b[18]] = v.fenv || [2, .7]; [b[19], b[20]] = v.lfo || [.3, .8]; b[21] = v.hz || 220;
  const a = v.onda === undefined ? .3 : v.onda;
  for (let i = 0; i < 256; i++) { let s = 0; for (let k = 1; k < 12; k++) s += Math.sin(4 * Math.PI * k * i / 256) / k; b[64 + i] = a * s / 1.8; }
  for (let i = 0; i < 64; i++) { const f = 20 * 1000 ** ((i + .5) / 64); b[320 + i] = a ? Math.max(0, f < 180 ? 0 : .95 - Math.log10(f / 200) * .45 + .12 * Math.cos(i * 2.1)) : 0; }
}
const novoModo = () => Object.keys(atributos).map(Number).filter((i) => i > 100).pop();
const amb = {
  Content, G, comp, include() {},
  Colours: { white: 0xFFFFFFFF, black: 0xFF000000, withAlpha: (c, a) => (((Math.round(a * 255) & 255) << 24) | (c & 0xFFFFFF)) >>> 0, mix: (a) => a },
  Engine: new Proxy({ getCpuUsage: () => 18, doubleToString: (v, d) => d > 0 ? Number(v).toFixed(d) : String(Number(Number(v).toPrecision(15))) /* no HISE, 0 casas = o número como está */, createTimerObject: cronometro, createBackgroundTask: () => ({ runProcess(p, a) { chamados.push(`programa: ${p} ${a.join(' ')}`); } }), getUptime: () => agora / 1000, saveUserPreset: gravarPreset, loadUserPreset: abrirPreset, getVersion: () => VERSAO, isPlugin: () => false, getStringWidth: (t, n, s, sp) => { ctx.font = cssFont(n, s); return ctx.measureText(t).width; } }, { get: (o, k) => k in o ? o[k] : () => undefined }),
  Settings: new Proxy({ getZoomLevel: () => zoom, setZoomLevel(z) { zoom = z; }, getAvailableDeviceTypes: () => [], getAvailableDeviceNames: () => [], getAvailableBufferSizes: () => [], getAvailableSampleRates: () => [], getCurrentAudioDevice: () => 'UR22', getCurrentAudioDeviceType: () => 'ASIO', getCurrentSampleRate: () => 48000 }, { get: (o, k) => k in o ? o[k] : () => undefined }),
  FileSystem: new Proxy({
    UserPresets: 'PRESETS', UserHome: 'CASA', AppData: 'APPDATA', fromAbsolutePath: arquivo, getFolder: arquivo,
    findFiles: (d, mascara) => Object.keys(disco).filter((k) => k.startsWith(d.toString(0) + '/') && k.endsWith(mascara.replace('*', ''))).map(arquivo),
    browse: () => chamados.push('escolher arquivo'), browseForDirectory: () => chamados.push('escolher pasta'),
  }, semNada),
  Synth: { getEffect: () => ({ setAttribute: (i, v) => { atributos[i] = v; chamados.push(`motor ${i} = ${v}`); }, getNumAttributes: () => cfg.noVelho ? 0 : 1e6 }), getDisplayBufferSource: () => ({ getDisplayBuffer: () => ({ setRingBufferProperties() { cfg.tamVivo = 1024; }, getReadBuffer: () => ({ length: cfg.tamVivo || 512 }), copyReadBuffer(b) { quadroVivo(b); } }) }), getChildSynth: () => nada(), addVolumeFade() {}, isKeyDown: () => false }, Message: nada(), Console: { print() {} },
  Buffer: { create: (n) => new Float32Array(n) },
  isDefined: (v) => v !== undefined && v !== null, __it: (o) => Array.isArray(o) ? o : Object.keys(o),
};
function js(src) {
  // for (x in lista) do HISE anda pelos valores: a lista pode ocupar várias linhas
  src = src.replace(/^\s*\/\/.*$/gm, '');
  let sai = '', de = 0;
  for (const m of src.matchAll(/\bfor\s*\((var |local )?(\w+) in /g)) {
    let i = m.index + m[0].length, nivel = 1, texto = '';
    for (; nivel; i++) { const c = src[i]; if (texto) { if (c == '\\') i++; else if (c == texto) texto = ''; } else if (c == '"') texto = c; else if (c == '(') nivel++; else if (c == ')') nivel--; }
    sai += src.slice(de, m.index) + `for (${m[1] ? 'var ' : ''}${m[2]} of __it(${src.slice(m.index + m[0].length, i - 1)}))`; de = i;
  }
  src = sai + src.slice(de);
  return src
    .replace(/inline function/g, 'function').replace(/\bconst var\b/g, 'var').replace(/\blocal /g, 'var ').replace(/\breg /g, 'var ').replace(/^include\(.*$/gm, '');
}
const ler = (f) => js(fs.readFileSync(path.join(SCR, f), 'utf8'));
const code = ler('KVInterface.js') + '\n' + ler('KVParams.js') + '\n' + ler('KVMotor.js') + '\n' + ler('KVBoutique.js') + `
;return {eval: function (s) { return eval(s); }};`;

function abrirTela(app) {
  for (const [k, v] of Object.entries(cfg.vals)) app.eval(`kvSet(${JSON.stringify(k)}, ${JSON.stringify(v)})`);
  const [tela, arg] = cfg.tela.split(':');
  if (cfg.js) app.eval(cfg.js);
  if (tela == 'edit') app.eval(`editOpen(${JSON.stringify(arg)})`);
  if (tela == 'boutique') {
    app.eval(`editPage = "synth"; bqOpen(${Number(arg)}); for (var kk in ${JSON.stringify(cfg.bq)}) BQ[kk] = ${JSON.stringify(cfg.bq)}[kk];`);
    if (app.eval('typeof bqJanela') == 'function') app.eval(`bqJanela(${cfg.janela[0]}, ${cfg.janela[1]})`);
    else zoom = Math.min(cfg.janela[0] / ui[0], cfg.janela[1] / ui[1]);
  } else zoom = Math.min(cfg.janela[0] / ui[0], cfg.janela[1] / ui[1]);
  return tela;
}
let fabrica = null; // compila uma vez só
const novoApp = () => (fabrica = fabrica || new Function(...Object.keys(amb), code))(...Object.values(amb));
// começa de novo, do zero (o roteiro usa entre um clique e outro)
function recomecar() {
  lista.length = 0; for (const k of Object.keys(porId)) delete porId[k];
  for (const k of Object.keys(disco)) delete disco[k];
  Object.assign(disco, discoInicial()); timers.clear(); agora = 0; zoom = 1; ui = [1540, 1236]; chamados.length = 0;
  return novoApp();
}
// ordem de pintura (e, ao contrário, a de quem recebe o clique)
const nivel = { Back: -1, Front: 1, AlwaysOnTop: 2 };
const ordenar = () => lista.map((c, i) => [c, i]).sort((a, b) => (nivel[a[0].z] || 0) - (nivel[b[0].z] || 0) || a[1] - b[1]).map((a) => a[0]);

async function main() {
  if (cfg.roteiro) return require(path.resolve(cfg.roteiro))({ cfg, amb, G, lista, porId, disco, chamados, recomecar, abrirTela, ordenar, passar, copia, cssFont, estado: () => ({ ui, zoom, agora }) });
  const app = novoApp(), tela = abrirTela(app);
  if (cfg.vivo) { ctx = createCanvas(9, 9).getContext('2d'); if (tela == 'boutique') porId.BqPanel.paint.call(porId.BqPanel, G); textos = []; passar(cfg.vivo.ms || 400); }
  const canvas = createCanvas(Math.round(ui[0] * zoom), Math.round(ui[1] * zoom));
  ctx = canvas.getContext('2d'); ctx.scale(zoom, zoom); ctx.fillStyle = '#111'; ctx.fillRect(0, 0, ui[0], ui[1]);
  const imgs = {};
  const img = async (n) => { n = path.basename(String(n || '')); if (!n) return null; if (!(n in imgs)) imgs[n] = fs.existsSync(path.join(IMG, n)) ? await loadImage(path.join(IMG, n)) : null; return imgs[n]; };
  // tira de imagem como no HISE 4.1.0 (FilmstripLookAndFeel): largura da imagem x scaleFactor, sem olhar o
  // tamanho do componente. Se der diferente dele, o botão sai cortado ou sobra espaço.
  const cortados = [];
  const tira = (c, i, quadro, fh) => {
    const p = c.props, e = p.scaleFactor === undefined ? 1 : p.scaleFactor, w = Math.trunc(i.width * e), h = Math.trunc(fh * e);
    if (Math.abs(w - p.width) > 1 || Math.abs(h - p.height) > 1) cortados.push(`${c.id}: desenho ${w}x${h} num espaço de ${p.width}x${p.height}`);
    ctx.drawImage(i, 0, quadro * fh, i.width, fh, 0, 0, w, h);
  };
  async function desenha(c) {
    const p = c.props;
    if (!p.visible || p.visible === 0) return;
    ctx.save(); ctx.translate(p.x, p.y); origem = [origem[0] + p.x, origem[1] + p.y];
    ctx.save(); ctx.beginPath(); ctx.rect(0, 0, p.width, p.height); ctx.clip();
    if (c.paint) c.paint.call(c, G);
    else if (c.tipo == 'image') { const i = await img(p.fileName); if (i) ctx.drawImage(i, 0, 0, p.width, p.height); }
    else if (c.tipo == 'knob' && p.filmstripImage) {
      const i = await img(p.filmstripImage), n = p.numStrips || 1;
      if (i) { const f = Math.round(Math.range((Number(c.v) - p.min) / ((p.max - p.min) || 1), 0, 1) * (n - 1)), fh = i.height / n; tira(c, i, f, fh); }
    } else if (c.tipo == 'button') {
      const i = p.filmstripImage ? await img(p.filmstripImage) : null;
      if (i) tira(c, i, Number(c.v) > 0.5 ? 1 : 0, i.height / 2);
      else if (c.laf && c.laf.drawToggleButton) c.laf.drawToggleButton(G, { area: [0, 0, p.width, p.height], enabled: p.enabled !== false, text: p.text, over: false, down: false, value: Number(c.v) > 0.5 });
      else { G.setColour(0x40000000); G.fillRect([0, 0, p.width, p.height - 2]); G.fillEllipse([p.height / 2 - 7, p.height / 2 - 7, 14, 14]); G.setFont('Arial', 13); G.setColour(0x66FFFFFF); G.drawAlignedText(p.text, [30, 6, p.width - 36, p.height - 12], 'left'); } // padrão do HISE
    } else if (c.tipo == 'combo') { G.setColour(0xFF2A2A2A); G.fillRoundedRectangle([0, 0, p.width, p.height], 4); G.setFont('Arial', 14); G.setColour(p.enabled === false ? 0x60FFFFFF : 0xFFFFFFFF); G.drawFittedText(String(p.items || '').split('\n')[Math.round(Number(c.v)) - 1] || '', [8, 0, p.width - 30, p.height], 'left', 1, 0.7);
    } else if (c.tipo == 'label') { G.setFont((p.fontName || 'Arial') + (p.fontStyle == 'Bold' ? ' Bold' : ''), p.fontSize); G.setColour(p.textColour || 0xFFFFFFFF); G.drawAlignedText(p.text, [4, 0, p.width - 8, p.height], p.alignment || 'centred'); }
    ctx.restore();
    for (const f of ordem.filter((o) => o.props.parentComponent == c.id)) await desenha(f);
    ctx.restore(); origem = [origem[0] - p.x, origem[1] - p.y];
  }
  const ordem = ordenar();
  const topo = tela == 'boutique' ? [porId.BqPanel] : ordem.filter((o) => !o.props.parentComponent && o.id != 'BqPanel');
  for (const c of topo) await desenha(c);
  // textos que encostam: mesma linha e menos de 6 pontos da interface entre um e outro
  const juntos = [];
  for (let i = 0; i < textos.length; i++) for (let j = 0; j < textos.length; j++) {
    const a = textos[i], b = textos[j];
    if (i == j || Math.abs(a.y - b.y) > 2 || a.x0 > b.x0 || (a.x0 == b.x0 && i > j)) continue;
    if (/^[<>]$/.test(a.t.trim()) || /^[<>]$/.test(b.t.trim())) continue;
    if (b.x0 - a.x1 < 6 && b.x0 - a.x1 > -200) juntos.push(`${a.t} | ${b.t} (${(b.x0 - a.x1).toFixed(0)})`);
  }
  fs.writeFileSync(OUT, canvas.toBuffer('image/png'));
  console.log(path.basename(OUT), `interface ${ui[0]}x${ui[1]} zoom ${zoom.toFixed(3)} botões cortados: ${cortados.length} textos juntos: ${juntos.length}` + (cortados.length ? '\n  ' + cortados.join('\n  ') : '') + (cfg.juntos ? '\n  ' + juntos.join('\n  ') : ''));
}
main();
