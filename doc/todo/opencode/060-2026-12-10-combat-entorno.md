# 060 — Integración entorno×combate (doc 014 §2): tests de `combat_system.rs` actualizados y ampliados

> Plan redactado y ejecutado el 2026-12-10 en la conversación (modo plan → ejecución).
> Correlativo del repo: el mayor existente era 059.

## Contexto verificado (2026-12-10)

- El humano cambió `procesar_combate` (WIP sin commitear): la firma ahora pide
  `Res<TableroTactico>` + `Res<EntornoBatalla>`; paso 3 nuevo (atacante con rasgo
  `Distancia` → `multiplicador_dano *= entorno.multiplicador_dano_distancia()`, Lluvia
  ×0.80) y paso 5 nuevo (bono de terreno del defensor desde `tablero.casillas` con
  fallback `Llanura`; `defensa_efectiva = (defensa_base + bono).max(0)`; el flanqueo
  sigue anulándolo todo). `hex_grid.rs` añade la variante `Agua` a `TipoTerreno`.
- **24 tests rotos** por la firma nueva (suite en 130 ✅ / 24 ❌):
  - 22 × `combat_system::tests`: `app_combate()` no inicializa los dos recursos →
    «Resource does not exist». `TableroTactico::default()` = tablero vacío → fallback
    Llanura (bono 0) y `EntornoBatalla::default()` = Despejado (×1.0), así que **todas
    las aserciones existentes siguen siendo válidas**: solo faltan `init_resource`.
  - 2 × `main::tests` (`el_enemigo_de_la_escena_muere_en_dos_golpes`,
    `el_heroe_activo_muere_y_el_turno_pasa_al_enemigo`): `app_escena_con_combate()`
    registra `procesar_combate` pero no inicializa `EntornoBatalla`.
- **Bug latente fuera de los tests**: el `main()` real inicializa `TesoreriaJugador`,
  `ColaIniciativa` y `TableroTactico` pero **no `EntornoBatalla`** → el juego real
  panicaría en el primer combate. El humano dio OK para incluir el fix de 1 línea.
- La batería `bateria-tests-combat-system.md` decía «de 137 totales del crate»: venía
  desactualizada (el crate llevaba 154 desde el plan 059). Tras este plan: **162**.

## Reglas del repo que aplican

- Tests con `MinimalPlugins`, nunca `DefaultPlugins`; nombres en español sin tildes;
  aserciones por estado (vida/XP), no logs.
- Regla 1:1: cada test nuevo → fila en la batería + figura SVG propia
  (`verificar-1a1.py` → 0). Prefijo `combate-`.
- SVG: fondo `#0f172a` con `rx="12"`, `viewBox` + `width="100%"`, paleta cian/ámbar/
  rojo/verde/azul, glifos seguros, sin tildes en el texto SVG; verificación XML +
  `medir-svg.py` + revisión visual.
- Fórmula de referencia (no se duplica en docs, se enlaza): `dano = max(1,
  round(dano_base × multiplicador) − defensa_efectiva)`.
- Commit solo con OK explícito del humano.

## Fase 0 — Base

- [x] — 2026-12-10 `cargo test` en rojo documentado: 130 passed / 24 failed (lista de rotos arriba).
- [x] — 2026-12-10 Diff de `combat_system.rs` revisado: los 3 puntos del cambio quedan fotografiados.

## Fase A — Andamiajes (3 fixes de recursos)

- [x] — 2026-12-10 `combat_system.rs` → `app_combate()`: `+.init_resource::<TableroTactico>()` y
      `+.init_resource::<EntornoBatalla>()` (y comentario explicando tablero vacío =
      Llanura, Despejado = ×1.0: las cifras viejas no cambian).
- [x] — 2026-12-10 `main.rs` → `app_escena_con_combate()`: `+.init_resource::<EntornoBatalla>()`.
- [x] — 2026-12-10 `main.rs` → `main()` real: `+.init_resource::<EntornoBatalla>()` (fix del bug
      latente, OK dado por el humano).
- [x] — 2026-12-10 `cargo test` → 154/154 (los 24 rotos vuelven a verde sin tocar aserciones).

## Fase B — 8 tests nuevos (bloque 6 «Entorno en combate», doc 014 §2)

Helpers nuevos en el módulo de tests: `insertar_terreno(app, q, r, TipoTerreno)` y
`fijar_clima(app, ClimaActual)`. Escala común: atacante en (1,0), defensor en (0,0),
vida 50, elevación Llanura; rasgos iguales entre atacantes y defensores salvo donde
el test pida flanqueo. Números calculados contra
`max(1, round(dano × mult) − defensa_efectiva)`:

| # | Test | Escena | Esperado |
|---|---|---|---|
| 1 | `la_lluvia_resta_el_veinte_por_ciento_al_arco` | [Dist] 25 dano, def 0, Lluvia | 20 daño → vida 30 |
| 2 | `la_lluvia_no_toca_el_dano_cuerpo_a_cuerpo` | [Inf.Lig] 25 dano, def 0, Lluvia | 25 daño → vida 25 |
| 3 | `niebla_y_noche_no_tocan_el_dano_en_combate` | [Dist] 25 dano, def 0, Noche+Niebla | ×1.0 → vida 25 |
| 4 | `el_bosque_del_defensor_suma_cinco_a_su_defensa` | def 5 en Bosque | 25−10 = 15 → vida 35 |
| 5 | `la_montana_del_defensor_suma_ocho_a_su_defensa` | def 5 en Montana | 25−13 = 12 → vida 38 |
| 6 | `el_agua_resta_tres_a_la_defensa_del_defensor` | def 5 en Agua | 25−2 = 23 → vida 27 |
| 7 | `la_defensa_no_baja_de_cero_con_agua` | def **2** en Agua | (2−3).max(0)=0 → 25 daño → vida 25 |
| 8 | `el_flanqueo_anula_la_cobertura_del_bosque` | def 5 en Bosque + aliado [Cab] flanquea | defensa 0 → 25 daño → vida 25 |

El fallback «casilla fuera del tablero = Llanura» ya queda fijado implícitamente por
los 22 tests con tablero vacío; no lleva test dedicado.

- [x] — 2026-12-10 8 tests escritos y en verde (`cargo test combat_system::tests` → 35/35).

## Fase C — Figuras 1:1 (8 SVG nuevas, prefijo `combate-`)

- [x] — 2026-12-10 Una figura por test en `doc/tests/bateria-tests/combate-<nombre_del_test>.svg`,
      hoja de estilo del repo: hexes de terreno con su color/bono, tarjeta de
      multiplicador climático donde aplique, caja ASERCIONES monoespaciada.
- [x] — 2026-12-10 Verificación: XML válido, `medir-svg.py` OK, revisión visual Edge headless.

## Fase D — Documentación

- [x] — 2026-12-11 `bateria-tests-combat-system.md`: cabecera 27→**35 tests** y recuento del crate
      137→**162** (además de enlazar el doc 014); snippet del andamiaje actualizado con
      los dos `init_resource` y su explicación; helpers nuevos en la sección de
      escenario; sección «Bloque 6 — Entorno en combate (doc 014 §2)» con su tabla;
      quitar de «Qué NO cubre todavía» la bala de Lluvia/bonos de terreno (ya existen);
      enlace al doc 014 y a la batería de `environment_system` en «Relación».
- [x] — 2026-12-11 `bateria-tests-environment-system.md`: recuento 154→**162**; actualizar las balas
      obsoletas («el bono de terreno aún no entra en el combate» → ya entra, bloque 6
      de la batería de combate; «nadie activa Lluvia/Niebla» se mantiene, pero el
      combate ya lo lee); el montaje de `main.rs` queda a medias: el recurso ya se
      inicializa, el sistema `actualizar_entorno_ronda` sigue sin registrarse.
- [x] — 2026-12-11 `verificar-1a1.py`: **sin cambios** (la entrada `combat_system` ya existe).
- [x] — 2026-12-11 Typos en los comentarios nuevos de `combat_system.rs`: «pora»→«para»,
      «Penalizacion»→«Penalización», «Calculo»→«Cálculo».

## Fase E — Verificación final

- [x] — 2026-12-11 `cargo test` completo → **162/162**.
- [x] — 2026-12-11 `python doc/tests/verificar-1a1.py` → 0 (combat_system 35 filas = 35 tests).
- [x] — 2026-12-11 `python doc/tests/medir-svg.py` → OK en las 8 figuras nuevas · XML de las 8.
- [x] — 2026-12-11 Revisión visual Edge headless de las 8 figuras.

## Fase F — Cierre

- [x] — 2026-12-11 Firmar las casillas de este plan con fecha real.
- [ ] Commit **solo con OK explícito** del humano. ← pendiente de OK; los cambios
      quedan en el working tree sin commitear.

## Fuera de alcance

- Registrar `actualizar_entorno_ronda` en el `Update` de `main.rs` (el ciclo
  día/noche sigue sin correr en la partida real; llega con su propio paso — deuda del
  plan 059).
- Activar Lluvia/Niebla dinámicamente (GDD 06: «ningún sistema activa todavía»); los
  tests fijan el clima a mano.
- La arista `Anticaballeria → Caballería` del GDD 03 (sigue sin implementar).
- Cambiar la lógica del WIP de `procesar_combate`: solo se prueba la existente.

## Notas de ejecución (2026-12-10 → 2026-12-11)

- **Recuento**: 130 ✅ / 24 ❌ al principio (22 de `combat_system` + 2 de `main`, todas por
  los dos recursos nuevos de la firma de `procesar_combate`) → **162 passed / 0 failed**
  al final. Los 22 tests de combate volvieron a verde **sin tocar una aserción**:
  tablero vacío (fallback Llanura, bono 0) y Despejado (×1.0) dejan las cifras
  históricas intactas.
- Los 8 tests del bloque 6 pasaron en el primer intento (`cargo test combat_system::tests`
  → 35/35); no destaparon ningún desvío del WIP contra el GDD 03/06.
- **Fix del bug latente**: el `main()` real ya inicializa `EntornoBatalla`; el juego ya
  no panickea en el primer combate. El sistema `actualizar_entorno_ronda` sigue sin
  registrarse (fuera de alcance, deuda del plan 059).
- `verificar-1a1.py` → `combat_system tests=35 filas=35` y **1:1 EN VERDE** del repo
  (162 citas = 162 filas; 167 figuras en la carpeta, todas con dueño). El script quedó
  sin cambios, como se esperaba.
- `medir-svg.py` → las 8 figuras OK; XML: 8/8 parsean. Revisión visual Edge headless:
  un retoque menor (la etiqueta «Bosque +5» del flanqueo quedaba cruzada por el anillo
  discontinuo → bajada a y=164 y captura regenerada); el resto salió limpio a la
  primera.
- Ejecución arrancada el 2026-12-10 y las casillas de las fases D/E/F firmadas el
  2026-12-11 (sesión que cruzó la medianoche); el trabajo técnico fue el mismo día.
- **Pendiente humano**: el commit. Working tree: `src/combat_system.rs` y `src/main.rs`
  (WIP + fixes), 8 SVG `combate-*.svg` nuevos, las dos baterías actualizadas y este
  plan — todo sin commitear.