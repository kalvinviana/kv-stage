// ============================================================================
// KV Stage – ligação do painel com o motor (módulo kv_engine = HardcodedMasterFX1).
//
// - Todos os valores do som ficam no vetor `kvValues` (o mesmo índice do motor) e são salvos
//   no preset pelo painel invisível "KVState". Os nomes, o piano de cada camada e as amostras ficam em "KVNames".
// - Visores: clique = próxima opção, botão direito = anterior, arrastar = valores contínuos,
//   duplo clique = valor padrão.
// - Coluna de efeitos: edita a cadeia da seção em foco (MASTER, PIANO, SYNTH, ORGAN).
// ============================================================================
include("KVParams.js");
// raiz do KV Stage: único lugar para trocar se a pasta não for C:\KV (no motor e no módulo do
// HISE vale a variável de ambiente KV_ROOT)
const var KV_ROOT = "C:/KV";

const var KV = Synth.getEffect("HardcodedMasterFX1");
// pedidos ao motor: o texto vai em kvnord\piano.txt e o parâmetro 0 muda (o motor lê o arquivo).
// Caminho puro = piano A; "PB|…" camada B; "EPn|…" gravação do piano elétrico n; "SLn|…" amostra
// Nord na camada n do synth; "SCAN|token|pasta" lê a pasta NORD (catálogo em kvnord\catalogo.json).
// Pedidos seguidos (um programa Nord abre piano, camada B e amostras de uma vez) saem em fila,
// um a cada 80 ms, para nenhum ser trocado no arquivo antes de o motor ler.
// Se o arquivo não gravar (antivírus ou outro programa segurando), o parâmetro não muda: senão o
// motor leria o pedido anterior de novo. O pedido fica na fila e é tentado de novo a cada 80 ms,
// por até 2 segundos.
const var KV_CMD = {n: 0, q: [], tentativas: 0};
const var KvCmdTimer = Engine.createTimerObject();
inline function kvSendNow(cmd)
{
	if (!FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/piano.txt").writeString(cmd)) return false;
	KV_CMD.n = (KV_CMD.n % 999) + 1;
	KV.setAttribute(0, KV_CMD.n);
	return true;
}
// durante IMPORTAR TUDO os programas só são montados e gravados: nada é aberto no motor
const var NORD_IMPORT = {on: false, i: 0, falhas: 0};
inline function kvSend(cmd)
{
	if (NORD_IMPORT.on) return;
	if (KV_CMD.q.length == 0 && !KvCmdTimer.isTimerRunning())
	{
		if (!kvSendNow(cmd)) { KV_CMD.q.push(cmd); KV_CMD.tentativas = 1; }
		KvCmdTimer.startTimer(80);
	}
	else KV_CMD.q.push(cmd);
}
KvCmdTimer.setTimerCallback(function()
{
	if (KV_CMD.q.length == 0) { this.stopTimer(); return; }
	if (kvSendNow(KV_CMD.q[0]) || KV_CMD.tentativas >= 25)
	{
		KV_CMD.q.removeElement(0);
		KV_CMD.tentativas = 0;
	}
	else KV_CMD.tentativas += 1;
});
const var KV_N = KVP_RANGE.length - KVP_OFFSET; // parâmetros do motor
const var kvValues = [];
const var KV_BULK = {on: true}; // true durante a abertura do script
reg i = 0;
reg k = 0;
for (i = 0; i < KV_N; i++) kvValues.push(KVP_RANGE[i + KVP_OFFSET][2]);

// ---------- JANELA: sempre cabe na tela ----------
// A interface tem 1540 x 1236. Ao abrir, se ela não couber na área livre da tela (sem a barra
// de tarefas), o zoom desce para o maior valor da lista que caiba, com espaço para a barra de
// título (X e minimizar). Um zoom menor escolhido no SETTINGS é mantido.
// Os valores da lista são frações exatas (múltiplos de 1/16) para o SETTINGS mostrar o zoom certo.
const var KV_UI_W = 1540;
const var KV_UI_H = 1236;
const var KV_ZOOMS = [0.5, 0.5625, 0.625, 0.6875, 0.75, 0.8125, 0.875, 1.0, 1.25, 1.5, 2.0];
inline function kvZoomQueCabe()
{
	local area = Content.getScreenBounds(false); // [x, y, largura, altura] sem a barra de tarefas
	local livreW = area[2] - 16;                 // bordas da janela
	local livreH = area[3] - 48;                 // barra de título e bordas
	local melhor = KV_ZOOMS[0];
	for (i = 0; i < KV_ZOOMS.length; i++)
	{
		if (KV_UI_W * KV_ZOOMS[i] <= livreW && KV_UI_H * KV_ZOOMS[i] <= livreH)
			melhor = KV_ZOOMS[i];
	}
	return melhor;
}
const var KV_ZOOM_MAX = kvZoomQueCabe();
// maior zoom livre que cabe (o canto de arrastar, no fim do script, vai até ele)
inline function kvZoomLivre()
{
	local area = Content.getScreenBounds(false);
	local z = Math.min((area[2] - 16) / KV_UI_W, (area[3] - 48) / KV_UI_H);
	return Math.max(KV_ZOOMS[0], Math.min(2.0, z));
}
const var KV_ZOOM_FIT = kvZoomLivre();
if (Settings.getZoomLevel() > KV_ZOOM_FIT + 0.001)
	Settings.setZoomLevel(KV_ZOOM_MAX);

// ---------- LETREIRO: as linhas das 4 telas, maiores e mais claras ----------
// Cada linha ocupa a largura toda da sua tela (medida na imagem de fundo), em branco e negrito.
// [x, y, largura, altura, tamanho da letra]. Texto comprido não é cortado: kvTela diminui a
// letra só daquela linha até caber (até 11), e volta ao tamanho normal quando o texto encurta.
const var KV_TELA = {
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
// marcas de alteração (*): o texto de cada linha fica guardado sem as marcas (KV_TELA_RAW) e as
// marcas da linha (MK_PRE, calculadas no bloco MARCAS DE ALTERAÇÃO) entram na frente do nome
const var KV_TELA_RAW = {};
const var MK_PRE = {};
inline function kvTela(id, txt)
{
	local l = Content.getComponent(id);
	local t = KV_TELA[id];
	local s = t[4];
	local maxW = t[2] - 12; // bordas internas da linha
	local raw = "" + txt;
	KV_TELA_RAW[id] = raw;
	local pre = MK_PRE[id];
	if (isDefined(pre) && pre != "") raw = raw.indexOf("<  ") == 0 ? "<  " + pre + raw.substring(3, raw.length) : pre + raw;
	// as setas ficam a um espaço do nome ("< Nome >"), sobra mais lugar para a letra grande
	local tx = raw.replace("<  ", "< ").replace("  >", " >");
	// 5% de folga para o negrito
	while (s > 11 && Engine.getStringWidth(tx, l.get("fontName"), s, 0) * 1.05 > maxW) s -= 1;
	if (l.get("fontSize") != s) l.set("fontSize", s);
	l.set("text", tx);
}
inline function kvTelaEstilo(id)
{
	local l = Content.getComponent(id);
	local t = KV_TELA[id];
	l.setPosition(t[0], t[1], t[2], t[3]);
	l.set("fontStyle", "Bold");
	l.set("textColour", 0xFFFFFFFF);
	kvTela(id, l.get("text"));
}
const var KV_TELA_IDS = ["Screen_1_L1", "Screen_1_L2", "Screen_1_L3", "Screen_1_L4", "Screen_1_L5", "Screen_1_L6",
	"Screen_2_L1", "Screen_2_L2", "Screen_2_L3", "Screen_3_L1", "Screen_3_L2", "Screen_3_L3", "Screen_3_L4",
	"Screen_4_L1", "Screen_4_L2", "Screen_4_L3"];
for (i = 0; i < KV_TELA_IDS.length; i++) kvTelaEstilo(KV_TELA_IDS[i]);

// o sampler antigo e seus efeitos não são mais usados (o motor toca o piano)
Synth.getChildSynth("Sampler1").setBypassed(true);

// ---------- estado salvo no preset ----------
const var KVState = Content.addPanel("KVState", 0, 0);
KVState.setPosition(0, 0, 1, 1);
KVState.set("visible", false);
KVState.set("saveInPreset", true);
// (um painel só guarda no preset números, listas e objetos: um texto solto volta como 0. Por isso o
// caminho do piano da camada A vai dentro do objeto do KVNames, em NAMES.pnoAPath)

// ---------- CAMADAS: o painel do synth e do órgão edita a camada escolhida no SELECT ----------
// (os parâmetros da camada A são os principais; B e C têm o prefixo SynB / SynC / OrgB)
const var LAYER = {pno: 0, syn: 0, org: 0};
const var SYN_LAYER_P = {};
for (n in ["OscMode", "Waveform", "Wavetable", "OscCtrl", "Pitch", "OscEnvAmount", "FilterOn", "FilterType", "Cutoff",
	"Resonance", "FilterEnv", "Attack", "Decay", "Sustain", "Release", "VoiceMode", "Glide", "Unison", "LfoShape",
	"LfoRate", "LfoAmount", "LfoDest", "VibMode", "VibRate", "VibDepth", "ArpMode", "ArpRange", "ArpRate", "Analog",
	"FmPatch", "FmBright", "FmGrain", "FmAlgorithm",
	// o que os synths clássicos têm (bloco novo do motor, um por camada)
	"UniDetune", "FEnvOn", "FEnvAttack", "FEnvDecay", "FEnvSustain", "FEnvRelease", "FEnvInvertOn", "KeyTrack",
	"VelAmp", "VelFilter", "EnvOscCtrl", "Osc2Level", "Osc2Waveform", "Osc2Pitch", "Osc2Detune", "SubLevel", "NoiseLevel",
	"RingDepth", "RingSpeed", "RingEnv", "HpCutoff", "HpRes", "GlideMode", "NotePrioMode", "Accent", "FilterDrive",
	"FineTune",
	// arpejo no TEMPO e MORPH (roda, aftertouch e pedal movendo vários ajustes)
	"ArpSyncMode", "MorphWheelCutoff", "MorphWheelRes", "MorphWheelCtrl", "MorphWheelFEnv", "MorphWheelLfo", "MorphWheelVol",
	"MorphAtCutoff", "MorphAtRes", "MorphAtCtrl", "MorphAtFEnv", "MorphAtLfo", "MorphAtVol",
	"MorphPedalCutoff", "MorphPedalRes", "MorphPedalCtrl", "MorphPedalFEnv", "MorphPedalLfo", "MorphPedalVol"]) SYN_LAYER_P[n] = 1;
// RITMO e PASSOS do arpejo e o desenho do editor (desde a 0.33.0), também um por camada
if (isDefined(KVP["ArpStepNotes1"]))
{
	for (n in ["ArpPattern", "ArpPatternLength", "ArpZigzag", "ArpGateHard", "ArpPolyDir"]) SYN_LAYER_P[n] = 1;
	// desde a 0.34.0 (ARP_MAIS_PARAMS do motor); o ArpGroup vale para as quatro camadas juntas
	for (n in ["ArpSwing", "ArpLength", "ArpChance", "ArpHuman", "ArpKeyVel", "ArpShift", "ArpShiftTimes", "ArpOffset", "ArpRepeats", "ArpTrigger", "ArpPlayDir", "ArpStart",
		"ArpSlot", "ArpLaunch", "ArpSlideTime", "ArpStrum", "ArpRepeatFade", "ArpScale", "ArpRoot", "ArpVary", "ArpChord", "ArpChordInv", "ArpHoldAdd", "ArpHoldOff", "ArpWrap", "ArpBright",
		"ArpLenVol", "ArpLenDur", "ArpLenPitch", "ArpLenRep", "ArpLenChance", "ArpLenPan", "ArpLenBright", "ArpLenDelay"]) SYN_LAYER_P[n] = 1;
	for (k = 1; k <= 16; k++)
		for (n in ["ArpStepNotes", "ArpStepShape", "ArpStepExtra"]) { SYN_LAYER_P[n + k] = 1; SYN_LAYER_P[n + (k + 16)] = 1; }
}
// FIDELIDADE MOOG (desde a 0.57.0): 3º oscilador, inclinação da escada e OVERLOAD, um por camada
if (isDefined(KVP["Osc3Level"]))
	for (n in ["Osc3Level", "Osc3Waveform", "Osc3Pitch", "Osc3Detune", "LadderSlopeMode", "FilterOverload"]) SYN_LAYER_P[n] = 1;
// VCO SUB (estilo SH-101): volume da serra e do pulso e o envelope disparado pelo LFO, um por camada
if (isDefined(KVP["VcoSawLevel"]))
	for (n in ["VcoSawLevel", "VcoPulseLevel", "EnvLfoTrigOn"]) SYN_LAYER_P[n] = 1;
const var ORG_LAYER_P = {};
for (n in ["OrganModel", "Drawbar1", "Drawbar2", "Drawbar3", "Drawbar4", "Drawbar5", "Drawbar6", "Drawbar7", "Drawbar8",
	"Drawbar9", "PercOn", "PercThird", "PercFast", "PercSoft", "VibOn", "VibType", "OrganClick"]) ORG_LAYER_P[n] = 1;
inline function layerName(name)
{
	if (LAYER.syn > 0 && isDefined(SYN_LAYER_P[name])) return ["", "SynB", "SynC", "SynD"][LAYER.syn] + name;
	if (LAYER.org > 0 && isDefined(ORG_LAYER_P[name])) return "OrgB" + name;
	return name;
}

inline function kvSet(name0, v)
{
	local name = layerName(name0);
	local i = KVP[name];
	if (!isDefined(i)) { Console.print("KV: parâmetro desconhecido " + name); return; }
	local r = KVP_RANGE[i];
	local x = Math.range(v, r[0], r[1]);
	kvValues[i - KVP_OFFSET] = x;
	KV.setAttribute(i, x);
	// guardar o estado (410 valores) a cada ajuste deixava a abertura lenta: durante a abertura e
	// nas trocas em bloco ele é gravado uma vez só, no fim
	if (!KV_BULK.on) KVState.setValue(kvValues);
}

inline function kvGet(name)
{
	local v = kvValues[KVP[layerName(name)] - KVP_OFFSET];
	// arpejo das camadas B, C e D sem escolha própria (RITMO -1, PASSOS 0): vale o da camada A
	if (LAYER.syn > 0 && ((v < 0 && name == "ArpPattern") || (v == 0 && name == "ArpPatternLength"))) return kvValues[KVP[name] - KVP_OFFSET];
	return v;
}

// ---------- IR por motor (memória da última escolha; o resto fica junto do EDITAR) ----------
// motor de cada modelo (PianoModel / OrganModel): chave da memória de IR
const var PIANO_ENGINE = ["piano", "rhodes", "suitcase", "wurli", "clav", "cp70", "cp80", "pianet", "cauda", "armario", "rmi", "cp30", "ep30"];
const var ORGAN_ENGINE = ["b3", "vox", "farfisa", "tubos", "tubos"];
const var IR_MEM_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/ir-por-motor.json");
reg irMem = {};
if (isDefined(IR_MEM_FILE) && IR_MEM_FILE.isFile())
{
	irMem = IR_MEM_FILE.loadAsObject();
	if (!isDefined(irMem)) irMem = {};
}
// motor de uma seção ("Piano", "Organ", "Synth")
inline function engineOf(sec)
{
	if (sec == "Piano") return PIANO_ENGINE[Math.range(Math.round(kvGet("PianoModel")), 0, 12)];
	if (sec == "Organ") return ORGAN_ENGINE[Math.range(Math.round(kvGet("OrganModel")), 0, 4)];
	return "synth";
}
// o motor da seção mudou no painel: volta a última escolha dele (corpo só no piano e no CP)
inline function irRecall(sec)
{
	local eng = engineOf(sec);
	local m = irMem[eng];
	if (isDefined(m) && isDefined(m.cab)) kvSet(sec + "RigCabIR", m.cab);
	if (sec == "Organ" && isDefined(m) && isDefined(m.les)) kvSet("LeslieIR", m.les);
	if (sec == "Piano")
	{
		local hasBody = eng == "piano" || eng == "cp70" || eng == "cp80";
		if (!hasBody) kvSet("PianoBodyIR", 0);
		else if (isDefined(m) && isDefined(m.body)) kvSet("PianoBodyIR", m.body);
	}
}

// ---------- formatos ----------
// com 0 casas o HISE escreve o número inteiro (33.8544): arredonda antes
inline function fmtNum(v, d) { return Engine.doubleToString(d == 0 ? Math.round(v) : v, d); }
inline function fmtHz(v) { return v >= 1000 ? fmtNum(v / 1000, v >= 10000 ? 0 : 1) + " kHz" : fmtNum(v, 0) + " Hz"; }
inline function fmtTime(v) { return v < 1 ? fmtNum(v * 1000, 0) + " ms" : fmtNum(v, 1) + " s"; }
inline function fmtTen(v) { return fmtNum(v * 10, 1); }

// ---------- seção / cadeias de efeitos ----------
const var FX_CHAIN = ["Master", "Piano", "Synth", "Organ"]; // ordem dos botões de foco
reg focus = 1;
// LAYER SLCT: 0 = TODAS (uma cadeia para a seção), 1.. = a camada A, B, C, D (cada uma com a sua)
const var FX_SEL = [0, 0, 0, 0];
const var FX_LAYER_CHAIN = [[], ["Piano", "PianoB"], ["Synth", "SynthB", "SynthC", "SynthD"], ["Organ", "OrganB"]];
inline function fxKey(k)
{
	if (focus == 0 || FX_SEL[focus] == 0) return FX_CHAIN[focus] + k;
	return FX_LAYER_CHAIN[focus][FX_SEL[focus] - 1] + k;
}

// ---------- visores ----------
// e: p = parâmetro (ou função de efeito com fx=true), list = opções, ou min/max/curve/fmt
const var LISTS = {
	osc: ["ANALOG", "WAVETBL", "FM 2OP", "FM-X 8OP", "PHASE DIST", "ADITIVO", "GRANULAR", "FISICO", "FM 4OP", "RING/AM",
		"DCO", "PPG WAVE", "VETOR", "LA", "iPD", "ENSEMBLE", "FORMANTES", "BANCO FILT", "ACOPLADOS", "RUIDO", "RESSINTESE", "VCO SUB", "VPM"],
	// motores dos clássicos: o seletor de forma de onda escolhe a variação
	sub10: ["Serra+Sub", "Pulso+Sub", "Serra+Pulso", "Tudo", "Sub"],
	sub11: ["Fixo", "Env sobe", "Env desce", "Env leve", "Suave"],
	sub12: ["X/Env", "Circulo", "Diagonal", "Fixo", "Aleatorio"],
	sub13: ["Sopro", "Martelo", "Dedilhado", "Metal", "Sino"],
	sub14: ["Fase", "Anel", "Fase+Anel", "Externo", "Mistura"],
	sub15: ["Violino", "Viola", "Cello", "Contrabx", "Metais"],
	// modos novos: o seletor de forma escolhe a excitação / o tipo; a tabela, a variação
	sub16: ["Serra", "Glotal", "Sopro", "Sussurro", "Coro"],
	sub17: ["Harmonico", "Metal", "Vidro", "Sino", "Aleatorio"],
	sub18: ["Seno", "Triang.", "Seno+2", "Saturado", "Dobrado"],
	sub19: ["Branco", "Rosa", "Marrom", "Azul", "Afinado"],
	sub20: ["32 parc", "16 parc", "8 parc", "Harmon", "Congel"],
	// VCO SUB (estilo SH-101): a forma escolhe o sub, 1 ou 2 oitavas abaixo (os dois últimos são a mais do KV)
	sub21: ["-1 OIT", "-2 OIT", "-2 PULSO", "-1 E -2", "-1 E PULSO"],
	// VPM (MOD-7): a forma escolhe o modelador; a tabela, a razão (t % 8) e a onda do modulador (t / 8)
	sub22: ["Seno", "Cheby", "Dobra", "Corte", "Anel"],
	vpmRazao: ["x1", "x2", "x3", "x0.5", "x4", "x1.5", "x3.5", "x7"],
	vpmOnda: ["SEN", "TRI", "SER", "QUA"],
	// sons do banco de fábrica da RESSÍNTESE (src/ressintese_data.bin, mesma ordem)
	rsSons: ["GRAND", "CP-80", "WURLI", "PIANET"],
	sub8: ["1:1:1:1", "1:2:3:4", "Sino", "Sub", "Metal"],
	sub9: ["Ring", "AM", "Ring serra", "Metal", "Sino"],
	// o que o seletor de forma de onda escolhe em cada motor
	sub4: ["Serra", "Quadrada", "Pulso", "Seno duplo", "Resson."],
	sub5: ["Todos", "Impares", "Orgao", "Sino", "Coral"],
	sub6: ["Vozes", "Vidro", "Cordas", "Ar", "Arquivo"],
	sub7: ["Corda", "Arco", "Flauta", "Metal", "Marimba"],
	sub2: ["1:1", "1:2", "1:3", "1:0.5", "Sino"],
	wave: ["Saw", "SuperSaw", "Pulse", "Triangle", "Sine", "ESaw", "ESquare"],
	voice: ["POLY", "MONO", "LEGATO", "DUO"],
	unison: ["OFF", "1", "2", "3"],
	lfoShape: ["triangle", "saw up", "square", "S&H", "saw down"],
	lfoDest: ["CUTOFF", "PITCH", "OSC CTRL", "OFF"],
	filter: ["LP12", "LP24", "LADDER", "BP", "HP", "SEM 12", "IR3109", "MS-20", "CS-80", "SSM", "CEM", "DIODO", "ARP", "DIGITAL"],
	vibSel: ["none", "ON", "DELAY", "WHEEL", "A.TOUCH", "PEDAL"],
	arpMode: ["Arp", "Poly", "Gate"],
	arpDir: ["UP", "DOWN", "UP/DN", "RND", "UP/DN +", "DN/UP", "DN/UP +", "TOCADA", "FORA", "DENTRO", "RND 1x", "PASSEIA", "2x", "4x"],
	model: ["B3", "VOX", "FARFISA", "PIPE 1", "PIPE 2"],
	percVol: ["Normal", "Soft"],
	percDecay: ["Slow", "Fast"],
	percHarm: ["Second", "Third"],
	vibType: ["V1", "V2", "V3", "C1", "C2", "C3"],
	mod1: ["TREM", "PAN", "RING", "WAH", "A-WAH", "PUMP", "SUITCASE"],
	mod2: ["CHORUS", "FLANGER", "PHASER", "VIBE", "SPIN", "ENSEMBLE", "DETUNE"],
	amp: ["SMALL", "JC", "TWIN", "ROTARY", "LP FILT", "HP FILT", "PEDAL OD"],
	comp: ["SLOW", "FAST"],
	onoff: ["OFF", "ON"],
	arpPattern: ["– –", "ACENTO", "CONTRA", "GALOPE", "TRESILLO", "CLAVE", "OITAVAS", "SALTO", "PULSO", "DESENHO"],
	delay: ["NORMAL", "PING"],
	reverb: ["BOOTH", "ROOM", "STAGE", "SPRING", "HALL", "CATHEDRL"],
	touch: ["LIGHT", "MEDIUM", "HEAVY"],
	timbre: ["SOFT", "MID", "BRIGHT", "DYNO 1", "DYNO 2"],
	level3: ["OFF", "1", "2", "3"],
	acoustics: ["OFF", "STR RES", "SOFT REL", "STR+SOFT", "PEDAL", "STR+PED", "SOFT+PED", "TUDO"]
};

const var DISP = {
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
const var SPECIAL = {
	"Disp_33": "wave",     // forma de onda / número da wavetable
	"Disp_25": "vibSel",   // seletor do vibrato (none = desligado)
	"Disp_19": "arpMode",  // Arp / Poly / Gate
	"Disp_22": "arpDir",   // direção do arpejo
	"Disp_10": "acoustics", // STR RES / SOFT REL / ruído do PEDAL
	"Disp_58": "reverb",    // 6 reverbs + os IRs da pasta (kvnord\\irs.txt)
	"Disp_51": "layerSel"   // LAYER SLCT: TODAS ou a camada que tem o efeito em edição
};
// página do envelope de amplitude (botão AMP ENV): os 4 visores do filtro mostram A, D, S, R
const var ENV_PAGE = {
	"Disp_37": {p: "Attack", curve: 3, fmt: "time", tag: "A "},
	"Disp_38": {p: "Decay", curve: 3, fmt: "time", tag: "D "},
	"Disp_39": {p: "Sustain", curve: 1, fmt: "pct", tag: "S "},
	"Disp_40": {p: "Release", curve: 3, fmt: "time", tag: "R "}
};
// no modo FM-X: OSC CTRL = brilho (nível dos moduladores), ENV AMT = grão de 12 bits do DX7
const var FM_PAGE = {
	"Disp_35": {p: "FmBright", curve: 1, fmt: "bright"},
	"Disp_36": {p: "FmGrain", curve: 1, fmt: "grain"}
};
reg envPage = false;
reg vibSel = 0;
reg arpOn = false;
reg arpMode = 0;
reg arpDir = 0;

inline function fmMode() { return kvGet("OscMode") == 3; }

// ---------- FM: bancos .syx do DX7 em C:\KV\Biblioteca\DX7 ----------
const var FM_NAMES = [];
inline function showFmName()
{
	if (fmMode())
	{
		local k = Math.round(kvGet("FmPatch"));
		kvTela("Screen_3_L2", "<  " + (k < FM_NAMES.length ? FM_NAMES[k] : "Voz " + fmtNum(k + 1, 0)) + "  >");
	}
	else kvTela("Screen_3_L2", "<  " + LISTS.osc[Math.round(kvGet("OscMode"))] + "  >");
}

// linhas de um arquivo de texto (vazio ou sem arquivo = lista vazia; não trava a abertura)
inline function fileLines(f)
{
	local out = [];
	if (!isDefined(f) || !f.isFile()) return out;
	local txt = f.loadAsString();
	if (!isDefined(txt) || txt.length == 0) return out;
	local parts = txt.split("\n");
	if (!Array.isArray(parts)) parts = [txt];
	for (p in parts)
	{
		local t = p.replace("\r", "").trim();
		if (t != "") out.push(t);
	}
	return out;
}

// ---------- wavetables do usuário (C:\KV\Biblioteca\Wavetables): nomes em kvnord\wavetables.txt ----------
const var WT_NAMES = [];
inline function loadWtNames()
{
	local f = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/wavetables.txt");
	WT_NAMES.clear();
	for (t in fileLines(f)) WT_NAMES.push(t);
}
// VPM: o nome da variação (razão e onda do modulador), 32 no total
inline function vpmVar(t)
{
	return LISTS.vpmRazao[t % 8] + " " + LISTS.vpmOnda[Math.floor(t / 8) % 4];
}
inline function wavetableName(i)
{
	if (i < 64) return "Table " + fmtNum(i + 1, 0);
	return i - 64 < WT_NAMES.length ? WT_NAMES[i - 64].substring(0, 12) : "User " + fmtNum(i - 63, 0);
}

// ---------- IRs do reverb: nomes gravados pelo motor em C:\KV\KVStage\kvnord\irs.txt ----------
const var IR_NAMES = [];
inline function loadIrNames()
{
	local f = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/irs.txt");
	IR_NAMES.clear();
	for (t in fileLines(f)) IR_NAMES.push(t);
}
// posição na lista do visor: 0..5 reverbs do KV, 6.. = IR 1..
inline function reverbIndex()
{
	local ir = Math.round(kvGet(fxKey("ReverbIR")));
	return ir > 0 ? 5 + ir : Math.round(kvGet(fxKey("ReverbType")));
}
inline function acousticsIndex()
{
	return (kvGet("PianoStrRes") > 0.5 ? 1 : 0) + (kvGet("PianoSoftRel") > 0.5 ? 2 : 0) + (kvGet("PianoPedalNoise") > 0.01 ? 4 : 0);
}

inline function entryOf(id)
{
	if (envPage && isDefined(ENV_PAGE[id])) return ENV_PAGE[id];
	if (fmMode() && isDefined(FM_PAGE[id])) return FM_PAGE[id];
	return DISP[id];
}

inline function paramOf(e) { return isDefined(e.fx) ? fxKey(e.fx) : e.p; }

inline function formatValue(e, v)
{
	local s = "";
	if (isDefined(e.list) && e.list != "") s = LISTS[e.list][Math.round(v)];
	else if (e.fmt == "time") s = fmtTime(v);
	else if (e.fmt == "hz") s = fmtHz(v);
	else if (e.fmt == "hz1") s = fmtNum(v, 1) + " Hz";
	else if (e.fmt == "bpm") s = fmtNum(v, 0) + " bpm";
	else if (e.fmt == "oct") s = fmtNum(v, Math.abs(v - Math.round(v)) < 0.02 ? 0 : 1) + " oct";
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
	else if (e.fmt == "cent") s = (v > 0 ? "+" : "") + fmtNum(v, 0) + " c";
	else if (e.fmt == "spct") s = (v > 0 ? "+" : "") + fmtNum(v * 100, 0) + " %";
	else s = fmtNum(v, 2);
	if (isDefined(e.tag)) s = e.tag + s;
	return s;
}

inline function showDisp(id)
{
	local c = Content.getComponent(id);
	if (isDefined(SPECIAL[id]))
	{
		local t = SPECIAL[id];
		if (t == "wave")
		{
			if (fmMode()) { c.set("text", "Voz " + fmtNum(kvGet("FmPatch") + 1, 0)); showFmName(); }
			else
			{
				local om = Math.round(kvGet("OscMode"));
				local wv = Math.round(kvGet("Waveform"));
				// ESAW/ESQUARE (5, 6) só existem no ANALOG; nos outros modos valem como a última
				if (om != 0 && wv > 4) wv = 4;
				if (om == 1) c.set("text", wavetableName(Math.round(kvGet("Wavetable"))));
				else if (om == 8) c.set("text", LISTS.sub8[wv] + " A" + fmtNum(Math.round(kvGet("Wavetable")) % 8 + 1, 0) + "W" + fmtNum(Math.floor(Math.round(kvGet("Wavetable")) / 8) % 8 + 1, 0));
				else if (om == 0) c.set("text", LISTS.wave[wv]);
				else if (om == 11 || om == 12) c.set("text", LISTS["sub" + om][wv] + " " + fmtNum(Math.round(kvGet("Wavetable")) % 64 + 1, 0));
				else if (om == 14) c.set("text", LISTS.sub14[wv] + " R" + fmtNum(Math.round(kvGet("Wavetable")) % 8 + 1, 0));
				else if (om >= 16 && om <= 18) c.set("text", LISTS["sub" + om][wv] + " " + fmtNum(Math.round(kvGet("Wavetable")) % 8 + 1, 0));
				else if (om == 20) c.set("text", LISTS.rsSons[Math.round(kvGet("Wavetable")) % LISTS.rsSons.length] + " " + LISTS.sub20[wv]);
				else if (om == 22) c.set("text", LISTS.sub22[wv] + " " + vpmVar(Math.round(kvGet("Wavetable")) % 32));
				else c.set("text", LISTS["sub" + om][wv]);
			}
		}
		else if (t == "vibSel") c.set("text", LISTS.vibSel[vibSel]);
		else if (t == "arpMode") c.set("text", LISTS.arpMode[arpMode]);
		else if (t == "acoustics") c.set("text", LISTS.acoustics[acousticsIndex()]);
		else if (t == "layerSel") c.set("text", focus == 0 ? "MASTER" : (FX_SEL[focus] == 0 ? "TODAS" : LAYER_ABC[FX_SEL[focus] - 1]));
		else if (t == "reverb")
		{
			local ri = reverbIndex();
			if (ri < 6) c.set("text", LISTS.reverb[ri]);
			else c.set("text", ri - 6 < IR_NAMES.length ? IR_NAMES[ri - 6].substring(0, 10) : "IR " + fmtNum(ri - 5, 0));
		}
		else c.set("text", LISTS.arpDir[arpDir]);
		return;
	}
	local e = entryOf(id);
	c.set("text", formatValue(e, kvGet(paramOf(e))));
}

inline function refreshDisplays()
{
	for (id in DISP) showDisp(id);
	for (id in SPECIAL) showDisp(id);
}

// arpejo: Off / Up / Down / UpDown / Random / Poly / Gate
inline function applyArp()
{
	local m = 0;
	if (arpOn)
	{
		if (arpMode == 1) m = 5;
		else if (arpMode == 2) m = 6;
		else m = arpDir < 4 ? 1 + arpDir : 3 + arpDir;
	}
	kvSet("ArpMode", m);
}

inline function applyVib()
{
	kvSet("VibMode", Content.getComponent("Btn_19").getValue() > 0.5 ? Math.max(1, vibSel) : 0);
}

// passo de lista: dir = +1 ou -1
inline function stepDisp(id, dir)
{
	if (isDefined(SPECIAL[id]))
	{
		local t = SPECIAL[id];
		if (t == "wave")
		{
			if (fmMode()) kvSet("FmPatch", (kvGet("FmPatch") + dir + FM_NAMES.length) % Math.max(1, FM_NAMES.length));
			else if (kvGet("OscMode") == 8)
			{
				// FM 4 op: razões (5) x algoritmos (8) x formas de onda (8)
				local cc = Math.round(kvGet("Waveform")) * 64 + (Math.round(kvGet("Wavetable")) % 64);
				cc = (cc + dir + 320) % 320;
				kvSet("Waveform", Math.floor(cc / 64));
				kvSet("Wavetable", cc % 64);
			}
			else if (kvGet("OscMode") == 11 || kvGet("OscMode") == 12 || kvGet("OscMode") == 14 || kvGet("OscMode") == 20 || kvGet("OscMode") == 22)
			{
				// PPG / VETOR: variação (5) x tabela (64); iPD: variação (5) x razões (8);
				// RESSÍNTESE: parciais (5) x som (4); VPM: modelador (5) x razão e onda (32)
				local nt = kvGet("OscMode") == 14 ? 8 : (kvGet("OscMode") == 20 ? LISTS.rsSons.length : (kvGet("OscMode") == 22 ? 32 : 64));
				local cc = Math.round(kvGet("Waveform")) * nt + (Math.round(kvGet("Wavetable")) % nt);
				cc = (cc + dir + 5 * nt) % (5 * nt);
				kvSet("Waveform", Math.floor(cc / nt));
				kvSet("Wavetable", cc % nt);
			}
			else if (kvGet("OscMode") == 1)
			{
				if (WT_NAMES.length == 0) loadWtNames();
				// o motor tem no máximo 64 do usuário (0-127): um wavetables.txt maior não passa disso
				local nt = Math.min(64 + WT_NAMES.length, 128);
				kvSet("Wavetable", (kvGet("Wavetable") + dir + nt) % nt);
			}
			else
			{
				// ANALOG: 7 formas (com as MISC ESAW e ESQUARE); os outros modos, 5 variações
				local nw = kvGet("OscMode") == 0 ? 7 : 5;
				kvSet("Waveform", (Math.min(Math.round(kvGet("Waveform")), nw - 1) + dir + nw) % nw);
			}
		}
		else if (t == "vibSel") { vibSel = (vibSel + dir + 6) % 6; applyVib(); }
		else if (t == "arpMode") { arpMode = (arpMode + dir + 3) % 3; applyArp(); }
		else if (t == "acoustics")
		{
			local a = (acousticsIndex() + dir + 8) % 8;
			kvSet("PianoStrRes", a % 2);
			kvSet("PianoSoftRel", (a % 4) >= 2 ? 1 : 0);
			kvSet("PianoPedalNoise", a >= 4 ? 0.5 : 0);
		}
		else if (t == "layerSel")
		{
			// TODAS -> A -> B (-> C -> D no synth) -> TODAS; o master tem uma cadeia só
			if (focus > 0)
			{
				local nsel = FX_LAYER_CHAIN[focus].length + 1;
				FX_SEL[focus] = (FX_SEL[focus] + dir + nsel) % nsel;
				kvSet(FX_CHAIN[focus] + "FxLayers", FX_SEL[focus] > 0 ? 1 : 0);
				refreshFx();
			}
		}
		else if (t == "reverb")
		{
			if (IR_NAMES.length == 0) loadIrNames();
			local n = 6 + IR_NAMES.length;
			local ri = (reverbIndex() + dir + n) % n;
			if (ri < 6) { kvSet(fxKey("ReverbType"), ri); kvSet(fxKey("ReverbIR"), 0); }
			else { kvSet(fxKey("ReverbType"), 4); kvSet(fxKey("ReverbIR"), ri - 5); }
		}
		else { arpDir = (arpDir + dir + LISTS.arpDir.length) % LISTS.arpDir.length; applyArp(); }
		showDisp(id);
		return;
	}
	local e = entryOf(id);
	local name = paramOf(e);
	local r = KVP_RANGE[KVP[name]];
	local n = r[1] - r[0] + 1;
	if (isDefined(e.list))
		kvSet(name, r[0] + ((kvGet(name) - r[0] + dir + n) % n));
	if (name == "OrganModel" && LAYER.org == 0) irRecall("Organ");
	showDisp(id);
	if (id == "Disp_44") updateScreens();
	if (id == "Disp_15") { showDisp("Disp_33"); showDisp("Disp_35"); showDisp("Disp_36"); showFmName(); }
}

// posição 0..1 <-> valor, com curva: 0 = logarítmica (Hz), 1 = linear, k = potência k
inline function toNorm(e, v, r)
{
	if (e.curve == 0) return Math.log(v / r[0]) / Math.log(r[1] / r[0]);
	local x = (v - r[0]) / (r[1] - r[0]);
	return e.curve == 1 ? x : Math.pow(x, 1.0 / e.curve);
}
inline function fromNorm(e, xr, r)
{
	// o HISE não deixa mudar um parâmetro de inline function ("Cannot assign to this expression"), por isso a cópia local
	local x = Math.range(xr, 0, 1);
	if (e.curve == 0) return r[0] * Math.pow(r[1] / r[0], x);
	return r[0] + (r[1] - r[0]) * (e.curve == 1 ? x : Math.pow(x, e.curve));
}

const var dragStart = {};

function onDispMouse(event)
{
	var id = this.get("id").replace("_edit", "");
	if (event.doubleClick)
	{
		if (!isDefined(SPECIAL[id]))
		{
			var e = entryOf(id);
			// nas listas, dois cliques rápidos são dois passos (o HISE manda os dois cliques antes deste)
			if (isDefined(e.list)) return;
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

inline function makeEditor(id)
{
	local d = Content.getComponent(id);
	local p = Content.addPanel(id + "_edit", d.get("x"), d.get("y"));
	p.setPosition(d.get("x"), d.get("y"), d.get("width"), d.get("height"));
	p.set("allowCallbacks", "Clicks, Hover & Dragging");
	p.set("saveInPreset", false);
	p.set("bgColour", 0x00000000);
	p.set("itemColour", 0x00000000);
	p.set("itemColour2", 0x00000000);
	p.set("borderSize", 0);
	p.setMouseCallback(onDispMouse);
}
for (id in DISP) makeEditor(id);
for (id in SPECIAL) makeEditor(id);

// ---------- controles do painel ----------
const var SECTION = {
	"Piano": {on: "Piano_OnOff", layer: "Btn_ON_OFF_1", fader: "Fader_1", pan: "Piano_Pan", oct: "Disp_6", down: "Btn_OctDown_1", up: "Btn_OctUp_1"},
	"Synth": {on: "Synth_OnOff", layer: "Btn_ON_OFF_3", fader: "Fader_3", pan: "Synth_Pan", oct: "Disp_14", down: "Btn_OctDown_2", up: "Btn_OctUp_2"},
	"Organ": {on: "Organ_OnOff", layer: "Btn_ON_OFF_6", fader: "Fader_6", pan: "Organ_Pan", oct: "Disp_43", down: "Btn_OctDown_3", up: "Btn_OctUp_3"}
};

// ON/OFF da seção liga a seção; os ON/OFF de baixo de cada fader ligam as camadas
inline function applySection(s)
{
	kvSet(s + "On", Content.getComponent(SECTION[s].on).getValue() > 0.5 ? 1 : 0);
}
// camadas de cada seção: fader, ON/OFF e SELECT (LED verde)
const var LAYERS = {
	"Piano": [{f: "Fader_1", on: "Btn_ON_OFF_1", sel: "Btn_SELECT_1"}, {f: "Fader_2", on: "Btn_ON_OFF_2", sel: "Btn_SELECT_2"}],
	"Synth": [{f: "Fader_3", on: "Btn_ON_OFF_3", sel: "Btn_SELECT_3"}, {f: "Fader_4", on: "Btn_ON_OFF_4", sel: "Btn_SELECT_4"}, {f: "Fader_5", on: "Btn_ON_OFF_5", sel: "Btn_SELECT_5"},
		{f: "Fader_8", on: "Btn_ON_OFF_8", sel: "Btn_SELECT_8"}],
	"Organ": [{f: "Fader_6", on: "Btn_ON_OFF_6", sel: "Btn_SELECT_6"}, {f: "Fader_7", on: "Btn_ON_OFF_7", sel: "Btn_SELECT_7"}]
};
const var LAYER_ABC = ["A", "B", "C", "D"];
// 4ª camada do synth: coluna própria SYN D (Fader_8, Btn_ON_OFF_8, Btn_SELECT_8), como no PC desde 15/12
const var HOOK = {}; // funções definidas mais adiante (piano)

// ---------- setas < > das telas: clique na metade esquerda volta um, na direita avança um ----------
// (botão direito também volta). As áreas de clique ficam por cima das linhas das telas e são
// criadas aqui, antes das páginas EDITAR e SETTINGS, para ficarem por baixo delas.
// O que cada linha troca fica em ARROW, preenchido mais adiante (timbres, bibliotecas, programas).
const var ARROW = {};
inline function makeArrowZone(id)
{
	local d = Content.getComponent(id);
	local p = Content.addPanel(id + "_arrows", d.get("x"), d.get("y"));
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
		// meio da frase: abre a lista daquela linha dentro da tela (TL, mais adiante)
		var w = this.getWidth();
		if (!event.rightClick && event.x > w * 0.3 && event.x < w * 0.7 && isDefined(TL.open))
		{
			TL.open(this.data.line);
			return;
		}
		var dir = (event.rightClick || event.x < w / 2) ? -1 : 1;
		if (isDefined(ARROW[this.data.line])) ARROW[this.data.line](dir);
	});
}
for (id in ["Screen_1_L1", "Screen_1_L2", "Screen_2_L1", "Screen_2_L2", "Screen_3_L1", "Screen_3_L2", "Screen_3_L3",
	"Screen_4_L1", "Screen_4_L2"]) makeArrowZone(id);

// ---------- LISTA dentro da tela (como no OD Stage) ----------
// Clicar no meio de uma frase abre, por cima da própria tela, a lista daquele nível: bancos e
// programas na tela principal, bibliotecas e pianos, grupos e sons do synth e do órgão, motores e
// modelos. As pontas da frase continuam sendo as setas < >. O resto (níveis, busca, favoritos)
// fica no bloco LISTAS NAS TELAS, mais adiante; aqui só as áreas, para ficarem por cima das setas
// e por baixo das páginas EDITAR e SETTINGS.
const var TL = {};
// área preta de cada tela (medida na imagem de fundo): [x, y, largura, altura]
const var TL_RECT = [[172, 20, 326, 184], [756, 74, 238, 112], [270, 420, 272, 142], [190, 794, 238, 114]];
const var TL_PANELS = [];
for (i = 0; i < 4; i++)
{
	var tlp = Content.addPanel("TelaLista" + (i + 1), TL_RECT[i][0], TL_RECT[i][1]);
	tlp.setPosition(TL_RECT[i][0], TL_RECT[i][1], TL_RECT[i][2], TL_RECT[i][3]);
	tlp.set("allowCallbacks", "Clicks, Hover & Dragging");
	tlp.set("saveInPreset", false);
	tlp.set("visible", false);
	tlp.setZLevel("Front"); // a lista cobre os textos e as setas da tela preta
	tlp.data.screen = i;
	TL_PANELS.push(tlp);
}

// ---------- sons do synth e do órgão (SAVE/+ e DEL/– de cada seção) ----------
// fábrica + os do usuário (GRAVAR SOM no EDITAR), em kvnord\synth-sons.json / orgao-sons.json
const var SYN_FACTORY = [
	// g = grupo da lista (o fabricante), i = instrumento do EDITAR que abre junto (só quando o motor
	// e o filtro do som são os do instrumento). Os sons são recriados no KV, com nomes nossos: não
	// são cópias dos bancos de fábrica. Chorus/ensemble do Juno, Polysix e Jupiter: ligar o MOD 2.
	// Os grupos ficam juntos na lista (o < > do grupo pula de um para o outro).
	{nome: "Synth Init", g: "Básicos", v: {}},
	{nome: "Saw Lead", g: "Básicos", v: {Waveform: 0, Cutoff: 6000, Resonance: 0.25, FilterEnv: 0.3, Decay: 0.6, Sustain: 0.7, Release: 0.15, VoiceMode: 1, Glide: 0.08, VibMode: 1, Unison: 1, UniDetune: 8}},
	{nome: "Soft Pad", g: "Básicos", v: {Waveform: 1, Cutoff: 2500, Attack: 1.2, Decay: 3.0, Sustain: 0.8, Release: 2.0, Unison: 2, LfoDest: 0, LfoRate: 0.4, LfoAmount: 0.2, UniDetune: 10}},
	{nome: "Brass", g: "Básicos", v: {Waveform: 0, Cutoff: 1800, FilterEnv: 0.55, Attack: 0.06, Decay: 0.5, Sustain: 0.75, Release: 0.2, Unison: 1, FEnvOn: 1, FEnvAttack: 0.08, FEnvDecay: 0.6, FEnvSustain: 0.45, FEnvRelease: 0.25, UniDetune: 10}},
	{nome: "Sub Bass", g: "Básicos", v: {Waveform: 2, OscCtrl: 0.5, Cutoff: 900, Resonance: 0.15, FilterEnv: 0.25, Decay: 0.4, Sustain: 0.6, Release: 0.08, VoiceMode: 1, Pitch: -12}},
	{nome: "Pluck", g: "Básicos", v: {Waveform: 0, Cutoff: 1200, FilterEnv: 0.7, Decay: 0.35, Sustain: 0.0, Release: 0.3}},
	{nome: "Strings", g: "Básicos", v: {Waveform: 1, Cutoff: 4500, Attack: 0.35, Decay: 2.0, Sustain: 0.85, Release: 0.8, Unison: 3, VibMode: 2, UniDetune: 15}},
	{nome: "FM Bell", g: "Básicos", v: {OscMode: 2, OscCtrl: 0.6, Decay: 4.0, Sustain: 0.0, Release: 2.0}},
	{nome: "Wavetable Pad", g: "Básicos", v: {OscMode: 1, Wavetable: 12, Cutoff: 3500, Attack: 0.8, Sustain: 0.8, Release: 1.5, Unison: 2}},
	{nome: "Mini Lead 70", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 1800, Resonance: 0.35, FilterEnv: 0.45, Decay: 0.5, Sustain: 0.6, Release: 0.12, VoiceMode: 2, Glide: 0.06, Unison: 1, Analog: 0.7, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, UniDetune: 8}},
	{nome: "Mini Bass", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 500, Resonance: 0.3, FilterEnv: 0.55, Decay: 0.35, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0.15, FEnvRelease: 0.08}},
	{nome: "Modular Sweep", g: "Moog", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 2, Cutoff: 400, Resonance: 0.75, LfoDest: 0, LfoShape: 0, LfoRate: 0.2, LfoAmount: 0.5, Attack: 0.3, Sustain: 0.9, Release: 1.5, Analog: 0.8}},
	{nome: "Taurus Pedal", g: "Moog", i: "TAURUS", v: {OscMode: 0, Waveform: 0, Unison: 1, Pitch: -24, FilterType: 2, Cutoff: 350, Resonance: 0.4, FilterEnv: 0.5, Decay: 0.8, Sustain: 0.5, Release: 0.2, VoiceMode: 1, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, UniDetune: 10}},
	{nome: "Polymoog Vox", g: "Moog", i: "POLYMOOG", v: {OscMode: 15, Waveform: 4, OscCtrl: 0.8, FilterType: 2, Cutoff: 2500, Resonance: 0.2, Attack: 0.2, Sustain: 0.9, Release: 0.8}},
	{nome: "Memory Brass", g: "Moog", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 10, Cutoff: 1200, FilterEnv: 0.55, Attack: 0.08, Decay: 0.6, Sustain: 0.7, Release: 0.25, Analog: 0.5, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.09, FEnvDecay: 0.7, FEnvSustain: 0.45, FEnvRelease: 0.3, UniDetune: 10}},
	{nome: "Mini Fat Bass", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 380, Resonance: 0.15, FilterEnv: 0.45, Decay: 0.4, Sustain: 0.5, Release: 0.08, VoiceMode: 1, Pitch: -12, Osc2Level: 0.9, Osc2Waveform: 0, Osc2Detune: 6, SubLevel: 0.5, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.35, FEnvSustain: 0.2, FEnvRelease: 0.08}},
	{nome: "Mini Flute Lead", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 3, FilterType: 2, Cutoff: 2500, Resonance: 0.1, FilterEnv: 0.2, Attack: 0.05, Sustain: 0.9, Release: 0.15, VoiceMode: 2, Glide: 0.05, VibMode: 2, VibRate: 5.5, VibDepth: 12, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1}},
	{nome: "Mini Square Funk", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.5, FilterType: 2, Cutoff: 700, Resonance: 0.45, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.22, FEnvSustain: 0.05, FEnvRelease: 0.06}},
	{nome: "Voyager Lead", g: "Moog", i: "VOYAGER", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 2200, Resonance: 0.3, FilterEnv: 0.4, Decay: 0.7, Sustain: 0.7, Release: 0.2, VoiceMode: 2, Glide: 0.05, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Detune: 7, Analog: 0.5, NotePrioMode: 1, VelAmp: 0.3, VelFilter: 0.5, FEnvOn: 1, FEnvAttack: 0.01, FEnvDecay: 0.6, FEnvSustain: 0.4, FEnvRelease: 0.2}},
	{nome: "Voyager Bass", g: "Moog", i: "VOYAGER", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.35, FilterType: 2, Cutoff: 550, Resonance: 0.25, FilterEnv: 0.55, Decay: 0.3, Sustain: 0.3, Release: 0.07, VoiceMode: 1, Pitch: -12, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Pitch: -12, Osc2Detune: 3, NoiseLevel: 0.05, Analog: 0.5, NotePrioMode: 1, VelAmp: 0.4, VelFilter: 0.6, FEnvOn: 1, FEnvDecay: 0.28, FEnvSustain: 0.1, FEnvRelease: 0.07}},
	{nome: "Voyager Sweep", g: "Moog", i: "VOYAGER", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 600, Resonance: 0.65, LfoDest: 0, LfoShape: 0, LfoRate: 0.3, LfoAmount: 0.35, Attack: 0.4, Sustain: 0.9, Release: 1.2, VoiceMode: 1, Osc2Level: 0.7, Osc2Waveform: 1, Osc2Pitch: 12, Osc2Detune: 5, Analog: 0.6, HpCutoff: 120, NotePrioMode: 1}},
	{nome: "Voyager Sync Lead", g: "Moog", i: "VOYAGER", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.2, EnvOscCtrl: 0.5, FilterType: 2, Cutoff: 3500, Resonance: 0.2, Sustain: 0.8, Release: 0.2, VoiceMode: 2, Glide: 0.03, Analog: 0.5, NotePrioMode: 1, FEnvOn: 1, FEnvAttack: 0.01, FEnvDecay: 0.8, FEnvSustain: 0.2, FEnvRelease: 0.2}},
	{nome: "Sub 37 Bass", g: "Moog", i: "SUB 37", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 450, Resonance: 0.35, FilterEnv: 0.6, Decay: 0.3, Sustain: 0.25, Release: 0.06, VoiceMode: 1, Pitch: -12, Osc2Level: 0.7, Osc2Waveform: 1, Osc2Detune: 4, SubLevel: 0.6, FilterDrive: 0.4, Analog: 0.5, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0.1, FEnvRelease: 0.06}},
	{nome: "Sub 37 Duo Lead", g: "Moog", i: "SUB 37", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 2500, Resonance: 0.35, FilterEnv: 0.35, Decay: 0.6, Sustain: 0.7, Release: 0.15, VoiceMode: 3, Glide: 0.06, GlideMode: 1, Osc2Level: 0.8, Osc2Waveform: 1, Osc2Pitch: 7, Osc2Detune: 2, Analog: 0.5}},
	{nome: "Sub 37 Wobble", g: "Moog", i: "SUB 37", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 500, Resonance: 0.5, LfoDest: 0, LfoShape: 0, LfoRate: 4, LfoAmount: 0.6, Sustain: 1.0, Release: 0.1, VoiceMode: 1, Pitch: -12, SubLevel: 0.5, FilterDrive: 0.3, Analog: 0.4, NotePrioMode: 1}},
	{nome: "Sub 37 Pluck", g: "Moog", i: "SUB 37", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.4, FilterType: 2, Cutoff: 800, Resonance: 0.4, FilterEnv: 0.7, Decay: 0.25, Sustain: 0.0, Release: 0.2, VoiceMode: 1, Osc2Level: 0.6, Osc2Waveform: 0, Osc2Pitch: 12, Analog: 0.4, NotePrioMode: 1}},
	{nome: "Taurus Beat Bass", g: "Moog", i: "TAURUS", v: {OscMode: 0, Waveform: 0, Pitch: -24, FilterType: 2, Cutoff: 400, Resonance: 0.35, FilterEnv: 0.45, Decay: 1.0, Sustain: 0.6, Release: 0.3, VoiceMode: 1, Glide: 0.08, Osc2Level: 0.9, Osc2Waveform: 0, Osc2Detune: 8, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1}},
	{nome: "Taurus Tuba", g: "Moog", i: "TAURUS", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, Pitch: -24, FilterType: 2, Cutoff: 300, Resonance: 0.2, FilterEnv: 0.6, Attack: 0.05, Decay: 0.6, Sustain: 0.7, Release: 0.25, VoiceMode: 1, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvAttack: 0.06, FEnvDecay: 0.5, FEnvSustain: 0.4, FEnvRelease: 0.25}},
	{nome: "Memory Poly Brass", g: "Moog", i: "MEMORYMOOG", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 2, Cutoff: 1000, Resonance: 0.15, FilterEnv: 0.55, Attack: 0.07, Decay: 0.6, Sustain: 0.75, Release: 0.3, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Detune: 6, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.1, FEnvDecay: 0.7, FEnvSustain: 0.5, FEnvRelease: 0.3, UniDetune: 8}},
	{nome: "Memory Unison Lead", g: "Moog", i: "MEMORYMOOG", v: {OscMode: 0, Waveform: 0, Unison: 3, UniDetune: 12, FilterType: 2, Cutoff: 1800, Resonance: 0.3, FilterEnv: 0.4, Decay: 0.6, Sustain: 0.7, Release: 0.15, VoiceMode: 1, Glide: 0.04, Osc2Level: 0.8, Osc2Waveform: 1, Osc2Detune: 5, Analog: 0.7, VelAmp: 0, VelFilter: 0}},
	{nome: "Memory Strings", g: "Moog", i: "MEMORYMOOG", v: {OscMode: 0, Waveform: 0, Unison: 2, UniDetune: 10, FilterType: 2, Cutoff: 3000, Resonance: 0.1, Attack: 0.5, Decay: 2.0, Sustain: 0.85, Release: 1.5, Osc2Level: 0.7, Osc2Waveform: 0, Osc2Pitch: 12, Osc2Detune: 8, LfoDest: 1, LfoRate: 5, LfoAmount: 0.05, Analog: 0.6, VelAmp: 0, VelFilter: 0}},
	{nome: "Polymoog Strings", g: "Moog", i: "POLYMOOG", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.85, FilterType: 2, Cutoff: 3500, Resonance: 0.1, Attack: 0.3, Sustain: 1.0, Release: 1.2}},
	{nome: "Polymoog Funk", g: "Moog", i: "POLYMOOG", v: {OscMode: 15, Waveform: 4, OscCtrl: 0.5, FilterType: 2, Cutoff: 900, Resonance: 0.45, FilterEnv: 0.6, Decay: 0.4, Sustain: 0.2, Release: 0.2, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0, FEnvRelease: 0.2}},
	{nome: "Polymoog Cello Pad", g: "Moog", i: "POLYMOOG", v: {OscMode: 15, Waveform: 2, OscCtrl: 0.7, FilterType: 2, Cutoff: 2200, Resonance: 0.15, Attack: 0.5, Sustain: 1.0, Release: 1.6}},
	{nome: "2600 Sync Lead", g: "ARP", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.4, FilterType: 12, Cutoff: 2200, Resonance: 0.45, FilterEnv: 0.4, Decay: 0.6, Sustain: 0.6, Release: 0.15, VoiceMode: 1, Glide: 0.04, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1}},
	{nome: "Odyssey Duo", g: "ARP", i: "ARP ODYSSEY", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, FilterType: 12, Cutoff: 1500, Resonance: 0.55, FilterEnv: 0.5, Decay: 0.4, Sustain: 0.5, Release: 0.12, VoiceMode: 3, Glide: 0.05, Analog: 0.6, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Detune: 4, VelAmp: 0, VelFilter: 0, HpCutoff: 60}},
	{nome: "Solina Strings", g: "ARP", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.9, FilterType: 0, Cutoff: 6000, Attack: 0.35, Sustain: 1.0, Release: 1.2}},
	{nome: "Omni Cellos", g: "ARP", v: {OscMode: 15, Waveform: 2, OscCtrl: 0.8, FilterType: 1, Cutoff: 4000, Attack: 0.25, Sustain: 1.0, Release: 1.0}},
	{nome: "Quadra Bass", g: "ARP", v: {OscMode: 0, Waveform: 0, FilterType: 12, Cutoff: 600, Resonance: 0.25, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0.1, FEnvRelease: 0.08}},
	{nome: "Odyssey Bass", g: "ARP", i: "ARP ODYSSEY", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, FilterType: 12, Cutoff: 550, Resonance: 0.4, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, HpCutoff: 40, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0, FEnvRelease: 0.06}},
	{nome: "Odyssey Sync Lead", g: "ARP", i: "ARP ODYSSEY", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.2, EnvOscCtrl: 0.5, FilterType: 12, Cutoff: 3000, Resonance: 0.3, Sustain: 0.8, Release: 0.15, VoiceMode: 1, Glide: 0.03, Analog: 0.6, VelAmp: 0, VelFilter: 0, HpCutoff: 40, FEnvOn: 1, FEnvAttack: 0.01, FEnvDecay: 0.7, FEnvSustain: 0.2, FEnvRelease: 0.15}},
	{nome: "Solina Ensemble", g: "ARP", i: "SOLINA", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.9, FilterType: 1, Cutoff: 5000, Attack: 0.4, Sustain: 1.0, Release: 1.3, VelAmp: 0, VelFilter: 0}},
	{nome: "Solina Viola", g: "ARP", i: "SOLINA", v: {OscMode: 15, Waveform: 1, OscCtrl: 0.8, FilterType: 1, Cutoff: 3500, Attack: 0.3, Sustain: 1.0, Release: 1.1, VelAmp: 0, VelFilter: 0}},
	{nome: "Solina Cello", g: "ARP", i: "SOLINA", v: {OscMode: 15, Waveform: 2, OscCtrl: 0.8, FilterType: 1, Cutoff: 2500, Attack: 0.25, Sustain: 1.0, Release: 1.0, VelAmp: 0, VelFilter: 0}},
	{nome: "P5 Brass", g: "Sequential", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 9, Cutoff: 1100, FilterEnv: 0.5, Attack: 0.05, Decay: 0.5, Sustain: 0.7, Release: 0.3, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.08, FEnvDecay: 0.6, FEnvSustain: 0.45, FEnvRelease: 0.3, UniDetune: 9}},
	{nome: "P5 Sync Lead", g: "Sequential", i: "PROPHET-5", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.15, EnvOscCtrl: 0.6, FEnvOn: 1, FEnvAttack: 0.01, FEnvDecay: 0.9, FEnvSustain: 0.15, FEnvRelease: 0.2, FilterType: 10, Cutoff: 4000, Resonance: 0.2, Sustain: 0.8, Release: 0.2, VoiceMode: 1, Analog: 0.5, VelAmp: 0, VelFilter: 0}},
	{nome: "Pro-One Bass", g: "Sequential", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.25, FilterType: 10, Cutoff: 700, Resonance: 0.3, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.5, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.22, FEnvSustain: 0.05, FEnvRelease: 0.06}},
	{nome: "P600 Pad", g: "Sequential", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 10, Cutoff: 2000, LfoDest: 0, LfoRate: 0.25, LfoAmount: 0.15, Attack: 0.6, Sustain: 0.8, Release: 1.2, Analog: 0.6, VelAmp: 0, VelFilter: 0, UniDetune: 8}},
	{nome: "VS Vector Pad", g: "Sequential", i: "PROPHET VS", v: {OscMode: 12, Waveform: 1, Wavetable: 9, OscCtrl: 0.3, FilterType: 10, Cutoff: 5000, Attack: 0.4, Sustain: 0.9, Release: 1.5}},
	{nome: "P5 Poly Strings", g: "Sequential", i: "PROPHET-5", v: {OscMode: 0, Waveform: 0, FilterType: 10, Cutoff: 2800, Resonance: 0.1, Attack: 0.4, Decay: 1.5, Sustain: 0.85, Release: 1.0, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Detune: 7, LfoDest: 1, LfoRate: 5, LfoAmount: 0.04, Analog: 0.6, VelAmp: 0, VelFilter: 0}},
	{nome: "P5 Brass Rev3", g: "Sequential", i: "PROPHET-5", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 10, Cutoff: 1100, FilterEnv: 0.5, Attack: 0.05, Decay: 0.5, Sustain: 0.7, Release: 0.3, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.08, FEnvDecay: 0.6, FEnvSustain: 0.45, FEnvRelease: 0.3, UniDetune: 9}},
	{nome: "VS Digital Bell", g: "Sequential", i: "PROPHET VS", v: {OscMode: 12, Waveform: 3, Wavetable: 40, OscCtrl: 0.5, FilterType: 10, Cutoff: 6000, Decay: 2.5, Sustain: 0.2, Release: 1.5}},
	{nome: "VS Glass Pad", g: "Sequential", i: "PROPHET VS", v: {OscMode: 12, Waveform: 1, Wavetable: 18, OscCtrl: 0.6, FilterType: 10, Cutoff: 4000, Resonance: 0.15, Attack: 0.7, Sustain: 0.9, Release: 2.0, LfoDest: 2, LfoRate: 0.2, LfoAmount: 0.25}},
	{nome: "OB Brass", g: "Oberheim", i: "OB-X", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 5, Cutoff: 1300, Resonance: 0.2, FilterEnv: 0.55, Attack: 0.06, Decay: 0.6, Sustain: 0.75, Release: 0.3, Analog: 0.7, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.09, FEnvDecay: 0.7, FEnvSustain: 0.5, FEnvRelease: 0.3, UniDetune: 12}},
	{nome: "OB-X Stab", g: "Oberheim", i: "OB-X", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 5, Cutoff: 2600, Resonance: 0.15, Decay: 1.0, Sustain: 0.8, Release: 0.4, Analog: 0.7, VelAmp: 0, VelFilter: 0, UniDetune: 12}},
	{nome: "SEM Bass", g: "Oberheim", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, FilterType: 5, Cutoff: 600, Resonance: 0.45, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.28, FEnvSustain: 0.1, FEnvRelease: 0.08}},
	{nome: "Matrix Pad", g: "Oberheim", v: {OscMode: 0, Waveform: 1, OscCtrl: 0.4, FilterType: 10, Cutoff: 1800, LfoDest: 0, LfoRate: 0.3, LfoAmount: 0.3, Attack: 0.9, Sustain: 0.85, Release: 2.0}},
	{nome: "Xpander Pluck", g: "Oberheim", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.5, FilterType: 10, Cutoff: 900, Resonance: 0.3, FilterEnv: 0.7, Decay: 0.4, Sustain: 0.0, Release: 0.4}},
	{nome: "OB Bright Poly", g: "Oberheim", i: "OB-X", v: {OscMode: 0, Waveform: 0, Unison: 2, UniDetune: 14, FilterType: 5, Cutoff: 3200, Resonance: 0.1, Decay: 1.2, Sustain: 0.85, Release: 0.3, Osc2Level: 0.9, Osc2Waveform: 0, Osc2Detune: 8, Analog: 0.7, VelAmp: 0, VelFilter: 0}},
	{nome: "SH Bass", g: "Roland", v: {OscMode: 10, Waveform: 1, OscCtrl: 0.3, FilterType: 6, Cutoff: 500, Resonance: 0.35, FilterEnv: 0.55, Decay: 0.3, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Analog: 0.1, VelAmp: 0, VelFilter: 0, SubLevel: 0.5, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0.1, FEnvRelease: 0.06}},
	{nome: "Jupiter Pad", g: "Roland", i: "JUPITER-8", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 6, Cutoff: 2500, Attack: 0.7, Sustain: 0.85, Release: 1.8, Analog: 0.5, VelAmp: 0, VelFilter: 0, UniDetune: 10, HpCutoff: 80}},
	{nome: "Jupiter Brass", g: "Roland", i: "JUPITER-8", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 6, Cutoff: 1100, FilterEnv: 0.55, Attack: 0.07, Decay: 0.5, Sustain: 0.7, Release: 0.25, Analog: 0.5, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.08, FEnvDecay: 0.6, FEnvSustain: 0.45, FEnvRelease: 0.25, UniDetune: 10}},
	{nome: "Juno Pad", g: "Roland", i: "JUNO-106", v: {OscMode: 10, Waveform: 3, OscCtrl: 0.4, LfoDest: 2, LfoRate: 0.6, LfoAmount: 0.4, FilterType: 6, Cutoff: 3000, Attack: 0.5, Sustain: 0.9, Release: 1.5, Analog: 0.1, VelAmp: 0, VelFilter: 0, HpCutoff: 90}},
	{nome: "Juno Bass", g: "Roland", i: "JUNO-106", v: {OscMode: 10, Waveform: 0, FilterType: 6, Cutoff: 700, Resonance: 0.3, FilterEnv: 0.5, Decay: 0.35, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, Analog: 0.1, VelAmp: 0, VelFilter: 0, SubLevel: 0.5, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0.15, FEnvRelease: 0.08}},
	{nome: "JX Strings", g: "Roland", v: {OscMode: 10, Waveform: 2, Unison: 1, FilterType: 6, Cutoff: 3500, Attack: 0.45, Sustain: 1.0, Release: 1.2, Analog: 0.2}},
	{nome: "303 Acid", g: "Roland", i: "TB-303", v: {OscMode: 0, Waveform: 0, FilterType: 11, Cutoff: 500, Resonance: 0.85, FilterEnv: 0.7, Decay: 0.2, Sustain: 0.0, Release: 0.05, VoiceMode: 2, Glide: 0.05, Analog: 0.2, Accent: 0.7, GlideMode: 1, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.2, FEnvSustain: 0, FEnvRelease: 0.05}},
	{nome: "303 Square", g: "Roland", i: "TB-303", v: {OscMode: 0, Waveform: 2, FilterType: 11, Cutoff: 600, Resonance: 0.8, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.0, Release: 0.05, VoiceMode: 2, Glide: 0.05, Analog: 0.2, Accent: 0.7, GlideMode: 1, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0, FEnvRelease: 0.05}},
	{nome: "D-50 Fantasia", g: "Roland", i: "D-50", v: {OscMode: 13, Waveform: 4, OscCtrl: 0.7, FilterType: 13, Cutoff: 8000, Decay: 2.0, Sustain: 0.6, Release: 2.5, Analog: 0.1}},
	{nome: "LA Breath Pad", g: "Roland", i: "D-50", v: {OscMode: 13, Waveform: 0, OscCtrl: 0.6, FilterType: 13, Cutoff: 4000, Attack: 0.3, Sustain: 0.9, Release: 2.0, Analog: 0.1}},
	{nome: "JD Bell Piano", g: "Roland", v: {OscMode: 13, Waveform: 1, OscCtrl: 0.8, FilterType: 13, Cutoff: 9000, Decay: 3.0, Sustain: 0.2, Release: 1.2, Analog: 0.1}},
	{nome: "JV Strings", g: "Roland", v: {OscMode: 0, Waveform: 1, OscCtrl: 0.5, FilterType: 13, Cutoff: 6000, Attack: 0.4, Sustain: 1.0, Release: 1.2, Analog: 0.2}},
	{nome: "Jupiter Pluck", g: "Roland", i: "JUPITER-8", v: {OscMode: 0, Waveform: 0, Unison: 1, UniDetune: 6, FilterType: 6, Cutoff: 900, Resonance: 0.35, FilterEnv: 0.6, Decay: 0.3, Sustain: 0.0, Release: 0.3, Analog: 0.4, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0, FEnvRelease: 0.3}},
	{nome: "Juno Brass", g: "Roland", i: "JUNO-106", v: {OscMode: 10, Waveform: 0, FilterType: 6, Cutoff: 900, FilterEnv: 0.55, Attack: 0.08, Decay: 0.6, Sustain: 0.7, Release: 0.3, Analog: 0.1, VelAmp: 0, VelFilter: 0, SubLevel: 0.3, HpCutoff: 40}},
	{nome: "303 Slide Bass", g: "Roland", i: "TB-303", v: {OscMode: 0, Waveform: 0, FilterType: 11, Cutoff: 350, Resonance: 0.6, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.0, Release: 0.05, VoiceMode: 2, Glide: 0.07, Analog: 0.2, Accent: 0.5, GlideMode: 1, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0, FEnvRelease: 0.05}},
	{nome: "D-50 Choir Pad", g: "Roland", i: "D-50", v: {OscMode: 13, Waveform: 0, OscCtrl: 0.5, FilterType: 13, Cutoff: 5000, Attack: 0.6, Sustain: 0.9, Release: 2.5, Analog: 0.1, VibMode: 2, VibRate: 5, VibDepth: 10}},
	{nome: "101 Sub Bass", g: "Roland", i: "SH-101", v: {OscMode: 21, Waveform: 0, VcoSawLevel: 0, VcoPulseLevel: 0.8, SubLevel: 0.7, OscCtrl: 0.2, FilterType: 6, Cutoff: 600, Resonance: 0.35, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.3, VelAmp: 0, VelFilter: 0}},
	{nome: "101 Saw Lead", g: "Roland", i: "SH-101", v: {OscMode: 21, Waveform: 0, VcoSawLevel: 1, SubLevel: 0.3, FilterType: 6, Cutoff: 2200, Resonance: 0.4, FilterEnv: 0.35, Decay: 0.6, Sustain: 0.6, Release: 0.15, VoiceMode: 2, Glide: 0.06, GlideMode: 1, Analog: 0.3, VelAmp: 0, VelFilter: 0}},
	{nome: "101 PWM Sweep", g: "Roland", i: "SH-101", v: {OscMode: 21, Waveform: 1, VcoSawLevel: 0, VcoPulseLevel: 1, SubLevel: 0.4, OscCtrl: 0.3, LfoDest: 2, LfoRate: 0.8, LfoAmount: 0.5, FilterType: 6, Cutoff: 3000, Resonance: 0.2, Attack: 0.2, Sustain: 0.9, Release: 0.5, VoiceMode: 1, Analog: 0.3, VelAmp: 0, VelFilter: 0}},
	{nome: "101 LFO Gate", g: "Roland", i: "SH-101", v: {OscMode: 21, Waveform: 3, VcoSawLevel: 1, SubLevel: 0.5, EnvLfoTrigOn: 1, LfoDest: 3, LfoRate: 6, FilterType: 6, Cutoff: 900, Resonance: 0.5, FilterEnv: 0.6, Decay: 0.12, Sustain: 0, Release: 0.05, VoiceMode: 1, Analog: 0.3, VelAmp: 0, VelFilter: 0}},
	{nome: "CS-80 Blade", g: "Yamaha", i: "CS-80", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 8, Cutoff: 1500, Resonance: 0.5, FilterEnv: 0.4, Attack: 0.25, Decay: 2.0, Sustain: 0.8, Release: 2.5, VibMode: 4, VibDepth: 30, Analog: 0.7, HpCutoff: 120, HpRes: 0.15, UniDetune: 8}},
	{nome: "CS Brass", g: "Yamaha", i: "CS-80", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 8, Cutoff: 1000, FilterEnv: 0.6, Attack: 0.1, Decay: 0.7, Sustain: 0.7, Release: 0.4, Analog: 0.6, HpCutoff: 120, HpRes: 0.15, FEnvOn: 1, FEnvAttack: 0.12, FEnvDecay: 0.8, FEnvSustain: 0.5, FEnvRelease: 0.4, UniDetune: 8}},
	{nome: "CS-80 Ring", g: "Yamaha", i: "CS-80", v: {OscMode: 0, Waveform: 0, Unison: 1, UniDetune: 8, FilterType: 8, Cutoff: 2500, Resonance: 0.3, FilterEnv: 0.3, Attack: 0.01, Decay: 1.8, Sustain: 0.35, Release: 1.5, FEnvOn: 1, FEnvDecay: 1.2, FEnvSustain: 0.0, FEnvRelease: 1.0, RingDepth: 0.7, RingSpeed: 220, RingEnv: 0.5, HpCutoff: 120, VibMode: 4, VibDepth: 20, Analog: 0.6}},
	{nome: "DX Tine EP", g: "Yamaha", i: "DX7", v: {OscMode: 3, FmPatch: 0, FmGrain: 1}},
	{nome: "DX Solid Bass", g: "Yamaha", i: "DX7", v: {OscMode: 3, FmPatch: 1, FmGrain: 1}},
	{nome: "DX Glass Bell", g: "Yamaha", i: "DX7", v: {OscMode: 3, FmPatch: 2, FmGrain: 1}},
	{nome: "TX FM Bass", g: "Yamaha", v: {OscMode: 8, Waveform: 0, Wavetable: 8, OscCtrl: 0.5, Decay: 0.4, Sustain: 0.3, Release: 0.1, VoiceMode: 1, Pitch: -12}},
	{nome: "SY Wave Pad", g: "Yamaha", v: {OscMode: 1, Wavetable: 20, OscCtrl: 0.4, FilterType: 13, Cutoff: 7000, Attack: 0.8, Sustain: 0.9, Release: 2.0}},
	{nome: "MS-20 Lead", g: "Korg", i: "MS-20", v: {OscMode: 0, Waveform: 0, FilterType: 7, Cutoff: 1500, Resonance: 0.8, FilterEnv: 0.4, Decay: 0.5, Sustain: 0.6, Release: 0.1, VoiceMode: 1, Analog: 0.6, VelAmp: 0, VelFilter: 0, HpCutoff: 150, HpRes: 0.3}},
	{nome: "MS-20 Bass", g: "Korg", i: "MS-20", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.2, FilterType: 7, Cutoff: 450, Resonance: 0.6, FilterEnv: 0.6, Decay: 0.3, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0.1, FEnvRelease: 0.06}},
	{nome: "Polysix Pad", g: "Korg", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, LfoDest: 2, LfoRate: 0.5, LfoAmount: 0.3, FilterType: 9, Cutoff: 2200, Attack: 0.5, Sustain: 0.9, Release: 1.3, Analog: 0.4, VelAmp: 0, VelFilter: 0}},
	{nome: "Mono/Poly Unison", g: "Korg", v: {OscMode: 0, Waveform: 0, Unison: 3, FilterType: 9, Cutoff: 1300, Resonance: 0.4, FilterEnv: 0.5, Decay: 0.6, Sustain: 0.6, Release: 0.15, VoiceMode: 1, Analog: 0.6, VelAmp: 0, VelFilter: 0, UniDetune: 15}},
	{nome: "DW Digital Bell", g: "Korg", v: {OscMode: 11, Waveform: 0, Wavetable: 40, OscCtrl: 0.5, FilterType: 9, Cutoff: 5000, Decay: 2.0, Sustain: 0.3, Release: 1.5, Analog: 0.2}},
	{nome: "Wavestation Seq", g: "Korg", v: {OscMode: 12, Waveform: 4, Wavetable: 33, OscCtrl: 0.5, FilterType: 13, Cutoff: 6000, Attack: 0.3, Sustain: 0.9, Release: 2.0}},
	{nome: "MS-20 Scream", g: "Korg", i: "MS-20", v: {OscMode: 0, Waveform: 0, FilterType: 7, Cutoff: 900, Resonance: 0.9, FilterEnv: 0.5, Decay: 0.8, Sustain: 0.5, Release: 0.2, VoiceMode: 1, Osc2Level: 0.6, Osc2Waveform: 1, Osc2Pitch: 7, Analog: 0.6, VelAmp: 0, VelFilter: 0, HpCutoff: 300, HpRes: 0.5}},
	{nome: "VPM Bell", g: "Korg", v: {OscMode: 22, Waveform: 0, Wavetable: 6, OscCtrl: 0.55, FilterType: 1, Cutoff: 8000, Decay: 2.5, Sustain: 0.15, Release: 1.6}},
	{nome: "VPM Fold Bass", g: "Korg", v: {OscMode: 22, Waveform: 2, Wavetable: 0, OscCtrl: 0.6, FilterType: 2, Cutoff: 900, Resonance: 0.2, FilterEnv: 0.4, Decay: 0.35, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0.2, FEnvRelease: 0.08}},
	{nome: "VPM Ring Lead", g: "Korg", v: {OscMode: 22, Waveform: 4, Wavetable: 9, OscCtrl: 0.5, FilterType: 13, Cutoff: 5000, Sustain: 0.8, Release: 0.2, VoiceMode: 2, Glide: 0.04, VibMode: 2, VibRate: 5.5, VibDepth: 10}},
	{nome: "PPG Wave", g: "PPG / Waldorf", i: "PPG WAVE", v: {OscMode: 11, Waveform: 1, Wavetable: 17, OscCtrl: 0.1, FilterType: 9, Cutoff: 3500, Resonance: 0.3, Decay: 1.5, Sustain: 0.5, Release: 1.0}},
	{nome: "PPG Glass", g: "PPG / Waldorf", i: "PPG WAVE", v: {OscMode: 11, Waveform: 2, Wavetable: 40, OscCtrl: 0.9, FilterType: 9, Cutoff: 5000, Decay: 2.0, Sustain: 0.3, Release: 1.5}},
	{nome: "Microwave Sweep", g: "PPG / Waldorf", v: {OscMode: 11, Waveform: 4, Wavetable: 49, LfoDest: 2, LfoRate: 0.2, LfoAmount: 0.4, FilterType: 10, Cutoff: 3000, Attack: 0.3, Sustain: 0.9, Release: 1.5}},
	{nome: "PPG Pad", g: "PPG / Waldorf", i: "PPG WAVE", v: {OscMode: 11, Waveform: 1, Wavetable: 25, OscCtrl: 0.4, FilterType: 9, Cutoff: 3000, Resonance: 0.2, Attack: 0.6, Sustain: 0.9, Release: 1.8, LfoDest: 2, LfoRate: 0.3, LfoAmount: 0.2}},
	{nome: "CZ Bass", g: "Casio", i: "CASIO CZ", v: {OscMode: 4, Waveform: 0, OscCtrl: 0.6, FilterOn: 0, Decay: 0.3, Sustain: 0.3, Release: 0.08, VoiceMode: 1, Pitch: -12}},
	{nome: "CZ Reso", g: "Casio", i: "CASIO CZ", v: {OscMode: 4, Waveform: 4, OscCtrl: 0.5, LfoDest: 2, LfoRate: 0.3, LfoAmount: 0.3, FilterOn: 0, Sustain: 0.8, Release: 0.4}},
	{nome: "VZ Metal", g: "Casio", i: "CASIO VZ", v: {OscMode: 14, Waveform: 1, Wavetable: 4, OscCtrl: 0.6, FilterOn: 0, Decay: 2.0, Sustain: 0.2, Release: 1.5}},
	{nome: "VZ Organ", g: "Casio", i: "CASIO VZ", v: {OscMode: 14, Waveform: 4, Wavetable: 0, OscCtrl: 0.4, FilterOn: 0, Sustain: 1.0, Release: 0.1}},
	{nome: "CZ Brass", g: "Casio", i: "CASIO CZ", v: {OscMode: 4, Waveform: 0, OscCtrl: 0.5, OscEnvAmount: 0.4, FilterOn: 0, Attack: 0.06, Decay: 0.6, Sustain: 0.7, Release: 0.25}},
	{nome: "VZ Bell", g: "Casio", i: "CASIO VZ", v: {OscMode: 14, Waveform: 0, Wavetable: 7, OscCtrl: 0.5, FilterOn: 0, Decay: 3.0, Sustain: 0.0, Release: 2.0}},
	{nome: "Lead Classic 95", g: "Clavia", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 1, Cutoff: 3000, Resonance: 0.25, FilterEnv: 0.3, Sustain: 0.8, Release: 0.15, VoiceMode: 2, Glide: 0.03, Analog: 0.3}},
	{nome: "Lead Pulse Bass", g: "Clavia", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.4, FilterType: 1, Cutoff: 600, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.3}},
	{nome: "VCS3 Drone", g: "Outros", v: {OscMode: 9, Waveform: 0, OscCtrl: 0.35, FilterType: 11, Cutoff: 1200, Resonance: 0.6, LfoDest: 0, LfoRate: 0.15, LfoAmount: 0.4, Attack: 1.0, Sustain: 1.0, Release: 3.0}},
	{nome: "Synthex Lead", g: "Outros", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.4, Unison: 1, FilterType: 9, Cutoff: 2500, Resonance: 0.4, Sustain: 0.8, Release: 0.2, VoiceMode: 1, Glide: 0.03, Analog: 0.6, UniDetune: 8}},
	{nome: "Crumar Strings", g: "Outros", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.7, FilterType: 0, Cutoff: 3500, Attack: 0.3, Sustain: 1.0, Release: 1.0}},
	{nome: "ESQ Digi Pad", g: "Outros", v: {OscMode: 1, Wavetable: 33, OscCtrl: 0.4, FilterType: 10, Cutoff: 2500, Attack: 0.6, Sustain: 0.9, Release: 1.5}},
	{nome: "VFX Choir", g: "Outros", v: {OscMode: 5, Waveform: 4, OscCtrl: 0.5, FilterType: 13, Cutoff: 6000, Attack: 0.5, Sustain: 1.0, Release: 1.5}},
	{nome: "Mirage Keys", g: "Outros", v: {OscMode: 11, Waveform: 0, Wavetable: 9, OscCtrl: 0.3, FilterType: 9, Cutoff: 1800, Decay: 1.5, Sustain: 0.4, Release: 0.6}},
	{nome: "K5 Additive Bell", g: "Outros", v: {OscMode: 5, Waveform: 3, OscCtrl: 0.6, FilterOn: 0, Decay: 3.0, Sustain: 0.0, Release: 2.0}},
	{nome: "K1 Vector Pad", g: "Outros", v: {OscMode: 12, Waveform: 2, Wavetable: 24, OscCtrl: 0.6, FilterType: 13, Cutoff: 7000, Attack: 0.5, Sustain: 0.9, Release: 2.0}},
	{nome: "Fairlight Choir", g: "Outros", v: {OscMode: 6, Waveform: 0, OscCtrl: 0.3, FilterType: 13, Cutoff: 5000, Attack: 0.3, Sustain: 1.0, Release: 1.5}},
	{nome: "Emulator Flute", g: "Outros", v: {OscMode: 7, Waveform: 2, OscCtrl: 0.4, FilterOn: 0, Attack: 0.05, Sustain: 1.0, Release: 0.3}},
	{nome: "Synclavier Bell", g: "Outros", v: {OscMode: 2, Waveform: 4, OscCtrl: 0.5, FilterOn: 0, Decay: 3.0, Sustain: 0.0, Release: 2.0}}
];
const var ORG_FACTORY = [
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
const var SOUND_FILE = {syn: FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/synth-sons.json"),
	org: FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/orgao-sons.json")};
const var SOUND_USER = {syn: [], org: []};
inline function loadUserSounds()
{
	for (t in ["syn", "org"])
	{
		SOUND_USER[t].clear();
		local f = SOUND_FILE[t];
		if (isDefined(f) && f.isFile())
		{
			local o = f.loadAsObject();
			if (isDefined(o) && isDefined(o.lista)) for (e in o.lista) SOUND_USER[t].push(e);
		}
	}
}
loadUserSounds();
// amostras Nord da pasta NORD (catálogo do motor): vêm depois dos sons de fábrica e do usuário.
// Cada uma: {nome, cat, nord: caminho, v: {}} (v vazio = o synth da camada fica no Synth Init,
// que é o que toca se a amostra não abrir)
const var NORD_SMP = [];
// o que cada camada está tocando (vai junto no preset, no painel KVNames);
// synSmp = amostra Nord de cada camada do synth ("" = motor do synth)
// ver = versão do KV Stage que gravou o programa (desde a 0.18.8; os programas de antes não têm)
const var NAMES = {pnoA: "", pnoAPath: "", pnoB: "", pnoBPath: "", pnoBIdx: -1, syn: ["Synth Init", "Synth Init", "Synth Init", "Synth Init"], org: ["Organ Init", "Organ Init"],
	synIdx: [0, 0, 0, 0], orgIdx: [0, 0], synSmp: ["", "", "", ""], ver: Engine.getVersion(), arpv: []};
// as 12 vagas de desenho do arpejo de cada camada do synth ([] = vaga vazia), gravadas com o programa
inline function arpVagasVazias()
{
	local o = [];
	local l = 0;
	local i = 0;
	for (l = 0; l < 4; l++)
	{
		o.push([]);
		for (i = 0; i < 12; i++) o[l].push([]);
	}
	return o;
}
NAMES.arpv = arpVagasVazias();
// versão gravada no programa que acabou de abrir ("" = programa de antes da 0.18.8)
const var PRESET_VER = {lida: ""};
// true quando a versão a ("0.18.8") é mais nova que b
inline function verMaisNova(a, b)
{
	local pa = a.split(".");
	local pb = b.split(".");
	local i = 0;
	local x = 0;
	local y = 0;
	for (i = 0; i < 3; i++)
	{
		x = i < pa.length ? parseInt(pa[i]) : 0;
		y = i < pb.length ? parseInt(pb[i]) : 0;
		if (x != y) return x > y;
	}
	return false;
}
// aviso para a tela quando o programa foi gravado numa versão mais nova que esta
inline function presetVerAviso()
{
	if (PRESET_VER.lida != "" && verMaisNova(PRESET_VER.lida, Engine.getVersion()))
		return "gravado na versao " + PRESET_VER.lida + ": atualize o KV Stage";
	return "";
}
const var KVNames = Content.addPanel("KVNames", 0, 0);
KVNames.setPosition(0, 0, 1, 1);
KVNames.set("visible", false);
KVNames.set("saveInPreset", true);
inline function saveNames() { KVNames.setValue(NAMES); }
const var ABERTO = {pnoA: "", pnoB: "", smp: ["", "", "", ""]};
// arquivo do piano da camada A que vai com o programa ("" = piano modelado ou nenhum)
inline function pianoPathSet(path)
{
	NAMES.pnoAPath = path;
	saveNames();
}
inline function soundList(t) { return t == "syn" ? SYN_FACTORY : ORG_FACTORY; }
inline function soundCount(t) { return soundList(t).length + SOUND_USER[t].length + (t == "syn" ? NORD_SMP.length : 0); }
inline function soundAt(t, i)
{
	local nf = soundList(t).length;
	local nu = SOUND_USER[t].length;
	if (i < nf) return soundList(t)[i];
	if (i < nf + nu) return SOUND_USER[t][i - nf];
	return NORD_SMP[i - nf - nu];
}
// biblioteca de onde vem o som i: Fábrica, Meus sons ou a categoria da amostra da pasta NORD
inline function soundGroup(t, i)
{
	local nf = soundList(t).length;
	local nu = SOUND_USER[t].length;
	if (i < nf) return isDefined(soundList(t)[i].g) ? soundList(t)[i].g : "Fábrica";
	if (i < nf + nu) return "Meus sons";
	local c = NORD_SMP[i - nf - nu].cat;
	return (isDefined(c) && c != "") ? "Nord " + c : "Nord";
}
// posição do som "nome" na lista (cur se ele ainda está lá; senão procura pelo nome; com cur -1,
// -1 quando não tem). A lista de
// fábrica cresce com as versões, então o número gravado num programa antigo pode ter mudado.
inline function soundFind(t, nome, cur)
{
	local n = soundCount(t);
	local i = 0;
	if (cur >= 0 && cur < n && soundAt(t, cur).nome == nome) return cur;
	for (i = 0; i < n; i++) if (soundAt(t, i).nome == nome) return i;
	if (cur < 0) return -1; // só procurando: não achou
	return cur < n ? cur : 0;
}
// amostra Nord na camada l do synth ("" = volta para o motor do synth)
inline function synSample(l, path)
{
	if (NAMES.synSmp[l] == path) return;
	NAMES.synSmp[l] = path;
	if (!NORD_IMPORT.on) ABERTO.smp[l] = path;
	kvSend("SL" + (l + 1) + "|" + path);
}

inline function setBtn(id, v)
{
	Content.getComponent(id).setValue(v);
	if (isDefined(LED_OF[id])) Content.getComponent(LED_OF[id]).setValue(v);
}

// telas: o que toca em cada seção / camada
inline function onLayers(s)
{
	local t = "";
	local j = 0;
	for (j = 0; j < LAYERS[s].length; j++)
		if (kvGet(s + "Layer" + LAYER_ABC[j] + "On") > 0.5) t += (t == "" ? "" : " ") + LAYER_ABC[j];
	return t == "" ? "nenhuma" : t;
}
inline function layerNames(s, arr)
{
	local t = "";
	local j = 0;
	// seção desligada não toca: não mostra nome
	if (kvGet(s + "On") < 0.5) return "– – –";
	for (j = 0; j < arr.length; j++)
		if (kvGet(s + "Layer" + LAYER_ABC[j] + "On") > 0.5 && arr[j] != "") t += (t == "" ? "" : " + ") + arr[j];
	return t == "" ? "– – –" : t;
}
inline function updateScreens()
{
	kvTela("Screen_1_L3", "Piano: " + layerNames("Piano", [NAMES.pnoA, NAMES.pnoB]));
	kvTela("Screen_1_L4", "Synth: " + layerNames("Synth", NAMES.syn));
	kvTela("Screen_1_L5", "Organ: " + layerNames("Organ", NAMES.org));
	local ls = LAYER.syn;
	kvTela("Screen_3_L1", "<  " + NAMES.syn[ls] + "  >");
	kvTela("Screen_3_L3", "<  " + soundGroup("syn", NAMES.synIdx[ls]) + "  >   " + LAYER_ABC[ls] + "  " + fmtNum(NAMES.synIdx[ls] + 1, 0) + "/" + fmtNum(soundCount("syn"), 0));
	kvTela("Screen_3_L4", "Ligadas: " + onLayers("Synth"));
	local lo = LAYER.org;
	local db = "";
	for (k = 1; k <= 9; k++) db += fmtNum(Math.round(kvGet("Drawbar" + k)), 0);
	kvTela("Screen_4_L1", "<  " + NAMES.org[lo] + "  >");
	kvTela("Screen_4_L2", "<  " + LISTS.model[Math.round(kvGet("OrganModel"))] + " " + db + "  >");
	kvTela("Screen_4_L3", "Camada " + LAYER_ABC[lo] + "   " + fmtNum(NAMES.orgIdx[lo] + 1, 0) + " / " + fmtNum(soundCount("org"), 0));
}

// painel volta a mostrar a camada escolhida
inline function syncSynthPanel()
{
	local m = Math.round(kvGet("ArpMode"));
	arpOn = m > 0;
	if (m == 5) arpMode = 1;
	else if (m == 6) arpMode = 2;
	else if (m > 0) { arpMode = 0; arpDir = m < 5 ? m - 1 : m - 3; }
	local vm = Math.round(kvGet("VibMode"));
	if (vm > 0) vibSel = vm;
	setBtn("Btn_17", arpOn ? 1 : 0);
	setBtn("Btn_19", vm > 0 ? 1 : 0);
	setBtn("Btn_22", kvGet("FilterOn"));
	refreshDisplays();
	showFmName();
}
inline function syncOrganPanel()
{
	for (k = 1; k <= 9; k++) Content.getComponent("Drawbar_" + k).setValue(kvGet("Drawbar" + k));
	setBtn("Btn_23", kvGet("PercOn"));
	setBtn("Btn_24", kvGet("VibOn"));
	refreshDisplays();
}
inline function selectLayer(s, l)
{
	local arr = LAYERS[s];
	local j = 0;
	for (j = 0; j < arr.length; j++) setBtn(arr[j].sel, j == l ? 1 : 0);
	if (s == "Piano") { LAYER.pno = l; if (isDefined(HOOK.pianoLayer)) HOOK.pianoLayer(); }
	else if (s == "Synth") { LAYER.syn = l; syncSynthPanel(); }
	else { LAYER.org = l; syncOrganPanel(); }
	updateScreens();
}
inline function applySound(t, i)
{
	local snd = soundAt(t, i);
	local keys = t == "syn" ? SYN_LAYER_P : ORG_LAYER_P;
	KV_BULK.on = true;
	for (n in keys) kvSet(n, isDefined(snd.v[n]) ? snd.v[n] : KVP_RANGE[KVP[n]][2]);
	KV_BULK.on = false;
	KVState.setValue(kvValues);
	if (t == "syn")
	{
		synSample(LAYER.syn, isDefined(snd.nord) ? snd.nord : "");
		// o som de um instrumento (i) abre o EDITAR na página dele (Voyager, Sub 37...)
		if (isDefined(snd.i) && isDefined(HOOK.synInst)) HOOK.synInst(snd.i);
		NAMES.syn[LAYER.syn] = snd.nome; NAMES.synIdx[LAYER.syn] = i; syncSynthPanel();
	}
	else { NAMES.org[LAYER.org] = snd.nome; NAMES.orgIdx[LAYER.org] = i; syncOrganPanel(); }
	saveNames();
	updateScreens();
}
inline function soundStep(t, dir)
{
	local cur = t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org];
	local n = soundCount(t);
	applySound(t, (cur + dir + n) % n);
}
// GRAVAR SOM / APAGAR SOM (no EDITAR do synth e do órgão)
// a lista dos sons mudou de tamanho: cada camada acha o seu som de novo pelo nome (as amostras
// Nord e os sons depois do que foi apagado mudam de posição)
inline function soundReindex(t)
{
	local l = 0;
	if (t == "syn") for (l = 0; l < NAMES.synIdx.length && l < NAMES.syn.length; l++) NAMES.synIdx[l] = soundFind("syn", NAMES.syn[l], NAMES.synIdx[l]);
	else for (l = 0; l < NAMES.orgIdx.length && l < NAMES.org.length; l++) NAMES.orgIdx[l] = soundFind("org", NAMES.org[l], NAMES.orgIdx[l]);
}
// "Meu synth N" com o primeiro N que ninguém usa (depois de apagar um, o número não repete)
inline function userSoundName(t)
{
	local base = t == "syn" ? "Meu synth " : "Meu orgao ";
	local n = SOUND_USER[t].length + 1;
	local usado = true;
	while (usado)
	{
		usado = false;
		for (x in SOUND_USER[t]) if (x.nome == base + fmtNum(n, 0)) usado = true;
		if (usado) n += 1;
	}
	return base + fmtNum(n, 0);
}
// devolve false se o arquivo não gravou (o som fica fora da lista, como estava)
inline function saveUserSound(t)
{
	local keys = t == "syn" ? SYN_LAYER_P : ORG_LAYER_P;
	local v = {};
	for (n in keys) v[n] = kvGet(n);
	local nome = userSoundName(t);
	local snd = {nome: nome, v: v};
	// o instrumento do EDITAR vai junto (volta na mesma página ao escolher o som)
	if (t == "syn" && isDefined(HOOK.synInstName) && HOOK.synInstName() != "") snd.i = HOOK.synInstName();
	SOUND_USER[t].push(snd);
	if (!SOUND_FILE[t].writeObject({lista: SOUND_USER[t]}))
	{
		SOUND_USER[t].removeElement(SOUND_USER[t].length - 1);
		return false;
	}
	soundReindex(t);
	local i = soundList(t).length + SOUND_USER[t].length - 1;
	if (t == "syn") { synSample(LAYER.syn, ""); NAMES.syn[LAYER.syn] = nome; NAMES.synIdx[LAYER.syn] = i; }
	else { NAMES.org[LAYER.org] = nome; NAMES.orgIdx[LAYER.org] = i; }
	saveNames();
	updateScreens();
	return true;
}
// "apagou", "fabrica" (sons de fábrica e amostras Nord não se apagam) ou "disco" (não gravou)
inline function deleteUserSound(t)
{
	local cur = t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org];
	local u = cur - soundList(t).length;
	if (u < 0 || u >= SOUND_USER[t].length) return "fabrica";
	local tirado = SOUND_USER[t][u];
	SOUND_USER[t].removeElement(u);
	if (!SOUND_FILE[t].writeObject({lista: SOUND_USER[t]}))
	{
		SOUND_USER[t].insert(u, tirado);
		return "disco";
	}
	soundReindex(t);
	applySound(t, 0);
	return "apagou";
}

inline function layerGain(s, l, v) { kvSet(s + "Layer" + LAYER_ABC[l] + "Gain", v * 1.4); }
inline function layerOn(s, l, v) { kvSet(s + "Layer" + LAYER_ABC[l] + "On", v > 0.5 ? 1 : 0); updateScreens(); }

// cada controle: id -> função que recebe o valor
const var CONTROL = {};

inline function onControl(component, value)
{
	local id = component.get("id");
	if (isDefined(LED_OF[id])) Content.getComponent(LED_OF[id]).setValue(value);
	local f = CONTROL[id];
	if (isDefined(f)) f(value);
	if (id.indexOf("Drawbar_") == 0) updateScreens();
}

// (funções com estado: HISE não captura variáveis em laço, então cada uma é escrita à parte)
CONTROL["Piano_OnOff"] = function(v) { applySection("Piano"); updateScreens(); };
CONTROL["Synth_OnOff"] = function(v) { applySection("Synth"); updateScreens(); };
CONTROL["Organ_OnOff"] = function(v) { applySection("Organ"); updateScreens(); };
CONTROL["Btn_ON_OFF_1"] = function(v) { layerOn("Piano", 0, v); };
CONTROL["Btn_ON_OFF_2"] = function(v) { layerOn("Piano", 1, v); };
CONTROL["Btn_ON_OFF_3"] = function(v) { layerOn("Synth", 0, v); };
CONTROL["Btn_ON_OFF_4"] = function(v) { layerOn("Synth", 1, v); };
CONTROL["Btn_ON_OFF_5"] = function(v) { layerOn("Synth", 2, v); };
CONTROL["Btn_ON_OFF_8"] = function(v) { layerOn("Synth", 3, v); };
CONTROL["Btn_ON_OFF_6"] = function(v) { layerOn("Organ", 0, v); };
CONTROL["Btn_ON_OFF_7"] = function(v) { layerOn("Organ", 1, v); };
CONTROL["Fader_1"] = function(v) { layerGain("Piano", 0, v); };
CONTROL["Fader_2"] = function(v) { layerGain("Piano", 1, v); };
CONTROL["Fader_3"] = function(v) { layerGain("Synth", 0, v); };
CONTROL["Fader_4"] = function(v) { layerGain("Synth", 1, v); };
CONTROL["Fader_5"] = function(v) { layerGain("Synth", 2, v); };
CONTROL["Fader_8"] = function(v) { layerGain("Synth", 3, v); };
CONTROL["Fader_6"] = function(v) { layerGain("Organ", 0, v); };
CONTROL["Fader_7"] = function(v) { layerGain("Organ", 1, v); };
CONTROL["Btn_SELECT_1"] = function(v) { selectLayer("Piano", 0); };
CONTROL["Btn_SELECT_2"] = function(v) { selectLayer("Piano", 1); };
CONTROL["Btn_SELECT_3"] = function(v) { selectLayer("Synth", 0); };
CONTROL["Btn_SELECT_4"] = function(v) { selectLayer("Synth", 1); };
CONTROL["Btn_SELECT_5"] = function(v) { selectLayer("Synth", 2); };
CONTROL["Btn_SELECT_8"] = function(v) { selectLayer("Synth", 3); };
CONTROL["Btn_SELECT_6"] = function(v) { selectLayer("Organ", 0); };
CONTROL["Btn_SELECT_7"] = function(v) { selectLayer("Organ", 1); };
// SOLO: só as seções em solo soam
inline function applySolo()
{
	local m = 0;
	if (Content.getComponent("Piano_Solo").getValue() > 0.5) m += 1;
	if (Content.getComponent("Synth_Solo").getValue() > 0.5) m += 2;
	if (Content.getComponent("Organ_Solo").getValue() > 0.5) m += 4;
	kvSet("SoloMask", m);
}
CONTROL["Piano_Solo"] = function(v) { applySolo(); };
CONTROL["Synth_Solo"] = function(v) { applySolo(); };
CONTROL["Organ_Solo"] = function(v) { applySolo(); };
// TRANSPOSE (– / +), M. EFX, PANIC, TAP do tempo, EFFECTS ON/OFF, KB HOLD, ENVELOPE dos osciladores
inline function showTranspose()
{
	local t = Math.round(kvGet("Transpose"));
	Content.getComponent("Disp_1").set("text", (t > 0 ? "+" : "") + fmtNum(t, 0));
}
CONTROL["Btn_1"] = function(v) { if (v > 0.5) { kvSet("Transpose", kvGet("Transpose") - 1); showTranspose(); } };
CONTROL["Btn_2"] = function(v) { if (v > 0.5) { kvSet("Transpose", kvGet("Transpose") + 1); showTranspose(); } };
CONTROL["Btn_3"] = function(v) { kvSet("MasterFxOn", v); };
CONTROL["Btn_4"] = function(v) { if (v > 0.5) { kvSet("Panic", (kvGet("Panic") + 1) % 1000); kvTela("Screen_1_L6", "PANIC: todas as notas soltas"); } };
const var tapTimes = [];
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

inline function showOct(s)
{
	local o = Math.round(kvGet(s + "Octave"));
	Content.getComponent(SECTION[s].oct).set("text", "OCT:" + (o > 0 ? "+" : "") + fmtNum(o, 0));
}
inline function octStep(s, dir)
{
	kvSet(s + "Octave", Math.range(kvGet(s + "Octave") + dir, -2, 2));
	showOct(s);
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
CONTROL["Btn_25"] = function(v) { kvSet("RotaryOn", v); };
CONTROL["Btn_26"] = function(v)
{
	kvSet("RotaryFast", v);
	Content.getComponent("Led_33").setValue(1 - v);
	Content.getComponent("Led_34").setValue(v);
};

// synth
CONTROL["Btn_22"] = function(v) { kvSet("FilterOn", v); };
CONTROL["Btn_19"] = function(v) { applyVib(); };
CONTROL["Btn_17"] = function(v) { arpOn = v > 0.5; applyArp(); };
CONTROL["Btn_16"] = function(v) { envPage = v > 0.5; for (id in ENV_PAGE) showDisp(id); };
CONTROL["Btn_21"] = function(v) { Content.getComponent("Btn_16").setValue(v); envPage = v > 0.5; for (id in ENV_PAGE) showDisp(id); };

// ---------- coluna de efeitos ----------
const var FX_KNOB = {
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
const var FX_BUTTON = {"Mod1_OnOff": "Mod1On", "Mod2_OnOff": "Mod2On", "AmpEq_OnOff": "AmpOn", "Comp_OnOff": "CompOn", "Delay_OnOff": "DelayOn", "Reverb_OnOff": "ReverbOn"};
const var FX_LED = {"Mod1_OnOff": "Mod1_Led", "Mod2_OnOff": "Mod2_Led", "AmpEq_OnOff": "AmpEq_Led", "Comp_OnOff": "Comp_Led", "Delay_OnOff": "Delay_Led", "Reverb_OnOff": "Reverb_Led"};
const var FOCUS = ["Focus_Master", "Focus_Piano", "Focus_Synth", "Focus_Organ"];

inline function onFxKnob(component, value)
{
	local e = FX_KNOB[component.get("id")];
	local name = fxKey(e.k);
	kvSet(name, fromNorm(e, value, KVP_RANGE[KVP[name]]));
}
// TONE do reverb: escuro / normal / claro
inline function onReverbTone(component, value)
{
	kvSet(fxKey("ReverbColor"), value < 0.33 ? 2 : (value > 0.66 ? 1 : 0));
}
inline function onFxButton(component, value)
{
	local id = component.get("id");
	Content.getComponent(FX_LED[id]).setValue(value);
	kvSet(fxKey(FX_BUTTON[id]), value);
}

// mostra na coluna os valores da cadeia em foco
inline function refreshFx()
{
	for (id in FX_KNOB)
	{
		local e = FX_KNOB[id];
		local name = fxKey(e.k);
		Content.getComponent(id).setValue(toNorm(e, kvGet(name), KVP_RANGE[KVP[name]]));
	}
	local c = kvGet(fxKey("ReverbColor"));
	Content.getComponent("Reverb_Tone").setValue(c == 2 ? 0.15 : (c == 1 ? 0.85 : 0.5));
	for (id in FX_BUTTON)
	{
		local on = kvGet(fxKey(FX_BUTTON[id]));
		Content.getComponent(id).setValue(on);
		Content.getComponent(FX_LED[id]).setValue(on);
	}
	for (id in DISP) if (isDefined(DISP[id].fx)) showDisp(id);
	showDisp("Disp_58");
	showDisp("Disp_51");
}

inline function onFocus(component, value)
{
	local id = component.get("id");
	focus = FOCUS.indexOf(id);
	for (f in FOCUS)
	{
		Content.getComponent(f).setValue(f == id ? 1 : 0);
		Content.getComponent(f + "_Led").setValue(f == id ? 1 : 0);
	}
	refreshFx();
}

for (id in FX_KNOB) { Content.getComponent(id).set("saveInPreset", false); Content.getComponent(id).setControlCallback(onFxKnob); }
Content.getComponent("Reverb_Tone").set("saveInPreset", false);
Content.getComponent("Reverb_Tone").setControlCallback(onReverbTone);
for (id in FX_BUTTON) Content.getComponent(id).setControlCallback(onFxButton);
for (f in FOCUS) Content.getComponent(f).setControlCallback(onFocus);

// TAP do delay: tempo entre os dois últimos toques
reg lastTap = 0.0;
inline function onTap(component, value)
{
	if (value < 0.5) return;
	local now = Engine.getUptime();
	local dt = now - lastTap;
	lastTap = now;
	if (dt > 0.05 && dt < 2.0) { kvSet(fxKey("DelayTime"), dt * 1000); refreshFx(); }
}
Content.getComponent("Delay_Tap").set("isMomentary", true);
Content.getComponent("Delay_Tap").setControlCallback(onTap);

// ---------- piano: escolha pela biblioteca (botões SAVE/+ e DEL/– do piano) ----------
const var PIANOS = [];
reg pianoIndex = -1;
// pianos elétricos modelados (sem arquivo): vêm primeiro na lista
const var MODELS = [
	{nome: "Rhodes Mk1 Stage", cat: "EP modelado", model: 1, path: ""},
	{nome: "Rhodes Suitcase", cat: "EP modelado", model: 2, path: ""},
	{nome: "Wurlitzer 200A", cat: "EP modelado", model: 3, path: ""},
	{nome: "Clavinet D6", cat: "EP modelado", model: 4, path: ""},
	{nome: "Yamaha CP-70", cat: "EP modelado", model: 5, path: ""},
	{nome: "Yamaha CP-80", cat: "EP modelado", model: 6, path: ""},
	{nome: "Hohner Pianet T", cat: "EP modelado", model: 7, path: ""},
	{nome: "Piano de cauda", cat: "Piano modelado", model: 8, path: ""},
	{nome: "Piano de armario", cat: "Piano modelado", model: 9, path: ""},
	{nome: "RMI Electra-Piano", cat: "Eletronico modelado", model: 10, path: ""},
	{nome: "Yamaha CP-30", cat: "Eletronico modelado", model: 11, path: ""},
	{nome: "Roland EP-30", cat: "Eletronico modelado", model: 12, path: ""}
];
// pasta dos pianos escolhida no botão PASTA NORD (fica salva em kvnord\pasta-pianos.txt);
// sem ela, usa a lista do kv-biblioteca
const var PIANO_DIR_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/pasta-pianos.txt");
inline function scanPianoDir(dir)
{
	for (w in ["*.npno", "*.sfz"])
		for (f in FileSystem.findFiles(dir, w, true))
			PIANOS.push({nome: f.toString(1), cat: "Nord", model: 0, path: f.toString(0).replace("\\", "/")});
}
// catálogo da pasta NORD que o motor grava (pianos, amostras e programas, inclusive o que está
// dentro de backups .ns4b e pacotes .ns4pbundle; ver nordlib.rs)
const var CATALOG_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/catalogo.json");
const var CAT = {pasta: "", token: "", lendo: false, programas: [], pacotes: [], erros: []};
const var NPROG = {i: 0};
inline function baseName(path)
{
	local n = path.substring(path.lastIndexOf("/") + 1, path.length);
	return n.lastIndexOf(".") > 0 ? n.substring(0, n.lastIndexOf(".")) : n;
}
// o que o programa Nord usa (para a tela do SETTINGS)
inline function nordProgramText(p)
{
	local t = "";
	local i = 0;
	for (i = 0; i < p.pianos.length; i++) if (p.pianos[i] != "") t += (t == "" ? "" : ", ") + baseName(p.pianos[i]);
	for (i = 0; i < p.amostras.length; i++) if (p.amostras[i] != "") t += (t == "" ? "" : ", ") + baseName(p.amostras[i]);
	if (p.faltando.length > 0) t += (t == "" ? "" : "  |  ") + "na pasta não tem: " + p.faltando.join(", ") + " (usa o modelo)";
	if (t == "") t = "sem lista de timbres (só o que o programa liga)";
	return t;
}
inline function loadCatalog()
{
	CAT.programas.clear();
	CAT.pacotes.clear();
	CAT.erros.clear();
	if (!isDefined(CATALOG_FILE) || !CATALOG_FILE.isFile()) return false;
	local c = CATALOG_FILE.loadAsObject();
	if (!isDefined(c) || !isDefined(c.pianos)) return false;
	CAT.pasta = c.pasta;
	for (p in c.pianos) PIANOS.push({nome: p.nome, cat: p.cat, model: 0, path: p.path});
	for (a in c.amostras) NORD_SMP.push({nome: a.nome, cat: a.cat, nord: a.path, v: {}});
	for (p in c.programas) CAT.programas.push(p);
	for (p in c.pacotes) CAT.pacotes.push(p);
	for (e in c.erros) CAT.erros.push(e);
	return PIANOS.length > MODELS.length || NORD_SMP.length > 0 || CAT.programas.length > 0;
}
inline function loadLibrary()
{
	PIANOS.clear();
	for (m in MODELS) PIANOS.push(m);
	NORD_SMP.clear();
	if (loadCatalog()) return;
	// sem catálogo (pasta ainda não lida): a pasta escolhida ou a lista do kv-biblioteca
	if (isDefined(PIANO_DIR_FILE) && PIANO_DIR_FILE.isFile())
	{
		local d = FileSystem.fromAbsolutePath(PIANO_DIR_FILE.loadAsString().trim());
		if (isDefined(d) && d.isDirectory()) { scanPianoDir(d); return; }
	}
	local f = FileSystem.fromAbsolutePath(KV_ROOT + "/Biblioteca/biblioteca.json");
	if (!isDefined(f) || !f.isFile()) return;
	local lib = f.loadAsObject();
	local base = lib.pasta.replace("\\", "/");
	for (it in lib.itens)
		if (it.destino == "Piano" && (it.formato.indexOf(".npno") != -1 || it.formato.indexOf(".sfz") != -1))
			PIANOS.push({nome: it.nome, cat: it.categoria, model: 0, path: base + "/" + it.caminho});
}
loadLibrary();

// gravações que dão voz aos pianos elétricos (como no Keyscape: o som é a gravação,
// os ajustes do EDITAR moldam). Procura na biblioteca pelo nome, na ordem de preferência.
// Índice = modelo (4 = Clavinet, que só toca a gravação com o REALISMO ligado). Sem gravação,
// toca o modelo físico.
const var EP_FILE = ["", "", "", "", "", "", ""];
const var EP_KEYS = [[], ["deep timbre", "mk i", "mk1", "ep1"], ["ideal timbre", "suitcase", "ep2"], ["wurlitzer 2", "wurlitzer", "wurli"], ["clavinet d6", "clavinet"],
	["cp70", "cp-70", "cp 70"], ["egrand 3 sml", "cp80", "cp-80", "cp 80", "egrand", "electric grand", "e-grand"]];
// nomes que não servem para o modelo (o "EGrand" genérico do CP-80 não pode pegar um CP-70)
const var EP_SKIP = [[], [], [], [], [], [], ["cp70", "cp-70", "cp 70"]];
inline function epNameOk(m, nome)
{
	for (sk in EP_SKIP[m]) if (nome.indexOf(sk) != -1) return false;
	return true;
}
inline function findEpFiles()
{
	local m = 1;
	for (m = 1; m <= 6; m++) EP_FILE[m] = "";
	for (m = 1; m <= 6; m++)
	{
		for (k in EP_KEYS[m])
		{
			if (EP_FILE[m] != "") break;
			for (p in PIANOS)
				if (p.model == 0 && (p.path.indexOf(".npno") != -1 || (m >= 5 && p.path.indexOf(".sfz") != -1)) && p.nome.toLowerCase().indexOf(k) != -1 && epNameOk(m, p.nome.toLowerCase())) { EP_FILE[m] = p.path; break; }
		}
	}
	// CP-80 sem gravação Nord: as gravações livres do Greg Sullivan (SFZ + FLAC), se estiverem
	// em C:\KV\KVStage\CP80 (github.com/sfzinstruments/GregSullivan.E-Pianos, pasta CP80)
	local cp = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/CP80/CP80.sfz");
	if (EP_FILE[6] == "" && isDefined(cp) && cp.isFile()) EP_FILE[6] = cp.toString(0).replace("\\", "/");
}
findEpFiles();



inline function showPiano(name, cat)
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
// (ABERTO = o último arquivo pedido ao motor em cada lugar: ao trocar de programa, o que já está
// aberto não é lido de novo do disco)
const var PIANO_A_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/piano-a.txt");
inline function loadPianoPath(path)
{
	if (!NORD_IMPORT.on)
	{
		PIANO_A_FILE.writeString(path);
		ABERTO.pnoA = path;
	}
	kvSend(path);
	pianoPathSet(path);
}
// abre as gravações, uma de cada vez (o motor lê o pedido em piano.txt)
reg epLoadStep = 0;
const var EpLoadTimer = Engine.createTimerObject();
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
reg scanWait = 0;
const var ScanTimer = Engine.createTimerObject();
inline function nordFolderSetting()
{
	if (isDefined(PIANO_DIR_FILE) && PIANO_DIR_FILE.isFile()) return PIANO_DIR_FILE.loadAsString().trim();
	return "";
}
inline function nordScan()
{
	CAT.token = "t" + Math.randInt(100000, 999999);
	CAT.lendo = true;
	scanWait = 0;
	kvSend("SCAN|" + CAT.token + "|" + nordFolderSetting());
	kvTela("Screen_1_L6", "Pasta NORD: lendo...");
	if (isDefined(HOOK.catalog)) HOOK.catalog();
	ScanTimer.startTimer(500);
}
inline function catalogReady()
{
	local oldEp = [];
	for (e in EP_FILE) oldEp.push(e);
	loadLibrary();
	findEpFiles();
	// gravações dos pianos elétricos: abre de novo só se mudaram
	local changed = false;
	local m = 0;
	for (m = 0; m < EP_FILE.length; m++) if (EP_FILE[m] != oldEp[m]) changed = true;
	if (changed) { epLoadStep = 0; EpLoadTimer.startTimer(1500); }
	// o piano que está tocando continua escolhido (acha a posição dele na lista nova)
	if (pianoIndex >= MODELS.length || pianoIndex >= PIANOS.length) pianoIndex = -1;
	if (isDefined(HOOK.pianoResync)) HOOK.pianoResync();
	local t = "NORD: " + fmtNum(PIANOS.length - MODELS.length, 0) + " pianos, " + fmtNum(NORD_SMP.length, 0) + " amostras, "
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
inline function loadPianoB(path)
{
	NAMES.pnoBPath = path;
	saveNames();
	if (!NORD_IMPORT.on) ABERTO.pnoB = path;
	kvSend("PB|" + path);
}
const var PianoTimer = Engine.createTimerObject();
// camadas à espera do carregamento: dá para mexer na A e escolher a B antes de o tempo acabar
const var PNO_PEND = {a: false, b: false};
PianoTimer.setTimerCallback(function()
{
	this.stopTimer();
	// camada B: outro piano de amostras
	if (PNO_PEND.b && NAMES.pnoBIdx >= 0 && NAMES.pnoBIdx < PIANOS.length) loadPianoB(PIANOS[NAMES.pnoBIdx].path);
	PNO_PEND.b = false;
	if (!PNO_PEND.a) return;
	PNO_PEND.a = false;
	if (pianoIndex < 0 || pianoIndex >= PIANOS.length) return;
	var p = PIANOS[pianoIndex];
	kvSet("PianoModel", p.model);
	irRecall("Piano");
	if (p.model == 0) loadPianoPath(p.path);
});
// camada B do piano: só pianos de amostras (os modelados ficam na camada A)
inline function pianoBStep(dir)
{
	local n = PIANOS.length;
	local i = NAMES.pnoBIdx;
	local tries = 0;
	for (tries = 0; tries < n; tries++)
	{
		i = (i + dir + n) % n;
		if (PIANOS[i].model == 0) break;
	}
	if (PIANOS[i].model != 0) { kvTela("Screen_2_L3", "sem pianos de amostras"); return; }
	NAMES.pnoBIdx = i;
	showPiano(PIANOS[i].nome, PIANOS[i].cat);
	kvTela("Screen_2_L3", "Camada B   " + fmtNum(i + 1, 0) + " / " + fmtNum(n, 0));
	PNO_PEND.b = true;
	PianoTimer.startTimer(700);
}
HOOK.pianoLayer = function()
{
	if (LAYER.pno == 1)
	{
		var ib = NAMES.pnoBIdx;
		var tem = ib >= 0 && ib < PIANOS.length && PIANOS[ib].nome == NAMES.pnoB;
		kvTela("Screen_2_L1", "<  " + (tem ? PIANOS[ib].cat : "Camada B") + "  >");
		kvTela("Screen_2_L2", "<  " + (NAMES.pnoB == "" ? "escolha com SAVE/+" : NAMES.pnoB) + "  >");
		kvTela("Screen_2_L3", "Camada B" + (tem ? "   " + fmtNum(ib + 1, 0) + " / " + fmtNum(PIANOS.length, 0) : ""));
	}
	else if (pianoIndex >= 0)
	{
		kvTela("Screen_2_L1", "<  " + PIANOS[pianoIndex].cat + "  >");
		kvTela("Screen_2_L2", "<  " + PIANOS[pianoIndex].nome + "  >");
		kvTela("Screen_2_L3", "Camada A   " + fmtNum(pianoIndex + 1, 0) + " / " + fmtNum(PIANOS.length, 0));
	}
	else if (NAMES.pnoA != "")
	{
		// o programa pede um piano que não está na lista da pasta NORD
		kvTela("Screen_2_L1", "<  Camada A  >");
		kvTela("Screen_2_L2", "<  " + NAMES.pnoA + "  >");
		kvTela("Screen_2_L3", "fora da pasta NORD");
	}
};
// acha na lista os pianos que estão valendo (depois de abrir um programa ou de ler a pasta de novo)
inline function pianoResync()
{
	local m = Math.round(kvGet("PianoModel"));
	local cur = NAMES.pnoAPath;
	local j = 0;
	PNO_PEND.a = false;
	PNO_PEND.b = false;
	if (m > 0) pianoIndex = m <= MODELS.length ? m - 1 : -1;
	else if (cur != "")
	{
		pianoIndex = -1;
		for (j = 0; j < PIANOS.length; j++) if (PIANOS[j].model == 0 && PIANOS[j].path == cur) pianoIndex = j;
	}
	if (pianoIndex >= 0 && (m > 0 || cur != "")) NAMES.pnoA = PIANOS[pianoIndex].nome;
	if (NAMES.pnoBPath != "")
	{
		NAMES.pnoBIdx = -1;
		for (j = 0; j < PIANOS.length; j++) if (PIANOS[j].model == 0 && PIANOS[j].path == NAMES.pnoBPath) NAMES.pnoBIdx = j;
	}
}
HOOK.pianoResync = function() { pianoResync(); };
// o painel inteiro mostra o que está valendo: usado ao abrir um programa e quando a BOUTIQUE ou o
// EDITAR mudam um ajuste que também tem botão, knob ou visor no STAGE
inline function syncPainel()
{
	local arr = [];
	local j = 0;
	for (sn in LAYERS)
	{
		arr = LAYERS[sn];
		for (j = 0; j < arr.length; j++)
		{
			Content.getComponent(arr[j].f).setValue(kvGet(sn + "Layer" + LAYER_ABC[j] + "Gain") / 1.4);
			setBtn(arr[j].on, kvGet(sn + "Layer" + LAYER_ABC[j] + "On"));
		}
		setBtn(SECTION[sn].on, kvGet(sn + "On"));
		Content.getComponent(SECTION[sn].pan).setValue((kvGet(sn + "Pan") + 1) / 2);
		showOct(sn);
	}
	local sm = Math.round(kvGet("SoloMask"));
	setBtn("Piano_Solo", sm % 2);
	setBtn("Synth_Solo", Math.floor(sm / 2) % 2);
	setBtn("Organ_Solo", Math.floor(sm / 4) % 2);
	setBtn("Btn_3", kvGet("MasterFxOn"));
	setBtn("Btn_27", kvGet("EffectsOn"));
	setBtn("Btn_18", kvGet("ArpHold"));
	setBtn("Btn_20", kvGet("OscEnvOn"));
	setBtn("Btn_25", kvGet("RotaryOn"));
	setBtn("Btn_26", kvGet("RotaryFast"));
	Content.getComponent("Led_33").setValue(1 - kvGet("RotaryFast"));
	Content.getComponent("Led_34").setValue(kvGet("RotaryFast"));
	Content.getComponent("MasterLevel").setValue(kvGet("MasterGain") / 1.5);
	showTranspose();
	syncSynthPanel();
	syncOrganPanel();
	refreshFx();
	HOOK.pianoLayer();
	updateScreens();
}

inline function pianoStep(dir)
{
	if (PIANOS.length == 0) { kvTela("Screen_2_L3", "biblioteca vazia"); return; }
	if (LAYER.pno == 1) { pianoBStep(dir); return; }
	pianoIndex = (pianoIndex + dir + PIANOS.length) % PIANOS.length;
	showPiano(PIANOS[pianoIndex].nome, PIANOS[pianoIndex].cat);
	kvTela("Screen_2_L3", "Camada A   " + fmtNum(pianoIndex + 1, 0) + " / " + fmtNum(PIANOS.length, 0));
	PNO_PEND.a = true;
	PianoTimer.startTimer(700);
}
CONTROL["Btn_SAVE_1"] = function(v) { if (v > 0.5) pianoStep(1); };
CONTROL["Btn_DEL_1"] = function(v) { if (v > 0.5) pianoStep(-1); };
CONTROL["Btn_SAVE_2"] = function(v) { if (v > 0.5) soundStep("syn", 1); };
CONTROL["Btn_DEL_2"] = function(v) { if (v > 0.5) soundStep("syn", -1); };
CONTROL["Btn_SAVE_3"] = function(v) { if (v > 0.5) soundStep("org", 1); };
CONTROL["Btn_DEL_3"] = function(v) { if (v > 0.5) soundStep("org", -1); };

for (id in ["Btn_SAVE_1", "Btn_DEL_1", "Btn_SAVE_2", "Btn_DEL_2", "Btn_SAVE_3", "Btn_DEL_3", "Btn_1", "Btn_2", "Btn_4", "Btn_5", "Btn_OctDown_1", "Btn_OctUp_1", "Btn_OctDown_2", "Btn_OctUp_2", "Btn_OctDown_3", "Btn_OctUp_3"])
	Content.getComponent(id).set("isMomentary", true);

for (id in CONTROL)
{
	Content.getComponent(id).set("saveInPreset", false);
	Content.getComponent(id).setControlCallback(onControl);
}

// ---------- aplica tudo / restaura o preset ----------
inline function pushAll()
{
	local j = 0;
	for (j = 0; j < KV_N; j++) KV.setAttribute(j + KVP_OFFSET, kvValues[j]);
	KVState.setValue(kvValues);
}

// valores iniciais: os do painel (posição dos controles desenhados)
inline function initFromPanel()
{
	// (os momentâneos e os SELECT não entram: SELECT começa na camada A)
	for (id in CONTROL)
		if (id.indexOf("Btn_Oct") == -1 && id.indexOf("Btn_SAVE_") == -1 && id.indexOf("Btn_DEL_") == -1
			&& id.indexOf("Btn_SELECT_") == -1 && id != "Btn_1" && id != "Btn_2" && id != "Btn_4" && id != "Btn_5")
			CONTROL[id](Content.getComponent(id).getValue());
	selectLayer("Piano", 0);
	selectLayer("Synth", 0);
	selectLayer("Organ", 0);
	// o desenho começa com o synth e o órgão ligados; o piano liga quando houver arquivo
	kvSet("Analog", 0.5);
	syncPainel();
}

// ajustes do SETTINGS: ficam no arquivo de ajustes, não nos presets (trocar de preset não os muda)
const var SET_PARAMS = ["MidiMulti", "MidiChPiano", "MidiChSynth", "MidiChOrgan", "AcceptSustain", "AcceptPbMod", "AcceptAftertouch", "AcceptExpression", "VocMicInput", "VocMicGain", "OutputBoost", "Realism"];
// MONO e GRAVE MONO (0.36.0) dependem do PA, não do som: valem para todos os programas, como a SAIDA
if (isDefined(KVP["MasterMonoOn"])) { SET_PARAMS.push("MasterMonoOn"); SET_PARAMS.push("MasterBassMonoHz"); }
const var SET_KEEP = [];

// ---------- MARCAS DE ALTERAÇÃO (*) ----------
// Depois de abrir ou gravar um programa, o KV guarda uma foto dos ajustes e do que cada camada
// toca. A cada 250 ms compara com a foto e marca o que mudou:
// - nome do programa (tela PROGRAM, linha 2): um * por seção mudada (*** = as três);
// - linhas Piano / Synth / Organ da tela PROGRAM: um * por camada mudada (ou um, se só mudou
//   algo da seção toda, como ligar/desligar ou os efeitos dela);
// - nome do som da camada escolhida na tela de cada seção: * quando aquela camada mudou.
// Conta como mudança: ligar/desligar a seção ou a camada, trocar o som/instrumento ou mexer em
// qualquer ajuste dela. Master, TRANSPOSE, tempo e os ajustes do SETTINGS não contam.
// As marcas somem ao abrir (inclusive LOAD) ou gravar (STORE / SAVE PROG).
// seção de cada parâmetro (0 piano, 1 synth, 2 órgão, -1 não conta) e a camada (0..3 = A..D,
// -1 = a seção toda)
const var MK_SEC = [];
const var MK_LAY = [];
const var MK_SKIP = ["Transpose", "SoloMask", "EffectsOn", "Panic", "TempoBpm", "OversampleMode", "SynthFilterQuality"];
inline function mkUpper(n, i)
{
	local c = n.substring(i, i + 1);
	return c != "" && c != c.toLowerCase();
}
inline function mkClass(n)
{
	if (MK_SKIP.indexOf(n) >= 0 || SET_PARAMS.indexOf(n) >= 0 || n.indexOf("Reserved") >= 0
		|| n.indexOf("Master") == 0 || n.indexOf("Tape") == 0 || n.indexOf("Trafo") == 0) return [-1, -1];
	// camadas B, C e D do synth e B do órgão (os ajustes do som)
	if (n.indexOf("SynB") == 0) return [1, 1];
	if (n.indexOf("SynC") == 0) return [1, 2];
	if (n.indexOf("SynD") == 0) return [1, 3];
	if (n.indexOf("OrgB") == 0) return [2, 1];
	// camada A (os mesmos nomes sem prefixo)
	if (isDefined(SYN_LAYER_P[n])) return [1, 0];
	if (isDefined(ORG_LAYER_P[n])) return [2, 0];
	local secs = ["Piano", "Synth", "Organ"];
	local s = 0;
	for (s = 0; s < 3; s++)
	{
		local sn = secs[s];
		// liga e volume de cada camada: PianoLayerAOn, SynthLayerCGain...
		if (n.indexOf(sn + "Layer") == 0) return [s, LAYER_ABC.indexOf(n.substring(sn.length + 5, sn.length + 6))];
		// efeitos de cada camada: PianoBMod1On, SynthDReverbMix... (PianoBass e PianoBodyIR são da seção)
		if (n.indexOf(sn) == 0 && n.length > sn.length + 1 && mkUpper(n, sn.length + 1))
		{
			local li = LAYER_ABC.indexOf(n.substring(sn.length, sn.length + 1));
			if (li > 0) return [s, li];
		}
		if (n.indexOf(sn) == 0) return [s, -1];
	}
	if (n.indexOf("Ep") == 0 || n.indexOf("Clav") == 0) return [0, -1];
	if (n.indexOf("Voc") == 0 || n.indexOf("Arp") == 0 || n.indexOf("Vib") == 0 || n == "OscEnvOn") return [1, -1];
	if (n.indexOf("Rotary") == 0 || n.indexOf("Leslie") == 0) return [2, -1];
	return [-1, -1];
}
inline function mkBuild()
{
	local j = 0;
	for (j = 0; j < KV_N; j++) { MK_SEC.push(-1); MK_LAY.push(-1); }
	for (k in KVP)
	{
		j = KVP[k] - KVP_OFFSET;
		if (j < 0 || j >= KV_N) continue;
		local c = mkClass(k);
		MK_SEC[j] = c[0];
		MK_LAY[j] = c[1];
	}
}
mkBuild();
// foto: base = valores, bnames = o que cada camada toca; settle = toques do timer em que a foto
// ainda acompanha o estado (o que termina de abrir logo depois do preset não vira marca)
const var MK = {base: [], bnames: [], settle: 0, sig: "", sec: [0, 0, 0], lay: [[0, 0], [0, 0, 0, 0], [0, 0]]};
inline function mkNames()
{
	local smp = isDefined(NAMES.synSmp) ? NAMES.synSmp : ["", "", "", ""];
	local sy = [];
	local l = 0;
	for (l = 0; l < 4; l++) sy.push((l < NAMES.syn.length ? NAMES.syn[l] : "") + "|" + (l < smp.length ? smp[l] : ""));
	return [[NAMES.pnoA, NAMES.pnoB], sy, [NAMES.org[0], NAMES.org[1]]];
}
inline function mkSnap()
{
	local j = 0;
	MK.base.clear();
	for (j = 0; j < KV_N; j++) MK.base.push(kvValues[j]);
	MK.bnames = mkNames();
}
// abriu ou gravou: tira a foto agora e por mais 3 toques (750 ms)
inline function mkStart()
{
	mkSnap();
	MK.settle = 3;
}

// Estado gravado numa versão antiga, com os ajustes das camadas em outra ordem (o projeto do HISE no PC tem um, e ele
// vai dentro do .exe): os valores caem no ajuste errado, como CORTE 0 e FORMA 6. Nenhum programa gravado certo tem valor
// fora da faixa, então a camada que tiver algum volta inteira ao padrão de fábrica.
inline function camadaEmOrdem(prefixo, nomes)
{
	local ruim = false;
	local p = 0;
	for (n in nomes)
	{
		p = KVP[prefixo + n];
		if (isDefined(p) && (kvValues[p - KVP_OFFSET] < KVP_RANGE[p][0] - 0.0001 || kvValues[p - KVP_OFFSET] > KVP_RANGE[p][1] + 0.0001)) ruim = true;
	}
	if (!ruim) return;
	for (n in nomes)
	{
		p = KVP[prefixo + n];
		if (isDefined(p)) kvValues[p - KVP_OFFSET] = KVP_RANGE[p][2];
	}
}

inline function onState(component, value)
{
	if (!isDefined(value) || !Array.isArray(value) || value.length < 200) return;
	local j = 0;
	SET_KEEP.clear();
	for (k in SET_PARAMS) SET_KEEP.push(kvGet(k));
	// presets antigos (200 valores): os ajustes finos novos ficam no padrão
	for (j = 0; j < KV_N; j++) kvValues[j] = j < value.length ? value[j] : KVP_RANGE[j + KVP_OFFSET][2];
	camadaEmOrdem("SynB", SYN_LAYER_P);
	camadaEmOrdem("SynC", SYN_LAYER_P);
	camadaEmOrdem("SynD", SYN_LAYER_P);
	camadaEmOrdem("OrgB", ORG_LAYER_P);
	// antes das camadas o fader mexia no volume da seção: passa para a camada A
	for (sn in ["Piano", "Synth", "Organ"])
	{
		if (value.length < 410) kvValues[KVP[sn + "LayerAGain"] - KVP_OFFSET] = kvValues[KVP[sn + "Gain"] - KVP_OFFSET];
		kvValues[KVP[sn + "Gain"] - KVP_OFFSET] = 1.0;
	}
	for (j = 0; j < SET_PARAMS.length; j++) kvValues[KVP[SET_PARAMS[j]] - KVP_OFFSET] = SET_KEEP[j];
	pushAll();
	LAYER.pno = 0; LAYER.syn = 0; LAYER.org = 0;
	for (j = 1; j < 4; j++) FX_SEL[j] = kvGet(FX_CHAIN[j] + "FxLayers") > 0.5 ? 1 : 0;
	// os controles do painel mostram o que foi restaurado
	pianoResync();
	selectLayer("Piano", 0);
	selectLayer("Synth", 0);
	selectLayer("Organ", 0);
	syncPainel();
	mkStart();
}
KVState.setControlCallback(onState);
// nomes do que cada camada toca (e o piano da camada B) voltam com o preset
inline function onNames(component, value)
{
	if (!isDefined(value) || !isDefined(value.syn)) return;
	// presets antigos não têm synSmp: as camadas voltam para o motor do synth
	local smp = isDefined(value.synSmp) ? value.synSmp : ["", "", "", ""];
	// a versão do programa fica à parte: o próximo SAVE grava a versão deste KV Stage
	PRESET_VER.lida = isDefined(value.ver) ? "" + value.ver : "";
	for (key in value) if (key != "synSmp" && key != "ver") NAMES[key] = value[key];
	NAMES.ver = Engine.getVersion();
	// programas de antes da 0.34.0 não têm vagas de arpejo
	if (!isDefined(value.arpv)) NAMES.arpv = arpVagasVazias();
	// programas de antes da 0.36.3 perdiam o piano da camada A
	if (!isDefined(value.pnoAPath)) NAMES.pnoAPath = "";
	// presets de antes da camada D: 3 camadas
	while (NAMES.syn.length < 4) NAMES.syn.push("Synth Init");
	while (NAMES.synIdx.length < 4) NAMES.synIdx.push(0);
	local l = 0;
	// a posição gravada pode ter mudado (lista de fábrica maior): acha o som pelo nome
	for (l = 0; l < 4; l++) NAMES.synIdx[l] = soundFind("syn", NAMES.syn[l], NAMES.synIdx[l]);
	for (l = 0; l < NAMES.org.length && l < NAMES.orgIdx.length; l++) NAMES.orgIdx[l] = soundFind("org", NAMES.org[l], NAMES.orgIdx[l]);
	for (l = 0; l < 4; l++)
	{
		NAMES.synSmp[l] = ABERTO.smp[l];
		synSample(l, l < smp.length ? smp[l] : "");
	}
	if (NAMES.pnoAPath != "" && NAMES.pnoAPath != ABERTO.pnoA) loadPianoPath(NAMES.pnoAPath);
	if (NAMES.pnoBPath != "" && NAMES.pnoBPath != ABERTO.pnoB) loadPianoB(NAMES.pnoBPath);
	saveNames();
	pianoResync();
	HOOK.pianoLayer();
	mkStart();
	updateScreens();
	// (showProgram fica mais adiante, com os programas)
	if (presetVerAviso() != "" && isDefined(HOOK.progMsg)) HOOK.progMsg(presetVerAviso());
}
KVNames.setControlCallback(onNames);

const var FmNamesTimer = Engine.createTimerObject();
FmNamesTimer.setTimerCallback(function()
{
	this.stopTimer();
	var f = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/fm-nomes.txt");
	if (isDefined(f) && f.isFile())
	{
		FM_NAMES.clear();
		// (linhas vazias contam: a posição é o número da voz)
		var txt = f.loadAsString();
		var lines = isDefined(txt) && txt.length > 0 ? txt.split("\n") : [];
		if (Array.isArray(lines)) for (n in lines) FM_NAMES.push(n.trim());
	}
	showFmName();
	showDisp("Disp_33");
});

inline function loadFmBanks()
{
	local list = "";
	local dir = FileSystem.fromAbsolutePath(KV_ROOT + "/Biblioteca/DX7");
	if (isDefined(dir) && dir.isDirectory())
	{
		local files = FileSystem.findFiles(dir, "*.syx", true);
		for (f in files) list += f.toString(0) + "\n";
	}
	FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/fm.txt").writeString(list);
	KV.setAttribute(1, Math.randInt(1, 999));
	FmNamesTimer.startTimer(400);
}

// ---------- EDITAR: uma página própria para cada módulo (o painel continua igual) ----------
// O EDITAR de cada seção abre só a página daquele módulo, por cima, no topo (1170 x 700; os
// efeitos à direita continuam à vista): ajustes finos em blocos, os efeitos do módulo e o
// AMP / MICROFONE dele. O EDITAR do PIANO abre Piano, Piano elétrico ou Clavinet conforme o
// timbre. MASTER (fita, transformador, calor) abre pelo botão MASTER de cada página.
// Tudo fica salvo no preset.
const var EDIT_PAGES = {
	"piano": [
		["PianoRelease", "RELEASE"], ["PianoSustain", "CAUDA"], ["PianoReleaseNoise", "SOM SOLTURA"],
		["PianoResonance", "RESSONANCIA"], ["PianoSoundboard", "TAMPO"], ["PianoPedalNoise", "RUIDO PEDAL"],
		["PianoWidth", "ESTEREO"], ["PianoBassMono", "GRAVE CENTRO"],
		["PianoWarmth", "CALOR"], ["PianoWarmthChar", "TIPO DE CALOR", 1], ["MasterWarmth", "CALOR MASTER"]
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
		["OrganWarmth", "CALOR"], ["OrganWarmthChar", "TIPO DE CALOR", 1],
		["LeslieSlow", "LENTO"], ["LeslieFast", "RAPIDO"], ["LeslieAccel", "ACELERACAO"], ["LeslieBalance", "CORNETA/TAMBOR"],
		["LeslieMics", "MICROFONES"], ["RotaryDrive", "SATURACAO"]
	],
	// SYNTH: a página do som é por instrumento (SYN_INST, mais abaixo); esta é a SAIDA do synth
	"synthx": [
		["Analog", "ANALOGICO"], ["SynthWarmth", "CALOR"], ["SynthWarmthChar", "TIPO DE CALOR", 1],
		["FmBright", "FM BRILHO"], ["FmGrain", "FM GRAO"],
		["SynthPolyphony", "POLIFONIA", 1],
		["VocOn", "LIGA", 1], ["VocSourceMode", "FONTE", 1], ["VocVowel", "VOGAL"], ["VocBands", "BANDAS", 1],
		["VocFormant", "FORMANTE"], ["VocSibilance", "SIBILANCIA"], ["VocResponse", "RESPOSTA"], ["VocMix", "MISTURA"]
	],
	// CLASSICOS: o que os synths de época têm a mais (DETUNE do unison, envelope do filtro,
	// 2º oscilador, anel do CS-80, acento do 303...); vale para a camada em edição
	"synthc": [
		["UniDetune", "DETUNE UNISON"], ["FineTune", "AFINACAO FINA"],
		["FEnvOn", "ENV PROPRIO", 1], ["FEnvAttack", "ATTACK"], ["FEnvDecay", "DECAY"], ["FEnvSustain", "SUSTAIN"],
		["FEnvRelease", "RELEASE"], ["FEnvInvertOn", "INVERTIDO", 1],
		["KeyTrack", "TECLADO"], ["VelFilter", "FORCA NO FILTRO"], ["FilterDrive", "DRIVE"], ["HpCutoff", "PASSA-ALTAS"], ["HpRes", "RES PASSA-ALTAS"],
		["RingDepth", "ANEL"], ["RingSpeed", "VELOCIDADE"], ["RingEnv", "ENV NO ANEL"],
		["Osc2Level", "OSC 2 NIVEL"], ["Osc2Waveform", "OSC 2 FORMA", 1], ["Osc2Pitch", "OSC 2 SEMITONS", 1], ["Osc2Detune", "OSC 2 CENTS"],
		["SubLevel", "SUB OSC"], ["NoiseLevel", "RUIDO"], ["EnvOscCtrl", "ENV NO OSC CTRL"],
		["VelAmp", "FORCA NO VOLUME"], ["Accent", "ACENTO 303"], ["GlideMode", "GLIDE", 1], ["NotePrioMode", "PRIORIDADE", 1]
	],
	// MORPH / ARPEJO: o arpejador seguindo o TEMPO e o MORPH (a roda, o aftertouch e o pedal
	// de expressão movem vários ajustes ao mesmo tempo; 0 = não move, + abre, - fecha)
	"synthm": [
		["ArpSyncMode", "NO TEMPO", 1],
		["MorphWheelCutoff", "CORTE"], ["MorphWheelRes", "RESSONANCIA"], ["MorphWheelCtrl", "OSC CTRL"], ["MorphWheelFEnv", "ENV FILTRO"], ["MorphWheelLfo", "LFO"], ["MorphWheelVol", "VOLUME"],
		["MorphAtCutoff", "CORTE"], ["MorphAtRes", "RESSONANCIA"], ["MorphAtCtrl", "OSC CTRL"], ["MorphAtFEnv", "ENV FILTRO"], ["MorphAtLfo", "LFO"], ["MorphAtVol", "VOLUME"],
		["MorphPedalCutoff", "CORTE"], ["MorphPedalRes", "RESSONANCIA"], ["MorphPedalCtrl", "OSC CTRL"], ["MorphPedalFEnv", "ENV FILTRO"], ["MorphPedalLfo", "LFO"], ["MorphPedalVol", "VOLUME"]
	],
	// MASTER: fita (estilo Studer/Ampex), transformador estilo Neve e o CALOR do master
	"master": [
		["TapeOn", "FITA", 1], ["TapeSpeedMode", "VELOCIDADE", 1], ["TapeDrive", "NIVEL FITA"], ["TapeMix", "MISTURA"],
		["TrafoOn", "TRAFO NEVE", 1], ["TrafoDrive", "DRIVE"], ["MasterWarmth", "CALOR MASTER"]
	]
};
// blocos de cada página: [nome, quantos itens da lista, tipo]  (tipo: "k" knob, "r" chave do D6, "m" régua MUTE)
const var EDIT_GROUPS = {
	"piano": [["SOLTURA", 3, "k"], ["CORPO", 3, "k"], ["IMAGEM", 2, "k"], ["CALOR", 3, "k"]],
	"ep": [["MARTELO E CAPTADOR", 4, "k"], ["DINAMICA", 4, "k"], ["TOM", 3, "k"], ["CALOR", 1, "k"]],
	"clav": [["TOM", 4, "r"], ["CAPTADORES", 2, "r"], ["MUTE", 1, "m"], ["AJUSTES DO MODELO", 6, "k"]],
	"organ": [["RODA DE TONS", 2, "k"], ["PERCUSSAO", 2, "k"], ["CALOR", 2, "k"], ["LESLIE", 6, "k"]],
	"synthx": [["CARATER", 3, "k"], ["FM", 2, "k"], ["DESEMPENHO", 1, "k"], ["VOCODER", 8, "k"]],
	"synthc": [["UNISON", 2, "k"], ["ENVELOPE DO FILTRO", 6, "k"], ["FILTRO", 5, "k"], ["ANEL (CS-80)", 3, "k"],
		["OSCILADORES", 7, "k"], ["TOQUE E VOZ", 4, "k"]],
	"synthm": [["ARPEJO", 1, "k"], ["MORPH: RODA", 6, "k"], ["MORPH: AFTERTOUCH", 6, "k"], ["MORPH: PEDAL", 6, "k"]],
	"master": [["FITA", 4, "k"], ["TRANSFORMADOR", 2, "k"], ["CALOR", 1, "k"]]
};
// SOBREAMOSTRAGEM (0 desligada, 1 econômica, 2 máxima), quando o parâmetro existe: vale para o
// motor todo (DRIVE e saída do synth, motores FM/PD, válvula do AMP, pré do órgão)
if (isDefined(KVP["OversampleMode"]))
{
	EDIT_PAGES["master"].push(["OversampleMode", "SOBREAMOSTRAGEM", 1]);
	EDIT_GROUPS["master"].push(["QUALIDADE", 1, "k"]);
}
// MONO e GRAVE MONO do master (desligados por padrão), quando os parâmetros existem: para mesa
// ou PA que só pega um cabo; o GRAVE MONO junta só o grave abaixo da frequência (0 = desligado)
if (isDefined(KVP["MasterMonoOn"]))
{
	EDIT_PAGES["master"].push(["MasterMonoOn", "MONO", 1]);
	EDIT_PAGES["master"].push(["MasterBassMonoHz", "GRAVE MONO", 1]);
	EDIT_GROUPS["master"].push(["MONO", 2, "k"]);
}
// FILTRO LEVE/ALTA/FIEL do synth, quando o parâmetro existe (motores dos clássicos)
if (isDefined(KVP["SynthFilterQuality"]))
{
	EDIT_PAGES["synthx"].insert(3, ["SynthFilterQuality", "QUALIDADE FILTRO", 1]);
	EDIT_GROUPS["synthx"][0][1] = 4;
}
// TOLERANCIA DAS VOZES do synth (0 = todas iguais), quando o parâmetro existe: cada placa de
// voz com a sua pequena diferença de afinação, corte, envelope e volume, como num synth de verdade
if (isDefined(KVP["SynthVoiceTolerance"]))
{
	EDIT_PAGES["synthx"].insert(1, ["SynthVoiceTolerance", "TOLERANCIA VOZES"]);
	EDIT_GROUPS["synthx"][0][1] = EDIT_GROUPS["synthx"][0][1] + 1;
}
// ANO / MODELO dos pianos elétricos (Rhodes, Wurlitzer, Clavinet), quando o parâmetro existe
if (isDefined(KVP["RhodesVariant"]))
{
	EDIT_PAGES["ep"].insert(0, ["WurliVariant", "WURLITZER", 1]);
	EDIT_PAGES["ep"].insert(0, ["RhodesVariant", "RHODES", 1]);
	EDIT_GROUPS["ep"].insert(0, ["ANO / MODELO", 2, "k"]);
	EDIT_PAGES["clav"].push(["ClavVariant", "CLAVINET", 1]);
	EDIT_GROUPS["clav"].push(["MODELO", 1, "k"]);
}
const var EDIT_TITLES = {"piano": "PIANO", "ep": "PIANO ELETRICO", "clav": "CLAVINET D6", "organ": "ORGAO B3 / LESLIE", "synth": "SYNTH", "synthx": "SYNTH - SAIDA", "synthc": "SYNTH - CLASSICOS", "synthm": "SYNTH - MORPH / ARPEJO", "master": "MASTER"};
const var EDIT_SUBS = {
	"piano": "Piano acustico escolhido no painel. Arraste para ajustar, duplo clique volta ao original.",
	"ep": "Gravacao Nord + modelagem para o ajuste fino. Arraste para ajustar, duplo clique volta ao original.",
	"clav": "Chaves do painel original do D6, regua MUTE e os ajustes do modelo.",
	"organ": "Roda de tons, percussao e a caixa Leslie.",
	"synth": "",
	"synthx": "Carater analogico, FM, desempenho e o vocoder (mic: entrada e ganho no SETTINGS).",
	"synthc": "Unison, envelope do filtro, 2o oscilador, anel do CS-80 e acento do 303 da camada em edicao.",
	"synthm": "Arpejo no TEMPO (LIVRE usa o RATE) e MORPH: quanto a roda, o aftertouch e o pedal movem cada ajuste.",
	"master": "Saida geral do KV Stage: fita, transformador e calor, depois dos efeitos. QUALIDADE: menos serrilhado nas notas agudas (ECO gasta pouco, MAX gasta bastante CPU)."
};
// AMP (pré -> amplificador -> microfone) de cada seção, no conceito do Keyscape / Rhodes Vari-Amp
const var AMP_FIELDS = [
	["RigOn", "LIGADO", 1], ["RigPreType", "TIPO", 1], ["RigPreDrive", "DRIVE"], ["RigPreTone", "TOM"],
	["RigPreMix", "MISTURA"], ["RigAmpType", "TIPO", 1], ["RigAmpGain", "GANHO"], ["RigAmpMix", "MISTURA"],
	["RigMicType", "TIPO", 1], ["RigMicPos", "CENTRO/BORDA"], ["RigMicMix", "MISTURA"], ["RigLevel", "VOLUME"]
];
// blocos do AMP na página: [nome, índices em AMP_FIELDS]
const var AMP_GROUPS = [["PRE", [1, 2, 3, 4]], ["AMPLIFICADOR", [5, 6, 7]], ["MICROFONE", [8, 9, 10]], ["SAIDA", [0, 11]]];
const var AMP_PRE_NAMES = ["Desligado", "Suitcase 79", "Suitcase 82", "Palco passivo", "Hot Rod", "Valvula 12AX7", "Transistor"];
const var AMP_CAB_NAMES = ["Desligado", "Gabinete Suitcase", "Britanico 30W", "Americano limpo", "Duo valvulado", "Combo transistor", "PA limpo"];
const var AMP_MIC_NAMES = ["Linha (sem mic)", "Dinamico", "Condensador", "Fita"];
// presets de fábrica: [ligado, pre, drive, tom, mistura, amp, ganho, mistura, mic, posição, mistura, volume]
const var AMP_FACTORY = [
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
const var AMP_USER_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/amp-presets.json");
const var AMP_USER = [];
inline function ampLoadUser()
{
	if (!isDefined(AMP_USER_FILE) || !AMP_USER_FILE.isFile()) return;
	local o = AMP_USER_FILE.loadAsObject();
	if (isDefined(o) && isDefined(o.lista))
		for (e in o.lista) AMP_USER.push(e);
}
ampLoadUser();
reg ampPresetIndex = 0;
// ---------- visores do EDITAR ----------
// Ajuste de escolha (lista ou liga/desliga) é um visor preto; ajuste contínuo é knob com o valor num
// visor embaixo. L = lista do seletor, B = liga/desliga, F = formato do valor (o que falta aqui é %).
LISTS["edCalor"] = ["VALVULA", "FITA", "TRAFO"];
LISTS["edRhodes"] = ["PADRAO", "SPARKLETOP 69-70", "MK I 71-75", "MK I 76-79", "MK II 79-83", "MK V 84", "MK 7", "MK 8", "PIANO BASS"];
LISTS["edWurli"] = ["PADRAO (200A)", "112 / 112A", "120", "140 / 140A", "140B", "200", "200A TARDIO", "270", "206 / 214 ESCOLA"];
LISTS["edClav"] = ["D6", "C", "E7", "DUO", "I / II"];
LISTS["edFonte"] = ["VOGAIS", "MICROFONE"];
LISTS["edFita"] = ["15 IPS", "30 IPS"];
LISTS["edSobre"] = ["DESLIGADA", "ECONOMICA", "MAXIMA"];
const var ED_LISTA = {"PianoWarmthChar": "edCalor", "OrganWarmthChar": "edCalor", "SynthWarmthChar": "edCalor", "RhodesVariant": "edRhodes",
	"WurliVariant": "edWurli", "ClavVariant": "edClav", "VocSourceMode": "edFonte", "TapeSpeedMode": "edFita", "OversampleMode": "edSobre",
	"SynthFilterQuality": "synQual", "Osc2Waveform": "osc2Wave", "GlideMode": "glideMode", "NotePrioMode": "notePrio", "ArpSyncMode": "arpSync"};
const var ED_LIGA = ["VocOn", "FEnvOn", "FEnvInvertOn", "TapeOn", "TrafoOn", "MasterMonoOn"];
const var ED_FMT = {"EpBass": "db", "EpTreble": "db", "TapeDrive": "db", "TrafoDrive": "db", "RigLevel": "db", "LeslieSlow": "hz2", "LeslieFast": "hz2",
	"FmBright": "semi", "SynthPolyphony": "int", "VocBands": "int", "VocFormant": "spct", "UniDetune": "cent", "FineTune": "cent", "Osc2Pitch": "semi", "Osc2Detune": "cent",
	"FEnvAttack": "time", "FEnvDecay": "time", "FEnvRelease": "time", "HpCutoff": "hz", "RingSpeed": "hz1", "RingEnv": "spct", "EnvOscCtrl": "spct",
	"MasterBassMonoHz": "hzd", "RigPreTone": "spct"};
inline function edFormat(id, v)
{
	local f = isDefined(ED_FMT[id]) ? ED_FMT[id] : (id.indexOf("Morph") == 0 ? "spct" : "pct");
	if (f == "db") return (v > 0 ? "+" : "") + fmtNum(v, 1) + " dB";
	if (f == "hz2") return fmtNum(v, 2) + " Hz";
	if (f == "hzd") return v < 20 ? "DESLIG." : fmtNum(v, 0) + " Hz";
	return formatValue({fmt: f}, v);
}
// seção do AMP e cadeia de efeitos (índice em FX_CHAIN) de cada página
const var EDIT_AMP_SEC = {"piano": "Piano", "ep": "Piano", "clav": "Piano", "synthx": "Synth", "organ": "Organ"};
const var EDIT_FOCUS = {"piano": 1, "ep": 1, "clav": 1, "synth": 2, "synthx": 2, "synthc": 2, "synthm": 2, "organ": 3, "master": 0};
reg editPage = "";
reg editBack = "piano";   // de onde o MASTER foi aberto (VOLTAR)

// Botões só de texto (EDITAR, rodapé do EDITAR, SETTINGS). Sem desenho próprio o HISE usa o padrão dele:
// letra branca quase transparente e uma bolinha, que somem no vermelho do painel.
const var BOTAO_LAF = Content.createLocalLookAndFeel();
BOTAO_LAF.registerFunction("drawToggleButton", function(g, obj)
{
	var w = obj.area[2];
	var h = obj.area[3];
	var forte = obj.enabled ? 1.0 : 0.4;
	// ligado (chaves do SETTINGS) fica verde, como as luzes do painel
	g.setColour(Colours.withAlpha(obj.down ? 0xFF6A1015 : (obj.value ? 0xFF1F7A33 : (obj.over ? 0xFF303030 : 0xFF141414)), forte));
	g.fillRoundedRectangle([0, 0, w, h], 4);
	g.setFont("Arial Bold", 12);
	g.setColour(Colours.withAlpha(0xFFFFFFFF, forte));
	g.drawFittedText(obj.text, [4, 0, w - 8, h], "centred", 1, 0.7);
});
// SETTINGS: o fundo já é quase preto, então o botão é cinza com contorno (o preto do EDITAR sumia ali)
const var BOTAO_SET_LAF = Content.createLocalLookAndFeel();
BOTAO_SET_LAF.registerFunction("drawToggleButton", function(g, obj)
{
	var w = obj.area[2];
	var h = obj.area[3];
	var forte = obj.enabled ? 1.0 : 0.4;
	g.setColour(Colours.withAlpha(obj.down ? 0xFF6A1015 : (obj.value ? 0xFF1F7A33 : (obj.over ? 0xFF454545 : 0xFF303030)), forte));
	g.fillRoundedRectangle([0, 0, w, h], 4);
	g.setColour(Colours.withAlpha(0xFF5C5C5C, forte));
	g.drawRoundedRectangle([0, 0, w, h], 4, 1);
	g.setFont("Arial Bold", 12);
	g.setColour(Colours.withAlpha(0xFFFFFFFF, forte));
	g.drawFittedText(obj.text, [4, 0, w - 8, h], "centred", 1, 0.7);
});
// botão EDITAR ao lado do nome de cada seção
inline function makeEditButton(id, x, y)
{
	local b = Content.addButton(id, x, y);
	b.setLocalLookAndFeel(BOTAO_LAF);
	b.setPosition(x, y, 74, 24);
	b.set("text", "EDITAR");
	b.set("saveInPreset", false);
	b.set("isMomentary", true);
	return b;
}
const var EditPiano = makeEditButton("EditPiano", 680, 16);
const var EditSynth = makeEditButton("EditSynth", 112, 364);
const var EditOrgan = makeEditButton("EditOrgan", 112, 736);

// ---------- a página (desenho) ----------
// data: title, sub, info, boxes [[x, y, w, h, nome]], labels [[x, y, w, texto]], fx [[ligado, nome, tipo, valores]],
// fxTitle, amp (true/false), ampLine (preset e o que está escolhido)
const var EDIT_W = 1180; // cobre as seções de baixo até a borda
const var EDIT_H = 708;
const var EditPanel = Content.addPanel("EditPanel", 10, 10);
EditPanel.setPosition(10, 10, EDIT_W, EDIT_H);
EditPanel.set("saveInPreset", false);
EditPanel.set("allowCallbacks", "Clicks Only");
EditPanel.set("visible", false);
// na frente das peças do painel (colunas do synth etc.), mesmo que o projeto do PC tenha guardado outra ordem
EditPanel.setZLevel("Front");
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
	// na página do synth o botão CLASSICOS começa em x 470: a ajuda fica em 2 linhas antes dele
	if (hasHead)
	{
		g.setFont("Arial", 12);
		g.drawFittedText(this.data.sub, [112, 48, 346, 32], "left", 2, 0.8);
	}
	else g.drawFittedText(this.data.sub, [112, 50, 1030, 20], "left", 1, 0.8);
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
	for (b in this.data.boxes)
	{
		var st = b.length > 5 ? b[5] : 0;
		g.setColour(st == 3 ? 0x40000000 : (st == 1 ? 0x30000000 : 0x24000000));
		g.fillRoundedRectangle([b[0], b[1], b[2], b[3]], 8);
		g.setColour(st == 1 ? 0xFFFFE14D : (st == 2 || st == 4 ? 0x90FFFFFF : 0x48FFFFFF));
		g.drawRoundedRectangle([b[0], b[1], b[2], b[3]], 8, st == 1 || st == 2 || st == 4 ? 2 : 1);
		g.setFont("Arial Bold", 12);
		g.setColour(st == 3 ? 0x80FFFFFF : 0xFFFFFFFF);
		g.drawFittedText(b[4], [b[0] + 6, b[1] + 6, b[2] - 12, 16], "centred", 1, 0.7);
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
	for (l in this.data.labels)
	{
		g.setColour(0xFFFFFFFF);
		var lh = l.length > 4 ? l[4] : 14;
		if (lh > 20) g.drawFittedText(l[3], [l[0], l[1], l[2], lh], "centredTop", 2, 0.8);
		else g.drawFittedText(l[3], [l[0], l[1], l[2], lh], "centred", 1, 0.7);
	}
	// visores dos knobs do synth
	for (v in this.data.vals)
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
		for (r in this.data.fx)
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
	for (d in this.data.irDisp)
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
const var EK_SIZE = 46; // ajustes finos (antes 56)
const var EK_COL = 72;  // largura de cada coluna de knob, com o nome embaixo em até 2 linhas
const var AK_SIZE = 34; // AMP / MICROFONE (antes 40)
// O HISE desenha a tira do botão no tamanho scaleFactor vezes a largura dela, sem olhar o tamanho do
// componente: com 0.5 fixo, um botão menor que o do painel aparecia cortado (só o quarto de cima).
// tira = largura da imagem em pontos. O 0.25 evita que o arredondamento do HISE tire um ponto.
const var TIRA56 = 148; // knob56.png
const var TIRA40 = 116; // knob40.png
inline function knobTamanho(k, x, y, s, tira)
{
	k.setPosition(x, y, s, s);
	k.set("scaleFactor", (s + 0.25) / tira);
}
const var EDIT_KNOBS = [];
for (i = 0; i < 48; i++)
{
	var ek = Content.addKnob("EditKnob" + i, 0, 0);
	ek.set("parentComponent", "EditPanel");
	ek.set("filmstripImage", "{PROJECT_FOLDER}kv/knob56.png");
	ek.set("numStrips", 101);
	knobTamanho(ek, 0, 0, EK_SIZE, TIRA56);
	ek.set("showTextBox", false);
	ek.set("showValuePopup", "Above");
	ek.set("saveInPreset", false);
	ek.set("visible", false);
	EDIT_KNOBS.push(ek);
}
const var AMP_KNOBS = [];
for (i = 0; i < AMP_FIELDS.length; i++)
{
	var ak = Content.addKnob("AmpKnob" + i, 0, 0);
	ak.set("parentComponent", "EditPanel");
	ak.set("filmstripImage", "{PROJECT_FOLDER}kv/knob40.png");
	ak.set("numStrips", 101);
	knobTamanho(ak, 0, 0, AK_SIZE, TIRA40);
	ak.set("showTextBox", false);
	ak.set("showValuePopup", "Above");
	ak.set("saveInPreset", false);
	ak.set("visible", false);
	AMP_KNOBS.push(ak);
}

// ---------- Clavinet D6: as chaves basculantes do painel original ----------
// tom: BRILLIANT, TREBLE, MEDIUM, SOFT (combináveis). Captadores: chave A/B e chave C/D
// (AC = superior, AD = inferior, BC = os dois, BD = os dois fora de fase). MUTE: régua deslizante.
const var D6_TONE = ["ClavBrilliant", "ClavTreble", "ClavMedium", "ClavSoft"];
const var D6_ROCKERS = [];
inline function d6PickupState(which)
{
	local p = Math.round(kvGet("ClavPickup"));
	if (which == "AB") return p >= 2 ? 1 : 0;           // 0 = A, 1 = B
	return (p == 0 || p == 3) ? 1 : 0;                  // 0 = C, 1 = D
}
inline function d6SetPickup(ab, cd)
{
	// AC 1, AD 0, BC 2, BD 3
	kvSet("ClavPickup", ab == 0 ? (cd == 0 ? 1 : 0) : (cd == 0 ? 2 : 3));
}
inline function makeRocker(n, label, kind)
{
	local r = Content.addPanel("D6Rocker" + n, 0, 0);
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
		for (x in D6_ROCKERS) x.repaint();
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
const var D6Mute = Content.addPanel("D6Regua", 0, 0);
D6Mute.set("parentComponent", "EditPanel");
D6Mute.setPosition(0, 0, 192, 156);
D6Mute.set("saveInPreset", false);
D6Mute.set("allowCallbacks", "Clicks, Hover & Dragging");
D6Mute.set("visible", false);
D6Mute.setPaintRoutine(function(g)
{
	var w = this.getWidth();
	var v = kvGet("ClavMute");
	var t = 0;
	g.setFont("Arial Bold", 11);
	g.setColour(0xFFFFFFFF);
	g.drawAlignedText("SOLTO", [6, 14, 80, 14], "left");
	g.drawAlignedText("ABAFADO", [w - 86, 14, 80, 14], "right");
	g.setColour(0xFF0E0E0E);
	g.fillRoundedRectangle([4, 34, w - 8, 46], 6);
	g.setColour(0xFF000000);
	g.fillRoundedRectangle([16, 53, w - 32, 8], 4);
	g.setColour(0xFFD52B2B);
	g.fillRoundedRectangle([16, 53, 12 + v * (w - 56), 8], 4);
	g.setColour(0xFF6A6A6A);
	g.fillRoundedRectangle([16 + v * (w - 56), 38, 24, 38], 4);
	g.setColour(0xFFF2F2F2);
	g.fillRect([27 + v * (w - 56), 42, 2, 30]);
	g.setColour(0xA0FFFFFF);
	for (t = 0; t <= 10; t++) g.fillRect([28 + t * (w - 56) / 10 - 0.5, 86, 1, t % 5 == 0 ? 9 : 5]);
	g.setColour(0xFF0B0B0B);
	g.fillRoundedRectangle([w / 2 - 38, 106, 76, 20], 3);
	g.setFont("Source Code Pro", 12);
	g.setColour(0xFFF2F2F2);
	g.drawAlignedText(fmtNum(v * 100, 0) + " %", [w / 2 - 38, 106, 76, 20], "centred");
});
D6Mute.setMouseCallback(function(event)
{
	if (event.doubleClick) kvSet("ClavMute", KVP_RANGE[KVP["ClavMute"]][2]);
	else if (event.clicked || event.drag) kvSet("ClavMute", Math.range((event.x - 28) / (this.getWidth() - 56), 0, 1));
	else return;
	this.repaint();
});

// ---------- botões da página ----------
inline function makeEditButtonIn(id, text, x, y, w, h)
{
	local b = Content.addButton(id, 0, 0);
	b.setLocalLookAndFeel(BOTAO_LAF);
	b.set("parentComponent", "EditPanel");
	b.setPosition(x, y, w, h);
	b.set("text", text);
	b.set("saveInPreset", false);
	b.set("isMomentary", true);
	return b;
}
// rodapé: à esquerda os da página, à direita RESTAURAR / FECHAR
const var MasterBtn = makeEditButtonIn("MasterBtn", "MASTER", 28, 642, 130, 36);
const var BackBtn = makeEditButtonIn("BackBtn", "VOLTAR", 28, 642, 130, 36);
const var PianoDirBtn = makeEditButtonIn("PianoDirBtn", "PASTA NORD", 170, 642, 160, 36);
// sons do synth / órgão: grava a camada em edição como som do usuário, ou apaga o som do usuário
const var SoundSave = makeEditButtonIn("SoundSave", "GRAVAR SOM", 170, 642, 160, 36);
const var SoundDel = makeEditButtonIn("SoundDel", "APAGAR SOM", 342, 642, 160, 36);
// sons do synth em arquivo (.kvsyn): EXPORTAR grava o som da camada em C:\KV\Biblioteca\Synth,
// IMPORTAR põe os sons de um .kvsyn (ou de um synth-sons.json de outro PC) em Meus sons.
// Ficam nas páginas SAIDA, CLASSICOS e MORPH do synth (a página do instrumento já tem 8 botões).
const var SynExport = makeEditButtonIn("SynExport", "EXPORTAR SOM", 384, 642, 160, 36);
const var SynImport = makeEditButtonIn("SynImport", "IMPORTAR SONS", 554, 642, 160, 36);
const var EditRestore = makeEditButtonIn("EditRestore", "RESTAURAR ORIGINAL", 812, 642, 180, 36);
const var EditClose = makeEditButtonIn("EditClose", "FECHAR", 1004, 642, 138, 36);
// AMP: preset < > e SALVAR, na linha do título do bloco
const var AmpPrev = makeEditButtonIn("AmpPrev", "<", 760, 432, 40, 28);
const var AmpNext = makeEditButtonIn("AmpNext", ">", 806, 432, 40, 28);
const var AmpSave = makeEditButtonIn("AmpSave", "SALVAR PRESET", 856, 432, 160, 28);

// ---------- seletores em visor preto ----------
// Cada seletor cobre um knob escondido (o knob continua sendo o dono do valor e da função):
// pontas < > = anterior / próximo, meio = lista; o de duas posições liga e desliga com um clique.
const var ED_SELS = [];
const var ED_LISTA_ABERTA = {k: undefined, itens: [], cols: 1, lin: 1, x: 0, y: 0, cw: 150, titulo: "", valor: 0};
inline function edSelPasso(k, d)
{
	local a = k.get("min");
	local n = k.get("max") - a + 1;
	edSelPoe(k, a + (Math.round(k.getValue()) - a + d + n) % n);
}
for (i = 0; i < 32; i++)
{
	var es = Content.addPanel("EditSel" + i, 0, 0);
	es.set("parentComponent", "EditPanel");
	es.set("saveInPreset", false);
	es.set("allowCallbacks", "Clicks, Hover & Dragging");
	es.set("visible", false);
	es.data.k = undefined;
	es.data.nome = "";
	es.data.liga = false;
	es.data.sobre = -1;
	es.setPaintRoutine(function(g)
	{
		var w = this.getWidth();
		var h = this.getHeight();
		if (!isDefined(this.data.k)) return;
		var ligado = this.data.liga && this.data.k.getValue() > 0.5;
		g.setColour(0xFF0B0B0B);
		g.fillRoundedRectangle([0, 0, w, h], 4);
		g.setColour(this.data.sobre >= 0 ? 0x80FFFFFF : 0x2EFFFFFF);
		g.drawRoundedRectangle([0, 0, w, h], 4, 1);
		if (this.data.liga)
		{
			g.setColour(ligado ? 0xFF3BE05A : 0xFF3A3A3A);
			g.fillEllipse([10, h / 2 - 4, 8, 8]);
			g.setFont("Source Code Pro", 12);
			g.setColour(ligado ? 0xFFF2F2F2 : 0xFFA8A8A8);
			g.drawFittedText(ligado ? "LIGADO" : "DESLIGADO", [24, 0, w - 30, h], "left", 1, 0.7);
			return;
		}
		g.setFont("Arial Bold", 13);
		g.setColour(this.data.sobre == 0 ? 0xFFFF5A50 : 0xFFB8B8B8);
		g.drawAlignedText("<", [0, 0, 22, h], "centred");
		g.setColour(this.data.sobre == 2 ? 0xFFFF5A50 : 0xFFB8B8B8);
		g.drawAlignedText(">", [w - 22, 0, 22, h], "centred");
		g.setFont("Source Code Pro", 12);
		g.setColour(0xFFF2F2F2);
		g.drawFittedText(edSelTexto(this.data.k, this.data.k.getValue()), [22, 0, w - 44, h], "centred", 1, 0.65);
	});
	es.setMouseCallback(function(event)
	{
		var w = this.getWidth();
		var onde = event.x < 26 ? 0 : (event.x > w - 26 ? 2 : 1);
		if (!isDefined(this.data.k)) return;
		if (event.hover != (this.data.sobre >= 0) || (event.hover && onde != this.data.sobre)) { this.data.sobre = event.hover ? onde : -1; this.repaint(); }
		if (!event.clicked) return;
		if (this.data.liga) edSelPoe(this.data.k, this.data.k.getValue() > 0.5 ? 0 : 1);
		else if (onde == 1) edListaAbre(this);
		else edSelPasso(this.data.k, onde - 1);
	});
	ED_SELS.push(es);
}
const var ED_USO = {sel: 0, vpos: []};
inline function edSelsSome()
{
	for (q in ED_SELS) q.set("visible", false);
	ED_USO.sel = 0;
}
inline function edSelPlace(k, nome, liga, x, y, w, h)
{
	local q = ED_SELS[ED_USO.sel];
	if (!isDefined(q)) return;
	ED_USO.sel = ED_USO.sel + 1;
	q.data.k = k;
	q.data.nome = nome;
	q.data.liga = liga;
	q.setPosition(x, y, w, h);
	q.set("visible", true);
	k.set("visible", false);
	q.repaint();
}
// ---------- distribuição dos blocos em fileiras (as páginas de ajustes e a do synth) ----------
// tipos: 0 knob, 1 visor de escolha. Dois visores do mesmo bloco dividem uma coluna, um sobre o outro.
// devolve as colunas [tipo, largura mínima, [itens]]
const var ED_SEL_W = 138;
inline function edCols(tipos, kc, sw)
{
	local c = [];
	local meia = -1;
	local i = 0;
	for (i = 0; i < tipos.length; i++)
	{
		if (tipos[i] == 0) c.push([0, kc, [i]]);
		else if (meia >= 0) { c[meia][2].push(i); meia = -1; }
		else { meia = c.length; c.push([1, sw, [i]]); }
	}
	return c;
}
inline function edSoma(cols)
{
	local t = 16;
	for (c in cols) t += c[1];
	return t;
}
// bl: lista de {cols, w}; cols vazio = bloco de largura fixa. x0 e x1 = limites da fileira.
// põe row, x e w em cada bloco, com a sobra dividida entre as colunas; devolve o número de fileiras
inline function edFlow(bl, x0, x1)
{
	local x = x0;
	local row = 0;
	local i = 0;
	local r = 0;
	for (b in bl)
	{
		if (b.cols.length > 0) b.w = edSoma(b.cols);
		if (x > x0 && x + b.w > x1) { row++; x = x0; }
		b.row = row;
		x += b.w + 12;
	}
	for (r = 0; r <= row; r++)
	{
		local n = 0;
		local usado = x0 - 12;
		for (b in bl) if (b.row == r) { n += b.cols.length; usado += b.w + 12; }
		local sobra = x1 - usado;
		local add = n > 0 ? Math.max(0, Math.min(130, Math.floor(sobra / n))) : 0;
		local resto = add < 130 ? sobra - add * n : 0;
		x = x0;
		for (b in bl)
		{
			if (b.row == r)
			{
				for (c in b.cols)
				{
					c[1] = c[1] + add + (resto > 0 ? 1 : 0);
					if (resto > 0) resto--;
				}
				if (b.cols.length > 0) b.w = edSoma(b.cols);
				b.x = x;
				x += b.w + 12;
			}
		}
	}
	return row + 1;
}
// lugar de cada item de um bloco: [x, y, largura, altura, x do nome, y do nome, tipo], na ordem dos itens
inline function edCells(cols, bx, by, bh, ks, lh, n)
{
	local out = [];
	local x = bx + 8;
	local i = 0;
	local meio = bh < 124 ? 0 : Math.floor((bh - 126) / 2);
	local vh = bh < 124 ? 21 : 24;
	for (i = 0; i < n; i++) out.push([]);
	for (c in cols)
	{
		if (c[0] == 0)
		{
			local topo = by + 25 + Math.floor((bh - 25 - ks - lh - 27) / 2);
			out[c[2][0]] = [x + Math.floor((c[1] - ks) / 2), topo, ks, ks, x + 2, topo + ks + 3, c[1] - 4, 0];
		}
		else
		{
			local sw = Math.min(c[1] - 10, 190);
			local sx = x + Math.floor((c[1] - sw) / 2);
			if (c[2].length == 1) out[c[2][0]] = [sx, by + Math.floor(bh / 2) - 1, sw, vh, sx, by + Math.floor(bh / 2) - 17, sw, 1];
			else
			{
				local y1 = by + (bh < 124 ? 38 : 40 + Math.floor(meio / 2));
				local y2 = by + (bh < 124 ? 80 : 88 + meio);
				out[c[2][0]] = [sx, y1, sw, vh, sx, y1 - 15, sw, 1];
				out[c[2][1]] = [sx, y2, sw, vh, sx, y2 - 15, sw, 1];
			}
		}
		x += c[1];
	}
	return out;
}

// ---------- SYNTH: uma página do EDITAR para cada instrumento clássico ----------
// O seletor INSTRUMENTO (no alto à direita) escolhe o clássico da camada em edição: ele põe o motor
// e o filtro do instrumento e mostra os ajustes com os nomes do painel original. LIVRE mostra tudo.
// O bloco do filtro muda de nome conforme o modelo do filtro (FILTER_MODEL).
// EMPRESTAR: duas vagas embaixo recebem um bloco de outro instrumento (o filtro do MS-20, o arpejo
// do Jupiter-8...). O bloco mostra de onde veio e o som fica marcado como HIBRIDO. TIRAR devolve
// o original. Só usa o que o motor já tem: cada camada tem um oscilador e um filtro, então emprestar
// um filtro troca o filtro da camada, e emprestar um oscilador troca o motor.
// Itens: parâmetro, formato do visor, passo (s), meio do knob (m) e y (1 = atualiza o painel, 2 = remonta a página)
LISTS["synArp"] = ["OFF", "UP", "DOWN", "UP/DN", "RND", "POLY", "GATE", "UP/DN +", "DN/UP", "DN/UP +", "TOCADA", "DE FORA", "DE DENTRO", "RND S/ REPETIR", "PASSEIA", "2 VEZES", "4 VEZES"];
LISTS["synQual"] = ["LEVE", "ALTA", "FIEL"];
LISTS["osc2Wave"] = ["SERRA", "PULSO", "TRI", "SENO", "ANEL"];
LISTS["osc3Wave"] = ["SERRA", "PULSO", "TRI", "SENO"];
LISTS["ladderSlope"] = ["24 DB", "18 DB", "12 DB", "6 DB"];
LISTS["glideMode"] = ["SEMPRE", "LIGADO"];
LISTS["notePrio"] = ["ULTIMA", "GRAVE", "AGUDA"];
LISTS["arpSync"] = ["LIVRE", "1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32", "1/2", "1/2T", "1/4T", "1/1", "1/1T", "1/1.", "1/2.", "1/4.", "1/8.", "1/16.", "1/32.", "1/32T", "1/64", "1/64T"];
const var SYN_CTRL = ["SYNC", "DETUNE", "PW", "FOLD", "FEEDB"];
const var SYN_IT = {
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
	"fmgrain": {p: "FmGrain", e: {fmt: "grain"}, y: 1},
	// o que os clássicos têm a mais (motor 0.9.0): DETUNE, envelope do filtro, 2º oscilador, anel...
	// (c = ajuste do bloco dos clássicos, que o FM-X de 8 operadores não usa)
	"async": {p: "ArpSyncMode", e: {list: "arpSync"}, s: 1, y: 0},
	"det": {p: "UniDetune", e: {fmt: "cent"}, s: 1, y: 0, c: 1},
	"fine": {p: "FineTune", e: {fmt: "cent"}, s: 1, y: 0, c: 1},
	"feon": {p: "FEnvOn", e: {list: "onoff"}, s: 1, y: 0, c: 1},
	"fea": {p: "FEnvAttack", e: {fmt: "time"}, m: 1, y: 0, c: 1},
	"fed": {p: "FEnvDecay", e: {fmt: "time"}, m: 2, y: 0, c: 1},
	"fes": {p: "FEnvSustain", e: {fmt: "pct"}, y: 0, c: 1},
	"fer": {p: "FEnvRelease", e: {fmt: "time"}, m: 1, y: 0, c: 1},
	"ktrk": {p: "KeyTrack", e: {fmt: "pct"}, y: 0, c: 1},
	"velf": {p: "VelFilter", e: {fmt: "pct"}, y: 0, c: 1},
	"vela": {p: "VelAmp", e: {fmt: "pct"}, y: 0, c: 1},
	"hpc": {p: "HpCutoff", e: {fmt: "hz"}, s: 1, m: 200, y: 0, c: 1},
	"hpr": {p: "HpRes", e: {fmt: "ten"}, y: 0, c: 1},
	"ring": {p: "RingDepth", e: {fmt: "pct"}, y: 0, c: 1},
	"rspd": {p: "RingSpeed", e: {fmt: "hz1"}, m: 30, y: 0, c: 1},
	"renv": {p: "RingEnv", e: {fmt: "spct"}, y: 0, c: 1},
	"o2lvl": {p: "Osc2Level", e: {fmt: "ten"}, y: 0, c: 1},
	"o2wave": {p: "Osc2Waveform", e: {list: "osc2Wave"}, s: 1, y: 0, c: 1},
	"o2pitch": {p: "Osc2Pitch", e: {fmt: "semi"}, s: 1, y: 0, c: 1},
	"o2det": {p: "Osc2Detune", e: {fmt: "cent"}, s: 1, y: 0, c: 1},
	// FIDELIDADE MOOG (0.57.0): 3º oscilador, inclinação da escada, OVERLOAD e o DRIVE (MULTIDRIVE do Sub 37)
	"o3lvl": {p: "Osc3Level", e: {fmt: "ten"}, y: 0, c: 1},
	"o3wave": {p: "Osc3Waveform", e: {list: "osc3Wave"}, s: 1, y: 0, c: 1},
	"o3pitch": {p: "Osc3Pitch", e: {fmt: "semi"}, s: 1, y: 0, c: 1},
	"o3det": {p: "Osc3Detune", e: {fmt: "cent"}, s: 1, y: 0, c: 1},
	"slope": {p: "LadderSlopeMode", e: {list: "ladderSlope"}, s: 1, y: 0, c: 1},
	"ovl": {p: "FilterOverload", e: {fmt: "pct"}, y: 0, c: 1},
	"drive": {p: "FilterDrive", e: {fmt: "pct"}, y: 0, c: 1},
	"sub": {p: "SubLevel", e: {fmt: "ten"}, y: 0, c: 1},
	// VCO SUB (SH-101): serra e pulso com volume próprio, o envelope na largura do pulso e o LFO TRIG
	"vsaw": {p: "VcoSawLevel", e: {fmt: "ten"}, y: 0, c: 1},
	"vpul": {p: "VcoPulseLevel", e: {fmt: "ten"}, y: 0, c: 1},
	"ectrl": {p: "EnvOscCtrl", e: {fmt: "spct"}, y: 0, c: 1},
	"ltrig": {p: "EnvLfoTrigOn", e: {list: "onoff"}, s: 1, y: 0, c: 1},
	"noise": {p: "NoiseLevel", e: {fmt: "ten"}, y: 0, c: 1},
	"acc": {p: "Accent", e: {fmt: "pct"}, y: 0, c: 1},
	"gmode": {p: "GlideMode", e: {list: "glideMode"}, s: 1, y: 0, c: 1},
	"prio": {p: "NotePrioMode", e: {list: "notePrio"}, s: 1, y: 0, c: 1}
};
// blocos que o instrumento não tem por padrão: ao TIRAR, voltam ao valor neutro (o som deixa de usar)
const var SYN_EXTRA_KIND = {"osc2": 1, "fenv": 1, "hpf": 1, "ring": 1, "toque": 1, "mix": 1, "osc3": 1, "slope": 1};
// ajustes "como no original" postos ao escolher o instrumento (e no RESTAURAR ORIGINAL):
// sem força da nota onde o original não tinha, prioridade grave no Minimoog, slide só ligado no 303
const var SYN_INST_DEF = {
	"MINIMOOG": {NotePrioMode: 1, VelAmp: 0, VelFilter: 0},
	"PROPHET-5": {VelAmp: 0, VelFilter: 0},
	"JUPITER-8": {VelAmp: 0, VelFilter: 0},
	"JUNO-106": {VelAmp: 0, VelFilter: 0},
	"OB-X": {VelAmp: 0, VelFilter: 0},
	"MS-20": {VelAmp: 0, VelFilter: 0},
	"ARP ODYSSEY": {VelAmp: 0, VelFilter: 0},
	"TB-303": {GlideMode: 1, VelAmp: 0, VelFilter: 0},
	"SOLINA": {VelAmp: 0, VelFilter: 0},
	"VOYAGER": {NotePrioMode: 1},
	"SUB 37": {NotePrioMode: 1},
	"TAURUS": {NotePrioMode: 1, VelAmp: 0, VelFilter: 0},
	"MEMORYMOOG": {VelAmp: 0, VelFilter: 0},
	"SH-101": {VelAmp: 0, VelFilter: 0}
};
// o bloco do filtro com os nomes de cada modelo: [título, CUTOFF, RESONANCE, ENV]
const var FILTER_MODEL = [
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
const var SYN_INST = [
	{n: "LIVRE", e: -1, f: -1, flt: 1, b: [
		["OSCILADOR", [["osc", "MOTOR"], ["wave", "FORMA"], ["table", "TABELA"], ["ctrl", "OSC CTRL"], ["pitch", "AFINACAO"], ["oenv", "ENV AMT"], ["analog", "ANALOGICO"]], "osc"],
		["@F", [["fon", "LIGA"], ["ftype", "TIPO"], ["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["qual", "QUALIDADE"]], "flt"],
		["ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "FORMA"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DESTINO"]], "lfo"],
		["VOZ", [["voice", "MODO"], ["glide", "GLIDE"], ["uni", "UNISON"]], "voz"],
		["VIBRATO", [["vib", "MODO"], ["vrate", "RATE"], ["vdepth", "DEPTH"], ["vdelay", "DELAY"]], "vib"],
		["ARPEJO", [["arp", "MODO"], ["arange", "RANGE"], ["arate", "RATE"], ["async", "NO TEMPO"], ["apat", "PADRAO"], ["alen", "PASSOS"], ["ahold", "HOLD"]], "arp"],
		["FM-X (DX7)", [["fmpatch", "VOZ DX7"], ["fmalg", "ALGORITMO"], ["fmbright", "BRILHO"], ["fmgrain", "GRAO"]], "fm"]]},
	{n: "MINIMOOG", e: 0, f: 2, flt: 1, b: [
		["CONTROLLERS", [["pitch", "TUNE"], ["glide", "GLIDE"], ["voice", "MODE"]], "voz"],
		["OSCILLATOR BANK", [["wave", "WAVEFORM"], ["ctrl", "WAVE MOD"], ["oenv", "OSC ENV"], ["analog", "DRIFT"]], "osc"],
		["MODULATION (OSC 3)", [["lshape", "WAVEFORM"], ["lrate", "RATE"], ["lamt", "MOD MIX"], ["ldest", "DEST"]], "lfo"],
		["MIXER (OSC 2 / NOISE)", [["o2lvl", "OSC 2"], ["o2wave", "OSC 2 WAVE"], ["o2pitch", "OSC 2 RANGE"], ["o2det", "OSC 2 FREQ"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KBD CONTROL"]], "flt"],
		["FILTER CONTOUR", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"]], "fenv"],
		["LOUDNESS CONTOUR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "PROPHET-5", e: 0, f: 10, flt: 1, b: [
		["OSCILLATOR A", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "FREQUENCY"], ["oenv", "POLY-MOD"], ["analog", "SLOP"]], "osc"],
		["OSCILLATOR B / MIXER", [["o2lvl", "OSC B"], ["o2wave", "WAVE"], ["o2pitch", "FREQUENCY"], ["o2det", "FINE"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEYBOARD"]], "flt"],
		["FILTER ENVELOPE", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["AMPLIFIER ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO (WHEEL-MOD)", [["lshape", "WAVE"], ["lrate", "FREQUENCY"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["GLIDE / UNISON", [["voice", "MODE"], ["glide", "GLIDE"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "JUPITER-8", e: 0, f: 6, flt: 1, b: [
		["VCO-1", [["wave", "WAVEFORM"], ["ctrl", "PW / CROSS"], ["pitch", "RANGE"], ["oenv", "ENV MOD"], ["analog", "DRIFT"]], "osc"],
		["VCO-2 / MIXER", [["o2lvl", "VCO-2"], ["o2wave", "WAVEFORM"], ["o2pitch", "RANGE"], ["o2det", "FINE TUNE"], ["noise", "NOISE"]], "osc2"],
		["HPF", [["hpc", "CUTOFF"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEY FOLLOW"]], "flt"],
		["ENV-1 (VCF)", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["ENV-2 (VCA)", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVEFORM"], ["lrate", "RATE"], ["lamt", "MOD DEPTH"], ["ldest", "DEST"]], "lfo"],
		["ASSIGN", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"],
		["ARPEGGIO", [["arp", "MODE"], ["arange", "RANGE"], ["arate", "RATE"], ["async", "CLOCK"]], "arp"]]},
	{n: "JUNO-106", e: 10, f: 6, flt: 1, b: [
		["DCO", [["wave", "WAVE"], ["ctrl", "PWM"], ["pitch", "RANGE"], ["oenv", "ENV"]], "osc"],
		["NOISE", [["noise", "NOISE"]], "mix"],
		["HPF", [["hpc", "HPF"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD"]], "flt"],
		["ENV", [["att", "A"], ["dec", "D"], ["sus", "S"], ["rel", "R"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"],
		["ARPEGGIO", [["arp", "MODE"], ["arange", "RANGE"], ["arate", "RATE"], ["async", "NO TEMPO"]], "arp"]]},
	{n: "OB-X", e: 0, f: 5, flt: 1, b: [
		["OSCILLATOR 1", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "FREQUENCY"], ["oenv", "ENV"], ["analog", "DRIFT"]], "osc"],
		["OSCILLATOR 2", [["o2lvl", "OSC 2"], ["o2pitch", "FREQUENCY"], ["o2det", "DETUNE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEYBOARD"]], "flt"],
		["FILTER ENVELOPE", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["VOLUME ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MODULATION", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["VOICE", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "CS-80", e: 0, f: 8, flt: 1, b: [
		["VCO", [["wave", "WAVE"], ["ctrl", "PW"], ["pitch", "FEET"], ["oenv", "EG"], ["analog", "DRIFT"]], "osc"],
		["HPF", [["hpc", "CUTOFF"], ["hpr", "RESONANCE"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["VCF EG", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fer", "RELEASE"]], "fenv"],
		["VCA ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["RING MODULATOR", [["ring", "MODULATION DEPTH"], ["rspd", "SPEED"], ["renv", "ATTACK / DECAY"]], "ring"],
		["SUB OSC", [["lshape", "FUNCTION"], ["lrate", "SPEED"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOICE", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["det", "DETUNE"]], "voz"],
		["TOUCH RESPONSE", [["velf", "BRILLIANCE"], ["vela", "LEVEL"]], "toque"],
		["TOUCH VIBRATO", [["vib", "MODE"], ["vrate", "SPEED"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "MS-20", e: 0, f: 7, flt: 1, b: [
		["VCO 1", [["wave", "WAVE FORM"], ["ctrl", "PW"], ["pitch", "PITCH"], ["oenv", "EG INT"]], "osc"],
		["VCO 2", [["o2lvl", "VCO 2 LEVEL"], ["o2wave", "WAVE FORM"], ["o2pitch", "PITCH"], ["o2det", "FINE"]], "osc2"],
		["HPF", [["hpc", "CUTOFF FREQ"], ["hpr", "PEAK"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["EG 1", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fer", "RELEASE"]], "fenv"],
		["EG 2", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MG", [["lshape", "WAVE FORM"], ["lrate", "FREQUENCY"], ["lamt", "MG INT"], ["ldest", "DEST"]], "lfo"],
		["PORTAMENTO", [["glide", "PORTAMENTO"], ["voice", "MODE"]], "voz"]]},
	{n: "ARP ODYSSEY", e: 0, f: 12, flt: 1, b: [
		["VCO 1", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "TUNE"], ["oenv", "ENV"]], "osc"],
		["VCO 2 / MIXER", [["o2lvl", "VCO 2"], ["o2wave", "WAVE / RING"], ["o2pitch", "COARSE"], ["o2det", "FINE"], ["noise", "NOISE"]], "osc2"],
		["HPF", [["hpc", "HPF"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD CV"]], "flt"],
		["AR (VCF)", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fer", "RELEASE"]], "fenv"],
		["ADSR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "SPEED"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["PORTAMENTO / DUO", [["glide", "PORTAMENTO"], ["voice", "MODE"]], "voz"]]},
	{n: "TB-303", e: 0, f: 11, flt: 1, b: [
		["VCO", [["wave", "WAVEFORM"], ["pitch", "TUNING"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ENV", [["dec", "DECAY"]], "env"],
		["ACCENT", [["acc", "ACCENT"]], "toque"],
		["SLIDE", [["glide", "SLIDE"], ["gmode", "QUANDO"], ["voice", "MODE"]], "voz"],
		["SEQUENCER (ARP)", [["arp", "MODE"], ["arate", "TEMPO"], ["async", "NO TEMPO"], ["apat", "PATTERN"], ["alen", "STEPS"]], "arp"]]},
	{n: "DX7", e: 3, f: 1, flt: 0, b: [
		["VOICE", [["fmpatch", "VOICE"], ["fmalg", "ALGORITHM"], ["fmbright", "OP LEVEL"], ["fmgrain", "12 BIT"], ["pitch", "TRANSPOSE"]], "osc"],
		["EG", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "SPEED"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["POLY / MONO", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"]]},
	{n: "PPG WAVE", e: 11, f: 9, flt: 1, b: [
		["WAVES", [["wave", "ENV WAVES"], ["table", "WAVETABLE"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"], ["oenv", "ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEYTRACK"]], "flt"],
		["ENV 1 (VCF)", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["ENV 2 (VCA)", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "GLIDE"]], "voz"]]},
	{n: "PROPHET VS", e: 12, f: 10, flt: 1, b: [
		["VECTOR", [["wave", "VECTOR"], ["table", "WAVES"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"], ["oenv", "ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEYBOARD"]], "flt"],
		["FILTER ENVELOPE", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["AMP ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "GLIDE"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"]]},
	{n: "D-50", e: 13, f: 13, flt: 1, b: [
		["PARTIAL (LA)", [["wave", "WAVE"], ["ctrl", "OSC CTRL"], ["pitch", "COARSE"], ["oenv", "PITCH ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEY FOLLOW"]], "flt"],
		["TVF ENV", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["TVA ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "CASIO CZ", e: 4, f: 1, flt: 0, b: [
		["DCO / DCW", [["wave", "WAVEFORM"], ["ctrl", "DCW"], ["oenv", "DCW ENV"], ["pitch", "OCTAVE"]], "osc"],
		["NOISE MOD", [["noise", "NOISE"]], "mix"],
		["DCA ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"], ["vdelay", "DELAY"]], "vib"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"]]},
	{n: "CASIO VZ", e: 14, f: 1, flt: 0, b: [
		["iPD", [["wave", "MODE"], ["table", "RATIO"], ["ctrl", "OSC CTRL"], ["oenv", "ENV"], ["pitch", "OCTAVE"]], "osc"],
		["ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"],
		["KEY VELOCITY", [["vela", "AMP"], ["velf", "TIMBRE"]], "toque"]]},
	{n: "SOLINA", e: 15, f: 1, flt: 1, b: [
		["ENSEMBLE", [["wave", "VOICES"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"]], "flt"],
		["ENVELOPE", [["att", "CRESCENDO"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	// os Moogs que faltavam (0.41.0). Ficam no fim da lista: o programa guarda o número do
	// instrumento, então os de antes não podem mudar de lugar. Mesmo motor e filtro do Minimoog:
	// quem abre um som sem instrumento escolhido continua vendo o MINIMOOG (o primeiro que bate).
	{n: "VOYAGER", e: 0, f: 2, flt: 1, b: [
		["OSCILLATORS", [["wave", "WAVE"], ["ctrl", "WAVE MOD"], ["pitch", "OCTAVE"], ["oenv", "PITCH ENV"], ["analog", "DRIFT"]], "osc"],
		["MIXER (OSC 2 / NOISE)", [["o2lvl", "OSC 2"], ["o2wave", "OSC 2 WAVE"], ["o2pitch", "OSC 2 OCT"], ["o2det", "OSC 2 FREQ"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KB CONTROL"]], "flt"],
		["DUAL FILTER (HP)", [["hpc", "HP CUTOFF"]], "hpf"],
		["FILTER ENVELOPE", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["AMPLITUDE ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MOD BUSSES (LFO)", [["lshape", "SOURCE"], ["lrate", "LFO RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["GLIDE / KEYBOARD", [["glide", "GLIDE"], ["voice", "MODE"], ["prio", "PRIORITY"]], "voz"],
		["VELOCITY", [["velf", "FILTER"], ["vela", "AMP"]], "toque"]]},
	{n: "SUB 37", e: 0, f: 2, flt: 1, b: [
		["OSCILLATORS", [["wave", "WAVE"], ["ctrl", "WAVE MOD"], ["pitch", "OCTAVE"], ["oenv", "PITCH EG"], ["analog", "DRIFT"]], "osc"],
		["MIXER", [["o2lvl", "OSC 2"], ["o2wave", "OSC 2 WAVE"], ["o2pitch", "OSC 2 OCT"], ["o2det", "OSC 2 BEAT"], ["sub", "SUB OSC"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KB AMT"]], "flt"],
		["FILTER EG", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["AMP EG", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["GLIDE / DUO", [["glide", "GLIDE"], ["gmode", "LEGATO"], ["voice", "MODE"], ["prio", "PRIORITY"]], "voz"]]},
	{n: "TAURUS", e: 0, f: 2, flt: 1, b: [
		["VCO 1", [["wave", "WAVEFORM"], ["pitch", "OCTAVE"], ["analog", "DRIFT"]], "osc"],
		["VCO 2 (BEAT)", [["o2lvl", "VCO 2"], ["o2pitch", "VCO 2 TUNE"], ["o2det", "BEAT"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KBD TRACK"]], "flt"],
		["FILTER CONTOUR", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"]], "fenv"],
		["LOUDNESS CONTOUR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["GLIDE", [["glide", "GLIDE"], ["voice", "MODE"]], "voz"]]},
	{n: "MEMORYMOOG", e: 0, f: 2, flt: 1, b: [
		["OSCILLATORS", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "OCTAVE"], ["oenv", "POLY MOD"], ["analog", "DRIFT"]], "osc"],
		["MIXER (OSC 2 / NOISE)", [["o2lvl", "OSC 2"], ["o2wave", "OSC 2 WAVE"], ["o2pitch", "OSC 2 OCT"], ["o2det", "OSC 2 FREQ"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD TRACK"]], "flt"],
		["FILTER CONTOUR", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["LOUDNESS CONTOUR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MODULATION (LFO)", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOICE (UNISON)", [["voice", "MODE"], ["glide", "GLIDE"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"]]},
	{n: "POLYMOOG", e: 15, f: 2, flt: 1, b: [
		["MODES", [["wave", "VOICES"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD TRACK"]], "flt"],
		["VCF CONTOUR", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"]], "fenv"],
		["LOUDNESS CONTOUR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MODULATION (LFO)", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["TOUCH (VELOCITY)", [["velf", "FILTER"], ["vela", "AMP"]], "toque"]]},
	// VCO SUB (motor 21): serra, pulso e sub da mesma fase, filtro IR3109 e o envelope que o LFO pode disparar
	{n: "SH-101", e: 21, f: 6, flt: 1, b: [
		["VCO", [["pitch", "RANGE"], ["ctrl", "PULSE WIDTH"], ["ectrl", "PWM ENV"], ["wave", "SUB OSC"], ["analog", "DRIFT"]], "osc"],
		["SOURCE MIXER", [["vpul", "PULSE"], ["vsaw", "SAW"], ["sub", "SUB OSC"], ["noise", "NOISE"]], "mix"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD"]], "flt"],
		["ENV", [["att", "A"], ["dec", "D"], ["sus", "S"], ["rel", "R"], ["ltrig", "LFO TRIG"]], "env"],
		["MODULATOR", [["lshape", "WAVEFORM"], ["lrate", "RATE"], ["lamt", "MOD"], ["ldest", "DEST"]], "lfo"],
		["PORTAMENTO", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["gmode", "AUTO"]], "voz"],
		["ARPEGGIO", [["arp", "MODE"], ["arange", "RANGE"], ["arate", "RATE"], ["async", "NO TEMPO"]], "arp"]]}
];
// FIDELIDADE MOOG (0.57.0), no fim de cada instrumento (os blocos de antes não mudam de número,
// e o EMPRESTAR continua achando os mesmos): o 3º oscilador do Minimoog, do Voyager e do
// Memorymoog, o OVERLOAD do Minimoog e a inclinação da escada com o MULTIDRIVE do Sub 37
if (isDefined(KVP["Osc3Level"]))
{
	for (si in SYN_INST)
	{
		if (si.n == "MINIMOOG")
			si.b.push(["OSC 3 / OVERLOAD", [["o3lvl", "OSC 3"], ["o3wave", "OSC 3 WAVE"], ["o3pitch", "OSC 3 RANGE"], ["o3det", "OSC 3 FREQ"], ["ovl", "OVERLOAD"]], "osc3"]);
		if (si.n == "VOYAGER" || si.n == "MEMORYMOOG")
			si.b.push(["OSC 3", [["o3lvl", "OSC 3"], ["o3wave", "OSC 3 WAVE"], ["o3pitch", "OSC 3 OCT"], ["o3det", "OSC 3 FREQ"]], "osc3"]);
		if (si.n == "SUB 37")
			si.b.push(["FILTER SLOPE / MULTIDRIVE", [["slope", "SLOPE"], ["drive", "MULTIDRIVE"]], "slope"]);
	}
}
// medidas da página do synth (cabem em 1170 x 700 com os knobs da proposta 13)
const var SY_X0 = 28;
const var SY_X1 = 1142;
const var SY_Y0 = 96;
const var SY_BOX_H = 114;
const var SY_ROW = 124;
const var SY_SLOT_W = 551;
const var SY_KC = 72; // coluna mínima de um knob
// estado: instrumento e vagas de cada camada (-1 = vazia; senão instrumento * 16 + bloco)
const var KVSynEdit = Content.addPanel("KVSynEdit", 0, 0);
KVSynEdit.setPosition(0, 0, 1, 1);
KVSynEdit.set("visible", false);
KVSynEdit.set("saveInPreset", true);
const var SYN_ED = {inst: [-1, -1, -1, -1], slots: [[-1, -1], [-1, -1], [-1, -1], [-1, -1]], pick: [-1, -1], opts: [[], []], items: [], vpos: [], dirty: 0, layer: 0};
// valor inicial (o preset, quando tem, troca depois)
KVSynEdit.setValue({inst: [-1, -1, -1, -1], slots: [[-1, -1], [-1, -1], [-1, -1], [-1, -1]]});

// <syn-plan> (o que vai em cada lugar; não mexe em nada, dá para conferir fora do HISE)
// o item aparece neste motor? (FM-X usa os seus; a tabela só nos motores que têm)
inline function synShow(id, om)
{
	if (id == "fmpatch" || id == "fmalg" || id == "fmbright" || id == "fmgrain") return om == 3;
	if (id == "wave") return om != 1 && om != 3;
	if (id == "table") return om == 1 || om == 8 || om == 11 || om == 12 || om == 14;
	if (id == "ctrl" || id == "oenv") return om != 3;
	if (id == "qual") return isDefined(KVP["SynthFilterQuality"]);
	// o 2º oscilador só existe no motor ANALOG; os ajustes dos clássicos não valem no FM-X (DX7)
	if (id == "o2lvl" || id == "o2wave" || id == "o2pitch" || id == "o2det") return om == 0;
	// o sub existe no ANALOG e no VCO SUB, que também tem a serra e o pulso com volume próprio
	if (id == "sub") return om == 0 || om == 21;
	if (id == "o3lvl" || id == "o3wave" || id == "o3pitch" || id == "o3det") return om == 0 && isDefined(KVP["Osc3Level"]);
	if (id == "slope" || id == "ovl") return isDefined(KVP["Osc3Level"]);
	if (id == "vsaw" || id == "vpul") return om == 21 && isDefined(KVP["VcoSawLevel"]);
	if (id == "ltrig") return om != 3 && isDefined(KVP["EnvLfoTrigOn"]);
	if (isDefined(SYN_IT[id]) && isDefined(SYN_IT[id].c)) return om != 3;
	return true;
}
inline function synTitle(t, ft) { return t == "@F" ? FILTER_MODEL[ft][0] : t; }
inline function synLabel(t, ft)
{
	if (t == "@C") return FILTER_MODEL[ft][1];
	if (t == "@R") return FILTER_MODEL[ft][2];
	if (t == "@E") return FILTER_MODEL[ft][3];
	return t;
}
inline function synSlotBlock(code) { return SYN_INST[Math.floor(code / 16)].b[code % 16]; }
inline function synHasKind(ci, kind)
{
	local r = false;
	for (b in SYN_INST[ci].b) if (b[2] == kind) r = true;
	return r;
}
// blocos que podem ser emprestados para a vaga s: de outro instrumento, de um tipo que a página não
// tem, ou o oscilador / filtro de outro modelo (um de cada nas duas vagas). Cada filtro, motor ou
// tipo de bloco aparece uma vez só (o primeiro instrumento que tem), para a lista ficar curta.
inline function synOptions(ci, slots, s)
{
	local list = [];
	local seen = {};
	local j = 0;
	local k = 0;
	local other = slots[1 - s] >= 0 ? synSlotBlock(slots[1 - s])[2] : "";
	for (j = 1; j < SYN_INST.length; j++)
	{
		if (j != ci)
		{
			for (k = 0; k < SYN_INST[j].b.length; k++)
			{
				local kind = SYN_INST[j].b[k][2];
				local ok = false;
				if (kind == "flt") ok = SYN_INST[j].f != SYN_INST[ci].f || SYN_INST[ci].flt == 0;
				else if (kind == "osc") ok = SYN_INST[j].e != SYN_INST[ci].e;
				else ok = !synHasKind(ci, kind);
				local key = kind == "flt" ? "f" + SYN_INST[j].f : (kind == "osc" ? "e" + SYN_INST[j].e : kind);
				if (ok && kind != other)
				{
					if (!isDefined(seen[key]))
					{
						seen[key] = list.length;
						list.push(j * 16 + k);
					}
					// do mesmo tipo, fica o bloco mais completo (o HPF do CS-80 tem ressonância)
					else if (kind != "flt" && kind != "osc" && SYN_INST[j].b[k][1].length > synSlotBlock(list[seen[key]])[1].length)
						list[seen[key]] = j * 16 + k;
				}
			}
		}
	}
	return list;
}
inline function synOptionText(code)
{
	local src = SYN_INST[Math.floor(code / 16)];
	local b = synSlotBlock(code);
	return src.n + "  -  " + (b[2] == "flt" ? FILTER_MODEL[src.f][0] : b[0]);
}
// monta a página: caixas [x, y, larg, alt, título, estilo, extra] (estilo 0 normal, 1 emprestado,
// 2 vaga vazia, 3 trocado, 4 escolhendo) e knobs [item, nome, x, y]
// é de escolha (visor preto) ou contínuo (knob)?
inline function synTipo(id)
{
	local it = SYN_IT[id];
	return (isDefined(it.e) && isDefined(it.e.list)) || (isDefined(it.f) && it.f != "ctrl") ? 1 : 0;
}
inline function synPlan(ci, om, ft, slots, pick, opts)
{
	local plan = {boxes: [], knobs: [], slotY: -1, rows: 0};
	local bl = [];
	local y = SY_Y0;
	local s = 0;
	local j = 0;
	local swapped = {"osc": "", "flt": ""};
	for (s = 0; s < 2; s++)
		if (ci > 0 && slots[s] >= 0)
		{
			local k0 = synSlotBlock(slots[s])[2];
			if (k0 == "osc" || k0 == "flt") swapped[k0] = SYN_INST[Math.floor(slots[s] / 16)].n;
		}
	for (b in SYN_INST[ci].b)
	{
		local vis = [];
		for (it in b[1]) if (synShow(it[0], om)) vis.push(it);
		local sw = (b[2] == "osc" || b[2] == "flt") ? swapped[b[2]] : "";
		if (vis.length > 0)
		{
			local tipos = [];
			for (it in vis) tipos.push(sw != "" ? 0 : synTipo(it[0]));
			if (sw != "") while (tipos.length < 3) tipos.push(0);
			bl.push({cols: [], tipos: tipos, w: 0, row: 0, x: 0, vis: sw != "" ? [] : vis,
				box: sw != "" ? [synTitle(b[0], b[2] == "flt" ? SYN_INST[ci].f : ft), 3, "TROCADO PELO DO " + sw] : [synTitle(b[0], ft), 0, ""]});
		}
	}
	// com as vagas embaixo cabem 3 fileiras: se passar, aperta as colunas (knob, visor)
	for (m in [[SY_KC, ED_SEL_W], [68, 122], [64, 108]])
		if (plan.rows == 0 || (ci > 0 && plan.rows > 3))
		{
			for (b in bl) b.cols = edCols(b.tipos, m[0], m[1]);
			plan.rows = edFlow(bl, SY_X0, SY_X1);
		}
	// LIVRE não tem as vagas embaixo: com até 4 fileiras cabem knobs maiores
	local alta = ci == 0 ? (plan.rows <= 3 ? 150 : 124) : SY_BOX_H;
	plan.ks = alta == 150 ? 60 : EK_SIZE;
	for (b in bl)
	{
		y = SY_Y0 + b.row * (alta + 10);
		plan.boxes.push([b.x, y, b.w, alta, b.box[0], b.box[1], b.box[2]]);
		local cel = edCells(b.cols, b.x, y, alta, plan.ks, 14, b.vis.length);
		for (j = 0; j < b.vis.length; j++) plan.knobs.push([b.vis[j][0], synLabel(b.vis[j][1], ft), cel[j]]);
	}
	if (ci == 0) return plan;
	// as duas vagas do EMPRESTAR, numa fileira embaixo
	y = SY_Y0 + plan.rows * SY_ROW;
	plan.slotY = y;
	for (s = 0; s < 2; s++)
	{
		local sx = SY_X0 + s * (SY_SLOT_W + 12);
		if (slots[s] >= 0)
		{
			local src = SYN_INST[Math.floor(slots[s] / 16)];
			local sb = synSlotBlock(slots[s]);
			plan.boxes.push([sx, y, SY_SLOT_W, SY_BOX_H, synTitle(sb[0], ft), 1, "EMPRESTADO DO " + src.n]);
			local vs = [];
			local ts = [];
			for (it in sb[1]) if (synShow(it[0], om)) { vs.push(it); ts.push(synTipo(it[0])); }
			local cs = edCols(ts, SY_KC, ED_SEL_W);
			// a caixa é fixa: a sobra (ou a falta) é dividida entre as colunas
			local dif = cs.length > 0 ? Math.min(56, Math.floor((SY_SLOT_W - edSoma(cs)) / cs.length)) : 0;
			for (c in cs) c[1] = c[1] + dif;
			local ce = edCells(cs, sx, y, SY_BOX_H, EK_SIZE, 14, vs.length);
			for (j = 0; j < vs.length; j++) plan.knobs.push([vs[j][0], synLabel(vs[j][1], ft), ce[j]]);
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
const var InstPrev = makeEditButtonIn("InstPrev", "<", 798, 36, 32, 30);
const var InstNext = makeEditButtonIn("InstNext", ">", 1110, 36, 32, 30);
const var SaidaBtn = makeEditButtonIn("SaidaBtn", "SAIDA / AMP / VOCODER", 514, 642, 230, 36);
// CLASSICOS: a página dos ajustes que os synths de época têm a mais (no alto, antes do INSTRUMENTO)
const var ClassicBtn = makeEditButtonIn("ClassicBtn", "CLASSICOS: ENV FILTRO / OSC 2 / ANEL", 470, 36, 316, 30);
// MORPH / ARPEJO: a roda, o aftertouch e o pedal movendo vários ajustes; arpejo no TEMPO
const var MorphBtn = makeEditButtonIn("MorphBtn", "MORPH / ARPEJO", 756, 642, 200, 36);
// abre a tela BOUTIQUE (o clique é ligado no KVBoutique.js); lugar e largura no editFooter
const var BqOpenBtn = makeEditButtonIn("BqOpenBtn", "ABRIR BOUTIQUE", 514, 642, 280, 36);
const var SY_ADD = [];
const var SY_PREV = [];
const var SY_NEXT = [];
const var SY_PUT = [];
const var SY_CANCEL = [];
const var SY_DEL = [];
for (i = 0; i < 2; i++)
{
	SY_ADD.push(makeEditButtonIn("SlotAdd" + i, "+ EMPRESTAR UM BLOCO DE OUTRO INSTRUMENTO", 0, 0, 10, 10));
	SY_PREV.push(makeEditButtonIn("SlotPrev" + i, "<", 0, 0, 10, 10));
	SY_NEXT.push(makeEditButtonIn("SlotNext" + i, ">", 0, 0, 10, 10));
	SY_PUT.push(makeEditButtonIn("SlotPut" + i, "COLOCAR", 0, 0, 10, 10));
	SY_CANCEL.push(makeEditButtonIn("SlotCancel" + i, "CANCELAR", 0, 0, 10, 10));
	SY_DEL.push(makeEditButtonIn("SlotDel" + i, "TIRAR", 0, 0, 10, 10));
}
inline function synHideExtra()
{
	local i = 0;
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
ClassicBtn.set("visible", false);
MorphBtn.set("visible", false);

inline function synSave() { KVSynEdit.setValue({inst: SYN_ED.inst, slots: SYN_ED.slots}); }
inline function synLoad()
{
	local v = KVSynEdit.getValue();
	local i = 0;
	if (isDefined(v.inst) && isDefined(v.slots))
		for (i = 0; i < 4; i++)
		{
			SYN_ED.inst[i] = v.inst[i];
			SYN_ED.slots[i] = [v.slots[i][0], v.slots[i][1]];
		}
}
inline function synSlotsUsed(l) { return SYN_ED.slots[l][0] >= 0 || SYN_ED.slots[l][1] >= 0; }
// instrumento da camada: o escolhido; sem escolha (ou se o motor/filtro mudou pelo painel), o que bate
inline function synDetect()
{
	local l = LAYER.syn;
	local om = Math.round(kvGet("OscMode"));
	local ft = Math.round(kvGet("FilterType"));
	local ci = SYN_ED.inst[l];
	local j = 0;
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
inline function synHybrid(l)
{
	local ci = SYN_ED.inst[l];
	if (ci <= 0) return false;
	return synSlotsUsed(l) || Math.round(kvGet("OscMode")) != SYN_INST[ci].e || Math.round(kvGet("FilterType")) != SYN_INST[ci].f;
}
// visor de cada knob
inline function synFmt(it, v)
{
	local om = Math.round(kvGet("OscMode"));
	local f = isDefined(it.f) ? it.f : "";
	local i = Math.round(v);
	if (f == "wave")
	{
		if (om == 0) return LISTS.wave[i];
		if (isDefined(LISTS["sub" + om])) return LISTS["sub" + om][i];
		return fmtNum(i + 1, 0);
	}
	if (f == "table") return om == 1 ? wavetableName(i) : fmtNum(i + 1, 0);
	if (f == "ctrl") return om == 0 ? SYN_CTRL[Math.round(kvGet("Waveform"))] + " " + fmtTen(v) : fmtTen(v);
	if (f == "fmpatch") return i < FM_NAMES.length ? FM_NAMES[i] : "Voz " + fmtNum(i + 1, 0);
	if (f == "fmalg") return i == 0 ? "DA VOZ" : fmtNum(i, 0); // 0 = o algoritmo da voz; 1..88 = o número
	return formatValue(it.e, v);
}
inline function synVals()
{
	local vals = [];
	local i = 0;
	for (i = 0; i < SYN_ED.items.length; i++)
	{
		local it = SYN_IT[SYN_ED.items[i]];
		if (SYN_ED.vpos[i][2] > 0) vals.push([SYN_ED.vpos[i][0], SYN_ED.vpos[i][1], SYN_ED.vpos[i][2], synFmt(it, kvGet(it.p))]);
	}
	EditPanel.data.vals = vals;
}
inline function synHeader()
{
	local l = LAYER.syn;
	local ci = SYN_ED.inst[l];
	EditPanel.data.title = "SYNTH  -  CAMADA " + LAYER_ABC[l];
	EditPanel.data.sub = "Motor " + LISTS.osc[Math.round(kvGet("OscMode"))] + " + filtro " + LISTS.filter[Math.round(kvGet("FilterType"))] + (ci > 0 ? ". Embaixo: EMPRESTAR um bloco de outro instrumento." : ". LIVRE: ajustes basicos; mais ajustes em CLASSICOS.");
	EditPanel.data.head = {inst: SYN_INST[ci].n, hybrid: synHybrid(l)};
}
// põe os knobs e os botões das vagas no lugar
inline function synLayout()
{
	local l = LAYER.syn;
	local ci = SYN_ED.inst[l];
	local om = Math.round(kvGet("OscMode"));
	local ft = Math.round(kvGet("FilterType"));
	local s = 0;
	local idx = 0;
	for (kk in EDIT_KNOBS) kk.set("visible", false);
	edSelsSome();
	synHideExtra();
	SYN_ED.layer = l;
	for (s = 0; s < 2; s++)
	{
		SYN_ED.opts[s] = ci > 0 && SYN_ED.slots[l][s] < 0 ? synOptions(ci, SYN_ED.slots[l], s) : [];
		if (SYN_ED.pick[s] >= SYN_ED.opts[s].length) SYN_ED.pick[s] = -1;
	}
	local plan = synPlan(ci, om, ft, SYN_ED.slots[l], SYN_ED.pick, SYN_ED.opts);
	local labels = [];
	SYN_ED.items = [];
	SYN_ED.vpos = [];
	for (e in plan.knobs)
	{
		if (idx < EDIT_KNOBS.length)
		{
			local it = SYN_IT[e[0]];
			local k = EDIT_KNOBS[idx];
			local r = KVP_RANGE[KVP[it.p]];
			k.set("min", r[0]);
			k.set("max", r[1]);
			k.set("defaultValue", r[2]);
			k.set("stepSize", isDefined(it.s) ? it.s : ((r[1] - r[0]) > 20 ? 1 : 0.01));
			k.set("middlePosition", isDefined(it.m) ? it.m : (r[0] + r[1]) / 2);
			local ce = e[2];
			k.setValue(kvGet(it.p));
			SYN_ED.items.push(e[0]);
			if (ce[7] == 1)
			{
				edSelPlace(k, e[1], isDefined(it.e) && isDefined(it.e.list) && it.e.list == "onoff", ce[0], ce[1], ce[2], ce[3]);
				SYN_ED.vpos.push([0, 0, 0]);
				labels.push([ce[4], ce[5], ce[6], e[1], 14]);
			}
			else
			{
				knobTamanho(k, ce[0], ce[1], ce[2], TIRA56);
				k.set("visible", true);
				labels.push([ce[4], ce[5], ce[6], e[1], 14]);
				SYN_ED.vpos.push([ce[4] + (ce[6] - Math.min(ce[6] - 2, 84)) / 2, ce[5] + 15, Math.min(ce[6] - 2, 84)]);
			}
			idx++;
		}
	}
	// botões das vagas
	for (b in plan.boxes)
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
inline function synOpen()
{
	synLoad();
	SYN_ED.pick[0] = -1;
	SYN_ED.pick[1] = -1;
	synDetect();
	synLayout();
}
inline function synRefresh()
{
	synLayout();
	EditPanel.repaint();
}
// escolher o instrumento: põe o motor e o filtro dele e esvazia as vagas
// valor "original" de um ajuste no instrumento (SYN_INST_DEF) ou o padrão do motor
inline function synDefault(p, name)
{
	if (isDefined(SYN_INST_DEF[name]) && isDefined(SYN_INST_DEF[name][p])) return SYN_INST_DEF[name][p];
	return KVP_RANGE[KVP[p]][2];
}
inline function synInstDefaults(ci)
{
	if (ci <= 0 || !isDefined(SYN_INST_DEF[SYN_INST[ci].n])) return;
	local d = SYN_INST_DEF[SYN_INST[ci].n];
	for (pn in ["NotePrioMode", "VelAmp", "VelFilter", "GlideMode"]) if (isDefined(d[pn])) kvSet(pn, d[pn]);
}
// o LFO TRIG (SH-101) desliga ao escolher um instrumento que não mostra o ajuste: senão o som ficaria
// picotado pelo LFO sem nada na página dizendo por quê
inline function synInstLfoTrig(ci)
{
	local tem = false;
	if (!isDefined(KVP["EnvLfoTrigOn"])) return;
	for (b in SYN_INST[ci].b) for (it in b[1]) if (it[0] == "ltrig") tem = true;
	if (!tem) kvSet("EnvLfoTrigOn", 0);
}
inline function synSetInst(ci)
{
	local l = LAYER.syn;
	SYN_ED.inst[l] = ci;
	SYN_ED.slots[l] = [-1, -1];
	SYN_ED.pick[0] = -1;
	SYN_ED.pick[1] = -1;
	if (ci > 0)
	{
		kvSet("OscMode", SYN_INST[ci].e);
		kvSet("FilterType", SYN_INST[ci].f);
		kvSet("FilterOn", SYN_INST[ci].flt);
		synInstDefaults(ci);
		synInstLfoTrig(ci);
		syncSynthPanel();
	}
	synSave();
	synRefresh();
}
// instrumento pelo nome (o i dos sons): -1 quando não existe
inline function synInstFind(nome)
{
	local j = 0;
	for (j = 1; j < SYN_INST.length; j++) if (SYN_INST[j].n == nome) return j;
	return -1;
}
// o som escolhido já pôs os valores; aqui só a página do EDITAR muda para o instrumento dele
inline function synInstBySound(nome)
{
	local ci = synInstFind(nome);
	if (ci < 0) return;
	SYN_ED.inst[LAYER.syn] = ci;
	SYN_ED.slots[LAYER.syn] = [-1, -1];
	SYN_ED.pick[0] = -1;
	SYN_ED.pick[1] = -1;
	synSave();
}
// nome do instrumento da camada para gravar junto com o som ("" = LIVRE ou misturado)
inline function synInstNameNow()
{
	local ci = SYN_ED.inst[LAYER.syn];
	if (ci <= 0 || synHybrid(LAYER.syn)) return "";
	return SYN_INST[ci].n;
}
HOOK.synInst = function(nome) { synInstBySound(nome); };
HOOK.synInstName = function() { return synInstNameNow(); };
inline function onInstStep(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	local n = SYN_INST.length;
	local d = component == InstNext ? 1 : n - 1;
	synSetInst((SYN_ED.inst[LAYER.syn] + d) % n);
}
InstPrev.setControlCallback(onInstStep);
InstNext.setControlCallback(onInstStep);
// EMPRESTAR: + abre a escolha, < > trocam, COLOCAR põe, CANCELAR fecha, TIRAR devolve o original
inline function synPut(s, code)
{
	local l = LAYER.syn;
	local src = SYN_INST[Math.floor(code / 16)];
	local kind = synSlotBlock(code)[2];
	SYN_ED.slots[l][s] = code;
	if (kind == "osc") kvSet("OscMode", src.e);
	if (kind == "flt") { kvSet("FilterType", src.f); kvSet("FilterOn", 1); }
	syncSynthPanel();
}
inline function synTake(s)
{
	local l = LAYER.syn;
	local cur = SYN_INST[SYN_ED.inst[l]];
	local code = SYN_ED.slots[l][s];
	local kind = synSlotBlock(code)[2];
	SYN_ED.slots[l][s] = -1;
	if (kind == "osc") kvSet("OscMode", cur.e);
	if (kind == "flt") { kvSet("FilterType", cur.f); kvSet("FilterOn", cur.flt); }
	if (isDefined(SYN_EXTRA_KIND[kind]))
	{
		// bloco que o instrumento não tem: volta ao neutro, a não ser que a página também mostre o ajuste
		local keep = {};
		for (b in cur.b) for (it in b[1]) keep[it[0]] = 1;
		for (it in synSlotBlock(code)[1])
			if (!isDefined(keep[it[0]])) kvSet(SYN_IT[it[0]].p, synDefault(SYN_IT[it[0]].p, cur.n));
	}
	syncSynthPanel();
}
inline function onSlotButton(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	local s = 0;
	for (s = 0; s < 2; s++)
	{
		local n = SYN_ED.opts[s].length;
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
inline function synKnob(i, value)
{
	if (i < 0 || i >= SYN_ED.items.length) return;
	local it = SYN_IT[SYN_ED.items[i]];
	kvSet(it.p, value);
	if (it.y >= 1) syncSynthPanel();
	if (it.y == 2) SYN_ED.dirty = 1;
	synVals();
	synHeader();
	EditPanel.repaint();
}
// RESTAURAR ORIGINAL na página do synth: volta os ajustes, mas mantém o instrumento (motor e filtro)
inline function synRestore()
{
	for (id in SYN_ED.items)
	{
		local p = SYN_IT[id].p;
		if (p != "OscMode" && p != "FilterType" && p != "FilterOn") kvSet(p, KVP_RANGE[KVP[p]][2]);
	}
	synInstDefaults(SYN_ED.inst[LAYER.syn]);
	syncSynthPanel();
}

inline function ampSection() { return EDIT_AMP_SEC[editPage]; }
inline function ampPresetCount() { return AMP_FACTORY.length + AMP_USER.length; }
inline function ampPreset(i) { return i < AMP_FACTORY.length ? AMP_FACTORY[i] : AMP_USER[i - AMP_FACTORY.length]; }
// posição do preset igual ao que está valendo na seção (-1 = ajuste livre): cada seção tem o seu
inline function ampFind(s)
{
	local i = 0;
	local k = 0;
	local j = 0;
	local igual = true;
	local n = ampPresetCount();
	for (k = 0; k < n; k++)
	{
		// começa pelo último escolhido: dois presets podem ter os mesmos valores
		i = (ampPresetIndex + k) % n;
		igual = true;
		for (j = 0; j < AMP_FIELDS.length; j++)
			if (igual && Math.abs(kvGet(s + AMP_FIELDS[j][0]) - ampPreset(i).v[j]) > 0.002) igual = false;
		if (igual) return i;
	}
	return -1;
}
// linha do AMP: preset e os nomes do que está escolhido (os botões TIPO giram por número)
inline function ampInfo()
{
	if (!isDefined(EDIT_AMP_SEC[editPage])) { EditPanel.data.ampLine = ""; return; }
	local s = ampSection();
	local on = kvGet(s + "RigOn") > 0.5 ? "" : "  (DESLIGADO)";
	local ip = ampFind(s);
	if (ip >= 0) ampPresetIndex = ip;
	EditPanel.data.ampLine = (ip >= 0 ? ampPreset(ip).nome : "Ajuste livre") + (ip == 0 ? "" : on);
}
inline function ampRefreshKnobs()
{
	local s = ampSection();
	local i = 0;
	for (i = 0; i < AMP_FIELDS.length; i++) AMP_KNOBS[i].setValue(kvGet(s + AMP_FIELDS[i][0]));
	ampInfo();
	edVals();
	EditPanel.repaint();
	for (q in ED_SELS) if (q.get("visible")) q.repaint();
}
inline function ampApplyPreset(i)
{
	local s = ampSection();
	local p = ampPreset(i);
	local j = 0;
	for (j = 0; j < AMP_FIELDS.length; j++) kvSet(s + AMP_FIELDS[j][0], p.v[j]);
	ampRefreshKnobs();
}
inline function onAmpStep(component, value)
{
	if (value < 0.5 || !isDefined(EDIT_AMP_SEC[editPage])) return;
	local n = ampPresetCount();
	ampPresetIndex = (ampPresetIndex + (component == AmpNext ? 1 : n - 1)) % n;
	ampApplyPreset(ampPresetIndex);
}
AmpPrev.setControlCallback(onAmpStep);
AmpNext.setControlCallback(onAmpStep);
// salva o ajuste atual como preset do usuário (kvnord\amp-presets.json)
inline function onAmpSave(component, value)
{
	if (value < 0.5 || !isDefined(EDIT_AMP_SEC[editPage])) return;
	local s = ampSection();
	local v = [];
	for (f in AMP_FIELDS) v.push(kvGet(s + f[0]));
	AMP_USER.push({nome: "Meu preset " + (AMP_USER.length + 1), v: v});
	if (!AMP_USER_FILE.writeObject({lista: AMP_USER}))
	{
		AMP_USER.removeElement(AMP_USER.length - 1);
		EditPanel.data.info = "NAO GRAVOU: confira o disco";
		EditPanel.repaint();
		return;
	}
	ampPresetIndex = ampPresetCount() - 1;
	ampInfo();
	EditPanel.repaint();
}
AmpSave.setControlCallback(onAmpSave);
inline function onAmpKnob(component, value)
{
	local i = AMP_KNOBS.indexOf(component);
	if (i < 0 || !isDefined(EDIT_AMP_SEC[editPage])) return;
	kvSet(ampSection() + AMP_FIELDS[i][0], value);
	ampInfo();
	edVals();
	EditPanel.repaint();
}
for (k in AMP_KNOBS) k.setControlCallback(onAmpKnob);

// ---------- IRs no EDITAR de cada motor: falante (AMP), caixa Leslie e corpo do piano ----------
// O motor separa os IRs por tipo (pasta C:\KV\IR\Gabinete, \Leslie, \Reverb, \Corpo, ou pela
// duração) e grava em kvnord\irs-gabinete.txt / irs-leslie.txt / irs-corpo.txt uma linha
// "pasta|nome" por IR. Parâmetro: 0 = modelado/desligado, 1 = IR de fábrica (não há no corpo),
// 2.. = IR da lista (2 = linha 1). PASTA < > passa por MODELADO, FABRICA e as pastas, com as do
// motor em edição primeiro (Rhodes, Wurli, CP, B3...); IR < > anda dentro da pasta.
// Cada página mostra os IRs do seu motor: piano acústico e CP = corpo + falante; Rhodes, Wurli e
// Clavinet = falante; órgão = Leslie + falante; synth = falante. A última escolha de cada motor
// fica em kvnord\ir-por-motor.json e volta quando o motor é escolhido de novo no painel.
// 0 falante, 1 Leslie, 2 corpo
const var IR_FILES = [KV_ROOT + "/KVStage/kvnord/irs-gabinete.txt", KV_ROOT + "/KVStage/kvnord/irs-leslie.txt", KV_ROOT + "/KVStage/kvnord/irs-corpo.txt"];
const var IR_TITLES = ["IR DO FALANTE", "IR DA LESLIE", "IR DO CORPO"];
const var IR_KEYS = ["cab", "les", "body"];
// valores fixos antes das pastas: [modelado, fábrica] (o corpo só tem "desligado")
const var IR_FIXED = [[0, 1], [0, 1], [0]];
const var IR_LISTS = [{folders: [], items: []}, {folders: [], items: []}, {folders: [], items: []}];
const var ENGINE_WORDS = {
	"piano": ["PIANO", "GRAND", "CAUDA", "ARMARIO", "UPRIGHT", "STEINWAY", "BOSENDORFER", "TAMPO"],
	"rhodes": ["RHODES", "FENDER", "MK1", "MKI", "STAGE 73"],
	"suitcase": ["SUITCASE", "RHODES", "FENDER"],
	"wurli": ["WURLI", "200A", "140B"],
	"clav": ["CLAV", "D6", "HOHNER"],
	"cp70": ["CP70", "CP-70", "CP 70", "CP", "YAMAHA", "ELECTRIC GRAND"],
	"cp80": ["CP80", "CP-80", "CP 80", "CP", "YAMAHA", "ELECTRIC GRAND"],
	"b3": ["B3", "HAMMOND", "LESLIE", "122", "147", "ORGAO", "ORGAN"],
	"vox": ["VOX", "CONTINENTAL", "ORGAO", "ORGAN"],
	"farfisa": ["FARFISA", "ORGAO", "ORGAN"],
	"tubos": ["TUBO", "PIPE", "IGREJA", "CHURCH", "ORGAO", "ORGAN"],
	"synth": ["SYNTH", "SINT", "MOOG", "JUNO", "JUPITER", "PROPHET", "OBERHEIM", "MINIMOOG"]
};
inline function irLoad(t)
{
	local L = IR_LISTS[t];
	L.folders.clear();
	L.items.clear();
	for (line in fileLines(FileSystem.fromAbsolutePath(IR_FILES[t])))
	{
		local parts = line.split("|");
		local folder = parts.length > 1 ? parts[0] : "Geral";
		local name = parts.length > 1 ? parts[1] : parts[0];
		local fi = L.folders.indexOf(folder);
		if (fi < 0) { L.folders.push(folder); fi = L.folders.length - 1; }
		L.items.push([fi, name]);
	}
}
// seção de cada seletor na página aberta
inline function irSection(t) { return t == 0 ? ampSection() : (t == 1 ? "Organ" : "Piano"); }
inline function irParam(t) { return t == 0 ? ampSection() + "RigCabIR" : (t == 1 ? "LeslieIR" : "PianoBodyIR"); }
inline function irValue(t) { return Math.round(kvGet(irParam(t))); }
// a pasta tem o nome do motor?
inline function irFolderMatches(name, eng)
{
	local up = name.toUpperCase();
	for (w in ENGINE_WORDS[eng]) if (up.indexOf(w) >= 0) return true;
	return false;
}
// ordem das pastas para o motor: as dele primeiro, depois as outras (ordem do disco)
inline function irFolderOrder(t)
{
	local eng = engineOf(irSection(t));
	local L = IR_LISTS[t];
	local first = [];
	local rest = [];
	local f = 0;
	for (f = 0; f < L.folders.length; f++)
	{
		if (irFolderMatches(L.folders[f], eng)) first.push(f);
		else rest.push(f);
	}
	for (f in rest) first.push(f);
	return first;
}
// posição no 1º nível (fixos e depois as pastas na ordem do motor)
inline function irFolderPos(t, v)
{
	local fixed = IR_FIXED[t];
	if (v < 2) return Math.max(0, fixed.indexOf(v));
	local it = IR_LISTS[t].items[v - 2];
	if (!isDefined(it)) return 0;
	return fixed.length + irFolderOrder(t).indexOf(it[0]);
}
inline function irFirstOf(t, f)
{
	local i = 0;
	local items = IR_LISTS[t].items;
	for (i = 0; i < items.length; i++) if (items[i][0] == f) return i + 2;
	return 0;
}
// textos dos dois visores
inline function irTexts(t)
{
	local v = irValue(t);
	local L = IR_LISTS[t];
	if (v < 2 && t == 2) return ["DESLIGADO", "sem IR de corpo"];
	if (v == 0) return ["MODELADO", "filtros do modelo"];
	local second = "";
	if (t == 0 && Math.round(kvGet(ampSection() + "RigAmpType")) == 0) second = "(escolha um gabinete)";
	if (v == 1) return ["FABRICA", second != "" ? second : (t == 0 ? AMP_CAB_NAMES[Math.round(kvGet(ampSection() + "RigAmpType"))] : "Caixa 122 + sala")];
	local it = L.items[v - 2];
	if (!isDefined(it)) return ["?", "IR " + (v - 1) + " nao encontrado"];
	local n = 0;
	local k = 0;
	local i = 0;
	for (i = 0; i < L.items.length; i++)
		if (L.items[i][0] == it[0]) { n++; if (i == v - 2) k = n; }
	local fname = L.folders[it[0]];
	if (irFolderMatches(fname, engineOf(irSection(t)))) fname = "> " + fname;
	return [fname, second != "" ? second : it[1] + "  " + k + "/" + n];
}
// memória por motor: grava a escolha atual
inline function irRemember(t)
{
	local eng = engineOf(irSection(t));
	if (!isDefined(irMem[eng])) irMem[eng] = {};
	irMem[eng][IR_KEYS[t]] = irValue(t);
	if (isDefined(IR_MEM_FILE)) IR_MEM_FILE.writeObject(irMem);
}
// botões: [pasta <, pasta >, IR <, IR >] de cada seletor
const var IR_BTNS = [];
for (i = 0; i < 12; i++)
{
	var ib = makeEditButtonIn("IrBtn" + i, i % 2 == 0 ? "<" : ">", 0, 0, 24, 24);
	ib.set("visible", false);
	IR_BTNS.push(ib);
}
// MISTURA do corpo
const var IrBodyMix = Content.addKnob("IrBodyMix", 0, 0);
IrBodyMix.set("parentComponent", "EditPanel");
IrBodyMix.set("filmstripImage", "{PROJECT_FOLDER}kv/knob40.png");
IrBodyMix.set("numStrips", 101);
knobTamanho(IrBodyMix, 0, 0, 40, TIRA40);
IrBodyMix.set("showTextBox", false);
IrBodyMix.set("showValuePopup", "Above");
IrBodyMix.set("saveInPreset", false);
IrBodyMix.set("min", 0);
IrBodyMix.set("max", 1);
IrBodyMix.set("defaultValue", 0.5);
IrBodyMix.set("visible", false);
inline function onIrBodyMix(component, value) { kvSet("PianoBodyMix", value); }
IrBodyMix.setControlCallback(onIrBodyMix);
// largura do bloco de cada seletor
inline function irWidth(t) { return t == 2 ? 266 : 206; }
// onde está cada seletor (x, y) na página aberta; -1 = não aparece
const var IR_POS = [[-1, -1], [-1, -1], [-1, -1]];
inline function irPlace(t, x, y0, boxes, labels, alt)
{
	local y = y0 + Math.floor((alt - 126) / 3);
	local w = irWidth(t);
	local k = 0;
	IR_POS[t][0] = x;
	IR_POS[t][1] = y;
	boxes.push([x, y0, w, alt, IR_TITLES[t]]);
	labels.push([x, y + 25, 206, "PASTA"]);
	labels.push([x, y + 73, 206, "IR"]);
	IR_BTNS[t * 4].setPosition(x + 8, y + 40, 24, 24);
	IR_BTNS[t * 4 + 1].setPosition(x + 174, y + 40, 24, 24);
	IR_BTNS[t * 4 + 2].setPosition(x + 8, y + 88, 24, 24);
	IR_BTNS[t * 4 + 3].setPosition(x + 174, y + 88, 24, 24);
	for (k = 0; k < 4; k++) IR_BTNS[t * 4 + k].set("visible", true);
	if (t == 2)
	{
		IrBodyMix.setPosition(x + 214, y + 50, 40, 40);
		IrBodyMix.setValue(kvGet("PianoBodyMix"));
		IrBodyMix.set("visible", true);
		labels.push([x + 204, y + 96, 60, "MISTURA"]);
	}
	if (IR_LISTS[t].items.length == 0) irLoad(t);
}
inline function irInfo()
{
	local d = [];
	local t = 0;
	for (t = 0; t < 3; t++)
	{
		if (IR_POS[t][0] < 0) continue;
		local tx = irTexts(t);
		d.push([IR_POS[t][0] + 36, IR_POS[t][1] + 40, 134, tx[0]]);
		d.push([IR_POS[t][0] + 36, IR_POS[t][1] + 88, 134, tx[1]]);
	}
	EditPanel.data.irDisp = d;
}
inline function irHide()
{
	for (b in IR_BTNS) b.set("visible", false);
	IrBodyMix.set("visible", false);
	IR_POS[0][0] = -1;
	IR_POS[1][0] = -1;
	IR_POS[2][0] = -1;
	EditPanel.data.irDisp = [];
}
// seletores de cada página que seguem a fileira dos blocos (o falante fica no AMP e a Leslie
// ao lado do bloco LESLIE)
inline function irSideBlocks(page)
{
	if (page == "piano") return [2];
	if (page == "ep")
	{
		local pm = Math.round(kvGet("PianoModel"));
		if (pm == 5 || pm == 6) return [2];
	}
	return [];
}
inline function onIrBtn(component, value)
{
	if (value < 0.5 || editPage == "") return;
	local i = IR_BTNS.indexOf(component);
	local t = Math.floor(i / 4);
	local k = i % 4;
	local L = IR_LISTS[t];
	if (L.items.length == 0) irLoad(t); // a lista pode ter ficado pronta depois de abrir
	local v = irValue(t);
	local dir = k % 2 == 0 ? -1 : 1;
	if (k < 2)
	{
		// pasta: fixos (MODELADO/FABRICA ou DESLIGADO) e as pastas, as do motor primeiro
		local fixed = IR_FIXED[t];
		local order = irFolderOrder(t);
		local n = fixed.length + order.length;
		local p = (irFolderPos(t, v) + dir + n) % n;
		v = p < fixed.length ? fixed[p] : irFirstOf(t, order[p - fixed.length]);
	}
	else if (v >= 2 && isDefined(L.items[v - 2]))
	{
		// IR seguinte/anterior dentro da mesma pasta (dá a volta)
		local f = L.items[v - 2][0];
		local j = v - 2;
		local c = 0;
		for (c = 0; c < L.items.length; c++)
		{
			j = (j + dir + L.items.length) % L.items.length;
			if (L.items[j][0] == f) break;
		}
		v = j + 2;
	}
	kvSet(irParam(t), v);
	irRemember(t);
	irInfo();
	EditPanel.repaint();
}
for (b in IR_BTNS) b.setControlCallback(onIrBtn);

// ---------- efeitos do módulo (resumo na página) ----------
inline function fxRaw(chain, k)
{
	local n = chain + k;
	if (!isDefined(KVP[n])) return -1;
	return kvValues[KVP[n] - KVP_OFFSET];
}
inline function fxPct(chain, k)
{
	local n = chain + k;
	if (!isDefined(KVP[n])) return "-";
	local r = KVP_RANGE[KVP[n]];
	return fmtNum((kvValues[KVP[n] - KVP_OFFSET] - r[0]) / (r[1] - r[0]) * 100, 0) + "%";
}
inline function fxName(list, v)
{
	local i = Math.round(v);
	if (i < 0 || i >= list.length) return "-";
	return list[i];
}
inline function editFxRows()
{
	local f = EDIT_FOCUS[editPage];
	local chain = (f == 0 || FX_SEL[f] == 0) ? FX_CHAIN[f] : FX_LAYER_CHAIN[f][FX_SEL[f] - 1];
	local rows = [];
	rows.push([fxRaw(chain, "Mod1On") > 0.5, "MOD 1", fxName(LISTS.mod1, fxRaw(chain, "Mod1Type")), "RATE " + fxPct(chain, "Mod1Rate") + "  AMOUNT " + fxPct(chain, "Mod1Amount")]);
	rows.push([fxRaw(chain, "Mod2On") > 0.5, "MOD 2", fxName(LISTS.mod2, fxRaw(chain, "Mod2Type")), "RATE " + fxPct(chain, "Mod2Rate") + "  AMOUNT " + fxPct(chain, "Mod2Amount")]);
	rows.push([fxRaw(chain, "AmpOn") > 0.5, "AMP / EQ", fxName(LISTS.amp, fxRaw(chain, "AmpType")), "DRIVE " + fxPct(chain, "Drive") + "  BASS " + fxPct(chain, "Bass") + "  MID " + fxPct(chain, "Mid") + "  TREBLE " + fxPct(chain, "Treble")]);
	rows.push([fxRaw(chain, "CompOn") > 0.5, "COMP", fxName(LISTS.comp, fxRaw(chain, "CompFast")), "AMOUNT " + fxPct(chain, "CompAmount")]);
	rows.push([fxRaw(chain, "DelayOn") > 0.5, "DELAY", fxName(LISTS.delay, fxRaw(chain, "DelayPingPong")), "TIME " + fmtNum(fxRaw(chain, "DelayTime"), 0) + " ms  FEEDB " + fxPct(chain, "DelayFeedback") + "  MIX " + fxPct(chain, "DelayMix")]);
	rows.push([fxRaw(chain, "ReverbOn") > 0.5, "REVERB", fxName(LISTS.reverb, fxRaw(chain, "ReverbType")), "MIX " + fxPct(chain, "ReverbMix")]);
	EditPanel.data.fx = rows;
	local camada = (f == 0) ? "SAIDA GERAL" : (FX_SEL[f] == 0 ? "TODAS AS CAMADAS" : "CAMADA " + LAYER_ABC[FX_SEL[f] - 1]);
	EditPanel.data.fxTitle = "EFEITOS DO " + ["MASTER", "PIANO", "SYNTH", "ORGAO"][f] + "  (" + camada + ")";
}
// a coluna EFFECTS da direita passa a mostrar a cadeia do módulo em edição
inline function editFocus(f)
{
	local i = 0;
	focus = f;
	for (i = 0; i < FOCUS.length; i++)
	{
		Content.getComponent(FOCUS[i]).setValue(i == f ? 1 : 0);
		Content.getComponent(FOCUS[i] + "_Led").setValue(i == f ? 1 : 0);
	}
	refreshFx();
}
// o que a página escreve e pode mudar sozinho; igual ao da última vez, não precisa desenhar de novo
inline function editTexto()
{
	local d = EditPanel.data;
	local s = d.title + d.sub + d.fxTitle + d.ampLine + (isDefined(d.head.inst) ? d.head.inst + d.head.hybrid : "");
	for (r in d.fx) s += r[0] + r[1] + r[2] + r[3];
	for (r in d.irDisp) s += r[0] + "," + r[1] + r[3];
	for (r in d.vals) s += r[0] + "," + r[1] + r[3];
	return s;
}
const var EDIT_VISTO = {t: ""};
// o resumo acompanha o que muda na coluna EFFECTS enquanto a página está aberta
EditPanel.setTimerCallback(function()
{
	var s = "";
	var novo = false;
	if (editPage == "") { this.stopTimer(); return; }
	editFxRows();
	ampInfo();
	irInfo();
	if (editPage == "synth")
	{
		if (SYN_ED.layer != LAYER.syn) { synOpen(); novo = true; }
		else if (SYN_ED.dirty == 1) { SYN_ED.dirty = 0; synLayout(); novo = true; }
		synVals();
		synHeader();
	}
	else edVals();
	s = editTexto();
	if (novo || s != EDIT_VISTO.t) { EDIT_VISTO.t = s; this.repaint(); for (q in ED_SELS) if (q.get("visible")) q.repaint(); }
});

// ---------- montar a página ----------
inline function editHideAll()
{
	for (k in EDIT_KNOBS) k.set("visible", false);
	for (k in AMP_KNOBS) k.set("visible", false);
	for (r in D6_ROCKERS) r.set("visible", false);
	D6Mute.set("visible", false);
	irHide();
	edSelsSome();
	edListaFecha();
	synHideExtra();
	ED_USO.vpos = [];
	EditPanel.data.vals = [];
	EditPanel.data.head = {};
}
// blocos da página. O CP-70 e o CP-80 não usam ANO / MODELO (é do Rhodes e do Wurlitzer): sem ele, o IR DO CORPO, que só
// eles têm, cabe na segunda fileira em vez de cair por cima do AMP
inline function editSemAno(page) { return page == "ep" && isDefined(KVP["RhodesVariant"]) && Math.round(kvGet("PianoModel")) >= 5; }
inline function editGrupos(page)
{
	local todos = EDIT_GROUPS[page];
	if (!editSemAno(page)) return todos;
	local o = [];
	for (g in todos) if (g[0] != "ANO / MODELO") o.push(g);
	return o;
}
// tipo do item: 1 = visor de escolha, 0 = knob
inline function edTipo(id) { return isDefined(ED_LISTA[id]) || ED_LIGA.indexOf(id) >= 0 ? 1 : 0; }
// monta os blocos da página (sem lugar ainda): colunas, itens e os blocos de IR
inline function edBlocos(page, kc)
{
	local bl = [];
	local idx = editSemAno(page) ? 2 : 0; // os dois de ANO / MODELO são os primeiros da lista
	local j = 0;
	for (g in editGrupos(page))
	{
		local b = {cols: [], w: 0, row: 0, x: 0, nome: g[0], tipo: g[2], de: idx, n: g[1], ir: -1};
		if (g[2] == "r") b.w = g[1] * 68 + 16;
		else if (g[2] == "m") b.w = 252;
		else
		{
			local tipos = [];
			for (j = 0; j < g[1]; j++) tipos.push(edTipo(EDIT_PAGES[page][idx + j][0]));
			b.cols = edCols(tipos, kc, ED_SEL_W);
			idx += g[1];
		}
		bl.push(b);
		if (g[0] == "LESLIE") bl.push({cols: [], w: 206, row: 0, x: 0, nome: "", tipo: "ir", de: 0, n: 0, ir: 1});
	}
	for (st in irSideBlocks(page)) bl.push({cols: [], w: irWidth(st), row: 0, x: 0, nome: "", tipo: "ir", de: 0, n: 0, ir: st});
	return bl;
}
// tamanhos tentados, do maior para o menor: [knob, coluna, altura do nome, altura do bloco]
const var ED_TAM = [[64, 92, 14, 150], [62, 80, 14, 150], [58, 72, 14, 150], [56, 72, 14, 126], [50, 72, 14, 126]];
const var ED_CLAV = [56, 72, 14, 122]; // as chaves do D6 são altas: a fileira de baixo é mais baixa
// distribui os blocos (x 28..744) e põe cada controle no lugar
inline function editLayout(page)
{
	local list = EDIT_PAGES[page];
	local boxes = [];
	local labels = [];
	local vpos = [];
	local temAmp = isDefined(EDIT_AMP_SEC[page]);
	local limite = temAmp ? 424 : 636;
	local rock = 0;
	local j = 0;
	local t = [];
	local bl = [];
	local tops = [];
	local certo = false;
	for (sz in ED_TAM)
	{
		if (!certo)
		{
			t = page == "clav" ? ED_CLAV : sz;
			bl = edBlocos(page, t[1]);
			local nr = edFlow(bl, 28, 744);
			local y = 96;
			tops = [];
			for (j = 0; j < nr; j++)
			{
				tops.push(y);
				y += (page == "clav" && j == 0 ? 186 : t[3]) + (nr > 3 ? 10 : 12);
			}
			certo = y - (nr > 3 ? 10 : 12) <= limite;
		}
	}
	edSelsSome();
	for (b in bl)
	{
		local by = tops[b.row];
		local bh = page == "clav" && b.row == 0 ? 186 : t[3];
		if (b.ir >= 0) irPlace(b.ir, b.x, by, boxes, labels, bh);
		else boxes.push([b.x, by, b.w, bh, b.nome]);
		if (b.tipo == "r")
			for (j = 0; j < b.n; j++)
			{
				D6_ROCKERS[rock].setPosition(b.x + 9 + j * 68, by + 24, 66, 162);
				D6_ROCKERS[rock].set("visible", true);
				rock++;
			}
		else if (b.tipo == "m")
		{
			D6Mute.setPosition(b.x + 10, by + 24, b.w - 20, 156);
			D6Mute.set("visible", true);
			D6Mute.repaint();
		}
		else if (b.tipo == "k")
		{
			local cel = edCells(b.cols, b.x, by, bh, t[0], t[2], b.n);
			for (j = 0; j < b.n; j++)
			{
				local e = list[b.de + j];
				local k = EDIT_KNOBS[b.de + j];
				local r = KVP_RANGE[KVP[e[0]]];
				local ce = cel[j];
				k.set("min", r[0]);
				k.set("max", r[1]);
				k.set("defaultValue", r[2]);
				k.set("stepSize", e.length > 2 ? e[2] : ((r[1] - r[0]) > 20 ? 1 : 0.01));
				// a página do synth muda o meio do knob: aqui ele volta ao centro da faixa
				k.set("middlePosition", (r[0] + r[1]) / 2);
				k.setValue(kvGet(e[0]));
				if (ce[7] == 1) edSelPlace(k, e[1], !isDefined(ED_LISTA[e[0]]), ce[0], ce[1], ce[2], ce[3]);
				else
				{
					knobTamanho(k, ce[0], ce[1], ce[2], TIRA56);
					k.set("visible", true);
					vpos.push([e[0], ce[4] + (ce[6] - Math.min(ce[6] - 4, 76)) / 2, ce[5] + t[2] + 1, Math.min(ce[6] - 4, 76)]);
				}
				labels.push([ce[4], ce[5], ce[6], e[1], ce[7] == 1 ? 14 : t[2]]);
			}
		}
	}
	// AMP / MICROFONE embaixo (menos no MASTER): o TIPO de cada etapa é um visor, os knobs ficam embaixo
	if (temAmp)
	{
		local s = EDIT_AMP_SEC[page];
		local ax = 42;
		local g2 = 0;
		for (g2 = 0; g2 < AMP_GROUPS.length; g2++)
		{
			local ag = AMP_GROUPS[g2];
			local bw = [254, 210, 210, 158][g2];
			local cw = (bw - 12) / (ag[1].length - 1);
			boxes.push([ax, 466, bw, 126, ag[0]]);
			for (j = 0; j < ag[1].length; j++)
			{
				local fi = ag[1][j];
				local f = AMP_FIELDS[fi];
				local ak = AMP_KNOBS[fi];
				local r2 = KVP_RANGE[KVP[s + f[0]]];
				ak.set("min", r2[0]);
				ak.set("max", r2[1]);
				ak.set("defaultValue", r2[2]);
				ak.set("stepSize", f.length > 2 ? f[2] : 0.01);
				ak.setValue(kvGet(s + f[0]));
				if (j == 0) edSelPlace(ak, ag[0], f[0] == "RigOn", ax + 10, 490, bw - 20, 24);
				else
				{
					local cx = ax + 6 + (j - 1) * cw;
					knobTamanho(ak, cx + (cw - AK_SIZE) / 2, 519, AK_SIZE, TIRA40);
					ak.set("visible", true);
					labels.push([cx + 1, 555, cw - 2, f[1], 14]);
					vpos.push([s + f[0], cx + (cw - 66) / 2, 570, 66]);
				}
			}
			ax += bw + 12;
		}
		irPlace(0, 922, 466, boxes, labels, 126);
	}
	ED_USO.vpos = vpos;
	edVals();
	EditPanel.data.boxes = boxes;
	EditPanel.data.labels = labels;
}
// visores dos knobs das páginas de ajustes
inline function edVals()
{
	local v = [];
	for (q in ED_USO.vpos)
	{
		local id = q[0];
		local rig = id.indexOf("Rig");
		v.push([q[1], q[2], q[3], edFormat(rig > 0 ? id.substring(rig, id.length) : id, kvGet(id))]);
	}
	EditPanel.data.vals = v;
}

// rodapé do EDITAR: a página do synth tem 8 botões, as outras no máximo 6; cada caso tem as suas
// medidas (com as antigas, SAIDA, MORPH, BOUTIQUE e RESTAURAR ficavam um em cima do outro)
inline function editFooter(page)
{
	// as outras páginas do synth usam as medidas da do instrumento (EXPORTAR / IMPORTAR no lugar
	// de SAIDA / MORPH)
	local synth = page == "synth" || page == "synthx" || page == "synthc" || page == "synthm";
	MasterBtn.setPosition(28, 642, synth ? 90 : 130, 36);
	BackBtn.setPosition(28, 642, synth ? 90 : 130, 36);
	SoundSave.setPosition(synth ? 128 : 170, 642, synth ? 118 : 160, 36);
	SoundDel.setPosition(synth ? 256 : 342, 642, synth ? 118 : 160, 36);
	SaidaBtn.setPosition(384, 642, 180, 36);
	MorphBtn.setPosition(574, 642, 140, 36);
	BqOpenBtn.setPosition(synth ? 724 : 514, 642, synth ? 150 : 280, 36);
	EditRestore.setPosition(synth ? 884 : 812, 642, synth ? 158 : 180, 36);
	EditClose.setPosition(synth ? 1052 : 1004, 642, synth ? 90 : 138, 36);
}
inline function editOpen(page)
{
	editPage = page;
	editHideAll();
	if (page == "synth") synOpen();
	else editLayout(page);
	local hasAmp = isDefined(EDIT_AMP_SEC[page]);
	local syn = page == "synth" || page == "synthx" || page == "synthc" || page == "synthm";
	MasterBtn.set("visible", page != "master" && page != "synthx" && page != "synthc" && page != "synthm");
	BackBtn.set("visible", page == "master" || page == "synthx" || page == "synthc" || page == "synthm");
	PianoDirBtn.set("visible", page == "piano" || page == "ep");
	SoundSave.set("visible", syn || page == "organ");
	SoundDel.set("visible", syn || page == "organ");
	SynExport.set("visible", syn && page != "synth");
	SynImport.set("visible", syn && page != "synth");
	editFooter(page);
	SaidaBtn.set("visible", page == "synth");
	ClassicBtn.set("visible", page == "synth");
	MorphBtn.set("visible", page == "synth");
	InstPrev.set("visible", page == "synth");
	InstNext.set("visible", page == "synth");
	EditPanel.data.noFx = page == "synth";
	AmpPrev.set("visible", hasAmp);
	AmpNext.set("visible", hasAmp);
	AmpSave.set("visible", hasAmp);
	if (page == "clav") for (r in D6_ROCKERS) r.repaint();
	EditPanel.data.title = EDIT_TITLES[page];
	EditPanel.data.sub = EDIT_SUBS[page];
	if (page == "synth") synHeader();
	EditPanel.data.info = "";
	EditPanel.data.amp = hasAmp;
	editFocus(EDIT_FOCUS[page]);
	editFxRows();
	ampInfo();
	irInfo();
	syncPainel();
	EditPanel.set("visible", true);
	EDIT_VISTO.t = editTexto();
	EditPanel.repaint();
	EditPanel.startTimer(250);
}

inline function onEditKnob(component, value)
{
	local i = EDIT_KNOBS.indexOf(component);
	if (editPage == "synth") { synKnob(i, value); return; }
	local list = EDIT_PAGES[editPage];
	if (i >= 0 && i < list.length) kvSet(list[i][0], value);
	// os visores do painel que ficam à vista também mostram o resultado
	refreshDisplays();
	edVals();
	EditPanel.repaint();
}
// os botões ganham a função mais abaixo (onEditKnobSet, depois do settings.json)

// RESTAURAR ORIGINAL: os ajustes finos da página (o AMP volta pelo preset "Desligado" ou pelos < >)
inline function onEditRestore(component, value)
{
	if (value < 0.5 || editPage == "") return;
	if (editPage == "synth") { synRestore(); editOpen("synth"); return; }
	for (e in EDIT_PAGES[editPage]) kvSet(e[0], KVP_RANGE[KVP[e[0]]][2]);
	if (editPage == "clav")
		for (e in ["ClavPickup", "ClavBrilliant", "ClavTreble", "ClavMedium", "ClavSoft", "ClavMute"]) kvSet(e, KVP_RANGE[KVP[e]][2]);
	editOpen(editPage);
}
// o botão ganha a função mais abaixo (onEditRestoreSet, depois do settings.json)
inline function onEditClose(component, value)
{
	if (value < 0.5) return;
	EditPanel.stopTimer();
	EditPanel.set("visible", false);
	editPage = "";
	syncPainel();
}
EditClose.setControlCallback(onEditClose);

// MASTER abre a página do master; VOLTAR volta ao módulo de onde veio
inline function onMasterPage(component, value)
{
	if (value < 0.5 || editPage == "" || editPage == "master") return;
	editBack = editPage;
	editOpen("master");
}
MasterBtn.setControlCallback(onMasterPage);
inline function onBackPage(component, value)
{
	if (value < 0.5) return;
	if (editPage == "master") editOpen(editBack);
	else if (editPage == "synthx" || editPage == "synthc" || editPage == "synthm") editOpen("synth");
}
BackBtn.setControlCallback(onBackPage);
// SAIDA / AMP / VOCODER: a segunda página do synth (caráter, FM, vocoder, AMP e efeitos)
inline function onSaidaPage(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	editOpen("synthx");
}
SaidaBtn.setControlCallback(onSaidaPage);
inline function onClassicPage(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	editOpen("synthc");
}
ClassicBtn.setControlCallback(onClassicPage);
inline function onMorphPage(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	editOpen("synthm");
}
MorphBtn.setControlCallback(onMorphPage);
// PASTA NORD: escolhe a pasta com os pianos (.npno / .sfz, procura nas subpastas também)
// SETTINGS (o painel; os controles ficam no fim do script)
inline function pianoFolderText()
{
	if (isDefined(PIANO_DIR_FILE) && PIANO_DIR_FILE.isFile() && PIANO_DIR_FILE.loadAsString().trim() != "") return PIANO_DIR_FILE.loadAsString().trim();
	if (CAT.pasta != "") return CAT.pasta + "  (achada sozinha)";
	return "(procurando a pasta NORD)";
}

// VERSAO: a do programa vem do projeto do HISE (project_info.xml, a mesma do motor no Cargo.toml);
// o build do motor é gravado pela kv_nord.dll ao abrir (kvnord\versao-motor.txt: commit, rodada do
// GitHub Actions e data). Numeração e o que entrou em cada versão: CHANGELOG.md.
const var KV_VER = {programa: Engine.getVersion(), motor: ""};
inline function versaoLer()
{
	local f = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/versao-motor.txt");
	KV_VER.motor = (isDefined(f) && f.isFile()) ? f.loadAsString().trim() : "";
}
inline function versaoMotorTexto()
{
	if (KV_VER.motor == "") return "motor: sem informacao de build (kv_nord.dll anterior a 0.8.0)";
	// a DLL de outra versão do programa: diz qual dos dois está velho
	if (KV_VER.motor.indexOf("motor " + KV_VER.programa + " ") != 0)
	{
		local partes = KV_VER.motor.split(" ");
		local vm = partes.length > 1 ? partes[1] : "";
		if (vm != "" && verMaisNova(vm, KV_VER.programa)) return KV_VER.motor + "   (o programa e o velho: gere o .exe de novo no HISE)";
		return KV_VER.motor + "   (o motor e o velho: rode o build\\Atualizar-Tudo.ps1)";
	}
	return KV_VER.motor;
}
versaoLer();

// estado do áudio, para o SETTINGS (o resto do cuidado com o ASIO está no fim do script)
const var AUDIO_G = {fase: 0, aviso: "", salvo: "", quer: "", espera: 0, uptime: -1.0, parado: 0};
const var AUDIO_FLAG = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/audio-reserva.txt");
const var AUDIO_CHAVES = ["ur22", "steinberg", "yamaha"];
inline function audioAberto()
{
	return Settings.getCurrentSampleRate() > 0 && Settings.getCurrentAudioDevice() != "";
}
inline function audioEstado()
{
	if (AUDIO_G.aviso != "") return AUDIO_G.aviso;
	if (!audioAberto()) return "sem audio aberto";
	return Settings.getCurrentAudioDeviceType() + ": " + Settings.getCurrentAudioDevice();
}
// OTIMIZAR O PC (0.37.0): o que o build/Analisar-PC.ps1 achou. "fase": 0 parado, 1 olhando, 2 otimizando
const var PCO = {fase: 0, espera: 0, resumo: "", hora: "", itens: []};
const var PCO_COR = [0xFF4CC46A, 0xFFFFC040, 0xFFFF5A4A];
const var PCO_PESO = ["LEVE", "ATENCAO", "PESADO"];
const var SettingsPanel = Content.addPanel("SettingsPanel", 220, 100);
SettingsPanel.setPosition(220, 100, 1100, 1036);
SettingsPanel.set("saveInPreset", false);
SettingsPanel.set("allowCallbacks", "Clicks Only");
SettingsPanel.set("visible", false);
// sempre por cima de tudo: o projeto do PC guardou a coluna SYN D depois do SETTINGS e ela aparecia na frente
SettingsPanel.setZLevel("AlwaysOnTop");
SettingsPanel.setPaintRoutine(function(g)
{
	g.fillAll(0xFF161616);
	g.setColour(0xFFD52B2B);
	g.drawRect([0, 0, this.getWidth(), this.getHeight()], 2);
	g.setFont("Arial Bold", 26);
	g.setColour(0xFFFFFFFF);
	g.drawAlignedText("SETTINGS", [30, 16, 600, 36], "left");
	// versão do programa e build do motor, no alto à direita
	g.setFont("Arial Bold", 15);
	g.setColour(0xFFFFFFFF);
	g.drawAlignedText("KV STAGE  VERSAO " + KV_VER.programa, [330, 14, 750, 20], "right");
	g.setFont("Source Code Pro", 12);
	g.setColour(0xFFB0B0B0);
	g.drawFittedText(versaoMotorTexto(), [330, 36, 750, 18], "right", 1, 0.8);
	// títulos dos blocos
	g.setFont("Arial Bold", 17);
	g.setColour(0xFFFF6A5A);
	g.drawAlignedText("AUDIO", [30, 66, 300, 24], "left");
	// estado do áudio (0.18.2): driver e placa, ou o aviso do ASIO ocupado
	g.setFont("Arial", 12);
	g.setColour(AUDIO_G.aviso != "" ? 0xFFFFC040 : 0xFFB0B0B0);
	g.drawFittedText(audioEstado(), [100, 62, 222, 32], "left", 2, 0.8);
	g.setFont("Arial Bold", 17);
	g.setColour(0xFFFF6A5A);
	g.drawAlignedText("ENTRADAS MIDI", [500, 66, 300, 24], "left");
	g.drawAlignedText("BIBLIOTECA NORD", [790, 66, 300, 24], "left");
	g.drawAlignedText("PROGRAMAS NORD", [790, 362, 300, 24], "left");
	g.drawAlignedText("ACEITAR DO TECLADO", [30, 590, 400, 24], "left");
	g.drawAlignedText("SEU TECLADO", [690, 590, 140, 24], "left");
	g.drawAlignedText("MICROFONE DO VOCODER", [30, 474, 400, 24], "left");
	g.drawAlignedText("VOLUME DA SAIDA", [30, 672, 240, 24], "left");
	g.drawAlignedText("REALISMO", [450, 672, 240, 24], "left");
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
	// (o aviso de pasta não encontrada não cabe numa linha: até duas)
	g.drawFittedText(CAT.lendo ? "lendo a pasta..." : (CAT.erros.length > 0 ? CAT.erros[0] : fmtNum(CAT.pacotes.length, 0) + " backups / pacotes lidos"),
		[790, 196, 290, 32], "topLeft", 2, 0.8);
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
	g.drawMultiLineText("Vale para todos os programas. Se o som apertar com tudo ligado, use um valor menor.", [240, 698], 190, "left", 1);
	g.drawMultiLineText("Corpo, estereo e variacao entre as notas em todos os motores. Usa mais CPU.", [662, 698], 400, "left", 1);
	g.drawFittedText(TEC.i < 0 ? "Padrao: a forca passa como o teclado manda" : "Forca 24, 56 e 104 viram " + fmtNum(KV_FORCA[24], 0) + ", " + fmtNum(KV_FORCA[56], 0) + " e " + fmtNum(KV_FORCA[104], 0),
		[830, 590, 250, 24], "left", 1, 0.8);
	// otimizar o PC: uma linha para cada coisa que pode atrapalhar o som, com o peso dela
	g.setColour(0x40FFFFFF);
	g.drawLine(20, 1080, 752, 752, 1);
	g.setFont("Arial Bold", 17);
	g.setColour(0xFFFF6A5A);
	g.drawAlignedText("OTIMIZAR O PC", [30, 762, 200, 24], "left");
	g.setFont("Arial", 14);
	g.setColour(PCO.fase > 0 ? 0xFFFFC040 : 0xFFFFFFFF);
	g.drawFittedText(PCO.fase == 2 ? "otimizando e vendo o que pesa..." : (PCO.fase == 1 ? "vendo o que pesa..." : PCO.resumo), [240, 762, 640, 24], "left", 1, 0.8);
	g.setColour(0xFFB0B0B0);
	if (PCO.hora != "") g.drawAlignedText("visto as " + PCO.hora, [890, 762, 180, 24], "right");
	var ln = 0;
	for (ln = 0; ln < Math.min(PCO.itens.length, 8); ln++)
	{
		var pi = PCO.itens[ln];
		var pp = Math.range(Math.round(pi.p), 0, 2);
		var px = 30 + Math.floor(ln / 4) * 530;
		var py = 794 + (ln % 4) * 32;
		g.setColour(0xFF222222);
		g.fillRoundedRectangle([px, py, 510, 28], 4);
		g.setColour(PCO_COR[pp]);
		g.fillRoundedRectangle([px, py, 5, 28], 2);
		g.setFont("Arial Bold", 11);
		g.drawAlignedText(PCO_PESO[pp], [px + 14, py, 62, 28], "left");
		g.setColour(0xFFFFFFFF);
		g.setFont("Arial Bold", 12);
		g.drawFittedText(pi.n, [px + 78, py, 142, 28], "left", 1, 0.8);
		g.setColour(0xFFD0D0D0);
		g.setFont("Arial", 13);
		g.drawFittedText(pi.v, [px + 224, py, 280, 28], "left", 2, 0.75);
	}
});

// relê a lista de pianos e as gravações dos pianos elétricos
inline function rescanPianos()
{
	// o motor lê a pasta (e os backups/pacotes dentro dela) e os painéis recebem a lista nova
	nordScan();
}
inline function choosePianoFolder()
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
inline function chooseNordBackup()
{
	FileSystem.browse(FileSystem.getFolder(FileSystem.UserHome), false, "*.ns4b;*.ns4pbundle;*.np4pbundle;*.np5pbundle;*.ne6pbundle;*.ng2pbundle;*.nw2pbundle;*.ns3fb", function(f)
	{
		if (!isDefined(f) || !f.isFile()) return;
		PIANO_DIR_FILE.writeString(f.toString(0));
		rescanPianos();
		SettingsPanel.repaint();
	});
}
inline function onPianoDir(component, value)
{
	if (value < 0.5) return;
	choosePianoFolder();
}
PianoDirBtn.setControlCallback(onPianoDir);
inline function onSoundSave(component, value)
{
	if (value < 0.5) return;
	local t = (editPage == "synth" || editPage == "synthx" || editPage == "synthc" || editPage == "synthm") ? "syn" : "org";
	if (saveUserSound(t)) EditPanel.data.info = "Gravado como \"" + (t == "syn" ? NAMES.syn[LAYER.syn] : NAMES.org[LAYER.org]) + "\" (camada " + LAYER_ABC[t == "syn" ? LAYER.syn : LAYER.org] + ")";
	else EditPanel.data.info = "NAO GRAVOU: confira o disco";
	EditPanel.repaint();
}
SoundSave.setControlCallback(onSoundSave);
const var SOUND_DEL = {t: "", i: -1, ate: 0};
inline function onSoundDel(component, value)
{
	if (value < 0.5) return;
	local t = (editPage == "synth" || editPage == "synthx" || editPage == "synthc" || editPage == "synthm") ? "syn" : "org";
	// apagar não tem volta: o primeiro toque pede confirmação, o segundo (em até 4 s, no mesmo
	// som) apaga
	local cur = t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org];
	local u = cur - soundList(t).length;
	if (u < 0 || u >= SOUND_USER[t].length) { SOUND_DEL.ate = 0; EditPanel.data.info = "Sons de fabrica nao podem ser apagados"; EditPanel.repaint(); return; }
	local agora = Engine.getUptime();
	if (SOUND_DEL.ate < agora || SOUND_DEL.t != t || SOUND_DEL.i != cur)
	{
		SOUND_DEL.t = t;
		SOUND_DEL.i = cur;
		SOUND_DEL.ate = agora + 4;
		EditPanel.data.info = "Apagar \"" + soundAt(t, cur).nome + "\"? Toque APAGAR SOM de novo";
		EditPanel.repaint();
		return;
	}
	SOUND_DEL.ate = 0;
	local r = deleteUserSound(t);
	EditPanel.data.info = r == "apagou" ? "Som apagado" : (r == "disco" ? "NAO APAGOU: confira o disco" : "Sons de fabrica nao podem ser apagados");
	EditPanel.repaint();
}
SoundDel.setControlCallback(onSoundDel);
// ---------- sons do synth em arquivo .kvsyn ----------
// {formato: "KV Stage synth", versao, sons: [{nome, i, v: {parâmetro: valor}}]}. Só os parâmetros
// do synth vão no arquivo; na volta, o que não existe é deixado de fora e o resto fica na faixa.
inline function synLibDir()
{
	local root = FileSystem.fromAbsolutePath(KV_ROOT);
	local b = root.getChildFile("Biblioteca");
	if (!b.isDirectory()) b = root.createDirectory("Biblioteca");
	local d = b.getChildFile("Synth");
	if (!d.isDirectory()) d = b.createDirectory("Synth");
	return d;
}
// nome de arquivo sem os caracteres que o Windows não aceita
inline function synFileName(nome)
{
	local r = "" + nome;
	for (c in ["/", "\\", ":", "*", "?", "\"", "<", ">", "|"]) r = r.split(c).join("-");
	return r == "" ? "som" : r;
}
// o som que a camada está tocando agora, com o instrumento do EDITAR
inline function synSoundNow()
{
	local v = {};
	for (n in SYN_LAYER_P) v[n] = kvGet(n);
	local snd = {nome: NAMES.syn[LAYER.syn], v: v};
	if (synInstNameNow() != "") snd.i = synInstNameNow();
	return snd;
}
// grava o .kvsyn; devolve o caminho ("" = não gravou)
inline function synExportSound()
{
	local snd = synSoundNow();
	local f = synLibDir().getChildFile(synFileName(snd.nome) + ".kvsyn");
	if (!f.writeObject({formato: "KV Stage synth", versao: Engine.getVersion(), sons: [snd]})) return "";
	return f.toString(0);
}
// nome livre em Meus sons e na fábrica: "Nome", "Nome 2", "Nome 3"...
inline function synNameFree(nome)
{
	local base = nome == "" ? "Importado" : nome;
	local r = base;
	local k = 2;
	while (soundFind("syn", r, -1) >= 0)
	{
		r = base + " " + fmtNum(k, 0);
		k++;
	}
	return r;
}
// lê um .kvsyn (ou {lista: [...]} do synth-sons.json) e põe os sons em Meus sons; devolve quantos
inline function synImportObject(o)
{
	local n = 0;
	local lista = [];
	if (!isDefined(o)) return 0;
	if (isDefined(o.sons)) lista = o.sons;
	else if (isDefined(o.lista)) lista = o.lista;
	for (e in lista)
	{
		if (isDefined(e) && isDefined(e.v))
		{
			local v = {};
			for (k in SYN_LAYER_P)
				if (isDefined(e.v[k]))
					v[k] = Math.range(e.v[k], KVP_RANGE[KVP[k]][0], KVP_RANGE[KVP[k]][1]);
			local snd = {nome: synNameFree(isDefined(e.nome) ? "" + e.nome : ""), v: v};
			if (isDefined(e.i) && synInstFind("" + e.i) > 0) snd.i = "" + e.i;
			SOUND_USER.syn.push(snd);
			n++;
		}
	}
	if (n > 0) SOUND_FILE.syn.writeObject({lista: SOUND_USER.syn});
	return n;
}
// depois de importar: toca o primeiro som novo na camada e avisa na página
inline function synImportDone(n, nome)
{
	if (n > 0) applySound("syn", SYN_FACTORY.length + SOUND_USER.syn.length - n);
	EditPanel.data.info = n > 0 ? fmtNum(n, 0) + (n == 1 ? " som importado" : " sons importados") + " de " + nome + " (em Meus sons)" : "Nenhum som do KV Stage em " + nome;
	EditPanel.repaint();
}
// .syx de outros instrumentos (0.56.0): o motor lê o Juno-106 e o Prophet-5 Rev 4 e grava o
// Juno-106 e a voz do DX7 (pedidos "SCAN|SYX|", "SCAN|JUNO|", "SCAN|DX7|"; resposta em
// kvnord\syx.json com o token do pedido). Formatos em docs/syx-formatos.md.
const var SYX_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/syx.json");
const var SYX = {token: "", tipo: "", nome: "", wait: 0, msg: ""};
const var SyxTimer = Engine.createTimerObject();
inline function syxAsk(tipo, nome, cmd)
{
	SYX.token = "x" + Math.randInt(100000, 999999);
	SYX.tipo = tipo;
	SYX.nome = nome;
	SYX.wait = 0;
	kvSend("SCAN|" + cmd.split("@").join(SYX.token));
	SyxTimer.startTimer(250);
}
// o som da camada em "Nome=valor;Nome=valor" (o motor grava o Juno-106 a partir disso)
inline function syxValues()
{
	local r = [];
	for (n in SYN_LAYER_P) r.push(n + "=" + kvGet(n));
	return r.join(";");
}
// resposta do motor: importa os sons ou avisa o erro
inline function syxDone(o)
{
	local erro = isDefined(o) && isDefined(o.erro) ? "" + o.erro : "sem resposta do motor";
	if (SYX.tipo == "ler")
	{
		if (erro != "") { EditPanel.data.info = SYX.nome + ": " + erro; EditPanel.repaint(); }
		else synImportDone(synImportObject(o), SYX.nome);
		return;
	}
	EditPanel.data.info = erro == "" ? SYX.msg : SYX.msg + " (o .syx nao foi: " + erro + ")";
	EditPanel.repaint();
}
SyxTimer.setTimerCallback(function()
{
	SYX.wait = SYX.wait + 1;
	var ok = false;
	if (isDefined(SYX_FILE) && SYX_FILE.isFile())
		ok = SYX_FILE.loadAsString().indexOf("\"token\": \"" + SYX.token + "\"") != -1;
	if (ok)
	{
		this.stopTimer();
		syxDone(SYX_FILE.loadAsObject());
	}
	else if (SYX.wait > 40)
	{
		// 10 s sem resposta: kv_nord.dll antiga (sem os .syx)
		this.stopTimer();
		syxDone({erro: "o motor nao respondeu (atualize a kv_nord.dll)"});
	}
});
inline function onSynExport(component, value)
{
	if (value < 0.5) return;
	local p = synExportSound();
	EditPanel.data.info = p != "" ? "Exportado: " + p : "Nao gravou o arquivo (pasta Biblioteca\\Synth)";
	EditPanel.repaint();
	if (p == "") return;
	// Juno-106 e DX7: também o .syx, que o instrumento original (ou o DCO-106 / o Dexed) abre
	local inst = synInstNameNow();
	local sx = p.substring(0, p.length - 6) + ".syx";
	SYX.msg = "Exportado: " + p + " e " + sx;
	if (inst == "JUNO-106") syxAsk("gravar", "", "JUNO|@|" + sx + "|" + syxValues());
	else if (inst == "DX7") syxAsk("gravar", "", "DX7|@|" + sx + "|" + Math.round(kvGet("FmPatch")));
}
SynExport.setControlCallback(onSynExport);
inline function onSynImport(component, value)
{
	if (value < 0.5) return;
	FileSystem.browse(synLibDir(), false, "*.kvsyn;*.json;*.syx", function(f)
	{
		if (!isDefined(f) || !f.isFile()) return;
		var fp = f.toString(0);
		if (fp.substring(fp.length - 4, fp.length).toLowerCase() == ".syx") syxAsk("ler", f.toString(1), "SYX|@|" + fp);
		else synImportDone(synImportObject(f.loadAsObject()), f.toString(1));
	});
}
SynImport.setControlCallback(onSynImport);


inline function onEditButton(component, value)
{
	if (value < 0.5) return;
	local id = component.get("id");
	if (id == "EditPiano")
	{
		local pm = Math.round(kvGet("PianoModel"));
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
const var BANKS = ["A", "B", "C", "D", "E", "F", "G", "H"];
// depois do H vêm os bancos N1, N2... com os programas Nord importados (IMPORTAR TUDO no
// SETTINGS), 10 por banco, na ordem da pasta. Arquivos N0001.preset...; nomes em
// kvnord\nord-programas.json
const var NORD_PROGS_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/nord-programas.json");
const var NORD_PROGS = [];
inline function loadNordProgs()
{
	NORD_PROGS.clear();
	if (!isDefined(NORD_PROGS_FILE) || !NORD_PROGS_FILE.isFile()) return;
	local o = NORD_PROGS_FILE.loadAsObject();
	if (isDefined(o) && isDefined(o.lista)) for (e in o.lista) NORD_PROGS.push(e);
}
loadNordProgs();
inline function bankCount() { return 8 + Math.ceil(NORD_PROGS.length / 10); }
inline function bankName(b) { return b < 8 ? BANKS[b] : "N" + fmtNum(b - 7, 0); }
inline function nordProgNum(i)
{
	local t = fmtNum(i + 1, 0);
	while (t.length < 4) t = "0" + t;
	return "N" + t;
}
const var PROG_BTN = ["Btn_6", "Btn_7", "Btn_8", "Btn_9", "Btn_10", "Btn_11", "Btn_12", "Btn_13", "Btn_14", "Btn_15"];
const var PROG_LED = ["Led_2", "Led_3", "Led_4", "Led_5", "Led_6", "Led_7", "Led_8", "Led_9", "Led_10", "Led_11"];
reg bank = 0;
reg program = -1;
// gravação esperando: mode "" (nenhuma), "store" (STORE: escolhendo o lugar) ou "save" (SAVE PROG
// por cima de um programa que já existe); dest = número escolhido no STORE; name = nome dado
const var PST = {mode: "", dest: -1, name: ""};
const var PROG_NAMES_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/programas-kv.json");
const var PROG_NAMES = {o: {}};
inline function loadProgNames()
{
	if (!isDefined(PROG_NAMES_FILE) || !PROG_NAMES_FILE.isFile()) return;
	local o = PROG_NAMES_FILE.loadAsObject();
	if (isDefined(o) && isDefined(o.nomes)) PROG_NAMES.o = o.nomes;
}
loadProgNames();

inline function progName(b, n) { return b < 8 ? BANKS[b] + (n < 9 ? "0" : "") + fmtNum(n + 1, 0) : nordProgNum((b - 8) * 10 + n); }
inline function progFile(b, n)
{
	return FileSystem.getFolder(FileSystem.UserPresets).getChildFile(progName(b, n) + ".preset");
}
// o que aparece na linha 2: "A03 Royal Grand + Pad", "A04 (vazio)" ou o nome do programa Nord
inline function progLabel(b, n)
{
	local ni = (b - 8) * 10 + n;
	if (b >= 8 && ni < NORD_PROGS.length) return NORD_PROGS[ni].nome;
	local k = progName(b, n);
	if (!progFile(b, n).isFile()) return k + " (vazio)";
	local nm = PROG_NAMES.o[k];
	return (isDefined(nm) && nm != "") ? k + " " + nm : k;
}
// nome automático: o que está ligado (piano, synth e órgão da camada A)
inline function progAutoName()
{
	local t = "";
	if (kvGet("PianoOn") > 0.5 && NAMES.pnoA != "") t = NAMES.pnoA;
	if (kvGet("SynthOn") > 0.5) t += (t == "" ? "" : " + ") + NAMES.syn[0];
	if (kvGet("OrganOn") > 0.5) t += (t == "" ? "" : " + ") + NAMES.org[0];
	return t == "" ? "Programa" : t;
}
inline function showProgram(msg)
{
	kvTela("Screen_1_L1", "<  Banco " + bankName(bank) + "  >");
	local n = PST.mode == "store" ? PST.dest : program;
	local t = "- -";
	if (PST.mode == "store" && n < 0) t = "escolha 1 a 10";
	else if (n >= 0) t = progLabel(bank, n);
	kvTela("Screen_1_L2", "<  " + t + "  >");
	kvTela("Screen_1_L6", msg);
	local i = 0;
	for (i = 0; i < 10; i++) Content.getComponent(PROG_LED[i]).setValue(i == n ? 1 : 0);
}
HOOK.progMsg = function(msg) { showProgram(msg); };
inline function progNoStore() { showProgram("Banco " + bankName(bank) + " é da pasta NORD: grave em A a H"); }
inline function storeStart(name)
{
	PST.mode = "store";
	PST.dest = -1;
	PST.name = name;
	showProgram("GRAVAR: escolha o número (NO cancela)");
}
inline function storePick(n)
{
	if (bank >= 8) { PST.dest = -1; progNoStore(); return; }
	PST.dest = n;
	showProgram((progFile(bank, n).isFile() ? "SUBSTITUIR? " : "") + "STORE ou YES grava, NO cancela");
}
inline function progCancel(msg)
{
	PST.mode = "";
	PST.dest = -1;
	PST.name = "";
	showProgram(msg);
}
// Grava o estado atual no arquivo f, na hora, e diz se o arquivo ficou mesmo no disco.
// Com um nome em vez do arquivo, o HISE espera 300 ms e grava ao lado do último programa aberto: sem
// nenhum aberto o arquivo se perdia, e no IMPORTAR TUDO já era o som de outro programa. O arquivo
// antigo sai antes, senão o HISE abre uma janela perguntando (a tela do KV já perguntou). Ele
// sai como cópia (.bak) e só é apagado depois que o novo ficou no disco: se a gravação falhar
// (disco cheio, pasta sem permissão), o programa antigo volta, em vez de sumir.
inline function presetGrava(f)
{
	local bak = f.getParentDirectory().getChildFile(f.toString(1) + ".preset.bak");
	local guardou = false;
	if (f.isFile())
	{
		if (bak.isFile()) bak.deleteFileOrDirectory();
		guardou = f.move(bak);
		if (!guardou) f.deleteFileOrDirectory();
	}
	Engine.saveUserPreset(f);
	local ok = f.isFile();
	if (guardou)
	{
		if (ok) bak.deleteFileOrDirectory();
		else bak.move(f);
	}
	return ok;
}
inline function progSave(b, n, name)
{
	local k = progName(b, n);
	// o programa leva a versão deste KV Stage (NAMES.ver)
	saveNames();
	if (!presetGrava(progFile(b, n)))
	{
		progCancel("NAO GRAVOU em " + k + ": confira o disco");
		return;
	}
	PROG_NAMES.o[k] = name != "" ? name : progAutoName();
	local nomeOk = PROG_NAMES_FILE.writeObject({nomes: PROG_NAMES.o});
	bank = b;
	program = n;
	mkStart();
	progCancel(nomeOk ? "gravado em " + k : "gravado em " + k + ", mas o nome nao gravou: confira o disco");
}
// STORE / SAVE PROG / YES confirmando: grava se há um lugar escolhido
inline function progConfirm()
{
	if (PST.mode == "store" && PST.dest >= 0 && bank < 8) { progSave(bank, PST.dest, PST.name); return true; }
	if (PST.mode == "save" && program >= 0 && bank < 8) { progSave(bank, program, ""); return true; }
	return false;
}
// programa Nord que está na lista mas não tem o arquivo gravado: monta o som direto do catálogo
inline function nordProgAoVivo(b, n)
{
	local i = (b - 8) * 10 + n;
	local j = 0;
	if (b < 8 || i >= NORD_PROGS.length) return false;
	// a ordem do catálogo é a da importação; se a pasta mudou depois, procura pelo nome e origem
	local q = NORD_PROGS[i];
	if (i >= CAT.programas.length || CAT.programas[i].nome != q.nome || CAT.programas[i].origem != q.origem)
	{
		i = -1;
		for (j = 0; j < CAT.programas.length; j++)
			if (CAT.programas[j].nome == q.nome && CAT.programas[j].origem == q.origem) { i = j; break; }
	}
	if (i < 0) return false;
	HOOK.nordProg(CAT.programas[i]);
	return true;
}
inline function progOpen(n)
{
	program = n;
	local f = progFile(bank, n);
	if (f.isFile())
	{
		PRESET_VER.lida = "";
		Engine.loadUserPreset(f);
		showProgram(presetVerAviso());
	}
	else if (nordProgAoVivo(bank, n)) showProgram("");
	else showProgram("vazio: use STORE para gravar aqui");
}
inline function onProgram(component, value)
{
	if (value < 0.5) return;
	local n = PROG_BTN.indexOf(component.get("id"));
	if (PST.mode == "store") { storePick(n); return; }
	if (PST.mode == "save") { PST.mode = ""; }
	progOpen(n);
}
for (b in PROG_BTN)
{
	Content.getComponent(b).set("isMomentary", true);
	// solto ao abrir: o PROGRAM 1 nascia apertado, e o primeiro clique nele não mudava nada
	Content.getComponent(b).setValue(0);
	Content.getComponent(b).setControlCallback(onProgram);
}
inline function progBank(dir)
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
inline function onProgramCmd(component, value)
{
	if (value < 0.5) return;
	local id = component.get("id");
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
for (b in ["Btn_STORE_1", "Btn_SAVE_PROG_1", "Btn_LOAD_1", "Btn_YES_1", "Btn_NO_1"])
{
	Content.getComponent(b).set("isMomentary", true);
	Content.getComponent(b).set("saveInPreset", false);
	Content.getComponent(b).setControlCallback(onProgramCmd);
}

// ---------- o que cada seta faz ----------
// tela PROGRAM: banco (inclusive os bancos N da pasta NORD) e programa
inline function progSlots(b)
{
	if (b < 8) return 10;
	return Math.min(10, NORD_PROGS.length - (b - 8) * 10);
}
inline function openProgram(b, n)
{
	if (PST.mode == "store") { bank = b; storePick(n); return; }
	PST.mode = "";
	bank = b;
	progOpen(n);
}
ARROW["Screen_1_L1"] = function(dir) { progBank(dir); };
inline function progArrow(dir)
{
	local b = bank;
	local cur = PST.mode == "store" ? PST.dest : program;
	local n = cur < 0 ? (dir > 0 ? -1 : progSlots(b)) : cur;
	n = n + dir;
	// passou do fim (ou do começo) do banco: vai para o banco seguinte (ou anterior)
	local tries = 0;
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
inline function pianoUsable(i) { return LAYER.pno == 0 || PIANOS[i].model == 0; }
inline function pianoCatStep(dir)
{
	local n = PIANOS.length;
	if (n == 0) { kvTela("Screen_2_L3", "biblioteca vazia"); return; }
	local cur = LAYER.pno == 1 ? NAMES.pnoBIdx : pianoIndex;
	if (cur < 0) cur = 0;
	local cat = PIANOS[cur].cat;
	local j = -1;
	local k = 0;
	local i = 0;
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
inline function soundGroupStep(t, dir)
{
	local n = soundCount(t);
	local cur = t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org];
	local g = soundGroup(t, cur);
	local j = -1;
	local k = 0;
	local i = 0;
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
ARROW["Screen_4_L2"] = function(dir) { stepDisp("Disp_44", dir); };

// ---------- LISTAS NAS TELAS (como no OD Stage) ----------
// Clique no meio de uma frase: a lista abre dentro da tela, no nível daquela linha.
// Linha de cima: ◀ volta um nível (no nível de cima, fecha) e a lupa busca em tudo da seção,
// mostrando à direita de onde é (banco, biblioteca, bundle, grupo). O item que está tocando fica
// aceso (fundo claro). Estrela em cada item: favorito, que aparece em "Favoritos" no nível de cima
// (kvnord\favoritos.json). Rolar: arrastar a lista, ▲▼ na barra da direita ou as setas do teclado.
// Teclado: digitar já busca, Enter escolhe, Backspace/← volta, Esc fecha.
// Cada linha da lista: [tipo, texto, direita, ação, valor, favorito, atual]
// tipo 0 = separador, 1 = grupo (valor = nível que abre), 2 = item, 3 = aviso
const var TL_FAV_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/favoritos.json");
const var TL_FAV = {prog: [], pno: [], syn: [], org: []};
inline function tlFavLoad()
{
	if (!isDefined(TL_FAV_FILE) || !TL_FAV_FILE.isFile()) return;
	local o = TL_FAV_FILE.loadAsObject();
	if (!isDefined(o)) return;
	for (t in ["prog", "pno", "syn", "org"])
		if (isDefined(o[t]) && Array.isArray(o[t])) for (e in o[t]) TL_FAV[t].push(e);
}
tlFavLoad();
inline function tlFavToggle(id)
{
	// id: "prog|A03", "pno|<caminho>", "syn|<nome>", "org|<nome>"
	local c = id.indexOf("|");
	local t = id.substring(0, c);
	local v = id.substring(c + 1, id.length);
	local i = TL_FAV[t].indexOf(v);
	if (i >= 0) TL_FAV[t].removeElement(i);
	else TL_FAV[t].push(v);
	if (isDefined(TL_FAV_FILE)) TL_FAV_FILE.writeObject(TL_FAV);
}
inline function tlIsFav(id)
{
	local c = id.indexOf("|");
	return TL_FAV[id.substring(0, c)].indexOf(id.substring(c + 1, id.length)) >= 0;
}
const var TL_ST = {screen: -1, stack: [], rows: [], title: "", scroll: 0, sel: -1, hover: -1,
	search: false, q: "", pool: [], vis: 4, rowH: 20, head: 24, drag: false, s0: 0};
inline function tlRow(kind, text, right, act, val, fav, cur) { return [kind, text, right, act, val, fav, cur]; }
inline function tlCount(n) { return "(" + fmtNum(n, 0) + ")"; }

// programas (tela principal)
inline function tlProgCur(b, n) { return b == bank && n == (PST.mode == "store" ? PST.dest : program); }
inline function tlProgRow(b, n, right)
{
	return tlRow(2, progLabel(b, n), right, "prog", [b, n], "prog|" + progName(b, n), tlProgCur(b, n));
}
inline function tlBanks()
{
	local rows = [];
	local b = 0;
	if (TL_FAV.prog.length > 0) rows.push(tlRow(1, "Favoritos", tlCount(TL_FAV.prog.length), "", ["fav", "prog"], "", false));
	rows.push(tlRow(0, "BANCOS DO KV", "", "", 0, "", false));
	for (b = 0; b < bankCount(); b++)
	{
		if (b == 8) rows.push(tlRow(0, "PASTA NORD", "", "", 0, "", false));
		rows.push(tlRow(1, "Banco " + bankName(b), tlCount(progSlots(b)), "", ["bank", b], "", b == bank));
	}
	return rows;
}
inline function tlBank(b)
{
	local rows = [];
	local n = 0;
	for (n = 0; n < progSlots(b); n++) rows.push(tlProgRow(b, n, ""));
	return rows;
}

// pianos: bibliotecas (categorias) separadas por origem
inline function tlPnoCur() { return LAYER.pno == 1 ? NAMES.pnoBIdx : pianoIndex; }
inline function tlPnoSrc(i)
{
	if (PIANOS[i].model != 0) return "MODELO KV";
	return (isDefined(PIANOS[i].path) && PIANOS[i].path.indexOf("::") >= 0) ? "BUNDLE" : "PASTA NORD";
}
inline function tlPnoFav(i)
{
	if (PIANOS[i].model != 0 || !isDefined(PIANOS[i].path) || PIANOS[i].path == "") return "pno|#" + PIANOS[i].nome;
	return "pno|" + PIANOS[i].path;
}
inline function tlPnoRow(i, right) { return tlRow(2, PIANOS[i].nome, right, "pno", i, tlPnoFav(i), i == tlPnoCur()); }
inline function tlPnoCats()
{
	local rows = [];
	local cats = [];
	local cnt = [];
	local src = [];
	local i = 0;
	for (i = 0; i < PIANOS.length; i++)
	{
		if (!pianoUsable(i)) continue;
		local k = cats.indexOf(PIANOS[i].cat);
		if (k < 0) { cats.push(PIANOS[i].cat); cnt.push(1); src.push(tlPnoSrc(i)); }
		else cnt[k] = cnt[k] + 1;
	}
	if (TL_FAV.pno.length > 0) rows.push(tlRow(1, "Favoritos", tlCount(TL_FAV.pno.length), "", ["fav", "pno"], "", false));
	local cur = tlPnoCur();
	local cc = (cur >= 0 && cur < PIANOS.length) ? PIANOS[cur].cat : "";
	for (s in ["MODELO KV", "PASTA NORD", "BUNDLE"])
	{
		local first = true;
		for (i = 0; i < cats.length; i++)
		{
			if (src[i] != s) continue;
			if (first) { rows.push(tlRow(0, s, "", "", 0, "", false)); first = false; }
			rows.push(tlRow(1, cats[i], tlCount(cnt[i]), "", ["pnoCat", cats[i]], "", cats[i] == cc));
		}
	}
	if (rows.length == 0) rows.push(tlRow(3, "biblioteca vazia", "", "", 0, "", false));
	return rows;
}
inline function tlPnoCat(c)
{
	local rows = [];
	local i = 0;
	for (i = 0; i < PIANOS.length; i++)
		if (pianoUsable(i) && PIANOS[i].cat == c) rows.push(tlPnoRow(i, ""));
	return rows;
}

// sons do synth e do órgão: grupos (Fábrica, Meus sons, Nord <categoria>)
inline function tlSndCur(t) { return t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org]; }
inline function tlSndRow(t, i, right) { return tlRow(2, soundAt(t, i).nome, right, t, i, t + "|" + soundAt(t, i).nome, i == tlSndCur(t)); }
inline function tlGroups(t)
{
	local rows = [];
	local gs = [];
	local cnt = [];
	local i = 0;
	for (i = 0; i < soundCount(t); i++)
	{
		local g = soundGroup(t, i);
		local k = gs.indexOf(g);
		if (k < 0) { gs.push(g); cnt.push(1); }
		else cnt[k] = cnt[k] + 1;
	}
	if (TL_FAV[t].length > 0) rows.push(tlRow(1, "Favoritos", tlCount(TL_FAV[t].length), "", ["fav", t], "", false));
	local cg = soundGroup(t, tlSndCur(t));
	local nord = false;
	rows.push(tlRow(0, "KV", "", "", 0, "", false));
	for (i = 0; i < gs.length; i++)
	{
		if (!nord && gs[i].indexOf("Nord") == 0) { rows.push(tlRow(0, "PASTA NORD", "", "", 0, "", false)); nord = true; }
		rows.push(tlRow(1, gs[i], tlCount(cnt[i]), "", ["grp", t, gs[i]], "", gs[i] == cg));
	}
	return rows;
}
inline function tlGroup(t, g)
{
	local rows = [];
	local i = 0;
	for (i = 0; i < soundCount(t); i++) if (soundGroup(t, i) == g) rows.push(tlSndRow(t, i, ""));
	return rows;
}

// listas fixas: motores do synth, vozes FM, modelos do órgão
inline function tlFixed(list, act, cur, right)
{
	local rows = [];
	local i = 0;
	for (i = 0; i < list.length; i++) rows.push(tlRow(2, list[i], right, act, i, "", i == cur));
	return rows;
}

// favoritos da seção (na ordem em que foram marcados)
inline function tlFavRows(t)
{
	local rows = [];
	local i = 0;
	for (k in TL_FAV[t])
	{
		if (t == "prog")
		{
			local b = -1;
			local n = -1;
			if (k.indexOf("N") == 0)
			{
				local ni = parseInt(k.substring(1, k.length)) - 1;
				b = 8 + Math.floor(ni / 10);
				n = ni % 10;
			}
			else
			{
				b = BANKS.indexOf(k.substring(0, 1));
				n = parseInt(k.substring(1, k.length)) - 1;
			}
			if (b >= 0 && b < bankCount() && n >= 0 && n < progSlots(b)) rows.push(tlProgRow(b, n, "Banco " + bankName(b)));
		}
		else if (t == "pno")
		{
			for (i = 0; i < PIANOS.length; i++)
				if (pianoUsable(i) && tlPnoFav(i) == "pno|" + k) { rows.push(tlPnoRow(i, PIANOS[i].cat)); break; }
		}
		else
		{
			for (i = 0; i < soundCount(t); i++)
				if (soundAt(t, i).nome == k) { rows.push(tlSndRow(t, i, soundGroup(t, i))); break; }
		}
	}
	if (rows.length == 0) rows.push(tlRow(3, "nenhum favorito", "", "", 0, "", false));
	return rows;
}

inline function tlBuild(key)
{
	local k = key[0];
	if (k == "banks") return tlBanks();
	if (k == "bank") return tlBank(key[1]);
	if (k == "pnoCats") return tlPnoCats();
	if (k == "pnoCat") return tlPnoCat(key[1]);
	if (k == "grps") return tlGroups(key[1]);
	if (k == "grp") return tlGroup(key[1], key[2]);
	if (k == "engines") return tlFixed(LISTS.osc, "engine", Math.round(kvGet("OscMode")), "");
	if (k == "fm") return tlFixed(FM_NAMES, "fm", Math.round(kvGet("FmPatch")), "");
	if (k == "models") return tlFixed(LISTS.model, "model", Math.round(kvGet("OrganModel")), "");
	return tlFavRows(key[1]);
}
inline function tlTitle(key)
{
	local k = key[0];
	if (k == "banks") return "Bancos";
	if (k == "bank") return "Banco " + bankName(key[1]);
	if (k == "pnoCats") return LAYER.pno == 1 ? "Pianos (camada B)" : "Pianos";
	if (k == "pnoCat") return key[1];
	if (k == "grps") return key[1] == "syn" ? "Sons do synth" : "Sons do orgao";
	if (k == "grp") return key[2];
	if (k == "engines") return "Motores";
	if (k == "fm") return "Vozes FM";
	if (k == "models") return "Modelos";
	return "Favoritos";
}

// tudo o que a lupa acha na seção (montado ao abrir a busca)
inline function tlPool()
{
	local P = [];
	local s = TL_ST.screen;
	local i = 0;
	local n = 0;
	if (s == 0)
	{
		for (i = 0; i < bankCount(); i++)
			for (n = 0; n < progSlots(i); n++)
				if (i >= 8 || progFile(i, n).isFile()) P.push(tlProgRow(i, n, "Banco " + bankName(i)));
	}
	else if (s == 1)
	{
		for (i = 0; i < PIANOS.length; i++)
			if (pianoUsable(i)) P.push(tlPnoRow(i, PIANOS[i].cat + (tlPnoSrc(i) == "BUNDLE" ? " (bundle)" : "")));
	}
	else
	{
		local t = s == 2 ? "syn" : "org";
		for (i = 0; i < soundCount(t); i++) P.push(tlSndRow(t, i, soundGroup(t, i)));
		if (s == 2) for (i = 0; i < LISTS.osc.length; i++) P.push(tlRow(2, LISTS.osc[i], "Motor", "engine", i, "", false));
		else for (i = 0; i < LISTS.model.length; i++) P.push(tlRow(2, LISTS.model[i], "Modelo", "model", i, "", false));
	}
	TL_ST.pool = P;
}
inline function tlSearchRows()
{
	local q = TL_ST.q.toLowerCase();
	local out = [];
	if (q == "") { out.push(tlRow(3, "digite o nome...", "", "", 0, "", false)); return out; }
	for (r in TL_ST.pool)
		if (r[1].toLowerCase().indexOf(q) >= 0 || r[2].toLowerCase().indexOf(q) >= 0) out.push(r);
	if (out.length == 0) out.push(tlRow(3, "nada encontrado", "", "", 0, "", false));
	return out;
}

inline function tlClamp()
{
	local mx = Math.max(0, TL_ST.rows.length - TL_ST.vis);
	TL_ST.scroll = Math.max(0, Math.min(mx, TL_ST.scroll));
}
inline function tlSeeSel()
{
	if (TL_ST.sel < 0) return;
	if (TL_ST.sel < TL_ST.scroll) TL_ST.scroll = TL_ST.sel;
	if (TL_ST.sel >= TL_ST.scroll + TL_ST.vis) TL_ST.scroll = TL_ST.sel - TL_ST.vis + 1;
	tlClamp();
}
// monta o nível de cima da pilha (ou a busca); toCur = rola até o item atual
inline function tlRefresh(toCur)
{
	local i = 0;
	if (TL_ST.search)
	{
		TL_ST.rows = tlSearchRows();
		TL_ST.title = "Buscar: " + TL_ST.q;
	}
	else
	{
		local key = TL_ST.stack[TL_ST.stack.length - 1];
		TL_ST.rows = tlBuild(key);
		TL_ST.title = tlTitle(key);
	}
	if (TL_ST.rows.length == 0) TL_ST.rows.push(tlRow(3, "lista vazia", "", "", 0, "", false));
	TL_ST.sel = -1;
	TL_ST.hover = -1;
	for (i = 0; i < TL_ST.rows.length; i++)
	{
		if ((TL_ST.search && TL_ST.rows[i][0] == 2) || (!TL_ST.search && TL_ST.rows[i][6])) { TL_ST.sel = i; break; }
	}
	if (toCur) TL_ST.scroll = TL_ST.sel < 0 ? 0 : TL_ST.sel - Math.floor(TL_ST.vis / 2);
	else TL_ST.scroll = 0;
	tlClamp();
	if (TL_ST.screen >= 0) TL_PANELS[TL_ST.screen].repaint();
}
inline function tlClose()
{
	if (TL_ST.screen >= 0)
	{
		TL_PANELS[TL_ST.screen].set("visible", false);
		TL_PANELS[TL_ST.screen].loseFocus();
	}
	TL_ST.screen = -1;
	TL_ST.search = false;
	TL_ST.q = "";
}
inline function tlOpen(line)
{
	local s = parseInt(line.substring(7, 8)) - 1;
	local st = [];
	local c = "";
	if (line == "Screen_1_L1") st = [["banks"]];
	else if (line == "Screen_1_L2") st = [["banks"], ["bank", bank]];
	else if (line == "Screen_2_L1") st = [["pnoCats"]];
	else if (line == "Screen_2_L2")
	{
		local pc = tlPnoCur();
		if (pc >= 0 && pc < PIANOS.length && pianoUsable(pc)) st = [["pnoCats"], ["pnoCat", PIANOS[pc].cat]];
		else st = [["pnoCats"]];
	}
	else if (line == "Screen_3_L1") st = [["grps", "syn"], ["grp", "syn", soundGroup("syn", tlSndCur("syn"))]];
	else if (line == "Screen_3_L2") st = fmMode() ? [["engines"], ["fm"]] : [["engines"]];
	else if (line == "Screen_3_L3") st = [["grps", "syn"]];
	else if (line == "Screen_4_L1") st = [["grps", "org"], ["grp", "org", soundGroup("org", tlSndCur("org"))]];
	else if (line == "Screen_4_L2") st = [["models"]];
	else return;
	tlClose();
	TL_ST.screen = s;
	TL_ST.stack = st;
	TL_ST.head = s == 0 ? 28 : 24;
	TL_ST.rowH = s == 0 ? 22 : 20;
	TL_ST.vis = Math.floor((TL_RECT[s][3] - TL_ST.head - 4) / TL_ST.rowH);
	tlRefresh(true);
	TL_PANELS[s].set("visible", true);
	TL_PANELS[s].grabFocus();
}
TL.open = function(line) { tlOpen(line); };
inline function tlBack()
{
	if (TL_ST.search) { TL_ST.search = false; TL_ST.q = ""; tlRefresh(true); return; }
	if (TL_ST.stack.length <= 1) { tlClose(); return; }
	TL_ST.stack.pop();
	tlRefresh(true);
}
inline function tlStartSearch()
{
	TL_ST.search = true;
	TL_ST.q = "";
	tlPool();
	tlRefresh(false);
	TL_PANELS[TL_ST.screen].grabFocus();
}
// escolhe: entra no grupo ou troca o som / programa e fecha a lista
inline function tlAct(i)
{
	if (i < 0 || i >= TL_ST.rows.length) return;
	local r = TL_ST.rows[i];
	if (r[0] == 1)
	{
		TL_ST.search = false;
		TL_ST.q = "";
		TL_ST.stack.push(r[4]);
		tlRefresh(true);
		return;
	}
	if (r[0] != 2) return;
	local a = r[3];
	local v = r[4];
	tlClose();
	if (a == "prog") openProgram(v[0], v[1]);
	else if (a == "pno")
	{
		// pianoStep(1) avança para v a partir do anterior (camada B: só pianos de amostras)
		local n = PIANOS.length;
		if (LAYER.pno == 1) NAMES.pnoBIdx = (v - 1 + n) % n;
		else pianoIndex = (v - 1 + n) % n;
		pianoStep(1);
	}
	else if (a == "syn" || a == "org") applySound(a, v);
	else if (a == "engine")
	{
		kvSet(paramOf(entryOf("Disp_15")), v);
		showDisp("Disp_15");
		showDisp("Disp_33");
		showDisp("Disp_35");
		showDisp("Disp_36");
		showFmName();
	}
	else if (a == "fm")
	{
		kvSet("FmPatch", v);
		showDisp("Disp_33");
		showFmName();
	}
	else if (a == "model")
	{
		kvSet(paramOf(entryOf("Disp_44")), v);
		if (LAYER.org == 0) irRecall("Organ");
		showDisp("Disp_44");
		updateScreens();
	}
}
inline function tlMoveSel(dir)
{
	local n = TL_ST.rows.length;
	local i = TL_ST.sel;
	local k = 0;
	for (k = 0; k < n; k++)
	{
		i = i + dir;
		if (i < 0 || i >= n) return;
		if (TL_ST.rows[i][0] == 1 || TL_ST.rows[i][0] == 2) break;
	}
	TL_ST.sel = i;
	tlSeeSel();
	TL_PANELS[TL_ST.screen].repaint();
}
inline function tlKey(k)
{
	if (TL_ST.screen < 0) return;
	local d = k.description;
	if (d == "escape") { if (TL_ST.search) tlBack(); else tlClose(); return; }
	if (d == "backspace")
	{
		if (TL_ST.search && TL_ST.q.length > 0) { TL_ST.q = TL_ST.q.substring(0, TL_ST.q.length - 1); tlRefresh(false); }
		else tlBack();
		return;
	}
	if (d == "cursor up") { tlMoveSel(-1); return; }
	if (d == "cursor down") { tlMoveSel(1); return; }
	if (d == "cursor left") { if (!TL_ST.search) tlBack(); return; }
	if (d == "return" || d == "cursor right") { tlAct(TL_ST.sel); return; }
	if (!k.specialKey && k.character != "" && !k.cmd)
	{
		if (!TL_ST.search) tlStartSearch();
		TL_ST.q = TL_ST.q + k.character;
		tlRefresh(false);
	}
}
inline function tlMouse(p, event)
{
	local w = p.getWidth();
	local h = p.getHeight();
	local H = TL_ST.head;
	local sb = TL_ST.rows.length > TL_ST.vis;
	local i = 0;
	if (event.clicked)
	{
		TL_ST.drag = false;
		TL_ST.s0 = TL_ST.scroll;
		if (event.rightClick) tlBack();
		return;
	}
	if (event.drag)
	{
		if (event.rightClick) return;
		if (TL_ST.drag || Math.abs(event.dragY) > 6)
		{
			TL_ST.drag = true;
			TL_ST.scroll = TL_ST.s0 - Math.round(event.dragY / TL_ST.rowH);
			tlClamp();
			p.repaint();
		}
		return;
	}
	if (event.mouseUp)
	{
		if (TL_ST.drag || event.rightClick) return;
		if (event.y < H)
		{
			// linha de cima: lupa à direita, o resto volta um nível
			if (event.x > w - 30) { if (TL_ST.search) tlBack(); else tlStartSearch(); }
			else tlBack();
			return;
		}
		if (sb && event.x > w - 14)
		{
			// barra ▲▼: metade de cima sobe uma página, metade de baixo desce
			TL_ST.scroll += (event.y < H + (h - H) / 2) ? -(TL_ST.vis - 1) : TL_ST.vis - 1;
			tlClamp();
			p.repaint();
			return;
		}
		i = TL_ST.scroll + Math.floor((event.y - H - 2) / TL_ST.rowH);
		if (i < 0 || i >= TL_ST.rows.length) return;
		local r = TL_ST.rows[i];
		if (r[0] == 2 && r[5] != "" && event.x > w - (sb ? 14 : 4) - 24)
		{
			tlFavToggle(r[5]);
			// na lista de favoritos, o item desmarcado sai
			if (!TL_ST.search && TL_ST.stack[TL_ST.stack.length - 1][0] == "fav") TL_ST.rows = tlBuild(TL_ST.stack[TL_ST.stack.length - 1]);
			tlClamp();
			p.repaint();
			return;
		}
		tlAct(i);
		return;
	}
	i = (event.hover && event.y > H) ? TL_ST.scroll + Math.floor((event.y - H - 2) / TL_ST.rowH) : -1;
	if (i != TL_ST.hover) { TL_ST.hover = i; p.repaint(); }
}

// estrela (favorito)
const var TL_STAR = Content.createPath();
for (i = 0; i < 10; i++)
{
	var sa = -Math.PI / 2 + i * Math.PI / 5;
	var sr = i % 2 == 0 ? 0.5 : 0.21;
	if (i == 0) TL_STAR.startNewSubPath(0.5 + sr * Math.cos(sa), 0.5 + sr * Math.sin(sa));
	else TL_STAR.lineTo(0.5 + sr * Math.cos(sa), 0.5 + sr * Math.sin(sa));
}
TL_STAR.closeSubPath();

for (tp in TL_PANELS)
{
	tp.setPaintRoutine(function(g)
	{
		if (TL_ST.screen != this.data.screen) return;
		var w = this.getWidth();
		var h = this.getHeight();
		var H = TL_ST.head;
		var rh = TL_ST.rowH;
		var fs = this.data.screen == 0 ? 15 : 13;
		var rows = TL_ST.rows;
		var n = rows.length;
		var vis = TL_ST.vis;
		var sb = n > vis;
		var rw = w - (sb ? 14 : 4);
		var j = 0;
		g.fillAll(0xFF141414);
		// linha de cima com moldura: ◀ nível, título (ou a busca) e a lupa
		g.setColour(0xFFF2F2F2);
		g.drawRect([3, 3, w - 6, H - 4], 1);
		g.fillTriangle([9, H / 2 - 4, 7, 9], 1.5 * Math.PI);
		g.setFont("Source Code Pro", fs);
		g.drawFittedText(TL_ST.search ? "Buscar: " + TL_ST.q + "_" : TL_ST.title, [22, 3, w - 56, H - 4], "left", 1, 0.7);
		if (TL_ST.search)
		{
			g.fillRect([w - 30, 4, 26, H - 6]);
			g.setColour(0xFF141414);
		}
		var lx = w - 24;
		var ly = H / 2 - 7;
		g.drawEllipse([lx, ly, 10, 10], 1.6);
		g.drawLine(lx + 9, lx + 14, ly + 9, ly + 14, 1.8);
		// linhas da lista
		for (j = 0; j < vis; j++)
		{
			var ri = TL_ST.scroll + j;
			if (ri >= n) break;
			var r = rows[ri];
			var y = H + 2 + j * rh;
			if (r[0] == 0)
			{
				// separador: origem (pasta NORD, bundle, KV)
				g.setColour(0xFF8C8C8C);
				g.setFont("Source Code Pro", fs - 3);
				g.drawAlignedText(r[1], [8, y, rw - 8, rh - 2], "left");
				g.fillRect([8, y + rh - 3, rw - 12, 1]);
				continue;
			}
			if (r[0] == 3)
			{
				g.setColour(0xFF8C8C8C);
				g.setFont("Source Code Pro", fs - 1);
				g.drawAlignedText(r[1], [4, y, rw - 4, rh], "centred");
				continue;
			}
			var cur = r[6];
			if (cur)
			{
				g.setColour(0xFFE8E8E8);
				g.fillRect([3, y, rw - 3, rh - 1]);
			}
			else if (ri == TL_ST.sel || ri == TL_ST.hover)
			{
				g.setColour(0x30FFFFFF);
				g.fillRect([3, y, rw - 3, rh - 1]);
			}
			var tc = cur ? 0xFF141414 : 0xFFF2F2F2;
			var right = rw - 4;
			g.setColour(tc);
			if (r[0] == 1)
			{
				g.fillTriangle([right - 7, y + rh / 2 - 4, 6, 9], 0.5 * Math.PI);
				right -= 12;
			}
			else if (r[5] != "")
			{
				var sz = rh - 6;
				if (tlIsFav(r[5]))
				{
					g.setColour(0xFFFFC83D);
					g.fillPath(TL_STAR, [right - sz, y + 3, sz, sz]);
				}
				else
				{
					g.setColour(cur ? 0xFF555555 : 0xFF9A9A9A);
					g.drawPath(TL_STAR, [right - sz, y + 3, sz, sz], 1.2);
				}
				right -= sz + 6;
			}
			var rtw = 0;
			if (r[2] != "")
			{
				g.setFont("Source Code Pro", fs - 3);
				rtw = Math.min(w * 0.42, Engine.getStringWidth(r[2], "Source Code Pro", fs - 3, 0) + 6);
				g.setColour(cur ? 0xFF444444 : 0xFFA8A8A8);
				g.drawFittedText(r[2], [right - rtw, y, rtw, rh], "right", 1, 0.7);
			}
			g.setColour(tc);
			g.setFont("Source Code Pro", fs);
			g.drawFittedText(r[1], [8, y, right - rtw - 12, rh], "left", 1, 0.6);
		}
		// barra de rolagem com ▲ ▼
		if (sb)
		{
			var bx = w - 12;
			var bh = h - H - 28;
			var th = Math.max(10, bh * vis / n);
			var ty = H + 14 + (bh - th) * TL_ST.scroll / (n - vis);
			g.setColour(0xFF3A3A3A);
			g.fillRect([bx + 3, H + 14, 4, bh]);
			g.setColour(0xFFF2F2F2);
			g.fillRect([bx + 2, ty, 6, th]);
			g.fillTriangle([bx + 1, H + 3, 8, 7], 0);
			g.fillTriangle([bx + 1, h - 10, 8, 7], Math.PI);
		}
	});
	tp.setMouseCallback(function(event) { tlMouse(this, event); });
	tp.setConsumedKeyPresses("all");
	// "tecla", e não "k": com um "reg k" na raiz, o HISE lia o reg e toda lista abria numa busca vazia
	tp.setKeyPressCallback(function(tecla)
	{
		if (isDefined(tecla.isFocusChange) && tecla.isFocusChange) return;
		tlKey(tecla);
	});
}

// ---------- RODAS: marca de para onde a roda está indo ----------
// Pitch: marca branca na posição da roda, traço no centro e seta ▲/▼ quando sai do centro,
// com a faixa acesa do centro até a marca. Mod: faixa acesa de baixo até a marca.
// Os valores chegam no onController (Interface.js chama kvWheelMidi); a tela redesenha no timer.
const var WHEEL = {pb: 0.5, mod: 0.0, dirty: 1};
inline function kvWheelMidi(cc, v)
{
	if (cc == 128) { WHEEL.pb = v / 16383.0; WHEEL.dirty = 1; }
	else if (cc == 1) { WHEEL.mod = v / 127.0; WHEEL.dirty = 1; }
}
const var Rodas = Content.addPanel("Rodas", 8, 1076);
Rodas.setPosition(8, 1076, 88, 160);
Rodas.set("allowCallbacks", "No Callbacks");
Rodas.set("saveInPreset", false);
Rodas.setPaintRoutine(function(g)
{
	var h = this.getHeight();
	var pad = 14;
	var wi = 0;
	for (wi = 0; wi < 2; wi++)
	{
		var x = wi == 0 ? 3 : 47;
		var ww = 37;
		var v = wi == 0 ? WHEEL.pb : WHEEL.mod;
		var top = pad;
		var span = h - 2 * pad;
		var my = top + (1 - v) * span;
		var base = wi == 0 ? top + span / 2 : top + span;
		// faixa acesa do centro (pitch) ou de baixo (mod) até a marca
		g.setColour(0x40FF3B30);
		g.fillRect([x + 4, Math.min(my, base), ww - 8, Math.abs(base - my)]);
		if (wi == 0)
		{
			// centro da roda de pitch
			g.setColour(0x80FFFFFF);
			g.fillRect([x + 2, top + span / 2 - 1, 5, 2]);
			g.fillRect([x + ww - 7, top + span / 2 - 1, 5, 2]);
		}
		// marca da posição
		g.setColour(0xFFFFFFFF);
		g.fillRoundedRectangle([x + 3, my - 2, ww - 6, 4], 2);
		// direção
		if (wi == 0 && v > 0.52) g.fillTriangle([x + ww / 2 - 5, Math.max(1, my - 14), 10, 8], 0);
		if (wi == 0 && v < 0.48) g.fillTriangle([x + ww / 2 - 5, Math.min(h - 9, my + 6), 10, 8], Math.PI);
	}
	g.setFont("Arial Bold", 9);
	g.setColour(0xB0FFFFFF);
	g.drawAlignedText("PITCH", [0, 1, 44, 11], "centred");
	g.drawAlignedText("MOD", [44, 1, 44, 11], "centred");
});
Rodas.setTimerCallback(function()
{
	if (WHEEL.dirty == 0) return;
	WHEEL.dirty = 0;
	this.repaint();
});
Rodas.startTimer(40);

// ---------- TECLADO de 88 teclas (A0 a C8) dentro do quadro do desenho ----------
// as 52 teclas brancas ocupam o mesmo lugar das teclas desenhadas no fundo (x 95 a 1180, y 1097 a 1219)
// DefaultAppearance false: com true o HISE ignora o tamanho e desenha um teclado menor (altura 72) no meio
Keyboard.setPosition(95, 1097, 1085, 122);
Keyboard.setContentData({"Type": "Keyboard", "KeyWidth": 1085.0 / 52.0, "LowKey": 21, "HiKey": 108,
	"DefaultAppearance": false, "BlackKeyRatio": 0.62, "DisplayOctaveNumber": false,
	"UseVectorGraphics": true, "UseFlatStyle": false, "ColourData": {"bgColour": 0x00000000}});
Keyboard.set("bgColour", 0x00000000);


initFromPanel();
Content.getComponent("Disp_2").set("text", "INT");
showDisp("Disp_3");
showDisp("Disp_50");
loadFmBanks();
loadIrNames();
// piano padrão: o último piano da camada A (kvnord\\piano-a.txt) abre já na inicialização;
// se o programa aberto tiver outro, o onNames troca depois (sem corte)
if (PIANO_A_FILE.isFile() && PIANO_A_FILE.loadAsString().trim() != "")
{
	ABERTO.pnoA = PIANO_A_FILE.loadAsString().trim();
	kvSend(ABERTO.pnoA);
}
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
// drawbars, percussão, vibrato). Programa que o motor não leu por dentro: o piano e as amostras do meta.xml.
// Timbre que não está na pasta: o piano elétrico cai no modelo do KV (Rhodes, Wurlitzer,
// Clavinet, CP), o acústico no primeiro piano do mesmo tipo; a camada do synth no motor do synth.
// Camada de oscilador: o motor traduz o som do Nord (oscilador, filtro, envelopes, LFO, vibrato,
// unison, glide) para os parâmetros do synth do KV ("synv"); volumes das camadas também.
inline function nordFindPiano(path)
{
	local i = 0;
	for (i = 0; i < PIANOS.length; i++) if (PIANOS[i].path == path) return i;
	return -1;
}
inline function nordFindSample(path)
{
	local i = 0;
	for (i = 0; i < NORD_SMP.length; i++) if (NORD_SMP[i].nord == path) return i;
	return -1;
}
// modelo do KV para um piano que não está na pasta (-1 = nenhum)
inline function modelForProgram(p)
{
	local txt = (p.faltando.join(" ") + " " + p.nome).toLowerCase();
	local m = 1;
	if (txt.indexOf("clav") != -1 || p.pianoCat == "Clav") return 4;
	for (m = 1; m < EP_KEYS.length; m++)
		for (k in EP_KEYS[m])
			if (txt.indexOf(k) != -1 && epNameOk(m, txt)) return m;
	if (p.pianoCat == "Electric") return 1;
	return -1;
}
// som do synth do Nord na camada l (valores já nos parâmetros do KV)
inline function applySynthValues(l, vals, nome)
{
	LAYER.syn = l;
	KV_BULK.on = true;
	for (n in SYN_LAYER_P) kvSet(n, isDefined(vals[n]) ? vals[n] : KVP_RANGE[KVP[n]][2]);
	KV_BULK.on = false;
	synSample(l, "");
	NAMES.syn[l] = nome;
	NAMES.synIdx[l] = 0;
}
inline function setLayerLevel(sn, l, v)
{
	Content.getComponent(LAYERS[sn][l].f).setValue(v);
	layerGain(sn, l, v);
}
// arm = true: arma o STORE no fim (CRIAR PROGRAMA); false: IMPORTAR TUDO grava sozinho
inline function applyNordProgram(p, arm)
{
	local has = isDefined(p.ns4) && isDefined(p.ns4.secoes);
	local secs = has ? p.ns4.secoes : [(p.pianos.length + p.faltando.length) > 0 ? 1 : 0, p.amostras.length > 0 ? 1 : 0, 0];
	local names = ["Piano", "Synth", "Organ"];
	local s = 0;
	local l = 0;
	for (s = 0; s < 3; s++) { setBtn(SECTION[names[s]].on, secs[s]); applySection(names[s]); }
	// as vagas de arpejo são do programa que estava aberto
	NAMES.arpv = arpVagasVazias();
	kvSet("ArpGroup", 0);
	// piano A: o arquivo da pasta ou, sem ele, a modelagem
	selectLayer("Piano", 0);
	local pa = p.pianos.length > 0 ? p.pianos[0] : "";
	local i = pa != "" ? nordFindPiano(pa) : -1;
	if (i < 0 && secs[0] > 0)
	{
		local m = modelForProgram(p);
		if (m > 0) i = m - 1; // MODELS na ordem do número do modelo
		else for (l = MODELS.length; l < PIANOS.length; l++) if (i < 0 && PIANOS[l].cat == p.pianoCat) i = l;
	}
	if (i >= 0)
	{
		pianoIndex = i;
		PNO_PEND.a = false;
		PNO_PEND.b = false;
		kvSet("PianoModel", PIANOS[i].model);
		if (PIANOS[i].model == 0) loadPianoPath(PIANOS[i].path);
		else pianoPathSet("");
		showPiano(PIANOS[i].nome, PIANOS[i].cat);
	}
	else pianoPathSet(""); // o programa gravado não leva o piano do programa anterior
	// piano B
	local ib = p.pianos.length > 1 && p.pianos[1] != "" ? nordFindPiano(p.pianos[1]) : -1;
	if (ib >= 0) { NAMES.pnoBIdx = ib; NAMES.pnoB = PIANOS[ib].nome; loadPianoB(PIANOS[ib].path); }
	else { NAMES.pnoBIdx = -1; NAMES.pnoB = ""; NAMES.pnoBPath = ""; }
	// (camada B sem o piano dela na pasta fica desligada: tocaria o piano B do programa anterior)
	// pacote sem as camadas (só a lista de timbres): só a A liga, sem herdar as do programa anterior
	for (l = 0; l < 2; l++)
	{
		local pOn = l == 1 && ib < 0 ? 0 : (has ? p.ns4.pno[l] : 1 - l);
		setBtn(LAYERS["Piano"][l].on, pOn);
		layerOn("Piano", l, pOn);
	}
	// synth: amostra Nord na camada (ou o motor do synth)
	local nf = SYN_FACTORY.length + SOUND_USER.syn.length;
	for (l = 0; l < 3; l++)
	{
		local a = l < p.amostras.length ? p.amostras[l] : "";
		local k2 = a != "" ? nordFindSample(a) : -1;
		local layerOnNow = has ? p.ns4.syn[l] : 1 - Math.min(l, 1);
		LAYER.syn = l;
		if (k2 >= 0)
		{
			applySound("syn", nf + k2);
			// a amostra Nord também toca com o arpejo do programa; nos teclados em que o synth é só de
			// amostras (Electro 6, Piano 4/5, Grand 2, Wave 2), com o resto do som também
			local tudo = has && isDefined(p.ns4.somNaAmostra) && p.ns4.somNaAmostra > 0;
			if (has && isDefined(p.ns4.synv))
			{
				KV_BULK.on = true;
				for (n in p.ns4.synv[l]) if (tudo || n.indexOf("Arp") == 0) kvSet(n, p.ns4.synv[l][n]);
				KV_BULK.on = false;
				KVState.setValue(kvValues);
			}
		}
		else if (has && isDefined(p.ns4.synv)) applySynthValues(l, p.ns4.synv[l], p.nome + " " + LAYER_ABC[l]);
		else if (layerOnNow > 0) applySound("syn", 0);
		setBtn(LAYERS["Synth"][l].on, layerOnNow);
		layerOn("Synth", l, layerOnNow);
	}
	// os programas Nord têm 3 camadas de synth: a D fica desligada
	kvSet("SynthLayerDOn", 0);
	setBtn("Btn_ON_OFF_8", 0);
	selectLayer("Synth", 0);
	// órgão (só programas do Stage 4)
	if (has)
	{
		for (l = 0; l < 2; l++)
		{
			local o = p.ns4.org[l];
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
		for (k in p.ns4.fx) kvSet(k, p.ns4.fx[k]);
		KV_BULK.on = false;
		for (l = 1; l < 4; l++) FX_SEL[l] = kvGet(FX_CHAIN[l] + "FxLayers") > 0.5 ? 1 : 0;
		if (!NORD_IMPORT.on) refreshFx();
	}
	// volumes das camadas
	if (has && isDefined(p.ns4.niveis))
	{
		local nv = p.ns4.niveis;
		setLayerLevel("Piano", 0, nv[0]);
		setLayerLevel("Piano", 1, nv[1]);
		for (l = 0; l < 3; l++) setLayerLevel("Synth", l, nv[2 + l]);
		setLayerLevel("Organ", 0, nv[5]);
		setLayerLevel("Organ", 1, nv[6]);
	}
	KVState.setValue(kvValues);
	saveNames();
	mkStart();
	syncPainel();
	if (!arm) return;
	// grava num programa do KV: escolha o número (como o STORE), com o nome do programa Nord
	storeStart(p.nome);
}

// (nordProgAoVivo fica antes, com os programas)
HOOK.nordProg = function(p) { applyNordProgram(p, false); };

// ---------- SETTINGS: áudio, MIDI, biblioteca e o que aceitar do teclado ----------
// (tudo aqui funciona; as escolhas ficam em kvnord\settings.json e voltam ao abrir)
// ---------- SEU TECLADO (0.39.0): curva de força ----------
// Cada teclado manda a força de um jeito: com a mesma mão, um chega a 127 e outro para em 100. A curva
// acerta isso uma vez só, na entrada, antes de qualquer som (o Interface.js chama kvForcaNota em toda
// nota). Padrao = a força passa como veio, igual a antes. Não é parâmetro do motor nem vai nos
// programas: fica no settings.json, pelo nome (acrescentar ou mudar a ordem da tabela não troca a escolha).
// [marca, modelo, força que o teclado manda, força que o KV usa]. Origem: docs/curvas-de-forca.md
const var TECLADOS = [
	["Casio", "PX-330", [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 127], [0, 5, 11, 21, 32, 43, 53, 59, 64, 69, 75, 85, 96, 107, 116, 123, 127]],
	["Casio", "PX-130 / PX-200", [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 127], [0, 5, 11, 21, 32, 43, 53, 59, 64, 69, 75, 85, 96, 107, 116, 123, 127]],
	["Casio", "PX-150 / PX-350", [0, 3, 13, 22, 38, 57, 72, 90, 108, 124, 127], [0, 0, 23, 36, 55, 70, 83, 97, 112, 127, 127]],
	["Casio", "PX-750", [1, 25, 50, 77, 102, 120], [0, 20, 43, 71, 100, 127]],
	["Casio", "PX-S1000", [0, 13, 25, 38, 51, 64, 76, 89, 102, 114, 127], [0, 4, 13, 27, 45, 64, 82, 100, 114, 123, 127]],
	["Casio", "CDP-100", [10, 38, 65, 87, 112], [0, 25, 54, 85, 127]],
	["Casio", "CDP-130", [0, 1, 20, 34, 57, 86, 114, 127], [0, 0, 32, 61, 94, 113, 127, 127]],
	["Yamaha", "CP33", [0, 19, 34, 48, 79, 93, 108, 127], [0, 6, 18, 35, 92, 109, 121, 127]],
	["Yamaha", "CP88", [0, 1, 29, 51, 86, 113, 127], [0, 0, 32, 58, 98, 127, 127]],
	["Yamaha", "MOX8", [0, 12, 22, 41, 79, 90, 120], [0, 30, 44, 58, 77, 86, 127]],
	["Yamaha", "P-45", [0, 18, 108, 127], [0, 0, 127, 127]],
	["Yamaha", "P-80", [0, 10, 26, 42, 58, 74, 90, 106, 117, 127], [0, 0, 14, 33, 55, 79, 101, 118, 127, 127]],
	["Yamaha", "P-115", [0, 10, 28, 48, 74, 100, 127], [0, 5, 30, 70, 106, 127, 127]],
	["Yamaha", "P-255", [0, 13, 109], [1, 3, 127]],
	["Yamaha", "P-515", [0, 20, 39, 56, 64, 73, 93, 105, 116], [0, 18, 36, 54, 64, 74, 96, 110, 127]],
	["Yamaha", "DGX-670", [0, 1, 33, 59, 82, 99, 111, 127], [0, 0, 13, 32, 64, 96, 114, 127]],
	["Yamaha", "PSR-E343", [0, 4, 22, 31, 58, 118, 127], [0, 0, 32, 64, 96, 127, 127]],
	["Roland", "FP-7", [0, 112], [0, 127]],
	["Roland", "FP-10", [0, 1, 18, 32, 50, 108, 127], [0, 0, 30, 57, 84, 127, 127]],
	["Roland", "FP-90", [0, 7, 18, 34, 52, 73, 98, 127], [0, 8, 21, 38, 57, 78, 102, 127]],
	["Roland", "FP-90X", [0, 1, 23, 59, 90, 116, 127], [0, 0, 32, 64, 96, 126, 127]],
	["Roland", "RD-300GX", [0, 1, 9, 35, 64, 127], [0, 0, 40, 64, 96, 127]],
	["Roland", "RD-700GX", [0, 20, 57, 87, 127], [0, 15, 52, 84, 127]],
	["Roland", "RD-700NX", [0, 1, 24, 71, 87, 127], [0, 0, 32, 64, 96, 127]],
	["Roland", "Juno-DS88", [1, 15, 24, 32, 45, 63, 79, 90, 105, 127], [2, 4, 9, 27, 44, 75, 100, 119, 127, 127]],
	["Roland", "Juno Stage", [0, 19, 32, 40, 60, 77, 95, 112, 127], [0, 11, 22, 29, 47, 64, 85, 105, 127]],
	["Nord", "Electro 3", [0, 1, 29, 74, 93, 127], [0, 0, 32, 64, 96, 127]],
	["Nord", "Piano 2 HP", [0, 20, 35, 52, 73, 93, 112, 127], [0, 13, 24, 42, 74, 102, 119, 127]],
	["Korg", "D1", [0, 27, 41, 56, 69, 83, 89, 98, 127], [0, 14, 29, 44, 65, 94, 108, 121, 127]],
	["Korg", "Kronos", [0, 1, 15, 30, 51, 69, 87, 104, 119, 127], [0, 0, 11, 28, 55, 79, 102, 114, 125, 127]],
	["Korg", "SP-170", [0, 25, 41, 54, 69, 82, 98, 127], [6, 15, 35, 57, 94, 116, 123, 127]],
	["Korg", "SP-300", [0, 5, 15, 30, 48, 58, 71, 83, 95, 104, 114, 127], [0, 13, 29, 46, 64, 75, 84, 94, 109, 119, 122, 127]],
	["Kawai", "ES7", [0, 5, 26, 51, 83, 112, 127], [0, 0, 32, 64, 96, 124, 127]],
	["Kawai", "ES110", [7, 29, 53, 87, 99, 105, 127], [0, 20, 48, 97, 119, 127, 127]],
	["Kawai", "MP8", [0, 1, 18, 45, 80, 117, 127], [0, 0, 32, 64, 96, 127, 127]],
	["Kawai", "MP11", [0, 34, 68, 96, 127], [0, 32, 64, 96, 127]],
	["Kawai", "VPC1", [0, 21, 38, 59, 80, 100, 118, 127], [0, 14, 29, 48, 67, 90, 116, 127]],
	["Kurzweil", "PC3X", [3, 5, 15, 30, 49, 72, 98, 127], [0, 24, 44, 62, 79, 95, 111, 127]],
	["Studiologic", "Numa Piano X GT", [0, 7, 18, 34, 52, 73, 98, 127], [0, 8, 21, 38, 57, 78, 102, 127]],
	["Studiologic", "SL73 / SL88 Studio", [7, 17, 26, 34, 43, 50, 57, 65, 74, 83, 91, 101, 110, 120], [1, 5, 11, 19, 29, 39, 51, 64, 79, 93, 103, 113, 122, 127]],
	["Studiologic", "SL-880", [10, 37, 61, 97, 121], [0, 22, 50, 102, 127]],
	["Studiologic", "VMK-188 Plus", [0, 28, 50, 66, 80, 95, 110, 127], [0, 24, 50, 68, 87, 102, 116, 127]],
	["Arturia", "KeyLab 88 MkII", [0, 14, 27, 37, 52, 72, 98, 113, 127], [1, 8, 24, 41, 65, 85, 106, 118, 127]],
	["M-Audio", "Hammer 88", [0, 1, 22, 41, 62, 94, 127], [0, 0, 32, 64, 96, 127, 127]],
	["M-Audio", "Keystation 88 MK3", [0, 16, 32, 48, 61, 71, 83, 94, 109, 127], [0, 4, 11, 27, 54, 86, 116, 125, 127, 127]],
	["Akai", "MPK88", [0, 16, 48, 83, 127], [3, 29, 64, 96, 127]],
	["Alesis", "Q49", [0, 1, 43, 90, 110, 127], [0, 0, 32, 64, 96, 127]],
	["N. Instruments", "Kontrol S88 MK3", [0, 14, 27, 37, 52, 72, 98, 127], [0, 8, 24, 41, 65, 85, 106, 127]],
	["Outro", "Sai forte demais", [0, 32, 64, 96, 127], [0, 21, 52, 88, 127]],
	["Outro", "Sai fraco demais", [0, 32, 64, 96, 127], [0, 45, 76, 103, 127]]
];
const var TEC = {i: -1, modelos: []}; // i = linha da tabela (-1 = Padrao)
const var TEC_MARCAS = [];
for (i = 0; i < TECLADOS.length; i++)
	if (TEC_MARCAS.indexOf(TECLADOS[i][0]) < 0) TEC_MARCAS.push(TECLADOS[i][0]);
const var KV_FORCA = []; // força que chega -> força que toca, pronta para a nota não calcular nada
for (i = 0; i < 128; i++) KV_FORCA.push(i);
inline function kvForcaNota()
{
	Message.setVelocity(KV_FORCA[Message.getVelocity()]);
}
// a curva entre os pontos é reta; antes do primeiro e depois do último fica parada. Nunca dá 0: uma
// nota fraca continua soando
inline function forcaDaCurva(v, xs, ys)
{
	local u = xs.length - 1;
	local r = ys[u];
	local k = 0;
	if (v <= xs[0]) r = ys[0];
	else
		for (k = 1; k <= u; k++)
			if (v <= xs[k])
			{
				r = ys[k - 1] + (ys[k] - ys[k - 1]) * (v - xs[k - 1]) / (xs[k] - xs[k - 1]);
				break;
			}
	return Math.range(Math.round(r), 1, 127);
}
inline function tecladoUsar(linha)
{
	TEC.i = linha;
	local v = 0;
	for (v = 1; v < 128; v++) KV_FORCA[v] = linha < 0 ? v : forcaDaCurva(v, TECLADOS[linha][2], TECLADOS[linha][3]);
}
inline function tecladoNome()
{
	return TEC.i < 0 ? "" : TECLADOS[TEC.i][0] + " " + TECLADOS[TEC.i][1];
}
inline function tecladoLer(nome)
{
	local j = 0;
	local achou = -1;
	for (j = 0; j < TECLADOS.length; j++)
		if (TECLADOS[j][0] + " " + TECLADOS[j][1] == nome) achou = j;
	tecladoUsar(achou);
}

const var SETTINGS_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/settings.json");
inline function settingsSave()
{
	local o = {};
	for (k in SET_PARAMS) o[k] = kvGet(k);
	o.Teclado = tecladoNome();
	SETTINGS_FILE.writeObject(o);
}
// VOLUME DA SAIDA (0.31.0): reforço geral em dB, igual para todos os programas. No motor o padrão é
// 0 (o som de antes); no painel nasce em +6 e o que o usuário escolher fica no settings.json
const var SET_SAIDA_DB = [0, 3, 6, 9, 12];
const var SET_SAIDA_PADRAO = 6;
// REALISMO (0.32.0): no motor o padrão é 0 (o som de antes); no painel nasce CHEIO, igual para todos
// os programas
const var SET_REAL = [0, 0.5, 1];
const var SET_REAL_PADRAO = 1;
inline function settingsLoad()
{
	kvSet("OutputBoost", SET_SAIDA_PADRAO);
	kvSet("Realism", SET_REAL_PADRAO);
	if (!isDefined(SETTINGS_FILE) || !SETTINGS_FILE.isFile()) return;
	local o = SETTINGS_FILE.loadAsObject();
	if (!isDefined(o)) return;
	for (k in SET_PARAMS)
		if (isDefined(o[k])) kvSet(k, o[k]);
	if (isDefined(o.Teclado)) tecladoLer(o.Teclado);
}
settingsLoad();
// os ajustes da SETTINGS que também estão no EDITAR (MONO e GRAVE MONO do master) ficam no
// settings.json quando mudam por lá
inline function onEditKnobSet(component, value)
{
	onEditKnob(component, value);
	local i = EDIT_KNOBS.indexOf(component);
	if (editPage == "" || editPage == "synth" || i < 0 || i >= EDIT_PAGES[editPage].length) return;
	if (SET_PARAMS.indexOf(EDIT_PAGES[editPage][i][0]) >= 0) settingsSave();
}
for (k in EDIT_KNOBS) k.setControlCallback(onEditKnobSet);

// ---------- seletor em visor: texto, troca e a lista ----------
inline function edSelTexto(k, v)
{
	local i = AMP_KNOBS.indexOf(k);
	local n = Math.round(v);
	if (i >= 0) return AMP_FIELDS[i][0] == "RigPreType" ? AMP_PRE_NAMES[n] : (AMP_FIELDS[i][0] == "RigAmpType" ? AMP_CAB_NAMES[n] : AMP_MIC_NAMES[n]);
	i = EDIT_KNOBS.indexOf(k);
	if (editPage == "synth") return i < SYN_ED.items.length ? synFmt(SYN_IT[SYN_ED.items[i]], v) : "";
	return LISTS[ED_LISTA[EDIT_PAGES[editPage][i][0]]][n];
}
inline function edSelPoe(k, v)
{
	k.setValue(v);
	if (AMP_KNOBS.indexOf(k) >= 0) onAmpKnob(k, v);
	else onEditKnobSet(k, v);
	for (q in ED_SELS) if (q.get("visible")) q.repaint();
}
// a lista abre por cima da página: um clique escolhe, um clique fora fecha
const var EditLista = Content.addPanel("EditLista", 0, 0);
EditLista.set("parentComponent", "EditPanel");
EditLista.setPosition(0, 0, EDIT_W, EDIT_H);
EditLista.set("saveInPreset", false);
EditLista.set("allowCallbacks", "Clicks, Hover & Dragging");
EditLista.set("visible", false);
EditLista.setZLevel("AlwaysOnTop");
EditLista.data.sobre = -1;
EditLista.setPaintRoutine(function(g)
{
	var L = ED_LISTA_ABERTA;
	var n = 0;
	g.setColour(0x66000000);
	g.fillRoundedRectangle([0, 0, this.getWidth(), this.getHeight()], 10);
	var w = L.cols * L.cw + 12;
	var h = L.lin * 25 + 38;
	g.setColour(0xFF0B0B0B);
	g.fillRoundedRectangle([L.x, L.y, w, h], 6);
	g.setColour(0x80FFFFFF);
	g.drawRoundedRectangle([L.x, L.y, w, h], 6, 1);
	g.setFont("Arial Bold", 11);
	g.setColour(0xFFFF5A50);
	g.drawAlignedText(L.titulo, [L.x + 14, L.y + 8, w - 28, 16], "left");
	g.setFont("Source Code Pro", 12);
	for (n = 0; n < L.itens.length; n++)
	{
		var cx = L.x + 6 + Math.floor(n / L.lin) * L.cw;
		var cy = L.y + 30 + (n % L.lin) * 25;
		var atual = n == L.valor;
		if (atual || n == this.data.sobre)
		{
			g.setColour(atual ? 0xFFF2F2F2 : 0xFF333333);
			g.fillRoundedRectangle([cx, cy, L.cw - 2, 23], 3);
		}
		g.setColour(atual ? 0xFF111111 : 0xFFF2F2F2);
		g.drawFittedText(L.itens[n], [cx + 8, cy, L.cw - 18, 23], "left", 1, 0.7);
	}
});
inline function edListaFecha() { EditLista.set("visible", false); ED_LISTA_ABERTA.k = undefined; }
inline function edListaAbre(q)
{
	local L = ED_LISTA_ABERTA;
	local k = q.data.k;
	local a = k.get("min");
	local n = Math.round(k.get("max") - a) + 1;
	local maior = q.data.nome.length;
	local i = 0;
	L.k = k;
	L.titulo = q.data.nome;
	L.valor = Math.round(k.getValue() - a);
	L.itens = [];
	for (i = 0; i < n; i++)
	{
		local tx = edSelTexto(k, a + i);
		if (!isDefined(tx)) tx = "" + (a + i);
		L.itens.push(tx);
		if (tx.length > maior) maior = tx.length;
	}
	L.lin = n <= 12 ? n : Math.min(24, Math.max(8, Math.ceil(n / 4)));
	L.cols = Math.ceil(n / L.lin);
	L.cw = Math.range(maior * 8 + 22, 110, Math.floor(1120 / L.cols));
	L.cw = L.cols == 1 ? Math.max(L.cw, q.getWidth() - 12) : L.cw;
	L.x = Math.min(q.get("x"), EDIT_W - 16 - L.cols * L.cw - 12);
	L.y = q.get("y") + q.getHeight() + 4;
	if (L.y + L.lin * 25 + 38 > EDIT_H - 10) L.y = Math.max(10, EDIT_H - 10 - L.lin * 25 - 38);
	EditLista.data.sobre = -1;
	EditLista.set("visible", true);
	EditLista.repaint();
}
EditLista.setMouseCallback(function(event)
{
	var L = ED_LISTA_ABERTA;
	var c = Math.floor((event.x - L.x - 6) / L.cw);
	var r = Math.floor((event.y - L.y - 30) / 25);
	var n = c >= 0 && c < L.cols && r >= 0 && r < L.lin && c * L.lin + r < L.itens.length ? c * L.lin + r : -1;
	if (n != this.data.sobre) { this.data.sobre = n; this.repaint(); }
	if (!event.clicked) return;
	var alvo = L.k;
	edListaFecha();
	if (n >= 0 && isDefined(alvo)) edSelPoe(alvo, alvo.get("min") + n);
});
inline function onEditRestoreSet(component, value)
{
	onEditRestore(component, value);
	if (value >= 0.5 && editPage == "master") settingsSave();
}
EditRestore.setControlCallback(onEditRestoreSet);

// zoom do SETTINGS: só os valores que cabem nesta tela (ver "JANELA" no começo)
const var KV_ZOOMS_OK = [];
for (i = 0; i < KV_ZOOMS.length; i++)
	if (KV_ZOOMS[i] <= KV_ZOOM_MAX) KV_ZOOMS_OK.push(KV_ZOOMS[i]);
const var SetAudio = Content.addFloatingTile("SetAudio", 0, 0);
SetAudio.set("parentComponent", "SettingsPanel");
SetAudio.setPosition(20, 96, 440, 370);
SetAudio.set("ContentType", "CustomSettings");
const var SET_AUDIO_DADOS = {
	"Type": "CustomSettings", "FontSize": 15,
	"ColourData": {"textColour": "0xFFFFFFFF", "bgColour": "0x00000000", "itemColour1": "0xFFD52B2B"},
	"Driver": true, "Device": true, "Output": true, "BufferSize": true, "SampleRate": true,
	"ScaleFactor": true, "GlobalBPM": false, "StreamingMode": false, "GraphicRendering": false,
	"SustainCC": false, "VoiceAmountMultiplier": false, "ClearMidiCC": false, "SampleLocation": false,
	"DebugMode": false, "UseOpenGL": false,
	"ScaleFactorList": KV_ZOOMS_OK
};
SetAudio.setContentData(SET_AUDIO_DADOS);
const var SetMidi = Content.addFloatingTile("SetMidi", 0, 0);
SetMidi.set("parentComponent", "SettingsPanel");
SetMidi.setPosition(500, 96, 260, 250);
SetMidi.set("ContentType", "MidiSources");
SetMidi.setContentData({"Type": "MidiSources", "FontSize": 15,
	"ColourData": {"textColour": "0xFFFFFFFF", "bgColour": "0x00000000", "itemColour1": "0xFFD52B2B"}});

inline function setButton(id, text, x, y, w, toggle)
{
	local b = Content.addButton(id, 0, 0);
	b.setLocalLookAndFeel(BOTAO_SET_LAF);
	b.set("parentComponent", "SettingsPanel");
	b.setPosition(x, y, w, 32);
	b.set("text", text);
	b.set("saveInPreset", false);
	b.set("isMomentary", !toggle);
	return b;
}
// MIDI por seção
const var SetMulti = setButton("SetMulti", "MIDI POR SECAO", 500, 356, 260, true);
const var SET_CH = [];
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
const var SetFolder = setButton("SetFolder", "ESCOLHER PASTA NORD", 790, 230, 290, false);
const var SetBackup = setButton("SetBackup", "LER SO UM BACKUP / PACOTE", 790, 272, 290, false);
const var SetScan = setButton("SetScan", "LER A PASTA DE NOVO", 790, 314, 290, false);
const var ProgPrev = setButton("ProgPrev", "<", 790, 436, 56, false);
const var ProgNext = setButton("ProgNext", ">", 852, 436, 56, false);
const var ProgMake = setButton("ProgMake", "CRIAR PROGRAMA", 914, 436, 166, false);
const var ProgAll = setButton("ProgAll", "IMPORTAR TUDO (BANCOS N)", 790, 538, 290, false);
// aceitar do teclado
const var SET_ACCEPT = [
	setButton("SetSus", "PEDAL SUSTAIN", 30, 626, 146, true),
	setButton("SetPbMod", "PITCH BEND / MOD", 186, 626, 164, true),
	setButton("SetAt", "AFTERTOUCH", 360, 626, 120, true),
	setButton("SetExpr", "PEDAL EXPRESSAO", 490, 626, 160, true)
];
const var SET_ACCEPT_P = ["AcceptSustain", "AcceptPbMod", "AcceptAftertouch", "AcceptExpression"];
const var SetClose = setButton("SetClose", "FECHAR", 810, 984, 240, false);
// microfone do VOCODER: que entrada e quanto ganho
inline function setCombo(id, items, x, y, w)
{
	local c = Content.addComboBox(id, 0, 0);
	c.set("parentComponent", "SettingsPanel");
	c.setPosition(x, y, w, 28);
	c.set("items", items);
	c.set("saveInPreset", false);
	return c;
}
const var SetMicIn = setCombo("SetMicIn", "Entradas 1 + 2\nSo a entrada 1\nSo a entrada 2", 30, 504, 200);
const var SetMicGain = setCombo("SetMicGain", "Ganho 0 dB\nGanho +6 dB\nGanho +12 dB\nGanho +18 dB\nGanho +24 dB", 250, 504, 200);
inline function onSetMic(component, value)
{
	if (component == SetMicIn) kvSet("VocMicInput", value - 1);
	else kvSet("VocMicGain", (value - 1) * 6);
	settingsSave();
}
SetMicIn.setControlCallback(onSetMic);
SetMicGain.setControlCallback(onSetMic);

const var SetSaida = setCombo("SetSaida", "0 dB (como antes)\n+3 dB\n+6 dB (padrao)\n+9 dB\n+12 dB", 30, 700, 200);
inline function onSetSaida(component, value)
{
	kvSet("OutputBoost", SET_SAIDA_DB[Math.range(Math.round(value) - 1, 0, 4)]);
	settingsSave();
}
SetSaida.setControlCallback(onSetSaida);

const var SetReal = setCombo("SetReal", "Desligado (som antigo)\nMedio\nCheio (padrao)", 450, 700, 200);
inline function onSetReal(component, value)
{
	kvSet("Realism", SET_REAL[Math.range(Math.round(value) - 1, 0, 2)]);
	settingsSave();
}
SetReal.setControlCallback(onSetReal);

// SEU TECLADO: a marca e, ao lado, os modelos dela. Escolher a marca já usa o primeiro modelo
const var SetTecMarca = setCombo("SetTecMarca", "Padrao\n" + TEC_MARCAS.join("\n"), 690, 628, 150);
const var SetTecModelo = setCombo("SetTecModelo", "-", 850, 628, 230);
inline function tecladoMostra()
{
	local m = TEC.i < 0 ? -1 : TEC_MARCAS.indexOf(TECLADOS[TEC.i][0]);
	local nomes = [];
	local j = 0;
	TEC.modelos = [];
	for (j = 0; j < TECLADOS.length; j++)
		if (m >= 0 && TECLADOS[j][0] == TEC_MARCAS[m])
		{
			TEC.modelos.push(j);
			nomes.push(TECLADOS[j][1]);
		}
	SetTecMarca.setValue(m + 2);
	SetTecModelo.set("items", m < 0 ? "-" : nomes.join("\n"));
	SetTecModelo.set("enabled", m >= 0);
	SetTecModelo.setValue(m < 0 ? 1 : TEC.modelos.indexOf(TEC.i) + 1);
	SettingsPanel.repaint();
}
inline function onSetTecMarca(component, value)
{
	local m = Math.round(value) - 2;
	local j = 0;
	local primeiro = -1;
	for (j = TECLADOS.length - 1; j >= 0; j--)
		if (m >= 0 && TECLADOS[j][0] == TEC_MARCAS[m]) primeiro = j;
	tecladoUsar(primeiro);
	tecladoMostra();
	settingsSave();
}
SetTecMarca.setControlCallback(onSetTecMarca);
inline function onSetTecModelo(component, value)
{
	if (TEC.i < 0) return;
	tecladoUsar(TEC.modelos[Math.range(Math.round(value) - 1, 0, TEC.modelos.length - 1)]);
	settingsSave();
	SettingsPanel.repaint();
}
SetTecModelo.setControlCallback(onSetTecModelo);

inline function settingsShow()
{
	tecladoMostra();
	SetSaida.setValue(Math.range(Math.round(kvGet("OutputBoost") / 3), 0, 4) + 1);
	SetReal.setValue(Math.range(Math.round(kvGet("Realism") * 2), 0, 2) + 1);
	SetMulti.setValue(kvGet("MidiMulti"));
	for (i = 0; i < 3; i++)
	{
		SET_CH[i].setValue(kvGet(["MidiChPiano", "MidiChSynth", "MidiChOrgan"][i]));
		SET_CH[i].set("enabled", kvGet("MidiMulti") >= 0.5);
	}
	for (i = 0; i < 4; i++) SET_ACCEPT[i].setValue(kvGet(SET_ACCEPT_P[i]));
	SetMicIn.setValue(Math.round(kvGet("VocMicInput")) + 1);
	SetMicGain.setValue(Math.round(kvGet("VocMicGain") / 6) + 1);
	versaoLer();
	SettingsPanel.set("visible", true);
	SettingsPanel.repaint();
}
inline function onSetMulti(component, value)
{
	kvSet("MidiMulti", value);
	for (c in SET_CH) c.set("enabled", value >= 0.5);
	settingsSave();
}
SetMulti.setControlCallback(onSetMulti);
inline function onSetCh(component, value)
{
	local i = SET_CH.indexOf(component);
	kvSet(["MidiChPiano", "MidiChSynth", "MidiChOrgan"][i], value);
	settingsSave();
}
for (c in SET_CH) c.setControlCallback(onSetCh);
inline function onSetAccept(component, value)
{
	kvSet(SET_ACCEPT_P[SET_ACCEPT.indexOf(component)], value);
	settingsSave();
}
for (b in SET_ACCEPT) b.setControlCallback(onSetAccept);
inline function onSetFolder(component, value)
{
	if (value < 0.5) return;
	choosePianoFolder();
}
SetFolder.setControlCallback(onSetFolder);
inline function onSetScan(component, value)
{
	if (value < 0.5) return;
	rescanPianos();
	SettingsPanel.repaint();
}
SetScan.setControlCallback(onSetScan);
inline function onSetBackup(component, value)
{
	if (value < 0.5) return;
	chooseNordBackup();
}
SetBackup.setControlCallback(onSetBackup);
inline function onProgBrowse(component, value)
{
	if (value < 0.5 || CAT.programas.length == 0) return;
	local n = CAT.programas.length;
	NPROG.i = (NPROG.i % n + (component == ProgNext ? 1 : n - 1)) % n;
	SettingsPanel.repaint();
}
ProgPrev.setControlCallback(onProgBrowse);
ProgNext.setControlCallback(onProgBrowse);
inline function onProgMake(component, value)
{
	if (value < 0.5 || CAT.programas.length == 0) return;
	applyNordProgram(CAT.programas[NPROG.i % CAT.programas.length], true);
	SettingsPanel.set("visible", false);
}
ProgMake.setControlCallback(onProgMake);
HOOK.catalog = function() { SettingsPanel.repaint(); };
// IMPORTAR TUDO: cada programa Nord da pasta (e dos backups) vira um programa do KV nos bancos
// N1, N2... Um por vez: monta o som nos painéis sem abrir arquivos no motor e grava o preset.
const var ImportTimer = Engine.createTimerObject();
ImportTimer.setTimerCallback(function()
{
	var ni = NORD_IMPORT.i;
	if (ni >= CAT.programas.length)
	{
		this.stopTimer();
		NORD_IMPORT.on = false;
		var lista = [];
		for (p in CAT.programas) lista.push({nome: p.nome, origem: p.origem});
		NORD_PROGS_FILE.writeObject({lista: lista});
		loadNordProgs();
		// abre o primeiro importado (agora sim o motor abre piano e amostras)
		bank = 8;
		program = 0;
		if (progFile(8, 0).isFile()) Engine.loadUserPreset(progFile(8, 0));
		if (NORD_IMPORT.falhas > 0) showProgram(fmtNum(NORD_IMPORT.falhas, 0) + " de " + fmtNum(lista.length, 0) + " programas NAO foram gravados: confira o disco");
		else showProgram(fmtNum(lista.length, 0) + " programas Nord importados (bancos N1-N" + fmtNum(bankCount() - 8, 0) + ")");
		SettingsPanel.repaint();
		return;
	}
	applyNordProgram(CAT.programas[ni], false);
	if (!presetGrava(progFile(8 + Math.floor(ni / 10), ni % 10))) NORD_IMPORT.falhas += 1;
	NORD_IMPORT.i = ni + 1;
	kvTela("Screen_1_L6", "Importando " + fmtNum(ni + 1, 0) + " / " + fmtNum(CAT.programas.length, 0));
});
inline function onProgAll(component, value)
{
	if (value < 0.5 || CAT.programas.length == 0 || NORD_IMPORT.on) return;
	NORD_IMPORT.on = true;
	NORD_IMPORT.i = 0;
	NORD_IMPORT.falhas = 0;
	SettingsPanel.set("visible", false);
	ImportTimer.startTimer(60);
}
ProgAll.setControlCallback(onProgAll);
inline function onSetClose(component, value)
{
	if (value < 0.5) return;
	SettingsPanel.set("visible", false);
}
SetClose.setControlCallback(onSetClose);
inline function onSettingsBtn(component, value)
{
	if (value < 0.5) return;
	if (SettingsPanel.get("visible")) SettingsPanel.set("visible", false);
	else settingsShow();
}
// ---------- OTIMIZAR O PC (0.37.0) ----------
// O build/Analisar-PC.ps1 roda escondido, vê o que pesa no PC e grava pc-analise.json; com -Otimizar ele
// antes deixa o Windows pronto para tocar (plano de energia, USB, prioridade, tarefas em pausa), e tudo
// volta sozinho quando o KV fecha. O que fazer ao abrir fica em abertura.json; sem ele, vale os dois.
const var PCO_SCRIPT = FileSystem.fromAbsolutePath(KV_ROOT + "/kv-stage/build/Analisar-PC.ps1");
const var PCO_ARQ = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/pc-analise.json");
const var ABRE_ARQ = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/abertura.json");
const var ABRE = {tela: 1, otimizar: 1};
const var PCO_ESPERA = 180; // batidas de 0,5 s até desistir
inline function abreLer()
{
	if (!ABRE_ARQ.isFile()) return;
	local o = ABRE_ARQ.loadAsObject();
	if (!isDefined(o)) return;
	if (isDefined(o.tela)) ABRE.tela = o.tela;
	if (isDefined(o.otimizar)) ABRE.otimizar = o.otimizar;
}
abreLer();
const var PcoTask = Engine.createBackgroundTask("KVAnalisarPC");
const var PcoTimer = Engine.createTimerObject();
// a resposta vem pelo arquivo; o que o programa escreve na tela não interessa
const var PCO_SAIDA = function(tarefa, acabou, texto) {};
inline function pcoFim(resumo)
{
	PCO.fase = 0;
	PCO.resumo = resumo;
	SettingsPanel.repaint();
}
inline function pcoRodar(otimiza)
{
	if (PCO.fase > 0) return;
	if (!PCO_SCRIPT.isFile())
	{
		pcoFim("falta a pasta kv-stage em " + KV_ROOT + ": rode o comando de atualizar");
		return;
	}
	if (PCO_ARQ.isFile()) PCO_ARQ.deleteFileOrDirectory();
	PCO.fase = otimiza ? 2 : 1;
	PCO.espera = PCO_ESPERA;
	local args = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", PCO_SCRIPT.toString(0), "-Raiz", KV_ROOT];
	if (otimiza) args.push("-Otimizar");
	PcoTask.runProcess("powershell.exe", args, PCO_SAIDA);
	PcoTimer.startTimer(500);
	SettingsPanel.repaint();
}
PcoTimer.setTimerCallback(function()
{
	PCO.espera -= 1;
	if (PCO_ARQ.isFile())
	{
		this.stopTimer();
		var o = PCO_ARQ.loadAsObject();
		if (isDefined(o) && isDefined(o.itens))
		{
			PCO.itens = o.itens;
			PCO.hora = o.hora;
			pcoFim(o.resumo);
		}
		else pcoFim("nao consegui ler a analise: aperte VER DE NOVO");
	}
	else if (PCO.espera <= 0)
	{
		this.stopTimer();
		pcoFim("o Windows nao respondeu: aperte VER DE NOVO");
	}
});
const var SetPcoOtim = setButton("SetPcoOtim", "OTIMIZAR AGORA", 30, 936, 240, false);
const var SetPcoVer = setButton("SetPcoVer", "VER DE NOVO", 290, 936, 240, false);
const var SetPcoAuto = setButton("SetPcoAuto", "OTIMIZAR AO ABRIR", 550, 936, 240, true);
const var SetPcoTela = setButton("SetPcoTela", "ABRIR NESTA TELA", 810, 936, 240, true);
SetPcoAuto.setValue(ABRE.otimizar);
SetPcoTela.setValue(ABRE.tela);
inline function onPcoRodar(component, value)
{
	if (value < 0.5) return;
	pcoRodar(component == SetPcoOtim);
}
SetPcoOtim.setControlCallback(onPcoRodar);
SetPcoVer.setControlCallback(onPcoRodar);
inline function onPcoAbre(component, value)
{
	ABRE.otimizar = SetPcoAuto.getValue();
	ABRE.tela = SetPcoTela.getValue();
	ABRE_ARQ.writeObject(ABRE);
}
SetPcoAuto.setControlCallback(onPcoAbre);
SetPcoTela.setControlCallback(onPcoAbre);

Content.getComponent("Btn_SETTINGS_1").set("isMomentary", true);
Content.getComponent("Btn_SETTINGS_1").setControlCallback(onSettingsBtn);

// ---------- JANELA: canto de arrastar ----------
// O standalone do HISE não deixa puxar a borda da janela. Este canto (embaixo à direita, criado
// por último para ficar por cima de tudo) faz o mesmo: arrastar muda o zoom, a janela acompanha
// e a proporção da interface fica sempre a mesma. Vai de 50% até o maior tamanho que cabe na tela.
// Duplo clique volta a 100% (ou ao maior da lista que caiba). O HISE guarda o zoom para a
// próxima vez que o programa abrir.
const var KV_GRIP = 26;
const var JanelaCanto = Content.addPanel("JanelaCanto", KV_UI_W - KV_GRIP, KV_UI_H - KV_GRIP);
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
inline function kvZoomDoMouse(ax, ay)
{
	local z = Settings.getZoomLevel();
	local zx = (ax + JanelaCanto.data.ox) * z / KV_UI_W;
	local zy = (ay + JanelaCanto.data.oy) * z / KV_UI_H;
	local nz = Math.abs(zx - z) > Math.abs(zy - z) ? zx : zy;
	nz = Math.round(nz * 32) / 32; // passos de 1/32 (cerca de 48 pontos de largura)
	return Math.max(KV_ZOOMS[0], Math.min(KV_ZOOM_FIT, nz));
}
inline function kvZoomPadrao()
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

// ---------- AUDIO: driver ocupado (0.18.2, refeito na 0.32.3) ----------
// O driver ASIO da UR22 não abre quando outro programa (o navegador, por exemplo) usa a placa.
// O KV toca assim mesmo, pelo "Windows Audio", que divide a placa com os outros programas:
//  - na abertura quem troca é o próprio programa (build/Corrigir-HISE.ps1), antes de a tela abrir;
//  - aqui, a cada 1,5 s, o KV confere se o áudio está aberto e andando. Se fechou ou parou, tenta o
//    ASIO e, se não der, passa para o Windows Audio na mesma hora. Sem nenhuma saída, tenta de novo
//    a cada 9 s, até a placa voltar.
// Na próxima abertura ele tenta o ASIO primeiro. SETTINGS > TENTAR ASIO volta sem fechar o programa.
// Quem escolhe o Windows Audio no SETTINGS por conta própria não é mudado.
// Atenção: com o driver fechado o HISE devolve "" no tipo e -1 na taxa, nunca "ASIO". Por isso o
// driver que o usuário quer fica guardado em AUDIO_G.quer.
const var AudioTimer = Engine.createTimerObject();
const var AUDIO_PARADO = 4;   // batidas de 1,5 s com o driver aberto e a rotina de áudio parada
const var AUDIO_ESPERA = 6;   // batidas entre as tentativas quando nada abre
// o driver guardado pelo HISE na última vez, ou "" (primeira abertura)
inline function audioSalvo()
{
	local f = FileSystem.getFolder(FileSystem.AppData).getChildFile("DeviceSettings.xml");
	if (!f.isFile()) return "";
	// o split do HISE só separa por um caractere: por isso indexOf e substring
	local t = f.loadAsString();
	local p = t.indexOf("deviceType=\"");
	if (p == -1) return "";
	t = t.substring(p + 12, t.length);
	return t.substring(0, t.indexOf("\""));
}
AUDIO_G.salvo = audioSalvo();
AUDIO_G.quer = AUDIO_FLAG.isFile() ? "ASIO" : AUDIO_G.salvo;
inline function audioPreferida(nome)
{
	local n = nome.toLowerCase();
	local b = 0;
	for (b = 0; b < AUDIO_CHAVES.length; b++)
		if (n.indexOf(AUDIO_CHAVES[b]) != -1) return true;
	return false;
}
// abre a UR22 (ou outra placa Steinberg/Yamaha) do driver atual; sem ela, as outras saídas dele
inline function audioEscolherPlaca()
{
	local nomes = Settings.getAvailableDeviceNames();
	local a = 0;
	for (a = 0; a < nomes.length; a++)
	{
		if (audioPreferida(nomes[a]))
		{
			if (Settings.getCurrentAudioDevice() != nomes[a]) Settings.setAudioDevice(nomes[a]);
			if (audioAberto()) return;
		}
	}
	for (a = 0; a < nomes.length; a++)
	{
		if (audioAberto()) return;
		Settings.setAudioDevice(nomes[a]);
	}
}
// "curto" vai para a tela do KV STAGE, onde cabe pouco texto; o aviso inteiro fica no SETTINGS
inline function audioAviso(msg, curto)
{
	if (msg == AUDIO_G.aviso) return;
	AUDIO_G.aviso = msg;
	if (msg != "") kvTela("Screen_1_L6", curto);
	SettingsPanel.repaint();
}
// refaz as listas do SETTINGS > AUDIO, que o HISE só lê quando o bloco é criado
inline function audioMenus()
{
	SetAudio.setContentData(SET_AUDIO_DADOS);
}
inline function audioAbrir(tipo)
{
	if (Settings.getAvailableDeviceTypes().indexOf(tipo) == -1) return false;
	Settings.setAudioDeviceType(tipo);
	audioEscolherPlaca();
	return audioAberto() && Settings.getCurrentAudioDeviceType() == tipo;
}
inline function audioAsioAberto()
{
	if (AUDIO_FLAG.isFile()) AUDIO_FLAG.deleteFileOrDirectory();
	AUDIO_G.fase = 3;
	AUDIO_G.quer = "ASIO";
}
inline function audioReserva()
{
	AUDIO_G.fase = 2;
	if (AUDIO_G.quer == "ASIO")
	{
		AUDIO_FLAG.writeString("ASIO nao abriu; o KV passou para " + Settings.getCurrentAudioDeviceType() + ". Na proxima abertura ele tenta o ASIO primeiro.");
		audioAviso("ASIO ocupado: tocando pelo " + Settings.getCurrentAudioDeviceType() + ". SETTINGS > TENTAR ASIO", "ASIO ocupado: " + Settings.getCurrentAudioDeviceType());
	}
	else audioAviso("Audio de volta pelo " + Settings.getCurrentAudioDeviceType(), "Audio de volta");
}
// passa para o driver do Windows; "evita" é o que acabou de parar
inline function audioIrWindows(evita)
{
	local ok = evita != "Windows Audio" && audioAbrir("Windows Audio");
	if (!ok) ok = audioAbrir("DirectSound");
	if (!ok) return false;
	if (Settings.getAvailableSampleRates().indexOf("48000") != -1 && Settings.getCurrentSampleRate() != 48000) Settings.setSampleRate(48000);
	if (Settings.getAvailableBufferSizes().indexOf(480) != -1 && Settings.getCurrentBufferSize() != 480) Settings.setBufferSize(480);
	return audioAberto();
}
// o áudio fechou ou parou: abre o que der, na ordem ASIO, Windows Audio, DirectSound
inline function audioRecuperar(parou)
{
	AUDIO_G.uptime = -1.0;
	AUDIO_G.parado = 0;
	AUDIO_G.espera = AUDIO_ESPERA;
	if (AUDIO_G.quer != "" && AUDIO_G.quer != parou && audioAbrir(AUDIO_G.quer))
	{
		if (AUDIO_G.quer == "ASIO") audioAsioAberto();
		audioAviso("", "");
	}
	else if (audioIrWindows(parou)) audioReserva();
	else audioAviso("Sem audio: nenhuma saida abriu. Confira a UR22", "SEM AUDIO: veja a UR22");
	audioMenus();
}
// true quando o driver diz que está aberto mas a rotina de áudio não roda há 6 s
inline function audioParado()
{
	local t = Engine.getUptime();
	AUDIO_G.parado = t == AUDIO_G.uptime ? AUDIO_G.parado + 1 : 0;
	AUDIO_G.uptime = t;
	return AUDIO_G.parado >= AUDIO_PARADO;
}
AudioTimer.setTimerCallback(function()
{
	var tipo = Settings.getCurrentAudioDeviceType();
	if (AUDIO_G.espera > 0) AUDIO_G.espera--;
	if (!audioAberto())
	{
		if (AUDIO_G.espera == 0) audioRecuperar("");
		return;
	}
	if (audioParado())
	{
		if (AUDIO_G.espera == 0) audioRecuperar(tipo);
		return;
	}
	if (tipo == "ASIO")
	{
		audioAsioAberto();
		audioAviso("", "");
		return;
	}
	if (AUDIO_G.fase == 0 && AUDIO_G.quer == "ASIO")
	{
		// o ASIO guardado falhou agora na abertura, ou a vez anterior terminou na reserva
		if (AUDIO_G.salvo != "ASIO" && audioAbrir("ASIO")) audioAsioAberto();
		else if (audioAberto() || audioIrWindows("")) audioReserva();
		else AUDIO_G.fase = 2;
		audioMenus();
		return;
	}
	if (AUDIO_G.fase != 2)
	{
		AUDIO_G.fase = 3;
		AUDIO_G.quer = tipo;
		audioAviso("", "");
	}
});
// SETTINGS: estado do áudio e o botão para voltar ao ASIO
const var SetAsio = setButton("SetAsio", "TENTAR ASIO", 330, 60, 130, false);
inline function onSetAsio(component, value)
{
	if (value < 0.5) return;
	AUDIO_G.quer = "ASIO";
	audioAviso("Tentando o ASIO...", "Tentando o ASIO...");
	audioRecuperar("");
	if (AUDIO_G.fase == 3) kvTela("Screen_1_L6", "ASIO aberto");
}
SetAsio.setControlCallback(onSetAsio);
if (!Engine.isPlugin()) AudioTimer.startTimer(1500);

// ---------- MARCAS DE ALTERAÇÃO (*): o timer que compara com a foto ----------
// (a foto e o que conta como mudança ficam no bloco MARCAS DE ALTERAÇÃO, perto do onState)
const var MK_LINES = ["Screen_1_L2", "Screen_1_L3", "Screen_1_L4", "Screen_1_L5", "Screen_2_L2", "Screen_3_L1", "Screen_4_L1"];
inline function mkStars(n)
{
	local t = "";
	local i = 0;
	for (i = 0; i < n; i++) t += "*";
	return t;
}
const var MkTimer = Engine.createTimerObject();
MkTimer.setTimerCallback(function()
{
	// durante a abertura e o IMPORTAR TUDO o estado está pela metade
	if (KV_BULK.on || NORD_IMPORT.on) return;
	if (MK.settle > 0) { MK.settle -= 1; mkSnap(); }
	var s = 0;
	var l = 0;
	var j = 0;
	var c = 0;
	var sec = [0, 0, 0];
	var lay = [[0, 0], [0, 0, 0, 0], [0, 0]];
	if (MK.base.length == KV_N)
	{
		for (j = 0; j < KV_N; j++)
		{
			s = MK_SEC[j];
			if (s >= 0 && Math.abs(kvValues[j] - MK.base[j]) > 0.00001)
			{
				sec[s] = 1;
				l = MK_LAY[j];
				if (l >= 0 && l < lay[s].length) lay[s][l] = 1;
			}
		}
	}
	var nm = mkNames();
	if (MK.bnames.length == 3)
		for (s = 0; s < 3; s++)
			for (l = 0; l < nm[s].length; l++)
				if (nm[s][l] != MK.bnames[s][l]) { sec[s] = 1; lay[s][l] = 1; }
	var pre = {};
	pre["Screen_1_L2"] = mkStars(sec[0] + sec[1] + sec[2]);
	var rows = ["Screen_1_L3", "Screen_1_L4", "Screen_1_L5"];
	for (s = 0; s < 3; s++)
	{
		c = 0;
		for (l = 0; l < lay[s].length; l++) c += lay[s][l];
		if (sec[s] > 0 && c == 0) c = 1;
		pre[rows[s]] = mkStars(c);
	}
	pre["Screen_2_L2"] = lay[0][Math.range(LAYER.pno, 0, 1)] > 0 ? "*" : "";
	pre["Screen_3_L1"] = lay[1][Math.range(LAYER.syn, 0, 3)] > 0 ? "*" : "";
	pre["Screen_4_L1"] = lay[2][Math.range(LAYER.org, 0, 1)] > 0 ? "*" : "";
	var sig = "";
	for (id in MK_LINES) sig += pre[id] + "|";
	if (sig == MK.sig) return;
	MK.sig = sig;
	for (id in MK_LINES)
	{
		if (MK_PRE[id] == pre[id]) continue;
		MK_PRE[id] = pre[id];
		if (isDefined(KV_TELA_RAW[id])) kvTela(id, KV_TELA_RAW[id]);
	}
});

// fim da abertura: grava o estado uma vez
KV_BULK.on = false;
KVState.setValue(kvValues);
mkStart();
MkTimer.startTimer(250);
// o KV abre nas configurações (placa, MIDI) e já deixa o PC pronto; os dois se desligam no SETTINGS
if (!Engine.isPlugin())
{
	if (ABRE.tela > 0.5) settingsShow();
	if (ABRE.otimizar > 0.5) pcoRodar(true);
	else if (ABRE.tela > 0.5) pcoRodar(false);
}
