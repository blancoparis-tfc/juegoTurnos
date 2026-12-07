# Batería de tests de `game_systems.rs`

> **Estado: ✅ implementada — 10 tests** en `game_systems::tests` (de 85 totales del crate). Cubren la línea de tiempo por velocidad, el movimiento táctico con sus tres validaciones (casilla existe, es vecina, hay PA), el consumo del mensaje `EventoOrdenMovimiento` y la economía de fin de ronda. Números canónicos: [GDD 02 — Turnos](../gdd/02-turnos.md) y [GDD 05 — Economía](../gdd/05-economia.md).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería que documenta el **turnado y el movimiento del paso 007** ([`007-movimiento-unidades-con-raton.md`](../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md)): desde que nace una orden como mensaje (`detectar_clic_tablero`, batería de `render_system`) hasta que la unidad activa se gasta un punto de acción moviéndose una casilla.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test game_systems::tests              # toda la batería
cargo test game_systems::tests::nombre      # un test concreto
```

## El andamiaje: qué es y por qué existe

Los tests montan un `World` aislado con `MinimalPlugins` (regla del repo: **nunca `DefaultPlugins`** en tests — abriría ventana y audio) y ejercitan el **flujo real de un frame**: un emisor de prueba escribe el mensaje y el sistema lo consume, igual que en el juego donde el clic lo produce `detectar_clic_tablero`. Cuatro piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_base()` | `App::new() + MinimalPlugins` + los 3 recursos (`ColaIniciativa`, `TesoreriaJugador`, `TableroTactico`) + `add_message::<EventoOrdenMovimiento>()` | Sin `init_resource` los `Res`/`ResMut` fallan la validación; sin `add_message` el `MessageReader` panicaría con «Message not initialized». App **nueva por test**: cero filtraciones de estado. |
| `OrdenPendiente` + `emisor_orden` | Un recurso marcador con el destino; un sistema que emite **una** `EventoOrdenMovimiento` y se quita de en medio | El mismo patrón gatillo que el `gatillo_ataque` de la batería de combate: el mensaje nace **dentro del frame y con productor**, no inyectado desde el test. |
| `OrdenesPendientes` + `emisor_ordenes` | Variante que emite **varias** órdenes de golpe | Ejercita el bucle `for evento in eventos_movimiento.read()` del sistema (varios clics en un fotograma). |
| `con_casilla(app, casilla)` | Inserta la casilla en `TableroTactico.casillas` como `Llanura` | Da de alta el destino para que exista en el mapa; los tests de la rama 🚫 lo omiten a propósito. |

El orden de sistemas se fija con `.chain()`: `(emisor_orden, sistema_movimiento_tactico)` — la orden debe existir antes de que el sistema la lea. En el juego real ese orden lo garantiza el schedule (`calcular_linea_de_tiempo` antes que `sistema_movimiento_tactico`, ver `main.rs`).

## Los 10 tests, por bloque

### Bloque 1 — Línea de tiempo (`calcular_linea_de_tiempo`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `linea_de_tiempo_ordena_por_velocidad_descendente` | Tres unidades (velocidad 3, 10 y 5, spawnadas en ese orden) quedan en la cola como `[10, 5, 3]` y `indice_actual = 0` | El turnado entero depende de este orden: si `sort_by` invirtiera la comparación, las lentas actuarían primero y cambiaría la estrategia del juego sin que nadie lo note en la ventana. | ![juego-linea_de_tiempo_ordena_por_velocidad_descendente.svg](bateria-tests/juego-linea_de_tiempo_ordena_por_velocidad_descendente.svg) |

### Bloque 2 — Movimiento táctico (`sistema_movimiento_tactico`)

Escala común: unidad con 2 PA en un origen, destino = vecino en dirección 1 (Este), cola con una sola unidad. Cada test rompe **una** de las tres reglas del sistema (existe en el mapa → distancia 1 → PA ≥ 1) y afirma que el resto se mantiene intacto.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `movimiento_gasta_punto_y_mueve_al_este` | Camino feliz: la unidad acaba en el vecino Este y sus PA bajan de 2 a 1 | Es el contrato básico del 007; si `posicion.0 = evento.destino` o el `pa.actuales -= 1` se rompieran, el juego entero se congelaría o regalaría movimientos. | ![juego-movimiento_gasta_punto_y_mueve_al_este.svg](bateria-tests/juego-movimiento_gasta_punto_y_mueve_al_este.svg) |
| `movimiento_sin_puntos_no_actua` | Con 0 PA y orden válida: la posición NO cambia y los PA siguen a 0 | La rama `else` del 🚫 «Sin Puntos de Acción»: sin este test, mover sin PA sería gratis y el turnado no significaría nada. | ![juego-movimiento_sin_puntos_no_actua.svg](bateria-tests/juego-movimiento_sin_puntos_no_actua.svg) |
| `movimiento_con_cola_vacia_no_panica` | Cola de iniciativa vacía + orden válida: el sistema retorna sin panicar y la unidad no se mueve | `cola.orden_unidades[cola.indice_actual]` panicaría con índice fuera de rango si se quitara la guarda `is_empty()`; un panic en Update tumbaría el juego entero. | ![juego-movimiento_con_cola_vacia_no_panica.svg](bateria-tests/juego-movimiento_con_cola_vacia_no_panica.svg) |
| `destino_fuera_del_tablero_no_mueve_ni_gasta_pa` | Destino **inexistente** en `TableroTactico` (sin `con_casilla`): rama 🚫, ni se mueve ni se gasta PA | Es la validación nueva del 007: clic en el vacío del mapa. Un `contains_key` de más o de menos movería unidades a fuera del tablero. | ![juego-destino_fuera_del_tablero_no_mueve_ni_gasta_pa.svg](bateria-tests/juego-destino_fuera_del_tablero_no_mueve_ni_gasta_pa.svg) |
| `destino_no_adyacente_se_descarta` | Casilla **existente pero a distancia 2**: rama ⚠️, ni se mueve ni se gasta PA | Fija que el movimiento es paso a paso (`distancia != 1`), no «clic a donde quieras»: el pathfinding completo llega en el 020/021. | ![juego-destino_no_adyacente_se_descarta.svg](bateria-tests/juego-destino_no_adyacente_se_descarta.svg) |
| `solo_se_mueve_la_unidad_activa_de_la_cola` | Dos unidades en el `Query`, `indice_actual = 1`: solo la segunda se mueve y gasta PA | Es la base del turnado: la orden pertenece a la unidad **señalada por la cola**, no a la primera del `Query`. Sin esto, cualquier clic movería a todas las unidades. | ![juego-solo_se_mueve_la_unidad_activa_de_la_cola.svg](bateria-tests/juego-solo_se_mueve_la_unidad_activa_de_la_cola.svg) |

### Bloque 3 — El mensaje a través de los frames

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `dos_ordenes_en_el_mismo_frame_se_procesan_en_orden` | Dos clics emitidos en un mismo `update()` (via `emisor_ordenes`): la unidad encadena los dos saltos y gasta 2 de sus 3 PA | Fija el orden FIFO del bucle `for evento in read()`: si el cursor leyera al revés, la unidad llegaría a la casilla equivocada. | ![juego-dos_ordenes_en_el_mismo_frame_se_procesan_en_orden.svg](bateria-tests/juego-dos_ordenes_en_el_mismo_frame_se_procesan_en_orden.svg) |
| `la_orden_no_se_repite_al_siguiente_frame` | Tras procesar la orden, un segundo `update()` sin eventos nuevos no vuelve a mover ni a gastar | El `MessageReader` avanza su cursor entre fotogramas: sin este contrato, cada orden se ejecutaría una vez **por frame** para siempre. Pareja del `el_cursor_del_reader_no_repite_el_dano` de la batería de combate. | ![juego-la_orden_no_se_repite_al_siguiente_frame.svg](bateria-tests/juego-la_orden_no_se_repite_al_siguiente_frame.svg) |

### Bloque 4 — Economía de fin de ronda (`sistema_economia_ronda`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `economia_fin_de_ronda_cobra_y_reseta_puntos` | Soldado (mantenimiento 12) paga, héroe (20, `es_heroe`) no: tesorería `30 − 12 = 18`; y ambas unidades recuperan sus PA máximos | Fija el balance del GDD 05 con números legibles y el reset de PA que cierra cada ronda; un signo cambiado en `balance_neto` vaciaría o inflaría la tesorería en silencio. | ![juego-economia_fin_de_ronda_cobra_y_reseta_puntos.svg](bateria-tests/juego-economia_fin_de_ronda_cobra_y_reseta_puntos.svg) |

## Decisiones de andamiaje

- **El gatillo reproduce el frame real**: la orden nace de un `MessageWriter` dentro del `update()`, no de un `write_message` inyectado desde el test — mismo razonamiento que documenta la [batería de combate](bateria-tests-combat-system.md) (§2).
- **`con_casilla` como palanca de la validación**: los tests de movimiento solo dan de alta las casillas que necesitan; así la rama 🚫 (`destino_fuera_del_tablero`) se prueba por **ausencia** sin montar un tablero 3×3 entero.
- **Un sistema por test**: cada test registra solo el sistema que ejerce (`calcular_linea_de_tiempo`, `sistema_movimiento_tactico` o `sistema_economia_ronda`) más su emisor; no se monta la cadena completa del juego.
- **Aserciones por estado, no por logs**: los sistemas trazan con `tracing::info!`/`warn!` (🚫 ⚠️ 🏃), pero los tests comprueban `PosicionHex` y `PuntosAccion`; los logs se reservan para los ejemplos prácticos de los pasos.
- **Números redondos**: PA 2/3, mantenimiento 12/20, ingresos 30 — todas las aserciones salen de memoria.

## Qué NO cubre todavía

- **Avance del turno**: nadie incrementa `indice_actual` todavía (llega con el 009+); los tests fijan la cola pero no el cambio de unidad activa.
- **IA enemiga** (023), **pathfinding** (020/021) y **animación de desplazamiento** (042): no existen en el código.
- **Ocupación de casillas**: dos unidades pueden pisar la misma casilla — el sistema aún no comprueba si el destino está ocupado (deuda de diseño para el 008+).
- **`EstadoGuardia`**: el componente existe pero ningún sistema lo lee ni lo escribe todavía (deuda apuntada en [`doc/arquitectura/readme.md`](../arquitectura/readme.md)).
- **La mitad ventana → mundo del clic**: `detectar_clic_tablero` (cámara, `viewport_to_world_2d`, emisión del mensaje) se testea en la [batería de `render_system`](bateria-tests-render-system.md) (bloque 3); aquí el emisor es el gatillo de prueba.

## Relación con el resto del proyecto

- Paso implementado: [007 — Movimiento de unidades con ratón](../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md) (validación triple de movimiento) y [003 — Arquitectura ECS](../Parte1-Esqueleto/003-Arquitectura-ecs.md) (cola de iniciativa y recursos globales).
- Geometría que usan las validaciones (`distancia_a`, `obtener_vecino`): [batería de `hex_grid`](bateria-tests-hex-grid.md).
- Patrón de mensaje con espía y `.chain()`: [batería de combate](bateria-tests-combat-system.md); emisor de clic headless: [batería de `render_system`](bateria-tests-render-system.md).
- Diseño de turnos y economía: [GDD 02 — Turnos](../gdd/02-turnos.md), [GDD 05 — Economía](../gdd/05-economia.md).
