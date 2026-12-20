# Plan 090 - Limpieza interna de `src/main.rs` (imports, comentarios y secciones)

> Fecha: 2026-12-20 · Estado: **cerrado y pusheado** · Origen: petición del humano tras cerrar el plan 089
> («reorganizar el main.rs»). Alcance decidido en modo plan (2026-12-20): **solo limpieza
> interna** — sin ficheros nuevos, sin mover tests, `main()` sigue fluido; el sync de las citas
> vivas de docs va en el mismo commit.

## Contexto verificado (2026-12-20)

- `src/main.rs` (1341 líneas): 13 `mod` + 47 `use` (uno por símbolo; 3 globs: `save_system::*`,
  `ui_system::*`, `vfx_system::*`), `main()` fluido (62–182), código de escenario (184–317) y
  `#[cfg(test)] mod tests` (319–1341, 14 tests).
- Comentarios obsoletos: el comentario de `hex_grid` está puesto en `mod save_system` (línea 11);
  `vfx_system` dice «todavía sin registrar en el App» pero está cableado desde 085/086; los
  `// <-- Nuevo` de las líneas 86/96 están viejos; typo `renderizado,inputs` (línea 64).
- Los tests solo consumen de los globs `DatosCampana`, `desplegar_desde_reserva` y
  `EventoTextoFlotante` (vía `super::*`): todos quedan en la lista explícita de producción.
- `verificar-1a1.py` mapea `bateria-tests-main.md` → `src/main.rs`: los tests **deben** seguir ahí.
- Citas vivas exactas en HEAD que este cambio desplaza: `doc/arquitectura/readme.md` (líneas 44,
  82, 130 y 156), `TODO.md:62` y
  `doc/arquitectura/assets/readme/recursos-y-mensajes.svg:62`.
- **Fuera de alcance** (obsolescencia preexistente — snapshots de los planes 041/048/064, ya
  desfasadas en HEAD y no tocadas por el 089): citas de `doc/tdd/01-panorama-general.md` y
  `doc/tdd/03-turnos-y-movimiento.md`, `doc/conceptos/ecs/schedules-y-cadenas.md` +
  `cadena-startup-update.svg`, `doc/conceptos/control_camara/readme.md`, los informes y los planes
  viejos (registros históricos).

## Fase 1 — `src/main.rs`

- [x] Imports consolidados: un `use` por módulo con llaves y explícitos (sin globs), orden por
      ruta (`bevy` primero, luego `crate::*` alfabético); dentro de cada llave, primero los
      nombres que no empiezan en snake_case en orden alfabético y luego las funciones snake_case
      en orden alfabético; llaves multilínea donde la línea pase de ~100 columnas. 47 → 30 `use`
      (12 declaraciones). — 2026-12-20
- [x] Comentarios corregidos: el comentario de `hex_grid` vuelve a `mod hex_grid`; `save_system`
      gana un comentario propio; `vfx_system` pasa a «cableado en el App (planes 085/086)»; los
      `// <-- Nuevo` de recursos/evento se neutralizan con comentarios exactos; typo
      `renderizado,inputs`. — 2026-12-20
- [x] Banner de sección del escenario inicial (mismo estilo `//` que el banner de tests); nada
      más: `main()` y el orden/contenido de los registros intactos. — 2026-12-20

## Fase 2 — Verificación

- [x] `cargo test`: 344/344 en verde; los 6 warnings de producción preexistentes siguen siendo
      los mismos. — 2026-12-20
- [x] `python doc/tests/verificar-1a1.py`: EN VERDE (14 baterías, 344 citas). — 2026-12-20

## Fase 3 — Sync de citas vivas (mismo commit)

- [x] Recalcular las líneas reales tras el edit y actualizar: `doc/arquitectura/readme.md`
      (`configurar_escena` 190, `spawn_enemigo_actual`/`spawn_enemigo_con_ventaja` 219/266,
      `TemporizadorIA` 73, `Window` 54); `TODO.md:62` (rango 67-73);
      `recursos-y-mensajes.svg:62` (`main.rs:73`). El pie de greps del mapa no cambia
      (26 registros, 58 derives). — 2026-12-20
- [x] `medir-svg.py` en `recursos-y-mensajes.svg` (solo quedan los 3 desbordes preexistentes) y
      parseo XML de la figura. — 2026-12-20

## Fase 4 — Cierre

- [x] Commit corto en imperativo (código + docs + plan en el mismo commit, regla de AGENTS.md). — 2026-12-20 (commit `41cd398`)
- [x] Push a `origin/main` (confirmado por el humano el 2026-12-20). — 2026-12-20
- [x] Firmar este plan con fecha al cerrar la sesión (`— 2026-12-20`). — 2026-12-20