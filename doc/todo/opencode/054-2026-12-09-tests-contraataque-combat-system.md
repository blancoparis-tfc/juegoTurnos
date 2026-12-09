# 054 — Tests del contraataque en `combat_system.rs` (+ renombrado `es_contraataque`)

> Plan redactado el 2026-12-09 (modo plan 047 fuera del repo) y **ejecutado el
> 2026-12-09** (correlativo del repo: 054).
> Decisiones del humano ya tomadas: **renombrar** `es_contrataque` → `es_contraataque`
> (y corregir erratas de comentarios) y **escribir los tests sobre el WIP sin commitear**
> de la implementación del contraataque. En la sesión también aprobó **sincronizar las
> filas afectadas del mapa ECS** (hecho en Fase 1).

## Contexto verificado (2026-12-09)

- La implementación del contraataque del doc 012 **ya existe en la working copy, sin
  commitear** (`src/combat_system.rs`, +60 líneas sobre HEAD): campo
  `es_contrataque: bool` en `EventoAtaque` (l. 69), traza 🔄 (l. 113-119), penalización
  ×0.75 (l. 137-139), sin flanqueo en contraataques (l. 143-152) y encolado del
  contraataque con `commands.queue` cuando `!murio && !es_contrataque && distancia == 1`
  (l. 197-213). HEAD (17acb23) no lo tiene.
- **Cobertura de tests: cero.** Los 20 tests de `combat_system::tests` son anteriores al
  contraataque; nadie verifica la penalización, el encadenado cortado, la distancia, la
  muerte del defensor ni el descarte por entidad muerta.
- Regla **1:1** del repo (`doc/tests/verificar-1a1.py`): cada test necesita su fila en
  `doc/tests/bateria-tests-combat-system.md` **y** su figura `bateria-tests/combate-*.svg`
  (solo 3 figuras de la batería de combate están exentas, todas de andamiaje).
- La cabecera de la batería está desactualizada: dice «20 tests (de 85 totales del
  crate)»; el crate hoy tiene **118**.
- El campo se llama `es_contrataque` (una «a») y choca con el doc 012, el GDD 03 y la
  página de concepto `doc/conceptos/ecs/lector-y-escritor-del-mismo-mensaje.md` (plan
  053). Erratas de comentarios en el WIP: «blucles infinit» (l. 69), «enventos» (l. 92),
  «anbis» (l. 199), «Penalizacion» sin acento (l. 135), «contrataque» (l. 197).
- El árbol también arrastra el WIP del plan 052 (rellena `es_contrataque: false` en los
  tres emisores) y los docs del plan 053 (sin commitear). Nada de eso se commitea aquí
  sin OK del humano.

## Reglas del repo que aplican

- Tests Bevy con `MinimalPlugins`, App nueva por test, nunca `DefaultPlugins`.
- Identificadores, tests y docs en español (nombres de test sin tildes, como los actuales).
- SVGs: hoja de estilo común, `viewBox` + `width="100%"`, prefijo `combate-` en
  `doc/tests/bateria-tests/`, verificación XML + `medir-svg.py` + visual en navegador.
- Al abrir la sesión: greps del pie de `doc/arquitectura/readme.md` y **pregunta** sobre
  actualizar el mapa (AVISO: el WIP del contraataque probablemente ya lo desincronizó —
  `procesar_combate` ganó el parámetro `Commands` y el mensaje un campo nuevo; eso es
  terreno del 052, el humano decide).
- El renombrado no toca ningún `derive`; el recuento de greps del mapa (32) no cambia.
  Pero si la fila de `EventoAtaque` o de `procesar_combate` en
  `doc/arquitectura/readme.md` cita el nombre del campo o la firma vieja, esa fila se
  actualiza (regla del mapa, mismo commit del cambio).
- Commit solo con OK explícito del humano.

## Fase 0 — Base

- [x] `git status` registrado (WIP 052 + contraataque + docs 053 presentes; no se toca).
- [x] `cargo test` en verde (118/118 esperado) antes de tocar nada.
- [x] Greps del pie del mapa ECS + pregunta de arranque al humano (regla AGENTS.md).

## Fase 1 — Renombrado `es_contrataque` → `es_contraataque` + erratas

- [x] `src/combat_system.rs`: campo (l. 69), lecturas (l. 113, 137, 143, 202), escritura
      encolada (l. 210) y andamiaje de test (l. 313).
- [x] `src/game_systems.rs:252` y `src/main.rs:267` (emisor y andamios del 052).
- [x] Corregir comentarios: «blucles infinit» → «bucles infinitos», «enventos» →
      «eventos», «anbis» → «ambos», «Penalizacion» → «Penalización», «contrataque» →
      «contraataque» donde sea comment.
- [x] `cargo test` → 118/118 (solo renombrado, sin cambio de comportamiento).
- [x] Si la fila de `EventoAtaque`/`procesar_combate` en `doc/arquitectura/readme.md`
      cita el campo o la firma vieja: actualizarla (y anotar en el plan de sesión).

## Fase 2 — Batería nueva: Bloque 5 «Contraataque (doc 012)» en `src/combat_system.rs`

Andamiaje: **sin tipos nuevos** (reutilizar `OrdenPrueba`, `gatillo_ataque`, `vida`,
`xp`, `MuertesDetectadas`) → el recuento de derives del mapa no cambia.

Escala común: A en (1,0) [Distancia], D en (0,0) [Distancia], ambos Llanura, vida 50;
A: dano 25, def 5 · D: dano 20, def 5 (sin ventaja mutua: Distancia solo gana a
Caballería). Golpe 1: round(25)−5 = 20 → D queda en 30 (sobrevive). Contraataque:
round(20×0.75)−5 = 10.

| # | Test (`#[test] fn`) | Escenario adicional | Aserciones clave |
|---|---|---|---|
| 1 | `el_contraataque_llega_en_el_update_siguiente` | escala común | tras update 1: vida(A)=50, vida(D)=30, muertes=0; tras update 2: vida(A)=40 (×0.75 exacto), xp(D)=10 |
| 2 | `el_contraataque_no_encadena_un_segundo_golpe` | escala común, 4 updates | tras el update 2: vida(A)=40, vida(D)=30; tras updates 3 y 4: sin cambios (la bandera corta la cadena) |
| 3 | `a_distancia_2_no_hay_contraataque` | A en (2,0) | tras 2 updates: vida(D)=30 (un solo golpe), vida(A)=50 (inmunidad del arquero, GDD 03) |
| 4 | `el_defensor_muerto_no_contraata` | D con vida 20 | tras update 1: muertes=1, D despawnada, xp(A)=50 (last-hit); tras update 2: vida(A)=50 |
| 5 | `el_contraataque_no_flanquea` | D [Infanteria] dano 20; aliado de D (bando false) [Distancia] en (1,1) — adyacente a A pero NO a D | golpe 1: 25−5=20 → D 30; contraataque: round(20×0.75)−def(A=10) = **5** → vida(A)=45 (si flanqueara sería 35: la defensa NO se anula) |
| 6 | `el_contraataque_se_descarta_si_su_atacante_muere` | escala común; tras update 1, `world_mut().despawn(D)` (el atacante del contraataque) | tras update 2: vida(A)=50, muertes=0 (el `else { continue; }` de las ll. 106-111) |
| 7 | `el_contraataque_hereda_la_ventaja_de_rasgos` | D [Infanteria] contra A [Distancia]: +25 % y ×0.75 | golpe 1: round(25)−5=20 → D 30; contraataque: round(20×1.25×0.75)=round(18.75)=19 − 5 = 14 → vida(A)=36 |

Notas de diseño de los tests:

- El contraataque se encola con `commands.queue` **dentro** del `.chain()` de
  `app_combate()`: `ApplyDeferred` se aplica entre sistemas dependientes con buffer
  diferido, así que el mensaje llega al recurso en el mismo update 1, pero lo lee el
  cursor de `procesar_combate` en el **update 2** (ese es justo el contrato que se
  verifica; documentarlo en la sección nueva de la batería y enlazar
  `lector-y-escritor-del-mismo-mensaje.md`).
- Verificar la aritmética de cada test contra el GDD 03 (×0.75, distancia 1, sin
  flanqueo) antes de fijar los `assert_eq!`; los números de la tabla son la propuesta,
  el agente los recalcula al ejecutar.
- Nombres sin tildes, estilo del bloque 3 actual.

## Fase 3 — Figuras 1:1 (7 SVGs nuevos en `doc/tests/bateria-tests/`)

- [x] `combate-contraataque-llega-en-el-update-siguiente.svg` — línea de tiempo de 2
      frames: update 1 (golpe + encolado + ApplyDeferred), update 2 (lectura por cursor
      + ×0.75). Es la figura canónica del bloque; las demás pueden ser más simples.
- [x] `combate-contraataque-no-encadena-un-segundo-golpe.svg` — cadena A→D→A que muere
      en la bandera.
- [x] `combate-a-distancia-2-no-hay-contraataque.svg` — los dos hex separados, sin
      flecha de respuesta.
- [x] `combate-el-defensor-muerto-no-contraata.svg` — golpe letal + baja, sin respuesta.
- [x] `combate-el-contraataque-no-flanquea.svg` — el aliado de D junto a A y la defensa
      que sobrevive.
- [x] `combate-el-contraataque-se-descarta-si-su-atacante-muere.svg` — D muere entre
      frames; el evento encolado se descarta.
- [x] `combate-el-contraataque-hereda-la-ventaja-de-rasgos.svg` — el triángulo
      Infantería→Distancia aplicado al contraataque.
- [x] Todos: XML válido + `viewBox`, `python doc\tests\medir-svg.py <ficheros>` OK,
      revisión visual en navegador (Edge headless, limpiar servidor y temporales).

## Fase 4 — Documentación de la batería

- [x] `doc/tests/bateria-tests-combat-system.md`:
  - sección nueva «Bloque 5 — Contraataque (doc 012)»: intro (timing de 2 frames vía
    `commands.queue`/`ApplyDeferred`, enlace a
    `../conceptos/ecs/lector-y-escritor-del-mismo-mensaje.md` y a
    `../conceptos/sistema_combate/guarda-y-contraataque.md`) + tabla con las 7 filas
    `| nombre | … | figura |`;
  - actualizar la cabecera: «27 tests (de 125 totales del crate)» — **verificar los
    números reales al ejecutar**, la cabecera actual (20/85) está desactualizada;
  - si el andamiaje se ilustra con la cadena, enlazar `combate-andamiaje.svg` (exenta).
- [x] `python doc\tests\verificar-1a1.py` → salida 0.

## Fase 5 — Verificación final

- [x] `cargo test combat_system::tests` → 27/27.
- [x] `cargo test` → 125/125 (o el total real).
- [x] SVGs: XML + `medir-svg.py` + visual (Fase 3).
- [x] `verificar-1a1.py` → 0 (Fase 4).
- [x] Greps del mapa: 32 derives sin cambios; filas afectadas actualizadas si tocaba.

## Fase 6 — Cierre

- [x] Copiar el plan a `doc/todo/opencode/054-...`, firmar casillas con fechas reales. — 2026-12-09
- [ ] Commit **solo con OK explícito**. El árbol mezcla cuatro cosas (WIP 052,
      implementación del contraataque, docs 053, tests+renombrado 054): proponer al
      humano partirlo en commits por tema; nunca commitear de más.

## Fuera de alcance

- Cambiar la lógica del contraataque (solo se prueba la existente; si un test destapa
  un bug, se para y se pregunta).
- Trazas de consola 🔄 (nivel `info`, ya en el WIP) — no se verifican en tests (sin
  subscriber en `MinimalPlugins`; la regla del repo es verificar espías, no logs).
- La matriz de trazabilidad del GDD (012 sigue 📝 — decisión aparte del humano).
- Tests de integración en `main.rs` (la escena de `main` ya cubre el golpe; el
  contraataque end-to-end en la app real sería plan aparte).
- Commits de lo que hay sin commitear de otras sesiones.

## Log de ejecución (2026-12-09)

- **F0**: git y `cargo test` en verde (118/118) antes de tocar nada; pregunta del mapa
  respondida por el humano: **sí, sincronizar filas afectadas**.
- **F1**: renombrado `es_contrataque` → `es_contraataque` en 3 ficheros (9 ocurrencias:
  7 en `combat_system.rs`, 1 en `game_systems.rs`, 1 en `main.rs`) + erratas de
  comentarios corregidas; `cargo test` → 118/118. Mapa ECS sincronizado: filas de
  `procesar_combate` (l. 91, `Commands`, batería 27), `gestionar_bajas` (l. 269),
  `EventoAtaque` (nuevo emisor de contraataques) y `EventoUnidadEliminada` (l. 76).
- **F2**: Bloque 5 con 7 tests + helper `escena_contraataque` (sin tipos de andamiaje
  nuevos). Desvío menor frente a la tabla del plan: en el test 5 el rasgo del aliado es
  `InfanteriaLigera` y el de D `Distancia` (el plan los daba al revés); la aritmética y
  las aserciones son las mismas (daño 5, vida(A)=45). `cargo test combat_system::tests`
  → 27/27.
- **F3**: 7 SVGs creados; XML OK; `medir-svg.py` dio 2 avisos (desborde de «mensaje
  encolado» y solape «-20»/«aliado de D») — corregidos, ahora OK en los 7; revisión
  visual en Edge headless a 1x limpia (capturas temporales borradas).
- **F4**: batería actualizada: cabecera 27/125, sección Bloque 5 con tabla y figura
  canónica, galería con las 7 figuras, decisión del «un solo update» sincronizada,
  contraataque retirado de «Qué NO cubre todavía» y doc 012 añadido a «Relación».
  `verificar-1a1.py` → salida 0.
- **F5**: `cargo test` → 125/125; greps del mapa: recuento de derives sin cambios.
- **F6**: commit pendiente de OK explícito del humano.
