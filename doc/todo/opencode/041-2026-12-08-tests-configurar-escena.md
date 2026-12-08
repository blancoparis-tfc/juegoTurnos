# Plan 041 — Tests y documentación de `configurar_escena` (arranque de `main.rs`)

Fecha: 2026-12-08
Origen: cambio del humano sin revisar en `src/main.rs` — sistema nuevo
`configurar_escena` (cámara + héroe + soldado) y schedule `Startup` encadenado
(`configurar_escena` → `dibujar_tablero_inicial` → `calcular_linea_de_tiempo`).
Tarea: revisar, crear tests del método nuevo, documentarlos en una batería de `main.rs`
con diagramas SVG 1:1 y resincronizar los docs que el cambio deja obsoletos.

## Estado actual (inspección 2026-12-08)

| # | Hecho | Estado |
|---|---|---|
| 1 | `configurar_escena` (`main.rs:89`): spawnea `Camera2d`, crea 1 malla (`Circle` radio `RADIO_HEXAGONO*0.45`) y 2 materiales, y spawnea héroe `(0,1)` (vel 15, `es_heroe`, mant. 0, PA 2/2, `Elevacion::Colina`) y soldado `(0,2)` (vel 10, mant. 10, PA 2/2, `Elevacion::Llanura`), ambos con `PerfilCombate` + `Mesh2d`/`MeshMaterial2d` + `Transform` z=10 | hecho por el humano |
| 2 | `Startup` nuevo con `.chain()`: registra `dibujar_tablero_inicial` y `calcular_linea_de_tiempo` (antes sin registro) → **deuda 3 del mapa cerrada** (11/11), **deuda 6 cerrada** (tablero relleno en la app real), **deuda 4 parcialmente cerrada** (hay cámara y unidades), deuda 2 a medias (Update sigue sin encadenar) | 🟡 resync del mapa |
| 3 | Ambas posiciones existen en el tablero 3×3 (`(0,1)`→Montana, `(0,2)`→Llanura) — verificado en `dibujar_tablero_inicial` | ok |
| 4 | `cargo check` en verde con 8 avisos `dead_code` (4 menos: el cambio consume `HexCoord::new`, 2 variantes de `RasgoCombate` y más campos) | ok |
| 5 | Typo del título de ventana: «Proyecto Hex-**tactis**» (`main.rs:42`) | ✅ corregido (sesión previa interrumpida) |
| 6 | Comentario obsoleto `main.rs:62`: «Y en Update añade detectar_clic_tablero:» | ✅ quitado (sesión previa interrumpida) |
| 7 | Tests de `configurar_escena`: ya existen los 5 en `main.rs` (`#[cfg(test)] mod tests`, patrón `app_escena()`) y `cargo test` va 100/100 | ✅ hecho (sesión previa) |
| 8 | Fila 003 del readme de pasos («`calcular_linea_de_tiempo` sigue fuera del `Update`») desfasada otra vez por el Startup | 🟡 corregir |

Verificación previa con bevy-manual (Bevy 0.20.1): los `Commands` de un sistema se
aplican entre sistemas encadenados — necesario para que `calcular_linea_de_tiempo`
lea las unidades que spawna `configurar_escena` (afecta a la app real y al test de
integración).

## Tareas

- [x] **Fase 0 — Limpieza menor** — firmada — 2026-12-08 (ya aplicada en sesión previa: título «Hex-tactics» y comentario obsoleto fuera) (`src/main.rs`):
  - [x] Typo «Hex-tactis» → «Hex-tactics» en el título de la ventana.
  - [x] Quitar/actualizar el comentario obsoleto de `main.rs:62`.
  - [x] `cargo check` en verde.

- [x] **Fase 1 — Tests — firmada — 2026-12-08** (los 5 tests ya estaban escritos en sesión previa; verificados en verde) de `configurar_escena`** (`#[cfg(test)] mod tests` en `main.rs`,
  patrón `MinimalPlugins` + `init_resource::<Assets<Mesh>>()` +
  `init_resource::<Assets<ColorMaterial>>()` como `app_render()` de la batería de render):
  - [x] `la_escena_crea_camara_y_dos_unidades`: 1 `Camera2d` + 2 `Unidad`.
  - [x] `el_heroe_y_el_soldado_tienen_sus_estadisticas`: héroe `(0,1)` vel 15 `es_heroe`
    mant. 0; soldado `(0,2)` vel 10 no-héroe mant. 10; PA 2/2 ambos; `Transform` en
    `a_pixel` con z=10.
  - [x] `las_fichas_usan_malla_y_materiales_creados`: `Mesh2d` + `MeshMaterial2d` en
    ambas fichas; 1 malla y 2 materiales en los assets.
  - [x] `la_cadena_de_startup_ordena_la_iniciativa` (integración): `configurar_escena`
    + `calcular_linea_de_tiempo` encadenados → cola `[héroe(15), soldado(10)]`,
    `indice_actual = 0` (el héroe actúa primero).
  - [x] `la_escena_no_toca_tesoreria_ni_tablero`: dinero 0 y `TableroTactico` vacío
    (contrato de responsabilidad: eso es de `dibujar_tablero_inicial`).
  - [x] `cargo test` completo en verde (95 → 100).

- [x] **Regla 1:1 — firmada — 2026-12-08** (los 5 SVG ya existían; corregido XML de `main-la_escena_crea_camara_y_dos_unidades.svg` — `<Camera2d>` sin escapar — y un desborde de caja en `main-la_escena_no_toca_tesoreria_ni_tablero.svg`; `medir-svg.py` OK y revisión visual en navegador): los 5 tests llevan figura `main-<nombre_del_test>.svg` en
  `doc/tests/bateria-tests/` (hoja de estilo común, XML + `viewBox` + `medir-svg.py` +
  revisión visual en navegador).

- [x] **Fase 2 — Batería de `main.rs`** — firmada — 2026-12-08 (`doc/tests/bateria-tests-main.md`):
  - [x] Fichero nuevo siguiendo el formato de las baterías existentes: cabecera con
    recuentos, andamiaje (`app_main()`), tabla 1:1 de los 5 tests con su figura,
    figuras incrustadas, decisiones, «Qué NO cubre» (p. ej. la cadena completa de
    Startup con `dibujar_tablero_inicial`, la ventana real, `RUST_LOG`) y relaciones.
  - [x] `verificar-1a1.py`: añadir entrada `"doc/tests/bateria-tests-main.md": "main"`
    al diccionario `BATERIAS` y ejecutarlo en verde.

- [x] **Fase 3 — Resync de los docs — firmada — 2026-12-08** que el Startup desfasa**:
  - [x] `doc/arquitectura/readme.md`: fila nueva `configurar_escena` (con su firma),
    filas de `dibujar_tablero_inicial` y `calcular_linea_de_tiempo` → ✓ Startup;
    intro «11 de 11 sistemas»; deudas 2 (a medias), 3 (cerrada), 4 (parcial), 6
    (cerrada); sección 6 (cadena de arranque); greps del pie.
  - [x] Figuras: `mapa-general.svg` (sistemas registrados, deudas) y la figura que
    toque; verificación XML/medir/visual.
  - [x] `doc/Parte1-Esqueleto/readme.md`: fila 003 (la ⚠️ de `calcular_linea_de_tiempo`
    ya no aplica: está en `Startup`) y recuento si cambia.
  - [x] `TODO.md`: marcar los items de registro de sistemas/mensajes que ya están.

- [x] **Fase 4 — Verificación final** — firmada — 2026-12-08:
  - [x] `cargo test` 100/100; `verificar-1a1.py` en verde (100 tests ↔ 100 filas ↔ 100 figuras); `medir-svg.py --todo` sin
    avisos nuevos; `cargo run --features bevy/dynamic_linking` (arranque limpio, la cola
    nace con héroe primero — traza ⏭️ si la hay).

- [x] **Fase 5 — Commit** — commit hecho — 2026-12-08 (commit único 15b5835 que cubre los planes 038-041) solo con OK explícito del humano (acumulado: planes 038,
  039, 040, readme de pasos y este plan).

## Fuera de alcance

- Mover `configurar_escena` fuera de `main.rs` (module `scene` o `render_system`):
  funciona donde está; refactor aparte.
- Reorganizar `calcular_linea_de_tiempo` de `Startup` a `Update`/re-spawn: las unidades
  futuras (enemigos 010, oleadas 030) requerirán repensarlo — nota de diseño, no tarea.
- Encadenar los 9 sistemas de `Update` (deuda 2).