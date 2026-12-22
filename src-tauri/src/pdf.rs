//! PDF A4 con las tablas para imprimir. Usa Helvetica Bold, incluida en todo lector de PDF.

use crate::bingo::{Serie, LIBRE};
use crate::diseno::{Cuadricula, Simbolo};
use flate2::{write::ZlibEncoder, Compression};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

/// Tamaño de la hoja y su reparto. Con 2 por hoja va apaisada, para que las tablas salgan más grandes.
fn reparto(por_hoja: usize) -> (f32, f32, usize, usize) {
    const CORTO: f32 = 595.28;
    const LARGO: f32 = 841.89;
    match por_hoja {
        1 => (CORTO, LARGO, 1, 1),
        2 => (LARGO, CORTO, 2, 1),
        _ => (CORTO, LARGO, 2, 2),
    }
}

/// Anchos de Helvetica Bold (milésimas) para los caracteres 32 a 126.
#[rustfmt::skip]
const ANCHOS: [u16; 95] = [
    278,333,474,556,556,889,722,238,333,333,389,584,278,333,278,278,
    556,556,556,556,556,556,556,556,556,556,333,333,584,584,584,611,
    975,722,722,722,722,667,611,778,722,278,556,722,611,833,722,778,
    667,778,722,667,611,722,667,944,667,667,611,333,278,333,584,556,
    333,556,611,556,611,556,333,611,611,278,278,556,278,889,611,611,
    611,611,389,556,333,611,556,778,556,556,500,389,280,389,584,
];

fn ancho(texto: &str, cuerpo: f32) -> f32 {
    let base = |c: char| match c {
        'á' | 'à' | 'ä' | 'â' | 'ã' => 'a',
        'é' | 'è' | 'ë' | 'ê' => 'e',
        'í' | 'ì' | 'ï' | 'î' | '¡' => 'i',
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'ñ' | 'ú' | 'ù' | 'ü' | 'û' | '¿' => 'n',
        'Á' | 'À' | 'Ä' | 'Â' | 'Ã' | 'Ñ' | 'Ú' | 'Ü' => 'A',
        'É' | 'È' | 'Ê' => 'E',
        'Í' | 'Î' => 'I',
        'Ó' | 'Ò' | 'Ö' | 'Ô' => 'O',
        c => c,
    };
    let milesimas: u32 = texto
        .chars()
        .map(|c| (base(c) as usize).checked_sub(32).and_then(|i| ANCHOS.get(i)).map_or(600, |&a| a as u32))
        .sum();
    milesimas as f32 * cuerpo / 1000.0
}

#[derive(Clone, Copy)]
enum Alinear {
    Izquierda,
    Centro,
    Derecha,
}

struct Lienzo(Vec<u8>);

impl Lienzo {
    fn orden(&mut self, texto: &str) {
        self.0.extend_from_slice(texto.as_bytes());
        self.0.push(b'\n');
    }

    /// Escribe el texto, reduciendo el cuerpo si no cabe en `maximo`.
    fn texto(&mut self, x: f32, y: f32, cuerpo: f32, maximo: f32, alinear: Alinear, texto: &str) {
        if texto.is_empty() {
            return;
        }
        let cuerpo = cuerpo * (maximo / ancho(texto, cuerpo)).min(1.0);
        let x = match alinear {
            Alinear::Izquierda => x,
            Alinear::Centro => x - ancho(texto, cuerpo) / 2.0,
            Alinear::Derecha => x - ancho(texto, cuerpo),
        };
        self.0.extend_from_slice(format!("BT /F {cuerpo:.2} Tf {x:.2} {y:.2} Td (").as_bytes());
        for c in texto.chars() {
            match c {
                '(' | ')' | '\\' => self.0.extend_from_slice(&[b'\\', c as u8]),
                ' '..='~' | '\u{a0}'..='\u{ff}' => self.0.push(c as u32 as u8),
                '–' => self.0.push(0x96),
                '—' => self.0.push(0x97),
                '“' => self.0.push(0x93),
                '”' => self.0.push(0x94),
                '‘' => self.0.push(0x91),
                '’' => self.0.push(0x92),
                _ => self.0.push(b'?'),
            }
        }
        self.orden(") Tj ET");
    }

    fn simbolo(&mut self, simbolo: Simbolo, cx: f32, cy: f32, r: f32) {
        // Trazos con centro en (0, 0) y radio 1.
        let trazo: &[(&str, &[f32])] = match simbolo {
            Simbolo::Estrella => return self.estrella(cx, cy, r),
            Simbolo::Rombo => &[("m", &[0.0, 1.0]), ("l", &[0.75, 0.0]), ("l", &[0.0, -1.0]), ("l", &[-0.75, 0.0])],
            Simbolo::Corazon => &[
                ("m", &[0.0, -0.9]),
                ("c", &[-1.5, 0.15, -0.95, 1.1, 0.0, 0.45]),
                ("c", &[0.95, 1.1, 1.5, 0.15, 0.0, -0.9]),
            ],
            Simbolo::Circulo => &[
                ("m", &[0.85, 0.0]),
                ("c", &[0.85, 0.47, 0.47, 0.85, 0.0, 0.85]),
                ("c", &[-0.47, 0.85, -0.85, 0.47, -0.85, 0.0]),
                ("c", &[-0.85, -0.47, -0.47, -0.85, 0.0, -0.85]),
                ("c", &[0.47, -0.85, 0.85, -0.47, 0.85, 0.0]),
            ],
        };
        let mut salida = String::new();
        for (op, puntos) in trazo {
            for p in puntos.chunks(2) {
                let _ = write!(salida, "{:.2} {:.2} ", cx + r * p[0], cy + r * p[1]);
            }
            let _ = write!(salida, "{op} ");
        }
        self.orden(&format!("{salida}h f"));
    }

    fn estrella(&mut self, cx: f32, cy: f32, radio: f32) {
        let mut trazo = String::new();
        for i in 0..10 {
            let r = if i % 2 == 0 { radio } else { radio * 0.42 };
            let a = std::f32::consts::PI * (0.5 + i as f32 / 5.0);
            let op = if i == 0 { 'm' } else { 'l' };
            let _ = write!(trazo, "{:.2} {:.2} {op} ", cx + r * a.cos(), cy + r * a.sin());
        }
        self.orden(&format!("{trazo}h f"));
    }
}

/// Convierte `#RRGGBB` en componentes de 0 a 1.
fn rgb(color: &str) -> [f32; 3] {
    let n = u32::from_str_radix(color.trim_start_matches('#'), 16).unwrap_or(0x1F4FB2);
    [16, 8, 0].map(|d| (n >> d & 0xFF) as f32 / 255.0)
}

/// Dibuja una tabla dentro del rectángulo dado (origen abajo a la izquierda).
fn dibujar(l: &mut Lienzo, serie: &Serie, numero: usize, x: f32, y: f32, w: f32, h: f32) {
    let [r, g, b] = rgb(&serie.diseno.color);
    let tinta_clara = 0.299 * r + 0.587 * g + 0.114 * b < 0.6;
    let relleno = format!("{r:.3} {g:.3} {b:.3} rg");
    const NEGRO: &str = "0 0 0 rg";
    let color = |c: &str| {
        let [r, g, b] = rgb(c);
        format!("{r:.3} {g:.3} {b:.3} rg")
    };
    let (fondo, tinta) = (color(&serie.diseno.fondo), color(&serie.diseno.numeros));
    let separada = serie.diseno.cuadricula == Cuadricula::Separada;

    // La rejilla son 5 columnas por 6 filas; el resto del alto es título, código y pie.
    let lado = (w / 5.0).min(h / 7.4);
    let (gw, x0) = (lado * 5.0, x + (w - lado * 5.0) / 2.0);
    let y0 = y + (h - lado * 7.4) / 2.0 + lado * 0.75;
    let arriba = y0 + lado * 6.0;
    let centro = x0 + gw / 2.0;

    l.orden(NEGRO);
    l.texto(centro, arriba + lado * 0.2, lado * 0.42, gw, Alinear::Centro, &serie.titulo);

    if separada {
        // Cada casilla es un recuadro propio, con el color del encabezado en el borde.
        let hueco = lado * 0.05;
        let [cr, cg, cb] = rgb(&serie.diseno.color);
        l.orden(&format!("{cr:.3} {cg:.3} {cb:.3} RG {:.2} w", lado * 0.025));
        for i in 0..30 {
            l.orden(if i < 5 { &relleno } else { &fondo });
            let (cx, cy) = (x0 + lado * (i % 5) as f32, arriba - lado * (i / 5 + 1) as f32);
            let d = lado - 2.0 * hueco;
            l.orden(&format!("{:.2} {:.2} {d:.2} {d:.2} re B", cx + hueco, cy + hueco));
        }
    } else {
        l.orden(&fondo);
        l.orden(&format!("{x0:.2} {y0:.2} {gw:.2} {:.2} re f", lado * 5.0));
        l.orden(&relleno);
        l.orden(&format!("{x0:.2} {:.2} {gw:.2} {lado:.2} re f", arriba - lado));
    }
    l.orden(if tinta_clara { "1 1 1 rg" } else { NEGRO });
    for (c, letra) in ["B", "I", "N", "G", "O"].iter().enumerate() {
        let cx = x0 + lado * (c as f32 + 0.5);
        l.texto(cx, arriba - lado * 0.77, lado * 0.76, lado, Alinear::Centro, letra);
    }

    for (i, &n) in serie.tablas[numero - 1].iter().enumerate() {
        let cx = x0 + lado * ((i % 5) as f32 + 0.5);
        let cy = arriba - lado * ((i / 5) as f32 + 1.5);
        if n == LIBRE {
            l.orden(&relleno);
            l.simbolo(serie.diseno.simbolo, cx, cy + lado * 0.06, lado * 0.3);
            l.orden(&tinta);
            l.texto(cx, cy - lado * 0.42, lado * 0.14, lado, Alinear::Centro, "LIBRE");
        } else {
            l.orden(&tinta);
            l.texto(cx, cy - lado * 0.2, lado * 0.56, lado, Alinear::Centro, &n.to_string());
        }
    }

    if !separada {
        l.orden(&format!("0 0 0 RG {:.2} w", lado * 0.02));
        for i in 0..=5 {
            let d = lado * i as f32;
            l.orden(&format!("{:.2} {y0:.2} m {:.2} {arriba:.2} l S", x0 + d, x0 + d));
            l.orden(&format!("{x0:.2} {:.2} m {:.2} {:.2} l S", y0 + d, x0 + gw, y0 + d));
        }
        l.orden(&format!("{:.2} w {x0:.2} {y0:.2} {gw:.2} {:.2} re S", lado * 0.05, lado * 6.0));
    }

    l.orden(NEGRO);
    let nombre = serie.nombres.get(numero - 1).map_or("", |n| n.as_str());
    l.texto(x0, y0 - lado * 0.32, lado * 0.24, gw * 0.7, Alinear::Izquierda, nombre);
    l.texto(x0 + gw, y0 - lado * 0.32, lado * 0.24, gw * 0.28, Alinear::Derecha, &serie.codigo(numero));
    l.texto(centro, y0 - lado * 0.64, lado * 0.18, gw, Alinear::Centro, &serie.pie);
}

fn pagina(serie: &Serie, numeros: &[usize], por_hoja: usize) -> Vec<u8> {
    const MARGEN: f32 = 28.0;
    let (ancho, alto, cols, filas) = reparto(por_hoja);
    let (cw, ch) = (ancho / cols as f32, alto / filas as f32);
    let mut l = Lienzo(Vec::new());
    for (i, &n) in numeros.iter().enumerate() {
        let x = cw * (i % cols) as f32 + MARGEN;
        let y = alto - ch * (i / cols + 1) as f32 + MARGEN;
        dibujar(&mut l, serie, n, x, y, cw - 2.0 * MARGEN, ch - 2.0 * MARGEN);
    }
    // Guías de corte.
    l.orden("0.7 0.7 0.7 RG 0.5 w [4 4] 0 d");
    if filas == 2 {
        l.orden(&format!("0 {ch:.2} m {ancho} {ch:.2} l S"));
    }
    if cols == 2 {
        l.orden(&format!("{cw:.2} 0 m {cw:.2} {alto} l S"));
    }
    l.0
}

/// Crea el PDF con las tablas de `desde` a `hasta` (desde 1, ambas incluidas).
pub fn crear(serie: &Serie, desde: usize, hasta: usize, por_hoja: usize) -> Result<Vec<u8>, String> {
    if desde == 0 || desde > hasta || hasta > serie.tablas.len() {
        return Err(format!("El rango debe estar entre 1 y {}.", serie.tablas.len()));
    }
    if ![1, 2, 4].contains(&por_hoja) {
        return Err("Elige 1, 2 o 4 tablas por hoja.".into());
    }
    let numeros: Vec<usize> = (desde..=hasta).collect();
    let (ancho, alto, ..) = reparto(por_hoja);
    let hojas: Vec<&[usize]> = numeros.chunks(por_hoja).collect();

    // Objetos: 1 catálogo, 2 páginas, 3 fuente y, por hoja, página (4+2i) y contenido (5+2i).
    let mut pdf = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut posiciones = Vec::new();
    let mut objeto = |pdf: &mut Vec<u8>, cuerpo: &[u8]| {
        posiciones.push(pdf.len());
        pdf.extend_from_slice(format!("{} 0 obj\n", posiciones.len()).as_bytes());
        pdf.extend_from_slice(cuerpo);
        pdf.extend_from_slice(b"\nendobj\n");
    };
    objeto(&mut pdf, b"<< /Type /Catalog /Pages 2 0 R >>");
    let hijos: String = (0..hojas.len()).map(|i| format!("{} 0 R ", 4 + 2 * i)).collect();
    objeto(&mut pdf, format!("<< /Type /Pages /Count {} /Kids [{hijos}] >>", hojas.len()).as_bytes());
    objeto(&mut pdf, b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>");
    for (i, hoja) in hojas.iter().enumerate() {
        objeto(&mut pdf, format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {ancho} {alto}] /Resources << /Font << /F 3 0 R >> >> /Contents {} 0 R >>",
            5 + 2 * i
        ).as_bytes());
        let mut z = ZlibEncoder::new(Vec::new(), Compression::fast());
        let datos = z.write_all(&pagina(serie, hoja, por_hoja)).and_then(|_| z.finish()).map_err(|e| e.to_string())?;
        let mut cuerpo = format!("<< /Length {} /Filter /FlateDecode >>\nstream\n", datos.len()).into_bytes();
        cuerpo.extend(datos);
        cuerpo.extend_from_slice(b"\nendstream");
        objeto(&mut pdf, &cuerpo);
    }
    let inicio = pdf.len();
    let mut cola = format!("xref\n0 {}\n0000000000 65535 f \n", posiciones.len() + 1);
    for p in &posiciones {
        let _ = write!(cola, "{p:010} 00000 n \n");
    }
    let _ = write!(cola, "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{inicio}\n%%EOF\n", posiciones.len() + 1);
    pdf.extend_from_slice(cola.as_bytes());
    Ok(pdf)
}

/// Guarda sin sobrescribir: si el nombre existe, añade un número.
pub fn guardar(dir: &Path, nombre: &str, datos: &[u8]) -> Result<PathBuf, String> {
    for i in 1.. {
        let ruta = dir.join(if i == 1 { format!("{nombre}.pdf") } else { format!("{nombre} {i}.pdf") });
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&ruta) {
            Ok(mut f) => {
                return f.write_all(datos).map(|_| ruta).map_err(|e| format!("No se pudo guardar el PDF: {e}"))
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(format!("No se pudo guardar el PDF en {}: {e}", dir.display())),
        }
    }
    unreachable!()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bingo::{generar_tablas, CasillaLibre};

    fn serie() -> Serie {
        Serie {
            id: "A".into(),
            titulo: "Gran bingo de la Peña (2026)".into(),
            pie: "Válido solo para el día del evento".into(),
            diseno: Default::default(),
            libre: CasillaLibre::Centro,
            nombres: vec!["María Núñez".into()],
            tablas: generar_tablas(20, CasillaLibre::Centro).unwrap(),
        }
    }

    /// COMP-020: 10 tablas a 4 por hoja son 3 páginas. Con BINGOWARE_PDF guarda una muestra.
    #[test]
    fn comp_020_paginas() {
        for (por_hoja, paginas) in [(1, 10), (2, 5), (4, 3)] {
            let pdf = crear(&serie(), 1, 10, por_hoja).unwrap();
            assert!(String::from_utf8_lossy(&pdf).contains(&format!("/Count {paginas} ")));
            if let Ok(dir) = std::env::var("BINGOWARE_PDF") {
                std::fs::write(format!("{dir}/m{por_hoja}.pdf"), pdf).unwrap();
            }
        }
        for (d, h, p) in [(0, 1, 4), (5, 4, 4), (1, 21, 4), (1, 2, 3)] {
            assert!(crear(&serie(), d, h, p).is_err());
        }
    }

    /// COMP-034: cada diseño produce un PDF distinto. Con BINGOWARE_PDF guarda las muestras.
    #[test]
    fn comp_034_disenos_en_pdf() {
        let mut vistos = std::collections::HashSet::new();
        let mut s = serie();
        for (i, d) in crate::diseno::iniciales().into_iter().enumerate() {
            s.diseno = d;
            for simbolo in [Simbolo::Circulo, s.diseno.simbolo] {
                s.diseno.simbolo = simbolo;
                let pdf = crear(&s, 1, 4, 4).unwrap();
                if let Ok(dir) = std::env::var("BINGOWARE_PDF") {
                    std::fs::write(format!("{dir}/d{i}.pdf"), &pdf).unwrap();
                }
                assert!(vistos.insert(pdf));
            }
        }
    }

    /// COMP-021: no sobrescribe.
    #[test]
    fn comp_021_no_sobrescribir() {
        let dir = std::env::temp_dir().join(format!("bingoware-pdf-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let a = guardar(&dir, "tablas", b"1").unwrap();
        let b = guardar(&dir, "tablas", b"2").unwrap();
        assert_ne!(a, b);
        assert_eq!(std::fs::read(a).unwrap(), b"1");
    }
}
