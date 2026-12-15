// ============================================================================
// KV Stage – ligação do painel com o motor (módulo kv_engine = HardcodedMasterFX1).
//
// - Todos os valores do som ficam no vetor `kvValues` (o mesmo índice do motor) e são salvos
//   no preset pelo painel invisível "KVState". O piano escolhido fica em "KVPianoPath".
// - Visores: clique = próxima opção, botão direito = anterior, arrastar = valores contínuos,
//   duplo clique = valor padrão.
// - Coluna de efeitos: edita a cadeia da seção em foco (MASTER, PIANO, SYNTH, ORGAN).
// ============================================================================


var KV = Synth.getEffect("HardcodedMasterFX1");
// pedidos ao motor: o texto vai em kvnord\piano.txt e o parâmetro 0 muda (o motor lê o arquivo).
// Caminho puro = piano A; "PB|…" camada B; "EPn|…" gravação do piano elétrico n; "SLn|…" amostra
// Nord na camada n do synth; "SCAN|token|pasta" lê a pasta NORD (catálogo em kvnord\catalogo.json).
// Pedidos seguidos (um programa Nord abre piano, camada B e amostras de uma vez) saem em fila,
// um a cada 80 ms, para nenhum ser trocado no arquivo antes de o motor ler.
var KV_CMD = {n: 0, q: []};
var KvCmdTimer = Engine.createTimerObject();
function kvSendNow(cmd)
{
	FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/piano.txt").writeString(cmd);
	KV_CMD.n = (KV_CMD.n % 999) + 1;
	KV.setAttribute(0, KV_CMD.n);
}
// durante IMPORTAR TUDO os programas só são montados e gravados: nada é aberto no motor
var NORD_IMPORT = {on: false, i: 0};
function kvSend(cmd)
{
	if (NORD_IMPORT.on) return;
	if (KV_CMD.q.length == 0 && !KvCmdTimer.isTimerRunning())
	{
		kvSendNow(cmd);
		KvCmdTimer.startTimer(80);
	}
	else KV_CMD.q.push(cmd);
}
KvCmdTimer.setTimerCallback(function()
{
	if (KV_CMD.q.length == 0) { this.stopTimer(); return; }
	kvSendNow(KV_CMD.q[0]);
	KV_CMD.q.removeElement(0);
});
var KV_N = KVP_RANGE.length - KVP_OFFSET; // parâmetros do motor
var kvValues = [];
var KV_BULK = {on: true}; // true durante a abertura do script
var i = 0;
var k = 0;
for (i = 0; i < KV_N; i++) kvValues.push(KVP_RANGE[i + KVP_OFFSET][2]);

// ---------- JANELA: sempre cabe na tela ----------
// A interface tem 1540 x 1236. Ao abrir, se ela não couber na área livre da tela (sem a barra
// de tarefas), o zoom desce para o maior valor da lista que caiba, com espaço para a barra de
// título (X e minimizar). Um zoom menor escolhido no SETTINGS é mantido.
// Os valores da lista são frações exatas (múltiplos de 1/16) para o SETTINGS mostrar o zoom certo.
var KV_UI_W = 1540;
var KV_UI_H = 1236;
var KV_ZOOMS = [0.5, 0.5625, 0.625, 0.6875, 0.75, 0.8125, 0.875, 1.0, 1.25, 1.5, 2.0];
function kvZoomQueCabe()
{
	var area = Content.getScreenBounds(false); // [x, y, largura, altura] sem a barra de tarefas
	var livreW = area[2] - 16;                 // bordas da janela
	var livreH = area[3] - 48;                 // barra de título e bordas
	var melhor = KV_ZOOMS[0];
	for (i = 0; i < KV_ZOOMS.length; i++)
	{
		if (KV_UI_W * KV_ZOOMS[i] <= livreW && KV_UI_H * KV_ZOOMS[i] <= livreH)
			melhor = KV_ZOOMS[i];
	}
	return melhor;
}
var KV_ZOOM_MAX = kvZoomQueCabe();
// maior zoom livre que cabe (o canto de arrastar, no fim do script, vai até ele)
function kvZoomLivre()
{
	var area = Content.getScreenBounds(false);
	var z = Math.min((area[2] - 16) / KV_UI_W, (area[3] - 48) / KV_UI_H);
	return Math.max(KV_ZOOMS[0], Math.min(2.0, z));
}
var KV_ZOOM_FIT = kvZoomLivre();
if (Settings.getZoomLevel() > KV_ZOOM_FIT + 0.001)
	Settings.setZoomLevel(KV_ZOOM_MAX);

// ---------- LETREIRO: as linhas das 4 telas, maiores e mais claras ----------
// Cada linha ocupa a largura toda da sua tela (medida na imagem de fundo), em branco e negrito.
// [x, y, largura, altura, tamanho da letra]. Texto comprido não é cortado: kvTela diminui a
// letra só daquela linha até caber (até 11), e volta ao tamanho normal quando o texto encurta.
var KV_TELA = {
	"Screen_1_L1": [180, 28, 312, 30, 24], "Screen_1_L2": [180, 60, 312, 30, 24],
	"Screen_1_L3": [180, 98, 312, 24, 17], "Screen_1_L4": [180, 122, 312, 24, 17],
	"Screen_1_L5": [180, 146, 312, 24, 17], "Screen_1_L6": [180, 170, 312, 24, 17],
	"Screen_2_L1": [766, 82, 218, 30, 22], "Screen_2_L2": [766, 116, 218, 28, 20],
	"Screen_2_L3": [766, 152, 218, 26, 17],
	"Screen_3_L1": [278, 428, 254, 30, 24], "Screen_3_L2": [278, 462, 254, 30, 22],
	"Screen_3_L3": [278, 498, 254, 26, 17], "Screen_3_L4": [278, 526, 254, 26, 17],
	"Screen_4_L1": [200, 802, 218, 30, 22], "Screen_4_L2": [200, 836, 218, 28, 19],
	"Screen_4_L3": [200, 872, 218, 26, 17]
};
function kvTela(id, txt)
{
	var l = Content.getComponent(id);
	var t = KV_TELA[id];
	var s = t[4];
	var maxW = t[2] - 12; // bordas internas da linha
	// as setas ficam a um espaço do nome ("< Nome >"), sobra mais lugar para a letra grande
	var tx = ("" + txt).replace("<  ", "< ").replace("  >", " >");
	// 5% de folga para o negrito
	while (s > 11 && Engine.getStringWidth(tx, l.get("fontName"), s, 0) * 1.05 > maxW) s -= 1;
	if (l.get("fontSize") != s) l.set("fontSize", s);
	l.set("text", tx);
}
function kvTelaEstilo(id)
{
	var l = Content.getComponent(id);
	var t = KV_TELA[id];
	l.setPosition(t[0], t[1], t[2], t[3]);
	l.set("fontStyle", "Bold");
	l.set("textColour", 0xFFFFFFFF);
	kvTela(id, l.get("text"));
}
var KV_TELA_IDS = ["Screen_1_L1", "Screen_1_L2", "Screen_1_L3", "Screen_1_L4", "Screen_1_L5", "Screen_1_L6",
	"Screen_2_L1", "Screen_2_L2", "Screen_2_L3", "Screen_3_L1", "Screen_3_L2", "Screen_3_L3", "Screen_3_L4",
	"Screen_4_L1", "Screen_4_L2", "Screen_4_L3"];
for (i = 0; i < KV_TELA_IDS.length; i++) kvTelaEstilo(KV_TELA_IDS[i]);

// o sampler antigo e seus efeitos não são mais usados (o motor toca o piano)
Synth.getChildSynth("Sampler1").setBypassed(true);

// ---------- estado salvo no preset ----------
var KVState = Content.addPanel("KVState", 0, 0);
KVState.setPosition(0, 0, 1, 1);
KVState.set("visible", false);
KVState.set("saveInPreset", true);
var KVPianoPath = Content.addPanel("KVPianoPath", 0, 0);
KVPianoPath.setPosition(0, 0, 1, 1);
KVPianoPath.set("visible", false);
KVPianoPath.set("saveInPreset", true);

// ---------- CAMADAS: o painel do synth e do órgão edita a camada escolhida no SELECT ----------
// (os parâmetros da camada A são os principais; B e C têm o prefixo SynB / SynC / OrgB)
var LAYER = {pno: 0, syn: 0, org: 0};
var SYN_LAYER_P = {};
for (var n of ["OscMode", "Waveform", "Wavetable", "OscCtrl", "Pitch", "OscEnvAmount", "FilterOn", "FilterType", "Cutoff",
	"Resonance", "FilterEnv", "Attack", "Decay", "Sustain", "Release", "VoiceMode", "Glide", "Unison", "LfoShape",
	"LfoRate", "LfoAmount", "LfoDest", "VibMode", "VibRate", "VibDepth", "ArpMode", "ArpRange", "ArpRate", "Analog",
	"FmPatch", "FmBright", "FmGrain", "FmAlgorithm"]) SYN_LAYER_P[n] = 1;
var ORG_LAYER_P = {};
for (var n of ["OrganModel", "Drawbar1", "Drawbar2", "Drawbar3", "Drawbar4", "Drawbar5", "Drawbar6", "Drawbar7", "Drawbar8",
	"Drawbar9", "PercOn", "PercThird", "PercFast", "PercSoft", "VibOn", "VibType", "OrganClick"]) ORG_LAYER_P[n] = 1;
function layerName(name)
{
	if (LAYER.syn > 0 && isDefined(SYN_LAYER_P[name])) return ["", "SynB", "SynC", "SynD"][LAYER.syn] + name;
	if (LAYER.org > 0 && isDefined(ORG_LAYER_P[name])) return "OrgB" + name;
	return name;
}

function kvSet(name0, v)
{
	var name = layerName(name0);
	var i = KVP[name];
	if (!isDefined(i)) { Console.print("KV: parâmetro desconhecido " + name); return; }
	var r = KVP_RANGE[i];
	var x = Math.range(v, r[0], r[1]);
	kvValues[i - KVP_OFFSET] = x;
	KV.setAttribute(i, x);
	// guardar o estado (410 valores) a cada ajuste deixava a abertura lenta: durante a abertura e
	// nas trocas em bloco ele é gravado uma vez só, no fim
	if (!KV_BULK.on) KVState.setValue(kvValues);
}

function kvGet(name) { return kvValues[KVP[layerName(name)] - KVP_OFFSET]; }

// ---------- formatos ----------
function fmtNum(v, d) { return Engine.doubleToString(v, d); }
function fmtHz(v) { return v >= 1000 ? fmtNum(v / 1000, v >= 10000 ? 0 : 1) + " kHz" : fmtNum(v, 0) + " Hz"; }
function fmtTime(v) { return v < 1 ? fmtNum(v * 1000, 0) + " ms" : fmtNum(v, 1) + " s"; }
function fmtTen(v) { return fmtNum(v * 10, 1); }

// ---------- seção / cadeias de efeitos ----------
var FX_CHAIN = ["Master", "Piano", "Synth", "Organ"]; // ordem dos botões de foco
var focus = 1;
// LAYER SLCT: 0 = TODAS (uma cadeia para a seção), 1.. = a camada A, B, C, D (cada uma com a sua)
var FX_SEL = [0, 0, 0, 0];
var FX_LAYER_CHAIN = [[], ["Piano", "PianoB"], ["Synth", "SynthB", "SynthC", "SynthD"], ["Organ", "OrganB"]];
function fxKey(k)
{
	if (focus == 0 || FX_SEL[focus] == 0) return FX_CHAIN[focus] + k;
	return FX_LAYER_CHAIN[focus][FX_SEL[focus] - 1] + k;
}

// ---------- visores ----------
// e: p = parâmetro (ou função de efeito com fx=true), list = opções, ou min/max/curve/fmt
var LISTS = {
	osc: ["ANALOG", "WAVETBL", "FM 2OP", "FM-X 8OP", "PHASE DIST", "ADITIVO", "GRANULAR", "FISICO", "FM 4OP", "RING/AM",
		"DCO", "PPG WAVE", "VETOR", "LA", "iPD", "ENSEMBLE"],
	// motores dos clássicos: o seletor de forma de onda escolhe a variação
	sub10: ["Serra+Sub", "Pulso+Sub", "Serra+Pulso", "Tudo", "Sub"],
	sub11: ["Fixo", "Env sobe", "Env desce", "Env leve", "Suave"],
	sub12: ["X/Env", "Circulo", "Diagonal", "Fixo", "Aleatorio"],
	sub13: ["Sopro", "Martelo", "Dedilhado", "Metal", "Sino"],
	sub14: ["Fase", "Anel", "Fase+Anel", "Externo", "Mistura"],
	sub15: ["Violino", "Viola", "Cello", "Contrabx", "Metais"],
	sub8: ["1:1:1:1", "1:2:3:4", "Sino", "Sub", "Metal"],
	sub9: ["Ring", "AM", "Ring serra", "Metal", "Sino"],
	// o que o seletor de forma de onda escolhe em cada motor
	sub4: ["Serra", "Quadrada", "Pulso", "Seno duplo", "Resson."],
	sub5: ["Todos", "Impares", "Orgao", "Sino", "Coral"],
	sub6: ["Vozes", "Vidro", "Cordas", "Ar", "Arquivo"],
	sub7: ["Corda", "Arco", "Flauta", "Metal", "Marimba"],
	sub2: ["1:1", "1:2", "1:3", "1:0.5", "Sino"],
	wave: ["Saw", "SuperSaw", "Pulse", "Triangle", "Sine"],
	voice: ["POLY", "MONO", "LEGATO"],
	unison: ["OFF", "1", "2", "3"],
	lfoShape: ["triangle", "saw up", "square", "S&H", "saw down"],
	lfoDest: ["CUTOFF", "PITCH", "OSC CTRL", "OFF"],
	filter: ["LP12", "LP24", "LADDER", "BP", "HP", "SEM 12", "IR3109", "MS-20", "CS-80", "SSM", "CEM", "DIODO", "ARP", "DIGITAL"],
	vibSel: ["none", "ON", "DELAY", "WHEEL", "A.TOUCH", "PEDAL"],
	arpMode: ["Arp", "Poly", "Gate"],
	arpDir: ["UP", "DOWN", "UP/DN", "RND"],
	model: ["B3", "VOX", "FARFISA", "PIPE 1", "PIPE 2"],
	percVol: ["Normal", "Soft"],
	percDecay: ["Slow", "Fast"],
	percHarm: ["Second", "Third"],
	vibType: ["V1", "V2", "V3", "C1", "C2", "C3"],
	mod1: ["TREM", "PAN", "RING", "WAH", "A-WAH", "PUMP", "SUITCASE"],
	mod2: ["CHORUS", "FLANGER", "PHASER", "VIBE", "SPIN", "ENSEMBLE", "DETUNE"],
	amp: ["SMALL", "JC", "TWIN", "ROTARY", "LP FILT", "HP FILT"],
	comp: ["SLOW", "FAST"],
	onoff: ["OFF", "ON"],
	arpPattern: ["– –", "ACENTO", "CONTRA", "GALOPE", "TRESILLO", "CLAVE", "OITAVAS", "SALTO", "PULSO"],
	delay: ["NORMAL", "PING"],
	reverb: ["BOOTH", "ROOM", "STAGE", "SPRING", "HALL", "CATHEDRL"],
	touch: ["LIGHT", "MEDIUM", "HEAVY"],
	timbre: ["SOFT", "MID", "BRIGHT", "DYNO 1", "DYNO 2"],
	level3: ["OFF", "1", "2", "3"],
	acoustics: ["OFF", "STR RES", "SOFT REL", "STR+SOFT", "PEDAL", "STR+PED", "SOFT+PED", "TUDO"]
};

var DISP = {
	"Disp_15": {p: "OscMode", list: "osc"},
	"Disp_16": {p: "VoiceMode", list: "voice"},
	"Disp_17": {p: "Glide", curve: 3, fmt: "time"},
	"Disp_18": {p: "Unison", list: "unison"},
	"Disp_21": {p: "ArpRate", curve: 1, fmt: "bpm"},
	"Disp_20": {p: "ArpRange", list: "", fmt: "oct"},
	"Disp_26": {p: "VibRate", curve: 1, fmt: "hz1"},
	"Disp_27": {p: "VibDepth", curve: 2, fmt: "tenth"},
	"Disp_29": {p: "LfoShape", list: "lfoShape"},
	"Disp_30": {p: "LfoAmount", curve: 2, fmt: "ten"},
	"Disp_31": {p: "LfoRate", curve: 3, fmt: "hz1"},
	"Disp_32": {p: "LfoDest", list: "lfoDest"},
	"Disp_34": {p: "Pitch", curve: 1, fmt: "semi", step: 1},
	"Disp_35": {p: "OscCtrl", curve: 1, fmt: "ten"},
	"Disp_36": {p: "OscEnvAmount", curve: 1, fmt: "ten"},
	"Disp_37": {p: "FilterType", list: "filter"},
	"Disp_38": {p: "FilterEnv", curve: 1, fmt: "ten"},
	"Disp_39": {p: "Cutoff", curve: 0, fmt: "hz"},
	"Disp_40": {p: "Resonance", curve: 1, fmt: "ten"},
	"Disp_44": {p: "OrganModel", list: "model"},
	"Disp_45": {p: "PercSoft", list: "percVol"},
	"Disp_46": {p: "PercFast", list: "percDecay"},
	"Disp_47": {p: "PercThird", list: "percHarm"},
	"Disp_48": {p: "VibType", list: "vibType"},
	"Disp_49": {p: "RotaryDrive", curve: 1, fmt: "ten"},
	"Disp_53": {fx: "Mod1Type", list: "mod1"},
	"Disp_54": {fx: "Mod2Type", list: "mod2"},
	"Disp_55": {fx: "AmpType", list: "amp"},
	"Disp_56": {fx: "CompFast", list: "comp"},
	"Disp_57": {fx: "DelayPingPong", list: "delay"},
	"Disp_52": {fx: "ModTrig", list: "onoff"},
	"Disp_23": {p: "ArpPattern", list: "arpPattern"},
	"Disp_24": {p: "ArpPatternLength", curve: 1, fmt: "int", step: 1},
	"Disp_28": {p: "VibDelay", curve: 1, fmt: "sec"},
	"Disp_4": {p: "PianoKeyLow", curve: 1, fmt: "note", step: 1},
	"Disp_5": {p: "PianoKeyHigh", curve: 1, fmt: "note", step: 1},
	"Disp_12": {p: "SynthKeyLow", curve: 1, fmt: "note", step: 1},
	"Disp_13": {p: "SynthKeyHigh", curve: 1, fmt: "note", step: 1},
	"Disp_41": {p: "OrganKeyLow", curve: 1, fmt: "note", step: 1},
	"Disp_42": {p: "OrganKeyHigh", curve: 1, fmt: "note", step: 1},
	"Disp_7": {p: "PianoTouch", list: "touch"},
	"Disp_8": {p: "PianoTimbre", list: "timbre"},
	"Disp_9": {p: "PianoDynComp", list: "level3"},
	"Disp_11": {p: "PianoUnison", list: "level3"},
	"Disp_3": {p: "TempoBpm", curve: 1, fmt: "int", step: 1},
	"Disp_50": {p: "LeslieAccel", curve: 1, fmt: "leslie"}
};
// visores com função combinada (seletor + botão de liga)
var SPECIAL = {
	"Disp_33": "wave",     // forma de onda / número da wavetable
	"Disp_25": "vibSel",   // seletor do vibrato (none = desligado)
	"Disp_19": "arpMode",  // Arp / Poly / Gate
	"Disp_22": "arpDir",   // direção do arpejo
	"Disp_10": "acoustics", // STR RES / SOFT REL / ruído do PEDAL
	"Disp_58": "reverb",    // 6 reverbs + os IRs da pasta (kvnord\\irs.txt)
	"Disp_51": "layerSel"   // LAYER SLCT: TODAS ou a camada que tem o efeito em edição
};
// página do envelope de amplitude (botão AMP ENV): os 4 visores do filtro mostram A, D, S, R
var ENV_PAGE = {
	"Disp_37": {p: "Attack", curve: 3, fmt: "time", tag: "A "},
	"Disp_38": {p: "Decay", curve: 3, fmt: "time", tag: "D "},
	"Disp_39": {p: "Sustain", curve: 1, fmt: "pct", tag: "S "},
	"Disp_40": {p: "Release", curve: 3, fmt: "time", tag: "R "}
};
// no modo FM-X: OSC CTRL = brilho (nível dos moduladores), ENV AMT = grão de 12 bits do DX7
var FM_PAGE = {
	"Disp_35": {p: "FmBright", curve: 1, fmt: "bright"},
	"Disp_36": {p: "FmGrain", curve: 1, fmt: "grain"}
};
var envPage = false;
var vibSel = 0;
var arpOn = false;
var arpMode = 0;
var arpDir = 0;

function fmMode() { return kvGet("OscMode") == 3; }

// ---------- FM: bancos .syx do DX7 em C:\KV\Biblioteca\DX7 ----------
var FM_NAMES = [];
function showFmName()
{
	if (fmMode())
	{
		var k = Math.round(kvGet("FmPatch"));
		kvTela("Screen_3_L2", "<  " + (k < FM_NAMES.length ? FM_NAMES[k] : "Voz " + fmtNum(k + 1, 0)) + "  >");
	}
	else kvTela("Screen_3_L2", "<  " + LISTS.osc[Math.round(kvGet("OscMode"))] + "  >");
}

// linhas de um arquivo de texto (vazio ou sem arquivo = lista vazia; não trava a abertura)
function fileLines(f)
{
	var out = [];
	if (!isDefined(f) || !f.isFile()) return out;
	var txt = f.loadAsString();
	if (!isDefined(txt) || txt.length == 0) return out;
	var parts = txt.split("\n");
	if (!Array.isArray(parts)) parts = [txt];
	for (var p of parts)
	{
		var t = p.replace("\r", "").trim();
		if (t != "") out.push(t);
	}
	return out;
}

// ---------- wavetables do usuário (C:\KV\Biblioteca\Wavetables): nomes em kvnord\wavetables.txt ----------
var WT_NAMES = [];
function loadWtNames()
{
	var f = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/wavetables.txt");
	WT_NAMES.clear();
	for (var t of fileLines(f)) WT_NAMES.push(t);
}
function wavetableName(i)
{
	if (i < 64) return "Table " + fmtNum(i + 1, 0);
	return i - 64 < WT_NAMES.length ? WT_NAMES[i - 64].substring(0, 12) : "User " + fmtNum(i - 63, 0);
}

// ---------- IRs do reverb: nomes gravados pelo motor em C:\KV\KVStage\kvnord\irs.txt ----------
var IR_NAMES = [];
function loadIrNames()
{
	var f = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/irs.txt");
	IR_NAMES.clear();
	for (var t of fileLines(f)) IR_NAMES.push(t);
}
// posição na lista do visor: 0..5 reverbs do KV, 6.. = IR 1..
function reverbIndex()
{
	var ir = Math.round(kvGet(fxKey("ReverbIR")));
	return ir > 0 ? 5 + ir : Math.round(kvGet(fxKey("ReverbType")));
}
function acousticsIndex()
{
	return (kvGet("PianoStrRes") > 0.5 ? 1 : 0) + (kvGet("PianoSoftRel") > 0.5 ? 2 : 0) + (kvGet("PianoPedalNoise") > 0.01 ? 4 : 0);
}

function entryOf(id)
{
	if (envPage && isDefined(ENV_PAGE[id])) return ENV_PAGE[id];
	if (fmMode() && isDefined(FM_PAGE[id])) return FM_PAGE[id];
	return DISP[id];
}

function paramOf(e) { return isDefined(e.fx) ? fxKey(e.fx) : e.p; }

function formatValue(e, v)
{
	var s = "";
	if (isDefined(e.list) && e.list != "") s = LISTS[e.list][Math.round(v)];
	else if (e.fmt == "time") s = fmtTime(v);
	else if (e.fmt == "hz") s = fmtHz(v);
	else if (e.fmt == "hz1") s = fmtNum(v, 1) + " Hz";
	else if (e.fmt == "bpm") s = fmtNum(v, 0) + " bpm";
	else if (e.fmt == "oct") s = fmtNum(v, 0) + " oct";
	else if (e.fmt == "semi") s = (v > 0 ? "+" : "") + fmtNum(v, 0) + " semi";
	else if (e.fmt == "ten") s = fmtTen(v);
	else if (e.fmt == "tenth") s = fmtNum(v / 10, 1);
	else if (e.fmt == "pct") s = fmtNum(v * 100, 0) + " %";
	else if (e.fmt == "bright") s = (v > 0 ? "+" : "") + fmtNum(v, 0);
	else if (e.fmt == "int") s = fmtNum(v, 0);
	else if (e.fmt == "sec") s = fmtNum(v, 1) + " sec";
	else if (e.fmt == "note") s = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"][Math.round(v) % 12] + fmtNum(Math.floor(Math.round(v) / 12) - 1, 0);
	else if (e.fmt == "leslie") s = fmtNum(1950 * Math.pow(3, (0.5 - v) * 2), 0) + " ms";
	else if (e.fmt == "grain") s = v < 0.01 ? "OFF" : fmtNum(v * 12, 0) + " bit";
	else s = fmtNum(v, 2);
	if (isDefined(e.tag)) s = e.tag + s;
	return s;
}

function showDisp(id)
{
	var c = Content.getComponent(id);
	if (isDefined(SPECIAL[id]))
	{
		var t = SPECIAL[id];
		if (t == "wave")
		{
			if (fmMode()) { c.set("text", "Voz " + fmtNum(kvGet("FmPatch") + 1, 0)); showFmName(); }
			else
			{
				var om = Math.round(kvGet("OscMode"));
				var wv = Math.round(kvGet("Waveform"));
				if (om == 1) c.set("text", wavetableName(Math.round(kvGet("Wavetable"))));
				else if (om == 8) c.set("text", LISTS.sub8[wv] + " A" + fmtNum(Math.round(kvGet("Wavetable")) % 8 + 1, 0) + "W" + fmtNum(Math.floor(Math.round(kvGet("Wavetable")) / 8) % 8 + 1, 0));
				else if (om == 0) c.set("text", LISTS.wave[wv]);
				else if (om == 11 || om == 12) c.set("text", LISTS["sub" + om][wv] + " " + fmtNum(Math.round(kvGet("Wavetable")) % 64 + 1, 0));
				else if (om == 14) c.set("text", LISTS.sub14[wv] + " R" + fmtNum(Math.round(kvGet("Wavetable")) % 8 + 1, 0));
				else c.set("text", LISTS["sub" + om][wv]);
			}
		}
		else if (t == "vibSel") c.set("text", LISTS.vibSel[vibSel]);
		else if (t == "arpMode") c.set("text", LISTS.arpMode[arpMode]);
		else if (t == "acoustics") c.set("text", LISTS.acoustics[acousticsIndex()]);
		else if (t == "layerSel") c.set("text", focus == 0 ? "MASTER" : (FX_SEL[focus] == 0 ? "TODAS" : LAYER_ABC[FX_SEL[focus] - 1]));
		else if (t == "reverb")
		{
			var ri = reverbIndex();
			if (ri < 6) c.set("text", LISTS.reverb[ri]);
			else c.set("text", ri - 6 < IR_NAMES.length ? IR_NAMES[ri - 6].substring(0, 10) : "IR " + fmtNum(ri - 5, 0));
		}
		else c.set("text", LISTS.arpDir[arpDir]);
		return;
	}
	var e = entryOf(id);
	c.set("text", formatValue(e, kvGet(paramOf(e))));
}

function refreshDisplays()
{
	for (var id of DISP) showDisp(id);
	for (var id of SPECIAL) showDisp(id);
}

// arpejo: Off / Up / Down / UpDown / Random / Poly / Gate
function applyArp()
{
	var m = 0;
	if (arpOn)
	{
		if (arpMode == 1) m = 5;
		else if (arpMode == 2) m = 6;
		else m = 1 + arpDir;
	}
	kvSet("ArpMode", m);
}

function applyVib()
{
	kvSet("VibMode", Content.getComponent("Btn_19").getValue() > 0.5 ? Math.max(1, vibSel) : 0);
}

// passo de lista: dir = +1 ou -1
function stepDisp(id, dir)
{
	if (isDefined(SPECIAL[id]))
	{
		var t = SPECIAL[id];
		if (t == "wave")
		{
			if (fmMode()) kvSet("FmPatch", (kvGet("FmPatch") + dir + FM_NAMES.length) % Math.max(1, FM_NAMES.length));
			else if (kvGet("OscMode") == 8)
			{
				// FM 4 op: razões (5) x algoritmos (8) x formas de onda (8)
				var cc = Math.round(kvGet("Waveform")) * 64 + (Math.round(kvGet("Wavetable")) % 64);
				cc = (cc + dir + 320) % 320;
				kvSet("Waveform", Math.floor(cc / 64));
				kvSet("Wavetable", cc % 64);
			}
			else if (kvGet("OscMode") == 11 || kvGet("OscMode") == 12 || kvGet("OscMode") == 14)
			{
				// PPG / VETOR: variação (5) x tabela (64); iPD: variação (5) x razões (8)
				var nt = kvGet("OscMode") == 14 ? 8 : 64;
				var cc = Math.round(kvGet("Waveform")) * nt + (Math.round(kvGet("Wavetable")) % nt);
				cc = (cc + dir + 5 * nt) % (5 * nt);
				kvSet("Waveform", Math.floor(cc / nt));
				kvSet("Wavetable", cc % nt);
			}
			else if (kvGet("OscMode") == 1)
			{
				if (WT_NAMES.length == 0) loadWtNames();
				var nt = 64 + WT_NAMES.length;
				kvSet("Wavetable", (kvGet("Wavetable") + dir + nt) % nt);
			}
			else kvSet("Waveform", (kvGet("Waveform") + dir + 5) % 5);
		}
		else if (t == "vibSel") { vibSel = (vibSel + dir + 6) % 6; applyVib(); }
		else if (t == "arpMode") { arpMode = (arpMode + dir + 3) % 3; applyArp(); }
		else if (t == "acoustics")
		{
			var a = (acousticsIndex() + dir + 8) % 8;
			kvSet("PianoStrRes", a % 2);
			kvSet("PianoSoftRel", (a % 4) >= 2 ? 1 : 0);
			kvSet("PianoPedalNoise", a >= 4 ? 0.5 : 0);
		}
		else if (t == "layerSel")
		{
			// TODAS -> A -> B (-> C -> D no synth) -> TODAS; o master tem uma cadeia só
			if (focus > 0)
			{
				var nsel = FX_LAYER_CHAIN[focus].length + 1;
				FX_SEL[focus] = (FX_SEL[focus] + dir + nsel) % nsel;
				kvSet(FX_CHAIN[focus] + "FxLayers", FX_SEL[focus] > 0 ? 1 : 0);
				refreshFx();
			}
		}
		else if (t == "reverb")
		{
			if (IR_NAMES.length == 0) loadIrNames();
			var n = 6 + IR_NAMES.length;
			var ri = (reverbIndex() + dir + n) % n;
			if (ri < 6) { kvSet(fxKey("ReverbType"), ri); kvSet(fxKey("ReverbIR"), 0); }
			else { kvSet(fxKey("ReverbType"), 4); kvSet(fxKey("ReverbIR"), ri - 5); }
		}
		else { arpDir = (arpDir + dir + 4) % 4; applyArp(); }
		showDisp(id);
		return;
	}
	var e = entryOf(id);
	var name = paramOf(e);
	var r = KVP_RANGE[KVP[name]];
	var n = r[1] - r[0] + 1;
	if (isDefined(e.list))
		kvSet(name, r[0] + ((kvGet(name) - r[0] + dir + n) % n));
	showDisp(id);
	if (id == "Disp_15") { showDisp("Disp_33"); showDisp("Disp_35"); showDisp("Disp_36"); showFmName(); }
}

// posição 0..1 <-> valor, com curva: 0 = logarítmica (Hz), 1 = linear, k = potência k
function toNorm(e, v, r)
{
	if (e.curve == 0) return Math.log(v / r[0]) / Math.log(r[1] / r[0]);
	var x = (v - r[0]) / (r[1] - r[0]);
	return e.curve == 1 ? x : Math.pow(x, 1.0 / e.curve);
}
function fromNorm(e, x, r)
{
	x = Math.range(x, 0, 1);
	if (e.curve == 0) return r[0] * Math.pow(r[1] / r[0], x);
	return r[0] + (r[1] - r[0]) * (e.curve == 1 ? x : Math.pow(x, e.curve));
}

var dragStart = {};

function onDispMouse(event)
{
	var id = this.get("id").replace("_edit", "");
	if (event.doubleClick)
	{
		if (!isDefined(SPECIAL[id]))
		{
			var e = entryOf(id);
			var name = paramOf(e);
			kvSet(name, KVP_RANGE[KVP[name]][2]);
			showDisp(id);
		}
		return;
	}
	if (event.clicked)
	{
		dragStart.y = 0;
		dragStart.moved = false;
		var e = entryOf(id);
		if (!isDefined(SPECIAL[id]) && !(isDefined(e.list)))
		{
			var name = paramOf(e);
			dragStart.norm = toNorm(e, kvGet(name), KVP_RANGE[KVP[name]]);
		}
		return;
	}
	if (event.drag)
	{
		dragStart.moved = true;
		var e = entryOf(id);
		if (isDefined(SPECIAL[id]) || isDefined(e.list)) return;
		var name = paramOf(e);
		var r = KVP_RANGE[KVP[name]];
		var fine = event.shiftDown ? 0.2 : 1.0;
		var v = fromNorm(e, dragStart.norm - event.dragY * fine / 200.0, r);
		if (isDefined(e.step)) v = Math.round(v);
		kvSet(name, v);
		showDisp(id);
		return;
	}
	if (event.mouseUp && !dragStart.moved)
	{
		var e = entryOf(id);
		if (isDefined(SPECIAL[id]) || isDefined(e.list)) stepDisp(id, event.rightClick ? -1 : 1);
	}
}

function makeEditor(id)
{
	var d = Content.getComponent(id);
	var p = Content.addPanel(id + "_edit", d.get("x"), d.get("y"));
	p.setPosition(d.get("x"), d.get("y"), d.get("width"), d.get("height"));
	p.set("allowCallbacks", "Clicks, Hover & Dragging");
	p.set("saveInPreset", false);
	p.set("bgColour", 0x00000000);
	p.set("itemColour", 0x00000000);
	p.set("itemColour2", 0x00000000);
	p.set("borderSize", 0);
	p.setMouseCallback(onDispMouse);
}
for (var id of DISP) makeEditor(id);
for (var id of SPECIAL) makeEditor(id);

// ---------- controles do painel ----------
var SECTION = {
	"Piano": {on: "Piano_OnOff", layer: "Btn_ON_OFF_1", fader: "Fader_1", pan: "Piano_Pan", oct: "Disp_6", down: "Btn_OctDown_1", up: "Btn_OctUp_1"},
	"Synth": {on: "Synth_OnOff", layer: "Btn_ON_OFF_3", fader: "Fader_3", pan: "Synth_Pan", oct: "Disp_14", down: "Btn_OctDown_2", up: "Btn_OctUp_2"},
	"Organ": {on: "Organ_OnOff", layer: "Btn_ON_OFF_6", fader: "Fader_6", pan: "Organ_Pan", oct: "Disp_43", down: "Btn_OctDown_3", up: "Btn_OctUp_3"}
};

// ON/OFF da seção liga a seção; os ON/OFF de baixo de cada fader ligam as camadas
function applySection(s)
{
	kvSet(s + "On", Content.getComponent(SECTION[s].on).getValue() > 0.5 ? 1 : 0);
}
// camadas de cada seção: fader, ON/OFF e SELECT (LED verde)
var LAYERS = {
	"Piano": [{f: "Fader_1", on: "Btn_ON_OFF_1", sel: "Btn_SELECT_1"}, {f: "Fader_2", on: "Btn_ON_OFF_2", sel: "Btn_SELECT_2"}],
	"Synth": [{f: "Fader_3", on: "Btn_ON_OFF_3", sel: "Btn_SELECT_3"}, {f: "Fader_4", on: "Btn_ON_OFF_4", sel: "Btn_SELECT_4"}, {f: "Fader_5", on: "Btn_ON_OFF_5", sel: "Btn_SELECT_5"},
		{f: "Fader_5", on: "Btn_ON_OFF_5", sel: "Btn_SELECT_5", shared: 1}],
	"Organ": [{f: "Fader_6", on: "Btn_ON_OFF_6", sel: "Btn_SELECT_6"}, {f: "Fader_7", on: "Btn_ON_OFF_7", sel: "Btn_SELECT_7"}]
};
var LAYER_ABC = ["A", "B", "C", "D"];
// 4ª camada do synth: a 3ª coluna (fader, ON/OFF, SELECT) é da camada C ou da D. Apertar SELECT
// da C quando ela já está escolhida passa a coluna para a D (e de volta). l = camada da coluna.
var SYN_CD = {l: 2};
function synColumn()
{
	Content.getComponent("Fader_5").setValue(kvGet("SynthLayer" + LAYER_ABC[SYN_CD.l] + "Gain") / 1.4);
	setBtnRaw("Btn_ON_OFF_5", kvGet("SynthLayer" + LAYER_ABC[SYN_CD.l] + "On"));
}
var HOOK = {}; // funções definidas mais adiante (piano)

// ---------- setas < > das telas: clique na metade esquerda volta um, na direita avança um ----------
// (botão direito também volta). As áreas de clique ficam por cima das linhas das telas e são
// criadas aqui, antes das páginas EDITAR e SETTINGS, para ficarem por baixo delas.
// O que cada linha troca fica em ARROW, preenchido mais adiante (timbres, bibliotecas, programas).
var ARROW = {};
function makeArrowZone(id)
{
	var d = Content.getComponent(id);
	var p = Content.addPanel(id + "_arrows", d.get("x"), d.get("y"));
	p.setPosition(d.get("x"), d.get("y"), d.get("width"), d.get("height"));
	p.set("allowCallbacks", "Clicks Only");
	p.set("saveInPreset", false);
	p.set("bgColour", 0x00000000);
	p.set("itemColour", 0x00000000);
	p.set("itemColour2", 0x00000000);
	p.set("borderSize", 0);
	p.data.line = id;
	p.setMouseCallback(function(event)
	{
		if (!event.clicked) return;
		var dir = (event.rightClick || event.x < this.getWidth() / 2) ? -1 : 1;
		if (isDefined(ARROW[this.data.line])) ARROW[this.data.line](dir);
	});
}
for (var id of ["Screen_1_L1", "Screen_1_L2", "Screen_2_L1", "Screen_2_L2", "Screen_3_L1", "Screen_3_L2", "Screen_3_L3",
	"Screen_4_L1", "Screen_4_L2"]) makeArrowZone(id);

// ---------- sons do synth e do órgão (SAVE/+ e DEL/– de cada seção) ----------
// fábrica + os do usuário (GRAVAR SOM no EDITAR), em kvnord\synth-sons.json / orgao-sons.json
var SYN_FACTORY = [
	{nome: "Synth Init", v: {}},
	{nome: "Saw Lead", v: {Waveform: 0, Cutoff: 6000, Resonance: 0.25, FilterEnv: 0.3, Decay: 0.6, Sustain: 0.7, Release: 0.15, VoiceMode: 1, Glide: 0.08, VibMode: 1, Unison: 1}},
	{nome: "Soft Pad", v: {Waveform: 1, Cutoff: 2500, Attack: 1.2, Decay: 3.0, Sustain: 0.8, Release: 2.0, Unison: 2, LfoDest: 0, LfoRate: 0.4, LfoAmount: 0.2}},
	{nome: "Brass", v: {Waveform: 0, Cutoff: 1800, FilterEnv: 0.55, Attack: 0.06, Decay: 0.5, Sustain: 0.75, Release: 0.2, Unison: 1}},
	{nome: "Sub Bass", v: {Waveform: 2, OscCtrl: 0.5, Cutoff: 900, Resonance: 0.15, FilterEnv: 0.25, Decay: 0.4, Sustain: 0.6, Release: 0.08, VoiceMode: 1, Pitch: -12}},
	{nome: "Pluck", v: {Waveform: 0, Cutoff: 1200, FilterEnv: 0.7, Decay: 0.35, Sustain: 0.0, Release: 0.3}},
	{nome: "Strings", v: {Waveform: 1, Cutoff: 4500, Attack: 0.35, Decay: 2.0, Sustain: 0.85, Release: 0.8, Unison: 3, VibMode: 2}},
	{nome: "FM Bell", v: {OscMode: 2, OscCtrl: 0.6, Decay: 4.0, Sustain: 0.0, Release: 2.0}},
	{nome: "Wavetable Pad", v: {OscMode: 1, Wavetable: 12, Cutoff: 3500, Attack: 0.8, Sustain: 0.8, Release: 1.5, Unison: 2}},
	// clássicos dos anos 70-90 (inspirados: modelo de filtro, motor e envelope de cada um).
	// Chorus/ensemble do Juno, Polysix e Jupiter: ligar o MOD 2 (CHORUS/ENSEMBLE) da seção.
	{nome: "Mini Lead 70", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 1800, Resonance: 0.35, FilterEnv: 0.45, Decay: 0.5, Sustain: 0.6, Release: 0.12, VoiceMode: 2, Glide: 0.06, Unison: 1, Analog: 0.7}},
	{nome: "Mini Bass", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 500, Resonance: 0.3, FilterEnv: 0.55, Decay: 0.35, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6}},
	{nome: "Modular Sweep", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 2, Cutoff: 400, Resonance: 0.75, LfoDest: 0, LfoShape: 0, LfoRate: 0.2, LfoAmount: 0.5, Attack: 0.3, Sustain: 0.9, Release: 1.5, Analog: 0.8}},
	{nome: "Taurus Pedal", v: {OscMode: 0, Waveform: 0, Unison: 1, Pitch: -24, FilterType: 2, Cutoff: 350, Resonance: 0.4, FilterEnv: 0.5, Decay: 0.8, Sustain: 0.5, Release: 0.2, VoiceMode: 1, Analog: 0.6}},
	{nome: "Polymoog Vox", v: {OscMode: 15, Waveform: 4, OscCtrl: 0.8, FilterType: 2, Cutoff: 2500, Resonance: 0.2, Attack: 0.2, Sustain: 0.9, Release: 0.8}},
	{nome: "Memory Brass", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 10, Cutoff: 1200, FilterEnv: 0.55, Attack: 0.08, Decay: 0.6, Sustain: 0.7, Release: 0.25, Analog: 0.5}},
	{nome: "2600 Sync Lead", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.4, FilterType: 12, Cutoff: 2200, Resonance: 0.45, FilterEnv: 0.4, Decay: 0.6, Sustain: 0.6, Release: 0.15, VoiceMode: 1, Glide: 0.04, Analog: 0.6}},
	{nome: "Odyssey Duo", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, FilterType: 12, Cutoff: 1500, Resonance: 0.55, FilterEnv: 0.5, Decay: 0.4, Sustain: 0.5, Release: 0.12, VoiceMode: 2, Glide: 0.05, Analog: 0.6}},
	{nome: "Solina Strings", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.9, FilterType: 0, Cutoff: 6000, Attack: 0.35, Sustain: 1.0, Release: 1.2}},
	{nome: "Omni Cellos", v: {OscMode: 15, Waveform: 2, OscCtrl: 0.8, FilterType: 1, Cutoff: 4000, Attack: 0.25, Sustain: 1.0, Release: 1.0}},
	{nome: "Quadra Bass", v: {OscMode: 0, Waveform: 0, FilterType: 12, Cutoff: 600, Resonance: 0.25, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12}},
	{nome: "P5 Brass", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 9, Cutoff: 1100, FilterEnv: 0.5, Attack: 0.05, Decay: 0.5, Sustain: 0.7, Release: 0.3, Analog: 0.6}},
	{nome: "P5 Sync Lead", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.5, LfoDest: 2, LfoShape: 0, LfoRate: 0.3, LfoAmount: 0.25, FilterType: 10, Cutoff: 4000, Resonance: 0.2, Sustain: 0.8, Release: 0.2, VoiceMode: 1, Analog: 0.5}},
	{nome: "Pro-One Bass", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.25, FilterType: 10, Cutoff: 700, Resonance: 0.3, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.5}},
	{nome: "P600 Pad", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 10, Cutoff: 2000, LfoDest: 0, LfoRate: 0.25, LfoAmount: 0.15, Attack: 0.6, Sustain: 0.8, Release: 1.2, Analog: 0.6}},
	{nome: "VS Vector Pad", v: {OscMode: 12, Waveform: 1, Wavetable: 9, OscCtrl: 0.3, FilterType: 10, Cutoff: 5000, Attack: 0.4, Sustain: 0.9, Release: 1.5}},
	{nome: "OB Brass", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 5, Cutoff: 1300, Resonance: 0.2, FilterEnv: 0.55, Attack: 0.06, Decay: 0.6, Sustain: 0.75, Release: 0.3, Analog: 0.7}},
	{nome: "OB-X Stab", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 5, Cutoff: 2600, Resonance: 0.15, Decay: 1.0, Sustain: 0.8, Release: 0.4, Analog: 0.7}},
	{nome: "SEM Bass", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, FilterType: 5, Cutoff: 600, Resonance: 0.45, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, Analog: 0.6}},
	{nome: "Matrix Pad", v: {OscMode: 0, Waveform: 1, OscCtrl: 0.4, FilterType: 10, Cutoff: 1800, LfoDest: 0, LfoRate: 0.3, LfoAmount: 0.3, Attack: 0.9, Sustain: 0.85, Release: 2.0}},
	{nome: "Xpander Pluck", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.5, FilterType: 10, Cutoff: 900, Resonance: 0.3, FilterEnv: 0.7, Decay: 0.4, Sustain: 0.0, Release: 0.4}},
	{nome: "SH Bass", v: {OscMode: 10, Waveform: 1, OscCtrl: 0.3, FilterType: 6, Cutoff: 500, Resonance: 0.35, FilterEnv: 0.55, Decay: 0.3, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Analog: 0.1}},
	{nome: "Jupiter Pad", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 6, Cutoff: 2500, Attack: 0.7, Sustain: 0.85, Release: 1.8, Analog: 0.5}},
	{nome: "Jupiter Brass", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 6, Cutoff: 1100, FilterEnv: 0.55, Attack: 0.07, Decay: 0.5, Sustain: 0.7, Release: 0.25, Analog: 0.5}},
	{nome: "Juno Pad", v: {OscMode: 10, Waveform: 3, OscCtrl: 0.4, LfoDest: 2, LfoRate: 0.6, LfoAmount: 0.4, FilterType: 6, Cutoff: 3000, Attack: 0.5, Sustain: 0.9, Release: 1.5, Analog: 0.1}},
	{nome: "Juno Bass", v: {OscMode: 10, Waveform: 0, FilterType: 6, Cutoff: 700, Resonance: 0.3, FilterEnv: 0.5, Decay: 0.35, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, Analog: 0.1}},
	{nome: "JX Strings", v: {OscMode: 10, Waveform: 2, Unison: 1, FilterType: 6, Cutoff: 3500, Attack: 0.45, Sustain: 1.0, Release: 1.2, Analog: 0.2}},
	{nome: "303 Acid", v: {OscMode: 0, Waveform: 0, FilterType: 11, Cutoff: 500, Resonance: 0.85, FilterEnv: 0.7, Decay: 0.2, Sustain: 0.0, Release: 0.05, VoiceMode: 2, Glide: 0.05, Analog: 0.2}},
	{nome: "303 Square", v: {OscMode: 0, Waveform: 2, FilterType: 11, Cutoff: 600, Resonance: 0.8, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.0, Release: 0.05, VoiceMode: 2, Glide: 0.05, Analog: 0.2}},
	{nome: "D-50 Fantasia", v: {OscMode: 13, Waveform: 4, OscCtrl: 0.7, FilterType: 13, Cutoff: 8000, Decay: 2.0, Sustain: 0.6, Release: 2.5, Analog: 0.1}},
	{nome: "LA Breath Pad", v: {OscMode: 13, Waveform: 0, OscCtrl: 0.6, FilterType: 13, Cutoff: 4000, Attack: 0.3, Sustain: 0.9, Release: 2.0, Analog: 0.1}},
	{nome: "JD Bell Piano", v: {OscMode: 13, Waveform: 1, OscCtrl: 0.8, FilterType: 13, Cutoff: 9000, Decay: 3.0, Sustain: 0.2, Release: 1.2, Analog: 0.1}},
	{nome: "JV Strings", v: {OscMode: 0, Waveform: 1, OscCtrl: 0.5, FilterType: 13, Cutoff: 6000, Attack: 0.4, Sustain: 1.0, Release: 1.2, Analog: 0.2}},
	{nome: "CS-80 Blade", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 8, Cutoff: 1500, Resonance: 0.5, FilterEnv: 0.4, Attack: 0.25, Decay: 2.0, Sustain: 0.8, Release: 2.5, VibMode: 4, VibDepth: 30, Analog: 0.7}},
	{nome: "CS Brass", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 8, Cutoff: 1000, FilterEnv: 0.6, Attack: 0.1, Decay: 0.7, Sustain: 0.7, Release: 0.4, Analog: 0.6}},
	{nome: "DX Tine EP", v: {OscMode: 3, FmPatch: 0}},
	{nome: "DX Solid Bass", v: {OscMode: 3, FmPatch: 1}},
	{nome: "DX Glass Bell", v: {OscMode: 3, FmPatch: 2}},
	{nome: "TX FM Bass", v: {OscMode: 8, Waveform: 0, Wavetable: 8, OscCtrl: 0.5, Decay: 0.4, Sustain: 0.3, Release: 0.1, VoiceMode: 1, Pitch: -12}},
	{nome: "SY Wave Pad", v: {OscMode: 1, Wavetable: 20, OscCtrl: 0.4, FilterType: 13, Cutoff: 7000, Attack: 0.8, Sustain: 0.9, Release: 2.0}},
	{nome: "MS-20 Lead", v: {OscMode: 0, Waveform: 0, FilterType: 7, Cutoff: 1500, Resonance: 0.8, FilterEnv: 0.4, Decay: 0.5, Sustain: 0.6, Release: 0.1, VoiceMode: 1, Analog: 0.6}},
	{nome: "MS-20 Bass", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.2, FilterType: 7, Cutoff: 450, Resonance: 0.6, FilterEnv: 0.6, Decay: 0.3, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6}},
	{nome: "Polysix Pad", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, LfoDest: 2, LfoRate: 0.5, LfoAmount: 0.3, FilterType: 9, Cutoff: 2200, Attack: 0.5, Sustain: 0.9, Release: 1.3, Analog: 0.4}},
	{nome: "Mono/Poly Unison", v: {OscMode: 0, Waveform: 0, Unison: 3, FilterType: 9, Cutoff: 1300, Resonance: 0.4, FilterEnv: 0.5, Decay: 0.6, Sustain: 0.6, Release: 0.15, VoiceMode: 1, Analog: 0.6}},
	{nome: "DW Digital Bell", v: {OscMode: 11, Waveform: 0, Wavetable: 40, OscCtrl: 0.5, FilterType: 9, Cutoff: 5000, Decay: 2.0, Sustain: 0.3, Release: 1.5, Analog: 0.2}},
	{nome: "Wavestation Seq", v: {OscMode: 12, Waveform: 4, Wavetable: 33, OscCtrl: 0.5, FilterType: 13, Cutoff: 6000, Attack: 0.3, Sustain: 0.9, Release: 2.0}},
	{nome: "VCS3 Drone", v: {OscMode: 9, Waveform: 0, OscCtrl: 0.35, FilterType: 11, Cutoff: 1200, Resonance: 0.6, LfoDest: 0, LfoRate: 0.15, LfoAmount: 0.4, Attack: 1.0, Sustain: 1.0, Release: 3.0}},
	{nome: "PPG Wave", v: {OscMode: 11, Waveform: 1, Wavetable: 17, OscCtrl: 0.1, FilterType: 9, Cutoff: 3500, Resonance: 0.3, Decay: 1.5, Sustain: 0.5, Release: 1.0}},
	{nome: "PPG Glass", v: {OscMode: 11, Waveform: 2, Wavetable: 40, OscCtrl: 0.9, FilterType: 9, Cutoff: 5000, Decay: 2.0, Sustain: 0.3, Release: 1.5}},
	{nome: "Microwave Sweep", v: {OscMode: 11, Waveform: 4, Wavetable: 49, LfoDest: 2, LfoRate: 0.2, LfoAmount: 0.4, FilterType: 10, Cutoff: 3000, Attack: 0.3, Sustain: 0.9, Release: 1.5}},
	{nome: "Synthex Lead", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.4, Unison: 1, FilterType: 9, Cutoff: 2500, Resonance: 0.4, Sustain: 0.8, Release: 0.2, VoiceMode: 1, Glide: 0.03, Analog: 0.6}},
	{nome: "Crumar Strings", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.7, FilterType: 0, Cutoff: 3500, Attack: 0.3, Sustain: 1.0, Release: 1.0}},
	{nome: "ESQ Digi Pad", v: {OscMode: 1, Wavetable: 33, OscCtrl: 0.4, FilterType: 10, Cutoff: 2500, Attack: 0.6, Sustain: 0.9, Release: 1.5}},
	{nome: "VFX Choir", v: {OscMode: 5, Waveform: 4, OscCtrl: 0.5, FilterType: 13, Cutoff: 6000, Attack: 0.5, Sustain: 1.0, Release: 1.5}},
	{nome: "Mirage Keys", v: {OscMode: 11, Waveform: 0, Wavetable: 9, OscCtrl: 0.3, FilterType: 9, Cutoff: 1800, Decay: 1.5, Sustain: 0.4, Release: 0.6}},
	{nome: "K5 Additive Bell", v: {OscMode: 5, Waveform: 3, OscCtrl: 0.6, FilterOn: 0, Decay: 3.0, Sustain: 0.0, Release: 2.0}},
	{nome: "K1 Vector Pad", v: {OscMode: 12, Waveform: 2, Wavetable: 24, OscCtrl: 0.6, FilterType: 13, Cutoff: 7000, Attack: 0.5, Sustain: 0.9, Release: 2.0}},
	{nome: "CZ Bass", v: {OscMode: 4, Waveform: 0, OscCtrl: 0.6, FilterOn: 0, Decay: 0.3, Sustain: 0.3, Release: 0.08, VoiceMode: 1, Pitch: -12}},
	{nome: "CZ Reso", v: {OscMode: 4, Waveform: 4, OscCtrl: 0.5, LfoDest: 2, LfoRate: 0.3, LfoAmount: 0.3, FilterOn: 0, Sustain: 0.8, Release: 0.4}},
	{nome: "VZ Metal", v: {OscMode: 14, Waveform: 1, Wavetable: 4, OscCtrl: 0.6, FilterOn: 0, Decay: 2.0, Sustain: 0.2, Release: 1.5}},
	{nome: "VZ Organ", v: {OscMode: 14, Waveform: 4, Wavetable: 0, OscCtrl: 0.4, FilterOn: 0, Sustain: 1.0, Release: 0.1}},
	{nome: "Fairlight Choir", v: {OscMode: 6, Waveform: 0, OscCtrl: 0.3, FilterType: 13, Cutoff: 5000, Attack: 0.3, Sustain: 1.0, Release: 1.5}},
	{nome: "Emulator Flute", v: {OscMode: 7, Waveform: 2, OscCtrl: 0.4, FilterOn: 0, Attack: 0.05, Sustain: 1.0, Release: 0.3}},
	{nome: "Synclavier Bell", v: {OscMode: 2, Waveform: 4, OscCtrl: 0.5, FilterOn: 0, Decay: 3.0, Sustain: 0.0, Release: 2.0}},
	{nome: "Lead Classic 95", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 1, Cutoff: 3000, Resonance: 0.25, FilterEnv: 0.3, Sustain: 0.8, Release: 0.15, VoiceMode: 2, Glide: 0.03, Analog: 0.3}},
	{nome: "Lead Pulse Bass", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.4, FilterType: 1, Cutoff: 600, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.3}}
];
var ORG_FACTORY = [
	{nome: "Organ Init", v: {}},
	{nome: "Jazz B3", v: {Drawbar1: 8, Drawbar2: 8, Drawbar3: 8, Drawbar4: 0, PercOn: 1, PercThird: 1, PercFast: 1}},
	{nome: "Gospel Full", v: {Drawbar1: 8, Drawbar2: 8, Drawbar3: 8, Drawbar4: 8, Drawbar5: 0, Drawbar6: 0, Drawbar7: 0, Drawbar8: 0, Drawbar9: 8, VibOn: 1, VibType: 5}},
	{nome: "Full Organ", v: {Drawbar1: 8, Drawbar2: 8, Drawbar3: 8, Drawbar4: 8, Drawbar5: 8, Drawbar6: 8, Drawbar7: 8, Drawbar8: 8, Drawbar9: 8}},
	{nome: "Soft Ballad", v: {Drawbar1: 8, Drawbar2: 3, Drawbar3: 8, Drawbar4: 0, VibOn: 1, VibType: 2}},
	{nome: "Rock Drive", v: {Drawbar1: 8, Drawbar2: 8, Drawbar3: 8, Drawbar4: 6, Drawbar5: 0, Drawbar6: 4, Drawbar7: 0, Drawbar8: 0, Drawbar9: 0, PercOn: 1, PercFast: 1}},
	{nome: "Vox Continental", v: {OrganModel: 1}},
	{nome: "Farfisa", v: {OrganModel: 2}},
	{nome: "Pipe Organ 1", v: {OrganModel: 3}},
	{nome: "Pipe Organ 2", v: {OrganModel: 4}}
];
var SOUND_FILE = {syn: FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/synth-sons.json"),
	org: FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/orgao-sons.json")};
var SOUND_USER = {syn: [], org: []};
function loadUserSounds()
{
	for (var t of ["syn", "org"])
	{
		SOUND_USER[t].clear();
		var f = SOUND_FILE[t];
		if (isDefined(f) && f.isFile())
		{
			var o = f.loadAsObject();
			if (isDefined(o) && isDefined(o.lista)) for (var e of o.lista) SOUND_USER[t].push(e);
		}
	}
}
loadUserSounds();
// amostras Nord da pasta NORD (catálogo do motor): vêm depois dos sons de fábrica e do usuário.
// Cada uma: {nome, cat, nord: caminho, v: {}} (v vazio = o synth da camada fica no Synth Init,
// que é o que toca se a amostra não abrir)
var NORD_SMP = [];
// o que cada camada está tocando (vai junto no preset, no painel KVNames);
// synSmp = amostra Nord de cada camada do synth ("" = motor do synth)
var NAMES = {pnoA: "", pnoB: "", pnoBPath: "", pnoBIdx: -1, syn: ["Synth Init", "Synth Init", "Synth Init", "Synth Init"], org: ["Organ Init", "Organ Init"],
	synIdx: [0, 0, 0, 0], orgIdx: [0, 0], synSmp: ["", "", "", ""]};
var KVNames = Content.addPanel("KVNames", 0, 0);
KVNames.setPosition(0, 0, 1, 1);
KVNames.set("visible", false);
KVNames.set("saveInPreset", true);
function saveNames() { KVNames.setValue(NAMES); }
function soundList(t) { return t == "syn" ? SYN_FACTORY : ORG_FACTORY; }
function soundCount(t) { return soundList(t).length + SOUND_USER[t].length + (t == "syn" ? NORD_SMP.length : 0); }
function soundAt(t, i)
{
	var nf = soundList(t).length;
	var nu = SOUND_USER[t].length;
	if (i < nf) return soundList(t)[i];
	if (i < nf + nu) return SOUND_USER[t][i - nf];
	return NORD_SMP[i - nf - nu];
}
// biblioteca de onde vem o som i: Fábrica, Meus sons ou a categoria da amostra da pasta NORD
function soundGroup(t, i)
{
	var nf = soundList(t).length;
	var nu = SOUND_USER[t].length;
	if (i < nf) return "Fábrica";
	if (i < nf + nu) return "Meus sons";
	var c = NORD_SMP[i - nf - nu].cat;
	return (isDefined(c) && c != "") ? "Nord " + c : "Nord";
}
// amostra Nord na camada l do synth ("" = volta para o motor do synth)
function synSample(l, path)
{
	if (NAMES.synSmp[l] == path) return;
	NAMES.synSmp[l] = path;
	kvSend("SL" + (l + 1) + "|" + path);
}

function setBtnRaw(id, v)
{
	Content.getComponent(id).setValue(v);
	if (isDefined(LED_OF[id])) Content.getComponent(LED_OF[id]).setValue(v);
}
function setBtn(id, v)
{
	Content.getComponent(id).setValue(v);
	if (isDefined(LED_OF[id])) Content.getComponent(LED_OF[id]).setValue(v);
}

// telas: o que toca em cada seção / camada
function onLayers(s)
{
	var t = "";
	var j = 0;
	for (j = 0; j < LAYERS[s].length; j++)
		if (kvGet(s + "Layer" + LAYER_ABC[j] + "On") > 0.5) t += (t == "" ? "" : " ") + LAYER_ABC[j];
	return t == "" ? "nenhuma" : t;
}
function layerNames(s, arr)
{
	var t = "";
	var j = 0;
	for (j = 0; j < arr.length; j++)
		if (kvGet(s + "Layer" + LAYER_ABC[j] + "On") > 0.5 && arr[j] != "") t += (t == "" ? "" : " + ") + arr[j];
	return t == "" ? "– – –" : t;
}
function updateScreens()
{
	kvTela("Screen_1_L3", "Piano: " + layerNames("Piano", [NAMES.pnoA, NAMES.pnoB]));
	kvTela("Screen_1_L4", "Synth: " + layerNames("Synth", NAMES.syn));
	kvTela("Screen_1_L5", "Organ: " + layerNames("Organ", NAMES.org));
	var ls = LAYER.syn;
	kvTela("Screen_3_L1", "<  " + NAMES.syn[ls] + "  >");
	kvTela("Screen_3_L3", "<  " + soundGroup("syn", NAMES.synIdx[ls]) + "  >   " + LAYER_ABC[ls] + "  " + fmtNum(NAMES.synIdx[ls] + 1, 0) + "/" + fmtNum(soundCount("syn"), 0));
	kvTela("Screen_3_L4", "Ligadas: " + onLayers("Synth"));
	var lo = LAYER.org;
	var db = "";
	for (k = 1; k <= 9; k++) db += fmtNum(Math.round(kvGet("Drawbar" + k)), 0);
	kvTela("Screen_4_L1", "<  " + NAMES.org[lo] + "  >");
	kvTela("Screen_4_L2", "<  " + LISTS.model[Math.round(kvGet("OrganModel"))] + " " + db + "  >");
	kvTela("Screen_4_L3", "Camada " + LAYER_ABC[lo] + "   " + fmtNum(NAMES.orgIdx[lo] + 1, 0) + " / " + fmtNum(soundCount("org"), 0));
}

// painel volta a mostrar a camada escolhida
function syncSynthPanel()
{
	var m = Math.round(kvGet("ArpMode"));
	arpOn = m > 0;
	if (m == 5) arpMode = 1;
	else if (m == 6) arpMode = 2;
	else if (m > 0) { arpMode = 0; arpDir = m - 1; }
	var vm = Math.round(kvGet("VibMode"));
	if (vm > 0) vibSel = vm;
	setBtn("Btn_17", arpOn ? 1 : 0);
	setBtn("Btn_19", vm > 0 ? 1 : 0);
	setBtn("Btn_22", kvGet("FilterOn"));
	refreshDisplays();
	showFmName();
}
function syncOrganPanel()
{
	for (k = 1; k <= 9; k++) Content.getComponent("Drawbar_" + k).setValue(kvGet("Drawbar" + k));
	setBtn("Btn_23", kvGet("PercOn"));
	setBtn("Btn_24", kvGet("VibOn"));
	refreshDisplays();
}
function selectLayer(s, l)
{
	var arr = LAYERS[s];
	var j = 0;
	if (s == "Synth" && l >= 2) { SYN_CD.l = l; synColumn(); }
	for (j = 0; j < arr.length; j++) if (!isDefined(arr[j].shared)) setBtn(arr[j].sel, (j == l || (j == 2 && l == 3)) ? 1 : 0);
	if (s == "Piano") { LAYER.pno = l; if (isDefined(HOOK.pianoLayer)) HOOK.pianoLayer(); }
	else if (s == "Synth") { LAYER.syn = l; syncSynthPanel(); }
	else { LAYER.org = l; syncOrganPanel(); }
	updateScreens();
}
function applySound(t, i)
{
	var snd = soundAt(t, i);
	var keys = t == "syn" ? SYN_LAYER_P : ORG_LAYER_P;
	KV_BULK.on = true;
	for (var n of keys) kvSet(n, isDefined(snd.v[n]) ? snd.v[n] : KVP_RANGE[KVP[n]][2]);
	KV_BULK.on = false;
	KVState.setValue(kvValues);
	if (t == "syn")
	{
		synSample(LAYER.syn, isDefined(snd.nord) ? snd.nord : "");
		NAMES.syn[LAYER.syn] = snd.nome; NAMES.synIdx[LAYER.syn] = i; syncSynthPanel();
	}
	else { NAMES.org[LAYER.org] = snd.nome; NAMES.orgIdx[LAYER.org] = i; syncOrganPanel(); }
	saveNames();
	updateScreens();
}
function soundStep(t, dir)
{
	var cur = t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org];
	var n = soundCount(t);
	applySound(t, (cur + dir + n) % n);
}
// GRAVAR SOM / APAGAR SOM (no EDITAR do synth e do órgão)
function saveUserSound(t)
{
	var keys = t == "syn" ? SYN_LAYER_P : ORG_LAYER_P;
	var v = {};
	for (var n of keys) v[n] = kvGet(n);
	var nome = (t == "syn" ? "Meu synth " : "Meu orgao ") + fmtNum(SOUND_USER[t].length + 1, 0);
	SOUND_USER[t].push({nome: nome, v: v});
	SOUND_FILE[t].writeObject({lista: SOUND_USER[t]});
	var i = soundList(t).length + SOUND_USER[t].length - 1;
	if (t == "syn") { synSample(LAYER.syn, ""); NAMES.syn[LAYER.syn] = nome; NAMES.synIdx[LAYER.syn] = i; }
	else { NAMES.org[LAYER.org] = nome; NAMES.orgIdx[LAYER.org] = i; }
	saveNames();
	updateScreens();
}
function deleteUserSound(t)
{
	var cur = t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org];
	var u = cur - soundList(t).length;
	if (u < 0 || u >= SOUND_USER[t].length) return false; // sons de fábrica e amostras Nord não se apagam
	SOUND_USER[t].removeElement(u);
	SOUND_FILE[t].writeObject({lista: SOUND_USER[t]});
	applySound(t, 0);
	return true;
}

function layerGain(s, l, v) { kvSet(s + "Layer" + LAYER_ABC[l] + "Gain", v * 1.4); }
function layerOn(s, l, v) { kvSet(s + "Layer" + LAYER_ABC[l] + "On", v > 0.5 ? 1 : 0); updateScreens(); }

// cada controle: id -> função que recebe o valor
var CONTROL = {};

function onControl(component, value)
{
	var id = component.get("id");
	if (isDefined(LED_OF[id])) Content.getComponent(LED_OF[id]).setValue(value);
	var f = CONTROL[id];
	if (isDefined(f)) f(value);
	if (id.indexOf("Drawbar_") == 0) updateScreens();
}

// (funções com estado: HISE não captura variáveis em laço, então cada uma é escrita à parte)
CONTROL["Piano_OnOff"] = function(v) { applySection("Piano"); };
CONTROL["Synth_OnOff"] = function(v) { applySection("Synth"); };
CONTROL["Organ_OnOff"] = function(v) { applySection("Organ"); };
CONTROL["Btn_ON_OFF_1"] = function(v) { layerOn("Piano", 0, v); };
CONTROL["Btn_ON_OFF_2"] = function(v) { layerOn("Piano", 1, v); };
CONTROL["Btn_ON_OFF_3"] = function(v) { layerOn("Synth", 0, v); };
CONTROL["Btn_ON_OFF_4"] = function(v) { layerOn("Synth", 1, v); };
CONTROL["Btn_ON_OFF_5"] = function(v) { layerOn("Synth", SYN_CD.l, v); };
CONTROL["Btn_ON_OFF_6"] = function(v) { layerOn("Organ", 0, v); };
CONTROL["Btn_ON_OFF_7"] = function(v) { layerOn("Organ", 1, v); };
CONTROL["Fader_1"] = function(v) { layerGain("Piano", 0, v); };
CONTROL["Fader_2"] = function(v) { layerGain("Piano", 1, v); };
CONTROL["Fader_3"] = function(v) { layerGain("Synth", 0, v); };
CONTROL["Fader_4"] = function(v) { layerGain("Synth", 1, v); };
CONTROL["Fader_5"] = function(v) { layerGain("Synth", SYN_CD.l, v); };
CONTROL["Fader_6"] = function(v) { layerGain("Organ", 0, v); };
CONTROL["Fader_7"] = function(v) { layerGain("Organ", 1, v); };
CONTROL["Btn_SELECT_1"] = function(v) { selectLayer("Piano", 0); };
CONTROL["Btn_SELECT_2"] = function(v) { selectLayer("Piano", 1); };
CONTROL["Btn_SELECT_3"] = function(v) { selectLayer("Synth", 0); };
CONTROL["Btn_SELECT_4"] = function(v) { selectLayer("Synth", 1); };
CONTROL["Btn_SELECT_5"] = function(v) { selectLayer("Synth", LAYER.syn >= 2 ? 5 - LAYER.syn : SYN_CD.l); };
CONTROL["Btn_SELECT_6"] = function(v) { selectLayer("Organ", 0); };
CONTROL["Btn_SELECT_7"] = function(v) { selectLayer("Organ", 1); };
// SOLO: só as seções em solo soam
function applySolo()
{
	var m = 0;
	if (Content.getComponent("Piano_Solo").getValue() > 0.5) m += 1;
	if (Content.getComponent("Synth_Solo").getValue() > 0.5) m += 2;
	if (Content.getComponent("Organ_Solo").getValue() > 0.5) m += 4;
	kvSet("SoloMask", m);
}
CONTROL["Piano_Solo"] = function(v) { applySolo(); };
CONTROL["Synth_Solo"] = function(v) { applySolo(); };
CONTROL["Organ_Solo"] = function(v) { applySolo(); };
// TRANSPOSE (– / +), M. EFX, PANIC, TAP do tempo, EFFECTS ON/OFF, KB HOLD, ENVELOPE dos osciladores
function showTranspose()
{
	var t = Math.round(kvGet("Transpose"));
	Content.getComponent("Disp_1").set("text", (t > 0 ? "+" : "") + fmtNum(t, 0));
}
CONTROL["Btn_1"] = function(v) { if (v > 0.5) { kvSet("Transpose", kvGet("Transpose") - 1); showTranspose(); } };
CONTROL["Btn_2"] = function(v) { if (v > 0.5) { kvSet("Transpose", kvGet("Transpose") + 1); showTranspose(); } };
CONTROL["Btn_3"] = function(v) { kvSet("MasterFxOn", v); };
CONTROL["Btn_4"] = function(v) { if (v > 0.5) { kvSet("Panic", (kvGet("Panic") + 1) % 1000); kvTela("Screen_1_L6", "PANIC: todas as notas soltas"); } };
var tapTimes = [];
CONTROL["Btn_5"] = function(v)
{
	if (v < 0.5) return;
	var now = Engine.getUptime();
	if (tapTimes.length > 0 && now - tapTimes[tapTimes.length - 1] > 2.0) tapTimes.clear();
	tapTimes.push(now);
	if (tapTimes.length > 4) tapTimes.removeElement(0);
	if (tapTimes.length >= 2)
	{
		var bpm = 60.0 * (tapTimes.length - 1) / (tapTimes[tapTimes.length - 1] - tapTimes[0]);
		kvSet("TempoBpm", Math.round(bpm));
		showDisp("Disp_3");
	}
};
CONTROL["Btn_27"] = function(v) { kvSet("EffectsOn", v); };
CONTROL["Btn_18"] = function(v) { kvSet("ArpHold", v); };
CONTROL["Btn_20"] = function(v) { kvSet("OscEnvOn", v); };
CONTROL["Piano_Pan"] = function(v) { kvSet("PianoPan", v * 2 - 1); };
CONTROL["Synth_Pan"] = function(v) { kvSet("SynthPan", v * 2 - 1); };
CONTROL["Organ_Pan"] = function(v) { kvSet("OrganPan", v * 2 - 1); };
CONTROL["MasterLevel"] = function(v) { kvSet("MasterGain", v * 1.5); };

function octStep(s, dir)
{
	var o = Math.range(kvGet(s + "Octave") + dir, -2, 2);
	kvSet(s + "Octave", o);
	Content.getComponent(SECTION[s].oct).set("text", "OCT:" + (o > 0 ? "+" : "") + fmtNum(o, 0));
}
CONTROL["Btn_OctDown_1"] = function(v) { if (v > 0.5) octStep("Piano", -1); };
CONTROL["Btn_OctUp_1"] = function(v) { if (v > 0.5) octStep("Piano", 1); };
CONTROL["Btn_OctDown_2"] = function(v) { if (v > 0.5) octStep("Synth", -1); };
CONTROL["Btn_OctUp_2"] = function(v) { if (v > 0.5) octStep("Synth", 1); };
CONTROL["Btn_OctDown_3"] = function(v) { if (v > 0.5) octStep("Organ", -1); };
CONTROL["Btn_OctUp_3"] = function(v) { if (v > 0.5) octStep("Organ", 1); };

// órgão
for (k = 1; k <= 9; k++) Content.getComponent("Drawbar_" + k).set("saveInPreset", false);
CONTROL["Drawbar_1"] = function(v) { kvSet("Drawbar1", v); };
CONTROL["Drawbar_2"] = function(v) { kvSet("Drawbar2", v); };
CONTROL["Drawbar_3"] = function(v) { kvSet("Drawbar3", v); };
CONTROL["Drawbar_4"] = function(v) { kvSet("Drawbar4", v); };
CONTROL["Drawbar_5"] = function(v) { kvSet("Drawbar5", v); };
CONTROL["Drawbar_6"] = function(v) { kvSet("Drawbar6", v); };
CONTROL["Drawbar_7"] = function(v) { kvSet("Drawbar7", v); };
CONTROL["Drawbar_8"] = function(v) { kvSet("Drawbar8", v); };
CONTROL["Drawbar_9"] = function(v) { kvSet("Drawbar9", v); };
CONTROL["Btn_23"] = function(v) { kvSet("PercOn", v); };
CONTROL["Btn_24"] = function(v) { kvSet("VibOn", v); };
CONTROL["Btn_25"] = function(v) { kvSet("RotaryOn", v); Content.getComponent("Led_32").setValue(v); };
CONTROL["Btn_26"] = function(v)
{
	kvSet("RotaryFast", v);
	Content.getComponent("Led_33").setValue(1 - v);
	Content.getComponent("Led_34").setValue(v);
	Content.getComponent("Led_32").setValue(kvGet("RotaryOn")); // o LED de liga da Leslie
};

// synth
CONTROL["Btn_22"] = function(v) { kvSet("FilterOn", v); };
CONTROL["Btn_19"] = function(v) { applyVib(); };
CONTROL["Btn_17"] = function(v) { arpOn = v > 0.5; applyArp(); };
CONTROL["Btn_16"] = function(v) { envPage = v > 0.5; for (var id of ENV_PAGE) showDisp(id); };
CONTROL["Btn_21"] = function(v) { Content.getComponent("Btn_16").setValue(v); envPage = v > 0.5; for (var id of ENV_PAGE) showDisp(id); };

// ---------- coluna de efeitos ----------
var FX_KNOB = {
	"Mod1_Rate": {k: "Mod1Rate", curve: 0},
	"Mod1_Amount": {k: "Mod1Amount", curve: 1},
	"Mod2_Rate": {k: "Mod2Rate", curve: 0},
	"Mod2_Amount": {k: "Mod2Amount", curve: 1},
	"AmpEq_Drive": {k: "Drive", curve: 1},
	"AmpEq_Bass": {k: "Bass", curve: 1},
	"AmpEq_Mid": {k: "Mid", curve: 1},
	"AmpEq_Treble": {k: "Treble", curve: 1},
	"Comp_Amount": {k: "CompAmount", curve: 1},
	"Delay_Time": {k: "DelayTime", curve: 0},
	"Delay_Feedb": {k: "DelayFeedback", curve: 1},
	"Delay_Mix": {k: "DelayMix", curve: 1},
	"Reverb_Mix": {k: "ReverbMix", curve: 1}
};
var FX_BUTTON = {"Mod1_OnOff": "Mod1On", "Mod2_OnOff": "Mod2On", "AmpEq_OnOff": "AmpOn", "Comp_OnOff": "CompOn", "Delay_OnOff": "DelayOn", "Reverb_OnOff": "ReverbOn"};
var FX_LED = {"Mod1_OnOff": "Mod1_Led", "Mod2_OnOff": "Mod2_Led", "AmpEq_OnOff": "AmpEq_Led", "Comp_OnOff": "Comp_Led", "Delay_OnOff": "Delay_Led", "Reverb_OnOff": "Reverb_Led"};
var FOCUS = ["Focus_Master", "Focus_Piano", "Focus_Synth", "Focus_Organ"];

function onFxKnob(component, value)
{
	var e = FX_KNOB[component.get("id")];
	var name = fxKey(e.k);
	kvSet(name, fromNorm(e, value, KVP_RANGE[KVP[name]]));
}
// TONE do reverb: escuro / normal / claro
function onReverbTone(component, value)
{
	kvSet(fxKey("ReverbColor"), value < 0.33 ? 2 : (value > 0.66 ? 1 : 0));
}
function onFxButton(component, value)
{
	var id = component.get("id");
	Content.getComponent(FX_LED[id]).setValue(value);
	kvSet(fxKey(FX_BUTTON[id]), value);
}

// mostra na coluna os valores da cadeia em foco
function refreshFx()
{
	for (var id of FX_KNOB)
	{
		var e = FX_KNOB[id];
		var name = fxKey(e.k);
		Content.getComponent(id).setValue(toNorm(e, kvGet(name), KVP_RANGE[KVP[name]]));
	}
	var c = kvGet(fxKey("ReverbColor"));
	Content.getComponent("Reverb_Tone").setValue(c == 2 ? 0.15 : (c == 1 ? 0.85 : 0.5));
	for (var id of FX_BUTTON)
	{
		var on = kvGet(fxKey(FX_BUTTON[id]));
		Content.getComponent(id).setValue(on);
		Content.getComponent(FX_LED[id]).setValue(on);
	}
	for (var id of DISP) if (isDefined(DISP[id].fx)) showDisp(id);
	showDisp("Disp_58");
	showDisp("Disp_51");
}

function onFocus(component, value)
{
	var id = component.get("id");
	focus = FOCUS.indexOf(id);
	for (var f of FOCUS)
	{
		Content.getComponent(f).setValue(f == id ? 1 : 0);
		Content.getComponent(f + "_Led").setValue(f == id ? 1 : 0);
	}
	refreshFx();
}

for (var id of FX_KNOB) { Content.getComponent(id).set("saveInPreset", false); Content.getComponent(id).setControlCallback(onFxKnob); }
Content.getComponent("Reverb_Tone").set("saveInPreset", false);
Content.getComponent("Reverb_Tone").setControlCallback(onReverbTone);
for (var id of FX_BUTTON) Content.getComponent(id).setControlCallback(onFxButton);
for (var f of FOCUS) Content.getComponent(f).setControlCallback(onFocus);

// TAP do delay: tempo entre os dois últimos toques
var lastTap = 0.0;
function onTap(component, value)
{
	if (value < 0.5) return;
	var now = Engine.getUptime();
	var dt = now - lastTap;
	lastTap = now;
	if (dt > 0.05 && dt < 2.0) { kvSet(fxKey("DelayTime"), dt * 1000); refreshFx(); }
}
Content.getComponent("Delay_Tap").set("isMomentary", true);
Content.getComponent("Delay_Tap").setControlCallback(onTap);

// ---------- piano: escolha pela biblioteca (botões SAVE/+ e DEL/– do piano) ----------
var PIANOS = [];
var pianoIndex = -1;
// pianos elétricos modelados (sem arquivo): vêm primeiro na lista
var MODELS = [
	{nome: "Rhodes Mk1 Stage", cat: "EP modelado", model: 1, path: ""},
	{nome: "Rhodes Suitcase", cat: "EP modelado", model: 2, path: ""},
	{nome: "Wurlitzer 200A", cat: "EP modelado", model: 3, path: ""},
	{nome: "Clavinet D6", cat: "EP modelado", model: 4, path: ""},
	{nome: "Yamaha CP-70", cat: "EP modelado", model: 5, path: ""},
	{nome: "Yamaha CP-80", cat: "EP modelado", model: 6, path: ""}
];
// pasta dos pianos escolhida no botão PASTA NORD (fica salva em kvnord\pasta-pianos.txt);
// sem ela, usa a lista do kv-biblioteca
var PIANO_DIR_FILE = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/pasta-pianos.txt");
function scanPianoDir(dir)
{
	for (var w of ["*.npno", "*.sfz"])
		for (var f of FileSystem.findFiles(dir, w, true))
			PIANOS.push({nome: f.toString(1), cat: "Nord", model: 0, path: f.toString(0).replace("\\", "/")});
}
// catálogo da pasta NORD que o motor grava (pianos, amostras e programas, inclusive o que está
// dentro de backups .ns4b e pacotes .ns4pbundle; ver nordlib.rs)
var CATALOG_FILE = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/catalogo.json");
var CAT = {pasta: "", token: "", lendo: false, programas: [], pacotes: [], erros: []};
var NPROG = {i: 0};
function baseName(path)
{
	var n = path.substring(path.lastIndexOf("/") + 1, path.length);
	return n.lastIndexOf(".") > 0 ? n.substring(0, n.lastIndexOf(".")) : n;
}
// o que o programa Nord usa (para a tela do SETTINGS)
function nordProgramText(p)
{
	var t = "";
	var i = 0;
	for (i = 0; i < p.pianos.length; i++) if (p.pianos[i] != "") t += (t == "" ? "" : ", ") + baseName(p.pianos[i]);
	for (i = 0; i < p.amostras.length; i++) if (p.amostras[i] != "") t += (t == "" ? "" : ", ") + baseName(p.amostras[i]);
	if (p.faltando.length > 0) t += (t == "" ? "" : "  |  ") + "na pasta não tem: " + p.faltando.join(", ") + " (usa o modelo)";
	if (t == "") t = "sem lista de timbres (só o que o programa liga)";
	return t;
}
function loadCatalog()
{
	CAT.programas.clear();
	CAT.pacotes.clear();
	CAT.erros.clear();
	if (!isDefined(CATALOG_FILE) || !CATALOG_FILE.isFile()) return false;
	var c = CATALOG_FILE.loadAsObject();
	if (!isDefined(c) || !isDefined(c.pianos)) return false;
	CAT.pasta = c.pasta;
	for (var p of c.pianos) PIANOS.push({nome: p.nome, cat: p.cat, model: 0, path: p.path});
	for (var a of c.amostras) NORD_SMP.push({nome: a.nome, cat: a.cat, nord: a.path, v: {}});
	for (var p of c.programas) CAT.programas.push(p);
	for (var p of c.pacotes) CAT.pacotes.push(p);
	for (var e of c.erros) CAT.erros.push(e);
	return PIANOS.length > MODELS.length || NORD_SMP.length > 0 || CAT.programas.length > 0;
}
function loadLibrary()
{
	PIANOS.clear();
	for (var m of MODELS) PIANOS.push(m);
	NORD_SMP.clear();
	if (loadCatalog()) return;
	// sem catálogo (pasta ainda não lida): a pasta escolhida ou a lista do kv-biblioteca
	if (isDefined(PIANO_DIR_FILE) && PIANO_DIR_FILE.isFile())
	{
		var d = FileSystem.fromAbsolutePath(PIANO_DIR_FILE.loadAsString().trim());
		if (isDefined(d) && d.isDirectory()) { scanPianoDir(d); return; }
	}
	var f = FileSystem.fromAbsolutePath("C:/KV/Biblioteca/biblioteca.json");
	if (!isDefined(f) || !f.isFile()) return;
	var lib = f.loadAsObject();
	var base = lib.pasta.replace("\\", "/");
	for (var it of lib.itens)
		if (it.destino == "Piano" && (it.formato.indexOf(".npno") != -1 || it.formato.indexOf(".sfz") != -1))
			PIANOS.push({nome: it.nome, cat: it.categoria, model: 0, path: base + "/" + it.caminho});
}
loadLibrary();

// gravações que dão voz aos pianos elétricos (como no Keyscape: o som é a gravação,
// os ajustes do EDITAR moldam). Procura na biblioteca pelo nome, na ordem de preferência.
// Índice = modelo (4, o Clavinet, não tem gravação). Sem gravação, toca o modelo físico.
var EP_FILE = ["", "", "", "", "", "", ""];
var EP_KEYS = [[], ["deep timbre", "mk i", "mk1", "ep1"], ["ideal timbre", "suitcase", "ep2"], ["wurlitzer 2", "wurlitzer", "wurli"], [],
	["cp70", "cp-70", "cp 70"], ["cp80", "cp-80", "cp 80", "egrand", "electric grand", "e-grand"]];
// nomes que não servem para o modelo (o "EGrand" genérico do CP-80 não pode pegar um CP-70)
var EP_SKIP = [[], [], [], [], [], [], ["cp70", "cp-70", "cp 70"]];
function epNameOk(m, nome)
{
	for (var sk of EP_SKIP[m]) if (nome.indexOf(sk) != -1) return false;
	return true;
}
function findEpFiles()
{
	var m = 1;
	for (m = 1; m <= 6; m++) EP_FILE[m] = "";
	for (m = 1; m <= 6; m++)
	{
		for (var k of EP_KEYS[m])
		{
			if (EP_FILE[m] != "") break;
			for (var p of PIANOS)
				if (p.model == 0 && (p.path.indexOf(".npno") != -1 || (m >= 5 && p.path.indexOf(".sfz") != -1)) && p.nome.toLowerCase().indexOf(k) != -1 && epNameOk(m, p.nome.toLowerCase())) { EP_FILE[m] = p.path; break; }
		}
	}
	// CP-80 sem gravação Nord: as gravações livres do Greg Sullivan (SFZ + FLAC), se estiverem
	// em C:\KV\KVStage\CP80 (github.com/sfzinstruments/GregSullivan.E-Pianos, pasta CP80)
	var cp = FileSystem.fromAbsolutePath("C:/KV/KVStage/CP80/CP80.sfz");
	if (EP_FILE[6] == "" && isDefined(cp) && cp.isFile()) EP_FILE[6] = cp.toString(0).replace("\\", "/");
}
findEpFiles();



function showPiano(name, cat)
{
	kvTela("Screen_2_L1", "<  " + cat + "  >");
	kvTela("Screen_2_L2", "<  " + name + "  >");
	if (LAYER.pno == 0) NAMES.pnoA = name;
	else NAMES.pnoB = name;
	saveNames();
	updateScreens();
}

// o último piano da camada A fica em kvnord\piano-a.txt (piano.txt guarda só o último pedido,
// que pode ser de outra coisa) e abre de novo quando o KV Stage abre
var PIANO_A_FILE = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/piano-a.txt");
function loadPianoPath(path)
{
	if (!NORD_IMPORT.on) PIANO_A_FILE.writeString(path);
	kvSend(path);
	KVPianoPath.setValue(path);
}
// abre as gravações, uma de cada vez (o motor lê o pedido em piano.txt)
var epLoadStep = 0;
var EpLoadTimer = Engine.createTimerObject();
EpLoadTimer.setTimerCallback(function()
{
	epLoadStep = epLoadStep + 1;
	if (epLoadStep > 6) { this.stopTimer(); return; }
	if (EP_FILE[epLoadStep] == "") return;
	kvSend("EP" + epLoadStep + "|" + EP_FILE[epLoadStep]);
});
EpLoadTimer.startTimer(1500);

// ---------- pasta NORD: o motor lê tudo e os painéis trocam de timbre pelo catálogo ----------
// A pasta é a escolhida em PASTA NORD / SETTINGS (kvnord\pasta-pianos.txt; pode ser também um
// backup .ns4b ou um pacote sozinho) ou, sem escolha, a que o motor acha sozinho (área de
// trabalho\Nova pasta\NORD, também dentro do OneDrive). Ao terminar, o motor grava
// kvnord\catalogo.json com o token do pedido; este timer espera por ele.
var scanWait = 0;
var ScanTimer = Engine.createTimerObject();
function nordFolderSetting()
{
	if (isDefined(PIANO_DIR_FILE) && PIANO_DIR_FILE.isFile()) return PIANO_DIR_FILE.loadAsString().trim();
	return "";
}
function nordScan()
{
	CAT.token = "t" + Math.randInt(100000, 999999);
	CAT.lendo = true;
	scanWait = 0;
	kvSend("SCAN|" + CAT.token + "|" + nordFolderSetting());
	kvTela("Screen_1_L6", "Pasta NORD: lendo...");
	if (isDefined(HOOK.catalog)) HOOK.catalog();
	ScanTimer.startTimer(500);
}
function catalogReady()
{
	var oldEp = [];
	for (var e of EP_FILE) oldEp.push(e);
	loadLibrary();
	findEpFiles();
	// gravações dos pianos elétricos: abre de novo só se mudaram
	var changed = false;
	var m = 0;
	for (m = 0; m < EP_FILE.length; m++) if (EP_FILE[m] != oldEp[m]) changed = true;
	if (changed) { epLoadStep = 0; EpLoadTimer.startTimer(1500); }
	// o piano que está tocando continua escolhido (acha a posição dele na lista nova)
	var cur = KVPianoPath.getValue();
	if (pianoIndex >= MODELS.length || pianoIndex >= PIANOS.length) pianoIndex = -1;
	if (isDefined(cur) && typeof(cur) == "string" && cur != "")
		for (m = 0; m < PIANOS.length; m++) if (PIANOS[m].path == cur) pianoIndex = m;
	var t = "NORD: " + fmtNum(PIANOS.length - MODELS.length, 0) + " pianos, " + fmtNum(NORD_SMP.length, 0) + " amostras, "
		+ fmtNum(CAT.programas.length, 0) + " programas";
	if (PIANOS.length == MODELS.length && NORD_SMP.length == 0) t = CAT.erros.length > 0 ? CAT.erros[0] : "NORD: nada encontrado (tocando os modelos)";
	kvTela("Screen_1_L6", t);
	updateScreens();
	if (isDefined(HOOK.catalog)) HOOK.catalog();
}
ScanTimer.setTimerCallback(function()
{
	scanWait = scanWait + 1;
	var ok = false;
	if (isDefined(CATALOG_FILE) && CATALOG_FILE.isFile())
		ok = CATALOG_FILE.loadAsString().indexOf("\"token\": \"" + CAT.token + "\"") != -1;
	if (ok)
	{
		this.stopTimer();
		CAT.lendo = false;
		catalogReady();
	}
	else if (scanWait > 360)
	{
		// 3 minutos sem resposta: kv_nord.dll antiga (sem leitura da pasta) ou pasta enorme
		this.stopTimer();
		CAT.lendo = false;
		kvTela("Screen_1_L6", "Pasta NORD: o motor não respondeu (atualize a kv_nord.dll)");
		if (isDefined(HOOK.catalog)) HOOK.catalog();
	}
});

// espera o dedo parar antes de abrir (cada piano XL tem mais de 1 GB)
function loadPianoB(path)
{
	NAMES.pnoBPath = path;
	saveNames();
	kvSend("PB|" + path);
}
var PianoTimer = Engine.createTimerObject();
PianoTimer.setTimerCallback(function()
{
	this.stopTimer();
	if (pianoIndex < 0) return;
	if (LAYER.pno == 1)
	{
		// camada B: outro piano de amostras
		if (NAMES.pnoBIdx < 0) return;
		loadPianoB(PIANOS[NAMES.pnoBIdx].path);
		return;
	}
	var p = PIANOS[pianoIndex];
	kvSet("PianoModel", p.model);
	if (p.model == 0) loadPianoPath(p.path);
});
// camada B do piano: só pianos de amostras (os modelados ficam na camada A)
function pianoBStep(dir)
{
	var n = PIANOS.length;
	var i = NAMES.pnoBIdx;
	var tries = 0;
	for (tries = 0; tries < n; tries++)
	{
		i = (i + dir + n) % n;
		if (PIANOS[i].model == 0) break;
	}
	if (PIANOS[i].model != 0) { kvTela("Screen_2_L3", "sem pianos de amostras"); return; }
	NAMES.pnoBIdx = i;
	showPiano(PIANOS[i].nome, PIANOS[i].cat);
	kvTela("Screen_2_L3", "Camada B   " + fmtNum(i + 1, 0) + " / " + fmtNum(n, 0));
	PianoTimer.startTimer(700);
}
HOOK.pianoLayer = function()
{
	if (LAYER.pno == 1)
	{
		kvTela("Screen_2_L1", "<  Camada B  >");
		kvTela("Screen_2_L2", "<  " + (NAMES.pnoB == "" ? "escolha com SAVE/+" : NAMES.pnoB) + "  >");
		kvTela("Screen_2_L3", "Camada B");
	}
	else if (pianoIndex >= 0)
	{
		kvTela("Screen_2_L1", "<  " + PIANOS[pianoIndex].cat + "  >");
		kvTela("Screen_2_L2", "<  " + PIANOS[pianoIndex].nome + "  >");
		kvTela("Screen_2_L3", "Camada A   " + fmtNum(pianoIndex + 1, 0) + " / " + fmtNum(PIANOS.length, 0));
	}
};

function pianoStep(dir)
{
	if (PIANOS.length == 0) { kvTela("Screen_2_L3", "biblioteca vazia"); return; }
	if (LAYER.pno == 1) { pianoBStep(dir); return; }
	pianoIndex = (pianoIndex + dir + PIANOS.length) % PIANOS.length;
	showPiano(PIANOS[pianoIndex].nome, PIANOS[pianoIndex].cat);
	kvTela("Screen_2_L3", "Camada A   " + fmtNum(pianoIndex + 1, 0) + " / " + fmtNum(PIANOS.length, 0));
	PianoTimer.startTimer(700);
}
CONTROL["Btn_SAVE_1"] = function(v) { if (v > 0.5) pianoStep(1); };
CONTROL["Btn_DEL_1"] = function(v) { if (v > 0.5) pianoStep(-1); };
CONTROL["Btn_SAVE_2"] = function(v) { if (v > 0.5) soundStep("syn", 1); };
CONTROL["Btn_DEL_2"] = function(v) { if (v > 0.5) soundStep("syn", -1); };
CONTROL["Btn_SAVE_3"] = function(v) { if (v > 0.5) soundStep("org", 1); };
CONTROL["Btn_DEL_3"] = function(v) { if (v > 0.5) soundStep("org", -1); };

for (var id of ["Btn_SAVE_1", "Btn_DEL_1", "Btn_SAVE_2", "Btn_DEL_2", "Btn_SAVE_3", "Btn_DEL_3", "Btn_1", "Btn_2", "Btn_4", "Btn_5", "Btn_OctDown_1", "Btn_OctUp_1", "Btn_OctDown_2", "Btn_OctUp_2", "Btn_OctDown_3", "Btn_OctUp_3"])
	Content.getComponent(id).set("isMomentary", true);

for (var id of CONTROL)
{
	Content.getComponent(id).set("saveInPreset", false);
	Content.getComponent(id).setControlCallback(onControl);
}

// ---------- aplica tudo / restaura o preset ----------
function pushAll()
{
	var j = 0;
	for (j = 0; j < KV_N; j++) KV.setAttribute(j + KVP_OFFSET, kvValues[j]);
	KVState.setValue(kvValues);
}

// valores iniciais: os do painel (posição dos controles desenhados)
function initFromPanel()
{
	// (os momentâneos e os SELECT não entram: SELECT começa na camada A)
	for (var id of CONTROL)
		if (id.indexOf("Btn_Oct") == -1 && id.indexOf("Btn_SAVE_") == -1 && id.indexOf("Btn_DEL_") == -1
			&& id.indexOf("Btn_SELECT_") == -1 && id != "Btn_1" && id != "Btn_2" && id != "Btn_4" && id != "Btn_5")
			CONTROL[id](Content.getComponent(id).getValue());
	selectLayer("Piano", 0);
	selectLayer("Synth", 0);
	selectLayer("Organ", 0);
	showTranspose();
	// o desenho começa com o synth e o órgão ligados; o piano liga quando houver arquivo
	kvSet("Analog", 0.5);
}

// ajustes do SETTINGS: ficam no arquivo de ajustes, não nos presets (trocar de preset não os muda)
var SET_PARAMS = ["MidiMulti", "MidiChPiano", "MidiChSynth", "MidiChOrgan", "AcceptSustain", "AcceptPbMod", "AcceptAftertouch", "AcceptExpression", "VocMicInput", "VocMicGain"];
var SET_KEEP = [];

function onState(component, value)
{
	if (!isDefined(value) || !Array.isArray(value) || value.length < 200) return;
	var j = 0;
	SET_KEEP.clear();
	for (var k of SET_PARAMS) SET_KEEP.push(kvGet(k));
	// presets antigos (200 valores): os ajustes finos novos ficam no padrão
	for (j = 0; j < KV_N; j++) kvValues[j] = j < value.length ? value[j] : KVP_RANGE[j + KVP_OFFSET][2];
	// antes das camadas o fader mexia no volume da seção: passa para a camada A
	for (var sn of ["Piano", "Synth", "Organ"])
	{
		if (value.length < 410) kvValues[KVP[sn + "LayerAGain"] - KVP_OFFSET] = kvValues[KVP[sn + "Gain"] - KVP_OFFSET];
		kvValues[KVP[sn + "Gain"] - KVP_OFFSET] = 1.0;
	}
	for (j = 0; j < SET_PARAMS.length; j++) kvValues[KVP[SET_PARAMS[j]] - KVP_OFFSET] = SET_KEEP[j];
	pushAll();
	LAYER.pno = 0; LAYER.syn = 0; LAYER.org = 0;
	SYN_CD.l = 2;
	for (j = 1; j < 4; j++) FX_SEL[j] = kvGet(FX_CHAIN[j] + "FxLayers") > 0.5 ? 1 : 0;
	refreshDisplays();
	refreshFx();
	// os controles do painel mostram o que foi restaurado
	var arr = [];
	for (var sn of LAYERS)
	{
		arr = LAYERS[sn];
		for (j = 0; j < arr.length; j++)
		{
			if (isDefined(arr[j].shared)) continue;
			Content.getComponent(arr[j].f).setValue(kvValues[KVP[sn + "Layer" + LAYER_ABC[j] + "Gain"] - KVP_OFFSET] / 1.4);
			setBtn(arr[j].on, kvValues[KVP[sn + "Layer" + LAYER_ABC[j] + "On"] - KVP_OFFSET]);
		}
	}
	var sm = Math.round(kvGet("SoloMask"));
	setBtn("Piano_Solo", sm % 2);
	setBtn("Synth_Solo", Math.floor(sm / 2) % 2);
	setBtn("Organ_Solo", Math.floor(sm / 4) % 2);
	setBtn("Btn_3", kvGet("MasterFxOn"));
	setBtn("Btn_27", kvGet("EffectsOn"));
	setBtn("Btn_18", kvGet("ArpHold"));
	setBtn("Btn_20", kvGet("OscEnvOn"));
	showTranspose();
	selectLayer("Piano", 0);
	selectLayer("Synth", 0);
	selectLayer("Organ", 0);
	synColumn();
	Content.getComponent("Piano_Pan").setValue((kvGet("PianoPan") + 1) / 2);
	Content.getComponent("Synth_Pan").setValue((kvGet("SynthPan") + 1) / 2);
	Content.getComponent("Organ_Pan").setValue((kvGet("OrganPan") + 1) / 2);
	Content.getComponent("MasterLevel").setValue(kvGet("MasterGain") / 1.5);
	var d = 1;
	for (d = 1; d <= 9; d++) Content.getComponent("Drawbar_" + d).setValue(kvGet("Drawbar" + d));
}
KVState.setControlCallback(onState);
// nomes do que cada camada toca (e o piano da camada B) voltam com o preset
function onNames(component, value)
{
	if (!isDefined(value) || !isDefined(value.syn)) return;
	// presets antigos não têm synSmp: as camadas voltam para o motor do synth
	var smp = isDefined(value.synSmp) ? value.synSmp : ["", "", "", ""];
	for (var key of value) if (key != "synSmp") NAMES[key] = value[key];
	// presets de antes da camada D: 3 camadas
	while (NAMES.syn.length < 4) NAMES.syn.push("Synth Init");
	while (NAMES.synIdx.length < 4) NAMES.synIdx.push(0);
	var l = 0;
	for (l = 0; l < 4; l++)
	{
		NAMES.synSmp[l] = "-";
		synSample(l, l < smp.length ? smp[l] : "");
	}
	if (NAMES.pnoBPath != "") loadPianoB(NAMES.pnoBPath);
	updateScreens();
}
KVNames.setControlCallback(onNames);

function onPianoPath(component, value)
{
	if (isDefined(value) && value != "" && typeof(value) == "string")
	{
		loadPianoPath(value);
		var n = value.substring(value.lastIndexOf("/") + 1, value.length).replace(".npno", "");
		showPiano(n, "");
	}
}
KVPianoPath.setControlCallback(onPianoPath);

var FmNamesTimer = Engine.createTimerObject();
FmNamesTimer.setTimerCallback(function()
{
	this.stopTimer();
	var f = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/fm-nomes.txt");
	if (isDefined(f) && f.isFile())
	{
		FM_NAMES.clear();
		// (linhas vazias contam: a posição é o número da voz)
		var txt = f.loadAsString();
		var lines = isDefined(txt) && txt.length > 0 ? txt.split("\n") : [];
		if (Array.isArray(lines)) for (var n of lines) FM_NAMES.push(n.trim());
	}
	showFmName();
	showDisp("Disp_33");
});

function loadFmBanks()
{
	var list = "";
	var dir = FileSystem.fromAbsolutePath("C:/KV/Biblioteca/DX7");
	if (isDefined(dir) && dir.isDirectory())
	{
		var files = FileSystem.findFiles(dir, "*.syx", true);
		for (var f of files) list += f.toString(0) + "\n";
	}
	FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/fm.txt").writeString(list);
	KV.setAttribute(1, Math.randInt(1, 999));
	FmNamesTimer.startTimer(400);
}

// ---------- EDITAR: uma página própria para cada módulo (o painel continua igual) ----------
// O EDITAR de cada seção abre só a página daquele módulo, por cima, no topo (1170 x 700; os
// efeitos à direita continuam à vista): ajustes finos em blocos, os efeitos do módulo e o
// AMP / MICROFONE dele. O EDITAR do PIANO abre Piano, Piano elétrico ou Clavinet conforme o
// timbre. MASTER (fita, transformador, calor) abre pelo botão MASTER de cada página.
// Tudo fica salvo no preset.
var EDIT_PAGES = {
	"piano": [
		["PianoRelease", "RELEASE"], ["PianoSustain", "CAUDA"], ["PianoReleaseNoise", "SOM SOLTURA"],
		["PianoResonance", "RESSONANCIA"], ["PianoSoundboard", "TAMPO"], ["PianoPedalNoise", "RUIDO PEDAL"],
		["PianoWidth", "ESTEREO"], ["PianoBassMono", "GRAVE CENTRO"],
		["PianoWarmth", "CALOR"], ["PianoWarmthChar", "VALV / FITA / TRAFO", 1], ["MasterWarmth", "CALOR MASTER"]
	],
	"ep": [
		["EpHardness", "MARTELO"], ["EpBark", "ROSNADO"], ["EpPickup", "CAPTADOR"], ["EpBell", "SINO"],
		["EpSustain", "SUSTENTACAO"], ["EpDamper", "ABAFADOR"], ["EpBeat", "BATIMENTO"], ["EpNoise", "RUIDO MEC."],
		["EpBass", "GRAVES"], ["EpTreble", "AGUDOS"], ["EpVariation", "VARIACAO"], ["PianoWarmth", "CALOR"]
	],
	"clav": [
		["EpHardness", "PONTA"], ["EpBark", "SATURACAO"], ["EpSustain", "SUSTENTACAO"], ["EpDamper", "ABAFADOR"],
		["EpNoise", "RUIDO MEC."], ["PianoWarmth", "CALOR"]
	],
	"organ": [
		["OrganClick", "CLIQUE"], ["OrganLeak", "VAZAMENTO"], ["OrganPercLevel", "PERC VOLUME"], ["OrganPercDecay", "PERC DECAY"],
		["OrganWarmth", "CALOR"], ["OrganWarmthChar", "VALV / FITA / TRAFO", 1],
		["LeslieSlow", "LENTO"], ["LeslieFast", "RAPIDO"], ["LeslieAccel", "ACELERACAO"], ["LeslieBalance", "CORNETA / TAMBOR"],
		["LeslieMics", "MICROFONES"], ["RotaryDrive", "SATURACAO"]
	],
	// SYNTH: a página do som é por instrumento (SYN_INST, mais abaixo); esta é a SAIDA do synth
	"synthx": [
		["Analog", "ANALOGICO"], ["SynthWarmth", "CALOR"], ["SynthWarmthChar", "VALV / FITA / TRAFO", 1],
		["FmBright", "FM BRILHO"], ["FmGrain", "FM GRAO"],
		["SynthPolyphony", "POLIFONIA", 1],
		["VocOn", "LIGA", 1], ["VocSourceMode", "VOGAIS / MIC", 1], ["VocVowel", "VOGAL"], ["VocBands", "BANDAS", 1],
		["VocFormant", "FORMANTE"], ["VocSibilance", "SIBILANCIA"], ["VocResponse", "RESPOSTA"], ["VocMix", "MISTURA"]
	],
	// MASTER: fita (estilo Studer/Ampex), transformador estilo Neve e o CALOR do master
	"master": [
		["TapeOn", "FITA", 1], ["TapeSpeedMode", "15 / 30 IPS", 1], ["TapeDrive", "NIVEL FITA"], ["TapeMix", "MISTURA"],
		["TrafoOn", "TRAFO NEVE", 1], ["TrafoDrive", "DRIVE"], ["MasterWarmth", "CALOR MASTER"]
	]
};
// blocos de cada página: [nome, quantos itens da lista, tipo]  (tipo: "k" knob, "r" chave do D6, "m" régua MUTE)
var EDIT_GROUPS = {
	"piano": [["SOLTURA", 3, "k"], ["CORPO", 3, "k"], ["IMAGEM", 2, "k"], ["CALOR", 3, "k"]],
	"ep": [["MARTELO E CAPTADOR", 4, "k"], ["DINAMICA", 4, "k"], ["TOM", 3, "k"], ["CALOR", 1, "k"]],
	"clav": [["TOM", 4, "r"], ["CAPTADORES", 2, "r"], ["MUTE", 1, "m"], ["AJUSTES DO MODELO", 6, "k"]],
	"organ": [["RODA DE TONS", 2, "k"], ["PERCUSSAO", 2, "k"], ["CALOR", 2, "k"], ["LESLIE", 6, "k"]],
	"synthx": [["CARATER", 3, "k"], ["FM", 2, "k"], ["DESEMPENHO", 1, "k"], ["VOCODER", 8, "k"]],
	"master": [["FITA", 4, "k"], ["TRANSFORMADOR", 2, "k"], ["CALOR", 1, "k"]]
};
// FILTRO LEVE/ALTA do synth, quando o parâmetro existe (motores dos clássicos)
if (isDefined(KVP["SynthFilterQuality"]))
{
	EDIT_PAGES["synthx"].insert(6, ["SynthFilterQuality", "FILTRO LEVE / ALTA", 1]);
	EDIT_GROUPS["synthx"][2][1] = 2;
}
var EDIT_TITLES = {"piano": "PIANO", "ep": "PIANO ELETRICO", "clav": "CLAVINET D6", "organ": "ORGAO B3 / LESLIE", "synth": "SYNTH", "synthx": "SYNTH - SAIDA", "master": "MASTER"};
var EDIT_SUBS = {
	"piano": "Piano acustico escolhido no painel. Arraste para ajustar, duplo clique volta ao original.",
	"ep": "Gravacao Nord + modelagem para o ajuste fino. Arraste para ajustar, duplo clique volta ao original.",
	"clav": "Chaves do painel original do D6, regua MUTE e os ajustes do modelo.",
	"organ": "Roda de tons, percussao e a caixa Leslie.",
	"synth": "",
	"synthx": "Carater analogico, FM, desempenho e o vocoder (mic: entrada e ganho no SETTINGS).",
	"master": "Saida geral do KV Stage: fita, transformador e calor, depois dos efeitos."
};
// AMP (pré -> amplificador -> microfone) de cada seção, no conceito do Keyscape / Rhodes Vari-Amp
var AMP_FIELDS = [
	["RigOn", "LIGADO", 1], ["RigPreType", "TIPO", 1], ["RigPreDrive", "DRIVE"], ["RigPreTone", "TOM"],
	["RigPreMix", "MISTURA"], ["RigAmpType", "TIPO", 1], ["RigAmpGain", "GANHO"], ["RigAmpMix", "MISTURA"],
	["RigMicType", "TIPO", 1], ["RigMicPos", "CENTRO / BORDA"], ["RigMicMix", "MISTURA"], ["RigLevel", "VOLUME"]
];
// blocos do AMP na página: [nome, índices em AMP_FIELDS]
var AMP_GROUPS = [["PRE", [1, 2, 3, 4]], ["AMPLIFICADOR", [5, 6, 7]], ["MICROFONE", [8, 9, 10]], ["SAIDA", [0, 11]]];
var AMP_PRE_NAMES = ["Desligado", "Suitcase 79", "Suitcase 82", "Palco passivo", "Hot Rod", "Valvula 12AX7", "Transistor"];
var AMP_CAB_NAMES = ["Desligado", "Gabinete Suitcase", "Britanico 30W", "Americano limpo", "Duo valvulado", "Combo transistor", "PA limpo"];
var AMP_MIC_NAMES = ["Linha (sem mic)", "Dinamico", "Condensador", "Fita"];
// presets de fábrica: [ligado, pre, drive, tom, mistura, amp, ganho, mistura, mic, posição, mistura, volume]
var AMP_FACTORY = [
	{nome: "Desligado", v: [0, 0, 0.3, 0, 1, 0, 0.25, 1, 0, 0.3, 1, 0]},
	{nome: "Rhodes Suitcase classico", v: [1, 1, 0.35, 0, 1, 1, 0.3, 1, 1, 0.35, 1, 0]},
	{nome: "Rhodes Suitcase quente", v: [1, 1, 0.5, -0.4, 1, 1, 0.4, 1, 3, 0.5, 1, 0]},
	{nome: "Rhodes no Americano limpo", v: [1, 3, 0.2, 0.2, 1, 3, 0.25, 1, 2, 0.4, 1, 0]},
	{nome: "Rhodes Hot Rod", v: [1, 4, 0.5, 0.3, 1, 3, 0.35, 1, 1, 0.3, 1, 0]},
	{nome: "Rhodes valvulado (Duo)", v: [1, 5, 0.4, 0, 1, 4, 0.35, 1, 2, 0.5, 1, 0]},
	{nome: "Wurli no Britanico (rock)", v: [1, 0, 0.3, 0, 1, 2, 0.55, 1, 1, 0.3, 1, 0]},
	{nome: "Wurli combo original", v: [1, 6, 0.3, 0, 1, 5, 0.35, 1, 1, 0.4, 1, 0]},
	{nome: "Clavinet funk (Britanico)", v: [1, 6, 0.4, 0.3, 1, 2, 0.45, 1, 1, 0.25, 1, 0]},
	{nome: "Piano de estudio (condensador)", v: [1, 0, 0.3, 0, 1, 6, 0.1, 1, 2, 0.6, 1, 0]},
	{nome: "Orgao valvulado", v: [1, 5, 0.45, 0, 1, 4, 0.4, 1, 2, 0.5, 1, 0]},
	{nome: "Synth no Britanico", v: [1, 5, 0.5, 0.2, 1, 2, 0.5, 1, 1, 0.3, 1, 0]}
];
var AMP_USER_FILE = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/amp-presets.json");
var AMP_USER = [];
function ampLoadUser()
{
	if (!isDefined(AMP_USER_FILE) || !AMP_USER_FILE.isFile()) return;
	var o = AMP_USER_FILE.loadAsObject();
	if (isDefined(o) && isDefined(o.lista))
		for (var e of o.lista) AMP_USER.push(e);
}
ampLoadUser();
var ampPresetIndex = 0;
// seção do AMP e cadeia de efeitos (índice em FX_CHAIN) de cada página
var EDIT_AMP_SEC = {"piano": "Piano", "ep": "Piano", "clav": "Piano", "synthx": "Synth", "organ": "Organ"};
var EDIT_FOCUS = {"piano": 1, "ep": 1, "clav": 1, "synth": 2, "synthx": 2, "organ": 3, "master": 0};
var editPage = "";
var editBack = "piano";   // de onde o MASTER foi aberto (VOLTAR)

// botão EDITAR ao lado do nome de cada seção
function makeEditButton(id, x, y)
{
	var b = Content.addButton(id, x, y);
	b.setPosition(x, y, 74, 24);
	b.set("text", "EDITAR");
	b.set("saveInPreset", false);
	b.set("isMomentary", true);
	return b;
}
var EditPiano = makeEditButton("EditPiano", 680, 16);
var EditSynth = makeEditButton("EditSynth", 112, 364);
var EditOrgan = makeEditButton("EditOrgan", 112, 736);

// ---------- a página (desenho) ----------
// data: title, sub, info, boxes [[x, y, w, h, nome]], labels [[x, y, w, texto]], fx [[ligado, nome, tipo, valores]],
// fxTitle, amp (true/false), ampLine (preset e o que está escolhido)
var EDIT_W = 1170;
var EDIT_H = 700;
var EditPanel = Content.addPanel("EditPanel", 10, 10);
EditPanel.setPosition(10, 10, EDIT_W, EDIT_H);
EditPanel.set("saveInPreset", false);
EditPanel.set("allowCallbacks", "Clicks Only");
EditPanel.set("visible", false);
EditPanel.data.title = "";
EditPanel.data.sub = "";
EditPanel.data.info = "";
EditPanel.data.boxes = [];
EditPanel.data.labels = [];
EditPanel.data.fx = [];
EditPanel.data.fxTitle = "";
EditPanel.data.amp = false;
EditPanel.data.ampLine = "";
EditPanel.data.irDisp = [];
EditPanel.data.vals = [];   // visores dos knobs da página do synth: [x, y, largura, texto]
EditPanel.data.head = {};   // página do synth: {inst, hybrid} (seletor INSTRUMENTO no alto)
EditPanel.data.noFx = false;
EditPanel.setPaintRoutine(function(g)
{
	var w = this.getWidth();
	var h = this.getHeight();
	// placa vermelha (Nord), com brilho em cima e sombra embaixo
	g.setGradientFill([0xFFDC2F35, 0, 0, 0xFFB81E25, 0, h]);
	g.fillRoundedRectangle([0, 0, w, h], 10);
	g.setColour(0x47FFFFFF);
	g.fillRect([6, 1, w - 12, 2]);
	g.setColour(0xFF7D1216);
	g.drawRoundedRectangle([1, 1, w - 2, h - 2], 10, 2);
	g.fillRect([0, 82, w, 2]);
	// cabeçalho: selo EDITAR, nome do módulo e a linha de ajuda
	g.setColour(0xFF111111);
	g.fillRoundedRectangle([28, 26, 70, 26], 4);
	g.setFont("Arial Bold", 12);
	g.setColour(0xFFFF5A50);
	g.drawAlignedText("EDITAR", [28, 26, 70, 26], "centred");
	var hasHead = isDefined(this.data.head.inst);
	var tw = hasHead ? 670 : 700;
	g.setFont("Arial Bold", 26);
	g.setColour(0x40000000);
	g.drawAlignedText(this.data.title, [112, 16, tw, 34], "left");
	g.setColour(0xFFFFFFFF);
	g.drawAlignedText(this.data.title, [112, 14, tw, 34], "left");
	g.setFont("Arial", 13);
	g.setColour(0xFFFFE3E1);
	g.drawFittedText(this.data.sub, [112, 50, hasHead ? 670 : 1030, 20], "left", 1, 0.8);
	// seletor INSTRUMENTO (synth), com a marca HIBRIDO quando há bloco emprestado ou motor/filtro trocado
	if (hasHead)
	{
		g.setFont("Arial Bold", 11);
		g.setColour(0xFFFFFFFF);
		g.drawAlignedText("INSTRUMENTO", [834, 18, 272, 14], "left");
		g.setColour(0xFF0B0B0B);
		g.fillRoundedRectangle([834, 36, 272, 30], 4);
		g.setFont("Source Code Pro", 15);
		g.setColour(0xFFF2F2F2);
		g.drawAlignedText(this.data.head.inst, [844, 36, 180, 30], "left");
		if (this.data.head.hybrid)
		{
			g.setColour(0xFFFFE14D);
			g.fillRoundedRectangle([1028, 42, 72, 18], 9);
			g.setFont("Arial Bold", 10);
			g.setColour(0xFF111111);
			g.drawAlignedText("HIBRIDO", [1028, 42, 72, 18], "centred");
		}
	}
	// blocos
	// estilo (6º item, página do synth): 1 emprestado, 2 vaga vazia, 3 trocado, 4 escolhendo
	for (var b of this.data.boxes)
	{
		var st = b.length > 5 ? b[5] : 0;
		g.setColour(st == 3 ? 0x40000000 : (st == 1 ? 0x30000000 : 0x24000000));
		g.fillRoundedRectangle([b[0], b[1], b[2], b[3]], 8);
		g.setColour(st == 1 ? 0xFFFFE14D : (st == 2 || st == 4 ? 0x90FFFFFF : 0x48FFFFFF));
		g.drawRoundedRectangle([b[0], b[1], b[2], b[3]], 8, st == 1 || st == 2 || st == 4 ? 2 : 1);
		g.setFont("Arial Bold", 12);
		g.setColour(st == 3 ? 0x80FFFFFF : 0xFFFFFFFF);
		g.drawAlignedText(b[4], [b[0], b[1] + 6, b[2], 16], "centred");
		if (st == 1)
		{
			g.setColour(0xFF111111);
			g.fillRoundedRectangle([b[0] + 10, b[1] + 4, 190, 18], 9);
			g.setFont("Arial Bold", 10);
			g.setColour(0xFFFFE14D);
			g.drawFittedText(b[6], [b[0] + 14, b[1] + 4, 182, 18], "centred", 1, 0.7);
		}
		else if (st == 3 || (st == 2 && b[6] != ""))
		{
			g.setFont("Arial Bold", 12);
			g.setColour(0xC0FFFFFF);
			g.drawFittedText(b[6], [b[0] + 8, b[1] + 30, b[2] - 16, b[3] - 40], "centred", 3, 0.7);
		}
		else if (st == 4)
		{
			g.setColour(0xFF0B0B0B);
			g.fillRoundedRectangle([b[0] + 56, b[1] + 32, b[2] - 112, 30], 4);
			g.setFont("Source Code Pro", 13);
			g.setColour(0xFFF2F2F2);
			g.drawFittedText(b[6], [b[0] + 62, b[1] + 32, b[2] - 124, 30], "centred", 1, 0.7);
		}
	}
	// nomes embaixo dos botões: [x, y, largura, texto, altura]; com altura de 2 linhas o nome
	// comprido quebra em duas (e só encolhe um pouco se ainda não couber), em vez de ser cortado
	g.setFont("Arial Bold", 11);
	for (var l of this.data.labels)
	{
		g.setColour(0xFFFFFFFF);
		var lh = l.length > 4 ? l[4] : 14;
		if (lh > 20) g.drawFittedText(l[3], [l[0], l[1], l[2], lh], "centredTop", 2, 0.8);
		else g.drawFittedText(l[3], [l[0], l[1], l[2], lh], "centred", 1, 0.7);
	}
	// visores dos knobs do synth
	for (var v of this.data.vals)
	{
		g.setColour(0xFF0B0B0B);
		g.fillRoundedRectangle([v[0], v[1], v[2], 16], 3);
		g.setFont("Source Code Pro", 10);
		g.setColour(0xFFF2F2F2);
		g.drawFittedText(v[3], [v[0] + 2, v[1], v[2] - 4, 16], "centred", 1, 0.7);
	}
	// efeitos do módulo (resumo; os controles são os da coluna EFFECTS, que abre neste módulo)
	var fx0 = 758;
	if (!this.data.noFx)
	{
		g.setColour(0x33000000);
		g.fillRoundedRectangle([fx0, 96, 384, 318], 8);
		g.setColour(0x48FFFFFF);
		g.drawRoundedRectangle([fx0, 96, 384, 318], 8, 1);
		g.setFont("Arial Bold", 12);
		g.setColour(0xFFFFFFFF);
		g.drawAlignedText(this.data.fxTitle, [fx0 + 12, 104, 360, 16], "left");
		var y = 128;
		for (var r of this.data.fx)
		{
			g.setColour(0x2E000000);
			g.fillRoundedRectangle([fx0 + 10, y, 364, 42], 5);
			g.setColour(r[0] ? 0xFFFF3B30 : 0xFF5C1014);
			g.fillEllipse([fx0 + 20, y + 16, 10, 10]);
			g.setFont("Arial Bold", 12);
			g.setColour(0xFFFFFFFF);
			g.drawAlignedText(r[1], [fx0 + 38, y, 76, 42], "left");
			g.setColour(0xFF0B0B0B);
			g.fillRoundedRectangle([fx0 + 116, y + 10, 92, 22], 3);
			g.setFont("Source Code Pro", 12);
			g.setColour(0xFFF2F2F2);
			g.drawAlignedText(r[2], [fx0 + 120, y + 10, 86, 22], "left");
			g.setFont("Source Code Pro", 11);
			g.setColour(0xFFFFE3E1);
			g.drawFittedText(r[3], [fx0 + 216, y + 2, 152, 38], "left", 2, 0.8);
			y += 47;
		}
	}
	// AMP / MICROFONE do módulo
	if (this.data.amp)
	{
		g.setColour(0x30000000);
		g.fillRoundedRectangle([28, 426, 1114, 176], 8);
		g.setColour(0x48FFFFFF);
		g.drawRoundedRectangle([28, 426, 1114, 176], 8, 1);
		g.setFont("Arial Bold", 12);
		g.setColour(0xFFFFFFFF);
		g.drawAlignedText("AMP / MICROFONE", [42, 434, 200, 24], "left");
		g.setColour(0xFF0B0B0B);
		g.fillRoundedRectangle([190, 434, 560, 24], 4);
		g.setFont("Source Code Pro", 12);
		g.setColour(0xFFF2F2F2);
		g.drawAlignedText(this.data.ampLine, [198, 434, 548, 24], "left");
	}
	// visores dos IRs (pasta e IR escolhidos)
	for (var d of this.data.irDisp)
	{
		g.setColour(0xFF0B0B0B);
		g.fillRoundedRectangle([d[0], d[1], d[2], 24], 4);
		g.setFont("Source Code Pro", 11);
		g.setColour(0xFFF2F2F2);
		g.drawFittedText(d[3], [d[0] + 4, d[1], d[2] - 8, 24], "centred", 1, 0.7);
	}
	// avisos (som gravado etc.)
	if (this.data.info != "")
	{
		g.setFont("Arial Bold", 13);
		g.setColour(0xFFFFFFFF);
		g.drawAlignedText(this.data.info, [28, 612, 1114, 20], "left");
	}
});

// knobs dos ajustes finos (filmstrip do painel) e do AMP
// tamanho dos knobs das páginas EDITAR (menores que os do painel, para tudo caber inteiro)
var EK_SIZE = 46; // ajustes finos (antes 56)
var EK_COL = 72;  // largura de cada coluna de knob, com o nome embaixo em até 2 linhas
var AK_SIZE = 34; // AMP / MICROFONE (antes 40)
var EDIT_KNOBS = [];
for (i = 0; i < 40; i++)
{
	var ek = Content.addKnob("EditKnob" + i, 0, 0);
	ek.set("parentComponent", "EditPanel");
	ek.setPosition(0, 0, EK_SIZE, EK_SIZE);
	ek.set("filmstripImage", "{PROJECT_FOLDER}kv/knob56.png");
	ek.set("numStrips", 101);
	ek.set("scaleFactor", 0.5);
	ek.set("showTextBox", false);
	ek.set("showValuePopup", "Above");
	ek.set("saveInPreset", false);
	ek.set("visible", false);
	EDIT_KNOBS.push(ek);
}
var AMP_KNOBS = [];
for (i = 0; i < AMP_FIELDS.length; i++)
{
	var ak = Content.addKnob("AmpKnob" + i, 0, 0);
	ak.set("parentComponent", "EditPanel");
	ak.setPosition(0, 0, AK_SIZE, AK_SIZE);
	ak.set("filmstripImage", "{PROJECT_FOLDER}kv/knob40.png");
	ak.set("numStrips", 101);
	ak.set("scaleFactor", 0.5);
	ak.set("showTextBox", false);
	ak.set("showValuePopup", "Above");
	ak.set("saveInPreset", false);
	ak.set("visible", false);
	AMP_KNOBS.push(ak);
}

// ---------- Clavinet D6: as chaves basculantes do painel original ----------
// tom: BRILLIANT, TREBLE, MEDIUM, SOFT (combináveis). Captadores: chave A/B e chave C/D
// (AC = superior, AD = inferior, BC = os dois, BD = os dois fora de fase). MUTE: régua deslizante.
var D6_TONE = ["ClavBrilliant", "ClavTreble", "ClavMedium", "ClavSoft"];
var D6_ROCKERS = [];
function d6PickupState(which)
{
	var p = Math.round(kvGet("ClavPickup"));
	if (which == "AB") return p >= 2 ? 1 : 0;           // 0 = A, 1 = B
	return (p == 0 || p == 3) ? 1 : 0;                  // 0 = C, 1 = D
}
function d6SetPickup(ab, cd)
{
	// AC 1, AD 0, BC 2, BD 3
	kvSet("ClavPickup", ab == 0 ? (cd == 0 ? 1 : 0) : (cd == 0 ? 2 : 3));
}
function makeRocker(n, label, kind)
{
	var r = Content.addPanel("D6Rocker" + n, 0, 0);
	r.set("parentComponent", "EditPanel");
	r.setPosition(0, 0, 66, 162);
	r.set("saveInPreset", false);
	r.set("allowCallbacks", "Clicks Only");
	r.set("visible", false);
	r.data.label = label;
	r.data.kind = kind;
	r.data.index = n;
	r.setPaintRoutine(function(g)
	{
		var w = this.getWidth();
		var on = 0;
		if (this.data.kind == "tone") on = kvGet(D6_TONE[this.data.index]) > 0.5 ? 1 : 0;
		else on = d6PickupState(this.data.kind);
		// moldura e a chave (preta, com a metade pressionada mais escura)
		g.setColour(0xFF0E0E0E);
		g.fillRoundedRectangle([8, 26, w - 16, 120], 6);
		g.setColour(0xFF2A2A2A);
		g.fillRoundedRectangle([12, on == 1 ? 30 : 86, w - 24, 56], 4);
		g.setColour(0xFF4A4A4A);
		g.fillRoundedRectangle([12, on == 1 ? 86 : 30, w - 24, 56], 4);
		g.setColour(0x30FFFFFF);
		g.fillRect([14, on == 1 ? 88 : 32, w - 28, 4]);
		g.setColour(0xFFFFFFFF);
		g.setFont("Arial Bold", 11);
		if (this.data.kind == "tone")
		{
			g.drawAlignedText(this.data.label, [0, 0, w, 20], "centred");
			g.setColour(on == 1 ? 0xFFFF3B3B : 0xFF551111);
			g.fillEllipse([w / 2 - 6, 148, 12, 12]);
		}
		else
		{
			var t = this.data.kind == "AB" ? ["A", "B"] : ["C", "D"];
			g.setFont("Arial Bold", 13);
			g.drawAlignedText(t[0], [0, 30, w, 50], "centred");
			g.drawAlignedText(t[1], [0, 92, w, 50], "centred");
			g.setFont("Arial Bold", 11);
			g.drawAlignedText(this.data.label, [0, 0, w, 20], "centred");
		}
	});
	r.setMouseCallback(function(event)
	{
		if (!event.clicked) return;
		// clicar na metade de cima liga (ou escolhe A/C), na de baixo desliga (ou B/D)
		var lower = event.y > 86;
		if (this.data.kind == "tone") kvSet(D6_TONE[this.data.index], lower ? 0 : 1);
		else if (this.data.kind == "AB") d6SetPickup(lower ? 1 : 0, d6PickupState("CD"));
		else d6SetPickup(d6PickupState("AB"), lower ? 1 : 0);
		for (var x of D6_ROCKERS) x.repaint();
	});
	D6_ROCKERS.push(r);
}
makeRocker(0, "BRILLIANT", "tone");
makeRocker(1, "TREBLE", "tone");
makeRocker(2, "MEDIUM", "tone");
makeRocker(3, "SOFT", "tone");
makeRocker(4, "CAPTADOR", "AB");
makeRocker(5, "FASE", "CD");

// régua MUTE (desliza da esquerda para a direita, como a alavanca do D6)
var D6Mute = Content.addKnob("D6Mute", 0, 0);
D6Mute.set("parentComponent", "EditPanel");
D6Mute.setPosition(0, 0, 150, 50);
D6Mute.set("style", "Horizontal");
D6Mute.set("text", "MUTE");
D6Mute.set("min", 0);
D6Mute.set("max", 1);
D6Mute.set("saveInPreset", false);
D6Mute.set("itemColour", 0xFFD52B2B);
D6Mute.set("visible", false);
function onD6Mute(component, value) { kvSet("ClavMute", value); }
D6Mute.setControlCallback(onD6Mute);

// ---------- botões da página ----------
function makeEditButtonIn(id, text, x, y, w, h)
{
	var b = Content.addButton(id, 0, 0);
	b.set("parentComponent", "EditPanel");
	b.setPosition(x, y, w, h);
	b.set("text", text);
	b.set("saveInPreset", false);
	b.set("isMomentary", true);
	return b;
}
// rodapé: à esquerda os da página, à direita RESTAURAR / FECHAR
var MasterBtn = makeEditButtonIn("MasterBtn", "MASTER", 28, 642, 130, 36);
var BackBtn = makeEditButtonIn("BackBtn", "VOLTAR", 28, 642, 130, 36);
var PianoDirBtn = makeEditButtonIn("PianoDirBtn", "PASTA NORD", 170, 642, 160, 36);
// sons do synth / órgão: grava a camada em edição como som do usuário, ou apaga o som do usuário
var SoundSave = makeEditButtonIn("SoundSave", "GRAVAR SOM", 170, 642, 160, 36);
var SoundDel = makeEditButtonIn("SoundDel", "APAGAR SOM", 342, 642, 160, 36);
var EditRestore = makeEditButtonIn("EditRestore", "RESTAURAR ORIGINAL", 812, 642, 180, 36);
var EditClose = makeEditButtonIn("EditClose", "FECHAR", 1004, 642, 138, 36);
// AMP: preset < > e SALVAR, na linha do título do bloco
var AmpPrev = makeEditButtonIn("AmpPrev", "<", 760, 432, 40, 28);
var AmpNext = makeEditButtonIn("AmpNext", ">", 806, 432, 40, 28);
var AmpSave = makeEditButtonIn("AmpSave", "SALVAR PRESET", 856, 432, 160, 28);

// ---------- SYNTH: uma página do EDITAR para cada instrumento clássico ----------
// O seletor INSTRUMENTO (no alto à direita) escolhe o clássico da camada em edição: ele põe o motor
// e o filtro do instrumento e mostra os ajustes com os nomes do painel original. LIVRE mostra tudo.
// O bloco do filtro muda de nome conforme o modelo do filtro (FILTER_MODEL).
// EMPRESTAR: duas vagas embaixo recebem um bloco de outro instrumento (o filtro do MS-20, o arpejo
// do Jupiter-8...). O bloco mostra de onde veio e o som fica marcado como HIBRIDO. TIRAR devolve
// o original. Só usa o que o motor já tem: cada camada tem um oscilador e um filtro, então emprestar
// um filtro troca o filtro da camada, e emprestar um oscilador troca o motor.
// Itens: parâmetro, formato do visor, passo (s), meio do knob (m) e y (1 = atualiza o painel, 2 = remonta a página)
LISTS["synArp"] = ["OFF", "UP", "DOWN", "UP/DN", "RND", "POLY", "GATE"];
LISTS["synQual"] = ["LEVE", "ALTA"];
var SYN_CTRL = ["SYNC", "DETUNE", "PW", "FOLD", "FEEDB"];
var SYN_IT = {
	"osc": {p: "OscMode", e: {list: "osc"}, s: 1, y: 2},
	"wave": {p: "Waveform", f: "wave", s: 1, y: 1},
	"table": {p: "Wavetable", f: "table", s: 1, y: 1},
	"ctrl": {p: "OscCtrl", f: "ctrl", y: 1},
	"pitch": {p: "Pitch", e: {fmt: "semi"}, s: 1, y: 1},
	"oenv": {p: "OscEnvAmount", e: {fmt: "ten"}, y: 1},
	"analog": {p: "Analog", e: {fmt: "ten"}, y: 0},
	"fon": {p: "FilterOn", e: {list: "onoff"}, s: 1, y: 1},
	"ftype": {p: "FilterType", e: {list: "filter"}, s: 1, y: 2},
	"cut": {p: "Cutoff", e: {fmt: "hz"}, s: 1, m: 1000, y: 1},
	"res": {p: "Resonance", e: {fmt: "ten"}, y: 1},
	"fenv": {p: "FilterEnv", e: {fmt: "ten"}, y: 1},
	"qual": {p: "SynthFilterQuality", e: {list: "synQual"}, s: 1, y: 0},
	"att": {p: "Attack", e: {fmt: "time"}, m: 1, y: 1},
	"dec": {p: "Decay", e: {fmt: "time"}, m: 2, y: 1},
	"sus": {p: "Sustain", e: {fmt: "pct"}, y: 1},
	"rel": {p: "Release", e: {fmt: "time"}, m: 1, y: 1},
	"voice": {p: "VoiceMode", e: {list: "voice"}, s: 1, y: 1},
	"glide": {p: "Glide", e: {fmt: "time"}, m: 0.3, y: 1},
	"uni": {p: "Unison", e: {list: "unison"}, s: 1, y: 1},
	"lshape": {p: "LfoShape", e: {list: "lfoShape"}, s: 1, y: 1},
	"lrate": {p: "LfoRate", e: {fmt: "hz1"}, m: 3, y: 1},
	"lamt": {p: "LfoAmount", e: {fmt: "ten"}, y: 1},
	"ldest": {p: "LfoDest", e: {list: "lfoDest"}, s: 1, y: 1},
	"vib": {p: "VibMode", e: {list: "vibSel"}, s: 1, y: 1},
	"vrate": {p: "VibRate", e: {fmt: "hz1"}, y: 1},
	"vdepth": {p: "VibDepth", e: {fmt: "tenth"}, y: 1},
	"vdelay": {p: "VibDelay", e: {fmt: "sec"}, y: 1},
	"arp": {p: "ArpMode", e: {list: "synArp"}, s: 1, y: 1},
	"arange": {p: "ArpRange", e: {fmt: "oct"}, s: 1, y: 1},
	"arate": {p: "ArpRate", e: {fmt: "bpm"}, s: 1, y: 1},
	"apat": {p: "ArpPattern", e: {list: "arpPattern"}, s: 1, y: 1},
	"alen": {p: "ArpPatternLength", e: {fmt: "int"}, s: 1, y: 1},
	"ahold": {p: "ArpHold", e: {list: "onoff"}, s: 1, y: 0},
	"fmpatch": {p: "FmPatch", f: "fmpatch", s: 1, y: 1},
	"fmalg": {p: "FmAlgorithm", f: "fmalg", s: 1, y: 0},
	"fmbright": {p: "FmBright", e: {fmt: "bright"}, s: 1, y: 1},
	"fmgrain": {p: "FmGrain", e: {fmt: "grain"}, y: 1}
};
// o bloco do filtro com os nomes de cada modelo: [título, CUTOFF, RESONANCE, ENV]
var FILTER_MODEL = [
	["FILTRO LP12", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTRO LP24", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTER (LADDER MOOG)", "CUTOFF", "EMPHASIS", "CONTOUR AMT"],
	["FILTRO BP", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTRO HP", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTER (SEM OBERHEIM)", "FREQUENCY", "RESONANCE", "ENV AMT"],
	["VCF (IR3109 ROLAND)", "FREQ", "RES", "ENV"],
	["LPF (KORG MS-20)", "CUTOFF FREQ", "PEAK", "EG INT"],
	["VCF (YAMAHA CS-80)", "CUTOFF", "RESONANCE", "EG DEPTH"],
	["FILTER (SSM)", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTER (CEM)", "CUTOFF", "RESONANCE", "ENV AMT"],
	["VCF (DIODO 303)", "CUT OFF FREQ", "RESONANCE", "ENV MOD"],
	["VCF (ARP)", "CUTOFF FREQ", "RESONANCE", "ENV AMT"],
	["FILTRO DIGITAL", "CUTOFF", "RESONANCE", "ENV AMT"]
];
// instrumentos: nome, motor (e), filtro (f), filtro ligado (flt) e os blocos [título, [[item, nome]], tipo].
// O título "@F" e os nomes "@C" "@R" "@E" vêm do modelo do filtro. Tipos: osc, flt, env, lfo, voz, vib, arp.
var SYN_INST = [
	{n: "LIVRE", e: -1, f: -1, flt: 1, b: [
		["OSCILADOR", [["osc", "MOTOR"], ["wave", "FORMA"], ["table", "TABELA"], ["ctrl", "OSC CTRL"], ["pitch", "AFINACAO"], ["oenv", "ENV AMT"], ["analog", "ANALOGICO"]], "osc"],
		["@F", [["fon", "LIGA"], ["ftype", "TIPO"], ["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["qual", "LEVE / ALTA"]], "flt"],
		["ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "FORMA"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DESTINO"]], "lfo"],
		["VOZ", [["voice", "MODO"], ["glide", "GLIDE"], ["uni", "UNISON"]], "voz"],
		["VIBRATO", [["vib", "MODO"], ["vrate", "RATE"], ["vdepth", "DEPTH"], ["vdelay", "DELAY"]], "vib"],
		["ARPEJO", [["arp", "MODO"], ["arange", "RANGE"], ["arate", "RATE"], ["apat", "PADRAO"], ["alen", "PASSOS"], ["ahold", "HOLD"]], "arp"],
		["FM-X (DX7)", [["fmpatch", "VOZ DX7"], ["fmalg", "ALGORITMO"], ["fmbright", "BRILHO"], ["fmgrain", "GRAO"]], "fm"]]},
	{n: "MINIMOOG", e: 0, f: 2, flt: 1, b: [
		["CONTROLLERS", [["pitch", "TUNE"], ["glide", "GLIDE"], ["voice", "MODE"]], "voz"],
		["OSCILLATOR BANK", [["wave", "WAVEFORM"], ["ctrl", "WAVE MOD"], ["oenv", "OSC ENV"], ["analog", "DRIFT"]], "osc"],
		["MODULATION (OSC 3)", [["lshape", "WAVEFORM"], ["lrate", "RATE"], ["lamt", "MOD MIX"], ["ldest", "DEST"]], "lfo"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["LOUDNESS CONTOUR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "PROPHET-5", e: 0, f: 10, flt: 1, b: [
		["OSCILLATOR", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "FREQUENCY"], ["oenv", "POLY-MOD"], ["analog", "SLOP"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO (WHEEL-MOD)", [["lshape", "WAVE"], ["lrate", "FREQUENCY"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["GLIDE / UNISON", [["voice", "MODE"], ["glide", "GLIDE"], ["uni", "UNISON"]], "voz"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "JUPITER-8", e: 0, f: 6, flt: 1, b: [
		["VCO", [["wave", "WAVEFORM"], ["ctrl", "PW / CROSS"], ["pitch", "RANGE"], ["oenv", "ENV MOD"], ["analog", "DRIFT"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVEFORM"], ["lrate", "RATE"], ["lamt", "MOD DEPTH"], ["ldest", "DEST"]], "lfo"],
		["ASSIGN", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["uni", "UNISON"]], "voz"],
		["ARPEGGIO", [["arp", "MODE"], ["arange", "RANGE"], ["arate", "RATE"]], "arp"]]},
	{n: "JUNO-106", e: 10, f: 6, flt: 1, b: [
		["DCO", [["wave", "WAVE"], ["ctrl", "PWM"], ["pitch", "RANGE"], ["oenv", "ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ENV", [["att", "A"], ["dec", "D"], ["sus", "S"], ["rel", "R"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"],
		["ARPEGGIO", [["arp", "MODE"], ["arange", "RANGE"], ["arate", "RATE"]], "arp"]]},
	{n: "OB-X", e: 0, f: 5, flt: 1, b: [
		["OSCILLATORS", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "FREQUENCY"], ["oenv", "ENV"], ["analog", "DRIFT"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MODULATION", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["VOICE", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["uni", "UNISON"]], "voz"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "CS-80", e: 0, f: 8, flt: 1, b: [
		["VCO", [["wave", "WAVE"], ["ctrl", "PW"], ["pitch", "FEET"], ["oenv", "EG"], ["analog", "DRIFT"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["VCA ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["SUB OSC", [["lshape", "FUNCTION"], ["lrate", "SPEED"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOICE", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"],
		["TOUCH VIBRATO", [["vib", "MODE"], ["vrate", "SPEED"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "MS-20", e: 0, f: 7, flt: 1, b: [
		["VCO", [["wave", "WAVE FORM"], ["ctrl", "PW"], ["pitch", "PITCH"], ["oenv", "EG INT"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["EG", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MG", [["lshape", "WAVE FORM"], ["lrate", "FREQUENCY"], ["lamt", "MG INT"], ["ldest", "DEST"]], "lfo"],
		["PORTAMENTO", [["glide", "PORTAMENTO"], ["voice", "MODE"]], "voz"]]},
	{n: "ARP ODYSSEY", e: 0, f: 12, flt: 1, b: [
		["VCO", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "TUNE"], ["oenv", "ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ADSR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "SPEED"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["PORTAMENTO", [["glide", "PORTAMENTO"], ["voice", "MODE"]], "voz"]]},
	{n: "TB-303", e: 0, f: 11, flt: 1, b: [
		["VCO", [["wave", "WAVEFORM"], ["pitch", "TUNING"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ENV", [["dec", "DECAY"]], "env"],
		["SLIDE", [["glide", "SLIDE"], ["voice", "MODE"]], "voz"],
		["SEQUENCER (ARP)", [["arp", "MODE"], ["arate", "TEMPO"], ["apat", "PATTERN"], ["alen", "STEPS"]], "arp"]]},
	{n: "DX7", e: 3, f: 1, flt: 0, b: [
		["VOICE", [["fmpatch", "VOICE"], ["fmalg", "ALGORITHM"], ["fmbright", "OP LEVEL"], ["fmgrain", "12 BIT"], ["pitch", "TRANSPOSE"]], "osc"],
		["EG", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "SPEED"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["POLY / MONO", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"]]},
	{n: "PPG WAVE", e: 11, f: 9, flt: 1, b: [
		["WAVES", [["wave", "ENV WAVES"], ["table", "WAVETABLE"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"], ["oenv", "ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "GLIDE"]], "voz"]]},
	{n: "PROPHET VS", e: 12, f: 10, flt: 1, b: [
		["VECTOR", [["wave", "VECTOR"], ["table", "WAVES"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"], ["oenv", "ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "GLIDE"], ["uni", "UNISON"]], "voz"]]},
	{n: "D-50", e: 13, f: 13, flt: 1, b: [
		["PARTIAL (LA)", [["wave", "WAVE"], ["ctrl", "OSC CTRL"], ["pitch", "COARSE"], ["oenv", "PITCH ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["TVA ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "CASIO CZ", e: 4, f: 1, flt: 0, b: [
		["DCO / DCW", [["wave", "WAVEFORM"], ["ctrl", "DCW"], ["oenv", "DCW ENV"], ["pitch", "OCTAVE"]], "osc"],
		["DCA ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"], ["vdelay", "DELAY"]], "vib"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"]]},
	{n: "CASIO VZ", e: 14, f: 1, flt: 0, b: [
		["iPD", [["wave", "MODE"], ["table", "RATIO"], ["ctrl", "OSC CTRL"], ["oenv", "ENV"], ["pitch", "OCTAVE"]], "osc"],
		["ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"]]},
	{n: "SOLINA", e: 15, f: 1, flt: 1, b: [
		["ENSEMBLE", [["wave", "VOICES"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"]], "flt"],
		["ENVELOPE", [["att", "CRESCENDO"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]}
];
// medidas da página do synth (cabem em 1170 x 700 com os knobs da proposta 13)
var SY_X0 = 28;
var SY_X1 = 1142;
var SY_Y0 = 96;
var SY_BOX_H = 114;
var SY_ROW = 124;
var SY_SLOT_W = 551;
// estado: instrumento e vagas de cada camada (-1 = vazia; senão instrumento * 16 + bloco)
var KVSynEdit = Content.addPanel("KVSynEdit", 0, 0);
KVSynEdit.setPosition(0, 0, 1, 1);
KVSynEdit.set("visible", false);
KVSynEdit.set("saveInPreset", true);
var SYN_ED = {inst: [-1, -1, -1, -1], slots: [[-1, -1], [-1, -1], [-1, -1], [-1, -1]], pick: [-1, -1], opts: [[], []], items: [], vpos: [], dirty: 0, layer: 0};
// valor inicial (o preset, quando tem, troca depois)
KVSynEdit.setValue({inst: [-1, -1, -1, -1], slots: [[-1, -1], [-1, -1], [-1, -1], [-1, -1]]});

// <syn-plan> (o que vai em cada lugar; não mexe em nada, dá para conferir fora do HISE)
// o item aparece neste motor? (FM-X usa os seus; a tabela só nos motores que têm)
function synShow(id, om)
{
	if (id == "fmpatch" || id == "fmalg" || id == "fmbright" || id == "fmgrain") return om == 3;
	if (id == "wave") return om != 1 && om != 3;
	if (id == "table") return om == 1 || om == 8 || om == 11 || om == 12 || om == 14;
	if (id == "ctrl" || id == "oenv") return om != 3;
	if (id == "qual") return isDefined(KVP["SynthFilterQuality"]);
	return true;
}
function synTitle(t, ft) { return t == "@F" ? FILTER_MODEL[ft][0] : t; }
function synLabel(t, ft)
{
	if (t == "@C") return FILTER_MODEL[ft][1];
	if (t == "@R") return FILTER_MODEL[ft][2];
	if (t == "@E") return FILTER_MODEL[ft][3];
	return t;
}
function synSlotBlock(code) { return SYN_INST[Math.floor(code / 16)].b[code % 16]; }
function synHasKind(ci, kind)
{
	var r = false;
	for (var b of SYN_INST[ci].b) if (b[2] == kind) r = true;
	return r;
}
// blocos que podem ser emprestados para a vaga s: de outro instrumento, de um tipo que a página não
// tem, ou o oscilador / filtro de outro modelo (um de cada nas duas vagas). Cada filtro, motor ou
// tipo de bloco aparece uma vez só (o primeiro instrumento que tem), para a lista ficar curta.
function synOptions(ci, slots, s)
{
	var list = [];
	var seen = {};
	var j = 0;
	var k = 0;
	var other = slots[1 - s] >= 0 ? synSlotBlock(slots[1 - s])[2] : "";
	for (j = 1; j < SYN_INST.length; j++)
	{
		if (j != ci)
		{
			for (k = 0; k < SYN_INST[j].b.length; k++)
			{
				var kind = SYN_INST[j].b[k][2];
				var ok = false;
				if (kind == "flt") ok = SYN_INST[j].f != SYN_INST[ci].f || SYN_INST[ci].flt == 0;
				else if (kind == "osc") ok = SYN_INST[j].e != SYN_INST[ci].e;
				else ok = !synHasKind(ci, kind);
				var key = kind == "flt" ? "f" + SYN_INST[j].f : (kind == "osc" ? "e" + SYN_INST[j].e : kind);
				if (ok && kind != other && !isDefined(seen[key]))
				{
					seen[key] = 1;
					list.push(j * 16 + k);
				}
			}
		}
	}
	return list;
}
function synOptionText(code)
{
	var src = SYN_INST[Math.floor(code / 16)];
	var b = synSlotBlock(code);
	return src.n + "  -  " + (b[2] == "flt" ? FILTER_MODEL[src.f][0] : b[0]);
}
// monta a página: caixas [x, y, larg, alt, título, estilo, extra] (estilo 0 normal, 1 emprestado,
// 2 vaga vazia, 3 trocado, 4 escolhendo) e knobs [item, nome, x, y]
function synPlan(ci, om, ft, slots, pick, opts)
{
	var plan = {boxes: [], knobs: [], slotY: -1, rows: 0};
	var x = SY_X0;
	var y = SY_Y0;
	var rows = 1;
	var s = 0;
	var j = 0;
	var swapped = {"osc": "", "flt": ""};
	for (s = 0; s < 2; s++)
		if (ci > 0 && slots[s] >= 0)
		{
			var k0 = synSlotBlock(slots[s])[2];
			if (k0 == "osc" || k0 == "flt") swapped[k0] = SYN_INST[Math.floor(slots[s] / 16)].n;
		}
	for (var b of SYN_INST[ci].b)
	{
		var vis = [];
		for (var it of b[1]) if (synShow(it[0], om)) vis.push(it);
		var sw = (b[2] == "osc" || b[2] == "flt") ? swapped[b[2]] : "";
		if (vis.length > 0)
		{
			var n = vis.length;
			if (sw != "" && n < 3) n = 3;
			var bw = n * EK_COL + 20;
			if (x + bw > SY_X1) { x = SY_X0; y += SY_ROW; rows++; }
			if (sw != "")
				plan.boxes.push([x, y, bw, SY_BOX_H, synTitle(b[0], b[2] == "flt" ? SYN_INST[ci].f : ft), 3, "TROCADO PELO DO " + sw]);
			else
			{
				plan.boxes.push([x, y, bw, SY_BOX_H, synTitle(b[0], ft), 0, ""]);
				for (j = 0; j < vis.length; j++)
					plan.knobs.push([vis[j][0], synLabel(vis[j][1], ft), x + 10 + j * EK_COL, y + 24]);
			}
			x += bw + 12;
		}
	}
	plan.rows = rows;
	if (ci == 0) return plan;
	// as duas vagas do EMPRESTAR, numa fileira embaixo
	y += SY_ROW;
	plan.slotY = y;
	for (s = 0; s < 2; s++)
	{
		var sx = SY_X0 + s * (SY_SLOT_W + 12);
		if (slots[s] >= 0)
		{
			var src = SYN_INST[Math.floor(slots[s] / 16)];
			var sb = synSlotBlock(slots[s]);
			plan.boxes.push([sx, y, SY_SLOT_W, SY_BOX_H, synTitle(sb[0], ft), 1, "EMPRESTADO DO " + src.n]);
			var c = 0;
			for (var it of sb[1])
				if (synShow(it[0], om))
				{
					plan.knobs.push([it[0], synLabel(it[1], ft), sx + 10 + c * EK_COL, y + 24]);
					c++;
				}
		}
		else if (pick[s] >= 0 && opts[s].length > 0)
			plan.boxes.push([sx, y, SY_SLOT_W, SY_BOX_H, "EMPRESTAR: ESCOLHA O BLOCO", 4, synOptionText(opts[s][pick[s]])]);
		else
			plan.boxes.push([sx, y, SY_SLOT_W, SY_BOX_H, "VAGA " + (s + 1), 2, ""]);
	}
	return plan;
}
// </syn-plan>

// botões da página do synth: instrumento < >, SAIDA, e os de cada vaga
var InstPrev = makeEditButtonIn("InstPrev", "<", 798, 36, 32, 30);
var InstNext = makeEditButtonIn("InstNext", ">", 1110, 36, 32, 30);
var SaidaBtn = makeEditButtonIn("SaidaBtn", "SAIDA / AMP / VOCODER", 514, 642, 230, 36);
var SY_ADD = [];
var SY_PREV = [];
var SY_NEXT = [];
var SY_PUT = [];
var SY_CANCEL = [];
var SY_DEL = [];
for (i = 0; i < 2; i++)
{
	SY_ADD.push(makeEditButtonIn("SlotAdd" + i, "+ EMPRESTAR UM BLOCO DE OUTRO INSTRUMENTO", 0, 0, 10, 10));
	SY_PREV.push(makeEditButtonIn("SlotPrev" + i, "<", 0, 0, 10, 10));
	SY_NEXT.push(makeEditButtonIn("SlotNext" + i, ">", 0, 0, 10, 10));
	SY_PUT.push(makeEditButtonIn("SlotPut" + i, "COLOCAR", 0, 0, 10, 10));
	SY_CANCEL.push(makeEditButtonIn("SlotCancel" + i, "CANCELAR", 0, 0, 10, 10));
	SY_DEL.push(makeEditButtonIn("SlotDel" + i, "TIRAR", 0, 0, 10, 10));
}
function synHideExtra()
{
	var i = 0;
	for (i = 0; i < 2; i++)
	{
		SY_ADD[i].set("visible", false);
		SY_PREV[i].set("visible", false);
		SY_NEXT[i].set("visible", false);
		SY_PUT[i].set("visible", false);
		SY_CANCEL[i].set("visible", false);
		SY_DEL[i].set("visible", false);
	}
}
synHideExtra();
InstPrev.set("visible", false);
InstNext.set("visible", false);
SaidaBtn.set("visible", false);

function synSave() { KVSynEdit.setValue({inst: SYN_ED.inst, slots: SYN_ED.slots}); }
function synLoad()
{
	var v = KVSynEdit.getValue();
	var i = 0;
	if (isDefined(v.inst) && isDefined(v.slots))
		for (i = 0; i < 4; i++)
		{
			SYN_ED.inst[i] = v.inst[i];
			SYN_ED.slots[i] = [v.slots[i][0], v.slots[i][1]];
		}
}
function synSlotsUsed(l) { return SYN_ED.slots[l][0] >= 0 || SYN_ED.slots[l][1] >= 0; }
// instrumento da camada: o escolhido; sem escolha (ou se o motor/filtro mudou pelo painel), o que bate
function synDetect()
{
	var l = LAYER.syn;
	var om = Math.round(kvGet("OscMode"));
	var ft = Math.round(kvGet("FilterType"));
	var ci = SYN_ED.inst[l];
	var j = 0;
	if (ci > 0 && !synSlotsUsed(l) && (SYN_INST[ci].e != om || SYN_INST[ci].f != ft)) ci = -1;
	if (ci < 0)
	{
		ci = 0;
		for (j = SYN_INST.length - 1; j > 0; j--) if (SYN_INST[j].e == om && SYN_INST[j].f == ft) ci = j;
		SYN_ED.inst[l] = ci;
		SYN_ED.slots[l] = [-1, -1];
	}
	return ci;
}
function synHybrid(l)
{
	var ci = SYN_ED.inst[l];
	if (ci <= 0) return false;
	return synSlotsUsed(l) || Math.round(kvGet("OscMode")) != SYN_INST[ci].e || Math.round(kvGet("FilterType")) != SYN_INST[ci].f;
}
// visor de cada knob
function synFmt(it, v)
{
	var om = Math.round(kvGet("OscMode"));
	var f = isDefined(it.f) ? it.f : "";
	var i = Math.round(v);
	if (f == "wave")
	{
		if (om == 0) return LISTS.wave[i];
		if (isDefined(LISTS["sub" + om])) return LISTS["sub" + om][i];
		return fmtNum(i + 1, 0);
	}
	if (f == "table") return om == 1 ? wavetableName(i) : fmtNum(i + 1, 0);
	if (f == "ctrl") return om == 0 ? SYN_CTRL[Math.round(kvGet("Waveform"))] + " " + fmtTen(v) : fmtTen(v);
	if (f == "fmpatch") return i < FM_NAMES.length ? FM_NAMES[i] : "Voz " + fmtNum(i + 1, 0);
	if (f == "fmalg") return fmtNum(i + 1, 0);
	return formatValue(it.e, v);
}
function synVals()
{
	var vals = [];
	var i = 0;
	for (i = 0; i < SYN_ED.items.length; i++)
	{
		var it = SYN_IT[SYN_ED.items[i]];
		vals.push([SYN_ED.vpos[i][0], SYN_ED.vpos[i][1], EK_COL - 6, synFmt(it, kvGet(it.p))]);
	}
	EditPanel.data.vals = vals;
}
function synHeader()
{
	var l = LAYER.syn;
	var ci = SYN_ED.inst[l];
	EditPanel.data.title = "SYNTH  -  CAMADA " + LAYER_ABC[l];
	EditPanel.data.sub = "Motor " + LISTS.osc[Math.round(kvGet("OscMode"))] + " + filtro " + LISTS.filter[Math.round(kvGet("FilterType"))] + (ci > 0 ? ". Embaixo: EMPRESTAR um bloco de outro instrumento." : ". LIVRE mostra todos os ajustes.");
	EditPanel.data.head = {inst: SYN_INST[ci].n, hybrid: synHybrid(l)};
}
// põe os knobs e os botões das vagas no lugar
function synLayout()
{
	var l = LAYER.syn;
	var ci = SYN_ED.inst[l];
	var om = Math.round(kvGet("OscMode"));
	var ft = Math.round(kvGet("FilterType"));
	var s = 0;
	var idx = 0;
	for (var kk of EDIT_KNOBS) kk.set("visible", false);
	synHideExtra();
	SYN_ED.layer = l;
	for (s = 0; s < 2; s++)
	{
		SYN_ED.opts[s] = ci > 0 && SYN_ED.slots[l][s] < 0 ? synOptions(ci, SYN_ED.slots[l], s) : [];
		if (SYN_ED.pick[s] >= SYN_ED.opts[s].length) SYN_ED.pick[s] = -1;
	}
	var plan = synPlan(ci, om, ft, SYN_ED.slots[l], SYN_ED.pick, SYN_ED.opts);
	var labels = [];
	SYN_ED.items = [];
	SYN_ED.vpos = [];
	for (var e of plan.knobs)
	{
		if (idx < EDIT_KNOBS.length)
		{
			var it = SYN_IT[e[0]];
			var k = EDIT_KNOBS[idx];
			var r = KVP_RANGE[KVP[it.p]];
			k.set("min", r[0]);
			k.set("max", r[1]);
			k.set("defaultValue", r[2]);
			k.set("stepSize", isDefined(it.s) ? it.s : ((r[1] - r[0]) > 20 ? 1 : 0.01));
			k.set("middlePosition", isDefined(it.m) ? it.m : (r[0] + r[1]) / 2);
			k.setPosition(e[2] + (EK_COL - EK_SIZE) / 2, e[3], EK_SIZE, EK_SIZE);
			k.setValue(kvGet(it.p));
			k.set("visible", true);
			labels.push([e[2], e[3] + EK_SIZE + 3, EK_COL, e[1], 14]);
			SYN_ED.items.push(e[0]);
			SYN_ED.vpos.push([e[2] + 3, e[3] + EK_SIZE + 19]);
			idx++;
		}
	}
	// botões das vagas
	for (var b of plan.boxes)
	{
		s = b[0] > SY_X0 + 100 ? 1 : 0;
		if (b[5] == 1)
		{
			SY_DEL[s].setPosition(b[0] + b[2] - 90, b[1] + 3, 80, 20);
			SY_DEL[s].set("visible", true);
		}
		else if (b[5] == 2)
		{
			SY_ADD[s].setPosition(b[0] + 20, b[1] + 30, b[2] - 40, 64);
			SY_ADD[s].set("visible", SYN_ED.opts[s].length > 0);
			if (SYN_ED.opts[s].length == 0) b[6] = "NADA PARA EMPRESTAR AQUI";
		}
		else if (b[5] == 4)
		{
			SY_PREV[s].setPosition(b[0] + 16, b[1] + 32, 34, 30);
			SY_NEXT[s].setPosition(b[0] + b[2] - 50, b[1] + 32, 34, 30);
			SY_PUT[s].setPosition(b[0] + b[2] / 2 - 110, b[1] + 72, 104, 28);
			SY_CANCEL[s].setPosition(b[0] + b[2] / 2 + 6, b[1] + 72, 104, 28);
			SY_PREV[s].set("visible", true);
			SY_NEXT[s].set("visible", true);
			SY_PUT[s].set("visible", true);
			SY_CANCEL[s].set("visible", true);
		}
	}
	EditPanel.data.boxes = plan.boxes;
	EditPanel.data.labels = labels;
	synVals();
	synHeader();
}
function synOpen()
{
	synLoad();
	SYN_ED.pick[0] = -1;
	SYN_ED.pick[1] = -1;
	synDetect();
	synLayout();
}
function synRefresh()
{
	synLayout();
	EditPanel.repaint();
}
// escolher o instrumento: põe o motor e o filtro dele e esvazia as vagas
function synSetInst(ci)
{
	var l = LAYER.syn;
	SYN_ED.inst[l] = ci;
	SYN_ED.slots[l] = [-1, -1];
	SYN_ED.pick[0] = -1;
	SYN_ED.pick[1] = -1;
	if (ci > 0)
	{
		kvSet("OscMode", SYN_INST[ci].e);
		kvSet("FilterType", SYN_INST[ci].f);
		kvSet("FilterOn", SYN_INST[ci].flt);
		syncSynthPanel();
	}
	synSave();
	synRefresh();
}
function onInstStep(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	var n = SYN_INST.length;
	var d = component == InstNext ? 1 : n - 1;
	synSetInst((SYN_ED.inst[LAYER.syn] + d) % n);
}
InstPrev.setControlCallback(onInstStep);
InstNext.setControlCallback(onInstStep);
// EMPRESTAR: + abre a escolha, < > trocam, COLOCAR põe, CANCELAR fecha, TIRAR devolve o original
function synPut(s, code)
{
	var l = LAYER.syn;
	var src = SYN_INST[Math.floor(code / 16)];
	var kind = synSlotBlock(code)[2];
	SYN_ED.slots[l][s] = code;
	if (kind == "osc") kvSet("OscMode", src.e);
	if (kind == "flt") { kvSet("FilterType", src.f); kvSet("FilterOn", 1); }
	syncSynthPanel();
}
function synTake(s)
{
	var l = LAYER.syn;
	var cur = SYN_INST[SYN_ED.inst[l]];
	var kind = synSlotBlock(SYN_ED.slots[l][s])[2];
	SYN_ED.slots[l][s] = -1;
	if (kind == "osc") kvSet("OscMode", cur.e);
	if (kind == "flt") { kvSet("FilterType", cur.f); kvSet("FilterOn", cur.flt); }
	syncSynthPanel();
}
function onSlotButton(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	var s = 0;
	for (s = 0; s < 2; s++)
	{
		var n = SYN_ED.opts[s].length;
		if (component == SY_ADD[s] && n > 0) SYN_ED.pick[s] = 0;
		else if (component == SY_PREV[s] && n > 0) SYN_ED.pick[s] = (SYN_ED.pick[s] + n - 1) % n;
		else if (component == SY_NEXT[s] && n > 0) SYN_ED.pick[s] = (SYN_ED.pick[s] + 1) % n;
		else if (component == SY_CANCEL[s]) SYN_ED.pick[s] = -1;
		else if (component == SY_PUT[s] && SYN_ED.pick[s] >= 0 && n > 0)
		{
			synPut(s, SYN_ED.opts[s][SYN_ED.pick[s]]);
			SYN_ED.pick[s] = -1;
			synSave();
		}
		else if (component == SY_DEL[s] && SYN_ED.slots[LAYER.syn][s] >= 0)
		{
			synTake(s);
			synSave();
		}
	}
	synRefresh();
}
for (i = 0; i < 2; i++)
{
	SY_ADD[i].setControlCallback(onSlotButton);
	SY_PREV[i].setControlCallback(onSlotButton);
	SY_NEXT[i].setControlCallback(onSlotButton);
	SY_PUT[i].setControlCallback(onSlotButton);
	SY_CANCEL[i].setControlCallback(onSlotButton);
	SY_DEL[i].setControlCallback(onSlotButton);
}
// knob da página do synth
function synKnob(i, value)
{
	if (i < 0 || i >= SYN_ED.items.length) return;
	var it = SYN_IT[SYN_ED.items[i]];
	kvSet(it.p, value);
	if (it.y >= 1) syncSynthPanel();
	if (it.y == 2) SYN_ED.dirty = 1;
	synVals();
	synHeader();
	EditPanel.repaint();
}
// RESTAURAR ORIGINAL na página do synth: volta os ajustes, mas mantém o instrumento (motor e filtro)
function synRestore()
{
	for (var id of SYN_ED.items)
	{
		var p = SYN_IT[id].p;
		if (p != "OscMode" && p != "FilterType" && p != "FilterOn") kvSet(p, KVP_RANGE[KVP[p]][2]);
	}
	syncSynthPanel();
}

function ampSection() { return EDIT_AMP_SEC[editPage]; }
function ampPresetCount() { return AMP_FACTORY.length + AMP_USER.length; }
function ampPreset(i) { return i < AMP_FACTORY.length ? AMP_FACTORY[i] : AMP_USER[i - AMP_FACTORY.length]; }
// linha do AMP: preset e os nomes do que está escolhido (os botões TIPO giram por número)
function ampInfo()
{
	if (!isDefined(EDIT_AMP_SEC[editPage])) { EditPanel.data.ampLine = ""; return; }
	var s = ampSection();
	var pre = AMP_PRE_NAMES[Math.round(kvGet(s + "RigPreType"))];
	var cab = AMP_CAB_NAMES[Math.round(kvGet(s + "RigAmpType"))];
	var mic = AMP_MIC_NAMES[Math.round(kvGet(s + "RigMicType"))];
	var on = kvGet(s + "RigOn") > 0.5 ? "" : "  (DESLIGADO)";
	EditPanel.data.ampLine = ampPreset(ampPresetIndex).nome + on + "  |  " + pre + " > " + cab + " > " + mic;
}
function ampRefreshKnobs()
{
	var s = ampSection();
	var i = 0;
	for (i = 0; i < AMP_FIELDS.length; i++) AMP_KNOBS[i].setValue(kvGet(s + AMP_FIELDS[i][0]));
	ampInfo();
	EditPanel.repaint();
}
function ampApplyPreset(i)
{
	var s = ampSection();
	var p = ampPreset(i);
	var j = 0;
	for (j = 0; j < AMP_FIELDS.length; j++) kvSet(s + AMP_FIELDS[j][0], p.v[j]);
	ampRefreshKnobs();
}
function onAmpStep(component, value)
{
	if (value < 0.5 || !isDefined(EDIT_AMP_SEC[editPage])) return;
	var n = ampPresetCount();
	ampPresetIndex = (ampPresetIndex + (component == AmpNext ? 1 : n - 1)) % n;
	ampApplyPreset(ampPresetIndex);
}
AmpPrev.setControlCallback(onAmpStep);
AmpNext.setControlCallback(onAmpStep);
// salva o ajuste atual como preset do usuário (kvnord\amp-presets.json)
function onAmpSave(component, value)
{
	if (value < 0.5 || !isDefined(EDIT_AMP_SEC[editPage])) return;
	var s = ampSection();
	var v = [];
	for (var f of AMP_FIELDS) v.push(kvGet(s + f[0]));
	AMP_USER.push({nome: "Meu preset " + (AMP_USER.length + 1), v: v});
	AMP_USER_FILE.writeObject({lista: AMP_USER});
	ampPresetIndex = ampPresetCount() - 1;
	ampInfo();
	EditPanel.repaint();
}
AmpSave.setControlCallback(onAmpSave);
function onAmpKnob(component, value)
{
	var i = AMP_KNOBS.indexOf(component);
	if (i < 0 || !isDefined(EDIT_AMP_SEC[editPage])) return;
	kvSet(ampSection() + AMP_FIELDS[i][0], value);
	ampInfo();
	EditPanel.repaint();
}
for (var k of AMP_KNOBS) k.setControlCallback(onAmpKnob);

// ---------- IR do falante (AMP) e da caixa Leslie: escolha em dois níveis ----------
// O motor separa os IRs por tipo (pasta C:\KV\IR\Gabinete, \Leslie, \Reverb, \Corpo, ou pela
// duração) e grava em kvnord\irs-gabinete.txt / irs-leslie.txt uma linha "pasta|nome" por IR.
// Parâmetro: 0 = modelado (filtros), 1 = IR de fábrica, 2.. = IR da lista (2 = linha 1).
// PASTA < > passa por MODELADO, FABRICA e cada pasta; IR < > anda dentro da pasta. Fica no preset.
var IR_FILES = ["C:/KV/KVStage/kvnord/irs-gabinete.txt", "C:/KV/KVStage/kvnord/irs-leslie.txt"];
var IR_TITLES = ["IR DO FALANTE", "IR DA LESLIE"];
var IR_FACTORY_TEXT = ["", "Caixa 122 + sala"];
// [pastas], [[índice da pasta, nome]]
var IR_LISTS = [{folders: [], items: []}, {folders: [], items: []}];
function irLoad(t)
{
	var L = IR_LISTS[t];
	L.folders.clear();
	L.items.clear();
	for (var line of fileLines(FileSystem.fromAbsolutePath(IR_FILES[t])))
	{
		var parts = line.split("|");
		var folder = parts.length > 1 ? parts[0] : "Geral";
		var name = parts.length > 1 ? parts[1] : parts[0];
		var fi = L.folders.indexOf(folder);
		if (fi < 0) { L.folders.push(folder); fi = L.folders.length - 1; }
		L.items.push([fi, name]);
	}
}
// qual parâmetro cada seletor muda (o do AMP segue a seção da página)
function irParam(t) { return t == 0 ? ampSection() + "RigCabIR" : "LeslieIR"; }
function irValue(t) { return Math.round(kvGet(irParam(t))); }
// posição no 1º nível: 0 modelado, 1 fábrica, 2.. pasta
function irFolderPos(t, v)
{
	if (v < 2) return v;
	var it = IR_LISTS[t].items[v - 2];
	return isDefined(it) ? 2 + it[0] : 1;
}
function irFirstOf(t, f)
{
	var i = 0;
	var items = IR_LISTS[t].items;
	for (i = 0; i < items.length; i++) if (items[i][0] == f) return i + 2;
	return 0;
}
// textos dos dois visores
function irTexts(t)
{
	var v = irValue(t);
	var L = IR_LISTS[t];
	if (v == 0) return ["MODELADO", "filtros do modelo"];
	var second = "";
	if (t == 0 && Math.round(kvGet(ampSection() + "RigAmpType")) == 0) second = "(escolha um gabinete)";
	if (v == 1) return ["FABRICA", second != "" ? second : (t == 0 ? AMP_CAB_NAMES[Math.round(kvGet(ampSection() + "RigAmpType"))] : IR_FACTORY_TEXT[t])];
	var it = L.items[v - 2];
	if (!isDefined(it)) return ["?", "IR " + (v - 1) + " nao encontrado"];
	var n = 0;
	var k = 0;
	var i = 0;
	for (i = 0; i < L.items.length; i++)
		if (L.items[i][0] == it[0]) { n++; if (i == v - 2) k = n; }
	return [L.folders[it[0]], second != "" ? second : it[1] + "  " + k + "/" + n];
}
// botões: [pasta <, pasta >, IR <, IR >] de cada seletor
var IR_BTNS = [];
for (i = 0; i < 8; i++)
{
	var ib = makeEditButtonIn("IrBtn" + i, i % 2 == 0 ? "<" : ">", 0, 0, 24, 24);
	ib.set("visible", false);
	IR_BTNS.push(ib);
}
// onde está cada seletor (x, y) na página aberta; -1 = não aparece
var IR_POS = [[-1, -1], [-1, -1]];
function irPlace(t, x, y, boxes, labels)
{
	var w = 206;
	var k = 0;
	IR_POS[t][0] = x;
	IR_POS[t][1] = y;
	boxes.push([x, y, w, 126, IR_TITLES[t]]);
	labels.push([x, y + 24, w, "PASTA"]);
	labels.push([x, y + 72, w, "IR"]);
	IR_BTNS[t * 4].setPosition(x + 8, y + 40, 24, 24);
	IR_BTNS[t * 4 + 1].setPosition(x + w - 32, y + 40, 24, 24);
	IR_BTNS[t * 4 + 2].setPosition(x + 8, y + 88, 24, 24);
	IR_BTNS[t * 4 + 3].setPosition(x + w - 32, y + 88, 24, 24);
	for (k = 0; k < 4; k++) IR_BTNS[t * 4 + k].set("visible", true);
	if (IR_LISTS[t].items.length == 0) irLoad(t);
}
function irInfo()
{
	var d = [];
	var t = 0;
	for (t = 0; t < 2; t++)
	{
		if (IR_POS[t][0] < 0) continue;
		var tx = irTexts(t);
		d.push([IR_POS[t][0] + 36, IR_POS[t][1] + 40, 134, tx[0]]);
		d.push([IR_POS[t][0] + 36, IR_POS[t][1] + 88, 134, tx[1]]);
	}
	EditPanel.data.irDisp = d;
}
function irHide()
{
	for (var b of IR_BTNS) b.set("visible", false);
	IR_POS[0][0] = -1;
	IR_POS[1][0] = -1;
	EditPanel.data.irDisp = [];
}
function onIrBtn(component, value)
{
	if (value < 0.5 || editPage == "") return;
	var i = IR_BTNS.indexOf(component);
	var t = Math.floor(i / 4);
	var k = i % 4;
	var L = IR_LISTS[t];
	if (L.items.length == 0) irLoad(t); // a lista pode ter ficado pronta depois de abrir
	var v = irValue(t);
	var dir = k % 2 == 0 ? -1 : 1;
	if (k < 2)
	{
		// pasta: MODELADO, FABRICA, pasta 1, pasta 2...
		var n = 2 + L.folders.length;
		var p = (irFolderPos(t, v) + dir + n) % n;
		v = p < 2 ? p : irFirstOf(t, p - 2);
	}
	else if (v >= 2 && isDefined(L.items[v - 2]))
	{
		// IR seguinte/anterior dentro da mesma pasta (dá a volta)
		var f = L.items[v - 2][0];
		var j = v - 2;
		var c = 0;
		for (c = 0; c < L.items.length; c++)
		{
			j = (j + dir + L.items.length) % L.items.length;
			if (L.items[j][0] == f) break;
		}
		v = j + 2;
	}
	kvSet(irParam(t), v);
	irInfo();
	EditPanel.repaint();
}
for (var b of IR_BTNS) b.setControlCallback(onIrBtn);

// ---------- efeitos do módulo (resumo na página) ----------
function fxRaw(chain, k)
{
	var n = chain + k;
	if (!isDefined(KVP[n])) return -1;
	return kvValues[KVP[n] - KVP_OFFSET];
}
function fxPct(chain, k)
{
	var n = chain + k;
	if (!isDefined(KVP[n])) return "-";
	var r = KVP_RANGE[KVP[n]];
	return fmtNum((kvValues[KVP[n] - KVP_OFFSET] - r[0]) / (r[1] - r[0]) * 100, 0) + "%";
}
function fxName(list, v)
{
	var i = Math.round(v);
	if (i < 0 || i >= list.length) return "-";
	return list[i];
}
function editFxRows()
{
	var f = EDIT_FOCUS[editPage];
	var chain = (f == 0 || FX_SEL[f] == 0) ? FX_CHAIN[f] : FX_LAYER_CHAIN[f][FX_SEL[f] - 1];
	var rows = [];
	rows.push([fxRaw(chain, "Mod1On") > 0.5, "MOD 1", fxName(LISTS.mod1, fxRaw(chain, "Mod1Type")), "RATE " + fxPct(chain, "Mod1Rate") + "  AMOUNT " + fxPct(chain, "Mod1Amount")]);
	rows.push([fxRaw(chain, "Mod2On") > 0.5, "MOD 2", fxName(LISTS.mod2, fxRaw(chain, "Mod2Type")), "RATE " + fxPct(chain, "Mod2Rate") + "  AMOUNT " + fxPct(chain, "Mod2Amount")]);
	rows.push([fxRaw(chain, "AmpOn") > 0.5, "AMP / EQ", fxName(LISTS.amp, fxRaw(chain, "AmpType")), "DRIVE " + fxPct(chain, "Drive") + "  BASS " + fxPct(chain, "Bass") + "  MID " + fxPct(chain, "Mid") + "  TREBLE " + fxPct(chain, "Treble")]);
	rows.push([fxRaw(chain, "CompOn") > 0.5, "COMP", fxName(LISTS.comp, fxRaw(chain, "CompFast")), "AMOUNT " + fxPct(chain, "CompAmount")]);
	rows.push([fxRaw(chain, "DelayOn") > 0.5, "DELAY", fxName(LISTS.delay, fxRaw(chain, "DelayPingPong")), "TIME " + fmtNum(fxRaw(chain, "DelayTime"), 0) + " ms  FEEDB " + fxPct(chain, "DelayFeedback") + "  MIX " + fxPct(chain, "DelayMix")]);
	rows.push([fxRaw(chain, "ReverbOn") > 0.5, "REVERB", fxName(LISTS.reverb, fxRaw(chain, "ReverbType")), "MIX " + fxPct(chain, "ReverbMix")]);
	EditPanel.data.fx = rows;
	var camada = (f == 0) ? "SAIDA GERAL" : (FX_SEL[f] == 0 ? "TODAS AS CAMADAS" : "CAMADA " + LAYER_ABC[FX_SEL[f] - 1]);
	EditPanel.data.fxTitle = "EFEITOS DO " + ["MASTER", "PIANO", "SYNTH", "ORGAO"][f] + "  (" + camada + ")";
}
// a coluna EFFECTS da direita passa a mostrar a cadeia do módulo em edição
function editFocus(f)
{
	var i = 0;
	focus = f;
	for (i = 0; i < FOCUS.length; i++)
	{
		Content.getComponent(FOCUS[i]).setValue(i == f ? 1 : 0);
		Content.getComponent(FOCUS[i] + "_Led").setValue(i == f ? 1 : 0);
	}
	refreshFx();
}
// o resumo acompanha o que muda na coluna EFFECTS enquanto a página está aberta
EditPanel.setTimerCallback(function()
{
	if (editPage == "") { this.stopTimer(); return; }
	editFxRows();
	ampInfo();
	irInfo();
	if (editPage == "synth")
	{
		if (SYN_ED.layer != LAYER.syn) synOpen();
		else if (SYN_ED.dirty == 1) { SYN_ED.dirty = 0; synLayout(); }
		synVals();
		synHeader();
	}
	this.repaint();
});

// ---------- montar a página ----------
function editHideAll()
{
	for (var k of EDIT_KNOBS) k.set("visible", false);
	for (var k of AMP_KNOBS) k.set("visible", false);
	for (var r of D6_ROCKERS) r.set("visible", false);
	D6Mute.set("visible", false);
	irHide();
	synHideExtra();
	EditPanel.data.vals = [];
	EditPanel.data.head = {};
}
// distribui os blocos da esquerda (x 28..744) em fileiras e põe cada controle no lugar
function editLayout(page)
{
	var list = EDIT_PAGES[page];
	var boxes = [];
	var labels = [];
	var x = 28;
	var y = 96;
	var rowH = 0;
	var idx = 0;
	var rock = 0;
	var j = 0;
	var lesEnd = 456;
	var lesY = 222;
	for (var g of EDIT_GROUPS[page])
	{
		var n = g[1];
		var cw = g[2] == "r" ? 70 : (g[2] == "m" ? 170 : EK_COL);
		var ih = g[2] == "r" ? 162 : (g[2] == "m" ? 110 : EK_SIZE + 34);
		var bw = n * cw + 20;
		var bh = ih + 34;
		if (x + bw > 744) { x = 28; y += rowH + 12; rowH = 0; }
		boxes.push([x, y, bw, bh, g[0]]);
		for (j = 0; j < n; j++)
		{
			var cx = x + 10 + j * cw;
			var cy = y + 26;
			if (g[2] == "r")
			{
				D6_ROCKERS[rock].setPosition(cx + 2, cy, 66, 162);
				D6_ROCKERS[rock].set("visible", true);
				rock++;
			}
			else if (g[2] == "m")
			{
				D6Mute.setPosition(cx + 10, cy + 30, 150, 50);
				D6Mute.setValue(kvGet("ClavMute"));
				D6Mute.set("visible", true);
			}
			else
			{
				var k = EDIT_KNOBS[idx];
				var e = list[idx];
				var r = KVP_RANGE[KVP[e[0]]];
				k.set("min", r[0]);
				k.set("max", r[1]);
				k.set("defaultValue", r[2]);
				k.set("stepSize", e.length > 2 ? e[2] : ((r[1] - r[0]) > 20 ? 1 : 0.01));
				k.setPosition(cx + (cw - EK_SIZE) / 2, cy + 2, EK_SIZE, EK_SIZE);
				k.setValue(kvGet(e[0]));
				k.set("visible", true);
				labels.push([cx, cy + EK_SIZE + 5, cw, e[1], 26]);
				idx++;
			}
		}
		if (g[0] == "LESLIE") { lesEnd = x + bw; lesY = y; }
		x += bw + 12;
		if (bh > rowH) rowH = bh;
	}
	// AMP / MICROFONE embaixo (menos no MASTER)
	if (isDefined(EDIT_AMP_SEC[page]))
	{
		var s = EDIT_AMP_SEC[page];
		var ax = 42;
		for (var ag of AMP_GROUPS)
		{
			var bw2 = ag[1].length * 64 + 16;
			boxes.push([ax, 466, bw2, 126, ag[0]]);
			for (j = 0; j < ag[1].length; j++)
			{
				var fi = ag[1][j];
				var f = AMP_FIELDS[fi];
				var ak = AMP_KNOBS[fi];
				var r2 = KVP_RANGE[KVP[s + f[0]]];
				ak.set("min", r2[0]);
				ak.set("max", r2[1]);
				ak.set("defaultValue", r2[2]);
				ak.set("stepSize", f.length > 2 ? f[2] : 0.01);
				ak.setPosition(ax + 8 + j * 64 + (64 - AK_SIZE) / 2, 494, AK_SIZE, AK_SIZE);
				ak.setValue(kvGet(s + f[0]));
				ak.set("visible", true);
				labels.push([ax + 8 + j * 64, 494 + AK_SIZE + 4, 64, f[1], 26]);
			}
			ax += bw2 + 14;
		}
		// IR do falante, à direita do AMP
		irPlace(0, 930, 466, boxes, labels);
	}
	// IR da Leslie, ao lado do bloco LESLIE
	if (page == "organ") irPlace(1, lesEnd + 12, lesY, boxes, labels);
	EditPanel.data.boxes = boxes;
	EditPanel.data.labels = labels;
}

function editOpen(page)
{
	editPage = page;
	editHideAll();
	if (page == "synth") synOpen();
	else editLayout(page);
	var hasAmp = isDefined(EDIT_AMP_SEC[page]);
	var syn = page == "synth" || page == "synthx";
	MasterBtn.set("visible", page != "master" && page != "synthx");
	BackBtn.set("visible", page == "master" || page == "synthx");
	PianoDirBtn.set("visible", page == "piano" || page == "ep");
	SoundSave.set("visible", syn || page == "organ");
	SoundDel.set("visible", syn || page == "organ");
	SaidaBtn.set("visible", page == "synth");
	InstPrev.set("visible", page == "synth");
	InstNext.set("visible", page == "synth");
	EditPanel.data.noFx = page == "synth";
	AmpPrev.set("visible", hasAmp);
	AmpNext.set("visible", hasAmp);
	AmpSave.set("visible", hasAmp);
	if (page == "clav") for (var r of D6_ROCKERS) r.repaint();
	EditPanel.data.title = EDIT_TITLES[page];
	EditPanel.data.sub = EDIT_SUBS[page];
	if (page == "synth") synHeader();
	EditPanel.data.info = "";
	EditPanel.data.amp = hasAmp;
	editFocus(EDIT_FOCUS[page]);
	editFxRows();
	ampInfo();
	irInfo();
	EditPanel.set("visible", true);
	EditPanel.repaint();
	EditPanel.startTimer(250);
}

function onEditKnob(component, value)
{
	var i = EDIT_KNOBS.indexOf(component);
	if (editPage == "synth") { synKnob(i, value); return; }
	var list = EDIT_PAGES[editPage];
	if (i >= 0 && i < list.length) kvSet(list[i][0], value);
	// TIMBRE/ACOUSTICS no painel também mostram o resultado
	if (editPage == "piano") showDisp("Disp_10");
}
for (var k of EDIT_KNOBS) k.setControlCallback(onEditKnob);

// RESTAURAR ORIGINAL: os ajustes finos da página (o AMP volta pelo preset "Desligado" ou pelos < >)
function onEditRestore(component, value)
{
	if (value < 0.5 || editPage == "") return;
	if (editPage == "synth") { synRestore(); editOpen("synth"); return; }
	for (var e of EDIT_PAGES[editPage]) kvSet(e[0], KVP_RANGE[KVP[e[0]]][2]);
	if (editPage == "clav")
		for (var e of ["ClavPickup", "ClavBrilliant", "ClavTreble", "ClavMedium", "ClavSoft", "ClavMute"]) kvSet(e, KVP_RANGE[KVP[e]][2]);
	editOpen(editPage);
}
EditRestore.setControlCallback(onEditRestore);
function onEditClose(component, value)
{
	if (value < 0.5) return;
	EditPanel.stopTimer();
	EditPanel.set("visible", false);
	if (editPage == "synth" || editPage == "synthx") syncSynthPanel();
	editPage = "";
}
EditClose.setControlCallback(onEditClose);

// MASTER abre a página do master; VOLTAR volta ao módulo de onde veio
function onMasterPage(component, value)
{
	if (value < 0.5 || editPage == "" || editPage == "master") return;
	editBack = editPage;
	editOpen("master");
}
MasterBtn.setControlCallback(onMasterPage);
function onBackPage(component, value)
{
	if (value < 0.5) return;
	if (editPage == "master") editOpen(editBack);
	else if (editPage == "synthx") editOpen("synth");
}
BackBtn.setControlCallback(onBackPage);
// SAIDA / AMP / VOCODER: a segunda página do synth (caráter, FM, vocoder, AMP e efeitos)
function onSaidaPage(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	editOpen("synthx");
}
SaidaBtn.setControlCallback(onSaidaPage);
// PASTA NORD: escolhe a pasta com os pianos (.npno / .sfz, procura nas subpastas também)
// SETTINGS (o painel; os controles ficam no fim do script)
function pianoFolderText()
{
	if (isDefined(PIANO_DIR_FILE) && PIANO_DIR_FILE.isFile() && PIANO_DIR_FILE.loadAsString().trim() != "") return PIANO_DIR_FILE.loadAsString().trim();
	if (CAT.pasta != "") return CAT.pasta + "  (achada sozinha)";
	return "(procurando a pasta NORD)";
}

var SettingsPanel = Content.addPanel("SettingsPanel", 220, 170);
SettingsPanel.setPosition(220, 170, 1100, 760);
SettingsPanel.set("saveInPreset", false);
SettingsPanel.set("allowCallbacks", "Clicks Only");
SettingsPanel.set("visible", false);
SettingsPanel.setPaintRoutine(function(g)
{
	g.fillAll(0xF8161616);
	g.setColour(0xFFD52B2B);
	g.drawRect([0, 0, this.getWidth(), this.getHeight()], 2);
	g.setFont("Arial Bold", 26);
	g.setColour(0xFFFFFFFF);
	g.drawAlignedText("SETTINGS", [30, 16, 600, 36], "left");
	// títulos dos blocos
	g.setFont("Arial Bold", 17);
	g.setColour(0xFFFF6A5A);
	g.drawAlignedText("AUDIO", [30, 66, 300, 24], "left");
	g.drawAlignedText("ENTRADAS MIDI", [500, 66, 300, 24], "left");
	g.drawAlignedText("BIBLIOTECA NORD", [790, 66, 300, 24], "left");
	g.drawAlignedText("PROGRAMAS NORD", [790, 362, 300, 24], "left");
	g.drawAlignedText("ACEITAR DO TECLADO", [30, 590, 400, 24], "left");
	g.drawAlignedText("MICROFONE DO VOCODER", [30, 474, 400, 24], "left");
	g.setColour(0x40FFFFFF);
	g.drawLine(480, 480, 66, 570, 1);
	g.drawLine(770, 770, 66, 570, 1);
	g.drawLine(20, 1080, 580, 580, 1);
	// biblioteca: pasta atual e quantos pianos achou
	g.setFont("Arial", 14);
	g.setColour(0xFFB0B0B0);
	g.drawAlignedText("Pasta ou backup:", [790, 96, 290, 20], "left");
	g.setColour(0xFFFFFFFF);
	g.drawMultiLineText(pianoFolderText(), [790, 132], 290, "left", 2);
	g.setColour(0xFFB0B0B0);
	g.drawAlignedText(fmtNum(PIANOS.length - MODELS.length, 0) + " pianos  " + fmtNum(NORD_SMP.length, 0) + " amostras  "
		+ fmtNum(CAT.programas.length, 0) + " programas", [790, 176, 290, 20], "left");
	g.drawAlignedText(CAT.lendo ? "lendo a pasta..." : (CAT.erros.length > 0 ? CAT.erros[0] : fmtNum(CAT.pacotes.length, 0) + " backups / pacotes lidos"),
		[790, 198, 290, 20], "left");
	// programa Nord escolhido
	if (CAT.programas.length > 0)
	{
		var np = CAT.programas[NPROG.i % CAT.programas.length];
		g.setFont("Arial Bold", 15);
		g.setColour(0xFFFFFFFF);
		g.drawAlignedText(fmtNum(NPROG.i % CAT.programas.length + 1, 0) + "/" + fmtNum(CAT.programas.length, 0) + "  " + np.nome, [790, 390, 290, 20], "left");
		g.setFont("Arial", 13);
		g.setColour(0xFFB0B0B0);
		g.drawAlignedText(np.origem + (np.cat != "" ? " / " + np.cat : ""), [790, 410, 290, 18], "left");
		g.drawMultiLineText(nordProgramText(np), [790, 494], 290, "left", 2);
	}
	else
	{
		g.setFont("Arial", 13);
		g.setColour(0xFFB0B0B0);
		g.drawMultiLineText("Nenhum programa Nord (.ns4p / .ns3f) na pasta ou nos backups.", [790, 400], 290, "left", 2);
	}
	g.setFont("Arial", 14);
	// MIDI por seção
	g.setColour(0xFFB0B0B0);
	g.drawAlignedText("Canal de cada secao:", [500, 400, 260, 20], "left");
	g.drawAlignedText("PIANO", [500, 430, 80, 24], "left");
	g.drawAlignedText("SYNTH", [500, 466, 80, 24], "left");
	g.drawAlignedText("ORGAO", [500, 502, 80, 24], "left");
	// microfone: vem da entrada do dispositivo escolhido em AUDIO
	g.setFont("Arial", 12);
	g.drawMultiLineText("O mic e a entrada do dispositivo acima (ASIO: entradas 1-2 da interface; Windows Audio: o mic padrao de gravacao do Windows).", [30, 546], 440, "left", 1);
});

// relê a lista de pianos e as gravações dos pianos elétricos
function rescanPianos()
{
	// o motor lê a pasta (e os backups/pacotes dentro dela) e os painéis recebem a lista nova
	nordScan();
}
function choosePianoFolder()
{
	FileSystem.browseForDirectory(FileSystem.getFolder(FileSystem.UserHome), function(dir)
	{
		if (!isDefined(dir) || !dir.isDirectory()) return;
		PIANO_DIR_FILE.writeString(dir.toString(0));
		rescanPianos();
		SettingsPanel.repaint();
	});
}
// um backup (.ns4b) ou pacote (.ns4pbundle...) sozinho: os timbres e programas dele, sem extrair
function chooseNordBackup()
{
	FileSystem.browse(FileSystem.getFolder(FileSystem.UserHome), false, "*.ns4b;*.ns4pbundle;*.np4pbundle;*.np5pbundle;*.ne6pbundle;*.ng2pbundle;*.ns3fb", function(f)
	{
		if (!isDefined(f) || !f.isFile()) return;
		PIANO_DIR_FILE.writeString(f.toString(0));
		rescanPianos();
		SettingsPanel.repaint();
	});
}
function onPianoDir(component, value)
{
	if (value < 0.5) return;
	choosePianoFolder();
}
PianoDirBtn.setControlCallback(onPianoDir);
function onSoundSave(component, value)
{
	if (value < 0.5) return;
	var t = (editPage == "synth" || editPage == "synthx") ? "syn" : "org";
	saveUserSound(t);
	EditPanel.data.info = "Gravado como \"" + (t == "syn" ? NAMES.syn[LAYER.syn] : NAMES.org[LAYER.org]) + "\" (camada " + LAYER_ABC[t == "syn" ? LAYER.syn : LAYER.org] + ")";
	EditPanel.repaint();
}
SoundSave.setControlCallback(onSoundSave);
function onSoundDel(component, value)
{
	if (value < 0.5) return;
	var t = (editPage == "synth" || editPage == "synthx") ? "syn" : "org";
	EditPanel.data.info = deleteUserSound(t) ? "Som apagado" : "Sons de fabrica nao podem ser apagados";
	EditPanel.repaint();
}
SoundDel.setControlCallback(onSoundDel);


function onEditButton(component, value)
{
	if (value < 0.5) return;
	var id = component.get("id");
	if (id == "EditPiano")
	{
		var pm = Math.round(kvGet("PianoModel"));
		editOpen(pm == 4 ? "clav" : (pm > 0 ? "ep" : "piano"));
	}
	else if (id == "EditOrgan") editOpen("organ");
	else editOpen("synth");
}
EditPiano.setControlCallback(onEditButton);
EditSynth.setControlCallback(onEditButton);
EditOrgan.setControlCallback(onEditButton);

// ---------- PROGRAMAS: 8 bancos (A-H) x 10 programas, nos botões do painel ----------
// 1-10 abre o programa. Gravar, como no Nord:
//   STORE  -> escolha o lugar (1-10; setas ou YES/NO trocam o banco) -> STORE ou YES grava, NO cancela
//   SAVE PROG -> grava as mudanças no programa aberto (se ele já tem algo, pede YES antes)
//   LOAD   -> abre de novo o programa atual, desfazendo as mudanças não gravadas
// YES/+ e NO/- trocam o banco quando não há gravação esperando confirmação.
// Cada programa é um preset do HISE (pasta UserPresets): A01, A02 ... H10. O nome de cada um
// (os timbres ligados na hora de gravar, ou o nome do programa Nord) fica em kvnord\programas-kv.json.
// Os bancos N1, N2... são da pasta NORD e não recebem gravação (seriam apagados no próximo IMPORTAR TUDO).
var BANKS = ["A", "B", "C", "D", "E", "F", "G", "H"];
// depois do H vêm os bancos N1, N2... com os programas Nord importados (IMPORTAR TUDO no
// SETTINGS), 10 por banco, na ordem da pasta. Arquivos N0001.preset...; nomes em
// kvnord\nord-programas.json
var NORD_PROGS_FILE = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/nord-programas.json");
var NORD_PROGS = [];
function loadNordProgs()
{
	NORD_PROGS.clear();
	if (!isDefined(NORD_PROGS_FILE) || !NORD_PROGS_FILE.isFile()) return;
	var o = NORD_PROGS_FILE.loadAsObject();
	if (isDefined(o) && isDefined(o.lista)) for (var e of o.lista) NORD_PROGS.push(e);
}
loadNordProgs();
function bankCount() { return 8 + Math.ceil(NORD_PROGS.length / 10); }
function bankName(b) { return b < 8 ? BANKS[b] : "N" + fmtNum(b - 7, 0); }
function nordProgNum(i)
{
	var t = fmtNum(i + 1, 0);
	while (t.length < 4) t = "0" + t;
	return "N" + t;
}
var PROG_BTN = ["Btn_6", "Btn_7", "Btn_8", "Btn_9", "Btn_10", "Btn_11", "Btn_12", "Btn_13", "Btn_14", "Btn_15"];
var PROG_LED = ["Led_2", "Led_3", "Led_4", "Led_5", "Led_6", "Led_7", "Led_8", "Led_9", "Led_10", "Led_11"];
var bank = 0;
var program = -1;
// gravação esperando: mode "" (nenhuma), "store" (STORE: escolhendo o lugar) ou "save" (SAVE PROG
// por cima de um programa que já existe); dest = número escolhido no STORE; name = nome dado
var PST = {mode: "", dest: -1, name: ""};
var PROG_NAMES_FILE = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/programas-kv.json");
var PROG_NAMES = {o: {}};
function loadProgNames()
{
	if (!isDefined(PROG_NAMES_FILE) || !PROG_NAMES_FILE.isFile()) return;
	var o = PROG_NAMES_FILE.loadAsObject();
	if (isDefined(o) && isDefined(o.nomes)) PROG_NAMES.o = o.nomes;
}
loadProgNames();

function progName(b, n) { return b < 8 ? BANKS[b] + (n < 9 ? "0" : "") + fmtNum(n + 1, 0) : nordProgNum((b - 8) * 10 + n); }
function progFile(b, n)
{
	return FileSystem.getFolder(FileSystem.UserPresets).getChildFile(progName(b, n) + ".preset");
}
// o que aparece na linha 2: "A03 Royal Grand + Pad", "A04 (vazio)" ou o nome do programa Nord
function progLabel(b, n)
{
	var ni = (b - 8) * 10 + n;
	if (b >= 8 && ni < NORD_PROGS.length) return NORD_PROGS[ni].nome;
	var k = progName(b, n);
	if (!progFile(b, n).isFile()) return k + " (vazio)";
	var nm = PROG_NAMES.o[k];
	return (isDefined(nm) && nm != "") ? k + " " + nm : k;
}
// nome automático: o que está ligado (piano, synth e órgão da camada A)
function progAutoName()
{
	var t = "";
	if (kvGet("PianoOn") > 0.5 && NAMES.pnoA != "") t = NAMES.pnoA;
	if (kvGet("SynthOn") > 0.5) t += (t == "" ? "" : " + ") + NAMES.syn[0];
	if (kvGet("OrganOn") > 0.5) t += (t == "" ? "" : " + ") + NAMES.org[0];
	return t == "" ? "Programa" : t;
}
function showProgram(msg)
{
	kvTela("Screen_1_L1", "<  Banco " + bankName(bank) + "  >");
	var n = PST.mode == "store" ? PST.dest : program;
	var t = "- -";
	if (PST.mode == "store" && n < 0) t = "escolha 1 a 10";
	else if (n >= 0) t = progLabel(bank, n);
	kvTela("Screen_1_L2", "<  " + t + "  >");
	kvTela("Screen_1_L6", msg);
	var i = 0;
	for (i = 0; i < 10; i++) Content.getComponent(PROG_LED[i]).setValue(i == n ? 1 : 0);
}
function progNoStore() { showProgram("Banco " + bankName(bank) + " é da pasta NORD: grave em A a H"); }
function storeStart(name)
{
	PST.mode = "store";
	PST.dest = -1;
	PST.name = name;
	showProgram("GRAVAR: escolha o número (NO cancela)");
}
function storePick(n)
{
	if (bank >= 8) { PST.dest = -1; progNoStore(); return; }
	PST.dest = n;
	showProgram((progFile(bank, n).isFile() ? "SUBSTITUIR? " : "") + "STORE ou YES grava, NO cancela");
}
function progCancel(msg)
{
	PST.mode = "";
	PST.dest = -1;
	PST.name = "";
	showProgram(msg);
}
function progSave(b, n, name)
{
	var k = progName(b, n);
	Engine.saveUserPreset(k);
	PROG_NAMES.o[k] = name != "" ? name : progAutoName();
	PROG_NAMES_FILE.writeObject({nomes: PROG_NAMES.o});
	bank = b;
	program = n;
	progCancel("gravado em " + k);
}
// STORE / SAVE PROG / YES confirmando: grava se há um lugar escolhido
function progConfirm()
{
	if (PST.mode == "store" && PST.dest >= 0 && bank < 8) { progSave(bank, PST.dest, PST.name); return true; }
	if (PST.mode == "save" && program >= 0 && bank < 8) { progSave(bank, program, ""); return true; }
	return false;
}
function progOpen(n)
{
	program = n;
	var f = progFile(bank, n);
	if (f.isFile())
	{
		Engine.loadUserPreset(f);
		showProgram("");
	}
	else showProgram("vazio: use STORE para gravar aqui");
}
function onProgram(component, value)
{
	if (value < 0.5) return;
	var n = PROG_BTN.indexOf(component.get("id"));
	if (PST.mode == "store") { storePick(n); return; }
	if (PST.mode == "save") { PST.mode = ""; }
	progOpen(n);
}
for (var b of PROG_BTN)
{
	Content.getComponent(b).set("isMomentary", true);
	Content.getComponent(b).setControlCallback(onProgram);
}
function progBank(dir)
{
	bank = (bank + dir + bankCount()) % bankCount();
	if (PST.mode == "store")
	{
		PST.dest = -1;
		program = -1;
		showProgram(bank >= 8 ? "Banco " + bankName(bank) + " é da pasta NORD: grave em A a H" : "GRAVAR: escolha o número (NO cancela)");
	}
	else
	{
		PST.mode = "";
		program = -1;
		showProgram("");
	}
}
function onProgramCmd(component, value)
{
	if (value < 0.5) return;
	var id = component.get("id");
	if (id == "Btn_STORE_1")
	{
		if (progConfirm()) return;
		if (PST.mode == "store") progCancel("cancelado");
		else storeStart("");
	}
	else if (id == "Btn_SAVE_PROG_1")
	{
		if (progConfirm()) return;
		if (PST.mode != "") return;
		if (program < 0) storeStart("");
		else if (bank >= 8) progNoStore();
		else if (progFile(bank, program).isFile())
		{
			PST.mode = "save";
			showProgram("SUBSTITUIR " + progName(bank, program) + "? YES grava, NO cancela");
		}
		else progSave(bank, program, "");
	}
	else if (id == "Btn_LOAD_1")
	{
		if (PST.mode != "") progCancel("");
		if (program >= 0 && progFile(bank, program).isFile())
		{
			Engine.loadUserPreset(progFile(bank, program));
			showProgram("mudanças desfeitas");
		}
		else showProgram("escolha um programa (1 a 10)");
	}
	else if (id == "Btn_YES_1")
	{
		if (progConfirm()) return;
		if (PST.mode == "save") return;
		progBank(1);
	}
	else if (id == "Btn_NO_1")
	{
		if (PST.mode != "") progCancel("cancelado");
		else progBank(-1);
	}
}
for (var b of ["Btn_STORE_1", "Btn_SAVE_PROG_1", "Btn_LOAD_1", "Btn_YES_1", "Btn_NO_1"])
{
	Content.getComponent(b).set("isMomentary", true);
	Content.getComponent(b).set("saveInPreset", false);
	Content.getComponent(b).setControlCallback(onProgramCmd);
}

// ---------- o que cada seta faz ----------
// tela PROGRAM: banco (inclusive os bancos N da pasta NORD) e programa
function progSlots(b)
{
	if (b < 8) return 10;
	return Math.min(10, NORD_PROGS.length - (b - 8) * 10);
}
function openProgram(b, n)
{
	if (PST.mode == "store") { bank = b; storePick(n); return; }
	PST.mode = "";
	bank = b;
	progOpen(n);
}
ARROW["Screen_1_L1"] = function(dir) { progBank(dir); };
function progArrow(dir)
{
	var b = bank;
	var cur = PST.mode == "store" ? PST.dest : program;
	var n = cur < 0 ? (dir > 0 ? -1 : progSlots(b)) : cur;
	n = n + dir;
	// passou do fim (ou do começo) do banco: vai para o banco seguinte (ou anterior)
	var tries = 0;
	while ((n < 0 || n >= progSlots(b)) && tries < bankCount())
	{
		b = (b + dir + bankCount()) % bankCount();
		n = dir > 0 ? 0 : progSlots(b) - 1;
		tries++;
	}
	if (n < 0 || n >= progSlots(b)) return;
	openProgram(b, n);
}
ARROW["Screen_1_L2"] = function(dir) { progArrow(dir); };
// piano: linha 1 = biblioteca (categoria), linha 2 = timbre
function pianoUsable(i) { return LAYER.pno == 0 || PIANOS[i].model == 0; }
function pianoCatStep(dir)
{
	var n = PIANOS.length;
	if (n == 0) { kvTela("Screen_2_L3", "biblioteca vazia"); return; }
	var cur = LAYER.pno == 1 ? NAMES.pnoBIdx : pianoIndex;
	if (cur < 0) cur = 0;
	var cat = PIANOS[cur].cat;
	var j = -1;
	var k = 0;
	var i = 0;
	// o próximo piano (na direção da seta) de outra biblioteca
	for (k = 1; k < n; k++)
	{
		i = ((cur + dir * k) % n + n) % n;
		if (pianoUsable(i) && PIANOS[i].cat != cat) { j = i; break; }
	}
	if (j < 0) { kvTela("Screen_2_L3", "só tem uma biblioteca"); return; }
	// voltando: vai para o primeiro piano daquela biblioteca
	if (dir < 0)
	{
		for (k = 1; k < n; k++)
		{
			i = ((j - 1) % n + n) % n;
			if (PIANOS[i].cat != PIANOS[j].cat) break;
			if (pianoUsable(i)) j = i;
			else break;
		}
	}
	// pianoStep(1) avança para j a partir do anterior
	if (LAYER.pno == 1) NAMES.pnoBIdx = (j - 1 + n) % n;
	else pianoIndex = (j - 1 + n) % n;
	pianoStep(1);
}
ARROW["Screen_2_L1"] = function(dir) { pianoCatStep(dir); };
ARROW["Screen_2_L2"] = function(dir) { pianoStep(dir); };
// synth: linha 1 = som, linha 2 = oscilador (no FM, a voz do DX7), linha 3 = biblioteca
function soundGroupStep(t, dir)
{
	var n = soundCount(t);
	var cur = t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org];
	var g = soundGroup(t, cur);
	var j = -1;
	var k = 0;
	var i = 0;
	for (k = 1; k < n; k++)
	{
		i = ((cur + dir * k) % n + n) % n;
		if (soundGroup(t, i) != g) { j = i; break; }
	}
	if (j < 0) return;
	if (dir < 0)
		while (soundGroup(t, ((j - 1) % n + n) % n) == soundGroup(t, j) && ((j - 1) % n + n) % n != cur) j = ((j - 1) % n + n) % n;
	applySound(t, j);
}
ARROW["Screen_3_L1"] = function(dir) { soundStep("syn", dir); };
ARROW["Screen_3_L2"] = function(dir)
{
	if (fmMode()) stepDisp("Disp_33", dir);
	else stepDisp("Disp_15", dir);
	showFmName();
};
ARROW["Screen_3_L3"] = function(dir) { soundGroupStep("syn", dir); };
// órgão: linha 1 = som, linha 2 = modelo (B3, Vox, Farfisa, tubos)
ARROW["Screen_4_L1"] = function(dir) { soundStep("org", dir); };
ARROW["Screen_4_L2"] = function(dir) { stepDisp("Disp_44", dir); updateScreens(); };

initFromPanel();
Content.getComponent("Disp_2").set("text", "INT");
showDisp("Disp_3");
showDisp("Disp_50");
loadFmBanks();
loadIrNames();
// piano padrão: o último piano da camada A (kvnord\\piano-a.txt) abre já na inicialização;
// se o preset tiver outro, o KVPianoPath troca depois (sem corte)
if (PIANO_A_FILE.isFile() && PIANO_A_FILE.loadAsString().trim() != "") kvSend(PIANO_A_FILE.loadAsString().trim());
else KV.setAttribute(0, Math.randInt(1, 999)); // versões antigas: o último pedido de piano.txt
// e lê a pasta NORD de novo (pega timbres novos; o catálogo anterior já está nos painéis)
nordScan();
kvTela("Screen_1_L6", "Piano: abrindo...");
onFocus(Content.getComponent("Focus_Piano"), 1);
showProgram("");
refreshDisplays();
pushAll();


// ---------- PROGRAMAS NORD: um programa da pasta NORD vira um programa novo do KV ----------
// Programas do Stage 4 (.ns4p, soltos ou dentro de backups): o motor lê as seções e camadas
// ligadas, o piano e as amostras (pelo hash do nome, achados na pasta) e o órgão (modelo,
// drawbars, percussão, vibrato). Pacotes de outros teclados: o piano e as amostras do meta.xml.
// Timbre que não está na pasta: o piano elétrico cai no modelo do KV (Rhodes, Wurlitzer,
// Clavinet, CP), o acústico no primeiro piano do mesmo tipo; a camada do synth no motor do synth.
// Camada de oscilador: o motor traduz o som do Nord (oscilador, filtro, envelopes, LFO, vibrato,
// unison, glide) para os parâmetros do synth do KV ("synv"); volumes das camadas também.
function nordFindPiano(path)
{
	var i = 0;
	for (i = 0; i < PIANOS.length; i++) if (PIANOS[i].path == path) return i;
	return -1;
}
function nordFindSample(path)
{
	var i = 0;
	for (i = 0; i < NORD_SMP.length; i++) if (NORD_SMP[i].nord == path) return i;
	return -1;
}
// modelo do KV para um piano que não está na pasta (-1 = nenhum)
function modelForProgram(p)
{
	var txt = (p.faltando.join(" ") + " " + p.nome).toLowerCase();
	var m = 1;
	if (txt.indexOf("clav") != -1 || p.pianoCat == "Clav") return 4;
	for (m = 1; m < EP_KEYS.length; m++)
		for (var k of EP_KEYS[m])
			if (txt.indexOf(k) != -1 && epNameOk(m, txt)) return m;
	if (p.pianoCat == "Electric") return 1;
	return -1;
}
// som do synth do Nord na camada l (valores já nos parâmetros do KV)
function applySynthValues(l, vals, nome)
{
	LAYER.syn = l;
	KV_BULK.on = true;
	for (var n of SYN_LAYER_P) kvSet(n, isDefined(vals[n]) ? vals[n] : KVP_RANGE[KVP[n]][2]);
	KV_BULK.on = false;
	synSample(l, "");
	NAMES.syn[l] = nome;
	NAMES.synIdx[l] = 0;
}
function setLayerLevel(sn, l, v)
{
	Content.getComponent(LAYERS[sn][l].f).setValue(v);
	layerGain(sn, l, v);
}
// arm = true: arma o STORE no fim (CRIAR PROGRAMA); false: IMPORTAR TUDO grava sozinho
function applyNordProgram(p, arm)
{
	var has = isDefined(p.ns4) && isDefined(p.ns4.secoes);
	var secs = has ? p.ns4.secoes : [(p.pianos.length + p.faltando.length) > 0 ? 1 : 0, p.amostras.length > 0 ? 1 : 0, 0];
	var names = ["Piano", "Synth", "Organ"];
	var s = 0;
	var l = 0;
	for (s = 0; s < 3; s++) { setBtn(SECTION[names[s]].on, secs[s]); applySection(names[s]); }
	// piano A: o arquivo da pasta ou, sem ele, a modelagem
	selectLayer("Piano", 0);
	var pa = p.pianos.length > 0 ? p.pianos[0] : "";
	var i = pa != "" ? nordFindPiano(pa) : -1;
	if (i < 0 && secs[0] > 0)
	{
		var m = modelForProgram(p);
		if (m > 0) i = m - 1; // MODELS na ordem do número do modelo
		else for (l = MODELS.length; l < PIANOS.length; l++) if (i < 0 && PIANOS[l].cat == p.pianoCat) i = l;
	}
	if (i >= 0)
	{
		pianoIndex = i;
		kvSet("PianoModel", PIANOS[i].model);
		if (PIANOS[i].model == 0) loadPianoPath(PIANOS[i].path);
		else KVPianoPath.setValue("");
		showPiano(PIANOS[i].nome, PIANOS[i].cat);
	}
	else KVPianoPath.setValue(""); // o programa gravado não leva o piano do programa anterior
	// piano B
	var ib = p.pianos.length > 1 && p.pianos[1] != "" ? nordFindPiano(p.pianos[1]) : -1;
	if (ib >= 0) { NAMES.pnoBIdx = ib; NAMES.pnoB = PIANOS[ib].nome; loadPianoB(PIANOS[ib].path); }
	else { NAMES.pnoBIdx = -1; NAMES.pnoB = ""; NAMES.pnoBPath = ""; }
	if (has) for (l = 0; l < 2; l++) { setBtn(LAYERS["Piano"][l].on, p.ns4.pno[l]); layerOn("Piano", l, p.ns4.pno[l]); }
	// synth: amostra Nord na camada (ou o motor do synth)
	var nf = SYN_FACTORY.length + SOUND_USER.syn.length;
	for (l = 0; l < 3; l++)
	{
		var a = l < p.amostras.length ? p.amostras[l] : "";
		var k2 = a != "" ? nordFindSample(a) : -1;
		var layerOnNow = has ? p.ns4.syn[l] : (l == 0 && k2 >= 0 ? 1 : -1);
		LAYER.syn = l;
		if (k2 >= 0) applySound("syn", nf + k2);
		else if (has && isDefined(p.ns4.synv)) applySynthValues(l, p.ns4.synv[l], p.nome + " " + LAYER_ABC[l]);
		else if (layerOnNow > 0) applySound("syn", 0);
		if (layerOnNow >= 0) { setBtn(LAYERS["Synth"][l].on, layerOnNow); layerOn("Synth", l, layerOnNow); }
	}
	// os programas Nord têm 3 camadas de synth: a D fica desligada
	kvSet("SynthLayerDOn", 0);
	SYN_CD.l = 2;
	synColumn();
	selectLayer("Synth", 0);
	// órgão (só programas do Stage 4)
	if (has)
	{
		for (l = 0; l < 2; l++)
		{
			var o = p.ns4.org[l];
			LAYER.org = l;
			KV_BULK.on = true;
			kvSet("OrganModel", o.model);
			for (s = 0; s < 9; s++) kvSet("Drawbar" + (s + 1), o.db[s]);
			kvSet("PercOn", o.perc[0]);
			kvSet("PercThird", o.perc[1]);
			kvSet("PercFast", o.perc[2]);
			kvSet("PercSoft", o.perc[3]);
			kvSet("VibOn", o.vib);
			KV_BULK.on = false;
			NAMES.org[l] = p.nome;
			setBtn(LAYERS["Organ"][l].on, o.on);
			layerOn("Organ", l, o.on);
		}
		KVState.setValue(kvValues);
		selectLayer("Organ", 0);
	}
	// efeitos do programa (MOD 1/2, AMP/EQ, compressor, delay, reverb de cada seção e a Leslie)
	if (has && isDefined(p.ns4.fx))
	{
		LAYER.syn = 0;
		LAYER.org = 0;
		KV_BULK.on = true;
		for (var k of p.ns4.fx) kvSet(k, p.ns4.fx[k]);
		KV_BULK.on = false;
		for (l = 1; l < 4; l++) FX_SEL[l] = kvGet(FX_CHAIN[l] + "FxLayers") > 0.5 ? 1 : 0;
		if (!NORD_IMPORT.on) refreshFx();
	}
	// volumes das camadas
	if (has && isDefined(p.ns4.niveis))
	{
		var nv = p.ns4.niveis;
		setLayerLevel("Piano", 0, nv[0]);
		setLayerLevel("Piano", 1, nv[1]);
		for (l = 0; l < 3; l++) setLayerLevel("Synth", l, nv[2 + l]);
		setLayerLevel("Organ", 0, nv[5]);
		setLayerLevel("Organ", 1, nv[6]);
	}
	KVState.setValue(kvValues);
	saveNames();
	updateScreens();
	if (!arm) return;
	// grava num programa do KV: escolha o número (como o STORE), com o nome do programa Nord
	storeStart(p.nome);
}

// ---------- SETTINGS: áudio, MIDI, biblioteca e o que aceitar do teclado ----------
// (tudo aqui funciona; as escolhas ficam em kvnord\settings.json e voltam ao abrir)
var SETTINGS_FILE = FileSystem.fromAbsolutePath("C:/KV/KVStage/kvnord/settings.json");
function settingsSave()
{
	var o = {};
	for (var k of SET_PARAMS) o[k] = kvGet(k);
	SETTINGS_FILE.writeObject(o);
}
function settingsLoad()
{
	if (!isDefined(SETTINGS_FILE) || !SETTINGS_FILE.isFile()) return;
	var o = SETTINGS_FILE.loadAsObject();
	if (!isDefined(o)) return;
	for (var k of SET_PARAMS)
		if (isDefined(o[k])) kvSet(k, o[k]);
}
settingsLoad();

// zoom do SETTINGS: só os valores que cabem nesta tela (ver "JANELA" no começo)
var KV_ZOOMS_OK = [];
for (i = 0; i < KV_ZOOMS.length; i++)
	if (KV_ZOOMS[i] <= KV_ZOOM_MAX) KV_ZOOMS_OK.push(KV_ZOOMS[i]);
var SetAudio = Content.addFloatingTile("SetAudio", 0, 0);
SetAudio.set("parentComponent", "SettingsPanel");
SetAudio.setPosition(20, 96, 440, 370);
SetAudio.set("ContentType", "CustomSettings");
SetAudio.setContentData({
	"Type": "CustomSettings", "FontSize": 15,
	"ColourData": {"textColour": "0xFFFFFFFF", "bgColour": "0x00000000", "itemColour1": "0xFFD52B2B"},
	"Driver": true, "Device": true, "Output": true, "BufferSize": true, "SampleRate": true,
	"ScaleFactor": true, "GlobalBPM": false, "StreamingMode": false, "GraphicRendering": false,
	"SustainCC": false, "VoiceAmountMultiplier": false, "ClearMidiCC": false, "SampleLocation": false,
	"DebugMode": false, "UseOpenGL": false,
	"ScaleFactorList": KV_ZOOMS_OK
});
var SetMidi = Content.addFloatingTile("SetMidi", 0, 0);
SetMidi.set("parentComponent", "SettingsPanel");
SetMidi.setPosition(500, 96, 260, 250);
SetMidi.set("ContentType", "MidiSources");
SetMidi.setContentData({"Type": "MidiSources", "FontSize": 15,
	"ColourData": {"textColour": "0xFFFFFFFF", "bgColour": "0x00000000", "itemColour1": "0xFFD52B2B"}});

function setButton(id, text, x, y, w, toggle)
{
	var b = Content.addButton(id, 0, 0);
	b.set("parentComponent", "SettingsPanel");
	b.setPosition(x, y, w, 32);
	b.set("text", text);
	b.set("saveInPreset", false);
	b.set("isMomentary", !toggle);
	return b;
}
// MIDI por seção
var SetMulti = setButton("SetMulti", "MIDI POR SECAO", 500, 356, 260, true);
var SET_CH = [];
for (i = 0; i < 3; i++)
{
	var c = Content.addComboBox("SetCh" + i, 0, 0);
	c.set("parentComponent", "SettingsPanel");
	c.setPosition(590, 428 + i * 36, 170, 28);
	c.set("items", "Canal 1\nCanal 2\nCanal 3\nCanal 4\nCanal 5\nCanal 6\nCanal 7\nCanal 8\nCanal 9\nCanal 10\nCanal 11\nCanal 12\nCanal 13\nCanal 14\nCanal 15\nCanal 16");
	c.set("saveInPreset", false);
	SET_CH.push(c);
}
// biblioteca
var SetFolder = setButton("SetFolder", "ESCOLHER PASTA NORD", 790, 230, 290, false);
var SetBackup = setButton("SetBackup", "LER SO UM BACKUP / PACOTE", 790, 272, 290, false);
var SetScan = setButton("SetScan", "LER A PASTA DE NOVO", 790, 314, 290, false);
var ProgPrev = setButton("ProgPrev", "<", 790, 436, 56, false);
var ProgNext = setButton("ProgNext", ">", 852, 436, 56, false);
var ProgMake = setButton("ProgMake", "CRIAR PROGRAMA", 914, 436, 166, false);
var ProgAll = setButton("ProgAll", "IMPORTAR TUDO (BANCOS N)", 790, 538, 290, false);
// aceitar do teclado
var SET_ACCEPT = [
	setButton("SetSus", "PEDAL SUSTAIN", 30, 626, 240, true),
	setButton("SetPbMod", "PITCH BEND / MOD", 290, 626, 240, true),
	setButton("SetAt", "AFTERTOUCH", 550, 626, 240, true),
	setButton("SetExpr", "PEDAL EXPRESSAO", 810, 626, 240, true)
];
var SET_ACCEPT_P = ["AcceptSustain", "AcceptPbMod", "AcceptAftertouch", "AcceptExpression"];
var SetClose = setButton("SetClose", "FECHAR", 900, 700, 180, false);
// microfone do VOCODER: que entrada e quanto ganho
function setCombo(id, items, x, y, w)
{
	var c = Content.addComboBox(id, 0, 0);
	c.set("parentComponent", "SettingsPanel");
	c.setPosition(x, y, w, 28);
	c.set("items", items);
	c.set("saveInPreset", false);
	return c;
}
var SetMicIn = setCombo("SetMicIn", "Entradas 1 + 2\nSo a entrada 1\nSo a entrada 2", 30, 504, 200);
var SetMicGain = setCombo("SetMicGain", "Ganho 0 dB\nGanho +6 dB\nGanho +12 dB\nGanho +18 dB\nGanho +24 dB", 250, 504, 200);
function onSetMic(component, value)
{
	if (component == SetMicIn) kvSet("VocMicInput", value - 1);
	else kvSet("VocMicGain", (value - 1) * 6);
	settingsSave();
}
SetMicIn.setControlCallback(onSetMic);
SetMicGain.setControlCallback(onSetMic);

function settingsShow()
{
	SetMulti.setValue(kvGet("MidiMulti"));
	for (i = 0; i < 3; i++)
	{
		SET_CH[i].setValue(kvGet(["MidiChPiano", "MidiChSynth", "MidiChOrgan"][i]));
		SET_CH[i].set("enabled", kvGet("MidiMulti") >= 0.5);
	}
	for (i = 0; i < 4; i++) SET_ACCEPT[i].setValue(kvGet(SET_ACCEPT_P[i]));
	SetMicIn.setValue(Math.round(kvGet("VocMicInput")) + 1);
	SetMicGain.setValue(Math.round(kvGet("VocMicGain") / 6) + 1);
	SettingsPanel.set("visible", true);
	SettingsPanel.repaint();
}
function onSetMulti(component, value)
{
	kvSet("MidiMulti", value);
	for (var c of SET_CH) c.set("enabled", value >= 0.5);
	settingsSave();
}
SetMulti.setControlCallback(onSetMulti);
function onSetCh(component, value)
{
	var i = SET_CH.indexOf(component);
	kvSet(["MidiChPiano", "MidiChSynth", "MidiChOrgan"][i], value);
	settingsSave();
}
for (var c of SET_CH) c.setControlCallback(onSetCh);
function onSetAccept(component, value)
{
	kvSet(SET_ACCEPT_P[SET_ACCEPT.indexOf(component)], value);
	settingsSave();
}
for (var b of SET_ACCEPT) b.setControlCallback(onSetAccept);
function onSetFolder(component, value)
{
	if (value < 0.5) return;
	choosePianoFolder();
}
SetFolder.setControlCallback(onSetFolder);
function onSetScan(component, value)
{
	if (value < 0.5) return;
	rescanPianos();
	SettingsPanel.repaint();
}
SetScan.setControlCallback(onSetScan);
function onSetBackup(component, value)
{
	if (value < 0.5) return;
	chooseNordBackup();
}
SetBackup.setControlCallback(onSetBackup);
function onProgBrowse(component, value)
{
	if (value < 0.5 || CAT.programas.length == 0) return;
	var n = CAT.programas.length;
	NPROG.i = (NPROG.i % n + (component == ProgNext ? 1 : n - 1)) % n;
	SettingsPanel.repaint();
}
ProgPrev.setControlCallback(onProgBrowse);
ProgNext.setControlCallback(onProgBrowse);
function onProgMake(component, value)
{
	if (value < 0.5 || CAT.programas.length == 0) return;
	applyNordProgram(CAT.programas[NPROG.i % CAT.programas.length], true);
	SettingsPanel.set("visible", false);
}
ProgMake.setControlCallback(onProgMake);
HOOK.catalog = function() { SettingsPanel.repaint(); };
// IMPORTAR TUDO: cada programa Nord da pasta (e dos backups) vira um programa do KV nos bancos
// N1, N2... Um por vez: monta o som nos painéis sem abrir arquivos no motor e grava o preset.
var ImportTimer = Engine.createTimerObject();
ImportTimer.setTimerCallback(function()
{
	var i = NORD_IMPORT.i;
	if (i >= CAT.programas.length)
	{
		this.stopTimer();
		NORD_IMPORT.on = false;
		var lista = [];
		for (var p of CAT.programas) lista.push({nome: p.nome, origem: p.origem});
		NORD_PROGS_FILE.writeObject({lista: lista});
		loadNordProgs();
		// abre o primeiro importado (agora sim o motor abre piano e amostras)
		bank = 8;
		program = 0;
		if (progFile(8, 0).isFile()) Engine.loadUserPreset(progFile(8, 0));
		showProgram(fmtNum(lista.length, 0) + " programas Nord importados (bancos N1-N" + fmtNum(bankCount() - 8, 0) + ")");
		SettingsPanel.repaint();
		return;
	}
	applyNordProgram(CAT.programas[i], false);
	Engine.saveUserPreset(nordProgNum(i));
	NORD_IMPORT.i = i + 1;
	kvTela("Screen_1_L6", "Importando " + fmtNum(i + 1, 0) + " / " + fmtNum(CAT.programas.length, 0));
});
function onProgAll(component, value)
{
	if (value < 0.5 || CAT.programas.length == 0 || NORD_IMPORT.on) return;
	NORD_IMPORT.on = true;
	NORD_IMPORT.i = 0;
	SettingsPanel.set("visible", false);
	ImportTimer.startTimer(60);
}
ProgAll.setControlCallback(onProgAll);
function onSetClose(component, value)
{
	if (value < 0.5) return;
	SettingsPanel.set("visible", false);
}
SetClose.setControlCallback(onSetClose);
function onSettingsBtn(component, value)
{
	if (value < 0.5) return;
	if (SettingsPanel.get("visible")) SettingsPanel.set("visible", false);
	else settingsShow();
}
Content.getComponent("Btn_SETTINGS_1").set("isMomentary", true);
Content.getComponent("Btn_SETTINGS_1").setControlCallback(onSettingsBtn);

// ---------- JANELA: canto de arrastar ----------
// O standalone do HISE não deixa puxar a borda da janela. Este canto (embaixo à direita, criado
// por último para ficar por cima de tudo) faz o mesmo: arrastar muda o zoom, a janela acompanha
// e a proporção da interface fica sempre a mesma. Vai de 50% até o maior tamanho que cabe na tela.
// Duplo clique volta a 100% (ou ao maior da lista que caiba). O HISE guarda o zoom para a
// próxima vez que o programa abrir.
var KV_GRIP = 26;
var JanelaCanto = Content.addPanel("JanelaCanto", KV_UI_W - KV_GRIP, KV_UI_H - KV_GRIP);
JanelaCanto.setPosition(KV_UI_W - KV_GRIP, KV_UI_H - KV_GRIP, KV_GRIP, KV_GRIP);
JanelaCanto.set("allowCallbacks", "Clicks, Hover & Dragging");
JanelaCanto.set("saveInPreset", false);
JanelaCanto.set("tooltip", "Arraste para mudar o tamanho da janela (duplo clique: 100%)");
JanelaCanto.setMouseCursor("BottomRightCornerResizeCursor", Colours.white, [0, 0]);
JanelaCanto.data.ox = 0;
JanelaCanto.data.oy = 0;
JanelaCanto.data.hover = false;
JanelaCanto.setPaintRoutine(function(g)
{
	var w = this.getWidth();
	g.setColour(this.data.hover ? 0xEEFFFFFF : 0x99FFFFFF);
	// três riscos na diagonal, como o canto de redimensionar das janelas
	g.drawLine(w - 3, w - 7, w - 7, w - 3, 2.0);
	g.drawLine(w - 3, w - 13, w - 13, w - 3, 2.0);
	g.drawLine(w - 3, w - 19, w - 19, w - 3, 2.0);
});
// zoom que deixa o canto da interface embaixo do mouse; ax/ay em pontos da interface
function kvZoomDoMouse(ax, ay)
{
	var z = Settings.getZoomLevel();
	var zx = (ax + JanelaCanto.data.ox) * z / KV_UI_W;
	var zy = (ay + JanelaCanto.data.oy) * z / KV_UI_H;
	var nz = Math.abs(zx - z) > Math.abs(zy - z) ? zx : zy;
	nz = Math.round(nz * 32) / 32; // passos de 1/32 (cerca de 48 pontos de largura)
	return Math.max(KV_ZOOMS[0], Math.min(KV_ZOOM_FIT, nz));
}
function kvZoomPadrao()
{
	return KV_ZOOM_FIT >= 1.0 ? 1.0 : KV_ZOOM_MAX;
}
JanelaCanto.setMouseCallback(function(event)
{
	var px = KV_UI_W - KV_GRIP;
	var py = KV_UI_H - KV_GRIP;
	if (event.doubleClick)
	{
		Settings.setZoomLevel(kvZoomPadrao());
		return;
	}
	if (event.clicked)
	{
		// distância do mouse até o canto, para a janela não pular no primeiro movimento
		this.data.ox = KV_UI_W - (px + event.x);
		this.data.oy = KV_UI_H - (py + event.y);
		return;
	}
	if (isDefined(event.hover) && event.hover != this.data.hover && !event.drag)
	{
		this.data.hover = event.hover;
		this.repaint();
	}
	if (event.drag)
	{
		var nz = kvZoomDoMouse(px + event.x, py + event.y);
		if (Math.abs(nz - Settings.getZoomLevel()) > 0.001) Settings.setZoomLevel(nz);
	}
});

// fim da abertura: grava o estado uma vez
KV_BULK.on = false;
KVState.setValue(kvValues);
