# 03 — Turnos y movimiento

El ciclo de turnos vive en `src/game_systems.rs` y es el esqueleto del juego:
una **cola de iniciativa** ordenada por velocidad, un turno por unidad con
**puntos de acción (PA)** y un **cierre de ronda** que cobra mantenimiento y
recarga PA. Las reglas canónicas están en [GDD 02](../gdd/readme.md) y la teoría
en [`doc/conceptos/turnos/`](../conceptos/turnos/readme.md).

![Flujo de turno y movimiento](assets/03-turnos-y-movimiento/flujo-de-turno.svg)

## Piezas implementadas

### Componentes (`game_systems.rs`)

| Componente | Línea | Datos | Estado hoy |
|---|---|---|---|
| `Unidad` | `:14` | marcador | filtro de todas las queries de lógica |
| `PosicionHex` | `:17` | `HexCoord` | la única lo escribe: `sistema_movimiento_tactico` |
| `Estadisticas` | `:21` | vida actual/máxima, velocidad | la velocidad solo la usa `calcular_linea_de_tiempo` |
| `PuntosAccion` | `:29` | actuales/máximos | se gastan al mover y al atacar, se rellenan al fin de ronda |
| `EconomiaUnidad` | `:36` | costo_mantenimiento, es_heroe | los héroes no pagan mantenimiento |
| `EstadoGuardia` | `:42` | activo | **muerto**: nadie lo escribe ni lo lee (deuda 7 del mapa) |

### Recursos y mensajes

- `ColaIniciativa` (`:57`): `orden_unidades: Vec<Entity>` + `indice_actual`.
- `TableroTactico` (`:64`): `HashMap<HexCoord, TipoTerreno>` — lo rellena
  `dibujar_tablero_inicial` con el **disco procedural de 61 casillas** (radio 4,
  página [05](05-render-y-picking.md)).
- `TesoreriaJugador` (`:51`): oro global.
- Mensajes: `EventoOrdenMovimiento { destino }` (`:69`), `EventoFinTurno` (`:75`),
  `EventoFinRondaGlobal` (`:79`). Los **9** mensajes del crate están registrados con
  `add_message` en `main.rs:75-83`.

## Los sistemas

### `calcular_linea_de_tiempo` (`:89`, Startup)

Ordena las entidades con `Unidad` + `Estadisticas` por **velocidad descendente**
y deja `indice_actual = 0`. En la escena de partida: el héroe (vel 15) abre,
el enemigo del escenario `Actual` (vel 12) actúa en medio y el Arquero Recluta
(vel 10) cierra — testeado en [la batería de main](../tests/bateria-tests-main.md)
(`la_cadena_de_startup_ordena_la_iniciativa`).

### `sistema_movimiento_tactico` (`:142`, Update)

Consume `EventoOrdenMovimiento` y aplica sus **puertas** antes de actuar:

1. ¿El destino **existe** en `TableroTactico.casillas`? → si no, 🚫 y descarta.
2. ¿La unidad activa **tiene posición**? (si fue borrada del mundo y sigue en la
   cola, no hay origen del que partir) → si no, descarta en silencio.

El **desenlace depende del ocupante del destino** (desde el plan 056, sobre el
contrato del 044 — CASO A/B/C del doc 013):

- **CASO A — enemigo** (bando distinto): puerta `distancia ≤ alcance efectivo` de
  la activa — `calcular_rango_efectivo(rango_ataque)` (doc 013 + recorte del 014
  §3: de noche o con Niebla el arquero recorta a 1 casilla): si queda fuera, 🏹
  «objetivo fuera de alcance» y descarta sin gastar PA; si no, ¿PA ≥ 1? → resta
  1 PA y emite `EventoAtaque` con mensaje ⚔️ (distancia 1) o 🏹 (distancia 2+)
  (página [04](04-combate.md)).
- **CASO B — casilla vacía**: ruta **A* de un clic** (`calcular_ruta_hexagonal`,
  doc 020, plan 073) esquivando las casillas ocupadas: si `PA ≥ coste` de la ruta,
  salta al destino y gasta el coste en PA; si no hay PA suficiente o no hay camino,
  no se mueve (el rango abre el ataque, no el movimiento). La previsualización de la
  ruta bajo el cursor la pinta `actualizar_previsualizacion_ruta` (página
  [05](05-render-y-picking.md)).
- **CASO C — aliado** (mismo bando): 🛡️ bloquea, sin gastar PA.

Solo actúa sobre la unidad señalada por `indice_actual` (las demás no se
enteran). Varios clics en el mismo fotograma se procesan en orden (el
`MessageReader` tiene cursor propio y no repite eventos).

### `detectar_input_fin_turno` (`:341`) y `gestionar_avance_turno` (`:353`)

Espacio → `EventoFinTurno` → el puntero de la cola avanza (`idx + 1`). Al
agotarse la cola: reinicio a 0 y emisión de `EventoFinRondaGlobal` (🔄). Cola
vacía: guarda `is_empty()` y devuelve sin panicar.

### `sistema_economia_ronda` (`:302`)

Al recibir `EventoFinRondaGlobal`: suma ingresos, cobra mantenimiento (los
héroes quedan exentos), recorta la tesorería a 0 si queda negativa (⚠️ bancarrota
/ hambruna) y **recarga los PA** de todas las unidades a su máximo.

**Cifra del código actual**: los ingresos son **30 de oro simulados**
(`game_systems.rs:317`, «3 casas × 10»), con el comentario de que luego vendrán
del tablero; el GDD los ata a las casas reales (`doc/gdd/05-economia.md`). En la
escuadra base el Arquero Recluta paga 10 de mantenimiento y el héroe 0.

### `actualizar_entorno_ronda` (`environment_system.rs:87`, Update)

Lee `EventoFinRondaGlobal`: avanza `ronda_actual` y, en el disparo
`(ronda − 1) % 3 == 0`, **alterna Día↔Noche** (noche desde la ronda 4, amanece en
la 7; 🌙/☀️ en la traza). El `clima` lo lee pero **nadie lo escribe aún** (el
generador de Lluvia/Niebla está pendiente, doc 014). Lo que produce —
`calcular_rango_efectivo`— lo consumen el CASO A de arriba, `procesar_combate` y
los anillos rojos de render (páginas [04](04-combate.md) y
[05](05-render-y-picking.md)): lógica y UX nunca discrepan.

### `limpiar_cola_iniciativa` (`:396`, Update)

Cuando `procesar_combate` mata a una unidad emite `EventoUnidadEliminada`; este
sistema (doc 011, plan 049) **retira a la víctima de `ColaIniciativa`** y reajusta
`indice_actual` 🗑️:

- la víctima iba **detrás** de la activa → la lista se encoge y el índice no cambia;
- la víctima iba **delante** → `índice − 1` (la activa conserva su turno);
- la víctima era la **última** (o el índice quedó fuera) → índice 0 y
  `EventoFinRondaGlobal` 🔄 (cierre de ronda y recarga de PA);
- la cola queda **vacía** → índice 0 y salida temprana **sin** cierre de ronda;
- la víctima **no está en la cola** (muerte doble o ajena a la línea de tiempo) →
  no toca nada.

Va registrado entre `procesar_combate` y `gestionar_bajas`, así que en el mismo
fotograma la baja sale del tablero **y** de la cola.

## Verificación

51 tests en [la batería de game-systems](../tests/bateria-tests-game-systems.md),
repartidos en 11 bloques: línea de tiempo (bloque 1), las puertas del movimiento
(destino fuera, sin posición, sin PA — bloque 2), el mensaje a través de los
frames (bloque 3), economía (cobro, bancarrota, dos rondas en un frame, contrato
negativo sin evento — bloque 4), avance de turno (bloque 5), ocupación del destino
por bando (aliado bloquea / enemigo ≤ alcance efectivo emite `EventoAtaque` —
bloque 6), purga de cola (los 3 casos del doc 011 + víctima ajena + cola vacía —
bloque 7), el **bloque 8 del alcance de ataque** del doc 013 (arquero dispara a
distancia 2, no dispara fuera de rango y también a distancia 1), el **bloque 9 del
alcance efectivo** del doc 014 (Noche/Niebla recortan al arquero a 1 casilla y la
orden a distancia 2 se descarta, plan 061), el **bloque 10 del movimiento A*** de
un clic (doc 020, plan 073: coste por terreno y clima, salto al destino cuando hay
PA, rechazo sin camino o sin PA suficiente) y el **bloque 11 de la oleada enemiga
escalada** (doc 030, plan 094: stats del GDD 05 por nivel, tope de 4 enemigos,
componentes visuales y `generar_oleada_mapa_nuevo` como envoltorio `Startup`).