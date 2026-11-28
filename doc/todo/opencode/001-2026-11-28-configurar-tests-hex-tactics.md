# Plan: configurar los tests en hex_tactics

Sesión del 2026-11-28. Crate: `hex_tactics/` (binario único, Rust edición 2024, Bevy 0.20.1). Estado al planificar: cero tests.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, y añade la fecha al final de la línea (p. ej. `- [x] ... — 2026-11-28`). Un paso solo se marca si se verificó (test verde / comando ejecutado).

**Estado: EJECUTADO — 20 tests en verde (15 de `hex_grid`, 5 de `game_systems`).**

## Decisión estructural previa

- [x] Los tests van **inline** en `#[cfg(test)] mod tests` dentro de cada archivo de `src/`, no en una carpeta `tests/` — 2026-11-28 (decidido)

- Motivo: `hex_tactics` es solo un binario (`src/main.rs`, sin `lib.rs`) y Rust no permite que los tests de integración (`tests/`) importen un crate binario.
- Si en el futuro hacen falta tests de integración (guardado/carga RON del paso 015), hará falta partir en `lib.rs` + `main.rs`. Fuera de este plan.

## Fase 1 — Tests de `hex_grid.rs` (sin dependencias nuevas)

En `#[cfg(test)] mod tests` al final de `src/hex_grid.rs` (accede a la constante privada `VECINOS_DIRECCIONALES`).

- [x] `mod tests` declarado en `src/hex_grid.rs` — 2026-11-28
- [x] **Invariante**: `new` preserva `q`/`r` y calcula `s`; rejilla determinista `q,r ∈ -5..=5` con `q + r + s == 0` — 2026-11-28
- [x] **`distancia_a`**: mismo punto → 0; simetría; valores conocidos (`(0,0)→(2,-1)` = 2); los 6 vecinos a distancia 1; desigualdad triangular — 2026-11-28
- [x] **`obtener_vecino`**: los 6 vecinos son distintos y válidos; dirección `d` y luego `d+3` vuelve al origen; 6 pasos seguidos → distancia 6; wrap-around fijado por test (`obtener_vecino(7) == obtener_vecino(1)`) — 2026-11-28
- [x] **Operador `+`**: neutro `new(0,0)`; los 6 vectores de `VECINOS_DIRECCIONALES` suman 0 por componente; sumar un vector de dirección mantiene el invariante — 2026-11-28
- [x] **HashMap como clave**: dos coords iguales creadas aparte funcionan como clave (`insert` + `contains_key`) — 2026-11-28
- [x] Verificación: `cargo test hex_grid::tests` en verde (15 tests) — 2026-11-28

Decisión menor: los campos `q,r,s` se mantienen `pub` (los docs de los pasos los usan); el invariante se protege con constructor + tests, no con visibilidad.

## Fase 2 — Tests de `game_systems.rs` (sistemas Bevy en cabecera)

Clave: **no usar `DefaultPlugins` en tests** (abre ventana/audio); usar `bevy::MinimalPlugins`.

Patrón por test:

```text
App::new().add_plugins(MinimalPlugins)
   .init_resource::<ColaIniciativa>()   // ./.init_resource::<TesoreriaJugador>()
   .add_systems(Update, (sistema_a_testear,))
   + spawn de entidades (Unidad, PosicionHex, Estadisticas, PuntosAccion, EconomiaUnidad)
   + app.update()  →  aserciones sobre el mundo
```

- [x] `mod tests` declarado en `src/game_systems.rs` con el patrón de `App` de cabecera — 2026-11-28
- [x] `calcular_linea_de_tiempo`: cola ordenada por velocidad (mayor → menor), `indice_actual == 0` — 2026-11-28
- [x] `sistema_movimiento_tactico`: la unidad activa se mueve al vecino Este y gasta 1 PA; sin PA no se mueve; cola vacía no panica — 2026-11-28
- [x] `sistema_economia_ronda`: mantenimiento (héroes no pagan), ingresos, balance en `tesoreria.dinero`, reset de PA a `maximos` — 2026-11-28
- [x] Verificación: `cargo test game_systems::tests` en verde (5 tests) — 2026-11-28

Nota: los sistemas aún no están registrados en `main.rs`; irrelevante, cada test monta su propio `App`.

## Fase 3 — Convenciones y documentación viva

- [x] Nombres de test en castellano descriptivos (p. ej. `obtener_vecino_envuelve_la_direccion`) y `///` corto por test (aplicado al escribirlos) — 2026-11-28
- [x] Añadir a `AGENTES.md` (sección Comandos): `cargo test`, `cargo test hex_grid::tests`, `cargo test game_systems::tests::nombre` + nota `MinimalPlugins` — 2026-11-28
- [x] Marcar en `TODO.md` (sección "Tests Unitarios") lo completado — 2026-11-28

## Fase 4 — Futuro (fuera de este plan, no marcar)

- Tests de guardado/carga RON (paso 015; quizá exijan split `lib.rs`/`main.rs`).
- `#[derive(Debug, PartialEq, Eq)]` en `TipoTerreno` + método `obtener_terreno` en `TableroTactico` (ya en TODO) y sus tests.

## Orden de ejecución y verificación final

- [x] 1. Fase 1 → `cargo test hex_grid::tests` verde (15/15) — 2026-11-28
- [x] 2. Fase 2 → `cargo test game_systems::tests` verde (5/5) — 2026-11-28
- [x] 3. Regresión: verificado con `cargo check --features bevy/dynamic_linking` (compila sin errores; no se lanzó la ventana del juego en esta sesión) — 2026-11-28
- [x] 4. Fase 3 (docs + TODO) — 2026-11-28
- [x] `cargo test` completo en verde al terminar: 20 passed, 0 failed — 2026-11-28

Ningún paso modificó código de producción: solo se añadieron módulos de tests y se actualizaron docs.

> Nota de destino: el modo Plan de OpenCode escribe sus archivos en `C:\Users\blanc\.opencode\plan`. La convención del proyecto (`doc/todo/opencode/`) aplica a sesiones con agente Build; este archivo se mantiene sincronizado en `doc/todo/opencode/` y `hex_tactics/doc/todo/opencode/`.
