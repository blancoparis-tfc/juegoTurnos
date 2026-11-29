# Plan: documentar `src/combat_system.rs` en `conceptos/sistema_combate/readme.md`

Sesión del 2026-11-29. Objetivo: que el `readme.md` de `doc/conceptos/sistema_combate/` documente el módulo **`src/combat_system.rs`** tal y como está hoy, con el patrón ya usado en `conceptos/hex_grid/readme.md` (sección por pieza del módulo, fragmento corto de código y **SVGs externos** en `assets/readme/`, subcarpeta homónima del readme, estilo `conceptos/hex_grid/`, renderizan en la preview Markdown de Zed). Incluye **tableros hexagonales** de ejemplos resueltos con números del código. **Solo documentación**: no se toca `src/` (el módulo está en curso, sin commitear) ni se cambian reglas del GDD.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

**Estado: EJECUTADO — 2026-11-29. readme del módulo reescrito (9 secciones + tabla código↔GDD) con 5 SVG nuevos en `assets/readme/`; script de verificación: 9/9 SVG de la carpeta parsean como XML con `viewBox` y todos los enlaces/imágenes de `readme.md` y `flanqueo-colectivo.md` resuelven. Revisión visual de los 5 nuevos en navegador: corregidos 3 solapamientos en `mapa-modulo.svg` y las cotas apretadas de `tablero-elevacion.svg` (rework a fila horizontal con c0/c1/c2 dentro de los hex).**

## Fase 0 — Reconocimiento (leer el estado real)

- [x] Registrar el estado real del módulo: `src/combat_system.rs` (235 líneas, sin trackear) y su declaración en `src/main.rs` — `mod combat_system;` declarado pero **sin `add_message` ni `add_systems` registrados**: el módulo compila pero hoy no corre. El doc debe decirlo. — 2026-11-29
- [x] Confirmar las piezas de `game_systems.rs` que consume el módulo (`Unidad`, `PosicionHex(pub HexCoord)`, `Estadisticas { vida_actual, vida_maxima, velocidad }`). — 2026-11-29
- [x] Lista de desviaciones código ↔ GDD para la tabla honesta: sin contraataques/`es_contraataque` (012); `defensa_efectiva` usa solo `defensa_base`, sin cobertura del terreno (014); sin `rango_ataque` (013); XP se acumula pero nadie sube `nivel` (017); Héroes→Heridos pendiente (016); Lluvia/×0.80 no implementada. — 2026-11-29

## Fase 1 — `readme.md` del módulo

Reestructurar `doc/conceptos/sistema_combate/readme.md` al estilo `hex_grid/readme.md`: intro del módulo + secciones con fragmento corto + SVG embebido + tabla «Documentación de esta carpeta» (se conserva `flanqueo-colectivo.md`).

- [x] Intro: `src/combat_system.rs` — qué es (resolución determinista de combate) y su filosofía: identidad inmutable (`PerfilCombate`) vs estado mutable (`Estadisticas`/`Experiencia`), y comunicación por `Message` de Bevy 0.20. Estado de registro en el `App`. — 2026-11-29
- [x] `RasgoCombate` + `tiene_ventaja_rasgo`: enum `Copy` de 1 byte apto para `HashSet`, `match` sobre la tupla `(atk, def)`, asimetría atacante/defensor, doble bucle para híbridos. El triángulo *de diseño* se enlaza al GDD (anti-duplicación). — 2026-11-29
- [x] Los dos mensajes: `EventoAtaque` (orden sin resolución) y `EventoUnidadEliminada` (muerte con verdugo); cursor propio de `MessageReader`, y por qué `EventoUnidadEliminada` solo lo emite `procesar_combate`. — 2026-11-29
- [x] `procesar_combate` (Sistema A): las dos `Query` deliberadas (inmutable/mutable y los préstamos de Rust), el `continue` si la entidad ya no existe, el multiplicador apilable, `.max(1)` suelo de daño, XP 50/10 y `write()`. — 2026-11-29
- [x] `verificar_flanqueo_colectivo`: un párrafo y enlace a `flanqueo-colectivo.md` (la teoría y sus 4 diagramas viven ahí; no duplicar). — 2026-11-29
- [x] `gestionar_bajas` (Sistema B): por qué va separado, `commands` → ApplyDeferred, y la advertencia de que `despawn` NO limpia la `ColaIniciativa` (paso 011). — 2026-11-29
- [x] Tabla código ↔ GDD con lo aún no implementado (contraataque, cobertura del terreno, `rango_ataque`, subida de `nivel`, Heridos, Lluvia) y enlace a `TODO.md`. — 2026-11-29 (el enlace a TODO.md corregido a `../../../TODO.md` por el script de rutas)

## Fase 2 — Esquemas y tableros SVG (`assets/readme/`)

Hoja de estilo idéntica a `conceptos/hex_grid/`: `viewBox` autoescalado, hex pointy-top radio 15 (pasos 26 en `q`, (13,−22.5) en `r`), fondo `#0f172a` redondeado, hexes `#1e293b`, acentos cian/ámbar/rojo/verde/azul, texto embebido, sin JS ni `<image>`.

- [x] `mapa-modulo.svg`: plano del módulo — componentes / mensajes / sistemas y helpers, con `hex_grid` y `game_systems` como vecinos y quién emite/consume cada mensaje. — 2026-11-29 (revisión visual: 3 solapamientos de flechas/etiquetas corregidos)
- [x] `flujo-mensajes.svg`: pipeline temporal de un frame — origen del `EventoAtaque` → `procesar_combate` → vida/XP + `EventoUnidadEliminada` → `gestionar_bajas` (despawn en ApplyDeferred) y demás consumidores (ColaIniciativa, 011). — 2026-11-29
- [x] `pipeline-dano.svg`: interior de `procesar_combate` — +0.25 rasgo → +0.15 altura → flanqueo → `round` → `max(1)` → vida, con las dos Queries anotadas. — 2026-11-29
- [x] `tablero-resuelto.svg` (**tablero hex**): tablero de prueba con el roster del esqueleto — Comandante (25/Inf) adyacente al Orco (50 PV, Def 5, Dist) y el Arquero a distancia 2; el golpe resuelto **con números del código actual**: `round(25×1.25)=31`, sin flanqueo → `31−5=26`, vida 50→24, +10 XP. (Complementa al ejemplo del GDD, que es el caso con altura y flanqueo; aquí no hay terreno porque el código aún no lo aplica.) — 2026-11-29
- [x] `tablero-elevacion.svg` (**tablero hex**): el componente `Elevacion` en juego — cotas 0/1/2 pintadas sobre los hex, atacante en Colina vs defensor en Llanura (`nivel()` 1 > 0 → +15 %) y la dirección contraria sin bono. — 2026-11-29 (revisión visual: rework de la fila de hexes con c0/c1/c2 dentro, las etiquetas exteriores se pisaban)

## Fase 3 — Cierre y verificación

- [x] Tabla de documentos y cross-links: readme ↔ `flanqueo-colectivo.md` (bidireccional, una línea donde falte), enlace del readme al módulo documentado y a `TODO.md`. — 2026-11-29 (faltaba el enlace inverso en Referencias de flanqueo-colectivo.md; añadido)
- [x] Script de verificación: los 5 SVG nuevos parsean como XML con `viewBox`, y todas las rutas `![]()` y enlaces internos del readme resuelven a archivo existente. — 2026-11-29 (`verif-concepto.ps1` sobre toda la carpeta: 9/9 SVG XML OK, todas las rutas OK tras corregir el enlace a TODO.md)
- [x] Revisión visual: renderizar los 5 SVG en navegador y corregir recortes, desbordes, solapamientos o glifos tofu antes de firmar. — 2026-11-29 (▲ ✓ ✗ y «taquillas» bien; corregidos mapa-modulo y tablero-elevacion)

## Fuera de alcance

- Tocar `src/` (módulo en curso del usuario); cambiar reglas o números del GDD; redibujar teoría del flanqueo (ya en `flanqueo-colectivo.md`) o geometría de `hex_grid`.
- Push a `origin`: sigue pendiente el force-push tras el `filter-repo` (asunto aparte).
