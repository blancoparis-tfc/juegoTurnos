# Plan 038 — Tests del avance de turno (`EventoFinTurno` / `EventoFinRondaGlobal`) + sincronización del mapa ECS

Fecha: 2026-12-07
Origen: cambio sin commitear en `src/game_systems.rs` (+61/−35): mensajes `EventoFinTurno`
y `EventoFinRondaGlobal`, sistemas `detectar_input_fin_turno` y `gestionar_avance_turno`
(avance del puntero de la cola y cierre de ronda). Nacen **sin un solo test**, sin registrar
en `main.rs` y con un error de compilación.

## Contexto

- `detectar_input_fin_turno`: lee `ButtonInput<KeyCode>`, emite `EventoFinTurno` al pulsar
  Espacio (log ⏭️).
- `gestionar_avance_turno`: consume `EventoFinTurno`, incrementa `ColaIniciativa.indice_actual`;
  al pasarse del final reinicia a 0 y emite `EventoFinRondaGlobal` (logs 🔄 / 👉).
- `EventoFinRondaGlobal` nace **sin consumidor**: la conexión con `sistema_economia_ronda`
  es una decisión de diseño aparte (queda anotada como deuda).

## Problemas detectados en la revisión

| # | Problema | Gravedad |
|---|---|---|
| 1 | `reclaro.just_pressed(...)` en `game_systems.rs:206` (debería ser `teclado`) → `E0425`, el crate **no compila** | 🔴 bloqueante |
| 2 | Los 2 sistemas y 2 mensajes no están registrados en `main.rs` (dead code; sin `add_message` los readers paniquean) | 🟡 alcance aprobado por el humano |
| 3 | Mapa de arquitectura desfasado: 2 `#[derive(Message)]` nuevos sin fila, `main.rs` ya registra 6 sistemas (ganó `actualizar_indicadores_rango`) y el pie del doc dice 5 | 🟡 sincronización aprobada por el humano |

## Tareas

- [x] **Fase 0 — Código (prerrequisito)** — 2026-12-07:
  - [x] Arreglar `reclaro` → `teclado` (`game_systems.rs:206`); `cargo check` en verde — 2026-12-07
    (además faltaba un `;` tras el `tracing::info!` de "Ronda Global completada").
  - [x] Registrar en `main.rs`: `add_message::<EventoFinTurno>()`,
    `add_message::<EventoFinRondaGlobal>()` y los sistemas `detectar_input_fin_turno` →
    `gestionar_avance_turno` en la tupla `Update` (después de `detectar_clic_tablero`, antes de
    `sistema_movimiento_tactico`). `EventoFinRondaGlobal` queda sin consumidor (deuda anotada en
    la batería y en el mapa, deuda 11) — 2026-12-07.
  - [x] `cargo run --features bevy/dynamic_linking`: ventana creada y arranque limpio, sin
    pánico (log en `%TEMP%\opencode\run-plan-038.log`); proceso detenido después — 2026-12-07.
- [x] **Fase 1 — Andamiaje de tests** (`game_systems::tests`) — 2026-12-07:
  - [x] `app_base()` += `add_message::<EventoFinTurno>()` y `add_message::<EventoFinRondaGlobal>()`.
  - [x] Helper `cola_con_n_unidades(app, n)`: spawnea N `Unidad` y fija `ColaIniciativa`.
  - [x] Espías `FinsDeTurnoDetectados` / `FinsDeRondaDetectados` para los dos mensajes
    (patrón de la batería de combate; el plan los llamaba `FinDeRondaVisto`).
  - [x] Simulación de teclado: `ButtonInput::<KeyCode>` insertado como recurso y `press(Space)`
    (API verificada contra Bevy 0.20.1 con bevy-manual).
- [x] **Fase 2 — 7 tests nuevos** (Bloque 5 «Avance del turno») — 2026-12-07,
  `cargo test game_systems::tests` 17/17 y `cargo test` 92/92 en verde:

  | Test | Contrato que fija |
  |---|---|
  | `espacio_emite_evento_fin_de_turno` | Espacio pulsado → nace 1 `EventoFinTurno` |
  | `otra_tecla_no_emite_fin_de_turno` | Otra tecla → 0 eventos (sin turnos fantasma) |
  | `avance_turno_pasa_a_la_siguiente_unidad` | Cola de 3, índice 0 + 1 mensaje → índice 1, sin evento de ronda |
  | `varios_fin_de_turno_en_un_frame_avanzan_varios_pasos` | 2 mensajes en un frame, cola de 3 → índice 2 |
  | `el_ultimo_turno_reinicia_la_cola_y_emite_fin_de_ronda` | Índice en la última → vuelve a 0 y salta 1 `EventoFinRondaGlobal` |
  | `cola_vacia_no_panica_al_terminar_el_turno` | Cola vacía → guarda `is_empty()`, índice 0, sin evento |
  | `el_cursor_del_reader_no_repite_el_avance` | Sin eventos nuevos el índice no avanza solo (contrato entre frames) |

  `cargo test game_systems::tests` (17) y `cargo test` completo en verde.
- [x] **Fase 3 — Diagramas**: 7 SVGs en `doc/tests/bateria-tests/` (estilo oscuro del repo,
  hoja de punto y cola de unidades con puntero `indice_actual`), verificados con `medir-svg.py`
  — 2026-12-07 (nombres con guion bajo, igual que los tests):
  - `juego-espacio_emite_evento_fin_de_turno.svg`
  - `juego-otra_tecla_no_emite_fin_de_turno.svg`
  - `juego-avance_turno_pasa_a_la_siguiente_unidad.svg`
  - `juego-varios_fin_de_turno_en_un_frame_avanzan_varios_pasos.svg`
  - `juego-el_ultimo_turno_reinicia_la_cola_y_emite_fin_de_ronda.svg`
  - `juego-cola_vacia_no_panica_al_terminar_el_turno.svg`
  - `juego-el_cursor_del_reader_no_repite_el_avance.svg`
- [x] **Fase 4 — Documentación** (`doc/tests/bateria-tests-game-systems.md`) — 2026-12-07:
  - [x] Cabecera: 10 → 17 tests y total del crate actualizado (92).
  - [x] Sección «Bloque 5 — Avance del turno» con tabla 1:1 (Test / Qué comprueba / Por qué
    importa / Figura) + figuras incrustadas con pie al final.
  - [x] «Decisiones de andamiaje»: espía de fin de ronda y simulación de `ButtonInput`.
  - [x] «Qué NO cubre todavía»: quitar «Avance del turno»; entrar «`EventoFinRondaGlobal` sin
    consumidor (economía desconectada)».
  - `verificar-1a1.py` en verde (game_systems: 17 tests = 17 filas).
- [x] **Fase 5 — Mapa de arquitectura** (`doc/arquitectura/readme.md` + figuras) — 2026-12-07:
  - [x] Filas nuevas: mensajes `EventoFinTurno` / `EventoFinRondaGlobal` (escritores/lectores)
    y sistemas `detectar_input_fin_turno` / `gestionar_avance_turno` con `archivo:línea`;
    también `IndicadorRango` y `actualizar_indicadores_rango` (quedaron fuera del mapa en el
    plan 037) y la cadena de avance de turno en la sección 6.
  - [x] `main.rs` actualizado a los registros reales (8 sistemas, 3 recursos, 5 mensajes) y los
    greps del pie (28 derive = 20 propias + 8 andamios; 9 líneas de registro).
  - [x] Figuras: `mapa-general.svg` y `recursos-y-mensajes.svg` reescritas,
    `componentes-unidad-casilla.svg` con los 4 sistemas de render; XML + viewBox +
    `medir-svg.py` + revisión visual en navegador (Edge headless) — sin recortes ni solapes.
- [x] **Fase 6 — Verificación final** — 2026-12-07: `cargo test` 92/92 en verde,
  `verificar-1a1.py` 1:1 EN VERDE (game_systems 17=17), `medir-svg.py --todo` 188 OK /
  0 malformados (los 4 avisos `DESBORDE` son falsos positivos preexistentes de `conceptos/`
  y `gdd/`, ya documentados en los planes 035–037), y las 10 figuras del plan revisadas
  visualmente en navegador (Edge headless con `--no-proxy-server`; sin recortes, solapes ni
  glifos tofu).
- [x] **Fase 7 — Commit** — commit hecho — 2026-12-08 (commit único 15b5835 que cubre los planes 038-041) solo con OK explícito del humano.

## Fuera de alcance

- Consumir `EventoFinRondaGlobal` en `sistema_economia_ronda` (decisión de diseño del humano).
- Cambios de comportamiento de los sistemas nuevos: se testean tal cual están.