# Fórmula inversa y redondeo cúbico: del píxel del ratón a un `HexCoord` válido

El tablero sabe dibujarse (`a_pixel`, ver [sección homónima del readme](readme.md)), pero el ratón no entrega coordenadas cúbicas: entrega un punto del plano. El problema del *mouse picking* es devolver **la casilla a la que pertenece ese punto** sin romper nunca `q + r + s = 0`. La solución tiene dos mitades: la **fórmula inversa** de `a_pixel` (que devuelve coordenadas con decimales, sección 2) y el **redondeo cúbico** (que las convierte en un entero válido de forma determinista, sección 4). Es la base de los pasos [006](../../Parte1-Esqueleto/006-Formula-inversa-y-mouse-picking.md) y [007](../../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md).

![el plano partido en celdas hexagonales: un punto interior, un punto de borde y un punto de vértice](assets/redondeo-cubico-y-picking/plano-partido-en-hexes.svg)

## 1. El plano está partido en hexágonos (celdas de Voronoi)

Cada hexágono del tablero reclama la región del plano cuyos puntos están **más cerca de su centro que del centro de cualquier otro**: la división resultante es el propio mosaico hexagonal. De ahí tres casos para un punto clicado:

| Posición del punto | ¿A cuántas casillas queda a la misma distancia? | Qué debe decidir el código |
|---|---|---|
| Interior de un hex | A ninguna: gana una por goleada | Sin ambigüedad: esa casilla |
| Sobre una arista | A 2 | Cualquiera de las dos es geométricamente correcta; el algoritmo debe elegir **una y siempre la misma** |
| Sobre un vértice | A 3 | Ídem: desempate determinista, nunca error |

Ningún caso debe devolver jamás una coordenada inválida: un `(1, 1, -1)` con suma `1` no es una casilla, es un punto entre tres — y cualquier cálculo posterior (distancia, vecinos) mentiría en silencio.

## 2. La fórmula inversa: despejar `a_pixel` (coordenadas fraccionarias)

`a_pixel` proyecta `(q, r)` a pantalla con dos ecuaciones lineales. Al ser lineales, se despejan a mano — primero la fila (solo depende de `y`), luego la columna:

```text
r_frac = −y / (1.5·R)                 // se despeja de y = −1.5·R·r
q_frac = x / (√3·R) − r_frac / 2      // se despeja de x = √3·R·(q + r/2)
s_frac = −q_frac − r_frac             // relleno: la suma sigue siendo 0... en exactitud
```

![flujo de la inversa: del clic al cubo fraccionado](assets/redondeo-cubico-y-picking/inversa-de-a-pixel.svg)

Con el radio real del juego (`RADIO_HEXAGONO = 50.0`, `src/render_system.rs:16`), el clic del paso 006 en `(75.0, −20.0)` da `r_frac = 0.267`, `q_frac = 0.733`, `s_frac = −1.000`. Son números **reales**, no enteros: una coordenada cúbica "fantasma" que vive entre casillas.

Situado sobre el tablero, ese clic no deja duda: cae dentro de `(1, 0, −1)`, a `23.1` px de su centro frente a `63.5` px de `(0, 1, −1)`, `77.6` px de `(0, 0, 0)` y `77.7` px de `(1, 1, −2)` — cifras comprobadas el 2026-12-05 replicando el algoritmo, y ahora fijadas también por test (bloque 7 de la batería). La fórmula inversa no adivina ninguna casilla —devuelve un punto del plano, y la sección 1 ya dijo qué casilla reclama cada punto.

![el clic (75, -20) sobre el tablero, con sus distancias a los centros cercanos](assets/redondeo-cubico-y-picking/ejemplo-006-en-tablero.svg)

### 2.1 La inversa como matriz: el píxel tiene dos grados de libertad

`a_pixel` es una aplicación lineal del plano axial `(q, r)` al plano de la pantalla, y como tal se escribe con una matriz:

```text
[x]       [ √3·R   √3·R/2 ] [q]
[y]   =   [  0     −3·R/2 ] [r]
```

Su determinante es `√3·R · (−3·R/2) = −(3√3/2)·R²`, **siempre distinto de cero**: la proyección es invertible, así que el despeje de arriba no es un truco algebraico afortunado sino la matriz inversa aplicada a mano, `1/R · [[√3/3, 1/3], [0, −2/3]]`:

```text
q_frac = (√3/3·x + 1/3·y) / R         // la misma línea que x/(√3·R) − r/2, reordenada
r_frac = (−2/3·y) / R                 // idéntica a −y/(1.5·R)
```

Esto deja ver por qué `s_frac` era "relleno": **la pantalla solo tiene dos grados de libertad**. Las coordenadas cúbicas válidas viven en el plano `q + r + s = 0` de `Z³` —que también es bidimensional—, y al proyectarlo, sus vectores base `(1, 0, −1)` y `(0, 1, −1)` caen sobre dos direcciones no paralelas de la pantalla (ese `det ≠ 0` es exactamente esa no-paralealidad). El píxel fija `q` y `r`; `s` **nunca se mide**, se deduce del invariante.

![la inversa como matriz, el determinante y los dos vectores base sobre el tablero](assets/redondeo-cubico-y-picking/inversa-como-matriz.svg)

### 2.2 La misma fórmula en otras convenciones (Red Blob Games)

La referencia clásica, [Red Blob Games — *Pixel to Hex*](https://www.redblobgames.com/grids/hexagons/#pixel-to-hex), escribe la inversa con la matriz `[[√3/3, −1/3], [0, 2/3]]`, o sea `q = (√3/3·x − 1/3·y)/size` y `r = (2/3·y)/size`. **Es la misma inversa**: su eje `y` crece hacia abajo y el de Bevy hacia arriba, y ese cambio de signo es toda la diferencia. Comprobado con el clic del 006 y `R = 50`:

```text
nuestra fórmula:  q = (0.577·75 + 0.333·(−20)) / 50 = (43.30 − 6.67) / 50 = 0.733
                  r = (−0.667·(−20)) / 50 = 13.33 / 50                    = 0.267
```

Son los mismos `0.733` y `0.267` del paso 006. Conviene tenerlo presente al buscar ejemplos fuera: si se copia la fórmula de otra guía sin ajustar el signo de `y`, el picking solo acierta en la fila `y = 0` (donde el término con `y` no aporta nada) y falla cada vez que el clic está por encima o por debajo de esa fila — un bug que parece "elige el hex equivocado" y en realidad es un eje espejo.

Queda un hueco entre el píxel del ratón y este despeje: el ratón mide desde la esquina superior izquierda de la ventana, y `a_pixel` proyecta desde el centro del mundo. Ese puente (`viewport_to_world_2d` y la cámara que falta) es la otra cara del paso 006 y se trata aparte en [cámara y espacios de coordenadas](../ecs/camara-y-espacios-de-coordenadas.md).

## 3. Por qué redondear cada eje por separado rompe el invariante

El tentador `HexCoord::new(x.round(), y.round())` fallará tarde y en silencio: cada eje redondeado de forma independiente ignora a los demás, y la suma deja de ser cero.

![redondeo independiente (suma 1, inválido) frente a cube_round (suma 0)](assets/redondeo-cubico-y-picking/redondeo-independiente-vs-cubico.svg)

Ejemplo real: el punto de pantalla `(77.5, −41.3)` con `R = 50` produce `(q=0.62, r=0.55, s=−1.17)`. Redondeando suelto: `(1, 1, −1)` → suma `1`. Esa coordenada **no existe**: ninguna casilla es; las cercanas candidatas son `(1,0,−1)` y `(0,1,−1)`.

## 4. El algoritmo: `cube_round` corrige el eje que más se desvió

El redondeo cúbico estándar ([paso 006, Paso 2](../../Parte1-Esqueleto/006-Formula-inversa-y-mouse-picking.md)) arregla el problema en tres pasos:

1. Redondear los tres ejes sueltos: `rq, rr, rs`.
2. Medir la desviación de cada uno: `error_q = |rq − q_frac|`, y análogas.
3. El eje con **mayor error** es el que mintió más al redondear: se descarta su valor entero y se **recalcula desde los otros dos** forzando la suma (`rq = −rr − rs`, o la componente que toque).

Funciona porque los dos ejes con menos error son los que el punto "quiere" de verdad: corregir el tercero es quedarse con el centro más cercano. Es equivalente a elegir la casilla ganadora de la sección 1, incluido el desempate: en el vértice exacto `(0.5, 0.5, −1.0)` tres casillas empatan geométricamente y el orden del `if` decide cuál, siempre la misma.

El ejemplo del paso 006 — clic `(75.0, −20.0)` → `(1, 0, −1)` — es un empate encubierto (`error_q = error_r = 0.267`): el `if` del documento cae al brazo `error_r > error_s` y "corrige" `r` con el valor que ya tenía. Lección: **con empates, ningún brazo debe poder romper la suma**; los tres son seguros porque todos recalculan una componente desde las otras dos.

![las tres fracciones, los tres enteros, los errores y el brazo del if que elige el empate](assets/redondeo-cubico-y-picking/despeje-paso-a-paso-006.svg)

## 5. Ida y vuelta: la propiedad que sostendrá la batería

![los 19 centros vuelven a su casilla; cerca de un vértice deciden los empates](assets/redondeo-cubico-y-picking/ida-y-vuelta-a-pixel.svg)

Proyectar y aplicar la inversa devuelve la misma casilla: `desde_pixel(c.a_pixel(R), R) == c` para las 19 del disco de radio 2 (y para cualquier `c`). La figura usa radio 2 por legibilidad; la batería barre el disco de radio 3 —37 casillas— y además repite el barrido con radio 50 y con radio 15, como se ve en [pixel-ida-y-vuelta-disco-radio-3.svg](../../tests/bateria-tests/pixel-ida-y-vuelta-disco-radio-3.svg). No es una comprobación trivial: entre dos centros hay zonas donde los tres redondeos se desvían a la vez, y es el brazo de corrección el que devuelve el entero correcto — la sección 3 ya mostró un punto donde el redondeo suelto se sale del plano.

Lo interesante no son los centros sino **las esquinas**. En el vértice común a `(0, 0, −0)`, `(1, 0, −1)` y `(1, −1, 0)` las tres casillas empatan: un vértice está a exactamente un circunradio del centro de cada una. A solo 1 px de ese vértice, en la dirección de cualquier centro, esa casilla ya gana por goleada y `cube_round` cae de su lado. Justo encima del vértice, en cambio, el resultado lo decide el orden del `if`, no la geometría: es determinista pero **no canónico**, así que los tests no deben afirmar sobre vértices exactos (ver «Precisión flotante»).

Y es justo la propiedad que ya está fijada por test: ver el **bloque 7** de [bateria-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md), con una figura por test.

## 6. Estado en el repo (2026-12-08)

- `desde_pixel` y `redondeo_cubico` **están implementadas** en `src/hex_grid.rs` (escritas en el paso 006, con doc comment desde la sesión 030). `redondeo_cubico` es privada del módulo; se prueba desde el propio módulo de tests del archivo, que ve los detalles internos.
- La batería fija ocho casos: los valores del paso 006, la ida y vuelta en el disco de radio 3 con dos radios, el invariante `q + r + s = 0` en un barrido de 1936 puntos (más el acotado de componentes), la casilla más cercana por fuerza bruta, el eje de mayor error del redondeo cúbico, dos empates de redondeo, el signo de `y` y el vértice común a tres casillas.
- Lo que **no** cubre la matemática: el puente ventana → mundo. Ese tramo ya está implementado en `render_system::detectar_clic_tablero` (`viewport_to_world_2d`) y testado headless con cámara y ventana de mentira en el bloque 3 de la [batería de `render_system`](../../tests/bateria-tests-render-system.md); y desde el plan 041 la app real tiene su `Camera2d` y sus dos fichas (`configurar_escena`), así que **el picking ya corre en la ventana del juego** (clic → orden → movimiento probado en vivo). El zoom/paneo del paso 024 sigue pendiente.

## Precisión flotante

`r_frac` y `q_frac` salen de divisiones en `f32`: el punto exactamente sobre una arista puede caer un pelo a un lado. No importa para el juego — a un lado u otro hay una casilla válida en ambos casos — pero sí para los tests: no asertes puntos sobre vértices exactos, usa tolerancia o puntos claramente interiores (como en el bloque 6 de [bateria-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md)). El problema hermano — acumular errores redondeando paso a paso — está explicado en [derivaAcumulativa.md](derivaAcumulativa.md): aquí nunca se encadena, cada clic se redondea desde cero.

## Referencias

- Pasos: [006](../../Parte1-Esqueleto/006-Formula-inversa-y-mouse-picking.md) (fórmulas, `desde_pixel`, `detectar_clic_tablero`) y [007](../../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md) (consumo del clic como orden de movimiento).
- Fórmula directa: sección `a_pixel` del [readme de hex_grid](readme.md) y su [a-pixel.svg](assets/readme/a-pixel.svg) — aquí solo se invierte, no se redibuja.
- Geometría de los factores `√3` y `3/2` (por qué la matriz tiene esa forma): [geometria-del-hexagono.md](geometria-del-hexagono.md).
- Referencia externa de la inversa y de `cube_round`: [Red Blob Games — *Pixel to Hex* y *Rounding to nearest hex*](https://www.redblobgames.com/grids/hexagons/#pixel-to-hex); el paso 006 sigue ese algoritmo, con el signo de `y` adaptado a Bevy (sección 2.2).
- [cámara y espacios de coordenadas](../ecs/camara-y-espacios-de-coordenadas.md): la otra mitad del picking (ventana → mundo).
- [discos y anillos de rango](discos-y-anillos-de-rango.md): el lado de las reglas que usa la distancia sobre la que este redondeo nunca debe mentir.
- Batería: [bateria-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md) (bloque 6 para `a_pixel`, bloque 7 para `desde_pixel` y `redondeo_cubico`, con una figura por test).
