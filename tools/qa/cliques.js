// Roteiro do testar-botoes.js: roda dentro do simulador (sim-telas.js), clica em tudo o que a tela
// tem e diz o que não funciona. Os eventos do mouse são os do HISE 4.1 (MiscComponents.cpp):
// apertar = clicked, arrastar = drag, soltar = mouseUp; o duplo clique vem à parte, depois do segundo
// soltar, com doubleClick true e clicked false.
const { criarEspelho } = require('./espelho.js');

module.exports = async (sim) => {
  const { cfg, lista, porId, disco, chamados, amb, G } = sim;
  let app, espelho, base = [];
  const erros = [];
  let total = 0;
  const erro = (alvo, que) => erros.push(`${alvo}: ${que}`);

  function abrir() {
    app = sim.recomecar();
    sim.passar(5000); // abertura: catálogo, nomes das vozes, gravações
    sim.abrirTela(app);
    espelho = criarEspelho(app, porId);
    pintar();
  }
  const visivel = (c) => { for (; c; c = porId[c.props.parentComponent]) if (!c.props.visible) return false; return true; };
  const canto = (c) => { let x = 0, y = 0; for (; c; c = porId[c.props.parentComponent]) { x += c.props.x; y += c.props.y; } return [x, y]; };
  const dentro = (c, x, y) => { const [cx, cy] = canto(c); return x >= cx && y >= cy && x < cx + c.props.width && y < cy + c.props.height; };
  function pintar() { for (const c of lista) if (c.paint && visivel(c)) c.paint.call(c, G); }
  // quem recebe o clique em (x, y): o componente mais à frente, filhos antes do pai. Rótulos (e o que
  // está com enabled false) deixam o clique passar.
  function alvoEm(x, y) {
    const ordem = sim.ordenar().reverse();
    const desce = (pai) => {
      for (const c of ordem) {
        if ((c.props.parentComponent || '') != pai || !c.props.visible || !dentro(c, x, y)) continue;
        const f = desce(c.id);
        if (f) return f;
        if (c.tipo == 'label' ? c.props.editable : c.props.enabled !== false) return c;
      }
      return null;
    };
    return desce('');
  }
  const evento = (c, x, y, o) => { const [cx, cy] = canto(c); return Object.assign({ x: x - cx, y: y - cy, mouseDownX: x - cx, mouseDownY: y - cy, clicked: false, doubleClick: false, rightClick: false, mouseUp: false, drag: false, isDragOnly: false, dragX: 0, dragY: 0, insideDrag: 1, hover: true, shiftDown: false }, o); };
  const manda = (c, x, y, o) => { if (c.mouse) c.mouse.call(c, evento(c, x, y, o)); pintar(); };
  // liga: botão que fica apertado troca de estado ao soltar; o momentâneo vai a 1 e volta a 0
  function clicar(x, y, o = {}) {
    const c = alvoEm(x, y);
    if (!c) return null;
    if (c.tipo == 'button') {
      const troca = (v) => { c.v = v; if (c.cb) c.cb.call(c, c, v); };
      if (c.props.isMomentary) { troca(1); troca(0); } else troca(c.v > 0.5 ? 0 : 1);
      pintar();
    } else {
      manda(c, x, y, { clicked: true, rightClick: !!o.direito });
      manda(c, x, y, { mouseUp: true, rightClick: !!o.direito });
    }
    return c;
  }
  function duplo(x, y) {
    const c = alvoEm(x, y);
    clicar(x, y); clicar(x, y); if (c) manda(c, x, y, { doubleClick: true });
    if (c && c.tipo == 'knob' && c.props.defaultValue !== undefined) mexer(c, c.props.defaultValue);
  }
  function arrastar(x, y, dy, dx = 0) {
    const c = alvoEm(x, y);
    if (!c) return;
    if (c.tipo == 'knob') { const p = c.props, f = -dy / 100 + (/Horizontal/.test(p.style) ? dx / 100 : 0); mexer(c, Number(c.v) + (p.max - p.min) * f); return; }
    manda(c, x, y, { clicked: true });
    for (const k of [0.5, 1]) manda(c, x + dx * k, y + dy * k, { drag: true, isDragOnly: true, dragX: dx * k, dragY: dy * k });
    manda(c, x + dx, y + dy, { mouseUp: true, isDragOnly: true, dragX: dx, dragY: dy });
  }
  function mexer(c, v) {
    const p = c.props; let n = Math.min(p.max, Math.max(p.min, v));
    if (p.stepSize) n = p.min + Math.round((n - p.min) / p.stepSize) * p.stepSize;
    if (n === c.v) return;
    c.v = n; if (c.cb) c.cb.call(c, c, n); pintar();
  }
  // tudo o que um clique pode mudar: o som, os controles, os arquivos, a janela e o estado das telas
  const retrato = () => JSON.stringify([
    app.eval('kvValues'), lista.map((c) => [c.id, c.v, c.props.visible, c.props.text, c.props.x, c.props.y, c.props.items]),
    disco, chamados.length, sim.estado().zoom, sim.estado().ui, porId.EditPanel.data.info, app.eval(`[BQ, LAYER, NAMES, FX_SEL, TL_ST, PST, SYN_ED.pick, SYN_ED.slots, NPROG, NORD_IMPORT, WHEEL, bank, program, focus, envPage]`),
  ], (k, v) => (['hits', 'lab', 'labAll', 'unit', 'where', 'pageParams', 'my', 'mdbl', 'sum', 'cpu', 'drag', 'hover', 's0'].includes(k) ? undefined : v));

  // uma ação: começa do zero, faz, e olha se mudou alguma coisa e se o painel ficou certo
  function testar(nome, fazer, opc = {}) {
    total++;
    try {
      abrir();
      const antes = retrato(), podeNada = typeof opc.podeNada == 'function' ? opc.podeNada() : opc.podeNada;
      const r = fazer();
      if (r === false) return;
      if (retrato() === antes && !podeNada) return erro(nome, 'não faz nada');
      if (opc.depois) { const d = opc.depois(); if (d) erro(nome, d); }
      sim.passar(3000);
      voltarAoStage();
      for (const e of espelho.conferir()) if (!base.includes(e)) erro(nome, `no STAGE fica errado: ${e}`);
    } catch (e) { erro(nome, `erro no script: ${e.message.split('\n')[0]} (${(/at (\w+)/.exec(e.stack.split('\n')[1] || '') || [])[1] || '?'})`); }
  }
  function voltarAoStage() {
    if (porId.BqPanel.props.visible) app.eval('bqClose()');
    if (porId.EditPanel.props.visible) { const c = porId.EditClose; c.cb.call(c, c, 1); }
  }

  const val = (p) => app.eval(`kvGet(${JSON.stringify(p)})`);
  const meio = (c) => { const [x, y] = canto(c); return [x + c.props.width / 2, y + c.props.height / 2]; };

  abrir();
  const so = new RegExp(cfg.so || ''); // só estes alvos (o resto já foi testado em outra tela)
  const naBoutique = !!porId.BqPanel.props.visible;
  // o que já está errado antes de clicar conta uma vez só
  sim.passar(3000);
  voltarAoStage();
  base = espelho.conferir();
  base.forEach((e) => erro('ao abrir', e));
  abrir();
  if (!naBoutique) {
    const alvos = lista.filter((c) => visivel(c) && c.props.width > 2 && c.tipo != 'label' && c.tipo != 'image' && c.tipo != 'tile' && c.props.enabled !== false && c.props.allowCallbacks != 'No Callbacks' && so.test(c.id)).map((c) => c.id);
    for (const id of alvos) {
      abrir();
      const c0 = porId[id];
      const [x, y] = meio(c0), [x0, y0] = canto(c0), w = c0.props.width, h = c0.props.height;
      // está na frente? (um painel aberto por cima esconde de propósito o que ficou embaixo)
      const pontos = []; for (const fx of [0.1, 0.3, 0.5, 0.7, 0.9]) for (const fy of [0.15, 0.5, 0.85]) pontos.push([x0 + w * fx, y0 + h * fy]);
      const quem = pontos.map(([a, b]) => alvoEm(a, b)).map((a) => a ? a.id : '-');
      const livres = quem.filter((q) => q == id || (porId[q] && porId[q].props.parentComponent == id)).length;
      if (/^(EditPanel|SettingsPanel|TelaLista\d)$/.test(id)) continue;
      const painel = ['SettingsPanel', 'EditPanel'].find((p) => porId[p].props.visible && quem.every((q) => q == p || (porId[q] || { props: {} }).props.parentComponent == p));
      if (!livres && painel && c0.props.parentComponent != painel) continue;
      if (/^TelaLista/.test(quem[7])) continue;
      if (livres < 11) erro(id, `coberto por ${[...new Set(quem.filter((q) => q != id))].join(', ')} (${15 - livres} de 15 pontos)`);
      if (c0.tipo == 'button') {
        const tap = id == 'Btn_5' || id == 'Delay_Tap'; // o TAP precisa de dois toques
        testar(id, () => { clicar(x, y); if (tap) { sim.passar(400); clicar(x, y); } }, { podeNada: () => (/^Btn_SELECT|^Focus_/.test(id) && porId[id].v > 0.5) || id == `Edit${{ piano: 'Piano', organ: 'Organ', synth: 'Synth' }[app.eval('editPage')]}` });
      }
      else if (c0.tipo == 'combo') {
        const n = String(c0.props.items).split('\n').filter((t) => t).length;
        for (let i = 1; i <= n; i++) testar(`${id} opção ${i}`, () => { const c = porId[id]; if (c.v == i) return false; c.v = i; c.cb.call(c, c, i); });
      } else if (c0.tipo == 'knob') {
        testar(`${id} para cima e para baixo`, () => { const v = porId[id].v; arrastar(x, y, -60); if (porId[id].v === v) arrastar(x, y, 60); });
        testar(`${id} duplo clique`, () => { arrastar(x, y, -30); arrastar(x, y, 60); duplo(x, y); }, { podeNada: true });
      } else if (/_edit$/.test(id)) {
        const d = id.replace('_edit', ''), listaDe = app.eval(`isDefined(SPECIAL["${d}"]) || isDefined(entryOf("${d}").list)`);
        if (d == 'Disp_51' && app.eval('focus') == 0) continue; // o master tem uma cadeia só
        if (listaDe) {
          testar(`${id} clique`, () => clicar(x, y));
          testar(`${id} botão direito`, () => clicar(x, y, { direito: true }));
          testar(`${id} dois cliques rápidos`, () => duplo(x, y), { depois: () => {
            if (app.eval(`isDefined(SPECIAL["${d}"])`)) return;
            const [p, r] = app.eval(`[paramOf(entryOf("${d}")), KVP_RANGE[KVP[paramOf(entryOf("${d}"))]]]`), v = val(p); abrir();
            const n = r[1] - r[0] + 1, certo = r[0] + ((val(p) - r[0] + 2) % n);
            if (n > 2 && Math.abs(v - certo) > 0.01) return `dois cliques rápidos não andam duas opções (${v}, devia ser ${certo})`;
          } });
        } else {
          testar(`${id} arrastar`, () => { const v = retrato(); arrastar(x, y, -40); if (retrato() === v) arrastar(x, y, 40); });
          testar(`${id} duplo clique`, () => { arrastar(x, y, -40); arrastar(x, y, 80); duplo(x, y); }, { podeNada: true, depois: () => {
            const [v, p] = app.eval(`[kvGet(paramOf(entryOf("${d}"))), KVP_RANGE[KVP[paramOf(entryOf("${d}"))]][2]]`);
            if (Math.abs(v - p) > 1e-6) return `duplo clique não volta ao padrão (${v}, padrão ${p})`;
          } });
        }
      } else if (/_arrows$/.test(id)) {
        testar(`${id} seta <`, () => clicar(x0 + 8, y));
        testar(`${id} seta >`, () => clicar(x0 + w - 8, y));
        testar(`${id} lista`, () => clicar(x, y));
      } else if (/^D6Rocker/.test(id)) {
        testar(`${id} as duas metades`, () => { const v = retrato(); clicar(x, y0 + 50); if (retrato() === v) clicar(x, y0 + 110); });
      } else if (/^EditSel\d+$/.test(id)) {
        // seletor em visor: pontas < > e a lista no meio; o de duas posições liga e desliga com um clique
        if (c0.data.liga) testar(`${id} liga e desliga`, () => clicar(x, y));
        else {
          testar(`${id} seta <`, () => clicar(x0 + 10, y));
          testar(`${id} seta >`, () => clicar(x0 + w - 10, y));
          testar(`${id} lista`, () => {
            const v = porId[id].data.k.v;
            clicar(x, y);
            if (!porId.EditLista.props.visible) throw new Error('a lista não abriu');
            const [lx, ly] = canto(porId.EditLista), L = app.eval('ED_LISTA_ABERTA'), i = L.valor == 0 ? L.itens.length - 1 : 0;
            clicar(lx + L.x + 6 + Math.floor(i / L.lin) * L.cw + 20, ly + L.y + 30 + (i % L.lin) * 25 + 11);
            if (porId.EditLista.props.visible) throw new Error('a lista não fechou');
            if (porId[id].data.k && porId[id].data.k.v === v) throw new Error('a lista não trocou o valor');
          });
        }
      } else if (id == 'D6Regua') testar(`${id} arrastar`, () => { const v = retrato(); clicar(x, y); if (retrato() === v) clicar(x + 40, y); });
      else if (id == 'JanelaCanto') testar(id, () => arrastar(x, y, -200, -250));
      else if (id == 'Keyboard') continue;
      else erro(id, `painel sem teste (tipo ${c0.tipo})`);
    }
    // lista aberta dentro de uma tela: cada linha, a estrela, a lupa, voltar e a barra de rolagem
    abrir();
    const tl = lista.find((c) => /^TelaLista/.test(c.id) && c.props.visible);
    if (tl) {
      const [x0, y0] = canto(tl), w = tl.props.width, h = tl.props.height, st = app.eval('TL_ST');
      const n = Math.min(st.vis, st.rows.length), sb = st.rows.length > st.vis, linhas = st.rows.slice(st.scroll, st.scroll + n), H = st.head, rh = st.rowH;
      linhas.forEach((r, i) => {
        if (r[0] != 1 && r[0] != 2) return;
        const y = y0 + H + 2 + i * rh + rh / 2;
        testar(`lista "${r[1]}"`, () => clicar(x0 + 30, y));
        if (r[0] == 2 && r[5]) testar(`lista "${r[1]}" estrela`, () => clicar(x0 + w - (sb ? 14 : 4) - 12, y));
      });
      testar('lista: lupa', () => clicar(x0 + w - 15, y0 + H / 2));
      testar('lista: lupa e digitar', () => {
        clicar(x0 + w - 15, y0 + H / 2);
        const t = lista.find((c) => c.id == tl.id);
        for (const k of 'a') t.tecla.call(t, { character: k, specialKey: false, description: k, cmd: false });
        clicar(x0 + 30, y0 + H + 2 + rh / 2);
      });
      testar('lista: voltar', () => clicar(x0 + 20, y0 + H / 2));
      if (sb) testar('lista: barra', () => { const v = retrato(); clicar(x0 + w - 6, y0 + h - 8); if (retrato() === v) clicar(x0 + w - 6, y0 + H + 6); });
    }
  } else {
    // BOUTIQUE: um painel só, com a própria lista de áreas (hits)
    const S = app.eval('BQS'), oy = app.eval('BQOY');
    const hits = porId.BqPanel.data.hits.map((h) => h.slice()), ui = sim.estado().ui;
    const quemPega = (x, y) => { for (let i = hits.length - 1; i >= 0; i--) { const h = hits[i]; if (x >= h[0] && x < h[2] && y >= h[1] && y < h[3]) return i; } return -1; };
    const vistos = {};
    hits.forEach((h, i) => {
      if (!so.test(h[4])) return;
      const [x0, y0, x1, y1, t, a, b] = h;
      const base = `${t} ${typeof a == 'string' ? a : JSON.stringify(a)}${(typeof b == 'string' && b) || /^ar[ag]$/.test(t) ? ' ' + b : ''}`, nome = (vistos[base] = (vistos[base] || 0) + 1) > 1 ? `${base} (${vistos[base]})` : base;
      const px = (x) => x * S, py = (y) => oy + y * S;
      if (x0 < -1 || y0 < -1 || px(x1) > ui[0] + 1 || py(y1) > ui[1] + 1) erro(nome, `sai da janela (${[x0, y0, x1, y1].map(Math.round)})`);
      if (t == 'popclose') { testar(nome, () => clicar(px(20), py(20))); return; }
      let livres = 0, ponto = null; const por = {};
      for (const fx of [0.5, 0.2, 0.8, 0.05, 0.95]) for (const fy of [0.5, 0.2, 0.8]) {
        const x = x0 + (x1 - x0) * fx, y = y0 + (y1 - y0) * fy, q = quemPega(x, y);
        if (q == i) { livres++; ponto = ponto || [x, y]; } else por[hits[q][4] + ' ' + hits[q][5]] = 1;
      }
      if (livres < 11 && t != 'irscroll') erro(nome, `coberto por ${Object.keys(por).join(', ')} (${15 - livres} de 15 pontos)`);
      if (!ponto) return;
      if (cfg.soArea && !/^(irscroll|ir|grip|back|tab)$/.test(t)) return; // nas outras janelas os botões são os mesmos: confere só o lugar
      const [cx, cy] = ponto, X = px(cx), Y = py(cy);
      if (t == 'k') {
        testar(`${nome} arrastar`, () => { const v = val(a); arrastar(X, Y, -60); if (val(a) === v) arrastar(X, Y, 60); return val(a) === v ? (erro(nome, 'arrastar não muda o valor'), false) : true; });
        testar(`${nome} duplo clique`, () => { arrastar(X, Y, -30); arrastar(X, Y, 60); duplo(X, Y); }, { podeNada: true, depois: () => {
          const v = val(a), p = app.eval(`bqRange(${JSON.stringify(a)})[2]`); if (Math.abs(v - p) > 1e-4) return `duplo clique não volta ao padrão (${v}, padrão ${p})`;
        } });
      } else if (t == 's') {
        const l = px(x0 + (x1 - x0) * 0.2), d = px(x0 + (x1 - x0) * 0.8);
        testar(`${nome} <`, () => { const v = val(a); clicar(l, Y); if (val(a) === v) { erro(nome, 'a seta < não muda o valor'); return false; } });
        testar(`${nome} >`, () => { const v = val(a); clicar(d, Y); if (val(a) === v) { erro(nome, 'a seta > não muda o valor'); return false; } });
        testar(`${nome} dois cliques rápidos`, () => { clicar(d, Y); clicar(d, Y); const v = val(a); abrir(); duplo(d, Y); if (val(a) !== v) erro(nome, 'dois cliques rápidos não andam duas opções'); }, { podeNada: true });
        // as opções todas têm nome?
        total++; abrir();
        const nomes = app.eval(`(function () { var r = bqRange(${JSON.stringify(a)}), o = []; for (var n = 0; n < Math.min(140, r[1] - r[0] + 1); n++) { o.push(bqSelText2(${JSON.stringify(a)}, ${JSON.stringify(b)})); bqStep(${JSON.stringify(a)}, ${JSON.stringify(b)}, 1); } return o; })()`.replace('bqSelText2', '(function (p, u) { var v = bqGet(p); if (u == "WT" || u == "FMSET" || u == "FMV" || u == "FMA" || u == "IR" || u == "CAB" || u == "BODY") return bqSelText(p, u, v); var l = u == "W" ? bqWaveList() : bqList(u.substring(2)), i = Math.round(v - bqRange(p)[0]); return i >= 0 && i < l.length ? l[i] : "SEM NOME " + v; })'));
        const ruim = nomes.filter((n) => /^SEM NOME|^Voz \d|^IR \d+$|^User \d/.test(n));
        if (ruim.length) erro(nome, `opções sem nome: ${[...new Set(ruim)].slice(0, 4).join(', ')}${ruim.length > 4 ? '...' : ''}`);
      } else if (t == 'irscroll') testar(`${nome} rolar`, () => arrastar(X, Y, -80));
      else if (t == 'grip') {
        testar(`${nome} arrastar`, () => arrastar(X, Y, -150, -150));
        testar(`${nome} duplo clique`, () => { arrastar(X, Y, -150, -150); const p = porId.BqPanel.data.hits.find((k) => k[4] == 'grip'); duplo(px((p[0] + p[2]) / 2), py((p[1] + p[3]) / 2)); }, { podeNada: true, depois: () => { const e = sim.estado().ui; if (e[0] != 1540 || e[1] != 1236) return `o duplo clique não volta ao tamanho do Stage (${e})`; } });
      }
      else if (/^ar.$/.test(t)) testar(`${nome}`, () => { const v = retrato(); clicar(X, Y); if (retrato() === v) arrastar(X, Y, -30); if (retrato() === v) arrastar(X, Y, 30); }, { podeNada: () => // a aba ou a vaga que já está escolhida
        (t == 'ara' && b < 3 && a === app.eval(['BQ.arpAba', 'BQ.arpGer', 'BQ.arpPag'][b])) || (t == 'arg' && b == 2 && a === app.eval('Math.round(bqGet("ArpSlot"))')) });
      else {
        // o que já está escolhido, ou não tem o que desfazer, pode não mudar nada
        const atual = { tab: 'BQ.tab', chain: 'BQ.fxChain', amsec: 'BQ.amSec', fxsel: 'BQ.fxSel', ab: 'BQ.ab', motor: 'Math.round(bqGet("OscMode"))', omodel: 'Math.round(bqGet("OrganModel"))' }[t];
        const jaEsta = () => (atual ? app.eval(atual) === a : (t == 'layer' ? app.eval(`LAYER["${b}"]`) === a : /^(undo|redo|undoall|def|restore|pmodel|alg|ir)$/.test(t)));
        testar(nome, () => clicar(X, Y), { podeNada: jaEsta });
      }
    });
    // DESFAZER, REFAZER, A/B e COPIAR/COLAR de verdade
    const de = (t, a) => { const h = porId.BqPanel.data.hits.filter((k) => k[4] == t && (a === undefined || k[5] === a))[0]; return h ? [(h[0] + h[2]) / 2 * S, oy + (h[1] + h[3]) / 2 * S] : null; };
    const knob = hits.find((h) => h[4] == 'k');
    if (knob && de('undo')) testar('DESFAZER e REFAZER', () => {
      const p = knob[5], c = de('k', p), v0 = val(p); arrastar(c[0], c[1], -60); if (val(p) === v0) arrastar(c[0], c[1], 60);
      const v1 = val(p); clicar(...de('undo')); if (val(p) !== v0) erro('DESFAZER', `não voltou (${p})`); clicar(...de('redo')); if (val(p) !== v1) erro('REFAZER', `não refez (${p})`);
    }, { podeNada: true });
    if (knob && de('ab', 1)) testar('A/B', () => {
      const p = knob[5], c = de('k', p), v0 = val(p); clicar(...de('ab', 1)); arrastar(c[0], c[1], -60); if (val(p) === v0) arrastar(c[0], c[1], 60);
      const v1 = val(p); clicar(...de('ab', 0)); if (val(p) !== v0) erro('A/B', `A não voltou (${p})`); clicar(...de('ab', 1)); if (val(p) !== v1) erro('A/B', `B não voltou (${p})`);
    }, { podeNada: true });
  }
  console.log(JSON.stringify({ total, erros }));
};
