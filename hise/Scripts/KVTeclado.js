// KV Stage – rodas, teclado da tela e programas da pasta NORD.
// Parte de um script só: a ordem está no Interface.js.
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

