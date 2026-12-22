//! Reglas del bingo de 75: tablas, figuras, partida y verificación.
//! No depende de Tauri ni del disco, para poder probarlo por separado.

use rand::seq::{index, IndexedRandom};
use rand::Rng;
use crate::diseno::Diseno;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

pub const MAX_BOLA: u8 = 75;
pub const MAX_TABLAS: usize = 5000;
pub const LIBRE: u8 = 0;

/// 25 casillas por filas: la casilla (fila, columna) está en `fila * 5 + columna`.
pub type Tabla = [u8; 25];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CasillaLibre {
    Centro,
    Aleatoria,
    Ninguna,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Serie {
    pub id: String,
    pub titulo: String,
    pub pie: String,
    /// Copia del diseño elegido. Las series anteriores a la 0.3 no la traen (ver `Almacen`).
    #[serde(default)]
    pub diseno: Diseno,
    pub libre: CasillaLibre,
    pub nombres: Vec<String>,
    pub tablas: Vec<Tabla>,
}

impl Serie {
    pub fn codigo(&self, numero: usize) -> String {
        format!("{}{:04}", self.id, numero)
    }
}

fn generar_tabla(libre: CasillaLibre, rng: &mut impl Rng) -> Tabla {
    let mut tabla = [LIBRE; 25];
    for columna in 0..5 {
        for (fila, i) in index::sample(rng, 15, 5).into_iter().enumerate() {
            tabla[fila * 5 + columna] = (columna * 15 + i + 1) as u8;
        }
    }
    match libre {
        CasillaLibre::Centro => tabla[12] = LIBRE,
        CasillaLibre::Aleatoria => tabla[rng.random_range(0..25)] = LIBRE,
        CasillaLibre::Ninguna => {}
    }
    tabla
}

pub fn generar_tablas(cantidad: usize, libre: CasillaLibre) -> Result<Vec<Tabla>, String> {
    if cantidad == 0 || cantidad > MAX_TABLAS {
        return Err(format!("La cantidad debe estar entre 1 y {MAX_TABLAS}."));
    }
    let mut rng = rand::rng();
    let mut vistas = HashSet::with_capacity(cantidad);
    let mut tablas = Vec::with_capacity(cantidad);
    while tablas.len() < cantidad {
        let tabla = generar_tabla(libre, &mut rng);
        if vistas.insert(tabla) {
            tablas.push(tabla);
        }
    }
    Ok(tablas)
}

/// Comprueba una tabla que viene de fuera (importación).
pub fn tabla_valida(tabla: &Tabla) -> bool {
    let mut vistos = HashSet::new();
    let libres = tabla.iter().filter(|&&n| n == LIBRE).count();
    libres <= 1
        && tabla.iter().enumerate().all(|(i, &n)| {
            n == LIBRE || (n <= MAX_BOLA && (n as usize - 1) / 15 == i % 5 && vistos.insert(n))
        })
}

// ---------- Figuras ----------

/// Una figura se gana al completar cualquiera de sus máscaras.
/// El bit `i` de la máscara corresponde a la casilla `i` de la tabla.
#[derive(Clone, Debug, Serialize)]
pub struct Figura {
    pub id: String,
    pub nombre: String,
    pub mascaras: Vec<u32>,
    pub propia: bool,
}

/// Figura creada por el usuario; sirve para todas las series.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FiguraPropia {
    pub id: String,
    pub nombre: String,
    pub mascara: u32,
}

const ESQUINAS: &str = "esquinas";
const LINEA: &str = "linea";

fn mascara(dibujo: &str) -> u32 {
    dibujo
        .chars()
        .filter(|c| !c.is_whitespace())
        .enumerate()
        .fold(0, |m, (i, c)| if c == '#' { m | 1 << i } else { m })
}

/// Figuras incluidas y, después, las creadas por el usuario.
pub fn catalogo(propias: &[FiguraPropia]) -> Vec<Figura> {
    // Solo filas y columnas: la diagonal no cuenta como línea.
    let mut lineas = Vec::new();
    for a in 0..5 {
        lineas.push((0..5).fold(0, |m, b| m | 1 << (a * 5 + b)));
        lineas.push((0..5).fold(0, |m, b| m | 1 << (b * 5 + a)));
    }

    let fija = |id: &str, nombre: &str, mascaras| Figura { id: id.into(), nombre: nombre.into(), mascaras, propia: false };
    let una = |id, nombre, dibujo: &str| fija(id, nombre, vec![mascara(dibujo)]);
    let mut lista = vec![
        una(ESQUINAS, "Cuatro esquinas", "#...# ..... ..... ..... #...#"),
        fija(LINEA, "Línea", lineas),
        una("cruz", "Cruz", "..#.. .###. ..#.. ..#.. ..#.."),
        una("mas", "Signo más", "..#.. ..#.. ##### ..#.. ..#.."),
        una("t", "Letra T", "##### ..#.. ..#.. ..#.. ..#.."),
        una("x", "Letra X", "#...# .#.#. ..#.. .#.#. #...#"),
        una("z", "Letra Z", "##### ...#. ..#.. .#... #####"),
        una("n", "Letra N", "#...# ##..# #.#.# #..## #...#"),
        una("caja", "Caja central", "..... .###. .###. .###. ....."),
        una("marco", "Marco", "##### #...# #...# #...# #####"),
        una("llena", "Tabla llena", "##### ##### ##### ##### #####"),
    ];
    lista.extend(propias.iter().map(|f| Figura {
        id: f.id.clone(),
        nombre: f.nombre.clone(),
        mascaras: vec![f.mascara],
        propia: true,
    }));
    lista
}

// ---------- Partida ----------

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Partida {
    /// Bolas en el orden en que salieron.
    pub bolas: Vec<u8>,
    pub en_juego: usize,
    pub figuras: Vec<String>,
    /// Única figura propia de las versiones anteriores a la 0.3; se convierte al abrir la partida.
    #[serde(default, skip_serializing)]
    pub propia: u32,
    pub manual: bool,
    /// Figuras que ya terminaron.
    #[serde(default)]
    pub cierres: Vec<Cierre>,
    /// Sorteos de las versiones 0.2 y 0.3; se convierten en cierres al abrir la partida.
    #[serde(default, skip_serializing)]
    pub sorteos: Vec<SorteoAntiguo>,
}

/// Una figura termina cuando alguien canta bingo y quien dirige registra su tabla.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Cierre {
    pub figura: String,
    /// Cuántas bolas habían salido al cantar.
    pub turno: usize,
    /// Tablas que cantaron, en el orden en que se registraron.
    pub tablas: Vec<usize>,
    /// Tabla que se lleva el premio; las demás reciben el premio consuelo. `None` mientras falte sortear.
    pub premio: Option<usize>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SorteoAntiguo {
    pub figura: String,
    pub participantes: Vec<usize>,
    pub premio: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Ganadora {
    /// Número de tabla, desde 1.
    pub tabla: usize,
    pub figura: String,
    /// Posición de la bola que completó la figura, desde 1.
    pub turno: usize,
}

impl Partida {
    pub fn nueva(tablas: usize) -> Self {
        Partida {
            bolas: vec![],
            en_juego: tablas,
            figuras: vec!["linea".into(), "llena".into()],
            propia: 0,
            manual: false,
            cierres: vec![],
            sorteos: vec![],
        }
    }

    pub fn configurar(
        &mut self,
        total: usize,
        en_juego: usize,
        activas: Vec<String>,
        manual: bool,
        catalogo: &[Figura],
    ) -> Result<(), String> {
        if en_juego == 0 || en_juego > total {
            return Err(format!("Las tablas en juego deben estar entre 1 y {total}."));
        }
        if activas.is_empty() {
            return Err("Elige al menos una figura ganadora.".into());
        }
        if let Some(mala) = activas.iter().find(|a| !catalogo.iter().any(|f| f.id == a.as_str())) {
            return Err(format!("La figura «{mala}» no existe."));
        }
        self.en_juego = en_juego;
        self.figuras = activas;
        self.manual = manual;
        Ok(())
    }

    fn cierre(&self, figura: &str) -> Option<&Cierre> {
        self.cierres.iter().find(|c| c.figura == figura)
    }

    /// Si se juegan cuatro esquinas y línea, primero van las cuatro esquinas: la línea espera a que terminen.
    pub fn en_espera(&self, figura: &str) -> bool {
        figura == LINEA
            && self.cierre(LINEA).is_none()
            && self.figuras.iter().any(|f| f == ESQUINAS)
            && self.cierre(ESQUINAS).is_none()
    }

    /// El juego termina cuando todas las figuras activas tienen ganadora.
    pub fn terminada(&self) -> bool {
        self.figuras.iter().all(|f| self.cierre(f).is_some())
    }

    fn comprobar_en_curso(&self) -> Result<(), String> {
        if self.terminada() {
            return Err("El juego terminó: todas las figuras tienen ganadora.".into());
        }
        Ok(())
    }

    pub fn sacar(&mut self) -> Result<u8, String> {
        self.comprobar_en_curso()?;
        let quedan: Vec<u8> = (1..=MAX_BOLA).filter(|n| !self.bolas.contains(n)).collect();
        let bola = *quedan.choose(&mut rand::rng()).ok_or("Ya salieron las 75 bolas.")?;
        self.bolas.push(bola);
        Ok(bola)
    }

    pub fn registrar(&mut self, bola: u8) -> Result<(), String> {
        if bola == 0 || bola > MAX_BOLA {
            return Err(format!("Escribe un número entre 1 y {MAX_BOLA}."));
        }
        if self.bolas.contains(&bola) {
            return Err(format!("La bola {bola} ya salió."));
        }
        self.comprobar_en_curso()?;
        self.bolas.push(bola);
        Ok(())
    }

    pub fn reiniciar(&mut self) {
        self.bolas.clear();
        self.cierres.clear();
    }

    /// Quita la última bola y los cierres que se registraron con ella.
    pub fn deshacer(&mut self) -> Result<(), String> {
        self.bolas.pop().ok_or("Todavía no sale ninguna bola.")?;
        let turno = self.bolas.len();
        self.cierres.retain(|c| c.turno <= turno);
        Ok(())
    }

    /// Registra que una tabla cantó bingo. La primera termina la figura; mientras no salga otra bola
    /// se pueden sumar las demás que cantaron a la vez, y entonces el premio se sortea.
    pub fn cantar(&mut self, tablas: &[Tabla], catalogo: &[Figura], figura: &str, tabla: usize) -> Result<(), String> {
        let nombre = catalogo.iter().find(|f| f.id == figura).map_or(figura, |f| f.nombre.as_str());
        let turno = self.bolas.len();
        if let Some(c) = self.cierre(figura) {
            if c.turno != turno {
                return Err(format!("{nombre} ya terminó."));
            }
            if c.tablas.contains(&tabla) {
                return Err("Esa tabla ya está registrada.".into());
            }
            if c.tablas.len() > 1 && c.premio.is_some() {
                return Err(format!("El premio de {nombre} ya se sorteó."));
            }
        }
        if self.en_espera(figura) {
            return Err("Primero se juegan las cuatro esquinas. La línea empieza cuando terminen.".into());
        }
        if !self.ganadoras(tablas, catalogo).iter().any(|g| g.tabla == tabla && g.figura == figura) {
            return Err(format!("Esa tabla no ha completado {nombre}."));
        }
        match self.cierres.iter_mut().find(|c| c.figura == figura) {
            Some(c) => {
                c.tablas.push(tabla);
                c.premio = None;
            }
            None => self.cierres.push(Cierre { figura: figura.into(), turno, tablas: vec![tabla], premio: Some(tabla) }),
        }
        Ok(())
    }

    /// Corrige un registro por error: la figura vuelve a estar en juego.
    pub fn anular(&mut self, figura: &str) -> Result<(), String> {
        let c = self.cierre(figura).ok_or("Esa figura no ha terminado.")?;
        if c.turno != self.bolas.len() {
            return Err("Ya salió otra bola. Deshazla primero para corregir.".into());
        }
        if c.tablas.len() > 1 && c.premio.is_some() {
            return Err("El premio ya se sorteó.".into());
        }
        if figura == ESQUINAS && self.cierre(LINEA).is_some_and(|l| l.turno == c.turno) {
            return Err("Corrige primero la línea, que se jugó después.".into());
        }
        self.cierres.retain(|c| c.figura != figura);
        Ok(())
    }

    /// Sortea el premio entre las tablas que cantaron a la vez.
    pub fn sortear(&mut self, figura: &str) -> Result<usize, String> {
        let c = self.cierres.iter_mut().find(|c| c.figura == figura).ok_or("Esa figura no ha terminado.")?;
        if c.premio.is_some() {
            return Err("El premio ya tiene ganadora.".into());
        }
        let premio = *c.tablas.choose(&mut rand::rng()).ok_or("No hay tablas para sortear.")?;
        c.premio = Some(premio);
        Ok(premio)
    }

    /// Tablas que han completado cada figura activa, hayan cantado o no. Se calcula a partir de las bolas
    /// (ver D1 en design.md). En una figura terminada no cuentan las que la completan después,
    /// y una figura en espera todavía no tiene ganadoras.
    pub fn ganadoras(&self, tablas: &[Tabla], catalogo: &[Figura]) -> Vec<Ganadora> {
        const FALTA: usize = usize::MAX;
        if self.bolas.is_empty() {
            return vec![];
        }
        let mut turno_de = [FALTA; MAX_BOLA as usize + 1];
        turno_de[LIBRE as usize] = 0;
        for (i, &bola) in self.bolas.iter().enumerate() {
            turno_de[bola as usize] = i + 1;
        }
        let activas: Vec<&Figura> = catalogo
            .iter()
            .filter(|f| self.figuras.contains(&f.id) && !self.en_espera(&f.id))
            .collect();

        let mut ganadoras = Vec::new();
        for (i, tabla) in tablas.iter().take(self.en_juego).enumerate() {
            for figura in &activas {
                let turno = figura
                    .mascaras
                    .iter()
                    .map(|m| {
                        (0..25)
                            .filter(|c| m >> c & 1 == 1)
                            .map(|c| turno_de[tabla[c] as usize])
                            .max()
                            .unwrap_or(FALTA)
                    })
                    .min()
                    .unwrap_or(FALTA);
                let limite = self.cierre(&figura.id).map_or(FALTA - 1, |c| c.turno);
                if turno <= limite {
                    ganadoras.push(Ganadora { tabla: i + 1, figura: figura.id.clone(), turno: turno.max(1) });
                }
            }
        }
        ganadoras.sort_by_key(|g| (g.turno, g.tabla));
        ganadoras
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fijas() -> Vec<Figura> {
        catalogo(&[])
    }

    fn tabla_fija() -> Tabla {
        // Columnas consecutivas: B 1-5, I 16-20, N 31-35, G 46-50, O 61-65, libre al centro.
        let mut t = [0; 25];
        for f in 0..5 {
            for c in 0..5 {
                t[f * 5 + c] = (c * 15 + f + 1) as u8;
            }
        }
        t[12] = LIBRE;
        t
    }

    fn partida(figuras: &[&str], bolas: &[u8]) -> Partida {
        let mut p = Partida::nueva(1);
        p.figuras = figuras.iter().map(|s| s.to_string()).collect();
        bolas.iter().for_each(|&b| p.registrar(b).unwrap());
        p
    }

    /// COMP-001 y COMP-002: rangos por columna, sin números ni tablas repetidas.
    #[test]
    fn comp_001_002_serie_valida_y_unica() {
        for libre in [CasillaLibre::Centro, CasillaLibre::Aleatoria, CasillaLibre::Ninguna] {
            let tablas = generar_tablas(5000, libre).unwrap();
            assert!(tablas.iter().all(tabla_valida));
            assert_eq!(tablas.iter().collect::<HashSet<_>>().len(), 5000);
        }
        assert!(generar_tablas(0, CasillaLibre::Centro).is_err());
        assert!(generar_tablas(5001, CasillaLibre::Centro).is_err());
    }

    /// COMP-003: posición de la casilla libre.
    #[test]
    fn comp_003_casilla_libre() {
        let libres = |l| -> Vec<Vec<usize>> {
            generar_tablas(2000, l)
                .unwrap()
                .iter()
                .map(|t| (0..25).filter(|&i| t[i] == LIBRE).collect())
                .collect()
        };
        assert!(libres(CasillaLibre::Centro).iter().all(|v| v == &[12]));
        assert!(libres(CasillaLibre::Ninguna).iter().all(|v| v.is_empty()));
        let azar = libres(CasillaLibre::Aleatoria);
        assert!(azar.iter().all(|v| v.len() == 1));
        assert_eq!(azar.iter().map(|v| v[0]).collect::<HashSet<_>>().len(), 25);
    }

    /// COMP-010: las 75 bolas, una vez cada una.
    #[test]
    fn comp_010_sin_repeticion() {
        let mut p = Partida::nueva(1);
        for _ in 0..75 {
            p.sacar().unwrap();
        }
        assert_eq!(p.bolas.iter().collect::<HashSet<_>>().len(), 75);
        assert!(p.sacar().is_err());
        assert_eq!(p.bolas.len(), 75);
    }

    /// COMP-011: registro manual inválido o repetido.
    #[test]
    fn comp_011_registro_manual() {
        let mut p = partida(&["linea"], &[7]);
        for mala in [0, 76, 7] {
            assert!(p.registrar(mala).is_err());
        }
        assert_eq!(p.bolas, [7]);
    }

    /// COMP-012: chi cuadrado sobre la primera bola (74 grados de libertad; 140 ≈ p < 0,00001).
    #[test]
    fn comp_012_sorteo_uniforme() {
        let mut veces = [0f64; 76];
        for _ in 0..75_000 {
            veces[Partida::nueva(1).sacar().unwrap() as usize] += 1.0;
        }
        let chi: f64 = veces[1..].iter().map(|v| (v - 1000.0).powi(2) / 1000.0).sum();
        assert!(chi < 140.0, "chi² = {chi}");
    }

    /// COMP-014: fila o columna, con la bola que completó la línea.
    #[test]
    fn comp_014_linea() {
        let t = [tabla_fija()];
        let casos: [&[u8]; 3] = [
            &[1, 16, 31, 46, 61],     // fila 1
            &[1, 2, 3, 4, 5],         // columna B
            &[31, 32, 34, 35],        // columna N, con la casilla libre
        ];
        for diagonal in [[1, 17, 49, 65], [61, 47, 19, 5]] {
            assert!(partida(&["linea"], &diagonal).ganadoras(&t, &fijas()).is_empty());
        }
        for bolas in casos {
            let antes = partida(&["linea"], &bolas[..bolas.len() - 1]);
            assert!(antes.ganadoras(&t, &fijas()).is_empty());
            let mut p = partida(&["linea"], bolas);
            p.registrar(75).unwrap(); // una bola posterior no cambia el turno ganador
            assert_eq!(p.ganadoras(&t, &fijas()), [Ganadora { tabla: 1, figura: "linea".into(), turno: bolas.len() }]);
        }
    }

    /// COMP-015 y COMP-026: cada figura gana solo al completar sus casillas; faltando cualquiera, no gana.
    #[test]
    fn comp_015_026_figuras_fijas_y_propias() {
        let t = tabla_fija();
        let propias = [
            FiguraPropia { id: "p1".into(), nombre: "Una".into(), mascara: 0b11 << 23 },
            FiguraPropia { id: "p2".into(), nombre: "Otra".into(), mascara: 0b10101 },
        ];
        let todas = catalogo(&propias);
        assert_eq!(todas.iter().filter(|f| f.propia).count(), 2);
        for f in todas.iter().filter(|f| f.id != "linea") {
            let casillas: Vec<u8> =
                (0..25).filter(|c| f.mascaras[0] >> c & 1 == 1).map(|c| t[c]).filter(|&n| n != LIBRE).collect();
            let p = partida(&[&f.id], &casillas);
            assert_eq!(p.ganadoras(&[t], &todas).len(), 1, "{}", f.id);
            for quitar in 0..casillas.len() {
                let mut q = p.clone();
                q.bolas.remove(quitar);
                assert!(q.ganadoras(&[t], &todas).is_empty(), "{} sin {}", f.id, casillas[quitar]);
            }
        }
    }

    /// COMP-016: solo cuentan las tablas en juego.
    #[test]
    fn comp_016_en_juego() {
        let t = [tabla_fija(); 3];
        let mut p = partida(&["linea"], &[1, 2, 3, 4, 5]);
        p.configurar(3, 2, vec!["linea".into()], false, &fijas()).unwrap();
        assert_eq!(p.ganadoras(&t, &fijas()).iter().map(|g| g.tabla).collect::<Vec<_>>(), [1, 2]);
        assert!(p.configurar(3, 4, vec!["linea".into()], false, &fijas()).is_err());
        assert!(p.configurar(3, 1, vec![], false, &fijas()).is_err());
        assert!(p.configurar(3, 1, vec!["no-existe".into()], false, &fijas()).is_err());
    }

    /// Tres tablas iguales y una que gana después, con las bolas dadas.
    fn empate(bolas: &[u8]) -> (Vec<Tabla>, Partida) {
        let mut tarde = tabla_fija();
        tarde[0] = 6;
        let tablas = vec![tabla_fija(), tabla_fija(), tabla_fija(), tarde];
        let mut p = partida(&["linea"], bolas);
        p.en_juego = 4;
        (tablas, p)
    }

    fn canta(p: &mut Partida, t: &[Tabla], figura: &str, tabla: usize) -> Result<(), String> {
        p.cantar(t, &fijas(), figura, tabla)
    }

    /// COMP-022: el premio va a una de las que cantaron, todas con igual probabilidad, y se sortea una vez.
    #[test]
    fn comp_022_sorteo_del_premio() {
        let mut veces = [0f64; 5];
        for _ in 0..6000 {
            let (t, mut p) = empate(&[1, 2, 3, 4, 5]);
            for tabla in [3, 1, 2] {
                canta(&mut p, &t, "linea", tabla).unwrap();
            }
            assert_eq!(p.cierres[0].premio, None);
            let premio = p.sortear("linea").unwrap();
            assert_eq!(p.cierres[0].premio, Some(premio));
            assert!(p.sortear("linea").is_err());
            assert!(p.anular("linea").is_err());
            veces[premio] += 1.0;
        }
        assert_eq!(veces[4], 0.0);
        let chi: f64 = veces[1..4].iter().map(|v| (v - 2000.0).powi(2) / 2000.0).sum();
        assert!(chi < 23.0, "chi² = {chi}"); // 2 grados de libertad, p ≈ 0,00001
    }

    /// COMP-023: si canta una sola, se lleva el premio sin sorteo aunque otras también la completaran.
    #[test]
    fn comp_023_canta_una() {
        let (t, mut p) = empate(&[1, 2, 3, 4, 5]);
        canta(&mut p, &t, "linea", 2).unwrap();
        assert_eq!(p.cierres[0].premio, Some(2));
        assert!(p.sortear("linea").is_err());
    }

    /// COMP-024: si nadie canta, la figura sigue en juego y puede ganarla quien la complete después.
    #[test]
    fn comp_024_nadie_canta() {
        let (t, mut p) = empate(&[1, 2, 3, 4, 5]);
        assert_eq!(p.ganadoras(&t, &fijas()).len(), 3);
        assert!(!p.terminada());
        assert!(canta(&mut p, &t, "linea", 4).is_err()); // todavía no la completa
        p.registrar(6).unwrap();
        canta(&mut p, &t, "linea", 4).unwrap();
        assert_eq!((p.cierres[0].premio, p.cierres[0].turno), (Some(4), 6));
    }

    /// COMP-025: deshacer la bola anula lo cantado con ella; deshacer una posterior no.
    #[test]
    fn comp_025_deshacer_cierre() {
        let (t, mut p) = empate(&[1, 2, 3, 4, 5]);
        p.figuras.push("llena".into());
        canta(&mut p, &t, "linea", 1).unwrap();
        p.registrar(70).unwrap();
        p.deshacer().unwrap();
        assert_eq!(p.cierres.len(), 1);
        p.deshacer().unwrap();
        assert!(p.cierres.is_empty());
    }

    /// COMP-050: terminada una figura, siguen las demás; al terminar todas no salen más bolas.
    #[test]
    fn comp_050_siguiente_figura() {
        let (t, mut p) = empate(&[1, 2, 3, 4, 5]);
        p.figuras = vec!["linea".into(), "x".into()];
        canta(&mut p, &t, "linea", 1).unwrap();
        assert!(!p.terminada());
        for b in [61, 65, 17, 19, 47, 49] {
            p.registrar(b).unwrap();
        }
        // La tabla 4 completa la línea después de terminada: ya no cuenta.
        p.registrar(6).unwrap();
        assert!(!p.ganadoras(&t, &fijas()).iter().any(|g| g.tabla == 4 && g.figura == "linea"));
        assert!(canta(&mut p, &t, "linea", 2).is_err());
        canta(&mut p, &t, "x", 2).unwrap();
        assert!(p.terminada());
        assert!(p.sacar().is_err() && p.registrar(70).is_err());
    }

    /// COMP-051: las figuras terminan en cualquier orden, según quién cante.
    #[test]
    fn comp_051_otra_figura_primero() {
        let (t, mut p) = empate(&[1, 2, 3, 4, 5, 61, 65, 17, 19, 47, 49]);
        p.figuras = vec!["linea".into(), "x".into()];
        canta(&mut p, &t, "x", 3).unwrap();
        assert!(p.ganadoras(&t, &fijas()).iter().any(|g| g.figura == "linea"));
        p.registrar(70).unwrap();
        canta(&mut p, &t, "linea", 1).unwrap();
        assert_eq!(p.cierres.iter().map(|c| c.figura.as_str()).collect::<Vec<_>>(), ["x", "linea"]);
    }

    /// COMP-053: con cuatro esquinas y línea, la línea empieza al terminar las esquinas y cuenta las bolas ya salidas.
    #[test]
    fn comp_053_primero_esquinas() {
        let (t, mut p) = empate(&[1, 2, 3, 4, 5]);
        p.figuras = vec!["linea".into(), "esquinas".into(), "llena".into()];
        assert!(p.en_espera("linea") && !p.en_espera("llena"));
        assert!(p.ganadoras(&t, &fijas()).is_empty());
        assert!(canta(&mut p, &t, "linea", 1).unwrap_err().contains("Primero"));
        p.registrar(61).unwrap();
        p.registrar(65).unwrap();
        canta(&mut p, &t, "esquinas", 3).unwrap();
        assert!(!p.en_espera("linea"));
        assert_eq!(p.ganadoras(&t, &fijas()).iter().filter(|g| g.figura == "linea").count(), 3);
        canta(&mut p, &t, "linea", 1).unwrap();
        assert!(p.anular("esquinas").is_err());
        p.anular("linea").unwrap();
        p.anular("esquinas").unwrap();
        assert!(p.en_espera("linea"));
        // Sin cuatro esquinas, la línea se juega desde el inicio.
        p.figuras = vec!["linea".into()];
        assert!(!p.en_espera("linea"));
    }

    /// COMP-052: se puede corregir un registro por error hasta que salga otra bola.
    #[test]
    fn comp_052_anular() {
        let (t, mut p) = empate(&[1, 2, 3, 4, 5]);
        p.figuras.push("llena".into());
        canta(&mut p, &t, "linea", 1).unwrap();
        assert!(canta(&mut p, &t, "linea", 1).is_err());
        p.anular("linea").unwrap();
        canta(&mut p, &t, "linea", 2).unwrap();
        p.registrar(70).unwrap();
        assert!(p.anular("linea").is_err());
        assert!(canta(&mut p, &t, "linea", 1).is_err());
    }

    /// COMP-018: deshacer retira a la ganadora que dependía de esa bola.
    #[test]
    fn comp_018_deshacer() {
        let t = [tabla_fija()];
        let mut p = partida(&["linea"], &[1, 2, 3, 4, 5]);
        assert_eq!(p.ganadoras(&t, &fijas()).len(), 1);
        p.bolas.pop();
        assert!(p.ganadoras(&t, &fijas()).is_empty());
    }
}
