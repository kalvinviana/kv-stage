// ============================================================================
// KV Stage – BOUTIQUE (esboço 3, layout/boutique-esboco-3): a tela de edição completa.
// Um painel só (BqPanel), do tamanho da janela, desenhado aqui no script nas coordenadas do
// esboço (1920 x 1080) e posto em escala na janela do KV. Cliques e arrastes são tratados pelo
// próprio painel: knob = arrastar para cima/baixo (duplo clique volta ao padrão), seletor =
// metade esquerda volta e direita avança, botão = liga/desliga, bloco = clique no título abre e
// fecha. O que o motor já tem funciona; o que ainda precisa de som novo fica em cinza ("EM
// DESENVOLVIMENTO") e não responde. MODO DEV mostra, no lugar do cinza, as marcas do esboço.
// Usa do KVMotor.js: kvGet, kvSet, layerName, KVP, KVP_RANGE, KVP_TIER, LISTS, LAYER,
// selectLayer, syncSynthPanel, syncOrganPanel, saveUserSound, fmtNum, NAMES, SYN_INST, SYN_ED,
// synSetInst, KV_TELA_RAW, ARROW, kvValues, KVP_OFFSET, KV_BULK, KVState, updateScreens.
// ============================================================================

// medidas que mudam com a janela (bqJanela): iw/ih = tamanho da interface, w/h = o mesmo nas
// coordenadas do esboço, x1 = fim da área dos blocos, cw/ch = célula, oy = folga em cima da
// célula, vz = altura dos visores, jw/jh = última janela escolhida (0 = a do Stage), zs = zoom do Stage
const var BQG = {iw: 1540, ih: 1236, w: 1920, h: 1541, x1: 1600, cw: 116, ch: 148, oy: 0, vz: 280, jw: 0, jh: 0, zs: 1.0, irn: 9};
const var BQS = 1540.0 / 1920.0;
const var BQOY = 0.0;
// cores do esboço
const var BQC = {
	red: 0xFFDC2F35, red2: 0xFFB81E25, redd: 0xFF7D1216, acc: 0xFFFF6056,
	bg: 0xFF101011, panel: 0xFF1E1E21, panel2: 0xFF28282C, line: 0xFF48484E,
	txt: 0xFFFAFAFA, txt2: 0xFFD6D6DC, txt3: 0xFFA0A0A8,
	macro: 0xFFFFB020, visible: 0xFF3CCB6A, adv: 0xFF4A9BFF,
	nova: 0xFF50DCD2, prop: 0xFFBE8CFF, grn: 0xFF6EF0A0, yel: 0xFFFFD678,
	box: 0xFF040404, boxl: 0xFF54545A, dark: 0xFF0A0A0A, viz: 0xFF080A0A, grid: 0xFF1E2424
};
const var BQ_TIER_COL = [0xFFFFB020, 0xFF3CCB6A, 0xFF4A9BFF, 0xFF4A9BFF];
const var BQ_TIER_TXT = ["MACRO DO STAGE", "PAINEL DO STAGE", "SO NO BOUTIQUE"];
const var BQ_CH = 148;   // altura mínima da célula
const var BQ_X0 = 234;
const var BQ_TOP = 176;
inline function bqAvail(reserva) { return BQG.h - 56 - BQ_TOP - reserva; }

const var BqPanel = Content.addPanel("BqPanel", 0, 0);
BqPanel.setPosition(0, 0, 1540, 1236);
BqPanel.set("saveInPreset", false);
BqPanel.set("allowCallbacks", "All Callbacks");
BqPanel.set("visible", false);
BqPanel.set("opaque", true); // cobre a janela inteira: o STAGE atrás não precisa ser desenhado
BqPanel.setZLevel("AlwaysOnTop");
BqPanel.data.hits = [];

// estado da tela (não vai no preset)
const var BQ = {
	tab: 2, fxChain: 2, fxSel: 5, amSec: 1, pnoModel: 0,
	sel: {p: "Cutoff", label: "CORTE", block: "SYNTH · SOM", u: "hz"},
	open: {}, editTier: false, dev: false, ab: 0, abStore: [0, 0],
	undo: [], redo: [], clip: 0, clipTab: -1, op: 1, alg: -1,
	drag: {on: false, p: "", u: "", f0: 0.0, y0: 0},
	pnoAcu: -1, busca: "", buscaRes: [], msg: "", msgT: 0, cpu: 0.0,
	lab: {}, unit: {}, inGrey: false, palco: false, pop: "", popTitle: "", chain: 2,
	labAll: {}, where: {}, pageParams: [], sum: 0.0, irTop: 0,
	arp: false, arpAba: 0, arpPasso: -1, arpClip: [], arpG: {}, arpPag: 0, arpGer: 0, arpGro: 0, arpTrava: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], grupo: 0, my: 0, mdbl: false,
	scala: ""
};
const var BQ_VERSAO = Engine.getVersion();
// ---------- ao vivo: o que o motor manda para a tela (o desenho está no fim do arquivo) ----------
// O nó 0.35.0 tem um DisplayBuffer; o anterior não tem, e aí os visores ficam calculados, como antes.
// Na abertura o HISE só deixa pedir o DisplayBuffer no onInit, por isso a conferência é aqui.
const var VIVO = {novo: KV.getNumAttributes() > KVP_VISORES, pinta: false, vis: [], modo: -1, conta: -1, parado: 99, ok: false,
	som: 0, ganho: 1.0, esp: [], nivel: [0.0, 0.0, 0.0, 0.0], pico: [0.0, 0.0, 0.0, 0.0], segura: [0, 0, 0, 0],
	env: [{e: 0, v0: 0.0, t: 0.0}, {e: 0, v0: 0.0, t: 0.0}]};
// cada visor desta página diz onde está; o relógio põe um painel pequeno por cima e só ele redesenha
inline function bqVivo(tipo, x, y, w, h, title, pre)
{
	if (VIVO.novo && !VIVO.pinta && !BQ.palco && BQ.pop == "") VIVO.vis.push({tipo: tipo, x: x, y: y, w: w, h: h, title: title, pre: pre});
}

// ---------- escala: tudo é escrito nas coordenadas do esboço ----------
inline function bqA(x, y, w, h) { return [x * BQS, BQOY + y * BQS, w * BQS, h * BQS]; }
inline function bqFont(g, bold, mono, size)
{
	g.setFont(mono ? "Consolas" : (bold ? "Arial Bold" : "Arial"), size * BQS);
}
// texto: (x, y) = canto de cima à esquerda, como no esboço; al = "left", "centred" ou "right"
inline function bqText(g, t, x, y, w, size, bold, mono, col, al)
{
	bqFont(g, bold, mono, size);
	g.setColour(col);
	g.drawAlignedText(t, bqA(x, y - 2, w, size + 6), al);
}
inline function bqTextFit(g, t, x, y, w, h, size, bold, col, al, lines)
{
	bqFont(g, bold, false, size);
	g.setColour(col);
	g.drawFittedText(t, bqA(x, y, w, h), al, lines, 0.7);
}
inline function bqRR(g, x0, y0, x1, y1, r, fill, outl)
{
	if (fill != 0) { g.setColour(fill); g.fillRoundedRectangle(bqA(x0, y0, x1 - x0, y1 - y0), r * BQS); }
	if (outl != 0) { g.setColour(outl); g.drawRoundedRectangle(bqA(x0, y0, x1 - x0, y1 - y0), r * BQS, BQS); }
}
inline function bqRect(g, x0, y0, x1, y1, col)
{
	g.setColour(col);
	g.fillRect(bqA(x0, y0, x1 - x0, y1 - y0));
}
inline function bqLine(g, x0, y0, x1, y1, col, w)
{
	g.setColour(col);
	g.drawLine(x0 * BQS, x1 * BQS, BQOY + y0 * BQS, BQOY + y1 * BQS, w * BQS);
}
inline function bqDisc(g, x0, y0, x1, y1, col)
{
	g.setColour(col);
	g.fillEllipse(bqA(x0, y0, x1 - x0, y1 - y0));
}
inline function bqRing(g, x0, y0, x1, y1, col, w)
{
	g.setColour(col);
	g.drawEllipse(bqA(x0, y0, x1 - x0, y1 - y0), w * BQS);
}
// arco do knob: frações 0..1 do caminho de 270 graus (de 7 a 5 horas)
const var BQ_ARC = Content.createPath();
inline function bqArc(g, cx, cy, r, f0, f1, col, w)
{
	BQ_ARC.clear();
	BQ_ARC.startNewSubPath(0.0, 0.0);
	BQ_ARC.startNewSubPath(1.0, 1.0);
	BQ_ARC.addArc([0.0, 0.0, 1.0, 1.0], -0.75 * Math.PI + 1.5 * Math.PI * f0, -0.75 * Math.PI + 1.5 * Math.PI * f1);
	g.setColour(col);
	g.drawPath(BQ_ARC, bqA(cx - r, cy - r, 2 * r, 2 * r), w * BQS);
}
// linha quebrada: pts = [x0, y0, x1, y1, ...] em 0..1 dentro da área (y para baixo)
const var BQ_POLY = Content.createPath();
inline function bqPoly(g, pts, x, y, w, h, col, th)
{
	local i = 0;
	BQ_POLY.clear();
	BQ_POLY.startNewSubPath(0.0, 0.0);
	BQ_POLY.startNewSubPath(1.0, 1.0);
	BQ_POLY.startNewSubPath(pts[0], pts[1]);
	for (i = 2; i < pts.length - 1; i += 2) BQ_POLY.lineTo(pts[i], pts[i + 1]);
	g.setColour(col);
	g.drawPath(BQ_POLY, bqA(x, y, w, h), th * BQS);
}
// área de clique (coordenadas do esboço): tipo e dados
inline function bqHit(x0, y0, x1, y1, t, a, b)
{
	BqPanel.data.hits.push([x0, y0, x1, y1, t, a, b]);
}
inline function bqTag(g, x, y, t, col, right)
{
	local w = t.length * 7.4 + 12;
	local xx = right ? x - w : x;
	bqRR(g, xx, y, xx + w, y + 17, 3, 0xFF0C0C0C, col);
	bqText(g, t, xx + 6, y + 2, w - 8, 11, true, false, col, "left");
	return w;
}
// moldura tracejada (só no MODO DEV)
inline function bqDash(g, x0, y0, x1, y1, col)
{
	local i = 0;
	local n = 0;
	if (!BQ.dev) return;
	n = Math.floor((x1 - x0) / 15);
	for (i = 0; i < n; i++)
	{
		bqLine(g, x0 + i * 15, y0, Math.min(x1, x0 + i * 15 + 9), y0, col, 2);
		bqLine(g, x0 + i * 15, y1, Math.min(x1, x0 + i * 15 + 9), y1, col, 2);
	}
	n = Math.floor((y1 - y0) / 15);
	for (i = 0; i < n; i++)
	{
		bqLine(g, x0, y0 + i * 15, x0, Math.min(y1, y0 + i * 15 + 9), col, 2);
		bqLine(g, x1, y0 + i * 15, x1, Math.min(y1, y0 + i * 15 + 9), col, 2);
	}
}
// cinza "EM DESENVOLVIMENTO" por cima de uma área (no MODO DEV: moldura lilás do esboço)
inline function bqGrey(g, x0, y0, x1, y1, label)
{
	if (BQ.dev)
	{
		bqDash(g, x0, y0, x1, y1, BQC.prop);
		bqTag(g, x1 - 10, y0 + 8, "PROPOSTO · MOTOR", BQC.prop, true);
		return;
	}
	g.setColour(0xA8141416);
	g.fillRoundedRectangle(bqA(x0, y0, x1 - x0, y1 - y0), 7 * BQS);
	if (label == "") return;
	local w = label.length * 7.6 + 14;
	bqRR(g, x1 - w - 10, y1 - 27, x1 - 10, y1 - 8, 4, 0xFF3C3C40, 0);
	bqText(g, label, x1 - w - 3, y1 - 24, w, 12, true, false, 0xFFE1E1E6, "left");
}

// FM 4 op por operador (motor 0.23.0) e ANTI-SERRILHADO (0.26.0): um por camada, como os outros
// ajustes do synth (SynB/SynC/SynD na frente)
if (isDefined(KVP["Fm4Op1Level"]))
{
	for (k = 1; k <= 4; k++)
		for (f in ["Level", "Ratio", "Attack", "Decay", "Sustain"]) SYN_LAYER_P["Fm4Op" + k + f] = 1;
	SYN_LAYER_P["Fm4Feedback"] = 1;
}
if (isDefined(KVP["Fm4AntiAlias"])) SYN_LAYER_P["Fm4AntiAlias"] = 1;
// FM-X: forma espectral dos operadores (como a da Yamaha MONTAGE M), uma por camada
if (isDefined(KVP["FmxForm"])) for (n in ["FmxForm", "FmxSkirt", "FmxResonance", "FmxFormOps"]) SYN_LAYER_P[n] = 1;
inline function bqIrName(i)
{
	if (i <= 0) return "nenhum (tipo do reverb)";
	return i - 1 < IR_NAMES.length ? IR_NAMES[i - 1] : "IR " + fmtNum(i, 0);
}

// ---------- valores ----------
inline function bqHas(p) { return p != "" && isDefined(KVP[layerName(p)]); }
inline function bqRange(p)
{
	// nas camadas B, C e D o -1 e o 0 querem dizer "igual à camada A"; na tela aparece o valor da A
	if (p == "ArpPattern" || p == "ArpPatternLength") return KVP_RANGE[KVP[p]];
	return KVP_RANGE[KVP[layerName(p)]];
}
inline function bqGet(p) { return bqHas(p) ? kvGet(p) : 0.0; }
inline function bqTier(p)
{
	if (!bqHas(p) || !isDefined(KVP_TIER)) return 2;
	return KVP_TIER[KVP[layerName(p)]];
}
// guarda uma mexida para DESFAZER; as mais velhas saem depois de 200 (não cresce sem fim)
inline function bqUndoAdd(e)
{
	BQ.undo.push(e);
	while (BQ.undo.length > 200) BQ.undo.removeElement(0);
}
// muda um ajuste guardando para DESFAZER (o nome completo, com a camada)
inline function bqSet(p, v)
{
	local full = layerName(p);
	local old = kvGet(p);
	if (!isDefined(KVP[full])) return;
	if (old == v) return;
	bqUndoAdd([full, old, v]);
	BQ.redo.clear();
	kvSet(p, v);
	// MONO e GRAVE MONO: valem para todos os programas e voltam ao abrir (settings.json)
	if (SET_PARAMS.indexOf(full) >= 0) settingsSave();
}
// fração 0..1 do knob <-> valor, com a curva de cada unidade (Hz log, tempo exponencial)
inline function bqFrac(p, u, v)
{
	local r = bqRange(p);
	if (r[1] <= r[0]) return 0.0;
	if (u == "hz" && r[0] > 0) return Math.log(v / r[0]) / Math.log(r[1] / r[0]);
	if (u == "tm" && r[1] > 1) return Math.log(1 + Math.max(0, v) * 20) / Math.log(1 + r[1] * 20);
	return (v - r[0]) / (r[1] - r[0]);
}
// (parâmetro de inline function não muda no HISE: o valor novo vai numa variável local)
inline function bqFromFrac(p, u, frac)
{
	local r = bqRange(p);
	local v = 0.0;
	local f = Math.range(frac, 0.0, 1.0);
	if (u == "hz" && r[0] > 0) v = r[0] * Math.pow(r[1] / r[0], f);
	else if (u == "tm" && r[1] > 1) v = (Math.exp(f * Math.log(1 + r[1] * 20)) - 1) / 20;
	else v = r[0] + (r[1] - r[0]) * f;
	// OITAVAS do arpejo: inteiras, ou quebradas em semitons (como o RANGE do Nord)
	if (u == "octq") v = Math.abs(v - Math.round(v)) < 0.12 ? Math.round(v) : Math.round(v * 12) / 12;
	if (u == "semi" || u == "cent" || u == "cents" || u == "int" || u == "oct" || u == "ms" || u == "nota" || u == "ch" || u == "int1" || u == "voltas" || u == "hzd") v = Math.round(v);
	return Math.range(v, r[0], r[1]);
}
const var BQ_NOTES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
inline function bqFmt(v, u)
{
	if (u == "pct") return fmtNum(Math.round(v * 100), 0) + " %";
	if (u == "pctb") return (v > 0 ? "+" : "") + fmtNum(Math.round(v * 100), 0) + " %";
	if (u == "hz") return v >= 1000 ? fmtNum(v / 1000, 1) + " kHz" : (v >= 10 ? fmtNum(v, 0) + " Hz" : fmtNum(v, 2) + " Hz");
	if (u == "hzl") return fmtNum(v, 2) + " Hz";
	if (u == "hzd") return v < 20 ? "DESL" : fmtNum(Math.max(40, v), 0) + " Hz";
	if (u == "tm") return v < 1 ? fmtNum(Math.round(v * 1000), 0) + " ms" : (v < 10 ? fmtNum(v, 2) + " s" : fmtNum(v, 1) + " s");
	if (u == "db") return v <= 0.0005 ? "-inf dB" : ((v >= 1 ? "+" : "") + fmtNum(20 * Math.log(v) / Math.log(10), 1) + " dB");
	if (u == "dbr") return (v >= 0 ? "+" : "") + fmtNum(v, 1) + " dB";
	if (u == "semi") return (v >= 0 ? "+" : "") + fmtNum(v, 0) + " semi";
	if (u == "cent") return v == 0 ? "0 cent" : ((v > 0 ? "+" : "") + fmtNum(v, 0) + " cent");
	if (u == "cents") return fmtNum(v, 0) + " cent";
	if (u == "pan") return Math.abs(v) < 0.01 ? "C" : (v < 0 ? "L" : "R") + fmtNum(Math.round(Math.abs(v) * 100), 0);
	if (u == "ms") return fmtNum(v, 0) + " ms";
	if (u == "oct") return (v >= 0 ? "+" : "") + fmtNum(v, 0) + " oct";
	if (u == "nota") return BQ_NOTES[Math.round(v) % 12] + fmtNum(Math.floor(Math.round(v) / 12) - 1, 0);
	if (u == "bpm") return fmtNum(v, 0) + " bpm";
	if (u == "x") return v <= 0 ? "DA FORMA" : fmtNum(v, 2);
	if (u == "fb") return v <= 0 ? "AUTO" : fmtNum(Math.round(v * 100), 0) + " %";
	if (u == "tm0") return v <= 0 ? "SEM" : (v < 1 ? fmtNum(Math.round(v * 1000), 0) + " ms" : fmtNum(v, 2) + " s");
	if (u == "ch") return "canal " + fmtNum(v, 0);
	if (u == "int") return fmtNum(v, 0);
	if (u == "int1") return fmtNum(v + 1, 0);
	if (u == "voltas") return v < 0.5 ? "SEM FIM" : fmtNum(v, 0);
	if (u == "octq") return fmtNum(v, Math.abs(v - Math.round(v)) < 0.02 ? 0 : 1);
	return fmtNum(v, 2);
}
// listas dos seletores: as do painel (LISTS) e as daqui
const var BQL = {
	pmodel: ["PIANO", "RHODES", "SUITCASE", "WURLI", "CLAVINET", "CP-70", "CP-80", "PIANET", "CAUDA", "ARMARIO", "RMI", "CP-30", "EP-30"],
	osc2: ["SERRA", "PULSO", "TRI", "SENO", "ANEL"],
	osc3: ["SERRA", "PULSO", "TRI", "SENO"],
	slope: ["24 DB", "18 DB", "12 DB", "6 DB"],
	prio: ["ULTIMA", "GRAVE", "AGUDA"],
	glide: ["SEMPRE", "LIGADO"],
	charw: ["VALVULA", "FITA", "TRAFO"],
	os: ["DESL", "ECO", "MAX"],
	qual: ["LEVE", "ALTA", "FIEL"],
	fmxforma: ["DA VOZ", "ALL 1", "ALL 2", "ODD 1", "ODD 2", "RES 1", "RES 2"],
	fmxops: ["TODOS", "MODULADORES", "PORTADORAS"],
	vocsrc: ["VOGAIS", "MIC"],
	micin: ["1+2", "SO 1", "SO 2"],
	clavp: ["AD", "AC", "BC", "BD"],
	rhvar: ["PADRAO", "SPARKLETOP 69-70", "MK I 71-75", "MK I 76-79", "MK II 79-83", "MK V 84", "MK 7", "MK 8", "PIANO BASS"],
	wuvar: ["PADRAO (200A)", "112 / 112A", "120", "140 / 140A", "140B", "200", "200A TARDIO", "270", "206 / 214 ESCOLA"],
	clvar: ["D6", "C", "E7", "DUO", "I / II"],
	arpsync: ["LIVRE", "1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32", "1/2", "1/2T", "1/4T", "1/1", "1/1T", "1/1.", "1/2.", "1/4.", "1/8.", "1/16.", "1/32.", "1/32T", "1/64", "1/64T"],
	arpdir: ["SOBE", "DESCE", "SOBE/DESCE", "SORTEIA"],
	arpm: ["OFF", "UP", "DOWN", "UP/DN", "RND", "POLY", "GATE", "UP/DN +", "DN/UP", "DN/UP +", "TOCADA", "DE FORA", "DE DENTRO", "RND S/ REPETIR", "PASSEIA", "2 VEZES", "4 VEZES"],
	arpfalta: ["OITAVA", "REPETE", "CALA", "FICA NA ULTIMA"],
	arptrig: ["1a TECLA", "CADA TECLA", "RELOGIO"],
	arptroca: ["JA", "NO PASSO", "NO TEMPO", "NO FIM"],
	arpanda: ["PARA FRENTE", "PARA TRAS", "VAI E VOLTA", "SORTEIA", "PASSEIA"],
	arpacorde: ["DESL", "5a", "OITAVA", "MAIOR", "MENOR", "SUS2", "SUS4", "DIM", "AUM", "7", "7M", "m7", "m7(b5)", "6", "ADD9", "DA ESCALA"],
	arpinv: ["NORMAL", "1a INV", "2a INV", "3a INV"],
	arpescala: ["DESL", "MAIOR", "MENOR", "MENOR HARM.", "MENOR MEL.", "DORICA", "FRIGIA", "LIDIA", "MIXOLIDIA", "PENTA MAIOR", "PENTA MENOR", "BLUES", "TONS INTEIROS"],
	arptom: ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"],
	tape: ["15 IPS", "30 IPS"],
	pre: ["DESL", "SUITCASE 79", "SUITCASE 82", "PALCO", "HOT ROD", "12AX7", "TRANSIST."],
	cab: ["DESL", "SUITCASE", "BRIT 30W", "AMERICANO", "DUO", "COMBO", "PA"],
	mic: ["LINHA", "DINAMICO", "CONDENS.", "FITA"],
	revcol: ["NORMAL", "CLARO", "ESCURO", "EXTRA"],
	onoff: ["OFF", "ON"],
	temper: ["IGUAL", "WERCKMEISTER III", "VALLOTTI", "KIRNBERGER III", "MESOTONICO", "JUSTA", "PITAGORICA", "SCALA (.SCL)"],
	pmic: ["DE QUEM TOCA", "DA PLATEIA", "PERTO DAS CORDAS"],
	// VOZ dos pianos eletrônicos: RMI Electra-Piano, Yamaha CP-30, Roland EP-30
	pvrmi: ["PIANO", "CRAVO", "ALAUDE", "CELESTA"],
	pvcp30: ["PIANO 1", "PIANO 2", "CRAVO", "CLAVI"],
	pvep30: ["PIANO", "PIANO BRILHANTE", "CRAVO", "VIBRAFONE"]
};
inline function bqList(name)
{
	if (isDefined(BQL[name])) return BQL[name];
	if (isDefined(LISTS[name])) return LISTS[name];
	return [];
}
// formas de cada motor (o seletor FORMA muda de sentido com o motor)
inline function bqWaveList()
{
	local m = Math.round(bqGet("OscMode"));
	if (m == 0 || m == 1 || m == 3) return LISTS.wave;
	if (isDefined(LISTS["sub" + m])) return LISTS["sub" + m];
	return ["FORMA 1", "FORMA 2", "FORMA 3", "FORMA 4", "FORMA 5"];
}

// ---------- células (100 x 124), como no esboço ----------
// it = [parâmetro, rótulo, unidade]  unidade: "b" botão, "L:lista" seletor, "T:texto" seletor fixo,
// "W" formas do motor, ou uma unidade de knob (pct, hz, tm, db, semi...). Parâmetro "" = item
// proposto (só aparece desenhado, com o texto de exemplo em it[3]).
inline function bqTierDot(g, x, y, p, sel)
{
	if (p == "" || !bqHas(p)) return;
	if (!(BQ.editTier || sel)) return;
	bqDisc(g, x + BQG.cw - 15, y + 7, x + BQG.cw - 6, y + 16, BQ_TIER_COL[bqTier(p)]);
	if (BQ.editTier) bqHit(x + BQG.cw - 20, y + 2, x + BQG.cw, y + 22, "tier", p, 0);
}
inline function bqLabel(g, x, y, label, maxLines)
{
	bqTextFit(g, label, x + 5, y, BQG.cw - 10, maxLines * 17 + 2, 15, true, BQC.txt, "centredTop", maxLines);
}
inline function bqKnobCell(g, x, y, frac, val, label, valCol)
{
	local cx = x + BQG.cw / 2;
	local cy = y + 46;
	local r = 28;
	local a = 0.0;
	bqDisc(g, cx - r - 6, cy - r - 6, cx + r + 6, cy + r + 6, BQC.dark);
	bqArc(g, cx, cy, r + 3, 0.0, 1.0, 0xFF404046, 5);
	if (frac > 0.002) bqArc(g, cx, cy, r + 3, 0.0, frac, BQC.red, 5);
	bqDisc(g, cx - r + 5, cy - r + 5, cx + r - 5, cy + r - 5, 0xFF36363A);
	bqRing(g, cx - r + 5, cy - r + 5, cx + r - 5, cy + r - 5, 0xFF5A5A60, 1);
	a = Math.PI * (0.75 + 1.5 * frac);
	bqLine(g, cx + Math.cos(a) * 6, cy + Math.sin(a) * 6, cx + Math.cos(a) * (r - 8), cy + Math.sin(a) * (r - 8), BQC.txt, 3);
	bqText(g, val, x, y + 88, BQG.cw, 14, true, true, valCol, "centred");
	bqLabel(g, x, y + 108, label, 2);
}
inline function bqSelCell(g, x, y, val, label)
{
	local w = Math.min(BQG.cw - 12, 126);
	local xx = x + (BQG.cw - w) / 2;
	bqRR(g, xx, y + 28, xx + w, y + 64, 4, BQC.box, BQC.boxl);
	bqFont(g, true, true, val.length > (w - 40) / 9 ? 13 : 16);
	g.setColour(BQC.txt);
	g.drawFittedText(val, bqA(xx + 18, y + 30, w - 36, 32), "centred", 1, 0.6);
	bqText(g, "<", xx + 5, y + 39, 12, 13, true, true, BQC.txt3, "left");
	bqText(g, ">", xx + w - 13, y + 39, 12, 13, true, true, BQC.txt3, "left");
	bqLabel(g, x, y + 80, label, 3);
}
inline function bqBtnCell(g, x, y, on, label)
{
	local cx = x + BQG.cw / 2;
	bqDisc(g, cx - 7, y + 14, cx + 7, y + 28, on ? 0xFFFF3C32 : 0xFF4E1818);
	bqRR(g, cx - 34, y + 36, cx + 34, y + 66, 4, 0xFF080808, BQC.boxl);
	bqText(g, on ? "ON" : "OFF", cx - 34, y + 43, 68, 14, true, true, on ? BQC.txt : BQC.txt3, "centred");
	bqLabel(g, x, y + 80, label, 3);
}
// guarda o que a página mostra: nome, unidade, aba (BUSCAR) e lista da página (COPIAR / RESTAURAR)
inline function bqSeen(p, label, u)
{
	BQ.lab[p] = label;
	BQ.unit[p] = u;
	BQ.labAll[p] = label;
	BQ.where[p] = BQ.tab;
	BQ.pageParams.push(p);
}
// texto dos seletores especiais (tabela, jogo de formas do FM 4 op, voz e algoritmo do FM-X)
// quantas escolhas o seletor tem de verdade: só vozes, tabelas e IRs que existem
inline function bqSelN(p, u)
{
	local r = bqRange(p);
	local n = r[1] - r[0] + 1;
	local m = n;
	local om = 0;
	local lst = [];
	if (u.indexOf("L:") == 0 || u == "W")
	{
		lst = u == "W" ? bqWaveList() : bqList(u.substring(2, u.length));
		if (lst.length > 0) m = lst.length;
	}
	else if (u == "FMV") { if (FM_NAMES.length > 0) m = FM_NAMES.length; }
	else if (u == "IR") m = 1 + IR_NAMES.length;
	else if (u == "CAB") m = 2 + IR_LISTS[0].items.length;
	else if (u == "BODY") m = 2 + IR_LISTS[2].items.length;
	else if (u == "WT")
	{
		om = Math.round(bqGet("OscMode"));
		if (om == 1) m = 64 + WT_NAMES.length;
		else if (om == 11 || om == 12) m = 64;
		else if (om == 20) m = LISTS.rsSons.length;
		else if (om == 22) m = 32;
		else m = 8;
	}
	return Math.min(n, m);
}
inline function bqIrCaixa(t, i, zero)
{
	if (i <= 0) return zero;
	if (i == 1) return "FABRICA";
	return i - 2 < IR_LISTS[t].items.length ? IR_LISTS[t].items[i - 2][1] : "IR " + fmtNum(i, 0);
}
inline function bqSelText(p, u, v)
{
	local i = Math.round(v);
	local om = Math.round(bqGet("OscMode"));
	if (u == "WT") return om == 1 ? wavetableName(i) : (om == 20 ? LISTS.rsSons[i % LISTS.rsSons.length] : (om == 22 ? vpmVar(i % 32) : fmtNum(i % bqSelN(p, u) + 1, 0)));
	if (u == "CAB") return bqIrCaixa(0, i, "MODELADO");
	if (u == "BODY") return bqIrCaixa(2, i, "nenhum");
	if (u == "FMSET") return "W" + fmtNum(Math.floor(i / 8) % 8 + 1, 0) + " · A" + fmtNum(i % 8 + 1, 0);
	if (u == "FMV") return i < FM_NAMES.length ? FM_NAMES[i] : "Voz " + fmtNum(i + 1, 0);
	if (u == "FMA") return i == 0 ? "DA VOZ" : fmtNum(i, 0);
	if (u == "IR") return i == 0 ? "nenhum" : bqIrName(i);
	return fmtNum(v, 0);
}
inline function bqCell(g, x, y, it)
{
	local p = it[0];
	local u = it[2];
	local sel = p != "" && p == BQ.sel.p;
	local v = 0.0;
	local lst = [];
	local i = 0;
	local ok = p != "" && bqHas(p);
	local yc = y + BQG.oy;   // conteúdo no meio quando a célula é mais alta
	if (u == "GO")
	{
		// botão que abre outra tela: it = ["", rótulo, "GO", texto do botão, ação]
		bqRR(g, x + 6, yc + 28, x + BQG.cw - 6, yc + 64, 4, BQC.red, 0);
		bqTextFit(g, it[3], x + 8, yc + 30, BQG.cw - 16, 32, 15, true, 0xFFFFFFFF, "centred", 1);
		bqLabel(g, x, yc + 80, it[1], 3);
		bqHit(x, y, x + BQG.cw, y + BQG.ch, it[4], 0, 0);
		return;
	}
	if (sel) bqRR(g, x + 3, y + 3, x + BQG.cw - 3, y + BQG.ch - 3, 7, 0, 0xFFFFFFFF);
	if (sel) bqRR(g, x + 4, y + 4, x + BQG.cw - 4, y + BQG.ch - 4, 6, 0, 0xFFFFFFFF);
	if (!ok)
	{
		// item proposto: só o desenho, com o valor de exemplo, em cinza
		if (u == "b") bqBtnCell(g, x, yc, false, it[1]);
		else if (u.indexOf("L:") == 0 || u.indexOf("T:") == 0 || u == "W") bqSelCell(g, x, yc, it.length > 3 ? it[3] : "-", it[1]);
		else bqKnobCell(g, x, yc, 0.3, it.length > 3 ? it[3] : "-", it[1], BQC.txt2);
		if (!BQ.inGrey)
		{
			if (BQ.dev) bqDash(g, x + 2, y + 2, x + BQG.cw - 2, y + BQG.ch - 2, BQC.prop);
			else { g.setColour(0xB0141416); g.fillRoundedRectangle(bqA(x + 2, y + 2, BQG.cw - 4, BQG.ch - 4), 6 * BQS); }
		}
		return;
	}
	v = bqGet(p);
	if (u == "WT" || u == "FMSET" || u == "FMV" || u == "FMA" || u == "IR" || u == "CAB" || u == "BODY")
	{
		bqSelCell(g, x, yc, bqSelText(p, u, v), it[1]);
		bqHit(x, y, x + BQG.cw, y + BQG.ch, "s", p, u);
		bqSeen(p, it[1], u);
		bqTierDot(g, x, y, p, sel);
		return;
	}
	if (u == "b")
	{
		bqBtnCell(g, x, yc, v >= 0.5, it[1]);
		bqHit(x, y, x + BQG.cw, y + BQG.ch, "b", p, it[1]);
	}
	else if (u.indexOf("L:") == 0 || u == "W")
	{
		lst = u == "W" ? bqWaveList() : bqList(u.substring(2, u.length));
		i = Math.round(v - bqRange(p)[0]);
		bqSelCell(g, x, yc, i >= 0 && i < lst.length ? lst[i] : fmtNum(v, 0), it[1]);
		bqHit(x, y, x + BQG.cw, y + BQG.ch, "s", p, u);
	}
	else if (u.indexOf("T:") == 0)
	{
		bqSelCell(g, x, yc, u.substring(2, u.length), it[1]);
	}
	else
	{
		bqKnobCell(g, x, yc, Math.range(bqFrac(p, u, v), 0.0, 1.0), bqFmt(v, u), it[1], BQC.txt2);
		bqHit(x, y, x + BQG.cw, y + BQG.ch, "k", p, u);
	}
	bqSeen(p, it[1], u);
	bqTierDot(g, x, y, p, sel);
}
// bloco: cols colunas; o = {kind: "prop"|"new", note, w, grey, key, collapsed}
inline function bqBlock(g, x, y, title, items, cols, o)
{
	local n = items.length;
	local c = cols > 0 ? cols : Math.max(1, n);
	local bw = isDefined(o.w) ? o.w : c * BQG.cw + 20;
	local rows = n > 0 ? Math.ceil(n / c) : 0;
	local col = isDefined(o.collapsed) && o.collapsed;
	local bh = col ? 34 : 36 + rows * BQG.ch + 8;
	local rx = x + bw - 10;
	local i = 0;
	local cx0 = x + Math.max(10, Math.floor((bw - c * BQG.cw) / 2));   // células no meio do bloco
	bqRR(g, x, y, x + bw, y + bh, 7, BQC.panel, BQC.line);
	if (isDefined(o.kind)) bqDash(g, x, y, x + bw, y + bh, o.kind == "new" ? BQC.nova : BQC.prop);
	bqText(g, title, x + 28, y + 8, bw - 40, 15, true, false, BQC.acc, "left");
	bqText(g, col ? ">" : "v", x + 10, y + 8, 14, 13, true, false, BQC.txt3, "left");
	if (BQ.dev && isDefined(o.kind)) rx -= bqTag(g, rx, y + 8, o.kind == "new" ? "NOVO NA TELA" : "PROPOSTO · MOTOR", o.kind == "new" ? BQC.nova : BQC.prop, true) + 6;
	if (isDefined(o.note) && (BQ.dev || o.note != "EXISTE")) bqTag(g, rx, y + 8, o.note, BQC.txt3, true);
	if (isDefined(o.key)) bqHit(x, y, x + bw, y + 32, "pop", o.key, title);
	if (col) return [bw, bh];
	bqLine(g, x + 8, y + 32, x + bw - 8, y + 32, BQC.line, 1);
	BQ.inGrey = isDefined(o.grey) || (isDefined(o.kind) && o.kind == "prop");
	for (i = 0; i < n; i++) bqCell(g, cx0 + (i % c) * BQG.cw, y + 36 + Math.floor(i / c) * BQG.ch, items[i]);
	if (BQ.inGrey) bqGrey(g, x, y, x + bw, y + bh, "EM DESENVOLVIMENTO");
	BQ.inGrey = false;
	return [bw, bh];
}

// ---------- moldura comum ----------
const var BQ_TABS = ["PIANO", "ORGAO", "SYNTH · SOM", "SYNTH · MOVIMENTO", "SYNTH · SAIDA", "EFEITOS", "AMP · MASTER · MIDI"];
const var BQ_TAB_X = [[14, 70], [89, 79], [173, 118], [296, 172], [473, 129], [607, 86], [698, 170]];
const var BQ_TITLES = ["PIANO", "ORGAO", "SYNTH · SOM DA CAMADA", "SYNTH · MOVIMENTO E MODULACAO", "SYNTH · SAIDA DA CAMADA", "EFEITOS DA CADEIA", "AMP · MASTER · MIDI"];
inline function bqProgText()
{
	local t = isDefined(KV_TELA_RAW["Screen_1_L2"]) ? KV_TELA_RAW["Screen_1_L2"] : "";
	t = t.replace("<", "").replace(">", "").trim();
	return t;
}
inline function bqCpu(g, x, y) { bqText(g, "CPU " + fmtNum(Math.round(BQ.cpu), 0) + "%", x, y, 98, 14, true, true, BQ.cpu < 60 ? 0xFF78E68C : BQC.acc, "left"); }
inline function bqFrame(g, leftTitle, leftItems, leftSel, leftKind)
{
	local i = 0;
	local x = 0;
	local ly = 0;
	local step = 0;
	local act = false;
	local dirty = BQ.undo.length > 0;
	local dx = BQG.w - 1920;   // o que fica preso à direita acompanha a largura
	// fundo e faixa vermelha do alto
	g.setColour(BQC.bg);
	g.fillRect([0, 0, BQG.iw, BQG.ih]);
	g.setGradientFill([BQC.red, 0, BQOY, BQC.red2, 0, BQOY + 64 * BQS]);
	g.fillRect(bqA(0, 0, BQG.w, 64));
	bqLine(g, 0, 65, BQG.w, 65, BQC.redd, 2);
	bqRR(g, 14, 12, 196, 52, 6, 0xFF0E0E0E, 0);
	bqText(g, "<  VOLTAR AO STAGE", 14, 22, 182, 16, true, false, BQC.txt, "centred");
	bqHit(14, 12, 196, 52, "back", 0, 0);
	bqText(g, "BOUTIQUE", 214, 12, 200, 32, true, false, 0xFFFFFFFF, "left");
	bqText(g, BQ_TITLES[BQ.tab], 392, 22, 600, 18, true, false, 0xFFFFE8E6, "left");
	// programa (< > troca), CPU, versão
	bqRR(g, dx + 1290, 12, dx + 1660, 52, 4, 0xFF080808, 0);
	bqText(g, "<", dx + 1302, 22, 16, 16, true, true, BQC.txt, "left");
	bqText(g, ">", dx + 1640, 22, 16, 16, true, true, BQC.txt, "left");
	bqText(g, bqProgText() + (dirty ? " *" : ""), dx + 1326, 20, 300, 14, false, true, BQC.txt, "left");
	if (dirty) bqText(g, "alterado, nao salvo", dx + 1326, 38, 200, 10, false, false, BQC.yel, "left");
	bqHit(dx + 1290, 12, dx + 1320, 52, "prog", -1, 0);
	bqHit(dx + 1630, 12, dx + 1660, 52, "prog", 1, 0);
	bqRR(g, dx + 1670, 12, dx + 1790, 52, 4, 0xFF080808, 0);
	if (BQ.pop != "") bqCpu(g, dx + 1682, 22); // sem lista aberta quem mostra é o BqCpu
	bqText(g, "KV " + BQ_VERSAO, dx + 1802, 22, 112, 16, true, false, 0xFFFFE8E6, "left");
	// abas
	bqRect(g, 0, 66, BQG.w, 108, 0xFF18181B);
	for (i = 0; i < BQ_TABS.length; i++)
	{
		act = i == BQ.tab;
		x = BQ_TAB_X[i][0];
		bqRR(g, x, 72, x + BQ_TAB_X[i][1], 104, 5, act ? BQC.red : 0xFF2C2C30, 0);
		bqText(g, BQ_TABS[i], x, 80, BQ_TAB_X[i][1], 14, true, false, act ? BQC.txt : BQC.txt2, "centred");
		bqHit(x, 72, x + BQ_TAB_X[i][1], 104, "tab", i, 0);
	}
	// barra de ferramentas
	bqRR(g, dx + 1120, 72, dx + 1209, 104, 5, 0xFF0A0A0A, BQC.line);
	bqText(g, "DESFAZER", dx + 1120, 81, 89, 13, true, false, BQ.undo.length > 0 ? BQC.txt : BQC.txt3, "centred");
	bqHit(dx + 1120, 72, dx + 1209, 104, "undo", 0, 0);
	bqRR(g, dx + 1214, 72, dx + 1295, 104, 5, 0xFF0A0A0A, BQC.line);
	bqText(g, "REFAZER", dx + 1214, 81, 81, 13, true, false, BQ.redo.length > 0 ? BQC.txt : BQC.txt3, "centred");
	bqHit(dx + 1214, 72, dx + 1295, 104, "redo", 0, 0);
	bqRR(g, dx + 1300, 72, dx + 1364, 104, 5, 0xFF0A0A0A, BQC.line);
	bqRR(g, dx + 1303, 75, dx + 1331, 101, 4, BQ.ab == 0 ? BQC.red : 0xFF0A0A0A, 0);
	bqText(g, "A", dx + 1303, 81, 28, 14, true, false, BQC.txt, "centred");
	bqRR(g, dx + 1333, 75, dx + 1361, 101, 4, BQ.ab == 1 ? BQC.red : 0xFF0A0A0A, 0);
	bqText(g, "B", dx + 1333, 81, 28, 14, true, false, BQC.txt, "centred");
	bqHit(dx + 1300, 72, dx + 1332, 104, "ab", 0, 0);
	bqHit(dx + 1332, 72, dx + 1364, 104, "ab", 1, 0);
	bqRR(g, dx + 1369, 72, dx + 1440, 104, 5, 0xFF0A0A0A, BQC.line);
	bqText(g, "COPIAR", dx + 1369, 81, 71, 13, true, false, BQC.txt, "centred");
	bqHit(dx + 1369, 72, dx + 1440, 104, "copy", 0, 0);
	bqRR(g, dx + 1445, 72, dx + 1511, 104, 5, 0xFF0A0A0A, BQC.line);
	bqText(g, "COLAR", dx + 1445, 81, 66, 13, true, false, BQ.clipTab == BQ.tab ? BQC.txt : BQC.txt3, "centred");
	bqHit(dx + 1445, 72, dx + 1511, 104, "paste", 0, 0);
	bqRR(g, dx + 1516, 72, dx + 1716, 104, 5, 0xFF060606, BQC.line);
	bqHit(dx + 1516, 72, dx + 1716, 104, "find", 0, 0);
	bqRR(g, dx + 1721, 72, dx + 1906, 104, 5, BQ.editTier ? BQC.macro : 0xFF0A0A0A, BQC.line);
	bqText(g, "EDITAR TIER: " + (BQ.editTier ? "LIGADO" : "DESL"), dx + 1721, 81, 185, 13, true, false, BQ.editTier ? 0xFF000000 : BQC.txt, "centred");
	bqHit(dx + 1721, 72, dx + 1906, 104, "etier", 0, 0);
	// coluna da esquerda
	bqRR(g, 12, 118, 222, BQG.h - 46, 7, BQC.panel, BQC.line);
	bqText(g, leftTitle, 24, 128, 190, 15, true, false, BQC.acc, "left");
	bqLine(g, 24, 150, 210, 150, BQC.line, 1);
	ly = 158;
	step = Math.min(54, Math.floor((BQG.h - 60 - 158) / Math.max(1, leftItems.length)));
	for (i = 0; i < leftItems.length; i++)
	{
		if (i == leftSel) bqRR(g, 18, ly - 4, 216, ly + step - 8, 5, BQC.red, 0);
		bqText(g, (i < 9 ? " " : "") + fmtNum(i + 1, 0) + "  " + leftItems[i][0], 28, ly, 186, step < 40 ? 13 : 15, true, true, BQC.txt, "left");
		if (leftItems[i][1] != "" && step >= 38) bqText(g, leftItems[i][1], 58, ly + 19, 156, 13, false, false, i == leftSel ? 0xFFFFE8E6 : BQC.txt3, "left");
		bqHit(18, ly - 4, 216, ly + step - 8, leftKind, i, 0);
		ly += step;
	}
	// legenda de baixo
	bqRect(g, 0, BQG.h - 38, BQG.w, BQG.h, 0xFF18181B);
	x = 16;
	for (i = 0; i < 3; i++)
	{
		bqDisc(g, x, BQG.h - 26, x + 11, BQG.h - 15, BQ_TIER_COL[i]);
		bqText(g, BQ_TIER_TXT[i], x + 17, BQG.h - 28, 160, 13, true, false, BQC.txt, "left");
		x += 180;
	}
	if (BQ.dev)
	{
		bqDash(g, x, BQG.h - 30, x + 26, BQG.h - 12, BQC.prop);
		bqText(g, "PROPOSTO · MOTOR: precisa de som novo no motor", x + 34, BQG.h - 28, 380, 13, true, false, BQC.prop, "left");
		x += 400;
	}
	else
	{
		bqRR(g, x, BQG.h - 31, x + 26, BQG.h - 11, 3, 0xFF3C3C40, 0);
		bqText(g, "cinza = em desenvolvimento (nao toca ainda)", x + 34, BQG.h - 28, 340, 13, true, false, BQC.txt3, "left");
		x += 380;
	}
	bqRR(g, x, BQG.h - 33, x + 150, BQG.h - 8, 4, BQ.dev ? 0xFF2A2240 : 0xFF0A0A0A, BQC.line);
	bqText(g, "MODO DEV: " + (BQ.dev ? "LIGADO" : "DESL"), x + 10, BQG.h - 28, 136, 12, true, false, BQ.dev ? BQC.prop : BQC.txt3, "left");
	bqHit(x, BQG.h - 33, x + 150, BQG.h - 8, "dev", 0, 0);
	x += 170;
	bqText(g, BQ.msg != "" ? BQ.msg : "Arraste para mudar, duplo clique volta ao padrao.", x, BQG.h - 28, BQG.w - x - 50, 13, false, false, BQ.msg != "" ? BQC.yel : BQC.txt3, "left");
}

// cabeçalho da página: chips (camada) + INSTRUMENTO + texto
inline function bqHeader(g, chips, chipSel, chipKind, inst, text)
{
	local x0 = BQ_X0;
	local x = x0 + 12;
	local y = 118;
	local i = 0;
	bqRR(g, x0, y, BQG.x1, y + 46, 7, BQC.panel2, 0);
	if (chips.length > 0)
	{
		bqText(g, chipKind == "chain" ? "CADEIA" : "CAMADA", x, y + 14, 70, 14, true, false, BQC.txt3, "left");
		x += 72;
		for (i = 0; i < chips.length; i++)
		{
			bqRR(g, x, y + 8, x + 33, y + 38, 5, i == chipSel ? BQC.red : 0xFF0A0A0A, BQC.line);
			bqText(g, chips[i], x, y + 15, 33, 14, true, false, BQC.txt, "centred");
			bqHit(x, y + 8, x + 33, y + 38, "layer", i, chipKind);
			x += 38;
		}
		x += 12;
	}
	if (inst != "")
	{
		bqText(g, "INSTRUMENTO", x, y + 14, 106, 14, true, false, BQC.txt3, "left");
		x += 108;
		bqRR(g, x, y + 8, x + 170, y + 38, 4, BQC.box, 0);
		bqText(g, "<", x + 12, y + 15, 14, 15, true, true, BQC.txt, "left");
		bqText(g, inst, x + 26, y + 15, 118, 15, true, true, BQC.txt, "centred");
		bqText(g, ">", x + 148, y + 15, 14, 15, true, true, BQC.txt, "left");
		bqHit(x, y + 8, x + 85, y + 38, "inst", -1, 0);
		bqHit(x + 85, y + 8, x + 170, y + 38, "inst", 1, 0);
		x += 184;
	}
	bqTextFit(g, text, x, y + 4, BQG.x1 - x - 12, 38, 14, false, BQC.txt2, "left", 2);
}

inline function bqSideBtn(g, x0, x1, by, t, kind)
{
	bqRR(g, x0 + 14, by, x1 - 14, by + 36, 5, 0xFF0A0A0A, BQC.line);
	bqText(g, t, x0 + 14, by + 10, x1 - x0 - 28, 14, true, false, BQC.txt, "centred");
	bqHit(x0 + 14, by, x1 - 14, by + 36, kind, 0, 0);
}
// ---------- painel da direita: TIER / EXPOSIÇÃO NO STAGE ----------
// macros: [[nome, nota]]; counts: [macro, painel, boutique] do que está na página
inline function bqTierPanel(g, ctxTitle, macros, counts)
{
	local x0 = BQG.x1 + 12;
	local x1 = BQG.w - 12;
	local y = 238;
	local i = 0;
	local st = bqTier(BQ.sel.p);
	local by = 0;
	local p = BQ.sel.p;
	local v = bqHas(p) ? bqGet(p) : 0;
	bqRR(g, x0, 118, x1, BQG.h - 46, 7, BQC.panel, BQC.line);
	bqText(g, "TIER / EXPOSICAO NO STAGE", x0 + 14, 128, 280, 15, true, false, BQC.acc, "left");
	bqLine(g, x0 + 14, 150, x1 - 14, 150, BQC.line, 1);
	bqRR(g, x0 + 14, 160, x1 - 14, 228, 5, BQC.box, 0);
	if (!isDefined(BQ.lab[p]))
	{
		bqText(g, "NADA ESCOLHIDO", x0 + 24, 166, 250, 13, true, false, BQC.txt3, "left");
		bqText(g, "clique num ajuste", x0 + 24, 186, 250, 15, true, false, BQC.txt2, "left");
		st = -1;
	}
	else
	{
		bqText(g, BQ.sel.block, x0 + 24, 166, 250, 13, true, false, BQC.txt3, "left");
		bqText(g, BQ.lab[p], x0 + 24, 184, 250, 17, true, true, BQC.txt, "left");
	}
	if (st >= 0 && bqHas(p)) bqText(g, layerName(p) + " = " + bqFmt(v, BQ.sel.u), x0 + 24, 207, 260, 12, false, true, BQC.txt2, "left");
	for (i = 0; i < 3; i++)
	{
		bqRing(g, x0 + 18, y + 1, x0 + 34, y + 17, BQC.txt2, 2);
		if (i == st) bqDisc(g, x0 + 23, y + 6, x0 + 29, y + 12, BQC.txt);
		bqDisc(g, x0 + 44, y + 4, x0 + 54, y + 14, BQ_TIER_COL[i]);
		bqText(g, BQ_TIER_TXT[i], x0 + 62, y, 200, 14, true, false, BQC.txt, "left");
		y += 26;
	}
	y += 6;
	bqText(g, ctxTitle, x0 + 14, y, 270, 13, true, false, BQC.txt3, "left");
	y += 22;
	for (i = 0; i < 8; i++)
	{
		bqRR(g, x0 + 14, y, x1 - 14, y + 26, 4, i < macros.length ? 0xFF0E0E0E : 0xFF161618, BQC.line);
		bqText(g, fmtNum(i + 1, 0), x0 + 22, y + 5, 16, 13, true, true, i < macros.length ? BQC.macro : BQC.txt3, "left");
		if (i < macros.length)
		{
			bqText(g, macros[i][0], x0 + 42, y + 5, 190, 13, true, false, BQC.txt, "left");
			bqText(g, macros[i][1], x1 - 120, y + 7, 98, 11, false, true, BQC.txt3, "right");
		}
		else bqText(g, "vaga livre", x0 + 42, y + 5, 190, 13, false, false, BQC.txt3, "left");
		y += 30;
	}
	bqText(g, "macros: os knobs do painel do Stage", x0 + 14, y + 2, 270, 12, false, false, BQC.txt3, "left");
	y += 24;
	bqText(g, "NESTA PAGINA", x0 + 14, y, 270, 13, true, false, BQC.txt3, "left");
	y += 20;
	for (i = 0; i < 3; i++)
	{
		bqRR(g, x0 + 14, y, x1 - 14, y + 24, 4, 0xFF0E0E0E, BQC.line);
		bqDisc(g, x0 + 22, y + 7, x0 + 32, y + 17, BQ_TIER_COL[i]);
		bqText(g, BQ_TIER_TXT[i], x0 + 40, y + 4, 200, 13, true, false, BQC.txt, "left");
		bqText(g, fmtNum(counts[i], 0), x1 - 60, y + 4, 40, 13, true, true, BQC.txt, "right");
		y += 28;
	}
	by = BQG.h - 46 - 4 * 44 - 70;
	bqRR(g, x0 + 14, by, x1 - 14, by + 58, 6, BQC.red, 0);
	bqText(g, "VALOR PADRAO", x0 + 14, by + 9, x1 - x0 - 28, 15, true, false, BQC.txt, "centred");
	bqText(g, "DO SELECIONADO", x0 + 14, by + 31, x1 - x0 - 28, 15, true, false, BQC.txt, "centred");
	bqHit(x0 + 14, by, x1 - 14, by + 58, "def", 0, 0);
	by += 68;
	bqSideBtn(g, x0, x1, by, "SALVAR SOM DA CAMADA", "save");
	bqSideBtn(g, x0, x1, by + 44, "SALVAR NO PROGRAMA", "store");
	bqSideBtn(g, x0, x1, by + 88, "DESFAZER TUDO", "undoall");
	bqSideBtn(g, x0, x1, by + 132, "RESTAURAR ORIGINAL", "restore");
}
// conta os tiers dos itens existentes de uma lista de blocos
inline function bqCount(lists)
{
	local c = [0, 0, 0];
	local t = 0;
	for (l in lists)
		for (it in l)
			if (it[0] != "" && bqHas(it[0])) { t = Math.min(2, bqTier(it[0])); c[t] = c[t] + 1; }
	return c;
}

// ---------- visores desenhados (calculados dos ajustes, não do som) ----------
inline function bqVizBox(g, x, y, w, h, title)
{
	local i = 0;
	bqRR(g, x, y, x + w, y + h, 7, BQC.viz, BQC.line);
	bqText(g, title, x + 10, y + 7, w - 20, 13, true, false, BQC.txt2, "left");
	for (i = 1; i < 4; i++) bqLine(g, x + 10, y + 30 + (h - 40) * i / 4, x + w - 10, y + 30 + (h - 40) * i / 4, BQC.grid, 1);
	for (i = 1; i < 6; i++) bqLine(g, x + 10 + (w - 20) * i / 6, y + 30, x + 10 + (w - 20) * i / 6, y + h - 10, BQC.grid, 1);
}
// ---- pedaços ao vivo (VIVO_Q é o último quadro do motor; as posições estão em tools/kv-nord/src/visores.rs) ----
const var VIVO_Q = Buffer.create(1024);
const var VIVO_NOMES = ["PIANO", "SYNTH", "ORGAO", "MASTER"];
const var VIVO_PTS = [];
// espectro de verdade: 64 faixas de 20 Hz a 20 kHz, de -72 a 0 dB, com a marca do pico
inline function vivoEspectro(g, x, y, w, h, col, marca)
{
	local i = 0;
	local bw = (w - 20) / 64;
	local gy = y + h - 10;
	for (i = 0; i < VIVO.esp.length; i++)
	{
		if (VIVO_Q[320 + i] > 0.01) bqRect(g, x + 10 + i * bw, gy - (h - 40) * VIVO_Q[320 + i], x + 9 + (i + 1) * bw, gy, col);
		if (marca && VIVO.esp[i] > 0.02) bqRect(g, x + 10 + i * bw, gy - (h - 40) * VIVO.esp[i] - 2, x + 9 + (i + 1) * bw, gy - (h - 40) * VIVO.esp[i], BQC.macro);
	}
}
inline function vivoOnda(g, x, y, w, h)
{
	local i = 0;
	VIVO_PTS.clear();
	for (i = 0; i < 256; i += 2)
	{
		VIVO_PTS.push(i / 254);
		VIVO_PTS.push(VIVO.som > 0 ? Math.range(0.5 - 0.46 * VIVO.ganho * VIVO_Q[64 + i], 0, 1) : 0.5);
	}
	bqPoly(g, VIVO_PTS, x, y, w, h, BQC.grn, 2);
}
// quatro medidores (piano, synth, órgão, master) com o pico em laranja, e o osciloscópio ao lado
inline function vivoNivel(g, x, y, w, h)
{
	local mw = Math.min(330, w * 0.55);
	local i = 0;
	local k = 0;
	local n = Math.floor((h - 84) / 10);
	local xx = 0.0;
	local gy = y + h - 34;
	for (i = 0; i < 4; i++)
	{
		xx = x + 14 + i * (mw - 14) / 4;
		for (k = 0; k < n; k++) bqRect(g, xx + 14, gy - k * 10 - 7, xx + 44, gy - k * 10, k < VIVO.nivel[i] * n ? (k >= n * 0.92 ? BQC.red : BQC.visible) : 0xFF141818);
		if (VIVO.pico[i] > 0.01) bqRect(g, xx + 11, gy - VIVO.pico[i] * n * 10 - 2, xx + 47, gy - VIVO.pico[i] * n * 10 + 1, 0xFFFF9A1F);
		bqText(g, VIVO_NOMES[i], xx - 8, y + h - 26, 74, 11, true, false, BQC.txt3, "centred");
	}
	vivoOnda(g, x + mw + 8, y + 32, w - mw - 20, h - 44);
}
// forma de onda de um período (fase 0..1) para o motor e a forma escolhidos
inline function bqWaveAt(ph, wf, ctrl)
{
	if (wf == 1) return 0.55 * (1 - 2 * ph) + 0.45 * (1 - 2 * ((ph * 1.01 + 0.31) % 1.0));
	if (wf == 2 || wf == 6) return ph < 0.5 + 0.4 * (ctrl - 0.5) ? 0.8 : -0.8;
	if (wf == 3) return 1 - 4 * Math.abs(ph - 0.5);
	if (wf == 4) return Math.sin(2 * Math.PI * ph);
	return (1 - 2 * ph) * 0.85 + 0.25 * ctrl * Math.sin(4 * Math.PI * ph);
}
const var BQ_PTS = [];
inline function bqVizWave(g, x, y, w, h, title)
{
	local wf = Math.round(bqGet("Waveform"));
	local om = Math.round(bqGet("OscMode"));
	local c = bqGet("OscCtrl");
	local i = 0;
	local ph = 0.0;
	local t = 0.0;
	bqVivo("onda", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	if (om != 0) wf = om == 1 || om == 11 || om == 12 ? 5 : 4;
	BQ_PTS.clear();
	for (i = 0; i < 120; i++)
	{
		t = i / 119 * 2.0;
		ph = t % 1.0;
		BQ_PTS.push(i / 119);
		if (om == 0 || om == 10) BQ_PTS.push(0.5 - 0.42 * bqWaveAt(ph, wf, c));
		else if (om == 1 || om == 11 || om == 12) BQ_PTS.push(0.5 - 0.42 * ((1 - c) * Math.sin(2 * Math.PI * ph) + c * (1 - 2 * ph)));
		else BQ_PTS.push(0.5 - 0.42 * Math.sin(2 * Math.PI * ph + c * 2.5 * Math.sin(2 * Math.PI * ph * 2)));
	}
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.grn, 2);
}
// curva do filtro: passa-baixas de 2 ou 4 polos com ressonância (aproximada), passa-altas e banda
inline function bqFilterPts(fc)
{
	local q = bqGet("Resonance");
	local ft = Math.round(bqGet("FilterType"));
	local on = bqGet("FilterOn") > 0.5;
	local i = 0;
	local r = 0.0;
	local m = 0.0;
	local d = 0.0;
	local dmp = 0.707 - 0.62 * q + 0.03;
	local poles = ft == 0 || ft == 5 ? 1 : 2;
	BQ_PTS.clear();
	for (i = 0; i < 100; i++)
	{
		r = 20 * Math.pow(1000, i / 99) / fc;
		m = 1.0 / Math.sqrt(Math.pow(1 - r * r, 2) + Math.pow(r * 2 * dmp, 2));
		if (ft == 4) m = m * r * r;
		if (ft == 3) m = m * r * 2 * dmp;
		m = Math.pow(m, poles);
		if (!on) m = 1.0;
		d = Math.max(-48, 20 * Math.log(m + 0.000001) / Math.log(10));
		BQ_PTS.push(i / 99);
		BQ_PTS.push(Math.range(1 - (d + 48) / 66, 0, 1));
	}
}
// vivo = corte que está soando agora (0 = nenhum): a curva do ajuste fica apagada atrás
inline function bqVizFilter(g, x, y, w, h, title, vivo)
{
	local fc = vivo > 0 ? vivo : bqGet("Cutoff");
	local f = Math.range(Math.log(fc / 20) / Math.log(1000), 0.05, 0.85);
	bqVivo("filtro", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	if (vivo > 0)
	{
		vivoEspectro(g, x, y, w, h, 0x4046AA78, false);
		bqFilterPts(bqGet("Cutoff"));
		bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, Colours.withAlpha(BQC.grn, 0.35), 1);
	}
	bqFilterPts(fc);
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.grn, 2);
	bqText(g, "20 Hz", x + 14, y + h - 26, 60, 11, false, true, BQC.txt3, "left");
	bqText(g, "20 kHz", x + w - 64, y + h - 26, 60, 11, false, true, BQC.txt3, "left");
	bqText(g, bqFmt(fc, "hz"), x + 10 + (w - 20) * f - 20, y + 32, 80, 11, false, true, BQC.yel, "left");
}
inline function bqEnvPts(a, d, s, r, sc, top)
{
	local tot = Math.max(0.05, a + d + 0.6 + r);
	local i = 0;
	BQ_PTS.clear();
	BQ_PTS.push(0.0); BQ_PTS.push(1.0);
	BQ_PTS.push(a / tot); BQ_PTS.push(1 - 0.92 * sc);
	for (i = 1; i < 24; i++) { BQ_PTS.push((a + d * i / 23) / tot); BQ_PTS.push(1 - 0.92 * sc * (s + (1 - s) * Math.exp(-4 * i / 23))); }
	BQ_PTS.push((a + d + 0.6) / tot); BQ_PTS.push(1 - 0.92 * sc * s);
	for (i = 1; i < 16; i++) { BQ_PTS.push((a + d + 0.6 + r * i / 15) / tot); BQ_PTS.push(1 - 0.92 * sc * s * Math.exp(-4 * i / 15)); }
	return tot;
}
inline function bqVizEnv(g, x, y, w, h, title)
{
	local a = Math.min(3, bqGet("Attack"));
	local d = Math.min(6, bqGet("Decay"));
	local s = bqGet("Sustain");
	local r = Math.min(4, bqGet("Release"));
	local fo = bqGet("FEnvOn") > 0.5;
	local tot = 0.0;
	bqVivo("env", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	if (fo) bqEnvPts(Math.min(3, bqGet("FEnvAttack")), Math.min(6, bqGet("FEnvDecay")), bqGet("FEnvSustain"), Math.min(4, bqGet("FEnvRelease")), 0.55, 0);
	else bqEnvPts(a, d, s, r, 0.55 * Math.max(0.05, bqGet("FilterEnv")), 0);
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.macro, 2);
	bqEnvPts(a, d, s, r, 1.0, 0);
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.grn, 2);
	bqText(g, "volume", x + w - 160, y + 32, 60, 11, false, true, BQC.grn, "left");
	bqText(g, "filtro", x + w - 96, y + 32, 60, 11, false, true, BQC.macro, "left");
}
// espectro calculado: harmônicos da forma passando pela curva do filtro
inline function bqVizSpec(g, x, y, w, h, title)
{
	local wf = Math.round(bqGet("Waveform"));
	local om = Math.round(bqGet("OscMode"));
	local fc = bqGet("Cutoff");
	local q = bqGet("Resonance");
	local on = bqGet("FilterOn") > 0.5;
	local k = 0;
	local a = 0.0;
	local f = 0.0;
	local r = 0.0;
	local xx = 0.0;
	local d = 0.0;
	local gx0 = x + 10;
	local gx1 = x + w - 10;
	local gy1 = y + h - 10;
	bqVivo("espectro", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	for (k = 1; k <= 60; k++)
	{
		f = 110 * k;
		if (f > 20000) break;
		a = 1.0 / k;
		if (om == 0 && (wf == 2 || wf == 3)) a = k % 2 == 1 ? (wf == 3 ? 1.0 / (k * k) : 1.0 / k) : 0.02 / k;
		if (om == 0 && wf == 4) a = k == 1 ? 1.0 : 0.0;
		r = f / fc;
		if (on) a = a / Math.sqrt(Math.pow(1 - r * r, 2) + Math.pow(r * (1.45 - 1.25 * q), 2));
		d = Math.max(-72, 20 * Math.log(a + 0.00001) / Math.log(10));
		xx = gx0 + (gx1 - gx0) * Math.log(f / 20) / Math.log(1000);
		bqLine(g, xx, gy1, xx, gy1 - (h - 40) * (d + 72) / 78, 0xFF46AA78, 3);
	}
}
inline function bqVizLfo(g, x, y, w, h, title)
{
	local sh = Math.round(bqGet("LfoShape"));
	local i = 0;
	local t = 0.0;
	local p = 0.0;
	local v = 0.0;
	bqVivo("lfo", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	BQ_PTS.clear();
	for (i = 0; i < 160; i++)
	{
		t = i / 159 * 2;
		p = t % 1.0;
		if (sh == 0) v = 1 - 4 * Math.abs(p - 0.5);
		else if (sh == 1) v = 2 * p - 1;
		else if (sh == 2) v = p < 0.5 ? 1 : -1;
		else if (sh == 3) v = [0.6, -0.3, 0.9, -0.8][Math.floor(t * 2) % 4];
		else v = 1 - 2 * p;
		BQ_PTS.push(i / 159);
		BQ_PTS.push(0.5 - 0.4 * v * Math.max(0.15, bqGet("LfoAmount")));
	}
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.grn, 2);
	bqText(g, bqFmt(bqGet("LfoRate"), "hzl") + "  ·  " + LISTS.lfoDest[Math.round(bqGet("LfoDest"))], x + w - 230, y + 7, 220, 12, false, true, BQC.yel, "right");
}
// tabela de formas (wavetable): a posição (OSC CTRL) em amarelo
inline function bqVizFrames(g, x, y, w, h, title)
{
	local pos = bqGet("OscCtrl");
	local n = 16;
	local i = 0;
	local k = 0;
	local t = 0.0;
	local ph = 0.0;
	local sel = false;
	bqRR(g, x, y, x + w, y + h, 7, BQC.viz, BQC.line);
	bqText(g, title, x + 10, y + 7, w - 20, 13, true, false, BQC.txt2, "left");
	for (i = 0; i < n; i++)
	{
		t = i / (n - 1);
		sel = Math.abs(t - pos) < 0.5 / (n - 1);
		BQ_PTS.clear();
		for (k = 0; k < 60; k++)
		{
			ph = k / 59;
			BQ_PTS.push(ph);
			BQ_PTS.push(0.5 - 0.5 * ((1 - t) * Math.sin(2 * Math.PI * ph) + t * (ph < 0.98 ? 2 * ph - 1 : -1) + 0.3 * t * Math.sin(6 * Math.PI * ph)));
		}
		bqPoly(g, BQ_PTS, x + 20 + i * (w - 300) / n, y + h - 34 - i * (h - 60) / n, 240, 28, sel ? BQC.yel : Colours.withAlpha(BQC.grn, 0.35 + 0.4 * t), sel ? 3 : 1);
	}
}
// curva de toque: LIGHT / MEDIUM / HEAVY, a escolhida mais grossa
inline function bqVizTouch(g, x, y, w, h, title)
{
	local tc = Math.round(bqGet("PianoTouch"));
	local cs = [0xFF78C8FF, BQC.grn, BQC.macro];
	local gm = [0.6, 1.0, 1.6];
	local j = 0;
	local i = 0;
	bqVizBox(g, x, y, w, h, title);
	for (j = 0; j < 3; j++)
	{
		BQ_PTS.clear();
		for (i = 0; i < 50; i++) { BQ_PTS.push(i / 49); BQ_PTS.push(1 - Math.pow(i / 49, gm[j])); }
		bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, cs[j], j == tc ? 4 : 1);
		bqText(g, LISTS.touch[j], x + w - 280 + j * 90, y + h - 28, 80, 11, true, true, cs[j], "right");
	}
	bqText(g, "forca da nota  ->  volume", x + w - 220, y + 7, 210, 11, false, true, BQC.txt3, "right");
}
// faixas do teclado de cada seção (KeyLow..KeyHigh)
inline function bqVizKeys(g, x, y, w, h, title)
{
	local secs = ["Piano", "Synth", "Organ"];
	local cs = [0xFF78C8FF, BQC.grn, BQC.macro];
	local i = 0;
	local lo = 0.0;
	local hi = 0.0;
	local kx = x + 10;
	local kw = w - 20;
	local nk = 0;
	bqRR(g, x, y, x + w, y + h, 7, BQC.viz, BQC.line);
	bqText(g, title, x + 10, y + 7, w - 20, 13, true, false, BQC.txt2, "left");
	// 88 teclas (21..108)
	bqRect(g, kx, y + h - 40, kx + kw, y + h - 10, 0xFFE6E6E6);
	for (i = 21; i <= 108; i++)
	{
		nk = i % 12;
		if (nk == 1 || nk == 3 || nk == 6 || nk == 8 || nk == 10) bqRect(g, kx + kw * (i - 21) / 88, y + h - 40, kx + kw * (i - 20.4) / 88, y + h - 24, 0xFF141414);
	}
	for (i = 0; i < 3; i++)
	{
		lo = Math.range((bqGet(secs[i] + "KeyLow") - 21) / 88, 0, 1);
		hi = Math.range((bqGet(secs[i] + "KeyHigh") - 20) / 88, 0, 1);
		bqRR(g, kx + kw * lo, y + 32 + i * 18, kx + kw * Math.max(lo + 0.01, hi), y + 46 + i * 18, 3, Colours.withAlpha(cs[i], bqGet(secs[i] + "On") > 0.5 ? 0.85 : 0.25), 0);
		bqText(g, ["PIANO", "SYNTH", "ORGAO"][i], kx + kw * lo + 6, y + 33 + i * 18, 120, 11, true, false, 0xFF000000, "left");
	}
}
// EQ do AMP da cadeia: graves, médios (na frequência) e agudos
inline function bqVizEq(g, x, y, w, h, title, pre)
{
	local b = bqGet(pre + "Bass");
	local m = bqGet(pre + "Mid");
	local mf = bqGet(pre + "MidFreq");
	local t = bqGet(pre + "Treble");
	local i = 0;
	local f = 0.0;
	local d = 0.0;
	bqVivo("eq", x, y, w, h, title, pre);
	bqVizBox(g, x, y, w, h, title);
	BQ_PTS.clear();
	for (i = 0; i < 100; i++)
	{
		f = 20 * Math.pow(1000, i / 99);
		d = b / (1 + Math.pow(f / 200, 2)) + t / (1 + Math.pow(4000 / f, 2)) + m * Math.exp(-Math.pow(Math.log(f / mf) / 0.7, 2));
		BQ_PTS.push(i / 99);
		BQ_PTS.push(Math.range(0.5 - d / 36, 0, 1));
	}
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, bqGet(pre + "AmpOn") > 0.5 ? BQC.grn : BQC.txt3, 2);
	bqText(g, "+18 dB", x + 14, y + 32, 60, 11, false, true, BQC.txt3, "left");
	bqText(g, "-18 dB", x + 14, y + h - 26, 60, 11, false, true, BQC.txt3, "left");
}
// nível de cada seção e osciloscópio: precisa do nó 0.35.0 (cinza no anterior)
inline function bqVizLive(g, x, y, w, h, title)
{
	local i = 0;
	bqVivo("nivel", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	if (VIVO.novo) { vivoNivel(g, x, y, w, h); return; }
	for (i = 0; i < 4; i++)
	{
		bqRect(g, x + 30 + i * (w - 40) / 4, y + 40, x + 56 + i * (w - 40) / 4, y + h - 30, 0xFF141818);
		bqText(g, ["PIANO", "SYNTH", "ORGAO", "MASTER"][i], x + 30 + i * (w - 40) / 4, y + 25, 80, 11, true, false, BQC.txt3, "left");
	}
	bqGrey(g, x, y, x + w, y + h, "EM DESENVOLVIMENTO");
}

// ---------- páginas do SYNTH ----------
const var BQ_MOTOR_NOTES = ["subtrativo classico", "tabelas de onda", "FM simples", "vozes do DX7 (6 op.)", "fase, estilo CZ",
	"harmonicos", "graos de som", "corda, arco, sopro", "4 op., estilo TX81Z", "anel e AM", "Juno-106", "PPG Wave", "Prophet VS",
	"Roland D-50", "Casio VZ", "Solina, cordas", "vozes, vogais", "banco de filtros", "osciladores acoplados", "ruido afinado", "ressintese", "VCO + sub, estilo SH-101", "fase variavel, estilo MOD-7"];
inline function bqMotors()
{
	local a = [];
	local i = 0;
	for (i = 0; i < LISTS.osc.length; i++) a.push([LISTS.osc[i].replace("2OP", "2 OP").replace("8OP", "8 OP").replace("4OP", "4 OP"), i < BQ_MOTOR_NOTES.length ? BQ_MOTOR_NOTES[i] : ""]);
	return a;
}
inline function bqSynInst()
{
	local ci = synDetect();
	return SYN_INST[ci].n + (synHybrid(LAYER.syn) ? "*" : "");
}
// macros do Stage desta página: os ajustes da página com tier MACRO
inline function bqMacros(lists)
{
	local m = [];
	for (l in lists)
		for (it in l)
			if (it[0] != "" && bqHas(it[0]) && bqTier(it[0]) == 0 && m.length < 8) m.push([it[1], "macro"]);
	return m;
}
inline function bqSynthHead(g, text)
{
	bqHeader(g, ["A", "B", "C", "D"], LAYER.syn, "syn", bqSynInst(), text);
}

const var BQI_FILT = [["FilterOn", "LIGA", "b"], ["FilterType", "TIPO", "L:filter"], ["Cutoff", "CORTE", "hz"], ["Resonance", "RESSONANCIA", "pct"],
	["FilterEnv", "ENV AMT", "pct"], ["FilterDrive", "DRIVE", "pct"], ["KeyTrack", "TECLADO", "pct"], ["VelFilter", "FORCA NO FILTRO", "pct"],
	["HpCutoff", "PASSA-ALTAS", "hz"], ["HpRes", "RES. P-ALTAS", "pct"]];
const var BQI_ENV = [["Attack", "ATTACK", "tm"], ["Decay", "DECAY", "tm"], ["Sustain", "SUSTAIN", "pct"], ["Release", "RELEASE", "tm"], ["VelAmp", "FORCA NO VOLUME", "pct"]];
const var BQI_FENV = [["FEnvOn", "ENV PROPRIO", "b"], ["FEnvAttack", "ATTACK", "tm"], ["FEnvDecay", "DECAY", "tm"], ["FEnvSustain", "SUSTAIN", "pct"],
	["FEnvRelease", "RELEASE", "tm"], ["FEnvInvertOn", "INVERTIDO", "b"]];
const var BQI_VOZ = [["VoiceMode", "MODO DE VOZ", "L:voice"], ["Unison", "UNISON", "L:unison"], ["UniDetune", "DETUNE", "cents"], ["Glide", "GLIDE", "tm"],
	["GlideMode", "GLIDE SO LIGADO", "b"], ["NotePrioMode", "PRIORIDADE", "L:prio"]];
// o mesmo, com a TOLERANCIA DAS VOZES (cada placa de voz com a sua diferença), quando existe
const var BQI_VOZ_T = [["VoiceMode", "MODO DE VOZ", "L:voice"], ["Unison", "UNISON", "L:unison"], ["UniDetune", "DETUNE", "cents"], ["Glide", "GLIDE", "tm"],
	["GlideMode", "GLIDE SO LIGADO", "b"], ["NotePrioMode", "PRIORIDADE", "L:prio"], ["SynthVoiceTolerance", "TOLERANCIA VOZES", "pct"]];
const var BQI_OSC2 = [["Osc2Level", "OSC 2 NIVEL", "pct"], ["Osc2Waveform", "OSC 2 FORMA", "L:osc2"], ["Osc2Pitch", "OSC 2 SEMITONS", "semi"],
	["Osc2Detune", "OSC 2 FINO", "cent"], ["SubLevel", "SUB OSC", "pct"], ["NoiseLevel", "RUIDO", "pct"]];
// FIDELIDADE MOOG (0.57.0): 3º oscilador (só no ANALOG), inclinação da escada e OVERLOAD
const var BQI_MOOG = [["Osc3Level", "OSC 3 NIVEL", "pct"], ["Osc3Waveform", "OSC 3 FORMA", "L:osc3"], ["Osc3Pitch", "OSC 3 SEMITONS", "semi"],
	["Osc3Detune", "OSC 3 FINO", "cent"], ["LadderSlopeMode", "ESCADA", "L:slope"], ["FilterOverload", "OVERLOAD", "pct"]];
// VCO SUB (motor 21, estilo SH-101): serra, pulso e sub da mesma fase, cada um com volume
const var BQI_VCO = [["VcoSawLevel", "SERRA", "pct"], ["VcoPulseLevel", "PULSO", "pct"], ["SubLevel", "SUB OSC", "pct"],
	["NoiseLevel", "RUIDO", "pct"], ["EnvOscCtrl", "ENV NO PULSO", "pctb"], ["EnvLfoTrigOn", "LFO DISPARA ENV", "b"]];
const var BQI_RING = [["RingDepth", "ANEL", "pct"], ["RingSpeed", "VELOCIDADE", "hz"], ["RingEnv", "ENV NO ANEL", "pctb"]];

// roteamento dos filtros (o motor ainda tem um filtro só): desenho cinza
inline function bqRouting(g, x, y, w, h)
{
	local i = 0;
	local by = 0;
	bqRR(g, x, y, x + w, y + h, 7, BQC.panel, BQC.line);
	bqText(g, "ROTEAMENTO", x + 28, y + 8, 200, 15, true, false, BQC.acc, "left");
	bqText(g, "v", x + 10, y + 8, 14, 13, true, false, BQC.txt3, "left");
	bqLine(g, x + 8, y + 32, x + w - 8, y + 32, BQC.line, 1);
	for (i = 0; i < 3; i++)
	{
		bqRR(g, x + 14 + i * 100, y + 42, x + 106 + i * 100, y + 66, 4, i == 1 ? BQC.red : 0xFF0A0A0A, BQC.line);
		bqText(g, ["SERIE", "PARALELO", "POR OSC"][i], x + 14 + i * 100, y + 47, 92, 12, true, false, BQC.txt, "centred");
	}
	for (i = 0; i < 2; i++)
	{
		by = y + 86 + i * 36;
		bqRR(g, x + 14, by, x + 84, by + 26, 4, 0xFF28282C, 0);
		bqText(g, "OSC " + (i + 1), x + 14, by + 6, 70, 12, true, false, BQC.txt, "centred");
		bqLine(g, x + 84, by + 13, x + 120, by + 13, BQC.txt2, 2);
		bqRR(g, x + 120, by, x + 210, by + 26, 4, 0xFF461E1E, 0);
		bqText(g, "FILTRO " + (i + 1), x + 120, by + 6, 90, 12, true, false, BQC.txt, "centred");
		bqLine(g, x + 210, by + 13, x + 240, by + 13, BQC.txt2, 2);
	}
	bqLine(g, x + 240, y + 99, x + 240, y + 135, BQC.txt2, 2);
	bqRR(g, x + 248, y + 104, x + 310, y + 130, 4, 0xFF28282C, 0);
	bqText(g, "MIX", x + 248, y + 110, 62, 12, true, false, BQC.txt, "centred");
	bqGrey(g, x, y, x + w, y + h, "EM DESENVOLVIMENTO");
}
// caixa de texto (ajuda / modo palco)
inline function bqNote(g, x, y, w, h, lines)
{
	local i = 0;
	bqRR(g, x, y, x + w, y + h, 7, 0xFF141416, BQC.line);
	for (i = 0; i < lines.length; i++) bqText(g, lines[i], x + 14, y + 10 + i * 20, w - 28, i == 0 ? 14 : 13, i == 0, false, i == 0 ? BQC.txt2 : BQC.txt3, "left");
}

const var BQ_FEET = ["16'", "5 1/3'", "8'", "4'", "2 2/3'", "2'", "1 3/5'", "1 1/3'", "1'"];
inline function bqDrawbars(g, x, y, w, h, farf)
{
	local i = 0;
	local cx = 0;
	local v = 0.0;
	local hy = 0;
	local step = (w - 20) / 9;
	local col = 0;
	local on = false;
	local cols = [0xFFF0F0EB, 0xFFF0F0EB, 0xFF282828, 0xFF282828, 0xFFDC7828, 0xFFDC7828, 0xFFF0F0EB, 0xFF282828, 0xFFDC7828];
	local top = 0;
	local sl = h - 104;
	bqRR(g, x, y, x + w, y + h, 7, BQC.panel, BQC.line);
	bqText(g, farf ? "REGISTROS (ABAS)" : "DRAWBARS", x + 28, y + 8, 300, 15, true, false, BQC.acc, "left");
	bqText(g, farf ? "aba ligada = drawbar no 8" : "arraste para cima / baixo", x + w - 260, y + 9, 250, 12, false, false, BQC.txt3, "right");
	bqLine(g, x + 8, y + 32, x + w - 8, y + 32, BQC.line, 1);
	for (i = 0; i < 9; i++)
	{
		cx = x + 10 + step * i + step / 2;
		v = bqGet("Drawbar" + (i + 1));
		bqSeen("Drawbar" + (i + 1), (farf ? "ABA " : "DRAWBAR ") + BQ_FEET[i], "int");
		if (farf)
		{
			on = v >= 4;
			top = (on ? y + 46 : y + 54) + (sl - 64) / 2;
			bqRR(g, cx - 22, top, cx + 22, top + 64, 5, cols[i], 0xFF969696);
			bqRect(g, cx - 22, top + (on ? 50 : 0), cx + 22, top + (on ? 64 : 14), Colours.mix(cols[i], 0xFF000000, 0.3));
			bqText(g, BQ_FEET[i], cx - 30, y + h - 44, 60, 14, true, false, BQC.txt, "centred");
			bqText(g, on ? "LIGADA" : "desl", cx - 30, y + h - 26, 60, 12, false, false, on ? BQC.txt2 : BQC.txt3, "centred");
			bqHit(cx - 24, y + 40, cx + 24, y + h - 8, "aba", "Drawbar" + (i + 1), 0);
		}
		else
		{
			bqRR(g, cx - 6, y + 44, cx + 6, y + 56 + sl, 3, BQC.box, BQC.boxl);
			hy = y + 44 + sl * v / 8;
			col = i < 2 ? 0xFF824B23 : (i == 4 || i == 6 || i == 7 ? 0xFF191919 : 0xFFF0F0F0);
			bqRR(g, cx - 17, hy - 2, cx + 17, hy + 12, 3, col, 0xFFA0A0A0);
			if ("Drawbar" + (i + 1) == BQ.sel.p) bqRR(g, cx - 24, y + 38, cx + 24, y + h - 6, 5, 0, 0xFFFFFFFF);
			bqText(g, fmtNum(Math.round(v), 0), cx - 20, y + h - 42, 40, 13, true, true, BQC.txt2, "centred");
			bqText(g, BQ_FEET[i], cx - 30, y + h - 24, 60, 14, true, false, BQC.txt, "centred");
			bqHit(cx - 24, y + 38, cx + 24, y + h - 6, "k", "Drawbar" + (i + 1), "int");
		}
	}
}
// blocos com desenho próprio (o plano chama pelo nome)
inline function bqCustom(g, kind, title, x, y, w, h)
{
	local i = 0;
	local k = 0;
	local fx = 0;
	local fw = 0;
	if (kind == "route") bqRouting(g, x, y, w, h);
	else if (kind == "draw") bqDrawbars(g, x, y, w, h, false);
	else if (kind == "farf") bqDrawbars(g, x, y, w, h, true);
	else if (kind == "orgnote")
		bqNote(g, x, y, w, h, ["Como fica cada modelo:", "- B3: 9 drawbars, percussao, roda de tons, clique",
			"- VOX: drawbars no estilo do Continental", "- FARFISA: abas liga/desliga (aba = drawbar no 8)", "- PIPE 1 e 2: registros de tubos"]);
	else if (kind == "extras")
	{
		bqBlock(g, x, y, "EXTRAS: ANEL (CS-80)", [], 0, {collapsed: true, w: w, note: "ABRIR", key: "ring"});
		bqBlock(g, x, y + 44, "LFO, VIBRATO, MORPH, ARPEJO", [], 0, {collapsed: true, w: w, note: "ABRIR", key: "go3"});
		bqRR(g, x, y + 88, x + w, y + h, 7, 0xFF141416, BQC.line);
		bqText(g, "MODO PALCO: graficos param", x + 14, y + 98, w - 140, 14, true, false, BQC.txt2, "left");
		bqRR(g, x + w - 114, y + 96, x + w - 10, y + 122, 4, BQ.palco ? BQC.red : 0xFF0A0A0A, BQC.line);
		bqText(g, BQ.palco ? "LIGADO" : "DESLIGADO", x + w - 114, y + 102, 104, 12, true, false, BQC.txt, "centred");
		bqHit(x + w - 114, y + 96, x + w - 10, y + 122, "palco", 0, 0);
		bqTextFit(g, "O programa mostra * quando muda; SALVAR NO PROGRAMA grava.", x + 14, y + 130, w - 28, 38, 13, false, BQC.txt3, "topLeft", 2);
	}
	else if (kind == "waves")
	{
		bqRR(g, x, y, x + w, y + h, 7, BQC.panel, BQC.line);
		bqText(g, title, x + 28, y + 8, w - 40, 15, true, false, BQC.acc, "left");
		bqLine(g, x + 8, y + 32, x + w - 8, y + 32, BQC.line, 1);
		fw = (w - 28) / 8 - 8;
		for (i = 0; i < 8; i++)
		{
			fx = x + 14 + i * (w - 28) / 8;
			bqRR(g, fx, y + 44, fx + fw, y + 110, 4, i == 3 ? 0xFF46161A : 0xFF0C0C0C, BQC.line);
			BQ_PTS.clear();
			for (k = 0; k < 40; k++) { BQ_PTS.push(k / 39); BQ_PTS.push(0.5 - 0.45 * ((1 - i / 7) * Math.sin(2 * Math.PI * k / 39) + i / 7 * (2 * k / 39 - 1))); }
			bqPoly(g, BQ_PTS, fx + 6, y + 50, fw - 12, 54, BQC.grn, 2);
		}
		bqTextFit(g, "Desenhar, importar .wav e misturar formas. Hoje as tabelas vem prontas da pasta.", x + 14, y + 122, w - 28, 36, 13, false, BQC.txt3, "topLeft", 2);
		bqGrey(g, x, y, x + w, y + h, "EM DESENVOLVIMENTO");
	}
}

// ---------- arrumação automática dos blocos ----------
// Cada página dá a lista dos blocos dela: [título, itens, opções, "", 0] ou, nos desenhos
// próprios, [título, [], {}, nome (bqCustom), largura mínima]. O plano põe os blocos em fileiras
// conforme a largura da janela, com a maior célula que cabe na altura, e reparte a sobra.
inline function bqPlanTry(bl, mw, mc)
{
	local rows = [];
	for (b in bl)
	{
		local n = b[1].length;
		local c = n;
		local lin = 1;
		local w = b[4];
		local r = -1;
		local i = 0;
		local maxc = Math.floor((mw - 20) / mc);
		if (b[3] == "")
		{
			if (n > maxc) { lin = Math.ceil(n / maxc); c = Math.ceil(n / lin); }
			w = c * mc + 20;
		}
		else c = 0;
		for (i = 0; i < rows.length; i++)
			if (r < 0 && rows[i].lin == lin && rows[i].w + 10 + w <= mw) r = i;
		if (r < 0)
		{
			rows.push({w: w, c: c, fix: c > 0 ? 20 : w, nx: c > 0 ? 0 : 1, lin: lin, b: [[b, c]]});
		}
		else
		{
			rows[r].w = rows[r].w + 10 + w;
			rows[r].c = rows[r].c + c;
			rows[r].fix = rows[r].fix + 10 + (c > 0 ? 20 : w);
			rows[r].nx = rows[r].nx + (c > 0 ? 0 : 1);
			rows[r].b.push([b, c]);
		}
	}
	return rows;
}
// avail = altura livre para os visores e os blocos; vzMin / vzMax = altura dos visores
inline function bqPlan(bl, x0, x1, avail, vzMin, vzMax)
{
	local mw = x1 - x0;
	local rows = [];
	local h = 0;
	local lines = 0;
	local done = false;
	for (mc in [136, 128, 120, 112, 104, 96, 88])
	{
		if (!done)
		{
			rows = bqPlanTry(bl, mw, mc);
			h = 0;
			lines = 0;
			for (r in rows) { h += 54 + r.lin * BQ_CH; lines += r.lin; }
			done = h + vzMin <= avail;
		}
	}
	BQG.vz = Math.range(avail - h, vzMin, vzMax);
	BQG.ch = BQ_CH + Math.range(Math.floor((avail - h - BQG.vz) / Math.max(1, lines)), 0, 40);
	BQG.oy = Math.floor((BQG.ch - BQ_CH) / 2);
	return {rows: rows, x0: x0, mw: mw};
}
// desenha o plano a partir de y0 e devolve onde acabou
inline function bqPlanDraw(g, plan, y0)
{
	local y = y0;
	for (r in plan.rows)
	{
		local x = plan.x0;
		local h = 44 + r.lin * BQG.ch;
		local cw = r.c > 0 ? Math.min(r.nx > 0 ? 136 : 176, Math.floor((plan.mw - r.fix) / r.c)) : 0;
		local extra = plan.mw - r.fix - cw * r.c;
		local j = 0;
		for (j = 0; j < r.b.length; j++)
		{
			local e = r.b[j];
			local b = e[0];
			local o = b[2];
			local w = 0;
			if (e[1] > 0)
			{
				BQG.cw = cw;
				w = e[1] * cw + 20;
				// a sobra é repartida: a fileira vai sempre até a borda, com os knobs no meio de cada bloco
				if (r.nx == 0) w += j == r.b.length - 1 ? extra - Math.floor(extra / r.b.length) * j : Math.floor(extra / r.b.length);
				o.w = w;
				bqBlock(g, x, y, b[0], b[1], e[1], o);
			}
			else
			{
				w = b[4] + Math.floor(extra / r.nx);
				bqCustom(g, b[3], b[0], x, y, w, h);
			}
			x += w + 10;
		}
		y += h + 10;
	}
	return y;
}

// WAVETABLE (e PPG, VETOR): tabela, posição, movimento
inline function bqPageWave(g)
{
	local om = Math.round(bqGet("OscMode"));
	local x0 = BQ_X0;
	local y = BQ_TOP;
	local vw = Math.floor((BQG.x1 - x0) * 0.26);
	local plan = {};
	local osc = [["OscMode", "MOTOR", "L:osc"], ["Wavetable", "TABELA", "WT"], ["OscCtrl", "POSICAO", "pct"], ["OscEnvAmount", "ENV NA POSICAO", "pct"],
		["Pitch", "AFINACAO", "semi"], ["FineTune", "AFINACAO FINA", "cent"], ["NoiseLevel", "RUIDO", "pct"]];
	local lfo = [["LfoDest", "LFO 1 DESTINO", "L:lfoDest"], ["LfoRate", "RATE", "hzl"], ["LfoAmount", "AMOUNT", "pct"]];
	local prop = [["", "INTERPOL.", "T:", "CUBICA"], ["", "SUAVIZAR", "pct", "30 %"], ["", "UNISON", "T:", "3 vozes"], ["", "DETUNE", "pct", "15 cent"], ["", "ESTEREO", "pct", "80 %"]];
	local flt = [BQI_FILT[0], BQI_FILT[1], BQI_FILT[2], BQI_FILT[3], BQI_FILT[4], BQI_FILT[5]];
	local env = [BQI_ENV[0], BQI_ENV[1], BQI_ENV[2], BQI_ENV[3]];
	if (om != 1) osc[1] = ["Waveform", "VARIACAO", "W"];
	bqSynthHead(g, "Motor " + LISTS.osc[om] + ": tabelas da pasta Wavetables. OSC CTRL vira POSICAO na tabela; o LFO 1 em OSC CTRL passeia por ela.");
	plan = bqPlan([["OSCILADOR WAVETABLE", osc, {}, "", 0], ["MOVIMENTO NA TABELA", lfo, {}, "", 0], ["QUALIDADE E UNISON", prop, {kind: "prop"}, "", 0],
		["EDITOR DE FORMAS", [], {}, "waves", 420], ["FILTRO", flt, {}, "", 0], ["ENVELOPE DO VOLUME", env, {}, "", 0]], x0, BQG.x1, bqAvail(0), 150, 420);
	bqVizFrames(g, x0, y, BQG.x1 - x0 - 2 * vw - 20, BQG.vz, "TABELA: 16 FORMAS (posicao em amarelo)");
	bqVizWave(g, BQG.x1 - 2 * vw - 10, y, vw, BQG.vz, "FORMA NA POSICAO");
	bqVizSpec(g, BQG.x1 - vw, y, vw, BQG.vz, "ESPECTRO (calculado)");
	bqPlanDraw(g, plan, y + BQG.vz + 10);
	bqTierPanel(g, "MACROS DO STAGE · SYNTH " + LAYER_ABC[LAYER.syn] + " (" + bqMacros([osc, lfo, flt, env]).length + "/8)", bqMacros([osc, lfo, flt, env]), bqCount([osc, lfo, flt, env]));
}

// FM 4 OP: os 8 algoritmos (TABELA % 8), jogo de formas (TABELA / 8), ajuste por operador
const var BQ_ALG4 = [[[2, 4, 8, 0], 1], [[2, 12, 0, 0], 1], [[10, 4, 0, 0], 1], [[6, 0, 8, 0], 1],
	[[2, 0, 8, 0], 5], [[8, 8, 8, 0], 7], [[0, 0, 8, 0], 7], [[0, 0, 0, 0], 15]];
const var BQ_WAVESET = [[0, 0, 0, 0], [0, 1, 1, 1], [0, 2, 2, 0], [1, 0, 0, 4], [4, 4, 0, 0], [2, 6, 0, 3], [6, 0, 5, 7], [7, 3, 1, 2]];
const var BQ_TXW = ["SENO", "MEIO", "+SENO", "+QUAD", "2X", "2X Q", "|2X|", "|2XQ|"];
inline function bqMiniAlg(g, x, y, w, h, a, selected)
{
	local mods = BQ_ALG4[a][0];
	local outs = BQ_ALG4[a][1];
	local lvl = [-1, -1, -1, -1];
	local k = 0;
	local j = 0;
	local n = 0;
	local L = 0;
	local ml = 0;
	local ks = [];
	local px = [0, 0, 0, 0];
	local py = [0, 0, 0, 0];
	for (k = 0; k < 4; k++) if (outs & (1 << k)) lvl[k] = 0;
	for (n = 0; n < 4; n++)
		for (k = 0; k < 4; k++)
			for (j = 0; j < 4; j++)
				if ((mods[k] & (1 << j)) && lvl[k] >= 0 && lvl[k] + 1 > lvl[j]) lvl[j] = lvl[k] + 1;
	for (k = 0; k < 4; k++) { if (lvl[k] < 0) lvl[k] = 0; ml = Math.max(ml, lvl[k]); }
	bqRR(g, x, y, x + w, y + h, 5, selected ? 0xFF46161A : 0xFF0E0E0E, selected ? BQC.red : BQC.line);
	if (selected) bqRR(g, x + 1, y + 1, x + w - 1, y + h - 1, 5, 0, BQC.red);
	bqText(g, fmtNum(a + 1, 0), x + 6, y + 4, 20, 12, true, true, selected ? BQC.txt : BQC.txt3, "left");
	for (L = 0; L <= ml; L++)
	{
		ks = [];
		for (k = 0; k < 4; k++) if (lvl[k] == L) ks.push(k);
		for (j = 0; j < ks.length; j++)
		{
			px[ks[j]] = x + w / 2 + (j - (ks.length - 1) / 2) * 26;
			py[ks[j]] = ml > 0 ? y + h - 14 - L * ((h - 26) / ml) : y + h / 2 + 4;
		}
	}
	for (k = 0; k < 4; k++)
		for (j = 0; j < 4; j++)
			if (mods[k] & (1 << j)) bqLine(g, px[j], py[j], px[k], py[k], BQC.txt2, 2);
	for (k = 0; k < 4; k++)
	{
		bqRect(g, px[k] - 9, py[k] - 7, px[k] + 9, py[k] + 7, (outs & (1 << k)) ? BQC.red : 0xFF3C3C42);
		bqText(g, fmtNum(k + 1, 0), px[k] - 9, py[k] - 6, 18, 10, true, false, BQC.txt, "centred");
	}
	bqArc(g, px[3] + 10, py[3] - 10, 6, 0.33, 1.0, BQC.macro, 2);
	bqHit(x, y, x + w, y + h, "alg", a, 0);
}
// knob pequeno da tabela de operadores
inline function bqMiniKnob(g, cx, ry, p, u, grey, txt)
{
	local v = 0.0;
	local f = 0.0;
	if (grey)
	{
		bqArc(g, cx, ry + 18, 14, 0.0, 1.0, 0xFF2C2C30, 3);
		bqText(g, txt, cx - 40, ry + 36, 80, 11, true, true, 0xFF5A5A60, "centred");
		return;
	}
	v = bqGet(p);
	f = Math.range(bqFrac(p, u, v), 0.0, 1.0);
	if (p == BQ.sel.p) bqRR(g, cx - 34, ry + 1, cx + 34, ry + 53, 4, 0, 0xFFFFFFFF);
	bqArc(g, cx, ry + 18, 14, 0.0, 1.0, 0xFF404046, 3);
	if (f > 0.002) bqArc(g, cx, ry + 18, 14, 0.0, f, BQC.red, 3);
	bqText(g, bqFmt(v, u), cx - 40, ry + 37, 80, 11, true, true, BQC.txt2, "centred");
	bqHit(cx - 34, ry, cx + 34, ry + 54, "k", p, u);
	bqSeen(p, isDefined(BQ.lab[p]) ? BQ.lab[p] : p, u);
}
// FM 4 OP: envelope de cada operador (cor = saída / modulador) desenhado dos ajustes
inline function bqVizFm4(g, x, y, w, h, alg, ws)
{
	local i = 0;
	local op = 0;
	local e = [];
	local ok = bqHas("Fm4Op1Level");
	local cs = [BQC.grn, 0xFF78C8FF, BQC.macro, BQC.acc];
	bqVizBox(g, x, y, w, h, "ENVELOPE E NIVEL DE CADA OPERADOR (algoritmo " + fmtNum(alg + 1, 0) + ", formas W" + fmtNum(ws + 1, 0) + ")");
	if (!ok) { bqText(g, "precisa da kv_nord.dll 0.23.0 ou mais nova", x + 20, y + 60, 600, 14, false, false, BQC.txt3, "left"); return; }
	for (i = 0; i < 4; i++)
	{
		op = i + 1;
		e = [bqGet("Fm4Op" + op + "Attack"), bqGet("Fm4Op" + op + "Decay"), bqGet("Fm4Op" + op + "Sustain")];
		if (e[0] <= 0 && e[1] <= 0) e = [0.0, 0.0, 1.0];
		bqEnvPts(Math.min(3, e[0]), Math.min(6, e[1]), e[2], 0.0, Math.max(0.05, bqGet("Fm4Op" + op + "Level")), 0);
		bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, cs[i], (BQ_ALG4[alg][1] & (1 << i)) ? 3 : 1.5);
		bqText(g, "OP" + op + ((BQ_ALG4[alg][1] & (1 << i)) ? " saida" : " modula"), x + w - 410 + i * 100, y + 8, 98, 12, true, true, cs[i], "left");
	}
}
inline function bqPageFm4(g)
{
	local x0 = BQ_X0;
	local y = BQ_TOP;
	local tb = Math.round(bqGet("Wavetable"));
	local alg = tb % 8;
	local ws = Math.floor(tb / 8) % 8;
	local r = [];
	local ax = 0;
	local aw = 0;
	local ah = 0;
	local mw = 0;
	local mh = 0;
	local a = 0;
	local ow = BQG.x1 - x0;
	local oh = 424;
	local tx = x0 + 14;
	local ty = 0;
	local lead = 150;
	local cw = 0;
	local i = 0;
	local j = 0;
	local ry = 0;
	local cx = 0;
	local op = 0;
	local cols = ["NIVEL", "RAZAO", "DETUNE", "FORMA", "FB", "ATTACK", "DECAY", "SUSTAIN", "RELEASE", "TECLADO", "FORCA"];
	local hoje = [["OscMode", "MOTOR", "L:osc"], ["Waveform", "VARIACAO (RAZOES)", "W"], ["Wavetable", "JOGO DE FORMAS", "FMSET"],
		["OscCtrl", "QUANTO MODULA", "pct"], ["Pitch", "AFINACAO", "semi"], ["OscEnvAmount", "ENV NA MODULACAO", "pct"]];
	local flt = [BQI_FILT[0], BQI_FILT[1], BQI_FILT[2], BQI_FILT[3]];
	local env = [BQI_ENV[0], BQI_ENV[1], BQI_ENV[2], BQI_ENV[3]];
	local ops = [];
	local e = [];
	local ex0 = 0;
	local ex1 = 0;
	local okOp = bqHas("Fm4Op1Level");
	bqSynthHead(g, "FM 4 OP, estilo TX81Z (4 operadores). O FM-X 8 OP e outro motor: vozes do DX7 com 6 operadores.");
	BQG.ch = BQ_CH;
	BQG.vz = Math.range(bqAvail(0) - 236 - 10 - oh - 10 - 202, 140, 420);
	BQG.cw = Math.range(Math.floor((ow * 0.52 - 20) / 6), 100, 150);
	bqVizFm4(g, x0, y, BQG.x1 - x0, BQG.vz, alg, ws);
	y += BQG.vz + 10;
	r = bqBlock(g, x0, y, "O QUE O MOTOR TEM HOJE", hoje, 0, {note: "EXISTE"});
	ah = r[1] + 44;
	ax = x0 + r[0] + 10;
	aw = BQG.x1 - ax;
	bqRR(g, ax, y, ax + aw, y + ah, 7, BQC.panel, BQC.line);
	bqText(g, "ALGORITMO (os 8 do motor: clique para escolher)", ax + 28, y + 8, aw - 40, 15, true, false, BQC.acc, "left");
	bqLine(g, ax + 8, y + 32, ax + aw - 8, y + 32, BQC.line, 1);
	mw = (aw - 20 - 30) / 4;
	mh = (ah - 50) / 2;
	for (a = 0; a < 8; a++) bqMiniAlg(g, ax + 10 + (a % 4) * (mw + 10), y + 40 + Math.floor(a / 4) * (mh + 6), mw, mh, a, a == alg);
	bqBlock(g, x0, y + r[1] + 10, "ANTI-SERRILHADO", [], 0, {collapsed: true, w: r[0]});
	if (bqHas("Fm4AntiAlias"))
	{
		bqRR(g, x0 + r[0] - 110, y + r[1] + 14, x0 + r[0] - 10, y + r[1] + 38, 4, bqGet("Fm4AntiAlias") > 0.5 ? BQC.red : 0xFF0A0A0A, BQC.line);
		bqText(g, bqGet("Fm4AntiAlias") > 0.5 ? "LIGADO" : "DESLIGADO", x0 + r[0] - 110, y + r[1] + 20, 100, 12, true, false, BQC.txt, "centred");
		bqHit(x0 + r[0] - 110, y + r[1] + 14, x0 + r[0] - 10, y + r[1] + 38, "b", "Fm4AntiAlias", "ANTI-SERRILHADO");
	}
	y += ah + 10;
	// operadores
	bqRR(g, x0, y, x0 + ow, y + oh, 7, BQC.panel, BQC.line);
	bqText(g, "AJUSTE POR OPERADOR", x0 + 28, y + 8, 300, 15, true, false, BQC.acc, "left");
	bqText(g, "Clique no nome do operador para ver o envelope dele. RAZAO 0 = a da VARIACAO.", x0 + 240, y + 9, 900, 13, false, false, BQC.txt3, "left");
	bqLine(g, x0 + 8, y + 32, x0 + ow - 8, y + 32, BQC.line, 1);
	ty = y + 40;
	cw = (x0 + ow - 14 - tx - lead) / cols.length;
	for (j = 0; j < cols.length; j++) bqText(g, cols[j], tx + lead + cw * j, ty, cw, 13, true, false, j == 2 || j > 7 ? 0xFF5A5A60 : BQC.txt3, "centred");
	ry = ty + 22;
	for (i = 0; i < 4; i++)
	{
		op = i + 1;
		bqRR(g, tx, ry, x0 + ow - 14, ry + 54, 5, BQ.op == op ? 0xFF28161A : 0xFF0C0C0C, BQ.op == op ? 0xFFFFFFFF : BQC.line);
		bqText(g, "OP" + op, tx + 12, ry + 18, 50, 16, true, false, (BQ_ALG4[alg][1] & (1 << i)) ? BQC.acc : BQC.txt, "left");
		bqHit(tx, ry, tx + 62, ry + 54, "oprow", op, 0);
		for (j = 0; j < 2; j++)
		{
			bqRR(g, tx + 64 + j * 36, ry + 15, tx + 92 + j * 36, ry + 39, 4, 0xFF1E1E22, BQC.line);
			bqText(g, j == 0 ? "M" : "S", tx + 64 + j * 36, ry + 20, 28, 13, true, false, 0xFF5A5A60, "centred");
		}
		if (okOp) { BQ.lab["Fm4Op" + op + "Level"] = "OP" + op + " NIVEL"; BQ.lab["Fm4Op" + op + "Ratio"] = "OP" + op + " RAZAO"; BQ.lab["Fm4Op" + op + "Attack"] = "OP" + op + " ATTACK"; BQ.lab["Fm4Op" + op + "Decay"] = "OP" + op + " DECAY"; BQ.lab["Fm4Op" + op + "Sustain"] = "OP" + op + " SUSTAIN"; }
		cx = tx + lead + cw / 2;
		bqMiniKnob(g, cx, ry, "Fm4Op" + op + "Level", "pct", !okOp, "-");
		bqMiniKnob(g, cx + cw, ry, "Fm4Op" + op + "Ratio", "x", !okOp, "-");
		bqMiniKnob(g, cx + 2 * cw, ry, "", "", true, "+0");
		bqText(g, BQ_TXW[BQ_WAVESET[ws][i]], cx + 3 * cw - 40, ry + 19, 80, 12, true, true, BQC.txt2, "centred");
		if (op == 4) { BQ.lab["Fm4Feedback"] = "OP4 REALIMENTACAO"; bqMiniKnob(g, cx + 4 * cw, ry, "Fm4Feedback", "fb", !okOp, "-"); }
		else bqText(g, "-", cx + 4 * cw - 20, ry + 18, 40, 13, true, true, 0xFF5A5A60, "centred");
		bqMiniKnob(g, cx + 5 * cw, ry, "Fm4Op" + op + "Attack", "tm", !okOp, "-");
		bqMiniKnob(g, cx + 6 * cw, ry, "Fm4Op" + op + "Decay", "tm0", !okOp, "-");
		bqMiniKnob(g, cx + 7 * cw, ry, "Fm4Op" + op + "Sustain", "pct", !okOp, "-");
		bqMiniKnob(g, cx + 8 * cw, ry, "", "", true, "-");
		bqMiniKnob(g, cx + 9 * cw, ry, "", "", true, "-");
		bqMiniKnob(g, cx + 10 * cw, ry, "", "", true, "-");
		ry += 60;
		if (BQ.op == op)
		{
			// envelope do operador escolhido (attack, decay até o sustain)
			ex0 = tx + lead;
			ex1 = x0 + ow - 14;
			bqRR(g, tx, ry - 4, ex1, ry + 92, 5, BQC.viz, BQC.line);
			bqText(g, "ENVELOPE OP" + op, tx + 12, ry + 4, 130, 13, true, false, BQC.txt2, "left");
			bqText(g, okOp ? "attack / decay / sust." : "precisa da dll", tx + 12, ry + 24, 140, 12, false, false, BQC.txt3, "left");
			if (okOp)
			{
				e = [bqGet("Fm4Op" + op + "Attack"), bqGet("Fm4Op" + op + "Decay"), bqGet("Fm4Op" + op + "Sustain")];
				if (e[0] <= 0 && e[1] <= 0) e = [0.0, 0.0, 1.0];
				bqEnvPts(Math.min(3, e[0]), Math.min(6, e[1]), e[2], 0.0, 1.0, 0);
				bqPoly(g, BQ_PTS, ex0, ry + 4, ex1 - ex0 - 10, 80, BQC.grn, 2);
			}
			ry += 98;
		}
	}
	bqText(g, "FB so no OP4, como no TX81Z original (0 = AUTO, segue o OSC CTRL).  DETUNE, RELEASE, TECLADO, FORCA e M/S: em desenvolvimento.", tx + 4, ry + 2, ow - 30, 13, false, false, BQC.txt3, "left");
	y += oh + 10;
	BQG.cw = Math.min(150, Math.floor((ow - 380) / 8));
	r = bqBlock(g, x0, y, "FILTRO", flt, 0, {});
	ax = bqBlock(g, x0 + r[0] + 10, y, "ENVELOPE GERAL DO VOLUME", env, 0, {})[0];
	ax = x0 + r[0] + ax + 20;
	bqBlock(g, ax, y, "OSC 2 / SUB / UNISON: so no ANALOG", [], 0, {collapsed: true, w: BQG.x1 - ax});
	bqBlock(g, ax, y + 44, "VOZ E UNISON", [], 0, {collapsed: true, w: BQG.x1 - ax, key: "voz", note: "ABRIR"});
	ops = [];
	for (i = 1; i <= 4; i++) for (j in ["Level", "Ratio", "Attack", "Decay", "Sustain"]) ops.push(["Fm4Op" + i + j, "OP" + i, "pct"]);
	bqTierPanel(g, "MACROS DO STAGE · SYNTH " + LAYER_ABC[LAYER.syn] + " (" + bqMacros([hoje, flt, env]).length + "/8)", bqMacros([hoje, flt, env]), bqCount([hoje, flt, env, ops]));
}

// SYNTH · SOM: ANALOG e os motores com o mesmo jeito (oscilador, filtro, envelopes, voz)
inline function bqPageSynthSom(g)
{
	local om = Math.round(bqGet("OscMode"));
	local x0 = BQ_X0;
	local y = BQ_TOP;
	local vw = Math.floor((BQG.x1 - x0 - 30) / 4);
	local plan = {};
	local bl = [];
	local osc = [];
	local all = [];
	local isAn = om == 0;
	if (om == 8) { bqPageFm4(g); return; }
	if (om == 1 || om == 11 || om == 12) { bqPageWave(g); return; }
	bqSynthHead(g, isAn ? "Motor ANALOG. O que o motor ainda nao faz aparece em cinza e nao responde." :
		"Motor " + LISTS.osc[om] + ": " + BQ_MOTOR_NOTES[om] + ". FORMA e OSC CTRL mudam de sentido com o motor. OSC 2 e SUB sao so do ANALOG (o VCO SUB tem o SUB dele). Em cinza: ainda nao toca.");
	if (om == 3)
		osc = [["OscMode", "MOTOR", "L:osc"], ["FmPatch", "VOZ DX7", "FMV"], ["FmAlgorithm", "ALGORITMO", "FMA"], ["FmBright", "BRILHO", "semi"],
			["FmGrain", "GRAO", "pct"], ["OscCtrl", "OSC CTRL", "pct"], ["Pitch", "AFINACAO", "semi"], ["FineTune", "AFINACAO FINA", "cent"]];
	else
		osc = [["OscMode", "MOTOR", "L:osc"], ["Waveform", "FORMA", "W"], ["OscCtrl", "OSC CTRL", "pct"], ["Pitch", "AFINACAO", "semi"],
			["FineTune", "AFINACAO FINA", "cent"], ["OscEnvAmount", "ENV NO OSC", "pct"], ["Analog", "DERIVA ANALOG.", "pct"]];
	// a tabela só muda o som destes motores
	if (om == 14 || om == 16 || om == 17 || om == 18 || om == 20 || om == 22) osc.insert(2, ["Wavetable", "VARIACAO", "WT"]);
	bl.push(["OSCILADOR", osc, {}, "", 0]);
	// FM-X: a forma de onda de cada operador (DA VOZ = a da voz, como antes); SKIRT abre os
	// harmônicos, RESSONANCIA leva o pico das formas RES, OPERADORES diz em quais vale
	if (om == 3 && bqHas("FmxForm"))
		bl.push(["FORMA ESPECTRAL", [["FmxForm", "FORMA", "L:fmxforma"], ["FmxSkirt", "SKIRT", "int"], ["FmxResonance", "RESSONANCIA", "pct"],
			["FmxFormOps", "OPERADORES", "L:fmxops"]], {}, "", 0]);
	if (isAn) bl.push(["OSC 2 / SUB / RUIDO", BQI_OSC2, {}, "", 0]);
	if (isAn && bqHas("Osc3Level")) bl.push(["OSC 3 / ESCADA MOOG", BQI_MOOG, {}, "", 0]);
	else if (om == 21 && bqHas("VcoSawLevel")) bl.push(["VCO SUB (SH-101)", BQI_VCO, {}, "", 0]);
	else bl.push(["RUIDO", [["NoiseLevel", "RUIDO", "pct"], ["EnvOscCtrl", "ENV NO CTRL", "pctb"]], {}, "", 0]);
	bl.push(["FILTRO 1", BQI_FILT, {}, "", 0]);
	bl.push(["ENVELOPE DO VOLUME", BQI_ENV, {}, "", 0]);
	bl.push(["ENVELOPE DO FILTRO", BQI_FENV, {}, "", 0]);
	bl.push(["VOZ E UNISON", bqHas("SynthVoiceTolerance") ? BQI_VOZ_T : BQI_VOZ, {}, "", 0]);
	bl.push(["QUALIDADE", [["SynthFilterQuality", "FILTRO", "L:qual"], ["OversampleMode", "SOBRE- AMOSTRAGEM", "L:os"]], {}, "", 0]);
	bl.push(["EXTRAS", [], {}, "extras", 360]);
	bl.push(["ROTEAMENTO", [], {}, "route", 330]);
	plan = bqPlan(bl, x0, BQG.x1, bqAvail(0), 150, 420);
	bqVizWave(g, x0, y, vw, BQG.vz, "FORMA DE ONDA");
	bqVizFilter(g, x0 + vw + 10, y, vw, BQG.vz, "CURVA DO FILTRO", 0);
	bqVizEnv(g, x0 + 2 * (vw + 10), y, vw, BQG.vz, "ENVELOPES");
	bqVizSpec(g, x0 + 3 * (vw + 10), y, vw, BQG.vz, "ESPECTRO (calculado)");
	bqPlanDraw(g, plan, y + BQG.vz + 10);
	all = [osc, om == 21 && bqHas("VcoSawLevel") ? BQI_VCO : BQI_OSC2, BQI_FILT, BQI_ENV, BQI_FENV, BQI_VOZ];
	bqTierPanel(g, "MACROS DO STAGE · SYNTH " + LAYER_ABC[LAYER.syn] + " (" + bqMacros(all).length + "/8)", bqMacros(all), bqCount(all));
}

// SYNTH · MOVIMENTO: LFO 1, vibrato, arpejo, MORPH; o resto (LFO 2, matriz) em cinza
const var BQ_MORPH_SRC = ["Wheel", "At", "Pedal"];
const var BQ_MORPH_SRC_TXT = ["RODA", "AFTERTOUCH", "PEDAL"];
const var BQ_MORPH_DST = ["Cutoff", "Res", "Ctrl", "FEnv", "Lfo", "Vol"];
const var BQ_MORPH_DST_TXT = ["CORTE", "RESSONANCIA", "OSC CTRL", "ENV DO FILTRO", "LFO AMOUNT", "VOLUME"];
inline function bqPageMov(g)
{
	local x0 = BQ_X0;
	local y = BQ_TOP;
	local mw = BQG.x1 - x0;
	local plan = {};
	local i = 0;
	local j = 0;
	local yy = 0;
	local p = "";
	local v = 0.0;
	local cx = 0;
	local cw = 0;
	local lfo1 = [["LfoShape", "FORMA", "L:lfoShape"], ["LfoRate", "RATE", "hzl"], ["LfoAmount", "AMOUNT", "pct"], ["LfoDest", "DESTINO", "L:lfoDest"]];
	local vib = [["VibMode", "MODO", "L:vibSel"], ["VibRate", "RATE", "hzl"], ["VibDepth", "DEPTH", "cents"], ["VibDelay", "DELAY", "tm"]];
	local arp = [["ArpMode", "ARPEJO", "L:arpm"], ["ArpRange", "OITAVAS", "octq"], ["ArpRate", "VELOCIDADE", "bpm"], ["ArpSyncMode", "NO TEMPO", "L:arpsync"],
		["ArpPattern", "RITMO", "L:arpPattern"], ["ArpPatternLength", "PASSOS", "int"], ["ArpHold", "SEGURA", "b"]];
	if (bqHas("ArpStepNotes1")) arp.push(["", "DESENHAR O ARPEJO", "GO", "EDITAR PASSOS", "arpabre"]);
	local lfo2 = [["", "FORMA", "T:", "SENO"], ["", "RATE", "T:", "1/4"], ["", "NO TEMPO", "b"], ["", "FASE", "pct", "90 graus"], ["", "REINICIA", "T:", "NA NOTA"], ["", "ENTRADA", "pct", "300 ms"]];
	local morph = [];
	bqSynthHead(g, "MORPH (Stage): roda, aftertouch e pedal movem ate 6 ajustes. LFO 2, envelopes extras e a matriz livre ainda estao em desenvolvimento.");
	plan = bqPlan([["LFO 1", lfo1, {note: "EXISTE"}, "", 0], ["VIBRATO", vib, {}, "", 0], ["ARPEJO", arp, {}, "", 0], ["TOQUE", [["Accent", "ACENTO", "pct"]], {}, "", 0],
		["LFO 2, LFO 3, ENV 3, ENV 4, PASSOS", lfo2, {kind: "prop"}, "", 0]], x0, BQG.x1, bqAvail(224 + 124), 150, 300);
	bqVizLfo(g, x0, y, 420, BQG.vz, "LFO 1 (forma e fase)");
	// modulação agora: precisa do motor mandar os valores
	bqRR(g, x0 + 430, y, BQG.x1, y + BQG.vz, 7, BQC.viz, BQC.line);
	bqText(g, "MODULACAO AGORA: base (branco), faixa (azul escuro), valor agora (azul claro)", x0 + 440, y + 7, mw - 460, 13, true, false, BQC.txt2, "left");
	cw = (BQG.vz - 50) / 6;
	for (i = 0; i < 6; i++)
	{
		yy = y + 38 + i * cw;
		bqText(g, BQ_MORPH_DST_TXT[i], x0 + 444, yy, 120, 12, true, false, BQC.txt3, "left");
		bqRect(g, x0 + 590, yy + 3, BQG.x1 - 30, yy + 13, 0xFF181C1C);
	}
	bqGrey(g, x0 + 430, y, BQG.x1, y + BQG.vz, "EM DESENVOLVIMENTO");
	y = bqPlanDraw(g, plan, y + BQG.vz + 10);
	// MORPH 3 x 6: linhas = fonte, colunas = destino (knob pequeno, -100 a +100 %)
	bqRR(g, x0, y, BQG.x1, y + 214, 7, BQC.panel, BQC.line);
	bqText(g, "MORPH (roda, aftertouch, pedal)", x0 + 28, y + 8, 400, 15, true, false, BQC.acc, "left");
	if (BQ.dev) bqTag(g, BQG.x1 - 10, y + 8, "EXISTE", BQC.txt3, true);
	bqLine(g, x0 + 8, y + 32, BQG.x1 - 8, y + 32, BQC.line, 1);
	cw = (BQG.x1 - x0 - 190) / 6;
	for (j = 0; j < 6; j++) bqText(g, BQ_MORPH_DST_TXT[j], x0 + 170 + cw * j, y + 40, cw, 13, true, false, BQC.txt3, "centred");
	for (i = 0; i < 3; i++)
	{
		yy = y + 60 + i * 50;
		bqRR(g, x0 + 10, yy, BQG.x1 - 10, yy + 46, 5, 0xFF0C0C0C, BQC.line);
		bqText(g, BQ_MORPH_SRC_TXT[i], x0 + 22, yy + 15, 140, 15, true, false, BQC.txt, "left");
		for (j = 0; j < 6; j++)
		{
			p = "Morph" + BQ_MORPH_SRC[i] + BQ_MORPH_DST[j];
			morph.push([p, BQ_MORPH_SRC_TXT[i] + " > " + BQ_MORPH_DST_TXT[j], "pctb"]);
			cx = x0 + 170 + cw * j + cw / 2;
			if (bqHas(p))
			{
				v = bqGet(p);
				if (p == BQ.sel.p) bqRR(g, cx - 40, yy + 1, cx + 40, yy + 45, 4, 0, 0xFFFFFFFF);
				bqArc(g, cx, yy + 18, 14, 0.0, 1.0, 0xFF404046, 3);
				if (Math.abs(v) > 0.005) bqArc(g, cx, yy + 18, 14, v > 0 ? 0.5 : 0.5 + v / 2, v > 0 ? 0.5 + v / 2 : 0.5, BQC.red, 3);
				bqText(g, bqFmt(v, "pctb"), cx - 40, yy + 32, 80, 11, true, true, BQC.txt2, "centred");
				bqHit(cx - 40, yy, cx + 40, yy + 46, "k", p, "pctb");
				bqSeen(p, BQ_MORPH_SRC_TXT[i] + " > " + BQ_MORPH_DST_TXT[j], "pctb");
			}
		}
	}
	y += 224;
	// matriz livre: proposta
	bqRR(g, x0, y, BQG.x1, BQG.h - 46, 7, BQC.panel, BQC.line);
	bqText(g, "MATRIZ DE MODULACAO (16 vagas)", x0 + 28, y + 8, 400, 15, true, false, BQC.acc, "left");
	bqLine(g, x0 + 8, y + 32, BQG.x1 - 8, y + 32, BQC.line, 1);
	for (i = 0; i < 2; i++)
	{
		bqRR(g, x0 + 10, y + 40 + i * 36, BQG.x1 - 10, y + 72 + i * 36, 4, 0xFF0E0E0E, BQC.line);
		bqText(g, fmtNum(i + 1, 0) + "    " + ["RODA      >  SYNTH A · FILTRO · CORTE", "LFO 2     >  EFEITO SYNTH A · DELAY · TEMPO"][i], x0 + 22, y + 48 + i * 36, 800, 13, true, true, BQC.txt2, "left");
	}
	bqGrey(g, x0, y, BQG.x1, BQG.h - 46, "EM DESENVOLVIMENTO");
	bqTierPanel(g, "MACROS DO STAGE · SYNTH " + LAYER_ABC[LAYER.syn] + " (" + bqMacros([lfo1, vib, arp, morph]).length + "/8)", bqMacros([lfo1, vib, arp, morph]), bqCount([lfo1, vib, arp, morph]));
}

// ---------- EDITAR PASSOS: o desenho do arpejo (RITMO = DESENHO), um por camada ----------
// Cada passo são três parâmetros com vários campos dentro (o formato está em synth.rs, ArpPasso):
// [parâmetro, peso do campo, tamanho do campo]
const var ARD_F = {
	linhas: ["ArpStepNotes", 1, 1024], vol: ["ArpStepNotes", 1024, 128], rep: ["ArpStepNotes", 131072, 4], baixo: ["ArpStepNotes", 524288, 32],
	dur: ["ArpStepShape", 1, 1024], alt: ["ArpStepShape", 1024, 64], chance: ["ArpStepShape", 65536, 128],
	ordem: ["ArpStepExtra", 1, 2], pan: ["ArpStepExtra", 2, 128], brilho: ["ArpStepExtra", 256, 128], desliza: ["ArpStepExtra", 32768, 2],
	atraso: ["ArpStepExtra", 65536, 16], quando: ["ArpStepExtra", 1048576, 8]
};
const var ARD_P = ["ArpStepNotes", "ArpStepShape", "ArpStepExtra"];
const var ARD_BIT = [1, 2, 4, 8, 16, 32, 64, 128, 256, 512];
const var ARD_N = 32;   // passos do desenho
// o resto da foto do desenho, depois dos passos (o ArpSlot é a vaga escolhida)
const var ARD_RESTO = ["ArpPattern", "ArpPatternLength", "ArpStart", "ArpSlot", "ArpLenVol", "ArpLenDur", "ArpLenPitch", "ArpLenRep", "ArpLenChance", "ArpLenPan", "ArpLenBright", "ArpLenDelay"];
// linhas da grade, de cima para baixo: notas 8 a 1 do acorde, BAIXO, ACORDE e PROXIMA
const var ARD_NOME = ["8", "7", "6", "5", "4", "3", "2", "1", "BAIXO", "ACORDE", "PROXIMA"];
const var ARD_AJUDA = ["", "", "", "", "", "", "", "a mais grave", "oitava abaixo", "todas", "pela ordem"];
// faixa de ajuste por passo: [rótulo, campo, valor de baixo, valor de cima, quanto o campo soma, padrão,
// parâmetro do tamanho próprio ("" = não tem)]
const var ARD_ABA = [["VOLUME", "vol", 0, 100, 0, 80, "ArpLenVol"], ["DURACAO", "dur", 1, 40, 0, 16, "ArpLenDur"], ["ALTURA", "alt", -24, 24, 24, 0, "ArpLenPitch"],
	["REPETIR", "rep", 1, 4, -1, 1, "ArpLenRep"], ["CHANCE", "chance", 0, 100, 0, 100, "ArpLenChance"], ["LADO", "pan", 0, 100, 0, 50, "ArpLenPan"],
	["BRILHO", "brilho", -64, 63, 0, 0, "ArpLenBright"], ["ATRASO", "atraso", 0, 15, 0, 0, "ArpLenDelay"], ["DESLIZE", "desliza", 0, 1, 0, 0, ""], ["QUANDO", "quando", 0, 7, 0, 0, ""]];
// QUANDO o passo toca: sempre, numa volta sim e outra não, uma volta de cada quatro, só na primeira
const var ARD_QUANDO = ["SEMPRE", "1:2", "2:2", "1:4", "2:4", "3:4", "4:4", "1a VEZ"];
// os ritmos prontos do motor (ARP_PATTERNS, 1 a 8): 0 pausa, 1 nota, 2 acento, 3 oitava acima
const var ARD_PRONTO = [[2,1,1,1,2,1,1,1,2,1,1,1,2,1,1,1], [0,1,0,1,0,1,0,1,0,1,0,1,0,1,0,1], [2,0,1,1,2,0,1,1,2,0,1,1,2,0,1,1], [2,0,0,1,0,0,1,0,2,0,0,1,0,0,1,0],
	[2,0,0,1,0,0,1,0,0,0,1,0,1,0,0,0], [1,3,1,3,1,3,1,3,1,3,1,3,1,3,1,3], [2,1,3,1,2,1,3,1,2,1,3,1,2,1,3,1], [2,0,1,0,2,0,1,0,2,0,1,0,2,0,1,0]];
const var ARD_FERR = ["< GIRAR", "GIRAR >", "SORTEAR", "EUCLIDES", "GROOVE", "DOBRAR", "LIMPAR", "COPIAR", "COLAR", "GRAVAR", "VOLTAR"];
// GROOVE: atraso (em 1/32 de passo) de cada passo do compasso
const var ARD_GROOVE = [["RETO", [0]], ["LEVE", [0, 3]], ["TERCINA", [0, 11]], ["ARRASTA", [0, 0, 0, 0, 5, 0, 0, 0]], ["GINGA", [0, 4, 2, 7]]];
// os ajustes gerais do arpejo, em quatro abas
const var ARD_GERAL = [
	["ORDEM", [["ArpMode", "ORDEM", "L:arpm"], ["ArpRange", "OITAVAS", "octq"], ["ArpWrap", "NOTA QUE FALTA", "L:arpfalta"], ["ArpZigzag", "ZIGZAG", "b"], ["ArpPolyDir", "INVERSOES (POLY)", "L:arpdir"],
		["ArpOffset", "COMECA NA NOTA", "int1"], ["ArpVary", "VARIAR", "pct"], ["ArpGateHard", "DUREZA (GATE)", "pct"], ["ArpGroup", "GRUPO", "b"]]],
	["TEMPO", [["ArpSyncMode", "NO TEMPO", "L:arpsync"], ["ArpRate", "VELOCIDADE", "bpm"], ["ArpSwing", "SUINGUE", "pct"], ["ArpLength", "DURACAO", "pct"], ["ArpStrum", "ESPALHAR", "pctb"],
		["ArpSlideTime", "TEMPO DO DESLIZE", "tm"], ["ArpHuman", "HUMANO", "pct"], ["ArpTrigger", "RECOMECA", "L:arptrig"], ["ArpLaunch", "TROCA DE VAGA", "L:arptroca"]]],
	["NOTAS", [["ArpChord", "ACORDE POR TECLA", "L:arpacorde"], ["ArpChordInv", "INVERSAO", "L:arpinv"], ["ArpScale", "ESCALA", "L:arpescala"], ["ArpRoot", "TOM", "L:arptom"], ["ArpShift", "SOBE POR VOLTA", "semi"],
		["ArpShiftTimes", "VOLTAS SUBINDO", "int"], ["ArpKeyVel", "FORCA DA TECLA", "pct"], ["ArpBright", "BRILHO", "pct"]]],
	["PASSOS", [["ArpPlayDir", "ANDA", "L:arpanda"], ["ArpStart", "PRIMEIRO PASSO", "int1"], ["ArpRepeats", "VOLTAS", "voltas"], ["ArpRepeatFade", "SOME / CRESCE", "pctb"], ["ArpChance", "CHANCE", "pct"],
		["ArpHold", "SEGURA", "b"], ["ArpHoldAdd", "SEGURA E SOMA", "b"], ["ArpHoldOff", "FORA DO SEGURA", "b"]]]
];
// GRAVAR TOCANDO e a marca do passo que soa: as teclas são lidas pelo ArpTimer, no fim deste bloco
const var ARD_REC = {on: false, foto: [], s: 0, teclas: [], base: -1, camada: 0};
const var ARD_TOCA = {n: 0, pos: -1.0, t: 0.0, teclas: []};
for (i = 0; i < 128; i++) ARD_TOCA.teclas.push(0);

inline function ardGet(s, campo)
{
	local q = ARD_F[campo];
	local x = Math.floor(Math.round(kvGet(q[0] + fmtNum(s + 1, 0))) / q[1]);
	x = x - Math.floor(x / q[2]) * q[2];
	// o brilho vai de -64 a 63
	return campo == "brilho" && x >= 64 ? x - 128 : x;
}
inline function ardSet(s, campo, v)
{
	local q = ARD_F[campo];
	local p = q[0] + fmtNum(s + 1, 0);
	local x = Math.round(kvGet(p));
	local a = ardGet(s, campo);
	local b = Math.round(v);
	if (a < 0) a += 128;
	if (b < 0) b += 128;
	kvSet(p, x + (b - a) * q[1]);
}
// a linha k da grade está acesa no passo s?
inline function ardLit(s, k)
{
	local b = 0;
	local x = 0;
	if (k == 10) return ardGet(s, "ordem") > 0;
	b = ARD_BIT[k < 8 ? 7 - k : k];
	x = Math.floor(ardGet(s, "linhas") / b);
	return x - Math.floor(x / 2) * 2 > 0;
}
inline function ardToca(s) { return ardGet(s, "linhas") > 0 || ardGet(s, "ordem") > 0; }
inline function ardLiga(s, k, on)
{
	if (ardLit(s, k) == on) return;
	if (k == 10) ardSet(s, "ordem", on ? 1 : 0);
	else ardSet(s, "linhas", ardGet(s, "linhas") + (on ? 1 : -1) * ARD_BIT[k < 8 ? 7 - k : k]);
}
// quantos passos a nota da linha k dura (o BAIXO pode ter a duração dele)
inline function ardDura(s, k)
{
	local b = k == 8 ? ardGet(s, "baixo") : 0;
	return b > 0 ? b : ardGet(s, "dur") / 20;
}
// tudo o que o desenho tem, para DESFAZER, COPIAR, GIRAR e as VAGAS: 32 x 3 valores e o ARD_RESTO
inline function ardNome(i)
{
	if (i >= ARD_N * 3) return ARD_RESTO[i - ARD_N * 3];
	return ARD_P[i % 3] + fmtNum(Math.floor(i / 3) + 1, 0);
}
inline function ardFoto()
{
	local o = [];
	local i = 0;
	for (i = 0; i < ARD_N * 3 + ARD_RESTO.length; i++) o.push(kvGet(ardNome(i)));
	return o;
}
// põe uma foto de volta (a vaga escolhida não muda)
inline function ardPoe(foto)
{
	local i = 0;
	for (i = 0; i < foto.length; i++) if (ardNome(i) != "ArpSlot") kvSet(ardNome(i), foto[i]);
}
// depois de uma mexida: guarda para o DESFAZER o que mudou desde a foto
inline function ardGuarda(foto)
{
	local i = 0;
	local n = "";
	BQ.grupo = BQ.grupo + 1;
	for (i = 0; i < foto.length; i++)
	{
		n = ardNome(i);
		if (kvGet(n) != foto[i]) bqUndoAdd([layerName(n), foto[i], kvGet(n), BQ.grupo]);
	}
	BQ.redo.clear();
	KVState.setValue(kvValues);
	bqAfterChange();
}
inline function ardPasso(s, linhas, ordem, vol, dur, alt, rep, chance, pan)
{
	kvSet("ArpStepNotes" + fmtNum(s + 1, 0), linhas + vol * 1024 + (rep - 1) * 131072);
	kvSet("ArpStepShape" + fmtNum(s + 1, 0), dur + (alt + 24) * 1024 + chance * 65536);
	kvSet("ArpStepExtra" + fmtNum(s + 1, 0), ordem + pan * 2);
}
// desenho novo: do primeiro passo, com todas as faixas do mesmo tamanho
inline function ardZera()
{
	kvSet("ArpStart", 0);
	for (q in ARD_ABA) if (q[6] != "") kvSet(q[6], 0);
}
// VAGAS: 12 desenhos por camada, guardados com os nomes do programa (NAMES.arpv)
inline function ardVaga(a)
{
	local foto = ardFoto();
	local de = Math.round(kvGet("ArpSlot"));
	local nova = NAMES.arpv[LAYER.syn][a];
	if (a == de) return;
	NAMES.arpv[LAYER.syn][de] = foto;
	KV_BULK.on = true;
	// a vaga vai primeiro: é quando o motor guarda o desenho de agora até a hora da troca
	kvSet("ArpSlot", a);
	if (nova.length == foto.length) ardPoe(nova);
	KV_BULK.on = false;
	ardGuarda(foto);
	saveNames();
	if (nova.length != foto.length) bqMsg("Vaga " + fmtNum(a + 1, 0) + " estava vazia: comeca com uma copia do desenho.");
}
inline function ardBtn(g, x, y, w, h, t, on, dim)
{
	bqRR(g, x, y, x + w, y + h, 5, on ? BQC.red : 0xFF0A0A0A, on ? 0 : BQC.line);
	bqTextFit(g, t, x + 4, y + 2, w - 8, h - 4, 13, true, dim ? 0xFF707078 : BQC.txt, "centred", 1);
}
inline function ardTxt(aba, v)
{
	if (aba == 1) return fmtNum(v / 20, 2);
	if (aba == 2) return (v > 0 ? "+" : "") + fmtNum(v, 0);
	if (aba == 3) return fmtNum(v, 0) + "x";
	if (aba == 5) return v == 50 ? "C" : (v < 50 ? "E" + fmtNum((50 - v) * 2, 0) : "D" + fmtNum((v - 50) * 2, 0));
	if (aba == 6) return (v > 0 ? "+" : "") + fmtNum(v / 16, v == 0 ? 0 : 1);
	if (aba == 7) return fmtNum(v * 100 / 32, 0) + "%";
	if (aba == 8) return v > 0 ? "SIM" : "-";
	if (aba == 9) return ARD_QUANDO[Math.range(v, 0, 7)];
	return fmtNum(v, 0);
}
// quantos dos n primeiros passos tocam
inline function ardConta(n)
{
	local c = 0;
	local s = 0;
	for (s = 0; s < n; s++) if (ardToca(s)) c++;
	return c;
}
inline function bqPageArp(g)
{
	local x0 = BQ_X0;
	local x1 = BQG.x1;
	local y = BQ_TOP;
	local lx = x0 + 158;
	local sw = (x1 - 14 - lx) / 16;
	local livre = BQG.h - 46 - BQ_TOP - 498;
	local lh = Math.range(Math.floor(livre * 0.32), 140, 250);
	local rh = Math.range(Math.floor((livre - lh) / 11), 18, 55);
	local gy = 0;
	local i = 0;
	local k = 0;
	local n = 0;
	local a = 0;
	local v = 0;
	local w = 0.0;
	local xx = 0;
	local yy = 0;
	local x2 = 0;
	local vol = 0;
	local rep = 0;
	local ch = 0;
	local col = 0;
	local s = 0;
	local qd = 0;
	local alt = 0;
	local pg = BQ.arpPag * 16;
	local modo = Math.round(bqGet("ArpMode"));
	local rit = Math.round(bqGet("ArpPattern"));
	local tam = Math.round(bqGet("ArpPatternLength"));
	local tp = Math.range(tam - pg, 0, 16);   // passos usados nesta página
	local vaga = Math.round(bqGet("ArpSlot"));
	local q = ARD_ABA[BQ.arpAba];
	local dica = "Clique poe ou tira a nota; puxe a nota para o lado para alongar. PROXIMA segue a ORDEM, como no arpejo comum.";
	local cells = ARD_GERAL[BQ.arpGer][1];
	if (ARD_REC.on) dica = "GRAVANDO: toque uma nota ou um acorde por passo. PAUSA pula um passo; PARAR termina. O arpejo fica mudo enquanto grava.";
	else if (LAYER.syn > 0 && kvGet("ArpGroup") > 0.5) dica = "GRUPO ligado: as quatro camadas tocam o arpejo da camada A. O desenho daqui fica guardado.";
	else if (modo == 0) dica = "O arpejo desta camada esta DESLIGADO: escolha a ORDEM embaixo para ouvir o desenho.";
	else if (rit != 9) dica = "Agora toca o ritmo pronto " + LISTS.arpPattern[rit] + ". Escolha um comeco ou clique na grade para passar ao DESENHO.";
	else if (modo == 6) dica = "GATE: a nota segura nao toca de novo; o passo aceso, em qualquer linha, abre o volume e a pausa corta.";
	bqSynthHead(g, dica);
	BQ.arpG = {lx: lx, sw: sw, gy: gy, rh: rh, fy: 0, fh: 0};
	// começos prontos
	bqRR(g, x0, y, x1, y + 78, 7, BQC.panel, BQC.line);
	bqText(g, "COMECAR POR", x0 + 14, y + 22, 130, 13, true, false, BQC.acc, "left");
	bqText(g, "troca o desenho", x0 + 14, y + 42, 140, 12, false, false, BQC.txt3, "left");
	n = (x1 - 14 - lx + 8) / 8;
	a = (n - 28) / 16;
	for (i = 0; i < 8; i++)
	{
		xx = lx + i * n;
		bqRR(g, xx, y + 8, xx + n - 8, y + 70, 5, rit == i + 1 ? BQC.red : 0xFF0A0A0A, rit == i + 1 ? 0 : BQC.line);
		for (k = 0; k < 16; k++)
		{
			v = ARD_PRONTO[i][k];
			if (v > 0) bqRect(g, xx + 10 + k * a, y + (v == 3 ? 16 : 28), xx + 10 + (k + 1) * a - 2, y + (v == 1 ? 36 : (v == 2 ? 42 : 24)), rit == i + 1 ? 0xFFFFFFFF : BQC.acc);
		}
		bqTextFit(g, LISTS.arpPattern[i + 1], xx + 4, y + 48, n - 16, 16, 12, true, BQC.txt, "centred", 1);
		bqHit(xx, y + 8, xx + n - 8, y + 70, "arp", i, 0);
	}
	y += 86;
	// vagas (à esquerda) e abas dos ajustes gerais (à direita)
	bqText(g, "VAGA DO DESENHO", x0 + 14, y + 11, 140, 13, true, false, BQC.acc, "left");
	for (i = 0; i < 12; i++)
	{
		xx = lx + i * 44;
		v = NAMES.arpv[LAYER.syn][i].length > 0;
		ardBtn(g, xx, y, 40, 34, fmtNum(i + 1, 0), i == vaga, !v && i != vaga);
		if (v && i != vaga) bqRect(g, xx + 14, y + 28, xx + 26, y + 30, BQC.acc);
		bqHit(xx, y, xx + 40, y + 34, "arg", i, 2);
	}
	xx = lx + 12 * 44 + 24;
	bqTextFit(g, "AJUSTES GERAIS", xx, y + 2, 110, 30, 13, true, BQC.acc, "left", 1);
	xx += 118;
	n = (x1 - 14 - xx + 6) / 4;
	for (i = 0; i < 4; i++)
	{
		ardBtn(g, xx + i * n, y, n - 6, 34, ARD_GERAL[i][0], i == BQ.arpGer, false);
		bqHit(xx + i * n, y, xx + (i + 1) * n - 6, y + 34, "ara", i, 1);
	}
	y += 42;
	// grade
	gy = y + 64;
	BQ.arpG.gy = gy;
	bqRR(g, x0, y, x1, gy + 11 * rh + 40, 7, BQC.panel, BQC.line);
	bqText(g, "NOTAS DO ACORDE", x0 + 14, y + 11, 140, 13, true, false, BQC.acc, "left");
	for (i = 0; i < 2; i++)
	{
		ardBtn(g, x0 + 12 + i * 70, y + 31, 66, 26, i == 0 ? "1 - 16" : "17 - 32", BQ.arpPag == i, i == 1 && tam <= 16);
		bqHit(x0 + 12 + i * 70, y + 31, x0 + 78 + i * 70, y + 57, "ara", i, 2);
	}
	for (i = 0; i < 16; i++) bqText(g, fmtNum(pg + i + 1, 0), lx + i * sw, y + 10, sw - 2, 13, true, true, i >= tp ? 0xFF55555C : (i % 4 == 0 ? BQC.txt : BQC.txt3), "centred");
	for (k = 0; k < 11; k++)
	{
		yy = gy + k * rh;
		col = k == 8 ? 0xFF1B2226 : (k == 9 ? 0xFF1F1D27 : (k == 10 ? 0xFF261C18 : (k % 2 == 0 ? 0xFF121415 : 0xFF0C0E0E)));
		bqRect(g, lx, yy, lx + 16 * sw, yy + rh - 1, col);
		bqRR(g, x0 + 12, yy + 1, lx - 6, yy + rh - 2, 3, 0xFFC9CCD2, 0);
		bqText(g, ARD_NOME[k], x0 + 18, yy + rh / 2 - 7, 76, 13, true, false, 0xFF141416, "left");
		if (k > 6) bqTextFit(g, ARD_AJUDA[k], x0 + 82, yy + rh / 2 - 8, lx - x0 - 94, 16, 11, false, 0xFF50545C, "right", 1);
	}
	for (i = 0; i < 17; i++) bqLine(g, lx + i * sw, gy, lx + i * sw, gy + 11 * rh, i % 4 == 0 ? 0xFF4A4A52 : 0xFF232628, 1);
	for (i = 0; i < 16; i++)
	{
		s = pg + i;
		if (!ardToca(s)) continue;
		vol = ardGet(s, "vol");
		rep = ardGet(s, "rep") + 1;
		ch = ardGet(s, "chance");
		qd = ardGet(s, "quando");
		alt = ardGet(s, "alt");
		for (k = 0; k < 11; k++) if (ardLit(s, k))
		{
			w = Math.range(ardDura(s, k), 0.15, 16 - i);
			// o atraso aparece no lugar da nota; o deslize, como uma rampa até ela
			xx = lx + (i + ardGet(s, "atraso") / 32) * sw + 2;
			x2 = Math.min(lx + 16 * sw, xx + w * sw) - 4;
			yy = gy + k * rh + 2;
			col = k == 8 ? BQC.adv : (k == 9 ? BQC.nova : (k == 10 ? BQC.macro : (vol >= 85 ? BQC.red : (vol >= 65 ? 0xFFE8584F : 0xFFA8443E))));
			if (rit != 9 || i >= tp) col = 0xFF4A4A50;
			a = rep;
			if (k == 8 && ardGet(s, "baixo") > 0) a = 1;
			if (a > 1) { v = (x2 - xx) / a; for (a = 0; a < rep; a++) bqRR(g, xx + a * v, yy, xx + (a + 1) * v - 2, yy + rh - 5, 3, col, 0); }
			else if (ch < 100 || qd > 0) bqRR(g, xx, yy, x2, yy + rh - 5, 4, 0xFF2A1615, col);
			else bqRR(g, xx, yy, x2, yy + rh - 5, 4, col, s == BQ.arpPasso ? 0xFFFFFFFF : 0);
			if (ardGet(s, "desliza") > 0) bqLine(g, xx + 1, yy + rh - 7, xx + 12, yy + 2, 0xFFFFFFFF, 2);
		}
		// etiquetas do passo: repetir, altura e chance ou quando
		xx = lx + i * sw + 2;
		v = 0;
		if (rep > 1) v++;
		if (alt != 24) v++;
		if (ch < 100 || qd > 0) v++;
		w = v > 1 ? (sw - 4) / v : Math.min(sw - 4, 44);
		if (rep > 1) { bqRR(g, xx, y + 32, xx + w - 2, y + 54, 4, 0xFF0A0A0A, BQC.macro); bqTextFit(g, fmtNum(rep, 0) + "x", xx + 1, y + 33, w - 4, 20, 12, true, BQC.macro, "centred", 1); xx += w; }
		if (alt != 24) { bqRR(g, xx, y + 32, xx + w - 2, y + 54, 4, 0xFF0A0A0A, BQC.grn); bqTextFit(g, ardTxt(2, alt - 24), xx + 1, y + 33, w - 4, 20, 12, true, BQC.grn, "centred", 1); xx += w; }
		if (ch < 100 || qd > 0) { bqRR(g, xx, y + 32, xx + w - 2, y + 54, 4, 0xFF0A0A0A, BQC.yel); bqTextFit(g, qd > 0 ? ARD_QUANDO[qd] : fmtNum(ch, 0) + "%", xx + 1, y + 33, w - 4, 20, 12, true, BQC.yel, "centred", 1); }
	}
	if (tp < 16) { g.setColour(0x99000000); g.fillRect(bqA(lx + tp * sw, gy, (16 - tp) * sw, 11 * rh)); }
	bqHit(lx, gy, lx + 16 * sw, gy + 11 * rh, "arg", 0, 0);
	// tamanho: a barra inteira vale os 32 passos
	yy = gy + 11 * rh + 12;
	bqText(g, "TAMANHO  " + fmtNum(tam, 0), x0 + 14, yy, 130, 13, true, false, BQC.txt2, "left");
	bqRR(g, lx, yy + 4, lx + 16 * sw, yy + 12, 4, 0xFF2A2E2E, 0);
	bqRR(g, lx, yy + 4, lx + tam * sw / 2, yy + 12, 4, BQC.adv, 0);
	bqRect(g, lx + 8 * sw - 1, yy, lx + 8 * sw + 1, yy + 16, 0xFF6A6A72);
	bqRR(g, lx + tam * sw / 2 - 14, yy - 2, lx + tam * sw / 2, yy + 18, 3, 0xFFFFFFFF, 0);
	bqHit(lx - 6, yy - 8, lx + 16 * sw + 8, yy + 24, "art", 0, 0);
	y = gy + 11 * rh + 48;
	// um ajuste por passo, uma aba de cada vez
	bqRR(g, x0, y, x1, y + lh, 7, BQC.panel, BQC.line);
	bqText(g, "AJUSTE POR PASSO", x0 + 14, y + 20, 140, 13, true, false, BQC.acc, "left");
	if (q[6] != "")
	{
		// a faixa pode dar a volta antes ou depois do desenho
		v = Math.round(bqGet(q[6]));
		ardBtn(g, x0 + 12, y + 52, 26, 26, "-", false, v == 0);
		bqTextFit(g, v == 0 ? "= DESENHO" : fmtNum(v, 0) + " passos", x0 + 40, y + 52, 80, 26, 12, true, v == 0 ? BQC.txt3 : BQC.txt, "centred", 1);
		ardBtn(g, x0 + 122, y + 52, 26, 26, "+", false, v == ARD_N);
		bqHit(x0 + 12, y + 50, x0 + 80, y + 80, "ara", -1, 3);
		bqHit(x0 + 80, y + 50, x0 + 150, y + 80, "ara", 1, 3);
	}
	else bqTextFit(g, "= DESENHO", x0 + 12, y + 52, 136, 26, 12, true, BQC.txt3, "centred", 1);
	ardBtn(g, x0 + 12, y + 84, 66, 26, "SORTEAR", false, false);
	ardBtn(g, x0 + 82, y + 84, 66, 26, "TRAVAR", BQ.arpTrava[BQ.arpAba] > 0, false);
	bqHit(x0 + 12, y + 84, x0 + 78, y + 110, "ara", 0, 4);
	bqHit(x0 + 82, y + 84, x0 + 148, y + 110, "ara", 0, 5);
	n = (x1 - 14 - lx + 6) / ARD_ABA.length;
	for (i = 0; i < ARD_ABA.length; i++)
	{
		ardBtn(g, lx + i * n, y + 10, n - 6, 34, ARD_ABA[i][0], i == BQ.arpAba, false);
		if (BQ.arpTrava[i] > 0) bqRect(g, lx + i * n + 8, y + 40, lx + (i + 1) * n - 14, y + 42, BQC.yel);
		bqHit(lx + i * n, y + 10, lx + (i + 1) * n - 6, y + 44, "ara", i, 0);
	}
	BQ.arpG.fy = y + 56;
	BQ.arpG.fh = lh - 84;
	k = q[6] == "" ? 0 : Math.round(bqGet(q[6]));
	n = k > 0 ? k - pg : tp;
	for (i = 0; i < 16; i++)
	{
		s = pg + i;
		xx = lx + i * sw;
		v = ardGet(s, q[1]) - q[4];
		a = k > 0 || ardToca(s);
		w = Math.range((v - q[2]) / (q[3] - q[2]), 0.0, 1.0);
		bqRR(g, xx + 1, y + 52, xx + sw - 2, y + lh - 24, 3, i % 4 == 0 ? 0xFF151919 : BQC.viz, s == BQ.arpPasso ? 0xFFFFFFFF : 0xFF2A2E2E);
		col = !a || i >= n || rit != 9 ? 0xFF46464C : BQC.acc;
		// ALTURA, LADO e BRILHO saem do meio; os outros, de baixo
		if (BQ.arpAba == 2 || BQ.arpAba == 5 || BQ.arpAba == 6)
		{
			yy = BQ.arpG.fy + BQ.arpG.fh / 2;
			x2 = yy - (w - 0.5) * BQ.arpG.fh;
			bqRect(g, xx + 4, Math.min(yy, x2) - 1, xx + sw - 5, Math.max(yy, x2) + 1, col);
		}
		else bqRR(g, xx + 4, BQ.arpG.fy + BQ.arpG.fh * (1 - w) - 1, xx + sw - 5, BQ.arpG.fy + BQ.arpG.fh, 3, col, 0);
		bqTextFit(g, ardTxt(BQ.arpAba, v), xx, y + lh - 21, sw, 18, 12, true, a ? BQC.txt2 : 0xFF66666C, "centred", 1);
	}
	bqHit(lx, y + 50, lx + 16 * sw, y + lh - 4, "arv", 0, 0);
	y += lh + 8;
	n = (x1 - x0 + 6) / ARD_FERR.length;
	x2 = ardConta(tam); // fora do fmtNum: ardConta também usa o fmtNum
	for (i = 0; i < ARD_FERR.length; i++)
	{
		xx = x0 + i * n;
		if (i == 3) { bqRR(g, xx, y, xx + n - 6, y + 34, 5, 0xFF0A0A0A, BQC.line); bqTextFit(g, "- EUCLIDES " + fmtNum(x2, 0) + "/" + fmtNum(tam, 0) + " +", xx + 4, y + 2, n - 14, 30, 13, true, BQC.txt, "centred", 1); }
		else if (i == 4) ardBtn(g, xx, y, n - 6, 34, "GROOVE " + ARD_GROOVE[BQ.arpGro][0], false, false);
		else if (i == 6 && ARD_REC.on) ardBtn(g, xx, y, n - 6, 34, "PAUSA", false, false);
		else if (i == 9) ardBtn(g, xx, y, n - 6, 34, ARD_REC.on ? "PARAR " + fmtNum(ARD_REC.s, 0) : "GRAVAR", ARD_REC.on, false);
		else ardBtn(g, xx, y, n - 6, 34, ARD_FERR[i], i == 10 && !ARD_REC.on, i == 8 && BQ.arpClip.length == 0);
		bqHit(xx, y, xx + n - 6, y + 34, "arf", i, 0);
	}
	y += 42;
	bqPlanDraw(g, bqPlan([["ARPEJO: " + ARD_GERAL[BQ.arpGer][0], cells, {}, "", 0]], x0, x1, BQG.h - 46 - y, 0, 0), y);
	// COPIAR, COLAR e RESTAURAR da página levam o desenho e as quatro abas junto
	for (i = 0; i < ARD_N * 3 + ARD_RESTO.length; i++) if (ardNome(i) != "ArpSlot") BQ.pageParams.push(ardNome(i));
	for (i = 0; i < 4; i++) if (i != BQ.arpGer) for (c in ARD_GERAL[i][1]) if (c[0] != "ArpStart") BQ.pageParams.push(c[0]);
	bqTierPanel(g, "MACROS DO STAGE · SYNTH " + LAYER_ABC[LAYER.syn] + " (" + bqMacros([cells]).length + "/8)", bqMacros([cells]), bqCount([cells]));
}
// SORTEAR uma faixa no passo s: solto = a faixa inteira (o botão da faixa); senão, com jeito de música
inline function ardSorteia(s, aba, solto)
{
	local q = ARD_ABA[aba];
	local v = q[5];
	local r = Math.random();
	if (solto) v = aba == 9 ? (r < 0.6 ? 0 : 1 + Math.floor(Math.random() * 7)) : (aba == 8 ? (r < 0.3 ? 1 : 0) : Math.round(q[2] + r * (q[3] - q[2])));
	else if (aba == 0) v = 60 + Math.floor(r * 5) * 10;
	else if (aba == 1) v = 8 + Math.floor(r * 4) * 4;
	else if (aba == 2) v = r < 0.12 ? 12 : 0;
	else if (aba == 3) v = r < 0.1 ? 2 : 1;
	else if (aba == 4) v = r < 0.1 ? 60 : 100;
	else if (aba == 5) v = r < 0.12 ? 25 : (r > 0.88 ? 75 : 50);
	else if (aba == 6) v = r < 0.2 ? 16 : (r > 0.85 ? -16 : 0);
	else if (aba == 7 || aba == 9) return;   // o GROOVE e o QUANDO ficam como estao
	else if (aba == 8) v = r < 0.08 ? 1 : 0;
	ardSet(s, q[1], v + q[4]);
}
// GRAVAR TOCANDO: o arpejo cala só no motor (o ajuste do programa não muda) enquanto grava
inline function ardGrava(on)
{
	local p = kvGet("ArpGroup") > 0.5 ? "ArpMode" : ["", "SynB", "SynC", "SynD"][ARD_REC.on ? ARD_REC.camada : LAYER.syn] + "ArpMode";
	if (on == ARD_REC.on) return;
	KV.setAttribute(KVP[p], on ? 0 : kvValues[KVP[p] - KVP_OFFSET]);
	if (on) { ARD_REC.foto = ardFoto(); ARD_REC.s = 0; ARD_REC.base = -1; ARD_REC.camada = LAYER.syn; ARD_REC.teclas.clear(); }
	ARD_REC.on = on;
	if (!on && ARD_REC.s > 0 && ARD_REC.camada == LAYER.syn)
	{
		kvSet("ArpPatternLength", ARD_REC.s);
		ardGuarda(ARD_REC.foto);
		bqMsg("Gravados " + fmtNum(ARD_REC.s, 0) + " passos: a tecla que voce segurar toca a frase a partir dela.");
	}
}
// um passo gravado: a nota (ou o acorde), contada a partir da primeira; sem teclas, uma pausa
inline function ardGravaPasso()
{
	local lo = 127;
	local T = ARD_REC.teclas;
	for (t in T) lo = Math.min(lo, t);
	KV_BULK.on = true;
	if (ARD_REC.s == 0) { ardZera(); kvSet("ArpPattern", 9); }
	if (T.length > 0 && ARD_REC.base < 0) ARD_REC.base = lo;
	if (T.length == 0) ardPasso(ARD_REC.s, 0, 0, 80, 16, 0, 1, 100, 50);
	else ardPasso(ARD_REC.s, T.length > 1 ? 512 : 1, 0, 90, 16, Math.range(lo - ARD_REC.base, -24, 24), 1, 100, 50);
	KV_BULK.on = false;
	ARD_REC.teclas.clear();
	ARD_REC.s = ARD_REC.s + 1;
	BQ.arpPag = ARD_REC.s > 16 ? 1 : 0;
	if (ARD_REC.s >= ARD_N) ardGrava(false);
}
// ferramentas, na ordem do ARD_FERR; meio = o clique foi na metade direita do botão
inline function ardFerr(i, meio)
{
	local foto = ardFoto();
	local n = Math.round(kvGet("ArpPatternLength"));
	local s = 0;
	local k = 0;
	local m = 0;
	if (i == 9) { ardGrava(!ARD_REC.on); return; }
	if (ARD_REC.on)
	{
		if (i == 6) { ardGravaPasso(); return; }
		ardGrava(false);
		foto = ardFoto();
		n = Math.round(kvGet("ArpPatternLength"));
	}
	if (i == 10) { BQ.arp = false; return; }
	if (i == 7) { BQ.arpClip = foto; bqMsg("Desenho copiado. Troque a camada, a vaga ou o programa e COLAR."); return; }
	if (i == 8 && BQ.arpClip.length == 0) { bqMsg("COLAR: copie um desenho antes."); return; }
	if (i == 5 && n > 16) { bqMsg("DOBRAR: o desenho ja passa de 16 passos."); return; }
	KV_BULK.on = true;
	if (i < 2)
	{
		for (s = 0; s < n; s++)
		{
			m = (s + (i == 0 ? 1 : n - 1)) % n;
			for (k = 0; k < 3; k++) kvSet(ardNome(s * 3 + k), foto[m * 3 + k]);
		}
	}
	else if (i == 2)
	{
		for (s = 0; s < n; s++)
		{
			// metade segue a ORDEM, metade pega uma nota do acorde; de vez em quando uma pausa
			if (BQ.arpTrava[10] == 0)
			{
				k = Math.random() < 0.5 ? 0 : ARD_BIT[Math.floor(Math.random() * 5)];
				m = Math.random() < 0.78 || s == 0 ? 1 : 0;
				ardSet(s, "linhas", m * k);
				ardSet(s, "ordem", m > 0 && k == 0 ? 1 : 0);
				ardSet(s, "baixo", 0);
			}
			for (k = 0; k < ARD_ABA.length; k++) if (BQ.arpTrava[k] == 0) ardSorteia(s, k, false);
		}
	}
	else if (i == 3)
	{
		// EUCLIDES: k toques espalhados o mais igual possível pelos n passos
		k = Math.range(ardConta(n) + (meio ? 1 : -1), 1, n);
		for (s = 0; s < n; s++)
		{
			m = (s * k) % n < k;
			if (m && !ardToca(s)) ardSet(s, "ordem", 1);
			else if (!m) { ardSet(s, "linhas", 0); ardSet(s, "ordem", 0); }
		}
	}
	else if (i == 4)
	{
		BQ.arpGro = (BQ.arpGro + 1) % ARD_GROOVE.length;
		for (s = 0; s < ARD_N; s++) ardSet(s, "atraso", ARD_GROOVE[BQ.arpGro][1][s % ARD_GROOVE[BQ.arpGro][1].length]);
	}
	else if (i == 5)
	{
		for (k = 0; k < n * 3; k++) kvSet(ardNome(n * 3 + k), foto[k]);
		kvSet("ArpPatternLength", n * 2);
	}
	else if (i == 6) { for (s = 0; s < ARD_N; s++) ardPasso(s, 0, 0, 80, 16, 0, 1, 100, 50); ardZera(); }
	else ardPoe(BQ.arpClip);
	kvSet("ArpPattern", 9);
	KV_BULK.on = false;
	ardGuarda(foto);
}
// valor da faixa no passo que está debaixo do mouse
inline function ardFaixa(x, y)
{
	local G = BQ.arpG;
	local q = ARD_ABA[BQ.arpAba];
	local s = BQ.arpPag * 16 + Math.range(Math.floor((x - G.lx) / G.sw), 0, 15);
	local v = Math.round(q[2] + (q[3] - q[2]) * Math.range(1 - (y - G.fy) / G.fh, 0.0, 1.0));
	if (BQ.arpAba == 0 || BQ.arpAba == 4) v = Math.round(v / 5) * 5;
	if (BQ.arpAba == 5) v = Math.abs(v - 50) < 6 ? 50 : Math.round(v / 5) * 5;
	if (BQ.arpAba == 6 && Math.abs(v) < 4) v = 0;
	BQ.arpPasso = s;
	kvSet("ArpPattern", 9);
	ardSet(s, q[1], v + q[4]);
}
inline function ardTamanho(x)
{
	local G = BQ.arpG;
	kvSet("ArpPatternLength", Math.range(Math.round((x - G.lx) / G.sw * 2), 1, ARD_N));
}
// botões do "ara": b diz qual (0 aba da faixa, 1 aba geral, 2 página, 3 tamanho da faixa, 4 sortear a faixa, 5 travar)
inline function ardAba(a, b)
{
	local foto = [];
	local s = 0;
	local p = ARD_ABA[BQ.arpAba][6];
	if (b == 0) BQ.arpAba = a;
	else if (b == 1) BQ.arpGer = a;
	else if (b == 2) BQ.arpPag = a;
	else if (b == 5) BQ.arpTrava[BQ.arpAba] = 1 - BQ.arpTrava[BQ.arpAba];
	else
	{
		foto = ardFoto();
		KV_BULK.on = true;
		if (b == 3) kvSet(p, Math.range(Math.round(kvGet(p)) + a, 0, ARD_N));
		else for (s = 0; s < ARD_N; s++) ardSorteia(s, BQ.arpAba, true);
		KV_BULK.on = false;
		ardGuarda(foto);
	}
}
// t = "arp" começo pronto, "arf" ferramenta, "ara" abas e botões, "arg" grade (b = 2: vaga), "arv" faixa, "art" tamanho
inline function ardClick(t, a, b, x)
{
	local G = BQ.arpG;
	local foto = [];
	local s = 0;
	local k = 0;
	local v = 0;
	local ini = 0;
	local y = BQ.my;
	local pg = BQ.arpPag * 16;
	if (t == "ara") { ardAba(a, b); return; }
	if (t == "arf") { ardFerr(a, x > BQ_X0 + (a + 0.5) * (BQG.x1 - BQ_X0 + 6) / ARD_FERR.length); return; }
	ardGrava(false);
	if (t == "arg" && b == 2) { ardVaga(a); return; }
	foto = ardFoto();
	if (t == "arp")
	{
		KV_BULK.on = true;
		for (s = 0; s < ARD_N; s++)
		{
			v = ARD_PRONTO[a][s % 16];
			ardPasso(s, 0, v > 0 ? 1 : 0, v == 2 ? 100 : 75, 18, v == 3 ? 12 : 0, 1, 100, 50);
		}
		ardZera();
		kvSet("ArpPattern", 9);
		kvSet("ArpPatternLength", 16);
		KV_BULK.on = false;
		BQ.arpPag = 0;
		ardGuarda(foto);
		return;
	}
	KV_BULK.on = true;
	s = pg + Math.range(Math.floor((x - G.lx) / G.sw), 0, 15);
	if (t == "art") ardTamanho(x);
	else if (t == "arv")
	{
		if (BQ.mdbl) { BQ.arpPasso = s; ardSet(s, ARD_ABA[BQ.arpAba][1], ARD_ABA[BQ.arpAba][5] + ARD_ABA[BQ.arpAba][4]); kvSet("ArpPattern", 9); }
		else ardFaixa(x, y);
	}
	else
	{
		k = Math.range(Math.floor((y - G.gy) / G.rh), 0, 10);
		// a nota pode ter começado num passo anterior e chegar até aqui
		for (v = s; v >= pg; v--)
			if (ini == 0 && ardLit(v, k) && v - pg + ardDura(v, k) > (x - G.lx) / G.sw) ini = v + 1;
		v = ini > 0 ? 1 : 0;
		if (ini > 0) s = ini - 1;
		else ardLiga(s, k, true);
		BQ.arpPasso = s;
		kvSet("ArpPattern", 9);
	}
	KV_BULK.on = false;
	// na grade, soltar sem arrastar apaga a nota que já estava lá (tinha = 1)
	BQ.drag = {on: true, p: "", u: "ard", f0: 0.0, v0: 0.0, t: t, s: s, k: k, tinha: t == "arg" ? v : 0, x0: x, d0: t == "arg" ? ardDura(s, k) : 0, andou: false, foto: foto};
}
inline function ardDrag(d, x, y)
{
	local G = BQ.arpG;
	local n = 0.0;
	KV_BULK.on = true;
	if (d.t == "art") ardTamanho(x);
	else if (d.t == "arv") { if (!BQ.mdbl) ardFaixa(x, y); }
	else if (d.andou || Math.abs(x - d.x0) > 6)
	{
		BQ.drag.andou = true;
		n = Math.range(d.d0 + (x - d.x0) / G.sw, 0.05, 16.0);
		// perto do fim de um passo encosta nele
		if (Math.abs(n - Math.round(n)) < 0.12 && n > 0.5) n = Math.round(n);
		if (d.k == 8) ardSet(d.s, "baixo", Math.range(Math.round(n), 1, 16));
		else ardSet(d.s, "dur", Math.range(Math.round(n * 20), 1, 320));
	}
	KV_BULK.on = false;
}
inline function ardSolta(d)
{
	if (d.t == "arg" && d.tinha > 0 && !d.andou) ardLiga(d.s, d.k, false);
	ardGuarda(d.foto);
}

// ---------- a marca do passo que soa e o GRAVAR TOCANDO ----------
// O motor não conta aqui em que passo está: a tela lê as teclas e refaz a conta do arpejo. No
// RELOGIO e nas ordens sorteadas de passo não dá para saber, e a marca some.
const var BqArpMarca = Content.addPanel("BqArpMarca", 0, 0);
BqArpMarca.setPosition(0, 0, 8, 4);
BqArpMarca.set("saveInPreset", false);
BqArpMarca.set("enabled", false);   // o clique passa para a grade
BqArpMarca.set("visible", false);
BqArpMarca.setZLevel("AlwaysOnTop");
BqArpMarca.setPaintRoutine(function(g) { g.fillAll(0xFFFFFFFF); });
// passos por tempo de cada NO TEMPO (ARP_SYNC_STEPS do motor)
const var ARD_DIV = [0, 1, 2, 3, 4, 6, 8, 0.5, 0.75, 1.5, 0.25, 0.375, 0.16667, 0.33333, 0.66667, 1.33333, 2.66667, 5.33333, 12, 16, 24];
// valor que vale para esta camada (no GRUPO, o da camada A)
inline function ardVale(p) { return kvGet("ArpGroup") > 0.5 ? kvValues[KVP[p] - KVP_OFFSET] : kvGet(p); }
// passo do desenho na posição pos (em passos desde a primeira tecla), ou -1
inline function ardPassoDe(pos)
{
	local rit = Math.round(ardVale("ArpPattern"));
	local ini = rit == 9 ? Math.round(ardVale("ArpStart")) : 0;
	local n = Math.range(Math.round(ardVale("ArpPatternLength")), 1, ARD_N - ini);
	local anda = rit == 9 ? Math.round(ardVale("ArpPlayDir")) : 0;
	local par = Math.floor(pos / 2);
	local c = 2 * par + (pos - 2 * par >= 1 + ardVale("ArpSwing") / 2 ? 1 : 0);
	local v = Math.round(ardVale("ArpRepeats"));
	if (pos < 0 || rit == 0 || ardVale("ArpMode") < 0.5 || anda > 2 || Math.round(ardVale("ArpTrigger")) == 2) return -1;
	if (v > 0 && c >= v * n) return -1;
	if (anda == 1) return ini + n - 1 - c % n;
	if (anda == 2 && n > 1) { c = c % (2 * n - 2); return ini + (c < n ? c : 2 * n - 2 - c); }
	return ini + c % n;
}
const var ArpTimer = Engine.createTimerObject();
ArpTimer.setTimerCallback(function()
{
	var T = ARD_TOCA;
	var agora = Engine.getUptime();
	var antes = T.n;
	var nova = false;
	var x = false;
	var j = 0;
	var s = 0;
	var G = BQ.arpG;
	var aberto = BQ.arp && BQ.tab == 3 && BqPanel.get("visible");
	if (!aberto || (ARD_REC.on && ARD_REC.camada != LAYER.syn))
	{
		ardGrava(false);
		if (!aberto) { T.pos = -1.0; BqArpMarca.set("visible", false); this.stopTimer(); return; }
	}
	T.n = 0;
	for (j = 0; j < 128; j++)
	{
		x = Synth.isKeyDown(j);
		if (x) T.n = T.n + 1;
		if (x && !T.teclas[j])
		{
			nova = true;
			if (ARD_REC.on) ARD_REC.teclas.push(j);
		}
		T.teclas[j] = x;
	}
	if (ARD_REC.on && T.n == 0 && ARD_REC.teclas.length > 0) { ardGravaPasso(); BqPanel.repaint(); }
	// onde o arpejo está
	s = Math.round(ardVale("ArpSyncMode"));
	if (T.n > 0 && (antes == 0 || (nova && Math.round(ardVale("ArpTrigger")) == 1))) T.pos = 0.0;
	else if (T.pos >= 0) T.pos = T.pos + (agora - T.t) * (s == 0 ? ardVale("ArpRate") : kvGet("TempoBpm") * ARD_DIV[s] / 2) / 30;
	if (T.n == 0 && kvGet("ArpHold") < 0.5) T.pos = -1.0;
	T.t = agora;
	j = ARD_REC.on || BQ.pop != "" ? -1 : ardPassoDe(T.pos);
	if (ARD_REC.on) j = ARD_REC.s;
	x = j >= 0 && Math.floor(j / 16) == BQ.arpPag && isDefined(G.lx);
	if (x)
	{
		s = bqA(G.lx + (j % 16) * G.sw, G.gy - 7, G.sw - 1, 5);
		BqArpMarca.setPosition(s[0], s[1], s[2], Math.max(3, s[3]));
	}
	BqArpMarca.set("visible", x);
});
inline function ardAbre()
{
	BQ.arp = true;
	ArpTimer.startTimer(40);
}

// SYNTH · SAÍDA: volume, camadas, calor, vocoder, teclado
inline function bqPageSaida(g)
{
	local x0 = BQ_X0;
	local y = BQ_TOP;
	local vw = Math.floor((BQG.x1 - x0 - 10) / 2);
	local plan = {};
	local L = ["A", "B", "C", "D"];
	local i = 0;
	local sec = [["SynthOn", "LIGA", "b"], ["SynthGain", "VOLUME", "db"], ["SynthPan", "PAN", "pan"], ["SynthOctave", "OITAVA", "oct"],
		["SynthPolyphony", "POLIFONIA", "int"], ["SynthKeyLow", "TECLA GRAVE", "nota"], ["SynthKeyHigh", "TECLA AGUDA", "nota"], ["SynthFxLayers", "EFEITO POR CAMADA", "b"]];
	local lay = [];
	local cal = [["SynthWarmth", "CALOR", "pct"], ["SynthWarmthChar", "VALV / FITA / TRAFO", "L:charw"]];
	local voc = [["VocOn", "LIGA", "b"], ["VocSourceMode", "FONTE", "L:vocsrc"], ["VocVowel", "VOGAL", "pct"], ["VocBands", "BANDAS", "int"],
		["VocFormant", "FORMANTE", "pctb"], ["VocSibilance", "SIBILANCIA", "pct"], ["VocResponse", "RESPOSTA", "pct"], ["VocMix", "MISTURA", "pct"],
		["VocMicInput", "ENTRADA MIC", "L:micin"], ["VocMicGain", "GANHO MIC", "dbr"]];
	for (i = 0; i < 4; i++) lay.push(["SynthLayer" + L[i] + "On", "CAMADA " + L[i], "b"]);
	for (i = 0; i < 4; i++) lay.push(["SynthLayer" + L[i] + "Gain", "VOLUME " + L[i], "db"]);
	bqSynthHead(g, "Saida do synth: volume, camadas, calor e vocoder. TECLA GRAVE e AGUDA fazem o split com o piano e o orgao.");
	plan = bqPlan([["SECAO", sec, {}, "", 0], ["CAMADAS A / B / C / D", lay, {}, "", 0], ["VOCODER", voc, {}, "", 0], ["CALOR", cal, {}, "", 0],
		["LIMITADOR", [["", "TETO", "pct", "-0.3 dB"]], {kind: "prop"}, "", 0]], x0, BQG.x1, bqAvail(0), 150, 420);
	bqVizKeys(g, x0, y, vw, BQG.vz, "TECLADO: FAIXA DE CADA SECAO");
	bqVizLive(g, x0 + vw + 10, y, vw, BQG.vz, "NIVEL POR SECAO (folga ate o corte)");
	bqPlanDraw(g, plan, y + BQG.vz + 10);
	bqTierPanel(g, "MACROS DO STAGE · SYNTH (" + bqMacros([sec, lay, cal, voc]).length + "/8)", bqMacros([sec, lay, cal, voc]), bqCount([sec, lay, cal, voc]));
}

// ---------- PIANO ----------
const var BQ_PMODELS = [["PIANO", "acustico"], ["RHODES", "piano eletrico"], ["SUITCASE", "piano eletrico"], ["WURLI", "piano eletrico"],
	["CLAVINET", "blocos do D6"], ["CP-70", "piano eletrico"], ["CP-80", "piano eletrico"],
	["PIANET", "palhetas do T"], ["CAUDA", "acustico calculado"], ["ARMARIO", "acustico calculado"],
	["RMI", "Electra-Piano"], ["CP-30", "eletronico"], ["EP-30", "eletronico"]];
inline function bqPagePiano(g)
{
	local m = Math.round(bqGet("PianoModel"));
	// cauda e armário calculados; RMI, CP-30 e EP-30 eletrônicos
	local acu = m == 8 || m == 9;
	local ele = m >= 10;
	local x0 = BQ_X0;
	local y = BQ_TOP;
	local vw = Math.floor((BQG.x1 - x0 - 10) / 2);
	local plan = {};
	local bl = [];
	local sec = [["PianoOn", "LIGA", "b"], ["PianoGain", "VOLUME", "db"], ["PianoPan", "PAN", "pan"], ["PianoOctave", "OITAVA", "oct"],
		["PianoModel", "MODELO", "L:pmodel"], ["PianoTimbre", "TIMBRE", "L:timbre"], ["PianoKeyLow", "TECLA GRAVE", "nota"], ["PianoKeyHigh", "TECLA AGUDA", "nota"]];
	local toq = [["PianoTouch", "TOQUE", "L:touch"], ["PianoDynComp", "COMP. DINAMICA", "L:level3"], ["PianoUnison", "UNISON", "L:level3"],
		["PianoStrRes", "RESS. CORDAS", "pct"], ["PianoSoftRel", "SOLTURA SUAVE", "b"], ["PianoPedalNoise", "RUIDO PEDAL", "pct"]];
	local sol = [["PianoRelease", "RELEASE", "pct"], ["PianoSustain", "CAUDA", "pct"], ["PianoReleaseNoise", "SOM SOLTURA", "pct"]];
	local cor = [["PianoResonance", "RESSONANCIA", "pct"], ["PianoSoundboard", "TAMPO", "pct"], ["PianoBodyIR", "IR DO CORPO", "BODY"], ["PianoBodyMix", "MISTURA CORPO", "pct"]];
	local img = [["PianoWidth", "ESTEREO", "pct"], ["PianoBassMono", "GRAVE CENTRO", "pct"]];
	local cal = [["PianoWarmth", "CALOR", "pct"], ["PianoWarmthChar", "VALV / FITA / TRAFO", "L:charw"]];
	local ep = [["EpHardness", "DUREZA", "pct"], ["EpBark", "LATIDO", "pct"], ["EpPickup", "CAPTADOR", "pct"], ["EpBell", "SINO", "pct"],
		["EpSustain", "SUSTAIN", "pct"], ["EpBeat", "BATIMENTO", "pct"], ["EpDamper", "ABAFADOR", "pct"], ["EpNoise", "RUIDO", "pct"],
		["EpBass", "GRAVES", "dbr"], ["EpTreble", "AGUDOS", "dbr"], ["EpVariation", "VARIACAO", "pct"]];
	local clav = [["ClavVariant", "MODELO", "L:clvar"], ["ClavPickup", "CAPTADORES", "L:clavp"], ["ClavBrilliant", "BRILLIANT", "b"], ["ClavTreble", "TREBLE", "b"], ["ClavMedium", "MEDIUM", "b"],
		["ClavSoft", "SOFT", "b"], ["ClavMute", "MUTE", "pct"]];
	local all = [sec, sol, cal];
	bqHeader(g, ["A", "B"], LAYER.pno, "pno", "",
		m == 0 ? "Piano acustico: so os blocos dele. Rhodes, Wurli e CP mostram PIANO ELETRICO; Clavinet mostra o D6." :
		(m == 4 ? "Clavinet D6: os 4 botoes de timbre e o seletor de captadores, como no instrumento." :
		(ele ? "Piano eletronico (RMI, CP-30, EP-30): VOZ escolhe o timbre; DUREZA = filtro, LATIDO = saturacao do amplificador, SUSTAIN = queda, ABAFADOR = soltura." :
		(acu ? "Piano acustico calculado: DUREZA do martelo, SINO = batida gravada, CAPTADOR = microfone; RESSONANCIA = cordas soltas e duplex, TAMPO = madeira; abaixo, temperamento, tampa e cada tecla." :
		"Piano eletrico modelado: o timbre do martelo, do captador e do sino."))));
	bl.push(["SECAO", sec, {}, "", 0]);
	if (m == 0)
	{
		bl.push(["TOQUE E ACUSTICA", toq, {}, "", 0]);
		bl.push(["SOLTURA", sol, {}, "", 0]);
		bl.push(["CORPO", cor, {}, "", 0]);
		bl.push(["IMAGEM", img, {}, "", 0]);
		bl.push(["CALOR", cal, {}, "", 0]);
		all = [sec, toq, sol, cor, img, cal];
	}
	else if (m == 4)
	{
		bl.push(["CLAVINET D6", clav, {}, "", 0]);
		bl.push(["SOLTURA", sol, {}, "", 0]);
		bl.push(["TOQUE", [toq[0], toq[5]], {}, "", 0]);
		bl.push(["CALOR", cal, {}, "", 0]);
		all = [sec, clav, sol, cal];
	}
	else
	{
		// ANO / MODELO da família (o CP-70/80 já são dois modelos na lista)
		if (m == 1 || m == 2) ep.insert(0, ["RhodesVariant", "ANO / MODELO", "L:rhvar"]);
		if (m == 3) ep.insert(0, ["WurliVariant", "MODELO", "L:wuvar"]);
		if (ele && bqHas("PianoElecVoice"))
		{
			// eletrônicos: sem martelo de feltro nem sino gravado; o BATIMENTO é o coro do CP-30
			ep = [["PianoElecVoice", "VOZ", "L:" + ["pvrmi", "pvcp30", "pvep30"][m - 10]], ["EpHardness", "DUREZA", "pct"], ["EpBark", "LATIDO", "pct"],
				["EpPickup", "CAPTADOR", "pct"], ["EpSustain", "SUSTAIN", "pct"], ["EpDamper", "ABAFADOR", "pct"],
				["EpBass", "GRAVES", "dbr"], ["EpTreble", "AGUDOS", "dbr"], ["EpVariation", "VARIACAO", "pct"]];
			if (m == 11) ep.insert(5, ["EpBeat", "CORO", "pct"]);
		}
		bl.push([acu ? "PIANO ACUSTICO" : (ele ? "PIANO ELETRONICO" : "PIANO ELETRICO"), ep, {}, "", 0]);
		bl.push(["SOLTURA", sol, {}, "", 0]);
		bl.push(["CALOR", cal, {}, "", 0]);
		all = [sec, ep, sol, cal];
		if (acu)
		{
			// cauda e armário calculados: cordas soltas que ressoam, duplex, tampo e ruído do pedal
			local ac = [toq[3], cor[0], cor[1], toq[5]];
			bl.push(["CORDAS E TAMPO", ac, {}, "", 0]);
			all = [sec, ep, sol, cal, ac];
			// temperamento (ou uma escala .scl), tampa, microfone e idade; e a tecla escolhida, nota por nota
			if (bqHas("PianoTemper"))
			{
				local nk = Math.round(bqGet("PianoNoteKey"));
				local af = [["PianoTemper", "TEMPERAMENTO", "L:temper"], ["PianoTemperKey", "TOM", "L:arptom"], ["PianoLid", "TAMPA", "pct"],
					["PianoMicPos", "MICROFONE", "L:pmic"], ["PianoAge", "NOVO A VELHO", "pct"]];
				local nt = [["PianoNoteKey", "TECLA", "nota"], ["PianoNoteDb" + nk, "VOLUME", "dbr"], ["PianoNoteCents" + nk, "AFINACAO", "cent"],
					["PianoNoteHard" + nk, "DUREZA", "pctb"]];
				bl.push(["AFINACAO, TAMPA E MICROFONE", af, {}, "", 0]);
				bl.push(["NOTA POR NOTA", nt, {}, "", 0]);
				all = [sec, ep, sol, cal, ac, af, nt];
			}
		}
	}
	plan = bqPlan(bl, x0, BQG.x1, bqAvail(44), 150, 420);
	bqVizTouch(g, x0, y, vw, BQG.vz, "CURVA DE TOQUE (TOUCH)");
	bqVizLive(g, x0 + vw + 10, y, vw, BQG.vz, "NIVEL POR SECAO (folga ate o corte)");
	bqPlanDraw(g, plan, y + BQG.vz + 10);
	y = BQG.h - 46 - 34;
	bqBlock(g, x0, y, "CAMADAS A / B (volumes)", [], 0, {collapsed: true, w: 440, key: "pnolay", note: "CLIQUE PARA ABRIR"});
	if (acu && bqHas("PianoTemper"))
	{
		// escala do Scala (.scl, 12 notas): vira o temperamento SCALA
		bqBlock(g, x0 + 450, y, "ESCALA .SCL: " + (BQ.scala != "" ? BQ.scala : "NENHUMA ABERTA"), [], 0, {collapsed: true, w: BQG.x1 - x0 - 450});
		local tw = bqTag(g, BQG.x1 - 10, y + 8, "ABRIR .SCL", BQC.acc, true);
		bqHit(BQG.x1 - 10 - tw, y + 4, BQG.x1 - 10, y + 30, "scala", 0, 0);
	}
	else
	{
		bqBlock(g, x0 + 450, y, "MICROFONES E CAMADAS DE FORCA DA AMOSTRA", [], 0, {collapsed: true, w: BQG.x1 - x0 - 450});
		bqGrey(g, x0 + 450, y, BQG.x1, y + 34, "EM DESENVOLVIMENTO");
	}
	bqTierPanel(g, "MACROS · PIANO " + ["A", "B"][LAYER.pno] + " (" + bqMacros(all).length + "/8)", bqMacros(all), bqCount(all));
}

// ---------- ÓRGÃO: drawbars (B3, VOX, PIPE) ou abas (FARFISA) ----------
const var BQ_OMODELS = [["B3", "Hammond"], ["VOX", "Continental"], ["FARFISA", "Compact"], ["PIPE 1", "tubos"], ["PIPE 2", "tubos"]];
// harmônicos do órgão: cada drawbar soma um parcial (16' = 0,5 ... 1' = 8)
const var BQ_DB_HARM = [0.5, 1.5, 1, 2, 3, 4, 5, 6, 8];
inline function bqVizOrgan(g, x, y, w, h)
{
	local i = 0;
	local v = 0.0;
	local xx = 0.0;
	local gy1 = y + h - 10;
	bqVizBox(g, x, y, w, h, "HARMONICOS DOS DRAWBARS (calculado)");
	for (i = 0; i < 9; i++)
	{
		v = bqGet("Drawbar" + (i + 1)) / 8;
		xx = x + 20 + (w - 40) * Math.log(BQ_DB_HARM[i] / 0.4) / Math.log(10 / 0.4);
		bqLine(g, xx, gy1, xx, gy1 - (h - 72) * v, i < 2 ? 0xFFB4783C : (i == 4 || i == 6 || i == 7 ? 0xFF9A9AA0 : BQC.grn), 7);
		bqText(g, BQ_FEET[i], xx - 24, y + 28 + (i % 2) * 13, 48, 11, true, true, BQC.txt3, "centred");
	}
}
inline function bqPageOrgan(g)
{
	local m = Math.round(bqGet("OrganModel"));
	local x0 = BQ_X0;
	local y = BQ_TOP;
	local plan = {};
	local bl = [];
	local vw = Math.floor((BQG.x1 - x0 - 10) / 2);
	local i = 0;
	local sec = [["OrganOn", "LIGA", "b"], ["OrganGain", "VOLUME", "db"], ["OrganPan", "PAN", "pan"], ["OrganOctave", "OITAVA", "oct"], ["OrganModel", "MODELO", "L:model"]];
	local vib = [["VibOn", "LIGA", "b"], ["VibType", "TIPO", "L:vibType"]];
	local les = [["RotaryOn", "LIGA", "b"], ["RotaryFast", "RAPIDO", "b"], ["LeslieSlow", "LENTO", "hzl"], ["LeslieFast", "RAPIDO HZ", "hzl"],
		["LeslieAccel", "ACELERACAO", "pct"], ["LeslieBalance", "CORNETA / TAMBOR", "pct"], ["LeslieMics", "MICROFONES", "pct"], ["RotaryDrive", "SATURACAO", "pct"]];
	local perc = [["PercOn", "LIGA", "b"], ["PercThird", "3a HARM.", "b"], ["PercFast", "RAPIDA", "b"], ["PercSoft", "SUAVE", "b"],
		["OrganPercLevel", "PERC VOLUME", "pct"], ["OrganPercDecay", "PERC DECAY", "pct"]];
	local roda = [["OrganClick", "CLIQUE", "pct"], ["OrganLeak", "VAZAMENTO", "pct"]];
	local cal = [["OrganWarmth", "CALOR", "pct"], ["OrganWarmthChar", "VALV / FITA / TRAFO", "L:charw"]];
	local lp = [["", "FREIO", "b"], ["", "DIST. DO MIC", "pct", "60 cm"]];
	local dbs = [];
	for (i = 1; i <= 9; i++) dbs.push(["Drawbar" + i, BQ_FEET[i - 1], "int"]);
	bqHeader(g, ["A", "B"], LAYER.org, "org", "",
		m == 2 ? "FARFISA: abas no lugar dos drawbars (o motor usa os mesmos 9 ajustes). Percussao, clique e vazamento sao so do B3 e somem." :
		(m == 0 ? "B3: 9 drawbars, percussao, roda de tons e clique. Leslie com lento, rapido e aceleracao." : LISTS.model[m] + ": drawbars no lugar dos registros, vibrato e Leslie."));
	bl.push(["SECAO", sec, {}, "", 0]);
	bl.push(["DRAWBARS", [], {}, m == 2 ? "farf" : "draw", 540]);
	bl.push(["LESLIE", les, {}, "", 0]);
	bl.push(["VIBRATO", vib, {}, "", 0]);
	if (m == 0)
	{
		bl.push(["PERCUSSAO (so B3)", perc, {}, "", 0]);
		bl.push(["RODA DE TONS", roda, {}, "", 0]);
	}
	bl.push(["CALOR", cal, {}, "", 0]);
	bl.push(["FREIO E MIC", lp, {kind: "prop"}, "", 0]);
	if (m != 0) bl.push(["MODELOS", [], {}, "orgnote", 420]);
	plan = bqPlan(bl, x0, BQG.x1, bqAvail(0), 150, 420);
	bqVizOrgan(g, x0, y, vw, BQG.vz);
	bqVizLive(g, x0 + vw + 10, y, BQG.x1 - x0 - vw - 10, BQG.vz, "NIVEL E LESLIE AO VIVO");
	bqPlanDraw(g, plan, y + BQG.vz + 10);
	bqTierPanel(g, "MACROS · ORGAO " + ["A", "B"][LAYER.org] + " (" + bqMacros([sec, dbs, vib, les, perc]).length + "/8)", bqMacros([sec, dbs, vib, les, perc]), bqCount([sec, dbs, vib, les, perc, roda, cal]));
}

// ---------- EFEITOS: a cadeia de cada camada ----------
const var BQ_CHAINS = [["PIANO A", "Piano"], ["PIANO B", "PianoB"], ["SYNTH A", "Synth"], ["SYNTH B", "SynthB"], ["SYNTH C", "SynthC"],
	["SYNTH D", "SynthD"], ["ORGAO A", "Organ"], ["ORGAO B", "OrganB"], ["MASTER", "Master"]];
const var BQ_FX_NAMES = ["MOD 1", "MOD 2", "AMP / EQ", "COMP", "DELAY", "REVERB"];
inline function bqFxItems(P, k)
{
	if (k == 0) return [[P + "Mod1On", "LIGA", "b"], [P + "Mod1Type", "TIPO", "L:mod1"], [P + "Mod1Rate", "RATE", "hzl"], [P + "Mod1Amount", "QUANTO", "pct"], [P + "ModTrig", "REINICIA NA NOTA", "b"]];
	if (k == 1) return [[P + "Mod2On", "LIGA", "b"], [P + "Mod2Type", "TIPO", "L:mod2"], [P + "Mod2Rate", "RATE", "hzl"], [P + "Mod2Amount", "QUANTO", "pct"]];
	if (k == 2) return [[P + "AmpOn", "LIGA", "b"], [P + "AmpType", "TIPO", "L:amp"], [P + "Drive", "DRIVE", "pct"], [P + "Bass", "GRAVES", "dbr"],
		[P + "Mid", "MEDIOS", "dbr"], [P + "MidFreq", "FREQ. MEDIOS", "hz"], [P + "Treble", "AGUDOS", "dbr"]];
	if (k == 3) return [[P + "CompOn", "LIGA", "b"], [P + "CompAmount", "QUANTO", "pct"], [P + "CompFast", "RAPIDO", "b"]];
	if (k == 4) return [[P + "DelayOn", "LIGA", "b"], [P + "DelayTime", "TEMPO", "ms"], [P + "DelayFeedback", "REPETICOES", "pct"], [P + "DelayMix", "MISTURA", "pct"], [P + "DelayPingPong", "PING-PONG", "b"]];
	return [[P + "ReverbOn", "LIGA", "b"], [P + "ReverbType", "TIPO", "L:reverb"], [P + "ReverbMix", "MISTURA", "pct"], [P + "ReverbColor", "COR", "L:revcol"], [P + "ReverbIR", "IR DA PASTA", "IR"]];
}
const var BQ_FX_MORE = [[["", "FASE", "pct", "90 graus"], ["", "NO TEMPO", "T:", "1/4"]], [["", "LARGURA", "pct", "100 %"], ["", "REALIMENT.", "pct", "40 %"]],
	[["", "Q MEDIOS", "pct", "0.7"], ["", "PRESENCA", "pct", "+2 dB"]], [["", "ATTACK", "pct", "10 ms"], ["", "SIDECHAIN", "T:", "DESL"]],
	[["", "NO TEMPO", "T:", "1/8 pont."], ["", "FILTRO NAS REPET.", "pct", "3 kHz"], ["", "LARGURA", "pct", "70 %"]],
	[["", "TAMANHO", "pct", "2.4 s"], ["", "PRE-DELAY", "pct", "20 ms"], ["", "AMORTECER", "pct", "40 %"], ["", "LARGURA", "pct", "100 %"]]];
inline function bqFxType(P, k)
{
	if (k == 0) return LISTS.mod1[Math.round(bqGet(P + "Mod1Type"))];
	if (k == 1) return LISTS.mod2[Math.round(bqGet(P + "Mod2Type"))];
	if (k == 2) return LISTS.amp[Math.round(bqGet(P + "AmpType"))];
	if (k == 3) return bqGet(P + "CompFast") > 0.5 ? "FAST" : "SLOW";
	if (k == 4) return fmtNum(bqGet(P + "DelayTime"), 0) + " ms";
	return bqGet(P + "ReverbIR") > 0 ? "IR " + fmtNum(bqGet(P + "ReverbIR"), 0) : LISTS.reverb[Math.round(bqGet(P + "ReverbType"))];
}
const var BQ_FX_ON = ["Mod1On", "Mod2On", "AmpOn", "CompOn", "DelayOn", "ReverbOn"];
inline function bqPageFx(g)
{
	local P = BQ_CHAINS[BQ.fxChain][1];
	local x0 = BQ_X0;
	local y = BQ_TOP;
	local plan = {};
	local yb = BQG.h - 56;
	local i = 0;
	local k = 0;
	local sx = 0;
	local sw = Math.floor((BQG.x1 - BQ_X0 - 24 - 150) / 6) - 16;
	local top = 0;
	local on = false;
	local sel = BQ.fxSel;
	local ix = 0;
	local iw = 340;
	local ly = 0;
	local cur = Math.round(bqGet(P + "ReverbIR"));
	local it = bqFxItems(P, sel);
	local it2 = bqFxItems(P, sel == 4 ? 5 : 4);
	local vw = 0;
	local gx0 = 0;
	local gx1 = 0;
	local a = 0.0;
	local seed = 5;
	bqHeader(g, [], 0, "", "", "Cadeia " + BQ_CHAINS[BQ.fxChain][0] + ". Clique num efeito da cadeia para abrir; o botao ON liga e desliga. A ordem e fixa (MOD 1 > MOD 2 > AMP/EQ > COMP > DELAY > REVERB).");
	bqRR(g, x0, y, BQG.x1, y + 150, 7, BQC.panel, BQC.line);
	bqText(g, "CADEIA", x0 + 14, y + 8, 80, 15, true, false, BQC.acc, "left");
	for (i = 0; i < 3; i++)
	{
		bqRR(g, x0 + 100 + i * 96, y + 6, x0 + 188 + i * 96, y + 28, 4, i == 0 ? BQC.red : 0xFF0A0A0A, BQC.line);
		bqText(g, ["SERIE", "PARALELO", "ENVIO"][i], x0 + 100 + i * 96, y + 10, 88, 12, true, false, BQC.txt, "centred");
	}
	bqGrey(g, x0 + 196, y + 4, x0 + 392, y + 30, "");
	sx = x0 + 14;
	for (i = 0; i < 6; i++)
	{
		top = y + 40;
		on = bqGet(P + BQ_FX_ON[i]) > 0.5;
		bqRR(g, sx, top, sx + sw, top + 100, 6, i == sel ? 0xFF3C1216 : 0xFF0C0C0C, i == sel ? 0xFFFFFFFF : BQC.line);
		bqHit(sx, top, sx + sw, top + 100, "fxsel", i, 0);
		bqRR(g, sx + 8, top + 8, sx + 44, top + 28, 3, on ? 0xFFFF3C32 : 0xFF3C1414, 0);
		bqText(g, on ? "ON" : "OFF", sx + 8, top + 12, 36, 11, true, false, BQC.txt, "centred");
		bqHit(sx + 4, top + 4, sx + 48, top + 32, "b", P + BQ_FX_ON[i], BQ_FX_NAMES[i] + " LIGA");
		bqText(g, BQ_FX_NAMES[i], sx + 52, top + 8, sw - 56, 15, true, false, BQC.txt, "left");
		bqText(g, bqFxType(P, i), sx + 52, top + 28, sw - 56, 12, false, true, BQC.txt2, "left");
		for (k = 0; k < 2; k++)
		{
			bqText(g, ["MIX", "SAIDA"][k], sx + 8, top + 52 + k * 20, 44, 11, true, false, 0xFF5A5A60, "left");
			bqRect(g, sx + 52, top + 57 + k * 20, sx + sw - 40, top + 63 + k * 20, 0xFF28282C);
		}
		bqRR(g, sx + sw - 32, top + 54, sx + sw - 8, top + 90, 3, 0xFF1E1E22, BQC.line);
		bqText(g, "S", sx + sw - 32, top + 64, 24, 13, true, false, 0xFF5A5A60, "centred");
		if (i < 5) bqText(g, ">", sx + sw + 3, top + 38, 12, 16, true, false, BQC.txt3, "left");
		sx += sw + 16;
	}
	bqRR(g, sx, y + 40, BQG.x1 - 10, y + 140, 6, 0xFF121214, BQC.line);
	bqText(g, "+ EFEITO", sx, y + 66, BQG.x1 - 10 - sx, 16, true, false, BQC.txt3, "centred");
	bqText(g, "phaser, crusher, comb", sx, y + 92, BQG.x1 - 10 - sx, 12, false, false, BQC.txt3, "centred");
	bqGrey(g, sx, y + 40, BQG.x1 - 10, y + 140, "EM DESENV.");
	bqText(g, "MIX, SAIDA e S (ouvir so este): em desenvolvimento", x0 + 410, y + 10, 600, 12, false, false, BQC.txt3, "left");
	y += 160;
	ix = BQG.x1 - iw;
	plan = bqPlan([[BQ_FX_NAMES[sel] + " (selecionado)", it, {note: "EXISTE"}, "", 0], [BQ_FX_NAMES[sel] + ": MAIS AJUSTES", BQ_FX_MORE[sel], {kind: "prop"}, "", 0],
		[BQ_FX_NAMES[sel == 4 ? 5 : 4], it2, {}, "", 0]], x0, ix - 10, bqAvail(160), 150, 420);
	// IR da pasta: lista dos IRs (o motor grava os nomes em irs.txt)
	bqRR(g, ix, y, BQG.x1, yb, 7, BQC.panel, BQC.line);
	bqText(g, "IR DA PASTA (reverb)", ix + 28, y + 8, iw - 40, 15, true, false, BQC.acc, "left");
	bqLine(g, ix + 8, y + 32, BQG.x1 - 8, y + 32, BQC.line, 1);
	ly = y + 42;
	BQG.irn = Math.floor((yb - ly - 26) / 34);
	// a lista inteira arrasta; as linhas entram depois, por cima, para o clique escolher
	if (IR_NAMES.length >= BQG.irn) bqHit(ix, y + 32, BQG.x1, yb, "irscroll", 0, 0);
	for (i = 0; i < BQG.irn; i++)
	{
		k = BQ.irTop + i;
		if (k > IR_NAMES.length) break;
		bqRR(g, ix + 12, ly, BQG.x1 - 12, ly + 28, 4, k == cur ? 0xFF3C1216 : 0xFF0E0E0E, BQC.line);
		bqText(g, bqIrName(k), ix + 22, ly + 7, iw - 50, 13, false, true, BQC.txt, "left");
		bqHit(ix + 12, ly, BQG.x1 - 12, ly + 28, "ir", k, P);
		ly += 34;
	}
	if (IR_NAMES.length == 0) bqText(g, "Nenhum IR na pasta (C:\\KV\\Biblioteca\\IRs).", ix + 14, ly + 4, iw - 28, 13, false, false, BQC.txt3, "left");
	if (IR_NAMES.length >= BQG.irn) bqText(g, "rolar: arraste a lista", ix + 14, yb - 22, iw - 28, 12, false, false, BQC.txt3, "left");
	y = bqPlanDraw(g, plan, y);
	vw = Math.floor((ix - 20 - x0) / 2);
	bqVizEq(g, x0, y, vw, BQG.vz, "CURVA DO AMP / EQ", P);
	bqVizLive(g, x0 + vw + 10, y, vw, BQG.vz, "NIVEL E FOLGA POR SECAO");
	bqTierPanel(g, "MACROS · EFEITOS " + BQ_CHAINS[BQ.fxChain][0] + " (" + bqMacros([it, it2]).length + "/8)", bqMacros([it, it2]), bqCount([it, it2]));
}

// ---------- AMP · MASTER · MIDI ----------
const var BQ_AMSEC = [["PIANO", "amp e caixa"], ["SYNTH", "amp e caixa"], ["ORGAO", "amp e caixa"], ["MASTER", "fita, trafo, calor"], ["MIDI", "canais e controles"]];
inline function bqPageAmp(g)
{
	local x0 = BQ_X0;
	local y = BQ_TOP;
	local s = ["Piano", "Synth", "Organ"][Math.min(2, BQ.amSec)];
	local vw = Math.floor((BQG.x1 - BQ_X0 - 10) / 2);
	local bl = [];
	local pre = [[s + "RigOn", "LIGA", "b"], [s + "RigPreType", "PRE", "L:pre"], [s + "RigPreDrive", "DRIVE", "pct"], [s + "RigPreTone", "TOM", "pctb"], [s + "RigPreMix", "MISTURA", "pct"]];
	local amp = [[s + "RigAmpType", "GABINETE", "L:cab"], [s + "RigAmpGain", "GANHO", "pct"], [s + "RigAmpMix", "MISTURA", "pct"], [s + "RigCabIR", "IR DA CAIXA", "CAB"]];
	local mic = [[s + "RigMicType", "MICROFONE", "L:mic"], [s + "RigMicPos", "CENTRO / BORDA", "pct"], [s + "RigMicMix", "MISTURA", "pct"], [s + "RigLevel", "VOLUME", "dbr"]];
	local mas = [["MasterGain", "VOLUME GERAL", "db"], ["MasterFxOn", "EFEITOS DO MASTER", "b"], ["EffectsOn", "TODOS OS EFEITOS", "b"], ["Transpose", "TRANSPOSE", "semi"], ["MasterWarmth", "CALOR", "pct"]];
	local tape = [["TapeOn", "FITA", "b"], ["TapeSpeedMode", "VELOCIDADE", "L:tape"], ["TapeDrive", "DRIVE", "dbr"], ["TapeMix", "MISTURA", "pct"], ["TrafoOn", "TRAFO", "b"], ["TrafoDrive", "DRIVE TRAFO", "dbr"]];
	local q = [["OversampleMode", "SOBRE- AMOSTRAGEM", "L:os"], ["SynthFilterQuality", "FILTRO SYNTH", "L:qual"], ["TempoBpm", "TEMPO", "bpm"]];
	local mono = [["MasterMonoOn", "MONO", "b"], ["MasterBassMonoHz", "GRAVE MONO", "hzd"]];
	local mid = [["MidiMulti", "MULTI CANAL", "b"], ["MidiChPiano", "CANAL PIANO", "ch"], ["MidiChSynth", "CANAL SYNTH", "ch"], ["MidiChOrgan", "CANAL ORGAO", "ch"]];
	local acc = [["AcceptSustain", "SUSTAIN", "b"], ["AcceptPbMod", "PITCH / MOD", "b"], ["AcceptAftertouch", "AFTERTOUCH", "b"], ["AcceptExpression", "EXPRESSAO", "b"]];
	local all = [];
	if (BQ.amSec < 3)
	{
		bqHeader(g, [], 0, "", "", "AMP da secao " + BQ_AMSEC[BQ.amSec][0] + ": pre, gabinete e microfone, depois da cadeia de efeitos. As escolhas de fabrica ficam no EDITAR da secao.");
		bl = [["PRE-AMPLIFICADOR", pre, {}, "", 0], ["GABINETE", amp, {}, "", 0], ["MICROFONE E SAIDA", mic, {}, "", 0],
			["POSICAO DO MIC NA CAIXA", [["", "DISTANCIA", "pct", "15 cm"], ["", "ANGULO", "pct", "30 graus"], ["", "SALA", "pct", "20 %"]], {kind: "prop"}, "", 0]];
		y = bqPlanDraw(g, bqPlan(bl, x0, BQG.x1, bqAvail(0), 150, 640), y);
		bqVizEq(g, x0, y, vw, BQG.vz, "CURVA DO EQ DA CADEIA " + BQ_AMSEC[BQ.amSec][0], s);
		bqVizLive(g, x0 + vw + 10, y, vw, BQG.vz, "NIVEL DEPOIS DO AMP");
		all = [pre, amp, mic];
	}
	else if (BQ.amSec == 3)
	{
		bqHeader(g, [], 0, "", "", "MASTER: volume geral, fita, trafo e calor no fim de tudo. SOBREAMOSTR. e FILTRO SYNTH trocam qualidade por CPU. MONO e GRAVE MONO para PA de um cabo.");
		bl = [["MASTER", mas, {}, "", 0], ["QUALIDADE E TEMPO", q, {}, "", 0], ["MONO", mono, {}, "", 0], ["FITA E TRAFO", tape, {}, "", 0],
			["LIMITADOR", [["", "TETO", "pct", "-0.3 dB"], ["", "SOLTURA", "pct", "80 ms"]], {kind: "prop"}, "", 0]];
		y = bqPlanDraw(g, bqPlan(bl, x0, BQG.x1, bqAvail(0), 150, 640), y);
		bqVizKeys(g, x0, y, vw, BQG.vz, "TECLADO: FAIXA DE CADA SECAO");
		bqVizLive(g, x0 + vw + 10, y, vw, BQG.vz, "NIVEL DO MASTER");
		all = [mas, q, mono, tape];
	}
	else
	{
		bqHeader(g, [], 0, "", "", "MIDI: um canal so (todas as secoes juntas) ou MULTI CANAL, cada secao no seu. Os botoes ACEITA deixam passar cada tipo de controle.");
		bl = [["CANAIS", mid, {}, "", 0], ["ACEITA", acc, {}, "", 0],
			["APRENDER CONTROLE (MIDI LEARN)", [["", "CONTROLE", "T:", "CC 74"], ["", "DESTINO", "T:", "CORTE"], ["", "FAIXA", "pct", "0-100 %"]], {kind: "prop"}, "", 0]];
		y = bqPlanDraw(g, bqPlan(bl, x0, BQG.x1, bqAvail(0), 150, 640), y);
		bqVizKeys(g, x0, y, BQG.x1 - x0, BQG.vz, "TECLADO: FAIXA DE CADA SECAO");
		all = [mid, acc];
	}
	bqTierPanel(g, "MACROS · " + BQ_AMSEC[BQ.amSec][0] + " (" + bqMacros(all).length + "/8)", bqMacros(all), bqCount(all));
}

// ---------- janela por cima (blocos fechados que abrem com um clique) ----------
inline function bqPopItems(key)
{
	local L = ["A", "B"];
	local a = [];
	local i = 0;
	if (key == "ring") return BQI_RING;
	if (key == "voz") return BQI_VOZ;
	if (key == "pnolay")
	{
		for (i = 0; i < 2; i++) a.push(["PianoLayer" + L[i] + "On", "CAMADA " + L[i], "b"]);
		for (i = 0; i < 2; i++) a.push(["PianoLayer" + L[i] + "Gain", "VOLUME " + L[i], "db"]);
		return a;
	}
	return [];
}
inline function bqPopup(g)
{
	local it = bqPopItems(BQ.pop);
	local c = Math.min(6, it.length);
	local w = c * 124 + 20;
	local rows = Math.ceil(it.length / c);
	local h = 44 + rows * BQ_CH;
	local x = (BQ_X0 + BQG.x1) / 2 - w / 2;
	local y = Math.floor((BQG.h - h) / 2);
	BQG.cw = 124;
	BQG.ch = BQ_CH;
	BQG.oy = 0;
	g.setColour(0x99000000);
	g.fillRect(bqA(0, 0, BQG.w, BQG.h));
	BqPanel.data.hits.clear();
	bqHit(0, 0, BQG.w, BQG.h, "popclose", 0, 0);
	bqRR(g, x - 6, y - 6, x + w + 6, y + h + 6, 10, 0xFF000000, 0xFFFFFFFF);
	bqBlock(g, x, y, BQ.popTitle + "   (clique fora para fechar)", it, c, {});
}

// ---------- desenho da tela ----------
BqPanel.setPaintRoutine(function(g)
{
	this.data.hits.clear();
	VIVO.vis.clear();
	BQG.oy = 0;
	BQ.lab = {};
	BQ.pageParams.clear();
	if (BQ.tab == 0) { bqFrame(g, "MODELOS DO PIANO", BQ_PMODELS, Math.round(bqGet("PianoModel")), "pmodel"); bqPagePiano(g); }
	else if (BQ.tab == 1) { bqFrame(g, "MODELOS DO ORGAO", BQ_OMODELS, Math.round(bqGet("OrganModel")), "omodel"); bqPageOrgan(g); }
	else if (BQ.tab == 2) { bqFrame(g, "MOTORES DO SYNTH", bqMotors(), Math.round(bqGet("OscMode")), "motor"); bqPageSynthSom(g); }
	else if (BQ.tab == 3) { bqFrame(g, "MOTORES DO SYNTH", bqMotors(), Math.round(bqGet("OscMode")), "motor"); if (BQ.arp && bqHas("ArpStepNotes1")) bqPageArp(g); else bqPageMov(g); }
	else if (BQ.tab == 4) { bqFrame(g, "MOTORES DO SYNTH", bqMotors(), Math.round(bqGet("OscMode")), "motor"); bqPageSaida(g); }
	else if (BQ.tab == 5) { bqFrame(g, "CADEIAS DE EFEITO", BQ_CHAINS, BQ.fxChain, "chain"); bqPageFx(g); }
	else { bqFrame(g, "SECAO", BQ_AMSEC, BQ.amSec, "amsec"); bqPageAmp(g); }
	if (BQ.pop != "") bqPopup(g);
	// canto de arrastar (três riscos), como no Stage
	for (d in [7, 13, 19]) bqLine(g, BQG.w - 4, BQG.h - d - 1, BQG.w - d - 1, BQG.h - 4, 0xFFC8C8CE, 2);
	bqHit(BQG.w - 34, BQG.h - 34, BQG.w, BQG.h, "grip", 0, 0);
	BqCpu.set("visible", BQ.pop == ""); // com uma lista aberta, a página escurece inteira
	BqCpu.repaint();
	if (isDefined(HOOK.visores)) HOOK.visores(); // o visor ao vivo que não é desta página sai junto com o desenho antigo
});

// ---------- ações ----------
// muda pelo nome completo (com o prefixo da camada), sem passar pelo layerName: é o que o
// DESFAZER, o A/B e o COLAR usam (a camada escolhida pode ter mudado desde então)
inline function bqSetRaw(full, v)
{
	local i = KVP[full];
	local r = [];
	local x = 0.0;
	if (!isDefined(i)) return;
	r = KVP_RANGE[i];
	x = Math.range(v, r[0], r[1]);
	kvValues[i - KVP_OFFSET] = x;
	KV.setAttribute(i, x);
	if (!KV_BULK.on) KVState.setValue(kvValues);
}
inline function bqGetRaw(full) { return kvValues[KVP[full] - KVP_OFFSET]; }
// o piano da camada A na tela é o do modelo que está valendo (o DESFAZER e o A/B também mudam o modelo)
inline function bqPianoSync()
{
	local m = Math.round(kvGet("PianoModel"));
	local j = 0;
	if (pianoIndex >= 0 && pianoIndex < PIANOS.length && PIANOS[pianoIndex].model == m) return;
	if (m > 0) j = m - 1;
	else j = BQ.pnoAcu;
	if (j < 0 || j >= PIANOS.length || PIANOS[j].model != m) return;
	if (pianoIndex >= 0 && pianoIndex < PIANOS.length && PIANOS[pianoIndex].model == 0) BQ.pnoAcu = pianoIndex;
	pianoIndex = j;
	PNO_PEND.a = false;
	if (m == 0) loadPianoPath(PIANOS[j].path);
	else pianoPathSet("");
	NAMES.pnoA = PIANOS[j].nome;
	saveNames();
	HOOK.pianoLayer();
}
inline function bqAfterChange()
{
	bqPianoSync();
	syncSynthPanel();
	syncOrganPanel();
	updateScreens();
}
inline function bqMsg(t)
{
	BQ.msg = t;
	BQ.msgT = 8;
}
inline function bqUndo(redo)
{
	local st = redo ? BQ.redo : BQ.undo;
	local e = [];
	local n = 0;
	local grupo = -1;
	if (st.length == 0) return;
	// uma mexida no desenho do arpejo muda vários valores com o mesmo número de grupo: volta tudo junto
	KV_BULK.on = true;
	while (st.length > 0)
	{
		e = st[st.length - 1];
		if (n > 0 && (e.length < 4 || e[3] != grupo)) break;
		st.removeElement(st.length - 1);
		bqSetRaw(e[0], redo ? e[2] : e[1]);
		if (redo) BQ.undo.push(e);
		else BQ.redo.push(e);
		n++;
		if (e.length < 4) break;
		grupo = e[3];
	}
	KV_BULK.on = false;
	KVState.setValue(kvValues);
	bqAfterChange();
}
// A/B: duas versões do som inteiro para comparar
inline function bqAB(n)
{
	local i = 0;
	local cur = [];
	local o = [];
	if (n == BQ.ab) return;
	for (i = 0; i < kvValues.length; i++) cur.push(kvValues[i]);
	BQ.abStore[BQ.ab] = cur;
	BQ.ab = n;
	o = BQ.abStore[n];
	if (!isDefined(o) || o == 0) { bqMsg("B guardou uma copia do som; mexa a vontade e volte para A."); return; }
	KV_BULK.on = true;
	for (i = 0; i < o.length; i++)
		if (o[i] != kvValues[i]) { kvValues[i] = o[i]; KV.setAttribute(i + KVP_OFFSET, o[i]); }
	KV_BULK.on = false;
	KVState.setValue(kvValues);
	bqAfterChange();
}
// troca de modelo do piano ou do órgão: volta os IRs do motor escolhido, como no STAGE, e o
// DESFAZER devolve tudo junto
inline function bqModelo(p, v, sec)
{
	local ps = [p, sec + "RigCabIR", sec == "Piano" ? "PianoBodyIR" : "LeslieIR"];
	local o = [];
	local i = 0;
	if (Math.round(kvGet(p)) == v) return;
	for (i = 0; i < 3; i++) o.push(kvGet(ps[i]));
	BQ.grupo = BQ.grupo + 1;
	kvSet(p, v);
	if (sec == "Piano" || LAYER.org == 0) irRecall(sec);
	for (i = 0; i < 3; i++)
		if (kvGet(ps[i]) != o[i]) bqUndoAdd([layerName(ps[i]), o[i], kvGet(ps[i]), BQ.grupo]);
	BQ.redo.clear();
	bqAfterChange();
}
// ---------- escala do Scala (.scl) para a cauda e o armário ----------
// número escrito no .scl ("701.955", "-3.5", "100."): só com parseInt, que o HISE tem
inline function scalaNum(t)
{
	local s = t.trim();
	local neg = s.indexOf("-") == 0;
	local p = 0;
	local a = "";
	local b = "";
	local r = 0.0;
	if (neg || s.indexOf("+") == 0) s = s.substring(1, s.length);
	p = s.indexOf(".");
	a = p >= 0 ? s.substring(0, p) : s;
	b = p >= 0 ? s.substring(p + 1, s.length) : "";
	r = a.length > 0 ? parseInt(a) : 0;
	if (b.length > 0) r += parseInt(b) / Math.pow(10, b.length);
	return neg ? -r : r;
}
// lê um .scl: {ok, d} com os 12 desvios (cents, do Dó ao Si, contra o temperamento igual),
// ou {ok: false, msg} com o motivo de não servir
inline function scalaLer(txt)
{
	local ls = txt.split("\n");
	local i = 0;
	local l = "";
	local k = -1;
	local n = 0;
	local c = 0.0;
	local q = [];
	local d = [0.0];
	for (i = 0; i < ls.length; i++)
	{
		l = ls[i].trim();
		if (l.indexOf("!") == 0) continue;
		k++;
		if (k == 0) continue;
		// primeira palavra da linha (o resto pode ser comentário)
		if (l.indexOf(" ") > 0) l = l.substring(0, l.indexOf(" "));
		if (l.indexOf("\t") > 0) l = l.substring(0, l.indexOf("\t"));
		if (k == 1)
		{
			n = parseInt(l);
			if (n != 12) return {ok: false, msg: "o arquivo tem " + n + " notas; so escalas de 12 notas servem no piano"};
			continue;
		}
		if (l == "") continue;
		if (l.indexOf(".") >= 0) c = scalaNum(l);
		else
		{
			q = l.split("/");
			if (scalaNum(q[0]) <= 0 || (q.length > 1 && scalaNum(q[1]) <= 0)) return {ok: false, msg: "um intervalo do arquivo nao e um numero"};
			c = 1200 * Math.log(scalaNum(q[0]) / (q.length > 1 ? scalaNum(q[1]) : 1)) / Math.log(2);
		}
		if (d.length < 12) d.push(c - 100 * d.length);
		else if (Math.abs(c - 1200) > 0.5) return {ok: false, msg: "a escala nao fecha na oitava"};
	}
	if (n != 12 || d.length != 12) return {ok: false, msg: "o arquivo tem " + n + " notas; so escalas de 12 notas servem no piano"};
	for (i = 0; i < 12; i++) if (Math.abs(d[i]) > 100) return {ok: false, msg: "uma nota sai mais de 100 cents do temperamento igual"};
	return {ok: true, d: d};
}
// põe a escala no temperamento SCALA (com desfazer, como qualquer ajuste)
inline function scalaAplica(txt, nome)
{
	local r = scalaLer(txt);
	local i = 0;
	if (!r.ok) { bqMsg("ESCALA .SCL: " + r.msg + "."); return false; }
	for (i = 0; i < 12; i++) bqSet("PianoTemperCents" + i, Math.round(r.d[i] * 100) / 100);
	bqSet("PianoTemper", 7);
	BQ.scala = nome.toUpperCase();
	bqAfterChange();
	bqMsg("ESCALA .SCL: " + nome + " aberta no temperamento SCALA.");
	return true;
}
inline function bqScalaAbre()
{
	FileSystem.browse(FileSystem.getFolder(FileSystem.UserHome), false, "*.scl", function(f)
	{
		if (!isDefined(f) || !f.isFile()) return;
		scalaAplica(f.loadAsString(), f.toString(1));
		BqPanel.repaint();
	});
}

// piano: modelo 0 = o piano da biblioteca (o último acústico, ou o primeiro da lista), 1..6 =
// modelagens. Vale sempre para a camada A: a B só toca pianos de amostras
inline function bqPianoModel(m)
{
	local j = 0;
	local i = pianoIndex;
	if (LAYER.pno == 1) bqMsg("O modelo e o da camada A (a B toca so pianos de amostras).");
	if (Math.round(kvGet("PianoModel")) == m) return;
	if (i >= 0 && i < PIANOS.length && PIANOS[i].model == 0) BQ.pnoAcu = i;
	if (m == 0)
	{
		if (BQ.pnoAcu >= PIANOS.length || (BQ.pnoAcu >= 0 && PIANOS[BQ.pnoAcu].model != 0)) BQ.pnoAcu = -1;
		for (j = 0; j < PIANOS.length; j++) if (BQ.pnoAcu < 0 && PIANOS[j].model == 0) BQ.pnoAcu = j;
		if (BQ.pnoAcu < 0) { bqMsg("Nenhum piano acustico na biblioteca."); return; }
	}
	bqModelo("PianoModel", m, "Piano");
}
// seletor: anda um passo (com volta) dentro da faixa
inline function bqStep(p, u, dir)
{
	local r = bqRange(p);
	local v = Math.round(bqGet(p));
	local n = bqSelN(p, u);
	if (u == "FMSET") { bqSet(p, (v + dir * 8 + 128) % 128); return; }
	v = r[0] + (v - r[0] + dir + n) % n;
	// corpo do piano: não há IR de fábrica (1)
	if (u == "BODY" && v == 1) v = n > 2 ? (dir > 0 ? 2 : 0) : 0;
	if (p == "PianoModel") { bqPianoModel(v); return; }
	if (p == "OrganModel") { bqModelo("OrganModel", v, "Organ"); return; }
	bqSet(p, v);
	if (p == "OscMode" || p == "Waveform" || p == "FilterType") bqAfterChange();
}
const var BQ_KEEP = {"OscMode": 1, "Waveform": 1, "Wavetable": 1, "OrganModel": 1, "PianoModel": 1, "LfoDest": 1, "FmPatch": 1};
inline function bqRestorePage()
{
	for (p in BQ.pageParams)
		if (!isDefined(BQ_KEEP[p]) && bqHas(p)) bqSet(p, bqRange(p)[2]);
	bqAfterChange();
	bqMsg("Ajustes desta pagina voltaram ao padrao (motor, modelo e tabela ficaram).");
}
inline function bqLayerSel(kind, i)
{
	if (kind == "syn") selectLayer("Synth", i);
	else if (kind == "pno") selectLayer("Piano", i);
	else selectLayer("Organ", i);
}
inline function bqHitAt(x, y)
{
	local hs = BqPanel.data.hits;
	local i = 0;
	for (i = hs.length - 1; i >= 0; i--)
		if (x >= hs[i][0] && x < hs[i][2] && y >= hs[i][1] && y < hs[i][3]) return hs[i];
	return 0;
}
inline function bqSelect(p, u)
{
	BQ.sel = {p: p, label: isDefined(BQ.lab[p]) ? BQ.lab[p] : p, block: BQ_TABS[BQ.tab], u: u};
}
// BUSCAR: texto digitado procura nos nomes dos ajustes das páginas já abertas
const var BqFind = Content.addLabel("BqFind", 0, 0);
BqFind.set("parentComponent", "BqPanel");
inline function bqFindPos() { BqFind.setPosition((BQG.w - 404) * BQS + 2, BQOY + 72 * BQS + 2, 200 * BQS - 4, 32 * BQS - 4); }
bqFindPos();
// o número da CPU muda o tempo todo: fica num painel só dele, para não redesenhar a página inteira
const var BqCpu = Content.addPanel("BqCpu", 0, 0);
BqCpu.set("parentComponent", "BqPanel");
BqCpu.set("saveInPreset", false);
BqCpu.set("enabled", false); // o clique passa para a BOUTIQUE
BqCpu.set("opaque", true);
BqCpu.setPaintRoutine(function(g)
{
	g.fillAll(0xFF080808);
	bqCpu(g, 6, 6);
});
inline function bqCpuPos() { BqCpu.setPosition(Math.round((BQG.w - 244) * BQS), Math.round(BQOY + 16 * BQS), Math.round(108 * BQS), Math.round(32 * BQS)); }
bqCpuPos();
BqFind.set("editable", true);
BqFind.set("saveInPreset", false);
BqFind.set("text", "");
BqFind.set("fontSize", 12);
BqFind.set("textColour", 0xFFFAFAFA);
BqFind.set("bgColour", 0xFF060606);
BqFind.set("visible", false);
inline function onBqFind(component, value)
{
	local q = component.get("text").toUpperCase();
	local best = "";
	component.set("visible", false);
	if (q == "") return;
	for (p in BQ.where)
		if (best == "" && (BQ.labAll[p].toUpperCase().indexOf(q) >= 0 || p.toUpperCase().indexOf(q) >= 0)) best = p;
	if (best == "") { bqMsg("BUSCAR: nada com \"" + q + "\" nas paginas ja abertas."); BqPanel.repaint(); return; }
	BQ.tab = BQ.where[best];
	BQ.sel = {p: best, label: BQ.labAll[best], block: BQ_TABS[BQ.tab], u: BQ.unit[best]};
	bqMsg("BUSCAR: " + BQ.labAll[best] + " (" + BQ_TABS[BQ.tab] + ")");
	BqPanel.repaint();
}
BqFind.setControlCallback(onBqFind);
// ---------- tamanho da janela ----------
// A Boutique se arruma sozinha: a janela pode ter qualquer proporção. Aqui a janela de pw x ph
// pontos da tela vira o tamanho da interface (Content.setWidth / setHeight) e o zoom. A interface
// nunca fica mais estreita que a do Stage (1540). Janela larga: os blocos cabem em menos fileiras,
// a interface fica mais baixa (até 1000) e o zoom, e com ele as letras, sobe.
inline function bqTamanho(w, h)
{
	BQG.iw = w;
	BQG.ih = h;
	BQG.w = w / BQS;
	BQG.h = Math.floor(h / BQS);
	BQG.x1 = BQG.w - 320;
	BqPanel.setPosition(0, 0, w, h);
	bqFindPos();
	bqCpuPos();
	Content.setWidth(w);
	Content.setHeight(h);
}
inline function bqJanela(pw, ph)
{
	local area = Content.getScreenBounds(false);
	local w = Math.range(pw, 770, Math.max(770, area[2] - 16));
	local h = Math.range(ph, 500, Math.max(500, area[3] - 48));
	local base = KV_UI_W / KV_UI_H;
	local z = 1.0;
	if (w / h <= base) z = w / KV_UI_W;
	else z = h / (KV_UI_H - 236 * Math.min(1.0, (w / h - base) / 0.55));
	z = Math.range(z, 0.5, 2.0);
	BQG.jw = w;
	BQG.jh = h;
	bqTamanho(Math.round(Math.max(KV_UI_W, w / z)), Math.round(Math.range(h / z, 1000, 1800)));
	if (Math.abs(z - Settings.getZoomLevel()) > 0.001) Settings.setZoomLevel(z);
}
inline function bqClose()
{
	// o Stage volta com o tamanho que tinha
	bqTamanho(KV_UI_W, KV_UI_H);
	// (se ela abriu maximizada e a janela voltou ao normal, sem passar do que cabe na tela)
	Settings.setZoomLevel(Math.min(BQG.zs, KV_ZOOM_FIT));
	BqPanel.stopTimer();
	BqPanel.set("visible", false);
	BqFind.set("visible", false);
	settingsSave(); // os ajustes de MIDI ficam no arquivo do SETTINGS, não no programa
	if (editPage != "") editOpen(editPage);
	else syncPainel();
}

inline function bqClick(h, x)
{
	local t = h[4];
	local a = h[5];
	local b = h[6];
	local n = 0;
	local f = 0;
	if (t == "k" || t == "s" || t == "b") bqSelect(a, t == "b" ? "pct" : b);
	if (t == "k") { BQ.drag = {on: true, p: a, u: b, f0: bqFrac(a, b, bqGet(a)), v0: bqGet(a)}; return; }
	if (t == "s") { bqStep(a, b, x < (h[0] + h[2]) / 2 ? -1 : 1); return; }
	if (t == "b") { bqSet(a, bqGet(a) > 0.5 ? 0 : 1); bqAfterChange(); return; }
	if (t == "tab") { BQ.tab = a; BQ.pop = ""; BQ.arp = false; return; }
	if (t == "arpabre") { ardAbre(); return; }
	if (t.indexOf("ar") == 0 && t.length == 3) { ardClick(t, a, b, x); return; }
	if (t == "motor") { bqSet("OscMode", a); bqAfterChange(); return; }
	if (t == "pmodel") { bqPianoModel(a); return; }
	if (t == "scala") { bqScalaAbre(); return; }
	if (t == "omodel") { bqModelo("OrganModel", a, "Organ"); return; }
	if (t == "chain") { BQ.fxChain = a; return; }
	if (t == "amsec") { BQ.amSec = a; return; }
	if (t == "fxsel") { BQ.fxSel = a; return; }
	if (t == "layer") { bqLayerSel(b, a); return; }
	if (t == "inst") { n = SYN_INST.length; synSetInst((SYN_ED.inst[LAYER.syn] + a + n) % n); return; }
	if (t == "prog") { f = ARROW["Screen_1_L2"]; f(a); BQ.undo.clear(); BQ.redo.clear(); return; }
	if (t == "back") { bqClose(); return; }
	if (t == "undo") { bqUndo(false); return; }
	if (t == "redo") { bqUndo(true); return; }
	if (t == "ab") { bqAB(a); return; }
	if (t == "copy")
	{
		BQ.clip = {};
		for (p in BQ.pageParams) BQ.clip[layerName(p)] = bqGetRaw(layerName(p));
		BQ.clipTab = BQ.tab;
		bqMsg("Copiado: os ajustes desta pagina. Troque a camada (ou a cadeia) e COLAR.");
		return;
	}
	if (t == "paste")
	{
		if (BQ.clipTab != BQ.tab) { bqMsg("COLAR: copie esta mesma pagina antes."); return; }
		for (p in BQ.pageParams) if (!isDefined(BQ_KEEP[p]) && isDefined(BQ.clip[layerName(p)])) bqSet(p, BQ.clip[layerName(p)]);
		bqAfterChange();
		return;
	}
	if (t == "find") { BqFind.set("visible", true); BqFind.grabFocus(); return; }
	if (t == "etier") { BQ.editTier = !BQ.editTier; return; }
	if (t == "tier") { bqMsg("Trocar o tier de um ajuste: em desenvolvimento (hoje vem do motor)."); return; }
	if (t == "dev") { BQ.dev = !BQ.dev; return; }
	if (t == "def") { if (bqHas(BQ.sel.p)) { bqSet(BQ.sel.p, bqRange(BQ.sel.p)[2]); bqAfterChange(); } return; }
	if (t == "save")
	{
		if (BQ.tab >= 2 && BQ.tab <= 4) { if (saveUserSound("syn")) bqMsg("Gravado como " + NAMES.syn[LAYER.syn] + "."); else bqMsg("Nao gravou: confira o disco."); }
		else if (BQ.tab == 1) { if (saveUserSound("org")) bqMsg("Gravado como " + NAMES.org[LAYER.org] + "."); else bqMsg("Nao gravou: confira o disco."); }
		else bqMsg("Gravar som: so no synth e no orgao. Para o resto, SALVAR NO PROGRAMA.");
		return;
	}
	if (t == "store")
	{
		// grava pelo caminho do Stage: fecha a Boutique e o EDITAR, e a tela pede o número
		bqClose();
		EditPanel.stopTimer();
		EditPanel.set("visible", false);
		editPage = "";
		storeStart("");
		return;
	}
	if (t == "undoall") { while (BQ.undo.length > 0) bqUndo(false); return; }
	if (t == "restore") { bqRestorePage(); return; }
	if (t == "palco") { BQ.palco = !BQ.palco; return; }
	if (t == "alg") { n = Math.round(bqGet("Wavetable")); bqSet("Wavetable", Math.floor(n / 8) * 8 + a); return; }
	if (t == "oprow") { BQ.op = BQ.op == a ? 0 : a; return; }
	if (t == "aba") { bqSet(a, bqGet(a) >= 4 ? 0 : 8); bqAfterChange(); return; }
	// lista de IRs: arrastar rola, soltar sem arrastar escolhe a linha
	if (t == "ir" || t == "irscroll") { BQ.drag = {on: true, p: "", u: "ir", f0: BQ.irTop, v0: 0, ir: t == "ir" ? a : -1, cad: b, andou: false}; return; }
	if (t == "pop")
	{
		if (a == "go3") { BQ.tab = 3; return; }
		BQ.pop = a;
		BQ.popTitle = b;
		return;
	}
	if (t == "popclose") { BQ.pop = ""; return; }
}
BqPanel.setMouseCallback(function(event)
{
	var x = event.x / BQS;
	var y = (event.y - BQOY) / BQS;
	var h = 0;
	var d = BQ.drag;
	var v = 0.0;
	var full = "";
	var z = Settings.getZoomLevel();
	// no HISE o duplo clique é um evento à parte, que chega depois dos dois cliques
	if (event.doubleClick)
	{
		h = bqHitAt(x, y);
		if (h == 0) return;
		if (h[4] == "grip") { bqJanela(KV_UI_W * BQG.zs, KV_UI_H * BQG.zs); BQG.jw = 0; }
		else if (h[4] == "k") { bqSelect(h[5], h[6]); bqSet(h[5], bqRange(h[5])[2]); bqAfterChange(); }
		else if (h[4] == "arv")
		{
			BQ.my = y;
			BQ.mdbl = true;
			bqClick(h, x);
			BQ.mdbl = false;
			if (BQ.drag.on) ardSolta(BQ.drag);
			BQ.drag = {on: false, p: "", u: "", f0: 0.0, v0: 0.0};
		}
		this.repaint();
		return;
	}
	if (event.clicked)
	{
		BQ.drag = {on: false, p: "", u: "", f0: 0.0, v0: 0.0};
		h = bqHitAt(x, y);
		BQ.my = y;
		// canto: arrastar guarda a distância do mouse ao canto (duplo clique volta ao tamanho do Stage)
		if (h != 0 && h[4] == "grip") BQ.drag = {on: true, p: "", u: "grip", f0: (BQG.iw - event.x) * z, v0: (BQG.ih - event.y) * z};
		else if (h != 0) bqClick(h, x);
		this.repaint();
		return;
	}
	if (event.drag && d.on)
	{
		if (d.u == "grip")
		{
			// a janela segue o mouse, na largura e na altura, e a tela se arruma de novo
			x = event.x * z + d.f0;
			y = event.y * z + d.v0;
			if (Math.abs(x - BQG.iw * z) + Math.abs(y - BQG.ih * z) >= 8) { bqJanela(x, y); this.repaint(); }
			return;
		}
		if (d.u == "ard") { ardDrag(d, x, y); this.repaint(); return; }
		if (d.u == "ir")
		{
			if (!d.andou && Math.abs(event.dragY) < 6) return;
			BQ.drag.andou = true;
			BQ.irTop = Math.range(Math.round(d.f0 - event.dragY / (34 * BQS)), 0, Math.max(0, IR_NAMES.length + 1 - BQG.irn));
			this.repaint();
			return;
		}
		v = bqFromFrac(d.p, d.u, d.f0 - event.dragY / ((event.shiftDown ? 800 : 200) * BQS));
		if (v != bqGet(d.p)) { kvSet(d.p, v); this.repaint(); }
		return;
	}
	if (event.mouseUp && d.on)
	{
		if (d.u == "ard") ardSolta(d);
		if (d.u == "ir" && !d.andou && d.ir >= 0)
		{
			bqSet(d.cad + "ReverbIR", d.ir);
			if (d.ir > 0) bqSet(d.cad + "ReverbOn", 1);
		}
		if (d.p != "" && bqGet(d.p) != d.v0)
		{
			full = layerName(d.p);
			bqUndoAdd([full, d.v0, bqGet(d.p)]);
			BQ.redo.clear();
			bqAfterChange();
		}
		BQ.drag = {on: false, p: "", u: "", f0: 0.0, v0: 0.0};
		this.repaint();
	}
});

// CPU, mensagens e o que mudou fora daqui (painel do Stage, MIDI): redesenha só quando muda
BqPanel.setTimerCallback(function()
{
	var s = 0.0;
	var j = 0;
	var c = Engine.getCpuUsage();
	for (j = 0; j < kvValues.length; j++) s += kvValues[j] * (1 + (j % 7));
	if (BQ.msgT > 0) { BQ.msgT = BQ.msgT - 1; if (BQ.msgT == 0) { BQ.msg = ""; s += 0.5; } }
	if (!BQ.palco && Math.abs(c - BQ.cpu) >= 1.0) { BQ.cpu = c; BqCpu.repaint(); }
	if (s != BQ.sum)
	{
		BQ.sum = s;
		this.repaint();
	}
});



// abre a Boutique na aba da página do EDITAR em que você está
const var BQ_FROM_EDIT = {"piano": 0, "ep": 0, "clav": 0, "organ": 1, "synth": 2, "synthx": 2, "synthc": 2, "synthm": 3, "master": 6};
inline function bqOpen(tab)
{
	BQ.tab = tab;
	BQ.pop = "";
	BQ.arp = false;
	BQ.undo.clear();
	BQ.redo.clear();
	BQ.abStore = [0, 0];
	BQ.ab = 0;
	if (IR_NAMES.length == 0) loadIrNames();
	if (WT_NAMES.length == 0) loadWtNames();
	if (IR_LISTS[0].items.length == 0) irLoad(0);
	if (IR_LISTS[2].items.length == 0) irLoad(2);
	// abre com a última janela escolhida nesta sessão (na primeira vez, a do Stage)
	BQG.zs = Settings.getZoomLevel();
	if (BQG.jw > 0) bqJanela(BQG.jw, BQG.jh);
	else bqTamanho(KV_UI_W, KV_UI_H);
	BqPanel.set("visible", true);
	BqPanel.repaint();
	BqPanel.startTimer(500);
	EditPanel.stopTimer(); // atrás da BOUTIQUE ele não aparece; ao voltar, o editOpen liga de novo
}
// o botão ABRIR BOUTIQUE é criado no KVMotor.js, com o resto do rodapé do EDITAR
inline function onBqOpenBtn(component, value)
{
	if (value < 0.5) return;
	bqOpen(isDefined(BQ_FROM_EDIT[editPage]) ? BQ_FROM_EDIT[editPage] : 2);
}
BqOpenBtn.setControlCallback(onBqOpenBtn);

// ---------- ao vivo: luzes do STAGE e visores da BOUTIQUE ----------
// Só a tela aberta anima. O modo diz ao motor o que montar: 1 = luzes do STAGE; 10 a 13 = camada do synth;
// 14 = synth inteiro; 20 = piano; 30 = órgão; 40 = saída; 0 = nada (MODO PALCO).
const var VIVO_DT = 0.033;
const var VIVO_RB = VIVO.novo ? Synth.getDisplayBufferSource("HardcodedMasterFX1").getDisplayBuffer(0) : 0;
const var LUZ = {livre: [true, true, true, true, true, true, true, true], fila: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], pico: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], segura: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]};
const var LUZ_ON = [["PianoOn", "PianoLayerAOn"], ["PianoOn", "PianoLayerBOn"], ["SynthOn", "SynthLayerAOn"], ["SynthOn", "SynthLayerBOn"],
	["SynthOn", "SynthLayerCOn"], ["SynthOn", "SynthLayerDOn"], ["OrganOn", "OrganLayerAOn"], ["OrganOn", "OrganLayerBOn"]];
// barrinha laranja: segura meio segundo e cai 6,5 luzes por segundo; com a camada desligada, 3 (bem devagar)
const var LUZ_SEGURA = 0.5;
const var LUZ_CAI = 6.5;
const var LUZ_CAI_OFF = 3.0;

inline function luzLigada(i) { return kvValues[KVP[LUZ_ON[i][0]] - KVP_OFFSET] > 0.5 && kvValues[KVP[LUZ_ON[i][1]] - KVP_OFFSET] > 0.5; }
// nível (1 = 0 dB) em 0..1, com 48 dB de alcance
inline function vivoDb(v) { return v < 0.004 ? 0.0 : Math.range(1 + 20 * Math.log(v) / Math.log(10) / 48, 0, 1); }

for (i = 0; i < 8; i++)
{
	LUZES[i].data.i = i;
	LUZES[i].setPaintRoutine(function(g)
	{
		var f = LUZ.fila[this.data.i];
		var p = LUZ.pico[this.data.i];
		var n = 0;
		var y = 0;
		for (n = 0; n < 11 && n < f; n++)
		{
			y = 3 + (10 - n) * 12;
			g.setColour(Colours.withAlpha(0xFF5DFF5D, 0.22 * Math.min(1, f - n)));
			g.fillRoundedRectangle([0, y - 2, 16, 12], 3);
			g.setColour(Colours.withAlpha(0xFF5DFF5D, Math.min(1, f - n)));
			g.fillRect([2, y, 12, 8]);
		}
		if (p > 0.05)
		{
			g.setColour(0xFFFF9A1F);
			g.fillRect([0.5, Math.max(0, 129.5 - p * 12), 15, 3]);
		}
	});
}
// a luz que tem uma janela por cima sai da tela: EDITAR, SETTINGS e BOUTIQUE. A ordem quem garante é o
// setZLevel das janelas (com a correção do HISE); isto também poupa o desenho do que ninguém vê.
const var LUZ_JANELAS = [BqPanel, EditPanel, SettingsPanel];
inline function luzesEsconde()
{
	local i = 0;
	local n = 0;
	local w = 0;
	local x = 0;
	local y = 0;
	local livre = true;
	for (i = 0; i < 8; i++)
	{
		livre = true;
		x = LUZ_POS[i][0] - 2;
		y = LUZ_POS[i][1] - 3;
		for (n = 0; n < 3; n++)
		{
			w = LUZ_JANELAS[n];
			if (w.get("visible") && x < w.get("x") + w.get("width") && x + 16 > w.get("x") && y < w.get("y") + w.get("height") && y + 136 > w.get("y")) livre = false;
		}
		if (livre != LUZ.livre[i])
		{
			LUZ.livre[i] = livre;
			LUZES[i].set("visible", livre);
		}
	}
}
inline function luzesPasso()
{
	local i = 0;
	local f = 0.0;
	local p = 0.0;
	for (i = 0; i < 8; i++)
	{
		f = VIVO.ok ? 11 * vivoDb(VIVO_Q[2 + i]) : 0.0;
		p = LUZ.pico[i];
		if (f >= p) { p = f; LUZ.segura[i] = LUZ_SEGURA; }
		else if (LUZ.segura[i] > 0) LUZ.segura[i] = LUZ.segura[i] - VIVO_DT;
		else p = Math.max(f, p - (luzLigada(i) ? LUZ_CAI : LUZ_CAI_OFF) * VIVO_DT);
		// parada não redesenha
		if (Math.abs(f - LUZ.fila[i]) > 0.02 || Math.abs(p - LUZ.pico[i]) > 0.001 || (f == 0 && LUZ.fila[i] > 0))
		{
			LUZ.fila[i] = f;
			LUZ.pico[i] = p;
			LUZES[i].repaint();
		}
	}
}

// ---- BOUTIQUE ----
inline function vivoModo()
{
	if (!BqPanel.get("visible")) return 1;
	if (BQ.palco) return 0;
	if (BQ.tab == 0) return 20;
	if (BQ.tab == 1) return 30;
	if (BQ.tab == 2 || BQ.tab == 3) return 10 + LAYER.syn;
	if (BQ.tab == 4) return 14;
	if (BQ.tab == 5) return BQ.fxChain < 2 ? 20 : (BQ.fxChain < 6 ? 8 + BQ.fxChain : (BQ.fxChain < 8 ? 30 : 40));
	return BQ.amSec == 0 ? 20 : (BQ.amSec == 1 ? 14 : (BQ.amSec == 2 ? 30 : 40));
}
// ponto que anda na curva do envelope: j = 0 volume, 1 filtro
inline function vivoPonto(g, x, y, w, h, j, a, d, s, r, sc, col)
{
	local E = VIVO.env[j];
	local v = VIVO_Q[16 + 2 * j];
	local tot = Math.max(0.05, a + d + 0.6 + r);
	local t = 0.0;
	local px = 0.0;
	local py = 0.0;
	if (E.e == 0) return;
	if (E.e == 1) t = a * v;
	else if (E.e == 2)
	{
		t = s > 0.98 || v <= s + 0.002 ? 1.0 : Math.range(-0.25 * Math.log((v - s) / (1 - s)), 0, 1);
		t = a + d * t + (t >= 0.95 ? E.t : 0);
	}
	else t = a + d + 0.6 + r * (E.v0 > 0.001 && v > 0.00001 ? Math.range(-0.25 * Math.log(v / E.v0), 0, 1) : 1);
	px = x + 10 + (w - 20) * Math.min(1, t / tot);
	py = y + 30 + (h - 40) * (1 - 0.92 * sc * Math.range(v, 0, 1));
	bqDisc(g, px - 9, py - 9, px + 9, py + 9, Colours.withAlpha(col, 0.3));
	bqDisc(g, px - 5, py - 5, px + 5, py + 5, col);
}
inline function vivoEnv(g, x, y, w, h)
{
	local a = Math.min(3, bqGet("Attack"));
	local d = Math.min(6, bqGet("Decay"));
	local s = bqGet("Sustain");
	local r = Math.min(4, bqGet("Release"));
	if (bqGet("FEnvOn") > 0.5) vivoPonto(g, x, y, w, h, 1, Math.min(3, bqGet("FEnvAttack")), Math.min(6, bqGet("FEnvDecay")), bqGet("FEnvSustain"), Math.min(4, bqGet("FEnvRelease")), 0.55, BQC.macro);
	else vivoPonto(g, x, y, w, h, 1, a, d, s, r, 0.55 * Math.max(0.05, bqGet("FilterEnv")), BQC.macro);
	vivoPonto(g, x, y, w, h, 0, a, d, s, r, 1.0, BQC.grn);
}
// o visor tem o que mostrar agora? Sem som fica o desenho calculado, que é da página
inline function vivoTem(tipo)
{
	if (!VIVO.ok) return false;
	if (tipo == "nivel") return true;
	if (tipo == "filtro") return VIVO_Q[14] > 0;
	if (tipo == "env" || tipo == "lfo") return VIVO.env[0].e > 0;
	return VIVO.som > 0;
}
inline function vivoPinta(g, d)
{
	local px = 0.0;
	local py = 0.0;
	VIVO.pinta = true;
	g.fillAll(BQC.bg);
	if (d.tipo == "onda")
	{
		bqVizBox(g, 0, 0, d.w, d.h, d.title);
		vivoOnda(g, 10, 30, d.w - 20, d.h - 40);
	}
	else if (d.tipo == "espectro")
	{
		bqVizBox(g, 0, 0, d.w, d.h, "ESPECTRO (ao vivo)");
		vivoEspectro(g, 0, 0, d.w, d.h, 0xFF46AA78, true);
	}
	else if (d.tipo == "filtro") bqVizFilter(g, 0, 0, d.w, d.h, d.title, VIVO_Q[14]);
	else if (d.tipo == "env")
	{
		bqVizEnv(g, 0, 0, d.w, d.h, d.title);
		vivoEnv(g, 0, 0, d.w, d.h);
	}
	else if (d.tipo == "lfo")
	{
		bqVizLfo(g, 0, 0, d.w, d.h, d.title);
		px = 10 + (d.w - 20) * VIVO_Q[19] * 0.5;
		py = 30 + (d.h - 40) * (0.5 - 0.4 * VIVO_Q[20] * Math.max(0.15, bqGet("LfoAmount")));
		bqDisc(g, px - 9, py - 9, px + 9, py + 9, Colours.withAlpha(BQC.yel, 0.3));
		bqDisc(g, px - 5, py - 5, px + 5, py + 5, BQC.yel);
	}
	else if (d.tipo == "eq")
	{
		bqVizEq(g, 0, 0, d.w, d.h, d.title, d.pre);
		vivoEspectro(g, 0, 0, d.w, d.h, 0x5046AA78, false);
	}
	else bqVizLive(g, 0, 0, d.w, d.h, d.title);
	VIVO.pinta = false;
}
const var VIVO_P = [];
for (i = 0; i < 4; i++)
{
	VIVO_P.push(Content.addPanel("BqVivo" + (i + 1), 0, 0));
	VIVO_P[i].set("parentComponent", "BqPanel");
	VIVO_P[i].set("saveInPreset", false);
	VIVO_P[i].set("enabled", false); // o clique passa para a BOUTIQUE
	VIVO_P[i].set("opaque", true);   // redesenha só ele, não a página que está atrás
	VIVO_P[i].set("visible", false);
	VIVO_P[i].data.pronto = false;
	VIVO_P[i].setPaintRoutine(function(g) { if (this.data.pronto) vivoPinta(g, this.data.d); });
}
// números que os desenhos usam, uma vez por quadro
inline function vivoConta()
{
	local i = 0;
	local m = 0.0;
	local e = 0;
	for (i = 0; i < 256; i += 2) m = Math.max(m, Math.abs(VIVO_Q[64 + i]));
	VIVO.som = m > 0.0005 && VIVO.ok ? 30 : Math.max(0, VIVO.som - 1);
	// o traço cresce com o volume, mas o som baixo também aparece
	if (m > 0.0005) VIVO.ganho = VIVO.ganho + 0.25 * (1 / Math.sqrt(Math.max(0.002, m)) - VIVO.ganho);
	for (i = 0; i < 4; i++)
	{
		m = VIVO.ok ? vivoDb(VIVO_Q[10 + i]) : 0.0;
		VIVO.nivel[i] = m;
		if (m >= VIVO.pico[i]) { VIVO.pico[i] = m; VIVO.segura[i] = LUZ_SEGURA; }
		else if (VIVO.segura[i] > 0) VIVO.segura[i] = VIVO.segura[i] - VIVO_DT;
		else VIVO.pico[i] = Math.max(m, VIVO.pico[i] - LUZ_CAI / 11 * VIVO_DT);
	}
	for (i = 0; i < 64; i++) VIVO.esp[i] = Math.max(VIVO_Q[320 + i], VIVO.esp[i] - 0.012);
	for (i = 0; i < 2; i++)
	{
		e = VIVO.ok ? Math.round(VIVO_Q[15 + 2 * i]) : 0;
		if (e != VIVO.env[i].e)
		{
			VIVO.env[i].e = e;
			VIVO.env[i].t = 0.0;
			VIVO.env[i].v0 = VIVO_Q[16 + 2 * i];
		}
		else if (e == 2) VIVO.env[i].t = Math.min(0.6, VIVO.env[i].t + VIVO_DT);
	}
}
// o visor que ficou de outra página (ou de outro lugar da mesma) não pode continuar por cima do desenho novo
inline function vivoArruma()
{
	local i = 0;
	local P = 0;
	local d = 0;
	for (i = 0; i < 4; i++)
	{
		P = VIVO_P[i];
		if (!P.get("visible")) continue;
		if (i >= VIVO.vis.length) { P.set("visible", false); continue; }
		d = VIVO.vis[i];
		if (P.data.d.tipo != d.tipo || P.data.d.title != d.title || P.data.d.x != d.x || P.data.d.y != d.y || P.data.d.w != d.w || P.data.d.h != d.h)
			P.set("visible", false);
	}
}
HOOK.visores = function() { vivoArruma(); };
inline function vivoPasso()
{
	local m = vivoModo();
	local i = 0;
	local d = 0;
	local P = 0;
	luzesEsconde();
	if (m != VIVO.modo)
	{
		VIVO.modo = m;
		KV.setAttribute(KVP_VISORES, m);
		if (m < 2) for (i = 0; i < 4; i++) VIVO_P[i].set("visible", false);
	}
	// se o HISE mudar o tamanho (ao trocar a placa de som, por exemplo), pede de novo em vez de dar erro
	if (VIVO_RB.getReadBuffer().length != 1024) { VIVO_RB.setRingBufferProperties({"BufferLength": 1024, "NumChannels": 1}); return; }
	VIVO_RB.copyReadBuffer(VIVO_Q);
	// quadro de outro modo ou que não anda mais (áudio parado): nada a mostrar
	VIVO.parado = VIVO_Q[22] == VIVO.conta ? VIVO.parado + 1 : 0;
	VIVO.conta = VIVO_Q[22];
	VIVO.ok = VIVO_Q[0] > 0.5 && Math.round(VIVO_Q[1]) == m && VIVO.parado < 10;
	if (m == 1) { luzesPasso(); return; }
	vivoConta();
	for (i = 0; i < 4; i++)
	{
		P = VIVO_P[i];
		if (m > 1 && i < VIVO.vis.length && vivoTem(VIVO.vis[i].tipo))
		{
			d = VIVO.vis[i];
			P.data.d = d;
			P.data.pronto = true;
			if (P.get("x") != Math.round(d.x * BQS) || P.get("y") != Math.round(d.y * BQS) || P.get("width") != Math.round(d.w * BQS) || P.get("height") != Math.round(d.h * BQS))
				P.setPosition(Math.round(d.x * BQS), Math.round(d.y * BQS), Math.round(d.w * BQS), Math.round(d.h * BQS));
			if (!P.get("visible")) P.set("visible", true);
			P.repaint();
		}
		else if (P.get("visible")) P.set("visible", false);
	}
}
const var VivoTimer = Engine.createTimerObject();
VivoTimer.setTimerCallback(function() { vivoPasso(); });
if (VIVO.novo)
{
	for (i = 0; i < 64; i++) VIVO.esp.push(0.0);
	VIVO_RB.setRingBufferProperties({"BufferLength": 1024, "NumChannels": 1});
	VivoTimer.startTimer(33);
}
