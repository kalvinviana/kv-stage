// KV Stage – BOUTIQUE: EDITAR PASSOS, o desenho do arpejo.
// Parte de um script só: a ordem está no Interface.js.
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

