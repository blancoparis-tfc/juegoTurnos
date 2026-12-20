# La cola de iniciativa: un recurso con *referencias*, no con dueños

> Concepto. Explica por qué `ColaIniciativa` puede quedarse con entradas podridas cuando una unidad muere (`despawn`), qué hace exactamente el juego si `indice_actual` apunta a un muerto o se sale del rango, y por qué el paso [011](../../Parte1-Esqueleto/011-limpieza-cola-iniciativa.md) —`limpiar_cola_iniciativa`— no es un detalle de limpieza sino una pieza obligatoria del ciclo. Verificado contra `src/game_systems.rs` y la fuente de `bevy_ecs-0.20.1`; las reglas de reajuste canónicas están en la tabla del [GDD 02](../../gdd/02-turnos.md).

## 1. Qué guarda realmente la cola

```rust
// src/game_systems.rs:62-65
pub struct ColaIniciativa {
    pub orden_unidades: Vec<Entity>, // Entidades ordenadas por velocidad (mayor a menor)
    pub indice_actual: usize,        // Posición de la unidad que tiene el turno
}
```

Un `Entity` no es un puntero vivo ni un «handle» que Bevy mantenga al día: es un **valor copiable de dos enteros**, `index` + `generation` (`bevy_ecs-0.20.1/src/entity/mod.rs:424-431`). La `generation` sube cada vez que un índice es desspawnado (`entity/mod.rs:623-625`), así que la ID vieja nunca se confunde con una entidad nueva que reutilice el hueco — pero tampoco se actualiza.

![la entrada muerta de la cola conserva (índice 3, generación 0) mientras la entidad reciclada del mismo índice nace con generación 1](assets/cola-de-iniciativa/entity-y-generacion.svg)

Consecuencia directa: **despawnear a una unidad no borra su entrada de la cola.** `ColaIniciativa` es un recurso como cualquier `Vec`: Bevy no lo inspecciona cuando algo desaparece del `World`, y no existe «listener» automático de bajas. La única forma de que la lista refleje la realidad es que un sistema la purgue — ese es el 011.

## 2. Los dos modos de romperse

![cola con un muerto señalada por el índice frente a la cola purgada con el índice reajustado](assets/cola-de-iniciativa/cola-con-muerto.svg)

**A. Turno fantasma (el índice apunta a un muerto, el índice sigue válido).** `sistema_movimiento_tactico` lee la activa con indexado directo —`let entidad_activa = cola.orden_unidades[cola.indice_actual];` (`src/game_systems.rs:187`)— y la busca barriendo la query `With<Unidad>` (`:198-208`): una entidad despawneada **no aparece en la iteración**, así que `pos_activa_actual` se queda en `None` y el guarda `let Some(origen) = pos_activa_actual else { continue; }` (`:212-214`) **descarta la orden en silencio**. El juego no revienta: simplemente *nadie actúa ese turno*, la cola avanza como si nada y el jugador pierde una activación sin ninguna señal. Es el fallo peor porque es silencioso. (Matiz honesto: el esqueleto original del 007 pedía la activa con `query.get_mut` y su `Err(QueryEntityError::NotSpawned)` (`bevy_ecs-0.20.1/src/query/error.rs:17-19`) bajo un `if let Ok(…)`; el comportamiento observable —salto silencioso del turno— es el mismo, lo que cambia es el mecanismo.)

**B. Index out of bounds (el índice se sale de la lista).** El acceso es indexado directo: `cola.orden_unidades[cola.indice_actual]` (`src/game_systems.rs:187`, y de nuevo en `gestionar_avance_turno` `:380`). Si alguien *elimina entradas* de la lista sin reajustar el índice —que es justo lo que hace un `Vec::remove` al encoger la longitud—, el puntero puede quedar en `len` o más allá y el indexado **panica** y tumba el juego. Por eso las dos mitades del 011 van juntas: quitar a la víctima **y** corregir `indice_actual` según la posición en la que estaba.

## 3. Por qué las tres reglas del 011 son las correctas

`limpiar_cola_iniciativa` (`src/game_systems.rs:401`) escucha los eventos de baja (`EventoUnidadEliminada`, emitido por `procesar_combate` al morir una unidad — ver [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md)), busca a la víctima con `position` y aplica el ajuste según *dónde* estaba. La tabla canónica con el ejemplo `[Héroe, Orco, Soldado]` está en el [GDD 02](../../gdd/02-turnos.md); aquí solo el razonamiento geométrico de por qué cada caso hace lo que hace:

- **Víctima antes del índice (`pos < indice`)**: al `remove`, todo lo de la derecha se corre un hueco; la unidad activa cambia de posición pero no de identidad, así que `indice_actual -= 1` la sigue apuntando.
- **Víctima en el índice o después**: la lista se encoge pero el puntero sigue señalando a la misma entidad (o a la siguiente si era su turno) — ningún ajuste es necesario, salvo el chequeo de rango.
- **El índice queda fuera (`indice ≥ len`) o la cola se vacía**: la víctima era la última de la línea de tiempo, así que en la práctica «ya actuaron todos»: se resetea a 0 **y se emite `EventoFinRondaGlobal`** — los supervivientes recargan PA y la economía cierra la ronda normal, no se pierde el cierre. Sin ese cierre, una muerte en el último turno dejaría PA a medias y tesorería sin cobrar.

## 4. Por qué el orden se recalcula cada ronda

El ciclo del 009 pide recalcular la línea de tiempo en cada cierre global, y el orden *debería* poder cambiar porque la propia partida cambia los datos que lo alimentan:

- la `velocidad` no es constante: sube con nivel (017/018) y el entorno (014) puede modificar atributos;
- el plantel cambia: mueren unidades (cola purgada, §3) y entran refuerzos (reclutamiento, 029) — recalcular los incluye sin casos especiales;
- el coste es trivial: ordenar `n log n` sobre dos decenas de enteros una vez por ronda, no por frame.

**Estado honesto (2026-12-20):** en la app real `calcular_linea_de_tiempo` (`src/game_systems.rs:94`) solo corre en `Startup` (`src/main.rs:97`) y en la cadena `OnExit(Victoria)` del reset de mapa (`src/main.rs:180`, plan 094); **no** hay registro en `Update`, así que dentro de la batalla la ronda cierra (`EventoFinRondaGlobal` recarga PA y cobra economía, §3) reutilizando el mismo orden. Oleada y reserva sí entran en la cola — spawnen antes del recálculo en las dos cadenas—; lo que falta es el recálculo por ronda para refuerzos a mitad de batalla (los reclutas del 029 entran por la tienda y llegan con el reset, pero nada más entra en plena batalla).

Y la convención de schedule que lo acompaña: el recálculo debe correr **antes** que los sistemas que leen la cola (`sistema_movimiento_tactico`, movimiento/combate/IA), o en el primer frame de la ronda nueva actuaría con el orden de la anterior. Es la misma razón por la que el repo fija el orden canónico de `Update` en el GDD.

Un detalle pendiente y honesto: hoy el desempate de velocidades iguales lo da la query, porque `sort_by` en Rust es **estable** — mantiene el orden relativo de los empates, que depende del orden de iteración de las entidades—. Con dos unidades a la misma velocidad no hay regla escrita de cuál va antes; si algún día se quieren *replays* o una IA determinista, hará falta un desempate explícito (p. ej. por `Entity::index()`). Conviene fijarlo al implementar el 023, no después.

## 5. Ejemplo trabajado: la cola del nivel 1

![la cola del nivel 1 con el índice sobre la activa y las tres en espera con posición y PA intactos](assets/cola-de-iniciativa/activa-vs-inactivas.svg)

En la escena real del nivel 1 (reserva del jugador + oleada del doc 030, plan 094) la línea de tiempo que construye `calcular_linea_de_tiempo` (`:94`) es `[Trasgo (16), Héroe (15), Orco (11), Soldado (10)]` —descendente por velocidad— y `indice_actual = 0`. Mientras toca el Trasgo (la IA lo mueve), las otras tres son **inactivas**: su posición y sus PA quedan intactos porque `sistema_movimiento_tactico` solo toca la entidad del índice (`:187`, `:201-204`); lo fija el test `solo_se_mueve_la_unidad_activa_de_la_cola` de la batería de `game_systems`: la inactiva «no se entera» (`pos_inactiva` intacta, `:1467`) y «ni gasta PA» (`pa_inactiva.actuales == 2`, `:1468`).

Cada `EventoFinTurno` corre el índice un hueco (`gestionar_avance_turno`, `:358`: `indice_actual += 1`); al pasarse del final, índice a 0 y `EventoFinRondaGlobal` (`:372-378`): la economía cobra y todos recargan PA (`sistema_economia_ronda`, `:307`).

Y un segundo ejemplo, la purga sobre la misma cola: si muere el Orco (posición 2) mientras la activa es el Soldado (posición 3), `limpiar_cola_iniciativa` (`:401`) quita la posición 2 y —`pos < índice`— resta 1 al índice: la lista queda `[Trasgo, Héroe, Soldado]` con `indice_actual = 2`, y el Soldado **sigue** teniendo el turno. La tabla canónica de los tres casos de reajuste está en el [GDD 02](../../gdd/02-turnos.md).

## Relacionado

- Reglas y cifras canónicas: [GDD 02 — Sistema de turnos](../../gdd/02-turnos.md), con los diagramas `assets/02-turnos/cola-iniciativa.svg` y `limpieza-cola.svg` (esta página no los duplica: explica el «por qué» detrás).
- El ciclo del que la cola es el reloj: [readme de esta carpeta](readme.md).
- El rol activo en sí (quién lo lee, cómo rota, presupuesto de PA): [unidad-activa.md](unidad-activa.md).
- Quién emite `EventoUnidadEliminada` y cómo viaja: [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md).
- Por qué los efectos estructurales (spawns/despawns) no son inmediatos y la purga debe leerlos *después*: [comandos-diferidos.md](../ecs/comandos-diferidos.md).
- Pasos: [003](../../Parte1-Esqueleto/003-Arquitectura-ecs.md) (la cola nace), [009](../../Parte1-Esqueleto/009-Fin-de-turnos-y-ciclo-de-rondas.md) (avance de índice), [011](../../Parte1-Esqueleto/011-limpieza-cola-iniciativa.md) (purga), 023 (la IA consume el mismo reloj).
