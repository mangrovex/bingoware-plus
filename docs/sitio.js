// Demostración de la portada: el mismo bolillero de la aplicación, con el sorteo hecho en el navegador.

import { Jaula } from "./jaula.js";
import { GIRO, bola, el, espera, mayuscula, pintarTablero, quieto } from "./comun.js";
import * as voz from "./voz.js";
import DICHOS from "./dichos.js";

const $ = (s) => document.querySelector(s);
const jaula = new Jaula($("#jaula"));
const canto = { voz: "", velocidad: 1 };
let bolas = [];

/** Entero al azar entre 0 y n - 1, sin sesgo. */
function azar(n) {
  const tope = Math.floor(2 ** 32 / n) * n, v = new Uint32Array(1);
  do crypto.getRandomValues(v); while (v[0] >= tope);
  return v[0] % n;
}

function pintar() {
  jaula.llenar(bolas);
  pintarTablero($("#tablero"), bolas);
  for (const b of $("#tablero").querySelectorAll("button")) b.disabled = true;
}

$("#sacar").onclick = async () => {
  const boton = $("#sacar");
  if (bolas.length === 75) {
    bolas = [];
    pintar();
    $("#actual").replaceChildren(el("p", "", "Bolillero lleno otra vez."));
    boton.textContent = "Sacar bola";
    return;
  }
  boton.disabled = true;
  voz.callar();
  const quedan = Array.from({ length: 75 }, (_, i) => i + 1).filter((n) => !bolas.includes(n));
  const n = quedan[azar(quedan.length)];
  jaula.girar(GIRO);
  await espera(quieto.matches ? 0 : GIRO);
  bolas = [...bolas, n];
  pintar();
  $("#actual").replaceChildren(bola(n, "gigante entra"), el("p", "", mayuscula(DICHOS[n - 1])));
  if ($("#voz").checked) voz.decir(voz.textoCanto(n, DICHOS[n - 1]), canto);
  boton.disabled = false;
  boton.textContent = bolas.length === 75 ? "Empezar de nuevo" : "Sacar bola";
};
$("#voz").onchange = (ev) => {
  const n = bolas.at(-1);
  if (!ev.target.checked) voz.callar();
  else if (n) voz.decir(voz.textoCanto(n, DICHOS[n - 1]), canto);
};
if (!("speechSynthesis" in window)) $("#voz").parentElement.hidden = true;

pintar();
