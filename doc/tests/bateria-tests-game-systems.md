# Batería de tests de `game_systems.rs`

> **Estado: ✅ implementada — 39 tests** en `game_systems::tests` (de 170 totales del crate). Cubren la línea de tiempo por velocidad, el movimiento táctico con sus puertas (casilla existe → la activa tiene posición → alcance: `rango_ataque` para atacar, distancia 1 para caminar → hay PA) y sus **tres desenlaces** según quién ocupe el destino (enemigo en alcance → atacar; casilla vacía → mover; aliado → bloquear), el **rango de ataque** del CASO A (`rango_ataque`, doc 013, bloque 8), el **alcance efectivo modulado por el entorno** (Noche/Niebla recortan al arquero a 1 casilla, doc 014 §3, bloque 9), el consumo del mensaje `EventoOrdenMovimiento`, la economía de fin de ronda **dirigida por `EventoFinRondaGlobal`**, el avance del turno (Espacio → `EventoFinTurno` → `EventoFinRondaGlobal`) y la **limpieza de la cola tras una baja** (`limpiar_cola_iniciativa`, doc 011, plan 049). Números canónicos: [GDD 02 — Turnos](../gdd/02-turnos.md), [GDD 03 — Combate](../gdd/03-combate.md), [GDD 05 — Economía](../gdd/05-economia.md) y [GDD 06 — Entorno](../gdd/06-entorno.md).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería que documenta el **turnado y el movimiento del paso 007** ([`007-movimiento-unidades-con-raton.md`](../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md)): desde que nace una orden como mensaje (`detectar_clic_tablero`, batería de `render_system`) hasta que la unidad activa se gasta un punto de acción moviéndose una casilla. El **Bloque 5** documenta el avance del turno con Espacio (`detectar_input_fin_turno` / `gestionar_avance_turno`, plan 038), el **Bloque 6** la ocupación del destino con `PerfilCombate` y `EventoAtaque` (WIP del movimiento con combate contextual, plan 044), el **Bloque 7** la purga de la cola de iniciativa al morir una unidad (`limpiar_cola_iniciativa`, doc 011, plan 049) el **Bloque 8** el alcance de ataque del CASO A (`rango_ataque`, doc 013, plan 056): el rango abre el disparo a distancia sin abrir el caminar, y el **Bloque 9** el alcance efectivo modulado por el entorno (Noche/Niebla recortan al arquero a 1 casilla, doc 014 §3, plan 061).

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test game_systems::tests              # toda la batería
cargo test game_systems::tests::nombre      # un test concreto
cargo test game_systems::tests::arquero     # los 3 del bloque 8 (rango de ataque)
```

## El andamiaje: qué es y por qué existe

Los tests montan un `World` aislado con `MinimalPlugins` (regla del repo: **nunca `DefaultPlugins`** en tests — abriría ventana y audio) y ejercitan el **flujo real de un frame**: un emisor de prueba escribe el mensaje y el sistema lo consume, igual que en el juego donde el clic lo produce `detectar_clic_tablero`. Cuatro piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_base()` | `App::new() + MinimalPlugins` + los 4 recursos (`ColaIniciativa`, `TesoreriaJugador`, `TableroTactico`, `EntornoBatalla`) + `add_message` de los 5 mensajes (`EventoOrdenMovimiento`, `EventoFinTurno`, `EventoFinRondaGlobal`, `EventoAtaque`, `EventoUnidadEliminada`) | Sin `init_resource` los `Res`/`ResMut` fallan la validación; sin `add_message` el `MessageReader`/`MessageWriter` panicaría con «Message not initialized» — `EventoAtaque` es obligatorio desde que el movimiento lo escribe en el CASO A, `EventoUnidadEliminada` desde que el Bloque 7 lo consume y `EntornoBatalla` desde que el sistema táctico firma `Res` para el alcance efectivo (bloque 9, doc 014 §3); arranca en Día·Despejado, así que `calcular_rango_efectivo` devuelve el rango base y las cifras históricas no cambian. App **nueva por test**: cero filtraciones de estado. |
| `OrdenPendiente` + `emisor_orden` | Un recurso marcador con el destino; un sistema que emite **una** `EventoOrdenMovimiento` y se quita de en medio | El mismo patrón gatillo que el `gatillo_ataque` de la batería de combate: el mensaje nace **dentro del frame y con productor**, no inyectado desde el test. |
| `OrdenesPendientes` + `emisor_ordenes` | Variante que emite **varias** órdenes de golpe | Ejercita el bucle `for evento in eventos_movimiento.read()` del sistema (varios clics en un fotograma). |
| `con_casilla(app, casilla)` | Inserta la casilla en `TableroTactico.casillas` como `Llanura` | Da de alta el destino para que exista en el mapa; los tests de la rama 🚫 lo omiten a propósito. |
| `perfil(bando_jugador)` | Construye un `PerfilCombate` de test de **cuerpo a cuerpo** (`dano_base: 10`, `defensa_base: 5`, `rango_ataque: 1`, sin rasgos) con el bando indicado; delega en `perfil_con_rango` | La Query del movimiento exige `&PerfilCombate` en **todas** las unidades (lee el bando del ocupante y el alcance de la activa) y no deriva `Default`: sin él, las fichas caen fuera de la Query y nada se mueve. |
| `perfil_con_rango(bando, rango)` | Variante con `rango_ataque` a mano | La usan los 3 tests del **bloque 8** para levantar arqueros (rango 2) y probar la puerta de alcance del CASO A sin tocar los demás tests. |
| `fijar_entorno(app, momento, clima)` | Escribe momento y clima en `EntornoBatalla` antes de la orden | La usan los 6 tests del **bloque 9** para fijar Noche/Niebla/Lluvia sin montar el ciclo día/noche (`actualizar_entorno_ronda` sigue sin registrarse, deuda del plan 059). |
| `FinsDeTurnoPendientes` + `emisor_fin_turno` | Recurso marcador con cuántos fins de turno pedir; emite esa cantidad de `EventoFinTurno` y se quita de en medio | Mismo patrón gatillo: `veces = 2` ejercita el bucle `read()` de `gestionar_avance_turno` (dos pulsaciones en un frame). |
| `FinsDeTurnoDetectados` / `FinsDeRondaDetectados` + sus contadores | Dos espías: cuentan los `EventoFinTurno` y `EventoFinRondaGlobal` que llegan al correo | Pareja del `MuertesDetectadas` de la batería de combate: aserciones por estado, no por logs. |
| `AtaquesDetectados` + `contador_ataques` | Espía de `EventoAtaque`: cuenta los ataques del frame y guarda el **último par** `(atacante, defensor)` | El CASO A emite el mensaje con las entidades concretas; el espía permite asertar *quién ataca a quién*, no solo que hubo ataque. Se encadena **después** del sistema para leerlo en el mismo frame. |
| `cola_con_n_unidades(app, n)` + `app_avance()` | Spawnea n `Unidad` y fija `ColaIniciativa`; `app_avance` suma los dos espías inicializados | `gestionar_avance_turno` solo toca la cola (no consulta componentes), así que basta el marcador `Unidad`. |
| `app_movimiento()` | `app_base()` + el espía `AtaquesDetectados` inicializado | Lo usan los 14 tests de los bloques 6, 8 y 9 (mismo patrón que `app_avance()` para sus espías). |
| `MuertesPendientes` + `emisor_muerte` | Recurso marcador con las parejas `(víctima, asesino)`; emite esa cantidad de `EventoUnidadEliminada` y se quita de en medio | Mismo patrón gatillo para la purga de cola (Bloque 7): la muerte nace del frame, no se inyecta a medias. |
| `unidad_de_cola(app)` + `app_limpieza()` | Spawnea una unidad mínima (la limpieza solo necesita identidades en la cola); `app_limpieza` encadena `emisor_muerte → limpiar_cola_iniciativa → contador_fins_de_ronda` | El espía de fin de ronda ve en el **mismo frame** lo que emita la limpieza; inicializa `FinsDeRondaDetectados` (el de la pareja del Bloque 5). |
| `ButtonInput<KeyCode>` insertado a mano | El recurso de teclado se inserta y `press(KeyCode::Space)` simula la pulsación | En tests headless no hay teclado real; API `ButtonInput::press` verificada contra Bevy 0.20.1. |

El orden de sistemas se fija con `.chain()`: `(emisor_orden, sistema_movimiento_tactico)` — la orden debe existir antes de que el sistema la lea. En el juego real ese orden lo garantiza el schedule (`calcular_linea_de_tiempo` antes que `sistema_movimiento_tactico`, ver `main.rs`).

## Los 39 tests, por bloque

### Bloque 1 — Línea de tiempo (`calcular_linea_de_tiempo`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `linea_de_tiempo_ordena_por_velocidad_descendente` | Tres unidades (velocidad 3, 10 y 5, spawnadas en ese orden) quedan en la cola como `[10, 5, 3]` y `indice_actual = 0` | El turnado entero depende de este orden: si `sort_by` invirtiera la comparación, las lentas actuarían primero y cambiaría la estrategia del juego sin que nadie lo note en la ventana. | [juego-linea_de_tiempo_ordena_por_velocidad_descendente.svg](bateria-tests/juego-linea_de_tiempo_ordena_por_velocidad_descendente.svg) |

### Bloque 2 — Movimiento táctico (`sistema_movimiento_tactico`)

Escala común: unidad con 2 PA en un origen, destino = vecino en dirección 1 (Este), cola con una sola unidad y **todas las fichas con su `PerfilCombate`** (la Query del sistema lo exige y lee el bando). Cada test rompe **una** de las puertas del sistema (existe en el mapa → la activa tiene posición → camino: distancia 1 → PA ≥ 1) y afirma que el resto se mantiene intacto. Los desenlaces según quién ocupe el destino (enemigo/aliado) se documentan en el **Bloque 6**, y el alcance del ataque a distancia (`rango_ataque`) en el **Bloque 8**.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `movimiento_gasta_punto_y_mueve_al_este` | Camino feliz: la unidad acaba en el vecino Este y sus PA bajan de 2 a 1 | Es el contrato básico del 007; si `posicion.0 = evento.destino` o el `pa.actuales -= 1` se rompieran, el juego entero se congelaría o regalaría movimientos. | [juego-movimiento_gasta_punto_y_mueve_al_este.svg](bateria-tests/juego-movimiento_gasta_punto_y_mueve_al_este.svg) |
| `movimiento_sin_puntos_no_actua` | Con 0 PA y orden válida: la posición NO cambia y los PA siguen a 0 | La rama `else` del 🚫 «Sin Puntos de Acción»: sin este test, mover sin PA sería gratis y el turnado no significaría nada. | [juego-movimiento_sin_puntos_no_actua.svg](bateria-tests/juego-movimiento_sin_puntos_no_actua.svg) |
| `movimiento_con_cola_vacia_no_panica` | Cola de iniciativa vacía + orden válida: el sistema retorna sin panicar y la unidad no se mueve | `cola.orden_unidades[cola.indice_actual]` panicaría con índice fuera de rango si se quitara la guarda `is_empty()`; un panic en Update tumbaría el juego entero. | [juego-movimiento_con_cola_vacia_no_panica.svg](bateria-tests/juego-movimiento_con_cola_vacia_no_panica.svg) |
| `destino_fuera_del_tablero_no_mueve_ni_gasta_pa` | Destino **inexistente** en `TableroTactico` (sin `con_casilla`): rama 🚫, ni se mueve ni se gasta PA | Es la validación nueva del 007: clic en el vacío del mapa. Un `contains_key` de más o de menos movería unidades a fuera del tablero. | [juego-destino_fuera_del_tablero_no_mueve_ni_gasta_pa.svg](bateria-tests/juego-destino_fuera_del_tablero_no_mueve_ni_gasta_pa.svg) |
| `destino_no_adyacente_se_descarta` | Casilla **existente pero a distancia 2**: rama ⚠️, ni se mueve ni se gasta PA | Fija que el movimiento es paso a paso (`distancia != 1`), no «clic a donde quieras»: el pathfinding completo llega en el 020/021. | [juego-destino_no_adyacente_se_descarta.svg](bateria-tests/juego-destino_no_adyacente_se_descarta.svg) |
| `solo_se_mueve_la_unidad_activa_de_la_cola` | Dos unidades en el `Query`, `indice_actual = 1`: solo la segunda se mueve y gasta PA | Es la base del turnado: la orden pertenece a la unidad **señalada por la cola**, no a la primera del `Query`. Sin esto, cualquier clic movería a todas las unidades. | [juego-solo_se_mueve_la_unidad_activa_de_la_cola.svg](bateria-tests/juego-solo_se_mueve_la_unidad_activa_de_la_cola.svg) |

### Bloque 3 — El mensaje a través de los frames

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `dos_ordenes_en_el_mismo_frame_se_procesan_en_orden` | Dos clics emitidos en un mismo `update()` (via `emisor_ordenes`): la unidad encadena los dos saltos y gasta 2 de sus 3 PA | Fija el orden FIFO del bucle `for evento in read()`: si el cursor leyera al revés, la unidad llegaría a la casilla equivocada. | [juego-dos_ordenes_en_el_mismo_frame_se_procesan_en_orden.svg](bateria-tests/juego-dos_ordenes_en_el_mismo_frame_se_procesan_en_orden.svg) |
| `la_orden_no_se_repite_al_siguiente_frame` | Tras procesar la orden, un segundo `update()` sin eventos nuevos no vuelve a mover ni a gastar | El `MessageReader` avanza su cursor entre fotogramas: sin este contrato, cada orden se ejecutaría una vez **por frame** para siempre. Pareja del `el_cursor_del_reader_no_repite_el_dano` de la batería de combate. | [juego-la_orden_no_se_repite_al_siguiente_frame.svg](bateria-tests/juego-la_orden_no_se_repite_al_siguiente_frame.svg) |

### Bloque 4 — Economía de fin de ronda (`sistema_economia_ronda`)

El sistema ya **no se ejercita con una llamada directa**: consume `EventoFinRondaGlobal` con un
`MessageReader` y por cada evento cobra el mantenimiento (los héroes, `es_heroe`, están exentos),
suma los ingresos simulados de casas (+30 — «luego vendrán del tablero»; los números canónicos
viven en el [GDD 05](../gdd/05-economia.md)), recorta la tesorería a 0 en bancarrota y recarga
los PA. Los tests emiten el evento con `world.write_message` antes del `update()`.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `economia_fin_de_ronda_cobra_y_reseta_puntos` | Con 1 `EventoFinRondaGlobal`: soldado (mantenimiento 12) paga, héroe (20, `es_heroe`) no: tesorería `30 − 12 = 18`; y ambas unidades recuperan sus PA máximos | Fija el balance del GDD 05 con números legibles y el reset de PA que cierra cada ronda; un signo cambiado en `balance_neto` vaciaría o inflaría la tesorería en silencio. | [juego-economia_fin_de_ronda_cobra_y_reseta_puntos.svg](bateria-tests/juego-economia_fin_de_ronda_cobra_y_reseta_puntos.svg) |
| `la_economia_no_actua_sin_fin_de_ronda` | Sin evento: tesorería a 0 y PA intactos tras un `update()` | Contrato negativo del bucle `read()`: la economía no se cobra «por vivir»; si el sistema cobrara sin evento, la tesorería subiría sola cada frame. | [juego-la_economia_no_actua_sin_fin_de_ronda.svg](bateria-tests/juego-la_economia_no_actua_sin_fin_de_ronda.svg) |
| `la_bancarrota_recorta_las_deudas_a_cero` | Mantenimiento 50 > ingresos 30: el balance `−20` se recorta a 0 (con el ⚠️ de hambruna) | La guarda `dinero < 0` evita deudas negativas silenciosas; sin ella, la tesorería podría quedar en −20 y romper cálculos futuros. | [juego-la_bancarrota_recorta_las_deudas_a_cero.svg](bateria-tests/juego-la_bancarrota_recorta_las_deudas_a_cero.svg) |
| `varios_fin_de_ronda_en_un_frame_cobran_varias_rondas` | 2 eventos en el mismo `update()`: el balance se aplica dos veces (`2 × 18 = 36`) | Ejercita el bucle `for evento in read()` del sistema (simetría con `varios_fin_de_turno_en_un_frame`): dos cierres de ronda en un frame deben cobrarse ambos. | [juego-varios_fin_de_ronda_en_un_frame_cobran_varias_rondas.svg](bateria-tests/juego-varios_fin_de_ronda_en_un_frame_cobran_varias_rondas.svg) |

### Bloque 5 — Avance del turno (`detectar_input_fin_turno` / `gestionar_avance_turno`)

El jugador pulsa Espacio para terminar la activación de la unidad: el teclado se convierte en
un `EventoFinTurno` y `gestionar_avance_turno` avanza el puntero `indice_actual` de la cola.
Al pasarse del final, la cola reinicia en 0 y se emite `EventoFinRondaGlobal` — el disparador
real de la economía y el reset de PA (lo consume `sistema_economia_ronda`, Bloque 4). Escala
común: cola de 3 unidades (o 2 en los tests de ronda) y espías que cuentan los mensajes.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `espacio_emite_evento_fin_de_turno` | Espacio pulsado (`ButtonInput::press`): nace exactamente 1 `EventoFinTurno` | Es el gatillo del turnado manual: si el sistema escribiera dos veces (o ninguna), el jugador perdería o ganaría turnos sin saberlo. | [juego-espacio_emite_evento_fin_de_turno.svg](bateria-tests/juego-espacio_emite_evento_fin_de_turno.svg) |
| `otra_tecla_no_emite_fin_de_turno` | Pulsar `KeyA`: 0 eventos | Fija que **solo** el Espacio termina turnos: cualquier otra tecla del jugador no puede colar activaciones fantasma. | [juego-otra_tecla_no_emite_fin_de_turno.svg](bateria-tests/juego-otra_tecla_no_emite_fin_de_turno.svg) |
| `avance_turno_pasa_a_la_siguiente_unidad` | Cola de 3 en índice 0 + 1 mensaje: el puntero pasa a 1 y **no** hay evento de ronda | El camino feliz del turnado: si el índice no avanzara, la misma unidad actúa para siempre; si saltara la ronda, se cerraría antes de tiempo. | [juego-avance_turno_pasa_a_la_siguiente_unidad.svg](bateria-tests/juego-avance_turno_pasa_a_la_siguiente_unidad.svg) |
| `varios_fin_de_turno_en_un_frame_avanzan_varios_pasos` | 2 mensajes en el mismo `update()`, cola de 3: el puntero llega a 2 | Ejercita el bucle `for evento in eventos_fin_turno.read()`: varios fins de turno en un frame (doble pulsación) deben procesarse todos, en orden. | [juego-varios_fin_de_turno_en_un_frame_avanzan_varios_pasos.svg](bateria-tests/juego-varios_fin_de_turno_en_un_frame_avanzan_varios_pasos.svg) |
| `el_ultimo_turno_reinicia_la_cola_y_emite_fin_de_ronda` | Índice en la última unidad + 1 mensaje: el puntero vuelve a 0 y se emite 1 `EventoFinRondaGlobal` | Es el cierre de ronda: el disparador de la economía y el reset de PA (los consume `sistema_economia_ronda`, Bloque 4). Un `>=` cambiado por `>` reiniciaría la cola un turno tarde (o antes). | [juego-el_ultimo_turno_reinicia_la_cola_y_emite_fin_de_ronda.svg](bateria-tests/juego-el_ultimo_turno_reinicia_la_cola_y_emite_fin_de_ronda.svg) |
| `cola_vacia_no_panica_al_terminar_el_turno` | Cola vacía + 1 mensaje: sin panic, índice 0 y sin evento de ronda | La guarda `is_empty()` protege `orden_unidades[indice_actual]`: un panic en Update tumbaría el juego entero (pareja del test de movimiento homónimo). | [juego-cola_vacia_no_panica_al_terminar_el_turno.svg](bateria-tests/juego-cola_vacia_no_panica_al_terminar_el_turno.svg) |
| `el_cursor_del_reader_no_repite_el_avance` | Tras procesar el evento, un segundo `update()` sin mensajes no avanza el puntero | El `MessageReader` avanza su cursor entre frames: sin este contrato, cada fin de turno se repetiría **una vez por frame** para siempre (pareja del `la_orden_no_se_repite_al_siguiente_frame`). | [juego-el_cursor_del_reader_no_repite_el_avance.svg](bateria-tests/juego-el_cursor_del_reader_no_repite_el_avance.svg) |

### Bloque 6 — Ocupación del destino (CASO C aliado / CASO A enemigo)

El sistema lee el `PerfilCombate` de todas las unidades y, si el destino está ocupado, decide por
bando: **enemigo → ataque** (CASO A: no se mueve, gasta 1 PA y emite `EventoAtaque`, que resuelve
`procesar_combate` en la batería de combate), **aliado → bloquea** (CASO C: no se mueve y no gasta
PA). Dos tests de borde fijan además los límites del CASO A con rango 1: el alcance
(`distancia ≤ rango_ataque`) y la puerta de PA dentro de la rama. Escala común: activa con 2 PA en
un origen, ocupante en el vecino Este y el espía `AtaquesDetectados` contando los `EventoAtaque`
y guardando el último par atacante/defensor.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `destino_con_aliado_bloquea_sin_gastar_pa` | Un aliado ocupa el destino: la activa no se mueve, los PA siguen a 2 y hay **0** `EventoAtaque` | Fija el guard del CASO C que compara bandos: sin él, las fichas aliadas se pisarían o se empujarían y el choque entre aliados no avisaría de nada. | [juego-destino_con_aliado_bloquea_sin_gastar_pa.svg](bateria-tests/juego-destino_con_aliado_bloquea_sin_gastar_pa.svg) |
| `destino_con_enemigo_ataca_en_lugar_de_mover` | Un enemigo ocupa el destino: no se mueve, PA 2 → 1 y **exactamente 1** `EventoAtaque` con `atacante` = la activa y `defensor` = la enemiga | Contrato del CASO A: al enemigo no se le pisa, se le ataca; si las entidades del mensaje fueran otras, `procesar_combate` resolvería el ataque contra el objetivo equivocado. | [juego-destino_con_enemigo_ataca_en_lugar_de_mover.svg](bateria-tests/juego-destino_con_enemigo_ataca_en_lugar_de_mover.svg) |
| `cuerpo_a_cuerpo_no_alcanza_a_distancia_2` | Enemigo a distancia 2 con activa de rango 1 (ambas casillas existen en el mapa): sin ataque, sin PA gastado y sin mover | Fija la puerta `distancia ≤ rango_ataque` **dentro** del CASO A (doc 013): el rango 1 no alcanza; el arquero con rango 2 sí dispara a distancia 2 (bloque 8). | [juego-cuerpo_a_cuerpo_no_alcanza_a_distancia_2.svg](bateria-tests/juego-cuerpo_a_cuerpo_no_alcanza_a_distancia_2.svg) |
| `sin_pa_no_hay_ataque_contextual` | 0 PA y enemigo adyacente: sin ataque, PA a 0 y sin mover | La puerta de PA vive dentro del CASO A (tras la comprobación de alcance): una unidad agotada no puede atacar; el CASO B tiene la suya (`movimiento_sin_puntos_no_actua`). | [juego-sin_pa_no_hay_ataque_contextual.svg](bateria-tests/juego-sin_pa_no_hay_ataque_contextual.svg) |
| `unidad_activa_sin_posicion_descarta_la_orden` | La activa está en la cola pero **sin** `PosicionHex`: sin panic, nadie se mueve, no se gasta PA ni se emite ataque | La puerta `let Some(origen) = pos_activa_actual else { continue }`: una unidad borrada del mundo no puede tumbar el schedule de Update. Con el Bloque 7 la purga ya le quita la cola, y este test sigue fijando la guarda por si una entidad muerta llegara a quedar dentro. | [juego-unidad_activa_sin_posicion_descarta_la_orden.svg](bateria-tests/juego-unidad_activa_sin_posicion_descarta_la_orden.svg) |

### Bloque 7 — Limpieza de cola de iniciativa (`limpiar_cola_iniciativa`)

Cuando `procesar_combate` mata a una unidad emite `EventoUnidadEliminada`; `gestionar_bajas`
despawnea la ficha pero **no toca la cola** — ese hueco cerraba el doc 011 con
`limpiar_cola_iniciativa` (plan 049): retira a la víctima de `ColaIniciativa.orden_unidades` y
reajusta `indice_actual` en tres casos (víctima detrás de la activa → sin cambio; delante →
`índice − 1`; era la última/en su turno → índice 0 **y** `EventoFinRondaGlobal`). Dos bordes:
víctima ajena a la cola (no toca nada) y cola vaciada (índice 0, salida temprana **sin** cierre
de ronda). Escala común: colas de 1–3 unidades y el espía `FinsDeRondaDetectados` contando los
cierres de ronda. El emisor real end-to-end se prueba en la [batería de `main`](bateria-tests-main.md).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `retira_a_la_victima_del_medio_sin_tocar_el_indice` | Caso 1 del doc 011: la víctima iba detrás de la activa (índice 0, víctima en 1). La lista queda `[a, c]`, el índice sigue a 0 y no hay cierre de ronda | El caso más frecuente (matas a alguien que aún no ha actuado): si el índice se moviera aquí, la activa perdería su turno o se repetiría. | [juego-retira_a_la_victima_del_medio_sin_tocar_el_indice.svg](bateria-tests/juego-retira_a_la_victima_del_medio_sin_tocar_el_indice.svg) |
| `victima_antes_de_la_activa_recorrer_el_indice_un_lugar` | Caso 2: la víctima estaba delante (índice 2, víctima en 0). Índice 2 → 1 y `orden_unidades[indice]` sigue siendo la activa | Sin el `índice −= 1` el puntero señalaría a la unidad equivocada tras cada baja: la ficha activa cambiaría sola a mitad de ronda. | [juego-victima_antes_de_la_activa_recorrer_el_indice_un_lugar.svg](bateria-tests/juego-victima_antes_de_la_activa_recorrer_el_indice_un_lugar.svg) |
| `muere_la_ultima_en_su_turno_reinicia_y_emite_fin_de_ronda` | Caso 3: muere la última y era su turno (índice 2, lista de 3). Índice → 0 **y** 1 `EventoFinRondaGlobal` | La baja del que tiene el turno debe cerrar la ronda y recargar los PA de los supervivientes; sin el evento la economía y el reset se congelarían hasta el próximo Espacio. | [juego-muere_la_ultima_en_su_turno_reinicia_y_emite_fin_de_ronda.svg](bateria-tests/juego-muere_la_ultima_en_su_turno_reinicia_y_emite_fin_de_ronda.svg) |
| `victima_ajena_a_la_cola_no_toca_nada` | Borde: la víctima no está en la cola (doble `EventoUnidadEliminada`, o entidad ajena a la línea de tiempo): ni lista, ni índice, ni cierre de ronda | El `position` devuelve `None` y el bucle sigue: una baja fantasma no puede corromper una cola que ya se purgó. | [juego-victima_ajena_a_la_cola_no_toca_nada.svg](bateria-tests/juego-victima_ajena_a_la_cola_no_toca_nada.svg) |
| `si_la_cola_queda_vacia_el_indice_va_a_cero_sin_cerrar_ronda` | Borde (salida temprana del doc 011): muere la única unidad → cola vacía, índice 0 y **sin** `EventoFinRondaGlobal` | Nadie a quien recargar los PA: cerrar la ronda con la mesa vacía dispararía la economía en falso; el `return` temprano lo evita. | [juego-si_la_cola_queda_vacia_el_indice_va_a_cero_sin_cerrar_ronda.svg](bateria-tests/juego-si_la_cola_queda_vacia_el_indice_va_a_cero_sin_cerrar_ronda.svg) |

### Bloque 8 — Rango de ataque (`rango_ataque`, doc 013)

El CASO A del movimiento no solo golpea al vecino: el alcance lo marca el `rango_ataque` del
perfil de la activa (1 = cuerpo a cuerpo, 2+ = distancia, [GDD 03](../gdd/03-combate.md)). Los
tres tests levantan un **arquero** (`perfil_con_rango(bando, 2)`) y fijan las fronteras de la
puerta `distancia ≤ rango_ataque`: dispara a la distancia máxima del rango, no dispara más allá y
también dispara pegado. El movimiento sigue siendo paso a paso (CASO B): **el rango abre el
ataque, no el caminar**. Escala común: activa con 2 PA, enemiga a distancia 1-3 (cadena de la
dirección 0) o adyacente (dirección 1) y el espía `AtaquesDetectados`.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `arquero_dispara_a_distancia_dos` | Arquero (rango 2) y enemiga a distancia 2: PA 2 → 1, la activa **no se mueve** y nace 1 `EventoAtaque` con `(activa, enemiga)` | Es el contrato nuevo del 013: si la cota se invertiera o faltara el gasto de PA, el arquero no podría picar a distancia o lo haría gratis | [juego-arquero_dispara_a_distancia_dos.svg](bateria-tests/juego-arquero_dispara_a_distancia_dos.svg) |
| `arquero_no_dispara_fuera_de_rango` | Enemiga a distancia 3 (rango 2): 0 ataques, PA intactos y sin mover | Fija la cota superior `≤`: con un `<` o un `>=` de más, el arquero picaría a cualquier distancia y el tablero entero sería alcance infinito | [juego-arquero_no_dispara_fuera_de_rango.svg](bateria-tests/juego-arquero_no_dispara_fuera_de_rango.svg) |
| `arquero_ataca_tambien_a_distancia_uno` | Enemiga **adyacente** (distancia 1): sí dispara — 1 PA y 1 `EventoAtaque` | Fija que el rango cubre 1..=N (no solo el borde): el arquero no es un melee ciego; el contraataque a distancia 1 lo fija `procesar_combate` (doc 012) | [juego-arquero_ataca_tambien_a_distancia_uno.svg](bateria-tests/juego-arquero_ataca_tambien_a_distancia_uno.svg) |

### Bloque 9 — Alcance efectivo en el turno (doc 014 §3, GDD 06)

El CASO A ya no compara contra el `rango_ataque` crudo del perfil: la puerta es
`entorno.calcular_rango_efectivo(rango_activo)`. **Noche o Niebla** recortan al arquero
(rango 2) a **1 casilla**; el melee (rango base 1) se devuelve intacto por la guarda
`rango_base <= 1`; la **lluvia no toca el alcance** (sí el daño: bloque 6 de la batería de
combate). El **CASO B no lee entorno**: el caminar sigue siendo paso a paso. Escala común:
activa con 2 PA, enemiga a distancia 1-2 (cadena de la dirección 0 o dirección 1), el espía
`AtaquesDetectados` y el entorno fijado con `fijar_entorno`. Ataque «sí» = espía a 1 con
`ultimo == (activa, enemiga)` y 1 PA gastado; descarte = espía a 0, PA intactos y posición
original.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_noche_recorta_el_alcance_del_arquero_a_un_hexagono` | Noche + enemiga a distancia 2: 0 ataques, PA intactos y sin mover | La mitad negativa del doc 014 §3 en el turno: si el recorte no se aplicara, los arqueros seguirían disparando a plena noche como si no cayeran los ojos | [juego-la_noche_recorta_el_alcance_del_arquero_a_un_hexagono.svg](bateria-tests/juego-la_noche_recorta_el_alcance_del_arquero_a_un_hexagono.svg) |
| `la_niebla_recorta_el_alcance_del_arquero_igual_que_la_noche` | Día + Niebla + distancia 2: la misma orden se descarta | La niebla aplica el mismo recorte que la noche; sin este test podría quedarse fuera de la condición del sistema y el clima dejaría de morder el alcance | [juego-la_niebla_recorta_el_alcance_del_arquero_igual_que_la_noche.svg](bateria-tests/juego-la_niebla_recorta_el_alcance_del_arquero_igual_que_la_noche.svg) |
| `de_noche_el_arquero_ataca_a_distancia_uno` | Noche + enemiga **adyacente**: sí dispara (PA 1 y 1 `EventoAtaque` con `(activa, enemiga)`) | Control positivo del recorte: el rango efectivo 1 no silencia al arquero; un `continue` de más en la rama climática lo dejaría mudo y nadie lo notaría | [juego-de_noche_el_arquero_ataca_a_distancia_uno.svg](bateria-tests/juego-de_noche_el_arquero_ataca_a_distancia_uno.svg) |
| `el_cuerpo_a_cuerpo_ignora_la_noche_y_la_niebla` | Noche + Niebla + melee adyacente: sí ataca (PA 1 y 1 `EventoAtaque`) | La guarda `rango_base <= 1` de `calcular_rango_efectivo` también vale en el sistema: el cuerpo a cuerpo no depende del clima (GDD 06) | [juego-el_cuerpo_a_cuerpo_ignora_la_noche_y_la_niebla.svg](bateria-tests/juego-el_cuerpo_a_cuerpo_ignora_la_noche_y_la_niebla.svg) |
| `la_lluvia_no_recorta_el_alcance_del_arquero` | Día + Lluvia + distancia 2: dispara entero (PA 1 y 1 `EventoAtaque`) | Separa los dos modificadores del clima en el turno: la lluvia resta daño (bloque 6 de combate), **no** visión; si alguien uniera las ramas, este test salta | [juego-la_lluvia_no_recorta_el_alcance_del_arquero.svg](bateria-tests/juego-la_lluvia_no_recorta_el_alcance_del_arquero.svg) |
| `la_noche_no_toca_el_caminar` | Noche + casilla **vacía** adyacente: se mueve (PA 1, 0 ataques) | Fija que el alcance efectivo solo abre/cierra el CASO A; sin esto, un refactor que metiera el rango efectivo en el movimiento congelaría el tablero nocturno sin que salta nada | [juego-la_noche_no_toca_el_caminar.svg](bateria-tests/juego-la_noche_no_toca_el_caminar.svg) |

![linea_de_tiempo_ordena_por_velocidad_descendente](bateria-tests/juego-linea_de_tiempo_ordena_por_velocidad_descendente.svg)

*`linea_de_tiempo_ordena_por_velocidad_descendente`: Tres unidades (velocidad 3, 10 y 5, spawnadas en ese orden) quedan en la cola como `[10, 5, 3]` y `indice_actual = 0`.*

![movimiento_gasta_punto_y_mueve_al_este](bateria-tests/juego-movimiento_gasta_punto_y_mueve_al_este.svg)

*`movimiento_gasta_punto_y_mueve_al_este`: Camino feliz: la unidad acaba en el vecino Este y sus PA bajan de 2 a 1.*

![movimiento_sin_puntos_no_actua](bateria-tests/juego-movimiento_sin_puntos_no_actua.svg)

*`movimiento_sin_puntos_no_actua`: Con 0 PA y orden válida: la posición NO cambia y los PA siguen a 0.*

![movimiento_con_cola_vacia_no_panica](bateria-tests/juego-movimiento_con_cola_vacia_no_panica.svg)

*`movimiento_con_cola_vacia_no_panica`: Cola de iniciativa vacía + orden válida: el sistema retorna sin panicar y la unidad no se mueve.*

![destino_fuera_del_tablero_no_mueve_ni_gasta_pa](bateria-tests/juego-destino_fuera_del_tablero_no_mueve_ni_gasta_pa.svg)

*`destino_fuera_del_tablero_no_mueve_ni_gasta_pa`: Destino **inexistente** en `TableroTactico` (sin `con_casilla`): rama 🚫, ni se mueve ni se gasta PA.*

![destino_no_adyacente_se_descarta](bateria-tests/juego-destino_no_adyacente_se_descarta.svg)

*`destino_no_adyacente_se_descarta`: Casilla **existente pero a distancia 2**: rama ⚠️, ni se mueve ni se gasta PA.*

![solo_se_mueve_la_unidad_activa_de_la_cola](bateria-tests/juego-solo_se_mueve_la_unidad_activa_de_la_cola.svg)

*`solo_se_mueve_la_unidad_activa_de_la_cola`: Dos unidades en el `Query`, `indice_actual = 1`: solo la segunda se mueve y gasta PA.*

![dos_ordenes_en_el_mismo_frame_se_procesan_en_orden](bateria-tests/juego-dos_ordenes_en_el_mismo_frame_se_procesan_en_orden.svg)

*`dos_ordenes_en_el_mismo_frame_se_procesan_en_orden`: Dos clics emitidos en un mismo `update()` (via `emisor_ordenes`): la unidad encadena los dos saltos y gasta 2 de sus 3 PA.*

![la_orden_no_se_repite_al_siguiente_frame](bateria-tests/juego-la_orden_no_se_repite_al_siguiente_frame.svg)

*`la_orden_no_se_repite_al_siguiente_frame`: Tras procesar la orden, un segundo `update()` sin eventos nuevos no vuelve a mover ni a gastar.*

![economia_fin_de_ronda_cobra_y_reseta_puntos](bateria-tests/juego-economia_fin_de_ronda_cobra_y_reseta_puntos.svg)

*`economia_fin_de_ronda_cobra_y_reseta_puntos`: Con 1 `EventoFinRondaGlobal`: soldado (mantenimiento 12) paga, héroe (20, `es_heroe`) no: tesorería `30 − 12 = 18`; y ambas unidades recuperan sus PA máximos.*

![la_economia_no_actua_sin_fin_de_ronda](bateria-tests/juego-la_economia_no_actua_sin_fin_de_ronda.svg)

*`la_economia_no_actua_sin_fin_de_ronda`: Sin evento: tesorería a 0 y PA intactos tras un `update()` — el bucle `read()` no corre en vacío.*

![la_bancarrota_recorta_las_deudas_a_cero](bateria-tests/juego-la_bancarrota_recorta_las_deudas_a_cero.svg)

*`la_bancarrota_recorta_las_deudas_a_cero`: Mantenimiento 50 > ingresos 30: el balance `−20` se recorta a 0 (con el ⚠️ de hambruna).*

![varios_fin_de_ronda_en_un_frame_cobran_varias_rondas](bateria-tests/juego-varios_fin_de_ronda_en_un_frame_cobran_varias_rondas.svg)

*`varios_fin_de_ronda_en_un_frame_cobran_varias_rondas`: 2 eventos en el mismo `update()`: el balance se aplica dos veces (`2 × 18 = 36`).*

![espacio_emite_evento_fin_de_turno](bateria-tests/juego-espacio_emite_evento_fin_de_turno.svg)

*`espacio_emite_evento_fin_de_turno`: Espacio pulsado (`ButtonInput::press`): nace exactamente 1 `EventoFinTurno`.*

![otra_tecla_no_emite_fin_de_turno](bateria-tests/juego-otra_tecla_no_emite_fin_de_turno.svg)

*`otra_tecla_no_emite_fin_de_turno`: Pulsar `KeyA`: 0 eventos — solo el Espacio termina turnos.*

![avance_turno_pasa_a_la_siguiente_unidad](bateria-tests/juego-avance_turno_pasa_a_la_siguiente_unidad.svg)

*`avance_turno_pasa_a_la_siguiente_unidad`: Cola de 3 en índice 0 + 1 mensaje: el puntero pasa a 1 y no hay evento de ronda.*

![varios_fin_de_turno_en_un_frame_avanzan_varios_pasos](bateria-tests/juego-varios_fin_de_turno_en_un_frame_avanzan_varios_pasos.svg)

*`varios_fin_de_turno_en_un_frame_avanzan_varios_pasos`: 2 mensajes en el mismo `update()`, cola de 3: el puntero llega a 2.*

![el_ultimo_turno_reinicia_la_cola_y_emite_fin_de_ronda](bateria-tests/juego-el_ultimo_turno_reinicia_la_cola_y_emite_fin_de_ronda.svg)

*`el_ultimo_turno_reinicia_la_cola_y_emite_fin_de_ronda`: Índice en la última unidad + 1 mensaje: el puntero vuelve a 0 y se emite 1 `EventoFinRondaGlobal`.*

![cola_vacia_no_panica_al_terminar_el_turno](bateria-tests/juego-cola_vacia_no_panica_al_terminar_el_turno.svg)

*`cola_vacia_no_panica_al_terminar_el_turno`: Cola vacía + 1 mensaje: sin panic, índice 0 y sin evento de ronda.*

![el_cursor_del_reader_no_repite_el_avance](bateria-tests/juego-el_cursor_del_reader_no_repite_el_avance.svg)

*`el_cursor_del_reader_no_repite_el_avance`: Tras procesar el evento, un segundo `update()` sin mensajes no avanza el puntero.*

![destino_con_aliado_bloquea_sin_gastar_pa](bateria-tests/juego-destino_con_aliado_bloquea_sin_gastar_pa.svg)

*`destino_con_aliado_bloquea_sin_gastar_pa`: Un aliado ocupa el destino: la activa no se mueve, los PA siguen a 2 y hay 0 `EventoAtaque`.*

![destino_con_enemigo_ataca_en_lugar_de_mover](bateria-tests/juego-destino_con_enemigo_ataca_en_lugar_de_mover.svg)

*`destino_con_enemigo_ataca_en_lugar_de_mover`: Un enemigo ocupa el destino: no se mueve, PA 2 → 1 y exactamente 1 `EventoAtaque` con atacante = la activa y defensora = la enemiga.*

![cuerpo_a_cuerpo_no_alcanza_a_distancia_2](bateria-tests/juego-cuerpo_a_cuerpo_no_alcanza_a_distancia_2.svg)

*`cuerpo_a_cuerpo_no_alcanza_a_distancia_2`: Enemigo a distancia 2 con activa de rango 1: sin ataque, sin PA gastado y sin mover — el rango 1 no alcanza.*

![sin_pa_no_hay_ataque_contextual](bateria-tests/juego-sin_pa_no_hay_ataque_contextual.svg)

*`sin_pa_no_hay_ataque_contextual`: 0 PA y enemigo adyacente: sin ataque, PA a 0 y sin mover.*

![unidad_activa_sin_posicion_descarta_la_orden](bateria-tests/juego-unidad_activa_sin_posicion_descarta_la_orden.svg)

*`unidad_activa_sin_posicion_descarta_la_orden`: La activa está en la cola pero sin `PosicionHex`: la orden se descarta sin panic y nadie se entera.*

![retira_a_la_victima_del_medio_sin_tocar_el_indice](bateria-tests/juego-retira_a_la_victima_del_medio_sin_tocar_el_indice.svg)

*`retira_a_la_victima_del_medio_sin_tocar_el_indice`: Caso 1 del doc 011 — la víctima iba detrás de la activa: la lista se encoge a `[a, c]` y el índice no cambia.*

![victima_antes_de_la_activa_recorrer_el_indice_un_lugar](bateria-tests/juego-victima_antes_de_la_activa_recorrer_el_indice_un_lugar.svg)

*`victima_antes_de_la_activa_recorrer_el_indice_un_lugar`: Caso 2 — la víctima iba delante (índice 2, víctima en 0): el índice baja a 1 y la activa conserva el turno.*

![muere_la_ultima_en_su_turno_reinicia_y_emite_fin_de_ronda](bateria-tests/juego-muere_la_ultima_en_su_turno_reinicia_y_emite_fin_de_ronda.svg)

*`muere_la_ultima_en_su_turno_reinicia_y_emite_fin_de_ronda`: Caso 3 — muere la última en su turno: el índice vuelve a 0 y se emite 1 `EventoFinRondaGlobal`.*

![victima_ajena_a_la_cola_no_toca_nada](bateria-tests/juego-victima_ajena_a_la_cola_no_toca_nada.svg)

*`victima_ajena_a_la_cola_no_toca_nada`: La víctima no está en la cola: `position` devuelve `None` y la cola queda intacta.*

![si_la_cola_queda_vacia_el_indice_va_a_cero_sin_cerrar_ronda](bateria-tests/juego-si_la_cola_queda_vacia_el_indice_va_a_cero_sin_cerrar_ronda.svg)

*`si_la_cola_queda_vacia_el_indice_va_a_cero_sin_cerrar_ronda`: Muere la única unidad: cola vacía, índice 0 y salida temprana sin cierre de ronda.*

![arquero_dispara_a_distancia_dos](bateria-tests/juego-arquero_dispara_a_distancia_dos.svg)

*`arquero_dispara_a_distancia_dos`: Un arquero (rango 2) dispara a un enemigo a distancia 2: PA 2 → 1 y 1 `EventoAtaque` sin moverse — el rango abre el ataque, no el caminar.*

![arquero_no_dispara_fuera_de_rango](bateria-tests/juego-arquero_no_dispara_fuera_de_rango.svg)

*`arquero_no_dispara_fuera_de_rango`: Enemiga a distancia 3 con rango 2: sin ataque, PA intactos y sin mover — la cota `distancia ≤ rango_ataque` corta la orden.*

![arquero_ataca_tambien_a_distancia_uno](bateria-tests/juego-arquero_ataca_tambien_a_distancia_uno.svg)

*`arquero_ataca_tambien_a_distancia_uno`: Enemiga adyacente: el arquero también dispara — el rango cubre 1..=N, no solo el borde.*

![la_noche_recorta_el_alcance_del_arquero_a_un_hexagono](bateria-tests/juego-la_noche_recorta_el_alcance_del_arquero_a_un_hexagono.svg)

*`la_noche_recorta_el_alcance_del_arquero_a_un_hexagono`: De noche el arquero (rango 2) no puede picar a distancia 2: 0 ataques, PA intactos y sin mover — el anillo verde marca el alcance efectivo 1 y el gris, el rango base que se pierde.*

![la_niebla_recorta_el_alcance_del_arquero_igual_que_la_noche](bateria-tests/juego-la_niebla_recorta_el_alcance_del_arquero_igual_que_la_noche.svg)

*`la_niebla_recorta_el_alcance_del_arquero_igual_que_la_noche`: De día con niebla la orden cae igual: el mismo recorte a 1 casilla que la noche.*

![de_noche_el_arquero_ataca_a_distancia_uno](bateria-tests/juego-de_noche_el_arquero_ataca_a_distancia_uno.svg)

*`de_noche_el_arquero_ataca_a_distancia_uno`: De noche el arquero sí dispara al vecino (distancia 1): el recorte no lo silencia, solo le quita el largo alcance.*

![el_cuerpo_a_cuerpo_ignora_la_noche_y_la_niebla](bateria-tests/juego-el_cuerpo_a_cuerpo_ignora_la_noche_y_la_niebla.svg)

*`el_cuerpo_a_cuerpo_ignora_la_noche_y_la_niebla`: Noche + niebla y aun así el melee golpea al vecino: la guarda `rango_base <= 1` devuelve su alcance intacto.*

![la_lluvia_no_recorta_el_alcance_del_arquero](bateria-tests/juego-la_lluvia_no_recorta_el_alcance_del_arquero.svg)

*`la_lluvia_no_recorta_el_alcance_del_arquero`: Con lluvia el arquero dispara a distancia 2 entero: la lluvia toca el daño (×0.80), no la visión.*

![la_noche_no_toca_el_caminar](bateria-tests/juego-la_noche_no_toca_el_caminar.svg)

*`la_noche_no_toca_el_caminar`: De noche la unidad se mueve a la casilla vacía adyacente con normalidad: el alcance efectivo no abre ni cierra el CASO B.*


## Decisiones de andamiaje

- **El gatillo reproduce el frame real**: la orden nace de un `MessageWriter` dentro del `update()`, no de un `write_message` inyectado desde el test — mismo razonamiento que documenta la [batería de combate](bateria-tests-combat-system.md) (§2).
- **`con_casilla` como palanca de la validación**: los tests de movimiento solo dan de alta las casillas que necesitan; así la rama 🚫 (`destino_fuera_del_tablero`) se prueba por **ausencia** sin montar un tablero 3×3 entero.
- **Un sistema por test**: cada test registra solo el sistema que ejerce (`calcular_linea_de_tiempo`, `sistema_movimiento_tactico` o `sistema_economia_ronda`) más su emisor; no se monta la cadena completa del juego.
- **Aserciones por estado, no por logs**: los sistemas trazan con `tracing::info!`/`warn!` (🚫 ⚠️ 🏃), pero los tests comprueban `PosicionHex` y `PuntosAccion`; los logs se reservan para los ejemplos prácticos de los pasos.
- **Números redondos**: PA 2/3, mantenimiento 12/20, ingresos 30 — todas las aserciones salen de memoria.
- **El teclado se simula, no se esquiva**: los tests de `detectar_input_fin_turno` insertan `ButtonInput<KeyCode>` a mano y llaman a `press(KeyCode::Space)` — la pulsación nace **antes** del `update()` y el sistema la consume con `Res<ButtonInput>` (API verificada contra Bevy 0.20.1 con bevy-manual).
- **Dos espías para dos mensajes**: `FinsDeTurnoDetectados` y `FinsDeRondaDetectados` cuentan por separado lo que viaja por el correo; el contrato «el reader no repite» se comprueba con dos `update()` seguidos y una aserción del estado (`indice_actual`), nunca por logs. El espía de ronda lo reutiliza el Bloque 7 para comprobar el cierre que emite la purga de cola.
- **El Bloque 7 no spawnea combatientes**: `limpiar_cola_iniciativa` solo compara `Entity` contra la cola, así que `unidad_de_cola` crea fichas mínimas (marcador + `Estadisticas`); la muerte *de verdad* (daño → `EventoUnidadEliminada`) se ejercita end-to-end en la batería de `main` (`el_enemigo_de_la_escena_muere_en_dos_golpes`).

## Qué NO cubre todavía

- **`EventoFinRondaGlobal` ya tiene consumidor** (`sistema_economia_ronda`, Bloque 4): lo que
  sigue sin cubrirse son los **ingresos reales de casas** — ahora son un `+30` simulado («luego
  vendrán del tablero»); conectar `TableroTactico` con la economía es diseño pendiente.
- **IA enemiga** (023), **pathfinding** (020/021) y **animación de desplazamiento** (042): no existen en el código.
- **La purga de cola ya existe** (Bloque 7, doc 011 — `limpiar_cola_iniciativa`): lo que
  **todavía no cubre** es que la cola admita unidades **nuevas** tras el `Startup` —
  `calcular_linea_de_tiempo` solo corre al arrancar, así que un refuerzo spawnado a mitad de
  partida no entra en la línea de tiempo (deuda apuntada en [`doc/arquitectura/readme.md`](../arquitectura/readme.md)).
- **Ocupación de casillas**: ~~deuda de diseño~~ **cubierta en el Bloque 6** (destino ocupado por
  un enemigo dispara `EventoAtaque` y el de un aliado bloquea). Matiz: la ocupación se **deduce**
  de las `PosicionHex` de las unidades (no hay un registro por casilla) y la resolución del ataque
  la hace `procesar_combate` ([batería de combate](bateria-tests-combat-system.md)).
- **El alcance rige el ataque, no el movimiento** (Bloques 8 y 9, docs 013 y 014 §3): el
  caminar sigue siendo paso a paso (`distancia == 1`) y **no lee entorno**; el ataque sí,
  con el alcance efectivo de `EntornoBatalla` (Noche/Niebla recortan al arquero a 1,
  Bloque 9). Los anillos rojos por rango **ya existen** — los pinta `render_system`
  (bloque 3 de su batería, con `obtener_casillas_en_rango`) — pero pintan el `rango_ataque`
  **crudo**: sincronizar el anillo visual con el alcance efectivo nocturno es la mitad
  visual pendiente del doc 014 §3. `procesar_combate` tampoco distingue la distancia del
  daño (el contraataque solo existe a distancia 1, doc 012).
- **`EstadoGuardia`**: el componente existe pero ningún sistema lo lee ni lo escribe todavía (deuda apuntada en [`doc/arquitectura/readme.md`](../arquitectura/readme.md)).
- **La mitad ventana → mundo del clic**: `detectar_clic_tablero` (cámara, `viewport_to_world_2d`, emisión del mensaje) se testea en la [batería de `render_system`](bateria-tests-render-system.md) (bloque 3); aquí el emisor es el gatillo de prueba.

## Relación con el resto del proyecto

- Paso implementado: [007 — Movimiento de unidades con ratón](../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md) (validación triple de movimiento) y [003 — Arquitectura ECS](../Parte1-Esqueleto/003-Arquitectura-ecs.md) (cola de iniciativa y recursos globales).
- Geometría que usan las validaciones (`distancia_a`, `obtener_vecino`): [batería de `hex_grid`](bateria-tests-hex-grid.md).
- Patrón de mensaje con espía y `.chain()`: [batería de combate](bateria-tests-combat-system.md); emisor de clic headless: [batería de `render_system`](bateria-tests-render-system.md).
- Ataque del CASO A (bloques 6 y 8): lo emite `sistema_movimiento_tactico` y lo consume
  `procesar_combate` (daño, rasgos y XP) — [batería de combate](bateria-tests-combat-system.md).
- Alcance del ataque (`rango_ataque`, doc 013, bloque 8): el campo y sus valores del roster los
  fija [013 — Sistema de combate a distancia](../Parte1-Esqueleto/013-Sistema-combate-distancia.md);
  los anillos rojos lo pintan `render_system` con `obtener_casillas_en_rango` (bloque 3 de la
  [batería de `hex_grid`](bateria-tests-hex-grid.md)).
- Alcance efectivo por entorno (doc 014 §3, Bloque 9, plan 061): lo produce
  `calcular_rango_efectivo` ([batería de `environment_system`](bateria-tests-environment-system.md),
  bloque 2) y lo consume el CASO A de `sistema_movimiento_tactico`; contrato de diseño:
  [GDD 06 — Entorno](../gdd/06-entorno.md).
- Purga de cola tras la baja (Bloque 7): la consume el `EventoUnidadEliminada` que emite
  `procesar_combate` y que también dispara el despawn de `gestionar_bajas` — regresión
  end-to-end en la [batería de `main`](bateria-tests-main.md).
- Diseño de turnos y economía: [GDD 02 — Turnos](../gdd/02-turnos.md), [GDD 05 — Economía](../gdd/05-economia.md).
