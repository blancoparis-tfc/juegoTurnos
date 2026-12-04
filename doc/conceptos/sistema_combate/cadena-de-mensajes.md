# La cadena de mensajes: decidir, resolver, consecuencias

En [`combat_system.rs`](../../../src/combat_system.rs) **nada llama a nada**. Un ataque no es una llamada a función: es un `Message` en una cola — `EventoAtaque` — que un sistema resuelve en exclusiva; y la muerte no borra unidades: publica `EventoUnidadEliminada` y cada interesado reacciona lo suyo. Es la columna vertebral de arquitectura del combate, y en Bevy 0.20 usa los tipos renombrados **`Message` / `MessageReader` / `MessageWriter`** (antes `Event`/`EventReader`/`EventWriter`) con `add_message::<T>()`.

> El plano general del módulo y el flujo de un fotograma ya están dibujados en el [readme](readme.md) ([`mapa-modulo.svg`](assets/readme/mapa-modulo.svg), [`flujo-mensajes.svg`](assets/readme/flujo-mensajes.svg)). Este documento es la teoría: por qué esta forma y no llamadas directas, qué garantiza el cursor de cada lector, y cómo crece la cadena sin romper nada (011, 012, 025).

## Las tres capas que nunca se tocan

```text
DECISIÓN            →  RESOLUCIÓN                    →  CONSECUENCIAS
ratón (010)            procesar_combate                  gestionar_bajas (004)
IA (023)               — el único que calcula            limpiar_cola_iniciativa (011, 📝)
contraataque (012,📝)  — el único que mata               texto flotante (025, 📝), contadores
   escriben EventoAtaque      escribe el de muerte       cada uno con su MessageReader
```

Con llamadas directas, quien decide tendría que saber *cómo* se calcula el daño (acopla decisión y reglas), y quien matara tendría que conocer a todos los afectados (acopla consecuencias a la resolución). Con mensajes:

- **Decidir no exige conocer las reglas.** El paso 010 (clic contextual) y el 023 (IA) emiten el mismo `EventoAtaque { atacante, defensor }` sin una línea de aritmética. Cuando 012 añada el contraataque, *también* será solo un emisor más.
- **Resolver es caja negra y única.** Solo `procesar_combate` lee `EventoAtaque` y solo él escribe `EventoUnidadEliminada`: hay **un punto de verdad** para el daño y **un solo emisor de la muerte**. Imposible que dos sistemas maten a la vez o que las reglas vivan en dos sitios.
- **Las consecuencias son plug-ins.** Borrar la unidad, purgar la cola de iniciativa, dibujar «¡FLANQUEO!» o contar bajas son lectores independientes del mismo mensaje: se añaden con un `add_systems` nuevo sin tocar al emisor.

## El cursor: cada lector recuerda qué ya leyó

Un `MessageReader<T>` no "vacía" la cola: cada uno mantiene **su propio cursor** dentro del registro del mensaje. Consecuencias:

- **Nadie procesa el mismo mensaje dos veces** — y nadie puede "comerse" al resto: `gestionar_bajas` y el futuro `limpiar_cola_iniciativa` leen el mismo `EventoUnidadEliminada` cada uno una vez. El test `el_cursor_del_reader_no_repite_el_dano` (dos `app.update()`, un solo golpe) fija precisamente esta garantía; es lo que evita el bug clásico de doble daño al reintentar un frame.
- **El orden intrframe importa y se declara.** La App de tests del módulo encadena `(gatillo, procesar_combate, gestionar_bajas, contador_muertes).chain()`: un mensaje escrito por un sistema es visible para los lectores **posteriores de la misma cadena** en el mismo `update()`. Sin `chain()`, Bevy podría ejecutar `gestionar_bajas` antes que `procesar_combate` y la muerte se procesaría un frame tarde (o dos, con contraataques: la cadena 012 exige que bajas corra después de la resolución).
- **Los efectos del mundo no son instantáneos.** `Commands::despawn()` se aplica en *ApplyDeferred*, al final del schedule: dentro del mismo `update()` la entidad muerta aún "existe" para los sistemas que no han corrido; desaparece para todos en el siguiente. Por eso el test de bajas comprueba `world().get()` **después** de `update()`, y por eso la futura limpieza de la `ColaIniciativa` puede leer la muerte sin miedo a una entidad ya liberada.

![Tres lectores, un mensaje, un cursor cada uno](assets/cadena-de-mensajes/cursors.svg)

*El registro de `EventoUnidadEliminada` con tres lectores tras dos frames: cada cursor avanza el suyo. Añadir un cuarto lector (contadores, IA que aprende) no reinicia a los otros tres.*

## La cadena que viene

![Taxonomía de mensajes: hoy (verde) y los pasos pendientes (ámbar)](assets/cadena-de-mensajes/taxonomia-futura.svg)

Hoy la cadena es mínima (dos mensajes) pero ya está cortada a medida de lo que viene:

| Pieza pendiente | Paso | Cómo encaja **sin tocar la resolución** |
|---|---|---|
| Contraataques con `es_contraataque` en `EventoAtaque` | 012 | el contraataque es *otro mensaje emitido dentro de la resolución*; el `continue` de entidades muertas ya protege la cadena (test `atacante_ya_muerto_no_produce_nada`) |
| `limpiar_cola_iniciativa` | 011 | un lector más de `EventoUnidadEliminada`; hoy `despawn` deja entradas fantasma en la `ColaIniciativa` |
| Texto flotante «¡FLANQUEO!» y números de daño | 025 | `procesar_combate` pasará a escribir también `EventoTextoFlotante`; los sistemas de UI lo leen — la aritmética no se mueve |
| IA que evalúa amenazas | 023 | lector de ambos mensajes: sabe quién atacó a quién y quién murió, sin llamar a nada |

Regla que conviene mantener cuando crezca: **un mensaje por hecho del juego** (una orden, una muerte, un texto), emitido por quien lo causa, consumido por quien reacciona. Si algún día un sistema necesita el resultado de otro, no llame: escuche.

## Referencias

- **[readme del módulo](readme.md)**: los dos mensajes como código y el flujo de un fotograma (diagramas canónicos de esta carpeta).
- **[triangulo-de-rasgos.md](triangulo-de-rasgos.md)** y **[altura.md](altura.md)** / **[reparto-de-xp.md](reparto-de-xp.md)**: lo que `procesar_combate` hace entre la orden y la muerte.
- **[flanqueo-colectivo.md](flanqueo-colectivo.md)**: por qué los contraataques (012) nunca flanquean, otra regla colgada de la cadena.
- **[Batería de tests](../../tests/bateria-tests/bateria-tests-combat-system.md)**: el gatillo como emisor de prueba, el espía de muertes y los tests de cursor y `despawn`.
- Pasos de origen: [004](../../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md) (mensajes y sistemas A/B), [011](../../Parte1-Esqueleto/011-limpieza-cola-iniciativa.md), [012](../../Parte1-Esqueleto/012-sistema-contrataques.md), [025](<../../Parte2-motor-ia/025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md>).
