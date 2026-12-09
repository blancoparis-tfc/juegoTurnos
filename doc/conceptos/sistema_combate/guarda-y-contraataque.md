# Guarda y contraataque: reacciones que no se muerden la cola

> Concepto (paso [012](../../Parte1-Esqueleto/012-sistema-contrataques.md)). Explica la regla del contraataque (cifras canónicas en el [GDD 03 §Contraataque](../../gdd/03-combate.md)), por qué la bandera `es_contraataque` impide el bucle infinito A→B→A→B…, y qué pinta el componente `EstadoGuardia` que ya está en el código. Verificado contra `src/combat_system.rs`, `src/game_systems.rs` y la fuente de `bevy_ecs-0.20.1`.

## 1. Dos cosas distintas que el nombre «guardia» confunde

| | Estado actual | Dónde vive la regla |
|---|---|---|
| **Contraataque** (012) | 📝 especificado; `EventoAtaque` aún **no** tiene el campo `es_contraataque` (`src/combat_system.rs:66-69` solo tiene `atacante`/`defensor`) | [GDD 03 §Contraataque](../../gdd/03-combate.md): defensor sobrevive + distancia 1 + no era contraataque → responde a **×0.75**, sin PA, sin flanqueo |
| **Guardia / Overwatch** | 💡 diseño de futuro: `EstadoGuardia { activo: bool }` existe en `src/game_systems.rs:37-39` como **componente huérfano** que ningún sistema consume | [GDD 12-futuro](../../gdd/12-futuro.md) (A15) y la idea original en `doc/diseño/Documento_de_Diseno_Hex_Tactics_Final.docx.md` §12: gastar los 2 PA en un ataque reactivo contra quien viole la zona de control |

Esta página trata la **maquinaria anti-recursión** que ambos comparten: un sistema que *reacciona* a un efecto del propio sistema. El 012 la implementa ya en el diseño; si la guardia llega, deberá usar la misma puerta.

## 2. La regla del contraataque, en orden

El paso 012 añade a `procesar_combate` una evaluación al final de cada `EventoAtaque` resuelto. La cadena de condiciones, tal como la fija el GDD:

1. el defensor **sobrevive** (vida > 0 tras aplicar daño);
2. el golpe fue **cuerpo a cuerpo**: `distancia == 1` — los arqueros son inmunes (la variante «contraataque a distancia con penalización» quedó descartada, GDD 03);
3. el golpe recibido **no era ya un contraataque**: `!evento.es_contraataque`.

Si se cumplen, el defensor emite un nuevo `EventoAtaque` con `es_contraataque: true` que el atacante recibe **en el fotograma siguiente**. El contraataque se resuelve por el mismo pipeline de daño —triángulo → altura → ×0.75— pero **sin aplicar flanqueo** (solo los ataques directos flanquean, GDD 03 y [flanqueo-colectivo.md](flanqueo-colectivo.md)) y **sin gastar PA** del defensor.

![la cadena A golpea a B, B contraataca, y la puerta es_contraataque corta el segundo intento](assets/guarda-y-contraataque/bucle-bloqueado.svg)

## 3. Por qué no hay bucle infinito: el marcador viaja en el mensaje

El peligro es obvio: si todo golpe que sobrevive provoca una respuesta, A→B→A→B… no termina nunca y cada vuelta gasta computations y (peor) daña dos veces por turno. La solución del 012 es un **marcador terminal en el propio evento**: la pregunta «¿puedo contraatacar?» incluye «¿esto ya era una respuesta?». Como el marcador viaja *dentro del mensaje*, la cadena tiene longitud exactamente 1 por construcción:

```rust
// doc 012, evaluación final de procesar_combate
if !murio && !evento.es_contraataque && distancia == 1 {
    // encolamos el contraataque ... con es_contraataque: true
}
```

Tres propiedades del patrón, generalizables a cualquier reacción (guardia, oportunidad, reacciones de rasgos):

- **El estado de la cadena viaja con el evento, no con la entidad.** No hay un `contragolpe_pendiente` que haya que resetear en la unidad: un marcador por entidad se olvida; un campo del mensaje no puede quedar sucio porque el mensaje muere al consumirse.
- **La puerta se evalúa al emitir, no al recibir**: el segundo `EventoAtaque` ni siquiera se crea. Un filtro «no procesar contra-contraataques al recibirlo» también funcionaría, pero ensuciaría el pipeline de eventos con mensajes que nunca resuelven.
- **Combina con el resto del pipeline sin casos especiales**: el contraataque entra por la misma `query_info`/`query_estado` de `procesar_combate`; lo único que cambian son las condiciones de entrada/salida del propio bucle (`es_contraataque` multiplica ×0.75 y anula el flanqueo, doc 012 / GDD 03).

El mecanismo de emisión —`commands.queue`— es la forma diferida de inyectar un evento desde dentro de un sistema; está explicado en [comandos-diferidos.md](../ecs/comandos-diferidos.md) y no lo repetimos. Por qué `procesar_combate` no puede llevar `MessageReader<EventoAtaque>` y `MessageWriter<EventoAtaque>` a la vez, y qué otras salidas ofrece Bevy 0.20 (`MessageMutator`, `write_message`), está en [lector-y-escritor-del-mismo-mensaje.md](../ecs/lector-y-escritor-del-mismo-mensaje.md). Dados verificados en 0.20.1: `Commands::queue` toma `impl Command` (`bevy_ecs-0.20.1/src/system/commands/mod.rs:558`) y toda clausura `FnOnce(&mut World)` implementa `Command` (`commands/command.rs:117`), así que `commands.queue(move |world| { world.write_message(EventoAtaque { es_contraataque: true, ..}) })` se aplica al vaciar la cola de comandos del sistema. Un `MessageReader` con cursor propio (así funciona `procesar_combate`, `src/combat_system.rs:98`) no ve el evento encolado en el mismo fotograma: el golpe de respuesta se resuelve **en el update siguiente**, que es justo la semántica «cadena corta y legible» del GDD.

Consecuencia defensiva ya visible en el código de hoy: como el atacante puede morir antes del fotograma del contraataque, `procesar_combate` descarta el evento si alguna de las entidades ya no existe (`src/combat_system.rs:100-107`) — patrón documentado en [cadena-de-mensajes.md](cadena-de-mensajes.md).

## 4. La guardia (💡): la misma puerta, otros estados

Si el overwatch del diseño (§12) se implementa, una unidad en guardia reacciona a la entrada enemiga en su sector con un ataque *originado por otro sistema*. Ese ataque reactivo es, para todas las reglas de arriba, un `EventoAtaque` normal: si no se le pone marcador propio («fue una reacción de guardia»), el **objetivo superviviente contraatacaría a la unidad en guardia**, y con varias guardias cruzadas se puede montar una cascada difícil de razonar. El diagrama de estados propuesto:

![sin guardia, en guardia y última guardia: transiciones por gasto de PA, incursión y turno propio](assets/guarda-y-contraataque/estados-guardia.svg)

Ninguna transición está cerrada en el GDD (la casilla sigue 💡 en 12-futuro); lo que sí puede afirmarse hoy es el invariante: **toda reacción en cadena necesita un marcador que la declare terminal antes de emitir la siguiente**. Cuando la guardia entre en roadmap, la auditoría de diseño (`doc/informes/informe-auditoria-diseno-original.md`, A15) recomienda además decidir si se mantiene el componente huérfano o se le da uso — no dejar `EstadoGuardia` flotando para siempre.

## Relacionado

- Cifras canónicas (×0.75, 2 PA, distancia): [GDD 03 §Contraataque](../../gdd/03-combate.md) — con su diagrama `assets/03-combate/contraataque.svg` (inmunidad del arquero), que esta página no duplica.
- El pipeline donde se inserta el ×0.75: [readme de sistema_combate](readme.md) (`pipeline-dano.svg`).
- Quién emite y consume mensajes, y el descarte por entidad muerta: [cadena-de-mensajes.md](cadena-de-mensajes.md).
- El mecanismo diferido: [comandos-diferidos.md](../ecs/comandos-diferidos.md).
- Leer y escribir el mismo tipo de mensaje en un sistema: [lector-y-escritor-del-mismo-mensaje.md](../ecs/lector-y-escritor-del-mismo-mensaje.md).
- Sin flanqueo en contraataques: [flanqueo-colectivo.md](flanqueo-colectivo.md).
- Paso de origen: [012](../../Parte1-Esqueleto/012-sistema-contrataques.md) (bandera, 75 %, `commands.queue` y las trazas de consola para verificarlo).
