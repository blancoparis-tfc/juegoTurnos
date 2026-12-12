# Batería de tests de `ai_system.rs`

Explicación de los 23 tests unitarios del módulo `ai_system::tests` (en `src/ai_system.rs`). Cubren la única función pública del módulo, `procesar_turno_ia`: la IA enemiga que decide **una acción por pulso** — atacar si hay objetivo a tiro, avanzar con A\* si no, o ceder el turno — siguiendo las tres prioridades del paso [023](<../Parte2-motor-ia/023-INTELIGENCIA-ARTIFICIAL-BÁSICA(IA)-enemiga.md>). Son la fotografía del WIP del 023; las reglas de diseño viven en el [GDD 07](../gdd/07-ia-enemiga.md), la tabla de costes en el [GDD 01](../gdd/01-tablero-y-mundo.md) y los números del enemigo (18 de daño, defensa 5, rasgo `Distancia`) en el doc 010.

> La teoría general de A\* (f = g + h, conjuntos open/closed) ya está ilustrada en [ruta-a-estrella.svg](../gdd/assets/07-ia/ruta-a-estrella.svg) del GDD; aquí no se redibuja: cada figura de esta batería dibuja **la aserción de su test**.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test ai_system::tests                    # toda la batería (23 tests)
cargo test ai_system::tests::la_ia_no_panica   # las dos guardas `.get()` del bloque 1
cargo test ai_system::tests::end_to_end        # el test de integración del bloque 5
```

## Decisiones de diseño

- **Tests inline (`#[cfg(test)] mod tests` dentro del archivo)**: `hex_tactics` es un crate binario y Rust no permite tests de integración contra un binario; además así el andamiaje (`EspiaIA`, `spawn_unidad`, `fijar_tablero`, `fijar_cola`) convive con el sistema que prueban.
- **`MinimalPlugins`, nunca `DefaultPlugins`** (regla de la casa): sin ventana ni audio. La app de test monta `ColaIniciativa`, `TableroTactico`, `EntornoBatalla` y el espía, y encadena `procesar_turno_ia → espia_ia` en `Update` para leer los eventos del mismo fotograma.
- **El espía `EspiaIA`**: cuenta los `EventoAtaque` y los `EventoFinTurno` que viajan por el mensaje y guarda el último par atacante/defensor, para afirmar sobre el *contenido* del evento y no solo sobre su existencia. Mismo patrón que `AtaquesDetectadas` en `game_systems::tests`.
- **El truco del `Timer` de 0 s**: el andamiaje sustituye `TemporizadorIA` por un `Timer::from_seconds(0.0, TimerMode::Repeating)`; en Bevy 0.20.1 un temporizador de duración 0 cumple `just_finished()` en cada tick, así que **cada `app.update()` vale una activación completa de la IA** sin esperar los 0.6 s de la partida real. Los 0.6 s reales se fijan aparte en `el_pulso_de_reflexion_frena_a_la_ia` (con un pulso de 60 s que no basta para actuar).
- **Una acción por pulso**: la IA no encadena ataques y movimientos en la misma activación — excepto el movimiento, que recorre *toda* la ruta que los PA permitan en un solo pulso (doc 023: «tantos pasos como los PA permitan»).
- **La IA no calcula daño**: emite `EventoAtaque` y lo resuelve `procesar_combate` (doc 011). El bloque 5 lo prueba end to end con la cadena de combate real (`procesar_combate → limpiar_cola_iniciativa → gestionar_bajas`).
- **Regresiones del borrador fijadas como tests**: `.get()` en vez de indexación directa de la cola (tests 3 y 4), `>=` en vez de `>` para pagar un paso (test 18), el `else` que emite fin de turno cuando no hay ruta (test 20 — sin él el juego se colgaba) y el `return` tras cada `write` de fin de turno (test 21 — el borrador emitía dos eventos por activación).
- **Números del enemigo del doc 010**: 18 de daño, defensa 5, rango 1, `RasgoCombate::Distancia`, `bando_jugador: false`. El héroe del bloque 5 lleva la defensa 10 del plan 066 y 1 HP de vida para que el remate sea determinista.
- **Tablero mínimo**: `fijar_tablero` inserta solo las casillas indicadas; todo lo demás queda fuera del mapa y el A\* lo descarta. Los tests de movimiento afirman **posición final y PA restantes**, no la ruta exacta (los rodeos tienen empates, igual que en la batería de `pathfinding_system`).

## Bloque 1 — Guardas y ritmo

Cinco tests que fijan *cuándo NO decide la IA*: en turno ajeno, mientras respira el pulso de reflexión, con la cola vacía o desbordada, y sin PA. Son las entradas del sistema antes de evaluar ninguna prioridad.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_ia_no_actua_en_el_turno_del_jugador` | Con la unidad activa del bando jugador, la enemiga no ataca, no termina el turno, no se mueve y los PA del jugador quedan intactos | La guarda de bando es la primera línea del 023: la IA solo decide la unidad activa con `bando_jugador == false`; si actuara en turno ajeno, usurparía las decisiones del jugador. | [ai-la_ia_no_actua_en_el_turno_del_jugador.svg](bateria-tests/ai-la_ia_no_actua_en_el_turno_del_jugador.svg) |
| `el_pulso_de_reflexion_frena_a_la_ia` | El `TemporizadorIA` por defecto dura 0.6 s; con un pulso de 60 s, un solo `update()` no produce ataque, movimiento ni gasto de PA | El pulso de reflexión existe para que las acciones de la IA se lean en pantalla; el test fija además el número 0.6 del doc 023, así que cambiarlo rompe la especificación a propósito. | [ai-el_pulso_de_reflexion_frena_a_la_ia.svg](bateria-tests/ai-el_pulso_de_reflexion_frena_a_la_ia.svg) |
| `la_ia_no_panica_con_cola_vacia` | Cola de iniciativa vacía (el `Default`): `.get(indice_actual)` devuelve `None` y el sistema retorna sin pánico | Regresión del borrador, que indexaba la cola directamente: con `orden_unidades` vacía eso paniquea. La guarda debe fallar en silencio, no en rojo. | [ai-la_ia_no_panica_con_cola_vacia.svg](bateria-tests/ai-la_ia_no_panica_con_cola_vacia.svg) |
| `la_ia_no_panica_con_indice_fuera_de_rango` | Cola con 1 unidad e `indice_actual = 3`: `.get(3)` → `None` → return | La misma guarda, pero con índice desbordado: con indexación directa el pánico sería «index out of bounds» en plena partida. | [ai-la_ia_no_panica_con_indice_fuera_de_rango.svg](bateria-tests/ai-la_ia_no_panica_con_indice_fuera_de_rango.svg) |
| `la_ia_con_cero_pa_termina_su_turno` | IA con 0 PA y objetivo a tiro → `EventoFinTurno` inmediato, cero ataques, PA intactos | La guarda de PA va **antes** de evaluar objetivos: sin puntos de acción no puede pagar nada. `gestiona_avance_turno` recibe el evento y pasa el turno. | [ai-la_ia_con_cero_pa_termina_su_turno.svg](bateria-tests/ai-la_ia_con_cero_pa_termina_su_turno.svg) |

![La IA no actúa en el turno del jugador](bateria-tests/ai-la_ia_no_actua_en_el_turno_del_jugador.svg)

*`la_ia_no_actua_en_el_turno_del_jugador`: la activa es la J cian (bando jugador); la A roja no decide nada — ni ataca, ni se mueve, ni termina el turno ajeno.*

![El pulso de reflexión frena a la IA](bateria-tests/ai-el_pulso_de_reflexion_frena_a_la_ia.svg)

*`el_pulso_de_reflexion_frena_a_la_ia`: el reloj de 0.6 s (ámbar) manda; hasta que expire, `just_finished()` es falso y la IA ni se inmuta.*

![La IA no pánica con cola vacía](bateria-tests/ai-la_ia_no_panica_con_cola_vacia.svg)

*`la_ia_no_panica_con_cola_vacia`: los tres huecos punteados son la cola vacía; `.get(0)` → `None` → return limpio.*

![La IA no panica con índice fuera de rango](bateria-tests/ai-la_ia_no_panica_con_indice_fuera_de_rango.svg)

*`la_ia_no_panica_con_indice_fuera_de_rango`: la flecha ámbar salta por encima de la cola de 1 unidad hasta el índice 3; `.get()` lo absorbe sin pánico.*

![La IA con 0 PA termina su turno](bateria-tests/ai-la_ia_con_cero_pa_termina_su_turno.svg)

*`la_ia_con_cero_pa_termina_su_turno`: objetivo a tiro, pero 0 PA: la guarda paga antes que el deseo y cede el turno.*

## Bloque 2 — Prioridad 1: atacar

Cinco tests del ataque: el evento en sí, el rango efectivo (día/noche), el desempate por vida y el coste en PA hasta agotarlos.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_ia_ataca_a_un_objetivo_dentro_de_su_rango` | Distancia 1 ≤ rango 1 → exactamente un `EventoAtaque` con atacante = IA y defensor = jugador, cuesta 1 PA (2 → 1), no la mueve y no termina el turno | Prioridad 1 del 023: la IA solo *decide* el ataque — el daño lo calcula `procesar_combate` (doc 011). Afirmar atacante/defensor evita un evento emitido al revés. | [ai-la_ia_ataca_a_un_objetivo_dentro_de_su_rango.svg](bateria-tests/ai-la_ia_ataca_a_un_objetivo_dentro_de_su_rango.svg) |
| `la_ia_archera_dispara_a_distancia_dos_en_dia` | Arquero con rango base 2 dispara a distancia 2 en día despejado sin acercarse | La IA usa `calcular_rango_efectivo` (`environment_system`), no el rango base: con Día/Despejado el rango efectivo no se recorta. | [ai-la_ia_archera_dispara_a_distancia_dos_en_dia.svg](bateria-tests/ai-la_ia_archera_dispara_a_distancia_dos_en_dia.svg) |
| `la_ia_prefiere_el_objetivo_de_menos_vida` | Dos objetivos a igual rango (50 HP y 5 HP) → el defensor es el de 5 HP | Desempate `min_by_key(vida_actual)`: rematar primero (doc 023). Sin él, la IA malbarataría el ataque en el sano. | [ai-la_ia_prefiere_el_objetivo_de_menos_vida.svg](bateria-tests/ai-la_ia_prefiere_el_objetivo_de_menos_vida.svg) |
| `la_noche_recorta_el_rango_de_la_ia` | Mismo arquero: de día dispara a 2; al caer la noche el rango efectivo cae a 1 y la IA avanza a (1,0) gastándose el PA restante | El ejemplo del doc 023: el entorno cambia la decisión de la IA — de noche el arquero cierra distancia en vez de disparar. | [ai-la_noche_recorta_el_rango_de_la_ia.svg](bateria-tests/ai-la_noche_recorta_el_rango_de_la_ia.svg) |
| `la_ia_gasta_un_pa_por_ataque` | Tres pulsos: ataque (PA 2 → 1), ataque (PA 1 → 0), fin de turno | Cada activación hace UNA acción gated por `TemporizadorIA`; atacar cuesta 1 PA hasta agotarlos, y el pulso siguiente cierra el turno. | [ai-la_ia_gasta_un_pa_por_ataque.svg](bateria-tests/ai-la_ia_gasta_un_pa_por_ataque.svg) |

![La IA ataca a un objetivo dentro de su rango](bateria-tests/ai-la_ia_ataca_a_un_objetivo_dentro_de_su_rango.svg)

*`la_ia_ataca_a_un_objetivo_dentro_de_su_rango`: flecha roja de la A al J a distancia 1; sale un `EventoAtaque` y cuesta 1 PA.*

![La arquera IA dispara a distancia 2 en día](bateria-tests/ai-la_ia_archera_dispara_a_distancia_dos_en_dia.svg)

*`la_ia_archera_dispara_a_distancia_dos_en_dia`: la flecha punteada salta el hex intermedio — rango efectivo 2 con Día/Despejado.*

![La IA prefiere el objetivo de menos vida](bateria-tests/ai-la_ia_prefiere_el_objetivo_de_menos_vida.svg)

*`la_ia_prefiere_el_objetivo_de_menos_vida`: a igual rango, `min_by_key` elige al J de 5 HP; el de 50 HP queda descartado.*

![La noche recorta el rango de la IA](bateria-tests/ai-la_noche_recorta_el_rango_de_la_ia.svg)

*`la_noche_recorta_el_rango_de_la_ia`: mismo escenario en dos paneles — de día dispara a 2, de noche el rango cae a 1 y la IA avanza.*

![La IA gasta 1 PA por ataque](bateria-tests/ai-la_ia_gasta_un_pa_por_ataque.svg)

*`la_ia_gasta_un_pa_por_ataque`: la secuencia de tres pulsos con el Timer de 0 s del andamiaje.*

## Bloque 3 — Prioridad 2: avanzar con A\*

Ocho tests del movimiento: la elección del objetivo más cercano, el recorrido completo en un pulso, los dos obstáculos (agua y casillas ocupadas) y la tabla de costes compartida con el jugador (bosque, lluvia, PA justos).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_ia_no_ataca_fuera_de_rango` | Cuerpo a cuerpo (rango 1) con objetivo a distancia 2 → cero ataques, pero avanza con A\* gastando 1 PA | Prioridad 1 falla → prioridad 2: el ataque no se emite, el movimiento sí. Fija que la IA no se queda parada mirando. | [ai-la_ia_no_ataca_fuera_de_rango.svg](bateria-tests/ai-la_ia_no_ataca_fuera_de_rango.svg) |
| `la_ia_avanza_un_paso_hacia_el_enemigo_mas_cercano` | Enemigos a distancia 2 y 3 → la IA avanza hacia el más cercano (queda en (1,0)) con 1 PA | `min_by_key(distancia_a)` elige el objetivo; el A\* busca la casilla libre más barata junto a él. Sin desempate, la IA coulda hacia el lejano. | [ai-la_ia_avanza_un_paso_hacia_el_enemigo_mas_cercano.svg](bateria-tests/ai-la_ia_avanza_un_paso_hacia_el_enemigo_mas_cercano.svg) |
| `la_ia_gasta_los_pa_avanzando_paso_a_paso` | Objetivo a distancia 3 con PA 2 → en UN pulso la IA llega a (2,0) con PA 0 | El 023: «tantos pasos como los PA permitan» en un solo pulso — no un paso por pulso. Fija la semántica del bucle de movimiento. | [ai-la_ia_gasta_los_pa_avanzando_paso_a_paso.svg](bateria-tests/ai-la_ia_gasta_los_pa_avanzando_paso_a_paso.svg) |
| `la_ia_rodea_el_agua_con_la_ruta_de_menor_coste` | Lago en (1,0) → la IA lo esquiva por (1,-1)→(2,-1), termina adyacente al objetivo con PA 0 y nunca pisa el agua | El agua llega al A\* como `None` (infranqueable); el rodeo cuesta 2 PA. Se afirma posición y coste, no la ruta exacta (hay empates de rodeo). | [ai-la_ia_rodea_el_agua_con_la_ruta_de_menor_coste.svg](bateria-tests/ai-la_ia_rodea_el_agua_con_la_ruta_de_menor_coste.svg) |
| `la_ia_evita_las_casillas_ocupadas` | Una aliada tapona (1,0) → la IA la rodea igual y llega adyacente; la tapona no se mueve | `casillas_ocupadas` se pasa al A\*: todas las tropas, de ambos bandos, son obstáculo. El «rodeo» del GDD 07 tiene dos mitades. | [ai-la_ia_evita_las_casillas_ocupadas.svg](bateria-tests/ai-la_ia_evita_las_casillas_ocupadas.svg) |
| `el_coste_del_bosque_se_cobra_dos_pa_a_la_ia` | El único paso es bosque → la IA entra y se gasta los PA 2 → 0 | La IA usa la misma tabla de costes que el jugador (`obtener_coste_movimiento`, GDD 01); un coste distinto la haría impredecible. | [ai-el_coste_del_bosque_se_cobra_dos_pa_a_la_ia.svg](bateria-tests/ai-el_coste_del_bosque_se_cobra_dos_pa_a_la_ia.svg) |
| `la_lluvia_embarra_el_bosque_de_la_ia` | Bosque bajo Lluvia = 3 PA; con solo 2 PA la IA no se mueve, no gasta PA y termina el turno | El barro afecta también a la IA; y si no hay paso posible, prioridad 3: cede el turno en vez de colgarse. | [ai-la_lluvia_embarra_el_bosque_de_la_ia.svg](bateria-tests/ai-la_lluvia_embarra_el_bosque_de_la_ia.svg) |
| `la_ia_puede_moverse_con_pa_exactamente_iguales_al_coste` | Montaña que cuesta exactamente los 2 PA disponibles → la IA entra y se queda a 0 | Regresión del off-by-one del borrador (`>` en vez de `>=`); la misma convención que el jugador (`game_systems.rs:265`). | [ai-la_ia_puede_moverse_con_pa_exactamente_iguales_al_coste.svg](bateria-tests/ai-la_ia_puede_moverse_con_pa_exactamente_iguales_al_coste.svg) |

![La IA no ataca fuera de rango: avanza](bateria-tests/ai-la_ia_no_ataca_fuera_de_rango.svg)

*`la_ia_no_ataca_fuera_de_rango`: el objetivo está a 2 y el rango es 1; la flecha cian es el avance, no el ataque.*

![La IA avanza hacia el enemigo más cercano](bateria-tests/ai-la_ia_avanza_un_paso_hacia_el_enemigo_mas_cercano.svg)

*`la_ia_avanza_un_paso_hacia_el_enemigo_mas_cercano`: dos J (d = 2 y d = 3); la meta del A\* es la casilla barata junto al cercano.*

![La IA gasta los PA avanzando paso a paso](bateria-tests/ai-la_ia_gasta_los_pa_avanzando_paso_a_paso.svg)

*`la_ia_gasta_los_pa_avanzando_paso_a_paso`: un pulso, dos pasos, PA 0 — la ruta completa que los PA permitían.*

![La IA rodea el agua con la ruta de menor coste](bateria-tests/ai-la_ia_rodea_el_agua_con_la_ruta_de_menor_coste.svg)

*`la_ia_rodea_el_agua_con_la_ruta_de_menor_coste`: el polilínea cian esquiva el lago por la fila de arriba; nunca pisa (1,0).*

![La IA evita las casillas ocupadas](bateria-tests/ai-la_ia_evita_las_casillas_ocupadas.svg)

*`la_ia_evita_las_casillas_ocupadas`: la T roja (aliada) bloquea (1,0); la ruta cian la rodea igual.*

![El bosque se cobra 2 PA a la IA](bateria-tests/ai-el_coste_del_bosque_se_cobra_dos_pa_a_la_ia.svg)

*`el_coste_del_bosque_se_cobra_dos_pa_a_la_ia`: entrar al bosque cuesta los 2 PA exactos — misma tabla que el jugador.*

![La lluvia embarra el bosque de la IA](bateria-tests/ai-la_lluvia_embarra_el_bosque_de_la_ia.svg)

*`la_lluvia_embarra_el_bosque_de_la_ia`: el barro sube el bosque a 3 PA; con 2 PA la IA no entra y cede el turno.*

![PA exactamente iguales al coste: la IA sí se mueve](bateria-tests/ai-la_ia_puede_moverse_con_pa_exactamente_iguales_al_coste.svg)

*`la_ia_puede_moverse_con_pa_exactamente_iguales_al_coste`: PA 2 == coste 2 de la montaña → entra. Regresión del `>` del borrador.*

## Bloque 4 — Prioridad 3: fin de turno

Tres formas de ceder el turno y la garantía de que emite **un solo evento por activación**.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_ia_termina_el_turno_sin_objetivos_vivos` | Sin ninguna unidad del bando jugador → un `EventoFinTurno`, cero ataques | Prioridad 3: si no queda nadie a quien atacar ni avanzar, cede el turno. | [ai-la_ia_termina_el_turno_sin_objetivos_vivos.svg](bateria-tests/ai-la_ia_termina_el_turno_sin_objetivos_vivos.svg) |
| `la_ia_termina_el_turno_si_no_hay_ruta` | Objetivo cercado por un anillo de agua (sus 6 vecinas son Agua) → `mejor_ruta = None` → fin de turno, sin moverse | Regresión del borrador: sin el `else` de la ruta la IA se colgaba sin emitir nada y el juego se atascaba. | [ai-la_ia_termina_el_turno_si_no_hay_ruta.svg](bateria-tests/ai-la_ia_termina_el_turno_si_no_hay_ruta.svg) |
| `la_ia_emite_un_solo_fin_de_turno_por_activacion` | Dos activaciones → exactamente dos `EventoFinTurno` (uno por activación) | Regresión del doble write del borrador (`write` sin `return` + caída a prioridad 2): cada ruta de fin de turno retorna tras emitir. | [ai-la_ia_emite_un_solo_fin_de_turno_por_activacion.svg](bateria-tests/ai-la_ia_emite_un_solo_fin_de_turno_por_activacion.svg) |

![La IA termina el turno sin objetivos vivos](bateria-tests/ai-la_ia_termina_el_turno_sin_objetivos_vivos.svg)

*`la_ia_termina_el_turno_sin_objetivos_vivos`: la A es la única unidad viva; sin objetivos, prioridad 3.*

![La IA termina el turno si no hay ruta](bateria-tests/ai-la_ia_termina_el_turno_si_no_hay_ruta.svg)

*`la_ia_termina_el_turno_si_no_hay_ruta`: las 6 casillas alrededor del J son Agua; ninguna casilla libre alcanzable → `None` → cede el turno.*

![La IA emite un solo fin de turno por activación](bateria-tests/ai-la_ia_emite_un_solo_fin_de_turno_por_activacion.svg)

*`la_ia_emite_un_solo_fin_de_turno_por_activacion`: dos activaciones, dos eventos — ni uno de más (el doble write del borrador).*

## Bloque 5 — Integración

Dos tests que salen del módulo aislado: la decisión de la IA alimentando la cadena de combate real, y el respeto a la línea de tiempo con varias unidades.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_ia_remata_a_un_heroe_herido_end_to_end` | Cadena completa `procesar_turno_ia → procesar_combate → limpiar_cola_iniciativa → gestionar_bajas`: la IA decide sola atacar a un héroe de 1 HP con defensa 10; daño `round(18 × 1.0) − 10 = 8` lo mata; el héroe despawnea, la IA gana +50 XP (last-hit) y le queda 1 PA con el turno abierto | La IA no calcula daño: emite el evento y el combate real (doc 011/012, plan 066) lo resuelve. Aquí se comprueban los números del doc 010 end to end, incluido el XP del golpe final. | [ai-la_ia_remata_a_un_heroe_herido_end_to_end.svg](bateria-tests/ai-la_ia_remata_a_un_heroe_herido_end_to_end.svg) |
| `la_ia_respeta_la_linea_de_tiempo_frente_a_varias_unidades` | Dos IAs enemigas en la cola (índice 0 activa): solo la activa avanza 2 pasos hacia el jugador; la segunda no se mueve, no gasta PA y no ataca | La IA solo decide la unidad activa de `ColaIniciativa`; el resto espera su turno. Sin esto, todas las IA actuarían a la vez y la línea de tiempo del doc 004 no existiría. | [ai-la_ia_respeta_la_linea_de_tiempo_frente_a_varias_unidades.svg](bateria-tests/ai-la_ia_respeta_la_linea_de_tiempo_frente_a_varias_unidades.svg) |

![La IA remata a un héroe herido (end to end)](bateria-tests/ai-la_ia_remata_a_un_heroe_herido_end_to_end.svg)

*`la_ia_remata_a_un_heroe_herido_end_to_end`: el `EventoAtaque` de la IA lo resuelve `procesar_combate`; 8 ≥ 1 HP y el héroe sale del mundo con +50 XP para la IA.*

![La IA respeta la línea de tiempo](bateria-tests/ai-la_ia_respeta_la_linea_de_tiempo_frente_a_varias_unidades.svg)

*`la_ia_respeta_la_linea_de_tiempo_frente_a_varias_unidades`: solo la A del índice 0 actúa; la segunda (semisombreada en la cola, viva en el tablero) espera su turno.*