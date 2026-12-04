# Detección de cambios: los *change ticks* y los filtros `Changed` / `Added` / `Ref`

> Concepto. Explica cómo sabe Bevy que «esto cambió desde la última vez que miré»: los sellos de tiempo (`change ticks`) que lleva cada componente, los filtros `Changed<T>` y `Added<T>`, y `Ref<T>` / `is_changed()`. Verificado contra la fuente de `bevy_ecs-0.20.1`, no de memoria. Es la maquinaria que ya usa `src/render_system.rs` (`Changed<PosicionHex>`) y que consumirán los pasos [005](../../Parte1-Esqueleto/005-Renderizado-hexagonal.md), [008](../../Parte1-Esqueleto/008-Indicadores-visuales-de-rango.md) y [017](../../Parte1-Esqueleto/017-sistema-subida-nivel-level-up.md).

## 1. No son banderas: son sellos de tiempo

Bevy no compara valores ni guarda bool «sucio» por componente. Cada componente guarda dos enteros —los *cuándo*— junto al dato:

```rust
// bevy_ecs-0.20.1/src/change_detection/tick.rs:199-205
pub struct ComponentTicks {
    /// Tick recording the time this component or resource was added.
    pub added: Tick,
    /// Tick recording the time this component or resource was most recently changed.
    pub changed: Tick,
}
```

Un `Tick` es solo un `u32` opaco del **reloj del mundo** (`tick.rs:23-25`). En 0.20.1 ese reloj no avanza «un paso por fotograma»: avanza **cada vez que corre un sistema** — `FunctionSystem::run_unsafe` llama a `world.increment_change_tick()` al empezar (`src/system/function_system.rs:710`) y anota ese valor como `last_run` del sistema al terminar (`:741`). Un sistema que **nunca corrió** tiene `last_run = 0` (`function_system.rs:56`), y «la nota del propio `tick.rs:16`: *a system that hasn't been run yet has a `Tick` of 0*» — por eso el primer `Changed`/`Added` de un sistema recién registrado dispara con todo.

Dónde viven físicamente esos sellos: en las columnas del storage. Cada `Column` de la tabla guarda el array de datos **más arrays paralelos de ticks** (`src/storage/table/column.rs:27-32`: `added_ticks`, `changed_ticks`, y en 0.20.1 también `changed_by` —la `Location` del código que mutó por última vez— y un `summary_tick` por columna). El sparse set reutiliza la misma `Column` como parte densa (`src/storage/sparse_set.rs:159`). Filtrar por «cambió desde…» es leer un entero, no recorrer entidades «por si acaso».

## 2. La pregunta que hacen todos los filtros: `is_newer_than`

El criterio completo cabe en tres líneas (`tick.rs:63-66`):

```rust
pub fn is_newer_than(self, last_run: Tick, this_run: Tick) -> bool {
    let ticks_since_insert = this_run.relative_to(self).tick.min(MAX_CHANGE_AGE);
    let ticks_since_system = this_run.relative_to(last_run).tick.min(MAX_CHANGE_AGE);
    ticks_since_system > ticks_since_insert
}
```

Leído en castellano: «el componente se mutó **después** de la última vez que yo (el sistema) miré». Nada compara el valor anterior con el nuevo; solo sellos. Los `relative_to` son aritmética modular con tope `MAX_CHANGE_AGE` (`tick.rs:28-33`): un cambio antiquísimo se considered «viejo» y deja de contar, y por eso el entero puede dar vueltas sin romper nada.

![los fotogramas como reloj compartido: la mutación sella, cada sistema recuerda su último tick leído](assets/deteccion-de-cambios/ticks-linea-del-tiempo.svg)

## 3. Los tres filtros, y por qué «añadido cuenta como cambiado»

| Filtro | Qué pregunta | Fuente |
|---|---|---|
| `Changed<T>` | «¿me mutaron o me añadieron desde mi última pasada del **sistema**?» | `query/filter.rs:926` — *retains results the first time after they have been **added or** mutably dereferenced* — ; decisión con el sello `changed` en `filter.rs:1147` |
| `Added<T>` | «¿me **crearon** desde mi última pasada?» (solo la primera vez) | `filter.rs:693,757` — lee el sello `added` (`:909,916`) |
| `Ref<T>` / `is_changed()` | lo mismo que `Changed` pero decidido dentro del bucle, sobre la entidad ya obtenida | `change_detection/params.rs:752`; `is_changed` delega en `is_changed_after(last_run)` → el mismo `is_newer_than` del sello `changed` (`traits.rs:376-391`) |

Tres detalles verificados que desmontan mitos frecuentes:

- **«Added cuenta como Changed» no es magia ni herencia de archetype:** al insertar, Bevy escribe *el mismo tick* en los dos sellos — `ComponentTicks::new(change_tick)` pone `added = changed` (`tick.rs:223-228`). Por eso el spawn entra por `Changed` la primera vez. El caso jugado (el `Transform` centinela que se pisa en el primer `update()`) ya está contado en [el-centinela-imposible.md](el-centinela-imposible.md); no lo repetimos aquí.
- **Ninguno de los dos es arquetipal:** `Changed<T>` y `Added<T>` declaran `IS_ARCHETYPAL = false` (`filter.rs:1130` y `:893`) porque filtran **por entidad** leyendo los sellos; el coste es un `u32` por candidato, no una reconstrucción de query.
- **Mutar es *dereferenciar*, no asignar:** la doc de `Changed` lo dice explícitamente (`filter.rs:930-931`): *simply mutably dereferencing a component is considered a change*. Un `pos.0.q += 0` dispara igual que un cambio real; un `&T` de solo lectura jamás sella.

![Added mira el sello de nacimiento, Changed el de última mutación: quién ve qué en cada caso](assets/deteccion-de-cambios/added-vs-changed.svg)

## 4. El patrón reactivo del repo: «solo redibuja cuando cambia»

El trío spawn → mutación → filtrado es justo la forma de trabajar de estos sitios:

- `sincronizar_visuales_unidades` usa `(With<Unidad>, Changed<PosicionHex>)` (`src/render_system.rs:105`): pinta la ficha la primera vez (sello `added == changed` del spawn) y en cada reubicación, y **no** vuelve a tocar el `Transform` si nadie movió la unidad. Está probado por `cambio_de_posicion_mueve_el_sprite` y `sin_cambio_no_vuelve_a_mover` (`src/render_system.rs:299` y `:328`); su línea de tiempo ya está dibujada en [render-sincronizar-antes-despues.svg](../../tests/bateria-tests/render-sincronizar-antes-despues.svg) — no la redibujamos.
- Paso [008](../../Parte1-Esqueleto/008-Indicadores-visuales-de-rango.md): los anillos de rango se recoloran al cambiar la selección; `Changed` sobre el componente/marcador de selección evita repintar cada fotograma.
- Paso [017](../../Parte1-Esqueleto/017-sistema-subida-nivel-level-up.md): la subida de nivel se detectará con `Changed<Experiencia>` — la XP puede mutar muchas veces por combate y el level-up solo interesa cuando el sello se mueve (la otra mitad del 017, el reparto, está en [reparto-de-xp.md](../sistema_combate/reparto-de-xp.md)).

## 5. Las salidas de emergencia explícitas

Cuando el cambio ocurre sin `&mut` (interior mutabilidad con `Cell`, `Mutex`, un recurso compartido), Bevy no puede verlo: hay que decirlo a mano con `set_changed()`, que estampa el tick actual y registra el `Location` en `changed_by` (`change_detection/traits.rs:139`; implementación en `params.rs:1514-1516`). En 0.20.1 existen además `set_added()` (`traits.rs:148`) y `set_last_changed(Tick)` (`:156`). Lo contrario es `bypass_change_detection()` (`traits.rs:171`): un `&mut` real **sin sello** — los filtros `Changed`/`Added` y los `Ref` seguirán creyendo que nada cambió; Útil solo para hot paths muy medidos. Y para casos extremos, el trait `System` expone `get_last_run`/`set_last_run` (`system/system.rs:157,165`) con la advertencia de *escape hatch*: mover el «desde cuándo» de un sistema a mano.

## 6. Trampas conocidas

- **Escribir sin cambiar sigue contando como cambio.** No hay comparación de valores: si un sistema escribe el mismo número cada fotograma, sus consumidores con `Changed` trabajarán cada fotograma. Ordena sistemas para que quien escribe solo escriba de verdad.
- **`Ref<T>` dentro del bucle no es gratis ni es un flag:** es la misma comparación de sellos; si vas a mutar condicionalmente, lee con `Ref::is_changed()` y mutar después sella solo si hubo escritura.
- **El sello lo pone la mutación, no la lectura:** un sistema que *lea* `Changed<T>` pero consuma el cambio mutando *otro* componente no resetea el sello del primero — el «ya lo procesé» es *su* `last_run`, no una bandera del componente. Dos sistemas con `Changed<T>` sobre el mismo componente lo ven cada uno su primera pasada tras el cambio.
- **Mundos nuevos, reloj a cero:** un segundo `App`/`World` (los tests con `MinimalPlugins`) empieza en `Tick 0`: todos los componentes cuentan como añadidos-cambiados en la primera pasada. Es el motivo de que los tests de `render_system` vean pintar la ficha sin mutarla.
- **Un cambio viejísimo deja de ser visible:** más allá de `MAX_CHANGE_AGE` los sellos se aplastan (`tick.rs:28-33`); un sistema que no corre durante miles de pasadas puede perder cambios. En un juego por turnos a 60 fps no es un problema; en sistemas condicionales raros, tenlo presente.

## Relacionado

- El caso de uso del repo: [el-centinela-imposible.md](el-centinela-imposible.md) (spawn con valor imposible + primer `update()`), [comandos-diferidos.md](comandos-diferidos.md) (el `Commands` whose efectos aparecen sellados como `added` tras `ApplyDeferred`).
- Cámara y picking (la otra pata del 006): [camara-y-espacios-de-coordenadas.md](camara-y-espacios-de-coordenadas.md).
- Batería de tests: [bateria-tests-render-system.md](../../tests/bateria-tests-render-system.md), bloque de `Changed`.
- Fuentes verificadas (2026-12-04, crates en `~/.cargo/registry`): `bevy_ecs-0.20.1/src/change_detection/tick.rs:16,23-33,63-66,199-205,223-228`, `change_detection/traits.rs:139,148,156,171,376-391`, `change_detection/params.rs:752,979,1514-1516`, `query/filter.rs:693,757,849,893,909,926,996,1086,1130,1147,1154`, `system/function_system.rs:32-37,56,698-710,739-741`, `system/system.rs:157,165`, `storage/table/column.rs:27-32`, `storage/sparse_set.rs:159,313,325`.
