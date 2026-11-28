# AGENTES.md

Hex Tactics: un juego táctico por turnos en Rust + Bevy, construido siguiendo una guía de documentación numerada paso a paso.

## Estructura

- El directorio de trabajo es la **raíz del repo**: aquí vive el único crate de Rust (ejecutable único, `Cargo.toml` y `src/main.rs` en primer nivel). Todos los comandos de cargo se ejecutan aquí. (Desde 2026-11-29 el crate ya no está en la subcarpeta `hex_tactics/`.)
- `doc/` — guía de construcción paso a paso, en un **único árbol** (la copia duplicada en la raíz quedó eliminada el 2026-11-29; ya no hay que sincronizar espejos).
- `doc/tests/` — documentación de los tests: una batería por archivo (p. ej. `bateria-tests-hex-grid.md`) con sus diagramas en una subcarpeta homónima (`bateria-tests/*.svg`). `doc/conceptos/` queda solo para teoría (tablero hexagonal, coordenadas cúbicas, invariantes…).
- `doc/conceptos/` — teoría agrupada por tema en carpetas con `readme.md` como guía (p. ej. `conceptos/hex_grid/`): los diagramas van en `assets/`, y los de un readme concreto en `assets/<nombre-del-md>/` (p. ej. `assets/readme/`).
- `TODO.md` — lista actual de lo que está implementado frente a lo pendiente. Confía en ella (y en el código) para conocer el estado real; los documentos describen el estado *objetivo*, en el que el código va por detrás.

## Cómo se trabaja aquí

- El desarrollo sigue los documentos numerados estrictamente en orden: primero `doc/Parte1-Esqueleto/` (001–019), luego Parte2 (IA/pathfinding/cámara), Parte3 (música), Parte4 (arquitectura/release) y Parte5 (gráficos). Empieza por `doc/Parte1-Esqueleto/readme.md` para ver la hoja de ruta.
- Cada documento de paso contiene el código y el archivo de destino a añadir — trátalo como la especificación, especialmente para las APIs de Bevy 0.20.1 (fija en `Cargo.toml`; no confíes en recuerdos de APIs de Bevy antiguos).
- Estado actual del código (~paso 003): existen `hex_grid.rs` (coordenadas cúbicas, invariante `q + r + s = 0`, distancia, 6 vectores de dirección fijos `VECINOS_DIRECCIONALES` 0–5) y `game_systems.rs` (componentes/recursos/sistemas de turnos), pero `main.rs` solo añade `DefaultPlugins` — los recursos (`ColaIniciativa`, `TesoreriaJugador`) y los sistemas **aún no están registrados** y generarán avisos de código muerto. La prioridad alta del TODO es conectarlos y crear unidades de prueba.

## Comandos

- Verifica después de cada paso con: `cargo run --features bevy/dynamic_linking` (este es el comando de desarrollo estándar del proyecto; `cargo run` a secas también funciona pero recompila Bevy estáticamente cada vez).
- Las compilaciones de distribución/release NO deben incluir `dynamic_linking` (ver `doc/Parte4-arquitectura/038-*`) — el ejecutable buscaría DLLs externas de Bevy en el equipo del usuario.
- Tests: `cargo test` (desde la raíz del repo); un módulo: `cargo test hex_grid::tests`; un test concreto: `cargo test game_systems::tests::nombre`. Los tests de sistemas Bevy montan su propio `App` con `MinimalPlugins` — **nunca `DefaultPlugins`** en tests (abriría ventana y audio).
- Sin CI y sin configuración de lint/clippy. No hay pasos de codegen ni de orden de lockfile; `Cargo.lock` está versionado.
- La primera compilación tarda varios minutos (Bevy); el `[profile.dev] opt-level = 1` + `opt-level = 3` para dependencias en `Cargo.toml` es deliberado — no lo elimines.

## Convenciones

- Todos los identificadores, comentarios, documentos y mensajes de consola están en **español** (`Unidad`, `PosicionHex`, `sistema_movimiento_tactico`). Mantén ese estilo en el código nuevo.
- Los sistemas registran mensajes con `tracing::info!` y emojis (🏃 ⚔️ 💰); los "ejemplos prácticos" de los documentos verifican cada paso comprobando estas trazas de consola, así que conserva los mensajes de log al editar sistemas.
- El orden de los sistemas de Bevy importa: `calcular_linea_de_tiempo` debe ejecutarse antes que `sistema_movimiento_tactico`.

## Planificación y todos

- Todo plan o lista de tareas (todos) que genere la sesión se escribe en `doc/todo/opencode/` como `NNN-AAAA-MM-DD-<slug>.md`, con casillas `- [ ]` / `- [x]`. `NNN` es un correlativo de 3 dígitos por antigüedad (el primer plan del proyecto es `001`; el siguiente es el mayor número existente + 1). Se actualiza el mismo archivo conforme se avanza (una sesión = un archivo). Ver `doc/todo/opencode/README.md`.
- **El agente que ejecuta un plan es responsable de marcar sus casillas**: al completar cada paso, poner `[x]` en el archivo del plan (solo si quedó verificado) y firmar la línea con la fecha `— AAAA-MM-DD`. Si la sesión termina con el plan a medias, dejarlo guardado con el progreso real.
- Si el plan cambia el roadmap del proyecto, reflejarlo también en `TODO.md`.

## Git

- Rama `main`, con push a `origin`. No hay flujo de PR/CI configurado; los commits se hacen directamente con mensajes cortos en imperativo (mezcla de español/inglés).
