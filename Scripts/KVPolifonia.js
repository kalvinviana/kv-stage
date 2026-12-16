// KV Stage – polifonia e cortes suaves do piano.
// Incluído pelo Interface.js. Os callbacks do Interface chamam kvPolyNoteOn / kvPolyNoteOff / kvPolyController.
//
// Ideia: o HISE, ao chegar no limite de vozes, corta sempre a nota mais antiga, às vezes o baixo que você
// está segurando. Aqui o KV Stage escolhe antes quem sai e tira a nota com um fade curto:
//   1. primeiro as caudas (teclas já soltas, soando pelo pedal ou pelo fim natural da nota), mais antigas antes;
//   2. só se não houver cauda, uma tecla segurada, poupando a nota mais grave e a mais recente.
// A mesma tecla tocada de novo mantém no máximo 2 vozes; a mais antiga sai com fade (como num piano real).

const var KV_POLY_SLOTS = 256;      // tamanho fixo das listas (sem alocar memória durante o som)
const var KV_POLY_SOFT = 96;        // a partir daqui o KV Stage começa a tirar notas com fade
const var KV_POLY_HARD = 128;       // limite do sampler (o HISE corta seco acima disso; não deve chegar)
const var KV_FADE_MS = 60;          // duração do fade de uma nota retirada
const var KV_STEAL_FADE_MS = 40;    // fade que o próprio HISE usa se tiver de cortar
const var KV_TAIL_S = 6.0;          // depois de solta (sem pedal), a nota conta como viva por até 6 s
const var KV_MAX_PER_KEY = 2;       // vozes da mesma tecla ao mesmo tempo

const var kvId = [];
const var kvNote = [];
const var kvStart = [];
const var kvDown = [];
const var kvRel = [];               // -1 = ainda segurada ou presa pelo pedal; >= 0 = hora em que foi solta
reg kvPedal = false;

for (i = 0; i < KV_POLY_SLOTS; i++)
{
	kvId.push(0);
	kvNote.push(0);
	kvStart.push(0.0);
	kvDown.push(false);
	kvRel.push(-1.0);
}

// limites e cortes do sampler do piano
const var kvPianoSampler = Synth.getChildSynth("Sampler1");
kvPianoSampler.setAttribute(2, KV_POLY_HARD);       // VoiceLimit
kvPianoSampler.setAttribute(3, KV_STEAL_FADE_MS);   // KillFadeTime
kvPianoSampler.setAttribute(6, KV_POLY_HARD);       // VoiceAmount
kvPianoSampler.setAttribute(8, 3);                  // RepeatMode = KillSecondOldestNote (reserva)

inline function kvFree(s)
{
	kvId[s] = 0;
	kvDown[s] = false;
	kvRel[s] = -1.0;
}

inline function kvFadeOut(s)
{
	if (kvId[s] > 0)
		Synth.addVolumeFade(kvId[s], KV_FADE_MS, -100);
	kvFree(s);
}

// libera notas que já terminaram sozinhas e conta as vivas
inline function kvCleanupAndCount(now)
{
	local s = 0;
	local n = 0;
	for (s = 0; s < KV_POLY_SLOTS; s++)
	{
		if (kvId[s] == 0) continue;
		if (!kvDown[s] && kvRel[s] >= 0 && (now - kvRel[s]) > KV_TAIL_S)
		{
			kvFree(s);
			continue;
		}
		n++;
	}
	return n;
}

// escolhe e retira uma nota; devolve false se não havia nenhuma
inline function kvStealOne()
{
	local s = 0;
	local best = -1;
	// 1. caudas, a mais antiga
	for (s = 0; s < KV_POLY_SLOTS; s++)
	{
		if (kvId[s] == 0 || kvDown[s]) continue;
		if (best == -1 || kvStart[s] < kvStart[best]) best = s;
	}
	if (best == -1)
	{
		// 2. teclas seguradas, poupando a mais grave e a mais recente
		local low = -1;
		local newest = -1;
		for (s = 0; s < KV_POLY_SLOTS; s++)
		{
			if (kvId[s] == 0) continue;
			if (low == -1 || kvNote[s] < kvNote[low]) low = s;
			if (newest == -1 || kvStart[s] > kvStart[newest]) newest = s;
		}
		for (s = 0; s < KV_POLY_SLOTS; s++)
		{
			if (kvId[s] == 0 || s == low || s == newest) continue;
			if (best == -1 || kvStart[s] < kvStart[best]) best = s;
		}
	}
	if (best == -1) return false;
	kvFadeOut(best);
	return true;
}

inline function kvPolyNoteOn()
{
	local s = 0;
	Message.makeArtificial();
	local id = Message.getEventId();
	local note = Message.getNoteNumber();
	local now = Engine.getUptime();

	// mesma tecla: no máximo KV_MAX_PER_KEY vozes; a mais antiga sai com fade
	local same = 0;
	local oldestSame = -1;
	for (s = 0; s < KV_POLY_SLOTS; s++)
	{
		if (kvId[s] == 0 || kvNote[s] != note) continue;
		same++;
		if (oldestSame == -1 || kvStart[s] < kvStart[oldestSame]) oldestSame = s;
	}
	if (same >= KV_MAX_PER_KEY && oldestSame != -1)
		kvFadeOut(oldestSame);

	// limite suave
	local alive = kvCleanupAndCount(now);
	while (alive >= KV_POLY_SOFT)
	{
		if (!kvStealOne()) break;
		alive--;
	}

	// guarda a nota nova
	local slot = -1;
	for (s = 0; s < KV_POLY_SLOTS; s++)
	{
		if (kvId[s] == 0) { slot = s; break; }
	}
	if (slot == -1)
	{
		kvStealOne();
		for (s = 0; s < KV_POLY_SLOTS; s++)
		{
			if (kvId[s] == 0) { slot = s; break; }
		}
	}
	if (slot != -1)
	{
		kvId[slot] = id;
		kvNote[slot] = note;
		kvStart[slot] = now;
		kvDown[slot] = true;
		kvRel[slot] = -1.0;
	}
}

inline function kvPolyNoteOff()
{
	local s = 0;
	Message.makeArtificial();
	local note = Message.getNoteNumber();
	local now = Engine.getUptime();
	for (s = 0; s < KV_POLY_SLOTS; s++)
	{
		if (kvId[s] != 0 && kvDown[s] && kvNote[s] == note)
		{
			kvDown[s] = false;
			kvRel[s] = kvPedal ? -1.0 : now;
		}
	}
}

inline function kvPolyController()
{
	local s = 0;
	local isPedal = Message.getControllerNumber() == 64;
	local down = Message.getControllerValue() >= 64;
	if (isPedal && kvPedal && !down)
	{
		// pedal solto: as notas presas por ele começam a terminar agora
		local now = Engine.getUptime();
		for (s = 0; s < KV_POLY_SLOTS; s++)
		{
			if (kvId[s] != 0 && !kvDown[s] && kvRel[s] < 0)
				kvRel[s] = now;
		}
	}
	if (isPedal) kvPedal = down;
}
