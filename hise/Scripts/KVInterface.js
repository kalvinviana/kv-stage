// KV Stage – interface gerada automaticamente (layout oficial).
// Imagens em Images/kv (2x). Não edite à mão: gere de novo a partir do esboço.
Content.makeFrontInterface(1540, 1236);

const var Background = Content.addImage("Background", 0, 0);
Background.setPosition(0, 0, 1540, 1236);
Background.set("fileName", "{PROJECT_FOLDER}kv/bg.png");
Background.set("scale", 0.5);
Background.set("allowCallbacks", "No Callbacks");

inline function kvKnob(id, x, y, s, strip, frames, v)
{
	local k = Content.addKnob(id, x, y);
	k.setPosition(x, y, s, s);
	k.set("filmstripImage", strip);
	k.set("numStrips", frames);
	k.set("scaleFactor", 0.5);
	k.set("min", 0.0);
	k.set("max", 1.0);
	k.set("defaultValue", v);
	k.set("showValuePopup", "Above");
	k.set("showTextBox", false);
	k.setValue(v);
	return k;
}
inline function kvSlider(id, x, y, sw, sh, strip, frames, mn, mx, step, v)
{
	local k = Content.addKnob(id, x, y);
	k.setPosition(x, y, sw, sh);
	k.set("style", "Knob");
	k.set("dragDirection", "Vertical");
	k.set("showTextBox", false);
	k.set("filmstripImage", strip);
	k.set("numStrips", frames);
	k.set("scaleFactor", 0.5);
	k.set("min", mn);
	k.set("max", mx);
	k.set("stepSize", step);
	k.set("defaultValue", v);
	k.setValue(v);
	return k;
}
inline function kvButton(id, x, y, bw, bh, strip, v)
{
	local b = Content.addButton(id, x, y);
	b.setPosition(x, y, bw, bh);
	b.set("filmstripImage", strip);
	b.set("numStrips", 2);
	b.set("scaleFactor", 0.5);
	b.set("text", "");
	b.set("saveInPreset", false);
	b.setValue(v);
	return b;
}
inline function kvLabel(id, x, y, lw, lh, t, size, align)
{
	local l = Content.addLabel(id, x, y);
	l.setPosition(x, y, lw, lh);
	l.set("text", t);
	l.set("fontName", "Source Code Pro");
	l.set("fontSize", size);
	l.set("textColour", 0xFFF2F2F2);
	l.set("bgColour", 0x00000000);
	l.set("itemColour", 0x00000000);
	l.set("alignment", align);
	l.set("editable", false);
	l.set("saveInPreset", false);
	return l;
}

kvKnob("MasterLevel", 50, 61, 74, "{PROJECT_FOLDER}kv/knob56.png", 101, 0.463);
kvButton("Btn_1", 13, 160, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_1", 70, 164, 28, 20, "0", 12, "centred");
kvButton("Btn_2", 103, 160, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Btn_SETTINGS_1", 13, 211, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_2", 90, 234, 66, 20, "DAW", 12, "left");
kvButton("Btn_3", 13, 257, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_1", 52, 286, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvLabel("Disp_3", 90, 280, 66, 20, "120", 12, "left");
kvButton("Btn_4", 13, 301, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Btn_5", 103, 301, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Screen_1_L1", 184, 28, 302, 24, "< Bank C >", 16, "left");
kvLabel("Screen_1_L2", 184, 56, 302, 24, "< Royal Grand 3D >", 16, "left");
kvLabel("Screen_1_L3", 184, 84, 302, 18, "Piano: Royal Grand 3D XL", 12, "left");
kvLabel("Screen_1_L4", 184, 106, 302, 18, "Synth: – – –", 12, "left");
kvLabel("Screen_1_L5", 184, 128, 302, 18, "Organ: – – –", 12, "left");
kvLabel("Screen_1_L6", 184, 150, 302, 18, "", 12, "left");
kvButton("Led_2", 206, 241, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Btn_6", 177, 253, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Led_3", 270, 241, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_7", 241, 253, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_4", 334, 241, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_8", 305, 253, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_5", 398, 241, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_9", 369, 253, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_6", 462, 241, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_10", 433, 253, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_7", 206, 292, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_11", 177, 304, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_8", 270, 292, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_12", 241, 304, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_9", 334, 292, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_13", 305, 304, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_10", 398, 292, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_14", 369, 304, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_11", 462, 292, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_15", 433, 304, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Btn_STORE_1", 511, 21, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Btn_LOAD_1", 511, 71, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Btn_YES_1", 511, 121, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Btn_NO_1", 511, 171, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Btn_SAVE_PROG_1", 511, 233, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Piano_OnOff_Led", 986, 20, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Piano_OnOff", 997, 14, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Piano_Solo_Led", 1108, 20, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Piano_Solo", 1119, 14, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvSlider("Fader_1", 605, 86, 38, 148, "{PROJECT_FOLDER}kv/fader136.png", 48, 0.0, 1.0, 0.01, 0.933);
kvSlider("Fader_2", 683, 86, 38, 148, "{PROJECT_FOLDER}kv/fader136.png", 48, 0.0, 1.0, 0.01, 0.65);
kvButton("Btn_ON_OFF_1", 610, 235, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Led_12", 659, 264, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Btn_ON_OFF_2", 687, 235, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Led_13", 736, 264, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Btn_SELECT_1", 610, 289, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Led_14", 659, 318, 15, 15, "{PROJECT_FOLDER}kv/led_g.png", 1).set("saveInPreset", false);
kvButton("Btn_SELECT_2", 687, 289, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_15", 736, 318, 15, 15, "{PROJECT_FOLDER}kv/led_g.png", 0).set("saveInPreset", false);
kvLabel("Screen_2_L1", 768, 82, 214, 24, "< Royal Grand 3D >", 16, "left");
kvLabel("Screen_2_L2", 768, 110, 214, 18, "< Royal Grand 3D XL >", 12, "left");
kvLabel("Screen_2_L3", 768, 132, 214, 18, "– – –", 12, "left");
kvButton("Btn_SAVE_1", 1003, 73, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Btn_DEL_1", 1003, 123, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvKnob("Piano_Pan", 1105, 99, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.5);
kvLabel("Disp_4", 812, 203, 26, 20, "A0", 11, "centred");
kvLabel("Disp_5", 904, 203, 26, 20, "C8", 11, "centred");
kvButton("Btn_OctDown_1", 971, 199, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_6", 1030, 203, 68, 20, "OCT:0", 12, "left");
kvButton("Btn_OctUp_1", 1101, 199, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_7", 840, 293, 72, 20, "MEDIUM", 12, "left");
kvLabel("Disp_8", 1006, 240, 68, 20, "MID", 12, "left");
kvLabel("Disp_9", 1090, 240, 68, 20, "OFF", 12, "left");
kvLabel("Disp_10", 1006, 294, 68, 20, "STR RES", 10, "left");
kvLabel("Disp_11", 1090, 296, 68, 20, "0", 12, "left");
kvButton("Synth_OnOff_Led", 374, 368, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Synth_OnOff", 385, 362, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Synth_Solo_Led", 504, 368, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Synth_Solo", 515, 362, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_12", 828, 372, 26, 20, "A0", 11, "centred");
kvLabel("Disp_13", 920, 372, 26, 20, "C8", 11, "centred");
kvButton("Btn_OctDown_2", 987, 368, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_14", 1046, 372, 68, 20, "OCT:0", 12, "left");
kvButton("Btn_OctUp_2", 1117, 368, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvSlider("Fader_3", 40, 440, 38, 146, "{PROJECT_FOLDER}kv/fader134.png", 48, 0.0, 1.0, 0.01, 0.068);
kvButton("Btn_ON_OFF_3", 42, 591, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Led_16", 91, 620, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Btn_SELECT_3", 42, 645, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Led_17", 91, 674, 15, 15, "{PROJECT_FOLDER}kv/led_g.png", 1).set("saveInPreset", false);
kvSlider("Fader_4", 115, 440, 38, 146, "{PROJECT_FOLDER}kv/fader134.png", 48, 0.0, 1.0, 0.01, 1);
kvButton("Btn_ON_OFF_4", 117, 591, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_18", 166, 620, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_SELECT_4", 117, 645, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_19", 166, 674, 15, 15, "{PROJECT_FOLDER}kv/led_g.png", 0).set("saveInPreset", false);
kvSlider("Fader_5", 192, 440, 38, 146, "{PROJECT_FOLDER}kv/fader134.png", 48, 0.0, 1.0, 0.01, 1);
kvButton("Btn_ON_OFF_5", 194, 591, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_20", 243, 620, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_SELECT_5", 194, 645, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_21", 243, 674, 15, 15, "{PROJECT_FOLDER}kv/led_g.png", 0).set("saveInPreset", false);
kvLabel("Screen_3_L1", 282, 428, 248, 24, "< Synth Init >", 16, "left");
kvLabel("Screen_3_L2", 282, 456, 248, 24, "< Saw >", 16, "left");
kvLabel("Screen_3_L3", 282, 484, 248, 18, "– – –", 12, "left");
kvLabel("Screen_3_L4", 282, 506, 248, 18, "– – –", 12, "left");
kvButton("Btn_SAVE_2", 554, 419, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Btn_DEL_2", 554, 469, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_15", 556, 542, 70, 20, "Analog", 12, "left");
kvKnob("Synth_Pan", 676, 433, 54, "{PROJECT_FOLDER}kv/knob36.png", 101, 0.5);
kvLabel("Disp_16", 764, 438, 66, 20, "POLY", 12, "left");
kvLabel("Disp_17", 842, 438, 66, 20, "0.0", 12, "left");
kvLabel("Disp_18", 842, 498, 66, 20, "OFF", 12, "left");
kvButton("Btn_16", 849, 545, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_22", 976, 432, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_17", 947, 447, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_23", 988, 482, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_18", 947, 497, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_19", 1010, 448, 70, 20, "Arp", 12, "left");
kvLabel("Disp_20", 1090, 448, 70, 20, "1 oct", 12, "left");
kvLabel("Disp_21", 1010, 498, 70, 20, "120 bpm", 12, "left");
kvLabel("Disp_22", 1090, 498, 70, 20, "UP", 12, "left");
kvLabel("Disp_23", 1010, 548, 70, 20, "– –", 12, "left");
kvLabel("Disp_24", 1090, 548, 70, 20, "8", 12, "left");
kvButton("Led_24", 988, 610, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_19", 947, 623, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_25", 1010, 626, 70, 20, "none", 12, "left");
kvLabel("Disp_26", 1090, 626, 70, 20, "5.4 Hz", 12, "left");
kvLabel("Disp_27", 1010, 674, 70, 20, "5.0", 12, "left");
kvLabel("Disp_28", 1090, 674, 70, 20, "0.2 sec", 12, "left");
kvLabel("Disp_29", 282, 628, 70, 20, "triangle", 11, "left");
kvLabel("Disp_30", 358, 628, 70, 20, "0 cent", 11, "left");
kvLabel("Disp_31", 282, 674, 70, 20, "6.0 Hz", 11, "left");
kvLabel("Disp_32", 358, 674, 70, 20, "PITCH", 11, "left");
kvLabel("Disp_33", 460, 628, 70, 20, "Saw", 11, "left");
kvLabel("Disp_34", 538, 628, 70, 20, "+0 semi", 11, "left");
kvLabel("Disp_35", 460, 674, 70, 20, "0.0", 11, "left");
kvLabel("Disp_36", 538, 674, 70, 20, "0.0", 11, "left");
kvButton("Btn_20", 615, 625, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_37", 704, 628, 70, 20, "LP24", 11, "left");
kvLabel("Disp_38", 782, 628, 70, 20, "0.0", 11, "left");
kvLabel("Disp_39", 704, 674, 70, 20, "20 kHz", 11, "left");
kvLabel("Disp_40", 782, 674, 70, 20, "0.0", 11, "left");
kvButton("Btn_21", 859, 625, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_25", 898, 658, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_22", 859, 673, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Organ_OnOff_Led", 374, 740, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Organ_OnOff", 385, 734, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Organ_Solo_Led", 504, 740, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Organ_Solo", 515, 734, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_41", 828, 744, 26, 20, "A0", 11, "centred");
kvLabel("Disp_42", 920, 744, 26, 20, "C8", 11, "centred");
kvButton("Btn_OctDown_3", 987, 740, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_43", 1046, 744, 68, 20, "OCT:0", 12, "left");
kvButton("Btn_OctUp_3", 1117, 740, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvSlider("Fader_6", 40, 810, 38, 146, "{PROJECT_FOLDER}kv/fader134.png", 48, 0.0, 1.0, 0.01, 0.042);
kvButton("Btn_ON_OFF_6", 44, 961, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_26", 93, 990, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_SELECT_6", 44, 1015, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Led_27", 93, 1044, 15, 15, "{PROJECT_FOLDER}kv/led_g.png", 1).set("saveInPreset", false);
kvSlider("Fader_7", 115, 810, 38, 146, "{PROJECT_FOLDER}kv/fader134.png", 48, 0.0, 1.0, 0.01, 1);
kvButton("Btn_ON_OFF_7", 119, 961, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_28", 168, 990, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_SELECT_7", 119, 1015, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_29", 168, 1044, 15, 15, "{PROJECT_FOLDER}kv/led_g.png", 0).set("saveInPreset", false);
kvLabel("Screen_4_L1", 202, 802, 214, 24, "< Organ Init >", 16, "left");
kvLabel("Screen_4_L2", 202, 830, 214, 18, "< B3 888000000 >", 12, "left");
kvLabel("Screen_4_L3", 202, 852, 214, 18, "– – –", 12, "left");
kvButton("Btn_SAVE_3", 437, 793, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Btn_DEL_3", 437, 847, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_44", 518, 814, 68, 20, "B3", 12, "left");
kvKnob("Organ_Pan", 610, 829, 54, "{PROJECT_FOLDER}kv/knob36.png", 101, 0.5);
kvButton("Led_30", 242, 948, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_23", 201, 961, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_45", 282, 964, 68, 20, "Soft", 12, "left");
kvLabel("Disp_46", 204, 1018, 68, 20, "Fast", 12, "left");
kvLabel("Disp_47", 282, 1018, 68, 20, "Second", 12, "left");
kvButton("Led_31", 412, 948, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Btn_24", 371, 961, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_48", 368, 1018, 68, 20, "C3", 12, "left");
kvButton("Btn_25", 487, 945, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_32", 522, 976, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvLabel("Disp_49", 564, 960, 68, 20, "0.0", 12, "left");
kvLabel("Disp_50", 564, 1014, 68, 20, "1800 ms", 12, "left");
kvButton("Btn_26", 487, 1005, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Led_33", 500, 1036, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Led_34", 538, 1036, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvSlider("Drawbar_1", 686, 818, 50, 150, "{PROJECT_FOLDER}kv/drawbar_brown.png", 9, 0, 8, 1, 8);
kvSlider("Drawbar_2", 742, 818, 50, 150, "{PROJECT_FOLDER}kv/drawbar_brown.png", 9, 0, 8, 1, 8);
kvSlider("Drawbar_3", 798, 818, 50, 150, "{PROJECT_FOLDER}kv/drawbar_white.png", 9, 0, 8, 1, 8);
kvSlider("Drawbar_4", 854, 818, 50, 150, "{PROJECT_FOLDER}kv/drawbar_white.png", 9, 0, 8, 1, 0);
kvSlider("Drawbar_5", 910, 818, 50, 150, "{PROJECT_FOLDER}kv/drawbar_white.png", 9, 0, 8, 1, 0);
kvSlider("Drawbar_6", 966, 818, 50, 150, "{PROJECT_FOLDER}kv/drawbar_black.png", 9, 0, 8, 1, 0);
kvSlider("Drawbar_7", 1022, 818, 50, 150, "{PROJECT_FOLDER}kv/drawbar_black.png", 9, 0, 8, 1, 0);
kvSlider("Drawbar_8", 1078, 818, 50, 150, "{PROJECT_FOLDER}kv/drawbar_black.png", 9, 0, 8, 1, 0);
kvSlider("Drawbar_9", 1134, 818, 50, 150, "{PROJECT_FOLDER}kv/drawbar_black.png", 9, 0, 8, 1, 0);
kvButton("Led_35", 1442, 20, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Btn_27", 1457, 14, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Focus_Master_Led", 1243, 72, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Focus_Master", 1224, 85, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Focus_Piano_Led", 1319, 72, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvButton("Focus_Piano", 1300, 85, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 1);
kvButton("Focus_Synth_Led", 1395, 72, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Focus_Synth", 1376, 85, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvButton("Focus_Organ_Led", 1471, 72, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvButton("Focus_Organ", 1452, 85, 54, 28, "{PROJECT_FOLDER}kv/button48x22.png", 0);
kvLabel("Disp_51", 1302, 120, 70, 20, "A", 12, "left");
kvLabel("Disp_52", 1458, 120, 56, 20, "OFF", 12, "left");
kvButton("Mod1_Led", 1222, 166, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvLabel("Disp_53", 1410, 164, 94, 20, "TREM", 11, "left");
kvButton("Mod1_OnOff", 1223, 187, 46, 26, "{PROJECT_FOLDER}kv/button40x20.png", 0);
kvKnob("Mod1_Rate", 1266, 225, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.352);
kvKnob("Mod1_Amount", 1406, 225, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.5);
kvButton("Mod2_Led", 1222, 344, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvLabel("Disp_54", 1410, 342, 94, 20, "CHORUS 1", 11, "left");
kvButton("Mod2_OnOff", 1223, 365, 46, 26, "{PROJECT_FOLDER}kv/button40x20.png", 1);
kvKnob("Mod2_Rate", 1266, 403, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.278);
kvKnob("Mod2_Amount", 1406, 403, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.574);
kvButton("AmpEq_Led", 1222, 522, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvLabel("Disp_55", 1410, 520, 94, 20, "SMALL", 11, "left");
kvButton("AmpEq_OnOff", 1223, 543, 46, 26, "{PROJECT_FOLDER}kv/button40x20.png", 0);
kvKnob("AmpEq_Drive", 1232, 581, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.167);
kvKnob("AmpEq_Bass", 1301, 581, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.5);
kvKnob("AmpEq_Mid", 1371, 581, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.5);
kvKnob("AmpEq_Treble", 1440, 581, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.5);
kvButton("Comp_Led", 1222, 700, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvLabel("Disp_56", 1410, 698, 94, 20, "FAST", 11, "left");
kvButton("Comp_OnOff", 1223, 721, 46, 26, "{PROJECT_FOLDER}kv/button40x20.png", 0);
kvKnob("Comp_Amount", 1336, 759, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.389);
kvButton("Delay_Led", 1222, 878, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 0).set("saveInPreset", false);
kvLabel("Disp_57", 1410, 876, 94, 20, "1/8 PING", 11, "left");
kvButton("Delay_OnOff", 1223, 899, 46, 26, "{PROJECT_FOLDER}kv/button40x20.png", 0);
kvButton("Delay_Tap", 1359, 899, 46, 26, "{PROJECT_FOLDER}kv/button40x20.png", 0);
kvKnob("Delay_Time", 1243, 937, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.537);
kvKnob("Delay_Feedb", 1336, 937, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.352);
kvKnob("Delay_Mix", 1429, 937, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.204);
kvButton("Reverb_Led", 1222, 1056, 15, 15, "{PROJECT_FOLDER}kv/led_r.png", 1).set("saveInPreset", false);
kvLabel("Disp_58", 1410, 1054, 94, 20, "HALL 1", 11, "left");
kvButton("Reverb_OnOff", 1223, 1077, 46, 26, "{PROJECT_FOLDER}kv/button40x20.png", 1);
kvKnob("Reverb_Mix", 1266, 1115, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.426);
kvKnob("Reverb_Tone", 1406, 1115, 58, "{PROJECT_FOLDER}kv/knob40.png", 101, 0.611);
const var Keyboard = Content.addFloatingTile("Keyboard", 94, 1098);
Keyboard.setPosition(94, 1098, 1090, 122);
Keyboard.set("ContentType", "Keyboard");

// ---------- ligações com o som ----------
const var LED_OF = {"Btn_4": "Led_1", "Btn_6": "Led_2", "Btn_7": "Led_3", "Btn_8": "Led_4", "Btn_9": "Led_5", "Btn_10": "Led_6", "Btn_11": "Led_7", "Btn_12": "Led_8", "Btn_13": "Led_9", "Btn_14": "Led_10", "Btn_15": "Led_11", "Piano_OnOff": "Piano_OnOff_Led", "Piano_Solo": "Piano_Solo_Led", "Btn_ON_OFF_1": "Led_12", "Btn_ON_OFF_2": "Led_13", "Btn_SELECT_1": "Led_14", "Btn_SELECT_2": "Led_15", "Synth_OnOff": "Synth_OnOff_Led", "Synth_Solo": "Synth_Solo_Led", "Btn_ON_OFF_3": "Led_16", "Btn_SELECT_3": "Led_17", "Btn_ON_OFF_4": "Led_18", "Btn_SELECT_4": "Led_19", "Btn_ON_OFF_5": "Led_20", "Btn_SELECT_5": "Led_21", "Btn_17": "Led_22", "Btn_18": "Led_23", "Btn_19": "Led_24", "Btn_22": "Led_25", "Organ_OnOff": "Organ_OnOff_Led", "Organ_Solo": "Organ_Solo_Led", "Btn_ON_OFF_6": "Led_26", "Btn_SELECT_6": "Led_27", "Btn_ON_OFF_7": "Led_28", "Btn_SELECT_7": "Led_29", "Btn_23": "Led_30", "Btn_24": "Led_31", "Btn_26": "Led_32", "Btn_27": "Led_35", "Focus_Master": "Focus_Master_Led", "Focus_Piano": "Focus_Piano_Led", "Focus_Synth": "Focus_Synth_Led", "Focus_Organ": "Focus_Organ_Led", "Mod1_OnOff": "Mod1_Led", "Mod2_OnOff": "Mod2_Led", "AmpEq_OnOff": "AmpEq_Led", "Comp_OnOff": "Comp_Led", "Delay_OnOff": "Delay_Led", "Reverb_OnOff": "Reverb_Led"};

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
