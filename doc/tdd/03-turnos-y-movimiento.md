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
| `Unidad` | `:9` | marcador | filtro de todas las queries de lógica |
| `PosicionHex` | `:12` | `HexCoord` | la única lo escribe: `sistema_movimiento_tactico` |
| `Estadisticas` | `:16` | vida actual/máxima, velocidad | la velocidad solo la usa `calcular_linea_de_tiempo` |
| `PuntosAccion` | `:24` | actuales/máximos | se gastan al mover, se rellenan al fin de ronda |
| `EconomiaUnidad` | `:31` | costo_mantenimiento, es_heroe | los héroes no pagan mantenimiento |
| `EstadoGuardia` | `:37` | activo | **muerto**: nadie lo escribe ni lo lee (deuda 7 del mapa) |

### Recursos y mensajes

- `ColaIniciativa` (`:52`): `orden_unidades: Vec<Entity>` + `indice_actual`.
- `TableroTactico` (`:59`): `HashMap<HexCoord, TipoTerreno>` — lo rellena
  `dibujar_tablero_inicial` con 9 casillas (página [05](05-render-y-picking.md)).
- `TesoreriaJugador` (`:46`): oro global.
- Mensajes: `EventoOrdenMovimiento { destino }` (`:64`), `EventoFinTurno` (`:70`),
  `EventoFinRondaGlobal` (`:74`). Los 5 mensajes del crate están registrados con
  `add_message` en `main.rs:58-62`.

## Los sistemas

### `calcular_linea_de_tiempo` (`:86`, Startup)

Ordena las entidades con `Unidad` + `Estadisticas` por **velocidad descendente**
y deja `indice_actual = 0`. En la escena de prueba: héroe (vel 15) abre la
partida, el enemigo (vel 12) actúa en medio y el soldado (vel 10) cierra —
testeado en [la batería de main](../tests/bateria-tests-main.md)
(`la_cadena_de_startup_ordena_la_iniciativa`).

### `sistema_movimiento_tactico` (`:135`, Update)

Consume `EventoOrdenMovimiento` y aplica sus **puertas** antes de actuar:

1. ¿El destino **existe** en `TableroTactico.casillas`? → si no, 🚫 y descarta.
2. ¿`distancia_a == 1`? (solo saltos a casillas adyacentes) → si no, ⚠️ y descarta.
3. ¿`PuntosAccion.actuales >= 1`? → si no, 🚫 «sin PA».

El **desenlace depende del ocupante del destino** (desde el plan 044): casilla
vacía → escribe `PosicionHex`, resta 1 PA y registra 🏃; aliado → bloquea (sin
gastar PA); enemigo → gasta 1 PA y emite `EventoAtaque` (página
[04](04-combate.md)). Solo actúa sobre la unidad señalada por `indice_actual`
(las demás no se enteran). Varios clics en el mismo fotograma se procesan en
orden (el `MessageReader` tiene cursor propio y no repite eventos).

### `detectar_input_fin_turno` (`:299`) y `gestionar_avance_turno` (`:311`)

Espacio → `EventoFinTurno` → el puntero de la cola avanza (`idx + 1`). Al
agotarse la cola: reinicio a 0 y emisión de `EventoFinRondaGlobal` (🔄). Cola
vacía: guarda `is_empty()` y devuelve sin panicar.

### `sistema_economia_ronda` (`:260`)

Al recibir `EventoFinRondaGlobal`: suma ingresos, cobra mantenimiento (los
héroes quedan exentos), recorta la tesorería a 0 si queda negativa (⚠️ bancarrota
/ hambruna) y **recarga los PA** de todas las unidades a su máximo.

**Cifra del código actual**: los ingresos son **30 de oro simulados**
(`game_systems.rs:275`, «3 casas × 10»), con el comentario de que luego vendrán
del tablero; el GDD los ata a las casas reales (`doc/gdd/05-economia.md`). En la
escena de prueba el soldado paga 10 de mantenimiento y el héroe 0.

### `limpiar_cola_iniciativa` (`:354`, Update)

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

33 tests en [la batería de game-systems](../tests/bateria-tests-game-systems.md):
orden por velocidad, las puertas del movimiento (destino fuera, no adyacente,
sin PA), ocupación del destino por bando (aliado bloquea / enemigo emite
`EventoAtaque`), unidad activa vs. inactiva, dos órdenes por frame, cursor del
reader, economía (cobro, bancarrota, dos rondas en un frame, contrato negativo
sin evento), los 5 tests de avance de turno y los 5 de la purga de cola (los 3
casos del doc 011 + víctima ajena + cola vacía).