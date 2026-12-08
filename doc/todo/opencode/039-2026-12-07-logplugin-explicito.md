# Plan 039 — Configuración explícita del `LogPlugin` de Bevy (trazas al canal oficial)

Fecha: 2026-12-07
Origen: decisión de trazas del humano (opción 1: quedarse con el stack `tracing` →
`LogPlugin`/`tracing-subscriber`, ya documentada en `AGENTES.md` → «Convenciones»).

## Contexto y hallazgo previo

**Todas las trazas ya fluyen por el `LogPlugin` de Bevy.** La inspección (2026-12-07) encontró:

- 17 trazas en total, todas con macros de `tracing` (reexportadas por `bevy::log`): 9
  `info!`/`warn!` en `game_systems.rs`, 5 en `combat_system.rs` y **3 `bevy::log::trace!` en
  `render_system.rs:211/227/244`** (diagnóstico de «indicadores de rango»; el grep inicial por
  `tracing::…!` no las Veía — ojo, se emiten **cada frame**, a `TRACE` inundan la consola).
- 0 `println!`/`eprintln!`/`dbg!` activos en `src/` (solo un `//println!` comentado en
  `main.rs:25`).
- `DefaultPlugins` (usado en `main.rs`) instala `LogPlugin` → `tracing-subscriber` a `stdout`;
  `Cargo.toml` declara `tracing = "0.1"`.
- `main.rs` hoy configura solo `WindowPlugin`; el `LogPlugin` iba a sus defectos.

**Alcance aprobado por el humano**: configuración explícita del `LogPlugin` + limpieza; las dos
trazas `trace!` se **dejan en `trace` y solo se documentan** (no se promueven a `info!`).

API verificada contra Bevy 0.20.1 con bevy-manual:
`bevy::log::LogPlugin { filter: String, level: Level, custom_layer, fmt_layer, enable_tracy }`
y `bevy::log::Level` (reexport de `tracing::Level`). `RUST_LOG` anula la config del plugin.

## Tareas

- [x] **Fase 0 — Código** (`src/main.rs`) — 2026-12-07:
  - [x] Configuración explícita del `LogPlugin` en la cadena de `DefaultPlugins`
    (`level: Level::INFO`, `filter: "warn,wgpu=error,bevy_render=warn,hex_tactics=info"`) — 2026-12-07.
  - [x] Imports: `use bevy::log::{Level, LogPlugin};` — 2026-12-07.
  - [x] Quitado el `//println!("Hello, world!");` comentado (`main.rs:25`) — 2026-12-07.
  - [x] `cargo check` en verde (los mismos 16 avisos `dead_code` preexistentes, ninguno nuevo) — 2026-12-07.

- [x] **Fase 1 — Documentación** — 2026-12-07:
  - [x] Bala «Trazas (decisión 2026-12-07, plan 039)» de `AGENTES.md` → «Convenciones»:
    `LogPlugin` configurado explícitamente en `main.rs` (nivel `INFO`, filtro por defecto),
    `RUST_LOG` la anula si se define, y excepciones `trace` documentadas.
  - [x] Documentadas las trazas en `TRACE` a propósito: ⚔️/⛰️ de `combat_system.rs:117/123` y
    las tres de «indicadores de rango» de `render_system.rs:211/227/244` (se ven solo con
    `$env:RUST_LOG = "hex_tactics=trace"`; las de render se emiten cada frame).

- [x] **Fase 2 — Verificación** — 2026-12-07:
  - [x] `cargo run --features bevy/dynamic_linking` **sin** `RUST_LOG`: arranque limpio, sin
    pánico; el filtro acota el ruido (log: `%TEMP%\opencode\run-plan-039.log`) — 2026-12-07.
  - [x] Con `$env:RUST_LOG = "hex_tactics=trace"`: el override funciona y aparecen las trazas
    `TRACE` de `hex_tactics::render_system` (log: `%TEMP%\opencode\run-plan-039-trace.log`).
    Hallazgo: `render_system.rs` tenía 3 `bevy::log::trace!` que el grep inicial no cubría
    (17 trazas en total, no 14) — correcciones aplicadas al plan y a `AGENTES.md` — 2026-12-07.
  - [x] `cargo test`: 92/92 en verde (los tests con `MinimalPlugins` no instalan subscriber;
    los `info!` se descartan y los tests verifican espías — no cambia nada aquí) — 2026-12-07.
  - [x] Mapa de arquitectura: **no requiere actualización** (sin nuevos
    `derive`/sistemas/mensajes ni cambios de registros en `main.rs` — solo un `.set()` de plugin)
    — 2026-12-07.

- [x] **Fase 3 — Commit** — commit hecho — 2026-12-08 (commit único 15b5835 que cubre los planes 038-041) solo con OK explícito del humano (el commit del plan 038 sigue
  pendiente; decidir si se combina o va aparte).

## Fuera de alcance

- Promover las dos trazas `trace!` a `info!` (decisión del humano: dejarlas y documentar).
- Trazas persistentes (`tracing-appender`) y visores tipo `trailster`: solo idea futura,
  ya anotada en `AGENTES.md`.
- OpenTelemetry / telemetría distribuida: descartado.
- Cambiar el orden/nombres de los mensajes de log existentes (la convención de emojis se conserva).