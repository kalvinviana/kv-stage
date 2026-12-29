// KV Stage – SETTINGS: áudio, MIDI, SEU TECLADO, OTIMIZAR O PC, janela e driver de áudio.
// Parte de um script só: a ordem está no Interface.js.
// ---------- SETTINGS: áudio, MIDI, biblioteca e o que aceitar do teclado ----------
// (tudo aqui funciona; as escolhas ficam em kvnord\settings.json e voltam ao abrir)
// ---------- SEU TECLADO (0.39.0): curva de força ----------
// Cada teclado manda a força de um jeito: com a mesma mão, um chega a 127 e outro para em 100. A curva
// acerta isso uma vez só, na entrada, antes de qualquer som (o Interface.js chama kvForcaNota em toda
// nota). Padrao = a força passa como veio, igual a antes. Não é parâmetro do motor nem vai nos
// programas: fica no settings.json, pelo nome (acrescentar ou mudar a ordem da tabela não troca a escolha).
// [marca, modelo, força que o teclado manda, força que o KV usa]. Origem: docs/curvas-de-forca.md
const var TECLADOS = [
	["Casio", "PX-330", [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 127], [0, 5, 11, 21, 32, 43, 53, 59, 64, 69, 75, 85, 96, 107, 116, 123, 127]],
	["Casio", "PX-130 / PX-200", [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120, 127], [0, 5, 11, 21, 32, 43, 53, 59, 64, 69, 75, 85, 96, 107, 116, 123, 127]],
	["Casio", "PX-150 / PX-350", [0, 3, 13, 22, 38, 57, 72, 90, 108, 124, 127], [0, 0, 23, 36, 55, 70, 83, 97, 112, 127, 127]],
	["Casio", "PX-750", [1, 25, 50, 77, 102, 120], [0, 20, 43, 71, 100, 127]],
	["Casio", "PX-S1000", [0, 13, 25, 38, 51, 64, 76, 89, 102, 114, 127], [0, 4, 13, 27, 45, 64, 82, 100, 114, 123, 127]],
	["Casio", "CDP-100", [10, 38, 65, 87, 112], [0, 25, 54, 85, 127]],
	["Casio", "CDP-130", [0, 1, 20, 34, 57, 86, 114, 127], [0, 0, 32, 61, 94, 113, 127, 127]],
	["Yamaha", "CP33", [0, 19, 34, 48, 79, 93, 108, 127], [0, 6, 18, 35, 92, 109, 121, 127]],
	["Yamaha", "CP88", [0, 1, 29, 51, 86, 113, 127], [0, 0, 32, 58, 98, 127, 127]],
	["Yamaha", "MOX8", [0, 12, 22, 41, 79, 90, 120], [0, 30, 44, 58, 77, 86, 127]],
	["Yamaha", "P-45", [0, 18, 108, 127], [0, 0, 127, 127]],
	["Yamaha", "P-80", [0, 10, 26, 42, 58, 74, 90, 106, 117, 127], [0, 0, 14, 33, 55, 79, 101, 118, 127, 127]],
	["Yamaha", "P-115", [0, 10, 28, 48, 74, 100, 127], [0, 5, 30, 70, 106, 127, 127]],
	["Yamaha", "P-255", [0, 13, 109], [1, 3, 127]],
	["Yamaha", "P-515", [0, 20, 39, 56, 64, 73, 93, 105, 116], [0, 18, 36, 54, 64, 74, 96, 110, 127]],
	["Yamaha", "DGX-670", [0, 1, 33, 59, 82, 99, 111, 127], [0, 0, 13, 32, 64, 96, 114, 127]],
	["Yamaha", "PSR-E343", [0, 4, 22, 31, 58, 118, 127], [0, 0, 32, 64, 96, 127, 127]],
	["Roland", "FP-7", [0, 112], [0, 127]],
	["Roland", "FP-10", [0, 1, 18, 32, 50, 108, 127], [0, 0, 30, 57, 84, 127, 127]],
	["Roland", "FP-90", [0, 7, 18, 34, 52, 73, 98, 127], [0, 8, 21, 38, 57, 78, 102, 127]],
	["Roland", "FP-90X", [0, 1, 23, 59, 90, 116, 127], [0, 0, 32, 64, 96, 126, 127]],
	["Roland", "RD-300GX", [0, 1, 9, 35, 64, 127], [0, 0, 40, 64, 96, 127]],
	["Roland", "RD-700GX", [0, 20, 57, 87, 127], [0, 15, 52, 84, 127]],
	["Roland", "RD-700NX", [0, 1, 24, 71, 87, 127], [0, 0, 32, 64, 96, 127]],
	["Roland", "Juno-DS88", [1, 15, 24, 32, 45, 63, 79, 90, 105, 127], [2, 4, 9, 27, 44, 75, 100, 119, 127, 127]],
	["Roland", "Juno Stage", [0, 19, 32, 40, 60, 77, 95, 112, 127], [0, 11, 22, 29, 47, 64, 85, 105, 127]],
	["Nord", "Electro 3", [0, 1, 29, 74, 93, 127], [0, 0, 32, 64, 96, 127]],
	["Nord", "Piano 2 HP", [0, 20, 35, 52, 73, 93, 112, 127], [0, 13, 24, 42, 74, 102, 119, 127]],
	["Korg", "D1", [0, 27, 41, 56, 69, 83, 89, 98, 127], [0, 14, 29, 44, 65, 94, 108, 121, 127]],
	["Korg", "Kronos", [0, 1, 15, 30, 51, 69, 87, 104, 119, 127], [0, 0, 11, 28, 55, 79, 102, 114, 125, 127]],
	["Korg", "SP-170", [0, 25, 41, 54, 69, 82, 98, 127], [6, 15, 35, 57, 94, 116, 123, 127]],
	["Korg", "SP-300", [0, 5, 15, 30, 48, 58, 71, 83, 95, 104, 114, 127], [0, 13, 29, 46, 64, 75, 84, 94, 109, 119, 122, 127]],
	["Kawai", "ES7", [0, 5, 26, 51, 83, 112, 127], [0, 0, 32, 64, 96, 124, 127]],
	["Kawai", "ES110", [7, 29, 53, 87, 99, 105, 127], [0, 20, 48, 97, 119, 127, 127]],
	["Kawai", "MP8", [0, 1, 18, 45, 80, 117, 127], [0, 0, 32, 64, 96, 127, 127]],
	["Kawai", "MP11", [0, 34, 68, 96, 127], [0, 32, 64, 96, 127]],
	["Kawai", "VPC1", [0, 21, 38, 59, 80, 100, 118, 127], [0, 14, 29, 48, 67, 90, 116, 127]],
	["Kurzweil", "PC3X", [3, 5, 15, 30, 49, 72, 98, 127], [0, 24, 44, 62, 79, 95, 111, 127]],
	["Studiologic", "Numa Piano X GT", [0, 7, 18, 34, 52, 73, 98, 127], [0, 8, 21, 38, 57, 78, 102, 127]],
	["Studiologic", "SL73 / SL88 Studio", [7, 17, 26, 34, 43, 50, 57, 65, 74, 83, 91, 101, 110, 120], [1, 5, 11, 19, 29, 39, 51, 64, 79, 93, 103, 113, 122, 127]],
	["Studiologic", "SL-880", [10, 37, 61, 97, 121], [0, 22, 50, 102, 127]],
	["Studiologic", "VMK-188 Plus", [0, 28, 50, 66, 80, 95, 110, 127], [0, 24, 50, 68, 87, 102, 116, 127]],
	["Arturia", "KeyLab 88 MkII", [0, 14, 27, 37, 52, 72, 98, 113, 127], [1, 8, 24, 41, 65, 85, 106, 118, 127]],
	["M-Audio", "Hammer 88", [0, 1, 22, 41, 62, 94, 127], [0, 0, 32, 64, 96, 127, 127]],
	["M-Audio", "Keystation 88 MK3", [0, 16, 32, 48, 61, 71, 83, 94, 109, 127], [0, 4, 11, 27, 54, 86, 116, 125, 127, 127]],
	["Akai", "MPK88", [0, 16, 48, 83, 127], [3, 29, 64, 96, 127]],
	["Alesis", "Q49", [0, 1, 43, 90, 110, 127], [0, 0, 32, 64, 96, 127]],
	["N. Instruments", "Kontrol S88 MK3", [0, 14, 27, 37, 52, 72, 98, 127], [0, 8, 24, 41, 65, 85, 106, 127]],
	["Outro", "Sai forte demais", [0, 32, 64, 96, 127], [0, 21, 52, 88, 127]],
	["Outro", "Sai fraco demais", [0, 32, 64, 96, 127], [0, 45, 76, 103, 127]]
];
const var TEC = {i: -1, modelos: []}; // i = linha da tabela (-1 = Padrao)
const var TEC_MARCAS = [];
for (i = 0; i < TECLADOS.length; i++)
	if (TEC_MARCAS.indexOf(TECLADOS[i][0]) < 0) TEC_MARCAS.push(TECLADOS[i][0]);
const var KV_FORCA = []; // força que chega -> força que toca, pronta para a nota não calcular nada
for (i = 0; i < 128; i++) KV_FORCA.push(i);
inline function kvForcaNota()
{
	Message.setVelocity(KV_FORCA[Message.getVelocity()]);
}
// a curva entre os pontos é reta; antes do primeiro e depois do último fica parada. Nunca dá 0: uma
// nota fraca continua soando
inline function forcaDaCurva(v, xs, ys)
{
	local u = xs.length - 1;
	local r = ys[u];
	local k = 0;
	if (v <= xs[0]) r = ys[0];
	else
		for (k = 1; k <= u; k++)
			if (v <= xs[k])
			{
				r = ys[k - 1] + (ys[k] - ys[k - 1]) * (v - xs[k - 1]) / (xs[k] - xs[k - 1]);
				break;
			}
	return Math.range(Math.round(r), 1, 127);
}
inline function tecladoUsar(linha)
{
	TEC.i = linha;
	local v = 0;
	for (v = 1; v < 128; v++) KV_FORCA[v] = linha < 0 ? v : forcaDaCurva(v, TECLADOS[linha][2], TECLADOS[linha][3]);
}
inline function tecladoNome()
{
	return TEC.i < 0 ? "" : TECLADOS[TEC.i][0] + " " + TECLADOS[TEC.i][1];
}
inline function tecladoLer(nome)
{
	local j = 0;
	local achou = -1;
	for (j = 0; j < TECLADOS.length; j++)
		if (TECLADOS[j][0] + " " + TECLADOS[j][1] == nome) achou = j;
	tecladoUsar(achou);
}

const var SETTINGS_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/settings.json");
inline function settingsSave()
{
	local o = {};
	for (k in SET_PARAMS) o[k] = kvGet(k);
	o.Teclado = tecladoNome();
	SETTINGS_FILE.writeObject(o);
}
// VOLUME DA SAIDA (0.31.0): reforço geral em dB, igual para todos os programas. No motor o padrão é
// 0 (o som de antes); no painel nasce em +6 e o que o usuário escolher fica no settings.json
const var SET_SAIDA_DB = [0, 3, 6, 9, 12];
const var SET_SAIDA_PADRAO = 6;
// REALISMO (0.32.0): no motor o padrão é 0 (o som de antes); no painel nasce CHEIO, igual para todos
// os programas
const var SET_REAL = [0, 0.5, 1];
const var SET_REAL_PADRAO = 1;
inline function settingsLoad()
{
	kvSet("OutputBoost", SET_SAIDA_PADRAO);
	kvSet("Realism", SET_REAL_PADRAO);
	if (!isDefined(SETTINGS_FILE) || !SETTINGS_FILE.isFile()) return;
	local o = SETTINGS_FILE.loadAsObject();
	if (!isDefined(o)) return;
	for (k in SET_PARAMS)
		if (isDefined(o[k])) kvSet(k, o[k]);
	if (isDefined(o.Teclado)) tecladoLer(o.Teclado);
}
settingsLoad();
// os ajustes da SETTINGS que também estão no EDITAR (MONO e GRAVE MONO do master) ficam no
// settings.json quando mudam por lá
inline function onEditKnobSet(component, value)
{
	onEditKnob(component, value);
	local i = EDIT_KNOBS.indexOf(component);
	if (editPage == "" || editPage == "synth" || i < 0 || i >= EDIT_PAGES[editPage].length) return;
	if (SET_PARAMS.indexOf(EDIT_PAGES[editPage][i][0]) >= 0) settingsSave();
}
for (k in EDIT_KNOBS) k.setControlCallback(onEditKnobSet);

// ---------- seletor em visor: texto, troca e a lista ----------
inline function edSelTexto(k, v)
{
	local i = AMP_KNOBS.indexOf(k);
	local n = Math.round(v);
	if (i >= 0) return AMP_FIELDS[i][0] == "RigPreType" ? AMP_PRE_NAMES[n] : (AMP_FIELDS[i][0] == "RigAmpType" ? AMP_CAB_NAMES[n] : AMP_MIC_NAMES[n]);
	i = EDIT_KNOBS.indexOf(k);
	if (editPage == "synth") return i < SYN_ED.items.length ? synFmt(SYN_IT[SYN_ED.items[i]], v) : "";
	return LISTS[ED_LISTA[EDIT_PAGES[editPage][i][0]]][n];
}
inline function edSelPoe(k, v)
{
	k.setValue(v);
	if (AMP_KNOBS.indexOf(k) >= 0) onAmpKnob(k, v);
	else onEditKnobSet(k, v);
	for (q in ED_SELS) if (q.get("visible")) q.repaint();
}
// a lista abre por cima da página: um clique escolhe, um clique fora fecha
const var EditLista = Content.addPanel("EditLista", 0, 0);
EditLista.set("parentComponent", "EditPanel");
EditLista.setPosition(0, 0, EDIT_W, EDIT_H);
EditLista.set("saveInPreset", false);
EditLista.set("allowCallbacks", "Clicks, Hover & Dragging");
EditLista.set("visible", false);
EditLista.setZLevel("AlwaysOnTop");
EditLista.data.sobre = -1;
EditLista.setPaintRoutine(function(g)
{
	var L = ED_LISTA_ABERTA;
	var n = 0;
	g.setColour(0x66000000);
	g.fillRoundedRectangle([0, 0, this.getWidth(), this.getHeight()], 10);
	var w = L.cols * L.cw + 12;
	var h = L.lin * 25 + 38;
	g.setColour(0xFF0B0B0B);
	g.fillRoundedRectangle([L.x, L.y, w, h], 6);
	g.setColour(0x80FFFFFF);
	g.drawRoundedRectangle([L.x, L.y, w, h], 6, 1);
	g.setFont("Arial Bold", 11);
	g.setColour(0xFFFF5A50);
	g.drawAlignedText(L.titulo, [L.x + 14, L.y + 8, w - 28, 16], "left");
	g.setFont("Source Code Pro", 12);
	for (n = 0; n < L.itens.length; n++)
	{
		var cx = L.x + 6 + Math.floor(n / L.lin) * L.cw;
		var cy = L.y + 30 + (n % L.lin) * 25;
		var atual = n == L.valor;
		if (atual || n == this.data.sobre)
		{
			g.setColour(atual ? 0xFFF2F2F2 : 0xFF333333);
			g.fillRoundedRectangle([cx, cy, L.cw - 2, 23], 3);
		}
		g.setColour(atual ? 0xFF111111 : 0xFFF2F2F2);
		g.drawFittedText(L.itens[n], [cx + 8, cy, L.cw - 18, 23], "left", 1, 0.7);
	}
});
inline function edListaFecha() { EditLista.set("visible", false); ED_LISTA_ABERTA.k = undefined; }
inline function edListaAbre(q)
{
	local L = ED_LISTA_ABERTA;
	local k = q.data.k;
	local a = k.get("min");
	local n = Math.round(k.get("max") - a) + 1;
	local maior = q.data.nome.length;
	local i = 0;
	L.k = k;
	L.titulo = q.data.nome;
	L.valor = Math.round(k.getValue() - a);
	L.itens = [];
	for (i = 0; i < n; i++)
	{
		local tx = edSelTexto(k, a + i);
		if (!isDefined(tx)) tx = "" + (a + i);
		L.itens.push(tx);
		if (tx.length > maior) maior = tx.length;
	}
	L.lin = n <= 12 ? n : Math.min(24, Math.max(8, Math.ceil(n / 4)));
	L.cols = Math.ceil(n / L.lin);
	L.cw = Math.range(maior * 8 + 22, 110, Math.floor(1120 / L.cols));
	L.cw = L.cols == 1 ? Math.max(L.cw, q.getWidth() - 12) : L.cw;
	L.x = Math.min(q.get("x"), EDIT_W - 16 - L.cols * L.cw - 12);
	L.y = q.get("y") + q.getHeight() + 4;
	if (L.y + L.lin * 25 + 38 > EDIT_H - 10) L.y = Math.max(10, EDIT_H - 10 - L.lin * 25 - 38);
	EditLista.data.sobre = -1;
	EditLista.set("visible", true);
	EditLista.repaint();
}
EditLista.setMouseCallback(function(event)
{
	var L = ED_LISTA_ABERTA;
	var c = Math.floor((event.x - L.x - 6) / L.cw);
	var r = Math.floor((event.y - L.y - 30) / 25);
	var n = c >= 0 && c < L.cols && r >= 0 && r < L.lin && c * L.lin + r < L.itens.length ? c * L.lin + r : -1;
	if (n != this.data.sobre) { this.data.sobre = n; this.repaint(); }
	if (!event.clicked) return;
	var alvo = L.k;
	edListaFecha();
	if (n >= 0 && isDefined(alvo)) edSelPoe(alvo, alvo.get("min") + n);
});
inline function onEditRestoreSet(component, value)
{
	onEditRestore(component, value);
	if (value >= 0.5 && editPage == "master") settingsSave();
}
EditRestore.setControlCallback(onEditRestoreSet);

// zoom do SETTINGS: só os valores que cabem nesta tela (ver "JANELA" no começo)
const var KV_ZOOMS_OK = [];
for (i = 0; i < KV_ZOOMS.length; i++)
	if (KV_ZOOMS[i] <= KV_ZOOM_MAX) KV_ZOOMS_OK.push(KV_ZOOMS[i]);
const var SetAudio = Content.addFloatingTile("SetAudio", 0, 0);
SetAudio.set("parentComponent", "SettingsPanel");
SetAudio.setPosition(20, 96, 440, 370);
SetAudio.set("ContentType", "CustomSettings");
const var SET_AUDIO_DADOS = {
	"Type": "CustomSettings", "FontSize": 15,
	"ColourData": {"textColour": "0xFFFFFFFF", "bgColour": "0x00000000", "itemColour1": "0xFFD52B2B"},
	"Driver": true, "Device": true, "Output": true, "BufferSize": true, "SampleRate": true,
	"ScaleFactor": true, "GlobalBPM": false, "StreamingMode": false, "GraphicRendering": false,
	"SustainCC": false, "VoiceAmountMultiplier": false, "ClearMidiCC": false, "SampleLocation": false,
	"DebugMode": false, "UseOpenGL": false,
	"ScaleFactorList": KV_ZOOMS_OK
};
SetAudio.setContentData(SET_AUDIO_DADOS);
const var SetMidi = Content.addFloatingTile("SetMidi", 0, 0);
SetMidi.set("parentComponent", "SettingsPanel");
SetMidi.setPosition(500, 96, 260, 250);
SetMidi.set("ContentType", "MidiSources");
SetMidi.setContentData({"Type": "MidiSources", "FontSize": 15,
	"ColourData": {"textColour": "0xFFFFFFFF", "bgColour": "0x00000000", "itemColour1": "0xFFD52B2B"}});

inline function setButton(id, text, x, y, w, toggle)
{
	local b = Content.addButton(id, 0, 0);
	b.setLocalLookAndFeel(BOTAO_SET_LAF);
	b.set("parentComponent", "SettingsPanel");
	b.setPosition(x, y, w, 32);
	b.set("text", text);
	b.set("saveInPreset", false);
	b.set("isMomentary", !toggle);
	return b;
}
// MIDI por seção
const var SetMulti = setButton("SetMulti", "MIDI POR SECAO", 500, 356, 260, true);
const var SET_CH = [];
for (i = 0; i < 3; i++)
{
	var c = Content.addComboBox("SetCh" + i, 0, 0);
	c.set("parentComponent", "SettingsPanel");
	c.setPosition(590, 428 + i * 36, 170, 28);
	c.set("items", "Canal 1\nCanal 2\nCanal 3\nCanal 4\nCanal 5\nCanal 6\nCanal 7\nCanal 8\nCanal 9\nCanal 10\nCanal 11\nCanal 12\nCanal 13\nCanal 14\nCanal 15\nCanal 16");
	c.set("saveInPreset", false);
	SET_CH.push(c);
}
// biblioteca
const var SetFolder = setButton("SetFolder", "ESCOLHER PASTA NORD", 790, 230, 290, false);
const var SetBackup = setButton("SetBackup", "LER SO UM BACKUP / PACOTE", 790, 272, 290, false);
const var SetScan = setButton("SetScan", "LER A PASTA DE NOVO", 790, 314, 290, false);
const var ProgPrev = setButton("ProgPrev", "<", 790, 436, 56, false);
const var ProgNext = setButton("ProgNext", ">", 852, 436, 56, false);
const var ProgMake = setButton("ProgMake", "CRIAR PROGRAMA", 914, 436, 166, false);
const var ProgAll = setButton("ProgAll", "IMPORTAR TUDO (BANCOS N)", 790, 538, 290, false);
// aceitar do teclado
const var SET_ACCEPT = [
	setButton("SetSus", "PEDAL SUSTAIN", 30, 626, 146, true),
	setButton("SetPbMod", "PITCH BEND / MOD", 186, 626, 164, true),
	setButton("SetAt", "AFTERTOUCH", 360, 626, 120, true),
	setButton("SetExpr", "PEDAL EXPRESSAO", 490, 626, 160, true)
];
const var SET_ACCEPT_P = ["AcceptSustain", "AcceptPbMod", "AcceptAftertouch", "AcceptExpression"];
const var SetClose = setButton("SetClose", "FECHAR", 810, 984, 240, false);
// microfone do VOCODER: que entrada e quanto ganho
inline function setCombo(id, items, x, y, w)
{
	local c = Content.addComboBox(id, 0, 0);
	c.set("parentComponent", "SettingsPanel");
	c.setPosition(x, y, w, 28);
	c.set("items", items);
	c.set("saveInPreset", false);
	return c;
}
const var SetMicIn = setCombo("SetMicIn", "Entradas 1 + 2\nSo a entrada 1\nSo a entrada 2", 30, 504, 200);
const var SetMicGain = setCombo("SetMicGain", "Ganho 0 dB\nGanho +6 dB\nGanho +12 dB\nGanho +18 dB\nGanho +24 dB", 250, 504, 200);
inline function onSetMic(component, value)
{
	if (component == SetMicIn) kvSet("VocMicInput", value - 1);
	else kvSet("VocMicGain", (value - 1) * 6);
	settingsSave();
}
SetMicIn.setControlCallback(onSetMic);
SetMicGain.setControlCallback(onSetMic);

const var SetSaida = setCombo("SetSaida", "0 dB (como antes)\n+3 dB\n+6 dB (padrao)\n+9 dB\n+12 dB", 30, 700, 200);
inline function onSetSaida(component, value)
{
	kvSet("OutputBoost", SET_SAIDA_DB[Math.range(Math.round(value) - 1, 0, 4)]);
	settingsSave();
}
SetSaida.setControlCallback(onSetSaida);

const var SetReal = setCombo("SetReal", "Desligado (som antigo)\nMedio\nCheio (padrao)", 450, 700, 200);
inline function onSetReal(component, value)
{
	kvSet("Realism", SET_REAL[Math.range(Math.round(value) - 1, 0, 2)]);
	settingsSave();
}
SetReal.setControlCallback(onSetReal);

// SEU TECLADO: a marca e, ao lado, os modelos dela. Escolher a marca já usa o primeiro modelo
const var SetTecMarca = setCombo("SetTecMarca", "Padrao\n" + TEC_MARCAS.join("\n"), 690, 628, 150);
const var SetTecModelo = setCombo("SetTecModelo", "-", 850, 628, 230);
inline function tecladoMostra()
{
	local m = TEC.i < 0 ? -1 : TEC_MARCAS.indexOf(TECLADOS[TEC.i][0]);
	local nomes = [];
	local j = 0;
	TEC.modelos = [];
	for (j = 0; j < TECLADOS.length; j++)
		if (m >= 0 && TECLADOS[j][0] == TEC_MARCAS[m])
		{
			TEC.modelos.push(j);
			nomes.push(TECLADOS[j][1]);
		}
	SetTecMarca.setValue(m + 2);
	SetTecModelo.set("items", m < 0 ? "-" : nomes.join("\n"));
	SetTecModelo.set("enabled", m >= 0);
	SetTecModelo.setValue(m < 0 ? 1 : TEC.modelos.indexOf(TEC.i) + 1);
	SettingsPanel.repaint();
}
inline function onSetTecMarca(component, value)
{
	local m = Math.round(value) - 2;
	local j = 0;
	local primeiro = -1;
	for (j = TECLADOS.length - 1; j >= 0; j--)
		if (m >= 0 && TECLADOS[j][0] == TEC_MARCAS[m]) primeiro = j;
	tecladoUsar(primeiro);
	tecladoMostra();
	settingsSave();
}
SetTecMarca.setControlCallback(onSetTecMarca);
inline function onSetTecModelo(component, value)
{
	if (TEC.i < 0) return;
	tecladoUsar(TEC.modelos[Math.range(Math.round(value) - 1, 0, TEC.modelos.length - 1)]);
	settingsSave();
	SettingsPanel.repaint();
}
SetTecModelo.setControlCallback(onSetTecModelo);

inline function settingsShow()
{
	TL.close();
	tecladoMostra();
	SetSaida.setValue(Math.range(Math.round(kvGet("OutputBoost") / 3), 0, 4) + 1);
	SetReal.setValue(Math.range(Math.round(kvGet("Realism") * 2), 0, 2) + 1);
	SetMulti.setValue(kvGet("MidiMulti"));
	for (i = 0; i < 3; i++)
	{
		SET_CH[i].setValue(kvGet(["MidiChPiano", "MidiChSynth", "MidiChOrgan"][i]));
		SET_CH[i].set("enabled", kvGet("MidiMulti") >= 0.5);
	}
	for (i = 0; i < 4; i++) SET_ACCEPT[i].setValue(kvGet(SET_ACCEPT_P[i]));
	SetMicIn.setValue(Math.round(kvGet("VocMicInput")) + 1);
	SetMicGain.setValue(Math.round(kvGet("VocMicGain") / 6) + 1);
	versaoLer();
	SettingsPanel.set("visible", true);
	SettingsPanel.repaint();
}
inline function onSetMulti(component, value)
{
	kvSet("MidiMulti", value);
	for (c in SET_CH) c.set("enabled", value >= 0.5);
	settingsSave();
}
SetMulti.setControlCallback(onSetMulti);
inline function onSetCh(component, value)
{
	local i = SET_CH.indexOf(component);
	kvSet(["MidiChPiano", "MidiChSynth", "MidiChOrgan"][i], value);
	settingsSave();
}
for (c in SET_CH) c.setControlCallback(onSetCh);
inline function onSetAccept(component, value)
{
	kvSet(SET_ACCEPT_P[SET_ACCEPT.indexOf(component)], value);
	settingsSave();
}
for (b in SET_ACCEPT) b.setControlCallback(onSetAccept);
inline function onSetFolder(component, value)
{
	if (value < 0.5) return;
	choosePianoFolder();
}
SetFolder.setControlCallback(onSetFolder);
inline function onSetScan(component, value)
{
	if (value < 0.5) return;
	rescanPianos();
	SettingsPanel.repaint();
}
SetScan.setControlCallback(onSetScan);
inline function onSetBackup(component, value)
{
	if (value < 0.5) return;
	chooseNordBackup();
}
SetBackup.setControlCallback(onSetBackup);
inline function onProgBrowse(component, value)
{
	if (value < 0.5 || CAT.programas.length == 0) return;
	local n = CAT.programas.length;
	NPROG.i = (NPROG.i % n + (component == ProgNext ? 1 : n - 1)) % n;
	SettingsPanel.repaint();
}
ProgPrev.setControlCallback(onProgBrowse);
ProgNext.setControlCallback(onProgBrowse);
inline function onProgMake(component, value)
{
	if (value < 0.5 || CAT.programas.length == 0) return;
	applyNordProgram(CAT.programas[NPROG.i % CAT.programas.length], true);
	SettingsPanel.set("visible", false);
}
ProgMake.setControlCallback(onProgMake);
HOOK.catalog = function() { SettingsPanel.repaint(); };
// IMPORTAR TUDO: cada programa Nord da pasta (e dos backups) vira um programa do KV nos bancos
// N1, N2... Um por vez: monta o som nos painéis sem abrir arquivos no motor e grava o preset.
const var ImportTimer = Engine.createTimerObject();
ImportTimer.setTimerCallback(function()
{
	var ni = NORD_IMPORT.i;
	if (ni >= CAT.programas.length)
	{
		this.stopTimer();
		NORD_IMPORT.on = false;
		var lista = [];
		for (p in CAT.programas) lista.push({nome: p.nome, origem: p.origem});
		NORD_PROGS_FILE.writeObject({lista: lista});
		loadNordProgs();
		// abre o primeiro importado (agora sim o motor abre piano e amostras)
		bank = 8;
		program = 0;
		if (progFile(8, 0).isFile()) Engine.loadUserPreset(progFile(8, 0));
		if (NORD_IMPORT.falhas > 0) showProgram(fmtNum(NORD_IMPORT.falhas, 0) + " de " + fmtNum(lista.length, 0) + " programas NAO foram gravados: confira o disco");
		else showProgram(fmtNum(lista.length, 0) + " programas Nord importados (bancos N1-N" + fmtNum(bankCount() - 8, 0) + ")");
		SettingsPanel.repaint();
		return;
	}
	applyNordProgram(CAT.programas[ni], false);
	if (!presetGrava(progFile(8 + Math.floor(ni / 10), ni % 10))) NORD_IMPORT.falhas += 1;
	NORD_IMPORT.i = ni + 1;
	kvTela("Screen_1_L6", "Importando " + fmtNum(ni + 1, 0) + " / " + fmtNum(CAT.programas.length, 0));
});
inline function onProgAll(component, value)
{
	if (value < 0.5 || CAT.programas.length == 0 || NORD_IMPORT.on) return;
	NORD_IMPORT.on = true;
	NORD_IMPORT.i = 0;
	NORD_IMPORT.falhas = 0;
	SettingsPanel.set("visible", false);
	ImportTimer.startTimer(60);
}
ProgAll.setControlCallback(onProgAll);
inline function onSetClose(component, value)
{
	if (value < 0.5) return;
	SettingsPanel.set("visible", false);
}
SetClose.setControlCallback(onSetClose);
inline function onSettingsBtn(component, value)
{
	if (value < 0.5) return;
	if (SettingsPanel.get("visible")) SettingsPanel.set("visible", false);
	else settingsShow();
}
// ---------- OTIMIZAR O PC (0.37.0) ----------
// O build/Analisar-PC.ps1 roda escondido, vê o que pesa no PC e grava pc-analise.json; com -Otimizar ele
// antes deixa o Windows pronto para tocar (plano de energia, USB, prioridade, tarefas em pausa), e tudo
// volta sozinho quando o KV fecha. O que fazer ao abrir fica em abertura.json; sem ele, vale os dois.
const var PCO_SCRIPT = FileSystem.fromAbsolutePath(KV_ROOT + "/kv-stage/build/Analisar-PC.ps1");
const var PCO_ARQ = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/pc-analise.json");
const var ABRE_ARQ = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/abertura.json");
const var ABRE = {tela: 1, otimizar: 1};
const var PCO_ESPERA = 180; // batidas de 0,5 s até desistir
inline function abreLer()
{
	if (!ABRE_ARQ.isFile()) return;
	local o = ABRE_ARQ.loadAsObject();
	if (!isDefined(o)) return;
	if (isDefined(o.tela)) ABRE.tela = o.tela;
	if (isDefined(o.otimizar)) ABRE.otimizar = o.otimizar;
}
abreLer();
const var PcoTask = Engine.createBackgroundTask("KVAnalisarPC");
const var PcoTimer = Engine.createTimerObject();
// a resposta vem pelo arquivo; o que o programa escreve na tela não interessa
const var PCO_SAIDA = function(tarefa, acabou, texto) {};
inline function pcoFim(resumo)
{
	PCO.fase = 0;
	PCO.resumo = resumo;
	SettingsPanel.repaint();
}
inline function pcoRodar(otimiza)
{
	if (PCO.fase > 0) return;
	if (!PCO_SCRIPT.isFile())
	{
		pcoFim("falta a pasta kv-stage em " + KV_ROOT + ": rode o comando de atualizar");
		return;
	}
	if (PCO_ARQ.isFile()) PCO_ARQ.deleteFileOrDirectory();
	PCO.fase = otimiza ? 2 : 1;
	PCO.espera = PCO_ESPERA;
	local args = ["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", PCO_SCRIPT.toString(0), "-Raiz", KV_ROOT];
	if (otimiza) args.push("-Otimizar");
	PcoTask.runProcess("powershell.exe", args, PCO_SAIDA);
	PcoTimer.startTimer(500);
	SettingsPanel.repaint();
}
PcoTimer.setTimerCallback(function()
{
	PCO.espera -= 1;
	if (PCO_ARQ.isFile())
	{
		this.stopTimer();
		var o = PCO_ARQ.loadAsObject();
		if (isDefined(o) && isDefined(o.itens))
		{
			PCO.itens = o.itens;
			PCO.hora = o.hora;
			pcoFim(o.resumo);
		}
		else pcoFim("nao consegui ler a analise: aperte VER DE NOVO");
	}
	else if (PCO.espera <= 0)
	{
		this.stopTimer();
		pcoFim("o Windows nao respondeu: aperte VER DE NOVO");
	}
});
const var SetPcoOtim = setButton("SetPcoOtim", "OTIMIZAR AGORA", 30, 936, 240, false);
const var SetPcoVer = setButton("SetPcoVer", "VER DE NOVO", 290, 936, 240, false);
const var SetPcoAuto = setButton("SetPcoAuto", "OTIMIZAR AO ABRIR", 550, 936, 240, true);
const var SetPcoTela = setButton("SetPcoTela", "ABRIR NESTA TELA", 810, 936, 240, true);
SetPcoAuto.setValue(ABRE.otimizar);
SetPcoTela.setValue(ABRE.tela);
inline function onPcoRodar(component, value)
{
	if (value < 0.5) return;
	pcoRodar(component == SetPcoOtim);
}
SetPcoOtim.setControlCallback(onPcoRodar);
SetPcoVer.setControlCallback(onPcoRodar);
inline function onPcoAbre(component, value)
{
	ABRE.otimizar = SetPcoAuto.getValue();
	ABRE.tela = SetPcoTela.getValue();
	ABRE_ARQ.writeObject(ABRE);
}
SetPcoAuto.setControlCallback(onPcoAbre);
SetPcoTela.setControlCallback(onPcoAbre);

Content.getComponent("Btn_SETTINGS_1").set("isMomentary", true);
Content.getComponent("Btn_SETTINGS_1").setControlCallback(onSettingsBtn);

// ---------- JANELA: canto de arrastar ----------
// O standalone do HISE não deixa puxar a borda da janela. Este canto (embaixo à direita, criado
// por último para ficar por cima de tudo) faz o mesmo: arrastar muda o zoom, a janela acompanha
// e a proporção da interface fica sempre a mesma. Vai de 50% até o maior tamanho que cabe na tela.
// Duplo clique volta a 100% (ou ao maior da lista que caiba). O HISE guarda o zoom para a
// próxima vez que o programa abrir.
const var KV_GRIP = 26;
const var JanelaCanto = Content.addPanel("JanelaCanto", KV_UI_W - KV_GRIP, KV_UI_H - KV_GRIP);
JanelaCanto.setPosition(KV_UI_W - KV_GRIP, KV_UI_H - KV_GRIP, KV_GRIP, KV_GRIP);
JanelaCanto.set("allowCallbacks", "Clicks, Hover & Dragging");
JanelaCanto.set("saveInPreset", false);
JanelaCanto.set("tooltip", "Arraste para mudar o tamanho da janela (duplo clique: 100%)");
JanelaCanto.setMouseCursor("BottomRightCornerResizeCursor", Colours.white, [0, 0]);
JanelaCanto.data.ox = 0;
JanelaCanto.data.oy = 0;
JanelaCanto.data.hover = false;
JanelaCanto.setPaintRoutine(function(g)
{
	var w = this.getWidth();
	g.setColour(this.data.hover ? 0xEEFFFFFF : 0x99FFFFFF);
	// três riscos na diagonal, como o canto de redimensionar das janelas
	g.drawLine(w - 3, w - 7, w - 7, w - 3, 2.0);
	g.drawLine(w - 3, w - 13, w - 13, w - 3, 2.0);
	g.drawLine(w - 3, w - 19, w - 19, w - 3, 2.0);
});
// zoom que deixa o canto da interface embaixo do mouse; ax/ay em pontos da interface
inline function kvZoomDoMouse(ax, ay)
{
	local z = Settings.getZoomLevel();
	local zx = (ax + JanelaCanto.data.ox) * z / KV_UI_W;
	local zy = (ay + JanelaCanto.data.oy) * z / KV_UI_H;
	local nz = Math.abs(zx - z) > Math.abs(zy - z) ? zx : zy;
	nz = Math.round(nz * 32) / 32; // passos de 1/32 (cerca de 48 pontos de largura)
	return Math.max(KV_ZOOMS[0], Math.min(KV_ZOOM_FIT, nz));
}
inline function kvZoomPadrao()
{
	return KV_ZOOM_FIT >= 1.0 ? 1.0 : KV_ZOOM_MAX;
}
JanelaCanto.setMouseCallback(function(event)
{
	var px = KV_UI_W - KV_GRIP;
	var py = KV_UI_H - KV_GRIP;
	if (event.doubleClick)
	{
		Settings.setZoomLevel(kvZoomPadrao());
		return;
	}
	if (event.clicked)
	{
		// distância do mouse até o canto, para a janela não pular no primeiro movimento
		this.data.ox = KV_UI_W - (px + event.x);
		this.data.oy = KV_UI_H - (py + event.y);
		return;
	}
	if (isDefined(event.hover) && event.hover != this.data.hover && !event.drag)
	{
		this.data.hover = event.hover;
		this.repaint();
	}
	if (event.drag)
	{
		var nz = kvZoomDoMouse(px + event.x, py + event.y);
		if (Math.abs(nz - Settings.getZoomLevel()) > 0.001) Settings.setZoomLevel(nz);
	}
});

// ---------- AUDIO: driver ocupado (0.18.2, refeito na 0.32.3) ----------
// O driver ASIO da UR22 não abre quando outro programa (o navegador, por exemplo) usa a placa.
// O KV toca assim mesmo, pelo "Windows Audio", que divide a placa com os outros programas:
//  - na abertura quem troca é o próprio programa (build/Corrigir-HISE.ps1), antes de a tela abrir;
//  - aqui, a cada 1,5 s, o KV confere se o áudio está aberto e andando. Se fechou ou parou, tenta o
//    ASIO e, se não der, passa para o Windows Audio na mesma hora. Sem nenhuma saída, tenta de novo
//    a cada 9 s, até a placa voltar.
// Na próxima abertura ele tenta o ASIO primeiro. SETTINGS > TENTAR ASIO volta sem fechar o programa.
// Quem escolhe o Windows Audio no SETTINGS por conta própria não é mudado.
// Atenção: com o driver fechado o HISE devolve "" no tipo e -1 na taxa, nunca "ASIO". Por isso o
// driver que o usuário quer fica guardado em AUDIO_G.quer.
const var AudioTimer = Engine.createTimerObject();
const var AUDIO_PARADO = 4;   // batidas de 1,5 s com o driver aberto e a rotina de áudio parada
const var AUDIO_ESPERA = 6;   // batidas entre as tentativas quando nada abre
// o driver guardado pelo HISE na última vez, ou "" (primeira abertura)
inline function audioSalvo()
{
	local f = FileSystem.getFolder(FileSystem.AppData).getChildFile("DeviceSettings.xml");
	if (!f.isFile()) return "";
	// o split do HISE só separa por um caractere: por isso indexOf e substring
	local t = f.loadAsString();
	local p = t.indexOf("deviceType=\"");
	if (p == -1) return "";
	t = t.substring(p + 12, t.length);
	return t.substring(0, t.indexOf("\""));
}
AUDIO_G.salvo = audioSalvo();
AUDIO_G.quer = AUDIO_FLAG.isFile() ? "ASIO" : AUDIO_G.salvo;
inline function audioPreferida(nome)
{
	local n = nome.toLowerCase();
	local b = 0;
	for (b = 0; b < AUDIO_CHAVES.length; b++)
		if (n.indexOf(AUDIO_CHAVES[b]) != -1) return true;
	return false;
}
// abre a UR22 (ou outra placa Steinberg/Yamaha) do driver atual; sem ela, as outras saídas dele
inline function audioEscolherPlaca()
{
	local nomes = Settings.getAvailableDeviceNames();
	local a = 0;
	for (a = 0; a < nomes.length; a++)
	{
		if (audioPreferida(nomes[a]))
		{
			if (Settings.getCurrentAudioDevice() != nomes[a]) Settings.setAudioDevice(nomes[a]);
			if (audioAberto()) return;
		}
	}
	for (a = 0; a < nomes.length; a++)
	{
		if (audioAberto()) return;
		Settings.setAudioDevice(nomes[a]);
	}
}
// "curto" vai para a tela do KV STAGE, onde cabe pouco texto; o aviso inteiro fica no SETTINGS
inline function audioAviso(msg, curto)
{
	if (msg == AUDIO_G.aviso) return;
	AUDIO_G.aviso = msg;
	if (msg != "") kvTela("Screen_1_L6", curto);
	SettingsPanel.repaint();
}
// refaz as listas do SETTINGS > AUDIO, que o HISE só lê quando o bloco é criado
inline function audioMenus()
{
	SetAudio.setContentData(SET_AUDIO_DADOS);
}
inline function audioAbrir(tipo)
{
	if (Settings.getAvailableDeviceTypes().indexOf(tipo) == -1) return false;
	Settings.setAudioDeviceType(tipo);
	audioEscolherPlaca();
	return audioAberto() && Settings.getCurrentAudioDeviceType() == tipo;
}
inline function audioAsioAberto()
{
	if (AUDIO_FLAG.isFile()) AUDIO_FLAG.deleteFileOrDirectory();
	AUDIO_G.fase = 3;
	AUDIO_G.quer = "ASIO";
}
inline function audioReserva()
{
	AUDIO_G.fase = 2;
	if (AUDIO_G.quer == "ASIO")
	{
		AUDIO_FLAG.writeString("ASIO nao abriu; o KV passou para " + Settings.getCurrentAudioDeviceType() + ". Na proxima abertura ele tenta o ASIO primeiro.");
		audioAviso("ASIO ocupado: tocando pelo " + Settings.getCurrentAudioDeviceType() + ". SETTINGS > TENTAR ASIO", "ASIO ocupado: " + Settings.getCurrentAudioDeviceType());
	}
	else audioAviso("Audio de volta pelo " + Settings.getCurrentAudioDeviceType(), "Audio de volta");
}
// passa para o driver do Windows; "evita" é o que acabou de parar
inline function audioIrWindows(evita)
{
	local ok = evita != "Windows Audio" && audioAbrir("Windows Audio");
	if (!ok) ok = audioAbrir("DirectSound");
	if (!ok) return false;
	if (Settings.getAvailableSampleRates().indexOf("48000") != -1 && Settings.getCurrentSampleRate() != 48000) Settings.setSampleRate(48000);
	if (Settings.getAvailableBufferSizes().indexOf(480) != -1 && Settings.getCurrentBufferSize() != 480) Settings.setBufferSize(480);
	return audioAberto();
}
// o áudio fechou ou parou: abre o que der, na ordem ASIO, Windows Audio, DirectSound
inline function audioRecuperar(parou)
{
	AUDIO_G.uptime = -1.0;
	AUDIO_G.parado = 0;
	AUDIO_G.espera = AUDIO_ESPERA;
	if (AUDIO_G.quer != "" && AUDIO_G.quer != parou && audioAbrir(AUDIO_G.quer))
	{
		if (AUDIO_G.quer == "ASIO") audioAsioAberto();
		audioAviso("", "");
	}
	else if (audioIrWindows(parou)) audioReserva();
	else audioAviso("Sem audio: nenhuma saida abriu. Confira a UR22", "SEM AUDIO: veja a UR22");
	audioMenus();
}
// true quando o driver diz que está aberto mas a rotina de áudio não roda há 6 s
inline function audioParado()
{
	local t = Engine.getUptime();
	AUDIO_G.parado = t == AUDIO_G.uptime ? AUDIO_G.parado + 1 : 0;
	AUDIO_G.uptime = t;
	return AUDIO_G.parado >= AUDIO_PARADO;
}
AudioTimer.setTimerCallback(function()
{
	var tipo = Settings.getCurrentAudioDeviceType();
	if (AUDIO_G.espera > 0) AUDIO_G.espera--;
	if (!audioAberto())
	{
		if (AUDIO_G.espera == 0) audioRecuperar("");
		return;
	}
	if (audioParado())
	{
		if (AUDIO_G.espera == 0) audioRecuperar(tipo);
		return;
	}
	if (tipo == "ASIO")
	{
		audioAsioAberto();
		audioAviso("", "");
		return;
	}
	if (AUDIO_G.fase == 0 && AUDIO_G.quer == "ASIO")
	{
		// o ASIO guardado falhou agora na abertura, ou a vez anterior terminou na reserva
		if (AUDIO_G.salvo != "ASIO" && audioAbrir("ASIO")) audioAsioAberto();
		else if (audioAberto() || audioIrWindows("")) audioReserva();
		else AUDIO_G.fase = 2;
		audioMenus();
		return;
	}
	if (AUDIO_G.fase != 2)
	{
		AUDIO_G.fase = 3;
		AUDIO_G.quer = tipo;
		audioAviso("", "");
	}
});
// SETTINGS: estado do áudio e o botão para voltar ao ASIO
const var SetAsio = setButton("SetAsio", "TENTAR ASIO", 330, 60, 130, false);
inline function onSetAsio(component, value)
{
	if (value < 0.5) return;
	AUDIO_G.quer = "ASIO";
	audioAviso("Tentando o ASIO...", "Tentando o ASIO...");
	audioRecuperar("");
	if (AUDIO_G.fase == 3) kvTela("Screen_1_L6", "ASIO aberto");
}
SetAsio.setControlCallback(onSetAsio);
if (!Engine.isPlugin()) AudioTimer.startTimer(1500);

// ---------- MARCAS DE ALTERAÇÃO (*): o timer que compara com a foto ----------
// (a foto e o que conta como mudança ficam no bloco MARCAS DE ALTERAÇÃO, perto do onState)
const var MK_LINES = ["Screen_1_L2", "Screen_1_L3", "Screen_1_L4", "Screen_1_L5", "Screen_2_L2", "Screen_3_L1", "Screen_4_L1"];
inline function mkStars(n)
{
	local t = "";
	local i = 0;
	for (i = 0; i < n; i++) t += "*";
	return t;
}
const var MkTimer = Engine.createTimerObject();
MkTimer.setTimerCallback(function()
{
	// durante a abertura e o IMPORTAR TUDO o estado está pela metade
	if (KV_BULK.on || NORD_IMPORT.on) return;
	if (MK.settle > 0) { MK.settle -= 1; mkSnap(); }
	var s = 0;
	var l = 0;
	var j = 0;
	var c = 0;
	var sec = [0, 0, 0];
	var lay = [[0, 0], [0, 0, 0, 0], [0, 0]];
	if (MK.base.length == KV_N)
	{
		for (j = 0; j < KV_N; j++)
		{
			s = MK_SEC[j];
			if (s >= 0 && Math.abs(kvValues[j] - MK.base[j]) > 0.00001)
			{
				sec[s] = 1;
				l = MK_LAY[j];
				if (l >= 0 && l < lay[s].length) lay[s][l] = 1;
			}
		}
	}
	var nm = mkNames();
	if (MK.bnames.length == 3)
		for (s = 0; s < 3; s++)
			for (l = 0; l < nm[s].length; l++)
				if (nm[s][l] != MK.bnames[s][l]) { sec[s] = 1; lay[s][l] = 1; }
	var pre = {};
	pre["Screen_1_L2"] = mkStars(sec[0] + sec[1] + sec[2]);
	var rows = ["Screen_1_L3", "Screen_1_L4", "Screen_1_L5"];
	for (s = 0; s < 3; s++)
	{
		c = 0;
		for (l = 0; l < lay[s].length; l++) c += lay[s][l];
		if (sec[s] > 0 && c == 0) c = 1;
		pre[rows[s]] = mkStars(c);
	}
	pre["Screen_2_L2"] = lay[0][Math.range(LAYER.pno, 0, 1)] > 0 ? "*" : "";
	pre["Screen_3_L1"] = lay[1][Math.range(LAYER.syn, 0, 3)] > 0 ? "*" : "";
	pre["Screen_4_L1"] = lay[2][Math.range(LAYER.org, 0, 1)] > 0 ? "*" : "";
	var sig = "";
	for (id in MK_LINES) sig += pre[id] + "|";
	if (sig == MK.sig) return;
	MK.sig = sig;
	for (id in MK_LINES)
	{
		if (MK_PRE[id] == pre[id]) continue;
		MK_PRE[id] = pre[id];
		if (isDefined(KV_TELA_RAW[id])) kvTela(id, KV_TELA_RAW[id]);
	}
});

// fim da abertura: grava o estado uma vez
KV_BULK.on = false;
KVState.setValue(kvValues);
mkStart();
MkTimer.startTimer(250);
// o KV abre nas configurações (placa, MIDI) e já deixa o PC pronto; os dois se desligam no SETTINGS
if (!Engine.isPlugin())
{
	if (ABRE.tela > 0.5) settingsShow();
	if (ABRE.otimizar > 0.5) pcoRodar(true);
	else if (ABRE.tela > 0.5) pcoRodar(false);
}
