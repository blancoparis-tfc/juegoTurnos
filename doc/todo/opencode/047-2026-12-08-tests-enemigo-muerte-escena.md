# Plan 047 — Tests de la escena real: muerte del enemigo end-to-end + estadísticas del enemigo

> Plan de sesión de `hex_tactics` (2026-12-08). Correlativo 047 (el 046 es el arreglo de
> `Experiencia` en la escena, commiteado en `8f830b7`). Origen: revisión del método
> `configurar_escena` tras el 046 — la guarda comprueba la **existencia** de `Experiencia`,
> pero ningún test prueba que el daño **fluza** de verdad en la escena real.

## Contexto (estado verificado el 2026-12-08)

- `main::tests` tiene 6 tests (crate 110 en verde). Huecos detectados:
  1. **Ningún test ejercita `procesar_combate` + `gestionar_bajas` sobre las unidades de la
     escena real** — los 20 tests de combate usan su propio andamiaje (que sí spawnea
     `Experiencia`); esa divergencia fue justo la causa del bug del doc 010.
  2. Las estadísticas del **enemigo** de `(1,0)` no se afirman en ningún test
     (`el_heroe_y_el_soldado_tienen_sus_estadisticas` solo cubre `(0,1)` y `(0,2)`).
  3. La guarda de `Experiencia` no afirma los **valores iniciales** (xp=0, nivel=0).
  4. Docstring obsoleto del helper `entidad_unidad_en`: «las **dos** fichas… (0,1) y (0,2)».

- Números de diseño del enemigo (doc 010 / `main.rs:172-199`): vida 50/50, velocidad 12,
  PA 2/2, `PerfilCombate { dano_base: 18, defensa_base: 5, rasgos: [Distancia],
  bando_jugador: false }`, `Elevacion::Llanura`.
- Daño del héroe contra el enemigo (verificado en el 046 y en ejecución real):
  25 × (1 + 0.25 rasgo Infantería>Ligera vs Distancia + 0.15 altura Colina>Llanura)
  = 35 → 35 − 5 defensa = **30 de daño/golpe**. 50 → 20 → muerte en el 2.º golpe.
- XP: +10 por combatir (1.º golpe, no mata) y +50 por last-hit (2.º) → **60** en total.
- Andamiaje a reutilizar: patrón `OrdenPrueba`/`gatillo_ataque` de la batería de combate
  (`combat_system.rs:250-308`): recurso con la orden + sistema gatillo que escribe el
  `EventoAtaque` delante de `procesar_combate` y se borra a sí mismo. Los mensajes escritos
  por un sistema anterior de la misma corrida son legibles por los posteriores (cursor por
  sistema, verificado con bevy-manual 0.20.1 y probado por los 20 tests de combate).

## Paso 1 — Tests nuevos y extendidos (`src/main.rs`, `mod tests`)

- [x] Imports de test: ya no hizo falta — `EventoAtaque`, `EventoUnidadEliminada`,
      `procesar_combate`, `gestionar_bajas` y `RasgoCombate` se importan en la cabecera de
      `main.rs` para producción y `use super::*` los alcanza desde `mod tests`. — 2026-12-08
- [x] Andamiaje nuevo en `mod tests`: recurso `GolpePendiente { atacante, defensor }` +
      sistema `gatillo_golpe` (escribe el `EventoAtaque` y se elimina el recurso) + helper
      `app_escena_con_combate()` = `app_escena()` + los 2 `add_message` + cadena `Update`
      (`gatillo_golpe → procesar_combate → gestionar_bajas`). — 2026-12-08
- [x] Test `el_enemigo_de_la_escena_muere_en_dos_golpes`: golpe 1 → `vida_actual == 20` y
      XP 10; golpe 2 → entidad despawneada (`get::<Estadisticas>` es `None`, patrón de la
      batería de combate) y XP 60. — 2026-12-08
- [x] Test `el_enemigo_tiene_sus_estadisticas`: vida 50/50, velocidad 12, PA 2/2,
      `PerfilCombate` completo (18/5, `[Distancia]`, `bando_jugador: false`),
      `Elevacion::Llanura` y `Transform` sobre el píxel de `(1,0)` con Z=10. — 2026-12-08
- [x] Extendida `toda_unidad_de_la_escena_lleva_experiencia`: `(xp_actual, nivel) == (0, 0)`
      en las 3 unidades. — 2026-12-08
- [x] Docstring de `entidad_unidad_en` corregido («las tres fichas… (0,1), (0,2) y (1,0)»). — 2026-12-08
- [x] `cargo test` → **112 en verde** (8 en `main::tests`); `cargo check` → los mismos 8
      `dead_code` de siempre, ninguno nuevo. — 2026-12-08

## Paso 2 — Documentación (`doc/tests/bateria-tests-main.md`)

- [x] Cabecera: **8 tests** (de 112) y mención de la integración de muerte y las
      estadísticas del enemigo. — 2026-12-08
- [x] Tabla: **2 filas nuevas** con su columna «Figura» (regla 1:1) y fila de la guarda
      actualizada (valores iniciales); andamiaje con 2 filas nuevas (`GolpePendiente` +
      `app_escena_con_combate`). — 2026-12-08
- [x] Los 2 embeds nuevos con pie cursivo + pie de la guarda actualizado; «Qué NO cubre»
      reescrito (lógica de combate en profundidad y purga de cola). — 2026-12-08

## Paso 3 — SVGs (regla 1:1)

- [x] Nuevo `main-el_enemigo_de_la_escena_muere_en_dos_golpes.svg`: cadena encadenada,
      golpe 1 (vida 50→20, +10 XP), golpe 2 (`EventoUnidadEliminada` → despawn, +50 XP → 60). — 2026-12-08
- [x] Nuevo `main-el_enemigo_tiene_sus_estadisticas.svg`: hex rojo (1,0) con sus números. — 2026-12-08
- [x] Actualizado `main-toda_unidad_de_la_escena_lleva_experiencia.svg`: aserción de
      `(xp_actual, nivel) == (0, 0)`. — 2026-12-08
- [x] Verificación: los 3 XML parsean con `viewBox`; `verificar-1a1.py` → **1:1 EN VERDE**
      (112 ↔ 112; 117 figuras / 112 citas); revisión **visual** con Edge headless (sin
      recortes, solapes ni glifos tofu). — 2026-12-08

## Paso 4 — Mapa de arquitectura ECS (`doc/arquitectura/readme.md`)

- [x] Cabecera: 112 tests, plan 047 y la muerte end-to-end mencionada. — 2026-12-08
- [x] Filas actualizadas: `configurar_escena` (batería 6→8), `Experiencia` (guarda +
      integración), `procesar_combate` y `gestionar_bajas` (integración de escena real) y la
      cadena de combate (verificación end-to-end del 047). — 2026-12-08
- [x] Greps del pie: sin cambios (no nace ningún `derive` de producción; `GolpePendiente`
      es un recurso **de test**, como `OrdenPrueba`). — 2026-12-08

## Paso 5 — Cierre

- [x] `TODO.md`: fila de combate con la cobertura de la muerte en escena real y fila de
      spawn actualizada a las 3 unidades / 8 tests. — 2026-12-08
- [x] `cargo test` → **112 en verde**; `verificar-1a1.py` → **1:1 EN VERDE** (112 ↔ 112). — 2026-12-08
- [x] Plan firmado y **commit único** con push a `origin main` (`0d0dad9`). — 2026-12-08
- [x] **NO commiteado** el WIP ajeno del plan 043 (`AGENTES.md`, `doc/tdd/`,
      `doc/todo/opencode/043-*.md`). — 2026-12-08

## Fuera de alcance (deuda que queda apuntada)

- Purga de `ColaIniciativa` tras la muerte (`limpiar_cola_iniciativa`, doc 011 — deuda 12 del
  mapa ECS): su test iría en la batería de `game_systems`, no aquí.
- El enemigo no tiene IA (actúa solo si el jugador le da turno; nada lo mueve/ataca).