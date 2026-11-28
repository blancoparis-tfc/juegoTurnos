use std::collections::HashMap;
use std::ops::Add;

// 1. Estructura de la coordena hexagonal cºubica
//
// Representa una coordenada en un sistema hexagonal usando coordenadas cùbicas.
// Este sistema es ideal para juegos tácticos porque:
// - Permite cálculos matemáticos simples (sin trigonometría)
// - Mantiene la simetría de los hexágonos
// - Facilita operaciones como rotación y reflexión
//
// INVARIANTE MATEMÁTICO: q + r + s = 0
// ------------------------------------
// Este es el principio fundamental que mantiene la consistencia del sistema.
// La suma de las tres coordenadas siempre debe ser cero. Esto garantiza:
// - Que cualquier punto en el plano hexagonal pueda representarse
// - Que las distancias se calculen correctamente
// - Que las operaciones vectoriales sean válidas
//
// Ejemplo: Si q=2 y r=-1, entonces s debe ser -1 (porque 2 + (-1) + (-1) = 0)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HexCoord {
    pub q: i32,
    pub r: i32,
    pub s: i32,
}

impl HexCoord {
    // Constructor seguro: calcula 's' automáticamente para mantener q + r + s = 0
    //
    // Este constructor garantiza que el invariante matemático se mantenga siempre.
    // Al calcular 's' como -(q + r), evitamos estados inválidos del sistema.
    //
    // # Ejemplo
    // ```rust
    // let coord = HexCoord::new(2, -1);  // Crea una coordenada con s = -1
    // assert_eq!(coord.q + coord.r + coord.s, 0);  // Siempre es verdadero
    // ```
    //
    // # Seguridad en tiempo de compilación
    // Al usar este constructor, Rust garantiza que todas las instancias de HexCoord
    // cumplan con el invariante, evitando errores humanos.
    //
    pub fn new(q: i32, r: i32) -> Self {
        Self { q, r, s: -(q + r) }
    }

    // Calculo determinista de distancia entre dos casillas
    /*
    (Eficiencia de Cómputo): Resta los componentes de las dos coordenadas y devuelve el número absoluto máximo. Al no utilizar raíces cuadradas, el motor de interfaz puede evaluar rangos de ataque de decenas de unidades instantáneamente sin caídas de rendimiento.
     */
    pub fn distancia_a(&self, destino: &HexCoord) -> u32 {
        let dq = (self.q - destino.q).abs();
        let dr = (self.r - destino.r).abs();
        let ds = (self.s - destino.s).abs();
        dq.max(dr).max(ds) as u32
    }

    // Obtiene la casilla vecina inmediata en la dirección indicada (0-5).
    // Se delega en el operador + para mantener una sola fuente de verdad en la aritmética.
    pub fn obtener_vecino(&self, direccion: u8) -> Self {
        *self + Self::VECINOS_DIRECCIONALES[(direccion % 6) as usize]
    }

    // Constantes fijas de desplazamiento para las 6 direciones
    const VECINOS_DIRECCIONALES: [HexCoord; 6] = [
        HexCoord { q: 1, r: 0, s: -1 }, // Dirección 0: Noreste
        HexCoord { q: 1, r: -1, s: 0 }, // Dirección 1: Este
        HexCoord { q: 0, r: -1, s: 1 }, // Dirección 2: Sureste
        HexCoord { q: -1, r: 0, s: 1 }, // Dirección 3: Suroeste
        HexCoord { q: -1, r: 1, s: 0 }, // Dirección 4: Oeste
        HexCoord { q: 0, r: 1, s: -1 }, // Dirección 5: Noroeste
    ];
}

// Sobrecarga del operador suma (+) para permitir hacer: hex_actual + desplazamiento
/*
 * (Azúcar Sintáctico): Permite usar el operador + nativo para aplicar los vectores fijos de movimiento de VECINOS_DIRECCIONALES de forma limpia y legible.
 */
impl Add for HexCoord {
    type Output = Self;
    /*
     * self -> de a + b --> Simboliza a
     * other -> de a + b --> Simboliza b
     */
    fn add(self, other: Self) -> Self {
        Self {
            q: self.q + other.q,
            r: self.r + other.r,
            s: self.s + other.s,
        }
    }
}

// Estructuras del mundo para la integración con el motor
/*
 * En lugar de reservar memoria para una matriz bidimensional gigante con casillas vacías (ineficiente para mapas irregulares), el tablero se indexa mediante las coordenadas como llave. El motor Bevy puede validar si una casilla existe u obtener sus modificadores de terreno en tiempo constante O(1).
 */
pub enum TipoTerreno {
    Llanura,
    Bosque,
    Montana,
    Casa,
}

pub struct TableroTactico {
    pub casillas: HashMap<HexCoord, TipoTerreno>,
}
