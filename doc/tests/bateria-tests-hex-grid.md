# Batería de tests de `hex_grid.rs`

Explicación de los 37 tests unitarios del módulo `hex_grid::tests` (en `src/hex_grid.rs`). Cubren la aritmética de coordenadas cúbicas —la base matemática sobre la que se apoyan movimiento, distancias de ataque y el tablero—, la proyección hex → píxel `a_pixel`, que coloca cada casilla en pantalla, **su inversa píxel → hex** (`desde_pixel` + `redondeo_cubico`), que devuelve la casilla pulsada, y el **disco de rango** `obtener_casillas_en_rango` (paso 013), que fija las casillas alcanzables sin la propia.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test hex_grid::tests              # toda la batería
cargo test hex_grid::tests::nombre      # un test concreto
cargo test hex_grid::tests::desde_pixel # el filtro acepta prefijo: son 5 de los 8 del bloque 7
cargo test hex_grid::tests::rango        # el mismo filtro coge los 6 del bloque 8 (disco de rango)
```

## Decisiones de diseño

- **Tests inline (`#[cfg(test)] mod tests` dentro del archivo)**: `hex_tactics` es un crate binario y Rust no permite tests de integración (`tests/`) contra un binario. Además, así los tests ven la constante privada `VECINOS_DIRECCIONALES` **y la función privada `redondeo_cubico`**, que también se testea en directo (bloque 7): hay entradas de empate que no son alcanzables de forma determinista llamando solo a `desde_pixel`.
- **Sin dependencias de test** (ni `proptest` ni dev-deps): las propiedades se verifican con rejillas deterministas (`-5..=5`, o el barrido de píxeles con paso 7), que son reproducibles y suficientes para enteros pequeños.
- **Se fijan comportamientos por contrato de test**: por ejemplo, la normalización `% 6` de `obtener_vecino` queda escrita como test, no como comentario. Si alguien la cambia, el test lo grita.
- Los campos `q, r, s` son `pub` (los docs de los pasos los usan), así que el invariante `q + r + s = 0` se defiende **por convención + tests**, no por visibilidad.
- **Los `f32` de `a_pixel` se comparan con tolerancia `1e-3`** (helper `casi_iguales`): la fórmula y los literales `15.0 * raiz3` comparten el mismo redondeo de `3.0f32.sqrt()`, pero el margen evita tests frágiles ante refactorings. En el test de vecino más cercano la tolerancia va además de propósito: un punto caído exactamente sobre una arista tiene dos centros a la misma distancia, y ahí «más cerca» deja de estar definido.

## Bloque 1 — Invariante cúbico (`q + r + s = 0`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `constructor_calcula_s_y_preserva_q_r` | `new(2, -1)` da `s = -1` y no toca `q`/`r` | El constructor es el único generador "seguro" de coordenadas; si calculara mal `s`, todo lo demás se corrompe. | | [hex-constructor_calcula_s_y_preserva_q_r.svg](bateria-tests/hex-constructor_calcula_s_y_preserva_q_r.svg) |
| `invariante_se_mantiene_en_rejilla` | Para `q, r ∈ -5..=5`, la suma de las 3 componentes es 0 | Barrido con negativos y ceros incluidos: cualquier desvío del invariante rompe distancias y vecinos. | | [hex-invariante_se_mantiene_en_rejilla.svg](bateria-tests/hex-invariante_se_mantiene_en_rejilla.svg) |

> Lo ilustra visualmente [coordenadas-cubicas.svg](../conceptos/hex_grid/assets/coordenadas-cubicas.svg) (origen + 6 vecinos con sus 3 componentes).

![constructor_calcula_s_y_preserva_q_r](bateria-tests/hex-constructor_calcula_s_y_preserva_q_r.svg)

*`constructor_calcula_s_y_preserva_q_r`: `new(2, -1)` da `s = -1` y no toca `q`/`r`.*

![invariante_se_mantiene_en_rejilla](bateria-tests/hex-invariante_se_mantiene_en_rejilla.svg)

*`invariante_se_mantiene_en_rejilla`: Para `q, r ∈ -5..=5`, la suma de las 3 componentes es 0.*


## Bloque 2 — Distancia (`distancia_a`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `distancia_a_mismo_punto_es_cero` | `a → a` = 0 | Caso base; evita falsos "hay algo al alcance". | | [hex-distancia_a_mismo_punto_es_cero.svg](bateria-tests/hex-distancia_a_mismo_punto_es_cero.svg) |
| `distancia_a_es_simetrica` | `a→b == b→a` en varios pares | Si la métrica no fuese simétrica, el rango de ataque de una unidad no coincidiría con el del objetivo. | | [hex-distancia_a_es_simetrica.svg](bateria-tests/hex-distancia_a_es_simetrica.svg) |
| `distancia_a_valores_conocidos` | `(0,0)→(2,-1)` = 2, `(0,0)→(5,-5)` = 5, `(0,0)→(-3,5)` = 5 | Valores esperados calculados a mano: detecta errores de fórmula (p. ej. sumar en vez de tomar el máximo). | | [distancia-valores-conocidos.svg](bateria-tests/distancia-valores-conocidos.svg) |
| `distancia_a_los_seis_vecinos_es_uno` | Cada vecino inmediato está a distancia 1 | Une el concepto "vecino" con el de "distancia": si la tabla de direcciones y la fórmula se contradicen, salta aquí. | | [distancia-seis-vecinos-es-uno.svg](bateria-tests/distancia-seis-vecinos-es-uno.svg) |
| `distancia_a_cumple_la_desigualdad_triangular` | `d(a,c) ≤ d(a,b) + d(b,c)` agotado sobre **todos** los tríos del disco de radio 2 (19³ = 6859 combinaciones, helper `disco_cubico`) | Garantiza que es una métrica real; el futuro pathfinding A* y los anillos de rango asumen esta propiedad. Desde la revisión del plan 034 el barrido es exhaustivo, no dos tríos sueltos. | | [desigualdad-triangular.svg](bateria-tests/desigualdad-triangular.svg) |

![Distancia cúbica = máximo de las diferencias: (0,0,0) → (2,-1,-1) en 2 pasos](bateria-tests/distancia-por-maximo.svg)

*El diagrama muestra por qué el `max(dq, dr, ds)` da el mínimo de pasos: el eje más desplazado marca la cota inferior y siempre existe una ruta que lo agota sin retroceder en los demás.*

![Valores conocidos del test: (2,-1,-1) = 2, (5,-5,0) = 5, (-3,5,2) = 5](bateria-tests/distancia-valores-conocidos.svg)

*Los tres destinos que assertion el test `distancia_a_valores_conocidos` sobre una rejilla común: cada casilla intermedia dibujada es un paso de hexágono, y el número de tramos coincide con el máximo calculado.*

![Los 6 vecinos inmediatos forman el anillo de radio 1](bateria-tests/distancia-seis-vecinos-es-uno.svg)

*El test `distancia_a_los_seis_vecinos_es_uno` recorre las direcciones 0–5 y afirma que cada vecino está a distancia exactamente 1: los seis vecinos son, por definición, el anillo de radio 1 del origen.*

![Desigualdad triangular: ruta directa A→C (4 pasos) vs parada en B (2+3)](bateria-tests/desigualdad-triangular.svg)

*Ilustración genérica de la desigualdad: la ruta directa cúbica A(0,0,0)→C(4,-4,0) cuesta 4 pasos, y el rodeo por B(2,-1,-1) cuesta 2+3 = 5. Parar nunca acorta — por eso `distancia_a` es una métrica y servirá como heurística del A* (doc 020). Desde el plan 034 el test `distancia_a_cumple_la_desigualdad_triangular` no usa un trío fijo: agota los 6859 tríos del disco de radio 2; la figura queda como ejemplo visual.*

![distancia_a_mismo_punto_es_cero](bateria-tests/hex-distancia_a_mismo_punto_es_cero.svg)

*`distancia_a_mismo_punto_es_cero`: `a → a` = 0.*

![distancia_a_es_simetrica](bateria-tests/hex-distancia_a_es_simetrica.svg)

*`distancia_a_es_simetrica`: `a→b == b→a` en varios pares.*


## Bloque 3 — Vecinos (`obtener_vecino` / `obtener_todos_los_vecinos`)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `obtener_vecino_devuelve_seis_casillas_distintas` | Las direcciones 0–5 dan 6 casillas distintas, todas válidas | Un vector duplicado en `VECINOS_DIRECCIONALES` haría que dos comandos de movimiento fueran a la misma casilla. | | [vecinos-seis-casillas-distintas.svg](bateria-tests/vecinos-seis-casillas-distintas.svg) |
| `obtener_vecino_ida_y_vuelta` | `d` y luego `d+3` vuelve al origen (0↔3, 1↔4, 2↔5) | Comprueba que cada dirección tiene su opuesta exacta — esencial para contraataques, flanqueo y retrocesos. | | [vecino-ida-y-vuelta-tres-iteraciones.svg](bateria-tests/vecino-ida-y-vuelta-tres-iteraciones.svg) |
| `obtener_vecino_seis_pasos_seguidos` | 6 pasos en la misma dirección alejan exactamente 6 | Detecta deriva acumulada en la aritmética de desplazamientos. | | [direcciones-opuestas-d-y-d3.svg](bateria-tests/direcciones-opuestas-d-y-d3.svg) |
| `obtener_vecino_envuelve_la_direccion` | `obtener_vecino(6) == obtener_vecino(0)` y `(7) == (1)` | Fija por contrato la normalización `% 6`. Si se decide que direcciones inválidas deberían panicar, este test es el que hay que cambiar a propósito. | | [vecino-envuelve-la-direccion.svg](bateria-tests/vecino-envuelve-la-direccion.svg) |
| `obtener_todos_los_vecinos_son_los_seis_adyacentes` | Devuelve exactamente 6 casillas, coincidentes con `obtener_vecino(d)`, a distancia 1 e invariantes válidas | `obtener_todos_los_vecinos` es el acceso usado por flanqueo (004) e IA (023); el test fija que recorre las 6 direcciones completas y en orden. | | [hex-obtener_todos_los_vecinos_son_los_seis_adyacentes.svg](bateria-tests/hex-obtener_todos_los_vecinos_son_los_seis_adyacentes.svg) |
| `obtener_todos_los_vecinos_excluye_el_origen` | La casilla central no aparece entre los vecinos | Distingue "anillo de radio 1" de "disco de radio ≤1": los radios de ataque (013) y el flanqueo no deben contar la propia casilla. | | [hex-obtener_todos_los_vecinos_excluye_el_origen.svg](bateria-tests/hex-obtener_todos_los_vecinos_excluye_el_origen.svg) |

![Los 6 resultados de obtener_vecino(d) sobre el origen (1,1,-2) son casillas distintas](bateria-tests/vecinos-seis-casillas-distintas.svg)

*Con el origen real del test, `(1,1,-2)`: cada hexágono verde muestra la dirección usada y las coordenadas del resultado. El test verifica que los 6 son distintos entre sí comparando los 15 pares, y que cada uno respeta el invariante cúbico.*

![Las 3 iteraciones del test: d=0/3, d=1/4 y d=2/5 vuelven al origen](bateria-tests/vecino-ida-y-vuelta-tres-iteraciones.svg)

*El test usa el origen `(-2,5,-3)` y el bucle `for d in 0..3`: cada fila es una iteración completa, con la casilla intermedia exacta que pisa (`-1,5,-4`, `-1,4,-3`, `-2,4,-2`) y el regreso al origen que comprueba el `assert_eq!`. El bucle cubre las tres parejas opuestas (0↔3, 1↔4, 2↔5) sin repetirlas.*

![Direcciones 0-5, pareja opuesta d/d+3 y 6 pasos en línea recta](bateria-tests/direcciones-opuestas-d-y-d3.svg)

*El hexágono verde (`d = 1`) y el naranja (`d + 3 = 4`) son opuestos exactos: la fila inferior muestra los 6 saltos seguidos por la dirección 0, que alejan exactamente 6 casillas.*

![Wrap-around: los índices 6 y 7 se normalizan a 0 y 1 y caen en la misma casilla](bateria-tests/vecino-envuelve-la-direccion.svg)

*El contrato del último assert del bloque: con el origen real del test `(3,-1,-2)`, `obtener_vecino(6)` y `obtener_vecino(0)` llegan a `(4,-1,-3)`, y `obtener_vecino(7)` y `obtener_vecino(1)` llegan a `(4,-2,-2)`. Si algún día se decide que un índice fuera de 0–5 debería panicar en vez de envolver, este diagrama y su test son los que cambian.*

> Los dos tests de `obtener_todos_los_vecinos` cubren el mismo anillo de 6 casillas que ilustra [vecinos-seis-casillas-distintas.svg](bateria-tests/vecinos-seis-casillas-distintas.svg) (arriba) y [coordenadas-cubicas.svg](../conceptos/hex_grid/assets/coordenadas-cubicas.svg): la diferencia es que la nueva función devuelve los 6 de golpe como `Vec` en orden direccional, en lugar de pedirlos dirección a dirección.

![obtener_todos_los_vecinos_son_los_seis_adyacentes](bateria-tests/hex-obtener_todos_los_vecinos_son_los_seis_adyacentes.svg)

*`obtener_todos_los_vecinos_son_los_seis_adyacentes`: Devuelve exactamente 6 casillas, coincidentes con `obtener_vecino(d)`, a distancia 1 e invariantes válidas.*

![obtener_todos_los_vecinos_excluye_el_origen](bateria-tests/hex-obtener_todos_los_vecinos_excluye_el_origen.svg)

*`obtener_todos_los_vecinos_excluye_el_origen`: La casilla central no aparece entre los vecinos.*


## Bloque 4 — Operador `+` y coherencia de la tabla

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `suma_elemento_neutro` | `c + (0,0,0) == c` | El operador delega en aritmética por componente; el neutro es su caso trivial. | | [hex-suma_elemento_neutro.svg](bateria-tests/hex-suma_elemento_neutro.svg) |
| `vecinos_direccionales_suman_cero` | **Los 6 vectores suman `(0,0,0)`** entre sí, y cada uno cumple él mismo `q+r+s = 0` y es distancia 1 desde el origen | La tabla de direcciones es dato, no código: un error tipográfico en un signo pasa desapercibido sin este test. La suma total a cero es la propiedad que promete el nombre (reforzada en la revisión del plan 034). | | [vecinos-direccionales-suman-cero.svg](bateria-tests/vecinos-direccionales-suman-cero.svg) |
| `suma_de_vector_direccion_mantiene_invariante` | Coord válida + vector de dirección = coord válida (rejilla `-3..=3` × 6 direcciones) | `obtener_vecino` delega en `+`; esta propiedad es la que hace segura la composición de movimientos. | | [hex-suma_de_vector_direccion_mantiene_invariante.svg](bateria-tests/hex-suma_de_vector_direccion_mantiene_invariante.svg) |

> Lo ilustra visualmente [coordenadas-cubicas.svg](../conceptos/hex_grid/assets/coordenadas-cubicas.svg) (los 6 vectores de dirección como desplazamientos desde el origen).

![Los 6 vectores de VECINOS_DIRECCIONALES, cada uno con q+r+s = 0 y a distancia 1](bateria-tests/vecinos-direccionales-suman-cero.svg)

*El test `vecinos_direccionales_suman_cero` arranca en `(0,0,0)`, así que `obtener_vecino(d)` devuelve el propio vector de la tabla: los componentes van en los colores de los ejes (q rojo, r verde, s azul) y el `= 0 ✓` verde es el invariante; cada trazo cyan de un paso es la comprobación de distancia 1. Además el test acumula los 6 vectores y afirma que la suma total es `(0,0,0)` (plan 034).*

![suma_elemento_neutro](bateria-tests/hex-suma_elemento_neutro.svg)

*`suma_elemento_neutro`: `c + (0,0,0) == c`.*

![suma_de_vector_direccion_mantiene_invariante](bateria-tests/hex-suma_de_vector_direccion_mantiene_invariante.svg)

*`suma_de_vector_direccion_mantiene_invariante`: Coord válida + vector de dirección = coord válida (rejilla `-3..=3` × 6 direcciones).*


## Bloque 5 — Integración con `HashMap`

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `coordenadas_iguales_funcionan_como_clave_de_hashmap` | Dos `HexCoord` iguales creadas aparte son la misma clave (`insert` + `contains_key`) | `TableroTactico` indexa casillas por coordenada; si `Hash`/`Eq` (derivados) se rompieran al cambiar los campos, el tablero perdería casillas. | | [coordenada-como-clave-hashmap.svg](bateria-tests/coordenada-como-clave-hashmap.svg) |

![Dos coordenadas creadas por separado coinciden como clave del HashMap](bateria-tests/coordenada-como-clave-hashmap.svg)

## Bloque 6 — Proyección hex → píxel (`a_pixel`)

`a_pixel(radio)` traduce la coordenada cúbica al centro de la casilla en pantalla: `x = radio·√3·(q + r/2)`, `y = −radio·1.5·r` (fórmula del paso 005). Es el único puente entre la aritmética del tablero y el motor gráfico, y hasta 2026-11-30 era el único método público del módulo sin tests.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `a_pixel_origen_es_cero` | `(0,0,0)` se proyecta en `(0, 0)` para cualquier radio (1, 15, 70) | El origen cúbico es el centro de la pantalla; si desplazara todo, la cámara y el minimapa (044) mentirían. | | [hex-a_pixel_origen_es_cero.svg](bateria-tests/hex-a_pixel_origen_es_cero.svg) |
| `a_pixel_valores_conocidos_en_ejes` | Con radio 15: `(1,0,-1)` → `(25.98, 0)` y `(0,-1,1)` → `(-12.99, 22.5)` | Valores calculados a mano: fijan el factor `√3`, el factor `1.5` y los signos. Un signo cambiado invertiría el tablero entero. | | [pixel-valores-conocidos-ejes.svg](bateria-tests/pixel-valores-conocidos-ejes.svg) |
| `a_pixel_es_proporcional_al_radio` | `a_pixel(2R) = 2·a_pixel(R)` componente a componente en la rejilla `-3..=3` | El radio es el "zoom" del tablero (losetas Kenney de circunradio 70 px, doc 048): la proyección no puede introducir términos no lineales. | | [hex-a_pixel_es_proporcional_al_radio.svg](bateria-tests/hex-a_pixel_es_proporcional_al_radio.svg) |
| `a_pixel_seis_vecinos_a_la_distancia_correcta` | Los 6 vecinos del origen caen a distancia euclídea `√3·radio` del centro | Une la tabla `VECINOS_DIRECCIONALES` con la fórmula: es la versión en píxeles de `distancia_a_los_seis_vecinos_es_uno`. Si los hexágonos dibujados se solaparan o dejaran huecos, salta aquí. | | [hex-a_pixel_seis_vecinos_a_la_distancia_correcta.svg](bateria-tests/hex-a_pixel_seis_vecinos_a_la_distancia_correcta.svg) |
| `a_pixel_es_lineal_con_la_suma` | `a.a_pixel(R) + b.a_pixel(R) == (a + b).a_pixel(R)` | Autoriza a sumar desplazamientos cúbicos y proyectar al final: lo que hacen la previsualización de rutas (021) y el minimapa (044). | | [hex-a_pixel_es_lineal_con_la_suma.svg](bateria-tests/hex-a_pixel_es_lineal_con_la_suma.svg) |
| `a_pixel_signo_y_invertido` | Subir `r` baja `y`; subir `q` mueve en `+X` | El signo `−` de la fórmula existe porque el eje Y de Bevy apunta arriba. Sin este test, un tablero boca abajo pasaría desapercibido hasta ver la ventana. | | [hex-a_pixel_signo_y_invertido.svg](bateria-tests/hex-a_pixel_signo_y_invertido.svg) |

![Los 6 vecinos proyectados caen sobre el círculo de radio √3·R](bateria-tests/pixel-proyeccion-origen-vecinos.svg)

*Con radio 22, los centros de los 6 vecinos proyectados caen exactamente sobre el círculo punteado de `√3·R = 38.1 px`: en un hexágono pointy-top regular, el segmento entre dos centros vecinos mide siempre `√3·R`. El test (que usa radio 15) mide esa distancia euclídea para cada dirección 0–5.*

![Los dos destinos del test de ejes, con guías de desfase y altura de fila](bateria-tests/pixel-valores-conocidos-ejes.svg)

*El test assertion dos puntos calculados a mano: `(1,0,-1)`, a lo largo del eje q, da `(√3·R, 0)`; `(0,-1,1)` baja una fila —desfase `−√3·R/2` por el término `r/2` y altura `+1.5·R`— y su `y` sale positiva porque el signo `−` de la fórmula invierte el eje r respecto al eje Y de Bevy.*

> De dónde salen los factores `√3` y `1.5` lo ilustra la geometría del hexágono en [a-pixel.svg](../conceptos/hex_grid/assets/readme/a-pixel.svg) (readme de conceptos) y la fórmula general está en [tablero-hexagonal.md](../conceptos/hex_grid/tablero-hexagonal.md) — aquí solo se fija por test lo que hace el código.

![a_pixel_origen_es_cero](bateria-tests/hex-a_pixel_origen_es_cero.svg)

*`a_pixel_origen_es_cero`: `(0,0,0)` se proyecta en `(0, 0)` para cualquier radio (1, 15, 70).*

![a_pixel_es_proporcional_al_radio](bateria-tests/hex-a_pixel_es_proporcional_al_radio.svg)

*`a_pixel_es_proporcional_al_radio`: `a_pixel(2R) = 2·a_pixel(R)` componente a componente en la rejilla `-3..=3`.*

![a_pixel_seis_vecinos_a_la_distancia_correcta](bateria-tests/hex-a_pixel_seis_vecinos_a_la_distancia_correcta.svg)

*`a_pixel_seis_vecinos_a_la_distancia_correcta`: Los 6 vecinos del origen caen a distancia euclídea `√3·radio` del centro.*

![a_pixel_es_lineal_con_la_suma](bateria-tests/hex-a_pixel_es_lineal_con_la_suma.svg)

*`a_pixel_es_lineal_con_la_suma`: `a.a_pixel(R) + b.a_pixel(R) == (a + b).a_pixel(R)`.*

![a_pixel_signo_y_invertido](bateria-tests/hex-a_pixel_signo_y_invertido.svg)

*`a_pixel_signo_y_invertido`: Subir `r` baja `y`; subir `q` mueve en `+X`.*


## Bloque 7 — Píxel → hex (`desde_pixel` / `redondeo_cubico`)

`desde_pixel(pixel, radio)` es la **inversa** de `a_pixel`: recibe un punto del plano y devuelve la casilla cuyo centro está más cerca, corrigiendo el redondeo para no romper nunca `q + r + s = 0` (paso 006). Es la mitad matemática del *mouse picking*; la otra mitad —convertir el clic de la ventana a coordenadas de mundo con `viewport_to_world_2d`— ya existe en `render_system::detectar_clic_tablero` y se testea en la [batería de `render_system`](bateria-tests-render-system.md) (bloque 3).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `desde_pixel_valores_del_paso_006` | El clic `(75, −20)` con radio 50 devuelve `(1, 0, −1)`; el centro exacto de `(0,1,-1)` vuelve a sí mismo; el origen al origen | Fija el ejemplo numérico de la doc 006. Es el «caso de la pizarra»: si alguien toca el despeje, aquí se cae antes de discutir geometría. | | [pixel-valor-clic-006.svg](bateria-tests/pixel-valor-clic-006.svg) |
| `desde_pixel_ida_y_vuelta_en_disco_radio_3` | `desde_pixel(c.a_pixel(R), R) == c` en las 37 casillas con `max(|q|,|r|,|s|) ≤ 3`, con radio **50 y 15** | Es la propiedad que anunciaba la batería al hablar de la inversa. Que funcione con dos radios demuestra que el radio es solo zoom y que ninguna fórmula depende de él. | | [pixel-ida-y-vuelta-disco-radio-3.svg](bateria-tests/pixel-ida-y-vuelta-disco-radio-3.svg) |
| `desde_pixel_devuelve_siempre_coordenada_valida` | En 1936 puntos del cuadrado `[-150, 150]` (paso 7), la suma de las tres componentes vale 0 y ninguna componente pasa de 3 | El invariante no puede romperse ni cerca de aristas y vértices. El acotado de las componentes caza un despeje mal escrito, que daría casillas disparatadas. | | [pixel-barrido-invariante-siempre-valido.svg](bateria-tests/pixel-barrido-invariante-siempre-valido.svg) |
| `desde_pixel_devuelve_la_casilla_mas_cercana` | En los mismos puntos, ningún centro del disco de radio 2 alrededor de la ganadora está más cerca (con tolerancia) | Es la **definición** de picking, comprobada por fuerza bruta contra la fórmula: convierte la teoría de celdas de Voronoi en una aserción ejecutable. | | [pixel-barrido-la-casilla-mas-cercana.svg](bateria-tests/pixel-barrido-la-casilla-mas-cercana.svg) |
| `redondeo_cubico_corrige_el_eje_de_mayor_error` | Llamando a la privada con `(0.62, 0.55, −1.17)` sale `(1, 0, −1)` y suma 0 | Ese punto es justo donde redondear los ejes por separado produciría `(1, 1, −1)` — suma 1, una casilla **inexistente**. Testea el motivo de existir de la función. | | [pixel-redondeo-cubico-eje-mayor-error.svg](bateria-tests/pixel-redondeo-cubico-eje-mayor-error.svg) |
| `redondeo_cubico_preserva_el_invariante_con_empates` | Con dos entradas de doble empate: la suma sigue siendo 0 y la misma entrada repetida da el mismo resultado | Sobre un vértice las tres casillas empatan. El test **no** afirma cuál gana (eso lo decide el orden del `if`, no la geometría), solo que el desempate es determinista y legal. | | [pixel-redondeo-cubico-empates.svg](bateria-tests/pixel-redondeo-cubico-empates.svg) |
| `desde_pixel_respeta_el_signo_de_y` | `(0, 60)` → `(0, −1, 1)` y `(0, −60)` → `(0, 1, −1)`: espejo exacto | Copiar la fórmula de Red Blob Games sin ajustar el signo de `y` invierte el picking vertical y solo acierta en la fila `y = 0`. Es el bug de espejo documentado en [conceptos §2.2](../conceptos/hex_grid/redondeo-cubico-y-picking.md). | | [pixel-signo-y-espejo.svg](bateria-tests/pixel-signo-y-espejo.svg) |
| `desde_pixel_es_determinista_en_un_vertice` | Tres sondas a 8 px del vértice `(43.30, 25.0)` caen cada una en su casilla; sobre el vértice exacto el resultado está en el trío y se repite igual | La esquina común a 3 casillas es el caso límite del ratón. Aquí se verifica que el picking no «salta» de casilla entre dos clics casi idénticos. | | [pixel-vertice-empate-determinista.svg](bateria-tests/pixel-vertice-empate-determinista.svg) |

Una figura por test, en el orden de la tabla. Cada una dibuja **la aserción** (los valores que se comparan y su ✓); la teoría detrás queda en [fórmula inversa y redondeo cúbico](../conceptos/hex_grid/redondeo-cubico-y-picking.md).

![Los tres puntos que afirma el test del paso 006](bateria-tests/pixel-valor-clic-006.svg)

*`desde_pixel_valores_del_paso_006`: el clic `(75, −20)` (punto ámbar, escalado a 0.30 del mundo) cae en `(1, 0, −1)`, resaltada en cian; el centro exacto de `(0,1,-1)` —círculo verde— vuelve a sí mismo, y el origen al origen.*

![Ida y vuelta en el disco de radio 3](bateria-tests/pixel-ida-y-vuelta-disco-radio-3.svg)

*`desde_pixel_ida_y_vuelta_en_disco_radio_3` recorre las 37 casillas del disco (los puntos verdes marcan que `desde_pixel` devolvió la misma casilla de salida) y repite el barrido con radio 50 y radio 15: la rejilla se escala, la respuesta no se mueve.*

![El barrido de puntos y el invariante en cada uno](bateria-tests/pixel-barrido-invariante-siempre-valido.svg)

*`desde_pixel_devuelve_siempre_coordenada_valida`: cada punto sondeado (azul) se pinta dentro de la casilla que devuelve la fórmula. La aserción es doble: `q + r + s == 0` y ninguna componente pasa de 3 — el acotado es lo que caza un despeje mal escrito, que daría casillas disparatadas.*

![Los cuatro centros que compiten por el punto del paso 006](bateria-tests/pixel-barrido-la-casilla-mas-cercana.svg)

*`desde_pixel_devuelve_la_casilla_mas_cercana`: la fuerza bruta mide la distancia euclídea del punto a los 19 centros del disco de radio 2 de la ganadora y exige que ninguna sea menor (con tolerancia para los puntos caídos sobre una arista). A la derecha, las cuatro distancias reales del ejemplo: 23.1 / 63.5 / 77.6 / 77.7 px.*

![Redondear suelto frente a redondeo cúbico, sobre el mismo punto](bateria-tests/pixel-redondeo-cubico-eje-mayor-error.svg)

*`redondeo_cubico_corrige_el_eje_de_mayor_error`, llamada directa a la privada: con `(0.62, 0.55, −1.17)` el redondeo eje a eje daría `(1, 1, −1)` — suma 1, una casilla **inexistente** (tachada en rojo). El brazo del `if` que descarta el eje con mayor error (`er = 0.45`) recalcula `r` y deja `(1, 0, −1)`. Ese es el motivo de existir de la función.*

![Los dos empates de la privada y qué se afirma de ellos](bateria-tests/pixel-redondeo-cubico-empates.svg)

*`redondeo_cubico_preserva_el_invariante_con_empates`: dos entradas con dos ejes empatados a `0.5`. Los `.5` se redondean lejos de cero y los `if` comparan con `>` estricto, así que el brazo que cae es fijo. El test afirma suma 0 y que dos llamadas idénticas coinciden; **no** afirma qué casilla gana.*

![Los dos puntos especulares y el eje y = 0](bateria-tests/pixel-signo-y-espejo.svg)

*`desde_pixel_respeta_el_signo_de_y`: `(0, 60)` y `(0, −60)` devuelven casillas especulares exactas, `(0, −1, 1)` y `(0, 1, −1)`. Sin el signo `−` de `a_pixel` copiado al revés, el picking solo acertaría en la fila `y = 0`.*

![El vértice común a tres casillas y las sondas del test](bateria-tests/pixel-vertice-empate-determinista.svg)

*En `desde_pixel_es_determinista_en_un_vertice`, las sondas separadas (1, 2, 3) caen en su casilla —42.0 px frente a 54.4 px—; la sonda 4, sobre el vértice, las tiene a las tres a 50.0 px. El test afirma pertenencia al trío e igualdad entre dos llamadas, nunca cuál de las tres gana.*

> **Números de este bloque.** Los tests usan radios `50.0` y `15.0` porque son los del código actual (`RADIO_HEXAGONO = 50.0` en `src/render_system.rs:16` y el radio de las pruebas de `a_pixel`). El estándar de diseño del GDD son **40.0 px** ([01-tablero-y-mundo.md](../gdd/01-tablero-y-mundo.md), nota «⚠️ Decisión de número»): la divergencia es a sabiendas, el radio solo hace zoom y la inversa es invariante a él (el test de ida y vuelta lo cubre con dos radios). No se importa `RADIO_HEXAGONO` a `hex_grid` para no acoplar la matemática a la presentación.

> La teoría detrás (celdas de Voronoi, el despeje como matriz, el redondeo cúbico y por qué redondear suelto rompe el invariante) está en [fórmula inversa y redondeo cúbico](../conceptos/hex_grid/redondeo-cubico-y-picking.md); sus figuras del clic `(75, −20)` ([despeje-paso-a-paso-006.svg](../conceptos/hex_grid/assets/redondeo-cubico-y-picking/despeje-paso-a-paso-006.svg)) y de la inversa como matriz ([inversa-como-matriz.svg](../conceptos/hex_grid/assets/redondeo-cubico-y-picking/inversa-como-matriz.svg)) no se redibujan aquí.

## Bloque 8 — Disco de rango (`obtener_casillas_en_rango`)

`obtener_casillas_en_rango(alcance)` (paso [013](../Parte1-Esqueleto/013-Sistema-combate-distancia.md)) devuelve **todas las casillas a distancia ≤ N de la unidad, excluyendo la central** (donde la unidad ya está): el disco *sin centro*, con la fórmula `3N(N+1)` → 6, 18, 36, 60 casillas. Es la geometría de los indicadores de alcance (008/013) y de la generación procedural (022), resuelta con el bucle cúbico acotado del [GDD 03](../gdd/03-combate.md) — sin raíces. La teoría del disco frente al anillo vive en [discos-y-anillos-de-rango.md](../conceptos/hex_grid/discos-y-anillos-de-rango.md).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `rango_1_es_el_anillo_de_vecinos` | N=1 devuelve el mismo **conjunto** que `obtener_todos_los_vecinos()` (bloque 3) | Las dos funciones son la misma geometría con nombres distintos; si el bucle se desvía del anillo, flanqueo y alcance divergen en silencio. | [rango-1-es-el-anillo-de-vecinos.svg](bateria-tests/rango-1-es-el-anillo-de-vecinos.svg) |
| `rango_cuenta_las_casillas_del_disco_sin_centro` | La fórmula `3N(N+1)`: 0/6/18/36/60 para N=0..4 | Fija los conteos invariables del mosaico (sin centro). Ojo: los «12» son el **anillo** 2 (`6N`), no el disco — el plan 048 los daba por disco y el test lo destapó al ejecutar. | [rango-cuenta-las-casillas-del-disco-sin-centro.svg](bateria-tests/rango-cuenta-las-casillas-del-disco-sin-centro.svg) |
| `rango_nunca_incluye_el_centro` | El origen jamás aparece y toda casilla devuelta está a distancia ≥ 1 (N=1..4, 3 orígenes) | La exclusión del centro es **contrato del 013**: un disco con la propia casilla pintaría el anillo rojo sobre la unidad atacante. | [rango-nunca-incluye-el-centro.svg](bateria-tests/rango-nunca-incluye-el-centro.svg) |
| `rango_coincide_con_el_predicado_distancia` | Oráculo de fuerza bruta: el resultado == `{ c : 0 < distancia_a(c) ≤ N }` (N=2 y 3) | Valida el bucle acotado contra la definición matemática, y de paso que la cota cúbica `max(|q|,|r|,|s|)` y `distancia_a` son la misma métrica (coherencia bloques 2 ↔ 8). | [rango-coincide-con-el-predicado-distancia.svg](bateria-tests/rango-coincide-con-el-predicado-distancia.svg) |
| `rango_es_invariante_a_traslacion` | Desde una base arbitraria sale el mismo disco desplazado rígidamente, con `q+r+s = 0` en todas | El método es **relativo al receptor**: un `(0,0)` incrustado en la fórmula desalinearía el rango cuando la unidad se mueva. | [rango-es-invariante-a-traslacion.svg](bateria-tests/rango-es-invariante-a-traslacion.svg) |
| `rango_no_repite_casillas` | `HashSet.len() == Vec.len()` para N=2..4 | El borde cúbico interseca los tres ejes: si las cotas `r_min`/`r_max` se solaparan, casillas duplicadas volverían a pintarse dos veces en los indicadores. | [rango-no-repite-casillas.svg](bateria-tests/rango-no-repite-casillas.svg) |

![El disco sin centro de alcance 1 y el anillo de vecinos son el mismo conjunto](bateria-tests/rango-1-es-el-anillo-de-vecinos.svg)

![rango_cuenta_las_casillas_del_disco_sin_centro](bateria-tests/rango-cuenta-las-casillas-del-disco-sin-centro.svg)

*`rango_cuenta_las_casillas_del_disco_sin_centro`: la fórmula `3N(N+1)` con su recuento por N y la nota de no confundir con el anillo suelto `6N`.*

![rango_nunca_incluye_el_centro](bateria-tests/rango-nunca-incluye-el-centro.svg)

*`rango_nunca_incluye_el_centro`: el ✗ rojo marca el origen fuera del conjunto; 18 casillas devueltas en N=2.*

![rango_coincide_con_el_predicado_distancia](bateria-tests/rango-coincide-con-el-predicado-distancia.svg)

*`rango_coincide_con_el_predicado_distancia`: el bucle acotado del 013 y el filtro por `distancia_a` producen el mismo conjunto (comparado como `HashSet`).*

![rango_es_invariante_a_traslacion](bateria-tests/rango-es-invariante-a-traslacion.svg)

*`rango_es_invariante_a_traslacion`: el mismo disco desde `(0,0)` y desde `(3,-2)`, desplazado rígidamente (`base + c`).*

![rango_no_repite_casillas](bateria-tests/rango-no-repite-casillas.svg)

*`rango_no_repite_casillas`: los anillos 1 (6) y 2 (12) alrededor del centro excluido, sin casillas pisadas.*

> **Números de este bloque.** El disco **sin centro** de radio N tiene `3N(N+1)` casillas (6, 18, 36, 60); con centro sería `3N(N+1)+1` (7, 19, 37, 61) y el **anillo** suelto `6N` (6, 12, 18, 24) — tres cuentas distintas que se confunden con facilidad (el plan 048 cayó en la trampa del anillo y el test de conteo lo corrigió al ejecutar). Tests puros de geometría: sin `App` ni Bevy, reutilizando el oráculo `disco_cubico` del bloque 7.

## Qué NO cubre todavía

- El **orden del `Vec`** que devuelve `obtener_casillas_en_rango` (dq ascendente, dr ascendente dentro de cada dq): no está fijado por test a propósito — es detalle de implementación, y los consumidores (008/013/022) lo tratan como conjunto. Si algún día un consumidor depende del orden, ese test se escribe entonces.
- El **recorte por mapa** del disco: el método geométrico devuelve casillas aunque no existan en `TableroTactico`; filtrar por casillas existentes es responsabilidad de los consumidores — el primero ya llegó: `actualizar_indicadores_rango` (bloque 4.c de la batería de `render_system`) recorre el disco y solo pinta en casillas que existen en `TableroTactico.casillas`. El resto (008/010/022) llegarán con sus tests.
- `TipoTerreno` y `TableroTactico` no tienen tests propios: `TipoTerreno` no deriva `PartialEq`/`Debug` y a `TableroTactico` le falta el método `obtener_terreno` (pendiente en `TODO.md`). Cuando se implementen, 2–3 tests de casilla existente/inexistente cerrarán el hueco.
- Desbordes `i32` en los extremos (`i32::MIN`, restas límite): se descartaron a propósito — los mapas reales no se acercan a esos valores y el coste en tests no compensa.
- La mitad **ventana → mundo** del picking ya tiene código y tests, pero **no en este módulo**: `render_system::detectar_clic_tablero` la ejercita con cámara y ventana de mentira headless (bloque 3 de la [batería de `render_system`](bateria-tests-render-system.md)). Lo que sigue sin existir es la cámara ortográfica de la app real (paso 024, ver [cámara y espacios de coordenadas](../conceptos/ecs/camara-y-espacios-de-coordenadas.md)): sin ella el picking no corre en la ventana del juego.
- El **orden de desempate** del `if` de `redondeo_cubico` (qué casilla gana exactamente sobre un vértice) no está fijado por test a propósito: no es una decisión de diseño, y fijarlo ataría los tests a un detalle de implementación. Lo que sí está fijado es que el resultado es legal (suma 0) y determinista.

## Relación con el resto del proyecto

Cada bloque sostiene una feature futura de las docs:

- Invariante + distancia → rangos de ataque (008), mouse picking por redondeo cúbico (006) y anillos de rango (013): estos últimos ya con código y tests propios (bloque 8, `obtener_casillas_en_rango`); los consumidores que los llamarán (indicadores rojos 013, discos de movimiento 008, generación procedural 022) llegarán con sus pasos.
- Vecinos + operador → movimiento táctico (007), flanqueo (004) vía `obtener_todos_los_vecinos`, IA enemiga (023), empujones/retrocesos.
- HashMap → validación de casilla "existe" en la validación triple de movimiento (007) y el tablero con niebla de guerra (043).
- Proyección `a_pixel` → renderizado del tablero (005), indicadores de rango (008/013), animación de desplazamiento (042), previsualización de rutas (021) y minimapa (044).
- Su inversa `desde_pixel` → el *mouse picking* del paso 006, implementado de cabo a rabo: la matemática aquí (bloque 7) y el puente ventana → mundo en `render_system::detectar_clic_tablero` (bloque 3 de la [batería de `render_system`](bateria-tests-render-system.md)). Con él llegan mover unidades con el ratón (007) y previsualizar la ruta bajo el cursor (021); a la app real todavía le falta la cámara (024) y enganchar los sistemas en `main.rs`.
