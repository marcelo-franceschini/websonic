import test from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { runInNewContext } from "node:vm";

function elementoTexto() {
  return {
    textContent: "",
    hidden: true,
    className: "",
    set innerHTML(valor) {
      throw new Error(`Texto não deve ser interpretado como HTML: ${valor}`);
    },
  };
}

test("mensagens e resultado da ROM preservam marcação como texto", async () => {
  const codigo = await readFile(new URL("../app.js", import.meta.url), "utf8");
  const trecho = codigo.match(/function mostrarErroJogo\(texto\) \{[\s\S]*?\n\}\n\nfunction limparErroJogo\(\) \{[\s\S]*?\n\}\n\nfunction mostrarResultadoRom\(valida, veredito, sha1, tamanho\) \{[\s\S]*?\n\}/);
  assert.ok(trecho, "funções de exibição devem estar disponíveis para o teste");

  const elementos = {
    elErroJogo: elementoTexto(),
    caixaResultado: elementoTexto(),
    elVeredito: elementoTexto(),
    elSha1: elementoTexto(),
    elTamanho: elementoTexto(),
  };
  const funcoes = runInNewContext(`${trecho[0]}\n({ mostrarErroJogo, limparErroJogo, mostrarResultadoRom })`, elementos);
  const texto = '<img src=x onerror="alert(1)">&';

  funcoes.mostrarErroJogo(texto);
  assert.equal(elementos.elErroJogo.textContent, texto);
  assert.equal(elementos.elErroJogo.hidden, false);
  funcoes.limparErroJogo();
  assert.equal(elementos.elErroJogo.textContent, "");
  assert.equal(elementos.elErroJogo.hidden, true);

  funcoes.mostrarResultadoRom(false, texto, texto, texto);
  assert.equal(elementos.caixaResultado.hidden, false);
  assert.equal(elementos.caixaResultado.className, "erro");
  assert.equal(elementos.elVeredito.textContent, texto);
  assert.equal(elementos.elSha1.textContent, texto);
  assert.equal(elementos.elTamanho.textContent, texto);
});
