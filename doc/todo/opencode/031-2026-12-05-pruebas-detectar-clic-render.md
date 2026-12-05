# Plan 031 — Tests de `detectar_clic_tablero` + batería de `render_system` con un SVG por test

**Fecha:** 2026-12-05 · **Estado:** cerrado — todas las fases ejecutadas y verificadas

> Copiado a `doc/todo/opencode/031-2026-12-05-pruebas-detectar-clic-render.md` (regla de `AGENTES.md`: una sesión = un archivo, firmado con casillas `[x] … — AAAA-MM-DD`).

## Contexto verificado en el árbol de trabajo (2026-12-05)

- `src/render_system.rs` está **modificado sin commitear** (trabajo del humano):
  - `use bevy::window::PrimaryWindow;` (l. 9),
  - el sistema nuevo **`detectar_clic_tablero`** (ll. 119–140),
  - dos comentarios añadidos dentro de tests existentes (ll. 366 y 373) y un reformat (l. 273).
- `RADIO_HEXAGONO = 50.0` (l. 17). El crate compila con `cargo build --features bevy/dynamic_linking` (verificado en la sesión 030 con este archivo ya modificado).
- `render_system::tests` tiene **9 tests** en dos bloques (`dibujar_tablero_inicial`, `sincronizar_visuales_unidades`). **El sistema nuevo no tiene ni un test.**
- Doc de la batería: `doc/tests/bateria-tests-render-system.md` (9 tests, dos bloques, 4 SVG con prefijo `render-`). Sus SVG viven en `doc/tests/bateria-tests/`.
- Recuento actual del crate: `cargo test` → **65 passed** (`hex_grid` 31 + `combat` 20 + `render` 9 + `game_systems` 5).
- `src/main.rs` **no registra ningún sistema ni crea cámara**: solo `DefaultPlugins` con la ventana `1280×720`. Es decir, en la app real `detectar_clic_tablero` no corre; y si corriera, `q_camara.single()` fallaría por no haber cámara. Este plan **no** engancha nada en `main.rs` (queda como hueco documentado).
- La sesión 030 acabó de escribir en cuatro sitios que «falta la mitad ventana → mundo del picking»: `doc/tests/bateria-tests-hex-grid.md` («Qué NO cubre todavía»), `doc/conceptos/hex_grid/redondeo-cubico-y-picking.md` §6, `doc/conceptos/hex_grid/readme.md:48` y `doc/gdd/01-tablero-y-mundo.md`. Ese código ya existe en el árbol → hay que sincronizarlos.

## API de Bevy 0.20.1 comprobada (bevy-manual, no de memoria)

- `Window::set_cursor_position(&mut self, Option<Vec2>)` — **existe**, en píxeles lógicos. Es la llave para simular un cursor headless.
- `Window::cursor_position(&self) -> Option<Vec2>` — `None` si el cursor está fuera del área de la ventana (documentado en la propia API).
- `Camera::viewport_to_world_2d(&self, &GlobalTransform, Vec2) -> Result<Vec2, ViewportConversionError>`; errores posibles `NoViewportSize`, `PastNearPlane`, `PastFarPlane`, `InvalidData`. **Panic** si la matriz de proyección es inválida (det 0) con `glam_assert`.
- `Camera` expone `computed: ComputedCameraValues { pub clip_from_view: Mat4, … }`. `Camera2d` es **solo un marcador**: el componente `Projection` lo aporta `bevy_core_pipeline`, que `MinimalPlugins` **no** trae. → hay que resolver cómo se le da proyección a la cámara en un test headless (Fase 0).
- `ButtonInput<MouseButton>`: hay que `init_resource` a mano; **sin `InputPlugin` nadie llama a `clear_pressed`**, así que un `press()` sigue dando `just_pressed == true` en fotogramas siguientes. Los tests no deben depender de que se limpie solo (queda escrito en la batería).

## Decisiones ya tomadas con el humano (2026-12-05)

- **Se añade un recurso observable** `CasillaBajoCursor(pub Option<HexCoord>)` que el sistema escribe; el `info!("🖱️ …")` **se conserva** (regla de `AGENTES.md`: los logs son contrato). Los tests afirman sobre el recurso, no sobre el log.
- **`src/render_system.rs` se edita y se commitea** en esta sesión (es el archivo del método a testear). Es la primera vez que este archivo entra en un commit.
- **Un SVG por test nuevo** en el bloque 3 de la batería, con prefijo `render-clic-` (coherente con los `render-*` existentes).

---

## Fase 0 — Spike headless (antes de escribir el test definitivo)

Montar un test desechable (`spike0_andamiaje_camara`, borrado después) con `MinimalPlugins` y **sin ventana real**. Respuestas obtenidas (2026-12-05):

- [x] 0.1 Hace falta escribir a mano `camera.computed.clip_from_view` y `camera.computed.target_info`: nadie sincroniza la proyección sin el render world. Basta con `Projection::Orthographic(OrthographicProjection { scaling_mode: WindowSize, ..default_2d() })` + `proyeccion.update(1280.0, 720.0)` y copiar `get_clip_from_view()`. — 2026-12-05
- [x] 0.2 `Transform → GlobalTransform` **sí se propaga** con `MinimalPlugins` (SPIKE: `GlobalTransform propagado: true`); aun así el helper `con_camara` escribe ambos para no depender del orden. — 2026-12-05
- [x] 0.3 Confirmado con números reales del spike: ventana 1280×720 escala 1.0 y cámara en el origen da `mundo = (cx − 640, 360 − cy)`: `(640,360) → (0,0) → (0,0,0)`; `(683.3,435) → (43.30,−75.00) → (0,1,−1)`; sin `target_info` → `Err(NoViewportSize)`. — 2026-12-05
- [x] 0.4 Elegida la opción de setear `clip_from_view` + `target_info` a mano (sin plugin extra): es menos código y queda aislada en un solo helper (`con_camara`); el comentario del bloque 3 avisa de que son detalles de Bevy 0.20.1 y de que si cambian, fallan estos 8 tests y solo estos. — 2026-12-05

Criterio: si el andamiaje sale enrevesado, **parar y preguntar** antes de escribir los 8 tests; no relajar aserciones para que pasen. → No fue necesario parar.

## Fase 1 — Hacer observable el sistema (mínimo cambio en `src/render_system.rs`)

- [x] 1.1 Recurso nuevo `CasillaBajoCursor(pub Option<HexCoord>)` con `///` en español: qué representa, quién lo escribe y quién lo consumirá (paso 007, `mover_unidad_con_raton`). — 2026-12-05
- [x] 1.2 El sistema pasa a `ResMut<CasillaBajoCursor>` y escribe la casilla en la rama del clic; el resto del cuerpo no cambia (mismos early-return, mismo orden de los `if`). — 2026-12-05
- [x] 1.3 `///` del sistema: contrato del `just_pressed`, los `.single()` de ventana y cámara con 0 o 2 entidades, y el aviso de ir **después de `TransformSystems::Propagate`**. — 2026-12-05
- [x] 1.4 Pulido el WIP del humano (espacios, `){`, `else { return;};`); los dos comentarios de test suyos quedaron intactos. — 2026-12-05
- [x] 1.5 Compila sin avisos nuevos (queda el preexistente `unused import: transform` y `pos_atk` en combat, ambos de antes). El recurso no se registra en la app real: fuera de alcance (no hay cámara). — 2026-12-05

## Fase 2 — Bloque 3 de tests: `detectar_clic_tablero` (8 tests nuevos)

Andamiaje: helper `app_clic()` = `app_render()` + `init_resource::<ButtonInput<MouseButton>>` + `init_resource::<CasillaBajoCursor>` + el sistema en `Update`; helpers `con_ventana(&mut App)` (1280×720, escala 1.0, `PrimaryWindow`) y `con_camara(&mut App)` según lo resuelto en la Fase 0. Sin `DefaultPlugins` nunca. Números base con ventana 1280×720 y cámara al fondo: `mundo = (cx − 640, 360 − cy)`, `R = 50`.

| # | Test | Aserción clave |
|---|---|---|
| 3.1 | `clic_sin_pulsacion_no_selecciona_nada` | `ButtonInput` intacto → `CasillaBajoCursor` sigue `None` tras `update()` |
| 3.2 | `clic_sin_ventana_no_selecciona` | `press(Left)` pero sin entidad `Window + PrimaryWindow` → `None` (early-return) |
| 3.3 | `clic_sin_camara_no_selecciona` | ventana + clic, sin cámara → `None` |
| 3.4 | `cursor_fuera_de_la_ventana_no_selecciona` | `set_cursor_position(None)` + clic → `None` |
| 3.5 | `clic_en_el_centro_de_un_hex_la_selecciona` | cursor lógico `(640, 360)` → mundo `(0,0)` → `(0, 0, 0)`; cursor `(683.3, 435)` → mundo `(43.3, −75)` → `(0, 1, −1)` |
| 3.6 | `clic_desplazado_selecciona_la_casilla_mas_cercana` | cursor a ±20 px del centro de `(1, 0, −1)` (mundo `(86.6, 0)`) sigue en `(1, 0, −1)`; y una sonda por encima/bajo del eje prueba el **espejo Y** ventana↔mundo |
| 3.7 | `camara_desplazada_cambia_la_casilla` | mismo cursor `(640, 360)` con cámara en `(87, 0, 0)` → el mundo bajo el cursor es `(87, 0)` → casilla `(1, 0, −1)` (el plan decía `(-87,0) → (-1,0,1)`: el signo del arrastre depende de hacia dónde se mueve la cámara; el test y la figura afirman `(87,0) → (1,0,-1)`, que es lo que da `viewport_to_world_2d`) |
| 3.8 | `dos_camaras_no_selecciona_nada` | dos entidades con `(Camera, GlobalTransform)` → `.single()` falla → `None`, y el test dice explícitamente que esto es una **deuda** que el minimapa (doc 044) convertirá en bug |

- [x] 3.9 Los 8 tests escritos y pasando. — 2026-12-05
- [x] 3.10 `cargo test`: `render_system::tests` **9 → 17**, crate **65 → 73** (73 passed, 0 failed, salida real). — 2026-12-05
- [x] 3.11 Un `///` de una línea por test, en español, como los bloques 1 y 2. — 2026-12-05

Descartado a propósito: zoom de la cámara ortográfica (depende de detalles internos de `Projection` sin render world: anotado en «Qué NO cubre todavía»), ratón derecho/arrastre, y el consumo del clic (paso 007, no existe).

## Fase 3 — 8 SVG nuevos en `doc/tests/bateria-tests/` (uno por test)

Hoja de estilo de `AGENTES.md` respetada (pointy-top radio 15, `x = 26(q + r/2)`, `y = −22.5·r`, `viewBox` + `width="100%"`, fondo `#0f172a` `rx="12"`, paleta de acentos). Vocabulario fijado y repetido en las 8 figuras: **panel izquierdo = ventana** (rectángulo con origen arriba-izquierda, `y` hacia abajo, cursor ámbar) y **panel derecho = mundo** (hex con `y` hacia arriba), unidos por flechas verdes; pie con la aritmética real.

- [x] 3.12 `render-clic-sin-pulsacion.svg` (3.1) — ventana con cursor en el centro, el early-return del `just_pressed` y el recurso en `None`. — 2026-12-05
- [x] 3.13 `render-clic-sin-ventana.svg` (3.2) — rectángulo de ventana tachado en rojo, `single()` fallando. — 2026-12-05
- [x] 3.14 `render-clic-sin-camara.svg` (3.3) — ventana perfecta pero puente roto: sin cámara no hay conversión. — 2026-12-05
- [x] 3.15 `render-clic-cursor-fuera.svg` (3.4) — cursor rojo fuera del rectángulo válido y `cursor_position() = None` (el plan decía `render-clic-cursor-fuera-ventana.svg`; el archivo final es `render-clic-cursor-fuera.svg`, coherente con el nombre del test). — 2026-12-05
- [x] 3.16 `render-clic-centro-casilla.svg` (3.5) — los dos clics afirmados con su mapeo ventana→mundo→hex en la caja mono inferior. — 2026-12-05
- [x] 3.17 `render-clic-casilla-mas-cercana.svg` (3.6) — sondas ±20 px, clic «arriba» con el espejo de `y` explicado en caja aparte. — 2026-12-05
- [x] 3.18 `render-clic-camara-desplazada.svg` (3.7) — mismo cursor, cámara movida `(87, 0)`, casilla distinta; la figura que pide el paso 024. — 2026-12-05
- [x] 3.19 `render-clic-dos-camaras.svg` (3.8) — dos cámaras, `.single()` fallando y nota de deuda para el minimapa (044). — 2026-12-05
- [x] 3.20 Geometría calculada con un script temporal en `%TEMP%` (`gen_bloque3_render.py`) que replica `a_pixel`/`desde_pixel` y el mapeo ventana→mundo, como con el bloque 7 de `hex_grid`. — 2026-12-05

## Fase 4 — Actualizar `doc/tests/bateria-tests-render-system.md`

- [x] 4.1 Cabecera: «9 tests» → **17** y el resumen de alcance añade la tercera mitad (entrada: clic → casilla). — 2026-12-05
- [x] 4.2 `Cómo ejecutarlos`: filtro `cargo test clic` (los 8 tests comparten prefijo). — 2026-12-05
- [x] 4.3 `Decisiones de diseño`: tres bullets nuevos — (a) se prueba el estado, no el log (`CasillaBajoCursor`, y por qué no se parsea el log), (b) andamiaje cámara+ventana headless (lo resuelto en la Fase 0, con la advertencia de `Camera2d`/`Projection`/`target_info`), (c) `ButtonInput` sin `InputPlugin` (no hay `clear_pressed`). — 2026-12-05
- [x] 4.4 Sección **Bloque 3 — `detectar_clic_tablero` (input)**: párrafo de andamiaje + tabla canónica (8 filas) + las 8 figuras con pie, en el mismo orden que en el código. — 2026-12-05
- [x] 4.5 «Qué NO cubre todavía»: el bullet del registro pasa a **tres** sistemas sin enganchar + **no hay cámara en la app** (024); añadidos zoom del picking, ratón derecho/arrastre y consumo del clic (007). — 2026-12-05
- [x] 4.6 `Relación con el resto del proyecto`: hilo del paso 006 cerrado (matemática en `hex_grid` bloque 7, entrada aquí bloque 3) y abiertos 007, 024 y el aviso de `dos_camaras` en 044-047. — 2026-12-05
- [x] 4.7 Nota de números al final: `RADIO_HEXAGONO = 50.0` frente a **40.0 px** del GDD, misma divergencia declarada que en el bloque 7 de `hex_grid`. — 2026-12-05

## Fase 5 — Sincronizar los docs que quedan falsos + roadmap

- [x] 5.1 `doc/tests/bateria-tests-hex-grid.md`: intro del bloque 7 y «Qué NO cubre todavía» reescritos — el puente ventana → mundo ya existe en `render_system::detectar_clic_tablero` (bloque 3 de la batería de render); lo que falta es la cámara de la app (024). El bullet de «Relación» actualizado igual. — 2026-12-05
- [x] 5.2 `doc/conceptos/hex_grid/redondeo-cubico-y-picking.md` §6 (último bullet) y `doc/conceptos/hex_grid/readme.md:48`: sustituido «sigue pendiente el puente» por el estado real, enlazando la batería de render. — 2026-12-05
- [x] 5.3 `doc/conceptos/ecs/camara-y-espacios-de-coordenadas.md`: el bullet que decía «el picking ventana-dependiente no es testeable headless» corregido — ahora sí (ventana/cámara de mentira + `CasillaBajoCursor`); la cámara de la app sigue sin existir (024). — 2026-12-05
- [x] 5.4 `TODO.md`: casilla de coordenadas actualizada (puente ya existe), casilla nueva de los 8 tests del picking, pie con recuento real: `render_system.rs` 17 y `cargo test` → **73 passed**. La casilla de movimiento por ratón (007) se queda sin marcar: sigue pendiente. — 2026-12-05
- [x] 5.5 `doc/gdd/01-tablero-y-mundo.md`: la línea de conversión inversa pasa a «matemática y entrada implementadas y testadas; falta la cámara y engancharlo en `main.rs`». La fila `006` de `doc/gdd/readme.md` **se queda 📝** (la mecánica de picking no está completa sin cámara ni consumo). — 2026-12-05
- [x] 5.6 Grep final (`sigue pendiente`, `sin código ni tests`, `falta el puente`…): ninguna mención contradictoria sobre picking fuera de los planes históricos (que no se reescriben). — 2026-12-05

## Fase 6 — Cierre y commits

- [x] 6.1 `cargo test` en verde (73 passed) + smoke `cargo run --features bevy/dynamic_linking`: la app arranca y crea la ventana `Proyecto Hex-tactis` (ningún sistema nuevo registrado, se ve igual). — 2026-12-05
- [x] 6.2 Commit 1 (código): `render_system: recurso CasillaBajoCursor + 8 tests de detectar_clic_tablero (006)` → `src/render_system.rs` (`c8f763a`). — 2026-12-05
- [x] 6.3 Commit 2 (docs): `docs tests: bloque 3 de la bateria de render_system (8 figuras) + sincronizar picking` → batería de render, batería de `hex_grid`, conceptos (3 archivos), `TODO.md`, GDD y este plan (`86893de`). — 2026-12-05
- [x] 6.4 **Sin push** (lo decide el humano). — 2026-12-05

## Verificación (obligatoria antes de firmar casillas)

- [x] V1 `cargo test` sin fallos: **73 passed, 0 failed**; esa cifra es la que citan batería y `TODO.md`. — 2026-12-05
- [x] V2 Los 8 SVG nuevos parsean como XML con `viewBox` + `width="100%"` (`[xml](Get-Content …)` → OK los 8). — 2026-12-05
- [x] V3 `python doc/tests/medir-svg.py` sobre los 8: sin desbordes ni solapes (corregidos 4 avisos: `&` sin escapar, 2 solapes de etiquetas y un mono desbordado). — 2026-12-05
- [x] V4 Todas las rutas `![]()` y `[]()` de los 7 md tocados resuelven (`Test-Path`, incluidos los enlaces cruzados). — 2026-12-05
- [x] V5 Revisión visual de los 8 SVG en Chromium (Playwright sobre `python -m http.server`, escala device): sin recortes, solapes ni tofu; los paneles ventana/mundo se leen. — 2026-12-05
- [x] V6 Números: todas las cifras citadas salen del código (`RADIO_HEXAGONO = 50.0`, ventana 1280×720) o del script Python que replica `a_pixel`/`desde_pixel`; la divergencia con el GDD (40.0) sigue escrita en la batería. — 2026-12-05
- [x] V7 Casillas firmadas `— 2026-12-05` conforme se verificaban (6.2-6.4 siguen abiertas hasta hacer los commits). — 2026-12-05

## Riesgos y puntos de parada (resultado)

- **Riesgo principal: montar la cámara headless.** → Resuelto en la Fase 0 sin parar: el andamiaje de `con_camara` da el mapeo exacto esperado y quedó aislado en un helper. — 2026-12-05
- `set_cursor_position` basta: `CursorOptions` por defecto no estorba en la ventana de test. — 2026-12-05
- El `.single()` con 0 o 2 entidades queda fijado por `clic_sin_ventana…` y `dos_camaras…` con mensajes de aserción claros; si un upgrade cambia el comportamiento, esos tests lo avisan. — 2026-12-05
- Pasos históricos (`doc/Parte1-Esqueleto/006-*`) sin tocar, como estaba decidido. — 2026-12-05
- El humano eligió el recurso observable: la variante «solo andamiaje» no llegó a activarse. — 2026-12-05
