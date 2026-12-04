# Redondeo cúbico y picking: del píxel del ratón a un `HexCoord` válido

El tablero sabe dibujarse (`a_pixel`, ver [sección homónima del readme](readme.md)), pero el ratón no entrega coordenadas cúbicas: entrega un punto del plano. El problema del *mouse picking* es devolver **la casilla a la que pertenece ese punto** sin romper nunca `q + r + s = 0`. La solución tiene dos mitades: la **inversa algebraica** de `a_pixel` (que devuelve coordenadas con decimales) y el **redondeo cúbico** (que las convierte en un entero válido de forma determinista). Es la base de los pasos [006](../../Parte1-Esqueleto/006-Formula-inversa-y-mouse-picking.md) y [007](../../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md).

![el plano partido en celdas hexagonales: un punto interior, un punto de borde y un punto de vértice](assets/redondeo-cubico-y-picking/plano-partido-en-hexes.svg)

## 1. El plano está partido en hexágonos (celdas de Voronoi)

Cada hexágono del tablero reclama la región del plano cuyos puntos están **más cerca de su centro que del centro de cualquier otro**: la división resultante es el propio mosaico hexagonal. De ahí tres casos para un punto clicado:

| Posición del punto | ¿A cuántas casillas queda a la misma distancia? | Qué debe decidir el código |
|---|---|---|
| Interior de un hex | A ninguna: gana una por goleada | Sin ambigüedad: esa casilla |
| Sobre una arista | A 2 | Cualquiera de las dos es geométricamente correcta; el algoritmo debe elegir **una y siempre la misma** |
| Sobre un vértice | A 3 | Ídem: desempate determinista, nunca error |

Ningún caso debe devolver jamás una coordenada inválida: un `(1, 1, -1)` con suma `1` no es una casilla, es un punto entre tres — y cualquier cálculo posterior (distancia, vecinos) mentiría en silencio.

## 2. Invertir `a_pixel`: coordenadas fraccionarias

`a_pixel` proyecta `(q, r)` a pantalla con dos ecuaciones lineales. Al ser lineales, se despejan a mano — primero la fila (solo depende de `y`), luego la columna:

```text
r_frac = −y / (1.5·R)                 // se despeja de y = −1.5·R·r
q_frac = x / (√3·R) − r_frac / 2      // se despeja de x = √3·R·(q + r/2)
s_frac = −q_frac − r_frac             // relleno: la suma sigue siendo 0... en exactitud
```

![flujo de la inversa: del clic al cubo fraccionado](assets/redondeo-cubico-y-picking/inversa-de-a-pixel.svg)

Con el radio real del juego (`RADIO_HEXAGONO = 50.0`, `src/render_system.rs:16`), el clic del paso 006 en `(75.0, −20.0)` da `r_frac = 0.267`, `q_frac = 0.733`, `s_frac = −1.000`. Son números **reales**, no enteros: una coordenada cúbica "fantasma" que vive entre casillas.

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

## 5. Estado en el repo (2026-12-03)

- `desde_pixel` y `redondeo_cubico` están **escritos en el paso 006 pero aún no implementados** en `src/hex_grid.rs` (el readme de la carpeta lo advierte: «Su inversa —píxel → hex con redondeo cúbico, paso 006— todavía no está implementada»).
- Al implementarlos, la batería de `hex_grid` debería fijar: ida y vuelta `desde_pixel(c.a_pixel(R), R) == c` para todo el disco de radio 3, la coordenada devuelta cumple siempre el invariante, y los valores del paso 006 como casos conocidos.

## Precisión flotante

`r_frac` y `q_frac` salen de divisiones en `f32`: el punto exactamente sobre una arista puede caer un pelo a un lado. No importa para el juego — a un lado u otro hay una casilla válida en ambos casos — pero sí para los tests: no asertes puntos sobre vértices exactos, usa tolerancia o puntos claramente interiores (como en el bloque 6 de [bateria-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md)). El problema hermano — acumular errores redondeando paso a paso — está explicado en [derivaAcumulativa.md](derivaAcumulativa.md): aquí nunca se encadena, cada clic se redondea desde cero.

## Referencias

- Pasos: [006](../../Parte1-Esqueleto/006-Formula-inversa-y-mouse-picking.md) (fórmulas, `desde_pixel`, `detectar_clic_tablero`) y [007](../../Parte1-Esqueleto/007-movimiento-unidades-con-raton.md) (consumo del clic como orden de movimiento).
- Fórmula directa: sección `a_pixel` del [readme de hex_grid](readme.md) y su [a-pixel.svg](assets/readme/a-pixel.svg) — aquí solo se invierte, no se redibuja.
- [cámara y espacios de coordenadas](../ecs/camara-y-espacios-de-coordenadas.md): la otra mitad del picking (ventana → mundo).
- [discos y anillos de rango](discos-y-anillos-de-rango.md): el lado de las reglas que usa la distancia sobre la que este redondeo nunca debe mentir.
- Batería: [bateria-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md) (bloque 6 para `a_pixel`; bloque pendiente para `desde_pixel`).
