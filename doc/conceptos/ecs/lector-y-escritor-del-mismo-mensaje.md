# Leer y escribir el mismo mensaje en un sistema

> Concepto. Explica por qué un sistema **no puede** llevar `MessageReader<M>` y
> `MessageWriter<M>` del mismo tipo `M` a la vez, qué ofrece Bevy 0.20 para este caso
> exacto (`MessageMutator` y `Commands`), y cuándo conviene cada salida. Verificado contra
> la fuente de `bevy_ecs-0.20.1` (ruta base `~/.cargo/registry/src/*/bevy_ecs-0.20.1/`).

![lectura y escritura del mismo mensaje: el conflicto y las salidas](assets/lector-y-escritor-del-mismo-mensaje/lectura-y-escritura.svg)

## La regla

`MessageReader<M>` y `MessageWriter<M>` son parámetros de sistema que prestan **el mismo
recurso**: `Messages<M>`. Esto son por dentro, literal:

| Parámetro | Qué lleva dentro | Préstamo |
|---|---|---|
| `MessageReader<M>` | `Local<MessageCursor<M>>` + `Res<'w, Messages<M>>` (`message_reader.rs:34-38`) | lectura |
| `MessageWriter<M>` | `ResMut<'w, Messages<M>>` (`message_writer.rs:61-64`) | exclusivo |

Llevar los dos es pedir el `Messages<M>` del mundo en modo lectura **y** exclusivo dentro
del mismo sistema. La maquinaria de parámetros lo prohíbe: un parámetro no puede registrar
un acceso que entre en conflicto con los anteriores — si lo intentara, **falla al
inicializar el sistema** (`SystemParam::init_access` «must panic if the access would
conflict», `system_param.rs:234`). Ojo: la firma **compila**; el rechazo llega en la
primera inicialización del sistema, no en el compilador.

La propia documentación de Bevy lo dice sin rodeos (`message_writer.rs:9-12`):

> *This system parameter takes exclusive access to the `Messages<T>` resource, so a system
> cannot also have a `MessageReader` parameter of the same type.*

No es una limitación de los mensajes: es el conflicto de préstamos de siempre (el mismo que
se explica en [comandos-diferidos.md](comandos-diferidos.md) §«Por qué no `&mut World` a
secas») aplicado al recurso `Messages<M>`. El cursor tampoco salva: el `MessageCursor` del
reader es un `Local` que recuerda qué ha leído *ese* sistema; no presta una segunda vista
del recurso.

## Las cuatro salidas

### 1. Partir en dos sistemas

Lector en un sistema, escritor en otro, y declarar el orden (`.chain()` o dependencia).
Es lo que ya hace este repo sin necesidad de rodeo: `procesar_combate` **lee**
`EventoAtaque` y **escribe** `EventoUnidadEliminada` — tipos distintos, conviven sin
problema (`src/combat_system.rs:91-93`) — y `gestionar_bajas` lee la muerte y encola el
borrado con `Commands` (`src/combat_system.rs:228-235`).

### 2. `MessageMutator<M>` — el parámetro oficial para este caso

Bevy 0.20 trae un parámetro hecho a medida, y la doc de `MessageWriter` lo recomienda
explícitamente: *«If you need to both read and write messages of the same type, use
`MessageMutator`»*. Lleva `Local<MessageCursor<M>>` + `ResMut<'w, Messages<M>>`
(`message_mutator.rs:55-59`): lee con su propio cursor y escribe **de inmediato** — lo que
escriba es visible para los demás sistemas en el mismo fotograma.

```rust
fn reenviar_eventos(mut mutator: MessageMutator<EventoAtaque>) {
    for evento in mutator.read() {
        if necesita_reenvio(&evento) {
            mutator.write(EventoAtaque {
                atacante: evento.defensor,
                defensor: evento.atacante,
                es_contraataque: true,
            });
        }
    }
}
```

Dos advertencias:

- Lo escrito es **inmediato**: si re-emites el mismo tipo, quien escriba después de ti lo
  ve este mismo frame. La garantía de «cada lector procesa cada mensaje una vez» la da el
  cursor *de cada sistema* ([cadena de mensajes](../sistema_combate/cadena-de-mensajes.md)),
  no el mutator.
- No corre en paralelo con `MessageReader<T>` ni `MessageWriter<T>` del mismo tipo
  (`message_reader.rs:30`).

### 3. `commands.write_message(m)`

Encolar la escritura **sin pedir** `MessageWriter` como parámetro
(`system/commands/mod.rs:3041`). Diferido: se aplica en `ApplyDeferred` (ver
«Cuándo se ve lo encolado» abajo). Útil cuando el sistema ya está lleno de parámetros o la
escritura pertenece a la lógica estructural.

### 4. `commands.queue(...)` — la forma del contraataque (paso 012)

Cualquier clausura `FnOnce(&mut World)` es un `Command` (`system/commands/mod.rs:558`);
la propia doc de `MessageWriter` enseña este patrón para escribir un tipo sin declararlo
como parámetro (`message_writer.rs:44-52`). Es la forma que adopta el paso 012 para el
contraataque:

```rust
pub fn procesar_combate(
    mut commands: Commands,                        // encola, no presta el mundo
    mut eventos_ataque: MessageReader<EventoAtaque>,
    mut eventos_muerte: MessageWriter<EventoUnidadEliminada>,
    // ... queries ...
) {
    for evento in eventos_ataque.read() {
        // ... resolver el golpe ...
        if defensor_sobrevive {
            commands.queue(move |world: &mut World| {
                world.write_message(EventoAtaque {
                    atacante: evento.defensor,
                    defensor: evento.atacante,
                    es_contraataque: true,
                });
            });
        }
    }
}
```

El sistema lee `EventoAtaque` y encola el **nuevo** `EventoAtaque` del contraataque: como
la escritura es diferida, la re-emisión **no reentra** en el bucle actual — el evento
llega al recurso después, con el cursor del lector listo para recogerlo.

## Cuándo se ve lo encolado

| Vía | Cuándo se ve el efecto |
|---|---|
| `MessageWriter<M>` / `MessageMutator<M>` | **inmediato**: escribe en el recurso `Messages<M>`; lo ve un lector que corra después en el mismo frame |
| `Commands::write_message` / `Commands::queue` | **diferido**: en `ApplyDeferred` — más tarde dentro de la misma ejecución del schedule (visible en `PostUpdate`) o entre sistemas encadenados con dependencia (`schedule/executor/mod.rs:133-159`) |

Sin `.chain()`, el orden de aplicación de las colas no es un contrato: un contraataque
encolado en `Update` lo recoge el cursor del reader en el **update siguiente**. La tabla
completa de parámetros diferidos e inmediatos vive en
[comandos-diferidos.md](comandos-diferidos.md).

## Por qué la demora es una feature (en el caso del contraataque)

La cadena A→B→A→B se corta con la bandera `es_contraataque`, no con el fotograma: eso lo
desarrolla [guarda-y-contraataque.md](../sistema_combate/guarda-y-contraataque.md). Pero la
demora de `Commands` aporta lo suyo: cada eslabón de la cadena pasa por el mismo punto de
verdad (`procesar_combate`), a ritmo de un update, sin bucles de respuesta dentro de una
sola pasada del sistema. Por eso el 012 elige `commands.queue` en vez de
`MessageMutator`: no es que Bevy no tenga salida directa — la tiene — sino que para este
caso la semántica diferida es la que encaja con «cadena corta y legible» del GDD.

## Dónde se usa en este repo

- **Hoy en ningún sitio hace falta**: nadie lee y escribe el mismo tipo de mensaje.
  `procesar_combate` lee `EventoAtaque` y escribe `EventoUnidadEliminada`; `gestionar_bajas`
  lee la muerte y encola el `despawn` con `Commands`; el `gatillo_ataque` de los tests
  combina `Commands` + `MessageWriter<EventoAtaque>` (tipos distintos: legal).
- El **contraataque** (paso 012; el campo del mensaje llegó con el plan 052) es el primer
  caso que va a necesitar esta teoría. Las líneas citadas son las del árbol a fecha
  2026-12-09.

## Relacionado

- [comandos-diferidos.md](comandos-diferidos.md): la cola de `Commands`, `ApplyDeferred` y
  la tabla de qué parámetros son diferidos.
- [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md): los cursores y las
  tres capas (decisión, resolución, consecuencias).
- [guarda-y-contraataque.md](../sistema_combate/guarda-y-contraataque.md): la bandera
  `es_contraataque` y por qué el contraataque se resuelve en el update siguiente.
- [Paso 012 — sistema de contraataques](../../Parte1-Esqueleto/012-sistema-contrataques.md):
  el paso que aplica esta teoría al combate.