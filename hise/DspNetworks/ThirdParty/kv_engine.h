// ============================================================================
// KV Stage – kv_engine: o motor completo (piano, órgão, synth e efeitos) dentro do HISE.
// ARQUIVO GERADO por tools/kv-nord/gen_hise.py a partir da tabela do motor. Não editar à mão.
//
// - O motor fica na kv_nord.dll (pasta C:\KV\KVStage), carregada na hora (LoadLibrary).
// - Parâmetro 0 "CarregarPiano": o script grava o caminho do piano em
//   C:\KV\KVStage\kvnord\piano.txt e muda este parâmetro; o piano abre em segundo plano.
// - Parâmetro 1 "CarregarFM": o script grava a lista de bancos .syx do DX7 (um caminho por linha)
//   em C:\KV\KVStage\kvnord\fm.txt e muda este parâmetro; os nomes das vozes saem em
//   C:\KV\KVStage\kvnord\fm-nomes.txt.
// - Parâmetros 2..1772: os parâmetros do motor, com o valor real (Hz, ms, dB...).
// - Parâmetro 1773 "Visores": o que a tela quer ver ao vivo (0 nada, 1 luzes do STAGE, 10+ visores da
//   BOUTIQUE; ver tools/kv-nord/src/visores.rs). O motor monta um quadro umas 30 vezes por segundo
//   e o nó o entrega ao script pelo DisplayBuffer 0.
// ============================================================================
#pragma once

#include <JuceHeader.h>

// a kv_nord.dll é aberta pelo juce::DynamicLibrary (sem <windows.h>, que conflita com juce::Rectangle)

namespace project
{
using namespace juce;
using namespace hise;
using namespace scriptnode;

struct KvEngineApi
{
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
	{
		return create && destroy && setParam && loadPiano && noteOn && noteOff && controller && bend && render
			&& count && loadFm && count() == 1771;
	}

	static KvEngineApi& get()
	{
		static KvEngineApi api = open();
		return api;
	}

	// raiz C:\KV, ou a da variável de ambiente KV_ROOT (a mesma que o motor usa)
	static File folder() { return File(SystemStats::getEnvironmentVariable("KV_ROOT", "C:\\KV")).getChildFile("KVStage"); }

private:
	static KvEngineApi open()
	{
		KvEngineApi a;
#if JUCE_WINDOWS
		auto dll = folder().getChildFile("kv_nord.dll");
#else
		auto dll = folder().getChildFile("libkv_nord.so"); // só para testar o nó fora do PC
#endif
		auto* h = new juce::DynamicLibrary(); // fica aberta enquanto o programa roda
		if (h->open(dll.getFullPathName()))
		{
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
		}
		return a;
	}
};

template <int NV> struct kv_engine : public data::display_buffer_base<true>
{
	SNEX_NODE(kv_engine);

	struct MetadataClass
	{
		SN_NODE_ID("kv_engine");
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
	static constexpr int NumDisplayBuffers = 1;
	static constexpr int TamVisores = 1024; // um quadro (visores::QUADRO)
	static constexpr int NumEngineParams = 1771;

	kv_engine()
	{
		const float d[NumEngineParams] = { 1.0f, 1.0f, 1.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 8.0f, 8.0f, 8.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 5.0f, 1.0f, 0.0f, 0.2f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 1.0f, 20000.0f, 0.0f, 0.0f, 0.0f, 45.0f, 1.0f, 0.05f, 0.0f, 0.0f, 0.0f, 0.0f, 6.0f, 0.0f, 3.0f, 0.0f, 5.4f, 15.0f, 0.0f, 1.0f, 120.0f, 0.5f, 0.5f, 1.0f, 0.5f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 1.0f, 1.0f, 0.0f, 0.0f, 0.5f, 0.5f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 4.0f, 0.4f, 0.0f, 0.0f, 0.8f, 0.35f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 0.0f, 375.0f, 0.35f, 0.25f, 0.0f, 0.0f, 2.0f, 0.2f, 0.0f, 1000.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 4.0f, 0.4f, 0.0f, 0.0f, 0.8f, 0.35f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 0.0f, 375.0f, 0.35f, 0.25f, 0.0f, 0.0f, 2.0f, 0.2f, 0.0f, 1000.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 4.0f, 0.4f, 0.0f, 0.0f, 0.8f, 0.35f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 0.0f, 375.0f, 0.35f, 0.25f, 0.0f, 0.0f, 2.0f, 0.2f, 0.0f, 1000.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 4.0f, 0.4f, 0.0f, 0.0f, 0.8f, 0.35f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 0.0f, 375.0f, 0.35f, 0.25f, 0.0f, 0.0f, 2.0f, 0.2f, 0.0f, 1000.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.5f, 1.0f, 1.0f, 0.5f, 0.5f, 0.5f, 0.5f, 0.5f, 0.5f, 0.5f, 0.5f, 0.0f, 0.0f, 0.5f, 0.5f, 0.5f, 0.5f, 0.83f, 6.7f, 0.5f, 0.5f, 0.5f, 0.3f, 2.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.25f, 0.0f, 0.0f, 2.0f, 1.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.3f, 0.0f, 1.0f, 0.0f, 0.25f, 1.0f, 0.0f, 0.3f, 1.0f, 0.0f, 0.0f, 0.0f, 0.3f, 0.0f, 1.0f, 0.0f, 0.25f, 1.0f, 0.0f, 0.3f, 1.0f, 0.0f, 0.0f, 0.0f, 0.3f, 0.0f, 1.0f, 0.0f, 0.25f, 1.0f, 0.0f, 0.3f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 16.0f, 0.0f, 0.3f, 0.3f, 1.0f, 12.0f, 0.0f, 1.0f, 2.0f, 3.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 0.0f, 1.0f, 0.0f, 120.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 1.0f, 20000.0f, 0.0f, 0.0f, 0.0f, 45.0f, 1.0f, 0.05f, 0.0f, 0.0f, 0.0f, 0.0f, 6.0f, 0.0f, 3.0f, 0.0f, 5.4f, 15.0f, 0.0f, 1.0f, 120.0f, 0.5f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 1.0f, 20000.0f, 0.0f, 0.0f, 0.0f, 45.0f, 1.0f, 0.05f, 0.0f, 0.0f, 0.0f, 0.0f, 6.0f, 0.0f, 3.0f, 0.0f, 5.4f, 15.0f, 0.0f, 1.0f, 120.0f, 0.5f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 8.0f, 8.0f, 8.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 5.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 1.0f, 20000.0f, 0.0f, 0.0f, 0.0f, 45.0f, 1.0f, 0.05f, 0.0f, 0.0f, 0.0f, 0.0f, 6.0f, 0.0f, 3.0f, 0.0f, 5.4f, 15.0f, 0.0f, 1.0f, 120.0f, 0.5f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 21.0f, 108.0f, 21.0f, 108.0f, 21.0f, 108.0f, 0.0f, 0.0f, 0.0f, 0.0f, 8.0f, 0.4f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 4.0f, 0.4f, 0.0f, 0.0f, 0.8f, 0.35f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 0.0f, 375.0f, 0.35f, 0.25f, 0.0f, 0.0f, 2.0f, 0.2f, 0.0f, 1000.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 4.0f, 0.4f, 0.0f, 0.0f, 0.8f, 0.35f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 0.0f, 375.0f, 0.35f, 0.25f, 0.0f, 0.0f, 2.0f, 0.2f, 0.0f, 1000.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 4.0f, 0.4f, 0.0f, 0.0f, 0.8f, 0.35f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 0.0f, 375.0f, 0.35f, 0.25f, 0.0f, 0.0f, 2.0f, 0.2f, 0.0f, 1000.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 4.0f, 0.4f, 0.0f, 0.0f, 0.8f, 0.35f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 0.0f, 375.0f, 0.35f, 0.25f, 0.0f, 0.0f, 2.0f, 0.2f, 0.0f, 1000.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 4.0f, 0.4f, 0.0f, 0.0f, 0.8f, 0.35f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 0.0f, 375.0f, 0.35f, 0.25f, 0.0f, 0.0f, 2.0f, 0.2f, 0.0f, 1000.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 12.0f, 0.0f, 0.0f, 45.0f, 1.0f, 0.05f, 0.0f, 0.5f, 0.65f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 30.0f, 0.0f, 10.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 12.0f, 0.0f, 0.0f, 45.0f, 1.0f, 0.05f, 0.0f, 0.5f, 0.65f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 30.0f, 0.0f, 10.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 12.0f, 0.0f, 0.0f, 45.0f, 1.0f, 0.05f, 0.0f, 0.5f, 0.65f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 30.0f, 0.0f, 10.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 12.0f, 0.0f, 0.0f, 45.0f, 1.0f, 0.05f, 0.0f, 0.5f, 0.65f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 30.0f, 0.0f, 10.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.5f, 0.0f, 1.0f, 1.0f, 1.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 1.0f, 1.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 1.0f, 1.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 1.0f, 1.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 0.0f, 1.0f, 0.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 0.0f, 1.0f, 0.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 0.0f, 1.0f, 0.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 0.0f, 1.0f, 0.0f, -1.0f, 0.0f, -1.0f, 0.0f, -1.0f, 0.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 0.0f, 1.0f, 1.0f, 0.0f, 1.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 3.0f, 0.12f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 0.0f, 1.0f, 1.0f, 0.0f, 1.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 3.0f, 0.12f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 0.0f, 1.0f, 1.0f, 0.0f, 1.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 3.0f, 0.12f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 81920.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 6578192.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 100.0f, 0.0f, 1.0f, 1.0f, 0.0f, 1.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 3.0f, 0.12f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 60.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 1.0f, 0.0f, 0.0f, 0.0f, 2.0f, 0.3f, 0.0f, 0.0f, 2.0f, 0.3f, 0.0f, 0.0f, 2.0f, 0.3f, 0.0f, 0.0f, 2.0f, 0.3f, 0.0f };
		for (int i = 0; i < NumEngineParams; i++)
			values[i] = d[i];
	}

	~kv_engine()
	{
		if (engine != nullptr && KvEngineApi::get().ok())
			KvEngineApi::get().destroy(engine);
	}

	// tipo comum de DisplayBuffer: o que vem na base (ModPlotter) não aceita menos de 4096 e gira o conteúdo
	struct Quadro { static constexpr int PropertyIndex = 0; };
	void registerPropertyObject(SimpleRingBuffer::Ptr b) override { b->template registerPropertyObject<Quadro>(); }

	void prepare(PrepareSpecs specs) override
	{
		auto& api = KvEngineApi::get();
		if (!api.ok())
			return;

		if (engine == nullptr || specs.sampleRate != sampleRate)
		{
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
			{
				api.loadPiano(engine, pendingScan.toRawUTF8());
				pendingScan.clear();
			}
		}
	}

	void reset() {}

	void handleHiseEvent(HiseEvent& e)
	{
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
	}

	template <typename T> void process(T& data)
	{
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
		{
			DataReadLock sl(this);
			if (this->rb != nullptr && this->rb->getReadBuffer().getNumSamples() == TamVisores)
			{
				const float* canais[1] = { quadro };
				this->rb->write(canais, 1, TamVisores);
			}
		}
	}

	template <typename T> void processFrame(T& data) {}

	int handleModulation(double& value) { return 0; }

	template <int P> void setParameter(double v)
	{
		if constexpr (P == 0)
			loadFromFile();
		if constexpr (P == 1)
			loadFm();
		if constexpr (P == 2) set(0, v);
		if constexpr (P == 3) set(1, v);
		if constexpr (P == 4) set(2, v);
		if constexpr (P == 5) set(3, v);
		if constexpr (P == 6) set(4, v);
		if constexpr (P == 7) set(5, v);
		if constexpr (P == 8) set(6, v);
		if constexpr (P == 9) set(7, v);
		if constexpr (P == 10) set(8, v);
		if constexpr (P == 11) set(9, v);
		if constexpr (P == 12) set(10, v);
		if constexpr (P == 13) set(11, v);
		if constexpr (P == 14) set(12, v);
		if constexpr (P == 15) set(13, v);
		if constexpr (P == 16) set(14, v);
		if constexpr (P == 17) set(15, v);
		if constexpr (P == 18) set(16, v);
		if constexpr (P == 19) set(17, v);
		if constexpr (P == 20) set(18, v);
		if constexpr (P == 21) set(19, v);
		if constexpr (P == 22) set(20, v);
		if constexpr (P == 23) set(21, v);
		if constexpr (P == 24) set(22, v);
		if constexpr (P == 25) set(23, v);
		if constexpr (P == 26) set(24, v);
		if constexpr (P == 27) set(25, v);
		if constexpr (P == 28) set(26, v);
		if constexpr (P == 29) set(27, v);
		if constexpr (P == 30) set(28, v);
		if constexpr (P == 31) set(29, v);
		if constexpr (P == 32) set(30, v);
		if constexpr (P == 33) set(31, v);
		if constexpr (P == 34) set(32, v);
		if constexpr (P == 35) set(33, v);
		if constexpr (P == 36) set(34, v);
		if constexpr (P == 37) set(35, v);
		if constexpr (P == 38) set(36, v);
		if constexpr (P == 39) set(37, v);
		if constexpr (P == 40) set(38, v);
		if constexpr (P == 41) set(39, v);
		if constexpr (P == 42) set(40, v);
		if constexpr (P == 43) set(41, v);
		if constexpr (P == 44) set(42, v);
		if constexpr (P == 45) set(43, v);
		if constexpr (P == 46) set(44, v);
		if constexpr (P == 47) set(45, v);
		if constexpr (P == 48) set(46, v);
		if constexpr (P == 49) set(47, v);
		if constexpr (P == 50) set(48, v);
		if constexpr (P == 51) set(49, v);
		if constexpr (P == 52) set(50, v);
		if constexpr (P == 53) set(51, v);
		if constexpr (P == 54) set(52, v);
		if constexpr (P == 55) set(53, v);
		if constexpr (P == 56) set(54, v);
		if constexpr (P == 57) set(55, v);
		if constexpr (P == 58) set(56, v);
		if constexpr (P == 59) set(57, v);
		if constexpr (P == 60) set(58, v);
		if constexpr (P == 61) set(59, v);
		if constexpr (P == 62) set(60, v);
		if constexpr (P == 63) set(61, v);
		if constexpr (P == 64) set(62, v);
		if constexpr (P == 65) set(63, v);
		if constexpr (P == 66) set(64, v);
		if constexpr (P == 67) set(65, v);
		if constexpr (P == 68) set(66, v);
		if constexpr (P == 69) set(67, v);
		if constexpr (P == 70) set(68, v);
		if constexpr (P == 71) set(69, v);
		if constexpr (P == 72) set(70, v);
		if constexpr (P == 73) set(71, v);
		if constexpr (P == 74) set(72, v);
		if constexpr (P == 75) set(73, v);
		if constexpr (P == 76) set(74, v);
		if constexpr (P == 77) set(75, v);
		if constexpr (P == 78) set(76, v);
		if constexpr (P == 79) set(77, v);
		if constexpr (P == 80) set(78, v);
		if constexpr (P == 81) set(79, v);
		if constexpr (P == 82) set(80, v);
		if constexpr (P == 83) set(81, v);
		if constexpr (P == 84) set(82, v);
		if constexpr (P == 85) set(83, v);
		if constexpr (P == 86) set(84, v);
		if constexpr (P == 87) set(85, v);
		if constexpr (P == 88) set(86, v);
		if constexpr (P == 89) set(87, v);
		if constexpr (P == 90) set(88, v);
		if constexpr (P == 91) set(89, v);
		if constexpr (P == 92) set(90, v);
		if constexpr (P == 93) set(91, v);
		if constexpr (P == 94) set(92, v);
		if constexpr (P == 95) set(93, v);
		if constexpr (P == 96) set(94, v);
		if constexpr (P == 97) set(95, v);
		if constexpr (P == 98) set(96, v);
		if constexpr (P == 99) set(97, v);
		if constexpr (P == 100) set(98, v);
		if constexpr (P == 101) set(99, v);
		if constexpr (P == 102) set(100, v);
		if constexpr (P == 103) set(101, v);
		if constexpr (P == 104) set(102, v);
		if constexpr (P == 105) set(103, v);
		if constexpr (P == 106) set(104, v);
		if constexpr (P == 107) set(105, v);
		if constexpr (P == 108) set(106, v);
		if constexpr (P == 109) set(107, v);
		if constexpr (P == 110) set(108, v);
		if constexpr (P == 111) set(109, v);
		if constexpr (P == 112) set(110, v);
		if constexpr (P == 113) set(111, v);
		if constexpr (P == 114) set(112, v);
		if constexpr (P == 115) set(113, v);
		if constexpr (P == 116) set(114, v);
		if constexpr (P == 117) set(115, v);
		if constexpr (P == 118) set(116, v);
		if constexpr (P == 119) set(117, v);
		if constexpr (P == 120) set(118, v);
		if constexpr (P == 121) set(119, v);
		if constexpr (P == 122) set(120, v);
		if constexpr (P == 123) set(121, v);
		if constexpr (P == 124) set(122, v);
		if constexpr (P == 125) set(123, v);
		if constexpr (P == 126) set(124, v);
		if constexpr (P == 127) set(125, v);
		if constexpr (P == 128) set(126, v);
		if constexpr (P == 129) set(127, v);
		if constexpr (P == 130) set(128, v);
		if constexpr (P == 131) set(129, v);
		if constexpr (P == 132) set(130, v);
		if constexpr (P == 133) set(131, v);
		if constexpr (P == 134) set(132, v);
		if constexpr (P == 135) set(133, v);
		if constexpr (P == 136) set(134, v);
		if constexpr (P == 137) set(135, v);
		if constexpr (P == 138) set(136, v);
		if constexpr (P == 139) set(137, v);
		if constexpr (P == 140) set(138, v);
		if constexpr (P == 141) set(139, v);
		if constexpr (P == 142) set(140, v);
		if constexpr (P == 143) set(141, v);
		if constexpr (P == 144) set(142, v);
		if constexpr (P == 145) set(143, v);
		if constexpr (P == 146) set(144, v);
		if constexpr (P == 147) set(145, v);
		if constexpr (P == 148) set(146, v);
		if constexpr (P == 149) set(147, v);
		if constexpr (P == 150) set(148, v);
		if constexpr (P == 151) set(149, v);
		if constexpr (P == 152) set(150, v);
		if constexpr (P == 153) set(151, v);
		if constexpr (P == 154) set(152, v);
		if constexpr (P == 155) set(153, v);
		if constexpr (P == 156) set(154, v);
		if constexpr (P == 157) set(155, v);
		if constexpr (P == 158) set(156, v);
		if constexpr (P == 159) set(157, v);
		if constexpr (P == 160) set(158, v);
		if constexpr (P == 161) set(159, v);
		if constexpr (P == 162) set(160, v);
		if constexpr (P == 163) set(161, v);
		if constexpr (P == 164) set(162, v);
		if constexpr (P == 165) set(163, v);
		if constexpr (P == 166) set(164, v);
		if constexpr (P == 167) set(165, v);
		if constexpr (P == 168) set(166, v);
		if constexpr (P == 169) set(167, v);
		if constexpr (P == 170) set(168, v);
		if constexpr (P == 171) set(169, v);
		if constexpr (P == 172) set(170, v);
		if constexpr (P == 173) set(171, v);
		if constexpr (P == 174) set(172, v);
		if constexpr (P == 175) set(173, v);
		if constexpr (P == 176) set(174, v);
		if constexpr (P == 177) set(175, v);
		if constexpr (P == 178) set(176, v);
		if constexpr (P == 179) set(177, v);
		if constexpr (P == 180) set(178, v);
		if constexpr (P == 181) set(179, v);
		if constexpr (P == 182) set(180, v);
		if constexpr (P == 183) set(181, v);
		if constexpr (P == 184) set(182, v);
		if constexpr (P == 185) set(183, v);
		if constexpr (P == 186) set(184, v);
		if constexpr (P == 187) set(185, v);
		if constexpr (P == 188) set(186, v);
		if constexpr (P == 189) set(187, v);
		if constexpr (P == 190) set(188, v);
		if constexpr (P == 191) set(189, v);
		if constexpr (P == 192) set(190, v);
		if constexpr (P == 193) set(191, v);
		if constexpr (P == 194) set(192, v);
		if constexpr (P == 195) set(193, v);
		if constexpr (P == 196) set(194, v);
		if constexpr (P == 197) set(195, v);
		if constexpr (P == 198) set(196, v);
		if constexpr (P == 199) set(197, v);
		if constexpr (P == 200) set(198, v);
		if constexpr (P == 201) set(199, v);
		if constexpr (P == 202) set(200, v);
		if constexpr (P == 203) set(201, v);
		if constexpr (P == 204) set(202, v);
		if constexpr (P == 205) set(203, v);
		if constexpr (P == 206) set(204, v);
		if constexpr (P == 207) set(205, v);
		if constexpr (P == 208) set(206, v);
		if constexpr (P == 209) set(207, v);
		if constexpr (P == 210) set(208, v);
		if constexpr (P == 211) set(209, v);
		if constexpr (P == 212) set(210, v);
		if constexpr (P == 213) set(211, v);
		if constexpr (P == 214) set(212, v);
		if constexpr (P == 215) set(213, v);
		if constexpr (P == 216) set(214, v);
		if constexpr (P == 217) set(215, v);
		if constexpr (P == 218) set(216, v);
		if constexpr (P == 219) set(217, v);
		if constexpr (P == 220) set(218, v);
		if constexpr (P == 221) set(219, v);
		if constexpr (P == 222) set(220, v);
		if constexpr (P == 223) set(221, v);
		if constexpr (P == 224) set(222, v);
		if constexpr (P == 225) set(223, v);
		if constexpr (P == 226) set(224, v);
		if constexpr (P == 227) set(225, v);
		if constexpr (P == 228) set(226, v);
		if constexpr (P == 229) set(227, v);
		if constexpr (P == 230) set(228, v);
		if constexpr (P == 231) set(229, v);
		if constexpr (P == 232) set(230, v);
		if constexpr (P == 233) set(231, v);
		if constexpr (P == 234) set(232, v);
		if constexpr (P == 235) set(233, v);
		if constexpr (P == 236) set(234, v);
		if constexpr (P == 237) set(235, v);
		if constexpr (P == 238) set(236, v);
		if constexpr (P == 239) set(237, v);
		if constexpr (P == 240) set(238, v);
		if constexpr (P == 241) set(239, v);
		if constexpr (P == 242) set(240, v);
		if constexpr (P == 243) set(241, v);
		if constexpr (P == 244) set(242, v);
		if constexpr (P == 245) set(243, v);
		if constexpr (P == 246) set(244, v);
		if constexpr (P == 247) set(245, v);
		if constexpr (P == 248) set(246, v);
		if constexpr (P == 249) set(247, v);
		if constexpr (P == 250) set(248, v);
		if constexpr (P == 251) set(249, v);
		if constexpr (P == 252) set(250, v);
		if constexpr (P == 253) set(251, v);
		if constexpr (P == 254) set(252, v);
		if constexpr (P == 255) set(253, v);
		if constexpr (P == 256) set(254, v);
		if constexpr (P == 257) set(255, v);
		if constexpr (P == 258) set(256, v);
		if constexpr (P == 259) set(257, v);
		if constexpr (P == 260) set(258, v);
		if constexpr (P == 261) set(259, v);
		if constexpr (P == 262) set(260, v);
		if constexpr (P == 263) set(261, v);
		if constexpr (P == 264) set(262, v);
		if constexpr (P == 265) set(263, v);
		if constexpr (P == 266) set(264, v);
		if constexpr (P == 267) set(265, v);
		if constexpr (P == 268) set(266, v);
		if constexpr (P == 269) set(267, v);
		if constexpr (P == 270) set(268, v);
		if constexpr (P == 271) set(269, v);
		if constexpr (P == 272) set(270, v);
		if constexpr (P == 273) set(271, v);
		if constexpr (P == 274) set(272, v);
		if constexpr (P == 275) set(273, v);
		if constexpr (P == 276) set(274, v);
		if constexpr (P == 277) set(275, v);
		if constexpr (P == 278) set(276, v);
		if constexpr (P == 279) set(277, v);
		if constexpr (P == 280) set(278, v);
		if constexpr (P == 281) set(279, v);
		if constexpr (P == 282) set(280, v);
		if constexpr (P == 283) set(281, v);
		if constexpr (P == 284) set(282, v);
		if constexpr (P == 285) set(283, v);
		if constexpr (P == 286) set(284, v);
		if constexpr (P == 287) set(285, v);
		if constexpr (P == 288) set(286, v);
		if constexpr (P == 289) set(287, v);
		if constexpr (P == 290) set(288, v);
		if constexpr (P == 291) set(289, v);
		if constexpr (P == 292) set(290, v);
		if constexpr (P == 293) set(291, v);
		if constexpr (P == 294) set(292, v);
		if constexpr (P == 295) set(293, v);
		if constexpr (P == 296) set(294, v);
		if constexpr (P == 297) set(295, v);
		if constexpr (P == 298) set(296, v);
		if constexpr (P == 299) set(297, v);
		if constexpr (P == 300) set(298, v);
		if constexpr (P == 301) set(299, v);
		if constexpr (P == 302) set(300, v);
		if constexpr (P == 303) set(301, v);
		if constexpr (P == 304) set(302, v);
		if constexpr (P == 305) set(303, v);
		if constexpr (P == 306) set(304, v);
		if constexpr (P == 307) set(305, v);
		if constexpr (P == 308) set(306, v);
		if constexpr (P == 309) set(307, v);
		if constexpr (P == 310) set(308, v);
		if constexpr (P == 311) set(309, v);
		if constexpr (P == 312) set(310, v);
		if constexpr (P == 313) set(311, v);
		if constexpr (P == 314) set(312, v);
		if constexpr (P == 315) set(313, v);
		if constexpr (P == 316) set(314, v);
		if constexpr (P == 317) set(315, v);
		if constexpr (P == 318) set(316, v);
		if constexpr (P == 319) set(317, v);
		if constexpr (P == 320) set(318, v);
		if constexpr (P == 321) set(319, v);
		if constexpr (P == 322) set(320, v);
		if constexpr (P == 323) set(321, v);
		if constexpr (P == 324) set(322, v);
		if constexpr (P == 325) set(323, v);
		if constexpr (P == 326) set(324, v);
		if constexpr (P == 327) set(325, v);
		if constexpr (P == 328) set(326, v);
		if constexpr (P == 329) set(327, v);
		if constexpr (P == 330) set(328, v);
		if constexpr (P == 331) set(329, v);
		if constexpr (P == 332) set(330, v);
		if constexpr (P == 333) set(331, v);
		if constexpr (P == 334) set(332, v);
		if constexpr (P == 335) set(333, v);
		if constexpr (P == 336) set(334, v);
		if constexpr (P == 337) set(335, v);
		if constexpr (P == 338) set(336, v);
		if constexpr (P == 339) set(337, v);
		if constexpr (P == 340) set(338, v);
		if constexpr (P == 341) set(339, v);
		if constexpr (P == 342) set(340, v);
		if constexpr (P == 343) set(341, v);
		if constexpr (P == 344) set(342, v);
		if constexpr (P == 345) set(343, v);
		if constexpr (P == 346) set(344, v);
		if constexpr (P == 347) set(345, v);
		if constexpr (P == 348) set(346, v);
		if constexpr (P == 349) set(347, v);
		if constexpr (P == 350) set(348, v);
		if constexpr (P == 351) set(349, v);
		if constexpr (P == 352) set(350, v);
		if constexpr (P == 353) set(351, v);
		if constexpr (P == 354) set(352, v);
		if constexpr (P == 355) set(353, v);
		if constexpr (P == 356) set(354, v);
		if constexpr (P == 357) set(355, v);
		if constexpr (P == 358) set(356, v);
		if constexpr (P == 359) set(357, v);
		if constexpr (P == 360) set(358, v);
		if constexpr (P == 361) set(359, v);
		if constexpr (P == 362) set(360, v);
		if constexpr (P == 363) set(361, v);
		if constexpr (P == 364) set(362, v);
		if constexpr (P == 365) set(363, v);
		if constexpr (P == 366) set(364, v);
		if constexpr (P == 367) set(365, v);
		if constexpr (P == 368) set(366, v);
		if constexpr (P == 369) set(367, v);
		if constexpr (P == 370) set(368, v);
		if constexpr (P == 371) set(369, v);
		if constexpr (P == 372) set(370, v);
		if constexpr (P == 373) set(371, v);
		if constexpr (P == 374) set(372, v);
		if constexpr (P == 375) set(373, v);
		if constexpr (P == 376) set(374, v);
		if constexpr (P == 377) set(375, v);
		if constexpr (P == 378) set(376, v);
		if constexpr (P == 379) set(377, v);
		if constexpr (P == 380) set(378, v);
		if constexpr (P == 381) set(379, v);
		if constexpr (P == 382) set(380, v);
		if constexpr (P == 383) set(381, v);
		if constexpr (P == 384) set(382, v);
		if constexpr (P == 385) set(383, v);
		if constexpr (P == 386) set(384, v);
		if constexpr (P == 387) set(385, v);
		if constexpr (P == 388) set(386, v);
		if constexpr (P == 389) set(387, v);
		if constexpr (P == 390) set(388, v);
		if constexpr (P == 391) set(389, v);
		if constexpr (P == 392) set(390, v);
		if constexpr (P == 393) set(391, v);
		if constexpr (P == 394) set(392, v);
		if constexpr (P == 395) set(393, v);
		if constexpr (P == 396) set(394, v);
		if constexpr (P == 397) set(395, v);
		if constexpr (P == 398) set(396, v);
		if constexpr (P == 399) set(397, v);
		if constexpr (P == 400) set(398, v);
		if constexpr (P == 401) set(399, v);
		if constexpr (P == 402) set(400, v);
		if constexpr (P == 403) set(401, v);
		if constexpr (P == 404) set(402, v);
		if constexpr (P == 405) set(403, v);
		if constexpr (P == 406) set(404, v);
		if constexpr (P == 407) set(405, v);
		if constexpr (P == 408) set(406, v);
		if constexpr (P == 409) set(407, v);
		if constexpr (P == 410) set(408, v);
		if constexpr (P == 411) set(409, v);
		if constexpr (P == 412) set(410, v);
		if constexpr (P == 413) set(411, v);
		if constexpr (P == 414) set(412, v);
		if constexpr (P == 415) set(413, v);
		if constexpr (P == 416) set(414, v);
		if constexpr (P == 417) set(415, v);
		if constexpr (P == 418) set(416, v);
		if constexpr (P == 419) set(417, v);
		if constexpr (P == 420) set(418, v);
		if constexpr (P == 421) set(419, v);
		if constexpr (P == 422) set(420, v);
		if constexpr (P == 423) set(421, v);
		if constexpr (P == 424) set(422, v);
		if constexpr (P == 425) set(423, v);
		if constexpr (P == 426) set(424, v);
		if constexpr (P == 427) set(425, v);
		if constexpr (P == 428) set(426, v);
		if constexpr (P == 429) set(427, v);
		if constexpr (P == 430) set(428, v);
		if constexpr (P == 431) set(429, v);
		if constexpr (P == 432) set(430, v);
		if constexpr (P == 433) set(431, v);
		if constexpr (P == 434) set(432, v);
		if constexpr (P == 435) set(433, v);
		if constexpr (P == 436) set(434, v);
		if constexpr (P == 437) set(435, v);
		if constexpr (P == 438) set(436, v);
		if constexpr (P == 439) set(437, v);
		if constexpr (P == 440) set(438, v);
		if constexpr (P == 441) set(439, v);
		if constexpr (P == 442) set(440, v);
		if constexpr (P == 443) set(441, v);
		if constexpr (P == 444) set(442, v);
		if constexpr (P == 445) set(443, v);
		if constexpr (P == 446) set(444, v);
		if constexpr (P == 447) set(445, v);
		if constexpr (P == 448) set(446, v);
		if constexpr (P == 449) set(447, v);
		if constexpr (P == 450) set(448, v);
		if constexpr (P == 451) set(449, v);
		if constexpr (P == 452) set(450, v);
		if constexpr (P == 453) set(451, v);
		if constexpr (P == 454) set(452, v);
		if constexpr (P == 455) set(453, v);
		if constexpr (P == 456) set(454, v);
		if constexpr (P == 457) set(455, v);
		if constexpr (P == 458) set(456, v);
		if constexpr (P == 459) set(457, v);
		if constexpr (P == 460) set(458, v);
		if constexpr (P == 461) set(459, v);
		if constexpr (P == 462) set(460, v);
		if constexpr (P == 463) set(461, v);
		if constexpr (P == 464) set(462, v);
		if constexpr (P == 465) set(463, v);
		if constexpr (P == 466) set(464, v);
		if constexpr (P == 467) set(465, v);
		if constexpr (P == 468) set(466, v);
		if constexpr (P == 469) set(467, v);
		if constexpr (P == 470) set(468, v);
		if constexpr (P == 471) set(469, v);
		if constexpr (P == 472) set(470, v);
		if constexpr (P == 473) set(471, v);
		if constexpr (P == 474) set(472, v);
		if constexpr (P == 475) set(473, v);
		if constexpr (P == 476) set(474, v);
		if constexpr (P == 477) set(475, v);
		if constexpr (P == 478) set(476, v);
		if constexpr (P == 479) set(477, v);
		if constexpr (P == 480) set(478, v);
		if constexpr (P == 481) set(479, v);
		if constexpr (P == 482) set(480, v);
		if constexpr (P == 483) set(481, v);
		if constexpr (P == 484) set(482, v);
		if constexpr (P == 485) set(483, v);
		if constexpr (P == 486) set(484, v);
		if constexpr (P == 487) set(485, v);
		if constexpr (P == 488) set(486, v);
		if constexpr (P == 489) set(487, v);
		if constexpr (P == 490) set(488, v);
		if constexpr (P == 491) set(489, v);
		if constexpr (P == 492) set(490, v);
		if constexpr (P == 493) set(491, v);
		if constexpr (P == 494) set(492, v);
		if constexpr (P == 495) set(493, v);
		if constexpr (P == 496) set(494, v);
		if constexpr (P == 497) set(495, v);
		if constexpr (P == 498) set(496, v);
		if constexpr (P == 499) set(497, v);
		if constexpr (P == 500) set(498, v);
		if constexpr (P == 501) set(499, v);
		if constexpr (P == 502) set(500, v);
		if constexpr (P == 503) set(501, v);
		if constexpr (P == 504) set(502, v);
		if constexpr (P == 505) set(503, v);
		if constexpr (P == 506) set(504, v);
		if constexpr (P == 507) set(505, v);
		if constexpr (P == 508) set(506, v);
		if constexpr (P == 509) set(507, v);
		if constexpr (P == 510) set(508, v);
		if constexpr (P == 511) set(509, v);
		if constexpr (P == 512) set(510, v);
		if constexpr (P == 513) set(511, v);
		if constexpr (P == 514) set(512, v);
		if constexpr (P == 515) set(513, v);
		if constexpr (P == 516) set(514, v);
		if constexpr (P == 517) set(515, v);
		if constexpr (P == 518) set(516, v);
		if constexpr (P == 519) set(517, v);
		if constexpr (P == 520) set(518, v);
		if constexpr (P == 521) set(519, v);
		if constexpr (P == 522) set(520, v);
		if constexpr (P == 523) set(521, v);
		if constexpr (P == 524) set(522, v);
		if constexpr (P == 525) set(523, v);
		if constexpr (P == 526) set(524, v);
		if constexpr (P == 527) set(525, v);
		if constexpr (P == 528) set(526, v);
		if constexpr (P == 529) set(527, v);
		if constexpr (P == 530) set(528, v);
		if constexpr (P == 531) set(529, v);
		if constexpr (P == 532) set(530, v);
		if constexpr (P == 533) set(531, v);
		if constexpr (P == 534) set(532, v);
		if constexpr (P == 535) set(533, v);
		if constexpr (P == 536) set(534, v);
		if constexpr (P == 537) set(535, v);
		if constexpr (P == 538) set(536, v);
		if constexpr (P == 539) set(537, v);
		if constexpr (P == 540) set(538, v);
		if constexpr (P == 541) set(539, v);
		if constexpr (P == 542) set(540, v);
		if constexpr (P == 543) set(541, v);
		if constexpr (P == 544) set(542, v);
		if constexpr (P == 545) set(543, v);
		if constexpr (P == 546) set(544, v);
		if constexpr (P == 547) set(545, v);
		if constexpr (P == 548) set(546, v);
		if constexpr (P == 549) set(547, v);
		if constexpr (P == 550) set(548, v);
		if constexpr (P == 551) set(549, v);
		if constexpr (P == 552) set(550, v);
		if constexpr (P == 553) set(551, v);
		if constexpr (P == 554) set(552, v);
		if constexpr (P == 555) set(553, v);
		if constexpr (P == 556) set(554, v);
		if constexpr (P == 557) set(555, v);
		if constexpr (P == 558) set(556, v);
		if constexpr (P == 559) set(557, v);
		if constexpr (P == 560) set(558, v);
		if constexpr (P == 561) set(559, v);
		if constexpr (P == 562) set(560, v);
		if constexpr (P == 563) set(561, v);
		if constexpr (P == 564) set(562, v);
		if constexpr (P == 565) set(563, v);
		if constexpr (P == 566) set(564, v);
		if constexpr (P == 567) set(565, v);
		if constexpr (P == 568) set(566, v);
		if constexpr (P == 569) set(567, v);
		if constexpr (P == 570) set(568, v);
		if constexpr (P == 571) set(569, v);
		if constexpr (P == 572) set(570, v);
		if constexpr (P == 573) set(571, v);
		if constexpr (P == 574) set(572, v);
		if constexpr (P == 575) set(573, v);
		if constexpr (P == 576) set(574, v);
		if constexpr (P == 577) set(575, v);
		if constexpr (P == 578) set(576, v);
		if constexpr (P == 579) set(577, v);
		if constexpr (P == 580) set(578, v);
		if constexpr (P == 581) set(579, v);
		if constexpr (P == 582) set(580, v);
		if constexpr (P == 583) set(581, v);
		if constexpr (P == 584) set(582, v);
		if constexpr (P == 585) set(583, v);
		if constexpr (P == 586) set(584, v);
		if constexpr (P == 587) set(585, v);
		if constexpr (P == 588) set(586, v);
		if constexpr (P == 589) set(587, v);
		if constexpr (P == 590) set(588, v);
		if constexpr (P == 591) set(589, v);
		if constexpr (P == 592) set(590, v);
		if constexpr (P == 593) set(591, v);
		if constexpr (P == 594) set(592, v);
		if constexpr (P == 595) set(593, v);
		if constexpr (P == 596) set(594, v);
		if constexpr (P == 597) set(595, v);
		if constexpr (P == 598) set(596, v);
		if constexpr (P == 599) set(597, v);
		if constexpr (P == 600) set(598, v);
		if constexpr (P == 601) set(599, v);
		if constexpr (P == 602) set(600, v);
		if constexpr (P == 603) set(601, v);
		if constexpr (P == 604) set(602, v);
		if constexpr (P == 605) set(603, v);
		if constexpr (P == 606) set(604, v);
		if constexpr (P == 607) set(605, v);
		if constexpr (P == 608) set(606, v);
		if constexpr (P == 609) set(607, v);
		if constexpr (P == 610) set(608, v);
		if constexpr (P == 611) set(609, v);
		if constexpr (P == 612) set(610, v);
		if constexpr (P == 613) set(611, v);
		if constexpr (P == 614) set(612, v);
		if constexpr (P == 615) set(613, v);
		if constexpr (P == 616) set(614, v);
		if constexpr (P == 617) set(615, v);
		if constexpr (P == 618) set(616, v);
		if constexpr (P == 619) set(617, v);
		if constexpr (P == 620) set(618, v);
		if constexpr (P == 621) set(619, v);
		if constexpr (P == 622) set(620, v);
		if constexpr (P == 623) set(621, v);
		if constexpr (P == 624) set(622, v);
		if constexpr (P == 625) set(623, v);
		if constexpr (P == 626) set(624, v);
		if constexpr (P == 627) set(625, v);
		if constexpr (P == 628) set(626, v);
		if constexpr (P == 629) set(627, v);
		if constexpr (P == 630) set(628, v);
		if constexpr (P == 631) set(629, v);
		if constexpr (P == 632) set(630, v);
		if constexpr (P == 633) set(631, v);
		if constexpr (P == 634) set(632, v);
		if constexpr (P == 635) set(633, v);
		if constexpr (P == 636) set(634, v);
		if constexpr (P == 637) set(635, v);
		if constexpr (P == 638) set(636, v);
		if constexpr (P == 639) set(637, v);
		if constexpr (P == 640) set(638, v);
		if constexpr (P == 641) set(639, v);
		if constexpr (P == 642) set(640, v);
		if constexpr (P == 643) set(641, v);
		if constexpr (P == 644) set(642, v);
		if constexpr (P == 645) set(643, v);
		if constexpr (P == 646) set(644, v);
		if constexpr (P == 647) set(645, v);
		if constexpr (P == 648) set(646, v);
		if constexpr (P == 649) set(647, v);
		if constexpr (P == 650) set(648, v);
		if constexpr (P == 651) set(649, v);
		if constexpr (P == 652) set(650, v);
		if constexpr (P == 653) set(651, v);
		if constexpr (P == 654) set(652, v);
		if constexpr (P == 655) set(653, v);
		if constexpr (P == 656) set(654, v);
		if constexpr (P == 657) set(655, v);
		if constexpr (P == 658) set(656, v);
		if constexpr (P == 659) set(657, v);
		if constexpr (P == 660) set(658, v);
		if constexpr (P == 661) set(659, v);
		if constexpr (P == 662) set(660, v);
		if constexpr (P == 663) set(661, v);
		if constexpr (P == 664) set(662, v);
		if constexpr (P == 665) set(663, v);
		if constexpr (P == 666) set(664, v);
		if constexpr (P == 667) set(665, v);
		if constexpr (P == 668) set(666, v);
		if constexpr (P == 669) set(667, v);
		if constexpr (P == 670) set(668, v);
		if constexpr (P == 671) set(669, v);
		if constexpr (P == 672) set(670, v);
		if constexpr (P == 673) set(671, v);
		if constexpr (P == 674) set(672, v);
		if constexpr (P == 675) set(673, v);
		if constexpr (P == 676) set(674, v);
		if constexpr (P == 677) set(675, v);
		if constexpr (P == 678) set(676, v);
		if constexpr (P == 679) set(677, v);
		if constexpr (P == 680) set(678, v);
		if constexpr (P == 681) set(679, v);
		if constexpr (P == 682) set(680, v);
		if constexpr (P == 683) set(681, v);
		if constexpr (P == 684) set(682, v);
		if constexpr (P == 685) set(683, v);
		if constexpr (P == 686) set(684, v);
		if constexpr (P == 687) set(685, v);
		if constexpr (P == 688) set(686, v);
		if constexpr (P == 689) set(687, v);
		if constexpr (P == 690) set(688, v);
		if constexpr (P == 691) set(689, v);
		if constexpr (P == 692) set(690, v);
		if constexpr (P == 693) set(691, v);
		if constexpr (P == 694) set(692, v);
		if constexpr (P == 695) set(693, v);
		if constexpr (P == 696) set(694, v);
		if constexpr (P == 697) set(695, v);
		if constexpr (P == 698) set(696, v);
		if constexpr (P == 699) set(697, v);
		if constexpr (P == 700) set(698, v);
		if constexpr (P == 701) set(699, v);
		if constexpr (P == 702) set(700, v);
		if constexpr (P == 703) set(701, v);
		if constexpr (P == 704) set(702, v);
		if constexpr (P == 705) set(703, v);
		if constexpr (P == 706) set(704, v);
		if constexpr (P == 707) set(705, v);
		if constexpr (P == 708) set(706, v);
		if constexpr (P == 709) set(707, v);
		if constexpr (P == 710) set(708, v);
		if constexpr (P == 711) set(709, v);
		if constexpr (P == 712) set(710, v);
		if constexpr (P == 713) set(711, v);
		if constexpr (P == 714) set(712, v);
		if constexpr (P == 715) set(713, v);
		if constexpr (P == 716) set(714, v);
		if constexpr (P == 717) set(715, v);
		if constexpr (P == 718) set(716, v);
		if constexpr (P == 719) set(717, v);
		if constexpr (P == 720) set(718, v);
		if constexpr (P == 721) set(719, v);
		if constexpr (P == 722) set(720, v);
		if constexpr (P == 723) set(721, v);
		if constexpr (P == 724) set(722, v);
		if constexpr (P == 725) set(723, v);
		if constexpr (P == 726) set(724, v);
		if constexpr (P == 727) set(725, v);
		if constexpr (P == 728) set(726, v);
		if constexpr (P == 729) set(727, v);
		if constexpr (P == 730) set(728, v);
		if constexpr (P == 731) set(729, v);
		if constexpr (P == 732) set(730, v);
		if constexpr (P == 733) set(731, v);
		if constexpr (P == 734) set(732, v);
		if constexpr (P == 735) set(733, v);
		if constexpr (P == 736) set(734, v);
		if constexpr (P == 737) set(735, v);
		if constexpr (P == 738) set(736, v);
		if constexpr (P == 739) set(737, v);
		if constexpr (P == 740) set(738, v);
		if constexpr (P == 741) set(739, v);
		if constexpr (P == 742) set(740, v);
		if constexpr (P == 743) set(741, v);
		if constexpr (P == 744) set(742, v);
		if constexpr (P == 745) set(743, v);
		if constexpr (P == 746) set(744, v);
		if constexpr (P == 747) set(745, v);
		if constexpr (P == 748) set(746, v);
		if constexpr (P == 749) set(747, v);
		if constexpr (P == 750) set(748, v);
		if constexpr (P == 751) set(749, v);
		if constexpr (P == 752) set(750, v);
		if constexpr (P == 753) set(751, v);
		if constexpr (P == 754) set(752, v);
		if constexpr (P == 755) set(753, v);
		if constexpr (P == 756) set(754, v);
		if constexpr (P == 757) set(755, v);
		if constexpr (P == 758) set(756, v);
		if constexpr (P == 759) set(757, v);
		if constexpr (P == 760) set(758, v);
		if constexpr (P == 761) set(759, v);
		if constexpr (P == 762) set(760, v);
		if constexpr (P == 763) set(761, v);
		if constexpr (P == 764) set(762, v);
		if constexpr (P == 765) set(763, v);
		if constexpr (P == 766) set(764, v);
		if constexpr (P == 767) set(765, v);
		if constexpr (P == 768) set(766, v);
		if constexpr (P == 769) set(767, v);
		if constexpr (P == 770) set(768, v);
		if constexpr (P == 771) set(769, v);
		if constexpr (P == 772) set(770, v);
		if constexpr (P == 773) set(771, v);
		if constexpr (P == 774) set(772, v);
		if constexpr (P == 775) set(773, v);
		if constexpr (P == 776) set(774, v);
		if constexpr (P == 777) set(775, v);
		if constexpr (P == 778) set(776, v);
		if constexpr (P == 779) set(777, v);
		if constexpr (P == 780) set(778, v);
		if constexpr (P == 781) set(779, v);
		if constexpr (P == 782) set(780, v);
		if constexpr (P == 783) set(781, v);
		if constexpr (P == 784) set(782, v);
		if constexpr (P == 785) set(783, v);
		if constexpr (P == 786) set(784, v);
		if constexpr (P == 787) set(785, v);
		if constexpr (P == 788) set(786, v);
		if constexpr (P == 789) set(787, v);
		if constexpr (P == 790) set(788, v);
		if constexpr (P == 791) set(789, v);
		if constexpr (P == 792) set(790, v);
		if constexpr (P == 793) set(791, v);
		if constexpr (P == 794) set(792, v);
		if constexpr (P == 795) set(793, v);
		if constexpr (P == 796) set(794, v);
		if constexpr (P == 797) set(795, v);
		if constexpr (P == 798) set(796, v);
		if constexpr (P == 799) set(797, v);
		if constexpr (P == 800) set(798, v);
		if constexpr (P == 801) set(799, v);
		if constexpr (P == 802) set(800, v);
		if constexpr (P == 803) set(801, v);
		if constexpr (P == 804) set(802, v);
		if constexpr (P == 805) set(803, v);
		if constexpr (P == 806) set(804, v);
		if constexpr (P == 807) set(805, v);
		if constexpr (P == 808) set(806, v);
		if constexpr (P == 809) set(807, v);
		if constexpr (P == 810) set(808, v);
		if constexpr (P == 811) set(809, v);
		if constexpr (P == 812) set(810, v);
		if constexpr (P == 813) set(811, v);
		if constexpr (P == 814) set(812, v);
		if constexpr (P == 815) set(813, v);
		if constexpr (P == 816) set(814, v);
		if constexpr (P == 817) set(815, v);
		if constexpr (P == 818) set(816, v);
		if constexpr (P == 819) set(817, v);
		if constexpr (P == 820) set(818, v);
		if constexpr (P == 821) set(819, v);
		if constexpr (P == 822) set(820, v);
		if constexpr (P == 823) set(821, v);
		if constexpr (P == 824) set(822, v);
		if constexpr (P == 825) set(823, v);
		if constexpr (P == 826) set(824, v);
		if constexpr (P == 827) set(825, v);
		if constexpr (P == 828) set(826, v);
		if constexpr (P == 829) set(827, v);
		if constexpr (P == 830) set(828, v);
		if constexpr (P == 831) set(829, v);
		if constexpr (P == 832) set(830, v);
		if constexpr (P == 833) set(831, v);
		if constexpr (P == 834) set(832, v);
		if constexpr (P == 835) set(833, v);
		if constexpr (P == 836) set(834, v);
		if constexpr (P == 837) set(835, v);
		if constexpr (P == 838) set(836, v);
		if constexpr (P == 839) set(837, v);
		if constexpr (P == 840) set(838, v);
		if constexpr (P == 841) set(839, v);
		if constexpr (P == 842) set(840, v);
		if constexpr (P == 843) set(841, v);
		if constexpr (P == 844) set(842, v);
		if constexpr (P == 845) set(843, v);
		if constexpr (P == 846) set(844, v);
		if constexpr (P == 847) set(845, v);
		if constexpr (P == 848) set(846, v);
		if constexpr (P == 849) set(847, v);
		if constexpr (P == 850) set(848, v);
		if constexpr (P == 851) set(849, v);
		if constexpr (P == 852) set(850, v);
		if constexpr (P == 853) set(851, v);
		if constexpr (P == 854) set(852, v);
		if constexpr (P == 855) set(853, v);
		if constexpr (P == 856) set(854, v);
		if constexpr (P == 857) set(855, v);
		if constexpr (P == 858) set(856, v);
		if constexpr (P == 859) set(857, v);
		if constexpr (P == 860) set(858, v);
		if constexpr (P == 861) set(859, v);
		if constexpr (P == 862) set(860, v);
		if constexpr (P == 863) set(861, v);
		if constexpr (P == 864) set(862, v);
		if constexpr (P == 865) set(863, v);
		if constexpr (P == 866) set(864, v);
		if constexpr (P == 867) set(865, v);
		if constexpr (P == 868) set(866, v);
		if constexpr (P == 869) set(867, v);
		if constexpr (P == 870) set(868, v);
		if constexpr (P == 871) set(869, v);
		if constexpr (P == 872) set(870, v);
		if constexpr (P == 873) set(871, v);
		if constexpr (P == 874) set(872, v);
		if constexpr (P == 875) set(873, v);
		if constexpr (P == 876) set(874, v);
		if constexpr (P == 877) set(875, v);
		if constexpr (P == 878) set(876, v);
		if constexpr (P == 879) set(877, v);
		if constexpr (P == 880) set(878, v);
		if constexpr (P == 881) set(879, v);
		if constexpr (P == 882) set(880, v);
		if constexpr (P == 883) set(881, v);
		if constexpr (P == 884) set(882, v);
		if constexpr (P == 885) set(883, v);
		if constexpr (P == 886) set(884, v);
		if constexpr (P == 887) set(885, v);
		if constexpr (P == 888) set(886, v);
		if constexpr (P == 889) set(887, v);
		if constexpr (P == 890) set(888, v);
		if constexpr (P == 891) set(889, v);
		if constexpr (P == 892) set(890, v);
		if constexpr (P == 893) set(891, v);
		if constexpr (P == 894) set(892, v);
		if constexpr (P == 895) set(893, v);
		if constexpr (P == 896) set(894, v);
		if constexpr (P == 897) set(895, v);
		if constexpr (P == 898) set(896, v);
		if constexpr (P == 899) set(897, v);
		if constexpr (P == 900) set(898, v);
		if constexpr (P == 901) set(899, v);
		if constexpr (P == 902) set(900, v);
		if constexpr (P == 903) set(901, v);
		if constexpr (P == 904) set(902, v);
		if constexpr (P == 905) set(903, v);
		if constexpr (P == 906) set(904, v);
		if constexpr (P == 907) set(905, v);
		if constexpr (P == 908) set(906, v);
		if constexpr (P == 909) set(907, v);
		if constexpr (P == 910) set(908, v);
		if constexpr (P == 911) set(909, v);
		if constexpr (P == 912) set(910, v);
		if constexpr (P == 913) set(911, v);
		if constexpr (P == 914) set(912, v);
		if constexpr (P == 915) set(913, v);
		if constexpr (P == 916) set(914, v);
		if constexpr (P == 917) set(915, v);
		if constexpr (P == 918) set(916, v);
		if constexpr (P == 919) set(917, v);
		if constexpr (P == 920) set(918, v);
		if constexpr (P == 921) set(919, v);
		if constexpr (P == 922) set(920, v);
		if constexpr (P == 923) set(921, v);
		if constexpr (P == 924) set(922, v);
		if constexpr (P == 925) set(923, v);
		if constexpr (P == 926) set(924, v);
		if constexpr (P == 927) set(925, v);
		if constexpr (P == 928) set(926, v);
		if constexpr (P == 929) set(927, v);
		if constexpr (P == 930) set(928, v);
		if constexpr (P == 931) set(929, v);
		if constexpr (P == 932) set(930, v);
		if constexpr (P == 933) set(931, v);
		if constexpr (P == 934) set(932, v);
		if constexpr (P == 935) set(933, v);
		if constexpr (P == 936) set(934, v);
		if constexpr (P == 937) set(935, v);
		if constexpr (P == 938) set(936, v);
		if constexpr (P == 939) set(937, v);
		if constexpr (P == 940) set(938, v);
		if constexpr (P == 941) set(939, v);
		if constexpr (P == 942) set(940, v);
		if constexpr (P == 943) set(941, v);
		if constexpr (P == 944) set(942, v);
		if constexpr (P == 945) set(943, v);
		if constexpr (P == 946) set(944, v);
		if constexpr (P == 947) set(945, v);
		if constexpr (P == 948) set(946, v);
		if constexpr (P == 949) set(947, v);
		if constexpr (P == 950) set(948, v);
		if constexpr (P == 951) set(949, v);
		if constexpr (P == 952) set(950, v);
		if constexpr (P == 953) set(951, v);
		if constexpr (P == 954) set(952, v);
		if constexpr (P == 955) set(953, v);
		if constexpr (P == 956) set(954, v);
		if constexpr (P == 957) set(955, v);
		if constexpr (P == 958) set(956, v);
		if constexpr (P == 959) set(957, v);
		if constexpr (P == 960) set(958, v);
		if constexpr (P == 961) set(959, v);
		if constexpr (P == 962) set(960, v);
		if constexpr (P == 963) set(961, v);
		if constexpr (P == 964) set(962, v);
		if constexpr (P == 965) set(963, v);
		if constexpr (P == 966) set(964, v);
		if constexpr (P == 967) set(965, v);
		if constexpr (P == 968) set(966, v);
		if constexpr (P == 969) set(967, v);
		if constexpr (P == 970) set(968, v);
		if constexpr (P == 971) set(969, v);
		if constexpr (P == 972) set(970, v);
		if constexpr (P == 973) set(971, v);
		if constexpr (P == 974) set(972, v);
		if constexpr (P == 975) set(973, v);
		if constexpr (P == 976) set(974, v);
		if constexpr (P == 977) set(975, v);
		if constexpr (P == 978) set(976, v);
		if constexpr (P == 979) set(977, v);
		if constexpr (P == 980) set(978, v);
		if constexpr (P == 981) set(979, v);
		if constexpr (P == 982) set(980, v);
		if constexpr (P == 983) set(981, v);
		if constexpr (P == 984) set(982, v);
		if constexpr (P == 985) set(983, v);
		if constexpr (P == 986) set(984, v);
		if constexpr (P == 987) set(985, v);
		if constexpr (P == 988) set(986, v);
		if constexpr (P == 989) set(987, v);
		if constexpr (P == 990) set(988, v);
		if constexpr (P == 991) set(989, v);
		if constexpr (P == 992) set(990, v);
		if constexpr (P == 993) set(991, v);
		if constexpr (P == 994) set(992, v);
		if constexpr (P == 995) set(993, v);
		if constexpr (P == 996) set(994, v);
		if constexpr (P == 997) set(995, v);
		if constexpr (P == 998) set(996, v);
		if constexpr (P == 999) set(997, v);
		if constexpr (P == 1000) set(998, v);
		if constexpr (P == 1001) set(999, v);
		if constexpr (P == 1002) set(1000, v);
		if constexpr (P == 1003) set(1001, v);
		if constexpr (P == 1004) set(1002, v);
		if constexpr (P == 1005) set(1003, v);
		if constexpr (P == 1006) set(1004, v);
		if constexpr (P == 1007) set(1005, v);
		if constexpr (P == 1008) set(1006, v);
		if constexpr (P == 1009) set(1007, v);
		if constexpr (P == 1010) set(1008, v);
		if constexpr (P == 1011) set(1009, v);
		if constexpr (P == 1012) set(1010, v);
		if constexpr (P == 1013) set(1011, v);
		if constexpr (P == 1014) set(1012, v);
		if constexpr (P == 1015) set(1013, v);
		if constexpr (P == 1016) set(1014, v);
		if constexpr (P == 1017) set(1015, v);
		if constexpr (P == 1018) set(1016, v);
		if constexpr (P == 1019) set(1017, v);
		if constexpr (P == 1020) set(1018, v);
		if constexpr (P == 1021) set(1019, v);
		if constexpr (P == 1022) set(1020, v);
		if constexpr (P == 1023) set(1021, v);
		if constexpr (P == 1024) set(1022, v);
		if constexpr (P == 1025) set(1023, v);
		if constexpr (P == 1026) set(1024, v);
		if constexpr (P == 1027) set(1025, v);
		if constexpr (P == 1028) set(1026, v);
		if constexpr (P == 1029) set(1027, v);
		if constexpr (P == 1030) set(1028, v);
		if constexpr (P == 1031) set(1029, v);
		if constexpr (P == 1032) set(1030, v);
		if constexpr (P == 1033) set(1031, v);
		if constexpr (P == 1034) set(1032, v);
		if constexpr (P == 1035) set(1033, v);
		if constexpr (P == 1036) set(1034, v);
		if constexpr (P == 1037) set(1035, v);
		if constexpr (P == 1038) set(1036, v);
		if constexpr (P == 1039) set(1037, v);
		if constexpr (P == 1040) set(1038, v);
		if constexpr (P == 1041) set(1039, v);
		if constexpr (P == 1042) set(1040, v);
		if constexpr (P == 1043) set(1041, v);
		if constexpr (P == 1044) set(1042, v);
		if constexpr (P == 1045) set(1043, v);
		if constexpr (P == 1046) set(1044, v);
		if constexpr (P == 1047) set(1045, v);
		if constexpr (P == 1048) set(1046, v);
		if constexpr (P == 1049) set(1047, v);
		if constexpr (P == 1050) set(1048, v);
		if constexpr (P == 1051) set(1049, v);
		if constexpr (P == 1052) set(1050, v);
		if constexpr (P == 1053) set(1051, v);
		if constexpr (P == 1054) set(1052, v);
		if constexpr (P == 1055) set(1053, v);
		if constexpr (P == 1056) set(1054, v);
		if constexpr (P == 1057) set(1055, v);
		if constexpr (P == 1058) set(1056, v);
		if constexpr (P == 1059) set(1057, v);
		if constexpr (P == 1060) set(1058, v);
		if constexpr (P == 1061) set(1059, v);
		if constexpr (P == 1062) set(1060, v);
		if constexpr (P == 1063) set(1061, v);
		if constexpr (P == 1064) set(1062, v);
		if constexpr (P == 1065) set(1063, v);
		if constexpr (P == 1066) set(1064, v);
		if constexpr (P == 1067) set(1065, v);
		if constexpr (P == 1068) set(1066, v);
		if constexpr (P == 1069) set(1067, v);
		if constexpr (P == 1070) set(1068, v);
		if constexpr (P == 1071) set(1069, v);
		if constexpr (P == 1072) set(1070, v);
		if constexpr (P == 1073) set(1071, v);
		if constexpr (P == 1074) set(1072, v);
		if constexpr (P == 1075) set(1073, v);
		if constexpr (P == 1076) set(1074, v);
		if constexpr (P == 1077) set(1075, v);
		if constexpr (P == 1078) set(1076, v);
		if constexpr (P == 1079) set(1077, v);
		if constexpr (P == 1080) set(1078, v);
		if constexpr (P == 1081) set(1079, v);
		if constexpr (P == 1082) set(1080, v);
		if constexpr (P == 1083) set(1081, v);
		if constexpr (P == 1084) set(1082, v);
		if constexpr (P == 1085) set(1083, v);
		if constexpr (P == 1086) set(1084, v);
		if constexpr (P == 1087) set(1085, v);
		if constexpr (P == 1088) set(1086, v);
		if constexpr (P == 1089) set(1087, v);
		if constexpr (P == 1090) set(1088, v);
		if constexpr (P == 1091) set(1089, v);
		if constexpr (P == 1092) set(1090, v);
		if constexpr (P == 1093) set(1091, v);
		if constexpr (P == 1094) set(1092, v);
		if constexpr (P == 1095) set(1093, v);
		if constexpr (P == 1096) set(1094, v);
		if constexpr (P == 1097) set(1095, v);
		if constexpr (P == 1098) set(1096, v);
		if constexpr (P == 1099) set(1097, v);
		if constexpr (P == 1100) set(1098, v);
		if constexpr (P == 1101) set(1099, v);
		if constexpr (P == 1102) set(1100, v);
		if constexpr (P == 1103) set(1101, v);
		if constexpr (P == 1104) set(1102, v);
		if constexpr (P == 1105) set(1103, v);
		if constexpr (P == 1106) set(1104, v);
		if constexpr (P == 1107) set(1105, v);
		if constexpr (P == 1108) set(1106, v);
		if constexpr (P == 1109) set(1107, v);
		if constexpr (P == 1110) set(1108, v);
		if constexpr (P == 1111) set(1109, v);
		if constexpr (P == 1112) set(1110, v);
		if constexpr (P == 1113) set(1111, v);
		if constexpr (P == 1114) set(1112, v);
		if constexpr (P == 1115) set(1113, v);
		if constexpr (P == 1116) set(1114, v);
		if constexpr (P == 1117) set(1115, v);
		if constexpr (P == 1118) set(1116, v);
		if constexpr (P == 1119) set(1117, v);
		if constexpr (P == 1120) set(1118, v);
		if constexpr (P == 1121) set(1119, v);
		if constexpr (P == 1122) set(1120, v);
		if constexpr (P == 1123) set(1121, v);
		if constexpr (P == 1124) set(1122, v);
		if constexpr (P == 1125) set(1123, v);
		if constexpr (P == 1126) set(1124, v);
		if constexpr (P == 1127) set(1125, v);
		if constexpr (P == 1128) set(1126, v);
		if constexpr (P == 1129) set(1127, v);
		if constexpr (P == 1130) set(1128, v);
		if constexpr (P == 1131) set(1129, v);
		if constexpr (P == 1132) set(1130, v);
		if constexpr (P == 1133) set(1131, v);
		if constexpr (P == 1134) set(1132, v);
		if constexpr (P == 1135) set(1133, v);
		if constexpr (P == 1136) set(1134, v);
		if constexpr (P == 1137) set(1135, v);
		if constexpr (P == 1138) set(1136, v);
		if constexpr (P == 1139) set(1137, v);
		if constexpr (P == 1140) set(1138, v);
		if constexpr (P == 1141) set(1139, v);
		if constexpr (P == 1142) set(1140, v);
		if constexpr (P == 1143) set(1141, v);
		if constexpr (P == 1144) set(1142, v);
		if constexpr (P == 1145) set(1143, v);
		if constexpr (P == 1146) set(1144, v);
		if constexpr (P == 1147) set(1145, v);
		if constexpr (P == 1148) set(1146, v);
		if constexpr (P == 1149) set(1147, v);
		if constexpr (P == 1150) set(1148, v);
		if constexpr (P == 1151) set(1149, v);
		if constexpr (P == 1152) set(1150, v);
		if constexpr (P == 1153) set(1151, v);
		if constexpr (P == 1154) set(1152, v);
		if constexpr (P == 1155) set(1153, v);
		if constexpr (P == 1156) set(1154, v);
		if constexpr (P == 1157) set(1155, v);
		if constexpr (P == 1158) set(1156, v);
		if constexpr (P == 1159) set(1157, v);
		if constexpr (P == 1160) set(1158, v);
		if constexpr (P == 1161) set(1159, v);
		if constexpr (P == 1162) set(1160, v);
		if constexpr (P == 1163) set(1161, v);
		if constexpr (P == 1164) set(1162, v);
		if constexpr (P == 1165) set(1163, v);
		if constexpr (P == 1166) set(1164, v);
		if constexpr (P == 1167) set(1165, v);
		if constexpr (P == 1168) set(1166, v);
		if constexpr (P == 1169) set(1167, v);
		if constexpr (P == 1170) set(1168, v);
		if constexpr (P == 1171) set(1169, v);
		if constexpr (P == 1172) set(1170, v);
		if constexpr (P == 1173) set(1171, v);
		if constexpr (P == 1174) set(1172, v);
		if constexpr (P == 1175) set(1173, v);
		if constexpr (P == 1176) set(1174, v);
		if constexpr (P == 1177) set(1175, v);
		if constexpr (P == 1178) set(1176, v);
		if constexpr (P == 1179) set(1177, v);
		if constexpr (P == 1180) set(1178, v);
		if constexpr (P == 1181) set(1179, v);
		if constexpr (P == 1182) set(1180, v);
		if constexpr (P == 1183) set(1181, v);
		if constexpr (P == 1184) set(1182, v);
		if constexpr (P == 1185) set(1183, v);
		if constexpr (P == 1186) set(1184, v);
		if constexpr (P == 1187) set(1185, v);
		if constexpr (P == 1188) set(1186, v);
		if constexpr (P == 1189) set(1187, v);
		if constexpr (P == 1190) set(1188, v);
		if constexpr (P == 1191) set(1189, v);
		if constexpr (P == 1192) set(1190, v);
		if constexpr (P == 1193) set(1191, v);
		if constexpr (P == 1194) set(1192, v);
		if constexpr (P == 1195) set(1193, v);
		if constexpr (P == 1196) set(1194, v);
		if constexpr (P == 1197) set(1195, v);
		if constexpr (P == 1198) set(1196, v);
		if constexpr (P == 1199) set(1197, v);
		if constexpr (P == 1200) set(1198, v);
		if constexpr (P == 1201) set(1199, v);
		if constexpr (P == 1202) set(1200, v);
		if constexpr (P == 1203) set(1201, v);
		if constexpr (P == 1204) set(1202, v);
		if constexpr (P == 1205) set(1203, v);
		if constexpr (P == 1206) set(1204, v);
		if constexpr (P == 1207) set(1205, v);
		if constexpr (P == 1208) set(1206, v);
		if constexpr (P == 1209) set(1207, v);
		if constexpr (P == 1210) set(1208, v);
		if constexpr (P == 1211) set(1209, v);
		if constexpr (P == 1212) set(1210, v);
		if constexpr (P == 1213) set(1211, v);
		if constexpr (P == 1214) set(1212, v);
		if constexpr (P == 1215) set(1213, v);
		if constexpr (P == 1216) set(1214, v);
		if constexpr (P == 1217) set(1215, v);
		if constexpr (P == 1218) set(1216, v);
		if constexpr (P == 1219) set(1217, v);
		if constexpr (P == 1220) set(1218, v);
		if constexpr (P == 1221) set(1219, v);
		if constexpr (P == 1222) set(1220, v);
		if constexpr (P == 1223) set(1221, v);
		if constexpr (P == 1224) set(1222, v);
		if constexpr (P == 1225) set(1223, v);
		if constexpr (P == 1226) set(1224, v);
		if constexpr (P == 1227) set(1225, v);
		if constexpr (P == 1228) set(1226, v);
		if constexpr (P == 1229) set(1227, v);
		if constexpr (P == 1230) set(1228, v);
		if constexpr (P == 1231) set(1229, v);
		if constexpr (P == 1232) set(1230, v);
		if constexpr (P == 1233) set(1231, v);
		if constexpr (P == 1234) set(1232, v);
		if constexpr (P == 1235) set(1233, v);
		if constexpr (P == 1236) set(1234, v);
		if constexpr (P == 1237) set(1235, v);
		if constexpr (P == 1238) set(1236, v);
		if constexpr (P == 1239) set(1237, v);
		if constexpr (P == 1240) set(1238, v);
		if constexpr (P == 1241) set(1239, v);
		if constexpr (P == 1242) set(1240, v);
		if constexpr (P == 1243) set(1241, v);
		if constexpr (P == 1244) set(1242, v);
		if constexpr (P == 1245) set(1243, v);
		if constexpr (P == 1246) set(1244, v);
		if constexpr (P == 1247) set(1245, v);
		if constexpr (P == 1248) set(1246, v);
		if constexpr (P == 1249) set(1247, v);
		if constexpr (P == 1250) set(1248, v);
		if constexpr (P == 1251) set(1249, v);
		if constexpr (P == 1252) set(1250, v);
		if constexpr (P == 1253) set(1251, v);
		if constexpr (P == 1254) set(1252, v);
		if constexpr (P == 1255) set(1253, v);
		if constexpr (P == 1256) set(1254, v);
		if constexpr (P == 1257) set(1255, v);
		if constexpr (P == 1258) set(1256, v);
		if constexpr (P == 1259) set(1257, v);
		if constexpr (P == 1260) set(1258, v);
		if constexpr (P == 1261) set(1259, v);
		if constexpr (P == 1262) set(1260, v);
		if constexpr (P == 1263) set(1261, v);
		if constexpr (P == 1264) set(1262, v);
		if constexpr (P == 1265) set(1263, v);
		if constexpr (P == 1266) set(1264, v);
		if constexpr (P == 1267) set(1265, v);
		if constexpr (P == 1268) set(1266, v);
		if constexpr (P == 1269) set(1267, v);
		if constexpr (P == 1270) set(1268, v);
		if constexpr (P == 1271) set(1269, v);
		if constexpr (P == 1272) set(1270, v);
		if constexpr (P == 1273) set(1271, v);
		if constexpr (P == 1274) set(1272, v);
		if constexpr (P == 1275) set(1273, v);
		if constexpr (P == 1276) set(1274, v);
		if constexpr (P == 1277) set(1275, v);
		if constexpr (P == 1278) set(1276, v);
		if constexpr (P == 1279) set(1277, v);
		if constexpr (P == 1280) set(1278, v);
		if constexpr (P == 1281) set(1279, v);
		if constexpr (P == 1282) set(1280, v);
		if constexpr (P == 1283) set(1281, v);
		if constexpr (P == 1284) set(1282, v);
		if constexpr (P == 1285) set(1283, v);
		if constexpr (P == 1286) set(1284, v);
		if constexpr (P == 1287) set(1285, v);
		if constexpr (P == 1288) set(1286, v);
		if constexpr (P == 1289) set(1287, v);
		if constexpr (P == 1290) set(1288, v);
		if constexpr (P == 1291) set(1289, v);
		if constexpr (P == 1292) set(1290, v);
		if constexpr (P == 1293) set(1291, v);
		if constexpr (P == 1294) set(1292, v);
		if constexpr (P == 1295) set(1293, v);
		if constexpr (P == 1296) set(1294, v);
		if constexpr (P == 1297) set(1295, v);
		if constexpr (P == 1298) set(1296, v);
		if constexpr (P == 1299) set(1297, v);
		if constexpr (P == 1300) set(1298, v);
		if constexpr (P == 1301) set(1299, v);
		if constexpr (P == 1302) set(1300, v);
		if constexpr (P == 1303) set(1301, v);
		if constexpr (P == 1304) set(1302, v);
		if constexpr (P == 1305) set(1303, v);
		if constexpr (P == 1306) set(1304, v);
		if constexpr (P == 1307) set(1305, v);
		if constexpr (P == 1308) set(1306, v);
		if constexpr (P == 1309) set(1307, v);
		if constexpr (P == 1310) set(1308, v);
		if constexpr (P == 1311) set(1309, v);
		if constexpr (P == 1312) set(1310, v);
		if constexpr (P == 1313) set(1311, v);
		if constexpr (P == 1314) set(1312, v);
		if constexpr (P == 1315) set(1313, v);
		if constexpr (P == 1316) set(1314, v);
		if constexpr (P == 1317) set(1315, v);
		if constexpr (P == 1318) set(1316, v);
		if constexpr (P == 1319) set(1317, v);
		if constexpr (P == 1320) set(1318, v);
		if constexpr (P == 1321) set(1319, v);
		if constexpr (P == 1322) set(1320, v);
		if constexpr (P == 1323) set(1321, v);
		if constexpr (P == 1324) set(1322, v);
		if constexpr (P == 1325) set(1323, v);
		if constexpr (P == 1326) set(1324, v);
		if constexpr (P == 1327) set(1325, v);
		if constexpr (P == 1328) set(1326, v);
		if constexpr (P == 1329) set(1327, v);
		if constexpr (P == 1330) set(1328, v);
		if constexpr (P == 1331) set(1329, v);
		if constexpr (P == 1332) set(1330, v);
		if constexpr (P == 1333) set(1331, v);
		if constexpr (P == 1334) set(1332, v);
		if constexpr (P == 1335) set(1333, v);
		if constexpr (P == 1336) set(1334, v);
		if constexpr (P == 1337) set(1335, v);
		if constexpr (P == 1338) set(1336, v);
		if constexpr (P == 1339) set(1337, v);
		if constexpr (P == 1340) set(1338, v);
		if constexpr (P == 1341) set(1339, v);
		if constexpr (P == 1342) set(1340, v);
		if constexpr (P == 1343) set(1341, v);
		if constexpr (P == 1344) set(1342, v);
		if constexpr (P == 1345) set(1343, v);
		if constexpr (P == 1346) set(1344, v);
		if constexpr (P == 1347) set(1345, v);
		if constexpr (P == 1348) set(1346, v);
		if constexpr (P == 1349) set(1347, v);
		if constexpr (P == 1350) set(1348, v);
		if constexpr (P == 1351) set(1349, v);
		if constexpr (P == 1352) set(1350, v);
		if constexpr (P == 1353) set(1351, v);
		if constexpr (P == 1354) set(1352, v);
		if constexpr (P == 1355) set(1353, v);
		if constexpr (P == 1356) set(1354, v);
		if constexpr (P == 1357) set(1355, v);
		if constexpr (P == 1358) set(1356, v);
		if constexpr (P == 1359) set(1357, v);
		if constexpr (P == 1360) set(1358, v);
		if constexpr (P == 1361) set(1359, v);
		if constexpr (P == 1362) set(1360, v);
		if constexpr (P == 1363) set(1361, v);
		if constexpr (P == 1364) set(1362, v);
		if constexpr (P == 1365) set(1363, v);
		if constexpr (P == 1366) set(1364, v);
		if constexpr (P == 1367) set(1365, v);
		if constexpr (P == 1368) set(1366, v);
		if constexpr (P == 1369) set(1367, v);
		if constexpr (P == 1370) set(1368, v);
		if constexpr (P == 1371) set(1369, v);
		if constexpr (P == 1372) set(1370, v);
		if constexpr (P == 1373) set(1371, v);
		if constexpr (P == 1374) set(1372, v);
		if constexpr (P == 1375) set(1373, v);
		if constexpr (P == 1376) set(1374, v);
		if constexpr (P == 1377) set(1375, v);
		if constexpr (P == 1378) set(1376, v);
		if constexpr (P == 1379) set(1377, v);
		if constexpr (P == 1380) set(1378, v);
		if constexpr (P == 1381) set(1379, v);
		if constexpr (P == 1382) set(1380, v);
		if constexpr (P == 1383) set(1381, v);
		if constexpr (P == 1384) set(1382, v);
		if constexpr (P == 1385) set(1383, v);
		if constexpr (P == 1386) set(1384, v);
		if constexpr (P == 1387) set(1385, v);
		if constexpr (P == 1388) set(1386, v);
		if constexpr (P == 1389) set(1387, v);
		if constexpr (P == 1390) set(1388, v);
		if constexpr (P == 1391) set(1389, v);
		if constexpr (P == 1392) set(1390, v);
		if constexpr (P == 1393) set(1391, v);
		if constexpr (P == 1394) set(1392, v);
		if constexpr (P == 1395) set(1393, v);
		if constexpr (P == 1396) set(1394, v);
		if constexpr (P == 1397) set(1395, v);
		if constexpr (P == 1398) set(1396, v);
		if constexpr (P == 1399) set(1397, v);
		if constexpr (P == 1400) set(1398, v);
		if constexpr (P == 1401) set(1399, v);
		if constexpr (P == 1402) set(1400, v);
		if constexpr (P == 1403) set(1401, v);
		if constexpr (P == 1404) set(1402, v);
		if constexpr (P == 1405) set(1403, v);
		if constexpr (P == 1406) set(1404, v);
		if constexpr (P == 1407) set(1405, v);
		if constexpr (P == 1408) set(1406, v);
		if constexpr (P == 1409) set(1407, v);
		if constexpr (P == 1410) set(1408, v);
		if constexpr (P == 1411) set(1409, v);
		if constexpr (P == 1412) set(1410, v);
		if constexpr (P == 1413) set(1411, v);
		if constexpr (P == 1414) set(1412, v);
		if constexpr (P == 1415) set(1413, v);
		if constexpr (P == 1416) set(1414, v);
		if constexpr (P == 1417) set(1415, v);
		if constexpr (P == 1418) set(1416, v);
		if constexpr (P == 1419) set(1417, v);
		if constexpr (P == 1420) set(1418, v);
		if constexpr (P == 1421) set(1419, v);
		if constexpr (P == 1422) set(1420, v);
		if constexpr (P == 1423) set(1421, v);
		if constexpr (P == 1424) set(1422, v);
		if constexpr (P == 1425) set(1423, v);
		if constexpr (P == 1426) set(1424, v);
		if constexpr (P == 1427) set(1425, v);
		if constexpr (P == 1428) set(1426, v);
		if constexpr (P == 1429) set(1427, v);
		if constexpr (P == 1430) set(1428, v);
		if constexpr (P == 1431) set(1429, v);
		if constexpr (P == 1432) set(1430, v);
		if constexpr (P == 1433) set(1431, v);
		if constexpr (P == 1434) set(1432, v);
		if constexpr (P == 1435) set(1433, v);
		if constexpr (P == 1436) set(1434, v);
		if constexpr (P == 1437) set(1435, v);
		if constexpr (P == 1438) set(1436, v);
		if constexpr (P == 1439) set(1437, v);
		if constexpr (P == 1440) set(1438, v);
		if constexpr (P == 1441) set(1439, v);
		if constexpr (P == 1442) set(1440, v);
		if constexpr (P == 1443) set(1441, v);
		if constexpr (P == 1444) set(1442, v);
		if constexpr (P == 1445) set(1443, v);
		if constexpr (P == 1446) set(1444, v);
		if constexpr (P == 1447) set(1445, v);
		if constexpr (P == 1448) set(1446, v);
		if constexpr (P == 1449) set(1447, v);
		if constexpr (P == 1450) set(1448, v);
		if constexpr (P == 1451) set(1449, v);
		if constexpr (P == 1452) set(1450, v);
		if constexpr (P == 1453) set(1451, v);
		if constexpr (P == 1454) set(1452, v);
		if constexpr (P == 1455) set(1453, v);
		if constexpr (P == 1456) set(1454, v);
		if constexpr (P == 1457) set(1455, v);
		if constexpr (P == 1458) set(1456, v);
		if constexpr (P == 1459) set(1457, v);
		if constexpr (P == 1460) set(1458, v);
		if constexpr (P == 1461) set(1459, v);
		if constexpr (P == 1462) set(1460, v);
		if constexpr (P == 1463) set(1461, v);
		if constexpr (P == 1464) set(1462, v);
		if constexpr (P == 1465) set(1463, v);
		if constexpr (P == 1466) set(1464, v);
		if constexpr (P == 1467) set(1465, v);
		if constexpr (P == 1468) set(1466, v);
		if constexpr (P == 1469) set(1467, v);
		if constexpr (P == 1470) set(1468, v);
		if constexpr (P == 1471) set(1469, v);
		if constexpr (P == 1472) set(1470, v);
		if constexpr (P == 1473) set(1471, v);
		if constexpr (P == 1474) set(1472, v);
		if constexpr (P == 1475) set(1473, v);
		if constexpr (P == 1476) set(1474, v);
		if constexpr (P == 1477) set(1475, v);
		if constexpr (P == 1478) set(1476, v);
		if constexpr (P == 1479) set(1477, v);
		if constexpr (P == 1480) set(1478, v);
		if constexpr (P == 1481) set(1479, v);
		if constexpr (P == 1482) set(1480, v);
		if constexpr (P == 1483) set(1481, v);
		if constexpr (P == 1484) set(1482, v);
		if constexpr (P == 1485) set(1483, v);
		if constexpr (P == 1486) set(1484, v);
		if constexpr (P == 1487) set(1485, v);
		if constexpr (P == 1488) set(1486, v);
		if constexpr (P == 1489) set(1487, v);
		if constexpr (P == 1490) set(1488, v);
		if constexpr (P == 1491) set(1489, v);
		if constexpr (P == 1492) set(1490, v);
		if constexpr (P == 1493) set(1491, v);
		if constexpr (P == 1494) set(1492, v);
		if constexpr (P == 1495) set(1493, v);
		if constexpr (P == 1496) set(1494, v);
		if constexpr (P == 1497) set(1495, v);
		if constexpr (P == 1498) set(1496, v);
		if constexpr (P == 1499) set(1497, v);
		if constexpr (P == 1500) set(1498, v);
		if constexpr (P == 1501) set(1499, v);
		if constexpr (P == 1502) set(1500, v);
		if constexpr (P == 1503) set(1501, v);
		if constexpr (P == 1504) set(1502, v);
		if constexpr (P == 1505) set(1503, v);
		if constexpr (P == 1506) set(1504, v);
		if constexpr (P == 1507) set(1505, v);
		if constexpr (P == 1508) set(1506, v);
		if constexpr (P == 1509) set(1507, v);
		if constexpr (P == 1510) set(1508, v);
		if constexpr (P == 1511) set(1509, v);
		if constexpr (P == 1512) set(1510, v);
		if constexpr (P == 1513) set(1511, v);
		if constexpr (P == 1514) set(1512, v);
		if constexpr (P == 1515) set(1513, v);
		if constexpr (P == 1516) set(1514, v);
		if constexpr (P == 1517) set(1515, v);
		if constexpr (P == 1518) set(1516, v);
		if constexpr (P == 1519) set(1517, v);
		if constexpr (P == 1520) set(1518, v);
		if constexpr (P == 1521) set(1519, v);
		if constexpr (P == 1522) set(1520, v);
		if constexpr (P == 1523) set(1521, v);
		if constexpr (P == 1524) set(1522, v);
		if constexpr (P == 1525) set(1523, v);
		if constexpr (P == 1526) set(1524, v);
		if constexpr (P == 1527) set(1525, v);
		if constexpr (P == 1528) set(1526, v);
		if constexpr (P == 1529) set(1527, v);
		if constexpr (P == 1530) set(1528, v);
		if constexpr (P == 1531) set(1529, v);
		if constexpr (P == 1532) set(1530, v);
		if constexpr (P == 1533) set(1531, v);
		if constexpr (P == 1534) set(1532, v);
		if constexpr (P == 1535) set(1533, v);
		if constexpr (P == 1536) set(1534, v);
		if constexpr (P == 1537) set(1535, v);
		if constexpr (P == 1538) set(1536, v);
		if constexpr (P == 1539) set(1537, v);
		if constexpr (P == 1540) set(1538, v);
		if constexpr (P == 1541) set(1539, v);
		if constexpr (P == 1542) set(1540, v);
		if constexpr (P == 1543) set(1541, v);
		if constexpr (P == 1544) set(1542, v);
		if constexpr (P == 1545) set(1543, v);
		if constexpr (P == 1546) set(1544, v);
		if constexpr (P == 1547) set(1545, v);
		if constexpr (P == 1548) set(1546, v);
		if constexpr (P == 1549) set(1547, v);
		if constexpr (P == 1550) set(1548, v);
		if constexpr (P == 1551) set(1549, v);
		if constexpr (P == 1552) set(1550, v);
		if constexpr (P == 1553) set(1551, v);
		if constexpr (P == 1554) set(1552, v);
		if constexpr (P == 1555) set(1553, v);
		if constexpr (P == 1556) set(1554, v);
		if constexpr (P == 1557) set(1555, v);
		if constexpr (P == 1558) set(1556, v);
		if constexpr (P == 1559) set(1557, v);
		if constexpr (P == 1560) set(1558, v);
		if constexpr (P == 1561) set(1559, v);
		if constexpr (P == 1562) set(1560, v);
		if constexpr (P == 1563) set(1561, v);
		if constexpr (P == 1564) set(1562, v);
		if constexpr (P == 1565) set(1563, v);
		if constexpr (P == 1566) set(1564, v);
		if constexpr (P == 1567) set(1565, v);
		if constexpr (P == 1568) set(1566, v);
		if constexpr (P == 1569) set(1567, v);
		if constexpr (P == 1570) set(1568, v);
		if constexpr (P == 1571) set(1569, v);
		if constexpr (P == 1572) set(1570, v);
		if constexpr (P == 1573) set(1571, v);
		if constexpr (P == 1574) set(1572, v);
		if constexpr (P == 1575) set(1573, v);
		if constexpr (P == 1576) set(1574, v);
		if constexpr (P == 1577) set(1575, v);
		if constexpr (P == 1578) set(1576, v);
		if constexpr (P == 1579) set(1577, v);
		if constexpr (P == 1580) set(1578, v);
		if constexpr (P == 1581) set(1579, v);
		if constexpr (P == 1582) set(1580, v);
		if constexpr (P == 1583) set(1581, v);
		if constexpr (P == 1584) set(1582, v);
		if constexpr (P == 1585) set(1583, v);
		if constexpr (P == 1586) set(1584, v);
		if constexpr (P == 1587) set(1585, v);
		if constexpr (P == 1588) set(1586, v);
		if constexpr (P == 1589) set(1587, v);
		if constexpr (P == 1590) set(1588, v);
		if constexpr (P == 1591) set(1589, v);
		if constexpr (P == 1592) set(1590, v);
		if constexpr (P == 1593) set(1591, v);
		if constexpr (P == 1594) set(1592, v);
		if constexpr (P == 1595) set(1593, v);
		if constexpr (P == 1596) set(1594, v);
		if constexpr (P == 1597) set(1595, v);
		if constexpr (P == 1598) set(1596, v);
		if constexpr (P == 1599) set(1597, v);
		if constexpr (P == 1600) set(1598, v);
		if constexpr (P == 1601) set(1599, v);
		if constexpr (P == 1602) set(1600, v);
		if constexpr (P == 1603) set(1601, v);
		if constexpr (P == 1604) set(1602, v);
		if constexpr (P == 1605) set(1603, v);
		if constexpr (P == 1606) set(1604, v);
		if constexpr (P == 1607) set(1605, v);
		if constexpr (P == 1608) set(1606, v);
		if constexpr (P == 1609) set(1607, v);
		if constexpr (P == 1610) set(1608, v);
		if constexpr (P == 1611) set(1609, v);
		if constexpr (P == 1612) set(1610, v);
		if constexpr (P == 1613) set(1611, v);
		if constexpr (P == 1614) set(1612, v);
		if constexpr (P == 1615) set(1613, v);
		if constexpr (P == 1616) set(1614, v);
		if constexpr (P == 1617) set(1615, v);
		if constexpr (P == 1618) set(1616, v);
		if constexpr (P == 1619) set(1617, v);
		if constexpr (P == 1620) set(1618, v);
		if constexpr (P == 1621) set(1619, v);
		if constexpr (P == 1622) set(1620, v);
		if constexpr (P == 1623) set(1621, v);
		if constexpr (P == 1624) set(1622, v);
		if constexpr (P == 1625) set(1623, v);
		if constexpr (P == 1626) set(1624, v);
		if constexpr (P == 1627) set(1625, v);
		if constexpr (P == 1628) set(1626, v);
		if constexpr (P == 1629) set(1627, v);
		if constexpr (P == 1630) set(1628, v);
		if constexpr (P == 1631) set(1629, v);
		if constexpr (P == 1632) set(1630, v);
		if constexpr (P == 1633) set(1631, v);
		if constexpr (P == 1634) set(1632, v);
		if constexpr (P == 1635) set(1633, v);
		if constexpr (P == 1636) set(1634, v);
		if constexpr (P == 1637) set(1635, v);
		if constexpr (P == 1638) set(1636, v);
		if constexpr (P == 1639) set(1637, v);
		if constexpr (P == 1640) set(1638, v);
		if constexpr (P == 1641) set(1639, v);
		if constexpr (P == 1642) set(1640, v);
		if constexpr (P == 1643) set(1641, v);
		if constexpr (P == 1644) set(1642, v);
		if constexpr (P == 1645) set(1643, v);
		if constexpr (P == 1646) set(1644, v);
		if constexpr (P == 1647) set(1645, v);
		if constexpr (P == 1648) set(1646, v);
		if constexpr (P == 1649) set(1647, v);
		if constexpr (P == 1650) set(1648, v);
		if constexpr (P == 1651) set(1649, v);
		if constexpr (P == 1652) set(1650, v);
		if constexpr (P == 1653) set(1651, v);
		if constexpr (P == 1654) set(1652, v);
		if constexpr (P == 1655) set(1653, v);
		if constexpr (P == 1656) set(1654, v);
		if constexpr (P == 1657) set(1655, v);
		if constexpr (P == 1658) set(1656, v);
		if constexpr (P == 1659) set(1657, v);
		if constexpr (P == 1660) set(1658, v);
		if constexpr (P == 1661) set(1659, v);
		if constexpr (P == 1662) set(1660, v);
		if constexpr (P == 1663) set(1661, v);
		if constexpr (P == 1664) set(1662, v);
		if constexpr (P == 1665) set(1663, v);
		if constexpr (P == 1666) set(1664, v);
		if constexpr (P == 1667) set(1665, v);
		if constexpr (P == 1668) set(1666, v);
		if constexpr (P == 1669) set(1667, v);
		if constexpr (P == 1670) set(1668, v);
		if constexpr (P == 1671) set(1669, v);
		if constexpr (P == 1672) set(1670, v);
		if constexpr (P == 1673) set(1671, v);
		if constexpr (P == 1674) set(1672, v);
		if constexpr (P == 1675) set(1673, v);
		if constexpr (P == 1676) set(1674, v);
		if constexpr (P == 1677) set(1675, v);
		if constexpr (P == 1678) set(1676, v);
		if constexpr (P == 1679) set(1677, v);
		if constexpr (P == 1680) set(1678, v);
		if constexpr (P == 1681) set(1679, v);
		if constexpr (P == 1682) set(1680, v);
		if constexpr (P == 1683) set(1681, v);
		if constexpr (P == 1684) set(1682, v);
		if constexpr (P == 1685) set(1683, v);
		if constexpr (P == 1686) set(1684, v);
		if constexpr (P == 1687) set(1685, v);
		if constexpr (P == 1688) set(1686, v);
		if constexpr (P == 1689) set(1687, v);
		if constexpr (P == 1690) set(1688, v);
		if constexpr (P == 1691) set(1689, v);
		if constexpr (P == 1692) set(1690, v);
		if constexpr (P == 1693) set(1691, v);
		if constexpr (P == 1694) set(1692, v);
		if constexpr (P == 1695) set(1693, v);
		if constexpr (P == 1696) set(1694, v);
		if constexpr (P == 1697) set(1695, v);
		if constexpr (P == 1698) set(1696, v);
		if constexpr (P == 1699) set(1697, v);
		if constexpr (P == 1700) set(1698, v);
		if constexpr (P == 1701) set(1699, v);
		if constexpr (P == 1702) set(1700, v);
		if constexpr (P == 1703) set(1701, v);
		if constexpr (P == 1704) set(1702, v);
		if constexpr (P == 1705) set(1703, v);
		if constexpr (P == 1706) set(1704, v);
		if constexpr (P == 1707) set(1705, v);
		if constexpr (P == 1708) set(1706, v);
		if constexpr (P == 1709) set(1707, v);
		if constexpr (P == 1710) set(1708, v);
		if constexpr (P == 1711) set(1709, v);
		if constexpr (P == 1712) set(1710, v);
		if constexpr (P == 1713) set(1711, v);
		if constexpr (P == 1714) set(1712, v);
		if constexpr (P == 1715) set(1713, v);
		if constexpr (P == 1716) set(1714, v);
		if constexpr (P == 1717) set(1715, v);
		if constexpr (P == 1718) set(1716, v);
		if constexpr (P == 1719) set(1717, v);
		if constexpr (P == 1720) set(1718, v);
		if constexpr (P == 1721) set(1719, v);
		if constexpr (P == 1722) set(1720, v);
		if constexpr (P == 1723) set(1721, v);
		if constexpr (P == 1724) set(1722, v);
		if constexpr (P == 1725) set(1723, v);
		if constexpr (P == 1726) set(1724, v);
		if constexpr (P == 1727) set(1725, v);
		if constexpr (P == 1728) set(1726, v);
		if constexpr (P == 1729) set(1727, v);
		if constexpr (P == 1730) set(1728, v);
		if constexpr (P == 1731) set(1729, v);
		if constexpr (P == 1732) set(1730, v);
		if constexpr (P == 1733) set(1731, v);
		if constexpr (P == 1734) set(1732, v);
		if constexpr (P == 1735) set(1733, v);
		if constexpr (P == 1736) set(1734, v);
		if constexpr (P == 1737) set(1735, v);
		if constexpr (P == 1738) set(1736, v);
		if constexpr (P == 1739) set(1737, v);
		if constexpr (P == 1740) set(1738, v);
		if constexpr (P == 1741) set(1739, v);
		if constexpr (P == 1742) set(1740, v);
		if constexpr (P == 1743) set(1741, v);
		if constexpr (P == 1744) set(1742, v);
		if constexpr (P == 1745) set(1743, v);
		if constexpr (P == 1746) set(1744, v);
		if constexpr (P == 1747) set(1745, v);
		if constexpr (P == 1748) set(1746, v);
		if constexpr (P == 1749) set(1747, v);
		if constexpr (P == 1750) set(1748, v);
		if constexpr (P == 1751) set(1749, v);
		if constexpr (P == 1752) set(1750, v);
		if constexpr (P == 1753) set(1751, v);
		if constexpr (P == 1754) set(1752, v);
		if constexpr (P == 1755) set(1753, v);
		if constexpr (P == 1756) set(1754, v);
		if constexpr (P == 1757) set(1755, v);
		if constexpr (P == 1758) set(1756, v);
		if constexpr (P == 1759) set(1757, v);
		if constexpr (P == 1760) set(1758, v);
		if constexpr (P == 1761) set(1759, v);
		if constexpr (P == 1762) set(1760, v);
		if constexpr (P == 1763) set(1761, v);
		if constexpr (P == 1764) set(1762, v);
		if constexpr (P == 1765) set(1763, v);
		if constexpr (P == 1766) set(1764, v);
		if constexpr (P == 1767) set(1765, v);
		if constexpr (P == 1768) set(1766, v);
		if constexpr (P == 1769) set(1767, v);
		if constexpr (P == 1770) set(1768, v);
		if constexpr (P == 1771) set(1769, v);
		if constexpr (P == 1772) set(1770, v);
		if constexpr (P == 1773)
			setVisores(v);
	}

	void createParameters(ParameterDataList& data)
	{
		{ parameter::data p("CarregarPiano", { 0.0, 1000.0, 1.0 }); registerCallback<0>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("CarregarFM", { 0.0, 1000.0, 1.0 }); registerCallback<1>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterGain", { 0.0, 1.5, 0.0 }); registerCallback<2>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoOn", { 0.0, 1.0, 1.0 }); registerCallback<3>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoGain", { 0.0, 1.5, 0.0 }); registerCallback<4>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoPan", { -1.0, 1.0, 0.0 }); registerCallback<5>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoOctave", { -2.0, 2.0, 1.0 }); registerCallback<6>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthOn", { 0.0, 1.0, 1.0 }); registerCallback<7>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthGain", { 0.0, 1.5, 0.0 }); registerCallback<8>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthPan", { -1.0, 1.0, 0.0 }); registerCallback<9>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthOctave", { -2.0, 2.0, 1.0 }); registerCallback<10>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganOn", { 0.0, 1.0, 1.0 }); registerCallback<11>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganGain", { 0.0, 1.5, 0.0 }); registerCallback<12>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrganPan", { -1.0, 1.0, 0.0 }); registerCallback<13>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganOctave", { -2.0, 2.0, 1.0 }); registerCallback<14>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganModel", { 0.0, 4.0, 1.0 }); registerCallback<15>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Drawbar1", { 0.0, 8.0, 1.0 }); registerCallback<16>(p); p.setDefaultValue(8.0); data.add(std::move(p)); }
		{ parameter::data p("Drawbar2", { 0.0, 8.0, 1.0 }); registerCallback<17>(p); p.setDefaultValue(8.0); data.add(std::move(p)); }
		{ parameter::data p("Drawbar3", { 0.0, 8.0, 1.0 }); registerCallback<18>(p); p.setDefaultValue(8.0); data.add(std::move(p)); }
		{ parameter::data p("Drawbar4", { 0.0, 8.0, 1.0 }); registerCallback<19>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Drawbar5", { 0.0, 8.0, 1.0 }); registerCallback<20>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Drawbar6", { 0.0, 8.0, 1.0 }); registerCallback<21>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Drawbar7", { 0.0, 8.0, 1.0 }); registerCallback<22>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Drawbar8", { 0.0, 8.0, 1.0 }); registerCallback<23>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Drawbar9", { 0.0, 8.0, 1.0 }); registerCallback<24>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PercOn", { 0.0, 1.0, 1.0 }); registerCallback<25>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PercThird", { 0.0, 1.0, 1.0 }); registerCallback<26>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PercFast", { 0.0, 1.0, 1.0 }); registerCallback<27>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PercSoft", { 0.0, 1.0, 1.0 }); registerCallback<28>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VibOn", { 0.0, 1.0, 1.0 }); registerCallback<29>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VibType", { 0.0, 5.0, 1.0 }); registerCallback<30>(p); p.setDefaultValue(5.0); data.add(std::move(p)); }
		{ parameter::data p("RotaryOn", { 0.0, 1.0, 1.0 }); registerCallback<31>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("RotaryFast", { 0.0, 1.0, 1.0 }); registerCallback<32>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("RotaryDrive", { 0.0, 1.0, 0.0 }); registerCallback<33>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("OscMode", { 0.0, 22.0, 1.0 }); registerCallback<34>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Waveform", { 0.0, 6.0, 1.0 }); registerCallback<35>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Wavetable", { 0.0, 127.0, 1.0 }); registerCallback<36>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OscCtrl", { 0.0, 1.0, 0.0 }); registerCallback<37>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Pitch", { -24.0, 24.0, 0.0 }); registerCallback<38>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OscEnvAmount", { 0.0, 1.0, 0.0 }); registerCallback<39>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FilterOn", { 0.0, 1.0, 1.0 }); registerCallback<40>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("FilterType", { 0.0, 13.0, 1.0 }); registerCallback<41>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("Cutoff", { 20.0, 20000.0, 0.0 }); registerCallback<42>(p); p.setDefaultValue(20000.0); data.add(std::move(p)); }
		{ parameter::data p("Resonance", { 0.0, 1.0, 0.0 }); registerCallback<43>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FilterEnv", { 0.0, 1.0, 0.0 }); registerCallback<44>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Attack", { 0.0, 10.0, 0.0 }); registerCallback<45>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Decay", { 0.0, 45.0, 0.0 }); registerCallback<46>(p); p.setDefaultValue(45.0); data.add(std::move(p)); }
		{ parameter::data p("Sustain", { 0.0, 1.0, 0.0 }); registerCallback<47>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("Release", { 0.0, 10.0, 0.0 }); registerCallback<48>(p); p.setDefaultValue(0.05); data.add(std::move(p)); }
		{ parameter::data p("VoiceMode", { 0.0, 3.0, 1.0 }); registerCallback<49>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Glide", { 0.0, 2.0, 0.0 }); registerCallback<50>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Unison", { 0.0, 3.0, 1.0 }); registerCallback<51>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("LfoShape", { 0.0, 4.0, 1.0 }); registerCallback<52>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("LfoRate", { 0.05, 20.0, 0.0 }); registerCallback<53>(p); p.setDefaultValue(6.0); data.add(std::move(p)); }
		{ parameter::data p("LfoAmount", { 0.0, 1.0, 0.0 }); registerCallback<54>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("LfoDest", { 0.0, 3.0, 1.0 }); registerCallback<55>(p); p.setDefaultValue(3.0); data.add(std::move(p)); }
		{ parameter::data p("VibMode", { 0.0, 5.0, 1.0 }); registerCallback<56>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VibRate", { 0.5, 10.0, 0.0 }); registerCallback<57>(p); p.setDefaultValue(5.4); data.add(std::move(p)); }
		{ parameter::data p("VibDepth", { 0.0, 100.0, 0.0 }); registerCallback<58>(p); p.setDefaultValue(15.0); data.add(std::move(p)); }
		{ parameter::data p("ArpMode", { 0.0, 16.0, 1.0 }); registerCallback<59>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpRange", { 1.0, 5.0, 1.0 }); registerCallback<60>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("ArpRate", { 30.0, 300.0, 0.0 }); registerCallback<61>(p); p.setDefaultValue(120.0); data.add(std::move(p)); }
		{ parameter::data p("Analog", { 0.0, 1.0, 0.0 }); registerCallback<62>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynthWarmth", { 0.0, 1.0, 0.0 }); registerCallback<63>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("OrganClick", { 0.0, 1.0, 0.0 }); registerCallback<64>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrganWarmth", { 0.0, 1.0, 0.0 }); registerCallback<65>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("FmPatch", { 0.0, 1023.0, 0.0 }); registerCallback<66>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FmBright", { -24.0, 24.0, 0.0 }); registerCallback<67>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FmGrain", { 0.0, 1.0, 0.0 }); registerCallback<68>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FmAlgorithm", { 0.0, 88.0, 0.0 }); registerCallback<69>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTimbre", { 0.0, 4.0, 0.0 }); registerCallback<70>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoDynComp", { 0.0, 3.0, 0.0 }); registerCallback<71>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTouch", { 0.0, 2.0, 0.0 }); registerCallback<72>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoStrRes", { 0.0, 1.0, 0.0 }); registerCallback<73>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoSoftRel", { 0.0, 1.0, 0.0 }); registerCallback<74>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoUnison", { 0.0, 3.0, 1.0 }); registerCallback<75>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoPedalNoise", { 0.0, 1.0, 0.0 }); registerCallback<76>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("PianoResonance", { 0.0, 1.0, 0.0 }); registerCallback<77>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("PianoModel", { 0.0, 12.0, 1.0 }); registerCallback<78>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Transpose", { -12.0, 12.0, 0.0 }); registerCallback<79>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SoloMask", { 0.0, 7.0, 0.0 }); registerCallback<80>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterFxOn", { 0.0, 1.0, 1.0 }); registerCallback<81>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoMod1On", { 0.0, 1.0, 1.0 }); registerCallback<82>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoMod1Type", { 0.0, 6.0, 1.0 }); registerCallback<83>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoMod1Rate", { 0.05, 12.0, 0.0 }); registerCallback<84>(p); p.setDefaultValue(4.0); data.add(std::move(p)); }
		{ parameter::data p("PianoMod1Amount", { 0.0, 1.0, 0.0 }); registerCallback<85>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("PianoMod2On", { 0.0, 1.0, 1.0 }); registerCallback<86>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoMod2Type", { 0.0, 6.0, 1.0 }); registerCallback<87>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoMod2Rate", { 0.05, 12.0, 0.0 }); registerCallback<88>(p); p.setDefaultValue(0.8); data.add(std::move(p)); }
		{ parameter::data p("PianoMod2Amount", { 0.0, 1.0, 0.0 }); registerCallback<89>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("PianoAmpOn", { 0.0, 1.0, 1.0 }); registerCallback<90>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoAmpType", { 0.0, 6.0, 1.0 }); registerCallback<91>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoDrive", { 0.0, 1.0, 0.0 }); registerCallback<92>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBass", { -15.0, 15.0, 0.0 }); registerCallback<93>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoMid", { -15.0, 15.0, 0.0 }); registerCallback<94>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTreble", { -15.0, 15.0, 0.0 }); registerCallback<95>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoCompOn", { 0.0, 1.0, 1.0 }); registerCallback<96>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoCompAmount", { 0.0, 1.0, 0.0 }); registerCallback<97>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("PianoCompFast", { 0.0, 1.0, 1.0 }); registerCallback<98>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoDelayOn", { 0.0, 1.0, 1.0 }); registerCallback<99>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoDelayTime", { 10.0, 2000.0, 0.0 }); registerCallback<100>(p); p.setDefaultValue(375.0); data.add(std::move(p)); }
		{ parameter::data p("PianoDelayFeedback", { 0.0, 1.0, 0.0 }); registerCallback<101>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("PianoDelayMix", { 0.0, 1.0, 0.0 }); registerCallback<102>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("PianoDelayPingPong", { 0.0, 1.0, 1.0 }); registerCallback<103>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoReverbOn", { 0.0, 1.0, 1.0 }); registerCallback<104>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoReverbType", { 0.0, 5.0, 1.0 }); registerCallback<105>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("PianoReverbMix", { 0.0, 1.0, 0.0 }); registerCallback<106>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("PianoReverbColor", { 0.0, 3.0, 1.0 }); registerCallback<107>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoMidFreq", { 200.0, 8000.0, 0.0 }); registerCallback<108>(p); p.setDefaultValue(1000.0); data.add(std::move(p)); }
		{ parameter::data p("PianoReverbIR", { 0.0, 999.0, 0.0 }); registerCallback<109>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoModTrig", { 0.0, 1.0, 0.0 }); registerCallback<110>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoReserved29", { 0.0, 1.0, 0.0 }); registerCallback<111>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthMod1On", { 0.0, 1.0, 1.0 }); registerCallback<112>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthMod1Type", { 0.0, 6.0, 1.0 }); registerCallback<113>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthMod1Rate", { 0.05, 12.0, 0.0 }); registerCallback<114>(p); p.setDefaultValue(4.0); data.add(std::move(p)); }
		{ parameter::data p("SynthMod1Amount", { 0.0, 1.0, 0.0 }); registerCallback<115>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("SynthMod2On", { 0.0, 1.0, 1.0 }); registerCallback<116>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthMod2Type", { 0.0, 6.0, 1.0 }); registerCallback<117>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthMod2Rate", { 0.05, 12.0, 0.0 }); registerCallback<118>(p); p.setDefaultValue(0.8); data.add(std::move(p)); }
		{ parameter::data p("SynthMod2Amount", { 0.0, 1.0, 0.0 }); registerCallback<119>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("SynthAmpOn", { 0.0, 1.0, 1.0 }); registerCallback<120>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthAmpType", { 0.0, 6.0, 1.0 }); registerCallback<121>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDrive", { 0.0, 1.0, 0.0 }); registerCallback<122>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBass", { -15.0, 15.0, 0.0 }); registerCallback<123>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthMid", { -15.0, 15.0, 0.0 }); registerCallback<124>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthTreble", { -15.0, 15.0, 0.0 }); registerCallback<125>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCompOn", { 0.0, 1.0, 1.0 }); registerCallback<126>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCompAmount", { 0.0, 1.0, 0.0 }); registerCallback<127>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynthCompFast", { 0.0, 1.0, 1.0 }); registerCallback<128>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDelayOn", { 0.0, 1.0, 1.0 }); registerCallback<129>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDelayTime", { 10.0, 2000.0, 0.0 }); registerCallback<130>(p); p.setDefaultValue(375.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDelayFeedback", { 0.0, 1.0, 0.0 }); registerCallback<131>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("SynthDelayMix", { 0.0, 1.0, 0.0 }); registerCallback<132>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("SynthDelayPingPong", { 0.0, 1.0, 1.0 }); registerCallback<133>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthReverbOn", { 0.0, 1.0, 1.0 }); registerCallback<134>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthReverbType", { 0.0, 5.0, 1.0 }); registerCallback<135>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("SynthReverbMix", { 0.0, 1.0, 0.0 }); registerCallback<136>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("SynthReverbColor", { 0.0, 3.0, 1.0 }); registerCallback<137>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthMidFreq", { 200.0, 8000.0, 0.0 }); registerCallback<138>(p); p.setDefaultValue(1000.0); data.add(std::move(p)); }
		{ parameter::data p("SynthReverbIR", { 0.0, 999.0, 0.0 }); registerCallback<139>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthModTrig", { 0.0, 1.0, 0.0 }); registerCallback<140>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthReserved29", { 0.0, 1.0, 0.0 }); registerCallback<141>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganMod1On", { 0.0, 1.0, 1.0 }); registerCallback<142>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganMod1Type", { 0.0, 6.0, 1.0 }); registerCallback<143>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganMod1Rate", { 0.05, 12.0, 0.0 }); registerCallback<144>(p); p.setDefaultValue(4.0); data.add(std::move(p)); }
		{ parameter::data p("OrganMod1Amount", { 0.0, 1.0, 0.0 }); registerCallback<145>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("OrganMod2On", { 0.0, 1.0, 1.0 }); registerCallback<146>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganMod2Type", { 0.0, 6.0, 1.0 }); registerCallback<147>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganMod2Rate", { 0.05, 12.0, 0.0 }); registerCallback<148>(p); p.setDefaultValue(0.8); data.add(std::move(p)); }
		{ parameter::data p("OrganMod2Amount", { 0.0, 1.0, 0.0 }); registerCallback<149>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("OrganAmpOn", { 0.0, 1.0, 1.0 }); registerCallback<150>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganAmpType", { 0.0, 6.0, 1.0 }); registerCallback<151>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganDrive", { 0.0, 1.0, 0.0 }); registerCallback<152>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBass", { -15.0, 15.0, 0.0 }); registerCallback<153>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganMid", { -15.0, 15.0, 0.0 }); registerCallback<154>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganTreble", { -15.0, 15.0, 0.0 }); registerCallback<155>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganCompOn", { 0.0, 1.0, 1.0 }); registerCallback<156>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganCompAmount", { 0.0, 1.0, 0.0 }); registerCallback<157>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("OrganCompFast", { 0.0, 1.0, 1.0 }); registerCallback<158>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganDelayOn", { 0.0, 1.0, 1.0 }); registerCallback<159>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganDelayTime", { 10.0, 2000.0, 0.0 }); registerCallback<160>(p); p.setDefaultValue(375.0); data.add(std::move(p)); }
		{ parameter::data p("OrganDelayFeedback", { 0.0, 1.0, 0.0 }); registerCallback<161>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("OrganDelayMix", { 0.0, 1.0, 0.0 }); registerCallback<162>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("OrganDelayPingPong", { 0.0, 1.0, 1.0 }); registerCallback<163>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganReverbOn", { 0.0, 1.0, 1.0 }); registerCallback<164>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganReverbType", { 0.0, 5.0, 1.0 }); registerCallback<165>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("OrganReverbMix", { 0.0, 1.0, 0.0 }); registerCallback<166>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("OrganReverbColor", { 0.0, 3.0, 1.0 }); registerCallback<167>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganMidFreq", { 200.0, 8000.0, 0.0 }); registerCallback<168>(p); p.setDefaultValue(1000.0); data.add(std::move(p)); }
		{ parameter::data p("OrganReverbIR", { 0.0, 999.0, 0.0 }); registerCallback<169>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganModTrig", { 0.0, 1.0, 0.0 }); registerCallback<170>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganReserved29", { 0.0, 1.0, 0.0 }); registerCallback<171>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterMod1On", { 0.0, 1.0, 1.0 }); registerCallback<172>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterMod1Type", { 0.0, 6.0, 1.0 }); registerCallback<173>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterMod1Rate", { 0.05, 12.0, 0.0 }); registerCallback<174>(p); p.setDefaultValue(4.0); data.add(std::move(p)); }
		{ parameter::data p("MasterMod1Amount", { 0.0, 1.0, 0.0 }); registerCallback<175>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("MasterMod2On", { 0.0, 1.0, 1.0 }); registerCallback<176>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterMod2Type", { 0.0, 6.0, 1.0 }); registerCallback<177>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterMod2Rate", { 0.05, 12.0, 0.0 }); registerCallback<178>(p); p.setDefaultValue(0.8); data.add(std::move(p)); }
		{ parameter::data p("MasterMod2Amount", { 0.0, 1.0, 0.0 }); registerCallback<179>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("MasterAmpOn", { 0.0, 1.0, 1.0 }); registerCallback<180>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterAmpType", { 0.0, 6.0, 1.0 }); registerCallback<181>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterDrive", { 0.0, 1.0, 0.0 }); registerCallback<182>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterBass", { -15.0, 15.0, 0.0 }); registerCallback<183>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterMid", { -15.0, 15.0, 0.0 }); registerCallback<184>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterTreble", { -15.0, 15.0, 0.0 }); registerCallback<185>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterCompOn", { 0.0, 1.0, 1.0 }); registerCallback<186>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterCompAmount", { 0.0, 1.0, 0.0 }); registerCallback<187>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("MasterCompFast", { 0.0, 1.0, 1.0 }); registerCallback<188>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterDelayOn", { 0.0, 1.0, 1.0 }); registerCallback<189>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterDelayTime", { 10.0, 2000.0, 0.0 }); registerCallback<190>(p); p.setDefaultValue(375.0); data.add(std::move(p)); }
		{ parameter::data p("MasterDelayFeedback", { 0.0, 1.0, 0.0 }); registerCallback<191>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("MasterDelayMix", { 0.0, 1.0, 0.0 }); registerCallback<192>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("MasterDelayPingPong", { 0.0, 1.0, 1.0 }); registerCallback<193>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterReverbOn", { 0.0, 1.0, 1.0 }); registerCallback<194>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterReverbType", { 0.0, 5.0, 1.0 }); registerCallback<195>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("MasterReverbMix", { 0.0, 1.0, 0.0 }); registerCallback<196>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("MasterReverbColor", { 0.0, 3.0, 1.0 }); registerCallback<197>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterMidFreq", { 200.0, 8000.0, 0.0 }); registerCallback<198>(p); p.setDefaultValue(1000.0); data.add(std::move(p)); }
		{ parameter::data p("MasterReverbIR", { 0.0, 999.0, 0.0 }); registerCallback<199>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterModTrig", { 0.0, 1.0, 0.0 }); registerCallback<200>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterReserved29", { 0.0, 1.0, 0.0 }); registerCallback<201>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRelease", { 0.0, 1.0, 0.0 }); registerCallback<202>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("PianoReleaseNoise", { 0.0, 1.0, 0.0 }); registerCallback<203>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("PianoSustain", { 0.0, 1.0, 0.0 }); registerCallback<204>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoWidth", { 0.0, 1.0, 0.0 }); registerCallback<205>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("EpHardness", { 0.0, 1.0, 0.0 }); registerCallback<206>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("EpBark", { 0.0, 1.0, 0.0 }); registerCallback<207>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("EpPickup", { 0.0, 1.0, 0.0 }); registerCallback<208>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("EpBell", { 0.0, 1.0, 0.0 }); registerCallback<209>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("EpSustain", { 0.0, 1.0, 0.0 }); registerCallback<210>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("EpBeat", { 0.0, 1.0, 0.0 }); registerCallback<211>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("EpDamper", { 0.0, 1.0, 0.0 }); registerCallback<212>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("EpNoise", { 0.0, 1.0, 0.0 }); registerCallback<213>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("EpBass", { -12.0, 12.0, 0.0 }); registerCallback<214>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("EpTreble", { -12.0, 12.0, 0.0 }); registerCallback<215>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("EpVariation", { 0.0, 1.0, 0.0 }); registerCallback<216>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("OrganLeak", { 0.0, 1.0, 0.0 }); registerCallback<217>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("OrganPercLevel", { 0.0, 1.0, 0.0 }); registerCallback<218>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("OrganPercDecay", { 0.0, 1.0, 0.0 }); registerCallback<219>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("LeslieSlow", { 0.3, 1.5, 0.0 }); registerCallback<220>(p); p.setDefaultValue(0.83); data.add(std::move(p)); }
		{ parameter::data p("LeslieFast", { 4.0, 8.0, 1.0 }); registerCallback<221>(p); p.setDefaultValue(6.7); data.add(std::move(p)); }
		{ parameter::data p("LeslieAccel", { 0.0, 1.0, 0.0 }); registerCallback<222>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("LeslieBalance", { 0.0, 1.0, 0.0 }); registerCallback<223>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("LeslieMics", { 0.0, 1.0, 0.0 }); registerCallback<224>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("PianoSoundboard", { 0.0, 1.0, 0.0 }); registerCallback<225>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("ClavPickup", { 0.0, 3.0, 0.0 }); registerCallback<226>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("ClavBrilliant", { 0.0, 1.0, 0.0 }); registerCallback<227>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ClavTreble", { 0.0, 1.0, 0.0 }); registerCallback<228>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ClavMedium", { 0.0, 1.0, 0.0 }); registerCallback<229>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ClavSoft", { 0.0, 1.0, 1.0 }); registerCallback<230>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ClavMute", { 0.0, 1.0, 0.0 }); registerCallback<231>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoWarmth", { 0.0, 1.0, 0.0 }); registerCallback<232>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("MasterWarmth", { 0.0, 1.0, 0.0 }); registerCallback<233>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("PianoWarmthChar", { 0.0, 2.0, 0.0 }); registerCallback<234>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthWarmthChar", { 0.0, 2.0, 0.0 }); registerCallback<235>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganWarmthChar", { 0.0, 2.0, 0.0 }); registerCallback<236>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBassMono", { 0.0, 1.0, 0.0 }); registerCallback<237>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("TapeOn", { 0.0, 1.0, 1.0 }); registerCallback<238>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("TapeSpeedMode", { 0.0, 1.0, 1.0 }); registerCallback<239>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("TapeDrive", { -12.0, 12.0, 0.0 }); registerCallback<240>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("TapeMix", { 0.0, 1.0, 0.0 }); registerCallback<241>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigOn", { 0.0, 1.0, 1.0 }); registerCallback<242>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigPreType", { 0.0, 6.0, 1.0 }); registerCallback<243>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigPreDrive", { 0.0, 1.0, 0.0 }); registerCallback<244>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("PianoRigPreTone", { -1.0, 1.0, 0.0 }); registerCallback<245>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigPreMix", { 0.0, 1.0, 0.0 }); registerCallback<246>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigAmpType", { 0.0, 6.0, 1.0 }); registerCallback<247>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigAmpGain", { 0.0, 1.0, 0.0 }); registerCallback<248>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("PianoRigAmpMix", { 0.0, 1.0, 0.0 }); registerCallback<249>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigMicType", { 0.0, 3.0, 1.0 }); registerCallback<250>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigMicPos", { 0.0, 1.0, 0.0 }); registerCallback<251>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("PianoRigMicMix", { 0.0, 1.0, 0.0 }); registerCallback<252>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigLevel", { -12.0, 12.0, 0.0 }); registerCallback<253>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigOn", { 0.0, 1.0, 1.0 }); registerCallback<254>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigPreType", { 0.0, 6.0, 1.0 }); registerCallback<255>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigPreDrive", { 0.0, 1.0, 0.0 }); registerCallback<256>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("SynthRigPreTone", { -1.0, 1.0, 0.0 }); registerCallback<257>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigPreMix", { 0.0, 1.0, 0.0 }); registerCallback<258>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigAmpType", { 0.0, 6.0, 1.0 }); registerCallback<259>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigAmpGain", { 0.0, 1.0, 0.0 }); registerCallback<260>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("SynthRigAmpMix", { 0.0, 1.0, 0.0 }); registerCallback<261>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigMicType", { 0.0, 3.0, 1.0 }); registerCallback<262>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigMicPos", { 0.0, 1.0, 0.0 }); registerCallback<263>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("SynthRigMicMix", { 0.0, 1.0, 0.0 }); registerCallback<264>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigLevel", { -12.0, 12.0, 0.0 }); registerCallback<265>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigOn", { 0.0, 1.0, 1.0 }); registerCallback<266>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigPreType", { 0.0, 6.0, 1.0 }); registerCallback<267>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigPreDrive", { 0.0, 1.0, 0.0 }); registerCallback<268>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("OrganRigPreTone", { -1.0, 1.0, 0.0 }); registerCallback<269>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigPreMix", { 0.0, 1.0, 0.0 }); registerCallback<270>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigAmpType", { 0.0, 6.0, 1.0 }); registerCallback<271>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigAmpGain", { 0.0, 1.0, 0.0 }); registerCallback<272>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("OrganRigAmpMix", { 0.0, 1.0, 0.0 }); registerCallback<273>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigMicType", { 0.0, 3.0, 1.0 }); registerCallback<274>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigMicPos", { 0.0, 1.0, 0.0 }); registerCallback<275>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("OrganRigMicMix", { 0.0, 1.0, 0.0 }); registerCallback<276>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigLevel", { -12.0, 12.0, 0.0 }); registerCallback<277>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("TrafoOn", { 0.0, 1.0, 1.0 }); registerCallback<278>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("TrafoDrive", { -12.0, 12.0, 0.0 }); registerCallback<279>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Reserved278", { 0.0, 1.0, 0.0 }); registerCallback<280>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Reserved279", { 0.0, 1.0, 0.0 }); registerCallback<281>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VocOn", { 0.0, 1.0, 1.0 }); registerCallback<282>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VocSourceMode", { 0.0, 1.0, 1.0 }); registerCallback<283>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VocVowel", { 0.0, 1.0, 0.0 }); registerCallback<284>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VocBands", { 8.0, 20.0, 0.0 }); registerCallback<285>(p); p.setDefaultValue(16.0); data.add(std::move(p)); }
		{ parameter::data p("VocFormant", { -1.0, 1.0, 0.0 }); registerCallback<286>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VocSibilance", { 0.0, 1.0, 0.0 }); registerCallback<287>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("VocResponse", { 0.0, 1.0, 0.0 }); registerCallback<288>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("VocMix", { 0.0, 1.0, 0.0 }); registerCallback<289>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthPolyphony", { 1.0, 16.0, 0.0 }); registerCallback<290>(p); p.setDefaultValue(12.0); data.add(std::move(p)); }
		{ parameter::data p("MidiMulti", { 0.0, 1.0, 0.0 }); registerCallback<291>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MidiChPiano", { 1.0, 16.0, 0.0 }); registerCallback<292>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("MidiChSynth", { 1.0, 16.0, 0.0 }); registerCallback<293>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("MidiChOrgan", { 1.0, 16.0, 0.0 }); registerCallback<294>(p); p.setDefaultValue(3.0); data.add(std::move(p)); }
		{ parameter::data p("AcceptSustain", { 0.0, 1.0, 0.0 }); registerCallback<295>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("AcceptPbMod", { 0.0, 1.0, 0.0 }); registerCallback<296>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("AcceptAftertouch", { 0.0, 1.0, 0.0 }); registerCallback<297>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("AcceptExpression", { 0.0, 1.0, 0.0 }); registerCallback<298>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("EffectsOn", { 0.0, 1.0, 1.0 }); registerCallback<299>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("ArpHold", { 0.0, 1.0, 0.0 }); registerCallback<300>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OscEnvOn", { 0.0, 1.0, 1.0 }); registerCallback<301>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("Panic", { 0.0, 1000.0, 0.0 }); registerCallback<302>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("TempoBpm", { 30.0, 300.0, 0.0 }); registerCallback<303>(p); p.setDefaultValue(120.0); data.add(std::move(p)); }
		{ parameter::data p("PianoLayerAOn", { 0.0, 1.0, 1.0 }); registerCallback<304>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoLayerBOn", { 0.0, 1.0, 1.0 }); registerCallback<305>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoLayerCOn", { 0.0, 1.0, 1.0 }); registerCallback<306>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthLayerAOn", { 0.0, 1.0, 1.0 }); registerCallback<307>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthLayerBOn", { 0.0, 1.0, 1.0 }); registerCallback<308>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthLayerCOn", { 0.0, 1.0, 1.0 }); registerCallback<309>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganLayerAOn", { 0.0, 1.0, 1.0 }); registerCallback<310>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrganLayerBOn", { 0.0, 1.0, 1.0 }); registerCallback<311>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganLayerCOn", { 0.0, 1.0, 1.0 }); registerCallback<312>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoLayerAGain", { 0.0, 1.5, 0.0 }); registerCallback<313>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoLayerBGain", { 0.0, 1.5, 0.0 }); registerCallback<314>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoLayerCGain", { 0.0, 1.5, 0.0 }); registerCallback<315>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthLayerAGain", { 0.0, 1.5, 0.0 }); registerCallback<316>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthLayerBGain", { 0.0, 1.5, 0.0 }); registerCallback<317>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthLayerCGain", { 0.0, 1.5, 0.0 }); registerCallback<318>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrganLayerAGain", { 0.0, 1.5, 0.0 }); registerCallback<319>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrganLayerBGain", { 0.0, 1.5, 0.0 }); registerCallback<320>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrganLayerCGain", { 0.0, 1.5, 0.0 }); registerCallback<321>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOscMode", { 0.0, 22.0, 1.0 }); registerCallback<322>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBWaveform", { 0.0, 6.0, 1.0 }); registerCallback<323>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBWavetable", { 0.0, 127.0, 1.0 }); registerCallback<324>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOscCtrl", { 0.0, 1.0, 0.0 }); registerCallback<325>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBPitch", { -24.0, 24.0, 0.0 }); registerCallback<326>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOscEnvAmount", { 0.0, 1.0, 0.0 }); registerCallback<327>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFilterOn", { 0.0, 1.0, 1.0 }); registerCallback<328>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFilterType", { 0.0, 13.0, 1.0 }); registerCallback<329>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBCutoff", { 20.0, 20000.0, 0.0 }); registerCallback<330>(p); p.setDefaultValue(20000.0); data.add(std::move(p)); }
		{ parameter::data p("SynBResonance", { 0.0, 1.0, 0.0 }); registerCallback<331>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFilterEnv", { 0.0, 1.0, 0.0 }); registerCallback<332>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBAttack", { 0.0, 10.0, 0.0 }); registerCallback<333>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBDecay", { 0.0, 45.0, 0.0 }); registerCallback<334>(p); p.setDefaultValue(45.0); data.add(std::move(p)); }
		{ parameter::data p("SynBSustain", { 0.0, 1.0, 0.0 }); registerCallback<335>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBRelease", { 0.0, 10.0, 0.0 }); registerCallback<336>(p); p.setDefaultValue(0.05); data.add(std::move(p)); }
		{ parameter::data p("SynBVoiceMode", { 0.0, 3.0, 1.0 }); registerCallback<337>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBGlide", { 0.0, 2.0, 0.0 }); registerCallback<338>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBUnison", { 0.0, 3.0, 1.0 }); registerCallback<339>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBLfoShape", { 0.0, 4.0, 1.0 }); registerCallback<340>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBLfoRate", { 0.05, 20.0, 0.0 }); registerCallback<341>(p); p.setDefaultValue(6.0); data.add(std::move(p)); }
		{ parameter::data p("SynBLfoAmount", { 0.0, 1.0, 0.0 }); registerCallback<342>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBLfoDest", { 0.0, 3.0, 1.0 }); registerCallback<343>(p); p.setDefaultValue(3.0); data.add(std::move(p)); }
		{ parameter::data p("SynBVibMode", { 0.0, 5.0, 1.0 }); registerCallback<344>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBVibRate", { 0.5, 10.0, 0.0 }); registerCallback<345>(p); p.setDefaultValue(5.4); data.add(std::move(p)); }
		{ parameter::data p("SynBVibDepth", { 0.0, 100.0, 0.0 }); registerCallback<346>(p); p.setDefaultValue(15.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpMode", { 0.0, 16.0, 1.0 }); registerCallback<347>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpRange", { 1.0, 5.0, 1.0 }); registerCallback<348>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpRate", { 30.0, 300.0, 0.0 }); registerCallback<349>(p); p.setDefaultValue(120.0); data.add(std::move(p)); }
		{ parameter::data p("SynBAnalog", { 0.0, 1.0, 0.0 }); registerCallback<350>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynBFmPatch", { 0.0, 1023.0, 0.0 }); registerCallback<351>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFmBright", { -24.0, 24.0, 0.0 }); registerCallback<352>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFmGrain", { 0.0, 1.0, 0.0 }); registerCallback<353>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFmAlgorithm", { 0.0, 88.0, 0.0 }); registerCallback<354>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOscMode", { 0.0, 22.0, 1.0 }); registerCallback<355>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCWaveform", { 0.0, 6.0, 1.0 }); registerCallback<356>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCWavetable", { 0.0, 127.0, 1.0 }); registerCallback<357>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOscCtrl", { 0.0, 1.0, 0.0 }); registerCallback<358>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCPitch", { -24.0, 24.0, 0.0 }); registerCallback<359>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOscEnvAmount", { 0.0, 1.0, 0.0 }); registerCallback<360>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFilterOn", { 0.0, 1.0, 1.0 }); registerCallback<361>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFilterType", { 0.0, 13.0, 1.0 }); registerCallback<362>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCCutoff", { 20.0, 20000.0, 0.0 }); registerCallback<363>(p); p.setDefaultValue(20000.0); data.add(std::move(p)); }
		{ parameter::data p("SynCResonance", { 0.0, 1.0, 0.0 }); registerCallback<364>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFilterEnv", { 0.0, 1.0, 0.0 }); registerCallback<365>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCAttack", { 0.0, 10.0, 0.0 }); registerCallback<366>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCDecay", { 0.0, 45.0, 0.0 }); registerCallback<367>(p); p.setDefaultValue(45.0); data.add(std::move(p)); }
		{ parameter::data p("SynCSustain", { 0.0, 1.0, 0.0 }); registerCallback<368>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCRelease", { 0.0, 10.0, 0.0 }); registerCallback<369>(p); p.setDefaultValue(0.05); data.add(std::move(p)); }
		{ parameter::data p("SynCVoiceMode", { 0.0, 3.0, 1.0 }); registerCallback<370>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCGlide", { 0.0, 2.0, 0.0 }); registerCallback<371>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCUnison", { 0.0, 3.0, 1.0 }); registerCallback<372>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCLfoShape", { 0.0, 4.0, 1.0 }); registerCallback<373>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCLfoRate", { 0.05, 20.0, 0.0 }); registerCallback<374>(p); p.setDefaultValue(6.0); data.add(std::move(p)); }
		{ parameter::data p("SynCLfoAmount", { 0.0, 1.0, 0.0 }); registerCallback<375>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCLfoDest", { 0.0, 3.0, 1.0 }); registerCallback<376>(p); p.setDefaultValue(3.0); data.add(std::move(p)); }
		{ parameter::data p("SynCVibMode", { 0.0, 5.0, 1.0 }); registerCallback<377>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCVibRate", { 0.5, 10.0, 0.0 }); registerCallback<378>(p); p.setDefaultValue(5.4); data.add(std::move(p)); }
		{ parameter::data p("SynCVibDepth", { 0.0, 100.0, 0.0 }); registerCallback<379>(p); p.setDefaultValue(15.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpMode", { 0.0, 16.0, 1.0 }); registerCallback<380>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpRange", { 1.0, 5.0, 1.0 }); registerCallback<381>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpRate", { 30.0, 300.0, 0.0 }); registerCallback<382>(p); p.setDefaultValue(120.0); data.add(std::move(p)); }
		{ parameter::data p("SynCAnalog", { 0.0, 1.0, 0.0 }); registerCallback<383>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynCFmPatch", { 0.0, 1023.0, 0.0 }); registerCallback<384>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFmBright", { -24.0, 24.0, 0.0 }); registerCallback<385>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFmGrain", { 0.0, 1.0, 0.0 }); registerCallback<386>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFmAlgorithm", { 0.0, 88.0, 0.0 }); registerCallback<387>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBOrganModel", { 0.0, 4.0, 1.0 }); registerCallback<388>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBDrawbar1", { 0.0, 8.0, 1.0 }); registerCallback<389>(p); p.setDefaultValue(8.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBDrawbar2", { 0.0, 8.0, 1.0 }); registerCallback<390>(p); p.setDefaultValue(8.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBDrawbar3", { 0.0, 8.0, 1.0 }); registerCallback<391>(p); p.setDefaultValue(8.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBDrawbar4", { 0.0, 8.0, 1.0 }); registerCallback<392>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBDrawbar5", { 0.0, 8.0, 1.0 }); registerCallback<393>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBDrawbar6", { 0.0, 8.0, 1.0 }); registerCallback<394>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBDrawbar7", { 0.0, 8.0, 1.0 }); registerCallback<395>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBDrawbar8", { 0.0, 8.0, 1.0 }); registerCallback<396>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBDrawbar9", { 0.0, 8.0, 1.0 }); registerCallback<397>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBPercOn", { 0.0, 1.0, 1.0 }); registerCallback<398>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBPercThird", { 0.0, 1.0, 1.0 }); registerCallback<399>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBPercFast", { 0.0, 1.0, 1.0 }); registerCallback<400>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBPercSoft", { 0.0, 1.0, 1.0 }); registerCallback<401>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBVibOn", { 0.0, 1.0, 1.0 }); registerCallback<402>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBVibType", { 0.0, 5.0, 1.0 }); registerCallback<403>(p); p.setDefaultValue(5.0); data.add(std::move(p)); }
		{ parameter::data p("OrgBOrganClick", { 0.0, 1.0, 0.0 }); registerCallback<404>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynthFilterQuality", { 0.0, 2.0, 0.0 }); registerCallback<405>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Reserved404", { 0.0, 1.0, 0.0 }); registerCallback<406>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Reserved405", { 0.0, 1.0, 0.0 }); registerCallback<407>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Reserved406", { 0.0, 1.0, 0.0 }); registerCallback<408>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Reserved407", { 0.0, 1.0, 0.0 }); registerCallback<409>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Reserved408", { 0.0, 1.0, 0.0 }); registerCallback<410>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Reserved409", { 0.0, 1.0, 0.0 }); registerCallback<411>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOscMode", { 0.0, 22.0, 1.0 }); registerCallback<412>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDWaveform", { 0.0, 6.0, 1.0 }); registerCallback<413>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDWavetable", { 0.0, 127.0, 1.0 }); registerCallback<414>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOscCtrl", { 0.0, 1.0, 0.0 }); registerCallback<415>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDPitch", { -24.0, 24.0, 0.0 }); registerCallback<416>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOscEnvAmount", { 0.0, 1.0, 0.0 }); registerCallback<417>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFilterOn", { 0.0, 1.0, 1.0 }); registerCallback<418>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFilterType", { 0.0, 13.0, 1.0 }); registerCallback<419>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDCutoff", { 20.0, 20000.0, 0.0 }); registerCallback<420>(p); p.setDefaultValue(20000.0); data.add(std::move(p)); }
		{ parameter::data p("SynDResonance", { 0.0, 1.0, 0.0 }); registerCallback<421>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFilterEnv", { 0.0, 1.0, 0.0 }); registerCallback<422>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDAttack", { 0.0, 10.0, 0.0 }); registerCallback<423>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDDecay", { 0.0, 45.0, 0.0 }); registerCallback<424>(p); p.setDefaultValue(45.0); data.add(std::move(p)); }
		{ parameter::data p("SynDSustain", { 0.0, 1.0, 0.0 }); registerCallback<425>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDRelease", { 0.0, 10.0, 0.0 }); registerCallback<426>(p); p.setDefaultValue(0.05); data.add(std::move(p)); }
		{ parameter::data p("SynDVoiceMode", { 0.0, 3.0, 1.0 }); registerCallback<427>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDGlide", { 0.0, 2.0, 0.0 }); registerCallback<428>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDUnison", { 0.0, 3.0, 1.0 }); registerCallback<429>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDLfoShape", { 0.0, 4.0, 1.0 }); registerCallback<430>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDLfoRate", { 0.05, 20.0, 0.0 }); registerCallback<431>(p); p.setDefaultValue(6.0); data.add(std::move(p)); }
		{ parameter::data p("SynDLfoAmount", { 0.0, 1.0, 0.0 }); registerCallback<432>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDLfoDest", { 0.0, 3.0, 1.0 }); registerCallback<433>(p); p.setDefaultValue(3.0); data.add(std::move(p)); }
		{ parameter::data p("SynDVibMode", { 0.0, 5.0, 1.0 }); registerCallback<434>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDVibRate", { 0.5, 10.0, 0.0 }); registerCallback<435>(p); p.setDefaultValue(5.4); data.add(std::move(p)); }
		{ parameter::data p("SynDVibDepth", { 0.0, 100.0, 0.0 }); registerCallback<436>(p); p.setDefaultValue(15.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpMode", { 0.0, 16.0, 1.0 }); registerCallback<437>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpRange", { 1.0, 5.0, 1.0 }); registerCallback<438>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpRate", { 30.0, 300.0, 0.0 }); registerCallback<439>(p); p.setDefaultValue(120.0); data.add(std::move(p)); }
		{ parameter::data p("SynDAnalog", { 0.0, 1.0, 0.0 }); registerCallback<440>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynDFmPatch", { 0.0, 1023.0, 0.0 }); registerCallback<441>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFmBright", { -24.0, 24.0, 0.0 }); registerCallback<442>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFmGrain", { 0.0, 1.0, 0.0 }); registerCallback<443>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFmAlgorithm", { 0.0, 88.0, 0.0 }); registerCallback<444>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthLayerDOn", { 0.0, 1.0, 1.0 }); registerCallback<445>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthLayerDGain", { 0.0, 1.5, 0.0 }); registerCallback<446>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoKeyLow", { 0.0, 127.0, 0.0 }); registerCallback<447>(p); p.setDefaultValue(21.0); data.add(std::move(p)); }
		{ parameter::data p("PianoKeyHigh", { 0.0, 127.0, 0.0 }); registerCallback<448>(p); p.setDefaultValue(108.0); data.add(std::move(p)); }
		{ parameter::data p("SynthKeyLow", { 0.0, 127.0, 0.0 }); registerCallback<449>(p); p.setDefaultValue(21.0); data.add(std::move(p)); }
		{ parameter::data p("SynthKeyHigh", { 0.0, 127.0, 0.0 }); registerCallback<450>(p); p.setDefaultValue(108.0); data.add(std::move(p)); }
		{ parameter::data p("OrganKeyLow", { 0.0, 127.0, 0.0 }); registerCallback<451>(p); p.setDefaultValue(21.0); data.add(std::move(p)); }
		{ parameter::data p("OrganKeyHigh", { 0.0, 127.0, 0.0 }); registerCallback<452>(p); p.setDefaultValue(108.0); data.add(std::move(p)); }
		{ parameter::data p("PianoFxLayers", { 0.0, 1.0, 0.0 }); registerCallback<453>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthFxLayers", { 0.0, 1.0, 0.0 }); registerCallback<454>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganFxLayers", { 0.0, 1.0, 0.0 }); registerCallback<455>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpPattern", { 0.0, 9.0, 0.0 }); registerCallback<456>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpPatternLength", { 1.0, 32.0, 0.0 }); registerCallback<457>(p); p.setDefaultValue(8.0); data.add(std::move(p)); }
		{ parameter::data p("VibDelay", { 0.0, 3.0, 0.0 }); registerCallback<458>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("VocMicInput", { 0.0, 2.0, 0.0 }); registerCallback<459>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VocMicGain", { 0.0, 24.0, 0.0 }); registerCallback<460>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Reserved459", { 0.0, 1.0, 0.0 }); registerCallback<461>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBMod1On", { 0.0, 1.0, 1.0 }); registerCallback<462>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBMod1Type", { 0.0, 6.0, 1.0 }); registerCallback<463>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBMod1Rate", { 0.05, 12.0, 0.0 }); registerCallback<464>(p); p.setDefaultValue(4.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBMod1Amount", { 0.0, 1.0, 0.0 }); registerCallback<465>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("PianoBMod2On", { 0.0, 1.0, 1.0 }); registerCallback<466>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBMod2Type", { 0.0, 6.0, 1.0 }); registerCallback<467>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBMod2Rate", { 0.05, 12.0, 0.0 }); registerCallback<468>(p); p.setDefaultValue(0.8); data.add(std::move(p)); }
		{ parameter::data p("PianoBMod2Amount", { 0.0, 1.0, 0.0 }); registerCallback<469>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("PianoBAmpOn", { 0.0, 1.0, 1.0 }); registerCallback<470>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBAmpType", { 0.0, 6.0, 1.0 }); registerCallback<471>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBDrive", { 0.0, 1.0, 0.0 }); registerCallback<472>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBBass", { -15.0, 15.0, 0.0 }); registerCallback<473>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBMid", { -15.0, 15.0, 0.0 }); registerCallback<474>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBTreble", { -15.0, 15.0, 0.0 }); registerCallback<475>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBCompOn", { 0.0, 1.0, 1.0 }); registerCallback<476>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBCompAmount", { 0.0, 1.0, 0.0 }); registerCallback<477>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("PianoBCompFast", { 0.0, 1.0, 1.0 }); registerCallback<478>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBDelayOn", { 0.0, 1.0, 1.0 }); registerCallback<479>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBDelayTime", { 10.0, 2000.0, 0.0 }); registerCallback<480>(p); p.setDefaultValue(375.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBDelayFeedback", { 0.0, 1.0, 0.0 }); registerCallback<481>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("PianoBDelayMix", { 0.0, 1.0, 0.0 }); registerCallback<482>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("PianoBDelayPingPong", { 0.0, 1.0, 1.0 }); registerCallback<483>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBReverbOn", { 0.0, 1.0, 1.0 }); registerCallback<484>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBReverbType", { 0.0, 5.0, 1.0 }); registerCallback<485>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBReverbMix", { 0.0, 1.0, 0.0 }); registerCallback<486>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("PianoBReverbColor", { 0.0, 3.0, 1.0 }); registerCallback<487>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBMidFreq", { 200.0, 8000.0, 0.0 }); registerCallback<488>(p); p.setDefaultValue(1000.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBReverbIR", { 0.0, 999.0, 0.0 }); registerCallback<489>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBModTrig", { 0.0, 1.0, 0.0 }); registerCallback<490>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBReserved29", { 0.0, 1.0, 0.0 }); registerCallback<491>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBMod1On", { 0.0, 1.0, 1.0 }); registerCallback<492>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBMod1Type", { 0.0, 6.0, 1.0 }); registerCallback<493>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBMod1Rate", { 0.05, 12.0, 0.0 }); registerCallback<494>(p); p.setDefaultValue(4.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBMod1Amount", { 0.0, 1.0, 0.0 }); registerCallback<495>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("SynthBMod2On", { 0.0, 1.0, 1.0 }); registerCallback<496>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBMod2Type", { 0.0, 6.0, 1.0 }); registerCallback<497>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBMod2Rate", { 0.05, 12.0, 0.0 }); registerCallback<498>(p); p.setDefaultValue(0.8); data.add(std::move(p)); }
		{ parameter::data p("SynthBMod2Amount", { 0.0, 1.0, 0.0 }); registerCallback<499>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("SynthBAmpOn", { 0.0, 1.0, 1.0 }); registerCallback<500>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBAmpType", { 0.0, 6.0, 1.0 }); registerCallback<501>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBDrive", { 0.0, 1.0, 0.0 }); registerCallback<502>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBBass", { -15.0, 15.0, 0.0 }); registerCallback<503>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBMid", { -15.0, 15.0, 0.0 }); registerCallback<504>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBTreble", { -15.0, 15.0, 0.0 }); registerCallback<505>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBCompOn", { 0.0, 1.0, 1.0 }); registerCallback<506>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBCompAmount", { 0.0, 1.0, 0.0 }); registerCallback<507>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynthBCompFast", { 0.0, 1.0, 1.0 }); registerCallback<508>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBDelayOn", { 0.0, 1.0, 1.0 }); registerCallback<509>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBDelayTime", { 10.0, 2000.0, 0.0 }); registerCallback<510>(p); p.setDefaultValue(375.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBDelayFeedback", { 0.0, 1.0, 0.0 }); registerCallback<511>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("SynthBDelayMix", { 0.0, 1.0, 0.0 }); registerCallback<512>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("SynthBDelayPingPong", { 0.0, 1.0, 1.0 }); registerCallback<513>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBReverbOn", { 0.0, 1.0, 1.0 }); registerCallback<514>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBReverbType", { 0.0, 5.0, 1.0 }); registerCallback<515>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBReverbMix", { 0.0, 1.0, 0.0 }); registerCallback<516>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("SynthBReverbColor", { 0.0, 3.0, 1.0 }); registerCallback<517>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBMidFreq", { 200.0, 8000.0, 0.0 }); registerCallback<518>(p); p.setDefaultValue(1000.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBReverbIR", { 0.0, 999.0, 0.0 }); registerCallback<519>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBModTrig", { 0.0, 1.0, 0.0 }); registerCallback<520>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthBReserved29", { 0.0, 1.0, 0.0 }); registerCallback<521>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCMod1On", { 0.0, 1.0, 1.0 }); registerCallback<522>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCMod1Type", { 0.0, 6.0, 1.0 }); registerCallback<523>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCMod1Rate", { 0.05, 12.0, 0.0 }); registerCallback<524>(p); p.setDefaultValue(4.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCMod1Amount", { 0.0, 1.0, 0.0 }); registerCallback<525>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("SynthCMod2On", { 0.0, 1.0, 1.0 }); registerCallback<526>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCMod2Type", { 0.0, 6.0, 1.0 }); registerCallback<527>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCMod2Rate", { 0.05, 12.0, 0.0 }); registerCallback<528>(p); p.setDefaultValue(0.8); data.add(std::move(p)); }
		{ parameter::data p("SynthCMod2Amount", { 0.0, 1.0, 0.0 }); registerCallback<529>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("SynthCAmpOn", { 0.0, 1.0, 1.0 }); registerCallback<530>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCAmpType", { 0.0, 6.0, 1.0 }); registerCallback<531>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCDrive", { 0.0, 1.0, 0.0 }); registerCallback<532>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCBass", { -15.0, 15.0, 0.0 }); registerCallback<533>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCMid", { -15.0, 15.0, 0.0 }); registerCallback<534>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCTreble", { -15.0, 15.0, 0.0 }); registerCallback<535>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCCompOn", { 0.0, 1.0, 1.0 }); registerCallback<536>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCCompAmount", { 0.0, 1.0, 0.0 }); registerCallback<537>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynthCCompFast", { 0.0, 1.0, 1.0 }); registerCallback<538>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCDelayOn", { 0.0, 1.0, 1.0 }); registerCallback<539>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCDelayTime", { 10.0, 2000.0, 0.0 }); registerCallback<540>(p); p.setDefaultValue(375.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCDelayFeedback", { 0.0, 1.0, 0.0 }); registerCallback<541>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("SynthCDelayMix", { 0.0, 1.0, 0.0 }); registerCallback<542>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("SynthCDelayPingPong", { 0.0, 1.0, 1.0 }); registerCallback<543>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCReverbOn", { 0.0, 1.0, 1.0 }); registerCallback<544>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCReverbType", { 0.0, 5.0, 1.0 }); registerCallback<545>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCReverbMix", { 0.0, 1.0, 0.0 }); registerCallback<546>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("SynthCReverbColor", { 0.0, 3.0, 1.0 }); registerCallback<547>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCMidFreq", { 200.0, 8000.0, 0.0 }); registerCallback<548>(p); p.setDefaultValue(1000.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCReverbIR", { 0.0, 999.0, 0.0 }); registerCallback<549>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCModTrig", { 0.0, 1.0, 0.0 }); registerCallback<550>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthCReserved29", { 0.0, 1.0, 0.0 }); registerCallback<551>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDMod1On", { 0.0, 1.0, 1.0 }); registerCallback<552>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDMod1Type", { 0.0, 6.0, 1.0 }); registerCallback<553>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDMod1Rate", { 0.05, 12.0, 0.0 }); registerCallback<554>(p); p.setDefaultValue(4.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDMod1Amount", { 0.0, 1.0, 0.0 }); registerCallback<555>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("SynthDMod2On", { 0.0, 1.0, 1.0 }); registerCallback<556>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDMod2Type", { 0.0, 6.0, 1.0 }); registerCallback<557>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDMod2Rate", { 0.05, 12.0, 0.0 }); registerCallback<558>(p); p.setDefaultValue(0.8); data.add(std::move(p)); }
		{ parameter::data p("SynthDMod2Amount", { 0.0, 1.0, 0.0 }); registerCallback<559>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("SynthDAmpOn", { 0.0, 1.0, 1.0 }); registerCallback<560>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDAmpType", { 0.0, 6.0, 1.0 }); registerCallback<561>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDDrive", { 0.0, 1.0, 0.0 }); registerCallback<562>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDBass", { -15.0, 15.0, 0.0 }); registerCallback<563>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDMid", { -15.0, 15.0, 0.0 }); registerCallback<564>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDTreble", { -15.0, 15.0, 0.0 }); registerCallback<565>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDCompOn", { 0.0, 1.0, 1.0 }); registerCallback<566>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDCompAmount", { 0.0, 1.0, 0.0 }); registerCallback<567>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynthDCompFast", { 0.0, 1.0, 1.0 }); registerCallback<568>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDDelayOn", { 0.0, 1.0, 1.0 }); registerCallback<569>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDDelayTime", { 10.0, 2000.0, 0.0 }); registerCallback<570>(p); p.setDefaultValue(375.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDDelayFeedback", { 0.0, 1.0, 0.0 }); registerCallback<571>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("SynthDDelayMix", { 0.0, 1.0, 0.0 }); registerCallback<572>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("SynthDDelayPingPong", { 0.0, 1.0, 1.0 }); registerCallback<573>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDReverbOn", { 0.0, 1.0, 1.0 }); registerCallback<574>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDReverbType", { 0.0, 5.0, 1.0 }); registerCallback<575>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDReverbMix", { 0.0, 1.0, 0.0 }); registerCallback<576>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("SynthDReverbColor", { 0.0, 3.0, 1.0 }); registerCallback<577>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDMidFreq", { 200.0, 8000.0, 0.0 }); registerCallback<578>(p); p.setDefaultValue(1000.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDReverbIR", { 0.0, 999.0, 0.0 }); registerCallback<579>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDModTrig", { 0.0, 1.0, 0.0 }); registerCallback<580>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthDReserved29", { 0.0, 1.0, 0.0 }); registerCallback<581>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBMod1On", { 0.0, 1.0, 1.0 }); registerCallback<582>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBMod1Type", { 0.0, 6.0, 1.0 }); registerCallback<583>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBMod1Rate", { 0.05, 12.0, 0.0 }); registerCallback<584>(p); p.setDefaultValue(4.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBMod1Amount", { 0.0, 1.0, 0.0 }); registerCallback<585>(p); p.setDefaultValue(0.4); data.add(std::move(p)); }
		{ parameter::data p("OrganBMod2On", { 0.0, 1.0, 1.0 }); registerCallback<586>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBMod2Type", { 0.0, 6.0, 1.0 }); registerCallback<587>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBMod2Rate", { 0.05, 12.0, 0.0 }); registerCallback<588>(p); p.setDefaultValue(0.8); data.add(std::move(p)); }
		{ parameter::data p("OrganBMod2Amount", { 0.0, 1.0, 0.0 }); registerCallback<589>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("OrganBAmpOn", { 0.0, 1.0, 1.0 }); registerCallback<590>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBAmpType", { 0.0, 6.0, 1.0 }); registerCallback<591>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBDrive", { 0.0, 1.0, 0.0 }); registerCallback<592>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBBass", { -15.0, 15.0, 0.0 }); registerCallback<593>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBMid", { -15.0, 15.0, 0.0 }); registerCallback<594>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBTreble", { -15.0, 15.0, 0.0 }); registerCallback<595>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBCompOn", { 0.0, 1.0, 1.0 }); registerCallback<596>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBCompAmount", { 0.0, 1.0, 0.0 }); registerCallback<597>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("OrganBCompFast", { 0.0, 1.0, 1.0 }); registerCallback<598>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBDelayOn", { 0.0, 1.0, 1.0 }); registerCallback<599>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBDelayTime", { 10.0, 2000.0, 0.0 }); registerCallback<600>(p); p.setDefaultValue(375.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBDelayFeedback", { 0.0, 1.0, 0.0 }); registerCallback<601>(p); p.setDefaultValue(0.35); data.add(std::move(p)); }
		{ parameter::data p("OrganBDelayMix", { 0.0, 1.0, 0.0 }); registerCallback<602>(p); p.setDefaultValue(0.25); data.add(std::move(p)); }
		{ parameter::data p("OrganBDelayPingPong", { 0.0, 1.0, 1.0 }); registerCallback<603>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBReverbOn", { 0.0, 1.0, 1.0 }); registerCallback<604>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBReverbType", { 0.0, 5.0, 1.0 }); registerCallback<605>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBReverbMix", { 0.0, 1.0, 0.0 }); registerCallback<606>(p); p.setDefaultValue(0.2); data.add(std::move(p)); }
		{ parameter::data p("OrganBReverbColor", { 0.0, 3.0, 1.0 }); registerCallback<607>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBMidFreq", { 200.0, 8000.0, 0.0 }); registerCallback<608>(p); p.setDefaultValue(1000.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBReverbIR", { 0.0, 999.0, 0.0 }); registerCallback<609>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBModTrig", { 0.0, 1.0, 0.0 }); registerCallback<610>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganBReserved29", { 0.0, 1.0, 0.0 }); registerCallback<611>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoRigCabIR", { 0.0, 1000.0, 0.0 }); registerCallback<612>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthRigCabIR", { 0.0, 1000.0, 0.0 }); registerCallback<613>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OrganRigCabIR", { 0.0, 1000.0, 0.0 }); registerCallback<614>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("LeslieIR", { 0.0, 1000.0, 0.0 }); registerCallback<615>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("UniDetune", { 0.0, 100.0, 0.0 }); registerCallback<616>(p); p.setDefaultValue(12.0); data.add(std::move(p)); }
		{ parameter::data p("FEnvOn", { 0.0, 1.0, 1.0 }); registerCallback<617>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FEnvAttack", { 0.0, 10.0, 0.0 }); registerCallback<618>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FEnvDecay", { 0.0, 45.0, 0.0 }); registerCallback<619>(p); p.setDefaultValue(45.0); data.add(std::move(p)); }
		{ parameter::data p("FEnvSustain", { 0.0, 1.0, 0.0 }); registerCallback<620>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("FEnvRelease", { 0.0, 10.0, 0.0 }); registerCallback<621>(p); p.setDefaultValue(0.05); data.add(std::move(p)); }
		{ parameter::data p("FEnvInvertOn", { 0.0, 1.0, 1.0 }); registerCallback<622>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("KeyTrack", { 0.0, 1.0, 0.0 }); registerCallback<623>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("VelAmp", { 0.0, 1.0, 0.0 }); registerCallback<624>(p); p.setDefaultValue(0.65); data.add(std::move(p)); }
		{ parameter::data p("VelFilter", { 0.0, 1.0, 0.0 }); registerCallback<625>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("EnvOscCtrl", { -1.0, 1.0, 0.0 }); registerCallback<626>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Osc2Level", { 0.0, 1.0, 0.0 }); registerCallback<627>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Osc2Waveform", { 0.0, 4.0, 1.0 }); registerCallback<628>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Osc2Pitch", { -24.0, 24.0, 0.0 }); registerCallback<629>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Osc2Detune", { -50.0, 50.0, 0.0 }); registerCallback<630>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SubLevel", { 0.0, 1.0, 0.0 }); registerCallback<631>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("NoiseLevel", { 0.0, 1.0, 0.0 }); registerCallback<632>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("RingDepth", { 0.0, 1.0, 0.0 }); registerCallback<633>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("RingSpeed", { 1.0, 2000.0, 0.0 }); registerCallback<634>(p); p.setDefaultValue(30.0); data.add(std::move(p)); }
		{ parameter::data p("RingEnv", { -1.0, 1.0, 0.0 }); registerCallback<635>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("HpCutoff", { 10.0, 4000.0, 0.0 }); registerCallback<636>(p); p.setDefaultValue(10.0); data.add(std::move(p)); }
		{ parameter::data p("HpRes", { 0.0, 1.0, 0.0 }); registerCallback<637>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("GlideMode", { 0.0, 1.0, 1.0 }); registerCallback<638>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("NotePrioMode", { 0.0, 2.0, 1.0 }); registerCallback<639>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Accent", { 0.0, 1.0, 0.0 }); registerCallback<640>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FilterDrive", { 0.0, 1.0, 0.0 }); registerCallback<641>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FineTune", { -50.0, 50.0, 0.0 }); registerCallback<642>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpSyncMode", { 0.0, 20.0, 1.0 }); registerCallback<643>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphWheelCutoff", { -1.0, 1.0, 0.0 }); registerCallback<644>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphWheelRes", { -1.0, 1.0, 0.0 }); registerCallback<645>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphWheelCtrl", { -1.0, 1.0, 0.0 }); registerCallback<646>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphWheelFEnv", { -1.0, 1.0, 0.0 }); registerCallback<647>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphWheelLfo", { -1.0, 1.0, 0.0 }); registerCallback<648>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphWheelVol", { -1.0, 1.0, 0.0 }); registerCallback<649>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphAtCutoff", { -1.0, 1.0, 0.0 }); registerCallback<650>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphAtRes", { -1.0, 1.0, 0.0 }); registerCallback<651>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphAtCtrl", { -1.0, 1.0, 0.0 }); registerCallback<652>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphAtFEnv", { -1.0, 1.0, 0.0 }); registerCallback<653>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphAtLfo", { -1.0, 1.0, 0.0 }); registerCallback<654>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphAtVol", { -1.0, 1.0, 0.0 }); registerCallback<655>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphPedalCutoff", { -1.0, 1.0, 0.0 }); registerCallback<656>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphPedalRes", { -1.0, 1.0, 0.0 }); registerCallback<657>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphPedalCtrl", { -1.0, 1.0, 0.0 }); registerCallback<658>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphPedalFEnv", { -1.0, 1.0, 0.0 }); registerCallback<659>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphPedalLfo", { -1.0, 1.0, 0.0 }); registerCallback<660>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MorphPedalVol", { -1.0, 1.0, 0.0 }); registerCallback<661>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBUniDetune", { 0.0, 100.0, 0.0 }); registerCallback<662>(p); p.setDefaultValue(12.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFEnvOn", { 0.0, 1.0, 1.0 }); registerCallback<663>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFEnvAttack", { 0.0, 10.0, 0.0 }); registerCallback<664>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFEnvDecay", { 0.0, 45.0, 0.0 }); registerCallback<665>(p); p.setDefaultValue(45.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFEnvSustain", { 0.0, 1.0, 0.0 }); registerCallback<666>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFEnvRelease", { 0.0, 10.0, 0.0 }); registerCallback<667>(p); p.setDefaultValue(0.05); data.add(std::move(p)); }
		{ parameter::data p("SynBFEnvInvertOn", { 0.0, 1.0, 1.0 }); registerCallback<668>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBKeyTrack", { 0.0, 1.0, 0.0 }); registerCallback<669>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynBVelAmp", { 0.0, 1.0, 0.0 }); registerCallback<670>(p); p.setDefaultValue(0.65); data.add(std::move(p)); }
		{ parameter::data p("SynBVelFilter", { 0.0, 1.0, 0.0 }); registerCallback<671>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBEnvOscCtrl", { -1.0, 1.0, 0.0 }); registerCallback<672>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOsc2Level", { 0.0, 1.0, 0.0 }); registerCallback<673>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOsc2Waveform", { 0.0, 4.0, 1.0 }); registerCallback<674>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOsc2Pitch", { -24.0, 24.0, 0.0 }); registerCallback<675>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOsc2Detune", { -50.0, 50.0, 0.0 }); registerCallback<676>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBSubLevel", { 0.0, 1.0, 0.0 }); registerCallback<677>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBNoiseLevel", { 0.0, 1.0, 0.0 }); registerCallback<678>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBRingDepth", { 0.0, 1.0, 0.0 }); registerCallback<679>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBRingSpeed", { 1.0, 2000.0, 0.0 }); registerCallback<680>(p); p.setDefaultValue(30.0); data.add(std::move(p)); }
		{ parameter::data p("SynBRingEnv", { -1.0, 1.0, 0.0 }); registerCallback<681>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBHpCutoff", { 10.0, 4000.0, 0.0 }); registerCallback<682>(p); p.setDefaultValue(10.0); data.add(std::move(p)); }
		{ parameter::data p("SynBHpRes", { 0.0, 1.0, 0.0 }); registerCallback<683>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBGlideMode", { 0.0, 1.0, 1.0 }); registerCallback<684>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBNotePrioMode", { 0.0, 2.0, 1.0 }); registerCallback<685>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBAccent", { 0.0, 1.0, 0.0 }); registerCallback<686>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFilterDrive", { 0.0, 1.0, 0.0 }); registerCallback<687>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFineTune", { -50.0, 50.0, 0.0 }); registerCallback<688>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpSyncMode", { 0.0, 20.0, 1.0 }); registerCallback<689>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphWheelCutoff", { -1.0, 1.0, 0.0 }); registerCallback<690>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphWheelRes", { -1.0, 1.0, 0.0 }); registerCallback<691>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphWheelCtrl", { -1.0, 1.0, 0.0 }); registerCallback<692>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphWheelFEnv", { -1.0, 1.0, 0.0 }); registerCallback<693>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphWheelLfo", { -1.0, 1.0, 0.0 }); registerCallback<694>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphWheelVol", { -1.0, 1.0, 0.0 }); registerCallback<695>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphAtCutoff", { -1.0, 1.0, 0.0 }); registerCallback<696>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphAtRes", { -1.0, 1.0, 0.0 }); registerCallback<697>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphAtCtrl", { -1.0, 1.0, 0.0 }); registerCallback<698>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphAtFEnv", { -1.0, 1.0, 0.0 }); registerCallback<699>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphAtLfo", { -1.0, 1.0, 0.0 }); registerCallback<700>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphAtVol", { -1.0, 1.0, 0.0 }); registerCallback<701>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphPedalCutoff", { -1.0, 1.0, 0.0 }); registerCallback<702>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphPedalRes", { -1.0, 1.0, 0.0 }); registerCallback<703>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphPedalCtrl", { -1.0, 1.0, 0.0 }); registerCallback<704>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphPedalFEnv", { -1.0, 1.0, 0.0 }); registerCallback<705>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphPedalLfo", { -1.0, 1.0, 0.0 }); registerCallback<706>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBMorphPedalVol", { -1.0, 1.0, 0.0 }); registerCallback<707>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCUniDetune", { 0.0, 100.0, 0.0 }); registerCallback<708>(p); p.setDefaultValue(12.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFEnvOn", { 0.0, 1.0, 1.0 }); registerCallback<709>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFEnvAttack", { 0.0, 10.0, 0.0 }); registerCallback<710>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFEnvDecay", { 0.0, 45.0, 0.0 }); registerCallback<711>(p); p.setDefaultValue(45.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFEnvSustain", { 0.0, 1.0, 0.0 }); registerCallback<712>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFEnvRelease", { 0.0, 10.0, 0.0 }); registerCallback<713>(p); p.setDefaultValue(0.05); data.add(std::move(p)); }
		{ parameter::data p("SynCFEnvInvertOn", { 0.0, 1.0, 1.0 }); registerCallback<714>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCKeyTrack", { 0.0, 1.0, 0.0 }); registerCallback<715>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynCVelAmp", { 0.0, 1.0, 0.0 }); registerCallback<716>(p); p.setDefaultValue(0.65); data.add(std::move(p)); }
		{ parameter::data p("SynCVelFilter", { 0.0, 1.0, 0.0 }); registerCallback<717>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCEnvOscCtrl", { -1.0, 1.0, 0.0 }); registerCallback<718>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOsc2Level", { 0.0, 1.0, 0.0 }); registerCallback<719>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOsc2Waveform", { 0.0, 4.0, 1.0 }); registerCallback<720>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOsc2Pitch", { -24.0, 24.0, 0.0 }); registerCallback<721>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOsc2Detune", { -50.0, 50.0, 0.0 }); registerCallback<722>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCSubLevel", { 0.0, 1.0, 0.0 }); registerCallback<723>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCNoiseLevel", { 0.0, 1.0, 0.0 }); registerCallback<724>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCRingDepth", { 0.0, 1.0, 0.0 }); registerCallback<725>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCRingSpeed", { 1.0, 2000.0, 0.0 }); registerCallback<726>(p); p.setDefaultValue(30.0); data.add(std::move(p)); }
		{ parameter::data p("SynCRingEnv", { -1.0, 1.0, 0.0 }); registerCallback<727>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCHpCutoff", { 10.0, 4000.0, 0.0 }); registerCallback<728>(p); p.setDefaultValue(10.0); data.add(std::move(p)); }
		{ parameter::data p("SynCHpRes", { 0.0, 1.0, 0.0 }); registerCallback<729>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCGlideMode", { 0.0, 1.0, 1.0 }); registerCallback<730>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCNotePrioMode", { 0.0, 2.0, 1.0 }); registerCallback<731>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCAccent", { 0.0, 1.0, 0.0 }); registerCallback<732>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFilterDrive", { 0.0, 1.0, 0.0 }); registerCallback<733>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFineTune", { -50.0, 50.0, 0.0 }); registerCallback<734>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpSyncMode", { 0.0, 20.0, 1.0 }); registerCallback<735>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphWheelCutoff", { -1.0, 1.0, 0.0 }); registerCallback<736>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphWheelRes", { -1.0, 1.0, 0.0 }); registerCallback<737>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphWheelCtrl", { -1.0, 1.0, 0.0 }); registerCallback<738>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphWheelFEnv", { -1.0, 1.0, 0.0 }); registerCallback<739>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphWheelLfo", { -1.0, 1.0, 0.0 }); registerCallback<740>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphWheelVol", { -1.0, 1.0, 0.0 }); registerCallback<741>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphAtCutoff", { -1.0, 1.0, 0.0 }); registerCallback<742>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphAtRes", { -1.0, 1.0, 0.0 }); registerCallback<743>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphAtCtrl", { -1.0, 1.0, 0.0 }); registerCallback<744>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphAtFEnv", { -1.0, 1.0, 0.0 }); registerCallback<745>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphAtLfo", { -1.0, 1.0, 0.0 }); registerCallback<746>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphAtVol", { -1.0, 1.0, 0.0 }); registerCallback<747>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphPedalCutoff", { -1.0, 1.0, 0.0 }); registerCallback<748>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphPedalRes", { -1.0, 1.0, 0.0 }); registerCallback<749>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphPedalCtrl", { -1.0, 1.0, 0.0 }); registerCallback<750>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphPedalFEnv", { -1.0, 1.0, 0.0 }); registerCallback<751>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphPedalLfo", { -1.0, 1.0, 0.0 }); registerCallback<752>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCMorphPedalVol", { -1.0, 1.0, 0.0 }); registerCallback<753>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDUniDetune", { 0.0, 100.0, 0.0 }); registerCallback<754>(p); p.setDefaultValue(12.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFEnvOn", { 0.0, 1.0, 1.0 }); registerCallback<755>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFEnvAttack", { 0.0, 10.0, 0.0 }); registerCallback<756>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFEnvDecay", { 0.0, 45.0, 0.0 }); registerCallback<757>(p); p.setDefaultValue(45.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFEnvSustain", { 0.0, 1.0, 0.0 }); registerCallback<758>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFEnvRelease", { 0.0, 10.0, 0.0 }); registerCallback<759>(p); p.setDefaultValue(0.05); data.add(std::move(p)); }
		{ parameter::data p("SynDFEnvInvertOn", { 0.0, 1.0, 1.0 }); registerCallback<760>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDKeyTrack", { 0.0, 1.0, 0.0 }); registerCallback<761>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("SynDVelAmp", { 0.0, 1.0, 0.0 }); registerCallback<762>(p); p.setDefaultValue(0.65); data.add(std::move(p)); }
		{ parameter::data p("SynDVelFilter", { 0.0, 1.0, 0.0 }); registerCallback<763>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDEnvOscCtrl", { -1.0, 1.0, 0.0 }); registerCallback<764>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOsc2Level", { 0.0, 1.0, 0.0 }); registerCallback<765>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOsc2Waveform", { 0.0, 4.0, 1.0 }); registerCallback<766>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOsc2Pitch", { -24.0, 24.0, 0.0 }); registerCallback<767>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOsc2Detune", { -50.0, 50.0, 0.0 }); registerCallback<768>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDSubLevel", { 0.0, 1.0, 0.0 }); registerCallback<769>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDNoiseLevel", { 0.0, 1.0, 0.0 }); registerCallback<770>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDRingDepth", { 0.0, 1.0, 0.0 }); registerCallback<771>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDRingSpeed", { 1.0, 2000.0, 0.0 }); registerCallback<772>(p); p.setDefaultValue(30.0); data.add(std::move(p)); }
		{ parameter::data p("SynDRingEnv", { -1.0, 1.0, 0.0 }); registerCallback<773>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDHpCutoff", { 10.0, 4000.0, 0.0 }); registerCallback<774>(p); p.setDefaultValue(10.0); data.add(std::move(p)); }
		{ parameter::data p("SynDHpRes", { 0.0, 1.0, 0.0 }); registerCallback<775>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDGlideMode", { 0.0, 1.0, 1.0 }); registerCallback<776>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDNotePrioMode", { 0.0, 2.0, 1.0 }); registerCallback<777>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDAccent", { 0.0, 1.0, 0.0 }); registerCallback<778>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFilterDrive", { 0.0, 1.0, 0.0 }); registerCallback<779>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFineTune", { -50.0, 50.0, 0.0 }); registerCallback<780>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpSyncMode", { 0.0, 20.0, 1.0 }); registerCallback<781>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphWheelCutoff", { -1.0, 1.0, 0.0 }); registerCallback<782>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphWheelRes", { -1.0, 1.0, 0.0 }); registerCallback<783>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphWheelCtrl", { -1.0, 1.0, 0.0 }); registerCallback<784>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphWheelFEnv", { -1.0, 1.0, 0.0 }); registerCallback<785>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphWheelLfo", { -1.0, 1.0, 0.0 }); registerCallback<786>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphWheelVol", { -1.0, 1.0, 0.0 }); registerCallback<787>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphAtCutoff", { -1.0, 1.0, 0.0 }); registerCallback<788>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphAtRes", { -1.0, 1.0, 0.0 }); registerCallback<789>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphAtCtrl", { -1.0, 1.0, 0.0 }); registerCallback<790>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphAtFEnv", { -1.0, 1.0, 0.0 }); registerCallback<791>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphAtLfo", { -1.0, 1.0, 0.0 }); registerCallback<792>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphAtVol", { -1.0, 1.0, 0.0 }); registerCallback<793>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphPedalCutoff", { -1.0, 1.0, 0.0 }); registerCallback<794>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphPedalRes", { -1.0, 1.0, 0.0 }); registerCallback<795>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphPedalCtrl", { -1.0, 1.0, 0.0 }); registerCallback<796>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphPedalFEnv", { -1.0, 1.0, 0.0 }); registerCallback<797>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphPedalLfo", { -1.0, 1.0, 0.0 }); registerCallback<798>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDMorphPedalVol", { -1.0, 1.0, 0.0 }); registerCallback<799>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBodyIR", { 0.0, 1000.0, 0.0 }); registerCallback<800>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoBodyMix", { 0.0, 1.0, 0.0 }); registerCallback<801>(p); p.setDefaultValue(0.5); data.add(std::move(p)); }
		{ parameter::data p("OversampleMode", { 0.0, 2.0, 1.0 }); registerCallback<802>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op1Level", { 0.0, 1.0, 0.0 }); registerCallback<803>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op2Level", { 0.0, 1.0, 0.0 }); registerCallback<804>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op3Level", { 0.0, 1.0, 0.0 }); registerCallback<805>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op4Level", { 0.0, 1.0, 0.0 }); registerCallback<806>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op1Ratio", { 0.0, 32.0, 0.0 }); registerCallback<807>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op2Ratio", { 0.0, 32.0, 0.0 }); registerCallback<808>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op3Ratio", { 0.0, 32.0, 0.0 }); registerCallback<809>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op4Ratio", { 0.0, 32.0, 0.0 }); registerCallback<810>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op1Attack", { 0.0, 10.0, 0.0 }); registerCallback<811>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op2Attack", { 0.0, 10.0, 0.0 }); registerCallback<812>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op3Attack", { 0.0, 10.0, 0.0 }); registerCallback<813>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op4Attack", { 0.0, 10.0, 0.0 }); registerCallback<814>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op1Decay", { 0.0, 20.0, 0.0 }); registerCallback<815>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op2Decay", { 0.0, 20.0, 0.0 }); registerCallback<816>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op3Decay", { 0.0, 20.0, 0.0 }); registerCallback<817>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op4Decay", { 0.0, 20.0, 0.0 }); registerCallback<818>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op1Sustain", { 0.0, 1.0, 0.0 }); registerCallback<819>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op2Sustain", { 0.0, 1.0, 0.0 }); registerCallback<820>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op3Sustain", { 0.0, 1.0, 0.0 }); registerCallback<821>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Op4Sustain", { 0.0, 1.0, 0.0 }); registerCallback<822>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4Feedback", { 0.0, 1.0, 0.0 }); registerCallback<823>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op1Level", { 0.0, 1.0, 0.0 }); registerCallback<824>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op2Level", { 0.0, 1.0, 0.0 }); registerCallback<825>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op3Level", { 0.0, 1.0, 0.0 }); registerCallback<826>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op4Level", { 0.0, 1.0, 0.0 }); registerCallback<827>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op1Ratio", { 0.0, 32.0, 0.0 }); registerCallback<828>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op2Ratio", { 0.0, 32.0, 0.0 }); registerCallback<829>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op3Ratio", { 0.0, 32.0, 0.0 }); registerCallback<830>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op4Ratio", { 0.0, 32.0, 0.0 }); registerCallback<831>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op1Attack", { 0.0, 10.0, 0.0 }); registerCallback<832>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op2Attack", { 0.0, 10.0, 0.0 }); registerCallback<833>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op3Attack", { 0.0, 10.0, 0.0 }); registerCallback<834>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op4Attack", { 0.0, 10.0, 0.0 }); registerCallback<835>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op1Decay", { 0.0, 20.0, 0.0 }); registerCallback<836>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op2Decay", { 0.0, 20.0, 0.0 }); registerCallback<837>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op3Decay", { 0.0, 20.0, 0.0 }); registerCallback<838>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op4Decay", { 0.0, 20.0, 0.0 }); registerCallback<839>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op1Sustain", { 0.0, 1.0, 0.0 }); registerCallback<840>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op2Sustain", { 0.0, 1.0, 0.0 }); registerCallback<841>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op3Sustain", { 0.0, 1.0, 0.0 }); registerCallback<842>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Op4Sustain", { 0.0, 1.0, 0.0 }); registerCallback<843>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4Feedback", { 0.0, 1.0, 0.0 }); registerCallback<844>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op1Level", { 0.0, 1.0, 0.0 }); registerCallback<845>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op2Level", { 0.0, 1.0, 0.0 }); registerCallback<846>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op3Level", { 0.0, 1.0, 0.0 }); registerCallback<847>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op4Level", { 0.0, 1.0, 0.0 }); registerCallback<848>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op1Ratio", { 0.0, 32.0, 0.0 }); registerCallback<849>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op2Ratio", { 0.0, 32.0, 0.0 }); registerCallback<850>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op3Ratio", { 0.0, 32.0, 0.0 }); registerCallback<851>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op4Ratio", { 0.0, 32.0, 0.0 }); registerCallback<852>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op1Attack", { 0.0, 10.0, 0.0 }); registerCallback<853>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op2Attack", { 0.0, 10.0, 0.0 }); registerCallback<854>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op3Attack", { 0.0, 10.0, 0.0 }); registerCallback<855>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op4Attack", { 0.0, 10.0, 0.0 }); registerCallback<856>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op1Decay", { 0.0, 20.0, 0.0 }); registerCallback<857>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op2Decay", { 0.0, 20.0, 0.0 }); registerCallback<858>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op3Decay", { 0.0, 20.0, 0.0 }); registerCallback<859>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op4Decay", { 0.0, 20.0, 0.0 }); registerCallback<860>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op1Sustain", { 0.0, 1.0, 0.0 }); registerCallback<861>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op2Sustain", { 0.0, 1.0, 0.0 }); registerCallback<862>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op3Sustain", { 0.0, 1.0, 0.0 }); registerCallback<863>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Op4Sustain", { 0.0, 1.0, 0.0 }); registerCallback<864>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4Feedback", { 0.0, 1.0, 0.0 }); registerCallback<865>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op1Level", { 0.0, 1.0, 0.0 }); registerCallback<866>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op2Level", { 0.0, 1.0, 0.0 }); registerCallback<867>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op3Level", { 0.0, 1.0, 0.0 }); registerCallback<868>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op4Level", { 0.0, 1.0, 0.0 }); registerCallback<869>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op1Ratio", { 0.0, 32.0, 0.0 }); registerCallback<870>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op2Ratio", { 0.0, 32.0, 0.0 }); registerCallback<871>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op3Ratio", { 0.0, 32.0, 0.0 }); registerCallback<872>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op4Ratio", { 0.0, 32.0, 0.0 }); registerCallback<873>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op1Attack", { 0.0, 10.0, 0.0 }); registerCallback<874>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op2Attack", { 0.0, 10.0, 0.0 }); registerCallback<875>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op3Attack", { 0.0, 10.0, 0.0 }); registerCallback<876>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op4Attack", { 0.0, 10.0, 0.0 }); registerCallback<877>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op1Decay", { 0.0, 20.0, 0.0 }); registerCallback<878>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op2Decay", { 0.0, 20.0, 0.0 }); registerCallback<879>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op3Decay", { 0.0, 20.0, 0.0 }); registerCallback<880>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op4Decay", { 0.0, 20.0, 0.0 }); registerCallback<881>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op1Sustain", { 0.0, 1.0, 0.0 }); registerCallback<882>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op2Sustain", { 0.0, 1.0, 0.0 }); registerCallback<883>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op3Sustain", { 0.0, 1.0, 0.0 }); registerCallback<884>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Op4Sustain", { 0.0, 1.0, 0.0 }); registerCallback<885>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4Feedback", { 0.0, 1.0, 0.0 }); registerCallback<886>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Fm4AntiAlias", { 0.0, 1.0, 0.0 }); registerCallback<887>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFm4AntiAlias", { 0.0, 1.0, 0.0 }); registerCallback<888>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFm4AntiAlias", { 0.0, 1.0, 0.0 }); registerCallback<889>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFm4AntiAlias", { 0.0, 1.0, 0.0 }); registerCallback<890>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("RhodesVariant", { 0.0, 8.0, 1.0 }); registerCallback<891>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("WurliVariant", { 0.0, 8.0, 1.0 }); registerCallback<892>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ClavVariant", { 0.0, 4.0, 1.0 }); registerCallback<893>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("OutputBoost", { 0.0, 18.0, 0.0 }); registerCallback<894>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Realism", { 0.0, 1.0, 0.0 }); registerCallback<895>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes1", { 0.0, 16777215.0, 0.0 }); registerCallback<896>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes2", { 0.0, 16777215.0, 0.0 }); registerCallback<897>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes3", { 0.0, 16777215.0, 0.0 }); registerCallback<898>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes4", { 0.0, 16777215.0, 0.0 }); registerCallback<899>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes5", { 0.0, 16777215.0, 0.0 }); registerCallback<900>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes6", { 0.0, 16777215.0, 0.0 }); registerCallback<901>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes7", { 0.0, 16777215.0, 0.0 }); registerCallback<902>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes8", { 0.0, 16777215.0, 0.0 }); registerCallback<903>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes9", { 0.0, 16777215.0, 0.0 }); registerCallback<904>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes10", { 0.0, 16777215.0, 0.0 }); registerCallback<905>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes11", { 0.0, 16777215.0, 0.0 }); registerCallback<906>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes12", { 0.0, 16777215.0, 0.0 }); registerCallback<907>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes13", { 0.0, 16777215.0, 0.0 }); registerCallback<908>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes14", { 0.0, 16777215.0, 0.0 }); registerCallback<909>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes15", { 0.0, 16777215.0, 0.0 }); registerCallback<910>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes16", { 0.0, 16777215.0, 0.0 }); registerCallback<911>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape1", { 0.0, 8388607.0, 0.0 }); registerCallback<912>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape2", { 0.0, 8388607.0, 0.0 }); registerCallback<913>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape3", { 0.0, 8388607.0, 0.0 }); registerCallback<914>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape4", { 0.0, 8388607.0, 0.0 }); registerCallback<915>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape5", { 0.0, 8388607.0, 0.0 }); registerCallback<916>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape6", { 0.0, 8388607.0, 0.0 }); registerCallback<917>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape7", { 0.0, 8388607.0, 0.0 }); registerCallback<918>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape8", { 0.0, 8388607.0, 0.0 }); registerCallback<919>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape9", { 0.0, 8388607.0, 0.0 }); registerCallback<920>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape10", { 0.0, 8388607.0, 0.0 }); registerCallback<921>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape11", { 0.0, 8388607.0, 0.0 }); registerCallback<922>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape12", { 0.0, 8388607.0, 0.0 }); registerCallback<923>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape13", { 0.0, 8388607.0, 0.0 }); registerCallback<924>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape14", { 0.0, 8388607.0, 0.0 }); registerCallback<925>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape15", { 0.0, 8388607.0, 0.0 }); registerCallback<926>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape16", { 0.0, 8388607.0, 0.0 }); registerCallback<927>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra1", { 0.0, 16777215.0, 0.0 }); registerCallback<928>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra2", { 0.0, 16777215.0, 0.0 }); registerCallback<929>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra3", { 0.0, 16777215.0, 0.0 }); registerCallback<930>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra4", { 0.0, 16777215.0, 0.0 }); registerCallback<931>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra5", { 0.0, 16777215.0, 0.0 }); registerCallback<932>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra6", { 0.0, 16777215.0, 0.0 }); registerCallback<933>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra7", { 0.0, 16777215.0, 0.0 }); registerCallback<934>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra8", { 0.0, 16777215.0, 0.0 }); registerCallback<935>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra9", { 0.0, 16777215.0, 0.0 }); registerCallback<936>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra10", { 0.0, 16777215.0, 0.0 }); registerCallback<937>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra11", { 0.0, 16777215.0, 0.0 }); registerCallback<938>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra12", { 0.0, 16777215.0, 0.0 }); registerCallback<939>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra13", { 0.0, 16777215.0, 0.0 }); registerCallback<940>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra14", { 0.0, 16777215.0, 0.0 }); registerCallback<941>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra15", { 0.0, 16777215.0, 0.0 }); registerCallback<942>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra16", { 0.0, 16777215.0, 0.0 }); registerCallback<943>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpZigzag", { 0.0, 1.0, 0.0 }); registerCallback<944>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpGateHard", { 0.0, 1.0, 0.0 }); registerCallback<945>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("ArpPolyDir", { 0.0, 3.0, 0.0 }); registerCallback<946>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes1", { 0.0, 16777215.0, 0.0 }); registerCallback<947>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes2", { 0.0, 16777215.0, 0.0 }); registerCallback<948>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes3", { 0.0, 16777215.0, 0.0 }); registerCallback<949>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes4", { 0.0, 16777215.0, 0.0 }); registerCallback<950>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes5", { 0.0, 16777215.0, 0.0 }); registerCallback<951>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes6", { 0.0, 16777215.0, 0.0 }); registerCallback<952>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes7", { 0.0, 16777215.0, 0.0 }); registerCallback<953>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes8", { 0.0, 16777215.0, 0.0 }); registerCallback<954>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes9", { 0.0, 16777215.0, 0.0 }); registerCallback<955>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes10", { 0.0, 16777215.0, 0.0 }); registerCallback<956>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes11", { 0.0, 16777215.0, 0.0 }); registerCallback<957>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes12", { 0.0, 16777215.0, 0.0 }); registerCallback<958>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes13", { 0.0, 16777215.0, 0.0 }); registerCallback<959>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes14", { 0.0, 16777215.0, 0.0 }); registerCallback<960>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes15", { 0.0, 16777215.0, 0.0 }); registerCallback<961>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes16", { 0.0, 16777215.0, 0.0 }); registerCallback<962>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape1", { 0.0, 8388607.0, 0.0 }); registerCallback<963>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape2", { 0.0, 8388607.0, 0.0 }); registerCallback<964>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape3", { 0.0, 8388607.0, 0.0 }); registerCallback<965>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape4", { 0.0, 8388607.0, 0.0 }); registerCallback<966>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape5", { 0.0, 8388607.0, 0.0 }); registerCallback<967>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape6", { 0.0, 8388607.0, 0.0 }); registerCallback<968>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape7", { 0.0, 8388607.0, 0.0 }); registerCallback<969>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape8", { 0.0, 8388607.0, 0.0 }); registerCallback<970>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape9", { 0.0, 8388607.0, 0.0 }); registerCallback<971>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape10", { 0.0, 8388607.0, 0.0 }); registerCallback<972>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape11", { 0.0, 8388607.0, 0.0 }); registerCallback<973>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape12", { 0.0, 8388607.0, 0.0 }); registerCallback<974>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape13", { 0.0, 8388607.0, 0.0 }); registerCallback<975>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape14", { 0.0, 8388607.0, 0.0 }); registerCallback<976>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape15", { 0.0, 8388607.0, 0.0 }); registerCallback<977>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape16", { 0.0, 8388607.0, 0.0 }); registerCallback<978>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra1", { 0.0, 16777215.0, 0.0 }); registerCallback<979>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra2", { 0.0, 16777215.0, 0.0 }); registerCallback<980>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra3", { 0.0, 16777215.0, 0.0 }); registerCallback<981>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra4", { 0.0, 16777215.0, 0.0 }); registerCallback<982>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra5", { 0.0, 16777215.0, 0.0 }); registerCallback<983>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra6", { 0.0, 16777215.0, 0.0 }); registerCallback<984>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra7", { 0.0, 16777215.0, 0.0 }); registerCallback<985>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra8", { 0.0, 16777215.0, 0.0 }); registerCallback<986>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra9", { 0.0, 16777215.0, 0.0 }); registerCallback<987>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra10", { 0.0, 16777215.0, 0.0 }); registerCallback<988>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra11", { 0.0, 16777215.0, 0.0 }); registerCallback<989>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra12", { 0.0, 16777215.0, 0.0 }); registerCallback<990>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra13", { 0.0, 16777215.0, 0.0 }); registerCallback<991>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra14", { 0.0, 16777215.0, 0.0 }); registerCallback<992>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra15", { 0.0, 16777215.0, 0.0 }); registerCallback<993>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra16", { 0.0, 16777215.0, 0.0 }); registerCallback<994>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpZigzag", { 0.0, 1.0, 0.0 }); registerCallback<995>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpGateHard", { 0.0, 1.0, 0.0 }); registerCallback<996>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpPolyDir", { 0.0, 3.0, 0.0 }); registerCallback<997>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes1", { 0.0, 16777215.0, 0.0 }); registerCallback<998>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes2", { 0.0, 16777215.0, 0.0 }); registerCallback<999>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes3", { 0.0, 16777215.0, 0.0 }); registerCallback<1000>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes4", { 0.0, 16777215.0, 0.0 }); registerCallback<1001>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes5", { 0.0, 16777215.0, 0.0 }); registerCallback<1002>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes6", { 0.0, 16777215.0, 0.0 }); registerCallback<1003>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes7", { 0.0, 16777215.0, 0.0 }); registerCallback<1004>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes8", { 0.0, 16777215.0, 0.0 }); registerCallback<1005>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes9", { 0.0, 16777215.0, 0.0 }); registerCallback<1006>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes10", { 0.0, 16777215.0, 0.0 }); registerCallback<1007>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes11", { 0.0, 16777215.0, 0.0 }); registerCallback<1008>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes12", { 0.0, 16777215.0, 0.0 }); registerCallback<1009>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes13", { 0.0, 16777215.0, 0.0 }); registerCallback<1010>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes14", { 0.0, 16777215.0, 0.0 }); registerCallback<1011>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes15", { 0.0, 16777215.0, 0.0 }); registerCallback<1012>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes16", { 0.0, 16777215.0, 0.0 }); registerCallback<1013>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape1", { 0.0, 8388607.0, 0.0 }); registerCallback<1014>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape2", { 0.0, 8388607.0, 0.0 }); registerCallback<1015>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape3", { 0.0, 8388607.0, 0.0 }); registerCallback<1016>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape4", { 0.0, 8388607.0, 0.0 }); registerCallback<1017>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape5", { 0.0, 8388607.0, 0.0 }); registerCallback<1018>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape6", { 0.0, 8388607.0, 0.0 }); registerCallback<1019>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape7", { 0.0, 8388607.0, 0.0 }); registerCallback<1020>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape8", { 0.0, 8388607.0, 0.0 }); registerCallback<1021>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape9", { 0.0, 8388607.0, 0.0 }); registerCallback<1022>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape10", { 0.0, 8388607.0, 0.0 }); registerCallback<1023>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape11", { 0.0, 8388607.0, 0.0 }); registerCallback<1024>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape12", { 0.0, 8388607.0, 0.0 }); registerCallback<1025>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape13", { 0.0, 8388607.0, 0.0 }); registerCallback<1026>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape14", { 0.0, 8388607.0, 0.0 }); registerCallback<1027>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape15", { 0.0, 8388607.0, 0.0 }); registerCallback<1028>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape16", { 0.0, 8388607.0, 0.0 }); registerCallback<1029>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra1", { 0.0, 16777215.0, 0.0 }); registerCallback<1030>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra2", { 0.0, 16777215.0, 0.0 }); registerCallback<1031>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra3", { 0.0, 16777215.0, 0.0 }); registerCallback<1032>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra4", { 0.0, 16777215.0, 0.0 }); registerCallback<1033>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra5", { 0.0, 16777215.0, 0.0 }); registerCallback<1034>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra6", { 0.0, 16777215.0, 0.0 }); registerCallback<1035>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra7", { 0.0, 16777215.0, 0.0 }); registerCallback<1036>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra8", { 0.0, 16777215.0, 0.0 }); registerCallback<1037>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra9", { 0.0, 16777215.0, 0.0 }); registerCallback<1038>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra10", { 0.0, 16777215.0, 0.0 }); registerCallback<1039>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra11", { 0.0, 16777215.0, 0.0 }); registerCallback<1040>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra12", { 0.0, 16777215.0, 0.0 }); registerCallback<1041>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra13", { 0.0, 16777215.0, 0.0 }); registerCallback<1042>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra14", { 0.0, 16777215.0, 0.0 }); registerCallback<1043>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra15", { 0.0, 16777215.0, 0.0 }); registerCallback<1044>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra16", { 0.0, 16777215.0, 0.0 }); registerCallback<1045>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpZigzag", { 0.0, 1.0, 0.0 }); registerCallback<1046>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpGateHard", { 0.0, 1.0, 0.0 }); registerCallback<1047>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpPolyDir", { 0.0, 3.0, 0.0 }); registerCallback<1048>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes1", { 0.0, 16777215.0, 0.0 }); registerCallback<1049>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes2", { 0.0, 16777215.0, 0.0 }); registerCallback<1050>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes3", { 0.0, 16777215.0, 0.0 }); registerCallback<1051>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes4", { 0.0, 16777215.0, 0.0 }); registerCallback<1052>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes5", { 0.0, 16777215.0, 0.0 }); registerCallback<1053>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes6", { 0.0, 16777215.0, 0.0 }); registerCallback<1054>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes7", { 0.0, 16777215.0, 0.0 }); registerCallback<1055>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes8", { 0.0, 16777215.0, 0.0 }); registerCallback<1056>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes9", { 0.0, 16777215.0, 0.0 }); registerCallback<1057>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes10", { 0.0, 16777215.0, 0.0 }); registerCallback<1058>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes11", { 0.0, 16777215.0, 0.0 }); registerCallback<1059>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes12", { 0.0, 16777215.0, 0.0 }); registerCallback<1060>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes13", { 0.0, 16777215.0, 0.0 }); registerCallback<1061>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes14", { 0.0, 16777215.0, 0.0 }); registerCallback<1062>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes15", { 0.0, 16777215.0, 0.0 }); registerCallback<1063>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes16", { 0.0, 16777215.0, 0.0 }); registerCallback<1064>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape1", { 0.0, 8388607.0, 0.0 }); registerCallback<1065>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape2", { 0.0, 8388607.0, 0.0 }); registerCallback<1066>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape3", { 0.0, 8388607.0, 0.0 }); registerCallback<1067>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape4", { 0.0, 8388607.0, 0.0 }); registerCallback<1068>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape5", { 0.0, 8388607.0, 0.0 }); registerCallback<1069>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape6", { 0.0, 8388607.0, 0.0 }); registerCallback<1070>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape7", { 0.0, 8388607.0, 0.0 }); registerCallback<1071>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape8", { 0.0, 8388607.0, 0.0 }); registerCallback<1072>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape9", { 0.0, 8388607.0, 0.0 }); registerCallback<1073>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape10", { 0.0, 8388607.0, 0.0 }); registerCallback<1074>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape11", { 0.0, 8388607.0, 0.0 }); registerCallback<1075>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape12", { 0.0, 8388607.0, 0.0 }); registerCallback<1076>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape13", { 0.0, 8388607.0, 0.0 }); registerCallback<1077>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape14", { 0.0, 8388607.0, 0.0 }); registerCallback<1078>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape15", { 0.0, 8388607.0, 0.0 }); registerCallback<1079>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape16", { 0.0, 8388607.0, 0.0 }); registerCallback<1080>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra1", { 0.0, 16777215.0, 0.0 }); registerCallback<1081>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra2", { 0.0, 16777215.0, 0.0 }); registerCallback<1082>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra3", { 0.0, 16777215.0, 0.0 }); registerCallback<1083>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra4", { 0.0, 16777215.0, 0.0 }); registerCallback<1084>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra5", { 0.0, 16777215.0, 0.0 }); registerCallback<1085>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra6", { 0.0, 16777215.0, 0.0 }); registerCallback<1086>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra7", { 0.0, 16777215.0, 0.0 }); registerCallback<1087>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra8", { 0.0, 16777215.0, 0.0 }); registerCallback<1088>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra9", { 0.0, 16777215.0, 0.0 }); registerCallback<1089>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra10", { 0.0, 16777215.0, 0.0 }); registerCallback<1090>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra11", { 0.0, 16777215.0, 0.0 }); registerCallback<1091>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra12", { 0.0, 16777215.0, 0.0 }); registerCallback<1092>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra13", { 0.0, 16777215.0, 0.0 }); registerCallback<1093>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra14", { 0.0, 16777215.0, 0.0 }); registerCallback<1094>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra15", { 0.0, 16777215.0, 0.0 }); registerCallback<1095>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra16", { 0.0, 16777215.0, 0.0 }); registerCallback<1096>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpZigzag", { 0.0, 1.0, 0.0 }); registerCallback<1097>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpGateHard", { 0.0, 1.0, 0.0 }); registerCallback<1098>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpPolyDir", { 0.0, 3.0, 0.0 }); registerCallback<1099>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpPattern", { -1.0, 9.0, 0.0 }); registerCallback<1100>(p); p.setDefaultValue(-1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpPatternLength", { 0.0, 32.0, 0.0 }); registerCallback<1101>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpPattern", { -1.0, 9.0, 0.0 }); registerCallback<1102>(p); p.setDefaultValue(-1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpPatternLength", { 0.0, 32.0, 0.0 }); registerCallback<1103>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpPattern", { -1.0, 9.0, 0.0 }); registerCallback<1104>(p); p.setDefaultValue(-1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpPatternLength", { 0.0, 32.0, 0.0 }); registerCallback<1105>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes17", { 0.0, 16777215.0, 0.0 }); registerCallback<1106>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes18", { 0.0, 16777215.0, 0.0 }); registerCallback<1107>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes19", { 0.0, 16777215.0, 0.0 }); registerCallback<1108>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes20", { 0.0, 16777215.0, 0.0 }); registerCallback<1109>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes21", { 0.0, 16777215.0, 0.0 }); registerCallback<1110>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes22", { 0.0, 16777215.0, 0.0 }); registerCallback<1111>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes23", { 0.0, 16777215.0, 0.0 }); registerCallback<1112>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes24", { 0.0, 16777215.0, 0.0 }); registerCallback<1113>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes25", { 0.0, 16777215.0, 0.0 }); registerCallback<1114>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes26", { 0.0, 16777215.0, 0.0 }); registerCallback<1115>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes27", { 0.0, 16777215.0, 0.0 }); registerCallback<1116>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes28", { 0.0, 16777215.0, 0.0 }); registerCallback<1117>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes29", { 0.0, 16777215.0, 0.0 }); registerCallback<1118>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes30", { 0.0, 16777215.0, 0.0 }); registerCallback<1119>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes31", { 0.0, 16777215.0, 0.0 }); registerCallback<1120>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepNotes32", { 0.0, 16777215.0, 0.0 }); registerCallback<1121>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape17", { 0.0, 8388607.0, 0.0 }); registerCallback<1122>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape18", { 0.0, 8388607.0, 0.0 }); registerCallback<1123>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape19", { 0.0, 8388607.0, 0.0 }); registerCallback<1124>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape20", { 0.0, 8388607.0, 0.0 }); registerCallback<1125>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape21", { 0.0, 8388607.0, 0.0 }); registerCallback<1126>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape22", { 0.0, 8388607.0, 0.0 }); registerCallback<1127>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape23", { 0.0, 8388607.0, 0.0 }); registerCallback<1128>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape24", { 0.0, 8388607.0, 0.0 }); registerCallback<1129>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape25", { 0.0, 8388607.0, 0.0 }); registerCallback<1130>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape26", { 0.0, 8388607.0, 0.0 }); registerCallback<1131>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape27", { 0.0, 8388607.0, 0.0 }); registerCallback<1132>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape28", { 0.0, 8388607.0, 0.0 }); registerCallback<1133>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape29", { 0.0, 8388607.0, 0.0 }); registerCallback<1134>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape30", { 0.0, 8388607.0, 0.0 }); registerCallback<1135>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape31", { 0.0, 8388607.0, 0.0 }); registerCallback<1136>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepShape32", { 0.0, 8388607.0, 0.0 }); registerCallback<1137>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra17", { 0.0, 16777215.0, 0.0 }); registerCallback<1138>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra18", { 0.0, 16777215.0, 0.0 }); registerCallback<1139>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra19", { 0.0, 16777215.0, 0.0 }); registerCallback<1140>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra20", { 0.0, 16777215.0, 0.0 }); registerCallback<1141>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra21", { 0.0, 16777215.0, 0.0 }); registerCallback<1142>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra22", { 0.0, 16777215.0, 0.0 }); registerCallback<1143>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra23", { 0.0, 16777215.0, 0.0 }); registerCallback<1144>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra24", { 0.0, 16777215.0, 0.0 }); registerCallback<1145>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra25", { 0.0, 16777215.0, 0.0 }); registerCallback<1146>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra26", { 0.0, 16777215.0, 0.0 }); registerCallback<1147>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra27", { 0.0, 16777215.0, 0.0 }); registerCallback<1148>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra28", { 0.0, 16777215.0, 0.0 }); registerCallback<1149>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra29", { 0.0, 16777215.0, 0.0 }); registerCallback<1150>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra30", { 0.0, 16777215.0, 0.0 }); registerCallback<1151>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra31", { 0.0, 16777215.0, 0.0 }); registerCallback<1152>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStepExtra32", { 0.0, 16777215.0, 0.0 }); registerCallback<1153>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("ArpSwing", { 0.0, 1.0, 0.0 }); registerCallback<1154>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLength", { 0.05, 2.0, 0.0 }); registerCallback<1155>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("ArpChance", { 0.0, 1.0, 0.0 }); registerCallback<1156>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("ArpHuman", { 0.0, 1.0, 0.0 }); registerCallback<1157>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpKeyVel", { 0.0, 1.0, 0.0 }); registerCallback<1158>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("ArpShift", { -24.0, 24.0, 0.0 }); registerCallback<1159>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpShiftTimes", { 1.0, 8.0, 0.0 }); registerCallback<1160>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("ArpOffset", { 0.0, 15.0, 0.0 }); registerCallback<1161>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpRepeats", { 0.0, 16.0, 0.0 }); registerCallback<1162>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpTrigger", { 0.0, 2.0, 0.0 }); registerCallback<1163>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpPlayDir", { 0.0, 4.0, 0.0 }); registerCallback<1164>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpStart", { 0.0, 31.0, 0.0 }); registerCallback<1165>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpSlot", { 0.0, 11.0, 0.0 }); registerCallback<1166>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLaunch", { 0.0, 3.0, 0.0 }); registerCallback<1167>(p); p.setDefaultValue(3.0); data.add(std::move(p)); }
		{ parameter::data p("ArpSlideTime", { 0.01, 1.0, 0.0 }); registerCallback<1168>(p); p.setDefaultValue(0.12); data.add(std::move(p)); }
		{ parameter::data p("ArpStrum", { -1.0, 1.0, 0.0 }); registerCallback<1169>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpRepeatFade", { -1.0, 1.0, 0.0 }); registerCallback<1170>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpScale", { 0.0, 12.0, 0.0 }); registerCallback<1171>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpRoot", { 0.0, 11.0, 0.0 }); registerCallback<1172>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpVary", { 0.0, 1.0, 0.0 }); registerCallback<1173>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpChord", { 0.0, 15.0, 0.0 }); registerCallback<1174>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpChordInv", { 0.0, 3.0, 0.0 }); registerCallback<1175>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpHoldAdd", { 0.0, 1.0, 0.0 }); registerCallback<1176>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpHoldOff", { 0.0, 1.0, 0.0 }); registerCallback<1177>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpWrap", { 0.0, 3.0, 0.0 }); registerCallback<1178>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpBright", { 0.0, 1.0, 0.0 }); registerCallback<1179>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLenVol", { 0.0, 32.0, 0.0 }); registerCallback<1180>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLenDur", { 0.0, 32.0, 0.0 }); registerCallback<1181>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLenPitch", { 0.0, 32.0, 0.0 }); registerCallback<1182>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLenRep", { 0.0, 32.0, 0.0 }); registerCallback<1183>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLenChance", { 0.0, 32.0, 0.0 }); registerCallback<1184>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLenPan", { 0.0, 32.0, 0.0 }); registerCallback<1185>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLenBright", { 0.0, 32.0, 0.0 }); registerCallback<1186>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpLenDelay", { 0.0, 32.0, 0.0 }); registerCallback<1187>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes17", { 0.0, 16777215.0, 0.0 }); registerCallback<1188>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes18", { 0.0, 16777215.0, 0.0 }); registerCallback<1189>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes19", { 0.0, 16777215.0, 0.0 }); registerCallback<1190>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes20", { 0.0, 16777215.0, 0.0 }); registerCallback<1191>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes21", { 0.0, 16777215.0, 0.0 }); registerCallback<1192>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes22", { 0.0, 16777215.0, 0.0 }); registerCallback<1193>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes23", { 0.0, 16777215.0, 0.0 }); registerCallback<1194>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes24", { 0.0, 16777215.0, 0.0 }); registerCallback<1195>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes25", { 0.0, 16777215.0, 0.0 }); registerCallback<1196>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes26", { 0.0, 16777215.0, 0.0 }); registerCallback<1197>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes27", { 0.0, 16777215.0, 0.0 }); registerCallback<1198>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes28", { 0.0, 16777215.0, 0.0 }); registerCallback<1199>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes29", { 0.0, 16777215.0, 0.0 }); registerCallback<1200>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes30", { 0.0, 16777215.0, 0.0 }); registerCallback<1201>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes31", { 0.0, 16777215.0, 0.0 }); registerCallback<1202>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepNotes32", { 0.0, 16777215.0, 0.0 }); registerCallback<1203>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape17", { 0.0, 8388607.0, 0.0 }); registerCallback<1204>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape18", { 0.0, 8388607.0, 0.0 }); registerCallback<1205>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape19", { 0.0, 8388607.0, 0.0 }); registerCallback<1206>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape20", { 0.0, 8388607.0, 0.0 }); registerCallback<1207>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape21", { 0.0, 8388607.0, 0.0 }); registerCallback<1208>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape22", { 0.0, 8388607.0, 0.0 }); registerCallback<1209>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape23", { 0.0, 8388607.0, 0.0 }); registerCallback<1210>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape24", { 0.0, 8388607.0, 0.0 }); registerCallback<1211>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape25", { 0.0, 8388607.0, 0.0 }); registerCallback<1212>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape26", { 0.0, 8388607.0, 0.0 }); registerCallback<1213>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape27", { 0.0, 8388607.0, 0.0 }); registerCallback<1214>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape28", { 0.0, 8388607.0, 0.0 }); registerCallback<1215>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape29", { 0.0, 8388607.0, 0.0 }); registerCallback<1216>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape30", { 0.0, 8388607.0, 0.0 }); registerCallback<1217>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape31", { 0.0, 8388607.0, 0.0 }); registerCallback<1218>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepShape32", { 0.0, 8388607.0, 0.0 }); registerCallback<1219>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra17", { 0.0, 16777215.0, 0.0 }); registerCallback<1220>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra18", { 0.0, 16777215.0, 0.0 }); registerCallback<1221>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra19", { 0.0, 16777215.0, 0.0 }); registerCallback<1222>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra20", { 0.0, 16777215.0, 0.0 }); registerCallback<1223>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra21", { 0.0, 16777215.0, 0.0 }); registerCallback<1224>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra22", { 0.0, 16777215.0, 0.0 }); registerCallback<1225>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra23", { 0.0, 16777215.0, 0.0 }); registerCallback<1226>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra24", { 0.0, 16777215.0, 0.0 }); registerCallback<1227>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra25", { 0.0, 16777215.0, 0.0 }); registerCallback<1228>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra26", { 0.0, 16777215.0, 0.0 }); registerCallback<1229>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra27", { 0.0, 16777215.0, 0.0 }); registerCallback<1230>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra28", { 0.0, 16777215.0, 0.0 }); registerCallback<1231>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra29", { 0.0, 16777215.0, 0.0 }); registerCallback<1232>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra30", { 0.0, 16777215.0, 0.0 }); registerCallback<1233>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra31", { 0.0, 16777215.0, 0.0 }); registerCallback<1234>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStepExtra32", { 0.0, 16777215.0, 0.0 }); registerCallback<1235>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpSwing", { 0.0, 1.0, 0.0 }); registerCallback<1236>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLength", { 0.05, 2.0, 0.0 }); registerCallback<1237>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpChance", { 0.0, 1.0, 0.0 }); registerCallback<1238>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpHuman", { 0.0, 1.0, 0.0 }); registerCallback<1239>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpKeyVel", { 0.0, 1.0, 0.0 }); registerCallback<1240>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpShift", { -24.0, 24.0, 0.0 }); registerCallback<1241>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpShiftTimes", { 1.0, 8.0, 0.0 }); registerCallback<1242>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpOffset", { 0.0, 15.0, 0.0 }); registerCallback<1243>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpRepeats", { 0.0, 16.0, 0.0 }); registerCallback<1244>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpTrigger", { 0.0, 2.0, 0.0 }); registerCallback<1245>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpPlayDir", { 0.0, 4.0, 0.0 }); registerCallback<1246>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStart", { 0.0, 31.0, 0.0 }); registerCallback<1247>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpSlot", { 0.0, 11.0, 0.0 }); registerCallback<1248>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLaunch", { 0.0, 3.0, 0.0 }); registerCallback<1249>(p); p.setDefaultValue(3.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpSlideTime", { 0.01, 1.0, 0.0 }); registerCallback<1250>(p); p.setDefaultValue(0.12); data.add(std::move(p)); }
		{ parameter::data p("SynBArpStrum", { -1.0, 1.0, 0.0 }); registerCallback<1251>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpRepeatFade", { -1.0, 1.0, 0.0 }); registerCallback<1252>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpScale", { 0.0, 12.0, 0.0 }); registerCallback<1253>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpRoot", { 0.0, 11.0, 0.0 }); registerCallback<1254>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpVary", { 0.0, 1.0, 0.0 }); registerCallback<1255>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpChord", { 0.0, 15.0, 0.0 }); registerCallback<1256>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpChordInv", { 0.0, 3.0, 0.0 }); registerCallback<1257>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpHoldAdd", { 0.0, 1.0, 0.0 }); registerCallback<1258>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpHoldOff", { 0.0, 1.0, 0.0 }); registerCallback<1259>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpWrap", { 0.0, 3.0, 0.0 }); registerCallback<1260>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpBright", { 0.0, 1.0, 0.0 }); registerCallback<1261>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLenVol", { 0.0, 32.0, 0.0 }); registerCallback<1262>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLenDur", { 0.0, 32.0, 0.0 }); registerCallback<1263>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLenPitch", { 0.0, 32.0, 0.0 }); registerCallback<1264>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLenRep", { 0.0, 32.0, 0.0 }); registerCallback<1265>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLenChance", { 0.0, 32.0, 0.0 }); registerCallback<1266>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLenPan", { 0.0, 32.0, 0.0 }); registerCallback<1267>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLenBright", { 0.0, 32.0, 0.0 }); registerCallback<1268>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBArpLenDelay", { 0.0, 32.0, 0.0 }); registerCallback<1269>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes17", { 0.0, 16777215.0, 0.0 }); registerCallback<1270>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes18", { 0.0, 16777215.0, 0.0 }); registerCallback<1271>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes19", { 0.0, 16777215.0, 0.0 }); registerCallback<1272>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes20", { 0.0, 16777215.0, 0.0 }); registerCallback<1273>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes21", { 0.0, 16777215.0, 0.0 }); registerCallback<1274>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes22", { 0.0, 16777215.0, 0.0 }); registerCallback<1275>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes23", { 0.0, 16777215.0, 0.0 }); registerCallback<1276>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes24", { 0.0, 16777215.0, 0.0 }); registerCallback<1277>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes25", { 0.0, 16777215.0, 0.0 }); registerCallback<1278>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes26", { 0.0, 16777215.0, 0.0 }); registerCallback<1279>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes27", { 0.0, 16777215.0, 0.0 }); registerCallback<1280>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes28", { 0.0, 16777215.0, 0.0 }); registerCallback<1281>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes29", { 0.0, 16777215.0, 0.0 }); registerCallback<1282>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes30", { 0.0, 16777215.0, 0.0 }); registerCallback<1283>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes31", { 0.0, 16777215.0, 0.0 }); registerCallback<1284>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepNotes32", { 0.0, 16777215.0, 0.0 }); registerCallback<1285>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape17", { 0.0, 8388607.0, 0.0 }); registerCallback<1286>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape18", { 0.0, 8388607.0, 0.0 }); registerCallback<1287>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape19", { 0.0, 8388607.0, 0.0 }); registerCallback<1288>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape20", { 0.0, 8388607.0, 0.0 }); registerCallback<1289>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape21", { 0.0, 8388607.0, 0.0 }); registerCallback<1290>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape22", { 0.0, 8388607.0, 0.0 }); registerCallback<1291>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape23", { 0.0, 8388607.0, 0.0 }); registerCallback<1292>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape24", { 0.0, 8388607.0, 0.0 }); registerCallback<1293>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape25", { 0.0, 8388607.0, 0.0 }); registerCallback<1294>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape26", { 0.0, 8388607.0, 0.0 }); registerCallback<1295>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape27", { 0.0, 8388607.0, 0.0 }); registerCallback<1296>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape28", { 0.0, 8388607.0, 0.0 }); registerCallback<1297>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape29", { 0.0, 8388607.0, 0.0 }); registerCallback<1298>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape30", { 0.0, 8388607.0, 0.0 }); registerCallback<1299>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape31", { 0.0, 8388607.0, 0.0 }); registerCallback<1300>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepShape32", { 0.0, 8388607.0, 0.0 }); registerCallback<1301>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra17", { 0.0, 16777215.0, 0.0 }); registerCallback<1302>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra18", { 0.0, 16777215.0, 0.0 }); registerCallback<1303>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra19", { 0.0, 16777215.0, 0.0 }); registerCallback<1304>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra20", { 0.0, 16777215.0, 0.0 }); registerCallback<1305>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra21", { 0.0, 16777215.0, 0.0 }); registerCallback<1306>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra22", { 0.0, 16777215.0, 0.0 }); registerCallback<1307>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra23", { 0.0, 16777215.0, 0.0 }); registerCallback<1308>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra24", { 0.0, 16777215.0, 0.0 }); registerCallback<1309>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra25", { 0.0, 16777215.0, 0.0 }); registerCallback<1310>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra26", { 0.0, 16777215.0, 0.0 }); registerCallback<1311>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra27", { 0.0, 16777215.0, 0.0 }); registerCallback<1312>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra28", { 0.0, 16777215.0, 0.0 }); registerCallback<1313>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra29", { 0.0, 16777215.0, 0.0 }); registerCallback<1314>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra30", { 0.0, 16777215.0, 0.0 }); registerCallback<1315>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra31", { 0.0, 16777215.0, 0.0 }); registerCallback<1316>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStepExtra32", { 0.0, 16777215.0, 0.0 }); registerCallback<1317>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpSwing", { 0.0, 1.0, 0.0 }); registerCallback<1318>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLength", { 0.05, 2.0, 0.0 }); registerCallback<1319>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpChance", { 0.0, 1.0, 0.0 }); registerCallback<1320>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpHuman", { 0.0, 1.0, 0.0 }); registerCallback<1321>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpKeyVel", { 0.0, 1.0, 0.0 }); registerCallback<1322>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpShift", { -24.0, 24.0, 0.0 }); registerCallback<1323>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpShiftTimes", { 1.0, 8.0, 0.0 }); registerCallback<1324>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpOffset", { 0.0, 15.0, 0.0 }); registerCallback<1325>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpRepeats", { 0.0, 16.0, 0.0 }); registerCallback<1326>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpTrigger", { 0.0, 2.0, 0.0 }); registerCallback<1327>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpPlayDir", { 0.0, 4.0, 0.0 }); registerCallback<1328>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStart", { 0.0, 31.0, 0.0 }); registerCallback<1329>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpSlot", { 0.0, 11.0, 0.0 }); registerCallback<1330>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLaunch", { 0.0, 3.0, 0.0 }); registerCallback<1331>(p); p.setDefaultValue(3.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpSlideTime", { 0.01, 1.0, 0.0 }); registerCallback<1332>(p); p.setDefaultValue(0.12); data.add(std::move(p)); }
		{ parameter::data p("SynCArpStrum", { -1.0, 1.0, 0.0 }); registerCallback<1333>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpRepeatFade", { -1.0, 1.0, 0.0 }); registerCallback<1334>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpScale", { 0.0, 12.0, 0.0 }); registerCallback<1335>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpRoot", { 0.0, 11.0, 0.0 }); registerCallback<1336>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpVary", { 0.0, 1.0, 0.0 }); registerCallback<1337>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpChord", { 0.0, 15.0, 0.0 }); registerCallback<1338>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpChordInv", { 0.0, 3.0, 0.0 }); registerCallback<1339>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpHoldAdd", { 0.0, 1.0, 0.0 }); registerCallback<1340>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpHoldOff", { 0.0, 1.0, 0.0 }); registerCallback<1341>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpWrap", { 0.0, 3.0, 0.0 }); registerCallback<1342>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpBright", { 0.0, 1.0, 0.0 }); registerCallback<1343>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLenVol", { 0.0, 32.0, 0.0 }); registerCallback<1344>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLenDur", { 0.0, 32.0, 0.0 }); registerCallback<1345>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLenPitch", { 0.0, 32.0, 0.0 }); registerCallback<1346>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLenRep", { 0.0, 32.0, 0.0 }); registerCallback<1347>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLenChance", { 0.0, 32.0, 0.0 }); registerCallback<1348>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLenPan", { 0.0, 32.0, 0.0 }); registerCallback<1349>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLenBright", { 0.0, 32.0, 0.0 }); registerCallback<1350>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCArpLenDelay", { 0.0, 32.0, 0.0 }); registerCallback<1351>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes17", { 0.0, 16777215.0, 0.0 }); registerCallback<1352>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes18", { 0.0, 16777215.0, 0.0 }); registerCallback<1353>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes19", { 0.0, 16777215.0, 0.0 }); registerCallback<1354>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes20", { 0.0, 16777215.0, 0.0 }); registerCallback<1355>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes21", { 0.0, 16777215.0, 0.0 }); registerCallback<1356>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes22", { 0.0, 16777215.0, 0.0 }); registerCallback<1357>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes23", { 0.0, 16777215.0, 0.0 }); registerCallback<1358>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes24", { 0.0, 16777215.0, 0.0 }); registerCallback<1359>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes25", { 0.0, 16777215.0, 0.0 }); registerCallback<1360>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes26", { 0.0, 16777215.0, 0.0 }); registerCallback<1361>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes27", { 0.0, 16777215.0, 0.0 }); registerCallback<1362>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes28", { 0.0, 16777215.0, 0.0 }); registerCallback<1363>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes29", { 0.0, 16777215.0, 0.0 }); registerCallback<1364>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes30", { 0.0, 16777215.0, 0.0 }); registerCallback<1365>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes31", { 0.0, 16777215.0, 0.0 }); registerCallback<1366>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepNotes32", { 0.0, 16777215.0, 0.0 }); registerCallback<1367>(p); p.setDefaultValue(81920.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape17", { 0.0, 8388607.0, 0.0 }); registerCallback<1368>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape18", { 0.0, 8388607.0, 0.0 }); registerCallback<1369>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape19", { 0.0, 8388607.0, 0.0 }); registerCallback<1370>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape20", { 0.0, 8388607.0, 0.0 }); registerCallback<1371>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape21", { 0.0, 8388607.0, 0.0 }); registerCallback<1372>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape22", { 0.0, 8388607.0, 0.0 }); registerCallback<1373>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape23", { 0.0, 8388607.0, 0.0 }); registerCallback<1374>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape24", { 0.0, 8388607.0, 0.0 }); registerCallback<1375>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape25", { 0.0, 8388607.0, 0.0 }); registerCallback<1376>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape26", { 0.0, 8388607.0, 0.0 }); registerCallback<1377>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape27", { 0.0, 8388607.0, 0.0 }); registerCallback<1378>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape28", { 0.0, 8388607.0, 0.0 }); registerCallback<1379>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape29", { 0.0, 8388607.0, 0.0 }); registerCallback<1380>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape30", { 0.0, 8388607.0, 0.0 }); registerCallback<1381>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape31", { 0.0, 8388607.0, 0.0 }); registerCallback<1382>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepShape32", { 0.0, 8388607.0, 0.0 }); registerCallback<1383>(p); p.setDefaultValue(6578192.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra17", { 0.0, 16777215.0, 0.0 }); registerCallback<1384>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra18", { 0.0, 16777215.0, 0.0 }); registerCallback<1385>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra19", { 0.0, 16777215.0, 0.0 }); registerCallback<1386>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra20", { 0.0, 16777215.0, 0.0 }); registerCallback<1387>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra21", { 0.0, 16777215.0, 0.0 }); registerCallback<1388>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra22", { 0.0, 16777215.0, 0.0 }); registerCallback<1389>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra23", { 0.0, 16777215.0, 0.0 }); registerCallback<1390>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra24", { 0.0, 16777215.0, 0.0 }); registerCallback<1391>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra25", { 0.0, 16777215.0, 0.0 }); registerCallback<1392>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra26", { 0.0, 16777215.0, 0.0 }); registerCallback<1393>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra27", { 0.0, 16777215.0, 0.0 }); registerCallback<1394>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra28", { 0.0, 16777215.0, 0.0 }); registerCallback<1395>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra29", { 0.0, 16777215.0, 0.0 }); registerCallback<1396>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra30", { 0.0, 16777215.0, 0.0 }); registerCallback<1397>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra31", { 0.0, 16777215.0, 0.0 }); registerCallback<1398>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStepExtra32", { 0.0, 16777215.0, 0.0 }); registerCallback<1399>(p); p.setDefaultValue(100.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpSwing", { 0.0, 1.0, 0.0 }); registerCallback<1400>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLength", { 0.05, 2.0, 0.0 }); registerCallback<1401>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpChance", { 0.0, 1.0, 0.0 }); registerCallback<1402>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpHuman", { 0.0, 1.0, 0.0 }); registerCallback<1403>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpKeyVel", { 0.0, 1.0, 0.0 }); registerCallback<1404>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpShift", { -24.0, 24.0, 0.0 }); registerCallback<1405>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpShiftTimes", { 1.0, 8.0, 0.0 }); registerCallback<1406>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpOffset", { 0.0, 15.0, 0.0 }); registerCallback<1407>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpRepeats", { 0.0, 16.0, 0.0 }); registerCallback<1408>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpTrigger", { 0.0, 2.0, 0.0 }); registerCallback<1409>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpPlayDir", { 0.0, 4.0, 0.0 }); registerCallback<1410>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStart", { 0.0, 31.0, 0.0 }); registerCallback<1411>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpSlot", { 0.0, 11.0, 0.0 }); registerCallback<1412>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLaunch", { 0.0, 3.0, 0.0 }); registerCallback<1413>(p); p.setDefaultValue(3.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpSlideTime", { 0.01, 1.0, 0.0 }); registerCallback<1414>(p); p.setDefaultValue(0.12); data.add(std::move(p)); }
		{ parameter::data p("SynDArpStrum", { -1.0, 1.0, 0.0 }); registerCallback<1415>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpRepeatFade", { -1.0, 1.0, 0.0 }); registerCallback<1416>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpScale", { 0.0, 12.0, 0.0 }); registerCallback<1417>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpRoot", { 0.0, 11.0, 0.0 }); registerCallback<1418>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpVary", { 0.0, 1.0, 0.0 }); registerCallback<1419>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpChord", { 0.0, 15.0, 0.0 }); registerCallback<1420>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpChordInv", { 0.0, 3.0, 0.0 }); registerCallback<1421>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpHoldAdd", { 0.0, 1.0, 0.0 }); registerCallback<1422>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpHoldOff", { 0.0, 1.0, 0.0 }); registerCallback<1423>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpWrap", { 0.0, 3.0, 0.0 }); registerCallback<1424>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpBright", { 0.0, 1.0, 0.0 }); registerCallback<1425>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLenVol", { 0.0, 32.0, 0.0 }); registerCallback<1426>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLenDur", { 0.0, 32.0, 0.0 }); registerCallback<1427>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLenPitch", { 0.0, 32.0, 0.0 }); registerCallback<1428>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLenRep", { 0.0, 32.0, 0.0 }); registerCallback<1429>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLenChance", { 0.0, 32.0, 0.0 }); registerCallback<1430>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLenPan", { 0.0, 32.0, 0.0 }); registerCallback<1431>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLenBright", { 0.0, 32.0, 0.0 }); registerCallback<1432>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDArpLenDelay", { 0.0, 32.0, 0.0 }); registerCallback<1433>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("ArpGroup", { 0.0, 1.0, 0.0 }); registerCallback<1434>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterMonoOn", { 0.0, 1.0, 1.0 }); registerCallback<1435>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("MasterBassMonoHz", { 0.0, 300.0, 0.0 }); registerCallback<1436>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynthVoiceTolerance", { 0.0, 1.0, 0.0 }); registerCallback<1437>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemper", { 0.0, 7.0, 0.0 }); registerCallback<1438>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperKey", { 0.0, 11.0, 0.0 }); registerCallback<1439>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents0", { -100.0, 100.0, 0.0 }); registerCallback<1440>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents1", { -100.0, 100.0, 0.0 }); registerCallback<1441>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents2", { -100.0, 100.0, 0.0 }); registerCallback<1442>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents3", { -100.0, 100.0, 0.0 }); registerCallback<1443>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents4", { -100.0, 100.0, 0.0 }); registerCallback<1444>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents5", { -100.0, 100.0, 0.0 }); registerCallback<1445>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents6", { -100.0, 100.0, 0.0 }); registerCallback<1446>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents7", { -100.0, 100.0, 0.0 }); registerCallback<1447>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents8", { -100.0, 100.0, 0.0 }); registerCallback<1448>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents9", { -100.0, 100.0, 0.0 }); registerCallback<1449>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents10", { -100.0, 100.0, 0.0 }); registerCallback<1450>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoTemperCents11", { -100.0, 100.0, 0.0 }); registerCallback<1451>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoLid", { 0.0, 1.0, 0.0 }); registerCallback<1452>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("PianoMicPos", { 0.0, 2.0, 0.0 }); registerCallback<1453>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoAge", { 0.0, 1.0, 0.0 }); registerCallback<1454>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteKey", { 21.0, 108.0, 0.0 }); registerCallback<1455>(p); p.setDefaultValue(60.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb21", { -12.0, 12.0, 0.0 }); registerCallback<1456>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb22", { -12.0, 12.0, 0.0 }); registerCallback<1457>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb23", { -12.0, 12.0, 0.0 }); registerCallback<1458>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb24", { -12.0, 12.0, 0.0 }); registerCallback<1459>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb25", { -12.0, 12.0, 0.0 }); registerCallback<1460>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb26", { -12.0, 12.0, 0.0 }); registerCallback<1461>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb27", { -12.0, 12.0, 0.0 }); registerCallback<1462>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb28", { -12.0, 12.0, 0.0 }); registerCallback<1463>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb29", { -12.0, 12.0, 0.0 }); registerCallback<1464>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb30", { -12.0, 12.0, 0.0 }); registerCallback<1465>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb31", { -12.0, 12.0, 0.0 }); registerCallback<1466>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb32", { -12.0, 12.0, 0.0 }); registerCallback<1467>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb33", { -12.0, 12.0, 0.0 }); registerCallback<1468>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb34", { -12.0, 12.0, 0.0 }); registerCallback<1469>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb35", { -12.0, 12.0, 0.0 }); registerCallback<1470>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb36", { -12.0, 12.0, 0.0 }); registerCallback<1471>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb37", { -12.0, 12.0, 0.0 }); registerCallback<1472>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb38", { -12.0, 12.0, 0.0 }); registerCallback<1473>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb39", { -12.0, 12.0, 0.0 }); registerCallback<1474>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb40", { -12.0, 12.0, 0.0 }); registerCallback<1475>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb41", { -12.0, 12.0, 0.0 }); registerCallback<1476>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb42", { -12.0, 12.0, 0.0 }); registerCallback<1477>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb43", { -12.0, 12.0, 0.0 }); registerCallback<1478>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb44", { -12.0, 12.0, 0.0 }); registerCallback<1479>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb45", { -12.0, 12.0, 0.0 }); registerCallback<1480>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb46", { -12.0, 12.0, 0.0 }); registerCallback<1481>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb47", { -12.0, 12.0, 0.0 }); registerCallback<1482>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb48", { -12.0, 12.0, 0.0 }); registerCallback<1483>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb49", { -12.0, 12.0, 0.0 }); registerCallback<1484>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb50", { -12.0, 12.0, 0.0 }); registerCallback<1485>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb51", { -12.0, 12.0, 0.0 }); registerCallback<1486>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb52", { -12.0, 12.0, 0.0 }); registerCallback<1487>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb53", { -12.0, 12.0, 0.0 }); registerCallback<1488>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb54", { -12.0, 12.0, 0.0 }); registerCallback<1489>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb55", { -12.0, 12.0, 0.0 }); registerCallback<1490>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb56", { -12.0, 12.0, 0.0 }); registerCallback<1491>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb57", { -12.0, 12.0, 0.0 }); registerCallback<1492>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb58", { -12.0, 12.0, 0.0 }); registerCallback<1493>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb59", { -12.0, 12.0, 0.0 }); registerCallback<1494>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb60", { -12.0, 12.0, 0.0 }); registerCallback<1495>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb61", { -12.0, 12.0, 0.0 }); registerCallback<1496>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb62", { -12.0, 12.0, 0.0 }); registerCallback<1497>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb63", { -12.0, 12.0, 0.0 }); registerCallback<1498>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb64", { -12.0, 12.0, 0.0 }); registerCallback<1499>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb65", { -12.0, 12.0, 0.0 }); registerCallback<1500>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb66", { -12.0, 12.0, 0.0 }); registerCallback<1501>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb67", { -12.0, 12.0, 0.0 }); registerCallback<1502>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb68", { -12.0, 12.0, 0.0 }); registerCallback<1503>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb69", { -12.0, 12.0, 0.0 }); registerCallback<1504>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb70", { -12.0, 12.0, 0.0 }); registerCallback<1505>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb71", { -12.0, 12.0, 0.0 }); registerCallback<1506>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb72", { -12.0, 12.0, 0.0 }); registerCallback<1507>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb73", { -12.0, 12.0, 0.0 }); registerCallback<1508>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb74", { -12.0, 12.0, 0.0 }); registerCallback<1509>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb75", { -12.0, 12.0, 0.0 }); registerCallback<1510>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb76", { -12.0, 12.0, 0.0 }); registerCallback<1511>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb77", { -12.0, 12.0, 0.0 }); registerCallback<1512>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb78", { -12.0, 12.0, 0.0 }); registerCallback<1513>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb79", { -12.0, 12.0, 0.0 }); registerCallback<1514>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb80", { -12.0, 12.0, 0.0 }); registerCallback<1515>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb81", { -12.0, 12.0, 0.0 }); registerCallback<1516>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb82", { -12.0, 12.0, 0.0 }); registerCallback<1517>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb83", { -12.0, 12.0, 0.0 }); registerCallback<1518>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb84", { -12.0, 12.0, 0.0 }); registerCallback<1519>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb85", { -12.0, 12.0, 0.0 }); registerCallback<1520>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb86", { -12.0, 12.0, 0.0 }); registerCallback<1521>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb87", { -12.0, 12.0, 0.0 }); registerCallback<1522>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb88", { -12.0, 12.0, 0.0 }); registerCallback<1523>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb89", { -12.0, 12.0, 0.0 }); registerCallback<1524>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb90", { -12.0, 12.0, 0.0 }); registerCallback<1525>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb91", { -12.0, 12.0, 0.0 }); registerCallback<1526>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb92", { -12.0, 12.0, 0.0 }); registerCallback<1527>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb93", { -12.0, 12.0, 0.0 }); registerCallback<1528>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb94", { -12.0, 12.0, 0.0 }); registerCallback<1529>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb95", { -12.0, 12.0, 0.0 }); registerCallback<1530>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb96", { -12.0, 12.0, 0.0 }); registerCallback<1531>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb97", { -12.0, 12.0, 0.0 }); registerCallback<1532>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb98", { -12.0, 12.0, 0.0 }); registerCallback<1533>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb99", { -12.0, 12.0, 0.0 }); registerCallback<1534>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb100", { -12.0, 12.0, 0.0 }); registerCallback<1535>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb101", { -12.0, 12.0, 0.0 }); registerCallback<1536>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb102", { -12.0, 12.0, 0.0 }); registerCallback<1537>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb103", { -12.0, 12.0, 0.0 }); registerCallback<1538>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb104", { -12.0, 12.0, 0.0 }); registerCallback<1539>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb105", { -12.0, 12.0, 0.0 }); registerCallback<1540>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb106", { -12.0, 12.0, 0.0 }); registerCallback<1541>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb107", { -12.0, 12.0, 0.0 }); registerCallback<1542>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteDb108", { -12.0, 12.0, 0.0 }); registerCallback<1543>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents21", { -50.0, 50.0, 0.0 }); registerCallback<1544>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents22", { -50.0, 50.0, 0.0 }); registerCallback<1545>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents23", { -50.0, 50.0, 0.0 }); registerCallback<1546>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents24", { -50.0, 50.0, 0.0 }); registerCallback<1547>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents25", { -50.0, 50.0, 0.0 }); registerCallback<1548>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents26", { -50.0, 50.0, 0.0 }); registerCallback<1549>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents27", { -50.0, 50.0, 0.0 }); registerCallback<1550>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents28", { -50.0, 50.0, 0.0 }); registerCallback<1551>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents29", { -50.0, 50.0, 0.0 }); registerCallback<1552>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents30", { -50.0, 50.0, 0.0 }); registerCallback<1553>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents31", { -50.0, 50.0, 0.0 }); registerCallback<1554>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents32", { -50.0, 50.0, 0.0 }); registerCallback<1555>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents33", { -50.0, 50.0, 0.0 }); registerCallback<1556>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents34", { -50.0, 50.0, 0.0 }); registerCallback<1557>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents35", { -50.0, 50.0, 0.0 }); registerCallback<1558>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents36", { -50.0, 50.0, 0.0 }); registerCallback<1559>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents37", { -50.0, 50.0, 0.0 }); registerCallback<1560>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents38", { -50.0, 50.0, 0.0 }); registerCallback<1561>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents39", { -50.0, 50.0, 0.0 }); registerCallback<1562>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents40", { -50.0, 50.0, 0.0 }); registerCallback<1563>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents41", { -50.0, 50.0, 0.0 }); registerCallback<1564>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents42", { -50.0, 50.0, 0.0 }); registerCallback<1565>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents43", { -50.0, 50.0, 0.0 }); registerCallback<1566>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents44", { -50.0, 50.0, 0.0 }); registerCallback<1567>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents45", { -50.0, 50.0, 0.0 }); registerCallback<1568>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents46", { -50.0, 50.0, 0.0 }); registerCallback<1569>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents47", { -50.0, 50.0, 0.0 }); registerCallback<1570>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents48", { -50.0, 50.0, 0.0 }); registerCallback<1571>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents49", { -50.0, 50.0, 0.0 }); registerCallback<1572>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents50", { -50.0, 50.0, 0.0 }); registerCallback<1573>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents51", { -50.0, 50.0, 0.0 }); registerCallback<1574>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents52", { -50.0, 50.0, 0.0 }); registerCallback<1575>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents53", { -50.0, 50.0, 0.0 }); registerCallback<1576>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents54", { -50.0, 50.0, 0.0 }); registerCallback<1577>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents55", { -50.0, 50.0, 0.0 }); registerCallback<1578>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents56", { -50.0, 50.0, 0.0 }); registerCallback<1579>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents57", { -50.0, 50.0, 0.0 }); registerCallback<1580>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents58", { -50.0, 50.0, 0.0 }); registerCallback<1581>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents59", { -50.0, 50.0, 0.0 }); registerCallback<1582>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents60", { -50.0, 50.0, 0.0 }); registerCallback<1583>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents61", { -50.0, 50.0, 0.0 }); registerCallback<1584>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents62", { -50.0, 50.0, 0.0 }); registerCallback<1585>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents63", { -50.0, 50.0, 0.0 }); registerCallback<1586>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents64", { -50.0, 50.0, 0.0 }); registerCallback<1587>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents65", { -50.0, 50.0, 0.0 }); registerCallback<1588>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents66", { -50.0, 50.0, 0.0 }); registerCallback<1589>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents67", { -50.0, 50.0, 0.0 }); registerCallback<1590>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents68", { -50.0, 50.0, 0.0 }); registerCallback<1591>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents69", { -50.0, 50.0, 0.0 }); registerCallback<1592>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents70", { -50.0, 50.0, 0.0 }); registerCallback<1593>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents71", { -50.0, 50.0, 0.0 }); registerCallback<1594>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents72", { -50.0, 50.0, 0.0 }); registerCallback<1595>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents73", { -50.0, 50.0, 0.0 }); registerCallback<1596>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents74", { -50.0, 50.0, 0.0 }); registerCallback<1597>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents75", { -50.0, 50.0, 0.0 }); registerCallback<1598>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents76", { -50.0, 50.0, 0.0 }); registerCallback<1599>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents77", { -50.0, 50.0, 0.0 }); registerCallback<1600>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents78", { -50.0, 50.0, 0.0 }); registerCallback<1601>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents79", { -50.0, 50.0, 0.0 }); registerCallback<1602>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents80", { -50.0, 50.0, 0.0 }); registerCallback<1603>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents81", { -50.0, 50.0, 0.0 }); registerCallback<1604>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents82", { -50.0, 50.0, 0.0 }); registerCallback<1605>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents83", { -50.0, 50.0, 0.0 }); registerCallback<1606>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents84", { -50.0, 50.0, 0.0 }); registerCallback<1607>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents85", { -50.0, 50.0, 0.0 }); registerCallback<1608>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents86", { -50.0, 50.0, 0.0 }); registerCallback<1609>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents87", { -50.0, 50.0, 0.0 }); registerCallback<1610>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents88", { -50.0, 50.0, 0.0 }); registerCallback<1611>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents89", { -50.0, 50.0, 0.0 }); registerCallback<1612>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents90", { -50.0, 50.0, 0.0 }); registerCallback<1613>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents91", { -50.0, 50.0, 0.0 }); registerCallback<1614>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents92", { -50.0, 50.0, 0.0 }); registerCallback<1615>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents93", { -50.0, 50.0, 0.0 }); registerCallback<1616>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents94", { -50.0, 50.0, 0.0 }); registerCallback<1617>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents95", { -50.0, 50.0, 0.0 }); registerCallback<1618>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents96", { -50.0, 50.0, 0.0 }); registerCallback<1619>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents97", { -50.0, 50.0, 0.0 }); registerCallback<1620>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents98", { -50.0, 50.0, 0.0 }); registerCallback<1621>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents99", { -50.0, 50.0, 0.0 }); registerCallback<1622>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents100", { -50.0, 50.0, 0.0 }); registerCallback<1623>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents101", { -50.0, 50.0, 0.0 }); registerCallback<1624>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents102", { -50.0, 50.0, 0.0 }); registerCallback<1625>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents103", { -50.0, 50.0, 0.0 }); registerCallback<1626>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents104", { -50.0, 50.0, 0.0 }); registerCallback<1627>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents105", { -50.0, 50.0, 0.0 }); registerCallback<1628>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents106", { -50.0, 50.0, 0.0 }); registerCallback<1629>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents107", { -50.0, 50.0, 0.0 }); registerCallback<1630>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteCents108", { -50.0, 50.0, 0.0 }); registerCallback<1631>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard21", { -1.0, 1.0, 0.0 }); registerCallback<1632>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard22", { -1.0, 1.0, 0.0 }); registerCallback<1633>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard23", { -1.0, 1.0, 0.0 }); registerCallback<1634>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard24", { -1.0, 1.0, 0.0 }); registerCallback<1635>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard25", { -1.0, 1.0, 0.0 }); registerCallback<1636>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard26", { -1.0, 1.0, 0.0 }); registerCallback<1637>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard27", { -1.0, 1.0, 0.0 }); registerCallback<1638>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard28", { -1.0, 1.0, 0.0 }); registerCallback<1639>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard29", { -1.0, 1.0, 0.0 }); registerCallback<1640>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard30", { -1.0, 1.0, 0.0 }); registerCallback<1641>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard31", { -1.0, 1.0, 0.0 }); registerCallback<1642>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard32", { -1.0, 1.0, 0.0 }); registerCallback<1643>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard33", { -1.0, 1.0, 0.0 }); registerCallback<1644>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard34", { -1.0, 1.0, 0.0 }); registerCallback<1645>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard35", { -1.0, 1.0, 0.0 }); registerCallback<1646>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard36", { -1.0, 1.0, 0.0 }); registerCallback<1647>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard37", { -1.0, 1.0, 0.0 }); registerCallback<1648>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard38", { -1.0, 1.0, 0.0 }); registerCallback<1649>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard39", { -1.0, 1.0, 0.0 }); registerCallback<1650>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard40", { -1.0, 1.0, 0.0 }); registerCallback<1651>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard41", { -1.0, 1.0, 0.0 }); registerCallback<1652>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard42", { -1.0, 1.0, 0.0 }); registerCallback<1653>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard43", { -1.0, 1.0, 0.0 }); registerCallback<1654>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard44", { -1.0, 1.0, 0.0 }); registerCallback<1655>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard45", { -1.0, 1.0, 0.0 }); registerCallback<1656>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard46", { -1.0, 1.0, 0.0 }); registerCallback<1657>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard47", { -1.0, 1.0, 0.0 }); registerCallback<1658>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard48", { -1.0, 1.0, 0.0 }); registerCallback<1659>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard49", { -1.0, 1.0, 0.0 }); registerCallback<1660>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard50", { -1.0, 1.0, 0.0 }); registerCallback<1661>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard51", { -1.0, 1.0, 0.0 }); registerCallback<1662>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard52", { -1.0, 1.0, 0.0 }); registerCallback<1663>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard53", { -1.0, 1.0, 0.0 }); registerCallback<1664>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard54", { -1.0, 1.0, 0.0 }); registerCallback<1665>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard55", { -1.0, 1.0, 0.0 }); registerCallback<1666>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard56", { -1.0, 1.0, 0.0 }); registerCallback<1667>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard57", { -1.0, 1.0, 0.0 }); registerCallback<1668>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard58", { -1.0, 1.0, 0.0 }); registerCallback<1669>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard59", { -1.0, 1.0, 0.0 }); registerCallback<1670>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard60", { -1.0, 1.0, 0.0 }); registerCallback<1671>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard61", { -1.0, 1.0, 0.0 }); registerCallback<1672>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard62", { -1.0, 1.0, 0.0 }); registerCallback<1673>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard63", { -1.0, 1.0, 0.0 }); registerCallback<1674>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard64", { -1.0, 1.0, 0.0 }); registerCallback<1675>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard65", { -1.0, 1.0, 0.0 }); registerCallback<1676>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard66", { -1.0, 1.0, 0.0 }); registerCallback<1677>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard67", { -1.0, 1.0, 0.0 }); registerCallback<1678>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard68", { -1.0, 1.0, 0.0 }); registerCallback<1679>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard69", { -1.0, 1.0, 0.0 }); registerCallback<1680>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard70", { -1.0, 1.0, 0.0 }); registerCallback<1681>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard71", { -1.0, 1.0, 0.0 }); registerCallback<1682>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard72", { -1.0, 1.0, 0.0 }); registerCallback<1683>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard73", { -1.0, 1.0, 0.0 }); registerCallback<1684>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard74", { -1.0, 1.0, 0.0 }); registerCallback<1685>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard75", { -1.0, 1.0, 0.0 }); registerCallback<1686>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard76", { -1.0, 1.0, 0.0 }); registerCallback<1687>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard77", { -1.0, 1.0, 0.0 }); registerCallback<1688>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard78", { -1.0, 1.0, 0.0 }); registerCallback<1689>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard79", { -1.0, 1.0, 0.0 }); registerCallback<1690>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard80", { -1.0, 1.0, 0.0 }); registerCallback<1691>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard81", { -1.0, 1.0, 0.0 }); registerCallback<1692>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard82", { -1.0, 1.0, 0.0 }); registerCallback<1693>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard83", { -1.0, 1.0, 0.0 }); registerCallback<1694>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard84", { -1.0, 1.0, 0.0 }); registerCallback<1695>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard85", { -1.0, 1.0, 0.0 }); registerCallback<1696>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard86", { -1.0, 1.0, 0.0 }); registerCallback<1697>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard87", { -1.0, 1.0, 0.0 }); registerCallback<1698>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard88", { -1.0, 1.0, 0.0 }); registerCallback<1699>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard89", { -1.0, 1.0, 0.0 }); registerCallback<1700>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard90", { -1.0, 1.0, 0.0 }); registerCallback<1701>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard91", { -1.0, 1.0, 0.0 }); registerCallback<1702>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard92", { -1.0, 1.0, 0.0 }); registerCallback<1703>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard93", { -1.0, 1.0, 0.0 }); registerCallback<1704>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard94", { -1.0, 1.0, 0.0 }); registerCallback<1705>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard95", { -1.0, 1.0, 0.0 }); registerCallback<1706>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard96", { -1.0, 1.0, 0.0 }); registerCallback<1707>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard97", { -1.0, 1.0, 0.0 }); registerCallback<1708>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard98", { -1.0, 1.0, 0.0 }); registerCallback<1709>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard99", { -1.0, 1.0, 0.0 }); registerCallback<1710>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard100", { -1.0, 1.0, 0.0 }); registerCallback<1711>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard101", { -1.0, 1.0, 0.0 }); registerCallback<1712>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard102", { -1.0, 1.0, 0.0 }); registerCallback<1713>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard103", { -1.0, 1.0, 0.0 }); registerCallback<1714>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard104", { -1.0, 1.0, 0.0 }); registerCallback<1715>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard105", { -1.0, 1.0, 0.0 }); registerCallback<1716>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard106", { -1.0, 1.0, 0.0 }); registerCallback<1717>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard107", { -1.0, 1.0, 0.0 }); registerCallback<1718>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoNoteHard108", { -1.0, 1.0, 0.0 }); registerCallback<1719>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("PianoElecVoice", { 0.0, 3.0, 0.0 }); registerCallback<1720>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Osc3Level", { 0.0, 1.0, 0.0 }); registerCallback<1721>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Osc3Waveform", { 0.0, 3.0, 1.0 }); registerCallback<1722>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Osc3Pitch", { -24.0, 24.0, 0.0 }); registerCallback<1723>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Osc3Detune", { -50.0, 50.0, 0.0 }); registerCallback<1724>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("LadderSlopeMode", { 0.0, 3.0, 1.0 }); registerCallback<1725>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FilterOverload", { 0.0, 1.0, 0.0 }); registerCallback<1726>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOsc3Level", { 0.0, 1.0, 0.0 }); registerCallback<1727>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOsc3Waveform", { 0.0, 3.0, 1.0 }); registerCallback<1728>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOsc3Pitch", { -24.0, 24.0, 0.0 }); registerCallback<1729>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBOsc3Detune", { -50.0, 50.0, 0.0 }); registerCallback<1730>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBLadderSlopeMode", { 0.0, 3.0, 1.0 }); registerCallback<1731>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFilterOverload", { 0.0, 1.0, 0.0 }); registerCallback<1732>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOsc3Level", { 0.0, 1.0, 0.0 }); registerCallback<1733>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOsc3Waveform", { 0.0, 3.0, 1.0 }); registerCallback<1734>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOsc3Pitch", { -24.0, 24.0, 0.0 }); registerCallback<1735>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCOsc3Detune", { -50.0, 50.0, 0.0 }); registerCallback<1736>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCLadderSlopeMode", { 0.0, 3.0, 1.0 }); registerCallback<1737>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFilterOverload", { 0.0, 1.0, 0.0 }); registerCallback<1738>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOsc3Level", { 0.0, 1.0, 0.0 }); registerCallback<1739>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOsc3Waveform", { 0.0, 3.0, 1.0 }); registerCallback<1740>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOsc3Pitch", { -24.0, 24.0, 0.0 }); registerCallback<1741>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDOsc3Detune", { -50.0, 50.0, 0.0 }); registerCallback<1742>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDLadderSlopeMode", { 0.0, 3.0, 1.0 }); registerCallback<1743>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFilterOverload", { 0.0, 1.0, 0.0 }); registerCallback<1744>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("VcoSawLevel", { 0.0, 1.0, 0.0 }); registerCallback<1745>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("VcoPulseLevel", { 0.0, 1.0, 0.0 }); registerCallback<1746>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("EnvLfoTrigOn", { 0.0, 1.0, 1.0 }); registerCallback<1747>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBVcoSawLevel", { 0.0, 1.0, 0.0 }); registerCallback<1748>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynBVcoPulseLevel", { 0.0, 1.0, 0.0 }); registerCallback<1749>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBEnvLfoTrigOn", { 0.0, 1.0, 1.0 }); registerCallback<1750>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCVcoSawLevel", { 0.0, 1.0, 0.0 }); registerCallback<1751>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynCVcoPulseLevel", { 0.0, 1.0, 0.0 }); registerCallback<1752>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCEnvLfoTrigOn", { 0.0, 1.0, 1.0 }); registerCallback<1753>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDVcoSawLevel", { 0.0, 1.0, 0.0 }); registerCallback<1754>(p); p.setDefaultValue(1.0); data.add(std::move(p)); }
		{ parameter::data p("SynDVcoPulseLevel", { 0.0, 1.0, 0.0 }); registerCallback<1755>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDEnvLfoTrigOn", { 0.0, 1.0, 1.0 }); registerCallback<1756>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FmxForm", { 0.0, 6.0, 0.0 }); registerCallback<1757>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("FmxSkirt", { 0.0, 7.0, 0.0 }); registerCallback<1758>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("FmxResonance", { 0.0, 1.0, 0.0 }); registerCallback<1759>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("FmxFormOps", { 0.0, 2.0, 0.0 }); registerCallback<1760>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFmxForm", { 0.0, 6.0, 0.0 }); registerCallback<1761>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFmxSkirt", { 0.0, 7.0, 0.0 }); registerCallback<1762>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("SynBFmxResonance", { 0.0, 1.0, 0.0 }); registerCallback<1763>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("SynBFmxFormOps", { 0.0, 2.0, 0.0 }); registerCallback<1764>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFmxForm", { 0.0, 6.0, 0.0 }); registerCallback<1765>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFmxSkirt", { 0.0, 7.0, 0.0 }); registerCallback<1766>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("SynCFmxResonance", { 0.0, 1.0, 0.0 }); registerCallback<1767>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("SynCFmxFormOps", { 0.0, 2.0, 0.0 }); registerCallback<1768>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFmxForm", { 0.0, 6.0, 0.0 }); registerCallback<1769>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFmxSkirt", { 0.0, 7.0, 0.0 }); registerCallback<1770>(p); p.setDefaultValue(2.0); data.add(std::move(p)); }
		{ parameter::data p("SynDFmxResonance", { 0.0, 1.0, 0.0 }); registerCallback<1771>(p); p.setDefaultValue(0.3); data.add(std::move(p)); }
		{ parameter::data p("SynDFmxFormOps", { 0.0, 2.0, 0.0 }); registerCallback<1772>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
		{ parameter::data p("Visores", { 0.0, 99.0, 1.0 }); registerCallback<1773>(p); p.setDefaultValue(0.0); data.add(std::move(p)); }
	}

private:
	void set(int i, double v)
	{
		values[i] = (float)v;
		auto& api = KvEngineApi::get();
		if (engine != nullptr && api.ok())
			api.setParam(engine, (uint32_t)i, (float)v);
	}

	void setVisores(double v)
	{
		visModo = (uint32_t)jmax(0.0, v);
		auto& api = KvEngineApi::get();
		if (engine != nullptr && api.ok() && api.visModo != nullptr)
			api.visModo(engine, visModo);
	}

	void loadFromFile()
	{
		auto& api = KvEngineApi::get();
		auto f = KvEngineApi::folder().getChildFile("kvnord").getChildFile("piano.txt");
		auto path = f.loadFileAsString().trim();
		if (path.isEmpty())
			return;
		// guarda o último pedido de cada tipo: piano (caminho puro), camada B ("PB|…"),
		// gravações dos pianos elétricos ("EPn|…") e amostras das camadas do synth ("SLn|…").
		// "SCAN|…" (ler a pasta NORD) não é guardado: roda uma vez só.
		if (!path.startsWith("SCAN|"))
		{
			auto bar = path.indexOfChar('|');
			auto tag = (bar > 0 && bar <= 4) ? path.substring(0, bar) : String("A");
			auto i = loadedTags.indexOf(tag);
			if (i < 0)
			{
				loadedTags.add(tag);
				loadedPaths.add(path);
			}
			else
				loadedPaths.set(i, path);
		}
		if (engine != nullptr && api.ok())
			api.loadPiano(engine, path.toRawUTF8());
		else if (path.startsWith("SCAN|"))
			pendingScan = path;
	}

	void loadFm()
	{
		auto& api = KvEngineApi::get();
		fmLoaded = true;
		if (engine == nullptr || !api.ok())
			return;
		auto dir = KvEngineApi::folder().getChildFile("kvnord");
		auto list = dir.getChildFile("fm.txt").getFullPathName();
		auto names = dir.getChildFile("fm-nomes.txt").getFullPathName();
		api.loadFm(engine, list.toRawUTF8(), names.toRawUTF8());
	}

	bool fmLoaded = false;
	void* engine = nullptr;
	double sampleRate = 0.0;
	StringArray loadedTags, loadedPaths;
	String pendingScan;
	float values[NumEngineParams];
	uint32_t visModo = 0;
	float quadro[TamVisores] = {};
};
}
