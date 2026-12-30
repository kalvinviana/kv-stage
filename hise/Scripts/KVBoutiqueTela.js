// KV Stage – BOUTIQUE: a tela, as ações, o tamanho da janela e o que se mexe com o som.
// Parte de um script só: a ordem está no Interface.js.
// ---------- janela por cima (blocos fechados que abrem com um clique) ----------
inline function bqPopItems(key)
{
	local L = ["A", "B"];
	local a = [];
	local i = 0;
	if (key == "ring") return BQI_RING;
	if (key == "voz") return BQI_VOZ;
	if (key == "pnolay")
	{
		for (i = 0; i < 2; i++) a.push(["PianoLayer" + L[i] + "On", "CAMADA " + L[i], "b"]);
		for (i = 0; i < 2; i++) a.push(["PianoLayer" + L[i] + "Gain", "VOLUME " + L[i], "db"]);
		return a;
	}
	return [];
}
inline function bqPopup(g)
{
	local it = bqPopItems(BQ.pop);
	local c = Math.min(6, it.length);
	local w = c * 124 + 20;
	local rows = Math.ceil(it.length / c);
	local h = 44 + rows * BQ_CH;
	local x = (BQ_X0 + BQG.x1) / 2 - w / 2;
	local y = Math.floor((BQG.h - h) / 2);
	BQG.cw = 124;
	BQG.ch = BQ_CH;
	BQG.oy = 0;
	g.setColour(0x99000000);
	g.fillRect(bqA(0, 0, BQG.w, BQG.h));
	BqPanel.data.hits.clear();
	bqHit(0, 0, BQG.w, BQG.h, "popclose", 0, 0);
	bqRR(g, x - 6, y - 6, x + w + 6, y + h + 6, 10, 0xFF000000, 0xFFFFFFFF);
	bqBlock(g, x, y, BQ.popTitle + "   (clique fora para fechar)", it, c, {});
}

// ---------- desenho da tela ----------
BqPanel.setPaintRoutine(function(g)
{
	this.data.hits.clear();
	VIVO.vis.clear();
	BQG.oy = 0;
	BQ.lab = {};
	BQ.pageParams.clear();
	if (BQ.tab == 0) { bqFrame(g, "MODELOS DO PIANO", BQ_PMODELS, Math.round(bqGet("PianoModel")), "pmodel"); bqPagePiano(g); }
	else if (BQ.tab == 1) { bqFrame(g, "MODELOS DO ORGAO", BQ_OMODELS, Math.round(bqGet("OrganModel")), "omodel"); bqPageOrgan(g); }
	else if (BQ.tab == 2) { bqFrame(g, "MOTORES DO SYNTH", bqMotors(), Math.round(bqGet("OscMode")), "motor"); bqPageSynthSom(g); }
	else if (BQ.tab == 3) { bqFrame(g, "MOTORES DO SYNTH", bqMotors(), Math.round(bqGet("OscMode")), "motor"); if (BQ.arp && bqHas("ArpStepNotes1")) bqPageArp(g); else bqPageMov(g); }
	else if (BQ.tab == 4) { bqFrame(g, "MOTORES DO SYNTH", bqMotors(), Math.round(bqGet("OscMode")), "motor"); bqPageSaida(g); }
	else if (BQ.tab == 5) { bqFrame(g, "CADEIAS DE EFEITO", BQ_CHAINS, BQ.fxChain, "chain"); bqPageFx(g); }
	else { bqFrame(g, "SECAO", BQ_AMSEC, BQ.amSec, "amsec"); bqPageAmp(g); }
	if (BQ.pop != "") bqPopup(g);
	// canto de arrastar (três riscos), como no Stage
	for (d in [7, 13, 19]) bqLine(g, BQG.w - 4, BQG.h - d - 1, BQG.w - d - 1, BQG.h - 4, 0xFFC8C8CE, 2);
	bqHit(BQG.w - 34, BQG.h - 34, BQG.w, BQG.h, "grip", 0, 0);
	BqCpu.set("visible", BQ.pop == ""); // com uma lista aberta, a página escurece inteira
	BqCpu.repaint();
	if (isDefined(HOOK.visores)) HOOK.visores(); // o visor ao vivo que não é desta página sai junto com o desenho antigo
});

// ---------- ações ----------
// muda pelo nome completo (com o prefixo da camada), sem passar pelo layerName: é o que o
// DESFAZER, o A/B e o COLAR usam (a camada escolhida pode ter mudado desde então)
inline function bqSetRaw(full, v)
{
	local i = KVP[full];
	local r = [];
	local x = 0.0;
	if (!isDefined(i)) return;
	r = KVP_RANGE[i];
	x = Math.range(v, r[0], r[1]);
	kvValues[i - KVP_OFFSET] = x;
	KV.setAttribute(i, x);
	if (!KV_BULK.on) KVState.setValue(kvValues);
}
inline function bqGetRaw(full) { return kvValues[KVP[full] - KVP_OFFSET]; }
// o piano da camada A na tela é o do modelo que está valendo (o DESFAZER e o A/B também mudam o modelo)
inline function bqPianoSync()
{
	local m = Math.round(kvGet("PianoModel"));
	local j = 0;
	if (pianoIndex >= 0 && pianoIndex < PIANOS.length && PIANOS[pianoIndex].model == m) return;
	if (m > 0) j = m - 1;
	else j = BQ.pnoAcu;
	if (j < 0 || j >= PIANOS.length || PIANOS[j].model != m) return;
	if (pianoIndex >= 0 && pianoIndex < PIANOS.length && PIANOS[pianoIndex].model == 0) BQ.pnoAcu = pianoIndex;
	pianoIndex = j;
	PNO_PEND.a = false;
	if (m == 0) loadPianoPath(PIANOS[j].path);
	else pianoPathSet("");
	NAMES.pnoA = PIANOS[j].nome;
	saveNames();
	HOOK.pianoLayer();
}
inline function bqAfterChange()
{
	bqPianoSync();
	syncSynthPanel();
	syncOrganPanel();
	updateScreens();
}
inline function bqMsg(t)
{
	BQ.msg = t;
	BQ.msgT = 8;
}
inline function bqUndo(redo)
{
	local st = redo ? BQ.redo : BQ.undo;
	local e = [];
	local n = 0;
	local grupo = -1;
	if (st.length == 0) return;
	// uma mexida no desenho do arpejo muda vários valores com o mesmo número de grupo: volta tudo junto
	KV_BULK.on = true;
	while (st.length > 0)
	{
		e = st[st.length - 1];
		if (n > 0 && (e.length < 4 || e[3] != grupo)) break;
		st.removeElement(st.length - 1);
		bqSetRaw(e[0], redo ? e[2] : e[1]);
		if (redo) BQ.undo.push(e);
		else BQ.redo.push(e);
		n++;
		if (e.length < 4) break;
		grupo = e[3];
	}
	KV_BULK.on = false;
	KVState.setValue(kvValues);
	bqAfterChange();
}
// A/B: duas versões do som inteiro para comparar
inline function bqAB(n)
{
	local i = 0;
	local cur = [];
	local o = [];
	if (n == BQ.ab) return;
	for (i = 0; i < kvValues.length; i++) cur.push(kvValues[i]);
	BQ.abStore[BQ.ab] = cur;
	BQ.ab = n;
	o = BQ.abStore[n];
	if (!isDefined(o) || o == 0) { bqMsg("B guardou uma copia do som; mexa a vontade e volte para A."); return; }
	KV_BULK.on = true;
	for (i = 0; i < o.length; i++)
		if (o[i] != kvValues[i]) { kvValues[i] = o[i]; KV.setAttribute(i + KVP_OFFSET, o[i]); }
	KV_BULK.on = false;
	KVState.setValue(kvValues);
	bqAfterChange();
}
// troca de modelo do piano ou do órgão: volta os IRs do motor escolhido, como no STAGE, e o
// DESFAZER devolve tudo junto
inline function bqModelo(p, v, sec)
{
	local ps = [p, sec + "RigCabIR", sec == "Piano" ? "PianoBodyIR" : "LeslieIR"];
	local o = [];
	local i = 0;
	if (Math.round(kvGet(p)) == v) return;
	for (i = 0; i < 3; i++) o.push(kvGet(ps[i]));
	BQ.grupo = BQ.grupo + 1;
	kvSet(p, v);
	if (sec == "Piano" || LAYER.org == 0) irRecall(sec);
	for (i = 0; i < 3; i++)
		if (kvGet(ps[i]) != o[i]) bqUndoAdd([layerName(ps[i]), o[i], kvGet(ps[i]), BQ.grupo]);
	BQ.redo.clear();
	bqAfterChange();
}
// ---------- escala do Scala (.scl) para a cauda e o armário ----------
// número escrito no .scl ("701.955", "-3.5", "100."): só com parseInt, que o HISE tem
inline function scalaNum(t)
{
	local s = t.trim();
	local neg = s.indexOf("-") == 0;
	local p = 0;
	local a = "";
	local b = "";
	local r = 0.0;
	if (neg || s.indexOf("+") == 0) s = s.substring(1, s.length);
	p = s.indexOf(".");
	a = p >= 0 ? s.substring(0, p) : s;
	b = p >= 0 ? s.substring(p + 1, s.length) : "";
	r = a.length > 0 ? parseInt(a) : 0;
	if (b.length > 0) r += parseInt(b) / Math.pow(10, b.length);
	return neg ? -r : r;
}
// lê um .scl: {ok, d} com os 12 desvios (cents, do Dó ao Si, contra o temperamento igual),
// ou {ok: false, msg} com o motivo de não servir
inline function scalaLer(txt)
{
	local ls = txt.split("\n");
	local i = 0;
	local l = "";
	local k = -1;
	local n = 0;
	local c = 0.0;
	local q = [];
	local d = [0.0];
	for (i = 0; i < ls.length; i++)
	{
		l = ls[i].trim();
		if (l.indexOf("!") == 0) continue;
		k++;
		if (k == 0) continue;
		// primeira palavra da linha (o resto pode ser comentário)
		if (l.indexOf(" ") > 0) l = l.substring(0, l.indexOf(" "));
		if (l.indexOf("\t") > 0) l = l.substring(0, l.indexOf("\t"));
		if (k == 1)
		{
			n = parseInt(l);
			if (n != 12) return {ok: false, msg: "o arquivo tem " + n + " notas; so escalas de 12 notas servem no piano"};
			continue;
		}
		if (l == "") continue;
		if (l.indexOf(".") >= 0) c = scalaNum(l);
		else
		{
			q = l.split("/");
			if (scalaNum(q[0]) <= 0 || (q.length > 1 && scalaNum(q[1]) <= 0)) return {ok: false, msg: "um intervalo do arquivo nao e um numero"};
			c = 1200 * Math.log(scalaNum(q[0]) / (q.length > 1 ? scalaNum(q[1]) : 1)) / Math.log(2);
		}
		if (d.length < 12) d.push(c - 100 * d.length);
		else if (Math.abs(c - 1200) > 0.5) return {ok: false, msg: "a escala nao fecha na oitava"};
	}
	if (n != 12 || d.length != 12) return {ok: false, msg: "o arquivo tem " + n + " notas; so escalas de 12 notas servem no piano"};
	for (i = 0; i < 12; i++) if (Math.abs(d[i]) > 100) return {ok: false, msg: "uma nota sai mais de 100 cents do temperamento igual"};
	return {ok: true, d: d};
}
// põe a escala no temperamento SCALA (com desfazer, como qualquer ajuste)
inline function scalaAplica(txt, nome)
{
	local r = scalaLer(txt);
	local i = 0;
	if (!r.ok) { bqMsg("ESCALA .SCL: " + r.msg + "."); return false; }
	for (i = 0; i < 12; i++) bqSet("PianoTemperCents" + i, Math.round(r.d[i] * 100) / 100);
	bqSet("PianoTemper", 7);
	BQ.scala = nome.toUpperCase();
	bqAfterChange();
	bqMsg("ESCALA .SCL: " + nome + " aberta no temperamento SCALA.");
	return true;
}
inline function bqScalaAbre()
{
	FileSystem.browse(FileSystem.getFolder(FileSystem.UserHome), false, "*.scl", function(f)
	{
		if (!isDefined(f) || !f.isFile()) return;
		scalaAplica(f.loadAsString(), f.toString(1));
		BqPanel.repaint();
	});
}

// piano: modelo 0 = o piano da biblioteca (o último acústico, ou o primeiro da lista), 1..6 =
// modelagens. Vale sempre para a camada A: a B só toca pianos de amostras
inline function bqPianoModel(m)
{
	local j = 0;
	local i = pianoIndex;
	if (LAYER.pno == 1) bqMsg("O modelo e o da camada A (a B toca so pianos de amostras).");
	if (Math.round(kvGet("PianoModel")) == m) return;
	if (i >= 0 && i < PIANOS.length && PIANOS[i].model == 0) BQ.pnoAcu = i;
	if (m == 0)
	{
		if (BQ.pnoAcu >= PIANOS.length || (BQ.pnoAcu >= 0 && PIANOS[BQ.pnoAcu].model != 0)) BQ.pnoAcu = -1;
		for (j = 0; j < PIANOS.length; j++) if (BQ.pnoAcu < 0 && PIANOS[j].model == 0) BQ.pnoAcu = j;
		if (BQ.pnoAcu < 0) { bqMsg("Nenhum piano acustico na biblioteca."); return; }
	}
	bqModelo("PianoModel", m, "Piano");
}
// seletor: anda um passo (com volta) dentro da faixa
inline function bqStep(p, u, dir)
{
	local r = bqRange(p);
	local v = Math.round(bqGet(p));
	local n = bqSelN(p, u);
	if (u == "FMSET") { bqSet(p, (v + dir * 8 + 128) % 128); return; }
	v = r[0] + (v - r[0] + dir + n) % n;
	// corpo do piano: não há IR de fábrica (1)
	if (u == "BODY" && v == 1) v = n > 2 ? (dir > 0 ? 2 : 0) : 0;
	if (p == "PianoModel") { bqPianoModel(v); return; }
	if (p == "OrganModel") { bqModelo("OrganModel", v, "Organ"); return; }
	bqSet(p, v);
	if (p == "OscMode" || p == "Waveform" || p == "FilterType") bqAfterChange();
}
const var BQ_KEEP = {"OscMode": 1, "Waveform": 1, "Wavetable": 1, "OrganModel": 1, "PianoModel": 1, "LfoDest": 1, "FmPatch": 1};
inline function bqRestorePage()
{
	for (p in BQ.pageParams)
		if (!isDefined(BQ_KEEP[p]) && bqHas(p)) bqSet(p, bqRange(p)[2]);
	bqAfterChange();
	bqMsg("Ajustes desta pagina voltaram ao padrao (motor, modelo e tabela ficaram).");
}
inline function bqLayerSel(kind, i)
{
	if (kind == "syn") selectLayer("Synth", i);
	else if (kind == "pno") selectLayer("Piano", i);
	else selectLayer("Organ", i);
}
inline function bqHitAt(x, y)
{
	local hs = BqPanel.data.hits;
	local i = 0;
	for (i = hs.length - 1; i >= 0; i--)
		if (x >= hs[i][0] && x < hs[i][2] && y >= hs[i][1] && y < hs[i][3]) return hs[i];
	return 0;
}
inline function bqSelect(p, u)
{
	BQ.sel = {p: p, label: isDefined(BQ.lab[p]) ? BQ.lab[p] : p, block: BQ_TABS[BQ.tab], u: u};
}
// BUSCAR: texto digitado procura nos nomes dos ajustes das páginas já abertas
const var BqFind = Content.addLabel("BqFind", 0, 0);
BqFind.set("parentComponent", "BqPanel");
inline function bqFindPos() { BqFind.setPosition((BQG.w - 404) * BQS + 2, BQOY + 72 * BQS + 2, 200 * BQS - 4, 32 * BQS - 4); }
bqFindPos();
// o número da CPU muda o tempo todo: fica num painel só dele, para não redesenhar a página inteira
const var BqCpu = Content.addPanel("BqCpu", 0, 0);
BqCpu.set("parentComponent", "BqPanel");
BqCpu.set("saveInPreset", false);
BqCpu.set("enabled", false); // o clique passa para a BOUTIQUE
BqCpu.set("opaque", true);
BqCpu.setPaintRoutine(function(g)
{
	g.fillAll(0xFF080808);
	bqCpu(g, 6, 6);
});
inline function bqCpuPos() { BqCpu.setPosition(Math.round((BQG.w - 244) * BQS), Math.round(BQOY + 16 * BQS), Math.round(108 * BQS), Math.round(32 * BQS)); }
bqCpuPos();
BqFind.set("editable", true);
BqFind.set("saveInPreset", false);
BqFind.set("text", "");
BqFind.set("fontSize", 12);
BqFind.set("textColour", 0xFFFAFAFA);
BqFind.set("bgColour", 0xFF060606);
BqFind.set("visible", false);
inline function onBqFind(component, value)
{
	local q = component.get("text").toUpperCase();
	local best = "";
	component.set("visible", false);
	if (q == "") return;
	for (p in BQ.where)
		if (best == "" && (BQ.labAll[p].toUpperCase().indexOf(q) >= 0 || p.toUpperCase().indexOf(q) >= 0)) best = p;
	if (best == "") { bqMsg("BUSCAR: nada com \"" + q + "\" nas paginas ja abertas."); BqPanel.repaint(); return; }
	BQ.tab = BQ.where[best];
	BQ.sel = {p: best, label: BQ.labAll[best], block: BQ_TABS[BQ.tab], u: BQ.unit[best]};
	bqMsg("BUSCAR: " + BQ.labAll[best] + " (" + BQ_TABS[BQ.tab] + ")");
	BqPanel.repaint();
}
BqFind.setControlCallback(onBqFind);
// ---------- tamanho da janela ----------
// A Boutique se arruma sozinha: a janela pode ter qualquer proporção. Aqui a janela de pw x ph
// pontos da tela vira o tamanho da interface (Content.setWidth / setHeight) e o zoom. A interface
// nunca fica mais estreita que a do Stage (1540). Janela larga: os blocos cabem em menos fileiras,
// a interface fica mais baixa (até 1000) e o zoom, e com ele as letras, sobe.
inline function bqTamanho(w, h)
{
	BQG.iw = w;
	BQG.ih = h;
	BQG.w = w / BQS;
	BQG.h = Math.floor(h / BQS);
	BQG.x1 = BQG.w - 320;
	BqPanel.setPosition(0, 0, w, h);
	bqFindPos();
	bqCpuPos();
	Content.setWidth(w);
	Content.setHeight(h);
}
inline function bqJanela(pw, ph)
{
	local area = Content.getScreenBounds(false);
	local w = Math.range(pw, 770, Math.max(770, area[2] - 16));
	local h = Math.range(ph, 500, Math.max(500, area[3] - 48));
	local base = KV_UI_W / KV_UI_H;
	local z = 1.0;
	if (w / h <= base) z = w / KV_UI_W;
	else z = h / (KV_UI_H - 236 * Math.min(1.0, (w / h - base) / 0.55));
	z = Math.range(z, 0.5, 2.0);
	BQG.jw = w;
	BQG.jh = h;
	bqTamanho(Math.round(Math.max(KV_UI_W, w / z)), Math.round(Math.range(h / z, 1000, 1800)));
	if (Math.abs(z - Settings.getZoomLevel()) > 0.001) Settings.setZoomLevel(z);
}
inline function bqClose()
{
	// o Stage volta com o tamanho que tinha
	bqTamanho(KV_UI_W, KV_UI_H);
	// (se ela abriu maximizada e a janela voltou ao normal, sem passar do que cabe na tela)
	Settings.setZoomLevel(Math.min(BQG.zs, KV_ZOOM_FIT));
	BqPanel.stopTimer();
	BqPanel.set("visible", false);
	BqFind.set("visible", false);
	settingsSave(); // os ajustes de MIDI ficam no arquivo do SETTINGS, não no programa
	if (editPage != "") editOpen(editPage);
	else syncPainel();
}

inline function bqClick(h, x)
{
	local t = h[4];
	local a = h[5];
	local b = h[6];
	local n = 0;
	local f = 0;
	if (t == "k" || t == "s" || t == "b") bqSelect(a, t == "b" ? "pct" : b);
	if (t == "k") { BQ.drag = {on: true, p: a, u: b, f0: bqFrac(a, b, bqGet(a)), v0: bqGet(a)}; return; }
	if (t == "s") { bqStep(a, b, x < (h[0] + h[2]) / 2 ? -1 : 1); return; }
	if (t == "b") { bqSet(a, bqGet(a) > 0.5 ? 0 : 1); bqAfterChange(); return; }
	if (t == "tab") { BQ.tab = a; BQ.pop = ""; BQ.arp = false; return; }
	if (t == "arpabre") { ardAbre(); return; }
	if (t.indexOf("ar") == 0 && t.length == 3) { ardClick(t, a, b, x); return; }
	if (t == "motor") { bqSet("OscMode", a); bqAfterChange(); return; }
	if (t == "pmodel") { bqPianoModel(a); return; }
	if (t == "scala") { bqScalaAbre(); return; }
	if (t == "omodel") { bqModelo("OrganModel", a, "Organ"); return; }
	if (t == "chain") { BQ.fxChain = a; return; }
	if (t == "amsec") { BQ.amSec = a; return; }
	if (t == "fxsel") { BQ.fxSel = a; return; }
	if (t == "layer") { bqLayerSel(b, a); return; }
	if (t == "inst") { n = SYN_INST.length; synSetInst((SYN_ED.inst[LAYER.syn] + a + n) % n); return; }
	if (t == "prog") { f = ARROW["Screen_1_L2"]; f(a); BQ.undo.clear(); BQ.redo.clear(); return; }
	if (t == "back") { bqClose(); return; }
	if (t == "undo") { bqUndo(false); return; }
	if (t == "redo") { bqUndo(true); return; }
	if (t == "ab") { bqAB(a); return; }
	if (t == "copy")
	{
		BQ.clip = {};
		for (p in BQ.pageParams) BQ.clip[layerName(p)] = bqGetRaw(layerName(p));
		BQ.clipTab = BQ.tab;
		bqMsg("Copiado: os ajustes desta pagina. Troque a camada (ou a cadeia) e COLAR.");
		return;
	}
	if (t == "paste")
	{
		if (BQ.clipTab != BQ.tab) { bqMsg("COLAR: copie esta mesma pagina antes."); return; }
		for (p in BQ.pageParams) if (!isDefined(BQ_KEEP[p]) && isDefined(BQ.clip[layerName(p)])) bqSet(p, BQ.clip[layerName(p)]);
		bqAfterChange();
		return;
	}
	if (t == "find") { BqFind.set("visible", true); BqFind.grabFocus(); return; }
	if (t == "etier") { BQ.editTier = !BQ.editTier; return; }
	if (t == "tier") { bqMsg("Trocar o tier de um ajuste: em desenvolvimento (hoje vem do motor)."); return; }
	if (t == "dev") { BQ.dev = !BQ.dev; return; }
	if (t == "def") { if (bqHas(BQ.sel.p)) { bqSet(BQ.sel.p, bqRange(BQ.sel.p)[2]); bqAfterChange(); } return; }
	if (t == "save")
	{
		if (BQ.tab >= 2 && BQ.tab <= 4) { if (saveUserSound("syn")) bqMsg("Gravado como " + NAMES.syn[LAYER.syn] + "."); else bqMsg("Nao gravou: confira o disco."); }
		else if (BQ.tab == 1) { if (saveUserSound("org")) bqMsg("Gravado como " + NAMES.org[LAYER.org] + "."); else bqMsg("Nao gravou: confira o disco."); }
		else bqMsg("Gravar som: so no synth e no orgao. Para o resto, SALVAR NO PROGRAMA.");
		return;
	}
	if (t == "store")
	{
		// grava pelo caminho do Stage: fecha a Boutique e o EDITAR, e a tela pede o número
		bqClose();
		EditPanel.stopTimer();
		EditPanel.set("visible", false);
		editPage = "";
		storeStart("");
		return;
	}
	if (t == "undoall") { while (BQ.undo.length > 0) bqUndo(false); return; }
	if (t == "restore") { bqRestorePage(); return; }
	if (t == "palco") { BQ.palco = !BQ.palco; return; }
	if (t == "alg") { n = Math.round(bqGet("Wavetable")); bqSet("Wavetable", Math.floor(n / 8) * 8 + a); return; }
	if (t == "oprow") { BQ.op = BQ.op == a ? 0 : a; return; }
	if (t == "aba") { bqSet(a, bqGet(a) >= 4 ? 0 : 8); bqAfterChange(); return; }
	// lista de IRs: arrastar rola, soltar sem arrastar escolhe a linha
	if (t == "ir" || t == "irscroll") { BQ.drag = {on: true, p: "", u: "ir", f0: BQ.irTop, v0: 0, ir: t == "ir" ? a : -1, cad: b, andou: false}; return; }
	if (t == "pop")
	{
		if (a == "go3") { BQ.tab = 3; return; }
		BQ.pop = a;
		BQ.popTitle = b;
		return;
	}
	if (t == "popclose") { BQ.pop = ""; return; }
}
BqPanel.setMouseCallback(function(event)
{
	var x = event.x / BQS;
	var y = (event.y - BQOY) / BQS;
	var h = 0;
	var d = BQ.drag;
	var v = 0.0;
	var full = "";
	var z = Settings.getZoomLevel();
	// no HISE o duplo clique é um evento à parte, que chega depois dos dois cliques
	if (event.doubleClick)
	{
		h = bqHitAt(x, y);
		if (h == 0) return;
		if (h[4] == "grip") { bqJanela(KV_UI_W * BQG.zs, KV_UI_H * BQG.zs); BQG.jw = 0; }
		else if (h[4] == "k") { bqSelect(h[5], h[6]); bqSet(h[5], bqRange(h[5])[2]); bqAfterChange(); }
		else if (h[4] == "arv")
		{
			BQ.my = y;
			BQ.mdbl = true;
			bqClick(h, x);
			BQ.mdbl = false;
			if (BQ.drag.on) ardSolta(BQ.drag);
			BQ.drag = {on: false, p: "", u: "", f0: 0.0, v0: 0.0};
		}
		this.repaint();
		return;
	}
	if (event.clicked)
	{
		BQ.drag = {on: false, p: "", u: "", f0: 0.0, v0: 0.0};
		h = bqHitAt(x, y);
		BQ.my = y;
		// canto: arrastar guarda a distância do mouse ao canto (duplo clique volta ao tamanho do Stage)
		if (h != 0 && h[4] == "grip") BQ.drag = {on: true, p: "", u: "grip", f0: (BQG.iw - event.x) * z, v0: (BQG.ih - event.y) * z};
		else if (h != 0) bqClick(h, x);
		this.repaint();
		return;
	}
	if (event.drag && d.on)
	{
		if (d.u == "grip")
		{
			// a janela segue o mouse, na largura e na altura, e a tela se arruma de novo
			x = event.x * z + d.f0;
			y = event.y * z + d.v0;
			if (Math.abs(x - BQG.iw * z) + Math.abs(y - BQG.ih * z) >= 8) { bqJanela(x, y); this.repaint(); }
			return;
		}
		if (d.u == "ard") { ardDrag(d, x, y); this.repaint(); return; }
		if (d.u == "ir")
		{
			if (!d.andou && Math.abs(event.dragY) < 6) return;
			BQ.drag.andou = true;
			BQ.irTop = Math.range(Math.round(d.f0 - event.dragY / (34 * BQS)), 0, Math.max(0, IR_NAMES.length + 1 - BQG.irn));
			this.repaint();
			return;
		}
		v = bqFromFrac(d.p, d.u, d.f0 - event.dragY / ((event.shiftDown ? 800 : 200) * BQS));
		if (v != bqGet(d.p)) { kvSet(d.p, v); this.repaint(); }
		return;
	}
	if (event.mouseUp && d.on)
	{
		if (d.u == "ard") ardSolta(d);
		if (d.u == "ir" && !d.andou && d.ir >= 0)
		{
			bqSet(d.cad + "ReverbIR", d.ir);
			if (d.ir > 0) bqSet(d.cad + "ReverbOn", 1);
		}
		if (d.p != "" && bqGet(d.p) != d.v0)
		{
			full = layerName(d.p);
			bqUndoAdd([full, d.v0, bqGet(d.p)]);
			BQ.redo.clear();
			bqAfterChange();
		}
		BQ.drag = {on: false, p: "", u: "", f0: 0.0, v0: 0.0};
		this.repaint();
	}
});

// CPU, mensagens e o que mudou fora daqui (painel do Stage, MIDI): redesenha só quando muda
BqPanel.setTimerCallback(function()
{
	var s = 0.0;
	var j = 0;
	var c = Engine.getCpuUsage();
	for (j = 0; j < kvValues.length; j++) s += kvValues[j] * (1 + (j % 7));
	if (BQ.msgT > 0) { BQ.msgT = BQ.msgT - 1; if (BQ.msgT == 0) { BQ.msg = ""; s += 0.5; } }
	if (!BQ.palco && Math.abs(c - BQ.cpu) >= 1.0) { BQ.cpu = c; BqCpu.repaint(); }
	if (s != BQ.sum)
	{
		BQ.sum = s;
		this.repaint();
	}
});



// abre a Boutique na aba da página do EDITAR em que você está
const var BQ_FROM_EDIT = {"piano": 0, "acu": 0, "ep": 0, "clav": 0, "organ": 1, "synth": 2, "synthx": 2, "synthc": 2, "synthm": 3, "master": 6};
inline function bqOpen(tab)
{
	TL.close();
	BQ.tab = tab;
	BQ.pop = "";
	BQ.arp = false;
	BQ.undo.clear();
	BQ.redo.clear();
	BQ.abStore = [0, 0];
	BQ.ab = 0;
	if (IR_NAMES.length == 0) loadIrNames();
	if (WT_NAMES.length == 0) loadWtNames();
	if (IR_LISTS[0].items.length == 0) irLoad(0);
	if (IR_LISTS[2].items.length == 0) irLoad(2);
	// abre com a última janela escolhida nesta sessão (na primeira vez, a do Stage)
	BQG.zs = Settings.getZoomLevel();
	if (BQG.jw > 0) bqJanela(BQG.jw, BQG.jh);
	else bqTamanho(KV_UI_W, KV_UI_H);
	BqPanel.set("visible", true);
	BqPanel.repaint();
	BqPanel.startTimer(500);
	EditPanel.stopTimer(); // atrás da BOUTIQUE ele não aparece; ao voltar, o editOpen liga de novo
}
// o botão ABRIR BOUTIQUE é criado no KVEditarSynth.js, com o resto do rodapé do EDITAR
inline function onBqOpenBtn(component, value)
{
	if (value < 0.5) return;
	bqOpen(isDefined(BQ_FROM_EDIT[editPage]) ? BQ_FROM_EDIT[editPage] : 2);
}
BqOpenBtn.setControlCallback(onBqOpenBtn);

// ---------- ao vivo: luzes do STAGE e visores da BOUTIQUE ----------
// Só a tela aberta anima. O modo diz ao motor o que montar: 1 = luzes do STAGE; 10 a 13 = camada do synth;
// 14 = synth inteiro; 20 = piano; 30 = órgão; 40 = saída; 0 = nada (MODO PALCO).
const var VIVO_DT = 0.033;
const var VIVO_RB = VIVO.novo ? Synth.getDisplayBufferSource("HardcodedMasterFX1").getDisplayBuffer(0) : 0;
const var LUZ = {livre: [true, true, true, true, true, true, true, true], fila: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], pico: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], segura: [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]};
const var LUZ_ON = [["PianoOn", "PianoLayerAOn"], ["PianoOn", "PianoLayerBOn"], ["SynthOn", "SynthLayerAOn"], ["SynthOn", "SynthLayerBOn"],
	["SynthOn", "SynthLayerCOn"], ["SynthOn", "SynthLayerDOn"], ["OrganOn", "OrganLayerAOn"], ["OrganOn", "OrganLayerBOn"]];
// barrinha laranja: segura meio segundo e cai 6,5 luzes por segundo; com a camada desligada, 3 (bem devagar)
const var LUZ_SEGURA = 0.5;
const var LUZ_CAI = 6.5;
const var LUZ_CAI_OFF = 3.0;

inline function luzLigada(i) { return kvValues[KVP[LUZ_ON[i][0]] - KVP_OFFSET] > 0.5 && kvValues[KVP[LUZ_ON[i][1]] - KVP_OFFSET] > 0.5; }
// nível (1 = 0 dB) em 0..1, com 48 dB de alcance
inline function vivoDb(v) { return v < 0.004 ? 0.0 : Math.range(1 + 20 * Math.log(v) / Math.log(10) / 48, 0, 1); }

for (i = 0; i < 8; i++)
{
	LUZES[i].data.i = i;
	LUZES[i].setPaintRoutine(function(g)
	{
		var f = LUZ.fila[this.data.i];
		var p = LUZ.pico[this.data.i];
		var n = 0;
		var y = 0;
		for (n = 0; n < 11 && n < f; n++)
		{
			y = 3 + (10 - n) * 12;
			g.setColour(Colours.withAlpha(0xFF5DFF5D, 0.22 * Math.min(1, f - n)));
			g.fillRoundedRectangle([0, y - 2, 16, 12], 3);
			g.setColour(Colours.withAlpha(0xFF5DFF5D, Math.min(1, f - n)));
			g.fillRect([2, y, 12, 8]);
		}
		if (p > 0.05)
		{
			g.setColour(0xFFFF9A1F);
			g.fillRect([0.5, Math.max(0, 129.5 - p * 12), 15, 3]);
		}
	});
}
// a luz que tem uma janela por cima sai da tela: EDITAR, SETTINGS e BOUTIQUE. A ordem quem garante é o
// setZLevel das janelas (com a correção do HISE); isto também poupa o desenho do que ninguém vê.
const var LUZ_JANELAS = [BqPanel, EditPanel, SettingsPanel];
inline function luzesEsconde()
{
	local i = 0;
	local n = 0;
	local w = 0;
	local x = 0;
	local y = 0;
	local livre = true;
	for (i = 0; i < 8; i++)
	{
		livre = true;
		x = LUZ_POS[i][0] - 2;
		y = LUZ_POS[i][1] - 3;
		for (n = 0; n < 3; n++)
		{
			w = LUZ_JANELAS[n];
			if (w.get("visible") && x < w.get("x") + w.get("width") && x + 16 > w.get("x") && y < w.get("y") + w.get("height") && y + 136 > w.get("y")) livre = false;
		}
		if (livre != LUZ.livre[i])
		{
			LUZ.livre[i] = livre;
			LUZES[i].set("visible", livre);
		}
	}
}
inline function luzesPasso()
{
	local i = 0;
	local f = 0.0;
	local p = 0.0;
	for (i = 0; i < 8; i++)
	{
		f = VIVO.ok ? 11 * vivoDb(VIVO_Q[2 + i]) : 0.0;
		p = LUZ.pico[i];
		if (f >= p) { p = f; LUZ.segura[i] = LUZ_SEGURA; }
		else if (LUZ.segura[i] > 0) LUZ.segura[i] = LUZ.segura[i] - VIVO_DT;
		else p = Math.max(f, p - (luzLigada(i) ? LUZ_CAI : LUZ_CAI_OFF) * VIVO_DT);
		// parada não redesenha
		if (Math.abs(f - LUZ.fila[i]) > 0.02 || Math.abs(p - LUZ.pico[i]) > 0.001 || (f == 0 && LUZ.fila[i] > 0))
		{
			LUZ.fila[i] = f;
			LUZ.pico[i] = p;
			LUZES[i].repaint();
		}
	}
}

// ---- BOUTIQUE ----
inline function vivoModo()
{
	if (!BqPanel.get("visible")) return 1;
	if (BQ.palco) return 0;
	if (BQ.tab == 0) return 20;
	if (BQ.tab == 1) return 30;
	if (BQ.tab == 2 || BQ.tab == 3) return 10 + LAYER.syn;
	if (BQ.tab == 4) return 14;
	if (BQ.tab == 5) return BQ.fxChain < 2 ? 20 : (BQ.fxChain < 6 ? 8 + BQ.fxChain : (BQ.fxChain < 8 ? 30 : 40));
	return BQ.amSec == 0 ? 20 : (BQ.amSec == 1 ? 14 : (BQ.amSec == 2 ? 30 : 40));
}
// ponto que anda na curva do envelope: j = 0 volume, 1 filtro
inline function vivoPonto(g, x, y, w, h, j, a, d, s, r, sc, col)
{
	local E = VIVO.env[j];
	local v = VIVO_Q[16 + 2 * j];
	local tot = Math.max(0.05, a + d + 0.6 + r);
	local t = 0.0;
	local px = 0.0;
	local py = 0.0;
	if (E.e == 0) return;
	if (E.e == 1) t = a * v;
	else if (E.e == 2)
	{
		t = s > 0.98 || v <= s + 0.002 ? 1.0 : Math.range(-0.25 * Math.log((v - s) / (1 - s)), 0, 1);
		t = a + d * t + (t >= 0.95 ? E.t : 0);
	}
	else t = a + d + 0.6 + r * (E.v0 > 0.001 && v > 0.00001 ? Math.range(-0.25 * Math.log(v / E.v0), 0, 1) : 1);
	px = x + 10 + (w - 20) * Math.min(1, t / tot);
	py = y + 30 + (h - 40) * (1 - 0.92 * sc * Math.range(v, 0, 1));
	bqDisc(g, px - 9, py - 9, px + 9, py + 9, Colours.withAlpha(col, 0.3));
	bqDisc(g, px - 5, py - 5, px + 5, py + 5, col);
}
inline function vivoEnv(g, x, y, w, h)
{
	local a = Math.min(3, bqGet("Attack"));
	local d = Math.min(6, bqGet("Decay"));
	local s = bqGet("Sustain");
	local r = Math.min(4, bqGet("Release"));
	if (bqGet("FEnvOn") > 0.5) vivoPonto(g, x, y, w, h, 1, Math.min(3, bqGet("FEnvAttack")), Math.min(6, bqGet("FEnvDecay")), bqGet("FEnvSustain"), Math.min(4, bqGet("FEnvRelease")), 0.55, BQC.macro);
	else vivoPonto(g, x, y, w, h, 1, a, d, s, r, 0.55 * Math.max(0.05, bqGet("FilterEnv")), BQC.macro);
	vivoPonto(g, x, y, w, h, 0, a, d, s, r, 1.0, BQC.grn);
}
// o visor tem o que mostrar agora? Sem som fica o desenho calculado, que é da página
inline function vivoTem(tipo)
{
	if (!VIVO.ok) return false;
	if (tipo == "nivel") return true;
	if (tipo == "filtro") return VIVO_Q[14] > 0;
	if (tipo == "env" || tipo == "lfo") return VIVO.env[0].e > 0;
	return VIVO.som > 0;
}
inline function vivoPinta(g, d)
{
	local px = 0.0;
	local py = 0.0;
	VIVO.pinta = true;
	g.fillAll(BQC.bg);
	if (d.tipo == "onda")
	{
		bqVizBox(g, 0, 0, d.w, d.h, d.title);
		vivoOnda(g, 10, 30, d.w - 20, d.h - 40);
	}
	else if (d.tipo == "espectro")
	{
		bqVizBox(g, 0, 0, d.w, d.h, "ESPECTRO (ao vivo)");
		vivoEspectro(g, 0, 0, d.w, d.h, 0xFF46AA78, true);
	}
	else if (d.tipo == "filtro") bqVizFilter(g, 0, 0, d.w, d.h, d.title, VIVO_Q[14]);
	else if (d.tipo == "env")
	{
		bqVizEnv(g, 0, 0, d.w, d.h, d.title);
		vivoEnv(g, 0, 0, d.w, d.h);
	}
	else if (d.tipo == "lfo")
	{
		bqVizLfo(g, 0, 0, d.w, d.h, d.title);
		px = 10 + (d.w - 20) * VIVO_Q[19] * 0.5;
		py = 30 + (d.h - 40) * (0.5 - 0.4 * VIVO_Q[20] * Math.max(0.15, bqGet("LfoAmount")));
		bqDisc(g, px - 9, py - 9, px + 9, py + 9, Colours.withAlpha(BQC.yel, 0.3));
		bqDisc(g, px - 5, py - 5, px + 5, py + 5, BQC.yel);
	}
	else if (d.tipo == "eq")
	{
		bqVizEq(g, 0, 0, d.w, d.h, d.title, d.pre);
		vivoEspectro(g, 0, 0, d.w, d.h, 0x5046AA78, false);
	}
	else bqVizLive(g, 0, 0, d.w, d.h, d.title);
	VIVO.pinta = false;
}
const var VIVO_P = [];
for (i = 0; i < 4; i++)
{
	VIVO_P.push(Content.addPanel("BqVivo" + (i + 1), 0, 0));
	VIVO_P[i].set("parentComponent", "BqPanel");
	VIVO_P[i].set("saveInPreset", false);
	VIVO_P[i].set("enabled", false); // o clique passa para a BOUTIQUE
	VIVO_P[i].set("opaque", true);   // redesenha só ele, não a página que está atrás
	VIVO_P[i].set("visible", false);
	VIVO_P[i].data.pronto = false;
	VIVO_P[i].setPaintRoutine(function(g) { if (this.data.pronto) vivoPinta(g, this.data.d); });
}
// números que os desenhos usam, uma vez por quadro
inline function vivoConta()
{
	local i = 0;
	local m = 0.0;
	local e = 0;
	for (i = 0; i < 256; i += 2) m = Math.max(m, Math.abs(VIVO_Q[64 + i]));
	VIVO.som = m > 0.0005 && VIVO.ok ? 30 : Math.max(0, VIVO.som - 1);
	// o traço cresce com o volume, mas o som baixo também aparece
	if (m > 0.0005) VIVO.ganho = VIVO.ganho + 0.25 * (1 / Math.sqrt(Math.max(0.002, m)) - VIVO.ganho);
	for (i = 0; i < 4; i++)
	{
		m = VIVO.ok ? vivoDb(VIVO_Q[10 + i]) : 0.0;
		VIVO.nivel[i] = m;
		if (m >= VIVO.pico[i]) { VIVO.pico[i] = m; VIVO.segura[i] = LUZ_SEGURA; }
		else if (VIVO.segura[i] > 0) VIVO.segura[i] = VIVO.segura[i] - VIVO_DT;
		else VIVO.pico[i] = Math.max(m, VIVO.pico[i] - LUZ_CAI / 11 * VIVO_DT);
	}
	for (i = 0; i < 64; i++) VIVO.esp[i] = Math.max(VIVO_Q[320 + i], VIVO.esp[i] - 0.012);
	for (i = 0; i < 2; i++)
	{
		e = VIVO.ok ? Math.round(VIVO_Q[15 + 2 * i]) : 0;
		if (e != VIVO.env[i].e)
		{
			VIVO.env[i].e = e;
			VIVO.env[i].t = 0.0;
			VIVO.env[i].v0 = VIVO_Q[16 + 2 * i];
		}
		else if (e == 2) VIVO.env[i].t = Math.min(0.6, VIVO.env[i].t + VIVO_DT);
	}
}
// o visor que ficou de outra página (ou de outro lugar da mesma) não pode continuar por cima do desenho novo
inline function vivoArruma()
{
	local i = 0;
	local P = 0;
	local d = 0;
	for (i = 0; i < 4; i++)
	{
		P = VIVO_P[i];
		if (!P.get("visible")) continue;
		if (i >= VIVO.vis.length) { P.set("visible", false); continue; }
		d = VIVO.vis[i];
		if (P.data.d.tipo != d.tipo || P.data.d.title != d.title || P.data.d.x != d.x || P.data.d.y != d.y || P.data.d.w != d.w || P.data.d.h != d.h)
			P.set("visible", false);
	}
}
HOOK.visores = function() { vivoArruma(); };
inline function vivoPasso()
{
	local m = vivoModo();
	local i = 0;
	local d = 0;
	local P = 0;
	luzesEsconde();
	if (m != VIVO.modo)
	{
		VIVO.modo = m;
		KV.setAttribute(KVP_VISORES, m);
		if (m < 2) for (i = 0; i < 4; i++) VIVO_P[i].set("visible", false);
	}
	// se o HISE mudar o tamanho (ao trocar a placa de som, por exemplo), pede de novo em vez de dar erro
	if (VIVO_RB.getReadBuffer().length != 1024) { VIVO_RB.setRingBufferProperties({"BufferLength": 1024, "NumChannels": 1}); return; }
	VIVO_RB.copyReadBuffer(VIVO_Q);
	// quadro de outro modo ou que não anda mais (áudio parado): nada a mostrar
	VIVO.parado = VIVO_Q[22] == VIVO.conta ? VIVO.parado + 1 : 0;
	VIVO.conta = VIVO_Q[22];
	VIVO.ok = VIVO_Q[0] > 0.5 && Math.round(VIVO_Q[1]) == m && VIVO.parado < 10;
	if (m == 1) { luzesPasso(); return; }
	vivoConta();
	for (i = 0; i < 4; i++)
	{
		P = VIVO_P[i];
		if (m > 1 && i < VIVO.vis.length && vivoTem(VIVO.vis[i].tipo))
		{
			d = VIVO.vis[i];
			P.data.d = d;
			P.data.pronto = true;
			if (P.get("x") != Math.round(d.x * BQS) || P.get("y") != Math.round(d.y * BQS) || P.get("width") != Math.round(d.w * BQS) || P.get("height") != Math.round(d.h * BQS))
				P.setPosition(Math.round(d.x * BQS), Math.round(d.y * BQS), Math.round(d.w * BQS), Math.round(d.h * BQS));
			if (!P.get("visible")) P.set("visible", true);
			P.repaint();
		}
		else if (P.get("visible")) P.set("visible", false);
	}
}
const var VivoTimer = Engine.createTimerObject();
VivoTimer.setTimerCallback(function() { vivoPasso(); });
if (VIVO.novo)
{
	for (i = 0; i < 64; i++) VIVO.esp.push(0.0);
	VIVO_RB.setRingBufferProperties({"BufferLength": 1024, "NumChannels": 1});
	VivoTimer.startTimer(33);
}
