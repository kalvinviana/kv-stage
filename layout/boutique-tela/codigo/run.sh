S=${1:-../../../hise/Scripts}
A='"Cutoff":1200,"Resonance":0.35,"FilterType":1,"OscCtrl":0.35,"Decay":0.6,"Sustain":0.6,"Release":0.4,"Attack":0.005,"Osc2Level":0.5,"Osc2Waveform":1,"Osc2Pitch":-12,"Osc2Detune":7,"SubLevel":0.3,"FilterEnv":0.45,"FilterDrive":0.2,"VelFilter":0.25,"VelAmp":0.5,"FEnvAttack":0.01,"FEnvDecay":0.8,"FEnvSustain":0.2,"FEnvRelease":0.5,"Unison":2'
node sim.js $S ${2:-..}/1-analog.png 2 "{$A}" &&
node sim.js $S ${2:-..}/2-fm4.png 2 '{"OscMode":8,"Wavetable":12,"Waveform":1,"OscCtrl":0.4,"Fm4Op1Level":0.99,"Fm4Op2Level":0.72,"Fm4Op3Level":0.85,"Fm4Op4Level":0.64,"Fm4Op2Ratio":2,"Fm4Op3Ratio":3,"Fm4Op4Ratio":4,"Fm4Op1Decay":1.2,"Fm4Op1Sustain":0.7,"Fm4Op2Decay":0.4,"Fm4Op3Attack":0.005,"Fm4Op3Decay":2,"Fm4Op3Sustain":0.6,"Fm4Op4Decay":0.15,"Fm4Feedback":0.3,"@op":2}' &&
node sim.js $S ${2:-..}/3-wave.png 2 '{"OscMode":1,"OscCtrl":0.4,"OscEnvAmount":0.5,"LfoDest":2,"LfoRate":0.3,"LfoAmount":0.4}' &&
node sim.js $S ${2:-..}/4-fx.png 5 '{"SynthReverbOn":1,"SynthReverbMix":0.2,"SynthDelayOn":1,"SynthMod2On":1,"SynthCompOn":1,"SynthBass":4,"SynthTreble":-3,"SynthMid":5,"@fxSel":5}' &&
node sim.js $S ${2:-..}/5-mov.png 3 '{"LfoAmount":0.3,"VibMode":1,"ArpMode":1,"MorphWheelCutoff":0.6,"MorphAtRes":0.25,"MorphPedalVol":-0.5}' &&
node sim.js $S ${2:-..}/6-organ.png 1 '{"OrganModel":2,"Drawbar1":8,"Drawbar2":0,"Drawbar3":8,"Drawbar4":8,"Drawbar5":0,"Drawbar6":8,"VibOn":1,"VibType":1}' &&
node sim.js $S ${2:-..}/7-b3.png 1 '{"OrganModel":0,"Drawbar4":6,"Drawbar9":3,"PercOn":1}' &&
node sim.js $S ${2:-..}/8-piano.png 0 '{}' &&
node sim.js $S ${2:-..}/9-ep.png 0 '{"PianoModel":1}' &&
node sim.js $S ${2:-..}/10-saida.png 4 '{"VocOn":1}' &&
node sim.js $S ${2:-..}/11-amp.png 6 '{"SynthRigOn":1,"@amSec":1}' &&
node sim.js $S ${2:-..}/12-master.png 6 '{"@amSec":3}' &&
node sim.js $S ${2:-..}/13-midi.png 6 '{"@amSec":4}' &&
node sim.js $S ${2:-..}/14-dx7.png 2 '{"OscMode":3}' &&
node sim.js $S ${2:-..}/15-pd.png 2 '{"OscMode":4}'
