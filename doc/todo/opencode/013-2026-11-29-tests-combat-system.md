# Plan: tests unitarios de `combat_system.rs` + batería documentada con SVG

Sesión del 2026-11-29. Objetivo: añadir un `#[cfg(test)] mod tests` a `src/combat_system.rs` que fije el comportamiento **actual** del módulo, y crear la batería documentada `doc/tests/bateria-tests-combat-system.md` (estilo `bateria-tests-hex-grid.md`) con **diagramas SVG separados** en `doc/tests/bateria-tests/` (prefijo `combate-`), incluidos tableros hexagonales de ejemplo, estilo `conceptos/` (renderizan en la preview de Zed).

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

**Estado: EJECUTADO — 2026-11-29. 20 tests nuevos en `combat_system::tests` (20/20 verdes; total del crate 42/42), batería documentada con 4 SVG (XML + enlaces + revisión visual OK, 1 corrección de flechas solapadas).**

## Fase 0 — Reconocimiento API

- [x] Confirmar firmas y APIs que usarán los tests: `HexCoord::new(q, r)` (calcula `s`), `obtener_todos_los_vecinos() -> Vec<HexCoord>`, `Message`/`MessageReader`/`MessageWriter` + `add_message::<T>()` de Bevy 0.20.1, y el patrón `app_base()` con `MinimalPlugins` de `game_systems::tests` (nunca `DefaultPlugins`). — 2026-11-29
- [x] Decidir el mecanismo de envío de mensajes desde tests: **sistema gatillo** que escribe el `EventoAtaque` con un `MessageWriter` justo antes de `procesar_combate` (cadena `.chain()`), encolando la orden vía recurso `OrdenPrueba` que se consume sola. Sin tocar APIs internas del motor. — 2026-11-29

## Fase 1 — Tests en `src/combat_system.rs`

Único fichero de código tocado: se **añade** al final el `mod tests` (no se modifica la lógica del módulo, que es WIP del usuario). Helpers: `app_combate()` (MinimalPlugins + `add_message` x2 + cadena `gatillo → procesar_combate → gestionar_bajas → contador_muertes`), `spawn_unidad(...)`, `vida()`/`xp()`.

- [x] Bloque «triángulo» — `tiene_ventaja_rasgo` puro (sin App): las 3 aristas dan ventaja; las 3 inversas no; mismo rasgo no; híbrido gana por cualquiera de sus aristas; vectores vacíos no. (5 tests) — 2026-11-29
- [x] Bloque «flanqueo» — `verificar_flanqueo_colectivo` indirecto vía `procesar_combate` (no se puede construir un `&Query` fuera de un sistema; se mide por la defensa anulada: 25 vs 20 de daño): sin aliados no; aliado con rasgo distinto sí; aliado mismo rasgo no; aliado a distancia 2 no; enemigo adyacente no aporta; aliado híbrido aporta el rasgo nuevo. (6 tests) — 2026-11-29
- [x] Bloque «`procesar_combate`» — ventaja +25 % (`round(25×1.25)−5=26`, vida 50→24, +10 XP); altura +15 % (`round(25×1.15)−5=24`); atacar hacia arriba sin bono; apilados ×1.40 (`35−5=30`); suelo `max(1)`; golpe de gracia (+50 XP y 1 `EventoUnidadEliminada`); atacante ya despawneado (se descarta sin pánico); cursor del reader (dos `update()` no repiten el daño). (8 tests) — 2026-11-29
- [x] Bloque «`gestionar_bajas`» — tras el golpe de gracia la víctima ya no está en el mundo y el atacante sí. (1 test) — 2026-11-29
- [x] Ejecutar `cargo test combat_system` en verde y después `cargo test` completo sin regresiones. Si un test destapa un bug real, reportarlo sin cambiar la lógica sin preguntar. — 2026-11-29 (`combat_system`: 20/20 ok; total: **42/42 ok** — 17 hex_grid + 5 game_systems + 20 combat_system; ningún bug destapado: el código se comporta como documenta el readme del módulo)

## Fase 2 — Documento de la batería

- [x] `doc/tests/bateria-tests-combat-system.md` al estilo de la de `hex_grid`: cómo ejecutarlos, decisiones de diseño (gatillo, tests inline, por qué el flanqueo se prueba indirecto), **qué fija esta batería del módulo de hoy** (sin terreno, sin contraataque — qué tests cambiarán a propósito al implementar 012/014), tabla test → qué comprueba → por qué importa por bloque, y enlaces (GDD 03, readme del módulo en `conceptos/sistema_combate/`, batería hex-grid). — 2026-11-29

## Fase 3 — Diagramas SVG (`doc/tests/bateria-tests/`, ficheros separados)

Estilo conceptos/Zed (hex pointy-top r15, fondo `#0f172a`, sin JS):

- [x] `combate-triangulo-seis-pares.svg` — los 6 pares del `match`: 3 aristas en verde (true) y 3 en rojo (false). — 2026-11-29
- [x] `combate-anillo-mundo.svg` (**tablero hex**) — el mundo que montan los tests de flanqueo: qué unidad se spawnea en cada caso y su veredicto. — 2026-11-29
- [x] `combate-cuatro-golpes.svg` (**tablero hex**) — los 4 ataques de `procesar_combate` con su cuenta esperada anotada (26 base-ventaja, 24 altura, 30 apilado, 31→25 flanqueo). — 2026-11-29 (revisión visual: flechas alzadas sobre los hexes, tapaban los glifos)
- [x] `combate-muerte-xp-despawn.svg` — secuencia del golpe de gracia: gatillo → update → vida ≤ 0 → +50 XP → mensaje → despawn, y el cursor que evita el doble procesamiento. — 2026-11-29

## Fase 4 — Cierre y verificación

- [x] Script de verificación: los 4 SVG nuevos parsean como XML con `viewBox`, y todas las rutas `![]()` y enlaces internos del nuevo md resuelven. — 2026-11-29 (4/4 XML OK, 9/9 enlaces OK; `verif-concepto.ps1` re-pasado tras el cross-link: TODO OK)
- [x] Revisión visual de los 4 SVG en navegador antes de firmar (recortes, solapamientos, glifos tofu). — 2026-11-29 (▲ ✓ ✗ correctos; 1 corrección: flechas de `combate-cuatro-golpes` sobre los hexes)
- [x] Enlace mínimo desde el readme del módulo (`conceptos/sistema_combate/readme.md`) a la nueva batería. No se reescriben otros docs ni el GDD. — 2026-11-29 (añadido en «Relación con el resto de la documentación»)

## Fuera de alcance

- Cambiar la lógica de `combat_system.rs` (WIP del usuario); tocar `Cargo.toml`; tests de `game_systems`/`hex_grid` (ya existen); push a `origin` (el force-push sigue siendo asunto aparte).
