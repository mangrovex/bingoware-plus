// Pantalla del público: bolillero y bolas. No recibe tablas ni ganadoras.

import { Jaula } from "./jaula.js";
import { GIRO, bola, el, mayuscula, pintarTablero, quieto } from "./comun.js";

const { invoke } = window.__TAURI__.core;
const $ = (s) => document.querySelector(s);
const jaula = new Jaula($("#jaula"));
let visto = null;    // lo que se está mostrando
let espera = null;   // bola que todavía no se revela

function pintar(p, entra = false) {
  visto = p;
  $("#titulo").textContent = p?.titulo || "Bingoware Plus";
  const bolas = p?.bolas ?? [], manual = !!p?.manual;
  $("#jaula").hidden = manual;
  $("#escena").classList.toggle("manual", manual);
  jaula.llenar(bolas);
  $("#actual").replaceChildren(bolas.length
    ? bola(bolas.at(-1), `gigante${entra ? " entra" : ""}`)
    : el("p", "", "En un momento sale la primera bola"));
  $("#anteriores").replaceChildren(...(bolas.length
    ? [el("div", "cuenta", bolas.length === 1 ? "1 bola" : `${bolas.length} bolas`),
       el("div", "fila", ...bolas.slice(-7, -1).reverse().map((n) => bola(n)))]
    : []));
  $("#dicho").textContent = mayuscula(p?.dicho ?? "");
  pintarTablero($("#tablero"), bolas);
}

function recibir(p) {
  clearTimeout(espera);
  const antes = visto?.bolas ?? [];
  const esNueva = p && visto && p.serie === visto.serie && p.bolas.length === antes.length + 1
    && antes.every((n, i) => n === p.bolas[i]);
  if (!esNueva || p.manual || quieto.matches) return pintar(p, esNueva);
  // Gira al mismo tiempo que la pantalla de quien dirige y luego muestra la bola.
  jaula.girar(GIRO);
  espera = setTimeout(() => pintar(p, true), GIRO);
}

const completa = (activar = null) => invoke("pantalla_completa", { activar }).catch(() => {});
document.addEventListener("dblclick", () => completa());
document.addEventListener("keydown", (ev) => {
  if (ev.key === "Escape") completa(false);
  if (ev.key.toLowerCase() === "f" && !ev.metaKey && !ev.ctrlKey) completa();
});

await window.__TAURI__.event.listen("publico", (ev) => recibir(ev.payload));
pintar(await invoke("estado_publico"));
