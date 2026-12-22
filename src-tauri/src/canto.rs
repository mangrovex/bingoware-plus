//! Cómo se cantan las bolas: voz y dicho de cada número.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Canto {
    pub activo: bool,
    /// Acompañar el número con su dicho.
    pub chistes: bool,
    /// Identificador de la voz del sistema; vacío para elegir una en español.
    pub voz: String,
    pub velocidad: f32,
    /// Dicho de cada bola, de la 1 a la 75.
    pub dichos: Vec<String>,
}

#[rustfmt::skip]
const DICHOS: [&str; 75] = [
    // B
    "el primero de la fila", "el patito solito", "al derecho y al revés", "las patas de la mesa", "choca esos cinco",
    "la media docena", "el de la buena suerte", "el muñeco de nieve", "el goleador", "ponle un diez a la profe",
    "las canillas del flaco", "la docena de huevos", "el que asusta a los supersticiosos", "el día de los enamorados", "la niña bonita",
    // I
    "el que pide permiso para salir", "el que estrena bigote", "el que ya se cree grande", "el que casi llega a veinte", "me lo dijo la gente",
    "el que ya tiene llave de la casa", "los dos patitos", "cuéntalo otra vez", "la Nochebuena", "la Navidad",
    "el recalentado de Navidad", "el que sigue donde la mamá", "el mes más corto", "el que cumple cada cuatro años", "el día que llega el sueldo",
    // N
    "a quemar el año viejo", "la dentadura completa", "diga treinta y tres, dijo el doctor", "el que pide fiado en la tienda", "el que dice que tiene veinticinco",
    "la talla que ya no me queda", "el termómetro está normal", "el que ya tiene fiebre", "el que no quiere cumplir cuarenta", "la crisis tocó la puerta",
    "el zapato del payaso", "la maratón del perezoso", "el que llegó tarde y sin tabla", "las dos sillitas", "repítelo, que no oyó la abuela",
    // G
    "el que se come la última empanada", "el que mira la tabla del vecino", "el que no juega", "a un pasito del medio siglo", "el medio siglo",
    "el que vino solo por la comida", "las semanas del año", "el que grita bingo y se equivoca", "el que perdió los lentes y los tiene puestos", "los dos mellizos",
    "el que cuida la tabla de la suegra", "el que baila con la escoba", "el que ronca en la siesta", "el último de los cincuenta", "espérame un minuto",
    // O
    "el que siempre pide una bola más", "el que se duerme esperando el bingo", "el que esconde el control remoto", "los casilleros del ajedrez", "el que ya no hace fila en el banco",
    "la carretera famosa", "el que le pone ají a todo", "casi, casi", "¡qué posición!", "el que baila mejor que el nieto",
    "el que cuenta siempre la misma historia", "el que todavía manda en la casa", "el que ya ganó y no se ha dado cuenta", "el penúltimo en irse de la fiesta", "el último, y apaga la luz",
];

pub fn originales() -> Vec<String> {
    DICHOS.map(String::from).to_vec()
}

impl Default for Canto {
    fn default() -> Self {
        Canto { activo: true, chistes: true, voz: String::new(), velocidad: 1.0, dichos: originales() }
    }
}

impl Canto {
    pub fn normalizar(mut self) -> Result<Self, String> {
        if self.dichos.len() != 75 {
            return Err("Debe haber un dicho para cada una de las 75 bolas.".into());
        }
        for d in &mut self.dichos {
            *d = d.trim().chars().take(80).collect();
        }
        self.velocidad = if self.velocidad.is_finite() { self.velocidad.clamp(0.5, 2.0) } else { 1.0 };
        Ok(self)
    }

    /// Dicho de una bola, si se usan los chistes y tiene uno.
    pub fn dicho(&self, bola: u8) -> Option<&str> {
        let texto = self.dichos.get(usize::from(bola).checked_sub(1)?)?;
        (self.chistes && !texto.is_empty()).then_some(texto)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// COMP-060: hay un dicho distinto para cada bola, incluidos los que pidió Manuel.
    #[test]
    fn comp_060_dichos() {
        let c = Canto::default();
        assert_eq!(c.dichos.iter().collect::<std::collections::HashSet<_>>().len(), 75);
        assert!(c.dichos.iter().all(|d| !d.is_empty()));
        assert_eq!(c.dicho(11), Some("las canillas del flaco"));
        assert_eq!(c.dicho(22), Some("los dos patitos"));
        assert_eq!(c.dicho(48), Some("el que no juega"));
        assert_eq!(c.dicho(69), Some("¡qué posición!"));
        assert_eq!((c.dicho(0), c.dicho(76)), (None, None));
        assert_eq!(Canto { chistes: false, ..c }.dicho(11), None);
    }
}
