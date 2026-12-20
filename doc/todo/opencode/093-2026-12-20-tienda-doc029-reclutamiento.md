# Plan 093 - doc 029: tienda de campaña (`shop_system.rs`), integrarla con la campaña, testearla y documentarla

> Fecha: 2026-12-20 · Estado: **completo** (push `09ea63d..e81e82a` hecho y firmado) · Origen: petición del humano («puedes crear los test
> y documentarlos para el fichero shop_system.rs») sobre la WIP sin commitear en
> `src/shop_system.rs` + `src/main.rs` + `src/battle_end_system.rs`.

## Contexto verificado (2026-12-20)

- La WIP crea `procesar_tienda_victoria` (`shop_system.rs:10`) y `main.rs:12` declara el módulo,
  pero el sistema **no está registrado** en el App.
- **No compila**: `shop_system.rs:130` cierra la línea de curación de la reserva con `:` en vez de
  `;`.
- Convivios del repo: `println!` en la línea 75 (la casa usa `tracing::info!` con emoji) y
  `nuevo_id` sin usar (líneas 38 y 83).
- La WIP ya está adaptada a la API viva (`VeteranoGuardado`, `reserva_veteranos`, `velocidad`,
  `RasgoCombate::InfanteriaLigera`/`Distancia`) en vez de la del doc 029 (`UnidadGuardada`,
  `iniciativa`, `ejercito_reserva`, `Rasgo::Infanteria`) — se conserva la adaptación.
- **Choques con el plan 092** (la tienda «no funcionaría» end-to-end sin arreglos):
  1. El cartel de victoria no muestra el menú [1]/[2]/[3] (doc 029 §2.1).
  2. `limpiar_y_preparar_siguiente_mapa` **sustituye** `reserva_veteranos` por los supervivientes
     (borra a los reclutas comprados); el doc 029 §2.2 exige anteponer supervivientes **delante**
     de los reclutas.
  3. `sistema_guardar_campana` **sustituye** la reserva por el snapshot de supervivientes del
     tablero; como la tienda emite `EventoGuardarCampana` en cada compra, el recluta desaparecería
     del `.ron` y de memoria en el mismo fotograma.
  4. `desplegar_reserva_en_tablero` no consume la reserva al desplegar y solo tiene **3 zonas**
     frente al tope de **5** (`MAX_UNIDADES_EJERCITO`): sin consumo, un recluta desplegado
     quedaría duplicado (tablero + reserva) y volvería a la reserva en la siguiente victoria; sin
     zonas, el 4.º/5.º veterano no encontraría tablero.
- **Decisiones (confirmadas por el humano con la herramienta de preguntas)**:
  1. Alcance: **integración completa del doc 029** (arreglo del WIP + cableado + cartel con menú +
     fusiones + consumo + tests + docs).
  2. Semántica de guardado: campo `#[serde(default)] pub recluta: bool` en `VeteranoGuardado`
     (discriminador limpio, compatible con `.ron` viejos); guardado y reset **fusionan**
     supervivientes ++ `reserva.filter(recluta)`; el despliegue **consume** la reserva (invariante:
     en batalla la reserva solo guarda no-desplegados).
  3. **F9 bloqueado en `Victoria`** (en `detectar_input_guardado`): cargar a media tienda pisaría
     la reserva/oro recién reforzados y sacaría el estado sin la cadena `OnExit(Victoria)`. F5
     sigue vivo en todas partes.
- **Desviación acotada del doc 029 §3**: el doc pide «dos coordenadas extra en
  `zonas_despliegue_seguras` de `dibujar_tablero_inicial`» — pero esa lista (5 coordenadas) no es
  donde desplegan las tropas (el despliegue usa `(0,1)`/`(0,2)`/`(-1,2)` de `save_system`), así que
  añadirla no garantiza espacio para 5 aliados. El arreglo real es ampliar las **zonas de
  despliegue** de `desplegar_reserva_en_tablero` a **5** (`(0,1)`, `(0,2)`, `(-1,2)`, `(1,1)`,
  `(-2,2)`). La lista de zonas seguras del generador se queda en 5 (alineación con las 9 del GDD
  01 = TODO prioridad alta n.º 2 / decisión D5 del plan 078, sigue apuntada).
- **Desviación acotada del conteo de la tienda (doc 029 §1)**: el doc/WIP cuentan
  `aliados_actuales + reserva.len()`, pero con la fusión del guardado (decisión 2) la reserva en
  `Victoria` contiene el **snapshot de supervivientes** (las mismas tropas del tablero) + los
  reclutas: contar la reserva entera las contaría **doble** y el tope de 5 saltaría antes de tiempo.
  El conteo pasa a `aliados_actuales + reserva.filter(recluta).count()` (supervivientes del tablero
  + reclutas=puros), que además es correcto con varias compras en el mismo fotograma.
- Tests que tocan reescribir por la semántica de consumo/fusión (detectados con `cargo test`):
  bloque 4 de save (`sin_archivo_despliega_la_escuadra_base`, `con_archivo_carga_y_despliega_la_reserva`,
  `reserva_mas_larga_que_las_zonas_despliega_solo_tres` → `..._solo_cinco` con 6 veteranos,
  `desplegar_reserva_en_tablero_prioriza_la_memoria_sobre_el_disco`) y la cadena de battle-end
  (`la_cadena_onexit_victoria_reemplaza_el_tablero_con_veteranos_descansados`: la reserva queda
  consumida).

## Fase 0 — Código: WIP arreglada, cableada e integrada

- [x] `save_system.rs`: `#[serde(default)] pub recluta: bool` en `VeteranoGuardado`;
      `reserva_de_supervivientes` marca `recluta: false`; `sistema_guardar_campana` **fusiona**
      supervivientes ++ reclutas de la reserva; `detectar_input_guardado` recibe
      `Res<State<EstadoPartida>>` y bloquea F9 en `Victoria`; `desplegar_reserva_en_tablero` pasa a
      **5 zonas** de despliegue y **consume** la reserva al desplegar (`drain` de los desplegados;
      el sobrante espera en reserva con traza ⚠️); escuadra base con `recluta: false`.
      — 2026-12-20
- [x] `battle_end_system.rs`: subtítulo del cartel de victoria con el menú de la tienda (doc 029
      §2.1); `limpiar_y_preparar_siguiente_mapa` fusiona los reclutas **detrás** de los
      supervivientes descansados (doc 029 §2.2). — 2026-12-20
- [x] `shop_system.rs`: arreglar el `:` → `;`, `println!` → `tracing::info!`, borrar `nuevo_id`
      sin usar; las tres opciones independientes (el ejército lleno **no** bloquea la curación,
      GDD 05); los reclutas entran con `recluta: true`; docstrings con doc 029 / plan 093. — 2026-12-20
- [x] `main.rs`: `use crate::shop_system::procesar_tienda_victoria` + registro
      `.run_if(in_state(EstadoPartida::Victoria))` en la tupla de persistencia/HUD/IA/cámara.
      — 2026-12-20
- [x] `cargo check` verde y `cargo test` con los tests viejos ya readaptados (consumo/fusión):
      **350 passed, 0 failed** (save 16 con `reserva_mas_larga…_solo_cinco` renombrado, battle-end
      19, resto intacto). — 2026-12-20

## Fase 1 — Tests nuevos

- [x] Batería nueva `shop_system::tests` (12 tests ↔ 12 SVGs con prefijo `shop-`): compras 1/2 con
      sus stats del doc 029; oro insuficiente; ejército lleno; otra tecla; raciones con tope (y sin
      bloquearse con ejército lleno / sin oro); puerta de estado `Victoria`; fusión del reset
      (supervivientes delante, reclutas detrás); conservación del recluta en el `.ron` junto a los
      supervivientes (`disco_aislado`); end-to-end victoria → compra → ENTER → recluta desplegado.
      — 2026-12-20
- [x] Batería save, bloque 1 (+1 test): `f9_en_victoria_esta_deshabilitado` (F9 carga fuera de
      `Victoria`, no carga en `Victoria`, F5 sigue guardando). — 2026-12-20
- [x] `verificar-1a1.py`: entrada nueva `bateria-tests-shop-system.md` ↔ `shop_system`.
      — 2026-12-20
- [x] `cargo test` verde: 350 + 13 = **363 passed, 0 failed** (save 17, battle-end 19, shop 12).
      — 2026-12-20

## Fase 2 — Documentación

- [x] `doc/tests/bateria-tests-shop-system.md` + 12 SVGs nuevos (hoja de estilo del repo).
      — 2026-12-20
- [x] `doc/tests/bateria-tests-save-system.md`: cabecera 17 tests, fila nueva del F9-en-Victoria +
      SVG, filas del bloque 4 actualizadas (5 zonas + consumo), test renombrado con su SVG, secciones
      «Qué NO cubre»/«Relación con el resto» retocadas. — 2026-12-20
- [x] `doc/tests/bateria-tests-battle-end-system.md`: fila de la cadena (reserva consumida al
      desplegar) y SVG si hiciera falta. — 2026-12-20
- [x] `doc/arquitectura/readme.md`: fila nueva de `procesar_tienda_victoria`, filas tocadas
      (`detectar_input_guardado`, `sistema_guardar_campana`, `desplegar_reserva_en_tablero`,
      `limpiar_y_preparar_siguiente_mapa`, `mostrar_cartel_resultado`, `VeteranoGuardado`,
      `EventoGuardarCampana`, `TesoreriaJugador`, `DatosCampana`), cabecera/intro (36 sistemas),
      anclajes `archivo:línea` refrescados y cadenas de §6; figuras afectadas
      (`mapa-general.svg`, `recursos-y-mensajes.svg`). — 2026-12-20
- [x] TDD `doc/tdd/01-panorama-general.md`: 15 módulos (fila de `shop_system`), registros de
      `main.rs` (tupla de 8 + puerta `Victoria`), anclajes de save/battle-end/main. — 2026-12-20
- [x] GDD 05 (`doc/gdd/05-economia.md`): sección tienda 📝 → ✅ con las notas de implementación
      (velocidad en vez de iniciativa, `RasgoCombate`, `reserva_veteranos`, flag `recluta`,
      fusiones, consumo, F9 bloqueado en Victoria) y la desviación de las zonas seguras;
      `doc/gdd/readme.md`: matriz 029 → ✅, resumen 27/48 y fecha de revisión. — 2026-12-20
- [x] `TODO.md`: recuentos (36 sistemas, 363 tests, save 17, batería shop 12), estado del doc 029
      y pie de la última actualización. — 2026-12-20
- [x] Firmar este plan conforme se avance (`— 2026-12-20`).

## Fase 3 — Verificación y cierre

- [x] `cargo test` completo (363 passed, 0 failed); `verificar-1a1.py` en verde (363 ↔ 363).
      — 2026-12-20
- [x] Parseo XML + `viewBox` + `medir-svg.py` de los 14 SVG nuevos + 2 battle-end retocados + 2 TDD +
      3 arquitectura; revisión **visual** en navegador de las 21 hojas (sin recortes, solapes ni
      tofu). — 2026-12-20
      en navegador de los SVG nuevos y de las figuras de arquitectura tocadas.
- [x] Commit corto en imperativo (código + tests + docs + plan en el mismo commit).
      — 2026-12-20
- [x] Push a `origin/main` (confirmar con el humano antes) + commit `docs: firmo el push`.
      — 2026-12-20 (push `09ea63d..e81e82a` confirmado por el humano)