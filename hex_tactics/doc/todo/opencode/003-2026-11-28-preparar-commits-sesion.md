# Plan: preparar los commits de la sesión

Sesión del 2026-11-28. Objetivo: versionar todo el trabajo de la sesión (tests, config de agente, documentación conceptual y planes) en 6 commits temáticos en `main`, con mensajes en castellano y sin push.

**Estado: EJECUTADO — 6 commits en `main` (7ef2508 → a9de7f7), `cargo test` 20/20, árboles `doc/` idénticos (71 archivos) y `git status` limpio.**

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, y añade la fecha al final de la línea (p. ej. `- [x] ... — AAAA-MM-DD`). Un paso solo se marca si se verificó.

## Paso 0 — Sincronizar deriva previa de los árboles `doc/`

- [x] Copiar `explicacion_tablero_hexagonal.md` y `tablero_hexagonal_invariante.svg` de `hex_tactics/doc/conceptos/` a la raíz `doc/conceptos/` (son archivos del usuario, tal cual) — 2026-11-28
- [x] Verificar árboles `doc/` idénticos por hash (71 archivos) — 2026-11-28

## Paso 1 — Verificación de control

- [x] `cargo test` en verde (20/20) antes de commitear — 2026-11-28

## Los 6 commits (en este orden, mensajes en castellano imperativo)

- [x] **1** `Añade tests unitarios de hex_grid y game_systems` → `hex_tactics/src/hex_grid.rs`, `hex_tactics/src/game_systems.rs`, `hex_tactics/TODO.md` — 2026-11-28 (7ef2508)
- [x] **2** `Añade AGENTES.md y opencode.json para configurar el agente` → `hex_tactics/AGENTES.md`, `hex_tactics/opencode.json` — 2026-11-28 (2.º commit)
- [x] **3** `Documenta la batería de tests de hex_grid con 10 diagramas SVG` → `conceptos/bateria-tests-hex-grid.md` + `conceptos/bateria-tests/` (10 SVG), en ambas copias del árbol — 2026-11-28 (06196e1 enmendado con tilde; 22 archivos)
- [x] **4** `Añade la guía del tablero hexagonal y las coordenadas cúbicas` → `conceptos/tablero-hexagonal.md` + `conceptos/assets/coordenadas-cubicas.svg`, ambas copias — 2026-11-28 (c053a87; 4 archivos)
- [x] **5** `Añade notas conceptuales de desigualdad, deriva e invariante` (docs del usuario) → `desigualdadTriangular.{md,svg}`, `derivaAcumulativa.md`, `deriva-hexagonal.svg`, `explicacion_tablero_hexagonal.md`, `tablero_hexagonal_invariante.svg`, ambas copias, + `hex_tactics/deriva-hexagonal.svg` donde está (decidido: suelto en la raíz del crate) — 2026-11-28 (f4624d4; 13 archivos)
- [x] **6** `Añade la convención y los planes 001-003 de doc/todo/opencode` → `doc/todo/opencode/` (README + 001 + 002 + este plan), ambas copias — 2026-11-28 (a9de7f7; 8 archivos)

## Cierre

- [x] `git status` limpio (todo versionado, nada pendiente) — 2026-11-28
- [x] `git log --oneline -6` muestra los 6 commits — 2026-11-28 (7ef2508, 32ac6bd, d08db17, c053a87, f4624d4, a9de7f7)
- [x] Sin push (main va 11 commits por delante de `origin/main`, el usuario empuja) — 2026-11-28

## Notas de diseño

- El commit 1 agrupa tests + `TODO.md` porque el TODO refleja el estado de esos tests: van atómicos.
- Los commits 3-5 separan la documentación por autoría/tema: la batería de tests (generada por la sesión), la guía conceptual del tablero (pedida por el usuario) y las notas conceptuales propias del usuario.
- El propio plan 003 se versiona en el commit 6. Las casillas del paso 6 y del cierre se marcan al completarse y se recogen con `git commit --amend` (commits locales sin push, enmendar es seguro).
