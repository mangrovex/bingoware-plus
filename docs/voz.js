// Canta las bolas con la voz del sistema. Solo la usa la pantalla de quien dirige.

import { letra } from "./comun.js";

const LETRA_HABLADA = { B: "Be", I: "I", N: "Ene", G: "Ge", O: "O" };
const PREFERIDAS = ["es-EC", "es-CO", "es-MX", "es-US", "es-419", "es-ES"];
const LIMITE = 15000; // por si el sistema no avisa que terminó

let actual = null; // se conserva para que el navegador no la descarte mientras habla

const motor = () => window.speechSynthesis;
const idioma = (v) => v.lang.replace("_", "-");

/** Voces en español, primero las latinoamericanas. */
export function voces() {
  const puesto = (v) => (PREFERIDAS.indexOf(idioma(v)) + 1 || 99) - (v.default ? 0.5 : 0) - (/paulina|m[oó]nica/i.test(v.name) ? 0.4 : 0);
  return (motor()?.getVoices() ?? []).filter((v) => /^es\b/i.test(idioma(v))).sort((a, b) => puesto(a) - puesto(b));
}
export const alCambiarVoces = (f) => motor()?.addEventListener?.("voiceschanged", f);

export function callar() {
  motor()?.cancel();
  actual?.terminar();
}

/** Texto que se dice: letra, número y, si hay, el dicho. */
export function textoCanto(n, dicho) {
  return `${LETRA_HABLADA[letra(n)]}, ${n}.${dicho ? ` ${dicho}${/[.!?…]$/.test(dicho) ? "" : "."}` : ""}`;
}

export function decir(texto, canto) {
  callar();
  if (!motor() || !window.SpeechSynthesisUtterance) return;
  const frase = new SpeechSynthesisUtterance(texto);
  const voz = voces().find((v) => v.voiceURI === canto.voz) ?? voces()[0];
  if (voz) frase.voice = voz;
  frase.lang = voz ? idioma(voz) : "es-MX";
  frase.rate = canto.velocidad;
  const este = { frase };
  este.fin = new Promise((listo) => {
    const limite = setTimeout(() => este.terminar(), LIMITE);
    este.terminar = () => {
      clearTimeout(limite);
      if (actual === este) actual = null;
      listo();
    };
    frase.onend = frase.onerror = este.terminar;
  });
  actual = este;
  motor().speak(frase);
}

/** Se cumple cuando termina lo que se está diciendo. */
export const silencio = () => actual?.fin ?? Promise.resolve();
