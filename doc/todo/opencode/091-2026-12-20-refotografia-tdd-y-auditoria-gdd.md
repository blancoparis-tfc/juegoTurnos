# Plan 091 - Refotografía del TDD (2026-12-20, planes 064–090) + auditoría de discrepancias con el GDD

> Fecha: 2026-12-20 · Estado: **cerrado** (push a `origin/main` hecho) · Origen: petición del humano tras cerrar el plan 090
> («actualizar la documentación tdd y comprueba si hay discrepancias con gdd»). Alcance decidido
> con el humano: **sync de lo existente** — readme + páginas 01–05 + redibujo de
> `mapa-modulos.svg` y `bucle-sesion.svg`; **sin** páginas TDD nuevas (los 8 módulos sin página
> quedan cubiertos en la tabla de 01); la auditoría contra el GDD se documenta en este plan.

## Contexto verificado (2026-12-20)

- Fotografía actual del TDD: 2026-12-11 tras los planes 049–063 (170 tests, 6 módulos). Hoy:
  **344 tests, 14 módulos, 33 sistemas** en `main.rs`, planes hasta el 090.
- Contadores obsoletos por página: 01 (hex-grid 37 ✓, game-systems 39→46, environment 17 ✓,
  combate 35→55, render 33→62, main 9→14); 03 (39→46); 04 (35→55); 05 (33→62); 02 (37 ✓).
- Módulos sin página TDD: `pathfinding_system`, `map_generator`, `ai_system`, `camera_system`,
  `ui_system`, `save_system`, `vfx_system`, `battle_end_system` → tabla compacta de 01
  (rol + piezas + tests + enlace al mapa y a la batería).
- El mapa de arquitectura está al día en HEAD (`ad97ff7`); el TDD no toca `src/`, así que el
  mapa no se retoca en esta sesión (verificado con los greps del pie del mapa en el plan 090).
- Las citas `archivo:línea` del TDD son de la fotografía 2026-12-11 y están desfasadas
  (`main.rs:39-54`, `main.rs:58-61`, `main.rs:62-66`, `main.rs:67-75`, `main.rs:76-91`,
  `main.rs:95-210` y piezas de `game_systems`/`combat_system`/`render_system`).

## Fase 1 — `doc/tdd/readme.md`

- [x] Nota de fotografía: 2026-12-20 tras los planes 064–090 (guardado 065/066, HUD 069,
      generador 075, IA 079, escenario 080, cámara 082/083, vfx 085/086, barras 087/088, fin de
      batalla 089, limpieza 090); **344 tests**; pasos cubiertos 003–027. — 2026-12-20
- [x] Tabla «Páginas»: cobertura de 01 pasa a «los 14 módulos del crate…». — 2026-12-20

## Fase 2 — Página 01 (`01-panorama-general.md`)

- [x] Tabla de los **14 módulos** con rol, piezas principales con líneas actuales y tests +
      enlace a batería (los 8 nuevos en filas compactas). — 2026-12-20
- [x] Párrafo de dependencias entre módulos actualizado (los nuevos). — 2026-12-20
- [x] «Qué registra `main.rs`»: 7 recursos + `init_state::<EstadoPartida>()`, 9 mensajes,
      cadena de Startup de 5 sistemas, 26 en `Update` (7 puertas `run_if`), 2 en
      `OnEnter`/`OnExit`; citas nuevas. — 2026-12-20
- [x] Escena: la reserva despliega al jugador (plan 066) y el enemigo sale según
      `ESCENARIO_INICIAL` (plan 080); fin de batalla con cartel (plan 089). — 2026-12-20
- [x] Bucle de un fotograma: carriles actuales (entrada→movimiento, turno, combate, visuals)
      más los canales aparte (guardado F5/F9, IA, cámara, fin de batalla). — 2026-12-20
- [x] Deudas: las vivas de la sección 7 del mapa de arquitectura (repasar cuáles siguen abiertas).
      — 2026-12-20 (vivas: 2 orden de sistemas, 7 `EstadoGuardia` muerto, 8 `CasillaBajoCursor`
      muerto, 9 dos cámaras, 15 `EventoSubidaNivel` sin lector de juego, 16 el HUD come clics;
      sub-deuda de nombrado del 14 pendiente de decisión humana)
- [x] Redibujar `mapa-modulos.svg` (14 módulos agrupados) y actualizar `bucle-sesion.svg`. — 2026-12-20

## Fase 3 — Páginas 02–05

- [x] 02 (`coordenadas`): verificar que las citas de `hex_grid.rs` siguen validas (fichero sin
      cambios funcionales desde la fotografía); si lo están, solo retocar la nota de fotografía.
      — 2026-12-20 (citas vivas; único retoque: `render_system.rs:20`→`:24` para `RADIO_HEXAGONO`)
- [x] 03 (`turnos`): contadores 39→46; citas nuevas; mención del A* (073/074) y la previsualización
      con enlace a la batería de pathfinding/render. — 2026-12-20 (CASO B reescrito como A* de un
      clic; ingresos simulados y «Arquero Recluta paga 10» señalizados)
- [x] 04 (`combate`): contadores 35→55; añadir lo posterior a la foto (emisor de vfx 086, orden
      de subida de nivel 067, disco rojo 062 si falta). — 2026-12-20 (página reescrita: 4 rasgos
      con arista 068, sección de subida de nivel y desbloqueo 067/068, vfx 086, 9 bloques)
- [x] 05 (`render`): contadores 33→62; añadir barras de vida (087/088), previsualización de ruta
      (074) y nacimiento procedural (078) según el tema de la página. — 2026-12-20 (página
      reescrita: 7 sistemas, piezas nuevas, 7 bloques de tests)

## Fase 4 — Verificación de las figuras

- [x] Parseo XML + `viewBox` de los SVG redibujados/editados; `medir-svg.py` (sin desbordes
      propios); revisión **visual** en navegador (servidor 8767, matarlo al final). — 2026-12-20
      (7 SVG del TDD parsean y pasan `medir-svg.py`; revisados en navegador: `mapa-modulos`,
      `bucle-sesion`, `pipeline-resolucion`, `flujo-de-turno`, `flujo-input-render`, `mapa-tdd`;
      servidor parado)

## Fase 5 — Auditoría de discrepancias con el GDD

- [x] Comparar cifras y reglas del TDD contra el GDD (contrato de diseño): listar en este plan
      cada discrepancia y cómo se resuelve (el TDD la señala explícitamente donde el código
      desvía del GDD, o se corrige el texto del TDD). — 2026-12-20 (lista abajo)
- [x] Las desviaciones **código↔GDD** que requieran decisión humana se apuntan aquí, sin tocar
      código (el GDD manda; el TDD fotografía). — 2026-12-20 (ninguna nueva: las vivas son las
      deudas del mapa de arquitectura y la sub-deuda de nombrado del 14, ya apuntadas en 01)

### Lista de discrepancias auditadas (2026-12-20)

1. **`RADIO_HEXAGONO` 50 (código) vs 40 (GDD 01)** — solo zoom; TDD 02 y 05 ya lo señalizan
   («Cifra del código actual… el radio solo hace zoom»). Sin acción.
2. **Ingresos de ronda +30 simulados** — GDD 05:23 («3 casas → 10 Oro = 30 (simulado)») y TDD 03
   («30 de oro simulados») lo señalizan los dos. Sin acción.
3. **GDD 03 «49 tests»** vs batería de 55 — corregido: GDD 03:6 y `TODO.md:39` → 55 (con mención
   del bloque 9 de textos flotantes del 086).
4. **TDD 04 «3 rasgos»** — el código tiene 4 desde el 068 (`Anticaballeria`); corregido en la
   reescritura de 04 y en `pipeline-resolucion.svg` (arista ampliada).
5. **TDD 04 «la subida de nivel no existe»** — existe desde 067/068; corregido (sección «Subida de
   nivel y rasgos» + pie de la figura).
6. **TDD 03 CASO B «paso a paso»** — sustituido por A* de un clic (073/074); corregido en TDD 03 y
   `flujo-de-turno.svg`. **GDD 03:19/22 contradecía** (fila «Casilla libre a distancia 1» +
   «Movimiento siempre a distancia 1 (paso a paso)») contra GDD 02 y el código → corregido a
   «ruta A* de un clic».
7. **TDD 05 `detectar_clic_tablero` sin orden explícito** — verificado en `main.rs`: sigue sin
   `.after(TransformSystems::Propagate)`; TDD 05 lo apunta como parte viva de la deuda 2 del mapa.
   Sin acción (señalizado).
8. **Escena de TDD 01** — ahora `ESCENARIO_INICIAL` (080) + `desplegar_desde_reserva` (066);
   corregido en la reescritura de 01.
9. **«Soldado paga 10»** — la unidad de reserva es «Arquero Recluta»; corregido en TDD 03 y
   `flujo-de-turno.svg`.
10. **«9 casillas» / tablero 3×3** — ahora disco procedural de 61 losetas (075/078); corregido en
    TDD 01/03/05 y `bucle-sesion.svg`.
11. **«5 mensajes»** — ahora 9 en `main.rs`; corregido en TDD 01/03.
12. **TDD 05 «4 sistemas»** — ahora 7 (previsualización de ruta y barras de vida ×2); corregido en
    la reescritura de 05 y en `flujo-input-render.svg` (leyenda con `IndicadorRuta`).
13. **Citas de GDD 03 desfasadas** — `game_systems.rs:215`→`:218`, `combat_system.rs:239-251`→
    `:259-264`; detectado además en la auditoría: `render_system.rs:284`→`:294` (bucle del disco
    rojo). Todas corregidas.
14. **`Sub`/`Mul`/`rotar` de `hex_grid` pendientes** — sigue cierto (`TODO.md`); TDD 02 lo apunta.
    Sin acción.
15. **`CasillaBajoCursor` muerto (deuda 8)** — sigue abierto; TDD 05 lo apunta. Sin acción.

Detectado pero **no corregido** (fuera del alcance de esta sesión): citas desfasadas en
`TODO.md:43` (`game_systems.rs:196`, `render_system.rs:284`, `combat_system.rs:239` y `:156`) —
quedan apuntadas aquí para una sesión futura.

## Fase 6 — Cierre

- [x] Commit corto en imperativo (docs + plan en el mismo commit). — 2026-12-20
- [x] Push a `origin/main` (confirmar con el humano antes). — 2026-12-20 (confirmado por el humano;
      `ad97ff7..2915479`)
- [x] Firmar este plan con fecha al cerrar la sesión (`— 2026-12-20`).