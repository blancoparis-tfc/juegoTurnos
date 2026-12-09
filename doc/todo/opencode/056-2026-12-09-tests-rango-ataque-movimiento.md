# 056 — Tests del alcance de ataque en `sistema_movimiento_tactico` (doc 013) + batería y mapa al día

> Plan redactado el 2026-12-09 en la conversación (modo plan) sobre el WIP del doc 013
> y ejecutado el mismo día. Correlativo del repo: el mayor existente era 055.
> **Ejecutado el 2026-12-09**; ver «Notas de ejecución» al final.

## Contexto verificado (2026-12-09)

- El WIP del 013 (sin commitear) reescribió el `match` de ocupación del destino en
  `sistema_movimiento_tactico` con letras nuevas: **CASO A** enemigo (puerta
  `distancia ≤ rango_ataque` de la activa + PA ≥ 1 → `EventoAtaque`, con mensaje
  ⚔️/🏹 según distancia), **CASO B** casilla vacía (el caminar sigue siendo paso a
  paso, `distancia == 1`, + PA ≥ 1) y **CASO C** aliado (bloquea). Antes, «distancia
  1» era puerta global y el ataque contextual era el CASO C.
- `cargo test` en verde antes de tocar nada: **131/131** — los 30 tests de
  `game_systems` pasan sin tocar porque el helper `perfil()` usa `rango_ataque: 1`
  (comportamiento melee = el viejo).
- Nadie más lee `rango_ataque` en `src/` (grep): la mitad visual del 013 (anillos
  rojos por rango con `obtener_casillas_en_rango` en `actualizar_indicadores_rango`)
  **no existe todavía** — fuera de alcance de este plan.
- Docs con letras/puertas viejas que este cambio deja: la batería de `game_systems`
  (CASO B/C al revés, puertas «es vecina → hay PA»), tres referencias cruzadas del
  render («el CASO B del movimiento»), la tabla honesta de
  `doc/conceptos/sistema_combate/readme.md:121` («❌ no existe el campo») y el mapa
  ECS (fila del movimiento + referencias de línea desfasadas).
- Referencias de línea del mapa ECS desfasadas (verificadas con grep sobre el árbol
  de trabajo): `combat_system.rs` (+1 en siete filas vivas, corridas por el campo
  `rango_ataque` del WIP) y `game_systems.rs` (las cabeceras `:9`–`:74` ya venían
  desfasadas +2 en HEAD; `:260`/`:299`/`:311`/`:354` corrieron +14/+17 con el WIP).
  Las notas de deudas **cerradas** 10 y 12 citan líneas como quedaron al cerrarlas:
  son records históricos y **no se tocan** (mismo criterio que los planes de
  `doc/todo/opencode/`).
- El renombre propuesto en la conversación era `melee_no_ataca_a_distancia_2`, pero
  el repo exige identificadores en español → el nombre final es
  **`cuerpo_a_cuerpo_no_alcanza_a_distancia_2`** (además fija que lo que cae es el
  *alcance*, no la vecindad).

## Reglas del repo que aplican

- Tests con `MinimalPlugins`, nunca `DefaultPlugins`; nombres en español sin tildes.
- Regla 1:1: cada test → fila en la batería + figura SVG (`verificar-1a1.py` → 0).
- SVG: estilo de la batería de `game_systems` (fondo `#0f172a`, `rx="12"`, paleta
  cian/rojo/ámbar), `viewBox` + `width="100%"`, prefijo `juego-`; verificación XML +
  `medir-svg.py` + revisión visual (Edge headless sobre los PNG).
- El mapa ECS se sincroniza en el mismo cambio que lo afecta (regla AGENTS.md):
  aquí, además, sus referencias de línea estaban desfasadas y el propio documento
  exige que cuadren con los greps del final.
- Commit solo con OK explícito del humano.

## Fase 0 — Base

- [x] `git status` registrado (2026-12-09): árbol con dos temas sin commitear (055 de
      `hex_grid` y el WIP 013 en `combat_system`/`main`/`game_systems`); este plan
      trabaja **encima del WIP**, como el 055 sobre su método.
- [x] `cargo test` en verde: **131/131** (2026-12-09).
- [x] Grep de consumidores de `rango_ataque`: solo `game_systems.rs` (la puerta del
      CASO A) y los helpers de test; ningún sistema de render lo lee aún.

## Fase 1 — Adaptar el código y los tests del Bloque 6 (letras CASO + renombre)

Sin tocar la lógica del WIP (solo comentarios, un renombre y mensajes de aserción):

- [x] Doc del sistema (l. 121-131): «Siete puertas … 4. vecino … 5. PA … 6. aliado …
      7. enemigo» → puertas 1-3 iguales + desenlace del `match` con las tres ramas
      (CASO A alcance+rango, CASO B paso a paso, CASO C aliado).
- [x] Comentario «un melee (rango 1)» (l. 226) → «una unidad de cuerpo a cuerpo
      (rango 1)» (español).
- [x] Cabecera del Bloque 6: «(CASO B aliado / CASO C enemigo)» → «(CASO C aliado /
      CASO A enemigo)».
- [x] `destino_con_aliado_bloquea_sin_gastar_pa`: doc «CASO B:» → «CASO C:».
- [x] `destino_con_enemigo_ataca_en_lugar_de_mover`: doc «CASO C:» → «CASO A:» (+
      matiz: distancia 1 cabe en cualquier rango ≥ 1).
- [x] **Renombre** `enemigo_a_distancia_no_se_ataca` →
      `cuerpo_a_cuerpo_no_alcanza_a_distancia_2` + doc reescrito (la puerta ya no es
      «vecindad antes que ocupación» sino `distancia ≤ rango_ataque` **dentro** del
      CASO A) + mensajes de aserción («cae por vecindad» → «cae por alcance») +
      comentario en línea («el limite que falla es la vecindad» → «el alcance»).
- [x] `sin_pa_no_hay_ataque_contextual`: doc reescrito (la puerta de PA vive dentro
      del CASO A, tras la comprobación de rango; el CASO B tiene la suya).
- [x] Doc de `app_movimiento()`: «emite `EventoAtaque` en el CASO C» → CASO A (+ la
      usan los bloques 6 y 8).
- [x] `render_system.rs` (l. 1181): «coherente con el CASO B del movimiento» →
      «CASO C» (referencia cruzada desfasada por el cambio de letras).

## Fase 2 — Bloque 8 «Rango de ataque (`rango_ataque`, doc 013)» en `src/game_systems.rs`

Andamiaje: helper nuevo `perfil_con_rango(bando_jugador, rango_ataque)`; `perfil()`
queda como delegada (`perfil_con_rango(bando, 1)`). Espía reutilizado:
`AtaquesDetectados`. Origen y cadena: dirección 0 (pasos axiales `+1 q`), casillas
de la ruta registradas con `con_casilla` para que la puerta que se prueba sea el
alcance, no la existencia.

| # | Test (`#[test] fn`) | Qué fija | Aserciones clave |
|---|---|---|---|
| 1 | `arquero_dispara_a_distancia_dos` | el CASO A nuevo: rango 2 alcanza distancia 2 | PA 2 → 1, la activa **no se mueve**, 1 `EventoAtaque` con `(activa, enemiga)` |
| 2 | `arquero_no_dispara_fuera_de_rango` | la cota superior `distancia ≤ rango` | enemiga a distancia 3: 0 ataques, PA 2, sin mover |
| 3 | `arquero_ataca_tambien_a_distancia_uno` | el rango cubre 1..=N (no solo el borde) | enemiga adyacente: sí dispara (1 PA + 1 `EventoAtaque`); el contraataque a distancia 1 lo fija `procesar_combate` (012), no este sistema |

El caso «melee a distancia 2» ya lo cubre el test renombrado de la Fase 1 → no se
duplica. Los 131 preexistentes deben seguir en verde sin tocar aserciones.

## Fase 3 — Figuras 1:1 (3 SVG nuevas + 1 renombre)

- [x] `juego-arquero_dispara_a_distancia_dos.svg` — cadena de 3 hexes (dirección 0),
      arquero cian en el origen, enemiga roja a distancia 2, flecha sólida +
      «distancia 2 = rango 2» (2026-12-09).
- [x] `juego-arquero_no_dispara_fuera_de_rango.svg` — cadena de 4 hexes, enemiga a
      distancia 3, línea discontinua + ✗ + «distancia 3 > rango 2» (2026-12-09).
- [x] `juego-arquero_ataca_tambien_a_distancia_uno.svg` — dos hexes (misma geometría
      diagonal que la figura del CASO A del bloque 6), flecha sólida (2026-12-09).
- [x] Renombre `juego-enemigo_a_distancia_no_se_ataca.svg` →
      `juego-cuerpo_a_cuerpo_no_alcanza_a_distancia_2.svg` + contenido al día
      (título, CASO A, «distancia 2 > rango 1», pie con el nombre nuevo) (2026-12-09).
- [x] Todos: XML válido + `viewBox`, `python doc\tests\medir-svg.py` OK, revisión
      visual (Edge headless → PNG → lectura) — 2026-12-09.

## Fase 4 — Documentación

- [x] `doc/tests/bateria-tests-game-systems.md`:
  - cabecera: 30 → **33** tests; «de 117 totales del crate» → **134** (recuento real:
    el 117 quedó obsoleto con los planes 054/055); puertas nuevas: «casilla existe → la
    activa tiene posición → alcance (`rango_ataque` para atacar, distancia 1 para
    caminar) → hay PA»; mención del Bloque 8;
  - párrafo introductorio: añadir el Bloque 8 (rango de ataque, doc 013);
  - «Cómo ejecutarlos»: ejemplo `cargo test game_systems::tests::arquero`;
  - tabla de andamiaje: fila `app_base` (CASO C → CASO A), fila `perfil` (5 campos,
    alcance 1, delegada en `perfil_con_rango`), fila nueva `perfil_con_rango`, fila
    `AtaquesDetectados` (CASO C → CASO A), fila `app_movimiento` (5 → 8 tests,
    bloques 6 y 8);
  - Bloque 2: intro de puertas («es vecina» pasa a ser solo del camino; el ataque a
    distancia vive en el Bloque 8);
  - Bloque 6: título e intro con las letras nuevas; filas: aliado (CASO C), enemigo
    (CASO A), fila renombrada `cuerpo_a_cuerpo_no_alcanza_a_distancia_2` (figura y
    texto nuevos), `sin_pa_no_hay_ataque_contextual` (puerta de PA dentro del CASO
    A); galería: entrada renombrada;
  - sección nueva «Bloque 8 — Rango de ataque (`rango_ataque`, doc 013)»: intro +
    tabla de 3 filas + 3 figuras en la galería;
  - «Qué NO cubre todavía»: el rango **no** abre el movimiento (seguir siendo paso a
    paso); los anillos rojos por rango (mitad visual del 013) no existen;
    `procesar_combate` no distingue alcance (el contraataque solo a distancia 1, 012);
  - «Relación con el resto»: doc 013 + [batería de `hex_grid`](bateria-tests-hex-grid.md)
    bloque 8 (`obtener_casillas_en_rango` será el consumidor de los anillos rojos).
- [x] `doc/tests/bateria-tests-render-system.md`: dos «CASO B del movimiento» →
      «CASO C» (l. 153 y fila `vecino_aliado_bloquea_el_anillo`).
- [x] `doc/arquitectura/readme.md` (mapa ECS):
  - cabecera: «118 tests» → **134**; la frase del movimiento gana el alcance
    («enemigo a distancia ≤ `rango_ataque` dispara `EventoAtaque` — WIP 013»);
  - fila `sistema_movimiento_tactico`: puertas nuevas (CASO A/B/C) + Tests «bloques
    2-3 (8), 6 (5) y 8 (3)» + línea recalculada con grep;
  - fila `PerfilCombate`: consumidor `sistema_movimiento_tactico` gana «y
    `rango_ataque` de la activa (alcance del ataque, doc 013)»; Tests «bloques 6 y 8»;
  - fila `EventoAtaque`: CASO C → CASO A (+ alcance) y línea recalculada;
  - §6 cadena del turno: «vecindad» → «alcance (`rango_ataque` para atacar,
    distancia 1 para caminar)»;
  - **todas** las referencias `archivo:línea` vivas recalculadas con grep tras los
    edits de código (se listan en las Notas de ejecución);
  - deudas cerradas 10 y 12: **sin tocar** (records históricos).
- [x] `doc/conceptos/sistema_combate/readme.md` (tabla honesta, l. 121): «❌ no
      existe el campo» → «⚠️ el campo existe en `PerfilCombate` y
      `sistema_movimiento_tactico` lo usa como alcance del ataque (WIP 013); el daño
      de `procesar_combate` aún ignora la distancia».
- [x] `python doc\tests\verificar-1a1.py` → salida **0** (game_systems tests=33,
      filas=33).

## Fase 5 — Verificación final

- [x] `cargo test` → **134/134** esperado (131 + 3).
- [x] `verificar-1a1.py` → 0.
- [x] SVG: XML + `medir-svg.py` + visual (Fase 3).
- [x] Grep de frescura del mapa ECS (comandos del final de
      `doc/arquitectura/readme.md`): las líneas de las tablas cuadran con el código.

## Fase 6 — Cierre

- [x] Firmar las casillas de este plan con fechas reales (2026-12-09).
- [ ] Commit **solo con OK explícito**: el árbol seguirá teniendo dos temas —
      (a) 055 `hex_grid` (tests + batería + figuras + plan) y (b) 013 WIP + este plan
      (campo, valores de escena, helpers, alcance del movimiento, tests del Bloque 8,
      baterías, mapa ECS y concepto de combate). Propuesta de dos commits; **pendiente
      de OK**.

## Notas de ejecución (2026-12-09)

- **Todo ejecutado el 2026-12-09**, sin desvíos de lógica del WIP: fases 1-5 completas,
  fase 6 solo pendiente del commit (esperando OK explícito).
- `cargo test`: 131 → **134/134** en verde (`game_systems::tests` = 33). Los 3 tests
  nuevos pasaron a la primera; ninguno de los 131 preexistentes tocó aserción.
- Renombre de la figura vía `Move-Item` (git lo detectará como rename en el commit).
- **Referencias `archivo:línea` recalculadas con grep tras los edits de código**
  (todas vivas del mapa ECS): `game_systems.rs` Unidad 9→11, PosicionHex 12→14,
  Estadisticas 16→18, PuntosAccion 24→26, EconomiaUnidad 31→33, EstadoGuardia 37→39,
  TesoreriaJugador 46→48, ColaIniciativa 52→54, TableroTactico 59→61,
  EventoOrdenMovimiento 64→66, EventoFinTurno 70→72, EventoFinRondaGlobal 74→76,
  sistema_movimiento_tactico 135→**138** (el doc nuevo sumó 3 líneas),
  sistema_economia_ronda 260→281, detectar_input_fin_turno 299→320,
  gestionar_avance_turno 311→332, limpiar_cola_iniciativa 354→375; `combat_system.rs`
  procesar_combate 91→92, gestionar_bajas 269→270, Experiencia 35→36, Elevacion 44→45,
  EventoAtaque 66→**67** (venía desfasada), EventoUnidadEliminada 76→77;
  `render_system.rs` dibujar_tablero_inicial 53→54 (casillas 92→93),
  sincronizar 125→126, detectar_clic 159→160, CasillaVisual 25→26, IndicadorRango
  28→29, CasillaBajoCursor 38→39; `main.rs` spawns de Unidad 102/138/172→105/142/177.
  Las deudas cerradas 10 (`combat_system.rs:2` y `:104`) y 12 (`game_systems.rs:354`)
  se dejaron como records históricos, sin tocar.
- Frescura del mapa: grep de derives = 32 líneas (20 propias + 12 andamios), cuadra
  con el comentario del final del mapa; los registros de `main.rs` no cambiaron.
- `verificar-1a1.py`: **1:1 EN VERDE** (game_systems tests=33 filas=33; resto intacto).
- `medir-svg.py`: 4/4 OK (3 `arquero_*` + `cuerpo_a_cuerpo_*`); revisión visual con
  Edge headless → PNG → lectura: las 4 limpias (sin solapes ni desbordes).
- Detalle menor del doc del sistema: la reescritura de las «siete puertas» lo dejó en
  «Puertas antes de autorizar nada» con la numeración 1-3 + desenlace del `match`
  (CASO A/B/C), como pedía la fase 1.
- Pendientes que siguen esperando OK del humano (sin tocar): enlace del bloque 8 de
  `hex_grid` desde `discos-y-anillos-de-rango.md` y la fila obsoleta de
  `guarda-y-contraataque.md` §1.

## Fuera de alcance

- La mitad visual del 013: anillos rojos por `rango_ataque` en
  `actualizar_indicadores_rango` (primer consumidor de `obtener_casillas_en_rango`,
  bloque 8 de la batería de `hex_grid`) — llega con su propio plan.
- Cambiar la lógica del WIP: solo se prueba la existente (si un test destapara un
  desvío contra el 013/GDD 03, se para y se pregunta).
- `procesar_combate` a distancia (el daño no distingue alcance; el contraataque solo
  existe a distancia 1, doc 012): llega con el resto del 013.
- Los syncs opcionales aún sin OK del humano: enlace del bloque 8 de `hex_grid` desde
  `discos-y-anillos-de-rango.md` (pendiente del 055) y la fila obsoleta de
  `guarda-y-contraataque.md` §1 («aún no tiene el campo `es_contraataque`»).
- Commits: en pausa hasta el OK explícito.