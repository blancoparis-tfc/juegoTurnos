# 057 — Anillos rojos por `rango_ataque` (doc 013 §4): tests, figuras y docs al día

> Plan acordado en la conversación del 2026-12-10 (el humano aplicó a mano la mitad
> visual en `render_system.rs`; este plan cubre tests, figuras y sincronización de docs).
> Correlativo del repo: el mayor existente era 056.
> **Ejecutado el 2026-12-10**; ver «Notas de ejecución» al final.

## Contexto verificado (2026-12-10)

- El humano implementó la mitad visual del 013 §4 en `actualizar_indicadores_rango`
  (`render_system.rs`): **dos bucles** — cian en vecinos vacíos (radio 1) y rojo en
  todo enemigo del disco `obtener_casillas_en_rango(rango_ataque)` — junto al bucle
  viejo del `match`, que habría duplicado anillos y se borró en este plan.
- La primera versión del bucle rojo no compilaba (**E0614**: `*e` dentro de un
  closure de `.any()`): `.any()` pasa el ítem **por valor** (`Entity` es `Copy`),
  mientras `.find()` recibe `&Self::Item` (ahí el `*e` sí compila). Corrección:
  `e != entidad_activa`.
- `cargo test` antes de tocar: **134/134** (estado del 056 + WIP §4 del humano).
- `obtener_casillas_en_rango` (bloque 8 de `hex_grid`, plan 055) ganaba su **primer
  consumidor**: los docs que decían «los consumidores llegarán con sus pasos»
  (`bateria-tests-hex-grid.md:282`) quedaban obsoletos.
- La conducta nueva (rojo a distancia 2..=rango) **no tenía ni un test**: el
  andamiaje de render no tenía helper de rango 2 y todos los tests usaban
  `rango_ataque: 1`, donde el bucle nuevo degrada exactamente al viejo (por eso los
  10 tests de los bloques 4/4.b seguían en verde sin cubrir nada del cambio).

## Reglas del repo que aplican

- Tests con `MinimalPlugins`, nunca `DefaultPlugins`; nombres en español sin tildes.
- Regla 1:1: cada test → fila en la batería + figura SVG (`verificar-1a1.py` → 0).
- SVG: estilo de la batería de render (fondo `#0f172a`, `rx="12"`, paleta
  cian/rojo/ámbar, sin tildes en el texto), `viewBox` + `width="100%"`;
  verificación XML + `medir-svg.py` + revisión visual (Edge headless → PNG).
- El mapa ECS se sincroniza en el mismo cambio que lo afecta (regla AGENTS.md).
- Los records históricos (planes cerrados, deudas 10/12) **no se tocan**.
- Commit solo con OK explícito del humano.

## Fase 0 — Base

- [x] `cargo test` en verde: **134/134** (2026-12-10, árbol con 055 + 013 WIP + 056 + §4 del humano).
- [x] Geometría del mapa de prueba 3×3 verificada: desde la activa en (0,1) las
      casillas a distancia 2 que existen son **(2,0)** y **(-2,2)**; las 6 vecinas
      existen todas.

## Fase 1 — Código (`src/render_system.rs`)

- [x] Borrar el bucle viejo del `match` (duplicaba anillos: 12 cian y 2 rojos por
      fotograma en los tests de conteo).
- [x] Corregir el E0614 (`*e` → `e` en el `.any()` del bucle rojo) y limpiar el
      comentario que quedó a medio redactar en esa línea.
- [x] Helpers de andamiaje nuevos: `unidad_en_con_rango(app, coord, pa, rango)` y
      `perfil_con_rango(bando, rango)`; `unidad_en()` y `perfil()` delegan con rango 1
      (espejo de los helpers del bloque 8 de `game_systems`).
- [x] Comentarios de los bloques 4 y 4.b del módulo de tests reescritos: el rojo ya
      no sale de un `match` de vecinos sino del bucle de rango.

## Fase 2 — Bloque 4.c de tests (3 nuevos, `render_system::tests`)

- [x] `enemigo_a_distancia_dos_recibe_anillo_rojo`: arquera (rango 2) en (0,1) +
      enemiga en (2,0) → 6 cian + 1 rojo exacto sobre (2,0); el testigo (-2,2),
      vacío a distancia 2, se queda sin anillo (el rango no extiende el cian).
- [x] `enemigo_fuera_de_rango_no_recibe_anillo`: rango 1 (perfil por defecto) +
      enemiga en (2,0) → 6 cian y 0 rojos (fija la cota `distancia ≤ rango_ataque`).
- [x] `aliado_a_distancia_dos_no_recibe_anillo`: arquera + **aliada** en (2,0) →
      6 cian y 0 rojos (el bucle compara bandos, no ocupación a secas).
- [x] `cargo test`: **137/137** en verde.

## Fase 3 — Figuras

- [x] 3 nuevas en `doc/tests/bateria-tests/`: `render-indicadores-arquero-alcanza-dos.svg`,
      `render-indicadores-fuera-de-rango.svg`, `render-indicadores-aliado-a-dos.svg`.
- [x] Textos obsoletos corregidos en 3 figuras existentes («el match», «CASO C» →
      bucles/guarda de bando): `render-indicadores-enemigo-rojo.svg`,
      `render-indicadores-aliado-bloquea.svg`, `render-indicadores-aliado-y-enemigo.svg`.
- [x] Bug geométrico corregido en `render-indicadores-aliado-y-enemigo.svg`: el cian
      estaba pintado en (-2,2) en vez de (0,2), y el ✗ marcaba (-1,1) en vez de la
      casilla de la aliada (1,0).
- [x] `medir-svg.py` OK en las 4 figuras tocadas + revisión visual de las 3 nuevas y
      de la corregida (Edge headless → PNG → lectura).

## Fase 4 — Docs

- [x] `bateria-tests-render-system.md`: cabecera (31 tests, de 137), intro del bloque 4
      reescrita a los dos bucles, filas 4.b sin «match», **sección nueva 4.c** (tabla +
      galería), «Relación con el resto» actualizada (013 §4 y bloque 8 de `game_systems`).
- [x] `bateria-tests-hex-grid.md:282`: el recorte por mapa ya tiene consumidor testado.
- [x] Mapa ECS (`doc/arquitectura/readme.md`): cabecera (2026-12-10, 137 tests, plan 057),
      fila de `actualizar_indicadores_rango` (dos bucles + 4.c), filas de `PerfilCombate`,
      `IndicadorRango`, `ColaIniciativa` y `TableroTactico`. Las referencias de línea de
      `render_system.rs` (:29, :54, :93, :126, :160, :188) verificadas con grep: no cambian.
- [x] `discos-y-anillos-de-rango.md`: referencia nueva a las baterías de tests (bloque 8
      de `hex_grid` y bloque 4.c de `render_system`).
- [x] TDD al día (contantes y referencias verificadas con grep): `readme.md` (137),
      `01-panorama-general.md` (tabla de 5 módulos: conteos 37/33/27/31/9 y refs de
      `hex_grid`/`game_systems`/`combat_system`), `02-coordenadas-hexagonales.md` (fila
      nueva de `obtener_casillas_en_rango :185`, `impl Add :215`, `RADIO_HEXAGONO :20`),
      `03` (33), `04` (27), `05-render-y-picking.md` (descripción de los dos bucles +
      verificación 31), `assets/01-panorama-general/mapa-modulos.svg` (los 4 conteos).
- [x] `Parte1-Esqueleto/readme.md`: conteos de la tabla de pasos (37/33/27/31).

## Fase 5 — Verificación

- [x] `cargo test`: **137/137** en verde.
- [x] `verificar-1a1.py`: **0** (render_system 31 tests = 31 filas; 142 figuras, 137 citas).
- [x] `medir-svg.py`: OK en todas las figuras tocadas.
- [x] Revisión visual de las 3 figuras nuevas y de la corregida (Edge headless).
- [x] Frescura del mapa ECS: `Select-String -Path src\*.rs -Pattern "derive\((Component|Resource|Message)"` → **32** líneas, como declara el doc.

## Notas de ejecución

- Ejecutado el 2026-12-10 en la misma conversación; el humano revisó cada paso.
- El bucle viejo del `match` se borró **antes** de correr la suite: con los dos bucles
  nuevos conviviendo, los tests de conteo habrían fallado (anillos duplicados).
- La corrección del E0614 quedó comentada en la propia línea: `.any()` pasa el ítem por
  valor, `.find()` recibe referencia — la asimetría era la trampa.

## Pendiente

- **Commit**: el árbol acumula 055 + 013 WIP + 056 + 057; solo con OK explícito.
- Observación (no tocada): `Parte1-Esqueleto/readme.md:175` marca el paso 013 como ❌
  mientras el mapa ECS lo declara WIP; si el índice quiere un estado intermedio (🚧),
  es decisión del humano.
- Observación (no tocada): `doc/todo/opencode/045-...md:92` cita «28 tests / 109» como
  quedó al cerrar aquel plan: record histórico, no se actualiza.