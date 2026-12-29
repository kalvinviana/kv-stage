// KV Stage – BOUTIQUE: páginas do SYNTH e a arrumação dos blocos.
// Parte de um script só: a ordem está no Interface.js.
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

