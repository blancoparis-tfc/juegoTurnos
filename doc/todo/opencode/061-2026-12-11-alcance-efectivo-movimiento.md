# Plan 061 — Tests de `sistema_movimiento_tactico`: alcance efectivo por entorno

> **Fecha**: 2026-12-11 · **HEAD**: `eee940a` (todo sin commitear)
> **Mirror**: este plan replica `C:\Users\blanc\.opencode\plan\049-2026-12-11-tests-alcance-efectivo-movimiento.md`
> (escrito en modo plan); la copia oficial para firmar es esta.

## Contexto

El WIP del usuario cableó el **alcance efectivo** (doc 014 §3 — «Sincronizar el alcance
visual y lógico con la noche») en `sistema_movimiento_tactico` (`src/game_systems.rs`).
Diff real (3 hunks, fotografiado):

1. `+ use crate::environment_system::EntornoBatalla;`
2. El sistema firma ahora `entorno: Res<EntornoBatalla>` (solo lectura).
3. CASO A: `distancia > rango_activo` pasa a ser
   `distancia > entorno.calcular_rango_efectivo(rango_activo)` (+ mensaje de log nuevo).

`calcular_rango_efectivo` (`environment_system.rs` 44-58) ya existía con sus 5 tests
unitarios (bloque 2 de la batería de entorno): guarda `rango_base <= 1` → 1;
**Noche o Niebla → 1**; resto → `rango_base` (la lluvia NO toca el alcance).

**Rotura**: `cargo test` → **146 ✅ / 16 ❌**. Las 16 son exactamente los tests de
`game_systems::tests` que registran `sistema_movimiento_tactico` (bloques 2, 3, 6 y 8):
su `App` no inicializa `EntornoBatalla` → pánico `Resource does not exist` en la
validación de parámetros. Ninguna aserción está mal; falta el andamiaje.

**Sin bug latente esta vez**: el `main()` real ya inicializa `EntornoBatalla`
(`main.rs:60`, añadido en el plan 060) y registra `sistema_movimiento_tactico`
(`main.rs:81`); `app_escena_con_combate()` también lo inicializa (`main.rs:308`).

## Objetivo

1. Recuperar los 16 tests sin tocar aserciones (fix de andamiaje, igual que fase A del 060).
2. Añadir **6 tests nuevos** (bloque 9) de la integración entorno → sistema táctico.
3. Documentar 1:1 (figura por test) y actualizar las dos baterías afectadas.

**Fuera de alcance**: cambiar la lógica del WIP (solo se prueba la existente); registrar
`actualizar_entorno_ronda` (deuda del 059); la **mitad visual** del alcance nocturno
(`render_system` pinta los anillos rojos con el `rango_ataque` crudo, no con el efectivo —
sincronizarlo es otro paso del doc 014 §3, se apunta como deuda); commit (solo con OK).

---

## Fase 0 — Base roja documentada

- [x] — 2026-12-11 `cargo test` → **146 passed / 16 failed**; las 16 son `game_systems::tests`
      (movimiento_gasta_punto_y_mueve_al_este, movimiento_sin_puntos_no_actua,
      movimiento_con_cola_vacia_no_panica, destino_fuera_del_tablero_no_mueve_ni_gasta_pa,
      destino_no_adyacente_se_descarta, solo_se_mueve_la_unidad_activa_de_la_cola,
      unidad_activa_sin_posicion_descarta_la_orden, la_orden_no_se_repite_al_siguiente_frame,
      destino_con_enemigo_ataca_en_lugar_de_mover, destino_con_aliado_bloquea_sin_gastar_pa,
      sin_pa_no_hay_ataque_contextual, dos_ordenes_en_el_mismo_frame_se_procesan_en_orden,
      arquero_dispara_a_distancia_dos, arquero_no_dispara_fuera_de_rango,
      arquero_ataca_tambien_a_distancia_uno, cuerpo_a_cuerpo_no_alcanza_a_distancia_2).
- [x] — 2026-12-11 Causa única confirmada: `Resource does not exist` (EntornoBatalla) en los 16.

## Fase A — Andamiaje (sin tocar aserciones)

- [x] — 2026-12-11 `src/game_systems.rs` → `app_base()` (línea ~427): `+.init_resource::<EntornoBatalla>()`
      con comentario: arranca en Día·Despejado → `calcular_rango_efectivo` devuelve el rango
      base → las cifras históricas de los bloques 2-8 no cambian.
      Se pone en `app_base()` (no en `app_movimiento()`) porque los tests del bloque 2
      registran el sistema desde `app_base()` directamente.
- [x] — 2026-12-11 `cargo test game_systems` → **33/33** · `cargo test` → **162/162**.

## Fase B — 6 tests nuevos: bloque 9 «Alcance efectivo en el turno»

Módulo tests de `src/game_systems.rs`:

- [x] — 2026-12-11 Import: `use crate::environment_system::{ClimaActual, MomentoDia};`
- [x] — 2026-12-11 Helper `fijar_entorno(app: &mut App, momento: MomentoDia, clima: ClimaActual)`
      (escribe en `resource_mut::<EntornoBatalla>()`; igual que `fijar_clima` en combate).
- [x] — 2026-12-11 Escala común: patrón del bloque 8 (`app_movimiento()` +
      `(emisor_orden, sistema_movimiento_tactico, contador_ataques).chain()` +
      `OrdenPendiente` + `con_casilla` + `perfil_con_rango` + cola con la activa).
      Ataque «sí» = `AtaquesDetectados.cantidad == 1` y PA gastado;
      descarte = `cantidad == 0`, PA intacto y `PosicionHex` original.

| # | Test | Entorno | Escena | Expected |
|---|---|---|---|---|
| 1 | `la_noche_recorta_el_alcance_del_arquero_a_un_hexagono` | Noche·Despejado | arquero (rango 2) en origen, enemiga a distancia 2 | sin ataque, PA 2, sin mover |
| 2 | `la_niebla_recorta_el_alcance_del_arquero_igual_que_la_noche` | Día·Niebla | igual que 1 | sin ataque, PA 2, sin mover |
| 3 | `de_noche_el_arquero_ataca_a_distancia_uno` | Noche·Despejado | arquero + enemiga a distancia **1** | ataque: PA 1, `ultimo == (activa, enemiga)`, sin mover |
| 4 | `el_cuerpo_a_cuerpo_ignora_la_noche_y_la_niebla` | Noche·Niebla | melee (`perfil`, rango 1) + enemiga adyacente | ataque: PA 1 (guarda `rango_base <= 1`) |
| 5 | `la_lluvia_no_recorta_el_alcance_del_arquero` | Día·Lluvia | arquero + enemiga a distancia 2 | ataque: PA 1 (la lluvia toca daño, no alcance) |
| 6 | `la_noche_no_toca_el_caminar` | Noche·Despejado | clic en casilla **vacía** adyacente | movimiento: PA 1, `PosicionHex == destino` (CASO B no lee entorno) |

- [x] — 2026-12-11 `cargo test game_systems::tests` → **39/39** · `cargo test` → **168/168**.
- [x] — 2026-12-11 Un solo `app.update()` por test; aserciones por estado (pos/PA/espía), nunca por logs.

## Fase C — 6 figuras SVG (regla 1:1)

En `doc/tests/bateria-tests/`, convención `juego-<nombre_del_test>.svg`:

- [x] — 2026-12-11 `juego-la_noche_recorta_el_alcance_del_arquero_a_un_hexagono.svg`
- [x] — 2026-12-11 `juego-la_niebla_recorta_el_alcance_del_arquero_igual_que_la_noche.svg`
- [x] — 2026-12-11 `juego-de_noche_el_arquero_ataca_a_distancia_uno.svg`
- [x] — 2026-12-11 `juego-el_cuerpo_a_cuerpo_ignora_la_noche_y_la_niebla.svg`
- [x] — 2026-12-11 `juego-la_lluvia_no_recorta_el_alcance_del_arquero.svg`
- [x] — 2026-12-11 `juego-la_noche_no_toca_el_caminar.svg`

Hoja de estilo del repo: fondo `#0f172a` `rx="12"`, `viewBox` + `width="100%"`, paleta
cian `#38bdf8` / ámbar `#f59e0b` / rojo `#f87171` / verde `#4ade80` / azul `#60a5fa`,
caja ASERCIONES monoespaciada, glifos seguros, **sin tildes en el texto SVG**.

## Fase D — Documentación

- [x] — 2026-12-11 `doc/tests/bateria-tests-game-systems.md`: cabecera 33→**39 tests** y crate
      137→**168** (el 137 venía obsoleto); intro con el bloque 9; «Los 30 tests»→«Los
      39 tests»; fila `app_base()` de la tabla de andamiaje (4 recursos) + fila nueva
      `fijar_entorno`; fila `app_movimiento()` (14 tests de bloques 6/8/9); sección
      «### Bloque 9 — Alcance efectivo en el turno (doc 014 §3, GDD 06)» con su tabla;
      6 entradas de galería; «NO cubre»: bala del alcance actualizada + bala obsoleta de
      los anillos rojos corregida (render ya los pinta, con el rango **crudo**);
      «Relación»: doc 014 §3, GDD 06 y batería de `environment_system`.
- [x] — 2026-12-11 `doc/tests/bateria-tests-environment-system.md`: recuento 162→**168**; bala
      «Nadie activa Lluvia/Niebla» (Niebla/Noche ya tienen consumidora real: bloque 9 de
      game_systems); línea 43 corregida («los anillos rojos» NO leen el alcance efectivo);
      «Relación»: `calcular_rango_efectivo` consumida por `sistema_movimiento_tactico`.
- [x] — 2026-12-11 `doc/tests/verificar-1a1.py`: **sin cambios** (la entrada `game_systems` existe;
      debe dar 39 filas = 39 tests).

## Fase E — Verificación y cierre

- [x] — 2026-12-11 `cargo test` completo → **168/168**.
- [x] — 2026-12-11 `python doc/tests/verificar-1a1.py` → 0 (game_systems 39 filas = 39 tests).
- [x] — 2026-12-11 `python doc/tests/medir-svg.py` → OK en las 6 figuras · XML de las 6 parsea.
- [x] — 2026-12-11 Revisión visual Edge headless de las 6 figuras.
- [x] — 2026-12-11 Firmar las casillas de este plan con fecha real.
- [ ] Commit **solo con OK explícito** del humano. ← pendiente de OK; los cambios
      quedan en el working tree sin commitear.

## Notas de ejecución (2026-12-11)

- **Recuento**: 146 ✅ / 16 ❌ al principio (todos `game_systems::tests`, causa única:
  `Resource does not exist` para `EntornoBatalla`) → **162/162** tras la fase A **sin tocar
  una aserción** (default Día·Despejado = rango base) → **168/168** tras la fase B.
- Los 6 tests del bloque 9 pasaron a la primera; el único tropiezo fue de compilación
  (faltaba `mut` en el binding de `fijar_entorno`), no de semántica: no destaparon ningún
  desvío del WIP contra el GDD 06 / doc 014 §3.
- `verificar-1a1.py` → `game_systems tests=39 filas=39` y **1:1 EN VERDE** del repo
  (168 citas = 168 filas; 173 figuras en la carpeta, todas con dueño). Sin cambios en el script.
- `medir-svg.py`: un desborde en la tarjeta de Lluvia (línea única «alcance x1 · dano x0.80»
  se pasaba del ancho de la caja) → partida en dos líneas y tarjeta a 56 px de alto;
  captura regenerada y OK. El resto salió limpio a la primera.
- Revisión visual Edge headless: 6/6 limpias (anillos efectivo/base, tarjetas de entorno y
  cajas ASERCIONES legibles; sin tildes en el texto SVG).
- **Sin bug latente**: el `main()` real ya inicializaba `EntornoBatalla` (plan 060) y
  registraba `sistema_movimiento_tactico`; la partida real ya corre con el alcance efectivo.
  La mitad **visual** (anillos rojos con el rango crudo) sigue pendiente: deuda del doc 014 §3.
- Working tree sin commitear: `src/game_systems.rs` (WIP del usuario + andamiaje + bloque 9),
  6 SVG `juego-*.svg` nuevos, las dos baterías actualizadas y este plan — además de los
  restos de los planes 059/060 (environment_system.rs, combate, main.rs, hex_grid.rs…).

## Decisiones tomadas

- **Bloque 9 nuevo, no extender el 8**: el bloque 8 fija la puerta por *perfil* (doc 013);
  el 9 la modula por *entorno* (doc 014 §3 / GDD 06). Semántica distinta → sección distinta.
- **`init_resource` en `app_base()` y no en `app_movimiento()`**: los tests del bloque 2
  montan el sistema desde `app_base()`; ponerlo ahí arregla los 16 de una sola pasada.
- **Default Día·Despejado como red de seguridad**: `calcular_rango_efectivo` devuelve el
  rango base, así que las 33 pruebas históricas conservan cada cifra (mismo criterio que
  la fase A del plan 060 con tablero vacío/Despejado).
- **Test 6 (`la_noche_no_toca_el_caminar`) incluido**: fija que el CASO B no lee entorno;
  sin él, un refactor que metiera el rango efectivo en el caminar pasaría desapercibido.
- **Nombres sin tildes** y en español, aserciones por estado, `MinimalPlugins` (reglas del repo).
