# Plan 089 - Tests de `battle_end_system` (doc 027 victoria/derrota) + sync de documentación

> Fecha: 2026-12-20 · Estado: **cerrado** (pendiente solo el push, que exige confirmación del humano) · Spec: [doc 027 — Condiciones de victoria y derrota](../../Parte2-motor-ia/027-CONDICIONES-DE-VICTORIA-Y-DERROTA.md)
> Origen: WIP del humano en `src/battle_end_system.rs` (untracked) + una línea en `src/main.rs`
> (`mod battle_end_system;`) que implementa la §1 del doc 027 (máquina de estados
> `EstadoPartida`, resolución reactiva con `RemovedComponents<Unidad>`, cartel UI y salto con
> ENTER). Decisiones del humano (modo plan, 2026-12-20): arreglo mínimo + registro §2 completo +
> F9 devuelve a `EnCombate` + sync del mapa ECS en el mismo commit + end-to-end solo en la
> batería de `main`.

## Contexto verificado (2026-12-20)

- El WIP **no compila** (8 E0425): faltan los imports `Unidad`/`TesoreriaJugador`
  (`game_systems`), `PerfilCombate` (`combat_system`) y `DatosCampana` (`save_system`); typo
  `CarteFinBatalla` (línea 99) por `CartelFinBatalla`; la tupla destructura `subtilulo` pero se
  usa `subtitulo` (línea 130); el parámetro se llama `ev_guardad` (30) y se invoca `ev_guardar`
  (69).
- El WIP **acierta donde el spec falla**: `tracing::info!` en vez de `println!` (estilo de la
  casa) y `TextFont { font_size: FontSize::Px(..) }` — el doc 027 escribe `font_size: 38.0` a
  secas (API vieja); `ui_system.rs:51` ya usa `FontSize::Px`. Se conservan.
- Typos de prosa y nombre: «algun», «carte», «automaticamnete», función
  `limpiar_carte_resultado` (spec: `limpiar_cartel_resultado`), línea en blanco suelta entre el
  doc comment y `fn mostrar_cartel_resultado`.
- `main.rs` solo tiene la línea `mod battle_end_system;`: falta todo el §2 (init_state,
  OnEnter/OnExit ×4, `run_if(in_state(EnCombate))` de los seis sistemas del tablero,
  `verificar_fin_batalla` y `procesar_siguiente_batalla.run_if(Victoria)` en Update).
- Hueco de diseño cubierto por decisión: `sistema_cargar_campana` no tocaba `EstadoPartida`, así
  que el F9 del cartel de derrota no devolvía el tablero jugable — ahora vuelve a `EnCombate`.
- El respawn procedural al pulsar ENTER es territorio del **doc 028** (nota del spec §2): fuera de
  alcance; se apunta en el plan y en la cadena de victoria del mapa.
- Riesgo a resolver en implementación: el scheduling `OnEnter/OnExit` headless con `MinimalPlugins`
  (y el `init_state` que necesitará el andamiaje de los tests de `main.rs` si estos montan los
  sistemas con `run_if`).

## Fase 0 — Arreglo mínimo del WIP (`src/battle_end_system.rs`)

- [x] Imports del spec: `crate::combat_system::PerfilCombate`,
      `crate::game_systems::{TesoreriaJugador, Unidad}`,
      `crate::save_system::{DatosCampana, EventoGuardarCampana}`. — 2026-12-20
- [x] Typos de nombres: `CarteFinBatalla` → `CartelFinBatalla`; `subtilulo` → `subtitulo`;
      parámetro `ev_guardad` → `ev_guardar`; `limpiar_carte_resultado` → `limpiar_cartel_resultado`. — 2026-12-20
- [x] Prosa: «algun» → «algún», «carte» → «cartel», «automaticamnete» → «automáticamente»;
      `FontSize::Px((38.0))` → `FontSize::Px(38.0)` (y el 18.0); fuera la línea en blanco suelta. — 2026-12-20
- [x] Doc comments al estilo de la casa: «Sistema Update (doc 027 §2): …»,
      «Sistema OnEnter(Victoria|Derrota) (doc 027 §3): …», «Sistema Update (doc 027 §4,
      run_if Victoria): …». — 2026-12-20
- [x] `cargo check` en verde. — 2026-12-20

## Fase 1 — Registro §2 en `main.rs` + F9 en `save_system`

- [x] Imports de `battle_end_system` en `main.rs` (estilo explícito del repo) +
      `.init_state::<EstadoPartida>()`. — 2026-12-20
- [x] `add_systems(OnEnter(Victoria), mostrar_cartel_resultado)` e igual para `Derrota`;
      `OnExit(Victoria)`/`OnExit(Derrota)` → `limpiar_cartel_resultado`. — 2026-12-20
- [x] Congelación: los seis sistemas del tablero (`detectar_clic_tablero`,
      `detectar_input_fin_turno`, `gestionar_avance_turno`, `sistema_movimiento_tactico`,
      `procesar_combate`, `procesar_turno_ia`) con `.run_if(in_state(EstadoPartida::EnCombate))`
      sin romper los `.after` existentes ni el orden de la cola de iniciativa. — 2026-12-20
      (`procesar_turno_ia` vive en la segunda tupla de `Update`: su `.run_if` va ahí.)
- [x] `Update`: `verificar_fin_batalla` (siempre activo, la puerta es `RemovedComponents`) y
      `procesar_siguiente_batalla.run_if(in_state(EstadoPartida::Victoria))`. — 2026-12-20
- [x] `save_system`: `sistema_cargar_campana` recibe `ResMut<NextState<EstadoPartida>>` y lo deja
      en `EnCombate` al restaurar la campaña (F9 jugable tras derrota). — 2026-12-20
- [x] Andamiaje de tests de `main.rs`: `init_state::<EstadoPartida>()` donde haga falta por el
      `run_if`. — 2026-12-20 (los tests existentes no registran sistemas congelados: no necesitaban
      `init_state`; el end-to-end monta el suyo con `StatesPlugin` + `init_state`. El andamiaje de
      `save_system` sí gains `StatesPlugin` + `init_state` por el nuevo parámetro de la carga.)
- [x] `cargo check` + `cargo test` de los módulos existentes en verde (329). — 2026-12-20

## Fase 2 — Tests del módulo nuevo (~12) + 1 end-to-end en `main`

- [x] Andamiaje `app_battle_end()`: `MinimalPlugins` + `StatesPlugin` (sin él `init_state` pankea:
      «The `StateTransition` schedule is missing»), `init_state`, los cuatro sistemas con sus
      schedules de estado, espía `GuardadosDetectados` (`EventoGuardarCampana`). Los spawners
      llevan `PerfilCombate` (el conteo de vivos lo itera; no deriva `Default`: se construye a mano). — 2026-12-20
- [x] Resolución: victoria (+100 oro, nivel +1, estado `Victoria`); victoria emite
      `EventoGuardarCampana` una sola vez; derrota (sin oro ni mensaje); sin bajas no toca nada;
      quedan vivos de ambos bandos y no pasa nada. — 2026-12-20 (6 tests; detalle: las transiciones
      de Bevy 0.20 se aplican «después de PreUpdate», helper `matar_y_transicionar` = dos updates)
- [x] UI: cartel de victoria con su título exacto; cartel de derrota con su título exacto;
      `EnCombate` sin cartel; `limpiar_cartel_resultado` despawnea el cartel al salir. — 2026-12-20
- [x] Transición: ENTER en Victoria → `EnCombate`; ENTER en Derrota no hace nada. — 2026-12-20
- [x] Congelación: fuera de `EnCombate`, Espacio no emite `EventoFinTurno` (espía); dentro sí. — 2026-12-20
- [x] End-to-end **solo en la batería de `main`**: el enemigo de la escena muere en 3 golpes →
      `Victoria` + cartel + oro +100 + nivel 2 + guardado automático. — 2026-12-20
      (`la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel`; el oro queda en **150**: los 50
      del despliegue base + la recompensa; espía propio `GuardadosCampanaDetectados`.)
- [x] `cargo test` en verde (módulo + main): **344/344** (329 + 14 módulo + 1 end-to-end). — 2026-12-20

## Fase 3 — Documentación de los tests (batería + SVGs)

- [x] `doc/tests/bateria-tests-battle-end-system.md`: cabecera (**14 tests de 344** —el 342 del
      plan era la estimación; el total real es 344), bloques (resolución / cartel / transición /
      congelación), tablas test↔figura y captions + andamiaje y decisiones. — 2026-12-20
- [x] SVGs `doc/tests/bateria-tests/battle-end-*.svg` (14, 1:1 con cada test, hoja de estilo común)
      + el de la batería de `main` (`main-la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel.svg`).
      Acentos y `«»` sí van (la casa los usa; la regla anti-tofu solo vetaba ①②③ y emoji en texto
      pequeño). — 2026-12-20
- [x] **Entrada nueva en el dict `BATERIAS` de `doc/tests/verificar-1a1.py`**:
      `"doc/tests/bateria-tests-battle-end-system.md": "battle_end_system"`. — 2026-12-20
- [x] Verificación: los 15 SVG nuevos parsean como XML y tienen `viewBox`; `verificar-1a1.py`
      **EN VERDE** (14 baterías, 344 tests = 344 figuras citadas); revisión visual en navegador
      (servidor 8767 + playwright): tras medir con `getBBox` y recortar los desbordes de texto,
      hoja de contacto limpia en los tres grupos. — 2026-12-20

## Fase 4 — Sync de documentación (mismo commit)

- [x] `doc/arquitectura/readme.md`: fotografía nueva (2026-12-20, plan 089, **344 tests** —el 342
      del plan era la estimación); intro «33 sistemas (5 en Startup + 26 en Update + 2 en
      OnEnter/OnExit)»; filas nuevas en tabla 1 (`verificar_fin_batalla`, `mostrar_cartel_resultado`,
      `limpiar_cartel_resultado`, `procesar_siguiente_batalla`) y en tabla 2 (`CartelFinBatalla` +
      nota de `EstadoPartida` como `States`); notas `run_if(EnCombate)` en los seis sistemas
      congelados; cadena de victoria en sección 6; deuda 14 cerrada en su parte viva (queda la
      sub-deuda del nombre del archivo); pie de greps al día: **58 derives (34 propias = 17
      Component + 8 Resource + 9 Message, + 24 espías)** y **26 registros de producción** en
      `main.rs`; citas shiftadas de `save_system`/`main.rs`/`combat_system` corregidas. — 2026-12-20
- [x] `doc/arquitectura/assets/readme/mapa-general.svg`: caja compacta nueva de
      `battle_end_system` (estado + cartel + sistemas), contadores «33 sistemas… 26 en Update»,
      línea monoespaciada del pie + cadena de victoria, deuda 14 tachada, tipos prestados con
      `States`/`RemovedComponents`/`OnEnter-OnExit`; verificación XML + `medir-svg.py` (sin
      desbordes propios) + navegador (caja y pie revisados a zoom). — 2026-12-20
- [x] `doc/arquitectura/assets/readme/componentes-unidad-casilla.svg`: comprobado que no cambia
      (el cartel es entidad de UI, no de ficha). — 2026-12-20
- [x] `doc/arquitectura/assets/readme/recursos-y-mensajes.svg` (extra del sync): citas de structs
      al día (incluidas las preexistentes stale de `game_systems`/`combat_system`/`render_system`/
      `environment_system`), caja `EventoGuardar/CargarCampana` fusionada con el emisor de victoria
      (089), contadores del pie (33 sistemas + `init_state`) y cadena de persistencia con el F9 de
      la derrota; `medir-svg.py` solo deja los tres desbordes preexistentes (fuera de alcance). — 2026-12-20
- [x] `TODO.md`: viñeta 027 → `[x]`; contadores (33 sistemas, 26 en `Update`, 7 recursos);
      batería de render intacta; pie «329 passed» → **344 passed** con desglose (main 14 +
      `battle_end_system.rs` 14). — 2026-12-20
- [x] GDD: mecánica «Victoria/derrota» (doc 08) 📝 → ✅ parcial (027 sí, 028/029 siguen 📝);
      matriz de `doc/gdd/readme.md` (027 ✅, resumen 26/48 con 344 tests, línea de revisión);
      `05-economia.md` (auto-guardado ✅) y `04-progresion.md` (auto-guardado ✅ + semillado 028 📝);
      `doc/gdd/11-arquitectura.md` fila de `main.rs` al día, fila de `battle_end_system.rs` ✅ y
      «módulos reales hoy (14)». — 2026-12-20
- [x] `doc/Parte2-motor-ia/readme.md`: fila 027 ❌ → ✅ (§§1+2 cableadas), recuento 2026-12-20
      (**344 tests**, planes 087–089), «Hechos: 7 (020–021, 023–027) · Parcial: 1 · Sin empezar: 5
      (028–032)», notas de orden actualizadas (siguiente paso: 028) y matiz de la fila 028 (ENTER
      ya devuelve a `EnCombate` pero no regenera el tablero). — 2026-12-20
- [x] Cabeceras de baterías con el total al día: `bateria-tests-render-system.md` (344) y
      `bateria-tests-ui-system.md` (344). — 2026-12-20

## Fase 5 — Cierre

- [x] `cargo test` completo en verde (**344/344**) + `verificar-1a1.py` EN VERDE (14 baterías,
      344 citas, 350 figuras) + `medir-svg.py` en las figuras editadas (`mapa-general` OK;
      `recursos-y-mensajes` solo con los desbordes preexistentes;
      `battle-end-enter_en_victoria_vuelve_a_en_combate` OK tras el cambio «territorio»). — 2026-12-20
- [x] Commit corto en imperativo (código + docs + plan en el mismo commit, regla de AGENTS.md). — 2026-12-20
- [x] Firmar este plan con fecha al cerrar la sesión (`— 2026-12-20`). — 2026-12-20
- [ ] Push a `origin/main` (confirmar con el humano antes).