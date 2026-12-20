# 01 — Panorama general

Qué hay hoy dentro del crate `hex_tactics`: sus 14 módulos, qué registra `main.rs`
y cómo viaja un fotograma de `Update` de la ventana a las reglas y de vuelta a la
pantalla. Las líneas citadas son de la fotografía 2026-12-20; el inventario
oficial con escritores/lectores y deudas vive en
[`doc/arquitectura/`](../arquitectura/readme.md).

![Mapa de módulos](assets/01-panorama-general/mapa-modulos.svg)

## Los 14 módulos

| Archivo | Rol | Piezas principales | Tests |
|---|---|---|---|
| `src/hex_grid.rs` | Matemática pura: rejilla cúbica, distancia, vecinos, el disco de rango y las dos vías píxel ↔ casilla. No conoce el ECS | `HexCoord` (`:21`), `new` (`:43`), `distancia_a` (`:51`), `obtener_vecino` (`:60`), `obtener_todos_los_vecinos` (`:68`), `VECINOS_DIRECCIONALES` (`:75`), `a_pixel` (`:97`), `desde_pixel` (`:126`), `redondeo_cubico` (`:156`), `obtener_casillas_en_rango` (`:185`), `impl Add` (`:215`), `TipoTerreno` (`:240`) | 37 — [batería hex-grid](../tests/bateria-tests-hex-grid.md) |
| `src/game_systems.rs` | Reglas del juego: turnos, movimiento (A*), economía | Componentes `Unidad`…`EstadoGuardia` (`:14`–`:42`), recursos `TesoreriaJugador`/`ColaIniciativa`/`TableroTactico` (`:51`–`:64`), 3 mensajes (`:69`–`:79`) y 6 sistemas (`:89`, `:142`, `:302`, `:341`, `:353`, `:396`) | 46 — [batería game-systems](../tests/bateria-tests-game-systems.md) |
| `src/environment_system.rs` | Estado ambiental y sus modificadores: día/noche, clima, alcance efectivo y bonos de terreno | `MomentoDia` (`:9`), `ClimaActual` (`:16`), `EntornoBatalla` (`:24`), `calcular_rango_efectivo` (`:46`), `multiplicador_dano_distancia` (`:61`), `obtener_bono_defensa_terreno` (`:71`), `actualizar_entorno_ronda` (`:87`) | 17 — [batería environment-system](../tests/bateria-tests-environment-system.md) |
| `src/combat_system.rs` | Combate: triángulo de rasgos (4, con `Anticaballeria`), altura, flanqueo, contraataques, XP, subida de nivel y bajas | `RasgoCombate` (`:19`), `PerfilCombate` (`:30`), `Experiencia` (`:41`), `Elevacion` (`:50`), mensajes (`:79`, `:89`, `:96`), `procesar_combate` (`:111`), `gestionar_bajas` (`:324`), `procesar_subida_nivel` (`:338`), `evaluar_desbloqueo_rasgos` (`:407`) | 55 — [batería combate](../tests/bateria-tests-combat-system.md) |
| `src/render_system.rs` | Capa visual: dibuja el tablero, espeja posiciones, detecta el clic, previsualiza la ruta y pinta las barras de vida | `RADIO_HEXAGONO` (`:24`), `CasillaVisual` (`:30`), `IndicadorRango` (`:33`), `IndicadorRuta` (`:37`), `BarraVidaRelleno` (`:45`), `CasillaBajoCursor` (`:55`, muerto), `HexagonHoverActual` (`:60`), 7 sistemas (`:76`, `:137`, `:171`, `:199`, `:318`, `:430`, `:487`) | 62 — [batería render](../tests/bateria-tests-render-system.md) |
| `src/pathfinding_system.rs` | A* con coste por terreno y clima | `obtener_coste_movimiento` (`:9`), `calcular_ruta_hexagonal` (`:29`) | 18 — [batería pathfinding](../tests/bateria-tests-pathfinding-system.md) |
| `src/map_generator.rs` | Mapa procedural por semilla: disco radio 4, biomas y zonas de despliegue seguras | `generar_mapa_procedural` (`:8`) | 5 — [batería map-generator](../tests/bateria-tests-map-generator.md) |
| `src/ai_system.rs` | IA enemiga por prioridades con reloj de reflexión | `TemporizadorIA` (`:21`), `procesar_turno_ia` (`:52`) | 23 — [batería ia-system](../tests/bateria-tests-ai-system.md) |
| `src/camera_system.rs` | Cámara: paneo WASD/flechas y zoom con rueda | `VELOCIDAD_CAMARA` (`:5`), `ZOOM_MINIMO`/`ZOOM_MAXIMO` (`:8`/`:9`), `mover_camara_teclado` (`:16`), `zoom_camara_raton` (`:74`) | 19 — [batería camera-system](../tests/bateria-tests-camera-system.md) |
| `src/ui_system.rs` | HUD táctico: entorno, unidad activa y ayuda | `TextoInfoEntorno` (`:11`), `TextoInfoUnidad` (`:14`), `configurar_hud_tactico` (`:21`), `actualizar_hud_tactico` (`:88`) | 8 — [batería ui-system](../tests/bateria-tests-ui-system.md) |
| `src/save_system.rs` | Persistencia RON (F5/F9), reserva de veteranos, despliegue y su núcleo solo-memoria para la cadena de victoria | `RUTA_GUARDADO` (`:16`), `VeteranoGuardado` (`:22`), `DatosCampana` (`:38`), mensajes (`:49`, `:52`), `detectar_input_guardado` (`:60`), `reserva_de_supervivientes` (`:82`), `sistema_guardar_campana` (`:121`), `sistema_cargar_campana` (`:162`), `desplegar_desde_reserva` (`:207`), `desplegar_reserva_en_tablero` (`:234`) | 16 — [batería save-system](../tests/bateria-tests-save-system.md) |
| `src/vfx_system.rs` | Números flotantes: canal desacoplado `EventoTextoFlotante` | `EventoTextoFlotante` (`:11`), `TextoFlotanteAnimado` (`:20`), `generar_textos_flotantes` (`:30`), `animar_textos_flotantes` (`:59`) | 11 — [batería vfx-system](../tests/bateria-tests-vfx-system.md) |
| `src/battle_end_system.rs` | Fin de batalla: estados de partida, cartel de resultado, siguiente batalla y reset del mapa (doc 028) | `EstadoPartida` (`:14`), `CartelFinBatalla` (`:22`), `PreparandoSiguienteMapa` (`:30`), `verificar_fin_batalla` (`:37`), `mostrar_cartel_resultado` (`:103`), `limpiar_cartel_resultado` (`:169`), `procesar_siguiente_batalla` (`:181`), `limpiar_y_preparar_siguiente_mapa` (`:198`) | 19 — [batería battle-end](../tests/bateria-tests-battle-end-system.md) |
| `src/main.rs` | Ensamblado del `App`: plugins, recursos, estado, mensajes, schedules y escena | `main` (`:48`), `EscenarioInicial` (`:194`), `ESCENARIO_INICIAL` (`:205`), `configurar_escena` (`:207`), `spawn_enemigo_actual` (`:236`), `spawn_enemigo_con_ventaja` (`:283`) | 14 — [batería main](../tests/bateria-tests-main.md) |

Dependencias entre módulos (sentido «depende de»): todos los módulos de juego
(`game_systems`, `combat_system`, `render_system`, `environment_system`,
`pathfinding_system`, `ai_system`, `ui_system`, `save_system`, `vfx_system`,
`battle_end_system`) dependen de `hex_grid`; los de lógica además dependen de
`game_systems` (posiciones, cola, tablero) y de `environment_system` (su
`EntornoBatalla`); `render_system`, `save_system`, `ui_system` y
`battle_end_system` dependen de `combat_system` (rasgos, XP, elevación);
`main.rs` depende de todos. `pathfinding_system` y `map_generator` solo tocan
`hex_grid` y `environment_system`. `hex_grid` no depende de nadie (solo
`bevy::math::Vec2`).

## Qué registra `main.rs`

- **Plugins**: `DefaultPlugins` con ventana 1280×720 («Proyecto Hex-tactics») y
  `LogPlugin` explícito (`Level::INFO`, filtro `warn,wgpu=error,bevy_render=warn,hex_tactics=info`;
  `main.rs:54-69`). `RUST_LOG` anula ese filtro si se define.
- **7 recursos**: `TesoreriaJugador`, `ColaIniciativa`, `TableroTactico`,
  `EntornoBatalla`, `DatosCampana`, `HexagonHoverActual` y `TemporizadorIA`
  (`main.rs:70-76`), la **máquina de estados** `init_state::<EstadoPartida>()`
  (`:77`, doc 027) y la **flag anti-revictoria** `PreparandoSiguienteMapa`
  (`:78`, doc 028/plan 092). `CasillaBajoCursor` **no** se registra: quedó muerto cuando el
  007 cambió el picking a mensajes (deuda 8 del mapa).
- **9 mensajes**: `EventoGuardarCampana`, `EventoCargarCampana`, `EventoAtaque`,
  `EventoUnidadEliminada`, `EventoOrdenMovimiento`, `EventoFinTurno`,
  `EventoFinRondaGlobal`, `EventoSubidaNivel` y `EventoTextoFlotante`
  (`main.rs:79-87`).
- **Startup** (cadena, en este orden): `configurar_escena → dibujar_tablero_inicial
  → desplegar_desde_reserva → calcular_linea_de_tiempo → configurar_hud_tactico`
  (`main.rs:88-98`).
- **Update** (26 sistemas en tres tuplas + una suelta): el **núcleo** de 16
  (`detectar_clic_tablero`, `detectar_input_fin_turno`, `gestionar_avance_turno`,
  `sistema_movimiento_tactico`, `sistema_economia_ronda`, `procesar_combate`,
  `limpiar_cola_iniciativa.after(procesar_combate)`, `gestionar_bajas.after(...)`,
  `sincronizar_visuales_unidades.after(gestionar_bajas)`, `actualizar_indicadores_rango`,
  `actualizar_previsualizacion_ruta`, `actualizar_entorno_ronda`,
  `agregar_barras_vida_unidades`, `actualizar_barras_vida`, `verificar_fin_batalla`,
  `procesar_siguiente_batalla`) en `main.rs:107-130`; el grupo de **persistencia, HUD,
  IA y cámara** de 7 (`detectar_input_guardado`, `sistema_guardar_campana`,
  `sistema_cargar_campana`, `actualizar_hud_tactico`, `procesar_turno_ia`,
  `mover_camara_teclado`, `zoom_camara_raton`) en `:137-148`; el par de **vfx** de 2
  (`generar_textos_flotantes`, `animar_textos_flotantes.after(...)`) en `:151-157`; y
  `procesar_subida_nivel.after(procesar_combate)` suelto en `:160`. Siete puertas
  `run_if(in_state(...))` congelan el tablero fuera de `EnCombate` (y
  `procesar_siguiente_batalla` solo corre bajo `Victoria`); el F5/F9 responde
  también en Victoria/Derrota a propósito.
- **OnEnter/OnExit**: `mostrar_cartel_resultado` al entrar en `Victoria`/`Derrota`
  (`main.rs:164-165`); al salir de `Victoria`, cadena estricta de cinco
  (`limpiar_cartel_resultado → limpiar_y_preparar_siguiente_mapa →
  dibujar_tablero_inicial → desplegar_reserva_en_tablero → calcular_linea_de_tiempo`,
  `:166-179`, doc 028/plan 092 — reserva descansada + mapa nuevo redeplegado **solo
  en memoria**; la oleada enemiga escalada es doc 030) y `limpiar_cartel_resultado`
  al salir de `Derrota` (`:180`).

La escena nace con cámara y **enemigo según `ESCENARIO_INICIAL`** (`:205`,
enum `:194`): `Actual` spawna al enemigo del doc 010 en `(1,0)` (50 HP, velocidad
12, distancia, llanura) y `IaConVentaja` al «capitán emboscado» (65 HP, velocidad
16, 20/7 `[Cabelleria]`, montaña) — `configurar_escena` (`:207`) con sus dos
spawners (`:236`, `:283`). Las **tropas del jugador** no las spawnea ese sistema
(plan 066): las trae la **reserva** — `desplegar_desde_reserva`
(`save_system.rs:207`) lee el RON guardado y delega en el núcleo solo-memoria
`desplegar_reserva_en_tablero` (`:234`, split del plan 092), que crea la escuadra
base si no hay veteranos (Comandante héroe 100/15/25/10 + Arquero Recluta
60/10/15/5, 50 de oro) y las despliega en `(0,1)`, `(0,2)` y `(-1,2)` con la
fatiga aplicada (−2 de velocidad si `fatiga > 0`) y la elevación mandada por el
terreno.

## El bucle de un fotograma

![Bucle de sesión](assets/01-panorama-general/bucle-sesion.svg)

Cuatro carriles en `Update` (todos bajo la puerta `EnCombate` salvo los que se
indican), más los canales aparte:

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
4. **Visuals**: `sincronizar_visuales_unidades`, `actualizar_indicadores_rango`,
   `actualizar_previsualizacion_ruta` y las dos barras de vida reaccionan a
   `Changed<…>` — y los indicadores también al cambio de `EntornoBatalla`: cuando
   cae la noche redibujan los anillos recortados (página
   [05](05-render-y-picking.md)).

Canales aparte del bucle: **guardado** F5/F9 (`detectar_input_guardado` + los dos
sistemas de save, vivos también fuera de `EnCombate`), **IA** enemiga
(`procesar_turno_ia`, congelada con el tablero), **cámara** (WASD + zoom, sin
puerta) y **fin de batalla** (`verificar_fin_batalla` observa las bajas y pasa a
`Victoria`/`Derrota`; el cartel se pinta en `OnEnter` y el F9 del cartel de
derrota devuelve a `EnCombate` desde `sistema_cargar_campana`, doc 027).

## Deudas conocidas (no arregladas aquí)

- El orden fino de los 26 sistemas de `Update` está **mayormente** sin fijar: solo
  las cadenas `.after()` del combate, los vfx y la subida de nivel, más las siete
  puertas de estado (deuda 2 del mapa).
- `CasillaBajoCursor` y `EstadoGuardia` existen pero nadie los lee ni escribe
  (deudas 7 y 8 del mapa).
- Dos cámaras: `detectar_clic_tablero` sale por `Err` (deuda 9; el minimapa del
  doc 044 lo convertiría en bug).
- `EventoSubidaNivel` nace sin lector de juego (deuda 15, cierre parcial: el canal
  de vfx ya lo emite pero nadie lo consume) y el HUD cubre el 100 % de la ventana
  y se come los clics del tablero (deuda 16).
- El nombre del fichero de guardado es `campana_guardad.ron` (sub-deuda de la 14;
  decisión humana pendiente, plan 065).

Todas viven con su explicación en la [sección 7 del mapa de arquitectura](../arquitectura/readme.md).