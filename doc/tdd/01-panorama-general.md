# 01 — Panorama general

Qué hay hoy dentro del crate `hex_tactics`: sus 5 módulos, qué registra `main.rs`
y cómo viaja un fotograma de `Update` de la ventana a las reglas y de vuelta a la
pantalla. Las líneas citadas son de la fotografía 2026-12-08; el inventario
oficial con escritores/lectores y deudas vive en
[`doc/arquitectura/`](../arquitectura/readme.md).

![Mapa de módulos](assets/01-panorama-general/mapa-modulos.svg)

## Los 5 módulos

| Archivo | Rol | Piezas principales | Tests |
|---|---|---|---|
| `src/hex_grid.rs` | Matemática pura: rejilla cúbica, distancia, vecinos y las dos vías píxel ↔ casilla. No conoce el ECS | `HexCoord` (`:21`), `new` (`:43`), `distancia_a` (`:51`), `obtener_vecino` (`:60`), `obtener_todos_los_vecinos` (`:68`), `VECINOS_DIRECCIONALES` (`:75`), `a_pixel` (`:97`), `desde_pixel` (`:126`), `redondeo_cubico` (`:156`), `impl Add` (`:188`), `TipoTerreno` (`:213`) | 31 — [batería hex-grid](../tests/bateria-tests-hex-grid.md) |
| `src/game_systems.rs` | Reglas del juego: turnos, movimiento, economía | Componentes `Unidad`…`EstadoGuardia` (`:9`–`:37`), recursos `TesoreriaJugador`/`ColaIniciativa`/`TableroTactico` (`:46`–`:59`), 3 mensajes (`:63`–`:74`) y 5 sistemas (`:84`, `:118`, `:169`, `:208`, `:220`) | 20 — [batería game-systems](../tests/bateria-tests-game-systems.md) |
| `src/combat_system.rs` | Combate: triángulo de rasgos, altura, flanqueo, XP y bajas | `RasgoCombate` (`:15`), `PerfilCombate` (`:25`), `Experiencia` (`:35`), `Elevacion` (`:44`), mensajes (`:66`, `:75`), `procesar_combate` (`:90`), `gestionar_bajas` (`:226`) | 20 — [batería combate](../tests/bateria-tests-combat-system.md) |
| `src/render_system.rs` | Capa visual: dibuja el tablero, espeja posiciones y detecta el clic | `RADIO_HEXAGONO` (`:19`), `CasillaVisual` (`:25`), `IndicadorRango` (`:28`), `CasillaBajoCursor` (`:38`, muerto), 4 sistemas (`:53`, `:125`, `:159`, `:187`) | 24 — [batería render](../tests/bateria-tests-render-system.md) |
| `src/main.rs` | Ensamblado del `App`: plugins, recursos, mensajes, schedules y spawn de la escena | `main` (`:32`), `configurar_escena` (`:88`) | 5 — [batería main](../tests/bateria-tests-main.md) |

Dependencias entre módulos (sentido «depende de»): `game_systems`, `combat_system`
y `render_system` dependen de `hex_grid`; `combat_system` y `render_system` además
dependen de `game_systems` (posiciones, cola, tablero); `main.rs` depende de los
cuatro. `hex_grid` no depende de nadie (solo `bevy::math::Vec2`).

## Qué registra `main.rs`

- **Plugins**: `DefaultPlugins` con ventana 1280×720 («Proyecto Hex-tactics») y
  `LogPlugin` explícito (`Level::INFO`, filtro `warn,wgpu=error,bevy_render=warn,hex_tactics=info`;
  `main.rs:38-53`). `RUST_LOG` anula ese filtro si se define.
- **3 recursos**: `TesoreriaJugador`, `ColaIniciativa`, `TableroTactico`
  (`main.rs:54-56`). El cuarto recurso del crate, `CasillaBajoCursor`, **no** se
  registra: quedó muerto cuando el 007 cambió el picking a mensajes (deuda 8 del mapa).
- **5 mensajes**: `EventoAtaque`, `EventoUnidadEliminada`, `EventoOrdenMovimiento`,
  `EventoFinTurno`, `EventoFinRondaGlobal` (`main.rs:57-61`).
- **Startup** (cadena, en este orden): `configurar_escena → dibujar_tablero_inicial
  → calcular_linea_de_tiempo` (`main.rs:62-70`).
- **Update** (9 sistemas, sin encadenar — el orden fino es la deuda 2 del mapa):
  `detectar_clic_tablero`, `detectar_input_fin_turno`, `gestionar_avance_turno`,
  `sistema_movimiento_tactico`, `sistema_economia_ronda`, `procesar_combate`,
  `gestionar_bajas`, `sincronizar_visuales_unidades`, `actualizar_indicadores_rango`
  (`main.rs:71-84`).

La escena de prueba nace con cámara y dos unidades — héroe en `(0,1)` (velocidad
15,infantería ligera, en colina) y soldado en `(0,2)` (velocidad 10, distancia, en
llanura), ambas con PA 2/2 (`configurar_escena`, `main.rs:88-160`).

## El bucle de un fotograma

![Bucle de sesión](assets/01-panorama-general/bucle-sesion.svg)

Cuatro carriles, todos en `Update`:

1. **Entrada → movimiento**: el clic se convierte en `EventoOrdenMovimiento` y
   `sistema_movimiento_tactico` lo valida (detalles en la [página 03](03-turnos-y-movimiento.md)).
2. **Turno**: Espacio emite `EventoFinTurno`; `gestionar_avance_turno` avanza la
   cola y, al agotarse, emite `EventoFinRondaGlobal`, que dispara la economía y
   recarga los PA.
3. **Combate**: `procesar_combate` → `gestionar_bajas`. Ojo: **hoy ningún sistema
   del juego emite `EventoAtaque`** — el combate está montado y testado, pero el
   único emisor en la app real son los tests (la orden de ataque por clic es el
   paso 010 pendiente; ver `TODO.md`).
4. **Visuals**: `sincronizar_visuales_unidades` y `actualizar_indicadores_rango`
   reaccionan a `Changed<…>` (página [05](05-render-y-picking.md)).

## Deudas conocidas (no arregladas aquí)

- El orden fino de los 9 sistemas de `Update` no está encadenado (deuda 2 del mapa).
- `CasillaBajoCursor` y `EstadoGuardia` existen pero nadie los lee ni escribe
  (deudas 7 y 8 del mapa).
- `gestionar_bajas` despawna a la víctima pero **no** la purga de `ColaIniciativa`
  (doc 011 pendiente): una unidad muerta puede seguir «teniendo el turno».

Todas viven con su explicación en la [sección 7 del mapa de arquitectura](../arquitectura/readme.md).