# Plan 067 — Subida de nivel: tests de combate, adaptación de `main` y sync del mapa

> Fecha: 2026-12-11 · Estado: ✅ cerrado · Puerta de entrada: cambios sin commitear del humano
> sobre `src/combat_system.rs` y `src/main.rs` (método `Experiencia::xp_para_siguiente_nivel`,
> mensaje `EventoSubidaNivel` y sistema `procesar_subida_nivel`, registrados en `Update` y
> `add_message`), pedidos como «revisa combat_system.rs, añade los test y adapta los que hay
> respecto a los métodos nuevos o que han cambiado, y haz lo mismo con los cambios de main.rs».
> Decisiones del humano en la sesión: **encadenar `procesar_subida_nivel` tras `procesar_combate`**
> (garantiza el «mismo fotograma del golpe mortal» del GDD 04) y **corregir los typos** de los
> comentarios nuevos en el mismo commit.

## Contexto

Tras el commit `afedfde` (plan 066) el humano añadió, sin commitear:

- `Experiencia::xp_para_siguiente_nivel()` → `100 × (nivel + 1)` (calca el GDD 04).
- Mensaje `EventoSubidaNivel { entidad, nuevo_nivel }`.
- Sistema `procesar_subida_nivel`: query `(Entity, &mut Experiencia, &mut Estadisticas,
  &mut PerfilCombate, &EconomiaUnidad)` con `With<Unidad> + Changed<Experiencia>`; bucle `while`
  multi-nivel; bonos permanentes héroes `(15, 4, 2)` / regulares `(10, 3, 1)`; curación
  `vida_actual + bono_vida + 10` con tope en `vida_maxima`; traza `🎉` y un evento por nivel.
- `main.rs`: `add_message::<EventoSubidaNivel>()` y `procesar_subida_nivel` en la tupla de
  `Update` (entre `procesar_combate` y `limpiar_cola_iniciativa`).

El diseño completo ya vive en el [GDD 04 — Progresión](../../gdd/04-progresion.md) (umbral,
bonos, curación táctica, reactivo por `Changed<Experiencia>` en el mismo fotograma del golpe
mortal, `EventoSubidaNivel` para los textos flotantes del 025): no hay números que inventar.

Estado verificado: **ningún test existente se rompe** (el cambio no altera comportamiento previo y
en la escena las XP quedan por debajo de 100 — el héroe termina con 60 —, así que la subida nunca
dispara en los end-to-end actuales). Huecos detectados: orden no garantizado en la tupla suelta
(deuda 2), `EventoSubidaNivel` nace sin lector (UI 025) y typos en los comentarios nuevos.

## Fase 1 — Producción (cambios acordados)

- [x] `main.rs`: `procesar_subida_nivel` sale de la tupla de `Update` y se registra aparte con
      `.after(procesar_combate)` (mismo fotograma garantizado; el resto de la tupla sigue suelta,
      deuda 2 intacta). — 2026-12-11
- [x] `combat_system.rs`: typos corregidos («lacanza» → «alcanzar», «permantes segund» →
      «permanentes según», «regulaes» → «regulares», tildes «mas» → «más» en las líneas nuevas) y
      espaciado de secciones/doc comments; **sin cambios de lógica**. — 2026-12-11
- [x] `cargo test` en verde con la baseline (185 tests): el cambio de registro no toca tests. — 2026-12-11

## Fase 2 — Tests nuevos de `procesar_subida_nivel` (bloque 7 de `combat_system`)

- [x] Andamiaje: `app_nivel()` (MinimalPlugins + `add_message::<EventoSubidaNivel>()` + sistema
      + espía) y espía `SubidasDetectadas`; helper para fijar `Experiencia`/`EconomiaUnidad`
      (xp, nivel y `es_heroe`) sobre la unidad spawnada. — 2026-12-11
- [x] `el_umbral_de_xp_suba_cien_por_nivel`: método puro, nivel 0/1/2/3 → 100/200/300/400. — 2026-12-11
- [x] `un_regular_subde_nivel_con_sus_bonus`: xp 100, nivel 0 → nivel 1, xp 0, `vida_maxima` +10,
      curación +20 con tope, `dano_base` +3, `defensa_base` +1 y un `EventoSubidaNivel{1}`. — 2026-12-11
- [x] `un_heroe_subde_nivel_con_bonus_mayores`: bonos `(15, 4, 2)`. — 2026-12-11
- [x] `trescientos_xp_suben_dos_niveles_de_un_golpe`: bucle `while` → nivel 2, xp 0, bonos
      acumulados y dos eventos (`nuevo_nivel` 1 y 2). — 2026-12-11
- [x] `la_adrenalina_no_supera_la_vida_maxima`: unidad a PV llenos → `vida_actual` queda en el
      tope tras la curación. — 2026-12-11
- [x] `sin_cambio_o_sin_unidad_no_hay_subida`: puerta `Changed<Experiencia>` (dos updates sin
      cambio → nada; re-insert de xp 120 → sube) y `With<Unidad>` (entidad sin `Unidad` ignorada). — 2026-12-11
- [x] `cargo test` en verde (191 = 185 + 6). — 2026-12-11

## Fase 3 — Adaptación de `main::tests` y test de integración

- [x] `app_escena_con_combate()` espeja producción: `add_message::<EventoSubidaNivel>()`,
      `init_resource` del espía `NivelesDetectados` y `procesar_subida_nivel` tras
      `procesar_combate` en la cadena de `Update`. — 2026-12-11
- [x] `el_last_hit_subde_nivel_en_el_mismo_frame`: héroe con xp 90 pre-fijada → golpe 1 (+10 =
      100) sube a nivel 1 **en el mismo fotograma**; golpe 2 mata (+50 → xp 50). Asertos: enemigo
      fuera de la cola y despawn, héroe nivel 1 / xp 50 / bonos aplicados y un evento de subida. — 2026-12-11
- [x] `cargo test` en verde (192 = 191 + 1). — 2026-12-11

## Fase 4 — Baterías documentadas y SVGs (regla 1:1)

- [x] 7 SVGs nuevos en `doc/tests/bateria-tests/` (6 `combate-*.svg` + 1 `main-*.svg`), hoja de
      estilo común, cada uno parseable como XML con `viewBox`. — 2026-12-11
- [x] `doc/tests/bateria-tests-combat-system.md`: cabecera (41 tests de 192), andamiaje
      (`app_nivel`, `SubidasDetectadas`), tabla del bloque 7 y «Qué NO cubre» actualizado (el
      evento sigue sin lector: UI 025; los rasgos por nivel 018 siguen sin implementar). — 2026-12-11
- [x] `doc/tests/bateria-tests-main.md`: fila de andamiaje de `app_escena_con_combate` y fila del
      test nuevo con su figura; recuento a 192. — 2026-12-11
- [x] `python doc/tests/verificar-1a1.py` en verde y revisión visual de los SVGs en navegador
      (capturas `.playwright-mcp/fase4-*.png`; corregido el borde derecho del recuadro de Startup
      en `main-el_last_hit_subde_nivel_en_el_mismo_frame.svg`). — 2026-12-11

## Fase 5 — Mapa de arquitectura, GDD, TODO y cierre

- [x] `doc/arquitectura/readme.md`: fila de `procesar_subida_nivel` (línea real, `Update` con
      `.after(procesar_combate)`), fila de `EventoSubidaNivel` (emisor sí, lector no aún),
      recuentos a 19 sistemas / 8 mensajes, **deuda nueva** «`EventoSubidaNivel` sin lector
      (UI 025)», deuda 2 a 15 sistemas, fotografía y greps del pie (3 `add_systems`). — 2026-12-11
- [x] Figuras: `mapa-general.svg`, `recursos-y-mensajes.svg` (8 mensajes + recuentos) y revisión
      de `flujo-combate.svg` (eslabón de subida tras el golpe mortal); verificación visual. — 2026-12-11
      (capturas `.playwright-mcp/fase5-arq-*.png`; en `flujo-combate` la píldora
      `EventoSubidaNivel` se recolocó al hueco derecho `(960, 350)` tras detectar solape en la
      revisión visual).
- [x] `doc/gdd/04-progresion.md`: pasar a ✅ las mecánicas ya implementadas (umbral, bonos,
      curación táctica, `Changed` + evento en el mismo fotograma); los rasgos por nivel (018)
      siguen 📝. — 2026-12-11
- [x] `TODO.md`: nota de la subida de nivel (doc 017) con fecha y referencia al plan 067;
      desbloqueo de rasgos (018) queda como tarea propia; recuentos de combate (41 tests) y de
      registros de `main.rs` (19 sistemas) actualizados. — 2026-12-11
- [x] Firma de este archivo con fecha y commit (código + docs + mapa en el mismo commit). — 2026-12-11