# hex_grid — la aritmética del tablero

`src/hex_grid.rs` es la base matemática de Hex Tactics: coordenadas cúbicas `(q, r, s)` sobre una retícula de hexágonos pointy-top. Todo lo demás del juego (mover, medir rangos, pinchar con el ratón, almacenar el mapa) consume este módulo. No hay trigonometría: mover es **sumar vectores** y medir es **tomar máximos**.

![hex_grid como base compartida](assets/readme/proposito.svg)

## `HexCoord` y el invariante `q + r + s = 0`

Las tres componentes no son independientes: `new(q, r)` calcula siempre `s = -(q + r)`, así que ninguna coordenada puede contradecir el invariante. Es la propiedad que sostiene distancias y vecinos; los tests la verifican en toda una rejilla.

![constructor y ejes](assets/readme/invariante-constructores.svg)

## `distancia_a`: pasos mínimos = máximo de las diferencias

```rust
dq.max(dr).max(ds)   // |q1-q2|, |r1-r2|, |s1-s2|
```

Es la distancia de camino (el mínimo de pasos entre casillas), simétrica y con desigualdad triangular: una métrica real, apta para anillos de alcance y para la heurística del futuro A*.

![distancia por máximo](assets/readme/distancia-max.svg)

## `obtener_vecino` y `VECINOS_DIRECCIONALES`

Seis vectores fijos, uno por dirección (0–5). `obtener_vecino(d)` devuelve la casilla vecina sumando el vector `d`, con el índice normalizado `% 6`. Las parejas `d` y `d+3` son opuestas exactas (ida y vuelta al origen).

![tabla de vecinos](assets/readme/tabla-vecinos.svg)

## Operador `+`

`HexCoord` suma componente a componente. Como cada vector de la tabla cumple también `q+r+s = 0`, sumar desplazamientos **conserva el invariante**: los movimientos se pueden encadenar sin recomprobar nada.

![suma de vector](assets/readme/suma-vector.svg)

## Terreno: `TipoTerreno` y `TableroTactico`

El mapa no es una matriz: es un `HashMap<HexCoord, TipoTerreno>` que solo guarda las casillas que existen (mapas irregulares, islas, cuevas), con consultas `O(1)` y la coordenada como clave directa gracias a `#[derive(Hash, Eq)]`.

![tablero hashmap](assets/readme/tablero-hashmap.svg)

## Documentación de esta carpeta

| Documento | De qué trata |
|---|---|
| [tablero-hexagonal.md](tablero-hexagonal.md) | Guía general: hexágonos pointy-top, ejes, coordenadas axiales y conversión a pantalla |
| [explicacion_tablero_hexagonal.md](explicacion_tablero_hexagonal.md) | El tablero y el invariante cúbico en detalle |
| [desigualdadTriangular.md](desigualdadTriangular.md) | Por qué la distancia cúbica es una métrica (ruta óptima vs. rodeo) |
| [derivaAcumulativa.md](derivaAcumulativa.md) | El problema de deriva de las coordenadas Offset frente a las cúbicas |
| [../../tests/bateria-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md) | La batería de tests de esta aritmética, con diagramas test a test |
