# Entender la geometría del hexágono (pointy-top)

Antes de las coordenadas, el ladrillo: **por qué las casillas son hexágonos pointy-top** y de dónde salen los constantes que usan el código y el arte (`√3`, `1.5`, `RADIO_HEXAGONO`, la loseta Kenney de 120×140 px). La retícula y las coordenadas cúbicas las trata [tablero-hexagonal.md](tablero-hexagonal.md); aquí va la pieza suelta.

## Anatomía: seis triángulos equiláteros

![Anatomía del hexágono pointy-top: 6 triángulos equiláteros, ángulos 60°/120°, apotema y alto](assets/geometria-del-hexagono/hexagono-anatomia.svg)

Si se trazan los segmentos del centro a los 6 vértices, el ángulo central mide `360°/6 = 60°`. Cada triángulo tiene dos lados que son radios (iguales entre sí), así que es isósceles y sus ángulos de la base valen `(180° − 60°)/2 = 60°`: **los tres ángulos son 60°, el triángulo es equilátero**. De ahí salen dos hechos que usa el código:

- **El lado del hexágono mide exactamente el circunradio `R`** (centro a vértice). Por eso el `radius` que recibe `RegularPolygon` en Bevy (docs 005 y 048) es ese `R`: cambiarlo cambia el tamaño real de la loseta, no hay un segundo "lado" que mantener a mano.
- **El ángulo interior es de 120°**: cada vértice del hexágono es la suma de dos ángulos de 60° de triángulos pegados (y en total `6 × 120° = 720°`).

## Ángulos y simetrías

- Ángulos interiores: **120°** cada uno. Ángulo central (centro a dos vértices vecinos): **60°**.
- Girar el hexágono **60°** lo deja idéntico: tiene 6 simetrías de rotación y 6 ejes de reflexión. Es la misma simetría que en coordenadas se manifiesta como «rotar = permutar o cambiar el signo de los ejes `q, r, s`» ([tablero-hexagonal.md](tablero-hexagonal.md), sección «Los tres ejes»).

## Medidas clave (con `R` = circunradio)

| Medida | Fórmula | Deducción rápida | Dónde se ve en el proyecto |
|---|---|---|---|
| Alto | `2·R` | de vértice de arriba al de abajo: `R + R` | la loseta Kenney mide 140 px de alto → `R = 70` (doc 048) |
| Ancho | `√3·R` | dos apotemas: `2·R·cos 30°` | factor `√3` de `a_pixel` (005) |
| Apotema | `√3·R/2` | cateto del triángulo rectángulo de 30-60-90 | desfase de media columna entre filas |
| Perímetro | `6·R` | el lado vale `R` (triángulos equiláteros) | contorno de las losetas vectoriales (GDD 10) |
| Área | `(3√3/2)·R²` | 6 triángulos equiláteros de lado `R` | superficie de influencia, no usada aún |

## La orientación pointy-top

**Pointy-top** = punta arriba: los vértices apuntan a `90° + 60°·k` (arriba, abajo, y cuatro en diagonal) y los lados rectos miran al este y al oeste. Es la orientación que dibuja el polígono `points="0,-15 13,-7.5 13,7.5 0,15 -13,7.5 -13,-7.5"` de los diagramas del repo y la que asume `HexCoord::a_pixel`.

Las consecuencias para el mosaico (centros vecinos a `√3·R`, cada fila baja `1.5·R` y se desfaza `√3·R/2`) ya están explicadas con diagrama en la sección **`a_pixel`: hex → píxel** del [readme de la carpeta](readme.md) y en [a-pixel.svg](assets/readme/a-pixel.svg) — aquí no se redibujan. El `1.5·R` de las filas, por cierto, sale de esta geometría: `R + R·cos 60° = R + R/2`.

## Pointy-top frente a flat-top

![Hexágono pointy-top (cian, el del proyecto) frente a flat-top (gris): ancho y alto intercambiados, escalonado por filas frente a por columnas](assets/geometria-del-hexagono/pointy-vs-flat.svg)

| | **Pointy-top** (este proyecto) | Flat-top |
|---|---|---|
| Hacia arriba | un **vértice** | un **lado plano** |
| Ancho × alto | `√3·R × 2·R` | `2·R × √3·R` |
| Escalonado del mosaico | por **filas**: cada fila baja `1.5·R` y se desfaza `√3·R/2` | por **columnas**: cada columna avanza `1.5·R` y se desfaza `√3·R/2` |
| Vecinos "puros" | Este y Oeste son vecinos directos | Noreste… no: Norte y Sur son vecinos directos |

Por qué pointy-top en Hex Tactics, no una preferencia estética:

1. La fórmula de `a_pixel` del paso 005 está escrita para pointy-top (`x = radio·√3·(q + r/2)`, `y = −radio·1.5·r`).
2. Las losetas del **Kenney Hexagon Pack** miden 120×140 px (`w/h ≈ √3/2`): pointy-top regulares de circunradio 70 px, medido en la doc [048](../../Parte5-imagines/048-INTEGRACION-DE-ASSETS-KENNEY-HEXAGON-PACK.md) y en el [GDD 10](../../gdd/10-arte-y-audio.md). Cambiar de orientación obligaría a re-derivar la fórmula y no encajaría con el arte.
3. La lectura del tablero (filas de batalla, minimapa por filas, doc 044) es natural con filas escalonadas.

## Los números del juego

- `RADIO_HEXAGONO` en los pasos 005–008 vale **15 px**: es el circunradio de los hexágonos provisionales de `RegularPolygon` + `ColorMaterial`.
- En las losetas Kenney (doc 048) el circunradio real es **70 px** (140 px de alto, 120 px de ancho). Pasar de 15 a 70 es escalar `R`: **todo crece proporcionalmente** —el ancho pasa de `15√3 ≈ 26` px a `70√3 ≈ 121` px, que es exactamente el ancho de la loseta—.
- Por eso `a_pixel(radio)` recibe el radio como parámetro (y el test `a_pixel_es_proporcional_al_radio` lo garantiza): el mismo tablero se dibuja a 15 px o a 70 px sin tocar la aritmética.

## Enlaces

- Coordenadas, ejes y distancia: [tablero-hexagonal.md](tablero-hexagonal.md) · invariante: [explicacion_tablero_hexagonal.md](explicacion_tablero_hexagonal.md)
- Proyección a pantalla: sección `a_pixel` del [readme](readme.md) y su [a-pixel.svg](assets/readme/a-pixel.svg)
- Tests que fijan la geometría en píxeles: [Bloque 6 de la batería de hex_grid](../../tests/bateria-tests-hex-grid.md)
- Docs del proyecto: 005 (renderizado), 044 (minimapa), 048 (Kenney Hexagon Pack) y [GDD 10 — arte y audio](../../gdd/10-arte-y-audio.md)
