# Batería de tests de `camera_system.rs`

Explicación de los 19 tests unitarios del módulo `camera_system::tests` (en `src/camera_system.rs`). Cubren los dos sistemas públicos del módulo — `mover_camara_teclado` (paneo WASD/flechas + centrado rápido `C`) y `zoom_camara_raton` (rueda del ratón sobre la proyección ortográfica) — según el paso [024](<../Parte2-motor-ia/024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md>). Son la fotografía del WIP del 024; las reglas de diseño viven en el [GDD 09](../gdd/09-ui-controles.md) y la teoría del movimiento de viewport en el concepto [control de cámara](../conceptos/control_camara/readme.md).

> La geometría del viewport sobre el tablero ya está ilustrada en [viewport-sobre-tablero.svg](../conceptos/control_camara/assets/readme/viewport-sobre-tablero.svg) del concepto; aquí no se redibuja: cada figura de esta batería dibuja **la aserción de su test**.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test camera_system::tests                     # toda la batería (19 tests)
cargo test camera_system::tests::w_mueve            # el primer test de paneo
cargo test camera_system::tests::c_recentra         # el centrado rápido `C`
```

## Decisiones de diseño

- **Tests inline (`#[cfg(test)] mod tests` dentro del archivo)**: `hex_tactics` es un crate binario y Rust no permite tests de integración contra un binario; además así el andamiaje (`app_camara`, `con_camara_orto`, `pulsar`, `rueda`) convive con los sistemas que prueban.
- **`MinimalPlugins`, nunca `DefaultPlugins`** (regla de la casa): sin ventana ni audio. La app de test monta los dos sistemas en `Update` y registra a mano el mensaje `MouseWheel` (en la app real lo registra `InputPlugin` de `DefaultPlugins`) y el recurso `ButtonInput<KeyCode>` (mismo patrón que `game_systems::tests`).
- **Cámara manual**: `Camera2d` es solo un marcador; los dos sistemas necesitan únicamente `Transform` + `Projection`. El andamiaje spawnea `(Camera2d, Projection::Orthographic, Transform)` y devuelve la entidad para leerla con `World::get` (sin mundo de render ni ventana, a diferencia del andamiaje de `render_system` que además necesita `RenderTargetInfo`).
- **Tiempo falseado con `TimeUpdateStrategy::ManualDuration`** (`bevy_time` 0.20.1): cada `app.update()` consume exactamente 1/60 s, así la magnitud del paneo es determinista (550 px/s × escala × 1/60 ≈ 9.17 px). Matiz de la fuente: el **primer** `update_with_duration` solo fija el instante de arranque y deja `delta` a 0 (`real.rs`), por eso el andamiaje gasta un **frame de calentamiento** antes de los tests. Zoom, clamp, guardas y `C` no dependen del tiempo y asertan valores exactos.
- **Teclas simuladas con `ButtonInput::press()`**: sin `InputPlugin` nadie suelta la tecla, así que `pressed()` se mantiene entre frames; `just_pressed` (la tecla `C`) se dispara en el frame siguiente a la pulsación, igual que en `game_systems.rs:1516` con `Space`.
- **El contrato `single_mut()`**: ambos sistemas exigen **una sola** cámara (`Query<.., With<Camera2d>>` + `.single_mut()`); con cero o dos cámaras retornan limpios en vez de paniquear. Los tests de guardas fijan ese contrato.
- **Números del GDD 09**: 550 px/s normalizados en diagonal, rueda `Line` ×0.12 / `Pixel` ×0.002, clamp 0.45–2.50 (menor escala = más cerca en ortográfica). La tecla `C` es el «Centrado Rápido (Opcional)» del doc 024 y **solo** recentra la traslación.

## Bloque 1 — Paneo: WASD y flechas

Siete tests del desplazamiento: las cuatro direcciones, la equivalencia flechas↔WASD, la normalización de la diagonal y el caso cero.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `w_mueve_la_camara_arriba` | Con `W` pulsada, +y en 550 × 1.0 × 1/60 ≈ 9.17 px y x intacta | Fija la magnitud del paneo del GDD 09 con el tiempo falseado; la guarda «sin deriva en x» evita que un eje contamine al otro. | [camera-w_mueve_la_camara_arriba.svg](bateria-tests/camera-w_mueve_la_camara_arriba.svg) |
| `s_mueve_la_camara_abajo` | Con `S`, −y en 9.17 px y x intacta | El eje vertical completo: arriba y abajo son espejos; si `S` no resta, la cámara se va sola hacia arriba. | [camera-s_mueve_la_camara_abajo.svg](bateria-tests/camera-s_mueve_la_camara_abajo.svg) |
| `a_mueve_la_camara_izquierda` | Con `A`, −x en 9.17 px y y intacta | Idem en el eje horizontal; sin la guarda «sin deriva en y», un bug de signo arrastraría la cámara en vertical. | [camera-a_mueve_la_camara_izquierda.svg](bateria-tests/camera-a_mueve_la_camara_izquierda.svg) |
| `d_mueve_la_camara_derecha` | Con `D`, +x en 9.17 px y y intacta | Cierra el ciclo de cuatro direcciones del paneo. | [camera-d_mueve_la_camara_derecha.svg](bateria-tests/camera-d_mueve_la_camara_derecha.svg) |
| `flechas_son_equivalentes_a_wasd` | `ArrowUp` produce el mismo desplazamiento (+9.17 en y) que `KeyW` | El doc 024 manda WASD **y** flechas; si una vía se rompe, medio teclado deja de panear sin que nadie lo note. | [camera-flechas_son_equivalentes_a_wasd.svg](bateria-tests/camera-flechas_son_equivalentes_a_wasd.svg) |
| `diagonal_no_va_mas_rapido` | `W+D` a 45°: cada componente ≈ 6.48 px (550/√2 × 1/60), no 9.17 | La trampa de √2 del doc 024: sin `normalize()` la diagonal iría un 41 % más rápida; el test fija la magnitud corregida. | [camera-diagonal_no_va_mas_rapido.svg](bateria-tests/camera-diagonal_no_va_mas_rapido.svg) |
| `sin_teclas_la_camara_no_se_mueve` | Ninguna tecla: `Vec2::ZERO` no entra en el `if` y la translation queda a (0, 0) | El caso cero: sin él, un drift por frame dejaría la cámara caminando sola en la partida. | [camera-sin_teclas_la_camara_no_se_mueve.svg](bateria-tests/camera-sin_teclas_la_camara_no_se_mueve.svg) |

![W mueve la cámara hacia arriba](bateria-tests/camera-w_mueve_la_camara_arriba.svg)

*`w_mueve_la_camara_arriba`: la cruz cian es la cámara; la flecha ámbar es el paso de un frame falseado (+9.17 en y, x intacta).*

![S mueve la cámara hacia abajo](bateria-tests/camera-s_mueve_la_camara_abajo.svg)

*`s_mueve_la_camara_abajo`: espejo de W con signo cambiado; −9.17 en y.*

![A mueve la cámara a la izquierda](bateria-tests/camera-a_mueve_la_camara_izquierda.svg)

*`a_mueve_la_camara_izquierda`: −9.17 en x, y intacta.*

![D mueve la cámara a la derecha](bateria-tests/camera-d_mueve_la_camara_derecha.svg)

*`d_mueve_la_camara_derecha`: +9.17 en x, y intacta.*

![Las flechas son equivalentes a WASD](bateria-tests/camera-flechas_son_equivalentes_a_wasd.svg)

*`flechas_son_equivalentes_a_wasd`: las dos teclas (W y ↑) convergen en la misma flecha de +9.17.*

![La diagonal se normaliza: no va más rápido](bateria-tests/camera-diagonal_no_va_mas_rapido.svg)

*`diagonal_no_va_mas_rapido`: las componentes azules punteadas son los 6.48 px por eje; la diagonal ámbar mantiene la velocidad en 550 px/s.*

![Sin teclas la cámara no se mueve](bateria-tests/camera-sin_teclas_la_camara_no_se_mueve.svg)

*`sin_teclas_la_camara_no_se_mueve`: el anillo punteado es el `Vec2::ZERO` que no entra en el `if`.*

## Bloque 2 — Zoom: la rueda del ratón

Seis tests del zoom ortográfico: acercar, alejar, la equivalencia entre unidades de entrada y los dos clamp.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `rueda_arriba_acerca` | `MouseWheel { Line, y: 1 }` resta 0.12: la escala pasa de 1.00 a 0.88 | En ortográfica **menor escala = más cerca**; el signo del impulso es el contrato entero del zoom y el GDD 09 lo fija. | [camera-rueda_arriba_acerca.svg](bateria-tests/camera-rueda_arriba_acerca.svg) |
| `rueda_abajo_aleja` | `y: −1` suma 0.12: de 1.00 a 1.12 (vista panorámica) | El gesto inverso; si los dos signs fueran iguales, la rueda solo funcionaría en un sentido. | [camera-rueda_abajo_aleja.svg](bateria-tests/camera-rueda_abajo_aleja.svg) |
| `line_y_pixel_dan_el_mismo_impulso` | `Line 1 × 0.12` y `Pixel 60 × 0.002` restan ambos 0.12 de escala | Ratón de líneas y trackpad de píxeles son dispositivos distintos para el **mismo** gesto físico; sin la normalización por unidad, el zoom se sentiría distinto en cada hardware. | [camera-line_y_pixel_dan_el_mismo_impulso.svg](bateria-tests/camera-line_y_pixel_dan_el_mismo_impulso.svg) |
| `clamp_minimo_frena_el_zoom_in` | Veinte pasos hacia cerca desde 1.00 frenan en 0.45 | `.clamp(0.45, 2.50)`: sin el suelo, un jugador con(trackpad agresivo) atraviesa el tablero de cerca y se pierde. | [camera-clamp_minimo_frena_el_zoom_in.svg](bateria-tests/camera-clamp_minimo_frena_el_zoom_in.svg) |
| `clamp_maximo_frena_el_zoom_out` | Veinte pasos hacia lejos desde 1.00 frenan en 2.50 | El techo panorámico del GDD 09; sin él, la escala crecería sin límite y el tablero desaparecería. | [camera-clamp_maximo_frena_el_zoom_out.svg](bateria-tests/camera-clamp_maximo_frena_el_zoom_out.svg) |
| `sin_eventos_de_rueda_el_zoom_no_cambia` | Cola de mensajes vacía: cero iteraciones y la escala (1.3) queda intacta | El caso cero del `MessageReader`: sin él, un zoom fantasma por frame rompería la vista en cada partida sin ratón. | [camera-sin_eventos_de_rueda_el_zoom_no_cambia.svg](bateria-tests/camera-sin_eventos_de_rueda_el_zoom_no_cambia.svg) |

![La rueda acerca: la escala baja](bateria-tests/camera-rueda_arriba_acerca.svg)

*`rueda_arriba_acerca`: el marcador ámbar (1.00) viaja hacia la izquierda hasta el cian (0.88) — más cerca.*

![La rueda abajo aleja: la escala sube](bateria-tests/camera-rueda_abajo_aleja.svg)

*`rueda_abajo_aleja`: el viaje inverso, 1.00 → 1.12 — más lejos.*

![Line y Pixel dan el mismo impulso](bateria-tests/camera-line_y_pixel_dan_el_mismo_impulso.svg)

*`line_y_pixel_dan_el_mismo_impulso`: dos fórmulas distintas, mismo 0.12 por gesto; los tres marcadores son 1.00, 0.88 y 0.76.*

![Clamp mínimo: el zoom in frena en 0.45](bateria-tests/camera-clamp_minimo_frena_el_zoom_in.svg)

*`clamp_minimo_frena_el_zoom_in`: la pared roja en 0.45 detiene los veinte pasos hacia cerca.*

![Clamp máximo: el zoom out frena en 2.50](bateria-tests/camera-clamp_maximo_frena_el_zoom_out.svg)

*`clamp_maximo_frena_el_zoom_out`: la pared roja en 2.50 detiene los veinte pasos hacia lejos.*

![Sin eventos de rueda el zoom no cambia](bateria-tests/camera-sin_eventos_de_rueda_el_zoom_no_cambia.svg)

*`sin_eventos_de_rueda_el_zoom_no_cambia`: marcador clavado en 1.30; el bucle del `MessageReader` no itera.*

## Bloque 3 — Centrado rápido: la tecla `C`

Tres tests del «Centrado Rápido (Opcional)» del doc 024: reactivado por decisión del humano el 2026-12-14 (plan 083).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `c_recentra_la_camara_al_origen` | Con la cámara en (120, −80), `just_pressed(KeyC)` la deja en (0, 0) | El centro del tablero es el origen del mundo; tras un paneo perdido, `C` es la vía rápida de vuelta sin reiniciar la partida. | [camera-c_recentra_la_camara_al_origen.svg](bateria-tests/camera-c_recentra_la_camara_al_origen.svg) |
| `c_sin_pulsar_no_recentra` | Sin pulsación, la traslación desplazada se conserva | `just_pressed` (no `pressed`): si `C` recentrara solo con estar «disponible», la cámara volvería sola al origen y el paneo no existiría. | [camera-c_sin_pulsar_no_recentra.svg](bateria-tests/camera-c_sin_pulsar_no_recentra.svg) |
| `c_no_toca_la_escala` | Tras un zoom a 0.88, `C` recentra solo la traslación; la escala se conserva | Decisión de diseño del plan 083: `C` es comfort de posición, no reset de vista — quien acercó para inspeñar un flanco no quiere perder el zoom al centrar. | [camera-c_no_toca_la_escala.svg](bateria-tests/camera-c_no_toca_la_escala.svg) |

![C recentra la cámara al origen](bateria-tests/camera-c_recentra_la_camara_al_origen.svg)

*`c_recentra_la_camara_al_origen`: la flecha ámbar lleva la cámara gris desde (120, −80) hasta el verde en (0, 0).*

![Sin pulsar C no recentra](bateria-tests/camera-c_sin_pulsar_no_recentra.svg)

*`c_sin_pulsar_no_recentra`: sin tecla, la cámara gris se queda donde estaba; el `(0, 0)` verde ni aparece.*

![C no toca la escala del zoom](bateria-tests/camera-c_no_toca_la_escala.svg)

*`c_no_toca_la_escala`: la traslación vuelve al origen pero la insignia ámbar recuerda que la escala 0.88 sobrevive al `C`.*

## Bloque 4 — Guardas

Tres tests de robustez: cero cámaras, dos cámaras y proyección no ortográfica.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `sin_camara_no_hace_nada` | Sin cámara en el mundo, tecla y rueda no paniquean | `.single_mut()` devuelve `Err` y el `let Ok(..) else return` lo absorbe; el mismo patrón que las guardas de `render_system` (`dos_camaras_no_emite_orden`). | [camera-sin_camara_no_hace_nada.svg](bateria-tests/camera-sin_camara_no_hace_nada.svg) |
| `dos_camaras_single_mut_sale_sin_panic` | Con dos cámaras, ningún sistema actúa sobre ninguna | El contrato «una sola cámara 2D» del doc 024: dos cámaras activas romperían el picking y el render; aquí la query lo detecta saliendo limpia. | [camera-dos_camaras_single_mut_sale_sin_panic.svg](bateria-tests/camera-dos_camaras_single_mut_sale_sin_panic.svg) |
| `proyeccion_perspectiva_el_zoom_sale` | Con `Projection::Perspective`, la rueda se descarta sin tocar nada | El zoom está definido solo para ortográfica (scale); en perspectiva «acercar» sería otro mecanismo y el sistema prefiere no hacer nada. | [camera-proyeccion_perspectiva_el_zoom_sale.svg](bateria-tests/camera-proyeccion_perspectiva_el_zoom_sale.svg) |

![Sin cámara no hace nada](bateria-tests/camera-sin_camara_no_hace_nada.svg)

*`sin_camara_no_hace_nada`: teclado y rueda llegan, pero la query vacía hace retornar limpio.*

![Dos cámaras: single_mut sale sin pánico](bateria-tests/camera-dos_camaras_single_mut_sale_sin_panic.svg)

*`dos_camaras_single_mut_sale_sin_panic`: dos cámaras 2D rompen el `single_mut()`; ambas quedan intactas.*

![Proyección no ortográfica: el zoom sale](bateria-tests/camera-proyeccion_perspectiva_el_zoom_sale.svg)

*`proyeccion_perspectiva_el_zoom_sale`: la rueda se emite igual, pero el `let Orthographic else return` la descarta.*