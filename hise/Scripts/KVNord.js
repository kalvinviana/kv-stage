// KV Stage – catálogo da pasta NORD nos painéis, aplicar tudo ao abrir um programa e a marca de alteração (*).
// Parte de um script só: a ordem está no Interface.js.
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

