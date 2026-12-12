# Plan 073 — Tests de `sistema_movimiento_tactico` tras el rewire A* (doc 020)

> Fecha: 2026-12-12 · Estado: ✅ completado (2026-12-12) · Petición del humano: actualizar y crear tests de
> `sistema_movimiento_tactico` teniendo en cuenta los cambios ya hechos en el WIP (el CASO B
> pasó de «paso a paso» a ruta A* de un clic con `calcular_ruta_hexagonal`).
> Decisiones propuestas en el borrador y aceptadas al ejecutar: renombrar el test fallido en
> vez de borrarlo; no tocar GDD (el 02 ya anticipa el A*); el «salto» sin animación
> intermedia se fija tal cual; limpieza cosmética del WIP sí (T1). **Sin commit** salvo
> petición del humano.

## Contexto verificado (2026-12-12, greps + `cargo test` + `git diff`)

- **El cambio del WIP** (`src/game_systems.rs`, sin commitear): el CASO B de
  `sistema_movimiento_tactico` (destino vacío) pasa de «paso a paso» (`distancia != 1` → ⚠️,
  coste 1 PA) a **ruta A* de un clic** con `calcular_ruta_hexagonal` (módulo nuevo
  `pathfinding_system`, batería hecha en el plan 072):
  - acumula `ocupadas` = posiciones de todas las unidades salvo la activa;
  - `Some((ruta, coste))` y `pa.actuales >= coste` → la activa **salta al destino**
    (`posicion.0 = destino`), `pa.actuales -= coste`, log 🧭 «Ruta A* ejecutada (N pasos)…»;
  - `Some` pero `pa < coste` → log 🚫 «Ruta válida (X PA necesarios), pero solo tienes Y PA.»,
    **sin mover**;
  - `None` → log ⛔ «No existe ningún camino posible hacia …», sin mover.
  - Los guards 1–3 (cola, destino en `TableroTactico`, activa con posición), el CASO A
    (enemigo → ataque por alcance) y el CASO C (aliado → 🛡️) **no cambian**.
- **Artefactos del WIP a limpiar** (cosmética, sin lógica): comentario doc de la firma
  (`game_systems.rs:134-136`) que aún describe el CASO B viejo («el caminar sigue siendo
  paso a paso… distancia == 1»); comentario fusionado en la línea 248 (dos `//` pegados);
  bloque vacío suelto `{}` en la línea 257.
- **Ground truth de tests** (`cargo test game_systems::tests`): 38 pasan, **falla exactamente
  uno**: `destino_no_adyacente_se_descarta` (assert en `game_systems.rs:858`) — hoy la orden a
  distancia 2 **sí mueve** (coste 2 PA en llanura). El resto sigue válido (`movimiento_gasta_…`
  coste 1, `movimiento_sin_puntos_no_actua` rama 🚫, `la_noche_no_toca_el_caminar`,
  `solo_se_mueve_la_unidad_activa_de_la_cola`, `destino_fuera_del_tablero_no_mueve_ni_gasta_pa`…):
  el vecino sigue costando 1 PA y las puertas vieyas caen en las ramas nuevas.
- **Andamiaje de tests existente** (`game_systems::tests`): `app_base()` (4 recursos + 5
  mensajes), `OrdenPendiente`/`emisor_orden`, `con_casilla` (inserta **solo Llanura**),
  `perfil`/`perfil_con_rango`, espía `AtaquesDetectados` en `app_movimiento()`. Los tests
  montan App con `MinimalPlugins` (nunca `DefaultPlugins`); `ClimaActual` ya está importado.
- **Detalle clave para los tests nuevos**: `con_casilla` registra casillas sueltas; el A*
  considera **fuera de tablero** lo no registrado, así que una ruta de varios pasos exige
  registrar **toda la cadena** de casillas (o helper nuevo con terreno variable).
- **Docs que quedan desfasados por el rewire**: `doc/tests/bateria-tests-game-systems.md`
  (cabecera «distancia 1 para caminar», fila `destino_no_adyacente_se_descarta`, bloques 2/8/9
  y «Qué NO cubre»); el GDD **ya anticipa** el cambio (`doc/gdd/02-turnos.md:26`: «(020 amplía
  luego el paso a paso a rutas A* de un clic con coste por terreno…)»), así que no requiere
  edición de contrato; `doc/gdd/03-combate.md:21` habla de los **anillos de render** (vecinas),
  no del caminar: fuera de alcance.
- Mapa de arquitectura ECS: sin `derive`/registros nuevos (el sistema ya existía y estaba
  registrado en `main.rs`); los greps del pie de `doc/arquitectura/readme.md` deben seguir
  cuadrando (verificar en T7, no editar).

## Tests del bloque 10 propuestos

| # | Test | Escenario | Aserciones clave |
|---|---|---|---|
| 0 (renombrado) | `destino_no_adyacente_se_recorre_con_astar` | cadena `(0,0)→(1,0)→(2,0)` Llanura, PA 4 | pos == destino; PA 4→2 |
| 1 | `movimiento_a_distancia_varias_casillas_gasta_coste_total` | cadena `(0,0)→(1,0)→(2,0)→(3,0)` Llanura, PA 5 | pos == destino; PA 5→2 (coste 3 = 3 entradas); salto de un clic |
| 2 | `movimiento_cobra_el_terreno_y_el_clima` | `(0,0)` Llanura + `(1,0)` Bosque + `(2,0)` Llanura; PA 5 | con **Lluvia** PA 5→1 (3+1); con Despejado PA 5→2 (2+1) — dos Apps |
| 3 | `pa_insuficientes_para_la_ruta_no_mueve` | `(0,0)→(1,0)` Llanura + `(2,0)` Montaña (coste 1+2=3), PA 2 | pos == origen; PA sigue a 2 (rama 🚫) |
| 4 | `destino_inalcanzable_no_mueve` | `(0,0)` y `(3,-3)` aislada en el tablero | pos == origen; PA intactos (rama ⛔) |
| 5 | `aliado_en_corredor_unico_aborta_con_none` | cadena Llanura + Agua en `(1,-1)`/`(2,-1)`; aliado en `(1,0)` | pos == origen; PA intactos (la ocupada convierte el camino en ⛔) |
| 6 | `rodeo_por_llanura_consume_mas_pa` | mismo tablero pero `(1,-1)`/`(2,-1)` Llanura y aliado en `(1,0)`; PA 3 | pos == destino; PA 3→0 (rodeo 1+1+1 = 3 > directo 2) |
| 7 | `orden_a_la_propia_casilla_no_cobra_nada` | destino == posición de la activa (CASO B, `inicio==destino`) | pos == origen; PA intactos (coste 0; el `else-if` del ocupante excluye a la activa) |

Cada test necesita su figura `juego-<nombre>.svg` (house style de `bateria-tests/`): **7
figuras nuevas + 1 renombrada/repintada = 8 SVG** (T6).

## Tareas

- [x] **T1.** Limpieza cosmética del WIP en `src/game_systems.rs`: reescribir el comentario doc
  del CASO B (líneas 134-136) describiendo la ruta A* con coste por terreno y las ramas
  🧭/🚫/️; separar el comentario fusionado de la línea 248; borrar el `{}` suelto de la 257.
  Sin tocar lógica ni mensajes. — 2026-12-12
- [x] **T2.** Renombrar y rehacer `destino_no_adyacente_se_descarta` →
  `destino_no_adyacente_se_recorre_con_astar` (registra la cadena completa; afirma destino y
  PA 4→2). Añadir helper `con_casilla_terreno`. — 2026-12-12
- [x] **T3.** Escribir los 7 tests del bloque 10 (tabla de arriba) en `game_systems::tests`.
  Nota: la fila 3 usa Llanura+Montaña (coste 3) porque una cadena de 2 entradas de llanura
  costaría 2 y con PA 2 movería (diseño del test corregido al ejecutar). — 2026-12-12
- [x] **T4.** `cargo test` completo en verde: **233 passed, 0 failed** (46 en `game_systems`,
  18 en `pathfinding_system`). Ningún test destapó bug del WIP: el CASO B nuevo se comporta
  como documenta el doc 020. — 2026-12-12
- [x] **T5.** Actualizar `doc/tests/bateria-tests-game-systems.md`: cabecera (46 tests, CASO B
  con ruta A*), fila renombrada (ahora en el bloque 10), nueva sección «Bloque 10 — Movimiento A*
  de un clic (doc 020, plan 073)» con su tabla y 8 captions, bloques 2/8/9 reescritos, «Qué NO
  cubre todavía» y «Relación con el resto» enlazan la batería de `pathfinding_system` y el doc
  020; fila del helper `con_casilla_terreno` en las decisiones de andamiaje. — 2026-12-12
- [x] **T6.** Figuras: `git mv` de la figura renombrada + repintada con el generador y 7 SVG
  nuevos en `doc/tests/bateria-tests/` (8 en total); `verificar-1a1.py` → **1:1 EN VERDE** (233
  citas), `medir-svg.py` sin desbordes en los 8, 8/8 parsean XML con `viewBox`, revisión visual
  en navegador (2 galerías, sin recortes ni glifos tofu). — 2026-12-12
- [x] **T7.** Greps del mapa de arquitectura: 45 derives y registros de `main.rs` sin cambios
  (el sistema ya existía y estaba registrado) — el mapa queda al día, sin edición. `TODO.md`:
  sigue marcando 020 como pendiente (líneas de IA/pathfinding pendiente); se toca cuando el
  humano commitee el WIP (mismo criterio que el plan 072). — 2026-12-12
- [x] **T8.** `cargo check --features bevy/dynamic_linking` en verde (7 warnings preexistentes,
  sin errores); `cargo test` **233/233** en verde; plan firmado — **sin commit** salvo petición
  del humano. — 2026-12-12

## Notas

- Los números canónicos de coste (Llanura 1 · Bosque 2/3 · Montaña 2 · Casa 1 · Agua `None`)
  viven en el GDD 01 y ya los fija la batería de `pathfinding_system`; aquí solo se prueba su
  **integración** en el sistema de turnos.
- El «salto» del movimiento (la unidad aparece en el destino, sin animar pasos) es la decisión
  de diseño actual del WIP; los tests la fijan tal cual. Si el humano quiere animación
  intermedia (doc 042), eso es otro plan.
- `EventoOrdenMovimiento` sigue naciendo en `detectar_clic_tablero` (batería de `render_system`);
  este plan no toca render.