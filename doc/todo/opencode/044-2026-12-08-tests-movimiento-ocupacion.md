# Plan 044 — Tests de `sistema_movimiento_tactico` con ocupación (aliado/enemigo) + documentación y SVGs

> Plan de sesión de `hex_tactics` (2026-12-08). Correlativo 044 (el 043 es el plan TDD del mismo
> día). Ejecución: agente de código; las casillas se firman `— AAAA-MM-DD` al verificarse.

## Contexto (estado verificado el 2026-12-08)

WIP **sin commitear** en `src/game_systems.rs`: `sistema_movimiento_tactico` (entonces en la línea
134) cambió de firma y de comportamiento:

- Firma nueva: `MessageReader<EventoOrdenMovimiento>`, `MessageWriter<EventoAtaque>`,
  `Query<(Entity, &mut PosicionHex, &mut PuntosAccion, &PerfilCombate), With<Unidad>>`,
  `Res<ColaIniciativa>`, `Res<TableroTactico>`.
- Comportamiento: 7 puertas y 3 desenlaces excluyentes sobre el ocupante del destino —
  **CASO A** casilla vacía → mover y gastar 1 PA; **CASO B** aliado → no se mueve y **no** gasta
  PA; **CASO C** enemigo → no se mueve, gasta 1 PA y emite `EventoAtaque` (lo consume
  `procesar_combate`).

Tres hechos confirmados con herramientas:

1. **Bug en el WIP**: `src/game_systems.rs:227` tenía `Nome => {` en vez de `None => {`. Una
   etiqueta en minúscula es un **patrón de binding irrefutable**: casa con cualquier valor, así
   que CASO B y CASO C quedaban inalcanzables (`cargo check` emitía 2 avisos `unreachable_patterns`).
   Las unidades se pisarían y jamás se atacaría. Los tests nuevos de CASO B/C lo destapan.
2. **Tests rotos**: `cargo test game_systems::tests` → **8 fallan / 12 pasan** (crate: 100
   tests). Los 8 de movimiento (bloques 2-3) paniquean con «Message not initialized» porque
   `app_base()` no registra `EventoAtaque`, que el sistema nuevo escribe; y aunque se registrara,
   los spawns de los tests no llevaban `PerfilCombate`, así que las unidades caían fuera de la
   Query y nada se movería.
3. **Mapa ECS desfasado** (decisión del humano: **incluirlo en esta sesión**):
   `doc/arquitectura/readme.md` línea 38 (firma y línea citada del sistema), línea 84 (`EventoAtaque`:
   «Emisores: nadie en la app») y línea 55 (`PerfilCombate`: ahora también lo lee el movimiento).

Decisiones del humano (2026-12-08): incluir la sincronización del mapa ECS; alcance de tests
nuevos = **los 5 propuestos**.

## Paso 0 — Arreglar el WIP antes que los tests

- [x] Corregir `Nome` → `None` en `src/game_systems.rs:227` (CASO A). — 2026-12-08
- [x] `cargo check`: debe desaparecer el aviso `unreachable_patterns` (los `dead_code` de
      siempre — `CasillaBajoCursor`, variantes de `TipoTerreno` — se quedan). — 2026-12-08
- [x] Opcional (limpieza mínima): borrar las dos líneas de código viejo comentado junto a la
      firma (`// mut query: Query<(&mut PosicionHex...` y `//if let Ok((mut posicion, mut pa))...`). — 2026-12-08
      (nota: al borrar la segunda, se restauró de paso la puerta 3 de vecindad, que un edit
      intermedio había eliminado; `cargo check` y la batería lo verifican)

## Paso 1 — Andamiaje de tests (`src/game_systems.rs`, `mod tests`)

- [x] `app_base()`: añadir `.add_message::<EventoAtaque>()` (sin ello, el `MessageWriter` del
      sistema panifica en validación — es exactamente el fallo actual de los 8 tests). — 2026-12-08
- [x] Helper de spawn con perfil de combate: `perfil(bando_jugador: bool)` construye
      `PerfilCombate { dano_base: 10, defensa_base: 5, rasgos: vec![], bando_jugador }` (no
      deriva `Default`). — 2026-12-08
- [x] Espía de ataques: recurso `AtaquesDetectados { cantidad: u32, ultimo: Option<(Entity, Entity)> }`
      + sistema `contador_ataques` con `MessageReader<EventoAtaque>`. — 2026-12-08
- [x] En los tests que lo necesiten, el espía se encadena **después** del sistema:
      `(emisor_orden, sistema_movimiento_tactico, contador_ataques).chain()`. — 2026-12-08
- [x] APIs de Bevy 0.20.1: todas ya usadas en el repo (`MessageReader` con payload, `ResMut`,
      `Entity` como clave/igualdad); nada nuevo que verificar con bevy-manual. — 2026-12-08

## Paso 2 — Adaptar los 8 tests existentes (bloques 2-3)

- [x] Añadir `PerfilCombate` (bando jugador, helper `perfil(true)`) a los 9 spawns de los 8 tests
      de movimiento/órdenes. — 2026-12-08
- [x] Las aserciones de estado NO cambian (mismo contrato visible); los tests de economía y de
      avance de turno no tocan la Query nueva — no se tocan. — 2026-12-08
- [x] `cargo test game_systems::tests` → 20/20 en verde. — 2026-12-08

## Paso 3 — Los 5 tests nuevos (ocupación y ataque contextual)

- [x] `destino_con_aliado_bloquea_sin_gastar_pa` (CASO B). — 2026-12-08
- [x] `destino_con_enemigo_ataca_en_lugar_de_mover` (CASO C, espía con par atacante/defensor). — 2026-12-08
- [x] `enemigo_a_distancia_no_se_ataca` (orden de puertas: vecindad antes que ocupación). — 2026-12-08
- [x] `sin_pa_no_hay_ataque_contextual` (puerta de PA antes que la decisión táctica). — 2026-12-08
- [x] `unidad_activa_sin_posicion_descarta_la_orden` (puerta «sin PosicionHex», doc 011). — 2026-12-08
- [x] Verificación: `cargo test game_systems::tests` → **25 en verde**; `cargo test` → **105 en
      verde**. — 2026-12-08

## Paso 4 — Documentación de la batería (`doc/tests/bateria-tests-game-systems.md`)

- [x] Cabecera: recount «25 tests en `game_systems::tests`» y total real del crate (100 →
      105; el doc decía «95 totales», estaba desfasado — cuadrado con `cargo test`). Menciona la
      ocupación de casillas y el ataque contextual. — 2026-12-08
- [x] Tabla de andamiaje: `app_base()` ahora registra también `EventoAtaque`; filas nuevas para
      `perfil(bando_jugador)`, `AtaquesDetectados` + `contador_ataques` y `app_movimiento()`;
      nota de que las unidades de movimiento necesitan `PerfilCombate` (la Query lo exige). — 2026-12-08
- [x] Bloque 2: la escala común pasa a «4 puertas» (existe → tiene posición → distancia 1 →
      PA ≥ 1) con remitente al Bloque 6; los tests nuevos se documentan en una **sección nueva
      «Bloque 6»** con su tabla de 5 filas y columna «Figura» (sin renumerar 4/5, que el mapa
      ECS referencia) — regla 1:1. — 2026-12-08
- [x] Insertadas las 5 figuras nuevas al final del md (embed `![...](bateria-tests/...)` + pie
      cursivo con la descripción, como las existentes). — 2026-12-08
- [x] Sección «Qué NO cubre todavía»: el punto «Ocupación de casillas» pasa a cubierto (Bloque 6)
      con el matiz de que se deduce de las `PosicionHex` y que la resolución la hace
      `procesar_combate`. — 2026-12-08
- [x] Sección «Relación con el resto del proyecto»: enlazada la batería de combate como
      consumidora de `EventoAtaque` (emisor del CASO C). — 2026-12-08

## Paso 5 — SVGs nuevos (uno por test, regla 1:1)

- [x] Creados los 5 en `doc/tests/bateria-tests/` con el estilo común (fondo `#0f172a` rx 12,
      hex pointy-top r15, `x = 26·(q + r/2)`, `y = −22.5·r`, acentos por rol, caja de ASERCIONES
      y pie con el nombre del test, sin glifos tofu). — 2026-12-08
  - [x] `juego-destino_con_aliado_bloquea_sin_gastar_pa.svg`
  - [x] `juego-destino_con_enemigo_ataca_en_lugar_de_mover.svg`
  - [x] `juego-enemigo_a_distancia_no_se_ataca.svg`
  - [x] `juego-sin_pa_no_hay_ataque_contextual.svg`
  - [x] `juego-unidad_activa_sin_posicion_descarta_la_orden.svg`
- [x] Los 20 SVGs existentes de bloques 1-5 siguen describiendo el mismo comportamiento visible
      (solo cambia el andamiaje): **no** redibujados. — 2026-12-08
- [x] Verificación obligatoria: los 5 parsean como XML con `viewBox`; `verificar-1a1.py` →
      **1:1 EN VERDE** (25 ↔ 25); revisión visual con capturas headless de Edge — corregidos
      desperfectos (etiquetas de coordenadas solapadas en `enemigo_a_distancia`, sube la del
      hex intermedio). — 2026-12-08

## Paso 6 — Sincronizar el mapa de arquitectura ECS (`doc/arquitectura/readme.md`)

(decisión del humano 2026-12-08: incluirlo; va en el mismo commit del cambio de firma)

- [x] Fila de `sistema_movimiento_tactico` (sección 1): firma real nueva (los 5 parámetros) y
      línea citada re-grepeada — la fn está en `game_systems.rs:134`;Tests → bloques 2-3 (8) y 6
      (5). De paso corregidas las líneas obsoletas de `calcular_linea_de_tiempo` (85),
      `sistema_economia_ronda` (259), `detectar_input_fin_turno` (298) y `gestionar_avance_turno`
      (310). — 2026-12-08
- [x] Fila `EventoAtaque` (sección 4): emisores = `sistema_movimiento_tactico` (CASO C);
      «Estado» actualizado (la cadena app+tests sigue completa). — 2026-12-08
- [x] Fila `PerfilCombate` (sección 2): lectores = `procesar_combate` **y**
      `sistema_movimiento_tactico` (lee el bando); tests + bloque 6. También filas de
      `PosicionHex` (lo lee el movimiento para la ocupación) y `PuntosAccion` (gasta 1 al atacar
      y puerta PA ≥ 1). — 2026-12-08
- [x] Figuras: `mapa-general.svg` gana la arista movimiento → `EventoAtaque` (verde, con flecha
      y etiqueta bajo la píldora); `flujo-combate.svg` actualiza el emisor (ya no «nadie en la
      app»: CASO C del plan 044) y la nota del pie. XML + `viewBox` + revisión visual con
      capturas (corregido solape de etiqueta con las píldoras del combate). — 2026-12-08
- [x] Greps del pie: los `derive` pasan de 28 a **29** (nace `AtaquesDetectados` como andamiaje
      de test) — comentario actualizado; los 10 registros de producción de `main.rs` siguen
      cuadrando. — 2026-12-08

## Paso 7 — Cierre, verificación y commit

- [x] `cargo test` completo en verde (**105 passed, 0 failed**) y `verificar-1a1.py` en verde
      (1:1 EN VERDE, crate 105). — 2026-12-08
- [x] Opcional humo manual: **saltado** (decisión de sesión) — con las dos fichas del arranque
      (ambas del bando jugador) solo se vería el CASO A/B; el CASO C no es reproducible en la app
      real hasta que exista un bando enemigo. — 2026-12-08
- [x] `TODO.md`: fila de ocupación actualizada (el movimiento ya la comprueba deduciéndola de las
      `PosicionHex`); quedan apuntados el consumo real de `EventoAtaque`, los ingresos de casas y
      la IA enemiga. Recuento de tests de la sección de turnos: 10 → 25. — 2026-12-08
- [x] Plan canónico en `doc/todo/opencode/044-2026-12-08-tests-movimiento-ocupacion.md` con todas
      las casillas firmadas; commit único con código + docs + mapa + figuras + `TODO.md`. — 2026-12-08

## Fuera de alcance (deuda que queda apuntada)

- Resolución de combate completa (`procesar_combate` ya tiene su propia batería; aquí solo se
  fija que el movimiento **emite** el mensaje correcto).
- Ingresos reales de casas en la economía, IA enemiga (doc 023), pathfinding (docs 020/021) y
  animación de desplazamiento (doc 042).
- GDD: el ataque contextual desde una orden de movimiento es diseño nuevo del WIP; si el humano
  lo confirma como contrato, añadir su sección/trazabilidad al GDD en una sesión aparte.