# Plan 094 - doc 030: oleada enemiga escalada — tests de los métodos nuevos, fixes de la WIP y sync de docs

> Fecha: 2026-12-20 · Estado: **completo** (push `67ad306..5a1602a` hecho y firmado) · Origen: petición del humano («puedes crear los test
> de los metodos nuevos de render_system.rs y game_system.rs y generar documentacion y crea los
> svg») sobre la WIP sin commitear en `src/game_systems.rs` + `src/render_system.rs` +
> `src/main.rs` + `src/save_system.rs`.

## Contexto verificado (2026-12-20)

- La WIP crea `generar_oleada_enemiga` (`game_systems.rs`, doc 030: orco `(2,−3)` y trasgo
  `(1,−3)` siempre; arquero esqueleto `(3,−3)` desde nivel 2; caudillo blindado `(0,−2)` desde
  nivel 3; escalado +15 PV / +3 daño / +def por nivel; máx. 4 enemigos, 2 PA) y **mueve**
  `desplegar_desde_reserva` de `save_system.rs` a `game_systems.rs`, añadiéndole el spawn de la
  oleada antes del despliegue de la reserva (queda una llamada duplicada comentada al final).
- `render_system.rs` amplía `zonas_despliegue_seguras` con 4 entradas, pero `(2,−3)` y `(1,−3)`
  quedan **duplicadas** y faltan las dos zonas aliadas del GDD 01 (`(−3,3)` y `(1,2)`).
- `main.rs` solo cambia imports (la cadena de `Startup` y la de `OnExit(Victoria)` siguen igual).
- La WIP compila (con dos avisos preexistentes `una`/`otra` en `render_system.rs:2501-2502`), pero
  **rompe 12 tests**: los 5 del bloque 4 de `save_system` y los 7 de la escena de `main` cuentan
  unidades y ahora la oleada suma 2 enemigos; el test de biomas de `render_system` esperaba 5 zonas.
- Decisiones confirmadas por el humano (2026-12-20):
  1. Zonas seguras de render **alineadas a las 9 coordenadas del GDD 01** (5 aliadas + 4 enemigas,
     sin duplicados) → cierra la deuda «5 vs 9» del TODO y permite pasar 022 a ✅.
  2. Velocidad del orco **corregida a 11** (el GDD 05 manda; la WIP tenía 9).
  3. La oleada **reemplaza** al enemigo de prueba del doc 010: `configurar_escena` deja de spawnearlo
     (`IaConVentaja` se conserva para el escenario de IA); los tests de `main` se readaptan a la oleada.
  4. El mapa de arquitectura **se sincroniza** en esta sesión (readme + figuras, mismo commit).
- Decisión añadida en ejecución (necesaria para que la campaña funcione): la cadena
  `OnExit(Victoria)` también spawnea la oleada del mapa nuevo (sistema nuevo
  `generar_oleada_mapa_nuevo`); sin ella, desde el mapa 2 el tablero nace sin enemigos y
  `verificar_fin_batalla` (que solo se dispara con `RemovedComponents<Unidad>`) nunca puede declarar
  la victoria — la campaña se estanca. La flag `PreparandoSiguienteMapa` se conserva.

## Fase 0 — fixes de código (WIP mínima)

- [x] `render_system.rs`: lista `zonas_despliegue_seguras` → las 9 del GDD 01: aliadas
      `(−2,3) (−1,3) (0,3) (−3,3) (1,2)` + enemigas `(2,−3) (1,−3) (3,−3) (0,−2)`, sin duplicados.
      — 2026-12-20
- [x] `game_systems.rs`: velocidad del orco 9 → 11; borrar la llamada duplicada comentada al final de
      `desplegar_desde_reserva`; sistema nuevo `generar_oleada_mapa_nuevo`
      (`mut Commands` + `Res<DatosCampana>` + assets) para la cadena `OnExit(Victoria)`.
      — 2026-12-20
- [x] `main.rs`: `EscenarioInicial::Actual` deja de spawnear al enemigo del doc 010 (se retira
      `spawn_enemigo_actual`); `IaConVentaja` intacto; la cadena `OnExit(Victoria)` inserta
      `generar_oleada_mapa_nuevo` entre `dibujar_tablero_inicial` y `desplegar_reserva_en_tablero`
      (cadena de seis, comentario actualizado). — 2026-12-20
- [x] La oleada spawnea ahora con sus componentes visuales y económicos (`Mesh2d` círculo rojo
      compartido, `MeshMaterial2d`, `Transform` z=10, `Elevacion::Llanura`, `EconomiaUnidad` 0/`false`):
      sin ellos los enemigos de la oleada serían invisibles y el test `las_fichas_usan_malla...` fallaba.
      — 2026-12-20
- [x] `render_system.rs`: limpiar los bindings sin usar `una`/`otra` (test
      `las_barras_comparten_una_sola_malla`). — 2026-12-20
- [x] `cargo test` compila sin avisos nuevos; fallos esperados anotados: 15 (1 render biomas +
      4 save + 9 main + 1 battle-end tras la oleada). — 2026-12-20

## Fase 1 — tests nuevos y readaptados (+ SVGs 1:1)

- [x] `game_systems::tests` (bloque 11 nuevo, 5 tests): oleada nivel 1 con las stats del
      GDD 05 (orco 85/18/6/vel 11/rango 1 `[InfanteriaLigera]`, trasgo 65/16/4/vel 16, 2 PA, bando
      enemigo, `Experiencia::default()`, malla/material compartidos); nivel 2 añade esqueleto
      `(3,−3)` rango 2 `[Distancia]` + escalado orco 100/21/7 y trasgo 80/19/5; nivel 3 añade
      caudillo `(0,−2)` 140/28/12 (cifras del GDD) + orco 115/24/8; tope de 4 enemigos desde nivel
      4 (orco 130/27/9, escalado sin tope); componentes visuales/económicos completos (regresión de
      la WIP). `generar_oleada_mapa_nuevo` se ejercita como sistema Startup en los 5 tests y como
      parte de la cadena `OnExit(Victoria)` en el test de batalla. — 2026-12-20
- [x] `render_system::tests`: `dibujar_tablero_rellena_el_mapa_logico` con el reparto nuevo de las 9
      zonas `[21, 21, 13, 6]` y las 9 zonas en Llanura (el chequeo de zonas quedó integrado en ese
      test; no hace falta uno aparte). — 2026-12-20
- [x] `save_system::tests` (bloque 4): conteos con la oleada — escuadra base 4, archivo con 3
      veteranos 6 (nivel 2: orco + trasgo + esqueleto), reserva larga 7 (5 desplegadas + 2 de
      oleada), corrupto 4; los tests ya importan `desplegar_desde_reserva` desde `game_systems.rs`.
      — 2026-12-20
- [x] Tests de `main.rs` readaptados a la escena reserva + oleada: cola trasgo 16 > héroe 15 > orco
      11 > soldado 10; victoria = aniquilar los 2 enemigos de la oleada. Renombrados los que dejaban
      de decir verdad: `la_escena_crea_camara_y_cuatro_unidades`,
      `el_orco_de_la_oleada_muere_en_cinco_golpes`, `el_trasgo_activo_muere_y_el_turno_pasa_al_heroe`,
      `los_enemigos_de_la_oleada_tienen_sus_estadisticas`, `el_escenario_actual_no_spawn_enemigos_por_su_cuenta`.
      — 2026-12-20
- [x] `battle_end_system::tests`: `app_cadena` refleja la cadena de seis de `main.rs` (con
      `generar_oleada_mapa_nuevo`); el test de la cadena afirma la oleada del nivel 2 (orco + trasgo
      + esqueleto en sus coordenadas) y el héroe curado en `(0,1)`. — 2026-12-20
- [x] `cargo test` completo: **368 pasan / 0 fallan** (363 + 5 nuevos del bloque 11; los renombrados
      no cambian el conteo). Avisos: solo los 4 preexistentes fuera de alcance. — 2026-12-20
- [x] `python doc/tests/verificar-1a1.py` en verde con el recuento nuevo (tras baterías y SVGs):
      368 tests / 368 citas + 6 exentas = 374 figuras. — 2026-12-20

## Fase 2 — documentación

- [x] Baterías: `bateria-tests-game-systems.md` (filas nuevas + SVGs), `bateria-tests-render-system.md`,
      `bateria-tests-save-system.md`, `bateria-tests-main.md`, `bateria-tests-battle-end-system.md`.
      — 2026-12-20
- [x] SVGs nuevos/retocados: 21 figuras (1 map + 5 juego + 10 main + 1 battle-end + 4 save), parseo
      XML + `viewBox` + `medir-svg.py` en verde y revisión **visual** en navegador (capturas una a una).
      — 2026-12-20
- [x] `doc/arquitectura/readme.md` + figuras: `desplegar_desde_reserva` muda a `game_systems.rs`,
      filas de `generar_oleada_enemiga`/`generar_oleada_mapa_nuevo`, cadena `OnExit(Victoria)` de seis,
      anclajes `archivo:línea` refrescados. — 2026-12-20
- [x] TDD `doc/tdd/01-panorama-general.md` + sus 2 figuras: módulos (oleada en `game_systems`),
      registros de `main.rs` (cadena de seis), recuentos de tests por batería. Además readme del TDD
      (fotografía 064–094, 368 tests, pasos 003–030), `03-turnos-y-movimiento.md` (bloque 11),
      `04-combate.md` (end-to-end del orco) y `05-render-y-picking.md` (21/21/13/6, 9 zonas,
      anclajes). — 2026-12-20
- [x] GDD: 05 sección de oleadas → ✅ con notas de implementación (orco vel 11, posiciones, tope 4,
      2 PA, oleada también en `OnExit(Victoria)`); matriz 022 → ✅ y 030 → ✅; notas de 03-combate,
      08-victoria y 11-arquitectura; readme resumen y fecha de revisión. **Desviación del plan**: el
      conteo «29/48» omitía el 028, cuyo único hueco (la oleada en el reinicio) lo cierra este plan —
      la matriz queda **30/48** (022, 028 y 030 en ✅). Además 05 cierra la desviación del generador
      (lista ya en las 9 zonas) y 11 pasa a 37 sistemas/8 recursos/15 módulos reales. — 2026-12-20
- [x] `TODO.md`: cerrar la deuda «5 vs 9 zonas seguras» (los ítems de Próximos Pasos 1 y 2 caen:
      oleada hecha y zonas alineadas), ítems de oleadas/hechos actualizados, recuentos (37 sistemas,
      368 tests, `game_systems` 51) y anclajes (`desplegar_desde_reserva` → `game_systems.rs:602`,
      `desplegar_reserva_en_tablero` → `save_system.rs:238`). Extra no previsto: sync del doc
      conceptual ECS (`assets-y-handles.md` + su SVG) — distribución nueva 21/21/13/6 con las 61
      losetas repintadas desde la reproducción validada `mapa094.py` (solo cambian `(0,−2)` y
      `(3,−3)` → Llanura), la ficha enemiga pasa a ser el orco de la oleada `(2,−3)` de
      `generar_oleada_enemiga` y el total de la escena a 65 entidades (61 losetas + 4 fichas);
      SVG verificado (XML + `viewBox` + `medir-svg.py` + revisión visual). — 2026-12-20
- [ ] Firmar este plan conforme se avance (`— 2026-12-20`).

## Fase 3 — verificación y cierre

- [x] `cargo test` completo en verde (**368 passed, 0 failed**); `verificar-1a1.py` en verde
      (368 tests / 368 citas + 6 exentas = 374 figuras); barrido `medir-svg.py` de los 29 SVGs
      vigentes tocados por el plan (de los 34 del cambio set, 5 son borrados) con 0 desbordes, y
      revisión **visual** en navegador hoja a hoja durante las fases 1 y 2.
      - 2026-12-20
- [x] Commit corto en imperativo (código + tests + docs + plan en el mismo commit).
      - 2026-12-20
- [x] Push a `origin/main` (confirmar con el humano antes) + commit `docs: firmo el push`.
      - 2026-12-20 (push `67ad306..5a1602a` confirmado por el humano)