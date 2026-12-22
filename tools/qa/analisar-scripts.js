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

const comum = (s) => s.replace(/\binline function\b/g, 'function').replace(/\bconst var\b/g, 'var').replace(/\blocal (?=[A-Za-z_])/g, 'var ')
  .replace(/\breg (?=[A-Za-z_])/g, 'var ').replace(/\bfor\s*\((?!var )(\w+) in /g, 'for (var $1 in ')
  .replace(/\bfor\s*\((\w+) = /g, 'for (var $1 = ');

const esquecidos = fs.readdirSync(SCR).filter((f) => f.endsWith('.js') && !GRUPOS.flat().includes(f));
let erros = esquecidos.map((f) => `${f}: script novo, ponha em GRUPOS no tools/qa/analisar-scripts.js`);
const globais = Object.fromEntries(DO_HISE.map((n) => [n, 'readonly']));
for (const grupo of GRUPOS) {
  let tudo = '';
  const onde = [];
  for (const f of grupo) {
    const t = comum(fs.readFileSync(path.join(SCR, f), 'utf8'));
    t.split('\n').forEach((_, i) => onde.push(`${f}:${i + 1}`));
    tudo += t + '\n';
  }
  const achados = new Linter().verify(tudo, [{
    languageOptions: { ecmaVersion: 2022, sourceType: 'script', globals: globais },
    linterOptions: { reportUnusedDisableDirectives: 'off' },
    rules: Object.fromEntries(REGRAS.map((r) => [r, 2])),
  }]);
  erros = erros.concat(achados.map((m) => `${onde[m.line - 1]}: ${m.message} [${m.ruleId || 'sintaxe'}]`));
}
erros.forEach((e) => console.log(e));
console.log(`${GRUPOS.flat().length} scripts, ${erros.length} problema(s)`);
process.exit(erros.length ? 1 : 0);
