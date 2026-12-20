# Plan 087 - Tests de las barras de vida (doc 026) en `render_system`

> Fecha: 2026-12-20 · Estado: **completado** (fases 0-5, — 2026-12-20) · Spec: [doc 026 — Barras de vida sobre las
> unidades](../../Parte2-motor-ia/026-BARRAS-DE-VIDA-SOBRE-LAS-UNIDADES.md) §1 (creación) ·
> GDD 03 «Barras de vida» (📝 parcial: el spawn existe, la actualización reactiva no)
> Origen: WIP del humano en `src/render_system.rs` (sin commitear) que implementa la §1 del doc
> 026 — componente `BarraVidaRelleno`, constantes `ANCHO_BARRA_VIDA`/`ALTO_BARRA_BIDA`, sistema
> `agregar_barras_vida_unidades` (hijo fondo + relleno proporcional con `Added<Unidad>`) y helper
> `obtener_color_salud` (semáforo verde >50 % / amarillo 25–50 % / rojo <25 %). El WIP **no
> compilaba** (falta `;` en la línea 441 e import espurio `pathfinding::num_traits::clamp`) y el
> sistema **no estaba registrado** en `main.rs`. Decisiones del humano: arreglo mínimo + tipetos,
> registro en `main.rs`, sync del mapa de arquitectura y convención completa de batería (doc +
> SVGs).

## Contexto verificado (2026-12-20)

- El doc 026 tiene **tres partes**: §1 creación (el WIP), §2 `actualizar_barras_vida`
  (`Changed<Estadisticas>` → escala/color/offset en vivo) y §3 registro de **ambos** en `main.rs`.
  Esta sesión cablea la §1 y la registra; la §2 queda como **deuda nueva** (deuda 17 del mapa):
  hoy la barra nace con el porcentaje correcto pero **no se encoge al recibir daño**.
- `Estadisticas` (`game_systems.rs:21`) lleva tres campos: `vida_actual`, `vida_maxima`,
  `velocidad` — los helpers de test construyen los tres.
- Las unidades del juego **sí** llevan `Estadisticas` (spawn en `configurar_escena` y
  `desplegar_desde_reserva`), así que la query del sistema cuadrará en la partida real.
- Regla 1:1 (`verificar-1a1.py`): cada test nuevo necesita su fila en
  `doc/tests/bateria-tests-render-system.md` y su figura `render-<slug>.svg` exclusiva.
- La batería de render dice «45 tests (de 250 totales del crate)»: el recuento del crate está
  obsoleto (hoy 312 + los 9 nuevos = **321**; la batería pasa a **54**). Se corrige al sync.
- Mapa de arquitectura: nace `BarraVidaRelleno` → greps del pie **53→54** líneas (16 Component
  propias); el sistema entra en la tabla 1 (28 sistemas: 5 Startup + **23** Update); las líneas
  citadas de `render_system.rs` en la tabla 1 se desfasaron con el WIP (+13 al inicio) y se
  resincronizan; deuda nueva 17 (`actualizar_barras_vida` sin implementar).
- GDD: la mecánica 026 sigue 📝 (falta la §2 reactiva); no se toca el GDD en esta sesión.

## Fase 0 — Arreglos del WIP (`src/render_system.rs`)

- [x] Línea 441: añadir el `;` faltante en `let mat_fondo = materiales.add(...).` — 2026-12-20
- [x] Línea 17: eliminar el import espurio `use pathfinding::num_traits::clamp;` (el `clamp` del
      sistema es el método de `f32`, no hace falta import). — 2026-12-20
- [x] Tipetos: «auxliliar»→«auxiliar», «fichá»→«ficha», «oscur»→«oscuro», constante
      `ALTO_BARRA_BIDA`→`ALTO_BARRA_VIDA` (y su uso), comentarios `///` vacíos de las líneas
      41/46 pegados a su elemento. — 2026-12-20
- [x] `cargo check` en verde (sin `unused`). — 2026-12-20

## Fase 1 — Registro en `main.rs`

- [x] Import `use crate::render_system::agregar_barras_vida_unidades;` junto a los de render. — 2026-12-20
- [x] Añadir el sistema a la tupla de `Update` del núcleo visual (tras
      `actualizar_previsualizacion_ruta`); doc 026 §3 pide también `actualizar_barras_vida`
      (deuda 17, no existe aún). — 2026-12-20

## Fase 2 — Tests: bloque 6 en `src/render_system.rs` (9 tests)

Andamiaje: helper `app_barras()` (sobre `app_render()` + `add_systems(Update,
agregar_barras_vida_unidades)`) y `unidad_con_vida(app, actual, maxima)` (spawnea
`Unidad + Estadisticas{vida_actual, vida_maxima, velocidad} + Transform`). Los hijos se leen por
`ChildOf` y se clasifican por el marcador `BarraVidaRelleno`.

- [x] **Color puro** (`obtener_color_salud`, accesible por `use super::*`) — 2026-12-20:
  1. [x] `el_color_de_salud_verde_arriba_de_mitad` — 1.0 / 0.75 / 0.51 → `srgb(0.2, 0.9, 0.3)`.
  2. [x] `el_color_de_salud_amarillo_entre_cuarto_y_mitad` — 0.5 (frontera) / 0.4 / 0.26 →
     `srgb(0.95, 0.8, 0.15)`.
  3. [x] `el_color_de_salud_rojo_hasta_un_cuarto` — 0.25 (frontera) / 0.1 / 0.0 / negativo →
     `srgb(0.95, 0.2, 0.2)`.
- [x] **Sistema** (`agregar_barras_vida_unidades`) — 2026-12-20:
  4. [x] `unidad_nueva_recibe_fondo_y_relleno` — 10/10 → exactamente 2 hijos con `ChildOf`: fondo
     oscuro en `(0, −29, 1)` con `srgba(0.1, 0.1, 0.1, 0.85)`, relleno en `(0, −29, 2)` con
     `scale.x = 1.0` y verde; alto de malla 6 y ancho 55 (`ANCHO_BARRA_VIDA = 1.1·RADIO`).
  5. [x] `el_relleno_se_encoge_proporcional_a_la_vida` — 5/10 → amarillo, `scale.x = 0.5`,
     `offset_x = −13.75`; 2/10 → rojo, `scale.x = 0.2`, `offset_x = −22.0` (fórmula
     `−(ANCHO·(1−p))·0.5`: vaciado de derecha a izquierda del doc 026 §1).
  6. [x] `el_segundo_frame_no_duplica_las_barras` — filtro `Added<Unidad>`: tras el primer
     `update()`, un segundo no engancha barras repetidas (siguen 2 hijos).
  7. [x] `unidad_sin_estadisticas_se_ignora` — entidad con `Unidad` pero sin `Estadisticas`: 0
     hijos (la query exige el componente para leer la vida).
  8. [x] `las_barras_comparten_una_sola_malla` — dos unidades en el mismo fotograma: los 4
     `Mesh2d` apuntan a un único `Handle<Mesh>` (`Rectangle::new(55, 6)` creado una vez) y el
     fondo de ambas es el mismo material oscuro.
  9. [x] `los_extremos_de_vida_se_recortan_sin_romper` — guardas del porcentaje: `(0, 0)` (la
     `.max(1)` evita la división por cero → rojo), `(-5, 10)` (clamp inferior → rojo,
     `scale.x = 0`) y `(15, 10)` (clamp superior → verde, `scale.x = 1.0`).
- [x] `cargo test render_system::tests` en verde (**54**/54) y `cargo test` completo sin
      regresiones (**321**/321). — 2026-12-20

## Fase 3 — Batería documentada y SVGs

- [x] `doc/tests/bateria-tests-render-system.md` — 2026-12-20:
  - cabecera: 45→**54** tests, «250 totales del crate»→**321**, mención al bloque 6 (doc 026);
  - nuevo **bloque 6** con su tabla (9 filas, columna «Figura») y su sección de andamiaje;
  - «Qué NO cubre todavía»: la barra **no se actualiza al cambiar la vida** (`actualizar_barras_vida`,
    doc 026 §2, no existe — deuda 17); el arrastre de la barra al mover la ficha via
    `sincronizar_visuales_unidades` (hija pegada al padre, sin sistema propio);
  - «Relación con el resto»: enlace al GDD 03 y a la nota de deuda 17 del mapa.
- [x] 9 SVGs `doc/tests/bateria-tests/render-<slug>.svg` (hoja de estilo de AGENTS.md: fondo
      `#0f172a`, hexes, acentos verde `#4ade80` / ámbar `#f59e0b` / rojo `#f87171`, caja de
      aserciones, pie con el nombre del test y el bloque). — 2026-12-20
- [x] Verificación — 2026-12-20: los 9 XML parsean y llevan `viewBox`; `medir-svg.py` en verde
      tras corregir dos desbordes de caja; `verificar-1a1.py` **1:1 EN VERDE** (render_system
      54 tests = 54 filas, 321 citas); revisión visual en navegador (hoja de contacto servida por
      HTTP y capturada con playwright: `.playwright-mcp/hoja6.png`, carpeta gitignoreada).

## Fase 4 — Sync del mapa de arquitectura (`doc/arquitectura/readme.md` + figuras)

- [x] Cabecera: fotografía nueva (plan 087) con el cableado de las barras de vida (doc 026 §1). — 2026-12-20
- [x] Tabla 1: fila de `agregar_barras_vida_unidades` (firma, puertas, registro ✓ Update) +
      resincronizar las líneas citadas de los sistemas de `render_system.rs` (el WIP las
      desplazó +13) y las de `main.rs` que toque el registro; «27 sistemas (5+22)»→**28 (5+23)**.
      — 2026-12-20 (líneas resincronizadas: 76/137/171/199/318/430 y `main.rs` 175/204/251/83/64)
- [x] Tabla 2: fila de `BarraVidaRelleno` (lo escribe el sistema, lo lee… nadie aún — la deuda
      17 es que `actualizar_barras_vida` lo consultará); actualizar las filas de `Unidad` y
      `Estadisticas` (nuevo lector: `agregar_barras_vida_unidades`). — 2026-12-20 (también las
      líneas de `CasillaVisual`/`IndicadorRango`/`IndicadorRuta` 30/33/37 y las de
      `CasillaBajoCursor`/`HexagonHoverActual` en tabla 3: 55/60)
- [x] Deuda nueva **17**: `actualizar_barras_vida` (doc 026 §2) sin implementar — la barra nace
      con el porcentaje correcto pero no reacciona a `Changed<Estadisticas>` (daño/curación no
      mueven la barra hasta que ese sistema exista). — 2026-12-20 (además viñeta nueva en la
      sección 6: «Cadena de las barras de vida»)
- [x] Pie de greps: 53→**54** líneas (16 Component propias); figuras afectadas si cambian.
      — 2026-12-20 (`mapa-general.svg`: píldora `BarraVidaRelleno` + fila del sistema +
      contadores 28/7/9 + deuda 17 en la caja roja; `componentes-unidad-casilla.svg`: nota de
      las 2 hijas en la ficha + «los seis sistemas de render»; ambas verificadas con
      `medir-svg.py` y en navegador vía playwright. Pendiente ajeno a este plan: a
      `mapa-general.svg` le falta aún la caja de `vfx_system` del plan 085)
- [x] `TODO.md`: entrada en «Componentes Gráficos» con el estado parcial (spawn cableado, §2
      pendiente). — 2026-12-20 (dos viñetas: 026 §1 `[x]` y 026 §2 `[ ]`; además contadores
      28/23, batería de render 54 y pie «321 passed» con `vfx_system.rs` 11)

## Fase 5 — Cierre

- [x] `cargo test` completo en verde (**321/321**) + `verificar-1a1.py` **1:1 EN VERDE** +
      `medir-svg.py` en las 9 figuras nuevas y las 2 de arquitectura editadas. — 2026-12-20
      (desfases preexistentes de `medir-svg.py` en 10 figuras viejas —`flujo-combate`,
      `recursos-y-mensajes`, `camera-sin_camara…`, 5 de `juego-victima/ultima`, 2 de `main`,
      `render-indicadores-aliado-bloquea`, `render-indicadores-dos-materiales…`,
      `save-copia_la_tesoreria…`— son anteriores a este plan y quedan fuera de alcance)
- [x] Commit (código + docs en el mismo commit, regla de AGENTS.md), mensaje corto en imperativo.
      — 2026-12-20 (este commit)
- [x] Firmar este plan con fecha al cerrar la sesión. — 2026-12-20