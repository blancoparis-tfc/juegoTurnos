# Plan 036 — Correcciones de texto en los 29 SVG con avisos + informe comparativo antiguas/nuevas

Fecha: 2026-12-07
Origen: pasada `doc/tests/medir-svg.py --todo` sobre los 178 SVG de `doc/` → **149 OK, 29 con 76 avisos**.
Informe baseline (ya generado): `%TEMP%\opencode\informe-svg-2026-12-07.html`.
Estado adicional: `verificar-1a1.py` ✅ en verde (79 tests ↔ 79 figuras + 5 exentas).

## Contexto

Defectos detectados (todos de maquetación de texto, no de contenido):

| Tipo | Qué es | Nº aprox. |
|---|---|---|
| DESBORDE CAJA | el texto es más ancho que la caja que lo contiene | mayoría |
| DESBORDE PÁGINA | la línea (suelo/subtítulo) sale del `viewBox` | ~10 |
| SOLAPE CAJA | el texto invade la caja vecina | ~8 |
| SOLAPE TEXTOS | dos textos chocan a la misma altura (solo `tablero-elevacion.svg`) | 1 |

Severidad por exceso de px: 🔴 ALTO ≥ 8 px (17 ficheros) · 🟡 MEDIO 3–7 px (8) · ⚪ BAJO < 3 px (4, posibles falsos positivos de la tabla de avances estimada).

**Fuera de alcance:** `deriva-hexagonal.svg` suelto en la raíz (decisión del plan 035: no tocar); cambios de contenido/reglas de los diagramas (solo geometría de cajas/texto).

## Reglas no negociables

1. **Copia `_old.svg` antes de tocar cada SVG** (regla del plan 035). `medir-svg.py` y `verificar-1a1.py` ya ignoran `*_old.svg`, así que no ensucian las medidas ni el 1:1.
2. **Re-medir tras cada fichero**: `python doc/tests/medir-svg.py <ruta>` → 0 avisos (o falso positivo documentado).
3. **Revisión visual** de cada figura corregida: render PNG con Edge headless (`--headless=new --screenshot=... --window-size=...`) y comparación antes/después.
4. **NO hacer commit** sin visto bueno explícito del humano (regla 1 del plan 035).
5. Los avisos ⚪ BAJO (< 3 px) se **confirman visualmente primero**; si son falso positivo, **no se toca** el SVG y se documenta en el informe.
6. No romper el 1:1: no renombrar figuras citadas en baterías; las copias `_old.svg` quedan exentas.
7. Al ampliar una caja, comprobar que **no introduce un SOLAPE nuevo** con la vecina y que flechas/posiciones siguen cuadrando.

## Lote 1 — 🔴 ALTO (17 ficheros, 57 avisos)

- [ ] `doc/gdd/assets/02-turnos/limpieza-cola.svg` (9) — cajas de la fila «muere X» estrechas + pie desbordado
- [ ] `doc/conceptos/sistema_combate/assets/readme/pipeline-dano.svg` (7) — textos técnicos más anchos que sus cajas; 2 desbordes de página
- [ ] `doc/gdd/assets/04-progresion/vida-del-veterano.svg` (7) — 5 cajas estrechas + solape + desborde de página
- [ ] `doc/gdd/assets/readme/bucle-juego.svg` (5) — 2 solapes + 3 desbordes (incluido pie «tres pilares»)
- [ ] `doc/conceptos/sistema_combate/assets/readme/flujo-mensajes.svg` (4) — textos que invaden la columna vecina
- [ ] `doc/gdd/assets/02-turnos/ciclo-ronda.svg` (3)
- [ ] `doc/conceptos/sistema_combate/assets/readme/tablero-resuelto.svg` (3)
- [ ] `doc/conceptos/ecs/assets/el-sprite/sprite-vs-mesh2d.svg` (3)
- [ ] `doc/conceptos/sistema_combate/assets/readme/mapa-modulo.svg` (2)
- [ ] `doc/gdd/assets/08-victoria/maquina-estados.svg` (2)
- [ ] `doc/gdd/assets/07-ia/ia-prioridades.svg` (2)
- [ ] `doc/gdd/assets/03-combate/triangulo-rasgos.svg` (2)
- [ ] `doc/conceptos/sistema_combate/assets/altura/cotas-relativas.svg` (2)
- [ ] `doc/conceptos/sistema_combate/assets/readme/tablero-elevacion.svg` (2) — **incluye el único SOLAPE TEXTOS**
- [ ] `doc/conceptos/hex_grid/assets/readme/tablero-hashmap.svg` (2)
- [ ] `doc/conceptos/ecs/assets/el-sprite/anatomia-de-un-sprite.svg` (1)
- [ ] `doc/conceptos/sistema_combate/assets/flanqueo-colectivo/que-anula.svg` (1)

## Lote 2 — 🟡 MEDIO (8 ficheros, 14 avisos)

- [ ] `doc/gdd/assets/05-economia/flujo-oro.svg` (3)
- [ ] `doc/conceptos/sistema_combate/assets/cadena-de-mensajes/taxonomia-futura.svg` (3)
- [ ] `doc/gdd/assets/04-progresion/curva-niveles.svg` (3)
- [ ] `doc/conceptos/hex_grid/assets/readme/suma-vector.svg` (1)
- [ ] `doc/conceptos/sistema_combate/assets/cadena-de-mensajes/cursors.svg` (1)
- [ ] `doc/conceptos/sistema_combate/assets/reparto-de-xp/reparto-en-combate.svg` (1)
- [ ] `doc/gdd/assets/01-tablero/niebla-tres-estados.svg` (1)
- [ ] `doc/gdd/assets/07-ia/ruta-a-estrella.svg` (1)

## Lote 3 — ⚪ BAJO (4 ficheros, 5 avisos) — confirmar antes de tocar

- [ ] `doc/conceptos/hex_grid/assets/readme/proposito.svg` (2)
- [ ] `doc/gdd/assets/03-combate/ejemplo-flanqueo-altura.svg` (1)
- [ ] `doc/conceptos/sistema_combate/assets/flanqueo-colectivo/anillo-rasgos.svg` (1)
- [ ] `doc/gdd/assets/02-turnos/cola-iniciativa.svg` (1)

## Técnicas de corrección (por tipo de aviso)

| Aviso | Corrección preferida | Alternativa |
|---|---|---|
| DESBORDE CAJA | ampliar la caja exceso+6 px | font-size −1 px, o acortar el texto |
| DESBORDE PÁGINA | ampliar el `viewBox` exceso+10 px de ancho | partir la línea en dos (`<text>`/`<tspan>`) |
| SOLAPE CAJA | desplazar el texto o ampliar la caja vecina hacia su hueco libre | acortar el texto |
| SOLAPE TEXTOS | separar ≥ 4 px en Y | acortar uno de los dos |

Criterio de desempate: preferir **ampliar la caja** si hay hueco libre; si no, reducir `font-size` 1 px; solo acortar el texto si lo permite el significado (no inventar contenido).

## Informe comparativo antiguas/nuevas (entregable principal)

HTML `%TEMP%\opencode\informe-svg-correcciones-2026-12-07.html` (ruta confirmada), con:

- Por figura: imagen **antigua** (`<name>_old.svg`) y **nueva corregida** **lado a lado**.
- Lista de avisos resueltos de esa figura y qué se cambió (px de caja ampliada, font-size, líneas partidas, desplazamientos).
- Los ⚪ que se descartaran como falso positivo: imagen + motivo (se mantiene la figura sin cambios).
- Resumen final: 178 medidos → **0 avisos** (o falsos positivos documentados), y estado de `verificar-1a1.py`.
- Render PNG de verificación por figura (Edge headless) embebido.

Se abre en el navegador con `Invoke-Item` para verlo «por pantalla».

## Verificación final

- [ ] `python doc/tests/medir-svg.py --todo` → 0 avisos (salvo los documentados como falso positivo).
- [ ] `python doc/tests/verificar-1a1.py` → sigue en verde.
- [ ] Revisión visual de las 29 figuras vía el informe comparativo.

## Commits (solo con visto bueno explícito)

Propuesta siguiendo la convención del repo (`docs tests: plan 0NN — ...`):

1. `docs tests: plan 036 — correcciones de texto en 17 SVG de severidad alta + copias _old`
2. `docs tests: plan 036 — correcciones de texto en 8 SVG de severidad media + copias _old`
3. `docs tests: plan 036 — verificación de 4 SVG de severidad baja (+ correcciones si aplican)`

O un único commit si el humano lo prefiere. **Nada se commitea sin OK explícito.**

## Decisiones confirmadas por el humano (2026-12-07)

1. **Copiar este plan a `doc/todo/opencode/036-2026-12-07-correcciones-svg-y-informe.md`**
   (convención del repo) como **primer paso de la implementación**.
2. **Informe comparativo en `%TEMP%\opencode\informe-svg-correcciones-2026-12-07.html`**,
   abierto en el navegador con `Invoke-Item` al terminar.
3. **3 commits, uno por lote** (alto / medio / bajo), siempre con el visto bueno explícito
   del humano antes de cada commit o del bloque completo.