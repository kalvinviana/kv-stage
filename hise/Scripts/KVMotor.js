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

