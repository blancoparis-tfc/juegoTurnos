# Plan 083 - Tecla `C` de centrado rápido (opcional del doc 024) + cierre del módulo de cámara

> Fecha: 2026-12-14 · Estado: **completado** (2026-12-14) · Spec: [doc 024 §3 «Centrado Rápido (Opcional)»](../../Parte2-motor-ia/024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md)
> Continúa el [plan 082](082-2026-12-14-camera-system-y-tests.md) (cámara cableada, 16 tests).
> Decisiones confirmadas por el humano el 2026-12-14: (1) la tecla `C` **solo recentra la
> traslación** a `(0, 0)`, la escala del zoom se conserva; (2) documentación **todo junto**
> (batería completa + sync de GDD/TODO/mapa ECS en esta misma sesión).

## Contexto verificado (2026-12-14)

- El doc 024 marca el `C` como opcional: dentro de `mover_camara_teclado`,
  `just_pressed(KeyCode::KeyC)` → `translation.x = 0.0; translation.y = 0.0`.
- Decisión previa del 2026-12-14 (plan 082) era **excluir** la tecla `C`; el humano la
  reactiva en esta sesión.
- Andamiaje de tests ya montado en `src/camera_system.rs` (`app_camara`, `con_camara_orto`,
  `pulsar`, `rueda`, tiempo falseado con `TimeUpdateStrategy::ManualDuration`).
- Bug del reloj hallado en la fuente de `bevy_time` 0.20.1 (`real.rs:229-235`): el **primer**
  `update_with_duration` solo fija el instante de arranque y deja `delta` a **0**; el delta
  falseado llega desde el **segundo** frame. Arreglo: un frame de calentamiento en el
  andamiaje (`app.update()` antes de los tests).
- `ButtonInput::press()` (bevy_input 0.20.1, `button_input.rs:149`) inserta directamente en
  `just_pressed`; sin `InputPlugin` nadie lo limpia, así que `just_pressed(KeyC)` se
  dispara en el test igual que en `game_systems.rs:1516` (patrón ya probado con `Space`).

## Fase 1 — Arreglo del tiempo falseado + tecla `C`

- [x] Frame de calentamiento en `app_camara()` (primer `update()` consume el `delta=0` de
      arranque; los tests miden sobre el segundo frame, `delta = 1/60`) — 2026-12-14
- [x] `c_recentra_la_camara_al_origen`: cámara desplazada + `C` → `translation == (0, 0)` — 2026-12-14
- [x] `c_sin_pulsar_no_recentra`: cámara desplazada sin tecla → intacta — 2026-12-14
- [x] `c_no_toca_la_escala`: zoom con rueda + `C` → escala conservada, traslación a cero — 2026-12-14
- [x] Código: bloque `just_pressed(KeyC)` en `mover_camara_teclado`, **fuera** del
      `if direccion != Vec2::ZERO` (centra aunque no haya tecla de movimiento) — 2026-12-14
- [x] `cargo test camera_system` en verde (19 tests) y `cargo test` completo en verde
      (295) — 2026-12-14

## Fase 2 — Batería documentada (cierre del plan 082)

- [x] `doc/tests/bateria-tests-camera-system.md` con el formato de las baterías existentes
      (19 filas: 7 paneo + 6 zoom + 3 guardas + 3 centrado `C`) — 2026-12-14
- [x] 19 SVGs `doc/tests/bateria-tests/camera-<slug>.svg` (regla 1:1, hoja de estilo común) — 2026-12-14
- [x] Verificación: XML parsea + `viewBox` + rutas resuelven + revisión visual en navegador — 2026-12-14
      (hoja de contactos + capturas en `.playwright-mcp/`; colisión de la pared roja con las
      etiquetas de escala corregida y reverificada)

## Fase 3 — Sync y cierre

- [x] `doc/arquitectura/readme.md`: módulo `camera_system`, filas de los 2 sistemas con
      `archivo:línea` y registros de `main.rs` — 2026-12-14 (recuento 23→25 sistemas)
- [x] `doc/Parte2-motor-ia/readme.md`: 024 ❌→✅ y recuento «Hechos: 4» — 2026-12-14
- [x] GDD (`doc/gdd/09-ui-controles.md` + matriz de `doc/gdd/readme.md`): 024 📝→✅ y la
      tecla `C` como comodidad documentada — 2026-12-14
- [x] `TODO.md`: cámara hecha, quitar prioridad alta nº 1, recuento de tests 276→295 — 2026-12-14
- [x] Verificación final: `cargo test` completo (295 en verde) + humo
      `cargo run --features bevy/dynamic_linking` (ventana abierta: WASD, rueda y `C` sin
      pánico; cerrado limpio) — 2026-12-14
- [x] Firmar los planes 082 y 083 con fecha y mencionar sus rutas al cerrar la sesión — 2026-12-14
- [x] Commits opción B del humano: `docs:` concepto 081 primero; `feat:` cámara + `C` +
      batería + sync después — 2026-12-14