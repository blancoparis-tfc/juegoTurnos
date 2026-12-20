# 01 — Panorama general

Qué hay hoy dentro del crate `hex_tactics`: sus 15 módulos, qué registra `main.rs`
y cómo viaja un fotograma de `Update` de la ventana a las reglas y de vuelta a la
pantalla. Las líneas citadas son de la fotografía 2026-12-20; el inventario
oficial con escritores/lectores y deudas vive en
[`doc/arquitectura/`](../arquitectura/readme.md).

![Mapa de módulos](assets/01-panorama-general/mapa-modulos.svg)

## Los 15 módulos

| Archivo | Rol | Piezas principales | Tests |
|---|---|---|---|
| `src/hex_grid.rs` | Matemática pura: rejilla cúbica, distancia, vecinos, el disco de rango y las dos vías píxel ↔ casilla. No conoce el ECS | `HexCoord` (`:21`), `new` (`:43`), `distancia_a` (`:51`), `obtener_vecino` (`:60`), `obtener_todos_los_vecinos` (`:68`), `VECINOS_DIRECCIONALES` (`:75`), `a_pixel` (`:97`), `desde_pixel` (`:126`), `redondeo_cubico` (`:156`), `obtener_casillas_en_rango` (`:185`), `impl Add` (`:215`), `TipoTerreno` (`:240`) | 37 — [batería hex-grid](../tests/bateria-tests-hex-grid.md) |
| `src/game_systems.rs` | Reglas del juego: turnos, movimiento (A*), economía, oleada enemiga y despliegue | Componentes `Unidad`…`EstadoGuardia` (`:19`–`:47`), recursos `TesoreriaJugador`/`ColaIniciativa`/`TableroTactico` (`:56`–`:69`), 3 mensajes (`:74`–`:84`) y 8 sistemas + el helper `generar_oleada_enemiga` (`:94`, `:147`, `:307`, `:346`, `:358`, `:401`, `:602`, `:629`, helper `:444`) | 51 — [batería game-systems](../tests/bateria-tests-game-systems.md) |
| `src/environment_system.rs` | Estado ambiental y sus modificadores: día/noche, clima, alcance efectivo y bonos de terreno | `MomentoDia` (`:9`), `ClimaActual` (`:16`), `EntornoBatalla` (`:24`), `calcular_rango_efectivo` (`:46`), `multiplicador_dano_distancia` (`:61`), `obtener_bono_defensa_terreno` (`:71`), `actualizar_entorno_ronda` (`:87`) | 17 — [batería environment-system](../tests/bateria-tests-environment-system.md) |
| `src/combat_system.rs` | Combate: triángulo de rasgos (4, con `Anticaballeria`), altura, flanqueo, contraataques, XP, subida de nivel y bajas | `RasgoCombate` (`:19`), `PerfilCombate` (`:30`), `Experiencia` (`:41`), `Elevacion` (`:50`), mensajes (`:79`, `:89`, `:96`), `procesar_combate` (`:111`), `gestionar_bajas` (`:324`), `procesar_subida_nivel` (`:338`), `evaluar_desbloqueo_rasgos` (`:407`) | 55 — [batería combate](../tests/bateria-tests-combat-system.md) |
| `src/render_system.rs` | Capa visual: dibuja el tablero, espeja posiciones, detecta el clic, previsualiza la ruta y pinta las barras de vida | `RADIO_HEXAGONO` (`:24`), `CasillaVisual` (`:30`), `IndicadorRango` (`:33`), `IndicadorRuta` (`:37`), `BarraVidaRelleno` (`:45`), `CasillaBajoCursor` (`:55`, muerto), `HexagonHoverActual` (`:60`), 7 sistemas (`:76`, `:143`, `:177`, `:205`, `:324`, `:436`, `:493`) | 62 — [batería render](../tests/bateria-tests-render-system.md) |
| `src/pathfinding_system.rs` | A* con coste por terreno y clima | `obtener_coste_movimiento` (`:9`), `calcular_ruta_hexagonal` (`:29`) | 18 — [batería pathfinding](../tests/bateria-tests-pathfinding-system.md) |
| `src/map_generator.rs` | Mapa procedural por semilla: disco radio 4, biomas y zonas de despliegue seguras | `generar_mapa_procedural` (`:8`) | 5 — [batería map-generator](../tests/bateria-tests-map-generator.md) |
| `src/ai_system.rs` | IA enemiga por prioridades con reloj de reflexión | `TemporizadorIA` (`:21`), `procesar_turno_ia` (`:52`) | 23 — [batería ia-system](../tests/bateria-tests-ai-system.md) |
| `src/camera_system.rs` | Cámara: paneo WASD/flechas y zoom con rueda | `VELOCIDAD_CAMARA` (`:5`), `ZOOM_MINIMO`/`ZOOM_MAXIMO` (`:8`/`:9`), `mover_camara_teclado` (`:16`), `zoom_camara_raton` (`:74`) | 19 — [batería camera-system](../tests/bateria-tests-camera-system.md) |
| `src/ui_system.rs` | HUD táctico: entorno, unidad activa y ayuda | `TextoInfoEntorno` (`:11`), `TextoInfoUnidad` (`:14`), `configurar_hud_tactico` (`:21`), `actualizar_hud_tactico` (`:88`) | 8 — [batería ui-system](../tests/bateria-tests-ui-system.md) |
| `src/save_system.rs` | Persistencia RON (F5/F9), reserva de veteranos con reclutas de la tienda, despliegue del tablero y su núcleo solo-memoria para la cadena de victoria | `RUTA_GUARDADO` (`:16`), `VeteranoGuardado` (`:22`, con `recluta`), `DatosCampana` (`:45`), mensajes (`:56`, `:59`), `detectar_input_guardado` (`:71`, el F9 se corta en `Victoria`), `reserva_de_supervivientes` (`:94`), `sistema_guardar_campana` (`:137`, fusiona reclutas), `sistema_cargar_campana` (`:190`), `desplegar_reserva_en_tablero` (`:238`, 5 zonas y consume la reserva) | 17 — [batería save-system](../tests/bateria-tests-save-system.md) |
| `src/vfx_system.rs` | Números flotantes: canal desacoplado `EventoTextoFlotante` | `EventoTextoFlotante` (`:11`), `TextoFlotanteAnimado` (`:20`), `generar_textos_flotantes` (`:30`), `animar_textos_flotantes` (`:59`) | 11 — [batería vfx-system](../tests/bateria-tests-vfx-system.md) |
| `src/battle_end_system.rs` | Fin de batalla: estados de partida, cartel de resultado (en victoria, menú de la tienda), siguiente batalla y reset del mapa con fusión de reclutas (doc 028/029/030) | `EstadoPartida` (`:16`), `CartelFinBatalla` (`:24`), `PreparandoSiguienteMapa` (`:32`), `verificar_fin_batalla` (`:40`), `mostrar_cartel_resultado` (`:107`), `limpiar_cartel_resultado` (`:179`), `procesar_siguiente_batalla` (`:191`), `limpiar_y_preparar_siguiente_mapa` (`:208`) | 19 — [batería battle-end](../tests/bateria-tests-battle-end-system.md) |
| `src/shop_system.rs` | La tienda de campaña entre batallas (doc 029): [1]/[2] reclutan y [3] cura, solo bajo `Victoria` | `MAX_UNIDADES_EJERCITO` (`:9`), `procesar_tienda_victoria` (`:37`) | 12 — [batería shop-system](../tests/bateria-tests-shop-system.md) |
| `src/main.rs` | Ensamblado del `App`: plugins, recursos, estado, mensajes, schedules y escena | `main` (`:50`), `EscenarioInicial` (`:200`), `ESCENARIO_INICIAL` (`:212`), `configurar_escena` (`:214`), `spawn_unidades_del_escenario` (`:229`), `spawn_enemigo_con_ventaja` (`:248`) | 14 — [batería main](../tests/bateria-tests-main.md) |

Dependencias entre módulos (sentido «depende de»): todos los módulos de juego
(`game_systems`, `combat_system`, `render_system`, `environment_system`,
`pathfinding_system`, `ai_system`, `ui_system`, `save_system`, `vfx_system`,
`battle_end_system`) dependen de `hex_grid`; los de lógica además dependen de
`game_systems` (posiciones, cola, tablero) y de `environment_system` (su
`EntornoBatalla`); `render_system`, `save_system`, `ui_system` y
`battle_end_system` dependen de `combat_system` (rasgos, XP, elevación);
`shop_system` (el único que no toca `hex_grid` directamente) depende de
`game_systems`, `combat_system` y `save_system` (la reserva y su `EventoGuardarCampana`);
`main.rs` depende de todos. `pathfinding_system` y `map_generator` solo tocan
`hex_grid` y `environment_system`. `hex_grid` no depende de nadie (solo
`bevy::math::Vec2`).

## Qué registra `main.rs`

- **Plugins**: `DefaultPlugins` con ventana 1280×720 («Proyecto Hex-tactics») y
  `LogPlugin` explícito (`Level::INFO`, filtro `warn,wgpu=error,bevy_render=warn,hex_tactics=info`;
  `main.rs:56-71`). `RUST_LOG` anula ese filtro si se define.
- **8 recursos** (`init_resource` ×8): `TesoreriaJugador`, `ColaIniciativa`, `TableroTactico`,
  `EntornoBatalla`, `DatosCampana`, `HexagonHoverActual` y `TemporizadorIA`
  (`main.rs:72-78`), la **máquina de estados** `init_state::<EstadoPartida>()`
  (`:79`, doc 027) y la **flag anti-revictoria** `PreparandoSiguienteMapa`
  (`:80`, doc 028/plan 092). `CasillaBajoCursor` **no** se registra: quedó muerto cuando el
  007 cambió el picking a mensajes (deuda 8 del mapa).
- **9 mensajes**: `EventoGuardarCampana`, `EventoCargarCampana`, `EventoAtaque`,
  `EventoUnidadEliminada`, `EventoOrdenMovimiento`, `EventoFinTurno`,
  `EventoFinRondaGlobal`, `EventoSubidaNivel` y `EventoTextoFlotante`
  (`main.rs:81-89`).
- **Startup** (cadena, en este orden): `configurar_escena → dibujar_tablero_inicial
  → desplegar_desde_reserva → calcular_linea_de_tiempo → configurar_hud_tactico`
  (`main.rs:90-100`).
- **Update** (27 sistemas en tres tuplas + una suelta): el **núcleo** de 16
  (`detectar_clic_tablero`, `detectar_input_fin_turno`, `gestionar_avance_turno`,
  `sistema_movimiento_tactico`, `sistema_economia_ronda`, `procesar_combate`,
  `limpiar_cola_iniciativa.after(procesar_combate)`, `gestionar_bajas.after(...)`,
  `sincronizar_visuales_unidades.after(gestionar_bajas)`, `actualizar_indicadores_rango`,
  `actualizar_previsualizacion_ruta`, `actualizar_entorno_ronda`,
  `agregar_barras_vida_unidades`, `actualizar_barras_vida`, `verificar_fin_batalla`,
  `procesar_siguiente_batalla`) en `main.rs:109-132`; el grupo de **persistencia, HUD,
  IA, cámara y tienda** de 8 (`detectar_input_guardado`, `sistema_guardar_campana`,
  `sistema_cargar_campana`, `actualizar_hud_tactico`, `procesar_turno_ia`,
  `mover_camara_teclado`, `zoom_camara_raton`,
  `procesar_tienda_victoria.run_if(in_state(Victoria))` en `:151`) en `:141-153`; el par de
  **vfx** de 2 (`generar_textos_flotantes`, `animar_textos_flotantes.after(...)`) en
  `:156-162`; y `procesar_subida_nivel.after(procesar_combate)` suelto en `:165`. Ocho
  puertas `run_if(in_state(...))`: seis sistemas del tablero (incluida la IA) se
  congelan fuera de `EnCombate` y `procesar_siguiente_batalla` y `procesar_tienda_victoria`
  solo corren bajo `Victoria` (doc 027, plan 093); el F5 responde también en
  Victoria/Derrota a propósito y el **F9 se corta dentro de `detectar_input_guardado`**
  en `Victoria` (doc 029).
- **OnEnter/OnExit**: `mostrar_cartel_resultado` al entrar en `Victoria`/`Derrota`
  (`main.rs:169-170`; en victoria el cartel es el **menú de la tienda**, doc 029);
  al salir de `Victoria`, cadena estricta de seis
  (`limpiar_cartel_resultado → limpiar_y_preparar_siguiente_mapa →
  dibujar_tablero_inicial → generar_oleada_mapa_nuevo → desplegar_reserva_en_tablero →
  calcular_linea_de_tiempo`, `:171-185`, doc 028/plan 092 — reserva descansada
  **con los reclutas fundidos detrás** + mapa nuevo redeplegado **solo en memoria y
  consumiendo la reserva**, plan 093 — y la **oleada enemiga escalada** del doc 030,
  plan 094: `generar_oleada_mapa_nuevo` spawnea orco/trasgo/esqueleto/caudillo según
  el nivel para que la campaña no se estaque desde el mapa 2) y `limpiar_cartel_resultado`
  al salir de `Derrota` (`:186`).

La escena nace con cámara y —según `ESCENARIO_INICIAL` (`:212`, enum `:200`)—
**sin enemigos propios**: `Actual` (la campaña) deja el enemigo a la oleada
escalada del doc 030 y `IaConVentaja` spawna al «capitán emboscado» (65 HP,
velocidad 16, 20/7 `[Cabelleria]`, montaña) — `configurar_escena` (`:214`)
despacha con `spawn_unidades_del_escenario` (`:229`). Las **tropas del jugador**
no las spawnea ese sistema (plan 066): las trae la **reserva** —
`desplegar_desde_reserva` (`game_systems.rs:602`, muda desde `save_system.rs` en
el plan 094) lee el RON guardado, **spawnea la oleada** con el helper
`generar_oleada_enemiga` (`:444`) y delega en el núcleo solo-memoria
`desplegar_reserva_en_tablero` (`save_system.rs:238`, split del plan 092), que
crea la escuadra base si no hay veteranos (Comandante héroe 100/15/25/10 +
Arquero Recluta 60/10/15/5, 50 de oro) y las despliega en las **5 zonas**
`(0,1)`, `(0,2)`, `(-1,2)`, `(1,1)` y `(-2,2)` — tope `MAX_UNIDADES_EJERCITO`
del doc 029, plan 093— con la fatiga aplicada (−2 de velocidad si `fatiga > 0`),
la elevación mandada por el terreno y **consumiendo** la reserva (el sobrante
espera con traza ⚠️).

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
   desde el plan 046 y está verificada end-to-end por el test
   `el_orco_de_la_oleada_muere_en_cinco_golpes` (planes 047/049, readaptado en
   el 078 y en el 094: los 85 HP del orco de la oleada caen con 19 de daño por
   golpe —25 − 6—, incluida la purga de la cola).
4. **Visuals**: `sincronizar_visuales_unidades`, `actualizar_indicadores_rango`,
   `actualizar_previsualizacion_ruta` y las dos barras de vida reaccionan a
   `Changed<…>` — y los indicadores también al cambio de `EntornoBatalla`: cuando
   cae la noche redibujan los anillos recortados (página
   [05](05-render-y-picking.md)).

Canales aparte del bucle: **guardado** F5/F9 (`detectar_input_guardado` + los dos
sistemas de save, vivos también fuera de `EnCombate`; el **F9 se corta en
`Victoria`** desde el plan 093 para no pisar la tienda con un carga), **IA** enemiga
(`procesar_turno_ia`, congelada con el tablero), **cámara** (WASD + zoom, sin
puerta), **fin de batalla** (`verificar_fin_batalla` observa las bajas y pasa a
`Victoria`/`Derrota`; el cartel se pinta en `OnEnter` —en victoria es el menú de la
tienda— y el F9 del cartel de derrota devuelve a `EnCombate` desde
`sistema_cargar_campana`, doc 027) y **tienda de campaña**
(`procesar_tienda_victoria`, solo en `Victoria`: [1] Soldado 60 Oro, [2] Arquero
80 Oro, [3] Raciones 40 Oro; doc 029, plan 093).

## Deudas conocidas (no arregladas aquí)

- El orden fino de los 27 sistemas de `Update` está **mayormente** sin fijar: solo
  las cadenas `.after()` del combate, los vfx y la subida de nivel, más las ocho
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