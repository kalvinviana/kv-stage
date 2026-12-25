import json
D = '/home/claude/kvexport/layout-oficial/'
L = json.load(open(D + 'componentes.json'))
C = L['components']
img = lambda n: '{PROJECT_FOLDER}kv/' + n
DB = {'#7a4a2a': 'brown', '#f2f2f2': 'white', '#202020': 'black'}

out = []
w = out.append
w('// KV Stage – interface gerada automaticamente (layout oficial).')
w('// Imagens em Images/kv (2x). Não edite à mão: gere de novo a partir do esboço.')
w(f'Content.makeFrontInterface({L["width"]}, {L["height"]});')
w('')
w('const var Background = Content.addImage("Background", 0, 0);')
w(f'Background.setPosition(0, 0, {L["width"]}, {L["height"]});')
w('Background.set("fileName", "' + img('bg.png') + '");')
w('Background.set("scale", 0.5);')
w('Background.set("allowCallbacks", "No Callbacks");')
w('')
w('inline function kvKnob(id, x, y, s, strip, frames, v)\n{\n\tlocal k = Content.addKnob(id, x, y);\n\tk.setPosition(x, y, s, s);\n\tk.set("filmstripImage", strip);\n\tk.set("numStrips", frames);\n\tk.set("scaleFactor", 0.5);\n\tk.set("min", 0.0);\n\tk.set("max", 1.0);\n\tk.set("defaultValue", v);\n\tk.set("showValuePopup", "Above");\n\tk.set("showTextBox", false);\n\tk.setValue(v);\n\treturn k;\n}')
w('inline function kvSlider(id, x, y, sw, sh, strip, frames, mn, mx, step, v)\n{\n\tlocal k = Content.addKnob(id, x, y);\n\tk.setPosition(x, y, sw, sh);\n\tk.set("style", "Knob");\n\tk.set("dragDirection", "Vertical");\n\tk.set("showTextBox", false);\n\tk.set("filmstripImage", strip);\n\tk.set("numStrips", frames);\n\tk.set("scaleFactor", 0.5);\n\tk.set("min", mn);\n\tk.set("max", mx);\n\tk.set("stepSize", step);\n\tk.set("defaultValue", v);\n\tk.setValue(v);\n\treturn k;\n}')
w('inline function kvButton(id, x, y, bw, bh, strip, v)\n{\n\tlocal b = Content.addButton(id, x, y);\n\tb.setPosition(x, y, bw, bh);\n\tb.set("filmstripImage", strip);\n\tb.set("numStrips", 2);\n\tb.set("scaleFactor", 0.5);\n\tb.set("text", "");\n\tb.set("saveInPreset", false);\n\tb.setValue(v);\n\treturn b;\n}')
w('inline function kvLabel(id, x, y, lw, lh, t, size, align)\n{\n\tlocal l = Content.addLabel(id, x, y);\n\tl.setPosition(x, y, lw, lh);\n\tl.set("text", t);\n\tl.set("fontName", "Source Code Pro");\n\tl.set("fontSize", size);\n\tl.set("textColour", 0xFFF2F2F2);\n\tl.set("bgColour", 0x00000000);\n\tl.set("itemColour", 0x00000000);\n\tl.set("alignment", align);\n\tl.set("editable", false);\n\tl.set("saveInPreset", false);\n\treturn l;\n}')
w('')

pairs = {}
for c in C:
    t = c['type']; x, y, cw, ch = round(c['x']), round(c['y']), round(c['w']), round(c['h'])
    if t == 'knob':
        w(f'kvKnob("{c["id"]}", {x}, {y}, {cw}, "{img("knob%d.png" % c["size"])}", 101, {c["value"]});')
    elif t == 'fader':
        w(f'kvSlider("{c["id"]}", {x}, {y}, {cw}, {ch}, "{img("fader%d.png" % c["travel"])}", 48, 0.0, 1.0, 0.01, {c["value"]});')
    elif t == 'drawbar':
        w(f'kvSlider("{c["id"]}", {x}, {y}, {cw}, {ch}, "{img("drawbar_%s.png" % DB[c["color"]])}", 9, 0, 8, 1, {c["value"]});')
    elif t == 'button':
        on = 0
        if c.get('led'):
            led = next(l for l in C if l['id'] == c['led']); on = 1 if led['on'] else 0
            pairs[c['id']] = c['led']
        w(f'kvButton("{c["id"]}", {x}, {y}, {cw}, {ch}, "{img("button%s.png" % c["size"])}", {on});')
    elif t == 'led':
        w(f'kvButton("{c["id"]}", {x}, {y}, {cw}, {ch}, "{img("led_%s.png" % c["color"])}", {1 if c["on"] else 0}).set("saveInPreset", false);')
    elif t == 'label':
        txt = c['text'].replace('◀', '<').replace('▶', '>').replace('⌕', '').replace('"', '\\"').strip()
        w(f'kvLabel("{c["id"]}", {x}, {y}, {cw}, {ch}, "{txt}", {c["size"]}, "{c["align"]}");')
    elif t == 'keyboard':
        w(f'const var Keyboard = Content.addFloatingTile("Keyboard", {x}, {y});')
        w(f'Keyboard.setPosition({x}, {y}, {cw}, {ch});')
        w('Keyboard.set("ContentType", "Keyboard");')

w('')
w('// ---------- ligações com o som ----------')
w('const var LED_OF = ' + json.dumps(pairs) + ';')
w('''
const var Sampler = Synth.getChildSynth("Sampler1");
const var Chorus = Synth.getEffect("Chorus1");
const var Delay = Synth.getEffect("Delay1");
const var Reverb = Synth.getEffect("Simple Reverb1");
const var Eq = Synth.getEffect("Parametriq EQ1");

Delay.setAttribute(7, 0); // TempoSync desligado: tempo em ms

const var FX_OF = {"Mod2_OnOff": Chorus, "Delay_OnOff": Delay, "Reverb_OnOff": Reverb, "AmpEq_OnOff": Eq};
const var FX_LED = {"Mod1_OnOff": "Mod1_Led", "Mod2_OnOff": "Mod2_Led", "AmpEq_OnOff": "AmpEq_Led", "Comp_OnOff": "Comp_Led", "Delay_OnOff": "Delay_Led", "Reverb_OnOff": "Reverb_Led"};
const var FOCUS = ["Focus_Master", "Focus_Piano", "Focus_Synth", "Focus_Organ"];

inline function setLed(name, value)
{
	if (isDefined(name)) Content.getComponent(name).setValue(value);
}

inline function onKvButton(component, value)
{
	local id = component.get("id");
	setLed(LED_OF[id], value);
	setLed(FX_LED[id], value);
	if (isDefined(FX_OF[id])) FX_OF[id].setBypassed(value < 0.5);
	if (id == "Piano_OnOff") Sampler.setBypassed(value < 0.5);
	if (FOCUS.contains(id))
	{
		for (f in FOCUS)
		{
			Content.getComponent(f).setValue(f == id ? 1 : 0);
			Content.getComponent(f + "_Led").setValue(f == id ? 1 : 0);
		}
	}
}

for (id in LED_OF) Content.getComponent(id).setControlCallback(onKvButton);
for (id in FX_LED) Content.getComponent(id).setControlCallback(onKvButton);
for (f in FOCUS) Content.getComponent(f).setControlCallback(onKvButton);

const var MasterLevel = Content.getComponent("MasterLevel");
const var PianoA = Content.getComponent("Fader_1");

inline function updatePianoGain()
{
	Sampler.setAttribute(0, MasterLevel.getValue() * PianoA.getValue());
}

inline function onLevel(component, value) { updatePianoGain(); }
MasterLevel.setControlCallback(onLevel);
PianoA.setControlCallback(onLevel);

inline function onPianoPan(component, value) { Sampler.setAttribute(1, (value - 0.5) * 200.0); }
Content.getComponent("Piano_Pan").setControlCallback(onPianoPan);

inline function onChorus(component, value)
{
	Chorus.setAttribute(component.get("id") == "Mod2_Rate" ? 0 : 1, value);
}
Content.getComponent("Mod2_Rate").setControlCallback(onChorus);
Content.getComponent("Mod2_Amount").setControlCallback(onChorus);

inline function onDelayTime(component, value)
{
	local ms = 10 + value * 990;
	Delay.setAttribute(0, ms);
	Delay.setAttribute(1, ms);
}
inline function onDelayFeedback(component, value)
{
	Delay.setAttribute(2, value * 0.9);
	Delay.setAttribute(3, value * 0.9);
}
inline function onDelayMix(component, value) { Delay.setAttribute(6, value); }
Content.getComponent("Delay_Time").setControlCallback(onDelayTime);
Content.getComponent("Delay_Feedb").setControlCallback(onDelayFeedback);
Content.getComponent("Delay_Mix").setControlCallback(onDelayMix);

inline function onReverbMix(component, value) { Reverb.setAttribute(2, value); }
inline function onReverbTone(component, value) { Reverb.setAttribute(1, 1.0 - value); }
Content.getComponent("Reverb_Mix").setControlCallback(onReverbMix);
Content.getComponent("Reverb_Tone").setControlCallback(onReverbTone);

// aplica os valores iniciais no som
Sampler.setBypassed(Content.getComponent("Piano_OnOff").getValue() < 0.5);
updatePianoGain();
onPianoPan(0, Content.getComponent("Piano_Pan").getValue());
for (id in FX_OF) FX_OF[id].setBypassed(Content.getComponent(id).getValue() < 0.5);
onChorus(Content.getComponent("Mod2_Rate"), Content.getComponent("Mod2_Rate").getValue());
onChorus(Content.getComponent("Mod2_Amount"), Content.getComponent("Mod2_Amount").getValue());
onDelayTime(0, Content.getComponent("Delay_Time").getValue());
onDelayFeedback(0, Content.getComponent("Delay_Feedb").getValue());
onDelayMix(0, Content.getComponent("Delay_Mix").getValue());
onReverbMix(0, Content.getComponent("Reverb_Mix").getValue());
onReverbTone(0, Content.getComponent("Reverb_Tone").getValue());
''')
open(D + 'Scripts/KVInterface.js', 'w').write('\n'.join(out))
ids = [c['id'] for c in C]
print(len(out), 'linhas;', 'ids duplicados:', len(ids) - len(set(ids)))
need = ['MasterLevel', 'Fader_1', 'Piano_Pan', 'Mod2_Rate', 'Mod2_Amount', 'Delay_Time', 'Delay_Feedb', 'Delay_Mix', 'Reverb_Mix', 'Reverb_Tone', 'Piano_OnOff', 'Mod1_Led', 'Mod1_OnOff', 'Comp_OnOff', 'Comp_Led', 'AmpEq_OnOff', 'Focus_Master', 'Focus_Master_Led']
print('faltando:', [n for n in need if n not in ids])
