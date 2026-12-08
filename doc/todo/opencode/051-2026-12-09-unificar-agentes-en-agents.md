# Plan 051 — Unificar AGENTES.md en AGENTS.md (fichero único de instrucciones)

**Fecha:** 2026-12-09 · **Área:** raíz del repo (`AGENTS.md`, `AGENTES.md`, `opencode.json`), referencias vivas en `doc/`, un comentario en `src/game_systems.rs` y el pie de `doc/arquitectura/readme.md`.

**Pedido del humano:** «puedes unificar el fichero AGENTES.md con AGENTS.md y dejar todo en AGENTS.md».

**Contexto:** `AGENTS.md` era un envoltorio que apuntaba a `AGENTES.md` (instrucciones completas en español). OpenCode carga `AGENTS.md` automáticamente y `instructions` en `opencode.json` solo declara ficheros *adicionales*, así que tras la fusión la entrada se elimina. Decisiones del humano al arrancar la sesión:

- **Sí** a refrescar el pie del mapa de arquitectura: desde el plan 050 hay 32 derives, no 30 (`GolpePendiente` y `FinsDeRondaDetectados` de `main.rs` sin reflejar).
- **Un único commit** con la fusión + el WIP sin commitear de `opencode.json` (servidor MCP `windows-mcp`).

## Pasos

- [x] 1. Fusión: volcar el contenido de `AGENTES.md` en `AGENTS.md` (H1 `# AGENTS.md`, contenido íntegro + nota de procedencia) y borrar `AGENTES.md` (`git rm`). — 2026-12-09
- [x] 2. `opencode.json`: eliminar `"instructions": ["AGENTES.md"]` (`AGENTS.md` se carga solo; el resto del fichero, incluido el WIP de `windows-mcp`, intacto). — 2026-12-09
- [x] 3. Referencias vivas `AGENTES.md` → `AGENTS.md`: `TODO.md`, `src/game_systems.rs` (comentario), `doc/tdd/readme.md` (enlace), `doc/arquitectura/readme.md` (5 menciones en 4 líneas), `doc/conceptos/turnos/readme.md`, `doc/conceptos/sistema_combate/curva-de-nivel.md`, `doc/conceptos/sistema_combate/stacking-de-modificadores.md`, `doc/conceptos/ecs/schedules-y-cadenas.md` (2), `doc/gdd/readme.md`, `doc/gdd/11-arquitectura.md`, `doc/informes/2026-12-08-revision-codigo.md`, y el texto de 2 SVGs (`cadena-startup-update.svg`, `mapa-tdd.svg`). Los planes históricos de `doc/todo/opencode/` NO se reescriben (convención). — 2026-12-09
- [x] 4. Mapa ECS (aprobado por el humano): refrescar el pie de `doc/arquitectura/readme.md` — «10 andamios» → «12», añadir `GolpePendiente` y `FinsDeRondaDetectados` (main.rs), «30 líneas» → «32 líneas». — 2026-12-09
- [x] 5. Verificación: grep `AGENTES` solo deja planes históricos (+ la nota de procedencia de `AGENTS.md` y este plan) ✓; los 2 SVG editados parsean como XML ✓ (el swap es texto de 10→9 caracteres con anclaje middle/start: sin riesgo de desborde, no hace falta revisión en navegador); `cargo check` termina limpio (8 avisos dead_code preexistentes; el cambio en `src/` es solo un comentario) ✓; los enlaces `../../AGENTS.md` de `doc/tdd/readme.md` y `doc/arquitectura/readme.md` resuelven ✓. — 2026-12-09
- [x] 6. Commit único (fusión + referencias + pie del mapa + plan 051 + el WIP de `windows-mcp`), sin push salvo orden. — 2026-12-09 (este commit)

## Observaciones (fuera de alcance)

- La bala «Estado actual del código (~paso 003)» de las instrucciones está muy desfasada (el código va por los planes 050+); merece una sesión propia de refresco.
- `doc/todo/opencode/hex_tactics/` es un directorio vacío sin trackear; ignorable (git no guarda directorios vacíos).