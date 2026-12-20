# Mapa de arquitectura ECS — componentes, recursos y mensajes

> **Fotografía del código tomada el 2026-12-21** (plan 098: 382 tests en verde). Desde la
> fotografía anterior (plan 094, 368 tests) el cambio es la **habilidad especial del doc 031**:
> se cierra la WIP de `skill_system.rs` y nace `procesar_habilidad_especial`
> (`skill_system.rs:34`), registrada en la tupla núcleo de `Update` **tras `procesar_combate` y
> antes del pipeline de muerte** (`.before(gestionar_bajas)`, `.before(limpiar_cola_iniciativa)`,
> `.before(procesar_subida_nivel)`, bajo `run_if(EnCombate)`): la tecla H gasta 2 PA y bifurca por
> rasgo — **Distancia → Flecha Perforante** (daño puro `dano_base + 12` ignorando defensa y terreno
> al enemigo vivo **más cercano** dentro de `calcular_rango_efectivo`, empate por menos vida; en la
> baja emite `EventoUnidadEliminada` y da **+50 XP** a la activa, golpe de gracia sin el +10 base) o
> **Infantería → Vendaje de Campo** (+25 PV con tope en `vida_maxima` a la propia activa y a los
> aliados a distancia ≤ 1). La WIP traía dos fallos que el plan 098 corrige: la selección de
> objetivo comparaba **solo la vida** (ahora la tupla `(distancia, vida)`) y la baja dejaba un
> **zombi de 0 PV** que bloqueaba la victoria (ahora dispara el pipeline de muerte a mano). Batería
> propia: 14 tests. Antes, el plan 094 cerró la **oleada enemiga del doc 030**:
> nace el helper `generar_oleada_enemiga` (`game_systems.rs:444`), que spawnea la oleada
> escalada por nivel de mapa de la campaña — orco `(2,−3)` y trasgo `(1,−3)` siempre,
> esqueleto `(3,−3)` desde nivel 2 y caudillo blindado `(0,−2)` desde nivel 3, con +15 PV /
> +3 daño / +1 def por nivel (GDD 05) y el bundle visual y económico completo (malla circular
> roja compartida + `Transform` z=10 + `Elevacion::Llanura` + `Experiencia::default()` +
> `EconomiaUnidad`); `desplegar_desde_reserva` **se mueve** de `save_system.rs` a
> `game_systems.rs` y spawnea la oleada antes de desplegar la reserva, y el nuevo sistema
> `generar_oleada_mapa_nuevo` (`game_systems.rs:629`) entra en la cadena `OnExit(Victoria)`
> (ahora **6 sistemas**): la campaña ya no se estanca desde el mapa 2. Además
> `zonas_despliegue_seguras` de `render_system.rs` se alinea con las **9 coordenadas del GDD 01**
> (5 aliadas + 4 enemigas) y el enemigo de prueba del doc 010 (`spawn_enemigo_actual`) queda
> **retirado** — el escenario `IaConVentaja` se conserva. Antes, el plan 093 cerró la **tienda
> de campaña del doc 029**: nace `procesar_tienda_victoria` (`shop_system.rs`, Update bajo
> `run_if(Victoria)`) — el menú [1]/[2]/[3] del cartel de victoria recluta Soldado de Línea y
> Arquero Explorador (catálogo del doc 029) y cura con Raciones Médicas; los reclutas entran en
> `reserva_veteranos` con el discriminador `recluta: true`, que el guardado automático
> (`sistema_guardar_campana` **funde** supervivientes ++ reclutas) y el reset
> (`limpiar_y_preparar_siguiente_mapa` los deja **detrás** de los descansados) conservan;
> `desplegar_reserva_en_tablero` pasa a **5 zonas** y **consume** la reserva al desplegar; el F9
> se bloquea en `Victoria` (`detectar_input_guardado`). Antes, el plan 092 cerró el **reset y
> siguiente mapa del doc 028**: `limpiar_y_preparar_siguiente_mapa` (OnExit(Victoria)) guarda en
> la reserva los supervivientes **descansados** (+30 PV con tope y fatiga 0 vía
> `reserva_de_supervivientes`), despawnea el combate anterior, reinicia los recursos globales y
> levanta la flag `PreparandoSiguienteMapa` (anti-revictoria); la cadena `OnExit(Victoria)`
> redepliega con el núcleo solo-memoria `desplegar_reserva_en_tablero` para que el snapshot
> `.ron` de la victoria no pise la reserva curada. Antes, el plan 089 cerró el **fin de batalla
> del doc 027** (máquina de estados `EstadoPartida`, resolución reactiva
> `verificar_fin_batalla`, cartel de resultado y salto con ENTER) y el 088 la mitad reactiva de
> las barras de vida (doc 026 §2, deuda 17).
> La fuente de verdad es `src/`: este documento la
> describe con `archivo:línea`, y [AGENTS.md → «Mapa de arquitectura ECS»](../../AGENTS.md) obliga
> a actualizarlo **en el mismo commit** de cualquier cambio que lo afecte. Al final tienes el
> comando grep para comprobar que el mapa sigue fresco.

Aquí vive **todo lo que Bevy registra o podría registrar**: componentes, recursos, mensajes, los
sistemas que los leen/escriben y las relaciones entre ellos. No es teoría (eso está en
[`doc/conceptos/ecs/`](../conceptos/ecs/readme.md)) ni reglas de juego (eso está en el
[GDD](../gdd/readme.md)): es el inventario del crate.

![Mapa general de la arquitectura ECS](assets/readme/mapa-general.svg)

El mapa general se lee por forma (rectángulo = componente, píldora = recurso, óvalo azul =
mensaje, rombo = tipo puro) y por color de arista (verde sólido = la usa hoy; discontinua = la
traerá el paso indicado). El WIP del paso 007 ya conectó buena parte del grafo y el plan 041 cerró
el arranque: **`main.rs` registra los 38 sistemas propios (5 encadenados en `Startup` + 28 en
`Update` + 2 en los schedules `OnEnter`/`OnExit` de la máquina de estados + 3 del reset —
`limpiar_y_preparar_siguiente_mapa`, `generar_oleada_mapa_nuevo` y
`desplegar_reserva_en_tablero`; el `OnExit(Victoria)` encadena 6 sistemas reutilizando
`limpiar_cartel_resultado`, `dibujar_tablero_inicial` y `calcular_linea_de_tiempo`; la tienda de
campaña `procesar_tienda_victoria` es la 8.ª sistema de la tupla de persistencia/HUD/IA/cámara,
bajo `run_if(Victoria)`, y la habilidad especial `procesar_habilidad_especial` entra en la tupla
núcleo tras `procesar_combate` y antes del pipeline de muerte, plan 098)**, los 8 recursos propios vivos, los 9 mensajes y
`init_state::<EstadoPartida>()`** (el recurso muerto, `CasillaBajoCursor`, es deuda 8). El fin de
batalla del doc 027 queda **cableado** (plan 089), con él el reset del doc 028 (plan 092), la
tienda de campaña del doc 029 (plan 093), la **oleada enemiga del doc 030** (plan 094) y la
**habilidad especial del doc 031** (plan 098): la
resolución observa las bajas, el cartel se pinta y se limpia en las transiciones — el de victoria
es además el **menú de la tienda**—, ENTER/F9 devuelven a `EnCombate`, la salida de `Victoria`
despawnea el combate anterior, guarda a los supervivientes descansados (y conserva a los reclutas
comprados), redepliega en el mapa nuevo consumiendo la reserva **y spawnea su oleada escalada**
(`generar_oleada_mapa_nuevo`). Lo que sigue abierto es que `EventoSubidaNivel` nace sin lector
(deuda 15). Lo que falta, y algún fallo que eso arrastra, está listado en la sección 7.

---

## 1. Sistemas (los nodos del grafo)

| Sistema | Archivo:línea | Etapa objetivo | Parametros (firma real) | ¿Registrado en `main.rs`? | Tests |
|---|---|---|---|---|---|
| `configurar_escena` | `main.rs:214` | `Startup`, **primero de la cadena** | `Commands`, `ResMut<Assets<Mesh>>`, `ResMut<Assets<ColorMaterial>>` (spawnea `Camera2d` y despacha al enemigo inicial según `ESCENARIO_INICIAL` vía `spawn_unidades_del_escenario` (`main.rs:229`): `Actual` → **nada** — desde el plan 094 la oleada escalada del doc 030 aporta los enemigos y `spawn_enemigo_actual` del doc 010 queda retirado—, `IaConVentaja` → `spawn_enemigo_con_ventaja` (`main.rs:248`, el «capitán emboscado»: 65 HP, velocidad 16, 20/7 `[Caballeria]`, `Montana`, `Experiencia::default()`); **desde el plan 066 las tropas del jugador no las spawnea** — las trae la reserva) | ✓ Startup (plan 041) | [batería de `main`](../tests/bateria-tests-main.md) (14) |
| `dibujar_tablero_inicial` | `render_system.rs:76` | `Startup`, tras `configurar_escena` y antes del despliegue | `Commands`, `ResMut<Assets<Mesh>>`, `ResMut<Assets<ColorMaterial>>`, `ResMut<TableroTactico>`, `Res<DatosCampana>` (rellena el mapa **lógico** con el disco procedural radio 4 en la línea 100 — `generar_mapa_procedural` con semilla `(nivel_mapa_actual + 1) × 1042` y **9 zonas de despliegue seguras** del GDD 01 (5 aliadas + las 4 enemigas de la oleada del doc 030, plan 094) — y spawnea encima **61 losetas visuales** con material por bioma: una malla hexagonal compartida + 5 materiales de bioma; el despliegue lee este relleno para derivar la elevación) | ✓ Startup (plan 041, encadenado) | [batería de render](../tests/bateria-tests-render-system.md) bloque 1 (6) |
| `desplegar_desde_reserva` | `game_systems.rs:602` | `Startup`, tras `dibujar_tablero_inicial` y antes de `calcular_linea_de_tiempo` | `Commands`, `ResMut<Assets<Mesh>>`, `ResMut<Assets<ColorMaterial>>`, `ResMut<DatosCampana>`, `ResMut<TesoreriaJugador>`, `Res<TableroTactico>` (lee `campana_guardad.ron`, **spawnea la oleada escalada del doc 030** con el helper `generar_oleada_enemiga` (`game_systems.rs:444`) al nivel de la campaña y delega el despliegue en `desplegar_reserva_en_tablero` — split del plan 092: el `.ron` solo se toca aquí, no en la cadena de victoria; desde el plan 094 vive en `game_systems.rs`: el despliegue pertenece a la lógica de juego, no a la persistencia) | ✓ Startup (plan 066, encadenado; movido a `game_systems.rs` y con oleada, plan 094) | [batería de `save_system`](../tests/bateria-tests-save-system.md) bloque 4 (5 de sus 6 tests) + [batería de `main`](../tests/bateria-tests-main.md) (cadena real) |
| `generar_oleada_mapa_nuevo` | `game_systems.rs:629` | `OnExit(Victoria)`, **4.º eslabón** de la cadena de reset (doc 030, plan 094) | `Commands`, `Res<DatosCampana>`, `ResMut<Assets<Mesh>>`, `ResMut<Assets<ColorMaterial>>` (llama al helper `generar_oleada_enemiga` (`game_systems.rs:444`) con `campana.nivel_mapa_actual`: sin él la campaña se estanca desde el mapa 2 — `verificar_fin_batalla` solo se dispara con `RemovedComponents<Unidad>` y un tablero sin enemigos no ofrece combate que ganar) | ✓ OnExit(Victoria) (plan 094, encadenado) | [batería de `game_systems`](../tests/bateria-tests-game-systems.md) bloque 11 (5, del helper) + [batería de `battle_end_system`](../tests/bateria-tests-battle-end-system.md) bloque 5 (la cadena) + [batería de `main`](../tests/bateria-tests-main.md) (escena real) |
| `desplegar_reserva_en_tablero` | `save_system.rs:238` | `OnExit(Victoria)`, **5.º eslabón** de la cadena de reset (doc 028, plan 092) | `Commands`, `ResMut<Assets<Mesh>>`, `ResMut<Assets<ColorMaterial>>`, `ResMut<DatosCampana>`, `ResMut<TesoreriaJugador>`, `Res<TableroTactico>` (**núcleo solo-memoria** del despliegue: reserva vacía → escuadra base con oro 50; despliega en las **5 zonas** `(0,1)`, `(0,2)`, `(-1,2)`, `(1,1)`, `(-2,2)` — tope `MAX_UNIDADES_EJERCITO` del doc 029, plan 093— con `velocidad_efectiva` (fatiga −2, suelo 1) y elevación del terreno, y **consume** la reserva (`take` + `drain(..desplegados)`; el sobrante espera con traza ⚠️); **no lee disco** — así el snapshot `.ron` de la victoria, escrito sin curación, no pisa la reserva descansada que acaba de construir `limpiar_y_preparar_siguiente_mapa`) | ✓ OnExit(Victoria) (plan 092, encadenado; consumo de reserva y 5.ª zona, plan 093) | regresión de memoria-vs-disco en la [batería de `save_system`](../tests/bateria-tests-save-system.md) bloque 4 + cadena end-to-end en la [batería de `battle_end_system`](../tests/bateria-tests-battle-end-system.md) bloque 5 + end-to-end compra→despliegue en la [batería de `shop_system`](../tests/bateria-tests-shop-system.md) |
| `sincronizar_visuales_unidades` | `render_system.rs:143` | `Update` | `Query<(&PosicionHex, &mut Transform), (With<Unidad>, Changed<PosicionHex>)>` | ✓ Update | batería de render bloque 2 (4) |
| `detectar_clic_tablero` | `render_system.rs:177` | `Update`, **tras `TransformSystems::Propagate`** | `Res<ButtonInput<MouseButton>>`, `Query<&Window, With<PrimaryWindow>>`, `Query<(&Camera, &GlobalTransform)>`, `MessageWriter<EventoOrdenMovimiento>` (desde el 007; antes `ResMut<CasillaBajoCursor>`) | ✓ Update con `run_if(EnCombate)` (plan 089; sin orden explícito: ver deuda 2) | batería de render bloque 3 (8, espía `OrdenesCapturadas`) |
| `actualizar_indicadores_rango` | `render_system.rs:205` | `Update` | `Commands`, `ResMut<Assets<Mesh>>`, `ResMut<Assets<ColorMaterial>>`, `Query<Entity, With<IndicadorRango>>`, `Query<(Entity, &PosicionHex, &PuntosAccion, &PerfilCombate), With<Unidad>>`, `Query<Entity, (With<Unidad>, Or<(Changed<PosicionHex>, Changed<PuntosAccion>)>)>`, `Res<ColaIniciativa>`, `Res<TableroTactico>`, `Res<EntornoBatalla>` (puertas: cola con activa → PA ≥ 1 → hubo cambios **o cambió el entorno** (plan 062); dos bucles sobre casillas existentes: cian en vecinos vacíos (radio 1), rojo en enemigos del disco `calcular_rango_efectivo(rango_ataque)` — alcance efectivo, plan 063; doc 013 §4; aliado sin anillo) | ✓ Update (plan 037) | batería de render bloque 4 (6), 4.b (4, plan 045), 4.c (3, plan 057) y 4.d (planes 062/063) |
| `actualizar_previsualizacion_ruta` | `render_system.rs:324` | `Update` | `Commands`, `ResMut<Assets<Mesh>>`, `ResMut<Assets<ColorMaterial>>`, `Query<&Window>`, `Query<(&Camera, &GlobalTransform)>`, `ResMut<HexagonHoverActual>`, `Query<Entity, With<IndicadorRuta>>`, `Query<(Entity, &PosicionHex, &PuntosAccion, &PerfilCombate)>`, `Res<ColaIniciativa>`, `Res<TableroTactico>`, `Res<EntornoBatalla>` (puertas: ventana → cursor → cámara → hover dentro del tablero → despawn de los `IndicadorRuta` viejos → cola con activa → activa con componentes → bando jugador → destino ≠ propia casilla; traza `calcular_ruta_hexagonal` esquivando ocupadas y pinta un círculo por paso en Z=6 — verde `srgba(0.2, 0.95, 0.45, 0.80)` si `pa ≥ coste`, naranja `srgba(0.95, 0.55, 0.15, 0.70)` si no; early-return si el hover no cambió y la cola no — WIP del plan 074, docs 020/021) | ✓ Update (plan 074) | batería de render bloque 5 (12, plan 074) |
| `agregar_barras_vida_unidades` | `render_system.rs:436` | `Update` (doc 026 §1) | `Commands`, `ResMut<Assets<Mesh>>`, `ResMut<Assets<ColorMaterial>>`, `Query<(Entity, &Estadisticas), Added<Unidad>>` (a cada ficha **recién spawnada** le engancha su barra de vida como **hijas**: fondo oscuro `srgba(0.1, 0.1, 0.1, 0.85)` en Z=1 y relleno en Z=2, ambas de ancho `1.1 × RADIO_HEXAGONO` = 55 y alto 6 en Y = −0.58·RADIO; el relleno escala en X el porcentaje `vida_actual / vida_maxima` —guardas `.max(1)` y `clamp(0.0, 1.0)`— y se desplaza para quedar anclado a la izquierda; el color lo fija el semáforo de `obtener_color_salud` (>50 % verde, >25 % amarillo, resto rojo); **una sola malla compartida** para todas las barras; salida temprana si no hay fichas nuevas) | ✓ Update (plan 087) | [batería de render](../tests/bateria-tests-render-system.md) bloque 6 (9, plan 087) |
| `actualizar_barras_vida` | `render_system.rs:493` | `Update` (doc 026 §2) | `Query<(&Estadisticas, &Children), (With<Unidad>, Changed<Estadisticas>)>`, `Query<(&mut Transform, &MeshMaterial2d<ColorMaterial>), With<BarraVidaRelleno>>`, `ResMut<Assets<ColorMaterial>>` (la mitad **reactiva** de la barra: al cambiar `Estadisticas` recalcula el porcentaje —mismas guardas `.max(1)` y `clamp(0.0, 1.0)`— y reescribe **solo el relleno** de la ficha: `scale.x` al porcentaje, `translation.x` al anclaje de la izquierda `−(ANCHO·(1−p))·0.5` y el color del material del semáforo de `obtener_color_salud`; el fondo queda intacto; los materiales del relleno son por unidad, la malla sigue siendo compartida) | ✓ Update (plan 088) | [batería de render](../tests/bateria-tests-render-system.md) bloque 7 (8, plan 088) |
| `calcular_linea_de_tiempo` | `game_systems.rs:94` | `Startup`, tras el despliegue de la reserva | `Query<(Entity, &Estadisticas), With<Unidad>>`, `ResMut<ColaIniciativa>` | ✓ Startup (plan 041, encadenado) | [batería de `game_systems`](../tests/bateria-tests-game-systems.md) bloque 1 (1) + [batería de `main`](../tests/bateria-tests-main.md) (integración) |
| `configurar_hud_tactico` | `ui_system.rs:21` | `Startup`, **último de la cadena** (tras `calcular_linea_de_tiempo`) | `Commands` (spawnea la raíz `Node` 100 %×100 % en columna con `SpaceBetween` y dos paneles con fondo: el superior lleva `TextoInfoEntorno` con «Cargando entorno...» (fuente 18, dorada `srgb(0.95,0.85,0.45)` sobre `srgba(0.08,0.10,0.14,0.85)`) y el inferior `TextoInfoUnidad` con «Esperando turno...» (fuente 16, ancho máx. 420); en Bevy 0.20 `Text` arrastra `Node` y `Node` arrastra `BackgroundColor` por require) | ✓ Startup (plan 069, encadenado) | [batería de `ui_system`](../tests/bateria-tests-ui-system.md) bloque 1 (1) |
| `sistema_movimiento_tactico` | `game_systems.rs:147` | `Update` | `MessageReader<EventoOrdenMovimiento>`, `MessageWriter<EventoAtaque>`, `Query<(Entity, &mut PosicionHex, &mut PuntosAccion, &PerfilCombate), With<Unidad>>`, `Res<ColaIniciativa>`, `Res<TableroTactico>`, `Res<EntornoBatalla>` (puertas: casilla existe → la activa tiene posición → desenlace por ocupante — CASO A enemigo: `distancia ≤ calcular_rango_efectivo(rango_ataque)` + PA ≥ 1 gasta 1 PA y emite `EventoAtaque` (plan 061); CASO B vacía: **ruta A* de un clic** `calcular_ruta_hexagonal` esquivando ocupadas (doc 020, plan 073): si `pa ≥ coste` salta al destino gastando el coste por terreno/clima (🧭), si no 🚫/⛔ sin mover; CASO C aliado: bloquea) | ✓ Update con `run_if(EnCombate)` (plan 089) | batería de `game_systems` bloques 2-3 (8), 6 (5), 8 (3), 9 (plan 061) y 10 (8, plan 073) |
| `sistema_economia_ronda` | `game_systems.rs:307` | `Update` (fin de ronda) | `MessageReader<EventoFinRondaGlobal>`, `Query<&EconomiaUnidad, With<Unidad>>`, `ResMut<TesoreriaJugador>`, `Query<&mut PuntosAccion, With<Unidad>>` | ✓ Update (plan 040) | batería de `game_systems` bloque 4 (4) |
| `detectar_input_fin_turno` | `game_systems.rs:346` | `Update`, **antes que `gestionar_avance_turno`** | `Res<ButtonInput<KeyCode>>`, `MessageWriter<EventoFinTurno>` | ✓ Update con `run_if(EnCombate)` (plan 089; plan 038) | batería de `game_systems` bloque 5 (2) |
| `gestionar_avance_turno` | `game_systems.rs:358` | `Update`, **tras `detectar_input_fin_turno`** | `MessageReader<EventoFinTurno>`, `MessageWriter<EventoFinRondaGlobal>`, `ResMut<ColaIniciativa>` | ✓ Update con `run_if(EnCombate)` (plan 089; plan 038) | batería de `game_systems` bloque 5 (5) |
| `limpiar_cola_iniciativa` | `game_systems.rs:401` | `Update`, **tras `procesar_combate` y antes que `gestionar_bajas`** | `MessageReader<EventoUnidadEliminada>`, `MessageWriter<EventoFinRondaGlobal>`, `ResMut<ColaIniciativa>` (retira a la víctima de `orden_unidades` y reajusta `indice_actual`: delante → `−1`; era la última/en su turno → 0 + `EventoFinRondaGlobal`; cola vacía → 0 y salida temprana; ajena a la cola → sin efecto) | ✓ Update (plan 049, doc 011) | batería de `game_systems` bloque 7 (5) + integración de escena real en [batería de `main`](../tests/bateria-tests-main.md) (planes 049 y 050) |
| `procesar_combate` | `combat_system.rs:111` | `Update`, **antes que `gestionar_bajas`** | `MessageReader<EventoAtaque>`, `MessageWriter<EventoUnidadEliminada>`, `MessageWriter<EventoTextoFlotante>` (escribe el «−X» rojo —con «¡FLANQUEO!» si lo hubo— sobre la casilla del defensor, doc 025), `Commands` (encola con `commands.queue` el contraataque del defensor supervivente: distancia 1, `es_contraataque: true`, daño ×0.75 y sin flanqueo — doc 012), `Query<(&PosicionHex, &PerfilCombate, &Elevacion), With<Unidad>>`, `Query<(&mut Estadisticas, &mut Experiencia), With<Unidad>>`, `Res<EntornoBatalla>` (lluvia ×0.80 al rasgo Distancia y bono plano de defensa por terreno del defensor — planes 060/063) | ✓ Update con `run_if(EnCombate)` (plan 089; sin encadenar: ver deuda 2) | [batería de combate](../tests/bateria-tests-combat-system.md) (27) + integración de escena real en [batería de `main`](../tests/bateria-tests-main.md) (plan 047) |
| `procesar_subida_nivel` | `combat_system.rs:338` | `Update`, **tras `procesar_combate`** (`.after`, plan 067: la subida resuelve en el mismo fotograma del golpe que dio la XP — GDD 04) | `Query<(Entity, &mut Experiencia, &mut Estadisticas, &mut PerfilCombate, &EconomiaUnidad, &PosicionHex), (With<Unidad>, Changed<Experiencia>)>`, `MessageWriter<EventoSubidaNivel>`, `MessageWriter<EventoTextoFlotante>` (escribe el «¡NIVEL n!» dorado sobre la casilla de la unidad, doc 025) (umbral `100 × (nivel + 1)` con excedente conservado; bucle `while` multi-nivel; bonos permanentes héroes `(15, 4, 2)` / regulares `(10, 3, 1)`; curación «adrenalina» `+bono_vida + 10` topada en `vida_maxima`; traza 🎉 y un evento por nivel; y por cada nivel pasado llama a `evaluar_desbloqueo_rasgos`: hito 2 segunda especialización, hito 4 maestro de héroe — doc 018, plan 068) | ✓ Update (`.after(procesar_combate)`, plan 067) | [batería de combate](../tests/bateria-tests-combat-system.md) bloques 7 (6) y 8 (7, plan 068) + integración de escena real en [batería de `main`](../tests/bateria-tests-main.md) (plan 067) |
| `procesar_habilidad_especial` | `skill_system.rs:34` | `Update`, **tras `procesar_combate` y antes del pipeline de muerte** (`.before(gestionar_bajas, limpiar_cola_iniciativa, procesar_subida_nivel)`, doc 031 / plan 098) | `Res<ButtonInput<KeyCode>>`, `Res<ColaIniciativa>`, `Res<EntornoBatalla>`, `Query<(Entity, &PosicionHex, &mut Estadisticas, &mut PuntosAccion, &PerfilCombate), With<Unidad>>`, `Query<&mut Experiencia, With<Unidad>>`, `MessageWriter<EventoTextoFlotante>`, `MessageWriter<EventoUnidadEliminada>` (cuatro puertas: `H` en el fotograma de la pulsación → cola no vacía → activa existe y es humana (`get()` fantasma-seguro + `bando_jugador`) → PA ≥ 2, la única que avisa (VFX naranja «¡Sin PA suficientes!»); bifurcación por rasgo — **Distancia → Flecha Perforante**: el enemigo vivo **más cercano** dentro de `calcular_rango_efectivo(rango_ataque)` (empate: menos vida), daño puro `dano_base + 12` ignorando defensa y terreno, y si la vida cae a ≤ 0 emite `EventoUnidadEliminada` + 50 XP a la activa (golpe de gracia, sin el +10 base); **Infantería → Vendaje de Campo**: +25 PV con tope en `vida_maxima` a la propia activa y a los aliados a distancia ≤ 1, un VFX verde por unidad que recupera) | ✓ Update con `run_if(EnCombate)` (plan 098) | [batería de `skill_system`](../tests/bateria-tests-skill-system.md) (14) |
| `verificar_fin_batalla` | `battle_end_system.rs:40` | `Update` (doc 027 §2) | `RemovedComponents<Unidad>`, `Query<&PerfilCombate, With<Unidad>>`, `ResMut<NextState<EstadoPartida>>`, `ResMut<TesoreriaJugador>`, `ResMut<DatosCampana>`, `ResMut<PreparandoSiguienteMapa>`, `MessageWriter<EventoGuardarCampana>` (puerta reactiva: flag `PreparandoSiguienteMapa` en alto → se consume y **se salta la evaluación** (el despawn de la limpieza del doc 028 no es una nueva victoria); `bajas.is_empty()` → salida; conteo de vivos por `bando_jugador` — **aliados 0** → `NextState(Derrota)` + 💀 sin premio; **enemigos 0** → +100 de oro a la tesorería, `nivel_mapa_actual += 1` en la campaña, **un** `EventoGuardarCampana` (el guardado automático del GDD 08), traza 🏆 y `NextState(Victoria)`) | ✓ Update (plan 089) | [batería de `battle_end_system`](../tests/bateria-tests-battle-end-system.md) bloque resolución (6) + el fix del doble pago lo fija la cadena del bloque 5 + end-to-end de [la batería de `main`](../tests/bateria-tests-main.md) |
| `mostrar_cartel_resultado` | `battle_end_system.rs:107` | `OnEnter(Victoria\|Derrota)` (doc 027 §3) | `Commands`, `Res<State<EstadoPartida>>` (spawnea el cartel centrado: raíz `Node` 100 % con `CartelFinBatalla` + caja con fondo (victoria `srgba(0.06,0.16,0.10,0.92)` / derrota `srgba(0.18,0.06,0.06,0.92)`, padding 32, radio 12) + título 38 px (ámbar «¡VICTORIA EN BATALLA!» / rojo «DERROTA TÁCTICA») + subtítulo 18 px blanco — en victoria es el **menú de la tienda de campaña** del doc 029 §2.1 ([1] Soldado 60 Oro · [2] Arquero 80 Oro · [3] Raciones 40 Oro) más la salida con [ENTER]; en derrota «Pulsa F9 para volver al último guardado…»—; `EnCombate → return`) | ✓ OnEnter ×2 (plan 089; menú de la tienda, plan 093) | batería de `battle_end_system` bloque cartel (4) |
| `limpiar_cartel_resultado` | `battle_end_system.rs:179` | `OnExit(Victoria\|Derrota)` (doc 027 §3; **primer eslabón** de la cadena de reset de `OnExit(Victoria)`, plan 092) | `Commands`, `Query<Entity, With<CartelFinBatalla>>` (despawnea el cartel al salir de los estados finales: el tablero renovado no queda con el cartel flotando) | ✓ OnExit ×2 (plan 089; en `Victoria` encadenado con el reset, plan 092) | batería de `battle_end_system` bloque cartel (4) |
| `procesar_siguiente_batalla` | `battle_end_system.rs:191` | `Update`, `run_if(Victoria)` (doc 027 §4) | `Res<ButtonInput<KeyCode>>`, `ResMut<NextState<EstadoPartida>>` (ENTER → `EnCombate` + traza 🚀; la salida de `Victoria` redepliega el mapa nuevo con la cadena `OnExit(Victoria)` del doc 028, plan 092 — **con la oleada enemiga escalada del doc 030 cableada en el plan 094**) | ✓ Update (plan 089) | batería de `battle_end_system` bloque transición (2) |
| `procesar_tienda_victoria` | `shop_system.rs:37` | `Update`, `run_if(Victoria)` (doc 029 §2.1, plan 093) | `Res<ButtonInput<KeyCode>>`, `ResMut<TesoreriaJugador>`, `ResMut<DatosCampana>`, `Query<(&mut Estadisticas, &PerfilCombate), With<Unidad>>` (los aliados del tablero que curan), `MessageWriter<EventoGuardarCampana>` (opciones **independientes** — cadena `if / else-if` por tecla: el ejército lleno no bloquea la curación—: [1] Soldado de Línea 60 Oro → 90/90 PV, 22/8, rango 1, velocidad 12, `[InfanteriaLigera]`; [2] Arquero Explorador 80 Oro → 70/70 PV, 20/4, **rango 2**, velocidad 15, `[Distancia]`; los reclutas se empujan a `reserva_veteranos` con **`recluta: true`** y xp/nivel/fatiga a 0; [3] Raciones Médicas 40 Oro → +40 PV con tope en `vida_maxima` a tablero **y** reserva (`iter_mut` de la reserva), solo bando jugador; gates por opción en este orden: ejército (`aliados_actuales + reserva.filter(recluta).count() >= MAX_UNIDADES_EJERCITO` (= 5, desviación del plan 093 sobre el doc 029 §3) → 🚫) y oro (`dinero >= coste` → 🚫); cada compra/curación emite **un** `EventoGuardarCampana` y traza 🛡️/🏹/⚕️) | ✓ Update con `run_if(Victoria)` (plan 093) | [batería de `shop_system`](../tests/bateria-tests-shop-system.md) (12) |
| `limpiar_y_preparar_siguiente_mapa` | `battle_end_system.rs:208` | `OnExit(Victoria)`, **segundo eslabón** de la cadena de reset (doc 028, plan 092) | `Commands`, `Query<Entity, With<CasillaVisual>>`, `Query<(&Estadisticas, &PerfilCombate, &Experiencia, &EconomiaUnidad), With<Unidad>>`, `Query<Entity, With<Unidad>>`, `Query<Entity, With<IndicadorRango>>`, `Query<Entity, With<IndicadorRuta>>`, `ResMut<TableroTactico>`, `ResMut<ColaIniciativa>`, `ResMut<EntornoBatalla>`, `ResMut<DatosCampana>`, `ResMut<PreparandoSiguienteMapa>` (① reserva **descansada**: `reserva_de_supervivientes(query, 30, 0)` — +30 PV con tope en vida máxima y fatiga 0— que solo pisa `reserva_veteranos` si hay supervivientes, y **funde detrás** los reclutas de la tienda (`reserva.filter(recluta)`, intactos, plan 093); ② despawn de casillas, unidades (hijas: barras de vida), indicadores de rango y ruta; ③ reset de `TableroTactico`, `ColaIniciativa` y `EntornoBatalla` (ronda 1 / Día / Despejado); ④ levanta `PreparandoSiguienteMapa` para que el despawn de abajo no se re-evalúe como victoria. El nivel de campaña **no** se toca: lo avanza `verificar_fin_batalla`) | ✓ OnExit(Victoria) (plan 092, encadenado; fusión de reclutas, plan 093) | [batería de `battle_end_system`](../tests/bateria-tests-battle-end-system.md) bloque 5 «reset y siguiente mapa» (5) + fusión de reclutas en la [batería de `shop_system`](../tests/bateria-tests-shop-system.md) |
| `gestionar_bajas` | `combat_system.rs:324` | `Update` | `MessageReader<EventoUnidadEliminada>` + `Query`/`Commands` para despawn | ✓ Update (sin encadenar: ver deuda 2) | batería de combate bloque 4 (1) + integración de escena real en [batería de `main`](../tests/bateria-tests-main.md) (plan 047) |
| `actualizar_entorno_ronda` | `environment_system.rs:87` | `Update` | `MessageReader<EventoFinRondaGlobal>`, `ResMut<EntornoBatalla>` (avanza `ronda_actual` por evento y alterna Día↔Noche cada 3 rondas: `(ronda - 1) % 3 == 0`; el clima no lo toca — nadie lo activa aún, GDD 06) | ✓ Update (plan 062) | [batería de `environment_system`](../tests/bateria-tests-environment-system.md) bloque 5 (6) |
| `detectar_input_guardado` | `save_system.rs:71` | `Update` | `Res<ButtonInput<KeyCode>>`, `Res<State<EstadoPartida>>`, `MessageWriter<EventoGuardarCampana>`, `MessageWriter<EventoCargarCampana>` (F5 guarda en cualquier estado; F9 carga **salvo en `Victoria`** — gate `estado.get() != Victoria`, doc 029 / plan 093: cargar a media tienda pisaría la reserva y el oro recién reforzados y sacaría el estado sin la cadena `OnExit(Victoria)`—; doc 015 / GDD 04) | ✓ Update | [batería de `save_system`](../tests/bateria-tests-save-system.md) bloque 1 (4) |
| `sistema_guardar_campana` | `save_system.rs:137` | `Update` | `MessageReader<EventoGuardarCampana>`, `ResMut<DatosCampana>`, `Res<TesoreriaJugador>`, `Query<(&Estadisticas, &PerfilCombate, &Experiencia, &EconomiaUnidad), With<Unidad>>` (vuelca las tropas del bando jugador con el helper compartido `reserva_de_supervivientes(query, 0, 1)` —snapshot sin curación y fatiga 1— y **fusiona** en vez de sobrescribir: `reserva.extend(reserva.filter(recluta))` conserva los reclutas de la tienda, plan 093 —si no, el `EventoGuardarCampana` que emite el shop al comprar borraría al recluta de memoria y del `.ron` en el mismo fotograma—; copia el oro y escribe `campana_guardad.ron` pretty con `ron::ser::to_string_pretty`) | ✓ Update | batería de `save_system` bloque 2 (4) + supervivencia del recluta en la [batería de `shop_system`](../tests/bateria-tests-shop-system.md) |
| `sistema_cargar_campana` | `save_system.rs:190` | `Update` | `MessageReader<EventoCargarCampana>`, `ResMut<DatosCampana>`, `ResMut<TesoreriaJugador>`, `ResMut<NextState<EstadoPartida>>` (lee el `.ron` con `ron::from_str`, restaura la reserva y sincroniza la tesorería; **desde el plan 089 devuelve el estado a `EnCombate`** al restaurar con éxito — el F9 del cartel de derrota deja el tablero jugable—; archivo ausente o corrupto → `tracing::error!` sin panic) | ✓ Update | batería de `save_system` bloques 3 (3) |
| `actualizar_hud_tactico` | `ui_system.rs:88` | `Update` | `Query<&mut Text, (With<TextoInfoEntorno>, Without<TextoInfoUnidad>)>`, `Query<&mut Text, (With<TextoInfoUnidad>, Without<TextoInfoEntorno>)>`, `Res<TesoreriaJugador>`, `Res<EntornoBatalla>`, `Res<ColaIniciativa>`, `Query<(&Estadisticas, &PuntosAccion, &PerfilCombate, &Experiencia), With<Unidad>>` (barra superior: oro/ronda/momento/clima + ayuda de teclas, **solo cuando** `tesoreria.is_changed() \|\| entorno.is_changed()`; panel de ficha: bando ALIADO/ENEMIGO, nivel, XP/umbral, PV, PA, ataque, defensa, alcance y rasgos de la activa; cola vacía o entidad fantasma → salida temprana, el texto queda intacto) | ✓ Update (plan 069) | [batería de `ui_system`](../tests/bateria-tests-ui-system.md) (8) |
| `procesar_turno_ia` | `ai_system.rs:52` | `Update` | `Res<Time>`, `ResMut<TemporizadorIA>`, `Res<ColaIniciativa>`, `Res<TableroTactico>`, `Res<EntornoBatalla>`, `Query<(Entity, &mut PosicionHex, &Estadisticas, &mut PuntosAccion, &PerfilCombate), With<Unidad>>`, `MessageWriter<EventoAtaque>`, `MessageWriter<EventoFinTurno>` (doc 023 / GDD 07, plan 079: puerta el pulso de reflexión `TemporizadorIA` (0.6 s; los tests instalan uno de 0 s); guardas: cola vacía o índice fuera de rango, activa sin componentes y turno del jugador (reinicia el reloj); tres prioridades — P1 atacar al objetivo de **menos vida** dentro de `calcular_rango_efectivo` (gasta 1 PA, emite `EventoAtaque`), P2 avanzar con A* (`calcular_ruta_hexagonal`) hacia la casilla libre más barata alrededor del enemigo más cercano (tantos pasos como PA permitan, puerta `>=`, esquiva agua y ocupadas), P3 fin de turno (`EventoFinTurno`) si no hay objetivos, no hay ruta o no puede pagar; **un único fin de turno por activación**) | ✓ Update con `run_if(EnCombate)` (plan 089; plan 079) | [batería de `ai_system`](../tests/bateria-tests-ai-system.md) (23) |
| `mover_camara_teclado` | `camera_system.rs:16` | `Update` (planes 082/083) | `Res<Time>`, `Res<ButtonInput<KeyCode>>`, `Query<(&mut Transform, &Projection), With<Camera2d>>` (doc 024 / GDD 09: paneo WASD/flechas a 550 px/s × escala con `normalize()` en diagonal; el `C` opcional recentra la traslación a (0,0) — solo traslación, la escala se conserva, plan 083; guarda: `single_mut()` sale limpio con cero o dos cámaras) | ✓ Update (planes 082/083) | [batería de `camera_system`](../tests/bateria-tests-camera-system.md) (19) |
| `zoom_camara_raton` | `camera_system.rs:74` | `Update` (plan 082) | `MessageReader<MouseWheel>`, `Query<&mut Projection, With<Camera2d>>` (doc 024 / GDD 09: escala ortográfica − impulso, `Line` ×0.12 / `Pixel` ×0.002, clamp 0.45–2.50; sale limpio sin cámara o con proyección no ortográfica) | ✓ Update (plan 082) | [batería de `camera_system`](../tests/bateria-tests-camera-system.md) (19) |
| `generar_textos_flotantes` | `vfx_system.rs:30` | `Update` (doc 025) | `Commands`, `MessageReader<EventoTextoFlotante>` (un `Text2d` por evento del correo: mensaje y color del evento, fuente `FontSize::Px(20.0)`, nace en `coord.a_pixel(RADIO_HEXAGONO)` + (0, 18, 20) — la capa Z=20 de los avisos — con `TextoFlotanteAnimado` que lleva el temporizador de 1.1 s `Once` y la velocidad de 45 px/s del GDD 03) | ✓ Update (doc 025) | [batería de `vfx_system`](../tests/bateria-tests-vfx-system.md) bloque 1 (5) |
| `animar_textos_flotantes` | `vfx_system.rs:59` | `Update` (doc 025) | `Commands`, `Res<Time>`, `Query<(Entity, &mut TextoFlotanteAnimado, &mut Transform, &mut TextColor)>` (tictaca el temporizador con `time.delta()`, sube `y` en `velocidad_subida × delta_secs`, fija el alfa en `1 − fraction` clampado y despawnea la entidad en `just_finished()` — la limpieza del aviso) | ✓ Update (`.after(generar_textos_flotantes)`, doc 025) | [batería de `vfx_system`](../tests/bateria-tests-vfx-system.md) bloques 2-3 (6) |

## 2. Componentes (`#[derive(Component)]`)

| Componente | Archivo:línea | Quien lo escribe | Quien lo lee | Tests |
|---|---|---|---|---|
| `Unidad` (marcador) | `game_systems.rs:18` | spawns: `spawn_enemigo_con_ventaja` (`main.rs:248`, despachada por `configurar_escena` según `ESCENARIO_INICIAL`, plan 080), `generar_oleada_enemiga` (la oleada enemiga del doc 030, `game_systems.rs:444`, plan 094), `desplegar_reserva_en_tablero` (escuadra de la reserva, `save_system.rs:340`) y tests | filtro `With<Unidad>` (o `RemovedComponents<Unidad>`) en los 14 sistemas de lógica, render, guardado, HUD, IA, tienda y habilidades (calcular, movimiento, economia, combate, sincronizar, indicadores, barras de vida —`Added<Unidad>`—, guardar, ficha del HUD, `procesar_turno_ia`, `verificar_fin_batalla`, el reset `limpiar_y_preparar_siguiente_mapa` —las despawnea—, la tienda `procesar_tienda_victoria` —curación con filtro de bando— y `procesar_habilidad_especial` —doc 031, plan 098—) | [batería de `game_systems`](../tests/bateria-tests-game-systems.md) + [batería de `main`](../tests/bateria-tests-main.md) + [batería de `ai_system`](../tests/bateria-tests-ai-system.md) + [batería de render](../tests/bateria-tests-render-system.md) bloque 6 |
| `PosicionHex` | `game_systems.rs:21` | `sistema_movimiento_tactico` (al caminar), `procesar_turno_ia` (al avanzar con A*, plan 079), `configurar_escena` (el capitán del plan 080) y `generar_oleada_enemiga`/`desplegar_reserva_en_tablero` (valores iniciales: las cuatro coordenadas enemigas del GDD 05 — orco `(2,−3)`, trasgo `(1,−3)`, esqueleto `(3,−3)`, caudillo `(0,−2)`— y la reserva en sus zonas, plan 094) | `sistema_movimiento_tactico` (deduce la ocupación del destino), `procesar_combate` (distancias/flanco), `procesar_turno_ia` (distancia al objetivo y casillas libres del paso A*, plan 079), `procesar_habilidad_especial` (distancia activa→objetivo de la Flecha y anillo d ≤ 1 del Vendaje, doc 031, plan 098), `sincronizar_visuales_unidades` (espejo) | baterías de `game_systems`, combate, `main`, `ai_system` y `skill_system` |
| `Estadisticas` | `game_systems.rs:25` | `procesar_combate` (daño), `procesar_subida_nivel` (bono permanente de vida y curación «adrenalina», plan 067), `configurar_escena` (el capitán del plan 080), `generar_oleada_enemiga` (los PV y velocidades de la oleada del GDD 05 — orco 85/11, trasgo 65/16, esqueleto 60/14, caudillo 110/9— escalados +15 PV por nivel, plan 094), `desplegar_reserva_en_tablero` (valores iniciales; la reserva lleva `velocidad_efectiva`), `procesar_tienda_victoria` (+40 PV topado con las Raciones Médicas, plan 093) y `procesar_habilidad_especial` (daño de la Flecha y curación del Vendaje, doc 031, plan 098) | `calcular_linea_de_tiempo` (velocidad), `reserva_de_supervivientes` (la vida que cura y topa la reserva —helper compartido por el guardado y el reset, plan 092—), `actualizar_hud_tactico` (la vida de la ficha del panel, plan 069), `procesar_turno_ia` (elige el objetivo de **menos vida** a tiro, plan 079), `procesar_habilidad_especial` (la vida con que desempata la Flecha y topa el Vendaje, plan 098), `agregar_barras_vida_unidades` (la `vida_actual`/`vida_maxima` con que pinta la barra al nacer la ficha, doc 026 §1), `actualizar_barras_vida` (la vida que reescala la barra y repinta el semáforo al cambiarla, doc 026 §2) | baterías de combate, `game_systems`, `main`, `save_system`, `ui_system`, `ai_system` y `skill_system` + [batería de render](../tests/bateria-tests-render-system.md) bloques 6 y 7 + [batería de `shop_system`](../tests/bateria-tests-shop-system.md) |
| `PuntosAccion` | `game_systems.rs:33` | `sistema_movimiento_tactico` (gasta el coste de la ruta A* al mover **o 1** al atacar al enemigo en alcance), `procesar_turno_ia` (gasta 1 PA al atacar y el coste por terreno del paso A* al avanzar, plan 079), `sistema_economia_ronda` (recarga), `configurar_escena` (el capitán), `generar_oleada_enemiga` (la oleada, 2/2 al nacer, plan 094), `desplegar_reserva_en_tablero` (la reserva) y `procesar_habilidad_especial` (gasta **2** al activar la H, doc 031, plan 098), todas 2/2 al nacer | `sistema_movimiento_tactico` (puerta `pa ≥ coste` en CASO B, ruta A* — plan 073), `actualizar_indicadores_rango` (puerta PA ≥ 1 de la activa), `actualizar_previsualizacion_ruta` (los PA de la activa deciden el color de la ruta: verde si alcanzo, naranja si no — plan 074), `actualizar_hud_tactico` (los PA de la ficha, plan 069), `procesar_turno_ia` (puerta `pa ≥ 1` del ataque y `pa ≥ coste` de cada paso A*, plan 079), `procesar_habilidad_especial` (puerta PA ≥ 2, la única que avisa — plan 098) | baterías de `game_systems`, `main`, `ui_system`, `ai_system` y `skill_system` |
| `EconomiaUnidad` | `game_systems.rs:40` | `configurar_escena` (el capitán), `generar_oleada_enemiga` (la oleada: coste 0 y `es_heroe: false`, plan 094) y `desplegar_reserva_en_tablero` (lo fija el spawn) | `sistema_economia_ronda` (mantenimiento), `reserva_de_supervivientes` (es_heroe de la reserva —helper compartido por el guardado y el reset, plan 092—), `procesar_subida_nivel` (es_heroe elige la rama de bonos, plan 067) | baterías de `game_systems`, `main` y `save_system` |
| `EstadoGuardia` | `game_systems.rs:46` | nadie | **nadie aun** (lo pedira la guardia activa, doc 013) | — (deuda 7) |
| `PerfilCombate` | `combat_system.rs:29` | `configurar_escena` (el capitán), `generar_oleada_enemiga` (los perfiles de la oleada del GDD 05 — orco 18/6 `[InfanteriaLigera]`, trasgo 16/4, esqueleto 17/3 **rango 2** `[Distancia]`, caudillo 22/10— con +3 daño y +1 def por nivel, plan 094) y `desplegar_reserva_en_tablero` (lo fija el spawn), `procesar_subida_nivel` (bonos permanentes de daño/defensa, plan 067; y rasgos en los hitos 2/4 vía `evaluar_desbloqueo_rasgos`, plan 068) | `procesar_combate` (triángulo de rasgos), `sistema_movimiento_tactico` (bando del ocupante del destino y `rango_ataque` de la activa como alcance del ataque — doc 013), `actualizar_indicadores_rango` (bando de la activa y de los ocupantes para el color del anillo, y `rango_ataque` de la activa como disco rojo — doc 013), `actualizar_previsualizacion_ruta` (el bando de la activa: en turno de la IA no pinta ruta — plan 074), `procesar_turno_ia` (bando de la activa para distinguirla del jugador y `rango_ataque` como alcance del ataque — doc 023, plan 079), `procesar_habilidad_especial` (bando de la activa —la H es del jugador—, rasgo para la rama Flecha/Vendaje y `rango_ataque` como disco de tiro, doc 031, plan 098), `reserva_de_supervivientes` (perfil de la reserva: daño/defensa/rango/rasgos/bando —helper compartido por el guardado y el reset, plan 092—), `actualizar_hud_tactico` (la ficha del panel: daño, defensa, alcance, rasgos y bando, plan 069), `procesar_tienda_victoria` (el filtro `bando_jugador` de la curación: las Raciones Médicas no curan al enemigo, plan 093) | [bateria de combate](../tests/bateria-tests-combat-system.md) + [bateria de `game_systems`](../tests/bateria-tests-game-systems.md) bloques 6 y 8 + [bateria de render](../tests/bateria-tests-render-system.md) bloques 4.b y 4.c + [bateria de `save_system`](../tests/bateria-tests-save-system.md) + [bateria de `ui_system`](../tests/bateria-tests-ui-system.md) + [bateria de `ai_system`](../tests/bateria-tests-ai-system.md) + [bateria de `shop_system`](../tests/bateria-tests-shop-system.md) + [batería de `skill_system`](../tests/bateria-tests-skill-system.md) |
| `Experiencia` | `combat_system.rs:40` | `spawn_enemigo_con_ventaja` y `generar_oleada_enemiga` (`Experiencia::default()`: xp=0/nivel=0 en el enemigo, planes 046/094), `desplegar_reserva_en_tablero` (xp=0/nivel=0 en la escuadra de la reserva, plan 066), `procesar_combate` (xp por last-hit), `procesar_subida_nivel` (consume la XP hasta el umbral y sube `nivel`, plan 067) y `procesar_habilidad_especial` (+50 XP a la activa por el golpe de gracia de la Flecha, sin el +10 base —no es un golpe de `procesar_combate`—, doc 031, plan 098) | `procesar_combate` (lo exige la query de estado para aplicar daño), `procesar_subida_nivel` (puerta `Changed<Experiencia>` y umbral), `procesar_habilidad_especial` (el +50 del golpe de gracia, plan 098), `reserva_de_supervivientes` (xp/nivel de la reserva —helper compartido por el guardado y el reset, plan 092—), `actualizar_hud_tactico` (el nivel y el XP/umbral de la ficha, plan 069) | bateria de combate (bloque 7 de subida) + guarda e integración de muerte en [bateria de `main`](../tests/bateria-tests-main.md) (planes 046/047/067) + [bateria de `save_system`](../tests/bateria-tests-save-system.md) + [bateria de `ui_system`](../tests/bateria-tests-ui-system.md) + [batería de `skill_system`](../tests/bateria-tests-skill-system.md) |
| `Elevacion` (enum Component) | `combat_system.rs:49` | `configurar_escena` (solo el capitán: `Montana`, plan 080 — desde el plan 094 el escenario `Actual` no spawnea enemigo propio), `generar_oleada_enemiga` (`Llanura` en toda la oleada: las cuatro zonas enemigas son seguras del GDD 01, plan 094) y `desplegar_reserva_en_tablero` (la deriva del terreno: `Montana → Colina`, resto `Llanura`, plan 066) | `procesar_combate` (bono de altura) | bateria de combate + [bateria de `save_system`](../tests/bateria-tests-save-system.md) bloque 4 |
| `CasillaVisual` (marcador) | `render_system.rs:30` | `dibujar_tablero_inicial` (spawn: una por loseta del mapa procedural), `limpiar_y_preparar_siguiente_mapa` (despawnea todas en el reset del doc 028, plan 092) | tests del bloque 1 + `el_reset_despawnea_casillas_unidades_e_indicadores` ([battle_end bloque 5](../tests/bateria-tests-battle-end-system.md)) | [bateria de render](../tests/bateria-tests-render-system.md) |
| `IndicadorRango` (marcador) | `render_system.rs:33` | `actualizar_indicadores_rango` (spawn de anillos: cian `srgba(0.1, 0.85, 0.95, 0.55)` para mover, rojo `srgba(0.95, 0.2, 0.2, 0.70)` para atacar; una malla compartida, dos materiales), `limpiar_y_preparar_siguiente_mapa` (despawnea los viejos en el reset, plan 092) | `actualizar_indicadores_rango` (limpia los viejos antes de redibujar) | batería de render bloque 4 (6), 4.b (4) y 4.c (3) |
| `IndicadorRuta` (marcador) | `render_system.rs:37` | `actualizar_previsualizacion_ruta` (spawn de puntos de ruta: un círculo por paso entrado, el destino más grande; verde `srgba(0.2, 0.95, 0.45, 0.80)` si los PA alcanzo el coste de la ruta, naranja `srgba(0.95, 0.55, 0.15, 0.70)` si no; Z=6, encima de los anillos cian), `limpiar_y_preparar_siguiente_mapa` (despawnea los viejos en el reset, plan 092) | `actualizar_previsualizacion_ruta` (limpia los viejos antes de redibujar — `q_ruta_vieja`) | batería de render bloque 5 (12, plan 074) |
| `BarraVidaRelleno` (marcador) | `render_system.rs:45` | `agregar_barras_vida_unidades` (lo spawnea como **hija** de la ficha junto al fondo; lleva el material del semáforo y la escala X del porcentaje de vida) | `actualizar_barras_vida` (lo encuentra entre las hijas de la ficha y le reescribe escala, offset y color al cambiar `Estadisticas`, doc 026 §2); los tests de los bloques 6 y 7 lo leen por `ChildOf` para clasificar fondo/relleno | [batería de render](../tests/bateria-tests-render-system.md) bloques 6 y 7 (17, planes 087/088) |
| `TextoInfoEntorno` (marcador) | `ui_system.rs:10` | `configurar_hud_tactico` (lo spawnea con el `Text` dorado de la barra superior) | `actualizar_hud_tactico` (filtro `With<TextoInfoEntorno>` de su query) | [batería de `ui_system`](../tests/bateria-tests-ui-system.md) bloque 1 |
| `TextoInfoUnidad` (marcador) | `ui_system.rs:13` | `configurar_hud_tactico` (lo spawnea con el `Text` de la ficha de la unidad) | `actualizar_hud_tactico` (filtro `With<TextoInfoUnidad>` de su query) | [batería de `ui_system`](../tests/bateria-tests-ui-system.md) bloque 1 |
| `TextoFlotanteAnimado` | `vfx_system.rs:19` | `generar_textos_flotantes` (lo spawnea con el temporizador de 1.1 s `Once` y `velocidad_subida: 45.0`), y los tests con `texto_manual` (velocidades y duraciones a mano) | `animar_textos_flotantes` (tictaca `temporizador`, sube la `Transform` y funde el `TextColor`; despawnea al cumplir el ciclo) | [batería de `vfx_system`](../tests/bateria-tests-vfx-system.md) bloques 1-3 |
| `CartelFinBatalla` (marcador) | `battle_end_system.rs:24` | `mostrar_cartel_resultado` (OnEnter de `Victoria`/`Derrota`: lo spawnea en la raíz `Node` centrada del cartel de resultado —en victoria, el **menú de la tienda de campaña** del doc 029 §2.1—, doc 027 §3) | `limpiar_cartel_resultado` (OnExit de `Victoria`/`Derrota`: despawnea todas las entidades con este marcador al salir de los estados finales) | [batería de `battle_end_system`](../tests/bateria-tests-battle-end-system.md) bloque cartel (4) |

Tipos puros sin `Component`: `RasgoCombate` (`combat_system.rs:18`, valor dentro de
`PerfilCombate.rasgos` y viajero en `VeteranoGuardado.rasgos`); su triángulo incluye desde el
plan 068 la arista ampliada Anticaballería→Caballería (decisión del [GDD 03](../gdd/03-combate.md)),
`MomentoDia` y `ClimaActual`
(`environment_system.rs:8` y `:15`, campos de `EntornoBatalla`) y `VeteranoGuardado`
(`save_system.rs:22`, struct serializable de la reserva de campaña —la construye el helper
`reserva_de_supervivientes` (`save_system.rs:94`), compartido por el guardado `(0, 1)` y el reset
del doc 028 `(30, 0)`, siempre con `recluta: false`—; desde el plan 093 lleva el discriminador
`#[serde(default)] pub recluta: bool`, que solo levanta `procesar_tienda_victoria` al comprar y
consumen el guardado (lo fusiona) y el despliegue (lo despacha)—), las funciones puras del
pathfinding `obtener_coste_movimiento` y `calcular_ruta_hexagonal`
(`pathfinding_system.rs:9` y `:29`, doc 020 — motor de coste y ruta que consumen
`sistema_movimiento_tactico`, `actualizar_previsualizacion_ruta` y `procesar_turno_ia`) y el generador procedural
`generar_mapa_procedural` (`map_generator.rs:8`, planes 075/078 — ruido de olas con umbrales de
bioma y zonas seguras forzadas, lo consume `dibujar_tablero_inicial`). `EstadoPartida`
(`battle_end_system.rs:16`) es un `States` de Bevy (`EnCombate`/`Victoria`/`Derrota`,
`#[default] EnCombate`): no es componente ni recurso, así que no tiene fila — pero es la columna
del ciclo victoria/derrota (doc 027, plan 089): viaja como `ResMut<NextState<EstadoPartida>>` /
`Res<State<…>>`, congela el tablero con `run_if(in_state(...))` en nueve sistemas (la séptima puerta
del tablero es la habilidad `procesar_habilidad_especial`, plan 098, y la novena es la tienda
`procesar_tienda_victoria`, bajo `Victoria`, plan 093) y cuelga el
cartel de los schedules `OnEnter`/`OnExit`. Los `Message` están en la sección 4.

![Componentes por entidad](assets/readme/componentes-unidad-casilla.svg)

## 3. Recursos (`#[derive(Resource)]`)

| Recurso | Archivo:línea | Quien lo escribe | Quien lo lee | Tests |
|---|---|---|---|---|
| `TesoreriaJugador` | `game_systems.rs:55` | `sistema_economia_ronda`, `sistema_cargar_campana` (la re-sincroniza con el oro del archivo), `desplegar_desde_reserva`/`desplegar_reserva_en_tablero` (la sincroniza con el oro cargado o la fija en 50 con la escuadra base, planes 066/092), `verificar_fin_batalla` (+100 en la victoria, plan 089), `procesar_tienda_victoria` (gasta 60/80/40 por recluta o ración, plan 093) | `sistema_economia_ronda` (acumula), `sistema_guardar_campana` (copia el oro a la reserva), `actualizar_hud_tactico` (el oro de la barra superior, plan 069), `procesar_tienda_victoria` (el oro que paga las compras —gate `dinero >= coste` antes de gastar—, plan 093) | [batería de `game_systems`](../tests/bateria-tests-game-systems.md) bloque 4 + [batería de `save_system`](../tests/bateria-tests-save-system.md) + [batería de `ui_system`](../tests/bateria-tests-ui-system.md) + [batería de `shop_system`](../tests/bateria-tests-shop-system.md) |
| `ColaIniciativa` | `game_systems.rs:61` | `calcular_linea_de_tiempo`, `gestionar_avance_turno`, `limpiar_cola_iniciativa`, `limpiar_y_preparar_siguiente_mapa` (la vacía en el reset del doc 028, plan 092) | `sistema_movimiento_tactico`, `gestionar_avance_turno`, `limpiar_cola_iniciativa`, `actualizar_indicadores_rango`, `actualizar_previsualizacion_ruta` (la unidad activa cuyo destino se previsualiza, plan 074), `actualizar_hud_tactico` (la unidad activa de la ficha, plan 069), `procesar_turno_ia` (la activa enemiga es su objetivo; si el turno es del jugador solo reinicia el reloj de reflexión, plan 079), `procesar_habilidad_especial` (la activa que pulsa la H —puerta 2 de la tecla, plan 098) | batería de `game_systems` bloques 1-3, 5 y 7, render bloques 4/4.b/4.c/5, `ui_system` (8), `battle_end_system` bloque 5 (reset), [batería de `ai_system`](../tests/bateria-tests-ai-system.md) y [batería de `skill_system`](../tests/bateria-tests-skill-system.md) |
| `TableroTactico` | `game_systems.rs:68` | `dibujar_tablero_inicial` (rellena el disco procedural radio 4 en `render_system.rs:100` — semilla `(nivel_mapa_actual + 1) × 1042` y las 9 zonas de despliegue seguras del GDD 01, plan 094—, plan 078), `limpiar_y_preparar_siguiente_mapa` (la vacía en el reset del doc 028, plan 092) — registrado en `Startup` desde el plan 041: en la app real el mapa nace relleno | `sistema_movimiento_tactico` (límites del mapa y cadena de casillas de la ruta A*), `actualizar_indicadores_rango` (vecinos y disco de alcance dentro del mapa), `actualizar_previsualizacion_ruta` (el hover solo vale sobre casillas registradas y el A* las recorre — plan 074), `obtener_bono_defensa_terreno` (terreno del defensor, vía `procesar_combate`), `desplegar_reserva_en_tablero` (el terreno de la zona fija la elevación al nacer, plan 066), `procesar_turno_ia` (coste de terreno de la ruta A* y agua infranqueable — doc 023, plan 079) | assert del relleno: `dibujar_tablero_rellena_el_mapa_logico` ([render bloque 1](../tests/bateria-tests-render-system.md)); reset: `el_reset_reinicia_tablero_cola_y_entorno` ([battle_end bloque 5](../tests/bateria-tests-battle-end-system.md)); clave `HexCoord`: [hex_grid bloque 5](../tests/bateria-tests-hex-grid.md) |
| `EntornoBatalla` | `environment_system.rs:23` | `actualizar_entorno_ronda` (ronda y momento; el clima lo fijan los tests a mano — nadie lo activa aún), `limpiar_y_preparar_siguiente_mapa` (lo devuelve a ronda 1 / Día / Despejado en el reset del doc 028, plan 092) | `procesar_combate` (lluvia ×0.80 y bono de terreno, planes 060/063), `sistema_movimiento_tactico` y `actualizar_indicadores_rango` (`calcular_rango_efectivo`, planes 061/063), `actualizar_previsualizacion_ruta` (el clima entra en el coste de la ruta previsualizada — plan 074), `procesar_turno_ia` (la lluvia embarra el bosque en el coste de su ruta A* y `calcular_rango_efectivo` — plan 079), `procesar_habilidad_especial` (`calcular_rango_efectivo` del disco de tiro de la Flecha —la Noche recorta el alcance efectivo, plan 098—), `actualizar_hud_tactico` (ronda, momento y clima de la barra superior, plan 069) | [batería de `environment_system`](../tests/bateria-tests-environment-system.md) (17) + [batería de `ui_system`](../tests/bateria-tests-ui-system.md) + [batería de `ai_system`](../tests/bateria-tests-ai-system.md) + `battle_end_system` bloque 5 (reset) + [batería de `skill_system`](../tests/bateria-tests-skill-system.md) |
| `DatosCampana` | `save_system.rs:45` | `sistema_guardar_campana` (oro + reserva fusionada), `sistema_cargar_campana` (la restaura del archivo), `desplegar_desde_reserva` (la carga del `.ron` en el `Startup`, plan 066; desde el plan 094 vive en `game_systems.rs` y su `nivel_mapa_actual` escala la oleada), `desplegar_reserva_en_tablero` (crea la escuadra base si la reserva está vacía y **consume** lo desplegado, planes 092/093), `limpiar_y_preparar_siguiente_mapa` (la reserva descansada del reset + los reclutas fundidos detrás, planes 092/093), `verificar_fin_batalla` (`nivel_mapa_actual += 1` en la victoria, plan 089), `procesar_tienda_victoria` (los reclutas `recluta: true` que empuja y la curación de la reserva, plan 093) | `sistema_guardar_campana`, `sistema_cargar_campana`, `desplegar_reserva_en_tablero` y `limpiar_y_preparar_siguiente_mapa` (la reserva ya se consume al empezar la batalla: deuda 13 cerrada), `dibujar_tablero_inicial` (la semilla del mapa, plan 078), `generar_oleada_mapa_nuevo` (el nivel que escala la oleada del mapa nuevo, plan 094) y `procesar_tienda_victoria` (el conteo del ejército `aliados + reclutas` y la reserva que curan las raciones, plan 093) | [batería de `save_system`](../tests/bateria-tests-save-system.md) (17) + [batería de `shop_system`](../tests/bateria-tests-shop-system.md) (12) |
| `CasillaBajoCursor` | `render_system.rs:55` | **nadie**: `detectar_clic_tablero` dejó de escribirlo con el 007 (ahora emite `EventoOrdenMovimiento`) | nadie aun | — (los 8 tests de picking se reescribieron el 2026-12-05 sobre el mensaje; el recurso queda muerto: deuda 8) |
| `HexagonHoverActual` | `render_system.rs:60` | `actualizar_previsualizacion_ruta` (la casilla bajo el cursor en el último frame; `None` si no hay casilla registrada) | `actualizar_previsualizacion_ruta` (puerta de optimización: hover igual y cola sin cambios → no redibuja) | batería de render bloque 5 (12, plan 074) |
| `TemporizadorIA` | `ai_system.rs:20` | `main.rs:78` lo inicializa con el default de 0.6 s (`Timer::from_seconds(0.6, TimerMode::Repeating)`); `procesar_turno_ia` lo tictaca con `timer.0.tick(time.delta())` y lo reinicia solo en la guarda de turno del jugador | `procesar_turno_ia` (puerta `just_finished()`: entre pulsos la IA no piensa; el modo `Repeating` repite el pulso sin reset; los tests instalan uno de 0 s para que dispare cada tick — doc 023, plan 079) | [batería de `ai_system`](../tests/bateria-tests-ai-system.md) (23) |
| `PreparandoSiguienteMapa` | `battle_end_system.rs:33` | `limpiar_y_preparar_siguiente_mapa` (la **levanta** al final del reset, doc 028 / plan 092); se inicializa en `main.rs:80` | `verificar_fin_batalla` (la **consume**: si está en alto, se salta la evaluación de bajas del fotograma —el despawn de la limpieza no debe re-evaluararse como nueva victoria— y la baja a `false`) | [batería de `battle_end_system`](../tests/bateria-tests-battle-end-system.md) bloque 5 (el fix del doble pago: sin la flag, la cadena medía 300 de oro en vez de 100) |

## 4. Mensajes (`#[derive(Message)]`) — correo entre sistemas

![Recursos globales y mensajes](assets/readme/recursos-y-mensajes.svg)

| Mensaje | Archivo:línea | Emisores | Lectores | Estado |
|---|---|---|---|---|
| `EventoOrdenMovimiento` | `game_systems.rs:73` | `detectar_clic_tablero` (registrado en `main.rs`; la app ya tiene `Camera2d` desde el plan 041: el clic real emite la orden) | `sistema_movimiento_tactico` | cadena completa en tests ([render bloque 3](../tests/bateria-tests-render-system.md) + [batería de `game_systems`](../tests/bateria-tests-game-systems.md)) |
| `EventoFinTurno` | `game_systems.rs:79` | `detectar_input_fin_turno` (registrado en `main.rs`; Espacio del jugador), `procesar_turno_ia` (P3: cede el turno cuando no hay objetivos, no hay ruta o no puede pagar — también con 0 PA —, plan 079) | `gestionar_avance_turno` | cadena completa en tests ([batería de `game_systems`](../tests/bateria-tests-game-systems.md) bloque 5 + [batería de `ai_system`](../tests/bateria-tests-ai-system.md) y su integración encadenada con `.after(procesar_turno_ia)`) |
| `EventoFinRondaGlobal` | `game_systems.rs:83` | `gestionar_avance_turno` (`MessageWriter`, al agotarse la cola de iniciativa), `limpiar_cola_iniciativa` (`MessageWriter`, si muere la última unidad en su turno — plan 049) | `sistema_economia_ronda` (mantenimiento + ingresos + reset de PA, plan 040), `actualizar_entorno_ronda` (avanza ronda y alterna Día↔Noche, plan 062) | cadena completa en tests (bloques 4-5 y 7 de la batería de `game_systems` + bloque 5 de la de `environment_system`) |
| `EventoAtaque` | `combat_system.rs:78` | `sistema_movimiento_tactico` (CASO A: el destino del clic lo ocupa un enemigo a `distancia ≤ rango_ataque`; el `MessageWriter` ya está en la firma desde el plan 044), `procesar_combate` (contraataque del defensor supervivente, encolado con `commands.queue` y bandera `es_contraataque` — doc 012), `procesar_turno_ia` (P1: ataque al objetivo de menos vida dentro de `calcular_rango_efectivo`, plan 079) | `procesar_combate` | cadena completa en tests (bloques 6 y 8 de `game_systems` emite, batería de combate consume; bloque 5 de la batería de combate cubre el contraataque; la IA lo emite y la integración de `ai_system` lo resuelve end-to-end) |
| `EventoUnidadEliminada` | `combat_system.rs:88` | `procesar_combate` (`MessageWriter`) y `procesar_habilidad_especial` (`MessageWriter`, el golpe de gracia de la Flecha —sin el mensaje el abatido quedaría como zombi de 0 PV bloqueando la victoria, plan 098) | `gestionar_bajas`, `limpiar_cola_iniciativa` (plan 049) | cadena completa en tests |
| `EventoSubidaNivel` | `combat_system.rs:95` | `procesar_subida_nivel` (`MessageWriter`, un evento por nivel subido — plan 067) | **nadie aún**: el cartel dorado de subida ya no depende de este evento — lo emite `procesar_subida_nivel` como `EventoTextoFlotante` (doc 025 cableado) —, así que `EventoSubidaNivel` queda sin lector | solo espías en tests (`SubidasDetectadas` en el bloque 7 de combate, `NivelesDetectados` en `main`); sin lector en juego — deuda 15 |
| `EventoGuardarCampana` | `save_system.rs:56` | `detectar_input_guardado` (F5), `verificar_fin_batalla` (**guardado automático de la victoria**, GDD 08 / doc 027 §2 — plan 089: exactamente un evento por victoria, no por fotograma) y `procesar_tienda_victoria` (**un evento por compra o curación de la tienda**, doc 029 / plan 093: el recluta comprado queda fusionado en el `.ron` en el mismo ciclo) | `sistema_guardar_campana` | cadena completa en tests ([batería de `save_system`](../tests/bateria-tests-save-system.md) bloques 1-2 + el espía `GuardadosDetectados` de la [batería de `battle_end_system`](../tests/bateria-tests-battle-end-system.md), el end-to-end de la batería de `main` y el espía `contador_guardados` de la [batería de `shop_system`](../tests/bateria-tests-shop-system.md)) |
| `EventoCargarCampana` | `save_system.rs:59` | `detectar_input_guardado` (F9; desde el plan 089 el F9 del cartel de derrota funciona — `detectar_input_guardado` y `sistema_cargar_campana` siguen vivos fuera de `EnCombate` a propósito, y la carga devuelve el estado a `EnCombate`—; **desde el plan 093 el F9 está bloqueado dentro de `Victoria`**: el gate `estado.get() != Victoria` evita pisar la reserva recién reforzada en la tienda) | `sistema_cargar_campana` | cadena completa en tests ([batería de `save_system`](../tests/bateria-tests-save-system.md) bloques 1 y 3, con `f9_en_victoria_esta_deshabilitado`) |
| `EventoTextoFlotante` | `vfx_system.rs:10` | `procesar_combate` (el «−X» rojo —o «−X ¡FLANQUEO!»— sobre la casilla del defensor), `procesar_subida_nivel` (el «¡NIVEL n!» dorado sobre la unidad subida) y `procesar_habilidad_especial` (los avisos naranjas «¡Sin PA suficientes!»/«Sin objetivo a tiro», el cian de la flecha perforante y los verdes «+X PV» del vendaje —doc 031, plan 098—), doc 025; los tests de vfx también encojen el evento a mano con `write_message` | `generar_textos_flotantes` (un `Text2d` por evento) | **registrado**: `add_message` + los sistemas emisores en el `Update` de `main.rs` (doc 025 cableado); el lado emisor está pinchado por el bloque 9 de la [batería de `combat_system`](../tests/bateria-tests-combat-system.md) (espía `FlotantesDetectadas`, plan 086), por la [batería de `skill_system`](../tests/bateria-tests-skill-system.md) (espía `FlotantesDetectadas`, plan 098) y el receptor por la [batería de `vfx_system`](../tests/bateria-tests-vfx-system.md) (11, plan 085) |

En los tests los mensajes se registran con `add_message::<M>()` y se emiten desde sistemas
gatillo (ver `gatillo_ataque` en la bateria de combate, `emisor_orden` / `emisor_fin_turno`
en `game_systems::tests`).

## 5. Bevy 0.20.1 prestado que usamos

| Tipo de Bevy | Donde lo toca el proyecto | Para que |
|---|---|---|
| `Window` + `PrimaryWindow` | `main.rs:59` (ventana 1280×720); `detectar_clic_tablero` y `actualizar_previsualizacion_ruta` | origen del pixel de clic y del hover; `set_cursor_position` en tests |
| `ButtonInput<MouseButton>` | `detectar_clic_tablero` | `just_pressed(MouseButton::Left)` |
| `ButtonInput<KeyCode>` | `detectar_input_fin_turno`, `detectar_input_guardado`, `procesar_siguiente_batalla`, `procesar_tienda_victoria` y `procesar_habilidad_especial` | `just_pressed(KeyCode::Space)` (Espacio), `just_pressed(KeyCode::F5/F9)` (guardar/cargar campaña), `just_pressed(KeyCode::Enter)` (el salto de la victoria, doc 027 §4), `just_pressed(KeyCode::Digit1/2/3)` (las tres opciones de la tienda de campaña, doc 029 §2.1) y `just_pressed(KeyCode::KeyH)` (la habilidad especial, doc 031, plan 098); los tests lo simulan con `press` |
| `Camera` / `Camera2d` / `GlobalTransform` | `configurar_escena` (spawnea la `Camera2d`, plan 041); `detectar_clic_tablero` (`viewport_to_world_2d`); desde el doc 024 (planes 082/083) `mover_camara_teclado` y `zoom_camara_raton` (`src/camera_system.rs`) leen y escriben su `Transform`/`Projection` en cada frame | conversión ventana → mundo; la cámara ya se controla en vivo (paneo, zoom y `C` recentra) y el picking la respeta a cualquier zoom |
| `Transform` / `GlobalTransform` | `sincronizar_visuales_unidades`, `dibujar_tablero_inicial`, `configurar_escena`, `generar_oleada_enemiga` (las fichas de la oleada nacen en Z=10), `desplegar_reserva_en_tablero`, `agregar_barras_vida_unidades` (posiciones y escala de las barras hijas) | copia en pantalla de la logica; el picking debe ir tras `TransformSystems::Propagate` |
| `Mesh2d` / `MeshMaterial2d<ColorMaterial>` / `Assets<Mesh>` / `Assets<ColorMaterial>` | `dibujar_tablero_inicial`, `configurar_escena`, `generar_oleada_enemiga` (una malla circular roja compartida por toda la oleada), `desplegar_reserva_en_tablero`, `agregar_barras_vida_unidades` | pintar casillas, fichas y barras; los hexagonos salen de `a_pixel` |
| `Node` / `Text` / `BackgroundColor` / `TextFont` / `TextColor` | `configurar_hud_tactico`, `actualizar_hud_tactico` | los paneles y textos del HUD (doc 019, plan 069); ojo con Bevy 0.20: `Text` exige `Node` por `#[require]` y `Node` exige `BackgroundColor` — el HUD son 5 entidades con `Node` y solo los 2 paneles llevan fondo opaco |
| `Message` / `MessageReader` / `MessageWriter` / `add_message` | `game_systems`, `combat_system` y `skill_system` | el correo de las secciones anteriores |
| `Timer` / `Time` | `ai_system.rs:20` (`TemporizadorIA`, `Timer::from_seconds(0.6, TimerMode::Repeating)`); `procesar_turno_ia` (`Res<Time>` + `timer.0.tick(time.delta())` + puerta `just_finished()`) | el pulso de reflexión de la IA: una decisión cada 0.6 s para que se lea cómo piensa el enemigo (doc 023, plan 079); los tests instalan un temporizador de 0 s y `just_finished()` se cumple en cada tick |
| `States` / `NextState` / `Res<State<...>>` / `in_state` / `OnEnter`/`OnExit` | `battle_end_system.rs` (enum `EstadoPartida` + sus cinco sistemas), `save_system.rs` (`detectar_input_guardado` lee `Res<State<EstadoPartida>>` para el gate del F9 en `Victoria`, plan 093) y `main.rs` (`init_state`, nueve `run_if` y los cuatro `add_systems` de estado —el `OnExit(Victoria)` con cadena estricta de 6 sistemas—) | la máquina de estados de la partida (doc 027, plan 089 + reset del doc 028, plan 092 + tienda y F9-bloqueado del doc 029, plan 093 + oleada del doc 030, plan 094): la resolución escribe `NextState`, el cartel vive en OnEnter/OnExit, el tablero se congela fuera de `EnCombate`, la tienda solo escucha en `Victoria` y la salida de `Victoria` redepliega el mapa nuevo con su oleada escalada; ojo con Bevy 0.20 — las transiciones se aplican en el update **siguiente** (`StateTransition` corre tras PreUpdate) |
| `RemovedComponents<T>` | `verificar_fin_batalla` | la puerta reactiva del fin de batalla: el sistema solo corre cuando una unidad acaba de ser despawneada (no sondea cada fotograma) |
| `Res` / `ResMut` / `Query` / `With` / `Changed` / `Commands` | todos los sistemas | el andamiaje ECS habitual |

## 6. Relaciones: como fluye un frame

![Flujo del picking: clic, camara, CasillaBajoCursor y la futura orden de movimiento](assets/readme/flujo-picking.svg)

![Flujo de combate: la cadena EventoAtaque → procesar_combate → EventoUnidadEliminada → gestionar_bajas](assets/readme/flujo-combate.svg)

- **Bundle de la ficha** (hoy una convencion de spawns, no un tipo `Bundle`): `Unidad +
  PosicionHex + Estadisticas + PuntosAccion + EconomiaUnidad + EstadoGuardia`, y en combate
  `PerfilCombate + Elevacion + Experiencia`. El `Bundle` explicito llega con el doc 021.
- **Bundle de la casilla**: `CasillaVisual + Mesh2d + MeshMaterial2d<ColorMaterial> + Transform`.
  La casilla **no** lleva `PosicionHex`: la posicion logica es de la ficha; el `Transform` de la
  casilla es la proyeccion de `a_pixel`.
- **Cadena de arranque (plan 041, ampliada con el enemigo del 010 en el 046, con el despliegue
  de la reserva en el 066, con el HUD del 019 en el 069, con el mapa procedural en los planes
  075–078 y con la oleada del 030 en el 094)**: `Startup` encadena `configurar_escena` (cámara +
  enemigo del escenario — solo `IaConVentaja`; desde el plan 094 `Actual` no spawnea enemigo
  propio: la oleada aporta los enemigos) →
  `dibujar_tablero_inicial` (relleno lógico procedural de 61 casillas en `TableroTactico` —
  disco radio 4, semilla = nivel de campaña — y 61 losetas visuales con material por bioma) →
  `desplegar_desde_reserva` (carga el `.ron`, **spawnea la oleada escalada del doc 030** y
  despliega la reserva en sus zonas, con fatiga y elevación del terreno) → `calcular_linea_de_tiempo` (cola ordenada por
  velocidad) → `configurar_hud_tactico` (los dos paneles del HUD con sus textos placeholder). Los `Commands` se aplican entre sistemas encadenados (verificado con bevy-manual:
  `ApplyDeferred` corre entre sistemas con dependencia directa), así cada eslabón ve lo que
  produjo el anterior.
- **Cadena del turno (ya montada con cámara y fichas)**: clic →
  `detectar_clic_tablero` (pixel → `desde_pixel`) → `EventoOrdenMovimiento` →
  `sistema_movimiento_tactico` (valida `TableroTactico`, posición de la activa, alcance —
  `rango_ataque` para atacar, distancia 1 para caminar — PA y
  turno en `ColaIniciativa`; si el destino está ocupado por un enemigo en alcance emite `EventoAtaque`) →
  `PosicionHex` (`Changed`) → `sincronizar_visuales_unidades` → `Transform`. El eslabón
  `CasillaBajoCursor` quedó fuera de la cadena con el 007 (deuda 8).
- **Cadena de combate**: `EventoAtaque` (desde el plan 044 nace del propio movimiento — clic sobre
  un enemigo en alcance — y de los gatillos de test) → `procesar_combate` → daño en `Estadisticas`
  + XP en `Experiencia` → si la vida llega a 0, `EventoUnidadEliminada` →
  `limpiar_cola_iniciativa` (retira a la víctima de `ColaIniciativa` y reajusta `indice_actual`;
  doc 011, plan 049 — deuda 12 cerrada) → `gestionar_bajas`
  (despawn de la ficha). `procesar_combate` escribe además el «−X» rojo (con «¡FLANQUEO!») sobre la
  casilla del defensor vía `EventoTextoFlotante` (doc 025). En el mismo fotograma,
  `procesar_subida_nivel` (`.after(procesar_combate)`, plan 067) convierte la XP superada en bonos
  permanentes y, por cada nivel pasado, desbloquea rasgos en los hitos 2/4
  (`evaluar_desbloqueo_rasgos`, doc 018, plan 068); emite el «¡NIVEL!» dorado por `EventoTextoFlotante`
  y también `EventoSubidaNivel` (que sigue sin lector: deuda 15). La cadena completa sobre las unidades de la escena
  real está verificada por `el_enemigo_de_la_escena_muere_en_tres_golpes` (plan 047, readaptado
  en el 078 al mapa procedural) y `el_last_hit_subde_nivel_en_el_mismo_frame` (plan 067).
- **Cadena del avance de turno** (plan 038; cierre con plan 040): Espacio →
  `detectar_input_fin_turno` → `EventoFinTurno` → `gestionar_avance_turno` (incrementa
  `ColaIniciativa.indice_actual`; al agotarse la cola la reinicia a 0 y emite
  `EventoFinRondaGlobal`) → `sistema_economia_ronda` (cobra mantenimiento, suma los ingresos
  simulados de casas, recorta la tesorería a 0 en bancarrota y recarga los PA) →
  `actualizar_entorno_ronda` (avanza la ronda y alterna Día↔Noche cada 3 — plan 062).
- **Cadena de persistencia** (doc 015; planes 015/065/066, con la tienda del 093): F5/F9 →
  `detectar_input_guardado` (el **F9 está bloqueado en `Victoria`**: el gate
  `estado.get() != Victoria` evita cargar a media tienda y pisar la reserva recién reforzada) →
  `EventoGuardarCampana`/`EventoCargarCampana` →
  `sistema_guardar_campana` (vuelca `TesoreriaJugador` + las tropas del bando jugador a
  `DatosCampana` —**fusionando** los reclutas de la tienda detrás— y escribe
  `campana_guardad.ron`) / `sistema_cargar_campana` (lee el `.ron`,
  restaura la reserva y re-sincroniza la tesorería). La reserva **ya se consume**: al empezar la
  batalla, `desplegar_desde_reserva` (desde el plan 094 en `game_systems.rs`) lee el mismo
  `.ron` en el `Startup`, spawnea la oleada del doc 030 y materializa los
  veteranos en el tablero (deuda 13 cerrada, plan 066); las zonas son **cinco** — `(0,1)`,
  `(0,2)`, `(-1,2)`, `(1,1)` y `(-2,2)`, desde el plan 093— y el despliegue **consume** lo que
  despacha (`take` + `drain(..desplegados)`, el sobrante espera con traza ⚠️); la selección manual
  del despliegue queda para el doc 016.
- **Cadena del HUD** (doc 019, plan 069): `actualizar_hud_tactico` lee `TesoreriaJugador`,
  `EntornoBatalla` y `ColaIniciativa` más la ficha de la activa (`Estadisticas` +
  `PuntosAccion` + `PerfilCombate` + `Experiencia`) y reescribe los dos `Text` marcados. La barra
  superior **solo** se refresca cuando `tesoreria.is_changed() || entorno.is_changed()` (gating
  `is_changed()`: se refresca en el fotograma del cambio, no en cada frame); el panel de ficha se
  reescribe cada frame mientras la cola tenga activa; cola vacía o entidad fantasma → salida
  temprana y el texto queda intacto (sin pánico). El HUD no tiene orden cruzado con el resto de
  `Update` (lee recursos y componentes, no los escribe).
- **Cadena de las barras de vida** (doc 026, planes 087/088): el spawn de la ficha
  (`configurar_escena`, `generar_oleada_enemiga`, `desplegar_reserva_en_tablero` o tests) → `agregar_barras_vida_unidades`
  (puerta `Added<Unidad>`) engancha fondo + relleno como **hijas** (`ChildOf`), así viajan pegadas
  cuando `sincronizar_visuales_unidades` mueve la ficha; el relleno nace con el color del semáforo
  (`obtener_color_salud`) y la escala X de `vida_actual / vida_maxima`. La mitad reactiva llegó con
  el plan 088: `actualizar_barras_vida` (puerta `Changed<Estadisticas>`) reescala el relleno
  (anclado a la izquierda) y repinta el semáforo al herir o curar — el paso 026 queda completo.
- **Cadena de victoria/derrota** (doc 027, plan 089 + reset del doc 028, plan 092 + tienda del
  doc 029, plan 093 + oleada del doc 030, plan 094): una baja
  despawneada (`gestionar_bajas`) → `RemovedComponents<Unidad>` → `verificar_fin_batalla` cuenta los
  vivos por bando: **aliados 0** → `NextState(Derrota)` (💀, sin premio); **enemigos 0** → +100 de oro
  a `TesoreriaJugador`, `nivel_mapa_actual += 1` en `DatosCampana`, **un** `EventoGuardarCampana` (el
  `sistema_guardar_campana` escribe el `.ron`) y `NextState(Victoria)` (🏆). Las transiciones se
  aplican en el update siguiente (Bevy 0.20): `OnEnter` pinta el cartel
  (`mostrar_cartel_resultado` — en victoria es el **menú de la tienda de campaña** del doc 029
  §2.1: [1]/[2]/[3] con sus precios + salida con [ENTER]) y el tablero queda **congelado** — los
  siete sistemas de juego van
  con `run_if(in_state(EnCombate))` —el séptimo es la habilidad `procesar_habilidad_especial`, plan 098—, y la tienda `procesar_tienda_victoria` solo escucha bajo
  `run_if(in_state(Victoria))` (octava puerta de estado, plan 093). Salidas: **ENTER** bajo `Victoria` →
  `procesar_siguiente_batalla` → `EnCombate`, y el `OnExit(Victoria)` encadena la **cadena de reset**
  (estricta, `.chain()`): `limpiar_cartel_resultado` → `limpiar_y_preparar_siguiente_mapa` (reserva
  descansada +30 PV/fatiga 0 vía `reserva_de_supervivientes` **con los reclutas de la tienda
  fundidos detrás**, despawn del combate anterior, reset de
  `TableroTactico`/`ColaIniciativa`/`EntornoBatalla` y flag `PreparandoSiguienteMapa`) →
  `dibujar_tablero_inicial` (mapa nuevo con semilla del nivel) → `generar_oleada_mapa_nuevo`
  (spawnea la oleada escalada del doc 030 al nivel de la campaña, plan 094) →
  `desplegar_reserva_en_tablero`
  (núcleo **solo-memoria**: los veteranos descansados y los reclutas redeplegados en las **5 zonas**
  —**consumiendo** la reserva— sin que el `.ron` viejo los pise)
  → `calcular_linea_de_tiempo` (iniciativa de los nuevos combatientes). La flag anti-revictoria
  evita que el despawn de la limpieza se re-evalúe como nueva victoria (sin ella, la cadena pagaba
  300 de oro en vez de 100). La oleada enemiga escalada del mapa nuevo llega cableada con el plan
  094 (helper `generar_oleada_enemiga`, `game_systems.rs:444`).
  La otra salida es **F9** bajo `Derrota` → `sistema_cargar_campana` restaura la campaña y devuelve
  a `EnCombate` (el F9 **no** responde bajo `Victoria`: gate de `detectar_input_guardado`, plan
  093). End-to-end verificado por `la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel`
  (batería de `main`, plan 089), por `la_cadena_onexit_victoria_reemplaza_el_tablero_con_veteranos_descansados`
  (batería de `battle_end_system`, plan 092) y por
  `end_to_end_victoria_compra_enter_y_el_recluta_se_despliega` (batería de `shop_system`, plan 093).
- **Cadena de la IA enemiga** (doc 023 / GDD 07, plan 079): el pulso de `TemporizadorIA` (0.6 s)
  → `procesar_turno_ia` mira la activa de `ColaIniciativa`: si el turno es del jugador solo
  reinicia el reloj; si es enemiga evalúa tres prioridades — **P1** atacar al objetivo de menos
  vida dentro de `calcular_rango_efectivo` (emite `EventoAtaque`, lo resuelve `procesar_combate`),
  **P2** avanzar con A* (`calcular_ruta_hexagonal`) hacia la casilla libre más barata alrededor
  del enemigo más cercano (tantos pasos como PA permitan, esquivando agua y tropas), **P3**
  `EventoFinTurno` si no hay objetivos, no hay ruta o no puede pagar. Los dos mensajes los
  consumen `procesar_combate` y `gestionar_avance_turno` en el mismo fotograma o en el siguiente
  según el orden que elija Bevy (la tupla de `Update` no está encadenada — deuda 2); la
  integración de la batería de `ai_system` fija la cadena con un `.chain().after(procesar_turno_ia)`
  explícito y verifica el end-to-end (`la_ia_remata_a_un_heroe_herido_end_to_end`).
- **Orden que importa**: `calcular_linea_de_tiempo` corre en `Startup` (antes que cualquier
  `Update`, así que la regla de `AGENTS.md` de ir antes que `sistema_movimiento_tactico` se
  cumple por etapa); `procesar_combate` antes que `gestionar_bajas` (el mensaje se escribe
  y se lee en el mismo frame); `procesar_habilidad_especial` tras `procesar_combate` y **antes**
  del pipeline de muerte (`.before(gestionar_bajas)` + `.before(limpiar_cola_iniciativa)` +
  `.before(procesar_subida_nivel)`: sus bajas y sus +50 XP de golpe de gracia se consumen en el
  mismo fotograma, sin zombis de 0 PV — plan 098); `procesar_subida_nivel` tras `procesar_combate` (la subida
  resuelve en el mismo fotograma del golpe que dio la XP — GDD 04, plan 067); el picking tras
  `TransformSystems::Propagate`; y la cadena `OnExit(Victoria)` **estricta** (`.chain()`, plan
  092: los seis sistemas se tocan los recursos unos de otros y sin orden explícito Bevy
  panificaría al inicializar el schedule —el mismo patrón que la cadena de `Startup`).

## 7. Deuda visible (lo que el mapa muestra en rojo o en discontinuo)

1. ~~**El relleno de `TableroTactico` no está assertionado**~~ — **cerrada el 2026-12-06** (plan
   033; reescrita el 2026-12-12 en el plan 078): el test `dibujar_tablero_rellena_el_mapa_logico`
   verifica las 61 claves del disco procedural, el reparto de biomas 21/21/13/6 y que las 9 zonas
   de despliegue seguras del GDD 01 (5 aliadas + 4 enemigas de la oleada, plan 094) son **Llanura**
   ([batería de render](../tests/bateria-tests-render-system.md),
   bloque 1).
2. **Orden de sistemas mayormente no fijado en `Update`**: de los veintiocho registrados en `Update`,
    el cableado del doc 025 fijó con `.after()` la cadena de limpieza posterior al combate —
    `limpiar_cola_iniciativa` y `gestionar_bajas` tras `procesar_combate`, y
    `sincronizar_visuales_unidades` tras `gestionar_bajas` — y el par de vfx
    (`animar_textos_flotantes` tras `generar_textos_flotantes`); `procesar_subida_nivel` ya iba con
    `.after(procesar_combate)` desde el plan 067 (el GDD 04 exige la subida en el mismo fotograma del
    golpe que dio la XP) y el plan 098 fijó la habilidad especial con `.after(procesar_combate)` +
    tres `.before()` del pipeline de muerte (`procesar_habilidad_especial`: sus bajas y sus +50 XP
    se consumen en el mismo fotograma). El cableado del doc 027 (plan 089) añadió ocho puertas de estado
     (`run_if(in_state(...))`) — los siete sistemas del tablero se congelan fuera de `EnCombate` y
     `procesar_siguiente_batalla` solo corre bajo `Victoria`— y el plan 093 la novena
     (`procesar_tienda_victoria` bajo `Victoria`); son puertas, no orden relativo.
     El resto va en tuplas sueltas sin `.chain()` ni `before/after`: en particular
    `procesar_turno_ia` (plan 079), cuyos `EventoAtaque`/`EventoFinTurno` los consumen
    `procesar_combate`/`gestionar_avance_turno` en el mismo fotograma o en el siguiente según el orden
    que elija Bevy — el mismo patrón de deuda 2 que tuvo `EventoFinRondaGlobal` antes del plan 040.
    `AGENTS.md` exige `calcular_linea_de_tiempo` antes que `sistema_movimiento_tactico` (hoy se cumple
    por etapa: `Startup` corre antes que todo `Update`) y el picking debe ir **tras
    `TransformSystems::Propagate`**.
3. ~~**Faltan dos registros**: `dibujar_tablero_inicial` y `calcular_linea_de_tiempo`~~ —
   **cerrada el 2026-12-08** (plan 041): los tres sistemas del arranque
   (`configurar_escena`, `dibujar_tablero_inicial`, `calcular_linea_de_tiempo`) van encadenados
   en `Startup` de `main.rs`; ~~`sistema_economia_ronda`~~ ya estaba registrada desde el plan 040.
4. ~~**No hay cámara en la app**~~ — **cerrada el 2026-12-08** (plan 041): `configurar_escena`
   spawnea la `Camera2d` y las dos fichas iniciales (héroe y soldado), así que el picking y la
   emisión de órdenes ya pueden ocurrir en la app real. La emisión en escena viva se comprueba a
   mano con `cargo run`; la lógica queda cubierta por las baterías.
5. ~~**El tramo clic → orden no tiene tests**~~ — **cerrada el 2026-12-06** (plan 033): los 8
   tests de picking se reescribieron sobre el mensaje `EventoOrdenMovimiento` con el espía
   `OrdenesCapturadas` y ventana/cámara de mentira headless ([batería de render](../tests/bateria-tests-render-system.md),
   bloque 3). La emisión en la **app real** ya es posible (cámara y fichas, plan 041).
6. ~~`TableroTactico` queda vacío en la app real~~ — **cerrada el 2026-12-08** (plan 041):
   `dibujar_tablero_inicial` está registrado en `Startup`, así que el mapa nace relleno y los
   clics caen dentro del tablero.
7. `EstadoGuardia` no lo usa ningún sistema (doc 013).
8. **`CasillaBajoCursor` es código muerto**: tras el 007 nadie lo escribe ni lo lee. O lo
   consume la previsualización de rango (docs 008/013) o se borra; el mapa lo marca gris.
9. Dos cámaras → `detectar_clic_tablero` sale por `Err`: deuda que el minimapa (doc 044)
   convertirá en bug. El comportamiento **sí tiene test desde el 2026-12-06**:
   `dos_camaras_no_emite_orden` (bloque 3 de la batería de render) lo fija sobre el mensaje.
10. ~~**Avisos `unused` del WIP del 007**~~ — **cerrada el 2026-12-06** (plan 033): limpiados los
    tres (`TipoTerreno` en `combat_system.rs:2`, `transform` en `render_system.rs:9`, `pos_atk` →
    `_pos_atk` en `combat_system.rs:104`); `cargo check` ya no emite ningún `unused`. Quedan los
    avisos `dead_code` legítimos (deudas 7 y 8 y variantes sin usar).
11. ~~**`EventoFinRondaGlobal` nace sin lector**~~ — **cerrada el 2026-12-08** (plan 040):
     `sistema_economia_ronda` consume el evento con `MessageReader` (mantenimiento de no
     héroes, ingresos simulados de casas, guarda de bancarrota y reset de PA), está registrado
     en `Update` de `main.rs` y tiene 4 tests propios (bloque 4 de la batería de `game_systems`).
     Queda pendiente el diseño de los **ingresos reales** desde `TableroTactico` (hoy +30
     simulado); nota de orden: el sistema va en la tupla suelta de `Update` sin encadenar con
     `gestionar_avance_turno` (deuda 2).
  12. ~~**`gestionar_bajas` no purga la `ColaIniciativa`**~~ — **cerrada el 2026-12-08** (plan
      049): `limpiar_cola_iniciativa` (`game_systems.rs:401`) consume `EventoUnidadEliminada`,
      retira a la víctima de `orden_unidades` y reajusta `indice_actual` (los tres casos del
      doc 011 + los dos bordes de la víctima ajena y la cola vacía). Está registrado en `Update`
      entre `procesar_combate` y `gestionar_bajas`, con 5 tests propios (bloque 7 de la batería
      de `game_systems`) y la purga verificada end-to-end en la integración de `main`. Pendiente
      relacionado: `calcular_linea_de_tiempo` solo corre en `Startup`, así que una unidad
      spawnada a mitad de partida no entra en la cola.
13. ~~**La reserva de campaña se guarda pero no se consume**~~ — **cerrada el 2026-12-11** (plan
    066): `desplegar_desde_reserva` (`game_systems.rs:602`, desde el plan 094) entra en el `Startup` encadenado, lee
    `campana_guardad.ron` (o crea la escuadra base con oro 50) y despliega la reserva con la fatiga
    aplicada (`velocidad_efectiva`, −2 con suelo 1) y la elevación
    derivada del terreno (`Montana → Colina`). 6 tests propios (bloque 4 de la batería de
    `save_system`) más la cadena real ejercitada desde la batería de `main`. Desde el plan 092 el
    despliegue vive partido: el `.ron` solo se lee en `desplegar_desde_reserva` y el despliegue
    depende del núcleo solo-memoria `desplegar_reserva_en_tablero` (lo usa también la cadena de
    victoria). Desde el plan 093 las zonas son **cinco** (`MAX_UNIDADES_EJERCITO` del doc 029) y el
    despliegue **consume** la reserva (`take` + `drain`). Queda pendiente del doc 016 la
    **selección** de despliegue por el jugador (hoy las zonas y el orden vienen fijados).
14. ~~**El guardado automático de la victoria y el F9 de la derrota no existen** (GDD 08)~~ —
    **cerrada en su parte viva el 2026-12-20** (plan 089): `verificar_fin_batalla`
    (`battle_end_system.rs:40`) emite `EventoGuardarCampana` en cada victoria (el guardado
    automático del GDD 08) y el F9 del cartel de derrota funciona — `sistema_cargar_campana`
    recibe `ResMut<NextState<EstadoPartida>>` y devuelve a `EnCombate` al restaurar con éxito.
    **Queda abierta la sub-deuda del nombre**: la ruta del archivo en código es
    `campana_guardad.ron` (`save_system.rs:16`) mientras el doc 015 y el GDD 04 escriben
    `campana_guardada.ron` (decisión del humano, plan 065: se deja apuntada).
15. **`EventoSubidaNivel` nace sin lector** (doc 025): `procesar_subida_nivel` emite un evento por
    nivel subido (plan 067), pero en el juego nadie lo consume. **Cierre parcial (cableado del doc 025
    sobre el plan 085)**: el canal de números flotantes ya existe, está registrado en `main.rs`
    (`add_message` + `generar_textos_flotantes`/`animar_textos_flotantes`) y tiene emisor —
    `procesar_combate` escribe su «−X» rojo (con «¡FLANQUEO!») y `procesar_subida_nivel` el «¡NIVEL!»
    dorado, ambos por `EventoTextoFlotante`. El texto dorado de subida ya **no** depende de
    `EventoSubidaNivel`, así que la deuda se reduce a que este evento siga sin lector (los espías de
    test `SubidasDetectadas`/`NivelesDetectados` verifican la emisión): o lo consume una UI futura o se
    retira.
16. **El HUD se come los clics del tablero** (GDD 09 / doc 046): la raíz del HUD cubre el 100 % de
    la ventana y `detectar_clic_tablero` no comprueba si el cursor está sobre la UI — un clic sobre
    un panel emite también la orden de movimiento de la casilla que hay debajo. El GDD 09 pide que
    «el minimapa y el HUD no coman clics del tablero»; el bloqueo (o `Interaction` sobre los
    paneles) llega con el doc 046/minimapa.
17. ~~**La barra de vida no se encoge con el daño**~~ — **cerrada el 2026-12-20** (plan 088):
    `actualizar_barras_vida` (`render_system.rs:493`) escucha `Changed<Estadisticas>` y reescala
    el relleno (anclado a la izquierda) y repinta el semáforo al cambiar la vida; está registrada
    en `Update` de `main.rs` junto a su hermano §1 y tiene 8 tests propios (bloque 7 de la batería
    de render). El paso 026 queda completo y el GDD 03 pasa a ✅.

## Como comprobar que este mapa sigue fresco

Desde la raiz del repo (los numeros de linea de las tablas deben coincidir con estos greps):

```powershell
# recuento por categoria: 35 propias (17 Component + 9 Resource + 9 Message)
# + 28 andamios de test (OrdenPrueba, MuertesDetectadas, FlotantesDetectadas y
#   SubidasDetectadas en combat_system; OrdenPendiente, OrdenesPendientes,
#   FinsDeTurnoPendientes, FinsDeTurnoDetectados, FinsDeRondaDetectados,
#   AtaquesDetectados y MuertesPendientes en game_systems; OrdenesCapturadas en
#   render_system; GolpePendiente, FinsDeRondaDetectados, NivelesDetectados,
#   GuardadosCampanaDetectados y LanzarEscenario en main.rs; GuardadosDetectadas,
#   CargasDetectadas, OrdenGuardar y OrdenCargar en save_system; EspiaIA en
#   ai_system; GuardadosDetectados y FinsDeTurnoDetectados en battle_end_system;
#   GuardadosDetectados y OrdenGuardar en shop_system; MuertesCapturadas y
#   FlotantesDetectadas —espias Resource— en skill_system)
#   = 63 lineas
Select-String -Path src\*.rs -Pattern "derive\((Component|Resource|Message)"
# debe listar las 27 lineas de registro de PRODUCCION de main.rs (8 init_resource
# + 1 init_state + 9 add_message + 9 add_systems: el Startup encadenado con 5
# sistemas, la tupla nucleo de Update con 17 sistemas —incluida
# procesar_habilidad_especial tras procesar_combate y antes del pipeline de muerte,
# plan 098—, la tupla de persistencia/HUD/IA/cámara/tienda con 8 sistemas, la de
# vfx con 2 y procesar_subida_nivel con
# .after(procesar_combate) —y los cuatro add_systems de OnEnter/OnExit de la
# máquina de estados —el OnExit(Victoria) con cadena estricta de 6 sistemas—)
# y cuadrar con la columna «Registrado en main.rs» de la seccion 1.
# Ojo: el grep en bruto tambien pilla el modulo #[cfg(test)] de main.rs (cada test
# monta su App con init_resource/add_systems), asi que cuenta mas lineas de las 27;
# las filas de test no van a la tabla.
Select-String -Path src\main.rs -Pattern "add_systems|add_message|init_resource|init_state"
```

Si `main.rs` gana o pierde un `add_systems`, o nace/muere un `derive(Component|Resource|Message)`,
o cambia la firma de un sistema, actualiza la tabla afectada y la figura correspondiente en el
mismo commit (regla en `AGENTS.md`).
