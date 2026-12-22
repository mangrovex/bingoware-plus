//! Aspecto de las tablas: colores, símbolo de la casilla libre y tipo de cuadrícula.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Simbolo {
    Estrella,
    Corazon,
    Rombo,
    Circulo,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cuadricula {
    /// Casillas unidas por líneas.
    Lineas,
    /// Casillas separadas entre sí.
    Separada,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Diseno {
    pub id: String,
    pub nombre: String,
    /// Encabezado y símbolo de la casilla libre.
    pub color: String,
    pub fondo: String,
    pub numeros: String,
    pub simbolo: Simbolo,
    pub cuadricula: Cuadricula,
}

fn diseno(id: &str, nombre: &str, colores: [&str; 3], simbolo: Simbolo, cuadricula: Cuadricula) -> Diseno {
    let [color, fondo, numeros] = colores.map(String::from);
    Diseno { id: id.into(), nombre: nombre.into(), color, fondo, numeros, simbolo, cuadricula }
}

/// Diseños con los que empieza la biblioteca. Se pueden editar y eliminar.
pub fn iniciales() -> Vec<Diseno> {
    vec![
        Diseno::default(),
        diseno("kermes", "Kermés", ["#c8322b", "#fff6d6", "#5a1512"], Simbolo::Corazon, Cuadricula::Separada),
        diseno("manglar", "Manglar", ["#1b6e4b", "#eaf5ee", "#12372a"], Simbolo::Rombo, Cuadricula::Lineas),
    ]
}

impl Default for Diseno {
    fn default() -> Self {
        diseno("clasico", "Clásico", ["#2463c4", "#ffffff", "#111111"], Simbolo::Estrella, Cuadricula::Lineas)
    }
}

pub fn color_valido(color: &str) -> bool {
    color.len() == 7 && color.starts_with('#') && color[1..].chars().all(|c| c.is_ascii_hexdigit())
}

impl Diseno {
    pub fn validar(&self) -> Result<(), String> {
        if self.nombre.is_empty() {
            return Err("Escribe un nombre para el diseño.".into());
        }
        if ![&self.color, &self.fondo, &self.numeros].iter().all(|c| color_valido(c)) {
            return Err("Hay un color que no es válido.".into());
        }
        Ok(())
    }
}
