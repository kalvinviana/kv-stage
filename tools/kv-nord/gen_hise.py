"""Gera o módulo kv_engine.h (HISE) e o KVParams.js a partir da tabela do motor.
Uso: cargo run --release --bin kv-params > params.json && python3 gen_hise.py params.json <pasta hise>"""
import json, sys, re, os
params = json.load(open(sys.argv[1]))
hise = sys.argv[2]
STEP_RE = re.compile(r'(On|Type|Mode|Model|Fast|Third|Soft|Shape|Dest|Waveform|Wavetable|Unison|Octave|Range|PingPong|Color|Drawbar\d|Variant)$')
def step(p):
    return 1.0 if STEP_RE.search(p['name']) and float(p['min']).is_integer() and float(p['max']).is_integer() else 0.0
N = len(params)
OFF = 2  # 0 = CarregarPiano, 1 = CarregarFM
cases = "\n".join(f"\t\tif constexpr (P == {i+OFF}) set({i}, v);" for i in range(N))
regs = []
for i, p in enumerate(params):
    regs.append(f'\t\t{{ parameter::data p("{p["name"]}", {{ {float(p["min"])}, {float(p["max"])}, {step(p)} }}); registerCallback<{i+OFF}>(p); p.setDefaultValue({float(p["def"])}); data.add(std::move(p)); }}')
defaults = ", ".join(f"{float(p['def'])}f" for p in params)
h = f'''// ============================================================================
// KV Stage – kv_engine: o motor completo (piano, órgão, synth e efeitos) dentro do HISE.
// ARQUIVO GERADO por tools/kv-nord/gen_hise.py a partir da tabela do motor. Não editar à mão.
//
// - O motor fica na kv_nord.dll (pasta C:\\KV\\KVStage), carregada na hora (LoadLibrary).
// - Parâmetro 0 "CarregarPiano": o script grava o caminho do piano em
//   C:\\KV\\KVStage\\kvnord\\piano.txt e muda este parâmetro; o piano abre em segundo plano.
// - Parâmetro 1 "CarregarFM": o script grava a lista de bancos .syx do DX7 (um caminho por linha)
//   em C:\\KV\\KVStage\\kvnord\\fm.txt e muda este parâmetro; os nomes das vozes saem em
//   C:\\KV\\KVStage\\kvnord\\fm-nomes.txt.
// - Parâmetros 2..{N+1}: os parâmetros do motor, com o valor real (Hz, ms, dB...).
// - Parâmetro {N+2} "Visores": o que a tela quer ver ao vivo (0 nada, 1 luzes do STAGE, 10+ visores da
//   BOUTIQUE; ver tools/kv-nord/src/visores.rs). O motor monta um quadro umas 30 vezes por segundo
//   e o nó o entrega ao script pelo DisplayBuffer 0.
// ============================================================================
#pragma once

#include <JuceHeader.h>

// a kv_nord.dll é aberta pelo juce::DynamicLibrary (sem <windows.h>, que conflita com juce::Rectangle)

namespace project
{{
using namespace juce;
using namespace hise;
using namespace scriptnode;

struct KvEngineApi
{{
	using NewFn = void* (*)(double);
	using FreeFn = void (*)(void*);
	using SetFn = void (*)(const void*, uint32_t, float);
	using LoadFn = void (*)(const void*, const char*);
	using NoteOnFn = void (*)(void*, uint8_t, uint8_t);
	using NoteOffFn = void (*)(void*, uint8_t);
	using CcFn = void (*)(void*, uint8_t, uint8_t);
	using BendFn = void (*)(void*, float);
	using ChanFn = void (*)(void*, uint8_t);
	using RenderFn = void (*)(void*, float*, float*, uint32_t);
	using CountFn = uint32_t (*)();
	using FmListFn = int32_t (*)(const void*, const char*, const char*);
	using VisModoFn = void (*)(const void*, uint32_t);
	using VisFn = int32_t (*)(void*, uint32_t, float*, uint32_t);

	NewFn create = nullptr;
	FreeFn destroy = nullptr;
	SetFn setParam = nullptr;
	LoadFn loadPiano = nullptr;
	NoteOnFn noteOn = nullptr;
	NoteOffFn noteOff = nullptr;
	CcFn controller = nullptr;
	BendFn bend = nullptr;
	ChanFn setChannel = nullptr; // opcional (motores antigos não têm)
	RenderFn render = nullptr;
	CountFn count = nullptr;
	FmListFn loadFm = nullptr;
	VisModoFn visModo = nullptr; // opcionais, como o setChannel
	VisFn visores = nullptr;

	bool ok() const
	{{
		return create && destroy && setParam && loadPiano && noteOn && noteOff && controller && bend && render
			&& count && loadFm && count() == {N};
	}}

	static KvEngineApi& get()
	{{
		static KvEngineApi api = open();
		return api;
	}}

	// raiz C:\\KV, ou a da variável de ambiente KV_ROOT (a mesma que o motor usa)
	static File folder() {{ return File(SystemStats::getEnvironmentVariable("KV_ROOT", "C:\\\\KV")).getChildFile("KVStage"); }}

private:
	static KvEngineApi open()
	{{
		KvEngineApi a;
#if JUCE_WINDOWS
		auto dll = folder().getChildFile("kv_nord.dll");
#else
		auto dll = folder().getChildFile("libkv_nord.so"); // só para testar o nó fora do PC
#endif
		auto* h = new juce::DynamicLibrary(); // fica aberta enquanto o programa roda
		if (h->open(dll.getFullPathName()))
		{{
			a.create = (NewFn)h->getFunction("kve_new");
			a.destroy = (FreeFn)h->getFunction("kve_free");
			a.setParam = (SetFn)h->getFunction("kve_set_param");
			a.loadPiano = (LoadFn)h->getFunction("kve_load_piano");
			a.noteOn = (NoteOnFn)h->getFunction("kve_note_on");
			a.noteOff = (NoteOffFn)h->getFunction("kve_note_off");
			a.controller = (CcFn)h->getFunction("kve_controller");
			a.bend = (BendFn)h->getFunction("kve_pitch_bend");
			a.setChannel = (ChanFn)h->getFunction("kve_set_channel");
			// com microfone (VOCODER) quando o motor tem; senão o render comum
			a.render = (RenderFn)h->getFunction("kve_render_input");
			if (a.render == nullptr)
				a.render = (RenderFn)h->getFunction("kve_render");
			a.count = (CountFn)h->getFunction("kve_param_count");
			a.loadFm = (FmListFn)h->getFunction("kve_load_fm_list");
			a.visModo = (VisModoFn)h->getFunction("kve_visores_modo");
			a.visores = (VisFn)h->getFunction("kve_visores");
		}}
		return a;
	}}
}};

template <int NV> struct kv_engine : public data::display_buffer_base<true>
{{
	SNEX_NODE(kv_engine);

	struct MetadataClass
	{{
		SN_NODE_ID("kv_engine");
	}};

	static constexpr bool isModNode() {{ return false; }};
	static constexpr bool isPolyphonic() {{ return NV > 1; }};
	static constexpr bool hasTail() {{ return true; }};
	static constexpr bool isSuspendedOnSilence() {{ return false; }};
	static constexpr int getFixChannelAmount() {{ return 2; }};

	static constexpr int NumTables = 0;
	static constexpr int NumSliderPacks = 0;
	static constexpr int NumAudioFiles = 0;
	static constexpr int NumFilters = 0;
	static constexpr int NumDisplayBuffers = 1;
	static constexpr int TamVisores = 1024; // um quadro (visores::QUADRO)
	static constexpr int NumEngineParams = {N};

	kv_engine()
	{{
		const float d[NumEngineParams] = {{ {defaults} }};
		for (int i = 0; i < NumEngineParams; i++)
			values[i] = d[i];
	}}

	~kv_engine()
	{{
		if (engine != nullptr && KvEngineApi::get().ok())
			KvEngineApi::get().destroy(engine);
	}}

	// tipo comum de DisplayBuffer: o que vem na base (ModPlotter) não aceita menos de 4096 e gira o conteúdo
	struct Quadro {{ static constexpr int PropertyIndex = 0; }};
	void registerPropertyObject(SimpleRingBuffer::Ptr b) override {{ b->template registerPropertyObject<Quadro>(); }}

	void prepare(PrepareSpecs specs) override
	{{
		auto& api = KvEngineApi::get();
		if (!api.ok())
			return;

		if (engine == nullptr || specs.sampleRate != sampleRate)
		{{
			if (engine != nullptr)
				api.destroy(engine);
			sampleRate = specs.sampleRate;
			engine = api.create(sampleRate);
			for (int i = 0; i < NumEngineParams; i++)
				api.setParam(engine, (uint32_t)i, values[i]);
			if (api.visModo != nullptr)
				api.visModo(engine, visModo);
			// motor novo (outra taxa de amostragem): abre de novo tudo o que estava aberto
			for (auto& p : loadedPaths)
				api.loadPiano(engine, p.toRawUTF8());
			if (fmLoaded)
				loadFm();
			// leitura da pasta NORD pedida antes de o motor existir (na abertura do .exe o
			// script pede o SCAN antes do prepare): roda agora, uma vez só
			if (pendingScan.isNotEmpty())
			{{
				api.loadPiano(engine, pendingScan.toRawUTF8());
				pendingScan.clear();
			}}
		}}
	}}

	void reset() {{}}

	void handleHiseEvent(HiseEvent& e)
	{{
		auto& api = KvEngineApi::get();
		if (engine == nullptr || !api.ok())
			return;

		// canal do evento: o motor decide quais seções escutam (MIDI por seção, em SETTINGS)
		if (api.setChannel != nullptr)
			api.setChannel(engine, (uint8_t)e.getChannel());
		if (e.isNoteOn())
			api.noteOn(engine, (uint8_t)e.getNoteNumber(), (uint8_t)e.getVelocity());
		else if (e.isNoteOff())
			api.noteOff(engine, (uint8_t)e.getNoteNumber());
		else if (e.isController())
			api.controller(engine, (uint8_t)e.getControllerNumber(), (uint8_t)e.getControllerValue());
		else if (e.isPitchWheel())
			api.bend(engine, (float)((e.getPitchWheelValue() - 8192) / 8192.0));
		else if (e.isChannelPressure())
			api.controller(engine, 128, (uint8_t)e.getChannelPressureValue()); // aftertouch
	}}

	template <typename T> void process(T& data)
	{{
		auto& api = KvEngineApi::get();
		if (engine == nullptr || !api.ok())
			return;

		auto& fixData = data.template as<ProcessData<2>>();
		float** chans = fixData.getRawDataPointers();
		auto n = (uint32_t)fixData.getNumSamples();
		api.render(engine, chans[0], chans[1], n);

		// quadro novo para a tela: o script deixa o DisplayBuffer com TamVisores, então cada
		// quadro o preenche inteiro e o script lê sempre do começo
		if (api.visores != nullptr && api.visores(engine, n, quadro, TamVisores) != 0)
		{{
			DataReadLock sl(this);
			if (this->rb != nullptr && this->rb->getReadBuffer().getNumSamples() == TamVisores)
			{{
				const float* canais[1] = {{ quadro }};
				this->rb->write(canais, 1, TamVisores);
			}}
		}}
	}}

	template <typename T> void processFrame(T& data) {{}}

	int handleModulation(double& value) {{ return 0; }}

	template <int P> void setParameter(double v)
	{{
		if constexpr (P == 0)
			loadFromFile();
		if constexpr (P == 1)
			loadFm();
{cases}
		if constexpr (P == {N+OFF})
			setVisores(v);
	}}

	void createParameters(ParameterDataList& data)
	{{
		{{ parameter::data p("CarregarPiano", {{ 0.0, 1000.0, 1.0 }}); registerCallback<0>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }}
		{{ parameter::data p("CarregarFM", {{ 0.0, 1000.0, 1.0 }}); registerCallback<1>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }}
{chr(10).join(regs)}
		{{ parameter::data p("Visores", {{ 0.0, 99.0, 1.0 }}); registerCallback<{N+OFF}>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }}
	}}

private:
	void set(int i, double v)
	{{
		values[i] = (float)v;
		auto& api = KvEngineApi::get();
		if (engine != nullptr && api.ok())
			api.setParam(engine, (uint32_t)i, (float)v);
	}}

	void setVisores(double v)
	{{
		visModo = (uint32_t)jmax(0.0, v);
		auto& api = KvEngineApi::get();
		if (engine != nullptr && api.ok() && api.visModo != nullptr)
			api.visModo(engine, visModo);
	}}

	void loadFromFile()
	{{
		auto& api = KvEngineApi::get();
		auto f = KvEngineApi::folder().getChildFile("kvnord").getChildFile("piano.txt");
		auto path = f.loadFileAsString().trim();
		if (path.isEmpty())
			return;
		// guarda o último pedido de cada tipo: piano (caminho puro), camada B ("PB|…"),
		// gravações dos pianos elétricos ("EPn|…") e amostras das camadas do synth ("SLn|…").
		// "SCAN|…" (ler a pasta NORD) não é guardado: roda uma vez só.
		if (!path.startsWith("SCAN|"))
		{{
			auto bar = path.indexOfChar('|');
			auto tag = (bar > 0 && bar <= 4) ? path.substring(0, bar) : String("A");
			auto i = loadedTags.indexOf(tag);
			if (i < 0)
			{{
				loadedTags.add(tag);
				loadedPaths.add(path);
			}}
			else
				loadedPaths.set(i, path);
		}}
		if (engine != nullptr && api.ok())
			api.loadPiano(engine, path.toRawUTF8());
		else if (path.startsWith("SCAN|"))
			pendingScan = path;
	}}

	void loadFm()
	{{
		auto& api = KvEngineApi::get();
		fmLoaded = true;
		if (engine == nullptr || !api.ok())
			return;
		auto dir = KvEngineApi::folder().getChildFile("kvnord");
		auto list = dir.getChildFile("fm.txt").getFullPathName();
		auto names = dir.getChildFile("fm-nomes.txt").getFullPathName();
		api.loadFm(engine, list.toRawUTF8(), names.toRawUTF8());
	}}

	bool fmLoaded = false;
	void* engine = nullptr;
	double sampleRate = 0.0;
	StringArray loadedTags, loadedPaths;
	String pendingScan;
	float values[NumEngineParams];
	uint32_t visModo = 0;
	float quadro[TamVisores] = {{}};
}};
}}
'''
open(os.path.join(hise, 'DspNetworks/ThirdParty/kv_engine.h'), 'w', newline='\r\n').write(h)
js = "// GERADO por tools/kv-nord/gen_hise.py: índice de cada parâmetro no módulo kv_engine\n// (0 = CarregarPiano, 1 = CarregarFM; os do motor começam em 2).\nconst var KVP = {\n"
js += ",\n".join(f'    {p["name"]}: {i+OFF}' for i, p in enumerate(params)) + "\n};\n"
js += f"// o que a tela quer ver ao vivo: depois dos parâmetros do motor (só o nó 0.35.0 em diante tem)\nconst var KVP_VISORES = {N+OFF};\n"
js += "const var KVP_OFFSET = 2;\nconst var KVP_RANGE = [\n    [0, 1000, 0],\n    [0, 1000, 0],\n" + ",\n".join(f'    [{p["min"]}, {p["max"]}, {p["def"]}]' for p in params) + "\n];\n"
# tier de cada parâmetro (Boutique: bolinhas e painel TIER): 0 macro do Stage, 1 painel do Stage,
# 2 só na Boutique, 3 escondido; na mesma ordem do KVP_RANGE (índice = KVP[nome])
TIER_N = {"stage_macro": 0, "stage_visible": 1, "advanced_only": 2, "hidden": 3}
js += "const var KVP_TIER = [3, 3, " + ", ".join(str(TIER_N.get(p.get("tier", "advanced_only"), 2)) for p in params) + "];\n"
open(os.path.join(hise, 'Scripts/KVParams.js'), 'w', newline='\r\n').write(js)
print("ok", N)
