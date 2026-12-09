# `Commands`: la cola de cambios estructurales

> Concepto. Explica por qué un sistema de Bevy **no puede** spawnear, despawnear o cambiar recursos directamente, qué es `Commands`, cuándo se aplica lo encolado (`ApplyDeferred`) y qué parámetros de Bevy 0.20 son diferidos y cuáles no. Comprobado contra la fuente de `bevy_ecs-0.20.1`.

## Qué es

`Commands` es un **parámetro de sistema** (`SystemParam`) que da acceso a una **cola de órdenes**. La documentación de la propia fuente (`bevy_ecs-0.20.1/src/system/commands/mod.rs`) lo define así:

> *A `Command` queue to perform structural changes to the `World`. Since each command requires exclusive access to the `World`, all queued commands are automatically applied in sequence when the `ApplyDeferred` system runs.*

Y así está implementado, en los campos de la struct:

```rust
pub struct Commands<'w, 's> {
    queue: Deferred<'s, CommandQueue>,   // <- solo empuja; no toca el mundo
    entities: &'w Entities,
    allocator: &'w EntityAllocator,
}
```

Tu sistema **encola closures**; Bevy los ejecuta más tarde, en un punto donde puede prestar el `World` entero sin pisar a nadie. Con `Commands` se hace todo lo *estructural*: crear o destruir entidades, añadir o quitar componentes, meter o quitar recursos, registrar sistemas, escribir mensajes sin tener `MessageWriter`.

![anatomía: el sistema encola y el executor aplica](assets/comandos-diferidos/cola-y-applydeferred.svg)

## Por qué no `&mut World` a secas

Un sistema normal ya tiene préstamos puestos (`Query`, `Res`, `ResMut`, `MessageReader`). Pedir además `&mut World` sería pedir **el mundo entero encima de sus propias partes prestadas**: Rust lo rechaza, y aunque compilara, el scheduler no podría paralelizar nada.

![el conflicto de préstamos, lado a lado](assets/comandos-diferidos/prestamos-choque.svg)

`Commands` evita el choque porque **no presta el mundo**: presta una cola. El acceso exclusivo ocurre después, en `ApplyDeferred`.

## Cuándo se aplica la cola

`ApplyDeferred` es un sistema especial del executor. La fuente documenta dos reglas de programación, y ambas importan en este repo:

- **más tarde dentro de la misma ejecución del schedule**: lo encolado en `Update` es visible en `PostUpdate`;
- **entre sistemas con dependencia** si el de delante tiene buffers diferidos: si `bar` depende de `foo` y `foo` usa `Commands`, los cambios de `foo` son visibles en `bar`.

La segunda regla es lo que hace tu `.chain()` en los tests:

```rust
.add_systems(Update, (gatillo_ataque, procesar_combate, gestionar_bajas, contador_muertes).chain());
```

Sin `.chain()`, Bevy elige el orden de los sistemas libremente: la cola se aplica igualmente, pero **no sabes cuándo**, y un lector puede correr antes que el escritor.

## Un `update()` de la cadena del test, en orden

![línea de tiempo del update con los ApplyDeferred](assets/comandos-diferidos/cadena-update.svg)

Qué pasa en cada tramo, con el test `la_victima_desaparece_del_mundo_y_el_asesino_no` de `src/combat_system.rs`:

1. `gatillo_ataque` escribe el `EventoAtaque` con su `MessageWriter`.
2. `procesar_combate` baja vida y XP (mutación directa, vía `Query<&mut ..>`) y escribe `EventoUnidadEliminada`.
3. `gestionar_bajas` lee ese mensaje y **encola** el borrado (`src/combat_system.rs:232`):
   ```rust
   commands.entity(evento.victima).despawn();
   ```
   En ese instante la víctima **sigue existiendo**: si el mismo sistema hiciera una consulta, la seguiría viendo.
4. `ApplyDeferred` vacía la cola → aquí la entidad desaparece de verdad.
5. `contador_muertes` corre después y apunta la muerte.

Por eso el test pasa con **un solo** `app.update()` y la aserción funciona:

```rust
assert!(app.world().get::<Estadisticas>(def).is_none());  // después del update
```

## Diferido o no: los parámetros de Bevy 0.20

No todo se encola. Esta tabla está sacada de los campos reales de cada `SystemParam` en la fuente:

| Parámetro | Qué lleva dentro | Cuándo se ve su efecto |
|---|---|---|
| `Query<&T>` / `Query<&mut T>` | préstamo directo de componentes | inmediato, dentro del propio sistema |
| `Res<T>` / `ResMut<T>` | préstamo directo de un recurso | inmediato |
| `MessageWriter<M>` | `ResMut<'w, Messages<M>>` | **inmediato**: escribe en el recurso; lo ve un lector que corra después en el mismo frame |
| `MessageReader<M>` | `Res<'w, Messages<M>>` + `Local<MessageCursor<M>>` | ve solo lo que su cursor aún no consumió |
| `Commands` | `Deferred<'s, CommandQueue>` | **diferido**: en `ApplyDeferred` |

Matiz que ahorra confundirse: en 0.20 **los mensajes no son diferidos**, así que el orden entre productor y consumidor se controla con el orden de los sistemas (o `.chain()`), mientras que el `despawn` sí espera a `ApplyDeferred`. Los tres parámetros de mensaje llevan `#[system_param(validation_message = "Message not initialized")]`: si el mensaje no está registrado con `add_message::<M>()`, el sistema falla al validar en vez de ejecutar.

## API útil de `Commands`

Nombres verificados en `bevy_ecs-0.20.1/src/system/commands/mod.rs`:

| Método | Nota |
|---|---|
| `spawn(bundle) -> EntityCommands` | la `Entity` se **reserva al instante** (`allocator.alloc()`): puedes leer `.id()` y enlazar entidades antes de que el spawn se haya aplicado |
| `spawn_empty()`, `spawn_batch(iter)` | variante suelta y lote |
| `entity(e) -> EntityCommands` | **no valida** que `e` exista; si al aplicarse ya no existe, `despawn()` usa `queue_handled(.., warn)` → **aviso, no panic** |
| `get_entity(e) -> Result<EntityCommands, InvalidEntityError>` | la variante que valida al encolar (la fuente avisa de que aun así la entidad puede haber muerto antes de ejecutar) |
| `despawn_all::<F>()`, `despawn_all_where::<D, F>(cerr)` | borrar por filtro, sin bucle propio |
| `insert_resource(r)`, `init_resource::<R>()`, `remove_resource::<R>()` | recursos, también diferidos |
| `write_message(m)` | escribe un mensaje sin pedir `MessageWriter` como parámetro |
| `insert`, `insert_if_new`, `remove`, `clear`, `retain` (en `EntityCommands`) | mutar componentes de una entidad concreta |
| `queue(\|world: &mut World\| ..)`, `queue_handled`, `queue_silenced` | comando propio y anónimo: cualquier closure que reciba `&mut World` es un `Command` |
| `run_system`, `register_system`, `add_observer`, `trigger` | invocar sistemas y observadores desde un sistema |

Para mutar dentro de `Query::par_iter` existe `ParallelCommands`, la variante segura para contexto paralelo.

## Trampas conocidas

- **No ves lo que acabas de encolar.** El `despawn` de `gestionar_bajas` no se nota en ese sistema; se nota en `ApplyDeferred` y en lo que corra después.
- **`Option<ResMut<T>>` convive con su propio `remove_resource`.** En `gatillo_ataque` (test), el préstamo del recurso es válido durante todo el frame; la eliminación pedida se aplica al final, así que la orden no se repite en el frame siguiente.
- **El orden sin `.chain()` no es un contrato.** Si dos sistemas se leen y escriben mensajes, o si uno encola y el otro necesita ver el efecto, declara la dependencia.
- **Entidades ya muertas.** `commands.entity(e)` no comprueba; `despawn` sobre una entidad inexistente avisa por log. Si el `Entity` viene de un mensaje y quieres validación explícita, usa `get_entity`.
- **En sistemas exclusivos no hace falta.** Con `fn sistema(world: &mut World)` tienes acceso directo e inmediato — es lo que hacen los tests con `app.world_mut().spawn(..)` — pero pierdes el paralelismo del schedule.

## Dónde se usa en este repo

| Sitio | Uso | Por qué hace falta `Commands` |
|---|---|---|
| `src/combat_system.rs:232` (`gestionar_bajas`) | `commands.entity(evento.victima).despawn()` | destruir una entidad es un cambio estructural |
| `src/combat_system.rs:270` (`gatillo_ataque`, tests) | `commands.remove_resource::<OrdenPrueba>()` | quitar un recurso global, también estructural |
| `spawn_unidad` (módulo de tests) | `app.world_mut().spawn(..)`, **sin** `Commands` | en un test no hay schedule: el mundo está exclusive y el spawn es inmediato |

## Relacionado

- [readme de la carpeta `ecs`](readme.md) y [fundamentos del ECS](fundamentos-ecs.md).
- [lector-y-escritor-del-mismo-mensaje.md](lector-y-escritor-del-mismo-mensaje.md): qué hacer cuando un sistema necesita leer **y** escribir el mismo tipo de mensaje — por qué `MessageReader<M>` + `MessageWriter<M>` no conviven y las cuatro salidas (`MessageMutator`, `write_message`, `queue`, dos sistemas).
- [world-mut.md](world-mut.md): la otra puerta al `World` — la última trampa («en sistemas exclusivos no hace falta») está desarrollada ahí, con cuándo es legítima y qué cuesta.
- [Cadena de mensajes del combate](../sistema_combate/cadena-de-mensajes.md): el `MessageWriter`/`MessageReader` con el que `Commands` forma pareja en `gestionar_bajas`.
- [Batería de tests del combate](../../tests/bateria-tests-combat-system.md): el `.chain()` y el test de la muerte que dependen de todo esto.
- [Paso 004 — sistema de combate y eventos](../../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md): el paso que registró estos sistemas y mensajes.
