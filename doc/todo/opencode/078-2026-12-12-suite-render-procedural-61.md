# Plan 078 — Readaptar la suite de tests al WIP procedural (61 losetas visuales)

> Fecha: 2026-12-12 · Estado: **completado** (2026-12-12) · Decisiones confirmadas por el humano el
> 2026-12-12 (todas la opción recomendada). Copia del plan en
> `C:\Users\blanc\.opencode\plan\078-arreglo-tests-suite-procedural.md`.

## Contexto verificado (auditoría 2026-12-12)

- `cargo test`: **215 passed / 35 failed** (31 de `render_system::tests` + 4 de `main.rs`).
- El WIP de `src/render_system.rs:66-111` cambió `dibujar_tablero_inicial`: spawnea las **61
  losetas** del mapa procedural completo con material por bioma y malla compartida, **ya no
  spawnea `CasillaVisual`** y **eliminó el puente 3×3** (`(0,1)` en semilla 1042 es Llanura,
  v = 0.077); además revirtió el test-bed del 077 (`app_render()` sin `DatosCampana` y tests
  otra vez en la versión 3×3).
- Causas raíz: **A** pánico «Resource does not exist» en todo lo que pasa por
  `tablero_listo()`/`app_indicadores()`/`preview_con_tablero_3x3()` (~28 tests); **B** los
  helpers consultan `&CasillaVisual` → 0 entidades; **C** los 4 tests de `main.rs` anclados a
  la colina de `(0,1)` y a 5 materiales.

## Decisiones confirmadas por el humano

- **D1.** `CasillaVisual`: mantenerlo y spawpearlo en las 61 losetas.
- **D2.** `app_render()` vuelve a `init_resource::<DatosCampana>()` (nivel 0 → semilla 1042).
- **D3.** Tests de `main.rs` re-anclados a Llanura (sin bono de altura: daño 21 / remanente 29;
  8 materiales).
- **D4.** Renombrar los dos tests «nueve casillas» y sus SVGs (el 1:1 casa por nombre).
- **D5.** Zonas seguras 5 vs 9 del GDD: fuera de alcance, queda apuntado.
- **D6.** Commit único de toda la tanda al estar en verde.

## Tareas

- [x] **T1.** WIP: añadir `CasillaVisual,` al tuple de spawn de las losetas (`render_system.rs`) — D1. — 2026-12-12
- [x] **T2.** `app_render()`: `.init_resource::<crate::save_system::DatosCampana>()` — D2. — 2026-12-12
- [x] **T3.** Bloque 1 reescrito: recuentos 9→61;
  `dibujar_tablero_genera_nueve_casillas` → `dibujar_tablero_genera_sesenta_y_una_casillas`;
  `las_nueve_casillas_comparten_malla` → `las_sesenta_y_una_casillas_comparten_malla`;
  `solo_la_colina_es_marron` → `cada_bioma_pinta_su_material` (cruza `Transform` →
  `TableroTactico` y compara el color del material con el esperado del bioma);
  `dibujar_tablero_rellena_el_mapa_logico` → 61 claves + distribución del WIP 19/22/14/6 +
  zonas seguras en Llanura (sin puente) — D4. — 2026-12-12
- [x] **T4.** Re-aplicar las aserciones de anillos que el WIP revirtió (plan 077):
  `cambio_de_posicion_reconstruye_anillos_alrededor` (6 vecinos alrededor de `(1,1)`) y
  `vecinos_fuera_del_mapa_se_filtran` (unidad en `(4,0)`: 3 anillos dentro, 3 fuera). — 2026-12-12
- [x] **T5.** `main.rs` re-anclado — D3: elevación `Llanura` en `(0,1)`; remanentes 29 en los
  dos tests de combate; 8 materiales en `las_fichas_usan_malla_y_materiales_creados`. — 2026-12-12
- [x] **T6.** Docs: mapa ECS (fila de `dibujar_tablero_inicial`, `TableroTactico`, cadena de
  arranque), batería de render (intro del bloque 1, filas y captions), SVG de `dibujar`
  regenerado (61 losetas con colores de bioma) y renombrar los 2 SVGs de los tests renombrados.
  Además: sync de conceptos (`assets-y-handles`, `schedules-y-cadenas`, `el-sprite`), TDD
  (`01`, `04`), mapa `recursos-y-mensajes.svg` y borrado de los `_old.svg` huérfanos.
  Verificación: XML + `viewBox`, `medir-svg.py`, `verificar-1a1.py` EN VERDE, revisión visual. — 2026-12-12
- [x] **T7.** `TODO.md`: recuento real de tests (250) y nota del generador procedural cableado. — 2026-12-12
- [x] **T8.** Cierre: `cargo test` 250/250, `cargo check --features bevy/dynamic_linking`
  verde (7 avisos preexistentes), 1:1 EN VERDE, firmar el plan y **commit único de toda la
  tanda** — D6. — 2026-12-12

## Fuera de alcance (queda apuntado)

- Zonas seguras: 5 coords del WIP vs 9 del GDD 01 / batería de `map_generator` — se alinean al
  cablear el despliegue real (tarea V+ del paso 022) — D5.
- Refresh completo del TDD (`doc/tdd/`): es una fotografía fijada el 2026-12-11 (planes 049–063,
  170 tests, 6 módulos frente a los 10 módulos / 250 tests de hoy); en esta tanda solo se
  corrigieron quirúrgicamente los nombres de tests colgados (`01`, `04`) — el refresh íntegro
  queda para un plan propio.
- Avisos preexistentes: `Montana`/`Casa` nunca construidos, `e` sin usar en `save_system.rs:172`,
  `EstadoGuardia`/`CasillaBajoCursor` huérfanos.
- Push pendientes de `db0b0b1`/`885704f`/`c3f32d5`: a decisión del humano.