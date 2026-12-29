// ============================================================================
// KV Stage – BOUTIQUE (esboço 3, layout/boutique-esboco-3): a tela de edição completa.
// Um painel só (BqPanel), do tamanho da janela, desenhado aqui no script nas coordenadas do
// esboço (1920 x 1080) e posto em escala na janela do KV. Cliques e arrastes são tratados pelo
// próprio painel: knob = arrastar para cima/baixo (duplo clique volta ao padrão), seletor =
// metade esquerda volta e direita avança, botão = liga/desliga, bloco = clique no título abre e
// fecha. O que o motor já tem funciona; o que ainda precisa de som novo fica em cinza ("EM
// DESENVOLVIMENTO") e não responde. MODO DEV mostra, no lugar do cinza, as marcas do esboço.
// Usa dos arquivos do painel (KVMotor.js a KVSettings.js): kvGet, kvSet, layerName, KVP, KVP_RANGE, KVP_TIER, LISTS, LAYER,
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
// ---------- ao vivo: o que o motor manda para a tela (o desenho está no fim do KVBoutiqueTela.js) ----------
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

