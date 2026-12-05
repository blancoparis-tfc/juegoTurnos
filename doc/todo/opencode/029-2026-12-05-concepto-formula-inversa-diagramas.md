# 029 - Fórmula inversa: reforzar `redondeo-cubico-y-picking.md` con 4 diagramas

**Fecha:** 2026-12-05

## Contexto

- El concepto de la **fórmula inversa** (píxel → hex, paso 006) ya vive en `doc/conceptos/hex_grid/redondeo-cubico-y-picking.md` desde el plan 028, con 3 SVG en `assets/redondeo-cubico-y-picking/` (`plano-partido-en-hexes.svg`, `inversa-de-a-pixel.svg`, `redondeo-independiente-vs-cubico.svg`).
- Decisión de la sesión (2026-12-05): **no se crea página nueva ni se renombra el archivo** (hay 4 enlaces entrantes: readme de `hex_grid`, `conceptos/ecs/camara-y-espacios-de-coordenadas.md`, `tests/bateria-tests-hex-grid.md` y planes históricos). Se refuerza la existente para que se encuentre por «fórmula inversa» y se dibuja lo que hoy falta.
- **No se toca `src/`**: `desde_pixel` / `redondeo_cubico` siguen sin implementar (eso es el paso 006, tarea aparte). Verificado el 2026-12-05 con grep sobre `src/`.
- Números usados, todos derivados del código real (`RADIO_HEXAGONO = 50.0`, `src/render_system.rs:16`) y del ejemplo del paso 006: clic `(75.0, −20.0)` → `r_frac = 0.267`, `q_frac = 0.733`, `s_frac = −1.000` → hex `(1, 0, −1)`. Los conceptos enlazan el GDD, no duplican cifras de diseño.
- Los SVG siguen la hoja de estilo de `AGENTES.md` (hex pointy-top radio 15, `x = 26(q + r/2)`, `y = −22.5·r`, fondo `#0f172a`, `viewBox` + `width="100%"`).

---

## Fase 1 — página de conceptos

- [x] 1.1 H1 de `conceptos/hex_grid/redondeo-cubico-y-picking.md` pasa a «**Fórmula inversa** y redondeo cúbico: del píxel del ratón a un `HexCoord` válido», y el §2 se renombra «La fórmula inversa: despejar `a_pixel`». — 2026-12-05
- [x] 1.2 Sección nueva **2.1 «La inversa como matriz: el píxel tiene dos grados de libertad»**: `a_pixel` como matriz `[[√3·R, √3·R/2],[0, −3·R/2]]`, determinante `−(3√3/2)·R² ≠ 0` (de ahí que se pueda despejar), inversa `1/R · [[√3/3, 1/3],[0, −2/3]]`, y por qué `s_frac` **no** sale del píxel sino del invariante (la base proyectada `(1,0,−1)` y `(0,1,−1)`). Enlazado `assets/readme/a-pixel.svg` sin redibujar la directa. — 2026-12-05
- [x] 1.3 Sección **2.2** con la equivalencia respecto a la fórmula de Red Blob Games (`[[√3/3, −1/3],[0, 2/3]]`): es la **misma** inversa, el signo del término `y` es solo la convención del eje; comprobado con el clic del 006 (`q = 0.733`, `r = 0.267` en ambas) y avisando del bug si se copia sin ajustar el signo (solo acierta en la fila `y = 0`). — 2026-12-05
- [x] 1.4 §2: enlazado `ejemplo-006-en-tablero.svg` y añadidas las distancias a los centros (`23.1` / `63.4` / `77.7` px, calculadas sobre `R = 50`). — 2026-12-05
- [x] 1.5 §4: enlazado `despeje-paso-a-paso-006.svg` en el párrafo del empate encubierto (`error_q = error_r = 0.267`). — 2026-12-05
- [x] 1.6 Sección nueva **5 «Ida y vuelta: la propiedad que sostendrá la batería»**: enlazado `ida-y-vuelta-a-pixel.svg`, `desde_pixel(c.a_pixel(R), R) == c` en el disco de radio 2 (figura) y radio 3 (batería), desempate en el vértice, y enlace al bloque 6 de `../../tests/bateria-tests-hex-grid.md` sin copiarlo. — 2026-12-05
- [x] 1.7 Antiguo §5 pasa a **§6 «Estado en el repo (2026-12-05)»** con grep confirmado: en `src/` solo existe la directa `a_pixel`; añadida la nota de que las 7 figuras de la página ya dejan fijados los casos testeables. — 2026-12-05

## Fase 2 — los 4 SVG en `conceptos/hex_grid/assets/redondeo-cubico-y-picking/`

- [x] 2.1 `ejemplo-006-en-tablero.svg` — disco de radio 2 con `(1, 0, −1)` resaltada en cian y el clic situado a escala exacta (0.30 del mundo: `+22.5, −6` desde el origen en el esquema), líneas a los tres centros y tabla de distancias; pie que avisa del sentido del eje `r` en el esquema. — 2026-12-05
- [x] 2.2 `ida-y-vuelta-a-pixel.svg` — panel izq: 19 centros del disco de radio 2 recuperados (punto verde en cada centro, «19 de 19 ✓»); panel der: vértice común de `(0,0,0)`, `(1,0,−1)`, `(1,−1,0)` ampliado (hex de radio 30) con 3 sondas cian hacia cada casilla + la sonda ámbar justo sobre el vértice (empate triple). — 2026-12-05
- [x] 2.3 `inversa-como-matriz.svg` — `a_pixel` y su inversa como matrices, el determinante, la caja «por qué `s` no sale del píxel» y los dos vectores base dibujados sobre un mini-tablero con flechas; pie con la equivalencia Red Blob y las cifras del clic. — 2026-12-05
- [x] 2.4 `despeje-paso-a-paso-006.svg` — hoja de cálculo del clic `(75, −20)`: despejes, enteros, los tres errores con el **empate `eq = er`** en ámbar, cómo cae el `if` del 006 (brazo `er > es`) y por qué ningún brazo rompe la suma. — 2026-12-05

## Fase 3 — enlaces transversales

- [x] 3.1 `conceptos/hex_grid/readme.md`: la frase de `a_pixel` y la fila de la tabla de la carpeta ahora dicen «**fórmula inversa** (píxel → hex)» y amplían la descripción (matriz, ida y vuelta, empates). — 2026-12-05
- [x] 3.2 `tests/bateria-tests-hex-grid.md` (apartado «Qué NO cubre todavía»): enlazada la página de conceptos apuntando a su §5 y a las figuras del vértice y del clic, sin duplicar teoría. — 2026-12-05
- [x] 3.3 `conceptos/ecs/camara-y-espacios-de-coordenadas.md`: comprobado — su enlace «[picking hexagonal](../hex_grid/redondeo-cubico-y-picking.md)» sigue resolviendo (el archivo no se renombró) y su texto no contradice lo nuevo; sin cambios. — 2026-12-05

---

## Cierre

- [x] Un commit `docs conceptos: fórmula inversa + 4 diagramas (006)`, **sin push** (lo decide el humano). — 2026-12-05 (commit local; `src/render_system.rs`, modificado por el humano, queda fuera del commit)

## Verificación (obligatoria antes de firmar casillas, regla de `AGENTES.md`)

- [x] Cada SVG nuevo parsea como XML y tiene `viewBox` + `width="100%"`: `[xml](Get-Content …)` en PowerShell. — 2026-12-05 (los 4: `0 0 520 300`, `0 0 520 310`, `0 0 520 330`, `0 0 520 370`)
- [x] `python doc/tests/medir-svg.py` sobre los 4 SVG nuevos: sin desbordes de lienzo/caja ni solapes. — 2026-12-05 (los 4: OK a la primera; en el escritura se recortó una línea de la caja de la matriz para dejar margen)
- [x] Todas las rutas `![]()` y `[]()` de los md nuevos y tocados resuelven a archivo existente (`Test-Path` md a md). — 2026-12-05 (23 enlaces de la página + 20 del readme de `hex_grid` + 19 de la batería: todos OK; el único falso positivo es `[xml](Get-Content …)` dentro de un span de código del propio plan)
- [x] Revisión **visual** de los 4 SVG en navegador (Playwright + `python -m http.server 8765`, render a 1x y 2x): sin recortes, desbordes, solapamientos ni glifos tofu. — 2026-12-05 (√, ², ≠, ·, ✓, ✗ renderizan bien; confirmada la legibilidad de la matriz a 2x)
- [x] Los números mostrados son del código actual, no del GDD; si algo difiriera, decirlo explícitamente. — 2026-12-05 (todo deriva de `RADIO_HEXAGONO = 50.0` y del ejemplo del paso 006; ninguna cifra de diseño citada)
- [x] Firmar cada casilla `[x]` con `— 2026-12-05` al dejarla verificada; este archivo se actualiza en la propia sesión. — 2026-12-05

## Hueco detectado para una sesión futura

- `AGENTES.md` fija para los diagramas `y = −22.5·r` (creciente hacia arriba), mientras la pantalla del juego con `a_pixel` y la cámara ortográfica de Bevy hacen crecer `r` **hacia abajo** — el diagrama `camara-off-screen-un-dia.svg` ya usa `y = +22.5·r`. No es un error de estas figuras (todas sus relaciones internas son coherentes), pero la convención de la hoja de estilo merece una línea de aclaración o una decisión explícita; `ejemplo-006-en-tablero.svg` lo advierte en su pie.
