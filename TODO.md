# TODO - Hex Tactics

Lista de tareas pendientes para completar el desarrollo del motor táctico hexagonal.

> El diseño completo del juego (reglas, números, controles) está destilado en el **GDD**: [`doc/gdd/`](doc/gdd/). Este archivo es el estado de trabajo; el GDD es el contrato de diseño.

## 📋 Estructura Básica

- [x] Crear estructura de proyecto Rust con Bevy
- [x] Configurar `Cargo.toml` con dependencias principales — Bevy `0.20.1` (fija), `pathfinding 4.17.0`, `serde 1.0` + `ron 0.8`, `tracing`
- [x] Implementar sistema de coordenadas hexagonales (q, r, s)
- [x] Documentar invariante matemático q + r + s = 0 (ver `src/hex_grid.rs`)

## 🎮 Lógica de Juego

### Coordenadas Hexagonales
- [x] Implementar estructura `HexCoord`
- [x] Crear constructor seguro que calcula automáticamente `s`
- [x] Implementar método `distancia_a()` sin raíces cuadradas
- [ ] Implementar método `distancia_lineal()` para movimiento diagonal — no existe en `src/hex_grid.rs`; el GDD no lo usa (la distancia canónica es la cúbica) → **candidato a borrar** de la lista
- [x] Añadir método para acceso a vecinos → implementado como `obtener_vecino(direccion: u8)` (ver `src/hex_grid.rs`)
- [x] Añadir `obtener_todos_los_vecinos()` (los 6 vecinos de una casilla) — 2026-11-30

### Tablero Táctico
- [x] Definir enum `TipoTerreno` (Llanura, Bosque, Montana, Casa y, desde el generador procedural del 075, **Agua**)
- [x] Crear estructura `TableroTactico` con HashMap
- [ ] Implementar método `obtener_terreno(&self, coord: &HexCoord) -> Option<&TipoTerreno>` — `TableroTactico` hoy solo tiene el campo `casillas`; el paso 010 añade el acceso → 2026-11-30
- [ ] Añadir soporte para unidades en el tablero (ocupación por casilla) → paso 010 → en parte hecho: `sistema_movimiento_tactico` ya comprueba la ocupación del destino deduciéndola de las `PosicionHex` (aliado bloquea, enemigo dispara `EventoAtaque`; plan 044), pero sigue sin haber un registro de ocupación por casilla; **`EventoAtaque` ya se consume en la partida real** (el orco de la oleada muere y `gestionar_bajas` lo despawnea, planes 046/094 — y la purga de `ColaIniciativa` tras la muerte ya existe: `limpiar_cola_iniciativa`, doc 011, plan 049); quedan pendientes los ingresos reales de casas (la IA enemiga ya actúa sola: `procesar_turno_ia`, plan 079) — 2026-12-20
- [x] Implementar sistema de movimiento por turnos → `sistema_movimiento_tactico` (mueve unidad activa y gasta 1 PA, dirección fija por ahora)
- [x] Hacer el movimiento por entrada del ratón (evento `EventoOrdenMovimiento`, ver `doc/Parte1-Esqueleto/007`) → `detectar_clic_tablero` emite el mensaje y `sistema_movimiento_tactico` lo consume — 2026-12-08

### Combate (módulo `src/combat_system.rs`) — 2026-11-30
- [x] Triángulo de rasgos `RasgoCombate` (Infantería Ligera / Distancia / Caballería) con `tiene_ventaja_rasgo` (+25 %)
- [x] Componente `PerfilCombate` (daño base, defensa base, rasgos múltiples, `bando_jugador`) y `Experiencia` (XP + nivel)
- [x] Componente `Elevacion` (Llanura 0 / Colina 1 / Montaña 2) con bono de altura **+15 %**
- [x] Flanqueo colectivo (aliados con distinto rasgo rodeando al objetivo) → `verificar_flanqueo_colectivo`
- [x] Mensajes `EventoAtaque` y `EventoUnidadEliminada` con la API de mensajes de Bevy 0.20 (`#[derive(Message)]`, `MessageReader`/`MessageWriter`, `add_message`) — migrado en el plan 018
- [x] Sistemas `procesar_combate` (resuelve ataques, daño, last-hit, XP, guarda de contraataque del 012) y `gestionar_bajas` (limpia el tablero al morir una unidad)
- [x] Tests de combate → **55 tests en `combat_system::tests`** (rasgos, altura, flanqueo, suelo de daño, cursor del reader, el bloque 7 de subida de nivel del plan 067, el bloque 8 de desbloqueo de rasgos del plan 068 y el bloque 9 de textos flotantes del plan 086), documentados en `doc/tests/bateria-tests-combat-system.md`
- [x] Registrar los sistemas y mensajes de combate en `main.rs` (hoy `combat_system` está escrito y testado pero **no montado** en el `App`) → montados: `procesar_combate` + `gestionar_bajas` en `Update` y los 2 mensajes con `add_message` — 2026-12-08
- [x] Cobertura de la muerte **en la escena real** → `el_orco_de_la_oleada_muere_en_cinco_golpes` (batería de `main`, plan 047 readaptado en 078 y 094): la cadena `gatillo → procesar_combate → limpiar_cola_iniciativa → gestionar_bajas` sobre las unidades reales — con el mapa procedural (héroe en Llanura, orco de la oleada en Llanura) el daño es 19 por golpe (25 − 6): 85 → 66 → 47 → 28 → 9 → 0, +10 XP por golpe y +50 en el last-hit (90 al héroe); además `los_enemigos_de_la_oleada_tienen_sus_estadisticas` fija los números del GDD 05 — 2026-12-20
- [x] Contraataque como sistema propio (`sistema_contraataques`, doc 012) → la mecánica está implementada, pero vive **dentro de `procesar_combate`** y no como sistema propio (la víctima supervivente a distancia 1 contraataca con `es_contraataque: true`, ×0.75; plan 054, bloque 5 de la batería de combate) — 2026-12-12
- [x] Combate a distancia (doc 013) y bonos de terreno (doc 014) → 013: puerta CASO A con el `rango_ataque` de la activa (`game_systems.rs:196`), `obtener_casillas_en_rango` (`hex_grid.rs:185`), disco rojo de alcance (`render_system.rs:284`) y resolución sin contraataque a distancia (`combat_system.rs:239`) con penalización de lluvia (`:156`); 014: `environment_system.rs` (17 tests, planes 059–063). Matiz: el ítem hablaba de «proyección de línea», pero el doc 013 no la pide — el alcance es un disco hexagonal por distancia — 2026-12-12
- [x] Subida de nivel (doc 017): `procesar_subida_nivel` (`src/combat_system.rs:323`) — umbral `100 × (nivel + 1)` con excedente conservado y bucle `while`, bonos permanentes héroes `(15,4,2)` / regulares `(10,3,1)`, curación «adrenalina» topada en vida máxima, gate `Changed<Experiencia>` y `.after(procesar_combate)` en `main.rs` (mismo fotograma del golpe que dio la XP); 6 tests de unidad (bloque 7 de la batería de combate) + `el_last_hit_subde_nivel_en_el_mismo_frame` en la escena real (plan 067) — 2026-12-11
- [x] Desbloqueo de rasgos por nivel (doc 018): `evaluar_desbloqueo_rasgos` (`src/combat_system.rs:384`) — hito nivel 2 para todas las tropas (segunda especialización: `InfanteriaLigera → Anticaballeria`, `Distancia → Cabelleria`, `Cabelleria → InfanteriaLigera`) y hito nivel 4 solo héroes (rasgo maestro `Cabelleria`), ambos con guarda `contains` antes de `push`, llamados desde el bucle `while` de `procesar_subida_nivel`; además la arista Anticaballería→Caballería en `tiene_ventaja_rasgo` (decisión del GDD 03); 8 tests nuevos (bloque 8 de la batería de combate + arista en el bloque 1, plan 068) — 2026-12-12

### Operadores Matemáticos
- [x] Sobrecargar operador `+` para suma vectorial
- [ ] Sobrecargar operador `-` para resta vectorial → sigue sin implementar (y sin tests) → 2026-11-30
- [ ] Implementar multiplicación escalar (`HexCoord * i32`)
- [ ] Añadir método `rotar_90_grados()` para rotaciones

## 🎨 Renderizado con Bevy

### Configuración Básica
- [x] Configurar ventana principal (1280x720)
- [x] Establecer título "Proyecto Hex-tactics" (el typo «Hex-tactis» se corrigió en el plan 041)
- [x] Añadir sistema de cámaras ortográficas - `configurar_escena` spawnea la `Camera2d` (plan 041); el paneo WASD/flechas, el zoom de rueda y el `C` recentra del doc 024 cableados el 2026-12-14 (`src/camera_system.rs`, planes 082/083) - 2026-12-14
- [x] Configurar sistema de coordenadas para hexágonos → `a_pixel()` **y su inversa `desde_pixel()`** implementados y testados (bloques 6 y 7 de la batería); el puente ventana → mundo del paso 006 ya existe (`detectar_clic_tablero`, que desde el 007 emite `EventoOrdenMovimiento` en vez de escribir `CasillaBajoCursor`); cámara y sistemas ya están enganchados en `main.rs` (plan 041) — 2026-12-08

### Integración con Bevy (conectar lo ya escrito)
- [x] Registrar recursos en `App`: `.init_resource::<ColaIniciativa>()` y `.init_resource::<TesoreriaJugador>()` → ya están los **8** (`main.rs:72-80`: tesorería, cola, tablero, entorno, campaña, hover, el reloj de la IA y la flag anti-revictoria `PreparandoSiguienteMapa` del reset, plan 092) — 2026-12-20
- [x] Registrar sistemas en `App`: los **37** en `main.rs`: `Startup` encadenado (`configurar_escena`, `dibujar_tablero_inicial`, `desplegar_desde_reserva`, `calcular_linea_de_tiempo`, `configurar_hud_tactico`, planes 041/046/066/069) + 27 en `Update` (veintiséis en tuplas —algunas con `.after` interno— y `procesar_subida_nivel` con `.after(procesar_combate)`, planes 067/069; las barras de vida del doc 026 —§1 y §2— entran en la tupla visual de los planes 087/088; el fin de batalla del doc 027 añade `verificar_fin_batalla` y `procesar_siguiente_batalla`, plan 089; la tienda de campaña del doc 029 añade `procesar_tienda_victoria` con `run_if(Victoria)`, plan 093) + 9 registros en los schedules `OnEnter`/`OnExit` de la máquina de estados (plan 089; el `OnExit(Victoria)` encadena **6** sistemas —cartel, reset del doc 028, mapa nuevo, **oleada del doc 030 (plan 094)**, reserva redeplegada e iniciativa— con `.chain()`, planes 092/094) — 2026-12-20
- [x] Crear/spawnar unidades de prueba (entidades con `Unidad`, `PosicionHex`, `Estadisticas`, `PuntosAccion`) → `configurar_escena` spawna cámara y despacha al enemigo según el flag `ESCENARIO_INICIAL` (`Actual`: **sin spawn propio** —desde el 094 la oleada del doc 030 aporta los enemigos—; `IaConVentaja`: el «capitán emboscado», plan 080); la reserva del jugador (héroe `(0,1)` y arquero `(0,2)`) la despliega `desplegar_desde_reserva` (planes 041/046/066; desde el 093 en **5 zonas** y consumiendo la reserva; desde el 094 muda a `game_systems.rs` y spawnea antes la **oleada** del doc 030); 14 tests en `doc/tests/bateria-tests-main.md`, incluida la muerte end-to-end del orco de la oleada, plan 047 readaptado en 078 y 094) — 2026-12-20
- [x] Definir el orden de ejecución de los sistemas (iniciativa antes que movimiento) → `calcular_linea_de_tiempo` en `Startup` corre antes que todo `Update`; de los 27 de `Update`, veintiséis siguen en tuplas sueltas (deuda 2 del mapa), la excepción es `procesar_subida_nivel` con `.after(procesar_combate)` (plan 067); el plan 089 añadió siete puertas de estado (`run_if(in_state(...))`) que congelan el tablero fuera de `EnCombate` y el plan 093 la **octava** (`procesar_tienda_victoria` bajo `Victoria`) — 2026-12-20

### Componentes Gráficos
- [x] Crear componente `HexTile` para renderizar casillas → en el roadmap se llama `CasillaVisual` (doc 005); existe en `render_system.rs:30` y lo spawnea `dibujar_tablero_inicial` (una por loseta del mapa procedural, plan 078) — 2026-12-12
- [x] Barra de vida sobre las unidades (doc 026 §1) → `agregar_barras_vida_unidades` (`render_system.rs:430`): a cada `Unidad` recién spawnada (`Added<Unidad>`) le engancha como **hijas** de la ficha el fondo oscuro y el relleno proporcional a `vida_actual/vida_maxima` (semáforo de `obtener_color_salud`, una sola malla compartida, viaja con la ficha por la jerarquía `ChildOf`); registrada en la tupla visual de `Update` de `main.rs` (plan 087, 9 tests en el bloque 6 de la batería de render) — 2026-12-20
- [x] Encoger la barra de vida al recibir daño (doc 026 §2) → `actualizar_barras_vida` (`render_system.rs:487`): al cambiar `Estadisticas` (`Changed<Estadisticas>` sobre `With<Unidad>`) reescala el relleno de la barra anclado a la izquierda (`scale.x` al porcentaje, `translation.x` al offset `−(ANCHO·(1−p))·0.5`) y repinta el semáforo de `obtener_color_salud`; el fondo queda intacto y los materiales del relleno son por unidad. Registrada en la tupla visual de `Update` junto a su hermano §1 (plan 088, 8 tests en el bloque 7 de la batería de render); cierra la deuda 17 del mapa y el paso 026 queda completo (GDD 03 ✅) — 2026-12-20
- [ ] Implementar shaders personalizados para hexágonos → no previsto: Bevy lo resuelve con `RegularPolygon` + `ColorMaterial` (docs 005 y 048) → 2026-11-30
- [ ] Añadir soporte para diferentes texturas por tipo de terreno → diseñado en 039 y 048 (Kenney Hexagon Pack, CC0) → 2026-11-30
- [ ] Crear sistema de selección visual (resaltado) → los anillos de rango ya existen con dos colores (`actualizar_indicadores_rango`: cian mover, rojo atacar, aliado bloqueado — planes 037/045, docs 008/013); queda pendiente el resaltado de la ficha seleccionada en sí

### Interfaz de Usuario
- [x] Diseñar HUD básico (turnos, unidades seleccionadas) → doc 019: barra superior + ficha de la unidad activa, `src/ui_system.rs` (plan 069, 8 tests en `doc/tests/bateria-tests-ui-system.md`) — 2026-12-12
- [ ] HUD inferior dinámico (dos columnas con controles contextuales) → doc 032, sigue 📝 (nota de desviación en el GDD 09)
- [ ] Implementar sistema de menús pausados
- [ ] Añadir botones para acciones comunes
- [ ] Crear sistema de tooltips para información contextual

## 🔍 Pathfinding y Lógica de Juego

### Algoritmos de Ruta
- [x] Añadir dependencia `pathfinding` (4.17.0 en `Cargo.toml`)
- [x] Implementar búsqueda A* para movimiento hexagonal → `calcular_ruta_hexagonal` (`pathfinding_system.rs:29`, `pathfinding::prelude::astar`) cableada en el movimiento de un clic (CASO B, plan 073) y en la previsualización bajo el cursor (plan 074); 18 tests en `doc/tests/bateria-tests-pathfinding-system.md` — 2026-12-12 (docs 020–021)
- [ ] Crear sistema de obstáculos dinámicos
- [ ] Añadir soporte para costos variables por terreno

### Sistema de Turnos
- [x] Implementar estructura de jugador/tropo activa → `ColaIniciativa` (orden + índice actual, ver `src/game_systems.rs`)
- [x] Calcular línea de tiempo por velocidad → `calcular_linea_de_tiempo()`
- [ ] Crear sistema de acciones disponibles por unidad → en parte cubierto por `PuntosAccion` y `EstadoGuardia`; la habilidad especial con `H` (doc 031) ya está implementada (`src/skill_system.rs`, plan 098: 2 PA de coste, Flecha Perforante / Vendaje de Campo); falta la UI de acciones (doc 032, HUD inferior dinámico) → 2026-12-21
- [x] Añadir lógica de puntos de acción (AP) → componente `PuntosAccion` (se gasta al moverse y se rellena al fin de ronda)
- [x] Fin de ronda: economía + reset de PA → `sistema_economia_ronda()`
- [x] Avance de turno: pasar `indice_actual` a la siguiente unidad de la cola (`gestionar_avance_turno`) → implementado en el plan 038 (Espacio → `EventoFinTurno`; al agotarse la cola, reinicio + `EventoFinRondaGlobal`) — 2026-12-08

## 💾 Persistencia y Configuración

### Guardado/Carga
- [x] Añadir dependencias `serde` y `ron` (declaradas en `Cargo.toml`; ya en uso: `DatosCampana` y `VeteranoGuardado` serializan con ellas) → 2026-11-30
- [ ] Implementar serialización para `HexCoord` — `DatosCampana`/`VeteranoGuardado` ya llevan `#[derive(Serialize/Deserialize)]` (plan 065), pero `HexCoord` en sí sigue sin derivar (doc 015) → 2026-11-30
- [x] Crear sistema de guardado de partidas → `sistema_guardar_campana` (`save_system.rs:137`, F5) montado en `main.rs`; cubre 17 tests y batería `doc/tests/bateria-tests-save-system.md` (planes 065/066/092/093; desde el 093 **fusiona** supervivientes ++ reclutas de la tienda en vez de sobrescribir la reserva). Nota: la ruta en código es `campana_guardad.ron` (`save_system.rs:16`) mientras el doc 015 y el GDD 04 escriben `campana_guardada.ron` — la discrepancia se deja apuntada (deuda 14 del mapa de arquitectura) — 2026-12-20
- [x] Implementar carga de partidas guardadas → `sistema_cargar_campana` (`save_system.rs:190`, F9); archivo ausente o corrupto → `tracing::error!` sin panic; el **F9 se bloquea en `Victoria`** (`detectar_input_guardado`, plan 093: cargar a media tienda pisaría la reserva recién reforzada) — 2026-12-20
- [x] Desplegar la reserva de veteranos al empezar la batalla (doc 016) → `desplegar_desde_reserva` (`game_systems.rs:602`, muda desde `save_system.rs` en el plan 094) encadenada en `Startup`: lee el `.ron` (o crea la escuadra base con oro 50), **spawnea antes la oleada del doc 030** (`generar_oleada_enemiga`) y despliega la reserva en las **5 zonas** `(0,1)`/`(0,2)`/`(-1,2)`/`(1,1)`/`(-2,2)` —tope `MAX_UNIDADES_EJERCITO` del doc 029, plan 093— con fatiga (`velocidad_efectiva`, −2 con suelo 1) y elevación derivada del terreno (`Montana → Colina`); desde el plan 092 el despliegue vive en el núcleo **solo-memoria** `desplegar_reserva_en_tablero` (`save_system.rs:238`), que reutiliza también la cadena `OnExit(Victoria)` del doc 028 y desde el 093 **consume** la reserva al desplegar (`drain`; el sobrante espera con traza ⚠️); 6 tests (bloque 4 de la batería de `save_system`) + cadena real desde la batería de `main`; cierra la deuda 13 del mapa de arquitectura (plan 066). Queda para el doc 016 la **selección** de despliegue por el jugador (hoy zonas y orden van fijados) — 2026-12-20

### Configuración
- [ ] Crear archivo `config.ron` con opciones por defecto
- [ ] Implementar sistema de configuración en tiempo real
- [ ] Añadir soporte para resoluciones personalizadas
- [ ] Configurar opciones de sonido/música → docs 033–036

## 🧪 Testing y Calidad

### Tests Unitarios
- [x] Escribir tests para `HexCoord::new()` → `hex_grid::tests::constructor_calcula_s_y_preserva_q_r`
- [x] Testear método `distancia_a()` con casos conocidos → 5 tests en `hex_grid::tests`
- [x] Verificar invariante q + r + s = 0 → `invariante_se_mantiene_en_rejilla` (rejilla -5..=5)
- [x] Testear operadores matemáticos (+, -) → solo `+` tiene tests (la resta aún no está implementada)
- [x] Batería completa de `hex_grid` → **37 tests** (distancia cúbica, vecinos y `VECINOS_DIRECCIONALES`, operador `+`, invariante, uso como clave de HashMap y proyección `a_pixel`), ver `doc/tests/bateria-tests-hex-grid.md` — recuento de 2026-12-12
- [x] Tests de la inversa `desde_pixel` / `redondeo_cubico` → **8 tests nuevos (bloque 7)**: valores del paso 006, ida y vuelta en disco radio 3 con dos radios, invariante y casilla más cercana por fuerza bruta sobre 1936 puntos, eje de mayor error, empates, signo de `y` y vértice común — 2026-12-05
- [x] Tests del picking `detectar_clic_tablero` → **8 tests en `render_system::tests` (bloque 3)** reescritos el 2026-12-05 sobre el contrato del 007: ya no se observa `CasillaBajoCursor` sino el mensaje `EventoOrdenMovimiento` capturado por el espía `OrdenesCapturadas`, con ventana y cámara ortográfica de mentira headless; los 4 early-returns (sin pulsación/ventana/cámara, cursor fuera), centro de casilla, casilla más cercana ±20 px con espejo de `y`, cámara desplazada +87 px y dos cámaras — ver `doc/tests/bateria-tests-render-system.md` (la batería suma **62 tests** hoy: el bloque 1 readaptado al mapa procedural de 61 losetas en el plan 078, el bloque 6 de las barras de vida del plan 087 y el bloque 7 de su actualización reactiva del plan 088)

### Tests de Integración
- [x] Crear tests para pathfinding básico → **18 tests** en `doc/tests/bateria-tests-pathfinding-system.md` (doc 020, planes 072–074) + el end-to-end de la IA que camina con A* y remata a un héroe (`la_ia_remata_a_un_heroe_herido_end_to_end`, plan 079) — 2026-12-12
- [x] Testear sistema de turnos simple → **51 tests en `game_systems::tests`** (iniciativa, movimiento/PA con sus 4 puertas del 007, ocupación del destino por bando — aliado bloquea / enemigo `EventoAtaque` — plan 044, cola vacía, unidad activa, dos órdenes por frame, cursor del reader, economía, avance de turno y la ruta A* de un clic del 073; el bloque 11 añade los **5 tests de la oleada del doc 030** del plan 094 —posiciones, escalado `nivel−1`, esqueleto/caudillo por nivel y tope 4—) con `App` + `MinimalPlugins`, documentados en `doc/tests/bateria-tests-game-systems.md` — recuento de 2026-12-20
- [ ] Verificar renderizado de tablero pequeño
- [x] Testear carga/guardado de partidas → **17 tests en `save_system::tests`** (F5/F9 emiten sus mensajes, otra tecla no emite, solo el bando jugador guarda, nombra al héroe y numera veteranos, copia la tesorería y fatiga, escribe el `.ron` en disco, ida y vuelta restaura el estado, corrupto/ausente no rompe, sin eventos no toca disco, el bloque 4 del despliegue de veteranos del plan 066 —desde el 093 con **5 zonas** y consumo—, la regresión memoria-vs-disco de `desplegar_reserva_en_tablero` del plan 092 y el gate de **F9 en `Victoria`** del plan 093), con serialización de disco por mutex global y limpieza del `.ron`; documentados en `doc/tests/bateria-tests-save-system.md` con 17 SVGs — recuento de 2026-12-20

## 📦 Documentación

### Código
- [x] Completar documentación `///` (rustdoc) de los sistemas en `src/game_systems.rs` → los 3 sistemas, componentes y recursos tienen doc comment — 2026-11-29
- [x] Completar documentación `///` de `src/combat_system.rs` y de la API de mensajes de Bevy 0.20 — 2026-11-30

### Usuarios
- [x] Crear archivo README.md básico
- [ ] Añadir sección de instalación detallada (el README ya tiene "Compilación y Ejecución" y un "Contribuir" breve; falta detalle de prerequisitos por SO)
- [x] Escribir guía de desarrollo para contribuyentes → `AGENTS.md` documenta estructura, comandos y convenciones del repo — 2026-11-29
- [ ] Crear documentación de API con rustdoc (`cargo doc`)
- [ ] Añadir ejemplos de integración con Bevy → cubierto de hecho por los 48 pasos de `doc/Parte1`–`Parte5` → marcar cuando se cierre la edición de docs → 2026-11-30

## 🚀 Features Avanzadas (Futuro)

### Mejoras Gráficas
- [x] Implementar zoom y panorámica en el tablero → `src/camera_system.rs` (`mover_camara_teclado` + `zoom_camara_raton` + tecla `C` recentra), cableadas en el `Update` de `main.rs`; 19 tests en `doc/tests/bateria-tests-camera-system.md` → 2026-12-14
- [x] Añadir efectos visuales para movimientos/ataques → números flotantes, doc 025 → 2026-12-15 (módulo `vfx_system` + 11 tests — plan 085; cableado en `main.rs` y emisor en combate: «−X»/«¡FLANQUEO!» rojo en `procesar_combate` y «¡NIVEL!» dorado en `procesar_subida_nivel`)
- [ ] Crear sistema de animaciones para unidades → sprite sheets, docs 040 y 042 → 2026-11-30
- [ ] Implementar iluminación dinámica

### Gameplay
- [ ] Sistema de línea de visión (line of sight) → relacionado con la niebla de guerra, doc 043
- [ ] Implementar área de efecto (AoE) para habilidades → docs 030–031; el Vendaje de Campo (doc 031, plan 098) ya es un AoE de radio 1 (activa + aliados a ≤1, tope vida máxima); falta el AoE de daño (p. ej. saeta en área) → 2026-12-21
- [ ] Añadir soporte para unidades aliadas/enemigas → en parte cubierto: `PerfilCombate.bando_jugador` ya diferencia bandos y el flanqueo lo usa; la IA enemiga ya actúa sola (`procesar_turno_ia`, doc 023, plan 079); falta el spawn de ambos bandos → 2026-12-12
- [x] Tienda de campaña entre batallas (doc 029) → `procesar_tienda_victoria` (`src/shop_system.rs:37`) en `Update` con `run_if(in_state(Victoria))`: [1] Soldado de Línea 60 Oro / [2] Arquero Explorador 80 Oro / [3] Raciones Médicas 40 Oro (+40 PV topado, tablero y reserva); tope de ejército **5** (`MAX_UNIDADES_EJERCITO` = aliados del tablero + **reclutas** de la reserva —el snapshot de supervivientes no cuenta doble—); gates de ejército y oro por opción (el ejército lleno no bloquea la curación); los reclutas entran en `reserva_veteranos` con `recluta: true`, el guardado y el reset los **fusionan** detrás de los supervivientes y el despliegue los **consume** en 5 zonas; cada compra emite `EventoGuardarCampana` — 2026-12-20 (plan 093; 12 tests en `doc/tests/bateria-tests-shop-system.md`)
- [x] Crear sistema de objetivos tácticos → condiciones de victoria, docs 027/028 → `src/battle_end_system.rs` (planes 089/092/093): `EstadoPartida` (`EnCombate`/`Victoria`/`Derrota`), `verificar_fin_batalla` (victoria con +100 de oro, avance de campaña y auto-guardado; derrota sin premio), cartel de resultado en OnEnter/OnExit —**en victoria, menú de la tienda**—, salto con ENTER/F9 y **reset del doc 028**: al salir de `Victoria`, `limpiar_y_preparar_siguiente_mapa` descansa la reserva (+30 PV/fatiga 0 vía `reserva_de_supervivientes`) y **funde detrás los reclutas de la tienda** (plan 093), despawnea el combate anterior, reinicia tablero/cola/entorno y levanta la flag anti-revictoria `PreparandoSiguienteMapa`; la cadena `OnExit(Victoria)` redepliega mapa nuevo y reserva descansada **solo en memoria** consumiendo la reserva (la oleada enemiga escalada queda para el doc 030); 19 tests en `doc/tests/bateria-tests-battle-end-system.md` + end-to-end en la batería de `main` — 2026-12-20

### Optimizaciones
- [ ] Implementar pooling de objetos para mejor rendimiento
- [ ] Añadir sistema de carga diferida para grandes mapas
- [ ] Optimizar cálculos de pathfinding para mapas estáticos
- [ ] Implementar compresión para guardados grandes

## 📝 Notas Técnicas

### Pendientes de Decisión
- [x] Definir sistema de coordenadas → se eligieron **coordenadas cúbicas** (q, r, s) con invariante `q + r + s = 0`
- [ ] Decidir formato final para archivos de mapa (JSON vs RON) → los guardados de campaña ya están encaminados a **RON** (`save_system.rs`, archivo `campana_guardad.ron`; el doc 015 lo nombra `campana_guardada.ron`), con `serde` en `Cargo.toml`, pero el formato de **mapas** no decide nada: el doc 022 los genera proceduralmente → 2026-11-30
- [x] Establecer convenciones de naming para direcciones hexagonales → 6 direcciones fijas en `VECINOS_DIRECCIONALES` (0-5)
- [ ] Definir estructura de paquetes para multiplayer

### Investigar
- [ ] Explorar alternativas a Bevy para renderizado 2D puro
- [ ] Evaluar librerías de UI más avanzadas
- [ ] Investigar sistemas de scripting para lógica de juego
- [ ] Analizar opciones para multiplayer en tiempo real

## 🎯 Próximos Pasos Sugeridos

> La Parte 1 (docs 001–019) está completa y la Parte 2 arrancó: todo está montado en
> `main.rs` (38 sistemas), el movimiento por ratón con ruta A*, la reserva desplegada,
> el HUD, el guardado, el tablero procedural, la IA enemiga, el fin de batalla
> (victoria/derrota del doc 027 + ciclo de mapas del doc 028), la tienda de campaña
> del doc 029, la **oleada enemiga escalada del doc 030** y las **habilidades especiales
> del doc 031** ya existen — los ítems que ocupaban esta lista hasta 2026-12-12 se
> han eliminado.

1. **Prioridad Alta**: el **paso 032** de la Parte 2 —controles dinámicos en el HUD— es el siguiente doc sin tocar (`doc/Parte2-motor-ia/`); el 031 (habilidades especiales activas) se cerró en el plan 098 (`src/skill_system.rs`); los docs van por 048 y el código cubre ya parte de la Parte 2.
2. **Prioridad Media**: deudas vivas del mapa de arquitectura: orden de los sistemas de `Update` (deuda 2) y los clics del HUD sobre el tablero (deuda 16).
3. **Prioridad Baja**: operadores `-` y multiplicación escalar, rustdoc público (`cargo doc`).

---

Última actualización: 21 de diciembre de 2026 (plan 098: **habilidades especiales del doc 031 completas** —`procesar_habilidad_especial` (`src/skill_system.rs:34`): puertas de `H` (≥2 PA, aviso naranja), Flecha Perforante (`dano_base + 12` puro al enemigo vivo más cercano por tupla `(distancia, vida)`, `EventoUnidadEliminada` a mano + 50 XP de golpe de gracia a la activa) y Vendaje de Campo (+25 topado a la activa y aliados a ≤1), cableado en el `Update` núcleo con `.after(procesar_combate)` y `.before` del pipeline de muerte bajo `run_if(EnCombate)`; 14 tests en `doc/tests/bateria-tests-skill-system.md`—; revisión anterior: plan 094: **oleada enemiga escalada del doc 030 completa** —helper `generar_oleada_enemiga` (`game_systems.rs:444`) con los números del GDD 05 (orco vel **11**, no 9), oleada también en la cadena `OnExit(Victoria)` vía `generar_oleada_mapa_nuevo` y las **9 zonas seguras** del generador alineadas con el GDD 01—; revisión anterior: plan 093: **tienda de campaña del doc 029 completa** —menú [1]/[2]/[3] bajo `run_if(Victoria)`, reclutas con flag `recluta` fusionados en guardado/reset y consumidos al desplegar en 5 zonas, F9 bloqueado en `Victoria`—; revisión anterior aún: plan 092: reset y siguiente mapa del doc 028 —reserva descansada, limpieza del tablero y cadena estricta `OnExit(Victoria)`—). Recuento contra `src/`: `hex_grid.rs` 37 + `game_systems.rs` 51 + `combat_system.rs` 55 + `render_system.rs` 62 + `main.rs` 14 + `environment_system.rs` 17 + `save_system.rs` 17 + `ui_system.rs` 8 + `pathfinding_system.rs` 18 + `map_generator.rs` 5 + `ai_system.rs` 23 + `camera_system.rs` 19 + `vfx_system.rs` 11 + `battle_end_system.rs` 19 + `shop_system.rs` 12 + `skill_system.rs` 14 = **382 passed, 0 failed**. La cámara está **cableada**: `mover_camara_teclado` (paneo WASD/flechas a 550 px/s × escala con `normalize()` en diagonal y `C` recentra a (0,0)) y `zoom_camara_raton` (rueda Line ×0.12 / Pixel ×0.002, clamp 0.45–2.50) en `src/camera_system.rs`, últimas de la tupla de `Update` (planes 082/083). El escenario inicial es conmutable por código (`ESCENARIO_INICIAL`, plan 080): `Actual` **no spawnea enemigo propio** (desde el 094 la oleada del doc 030 los aporta) e `IaConVentaja` spawnea al «capitán emboscado» (vel 16, `[Cabelleria]`, `Montana`, 65/20/7) que abre la línea de iniciativa. La IA enemiga está **cableada**: `procesar_turno_ia` automatiza el bando enemigo con prioridades atacar/avanzar/fin de turno bajo el reloj `TemporizadorIA` (0.6 s por pulso, plan 079). El generador procedural sigue cableado: `dibujar_tablero_inicial` rellena `TableroTactico` con el disco radio 4 (semilla `(nivel+1)×1042`, **9 zonas seguras** del GDD 01 —5 aliadas + 4 enemigas— forzadas a Llanura) y spawnea las 61 losetas visuales con material por bioma (plan 078, zonas alineadas en el plan 094). Las barras de vida están **completas** (doc 026): `agregar_barras_vida_unidades` engancha a cada ficha nueva su fondo + relleno proporcional a la vida (plan 087) y `actualizar_barras_vida` las encoge/repinta al cambiar la vida sobre `Changed<Estadisticas>` (plan 088, deuda 17 cerrada). Los 19 pasos de la Parte 1 están implementados (tabla de estado en `doc/Parte1-Esqueleto/readme.md`); los docs de paso van por 048 y el código cubre ya parte de la Parte 2 (A* 073/074, HUD 069, guardado 065/066, generador 075, IA 079, cámara 082/083, vfx 085/086, barras 087/088, victoria/derrota 089, reset siguiente mapa 092, tienda 093, oleada 094, habilidades 098).
