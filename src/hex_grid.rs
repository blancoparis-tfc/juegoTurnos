use bevy::math::Vec2;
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

    /// Traduce coordenadas cúbicas (q, r) a píxeles 2D en pantalla (X, Y).
    ///
    /// Es la proyección **directa** del par hex → mundo que usa el renderizado
    /// (paso 005), los indicadores (008/013), las rutas (021) y el minimapa (044).
    /// Hexágono *pointy-top*: `x = radio · √3 · (q + r/2)`, `y = -radio · 1,5 · r`.
    ///
    /// Propiedades fijadas por tests (bloque 6 de `doc/tests/bateria-tests-hex-grid.md`):
    /// - **Lineal**: proyectar y sumar == sumar desplazamientos y proyectar.
    /// - **Proporcional al radio**: cambiar `radio` solo hace zoom, no mueve nada.
    /// - El signo `-` de `y` invierte el eje r: subir r **baja** la casilla en pantalla.
    ///
    /// Su inversa (píxel → hex, paso 006) es [`HexCoord::desde_pixel`]; la teoría está
    /// en `doc/conceptos/hex_grid/redondeo-cubico-y-picking.md`.
    pub fn a_pixel(&self, radio: f32) -> Vec2 {
        // Calculamos la raiz cuadrada de 3 en punto flotante de 32 bits
        let sqrt_3 = 3.0_f32.sqrt();
        // Aplicamos las ecuaciones geométricas convirtiendo los enteros (i32)
        let x = radio * sqrt_3 * (self.q as f32 + self.r as f32 / 2.0);
        let y = -radio * 1.5 * (self.r as f32);

        // Devolvemos un vector bidimensional listo para usar en el motor gráfico
        Vec2::new(x, y)
    }

    /// Inversa de [`HexCoord::a_pixel`]: devuelve **la casilla a la que pertenece**
    /// un punto del plano (mouse picking, paso 006). Coste `O(1)`, sin tablas.
    ///
    /// `pixel` está en **coordenadas de mundo de Bevy**, no de ventana: convertir el
    /// clic del ratón en este punto es trabajo de `viewport_to_world_2d` (paso 006 +
    /// cámara del 024, ver `doc/conceptos/ecs/camara-y-espacios-de-coordenadas.md`).
    /// `radio` debe ser el mismo que usó el renderizado: es solo zoom, el resultado
    /// es el mismo casillero para cualquier radio positivo.
    ///
    /// # Contrato
    /// El resultado **siempre** cumple el invariante `q + r + s = 0`, incluso a un
    /// píxel de la esquina común a tres casillas: las coordenadas fraccionarias se
    /// corrigen con [`HexCoord::redondeo_cubico`], nunca redondeando cada eje suelto.
    ///
    /// # Empates
    /// Sobre el vértice exacto compartido por 3 casillas las tres están a la misma
    /// distancia: gana una de ellas de forma determinista, pero por el orden de los
    /// `if` de `redondeo_cubico`, no por geometría.
    pub fn desde_pixel(pixel: Vec2, radio: f32) -> Self {
        let sqrt_3 = 3.0_f32.sqrt();

        // 1. Calculamos las coordenadas fraccionarias (con decimales): la inversa
        //    de la matriz de a_pixel. Despejamos r primero porque solo depende de y.

        let r_frac = -pixel.y / (1.5 * radio);
        let q_frac = (pixel.x / (radio * sqrt_3)) - (r_frac / 2.0);
        // El píxel tiene 2 grados de libertad: s no se mide, sale del invariante.
        let s_frac = -q_frac - r_frac;

        // 2. Aplicamos el redondeo cúbico para mantener q + r + s = 0

        Self::redondeo_cubico(q_frac, r_frac, s_frac)
    }

    /// Auxiliar privada: convierte tres coordenadas fraccionarias en la coordenada
    /// cúbica **entera más cercana** sin romper nunca `q + r + s = 0`.
    ///
    /// Entrada esperada: tres fracciones cuya suma es 0 (las que produce
    /// [`HexCoord::desde_pixel`]). Redondear los tres ejes por separado daría cerca
    /// de un vértice una coordenada inexistente (p. ej. `(1, 1, -1)`, suma 1).
    ///
    /// Algoritmo: se descarta el eje con **mayor desviación** y se recalcula desde
    /// los otros dos (`rq = -rr - rs` y sus dos permutaciones). Como los tres brazos
    /// despejan una componente a partir de las otras dos, la suma del resultado es 0
    /// sea cual sea el camino.
    ///
    /// Nota sobre empates: `f32::round` redondea el `.5` lejos de cero, y los `if`
    /// comparan con `>` estricto, así que un doble empate cae siempre al mismo brazo.
    fn redondeo_cubico(q_frac: f32, r_frac: f32, s_frac: f32) -> Self {
        // redondeamos
        let mut rq = q_frac.round();
        let mut rr = r_frac.round();
        let mut rs = s_frac.round();

        // Calculamos el error
        let error_q = (rq - q_frac).abs();
        let error_r = (rr - r_frac).abs();
        let error_s = (rs - s_frac).abs();

        // Descartamos el eje con mayor desviación y lo recalculamos desde los otros dos.
        if error_q > error_r && error_q > error_s {
            rq = -rr - rs;
        } else if error_r > error_s {
            rr = -rq - rs;
        } else {
            rs = -rq - rr;
        }

        Self {
            q: rq as i32,
            r: rr as i32,
            s: rs as i32,
        }
    }

    /// Devuelve todas las coordenadas hexagonales dentro de un radio 'alcance'
    /// (Excluye la casilla central donde está parada la unidad)
    pub fn obtener_casillas_en_rango(&self, alcance: u32) -> Vec<HexCoord> {
        let mut resultados = Vec::new();
        let n = alcance as i32;

        // Recorremos el eje Q desde -N hasta +N
        for dq in -n..=n {
            // Limitamos el eje R para mantener la simetría hexagonal exacta
            let r_min = (-n).max(-dq - n);
            let r_max = n.min(-dq + n);
            for dr in r_min..=r_max {
                // Saltamos el centro (0, 0) donde está la propia unidad
                if dq == 0 && dr == 0 {
                    continue;
                }
                let ds = -dq - dr;
                resultados.push(HexCoord {
                    q: self.q + dq,
                    r: self.r + dr,
                    s: self.s + ds,
                })
            }
        }
        resultados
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
/// Terreno de una casilla. Valor simple y copiable, comparable e imprimible:
/// `Debug`/`PartialEq` para los tests, `Copy` para leerlo de un `get()` del
/// mapa (p. ej. minimapa doc 044) y `Hash` por si se usa como clave (doc 048).
/// El `TableroTactico` que indexa estos terrenos es un Recurso de juego y
/// vive en `game_systems` (paso 007).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TipoTerreno {
    Llanura,
    Bosque,
    Montana,
    Casa,
    Agua,
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::platform::collections::HashMap;
    use std::collections::HashSet;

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
    /// Recorre la matriz q, r ∈ [−5, 5] (121 combinaciones, con ceros y negativos);
    /// no agota el espacio infinito, pero sí todas las signs del invariante.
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
    /// Se agota sobre TODOS los tríos (a, b, c) del disco de radio 2 (19³ = 6859),
    /// no sobre pares sueltos: la métrica debe valer para cualquier combinación.
    #[test]
    fn distancia_a_cumple_la_desigualdad_triangular() {
        let casillas = disco_cubico(2);
        assert_eq!(casillas.len(), 19, "el disco de radio 2 tiene 19 casillas");
        for a in &casillas {
            for b in &casillas {
                for c in &casillas {
                    //a-> c es menor a->b->c
                    assert!(
                        a.distancia_a(c) <= a.distancia_a(b) + b.distancia_a(c),
                        "desigualdad rota: {a:?} → {b:?} → {c:?}"
                    );
                }
            }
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

    /// Coherencia de la tabla VECINOS_DIRECCIONALES: los 6 vectores **suman (0,0,0)**
    /// (la propiedad que promete el nombre), cada vector cumple el invariante por
    /// componente y cada desplazamiento es distancia 1 desde el origen.
    #[test]
    fn vecinos_direccionales_suman_cero() {
        let origen = HexCoord::new(0, 0);
        let mut suma = HexCoord::new(0, 0);
        for direccion in 0..6 {
            let v = HexCoord::new(0, 0).obtener_vecino(direccion); // origen + vector
            assert_eq!(v.q + v.r + v.s, 0);
            assert_eq!(origen.distancia_a(&v), 1);
            suma = suma + v;
        }
        assert_eq!(suma, HexCoord::new(0, 0), "los 6 vectores no suman cero");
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

    /*
     * Bloque 7 — Píxel → hex (desde_pixel / redondeo_cubico).
     *
     * Ojo con los radios: los tests usan 50.0 y 15.0 porque son los del código actual
     * (RADIO_HEXAGONO = 50.0 en render_system.rs y el radio de las pruebas de a_pixel).
     * El estándar de diseño del GDD son 40.0 px (doc/gdd/01-tablero-y-mundo.md, nota
     * «Decisión de número»); como el radio solo hace zoom, la inversión funciona con
     * cualquiera y por eso se comprueba con dos. Aquí no se importa RADIO_HEXAGONO para
     * no acoplar hex_grid (matemática pura) a render_system (presentación).
     *
     * Región de muestreo para los barridos: el cuadrado [-150, 150] con paso 7. Con
     * radio 50 ningún punto cae exactamente sobre una arista ni un vértice del mosaico,
     * así que las comparaciones de distancia no quedan en el filo del f32.
     */
    const LIMITE_BARRIDO: f32 = 150.0;
    const PASO_BARRIDO: f32 = 7.0;

    /// Rejilla de puntos del plano para los barridos de picking.
    fn puntos_barridos() -> Vec<Vec2> {
        let mut puntos = Vec::new();
        let mut x = -LIMITE_BARRIDO;
        while x <= LIMITE_BARRIDO {
            let mut y = -LIMITE_BARRIDO;
            while y <= LIMITE_BARRIDO {
                puntos.push(Vec2::new(x, y));
                y += PASO_BARRIDO;
            }
            x += PASO_BARRIDO;
        }
        puntos
    }

    /// Las 37 casillas con `max(|q|, |r|, |s|) <= radio_disco`.
    fn disco_cubico(radio_disco: i32) -> Vec<HexCoord> {
        let mut casillas = Vec::new();
        for q in -radio_disco..=radio_disco {
            for r in -radio_disco..=radio_disco {
                if (q + r).abs() <= radio_disco {
                    casillas.push(HexCoord::new(q, r));
                }
            }
        }
        casillas
    }

    /// El ejemplo numérico del paso 006: el clic (75, -20) con radio 50 cae en
    /// (1, 0, -1), a 23.1 px de su centro frente a los 63.4/77.7 de las candidatas.
    /// Se fija también el centro exacto de otra casilla y el origen.
    #[test]
    fn desde_pixel_valores_del_paso_006() {
        let radio = 50.0;
        assert_eq!(
            HexCoord::desde_pixel(Vec2::new(75.0, -20.0), radio),
            HexCoord::new(1, 0)
        );
        assert_eq!(
            HexCoord::desde_pixel(Vec2::new(43.3013, -75.0), radio),
            HexCoord::new(0, 1)
        );
        assert_eq!(
            HexCoord::desde_pixel(Vec2::ZERO, radio),
            HexCoord::new(0, 0)
        );
    }

    /// Ida y vuelta: desde_pixel(c.a_pixel(R), R) == c en las 37 casillas del disco de
    /// radio 3, y con dos radios distintos porque el radio es solo zoom. Es la propiedad
    /// que anunciaba la bateria (seccion 5 de redondeo-cubico-y-picking.md).
    #[test]
    fn desde_pixel_ida_y_vuelta_en_disco_radio_3() {
        let casillas = disco_cubico(3);
        assert_eq!(casillas.len(), 37, "el disco de radio 3 tiene 37 casillas");
        for radio in [50.0, 15.0] {
            for casilla in &casillas {
                assert_eq!(
                    HexCoord::desde_pixel(casilla.a_pixel(radio), radio),
                    *casilla,
                    "no vuelve la casilla {casilla:?} con radio {radio}"
                );
            }
        }
    }

    /// El invariante q + r + s = 0 se mantiene para CUALQUIER punto del plano, incluidos
    /// los que caen cerca de aristas y vertices: el redondeo cubico nunca deja una
    /// coordenada inexistente. El acotado cazaria una formula mal despejada.
    #[test]
    fn desde_pixel_devuelve_siempre_coordenada_valida() {
        let radio = 50.0;
        for punto in puntos_barridos() {
            let casilla = HexCoord::desde_pixel(punto, radio);
            assert_eq!(
                casilla.q + casilla.r + casilla.s,
                0,
                "punto {punto} devolvio {casilla:?}, que no cumple el invariante"
            );
            assert!(
                casilla.q.abs() <= 3 && casilla.r.abs() <= 3 && casilla.s.abs() <= 3,
                "punto {punto} devolvio {casilla:?}, fuera de la zona del barrido"
            );
        }
    }

    /// Definicion operativa de picking: la casilla devuelta es la cuyo centro esta mas
    /// cerca. Se comprueba por fuerza bruta contra los 19 centros del disco de radio 2
    /// de la casilla ganadora; la tolerancia deja pasar los empates en las aristas.
    #[test]
    fn desde_pixel_devuelve_la_casilla_mas_cercana() {
        let radio = 50.0;
        for punto in puntos_barridos() {
            let ganadora = HexCoord::desde_pixel(punto, radio);
            let distancia_ganadora = (punto - ganadora.a_pixel(radio)).length();
            for desplazamiento in disco_cubico(2) {
                let candidata = ganadora + desplazamiento;
                let distancia = (punto - candidata.a_pixel(radio)).length();
                assert!(
                    distancia >= distancia_ganadora - TOLERANCIA,
                    "{punto}: {candidata:?} esta mas cerca ({distancia}) que {ganadora:?} ({distancia_ganadora})"
                );
            }
        }
    }

    /// Llamada directa a la privada (el modulo de tests vive en el archivo): el punto
    /// (0.62, 0.55, -1.17) es justo donde redondear suelto romperia el invariante,
    /// porque daria (1, 1, -1) — suma 1, una casilla que no existe.
    #[test]
    fn redondeo_cubico_corrige_el_eje_de_mayor_error() {
        let corregida = HexCoord::redondeo_cubico(0.62, 0.55, -1.17);
        assert_eq!(corregida, HexCoord::new(1, 0));
        assert_eq!(corregida.q + corregida.r + corregida.s, 0);
    }

    /// Con dos ejes empatados a 0.5 no se afirma QUE casilla gana (eso lo decide el
    /// orden del if, no la geometria): se afirma que la suma sigue siendo 0 y que la
    /// misma entrada repite resultado, es decir que el desempate es determinista.
    #[test]
    fn redondeo_cubico_preserva_el_invariante_con_empates() {
        let empates = [(0.5, 0.5, -1.0), (0.5, -1.0, 0.5)];
        for (q, r, s) in empates {
            let una = HexCoord::redondeo_cubico(q, r, s);
            let otra = HexCoord::redondeo_cubico(q, r, s);
            assert_eq!(una.q + una.r + una.s, 0, "empate ({q}, {r}, {s}) roto");
            assert_eq!(una, otra, "el empate ({q}, {r}, {s}) no es determinista");
        }
    }

    /// Espejo del test de a_pixel: el signo de y decide si r sube o baja. Copiar la
    /// formula de Red Blob Games sin ajustar el eje invierte el picking vertical y solo
    /// acierta en la fila y = 0 (sección 2.2 de la página de conceptos).
    #[test]
    fn desde_pixel_respeta_el_signo_de_y() {
        let radio = 50.0;
        assert_eq!(
            HexCoord::desde_pixel(Vec2::new(0.0, 60.0), radio),
            HexCoord::new(0, -1)
        );
        assert_eq!(
            HexCoord::desde_pixel(Vec2::new(0.0, -60.0), radio),
            HexCoord::new(0, 1)
        );
    }

    /// El vertice comun de (0,0,0), (1,0,-1) y (1,-1,0) esta en (43.3013, 25.0) con
    /// radio 50: alli las tres casillas empatan. Las sondas separadas reclaman cada una
    /// la suya, y sobre el vertice exacto se comprueba pertenencia al trio + que dos
    /// llamadas coinciden (no cual de las tres gana).
    #[test]
    fn desde_pixel_es_determinista_en_un_vertice() {
        let radio = 50.0;
        let trio = [
            HexCoord::new(0, 0),
            HexCoord::new(1, 0),
            HexCoord::new(1, -1),
        ];
        assert!(trio.contains(&HexCoord::desde_pixel(Vec2::new(36.37, 21.0), radio)));
        assert!(trio.contains(&HexCoord::desde_pixel(Vec2::new(50.23, 21.0), radio)));
        assert!(trio.contains(&HexCoord::desde_pixel(Vec2::new(43.30, 33.0), radio)));

        let vertice = Vec2::new(43.3013, 25.0);
        let primera = HexCoord::desde_pixel(vertice, radio);
        let segunda = HexCoord::desde_pixel(vertice, radio);
        assert!(
            trio.contains(&primera),
            "el vertice devolvio {primera:?}, fuera del trio"
        );
        assert_eq!(primera, segunda, "el vertice no es determinista");
    }

    // ---- Bloque 8: disco de rango (`obtener_casillas_en_rango`, doc 013) -------
    // Disco de radio N **excluyendo el centro** (la casilla donde la unidad ya
    // está): 3N(N+1) casillas (6, 18, 36, 60…). El orden del `Vec` (dq ascendente)
    // no es contrato, así que las comparaciones se hacen como conjuntos con HashSet.

    /// El disco de alcance 1 es el mismo anillo de radio 1 que ya fija el bloque 3.
    #[test]
    fn rango_1_es_el_anillo_de_vecinos() {
        let origen = HexCoord::new(1, 1);
        let por_rango: HashSet<HexCoord> =
            origen.obtener_casillas_en_rango(1).into_iter().collect();
        let vecinos: HashSet<HexCoord> = origen.obtener_todos_los_vecinos().into_iter().collect();
        assert_eq!(
            por_rango, vecinos,
            "N=1 debe coincidir con obtener_todos_los_vecinos"
        );
    }

    /// La fórmula del concepto (discos-y-anillos-de-rango.md) sin centro: 3N(N+1)
    /// → 6, 18, 36, 60 (con centro serían 7, 19, 37, 61; los anillos sueltos 6N son
    /// otra cosa: 6, 12, 18, 24).
    #[test]
    fn rango_cuenta_las_casillas_del_disco_sin_centro() {
        let origen = HexCoord::new(1, 1);
        assert_eq!(
            origen.obtener_casillas_en_rango(0).len(),
            0,
            "alcance 0: disco vacío"
        );
        for (n, esperado) in [(1, 6usize), (2, 18), (3, 36), (4, 60)] {
            assert_eq!(
                origen.obtener_casillas_en_rango(n).len(),
                esperado,
                "el disco sin centro de radio {n} tiene 3*{n}*({}+1) casillas",
                n
            );
        }
    }

    /// La exclusión del 013: la casilla de la unidad nunca aparece, y toda casilla
    /// devuelta está a distancia ≥ 1 (ni el centro ni casillas fuera del radio).
    #[test]
    fn rango_nunca_incluye_el_centro() {
        for origen in [
            HexCoord::new(0, 0),
            HexCoord::new(1, 1),
            HexCoord::new(-2, 3),
        ] {
            for n in 1..=4u32 {
                let casillas = origen.obtener_casillas_en_rango(n);
                assert!(
                    !casillas.contains(&origen),
                    "el centro {:?} quedó dentro de su propio rango N={n}",
                    origen
                );
                assert!(
                    casillas.iter().all(|c| c.distancia_a(&origen) >= 1),
                    "alguna casilla de N={n} está a distancia 0 del origen"
                );
            }
        }
    }

    /// Oráculo de fuerza bruta (helper del bloque 7): el resultado es exactamente
    /// `{ c : 0 < distancia_a(c) <= N }`. Valida el bucle acotado y, de paso, que la
    /// cota cúbica y `distancia_a` son la misma métrica.
    #[test]
    fn rango_coincide_con_el_predicado_distancia() {
        let origen = HexCoord::new(0, 0);
        for n in 2..=3 {
            let esperado: HashSet<HexCoord> = disco_cubico(n)
                .into_iter()
                .filter(|c| *c != origen)
                .collect();
            let obtenido: HashSet<HexCoord> = origen
                .obtener_casillas_en_rango(n as u32)
                .into_iter()
                .collect();
            assert_eq!(
                obtenido, esperado,
                "el bucle y el predicado difieren en N={n}"
            );
        }
    }

    /// El método es relativo al receptor: desde una base arbitraria, el mismo disco
    /// desplazado rígidamente; y todas las casillas devueltas cumplen el invariante
    /// cúbico.
    #[test]
    fn rango_es_invariante_a_traslacion() {
        let base = HexCoord::new(3, -2);
        let trasladado: HashSet<HexCoord> = HexCoord::new(0, 0)
            .obtener_casillas_en_rango(2)
            .into_iter()
            .map(|c| base + c)
            .collect();
        let obtenido: HashSet<HexCoord> = base.obtener_casillas_en_rango(2).into_iter().collect();
        assert_eq!(
            obtenido, trasladado,
            "el disco debe trasladarse rígidamente con la base"
        );
        assert!(
            obtenido.iter().all(|c| c.q + c.r + c.s == 0),
            "alguna casilla del rango rompe el invariante q + r + s = 0"
        );
    }

    /// El borde cúbico no pisa la misma casilla dos veces: sin duplicados en N=2..4.
    #[test]
    fn rango_no_repite_casillas() {
        let origen = HexCoord::new(1, 1);
        for n in 2..=4u32 {
            let casillas = origen.obtener_casillas_en_rango(n);
            let unicos: HashSet<HexCoord> = casillas.iter().copied().collect();
            assert_eq!(
                unicos.len(),
                casillas.len(),
                "N={n}: el bucle repite casillas"
            );
        }
    }
}
