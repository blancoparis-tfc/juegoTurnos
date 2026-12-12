# Plan 071 — Bump de `pathfinding` a 4.17.0 (docs de las partes + Cargo)

> Fecha: 2026-12-12 · Estado: ✅ completado · Petición del humano: actualizar los
> documentos de las partes para que reflejen que la librería `pathfinding` se usa con
> la versión `4.17.0`.

## Contexto verificado (2026-12-12)

- `pathfinding 4.17.0` es la última versión publicada en crates.io (2026-11-30);
  el `Cargo.toml` pedía `"4.11"` y el `Cargo.lock` tenía resuelta la 4.16.0.
- Referencias a `4.11` localizadas con grep en `doc/` y `Cargo.toml`: 3 documentos +
  el manifiesto. No hay otras menciones con número de versión.
- Mapa de arquitectura ECS revisado con los greps del pie de `doc/arquitectura/readme.md`
  (45 `derive`, 38 registros en `main.rs` contando tests): al día; el humano confirmó
  que no hay que sincronizarlo (este cambio no toca código ECS).

## Tareas

- [x] `doc/Parte1-Esqueleto/001-guia-configuracion.md:30` — `pathfinding = "4.11"` →
  `"4.17.0"` (bloque `[dependencies]` del paso 001). — 2026-12-12
- [x] `doc/Parte2-motor-ia/020-Algoritmo-pathfinding.md:22` — `pathfinding = "4.11"` →
  `"4.17.0"` (requisitos del paso 020). — 2026-12-12
- [x] `doc/gdd/07-ia-enemiga.md:5` — «el crate `pathfinding = 4.11`» →
  «`pathfinding = 4.17.0`» (se hizo por coherencia: el GDD fotografía el `Cargo.toml`). — 2026-12-12
- [x] `Cargo.toml:8` — `pathfinding = "4.11"` → `"4.17.0"` (decisión del humano:
  llevar docs + manifiesto + lock en el mismo cambio). — 2026-12-12
- [x] `TODO.md:10` y `:83` — las dos filas que citan «`pathfinding 4.11`» pasan a
  «4.17.0» ( describen el estado actual del `Cargo.toml`). — 2026-12-12
- [x] `cargo update -p pathfinding` — lock 4.16.0 → 4.17.0 (desaparece la deps
  `integer-sqrt`, ya no la usa 4.17). — 2026-12-12
- [x] Verificación: `cargo check --features bevy/dynamic_linking` en verde (solo los
  avisos de código muerto preexistentes). — 2026-12-12

## Notas

- El crate `pathfinding` sigue sin usarse en el código (el A\* llega con el paso 020 de
  la Parte 2); el bump es de manifiesto y docs, sin impacto en `src/`.