// KV Stage – sons em arquivo (.kvsyn e .syx) e os PROGRAMAS dos bancos A a H.
// Parte de um script só: a ordem está no Interface.js.
// ---------- sons do synth em arquivo .kvsyn ----------
// {formato: "KV Stage synth", versao, sons: [{nome, i, v: {parâmetro: valor}}]}. Só os parâmetros
// do synth vão no arquivo; na volta, o que não existe é deixado de fora e o resto fica na faixa.
inline function synLibDir()
{
	local root = FileSystem.fromAbsolutePath(KV_ROOT);
	local b = root.getChildFile("Biblioteca");
	if (!b.isDirectory()) b = root.createDirectory("Biblioteca");
	local d = b.getChildFile("Synth");
	if (!d.isDirectory()) d = b.createDirectory("Synth");
	return d;
}
// nome de arquivo sem os caracteres que o Windows não aceita
inline function synFileName(nome)
{
	local r = "" + nome;
	for (c in ["/", "\\", ":", "*", "?", "\"", "<", ">", "|"]) r = r.split(c).join("-");
	return r == "" ? "som" : r;
}
// o som que a camada está tocando agora, com o instrumento do EDITAR
inline function synSoundNow()
{
	local v = {};
	for (n in SYN_LAYER_P) v[n] = kvGet(n);
	local snd = {nome: NAMES.syn[LAYER.syn], v: v};
	if (synInstNameNow() != "") snd.i = synInstNameNow();
	return snd;
}
// grava o .kvsyn; devolve o caminho ("" = não gravou)
inline function synExportSound()
{
	local snd = synSoundNow();
	local f = synLibDir().getChildFile(synFileName(snd.nome) + ".kvsyn");
	if (!f.writeObject({formato: "KV Stage synth", versao: Engine.getVersion(), sons: [snd]})) return "";
	return f.toString(0);
}
// nome livre em Meus sons e na fábrica: "Nome", "Nome 2", "Nome 3"...
inline function synNameFree(nome)
{
	local base = nome == "" ? "Importado" : nome;
	local r = base;
	local k = 2;
	while (soundFind("syn", r, -1) >= 0)
	{
		r = base + " " + fmtNum(k, 0);
		k++;
	}
	return r;
}
// lê um .kvsyn (ou {lista: [...]} do synth-sons.json) e põe os sons em Meus sons; devolve quantos
inline function synImportObject(o)
{
	local n = 0;
	local lista = [];
	if (!isDefined(o)) return 0;
	if (isDefined(o.sons)) lista = o.sons;
	else if (isDefined(o.lista)) lista = o.lista;
	for (e in lista)
	{
		if (isDefined(e) && isDefined(e.v))
		{
			local v = {};
			for (k in SYN_LAYER_P)
				if (isDefined(e.v[k]))
					v[k] = Math.range(e.v[k], KVP_RANGE[KVP[k]][0], KVP_RANGE[KVP[k]][1]);
			local snd = {nome: synNameFree(isDefined(e.nome) ? "" + e.nome : ""), v: v};
			if (isDefined(e.i) && synInstFind("" + e.i) > 0) snd.i = "" + e.i;
			SOUND_USER.syn.push(snd);
			n++;
		}
	}
	if (n > 0) SOUND_FILE.syn.writeObject({lista: SOUND_USER.syn});
	return n;
}
// depois de importar: toca o primeiro som novo na camada e avisa na página
inline function synImportDone(n, nome)
{
	if (n > 0) applySound("syn", SYN_FACTORY.length + SOUND_USER.syn.length - n);
	EditPanel.data.info = n > 0 ? fmtNum(n, 0) + (n == 1 ? " som importado" : " sons importados") + " de " + nome + " (em Meus sons)" : "Nenhum som do KV Stage em " + nome;
	EditPanel.repaint();
}
// .syx de outros instrumentos (0.56.0): o motor lê o Juno-106 e o Prophet-5 Rev 4 e grava o
// Juno-106 e a voz do DX7 (pedidos "SCAN|SYX|", "SCAN|JUNO|", "SCAN|DX7|"; resposta em
// kvnord\syx.json com o token do pedido). Formatos em docs/syx-formatos.md.
const var SYX_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/syx.json");
const var SYX = {token: "", tipo: "", nome: "", wait: 0, msg: ""};
const var SyxTimer = Engine.createTimerObject();
inline function syxAsk(tipo, nome, cmd)
{
	SYX.token = "x" + Math.randInt(100000, 999999);
	SYX.tipo = tipo;
	SYX.nome = nome;
	SYX.wait = 0;
	kvSend("SCAN|" + cmd.split("@").join(SYX.token));
	SyxTimer.startTimer(250);
}
// o som da camada em "Nome=valor;Nome=valor" (o motor grava o Juno-106 a partir disso)
inline function syxValues()
{
	local r = [];
	for (n in SYN_LAYER_P) r.push(n + "=" + kvGet(n));
	return r.join(";");
}
// resposta do motor: importa os sons ou avisa o erro
inline function syxDone(o)
{
	local erro = isDefined(o) && isDefined(o.erro) ? "" + o.erro : "sem resposta do motor";
	if (SYX.tipo == "ler")
	{
		if (erro != "") { EditPanel.data.info = SYX.nome + ": " + erro; EditPanel.repaint(); }
		else synImportDone(synImportObject(o), SYX.nome);
		return;
	}
	EditPanel.data.info = erro == "" ? SYX.msg : SYX.msg + " (o .syx nao foi: " + erro + ")";
	EditPanel.repaint();
}
SyxTimer.setTimerCallback(function()
{
	SYX.wait = SYX.wait + 1;
	var ok = false;
	if (isDefined(SYX_FILE) && SYX_FILE.isFile())
		ok = SYX_FILE.loadAsString().indexOf("\"token\": \"" + SYX.token + "\"") != -1;
	if (ok)
	{
		this.stopTimer();
		syxDone(SYX_FILE.loadAsObject());
	}
	else if (SYX.wait > 40)
	{
		// 10 s sem resposta: kv_nord.dll antiga (sem os .syx)
		this.stopTimer();
		syxDone({erro: "o motor nao respondeu (atualize a kv_nord.dll)"});
	}
});
inline function onSynExport(component, value)
{
	if (value < 0.5) return;
	local p = synExportSound();
	EditPanel.data.info = p != "" ? "Exportado: " + p : "Nao gravou o arquivo (pasta Biblioteca\\Synth)";
	EditPanel.repaint();
	if (p == "") return;
	// Juno-106 e DX7: também o .syx, que o instrumento original (ou o DCO-106 / o Dexed) abre
	local inst = synInstNameNow();
	local sx = p.substring(0, p.length - 6) + ".syx";
	SYX.msg = "Exportado: " + p + " e " + sx;
	if (inst == "JUNO-106") syxAsk("gravar", "", "JUNO|@|" + sx + "|" + syxValues());
	else if (inst == "DX7") syxAsk("gravar", "", "DX7|@|" + sx + "|" + Math.round(kvGet("FmPatch")));
}
SynExport.setControlCallback(onSynExport);
inline function onSynImport(component, value)
{
	if (value < 0.5) return;
	FileSystem.browse(synLibDir(), false, "*.kvsyn;*.json;*.syx", function(f)
	{
		if (!isDefined(f) || !f.isFile()) return;
		var fp = f.toString(0);
		if (fp.substring(fp.length - 4, fp.length).toLowerCase() == ".syx") syxAsk("ler", f.toString(1), "SYX|@|" + fp);
		else synImportDone(synImportObject(f.loadAsObject()), f.toString(1));
	});
}
SynImport.setControlCallback(onSynImport);


inline function onEditButton(component, value)
{
	if (value < 0.5) return;
	local id = component.get("id");
	if (id == "EditPiano")
	{
		local pm = Math.round(kvGet("PianoModel"));
		editOpen(pm == 4 ? "clav" : (pm > 0 ? "ep" : "piano"));
	}
	else if (id == "EditOrgan") editOpen("organ");
	else editOpen("synth");
}
EditPiano.setControlCallback(onEditButton);
EditSynth.setControlCallback(onEditButton);
EditOrgan.setControlCallback(onEditButton);

// ---------- PROGRAMAS: 8 bancos (A-H) x 10 programas, nos botões do painel ----------
// 1-10 abre o programa. Gravar, como no Nord:
//   STORE  -> escolha o lugar (1-10; setas ou YES/NO trocam o banco) -> STORE ou YES grava, NO cancela
//   SAVE PROG -> grava as mudanças no programa aberto (se ele já tem algo, pede YES antes)
//   LOAD   -> abre de novo o programa atual, desfazendo as mudanças não gravadas
// YES/+ e NO/- trocam o banco quando não há gravação esperando confirmação.
// Cada programa é um preset do HISE (pasta UserPresets): A01, A02 ... H10. O nome de cada um
// (os timbres ligados na hora de gravar, ou o nome do programa Nord) fica em kvnord\programas-kv.json.
// Os bancos N1, N2... são da pasta NORD e não recebem gravação (seriam apagados no próximo IMPORTAR TUDO).
// Os bancos K1, K2... são de fábrica (KVPresets.js) e também não: o STORE copia o programa para A a H.
const var BANKS = ["A", "B", "C", "D", "E", "F", "G", "H"];
// depois do H vêm os bancos N1, N2... com os programas Nord importados (IMPORTAR TUDO no
// SETTINGS), 10 por banco, na ordem da pasta. Arquivos N0001.preset...; nomes em
// kvnord\nord-programas.json
const var NORD_PROGS_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/nord-programas.json");
const var NORD_PROGS = [];
inline function loadNordProgs()
{
	NORD_PROGS.clear();
	if (!isDefined(NORD_PROGS_FILE) || !NORD_PROGS_FILE.isFile()) return;
	local o = NORD_PROGS_FILE.loadAsObject();
	if (isDefined(o) && isDefined(o.lista)) for (e in o.lista) NORD_PROGS.push(e);
}
loadNordProgs();
// por último vêm os bancos K1, K2... com os programas de fábrica (KVPresets.js)
inline function nordBanks() { return Math.ceil(NORD_PROGS.length / 10); }
inline function fabBank(b) { return b - 8 - nordBanks(); } // 0 = K1; negativo = não é de fábrica
inline function bankCount() { return 8 + nordBanks() + fabCount(); }
inline function bankName(b)
{
	if (b < 8) return BANKS[b];
	local k = fabBank(b);
	return k >= 0 ? "K" + fmtNum(k + 1, 0) : "N" + fmtNum(b - 7, 0);
}
// "Banco A", "Banco N3" ou "K1 PIANOS"
inline function bankTitle(b)
{
	local k = fabBank(b);
	local t = bankName(b);
	return k >= 0 ? t + " " + KV_FAB[k].nome : "Banco " + t;
}
inline function nordProgNum(i)
{
	local t = fmtNum(i + 1, 0);
	while (t.length < 4) t = "0" + t;
	return "N" + t;
}
const var PROG_BTN = ["Btn_6", "Btn_7", "Btn_8", "Btn_9", "Btn_10", "Btn_11", "Btn_12", "Btn_13", "Btn_14", "Btn_15"];
const var PROG_LED = ["Led_2", "Led_3", "Led_4", "Led_5", "Led_6", "Led_7", "Led_8", "Led_9", "Led_10", "Led_11"];
reg bank = 0;
reg program = -1;
// gravação esperando: mode "" (nenhuma), "store" (STORE: escolhendo o lugar) ou "save" (SAVE PROG
// por cima de um programa que já existe); dest = número escolhido no STORE; name = nome dado
const var PST = {mode: "", dest: -1, name: ""};
const var PROG_NAMES_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/programas-kv.json");
const var PROG_NAMES = {o: {}};
inline function loadProgNames()
{
	if (!isDefined(PROG_NAMES_FILE) || !PROG_NAMES_FILE.isFile()) return;
	local o = PROG_NAMES_FILE.loadAsObject();
	if (isDefined(o) && isDefined(o.nomes)) PROG_NAMES.o = o.nomes;
}
loadProgNames();

inline function progName(b, n)
{
	if (b < 8) return BANKS[b] + (n < 9 ? "0" : "") + fmtNum(n + 1, 0);
	local num = nordProgNum((b - 8) * 10 + n);
	if (fabBank(b) < 0) return num;
	num = nordProgNum(fabBank(b) * 10 + n);
	return "K" + num.substring(1, num.length); // K0001...
}
inline function presetFile(nome) { return FileSystem.getFolder(FileSystem.UserPresets).getChildFile(nome + ".preset"); }
inline function progFile(b, n) { return presetFile(progName(b, n)); }
// o que aparece na linha 2: "A03 Royal Grand + Pad", "A04 (vazio)" ou o nome do programa Nord
inline function progLabel(b, n)
{
	local ni = (b - 8) * 10 + n;
	if (fabBank(b) >= 0) return KV_FAB[fabBank(b)].progs[n].nome;
	if (b >= 8 && ni < NORD_PROGS.length) return NORD_PROGS[ni].nome;
	local k = progName(b, n);
	if (!progFile(b, n).isFile()) return k + " (vazio)";
	local nm = PROG_NAMES.o[k];
	return (isDefined(nm) && nm != "") ? k + " " + nm : k;
}
// nome automático: o que está ligado (piano, synth e órgão da camada A)
inline function progAutoName()
{
	local t = "";
	if (kvGet("PianoOn") > 0.5 && NAMES.pnoA != "") t = NAMES.pnoA;
	if (kvGet("SynthOn") > 0.5) t += (t == "" ? "" : " + ") + NAMES.syn[0];
	if (kvGet("OrganOn") > 0.5) t += (t == "" ? "" : " + ") + NAMES.org[0];
	return t == "" ? "Programa" : t;
}
inline function showProgram(msg)
{
	kvTela("Screen_1_L1", "<  " + bankTitle(bank) + "  >");
	local n = PST.mode == "store" ? PST.dest : program;
	local t = "- -";
	if (PST.mode == "store" && n < 0) t = "escolha 1 a 10";
	else if (n >= 0) t = progLabel(bank, n);
	kvTela("Screen_1_L2", "<  " + t + "  >");
	kvTela("Screen_1_L6", msg);
	local i = 0;
	for (i = 0; i < 10; i++) Content.getComponent(PROG_LED[i]).setValue(i == n ? 1 : 0);
}
HOOK.progMsg = function(msg) { showProgram(msg); };
inline function bankSoLe() { return "Banco " + bankName(bank) + (fabBank(bank) >= 0 ? " é de fábrica" : " é da pasta NORD") + ": grave em A a H"; }
inline function progNoStore() { showProgram(bankSoLe()); }
inline function storeStart(name)
{
	PST.mode = "store";
	PST.dest = -1;
	PST.name = name;
	showProgram("GRAVAR: escolha o número (NO cancela)");
}
inline function storePick(n)
{
	if (bank >= 8) { PST.dest = -1; progNoStore(); return; }
	PST.dest = n;
	showProgram((progFile(bank, n).isFile() ? "SUBSTITUIR? " : "") + "STORE ou YES grava, NO cancela");
}
inline function progCancel(msg)
{
	PST.mode = "";
	PST.dest = -1;
	PST.name = "";
	showProgram(msg);
}
// Grava o estado atual no arquivo f, na hora, e diz se o arquivo ficou mesmo no disco.
// Com um nome em vez do arquivo, o HISE espera 300 ms e grava ao lado do último programa aberto: sem
// nenhum aberto o arquivo se perdia, e no IMPORTAR TUDO já era o som de outro programa. O arquivo
// antigo sai antes, senão o HISE abre uma janela perguntando (a tela do KV já perguntou). Ele
// sai como cópia (.bak) e só é apagado depois que o novo ficou no disco: se a gravação falhar
// (disco cheio, pasta sem permissão), o programa antigo volta, em vez de sumir.
inline function presetGrava(f)
{
	local bak = f.getParentDirectory().getChildFile(f.toString(1) + ".preset.bak");
	local guardou = false;
	if (f.isFile())
	{
		if (bak.isFile()) bak.deleteFileOrDirectory();
		guardou = f.move(bak);
		if (!guardou) f.deleteFileOrDirectory();
	}
	Engine.saveUserPreset(f);
	local ok = f.isFile();
	if (guardou)
	{
		if (ok) bak.deleteFileOrDirectory();
		else bak.move(f);
	}
	return ok;
}
inline function progSave(b, n, name)
{
	local k = progName(b, n);
	// o programa leva a versão deste KV Stage (NAMES.ver)
	saveNames();
	if (!presetGrava(progFile(b, n)))
	{
		progCancel("NAO GRAVOU em " + k + ": confira o disco");
		return;
	}
	PROG_NAMES.o[k] = name != "" ? name : progAutoName();
	local nomeOk = PROG_NAMES_FILE.writeObject({nomes: PROG_NAMES.o});
	bank = b;
	program = n;
	mkStart();
	progCancel(nomeOk ? "gravado em " + k : "gravado em " + k + ", mas o nome nao gravou: confira o disco");
}
// STORE / SAVE PROG / YES confirmando: grava se há um lugar escolhido
inline function progConfirm()
{
	if (PST.mode == "store" && PST.dest >= 0 && bank < 8) { progSave(bank, PST.dest, PST.name); return true; }
	if (PST.mode == "save" && program >= 0 && bank < 8) { progSave(bank, program, ""); return true; }
	return false;
}
// programa Nord que está na lista mas não tem o arquivo gravado: monta o som direto do catálogo
inline function nordProgAoVivo(b, n)
{
	local i = (b - 8) * 10 + n;
	local j = 0;
	if (b < 8 || i >= NORD_PROGS.length) return false;
	// a ordem do catálogo é a da importação; se a pasta mudou depois, procura pelo nome e origem
	local q = NORD_PROGS[i];
	if (i >= CAT.programas.length || CAT.programas[i].nome != q.nome || CAT.programas[i].origem != q.origem)
	{
		i = -1;
		for (j = 0; j < CAT.programas.length; j++)
			if (CAT.programas[j].nome == q.nome && CAT.programas[j].origem == q.origem) { i = j; break; }
	}
	if (i < 0) return false;
	HOOK.nordProg(CAT.programas[i]);
	return true;
}
inline function progOpen(n)
{
	program = n;
	if (fabBank(bank) >= 0)
	{
		fabAplica(fabBank(bank), n);
		showProgram(KV_FAB[fabBank(bank)].progs[n].u);
		return;
	}
	local f = progFile(bank, n);
	if (f.isFile())
	{
		PRESET_VER.lida = "";
		Engine.loadUserPreset(f);
		showProgram(presetVerAviso());
	}
	else if (nordProgAoVivo(bank, n)) showProgram("");
	else showProgram("vazio: use STORE para gravar aqui");
}
inline function onProgram(component, value)
{
	if (value < 0.5) return;
	local n = PROG_BTN.indexOf(component.get("id"));
	if (PST.mode == "store") { storePick(n); return; }
	if (PST.mode == "save") { PST.mode = ""; }
	progOpen(n);
}
for (b in PROG_BTN)
{
	Content.getComponent(b).set("isMomentary", true);
	// solto ao abrir: o PROGRAM 1 nascia apertado, e o primeiro clique nele não mudava nada
	Content.getComponent(b).setValue(0);
	Content.getComponent(b).setControlCallback(onProgram);
}
inline function progBank(dir)
{
	bank = (bank + dir + bankCount()) % bankCount();
	if (PST.mode == "store")
	{
		PST.dest = -1;
		program = -1;
		showProgram(bank >= 8 ? bankSoLe() : "GRAVAR: escolha o número (NO cancela)");
	}
	else
	{
		PST.mode = "";
		program = -1;
		showProgram("");
	}
}
inline function onProgramCmd(component, value)
{
	if (value < 0.5) return;
	local id = component.get("id");
	if (id == "Btn_STORE_1")
	{
		if (progConfirm()) return;
		if (PST.mode == "store") progCancel("cancelado");
		else storeStart("");
	}
	else if (id == "Btn_SAVE_PROG_1")
	{
		if (progConfirm()) return;
		if (PST.mode != "") return;
		if (program < 0) storeStart("");
		else if (bank >= 8) progNoStore();
		else if (progFile(bank, program).isFile())
		{
			PST.mode = "save";
			showProgram("SUBSTITUIR " + progName(bank, program) + "? YES grava, NO cancela");
		}
		else progSave(bank, program, "");
	}
	else if (id == "Btn_LOAD_1")
	{
		if (PST.mode != "") progCancel("");
		if (program >= 0 && fabBank(bank) >= 0) progOpen(program);
		else if (program >= 0 && progFile(bank, program).isFile())
		{
			Engine.loadUserPreset(progFile(bank, program));
			showProgram("mudanças desfeitas");
		}
		else showProgram("escolha um programa (1 a 10)");
	}
	else if (id == "Btn_YES_1")
	{
		if (progConfirm()) return;
		if (PST.mode == "save") return;
		progBank(1);
	}
	else if (id == "Btn_NO_1")
	{
		if (PST.mode != "") progCancel("cancelado");
		else progBank(-1);
	}
}
for (b in ["Btn_STORE_1", "Btn_SAVE_PROG_1", "Btn_LOAD_1", "Btn_YES_1", "Btn_NO_1"])
{
	Content.getComponent(b).set("isMomentary", true);
	Content.getComponent(b).set("saveInPreset", false);
	Content.getComponent(b).setControlCallback(onProgramCmd);
}

