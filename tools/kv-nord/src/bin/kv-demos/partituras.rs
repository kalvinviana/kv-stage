//! As músicas das demos (composições próprias, feitas para o teste). Uma função por família;
//! cada demo diz no `usa` o que dá para ouvir nela. Forma comum: 4 compassos de abertura, 8 com
//! o tema e um compasso de fecho na tônica.
use crate::escrita::*;

const SEG: &str = "x---------------";
const RR: &str = "R---------------";

pub fn todas() -> Vec<Demo> {
    let mut v = synth_a();
    v.extend(synth_b());
    v.extend(synth_c());
    v.extend(pianos());
    v.extend(orgaos());
    v
}

fn synth_a() -> Vec<Demo> {
    let mut v = Vec::new();

    // ------------------------------------------------------------------ 01
    let mut d = Demo::nova("01-analog", "ANALOG", "Synthwave", 104.0, 4.0, 0.0, 13.0,
        "pad super serra com chorus e o filtro abrindo, arpejo UP/DOWN com delay ping-pong, baixo na escada Moog com sub, solo com glide, unison e vibrato atrasado");
    let t = d.tempo;
    let p = "Am9 | Fmaj9 | Cadd9 | G6";
    d.syn("pad", -7.0, "Waveform=1 OscCtrl=0.4 FilterType=6 Cutoff=700 Resonance=0.15 Attack=0.5 Release=1.2 chorus:0.6:0.5 hall:0.35", vec![t.segura(p, 55, 80, 0, 13), t.gira("Cutoff", 600.0, 5000.0, 0.0, 8.0)]);
    d.syn("arpejo", -8.0, "Waveform=2 OscCtrl=0.4 FilterType=10 Cutoff=900 Resonance=0.3 FilterEnv=0.6 Decay=0.25 Sustain=0 Release=0.2 ArpMode=3 ArpRange=2 ArpSyncMode=4 ArpPattern=1 delay:0.75:0.45:0.35:1 stage:0.2", vec![t.segura(p, 57, 95, 0, 12)]);
    d.syn("baixo", -4.0, "Waveform=0 FilterType=2 Cutoff=420 Resonance=0.3 FilterEnv=0.5 Decay=0.3 Sustain=0.4 Release=0.06 VoiceMode=1 SubLevel=0.5 VelAmp=0.3 small:0.2 comp:0.4", vec![t.baixo(p, "R.R.R.R.R.R.R.8.", 33, 100, 2, 12), t.baixo(p, RR, 33, 100, 12, 13)]);
    d.syn("solo", -2.5, "Waveform=0 Unison=1 UniDetune=9 FilterType=2 Cutoff=2600 Resonance=0.25 FilterEnv=0.3 Decay=0.8 Sustain=0.75 Release=0.25 VoiceMode=2 Glide=0.06 VibMode=2 VibDepth=22 delay:0.75:0.35:0.28:1 hall:0.25", vec![t.melodia(
        "E5:1.5 D5:.5 C5:1 B4:1 | A4:2.5 C5:.5 E5:1 | G5:1.5 E5:.5 D5:1 C5:1 | D5:3 B4:.5 C5:.5 | E5:1.5 A5:.5 G5:1 E5:1 | F5:1.5 E5:.5 C5:2 | G5:1 A5:.5 G5:.5 E5:1 D5:1 | B4:1 D5:1 G5:2_ | A5:4", 98, 4)]);
    d.bumbo(0.0, "x...x...x...x...", 2, 12);
    d.caixa(-3.0, "....x.......x...", 4, 12);
    d.chimbal(-13.0, "x.o.x.o.x.o.x.oo", 4, 12);
    d.prato(-12.0, &[4, 8, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 02
    let mut d = Demo::nova("02-wavetable", "WAVETABLE", "Techno melódico", 122.0, 4.0, 0.0, 17.0,
        "pad que anda pela tabela com o LFO, VOCODER nas vogais, arpejo aleatório em semicolcheias, PUMP no pad, baixo de tabela ressonante e solo com MORPH na roda");
    let t = d.tempo;
    let p = "Dm9 | Bbmaj7 | Gm9 | Am7";
    d.syn("pad", -7.0, "OscMode=1 Wavetable=17 OscCtrl=0.3 LfoDest=2 LfoRate=0.15 LfoAmount=0.6 FilterType=13 Cutoff=4500 Attack=0.4 Release=1.0 pump:2.03:0.6 ensemble:0.5:0.4 hall:0.35", vec![t.segura(p, 53, 80, 0, 17)]);
    d.syn("voz", -9.0, "OscMode=1 Wavetable=2 OscCtrl=0.2 Attack=0.05 Release=0.3 VocOn=1 VocBands=20 VocFormant=0.1 delay:0.75:0.4:0.3:1 cathedral:0.3", vec![t.acordes(p, "x--.....x--x--..", 60, 90, 0.0, 4, 16), t.gira("VocVowel", 0.0, 1.0, 4.0, 8.0), t.gira("VocVowel", 1.0, 0.0, 8.0, 12.0), t.gira("VocVowel", 0.0, 1.0, 12.0, 16.0)]);
    d.syn("arpejo", -7.5, "OscMode=1 Wavetable=49 OscCtrl=0.5 FilterType=5 Cutoff=1500 FilterEnv=0.6 Decay=0.18 Sustain=0 Release=0.15 ArpMode=4 ArpRange=2 ArpSyncMode=4 LfoDest=2 LfoRate=0.3 LfoAmount=0.7 delay:0.75:0.5:0.35:1", vec![t.segura(p, 62, 95, 2, 16)]);
    d.syn("baixo", -3.0, "OscMode=1 Wavetable=50 OscCtrl=0.12 EnvOscCtrl=0.25 FEnvOn=1 FEnvDecay=0.2 FEnvSustain=0 FilterType=13 Cutoff=1800 Decay=0.3 Sustain=0.5 Release=0.06 VoiceMode=1 twin:0.3 comp:0.5", vec![t.baixo(p, "..R...R...R...R.", 33, 105, 4, 16), t.baixo(p, RR, 33, 100, 16, 17)]);
    d.syn("solo", -3.0, "OscMode=1 Wavetable=26 OscCtrl=0.25 FilterType=13 Cutoff=5000 Decay=1 Sustain=0.7 Release=0.3 VoiceMode=2 Glide=0.05 VibMode=2 VibDepth=18 MorphWheelCtrl=0.6 delay:0.75:0.4:0.3:1 hall:0.25", vec![t.melodia(
        "A5:1.5 G5:.5 F5:1 E5:1 | D5:3 F5:1 | G5:1.5 A5:.5 Bb5:1 A5:1 | G5:1 E5:1 C5:2 | D5:1 F5:1 A5:1.5 C6:.5 | Bb5:2 A5:1 F5:1 | G5:1.5 F5:.5 D5:2 | E5:1 G5:1 E5:2_ | D5:4", 95, 8), t.gira("RODA", 0.0, 120.0, 8.0, 15.0)]);
    d.bumbo(0.5, "x...x...x...x...", 2, 16);
    d.palmas(-5.0, "....x.......x...", 4, 16);
    d.aberto(-12.0, "..x...x...x...x.", 4, 16);
    d.chimbal(-14.0, "xoooxoooxoooxooo", 8, 16);
    d.prato(-13.0, &[4, 8, 16]);
    v.push(d);

    // ------------------------------------------------------------------ 03
    let mut d = Demo::nova("03-fm-2op", "FM 2 OP", "City pop", 100.0, 4.0, 0.12, 13.0,
        "elétrico FM em chorus e pan, sino em razão não inteira com delay, baixo FM estalado, arpejo com o padrão TRESILLO");
    let t = d.tempo;
    let p = "Fmaj9 | Em7,A7 | Dm9 | Gm9,C13";
    d.syn("eletrico", -5.0, "OscMode=2 Waveform=0 OscCtrl=0.22 EnvOscCtrl=0.2 FEnvOn=1 FEnvDecay=0.5 FEnvSustain=0.1 Decay=2.2 Sustain=0.25 Release=0.4 chorus:0.8:0.5 pan:1.7:0.3 room:0.2", vec![t.acordes(p, "x--x--x-..x-x---", 55, 88, 0.0, 0, 12), t.acordes(p, SEG, 55, 80, 0.04, 12, 13)]);
    d.syn("baixo", -3.0, "OscMode=2 Waveform=0 OscCtrl=0.35 EnvOscCtrl=0.35 FEnvOn=1 FEnvDecay=0.12 FEnvSustain=0 Decay=0.6 Sustain=0.5 Release=0.06 VoiceMode=1 comp:0.6:1", vec![t.baixo(p, "R..r..8.R.r.5.8.", 29, 105, 2, 12), t.baixo(p, RR, 29, 100, 12, 13)]);
    d.syn("sino", -4.0, "OscMode=2 Waveform=4 OscCtrl=0.35 Decay=2.5 Sustain=0 Release=1.5 delay:0.75:0.4:0.3:1 hall:0.3:1", vec![t.melodia(
        "C6:.75 A5:.75 G5:.5 A5:2 | -:.5 B5:.5 D6:.5 B5:.5 C#6:1 A5:1 | F5:.75 A5:.75 C6:.5 E6:2 | D6:1 Bb5:1 A5:1 G5:1 | A5:.75 C6:.75 E6:.5 G6:2 | -:.5 E6:.5 D6:.5 B5:.5 C#6:2 | D6:.75 C6:.75 A5:.5 F5:2 | G5:1 Bb5:1 D6:1 E6:1 | C6,A5:4", 92, 4)]);
    d.syn("arpejo", -11.0, "OscMode=2 Waveform=1 OscCtrl=0.15 Decay=0.3 Sustain=0 Release=0.2 ArpMode=1 ArpRange=2 ArpSyncMode=4 ArpPattern=4 SynthPan=-0.3 delay:1:0.4:0.35:1 room:0.2", vec![t.segura(p, 65, 90, 2, 12)]);
    d.bumbo(0.0, "x.....x.x.....x.", 2, 12);
    d.caixa(-3.0, "....x.......x..o", 2, 12);
    d.chimbal(-13.0, "x.oox.oox.oox.oo", 2, 12);
    d.prato(-13.0, &[4, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 04
    let mut d = Demo::nova("04-fm-x", "FM-X", "Balada anos 80", 74.0, 4.0, 0.0, 13.0,
        "piano elétrico de DX7 com DETUNE e hall, pad de 8 operadores, metais FM (algoritmo 22), baixo sólido, sino de vidro na melodia; o brilho do pad sobe aos poucos");
    let t = d.tempo;
    let p = "Ebmaj9 | Cm9 | Abmaj9 | Bb9sus";
    d.syn("eletrico", -4.0, "OscMode=3 FmPatch=0 FmGrain=1 detune:0.6:0.5 comp:0.4 hall:0.35", vec![t.acordes(p, "x---x-o-x---x-x-", 55, 82, 0.02, 0, 12), t.acordes(p, SEG, 55, 74, 0.06, 12, 13), t.pedal(4.0, 0, 12)]);
    d.syn("pad", -11.0, "OscMode=3 FmPatch=4 chorus:0.4:0.4 hall:0.4", vec![t.segura(p, 60, 80, 2, 13), t.gira("FmBright", -12.0, 6.0, 2.0, 12.0)]);
    d.syn("baixo", -4.0, "OscMode=3 FmPatch=1 FmGrain=1 comp:0.4", vec![t.baixo(p, "R-----r-5---8-n-", 31, 92, 2, 12), t.baixo(p, RR, 31, 88, 12, 13)]);
    d.syn("sino", -3.5, "OscMode=3 FmPatch=2 delay:0.75:0.35:0.25:1 cathedral:0.3", vec![t.melodia(
        "G5:1.5 F5:.5 G5:1 Bb5:1 | Eb5:2 -:.5 D5:.5 Eb5:1 | C5:1.5 Eb5:.5 G5:1.5 Eb5:.5 | F5:3 -:1 | G5:1.5 Bb5:.5 D6:1 Bb5:1 | C6:2 -:.5 Bb5:.5 G5:1 | Ab5:1 G5:.5 F5:.5 Eb5:1 C5:1 | D5:1 F5:1 Bb5:2 | G5:4", 84, 4)]);
    d.syn("metais", -8.0, "OscMode=3 FmPatch=3 FmAlgorithm=22 hall:0.3 stage:0.2", vec![t.acordes("Eb | Cm | Ab | Bbsus4", "............x-x-", 58, 92, 0.0, 7, 12)]);
    d.bumbo(-1.0, "x.........x.....", 4, 12);
    d.caixa(-2.0, "........x.......", 4, 12);
    d.chimbal(-14.0, "x.o.x.o.x.o.x.o.", 4, 12);
    d.prato(-12.0, &[4, 8, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 05
    let mut d = Demo::nova("05-phase-dist", "PHASE DIST", "Electro funk", 112.0, 4.0, 0.08, 13.0,
        "baixo de CZ com o DCW pelo envelope, onda ressonante varrida pelo LFO em FLANGER, acordes picotados pelo arpejador em modo GATE, solo com pitch bend");
    let t = d.tempo;
    let p = "Em7 | Em7 | A9 | Cmaj7,D";
    d.syn("baixo", -2.5, "OscMode=4 Waveform=0 OscCtrl=0.15 EnvOscCtrl=0.7 FEnvOn=1 FEnvDecay=0.16 FEnvSustain=0.1 FilterOn=0 Decay=0.5 Sustain=0.5 Release=0.05 VoiceMode=1 comp:0.6:1 pedal:0.15", vec![t.baixo(p, "R..RR.8...R.7.8.", 28, 108, 0, 12), t.baixo(p, RR, 28, 100, 12, 13)]);
    d.syn("ressonante", -9.0, "OscMode=4 Waveform=4 OscCtrl=0.4 LfoDest=2 LfoRate=0.23 LfoAmount=0.7 FilterOn=0 Attack=0.2 Release=0.6 flanger:0.25:0.5 hall:0.25", vec![t.segura(p, 59, 75, 2, 13)]);
    d.syn("acordes", -6.0, "OscMode=4 Waveform=1 OscCtrl=0.5 FilterType=1 Cutoff=3500 Release=0.08 ArpMode=6 ArpSyncMode=4 ArpPattern=5 delay:0.75:0.3:0.25:1 room:0.15", vec![t.segura(p, 62, 95, 0, 12)]);
    d.syn("solo", -3.0, "OscMode=4 Waveform=2 OscCtrl=0.55 FilterOn=0 Decay=1 Sustain=0.7 Release=0.15 VoiceMode=2 Glide=0.04 VibMode=2 VibDepth=25 delay:0.75:0.35:0.25:1 stage:0.2", vec![t.melodia(
        "-:.5 B4:.5 E5:.5 G5:.5 A5:1 G5:.5 E5:.5 | D5:.5 E5:1.5 -:.5 B4:.25 D5:.25 E5:1 | C#5:.5 E5:.5 G5:.5 A5:1.5 B5:.5 G5:.5 | E5:1 G5:.5 B5:.5 A5:1 F#5:1 | -:.5 E5:.5 G5:.5 B5:.5 D6:1 B5:.5 A5:.5 | G5:.5 E5:1.5 -:.5 G5:.25 A5:.25 B5:1 | C#6:.5 B5:.5 A5:.5 G5:1.5 E5:1 | G5:1 E5:1 F#5:.5 A5:1.5 | E5:4", 100, 4),
        t.gira("BEND", -1.0, 0.0, 4.375, 4.44), t.gira("BEND", -1.0, 0.0, 8.375, 8.44), t.gira("BEND", 0.0, 1.0, 12.4, 12.5), t.gira("BEND", 1.0, 0.0, 12.6, 12.75)]);
    d.bumbo(0.5, "x..x..x...x.....", 0, 12);
    d.caixa(-3.0, "....x.......x...", 0, 12);
    d.palmas(-7.0, "....x.......x..x", 4, 12);
    d.chimbal(-13.0, "x.xxx.xxx.xxx.xx", 0, 12);
    v.push(d);

    // ------------------------------------------------------------------ 06
    let mut d = Demo::nova("06-aditivo", "ADITIVO", "Minimalismo de sinos", 96.0, 3.0, 0.0, 17.0,
        "coral de parciais com o brilho abrindo, sinos no arpejador com o padrão SALTO, órgão de parciais em SPIN, contrabaixo de ímpares, catedral com CHORALE");
    let t = d.tempo;
    let p = "Dadd9 | Bm7 | Gmaj7 | Asus4";
    d.syn("coral", -6.0, "OscMode=5 Waveform=4 OscCtrl=0.15 FilterType=13 Cutoff=6000 Attack=0.7 Release=1.5 ensemble:0.4:0.4 cathedral:0.4:3", vec![t.segura(p, 57, 80, 0, 17), t.gira("OscCtrl", 0.1, 0.65, 0.0, 14.0)]);
    d.syn("sinos", -5.0, "OscMode=5 Waveform=3 OscCtrl=0.45 FilterOn=0 Decay=1.2 Sustain=0 Release=0.8 ArpMode=1 ArpRange=2 ArpSyncMode=2 ArpPattern=7 ArpPatternLength=6 delay:1.5:0.4:0.3:1 cathedral:0.3", vec![t.segura(p, 62, 88, 0, 16)]);
    d.syn("orgao", -11.0, "OscMode=5 Waveform=2 OscCtrl=0.4 Attack=0.02 Release=0.15 spin:3:0.5 hall:0.25", vec![t.acordes(p, "x-.o-.x-.o-.", 66, 80, 0.0, 8, 16)]);
    d.syn("baixo", -5.0, "OscMode=5 Waveform=1 OscCtrl=0.2 FilterType=1 Cutoff=900 Decay=1.5 Sustain=0.4 Release=0.2 VoiceMode=1 comp:0.4", vec![t.baixo(p, "R-------5---", 33, 95, 4, 16), t.baixo(p, "R-----------", 33, 90, 16, 17)]);
    d.syn("melodia", -3.0, "OscMode=5 Waveform=0 OscCtrl=0.35 FilterType=13 Cutoff=5000 Attack=0.02 Decay=2 Sustain=0.4 Release=0.5 VibMode=2 VibDepth=14 delay:1:0.35:0.25:1 cathedral:0.3", vec![t.melodia(
        "F#5:2 E5:1 | D5:2 A5:1 | B5:1.5 A5:.5 F#5:1 | E5:3 | F#5:1 A5:1 D6:1 | C#6:1 B5:1 F#5:1 | G5:1.5 F#5:.5 D5:1 | E5:1 A5:2 | F#5:2 A5:1 | B5:1 D6:1 F#6:1 | E6:1 D6:1 B5:1 | A5:2 E5:1 | D5,A5:3", 88, 4)]);
    d.syn("bloco", -9.0, "OscMode=5 Waveform=3 OscCtrl=0.8 FilterOn=0 Decay=0.08 Sustain=0 Release=0.06 SynthPan=0.35 room:0.25", vec![t.bateria("x..x..x.x...", 84, 90, 8, 16)]);
    v.push(d);

    // ------------------------------------------------------------------ 07
    let mut d = Demo::nova("07-granular", "GRANULAR", "Trilha de cinema", 66.0, 4.0, 0.0, 9.0,
        "nuvem de vozes, vidro no arpejador lento, cordas graves, sopro de ar com filtro BP varrido, VIBE e PHASER lentos, catedral escura");
    let t = d.tempo;
    let p = "Cm9 | Abmaj7 | Fm9 | Gsus4,G";
    d.syn("vozes", -4.0, "OscMode=6 Waveform=0 OscCtrl=0.2 FilterType=13 Cutoff=5000 Attack=0.6 Release=1.5 phaser:0.12:0.35 cathedral:0.45:2", vec![t.segura(p, 55, 85, 0, 9), t.gira("OscCtrl", 0.1, 0.5, 0.0, 8.0)]);
    d.syn("vidro", -6.5, "OscMode=6 Waveform=1 OscCtrl=0.3 Attack=0.01 Decay=0.9 Sustain=0.1 Release=0.9 ArpMode=2 ArpRange=2 ArpSyncMode=2 delay:0.75:0.5:0.4:1 cathedral:0.35", vec![t.segura(p, 67, 85, 1, 8)]);
    d.syn("cordas", -5.0, "OscMode=6 Waveform=2 OscCtrl=0.15 FilterType=1 Cutoff=1500 Attack=0.4 Release=1.2 vibe:0.5:0.4 hall:0.35", vec![t.acordes("C5 | Ab5 | F5 | G5", SEG, 36, 95, 0.0, 2, 9)]);
    d.syn("ar", -13.0, "OscMode=6 Waveform=3 OscCtrl=0.6 FilterType=3 Cutoff=900 Resonance=0.3 LfoDest=0 LfoRate=0.12 LfoAmount=0.5 Attack=1.5 Release=2 pan:0.2:0.7 cathedral:0.4", vec![t.segura(p, 72, 80, 0, 9)]);
    d.syn("melodia", -2.5, "OscMode=6 Waveform=2 OscCtrl=0.08 FilterType=13 Cutoff=4000 Attack=0.12 Release=0.7 VibMode=2 VibDepth=16 delay:1:0.35:0.25:1 cathedral:0.4", vec![t.melodia(
        "G5:2 F5:1 Eb5:1 | C5:3 Eb5:1 | F5:1.5 Ab5:.5 G5:1 F5:1 | D5:2 B4:2 | G5:1.5 Bb5:.5 C6:2 | C6:1 Bb5:1 G5:1 Eb5:1 | F5:2 Eb5:1 D5:1 | C5:2 B4:2 | C5,G5:4", 92, 0)]);
    d.bumbo(-4.0, "x...............", 4, 9);
    v.push(d);
    v
}

fn synth_b() -> Vec<Demo> {
    let mut v = Vec::new();
    // ------------------------------------------------------------------ 08
    let mut d = Demo::nova("08-fisico", "FÍSICO", "Bossa acústica", 128.0, 4.0, 0.0, 21.0,
        "corda dedilhada em ritmo de bossa, corda de arco na melodia, marimba no arpejador (CLAVE), metais suaves ao fundo, baixo de corda; sala e fita no master");
    let t = d.tempo;
    let p = "Dmaj9 | Dmaj9 | E9 | E9 | Em9 | A13 | Dmaj9 | A7b9";
    // 4 compassos de abertura e 16 de tema
    d.syn("violao", -4.0, "OscMode=7 Waveform=0 OscCtrl=0.45 FilterOn=0 Release=0.25 room:0.2 fita:1", vec![t.acordes("Dmaj9 | A7b9", "x--x--x---x--x--", 55, 90, 0.015, 0, 4), adianta(&t, 4, t.acordes(p, "x--x--x---x--x--", 55, 90, 0.015, 0, 16)), t.acordes("Dmaj9", SEG, 55, 80, 0.06, 20, 21)]);
    d.syn("baixo", -4.0, "OscMode=7 Waveform=0 OscCtrl=0.2 FilterType=1 Cutoff=1200 Release=0.12 comp:0.5", vec![t.baixo("D | A", "R-----r-5-----5-", 33, 98, 2, 4), adianta(&t, 4, t.baixo(p, "R-----r-5-----5-", 33, 98, 0, 16)), t.baixo("D", RR, 33, 95, 20, 21)]);
    d.syn("arco", -2.0, "OscMode=7 Waveform=1 OscCtrl=0.55 FilterType=0 Cutoff=5500 Attack=0.05 Release=0.2 VibMode=2 VibDepth=16 delay:1:0.2:0.12 hall:0.28", vec![t.melodia(
        "A5:3 F#5:1 | E5:1 F#5:1 A5:2 | B5:2.5 A5:.5 G#5:1 | F#5:1 E5:3 | G5:2.5 F#5:.5 E5:1 | D5:1 C#5:1 B4:1 C#5:1 | F#5:3 E5:1 | C#5:2 E5:1 G5:1 | F#5:1 A5:1 C#6:2 | B5:1 A5:1 F#5:2 | G#5:2.5 B5:.5 D6:1 | C#6:1 B5:3 | D6:1.5 B5:.5 G5:2 | F#5:1 E5:1 C#5:1 B4:1 | A4:1 C#5:1 E5:2 | G5:1 E5:1 C#5:1 Bb4:1 | A4:4", 92, 4)]);
    d.syn("marimba", -8.0, "OscMode=7 Waveform=4 OscCtrl=0.5 FilterOn=0 ArpMode=3 ArpRange=2 ArpSyncMode=4 ArpPattern=5 ArpPatternLength=16 SynthPan=0.35 room:0.25", vec![adianta(&t, 4, t.segura(p, 62, 88, 0, 16))]);
    d.syn("metais", -12.0, "OscMode=7 Waveform=3 OscCtrl=0.3 FilterType=1 Cutoff=1800 Attack=0.3 Release=0.7 ensemble:0.5:0.4 hall:0.35", vec![adianta(&t, 4, t.segura(p, 62, 80, 8, 16)), t.acordes("Dmaj9", SEG, 62, 80, 0.0, 20, 21)]);
    d.bumbo(-6.0, "x.....x.x.....x.", 4, 20);
    d.chimbal(-13.0, "x.x.x.x.x.x.x.x.", 4, 20);
    v.push(d);

    // ------------------------------------------------------------------ 09
    let mut d = Demo::nova("09-fm-4op", "FM 4 OP", "House anos 90", 124.0, 4.0, 0.1, 17.0,
        "baixo estilo TX81Z com envelope próprio por operador, órgão FM em contratempo, arpejo POLY no padrão CONTRA, sino com OSC CTRL pelo aftertouch, PUMP");
    let t = d.tempo;
    let p = "Gm9 | Ebmaj9 | Cm9 | Dm7";
    d.syn("baixo", -2.0, "OscMode=8 Waveform=0 Wavetable=0 OscCtrl=0.45 Fm4Op2Decay=0.2 Fm4Op2Sustain=0.25 Fm4Op4Decay=0.12 Fm4Op3Ratio=2 Decay=0.6 Sustain=0.5 Release=0.06 VoiceMode=1 comp:0.6:1", vec![t.baixo(p, "R..R..R...8.R.7.", 31, 108, 0, 16), t.baixo(p, RR, 31, 100, 16, 17)]);
    d.syn("orgao", -5.0, "OscMode=8 Waveform=1 Wavetable=4 OscCtrl=0.25 Decay=0.35 Sustain=0.3 Release=0.08 rotary:0.25 room:0.2", vec![t.acordes(p, "..x-..x...x-..x.", 58, 95, 0.0, 4, 16), t.acordes(p, SEG, 58, 90, 0.0, 16, 17)]);
    d.syn("pad", -11.0, "OscMode=8 Waveform=0 Wavetable=4 OscCtrl=0.12 FilterType=9 Cutoff=2500 Attack=0.5 Release=0.8 pump:2.07:0.7 hall:0.3", vec![t.segura(p, 58, 80, 0, 17)]);
    d.syn("arpejo", -8.0, "OscMode=8 Waveform=1 Wavetable=12 OscCtrl=0.35 Decay=0.15 Sustain=0 Release=0.1 ArpMode=5 ArpSyncMode=4 ArpPattern=2 SynthPan=-0.25 delay:0.75:0.4:0.3:1", vec![t.segura(p, 65, 88, 4, 16)]);
    d.syn("sino", -3.5, "OscMode=8 Waveform=2 Wavetable=4 OscCtrl=0.2 MorphAtCtrl=0.5 Decay=1.6 Sustain=0.1 Release=0.8 VibMode=4 VibDepth=20 delay:0.75:0.4:0.3:1 hall:0.25", vec![t.melodia(
        "D6:.75 C6:.75 Bb5:.5 A5:1 F5:1 | G5:2.5 Bb5:.5 D6:1 | Eb6:.75 D6:.75 C6:.5 G5:2 | A5:1 C6:1 F5:2 | D6:.75 C6:.75 Bb5:.5 F6:2 | G6:1 F6:.5 D6:.5 Bb5:2 | C6:.75 D6:.75 Eb6:.5 D6:1 C6:1 | A5:1 F5:1 A5:2 | G5,D6:4", 95, 8), t.gira("TOQUE", 0.0, 110.0, 8.0, 14.0)]);
    d.bumbo(0.5, "x...x...x...x...", 0, 16);
    d.palmas(-4.0, "....x.......x...", 2, 16);
    d.aberto(-11.0, "..x...x...x...x.", 2, 16);
    d.chimbal(-14.0, "x..xx..xx..xx.xx", 8, 16);
    d.prato(-13.0, &[4, 8, 16]);
    v.push(d);

    // ------------------------------------------------------------------ 10
    let mut d = Demo::nova("10-ring-am", "RING/AM", "Ficção científica", 92.0, 4.0, 0.0, 13.0,
        "drone em anel com o filtro andando, RING MOD de efeito, sinos de anel no arpejo aleatório, baixo AM no filtro MS-20, solo com o anel do CS-80, transformador e pedal");
    let t = d.tempo;
    let p = "Em | C/E | Am/E | B7/D#";
    d.syn("drone", -8.0, "OscMode=9 Waveform=1 OscCtrl=0.142857 FilterType=11 Cutoff=1400 Resonance=0.45 LfoDest=0 LfoRate=0.13 LfoAmount=0.35 Attack=0.8 Release=2 phaser:0.15:0.5 cathedral:0.35:2", vec![t.segura(p, 52, 85, 0, 13)]);
    d.syn("baixo", -3.0, "OscMode=9 Waveform=1 OscCtrl=0.142857 FilterType=7 Cutoff=500 Resonance=0.45 FilterEnv=0.5 Decay=0.3 Sustain=0.4 Release=0.08 VoiceMode=1 trafo:4 pedal:0.25 comp:0.5", vec![t.baixo(p, "R.RR..R.R.RR..8.", 28, 104, 2, 12), t.baixo(p, RR, 28, 100, 12, 13)]);
    d.syn("sinos", -7.0, "OscMode=9 Waveform=4 OscCtrl=0.142857 FilterOn=0 Decay=0.5 Sustain=0 Release=0.5 ArpMode=4 ArpRange=2 ArpSyncMode=3 ring:0.4:0.15 delay:0.75:0.5:0.35:1 hall:0.3", vec![t.segura(p, 64, 90, 0, 12)]);
    d.syn("solo", -3.0, "OscMode=9 Waveform=2 OscCtrl=0.142857 FilterType=8 Cutoff=2600 Resonance=0.3 Attack=0.03 Release=0.4 VoiceMode=2 Glide=0.09 VibMode=2 VibDepth=25 RingDepth=0.25 RingSpeed=6 delay:0.75:0.4:0.3:1 cathedral:0.3", vec![t.melodia(
        "B4:2 E5:1.5 F#5:.5 | G5:3 E5:1 | A5:1.5 G5:.5 E5:1 C5:1 | D#5:2 F#5:2 | B5:2 G5:1 E5:1 | C5:1 E5:1 G5:2 | A5:1 B5:.5 C6:.5 B5:1 A5:1 | F#5:2 D#5:2_ | E5:4", 95, 4)]);
    d.bumbo(0.0, "x.....x...x.....", 2, 12);
    d.caixa(-3.0, "........x.......", 4, 12);
    d.syn("metal", -12.0, "OscMode=9 Waveform=3 OscCtrl=0.7 FilterOn=0 HpCutoff=2000 Decay=0.09 Sustain=0 Release=0.06 SynthPan=0.3 spring:0.3", vec![t.bateria("x.xox.xxo.xox.x.", 77, 90, 4, 12)]);
    d.prato(-13.0, &[4, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 11
    let mut d = Demo::nova("11-dco", "DCO", "Pop anos 80", 118.0, 4.0, 0.0, 17.0,
        "cordas de Juno com PWM pelo LFO e CHORUS, arpejo UP no IR3109 em colcheias, baixo com sub em oitavas, metais e solo com envelope no filtro");
    let t = d.tempo;
    let p = "D | A/C# | Bm | G,A";
    d.syn("cordas", -7.0, "OscMode=10 Waveform=1 OscCtrl=0.4 LfoDest=2 LfoRate=0.6 LfoAmount=0.45 FilterType=6 Cutoff=3200 Attack=0.35 Release=0.9 Analog=0.1 HpCutoff=120 chorus:0.8:0.6 hall:0.25", vec![t.segura("Dadd9 | A/C# | Bm7 | Gadd9,A", 57, 80, 0, 17)]);
    d.syn("arpejo", -6.5, "OscMode=10 Waveform=2 OscCtrl=0.3 FilterType=6 Cutoff=1300 Resonance=0.3 FilterEnv=0.5 Decay=0.22 Sustain=0.1 Release=0.12 Analog=0.1 ArpMode=1 ArpRange=2 ArpSyncMode=4 chorus:0.8:0.5 delay:0.5:0.3:0.2:1", vec![t.segura(p, 62, 95, 0, 16), t.gira("Cutoff", 700.0, 3000.0, 0.0, 8.0)]);
    d.syn("baixo", -3.0, "OscMode=10 Waveform=0 FilterType=6 Cutoff=650 Resonance=0.25 FilterEnv=0.5 Decay=0.3 Sustain=0.4 Release=0.05 Analog=0.1 VoiceMode=1 SubLevel=0.4 comp:0.5", vec![t.baixo(p, "R.8.R.8.R.8.R.8.", 33, 100, 2, 16), t.baixo(p, RR, 33, 100, 16, 17)]);
    d.syn("metais", -4.5, "OscMode=10 Waveform=2 OscCtrl=0.1 FilterType=6 Cutoff=1200 FEnvOn=1 FEnvAttack=0.05 FEnvDecay=0.5 FEnvSustain=0.5 FilterEnv=0.5 Attack=0.03 Decay=0.6 Sustain=0.7 Release=0.2 Unison=1 chorus:0.8:0.4 hall:0.22", vec![t.acordes(p, "x-x...x-....x-..", 62, 98, 0.0, 4, 16), t.acordes(p, SEG, 62, 98, 0.0, 16, 17)]);
    d.syn("solo", -2.5, "OscMode=10 Waveform=1 OscCtrl=0.6 FilterType=6 Cutoff=3500 Resonance=0.15 Decay=0.6 Sustain=0.7 Release=0.2 VoiceMode=1 Glide=0.02 VibMode=2 VibDepth=18 SynthPan=0.05 chorus:0.6:0.4 delay:0.75:0.35:0.28:1 hall:0.2", vec![t.melodia(
        "F#5:.5 A5:.5 D6:1 C#6:.5 A5:1.5 | E5:.5 A5:.5 C#6:1 B5:.5 A5:1.5 | D5:.5 F#5:.5 B5:1 A5:.5 F#5:1.5 | G5:1 B5:1 A5:1 E5:1 | F#5:.5 A5:.5 D6:1 E6:.5 F#6:1.5 | E6:1 C#6:1 A5:2 | B5:.5 C#6:.5 D6:1 F#6:1 D6:1 | B5:1 D6:1 C#6:1 E6:1 | D6:4", 98, 8)]);
    d.bumbo(0.0, "x...x...x...x...", 2, 16);
    d.caixa(-2.0, "....x.......x...", 4, 16);
    d.chimbal(-12.5, "x.x.x.x.x.x.x.x.", 4, 16);
    d.prato(-12.0, &[4, 8, 12, 16]);
    v.push(d);

    // ------------------------------------------------------------------ 12
    let mut d = Demo::nova("12-ppg", "PPG", "Synthpop sombrio", 108.0, 4.0, 0.0, 13.0,
        "o envelope anda pela tabela em degraus de 8 bits, filtro SSM, arpejo GALOPE em ping-pong, coro digital em CHORUS, baixo sequenciado com ACCENT");
    let t = d.tempo;
    let p = "Cm | Ab | Eb | Bb";
    d.syn("coro", -6.5, "OscMode=11 Waveform=1 Wavetable=18 OscCtrl=0.15 FilterType=9 Cutoff=2800 Attack=0.25 Release=0.8 chorus:0.5:0.5 hall:0.3", vec![t.segura(p, 55, 82, 0, 13)]);
    d.syn("arpejo", -6.0, "OscMode=11 Waveform=2 Wavetable=57 OscCtrl=0.3 FilterType=9 Cutoff=2200 Resonance=0.35 FilterEnv=0.4 Decay=0.25 Sustain=0.05 Release=0.15 ArpMode=2 ArpRange=2 ArpSyncMode=4 ArpPattern=3 delay:0.75:0.45:0.35:1", vec![t.segura(p, 63, 95, 0, 12)]);
    d.syn("baixo", -2.5, "OscMode=11 Waveform=2 Wavetable=49 OscCtrl=0.15 FilterType=9 Cutoff=700 Resonance=0.4 FilterEnv=0.6 Decay=0.22 Sustain=0.2 Release=0.05 VoiceMode=1 Accent=0.7 small:0.3 comp:0.5", vec![t.baixo(p, "R.rR.rR.R.rR5.8.", 31, 112, 2, 12), t.baixo(p, RR, 31, 100, 12, 13)]);
    d.syn("solo", -2.5, "OscMode=11 Waveform=3 Wavetable=33 OscCtrl=0.4 FilterType=9 Cutoff=3500 Resonance=0.2 Attack=0.01 Decay=1.2 Sustain=0.6 Release=0.3 VibMode=2 VibDepth=16 delay:0.75:0.35:0.25:1 hall:0.28", vec![t.melodia(
        "G5:1 Eb5:.5 F5:1 Eb5:.5 C5:1 | C5:1 Eb5:1 Ab5:1.5 G5:.5 | G5:1 F5:.5 G5:1 Bb5:.5 G5:1 | F5:2 D5:1 Bb4:1 | G5:1 Eb5:.5 G5:1 C6:.5 Bb5:1 | Ab5:1.5 G5:.5 Eb5:2 | Bb5:1 G5:.5 Eb5:1 F5:.5 G5:1 | F5:1 D5:1 Bb4:1 D5:1 | C5:4", 96, 4)]);
    d.bumbo(0.0, "x...x...x...x.x.", 2, 12);
    d.caixa(-2.0, "....x.......x...", 4, 12);
    d.palmas(-9.0, "....x..x....x...", 8, 12);
    d.chimbal(-13.0, "x.xox.xox.xox.xo", 2, 12);
    d.prato(-12.0, &[4, 8, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 13
    let mut d = Demo::nova("13-vetor", "VETOR", "Ambiente em movimento", 90.0, 4.0, 0.0, 13.0,
        "quatro ondas em círculo e em diagonal (o joystick anda sozinho), arpejo com GATE, sequência aleatória, ENSEMBLE e delay longo");
    let t = d.tempo;
    let p = "Fmaj9 | G/F | Em7 | Am9";
    d.syn("circulo", -5.0, "OscMode=12 Waveform=1 Wavetable=9 OscCtrl=0.4 FilterType=10 Cutoff=4500 Attack=0.6 Release=1.5 ensemble:0.4:0.4 hall:0.4", vec![t.segura(p, 57, 82, 0, 13)]);
    d.syn("pulso", -8.0, "OscMode=12 Waveform=4 Wavetable=33 OscCtrl=0.5 FilterType=13 Cutoff=5000 Release=0.1 ArpMode=6 ArpSyncMode=4 ArpPattern=8 pan:0.6:0.7 delay:0.75:0.45:0.35:1", vec![t.segura(p, 60, 90, 2, 12)]);
    d.syn("arpejo", -7.5, "OscMode=12 Waveform=2 Wavetable=17 OscCtrl=0.6 FilterType=13 Cutoff=6000 Decay=0.35 Sustain=0 Release=0.4 ArpMode=3 ArpRange=3 ArpSyncMode=3 delay:1:0.4:0.3:1 hall:0.3", vec![t.segura(p, 64, 85, 4, 12)]);
    d.syn("baixo", -4.0, "OscMode=12 Waveform=3 Wavetable=2 OscCtrl=0.3 FilterType=1 Cutoff=800 Attack=0.01 Release=0.2 VoiceMode=1 Glide=0.05 comp:0.4", vec![t.baixo(p, "R-----R-----R-5-", 33, 95, 2, 12), t.baixo("F", RR, 33, 90, 12, 13)]);
    d.syn("melodia", -2.5, "OscMode=12 Waveform=0 Wavetable=24 OscCtrl=0.25 FilterType=13 Cutoff=5000 Attack=0.04 Decay=1.5 Sustain=0.6 Release=0.5 VibMode=2 VibDepth=15 delay:0.75:0.4:0.3:1 hall:0.35", vec![t.melodia(
        "E5:2 G5:1 A5:1 | B5:2 A5:1 G5:1 | G5:1.5 B5:.5 D6:2 | C6:2 B5:1 G5:1 | A5:1.5 G5:.5 E5:1 C5:1 | D5:2 G5:2 | B5:1 G5:1 E5:1 D5:1 | C5:1 E5:1 G5:2 | A5,C6:4", 90, 4)]);
    d.bumbo(-2.0, "x.........x.....", 4, 12);
    d.chimbal(-14.0, "..x...x...x..ox.", 4, 12);
    d.palmas(-9.0, "........x.......", 8, 12);
    v.push(d);

    // ------------------------------------------------------------------ 14
    let mut d = Demo::nova("14-la", "LA", "New age anos 80", 84.0, 4.0, 0.0, 13.0,
        "ataque de sino e corpo sintetizado estilo D-50, sopro na melodia, dedilhado no arpejador em tercinas, metais, reverb HALL brilhante e DETUNE");
    let t = d.tempo;
    let p = "Gadd9 | D/F# | Em9 | Cmaj9,D";
    d.syn("fantasia", -4.5, "OscMode=13 Waveform=4 OscCtrl=0.7 FilterType=13 Cutoff=7500 Decay=2.5 Sustain=0.6 Release=1.8 Analog=0.1 detune:0.5:0.5 hall:0.4:1", vec![t.segura(p, 59, 85, 0, 13)]);
    d.syn("dedilhado", -6.5, "OscMode=13 Waveform=2 OscCtrl=0.9 FilterType=13 Cutoff=6000 Decay=0.5 Sustain=0.05 Release=0.4 ArpMode=1 ArpRange=3 ArpSyncMode=3 delay:0.667:0.4:0.3:1 hall:0.3", vec![t.segura(p, 55, 88, 2, 12)]);
    d.syn("baixo", -4.0, "OscMode=13 Waveform=2 OscCtrl=0.6 FilterType=13 Cutoff=1500 Decay=1.2 Sustain=0.5 Release=0.15 VoiceMode=1 comp:0.4", vec![t.baixo(p, "R-----5-8---5---", 31, 95, 4, 12), t.baixo(p, RR, 31, 90, 12, 13)]);
    d.syn("sopro", -2.0, "OscMode=13 Waveform=0 OscCtrl=0.75 FilterType=13 Cutoff=5000 Attack=0.03 Release=0.4 VibMode=2 VibDepth=18 delay:1:0.3:0.2:1 hall:0.35", vec![t.melodia(
        "D5:1 G5:1 A5:.5 B5:1.5 | A5:2 F#5:1 D5:1 | G5:1 B5:1 D6:1.5 B5:.5 | C6:1 B5:1 A5:2 | B5:1.5 A5:.5 G5:1 D5:1 | F#5:1 A5:1 D6:2 | E6:1.5 D6:.5 B5:1 G5:1 | E5:1 G5:1 F#5:1 A5:1 | G5:4", 92, 4)]);
    d.syn("metais", -9.0, "OscMode=13 Waveform=3 OscCtrl=0.5 FilterType=13 Cutoff=3500 Attack=0.04 Release=0.4 hall:0.35", vec![t.acordes(p, "............x-x-", 59, 95, 0.0, 7, 12), t.acordes(p, SEG, 59, 95, 0.0, 12, 13)]);
    d.bumbo(-1.5, "x.....x...x.....", 4, 12);
    d.caixa(-4.0, "....x.......x...", 8, 12);
    d.chimbal(-14.0, "x.o.x.o.x.o.x.o.", 4, 12);
    d.prato(-12.0, &[4, 8, 12]);
    v.push(d);
    v
}

/// Leva um trecho escrito a partir do compasso 0 para `n` compassos depois.
fn adianta(t: &Tempo, n: usize, ev: Evs) -> Evs { ev.into_iter().map(|(b, e)| (b + n as f64 * t.bar, e)).collect() }

fn synth_c() -> Vec<Demo> {
    let mut v = Vec::new();
    // ------------------------------------------------------------------ 15
    let mut d = Demo::nova("15-ipd", "iPD", "Fusion", 110.0, 4.0, 0.1, 13.0,
        "órgão e metal estilo Casio VZ, WAH na guitarra de fase, baixo iPD com pitch bend, arpejo OITAVAS, solo no modo DUO");
    let t = d.tempo;
    let p = "Am9 | D13 | Gmaj9 | C9";
    d.syn("orgao", -6.0, "OscMode=14 Waveform=4 Wavetable=0 OscCtrl=0.35 FilterOn=0 Release=0.08 rotary:0.3 room:0.15", vec![t.acordes(p, "x-..x..x-..x..x.", 57, 90, 0.0, 0, 12), t.acordes(p, SEG, 57, 90, 0.0, 12, 13)]);
    d.syn("guitarra", -7.0, "OscMode=14 Waveform=0 Wavetable=3 OscCtrl=0.55 FilterOn=0 Decay=0.25 Sustain=0.1 Release=0.06 SynthPan=-0.3 wah:1.8:0.7 delay:0.75:0.25:0.2:1", vec![t.acordes(p, "..xo.xo...xo.x.o", 64, 95, 0.01, 2, 12)]);
    d.syn("baixo", -2.5, "OscMode=14 Waveform=0 Wavetable=1 OscCtrl=0.4 EnvOscCtrl=0.3 FEnvOn=1 FEnvDecay=0.15 FEnvSustain=0 FilterOn=0 Decay=0.7 Sustain=0.5 Release=0.05 VoiceMode=1 comp:0.6:1", vec![t.baixo(p, "R..R.8R.7.8.5.n.", 28, 105, 0, 12), t.baixo(p, RR, 28, 100, 12, 13)]);
    d.syn("metal", -9.0, "OscMode=14 Waveform=1 Wavetable=4 OscCtrl=0.5 FilterOn=0 Decay=0.3 Sustain=0 Release=0.3 ArpMode=1 ArpRange=2 ArpSyncMode=4 ArpPattern=6 SynthPan=0.3 delay:0.75:0.4:0.3:1 hall:0.2", vec![t.segura(p, 69, 85, 4, 12)]);
    d.syn("solo", -2.5, "OscMode=14 Waveform=2 Wavetable=2 OscCtrl=0.3 FilterType=5 Cutoff=4000 Decay=1 Sustain=0.7 Release=0.15 VoiceMode=3 Glide=0.03 VibMode=2 VibDepth=22 pedal:0.2 delay:0.75:0.3:0.22:1 hall:0.18", vec![t.melodia(
        "C6:.5 B5:.5 A5:.5 E5:1 G5:.5 A5:1 | F#5:.5 A5:.5 B5:.5 C6:1 B5:.5 A5:1 | D6:.5 B5:.5 A5:.5 F#5:1 G5:.5 B5:1 | Bb5:.5 G5:.5 E5:.5 D5:1.5 E5:1 | A5:.25 B5:.25 C6:.5 E6:1 D6:.5 C6:.5 A5:1 | B5:.5 C6:.5 B5:.5 F#5:1 E5:.5 F#5:1 | G5:.25 A5:.25 B5:.5 D6:1 F#6:.5 E6:.5 D6:1 | E6:.5 D6:.5 Bb5:.5 G5:1 E5:.5 G5:1 | A5:4", 100, 4), t.gira("BEND", -1.0, 0.0, 6.0, 6.08), t.gira("BEND", -1.0, 0.0, 10.12, 10.25)]);
    d.bumbo(0.0, "x..x..x...x..x..", 0, 12);
    d.caixa(-3.0, "....x..o.o..x..o", 0, 12);
    d.chimbal(-13.0, "x.xxx.xxx.xxx.xx", 0, 12);
    v.push(d);

    // ------------------------------------------------------------------ 16
    let mut d = Demo::nova("16-ensemble", "ENSEMBLE", "Espacial anos 70", 100.0, 4.0, 0.0, 13.0,
        "cordas de Solina em PHASER lento, violas e contrabaixo do mesmo motor, sequência no arpejador com delay ping-pong, solo de metais; fita no master");
    let t = d.tempo;
    let p = "Dm | Bb | F | C";
    d.syn("solina", -4.0, "OscMode=15 Waveform=0 OscCtrl=0.9 FilterType=0 Cutoff=6500 Attack=0.35 Release=1.2 VelAmp=0 phaser:0.18:0.6 hall:0.3 fita:2", vec![t.segura("Dm7 | Bbmaj7 | F | Cadd9", 60, 85, 0, 13)]);
    d.syn("violas", -9.0, "OscMode=15 Waveform=1 OscCtrl=0.7 FilterType=1 Cutoff=2500 Attack=0.4 Release=1 hall:0.3 fita:2", vec![t.segura(p, 50, 85, 4, 13)]);
    d.syn("sequencia", -6.0, "OscMode=15 Waveform=2 OscCtrl=0.3 FilterType=12 Cutoff=1200 Resonance=0.45 FilterEnv=0.5 Decay=0.18 Sustain=0 Release=0.12 ArpMode=1 ArpRange=2 ArpSyncMode=4 LfoDest=0 LfoRate=0.08 LfoAmount=0.3 delay:0.75:0.5:0.4:1", vec![t.segura(p, 50, 95, 0, 12)]);
    d.syn("contrabaixo", -4.0, "OscMode=15 Waveform=3 OscCtrl=0.2 FilterType=2 Cutoff=700 Resonance=0.2 Decay=0.5 Sustain=0.6 Release=0.1 VoiceMode=1 comp:0.4", vec![t.baixo(p, "R.R.R.R.R.R.R.R.", 33, 95, 4, 12), t.baixo(p, RR, 33, 90, 12, 13)]);
    d.syn("solo", -2.5, "OscMode=15 Waveform=4 OscCtrl=0.5 FilterType=12 Cutoff=3000 Attack=0.06 Release=0.4 VoiceMode=2 Glide=0.08 VibMode=2 VibDepth=22 delay:0.75:0.35:0.3:1 hall:0.3 fita:2", vec![t.melodia(
        "A5:2 G5:.5 F5:.5 E5:1 | D5:3 F5:1 | A5:1.5 Bb5:.5 C6:2 | G5:3 E5:1 | F5:1.5 E5:.5 D5:1 A5:1 | Bb5:2 A5:1 F5:1 | C6:1.5 A5:.5 F5:2 | E5:1 G5:1 C6:1 E5:1_ | D5:4", 95, 4)]);
    d.bumbo(-0.5, "x...x...x...x...", 4, 12);
    d.chimbal(-13.0, "..x...x...x...x.", 4, 12);
    d.caixa(-7.0, "....x.......x...", 8, 12);
    d.prato(-11.0, &[4, 8, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 17
    let mut d = Demo::nova("17-formantes", "FORMANTES", "Coro sintético", 88.0, 4.0, 0.0, 13.0,
        "coro que muda de vogal (OSC CTRL), voz solista glotal com vibrato, sussurro no arpejador, baixo de voz masculina, catedral");
    let t = d.tempo;
    let p = "Bbadd9 | F/A | Gm7 | Ebmaj7,F";
    d.syn("coro", -3.0, "OscMode=16 Waveform=4 Wavetable=2 OscCtrl=0.0 FilterType=13 Cutoff=8000 Attack=0.25 Release=0.9 VibMode=2 VibDepth=10 chorus:0.5:0.4 cathedral:0.35", vec![t.segura(p, 58, 85, 0, 13), t.gira("OscCtrl", 0.0, 0.25, 0.0, 2.0), t.gira("OscCtrl", 0.25, 0.75, 2.0, 5.0), t.gira("OscCtrl", 0.75, 0.0, 6.0, 9.0), t.gira("OscCtrl", 0.0, 0.75, 9.0, 12.0)]);
    d.syn("baixo", -4.5, "OscMode=16 Waveform=1 Wavetable=0 OscCtrl=0.75 Decay=0.6 Sustain=0.6 Release=0.1 VoiceMode=1 comp:0.5 room:0.15", vec![t.baixo(p, "R--.r-R-..R-5-8-", 34, 100, 2, 12), t.baixo(p, RR, 34, 95, 12, 13)]);
    d.syn("sussurro", -11.0, "OscMode=16 Waveform=3 Wavetable=5 OscCtrl=0.5 Decay=0.1 Sustain=0 Release=0.08 ArpMode=4 ArpSyncMode=4 ArpPattern=1 LfoDest=2 LfoRate=0.7 LfoAmount=0.8 pan:0.8:0.7 delay:0.75:0.4:0.3:1", vec![t.segura(p, 65, 95, 4, 12)]);
    d.syn("solista", -2.0, "OscMode=16 Waveform=1 Wavetable=6 OscCtrl=0.0 FilterType=13 Cutoff=9000 Attack=0.05 Release=0.25 VoiceMode=2 Glide=0.07 VibMode=2 VibDepth=28 LfoDest=2 LfoRate=0.19 LfoAmount=0.6 delay:1:0.25:0.18:1 cathedral:0.3", vec![t.melodia(
        "D5:1.5 F5:.5 Bb5:2 | A5:1.5 G5:.5 F5:1 C5:1 | D5:1 F5:.5 G5:.5 Bb5:2 | G5:1 Bb5:1 A5:1 F5:1 | D6:2 C6:1 Bb5:1 | C6:1.5 A5:.5 F5:2 | Bb5:1 A5:.5 G5:.5 F5:1 D5:1 | Eb5:1 G5:1 F5:1 A5:1_ | Bb5:4", 95, 4)]);
    d.bumbo(-1.5, "x.....x...x.....", 4, 12);
    d.palmas(-6.0, "....x.......x...", 4, 12);
    d.chimbal(-14.0, "x.o.x.o.x.o.x.oo", 8, 12);
    v.push(d);

    // ------------------------------------------------------------------ 18
    let mut d = Demo::nova("18-banco-de-filtros", "BANCO DE FILTROS", "Percussão afinada", 106.0, 4.0, 0.0, 13.0,
        "ressonadores harmônicos, de vidro, metal e sino excitados por serra e ruído; duas marimbas de arpejador em ritmos diferentes, AUTO-WAH e reverb de mola");
    let t = d.tempo;
    let p = "Dm9 | Dm9 | Fadd9 | Cadd9";
    d.syn("ressonadores", -6.0, "OscMode=17 Waveform=0 Wavetable=0 OscCtrl=0.6 Attack=0.3 Release=1.2 chorus:0.3:0.4 cathedral:0.35", vec![t.segura(p, 53, 85, 0, 13), t.gira("OscCtrl", 0.25, 0.8, 0.0, 12.0)]);
    d.syn("arpejo 1", -4.5, "OscMode=17 Waveform=0 Wavetable=3 OscCtrl=0.55 Decay=0.22 Sustain=0 Release=0.2 ArpMode=1 ArpRange=2 ArpSyncMode=4 ArpPattern=4 SynthPan=-0.3 awah:3:0.4 spring:0.25", vec![t.segura(p, 57, 95, 0, 12)]);
    d.syn("arpejo 2", -7.0, "OscMode=17 Waveform=0 Wavetable=6 OscCtrl=0.8 Decay=0.3 Sustain=0 Release=0.3 ArpMode=2 ArpRange=2 ArpSyncMode=4 ArpPattern=7 SynthPan=0.35 delay:0.75:0.4:0.3:1 hall:0.2", vec![t.segura(p, 65, 88, 2, 12)]);
    d.syn("baixo", -4.0, "OscMode=17 Waveform=0 Wavetable=1 OscCtrl=0.35 FilterType=1 Cutoff=1500 Decay=0.5 Sustain=0.3 Release=0.08 VoiceMode=1 comp:0.5", vec![t.baixo(p, "R..R....R..R..5.", 33, 104, 2, 12), t.baixo(p, RR, 33, 95, 12, 13)]);
    d.syn("melodia", -2.5, "OscMode=17 Waveform=0 Wavetable=2 OscCtrl=0.7 Attack=0.01 Decay=1.5 Sustain=0.5 Release=0.4 VibMode=2 VibDepth=14 delay:0.75:0.35:0.25:1 hall:0.3", vec![t.melodia(
        "D5:.75 F5:.75 A5:.5 G5:1 E5:1 | F5:.75 E5:.75 D5:2.5 | C5:.75 F5:.75 A5:.5 C6:2 | G5:.75 E5:.75 D5:.5 E5:2 | D5:.75 F5:.75 A5:.5 C6:1 A5:1 | D6:.75 C6:.75 A5:2.5 | G5:.75 A5:.75 C6:.5 A5:1 F5:1 | E5:.75 G5:.75 E5:.5 C5:2 | D5,A5:4", 96, 4)]);
    d.syn("metal", -11.0, "OscMode=17 Waveform=1 Wavetable=4 OscCtrl=0.7 Decay=0.15 Sustain=0 Release=0.12 SynthPan=0.2 spring:0.3", vec![t.bateria("x..x..x...x.x...", 79, 95, 4, 12)]);
    d.syn("sino", -12.0, "OscMode=17 Waveform=3 Wavetable=2 OscCtrl=0.9 Decay=1.5 Sustain=0 Release=1.5 hall:0.4", vec![t.bateria("x...............", 74, 95, 4, 13)]);
    d.bumbo(-0.5, "x.....x.x.....x.", 2, 12);
    d.chimbal(-14.0, "o.x.o.xxo.x.o.xo", 4, 12);
    v.push(d);

    // ------------------------------------------------------------------ 19
    let mut d = Demo::nova("19-acoplados", "ACOPLADOS", "Dubstep melódico", 140.0, 4.0, 0.0, 17.0,
        "baixo com o acoplamento mexido pelo LFO (triângulo, quadrada, S&H e serra), combo de guitarra (AMP com microfone), acordes largos em DETUNE, arpejo aleatório");
    let t = d.tempo;
    let p = "Fm9 | Dbmaj7 | Abadd9 | Eb";
    d.syn("acordes", -6.0, "OscMode=18 Waveform=0 Wavetable=1 OscCtrl=0.25 FilterType=13 Cutoff=5000 Attack=0.2 Release=1 detune:0.7:0.6 hall:0.35", vec![t.segura(p, 56, 85, 0, 17)]);
    d.syn("arpejo", -7.0, "OscMode=18 Waveform=1 Wavetable=2 OscCtrl=0.2 Decay=0.25 Sustain=0 Release=0.25 ArpMode=4 ArpRange=2 ArpSyncMode=2 delay:0.75:0.5:0.4:1 hall:0.3", vec![t.segura(p, 65, 90, 0, 16)]);
    d.syn("baixo", -1.0, "OscMode=18 Waveform=3 Wavetable=1 OscCtrl=0.35 LfoDest=2 LfoShape=0 LfoRate=4.667 LfoAmount=0.7 FilterType=7 Cutoff=1600 Resonance=0.3 Release=0.08 VoiceMode=2 Glide=0.05 rig:4:0.5:2:0.5:1 comp:0.6", vec![t.baixo(p, "R-------R---8---", 29, 108, 4, 16), t.baixo(p, RR, 29, 100, 16, 17),
        t.muda("LfoRate", 7.0, 6.0), t.muda("LfoShape", 2.0, 7.0), t.muda("LfoRate", 4.667, 8.0), t.muda("LfoShape", 3.0, 9.0), t.muda("LfoRate", 9.333, 9.5), t.muda("LfoShape", 4.0, 10.0), t.muda("LfoRate", 4.667, 11.0), t.muda("LfoShape", 0.0, 12.0), t.muda("LfoRate", 7.0, 13.5), t.muda("LfoShape", 1.0, 15.0), t.muda("LfoAmount", 0.0, 16.0)]);
    d.syn("solo", -3.0, "OscMode=18 Waveform=0 Wavetable=0 OscCtrl=0.3 Attack=0.02 Decay=1.5 Sustain=0.6 Release=0.4 VibMode=2 VibDepth=18 delay:0.75:0.4:0.3:1 hall:0.35", vec![t.melodia(
        "C6:3 Ab5:1 | F5:2 Ab5:2 | C6:1.5 Bb5:.5 Ab5:1 Eb5:1 | G5:2 Bb5:2 | C6:2 Eb6:1 C6:1 | Db6:1.5 C6:.5 Ab5:2 | Bb5:1 C6:1 Ab5:1 Eb5:1 | G5:1 Bb5:1 G5:2 | F5,C6:4", 92, 8)]);
    d.bumbo(1.0, "x.........x.....", 4, 16);
    d.caixa(0.0, "........x.......", 4, 16);
    d.chimbal(-13.0, "x.o.x.oox.o.xoxo", 4, 16);
    d.prato(-11.0, &[4, 8, 12, 16]);
    v.push(d);

    // ------------------------------------------------------------------ 20
    let mut d = Demo::nova("20-ruido", "RUÍDO", "Tudo feito de ruído", 100.0, 4.0, 0.06, 13.0,
        "nenhum oscilador comum: melodia, acordes e baixo são ruído afinado na nota, o mar é ruído rosa no filtro BP, arpejo de ruído com delay, bateria inteira em ruído");
    let t = d.tempo;
    let p = "Am9 | Em7 | Fmaj9 | C,G";
    d.syn("mar", -9.0, "OscMode=19 Waveform=1 OscCtrl=0.5 FilterType=3 Cutoff=700 Resonance=0.2 LfoDest=0 LfoRate=0.16 LfoAmount=0.5 Attack=1 Release=2.5 pan:0.13:0.6 cathedral:0.35", vec![t.acordes("A5", SEG, 57, 80, 0.0, 0, 13)]);
    d.syn("acordes", -5.0, "OscMode=19 Waveform=4 OscCtrl=0.9 Attack=0.3 Release=1 chorus:0.4:0.4 hall:0.4", vec![t.segura(p, 57, 85, 0, 13)]);
    d.syn("arpejo", -6.0, "OscMode=19 Waveform=4 OscCtrl=0.85 Decay=0.2 Sustain=0 Release=0.2 ArpMode=3 ArpRange=2 ArpSyncMode=4 ArpPattern=3 delay:0.75:0.45:0.35:1 hall:0.2", vec![t.segura(p, 64, 92, 2, 12)]);
    d.syn("baixo", -3.0, "OscMode=19 Waveform=4 OscCtrl=0.95 FilterType=0 Cutoff=2500 Release=0.1 VoiceMode=1 lp:0.2 comp:0.6", vec![t.baixo(p, "R-.R-.R-..R-8-..", 33, 105, 2, 12), t.baixo(p, RR, 33, 100, 12, 13)]);
    d.syn("melodia", -1.5, "OscMode=19 Waveform=4 OscCtrl=1 Attack=0.03 Release=0.35 VibMode=2 VibDepth=20 delay:0.75:0.35:0.25:1 hall:0.35", vec![t.melodia(
        "E5:1.5 C5:.5 B4:1 C5:1 | D5:1 E5:1 G5:2 | A5:1.5 G5:.5 E5:1 C5:1 | E5:1 G5:1 D5:2 | C6:1.5 B5:.5 A5:1 E5:1 | G5:1.5 E5:.5 D5:2 | C5:1 E5:1 A5:1 G5:1 | E5:1 G5:1 B5:2 | A5:4", 100, 4)]);
    d.syn("bumbo", -1.0, "OscMode=19 Waveform=2 OscCtrl=0.1 FilterType=2 Cutoff=140 Resonance=0.55 Decay=0.22 Sustain=0 Release=0.15 comp:0.6:1 trafo:4", vec![t.bateria("x.....x.x.......", 36, 120, 2, 12)]);
    d.syn("vento", -13.0, "OscMode=19 Waveform=3 OscCtrl=0.6 FilterType=4 Cutoff=3000 Resonance=0.3 Attack=1.8 Release=0.1 hp:0.3 hall:0.3", vec![t.acordes("A5 | A5 | A5 | A5", "........x-------", 69, 90, 0.0, 3, 4), t.acordes("A5", "........x-------", 69, 90, 0.0, 7, 8), t.acordes("A5", "........x-------", 69, 90, 0.0, 11, 12)]);
    d.caixa(-3.0, "....x.......x..o", 4, 12);
    d.chimbal(-12.0, "x.oxx.oxx.oxx.ox", 2, 12);
    d.prato(-11.0, &[4, 8, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 21
    let mut d = Demo::nova("21-ressintese", "RESSÍNTESE", "Lo-fi hip hop", 82.0, 4.0, 0.3, 13.0,
        "piano, Wurlitzer, Pianet e CP-80 refeitos por parciais; o GRAND congelado vira pad, arpejo de Pianet, fita e transformador, som escuro de vinil");
    let t = d.tempo;
    let p = "Dm9 | G13 | Cmaj9 | Am9";
    d.syn("wurli", -3.5, "OscMode=20 Waveform=0 Wavetable=2 FilterType=0 Cutoff=3500 Release=0.3 trem:4.5:0.35 small:0.15 room:0.2 fita:4", vec![t.acordes(p, "x-----o-..x-----", 55, 85, 0.03, 0, 12), t.acordes(p, SEG, 55, 75, 0.08, 12, 13)]);
    d.syn("congelado", -11.0, "OscMode=20 Waveform=4 Wavetable=0 OscCtrl=0.35 FilterType=1 Cutoff=1800 Attack=0.8 Release=1.5 ensemble:0.4:0.4 hall:0.35 fita:4", vec![t.segura(p, 60, 80, 2, 13)]);
    d.syn("piano", -3.0, "OscMode=20 Waveform=0 Wavetable=0 FilterType=0 Cutoff=5000 Release=0.4 delay:0.75:0.3:0.2:1 hall:0.25 fita:4", vec![t.melodia(
        "-:.5 A5:.5 F5:.5 E5:1 D5:.5 F5:1 | E5:1.5 D5:.5 B4:2 | -:.5 G5:.5 E5:.5 D5:1 B4:.5 D5:1 | C5:2.5 -:1.5 | -:.5 C6:.5 A5:.5 F5:1 E5:.5 A5:1 | G5:1 F5:.5 E5:1 D5:.5 B4:1 | E5:1 G5:1 B5:1.5 A5:.5 | G5:1 E5:1 C5:2 | A4,E5:4", 85, 4)]);
    d.syn("pianet", -9.0, "OscMode=20 Waveform=3 Wavetable=3 FilterType=0 Cutoff=4000 Decay=0.4 Sustain=0 Release=0.2 ArpMode=3 ArpRange=2 ArpSyncMode=2 ArpPattern=2 SynthPan=0.35 delay:0.75:0.4:0.35:1 spring:0.2", vec![t.segura(p, 67, 80, 4, 12)]);
    d.syn("baixo", -4.0, "OscMode=20 Waveform=2 Wavetable=1 FilterType=2 Cutoff=600 Release=0.1 VoiceMode=1 comp:0.6 fita:4", vec![t.baixo(p, "R-----r-..R-5-n-", 33, 100, 2, 12), t.baixo(p, RR, 33, 90, 12, 13)]);
    d.bumbo(0.0, "x......xx.......", 2, 12);
    d.caixa(-4.0, "....x.......x...", 2, 12);
    d.chimbal(-14.0, "x.x.x.x.x.x.x.xo", 2, 12);
    v.push(d);

    // ------------------------------------------------------------------ 34 (o motor 21, que entrou depois dos órgãos)
    let mut d = Demo::nova("34-vco-sub", "VCO SUB", "Electro anos 80", 124.0, 4.0, 0.0, 13.0,
        "um oscilador com serra, pulso e sub, no estilo do SH-101: baixo de pulso com sub de 1 oitava, lead de serra com portamento, pulso com o LFO na largura e arpejo com o envelope disparado pelo LFO");
    let t = d.tempo;
    let p = "Am | F | C | G";
    d.syn("baixo", -3.0, "OscMode=21 Waveform=0 VcoSawLevel=0 VcoPulseLevel=0.8 SubLevel=0.7 OscCtrl=0.2 FilterType=6 Cutoff=600 Resonance=0.35 FilterEnv=0.5 Decay=0.3 Sustain=0.3 Release=0.06 VoiceMode=1 VelAmp=0 comp:0.6", vec![t.baixo(p, "R.R.R-.RR.R.R-8.", 33, 105, 2, 12), t.baixo(p, RR, 33, 100, 12, 13)]);
    d.syn("pulso", -11.0, "OscMode=21 Waveform=1 VcoSawLevel=0 VcoPulseLevel=1 SubLevel=0.4 OscCtrl=0.3 LfoDest=2 LfoRate=0.8 LfoAmount=0.5 FilterType=6 Cutoff=3000 Resonance=0.2 Attack=0.2 Sustain=0.9 Release=0.5 chorus:0.5:0.4 hall:0.3", vec![t.segura(p, 57, 80, 0, 13)]);
    d.syn("gatilho", -9.0, "OscMode=21 Waveform=3 VcoSawLevel=1 SubLevel=0.5 EnvLfoTrigOn=1 LfoDest=3 LfoRate=8 FilterType=6 Cutoff=900 Resonance=0.5 FilterEnv=0.6 Decay=0.12 Sustain=0 Release=0.05 SynthPan=-0.3 delay:0.75:0.35:0.25:1", vec![t.segura(p, 64, 90, 4, 12)]);
    d.syn("lead", -4.0, "OscMode=21 Waveform=0 VcoSawLevel=1 SubLevel=0.3 FilterType=6 Cutoff=2200 Resonance=0.4 FilterEnv=0.35 Decay=0.6 Sustain=0.6 Release=0.15 VoiceMode=2 Glide=0.06 GlideMode=1 VibMode=2 VibRate=5 VibDepth=8 delay:0.75:0.3:0.2:1 hall:0.25", vec![t.melodia(
        "-:4 | -:4 | E5:1.5 C5:.5 A4:1 C5:1 | D5:1 C5:1 B4:2 | E5:1.5 G5:.5 E5:1 C5:1 | A5:1.5 G5:.5 E5:2 | C5:1 E5:1 G5:1 E5:1 | D5:1 B4:1 G4:2 | A4:4", 100, 4)]);
    d.bumbo(0.0, "x...x...x...x...", 2, 12);
    d.caixa(-4.0, "....x.......x...", 2, 12);
    d.chimbal(-13.0, "..x...x...x...x.", 2, 12);
    v.push(d);

    // ------------------------------------------------------------------ 35 (o motor 22, que entrou depois dos órgãos)
    let mut d = Demo::nova("35-vpm", "VPM", "Synthpop digital", 116.0, 4.0, 0.0, 13.0,
        "fase variável com modelador, no estilo do MOD-7: sino de seno com razão 3,5, baixo de dobra com o envelope abrindo, lead em anel com vibrato e pad de Chebyshev");
    let t = d.tempo;
    let p = "Em9 | Cmaj7 | G6 | D/F#";
    d.syn("sino", -7.0, "OscMode=22 Waveform=0 Wavetable=6 OscCtrl=0.55 FilterType=1 Cutoff=8000 Decay=2.5 Sustain=0.15 Release=1.6 delay:0.75:0.35:0.25:1 hall:0.3", vec![t.acordes(p, "x-----x---x-----", 64, 80, 0.02, 0, 12), t.acordes(p, SEG, 64, 70, 0.05, 12, 13)]);
    d.syn("pad", -12.0, "OscMode=22 Waveform=1 Wavetable=1 OscCtrl=0.3 FilterType=1 Cutoff=3000 Attack=0.6 Sustain=0.9 Release=1.4 ensemble:0.4:0.4 hall:0.35", vec![t.segura(p, 55, 75, 2, 13)]);
    d.syn("baixo", -3.0, "OscMode=22 Waveform=2 Wavetable=0 OscCtrl=0.6 FilterType=2 Cutoff=900 Resonance=0.2 FilterEnv=0.4 Decay=0.35 Sustain=0.4 Release=0.08 VoiceMode=1 FEnvOn=1 FEnvDecay=0.3 FEnvSustain=0.2 comp:0.6", vec![t.baixo(p, "R-.R-.R-..R-5-r-", 40, 105, 2, 12), t.baixo(p, RR, 40, 95, 12, 13)]);
    d.syn("lead", -4.0, "OscMode=22 Waveform=4 Wavetable=9 OscCtrl=0.5 FilterType=13 Cutoff=5000 Sustain=0.8 Release=0.2 VoiceMode=2 Glide=0.04 VibMode=2 VibRate=5.5 VibDepth=10 delay:0.75:0.3:0.2:1 hall:0.25", vec![t.melodia(
        "-:4 | -:4 | B5:1.5 A5:.5 G5:1 E5:1 | F#5:1 G5:1 A5:2 | B5:1.5 D6:.5 B5:1 G5:1 | E5:1.5 G5:.5 F#5:2 | E5:1 G5:1 B5:1 A5:1 | G5:1 F#5:1 D5:2 | E5:4", 95, 4)]);
    d.bumbo(0.0, "x...x...x...x...", 2, 12);
    d.caixa(-4.0, "....x.......x...", 2, 12);
    d.chimbal(-13.0, "..x...x...x...xo", 2, 12);
    v.push(d);
    v
}

fn pianos() -> Vec<Demo> {
    let mut v = Vec::new();
    // ------------------------------------------------------------------ 22
    let mut d = Demo::nova("22-piano-acustico", "PIANO (amostras)", "Balada solo", 68.0, 4.0, 0.0, 9.0,
        "tocador de amostras com 5 camadas de força, pedal, ressonância das cordas, tampo e hall; sem Nord aqui, toca o Salamander Grand (gravação livre)");
    d.precisa_piano = true;
    let t = d.tempo;
    let p = "Dbmaj9 | Ab/C | Bbm9 | Gbmaj9,Ab | Dbmaj9 | Ab/C | Bbm9,Ebm9 | Gbmaj9,Ab7 | Dbadd9";
    d.pno("piano", 0.0, "PianoModel=0 PianoResonance=0.7 PianoSoundboard=0.4 PianoStrRes=1 PianoWarmth=0.2 PianoTimbre=2 comp:0.2 hall:0.22", vec![
        t.baixo(p, "R-5-8-----5-8-5-", 37, 62, 0, 8), t.baixo(p, RR, 25, 70, 8, 9), t.acordes(p, "....x---o---x---", 56, 52, 0.02, 0, 8), t.acordes(p, SEG, 56, 58, 0.12, 8, 9),
        t.melodia("F5:1.5 Eb5:.5 Ab5:2 | -:.5 Eb5:.5 F5:.5 Gb5:.5 Eb5:2 | Db5:1 F5:1 C6:1.5 Bb5:.5 | Ab5:1 Gb5:.5 F5:.5 Eb5:2 | F5,Ab5:1.5 Eb5:.5 C6:1! Db6:1! | C6:1! Ab5:.5 Gb5:.5 Eb5:2 | F5:.5 Ab5:.5 Db6:1! F6:1! Db6:.5 Bb5:.5 | Bb5:1 Ab5:.5 F5:.5 Gb5:1 C5:1 | Db5,F5,Ab5:4", 78, 0), t.pedal(2.0, 0, 8)]);
    v.push(d);

    // ------------------------------------------------------------------ 23
    let mut d = Demo::nova("23-rhodes-mk1", "RHODES MK I", "Neo soul", 86.0, 4.0, 0.28, 13.0,
        "timbre medido num Rhodes de 1977 gravado, PHASER, AMP TWIN, pré e gabinete com microfone de FITA, fita no master; arpejo e baixo do synth");
    let t = d.tempo;
    let p = "Ebm9 | Ab13 | Dbmaj9 | Gbmaj9,F7#9";
    d.pno("rhodes", -1.5, "PianoModel=1 EpBark=0.6 EpPickup=0.8 EpBell=0.7 twin:0.3 phaser:0.35:0.45 rig:1:0.35:1:0.3:3 PianoRigPreTone=0.6 eq:0:1:5 room:0.18 fita:2", vec![t.acordes(p, "x-----x-..xo----", 54, 82, 0.02, 0, 12), t.acordes(p, SEG, 54, 74, 0.08, 12, 13), t.pedal(4.0, 0, 12),
        t.melodia("-:.5 Bb5:.5 Db6:.5 Bb5:1 Ab5:.5 F5:1 | Gb5:.75 F5:.25 Eb5:1 C5:2 | -:.5 F5:.5 Ab5:.5 C6:1 Ab5:.5 Eb5:1 | F5:1 Bb5:1 A5:.5 Ab5:.5 Eb5:1 | -:.5 Db6:.5 Eb6:.5 Db6:1 Bb5:.5 F5:1 | C6:.75 Bb5:.25 Gb5:1 F5:2 | Eb5:.5 F5:.5 Ab5:.5 C6:1.5 Eb6:1 | Db6:1 Bb5:1 A5:1 Ab5:1 | Gb5,Bb5:4", 92, 4)]);
    d.syn("baixo", -4.0, "Waveform=3 SubLevel=0.3 FilterType=2 Cutoff=700 FilterEnv=0.3 Decay=0.5 Sustain=0.6 Release=0.08 VoiceMode=2 Glide=0.05 comp:0.5", vec![t.baixo(p, "R--.r-R-..5-8-n-", 31, 100, 2, 12), t.baixo(p, RR, 31, 95, 12, 13)]);
    d.syn("arpejo", -13.0, "OscMode=10 Waveform=1 OscCtrl=0.5 FilterType=6 Cutoff=1500 Decay=0.2 Sustain=0 Release=0.2 ArpMode=3 ArpRange=2 ArpSyncMode=2 delay:0.75:0.5:0.4:1 hall:0.3", vec![t.segura(p, 66, 85, 4, 12)]);
    d.bumbo(0.0, "x.....x..x......", 2, 12);
    d.caixa(-4.0, "....x..o....x...", 2, 12);
    d.chimbal(-14.0, "x.x.x.xox.x.x.x.", 2, 12);
    v.push(d);

    // ------------------------------------------------------------------ 24
    let mut d = Demo::nova("24-suitcase", "RHODES SUITCASE", "Soul jazz", 96.0, 4.0, 0.2, 13.0,
        "vibrato estéreo do Suitcase (as duas lâmpadas), gabinete próprio com microfone, compressor; as notas passam de um lado para o outro");
    let t = d.tempo;
    let p = "Fm9 | Bb13 | Ebmaj9 | Abmaj7,C7#9";
    d.pno("suitcase", -1.5, "PianoModel=2 lamp:4.6:0.75 rig:2:0.3:1:0.25:2 comp:0.35 stage:0.18", vec![t.acordes(p, "x--x--..x-o-....", 55, 82, 0.01, 0, 12), t.acordes(p, SEG, 55, 74, 0.08, 12, 13),
        t.melodia("C6:.5 Bb5:.5 Ab5:.5 G5:1.5 Eb5:1 | D5:.5 F5:.5 G5:.5 C6:1.5 Bb5:1 | G5:.5 Bb5:.5 D6:.5 F6:1.5 D6:1 | C6:1 G5:1 Bb5:1 E5:1 | Ab5:.25 Bb5:.25 C6:.5 Eb6:1 D6:.5 C6:.5 Ab5:1 | G5:.5 F5:.5 D5:1 -:.5 F5:.5 G5:1 | Bb5:.25 C6:.25 D6:.5 Eb6:1 D6:.5 Bb5:.5 G5:1 | Eb5:1 G5:1 E5:1 Bb4:1 | C5,G5:4", 94, 4)]);
    d.syn("baixo", -4.0, "OscMode=7 Waveform=0 OscCtrl=0.25 FilterType=1 Cutoff=1500 Release=0.1 comp:0.5", vec![t.baixo(p, "R---3---5---n---", 29, 100, 0, 12), t.baixo(p, RR, 29, 95, 12, 13)]);
    d.syn("arpejo", -13.0, "OscMode=13 Waveform=2 OscCtrl=0.7 Decay=0.3 Sustain=0 Release=0.3 ArpMode=1 ArpRange=2 ArpSyncMode=3 delay:0.667:0.4:0.35:1 hall:0.25", vec![t.segura(p, 67, 82, 8, 12)]);
    d.bumbo(-3.0, "x.....x.x.......", 0, 12);
    d.caixa(-6.0, "....x..o.o..x..o", 0, 12);
    d.chimbal(-12.0, "x...x.xox...x.xo", 0, 12);
    v.push(d);

    // ------------------------------------------------------------------ 25
    let mut d = Demo::nova("25-wurlitzer", "WURLITZER 200A", "Pop rock anos 70", 104.0, 4.0, 0.0, 13.0,
        "tremolo, PEDAL OD, válvula 12AX7 e combo valvulado com microfone DINÂMICO, mola; o DRIVE sobe na segunda parte");
    let t = d.tempo;
    let p = "Gm7 | Eb | Bb | Dm7,C";
    d.pno("wurli", -0.5, "PianoModel=3 EpBark=0.6 EpPickup=0.8 pedal:0.5 trem:5.6:0.45 rig:5:0.35:4:0.35:1 PianoRigPreTone=0.7 PianoRigMicPos=0.1 eq:-2:2:6 spring:0.2", vec![t.acordes(p, "x-x-x-x-x-x-x-x-", 55, 84, 0.0, 0, 12), t.acordes(p, SEG, 55, 88, 0.02, 12, 13), t.gira("PianoRigPreDrive", 0.1, 0.3, 4.0, 9.0),
        t.melodia("D6:.5 C6:.5 Bb5:1 G5:.5 Bb5:1.5 | G5:1 Bb5:1 Eb6:1.5 D6:.5 | D6:.5 C6:.5 Bb5:1 F5:2 | A5:1 F5:1 G5:1 E5:1 | D6:.5 F6:.5 D6:1 Bb5:.5 G5:1.5 | Bb5:1 C6:1 Bb5:1 G5:1 | F5:.5 Bb5:.5 D6:1 F6:2 | F6:1 D6:1 E6:1 C6:1 | D6,G5:4", 100, 4)]);
    d.syn("baixo", -3.0, "Waveform=0 FilterType=2 Cutoff=600 FilterEnv=0.3 Decay=0.5 Sustain=0.6 Release=0.06 VoiceMode=1 comp:0.5", vec![t.baixo(p, "R.R.R.R.R.R.5.n.", 31, 100, 2, 12), t.baixo(p, RR, 31, 100, 12, 13)]);
    d.syn("arpejo", -12.0, "Waveform=2 OscCtrl=0.5 FilterType=5 Cutoff=1500 FilterEnv=0.4 Decay=0.2 Sustain=0 Release=0.1 ArpMode=1 ArpRange=2 ArpSyncMode=4 ArpPattern=8 delay:0.75:0.4:0.3:1", vec![t.segura(p, 67, 85, 8, 12)]);
    d.bumbo(0.0, "x.......x.x.....", 2, 12);
    d.caixa(-1.5, "....x.......x...", 2, 12);
    d.chimbal(-12.0, "x.x.x.x.x.x.x.x.", 2, 12);
    d.prato(-11.0, &[4, 8, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 26
    let mut d = Demo::nova("26-clavinet", "CLAVINET D6", "Funk", 102.0, 4.0, 0.14, 13.0,
        "riff no Clavinet com AUTO-WAH, chaves de captador e filtro trocadas no meio (BRILLIANT, depois MUTE), PEDAL OD e combo transistor, metais do synth");
    let t = d.tempo;
    let riff = "E3:.25 -:.25 E4:.25 D4:.25 -:.25 E3:.25 G3:.25 A3:.25 -:.25 E3:.25 D4:.25 E4:.25 G4:.25 E4:.25 D4:.25 B3:.25 | A3:.25 -:.25 A3:.25 E4:.25 -:.25 G4:.25 A4:.25 -:.25 E4,G4:.5 E4,G4:.25 D4:.25 C#4:.25 A3:.25 G3:.25 D#3:.25";
    let seis = [riff; 6].join(" | ");
    let p = "E7#9 | A9";
    d.pno("clavinet", 0.0, "PianoModel=4 ClavPickup=3 ClavTreble=1 awah:4:0.6 pedal:0.2 comp:0.5:1 rig:6:0.4:5:0.35:1 room:0.12", vec![t.melodia(&seis, 104, 0), t.acordes(p, "x--.............", 52, 112, 0.0, 12, 13),
        t.muda("ClavBrilliant", 1.0, 4.0), t.muda("ClavPickup", 1.0, 4.0), t.muda("ClavMute", 1.0, 8.0), t.muda("ClavMute", 0.0, 10.0), t.muda("ClavPickup", 0.0, 10.0)]);
    d.syn("baixo", -2.5, "Waveform=0 FilterType=2 Cutoff=450 Resonance=0.4 FilterEnv=0.6 Decay=0.2 Sustain=0.3 Release=0.05 VoiceMode=1 SubLevel=0.4 comp:0.6:1", vec![t.baixo(p, "R..R....R.R..7.8", 28, 108, 2, 12), t.baixo(p, "R--.............", 28, 110, 12, 13)]);
    d.syn("metais", -5.0, "Waveform=0 Unison=1 FilterType=10 Cutoff=1300 FilterEnv=0.55 FEnvOn=1 FEnvAttack=0.03 FEnvDecay=0.4 FEnvSustain=0.4 Attack=0.02 Release=0.1 room:0.25", vec![t.acordes(p, "......x.......xx ..x-......x.....", 59, 108, 0.0, 4, 12), t.acordes(p, "x--.............", 59, 115, 0.0, 12, 13)]);
    d.syn("arpejo", -12.0, "OscMode=9 Waveform=0 OscCtrl=0.142857 Decay=0.1 Sustain=0 Release=0.08 ArpMode=4 ArpRange=2 ArpSyncMode=4 ArpPattern=2 SynthPan=0.4 delay:0.75:0.35:0.3:1", vec![t.segura(p, 64, 85, 8, 12)]);
    d.bumbo(0.5, "x..x..x...x..x..", 0, 12);
    d.caixa(-1.5, "....x..o.o..x..o", 0, 12);
    d.chimbal(-12.0, "xoxoxoxoxoxoxoxo", 0, 12);
    v.push(d);

    // ------------------------------------------------------------------ 27
    let mut d = Demo::nova("27-cp70", "YAMAHA CP-70", "Pop de arena", 112.0, 4.0, 0.0, 13.0,
        "CP-70 com CHORUS, AMP TWIN e delay em colcheia pontuada, compressor, PA limpo com CONDENSADOR; baixo e cordas do synth");
    let t = d.tempo;
    let p = "C | G/B | Am7 | Fadd9";
    d.pno("cp-70", -0.5, "PianoModel=5 chorus:0.7:0.45 comp:0.4 rig:3:0.2:6:0.2:2 PianoRigPreTone=0.4 twin:0.15 eq:-1:1:5 delay:0.75:0.35:0.28:1 hall:0.22", vec![t.melodia(&["G4:.5 C5:.5 E5:.5 G4:.5 C5:.5 E5:.5 G5:.5 E5:.5 | G4:.5 B4:.5 D5:.5 G4:.5 B4:.5 D5:.5 G5:.5 D5:.5 | G4:.5 C5:.5 E5:.5 A4:.5 C5:.5 E5:.5 G5:.5 E5:.5 | A4:.5 C5:.5 F5:.5 G4:.5 C5:.5 F5:.5 A5:.5 G5:.5"; 3].join(" | "), 84, 0),
        t.acordes(p, "x-------....x---", 48, 88, 0.0, 4, 12), t.melodia("G5:1.5 E5:.5 C6:2 | B5:1.5 A5:.5 G5:2 | C6:1 B5:.5 A5:.5 E5:2 | F5:1 A5:1 G5:2 | E6:1.5 D6:.5 C6:2 | D6:1 B5:1 G5:2 | C6:1 E6:1 D6:1 C6:1 | A5:2 B5:2 | C5,G5,C6:4", 100, 4), t.pedal(4.0, 0, 12)]);
    d.syn("baixo", -3.0, "OscMode=10 Waveform=0 FilterType=6 Cutoff=700 FilterEnv=0.3 Decay=0.5 Sustain=0.7 Release=0.06 VoiceMode=1 SubLevel=0.4 comp:0.5", vec![t.baixo(p, "R.R.R.R.R.R.R.R.", 29, 100, 4, 12), t.baixo(p, RR, 29, 100, 12, 13)]);
    d.syn("cordas", -9.0, "OscMode=15 Waveform=0 OscCtrl=0.8 Cutoff=5000 Attack=0.6 Release=1.2 hall:0.35", vec![t.segura(p, 60, 85, 4, 13)]);
    d.syn("arpejo", -13.0, "Waveform=0 FilterType=6 Cutoff=1200 FilterEnv=0.5 Decay=0.15 Sustain=0 Release=0.1 ArpMode=3 ArpRange=2 ArpSyncMode=4 delay:0.75:0.4:0.3:1", vec![t.segura(p, 60, 90, 8, 12)]);
    d.bumbo(0.0, "x...x...x...x...", 4, 12);
    d.caixa(-1.5, "....x.......x...", 4, 12);
    d.chimbal(-13.0, "x.x.x.x.x.x.x.x.", 4, 12);
    d.prato(-11.0, &[4, 8, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 28
    let mut d = Demo::nova("28-cp80", "YAMAHA CP-80", "Rock progressivo", 126.0, 3.5, 0.0, 17.0,
        "compasso 7/8, CP-80 com FLANGER leve e AMP TWIN, arpejo do synth no mesmo compasso, solo Moog por cima, HALL brilhante");
    let t = d.tempo;
    let p = "Em | Em | C | D | Em | G | Am | Bsus4,B";
    let s7 = "x-.x-.x-x-..x-";
    d.pno("cp-80", 0.0, "PianoModel=6 flanger:0.2:0.2 twin:0.25 eq:1:0:2 comp:0.3 hall:0.18:1", vec![t.acordes(p, s7, 59, 98, 0.0, 0, 16), t.baixo(p, "R-.R-.R-R-..R-", 40, 98, 0, 16), t.acordes(p, "x-------------", 59, 104, 0.0, 16, 17), t.baixo(p, "R-------------", 28, 104, 16, 17)]);
    d.syn("baixo", -3.0, "Waveform=0 FilterType=2 Cutoff=700 Resonance=0.25 FilterEnv=0.4 Decay=0.3 Sustain=0.5 Release=0.05 VoiceMode=1 pedal:0.15 comp:0.5", vec![t.baixo(p, "R.RR.RR.R.RR8.", 28, 104, 4, 16), t.baixo(p, "R-------------", 28, 100, 16, 17)]);
    d.syn("solo", -2.5, "Waveform=0 Unison=1 UniDetune=8 FilterType=2 Cutoff=2500 Resonance=0.35 FilterEnv=0.3 Decay=0.6 Sustain=0.7 Release=0.12 VoiceMode=2 Glide=0.05 VibMode=2 VibDepth=25 delay:1:0.3:0.22:1 hall:0.18", vec![t.melodia(
        "B5:1.5 A5:.5 G5:.5 F#5:1 | E5:2 G5:.5 A5:1 | G5:1.5 E5:.5 C5:1.5 | D5:1 F#5:.5 A5:2 | B5:1 E6:1 D6:.5 B5:1 | D6:1.5 B5:.5 G5:1.5 | A5:.5 C6:1 E6:1 D6:.5 C6:.5 | B5:1.5 E6:.5 D#6:1.5_ | E6:3.5", 100, 8)]);
    d.syn("arpejo", -10.0, "Waveform=2 OscCtrl=0.4 FilterType=10 Cutoff=1500 FilterEnv=0.5 Decay=0.15 Sustain=0 Release=0.1 ArpMode=1 ArpRange=2 ArpSyncMode=4 SynthPan=-0.3 delay:0.75:0.35:0.3:1", vec![t.segura(p, 64, 90, 4, 16)]);
    d.bumbo(0.0, "x.....x...x...", 4, 16);
    d.caixa(-1.0, "....x.......x.", 4, 16);
    d.chimbal(-12.0, "x.x.x.x.x.x.x.", 4, 16);
    d.prato(-10.0, &[4, 8, 12, 16]);
    v.push(d);
    v
}

fn orgaos() -> Vec<Demo> {
    let mut v = Vec::new();
    let t12 = "synth do KV no baixo e na bateria";
    // ------------------------------------------------------------------ 29
    let mut d = Demo::nova("29-orgao-b3", "ÓRGÃO B3", "Gospel e blues", 98.0, 4.0, 0.3, 13.0,
        &format!("percussão de 3ª, vibrato C3, Leslie que acelera e freia (a rampa das cornetas), registro que se abre nos drawbars, pré valvulado; {t12}"));
    let t = d.tempo;
    let p = "C7 | F7 | C7 | G7,F7 | C7 | F7 | Am7,D7 | G7";
    d.org("b3", 0.0, "OrganModel=0 Drawbar1=8 Drawbar2=8 Drawbar3=8 PercOn=1 PercThird=1 PercFast=1 VibOn=1 VibType=5 RotaryOn=1 RotaryFast=0 RotaryDrive=0.25 OrganWarmth=0.35 OrganReverbOn=1 OrganReverbType=1 OrganReverbMix=0.15", vec![
        t.acordes(p, "x-..x-.x-..x-...", 55, 100, 0.0, 0, 4), t.acordes(p, SEG, 55, 100, 0.0, 4, 13),
        t.melodia("-:.5 G5:.5 A5:.25 C6:.75 -:.5 A5:.25 G5:.25 Eb5:.25 E5:.75 | C6:.5 A5:.5 Eb5:.5 C5:1.5 Eb5:.5 F5:.5 | G5:.25 A5:.25 C6:1.5 Bb5:.5 G5:.5 E5:1 | D5:.5 F5:.5 B5:1 A5:.5 F5:.5 Eb5:1 | E5,G5:.5 G5,C6:.5 E5,G5:.5 G5,Bb5:2.5 | A5,C6:1 Eb6:.5 C6:.5 A5,C6:2 | E6:.5 C6:.5 A5:1 F#5:.5 A5:.5 C6:1 | B5,D6:1 F6:1 D6:.5 B5:.5 G5:1 | G5,Bb5,C6:4", 100, 4),
        t.muda("RotaryFast", 1.0, 3.5), t.muda("RotaryFast", 0.0, 5.5), t.muda("RotaryFast", 1.0, 8.0), t.muda("RotaryFast", 0.0, 12.25),
        t.gira("Drawbar4", 0.0, 8.0, 7.0, 9.0), t.gira("Drawbar9", 0.0, 8.0, 7.5, 9.5), t.gira("Drawbar6", 0.0, 6.0, 9.0, 11.0), t.muda("PercOn", 0.0, 8.0)]);
    d.syn("baixo", -3.0, "OscMode=7 Waveform=0 OscCtrl=0.25 FilterType=1 Cutoff=1200 Release=0.1 comp:0.5", vec![t.baixo(p, "R---3---5---7---", 28, 105, 0, 12), t.baixo(p, RR, 28, 100, 12, 13)]);
    d.bumbo(-2.0, "x.......x.x.....", 0, 12);
    d.caixa(-3.0, "....x.......x..o", 0, 12);
    d.chimbal(-12.0, "x..xx..xx..xx..x", 0, 12);
    d.prato(-11.0, &[4, 8, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 30
    let mut d = Demo::nova("30-orgao-vox", "ÓRGÃO VOX", "Garagem anos 60", 138.0, 4.0, 0.0, 17.0,
        &format!("Vox Continental sem Leslie, com vibrato, AMP JC, mola e DELAY curto; {t12}"));
    let t = d.tempo;
    let p = "Am | G | F | E";
    d.org("vox", 0.0, "OrganModel=1 Drawbar1=6 Drawbar2=8 Drawbar3=6 Drawbar4=6 Drawbar5=5 VibOn=1 VibType=2 RotaryOn=0 jc:0.45 delay:0.33:0.2:0.18:0 spring:0.25", vec![
        t.acordes(p, "..x...x...x...x.", 57, 100, 0.0, 0, 16), t.acordes(p, SEG, 57, 100, 0.0, 16, 17),
        t.melodia("A5:.5 C6:.5 E6:1 D6:.5 C6:.5 A5:1 | B5:.5 G5:.5 D6:1 B5:2 | A5:.5 C6:.5 F6:1 E6:.5 C6:.5 A5:1 | G#5:1 B5:1 E6:2 | A6:.5 E6:.5 C6:.5 A5:.5 E6:1 C6:1 | D6:.5 B5:.5 G5:.5 B5:.5 D6:2 | C6:.5 A5:.5 F5:.5 A5:.5 C6:1 F6:1 | E6:1 D6:.5 B5:.5 G#5:1 B5:1 | A5:.5 C6:.5 E6:1 D6:.5 C6:.5 A5:1 | B5:.5 D6:.5 G6:1 D6:2 | C6:.5 F6:.5 A6:1 F6:1 C6:1 | B5:1 E6:1 G#6:2 | A6,E6:4", 100, 4)]);
    d.syn("baixo", -2.5, "Waveform=3 SubLevel=0.2 FilterType=1 Cutoff=1200 Decay=0.4 Sustain=0.5 Release=0.05 VoiceMode=1 small:0.35 comp:0.5", vec![t.baixo(p, "R...5...8...5...", 28, 105, 0, 16), t.baixo(p, RR, 28, 100, 16, 17)]);
    d.syn("arpejo", -12.0, "Waveform=2 OscCtrl=0.6 FilterType=5 Cutoff=2500 Decay=0.15 Sustain=0 Release=0.08 ArpMode=1 ArpRange=1 ArpSyncMode=3 SynthPan=-0.35 trem:6:0.4 spring:0.3", vec![t.segura(p, 69, 88, 8, 16)]);
    d.bumbo(0.0, "x.......x.x.....", 0, 16);
    d.caixa(-1.0, "....x..x....x...", 0, 16);
    d.chimbal(-11.0, "x.x.x.x.x.x.x.x.", 0, 16);
    d.prato(-11.0, &[4, 12, 16]);
    v.push(d);

    // ------------------------------------------------------------------ 31
    let mut d = Demo::nova("31-orgao-farfisa", "ÓRGÃO FARFISA", "Psicodelia", 116.0, 4.0, 0.0, 13.0,
        &format!("Farfisa em PHASER e PAN, delay longo em ping-pong, arpejo com filtro HP e FLANGER, camada B com o Vox; {t12}"));
    let t = d.tempo;
    let p = "Dm | C/D | G/D | Dm";
    d.org("farfisa", 0.0, "OrganModel=2 RotaryOn=0 VibOn=1 VibType=1 OrganLayerBOn=1 OrgBOrganModel=1 OrganLayerBGain=0.4 phaser:0.3:0.6 pan:0.4:0.35 delay:0.75:0.45:0.3:1 hall:0.22", vec![
        t.acordes(p, "x-..x-x-..x-x-..", 57, 100, 0.0, 0, 12), t.acordes(p, SEG, 57, 100, 0.0, 12, 13),
        t.melodia("D5:.5 F5:.5 G5:.5 A5:1.5 C6:.5 A5:.5 | G5:1 E5:.5 G5:.5 C5:2 | D5:.5 G5:.5 B5:.5 D6:1.5 C6:.5 B5:.5 | A5:3 -:1 | D6:.5 C6:.5 A5:.5 G5:.5 A5:1 F5:1 | E5:.5 G5:.5 C6:1 E6:1.5 D6:.5 | B5:.5 D6:.5 G5:1 B5:1 G5:1 | F5:.5 G5:.5 F5:.5 E5:.5 C5:1 A4:1 | D5,A5:4", 100, 4)]);
    d.syn("baixo", -3.0, "Waveform=2 OscCtrl=0.2 FilterType=2 Cutoff=600 FilterEnv=0.4 Decay=0.3 Sustain=0.4 Release=0.05 VoiceMode=1 comp:0.5", vec![t.baixo("Dm", "R.8.R.R.7.8.5.7.", 26, 104, 0, 12), t.baixo(p, RR, 26, 100, 12, 13)]);
    d.syn("arpejo", -11.0, "OscMode=15 Waveform=0 OscCtrl=0.6 FilterType=4 Cutoff=900 Decay=0.2 Sustain=0 Release=0.1 ArpMode=2 ArpRange=2 ArpSyncMode=4 flanger:0.2:0.6 delay:0.75:0.4:0.3:1", vec![t.segura(p, 62, 88, 4, 12)]);
    d.bumbo(0.0, "x..x....x..x....", 2, 12);
    d.caixa(-2.0, "....x.......x.x.", 2, 12);
    d.chimbal(-12.0, "x.xxx.xxx.xxx.xx", 2, 12);
    d.prato(-11.0, &[2, 4, 8, 12]);
    v.push(d);

    // ------------------------------------------------------------------ 32
    let mut d = Demo::nova("32-orgao-tubos-1", "ÓRGÃO DE TUBOS 1", "Tocata barroca", 88.0, 4.0, 0.0, 9.0,
        "só o órgão: figuras em semicolcheias, pedaleira, registros que entram nos drawbars e a CATEDRAL; sem Leslie");
    let t = d.tempo;
    let fig = |a: &str| -> String { let n: Vec<&str> = a.split(' ').collect(); (0..2).flat_map(|_| [0, 1, 2, 3, 2, 1, 2, 1].map(|i| format!("{}:.25", n[i]))).collect::<Vec<_>>().join(" ") };
    let toc = [fig("D5 F5 A5 D6"), fig("D5 G5 Bb5 D6"), fig("C#5 E5 A5 C#6"), fig("D5 F5 A5 D6"), fig("C5 F5 A5 C6"), fig("Bb4 D5 G5 Bb5"), "A4:.25 C#5:.25 E5:.25 G5:.25 Bb5:.25 A5:.25 G5:.25 F5:.25 E5:.25 G5:.25 F5:.25 E5:.25 D5:.25 C#5:.25 B4:.25 C#5:.25".to_string(), "D5:.25 E5:.25 F5:.25 G5:.25 A5:.25 Bb5:.25 C#6:.25 D6:.25 E6:.25 D6:.25 C#6:.25 D6:.25 C#6:1".to_string(), "D5,F#5,A5,D6:4".to_string()].join(" | ");
    let p = "Dm | Gm/D | A7/C# | Dm | F/C | Gm/Bb | A7 | A7 | D";
    d.org("tubos", 0.0, "OrganModel=3 RotaryOn=0 VibOn=0 Drawbar1=6 Drawbar2=0 Drawbar3=8 Drawbar4=5 cathedral:0.38", vec![t.melodia(&toc, 100, 0), t.baixo(p, "R-------R-------", 38, 100, 0, 7), t.baixo(p, RR, 33, 100, 7, 8), t.baixo(p, RR, 26, 100, 8, 9),
        t.acordes(p, "x-------x-------", 57, 100, 0.0, 4, 7), t.muda("Drawbar2", 6.0, 4.0), t.muda("Drawbar6", 6.0, 6.0), t.muda("Drawbar9", 7.0, 7.0)]);
    v.push(d);

    // ------------------------------------------------------------------ 33
    let mut d = Demo::nova("33-orgao-tubos-2", "ÓRGÃO DE TUBOS 2", "Hino solene", 76.0, 4.0, 0.0, 9.0,
        "coral a quatro vozes com pedaleira, volume pelo pedal de expressão, coro de FORMANTES do synth entrando no fim, HALL com CHORALE");
    let t = d.tempo;
    let p = "F,C/E | Dm,Am/C | Bb,F/A | Gm7,C | F,A7/C# | Dm,F7/C | Bb,G7/B | F/C,C7 | F";
    d.org("tubos", 0.0, "OrganModel=4 RotaryOn=0 VibOn=0 Drawbar1=8 Drawbar2=4 Drawbar3=8 Drawbar4=4 jc:0.0 eq:0:0:-7 cathedral:0.33:3", vec![t.segura(p, 53, 100, 0, 9), t.baixo(p, "R-------R-------", 36, 100, 0, 8), t.baixo(p, RR, 29, 100, 8, 9),
        t.melodia("A5:1.5 Bb5:.5 C6:1 G5:1 | F5:1.5 G5:.5 A5:1 E5:1 | D5:1 F5:1 A5:1.5 G5:.5 | Bb5:1 A5:1 G5:2 | C6:1.5 Bb5:.5 A5:1 E5:1 | F5:1 A5:1 C6:1.5 Eb6:.5 | D6:1.5 C6:.5 B5:1 D6:1 | C6:1 A5:1 G5:1 Bb5:1 | A5,C6,F6:4", 100, 0), t.gira("PEDAL", 80.0, 127.0, 0.0, 7.0)]);
    d.syn("coro", -8.0, "OscMode=16 Waveform=4 Wavetable=3 OscCtrl=0.1 Attack=0.5 Release=1.2 VibMode=2 VibDepth=10 ensemble:0.4:0.3 cathedral:0.4", vec![t.segura(p, 60, 85, 4, 9), t.gira("OscCtrl", 0.75, 0.0, 4.0, 8.0)]);
    v.push(d);
    v
}
