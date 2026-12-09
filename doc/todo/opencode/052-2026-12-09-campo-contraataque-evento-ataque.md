# Plan 052 — `EventoAtaque.es_contrataque`: rellenar los tres puntos de emisión

> Plan de sesión de `hex_tactics` (2026-12-09). Correlativo 052. Origen: el campo
> `es_contrataque: bool` se añadió a `EventoAtaque` (`combat_system.rs:69`, cambio sin
> commitear, base para el doc 012 — contraataques), pero **ningún punto de emisión lo
> rellena** y Rust exige inicializar todos los campos de un struct literal: el crate no
> compila. El humano pidió actualizar el punto de `sistema_movimiento_tactico`; los dos
> andamiajes de test también lo necesitan para que `cargo test` vuelva a estar en verde.

## Contexto (estado verificado el 2026-12-09)

- `EventoAtaque` (`combat_system.rs:66`) lleva tres campos: `atacante`, `defensor` y
  `es_contrataque` (nuevo). El campo **no lo lee nadie todavía**: el `true` llega con el
  doc 012, cuando `procesar_combate` emita el ataque de respuesta; de momento todo se emite
  como `false` (ataque normal).
- Tres puntos de emisión, los tres con solo dos campos (error E0063 «missing field»):
  1. `game_systems.rs:249` — `sistema_movimiento_tactico` (CASO C: el destino del clic lo
     ocupa un enemigo). **Código de producción**: rompe `cargo build` y `cargo test`.
  2. `main.rs:264` — `gatillo_golpe` (andamiaje `#[cfg(test)]` de la batería de `main`).
  3. `combat_system.rs:268` — `emisor_orden_ataque` (andamiaje `#[cfg(test)]` de la batería
     de combate).
- El campo del struct es `es_contrataque` (una *a*); el recordatorio del humano decía
  `es_contraataque`, nombre que no existe en el struct.
- Mapa de arquitectura: greps de arranque cuadran (32 derives; registros de `main.rs`
  coherentes con el pie del doc). El campo no altera emisores, lectores ni líneas citadas →
  mapa al día; el humano confirmó que **no se actualiza en esta sesión**.

## Tareas

- [x] **T1** — Rellenar `es_contrataque: false` en el emisor de `sistema_movimiento_tactico`
  (`game_systems.rs:249`, CASO C): el ataque que nace del clic no es un contraataque. — 2026-12-09
- [x] **T2** — Rellenar `es_contrataque: false` en `gatillo_golpe` (`main.rs:264`). — 2026-12-09
- [x] **T3** — Rellenar `es_contrataque: false` en `emisor_orden_ataque` (`combat_system.rs:268`). — 2026-12-09
- [x] **T4** — `cargo test` → batería entera en verde (sin regresiones; 118 tests según plan 050).
  **118 passed, 0 failed**. — 2026-12-09
- [x] **T5** — Re-verificar los greps del mapa (recuento de derives y registros de `main.rs`):
  este cambio no los debe alterarlo. 32 derives / 29 registros en bruto, sin cambios. — 2026-12-09

## Fuera de alcance

- Leer `es_contrataque` en `procesar_combate` y el contraataque real (doc 012).
- Commit: los cambios quedan en la working copy junto al cambio del struct (lo decide el humano).