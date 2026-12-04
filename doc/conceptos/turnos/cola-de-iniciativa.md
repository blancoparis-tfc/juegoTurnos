# La cola de iniciativa: un recurso con *referencias*, no con dueños

> Concepto. Explica por qué `ColaIniciativa` puede quedarse con entradas podridas cuando una unidad muere (`despawn`), qué hace exactamente el juego si `indice_actual` apunta a un muerto o se sale del rango, y por qué el paso [011](../../Parte1-Esqueleto/011-limpieza-cola-iniciativa.md) —`limpiar_cola_iniciativa`— no es un detalle de limpieza sino una pieza obligatoria del ciclo. Verificado contra `src/game_systems.rs` y la fuente de `bevy_ecs-0.20.1`; las reglas de reajuste canónicas están en la tabla del [GDD 02](../../gdd/02-turnos.md).

## 1. Qué guarda realmente la cola

```rust
// src/game_systems.rs:52-54
pub struct ColaIniciativa {
    pub orden_unidades: Vec<Entity>, // Entidades ordenadas por velocidad (mayor a menor)
    pub indice_actual: usize,        // Posición de la unidad que tiene el turno
}
```

Un `Entity` no es un puntero vivo ni un «handle» que Bevy mantenga al día: es un **valor copiable de dos enteros**, `index` + `generation` (`bevy_ecs-0.20.1/src/entity/mod.rs:424-431`). La `generation` sube cada vez que un índice es desspawnado (`entity/mod.rs:623-625`), así que la ID vieja nunca se confunde con una entidad nueva que reutilice el hueco — pero tampoco se actualiza.

Consecuencia directa: **despawnear a una unidad no borra su entrada de la cola.** `ColaIniciativa` es un recurso como cualquier `Vec`: Bevy no lo inspecciona cuando algo desaparece del `World`, y no existe «listener» automático de bajas. La única forma de que la lista refleje la realidad es que un sistema la purgue — ese es el 011.

## 2. Los dos modos de romperse

![cola con un muerto señalada por el índice frente a la cola purgada con el índice reajustado](assets/cola-de-iniciativa/cola-con-muerto.svg)

**A. Turno fantasma (el índice apunta a un muerto, el índice sigue válido).** `sistema_movimiento_tactico` pide los componentes de la entidad activa con `query.get_mut(entidad_activa)` (`src/game_systems.rs:105-108`). Para una entidad ya despawneada, `get_mut` devuelve `Err(QueryEntityError::NotSpawned)` (`bevy_ecs-0.20.1/src/query/error.rs:17-19`), y el `if let Ok(…)` del esqueleto **salta el bloque en silencio**. El juego no revienta: simplemente *nadie actúa ese turno*, la cola avanza como si nada y el jugador pierde una activación sin ninguna señal. Es el fallo peor porque es silencioso.

**B. Index out of bounds (el índice se sale de la lista).** El acceso es indexado directo: `cola.orden_unidades[cola.indice_actual]` (`src/game_systems.rs:105`). Si alguien *elimina entradas* de la lista sin reajustar el índice —que es justo lo que hace un `Vec::remove` al encoger la longitud—, el puntero puede quedar en `len` o más allá y el indexado **panica** y tumba el juego. Por eso las dos mitades del 011 van juntas: quitar a la víctima **y** corregir `indice_actual` según la posición en la que estaba.

## 3. Por qué las tres reglas del 011 son las correctas

`limpiar_cola_iniciativa` escucha los eventos de baja (`EventoUnidadEliminada`, emitido por `procesar_combate` al morir una unidad — ver [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md)), busca a la víctima con `position` y aplica el ajuste según *dónde* estaba. La tabla canónica con el ejemplo `[Héroe, Orco, Soldado]` está en el [GDD 02](../../gdd/02-turnos.md); aquí solo el razonamiento geométrico de por qué cada caso hace lo que hace:

- **Víctima antes del índice (`pos < indice`)**: al `remove`, todo lo de la derecha se corre un hueco; la unidad activa cambia de posición pero no de identidad, así que `indice_actual -= 1` la sigue apuntando.
- **Víctima en el índice o después**: la lista se encoge pero el puntero sigue señalando a la misma entidad (o a la siguiente si era su turno) — ningún ajuste es necesario, salvo el chequeo de rango.
- **El índice queda fuera (`indice ≥ len`) o la cola se vacía**: la víctima era la última de la línea de tiempo, así que en la práctica «ya actuaron todos»: se resetea a 0 **y se emite `EventoFinRondaGlobal`** — los supervivientes recargan PA y la economía cierra la ronda normal, no se pierde el cierre. Sin ese cierre, una muerte en el último turno dejaría PA a medias y tesorería sin cobrar.

## 4. Por qué el orden se recalcula cada ronda

`calcular_linea_de_tiempo` no ordena una vez al desplegar y ya: en el ciclo del 009 se vuelve a ejecutar en cada cierre global, y el orden puede cambiar porque la propia partida cambia los datos que lo alimentan:

- la `velocidad` no es constante: sube con nivel (017/018) y el entorno (014) puede modificar atributos;
- el plantel cambia: mueren unidades (cola purgada, §3) y entran refuerzos (reclutamiento, 029) — recalcular los incluye sin casos especiales;
- el coste es trivial: ordenar `n log n` sobre dos decenas de enteros una vez por ronda, no por frame.

Y la convención de schedule que lo acompaña: el recálculo debe correr **antes** que los sistemas que leen la cola (`sistema_movimiento_tactico`, movimiento/combate/IA), o en el primer frame de la ronda nueva actuaría con el orden de la anterior. Es la misma razón por la que el repo fija el orden canónico de `Update` en el GDD.

Un detalle pendiente y honesto: hoy el desempate de velocidades iguales es lo que dé la query, porque `sort_by` en Rust es **estable** — mantiene el orden relativo de empates, que depende del orden de iteración de entidades. Con dos unidades a velocidad 6 no hay regla escrita de cuál va antes. Si algún día se quieren *replays* o IA deterministas garantis, hará falta un desempate explícito (p. ej. por `Entity::index()`); conviene fijarlo al implementar el 023, no después.

## Relacionado

- Reglas y cifras canónicas: [GDD 02 — Sistema de turnos](../../gdd/02-turnos.md), con los diagramas `assets/02-turnos/cola-iniciativa.svg` y `limpieza-cola.svg` (esta página no los duplica: explica el «por qué» detrás).
- El ciclo del que la cola es el reloj: [readme de esta carpeta](readme.md).
- Quién emite `EventoUnidadEliminada` y cómo viaja: [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md).
- Por qué los efectos estructurales (spawns/despawns) no son inmediatos y la purga debe leerlos *después*: [comandos-diferidos.md](../ecs/comandos-diferidos.md).
- Pasos: [003](../../Parte1-Esqueleto/003-Arquitectura-ecs.md) (la cola nace), [009](../../Parte1-Esqueleto/009-Fin-de-turnos-y-ciclo-de-rondas.md) (avance de índice), [011](../../Parte1-Esqueleto/011-limpieza-cola-iniciativa.md) (purga), 023 (la IA consume el mismo reloj).
