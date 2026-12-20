# turnos — cómo avanza el reloj del combate

Aquí va la **teoría** del ciclo de turno que gobierna todos los `src/*.rs` de turno y combate: la cola de iniciativa, quién actúa ahora, y qué se dispara cuando la cola se agota. Las **cifras de diseño** (PA, costes, mantenimientos) viven solo en el [GDD 02 — Sistema de turnos](../../gdd/02-turnos.md); esta carpeta explica la maquinaria, no la reescribe. Los procedimientos para construirlo están en los pasos [003](../../Parte1-Esqueleto/003-Arquitectura-ecs.md), [009](../../Parte1-Esqueleto/009-Fin-de-turnos-y-ciclo-de-rondas.md) y [011](../../Parte1-Esqueleto/011-limpieza-cola-iniciativa.md).

> Estado del código hoy (2026-12-20): todo lo de esta carpeta **corre en la app real** —
> `calcular_linea_de_tiempo` va en la cadena de `Startup` (`configurar_escena →
> dibujar_tablero_inicial → desplegar_desde_reserva → calcular_linea_de_tiempo`, `src/main.rs:97`)
> **y** en la cadena `OnExit(Victoria)` del reset de mapa (`src/main.rs:180`, plan 094);
> `sistema_movimiento_tactico`, `sistema_economia_ronda` y los sistemas del ciclo de turno van en
> `Update`; los mensajes `EventoFinTurno` / `EventoFinRondaGlobal` son reales (`add_message` +
> lectores/escritores, cubiertos por las [baterías de `game_systems`](../../tests/bateria-tests-game-systems.md)
> y de [`main`](../../tests/bateria-tests-main.md)). Lo único que aún no está cableado es el
> *recálculo* de la línea de tiempo al cerrar ronda dentro de la batalla: la oleada del 030 y la
> reserva sí entran en la cola (spawnen antes del recálculo en las dos cadenas), pero nada nuevo
> entra a mitad de partida.

## La idea en tres frases

1. Al empezar el combate (y al cerrar cada ronda —objetivo del 009 que la app real aún no cablea—), `calcular_linea_de_tiempo` ordena **todas las unidades vivas de mayor a menor `velocidad`** y deja `indice_actual = 0`: actúa primero la más rápida.
2. El recurso `ColaIniciativa` es el único reloj del juego: `orden_unidades: Vec<Entity>` es la línea de tiempo y `indice_actual` apunta a **quién tiene el turno ahora**. Todo lo demás (movimiento, ataque, IA del 023) pregunta ahí en vez de decidir por su cuenta.
3. Cuando el índice recorre la cola entera, la ronda termina: se resetea a 0 y se emite `EventoFinRondaGlobal`, que en cadena cobra la economía, recarga los Puntos de Acción y avanza el entorno.

![una ronda en el tiempo: los turnos salen ordenados por velocidad y el cierre global marca el salto de ronda](assets/readme/linea-de-tiempo-velocidad.svg)

Ojo con el significado de `velocidad`: en este juego **decide el orden dentro de la ronda, no cuántas veces actúa cada unidad** — cada unidad actúa una vez por ronda. En un sistema ATB clásico, velocidades 6:3:1 darían 6, 3 y 1 activaciones; aquí solo cambian la posición en la cola. (La cifra canónica de PA por turno está en el GDD.)

## El ciclo completo

![diagrama de estados del ciclo turno → fin de turno → cierre de ronda → nueva línea de tiempo](assets/readme/ciclo-turno-ronda.svg)

Las aristas del diagrama son exactamente los sistemas del 009:

| Flecha | Sistema | Qué hace |
|---|---|---|
| turno → fin de turno | `detectar_input_fin_turno` | `Espacio` emite `EventoFinTurno` (durante la IA, la IA misma lo emite al agotar PA: 023) |
| fin de turno → siguiente índice | `gestionar_avance_turno` | `indice_actual += 1`; si `≥ len`, resetea a 0 y emite `EventoFinRondaGlobal` |
| cierre → economía + PA | `sistema_economia_ronda` | solo corre al recibir el evento (ya no cada frame): mantenimiento, ingresos, `pa.actuales = pa.maximos` |
| cierre → nueva línea | `calcular_linea_de_tiempo` | reordena y reinicia el índice para la ronda siguiente — **hoy no cableado en la app real**: la cola solo se ordena en `Startup` y en `OnExit(Victoria)`, así que la ronda siguiente reutiliza el mismo orden |

Y una convención de schedule que el repo hace cumplir (ver `AGENTS.md` y la lista canónica del [GDD 02](../../gdd/02-turnos.md)): **`calcular_linea_de_tiempo` corre antes que los sistemas que consumen la cola** — en particular antes de `sistema_movimiento_tactico`. Hoy la regla se cumple **por etapa**: corre en `Startup` y en `OnExit(Victoria)`, antes que cualquier `Update` (plan 041). Dos matices: el orden fino de los sistemas de `Update` sigue sin fijar (deuda 2 del [mapa ECS](../../arquitectura/readme.md)) y como la cola solo se recalcula en esas dos cadenas, una unidad que spawnara a mitad de batalla (nada hoy: los reclutas del 029 llegan con el reset) no entraría en la cola salvo que se cablee el recálculo por ronda.

## Qué hay en esta carpeta

| Página | Trata | Cuándo leerla |
|---|---|---|
| [cola-de-iniciativa.md](cola-de-iniciativa.md) | la cola como recurso que guarda *referencias* a entidades: por qué el `despawn` no borra entradas, qué es un «turno fantasma», de dónde sale el *index out of bounds* y por qué `limpiar_cola_iniciativa` (011) es obligatorio | cuando implementes muertes a mitad de ronda o leas el 011 |
| [unidad-activa.md](unidad-activa.md) | el rol de «activa» como **posición que la cola señala**, no componente: quiénes lo leen (movimiento, IA, anillos, panel), cómo rota (Espacio/IA → avance → cierre de ronda) y su presupuesto de 2 PA | cuando necesites saber quién actúa o toques un consumidor de `indice_actual` |
| [economia-de-ronda.md](economia-de-ronda.md) | el cobro de cada ronda como **evento** (`EventoFinRondaGlobal`): los cinco pasos del sistema, por qué no corre por frame, y por qué la bancarrota de hoy es un recorte sin hambruna | cuando toques `sistema_economia_ronda`, la tesorería o leas el GDD 05 |

## Relacionado

- Contrato de diseño con todas las cifras: [GDD 02 — Sistema de turnos](../../gdd/02-turnos.md) (y sus diagramas `assets/02-turnos/` — esta carpeta no los duplica, los amplía con el «por qué»).
- Pasos de origen: [003](../../Parte1-Esqueleto/003-Arquitectura-ecs.md) (componentes, `ColaIniciativa`, línea de tiempo), [009](../../Parte1-Esqueleto/009-Fin-de-turnos-y-ciclo-de-rondas.md) (eventos y ciclo), [011](../../Parte1-Esqueleto/011-limpieza-cola-iniciativa.md) (purga por muertes); la IA consume el mismo ciclo en `023-INTELIGENCIA-ARTIFICIAL-BÁSICA(IA)-enemigo` (Parte 2).
- Pruebas que sujetan la teoría: `linea_de_tiempo_ordena_por_velocidad_descendente` y las de avance/economía en `src/game_systems.rs` (módulo `tests`).
- Cómo se propaga una orden de ataque durante un turno: [cadena-de-mensajes.md](../sistema_combate/cadena-de-mensajes.md).
- Quién actúa ahora (el rol activo, sus consumidores y su presupuesto): [unidad-activa.md](unidad-activa.md).
