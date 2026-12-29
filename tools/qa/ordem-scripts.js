// Os scripts da tela na ordem em que o HISE lê: os include() do Interface.js, com os de dentro de cada um.
// Um arquivo novo só precisa entrar lá; os testes e o simulador das telas usam esta lista.
const fs = require('fs');
const path = require('path');

module.exports = (pasta) => {
  const ordem = [];
  const abre = (f) => {
    if (ordem.includes(f)) return;
    for (const m of fs.readFileSync(path.join(pasta, f), 'utf8').matchAll(/^include\("([^"]+)"\);/gm)) abre(m[1]);
    ordem.push(f);
  };
  abre('ScriptProcessors/KVStage/Interface.js');
  return ordem.slice(0, -1); // o Interface.js em si só tem os callbacks do MIDI
};
