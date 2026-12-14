# Plan 082 - Paso 024: `camera_system` cableado, 14 tests y batería documentada con SVGs

> Fecha: 2026-12-14 · Estado: **completado** (2026-12-14) · Spec: [doc 024](../../Parte2-motor-ia/024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md)
> Decisiones confirmadas por el humano el 2026-12-14 (herramienta de preguntas): (1) corregir el
> typo `escala_axtual` y **cablear** los dos sistemas en el `Update` de `main.rs`; (2) **no**
> incluir la tecla `C` opcional (queda el 024 tal cual está escrito); (3) terminar antes la
> verificación visual del concepto [081](081-2026-12-14-concepto-control-de-camara.md); (4)
> batería con **~14 tests y regla 1:1 fila+SVG**.

## Contexto verificado (2026-12-14)

- `src/camera_system.rs` existe (untracked) como copia del doc 024 con un typo de compilación:
  `escala_axtual` en la línea 54.
- `src/main.rs` (modificado) declara `mod camera_system;` pero **no registra** los sistemas.
- Andamiaje de tests del repo: cámara manual en `render_system.rs:836` (`con_camara`:
  `Camera2d` + `Projection::Orthographic` + `RenderTargetInfo`), teclas con
  `ButtonInput<KeyCode>.press()` (`game_systems.rs:1516`), mensajes con `add_message` + espías.
- API Bevy 0.20.1 verificada en el manual: los mensajes se escriben con `World::write_message`
  (`bevy::ecs::message`); `MouseWheel` trae `unit: MouseScrollUnit` y `x`/`y`.
- Contrato de diseño: [GDD 09](../../gdd/09-ui-controles.md) — 550 px/s × zoom normalizado en
  diagonal, rueda Line ×0.12 / Pixel ×0.002, clamp 0.45–2.50. Sin tecla `C` (decisión).

## Fase 0 — Cerrar el concepto 081 (pendiente de verificación)

- [x] Revisión visual en navegador de los 3 SVGs de
      `doc/conceptos/control_camara/assets/readme/` (recortes, solapes, tofu) — 2026-12-14
- [x] Firmar las casillas del plan 081 con fecha — 2026-12-14

## Fase 1 — Arreglar y cablear (doc 024 como spec)

- [x] Corregir el typo `escala_axtual` → `escala_actual` (`src/camera_system.rs:54`) — 2026-12-14
- [x] Registrar `mover_camara_teclado` y `zoom_camara_raton` en el `Update` de `src/main.rs` — 2026-12-14
- [x] `cargo test` en verde como línea base (276 tests) — 2026-12-14

## Fase 2 — Tests (`mod tests` en `src/camera_system.rs`, App + MinimalPlugins)

Andamiaje: cámara manual estilo `render_system.rs:836`; teclas con `ButtonInput<KeyCode>`;
rueda con `world.write_message(MouseWheel { .. })` + `app.update()`. Aserciones de magnitud
solo si el tiempo es determinista (tiempo fijo/virtual en 0.20.1); si no, dirección y caso cero.

- [x] Paneo (7): `w_mueve_arriba`, `s_mueve_abajo`, `a_mueve_izquierda`, `d_mueve_derecha`,
      `flechas_igual_que_wasd`, `diagonal_no_va_mas_rapido`, `sin_teclas_no_se_mueve` — 2026-12-14
      (magnitudes exactas con `TimeUpdateStrategy::ManualDuration` + frame de calentamiento)
- [x] Zoom (6): `rueda_arriba_acerca`, `rueda_abajo_aleja`, `line_vs_pixel_mismo_gesto`,
      `clamp_minimo_045`, `clamp_maximo_250`, `sin_eventos_no_cambia` — 2026-12-14
- [x] Guardas (3): `sin_camara_no_hace_nada`, `dos_camaras_single_mut_sale_sin_panic`,
      `proyeccion_no_ortografica_el_zoom_sale` — 2026-12-14
- [x] `cargo test camera_system` en verde — 2026-12-14 (16 aquí; +3 de la tecla `C` en el
      plan 083 = 19)

## Fase 3 — Batería documentada

- [x] `doc/tests/bateria-tests-camera-system.md` con el formato de las baterías existentes — 2026-12-14
      (19 filas: 7 paneo + 6 zoom + 3 `C` + 3 guardas)
- [x] 19 SVGs `doc/tests/bateria-tests/camera-<slug>.svg` (regla 1:1, hoja de estilo común) — 2026-12-14
- [x] Verificación: XML parsea + `viewBox` + rutas resuelven + revisión visual en navegador — 2026-12-14
      (hoja de contactos + capturas individuales en `.playwright-mcp/`)

## Fase 4 — Sync y cierre

- [x] `doc/arquitectura/readme.md`: módulo `camera_system`, filas de los 2 sistemas con
      `archivo:línea` y registros de `main.rs` — 2026-12-14 (recuento 23→25 sistemas)
- [x] `doc/Parte2-motor-ia/readme.md`: 024 ❌→✅ y recuento «Hechos: 4» — 2026-12-14
- [x] Matriz de trazabilidad del GDD (`doc/gdd/readme.md`): 024 📝→✅ — 2026-12-14
- [x] `TODO.md`: cámara hecha, quitar prioridad alta nº 1, recuento de tests 276→295 — 2026-12-14
- [x] Verificación final: `cargo test` completo en verde (295) — 2026-12-14; humo
      `cargo run --features bevy/dynamic_linking` también en verde (ventana abierta, WASD +
      rueda + `C` sin pánico; cerrado limpio) — 2026-12-14
- [x] Firmar este plan con fecha y mencionar su ruta al cerrar la sesión — 2026-12-14