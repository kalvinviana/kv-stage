// KV Stage – EDITAR do synth: uma página para cada instrumento clássico.
// Parte de um script só: a ordem está no Interface.js.
// ---------- SYNTH: uma página do EDITAR para cada instrumento clássico ----------
// O seletor INSTRUMENTO (no alto à direita) escolhe o clássico da camada em edição: ele põe o motor
// e o filtro do instrumento e mostra os ajustes com os nomes do painel original. LIVRE mostra tudo.
// O bloco do filtro muda de nome conforme o modelo do filtro (FILTER_MODEL).
// EMPRESTAR: duas vagas embaixo recebem um bloco de outro instrumento (o filtro do MS-20, o arpejo
// do Jupiter-8...). O bloco mostra de onde veio e o som fica marcado como HIBRIDO. TIRAR devolve
// o original. Só usa o que o motor já tem: cada camada tem um oscilador e um filtro, então emprestar
// um filtro troca o filtro da camada, e emprestar um oscilador troca o motor.
// Itens: parâmetro, formato do visor, passo (s), meio do knob (m) e y (1 = atualiza o painel, 2 = remonta a página)
LISTS["synArp"] = ["OFF", "UP", "DOWN", "UP/DN", "RND", "POLY", "GATE", "UP/DN +", "DN/UP", "DN/UP +", "TOCADA", "DE FORA", "DE DENTRO", "RND S/ REPETIR", "PASSEIA", "2 VEZES", "4 VEZES"];
LISTS["synQual"] = ["LEVE", "ALTA", "FIEL"];
LISTS["osc2Wave"] = ["SERRA", "PULSO", "TRI", "SENO", "ANEL"];
LISTS["osc3Wave"] = ["SERRA", "PULSO", "TRI", "SENO"];
LISTS["ladderSlope"] = ["24 DB", "18 DB", "12 DB", "6 DB"];
LISTS["glideMode"] = ["SEMPRE", "LIGADO"];
LISTS["notePrio"] = ["ULTIMA", "GRAVE", "AGUDA"];
LISTS["arpSync"] = ["LIVRE", "1/4", "1/8", "1/8T", "1/16", "1/16T", "1/32", "1/2", "1/2T", "1/4T", "1/1", "1/1T", "1/1.", "1/2.", "1/4.", "1/8.", "1/16.", "1/32.", "1/32T", "1/64", "1/64T"];
const var SYN_CTRL = ["SYNC", "DETUNE", "PW", "FOLD", "FEEDB"];
const var SYN_IT = {
	"osc": {p: "OscMode", e: {list: "osc"}, s: 1, y: 2},
	"wave": {p: "Waveform", f: "wave", s: 1, y: 1},
	"table": {p: "Wavetable", f: "table", s: 1, y: 1},
	"ctrl": {p: "OscCtrl", f: "ctrl", y: 1},
	"pitch": {p: "Pitch", e: {fmt: "semi"}, s: 1, y: 1},
	"oenv": {p: "OscEnvAmount", e: {fmt: "ten"}, y: 1},
	"analog": {p: "Analog", e: {fmt: "ten"}, y: 0},
	"fon": {p: "FilterOn", e: {list: "onoff"}, s: 1, y: 1},
	"ftype": {p: "FilterType", e: {list: "filter"}, s: 1, y: 2},
	"cut": {p: "Cutoff", e: {fmt: "hz"}, s: 1, m: 1000, y: 1},
	"res": {p: "Resonance", e: {fmt: "ten"}, y: 1},
	"fenv": {p: "FilterEnv", e: {fmt: "ten"}, y: 1},
	"qual": {p: "SynthFilterQuality", e: {list: "synQual"}, s: 1, y: 0},
	"att": {p: "Attack", e: {fmt: "time"}, m: 1, y: 1},
	"dec": {p: "Decay", e: {fmt: "time"}, m: 2, y: 1},
	"sus": {p: "Sustain", e: {fmt: "pct"}, y: 1},
	"rel": {p: "Release", e: {fmt: "time"}, m: 1, y: 1},
	"voice": {p: "VoiceMode", e: {list: "voice"}, s: 1, y: 1},
	"glide": {p: "Glide", e: {fmt: "time"}, m: 0.3, y: 1},
	"uni": {p: "Unison", e: {list: "unison"}, s: 1, y: 1},
	"lshape": {p: "LfoShape", e: {list: "lfoShape"}, s: 1, y: 1},
	"lrate": {p: "LfoRate", e: {fmt: "hz1"}, m: 3, y: 1},
	"lamt": {p: "LfoAmount", e: {fmt: "ten"}, y: 1},
	"ldest": {p: "LfoDest", e: {list: "lfoDest"}, s: 1, y: 1},
	"vib": {p: "VibMode", e: {list: "vibSel"}, s: 1, y: 1},
	"vrate": {p: "VibRate", e: {fmt: "hz1"}, y: 1},
	"vdepth": {p: "VibDepth", e: {fmt: "tenth"}, y: 1},
	"vdelay": {p: "VibDelay", e: {fmt: "sec"}, y: 1},
	"arp": {p: "ArpMode", e: {list: "synArp"}, s: 1, y: 1},
	"arange": {p: "ArpRange", e: {fmt: "oct"}, s: 1, y: 1},
	"arate": {p: "ArpRate", e: {fmt: "bpm"}, s: 1, y: 1},
	"apat": {p: "ArpPattern", e: {list: "arpPattern"}, s: 1, y: 1},
	"alen": {p: "ArpPatternLength", e: {fmt: "int"}, s: 1, y: 1},
	"ahold": {p: "ArpHold", e: {list: "onoff"}, s: 1, y: 0},
	"fmpatch": {p: "FmPatch", f: "fmpatch", s: 1, y: 1},
	"fmalg": {p: "FmAlgorithm", f: "fmalg", s: 1, y: 0},
	"fmbright": {p: "FmBright", e: {fmt: "bright"}, s: 1, y: 1},
	"fmgrain": {p: "FmGrain", e: {fmt: "grain"}, y: 1},
	// o que os clássicos têm a mais (motor 0.9.0): DETUNE, envelope do filtro, 2º oscilador, anel...
	// (c = ajuste do bloco dos clássicos, que o FM-X de 8 operadores não usa)
	"async": {p: "ArpSyncMode", e: {list: "arpSync"}, s: 1, y: 0},
	"det": {p: "UniDetune", e: {fmt: "cent"}, s: 1, y: 0, c: 1},
	"fine": {p: "FineTune", e: {fmt: "cent"}, s: 1, y: 0, c: 1},
	"feon": {p: "FEnvOn", e: {list: "onoff"}, s: 1, y: 0, c: 1},
	"fea": {p: "FEnvAttack", e: {fmt: "time"}, m: 1, y: 0, c: 1},
	"fed": {p: "FEnvDecay", e: {fmt: "time"}, m: 2, y: 0, c: 1},
	"fes": {p: "FEnvSustain", e: {fmt: "pct"}, y: 0, c: 1},
	"fer": {p: "FEnvRelease", e: {fmt: "time"}, m: 1, y: 0, c: 1},
	"ktrk": {p: "KeyTrack", e: {fmt: "pct"}, y: 0, c: 1},
	"velf": {p: "VelFilter", e: {fmt: "pct"}, y: 0, c: 1},
	"vela": {p: "VelAmp", e: {fmt: "pct"}, y: 0, c: 1},
	"hpc": {p: "HpCutoff", e: {fmt: "hz"}, s: 1, m: 200, y: 0, c: 1},
	"hpr": {p: "HpRes", e: {fmt: "ten"}, y: 0, c: 1},
	"ring": {p: "RingDepth", e: {fmt: "pct"}, y: 0, c: 1},
	"rspd": {p: "RingSpeed", e: {fmt: "hz1"}, m: 30, y: 0, c: 1},
	"renv": {p: "RingEnv", e: {fmt: "spct"}, y: 0, c: 1},
	"o2lvl": {p: "Osc2Level", e: {fmt: "ten"}, y: 0, c: 1},
	"o2wave": {p: "Osc2Waveform", e: {list: "osc2Wave"}, s: 1, y: 0, c: 1},
	"o2pitch": {p: "Osc2Pitch", e: {fmt: "semi"}, s: 1, y: 0, c: 1},
	"o2det": {p: "Osc2Detune", e: {fmt: "cent"}, s: 1, y: 0, c: 1},
	// FIDELIDADE MOOG (0.57.0): 3º oscilador, inclinação da escada, OVERLOAD e o DRIVE (MULTIDRIVE do Sub 37)
	"o3lvl": {p: "Osc3Level", e: {fmt: "ten"}, y: 0, c: 1},
	"o3wave": {p: "Osc3Waveform", e: {list: "osc3Wave"}, s: 1, y: 0, c: 1},
	"o3pitch": {p: "Osc3Pitch", e: {fmt: "semi"}, s: 1, y: 0, c: 1},
	"o3det": {p: "Osc3Detune", e: {fmt: "cent"}, s: 1, y: 0, c: 1},
	"slope": {p: "LadderSlopeMode", e: {list: "ladderSlope"}, s: 1, y: 0, c: 1},
	"ovl": {p: "FilterOverload", e: {fmt: "pct"}, y: 0, c: 1},
	"drive": {p: "FilterDrive", e: {fmt: "pct"}, y: 0, c: 1},
	"sub": {p: "SubLevel", e: {fmt: "ten"}, y: 0, c: 1},
	// VCO SUB (SH-101): serra e pulso com volume próprio, o envelope na largura do pulso e o LFO TRIG
	"vsaw": {p: "VcoSawLevel", e: {fmt: "ten"}, y: 0, c: 1},
	"vpul": {p: "VcoPulseLevel", e: {fmt: "ten"}, y: 0, c: 1},
	"ectrl": {p: "EnvOscCtrl", e: {fmt: "spct"}, y: 0, c: 1},
	"ltrig": {p: "EnvLfoTrigOn", e: {list: "onoff"}, s: 1, y: 0, c: 1},
	"noise": {p: "NoiseLevel", e: {fmt: "ten"}, y: 0, c: 1},
	"acc": {p: "Accent", e: {fmt: "pct"}, y: 0, c: 1},
	"gmode": {p: "GlideMode", e: {list: "glideMode"}, s: 1, y: 0, c: 1},
	"prio": {p: "NotePrioMode", e: {list: "notePrio"}, s: 1, y: 0, c: 1}
};
// blocos que o instrumento não tem por padrão: ao TIRAR, voltam ao valor neutro (o som deixa de usar)
const var SYN_EXTRA_KIND = {"osc2": 1, "fenv": 1, "hpf": 1, "ring": 1, "toque": 1, "mix": 1, "osc3": 1, "slope": 1};
// ajustes "como no original" postos ao escolher o instrumento (e no RESTAURAR ORIGINAL):
// sem força da nota onde o original não tinha, prioridade grave no Minimoog, slide só ligado no 303
const var SYN_INST_DEF = {
	"MINIMOOG": {NotePrioMode: 1, VelAmp: 0, VelFilter: 0},
	"PROPHET-5": {VelAmp: 0, VelFilter: 0},
	"JUPITER-8": {VelAmp: 0, VelFilter: 0},
	"JUNO-106": {VelAmp: 0, VelFilter: 0},
	"OB-X": {VelAmp: 0, VelFilter: 0},
	"MS-20": {VelAmp: 0, VelFilter: 0},
	"ARP ODYSSEY": {VelAmp: 0, VelFilter: 0},
	"TB-303": {GlideMode: 1, VelAmp: 0, VelFilter: 0},
	"SOLINA": {VelAmp: 0, VelFilter: 0},
	"VOYAGER": {NotePrioMode: 1},
	"SUB 37": {NotePrioMode: 1},
	"TAURUS": {NotePrioMode: 1, VelAmp: 0, VelFilter: 0},
	"MEMORYMOOG": {VelAmp: 0, VelFilter: 0},
	"SH-101": {VelAmp: 0, VelFilter: 0}
};
// o bloco do filtro com os nomes de cada modelo: [título, CUTOFF, RESONANCE, ENV]
const var FILTER_MODEL = [
	["FILTRO LP12", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTRO LP24", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTER (LADDER MOOG)", "CUTOFF", "EMPHASIS", "CONTOUR AMT"],
	["FILTRO BP", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTRO HP", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTER (SEM OBERHEIM)", "FREQUENCY", "RESONANCE", "ENV AMT"],
	["VCF (IR3109 ROLAND)", "FREQ", "RES", "ENV"],
	["LPF (KORG MS-20)", "CUTOFF FREQ", "PEAK", "EG INT"],
	["VCF (YAMAHA CS-80)", "CUTOFF", "RESONANCE", "EG DEPTH"],
	["FILTER (SSM)", "CUTOFF", "RESONANCE", "ENV AMT"],
	["FILTER (CEM)", "CUTOFF", "RESONANCE", "ENV AMT"],
	["VCF (DIODO 303)", "CUT OFF FREQ", "RESONANCE", "ENV MOD"],
	["VCF (ARP)", "CUTOFF FREQ", "RESONANCE", "ENV AMT"],
	["FILTRO DIGITAL", "CUTOFF", "RESONANCE", "ENV AMT"]
];
// instrumentos: nome, motor (e), filtro (f), filtro ligado (flt) e os blocos [título, [[item, nome]], tipo].
// O título "@F" e os nomes "@C" "@R" "@E" vêm do modelo do filtro. Tipos: osc, flt, env, lfo, voz, vib, arp.
const var SYN_INST = [
	{n: "LIVRE", e: -1, f: -1, flt: 1, b: [
		["OSCILADOR", [["osc", "MOTOR"], ["wave", "FORMA"], ["table", "TABELA"], ["ctrl", "OSC CTRL"], ["pitch", "AFINACAO"], ["oenv", "ENV AMT"], ["analog", "ANALOGICO"]], "osc"],
		["@F", [["fon", "LIGA"], ["ftype", "TIPO"], ["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["qual", "QUALIDADE"]], "flt"],
		["ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "FORMA"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DESTINO"]], "lfo"],
		["VOZ", [["voice", "MODO"], ["glide", "GLIDE"], ["uni", "UNISON"]], "voz"],
		["VIBRATO", [["vib", "MODO"], ["vrate", "RATE"], ["vdepth", "DEPTH"], ["vdelay", "DELAY"]], "vib"],
		["ARPEJO", [["arp", "MODO"], ["arange", "RANGE"], ["arate", "RATE"], ["async", "NO TEMPO"], ["apat", "PADRAO"], ["alen", "PASSOS"], ["ahold", "HOLD"]], "arp"],
		["FM-X (DX7)", [["fmpatch", "VOZ DX7"], ["fmalg", "ALGORITMO"], ["fmbright", "BRILHO"], ["fmgrain", "GRAO"]], "fm"]]},
	{n: "MINIMOOG", e: 0, f: 2, flt: 1, b: [
		["CONTROLLERS", [["pitch", "TUNE"], ["glide", "GLIDE"], ["voice", "MODE"]], "voz"],
		["OSCILLATOR BANK", [["wave", "WAVEFORM"], ["ctrl", "WAVE MOD"], ["oenv", "OSC ENV"], ["analog", "DRIFT"]], "osc"],
		["MODULATION (OSC 3)", [["lshape", "WAVEFORM"], ["lrate", "RATE"], ["lamt", "MOD MIX"], ["ldest", "DEST"]], "lfo"],
		["MIXER (OSC 2 / NOISE)", [["o2lvl", "OSC 2"], ["o2wave", "OSC 2 WAVE"], ["o2pitch", "OSC 2 RANGE"], ["o2det", "OSC 2 FREQ"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KBD CONTROL"]], "flt"],
		["FILTER CONTOUR", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"]], "fenv"],
		["LOUDNESS CONTOUR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "PROPHET-5", e: 0, f: 10, flt: 1, b: [
		["OSCILLATOR A", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "FREQUENCY"], ["oenv", "POLY-MOD"], ["analog", "SLOP"]], "osc"],
		["OSCILLATOR B / MIXER", [["o2lvl", "OSC B"], ["o2wave", "WAVE"], ["o2pitch", "FREQUENCY"], ["o2det", "FINE"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEYBOARD"]], "flt"],
		["FILTER ENVELOPE", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["AMPLIFIER ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO (WHEEL-MOD)", [["lshape", "WAVE"], ["lrate", "FREQUENCY"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["GLIDE / UNISON", [["voice", "MODE"], ["glide", "GLIDE"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "JUPITER-8", e: 0, f: 6, flt: 1, b: [
		["VCO-1", [["wave", "WAVEFORM"], ["ctrl", "PW / CROSS"], ["pitch", "RANGE"], ["oenv", "ENV MOD"], ["analog", "DRIFT"]], "osc"],
		["VCO-2 / MIXER", [["o2lvl", "VCO-2"], ["o2wave", "WAVEFORM"], ["o2pitch", "RANGE"], ["o2det", "FINE TUNE"], ["noise", "NOISE"]], "osc2"],
		["HPF", [["hpc", "CUTOFF"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEY FOLLOW"]], "flt"],
		["ENV-1 (VCF)", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["ENV-2 (VCA)", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVEFORM"], ["lrate", "RATE"], ["lamt", "MOD DEPTH"], ["ldest", "DEST"]], "lfo"],
		["ASSIGN", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"],
		["ARPEGGIO", [["arp", "MODE"], ["arange", "RANGE"], ["arate", "RATE"], ["async", "CLOCK"]], "arp"]]},
	{n: "JUNO-106", e: 10, f: 6, flt: 1, b: [
		["DCO", [["wave", "WAVE"], ["ctrl", "PWM"], ["pitch", "RANGE"], ["oenv", "ENV"]], "osc"],
		["NOISE", [["noise", "NOISE"]], "mix"],
		["HPF", [["hpc", "HPF"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD"]], "flt"],
		["ENV", [["att", "A"], ["dec", "D"], ["sus", "S"], ["rel", "R"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"],
		["ARPEGGIO", [["arp", "MODE"], ["arange", "RANGE"], ["arate", "RATE"], ["async", "NO TEMPO"]], "arp"]]},
	{n: "OB-X", e: 0, f: 5, flt: 1, b: [
		["OSCILLATOR 1", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "FREQUENCY"], ["oenv", "ENV"], ["analog", "DRIFT"]], "osc"],
		["OSCILLATOR 2", [["o2lvl", "OSC 2"], ["o2pitch", "FREQUENCY"], ["o2det", "DETUNE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEYBOARD"]], "flt"],
		["FILTER ENVELOPE", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["VOLUME ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MODULATION", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["VOICE", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "CS-80", e: 0, f: 8, flt: 1, b: [
		["VCO", [["wave", "WAVE"], ["ctrl", "PW"], ["pitch", "FEET"], ["oenv", "EG"], ["analog", "DRIFT"]], "osc"],
		["HPF", [["hpc", "CUTOFF"], ["hpr", "RESONANCE"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["VCF EG", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fer", "RELEASE"]], "fenv"],
		["VCA ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["RING MODULATOR", [["ring", "MODULATION DEPTH"], ["rspd", "SPEED"], ["renv", "ATTACK / DECAY"]], "ring"],
		["SUB OSC", [["lshape", "FUNCTION"], ["lrate", "SPEED"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOICE", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["det", "DETUNE"]], "voz"],
		["TOUCH RESPONSE", [["velf", "BRILLIANCE"], ["vela", "LEVEL"]], "toque"],
		["TOUCH VIBRATO", [["vib", "MODE"], ["vrate", "SPEED"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "MS-20", e: 0, f: 7, flt: 1, b: [
		["VCO 1", [["wave", "WAVE FORM"], ["ctrl", "PW"], ["pitch", "PITCH"], ["oenv", "EG INT"]], "osc"],
		["VCO 2", [["o2lvl", "VCO 2 LEVEL"], ["o2wave", "WAVE FORM"], ["o2pitch", "PITCH"], ["o2det", "FINE"]], "osc2"],
		["HPF", [["hpc", "CUTOFF FREQ"], ["hpr", "PEAK"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["EG 1", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fer", "RELEASE"]], "fenv"],
		["EG 2", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MG", [["lshape", "WAVE FORM"], ["lrate", "FREQUENCY"], ["lamt", "MG INT"], ["ldest", "DEST"]], "lfo"],
		["PORTAMENTO", [["glide", "PORTAMENTO"], ["voice", "MODE"]], "voz"]]},
	{n: "ARP ODYSSEY", e: 0, f: 12, flt: 1, b: [
		["VCO 1", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "TUNE"], ["oenv", "ENV"]], "osc"],
		["VCO 2 / MIXER", [["o2lvl", "VCO 2"], ["o2wave", "WAVE / RING"], ["o2pitch", "COARSE"], ["o2det", "FINE"], ["noise", "NOISE"]], "osc2"],
		["HPF", [["hpc", "HPF"]], "hpf"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD CV"]], "flt"],
		["AR (VCF)", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fer", "RELEASE"]], "fenv"],
		["ADSR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "SPEED"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["PORTAMENTO / DUO", [["glide", "PORTAMENTO"], ["voice", "MODE"]], "voz"]]},
	{n: "TB-303", e: 0, f: 11, flt: 1, b: [
		["VCO", [["wave", "WAVEFORM"], ["pitch", "TUNING"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"]], "flt"],
		["ENV", [["dec", "DECAY"]], "env"],
		["ACCENT", [["acc", "ACCENT"]], "toque"],
		["SLIDE", [["glide", "SLIDE"], ["gmode", "QUANDO"], ["voice", "MODE"]], "voz"],
		["SEQUENCER (ARP)", [["arp", "MODE"], ["arate", "TEMPO"], ["async", "NO TEMPO"], ["apat", "PATTERN"], ["alen", "STEPS"]], "arp"]]},
	{n: "DX7", e: 3, f: 1, flt: 0, b: [
		["VOICE", [["fmpatch", "VOICE"], ["fmalg", "ALGORITHM"], ["fmbright", "OP LEVEL"], ["fmgrain", "12 BIT"], ["pitch", "TRANSPOSE"]], "osc"],
		["EG", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "SPEED"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["POLY / MONO", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"]]},
	{n: "PPG WAVE", e: 11, f: 9, flt: 1, b: [
		["WAVES", [["wave", "ENV WAVES"], ["table", "WAVETABLE"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"], ["oenv", "ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEYTRACK"]], "flt"],
		["ENV 1 (VCF)", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["ENV 2 (VCA)", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "GLIDE"]], "voz"]]},
	{n: "PROPHET VS", e: 12, f: 10, flt: 1, b: [
		["VECTOR", [["wave", "VECTOR"], ["table", "WAVES"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"], ["oenv", "ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEYBOARD"]], "flt"],
		["FILTER ENVELOPE", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["AMP ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "GLIDE"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"]]},
	{n: "D-50", e: 13, f: 13, flt: 1, b: [
		["PARTIAL (LA)", [["wave", "WAVE"], ["ctrl", "OSC CTRL"], ["pitch", "COARSE"], ["oenv", "PITCH ENV"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KEY FOLLOW"]], "flt"],
		["TVF ENV", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["TVA ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	{n: "CASIO CZ", e: 4, f: 1, flt: 0, b: [
		["DCO / DCW", [["wave", "WAVEFORM"], ["ctrl", "DCW"], ["oenv", "DCW ENV"], ["pitch", "OCTAVE"]], "osc"],
		["NOISE MOD", [["noise", "NOISE"]], "mix"],
		["DCA ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"], ["vdelay", "DELAY"]], "vib"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"]]},
	{n: "CASIO VZ", e: 14, f: 1, flt: 0, b: [
		["iPD", [["wave", "MODE"], ["table", "RATIO"], ["ctrl", "OSC CTRL"], ["oenv", "ENV"], ["pitch", "OCTAVE"]], "osc"],
		["ENV", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "DEPTH"], ["ldest", "DEST"]], "lfo"],
		["VOZ", [["voice", "MODE"], ["glide", "PORTAMENTO"]], "voz"],
		["KEY VELOCITY", [["vela", "AMP"], ["velf", "TIMBRE"]], "toque"]]},
	{n: "SOLINA", e: 15, f: 1, flt: 1, b: [
		["ENSEMBLE", [["wave", "VOICES"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"]], "flt"],
		["ENVELOPE", [["att", "CRESCENDO"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["VIBRATO", [["vib", "MODE"], ["vrate", "RATE"], ["vdepth", "DEPTH"]], "vib"]]},
	// os Moogs que faltavam (0.41.0). Ficam no fim da lista: o programa guarda o número do
	// instrumento, então os de antes não podem mudar de lugar. Mesmo motor e filtro do Minimoog:
	// quem abre um som sem instrumento escolhido continua vendo o MINIMOOG (o primeiro que bate).
	{n: "VOYAGER", e: 0, f: 2, flt: 1, b: [
		["OSCILLATORS", [["wave", "WAVE"], ["ctrl", "WAVE MOD"], ["pitch", "OCTAVE"], ["oenv", "PITCH ENV"], ["analog", "DRIFT"]], "osc"],
		["MIXER (OSC 2 / NOISE)", [["o2lvl", "OSC 2"], ["o2wave", "OSC 2 WAVE"], ["o2pitch", "OSC 2 OCT"], ["o2det", "OSC 2 FREQ"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KB CONTROL"]], "flt"],
		["DUAL FILTER (HP)", [["hpc", "HP CUTOFF"]], "hpf"],
		["FILTER ENVELOPE", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["AMPLITUDE ENVELOPE", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MOD BUSSES (LFO)", [["lshape", "SOURCE"], ["lrate", "LFO RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["GLIDE / KEYBOARD", [["glide", "GLIDE"], ["voice", "MODE"], ["prio", "PRIORITY"]], "voz"],
		["VELOCITY", [["velf", "FILTER"], ["vela", "AMP"]], "toque"]]},
	{n: "SUB 37", e: 0, f: 2, flt: 1, b: [
		["OSCILLATORS", [["wave", "WAVE"], ["ctrl", "WAVE MOD"], ["pitch", "OCTAVE"], ["oenv", "PITCH EG"], ["analog", "DRIFT"]], "osc"],
		["MIXER", [["o2lvl", "OSC 2"], ["o2wave", "OSC 2 WAVE"], ["o2pitch", "OSC 2 OCT"], ["o2det", "OSC 2 BEAT"], ["sub", "SUB OSC"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KB AMT"]], "flt"],
		["FILTER EG", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["AMP EG", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["LFO", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["GLIDE / DUO", [["glide", "GLIDE"], ["gmode", "LEGATO"], ["voice", "MODE"], ["prio", "PRIORITY"]], "voz"]]},
	{n: "TAURUS", e: 0, f: 2, flt: 1, b: [
		["VCO 1", [["wave", "WAVEFORM"], ["pitch", "OCTAVE"], ["analog", "DRIFT"]], "osc"],
		["VCO 2 (BEAT)", [["o2lvl", "VCO 2"], ["o2pitch", "VCO 2 TUNE"], ["o2det", "BEAT"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KBD TRACK"]], "flt"],
		["FILTER CONTOUR", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"]], "fenv"],
		["LOUDNESS CONTOUR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["GLIDE", [["glide", "GLIDE"], ["voice", "MODE"]], "voz"]]},
	{n: "MEMORYMOOG", e: 0, f: 2, flt: 1, b: [
		["OSCILLATORS", [["wave", "WAVE"], ["ctrl", "PW / SYNC"], ["pitch", "OCTAVE"], ["oenv", "POLY MOD"], ["analog", "DRIFT"]], "osc"],
		["MIXER (OSC 2 / NOISE)", [["o2lvl", "OSC 2"], ["o2wave", "OSC 2 WAVE"], ["o2pitch", "OSC 2 OCT"], ["o2det", "OSC 2 FREQ"], ["noise", "NOISE"]], "osc2"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD TRACK"]], "flt"],
		["FILTER CONTOUR", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"], ["fer", "RELEASE"]], "fenv"],
		["LOUDNESS CONTOUR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MODULATION (LFO)", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["VOICE (UNISON)", [["voice", "MODE"], ["glide", "GLIDE"], ["uni", "UNISON"], ["det", "DETUNE"]], "voz"]]},
	{n: "POLYMOOG", e: 15, f: 2, flt: 1, b: [
		["MODES", [["wave", "VOICES"], ["ctrl", "OSC CTRL"], ["pitch", "TUNE"]], "osc"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD TRACK"]], "flt"],
		["VCF CONTOUR", [["feon", "PROPRIO"], ["fea", "ATTACK"], ["fed", "DECAY"], ["fes", "SUSTAIN"]], "fenv"],
		["LOUDNESS CONTOUR", [["att", "ATTACK"], ["dec", "DECAY"], ["sus", "SUSTAIN"], ["rel", "RELEASE"]], "env"],
		["MODULATION (LFO)", [["lshape", "WAVE"], ["lrate", "RATE"], ["lamt", "AMOUNT"], ["ldest", "DEST"]], "lfo"],
		["TOUCH (VELOCITY)", [["velf", "FILTER"], ["vela", "AMP"]], "toque"]]},
	// VCO SUB (motor 21): serra, pulso e sub da mesma fase, filtro IR3109 e o envelope que o LFO pode disparar
	{n: "SH-101", e: 21, f: 6, flt: 1, b: [
		["VCO", [["pitch", "RANGE"], ["ctrl", "PULSE WIDTH"], ["ectrl", "PWM ENV"], ["wave", "SUB OSC"], ["analog", "DRIFT"]], "osc"],
		["SOURCE MIXER", [["vpul", "PULSE"], ["vsaw", "SAW"], ["sub", "SUB OSC"], ["noise", "NOISE"]], "mix"],
		["@F", [["cut", "@C"], ["res", "@R"], ["fenv", "@E"], ["ktrk", "KYBD"]], "flt"],
		["ENV", [["att", "A"], ["dec", "D"], ["sus", "S"], ["rel", "R"], ["ltrig", "LFO TRIG"]], "env"],
		["MODULATOR", [["lshape", "WAVEFORM"], ["lrate", "RATE"], ["lamt", "MOD"], ["ldest", "DEST"]], "lfo"],
		["PORTAMENTO", [["voice", "MODE"], ["glide", "PORTAMENTO"], ["gmode", "AUTO"]], "voz"],
		["ARPEGGIO", [["arp", "MODE"], ["arange", "RANGE"], ["arate", "RATE"], ["async", "NO TEMPO"]], "arp"]]}
];
// FIDELIDADE MOOG (0.57.0), no fim de cada instrumento (os blocos de antes não mudam de número,
// e o EMPRESTAR continua achando os mesmos): o 3º oscilador do Minimoog, do Voyager e do
// Memorymoog, o OVERLOAD do Minimoog e a inclinação da escada com o MULTIDRIVE do Sub 37
if (isDefined(KVP["Osc3Level"]))
{
	for (si in SYN_INST)
	{
		if (si.n == "MINIMOOG")
			si.b.push(["OSC 3 / OVERLOAD", [["o3lvl", "OSC 3"], ["o3wave", "OSC 3 WAVE"], ["o3pitch", "OSC 3 RANGE"], ["o3det", "OSC 3 FREQ"], ["ovl", "OVERLOAD"]], "osc3"]);
		if (si.n == "VOYAGER" || si.n == "MEMORYMOOG")
			si.b.push(["OSC 3", [["o3lvl", "OSC 3"], ["o3wave", "OSC 3 WAVE"], ["o3pitch", "OSC 3 OCT"], ["o3det", "OSC 3 FREQ"]], "osc3"]);
		if (si.n == "SUB 37")
			si.b.push(["FILTER SLOPE / MULTIDRIVE", [["slope", "SLOPE"], ["drive", "MULTIDRIVE"]], "slope"]);
	}
}
// medidas da página do synth (cabem em 1170 x 700 com os knobs da proposta 13)
const var SY_X0 = 28;
const var SY_X1 = 1142;
const var SY_Y0 = 96;
const var SY_BOX_H = 114;
const var SY_ROW = 124;
const var SY_SLOT_W = 551;
const var SY_KC = 72; // coluna mínima de um knob
// estado: instrumento e vagas de cada camada (-1 = vazia; senão instrumento * 16 + bloco)
const var KVSynEdit = Content.addPanel("KVSynEdit", 0, 0);
KVSynEdit.setPosition(0, 0, 1, 1);
KVSynEdit.set("visible", false);
KVSynEdit.set("saveInPreset", true);
const var SYN_ED = {inst: [-1, -1, -1, -1], slots: [[-1, -1], [-1, -1], [-1, -1], [-1, -1]], pick: [-1, -1], opts: [[], []], items: [], vpos: [], dirty: 0, layer: 0};
// valor inicial (o preset, quando tem, troca depois)
KVSynEdit.setValue({inst: [-1, -1, -1, -1], slots: [[-1, -1], [-1, -1], [-1, -1], [-1, -1]]});

// <syn-plan> (o que vai em cada lugar; não mexe em nada, dá para conferir fora do HISE)
// o item aparece neste motor? (FM-X usa os seus; a tabela só nos motores que têm)
inline function synShow(id, om)
{
	if (id == "fmpatch" || id == "fmalg" || id == "fmbright" || id == "fmgrain") return om == 3;
	if (id == "wave") return om != 1 && om != 3;
	if (id == "table") return om == 1 || om == 8 || om == 11 || om == 12 || om == 14;
	if (id == "ctrl" || id == "oenv") return om != 3;
	if (id == "qual") return isDefined(KVP["SynthFilterQuality"]);
	// o 2º oscilador só existe no motor ANALOG; os ajustes dos clássicos não valem no FM-X (DX7)
	if (id == "o2lvl" || id == "o2wave" || id == "o2pitch" || id == "o2det") return om == 0;
	// o sub existe no ANALOG e no VCO SUB, que também tem a serra e o pulso com volume próprio
	if (id == "sub") return om == 0 || om == 21;
	if (id == "o3lvl" || id == "o3wave" || id == "o3pitch" || id == "o3det") return om == 0 && isDefined(KVP["Osc3Level"]);
	if (id == "slope" || id == "ovl") return isDefined(KVP["Osc3Level"]);
	if (id == "vsaw" || id == "vpul") return om == 21 && isDefined(KVP["VcoSawLevel"]);
	if (id == "ltrig") return om != 3 && isDefined(KVP["EnvLfoTrigOn"]);
	if (isDefined(SYN_IT[id]) && isDefined(SYN_IT[id].c)) return om != 3;
	return true;
}
inline function synTitle(t, ft) { return t == "@F" ? FILTER_MODEL[ft][0] : t; }
inline function synLabel(t, ft)
{
	if (t == "@C") return FILTER_MODEL[ft][1];
	if (t == "@R") return FILTER_MODEL[ft][2];
	if (t == "@E") return FILTER_MODEL[ft][3];
	return t;
}
inline function synSlotBlock(code) { return SYN_INST[Math.floor(code / 16)].b[code % 16]; }
inline function synHasKind(ci, kind)
{
	local r = false;
	for (b in SYN_INST[ci].b) if (b[2] == kind) r = true;
	return r;
}
// blocos que podem ser emprestados para a vaga s: de outro instrumento, de um tipo que a página não
// tem, ou o oscilador / filtro de outro modelo (um de cada nas duas vagas). Cada filtro, motor ou
// tipo de bloco aparece uma vez só (o primeiro instrumento que tem), para a lista ficar curta.
inline function synOptions(ci, slots, s)
{
	local list = [];
	local seen = {};
	local j = 0;
	local k = 0;
	local other = slots[1 - s] >= 0 ? synSlotBlock(slots[1 - s])[2] : "";
	for (j = 1; j < SYN_INST.length; j++)
	{
		if (j != ci)
		{
			for (k = 0; k < SYN_INST[j].b.length; k++)
			{
				local kind = SYN_INST[j].b[k][2];
				local ok = false;
				if (kind == "flt") ok = SYN_INST[j].f != SYN_INST[ci].f || SYN_INST[ci].flt == 0;
				else if (kind == "osc") ok = SYN_INST[j].e != SYN_INST[ci].e;
				else ok = !synHasKind(ci, kind);
				local key = kind == "flt" ? "f" + SYN_INST[j].f : (kind == "osc" ? "e" + SYN_INST[j].e : kind);
				if (ok && kind != other)
				{
					if (!isDefined(seen[key]))
					{
						seen[key] = list.length;
						list.push(j * 16 + k);
					}
					// do mesmo tipo, fica o bloco mais completo (o HPF do CS-80 tem ressonância)
					else if (kind != "flt" && kind != "osc" && SYN_INST[j].b[k][1].length > synSlotBlock(list[seen[key]])[1].length)
						list[seen[key]] = j * 16 + k;
				}
			}
		}
	}
	return list;
}
inline function synOptionText(code)
{
	local src = SYN_INST[Math.floor(code / 16)];
	local b = synSlotBlock(code);
	return src.n + "  -  " + (b[2] == "flt" ? FILTER_MODEL[src.f][0] : b[0]);
}
// monta a página: caixas [x, y, larg, alt, título, estilo, extra] (estilo 0 normal, 1 emprestado,
// 2 vaga vazia, 3 trocado, 4 escolhendo) e knobs [item, nome, x, y]
// é de escolha (visor preto) ou contínuo (knob)?
inline function synTipo(id)
{
	local it = SYN_IT[id];
	return (isDefined(it.e) && isDefined(it.e.list)) || (isDefined(it.f) && it.f != "ctrl") ? 1 : 0;
}
inline function synPlan(ci, om, ft, slots, pick, opts)
{
	local plan = {boxes: [], knobs: [], slotY: -1, rows: 0};
	local bl = [];
	local y = SY_Y0;
	local s = 0;
	local j = 0;
	local swapped = {"osc": "", "flt": ""};
	for (s = 0; s < 2; s++)
		if (ci > 0 && slots[s] >= 0)
		{
			local k0 = synSlotBlock(slots[s])[2];
			if (k0 == "osc" || k0 == "flt") swapped[k0] = SYN_INST[Math.floor(slots[s] / 16)].n;
		}
	for (b in SYN_INST[ci].b)
	{
		local vis = [];
		for (it in b[1]) if (synShow(it[0], om)) vis.push(it);
		local sw = (b[2] == "osc" || b[2] == "flt") ? swapped[b[2]] : "";
		if (vis.length > 0)
		{
			local tipos = [];
			for (it in vis) tipos.push(sw != "" ? 0 : synTipo(it[0]));
			if (sw != "") while (tipos.length < 3) tipos.push(0);
			bl.push({cols: [], tipos: tipos, w: 0, row: 0, x: 0, vis: sw != "" ? [] : vis,
				box: sw != "" ? [synTitle(b[0], b[2] == "flt" ? SYN_INST[ci].f : ft), 3, "TROCADO PELO DO " + sw] : [synTitle(b[0], ft), 0, ""]});
		}
	}
	// com as vagas embaixo cabem 3 fileiras: se passar, aperta as colunas (knob, visor)
	for (m in [[SY_KC, ED_SEL_W], [68, 122], [64, 108]])
		if (plan.rows == 0 || (ci > 0 && plan.rows > 3))
		{
			for (b in bl) b.cols = edCols(b.tipos, m[0], m[1]);
			plan.rows = edFlow(bl, SY_X0, SY_X1);
		}
	// LIVRE não tem as vagas embaixo: com até 4 fileiras cabem knobs maiores
	local alta = ci == 0 ? (plan.rows <= 3 ? 150 : 124) : SY_BOX_H;
	plan.ks = alta == 150 ? 60 : EK_SIZE;
	for (b in bl)
	{
		y = SY_Y0 + b.row * (alta + 10);
		plan.boxes.push([b.x, y, b.w, alta, b.box[0], b.box[1], b.box[2]]);
		local cel = edCells(b.cols, b.x, y, alta, plan.ks, 14, b.vis.length);
		for (j = 0; j < b.vis.length; j++) plan.knobs.push([b.vis[j][0], synLabel(b.vis[j][1], ft), cel[j]]);
	}
	if (ci == 0) return plan;
	// as duas vagas do EMPRESTAR, numa fileira embaixo
	y = SY_Y0 + plan.rows * SY_ROW;
	plan.slotY = y;
	for (s = 0; s < 2; s++)
	{
		local sx = SY_X0 + s * (SY_SLOT_W + 12);
		if (slots[s] >= 0)
		{
			local src = SYN_INST[Math.floor(slots[s] / 16)];
			local sb = synSlotBlock(slots[s]);
			plan.boxes.push([sx, y, SY_SLOT_W, SY_BOX_H, synTitle(sb[0], ft), 1, "EMPRESTADO DO " + src.n]);
			local vs = [];
			local ts = [];
			for (it in sb[1]) if (synShow(it[0], om)) { vs.push(it); ts.push(synTipo(it[0])); }
			local cs = edCols(ts, SY_KC, ED_SEL_W);
			// a caixa é fixa: a sobra (ou a falta) é dividida entre as colunas
			local dif = cs.length > 0 ? Math.min(56, Math.floor((SY_SLOT_W - edSoma(cs)) / cs.length)) : 0;
			for (c in cs) c[1] = c[1] + dif;
			local ce = edCells(cs, sx, y, SY_BOX_H, EK_SIZE, 14, vs.length);
			for (j = 0; j < vs.length; j++) plan.knobs.push([vs[j][0], synLabel(vs[j][1], ft), ce[j]]);
		}
		else if (pick[s] >= 0 && opts[s].length > 0)
			plan.boxes.push([sx, y, SY_SLOT_W, SY_BOX_H, "EMPRESTAR: ESCOLHA O BLOCO", 4, synOptionText(opts[s][pick[s]])]);
		else
			plan.boxes.push([sx, y, SY_SLOT_W, SY_BOX_H, "VAGA " + (s + 1), 2, ""]);
	}
	return plan;
}
// </syn-plan>

// botões da página do synth: instrumento < >, SAIDA, e os de cada vaga
const var InstPrev = makeEditButtonIn("InstPrev", "<", 798, 36, 32, 30);
const var InstNext = makeEditButtonIn("InstNext", ">", 1110, 36, 32, 30);
const var SaidaBtn = makeEditButtonIn("SaidaBtn", "SAIDA / AMP / VOCODER", 514, 642, 230, 36);
// CLASSICOS: a página dos ajustes que os synths de época têm a mais (no alto, antes do INSTRUMENTO)
const var ClassicBtn = makeEditButtonIn("ClassicBtn", "CLASSICOS: ENV FILTRO / OSC 2 / ANEL", 470, 36, 316, 30);
// MORPH / ARPEJO: a roda, o aftertouch e o pedal movendo vários ajustes; arpejo no TEMPO
const var MorphBtn = makeEditButtonIn("MorphBtn", "MORPH / ARPEJO", 756, 642, 200, 36);
// abre a tela BOUTIQUE (o clique é ligado no KVBoutiqueTela.js); lugar e largura no editFooter
const var BqOpenBtn = makeEditButtonIn("BqOpenBtn", "ABRIR BOUTIQUE", 514, 642, 280, 36);
const var SY_ADD = [];
const var SY_PREV = [];
const var SY_NEXT = [];
const var SY_PUT = [];
const var SY_CANCEL = [];
const var SY_DEL = [];
for (i = 0; i < 2; i++)
{
	SY_ADD.push(makeEditButtonIn("SlotAdd" + i, "+ EMPRESTAR UM BLOCO DE OUTRO INSTRUMENTO", 0, 0, 10, 10));
	SY_PREV.push(makeEditButtonIn("SlotPrev" + i, "<", 0, 0, 10, 10));
	SY_NEXT.push(makeEditButtonIn("SlotNext" + i, ">", 0, 0, 10, 10));
	SY_PUT.push(makeEditButtonIn("SlotPut" + i, "COLOCAR", 0, 0, 10, 10));
	SY_CANCEL.push(makeEditButtonIn("SlotCancel" + i, "CANCELAR", 0, 0, 10, 10));
	SY_DEL.push(makeEditButtonIn("SlotDel" + i, "TIRAR", 0, 0, 10, 10));
}
inline function synHideExtra()
{
	local i = 0;
	for (i = 0; i < 2; i++)
	{
		SY_ADD[i].set("visible", false);
		SY_PREV[i].set("visible", false);
		SY_NEXT[i].set("visible", false);
		SY_PUT[i].set("visible", false);
		SY_CANCEL[i].set("visible", false);
		SY_DEL[i].set("visible", false);
	}
}
synHideExtra();
InstPrev.set("visible", false);
InstNext.set("visible", false);
SaidaBtn.set("visible", false);
ClassicBtn.set("visible", false);
MorphBtn.set("visible", false);

inline function synSave() { KVSynEdit.setValue({inst: SYN_ED.inst, slots: SYN_ED.slots}); }
inline function synLoad()
{
	local v = KVSynEdit.getValue();
	local i = 0;
	if (isDefined(v.inst) && isDefined(v.slots))
		for (i = 0; i < 4; i++)
		{
			SYN_ED.inst[i] = v.inst[i];
			SYN_ED.slots[i] = [v.slots[i][0], v.slots[i][1]];
		}
}
inline function synSlotsUsed(l) { return SYN_ED.slots[l][0] >= 0 || SYN_ED.slots[l][1] >= 0; }
// instrumento da camada: o escolhido; sem escolha (ou se o motor/filtro mudou pelo painel), o que bate
inline function synDetect()
{
	local l = LAYER.syn;
	local om = Math.round(kvGet("OscMode"));
	local ft = Math.round(kvGet("FilterType"));
	local ci = SYN_ED.inst[l];
	local j = 0;
	if (ci > 0 && !synSlotsUsed(l) && (SYN_INST[ci].e != om || SYN_INST[ci].f != ft)) ci = -1;
	if (ci < 0)
	{
		ci = 0;
		for (j = SYN_INST.length - 1; j > 0; j--) if (SYN_INST[j].e == om && SYN_INST[j].f == ft) ci = j;
		SYN_ED.inst[l] = ci;
		SYN_ED.slots[l] = [-1, -1];
	}
	return ci;
}
inline function synHybrid(l)
{
	local ci = SYN_ED.inst[l];
	if (ci <= 0) return false;
	return synSlotsUsed(l) || Math.round(kvGet("OscMode")) != SYN_INST[ci].e || Math.round(kvGet("FilterType")) != SYN_INST[ci].f;
}
// visor de cada knob
inline function synFmt(it, v)
{
	local om = Math.round(kvGet("OscMode"));
	local f = isDefined(it.f) ? it.f : "";
	local i = Math.round(v);
	if (f == "wave")
	{
		if (om == 0) return LISTS.wave[i];
		if (isDefined(LISTS["sub" + om])) return LISTS["sub" + om][i];
		return fmtNum(i + 1, 0);
	}
	if (f == "table") return om == 1 ? wavetableName(i) : fmtNum(i + 1, 0);
	if (f == "ctrl") return om == 0 ? SYN_CTRL[Math.round(kvGet("Waveform"))] + " " + fmtTen(v) : fmtTen(v);
	if (f == "fmpatch") return i < FM_NAMES.length ? FM_NAMES[i] : "Voz " + fmtNum(i + 1, 0);
	if (f == "fmalg") return i == 0 ? "DA VOZ" : fmtNum(i, 0); // 0 = o algoritmo da voz; 1..88 = o número
	return formatValue(it.e, v);
}
inline function synVals()
{
	local vals = [];
	local i = 0;
	for (i = 0; i < SYN_ED.items.length; i++)
	{
		local it = SYN_IT[SYN_ED.items[i]];
		if (SYN_ED.vpos[i][2] > 0) vals.push([SYN_ED.vpos[i][0], SYN_ED.vpos[i][1], SYN_ED.vpos[i][2], synFmt(it, kvGet(it.p))]);
	}
	EditPanel.data.vals = vals;
}
inline function synHeader()
{
	local l = LAYER.syn;
	local ci = SYN_ED.inst[l];
	EditPanel.data.title = "SYNTH  -  CAMADA " + LAYER_ABC[l];
	EditPanel.data.sub = "Motor " + LISTS.osc[Math.round(kvGet("OscMode"))] + " + filtro " + LISTS.filter[Math.round(kvGet("FilterType"))] + (ci > 0 ? ". Embaixo: EMPRESTAR um bloco de outro instrumento." : ". LIVRE: ajustes basicos; mais ajustes em CLASSICOS.");
	EditPanel.data.head = {inst: SYN_INST[ci].n, hybrid: synHybrid(l)};
}
// põe os knobs e os botões das vagas no lugar
inline function synLayout()
{
	local l = LAYER.syn;
	local ci = SYN_ED.inst[l];
	local om = Math.round(kvGet("OscMode"));
	local ft = Math.round(kvGet("FilterType"));
	local s = 0;
	local idx = 0;
	for (kk in EDIT_KNOBS) kk.set("visible", false);
	edSelsSome();
	synHideExtra();
	SYN_ED.layer = l;
	for (s = 0; s < 2; s++)
	{
		SYN_ED.opts[s] = ci > 0 && SYN_ED.slots[l][s] < 0 ? synOptions(ci, SYN_ED.slots[l], s) : [];
		if (SYN_ED.pick[s] >= SYN_ED.opts[s].length) SYN_ED.pick[s] = -1;
	}
	local plan = synPlan(ci, om, ft, SYN_ED.slots[l], SYN_ED.pick, SYN_ED.opts);
	local labels = [];
	SYN_ED.items = [];
	SYN_ED.vpos = [];
	for (e in plan.knobs)
	{
		if (idx < EDIT_KNOBS.length)
		{
			local it = SYN_IT[e[0]];
			local k = EDIT_KNOBS[idx];
			local r = KVP_RANGE[KVP[it.p]];
			k.set("min", r[0]);
			k.set("max", r[1]);
			k.set("defaultValue", r[2]);
			k.set("stepSize", isDefined(it.s) ? it.s : ((r[1] - r[0]) > 20 ? 1 : 0.01));
			k.set("middlePosition", isDefined(it.m) ? it.m : (r[0] + r[1]) / 2);
			local ce = e[2];
			k.setValue(kvGet(it.p));
			SYN_ED.items.push(e[0]);
			if (ce[7] == 1)
			{
				edSelPlace(k, e[1], isDefined(it.e) && isDefined(it.e.list) && it.e.list == "onoff", ce[0], ce[1], ce[2], ce[3]);
				SYN_ED.vpos.push([0, 0, 0]);
				labels.push([ce[4], ce[5], ce[6], e[1], 14]);
			}
			else
			{
				knobTamanho(k, ce[0], ce[1], ce[2], TIRA56);
				k.set("visible", true);
				labels.push([ce[4], ce[5], ce[6], e[1], 14]);
				SYN_ED.vpos.push([ce[4] + (ce[6] - Math.min(ce[6] - 2, 84)) / 2, ce[5] + 15, Math.min(ce[6] - 2, 84)]);
			}
			idx++;
		}
	}
	// botões das vagas
	for (b in plan.boxes)
	{
		s = b[0] > SY_X0 + 100 ? 1 : 0;
		if (b[5] == 1)
		{
			SY_DEL[s].setPosition(b[0] + b[2] - 90, b[1] + 3, 80, 20);
			SY_DEL[s].set("visible", true);
		}
		else if (b[5] == 2)
		{
			SY_ADD[s].setPosition(b[0] + 20, b[1] + 30, b[2] - 40, 64);
			SY_ADD[s].set("visible", SYN_ED.opts[s].length > 0);
			if (SYN_ED.opts[s].length == 0) b[6] = "NADA PARA EMPRESTAR AQUI";
		}
		else if (b[5] == 4)
		{
			SY_PREV[s].setPosition(b[0] + 16, b[1] + 32, 34, 30);
			SY_NEXT[s].setPosition(b[0] + b[2] - 50, b[1] + 32, 34, 30);
			SY_PUT[s].setPosition(b[0] + b[2] / 2 - 110, b[1] + 72, 104, 28);
			SY_CANCEL[s].setPosition(b[0] + b[2] / 2 + 6, b[1] + 72, 104, 28);
			SY_PREV[s].set("visible", true);
			SY_NEXT[s].set("visible", true);
			SY_PUT[s].set("visible", true);
			SY_CANCEL[s].set("visible", true);
		}
	}
	EditPanel.data.boxes = plan.boxes;
	EditPanel.data.labels = labels;
	synVals();
	synHeader();
}
inline function synOpen()
{
	synLoad();
	SYN_ED.pick[0] = -1;
	SYN_ED.pick[1] = -1;
	synDetect();
	synLayout();
}
inline function synRefresh()
{
	synLayout();
	EditPanel.repaint();
}
// escolher o instrumento: põe o motor e o filtro dele e esvazia as vagas
// valor "original" de um ajuste no instrumento (SYN_INST_DEF) ou o padrão do motor
inline function synDefault(p, name)
{
	if (isDefined(SYN_INST_DEF[name]) && isDefined(SYN_INST_DEF[name][p])) return SYN_INST_DEF[name][p];
	return KVP_RANGE[KVP[p]][2];
}
inline function synInstDefaults(ci)
{
	if (ci <= 0 || !isDefined(SYN_INST_DEF[SYN_INST[ci].n])) return;
	local d = SYN_INST_DEF[SYN_INST[ci].n];
	for (pn in ["NotePrioMode", "VelAmp", "VelFilter", "GlideMode"]) if (isDefined(d[pn])) kvSet(pn, d[pn]);
}
// o LFO TRIG (SH-101) desliga ao escolher um instrumento que não mostra o ajuste: senão o som ficaria
// picotado pelo LFO sem nada na página dizendo por quê
inline function synInstLfoTrig(ci)
{
	local tem = false;
	if (!isDefined(KVP["EnvLfoTrigOn"])) return;
	for (b in SYN_INST[ci].b) for (it in b[1]) if (it[0] == "ltrig") tem = true;
	if (!tem) kvSet("EnvLfoTrigOn", 0);
}
inline function synSetInst(ci)
{
	local l = LAYER.syn;
	SYN_ED.inst[l] = ci;
	SYN_ED.slots[l] = [-1, -1];
	SYN_ED.pick[0] = -1;
	SYN_ED.pick[1] = -1;
	if (ci > 0)
	{
		kvSet("OscMode", SYN_INST[ci].e);
		kvSet("FilterType", SYN_INST[ci].f);
		kvSet("FilterOn", SYN_INST[ci].flt);
		synInstDefaults(ci);
		synInstLfoTrig(ci);
		syncSynthPanel();
	}
	synSave();
	synRefresh();
}
// instrumento pelo nome (o i dos sons): -1 quando não existe
inline function synInstFind(nome)
{
	local j = 0;
	for (j = 1; j < SYN_INST.length; j++) if (SYN_INST[j].n == nome) return j;
	return -1;
}
// o som escolhido já pôs os valores; aqui só a página do EDITAR muda para o instrumento dele
inline function synInstBySound(nome)
{
	local ci = synInstFind(nome);
	if (ci < 0) return;
	SYN_ED.inst[LAYER.syn] = ci;
	SYN_ED.slots[LAYER.syn] = [-1, -1];
	SYN_ED.pick[0] = -1;
	SYN_ED.pick[1] = -1;
	synSave();
}
// nome do instrumento da camada para gravar junto com o som ("" = LIVRE ou misturado)
inline function synInstNameNow()
{
	local ci = SYN_ED.inst[LAYER.syn];
	if (ci <= 0 || synHybrid(LAYER.syn)) return "";
	return SYN_INST[ci].n;
}
HOOK.synInst = function(nome) { synInstBySound(nome); };
HOOK.synInstName = function() { return synInstNameNow(); };
inline function onInstStep(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	local n = SYN_INST.length;
	local d = component == InstNext ? 1 : n - 1;
	synSetInst((SYN_ED.inst[LAYER.syn] + d) % n);
}
InstPrev.setControlCallback(onInstStep);
InstNext.setControlCallback(onInstStep);
// EMPRESTAR: + abre a escolha, < > trocam, COLOCAR põe, CANCELAR fecha, TIRAR devolve o original
inline function synPut(s, code)
{
	local l = LAYER.syn;
	local src = SYN_INST[Math.floor(code / 16)];
	local kind = synSlotBlock(code)[2];
	SYN_ED.slots[l][s] = code;
	if (kind == "osc") kvSet("OscMode", src.e);
	if (kind == "flt") { kvSet("FilterType", src.f); kvSet("FilterOn", 1); }
	syncSynthPanel();
}
inline function synTake(s)
{
	local l = LAYER.syn;
	local cur = SYN_INST[SYN_ED.inst[l]];
	local code = SYN_ED.slots[l][s];
	local kind = synSlotBlock(code)[2];
	SYN_ED.slots[l][s] = -1;
	if (kind == "osc") kvSet("OscMode", cur.e);
	if (kind == "flt") { kvSet("FilterType", cur.f); kvSet("FilterOn", cur.flt); }
	if (isDefined(SYN_EXTRA_KIND[kind]))
	{
		// bloco que o instrumento não tem: volta ao neutro, a não ser que a página também mostre o ajuste
		local keep = {};
		for (b in cur.b) for (it in b[1]) keep[it[0]] = 1;
		for (it in synSlotBlock(code)[1])
			if (!isDefined(keep[it[0]])) kvSet(SYN_IT[it[0]].p, synDefault(SYN_IT[it[0]].p, cur.n));
	}
	syncSynthPanel();
}
inline function onSlotButton(component, value)
{
	if (value < 0.5 || editPage != "synth") return;
	local s = 0;
	for (s = 0; s < 2; s++)
	{
		local n = SYN_ED.opts[s].length;
		if (component == SY_ADD[s] && n > 0) SYN_ED.pick[s] = 0;
		else if (component == SY_PREV[s] && n > 0) SYN_ED.pick[s] = (SYN_ED.pick[s] + n - 1) % n;
		else if (component == SY_NEXT[s] && n > 0) SYN_ED.pick[s] = (SYN_ED.pick[s] + 1) % n;
		else if (component == SY_CANCEL[s]) SYN_ED.pick[s] = -1;
		else if (component == SY_PUT[s] && SYN_ED.pick[s] >= 0 && n > 0)
		{
			synPut(s, SYN_ED.opts[s][SYN_ED.pick[s]]);
			SYN_ED.pick[s] = -1;
			synSave();
		}
		else if (component == SY_DEL[s] && SYN_ED.slots[LAYER.syn][s] >= 0)
		{
			synTake(s);
			synSave();
		}
	}
	synRefresh();
}
for (i = 0; i < 2; i++)
{
	SY_ADD[i].setControlCallback(onSlotButton);
	SY_PREV[i].setControlCallback(onSlotButton);
	SY_NEXT[i].setControlCallback(onSlotButton);
	SY_PUT[i].setControlCallback(onSlotButton);
	SY_CANCEL[i].setControlCallback(onSlotButton);
	SY_DEL[i].setControlCallback(onSlotButton);
}
// knob da página do synth
inline function synKnob(i, value)
{
	if (i < 0 || i >= SYN_ED.items.length) return;
	local it = SYN_IT[SYN_ED.items[i]];
	kvSet(it.p, value);
	if (it.y >= 1) syncSynthPanel();
	if (it.y == 2) SYN_ED.dirty = 1;
	synVals();
	synHeader();
	EditPanel.repaint();
}
// RESTAURAR ORIGINAL na página do synth: volta os ajustes, mas mantém o instrumento (motor e filtro)
inline function synRestore()
{
	for (id in SYN_ED.items)
	{
		local p = SYN_IT[id].p;
		if (p != "OscMode" && p != "FilterType" && p != "FilterOn") kvSet(p, KVP_RANGE[KVP[p]][2]);
	}
	synInstDefaults(SYN_ED.inst[LAYER.syn]);
	syncSynthPanel();
}

inline function ampSection() { return EDIT_AMP_SEC[editPage]; }
inline function ampPresetCount() { return AMP_FACTORY.length + AMP_USER.length; }
inline function ampPreset(i) { return i < AMP_FACTORY.length ? AMP_FACTORY[i] : AMP_USER[i - AMP_FACTORY.length]; }
// posição do preset igual ao que está valendo na seção (-1 = ajuste livre): cada seção tem o seu
inline function ampFind(s)
{
	local i = 0;
	local k = 0;
	local j = 0;
	local igual = true;
	local n = ampPresetCount();
	for (k = 0; k < n; k++)
	{
		// começa pelo último escolhido: dois presets podem ter os mesmos valores
		i = (ampPresetIndex + k) % n;
		igual = true;
		for (j = 0; j < AMP_FIELDS.length; j++)
			if (igual && Math.abs(kvGet(s + AMP_FIELDS[j][0]) - ampPreset(i).v[j]) > 0.002) igual = false;
		if (igual) return i;
	}
	return -1;
}
// linha do AMP: preset e os nomes do que está escolhido (os botões TIPO giram por número)
inline function ampInfo()
{
	if (!isDefined(EDIT_AMP_SEC[editPage])) { EditPanel.data.ampLine = ""; return; }
	local s = ampSection();
	local on = kvGet(s + "RigOn") > 0.5 ? "" : "  (DESLIGADO)";
	local ip = ampFind(s);
	if (ip >= 0) ampPresetIndex = ip;
	EditPanel.data.ampLine = (ip >= 0 ? ampPreset(ip).nome : "Ajuste livre") + (ip == 0 ? "" : on);
}
inline function ampRefreshKnobs()
{
	local s = ampSection();
	local i = 0;
	for (i = 0; i < AMP_FIELDS.length; i++) AMP_KNOBS[i].setValue(kvGet(s + AMP_FIELDS[i][0]));
	ampInfo();
	edVals();
	EditPanel.repaint();
	for (q in ED_SELS) if (q.get("visible")) q.repaint();
}
inline function ampApplyPreset(i)
{
	local s = ampSection();
	local p = ampPreset(i);
	local j = 0;
	for (j = 0; j < AMP_FIELDS.length; j++) kvSet(s + AMP_FIELDS[j][0], p.v[j]);
	ampRefreshKnobs();
}
inline function onAmpStep(component, value)
{
	if (value < 0.5 || !isDefined(EDIT_AMP_SEC[editPage])) return;
	local n = ampPresetCount();
	ampPresetIndex = (ampPresetIndex + (component == AmpNext ? 1 : n - 1)) % n;
	ampApplyPreset(ampPresetIndex);
}
AmpPrev.setControlCallback(onAmpStep);
AmpNext.setControlCallback(onAmpStep);
// salva o ajuste atual como preset do usuário (kvnord\amp-presets.json)
inline function onAmpSave(component, value)
{
	if (value < 0.5 || !isDefined(EDIT_AMP_SEC[editPage])) return;
	local s = ampSection();
	local v = [];
	for (f in AMP_FIELDS) v.push(kvGet(s + f[0]));
	AMP_USER.push({nome: "Meu preset " + (AMP_USER.length + 1), v: v});
	if (!AMP_USER_FILE.writeObject({lista: AMP_USER}))
	{
		AMP_USER.removeElement(AMP_USER.length - 1);
		EditPanel.data.info = "NAO GRAVOU: confira o disco";
		EditPanel.repaint();
		return;
	}
	ampPresetIndex = ampPresetCount() - 1;
	ampInfo();
	EditPanel.repaint();
}
AmpSave.setControlCallback(onAmpSave);
inline function onAmpKnob(component, value)
{
	local i = AMP_KNOBS.indexOf(component);
	if (i < 0 || !isDefined(EDIT_AMP_SEC[editPage])) return;
	kvSet(ampSection() + AMP_FIELDS[i][0], value);
	ampInfo();
	edVals();
	EditPanel.repaint();
}
for (k in AMP_KNOBS) k.setControlCallback(onAmpKnob);

