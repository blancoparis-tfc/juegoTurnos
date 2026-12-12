# Batería de tests de `pathfinding_system.rs`

Explicación de los 18 tests unitarios del módulo `pathfinding_system::tests` (en `src/pathfinding_system.rs`). Cubren las dos funciones públicas del motor de navegación: `obtener_coste_movimiento` (la tabla de coste en PA de entrar en una casilla según terreno y clima) y `calcular_ruta_hexagonal` (el A\* del crate `pathfinding` 4.17.0 que calcula la ruta óptima rodeando obstáculos, tropas y agua). Son la fotografía del WIP del paso [020](../Parte2-motor-ia/020-Algoritmo-pathfinding.md); las reglas de diseño viven en el [GDD 07](../gdd/07-ia-enemiga.md) y la tabla de costes canónica en el [GDD 01](../gdd/01-tablero-y-mundo.md).

> La teoría general de A\* (f = g + h, conjuntos open/closed, admisibilidad de la heurística) ya está ilustrada en [ruta-a-estrella.svg](../gdd/assets/07-ia/ruta-a-estrella.svg) del GDD; aquí no se redibuja: cada figura de esta batería dibuja **la aserción de su test**.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test pathfinding_system::tests            # toda la batería (18 tests)
cargo test pathfinding_system::tests::coste     # los 6 del bloque 1 (tabla de costes)
cargo test pathfinding_system::tests::rodea     # los 2 de rodeo del bloque 3
cargo test pathfinding_system::tests::coincide  # el test del oráculo Dijkstra
```

## Decisiones de diseño

- **Tests inline (`#[cfg(test)] mod tests` dentro del archivo)**: `hex_tactics` es un crate binario y Rust no permite tests de integración contra un binario; además así los helpers (`tablero`, `disco`, `entorno`, `ocupadas`, `coste_optimo`) conviven con el código que prueban.
- **Sin `App` de Bevy**: a diferencia de las baterías de `game_systems` o `render_system`, aquí no hace falta montar `MinimalPlugins` — `TableroTactico` y `EntornoBatalla` se construyen a mano (ambos tienen `Default` y campos `pub`) y `astar` solo exige `HexCoord: Eq + Hash + Clone`, que ya deriva. Estilo [hex_grid::tests](bateria-tests-hex-grid.md).
- **El `HashMap` del tablero es el de Bevy**: `TableroTactico.casillas` usa `bevy::platform::collections::HashMap` (`game_systems.rs:5`), no el de `std`; los helpers de test construyen ese mismo tipo.
- **Coste ≠ número de pasos**: A\* busca la ruta más *barata* en PA, no la más corta en hexes. El bloque 4 lo fija con el test del bosque embarrado (3 PA el directo vs 1+1+1 el rodeo) y con el oráculo Dijkstra.
- **No se fija la ruta exacta cuando hay empates**: el desempate de `astar` («los nodos con `f` igual se expanden por mayor coste desde el inicio», docs.rs 4.17.0) es detalle de implementación. Los tests afirman **coste** y **validez** (adyacencia, en tablero, sin ocupadas ni agua); la ruta exacta solo se afirma en tablas de 4–5 casillas donde el camino es único.
- **Oráculo independiente**: `coincide_con_el_optimo_por_dijkstra` compara el coste de A\* contra un Dijkstra denso escrito en el test (barrido lineal del mínimo, sin compartir código salvo la tabla de costes y los vecinos). Misma idea que el oráculo de fuerza bruta del bloque 8 de la [batería de `hex_grid`](bateria-tests-hex-grid.md).
- **Heurística admisible**: `distancia_a` (distancia hexagonal exacta) nunca sobrestima porque el coste mínimo por paso es 1 PA (llanura/casa) — por eso A\* devuelve el óptimo. Si algún día el paso mínimo dejara de ser 1, la heurística podría volverse inadmisible y el test del oráculo lo destaparía.
- **El coste cuenta entradas, no la casilla de salida**: el terreno bajo la unidad que ya está ahí no se paga (test 9 del bloque 2).
- **Números del GDD**: la tabla probada (Llanura 1 · Bosque 2, 3 con lluvia · Montaña 2 · Casa 1 · Agua `None`) es la del [GDD 01](../gdd/01-tablero-y-mundo.md); la renta de Casa (10 Oro/ronda) es economía y no se prueba aquí.

## Bloque 1 — Tabla de costes (`obtener_coste_movimiento`)

Seis tests que fijan la tabla completa terreno × clima, incluyendo que **la niebla no altera el movimiento** (solo el bosque + lluvia cambia: 2 → 3 PA) y que el agua es `None` (infranqueable, el A\* la filtra como vecino no expandible).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `coste_llanura_es_uno_en_todo_clima` | Llanura → `Some(1)` con Despejado, Niebla y Lluvia | La llanura es el paso más barato: fija que el coste mínimo por paso es 1, la propiedad que hace **admisible** la heurística `distancia_a`. | [pathfinding-coste-llanura.svg](bateria-tests/pathfinding-coste-llanura.svg) |
| `coste_casa_es_uno_en_todo_clima` | Casa → `Some(1)` con los 3 climas | El brazo `Casa` (WIP del 020) debe existir y costar lo que dice el GDD 01; si se olvidara, el `match` no compilaría (E0004) o costaría mal. | [pathfinding-coste-casa.svg](bateria-tests/pathfinding-coste-casa.svg) |
| `coste_bosque_sin_lluvia_es_dos` | Bosque → `Some(2)` con Despejado **y** Niebla | Fija que la niebla NO embarra el bosque: solo la lluvia cambia su coste (la niebla afecta a rango/combate, en `environment_system`). | [pathfinding-coste-bosque-sin-lluvia.svg](bateria-tests/pathfinding-coste-bosque-sin-lluvia.svg) |
| `coste_bosque_bajo_lluvia_es_tres` | Bosque → `Some(3)` con Lluvia | El barro: el único coste que depende del clima. Un `if` invertido pasaría desapercibido sin este test. | [pathfinding-coste-bosque-lluvia.svg](bateria-tests/pathfinding-coste-bosque-lluvia.svg) |
| `coste_montana_es_dos_en_todo_clima` | Montaña → `Some(2)` con los 3 climas | Escalar cuesta el doble que la llanura pero no cambia con el clima; su bono de +8 Defensa es combate (`environment_system`), no movimiento. | [pathfinding-coste-montana.svg](bateria-tests/pathfinding-coste-montana.svg) |
| `coste_agua_es_infranqueable` | Agua → `None` con los 3 climas | `None` es lo que el closure de vecinos del A\* convierte en «casilla no expandible»: sin este test, un `Some(0)` por error haría atravesar lagos. | [pathfinding-coste-agua.svg](bateria-tests/pathfinding-coste-agua.svg) |

![Llanura: 1 PA con los tres climas](bateria-tests/pathfinding-coste-llanura.svg)

*`coste_llanura_es_uno_en_todo_clima`: el barrido de los 3 climas sobre el mismo terreno. El «1 PA» constante es la base de la admisibilidad de la heurística.*

![Casa: 1 PA con los tres climas](bateria-tests/pathfinding-coste-casa.svg)

*`coste_casa_es_uno_en_todo_clima`: el brazo añadido en el WIP. Ámbar en la figura porque la casa es renta (10 Oro/ronda, economía); su coste de movimiento es 1 PA como la llanura.*

![Bosque sin lluvia: 2 PA despejado y con niebla](bateria-tests/pathfinding-coste-bosque-sin-lluvia.svg)

*`coste_bosque_sin_lluvia_es_dos`: la niebla no embarra — solo la lluvia cambia el coste del bosque.*

![Bosque bajo lluvia: 3 PA](bateria-tests/pathfinding-coste-bosque-lluvia.svg)

*`coste_bosque_bajo_lluvia_es_tres`: el barro, único coste dependiente del clima (2 → 3 PA).*

![Montaña: 2 PA con los tres climas](bateria-tests/pathfinding-coste-montana.svg)

*`coste_montana_es_dos_en_todo_clima`: escalar cuesta el doble que la llanura, con o sin clima.*

![Agua: None, infranqueable](bateria-tests/pathfinding-coste-agua.svg)

*`coste_agua_es_infranqueable`: `None` en los 3 climas — el A\* descarta el agua como vecino.*

## Bloque 2 — Rutas básicas (`calcular_ruta_hexagonal`)

El contrato de la función sobre tableros simples: forma de la ruta devuelta (inicio y destino incluidos, según documenta `astar`), qué se cobra (las entradas, no la casilla de salida) y el caso límite de ya estar en la meta.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `ruta_directa_en_llanura_cuesta_pasos` | `(0,0)→(3,0)` en línea recta de llanuras devuelve la ruta exacta de 4 nodos y coste 3 | Caso base del A\*: con solo 4 casillas en línea el camino es único, así que aquí sí se puede afirmar la ruta exacta (sin empates). | [pathfinding-ruta-directa-llanura.svg](bateria-tests/pathfinding-ruta-directa-llanura.svg) |
| `la_ruta_incluye_inicio_y_destino` | `ruta.first() == inicio`, `ruta.last() == destino` y `len == 3` en una ruta de 2 pasos | Contrato textual de `astar` («the returned path comprises both the start and end node»): el consumidor (007/020) cuenta `ruta.len() - 1` como pasos y pinta la previsualización desde el origen. | [pathfinding-ruta-incluye-inicio-destino.svg](bateria-tests/pathfinding-ruta-incluye-inicio-destino.svg) |
| `el_coste_cuenta_entradas_y_excluye_el_inicio` | Inicio sobre montaña (2 PA) + 2 pasos de llanura → coste 2, no 4 | El terreno de la casilla donde ya estás no se paga: solo las entradas. Si se cobrara el origen, cada movimiento costaría de más y la IA malbarataría PA. | [pathfinding-coste-excluye-inicio.svg](bateria-tests/pathfinding-coste-excluye-inicio.svg) |
| `inicio_igual_a_destino_es_coste_cero` | `p == destino` (en tablero y libre) → `Some((vec![p], 0))` | Camino trivial: clic en la propia casilla. Fija que `astar` comprueba `success` sobre el nodo de inicio y no exige ≥ 1 paso (verificado al ejecutar, plan 072). | [pathfinding-inicio-igual-destino.svg](bateria-tests/pathfinding-inicio-igual-destino.svg) |

![Ruta directa en llanura: 4 nodos, coste 3 PA](bateria-tests/pathfinding-ruta-directa-llanura.svg)

*`ruta_directa_en_llanura_cuesta_pasos`: la línea recta `(0,0)→(3,0)` es el único camino posible con esas 4 casillas; coste 3 = 3 entradas × 1 PA.*

![La ruta incluye inicio y destino](bateria-tests/pathfinding-ruta-incluye-inicio-destino.svg)

*`la_ruta_incluye_inicio_y_destino`: el círculo cian es el inicio y el verde el destino; ambos están dentro del `Vec` devuelto (más el intermedio): `len == 3`.*

![El coste excluye la casilla de salida](bateria-tests/pathfinding-coste-excluye-inicio.svg)

*`el_coste_cuenta_entradas_y_excluye_el_inicio`: la montaña bajo el inicio (2 PA) no se cobra; el total es 1 + 1 = 2 PA.*

![Inicio igual a destino: ruta trivial de coste 0](bateria-tests/pathfinding-inicio-igual-destino.svg)

*`inicio_igual_a_destino_es_coste_cero`: sobre el disco de radio 2, `p == destino` devuelve `[p]` con coste 0 — el camino trivial existe.*

## Bloque 3 — Obstáculos y abortos rápidos

Dos formas de obstáculo (terreno infranqueable y tropas ocupadas) más los tres cortes del guard de `calcular_ruta_hexagonal` antes de llamar a `astar`.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `rodea_un_agua_infranqueable` | Con un lago en el paso directo, la ruta lo esquiva por `(1,-1)` y `(2,-1)` (coste 3) y no contiene la casilla de agua | El «rodear obstáculos» del 020: el agua llega al A\* como coste `None` filtrado en el closure de vecinos. Se afirma coste y no-pisado, no la ruta exacta (hay empates de rodeo). | [pathfinding-rodea-agua.svg](bateria-tests/pathfinding-rodea-agua.svg) |
| `rodea_las_casillas_ocupadas` | Igual, pero el obstáculo es una unidad en el `HashSet` (casilla llanura y aun así se rodea) | Aliados y enemigos ocupan casillas: el `HashSet` de ocupadas es la otra mitad del «rodeo» del GDD 07. | [pathfinding-rodea-ocupadas.svg](bateria-tests/pathfinding-rodea-ocupadas.svg) |
| `destino_cercado_devuelve_none` | Destino con sus 6 vecinos en agua → `None` | El «⛔ No existe ningún camino posible» del consumidor: destino inalcanzable de verdad, no por guard. | [pathfinding-destino-cercado-none.svg](bateria-tests/pathfinding-destino-cercado-none.svg) |
| `destino_ocupado_aborta_con_none` | Destino ocupado → `None` **aunque exista ruta geométrica** | Ejercita el guard de las primeras líneas (no `astar`): nadie puede «moverse a» una casilla con otra unidad encima. | [pathfinding-destino-ocupado-none.svg](bateria-tests/pathfinding-destino-ocupado-none.svg) |
| `destino_fuera_del_tablero_aborta_con_none` | Destino inexistente en `TableroTactico.casillas` → `None` | El otro brazo del guard: clic en el vacío debe fallar rápido, sin explorar. | [pathfinding-destino-fuera-none.svg](bateria-tests/pathfinding-destino-fuera-none.svg) |

![Rodeo del agua infranqueable](bateria-tests/pathfinding-rodea-agua.svg)

*`rodea_un_agua_infranqueable`: el lago `(1,0)` corta la recta; la ruta cian lo esquiva por la fila de abajo — `(1,-1)` y `(2,-1)` — y vuelve al destino: 1+1+1 = 3 PA sin pisar agua.*

![Rodeo de casillas ocupadas](bateria-tests/pathfinding-rodea-ocupadas.svg)

*`rodea_las_casillas_ocupadas`: mismo esquema, pero el obstáculo es una unidad (círculo rojo) sobre llanura; la ruta la esquiva igual.*

![Destino cercado de agua: None](bateria-tests/pathfinding-destino-cercado-none.svg)

*`destino_cercado_devuelve_none`: el anillo de agua deja al destino incomunicado; ni siquiera el inicio a 3 hexes alcanza.*

![Destino ocupado: None aunque haya ruta](bateria-tests/pathfinding-destino-ocupado-none.svg)

*`destino_ocupado_aborta_con_none`: la recta existe pero `(2,0)` tiene una unidad encima — el guard corta antes de explorar.*

![Destino fuera del tablero: None](bateria-tests/pathfinding-destino-fuera-none.svg)

*`destino_fuera_del_tablero_aborta_con_none`: `(5,5)` no está en `casillas` — aborta rápido (dibujo esquemático, no a escala).*

## Bloque 4 — Decisión por coste, optimalidad y propiedades

El corazón matemático: A\* minimiza PA (no pasos), toda ruta devuelta es geométricamente válida, y su coste coincide con el óptimo real medido por un oráculo independiente.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `a_estrella_minimiza_coste_no_pasos` | Bajo lluvia, el directo por bosque (3+1 = 4 PA, 2 pasos) pierde contra el rodeo por llanuras (1+1+1 = 3 PA, 3 pasos); con despejado ambas valen 3 (empate) | Es LA promesa del 020: «A\* calcula la ruta más económica en energía, no solo la más corta». El mismo tablero con dos climas muestra que el clima cambia la ruta elegida sin cambiar el óptimo. | [pathfinding-minimiza-coste.svg](bateria-tests/pathfinding-minimiza-coste.svg) |
| `la_ruta_devuelta_es_adyacente_y_valida` | Barrido de los 5 pares alcanzables del tablero mixto: extremos correctos, hexes consecutivos a distancia 1, todos en tablero y ninguno ocupado/de agua | Validez geométrica de todo lo devuelto: un paso no adyacente rompería la animación (042) y la previsualización (021); pisar ocupadas/agua rompería las reglas. | [pathfinding-ruta-adyacente-valida.svg](bateria-tests/pathfinding-ruta-adyacente-valida.svg) |
| `coincide_con_el_optimo_por_dijkstra` | En los 7 pares del tablero mixto, el coste de A\* == el del oráculo Dijkstra del test (5, 2, 6, 3, 5 y `None`, `None`) | La mayor garantía de optimalidad: compara contra un algoritmo independiente (y de paso que los fallos también coinciden). Destaparía una heurística inadmisible o costes negativos por accidente. | [pathfinding-oracle-dijkstra.svg](bateria-tests/pathfinding-oracle-dijkstra.svg) |

![A* minimiza coste, no pasos](bateria-tests/pathfinding-minimiza-coste.svg)

*`a_estrella_minimiza_coste_no_pasos`: con lluvia el bosque de `(1,0)` cuesta 3 PA y el directo suma 4; el rodeo cian (3 pasos) cuesta 3 y gana. Con despejado el directo baja a 3 y empata.*

![Toda ruta devuelta es adyacente y válida](bateria-tests/pathfinding-ruta-adyacente-valida.svg)

*`la_ruta_devuelta_es_adyacente_y_valida`: el tablero mixto (disco de radio 2 con lago, bosque, montaña, casa y dos ocupadas) y una ruta de ejemplo del barrido; los 7 pares se comprueban con las mismas aserciones.*

![El coste de A* coincide con el oráculo Dijkstra](bateria-tests/pathfinding-oracle-dijkstra.svg)

*`coincide_con_el_optimo_por_dijkstra`: tabla de los 7 pares con su coste óptimo real; A\* y el oráculo acuerdan en los 7 (incluidos los dos `None`).*

> **El tablero mixto** (compartido por los tests 17 y 18): disco de radio 2 (19 casillas) de llanuras con `(1,0)` = Agua (lago), `(0,1)` = Bosque, `(-1,1)` = Montaña, `(2,-2)` = Casa, y ocupadas `(0,-1)` y `(-2,0)`, con clima Despejado. Los 7 pares y sus costes óptimos: `(2,0)→(-2,1)` = 5 · `(0,0)→(1,-2)` = 2 · `(0,2)→(0,-2)` = 6 · `(-1,1)→(2,-1)` = 3 · `(1,1)→(-1,-1)` = 5 · `(0,0)→(1,0)` = `None` (lago) · `(0,0)→(0,-1)` = `None` (ocupada).

![Leyenda de terrenos y marcadores de la batería](bateria-tests/pathfinding-leyenda-terrenos.svg)

Figura de bloque (no ocupa la columna «Figura» de ninguna tabla): los 5 terrenos con su color y coste de entrada, y los marcadores usados en todas las figuras de rutas (inicio, destino, unidad ocupante, ruta, obstacle).

## Qué NO cubre todavía

- **La ruta exacta entre óptimos empatados**: el tie-break de `astar` (mayor coste desde el inicio) es detalle de implementación; fijarlo ataría los tests a él. Se afirman coste y validez.
- **El presupuesto de PA**: los avisos del consumidor («🚫 Ruta válida (X PA necesarios), pero solo tienes Y PA» / «⛔ No existe ningún camino posible») viven en `sistema_movimiento_tactico` (`game_systems`, pasos 007/020); `calcular_ruta_hexagonal` solo devuelve el coste para que el consumidor lo compare.
- **La niebla y el movimiento**: solo Bosque+Lluvia cambia el coste (test 3 del bloque 1 lo fija por ambos lados); la niebla afecta a rango/combate y se prueba en la [batería de `environment_system`](bateria-tests-environment-system.md).
- **La integración completa**: clic → `EventoOrdenMovimiento` → ruta → descuento de PA (007/020/021) y la IA enemiga que consume el mismo motor (023) todavía no existen en `main.rs`; cuando lleguen, llevarán batería propia.
- **`inicio` fuera del tablero**: el guard solo comprueba el destino; si el inicio no existiera, `astar` exploraría igualmente desde esa casilla fantasma. Caso límite documentado, sin test a propósito (el consumidor siempre pasa la posición real de una unidad).
- **Desbordes `i32`/`u32` en mapas enormes**: fuera de alcance, como en la batería de `hex_grid`.
- **La renta de Casa** (10 Oro/ronda) es economía (`save_system`/`environment`), no movimiento; aquí solo se prueba su coste de entrada.

## Relación con el resto del proyecto

- [Doc 020](../Parte2-motor-ia/020-Algoritmo-pathfinding.md): el código canónico de estas dos funciones; esta batería fotografía su comportamiento actual (el WIP del humano, aún sin commitear; `mod pathfinding_system;` ya está en `main.rs`).
- [GDD 07](../gdd/07-ia-enemiga.md): las reglas (tabla de costes, ocupadas, heurística admisible, avisos de fallo) y su diagrama [ruta-a-estrella.svg](../gdd/assets/07-ia/ruta-a-estrella.svg) — la teoría A\* vive allí, no se redibuja.
- [GDD 01](../gdd/01-tablero-y-mundo.md): la tabla canónica de costes de movimiento (Llanura 1 · Bosque 2/3 · Montaña 2 · Casa 1 · Agua `None`) que el bloque 1 verifica contra el código.
- [Batería de `hex_grid`](bateria-tests-hex-grid.md): de ahí llegan la heurística (`distancia_a`, bloque 2 — su desigualdad triangular es la que garantiza la admisibilidad), los vecinos del closure de expansión (`obtener_todos_los_vecinos`, bloque 3) y las formas de `TipoTerreno`/`TableroTactico`. La teoría del tablero hexagonal en [conceptos/hex_grid](../conceptos/hex_grid/readme.md).
- Consumidores futuros: previsualización de rutas bajo el cursor (021), animación de desplazamiento (042) e IA enemiga (023) usarán `calcular_ruta_hexagonal`; cuando lleguen, sus baterías ejercitarán la integración.