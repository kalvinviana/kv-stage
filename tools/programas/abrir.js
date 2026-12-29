inline function fabCount() { return KV_FAB.length; }
// ajustes que continuam como estão ao abrir um programa de fábrica: volume geral e qualidade não são do som
// (os do SETTINGS também ficam: SET_PARAMS)
const var FAB_FICA = ["MasterGain", "OversampleMode", "SynthFilterQuality", "SynthVoiceTolerance", "SynthPolyphony", "Panic"];
// valor direto pelo nome do motor ("SynBCutoff"), sem olhar a camada escolhida no painel
inline function fabPoe(nome, v)
{
	if (isDefined(KVP[nome])) kvValues[KVP[nome] - KVP_OFFSET] = v;
}
inline function fabCamada(pre, vals)
{
	for (n in vals) fabPoe(pre + n, vals[n]);
}
// monta o programa n do banco b (0 = K1): tudo no padrão, os ajustes dele por cima, e o painel mostra
inline function fabAplica(b, n)
{
	local f = KV_FAB[b].progs[n];
	local fica = [];
	local j = 0;
	local l = 0;
	for (k in SET_PARAMS) fica.push([k, kvValues[KVP[k] - KVP_OFFSET]]);
	for (k in FAB_FICA) if (isDefined(KVP[k])) fica.push([k, kvValues[KVP[k] - KVP_OFFSET]]);
	// programa sem piano: o piano da camada A continua aberto, desligado, e a tela mostra o certo
	if (!isDefined(f.p.PianoModel)) fica.push(["PianoModel", kvValues[KVP.PianoModel - KVP_OFFSET]]);
	else NAMES.pnoAPath = "";
	for (j = 0; j < KV_N; j++) kvValues[j] = KVP_RANGE[j + KVP_OFFSET][2];
	for (x in fica) fabPoe(x[0], x[1]);
	fabCamada("", f.p);
	for (l = 0; l < 4; l++)
	{
		local tem = isDefined(f.syn) && l < f.syn.length;
		fabPoe("SynthLayer" + LAYER_ABC[l] + "On", tem ? 1 : 0);
		synSample(l, "");
		SYN_ED.inst[l] = -1;
		SYN_ED.slots[l] = [-1, -1];
		NAMES.syn[l] = "Synth Init";
		NAMES.synIdx[l] = 0;
		if (!tem) continue;
		local c = f.syn[l];
		local pre = ["", "SynB", "SynC", "SynD"][l];
		NAMES.syn[l] = l == 0 ? f.nome : f.nome + " " + LAYER_ABC[l];
		if (isDefined(c.som))
		{
			local i = soundFind("syn", c.som, -1);
			if (i >= 0) { fabCamada(pre, soundAt("syn", i).v); NAMES.syn[l] = c.som; NAMES.synIdx[l] = i; }
		}
		fabCamada(pre, c.v);
		fabPoe("SynthLayer" + LAYER_ABC[l] + "Gain", c.g);
	}
	for (l = 0; l < 2; l++)
	{
		local temO = isDefined(f.org) && l < f.org.length;
		fabPoe("OrganLayer" + LAYER_ABC[l] + "On", temO ? 1 : 0);
		NAMES.org[l] = temO ? f.nome : "Organ Init";
		NAMES.orgIdx[l] = 0;
		if (!temO) continue;
		fabCamada(l == 0 ? "" : "OrgB", f.org[l].v);
		fabPoe("OrganLayer" + LAYER_ABC[l] + "Gain", f.org[l].g);
	}
	NAMES.pnoB = "";
	NAMES.pnoBPath = "";
	NAMES.pnoBIdx = -1;
	NAMES.arpv = arpVagasVazias();
	PRESET_VER.lida = "";
	pushAll();
	// o som que vem de um instrumento abre o EDITAR na página dele
	for (l = 0; isDefined(f.syn) && l < f.syn.length; l++)
	{
		LAYER.syn = l;
		if (isDefined(soundAt("syn", NAMES.synIdx[l]).i) && isDefined(HOOK.synInst)) HOOK.synInst(soundAt("syn", NAMES.synIdx[l]).i);
	}
	LAYER.pno = 0;
	LAYER.syn = 0;
	LAYER.org = 0;
	for (j = 1; j < 4; j++) FX_SEL[j] = 0;
	pianoResync();
	saveNames();
	selectLayer("Piano", 0);
	selectLayer("Synth", 0);
	selectLayer("Organ", 0);
	syncPainel();
	mkStart();
}
