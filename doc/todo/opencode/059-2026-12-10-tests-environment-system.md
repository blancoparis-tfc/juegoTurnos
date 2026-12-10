# 059 — Tests de `environment_system.rs` (doc 014 / GDD 06): batería nueva con regla 1:1

> Plan redactado el 2026-12-10 en la conversación (modo plan) y ejecutado el mismo día.
> Correlativo del repo: el mayor existente era 058.

## Contexto verificado (2026-12-10)

- `src/environment_system.rs` es **WIP sin commitear** (untracked): declara
  `MomentoDia`, `ClimaActual`, `EntornoBatalla` (recurso), `calcular_rango_efectivo`,
  `multiplicador_dano_distancia`, `obtener_bono_defensa_terreno` (función libre) y el
  sistema `actualizar_entorno_ronda`. `main.rs` (WIP) solo declara `mod environment_system;`:
  **el recurso y el sistema NO están registrados** — fuera de alcance (ver «Fuera de alcance»).
- La variante `TipoTerreno::Casa` existe en el enum (hex_grid, WIP) y su bono de defensa
  está fijado a **0** con comentario: «No está en el GDD… se habla de subir un 20 % la
  defensa». El GDD 06 solo define Llanura 0 · Bosque +5 · Montaña +8 · Agua −3; la idea
  del +20 % a Infantería Ligera guarnecida vive en GDD 12 (futuro) y la auditoría
  (`informe-auditoria-diseno-original.md`, arista B6) la marca como abandonada.
  → Los tests **fotografian el estado actual** y la batería dirá explícitamente que
  `Casa = 0` **no es cifra del GDD** (regla anti-duplicación de AGENTS.md).
- **No existe batería** para este módulo en `doc/tests/` (solo hex-grid, game-systems,
  combat-system, render-system y main) → se crea `bateria-tests-environment-system.md`.
- `verificar-1a1.py` tiene el diccionario `BATERIAS` hardcodeado: sin la entrada nueva,
  las figuras `entorno-*.svg` saldrían como **huérfanas** y el script fallaría.
- Prefijo de figuras nuevo: `entorno-` (los existentes: hex-, juego-, combate-, render-,
  main-, pixel-…).

## Reglas del repo que aplican

- Tests con `MinimalPlugins`, nunca `DefaultPlugins`; nombres en español sin tildes;
  aserciones por estado (en tests no hay subscriber: los `info!` se descartan).
- Regla 1:1: cada test → fila en la batería + figura SVG propia
  (`verificar-1a1.py` → 0).
- SVG: fondo `#0f172a` con `rx="12"`, `viewBox` + `width="100%"`, hex pointy-top radio
  15 (`x = 26·(q + r/2)`, `y = −22.5·r`), acentos cian/ámbar/rojo/verde/azul, glifos
  seguros (✓ ✗ ▲ · «»), nunca ☾ ni emoji en texto pequeño; verificación XML +
  `medir-svg.py` + revisión visual.
- Los números canónicos viven solo en el GDD: la batería enlaza GDD 06 y enlaza la cifra
  no-GDD de `Casa` explícitamente.
- Commit solo con OK explícito del humano.

## Fase 0 — Base

- [x] — 2026-12-10 `git status` registrado: WIP sin commitear de `environment_system.rs` (untracked)
      + `hex_grid.rs`/`main.rs` modificados; este plan trabaja encima del WIP.
- [x] — 2026-12-10 `cargo test` en verde antes de tocar nada (recuento base anotado en Notas).

## Fase 1 — Tests en `src/environment_system.rs` (`#[cfg(test)] mod tests`)

Andamiaje: helper `app_entorno()` (`App::new()` + `MinimalPlugins` +
`init_resource::<EntornoBatalla>()` + `add_message::<EventoFinRondaGlobal>()` +
`add_systems(Update, actualizar_entorno_ronda)`) y helper `enviar_fin_de_ronda(app, n)`
(`write_message` × n). Sin espías: el propio recurso `EntornoBatalla` es el estado
observable. Bloques 1-4 son pruebas puras (sin App).

**Bloque 1 — Estado inicial (1)**

| # | Test | Qué fija |
|---|---|---|
| 1 | `el_entorno_por_defecto_empieza_en_ronda_1_dia_despejado` | `Default`: ronda 1 · Día · Despejado (GDD 06) |

**Bloque 2 — Alcance efectivo (`calcular_rango_efectivo`, 5)**

| # | Test | Qué fija |
|---|---|---|
| 2 | `arquero_de_dia_despejado_dispara_a_su_rango_completo` | Día+Despejado: 2→2 y 3→3 (sin modificadores) |
| 3 | `la_noche_recorta_al_arquero_a_un_hexagono` | Noche: 2→1 (GDD 06) |
| 4 | `la_niebla_recorta_al_arquero_a_un_hexagono` | Niebla de día: 2→1 |
| 5 | `la_lluvia_no_reduce_el_alcance` | Lluvia de día: 2→2 (la lluvia toca daño, no alcance) |
| 6 | `cuerpo_a_cuerpo_mide_siempre_un_hexagono` | Guarda `rango_base <= 1`: 1→1 incluso de noche/con Niebla |

**Bloque 3 — Multiplicador de daño (`multiplicador_dano_distancia`, 3)**

| # | Test | Qué fija |
|---|---|---|
| 7 | `despejado_no_modifica_el_dano_a_distancia` | 1.0 |
| 8 | `la_lluvia_resta_un_veinte_por_ciento_al_dano` | 0.80 (GDD 06) |
| 9 | `la_niebla_no_toca_el_dano_a_distancia` | 1.0 (solo visibilidad) |

**Bloque 4 — Bono de defensa por terreno (`obtener_bono_defensa_terreno`, 2)**

| # | Test | Qué fija |
|---|---|---|
| 10 | `los_bonos_de_terreno_siguen_la_tabla_del_gdd` | Llanura 0 · Bosque +5 · Montaña +8 · Agua −3 |
| 11 | `la_casa_no_otorga_bono_plano_de_defensa` | Casa → 0; el doc del test dirá que **no es cifra del GDD** (idea +20 % en GDD 12) |

**Bloque 5 — Sistema `actualizar_entorno_ronda` (6, App)**

| # | Test | Qué fija |
|---|---|---|
| 12 | `sin_fin_de_ronda_el_entorno_no_avanza` | Contrato negativo: `update()` sin eventos → ronda 1, Día |
| 13 | `un_fin_de_ronda_avanza_sin_alternar_momento` | 1 evento → ronda 2, sigue de día ((2−1)%3 ≠ 0) |
| 14 | `la_noche_cae_en_la_ronda_4` | 3 eventos → ronda 4 · Noche (GDD 06) y clima intacto |
| 15 | `el_alba_vuelve_en_la_ronda_7` | 6 eventos → ronda 7 · Día (GDD 06) |
| 16 | `varios_fin_de_ronda_en_un_frame_avanzan_varias_rondas` | Ronda 3 + 2 eventos en un frame → ronda 5 · Noche (bucle `read()`) |
| 17 | `el_cursor_del_reader_no_repite_el_avance` | Tras procesar 1 evento, un 2.º `update()` sin nuevos no avanza |

## Fase 2 — Figuras 1:1 (17 SVG nuevas, prefijo `entorno-`)

- [x] — 2026-12-10 Una figura por test en `doc/tests/bateria-tests/entorno-<nombre_del_test>.svg`,
      hoja de estilo del repo; hexes de terreno con sus colores/bonos donde aplique;
      líneas de ronda (1→4 noche, 4→7 alba) para el bloque 5.
- [x] — 2026-12-10 Verificación: cada SVG parsea como XML y tiene `viewBox`; `medir-svg.py` OK;
      revisión visual en navegador.

## Fase 3 — Documentación

- [x] — 2026-12-10 Crear `doc/tests/bateria-tests-environment-system.md`: cabecera de estado
      (✅ implementada — 17 tests, recuento del crate), enlace al GDD 06, «Cómo
      ejecutarlos», tabla de andamiaje (`app_entorno`, `enviar_fin_de_ronda`) y los 5
      bloques con columnas `Test | Qué comprueba | Por qué importa | Figura`; sección
      «Qué NO cubre todavía» (montaje en `main.rs`, clima activado por nadie, coste 3 PA
      del Bosque con lluvia = doc 07, integración del bono de terreno en `procesar_combate`).
- [x] — 2026-12-10 `verificar-1a1.py`: añadir `"doc/tests/bateria-tests-environment-system.md":
      "environment_system"` al diccionario `BATERIAS`.
- [x] — 2026-12-10 `python doc/tests/verificar-1a1.py` → salida 0 con la batería nueva dentro.

## Fase 4 — Verificación final

- [x] — 2026-12-10 `cargo test environment_system::tests` → 17/17.
- [x] — 2026-12-10 `cargo test` completo → base + 17 en verde.
- [x] — 2026-12-10 `verificar-1a1.py` → 0 · `medir-svg.py` → OK · XML de los 17 SVG.

## Fase 5 — Cierre

- [x] — 2026-12-10 Firmar las casillas de este plan con fecha real.
- [ ] Commit **solo con OK explícito** del humano. ← pendiente de OK; los cambios
      quedan en el working tree sin commitear.

## Fuera de alcance

- Registrar `EntornoBatalla` + `actualizar_entorno_ronda` en `main.rs` (hoy el sistema
  nunca corre en la partida real) — llega con su propio paso/plan.
- Activar Lluvia/Niebla (GDD 06: «ningún sistema activa Lluvia/Niebla todavía») — los
  tests fijan el clima a mano.
- El coste 3 PA del Bosque con lluvia (doc 07, movimiento) y la integración del bono de
  terreno en `procesar_combate` (doc 014 §2, TODO línea «bonos de terreno»).
- Cambiar la lógica del WIP: solo se prueba la existente; si un test destapara un desvío
  contra el GDD 06, se para y se pregunta.

## Notas de ejecución (2026-12-10)

- **Recuento base → final**: `cargo test` dio **137 passed / 0 failed** antes de tocar
  nada; tras añadir el módulo de tests: **154 passed / 0 failed** (137 + 17). Los 17 del
  módulo pasaron en el primer intento (`cargo test environment_system::tests` → 17/17).
- **Sin desvíos contra el GDD 06**: ningún test destapó divergencia; la lógica WIP
  coincide con el ciclo (noche ronda 4, alba ronda 7, lluvia ×0.80, tabla de terrenos).
  El único punto sensible (`Casa = 0`) ya estaba comentado por el humano y la batería lo
  documenta como cifra no-GDD.
- **`verificar-1a1.py`** → `environment_system tests=17 filas=17` y el total del repo
  queda **1:1 EN VERDE** (154 citas = 154 filas; 159 figuras en la carpeta, todas con
  dueño). Sin la entrada nueva en `BATERIAS` las 17 figuras habrían salido huérfanas.
- **`medir-svg.py`** → las 17 figuras OK en el primer pase tras dos retoques menores
  detectados en la revisión visual: etiqueta «enemigo» solapada en
  `entorno-cuerpo_a_cuerpo_mide_siempre_un_hexagono.svg` (hexes a 26 px de separación,
  etiqueta movida a la derecha) y subtítulo largo en `entorno-la_lluvia_no_reduce_el_alcance.svg`
  (recortado). XML: los 17 parsean (`[xml]` de PowerShell, 0 fallos).
- **Revisión visual**: capturas con Edge headless (PNG en carpeta temporal) — estilo
  consistente con las baterías existentes (tarjetas de ronda, hexes con bono, cajas de
  aserciones monoespaciadas, sin tildes ni ☾).
- **Corrección menor post-verificación**: el mensaje de aserción de
  `un_fin_de_ronda_avanza_sin_alternar_momento` mezclaba inglés («advance la ronda en 1»)
  → corregido a «avanza la ronda en 1»; re-ejecutado el filtro → 17/17 en verde.
- **Pendiente humano**: el commit. Working tree con `src/environment_system.rs`
  (untracked, WIP + tests), `doc/tests/bateria-tests-environment-system.md`, 17 SVG
  `entorno-*.svg`, `verificar-1a1.py` y este plan — todo sin commitear.