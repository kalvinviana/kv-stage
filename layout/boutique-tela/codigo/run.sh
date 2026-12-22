# refaz as imagens da pasta de cima: bash run.sh [pasta Scripts] [pasta de saída]
S=${1:-../../../hise/Scripts}; D=${2:-..}
A='"Cutoff":1200,"Resonance":0.35,"FilterType":1,"OscCtrl":0.35,"Decay":0.6,"Sustain":0.6,"Release":0.4,"Attack":0.005,"Osc2Level":0.5,"Osc2Waveform":1,"Osc2Pitch":-12,"Osc2Detune":7,"SubLevel":0.3,"FilterEnv":0.45,"FilterDrive":0.2,"VelFilter":0.25,"VelAmp":0.5,"FEnvAttack":0.01,"FEnvDecay":0.8,"FEnvSustain":0.2,"FEnvRelease":0.5,"Unison":2'
T() { node sim-telas.js $S $D/$1.png "{\"tela\":\"$2\",\"janela\":[$3],\"vals\":{$4},\"bq\":{$5}}"; }
N=1540,1236   # janela normal
L=2560,1390   # janela larga (tela grande)
T 01-1-analog boutique:2 $N "$A" '' &&
T 02-2-fm4 boutique:2 $N '"OscMode":8,"Wavetable":12,"Waveform":1,"OscCtrl":0.4,"Fm4Op1Level":0.99,"Fm4Op2Level":0.72,"Fm4Op3Level":0.85,"Fm4Op4Level":0.64,"Fm4Op2Ratio":2,"Fm4Op3Ratio":3,"Fm4Op4Ratio":4,"Fm4Op1Decay":1.2,"Fm4Op1Sustain":0.7,"Fm4Op2Decay":0.4,"Fm4Op3Attack":0.005,"Fm4Op3Decay":2,"Fm4Op3Sustain":0.6,"Fm4Op4Decay":0.15,"Fm4Feedback":0.3' '"op":2' &&
T 03-3-wave boutique:2 $N '"OscMode":1,"OscCtrl":0.4,"OscEnvAmount":0.5,"LfoDest":2,"LfoRate":0.3,"LfoAmount":0.4' '' &&
T 06-4-fx boutique:5 $N '"SynthReverbOn":1,"SynthReverbMix":0.2,"SynthDelayOn":1,"SynthMod2On":1,"SynthCompOn":1,"SynthBass":4,"SynthTreble":-3,"SynthMid":5' '"fxSel":5' &&
T 04-5-mov boutique:3 $N '"LfoAmount":0.3,"VibMode":1,"ArpMode":1,"MorphWheelCutoff":0.6,"MorphAtRes":0.25,"MorphPedalVol":-0.5' '' &&
T 07-6-organ boutique:1 $N '"OrganModel":2,"Drawbar1":8,"Drawbar2":0,"Drawbar3":8,"Drawbar4":8,"Drawbar5":0,"Drawbar6":8,"VibOn":1,"VibType":1' '' &&
T 08-7-b3 boutique:1 $N '"OrganModel":0,"Drawbar4":6,"Drawbar9":3,"PercOn":1' '' &&
T 09-8-piano boutique:0 $N '' '' &&
T 10-9-ep boutique:0 $N '"PianoModel":1' '' &&
T 05-10-saida boutique:4 $N '"VocOn":1' '' &&
T 11-11-amp boutique:6 $N '"SynthRigOn":1' '"amSec":1' &&
T 12-12-master boutique:6 $N '' '"amSec":3' &&
T 13-13-midi boutique:6 $N '' '"amSec":4' &&
T 14-14-dx7 boutique:2 $N '"OscMode":3' '' &&
T 15-15-pd boutique:2 $N '"OscMode":4' '' &&
T 16-larga-analog boutique:2 $L "$A" '' &&
T 17-larga-organ boutique:1 $L '' '' &&
T 18-pequena-analog boutique:2 1000,700 "$A" '' &&
T 19-editar-synth edit:synth $N '' '' &&
T 20-editar-classicos edit:synthc $N '' '' &&
T 21-editor-arpejo boutique:3 $N '"ArpMode":1,"ArpSyncMode":4,"ArpPattern":9,"ArpPatternLength":16,"ArpSwing":0.3,"ArpGroup":0,"ArpStepNotes1":102657,"ArpStepShape1":6578196,"ArpStepExtra1":100,"ArpStepNotes2":102400,"ArpStepShape2":6578191,"ArpStepExtra2":100,"ArpStepNotes3":81922,"ArpStepShape3":6578191,"ArpStepExtra3":100,"ArpStepNotes4":354308,"ArpStepShape4":6578191,"ArpStepExtra4":100,"ArpStepNotes5":102400,"ArpStepShape5":6578191,"ArpStepExtra5":6244,"ArpStepNotes6":76800,"ArpStepShape6":3629071,"ArpStepExtra6":60517,"ArpStepNotes7":87040,"ArpStepShape7":6578191,"ArpStepExtra7":101,"ArpStepNotes8":102912,"ArpStepShape8":6578200,"ArpStepExtra8":262244,"ArpStepNotes9":102400,"ArpStepShape9":6578191,"ArpStepExtra9":100,"ArpStepNotes10":102416,"ArpStepShape10":6590479,"ArpStepExtra10":4196,"ArpStepNotes11":102400,"ArpStepShape11":6578191,"ArpStepExtra11":100,"ArpStepNotes12":102401,"ArpStepShape12":6578191,"ArpStepExtra12":2125924,"ArpStepNotes13":102400,"ArpStepShape13":6578191,"ArpStepExtra13":100,"ArpStepNotes14":102400,"ArpStepShape14":6578191,"ArpStepExtra14":100,"ArpStepNotes15":102400,"ArpStepShape15":6578191,"ArpStepExtra15":100,"ArpStepNotes16":102400,"ArpStepShape16":6578191,"ArpStepExtra16":100' '"arp":1,"arpAba":6,"arpGer":1'
