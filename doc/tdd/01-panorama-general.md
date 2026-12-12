# 01 — Panorama general

Qué hay hoy dentro del crate `hex_tactics`: sus 6 módulos, qué registra `main.rs`
y cómo viaja un fotograma de `Update` de la ventana a las reglas y de vuelta a la
pantalla. Las líneas citadas son de la fotografía 2026-12-11; el inventario
oficial con escritores/lectores y deudas vive en
[`doc/arquitectura/`](../arquitectura/readme.md).

![Mapa de módulos](assets/01-panorama-general/mapa-modulos.svg)

## Los 6 módulos

| Archivo | Rol | Piezas principales | Tests |
|---|---|---|---|
| `src/hex_grid.rs` | Matemática pura: rejilla cúbica, distancia, vecinos, el disco de rango y las dos vías píxel ↔ casilla. No conoce el ECS | `HexCoord` (`:21`), `new` (`:43`), `distancia_a` (`:51`), `obtener_vecino` (`:60`), `obtener_todos_los_vecinos` (`:68`), `VECINOS_DIRECCIONALES` (`:75`), `a_pixel` (`:97`), `desde_pixel` (`:126`), `redondeo_cubico` (`:156`), `obtener_casillas_en_rango` (`:185`), `impl Add` (`:215`), `TipoTerreno` (`:240`) | 37 — [batería hex-grid](../tests/bateria-tests-hex-grid.md) |
| `src/game_systems.rs` | Reglas del juego: turnos, movimiento, economía | Componentes `Unidad`…`EstadoGuardia` (`:12`–`:40`), recursos `TesoreriaJugador`/`ColaIniciativa`/`TableroTactico` (`:49`–`:62`), 3 mensajes (`:67`–`:77`) y 6 sistemas (`:87`, `:139`, `:284`, `:323`, `:335`, `:378`) | 39 — [batería game-systems](../tests/bateria-tests-game-systems.md) |
| `src/environment_system.rs` | Estado ambiental y sus modificadores: día/noche, clima, alcance efectivo y bonos de terreno | `MomentoDia` (`:9`), `ClimaActual` (`:16`), `EntornoBatalla` (`:24`), `calcular_rango_efectivo` (`:46`), `multiplicador_dano_distancia` (`:61`), `obtener_bono_defensa_terreno` (`:71`), `actualizar_entorno_ronda` (`:87`) | 17 — [batería environment-system](../tests/bateria-tests-environment-system.md) |
| `src/combat_system.rs` | Combate: triángulo de rasgos, altura, flanqueo, contraataques, XP y bajas | `RasgoCombate` (`:16`), `PerfilCombate` (`:26`), `Experiencia` (`:37`), `Elevacion` (`:46`), mensajes (`:68`, `:78`), `procesar_combate` (`:93`), `gestionar_bajas` (`:290`) | 35 — [batería combate](../tests/bateria-tests-combat-system.md) |
| `src/render_system.rs` | Capa visual: dibuja el tablero, espeja posiciones y detecta el clic | `RADIO_HEXAGONO` (`:21`), `CasillaVisual` (`:27`), `IndicadorRango` (`:30`), `CasillaBajoCursor` (`:40`, muerto), 4 sistemas (`:55`, `:127`, `:161`, `:189`) | 33 — [batería render](../tests/bateria-tests-render-system.md) |
| `src/main.rs` | Ensamblado del `App`: plugins, recursos, mensajes, schedules y spawn de la escena | `main` (`:36`), `configurar_escena` (`:95`) | 9 — [batería main](../tests/bateria-tests-main.md) |

Dependencias entre módulos (sentido «depende de»): `game_systems`, `combat_system`
y `render_system` dependen de `hex_grid`; `combat_system` y `render_system` además
dependen de `game_systems` (posiciones, cola, tablero); `environment_system`
depende de `hex_grid` (tipo de terreno) y de `game_systems` (su `EventoFinRondaGlobal`),
y `game_systems`, `combat_system`, `render_system` y `main.rs` dependen de
`environment_system` (el recurso `EntornoBatalla`). `hex_grid` no depende de nadie
(solo `bevy::math::Vec2`).

## Qué registra `main.rs`

- **Plugins**: `DefaultPlugins` con ventana 1280×720 («Proyecto Hex-tactics») y
  `LogPlugin` explícito (`Level::INFO`, filtro `warn,wgpu=error,bevy_render=warn,hex_tactics=info`;
  `main.rs:39-54`). `RUST_LOG` anula ese filtro si se define.
- **4 recursos**: `TesoreriaJugador`, `ColaIniciativa`, `TableroTactico` y
  `EntornoBatalla` (`main.rs:58-61`). El quinto recurso del crate,
  `CasillaBajoCursor`, **no** se registra: quedó muerto cuando el 007 cambió el
  picking a mensajes (deuda 8 del mapa).
- **5 mensajes**: `EventoAtaque`, `EventoUnidadEliminada`, `EventoOrdenMovimiento`,
  `EventoFinTurno`, `EventoFinRondaGlobal` (`main.rs:62-66`).
- **Startup** (cadena, en este orden): `configurar_escena → dibujar_tablero_inicial
  → calcular_linea_de_tiempo` (`main.rs:67-75`).
- **Update** (11 sistemas, sin encadenar — el orden fino es la deuda 2 del mapa):
  `detectar_clic_tablero`, `detectar_input_fin_turno`, `gestionar_avance_turno`,
  `sistema_movimiento_tactico`, `sistema_economia_ronda`, `procesar_combate`,
  `limpiar_cola_iniciativa`, `gestionar_bajas`, `sincronizar_visuales_unidades`,
  `actualizar_indicadores_rango`, `actualizar_entorno_ronda` (`main.rs:76-91`).

La escena de prueba nace con cámara y **tres unidades** — héroe en `(0,1)` (velocidad
15, infantería ligera, en colina), soldado en `(0,2)` (velocidad 10, distancia, en
llanura) y el enemigo de prueba del doc 010 en `(1,0)` (velocidad 12, distancia, en
llanura, 50 HP) — todas con PA 2/2 y `Experiencia` a cero (sin ese componente,
`procesar_combate` descarta el daño en silencio; plans 046/047)
(`configurar_escena`, `main.rs:95-210`).

## El bucle de un fotograma

![Bucle de sesión](assets/01-panorama-general/bucle-sesion.svg)

Cuatro carriles, todos en `Update`:

1. **Entrada → movimiento**: el clic se convierte en `EventoOrdenMovimiento` y
   `sistema_movimiento_tactico` lo valida (detalles en la [página 03](03-turnos-y-movimiento.md)).
2. **Turno**: Espacio emite `EventoFinTurno`; `gestionar_avance_turno` avanza la
   cola y, al agotarse, emite `EventoFinRondaGlobal`, que dispara la economía,
   recarga los PA **y** —vía `actualizar_entorno_ronda`— alterna el día y la noche
   cada 3 rondas (doc 014).
3. **Combate**: clic sobre un enemigo **dentro del alcance efectivo** (de noche o
   con Niebla el arquero recorta a 1 casilla, doc 014 §3) →
   `sistema_movimiento_tactico` emite `EventoAtaque` (planes 044/056) →
   `procesar_combate` aplica el daño, la víctima supervivente a distancia 1
   **contraataca** (doc 012, plan 054) y, si la vida llega a 0, emite
   `EventoUnidadEliminada` → `limpiar_cola_iniciativa`
   retira a la víctima de la cola de iniciativa (doc 011, plan 049) →
   `gestionar_bajas` despawnea la ficha. La cadena completa ocurre en la app real
   desde el plan 046 (el enemigo del doc 010 muere en 3 golpes del héroe —21 de
   daño por golpe sobre el mapa procedural—) y está verificada end-to-end por el
   test `el_enemigo_de_la_escena_muere_en_tres_golpes` (planes 047/049,
   readaptado en el 078, incluida la purga de la cola).
4. **Visuals**: `sincronizar_visuales_unidades` y `actualizar_indicadores_rango`
   reaccionan a `Changed<…>` — y los indicadores también al cambio de
   `EntornoBatalla`: cuando cae la noche redibujan los anillos recortados
   (página [05](05-render-y-picking.md)).

## Deudas conocidas (no arregladas aquí)

- El orden fino de los 11 sistemas de `Update` no está encadenado (deuda 2 del mapa).
- `CasillaBajoCursor` y `EstadoGuardia` existen pero nadie los lee ni escribe
  (deudas 7 y 8 del mapa).

Todas viven con su explicación en la [sección 7 del mapa de arquitectura](../arquitectura/readme.md).