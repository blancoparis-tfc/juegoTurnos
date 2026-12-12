# Plan 072 — Batería de tests de `pathfinding_system.rs` (+ documento y SVGs)

> Fecha: 2026-12-12 · Estado: ✅ completado · Petición del humano: crear un conjunto completo de
> tests para `src/pathfinding_system.rs`, su documento de batería
> (`doc/tests/bateria-tests-pathfinding-system.md`) y los SVG correspondientes.
> Decisiones confirmadas por el humano (2026-12-12): alcance **tests + doc + SVG**; test 18
> (oráculo Dijkstra) **incluido**; color de Casa en SVG **ámbar `#f59e0b`**; carpeta de concepto
> A\* **fuera** de este plan.

## Contexto verificado (2026-12-12)

- `src/pathfinding_system.rs` (WIP del humano, `mod pathfinding_system;` ya en `main.rs`) tiene
  dos funciones públicas y ningún test; `cargo check` en verde:
  - `obtener_coste_movimiento(terreno, clima) -> Option<u32>` — coincide con la tabla del GDD
    (`doc/gdd/01-tablero-y-mundo.md`): Llanura 1 · Bosque 2 (3 con lluvia) · Montaña 2 · Casa 1 ·
    Agua `None`.
  - `calcular_ruta_hexagonal(inicio, destino, &TableroTactico, &EntornoBatalla, &HashSet) ->
    Option<(Vec<HexCoord>, u32)>` — A\* (`pathfinding::prelude::astar`) con guard de destino.
- Semántica de `astar` 4.17.0 (docs.rs): la ruta devuelta **incluye inicio y destino**; costes
  ≥ 0; heurística admisible (`distancia_a` ≤ coste real porque el paso mínimo cuesta 1);
  desempate por mayor coste desde el inicio → los tests afirman **coste y validez**, nunca la
  ruta exacta cuando hay empates.
- Tests **sin `App` de Bevy**: `TableroTactico` y `EntornoBatalla` tienen `Default` y campos `pub`;
  `TipoTerreno` (5 variantes) es `Copy/Eq/Hash/Debug`. Estilo `hex_grid::tests`.
- `doc/tests/verificar-1a1.py` no conoce esta batería (hay que registrarla en `BATERIAS`; la
  figura de leyenda irá a `EXENTAS`).
- Mapa de arquitectura ECS: sin cambios (los tests no añaden `derive` ni registros; las dos
  funciones no son sistemas Bevy). Confirmado al día en el plan 071.

## Tareas

- [x] **T1.** `#[cfg(test)] mod tests` en `src/pathfinding_system.rs`: helpers (`tablero`,
  `disco`, `entorno`, `ocupadas`, `coste_optimo` oráculo Dijkstra denso) + 18 tests en 4 bloques: — 2026-12-12
  *(detalle de los bloques:)*
  - **B1 costes** (6): llanura/casa/montaña = constantes en los 3 climas; bosque 2 sin lluvia
    (Despejado y Niebla) y 3 con Lluvia; agua `None`.
  - **B2 rutas básicas** (4): directa `(0,0)→(3,0)` coste 3; la ruta incluye inicio y destino;
    el coste cuenta entradas y **excluye** la casilla de salida; `inicio==destino` → coste 0
    (verificar al ejecutar qué devuelve `astar`).
  - **B3 obstáculos** (5): rodea agua; rodea ocupadas; destino cercado de agua → `None`;
    destino ocupado → `None` (guard); destino fuera del tablero → `None` (guard).
  - **B4 optimalidad** (3): minimiza coste y no pasos (lluvia: bosque 3 PA vs rodeo 1+1+1);
    barrido de validez (adyacencia, en tablero, sin ocupadas/agua); coste A\* == oráculo Dijkstra
    (incluyendo acuerdos en `None`).
- [x] **T2.** `cargo test pathfinding_system::tests` en verde (**18/18**, 0 fallidos). Si un test
  destapa un bug del WIP, parar y avisar al humano (no arreglar en silencio). Ninguno lo destapó:
  la tabla de coste coincide con el GDD y `astar` devuelve `Some(([p], 0))` cuando
  `inicio == destino` (duda del test 10 resuelta). — 2026-12-12
- [x] **T3.** `doc/tests/bateria-tests-pathfinding-system.md`: intro, «Cómo ejecutarlos»,
  «Decisiones de diseño», bloques 1–4 con tabla (Test · Qué comprueba · Por qué importa · Figura)
  y una figura + caption por test, «Qué NO cubre todavía», «Relación con el resto del proyecto»
  (enlazar doc 020, GDD 07/01, batería de `hex_grid` y el SVG del GDD sin redibujarlo). — 2026-12-12
- [x] **T4.** 18 SVGs `doc/tests/bateria-tests/pathfinding-*.svg` (una figura por test) +
  `pathfinding-leyenda-terrenos.svg` (figura de bloque, exenta de 1:1). House style: fondo
  `#0f172a` rx 12, hex pointy-top radio 15 (`x = 26·(q + r/2)`, `y = −22.5·r`), colores de
  terreno del SVG del GDD (Llanura `#59b859`, Bosque `#26733a`, Montaña `#8c8c99`, Agua
  `#2e7ad9`) + Casa `#f59e0b`; ruta cian `#38bdf8`; inicio cian / destino verde `#4ade80`;
  obstacle con ✗ rojo `#f87171`; caja «ASERCIONES» + pie «test: …» + «pathfinding_system.rs ·
  bloque N». — 2026-12-12
- [x] **T5.** `doc/tests/verificar-1a1.py`: `"doc/tests/bateria-tests-pathfinding-system.md":
  "pathfinding_system"` en `BATERIAS` y la leyenda en `EXENTAS`. — 2026-12-12
- [x] **T6.** `python doc/tests/verificar-1a1.py` → «1:1 EN VERDE» (18 tests = 18 filas = 18
  figuras; 232 figuras en la carpeta). — 2026-12-12
- [x] **T7.** `python doc/tests/medir-svg.py doc/tests/bateria-tests`: los 19 SVG nuevos miden
  OK. Los desbordes/solapes que reporta el script son preexistentes en otras baterías
  (`juego-*`, `main-*`, `render-*`, `save-*`), ajenas a este plan. — 2026-12-12
- [x] **T8.** Cada SVG nuevo parsea como XML y tiene `viewBox` (19/19). — 2026-12-12
- [x] **T9.** Revisión visual en navegador (4 galerías + reverificación): sin recortes, solapes
  ni tofu. Corregido `pathfinding-inicio-igual-destino.svg`, que dibujaba un disco de radio 1
  cuando el test usa `disco(2)` (ahora dibuja los 19 hexes). — 2026-12-12
- [x] **T10.** `cargo check --features bevy/dynamic_linking` en verde (12 avisos preexistentes
  de WIP dead code; ninguno del módulo de tests, que es `cfg(test)`). — 2026-12-12
- [x] **T11.** `TODO.md`: sin cambios (el módulo es WIP sin commitear del humano; se actualizará
  cuando se cierre). Mapa de arquitectura ECS: sin cambios (ver contexto). — 2026-12-12
- [x] **T12.** Firmar las casillas de este plan con fecha. **Sin commit** salvo petición del
  humano. — 2026-12-12

## Notas

- No se refactorizan las dos funciones públicas del WIP; solo se añade el módulo de tests.
- Colores y números canónicos de diseño viven en el GDD; la batería fotografía el código actual.