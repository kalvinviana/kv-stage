// KV Stage – EDITAR: IRs, efeitos do módulo e a montagem da página.
// Parte de um script só: a ordem está no Interface.js.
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
	"pianet": ["PIANET", "HOHNER"],
	"cauda": ["PIANO", "GRAND", "CAUDA", "STEINWAY", "BOSENDORFER", "TAMPO"],
	"armario": ["PIANO", "ARMARIO", "UPRIGHT", "TAMPO"],
	"rmi": ["RMI", "ELECTRA"],
	"cp30": ["CP30", "CP-30", "CP 30", "YAMAHA"],
	"ep30": ["EP30", "EP-30", "EP 30", "ROLAND"],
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
// página do EDITAR para o piano escolhido: 4 = Clavinet, 8 e 9 = cauda e armário calculados
inline function editPianoPage()
{
	local pm = Math.round(kvGet("PianoModel"));
	if (pm == 4) return "clav";
	if (pm == 8 || pm == 9) return "acu";
	return pm > 0 ? "ep" : "piano";
}
inline function editOpen(page)
{
	// a lista do visor também fica na frente de tudo: aberta, cobria o EDITAR
	if (isDefined(TL.close)) TL.close();
	editPage = page;
	editHideAll();
	if (page == "synth") synOpen();
	else editLayout(page);
	local hasAmp = isDefined(EDIT_AMP_SEC[page]);
	local syn = page == "synth" || page == "synthx" || page == "synthc" || page == "synthm";
	MasterBtn.set("visible", page != "master" && page != "synthx" && page != "synthc" && page != "synthm");
	BackBtn.set("visible", page == "master" || page == "synthx" || page == "synthc" || page == "synthm");
	PianoDirBtn.set("visible", page == "piano" || page == "acu" || page == "ep");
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
	if (page == "acu") EditPanel.data.title = Math.round(kvGet("PianoModel")) == 9 ? "PIANO DE ARMARIO" : "PIANO DE CAUDA";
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
