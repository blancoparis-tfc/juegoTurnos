# 053 — Concepto nuevo en `doc/conceptos/ecs/`: «Leer y escribir el mismo mensaje en un sistema»

> Plan redactado el 2026-12-09 (espejo de `046` del planificador).
> Origen: el concepto «un mismo sistema no puede pedir `MessageReader<EventoAtaque>` y
> `MessageWriter<EventoAtaque>` a la vez; la solución es inyectar `mut commands: Commands`
> y encolar con `commands.queue(...)`» existe hoy **solo** como texto suelto en el paso
> `doc/Parte1-Esqueleto/012-sistema-contrataques.md:28-30`, sin página de teoría propia
> en la carpeta `ecs`.
> **Solo documentación**: no se toca `src/`, no dispara la regla del mapa ECS.

## Estado verificado al planificar (2026-12-09, greps contra `doc/`)

- `doc/conceptos/ecs/` no tiene ninguna página que enuncie el conflicto Reader/Writer del
  mismo tipo ni su solución con `Commands`.
- `ecs/comandos-diferidos.md` está a una línea de distancia (tabla «Diferido o no»,
  `write_message`, `queue`), pero nunca dice que `MessageReader<T>` y `MessageWriter<T>`
  no conviven en el mismo sistema.
- Cobertura parcial (enlazar, no duplicar): `sistema_combate/guarda-y-contraataque.md:43`
  (`commands.queue` del contraataque), `sistema_combate/cadena-de-mensajes.md` (cursores),
  `ecs/comandos-diferidos.md` (`ApplyDeferred`, `.chain()`).
- El árbol tenía cambios sin commitear de la sesión del plan 052 (campo `es_contrataque`
  en `EventoAtaque`; **erratas conocidas, no son de este plan**). El humano aceptó prosiguir
  sobre el árbol sucio sin tocar `src/`, y rechazó actualizar el mapa de arquitectura
  (greps del pie cuadran: 32 derives; el diff no cambia conteos).

## Objetivo

Página de teoría en `doc/conceptos/ecs/` que explique:

1. **La regla**: `MessageReader<M>` lleva `Res<'w, Messages<M>>` y `MessageWriter<M>` lleva
   `ResMut<'w, Messages<M>>`; dos préstamos solapados del mismo recurso → el compilador de
   parámetros lo rechaza. No es una limitación de los mensajes: es el conflicto de préstamos
   aplicado a `Messages<M>`.
2. **Las cuatro salidas**, por orden:
   - partir en **dos sistemas** (lector en uno, escritor en otro — lo que ya hace el repo
     con `procesar_combate` / `gestionar_bajas`);
   - **`MessageMutator<M>`**: el parámetro que Bevy 0.20 trae **para este caso exacto**
     (lo dice la propia fuente), lectura+escritura inmediata del mismo tipo;
   - **`commands.write_message(m)`**: encolar la escritura sin pedir `MessageWriter`;
   - **`commands.queue(move |world| world.write_message(...))`** — la forma del 012 para el
     contraataque: demora hasta `ApplyDeferred`, el reader lo ve en el update siguiente.
3. **Por qué la demora puede ser una feature**: corta la recursión instantánea de
   contraataques dentro del mismo frame y encaja con «cadena corta y legible» del GDD;
   enlazar `guarda-y-contraataque.md` para la bandera, no repetir su teoría.

### Decisión de forma (tomada)

- **Opción A**: página propia `doc/conceptos/ecs/lector-y-escritor-del-mismo-mensaje.md`
  + 1 SVG (una idea por página, patrón del repo).

## Referencias verificadas contra la fuente (bevy_ecs-0.20.1, F1)

| Hecho | Fuente |
|---|---|
| `MessageReader` = `Local<MessageCursor<M>>` + `Res<'w, Messages<M>>` | `src/message/message_reader.rs:34-38` |
| `MessageWriter` = `ResMut<'w, Messages<M>>` | `src/message/message_writer.rs:61-64` |
| «a system cannot also have a `MessageReader` parameter of the same type… use `MessageMutator`» | `src/message/message_writer.rs:9-12` (doc de la struct) |
| `MessageMutator` = `Local<MessageCursor<M>>` + `ResMut<'w, Messages<M>>` (lectura+escritura inmediata) | `src/message/message_mutator.rs:55-59` y doc `:13-17` |
| `MessageReader` no corre en paralelo con `MessageWriter<T>`/`MessageMutator<T>` del mismo tipo | `src/message/message_reader.rs:30` |
| `Commands::queue(impl Command)` | `src/system/commands/mod.rs:558` |
| `Commands::write_message(m)` | `src/system/commands/mod.rs:3041` |
| La propia doc de `MessageWriter` ensea `commands.queue(\|w: &mut World\| w.write_message(..))` | `src/message/message_writer.rs:44-52` |
| `ApplyDeferred`: «later in the same schedule run… visible in `PostUpdate`» y «between systems with dependencies» | `src/schedule/executor/mod.rs:133-159` |

Ruta base: `~/.cargo/registry/src/index.crates.io-*/bevy_ecs-0.20.1/`.

## Reglas del repo que aplican (recordatorio de `AGENTS.md`)

- Todo en español; identificadores y logs como en `src/`.
- SVG bajo `doc/conceptos/ecs/assets/lector-y-escritor-del-mismo-mensaje/`, hoja de estilo
  común (fondo `#0f172a`, cajas `#1e293b`, acentos con leyenda dentro de la figura),
  `viewBox` + `width="100%"`, sin emoji en texto pequeño, sin glifos tofu.
- Anti-duplicación: enlazar `comandos-diferidos.md`, `cadena-de-mensajes.md`,
  `guarda-y-contraataque.md` y el paso 012.
- El agente que ejecuta firma cada fase `— AAAA-MM-DD`. Commit solo con OK explícito.

## Fases

- [x] **F0 — Base.** `git status`: árbol sucio con el trabajo del plan 052 en `src/`
  (humano preguntado y de acuerdo: no se toca). Greps del pie del mapa ECS: 32 derives,
  sin cambios de conteos → mapa al día (humano: no actualizar). `cargo test`: **118/118
  en verde** — 2026-12-09.
- [x] **F1 — Verificar la teoría contra la fuente (bevy_ecs-0.20.1).** Confirmado:
  conflicto Reader/Writer (`message_writer.rs:9-12`), existencia de **`MessageMutator`**
  como salida oficial (matiz nuevo respecto al texto del 012, la página lo recoge),
  `Commands::queue` (`commands/mod.rs:558`), `write_message` (`:3041`) y la posición de
  `ApplyDeferred` (`executor/mod.rs:133-159`). Referencias en la tabla de arriba — 2026-12-09.
- [x] **F2 — Escribir la página** `doc/conceptos/ecs/lector-y-escritor-del-mismo-mensaje.md`
  — 2026-12-09: regla del conflicto (con el matiz verificado: la firma compila, el rechazo
  llega al inicializar el sistema, `system_param.rs:234`), las cuatro salidas con ejemplos,
  «cuándo se ve lo encolado», la demora como feature, estado del repo y «Relacionado».
- [x] **F3 — SVG** `assets/lector-y-escritor-del-mismo-mensaje/lectura-y-escritura.svg`
  — 2026-12-09: XML válido + `viewBox`; `medir-svg.py` OK sobre el fichero (tras ensanchar
  el chip de `MessageMutator`, único desborda que avisó); revisión visual en navegador
  (Edge headless, 1x y 2x) sin recortes, solapes ni tofu.
- [x] **F4 — Enlaces e índice** — 2026-12-09: fila + posición 4 en «Orden recomendado»
  (renumerada la lista) en `doc/conceptos/ecs/readme.md`; línea en «Relacionado» de
  `comandos-diferidos.md`; enlace en el cuerpo (lí. 43) y en «Relacionado» de
  `guarda-y-contraataque.md`.
- [x] **F5 — Verificación** — 2026-12-09: SVG XML+`viewBox`+`medir-svg.py` OK; avisos de
  `medir-svg.py` por defecto solo de `doc/tests/bateria-tests/` (preexistentes, ajenos);
  todos los enlaces de los 5 md tocados resuelven; servidor http detenido y temporales
  borrados; `cargo test` **118/118** en verde (sin cambios de código).
- [ ] **F6 — Cierre.**
  - Firmar casillas con fechas reales en este archivo.
  - Commit **solo con OK explícito del humano**:
    `docs: concepto «leer y escribir el mismo mensaje» en ecs`.

## Fuera de alcance

- Tocar `src/` o el paso 012 (enlace desde 012 hacia la página nueva: preguntar antes).
- Corregir las erratas del campo `es_contrataque` del árbol sucio (es del plan 052).
- Actualizar el mapa de arquitectura ECS.
- Mover/reescribir `guarda-y-contraataque.md` o `cadena-de-mensajes.md` (solo enlace).