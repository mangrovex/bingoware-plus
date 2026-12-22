//! Series y partidas en archivos JSON, con la serie abierta en memoria.

use crate::bingo::{catalogo, Cierre, Figura, FiguraPropia, Partida, Serie};
use crate::canto::Canto;
use crate::diseno::{self, Diseno};
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub struct Almacen {
    dir: PathBuf,
    abierta: Option<(Serie, Partida)>,
    pub figuras: Vec<FiguraPropia>,
    pub disenos: Vec<Diseno>,
    pub canto: Canto,
    /// Bibliotecas que no se pudieron leer y se apartaron.
    danados: Vec<String>,
}

#[derive(Serialize)]
pub struct Resumen {
    pub id: String,
    pub titulo: String,
    pub tablas: usize,
}

/// Deja el código en mayúsculas y solo admite caracteres seguros para nombres de archivo.
pub fn normalizar_id(id: &str) -> Result<String, String> {
    let id = id.trim().to_uppercase();
    if id.is_empty() || id.len() > 12 || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return Err("El código debe tener de 1 a 12 letras sin tilde, números o guiones.".into());
    }
    Ok(id)
}

fn leer<T: DeserializeOwned>(ruta: &Path) -> Result<T, String> {
    let texto = fs::read_to_string(ruta).map_err(|e| format!("No se pudo leer {}: {e}", ruta.display()))?;
    serde_json::from_str(&texto).map_err(|e| format!("El archivo {} está dañado: {e}", ruta.display()))
}

/// Lee una serie. Las anteriores a la 0.3 solo guardaban un color.
fn leer_serie(ruta: &Path) -> Result<Serie, String> {
    let mut dato: serde_json::Value = leer(ruta)?;
    if dato.get("diseno").is_none() {
        let color = dato["color"].as_str().filter(|c| diseno::color_valido(c)).map(str::to_lowercase);
        let mut d = Diseno::default();
        if let Some(color) = color.filter(|c| *c != d.color) {
            d = Diseno { id: format!("color-{}", &color[1..]), nombre: format!("Color {color}"), color, ..d };
        }
        dato["diseno"] = serde_json::to_value(d).map_err(|e| e.to_string())?;
    }
    serde_json::from_value(dato).map_err(|e| format!("El archivo {} está dañado: {e}", ruta.display()))
}

/// Lee una biblioteca. Si está dañada la aparta con otro nombre, para no perderla ni bloquear la aplicación.
fn leer_biblioteca<T: DeserializeOwned>(ruta: &Path, danados: &mut Vec<String>) -> Option<T> {
    if !ruta.exists() {
        return None;
    }
    leer(ruta)
        .map_err(|_| {
            let apartado = ruta.with_extension("danado.json");
            let _ = fs::rename(ruta, &apartado);
            danados.push(apartado.file_name().unwrap_or_default().to_string_lossy().into_owned());
        })
        .ok()
}

fn nuevo_id() -> String {
    format!("u{:016x}", rand::random::<u64>())
}

/// Escribe en un archivo temporal y lo renombra, para no dejar archivos a medias.
fn escribir<T: Serialize>(ruta: &Path, dato: &T) -> Result<(), String> {
    let temporal = ruta.with_extension("tmp");
    let texto = serde_json::to_vec(dato).map_err(|e| e.to_string())?;
    fs::write(&temporal, texto)
        .and_then(|_| fs::rename(&temporal, ruta))
        .map_err(|e| format!("No se pudo guardar {}: {e}", ruta.display()))
}

impl Almacen {
    pub fn abrir(dir: PathBuf) -> Result<Self, String> {
        fs::create_dir_all(&dir).map_err(|e| format!("No se pudo crear {}: {e}", dir.display()))?;
        let mut danados = vec![];
        let figuras = leer_biblioteca(&dir.join("figuras.json"), &mut danados).unwrap_or_default();
        let disenos = leer_biblioteca(&dir.join("disenos.json"), &mut danados).unwrap_or_else(diseno::iniciales);
        let canto = leer_biblioteca::<Canto>(&dir.join("canto.json"), &mut danados)
            .and_then(|c| c.normalizar().ok())
            .unwrap_or_default();
        Ok(Almacen { dir, abierta: None, figuras, disenos, canto, danados })
    }

    pub fn catalogo(&self) -> Vec<Figura> {
        catalogo(&self.figuras)
    }

    /// Serie abierta en este momento, si hay alguna.
    pub fn actual(&self) -> Option<&(Serie, Partida)> {
        self.abierta.as_ref()
    }

    fn ruta(&self, tipo: &str, id: &str) -> PathBuf {
        self.dir.join(format!("{tipo}-{id}.json"))
    }

    /// Devuelve las series legibles y los nombres de los archivos dañados.
    pub fn listar(&self) -> Result<(Vec<Resumen>, Vec<String>), String> {
        let (mut series, mut danados) = (vec![], self.danados.clone());
        for entrada in fs::read_dir(&self.dir).map_err(|e| e.to_string())?.flatten() {
            let nombre = entrada.file_name().to_string_lossy().into_owned();
            if !nombre.starts_with("serie-") || !nombre.ends_with(".json") {
                continue;
            }
            match leer_serie(&entrada.path()) {
                Ok(s) => series.push(Resumen { id: s.id, titulo: s.titulo, tablas: s.tablas.len() }),
                Err(_) => danados.push(nombre),
            }
        }
        series.sort_by(|a, b| a.id.cmp(&b.id));
        Ok((series, danados))
    }

    pub fn crear(&mut self, serie: Serie) -> Result<(), String> {
        let ruta = self.ruta("serie", &serie.id);
        if ruta.exists() {
            return Err(format!("Ya existe una serie con el código {}. Usa otro.", serie.id));
        }
        let partida = Partida::nueva(serie.tablas.len());
        escribir(&self.ruta("partida", &serie.id), &partida)?;
        escribir(&ruta, &serie)?;
        self.abierta = Some((serie, partida));
        Ok(())
    }

    pub fn usar(&mut self, id: &str) -> Result<&(Serie, Partida), String> {
        let id = normalizar_id(id)?;
        if self.abierta.as_ref().is_none_or(|(s, _)| s.id != id) {
            let serie = leer_serie(&self.ruta("serie", &id))?;
            let ruta = self.ruta("partida", &id);
            let mut partida = if ruta.exists() { leer(&ruta)? } else { Partida::nueva(serie.tablas.len()) };
            let antigua = partida.propia != 0 || !partida.sorteos.is_empty();
            self.convertir_figura_antigua(&id, &mut partida)?;
            let turno = partida.bolas.len();
            for s in std::mem::take(&mut partida.sorteos) {
                partida.cierres.push(Cierre { figura: s.figura, turno, tablas: s.participantes, premio: Some(s.premio) });
            }
            if antigua {
                escribir(&ruta, &partida)?;
            }
            self.abierta = Some((serie, partida));
        }
        Ok(self.abierta.as_ref().unwrap())
    }

    /// Aplica un cambio a la partida; solo queda en memoria si se pudo guardar.
    pub fn jugar(
        &mut self,
        id: &str,
        cambio: impl FnOnce(&Serie, &mut Partida) -> Result<(), String>,
    ) -> Result<&(Serie, Partida), String> {
        let (serie, partida) = self.usar(id)?;
        let mut nueva = partida.clone();
        cambio(serie, &mut nueva)?;
        let id = serie.id.clone();
        escribir(&self.ruta("partida", &id), &nueva)?;
        let abierta = self.abierta.as_mut().unwrap();
        abierta.1 = nueva;
        Ok(abierta)
    }

    /// Antes de la 0.3 cada partida guardaba una sola figura propia. Pasa a la biblioteca.
    fn convertir_figura_antigua(&mut self, serie: &str, partida: &mut Partida) -> Result<(), String> {
        if partida.propia == 0 {
            return Ok(());
        }
        let id = format!("propia-{serie}");
        if !self.figuras.iter().any(|f| f.id == id) {
            let nueva = FiguraPropia { id: id.clone(), nombre: format!("Figura propia {serie}"), mascara: partida.propia };
            let mut figuras = self.figuras.clone();
            figuras.push(nueva);
            escribir(&self.dir.join("figuras.json"), &figuras)?;
            self.figuras = figuras;
        }
        for f in partida.figuras.iter_mut().chain(partida.sorteos.iter_mut().map(|s| &mut s.figura)) {
            if f == "propia" {
                f.clone_from(&id);
            }
        }
        partida.propia = 0;
        Ok(())
    }

    /// Recorre las partidas guardadas y devuelve la primera serie que cumple la condición.
    fn serie_con(&self, condicion: impl Fn(&Partida) -> bool) -> Result<Option<String>, String> {
        for s in self.listar()?.0 {
            let ruta = self.ruta("partida", &s.id);
            if ruta.exists() && leer::<Partida>(&ruta).is_ok_and(|p| condicion(&p)) {
                return Ok(Some(s.id));
            }
        }
        Ok(None)
    }

    /// Crea la figura si `id` está vacío; si no, la modifica.
    pub fn guardar_figura(&mut self, id: String, nombre: String, mascara: u32) -> Result<String, String> {
        let nombre = nombre.trim().to_string();
        if nombre.is_empty() {
            return Err("Escribe un nombre para la figura.".into());
        }
        if mascara.count_ones() < 2 || mascara >> 25 != 0 {
            return Err("Marca al menos dos casillas en la figura.".into());
        }
        if self.catalogo().iter().any(|f| f.id != id && f.nombre.to_lowercase() == nombre.to_lowercase()) {
            return Err(format!("Ya existe una figura llamada «{nombre}»."));
        }
        let mut figuras = self.figuras.clone();
        let id = if id.is_empty() {
            let id = nuevo_id();
            figuras.push(FiguraPropia { id: id.clone(), nombre, mascara });
            id
        } else {
            let f = figuras.iter_mut().find(|f| f.id == id).ok_or("Esa figura ya no existe.")?;
            if f.mascara != mascara {
                // Cambiar el dibujo con bolas afuera alteraría ganadoras ya anunciadas.
                if let Some(s) = self.serie_con(|p| !p.bolas.is_empty() && p.figuras.contains(&id))? {
                    return Err(format!("La partida de la serie {s} ya empezó con esta figura. Reiníciala o crea otra figura."));
                }
            }
            f.nombre = nombre;
            f.mascara = mascara;
            id
        };
        escribir(&self.dir.join("figuras.json"), &figuras)?;
        self.figuras = figuras;
        Ok(id)
    }

    pub fn eliminar_figura(&mut self, id: &str) -> Result<(), String> {
        if let Some(s) = self.serie_con(|p| p.figuras.iter().any(|f| f == id))? {
            return Err(format!("La serie {s} usa esta figura. Desmárcala ahí y guarda los ajustes antes de eliminarla."));
        }
        let mut figuras = self.figuras.clone();
        figuras.retain(|f| f.id != id);
        escribir(&self.dir.join("figuras.json"), &figuras)?;
        self.figuras = figuras;
        Ok(())
    }

    /// Crea el diseño si no tiene id; si lo tiene, lo modifica también en las series que lo usan.
    pub fn guardar_diseno(&mut self, mut nuevo: Diseno) -> Result<String, String> {
        nuevo.nombre = nuevo.nombre.trim().into();
        nuevo.validar()?;
        if self.disenos.iter().any(|d| d.id != nuevo.id && d.nombre.to_lowercase() == nuevo.nombre.to_lowercase()) {
            return Err(format!("Ya existe un diseño llamado «{}».", nuevo.nombre));
        }
        let mut disenos = self.disenos.clone();
        if nuevo.id.is_empty() {
            nuevo.id = nuevo_id();
            disenos.push(nuevo.clone());
        } else {
            *disenos.iter_mut().find(|d| d.id == nuevo.id).ok_or("Ese diseño ya no existe.")? = nuevo.clone();
        }
        escribir(&self.dir.join("disenos.json"), &disenos)?;
        self.disenos = disenos;

        for s in self.listar()?.0 {
            let ruta = self.ruta("serie", &s.id);
            let mut serie = leer_serie(&ruta)?;
            if serie.diseno.id == nuevo.id && serie.diseno != nuevo {
                serie.diseno = nuevo.clone();
                escribir(&ruta, &serie)?;
            }
        }
        if let Some((serie, _)) = self.abierta.as_mut().filter(|(s, _)| s.diseno.id == nuevo.id) {
            serie.diseno = nuevo.clone();
        }
        Ok(nuevo.id)
    }

    /// Las series que lo usan conservan su copia.
    pub fn eliminar_diseno(&mut self, id: &str) -> Result<(), String> {
        if self.disenos.len() == 1 {
            return Err("Debe quedar al menos un diseño.".into());
        }
        let mut disenos = self.disenos.clone();
        disenos.retain(|d| d.id != id);
        escribir(&self.dir.join("disenos.json"), &disenos)?;
        self.disenos = disenos;
        Ok(())
    }

    pub fn guardar_canto(&mut self, canto: Canto) -> Result<(), String> {
        let canto = canto.normalizar()?;
        escribir(&self.dir.join("canto.json"), &canto)?;
        self.canto = canto;
        Ok(())
    }

    pub fn editar(&mut self, id: &str, cambio: impl FnOnce(&mut Serie)) -> Result<(), String> {
        let mut serie = self.usar(id)?.0.clone();
        cambio(&mut serie);
        escribir(&self.ruta("serie", &serie.id), &serie)?;
        self.abierta.as_mut().unwrap().0 = serie;
        Ok(())
    }

    pub fn eliminar(&mut self, id: &str) -> Result<(), String> {
        let id = normalizar_id(id)?;
        fs::remove_file(self.ruta("serie", &id)).map_err(|e| format!("No se pudo eliminar la serie: {e}"))?;
        let _ = fs::remove_file(self.ruta("partida", &id));
        self.abierta = None;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingo::{generar_tablas, CasillaLibre};

    fn serie(id: &str) -> Serie {
        Serie {
            id: id.into(),
            titulo: "Kermés".into(),
            pie: String::new(),
            diseno: Diseno::default(),
            libre: CasillaLibre::Centro,
            nombres: vec![],
            tablas: generar_tablas(20, CasillaLibre::Centro).unwrap(),
        }
    }

    fn carpeta(nombre: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bingoware-{nombre}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    /// COMP-004: un código repetido no reemplaza la serie anterior.
    #[test]
    fn comp_004_codigo_repetido() {
        let mut a = Almacen::abrir(carpeta("c4")).unwrap();
        a.crear(serie("A")).unwrap();
        let tablas = a.usar("a").unwrap().0.tablas.clone();
        assert!(a.crear(serie("A")).is_err());
        a.abierta = None;
        assert_eq!(a.usar("A").unwrap().0.tablas, tablas);
        for malo in ["", "../x", "a b", "ñ", "1234567890123"] {
            assert!(normalizar_id(malo).is_err(), "{malo}");
        }
    }

    /// COMP-005 y COMP-019: la partida sobrevive al cierre; reiniciar conserva tablas y figuras.
    #[test]
    fn comp_005_019_persistencia_y_reinicio() {
        let dir = carpeta("c5");
        let mut a = Almacen::abrir(dir.clone()).unwrap();
        a.crear(serie("A")).unwrap();
        a.jugar("A", |s, p| p.configurar(s.tablas.len(), 15, vec!["x".into()], true, &catalogo(&[]))).unwrap();
        let (s, p) = a.jugar("A", |_, p| p.sacar().map(drop)).unwrap().clone();

        let mut b = Almacen::abrir(dir).unwrap();
        let (s2, p2) = b.usar("A").unwrap().clone();
        assert_eq!((&s.tablas, &p), (&s2.tablas, &p2));

        let (s3, p3) = b.jugar("A", |_, p| { p.reiniciar(); Ok(()) }).unwrap();
        assert!(p3.bolas.is_empty() && p3.ganadoras(&s3.tablas, &catalogo(&[])).is_empty());
        assert_eq!((&s3.tablas, &p3.figuras, p3.en_juego), (&s.tablas, &p.figuras, 15));
    }

    /// COMP-027: varias figuras propias, con nombre único, que se conservan al reabrir.
    #[test]
    fn comp_027_biblioteca_de_figuras() {
        let dir = carpeta("c27");
        let mut a = Almacen::abrir(dir.clone()).unwrap();
        let una = a.guardar_figura("".into(), " Copa ".into(), 0b111).unwrap();
        let otra = a.guardar_figura("".into(), "Casa".into(), 0b11000).unwrap();
        assert_ne!(una, otra);
        for (nombre, m) in [("copa", 0b11), ("Línea", 0b11), ("", 0b11), ("Punto", 1), ("Fuera", 1 << 25 | 1)] {
            assert!(a.guardar_figura("".into(), nombre.into(), m).is_err(), "{nombre}");
        }
        a.guardar_figura(una.clone(), "Copa".into(), 0b1111).unwrap();
        let b = Almacen::abrir(dir).unwrap();
        assert_eq!(b.figuras.iter().map(|f| (f.nombre.as_str(), f.mascara)).collect::<Vec<_>>(), [("Copa", 0b1111), ("Casa", 0b11000)]);
    }

    /// COMP-028: no se puede cambiar el dibujo con la partida empezada ni eliminar una figura en uso.
    #[test]
    fn comp_028_figura_en_uso() {
        let mut a = Almacen::abrir(carpeta("c28")).unwrap();
        a.crear(serie("A")).unwrap();
        let id = a.guardar_figura("".into(), "Copa".into(), 0b111).unwrap();
        let cat = a.catalogo();
        a.jugar("A", |_, p| p.configurar(20, 20, vec![id.clone()], false, &cat)).unwrap();
        a.guardar_figura(id.clone(), "Copa".into(), 0b1111).unwrap(); // sin bolas todavía
        a.jugar("A", |_, p| p.sacar().map(drop)).unwrap();
        assert!(a.guardar_figura(id.clone(), "Copa".into(), 0b111).is_err());
        a.guardar_figura(id.clone(), "Trofeo".into(), 0b1111).unwrap(); // el nombre sí
        assert!(a.eliminar_figura(&id).is_err());
        a.jugar("A", |_, p| p.configurar(20, 20, vec!["linea".into()], false, &cat)).unwrap();
        a.eliminar_figura(&id).unwrap();
        assert!(a.figuras.is_empty());
    }

    /// COMP-030 y COMP-031: varios diseños; editar uno actualiza sus series y eliminarlo no las afecta.
    #[test]
    fn comp_030_031_disenos() {
        let dir = carpeta("c30");
        let mut a = Almacen::abrir(dir.clone()).unwrap();
        let nuevo = Diseno { id: "".into(), nombre: "Navidad".into(), color: "#aa0000".into(), ..Diseno::default() };
        let id = a.guardar_diseno(nuevo.clone()).unwrap();
        assert!(a.guardar_diseno(nuevo.clone()).is_err()); // nombre repetido
        assert!(a.guardar_diseno(Diseno { nombre: "X".into(), color: "rojo".into(), ..nuevo.clone() }).is_err());
        let con_id = Diseno { id: id.clone(), ..nuevo };
        a.crear(Serie { diseno: con_id.clone(), ..serie("A") }).unwrap();
        a.crear(serie("B")).unwrap();
        a.guardar_diseno(Diseno { color: "#00aa00".into(), ..con_id }).unwrap();
        a.eliminar_diseno(&id).unwrap();
        let mut b = Almacen::abrir(dir).unwrap();
        assert_eq!(b.usar("A").unwrap().0.diseno.color, "#00aa00");
        assert_eq!(b.usar("B").unwrap().0.diseno, Diseno::default());
        assert!(!b.disenos.iter().any(|d| d.id == id));
    }

    /// COMP-061: los dichos editados y la voz elegida se conservan.
    #[test]
    fn comp_061_guardar_canto() {
        let dir = carpeta("c61");
        let mut a = Almacen::abrir(dir.clone()).unwrap();
        let mut c = a.canto.clone();
        c.dichos[10] = "  las piernas de mi suegra ".into();
        c.dichos[0] = String::new();
        c.velocidad = 9.0;
        a.guardar_canto(c.clone()).unwrap();
        c.dichos.pop();
        assert!(a.guardar_canto(c).is_err());
        let b = Almacen::abrir(dir).unwrap();
        assert_eq!((b.canto.dicho(11), b.canto.dicho(1), b.canto.velocidad), (Some("las piernas de mi suegra"), None, 2.0));
    }

    /// COMP-032: abre series y partidas de versiones anteriores, con su color y su figura propia.
    #[test]
    fn comp_032_datos_anteriores() {
        let dir = carpeta("c32");
        let mut a = Almacen::abrir(dir.clone()).unwrap();
        let tablas = serde_json::to_string(&serie("A").tablas).unwrap();
        fs::write(dir.join("serie-A.json"), format!(r##"{{"id":"A","titulo":"T","pie":"","color":"#C8322B","libre":"centro","nombres":[],"tablas":{tablas}}}"##)).unwrap();
        fs::write(dir.join("partida-A.json"), r#"{"bolas":[5],"enJuego":20,"figuras":["linea","propia"],"propia":3,"manual":false,"sorteos":[{"figura":"propia","participantes":[2,7],"premio":7}]}"#).unwrap();
        let (s, p) = a.usar("A").unwrap().clone();
        assert_eq!(s.diseno.color, "#c8322b");
        assert_eq!(p.cierres, [Cierre { figura: "propia-A".into(), turno: 1, tablas: vec![2, 7], premio: Some(7) }]);
        assert_eq!((p.figuras, p.bolas), (vec!["linea".to_string(), "propia-A".into()], vec![5]));
        assert_eq!(Almacen::abrir(dir).unwrap().figuras, [FiguraPropia { id: "propia-A".into(), nombre: "Figura propia A".into(), mascara: 3 }]);
    }

    /// COMP-033: una biblioteca dañada se aparta sin bloquear la aplicación.
    #[test]
    fn comp_033_biblioteca_danada() {
        let dir = carpeta("c33");
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("figuras.json"), "{mal").unwrap();
        let a = Almacen::abrir(dir.clone()).unwrap();
        assert_eq!(a.listar().unwrap().1, ["figuras.danado.json"]);
        assert_eq!(fs::read_to_string(dir.join("figuras.danado.json")).unwrap(), "{mal");
    }
}
