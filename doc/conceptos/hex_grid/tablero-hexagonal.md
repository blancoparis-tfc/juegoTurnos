# El tablero hexagonal y las coordenadas cúbicas

Cómo se representa el mundo de Hex Tactics: una retícula de hexágonos **pointy-top** (punta arriba) indexada con **coordenadas cúbicas** `(q, r, s)`. Es el modelo que implementa `src/hex_grid.rs` y sobre el que se apoyan movimiento, distancias de ataque y el tablero de terreno.

![Coordenadas cúbicas (q, r, s): origen y sus 6 vecinos](assets/coordenadas-cubicas.svg)

## Por qué hexágonos y por qué coordenadas cúbicas

- Los hexágonos eliminan la ambigüedad de las diagonales en los juegos de damas/ajedrez: los 6 vecinos están todos a la misma distancia.
- Las coordenadas cúbicas usan 3 enteros en vez de 2, y a cambio toda la geometría se reduce a **suma/resta y máximos**, sin trigonometría ni raíces cuadradas:
  - Distancia = máximo de las diferencias por componente.
  - Moverse = sumar uno de los 6 vectores fijos.
  - Rotar/reflexionar = permutar o cambiar el signo de los ejes.

## El invariante: `q + r + s = 0`

Las tres componentes no son independientes: la tercera queda determinada por las otras dos. Por eso en el código:

```rust
pub fn new(q: i32, r: i32) -> Self {
    Self { q, r, s: -(q + r) }   // s nunca puede contradecir a q y r
}
```

Cualquier coordenada que viole `q + r + s = 0` es inválida: las distancias salen mal y los vecinos dejan de encajar. La batería de tests de `hex_grid.rs` lo verifica en toda una rejilla (`invariante_se_mantiene_en_rejilla`).

## Los tres ejes

Cada eje apunta en una de las 6 mitades de dirección; en la imagen, `q` en rojo, `r` en verde y `s` en azul:

- **+q** → este (derecha horizontal); **−q** → oeste.
- **+r** y **+s** caen en las otras dos diagonales; siempre `s = −(q+r)`.

Moverse de una casilla a una vecina = sumar un +1 a un eje y un −1 a otro (por eso el invariante se conserva). En la imagen, cada hexágono vecino muestra en su etiqueta qué dos ejes cambian (p. ej. el hexágono del noroeste es el movimiento **+s / −r**).

## Las 6 direcciones del código

`HexCoord` guarda 6 vectores fijos y `obtener_vecino(direccion: u8)` selecciona por índice (`direccion % 6`):

```rust
const VECINOS_DIRECCIONALES: [HexCoord; 6] = [
    HexCoord { q: 1,  r: 0,  s: -1 }, // Dirección 0
    HexCoord { q: 1,  r: -1, s: 0  }, // Dirección 1
    HexCoord { q: 0,  r: -1, s: 1  }, // Dirección 2
    HexCoord { q: -1, r: 0,  s: 1  }, // Dirección 3
    HexCoord { q: -1, r: 1,  s: 0  }, // Dirección 4
    HexCoord { q: 0,  r: 1,  s: -1 }, // Dirección 5
];
```

Propiedades útiles que están fijadas por tests:

- Dirección `d` y `d + 3` son opuestas exactas (ida y vuelta al origen).
- Los 6 vecinos de una casilla son todos distintos y están a distancia 1.
- Direcciones fuera de 0–5 se normalizan con `% 6` (6 → 0, 7 → 1).

> ⚠️ **Nombres vs geometría**: los comentarios del código llaman "Noreste" al índice 0 y "Este" al 1, pero con la orientación pointy-top del diagrama (eje +q horizontal a la derecha), `(1,0,-1)` es el **Este** puro y `(1,-1,0)` es el **Noreste**: los nombres de los índices 0/1 (y su efecto en 3/4) están intercambiados respecto al diagrama. Conviene resolverlo al implementar el renderizado (doc 005), cuando un nombre equivocado se traducirá en flechas y clics que mueven a la casilla equivocada. El SVG de arriba usa los nombres geométricamente correctos.

## Distancia entre casillas

```rust
pub fn distancia_a(&self, destino: &HexCoord) -> u32 {
    let dq = (self.q - destino.q).abs();
    let dr = (self.r - destino.r).abs();
    let ds = (self.s - destino.s).abs();
    dq.max(dr).max(ds) as u32
}
```

- Es el **mínimo número de pasos** entre dos casillas (distancia de camino, no euclídea).
- Ejemplos: `(0,0,0) → (2,-1)` son 2 pasos; `(0,0,0) → (5,-5,0)` son 5 (a lo largo del eje q).
- Con esto se calculan rangos de ataque, anillos de alcance y heurísticas del futuro A*.

## Coordenadas axiales (la forma compacta)

Como `s = −(q+r)`, en la práctica solo se usan `q` y `r` (**coordenadas axiales**). El código guarda las tres de todas formas para que las fórmulas de distancia y vecinos sean simétricas y baratas. El mapeo a pantalla con hexágonos pointy-top y tamaño `t` (lado del hexágono en píxeles) es:

```text
x = t · √3 · (q + r/2)
y = t · (3/2) · r
```

Es la fórmula "hex → píxel" que aparece en la doc 005; su inversa (píxel → hex, para clics) se hace con **redondeo cúbico**: dividir por el tamaño, redondear cada componente y corregir la que más se desvió, para no romper nunca `q + r + s = 0` (doc 006). De dónde salen geométricamente los factores `√3` y `3/2` (el hexágono pointy-top y sus triángulos equiláteros) lo explica [geometria-del-hexagono.md](geometria-del-hexagono.md).

## El tablero: un `HashMap`, no una matriz

```rust
pub struct TableroTactico {
    pub casillas: HashMap<HexCoord, TipoTerreno>,
}
```

- Solo se almacenan **casillas que existen**: admite mapas irregulares, islas o cuevas sin reservar una matriz gigante vacía.
- "¿Existe esta casilla?" y "¿qué terreno tiene?" son `O(1)`.
- Con `HexCoord` derivando `Hash + Eq`, la coordenada es la clave directamente (hay un test que lo asegura: `coordenadas_iguales_funcionan_como_clave_de_hashmap`).
- `TipoTerreno` (`Llanura`, `Bosque`, `Montaña`, `Casa`) es el punto de enganche de los bonos de terreno de la doc 014 y del coste de movimiento del pathfinding (doc 020).

## Enlaces

- Código: `src/hex_grid.rs`
- Tests de la aritmética: [batería-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md)
- Docs del proyecto: 002 (lógica hexagonal), 005 (renderizado), 006 (mouse picking) en `doc/Parte1-Esqueleto/`
