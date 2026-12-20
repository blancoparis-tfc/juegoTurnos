# 📓 GDD — Hex Tactics

Documento de Diseño de Juego: el **contrato de diseño** del proyecto. Recoge, destilado de los 48 documentos de paso (`doc/Parte1`–`Parte5`), todo el diseño del juego con sus números exactos. Los documentos de paso siguen siendo la guía de *cómo implementar*; este GDD es la referencia de *qué es el juego*.

- Estado de avance del código: vive en [`TODO.md`](../../TODO.md) y en el plan de sesión en curso (`doc/todo/opencode/`).
- Teoría de hexágonos/ECS: no se duplica aquí, ver [`doc/conceptos/`](../conceptos/).

## Marcas de estado

Cada mecánica lleva una marca respecto al código real (`src/`):

| Marca | Significado |
|:-----:|-------------|
| ✅ | Implementada y verificada en `src/` |
| 📝 | Diseñada en un documento de paso, pendiente de implementar |
| 💡 | Idea futura, sin documento de paso que la cierre |

## 🎯 Visión y pitch

**Hex Tactics** es un juego táctico por turnos en cuadrícula hexagonal (coordenadas cúbicas `q, r, s`), escrito en Rust con Bevy 0.20.1. El jugador comanda una escuadra de héroes y veteranos que sobreviven entre batallas: suben de nivel, desbloquean rasgos, se curan a medias y arrastran sus heridas de un mapa a otro, pagándose el mantenimiento con el oro de las casas del tablero.

La fantasía de diseño es la de un **wargame de bolsillo**: reglas legibles sin tablas de Excel —un triángulo de rasgos, bonos de altura y flanqueo, clima que cambia cada pocas rondas— resueltas en segundos por un motor determinista. El prototipo empieza con un tablero de prueba 3×3 y crece hasta campañas persistidas en un único archivo `.ron`.

Pilares:
1. **Reglas simples, decisiones ricas** — cada número del combate se ve en pantalla y se explica en una línea.
2. **Consecuencia permanente** — la XP, el oro y las heridas de los veteranos viajan entre batallas (guardado F5/F9).
3. **Tablero vivo** — día/noche, lluvia y niebla alteran el combate cada 3 rondas.

## 🔁 Bucle de juego

![Bucle de juego: despliegue → ronda → turno → cierre global → progreso → victoria](assets/readme/bucle-juego.svg)

```text
Despliegue (veteranos del .ron o escuadra inicial)
   └─ Ronda: la unidad más rápida actúa (cola de iniciativa por velocidad)
        └─ Turno: mover / atacar / habilidad con los PA  →  Espacio = fin de turno
             └─ Fin de ronda global: economía (mantenimiento vs casas),
                recarga de PA, avance del entorno (día/noche, clima)
                  └─ Combate resuelto: XP, niveles, rasgos desbloqueados
                       └─ Victoria/derrota (027) → botín y tienda (029)
                            └─ Guardar campaña (F5) → siguiente mapa (022/028)
```

Flujo de eventos que lo sostiene (diseño de la Parte 1, 📝 mientras `main.rs` no los registre):

`EventoOrdenMovimiento` → `EventoAtaque` → (`EventoUnidadEliminada` → limpieza de cola) → `EventoFinTurno` → `EventoFinRondaGlobal` (economía, PA, entorno) → `EventoSubidaNivel` → `EventoGuardarCampana` / `EventoCargarCampana`.

## 🗂️ Secciones

| Archivo | Cubre | Pasos de origen |
|---------|-------|-----------------|
| [01-tablero-y-mundo.md](01-tablero-y-mundo.md) | Coordenadas, terrenos, generación de mapa, niebla de guerra, minimapa | 002, 005, 006, 022, 043–048 |
| [02-turnos.md](02-turnos.md) | Iniciativa, PA, fin de turno/ronda, limpieza de cola | 003, 007, 009, 011 |
| [03-combate.md](03-combate.md) | Triángulo de rasgos, altura, flanqueo, contraataque, rango, feedback | 004, 010, 012, 013, 025, 026 |
| [04-progresion.md](04-progresion.md) | XP, niveles, rasgos, veteranos y despliegue | 015–018 |
| [05-economia.md](05-economia.md) | Tesorería, mantenimiento, tienda, dificultad | 003, 029, 030 |
| [06-entorno.md](06-entorno.md) | Día/noche y clima | 014 |
| [07-ia-enemiga.md](07-ia-enemiga.md) | Pathfinding y IA enemiga | 020, 023 |
| [08-victoria.md](08-victoria.md) | Victoria, derrota, reinicio de mapa | 027, 028 |
| [09-ui-controles.md](09-ui-controles.md) | HUD, indicadores, cámara, controles | 008, 019, 021, 024, 032 |
| [10-arte-y-audio.md](10-arte-y-audio.md) | Dirección de arte, sprites, música y SFX | 033–036, 039–042, 048 |
| [11-arquitectura.md](11-arquitectura.md) | Mapa de módulos y build de distribución | 037, 038 |
| [12-futuro.md](12-futuro.md) | Fuera de alcance: multiplayer, scripting, optimizaciones | TODO.md |

## 📐 Diagramas

Cada sección se ilustra con **SVGs externos** en `doc/gdd/assets/<seccion>/` (diagramas del `readme.md`, en `assets/readme/`), al estilo de [`doc/conceptos/hex_grid/`](../conceptos/hex_grid/): `viewBox` autoescalado, hexágonos pointy-top (radio 15, pasos 26 en `q` y `(13,−22.5)` en `r`), paleta slate `#0f172a`/`#1e293b`/`#475569` con acentos cian `#38bdf8`, ámbar `#f59e0b`, rojo `#f87171`, verde `#4ade80` y azul `#60a5fa`, fuente `system-ui`, texto dentro del SVG (sin JS ni imágenes incrustadas). Se renderizan en la preview Markdown de Zed con rutas relativas.

Regla anti-duplicación: la geometría cúbica ya diagramada en `conceptos/hex_grid/assets/readme/` **no se redibuja aquí**; el GDD solo dibuja la capa de diseño (reglas, números y ejemplos jugados sobre el tablero).

## 🔗 Matriz de trazabilidad

Cada uno de los 48 pasos alimenta una o varias secciones del GDD (verificación inversa: todo «Pasos de origen» apunta a un archivo real de `doc/Parte1`–`Parte5`):

| Paso | Tema | Sección GDD | Estado de su mecánica |
|:---:|---|:---:|:---:|
| 001 | Configuración, perfil de build, Héroe de prueba | 11 · 03 | ✅ (el héroe de prueba evolucionó a `configurar_escena`) |
| 002 | Coordenadas cúbicas, distancia, vecinos, terreno | 01 | ✅ |
| 003 | ECS: iniciativa, PA, economía | 02 · 05 | ✅ |
| 004 | Combate base: rasgos, altura, flanqueo, XP | 03 · 04 | ✅ |
| 005 | Render hex→píxel, capas Z | 01 | ✅ |
| 006 | Píxel→hex, redondeo cúbico, picking | 01 | ✅ |
| 007 | Movimiento por ratón, `TableroTactico` recurso | 01 · 02 | ✅ |
| 008 | Anillos cian de rango | 09 | ✅ |
| 009 | Fin de turno (Espacio) y ciclo de ronda | 02 | ✅ |
| 010 | Clic contextual, bloqueo, anillos rojos | 03 · 09 | ✅ (la ocupación se deduce de `PosicionHex`, sin registro por casilla) |
| 011 | Limpieza de cola de iniciativa | 02 | ✅ |
| 012 | Contraataques ×0.75 | 03 | ✅ (vive dentro de `procesar_combate`) |
| 013 | Combate a distancia, `rango_ataque` | 03 | ✅ (matiz: `EstadoGuardia` sin lector = deuda 7 del mapa) |
| 014 | Terreno, día/noche, clima | 06 | ✅ |
| 015 | Persistencia de campaña (RON, F5/F9) | 04 | ✅ |
| 016 | Despliegue de veteranos y fatiga | 04 | ✅ |
| 017 | Subida de nivel | 04 | ✅ |
| 018 | Rasgos por nivel | 04 · 03 | ✅ |
| 019 | HUD superior y panel de unidad | 09 | ✅ |
| 020 | A* con costes por terreno/clima | 07 | ✅ |
| 021 | Previsualización de ruta | 07 · 09 | ✅ |
| 022 | Generación procedural por semilla | 01 | ✅ (`render_system.rs`: las 9 zonas seguras del GDD 01 —5 aliadas + 4 enemigas— forzadas a Llanura, plan 094) |
| 023 | IA enemiga por prioridades | 07 | ✅ |
| 024 | Cámara WASD + zoom | 09 | ✅ (`src/camera_system.rs`: paneo WASD/flechas + rueda + `C` recentra, planes 082/083; 19 tests en [`bateria-tests-camera-system.md`](../tests/bateria-tests-camera-system.md)) |
| 025 | Números flotantes | 03 | ✅ (`src/vfx_system.rs`: canal `EventoTextoFlotante` con emisor en combate, planes 085/086) |
| 026 | Barras de vida | 03 | ✅ (`src/render_system.rs`: §1 nacimiento + §2 reactiva, planes 087/088) |
| 027 | Victoria/derrota, +100 Oro | 08 · 05 | ✅ (`src/battle_end_system.rs`: estados `EstadoPartida`, resolución reactiva con +100 Oro y auto-guardado, cartel OnEnter/OnExit, ENTER/F9, plan 089) |
| 028 | Reinicio de mapa, curación +30 | 08 | ✅ (reset + reserva descansada + redepliegue en memoria, plan 092; la oleada escalada en el reset vía `generar_oleada_mapa_nuevo`, plan 094) |
| 029 | Tienda de campaña (1/2/3) | 05 | ✅ (`src/shop_system.rs`: menú [1]/[2]/[3] bajo `run_if(Victoria)`, reclutas con flag `recluta` fusionados en guardado/reset y consumidos al desplegar, plan 093) |
| 030 | Oleadas enemigas escaladas | 05 | ✅ (`game_systems.rs`: `generar_oleada_enemiga` + `generar_oleada_mapa_nuevo`, números del GDD 05 y oleada también en `OnExit(Victoria)`, plan 094) |
| 031 | Habilidades con H | 03 | ✅ (`src/skill_system.rs`: Flecha Perforante y Vendaje de Campo con tecla H, plan 098; 14 tests en [`bateria-tests-skill-system.md`](../tests/bateria-tests-skill-system.md)) |
| 032 | HUD inferior dinámico | 09 | 📝 |
| 033 | Efectos de sonido por evento | 10 | 📝 |
| 034 | Música en bucle + mute M | 10 | 📝 |
| 035 | Ducking por estado (sustituido por 036) | 10 | 📝 obsoleto |
| 036 | Fade in/out interpolado | 10 | 📝 |
| 037 | Arquitectura maestra | 11 | 📝 |
| 038 | Binario de distribución | 11 | 📝 |
| 039 | Assets: sprites y losetas | 10 | 📝 |
| 040 | Sprite sheets animados | 10 | 📝 |
| 041 | Dirección de arte (prompts) | 10 | 📝 |
| 042 | Desplazamiento suave 280 px/s | 10 | 📝 |
| 043 | Niebla de guerra 3 estados | 01 | 📝 |
| 044 | Minimapa UI | 01 | 📝 |
| 045 | Progreso de exploración +50 Oro | 01 · 05 | 📝 |
| 046 | Clic en minimapa = cámara | 01 | 📝 |
| 047 | Rectángulo de encuadre | 01 | 📝 |
| 048 | Terreno prehecho Kenney (CC0, losetas pointy-top) | 10 · 01 | 📝 |

Resumen: **✅ 30 de 48 pasos completos** (la Parte 1 entera, 001–019, más 020–030 de la
Parte 2; 368 tests en verde) — el proyecto avanza por la Parte 2 y el GDD documenta el diseño
completo objetivo.

## 📜 Documento predecesor

Los documentos de paso citan literalmente «Sección 2/4/6 del GDD» — ese GDD original existe en [`doc/diseño/Documento_de_Diseno_Hex_Tactics_Final.docx.md`](../diseño/Documento_de_Diseno_Hex_Tactics_Final.docx.md). Esta carpeta (`doc/gdd/`) lo **sucede como contrato de diseño vivo**, destilado de los 47 pasos que lo interpretan y simplifican. Sus mecánicas que la guía nunca convirtió en pasos quedan registradas en [12-futuro.md](12-futuro.md). Divergencias conocidas entre ambos (la guía manda mientras no se decida lo contrario):

- Movimiento por PA: la guía cobra coste **por terreno** (bosque 2/lluvia 3); el predecesor lo cambiaba **por noche** (bosque noche 2, montaña noche 3).
- Fatiga: la guía usa `fatiga: 1` por batalla → velocidad −2 (015/016); el predecesor proponía rotación tras 3 mapas seguidos.
- Victoria: la guía es aniquilación (027); el predecesor planteaba objetivos variables (asedio/escolta/supervivencia).
- IA: la guía define una sola lista de prioridades (023); el predecesor, tres arquetipos (agresivo/guardián/estratega).
- Arte: el predecesor proponía estilo «figuras de juego de mesa» con fichas estáticas y medallas/marcos dibujados por código; la guía fijó ilustración hand-painted con sprites animados (041/040/042, ver 10).

## 🔧 Mantenimiento de este documento

1. **Al completar un paso NNN de la guía**, pasar su mecánica de 📝 a ✅ en la sección que corresponda y citar dónde quedó implementada (archivo/módulo).
2. **Los números de diseño viven solo aquí.** Los documentos de paso históricos no se reescriben; si un parámetro cambia al implementar, se cambia en este GDD y se anota la desviación en el paso correspondiente mediante nota nueva, no borrando el original.
3. **GDD = contrato de diseño; `TODO.md` = estado de trabajo.** Si una decisión de diseño cambia (p. ej. formato de mapa RON vs JSON), se actualiza aquí primero y luego `TODO.md`.
4. Al final de cada sesión que toque diseño, actualizar la fecha de la línea siguiente.
5. **Los diagramas del GDD viven solo en `doc/gdd/assets/<seccion>/`** y siguen la hoja de estilo de `doc/conceptos/hex_grid/` (ver «📐 Diagramas»); si un número de diseño cambia, actualizar también el SVG que lo muestra.

Última revisión: 2026-12-20 (plan 094: el paso 030 —oleada enemiga escalada— pasa de 📝 a ✅ con
`generar_oleada_enemiga`/`generar_oleada_mapa_nuevo` y la oleada también en `OnExit(Victoria)`; el
paso 022 pasa de 🟡 a ✅ —las 9 zonas seguras del GDD 01 ya están en `render_system`— y el 028 de 🟡
a ✅ —su único hueco, la oleada en el reinicio, lo cierra el mismo plan—; revisión anterior: plan
093, el paso 029 —tienda de campaña— pasa de 📝 a ✅: menú bajo `Victoria`, flag `recluta`,
fusiones en guardado/reset, consumo al desplegar y F9 bloqueado en `Victoria`, con dos desviaciones
acotadas anotadas en 05; revisión anterior aún: plan 092, el paso 028 —reinicio de mapa— pasa de 📝
a 🟡 parcial —reset del tablero, curación +30 con fatiga 0 y redepliegue solo en memoria—; revisión
anterior aún: plan 089, el paso 027 —victoria/derrota— pasa de 📝 a ✅).
Generación inicial: 2026-11-29 a partir de `doc/Parte1`–`Parte5`; ese mismo día se aplicaron
los 5 huecos de la auditoría de `doc/informes/` según el plan 009, y se añadieron los 19
diagramas SVG del plan 010.

Otro mapa que se mantiene vivo junto a este: [`doc/arquitectura/readme.md`](../arquitectura/readme.md), el inventario ECS con `archivo:línea` (regla en `AGENTS.md` → «Mapa de arquitectura ECS»). Las cifras de esa guía son las del código actual; si difieren de las de diseño, el GDD manda.
