# Plan: concepto «Geometría del hexágono (pointy-top)» en hex_grid (2026-11-30)

Sesión iniciada el 2026-11-30 (verificación cerrada el 2026-12-01). Objetivo: añadir a `doc/conceptos/hex_grid/` el documento que falta —la **geometría del hexágono pointy-top en sí** (ángulos, apotema, R = lado, pointy vs flat)— con sus SVG, y enlazarlo desde la carpetilla de la carpeta.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

**Estado: EJECUTADO — 2026-12-01. Documento nuevo `geometria-del-hexagono.md` con 2 SVG de anatomía y comparación pointy/flat, enlazado desde el readme y `tablero-hexagonal.md` (XML + enlaces + revisión visual OK, 2 correcciones: atributo `font` inválido y colisión de títulos/etiquetas en `pointy-vs-flat.svg`).**

## Comprobación previa: NO existe

- `doc/conceptos/hex_grid/` tiene `readme.md`, `tablero-hexagonal.md` (retícula + coordenadas + fórmula a pantalla), `explicacion_tablero_hexagonal.md` (invariante), `desigualdadTriangular.md` (métrica) y `derivaAcumulativa.md` (offset vs cúbicas).
- «pointy-top» solo se menciona de pasada: en `tablero-hexagonal.md:3,57,76` y en la sección `a_pixel` del readme (plan 021). No hay ningún documento que explique el hexágono en sí: ángulos, por qué el circunradio = lado, la apotema, el área, ni pointy-top vs flat-top.

## Fase 1 — Documento nuevo `doc/conceptos/hex_grid/geometria-del-hexagono.md`

- [x] **El hexágono regular como pieza del tablero**: se descompone en **6 triángulos equiláteros** con centro en la casilla → el **circunradio R (centro a vértice) mide lo mismo que el lado**. Por eso `RegularPolygon` de Bevy (docs 005/048) recibe exactamente ese radio, y por eso `RADIO_HEXAGONO` controla el tamaño real de la loseta. — 2026-12-01
- [x] **Ángulos**: internos 120° (suma 720°), central 60°; simetría de rotación cada 60° y 6 ejes de reflexión (conecta con «rotar = permutar ejes» de `tablero-hexagonal.md`). — 2026-12-01
- [x] **Medidas clave**: alto `2·R`, ancho `√3·R`, apotema `√3·R/2` (= `R·cos 30°`), perímetro `6·R`, área `(3√3/2)·R²`, cada cifra con su mini-deducción y dónde se ve en el proyecto (tabla). — 2026-12-01
- [x] **Orientación pointy-top**: vértices arriba/abajo (en `90° + 60°·k`), lados rectos al este/oeste; las consecuencias para el mosaico se **enlazan** a la sección `a_pixel` del readme y a `a-pixel.svg`, no se redibujan; deducción del `1.5·R` = `R + R·cos 60°`. — 2026-12-01
- [x] **Pointy-top vs flat-top**: tabla comparativa (vértice, ancho/alto intercambiados, escalonado por filas vs columnas, vecinos puros) y **por qué este proyecto usa pointy-top**: fórmula de `a_pixel` (005), losetas Kenney medidas **120×140 px → w/h ≈ √3/2** (doc 048 y GDD 10), lectura por filas del minimapa (044). — 2026-12-01
- [x] **Los números del juego**: `RADIO_HEXAGONO` (15 px en los pasos 005–008) frente al circunradio real de las losetas Kenney (70 px, doc 048); escalado proporcional garantizado por el test `a_pixel_es_proporcional_al_radio`. — 2026-12-01
- [x] **Enlaces**: `tablero-hexagonal.md`, readme + `a-pixel.svg`, Bloque 6 de la batería, docs 005/044/048, GDD 10. — 2026-12-01

## Fase 2 — SVG nuevos en `doc/conceptos/hex_grid/assets/geometria-del-hexagono/`

- [x] `hexagono-anatomia.svg` — un único hexágono pointy-top con los 6 triángulos desde el centro, `R = lado` en ámbar, ángulo central 60°, ángulo interior 120°, apotema `√3·R/2` con escuadra de ángulo recto, alto `2·R` acotado fuera, y columna de texto con la deducción. — 2026-12-01
- [x] `pointy-vs-flat.svg` — el mismo hexágono (R = 30) en las dos orientaciones, lado a lado: pointy en cian (el del proyecto, fila de 2 + fila desfazada, acotadas `√3·R` y `1.5·R`) frente a flat en gris (columna de 2 + columna desfazada, acotadas `raíz3·R` y `1.5·R`), con caption enlazando 005/048. — 2026-12-01
- [x] Anti-duplicación respetada: no se redibuja el escalonado con la fórmula (enlace a `assets/readme/a-pixel.svg`); la anatomía añade ángulos/apotema/triángulos, que no estaban dibujados en ningún sitio. — 2026-12-01

## Fase 3 — Enlaces desde la carpetilla

- [x] `readme.md`: fila de `geometria-del-hexagono.md` en la tabla «Documentación de esta carpeta», justo antes de `tablero-hexagonal.md`. — 2026-12-01
- [x] `tablero-hexagonal.md`: en «Coordenadas axiales (la forma compacta)», enlace al nuevo doc como justificación geométrica de los factores `√3` y `3/2`. — 2026-12-01
- [x] Este plan queda en `doc/todo/opencode/022-2026-11-30-concepto-geometria-hexagono.md`. — 2026-12-01

## Fase 4 — Verificación (obligatoria antes de firmar)

- [x] Los 2 SVG parsean como XML y tienen `viewBox`. — 2026-12-01 (2/2 XML OK)
- [x] Todas las rutas `![]()` y enlaces internos de los md tocados resuelven a archivo existente. — 2026-12-01 (`geometria-del-hexagono.md`, `readme.md`, `tablero-hexagonal.md`: 0 rotos)
- [x] Revisión **visual** en navegador de los 2 SVG sobre fondo oscuro (recortes, solapamientos, glifos tofu). — 2026-12-01 (2 correcciones: atributo `font` inválido en `hexagono-anatomia`; título «flat-top» y acotadas casi colisionando en `pointy-vs-flat` → título subido a y=66 y cluster desplazado a x=315; segunda pasada limpia)

## Fuera de alcance (respetado)

- No se tocó `src/hex_grid.rs` ni los tests; no se reescribieron `a-pixel.svg` ni la sección `a_pixel` del readme (solo se enlazan); GDD, pasos y `TODO.md` de esta feature quedan intactos.
- Nota: en paralelo hay otros cambios sin commitear en el repo (`src/audio.rs`, `game_systems.rs`, reubicación de `doc/Parte3-musica/`) que **no** pertenecen a esta sesión y no se han tocado.
