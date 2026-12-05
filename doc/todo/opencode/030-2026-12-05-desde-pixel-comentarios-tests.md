# Plan 030 — `desde_pixel` en `hex_grid.rs`: doc comments, tests (bloque 7) y documentación de la batería

**Fecha:** 2026-12-05 · **Estado:** cerrado (commits `9134f05` y `4b43360`, sin push)

## Contexto verificado en el árbol de trabajo

- `src/hex_grid.rs` está **modificado sin commitear** (trabajo del humano): añade `desde_pixel` (l. 99) y `redondeo_cubico` (l. 114) — son los «métodos nuevos» a comentar.
- **No compila.** `cargo check` (2026-12-05) da 2 errores:
  - `error[E0433]: cannot find type `Seff` in this scope` → `src/hex_grid.rs:110:9`
  - `error[E0308]: mismatched types` → `src/hex_grid.rs:99:52` (la firma promete `Self`, el cuerpo devuelve `()` por el `;` de la l. 110)
- `src/render_system.rs` también está modificado por el humano (reformat + un comentario en un test) → **no se toca ni se commitea**.
- Recuento real de tests (conteo estático de `#[test]`, 2026-12-05): `hex_grid.rs` **23**, `combat_system.rs` 20, `render_system.rs` 9, `game_systems.rs` 5 → **57 en el crate**. La batería dice «23 tests» (`doc/tests/bateria-tests-hex-grid.md:3`) y hoy es cierto; tiene 6 bloques → el nuevo es el **Bloque 7**.
- Ayudas ya existentes en `hex_grid::tests`: `TOLERANCIA: f32 = 1e-3` y `casi_iguales(a: Vec2, b: Vec2)` (l. 386-390). Reutilizarlas, no duplicarlas.
- Tres docs afirman que la inversa **no está implementada** y dejarán de ser ciertos: `doc/conceptos/hex_grid/readme.md:48`, `doc/conceptos/hex_grid/redondeo-cubico-y-picking.md` §6 y `doc/tests/bateria-tests-hex-grid.md:134`.
- Números: el código usa `RADIO_HEXAGONO = 50.0` (`src/render_system.rs:16`); el GDD fija **40.0 px** como estándar (`doc/gdd/01-tablero-y-mundo.md`, nota «⚠️ Decisión de número»). Los tests usarán radios del código y la batería **declarará la divergencia** en vez de callarla.
- El paso 006 tiene dos mitades: la matemática (`desde_pixel` + `redondeo_cubico`) y el sistema de entrada (`detectar_clic_tablero` con `viewport_to_world_2d`, que necesita la cámara del 024, hoy inexistente). Este plan cierra **solo la mitad matemática**.

## Decisiones tomadas con el humano (2026-12-05)

- 8 tests nuevos en un **bloque 7** (no 5, no 12+).
- Se corrige el WIP de `src/hex_grid.rs` **y se commitea solo ese archivo**; `src/render_system.rs` queda fuera.
- Documentación: sincronizar los docs que quedan falsos **+** `TODO.md` **+** GDD **+** 3 SVG nuevos de la batería.

---

## Fase 0 — desbloquear la compilación

- [x] 0.1 `src/hex_grid.rs:110` → `Self::redondeo_cubico(q_frac, r_frac, s_frac)` (**sin `;`**, como expresión final del bloque). Única línea de código que cambia. — 2026-12-05
- [x] 0.2 Erratas de comentarios en la zona tocada, sin tocar el código: `Descarstamos` (l. 123) → `Descartamos`; `pixelex` (l. 85) → `píxeles`; `motro grafico` (l. 93) → `motor gráfico`. — 2026-12-05
- [x] 0.3 Línea base: `cargo test hex_grid::tests` en verde con los **23 tests actuales** antes de escribir nada nuevo. — 2026-12-05

## Fase 1 — `///` de los métodos nuevos (estilo del archivo: rustdoc en español)

- [x] 1.1 `desde_pixel(pixel: Vec2, radio: f32) -> Self`: qué recibe (un punto en **coordenadas de mundo de Bevy**, NO de ventana: el puente `viewport_to_world_2d` lo aportan 006/024), contrato **`q + r + s = 0` siempre**, que `radio` es solo zoom, qué pasa en un vértice compartido por 3 casillas, `O(1)`, y referencias al paso 006 y a la página de conceptos. — 2026-12-05
- [x] 1.2 `redondeo_cubico(q_frac, r_frac, s_frac) -> Self` (privada): contrato de entrada (las fracciones suman 0), que se descarta **el eje con mayor desviación** y se recalcula desde las otras dos, por qué los tres brazos preservan el invariante, y nota de que `f32::round` redondea el `.5` lejos de cero (relevante en los empates del test 2.6). — 2026-12-05
- [x] 1.3 `a_pixel`: completar el doc truncado (l. 85) y enlazar `desde_pixel` como su inversa, para que el par quede simétrico en `cargo doc`. — 2026-12-05
- [x] 1.4 `cargo doc --no-deps` sin avisos nuevos. **No** se añade `#[allow(dead_code)]`: `AGENTES.md` ya documenta que el crate arrastra avisos de código muerto hasta conectar los sistemas. — 2026-12-05

## Fase 2 — Bloque 7: 8 tests nuevos en `hex_grid::tests`

Aritmética pura: sin `App` ni plugins (nunca `DefaultPlugins`), con `TOLERANCIA`/`casi_iguales`. Un `///` de una línea por test, como en los bloques 1-6. Cifras verificadas a mano con `R = 50.0`:

| # | Test | Aserción clave (valores ya calculados) |
|---|---|---|
| 2.1 | `desde_pixel_valores_del_paso_006` | `(75.0, -20.0)` → `(1, 0, -1)`; el centro proyectado de `(0,1,-1)`, `(43.3013, -75.0)` → `(0, 1, -1)`; `Vec2::ZERO` → `(0,0,0)` |
| 2.2 | `desde_pixel_ida_y_vuelta_en_disco_radio_3` | 37 casillas con `max(|q|,|r|,|s|) ≤ 3`: `desde_pixel(c.a_pixel(R), R) == c` para `R = 50.0` **y** `R = 15.0` |
| 2.3 | `desde_pixel_devuelve_siempre_coordenada_valida` | barrido `x, y ∈ -150..=150` paso 7 (1936 puntos): `q + r + s == 0` en todos, y acotado `max ≤ 12` |
| 2.4 | `desde_pixel_devuelve_la_casilla_mas_cercana` | mismo barrido, contra los 19 centros del disco radio 2 de la casilla devuelta: `d(otro) ≥ d(elegida) - TOLERANCIA` (los empates en aristas pasan por la tolerancia) |
| 2.5 | `redondeo_cubico_corrige_el_eje_de_mayor_error` | `(0.62, 0.55, -1.17)` → `(1, 0, -1)`; comentario fijando que el redondeo suelto daría `(1, 1, -1)`, suma 1 |
| 2.6 | `redondeo_cubico_preserva_el_invariante_con_empates` | `(0.5, 0.5, -1.0)` y `(0.5, -1.0, 0.5)`: **solo** suma 0 y que la misma entrada repetida da el mismo resultado |
| 2.7 | `desde_pixel_respeta_el_signo_de_y` | `(0.0, 60.0)` → `(0, -1, 1)` y `(0.0, -60.0)` → `(0, 1, -1)`: espejo exacto; detecta el bug de copiar la fórmula de Red Blob sin ajustar el eje (conceptos §2.2) |
| 2.8 | `desde_pixel_es_determinista_en_un_vertice` | vértice común de `(0,0,0)`, `(1,0,-1)`, `(1,-1,0)` = `(43.3013, 25.0)`; sondas a 8 px hacia cada centro: `(36.37, 21.0)` → `(0,0,0)`, `(50.23, 21.0)` → `(1,0,-1)`, `(43.30, 33.0)` → `(1,-1,0)`; sobre el vértice exacto: pertenece al trío y dos llamadas coinciden |

- [x] 2.9 Escribir los 8 tests y pasarlos. — 2026-12-05
- [x] 2.10 `cargo test` completo: `hex_grid::tests` **23 → 31**, crate **57 → 65** (cifra real de la salida, no estimada). — 2026-12-05

Descartado a propósito (para no reabrirlo): `proptest`/rejillas enormes, `radio = 0` (división por cero, sin sentido físico), coordenadas > 10⁴ (precisión `f32`), y el sistema de entrada del 006 (no testeable headless sin cámara).

## Fase 3 — ampliar la documentación de los tests (`doc/tests/bateria-tests-hex-grid.md`)

- [x] 3.1 Cabecera: «23 tests» → la cifra real y la frase de alcance añade «y su inversa píxel → hex (`desde_pixel`)». — 2026-12-05
- [x] 3.2 **Bloque 7 — Píxel → hex (`desde_pixel` / `redondeo_cubico`)** con las tres columnas canónicas (`Test | Qué comprueba | Por qué importa`), en el mismo orden que en el código, y un párrafo + figura por debajo como hacen los bloques 2 y 6. — 2026-12-05
- [x] 3.3 Nota de números dentro del bloque: los tests usan `50.0` y `15.0` porque son los del código; el estándar de diseño es **40.0 px** según el GDD — divergencia declarada. — 2026-12-05
- [x] 3.4 `Decisiones de diseño`: bullet sobre por qué se testa en directo una función **privada** y sobre la tolerancia en el test de vecino más cercano. — 2026-12-05
- [x] 3.5 `Cómo ejecutarlos`: añadir `cargo test hex_grid::tests::desde_pixel` (filtro por prefijo). — 2026-12-05
- [x] 3.6 `Qué NO cubre todavía`: sustituir el bullet «la inversa no existe aún» por el hueco real — falta la mitad ventana → mundo (`detectar_clic_tablero`, 006) y para eso hace falta la cámara del 024; enlazar `../conceptos/ecs/camara-y-espacios-de-coordenadas.md`. — 2026-12-05
- [x] 3.7 `Relación con el resto del proyecto`: la línea de `a_pixel` cita también la inversa → picking (006), mover con ratón (007) y previsualización de ruta (021). — 2026-12-05

## Fase 4 — 8 SVG nuevos de la batería (uno por test del bloque 7)

Ampliación pedida por el humano el 2026-12-05: en lugar de 3 figuras, **una por cada test** del bloque 7. En `doc/tests/bateria-tests/`, prefijo `pixel-` y hoja de estilo de `AGENTES.md` (pointy-top radio 15, `x = 26(q + r/2)`, `y = −22.5·r`, fondo `#0f172a`, `viewBox` + `width="100%"`, sin glifos tofu). Cada figura muestra **la aserción** (valores, ✓/✗, qué se compara) y enlaza la teoría a conceptos sin redibujarla:

- [x] 4.1 `pixel-valor-clic-006.svg` (`desde_pixel_valores_del_paso_006`) — los tres puntos afirmados, `(75, −20)`, el centro de `(0,1,-1)` `(43.30, −75)` y el origen, con su casilla y el ✓ al lado. — 2026-12-05
- [x] 4.2 `pixel-ida-y-vuelta-disco-radio-3.svg` (`desde_pixel_ida_y_vuelta_en_disco_radio_3`) — las 37 casillas del disco con el centro recuperado encima del proyectado, «37 de 37 ✓» con ambos radios. — 2026-12-05
- [x] 4.3 `pixel-barrido-invariante-siempre-valido.svg` (`desde_pixel_devuelve_siempre_coordenada_valida`) — la malla de puntos sondeados coloreados por la casilla ganadora, con `q + r + s = 0` en verde y el acotado `|componente| ≤ 3`. — 2026-12-05
- [x] 4.4 `pixel-barrido-la-casilla-mas-cercana.svg` (`desde_pixel_devuelve_la_casilla_mas_cercana`) — el clic `(75, −20)` con las cuatro candidatas y sus distancias (23.1 / 63.5 / 77.6 / 77.7 px) y el disco de radio 2 que recorre la fuerza bruta. — 2026-12-05
- [x] 4.5 `pixel-redondeo-cubico-eje-mayor-error.svg` (`redondeo_cubico_corrige_el_eje_de_mayor_error`) — `(0.62, 0.55, −1.17)`: a la izquierda el redondeo suelto dando `(1, 1, −1)` tachado (suma 1), a la derecha el brazo corrector dando `(1, 0, −1)`. — 2026-12-05
- [x] 4.6 `pixel-redondeo-cubico-empates.svg` (`redondeo_cubico_preserva_el_invariante_con_empates`) — los dos triples de empate con sus errores `0.5 / 0.5 / 0` y el recuadro «se afirma suma 0 + determinismo, no qué casilla gana». — 2026-12-05
- [x] 4.7 `pixel-signo-y-espejo.svg` (`desde_pixel_respeta_el_signo_de_y`) — `(0, 60) → (0, −1, 1)` y `(0, −60) → (0, 1, −1)` como pareja especular respecto a `y = 0`, con la nota del bug de espejo al copiar la fórmula de Red Blob. — 2026-12-05
- [x] 4.8 `pixel-vertice-empate-determinista.svg` (`desde_pixel_es_determinista_en_un_vertice`) — el vértice `(43.30, 25.0)` con las 3 sondas (42.0 px frente a 54.4 px) y la sonda exacta (empate a 50.0 px), con los recuadros «sí afirma / no afirma». — 2026-12-05
- [x] 4.9 Anti-duplicación: la batería sigue enlazando, sin redibujar, `despeje-paso-a-paso-006.svg` e `inversa-como-matriz.svg` de `conceptos/hex_grid/assets/redondeo-cubico-y-picking/`. — 2026-12-05

## Fase 5 — sincronizar los docs que quedan falsos + roadmap

- [x] 5.1 `doc/conceptos/hex_grid/readme.md:48`: «todavía no está implementada (`desde_pixel` pendiente)» → implementada en `src/hex_grid.rs` y testada (bloque 7); matizar que sigue pendiente el sistema de entrada. — 2026-12-05
- [x] 5.2 `doc/conceptos/hex_grid/redondeo-cubico-y-picking.md` §6 «Estado en el repo»: pasar a «`desde_pixel` + `redondeo_cubico` existen y están testeadas», con la fecha real; en §5 cambiar «heredará este bloque» por el nombre del test que ya lo fija. — 2026-12-05
- [x] 5.3 Grep `desde_pixel` en `doc/` para no dejar ninguna mención «pendiente» suelta. — 2026-12-05
- [x] 5.4 `TODO.md`: casilla nueva en «Coordenadas Hexagonales» y nota junto a la línea del movimiento por ratón de que la matemática ya está y falta el sistema de entrada + cámara (024). — 2026-12-05
- [x] 5.5 `TODO.md` pie: recuento real por módulo y total de `cargo test`, con la fecha. — 2026-12-05
- [x] 5.6 GDD: la fila `006` de `doc/gdd/readme.md:82` **se queda 📝** (la mecánica de picking no está completa). No se toca la matriz de trazabilidad; solo una línea en `doc/gdd/01-tablero-y-mundo.md` confirmando que el código ya aplica el redondeo cúbico descrito ahí. — 2026-12-05

## Fase 6 — cierre y commits

- [x] 6.1 `cargo test` en verde + `cargo run --features bevy/dynamic_linking` como smoke (no hay sistemas nuevos registrados: la ventana se ve igual que antes). — 2026-12-05
- [x] 6.2 Commit 1 (código): `hex_grid: comentarios y 8 tests de desde_pixel / redondeo cubico (006)` → `src/hex_grid.rs`. — 2026-12-05
- [x] 6.3 Commit 2 (docs): `docs tests: bloque 7 de la bateria de hex_grid + 3 SVG; sincroniza el estado de desde_pixel` → batería, readme de conceptos, página de fórmula inversa, `TODO.md`, plan de sesión. — 2026-12-05
- [x] 6.4 **Sin push** (lo decide el humano) y `src/render_system.rs` queda fuera de ambos commits. — 2026-12-05

## Verificación (obligatoria antes de firmar casillas, regla de `AGENTES.md`)

- [x] V1 `cargo test` sin fallos; la cifra de tests que se cita en los docs es la de esa salida. — 2026-12-05
- [x] V2 Cada uno de los 8 SVG nuevos parsea como XML con `viewBox` + `width="100%"` (`[xml](Get-Content …)`). — 2026-12-05
- [x] V3 `python doc/tests/medir-svg.py` sobre los 8 SVG nuevos: sin desbordes de lienzo/caja ni solapes. — 2026-12-05
- [x] V4 Todas las rutas `![]()` y `[]()` de los md tocados resuelven (`Test-Path`). — 2026-12-05
- [x] V5 Revisión **visual** de los 8 SVG en navegador (Playwright sobre `python -m http.server`, a 1x y 2x): sin recortes, solapes ni glifos tofu. — 2026-12-05
- [x] V6 Números: todo lo citado viene del código (`RADIO_HEXAGONO = 50.0`) o de cálculo propio declarado; la divergencia con el GDD (40.0) queda escrita. — 2026-12-05
- [x] V7 Casillas de este plan firmadas `— 2026-12-05` conforme se verifican. — 2026-12-05

## Riesgos y puntos de parada

- **Si el test 2.4 falla en algún punto del barrido**, es un bug real del algoritmo del 006 (no del test): anotar aquí y preguntar al humano antes de relajar ninguna aserción.
- Comparar `f32` con `TOLERANCIA = 1e-3` y el paso 7 del barrido están elegidos para que ningún muestreo caiga justo sobre una arista del mosaico con `R = 50`; si se cambia el paso o el radio, revisar 2.4.
- El test 2.6 **no** debe afirmarse sobre la casilla ganadora: fijaría el orden del `if` como contrato de diseño sin serlo.
- No se reescriben los pasos históricos (`doc/Parte1-Esqueleto/006-*`): lo que difiera se documenta en conceptos.
- Los tests **no** importan `RADIO_HEXAGONO` de `render_system` (se evita el acople `hex_grid` → render); usan literales y lo dicen.

## Hueco detectado (para otra sesión, no bloquea este plan)

`AGENTES.md` fija para los diagramas `y = −22.5·r` (hex `r` creciendo hacia arriba en el dibujo), mientras que en pantalla `a_pixel` + la cámara ortográfica de Bevy hacen crecer `r` **hacia abajo** (`a_pixel_signo_y_invertido` lo documenta). Merece una línea de aclaración en `AGENTES.md`; el pie de `ejemplo-006-en-tablero.svg` ya lo advierte.

## Resultados de la ejecución (2026-12-05)

- **Código:** `src/hex_grid.rs` compila (arregladas las dos líneas del WIP), los tres métodos tienen rustdoc en español y `hex_grid::tests` pasa de 23 a **31 tests**. `cargo test` → **65 passed, 0 failed** (hex_grid 31 + combat 20 + render 9 + game_systems 5). `cargo doc --no-deps` sin enlaces rotos.
- **Ampliación pedida a mitad de sesión:** la Fase 4 se redefinió de 3 a **8 SVG**, uno por test del bloque 7, y así quedó ejecutada. Los 8 parsean como XML con `viewBox` + `width="100%"`, `medir-svg.py` no detecta desbordes ni solapes, y los ocho se revisaron en Chromium (a 1x y a escala device) sin recortes ni glifos tofu.
- **Docs sincronizados:** batería (`doc/tests/bateria-tests-hex-grid.md`, bloque 7 con tabla de 8 filas y una figura por test), `conceptos/hex_grid/readme.md`, `conceptos/hex_grid/redondeo-cubico-y-picking.md` (§5, §6 y referencias), `TODO.md` (casilla nueva, casilla de coordenadas y pie con recuentos) y una línea en `doc/gdd/01-tablero-y-mundo.md`. La fila `006` del GDD **sigue 📝**: falta la mitad ventana → mundo.
- **Cifras corregidas de paso:** las distancias del clic `(75, −20)` son `23.1` / `63.5` / `77.6` / `77.7` px. La página de conceptos y `ejemplo-006-en-tablero.svg` decían `63.4` y `77.7` para `(0,1,-1)` y `(0,0,0)`; ambas actualizadas tras replicar el algoritmo en Python.
- **Compras del smoke:** `cargo build --features bevy/dynamic_linking` compila y `cargo run --features bevy/dynamic_linking` arranca y crea la ventana `Proyecto Hex-tactis` sin errores (detenido a los 25 s; no hay sistemas nuevos registrados, la ventana se ve igual que antes).
- **Commits:** `9134f05` (solo `src/hex_grid.rs`) y `4b43360` (docs, los 8 SVG y el plan). **Sin push.** `src/render_system.rs` sigue modificado en el árbol de trabajo y fuera de ambos commits, como se acordó.
- **Hueco confirmado (no bloquea):** sin `viewport_to_world_2d` ni cámara (paso 024), el tramo ventana → mundo del picking sigue sin poder probarse headless. Queda escrito en la batería, en conceptos §6 y en el GDD.
