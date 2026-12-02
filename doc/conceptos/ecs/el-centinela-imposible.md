# El centinela imposible: un valor que la realidad no puede producir

> Concepto. Explica qué es un **valor centinela** (`sentinel value`), por qué en `unidad_colocada_en_su_hex_con_z_10` se hace spawn de una unidad con `Transform::from_xyz(999.0, 999.0, 999.0)` en vez de `Transform::default()`, y por qué ese valor tiene que ser *imposible* para ser útil. Comprobado contra la fuente de `bevy_ecs-0.20.1` y contra `src/render_system.rs`.

## Qué es

Un **centinela** es un valor normal del tipo de datos que se usa con un significado especial: «aquí todavía no hay dato de verdad». Es un marcador colocado a propósito para que cualquier parte del programa —o cualquiera que lea un log— lo reconozca.

Le llamamos **imposible** cuando el valor no solo es especial por convención, sino que **no puede salir de otra manera**: ninguna combinación de datos reales lo produce. Los tres de `(999.0, 999.0, 999.0)` no son una coordenada de tablero disfrazada: son un valor que `a_pixel` *no puede generar* (ver más abajo).

Acepta tres reglas, y la tercera es la que lo diferencia de un simple valor por defecto:

1. **Nunca se lee.** Nadie pregunta «¿dónde está la unidad?» mientras lleve el centinela.
2. **Alguien lo pisa antes de usarlo.** Aquí lo pisa `sincronizar_visuales_unidades` en el primer `update()`.
3. **Es buscable.** Un grep por `999.0` o un `dbg!` lo encuentran literalmente. Si en una captura aparece el centinela, el bug es visible en vez de silencioso.

## Por qué existe: el motor obliga a poner algo

`Transform` es un componente del motor, no nuestro. Un sprite 2D sin `Transform` no se dibuja, y Bevy no tiene un `Transform` «vacío» ni un `Option<Transform>` que consultar. Nuestro *bundle* de unidad es `(Unidad, PosicionHex(coord), Transform)` y el `Transform` hay que rellenarlo **en el instante del spawn**, justo cuando todavía no ha habido ningún fotograma del sistema que sabe calcularlo.

Rust resuelve el «aún no existe» con `Option<T>`. Pero aquí el problema es distinto: la pieza **sí existe** y su componente **sí está**; lo que falta es el *valor correcto*, que solo puede poner el sistema. Sustituir el componente por `Option` obligaría a reescribir todas las consultas que lo piden (`&mut Transform`) sin ganar nada: el centinela se queda en el mismo tipo y solo cambia el valor.

![lo que se dibuja en pantalla según el valor con que nace la unidad](assets/el-centinela-imposible/tres-formas-de-spawn.svg)

*Panel a: si el sistema fallase, una unidad nacida con `Transform::default()` quedaría en `(0,0,0)`, que es el centro exacto del hex `(0,0)` — invisible encima del suelo, sin ruido. Paneles b y c: con el centinela la ficha cae fuera de la vista, y con centinela + aserción el test lo detecta además antes de mirar la pantalla.*

## El ejemplo del repo, paso a paso

![los tres pasos: nace imposible, un update, colocada](assets/el-centinela-imposible/nacido-imposible.svg)

Qué ocurre en el test `unidad_colocada_en_su_hex_con_z_10` (`src/render_system.rs:264-294`):

```rust
// 1. spawn: PosicionHex ya dice DÓNDE; el Transform es un centinela imposible
.spawn((Unidad, PosicionHex(HexCoord::new(2, -1)), Transform::from_xyz(999.0, 999.0, 999.0)))

// 2. un único app.update()

// 3. el Transform real: a_pixel(2,-1) = (129.90, 75.00) elevado a Z = 10
```

Lo que **no** hace el centinela: colocar la unidad. La colocación la hace el filtro `Changed<PosicionHex>` de `sincronizar_visuales_unidades` (`src/render_system.rs:105`). En el doc oficial de `Changed`, en `bevy_ecs-0.20.1/src/query/filter.rs:926`:

> *A filter on a component that only retains results the first time after they have been added **or** mutably dereferenced.*

Un componente **recién añadido cuenta como cambiado**, así que la unidad entra en el bucle en su primer fotograma aunque nadie la haya movido, y su `Transform` se reescribe con `a_pixel(coord)` y `Z = 10`. Eso se comprueba aparte: `cambio_de_posicion_mueve_el_sprite` (`:299`) y `sin_cambio_no_vuelve_a_mover` (`:328`) hacen spawn con `Transform::default()` y **no necesitan centinela** para quedar bien colocadas.

Un matiz de ese mismo doc (líneas 938-942): si el spawn llega por `Commands` en vez de `app.world_mut().spawn()` —el caso real del juego, no el del test—, la entidad y sus componentes solo son visibles **después de `ApplyDeferred`**; ver [comandos-diferidos.md](comandos-diferidos.md). El centinela sigue siendo inocente mientras tanto: nadie lo lee antes.

## La propiedad «imposible», en números

Con `RADIO_HEXAGONO = 50.0` (`src/render_system.rs:16`), `a_pixel` proyecta así: `x = radio·√3·(q + r/2)`, `y = −radio·1.5·r` (`src/hex_grid.rs:86-95`).

| Comprobación | Resultado |
|---|---|
| ¿Puede `a_pixel` dar `y = 999`? | No. `y` es siempre múltiplo de `radio·1.5 = 75`; `999 / 75 = 13.32` no es entero (`r = -13.32` no es una fila válida). |
| ¿Hay algún hex cuyo centro sea `(999, 999)`? | No hace falta buscarlos: el eje `y` ya lo descarta. |
| Tamaño real del mapa de prueba | Suelo 3×3 → `x ∈ [-129.9, 129.9]`, `y ∈ [-75, 75]`. El centinela queda a ~869 px del centro. |
| Con losetas Kenney (radio 70, doc 048) | `999 / 105 = 9.51`: sigue sin ser entero, y harían falta más de 9 filas. |
| Visibilidad | La ventana por defecto de Bevy 0.20 es de 1280×720 px físicos (`bevy_window-0.20.1/src/window.rs:910`). Con la cámara centrada en el origen, `(999, 999)` cae en el borde: no forma parte del área donde el mapa tiene sentido. |

Un detalle del centinela usado en los tests: lleva `Z = 999`, no `Z = 10`. Aunque el `x,y` coincidiera con un hex, el orden de dibujo tampoco lo colocaría donde una ficha real.

## Centinela frente a las alternativas propias de Rust

| Técnica | ¿El compilador te obliga a manejar el caso? | Coste |
|---|---|---|
| `Option<T>` | Sí | hay que cambiar tipos y consultas; no aplica a componentes que el motor exige |
| `Ref<T>` / `is_changed()` | No (consulta en tiempo de ejecución) | nada: es la otra cara del propio filtro `Changed` |
| componente marcador aparte | No | una pieza de ECS más que sincronizar |
| **centinela imposible** | **No** — es convención, no tipo | cero: mismo tipo, valor absurdo, buscable en grep |

Centinelas clásicos fuera de Rust, para poner el patrón en contexto: `-1` como «no encontrado», `EOF` en C, `i32::MAX` como «infinito» en las colas de prioridad de A*, `NaN` en coma flotante. Con `NaN` hay trampa: rompe `==` (ningún valor es igual a `NaN`), así que no se puede comparar contra el centinela; con `999.0` sí, y por eso la aserción «no quedó en el centinela» es trivial de escribir. Y en Rust la primera opción siempre es el tipo: el propio pathfinding del proyecto ya lo hace, `obtener_coste_movimiento` devuelve `Option<u32>` y `None` significa «casilla infranqueable» (doc 020) — ahí no hay centinela porque el dato **no existe**. El centinela del `Transform` es lo contrario: el dato existe y es obligatorio, solo falta el valor correcto.

## Trampas conocidas

- **Que el centinela coincida con un dato real.** Es el fallo del patrón. `(0.0, 0.0, 0.0)` es un candidato natural como «sin valor» y aquí es justo el centro del hex `(0,0)`: el error se vuelve invisible. Elegir un valor imposible es trabajo de diseño, no un número redondo al azar.
- **Leerlo antes de que nadie lo pise.** Si un sistema consulta el `Transform` de una unidad recién creada en el mismo fotograma y antes de `sincronizar_visuales_unidades`, obtiene la basura. El orden de sistemas manda.
- **Que sobreviva a un `update()`.** Si el centinela aparece en una captura o en un log, ya no es un marcador: es un síntoma. Revisa si el filtro `Changed` disparó y si el componente realmente se añadió (no solo se mutó).
- **Confundir centinela con lógica.** El centinela no coloca: coloca `Changed<PosicionHex>`. Borrarlo no arregla ni estropea la colocación; solo cambia qué se vería si la colocación fallase.

## Cómo endurecerlo (propuesta, no aplicada)

Dos pasos que encajarían en `src/render_system.rs` si algún día se toca el módulo:

```rust
/// Transform imposible: ni un hex lo produce ni la cámara lo muestra.
const TRANSFORM_CENTINELA: Transform = Transform::from_xyz(999.0, 999.0, 999.0);
```

y en el test, una aserción negativa que convierte un fallo silencioso en un fallo ruidoso:

```rust
assert_ne!(t.translation, Vec3::new(999.0, 999.0, 999.0), "la ficha sigue en el centinela");
```

Se deja como propuesta porque el comportamiento ya está cubierto por las aserciones de posición de la batería.

## Dónde se usa en este repo

| Sitio | Uso | Nota |
|---|---|---|
| `src/render_system.rs:275` | `Transform::from_xyz(999.0, 999.0, 999.0)` en el spawn del test | único centinela literal del código |
| `doc/tests/bateria-tests-render-system.md:40,47` | lo llama «`Transform` centinela `999,999,999`» | de ahí sale el nombre |
| `src/render_system.rs:307, 333` | `Transform::default()` en otros dos tests | demuestra que el centinela no es necesario para colocar |

## Relacionado

- [readme de la carpeta `ecs`](readme.md) y [fundamentos del ECS](fundamentos-ecs.md).
- [Commands: la cola de cambios estructurales](comandos-diferidos.md) — el `ApplyDeferred` que separa el spawn encolado de su efecto.
- [hex_grid: `a_pixel` y por qué su imagen nunca da `(999,999)`](../hex_grid/readme.md).
- [Batería de tests de `render_system`](../../tests/bateria-tests-render-system.md), bloque 2 — el test que usa el centinela.
