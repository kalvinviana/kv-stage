// Simulador mínimo do HISE para desenhar o KVBoutique.js fora do PC (canvas do Node).
// uso: node sim.js <pasta Scripts> <saida.png> <aba> [json de valores] [ações json]
const fs = require('fs');
const path = require('path');
const { createCanvas, GlobalFonts } = require('@napi-rs/canvas');
GlobalFonts.registerFromPath('/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf', 'Arial');
GlobalFonts.registerFromPath('/usr/share/fonts/truetype/liberation/LiberationSans-Bold.ttf', 'ArialBold');
GlobalFonts.registerFromPath('/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf', 'Mono');
GlobalFonts.registerFromPath('/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf', 'MonoBold');

const [, , SCR, OUT, TAB, VALS, ACTS] = process.argv;
const W = 1540, H = 1236;
const canvas = createCanvas(W, H);
const ctx = canvas.getContext('2d');

function argb(c) { c = c >>> 0; const a = ((c >>> 24) & 255) / 255; return `rgba(${(c >>> 16) & 255},${(c >>> 8) & 255},${c & 255},${a})`; }
let font = { name: 'Arial', size: 12 };
function cssFont() {
  const n = font.name;
  const bold = /Bold/i.test(n);
  const mono = /Consolas|Source Code|Mono/i.test(n);
  const fam = mono ? (bold ? 'MonoBold' : 'Mono') : (bold ? 'ArialBold' : 'Arial');
  return `${font.size}px ${fam}`;
}
function textIn(t, a, al, lines) {
  t = String(t);
  ctx.font = cssFont();
  ctx.textBaseline = 'middle';
  const [x, y, w, h] = a;
  let rows = [t];
  if (lines > 1) {
    rows = []; let cur = '';
    for (const word of t.split(' ')) {
      const tt = (cur + ' ' + word).trim();
      if (ctx.measureText(tt).width <= w || !cur) cur = tt; else { rows.push(cur); cur = word; }
    }
    if (cur) rows.push(cur);
    rows = rows.slice(0, lines);
  }
  const lh = font.size * 1.1;
  const top = /Top/.test(al);
  let y0 = top ? y + lh / 2 : y + h / 2 - (rows.length - 1) * lh / 2;
  for (let i = 0; i < rows.length; i++) {
    let s = rows[i];
    let tw = ctx.measureText(s).width;
    let sc = 1;
    if (lines >= 1 && tw > w) sc = Math.max(0.6, w / tw);
    let xx = x;
    const hor = /left|Left/.test(al) ? 'l' : (/right|Right/.test(al) ? 'r' : 'c');
    if (hor == 'c') xx = x + w / 2 - tw * sc / 2; else if (hor == 'r') xx = x + w - tw * sc;
    ctx.save(); ctx.translate(xx, y0 + i * lh); ctx.scale(sc, 1); ctx.textAlign = 'left'; ctx.fillText(s, 0, 0); ctx.restore();
  }
}
class Path {
  constructor() { this.segs = []; }
  clear() { this.segs = []; }
  startNewSubPath(x, y) { this.segs.push([[x, y]]); }
  lineTo(x, y) { if (!this.segs.length) this.segs.push([]); this.segs[this.segs.length - 1].push([x, y]); }
  closeSubPath() {}
  addArc(a, f, t) {
    const [x, y, w, h] = a; const seg = []; const n = 48;
    for (let i = 0; i <= n; i++) { const an = f + (t - f) * i / n; seg.push([x + w / 2 + Math.sin(an) * w / 2, y + h / 2 - Math.cos(an) * h / 2]); }
    this.segs.push(seg);
  }
  bounds() { let x0 = 1e9, y0 = 1e9, x1 = -1e9, y1 = -1e9; for (const s of this.segs) for (const [x, y] of s) { x0 = Math.min(x0, x); y0 = Math.min(y0, y); x1 = Math.max(x1, x); y1 = Math.max(y1, y); } return [x0, y0, x1, y1]; }
}
const G = {
  setColour(c) { ctx.fillStyle = argb(c); ctx.strokeStyle = argb(c); },
  setGradientFill(a) { const g = ctx.createLinearGradient(a[1], a[2], a[4], a[5]); g.addColorStop(0, argb(a[0])); g.addColorStop(1, argb(a[3])); ctx.fillStyle = g; },
  fillRect(a) { ctx.fillRect(a[0], a[1], a[2], a[3]); },
  fillRoundedRectangle(a, r) { ctx.beginPath(); ctx.roundRect(a[0], a[1], a[2], a[3], r); ctx.fill(); },
  drawRoundedRectangle(a, r, t) { ctx.lineWidth = t; ctx.beginPath(); ctx.roundRect(a[0] + t / 2, a[1] + t / 2, a[2] - t, a[3] - t, r); ctx.stroke(); },
  fillEllipse(a) { ctx.beginPath(); ctx.ellipse(a[0] + a[2] / 2, a[1] + a[3] / 2, a[2] / 2, a[3] / 2, 0, 0, 7); ctx.fill(); },
  drawEllipse(a, t) { ctx.lineWidth = t; ctx.beginPath(); ctx.ellipse(a[0] + a[2] / 2, a[1] + a[3] / 2, Math.max(0, a[2] / 2 - t / 2), Math.max(0, a[3] / 2 - t / 2), 0, 0, 7); ctx.stroke(); },
  drawLine(x1, x2, y1, y2, t) { ctx.lineWidth = t; ctx.beginPath(); ctx.moveTo(x1, y1); ctx.lineTo(x2, y2); ctx.stroke(); },
  setFont(n, s) { font = { name: n, size: s }; },
  drawAlignedText(t, a, al) { textIn(t, a, al, 1); },
  drawFittedText(t, a, al, lines, sc) { textIn(t, a, al, lines); },
  drawPath(p, a, t) {
    const [x0, y0, x1, y1] = p.bounds(); const sx = a[2] / Math.max(1e-9, x1 - x0), sy = a[3] / Math.max(1e-9, y1 - y0);
    ctx.lineWidth = t; ctx.lineJoin = 'round'; ctx.lineCap = 'round';
    for (const s of p.segs) { if (s.length < 2) continue; ctx.beginPath(); s.forEach(([x, y], i) => { const X = a[0] + (x - x0) * sx, Y = a[1] + (y - y0) * sy; i ? ctx.lineTo(X, Y) : ctx.moveTo(X, Y); }); ctx.stroke(); }
  },
};
function comp(id) {
  const c = { id, props: {}, data: {}, set(k, v) { this.props[k] = v; }, get(k) { return k == 'id' ? id : this.props[k]; }, setPosition() {}, setZLevel() {},
    setPaintRoutine(f) { this.paint = f; }, setMouseCallback(f) { this.mouse = f; }, setTimerCallback(f) { this.timer = f; }, repaint() {}, startTimer() {}, stopTimer() {},
    setControlCallback(f) { this.cb = f; }, setValue() {}, grabFocus() {}, getWidth() { return W; }, getHeight() { return H; } };
  return c;
}
const comps = {};
const Content = { addPanel: (id) => comps[id] = comp(id), addLabel: (id) => comps[id] = comp(id), addButton: (id) => comps[id] = comp(id), createPath: () => new Path(), getComponent: (id) => comps[id] || (comps[id] = comp(id)) };
Math.range = (v, a, b) => Math.min(b, Math.max(a, v));
const ctxv = {
  Content, Colours: { withAlpha: (c, a) => (((Math.round(a * 255) & 255) << 24) | (c & 0xFFFFFF)) >>> 0, mix: (a, b, t) => a },
  Engine: { getCpuUsage: () => 18.0, doubleToString: (v, d) => Number(v).toFixed(d) }, Console: { print: console.log },
  isDefined: (v) => v !== undefined && v !== null,
};
globalThis.__it = (o) => Array.isArray(o) ? o : Object.keys(o);
Array.prototype.clear = function () { this.length = 0; };
Array.prototype.removeElement = function (i) { this.splice(i, 1); };
Array.prototype.insert = function (i, v) { this.splice(i, 0, v); };
Array.prototype.contains = function (v) { return this.indexOf(v) >= 0; };
String.prototype.contains = function (v) { return this.indexOf(v) >= 0; };

function hise2js(src) {
  src = src.replace(/^\s*\/\/.*$/gm, '');
  src = src.replace(/for \((var |local )?(\w+) in ([^)]+)\)/g, (m, v, a, b) => `for (${v ? 'var ' : ''}${a} of __it(${b}))`);
  return src.replace(/inline function/g, 'function').replace(/\bconst var\b/g, 'var').replace(/\blocal /g, 'var ').replace(/\breg /g, 'var ');
}
const params = hise2js(fs.readFileSync(path.join(SCR, 'KVParams.js'), 'utf8'));
const motor = fs.readFileSync(path.join(SCR, 'KVMotor.js'), 'utf8');
const lists = motor.slice(motor.indexOf('const var LISTS = {'), motor.indexOf('};', motor.indexOf('const var LISTS = {')) + 2);
const layerFn = motor.slice(motor.indexOf('const var SYN_LAYER_P = {};'), motor.indexOf('inline function kvSet('));
let stub = `
var KV_TELA_RAW = {"Screen_1_L2": "<  A 3: Royal Grand Stage  >"}; var ARROW = {"Screen_1_L2": function(d){}};
var LAYER = {pno: 0, syn: 0, org: 0}; var LAYER_ABC = ["A","B","C","D"];
var kvValues = []; for (var i = 2; i < KVP_RANGE.length; i++) kvValues.push(KVP_RANGE[i][2]);
var KV = {setAttribute: function(){}}; var KVState = {setValue: function(){}}; var KV_BULK = {on: false};
function kvGet(n) { return kvValues[KVP[layerName(n)] - KVP_OFFSET]; }
function kvSet(n, v) { var i = KVP[layerName(n)]; if (i === undefined) return; var r = KVP_RANGE[i]; kvValues[i - KVP_OFFSET] = Math.range(v, r[0], r[1]); }
function fmtNum(v, d) { return Number(v).toFixed(d); }
var NAMES = {syn: ["Synth Init","Synth Init","Synth Init","Synth Init"], org: ["Organ Init","Organ Init"]};
var SYN_INST = [{n: "LIVRE"}]; var SYN_ED = {inst: [0,0,0,0]}; function synDetect(){ return 0; } function synHybrid(){ return false; } function synSetInst(){}
function selectLayer(s, l){ if (s=="Synth") LAYER.syn=l; else if (s=="Piano") LAYER.pno=l; else LAYER.org=l; }
function syncSynthPanel(){} function syncOrganPanel(){} function updateScreens(){} function saveUserSound(){}
var FM_NAMES = ["BRASS 1","STRINGS","E.PIANO 1"]; var WT_NAMES = []; var IR_NAMES = ["Placa EMT curta","Placa EMT longa","Sala de madeira","Hall grande","Mola Fender","Igreja"];
function wavetableName(i){ return "Table " + (i+1); } function loadIrNames(){} function loadWtNames(){}
var PIANOS = []; var pianoIndex = 0; var editPage = "synth"; function editOpen(){} function storeStart(){}
var EditPanel = Content.addPanel("EditPanel"); function makeEditButtonIn(id){ return Content.addButton(id); }
var k = 0; var f = 0; var n = 0;
`;
const bq = hise2js(fs.readFileSync(path.join(SCR, 'KVBoutique.js'), 'utf8'));
const code = params + '\n' + hise2js(lists) + '\n' + hise2js(layerFn) + '\n' + stub + '\n' + bq + `
;BQ.tab = ${Number(TAB)};
var VALS = ${VALS || '{}'};
for (var key in VALS) { if (key.indexOf("@") == 0) { if (key=="@syn") LAYER.syn = VALS[key]; else BQ[key.substring(1)] = VALS[key]; } else kvSet(key, VALS[key]); }
var ACTS = ${ACTS || '[]'};
function paint() { BqPanel.paint.call(BqPanel, G); }
paint();
for (var a of ACTS) { var ev = Object.assign({x: 0, y: 0, clicked: false, drag: false, mouseUp: false, doubleClick: false, dragY: 0, shiftDown: false}, a);
  ev.x = a.dx * BQS; ev.y = BQOY + a.dy * BQS; BqPanel.mouse.call(BqPanel, ev); paint(); }
`;
const fn = new Function(...Object.keys(ctxv), 'G', code);
fn(...Object.values(ctxv), G);
fs.writeFileSync(OUT, canvas.toBuffer('image/png'));
console.log('ok', OUT);
