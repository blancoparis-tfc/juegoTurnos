use bevy::math::Vec2;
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

    // Devuelve las 6 casillas adyacentes en orden direccional (0 = Noreste ... 5 = Noroeste).
    // Uso: flanqueo (doc 004), IA buscando objetivos cercanos (doc 023), despliegue.
    // Se delega en obtener_vecino para que VECINOS_DIRECCIONALES siga siendo la única
    // fuente de verdad de la geometría.
    pub fn obtener_todos_los_vecinos(&self) -> Vec<Self> {
        (0..6)
            .map(|direccion| self.obtener_vecino(direccion))
            .collect()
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

    /// Traduce coordenas cúbicas (q, r) a pixelex 2D en pantalla (X,Y)
    pub fn a_pixel(&self, radio: f32) -> Vec2 {
        // Calculamos la raiz cuadrada de 3 en punto flotante de 32 bits
        let sqrt_3 = 3.0_f32.sqrt();
        // Aplicamos las ecuaciones geométricas convirtiendo los enteros (i32)
        let x = radio * sqrt_3 * (self.q as f32 + self.r as f32 / 2.0);
        let y = -radio * 1.5 * (self.r as f32);

        // Devolvemos un vector bidimensional listo para usar en el motro grafico
        Vec2::new(x, y)
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// El constructor preserva q/r y calcula s para cumplir el invariante.
    /// q + r + s = 0  (2 -1 -1 = 0)
    #[test]
    fn constructor_calcula_s_y_preserva_q_r() {
        let c = HexCoord::new(2, -1);
        assert_eq!(c.q, 2);
        assert_eq!(c.r, -1);
        assert_eq!(c.s, -1);
    }

    /// El invariante q + r + s = 0 se cumple en una rejilla determinista con negativos.
    /// Hace una matriz de -5 a 5 y en la otra cordenada -5 a 5 de cada caso, cubre todos los casos posibles
    #[test]
    fn invariante_se_mantiene_en_rejilla() {
        for q in -5..=5 {
            for r in -5..=5 {
                let c = HexCoord::new(q, r);
                assert_eq!(c.q + c.r + c.s, 0, "invariante roto en ({q}, {r})");
            }
        }
    }

    /// La distancia de una casilla a sí misma es 0.
    #[test]
    fn distancia_a_mismo_punto_es_cero() {
        let c = HexCoord::new(3, -7);
        assert_eq!(c.distancia_a(&c), 0);
    }

    /// La distancia es simétrica: a→b y b→a dan el mismo valor.
    #[test]
    fn distancia_a_es_simetrica() {
        let pares = [
            (HexCoord::new(0, 0), HexCoord::new(2, -1)),
            (HexCoord::new(-4, 1), HexCoord::new(5, -3)),
            (HexCoord::new(0, 7), HexCoord::new(7, 0)),
        ];
        for (a, b) in pares {
            assert_eq!(a.distancia_a(&b), b.distancia_a(&a));
        }
    }

    /// Valores de distancia conocidos de antemano.
    /// La distancia siempre es el valor mas grande de la 3 cordenadas
    /// Porque en cada paso hacia un hexágono vecino avanzas en el eje más lejano mientras compensas automáticamente los otros dos ejes al mismo tiempo (\(+1\) y \(-1\)), por lo que el número total de pasos equivale siempre a la mayor diferencia entre las tres coordenadas.

    #[test]
    fn distancia_a_valores_conocidos() {
        let origen = HexCoord::new(0, 0);
        assert_eq!(origen.distancia_a(&HexCoord::new(2, -1)), 2);
        assert_eq!(origen.distancia_a(&HexCoord::new(5, -5)), 5); // a lo largo de un eje
        assert_eq!(origen.distancia_a(&HexCoord::new(-3, 5)), 5);
        assert_eq!(origen.distancia_a(&HexCoord::new(1, 1)), 2); // Es el caso que s, es el valor mas grande
    }

    /// Cada uno de los 6 vecinos inmediatos está a distancia 1.
    #[test]
    fn distancia_a_los_seis_vecinos_es_uno() {
        let origen = HexCoord::new(4, -2);
        for direccion in 0..6 {
            assert_eq!(origen.distancia_a(&origen.obtener_vecino(direccion)), 1);
        }
    }

    /// La distancia cumple la desigualdad triangular (es una métrica).
    #[test]
    fn distancia_a_cumple_la_desigualdad_triangular() {
        let tríos = [
            (
                HexCoord::new(0, 0),
                HexCoord::new(2, -1),
                HexCoord::new(4, -4),
            ),
            (
                HexCoord::new(-3, 2),
                HexCoord::new(1, 1),
                HexCoord::new(6, -9),
            ),
        ];
        for (a, b, c) in tríos {
            //a-> c es menor a->b->c
            assert!(a.distancia_a(&c) <= a.distancia_a(&b) + b.distancia_a(&c));
        }
    }

    /// Los 6 vecinos de una casilla son casillas distintas entre sí y válidas.
    /// Valida que las casillas son distintas
    #[test]
    fn obtener_vecino_devuelve_seis_casillas_distintas() {
        let origen = HexCoord::new(1, 1);
        let vecinos: Vec<HexCoord> = (0..6).map(|d| origen.obtener_vecino(d)).collect();
        for i in 0..vecinos.len() {
            for j in (i + 1)..vecinos.len() {
                assert_ne!(vecinos[i], vecinos[j]);
            }
            assert_eq!(vecinos[i].q + vecinos[i].r + vecinos[i].s, 0);
        }
    }

    /// obtener_todos_los_vecinos devuelve exactamente los 6 vecinos inmediatos,
    /// cada uno a distancia 1 y coincidente con obtener_vecino(d).
    #[test]
    fn obtener_todos_los_vecinos_son_los_seis_adyacentes() {
        let origen = HexCoord::new(2, -5);
        let vecinos = origen.obtener_todos_los_vecinos();
        assert_eq!(vecinos.len(), 6);
        for (direccion, vecino) in vecinos.iter().enumerate() {
            assert_eq!(*vecino, origen.obtener_vecino(direccion as u8));
            assert_eq!(origen.distancia_a(vecino), 1);
            assert_eq!(vecino.q + vecino.r + vecino.s, 0);
        }
    }

    /// Los vecinos no incluyen la casilla central (útil para radios de ataque, doc 013).
    #[test]
    fn obtener_todos_los_vecinos_excluye_el_origen() {
        let origen = HexCoord::new(0, 0);
        assert!(!origen.obtener_todos_los_vecinos().contains(&origen));
    }

    /// Caminar la dirección d y luego d+3 (opuesta) devuelve al origen.
    /// Usa el 3, es 5 - 2 = 3, por eso usamos el 3 y rotamos por las 3 direcciones
    #[test]
    fn obtener_vecino_ida_y_vuelta() {
        let origen = HexCoord::new(-2, 5);
        for d in 0..3u8 {
            let ida_y_vuelta = origen.obtener_vecino(d).obtener_vecino(d + 3);
            assert_eq!(
                ida_y_vuelta,
                origen,
                "direcciones {d} y {} no son opuestas",
                d + 3
            );
        }
    }

    /// Seis pasos consecutivos en la misma dirección alejan exactamente 6 casillas.
    #[test]
    fn obtener_vecino_seis_pasos_seguidos() {
        let origen = HexCoord::new(0, 0);
        let mut actual = origen;
        for _ in 0..6 {
            actual = actual.obtener_vecino(2);
        }
        assert_eq!(origen.distancia_a(&actual), 6);
    }

    /// La dirección se normaliza con % 6: 6 equivale a 0 y 7 equivale a 1.
    /// Fija por test el comportamiento de envoltura de obtener_vecino.
    /// Hay dos opciones si te pasas de las 6 direcciones  A de un error o B que tenga aritmetica modular actualmente se optado por esa opción
    #[test]
    fn obtener_vecino_envuelve_la_direccion() {
        let origen = HexCoord::new(3, -1);
        assert_eq!(origen.obtener_vecino(6), origen.obtener_vecino(0));
        assert_eq!(origen.obtener_vecino(7), origen.obtener_vecino(1));
    }

    /// Sumar (0,0,0) deja la coordenada intacta.
    #[test]
    fn suma_elemento_neutro() {
        let c = HexCoord::new(-4, 9);
        assert_eq!(c + HexCoord::new(0, 0), c);
    }

    /// Coherencia de la tabla VECINOS_DIRECCIONALES: cada vector suma 0 por componente
    /// y cada desplazamiento es distancia 1 desde el origen.
    #[test]
    fn vecinos_direccionales_suman_cero() {
        let origen = HexCoord::new(0, 0);
        for direccion in 0..6 {
            let v = HexCoord::new(0, 0).obtener_vecino(direccion); // origen + vector
            assert_eq!(v.q + v.r + v.s, 0);
            assert_eq!(origen.distancia_a(&v), 1);
        }
    }

    /// Sumar un vector de dirección a una coordenada válida mantiene el invariante.
    #[test]
    fn suma_de_vector_direccion_mantiene_invariante() {
        for q in -3..=3 {
            for r in -3..=3 {
                let c = HexCoord::new(q, r);
                for direccion in 0..6 {
                    let vector = HexCoord::new(0, 0).obtener_vecino(direccion);
                    let resultado = c + vector;
                    assert_eq!(resultado.q + resultado.r + resultado.s, 0);
                }
            }
        }
    }

    /// Dos coordenadas iguales creadas por separado sirven como clave de HashMap
    /// (uso real: TableroTactico.casillas).
    #[test]
    fn coordenadas_iguales_funcionan_como_clave_de_hashmap() {
        let mut casillas: HashMap<HexCoord, TipoTerreno> = HashMap::new();
        casillas.insert(HexCoord::new(2, -3), TipoTerreno::Bosque);
        assert!(casillas.contains_key(&HexCoord::new(2, -3)));
        assert!(!casillas.contains_key(&HexCoord::new(-3, 2)));
    }

    // ─── Bloque 6 — Proyección hex → píxel (a_pixel) ──────────────────────────
    /*
     * Los f32 se comparan con tolerancia: la fórmula y los literales comparten el
     * mismo redondeo de 3.0f32.sqrt(), pero un margen evita tests frágiles ante
     * refactorings. Uso real de a_pixel: renderizado (005), indicadores (008/013),
     * rutas (021) y minimapa (044).
     */
    const TOLERANCIA: f32 = 1e-3;

    fn casi_iguales(a: Vec2, b: Vec2) -> bool {
        (a - b).length() < TOLERANCIA
    }

    /// La proyección del origen es el centro de la pantalla para cualquier radio.
    #[test]
    fn a_pixel_origen_es_cero() {
        let origen = HexCoord::new(0, 0);
        for radio in [1.0, 15.0, 70.0] {
            assert!(casi_iguales(origen.a_pixel(radio), Vec2::ZERO));
        }
    }

    /// Valores conocidos calculados a mano con radio 15: fijan los signos y el factor 1.5.
    /// (1,0,-1) va a lo largo del eje q; (0,-1,1) baja una fila (q + r/2 = -1/2) y
    /// su y sale positiva porque el signo − de la fórmula invierte el eje r.
    #[test]
    fn a_pixel_valores_conocidos_en_ejes() {
        let raiz3 = 3.0_f32.sqrt();
        assert!(casi_iguales(
            HexCoord::new(1, 0).a_pixel(15.0),
            Vec2::new(15.0 * raiz3, 0.0)
        ));
        assert!(casi_iguales(
            HexCoord::new(0, -1).a_pixel(15.0),
            Vec2::new(-7.5 * raiz3, 22.5)
        ));
    }

    /// Duplicar el radio duplica la proyección coordenada a coordenada: el radio es
    /// solo el "zoom" del tablero y no puede introducir términos no lineales.
    #[test]
    fn a_pixel_es_proporcional_al_radio() {
        for q in -3..=3 {
            for r in -3..=3 {
                let c = HexCoord::new(q, r);
                assert!(
                    casi_iguales(c.a_pixel(30.0), 2.0 * c.a_pixel(15.0)),
                    "escala rota en ({q}, {r})"
                );
            }
        }
    }

    /// Los 6 vecinos del origen caen a distancia euclídea √3·radio del centro.
    /// En un hexágono pointy-top regular el segmento entre centros vecinos mide √3·R:
    /// si la tabla VECINOS_DIRECCIONALES y la fórmula de a_pixel se contradicen, salta aquí
    /// (el paralelo geométrico de distancia_a_los_seis_vecinos_es_uno).
    #[test]
    fn a_pixel_seis_vecinos_a_la_distancia_correcta() {
        let radio = 15.0;
        let esperado = radio * 3.0_f32.sqrt();
        let origen = HexCoord::new(0, 0);
        for direccion in 0..6 {
            let centro = origen.a_pixel(radio);
            let vecino = origen.obtener_vecino(direccion).a_pixel(radio);
            assert!(
                ((vecino - centro).length() - esperado).abs() < TOLERANCIA,
                "dirección {direccion} no está a √3·R en pantalla"
            );
        }
    }

    /// La proyección respeta la aritmética cúbica: proyectar y sumar da lo mismo que
    /// sumar desplazamientos y proyectar al final. Rutas (021) y minimapa (044) dibujan
    /// tramos de esa forma, sumando coordenadas antes de pasar al motor gráfico.
    #[test]
    fn a_pixel_es_lineal_con_la_suma() {
        let pares = [
            (HexCoord::new(2, -1), HexCoord::new(0, -1)),
            (HexCoord::new(-3, 4), HexCoord::new(1, 1)),
            (HexCoord::new(5, 0), HexCoord::new(-5, 5)),
        ];
        for (a, b) in pares {
            assert!(casi_iguales(
                a.a_pixel(15.0) + b.a_pixel(15.0),
                (a + b).a_pixel(15.0)
            ));
        }
    }

    /// El signo − de `y`: subir r baja la casilla en pantalla, y subir q la mueve
    /// en +X. Un signo cambiado en la fórmula pondría el tablero boca abajo y pasa
    /// desapercibido sin este test.
    #[test]
    fn a_pixel_signo_y_invertido() {
        let radio = 15.0;
        assert!(HexCoord::new(0, 1).a_pixel(radio).y < 0.0);
        assert!(HexCoord::new(0, -1).a_pixel(radio).y > 0.0);
        assert!(HexCoord::new(1, 0).a_pixel(radio).x > HexCoord::new(0, 0).a_pixel(radio).x);
    }
}
