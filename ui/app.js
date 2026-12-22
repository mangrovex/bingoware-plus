import { Jaula } from "./jaula.js";
import { GIRO, LETRAS, bola, dibujarTabla, el, espera, letra, mayuscula, pintarTablero, quieto } from "./comun.js";
import * as voz from "./voz.js";

const { invoke } = window.__TAURI__.core;
const $ = (s, en = document) => en.querySelector(s);
const POR_PAGINA = 24;
const MAX_FICHAS = 150;

let serie = null;      // serie abierta
let partida = null;    // partida de esa serie, con ganadoras y catálogo de figuras
let pagina = 0;
let revisada = null;   // tabla que se está verificando
let ocupado = false;   // hay una bola saliendo
let reloj = null;      // temporizador del sorteo automático
let canto = null;       // voz y dichos
let disenos = [];      // biblioteca de diseños
let pendiente = null;  // contenido de Bingoware por importar

const jaula = new Jaula($("#jaula"));

// ---------- Utilidades ----------

const codigo = (n) => serie.id + String(n).padStart(4, "0");
const figura = (id) => partida.catalogo.find((f) => f.id === id);

function avisar(texto, ms = 5000) {
  const a = $("#aviso");
  a.textContent = texto;
  a.hidden = false;
  clearTimeout(avisar.t);
  avisar.t = setTimeout(() => (a.hidden = true), ms);
}

/** Ejecuta una acción y muestra el error si falla. */
async function intentar(accion) {
  try { return await accion(); } catch (e) { avisar(String(e), 8000); }
}

function confirmar(titulo, texto, boton) {
  const d = $("#dlg-confirmar");
  $("h2", d).textContent = titulo;
  $("p", d).textContent = texto;
  $(".primario", d).textContent = boton;
  d.returnValue = "";
  d.showModal();
  return new Promise((r) => d.addEventListener("close", () => r(d.returnValue === "si"), { once: true }));
}

/** Conecta un diálogo con formulario: si `guardar` falla, el error queda a la vista. */
function dialogo(id, guardar, cerrar = true) {
  const d = $(id), form = $("form", d);
  form.addEventListener("submit", async (ev) => {
    ev.preventDefault();
    const boton = $("menu .primario", d);
    boton.disabled = true;
    $(".error", d).textContent = "";
    try {
      await guardar(form.elements);
      if (cerrar) d.close();
    } catch (e) {
      $(".error", d).textContent = String(e);
    } finally {
      boton.disabled = false;
    }
  });
  $(".cerrar", d).addEventListener("click", () => d.close());
  return { form, abrir: () => { $(".error", d).textContent = ""; d.showModal(); } };
}

// ---------- Series ----------

async function cargarSeries() {
  const { series, danados } = await invoke("listar_series");
  if (danados.length) avisar(`No se pudo leer: ${danados.join(", ")}`, 10000);
  $("#series").replaceChildren(...series.map((s) => {
    const b = el("button", "", el("b", "", s.id), `${s.titulo || "Sin título"}, ${s.tablas} tablas`);
    if (s.id === serie?.id) b.setAttribute("aria-current", "true");
    b.onclick = () => !ocupado && intentar(() => abrir(s.id));
    return b;
  }));
  $("#vacio").hidden = series.length > 0;
  return series;
}

async function abrir(id, vista) {
  pararAuto();
  callar();
  ultimoCanto = "";
  const r = await invoke("abrir_serie", { id });
  serie = r.serie;
  partida = r.partida;
  pagina = 0;
  revisada = null;
  $("#abierta").hidden = false;
  $("#titulo").textContent = `${serie.titulo || "Sin título"}, serie ${serie.id}`;
  mostrar(vista ?? (partida.bolas.length ? "juego" : "tablas"));
  pintarTablas();
  pintarJuego();
  jaula.llenar(partida.bolas);
  await cargarSeries();
}

function mostrar(vista) {
  if (vista !== "juego") pararAuto();
  for (const v of ["tablas", "juego"]) {
    $(`#vista-${v}`).hidden = v !== vista;
    $(`#tab-${v}`).setAttribute("aria-selected", v === vista);
  }
}

const dlgSerie = dialogo("#dlg-serie", async (f) => {
  const textos = {
    titulo: f.titulo.value,
    pie: f.pie.value,
    diseno: f.diseno.value,
    nombres: f.nombres.value.trimEnd() ? f.nombres.value.trimEnd().split(/\r?\n/).map((n) => n.trim()) : [],
  };
  const modo = $("#dlg-serie").dataset.modo;
  let id = f.id.value;
  if (modo === "editar") {
    id = serie.id;
    await invoke("editar_serie", { id, textos });
  } else if (modo === "importar") {
    id = await invoke("importar_serie", { id, contenido: pendiente, textos });
  } else {
    id = await invoke("crear_serie", { id, cantidad: f.cantidad.valueAsNumber, libre: f.libre.value, textos });
  }
  await abrir(id, "tablas");
});

function abrirDlgSerie(modo, id = "") {
  const d = $("#dlg-serie"), f = dlgSerie.form.elements;
  const editar = modo === "editar";
  d.dataset.modo = modo;
  $("h2", d).textContent = { crear: "Nueva serie de tablas", importar: "Importar serie de Bingoware 1.5", editar: `Textos y diseño de la serie ${serie?.id}` }[modo];
  $(".aceptar", d).textContent = { crear: "Generar tablas", importar: "Importar tablas", editar: "Guardar cambios" }[modo];
  d.querySelectorAll(".solo-generar").forEach((e) => (e.hidden = modo !== "crear"));
  d.querySelectorAll(".solo-nueva:not(.solo-generar)").forEach((e) => (e.hidden = editar));
  f.id.required = !editar;
  f.cantidad.required = modo === "crear";
  f.cantidad.disabled = modo !== "crear";
  f.id.value = id;
  f.titulo.value = editar ? serie.titulo : "Gran bingo";
  f.pie.value = editar ? serie.pie : "";
  // Si el diseño de la serie ya no está en la biblioteca, se puede conservar.
  const suelto = editar && !disenos.some((d) => d.id === serie.diseno.id);
  f.diseno.replaceChildren(
    ...(suelto ? [new Option(`${serie.diseno.nombre} (actual)`, "")] : []),
    ...disenos.map((d) => new Option(d.nombre, d.id)));
  f.diseno.value = suelto ? "" : editar ? serie.diseno.id : disenos[0].id;
  f.nombres.value = editar ? serie.nombres.join("\n") : "";
  dlgSerie.abrir();
}

$("#btn-nueva").onclick = $("#btn-primera").onclick = () => abrirDlgSerie("crear");
$("#btn-editar").onclick = () => abrirDlgSerie("editar");
$("#btn-importar").onclick = () => $("#archivo").click();
$("#archivo").onchange = async (ev) => {
  const archivo = ev.target.files[0];
  if (!archivo) return;
  pendiente = await archivo.text();
  ev.target.value = "";
  abrirDlgSerie("importar", archivo.name.match(/^set\.([A-Za-z0-9-]{1,12})\.dat$/)?.[1] ?? "");
};
$("#btn-eliminar").onclick = async () => {
  const si = await confirmar(`¿Eliminar la serie ${serie.id}?`,
    `Se borran sus ${serie.tablas.length} tablas y la partida. Las tablas impresas ya no se podrán verificar. No se puede deshacer.`, "Eliminar serie");
  if (!si) return;
  await intentar(async () => {
    await invoke("eliminar_serie", { id: serie.id });
    serie = partida = null;
    $("#abierta").hidden = true;
    const series = await cargarSeries();
    if (series.length) await abrir(series[0].id);
  });
};
$("#tab-tablas").onclick = () => mostrar("tablas");
$("#tab-juego").onclick = () => mostrar("juego");

// ---------- Tablas ----------

function tablaDeSerie(n, marcas) {
  const t = dibujarTabla(serie.tablas[n - 1], serie.diseno, marcas);
  t.append(el("div", "pie", el("span", "", serie.nombres[n - 1] ?? ""), el("span", "", codigo(n))));
  return t;
}

function pintarTablas() {
  const total = serie.tablas.length, paginas = Math.ceil(total / POR_PAGINA);
  const desde = pagina * POR_PAGINA + 1, hasta = Math.min(total, desde + POR_PAGINA - 1);
  $("#rejilla").replaceChildren(...Array.from({ length: hasta - desde + 1 }, (_, i) => tablaDeSerie(desde + i)));
  $("#rejilla").scrollTop = 0;
  $("#pag-texto").textContent = `${desde} a ${hasta} de ${total}`;
  $("#pag-antes").disabled = pagina === 0;
  $("#pag-despues").disabled = pagina >= paginas - 1;
}
$("#pag-antes").onclick = () => { pagina--; pintarTablas(); };
$("#pag-despues").onclick = () => { pagina++; pintarTablas(); };

const dlgPdf = dialogo("#dlg-pdf", async (f) => {
  const ruta = await invoke("crear_pdf", {
    id: serie.id, desde: f.desde.valueAsNumber, hasta: f.hasta.valueAsNumber, porHoja: Number(f.porHoja.value),
  });
  avisar(`PDF guardado en ${ruta}`, 9000);
});
$("#btn-pdf").onclick = () => {
  const f = dlgPdf.form.elements;
  f.desde.max = f.hasta.max = f.hasta.value = serie.tablas.length;
  f.desde.value = 1;
  dlgPdf.abrir();
};

// ---------- Juego ----------

function mini(mascara) {
  return el("div", "mini", ...Array.from({ length: 25 }, (_, i) => el("span", (mascara >> i) & 1 ? "si" : "")));
}
// La línea tiene diez variantes (filas y columnas); se ilustra con la fila central.
const muestra = (f) => mini(f.id === "linea" ? 0b11111 << 10 : f.mascaras[0]);

function pintarJuego(entra = false) {
  const { bolas, manual } = partida, ultima = bolas.at(-1);

  const salida = $("#salida");
  if (ultima) {
    const previas = el("div", "previas", ...bolas.slice(-5, -1).reverse().map((n) => bola(n)));
    salida.replaceChildren(bola(ultima, `gigante${entra ? " entra" : ""}`),
      el("div", "", el("div", "cuenta", `${bolas.length} de 75 bolas`), previas),
      el("p", "dicho", mayuscula(dichoDe(ultima))));
  } else {
    salida.replaceChildren(el("p", "", `Todavía no sale ninguna bola. Hay ${partida.enJuego} tablas en juego.`));
  }

  pintarTablero($("#tablero"), bolas, manual && !partida.terminada ? registrar : null);

  $("#jaula").hidden = $("#btn-sacar").hidden = $("#fila-auto").hidden = manual;
  $("#form-manual").hidden = !manual || partida.terminada;
  if (entra) cantarBola();
  controles();
  pintarGanadoras();
  pintarRevision();
}

const dichoDe = (n) => (canto.chistes && canto.dichos[n - 1]) || "";
let ultimoCanto = ""; // lo que dice el botón Repetir canto
let turnoVoz = 0;     // descarta anuncios pendientes si pasó algo más
function callar() {
  turnoVoz++;
  voz.callar();
}
function cantar(texto) {
  callar();
  ultimoCanto = texto;
  if (canto.activo) voz.decir(texto, canto);
}
function cantarBola() {
  const n = partida?.bolas.at(-1);
  if (n) cantar(voz.textoCanto(n, dichoDe(n)));
}
/** Anuncia un bingo; si todavía se está cantando la bola, espera a que termine. */
async function anunciar(texto) {
  const mio = ++turnoVoz;
  ultimoCanto = texto;
  await voz.silencio();
  if (mio === turnoVoz) cantar(texto);
}
const enVoz = (t) => (serie.nombres[t - 1] ? `${t}, ${serie.nombres[t - 1]}` : `${t}`);

function controles() {
  const fin = partida.terminada || partida.bolas.length === 75, vacia = partida.bolas.length === 0;
  $("#btn-sacar").disabled = ocupado || fin || !!reloj;
  $("#btn-sacar").textContent = partida.terminada ? "Juego terminado" : fin ? "Salieron todas" : "Sacar bola";
  $("#btn-auto").disabled = fin;
  $("#btn-auto").textContent = reloj ? "Detener" : "Sacar solo";
  $("#btn-auto").setAttribute("aria-pressed", !!reloj);
  for (const b of ["#btn-deshacer", "#btn-reiniciar"]) $(b).disabled = ocupado || vacia || !!reloj;
  $("#btn-repetir").disabled = ocupado || vacia || !canto.activo;
  $("#btn-config").disabled = ocupado || !!reloj;
}

const cierre = (id) => partida.cierres.find((c) => c.figura === id);
/** Mientras no salga otra bola se pueden sumar tablas o corregir. */
const abierto = (c) => c.turno === partida.bolas.length && !(c.tablas.length > 1 && c.premio);

/** Situación de una tabla que completó una figura. */
function situacion(tabla, id) {
  const c = cierre(id);
  if (!c) return "falta que cante";
  if (!c.tablas.includes(tabla)) return "no cantó";
  if (!c.premio) return "entra al sorteo";
  return c.premio === tabla ? "premio" : "premio consuelo";
}

function ficha(tabla, clase, detalle, alPulsar) {
  const nombre = serie.nombres[tabla - 1];
  const b = el("button", `ficha ${clase}`, codigo(tabla) + " ", el("small", "", [detalle, nombre].filter(Boolean).join(", ")));
  b.dataset.tabla = tabla;
  b.onclick = alPulsar ?? (() => { revisada = tabla; pintarRevision(); });
  return b;
}

function recortar(lista, crear) {
  const fichas = el("div", "fichas", ...lista.slice(0, MAX_FICHAS).map(crear));
  if (lista.length > MAX_FICHAS) fichas.append(el("p", "", `y ${lista.length - MAX_FICHAS} más. Escribe su número en Verificar tabla.`));
  return fichas;
}

function pintarGanadoras() {
  const activas = partida.catalogo.filter((f) => partida.figuras.includes(f.id));
  // Primero las figuras en juego, luego las que esperan turno y al final las terminadas.
  const espera = (f) => partida.en_espera.includes(f.id);
  const orden = [...activas.filter((f) => !cierre(f.id) && !espera(f)), ...activas.filter(espera), ...activas.filter((f) => cierre(f.id))];
  $("#lista").replaceChildren(
    ...(partida.terminada ? [el("p", "fin", "El juego terminó: todas las figuras tienen ganadora.")] : []),
    ...orden.map(pintarFigura));
}

function pintarFigura(f) {
  const c = cierre(f.id), grupo = el("div", `grupo ${c ? "terminada" : ""}`, muestra(f));
  grupo.dataset.figura = f.id;
  // Las que acaban de completarla van primero; después, por orden.
  const turno = partida.bolas.length, g = partida.ganadoras.filter((x) => x.figura === f.id);
  const libres = [...g.filter((x) => x.turno === turno), ...g.filter((x) => x.turno !== turno)]
    .filter((x) => !c?.tablas.includes(x.tabla));
  const paraCantar = () => recortar(libres, (x) => {
    const n = partida.bolas[x.turno - 1];
    return ficha(x.tabla, !c && x.turno === turno ? "lista nueva" : "lista", `con ${letra(n)}${n}`, () => registrarBingo(f.id, x.tabla));
  });
  const titulo = (texto) => el("h3", "", `${f.nombre}, `, el("span", "", texto));

  if (partida.en_espera.includes(f.id)) {
    grupo.classList.add("espera");
    grupo.append(titulo("empieza cuando terminen las cuatro esquinas"));
    return grupo;
  }
  if (!c) {
    if (!libres.length) grupo.append(titulo("en juego. Nadie la completa todavía"));
    else grupo.append(titulo(libres.length === 1 ? "la completó 1 tabla" : `la completaron ${libres.length} tablas`),
      el("p", "guia", "Presiona la tabla que cante bingo. Si nadie canta, sigue sacando bolas."), paraCantar());
    return grupo;
  }

  const n = partida.bolas[c.turno - 1];
  grupo.append(titulo(`terminó con ${letra(n)}${n}`));
  if (c.premio) {
    grupo.append(el("div", "fichas", ficha(c.premio, "premio", "Premio")));
    const resto = c.tablas.filter((t) => t !== c.premio);
    if (resto.length) grupo.append(el("h4", "", "Premio consuelo"), recortar(resto, (t) => ficha(t, "", "")));
  } else {
    const b = el("button", "sortear", "Sortear premio");
    b.onclick = () => sortear(f.id);
    grupo.append(el("p", "guia", `Cantaron ${c.tablas.length} tablas a la vez.`), recortar(c.tablas, (t) => ficha(t, "empate", "")), b);
  }
  if (abierto(c)) {
    if (libres.length) grupo.append(el("p", "guia", "¿Cantó alguien más? Presiona su tabla antes de sacar otra bola."), paraCantar());
    const b = el("button", "anular", "Corregir: nadie cantó");
    b.onclick = () => ordenar("anular_bingo", { figura: f.id });
    grupo.append(b);
  }
  return grupo;
}

/** Espera a que termine de salir la bola, si hay una girando, y aplica la orden. */
async function ordenar(comando, datos) {
  pararAuto();
  const id = serie.id;
  while (ocupado) await espera(50);
  if (serie?.id === id) return actualizar(comando, datos);
}
/** Quien dirige registra la tabla que cantó: termina la figura. */
async function registrarBingo(id, tabla) {
  revisada = tabla;
  if (!(await ordenar("cantar_bingo", { figura: id, tabla }))) return;
  const primera = cierre(id).tablas.length === 1;
  anunciar(primera ? `¡Bingo! ${figura(id).nombre} para la tabla ${enVoz(tabla)}.` : `¡También hay bingo en la tabla ${enVoz(tabla)}!`);
}

/** Recorre las tablas que cantaron y se detiene en la que ya eligió Rust. */
async function sortear(id) {
  if (ocupado) return;
  ocupado = true;
  controles();
  await intentar(async () => {
    const nueva = await invoke("sortear_premio", { id: serie.id, figura: id });
    const grupo = $(`[data-figura="${id}"]`), fichas = [...grupo.querySelectorAll(".ficha.empate")];
    $(".sortear", grupo).disabled = true;
    const premio = nueva.cierres.find((c) => c.figura === id).premio;
    if (!quieto.matches && fichas.length > 1) {
      let previa;
      for (let i = 0; i < 20; i++) {
        const otras = fichas.filter((f) => f !== previa);
        const f = i === 19 ? fichas.find((x) => Number(x.dataset.tabla) === premio) ?? otras[0] : otras[Math.floor(Math.random() * otras.length)];
        previa?.classList.remove("suena");
        f.classList.add("suena");
        previa = f;
        await espera(45 + i * i * 0.9);
      }
      await espera(350);
    }
    partida = nueva;
    revisada = premio;
    const resto = cierre(id).tablas.filter((t) => t !== premio);
    const consuelo = resto.length > 6 ? `las otras ${resto.length} tablas`
      : resto.length > 1 ? `las tablas ${resto.slice(0, -1).join(", ")} y ${resto.at(-1)}` : `la tabla ${resto[0]}`;
    anunciar(`El premio es para la tabla ${enVoz(premio)}. Premio consuelo para ${consuelo}.`);
  });
  ocupado = false;
  pintarJuego();
}

function pintarRevision() {
  const zona = $("#revision");
  if (!revisada) {
    zona.replaceChildren(el("p", "suave", "Cuando alguien cante bingo, escribe el número de su tabla y verifica si completó una figura."));
    return;
  }
  const g = partida.ganadoras.filter((x) => x.tabla === revisada);
  const texto = g.length ? `${codigo(revisada)} completa: ${g.map((x) => `${figura(x.figura).nombre} (${situacion(revisada, x.figura)})`).join(", ")}`
    : revisada > partida.enJuego ? `${codigo(revisada)} no está en juego`
    : `${codigo(revisada)} todavía no completa ninguna figura`;
  const cantos = g.filter((x) => !cierre(x.figura) || (abierto(cierre(x.figura)) && !cierre(x.figura).tablas.includes(revisada)));
  zona.replaceChildren(el("p", "", texto), ...cantos.map((x) => {
    const b = el("button", "primario canto", `Cantó bingo: ${figura(x.figura).nombre}`);
    b.onclick = () => registrarBingo(x.figura, revisada);
    return b;
  }), tablaDeSerie(revisada, new Set(partida.bolas)));
}

$("#form-verificar").onsubmit = (ev) => {
  ev.preventDefault();
  let t = $("#num-tabla").value.trim().toUpperCase();
  if (t.startsWith(serie.id) && t.length >= serie.id.length + 4) t = t.slice(serie.id.length);
  const n = /^\d+$/.test(t) ? Number(t) : 0;
  if (n < 1 || n > serie.tablas.length) return avisar(`Escribe un número de tabla entre 1 y ${serie.tablas.length}.`);
  revisada = n;
  pintarRevision();
  $("#num-tabla").select();
};

async function sacar() {
  if (ocupado || !partida || partida.manual || partida.terminada || partida.bolas.length === 75) return;
  ocupado = true;
  controles();
  callar();
  let salio = false;
  await intentar(async () => {
    const nueva = await invoke("sacar_bola", { id: serie.id });
    jaula.girar(GIRO);
    await espera(quieto.matches ? 0 : GIRO);
    partida = nueva;
    salio = true;
    jaula.llenar(partida.bolas);
  });
  ocupado = false;
  if (partida.bolas.length === 75) pararAuto();
  pintarJuego(salio);
}

function programar() {
  reloj = setTimeout(async () => {
    await voz.silencio(); // no cortar el canto si dura más que el intervalo
    if (!reloj) return;
    const antes = partida.bolas.length;
    await sacar();
    if (partida?.bolas.length === antes) pararAuto(); // falló: el aviso ya está a la vista
    if (reloj) programar();
  }, Number($("#cada").value) * 1000);
}
function pararAuto() {
  clearTimeout(reloj);
  reloj = null;
  if (partida) controles();
}
$("#btn-auto").onclick = async () => {
  if (reloj) return pararAuto();
  programar(); // desde ya cuenta como activo
  controles();
};
$("#btn-sacar").onclick = sacar;

async function actualizar(comando, datos = {}) {
  if (ocupado) return;
  ocupado = true;
  if (comando !== "cantar_bingo") {
    callar();
    ultimoCanto = "";
  }
  const ok = await intentar(async () => {
    partida = await invoke(comando, { id: serie.id, ...datos });
    jaula.llenar(partida.bolas);
    return true;
  });
  ocupado = false;
  pintarJuego(comando === "registrar_bola" && ok);
  return ok;
}
const registrar = (n) => actualizar("registrar_bola", { bola: n });

$("#form-manual").onsubmit = async (ev) => {
  ev.preventDefault();
  const campo = $("#num-manual");
  if (await registrar(campo.valueAsNumber)) campo.value = "";
  campo.focus();
};
$("#btn-deshacer").onclick = () => actualizar("deshacer_bola");
$("#btn-reiniciar").onclick = async () => {
  if (await confirmar("¿Reiniciar la partida?", "Se borran las bolas que salieron y las ganadoras registradas. Las tablas y las figuras se conservan.", "Reiniciar partida")) {
    revisada = null;
    actualizar("reiniciar_partida");
  }
};

// Barra espaciadora: sacar bola, salvo que se esté usando un control.
document.addEventListener("keydown", (ev) => {
  if (ev.code !== "Space" || ev.repeat || $("#vista-juego").hidden || !serie || reloj) return;
  if ($("dialog[open]") || ev.target.closest("input, select, textarea, button")) return;
  ev.preventDefault();
  sacar();
});

// ---------- Ajustes de la partida ----------

const dlgConfig = dialogo("#dlg-config", async (f) => {
  if (!$("#editor-propia").hidden) throw "Guarda o cancela primero la figura que estás dibujando.";
  partida = await invoke("configurar_partida", {
    id: serie.id,
    enJuego: f.enJuego.valueAsNumber,
    figuras: marcadas(),
    manual: !!f.manual.value,
  });
  jaula.llenar(partida.bolas);
  pintarJuego();
});
const marcadas = () => [...document.querySelectorAll("#figuras :checked")].map((c) => c.value);

function pintarFiguras(activas) {
  $("#figuras").replaceChildren(...partida.catalogo.map((x) => {
    const c = el("input");
    c.type = "checkbox";
    c.value = x.id;
    c.checked = activas.includes(x.id);
    const opcion = el("div", "opcion", el("label", "", c, muestra(x), el("span", "", x.nombre)));
    if (x.propia) {
      const b = el("button", "editar", "Editar");
      b.type = "button";
      b.setAttribute("aria-label", `Editar la figura ${x.nombre}`);
      b.onclick = () => dibujarFigura(x);
      opcion.append(b);
    }
    return opcion;
  }));
}

$("#btn-config").onclick = () => {
  const f = dlgConfig.form.elements;
  pintarFiguras(partida.figuras);
  cerrarFigura();
  f.enJuego.value = partida.enJuego;
  f.enJuego.max = serie.tablas.length;
  $("small", f.enJuego.parentElement).textContent = `De la 1 a este número. La serie tiene ${serie.tablas.length}.`;
  f.manual.value = partida.manual ? "1" : "";
  dlgConfig.abrir();
};

// ---------- Figuras propias ----------

let boceto = null; // figura que se está dibujando: { id, mascara }

function dibujarFigura(f) {
  boceto = { id: f?.id ?? "", mascara: f?.mascaras[0] ?? 0 };
  $("#nombre-figura").value = f?.nombre ?? "";
  $("#eliminar-figura").hidden = !f;
  $("#error-figura").textContent = "";
  $("#btn-figura").hidden = true;
  $("#editor-propia").hidden = false;
  pintarBoceto();
  $("#nombre-figura").focus();
}
function cerrarFigura() {
  boceto = null;
  $("#editor-propia").hidden = true;
  $("#btn-figura").hidden = false;
}

function pintarBoceto() {
  $("#propia").replaceChildren(...Array.from({ length: 25 }, (_, i) => {
    const si = !!((boceto.mascara >> i) & 1);
    const b = el("button", si ? "si" : "");
    b.type = "button";
    b.setAttribute("aria-label", `Fila ${Math.floor(i / 5) + 1}, columna ${LETRAS[i % 5]}`);
    b.setAttribute("aria-pressed", si);
    b.onclick = () => {
      boceto.mascara ^= 1 << i;
      pintarBoceto();
      $("#propia").children[i].focus();
    };
    return b;
  }));
}

/** Ejecuta el cambio en la biblioteca y refresca la lista sin perder lo que estaba marcado. */
async function cambiarFigura(accion) {
  $("#error-figura").textContent = "";
  try {
    const activas = marcadas(), nueva = !boceto.id;
    const id = await accion();
    ({ partida } = await invoke("abrir_serie", { id: serie.id }));
    pintarFiguras(nueva && id ? [...activas, id] : activas);
    cerrarFigura();
    pintarJuego();
  } catch (e) {
    $("#error-figura").textContent = String(e);
  }
}

$("#btn-figura").onclick = () => dibujarFigura(null);
$("#cancelar-figura").onclick = cerrarFigura;
$("#guardar-figura").onclick = () => cambiarFigura(() => invoke("guardar_figura", { ...boceto, nombre: $("#nombre-figura").value }));
$("#eliminar-figura").onclick = () => cambiarFigura(() => invoke("eliminar_figura", { id: boceto.id }));
$("#nombre-figura").onkeydown = (ev) => {
  if (ev.key === "Enter") { ev.preventDefault(); $("#guardar-figura").click(); }
};

// ---------- Diseños de tabla ----------

const EJEMPLO = [4, 18, 33, 52, 61, 9, 22, 40, 47, 70, 13, 29, 0, 58, 66, 2, 16, 38, 60, 75, 7, 25, 44, 49, 63];
let elegido = ""; // id del diseño que se edita; vacío si es nuevo

const dlgDisenos = dialogo("#dlg-disenos", async () => {
  elegido = await invoke("guardar_diseno", { diseno: leerDiseno() });
  await refrescarDisenos();
  avisar("Diseño guardado");
}, false);

function leerDiseno() {
  const f = dlgDisenos.form.elements;
  return Object.fromEntries([["id", elegido], ...["nombre", "color", "fondo", "numeros", "simbolo", "cuadricula"].map((c) => [c, f[c].value])]);
}

async function refrescarDisenos() {
  disenos = await invoke("listar_disenos");
  if (serie) {
    ({ serie, partida } = await invoke("abrir_serie", { id: serie.id }));
    pintarTablas();
    pintarRevision();
  }
  pintarDisenos();
}

function pintarDisenos() {
  const nuevo = el("button", "nuevo", "Nuevo diseño");
  nuevo.type = "button";
  nuevo.setAttribute("aria-pressed", elegido === "");
  nuevo.onclick = () => elegirDiseno("");
  $("#disenos").replaceChildren(...disenos.map((d) => {
    const b = el("button", "", dibujarTabla(EJEMPLO, d), d.nombre);
    b.type = "button";
    b.setAttribute("aria-pressed", d.id === elegido);
    b.onclick = () => elegirDiseno(d.id);
    return b;
  }), nuevo);
  $("#eliminar-diseno").hidden = !elegido;
  $("#nota-diseno").textContent = elegido
    ? "Al guardar, el cambio se aplica también a las series que usan este diseño."
    : "Para usarlo, elígelo al crear una serie o en Editar textos y diseño.";
}

function elegirDiseno(id) {
  elegido = id;
  const d = disenos.find((x) => x.id === id) ?? { ...disenos[0], nombre: "" };
  const f = dlgDisenos.form.elements;
  for (const c of ["nombre", "color", "fondo", "numeros", "simbolo", "cuadricula"]) f[c].value = d[c];
  $(".error", dlgDisenos.form).textContent = "";
  pintarDisenos();
  pintarMuestra();
}
const pintarMuestra = () => $("#muestra-diseno").replaceChildren(dibujarTabla(EJEMPLO, leerDiseno()));

dlgDisenos.form.addEventListener("input", pintarMuestra);
$("#btn-disenos").onclick = () => {
  if (ocupado) return;
  pararAuto();
  elegirDiseno(serie && disenos.some((d) => d.id === serie.diseno.id) ? serie.diseno.id : disenos[0].id);
  dlgDisenos.abrir();
};
$("#eliminar-diseno").onclick = async () => {
  const d = disenos.find((x) => x.id === elegido);
  if (!(await confirmar(`¿Eliminar el diseño ${d.nombre}?`, "Las series que lo usan conservan su aspecto.", "Eliminar diseño"))) return;
  try {
    await invoke("eliminar_diseno", { id: elegido });
    await refrescarDisenos();
    elegirDiseno(disenos[0].id);
  } catch (e) {
    $(".error", dlgDisenos.form).textContent = String(e);
  }
};

// ---------- Voz y chistes ----------

const dlgCanto = dialogo("#dlg-canto", async (f) => {
  const nuevo = leerCanto(f);
  await invoke("guardar_canto", { canto: nuevo });
  ({ canto } = await invoke("ver_canto"));
  if (!canto.activo) callar();
  if (partida) pintarJuego();
});
const leerCanto = (f) => ({
  activo: f.activo.checked,
  chistes: f.chistes.checked,
  voz: f.voz.value,
  velocidad: Number(f.velocidad.value),
  dichos: [...document.querySelectorAll("#dichos input")].map((c) => c.value),
});

function pintarDichos(dichos) {
  $("#dichos").replaceChildren(...dichos.map((d, i) => {
    const campo = el("input"), oir = el("button", "", "Oír");
    campo.value = d;
    campo.maxLength = 80;
    campo.setAttribute("aria-label", `Chiste de la bola ${i + 1}`);
    oir.type = "button";
    oir.setAttribute("aria-label", `Oír la bola ${i + 1}`);
    oir.onclick = () => voz.decir(voz.textoCanto(i + 1, campo.value.trim()), leerCanto(dlgCanto.form.elements));
    return el("div", "", bola(i + 1), campo, oir);
  }));
}
function pintarVoces(elegida) {
  const lista = voz.voces(), campo = dlgCanto.form.elements.voz;
  campo.replaceChildren(new Option("Automática", ""), ...lista.map((v) => new Option(`${v.name} (${v.lang})`, v.voiceURI)));
  campo.value = lista.some((v) => v.voiceURI === elegida) ? elegida : "";
  $("#sin-voz").hidden = lista.length > 0;
}
voz.alCambiarVoces(() => pintarVoces(dlgCanto.form.elements.voz.value || canto?.voz));

$("#btn-canto").onclick = () => {
  if (ocupado) return;
  pararAuto();
  const f = dlgCanto.form.elements;
  f.activo.checked = canto.activo;
  f.chistes.checked = canto.chistes;
  f.velocidad.value = String(canto.velocidad);
  pintarVoces(canto.voz);
  pintarDichos(canto.dichos);
  dlgCanto.abrir();
};
$("#dlg-canto").addEventListener("close", callar);
$("#dichos-originales").onclick = async () => pintarDichos((await invoke("ver_canto")).originales);
$("#btn-repetir").onclick = () => (ultimoCanto ? cantar(ultimoCanto) : cantarBola());

$("#btn-publico").onclick = () => intentar(() => invoke("abrir_publico"));

// ---------- Inicio ----------

intentar(async () => {
  disenos = await invoke("listar_disenos");
  ({ canto } = await invoke("ver_canto"));
  const series = await cargarSeries();
  if (series.length) await abrir(series[0].id);
});
