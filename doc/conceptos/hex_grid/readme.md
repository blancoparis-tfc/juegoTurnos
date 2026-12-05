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

## `a_pixel`: hex → píxel

El único puente entre la aritmética y el motor gráfico (paso 005): lleva `(q, r)` al centro de la casilla en pantalla.

```rust
x = radio * sqrt_3 * (q + r / 2.0)   // radio * 1.732 * ...
y = -radio * 1.5 * r
```

![geometría de a_pixel: ancho raíz3·R, alto 2·R y filas escalonadas 1.5·R](assets/readme/a-pixel.svg)

Los factores no son magia: en un hexágono **pointy-top** de circunradio `R` (centro a vértice, el mismo radio que se pasa a `RegularPolygon`), el ancho mide `√3·R` —de ahí el `√3`— y cada fila baja `1.5·R` y se desfaza media columna —de ahí el `1.5` y el término `r/2`. El signo `−` de `y` existe porque el eje Y de Bevy apunta hacia arriba, así que crecer `r` baja la casilla. La fórmula general y su deduccion están en [tablero-hexagonal.md](tablero-hexagonal.md).

La proyección es **lineal** (`a.a_pixel(R) + b.a_pixel(R) == (a + b).a_pixel(R)`) y **proporcional al radio**: se puede sumar desplazamientos cúbicos y proyectar al final (rutas 021, minimapa 044), y cambiar el radio solo hace zoom (losetas Kenney de circunradio 70 px, doc 048). Su **fórmula inversa** —píxel → hex con redondeo cúbico, paso 006— se explica en [redondeo-cubico-y-picking.md](redondeo-cubico-y-picking.md) y ya está implementada en `src/hex_grid.rs` como `desde_pixel` (+ la privada `redondeo_cubico`), con su bloque de tests en [bateria-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md). El puente ventana → mundo del *mouse picking* también existe ya (`viewport_to_world_2d` en `render_system::detectar_clic_tablero`, testeado en el bloque 3 de la [batería de `render_system`](../../tests/bateria-tests-render-system.md)); lo que falta ahora es la cámara de la app (paso 024) y enganchar los sistemas en `main.rs`.

De la propia fórmula sale una restricción útil: cada `y` es un múltiplo exacto de `1.5·radio`, así que hay valores que **nunca** corresponden al centro de un hex —es el motivo de que el `Transform` centinela de los tests use `999.0` (ver [el centinela imposible](../ecs/el-centinela-imposible.md)).

## Terreno: `TipoTerreno` y `TableroTactico`

El mapa no es una matriz: es un `HashMap<HexCoord, TipoTerreno>` que solo guarda las casillas que existen (mapas irregulares, islas, cuevas), con consultas `O(1)` y la coordenada como clave directa gracias a `#[derive(Hash, Eq)]`.

![tablero hashmap](assets/readme/tablero-hashmap.svg)

## Capas Z y orden de dibujo

La aritmética hexagonal decide **dónde** cae cada cosa en pantalla; el eje Z del `Transform` decide **qué se ve por encima**. En 2D Bevy no ordena por profundidad como en 3D: con cámara ortográfica y sin sorting por distancia, dos sprites que se solapan ganan por su `translation.z` mayor — así que el Z es un carril reservado, no un número libre. Los documentos de la Parte 1 fijan tres carriles y el código ya los usa:

| Carril | Quién lo ocupa | Referencia |
|---|---|---|
| **Z = 0.0** | mallas del terreno (el «suelo») | 005; `render_system.rs` (`from_xyz(x, y, 0.0)`) |
| **Z = 5.0** | indicadores: anillos cian/rojos de rango | 008/010 — el hueco se dejó a propósito en 005 («deja libre el espacio intermedio») |
| **Z = 10.0** | fichas de unidad | 005; `sincronizar_visuales_unidades` fija Z = 10 en cada recolocación |

La jerarquía canónica completa (añade velo de niebla 2.0, barras de vida 1.0/2.0, previsualización de ruta 6.0 y textos flotantes 20.0) es propiedad del [GDD 01 §Capas Z](../../gdd/01-tablero-y-mundo.md), con su diagrama `assets/01-tablero/capas-z.svg` — aquí no se duplica. Lo que sí es de esta casa: **ningún sistema debe elegir un Z sobre la marcha**. Los números «redondos» con huecos de 5 existen para que los pasos futuros (021 de ruta, 025 de textos, 043 de niebla) encajen sin renumerar nada, igual que las coordenadas cúbicas dejan hexes libres entre bloques. Y un detalle que roza [el centinela imposible](../ecs/el-centinela-imposible.md): el `Transform` centinela de spawn usa `Z = 999.0`, que no es un carril — si una unidad se quedara en él, saldría por encima de todo, y esa es parte de la señal de alarma de un Z imposible.

## Documentación de esta carpeta

| Documento | De qué trata |
|---|---|
| [geometria-del-hexagono.md](geometria-del-hexagono.md) | La pieza suelta: anatomía del hexágono pointy-top (ángulos, lado = R, apotema) y pointy vs flat |
| [redondeo-cubico-y-picking.md](redondeo-cubico-y-picking.md) | La **fórmula inversa** de `a_pixel` (píxel → hex): coordenadas fraccionarias, la inversa como matriz, `cube_round` y por qué redondear suelto rompe el invariante; ida y vuelta y empates en los vértices (paso 006) |
| [discos-y-anillos-de-rango.md](discos-y-anillos-de-rango.md) | Disco (distancia ≤ N) vs anillo (= N): conteos, generación con bounding box cúbico y recorte por mapa (pasos 008/013) |
| [tablero-hexagonal.md](tablero-hexagonal.md) | Guía general: hexágonos pointy-top, ejes, coordenadas axiales y conversión a pantalla |
| [explicacion_tablero_hexagonal.md](explicacion_tablero_hexagonal.md) | El tablero y el invariante cúbico en detalle |
| [desigualdadTriangular.md](desigualdadTriangular.md) | Por qué la distancia cúbica es una métrica (ruta óptima vs. rodeo) |
| [derivaAcumulativa.md](derivaAcumulativa.md) | El problema de deriva de las coordenadas Offset frente a las cúbicas |
| [../../tests/bateria-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md) | La batería de tests de esta aritmética, con diagramas test a test |
