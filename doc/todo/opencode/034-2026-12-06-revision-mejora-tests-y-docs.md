# Plan 034 — Revisión y mejora de los tests + actualización de la documentación de test

> Plan de sesión 2026-12-06. Se firma cada casilla al completarla (solo si quedó verificada)
> con `— AAAA-MM-DD`.

## Contexto y hallazgos previos (2026-12-06)

- **⚠️ Bloqueante**: `src/game_systems.rs` falta del working tree (borrado en git, `D` en
  `git status`). Hay una copia sin seguimiento en `doc/todo/opencode/game_systems.rs` (parece
  movida por error). `main.rs` declara `mod game_systems;` → el crate **no compila** y
  `verificar-1a1.py` crashea al llegar a ese módulo.
- **SVG con extensión corrupta**: `doc/tests/bateria-tests/combate-aliado_adyacente_con_rasgo_distinto_anula_defensa.s.`
  (debería terminar en `.svg`).
- **Posibles descuadres 1:1** (lo confirmará el verificador tras el paso 0): los tests de combate
  `aliado_a_distancia_2_no_flanquea` y `bono_de_altura_suma_15_por_ciento` no parecen tener figura
  1:1 en la lista de SVG; `verificar-1a1.py` crashea ahora mismo antes de llegar a combat_system.
- Inventario real de tests (greps de `#[test]`): **hex_grid 31, game_systems 10, combat_system 20,
  render_system 18 = 79** (cuadra con el «79 totales» que citan las baterías).
- Mapa de arquitectura ECS: los greps del pie de `doc/arquitectura/readme.md` esperan 22 `derive`
  y 7 registros en `main.rs`; el descuadre actual (10 derive) se debe únicamente al fichero movido.
  El usuario aceptó incluir un paso de verificación (bloque F).
- El usuario aceptó un **bloque opcional final de huecos de cobertura** (bloque G).

## Criterios de revisión (se aplican a CADA test de los bloques A–D)

Por cada test, revisar y anotar en la propia casilla (mejor o sin cambios):

1. **Contrato**: ¿verifica la regla del GDD que le toca, con los números canónicos del GDD
   (no inventados en el test)? ¿Está enlazado desde su batería?
2. **Aserciones por estado**: comprueba componentes/recursos/mensajes, nunca logs.
3. **Aislamiento**: `App` nueva por test, `MinimalPlugins`, nunca `DefaultPlugins`.
4. **Determinismo**: sin tiempo real, sin aleatoriedad, sin ventana/cámara reales (los de render
   usan los dobles headless existentes: `con_ventana`, `con_camara`, `pulsar_izquierda`).
5. **Gatillo real**: el mensaje nace de un emisor/sistema dentro del frame (patrón
   `gatillo_ataque` / `OrdenPendiente`), no inyectado saltándose el contrato.
6. **Nombre y estilo**: describe el contrato, en español, coherente con las convenciones del repo.
7. **Figura 1:1**: existe su SVG en la columna «Figura» de la batería (ver `verificar-1a1.py`).
8. **Mejora si procede**: rama sin cubrir, números poco legibles, andamiaje duplicado entre tests,
   aserción débil (p. ej. comprobar solo «no panic»). Si se toca el test: `cargo test <módulo>`
   verde y figura actualizada si el diagrama cambia (SVG separado, reglas de «Documentación visual»).
9. **Cobertura cruzada**: si al revisar emerge un hueco, apuntarlo en el bloque G, no arreglarlo
   de pasada.

---

## Paso 0 — Restaurar el árbol de trabajo y baseline verde

- [x] **0.1** Restaurar `src/game_systems.rs` desde la versión versionada: `git restore src/game_systems.rs`
      (la fuente de verdad es git, NO la copia de `doc/todo/opencode/game_systems.rs`). — 2026-12-06
- [x] **0.2** Comparar la copia huérfana `doc/todo/opencode/game_systems.rs` con la restaurada
      (`git diff --no-index`); si es idéntica, borrar la copia; si difiere, **consultar al humano**
      antes de descartar nada. — Idéntica (`git diff --no-index` sin salida, exit 0) → copia borrada. — 2026-12-06
- [x] **0.3** ~~Renombrar el SVG corrupto~~ — **falsa alarma**: el fichero ya se llamaba
      `…anula_defensa.svg` correctamente; el `.s.` venía del truncado de la salida de
      PowerShell. No hay nada que renombrar ni ruta que corregir. — 2026-12-06
- [x] **0.4** `cargo test` completo en verde (79 tests) y `python doc/tests/verificar-1a1.py` con
      salida 0 (o anotar cada descuadre que reporte como paso del bloque D). —
      **79 passed / 0 failed**; verificador: hex_grid 31/31, game_systems 10/10,
      combat_system 20/20, render_system 18/18, 84 figuras ↔ 79 citas (5 exentas) →
      **1:1 EN VERDE, exit 0**. Las sospechas de C9/C13 eran falsas (sí tienen figura). — 2026-12-06
- [x] **0.5** Anotar el baseline (recuento de tests por módulo y descuadres del verificador) al
      principio de este plan. — Baseline: 79/79 verde, 1:1 verde, sin descuadres. — 2026-12-06

## Bloque A — Revisión de `hex_grid::tests` (31)

Tests de matemática pura (sin `App`): criterios 3–5 no aplican; aserciones por valores/estado,
deterministas, figuras 1:1 en verde. Revisión con los 9 criterios — resultado: **29 sin cambios,
3 mejorados** (A2, A7, A15). `cargo test hex_grid` 31/31 verde tras los cambios — 2026-12-06.

- [x] **A1** `constructor_calcula_s_y_preserva_q_r` — sin cambios — 2026-12-06
- [x] **A2** `invariante_se_mantiene_en_rejilla` — **mejorado (comentario)**: quitaba la afirmación
      falsa «cubre todos los casos posibles»; ahora describe el barrido real (121 combinaciones) — 2026-12-06
- [x] **A3** `distancia_a_mismo_punto_es_cero` — sin cambios — 2026-12-06
- [x] **A4** `distancia_a_es_simetrica` — sin cambios — 2026-12-06
- [x] **A5** `distancia_a_valores_conocidos` — sin cambios — 2026-12-06
- [x] **A6** `distancia_a_los_seis_vecinos_es_uno` — sin cambios — 2026-12-06
- [x] **A7** `distancia_a_cumple_la_desigualdad_triangular` — **mejorado**: de 2 tríos fijos a
      barrido exhaustivo de los 6859 tríos del disco de radio 2 (reusa el helper `disco_cubico`);
      batería y pie de figura actualizados — 2026-12-06
- [x] **A8** `obtener_vecino_devuelve_seis_casillas_distintas` — sin cambios — 2026-12-06
- [x] **A9** `obtener_todos_los_vecinos_son_los_seis_adyacentes` — sin cambios — 2026-12-06
- [x] **A10** `obtener_todos_los_vecinos_excluye_el_origen` — sin cambios — 2026-12-06
- [x] **A11** `obtener_vecino_ida_y_vuelta` — sin cambios — 2026-12-06
- [x] **A12** `obtener_vecino_seis_pasos_seguidos` — sin cambios — 2026-12-06
- [x] **A13** `obtener_vecino_envuelve_la_direccion` — sin cambios — 2026-12-06
- [x] **A14** `suma_elemento_neutro` — sin cambios — 2026-12-06
- [x] **A15** `vecinos_direccionales_suman_cero` — **mejorado**: el nombre prometía «suman cero» y
      el test no sumaba nada; ahora acumula los 6 vectores y afirma que suman `(0,0,0)`; fila de
      batería y pie de figura actualizados — 2026-12-06
- [x] **A16** `suma_de_vector_direccion_mantiene_invariante` — sin cambios — 2026-12-06
- [x] **A17** `coordenadas_iguales_funcionan_como_clave_de_hashmap` — sin cambios — 2026-12-06
- [x] **A18** `a_pixel_origen_es_cero` — sin cambios — 2026-12-06
- [x] **A19** `a_pixel_valores_conocidos_en_ejes` — sin cambios — 2026-12-06
- [x] **A20** `a_pixel_es_proporcional_al_radio` — sin cambios — 2026-12-06
- [x] **A21** `a_pixel_seis_vecinos_a_la_distancia_correcta` — sin cambios — 2026-12-06
- [x] **A22** `a_pixel_es_lineal_con_la_suma` — sin cambios — 2026-12-06
- [x] **A23** `a_pixel_signo_y_invertido` — sin cambios — 2026-12-06
- [x] **A24** `desde_pixel_valores_del_paso_006` — sin cambios — 2026-12-06
- [x] **A25** `desde_pixel_ida_y_vuelta_en_disco_radio_3` — sin cambios — 2026-12-06
- [x] **A26** `desde_pixel_devuelve_siempre_coordenada_valida` — sin cambios — 2026-12-06
- [x] **A27** `desde_pixel_devuelve_la_casilla_mas_cercana` — sin cambios — 2026-12-06
- [x] **A28** `redondeo_cubico_corrige_el_eje_de_mayor_error` — sin cambios — 2026-12-06
- [x] **A29** `redondeo_cubico_preserva_el_invariante_con_empates` — sin cambios — 2026-12-06
- [x] **A30** `desde_pixel_respeta_el_signo_de_y` — sin cambios — 2026-12-06
- [x] **A31** `desde_pixel_es_determinista_en_un_vertice` — sin cambios — 2026-12-06

## Bloque B — Revisión de `game_systems::tests` (10)

Los 10 cumplen los 9 criterios: `app_base()` con `MinimalPlugins` y recursos, gatillo real
(`OrdenPendiente`/`OrdenesPendientes` emitidos dentro del frame, patrón igual al `gatillo_ataque`
de combate), aserciones por estado (`PosicionHex`, `PuntosAccion`, `TesoreriaJugador`,
`ColaIniciativa`), deterministas y con figura 1:1. **Sin cambios en los 10.** Observación de
cobertura (no de test) apuntada al bloque G: `cola.orden_unidades[cola.indice_actual]` paniquea si
el índice queda obsoleto (hoy no ocurre; lo vigilará la limpieza de cola del doc 011).
`cargo test game_systems` 10/10 verde — 2026-12-06.

- [x] **B1** `linea_de_tiempo_ordena_por_velocidad_descendente` — sin cambios — 2026-12-06
- [x] **B2** `movimiento_gasta_punto_y_mueve_al_este` — sin cambios — 2026-12-06
- [x] **B3** `movimiento_sin_puntos_no_actua` — sin cambios — 2026-12-06
- [x] **B4** `movimiento_con_cola_vacia_no_panica` — sin cambios (afirma posición, no solo «no panic») — 2026-12-06
- [x] **B5** `destino_fuera_del_tablero_no_mueve_ni_gasta_pa` — sin cambios — 2026-12-06
- [x] **B6** `destino_no_adyacente_se_descarta` — sin cambios — 2026-12-06
- [x] **B7** `solo_se_mueve_la_unidad_activa_de_la_cola` — sin cambios — 2026-12-06
- [x] **B8** `dos_ordenes_en_el_mismo_frame_se_procesan_en_orden` — sin cambios — 2026-12-06
- [x] **B9** `la_orden_no_se_repite_al_siguiente_frame` — sin cambios — 2026-12-06
- [x] **B10** `economia_fin_de_ronda_cobra_y_reseta_puntos` — sin cambios — 2026-12-06

## Bloque C — Revisión de `combat_system::tests` (20)

Cumplen los 9 criterios: cadena real `gatillo_ataque → procesar_combate → gestionar_bajas →
contador_muertes` encadenada, espía `MuertesDetectadas` por estado, números redondos legibles,
figuras 1:1 en verde (C9 y C13 **sí** tienen figura: la sospecha del paso 0 era falsa).
Resultado: **15 sin cambios, 5 con comentarios aclarados** (C12–C16: el comentario mostraba el
daño mientras la aserción mira la vida; ahora ambas cifras explícitas). `cargo test combat_system`
20/20 verde — 2026-12-06. Huecos de cobertura apuntados al bloque G: (a) la rama «defensor ya
despawneado» (`query_info.get(defensor)` falla) no se testea — solo la del atacante (C18);
(b) la deduplicación `HashSet` de rasgos con varios aliados adyacentes se comenta pero no se
testea; (c) `OrdenPrueba.veces` existe pero `atacar()` siempre pone 1 (flexibilidad muerta).

- [x] **C1** `triangulo_cada_arista_da_ventaja` — sin cambios — 2026-12-06
- [x] **C2** `triangulo_al_reves_no_da_ventaja` — sin cambios — 2026-12-06
- [x] **C3** `mismo_rasgo_enfrentados_no_da_ventaja` — sin cambios — 2026-12-06
- [x] **C4** `hibrido_gana_por_cualquiera_de_sus_aristas` — sin cambios — 2026-12-06
- [x] **C5** `sin_rasgos_no_hay_ventaja` — sin cambios — 2026-12-06
- [x] **C6** `atacante_solo_no_flanquea` — sin cambios — 2026-12-06
- [x] **C7** `aliado_adyacente_con_rasgo_distinto_anula_defensa` — sin cambios — 2026-12-06
- [x] **C8** `aliado_adyacente_mismo_rasgo_no_flanquea` — sin cambios — 2026-12-06
- [x] **C9** `aliado_a_distancia_2_no_flanquea` — sin cambios; figura 1:1 confirmada (sospecha
      del paso 0 descartada por `verificar-1a1.py` en verde) — 2026-12-06
- [x] **C10** `enemigo_adyacente_no_aporta_flanqueo` — sin cambios — 2026-12-06
- [x] **C11** `aliado_hibrido_aporta_el_rasgo_nuevo` — sin cambios — 2026-12-06
- [x] **C12** `ventaja_de_rasgo_suma_25_por_ciento` — **mejorado (comentario)**: «daño
      round(25×1.25)−5 = 26 → vida 50−26 = 24» — 2026-12-06
- [x] **C13** `bono_de_altura_suma_15_por_ciento` — **mejorado (comentario)**: daño y vida
      explícitos; figura 1:1 confirmada — 2026-12-06
- [x] **C14** `atacar_hacia_arriba_no_da_bono` — **mejorado (comentario)**: daño y vida explícitos — 2026-12-06
- [x] **C15** `bonos_apilados_multiplicador_140` — **mejorado (comentario)**: daño y vida explícitos — 2026-12-06
- [x] **C16** `suelo_de_dano_minimo_uno` — **mejorado (comentario)**: daño y vida explícitos — 2026-12-06
- [x] **C17** `golpe_de_gracia_da_50_xp_y_emite_mensaje` — sin cambios — 2026-12-06
- [x] **C18** `atacante_ya_muerto_no_produce_nada` — sin cambios — 2026-12-06
- [x] **C19** `el_cursor_del_reader_no_repite_el_dano` — sin cambios — 2026-12-06
- [x] **C20** `la_victima_desaparece_del_mundo_y_el_asesino_no` — sin cambios — 2026-12-06

## Bloque D — Revisión de `render_system::tests` (18)

Cumplen los 9 criterios: dobles headless (`con_ventana`, `con_camara`, `pulsar_izquierda`) en vez
de ventana/cámara reales, aserciones sobre el mensaje capturado (`OrdenesCapturadas`) y sobre
`Transform`/materiales, `MinimalPlugins` con `Assets` inicializados a mano, figuras 1:1.
**Sin cambios en los 18.** Nota: los 8 tests de clic documentan que dependen de detalles de Bevy
(`Projection`, `RenderTargetInfo`) — si un upgrade los rompe, fallan solo ellos (comentario ya en
el propio andamiaje). `cargo test render_system` 18/18 verde (baseline) — 2026-12-06.

- [x] **D1** `dibujar_tablero_genera_nueve_casillas` — sin cambios — 2026-12-06
- [x] **D2** `casillas_tienen_malla_material_y_transform` — sin cambios — 2026-12-06
- [x] **D3** `casillas_en_posiciones_pixel_esperadas` — sin cambios — 2026-12-06
- [x] **D4** `solo_la_colina_es_marron` — sin cambios — 2026-12-06
- [x] **D5** `las_nueve_casillas_comparten_malla` — sin cambios — 2026-12-06
- [x] **D6** `dibujar_tablero_rellena_el_mapa_logico` — sin cambios — 2026-12-06
- [x] **D7** `unidad_colocada_en_su_hex_con_z_10` — sin cambios — 2026-12-06
- [x] **D8** `cambio_de_posicion_mueve_el_sprite` — sin cambios — 2026-12-06
- [x] **D9** `sin_cambio_no_vuelve_a_mover` — sin cambios — 2026-12-06
- [x] **D10** `ignoradas_entidades_sin_unidad` — sin cambios — 2026-12-06
- [x] **D11** `clic_sin_pulsacion_no_emite_orden` — sin cambios — 2026-12-06
- [x] **D12** `clic_sin_ventana_no_emite_orden` — sin cambios — 2026-12-06
- [x] **D13** `clic_sin_camara_no_emite_orden` — sin cambios — 2026-12-06
- [x] **D14** `cursor_fuera_de_la_ventana_no_emite_orden` — sin cambios — 2026-12-06
- [x] **D15** `clic_en_el_centro_de_un_hex_emite_su_orden` — sin cambios — 2026-12-06
- [x] **D16** `clic_desplazado_emite_la_casilla_mas_cercana` — sin cambios — 2026-12-06
- [x] **D17** `camara_desplazada_cambia_la_orden_emitida` — sin cambios — 2026-12-06
- [x] **D18** `dos_camaras_no_emite_orden` — sin cambios — 2026-12-06

## Bloque E — Actualización de los documentos de test

- [x] **E1** Baterías actualizadas: `bateria-tests-hex-grid.md` → fila de A7 (barrido exhaustivo
      6859 tríos), fila de A15 (los 6 vectores suman `(0,0,0)`) y sus dos pies de figura;
      `bateria-tests-combat-system.md` → 3 viñetas nuevas en «Qué NO cubre todavía» (rama
      defensor despawneado, dedupe `HashSet`, `OrdenPrueba.veces`). Las baterías de `game_systems`
      y `render` no necesitaban cambios (tests intactos; las filas de combate ya mostraban
      «daño → vida», coherentes con los comentarios aclarados). — 2026-12-06
- [x] **E2** Sin SVG nuevos ni modificados: la figura de A7 (`desigualdad-triangular.svg`) sigue
      siendo válida como ejemplo visual (pie reescrito), la de A15 sigue dibujando los 6 vectores
      con su invariante (pie ampliado con la suma), y la figura de 4 paneles de combate
      (`combate-cuatro-golpes.svg`) es correcta tal cual. — 2026-12-06
- [x] **E3** No hay SVG nuevos/modificados que verificar visualmente (los existentes se
      verificaron en planes anteriores y este plan no los toca). — 2026-12-06
- [x] **E4** `python doc/tests/verificar-1a1.py` → **1:1 EN VERDE, exit 0** (31/10/20/18 tests ↔
      filas ↔ 84 figuras, 79 citas, 5 exentas). — 2026-12-06
- [x] **E5** Los md tocados no ganan enlaces ni rutas de figura nuevas; las citadas existen
      (lo confirma el verificador). — 2026-12-06
- [x] **E6** Ningún test cambió de nombre ni se añadió/quitó → los pasos históricos no se tocan
      y el mapa ECS no se ve afectado (ver bloque F). — 2026-12-06

## Bloque F — Verificación del mapa de arquitectura ECS (aceptado por el humano)

- [x] **F1** Greps del pie de `doc/arquitectura/readme.md` tras restaurar `game_systems.rs`:
      `derive(Component|Resource|Message)` → **22** líneas (17 propias + 5 andamiajes de test,
      tal como esperan las tablas del doc) y registros de `main.rs` → **7**. — 2026-12-06
- [x] **F2** Las tablas del doc coinciden con los greps: **mapa al día — 2026-12-06**. La mejora
      de tests de esta sesión solo tocó cuerpos y comentarios de `#[test]` (ni derive, ni firmas,
      ni registros), así que no hay filas que sincronizar.
- [x] **F3** No aplicable: la sesión no añadió recursos/estructuras de andamiaje nuevas. — 2026-12-06

## Bloque G — (OPCIONAL) Huecos de cobertura nuevos

**Diferido íntegro a otra sesión/plan — decisión del humano, 2026-12-06.** Los huecos quedan
apuntados aquí y en las baterías («Qué NO cubre todavía» de combate) y en las deudas 2, 3 y 7 de
`doc/arquitectura/readme.md`; no cambian el roadmap (`TODO.md` sin tocar).

- [x] **G1** Orden de sistemas en el schedule real (`calcular_linea_de_tiempo` antes que
      `sistema_movimiento_tactico`; picking tras `TransformSystems::Propagate`) — **diferido**
      (deuda 2 del mapa ECS; requiere fijar `.chain()`/`before/after` en `main.rs`) — 2026-12-06
- [x] **G2** Registro de `dibujar_tablero_inicial` (Startup) y `sistema_economia_ronda` —
      **diferido** (deuda 3; sugiere extraer la construcción de la `App` a `construir_app`
      testeable) — 2026-12-06
- [x] **G3** Avance de turno (`indice_actual`) — **diferido**: el código llega con el 009+, no
      hay nada que testear todavía — 2026-12-06
- [x] **G4** Ocupación de casillas — **diferido**: lo define el 008+; hoy dos unidades pueden
      pisar la misma casilla (ya apuntado en la batería de `game_systems`) — 2026-12-06
- [x] **G5** `EstadoGuardia` — **diferido**: componente muerto (deuda 7); decidir consumo o
      borrado cuando llegue la guardia — 2026-12-06

## Bloque H — Cierre y limpieza

- [x] **H1** `src/main.todo` y `src/hex_grid.todo` **borrados** (`git rm`): contenido desfasado
      (marcaban como pendientes cosas ya implementadas); lo vivo está en `TODO.md` y
      `doc/todo/opencode/`. Decisión del humano — 2026-12-06
- [x] **H2** `cargo test` final **79/79 verde** + `verificar-1a1.py` **exit 0** + smoke
      `cargo run --features bevy/dynamic_linking`: la app arrancó y siguió viva 5 s
      (proceso hex_tactics PID 27504, cerrado a propósito) — 2026-12-06
- [x] **H3** Sin cambios en `TODO.md`: el bloque G queda diferido (no se implementó nada del
      roadmap) y los huecos ya viven en las baterías y en las deudas del mapa ECS — 2026-12-06
- [x] **H4** Commit único con mensaje corto en imperativo (decisión del humano): código +
      baterías + plan 034 + borrado de los `.todo` viajan juntos; sin push — 2026-12-06
- [x] **H5** Plan firmado y cerrado: `doc/todo/opencode/034-2026-12-06-revision-mejora-tests-y-docs.md`
      — 2026-12-06