# 023 — Tests de `render_system.rs` + batería de documentación

**Fecha:** 2026-12-02

## Contexto

- `src/render_system.rs` (sistemas `dibujar_tablero_inicial` y `sincronizar_visuales_unidades`, componente `CasillaVisual`, constante `RADIO_HEXAGONO = 50.0`) **no tiene tests**: no existe `#[cfg(test)] mod tests`.
- **No existe** `doc/tests/bateria-tests-render-system.md`; hay que crearla con el formato de `bateria-tests-hex-grid.md` y `bateria-tests-combat-system.md`.
- Convenciones aplicables (`AGENTES.md`): crate binario → tests inline; `MinimalPlugins` nunca `DefaultPlugins`; todo en español; SVGs separados en `doc/tests/bateria-tests/` con prefijo del módulo (`render-*.svg`).

## Fase 1 — Tests en `src/render_system.rs`

- [x] Crear `#[cfg(test)] mod tests` con el andamiaje: — 2026-12-02
  - `app_render()` → `App::new().add_plugins(MinimalPlugins)` + `init_resource::<Assets<Mesh>>()` + `init_resource::<Assets<ColorMaterial>>()` (en Bevy 0.20.1 `init_resource` basta: los sistemas corren headless sin ventana). — 2026-12-02
  - Helper `casi_iguales(a, b)` con tolerancia `1e-3` + helper `casilla_en(app, coord)` que re-aplica `a_pixel` por coordenada. — 2026-12-02
  - Registrar `dibujar_tablero_inicial` en `Startup` / `sincronizar_visuales_unidades` en `Update` según el test. — 2026-12-02
  - Nota Bevy 0.20: `World::query` exige `&mut World` (devuelve `QueryState`); los queries de los tests se crean con `app.world_mut().query…` y se iteran con `query.iter(app.world())`. — 2026-12-02

### Bloque 1 — `dibujar_tablero_inicial`

- [x] `dibujar_tablero_genera_nueve_casillas` — exactamente 9 entidades con `CasillaVisual` (bucle `q ∈ (0-r)..(3-r)`, r = 0..3). — 2026-12-02
- [x] `casillas_tienen_malla_material_y_transform` — cada casilla tiene `Mesh2d` + `MeshMaterial2d` + `Transform`. — 2026-12-02
- [x] `casillas_en_posiciones_pixel_esperadas` — los `Transform` coinciden (±1e-3) con `a_pixel(RADIO_HEXAGONO)` de las 9 coordenadas; Z = 0. — 2026-12-02
- [x] `solo_la_colina_es_marron` — 8 casillas llanura `(0.35,0.55,0.30)` y 1 colina `(0.55,0.45,0.30)` en el pixel de `(0,1)`; se comprueba con `materials.get(handle)`. — 2026-12-02
- [x] `las_nueve_casillas_comparten_malla` — todas comparten el mismo `Handle<Mesh>` (geometría creada una sola vez). — 2026-12-02

### Bloque 2 — `sincronizar_visuales_unidades`

- [x] `unidad_colocada_en_su_hex_con_z_10` — tras un `update()`, `Transform.translation == (a_pixel.x, a_pixel.y, 10.0)` (componente recién añadido cuenta como `Changed`). — 2026-12-02
- [x] `cambio_de_posicion_mueve_el_sprite` — mutar `PosicionHex` vía `world_mut().get_mut` + `update()` → el sprite sigue la nueva casilla. — 2026-12-02
- [x] `sin_cambio_no_vuelve_a_mover` — segundo `update()` sin mutar deja el `Transform` intacto (semántica de `Changed<PosicionHex>`). — 2026-12-02
- [x] `ignoradas_entidades_sin_unidad` — una entidad con `Transform` pero sin `Unidad` no se toca. — 2026-12-02

### Verificación

- [x] `cargo test render_system` en verde: 9 passed, 0 failed. — 2026-12-02
- [x] `cargo test` completo sin regresiones: 57 passed, 0 failed (23 hex_grid + 5 game_systems + 20 combat + 9 render). — 2026-12-02

## Fase 2 — Documento `doc/tests/bateria-tests-render-system.md`

- [x] Crear la batería con el mismo esqueleto que `bateria-tests-hex-grid.md`: — 2026-12-02
  - Intro + «Cómo ejecutarlos» (`cargo test render_system::tests`). — 2026-12-02
  - «Decisiones de diseño»: tests inline (crate binario), `MinimalPlugins` + `Assets` inicializados a mano, World-vs-GPU, colores exactos vs tolerancia `1e-3`, `Changed<>` fijado por comportamiento. — 2026-12-02
  - Tablas por bloque: Test | Qué comprueba | Por qué importa. — 2026-12-02
  - «Qué NO cubre todavía»: `0.94` de `RegularPolygon`, `Without<RutaMovimientoVisual>` (042), Kenney (048), niebla (043), minimapa (044-047), registro pendiente en `main.rs`. — 2026-12-02
  - «Relación con el resto del proyecto»: docs 005, 042, 044-047, 048. — 2026-12-02

## Fase 3 — Diagramas SVG (`doc/tests/bateria-tests/`)

- [x] `render-rejilla-3x3-colina.svg` — la rejilla 3×3 con la colina `(0,1)` marcada y los píxeles `a_pixel`. — 2026-12-02
- [x] `render-sincronizar-antes-despues.svg` — `PosicionHex` → `Transform` (Z = 10) antes/después del `Changed`. — 2026-12-02
- [x] Hoja de estilo `AGENTES.md` respetada: hex pointy-top radio 15 (`points="0,-15 …"`), fondo `#0f172a` `rx=12`, hex `#1e293b`/`#334155`, verde llanura `#4ade80`, ámbar colina `#f59e0b`, cian `#38bdf8`, rojo `#f87171`. — 2026-12-02
- [x] Verificación: ambos SVG parsean como XML con `viewBox`, las rutas `![]()` del md resuelven a archivo existente, y revisión visual en navegador (Chromium vía HTTP local): sin recortes, sin desbordes, sin glifos tofu. — 2026-12-02

## Fase 4 — Cierre

- [x] Casillas marcadas con `[x]` + firma de fecha en este archivo. — 2026-12-02
- [x] `TODO.md` no cambia (sin feature nueva, solo tests y documentación). — 2026-12-02

## Orden de ejecución

Fase 1 (tests, verificar que compilan y pasan) → Fase 2 (documento, describe tests ya reales) → Fase 3 (SVGs) → Fase 4. **Completado 2026-12-02.**
