# 055 — Tests del método nuevo `obtener_casillas_en_rango` en `hex_grid.rs` + batería al día

> Plan redactado el 2026-12-09 (modo plan) como 048 en `.opencode/plan` y copiado a
> este correlativo del repo al ejecutarlo (el mayor existente era 054).
> **Ejecutado el 2026-12-09**; ver «Notas de ejecución» al final.

## Contexto verificado (2026-12-09)

- `src/hex_grid.rs` tiene **un único hunk sin commitear** (+26 líneas): el método nuevo
  `obtener_casillas_en_rango(&self, alcance: u32) -> Vec<HexCoord>` (l. 184). Es el
  **séptimo método público** del módulo; los otros seis ya tienen batería (31 tests,
  bloques 1-7).
- El método es una **traducción fiel del código canónico del paso 013**
  (`doc/Parte1-Esqueleto/013-Sistema-combate-distancia.md`): disco de radio N sin
  raíces, bucle cúbico `dr ∈ [max(−N, −dq−N), min(N, −dq+N)]`, y **excluye el centro**
  (`if dq == 0 && dr == 0 { continue; }`) — la casilla donde ya está la unidad. La
  geometría coincide con el GDD 03 (`doc/gdd/03-combate.md`) §Geometría
  (l. 72) y con la página de concepto
  `doc/conceptos/hex_grid/discos-y-anillos-de-rango.md`.
- **Cobertura de tests: cero.** Nadie fija hoy la exclusión del centro, los conteos
  (`3N(N+1)`: 6, 12, 18, 24…), la coincidencia con el anillo de vecinos en N=1, la
  ausencia de duplicados ni la traslación respecto de un origen arbitrario.
- El método **aún no lo consume nadie en `src/`** (lo usarán 013 indicadores rojos,
  008 discos de movimiento y 022 generación procedural): los tests son la primera
  fijación del contrato.
- Erratas introducidas al copiar del 013 (el doc original está bien escrito):
  «coorde**n**as» → «coordenadas» (doc del método), «donde está **para** la unidad» →
  «donde está **parada** la unidad» (texto del 013), «sym**e**tría» → «simetría».
- Tests de `hex_grid` son **puros**: sin `App`, sin `MinimalPlugins`, sin Bevy — solo
  `HexCoord` y los helpers del módulo de test (`disco_cubico`, ya existe en el bloque 7
  y sirve de oráculo).
- Regla **1:1**: cada test necesita fila en `doc/tests/bateria-tests-hex-grid.md` y su
  figura SVG en `doc/tests/bateria-tests/` (prefijos existentes del módulo: `hex-`,
  `vecino-`, `vecinos-`, `distancia-`, `pixel-`, `coordenada-`, `direcciones-`,
  `desigualdad-`). El bloque nuevo propone prefijo **`rango-`**.

## Reglas del repo que aplican

- Nombres de test en español **sin tildes**, estilo de los actuales
  (`obtener_todos_los_vecinos_excluye_el_origen`).
- SVGs: hoja de estilo común (fondo `#0f172a`, `rx="12"`, paleta de `AGENTES.md`),
  `viewBox` + `width="100%"`, prefijo `rango-`, verificación XML + `medir-svg.py` +
  revisión visual en navegador (Edge headless, limpiar temporales).
- Al abrir la sesión: greps del pie del mapa ECS y **pregunta** sobre actualizarlo
  (AVISO: este cambio es puro módulo de geometría, no toca sistemas; lo probable es
  «no hay nada que sincronizar», pero se pregunta igual — regla AGENTS.md).
- Commit solo con OK explícito del humano.

## Fase 0 — Base

- [x] `git status` registrado (2026-12-09): el único cambio era el WIP del método en
      `src/hex_grid.rs`; los tests se escribieron **encima de ese WIP**, como en el
      plan 054.
- [x] `cargo test` en verde antes de tocar nada: **125/125** (2026-12-09).
- [x] Greps del mapa ECS (2026-12-09): sin nada que sincronizar — ver Notas de ejecución.

## Fase 1 — Erratas del WIP (sin tocar la lógica)

- [x] `src/hex_grid.rs` (2026-12-09): «coordenas» → «coordenadas», «donde está para la
      unidad» → «donde está parada la unidad» (fidélizante con el 013), «symetria» →
      «simetría»; además se añadió la línea en blanco que faltaba antes del doc.
- [x] `cargo test` en verde tras las erratas: no se ejecutó por separado (solo son
      comentarios); la primera ejecución posterior fue la del bloque 8 — los 125
      preexistentes verdes + 1 fallo nuevo, corregido (ver Notas de ejecución).

## Fase 2 — Bloque 8 «Disco de rango (`obtener_casillas_en_rango`)» en `src/hex_grid.rs`

Sin andamiaje nuevo: tests puros de geometría. Helper reutilizado: `disco_cubico`
(el oráculo por predicado del bloque 7).

Origen común: `(1,1,-2)` (el de los tests de vecinos) y, para traslación, `(3,-2,1)`.

| # | Test (`#[test] fn`) | Qué fija | Aserciones clave |
|---|---|---|---|
| 1 | `rango_1_es_el_anillo_de_vecinos` | N=1 == anillo de radio 1 ya fijado en el bloque 3 | 6 casillas; mismo **conjunto** que `obtener_todos_los_vecinos()` (comparación como sets, el orden no es contrato) |
| 2 | `rango_cuenta_las_casillas_del_disco_sin_centro` | la fórmula `3N(N+1)` del concepto | N=0 → 0; N=1..4 → 6, 12, 18, 24 |
| 3 | `rango_nunca_incluye_el_centro` | la exclusión del 013 | para N=1..4 y varios orígenes: el origen **no** está entre los resultados y todas las distancias `≥ 1` |
| 4 | `rango_coincide_con_el_predicado_distancia` | el disco es exactamente `{c : 0 < distancia_a(c) ≤ N}` | oráculo `disco_cubico` sin centro == resultado, para N=2 y N=3 (comparación como sets) |
| 5 | `rango_es_invariante_a_traslacion` | el método es relativo al receptor, no al origen | resultado desde `(3,-2)` == resultado desde `(0,0)` desplazado; y las coordenadas devueltas cumplen `q+r+s = 0` |
| 6 | `rango_no_repite_casillas` | sin duplicados (el borde cúbico no pisa esquinas dos veces) | `HashSet::from(&resultados).len() == resultados.len()` para N=2..4 |

> **⚠️ Corrección al ejecutar (2026-12-09).** Los conteos «6, 12, 18, 24» (en el
> Contexto de arriba y en la fila 2) eran la serie del **anillo** suelto (`6N`), no la
> del disco. El disco sin centro es `3N(N+1)` → **6, 18, 36, 60**. El test lo destapó
> al primer `cargo test` (`left: 18, right: 12`) y los valores correctos quedaron en
> el test, la figura y la batería. La lógica del método nunca cambió.

Notas de diseño:

- **El orden del `Vec` no se afirma** (es detalle de implementación: `dq` ascendente);
  los tests comparan como conjuntos. Anotar en «Qué NO cubre todavía».
- Recalcular cada cuenta contra la página de concepto antes de fijar asserts (la
  fórmula sin centro es `3N(N+1)`: 6/12/18/24; con centro sería +1).
- El test 4 da doble valor: valida el bucle acotado **y** que `distancia_a` y la cota
  cúbica son la misma métrica (coherencia entre bloques 2 y 8).

## Fase 3 — Figuras 1:1 (6 SVGs nuevos `rango-*.svg`)

- [x] `rango-1-es-el-anillo-de-vecinos.svg` — el disco N=1 sobre el anillo de 6 del
      bloque 3: misma diana, dos nombres (2026-12-09).
- [x] `rango-cuenta-las-casillas-del-disco-sin-centro.svg` — columnas N=0..4 con los
      conteos **0/6/18/36/60** (corregidos, ver la nota de la Fase 2) y la fórmula
      `3N(N+1)` (2026-12-09).
- [x] `rango-nunca-incluye-el-centro.svg` — disco N=2 con la casilla central tachada
      (2026-12-09; reescrita una vez: el ✗ había caído en la casilla equivocada).
- [x] `rango-coincide-con-el-predicado-distancia.svg` — el bucle acotado frente al
      filtro por `distancia_a ≤ N` produciendo el mismo conjunto (2026-12-09).
- [x] `rango-es-invariante-a-traslacion.svg` — el mismo disco desde dos orígenes,
      desplazado rígido (2026-12-09).
- [x] `rango-no-repite-casillas.svg` — anillos 1+2 (18 hexes: 6+12) alrededor del
      centro excluido (2026-12-09; el plan decía «N=3 completo», pero 18 hexes son
      N=2 — la figura y el test afirman N=2..4).
- [x] Todos: XML válido + `viewBox`, `python doc\tests\medir-svg.py` OK (6/6),
      revisión visual en navegador (Edge headless, 6/6 limpias, temporales borrados)
      — 2026-12-09.

## Fase 4 — Documentación

- [x] `doc/tests/bateria-tests-hex-grid.md` (2026-12-09):
  - sección nueva «Bloque 8 — Disco de rango (`obtener_casillas_en_rango`)»: intro
    (método del 013, disco **sin centro**, fórmula `3N(N+1)`, enlace a
    [`discos-y-anillos-de-rango.md`](../conceptos/hex_grid/discos-y-anillos-de-rango.md))
    + tabla con las 6 filas + galería de las 6 figuras + nota de las tres cuentas
    (disco/con centro/anillo);
  - cabecera actualizada: 31 → **37** tests del módulo (el crate: 125 → **131**);
    ejemplo `cargo test hex_grid::tests::rango` añadido a «Cómo ejecutarlos»;
  - «Relación con el resto del proyecto»: la línea «anillos de rango (013)» pasa de
    futura a respaldada por código y tests (bloque 8);
  - «Qué NO cubre todavía»: añadidos el **orden del `Vec`** (no fijado a propósito) y
    el **recorte por mapa** (`TableroTactico`) — el método geométrico no lo hace; eso
    será de 008/013.
- [ ] `doc/conceptos/hex_grid/discos-y-anillos-de-rango.md` (sync menor, opcional con
      OK del humano): el §«Generar el disco» puede enlazar el bloque 8 de la batería
      como «estado en el repo» del método (una línea, sin redibujar nada).
      **Pendiente de OK (2026-12-09).**
- [x] `python doc\tests\verificar-1a1.py` → salida **0** (2026-12-09): hex_grid
      tests=37, filas=37, «1:1 EN VERDE».

## Fase 5 — Verificación final

- [x] `cargo test hex_grid` → **37/37** (2026-12-09).
- [x] `cargo test` → **131/131** (2026-12-09).
- [x] SVGs: XML + `medir-svg.py` + visual (Fase 3) — 2026-12-09.
- [x] `verificar-1a1.py` → 0 (Fase 4) — 2026-12-09.
- [x] Mapa ECS: sin filas de sistemas afectadas (método puro de geometría); los
      greps de cierre lo confirman — ver Notas de ejecución (2026-12-09).

## Fase 6 — Cierre

- [x] Copiar el plan a `doc/todo/opencode/055-...` y firmar casillas con fechas
      reales (2026-12-09).
- [ ] Commit **solo con OK explícito**: un solo commit de tema
      (`tests: obtener_casillas_en_rango ...` — código+tests+batería+figuras), salvo
      que el humano prefiera partir erratas. **Pendiente de OK (2026-12-09).**

## Notas de ejecución (2026-12-09)

1. **La fórmula de conteos del plan estaba mal** y el test lo destapó: «6, 12, 18, 24»
   es la serie del anillo suelto (`6N`); el disco sin centro es `3N(N+1)` → **6, 18,
   36, 60**. `rango_cuenta_las_casillas_del_disco_sin_centro` falló al primer
   `cargo test` (`left: 18, right: 12`) con los valores del plan; se corrigió el
   assert, la figura `rango-cuenta-...svg` (con nota «no confundir») y la batería.
   **La lógica del método nunca se tocó.**
2. Dos figuras se reescribieron durante su creación por errores de geometría
   (`rango-nunca-incluye-el-centro`: el ✗ caía en la casilla equivocada;
   `rango-no-repite-casillas`: coordenadas de anillos mal calculadas). Las versiones
   finales pasan XML + `medir-svg.py` + revisión visual.
3. `rango-no-repite-casillas.svg` muestra los anillos 1+2 (**18** hexes = N=2), no
   «N=3 completo» como decía el texto del plan (N=3 serían 36 hexes); el test afirma
   N=2..4, coherente con la figura.
4. Revisión final del `git diff` encontró y corrigió tres defectos menores en el
   código nuevo (todo ellos de comentario/mensaje, sin tocar lógica): el comentario
   de cabecera del bloque 8 arrastraba la serie vieja «6, 12, 18, 24»; el mensaje de
   assert «el centro … coló dentro» → «quedó dentro»; y «toda casilla devuelve
   cumple el invariante» → «todas las casillas devueltas cumplen el invariante».
5. **Mapa ECS sin cambios**: el grep solo menciona `hex_grid` en la fila de
   `TableroTactico` (clave `HexCoord`, cita el bloque 5, intacto). El método nuevo no
   tiene llamantes en `src/` (llegarán con 008/013/022), así que no hay fila de
   sistema que sincronizar.
6. Cuentas finales reales: módulo `hex_grid::tests` **37** (antes 31), crate
   **131/131** (antes 125), `verificar-1a1.py` salida **0**.
7. Pendientes con OK del humano: el commit (Fase 6) y el sync opcional de la página
   de concepto `discos-y-anillos-de-rango.md` (Fase 4).

## Fuera de alcance

- Cambiar la lógica del método (solo se prueba la existente; si un test destapa un
  desvío contra el 013, se para y se pregunta).
- Integración con `TableroTactico` (recorte por casillas existentes) y los consumidores
  reales (008/013/022): llegan con sus pasos.
- Fijar el **orden** del `Vec` devuelto.
- Desbordes `i32` (ya descartados a propósito en «Qué NO cubre todavía»).
- Commitear el WIP del método por separado: entra en el commit de los tests con OK.
