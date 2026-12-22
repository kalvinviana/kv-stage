// O que o STAGE deve mostrar para o som que está valendo. O testar-botoes.js confere depois de cada
// clique: botão, LED, fader e visor têm de dizer a mesma coisa que o motor.
exports.criarEspelho = (app, porId) => {
  const v = (id) => Number(porId[id].v), g = (p) => app.eval(`kvValues[KVP["${p}"] - KVP_OFFSET]`);
  return {
    conferir() {
      const e = [], perto = (id, certo, nome) => { if (Math.abs(v(id) - certo) > 0.011) e.push(`${id} (${nome}) em ${v(id).toFixed(2)}, devia ser ${certo.toFixed(2)}`); };
      const liga = (id, p) => { const on = g(p) > 0.5 ? 1 : 0; perto(id, on, p); const led = app.eval(`LED_OF["${id}"]`); if (led) perto(led, on, 'LED de ' + p); };
      const camadas = app.eval('LAYERS'), secao = app.eval('SECTION');
      for (const s of ['Piano', 'Synth', 'Organ']) {
        liga(secao[s].on, s + 'On');
        camadas[s].forEach((c, j) => { const l = 'ABCD'[j]; liga(c.on, `${s}Layer${l}On`); perto(c.f, g(`${s}Layer${l}Gain`) / 1.4, `volume ${s} ${l}`); });
        perto(secao[s].pan, (g(s + 'Pan') + 1) / 2, s + 'Pan');
        const o = Math.round(g(s + 'Octave')), t = `OCT:${o > 0 ? '+' : ''}${o}`;
        if (porId[secao[s].oct].props.text != t) e.push(`${secao[s].oct} mostra ${porId[secao[s].oct].props.text}, devia ser ${t}`);
        const cam = { Piano: 'pno', Synth: 'syn', Organ: 'org' }[s], sel = app.eval(`LAYER.${cam}`);
        if (sel >= camadas[s].length) e.push(`${s}: camada ${'ABCD'[sel]} escolhida, mas não existe`);
        camadas[s].forEach((c, j) => perto(c.sel, j == sel ? 1 : 0, `SELECT ${s}`));
      }
      perto('MasterLevel', g('MasterGain') / 1.5, 'MasterGain');
      const tr = Math.round(g('Transpose')), tt = (tr > 0 ? '+' : '') + tr;
      if (porId.Disp_1.props.text != tt) e.push(`Disp_1 (TRANSPOSE) mostra ${porId.Disp_1.props.text}, devia ser ${tt}`);
      const solo = Math.round(g('SoloMask'));
      ['Piano_Solo', 'Synth_Solo', 'Organ_Solo'].forEach((id, i) => perto(id, (solo >> i) & 1, 'SOLO'));
      liga('Btn_3', 'MasterFxOn'); liga('Btn_27', 'EffectsOn'); liga('Btn_18', 'ArpHold'); perto('Btn_20', g('OscEnvOn'), 'OscEnvOn');
      const k = (p) => app.eval(`kvGet("${p}")`);
      perto('Btn_17', k('ArpMode') > 0 ? 1 : 0, 'ArpMode'); perto('Btn_19', k('VibMode') > 0 ? 1 : 0, 'VibMode'); perto('Btn_22', k('FilterOn'), 'FilterOn');
      perto('Btn_23', k('PercOn'), 'PercOn'); perto('Btn_24', k('VibOn'), 'VibOn');
      perto('Btn_25', g('RotaryOn'), 'RotaryOn'); perto('Led_32', g('RotaryOn'), 'LED RotaryOn');
      perto('Btn_26', g('RotaryFast'), 'RotaryFast'); perto('Led_33', 1 - g('RotaryFast'), 'LED SLOW'); perto('Led_34', g('RotaryFast'), 'LED FAST');
      for (let d = 1; d <= 9; d++) perto('Drawbar_' + d, k('Drawbar' + d), 'Drawbar' + d);
      const cor = (id) => porId[id].v;
      for (const [id, c] of Object.entries(app.eval('FX_KNOB'))) perto(id, app.eval(`toNorm(FX_KNOB["${id}"], kvGet(fxKey("${c.k}")), KVP_RANGE[KVP[fxKey("${c.k}")]])`), c.k);
      for (const [id, c] of Object.entries(app.eval('FX_BUTTON'))) { perto(id, app.eval(`kvGet(fxKey("${c}"))`), c); perto(app.eval(`FX_LED["${id}"]`), cor(id), 'LED ' + c); }
      // visores: o texto na tela contra o que o próprio script escreveria agora
      for (const id of app.eval('(function () { var o = []; for (var a in DISP) o.push(a); for (var b in SPECIAL) o.push(b); return o; })()')) {
        const antes = porId[id].props.text; app.eval(`showDisp("${id}")`);
        const certo = porId[id].props.text; if (antes != certo) e.push(`${id} mostra "${antes}", devia ser "${certo}"`);
      }
      // nomes nas telas: o mesmo que o script escreveria agora
      const telas = app.eval('KV_TELA_IDS').filter((id) => !/^Screen_1_L[126]$|^Screen_2_L3$/.test(id)), antes = telas.map((id) => porId[id].props.text);
      app.eval('updateScreens(); showFmName(); HOOK.pianoLayer();');
      telas.forEach((id, i) => { if (porId[id].props.text != antes[i]) e.push(`${id} mostra "${antes[i]}", devia ser "${porId[id].props.text}"`); });
      return e;
    },
  };
};
