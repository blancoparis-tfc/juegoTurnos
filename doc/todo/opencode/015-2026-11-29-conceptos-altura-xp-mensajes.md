# Plan: conceptos «altura», «reparto de XP» y «cadena de mensajes» en `conceptos/sistema_combate/`

Sesión del 2026-11-29. Objetivo: tres documentos de **teoría** hermanos de `flanqueo-colectivo.md` y `triangulo-de-rasgos.md` dentro de `doc/conceptos/sistema_combate/`: `altura.md`, `reparto-de-xp.md` y `cadena-de-mensajes.md`, cada uno con 2 SVG en su subcarpeta `assets/<nombre>/`. El readme del módulo ya cubre la capa código (con `tablero-elevacion.svg`, `flujo-mensajes.svg` y `pipeline-dano.svg`) y el GDD tiene los números canónicos: los conceptos **profundizan y enlazan, no duplican**. **Solo documentación**: no se toca `src/` ni se cambian números del GDD.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

**Estado: EJECUTADO — 2026-11-29. Tres conceptos creados (`altura.md`, `reparto-de-xp.md`, `cadena-de-mensajes.md`) con 6 SVG nuevos en sus subcarpetas; cross-links con readme, GDD 03 y GDD 04; verificación: 18/18 SVG de la carpeta XML con `viewBox`, 0 enlaces rotos (incl. los 4 GDD→concepto), revisión visual con 3 correcciones (`altura-vs-terreno` paneles estrechados y caption acortada; `taxonomia-futura` labels sin font-size; `reparto-en-combate` cifras metidas dentro de los hex para no solaparse).**

## Fase 1 — `altura.md` (la altura como cota relativa)

- [x] Teoría: por qué premia solo al atacante y con comparación **estricta** (misma cota ✗, cuesta arriba ✗); el discriminante del enum *como* número (`nivel()` único punto enum→cota); el +15 % se **suma** al multiplicador (apilable con rasgo, no multiplicativo); y la confusión frecuente: altura (✅ implementada, ataca desde arriba) vs cobertura del terreno (📝 014, defensa por casilla). Números canónicos enlazados al GDD 03. — 2026-11-29
- [x] `cotas-relativas.svg` (**tablero hex**): perfil con c0/c1/c2 y varias unidades — qué pares ganan +15 % (2→1 ✓, 1→0 ✓, 2→0 ✓) y cuáles no (misma cota ✗, 0→1 ✗). — 2026-11-29 (revisión visual limpia; corregido un gazapo «TWICE» colado en el texto)
- [x] `altura-vs-terreno.svg` (esquema): la misma colina mirada como bono de ataque (hoy) y como bono de defensa (014: Bosque +5 / Montaña +8), dos reglas distintas. — 2026-11-29 (revisión visual: paneles bajados a ancho 232 y caption central acortada para que el grupo de hexes no tocara los paneles)

## Fase 2 — `reparto-de-xp.md` (la economía del XP)

- [x] Teoría: +10 por participar, +50 por last-hit (fomenta concentrar fuego), la marca `murio` escrita **antes** de tocar la vida (un solo verdugo por golpe), el defensor golpeado no gana XP, y el hueco honesto: `xp_actual` se acumula pero nadie sube `nivel` (017, umbrales 100/300/600 enlazados a `gdd/assets/04-progresion/curva-niveles.svg`, no redibujados) y qué desbloquea 018. Tabla acción → XP → estado en código/tests. — 2026-11-29 (nota: el GDD expresa el umbral POR NIVEL `100×(nivel+1)`; los 100/300/600 son acumulados — el doc lo dice explícito)
- [x] `reparto-en-combate.svg` (**tablero hex**): un intercambio resuelto con quién cobra qué (+10 impacto, +50 remate, defensor 0) y el flag `murio` anotado en el pipeline. — 2026-11-29 (revisión visual: las cifras con «PV» desbordaban los hex pegados; reducidas a «50»/«25»/«20» dentro de la casilla)
- [x] `xp-hoy-vs-017.svg` (esquema): la tubería actual (escribe `xp_actual`) frente a la rama que falta (umbral → `nivel` → rasgos de 018 / veteranía del GDD 04). — 2026-11-29 (revisión visual limpia a la primera)

## Fase 3 — `cadena-de-mensajes.md` (la arquitectura de mensajes)

- [x] Teoría: por qué nada se llama en directo (decisión separada de resolución: ratón 010 / IA 023 emiten, `procesar_combate` resuelve en exclusiva), muerte con **único emisor** y múltiples consumidores, el **cursor por `MessageReader`** (cada sistema lee el mismo mensaje una sola vez — enlaza el test `el_cursor_del_reader_no_repite_el_dano`), orden intrframe con `.chain()` y `ApplyDeferred` (el `despawn` no es instantáneo), y taxonomía futura: `es_contraataque` en `EventoAtaque` (012), `limpiar_cola_iniciativa` (011), `EventoTextoFlotante` (025). Enlaza el `flujo-mensajes.svg` del readme en vez de repetirlo. — 2026-11-29 (enlace a 025 con sintaxis `<…>` por los paréntesis del nombre; los nombres reales de 011/012/017 corregidos tras glob)
- [x] `cursors.svg` (esquema): la cola de un mensaje con tres lectores y su puntero propio tras cada frame (por qué nadie procesa dos veces ni se pierde un lector nuevo). — 2026-11-29 (revisión visual limpia a la primera)
- [x] `taxonomia-futura.svg` (esquema): emisores → mensajes → consumidores de hoy, más los nodos punteados que traerán 011/012/025. — 2026-11-29 (revisión visual: los 7 labels de emisores/consumidores heredaban el font-size 16 por defecto y desbordaban las cajas; fijado a 8.5)

## Fase 4 — Cierre y verificación

- [x] Cross-links: la tabla «Documentación de esta carpeta» del readme crece a 6 filas; enlaces de una línea desde las secciones del readme (Elevación, `procesar_combate`, mensajes) a cada concepto; cross-links desde el GDD 03 (sección altura) y el GDD 04 (sección XP) con el patrón «Teoría detallada: …» usado en flanqueo y triángulo. — 2026-11-29
- [x] Script de verificación: los 6 SVG nuevos parsean como XML con `viewBox`, y todas las rutas `![]()` y enlaces internos (3 md nuevos + readme + GDD tocados) resuelven a archivo existente. — 2026-11-29 (`verif-concepto.ps1` ampliado: también comprueba los enlaces GDD→conceptos; 18/18 SVG OK, `RESULTADO: TODO OK`, 0 rotos)
- [x] Revisión visual de los 6 SVG en navegador antes de firmar (recortes, desbordes, solapamientos, glifos tofu). — 2026-11-29 (3 correcciones aplicadas: `altura-vs-terreno`, `taxonomia-futura`, `reparto-en-combate`; limpios: `cotas-relativas`, `xp-hoy-vs-017`, `cursors`)

## Fuera de alcance

- Tocar `src/` (WIP del usuario); números nuevos o cambios en el GDD; redibujar diagramas existentes (`tablero-elevacion`, `flujo-mensajes`, `pipeline-dano`, `curva-niveles`, `triangulo-rasgos`) — se enlazan.
