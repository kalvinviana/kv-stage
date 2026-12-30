// KV Stage – painel EDITAR: módulos, desenho e botões da página.
// Parte de um script só: a ordem está no Interface.js.
// ---------- EDITAR: uma página própria para cada módulo (o painel continua igual) ----------
// O EDITAR de cada seção abre só a página daquele módulo, por cima, no topo (1170 x 700; os
// efeitos à direita continuam à vista): ajustes finos em blocos, os efeitos do módulo e o
// AMP / MICROFONE dele. O EDITAR do PIANO abre Piano, Piano calculado (cauda e armário), Piano
// elétrico ou Clavinet conforme o timbre (editPianoPage). MASTER (fita, transformador, calor) abre pelo botão MASTER de cada página.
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
	// cauda e armário calculados: os mesmos ajustes Ep*, com o que cada um faz num piano acústico
	"acu": [
		["EpHardness", "DUREZA"], ["EpBell", "BATIDA"], ["EpPickup", "MICROFONE"], ["EpNoise", "RUIDO MEC."],
		["EpSustain", "SUSTENTACAO"], ["EpDamper", "ABAFADOR"], ["EpBeat", "BATIMENTO"], ["PianoResonance", "RESSONANCIA"],
		["PianoSoundboard", "TAMPO"], ["PianoLid", "TAMPA"], ["PianoAge", "NOVO A VELHO"], ["PianoPedalNoise", "RUIDO PEDAL"],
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
	"acu": [["MARTELO", 4, "k"], ["CORDAS", 4, "k"], ["CORPO", 4, "k"], ["TOM E CALOR", 4, "k"]],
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
const var EDIT_TITLES = {"piano": "PIANO", "acu": "PIANO", "ep": "PIANO ELETRICO", "clav": "CLAVINET D6", "organ": "ORGAO B3 / LESLIE", "synth": "SYNTH", "synthx": "SYNTH - SAIDA", "synthc": "SYNTH - CLASSICOS", "synthm": "SYNTH - MORPH / ARPEJO", "master": "MASTER"};
const var EDIT_SUBS = {
	"piano": "Piano acustico escolhido no painel. Arraste para ajustar, duplo clique volta ao original.",
	"ep": "Gravacao Nord + modelagem para o ajuste fino. Arraste para ajustar, duplo clique volta ao original.",
	"acu": "Piano acustico calculado. Temperamento, posicao do microfone e nota por nota ficam na BOUTIQUE.",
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
const var EDIT_AMP_SEC = {"piano": "Piano", "acu": "Piano", "ep": "Piano", "clav": "Piano", "synthx": "Synth", "organ": "Organ"};
const var EDIT_FOCUS = {"piano": 1, "acu": 1, "ep": 1, "clav": 1, "synth": 2, "synthx": 2, "synthc": 2, "synthm": 2, "organ": 3, "master": 0};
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

