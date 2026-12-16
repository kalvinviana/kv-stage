// ============================================================================
// KV Stage – kv_piano: o motor de piano do ND (biblioteca kv_nord) dentro do HISE.
//
// - Toca os arquivos originais (.npno ou .sfz), sem converter.
// - O piano abre em segundo plano; ao trocar, as notas seguradas terminam no piano antigo.
// - A biblioteca kv_nord.dll é carregada na hora (LoadLibrary), então este módulo não precisa
//   de configuração de compilação extra. Ela fica na pasta do projeto: C:\KV\KVStage\kv_nord.dll
//
// Qual piano abrir: o script do KV Stage grava o caminho do arquivo em
//   C:\KV\KVStage\kvnord\piano.txt
// e muda o parâmetro "Carregar" (qualquer valor novo). O módulo lê o arquivo e abre o piano.
// ============================================================================
#pragma once

#include <JuceHeader.h>

// a kv_nord.dll é aberta pelo juce::DynamicLibrary (sem <windows.h>, que conflita com juce::Rectangle)

namespace project
{
using namespace juce;
using namespace hise;
using namespace scriptnode;

// Funções da kv_nord.dll (ver tools/kv-nord/include/kv_nord.h)
struct KvNordApi
{
	using NewFn = void* (*)(double);
	using FreeFn = void (*)(void*);
	using LoadFn = void (*)(void*, const char*);
	using StatusFn = int32_t (*)(const void*);
	using NoteOnFn = void (*)(void*, uint8_t, uint8_t);
	using NoteOffFn = void (*)(void*, uint8_t);
	using CcFn = void (*)(void*, uint8_t, uint8_t);
	using RenderFn = void (*)(void*, float*, float*, uint32_t);

	NewFn newPiano = nullptr;
	FreeFn freePiano = nullptr;
	LoadFn load = nullptr;
	StatusFn status = nullptr;
	NoteOnFn noteOn = nullptr;
	NoteOffFn noteOff = nullptr;
	CcFn controller = nullptr;
	RenderFn renderAdd = nullptr;

	bool ok() const
	{
		return newPiano && freePiano && load && status && noteOn && noteOff && controller && renderAdd;
	}

	static KvNordApi& get()
	{
		static KvNordApi api = open();
		return api;
	}

	static File folder() { return File("C:\\KV\\KVStage"); }

private:
	static KvNordApi open()
	{
		KvNordApi a;
#if JUCE_WINDOWS
		auto dll = folder().getChildFile("kv_nord.dll");
		auto* h = new juce::DynamicLibrary(); // fica aberta enquanto o programa roda
		if (h->open(dll.getFullPathName()))
		{
			a.newPiano = (NewFn)h->getFunction("kvp_new");
			a.freePiano = (FreeFn)h->getFunction("kvp_free");
			a.load = (LoadFn)h->getFunction("kvp_load");
			a.status = (StatusFn)h->getFunction("kvp_status");
			a.noteOn = (NoteOnFn)h->getFunction("kvp_note_on");
			a.noteOff = (NoteOffFn)h->getFunction("kvp_note_off");
			a.controller = (CcFn)h->getFunction("kvp_controller");
			a.renderAdd = (RenderFn)h->getFunction("kvp_render_add");
		}
#endif
		return a;
	}
};

template <int NV> struct kv_piano : public data::base
{
	SNEX_NODE(kv_piano);

	struct MetadataClass
	{
		SN_NODE_ID("kv_piano");
	};

	static constexpr bool isModNode() { return false; };
	static constexpr bool isPolyphonic() { return NV > 1; };
	static constexpr bool hasTail() { return true; };
	static constexpr bool isSuspendedOnSilence() { return false; };
	static constexpr int getFixChannelAmount() { return 2; };

	static constexpr int NumTables = 0;
	static constexpr int NumSliderPacks = 0;
	static constexpr int NumAudioFiles = 0;
	static constexpr int NumFilters = 0;
	static constexpr int NumDisplayBuffers = 0;

	~kv_piano()
	{
		if (piano != nullptr && KvNordApi::get().ok())
			KvNordApi::get().freePiano(piano);
	}

	void prepare(PrepareSpecs specs)
	{
		auto& api = KvNordApi::get();
		if (!api.ok())
			return;

		if (piano == nullptr || specs.sampleRate != sampleRate)
		{
			if (piano != nullptr)
				api.freePiano(piano);
			sampleRate = specs.sampleRate;
			piano = api.newPiano(sampleRate);
			if (lastPath.isNotEmpty())
				api.load(piano, lastPath.toRawUTF8());
		}
	}

	void reset() {}

	void handleHiseEvent(HiseEvent& e)
	{
		auto& api = KvNordApi::get();
		if (piano == nullptr || !api.ok())
			return;

		if (e.isNoteOn())
			api.noteOn(piano, (uint8_t)e.getNoteNumber(), (uint8_t)e.getVelocity());
		else if (e.isNoteOff())
			api.noteOff(piano, (uint8_t)e.getNoteNumber());
		else if (e.isController())
			api.controller(piano, (uint8_t)e.getControllerNumber(), (uint8_t)e.getControllerValue());
	}

	template <typename T> void process(T& data)
	{
		auto& api = KvNordApi::get();
		if (piano == nullptr || !api.ok())
			return;

		auto& fixData = data.template as<ProcessData<2>>();
		float** chans = fixData.getRawDataPointers();
		const uint32_t numSamples = (uint32_t)fixData.getNumSamples();
		api.renderAdd(piano, chans[0], chans[1], numSamples);
	}

	template <typename T> void processFrame(T& data) {}

	int handleModulation(double& value) { return 0; }

	void setExternalData(const ExternalData& data, int index) {}

	template <int P> void setParameter(double v)
	{
		if (P == 0)
			loadFromFile();
	}

	void createParameters(ParameterDataList& data)
	{
		{
			parameter::data p("Carregar", { 0.0, 1000.0, 1.0 });
			registerCallback<0>(p);
			p.setDefaultValue(0.0);
			data.add(std::move(p));
		}
	}

private:
	void loadFromFile()
	{
		auto& api = KvNordApi::get();
		auto f = KvNordApi::folder().getChildFile("kvnord").getChildFile("piano.txt");
		auto path = f.loadFileAsString().trim();
		if (path.isEmpty())
			return;
		lastPath = path;
		if (piano != nullptr && api.ok())
			api.load(piano, lastPath.toRawUTF8());
	}

	void* piano = nullptr;
	double sampleRate = 0.0;
	String lastPath;
};
}
