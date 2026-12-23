// Piezas que comparten la pantalla de quien dirige y la del público.

export const LETRAS = "BINGO";
export const quieto = matchMedia("(prefers-reduced-motion: reduce)");
export const espera = (ms) => new Promise((r) => setTimeout(r, ms));
export const letra = (n) => LETRAS[Math.floor((n - 1) / 15)];

/** Primera letra en mayúscula, aunque empiece con un signo como «¡». */
export const mayuscula = (t) => t.replace(/\p{L}/u, (l) => l.toUpperCase());

/** Tiempo que gira el bolillero antes de mostrar la bola, igual en ambas pantallas. */
export const GIRO = 1000;

/** Crea un elemento. El texto siempre va como texto, nunca como HTML. */
export function el(etiqueta, clase = "", ...hijos) {
  const e = document.createElement(etiqueta);
  if (clase) e.className = clase;
  e.append(...hijos);
  return e;
}

export function bola(n, clase = "") {
  const i = clase ? el("i", "", el("small", "", letra(n)), String(n)) : el("i", "", String(n));
  const b = el("div", `bola ${letra(n)} ${clase}`, i);
  b.style.setProperty("--c", `var(--${letra(n)})`);
  return b;
}

/** Tablero de 75 números. Con `alElegir`, los que faltan se pueden pulsar. */
export function pintarTablero(tablero, bolas, alElegir) {
  const ultima = bolas.at(-1);
  tablero.classList.toggle("manual", !!alElegir);
  tablero.replaceChildren(...[...LETRAS].flatMap((l, c) => [
    el("b", "", l),
    ...Array.from({ length: 15 }, (_, i) => {
      const n = c * 15 + i + 1, salio = bolas.includes(n);
      const b = el("button", `${salio ? `salio ${l}` : ""} ${n === ultima ? "ultima" : ""}`, String(n));
      b.style.setProperty("--c", `var(--${l})`);
      b.disabled = salio;
      if (alElegir) b.onclick = () => alElegir(n);
      else b.tabIndex = -1;
      return b;
    }),
  ]));
}

// ---------- Tablas ----------

export const SIMBOLOS = {
  estrella: "M0-1 .25-.33.95-.31.4.13.59.81 0 .42-.59.81-.4.13-.95-.31-.25-.33Z",
  corazon: "M0 .9C-1.5-.15-.95-1.1 0-.45.95-1.1 1.5-.15 0 .9Z",
  rombo: "M0-1 .75 0 0 1-.75 0Z",
  circulo: "M.85 0A.85.85 0 1 1-.85 0 .85.85 0 1 1 .85 0Z",
};

function simbolo(tipo) {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg"), trazo = document.createElementNS(ns, "path");
  svg.setAttribute("viewBox", "-1.1 -1.1 2.2 2.2");
  svg.setAttribute("role", "img");
  svg.setAttribute("aria-label", "Libre");
  trazo.setAttribute("d", SIMBOLOS[tipo]);
  svg.append(trazo);
  return svg;
}

function esOscuro(hex) {
  const c = parseInt(hex.slice(1), 16);
  return 0.299 * (c >> 16) + 0.587 * ((c >> 8) & 255) + 0.114 * (c & 255) < 153;
}

/** Dibuja una tabla de 25 números (0 es la casilla libre) con el diseño dado. */
export function dibujarTabla(numeros, diseno, marcas = new Set()) {
  const casillas = el("div", `casillas ${diseno.cuadricula}`, ...[...LETRAS].map((l) => el("b", "", l)));
  for (const v of numeros) {
    casillas.append(v === 0 ? el("span", "libre", simbolo(diseno.simbolo)) : el("span", marcas.has(v) ? "marcada" : "", String(v)));
  }
  const t = el("div", "tabla", casillas);
  t.style.setProperty("--serie", diseno.color);
  t.style.setProperty("--sobre", esOscuro(diseno.color) ? "#fff" : "#111");
  t.style.setProperty("--fondo", diseno.fondo);
  t.style.setProperty("--numeros", diseno.numeros);
  return t;
}
