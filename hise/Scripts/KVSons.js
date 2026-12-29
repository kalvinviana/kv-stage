// KV Stage – sons de fábrica e do usuário do synth e do órgão, coluna de efeitos e escolha do piano.
// Parte de um script só: a ordem está no Interface.js.
// ---------- sons do synth e do órgão (SAVE/+ e DEL/– de cada seção) ----------
// fábrica + os do usuário (GRAVAR SOM no EDITAR), em kvnord\synth-sons.json / orgao-sons.json
const var SYN_FACTORY = [
	// g = grupo da lista (o fabricante), i = instrumento do EDITAR que abre junto (só quando o motor
	// e o filtro do som são os do instrumento). Os sons são recriados no KV, com nomes nossos: não
	// são cópias dos bancos de fábrica. Chorus/ensemble do Juno, Polysix e Jupiter: ligar o MOD 2.
	// Os grupos ficam juntos na lista (o < > do grupo pula de um para o outro).
	{nome: "Synth Init", g: "Básicos", v: {}},
	{nome: "Saw Lead", g: "Básicos", v: {Waveform: 0, Cutoff: 6000, Resonance: 0.25, FilterEnv: 0.3, Decay: 0.6, Sustain: 0.7, Release: 0.15, VoiceMode: 1, Glide: 0.08, VibMode: 1, Unison: 1, UniDetune: 8}},
	{nome: "Soft Pad", g: "Básicos", v: {Waveform: 1, Cutoff: 2500, Attack: 1.2, Decay: 3.0, Sustain: 0.8, Release: 2.0, Unison: 2, LfoDest: 0, LfoRate: 0.4, LfoAmount: 0.2, UniDetune: 10}},
	{nome: "Brass", g: "Básicos", v: {Waveform: 0, Cutoff: 1800, FilterEnv: 0.55, Attack: 0.06, Decay: 0.5, Sustain: 0.75, Release: 0.2, Unison: 1, FEnvOn: 1, FEnvAttack: 0.08, FEnvDecay: 0.6, FEnvSustain: 0.45, FEnvRelease: 0.25, UniDetune: 10}},
	{nome: "Sub Bass", g: "Básicos", v: {Waveform: 2, OscCtrl: 0.5, Cutoff: 900, Resonance: 0.15, FilterEnv: 0.25, Decay: 0.4, Sustain: 0.6, Release: 0.08, VoiceMode: 1, Pitch: -12}},
	{nome: "Pluck", g: "Básicos", v: {Waveform: 0, Cutoff: 1200, FilterEnv: 0.7, Decay: 0.35, Sustain: 0.0, Release: 0.3}},
	{nome: "Strings", g: "Básicos", v: {Waveform: 1, Cutoff: 4500, Attack: 0.35, Decay: 2.0, Sustain: 0.85, Release: 0.8, Unison: 3, VibMode: 2, UniDetune: 15}},
	{nome: "FM Bell", g: "Básicos", v: {OscMode: 2, OscCtrl: 0.6, Decay: 4.0, Sustain: 0.0, Release: 2.0}},
	{nome: "Wavetable Pad", g: "Básicos", v: {OscMode: 1, Wavetable: 12, Cutoff: 3500, Attack: 0.8, Sustain: 0.8, Release: 1.5, Unison: 2}},
	{nome: "Mini Lead 70", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 1800, Resonance: 0.35, FilterEnv: 0.45, Decay: 0.5, Sustain: 0.6, Release: 0.12, VoiceMode: 2, Glide: 0.06, Unison: 1, Analog: 0.7, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, UniDetune: 8}},
	{nome: "Mini Bass", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 500, Resonance: 0.3, FilterEnv: 0.55, Decay: 0.35, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0.15, FEnvRelease: 0.08}},
	{nome: "Modular Sweep", g: "Moog", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 2, Cutoff: 400, Resonance: 0.75, LfoDest: 0, LfoShape: 0, LfoRate: 0.2, LfoAmount: 0.5, Attack: 0.3, Sustain: 0.9, Release: 1.5, Analog: 0.8}},
	{nome: "Taurus Pedal", g: "Moog", i: "TAURUS", v: {OscMode: 0, Waveform: 0, Unison: 1, Pitch: -24, FilterType: 2, Cutoff: 350, Resonance: 0.4, FilterEnv: 0.5, Decay: 0.8, Sustain: 0.5, Release: 0.2, VoiceMode: 1, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, UniDetune: 10}},
	{nome: "Polymoog Vox", g: "Moog", i: "POLYMOOG", v: {OscMode: 15, Waveform: 4, OscCtrl: 0.8, FilterType: 2, Cutoff: 2500, Resonance: 0.2, Attack: 0.2, Sustain: 0.9, Release: 0.8}},
	{nome: "Memory Brass", g: "Moog", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 10, Cutoff: 1200, FilterEnv: 0.55, Attack: 0.08, Decay: 0.6, Sustain: 0.7, Release: 0.25, Analog: 0.5, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.09, FEnvDecay: 0.7, FEnvSustain: 0.45, FEnvRelease: 0.3, UniDetune: 10}},
	{nome: "Mini Fat Bass", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 380, Resonance: 0.15, FilterEnv: 0.45, Decay: 0.4, Sustain: 0.5, Release: 0.08, VoiceMode: 1, Pitch: -12, Osc2Level: 0.9, Osc2Waveform: 0, Osc2Detune: 6, SubLevel: 0.5, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.35, FEnvSustain: 0.2, FEnvRelease: 0.08}},
	{nome: "Mini Flute Lead", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 3, FilterType: 2, Cutoff: 2500, Resonance: 0.1, FilterEnv: 0.2, Attack: 0.05, Sustain: 0.9, Release: 0.15, VoiceMode: 2, Glide: 0.05, VibMode: 2, VibRate: 5.5, VibDepth: 12, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1}},
	{nome: "Mini Square Funk", g: "Moog", i: "MINIMOOG", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.5, FilterType: 2, Cutoff: 700, Resonance: 0.45, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.22, FEnvSustain: 0.05, FEnvRelease: 0.06}},
	{nome: "Voyager Lead", g: "Moog", i: "VOYAGER", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 2200, Resonance: 0.3, FilterEnv: 0.4, Decay: 0.7, Sustain: 0.7, Release: 0.2, VoiceMode: 2, Glide: 0.05, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Detune: 7, Analog: 0.5, NotePrioMode: 1, VelAmp: 0.3, VelFilter: 0.5, FEnvOn: 1, FEnvAttack: 0.01, FEnvDecay: 0.6, FEnvSustain: 0.4, FEnvRelease: 0.2}},
	{nome: "Voyager Bass", g: "Moog", i: "VOYAGER", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.35, FilterType: 2, Cutoff: 550, Resonance: 0.25, FilterEnv: 0.55, Decay: 0.3, Sustain: 0.3, Release: 0.07, VoiceMode: 1, Pitch: -12, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Pitch: -12, Osc2Detune: 3, NoiseLevel: 0.05, Analog: 0.5, NotePrioMode: 1, VelAmp: 0.4, VelFilter: 0.6, FEnvOn: 1, FEnvDecay: 0.28, FEnvSustain: 0.1, FEnvRelease: 0.07}},
	{nome: "Voyager Sweep", g: "Moog", i: "VOYAGER", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 600, Resonance: 0.65, LfoDest: 0, LfoShape: 0, LfoRate: 0.3, LfoAmount: 0.35, Attack: 0.4, Sustain: 0.9, Release: 1.2, VoiceMode: 1, Osc2Level: 0.7, Osc2Waveform: 1, Osc2Pitch: 12, Osc2Detune: 5, Analog: 0.6, HpCutoff: 120, NotePrioMode: 1}},
	{nome: "Voyager Sync Lead", g: "Moog", i: "VOYAGER", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.2, EnvOscCtrl: 0.5, FilterType: 2, Cutoff: 3500, Resonance: 0.2, Sustain: 0.8, Release: 0.2, VoiceMode: 2, Glide: 0.03, Analog: 0.5, NotePrioMode: 1, FEnvOn: 1, FEnvAttack: 0.01, FEnvDecay: 0.8, FEnvSustain: 0.2, FEnvRelease: 0.2}},
	{nome: "Sub 37 Bass", g: "Moog", i: "SUB 37", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 450, Resonance: 0.35, FilterEnv: 0.6, Decay: 0.3, Sustain: 0.25, Release: 0.06, VoiceMode: 1, Pitch: -12, Osc2Level: 0.7, Osc2Waveform: 1, Osc2Detune: 4, SubLevel: 0.6, FilterDrive: 0.4, Analog: 0.5, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0.1, FEnvRelease: 0.06}},
	{nome: "Sub 37 Duo Lead", g: "Moog", i: "SUB 37", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 2500, Resonance: 0.35, FilterEnv: 0.35, Decay: 0.6, Sustain: 0.7, Release: 0.15, VoiceMode: 3, Glide: 0.06, GlideMode: 1, Osc2Level: 0.8, Osc2Waveform: 1, Osc2Pitch: 7, Osc2Detune: 2, Analog: 0.5}},
	{nome: "Sub 37 Wobble", g: "Moog", i: "SUB 37", v: {OscMode: 0, Waveform: 0, FilterType: 2, Cutoff: 500, Resonance: 0.5, LfoDest: 0, LfoShape: 0, LfoRate: 4, LfoAmount: 0.6, Sustain: 1.0, Release: 0.1, VoiceMode: 1, Pitch: -12, SubLevel: 0.5, FilterDrive: 0.3, Analog: 0.4, NotePrioMode: 1}},
	{nome: "Sub 37 Pluck", g: "Moog", i: "SUB 37", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.4, FilterType: 2, Cutoff: 800, Resonance: 0.4, FilterEnv: 0.7, Decay: 0.25, Sustain: 0.0, Release: 0.2, VoiceMode: 1, Osc2Level: 0.6, Osc2Waveform: 0, Osc2Pitch: 12, Analog: 0.4, NotePrioMode: 1}},
	{nome: "Taurus Beat Bass", g: "Moog", i: "TAURUS", v: {OscMode: 0, Waveform: 0, Pitch: -24, FilterType: 2, Cutoff: 400, Resonance: 0.35, FilterEnv: 0.45, Decay: 1.0, Sustain: 0.6, Release: 0.3, VoiceMode: 1, Glide: 0.08, Osc2Level: 0.9, Osc2Waveform: 0, Osc2Detune: 8, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1}},
	{nome: "Taurus Tuba", g: "Moog", i: "TAURUS", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, Pitch: -24, FilterType: 2, Cutoff: 300, Resonance: 0.2, FilterEnv: 0.6, Attack: 0.05, Decay: 0.6, Sustain: 0.7, Release: 0.25, VoiceMode: 1, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvAttack: 0.06, FEnvDecay: 0.5, FEnvSustain: 0.4, FEnvRelease: 0.25}},
	{nome: "Memory Poly Brass", g: "Moog", i: "MEMORYMOOG", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 2, Cutoff: 1000, Resonance: 0.15, FilterEnv: 0.55, Attack: 0.07, Decay: 0.6, Sustain: 0.75, Release: 0.3, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Detune: 6, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.1, FEnvDecay: 0.7, FEnvSustain: 0.5, FEnvRelease: 0.3, UniDetune: 8}},
	{nome: "Memory Unison Lead", g: "Moog", i: "MEMORYMOOG", v: {OscMode: 0, Waveform: 0, Unison: 3, UniDetune: 12, FilterType: 2, Cutoff: 1800, Resonance: 0.3, FilterEnv: 0.4, Decay: 0.6, Sustain: 0.7, Release: 0.15, VoiceMode: 1, Glide: 0.04, Osc2Level: 0.8, Osc2Waveform: 1, Osc2Detune: 5, Analog: 0.7, VelAmp: 0, VelFilter: 0}},
	{nome: "Memory Strings", g: "Moog", i: "MEMORYMOOG", v: {OscMode: 0, Waveform: 0, Unison: 2, UniDetune: 10, FilterType: 2, Cutoff: 3000, Resonance: 0.1, Attack: 0.5, Decay: 2.0, Sustain: 0.85, Release: 1.5, Osc2Level: 0.7, Osc2Waveform: 0, Osc2Pitch: 12, Osc2Detune: 8, LfoDest: 1, LfoRate: 5, LfoAmount: 0.05, Analog: 0.6, VelAmp: 0, VelFilter: 0}},
	{nome: "Polymoog Strings", g: "Moog", i: "POLYMOOG", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.85, FilterType: 2, Cutoff: 3500, Resonance: 0.1, Attack: 0.3, Sustain: 1.0, Release: 1.2}},
	{nome: "Polymoog Funk", g: "Moog", i: "POLYMOOG", v: {OscMode: 15, Waveform: 4, OscCtrl: 0.5, FilterType: 2, Cutoff: 900, Resonance: 0.45, FilterEnv: 0.6, Decay: 0.4, Sustain: 0.2, Release: 0.2, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0, FEnvRelease: 0.2}},
	{nome: "Polymoog Cello Pad", g: "Moog", i: "POLYMOOG", v: {OscMode: 15, Waveform: 2, OscCtrl: 0.7, FilterType: 2, Cutoff: 2200, Resonance: 0.15, Attack: 0.5, Sustain: 1.0, Release: 1.6}},
	{nome: "2600 Sync Lead", g: "ARP", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.4, FilterType: 12, Cutoff: 2200, Resonance: 0.45, FilterEnv: 0.4, Decay: 0.6, Sustain: 0.6, Release: 0.15, VoiceMode: 1, Glide: 0.04, Analog: 0.6, VelAmp: 0, VelFilter: 0, NotePrioMode: 1}},
	{nome: "Odyssey Duo", g: "ARP", i: "ARP ODYSSEY", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, FilterType: 12, Cutoff: 1500, Resonance: 0.55, FilterEnv: 0.5, Decay: 0.4, Sustain: 0.5, Release: 0.12, VoiceMode: 3, Glide: 0.05, Analog: 0.6, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Detune: 4, VelAmp: 0, VelFilter: 0, HpCutoff: 60}},
	{nome: "Solina Strings", g: "ARP", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.9, FilterType: 0, Cutoff: 6000, Attack: 0.35, Sustain: 1.0, Release: 1.2}},
	{nome: "Omni Cellos", g: "ARP", v: {OscMode: 15, Waveform: 2, OscCtrl: 0.8, FilterType: 1, Cutoff: 4000, Attack: 0.25, Sustain: 1.0, Release: 1.0}},
	{nome: "Quadra Bass", g: "ARP", v: {OscMode: 0, Waveform: 0, FilterType: 12, Cutoff: 600, Resonance: 0.25, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0.1, FEnvRelease: 0.08}},
	{nome: "Odyssey Bass", g: "ARP", i: "ARP ODYSSEY", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, FilterType: 12, Cutoff: 550, Resonance: 0.4, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, HpCutoff: 40, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0, FEnvRelease: 0.06}},
	{nome: "Odyssey Sync Lead", g: "ARP", i: "ARP ODYSSEY", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.2, EnvOscCtrl: 0.5, FilterType: 12, Cutoff: 3000, Resonance: 0.3, Sustain: 0.8, Release: 0.15, VoiceMode: 1, Glide: 0.03, Analog: 0.6, VelAmp: 0, VelFilter: 0, HpCutoff: 40, FEnvOn: 1, FEnvAttack: 0.01, FEnvDecay: 0.7, FEnvSustain: 0.2, FEnvRelease: 0.15}},
	{nome: "Solina Ensemble", g: "ARP", i: "SOLINA", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.9, FilterType: 1, Cutoff: 5000, Attack: 0.4, Sustain: 1.0, Release: 1.3, VelAmp: 0, VelFilter: 0}},
	{nome: "Solina Viola", g: "ARP", i: "SOLINA", v: {OscMode: 15, Waveform: 1, OscCtrl: 0.8, FilterType: 1, Cutoff: 3500, Attack: 0.3, Sustain: 1.0, Release: 1.1, VelAmp: 0, VelFilter: 0}},
	{nome: "Solina Cello", g: "ARP", i: "SOLINA", v: {OscMode: 15, Waveform: 2, OscCtrl: 0.8, FilterType: 1, Cutoff: 2500, Attack: 0.25, Sustain: 1.0, Release: 1.0, VelAmp: 0, VelFilter: 0}},
	{nome: "P5 Brass", g: "Sequential", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 9, Cutoff: 1100, FilterEnv: 0.5, Attack: 0.05, Decay: 0.5, Sustain: 0.7, Release: 0.3, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.08, FEnvDecay: 0.6, FEnvSustain: 0.45, FEnvRelease: 0.3, UniDetune: 9}},
	{nome: "P5 Sync Lead", g: "Sequential", i: "PROPHET-5", v: {OscMode: 0, Waveform: 0, OscCtrl: 0.15, EnvOscCtrl: 0.6, FEnvOn: 1, FEnvAttack: 0.01, FEnvDecay: 0.9, FEnvSustain: 0.15, FEnvRelease: 0.2, FilterType: 10, Cutoff: 4000, Resonance: 0.2, Sustain: 0.8, Release: 0.2, VoiceMode: 1, Analog: 0.5, VelAmp: 0, VelFilter: 0}},
	{nome: "Pro-One Bass", g: "Sequential", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.25, FilterType: 10, Cutoff: 700, Resonance: 0.3, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.5, VelAmp: 0, VelFilter: 0, NotePrioMode: 1, FEnvOn: 1, FEnvDecay: 0.22, FEnvSustain: 0.05, FEnvRelease: 0.06}},
	{nome: "P600 Pad", g: "Sequential", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 10, Cutoff: 2000, LfoDest: 0, LfoRate: 0.25, LfoAmount: 0.15, Attack: 0.6, Sustain: 0.8, Release: 1.2, Analog: 0.6, VelAmp: 0, VelFilter: 0, UniDetune: 8}},
	{nome: "VS Vector Pad", g: "Sequential", i: "PROPHET VS", v: {OscMode: 12, Waveform: 1, Wavetable: 9, OscCtrl: 0.3, FilterType: 10, Cutoff: 5000, Attack: 0.4, Sustain: 0.9, Release: 1.5}},
	{nome: "P5 Poly Strings", g: "Sequential", i: "PROPHET-5", v: {OscMode: 0, Waveform: 0, FilterType: 10, Cutoff: 2800, Resonance: 0.1, Attack: 0.4, Decay: 1.5, Sustain: 0.85, Release: 1.0, Osc2Level: 0.8, Osc2Waveform: 0, Osc2Detune: 7, LfoDest: 1, LfoRate: 5, LfoAmount: 0.04, Analog: 0.6, VelAmp: 0, VelFilter: 0}},
	{nome: "P5 Brass Rev3", g: "Sequential", i: "PROPHET-5", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 10, Cutoff: 1100, FilterEnv: 0.5, Attack: 0.05, Decay: 0.5, Sustain: 0.7, Release: 0.3, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.08, FEnvDecay: 0.6, FEnvSustain: 0.45, FEnvRelease: 0.3, UniDetune: 9}},
	{nome: "VS Digital Bell", g: "Sequential", i: "PROPHET VS", v: {OscMode: 12, Waveform: 3, Wavetable: 40, OscCtrl: 0.5, FilterType: 10, Cutoff: 6000, Decay: 2.5, Sustain: 0.2, Release: 1.5}},
	{nome: "VS Glass Pad", g: "Sequential", i: "PROPHET VS", v: {OscMode: 12, Waveform: 1, Wavetable: 18, OscCtrl: 0.6, FilterType: 10, Cutoff: 4000, Resonance: 0.15, Attack: 0.7, Sustain: 0.9, Release: 2.0, LfoDest: 2, LfoRate: 0.2, LfoAmount: 0.25}},
	{nome: "OB Brass", g: "Oberheim", i: "OB-X", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 5, Cutoff: 1300, Resonance: 0.2, FilterEnv: 0.55, Attack: 0.06, Decay: 0.6, Sustain: 0.75, Release: 0.3, Analog: 0.7, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.09, FEnvDecay: 0.7, FEnvSustain: 0.5, FEnvRelease: 0.3, UniDetune: 12}},
	{nome: "OB-X Stab", g: "Oberheim", i: "OB-X", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 5, Cutoff: 2600, Resonance: 0.15, Decay: 1.0, Sustain: 0.8, Release: 0.4, Analog: 0.7, VelAmp: 0, VelFilter: 0, UniDetune: 12}},
	{nome: "SEM Bass", g: "Oberheim", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, FilterType: 5, Cutoff: 600, Resonance: 0.45, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.28, FEnvSustain: 0.1, FEnvRelease: 0.08}},
	{nome: "Matrix Pad", g: "Oberheim", v: {OscMode: 0, Waveform: 1, OscCtrl: 0.4, FilterType: 10, Cutoff: 1800, LfoDest: 0, LfoRate: 0.3, LfoAmount: 0.3, Attack: 0.9, Sustain: 0.85, Release: 2.0}},
	{nome: "Xpander Pluck", g: "Oberheim", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.5, FilterType: 10, Cutoff: 900, Resonance: 0.3, FilterEnv: 0.7, Decay: 0.4, Sustain: 0.0, Release: 0.4}},
	{nome: "OB Bright Poly", g: "Oberheim", i: "OB-X", v: {OscMode: 0, Waveform: 0, Unison: 2, UniDetune: 14, FilterType: 5, Cutoff: 3200, Resonance: 0.1, Decay: 1.2, Sustain: 0.85, Release: 0.3, Osc2Level: 0.9, Osc2Waveform: 0, Osc2Detune: 8, Analog: 0.7, VelAmp: 0, VelFilter: 0}},
	{nome: "SH Bass", g: "Roland", v: {OscMode: 10, Waveform: 1, OscCtrl: 0.3, FilterType: 6, Cutoff: 500, Resonance: 0.35, FilterEnv: 0.55, Decay: 0.3, Sustain: 0.2, Release: 0.06, VoiceMode: 1, Analog: 0.1, VelAmp: 0, VelFilter: 0, SubLevel: 0.5, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0.1, FEnvRelease: 0.06}},
	{nome: "Jupiter Pad", g: "Roland", i: "JUPITER-8", v: {OscMode: 0, Waveform: 0, Unison: 2, FilterType: 6, Cutoff: 2500, Attack: 0.7, Sustain: 0.85, Release: 1.8, Analog: 0.5, VelAmp: 0, VelFilter: 0, UniDetune: 10, HpCutoff: 80}},
	{nome: "Jupiter Brass", g: "Roland", i: "JUPITER-8", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 6, Cutoff: 1100, FilterEnv: 0.55, Attack: 0.07, Decay: 0.5, Sustain: 0.7, Release: 0.25, Analog: 0.5, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvAttack: 0.08, FEnvDecay: 0.6, FEnvSustain: 0.45, FEnvRelease: 0.25, UniDetune: 10}},
	{nome: "Juno Pad", g: "Roland", i: "JUNO-106", v: {OscMode: 10, Waveform: 3, OscCtrl: 0.4, LfoDest: 2, LfoRate: 0.6, LfoAmount: 0.4, FilterType: 6, Cutoff: 3000, Attack: 0.5, Sustain: 0.9, Release: 1.5, Analog: 0.1, VelAmp: 0, VelFilter: 0, HpCutoff: 90}},
	{nome: "Juno Bass", g: "Roland", i: "JUNO-106", v: {OscMode: 10, Waveform: 0, FilterType: 6, Cutoff: 700, Resonance: 0.3, FilterEnv: 0.5, Decay: 0.35, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, Analog: 0.1, VelAmp: 0, VelFilter: 0, SubLevel: 0.5, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0.15, FEnvRelease: 0.08}},
	{nome: "JX Strings", g: "Roland", v: {OscMode: 10, Waveform: 2, Unison: 1, FilterType: 6, Cutoff: 3500, Attack: 0.45, Sustain: 1.0, Release: 1.2, Analog: 0.2}},
	{nome: "303 Acid", g: "Roland", i: "TB-303", v: {OscMode: 0, Waveform: 0, FilterType: 11, Cutoff: 500, Resonance: 0.85, FilterEnv: 0.7, Decay: 0.2, Sustain: 0.0, Release: 0.05, VoiceMode: 2, Glide: 0.05, Analog: 0.2, Accent: 0.7, GlideMode: 1, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.2, FEnvSustain: 0, FEnvRelease: 0.05}},
	{nome: "303 Square", g: "Roland", i: "TB-303", v: {OscMode: 0, Waveform: 2, FilterType: 11, Cutoff: 600, Resonance: 0.8, FilterEnv: 0.6, Decay: 0.25, Sustain: 0.0, Release: 0.05, VoiceMode: 2, Glide: 0.05, Analog: 0.2, Accent: 0.7, GlideMode: 1, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0, FEnvRelease: 0.05}},
	{nome: "D-50 Fantasia", g: "Roland", i: "D-50", v: {OscMode: 13, Waveform: 4, OscCtrl: 0.7, FilterType: 13, Cutoff: 8000, Decay: 2.0, Sustain: 0.6, Release: 2.5, Analog: 0.1}},
	{nome: "LA Breath Pad", g: "Roland", i: "D-50", v: {OscMode: 13, Waveform: 0, OscCtrl: 0.6, FilterType: 13, Cutoff: 4000, Attack: 0.3, Sustain: 0.9, Release: 2.0, Analog: 0.1}},
	{nome: "JD Bell Piano", g: "Roland", v: {OscMode: 13, Waveform: 1, OscCtrl: 0.8, FilterType: 13, Cutoff: 9000, Decay: 3.0, Sustain: 0.2, Release: 1.2, Analog: 0.1}},
	{nome: "JV Strings", g: "Roland", v: {OscMode: 0, Waveform: 1, OscCtrl: 0.5, FilterType: 13, Cutoff: 6000, Attack: 0.4, Sustain: 1.0, Release: 1.2, Analog: 0.2}},
	{nome: "Jupiter Pluck", g: "Roland", i: "JUPITER-8", v: {OscMode: 0, Waveform: 0, Unison: 1, UniDetune: 6, FilterType: 6, Cutoff: 900, Resonance: 0.35, FilterEnv: 0.6, Decay: 0.3, Sustain: 0.0, Release: 0.3, Analog: 0.4, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0, FEnvRelease: 0.3}},
	{nome: "Juno Brass", g: "Roland", i: "JUNO-106", v: {OscMode: 10, Waveform: 0, FilterType: 6, Cutoff: 900, FilterEnv: 0.55, Attack: 0.08, Decay: 0.6, Sustain: 0.7, Release: 0.3, Analog: 0.1, VelAmp: 0, VelFilter: 0, SubLevel: 0.3, HpCutoff: 40}},
	{nome: "303 Slide Bass", g: "Roland", i: "TB-303", v: {OscMode: 0, Waveform: 0, FilterType: 11, Cutoff: 350, Resonance: 0.6, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.0, Release: 0.05, VoiceMode: 2, Glide: 0.07, Analog: 0.2, Accent: 0.5, GlideMode: 1, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0, FEnvRelease: 0.05}},
	{nome: "D-50 Choir Pad", g: "Roland", i: "D-50", v: {OscMode: 13, Waveform: 0, OscCtrl: 0.5, FilterType: 13, Cutoff: 5000, Attack: 0.6, Sustain: 0.9, Release: 2.5, Analog: 0.1, VibMode: 2, VibRate: 5, VibDepth: 10}},
	{nome: "101 Sub Bass", g: "Roland", i: "SH-101", v: {OscMode: 21, Waveform: 0, VcoSawLevel: 0, VcoPulseLevel: 0.8, SubLevel: 0.7, OscCtrl: 0.2, FilterType: 6, Cutoff: 600, Resonance: 0.35, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.3, VelAmp: 0, VelFilter: 0}},
	{nome: "101 Saw Lead", g: "Roland", i: "SH-101", v: {OscMode: 21, Waveform: 0, VcoSawLevel: 1, SubLevel: 0.3, FilterType: 6, Cutoff: 2200, Resonance: 0.4, FilterEnv: 0.35, Decay: 0.6, Sustain: 0.6, Release: 0.15, VoiceMode: 2, Glide: 0.06, GlideMode: 1, Analog: 0.3, VelAmp: 0, VelFilter: 0}},
	{nome: "101 PWM Sweep", g: "Roland", i: "SH-101", v: {OscMode: 21, Waveform: 1, VcoSawLevel: 0, VcoPulseLevel: 1, SubLevel: 0.4, OscCtrl: 0.3, LfoDest: 2, LfoRate: 0.8, LfoAmount: 0.5, FilterType: 6, Cutoff: 3000, Resonance: 0.2, Attack: 0.2, Sustain: 0.9, Release: 0.5, VoiceMode: 1, Analog: 0.3, VelAmp: 0, VelFilter: 0}},
	{nome: "101 LFO Gate", g: "Roland", i: "SH-101", v: {OscMode: 21, Waveform: 3, VcoSawLevel: 1, SubLevel: 0.5, EnvLfoTrigOn: 1, LfoDest: 3, LfoRate: 6, FilterType: 6, Cutoff: 900, Resonance: 0.5, FilterEnv: 0.6, Decay: 0.12, Sustain: 0, Release: 0.05, VoiceMode: 1, Analog: 0.3, VelAmp: 0, VelFilter: 0}},
	{nome: "CS-80 Blade", g: "Yamaha", i: "CS-80", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 8, Cutoff: 1500, Resonance: 0.5, FilterEnv: 0.4, Attack: 0.25, Decay: 2.0, Sustain: 0.8, Release: 2.5, VibMode: 4, VibDepth: 30, Analog: 0.7, HpCutoff: 120, HpRes: 0.15, UniDetune: 8}},
	{nome: "CS Brass", g: "Yamaha", i: "CS-80", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 8, Cutoff: 1000, FilterEnv: 0.6, Attack: 0.1, Decay: 0.7, Sustain: 0.7, Release: 0.4, Analog: 0.6, HpCutoff: 120, HpRes: 0.15, FEnvOn: 1, FEnvAttack: 0.12, FEnvDecay: 0.8, FEnvSustain: 0.5, FEnvRelease: 0.4, UniDetune: 8}},
	{nome: "CS-80 Ring", g: "Yamaha", i: "CS-80", v: {OscMode: 0, Waveform: 0, Unison: 1, UniDetune: 8, FilterType: 8, Cutoff: 2500, Resonance: 0.3, FilterEnv: 0.3, Attack: 0.01, Decay: 1.8, Sustain: 0.35, Release: 1.5, FEnvOn: 1, FEnvDecay: 1.2, FEnvSustain: 0.0, FEnvRelease: 1.0, RingDepth: 0.7, RingSpeed: 220, RingEnv: 0.5, HpCutoff: 120, VibMode: 4, VibDepth: 20, Analog: 0.6}},
	{nome: "DX Tine EP", g: "Yamaha", i: "DX7", v: {OscMode: 3, FmPatch: 0, FmGrain: 1}},
	{nome: "DX Solid Bass", g: "Yamaha", i: "DX7", v: {OscMode: 3, FmPatch: 1, FmGrain: 1}},
	{nome: "DX Glass Bell", g: "Yamaha", i: "DX7", v: {OscMode: 3, FmPatch: 2, FmGrain: 1}},
	{nome: "TX FM Bass", g: "Yamaha", v: {OscMode: 8, Waveform: 0, Wavetable: 8, OscCtrl: 0.5, Decay: 0.4, Sustain: 0.3, Release: 0.1, VoiceMode: 1, Pitch: -12}},
	{nome: "SY Wave Pad", g: "Yamaha", v: {OscMode: 1, Wavetable: 20, OscCtrl: 0.4, FilterType: 13, Cutoff: 7000, Attack: 0.8, Sustain: 0.9, Release: 2.0}},
	{nome: "MS-20 Lead", g: "Korg", i: "MS-20", v: {OscMode: 0, Waveform: 0, FilterType: 7, Cutoff: 1500, Resonance: 0.8, FilterEnv: 0.4, Decay: 0.5, Sustain: 0.6, Release: 0.1, VoiceMode: 1, Analog: 0.6, VelAmp: 0, VelFilter: 0, HpCutoff: 150, HpRes: 0.3}},
	{nome: "MS-20 Bass", g: "Korg", i: "MS-20", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.2, FilterType: 7, Cutoff: 450, Resonance: 0.6, FilterEnv: 0.6, Decay: 0.3, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.6, VelAmp: 0, VelFilter: 0, FEnvOn: 1, FEnvDecay: 0.25, FEnvSustain: 0.1, FEnvRelease: 0.06}},
	{nome: "Polysix Pad", g: "Korg", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.3, LfoDest: 2, LfoRate: 0.5, LfoAmount: 0.3, FilterType: 9, Cutoff: 2200, Attack: 0.5, Sustain: 0.9, Release: 1.3, Analog: 0.4, VelAmp: 0, VelFilter: 0}},
	{nome: "Mono/Poly Unison", g: "Korg", v: {OscMode: 0, Waveform: 0, Unison: 3, FilterType: 9, Cutoff: 1300, Resonance: 0.4, FilterEnv: 0.5, Decay: 0.6, Sustain: 0.6, Release: 0.15, VoiceMode: 1, Analog: 0.6, VelAmp: 0, VelFilter: 0, UniDetune: 15}},
	{nome: "DW Digital Bell", g: "Korg", v: {OscMode: 11, Waveform: 0, Wavetable: 40, OscCtrl: 0.5, FilterType: 9, Cutoff: 5000, Decay: 2.0, Sustain: 0.3, Release: 1.5, Analog: 0.2}},
	{nome: "Wavestation Seq", g: "Korg", v: {OscMode: 12, Waveform: 4, Wavetable: 33, OscCtrl: 0.5, FilterType: 13, Cutoff: 6000, Attack: 0.3, Sustain: 0.9, Release: 2.0}},
	{nome: "MS-20 Scream", g: "Korg", i: "MS-20", v: {OscMode: 0, Waveform: 0, FilterType: 7, Cutoff: 900, Resonance: 0.9, FilterEnv: 0.5, Decay: 0.8, Sustain: 0.5, Release: 0.2, VoiceMode: 1, Osc2Level: 0.6, Osc2Waveform: 1, Osc2Pitch: 7, Analog: 0.6, VelAmp: 0, VelFilter: 0, HpCutoff: 300, HpRes: 0.5}},
	{nome: "VPM Bell", g: "Korg", v: {OscMode: 22, Waveform: 0, Wavetable: 6, OscCtrl: 0.55, FilterType: 1, Cutoff: 8000, Decay: 2.5, Sustain: 0.15, Release: 1.6}},
	{nome: "VPM Fold Bass", g: "Korg", v: {OscMode: 22, Waveform: 2, Wavetable: 0, OscCtrl: 0.6, FilterType: 2, Cutoff: 900, Resonance: 0.2, FilterEnv: 0.4, Decay: 0.35, Sustain: 0.4, Release: 0.08, VoiceMode: 1, Pitch: -12, FEnvOn: 1, FEnvDecay: 0.3, FEnvSustain: 0.2, FEnvRelease: 0.08}},
	{nome: "VPM Ring Lead", g: "Korg", v: {OscMode: 22, Waveform: 4, Wavetable: 9, OscCtrl: 0.5, FilterType: 13, Cutoff: 5000, Sustain: 0.8, Release: 0.2, VoiceMode: 2, Glide: 0.04, VibMode: 2, VibRate: 5.5, VibDepth: 10}},
	{nome: "PPG Wave", g: "PPG / Waldorf", i: "PPG WAVE", v: {OscMode: 11, Waveform: 1, Wavetable: 17, OscCtrl: 0.1, FilterType: 9, Cutoff: 3500, Resonance: 0.3, Decay: 1.5, Sustain: 0.5, Release: 1.0}},
	{nome: "PPG Glass", g: "PPG / Waldorf", i: "PPG WAVE", v: {OscMode: 11, Waveform: 2, Wavetable: 40, OscCtrl: 0.9, FilterType: 9, Cutoff: 5000, Decay: 2.0, Sustain: 0.3, Release: 1.5}},
	{nome: "Microwave Sweep", g: "PPG / Waldorf", v: {OscMode: 11, Waveform: 4, Wavetable: 49, LfoDest: 2, LfoRate: 0.2, LfoAmount: 0.4, FilterType: 10, Cutoff: 3000, Attack: 0.3, Sustain: 0.9, Release: 1.5}},
	{nome: "PPG Pad", g: "PPG / Waldorf", i: "PPG WAVE", v: {OscMode: 11, Waveform: 1, Wavetable: 25, OscCtrl: 0.4, FilterType: 9, Cutoff: 3000, Resonance: 0.2, Attack: 0.6, Sustain: 0.9, Release: 1.8, LfoDest: 2, LfoRate: 0.3, LfoAmount: 0.2}},
	{nome: "CZ Bass", g: "Casio", i: "CASIO CZ", v: {OscMode: 4, Waveform: 0, OscCtrl: 0.6, FilterOn: 0, Decay: 0.3, Sustain: 0.3, Release: 0.08, VoiceMode: 1, Pitch: -12}},
	{nome: "CZ Reso", g: "Casio", i: "CASIO CZ", v: {OscMode: 4, Waveform: 4, OscCtrl: 0.5, LfoDest: 2, LfoRate: 0.3, LfoAmount: 0.3, FilterOn: 0, Sustain: 0.8, Release: 0.4}},
	{nome: "VZ Metal", g: "Casio", i: "CASIO VZ", v: {OscMode: 14, Waveform: 1, Wavetable: 4, OscCtrl: 0.6, FilterOn: 0, Decay: 2.0, Sustain: 0.2, Release: 1.5}},
	{nome: "VZ Organ", g: "Casio", i: "CASIO VZ", v: {OscMode: 14, Waveform: 4, Wavetable: 0, OscCtrl: 0.4, FilterOn: 0, Sustain: 1.0, Release: 0.1}},
	{nome: "CZ Brass", g: "Casio", i: "CASIO CZ", v: {OscMode: 4, Waveform: 0, OscCtrl: 0.5, OscEnvAmount: 0.4, FilterOn: 0, Attack: 0.06, Decay: 0.6, Sustain: 0.7, Release: 0.25}},
	{nome: "VZ Bell", g: "Casio", i: "CASIO VZ", v: {OscMode: 14, Waveform: 0, Wavetable: 7, OscCtrl: 0.5, FilterOn: 0, Decay: 3.0, Sustain: 0.0, Release: 2.0}},
	{nome: "Lead Classic 95", g: "Clavia", v: {OscMode: 0, Waveform: 0, Unison: 1, FilterType: 1, Cutoff: 3000, Resonance: 0.25, FilterEnv: 0.3, Sustain: 0.8, Release: 0.15, VoiceMode: 2, Glide: 0.03, Analog: 0.3}},
	{nome: "Lead Pulse Bass", g: "Clavia", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.4, FilterType: 1, Cutoff: 600, FilterEnv: 0.5, Decay: 0.3, Sustain: 0.3, Release: 0.06, VoiceMode: 1, Pitch: -12, Analog: 0.3}},
	{nome: "VCS3 Drone", g: "Outros", v: {OscMode: 9, Waveform: 0, OscCtrl: 0.35, FilterType: 11, Cutoff: 1200, Resonance: 0.6, LfoDest: 0, LfoRate: 0.15, LfoAmount: 0.4, Attack: 1.0, Sustain: 1.0, Release: 3.0}},
	{nome: "Synthex Lead", g: "Outros", v: {OscMode: 0, Waveform: 2, OscCtrl: 0.4, Unison: 1, FilterType: 9, Cutoff: 2500, Resonance: 0.4, Sustain: 0.8, Release: 0.2, VoiceMode: 1, Glide: 0.03, Analog: 0.6, UniDetune: 8}},
	{nome: "Crumar Strings", g: "Outros", v: {OscMode: 15, Waveform: 0, OscCtrl: 0.7, FilterType: 0, Cutoff: 3500, Attack: 0.3, Sustain: 1.0, Release: 1.0}},
	{nome: "ESQ Digi Pad", g: "Outros", v: {OscMode: 1, Wavetable: 33, OscCtrl: 0.4, FilterType: 10, Cutoff: 2500, Attack: 0.6, Sustain: 0.9, Release: 1.5}},
	{nome: "VFX Choir", g: "Outros", v: {OscMode: 5, Waveform: 4, OscCtrl: 0.5, FilterType: 13, Cutoff: 6000, Attack: 0.5, Sustain: 1.0, Release: 1.5}},
	{nome: "Mirage Keys", g: "Outros", v: {OscMode: 11, Waveform: 0, Wavetable: 9, OscCtrl: 0.3, FilterType: 9, Cutoff: 1800, Decay: 1.5, Sustain: 0.4, Release: 0.6}},
	{nome: "K5 Additive Bell", g: "Outros", v: {OscMode: 5, Waveform: 3, OscCtrl: 0.6, FilterOn: 0, Decay: 3.0, Sustain: 0.0, Release: 2.0}},
	{nome: "K1 Vector Pad", g: "Outros", v: {OscMode: 12, Waveform: 2, Wavetable: 24, OscCtrl: 0.6, FilterType: 13, Cutoff: 7000, Attack: 0.5, Sustain: 0.9, Release: 2.0}},
	{nome: "Fairlight Choir", g: "Outros", v: {OscMode: 6, Waveform: 0, OscCtrl: 0.3, FilterType: 13, Cutoff: 5000, Attack: 0.3, Sustain: 1.0, Release: 1.5}},
	{nome: "Emulator Flute", g: "Outros", v: {OscMode: 7, Waveform: 2, OscCtrl: 0.4, FilterOn: 0, Attack: 0.05, Sustain: 1.0, Release: 0.3}},
	{nome: "Synclavier Bell", g: "Outros", v: {OscMode: 2, Waveform: 4, OscCtrl: 0.5, FilterOn: 0, Decay: 3.0, Sustain: 0.0, Release: 2.0}}
];
const var ORG_FACTORY = [
	{nome: "Organ Init", v: {}},
	{nome: "Jazz B3", v: {Drawbar1: 8, Drawbar2: 8, Drawbar3: 8, Drawbar4: 0, PercOn: 1, PercThird: 1, PercFast: 1}},
	{nome: "Gospel Full", v: {Drawbar1: 8, Drawbar2: 8, Drawbar3: 8, Drawbar4: 8, Drawbar5: 0, Drawbar6: 0, Drawbar7: 0, Drawbar8: 0, Drawbar9: 8, VibOn: 1, VibType: 5}},
	{nome: "Full Organ", v: {Drawbar1: 8, Drawbar2: 8, Drawbar3: 8, Drawbar4: 8, Drawbar5: 8, Drawbar6: 8, Drawbar7: 8, Drawbar8: 8, Drawbar9: 8}},
	{nome: "Soft Ballad", v: {Drawbar1: 8, Drawbar2: 3, Drawbar3: 8, Drawbar4: 0, VibOn: 1, VibType: 2}},
	{nome: "Rock Drive", v: {Drawbar1: 8, Drawbar2: 8, Drawbar3: 8, Drawbar4: 6, Drawbar5: 0, Drawbar6: 4, Drawbar7: 0, Drawbar8: 0, Drawbar9: 0, PercOn: 1, PercFast: 1}},
	{nome: "Vox Continental", v: {OrganModel: 1}},
	{nome: "Farfisa", v: {OrganModel: 2}},
	{nome: "Pipe Organ 1", v: {OrganModel: 3}},
	{nome: "Pipe Organ 2", v: {OrganModel: 4}}
];
const var SOUND_FILE = {syn: FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/synth-sons.json"),
	org: FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/orgao-sons.json")};
const var SOUND_USER = {syn: [], org: []};
inline function loadUserSounds()
{
	for (t in ["syn", "org"])
	{
		SOUND_USER[t].clear();
		local f = SOUND_FILE[t];
		if (isDefined(f) && f.isFile())
		{
			local o = f.loadAsObject();
			if (isDefined(o) && isDefined(o.lista)) for (e in o.lista) SOUND_USER[t].push(e);
		}
	}
}
loadUserSounds();
// amostras Nord da pasta NORD (catálogo do motor): vêm depois dos sons de fábrica e do usuário.
// Cada uma: {nome, cat, nord: caminho, v: {}} (v vazio = o synth da camada fica no Synth Init,
// que é o que toca se a amostra não abrir)
const var NORD_SMP = [];
// o que cada camada está tocando (vai junto no preset, no painel KVNames);
// synSmp = amostra Nord de cada camada do synth ("" = motor do synth)
// ver = versão do KV Stage que gravou o programa (desde a 0.18.8; os programas de antes não têm)
const var NAMES = {pnoA: "", pnoAPath: "", pnoB: "", pnoBPath: "", pnoBIdx: -1, syn: ["Synth Init", "Synth Init", "Synth Init", "Synth Init"], org: ["Organ Init", "Organ Init"],
	synIdx: [0, 0, 0, 0], orgIdx: [0, 0], synSmp: ["", "", "", ""], ver: Engine.getVersion(), arpv: []};
// as 12 vagas de desenho do arpejo de cada camada do synth ([] = vaga vazia), gravadas com o programa
inline function arpVagasVazias()
{
	local o = [];
	local l = 0;
	local i = 0;
	for (l = 0; l < 4; l++)
	{
		o.push([]);
		for (i = 0; i < 12; i++) o[l].push([]);
	}
	return o;
}
NAMES.arpv = arpVagasVazias();
// versão gravada no programa que acabou de abrir ("" = programa de antes da 0.18.8)
const var PRESET_VER = {lida: ""};
// true quando a versão a ("0.18.8") é mais nova que b
inline function verMaisNova(a, b)
{
	local pa = a.split(".");
	local pb = b.split(".");
	local i = 0;
	local x = 0;
	local y = 0;
	for (i = 0; i < 3; i++)
	{
		x = i < pa.length ? parseInt(pa[i]) : 0;
		y = i < pb.length ? parseInt(pb[i]) : 0;
		if (x != y) return x > y;
	}
	return false;
}
// aviso para a tela quando o programa foi gravado numa versão mais nova que esta
inline function presetVerAviso()
{
	if (PRESET_VER.lida != "" && verMaisNova(PRESET_VER.lida, Engine.getVersion()))
		return "gravado na versao " + PRESET_VER.lida + ": atualize o KV Stage";
	return "";
}
const var KVNames = Content.addPanel("KVNames", 0, 0);
KVNames.setPosition(0, 0, 1, 1);
KVNames.set("visible", false);
KVNames.set("saveInPreset", true);
inline function saveNames() { KVNames.setValue(NAMES); }
const var ABERTO = {pnoA: "", pnoB: "", smp: ["", "", "", ""]};
// arquivo do piano da camada A que vai com o programa ("" = piano modelado ou nenhum)
inline function pianoPathSet(path)
{
	NAMES.pnoAPath = path;
	saveNames();
}
inline function soundList(t) { return t == "syn" ? SYN_FACTORY : ORG_FACTORY; }
inline function soundCount(t) { return soundList(t).length + SOUND_USER[t].length + (t == "syn" ? NORD_SMP.length : 0); }
inline function soundAt(t, i)
{
	local nf = soundList(t).length;
	local nu = SOUND_USER[t].length;
	if (i < nf) return soundList(t)[i];
	if (i < nf + nu) return SOUND_USER[t][i - nf];
	return NORD_SMP[i - nf - nu];
}
// biblioteca de onde vem o som i: Fábrica, Meus sons ou a categoria da amostra da pasta NORD
inline function soundGroup(t, i)
{
	local nf = soundList(t).length;
	local nu = SOUND_USER[t].length;
	if (i < nf) return isDefined(soundList(t)[i].g) ? soundList(t)[i].g : "Fábrica";
	if (i < nf + nu) return "Meus sons";
	local c = NORD_SMP[i - nf - nu].cat;
	return (isDefined(c) && c != "") ? "Nord " + c : "Nord";
}
// posição do som "nome" na lista (cur se ele ainda está lá; senão procura pelo nome; com cur -1,
// -1 quando não tem). A lista de
// fábrica cresce com as versões, então o número gravado num programa antigo pode ter mudado.
inline function soundFind(t, nome, cur)
{
	local n = soundCount(t);
	local i = 0;
	if (cur >= 0 && cur < n && soundAt(t, cur).nome == nome) return cur;
	for (i = 0; i < n; i++) if (soundAt(t, i).nome == nome) return i;
	if (cur < 0) return -1; // só procurando: não achou
	return cur < n ? cur : 0;
}
// amostra Nord na camada l do synth ("" = volta para o motor do synth)
inline function synSample(l, path)
{
	if (NAMES.synSmp[l] == path) return;
	NAMES.synSmp[l] = path;
	if (!NORD_IMPORT.on) ABERTO.smp[l] = path;
	kvSend("SL" + (l + 1) + "|" + path);
}

inline function setBtn(id, v)
{
	Content.getComponent(id).setValue(v);
	if (isDefined(LED_OF[id])) Content.getComponent(LED_OF[id]).setValue(v);
}

// telas: o que toca em cada seção / camada
inline function onLayers(s)
{
	local t = "";
	local j = 0;
	for (j = 0; j < LAYERS[s].length; j++)
		if (kvGet(s + "Layer" + LAYER_ABC[j] + "On") > 0.5) t += (t == "" ? "" : " ") + LAYER_ABC[j];
	return t == "" ? "nenhuma" : t;
}
inline function layerNames(s, arr)
{
	local t = "";
	local j = 0;
	// seção desligada não toca: não mostra nome
	if (kvGet(s + "On") < 0.5) return "– – –";
	for (j = 0; j < arr.length; j++)
		if (kvGet(s + "Layer" + LAYER_ABC[j] + "On") > 0.5 && arr[j] != "") t += (t == "" ? "" : " + ") + arr[j];
	return t == "" ? "– – –" : t;
}
inline function updateScreens()
{
	kvTela("Screen_1_L3", "Piano: " + layerNames("Piano", [NAMES.pnoA, NAMES.pnoB]));
	kvTela("Screen_1_L4", "Synth: " + layerNames("Synth", NAMES.syn));
	kvTela("Screen_1_L5", "Organ: " + layerNames("Organ", NAMES.org));
	local ls = LAYER.syn;
	kvTela("Screen_3_L1", "<  " + NAMES.syn[ls] + "  >");
	kvTela("Screen_3_L3", "<  " + soundGroup("syn", NAMES.synIdx[ls]) + "  >   " + LAYER_ABC[ls] + "  " + fmtNum(NAMES.synIdx[ls] + 1, 0) + "/" + fmtNum(soundCount("syn"), 0));
	kvTela("Screen_3_L4", "Ligadas: " + onLayers("Synth"));
	local lo = LAYER.org;
	local db = "";
	for (k = 1; k <= 9; k++) db += fmtNum(Math.round(kvGet("Drawbar" + k)), 0);
	kvTela("Screen_4_L1", "<  " + NAMES.org[lo] + "  >");
	kvTela("Screen_4_L2", "<  " + LISTS.model[Math.round(kvGet("OrganModel"))] + " " + db + "  >");
	kvTela("Screen_4_L3", "Camada " + LAYER_ABC[lo] + "   " + fmtNum(NAMES.orgIdx[lo] + 1, 0) + " / " + fmtNum(soundCount("org"), 0));
}

// painel volta a mostrar a camada escolhida
inline function syncSynthPanel()
{
	local m = Math.round(kvGet("ArpMode"));
	arpOn = m > 0;
	if (m == 5) arpMode = 1;
	else if (m == 6) arpMode = 2;
	else if (m > 0) { arpMode = 0; arpDir = m < 5 ? m - 1 : m - 3; }
	local vm = Math.round(kvGet("VibMode"));
	if (vm > 0) vibSel = vm;
	setBtn("Btn_17", arpOn ? 1 : 0);
	setBtn("Btn_19", vm > 0 ? 1 : 0);
	setBtn("Btn_22", kvGet("FilterOn"));
	refreshDisplays();
	showFmName();
}
inline function syncOrganPanel()
{
	for (k = 1; k <= 9; k++) Content.getComponent("Drawbar_" + k).setValue(kvGet("Drawbar" + k));
	setBtn("Btn_23", kvGet("PercOn"));
	setBtn("Btn_24", kvGet("VibOn"));
	refreshDisplays();
}
inline function selectLayer(s, l)
{
	local arr = LAYERS[s];
	local j = 0;
	for (j = 0; j < arr.length; j++) setBtn(arr[j].sel, j == l ? 1 : 0);
	if (s == "Piano") { LAYER.pno = l; if (isDefined(HOOK.pianoLayer)) HOOK.pianoLayer(); }
	else if (s == "Synth") { LAYER.syn = l; syncSynthPanel(); }
	else { LAYER.org = l; syncOrganPanel(); }
	updateScreens();
}
inline function applySound(t, i)
{
	local snd = soundAt(t, i);
	local keys = t == "syn" ? SYN_LAYER_P : ORG_LAYER_P;
	KV_BULK.on = true;
	for (n in keys) kvSet(n, isDefined(snd.v[n]) ? snd.v[n] : KVP_RANGE[KVP[n]][2]);
	KV_BULK.on = false;
	KVState.setValue(kvValues);
	if (t == "syn")
	{
		synSample(LAYER.syn, isDefined(snd.nord) ? snd.nord : "");
		// o som de um instrumento (i) abre o EDITAR na página dele (Voyager, Sub 37...)
		if (isDefined(snd.i) && isDefined(HOOK.synInst)) HOOK.synInst(snd.i);
		NAMES.syn[LAYER.syn] = snd.nome; NAMES.synIdx[LAYER.syn] = i; syncSynthPanel();
	}
	else { NAMES.org[LAYER.org] = snd.nome; NAMES.orgIdx[LAYER.org] = i; syncOrganPanel(); }
	saveNames();
	updateScreens();
}
inline function soundStep(t, dir)
{
	local cur = t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org];
	local n = soundCount(t);
	applySound(t, (cur + dir + n) % n);
}
// GRAVAR SOM / APAGAR SOM (no EDITAR do synth e do órgão)
// a lista dos sons mudou de tamanho: cada camada acha o seu som de novo pelo nome (as amostras
// Nord e os sons depois do que foi apagado mudam de posição)
inline function soundReindex(t)
{
	local l = 0;
	if (t == "syn") for (l = 0; l < NAMES.synIdx.length && l < NAMES.syn.length; l++) NAMES.synIdx[l] = soundFind("syn", NAMES.syn[l], NAMES.synIdx[l]);
	else for (l = 0; l < NAMES.orgIdx.length && l < NAMES.org.length; l++) NAMES.orgIdx[l] = soundFind("org", NAMES.org[l], NAMES.orgIdx[l]);
}
// "Meu synth N" com o primeiro N que ninguém usa (depois de apagar um, o número não repete)
inline function userSoundName(t)
{
	local base = t == "syn" ? "Meu synth " : "Meu orgao ";
	local n = SOUND_USER[t].length + 1;
	local usado = true;
	while (usado)
	{
		usado = false;
		for (x in SOUND_USER[t]) if (x.nome == base + fmtNum(n, 0)) usado = true;
		if (usado) n += 1;
	}
	return base + fmtNum(n, 0);
}
// devolve false se o arquivo não gravou (o som fica fora da lista, como estava)
inline function saveUserSound(t)
{
	local keys = t == "syn" ? SYN_LAYER_P : ORG_LAYER_P;
	local v = {};
	for (n in keys) v[n] = kvGet(n);
	local nome = userSoundName(t);
	local snd = {nome: nome, v: v};
	// o instrumento do EDITAR vai junto (volta na mesma página ao escolher o som)
	if (t == "syn" && isDefined(HOOK.synInstName) && HOOK.synInstName() != "") snd.i = HOOK.synInstName();
	SOUND_USER[t].push(snd);
	if (!SOUND_FILE[t].writeObject({lista: SOUND_USER[t]}))
	{
		SOUND_USER[t].removeElement(SOUND_USER[t].length - 1);
		return false;
	}
	soundReindex(t);
	local i = soundList(t).length + SOUND_USER[t].length - 1;
	if (t == "syn") { synSample(LAYER.syn, ""); NAMES.syn[LAYER.syn] = nome; NAMES.synIdx[LAYER.syn] = i; }
	else { NAMES.org[LAYER.org] = nome; NAMES.orgIdx[LAYER.org] = i; }
	saveNames();
	updateScreens();
	return true;
}
// "apagou", "fabrica" (sons de fábrica e amostras Nord não se apagam) ou "disco" (não gravou)
inline function deleteUserSound(t)
{
	local cur = t == "syn" ? NAMES.synIdx[LAYER.syn] : NAMES.orgIdx[LAYER.org];
	local u = cur - soundList(t).length;
	if (u < 0 || u >= SOUND_USER[t].length) return "fabrica";
	local tirado = SOUND_USER[t][u];
	SOUND_USER[t].removeElement(u);
	if (!SOUND_FILE[t].writeObject({lista: SOUND_USER[t]}))
	{
		SOUND_USER[t].insert(u, tirado);
		return "disco";
	}
	soundReindex(t);
	applySound(t, 0);
	return "apagou";
}

inline function layerGain(s, l, v) { kvSet(s + "Layer" + LAYER_ABC[l] + "Gain", v * 1.4); }
inline function layerOn(s, l, v) { kvSet(s + "Layer" + LAYER_ABC[l] + "On", v > 0.5 ? 1 : 0); updateScreens(); }

// cada controle: id -> função que recebe o valor
const var CONTROL = {};

inline function onControl(component, value)
{
	local id = component.get("id");
	if (isDefined(LED_OF[id])) Content.getComponent(LED_OF[id]).setValue(value);
	local f = CONTROL[id];
	if (isDefined(f)) f(value);
	if (id.indexOf("Drawbar_") == 0) updateScreens();
}

// (funções com estado: HISE não captura variáveis em laço, então cada uma é escrita à parte)
CONTROL["Piano_OnOff"] = function(v) { applySection("Piano"); updateScreens(); };
CONTROL["Synth_OnOff"] = function(v) { applySection("Synth"); updateScreens(); };
CONTROL["Organ_OnOff"] = function(v) { applySection("Organ"); updateScreens(); };
CONTROL["Btn_ON_OFF_1"] = function(v) { layerOn("Piano", 0, v); };
CONTROL["Btn_ON_OFF_2"] = function(v) { layerOn("Piano", 1, v); };
CONTROL["Btn_ON_OFF_3"] = function(v) { layerOn("Synth", 0, v); };
CONTROL["Btn_ON_OFF_4"] = function(v) { layerOn("Synth", 1, v); };
CONTROL["Btn_ON_OFF_5"] = function(v) { layerOn("Synth", 2, v); };
CONTROL["Btn_ON_OFF_8"] = function(v) { layerOn("Synth", 3, v); };
CONTROL["Btn_ON_OFF_6"] = function(v) { layerOn("Organ", 0, v); };
CONTROL["Btn_ON_OFF_7"] = function(v) { layerOn("Organ", 1, v); };
CONTROL["Fader_1"] = function(v) { layerGain("Piano", 0, v); };
CONTROL["Fader_2"] = function(v) { layerGain("Piano", 1, v); };
CONTROL["Fader_3"] = function(v) { layerGain("Synth", 0, v); };
CONTROL["Fader_4"] = function(v) { layerGain("Synth", 1, v); };
CONTROL["Fader_5"] = function(v) { layerGain("Synth", 2, v); };
CONTROL["Fader_8"] = function(v) { layerGain("Synth", 3, v); };
CONTROL["Fader_6"] = function(v) { layerGain("Organ", 0, v); };
CONTROL["Fader_7"] = function(v) { layerGain("Organ", 1, v); };
CONTROL["Btn_SELECT_1"] = function(v) { selectLayer("Piano", 0); };
CONTROL["Btn_SELECT_2"] = function(v) { selectLayer("Piano", 1); };
CONTROL["Btn_SELECT_3"] = function(v) { selectLayer("Synth", 0); };
CONTROL["Btn_SELECT_4"] = function(v) { selectLayer("Synth", 1); };
CONTROL["Btn_SELECT_5"] = function(v) { selectLayer("Synth", 2); };
CONTROL["Btn_SELECT_8"] = function(v) { selectLayer("Synth", 3); };
CONTROL["Btn_SELECT_6"] = function(v) { selectLayer("Organ", 0); };
CONTROL["Btn_SELECT_7"] = function(v) { selectLayer("Organ", 1); };
// SOLO: só as seções em solo soam
inline function applySolo()
{
	local m = 0;
	if (Content.getComponent("Piano_Solo").getValue() > 0.5) m += 1;
	if (Content.getComponent("Synth_Solo").getValue() > 0.5) m += 2;
	if (Content.getComponent("Organ_Solo").getValue() > 0.5) m += 4;
	kvSet("SoloMask", m);
}
CONTROL["Piano_Solo"] = function(v) { applySolo(); };
CONTROL["Synth_Solo"] = function(v) { applySolo(); };
CONTROL["Organ_Solo"] = function(v) { applySolo(); };
// TRANSPOSE (– / +), M. EFX, PANIC, TAP do tempo, EFFECTS ON/OFF, KB HOLD, ENVELOPE dos osciladores
inline function showTranspose()
{
	local t = Math.round(kvGet("Transpose"));
	Content.getComponent("Disp_1").set("text", (t > 0 ? "+" : "") + fmtNum(t, 0));
}
CONTROL["Btn_1"] = function(v) { if (v > 0.5) { kvSet("Transpose", kvGet("Transpose") - 1); showTranspose(); } };
CONTROL["Btn_2"] = function(v) { if (v > 0.5) { kvSet("Transpose", kvGet("Transpose") + 1); showTranspose(); } };
CONTROL["Btn_3"] = function(v) { kvSet("MasterFxOn", v); };
CONTROL["Btn_4"] = function(v) { if (v > 0.5) { kvSet("Panic", (kvGet("Panic") + 1) % 1000); kvTela("Screen_1_L6", "PANIC: todas as notas soltas"); } };
const var tapTimes = [];
CONTROL["Btn_5"] = function(v)
{
	if (v < 0.5) return;
	var now = Engine.getUptime();
	if (tapTimes.length > 0 && now - tapTimes[tapTimes.length - 1] > 2.0) tapTimes.clear();
	tapTimes.push(now);
	if (tapTimes.length > 4) tapTimes.removeElement(0);
	if (tapTimes.length >= 2)
	{
		var bpm = 60.0 * (tapTimes.length - 1) / (tapTimes[tapTimes.length - 1] - tapTimes[0]);
		kvSet("TempoBpm", Math.round(bpm));
		showDisp("Disp_3");
	}
};
CONTROL["Btn_27"] = function(v) { kvSet("EffectsOn", v); };
CONTROL["Btn_18"] = function(v) { kvSet("ArpHold", v); };
CONTROL["Btn_20"] = function(v) { kvSet("OscEnvOn", v); };
CONTROL["Piano_Pan"] = function(v) { kvSet("PianoPan", v * 2 - 1); };
CONTROL["Synth_Pan"] = function(v) { kvSet("SynthPan", v * 2 - 1); };
CONTROL["Organ_Pan"] = function(v) { kvSet("OrganPan", v * 2 - 1); };
CONTROL["MasterLevel"] = function(v) { kvSet("MasterGain", v * 1.5); };

inline function showOct(s)
{
	local o = Math.round(kvGet(s + "Octave"));
	Content.getComponent(SECTION[s].oct).set("text", "OCT:" + (o > 0 ? "+" : "") + fmtNum(o, 0));
}
inline function octStep(s, dir)
{
	kvSet(s + "Octave", Math.range(kvGet(s + "Octave") + dir, -2, 2));
	showOct(s);
}
CONTROL["Btn_OctDown_1"] = function(v) { if (v > 0.5) octStep("Piano", -1); };
CONTROL["Btn_OctUp_1"] = function(v) { if (v > 0.5) octStep("Piano", 1); };
CONTROL["Btn_OctDown_2"] = function(v) { if (v > 0.5) octStep("Synth", -1); };
CONTROL["Btn_OctUp_2"] = function(v) { if (v > 0.5) octStep("Synth", 1); };
CONTROL["Btn_OctDown_3"] = function(v) { if (v > 0.5) octStep("Organ", -1); };
CONTROL["Btn_OctUp_3"] = function(v) { if (v > 0.5) octStep("Organ", 1); };

// órgão
for (k = 1; k <= 9; k++) Content.getComponent("Drawbar_" + k).set("saveInPreset", false);
CONTROL["Drawbar_1"] = function(v) { kvSet("Drawbar1", v); };
CONTROL["Drawbar_2"] = function(v) { kvSet("Drawbar2", v); };
CONTROL["Drawbar_3"] = function(v) { kvSet("Drawbar3", v); };
CONTROL["Drawbar_4"] = function(v) { kvSet("Drawbar4", v); };
CONTROL["Drawbar_5"] = function(v) { kvSet("Drawbar5", v); };
CONTROL["Drawbar_6"] = function(v) { kvSet("Drawbar6", v); };
CONTROL["Drawbar_7"] = function(v) { kvSet("Drawbar7", v); };
CONTROL["Drawbar_8"] = function(v) { kvSet("Drawbar8", v); };
CONTROL["Drawbar_9"] = function(v) { kvSet("Drawbar9", v); };
CONTROL["Btn_23"] = function(v) { kvSet("PercOn", v); };
CONTROL["Btn_24"] = function(v) { kvSet("VibOn", v); };
CONTROL["Btn_25"] = function(v) { kvSet("RotaryOn", v); };
CONTROL["Btn_26"] = function(v)
{
	kvSet("RotaryFast", v);
	Content.getComponent("Led_33").setValue(1 - v);
	Content.getComponent("Led_34").setValue(v);
};

// synth
CONTROL["Btn_22"] = function(v) { kvSet("FilterOn", v); };
CONTROL["Btn_19"] = function(v) { applyVib(); };
CONTROL["Btn_17"] = function(v) { arpOn = v > 0.5; applyArp(); };
CONTROL["Btn_16"] = function(v) { envPage = v > 0.5; for (id in ENV_PAGE) showDisp(id); };
CONTROL["Btn_21"] = function(v) { Content.getComponent("Btn_16").setValue(v); envPage = v > 0.5; for (id in ENV_PAGE) showDisp(id); };

// ---------- coluna de efeitos ----------
const var FX_KNOB = {
	"Mod1_Rate": {k: "Mod1Rate", curve: 0},
	"Mod1_Amount": {k: "Mod1Amount", curve: 1},
	"Mod2_Rate": {k: "Mod2Rate", curve: 0},
	"Mod2_Amount": {k: "Mod2Amount", curve: 1},
	"AmpEq_Drive": {k: "Drive", curve: 1},
	"AmpEq_Bass": {k: "Bass", curve: 1},
	"AmpEq_Mid": {k: "Mid", curve: 1},
	"AmpEq_Treble": {k: "Treble", curve: 1},
	"Comp_Amount": {k: "CompAmount", curve: 1},
	"Delay_Time": {k: "DelayTime", curve: 0},
	"Delay_Feedb": {k: "DelayFeedback", curve: 1},
	"Delay_Mix": {k: "DelayMix", curve: 1},
	"Reverb_Mix": {k: "ReverbMix", curve: 1}
};
const var FX_BUTTON = {"Mod1_OnOff": "Mod1On", "Mod2_OnOff": "Mod2On", "AmpEq_OnOff": "AmpOn", "Comp_OnOff": "CompOn", "Delay_OnOff": "DelayOn", "Reverb_OnOff": "ReverbOn"};
const var FX_LED = {"Mod1_OnOff": "Mod1_Led", "Mod2_OnOff": "Mod2_Led", "AmpEq_OnOff": "AmpEq_Led", "Comp_OnOff": "Comp_Led", "Delay_OnOff": "Delay_Led", "Reverb_OnOff": "Reverb_Led"};
const var FOCUS = ["Focus_Master", "Focus_Piano", "Focus_Synth", "Focus_Organ"];

inline function onFxKnob(component, value)
{
	local e = FX_KNOB[component.get("id")];
	local name = fxKey(e.k);
	kvSet(name, fromNorm(e, value, KVP_RANGE[KVP[name]]));
}
// TONE do reverb: escuro / normal / claro
inline function onReverbTone(component, value)
{
	kvSet(fxKey("ReverbColor"), value < 0.33 ? 2 : (value > 0.66 ? 1 : 0));
}
inline function onFxButton(component, value)
{
	local id = component.get("id");
	Content.getComponent(FX_LED[id]).setValue(value);
	kvSet(fxKey(FX_BUTTON[id]), value);
}

// mostra na coluna os valores da cadeia em foco
inline function refreshFx()
{
	for (id in FX_KNOB)
	{
		local e = FX_KNOB[id];
		local name = fxKey(e.k);
		Content.getComponent(id).setValue(toNorm(e, kvGet(name), KVP_RANGE[KVP[name]]));
	}
	local c = kvGet(fxKey("ReverbColor"));
	Content.getComponent("Reverb_Tone").setValue(c == 2 ? 0.15 : (c == 1 ? 0.85 : 0.5));
	for (id in FX_BUTTON)
	{
		local on = kvGet(fxKey(FX_BUTTON[id]));
		Content.getComponent(id).setValue(on);
		Content.getComponent(FX_LED[id]).setValue(on);
	}
	for (id in DISP) if (isDefined(DISP[id].fx)) showDisp(id);
	showDisp("Disp_58");
	showDisp("Disp_51");
}

inline function onFocus(component, value)
{
	local id = component.get("id");
	focus = FOCUS.indexOf(id);
	for (f in FOCUS)
	{
		Content.getComponent(f).setValue(f == id ? 1 : 0);
		Content.getComponent(f + "_Led").setValue(f == id ? 1 : 0);
	}
	refreshFx();
}

for (id in FX_KNOB) { Content.getComponent(id).set("saveInPreset", false); Content.getComponent(id).setControlCallback(onFxKnob); }
Content.getComponent("Reverb_Tone").set("saveInPreset", false);
Content.getComponent("Reverb_Tone").setControlCallback(onReverbTone);
for (id in FX_BUTTON) Content.getComponent(id).setControlCallback(onFxButton);
for (f in FOCUS) Content.getComponent(f).setControlCallback(onFocus);

// TAP do delay: tempo entre os dois últimos toques
reg lastTap = 0.0;
inline function onTap(component, value)
{
	if (value < 0.5) return;
	local now = Engine.getUptime();
	local dt = now - lastTap;
	lastTap = now;
	if (dt > 0.05 && dt < 2.0) { kvSet(fxKey("DelayTime"), dt * 1000); refreshFx(); }
}
Content.getComponent("Delay_Tap").set("isMomentary", true);
Content.getComponent("Delay_Tap").setControlCallback(onTap);

// ---------- piano: escolha pela biblioteca (botões SAVE/+ e DEL/– do piano) ----------
const var PIANOS = [];
reg pianoIndex = -1;
// pianos elétricos modelados (sem arquivo): vêm primeiro na lista
const var MODELS = [
	{nome: "Rhodes Mk1 Stage", cat: "EP modelado", model: 1, path: ""},
	{nome: "Rhodes Suitcase", cat: "EP modelado", model: 2, path: ""},
	{nome: "Wurlitzer 200A", cat: "EP modelado", model: 3, path: ""},
	{nome: "Clavinet D6", cat: "EP modelado", model: 4, path: ""},
	{nome: "Yamaha CP-70", cat: "EP modelado", model: 5, path: ""},
	{nome: "Yamaha CP-80", cat: "EP modelado", model: 6, path: ""},
	{nome: "Hohner Pianet T", cat: "EP modelado", model: 7, path: ""},
	{nome: "Piano de cauda", cat: "Piano modelado", model: 8, path: ""},
	{nome: "Piano de armario", cat: "Piano modelado", model: 9, path: ""},
	{nome: "RMI Electra-Piano", cat: "Eletronico modelado", model: 10, path: ""},
	{nome: "Yamaha CP-30", cat: "Eletronico modelado", model: 11, path: ""},
	{nome: "Roland EP-30", cat: "Eletronico modelado", model: 12, path: ""}
];
// pasta dos pianos escolhida no botão PASTA NORD (fica salva em kvnord\pasta-pianos.txt);
// sem ela, usa a lista do kv-biblioteca
const var PIANO_DIR_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/pasta-pianos.txt");
inline function scanPianoDir(dir)
{
	for (w in ["*.npno", "*.sfz"])
		for (f in FileSystem.findFiles(dir, w, true))
			PIANOS.push({nome: f.toString(1), cat: "Nord", model: 0, path: f.toString(0).replace("\\", "/")});
}
// catálogo da pasta NORD que o motor grava (pianos, amostras e programas, inclusive o que está
// dentro de backups .ns4b e pacotes .ns4pbundle; ver nordlib.rs)
const var CATALOG_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/catalogo.json");
const var CAT = {pasta: "", token: "", lendo: false, programas: [], pacotes: [], erros: []};
const var NPROG = {i: 0};
inline function baseName(path)
{
	local n = path.substring(path.lastIndexOf("/") + 1, path.length);
	return n.lastIndexOf(".") > 0 ? n.substring(0, n.lastIndexOf(".")) : n;
}
// o que o programa Nord usa (para a tela do SETTINGS)
inline function nordProgramText(p)
{
	local t = "";
	local i = 0;
	for (i = 0; i < p.pianos.length; i++) if (p.pianos[i] != "") t += (t == "" ? "" : ", ") + baseName(p.pianos[i]);
	for (i = 0; i < p.amostras.length; i++) if (p.amostras[i] != "") t += (t == "" ? "" : ", ") + baseName(p.amostras[i]);
	if (p.faltando.length > 0) t += (t == "" ? "" : "  |  ") + "na pasta não tem: " + p.faltando.join(", ") + " (usa o modelo)";
	if (t == "") t = "sem lista de timbres (só o que o programa liga)";
	return t;
}
inline function loadCatalog()
{
	CAT.programas.clear();
	CAT.pacotes.clear();
	CAT.erros.clear();
	if (!isDefined(CATALOG_FILE) || !CATALOG_FILE.isFile()) return false;
	local c = CATALOG_FILE.loadAsObject();
	if (!isDefined(c) || !isDefined(c.pianos)) return false;
	CAT.pasta = c.pasta;
	for (p in c.pianos) PIANOS.push({nome: p.nome, cat: p.cat, model: 0, path: p.path});
	for (a in c.amostras) NORD_SMP.push({nome: a.nome, cat: a.cat, nord: a.path, v: {}});
	for (p in c.programas) CAT.programas.push(p);
	for (p in c.pacotes) CAT.pacotes.push(p);
	for (e in c.erros) CAT.erros.push(e);
	return PIANOS.length > MODELS.length || NORD_SMP.length > 0 || CAT.programas.length > 0;
}
inline function loadLibrary()
{
	PIANOS.clear();
	for (m in MODELS) PIANOS.push(m);
	NORD_SMP.clear();
	if (loadCatalog()) return;
	// sem catálogo (pasta ainda não lida): a pasta escolhida ou a lista do kv-biblioteca
	if (isDefined(PIANO_DIR_FILE) && PIANO_DIR_FILE.isFile())
	{
		local d = FileSystem.fromAbsolutePath(PIANO_DIR_FILE.loadAsString().trim());
		if (isDefined(d) && d.isDirectory()) { scanPianoDir(d); return; }
	}
	local f = FileSystem.fromAbsolutePath(KV_ROOT + "/Biblioteca/biblioteca.json");
	if (!isDefined(f) || !f.isFile()) return;
	local lib = f.loadAsObject();
	local base = lib.pasta.replace("\\", "/");
	for (it in lib.itens)
		if (it.destino == "Piano" && (it.formato.indexOf(".npno") != -1 || it.formato.indexOf(".sfz") != -1))
			PIANOS.push({nome: it.nome, cat: it.categoria, model: 0, path: base + "/" + it.caminho});
}
loadLibrary();

// gravações que dão voz aos pianos elétricos (como no Keyscape: o som é a gravação,
// os ajustes do EDITAR moldam). Procura na biblioteca pelo nome, na ordem de preferência.
// Índice = modelo (4 = Clavinet, que só toca a gravação com o REALISMO ligado). Sem gravação,
// toca o modelo físico.
const var EP_FILE = ["", "", "", "", "", "", ""];
const var EP_KEYS = [[], ["deep timbre", "mk i", "mk1", "ep1"], ["ideal timbre", "suitcase", "ep2"], ["wurlitzer 2", "wurlitzer", "wurli"], ["clavinet d6", "clavinet"],
	["cp70", "cp-70", "cp 70"], ["egrand 3 sml", "cp80", "cp-80", "cp 80", "egrand", "electric grand", "e-grand"]];
// nomes que não servem para o modelo (o "EGrand" genérico do CP-80 não pode pegar um CP-70)
const var EP_SKIP = [[], [], [], [], [], [], ["cp70", "cp-70", "cp 70"]];
inline function epNameOk(m, nome)
{
	for (sk in EP_SKIP[m]) if (nome.indexOf(sk) != -1) return false;
	return true;
}
inline function findEpFiles()
{
	local m = 1;
	for (m = 1; m <= 6; m++) EP_FILE[m] = "";
	for (m = 1; m <= 6; m++)
	{
		for (k in EP_KEYS[m])
		{
			if (EP_FILE[m] != "") break;
			for (p in PIANOS)
				if (p.model == 0 && (p.path.indexOf(".npno") != -1 || (m >= 5 && p.path.indexOf(".sfz") != -1)) && p.nome.toLowerCase().indexOf(k) != -1 && epNameOk(m, p.nome.toLowerCase())) { EP_FILE[m] = p.path; break; }
		}
	}
	// CP-80 sem gravação Nord: as gravações livres do Greg Sullivan (SFZ + FLAC), se estiverem
	// em C:\KV\KVStage\CP80 (github.com/sfzinstruments/GregSullivan.E-Pianos, pasta CP80)
	local cp = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/CP80/CP80.sfz");
	if (EP_FILE[6] == "" && isDefined(cp) && cp.isFile()) EP_FILE[6] = cp.toString(0).replace("\\", "/");
}
findEpFiles();



inline function showPiano(name, cat)
{
	kvTela("Screen_2_L1", "<  " + cat + "  >");
	kvTela("Screen_2_L2", "<  " + name + "  >");
	if (LAYER.pno == 0) NAMES.pnoA = name;
	else NAMES.pnoB = name;
	saveNames();
	updateScreens();
}

// o último piano da camada A fica em kvnord\piano-a.txt (piano.txt guarda só o último pedido,
// que pode ser de outra coisa) e abre de novo quando o KV Stage abre
// (ABERTO = o último arquivo pedido ao motor em cada lugar: ao trocar de programa, o que já está
// aberto não é lido de novo do disco)
const var PIANO_A_FILE = FileSystem.fromAbsolutePath(KV_ROOT + "/KVStage/kvnord/piano-a.txt");
inline function loadPianoPath(path)
{
	if (!NORD_IMPORT.on)
	{
		PIANO_A_FILE.writeString(path);
		ABERTO.pnoA = path;
	}
	kvSend(path);
	pianoPathSet(path);
}
// abre as gravações, uma de cada vez (o motor lê o pedido em piano.txt)
reg epLoadStep = 0;
const var EpLoadTimer = Engine.createTimerObject();
EpLoadTimer.setTimerCallback(function()
{
	epLoadStep = epLoadStep + 1;
	if (epLoadStep > 6) { this.stopTimer(); return; }
	if (EP_FILE[epLoadStep] == "") return;
	kvSend("EP" + epLoadStep + "|" + EP_FILE[epLoadStep]);
});
EpLoadTimer.startTimer(1500);

