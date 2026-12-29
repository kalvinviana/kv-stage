// KV Stage – BOUTIQUE: páginas PIANO, ÓRGÃO, EFEITOS e MASTER.
// Parte de um script só: a ordem está no Interface.js.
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

