# AGENTS.md

Hex Tactics: un juego táctico por turnos en Rust + Bevy, construido siguiendo una guía de documentación numerada paso a paso.

> **Nota (2026-12-09):** este fichero es la única fuente de instrucciones del repo — fusiona el antiguo envoltorio `AGENTS.md` y `AGENTES.md` (todo en español, como el repo). OpenCode carga `AGENTS.md` automáticamente, así que `opencode.json` ya no declara `instructions`.

## Estructura

- El directorio de trabajo es la **raíz del repo**: aquí vive el único crate de Rust (ejecutable único, `Cargo.toml` y `src/main.rs` en primer nivel). Todos los comandos de cargo se ejecutan aquí. (Desde 2026-11-29 el crate ya no está en la subcarpeta `hex_tactics/`; puede quedar la carpeta vacía en disco — git no guarda directorios vacíos — ignórala.)
- `doc/` — guía de construcción paso a paso, en un **único árbol** (la copia duplicada en la raíz quedó eliminada el 2026-11-29; ya no hay que sincronizar espejos).
- `doc/tests/` — documentación de los tests: una batería por archivo (p. ej. `bateria-tests-hex-grid.md`) con sus diagramas en una subcarpeta homónima (`bateria-tests/*.svg`). `doc/conceptos/` queda solo para teoría (tablero hexagonal, coordenadas cúbicas, invariantes…).
- `doc/conceptos/` — teoría agrupada por tema en carpetas con `readme.md` como guía (p. ej. `conceptos/hex_grid/`): los diagramas van en `assets/`, y los de un readme concreto en `assets/<nombre-del-md>/` (p. ej. `assets/readme/`).
- `doc/tdd/` — **documento de diseño técnico (TDD)**: fotografía de lo que ya está implementado en `src/` (módulos, turnos, combate, render), con sus SVGs explicativos; enlaza el GDD (reglas), el mapa de arquitectura (inventario) y las baterías de tests, sin duplicarlos. Empieza por `doc/tdd/readme.md`.
- `doc/todo/opencode/` — planes de sesión en formato `NNN-AAAA-MM-DD-<slug>.md` (ver "Planificación y todos").
- `doc/informes/` — informes puntuales de análisis (revisiones de código, auditorías…) guardados **para más adelante**: no se ejecutan ni se signan como los planes; cuando se actúa sobre un punto se abre un plan propio.
- `doc/arquitectura/` — **mapa vivo de la arquitectura ECS** (`readme.md` + SVG en `assets/readme/`): inventario de componentes, recursos, mensajes y sistemas con `archivo:línea`, escritores/lectores y deudas. Ver la regla de mantenimiento en «Mapa de arquitectura ECS (obligatorio mantener)».
- `doc/gdd/` — **GDD (contrato de diseño)** destilado de los 48 pasos (001–048): reglas y números exactos del juego, con estado ✅/📝/💡 por mecánica y matriz de trazabilidad paso↔sección. Empieza por `doc/gdd/readme.md`. Regla de mantenimiento al final de ese readme: al completar un paso, pasar su mecánica de 📝 a ✅ allí; los números de diseño viven solo en el GDD (los pasos históricos no se reescriben).
- `TODO.md` — lista actual de lo que está implementado frente a lo pendiente. Confía en ella (y en el código) para conocer el estado real; los documentos describen el estado *objetivo*, en el que el código va por detrás.

## Cómo se trabaja aquí

- El desarrollo sigue los documentos numerados estrictamente en orden: primero `doc/Parte1-Esqueleto/` (001–019), luego `doc/Parte2-motor-ia/` (IA/pathfinding/cámara), `doc/Parte3-musica/`, `doc/Parte4-arquitectura/` y `doc/Parte5-imagines/` (gráficos). Empieza por `doc/Parte1-Esqueleto/readme.md` para ver la hoja de ruta.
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
- **Trazas (decisión 2026-12-07, plan 039)**: el proyecto se queda con el stack ya integrado — `tracing` → `LogPlugin` de Bevy (que instala `tracing-subscriber` con salida a `stdout`) — sin añadir dependencias nuevas (nada de OpenTelemetry; si algún día hacen falta trazas persistentes, el siguiente paso sería `tracing-appender` como capa del subscriber). El `LogPlugin` va **configurado explícitamente en `main.rs`**: `level: Level::INFO` y `filter: "warn,wgpu=error,bevy_render=warn,hex_tactics=info"` — las trazas del crate `hex_tactics` (⏭️ 👉 🔄 ⚔️ 💰…) se ven siempre y el ruido de dependencias queda acotado. **`RUST_LOG` anula esa configuración si se define** (mismo filtro por directive de `EnvFilter`, p. ej. `$env:RUST_LOG = "info,wgpu=error"`). Excepciones documentadas: las trazas de `combat_system` (⚔️ ventaja de rasgo, ⛰️ bono de altura) y las tres de diagnóstico de `render_system` (indicadores de rango, `render_system.rs:211/227/244`) están en nivel `trace` **a propósito** (depuración profunda); solo se ven con `$env:RUST_LOG = "hex_tactics=trace"` — ojo, las de render se emiten **cada frame** y a `TRACE` inundan la consola. Nota: en tests (`MinimalPlugins`) no hay subscriber y los `info!` se descartan — los tests verifican espías, no logs.
- El orden de los sistemas de Bevy importa: `calcular_linea_de_tiempo` debe ejecutarse antes que `sistema_movimiento_tactico`.

## Documentación visual (diagramas y tableros de ejemplo)

Al documentar cualquier cosa (pasos, conceptos, GDD, baterías de tests), las ilustraciones siguen estas reglas:

- **SVGs en ficheros separados**, referenciados en el Markdown con ruta relativa (`![descripción](assets/…/nombre.svg)`) — es lo que renderiza la preview de Markdown de **Zed**. Nunca SVG inline, ni Mermaid, ni diagramas con JS o `<image>`. Los ejemplos con **tableros hexagonales** van también en su propio SVG.
- Dónde viven: dentro de la carpeta del documento, en `assets/<nombre-del-md>/` para el readme guía (p. ej. `conceptos/sistema_combate/assets/readme/`) o `assets/` a secas; las baterías de tests usan `doc/tests/bateria-tests/` con prefijo del módulo (p. ej. `combate-*.svg`) para no colisionar.
- Hoja de estilo común (hex pointy-top radio 15): `viewBox` autoescalado con `width="100%"`, fondo oscuro `#0f172a` redondeado (`rx="12"`), hex vacíos rellenos `#1e293b` y borde `#334155`, texto embebido con fuente system-ui; acentos cian `#38bdf8` (jugador/ataque), ámbar `#f59e0b` (altura/avisos), rojo `#f87171` (enemigo/muerte), verde `#4ade80` (acierto/sistema), azul `#60a5fa`. Para situar el hex `(q, r)`: `x = 26·(q + r/2)`, `y = −22.5·r`, polígono `points="0,-15 13,-7.5 13,7.5 0,15 -13,7.5 -13,-7.5"`.
- Evita glifos que salen como tofu (☾ ① ② ③ y emoji en texto pequeño); ✓ ✗ ▲ · «» son seguros.
- Anti-duplicación: la geometría cúbica ya está dibujada en `doc/conceptos/hex_grid/assets/readme/` — enlázala, no la redibujes; los números de diseño canónicos viven solo en el GDD (los conceptos y tests enlazan y, si muestran cifras del código actual que difieren del GDD, lo dicen explícitamente).
- Verificación obligatoria antes de firmar casillas de un plan: cada SVG nuevo parsea como XML y tiene `viewBox` (p. ej. `[xml](Get-Content …)` en PowerShell), todas las rutas `![]()` y enlaces del md resuelven a archivo existente, y los SVG se revisan **visualmente** en navegador (corregir recortes, desbordes, solapamientos y glifos tofu).

## Mapa de arquitectura ECS (obligatorio mantener)

`doc/arquitectura/readme.md` es el inventario de todo lo que Bevy registra o podría registrar
(componentes, recursos, mensajes, sistemas y sus relaciones) más sus figuras en
`doc/arquitectura/assets/readme/`. Es una fotografía del código con `archivo:línea`: **la fuente
de verdad es `src/`**, el doc la describe.

- **Al abrir la sesión, PREGUNTAR**: antes de ponerte a trabajar, ejecuta los greps del pie de
  `doc/arquitectura/readme.md`, compáralos con las tablas del doc y **pregunta al humano si quiere
  que se actualice el mapa de arquitectura** en esta sesión (usa la herramienta de preguntas, no lo
  asumas). En el question incluye qué ha cambiado desde la última fotografía — `derive` nuevos o
  borrados, registros ganados o perdidos en `main.rs`, firmas modificadas, líneas citadas
  desfasadas — para que la respuesta sea informada. Si está al día, dilo en una línea y aun así
  deja la pregunta abierta. Si acepta, sincroniza doc y figuras **antes** de tocar código; si la
  rechaza, sigue con lo suyo y deja la desincronización detectada apuntada en el plan de sesión.
- **Qué dispara la actualización** (además de la pregunta de arranque): crear, modificar o borrar
  cualquier `#[derive(Component)]`, `#[derive(Resource)]`, `#[derive(Message)]` o sistema; cambiar
  quién lee/escribe uno de esos tipos (firmas de `Query`/`Res`/`MessageReader`…); y cualquier
  registro en `main.rs` (`add_systems`, `add_message`, `insert_resource`, `init_resource`).
- **Qué hay que tocar**: la fila de la tabla correspondiente (con las líneas reales del código) y
  la figura afectada; si cambia la estructura de módulos o el mapa de relaciones, también
  `mapa-general.svg`. Las figuras se generan con geometría calculada y se verifican igual que el
  resto de SVG (sección «Documentación visual»).
- **Cuándo**: en el **mismo commit** del cambio de código, junto con el plan de sesión.
- **Verificación mínima**: los greps del pie de `doc/arquitectura/readme.md` (recuento de
  `derive(Component|Resource|Message)` y de registros en `main.rs`) deben coincidir con las filas
  de las tablas.

## Planificación y todos

- Todo plan o lista de tareas (todos) que genere la sesión se escribe en `doc/todo/opencode/` como `NNN-AAAA-MM-DD-<slug>.md`, con casillas `- [ ]` / `- [x]`. `NNN` es un correlativo de 3 dígitos por antigüedad (el primer plan del proyecto es `001`; el siguiente es el mayor número existente + 1). Se actualiza el mismo archivo conforme se avanza (una sesión = un archivo). Ver `doc/todo/opencode/README.md`.
- **El agente que ejecuta un plan es responsable de marcar sus casillas**: al completar cada paso, poner `[x]` en el archivo del plan (solo si quedó verificado) y firmar la línea con la fecha `— AAAA-MM-DD`. Si la sesión termina con el plan a medias, dejarlo guardado con el progreso real.
- Si el plan cambia el roadmap del proyecto, reflejarlo también en `TODO.md`.

## Git

- Rama `main`, con push a `origin`. No hay flujo de PR/CI configurado; los commits se hacen directamente con mensajes cortos en imperativo (mezcla de español/inglés).