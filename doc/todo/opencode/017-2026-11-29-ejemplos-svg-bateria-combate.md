# 017 — Ejemplos SVG por bloque en la batería de tests del combate

Sesión del 2026-11-29 (renumerado de 016 a 017: el 016 lo ocupó el plan de cierre del paso 004). Objetivo: que los **20 tests** de `combat_system::tests` tengan ejemplo visual en `doc/tests/bateria-tests-combat-system.md`. El documento (reescrito a mano por el usuario) ya incrusta 2 SVGs suyos (`combate-andamiaje.svg`, `combate-escenario-dorado.svg`); los 4 SVGs del plan 013 quedaron **huérfanos** (existen en `bateria-tests/` pero la reescritura ya no los referencia). Quedan 6 tests sin figura. **Solo documentación**: no se toca `src/` ni los tests.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

**Respeto al trabajo ajeno**: no se modifica el texto existente del documento (solo se insertan líneas `![...]()` y como mucho una frase de presentación por figura), ni los 2 SVGs del usuario, ni `doc/tests/medir-svg.py`.

**Estado: EJECUTADO — 2026-11-29. 10 figuras cubren los 20 tests (2 del usuario + 4 reinsertadas + 3 nuevas + andamiaje ya incrustado). Verificación: `medir-svg.py` 9/9 OK (incluidos los 4 SVG propios, tras corregir sus desbordes), 3 nuevos XML con `viewBox`, 19 enlaces 0 rotos, revisión visual en navegador con zoom.**

## Fase 1 — Reinsertar los 4 SVGs huérfanos donde pintan

- [x] `combate-triangulo-seis-pares.svg` tras la tabla del Bloque 1 (los 6 pares del `match`: aristas, inversas y espejos — cubre `triangulo_cada_arista…`, `triangulo_al_reves…` y `mismo_rasgo…`). — 2026-11-29
- [x] `combate-anillo-mundo.svg` tras la tabla del Bloque 2 (tablero compartido + 6 variantes de aliado con su veredicto — cubre los 6 tests de flanqueo). — 2026-11-29 (revisión visual: etiquetas de los hex recortadas a «Inf»/«Dist», caption central acortado, 3 tests del pie en 3 líneas y lienzo a 342 — el SVG era propio del plan 013, se corrigió sin tocar los del usuario)
- [x] `combate-cuatro-golpes.svg` tras la tabla del Bloque 3 (paneles a·rasgo, b·altura, c·apilados, d·flanqueo con la cuenta de cada test). — 2026-11-29
- [x] `combate-muerte-xp-despawn.svg` en la sección «La muerte: dos sistemas, un frame» (cubre `golpe_de_gracia…` y el Bloque 4). — 2026-11-29 (revisión visual: dos textos desbordaban el lienzo — acortados «xp_actual += 50» y «despawn(victima)»)

## Fase 2 — 3 SVG nuevos en `doc/tests/bateria-tests/` (los 6 tests sin figura)

Hoja de estilo de `conceptos/` (hex pointy-top r15, fondo `#0f172a`, acentos canónicos). Cifras exactas tomadas de `combat_system::tests` (se leen del código antes de dibujar).

- [x] `combate-hibridos-y-vacios.svg` — tests `hibrido_gana_por_cualquiera_de_sus_aristas` y `sin_rasgos_no_hay_ventaja`: los `Vec` reales del test → `true`/`false` (vista aserción; la teoría del multi-rasgo se enlaza a `conceptos/sistema_combate/triangulo-de-rasgos.md`, no se redibuja). — 2026-11-29 (revisión visual limpia)
- [x] `combate-suelo-y-cuesta.svg` — tests `atacar_hacia_arriba_no_da_bono` y `suelo_de_dano_minimo_uno`: los dos bordes del bloque 3 (c0→c1 cuesta arriba +0.00 con vida 30; tanque `max(1, 4−10)=1` vida 49 que no se cura). — 2026-11-29 (revisión visual limpia)
- [x] `combate-guardas-y-cursor.svg` — tests `atacante_ya_muerto_no_produce_nada` y `el_cursor_del_reader_no_repite_el_dano`: línea temporal de frames (ataque descartado por la guarda `continue` del atacante ausente; y dos `update()` con vida 50→24→24 y el cursor del reader avanzado). Complementario del `cursors.svg` de conceptos: ahí el mecanismo, aquí la aserción del test. — 2026-11-29 (revisión visual limpia; corregido un glifo CJK colado en un texto antes de medir)

## Fase 3 — Verificación y firma

- [x] `python doc/tests/medir-svg.py` (herramienta del usuario) sobre los SVG de la batería: los nuevos en verde; si alguno preexistente flaggea, reportar sin tocarlo. — 2026-11-29 (9/9 OK; flaggeaban `anillo-mundo` y `muerte-xp-despawn`, ambos propios del plan 013 → corregidos; los 2 SVG del usuario y `medir-svg.py`, intactos)
- [x] Los 3 SVG nuevos parsean como XML con `viewBox`, y todas las rutas `![]()` y enlaces de `bateria-tests-combat-system.md` resuelven a archivo existente. — 2026-11-29 (3/3 XML OK; 19 enlaces, 0 rotos)
- [x] Revisión visual de los 3 SVG nuevos en navegador antes de firmar (recortes, desbordes, solapamientos, glifos tofu). — 2026-11-29 (los 3 nuevos limpios a la primera; con zoom 3× sobre el tablero de `anillo-mundo` se confirmó que las etiquetas de hex ya no desbordan)

## Fuera de alcance

- Tocar `src/` o los tests; modificar el texto existente de la batería, `medir-svg.py` o los 2 SVGs del usuario; redibujar teorías de `conceptos/` (se enlazan).
