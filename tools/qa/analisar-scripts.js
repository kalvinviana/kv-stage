// Análise estática dos scripts do HISE (hise/Scripts/*.js) com o ESLint, sem abrir o HISE.
// O dialeto do HISE (inline function, local, reg, const var, for sem var) vira JavaScript comum linha a
// linha, então o número da linha no aviso é o do arquivo de verdade.
// uso: node tools/qa/analisar-scripts.js [pasta Scripts]      (sai com erro se achar algo)
const fs = require('fs');
const path = require('path');
const { Linter } = require('eslint');

const SCR = process.argv[2] || path.join(__dirname, '../../hise/Scripts');
// o que o HISE oferece aos scripts; um nome fora daqui e que nenhum script define é erro de digitação
const DO_HISE = ['Content', 'Engine', 'Synth', 'Settings', 'FileSystem', 'Message', 'Console', 'Colours', 'Buffer', 'isDefined', 'include'];
// cada grupo é um script só para o HISE (os includes entram no mesmo espaço de nomes)
const GRUPOS = [['KVInterface.js', 'KVParams.js', 'KVMotor.js', 'KVBoutique.js'], ['KVPolifonia.js']];
const REGRAS = ['no-undef', 'no-dupe-keys', 'no-dupe-args', 'no-dupe-else-if', 'no-duplicate-case', 'no-unreachable', 'no-self-assign',
  'no-self-compare', 'no-func-assign', 'valid-typeof', 'no-cond-assign', 'no-sparse-arrays', 'use-isnan', 'no-unsafe-negation', 'no-constant-condition'];

// Parâmetro de inline function é só leitura no HISE: "y += 10" ou "f = ..." dá erro no HISE e é ignorado no .exe
// (JavaScript comum aceita, então o simulador não vê). O certo é copiar para uma variável local.
const inlines = new Set();
const parametroFixo = {
  create: (ctx) => ({
    FunctionDeclaration(no) {
      if (!inlines.has(no.loc.start.line)) return;
      for (const v of ctx.sourceCode.getDeclaredVariables(no)) {
        if (v.defs[0].type !== 'Parameter') continue;
        v.references.filter((r) => r.isWrite()).forEach((r) => ctx.report({ node: r.identifier,
          message: `'${v.name}' é parâmetro de inline function e o HISE não deixa mudar: copie para uma variável local` }));
      }
    },
  }),
};

// Uma inline function guarda os parâmetros num lugar só: se ela for chamada de novo antes de terminar (dentro dela mesma ou
// no meio dos argumentos, como em fmtNum(conta(x), 0) quando conta() usa fmtNum), perde os dela e o texto sai errado.
const inlineDentro = {
  create: (ctx) => {
    const usa = new Map(); // função -> as que ela chama
    const chamadas = [];
    const pilha = [];
    const alcanca = (de, alvo, vistos = new Set()) => de === alvo || (!vistos.has(de) && !!vistos.add(de) && [...(usa.get(de) || [])].some((f) => alcanca(f, alvo, vistos)));
    const ehInline = new Set();
    return {
      FunctionDeclaration(no) {
        pilha.push(no.id.name);
        if (!usa.has(no.id.name)) usa.set(no.id.name, new Set());
        if (inlines.has(no.loc.start.line)) ehInline.add(no.id.name);
      },
      'FunctionDeclaration:exit': () => pilha.pop(),
      CallExpression(no) {
        if (no.callee.type !== 'Identifier') return;
        const nome = no.callee.name;
        if (pilha.length) usa.get(pilha[pilha.length - 1]).add(nome);
        let filho = no;
        for (let p = no.parent; p && !/Function|Statement/.test(p.type); filho = p, p = p.parent) {
          if (p.type === 'CallExpression' && p.callee !== filho && p.callee.type === 'Identifier') chamadas.push([p.callee.name, nome, no]);
        }
      },
      'Program:exit'() {
        for (const [fora, dentro, no] of chamadas) {
          if (ehInline.has(fora) && alcanca(dentro, fora)) ctx.report({ node: no, message: `'${dentro}' usa '${fora}' no meio dos argumentos de '${fora}': guarde o resultado numa variável antes` });
        }
        for (const f of ehInline) {
          if ([...usa.get(f)].some((g) => alcanca(g, f))) ctx.report({ loc: { line: ctx.sourceCode.scopeManager.globalScope.set.get(f).defs[0].node.loc.start.line, column: 0 }, message: `'${f}' é inline e volta a chamar ela mesma: perde os parâmetros` });
        }
      },
    };
  },
};

// Numa function comum, o HISE procura primeiro o reg, a const var e a inline function da raiz: um parâmetro ou var com o
// mesmo nome nunca é lido (function(k) com um "reg k" na raiz recebe o valor do reg, não a tecla apertada).
const daRaiz = new Set();
const nomeTapado = {
  create: (ctx) => {
    const ver = (no) => {
      if (inlines.has(no.loc.start.line)) return;
      const escopo = ctx.sourceCode.scopeManager.acquire(no);
      for (const v of escopo.variables) {
        if (!v.defs.length || !['Parameter', 'Variable'].includes(v.defs[0].type) || !daRaiz.has(v.name)) continue;
        ctx.report({ node: v.defs[0].name, message: `'${v.name}' já é um nome da raiz (reg, const var ou inline function) e o HISE lê o da raiz: troque o nome aqui` });
      }
    };
    return { FunctionDeclaration: ver, FunctionExpression: ver };
  },
};

// Nome de alinhamento que o HISE não conhece vira centralizado, sem erro no .exe.
const ALINHA = ['left', 'right', 'top', 'bottom', 'centred', 'centredTop', 'centredBottom', 'topLeft', 'topRight', 'bottomLeft', 'bottomRight'];
const alinhamento = {
  create: (ctx) => ({
    Literal(no) {
      if (typeof no.value !== 'string' || !/^(centred|centered|top|bottom|left|right)(Left|Right|Top|Bottom|Centred)?$/.test(no.value) || ALINHA.includes(no.value)) return;
      ctx.report({ node: no, message: `'${no.value}' não é um alinhamento do HISE (sai centralizado)` });
    },
  }),
};

const comum = (s) => s.replace(/\binline function\b/g, 'function').replace(/\bconst var\b/g, 'var').replace(/\blocal (?=[A-Za-z_])/g, 'var ')
  .replace(/\breg (?=[A-Za-z_])/g, 'var ').replace(/\bfor\s*\((?!var )(\w+) in /g, 'for (var $1 in ')
  .replace(/\bfor\s*\((\w+) = /g, 'for (var $1 = ');

const esquecidos = fs.readdirSync(SCR).filter((f) => f.endsWith('.js') && !GRUPOS.flat().includes(f));
let erros = esquecidos.map((f) => `${f}: script novo, ponha em GRUPOS no tools/qa/analisar-scripts.js`);
const globais = Object.fromEntries(DO_HISE.map((n) => [n, 'readonly']));
for (const grupo of GRUPOS) {
  let tudo = '';
  const onde = [];
  inlines.clear();
  daRaiz.clear();
  for (const f of grupo) {
    const cru = fs.readFileSync(path.join(SCR, f), 'utf8');
    const t = comum(cru);
    cru.split('\n').forEach((l, i) => {
      onde.push(`${f}:${i + 1}`);
      if (/\binline function\b/.test(l)) inlines.add(onde.length);
      const raiz = l.match(/^(?:reg|const var|inline function)\s+(\w+)/);
      if (raiz) daRaiz.add(raiz[1]);
    });
    tudo += t + '\n';
  }
  const achados = new Linter().verify(tudo, [{
    languageOptions: { ecmaVersion: 2022, sourceType: 'script', globals: globais },
    linterOptions: { reportUnusedDisableDirectives: 'off' },
    plugins: { hise: { rules: { 'parametro-fixo': parametroFixo, 'inline-dentro': inlineDentro, 'nome-tapado': nomeTapado, alinhamento } } },
    rules: { ...Object.fromEntries(REGRAS.map((r) => [r, 2])), 'hise/parametro-fixo': 2, 'hise/inline-dentro': 2, 'hise/nome-tapado': 2, 'hise/alinhamento': 2 },
  }]);
  erros = erros.concat(achados.map((m) => `${onde[m.line - 1]}: ${m.message} [${m.ruleId || 'sintaxe'}]`));
}
erros.forEach((e) => console.log(e));
console.log(`${GRUPOS.flat().length} scripts, ${erros.length} problema(s)`);
process.exit(erros.length ? 1 : 0);
