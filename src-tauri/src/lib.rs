//! Comandos que usa la interfaz. La lógica vive en los demás módulos.

mod almacen;
mod bingo;
mod canto;
mod diseno;
mod importar;
mod pdf;

use almacen::{normalizar_id, Almacen, Resumen};
use bingo::{CasillaLibre, Figura, Ganadora, Partida, Serie};
use canto::Canto;
use diseno::Diseno;
use serde::{Deserialize, Serialize};
use std::sync::{Mutex, MutexGuard};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_opener::OpenerExt;

type Estado<'a> = State<'a, Mutex<Almacen>>;
type Resultado<T> = Result<T, String>;

/// Etiqueta de la ventana del público y nombre del evento que la actualiza.
const PUBLICO: &str = "publico";

#[derive(Serialize)]
struct Listado {
    series: Vec<Resumen>,
    danados: Vec<String>,
}

#[derive(Serialize)]
struct VistaPartida {
    #[serde(flatten)]
    partida: Partida,
    ganadoras: Vec<Ganadora>,
    terminada: bool,
    /// Figuras activas que esperan a que termine otra.
    en_espera: Vec<String>,
    catalogo: Vec<Figura>,
}

#[derive(Serialize)]
struct Apertura {
    serie: Serie,
    partida: VistaPartida,
}

/// Lo único que recibe la pantalla del público: nada de tablas ni ganadoras.
#[derive(Clone, Serialize)]
struct VistaPublico {
    serie: String,
    titulo: String,
    bolas: Vec<u8>,
    manual: bool,
    /// Dicho de la última bola.
    dicho: Option<String>,
}

/// Datos editables de una serie.
#[derive(Deserialize)]
struct Textos {
    titulo: String,
    pie: String,
    /// Vacío para conservar el diseño que ya tiene la serie.
    diseno: String,
    nombres: Vec<String>,
}

impl Textos {
    fn aplicar(self, serie: &mut Serie, disenos: &[Diseno]) {
        serie.titulo = self.titulo.trim().into();
        serie.pie = self.pie.trim().into();
        serie.nombres = self.nombres;
        if let Some(d) = disenos.iter().find(|d| d.id == self.diseno) {
            serie.diseno = d.clone();
        }
    }
}

fn tomar<'a>(estado: &'a Estado) -> MutexGuard<'a, Almacen> {
    estado.lock().unwrap_or_else(|e| e.into_inner())
}

fn vista((serie, partida): &(Serie, Partida), catalogo: Vec<Figura>) -> VistaPartida {
    VistaPartida {
        ganadoras: partida.ganadoras(&serie.tablas, &catalogo),
        terminada: partida.terminada(),
        en_espera: partida.figuras.iter().filter(|f| partida.en_espera(f)).cloned().collect(),
        partida: partida.clone(),
        catalogo,
    }
}

fn vista_publico(almacen: &Almacen) -> Option<VistaPublico> {
    almacen.actual().map(|(s, p)| VistaPublico {
        serie: s.id.clone(),
        titulo: s.titulo.clone(),
        bolas: p.bolas.clone(),
        manual: p.manual,
        dicho: p.bolas.last().and_then(|&b| almacen.canto.dicho(b)).map(String::from),
    })
}

/// Avisa a la pantalla del público, si está abierta.
fn publicar(app: &AppHandle, almacen: &Almacen) {
    let _ = app.emit_to(PUBLICO, PUBLICO, vista_publico(almacen));
}

/// Aplica un cambio a la partida, lo guarda y actualiza ambas pantallas.
fn jugar(
    app: &AppHandle,
    estado: &Estado,
    id: &str,
    cambio: impl FnOnce(&Serie, &mut Partida, &[Figura]) -> Resultado<()>,
) -> Resultado<VistaPartida> {
    let mut almacen = tomar(estado);
    let catalogo = almacen.catalogo();
    almacen.jugar(id, |s, p| cambio(s, p, &catalogo))?;
    publicar(app, &almacen);
    Ok(vista(almacen.usar(id)?, catalogo))
}

// ---------- Series ----------

#[tauri::command(async)]
fn listar_series(estado: Estado) -> Resultado<Listado> {
    let (series, danados) = tomar(&estado).listar()?;
    Ok(Listado { series, danados })
}

#[tauri::command(async)]
fn abrir_serie(app: AppHandle, estado: Estado, id: String) -> Resultado<Apertura> {
    let mut almacen = tomar(&estado);
    almacen.usar(&id)?; // puede convertir una figura antigua y ampliar el catálogo
    let catalogo = almacen.catalogo();
    publicar(&app, &almacen);
    let abierta = almacen.usar(&id)?;
    Ok(Apertura { serie: abierta.0.clone(), partida: vista(abierta, catalogo) })
}

fn nueva_serie(estado: Estado, id: String, libre: CasillaLibre, tablas: Vec<bingo::Tabla>, textos: Textos) -> Resultado<String> {
    let mut almacen = tomar(&estado);
    let mut serie = Serie {
        id: id.clone(),
        titulo: String::new(),
        pie: String::new(),
        diseno: Diseno::default(),
        libre,
        nombres: vec![],
        tablas,
    };
    textos.aplicar(&mut serie, &almacen.disenos);
    almacen.crear(serie)?;
    Ok(id)
}

#[tauri::command(async)]
fn crear_serie(estado: Estado, id: String, cantidad: usize, libre: CasillaLibre, textos: Textos) -> Resultado<String> {
    let id = normalizar_id(&id)?;
    nueva_serie(estado, id, libre, bingo::generar_tablas(cantidad, libre)?, textos)
}

#[tauri::command(async)]
fn importar_serie(estado: Estado, id: String, contenido: String, textos: Textos) -> Resultado<String> {
    let id = normalizar_id(&id)?;
    let tablas = importar::leer_bingoware(&contenido)?;
    let libre = if tablas.iter().all(|t| t[12] == bingo::LIBRE) {
        CasillaLibre::Centro
    } else if tablas.iter().any(|t| t.contains(&bingo::LIBRE)) {
        CasillaLibre::Aleatoria
    } else {
        CasillaLibre::Ninguna
    };
    nueva_serie(estado, id, libre, tablas, textos)
}

#[tauri::command(async)]
fn editar_serie(estado: Estado, id: String, textos: Textos) -> Resultado<()> {
    let mut almacen = tomar(&estado);
    let disenos = almacen.disenos.clone();
    almacen.editar(&id, |s| textos.aplicar(s, &disenos))
}

#[tauri::command(async)]
fn eliminar_serie(app: AppHandle, estado: Estado, id: String) -> Resultado<()> {
    let mut almacen = tomar(&estado);
    almacen.eliminar(&id)?;
    publicar(&app, &almacen);
    Ok(())
}

// ---------- Figuras y diseños ----------

#[tauri::command(async)]
fn guardar_figura(estado: Estado, id: String, nombre: String, mascara: u32) -> Resultado<String> {
    tomar(&estado).guardar_figura(id, nombre, mascara)
}

#[tauri::command(async)]
fn eliminar_figura(estado: Estado, id: String) -> Resultado<()> {
    tomar(&estado).eliminar_figura(&id)
}

#[tauri::command(async)]
fn listar_disenos(estado: Estado) -> Vec<Diseno> {
    tomar(&estado).disenos.clone()
}

#[tauri::command(async)]
fn guardar_diseno(estado: Estado, diseno: Diseno) -> Resultado<String> {
    tomar(&estado).guardar_diseno(diseno)
}

#[tauri::command(async)]
fn eliminar_diseno(estado: Estado, id: String) -> Resultado<()> {
    tomar(&estado).eliminar_diseno(&id)
}

// ---------- Canto ----------

#[derive(Serialize)]
struct VistaCanto {
    canto: Canto,
    originales: Vec<String>,
}

#[tauri::command(async)]
fn ver_canto(estado: Estado) -> VistaCanto {
    VistaCanto { canto: tomar(&estado).canto.clone(), originales: canto::originales() }
}

#[tauri::command(async)]
fn guardar_canto(app: AppHandle, estado: Estado, canto: Canto) -> Resultado<()> {
    let mut almacen = tomar(&estado);
    almacen.guardar_canto(canto)?;
    publicar(&app, &almacen);
    Ok(())
}

// ---------- Partida ----------

#[tauri::command(async)]
fn sacar_bola(app: AppHandle, estado: Estado, id: String) -> Resultado<VistaPartida> {
    jugar(&app, &estado, &id, |_, p, _| p.sacar().map(drop))
}

#[tauri::command(async)]
fn registrar_bola(app: AppHandle, estado: Estado, id: String, bola: u8) -> Resultado<VistaPartida> {
    jugar(&app, &estado, &id, |_, p, _| p.registrar(bola))
}

#[tauri::command(async)]
fn deshacer_bola(app: AppHandle, estado: Estado, id: String) -> Resultado<VistaPartida> {
    jugar(&app, &estado, &id, |_, p, _| p.deshacer())
}

#[tauri::command(async)]
fn reiniciar_partida(app: AppHandle, estado: Estado, id: String) -> Resultado<VistaPartida> {
    jugar(&app, &estado, &id, |_, p, _| {
        p.reiniciar();
        Ok(())
    })
}

#[tauri::command(async)]
fn configurar_partida(
    app: AppHandle,
    estado: Estado,
    id: String,
    en_juego: usize,
    figuras: Vec<String>,
    manual: bool,
) -> Resultado<VistaPartida> {
    jugar(&app, &estado, &id, |s, p, catalogo| {
        p.configurar(s.tablas.len(), en_juego, figuras, manual, catalogo)
    })
}

/// Una tabla cantó bingo: termina la figura.
#[tauri::command(async)]
fn cantar_bingo(app: AppHandle, estado: Estado, id: String, figura: String, tabla: usize) -> Resultado<VistaPartida> {
    jugar(&app, &estado, &id, |s, p, catalogo| p.cantar(&s.tablas, catalogo, &figura, tabla))
}

#[tauri::command(async)]
fn anular_bingo(app: AppHandle, estado: Estado, id: String, figura: String) -> Resultado<VistaPartida> {
    jugar(&app, &estado, &id, |_, p, _| p.anular(&figura))
}

/// Sortea el premio de una figura entre las tablas que cantaron a la vez.
#[tauri::command(async)]
fn sortear_premio(app: AppHandle, estado: Estado, id: String, figura: String) -> Resultado<VistaPartida> {
    jugar(&app, &estado, &id, |_, p, _| p.sortear(&figura).map(drop))
}

// ---------- Pantalla del público ----------

#[tauri::command(async)]
fn estado_publico(estado: Estado) -> Option<VistaPublico> {
    vista_publico(&tomar(&estado))
}

/// Abre la pantalla del público. Con un segundo monitor o proyector la pone ahí, a pantalla completa.
#[tauri::command(async)]
fn abrir_publico(app: AppHandle) -> Resultado<()> {
    if let Some(ventana) = app.get_webview_window(PUBLICO) {
        let _ = ventana.unminimize();
        return ventana.set_focus().map_err(|e| e.to_string());
    }
    let principal = app.get_webview_window("main").ok_or("No se encontró la ventana principal.")?;
    let aqui = principal.current_monitor().ok().flatten().map(|m| *m.position());
    let otro = principal
        .available_monitors()
        .unwrap_or_default()
        .into_iter()
        .find(|m| aqui.is_some_and(|p| p != *m.position()));

    let ventana = WebviewWindowBuilder::new(&app, PUBLICO, WebviewUrl::App("publico.html".into()))
        .title("Bingoware Plus, pantalla del público")
        .inner_size(1120.0, 660.0)
        .min_inner_size(640.0, 400.0)
        .build()
        .map_err(|e| format!("No se pudo abrir la pantalla del público: {e}"))?;
    if let Some(monitor) = otro {
        let _ = ventana.set_position(*monitor.position());
        let _ = ventana.set_fullscreen(true);
    }
    Ok(())
}

/// Entra o sale de pantalla completa en la ventana del público.
#[tauri::command(async)]
fn pantalla_completa(app: AppHandle, activar: Option<bool>) -> Resultado<()> {
    let Some(v) = app.get_webview_window(PUBLICO) else { return Ok(()) };
    let activar = activar.unwrap_or(!v.is_fullscreen().unwrap_or(false));
    v.set_fullscreen(activar).map_err(|e| e.to_string())
}

// ---------- Impresión ----------

/// Guarda el PDF en Descargas y lo abre con el visor del sistema. Devuelve la ruta.
#[tauri::command(async)]
fn crear_pdf(app: AppHandle, estado: Estado, id: String, desde: usize, hasta: usize, por_hoja: usize) -> Resultado<String> {
    let serie = tomar(&estado).usar(&id)?.0.clone();
    let datos = pdf::crear(&serie, desde, hasta, por_hoja)?;
    let dir = app.path().download_dir().map_err(|e| format!("No se encontró la carpeta Descargas: {e}"))?;
    let ruta = pdf::guardar(&dir, &format!("Tablas {} a {}", serie.codigo(desde), serie.codigo(hasta)), &datos)?;
    let ruta = ruta.to_string_lossy().into_owned();
    // Si no hay visor, el archivo ya quedó guardado y la interfaz muestra dónde.
    let _ = app.opener().open_path(ruta.clone(), None::<&str>);
    Ok(ruta)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            app.manage(Mutex::new(Almacen::abrir(dir)?));
            Ok(())
        })
        .on_window_event(|ventana, evento| {
            // Al cerrar la ventana de quien dirige, se cierra también la del público.
            if ventana.label() == "main" && matches!(evento, WindowEvent::Destroyed) {
                if let Some(v) = ventana.app_handle().get_webview_window(PUBLICO) {
                    let _ = v.close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            listar_series,
            abrir_serie,
            crear_serie,
            importar_serie,
            editar_serie,
            eliminar_serie,
            guardar_figura,
            eliminar_figura,
            listar_disenos,
            guardar_diseno,
            eliminar_diseno,
            ver_canto,
            guardar_canto,
            sacar_bola,
            registrar_bola,
            deshacer_bola,
            reiniciar_partida,
            configurar_partida,
            cantar_bingo,
            anular_bingo,
            sortear_premio,
            estado_publico,
            abrir_publico,
            pantalla_completa,
            crear_pdf
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar Bingoware Plus");
}
