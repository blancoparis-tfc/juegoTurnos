# Plan 049 — `limpiar_cola_iniciativa` (doc 011): sistema, tests, SVGs y docs

> Plan de sesión de `hex_tactics`. Al ejecutarlo, copiar este archivo a
> `doc/todo/opencode/049-2026-12-08-limpieza-cola-iniciativa.md` y firmarlo allí según la
> convención del repo. **Sí toca `src/`** → dispara la regla del mapa ECS (el usuario ya la
> pidió explícitamente en el alcance) y la actualización del TDD.

## Contexto (verificado el 2026-12-08)

- Estado del crate: **112 tests en verde** (hex_grid 31, game_systems 25, combat_system 20,
  render_system 28, main 8), `git status` limpio en `791819a`+ (informes en `cc05270`).
- El doc 011 (`doc/Parte1-Esqueleto/011-limpieza-cola-iniciativa.md`) especifica el sistema
  `limpiar_cola_iniciativa`: al morir una unidad, retirarla de `ColaIniciativa.orden_unidades`
  y reajustar `indice_actual` (3 casos: víctima antes de la activa → `índice -= 1`; víctima era
  la última/en su turno → `índice = 0` + `EventoFinRondaGlobal`; cola vacía → índice 0 y salida).
- **Hoy no existe**: `gestionar_bajas` despawnea pero no toca la cola (**deuda 12** del mapa
  ECS, citada en `combat_system.rs:233` y en el GDD/TODO). El usuario pide «los tests del
  método», pero el método **hay que implementarlo primero** — el plan lo incluye.
- Convenciones del repo: `println!` del doc 011 → `tracing::info!` con emojis (🗑️ 🔄) según
  `AGENTES.md`; tests con `MinimalPlugins`; regla 1:1 test↔figura
  (`doc/tests/verificar-1a1.py`).

## Diseño acordado

- **Ubicación**: `src/game_systems.rs` (el doc 011 lo indica ahí; la cola y el avance de
  turno ya viven allí). Importa `EventoUnidadEliminada` de `combat_system`.
- **Registro**: en el `Update` de `main.rs`, entre `procesar_combate` y `gestionar_bajas`
  (posición exacta del doc 011 §2). Nota conocida: el `Update` no está encadenado (deuda 2);
  el `EventoFinRondaGlobal` que emita en el caso 3 lo leerá `sistema_economia_ronda` **el
  frame siguiente** si ya corrió — comportamiento aceptable y fuera del alcance de este plan.
- **Fidelidad al doc**: se implementa tal cual la lógica de los 3 casos; solo cambian
  `println!` → `tracing::info!` y los docstrings al estilo del repo (español, por qué).

## Fases

### Paso 0 — Línea base

- [x] `git status` limpio y `cargo test` → **112 en verde** antes de tocar nada. *Matiz:*
  `src/game_systems.rs` y `src/main.rs` traían un WIP previo con `limpiar_cola_iniciativa`
  a medias (sin registro ni tests); se adopta y se pule en el Paso 1 en vez de
  reescribirlo. — 2026-12-08
- [x] Pregunta de arranque del mapa ECS (el usuario ya pidió actualizarlo en este plan;
      la pregunta se hace igualmente como manda `AGENTES.md`). Confirmado: actualizar en
      el Paso 5. — 2026-12-08

### Paso 1 — Implementación (`src/game_systems.rs` + `src/main.rs`)

- [x] `limpiar_cola_iniciativa` en `game_systems.rs` con la lógica del doc 011
      (`MessageReader<EventoUnidadEliminada>`, `MessageWriter<EventoFinRondaGlobal>`,
      `ResMut<ColaIniciativa>`), trazas 🗑️/🔄 con `tracing::info!` y docstring que cite el
      doc 011 y la deuda 12 que cierra. — 2026-12-08
- [x] Registrarlo en el `Update` de `main.rs` entre `procesar_combate` y `gestionar_bajas`.
      — 2026-12-08
- [x] `cargo test` → 112 siguen en verde; `cargo check` → los mismos 8 `dead_code` de
      siempre, ninguno nuevo. + smoke run (`cargo run --features bevy/dynamic_linking`):
      la escena arranca con «Línea de tiempo calculada: 3 unidades en la cola». — 2026-12-08

### Paso 2 — Tests (bloque 7 nuevo de la batería de `game_systems`, 5 tests)

Andamiaje: `app_base()` existente + helper `cola_con(vels)` que spawnea unidades y construye
`ColaIniciativa`; espía de `EventoFinRondaGlobal` (patrón `contador_*`/`MessageReader` espía
de las otras baterías). *Real:* helpers `unidad_de_cola`, `MuertesPendientes`/`emisor_muerte`
y `app_limpieza` (que inicializa `FinsDeRondaDetectados`, espía ya existente del bloque 5).

- [x] `retira_a_la_victima_del_medio_sin_tocar_el_indice` — caso 1 del doc 011 §3
      (índice 0, víctima en 1: la lista se encoge, el índice no cambia). — 2026-12-08
- [x] `victima_antes_de_la_activa_recorrer_el_indice_un_lugar` — caso 2 (índice 2,
      víctima en 0 → índice 1; la activa conserva su turno). — 2026-12-08
- [x] `muere_la_ultima_en_su_turno_reinicia_y_emite_fin_de_ronda` — caso 3 (índice = len →
      índice 0 **y** `EventoFinRondaGlobal` emitido; comprobar con el espía). — 2026-12-08
- [x] `victima_ajena_a_la_cola_no_toca_nada` — entidad muerta que no está en la cola
      (doble `EventoUnidadEliminada`): ni índice ni lista cambian, sin evento de ronda. — 2026-12-08
- [x] `si_la_cola_queda_vacia_el_indice_va_a_cero_sin_cerrar_ronda` — rama de salida
      temprana del doc (cola vacía → índice 0, `return`, **sin** `EventoFinRondaGlobal`). — 2026-12-08
- [x] Extender `el_enemigo_de_la_escena_muere_en_dos_golpes` (batería de `main`): registrar
      `limpiar_cola_iniciativa` en la cadena de `Update` del test y afirmar que tras la muerte
      el enemigo **ya no está** en `ColaIniciativa.orden_unidades` (regresión end-to-end de
      la deuda 12 sobre la escena real). *Extra detectado:* el test también necesitaba
      `calcular_linea_de_tiempo` en su Startup (antes la cola quedaba vacía) y el mensaje
      `EventoFinRondaGlobal` registrado en `app_escena_con_combate`. — 2026-12-08
- [x] `cargo test` → **117 en verde** (30 en `game_systems::tests`, 8 en `main::tests`). — 2026-12-08

### Paso 3 — SVGs (regla 1:1)

- [x] 5 figuras nuevas en `doc/tests/bateria-tests/` — *matiz: el prefijo real de la batería
      es `juego-` (no `game_systems-` como decía el plan)*:
      `juego-retira_a_la_victima_del_medio_sin_tocar_el_indice.svg`,
      `juego-victima_antes_de_la_activa_recorrer_el_indice_un_lugar.svg`,
      `juego-muere_la_ultima_en_su_turno_reinicia_y_emite_fin_de_ronda.svg`,
      `juego-victima_ajena_a_la_cola_no_toca_nada.svg`,
      `juego-si_la_cola_queda_vacia_el_indice_va_a_cero_sin_cerrar_ronda.svg` — cada una con
      la cola dibujada como tarjetas antes/después del reajuste (estilo común de `AGENTES.md`:
      fondo `#0f172a`, acentos cian/ámbar/rojo/verde). — 2026-12-08
- [x] Actualizar `main-el_enemigo_de_la_escena_muere_en_dos_golpes.svg` con la aserción
      nueva (la cola queda sin el enemigo; cadena Update ahora con `limpiar_cola`). — 2026-12-08
- [x] Verificación: los 6 XML parsean con `viewBox`; `python doc/tests/verificar-1a1.py` →
      **1:1 EN VERDE** (117 citas, game_systems 30↔30); revisión **visual** con Edge headless
      (única corrección: cadena Update del SVG de main a font-size 9 para no rozar la caja). — 2026-12-08

### Paso 4 — Documentación de la batería (`doc/tests/bateria-tests-game-systems.md`)

- [x] Cabecera: **30 tests** (de 117) + mención de la limpieza de cola (+ fila nueva de
      andamiaje `MuertesPendientes`/`app_limpieza` y 5º mensaje en `app_base`). — 2026-12-08
- [x] Sección «### Bloque 7 — Limpieza de cola de iniciativa (`limpiar_cola_iniciativa`)»
      con su tabla (test / qué afirma / por qué / figura) y los 5 embeds con pie cursivo. — 2026-12-08
- [x] Fila de la integración extendida en la batería de `main`
      (`doc/tests/bateria-tests-main.md`: la muerte ahora purga también la cola; recuentos
      112→117). — 2026-12-08
- [x] «Qué NO cubre todavía»: la purga de cola queda cubierta; se apunta como pendiente que
      `calcular_linea_de_tiempo` solo corre en Startup (unidades nuevas no entran a la cola). — 2026-12-08

### Paso 5 — Mapa de arquitectura ECS (`doc/arquitectura/readme.md`)

- [x] Fila nueva del sistema `limpiar_cola_iniciativa` (`game_systems.rs:354`, lectores/escritores:
      `MessageReader<EventoUnidadEliminada>` + `MessageWriter<EventoFinRondaGlobal>` +
      `ResMut<ColaIniciativa>`, batería 30). — 2026-12-08
- [x] Filas afectadas: `EventoUnidadEliminada` (nuevo lector), `EventoFinRondaGlobal`
      (nuevo escritor), `ColaIniciativa` (nuevo escritor/limpiador); además las líneas citadas de
      `game_systems.rs` (86/135/260/299/311) y `main.rs:90` corregidas (+1 por el `use` nuevo). — 2026-12-08
- [x] **Deuda 12 cerrada** (marcada con fecha, con la nota del pendiente relacionado:
      `calcular_linea_de_tiempo` solo en Startup). — 2026-12-08
- [x] Cabecera: 117 tests, plan 049; recuento `Update` 9→10 sistemas (13 en total); greps del pie
      sincronizados (10 andamios de test = 30 líneas). Figuras actualizadas: `flujo-combate.svg`
      (nueva píldora del sistema + arista a `ColaIniciativa` en sólido + caja de orden) y
      `mapa-general.svg` (línea del sistema + «13 sistemas»), ambas verificadas XML + visual. — 2026-12-08

### Paso 6 — TDD (`doc/tdd/`)

- [x] `03-turnos-y-movimiento.md`: sección del nuevo sistema (`:354`, los 3 casos + los 2
      bordes) + verificación 25→30 tests (+ líneas corregidas `:86`/`:135`/`:260`/`:299`/
      `:311` y `main.rs:58-62`). — 2026-12-08
- [x] `01-panorama-general.md`: Update 9→10 sistemas (líneas `main.rs:72-86`), recuentos
      (game_systems 30/6 sistemas, total 117) y la purga deja de figurar como deuda. — 2026-12-08
- [x] `04-combate.md`: la cadena de muerte incluye ahora la purga de cola (fin de la
      advertencia de la deuda 12). — 2026-12-08
- [x] SVGs: `bucle-sesion.svg` (carril de combate con `limpiar_cola_iniciativa` entre el evento
      y `gestionar_bajas`), `mapa-modulos.svg` (25→30 tests, «purga de cola», Update ×10) y
      `mapa-tdd.svg` (112→117, 13 sistemas, descripción de la página 03); verificación XML +
      visual con Edge. — 2026-12-08
- [x] `readme.md` del TDD: 117 tests. — 2026-12-08

### Paso 7 — Cierre (convenciones del repo)

- [x] `TODO.md`: marcada la purga de `ColaIniciativa` como hecha en la fila del paso 010. — 2026-12-08
- [x] `doc/Parte1-Esqueleto/readme.md`: fila 011 → ✅ y tabla corregida: 010 → ✅ (planes
      044–047, con el matiz de la ocupación por casilla), recuentos 95→117, game_systems 30,
      render 28, 13 sistemas registrados; «Implementados: 11 (001–011)». — 2026-12-08
- [x] Matriz de trazabilidad de `doc/gdd/readme.md`: fila 011 📝 → ✅; sección
      «Limpieza de cola por muertes (011)» de `doc/gdd/02-turnos.md` 📝 → ✅. — 2026-12-08
- [x] Este plan vive en `doc/todo/opencode/049-2026-12-08-limpieza-cola-iniciativa.md` con
      cada casilla firmada `— 2026-12-08`. — 2026-12-08
- [x] Commit con push a `origin main`. — 2026-12-08

## Fuera de alcance

- **Encadenar el `Update`** (deuda 2): el `EventoFinRondaGlobal` del caso 3 puede llegar al
  frame siguiente; se documenta, no se arregla aquí.
- Los pasos 012+ (contraataques, combate a distancia) y el resto de la Parte 1.
- El resaltado de la ficha seleccionada y la IA enemiga.