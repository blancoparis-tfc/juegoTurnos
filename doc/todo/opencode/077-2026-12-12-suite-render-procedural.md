# Plan 077 — Adaptar la suite de render al mapa procedural (paso 022) + sync del mapa ECS

> Fecha: 2026-12-12 · Estado: ✅ completado · Petición del humano: adaptar los 31 tests rojos de
> `render_system::tests` al WIP del generador procedural cableado en `dibujar_tablero_inicial`
> (eligió «Adaptar la suite ahora»). El WIP es del humano y **no se rediseñó**: la tanda sólo
> adapta el test-bed y las aserciones a lo que el WIP ya hace.

## Contexto verificado

- El WIP (`src/render_system.rs`, uncommiteado): `dibujar_tablero_inicial` pide ahora
  `Res<DatosCampana>`, rellena `TableroTactico.casillas` con `generar_mapa_procedural(4,
  (nivel+1)·1042, zonas)` — semilla 1042 con el `Default` de campaña (nivel 0) — y **pisa encima**
  el puente 3×3 (`(0,1) = Montana`, resto Llanura). La malla visual sigue siendo el 3×3.
- Síntoma inicial: 31 fallos, todos «Resource does not exist» (el `App` de test no inicializaba
  `DatosCampana`); tras arreglar el bed, 3 fallos de aserción ancladas al 3×3.
- Decisiones del humano en esta sesión: restaurar `ui_system.rs` (borrado accidental, plan 076) y
  adaptar la suite (esta tanda).

## Tareas

- [x] **T1.** Test-bed: `app_render()` inicializa `crate::save_system::DatosCampana` (tiene
  `Default`, nivel 0 → semilla 1042 = mapa canónico del GDD 01, determinista en toda la batería).
  Con esto los 28 primeros fallos desaparecen. — 2026-12-12
- [x] **T2.** Reescritura de las 3 aserciones ancladas al 3×3:
  `dibujar_tablero_rellena_el_mapa_logico` pasa a exigir 61 claves (disco radio 4) + puente 3×3
  ((0,1) Montana, 8 Llanura) + las 5 zonas seguras del WIP nunca Agua;
  `cambio_de_posicion_reconstruye_anillos_alrededor` pasa de 4 a 6 anillos tras mover a (1,1)
  (en el disco todas las vecinas existen; sin limpieza quedarían 10);
  `vecinos_fuera_del_mapa_se_filtran` muda la unidad a (4,0), cuyo vecindario tiene 3 casillas
  dentro del disco y 3 fuera. — 2026-12-12
- [x] **T3.** Verificación: `cargo test` **250/250** y `cargo check --features
  bevy/dynamic_linking` verde (7 avisos preexistentes). — 2026-12-12
- [x] **T4.** Batería `doc/tests/bateria-tests-render-system.md`: párrafo introductorio del bloque
  1 (malla visual 3×3 vs mapa lógico procedural) + filas y captions de los 3 tests reescritos;
  3 SVGs regenerados (`render-dibujar_tablero_rellena_el_mapa_logico.svg`,
  `render-indicadores-reconstruccion.svg`, `render-indicadores-vecinos-fuera.svg`);
  `verificar-1a1.py` 1:1 EN VERDE, `medir-svg.py` 3/3 OK (tras corregir solape de la caja de
  aserciones y el ancho del panel derecho), XML + `viewBox` 3/3 y revisión visual en navegador. — 2026-12-12
- [x] **T5.** Sync del mapa de arquitectura (la firma del sistema cambió): fila de sistemas
  `dibujar_tablero_inicial` (`render_system.rs:66`, nuevo `Res<DatosCampana>`, relleno 84/119),
  fila `TableroTactico` (escritor procedural + puente), cadena de arranque del pie (malla 9 +
  relleno 61) y `recursos-y-mensajes.svg` (`render:104` → `render:84`). — 2026-12-12
- [x] **T6.** Firmado el plan; **sin commit** salvo petición del humano. — 2026-12-12

## Observaciones del WIP (no tocadas, apuntadas)

- Las **zonas seguras** del WIP son 5 coordenadas; el GDD 01 y la batería de `map_generator` usan
  9 (despliegue completo aliado + enemigo). Conviene alinearlos cuando se cableé el despliegue
  real (tarea V+ del paso 022).
- El WIP deja **dos mapas conviviendo**: 61 casillas lógicas y 9 mallas visuales. Es una decisión
  de transición documentada aquí y en la batería; cuando las losetas Kenney (048) pinten el mapa
  completo, los tests de malla del bloque 1 se reescribirán otra vez.

## Notas

- Sin derives ni registros nuevos: los greps del pie del mapa de arquitectura siguen validos
  (47 derives, 17 registros de producción en `main.rs`).
- Sin commit salvo petición del humano (siguen pendientes: esta tanda + el push de
  `db0b0b1`/`885704f`/`c3f32d5`).