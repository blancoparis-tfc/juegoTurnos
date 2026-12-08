# Plan 050 — Tests de la cola de iniciativa en la batería de `main`: muerte de la unidad activa

> Plan de sesión de `hex_tactics` (2026-12-09). Correlativo 050. Origen: revisión de
> `src/main.rs` pedida por el humano — la cola de iniciativa solo tenía dos tests a nivel de
> escena (orden de nacimiento y muerte del enemigo) y el caso «muere la unidad **activa** y no
> es la última», el más habitual en una partida real, no estaba testado en ningún nivel.
> **Alcance confirmado por el humano: solo `main.rs`** (el equivalente unitario en el Bloque 7
> de `game_systems` queda fuera de alcance).

## Contexto (estado verificado el 2026-12-09)

- Crate: **117 tests en verde** (`cargo test`); la batería de `main` documenta 8 tests
  (`doc/tests/bateria-tests-main.md`).
- `limpiar_cola_iniciativa` (`game_systems.rs:354`, doc 011, plan 049) tiene cubiertos en el
  Bloque 7 de `game_systems` la víctima detrás de la activa, delante, la última-en-su-turno,
  la ajena y la cola vaciada — pero **no la rama «víctima == activa y no última»**: ahí no
  dispara ninguna de las dos ramas del reajuste, el índice queda igual y el turno pasa
  implícitamente a la siguiente unidad de la cola.
- `el_enemigo_de_la_escena_muere_en_dos_golpes` solo afirma `len == 2` y «no contiene al
  enemigo»: no cierra el contrato de la purga (`indice_actual`, orden superviviente, ausencia
  de `EventoFinRondaGlobal`).
- Dos obsoletos en la batería de `main` (tema cola): la fila de andamiaje de
  `app_escena_con_combate()` (su cadena ya incluye `limpiar_cola_iniciativa` desde el plan
  049) y el bullet «Qué NO cubre todavía» que sigue diciendo que la purga «aún no existe —
  deuda 12» (cerrada el 2026-12-08).

## Tareas

- [x] **T1** — Espía `FinsDeRondaDetectados` + `contador_fins_de_ronda` en `main::tests`,
  engarzado al final de la cadena de `app_escena_con_combate()`. — 2026-12-09
- [x] **T2** — Reforzar `el_enemigo_de_la_escena_muere_en_dos_golpes`: `indice_actual == 0`
  (el héroe conserva el turno), orden superviviente `[héroe, soldado]` y 0 cierres de ronda.
  — 2026-12-09
- [x] **T3** — Nuevo test `el_heroe_activo_muere_y_el_turno_pasa_al_enemigo`: el enemigo abate
  al héroe activo (vida puesta a 5; daño 18 − 10 = 8, sin ventaja de rasgo ni de altura) →
  despawn, cola `[enemigo, soldado]`, `indice_actual == 0` apuntando al enemigo, 0 cierres de
  ronda y +50 XP de last-hit al enemigo. — 2026-12-09
- [x] **T4** — `cargo test` → **118 en verde**. — 2026-12-09
- [x] **T5** — SVG nuevo `doc/tests/bateria-tests/main-el_heroe_activo_muere_y_el_turno_pasa_al_enemigo.svg`
  y actualización de `main-el_enemigo_de_la_escena_muere_en_dos_golpes.svg` (estado post-purga).
  — 2026-12-09
- [x] **T6** — `doc/tests/bateria-tests-main.md`: fila nueva con su figura + bloque de imagen,
  cabecera «9 tests / 118», fila de andamiaje corregida, bullet de purga reescrito y fila del
  test reforzado actualizada. — 2026-12-09
- [x] **T7** — `doc/arquitectura/readme.md`: «117 tests» → 118 y columna Tests de la batería de
  `main` (8) → (9). — 2026-12-09
- [x] **T8** — Verificación: `python doc/tests/verificar-1a1.py` en verde (main 9/9), SVGs
  parsean como XML con `viewBox` (460×540 y 460×476), los 16 enlaces del md resuelven y la
  geometría se revisó sin solapes ni desbordes. — 2026-12-09
- [x] **T10** (añadido en la revisión final) — Reforzar `la_cadena_de_startup_ordena_la_iniciativa`
  con la **tercera posición** de la cola (soldado en `(0,2)`): antes solo se afirmaban héroe y
  enemigo. Sin figura nueva (la 1:1 se mantiene). — 2026-12-09
- [x] **T9** — Commit en `main` (código + docs + figuras en el mismo commit, regla del mapa ECS).
  — 2026-12-09
