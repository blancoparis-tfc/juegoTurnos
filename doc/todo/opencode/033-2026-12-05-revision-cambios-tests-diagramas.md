# Plan 033 — Revisar los cambios del 007, completar tests y llevar los diagramas a «un SVG por test»

**Fecha:** 2026-12-05 · **Estado:** completado (T0–T6 firmadas; commits A `e50f03c` y B del 2026-12-06, sin push)
**Área:** `src/` (solo tests), `doc/tests/`, `doc/arquitectura/`, `TODO.md`, `AGENTES.md`

> Al ejecutarlo, copiar este archivo a `doc/todo/opencode/033-2026-12-05-revision-cambios-tests-diagramas.md`
> (convención del repo, ver `AGENTES.md` → «Planificación y todos») y firmar casillas con `— AAAA-MM-DD`.

---

## 1. Contexto: qué hay en el árbol ahora

`git diff --stat` del WIP sin commitear (paso 007 + traslados + docs de la sesión 032):

```
 AGENTES.md |  29 ++          AGENTS.md |   1 +
 TODO.md    |   6 +-          doc/gdd/readme.md | 2 +
 doc/tests/bateria-tests-render-system.md | 78 ++-----
 src/combat_system.rs  |   2 +-      src/hex_grid.rs     |  19 +-
 src/game_systems.rs   | 275 +++++++------      src/main.rs  |  28 ++
 src/render_system.rs  | 298 +++-------------------
```

Fotografía verificada hoy con comandos:

- `cargo test` → **65 passed, 0 failed** (31 `hex_grid` + 5 `game_systems` + 20 `combat_system` + 9 `render_system`).
- `cargo check --features bevy/dynamic_linking` → compila; **19 avisos** en el build normal, **10** en el de tests.
- 41 SVG en `doc/tests/bateria-tests/`, de los que **33 están referenciados** y **8 quedaron huérfanos** al retirar el bloque 3 de picking (`render-clic-*.svg`).
- Defectos de documentación encontrados al revisar:
  1. `doc/tests/bateria-tests/bateria-tests-combat-system.md` vive **dentro** de `bateria-tests/` (las otras dos baterías están en `doc/tests/`) → sus **20 enlaces relativos están rotos** (`bateria-tests/combate-*.svg`, `../gdd/03-combate.md`, …).
  2. **5 SVG ya commiteados fallan `medir-svg.py`**: `coordenada-como-clave-hashmap`, `direcciones-opuestas-d-y-d3`, `distancia-valores-conocidos`, `vecino-ida-y-vuelta-tres-iteraciones`, `vecinos-seis-casillas-distintas`.
  3. `doc/tests/medir-svg.py` revienta con `PermissionError` si le pasan un **directorio** en vez de ficheros.
  4. `game_systems::tests` (5 tests, y los 4 nuevos que se proponen) **no tiene batería documentada**: hoy solo existen los comentarios del código.

## 2. Objetivo y entregables

1. Revisar ficha a ficha los cambios del WIP del 007 en cada `src/*.rs` y decidir qué conducta nueva **merece test**.
2. Escribir los tests que falten (ramas sin cubrir del 007, relleno de `TableroTactico`, y la batería de picking reescrita sobre el mensaje).
3. Actualizar la documentación de tests: nueva batería de `game_systems`, arreglar la de combate, y tabla test↔figura en las tres restantes.
4. **Un diagrama SVG por test**, con la hoja de estilo de `AGENTES.md`, generado con geometría calculada y validado.
5. Dejar todo verde: `cargo test`, `medir-svg.py` sin desbordes/solapes, enlaces resueltos y mapa de arquitectura sincronizado.

## 3. Decisiones (acordadas con el humano el 2026-12-05)

- **D1 · Alcance del «un SVG por test» → (a) COMPLETO.** Los 76 tests (65 actuales + 11 nuevos) con figura propia: **≈37 figuras nuevas + 6 re-etiquetadas**. Es el grueso del plan.
- **D2 · Nombres → SIN renombrar las 33 existentes.** Las nuevas siguen `doc/tests/bateria-tests/<modulo>-<nombre_del_test>.svg`; la columna «Figura» de cada batería hace de mapa test↔figura, y el verificador de T5 entiende ambos patrones. Así no se rompen enlaces ni el historial de los docs.
- **D3 · Batería de picking → SÍ, ahora** (no esperar al doc 024): 6 tests de `detectar_clic_tablero` con sistema espía de `MessageReader<EventoOrdenMovimiento>` y la cámara/ventana de mentira headless del 006. Se reutilizan 6 de las 8 figuras huérfanas re-etiquetando el observable.
- **D4 · `CasillaBajoCursor`** (recurso muerto, deuda 8 del mapa): **abierto**. Este plan no borra código de producción; si se aprueba borrarlo, hacerlo **antes de T1** para no escribir nada contra él. El bloque de picking se escribe sin mencionar el recurso, así que no bloquea.
- **D5 · Duplicado `Elevacion` vs `TipoTerreno`** (`combat_system.rs:44` y `hex_grid.rs:213`): **abierto**. Solo se documenta en el GDD como cuestión de diseño; no se toca ningún enum.

## 4. Fases

### T0 — Revisión de los cambios (inventario, sin tocar nada)

- [x] Pasar `git diff` módulo a módulo y anotar en el plan, por archivo: símbolos añadidos/borrados, firmas que cambiaron y si el mapa de arquitectura ya lo refleja. **Hecho 2026-12-05**: el mapa de la sesión 032 ya refleja el WIP (20 `derive`, 7 registros en `main.rs`); `TipoTerreno` deriva `Debug, Clone, Copy, PartialEq, Eq, Hash` (`hex_grid.rs:212`) y sí lleva tests de comportamiento desde el bloque 5. — 2026-12-05
  - `hex_grid.rs`: `TipoTerreno` (pub, sin `PartialEq` extra) — ¿usa `Copy`/`Clone`? ¿hace falta test? (hoy 0 avisos de comportamiento).
  - `game_systems.rs`: `TableroTactico` pasó de `hex_grid` aquí (`:59`); `sistema_movimiento_tactico` (`:110`) gana `Res<TableroTactico>` y la rama «🚫 Clic fuera del tablero» (`:124`); `EventoOrdenMovimiento` (`:64`).
  - `render_system.rs`: `dibujar_tablero_inicial` gana `ResMut<TableroTactico>` y rellena `casillas` (`:87`); `detectar_clic_tablero` cambia `ResMut<CasillaBajoCursor>` → `MessageWriter<EventoOrdenMovimiento>` (`:155`, escribe en `:171`); borrado del bloque 3 de tests.
  - `main.rs`: 3 `init_resource`, 3 `add_message`, 5 sistemas en `Update` (uno en `Startup` pendiente).
  - `combat_system.rs`: solo el import `TipoTerreno` (sin usar → aviso).
- [x] Confirmar con `bevy-manual` (0.20.1) las firmas de `MessageWriter`/`MessageReader` y `cursor_position`/`viewport_to_world_2d` antes de escribir los espías. **Hito 2026-12-05**: no hizo falta consulta externa — el andamiaje del 006 (recuperado de `git show HEAD:src/render_system.rs`) ya compila y pasa contra la versión fijada del repo, y los espías copian el patrón `contador_muertes`/`emisor_orden` de `combat_system`/`game_systems` que está en verde. — 2026-12-05
- [x] Registrar el inventario «tests × figura × estado» como tabla en el plan (es el contrato de T4). **Hecho 2026-12-05**: los recuentos reales tras T1 quedan **79 tests** (31+10+20+18) frente a las 41 figuras; déficit exacto por módulo en la tabla de T4 actualizada. — 2026-12-05

### T1 — Tests que faltan (los necesarios, justificados)

Ramas sin cobertura detectadas leyendo `sistema_movimiento_tactico` (`game_systems.rs:117-157`):

- [x] `game_systems::tests::destino_fuera_del_tablero_no_mueve_ni_gasta_pa` — rama `:124` (🚫): el destino NO está en `TableroTactico.casillas` → no cambia `PosicionHex`, no baja `PuntosAccion`. Patrón `emisor_orden` + `OrdenPendiente`, **sin** `con_casilla`. — 2026-12-05
- [x] `game_systems::tests::destino_no_adyacente_se_descarta` — rama `:136` (⚠️ `distancia != 1`): casilla dada de alta pero a distancia 2 → no se mueve, no gasta PA. — 2026-12-05
- [x] `game_systems::tests::solo_se_mueve_la_unidad_activa_de_la_cola` — `cola.orden_unidades[cola.indice_actual]` (`:131`): dos unidades, la orden solo afecta a la activa. Fija la regla de turno que usará el 009+. — 2026-12-05
- [x] `game_systems::tests::la_orden_no_se_repite_al_siguiente_frame` — equivalente al `el_cursor_del_reader_no_repite_el_dano` de combate, pero de movimiento: el `MessageReader` no reprocesa la orden en un segundo `update()` (no gasta 2 PA). — 2026-12-05
- [x] **Extra fuera de lista**: `game_systems::tests::dos_ordenes_en_el_mismo_frame_se_procesan_en_orden` — dos clics en un fotograma llegan como dos mensajes y el bucle `for evento in read()` los encadena en orden (2 saltos, 2 PA). Y su andamiaje `OrdenesPendientes`/`emisor_ordenes`. — 2026-12-05
- [x] `render_system::tests::dibujar_tablero_rellena_el_mapa_logico` — deuda 1 del mapa: tras `tablero_listo()`, `TableroTactico.casillas` tiene **9 claves** y `(0,1) → TipoTerreno::Montana` (lo que dicta `doc/Parte1-Esqueleto/007-movimiento-unidades-con-raton.md:111`), el resto `Llanura`. **Cierra la deuda 1 del mapa.** — 2026-12-05
- [x] Bloque de picking reescrito (D3) sobre el espía `OrdenesCapturadas` de `MessageReader<EventoOrdenMovimiento>`. **Desviación**: son **8 tests, no 6** — se recuperaron también `cursor_fuera_de_la_ventana_no_emite_orden` y `dos_camaras_no_emite_orden` (documentan la rama del `cursor_position()` nulo y la deuda de la segunda cámara del minimapa, doc 044). `app_clic()` sí necesita `add_message::<EventoOrdenMovimiento>()`. — 2026-12-05
- [x] Decidir y anotar si se añade assert del `TipoTerreno` en la casilla (comportamiento 007) o se deja para el 014 (bonos de terreno). **Decidido**: el assert del tipo va dentro de `dibujar_tablero_rellena_el_mapa_logico` (`(0,1)` = `Montana`, 8 = `Llanura`); los bonos de terreno siguen siendo cosa del 014. — 2026-12-05
- [x] `cargo test` en verde con el recuento nuevo. **Desviación de cifra**: **79 passed, 0 failed** (no 76), por el test extra de `game_systems` y los 2 extra de picking. Recuento: 31 `hex_grid` + 10 `game_systems` + 20 `combat_system` + 18 `render_system`. — 2026-12-05

### T2 — Limpieza de restos del 006/007

- [x] Decisión sobre las 8 figuras huérfanas `render-clic-*.svg`: **se reutilizan las 8** (desviación: hubo 8 tests de picking, no 6 → no se borra ninguna). Re-etiquetadas el 2026-12-05 con `relabel_picking.py`: el observable pasa de `CasillaBajoCursor` a la orden emitida y los pies citan los 8 nombres nuevos. `medir-svg.py` en verde sobre las 8. — 2026-12-05
- [x] Arreglar los **3 avisos `unused`**: `TipoTerreno` (`combat_system.rs:2` → el import queda solo en `HexCoord`), `transform` (`render_system.rs:9` → `use bevy::prelude::*;` a secas), `pos_atk` (`combat_system.rs:102` → `_pos_atk` con comentario). Sin tocar lógica: `cargo test` sigue en verde y `cargo check` ya no emite ningún `unused`. — 2026-12-05
- [x] Dejar apuntados en el mapa los avisos `never constructed` que son deuda real (deuda 7 `EstadoGuardia`, deuda 8 `CasillaBajoCursor`) — no borrarlos aquí. **Hecho**: las filas de `EstadoGuardia` (tabla de componentes) y `CasillaBajoCursor` (tabla de recursos) enlazan su deuda; sigue abierto D4 (borrarlo o no) sin respuesta del humano. — 2026-12-06

### T3 — Documentación de los tests

- [x] **Nueva** `doc/tests/bateria-tests-game-systems.md`: las 9 pruebas del módulo (5 + 4 nuevas) con su tabla «qué comprueba / por qué importa / figura», andamiaje (`app_base`, `emisor_orden`, `OrdenPendiente`, `con_casilla`) y qué no cubre todavía (turnos, IA, pathfinding). **Hecha 2026-12-06**; desviación de cifra: son **10 tests** (entró el extra `dos_ordenes_en_el_mismo_frame_se_procesan_en_orden` de T1), en 4 bloques. — 2026-12-06
- [x] **Mover** `doc/tests/bateria-tests/bateria-tests-combat-system.md` a `doc/tests/bateria-tests-combat-system.md` (donde están las otras dos baterías, como dice `AGENTES.md`) y con ello arreglar sus 20 enlaces rotos; actualizar los enlaces que apuntaban a la ruta vieja (`doc/arquitectura/readme.md`, `doc/gdd/*`, `TODO.md`). **Hecho 2026-12-06** con `git mv` (sus enlaces internos ya estaban escritos para la ubicación nueva); arreglados 9 enlaces entrantes (readme de arquitectura + 5 de `doc/conceptos/sistema_combate/` + 3 de `doc/conceptos/ecs/`); los planes históricos en `doc/todo/opencode/` no se reescriben (convención). — 2026-12-06
- [x] Añadir a las cuatro baterías una columna **«Figura»** en cada fila de la tabla de tests → hace verificable el 1:1 y deja mapa de renombres si D2 cambia de opinión. **Hecho 2026-12-06** en las cuatro (hex 31 filas, combate 20, juego 10, render 18); las cifras assertionadas de combate se corrigieron leyendo los tests reales (`el_cursor_del_reader_no_repite_el_dano`: vida 24, XP +10; `atacante_ya_muerto_no_produce_nada`: vida 50, espía 0). — 2026-12-06
- [x] Actualizar `doc/tests/bateria-tests-render-system.md`: bloque 3 de vuelta (ahora sobre el mensaje), recuento 9 → 15, y nota de que la matemática del picking vive en `hex_grid` bloque 7. **Reescrito 2026-12-06**; desviación de cifra: **18 tests** en 3 bloques (9 + 1 del tablero lógico + 8 de picking), con nota del andamiaje ventana/cámara de mentira. — 2026-12-06
- [x] `TODO.md`: recuento nuevo por módulo, casilla del picking actualizada (la nota de «retirados» pasa a «reescritos sobre `EventoOrdenMovimiento`»), y pie con `cargo test` → 76. **Hecho 2026-12-06**; desviación de cifra: el pie dice **79 passed** (31+10+20+18). — 2026-12-06
- [x] `doc/arquitectura/readme.md` (regla de mantenimiento, mismo commit): columnas «Tests» de las tablas de sistemas/recursos, y deudas 1 y 5 cerradas o reescritas; figuras del mapa si cambia una relación. **Hecho 2026-12-06**: columna «Tests» en las 4 tablas, deudas 1/5/9/10 reescritas (1, 5 y 10 cerradas), `gestionar_bajas` → `:226`, greps del pie a 22 derives / 7 registros de `main.rs`. Las figuras del mapa no cambian (las relaciones ya reflejaban el 007). — 2026-12-06

### T4 — Un diagrama SVG por test

Inventario y déficit **recontados tras T1** (2026-12-05): 79 tests y 41 figuras existentes. Dos figuras de la batería de combate son explicativas del andamiaje, no de un test (`combate-andamiaje`, `combate-escenario-dorado`) → el comprobador 1:1 las lista como exentas. Las 8 huérfanas `render-clic-*.svg` se reutilizan **las 8** (hubo 8 tests de picking, no 6).

| Batería | Tests | Figuras propias hoy | Figuras nuevas |
|---|---|---|---|
| `hex_grid` | 31 | 20 | **11** |
| `combat_system` | 20 | 7 + 2 exentas | **13** |
| `game_systems` (nueva) | 10 | 0 | **10** |
| `render_system` bloques 1-2 | 10 (9 + 1 del tablero lógico) | 4 | **6** |
| `render_system` picking | 8 | 8 huérfanas | **0 nuevas**, 8 re-etiquetadas |
| **Total** | **79** | **39 útiles + 2 exentas** | **40 nuevas + 8 re-etiquetadas** |

- [x] Escribir un **script generador** en `C:\Users\blanc\AppData\Local\Temp\opencode\gen_figuras_tests.py` (desviación del nombre: `gen_figuras_tests.py` en vez de `gen_baterias.py`). Helpers `hexq(q,r)`, `pill`, `arrow`, `chip`, `caja_ase`, rejilla 3×3, `cluster` con normalización de coordenadas y pie `test: …` obligatorio; paleta de `AGENTES.md`, `viewBox` autoescalado + `width="100%"`, fondo `#0f172a` `rx="12"`. Los valores assertionados se copiaron leyendo los `#[test]` reales (pares de distancia, escala de flanqueo 25/5, x1.25/x1.15→x1.40, PA 2→1, tesorería 30−12…). — 2026-12-05
- [x] Plantilla común de cada figura: escena del `World` (hexes con las coordenadas del test), acción (flecha verde OK / roja discontinua descartada), y caja ASERCIONES con el valor exacto. Pie con nombre del test y módulo/bloque. Dos rondas de parches (`parche_fig1.py`, `parche_fig2.py`) corrigieron solapes caja↔hexes y textos dentro de cajas detectados con `medir-svg.py` + navegador. — 2026-12-05
- [x] Nombres: `bateria-tests/<modulo>-<nombre_del_test>.svg` (prefijos `hex-`, `juego-`, `combate-`, `render-`); las 41 existentes **no se renombraron** (D2). Total figures en la carpeta: **81** (41 + 40 nuevas). — 2026-12-05
- [x] Glifos seguros solo: las 40 nuevas usan únicamente ASCII, acentos españoles y `·` (auditoría de codepoints >127 sin hallazgos de riesgo); sin emoji, sin `<image>`, texto embebido. — 2026-12-05

### T5 — Herramientas de validación

- [x] Arreglar `doc/tests/medir-svg.py` para aceptar **directorios** y recorrer `**/*.svg` con `--todo`. — 2026-12-05
- [x] Añadido `doc/tests/verificar-1a1.py`: cruza `#[test] fn nombre` de `src/*.rs` ↔ filas de las baterías ↔ `.svg` en `bateria-tests/`, con lista `EXENTAS` (`combate-andamiaje`, `combate-escenario-dorado`). Reporta tests sin fila, filas sin test, filas sin figura, figuras huérfanas y citas duplicadas. Su corrida en verde depende de la columna «Figura» de T3. — 2026-12-05
- [x] Corregidos los 5 SVG que fallaban el medidor: `coordenada-como-clave-hashmap` (la triple (2,-3,-5) era inválida → (2,-3,1)), `direcciones-opuestas-d-y-d3`, `vecino-ida-y-vuelta-tres-iteraciones`, `vecinos-seis-casillas-distintas` (recolocación de etiquetas) y `distancia-valores-conocidos` (etiqueta ámbar dentro de su celda). Los 41+40 miden OK. — 2026-12-05

### T6 — Cierre y verificación (no firmar sin pasarlas)

- [x] V1 `cargo test` → **76 passed, 0 failed**; `cargo check --features bevy/dynamic_linking` sin avisos `unused`. **Hecho 2026-12-06**: desviación de cifra → **79 passed, 0 failed** (31+10+20+18); `cargo check` emite 16 avisos, todos `dead_code` legítimos (deudas 7/8 y variantes/funciones sin registrar), **cero `unused`**. — 2026-12-06
- [x] V2 Todos los SVG (41 − 2 + ≈37) parsean como XML con `viewBox` y `width="100%"`. **Hecho 2026-12-06**: los **84** de `doc/tests/bateria-tests/` parsean, todos con `viewBox` y `width="100%"`. — 2026-12-06
- [x] V3 `python doc/tests/medir-svg.py --todo` → 0 desbordes, 0 solapes (incluye `doc/arquitectura/assets/readme/`). **Hecho 2026-12-06**: `medir-svg.py doc\tests\bateria-tests doc\arquitectura\assets` → EXIT=0, todo OK. (Los fallos preexistentes en `doc/conceptos/` y `doc/gdd/` quedan fuera del alcance de este plan.) — 2026-12-06
- [x] V4 Comprobador 1:1: 0 tests sin figura, 0 figuras huérfanas. **Hecho 2026-12-06**: `verificar-1a1.py` → **1:1 EN VERDE** (79 tests / 79 filas / 79 citas / 84 figuras, 5 EXENTAS), EXIT=0. — 2026-12-06
- [x] V5 Todos los `![]()` y `[]()` de `doc/tests/*.md`, `doc/tests/bateria-tests/*.md`, `doc/arquitectura/readme.md`, `doc/gdd/*` y `TODO.md` resuelven a archivo existente (el escáner global de enlaces no debe dar ninguno real; quedan exentos los placeholders `<…>` de los planes históricos). **Hecho 2026-12-06**: 234 enlaces revisados, 0 rotos. — 2026-12-06
- [x] V6 Revisión visual en navegador de las figuras nuevas (1280 px y 900 px de ancho de preview), corrigiendo recortes, solapes y tofu. **Hecho**: revisión completada en las sesiones de T4/T5, incluidas las 3 últimas figuras corregidas (alturas/subtítulos/etiquetas) verificadas en navegador tras el arreglo; `medir-svg.py` confirma lo mismo geométricamente. — 2026-12-06
- [x] V7 Greps del pie de `doc/arquitectura/readme.md` cuadrando con sus tablas (recuento de `derive` y de registros en `main.rs`) y las líneas `archivo:línea` spot-checkeadas tras cualquier edición de `src/`. **Hecho 2026-12-06**: 22 `derive(Component|Resource|Message)` (17 propias + 5 andamios) y 7 registros en `main.rs` (3 `init_resource` + 3 `add_message` + 1 `add_systems`), reflejados en el pie; spot-check de todas las líneas citadas (incluidos los arreglos `main.rs:13→23` y `combat_system.rs:102→104`). — 2026-12-06
- [x] V8 Casillas de este plan firmadas con fecha y commit(s): uno de código (`src/*.rs` tests) y uno de docs — o uno solo si se prefiere la lectura literal de la regla «mapa y código, mismo commit». **Sin push** salvo orden. **Hecho 2026-12-06** (decisión del humano: dos commits): **A `e50f03c`** = código `src/` (WIP 007 + tests) + mapa `doc/arquitectura/` + plan 032 (regla «mapa y código, mismo commit»; de paso se coló el `git mv` de la batería de combate, rename 100% sin cambios); **B** (siguiente) = resto de docs: baterías, 84 SVG, `TODO.md`, AGENTES/AGENTS, conceptos, GDD, `verificar-1a1.py` y este plan firmado. Sin push. — 2026-12-06

## 7. Orden de trabajo sugerido y esfuerzo

T0 → T1 (tests en verde) → T2 → T5 (herramienta) → **T4 en tandas por módulo** (hex_grid → combat → game_systems → render) → T3 (docs con las cifras ya estables) → T6.
Tandas por módulo para no escribir 37 figuras de golpe ni revisarlas todas al final. Estimación: T0+T1 ≈ media sesión; T4 ≈ el grueso (una sesión larga o dos); T3+T5+T6 ≈ media sesión.

## 8. Riesgos y puntos de parada

- **Volumen**: ~40 SVG nuevos. Si en la primera tanda (hex_grid) se ve que el generador no da abasto, parar y reducir a D1=b con deuda declarada.
- **Tests de picking con cámara falsa**: dependen de detalles de Bevy (`Projection`, `RenderTargetInfo`) que `MinimalPlugins` no rellena; si al reescribirlos el andamiaje sale desproporcionado, dejar el bloque para el doc 024 (cámara real) y firmar T1 parcial.
- **Mover la batería de combate** cambia rutas: verificar los enlaces entrantes con un grep global antes de commitear.
- **Líneas citadas**: cualquier retoque en `src/` durante T1/T2 mueve números de `doc/arquitectura/readme.md`; hay que resincronizar en el mismo commit.
- **No se toca código de producción** salvo los 3 avisos `unused`: si algo pide cambiar lógica del 007, parar y preguntar.
