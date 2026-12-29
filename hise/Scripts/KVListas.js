// KV Stage – setas e listas das telas.
// Parte de um script só: a ordem está no Interface.js.
// ---------- o que cada seta faz ----------
// tela PROGRAM: banco (inclusive os bancos N da pasta NORD) e programa
inline function progSlots(b)
{
	if (b < 8 || fabBank(b) >= 0) return 10;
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
		if (fabBank(b) == 0) rows.push(tlRow(0, "FABRICA", "", "", 0, "", false));
		else if (b == 8) rows.push(tlRow(0, "PASTA NORD", "", "", 0, "", false));
		rows.push(tlRow(1, bankTitle(b), tlCount(progSlots(b)), "", ["bank", b], "", b == bank));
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
			else if (k.indexOf("K") == 0)
			{
				local fi = parseInt(k.substring(1, k.length)) - 1;
				b = 8 + nordBanks() + Math.floor(fi / 10);
				n = fi % 10;
			}
			else
			{
				b = BANKS.indexOf(k.substring(0, 1));
				n = parseInt(k.substring(1, k.length)) - 1;
			}
			if (b >= 0 && b < bankCount() && n >= 0 && n < progSlots(b)) rows.push(tlProgRow(b, n, bankTitle(b)));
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
	if (k == "bank") return bankTitle(key[1]);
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
				if (i >= 8 || progFile(i, n).isFile()) P.push(tlProgRow(i, n, bankTitle(i)));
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
TL.close = function() { tlClose(); }; // EDITAR, SETTINGS e BOUTIQUE fecham a lista ao abrir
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

