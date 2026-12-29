// KV Stage – BOUTIQUE: visores desenhados a partir dos ajustes.
// Parte de um script só: a ordem está no Interface.js.
// ---------- visores desenhados (calculados dos ajustes, não do som) ----------
inline function bqVizBox(g, x, y, w, h, title)
{
	local i = 0;
	bqRR(g, x, y, x + w, y + h, 7, BQC.viz, BQC.line);
	bqText(g, title, x + 10, y + 7, w - 20, 13, true, false, BQC.txt2, "left");
	for (i = 1; i < 4; i++) bqLine(g, x + 10, y + 30 + (h - 40) * i / 4, x + w - 10, y + 30 + (h - 40) * i / 4, BQC.grid, 1);
	for (i = 1; i < 6; i++) bqLine(g, x + 10 + (w - 20) * i / 6, y + 30, x + 10 + (w - 20) * i / 6, y + h - 10, BQC.grid, 1);
}
// ---- pedaços ao vivo (VIVO_Q é o último quadro do motor; as posições estão em tools/kv-nord/src/visores.rs) ----
const var VIVO_Q = Buffer.create(1024);
const var VIVO_NOMES = ["PIANO", "SYNTH", "ORGAO", "MASTER"];
const var VIVO_PTS = [];
// espectro de verdade: 64 faixas de 20 Hz a 20 kHz, de -72 a 0 dB, com a marca do pico
inline function vivoEspectro(g, x, y, w, h, col, marca)
{
	local i = 0;
	local bw = (w - 20) / 64;
	local gy = y + h - 10;
	for (i = 0; i < VIVO.esp.length; i++)
	{
		if (VIVO_Q[320 + i] > 0.01) bqRect(g, x + 10 + i * bw, gy - (h - 40) * VIVO_Q[320 + i], x + 9 + (i + 1) * bw, gy, col);
		if (marca && VIVO.esp[i] > 0.02) bqRect(g, x + 10 + i * bw, gy - (h - 40) * VIVO.esp[i] - 2, x + 9 + (i + 1) * bw, gy - (h - 40) * VIVO.esp[i], BQC.macro);
	}
}
inline function vivoOnda(g, x, y, w, h)
{
	local i = 0;
	VIVO_PTS.clear();
	for (i = 0; i < 256; i += 2)
	{
		VIVO_PTS.push(i / 254);
		VIVO_PTS.push(VIVO.som > 0 ? Math.range(0.5 - 0.46 * VIVO.ganho * VIVO_Q[64 + i], 0, 1) : 0.5);
	}
	bqPoly(g, VIVO_PTS, x, y, w, h, BQC.grn, 2);
}
// quatro medidores (piano, synth, órgão, master) com o pico em laranja, e o osciloscópio ao lado
inline function vivoNivel(g, x, y, w, h)
{
	local mw = Math.min(330, w * 0.55);
	local i = 0;
	local k = 0;
	local n = Math.floor((h - 84) / 10);
	local xx = 0.0;
	local gy = y + h - 34;
	for (i = 0; i < 4; i++)
	{
		xx = x + 14 + i * (mw - 14) / 4;
		for (k = 0; k < n; k++) bqRect(g, xx + 14, gy - k * 10 - 7, xx + 44, gy - k * 10, k < VIVO.nivel[i] * n ? (k >= n * 0.92 ? BQC.red : BQC.visible) : 0xFF141818);
		if (VIVO.pico[i] > 0.01) bqRect(g, xx + 11, gy - VIVO.pico[i] * n * 10 - 2, xx + 47, gy - VIVO.pico[i] * n * 10 + 1, 0xFFFF9A1F);
		bqText(g, VIVO_NOMES[i], xx - 8, y + h - 26, 74, 11, true, false, BQC.txt3, "centred");
	}
	vivoOnda(g, x + mw + 8, y + 32, w - mw - 20, h - 44);
}
// forma de onda de um período (fase 0..1) para o motor e a forma escolhidos
inline function bqWaveAt(ph, wf, ctrl)
{
	if (wf == 1) return 0.55 * (1 - 2 * ph) + 0.45 * (1 - 2 * ((ph * 1.01 + 0.31) % 1.0));
	if (wf == 2 || wf == 6) return ph < 0.5 + 0.4 * (ctrl - 0.5) ? 0.8 : -0.8;
	if (wf == 3) return 1 - 4 * Math.abs(ph - 0.5);
	if (wf == 4) return Math.sin(2 * Math.PI * ph);
	return (1 - 2 * ph) * 0.85 + 0.25 * ctrl * Math.sin(4 * Math.PI * ph);
}
const var BQ_PTS = [];
inline function bqVizWave(g, x, y, w, h, title)
{
	local wf = Math.round(bqGet("Waveform"));
	local om = Math.round(bqGet("OscMode"));
	local c = bqGet("OscCtrl");
	local i = 0;
	local ph = 0.0;
	local t = 0.0;
	bqVivo("onda", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	if (om != 0) wf = om == 1 || om == 11 || om == 12 ? 5 : 4;
	BQ_PTS.clear();
	for (i = 0; i < 120; i++)
	{
		t = i / 119 * 2.0;
		ph = t % 1.0;
		BQ_PTS.push(i / 119);
		if (om == 0 || om == 10) BQ_PTS.push(0.5 - 0.42 * bqWaveAt(ph, wf, c));
		else if (om == 1 || om == 11 || om == 12) BQ_PTS.push(0.5 - 0.42 * ((1 - c) * Math.sin(2 * Math.PI * ph) + c * (1 - 2 * ph)));
		else BQ_PTS.push(0.5 - 0.42 * Math.sin(2 * Math.PI * ph + c * 2.5 * Math.sin(2 * Math.PI * ph * 2)));
	}
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.grn, 2);
}
// curva do filtro: passa-baixas de 2 ou 4 polos com ressonância (aproximada), passa-altas e banda
inline function bqFilterPts(fc)
{
	local q = bqGet("Resonance");
	local ft = Math.round(bqGet("FilterType"));
	local on = bqGet("FilterOn") > 0.5;
	local i = 0;
	local r = 0.0;
	local m = 0.0;
	local d = 0.0;
	local dmp = 0.707 - 0.62 * q + 0.03;
	local poles = ft == 0 || ft == 5 ? 1 : 2;
	BQ_PTS.clear();
	for (i = 0; i < 100; i++)
	{
		r = 20 * Math.pow(1000, i / 99) / fc;
		m = 1.0 / Math.sqrt(Math.pow(1 - r * r, 2) + Math.pow(r * 2 * dmp, 2));
		if (ft == 4) m = m * r * r;
		if (ft == 3) m = m * r * 2 * dmp;
		m = Math.pow(m, poles);
		if (!on) m = 1.0;
		d = Math.max(-48, 20 * Math.log(m + 0.000001) / Math.log(10));
		BQ_PTS.push(i / 99);
		BQ_PTS.push(Math.range(1 - (d + 48) / 66, 0, 1));
	}
}
// vivo = corte que está soando agora (0 = nenhum): a curva do ajuste fica apagada atrás
inline function bqVizFilter(g, x, y, w, h, title, vivo)
{
	local fc = vivo > 0 ? vivo : bqGet("Cutoff");
	local f = Math.range(Math.log(fc / 20) / Math.log(1000), 0.05, 0.85);
	bqVivo("filtro", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	if (vivo > 0)
	{
		vivoEspectro(g, x, y, w, h, 0x4046AA78, false);
		bqFilterPts(bqGet("Cutoff"));
		bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, Colours.withAlpha(BQC.grn, 0.35), 1);
	}
	bqFilterPts(fc);
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.grn, 2);
	bqText(g, "20 Hz", x + 14, y + h - 26, 60, 11, false, true, BQC.txt3, "left");
	bqText(g, "20 kHz", x + w - 64, y + h - 26, 60, 11, false, true, BQC.txt3, "left");
	bqText(g, bqFmt(fc, "hz"), x + 10 + (w - 20) * f - 20, y + 32, 80, 11, false, true, BQC.yel, "left");
}
inline function bqEnvPts(a, d, s, r, sc, top)
{
	local tot = Math.max(0.05, a + d + 0.6 + r);
	local i = 0;
	BQ_PTS.clear();
	BQ_PTS.push(0.0); BQ_PTS.push(1.0);
	BQ_PTS.push(a / tot); BQ_PTS.push(1 - 0.92 * sc);
	for (i = 1; i < 24; i++) { BQ_PTS.push((a + d * i / 23) / tot); BQ_PTS.push(1 - 0.92 * sc * (s + (1 - s) * Math.exp(-4 * i / 23))); }
	BQ_PTS.push((a + d + 0.6) / tot); BQ_PTS.push(1 - 0.92 * sc * s);
	for (i = 1; i < 16; i++) { BQ_PTS.push((a + d + 0.6 + r * i / 15) / tot); BQ_PTS.push(1 - 0.92 * sc * s * Math.exp(-4 * i / 15)); }
	return tot;
}
inline function bqVizEnv(g, x, y, w, h, title)
{
	local a = Math.min(3, bqGet("Attack"));
	local d = Math.min(6, bqGet("Decay"));
	local s = bqGet("Sustain");
	local r = Math.min(4, bqGet("Release"));
	local fo = bqGet("FEnvOn") > 0.5;
	local tot = 0.0;
	bqVivo("env", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	if (fo) bqEnvPts(Math.min(3, bqGet("FEnvAttack")), Math.min(6, bqGet("FEnvDecay")), bqGet("FEnvSustain"), Math.min(4, bqGet("FEnvRelease")), 0.55, 0);
	else bqEnvPts(a, d, s, r, 0.55 * Math.max(0.05, bqGet("FilterEnv")), 0);
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.macro, 2);
	bqEnvPts(a, d, s, r, 1.0, 0);
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.grn, 2);
	bqText(g, "volume", x + w - 160, y + 32, 60, 11, false, true, BQC.grn, "left");
	bqText(g, "filtro", x + w - 96, y + 32, 60, 11, false, true, BQC.macro, "left");
}
// espectro calculado: harmônicos da forma passando pela curva do filtro
inline function bqVizSpec(g, x, y, w, h, title)
{
	local wf = Math.round(bqGet("Waveform"));
	local om = Math.round(bqGet("OscMode"));
	local fc = bqGet("Cutoff");
	local q = bqGet("Resonance");
	local on = bqGet("FilterOn") > 0.5;
	local k = 0;
	local a = 0.0;
	local f = 0.0;
	local r = 0.0;
	local xx = 0.0;
	local d = 0.0;
	local gx0 = x + 10;
	local gx1 = x + w - 10;
	local gy1 = y + h - 10;
	bqVivo("espectro", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	for (k = 1; k <= 60; k++)
	{
		f = 110 * k;
		if (f > 20000) break;
		a = 1.0 / k;
		if (om == 0 && (wf == 2 || wf == 3)) a = k % 2 == 1 ? (wf == 3 ? 1.0 / (k * k) : 1.0 / k) : 0.02 / k;
		if (om == 0 && wf == 4) a = k == 1 ? 1.0 : 0.0;
		r = f / fc;
		if (on) a = a / Math.sqrt(Math.pow(1 - r * r, 2) + Math.pow(r * (1.45 - 1.25 * q), 2));
		d = Math.max(-72, 20 * Math.log(a + 0.00001) / Math.log(10));
		xx = gx0 + (gx1 - gx0) * Math.log(f / 20) / Math.log(1000);
		bqLine(g, xx, gy1, xx, gy1 - (h - 40) * (d + 72) / 78, 0xFF46AA78, 3);
	}
}
inline function bqVizLfo(g, x, y, w, h, title)
{
	local sh = Math.round(bqGet("LfoShape"));
	local i = 0;
	local t = 0.0;
	local p = 0.0;
	local v = 0.0;
	bqVivo("lfo", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	BQ_PTS.clear();
	for (i = 0; i < 160; i++)
	{
		t = i / 159 * 2;
		p = t % 1.0;
		if (sh == 0) v = 1 - 4 * Math.abs(p - 0.5);
		else if (sh == 1) v = 2 * p - 1;
		else if (sh == 2) v = p < 0.5 ? 1 : -1;
		else if (sh == 3) v = [0.6, -0.3, 0.9, -0.8][Math.floor(t * 2) % 4];
		else v = 1 - 2 * p;
		BQ_PTS.push(i / 159);
		BQ_PTS.push(0.5 - 0.4 * v * Math.max(0.15, bqGet("LfoAmount")));
	}
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, BQC.grn, 2);
	bqText(g, bqFmt(bqGet("LfoRate"), "hzl") + "  ·  " + LISTS.lfoDest[Math.round(bqGet("LfoDest"))], x + w - 230, y + 7, 220, 12, false, true, BQC.yel, "right");
}
// tabela de formas (wavetable): a posição (OSC CTRL) em amarelo
inline function bqVizFrames(g, x, y, w, h, title)
{
	local pos = bqGet("OscCtrl");
	local n = 16;
	local i = 0;
	local k = 0;
	local t = 0.0;
	local ph = 0.0;
	local sel = false;
	bqRR(g, x, y, x + w, y + h, 7, BQC.viz, BQC.line);
	bqText(g, title, x + 10, y + 7, w - 20, 13, true, false, BQC.txt2, "left");
	for (i = 0; i < n; i++)
	{
		t = i / (n - 1);
		sel = Math.abs(t - pos) < 0.5 / (n - 1);
		BQ_PTS.clear();
		for (k = 0; k < 60; k++)
		{
			ph = k / 59;
			BQ_PTS.push(ph);
			BQ_PTS.push(0.5 - 0.5 * ((1 - t) * Math.sin(2 * Math.PI * ph) + t * (ph < 0.98 ? 2 * ph - 1 : -1) + 0.3 * t * Math.sin(6 * Math.PI * ph)));
		}
		bqPoly(g, BQ_PTS, x + 20 + i * (w - 300) / n, y + h - 34 - i * (h - 60) / n, 240, 28, sel ? BQC.yel : Colours.withAlpha(BQC.grn, 0.35 + 0.4 * t), sel ? 3 : 1);
	}
}
// curva de toque: LIGHT / MEDIUM / HEAVY, a escolhida mais grossa
inline function bqVizTouch(g, x, y, w, h, title)
{
	local tc = Math.round(bqGet("PianoTouch"));
	local cs = [0xFF78C8FF, BQC.grn, BQC.macro];
	local gm = [0.6, 1.0, 1.6];
	local j = 0;
	local i = 0;
	bqVizBox(g, x, y, w, h, title);
	for (j = 0; j < 3; j++)
	{
		BQ_PTS.clear();
		for (i = 0; i < 50; i++) { BQ_PTS.push(i / 49); BQ_PTS.push(1 - Math.pow(i / 49, gm[j])); }
		bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, cs[j], j == tc ? 4 : 1);
		bqText(g, LISTS.touch[j], x + w - 280 + j * 90, y + h - 28, 80, 11, true, true, cs[j], "right");
	}
	bqText(g, "forca da nota  ->  volume", x + w - 220, y + 7, 210, 11, false, true, BQC.txt3, "right");
}
// faixas do teclado de cada seção (KeyLow..KeyHigh)
inline function bqVizKeys(g, x, y, w, h, title)
{
	local secs = ["Piano", "Synth", "Organ"];
	local cs = [0xFF78C8FF, BQC.grn, BQC.macro];
	local i = 0;
	local lo = 0.0;
	local hi = 0.0;
	local kx = x + 10;
	local kw = w - 20;
	local nk = 0;
	bqRR(g, x, y, x + w, y + h, 7, BQC.viz, BQC.line);
	bqText(g, title, x + 10, y + 7, w - 20, 13, true, false, BQC.txt2, "left");
	// 88 teclas (21..108)
	bqRect(g, kx, y + h - 40, kx + kw, y + h - 10, 0xFFE6E6E6);
	for (i = 21; i <= 108; i++)
	{
		nk = i % 12;
		if (nk == 1 || nk == 3 || nk == 6 || nk == 8 || nk == 10) bqRect(g, kx + kw * (i - 21) / 88, y + h - 40, kx + kw * (i - 20.4) / 88, y + h - 24, 0xFF141414);
	}
	for (i = 0; i < 3; i++)
	{
		lo = Math.range((bqGet(secs[i] + "KeyLow") - 21) / 88, 0, 1);
		hi = Math.range((bqGet(secs[i] + "KeyHigh") - 20) / 88, 0, 1);
		bqRR(g, kx + kw * lo, y + 32 + i * 18, kx + kw * Math.max(lo + 0.01, hi), y + 46 + i * 18, 3, Colours.withAlpha(cs[i], bqGet(secs[i] + "On") > 0.5 ? 0.85 : 0.25), 0);
		bqText(g, ["PIANO", "SYNTH", "ORGAO"][i], kx + kw * lo + 6, y + 33 + i * 18, 120, 11, true, false, 0xFF000000, "left");
	}
}
// EQ do AMP da cadeia: graves, médios (na frequência) e agudos
inline function bqVizEq(g, x, y, w, h, title, pre)
{
	local b = bqGet(pre + "Bass");
	local m = bqGet(pre + "Mid");
	local mf = bqGet(pre + "MidFreq");
	local t = bqGet(pre + "Treble");
	local i = 0;
	local f = 0.0;
	local d = 0.0;
	bqVivo("eq", x, y, w, h, title, pre);
	bqVizBox(g, x, y, w, h, title);
	BQ_PTS.clear();
	for (i = 0; i < 100; i++)
	{
		f = 20 * Math.pow(1000, i / 99);
		d = b / (1 + Math.pow(f / 200, 2)) + t / (1 + Math.pow(4000 / f, 2)) + m * Math.exp(-Math.pow(Math.log(f / mf) / 0.7, 2));
		BQ_PTS.push(i / 99);
		BQ_PTS.push(Math.range(0.5 - d / 36, 0, 1));
	}
	bqPoly(g, BQ_PTS, x + 10, y + 30, w - 20, h - 40, bqGet(pre + "AmpOn") > 0.5 ? BQC.grn : BQC.txt3, 2);
	bqText(g, "+18 dB", x + 14, y + 32, 60, 11, false, true, BQC.txt3, "left");
	bqText(g, "-18 dB", x + 14, y + h - 26, 60, 11, false, true, BQC.txt3, "left");
}
// nível de cada seção e osciloscópio: precisa do nó 0.35.0 (cinza no anterior)
inline function bqVizLive(g, x, y, w, h, title)
{
	local i = 0;
	bqVivo("nivel", x, y, w, h, title, "");
	bqVizBox(g, x, y, w, h, title);
	if (VIVO.novo) { vivoNivel(g, x, y, w, h); return; }
	for (i = 0; i < 4; i++)
	{
		bqRect(g, x + 30 + i * (w - 40) / 4, y + 40, x + 56 + i * (w - 40) / 4, y + h - 30, 0xFF141818);
		bqText(g, ["PIANO", "SYNTH", "ORGAO", "MASTER"][i], x + 30 + i * (w - 40) / 4, y + 25, 80, 11, true, false, BQC.txt3, "left");
	}
	bqGrey(g, x, y, x + w, y + h, "EM DESENVOLVIMENTO");
}

