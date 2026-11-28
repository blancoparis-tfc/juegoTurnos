# Plan: mover el crate `hex_tactics` a la raíz del repositorio

Sesión del 2026-11-29. Objetivo: que la raíz git (`C:\juegos\repositorios\juegoTurnos\`) sea la base del proyecto Rust — `Cargo.toml`, `src/`, `doc/` en primer nivel — para que Zed y todo lo demás funcionen sin la subcarpeta. **Sin reescribir historia** (no se usa `subtree split` ni force-push): dos commits normales.

**Estado: EJECUTADO — commits `477dcc4` y `22a4d1b`; `cargo test` 20/20 desde la raíz; git detecta todo como renombramientos. Queda la verificación manual en Zed.**

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado. Al ejecutarlo, copiar este plan a `doc/todo/opencode/006-2026-11-29-mover-crate-a-raiz.md` — **a partir de ahora una sola copia**, el árbol espejo desaparece con este plan.

## Contexto verificado

- El usuario ya borró a mano la copia raíz de `doc/` → 81 deletaciones pendientes en `git status`; su contenido está íntegro en `hex_tactics/doc/` (árboles verificados idénticos por hash, 81 archivos).
- Trackeado en `hex_tactics/`: `src/`, `doc/`, `Cargo.toml`, `Cargo.lock`, `AGENTES.md`, `README.md`, `TODO.md`, `opencode.json`, `deriva-hexagonal.svg`.
- Colisión de nombres en Windows: raíz tiene `Readme.md` (placeholder de una línea) y `hex_tactics/README.md` (el README bueno). Hay que borrar el placeholder **antes** de subir el bueno.
- `target/` no está trackeado (gitignore `target/`); es caché de compilación y se mueve con `Move-Item`, no con git.
- `.zed/settings.json` y `.gitignore` ya viven en la raíz y siguen sirviendo.

## Commit 1 — `Elimina la copia duplicada de doc/ en la raíz`

- [x] Staging de las 81 deletaciones ya hechas (`git add -A doc`) y commit. Confirmar antes que `hex_tactics/doc/` tiene los mismos 81 archivos. — 2026-11-29 (477dcc4, 81 archivos, −9822 líneas; mensaje enmendado para la tilde)

## Commit 2 — `Mueve el crate hex_tactics a la raíz del repositorio`

### Orden de movimientos (obligatorio por la colisión de mayúsculas)

- [x] `git rm Readme.md` (placeholder "Ejemplo de juego de turnos") — 2026-11-29
- [x] `git mv hex_tactics/README.md README.md` — 2026-11-29 (orden respetado: placeholder borrado antes)
- [x] `git mv` a la raíz: `src`, `doc`, `Cargo.toml`, `Cargo.lock`, `AGENTES.md`, `opencode.json`, `TODO.md`, `deriva-hexagonal.svg` — 2026-11-29 (93 renombramientos + README)
- [x] `Move-Item hex_tactics\target .\target` (mover, no borrar: evita recompilar Bevy) y borrar el directorio `hex_tactics/` vacío — 2026-11-29 (target movido y reutilizado: cargo no recompiló; el directorio vacío quedó retenido por otro proceso — sin contenido ni tracked, se borrará solo o con la carpeta cerrada en Zed)

### Actualizar referencias a la estructura vieja

- [x] `AGENTES.md`: directorio de trabajo = raíz del repo (la línea "la raíz del repo git está un nivel más arriba" desaparece); **eliminar la regla de árboles espejo** (`doc/` y `../doc/`, el detalle de "49 archivos") porque ya solo hay un `doc/`; comandos cargo "desde la raíz" — 2026-11-29
- [x] `README.md`: el diagrama de "Estructura del Proyecto" pierde el prefijo `hex_tactics/` — 2026-11-29 (aprovechado para añadir `game_systems.rs` y `doc/` al diagrama)
- [x] `doc/tests/bateria-tests-hex-grid.md` y demas docs: revisar con grep que ninguna referencia viva mencione `hex_tactics/doc/...` como ruta (los planes 001-005 ya commiteados se dejan tal cual, registro histórico) — 2026-11-29 (1 referencia viva corregida: "# desde hex_tactics/" → "# desde la raíz del repo"; los guides Parte1-5 mencionan `hex_tactics/` como estructura pedagógica y no se tocan; AGENTES.md documenta el cambio)

## Verificación

- [x] `cargo test` **desde la raíz** (`C:\juegos\repositorios\juegoTurnos\`) → 20/20 — 2026-11-29 (sin recompilar: el target/ movido sirvió)
- [x] `git status` limpio tras el commit 2; `git log --oneline -3` muestra los 2 commits nuevos — 2026-11-29 (477dcc4, 22a4d1b)
- [x] `git rev-list --count origin/main..main` = 15 (13 + 2), sin push — 2026-11-29
- [ ] (Manual, humano) reabrir la carpeta en Zed y comprobar que rust-analyzer arranca con el crate (la config actual de `.zed/settings.json` ya no tiene bloque `paths`: no hay nada que limpiar, solo verificar)

## Estructura resultante

```text
C:\juegos\repositorios\juegoTurnos\   ← raíz git = crate Rust
├── .git/  .zed/  .gitignore
├── Cargo.toml  Cargo.lock
├── src/            main.rs, hex_grid.rs, game_systems.rs
├── doc/            Parte1..5, conceptos/, tests/, todo/opencode/  (UN árbol, sin espejo)
├── AGENTES.md  README.md  TODO.md  opencode.json
├── deriva-hexagonal.svg
└── target/         (ignorada)
```

## Notas

- Historia preservada: git detecta los ficheros como renombramientos (`R`) en el commit 2; los commits antiguos conservan las rutas viejas `hex_tactics/...` — aceptable, es el precio de no reescribir.
- Alternativa descartada: `git subtree split --prefix=hex_tactics` dejaría la historia entera sin subcarpeta, pero reescribe los 24 commits empujados y exige `git push --force`.
- Tras este plan, AGENTES.md describe un repo con un solo `doc/`: **la convención de duplicar árboles queda derogada** para futuras sesiones.
