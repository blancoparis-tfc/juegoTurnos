# 🤖 Parte 2 — Motor del juego: IA, pathfinding y campaña

Guía paso a paso para convertir el prototipo de la [Parte 1](../Parte1-Esqueleto/readme.md) en una
campaña completa: navegación A*, mapas procedurales, IA enemiga autónoma, cámara libre, feedback
de combate y el ciclo victoria → tienda → siguiente mapa.

Al terminar esta parte el juego tendrá: enemigos que piensan por su cuenta, mapas amplios
(radio 4, 61 casillas) generados por semilla, cámara con paneo y zoom, números flotantes y barras
de vida, condiciones de victoria/derrota con reinicio de mapa, tienda entre batallas, oleadas
escaladas y habilidades activas.

> 💡 Esta parte asume la Parte 1 completa (001–019) y el contrato de diseño de los 48 pasos en
> [`doc/gdd/readme.md`](../gdd/readme.md). La teoría de respaldo vive en `doc/conceptos/`:
> [hex_grid](../conceptos/hex_grid/readme.md) (coordenadas cúbicas),
> [bioma](../conceptos/bioma/readme.md) (generación procedural del 022),
> [sistema_combate](../conceptos/sistema_combate/readme.md),
> [turnos](../conceptos/turnos/readme.md) y [ecs](../conceptos/ecs/readme.md).

---

## 🧭 Cómo seguir la guía

1. **Sigue los documentos en orden** (020 → 032). Cada paso asume que los anteriores ya están
   aplicados (salvo desvíos anotados en `TODO.md`).
2. **Estructura de cada documento:** explicación del concepto, código con su archivo destino y
   ejemplos prácticos verificables en consola/pantalla.
3. **Comprueba después de cada paso** con `cargo run --features bevy/dynamic_linking` y
   `cargo test` (las baterías de `doc/tests/` documentan cada mecánica nueva).
4. Al completar un paso: marcar su casilla en `TODO.md` si procede, actualizar la tabla de estado
   de abajo y pasar su mecánica de 📝 a ✅ en la matriz de trazabilidad del
   [GDD](../gdd/readme.md) (regla 1 de su mantenimiento).

---

## 🗺️ Hoja de ruta: los 13 pasos

### 🧭 Fase 1 — Navegación inteligente (020–021)

| Paso | Documento | Qué consigues |
|:----:|-----------|---------------|
| 020 | [Algoritmo de pathfinding (A*)](020-Algoritmo-pathfinding.md) | Rutas óptimas de varios pasos con el crate `pathfinding`: rodean obstáculos, respetan la ocupación y ponderan el coste por terreno y clima. |
| 021 | [Previsualización de ruta](021-previsualizacion-de-ruta.md) | Al deslizar el ratón, puntos A* sobre los hexágonos intermedios y el destino **antes** de confirmar el clic (verde si hay PA, naranja si no). |

### 🌍 Fase 2 — Mundo vivo y enemigo (022–023)

| Paso | Documento | Qué consigues |
|:----:|-----------|---------------|
| 022 | [Generación procedural de mapas](022-generacion-procedural-mapas.md) | Tableros amplios (radio 4, 61 hexágonos) por semilla: biomas orgánicos (llanura, bosque, montaña, agua) con zonas despejadas garantizadas para el despliegue. |
| 023 | [Inteligencia artificial básica (IA enemiga)](<023-INTELIGENCIA-ARTIFICIAL-BÁSICA(IA)-enemigo.md>) | Los turnos del bando enemigo (`bando_jugador == false`) se automatizan: evalúan el campo, usan el A* para rodear y atacan de forma autónoma. |

### 📷 Fase 3 — Cámara y feedback de combate (024–026)

| Paso | Documento | Qué consigues |
|:----:|-----------|---------------|
| 024 | [Control de cámara (zoom y desplazamiento)](<024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md>) | Paneo con `WASD`/flechas y zoom con la rueda sobre la proyección ortográfica — imprescindible para mapas procedurales amplios. |
| 025 | [Efectos visuales de combate (números flotantes)](<025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md>) | `Text2d` sobre el mundo hexagonal (daño recibido, avisos de flanqueo, subidas de nivel) que sube suavemente y se desvanece. |
| 026 | [Barras de vida sobre las unidades](026-BARRAS-DE-VIDA-SOBRE-LAS-UNIDADES.md) | Barra proporcional a la salud bajo cada ficha con jerarquía padre-hijo (`ChildOf`), reactiva a `Added<Unidad>` y `Changed<Estadisticas>`. |

### 🏆 Fase 4 — Campaña completa y profundidad táctica (027–032)

| Paso | Documento | Qué consigues |
|:----:|-----------|---------------|
| 027 | [Condiciones de victoria y derrota](027-CONDICIONES-DE-VICTORIA-Y-DERROTA.md) | Máquina de estados de Bevy + `RemovedComponents<Unidad>`: al aniquilarse un bando se pausa el combate, se reparte oro, se guarda solo y sale un cartel de resultado. |
| 028 | [Reinicio automático de mapa](028-REINICIO-AUTOMÁTICO-DE-MAPA.md) | `Enter` tras la victoria: limpia el tablero, reinicia el ciclo de rondas/clima, genera la topografía del siguiente nivel de campaña y despliega de nuevo al ejército veterano. |
| 029 | [Reclutamiento y tienda entre batalla](029-RECLUTAMIENTO-Y-TIENDA-ENTRE-BATALLA.md) | En `EstadoPartida::Victoria`, el oro acumulado se invierte en refuerzos especializados o en curar a los veteranos heridos. |
| 030 | [Escalado de dificultad de enemigos](030-ESCALADO-DE-DIFICULTAD-DE-ENEMIGOS.md) | Oleadas enemigas más numerosas y con más vida/daño conforme avanza la campaña, usando `nivel_mapa_actual` como factor de progresión. |
| 031 | [Habilidades especiales activas](031-HABILIDADES-ESPECIALES-ACTIVAS-EN.md) | Tecla `H`: poderes activos según el rasgo de la unidad (Vendaje de Campo / Flecha Perforante), consumen PA y reutilizan los textos flotantes del 025. |
| 032 | [Controles dinámicos en el HUD](032-CONTROLES-DINÁMICOS-EN-EL-HUD.md) | El HUD inferior muestra de forma contextual la habilidad disponible en el turno y los atajos de teclado principales. |

---

## 📊 Estado de implementación (recuento 2026-12-20)

Cruce de los 13 pasos de esta guía contra el código real: módulos de `src/` (incluidos
`pathfinding_system.rs` y `map_generator.rs`, que **no existían** al final de la Parte 1), planes
de sesión en [`doc/todo/opencode/`](../todo/opencode/) (071–083, 085, 087–089), baterías de
[`doc/tests/`](../tests/) (344 tests en verde) y [`TODO.md`](../../TODO.md).
**Hechos: 7 (020–021, 023–027) · Parcial: 1 (022) · Sin empezar: 5 (028–032).**

| Paso | Tema | Estado | Dónde está / dónde hay que hacerlo |
|:----:|------|:------:|------------------------------------|
| 020 | Pathfinding A* | ✅ | `src/pathfinding_system.rs` — `calcular_ruta_hexagonal` (`:29`, `pathfinding::prelude::astar` con costes por terreno/clima), cableado en el movimiento de un clic (CASO B, planes 072/073). 18 tests en [`bateria-tests-pathfinding-system.md`](../tests/bateria-tests-pathfinding-system.md) |
| 021 | Previsualización de ruta | ✅ | `src/render_system.rs` — `actualizar_previsualizacion_ruta` (`:309`, plan 074): puntos de ruta bajo el cursor en Z=6, verdes con PA de sobra y naranjas sin ellos; incluye la guarda de bando (`turno_de_la_ia_no_pinta_ruta`). 12 tests en el bloque 5 de [`bateria-tests-render-system.md`](../tests/bateria-tests-render-system.md) |
| 022 | Generación procedural | 🟡 | Generador **hecho y cableado**: `src/map_generator.rs` (semilla `(nivel+1)×1042`, biomas por bandas de umbral, 5 tests en [`bateria-tests-map-generator.md`](../tests/bateria-tests-map-generator.md)) + `dibujar_tablero_inicial` (`src/render_system.rs:67`) rellena `TableroTactico` y spawnea las 61 losetas (planes 075/078). **Queda**: alinear las zonas seguras — el generador fuerza 5 coordenadas y el GDD 01 define 9 (decisión D5 del plan 078, apuntado en `TODO.md` como prioridad alta) |
| 023 | IA enemiga | ✅ | `src/ai_system.rs` — `procesar_turno_ia` (plan 079): el bando enemigo (`bando_jugador == false`) actúa solo bajo el reloj `TemporizadorIA` (0.6 s por pulso) con prioridades P1 atacar en rango (1 PA), P2 avanzar con A* (tantos pasos como PA y coste de terreno permitan) y P3 fin de turno; reutiliza los mensajes `EventoAtaque`/`EventoFinTurno` del motor de Parte 1. 23 tests en [`bateria-tests-ai-system.md`](../tests/bateria-tests-ai-system.md) |
| 024 | Cámara WASD + zoom | ✅ | `src/camera_system.rs` — `mover_camara_teclado` (paneo WASD/flechas a 550 px/s × escala con `normalize()` en diagonal y `C` recentra a (0,0)) y `zoom_camara_raton` (rueda Line ×0.12 / Pixel ×0.002, clamp 0.45–2.50), cableadas en el `Update` de `main.rs` (planes 082/083). 19 tests en [`bateria-tests-camera-system.md`](../tests/bateria-tests-camera-system.md). El picking ya respetaba el desplazamiento (`camara_desplazada_cambia_la_orden_emitida`), así que el cableado fue aditivo |
| 025 | Números flotantes | ✅ | `src/vfx_system.rs` — `EventoTextoFlotante` (`:10`), `TextoFlotanteAnimado` (`:19`), `generar_textos_flotantes` (`:30`, un `Text2d` por evento con temporizador de 1.1 s `Once` y 45 px/s del GDD 03) y `animar_textos_flotantes` (`:59`, sube en Y, funde con `1 − fraction` y despawnea en `just_finished()`); 11 tests en [`bateria-tests-vfx-system.md`](../tests/bateria-tests-vfx-system.md) (plan 085). **Cableado y con emisor**: `add_message` + los dos sistemas en el `Update` de `main.rs`; `procesar_combate` escribe el «−X» rojo (con «¡FLANQUEO!») y `procesar_subida_nivel` el «¡NIVEL!» dorado. Queda fuera del paso: `EventoSubidaNivel` sigue sin lector (deuda 15 del mapa) |
| 026 | Barras de vida | ✅ | `src/render_system.rs` — §1 `agregar_barras_vida_unidades` (`:430`, plan 087): a cada ficha nueva (`Added<Unidad>`) le engancha como **hijas** (`ChildOf`) el fondo oscuro y el relleno proporcional a la vida con el semáforo de `obtener_color_salud` (una sola malla compartida); §2 `actualizar_barras_vida` (`:487`, plan 088): sobre `Changed<Estadisticas>` reescala el relleno anclado a la izquierda y repinta el semáforo. Ambos cableados en la tupla visual de `Update`. 17 tests (bloques 6 y 7 de [`bateria-tests-render-system.md`](../tests/bateria-tests-render-system.md)) |
| 027 | Victoria/derrota | ✅ | `src/battle_end_system.rs` (plan 089): `EstadoPartida` (`EnCombate`/`Victoria`/`Derrota`), `verificar_fin_batalla` con `RemovedComponents<Unidad>` (victoria: +100 Oro, `nivel_mapa_actual += 1`, auto-guardado; derrota sin premio), cartel de resultado en OnEnter/OnExit y ENTER bajo `Victoria`; el tablero se congela con `run_if(in_state(EnCombate))`. 14 tests en [`bateria-tests-battle-end-system.md`](../tests/bateria-tests-battle-end-system.md) + end-to-end en [`bateria-tests-main.md`](../tests/bateria-tests-main.md) |
| 028 | Reinicio de mapa (`Enter`) | ❌ | `Enter` ya devuelve a `EnCombate` (`procesar_siguiente_batalla`, plan 089) pero **no regenera el tablero**: faltan limpiar/volcar supervivientes con la curación del 028, la nueva semilla `(nivel+1)×1042` y la oleada escalada; `nivel_mapa_actual` hoy solo alimenta la semilla del generador. Depende del 022 |
| 029 | Tienda y reclutamiento | ❌ | La economía existe (`TesoreriaJugador`, mantenimiento por ronda — Parte 1) pero no hay forma de gastarla entre batallas ni de curar veteranos; depende del 027 |
| 030 | Escalado de dificultad | ❌ | Sin escalado: `configurar_escena` spawna un enemigo fijo (50 HP, daño 18) y no hay oleadas; depende del 028 (nueva oleada por mapa) |
| 031 | Habilidades activas (`H`) | ❌ | Sin tecla `H` ni habilidades activas; los rasgos (004/018) son pasivos (ventaja de triángulo, flanqueo). Depende del 025 (textos flotantes) |
| 032 | HUD dinámico | ❌ | El HUD es estático (barra superior + panel de unidad, plan 069, `src/ui_system.rs`); no hay barra inferior contextual. Depende del 031 |

Notas del recuento:

* **La matriz de trazabilidad del [GDD](../gdd/readme.md) está sincronizada**: 020, 021, 023, 025,
  026 y 027 como ✅ y 022 como 🟡 (las zonas seguras pendientes); el 027 pasó a **✅** el
  2026-12-20 (plan 089 — la regla de mantenimiento se firma al completar el paso, no al testearlo).
* El test `turno_de_la_ia_no_pinta_ruta` (bloque 5 de render) ya es literal desde el 023: la
  IA existe y ese test fija la guarda `bando_jugador = false` de la previsualización.
* Orden estricto de la guía: el 025 quedó **cerrado** el 2026-12-15 (módulo + 11 tests del plan 085
  + cableado en `main.rs` y emisor en combate), el **026** el 2026-12-20 (planes 087/088, §1+§2)
  y el **027** el 2026-12-20 (plan 089); el siguiente paso es el **028** (reinicio de mapa).
  `TODO.md` deja como única prioridad alta la alineación de zonas seguras (cierre del 022); la
  cámara (024) quedó cableada el 2026-12-14 (planes 082/083).
* Los módulos `pathfinding_system.rs` y `map_generator.rs` no aparecen en el árbol de
  «Resultado final» de la Parte 1 (se escribió antes de existan); la fotografía viva del registro
  está en [`doc/arquitectura/readme.md`](../arquitectura/readme.md).
