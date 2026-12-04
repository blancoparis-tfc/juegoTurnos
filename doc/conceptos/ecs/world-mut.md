# `world_mut()`: la puerta directa al World

> Concepto. Explica qué devuelve `App::world_mut()`, para qué sirve, **por qué todos sus usos del repo están en los tests y ninguno dentro de un sistema**, y cuál es la vía legítima para acceder al mundo entero desde dentro de un schedule (sistema exclusivo). Comprobado contra la fuente de `bevy_app-0.20.1` y `bevy_ecs-0.20.1`.

## Qué es

`world_mut()` es un método de `App`. La fuente (`bevy_app-0.20.1/src/app.rs:1176`) lo define literalmente:

```rust
/// Returns a mutable reference to the main [`SubApp`]'s [`World`].
pub fn world_mut(&mut self) -> &mut World {
    self.main_mut().world_mut()
}
```

Con ese `&mut World` tienes **acceso directo, exclusivo e inmediato** a todo el mundo: puedes crear y destruir entidades, leer o mutar componentes, cambiar recursos y crear queries. Los métodos que usan los tests de este repo, verificados en `bevy_ecs-0.20.1/src/world/mod.rs`:

| Método de `World` | Línea en la fuente | Nota |
|---|---|---|
| `spawn(bundle) -> EntityWorldMut` | 1245 | la entidad existe **al instante**; `.id()` saca el `Entity` antes de soltar el préstamo |
| `despawn(entity) -> bool` | 1576 | si no existía, **avisa por log y devuelve `false`**: no panic |
| `get_mut::<T>(entity)` | 1365 | préstamo mutable de un componente concreto |
| `resource_mut::<R>()` | 2330 | préstamo mutable de un recurso existente (`App` no tiene este método: hay que pasar por el World) |
| `insert_resource(value)` | 2058 | meter un recurso nuevo (`App::insert_resource` es el atajo, `app.rs:451`) |
| `query::<D>() -> QueryState` | 1864 | devuelve un estado *desligado* del mundo; se itera después con `&World` |

Lo importante no es la lista de métodos, sino **dónde es legal estar del otro lado de la puerta**: `world_mut()` solo existe mientras sostienes el `App` en tus manos — en un test, en el código de arranque, o como parámetro `&mut World` de un *sistema exclusivo* (ver más abajo). Un sistema normal **no** recibe `&mut World` gratis.

## Las dos puertas al World

Mientras corre `app.update()`, el `World` pertenece al executor: cada sistema solo lo toca a través de sus **parámetros de sistema** (préstamos parciales: `Query`, `Res`/`ResMut`, o la cola diferida de `Commands`, que se aplica en `ApplyDeferred` — ver [comandos-diferidos.md](comandos-diferidos.md)). Fuera de `update()` — antes y después de cada llamada, o en un test — el `World` es tuyo entero con `app.world_mut()`.

![las dos puertas: préstamos parámetros dentro del schedule, préstamo exclusivo entre updates](assets/world-mut/dos-puertas-al-world.svg)

Regla práctica: **dentro** de un sistema, usa parámetros; **entre** `update()` y `update()`, usa `world_mut()`. Esa es exactamente la forma en que están escritos todos los tests del repo:

```rust
// 1. antes del update: siembro el mundo por la puerta directa
let unidad = app.world_mut().spawn((Unidad, PosicionHex(origen), PuntosAccion { .. })).id();
app.world_mut().resource_mut::<ColaIniciativa>().orden_unidades = vec![unidad];

// 2. el schedule hace su trabajo (aquí dentro ya no hay world_mut)
app.update();

// 3. después del update: leo el resultado por la puerta de lectura
let pos = app.world().get::<PosicionHex>(unidad).expect("componente PosicionHex");
```

(`src/game_systems.rs:215-228`, test `movimiento_gasta_punto_y_mueve_al_este`.)

## Para qué sirve: los tres usos reales de este juego

### 1. Preparar el mundo antes del `update()` (tests)

Es el uso dominante. Como fuera del schedule el mundo está exclusive, el `spawn` de `world_mut()` es **inmediato**: no hace falta `commands.spawn` + `flush`, la entidad ya existe cuando arranca `app.update()` (así lo cuenta también la [batería de tests del combate](../../tests/bateria-tests/bateria-tests-combat-system.md), fila «`world_mut().spawn(bundle)`»).

| Sitio | Qué hace | Por qué por esta puerta |
|---|---|---|
| `spawn_unidad`, `src/combat_system.rs:320` | `app.world_mut().spawn((Unidad, PosicionHex, Estadisticas, PerfilCombate, Experiencia, elevacion)).id()` | montar el bundle de 6 componentes de prueba, con valores literales que ningún sistema del juego produciría |
| `src/combat_system.rs:778` | `app.world_mut().despawn(atk)` | forzar una **precondición**: «el atacante ya no existe» antes de lanzar el ataque (simula el contraataque previo del paso 012) |
| `src/game_systems.rs:223` | `app.world_mut().resource_mut::<ColaIniciativa>().orden_unidades = vec![unidad]` | modificar el *interior* de un recurso existente; `App` solo tiene `insert_resource` (reemplazar), no `resource_mut` |

### 2. Observar el resultado después del `update()` (tests)

Las aserciones de las dos baterías crean su query entre updates:

```rust
let mut query = app.world_mut().query::<&CasillaVisual>();   // crear el QueryState
assert_eq!(query.iter(app.world()).len(), 9);                // iterar con &World (lectura)
```

(`src/render_system.rs:167-168`; mismo patrón en `:176`, `:197`, `:215-219`, `:246-252` y en el helper `casilla_en`, `:142-150`.) Detalle curioso de la fuente: **incluso para mirar hace falta la puerta mutable** — `World::query` toma `&mut self` (`world/mod.rs:1864`). Solo necesitas el `&mut World` un instante, para fabricar el `QueryState`; la iteración en sí pide `&World`, y por eso la segunda línea vuelve a `app.world()`.

### 3. Montar el mundo fuera de un schedule (arranque)

El mismo mecanismo sirve en el código de producción: construir el tablero o insertar recursos iniciales *antes* de que corra ningún sistema, o dentro de un sistema exclusivo. En este repo **todavía no existe ese caso**: `main.rs` solo añade `DefaultPlugins` y ni siquiera registra los recursos de `game_systems.rs` (ver [`TODO.md`](../../../TODO.md)). Cuando se conecten, la opción idiomática será un sistema `Startup` con `Commands` (como `dibujar_tablero_inicial`, `src/render_system.rs:37`), no `world_mut()` repartido por el juego.

## Cuándo NO: dentro de un sistema normal

Un sistema del schedule **no puede pedir `&mut World` junto a sus parámetros** (pediría el mundo entero encima de sus propias partes prestadas; el argumento completo está en [comandos-diferidos.md](comandos-diferidos.md), §«Por qué no `&mut World` a secas»). La alternativa legítima dentro del schedule es el **sistema exclusivo**: una `fn` que recibe el mundo entero como parámetro y es un ciudadano de primera clase en Bevy 0.20 (el test `exclusive` de la propia fuente, `bevy_ecs-0.20.1/src/schedule/mod.rs:1116`, la añade con un `add_systems` normal):

```rust
fn exclusiva(world: &mut World) { /* acceso total, inmediato */ }
```

Si además quieres usar parámetros normales (`MessageReader`, `Query`…) dentro, la fuente muestra el patrón `SystemState` (`bevy_ecs-0.20.1/src/system/function_system.rs:225`).

El precio: el scheduler trata a los exclusivos como **siempre en conflicto** con todo —«*exclusive systems are treated as always conflicting, so their ordering is always kept*», `bevy_ecs-0.20.1/src/schedule/config.rs:436`—, así que se ejecutan en orden estricto y sin paralelismo, con un `ApplyDeferred` insertado delante como en cualquier cadena. Para mutar vida o XP no los necesitas: `Query<&mut T>` es más rápido y más seguro. Para crear o borrar entidades: `Commands`. El `&mut World` exclusivo queda para casos excepcionales (spawns condicionales que deben verse *ya*, registro dinámico de sistemas, utilidades de depuración).

![inmediato vs diferido: la franja del update y la zona legal de world_mut](assets/world-mut/linea-de-tiempo-update.svg)

## Trampas conocidas

- **El préstamo de `world_mut()` abarca todo el `App`.** Mientras dura, no puedes llamar a `app.world()`. Por eso los tests crean el `QueryState` en una sentencia (el préstamo muere al terminar el `;`) e iteran en la siguiente con `app.world()`.
- **`despawn` no avisa con panic.** Si el `Entity` no existe, `World::despawn` emite un `warn!` y devuelve `false` (`world/mod.rs:1576`): un `Entity` mal pasado pasa **silencioso**. Si necesitas enterarte, `try_despawn` devuelve `Result` (`world/mod.rs:1588`).
- **Inmediato ≠ diferido mezclado.** En un test, un spawn con `world_mut()` es real al instante; lo encolado con `Commands` dentro de un sistema no se ve hasta `ApplyDeferred`. Si el test *y* el sistema montan el mundo, las aserciones deben contar con ese desfase.
- **Leer también entra por la puerta mutable.** No existe `app.world().query()`; el `QueryState` se fabrica con `&mut World`. Para lecturas sueltas sin query, la puerta inmutable `app.world()` sí sirve: `get::<T>()`, `resource::<T>()` (`app.rs:1168`).
- **Fuera del schedule no hay paralelismo que perder, pero tampoco detección de cambios «gratis».** Un `spawn` directo pone los componentes como *añadidos*; un `Changed<T>` los verá igual (la detección funciona por ticks, no por la puerta usada), pero tú te saltas el orden controlado del schedule: no hay `ApplyDeferred` que medie.

## Comparativa final

| | `Query` / `ResMut` (sistema) | `Commands` (sistema) | `world_mut()` / `&mut World` |
|---|---|---|---|
| Dónde es legal | dentro de un sistema | dentro de un sistema | tests, arranque, sistema exclusivo |
| Cuándo se ve el efecto | inmediato (préstamo directo) | diferido: `ApplyDeferred` | inmediato |
| Paralelismo | el scheduler lo combina | diferido, lo aplica el executor | ninguno: siempre conflicto |
| Ejemplo del repo | `combat_system.rs:147` (`query_estado.get_mut`) | `combat_system.rs:232` (`despawn` en cola) | `combat_system.rs:320` (`spawn_unidad`) |

## Relacionado

- [readme de la carpeta `ecs`](readme.md): el plano general de las piezas.
- [comandos-diferidos.md](comandos-diferidos.md): **la otra puerta** — por qué dentro de un sistema se encolan los cambios estructurales en vez de pedir `&mut World`.
- [el-sprite.md](el-sprite.md): caso práctico del contraste — animar un sprite es mutar `atlas.index` con `Query<&mut TextureAtlas>` dentro del schedule; `world_mut()` ahí ni existe.
- [fundamentos-ecs.md](fundamentos-ecs.md): el vocabulario (`World`, recursos, queries, schedules).
- [Batería de tests del combate](../../tests/bateria-tests/bateria-tests-combat-system.md): el andamiaje `spawn_unidad` / `app_combate` donde vive todo este acceso directo.
