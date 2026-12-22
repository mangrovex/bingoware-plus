//! Lee los archivos `set.X.dat` de Bingoware 1.5: la cantidad de tablas en la primera
//! línea y luego un arreglo serializado de PHP, recorrido por columnas.

use crate::bingo::{tabla_valida, Tabla, LIBRE, MAX_TABLAS};

const CLAVE: &str = "s:6:\"number\";";

pub fn leer_bingoware(texto: &str) -> Result<Vec<Tabla>, String> {
    let malo = || "El archivo no es una serie válida de Bingoware 1.5 (set.X.dat).".to_string();
    let (cabecera, cuerpo) = texto.split_once('\n').ok_or_else(malo)?;
    let cantidad: usize = cabecera.trim().parse().map_err(|_| malo())?;
    if cantidad == 0 || cantidad > MAX_TABLAS {
        return Err(malo());
    }
    let numeros = cuerpo
        .split(CLAVE)
        .skip(1)
        .map(|resto| {
            if resto.starts_with("s:4:\"Free\";") {
                return Ok(LIBRE);
            }
            resto
                .strip_prefix("i:")
                .and_then(|r| r.split(';').next())
                .and_then(|n| n.parse().ok())
                .filter(|&n| n != LIBRE)
                .ok_or_else(malo)
        })
        .collect::<Result<Vec<u8>, _>>()?;
    if numeros.len() != cantidad * 25 {
        return Err(malo());
    }
    let tablas: Vec<Tabla> = numeros
        .chunks(25)
        .map(|por_columnas| std::array::from_fn(|i| por_columnas[(i % 5) * 5 + i / 5]))
        .collect();
    if !tablas.iter().all(tabla_valida) {
        return Err("El archivo tiene números que no corresponden a un bingo de 75.".into());
    }
    Ok(tablas)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn serializar(tablas: &[Tabla]) -> String {
        let mut s = format!("{}\na:{}:{{", tablas.len(), tablas.len());
        for (t, tabla) in tablas.iter().enumerate() {
            s += &format!("i:{t};a:5:{{");
            for c in 0..5 {
                s += &format!("i:{c};a:5:{{");
                for f in 0..5 {
                    let n = match tabla[f * 5 + c] {
                        LIBRE => "s:4:\"Free\"".to_string(),
                        n => format!("i:{n}"),
                    };
                    s += &format!("i:{f};a:2:{{{CLAVE}{n};s:7:\"checked\";b:0;}}");
                }
                s += "}";
            }
            s += "}";
        }
        s + "}\n"
    }

    /// COMP-006: conserva números y orden.
    #[test]
    fn comp_006_importar() {
        let tablas = crate::bingo::generar_tablas(30, crate::bingo::CasillaLibre::Centro).unwrap();
        assert_eq!(leer_bingoware(&serializar(&tablas)).unwrap(), tablas);
    }

    /// COMP-007: rechaza archivos dañados o ajenos.
    #[test]
    fn comp_007_rechazar() {
        let tablas = crate::bingo::generar_tablas(2, crate::bingo::CasillaLibre::Centro).unwrap();
        let bueno = serializar(&tablas);
        assert!(leer_bingoware("").is_err());
        assert!(leer_bingoware("hola\nmundo").is_err());
        assert!(leer_bingoware(&bueno[..bueno.len() / 2]).is_err());
        assert!(leer_bingoware(&bueno.replacen("\"number\";i:", "\"number\";i:9", 1)).is_err());
    }
}
