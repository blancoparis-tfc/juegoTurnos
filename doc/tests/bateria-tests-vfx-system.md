# Batería de tests de `vfx_system.rs`

> **Estado: ✅ implementada — 11 tests** en `vfx_system::tests` (de 306 totales del crate). Cubren la generación de textos flotantes por evento y su ciclo de vida completo: nacimiento sobre la casilla, subida a 45 px/s, desvanecido lineal en 1.1 s y despawn al terminar el temporizador. Números canónicos: [GDD 03 — Combate](../gdd/03-combate.md) («números flotantes») y el paso [025](<../Parte2-motor-ia/025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md>).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería del **doc 025** (números flotantes de combate): fotografía el estado del módulo `vfx_system.rs` — el canal desacoplado `EventoTextoFlotante` y sus dos sistemas, `generar_textos_flotantes` (evento → entidad `Text2d`) y `animar_textos_flotantes` (subida + fundido + limpieza). **WIP sin commitear y sin cablear**: el módulo existe y se testea de forma aislada, pero `main.rs` solo declara `mod vfx_system;` — ni registra el mensaje ni los sistemas, y ningún emisor escribe `EventoTextoFlotante` todavía (deuda 15 del mapa de arquitectura, emparentada con `EventoSubidaNivel`). En la partida real, por tanto, aún no aparece ningún texto.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test vfx_system::tests                          # toda la batería (11 tests)
cargo test vfx_system::tests::un_evento_genera        # el primer test de generación
cargo test vfx_system::tests::cadena_completa         # el test de integración
```

## El andamiaje: qué es y por qué existe

Los tests montan un `World` aislado con `MinimalPlugins` (regla del repo: **nunca `DefaultPlugins`** en tests — abriría ventana y audio). No hacen falta espías ni gatillos con recurso: el estado observable son **las propias entidades** (`TextoFlotanteAnimado`, `Text2d`, `Transform`, `TextColor`) y los eventos se encojen con `write_message` directo (mismo patrón que la batería de `environment_system`). Cuatro piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_vfx()` | `App::new()` + `MinimalPlugins` + `add_message::<EventoTextoFlotante>()` + los **dos sistemas en una tupla suelta de `Update`** (espejo de `main.rs`) + `TimeUpdateStrategy::ManualDuration(1/60)` + un frame de calentamiento | Sin `add_message` el `MessageReader` panicaría con «Message not initialized». El tiempo falseado hace deterministas la subida y el fundido; el calentamiento existe porque el primer `update_with_duration` de `bevy_time` solo fija el arranque y deja `delta` a 0 (mismo andamiaje que la batería de `camera_system`). App **nueva por test**: cero filtraciones de estado. |
| `enviar_texto(app, coord, mensaje, color)` | Encola un `EventoTextoFlotante` en el correo; el próximo `app.update()` lo consume el generador | El evento nace antes del frame que lo procesa (patrón `write_message` de `environment_system`/`game_systems`). |
| `textos_vivos(app)` | Query de las entidades con `TextoFlotanteAnimado` | Es «qué hay en pantalla» para el test: contar, leer posición/color y comprobar el despawn. |
| `texto_manual(app, velocidad, duracion)` | Spawnea un texto de prueba a mano (sin pasar por el generador) | Los tests de animación controlan velocidad y duración del temporizador; el generador siempre nace con 45 px/s y 1.1 s. |

**El fotograma de retardo**: los dos sistemas viven en una tupla suelta (sin `.chain()`), así que los `Commands` del generador se aplican al cierre del schedule — un texto spawnado por un evento le es visible al animador **desde el fotograma siguiente**. El test de integración lo contabiliza en vez de pelearse con él (en la app real, cableada como está `main.rs`, ocurre igual).

## Los 11 tests, por bloque

### Bloque 1 — Generación (`generar_textos_flotantes`)

Cinco tests del canal evento → entidad: el nacimiento completo sobre la casilla, los números canónicos del GDD 03, el bucle multi-evento y las dos guardas (correo vacío y cursor del reader).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `un_evento_genera_un_texto_sobre_su_hexagono` | Un evento nace como entidad con `Text2d` (mensaje), `TextColor` (color del evento), fuente 20 px y `Transform` en el centro en píxel de la casilla +18 px, Z=20 | Es el contrato entero del doc 025: el aviso aparece **donde** y **como** lo pidió el emisor. La capa Z=20 lo dibuja por encima de las fichas (Z=10) y de los anillos; sin él, el texto quedaría debajo. | [vfx-un_evento_genera_un_texto_sobre_su_hexagono.svg](bateria-tests/vfx-un_evento_genera_un_texto_sobre_su_hexagono.svg) |
| `el_texto_nace_con_temporizador_1_1s_y_velocidad_45` | El `Timer` nace con `duration() == 1.1 s`, `mode() == Once` y `velocidad_subida == 45.0` | Los números canónicos del GDD 03 («subiendo a 45 px/s durante 1.1 s»). Si alguien los toca, este test salta y obliga a actualizar el GDD antes que el código. | [vfx-el_texto_nace_con_temporizador_1_1s_y_velocidad_45.svg](bateria-tests/vfx-el_texto_nace_con_temporizador_1_1s_y_velocidad_45.svg) |
| `varios_eventos_en_un_frame_generan_varios_textos` | Tres eventos encojados juntos generan tres textos, cada uno sobre su casilla y con su mensaje | Ejercita el bucle `for evento in ev_texto.read()`: el ejemplo del doc 037 (daño + flanqueo + subida de nivel en el mismo frame) necesita los tres avisos a la vez; un `break` o un `read().next()` los perdería en silencio. | [vfx-varios_eventos_en_un_frame_generan_varios_textos.svg](bateria-tests/vfx-varios_eventos_en_un_frame_generan_varios_textos.svg) |
| `sin_eventos_no_genera_textos` | Correo vacío: cero entidades | Contrato negativo del generador: el bucle `read()` sobre un correo vacío no itera; sin esto, un spawn fantasma por frame llenaría la pantalla. | [vfx-sin_eventos_no_genera_textos.svg](bateria-tests/vfx-sin_eventos_no_genera_textos.svg) |
| `el_cursor_del_reader_no_repite_la_generacion` | Tras consumir 1 evento, dos `update()` más sin eventos nuevos siguen con **un** texto | El cursor del `MessageReader` avanza entre frames: sin este contrato, cada aviso se respawnearía **cada fotograma para siempre** y los textos fantasma se apilarían sobre la casilla. Pareja del `el_cursor_del_reader_no_repite_el_avance` de `environment_system`. | [vfx-el_cursor_del_reader_no_repite_la_generacion.svg](bateria-tests/vfx-el_cursor_del_reader_no_repite_la_generacion.svg) |

![Un evento genera un texto sobre su hexágono](bateria-tests/vfx-un_evento_genera_un_texto_sobre_su_hexagono.svg)

*`un_evento_genera_un_texto_sobre_su_hexagono`: el «−30» rojo nace 18 px sobre el centro en píxel de (1,0), en la capa Z=20.*

![El texto nace con temporizador 1.1 s y velocidad 45](bateria-tests/vfx-el_texto_nace_con_temporizador_1_1s_y_velocidad_45.svg)

*`el_texto_nace_con_temporizador_1_1s_y_velocidad_45`: la barra del ciclo (0 → 1.1 s, `Once`) y la etiqueta de velocidad son los dos números del GDD 03.*

![Varios eventos en un frame generan varios textos](bateria-tests/vfx-varios_eventos_en_un_frame_generan_varios_textos.svg)

*`varios_eventos_en_un_frame_generan_varios_textos`: tres sobres, tres casillas, tres avisos — el bucle los procesa a todos.*

![Sin eventos no genera textos](bateria-tests/vfx-sin_eventos_no_genera_textos.svg)

*`sin_eventos_no_genera_textos`: el correo vacío deja el tablero limpio.*

![El cursor del reader no repite la generación](bateria-tests/vfx-el_cursor_del_reader_no_repite_la_generacion.svg)

*`el_cursor_del_reader_no_repite_la_generacion`: el cursor avanza tras el frame 1; los frames 2 y 3 no duplican el texto.*

### Bloque 2 — Animación (`animar_textos_flotantes`)

Cinco tests del ciclo de vida con el tiempo falseado a 1/60 s: la subida determinista, el fundido lineal, el despawn, la independencia por entidad y el caso cero.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `el_texto_sube_a_45_pixeles_por_segundo` | Un fotograma sube exactamente 45 × 1/60 = 0.75 px, solo en Y (x y Z intactas) | Fija la magnitud de la subida del GDD 03 con el tiempo determinista; la guarda «solo vertical» evita que un bug de eje arrastre el texto en horizontal. | [vfx-el_texto_sube_a_45_pixeles_por_segundo.svg](bateria-tests/vfx-el_texto_sube_a_45_pixeles_por_segundo.svg) |
| `la_opacidad_baja_de_1_a_0_en_1_1_segundos` | El texto nace opaco (α=1.0) y a los 0.55 s (33 fotogramas, mitad de ciclo) su α es 0.5 | El fundido es `1 − fracción` del temporizador: lineal y ligado al ciclo de 1.1 s. Si la fracción se torciera, los avisos parpadearían o se quedarían opacos para siempre. | [vfx-la_opacidad_baja_de_1_a_0_en_1_1_segundos.svg](bateria-tests/vfx-la_opacidad_baja_de_1_a_0_en_1_1_segundos.svg) |
| `el_texto_desaparece_al_cumplir_su_ciclo` | A los 60 fotogramas (1.0 s) sigue vivo; a los 70 (≈1.17 s) la entidad ya no existe | El `just_finished()` del temporizador `Once` es la limpieza: sin despawn, cada aviso acumularía una entidad zombie para siempre (fuga de memoria visual). | [vfx-el_texto_desaparece_al_cumplir_su_ciclo.svg](bateria-tests/vfx-el_texto_desaparece_al_cumplir_su_ciclo.svg) |
| `varios_textos_se_animan_de_forma_independiente` | Con velocidades 45 y 90, cada texto sube a la suya (0.75 y 1.5 px en un fotograma) | `velocidad_subida` es **por entidad**: permite avisos de distinta importancia (un crítico más rápido que un −X normal) sin globals compartidos. | [vfx-varios_textos_se_animan_de_forma_independiente.svg](bateria-tests/vfx-varios_textos_se_animan_de_forma_independiente.svg) |
| `sin_textos_el_animador_no_toca_nada` | Dos fotogramas con el mundo vacío: sin panic y sin entidades inventadas | Contrato negativo del animador: el `Query` vacío no itera y ningún `Commands` se encola; el sistema debe ser inofensivo cuando nadie ha emitido nada. | [vfx-sin_textos_el_animador_no_toca_nada.svg](bateria-tests/vfx-sin_textos_el_animador_no_toca_nada.svg) |

![El texto sube a 45 píxeles por segundo](bateria-tests/vfx-el_texto_sube_a_45_pixeles_por_segundo.svg)

*`el_texto_sube_a_45_pixeles_por_segundo`: 0.75 px en el fotograma 1 (ampliado ×60 para verlo); la X y la capa Z no se tocan.*

![La opacidad baja de 1 a 0 en 1.1 segundos](bateria-tests/vfx-la_opacidad_baja_de_1_a_0_en_1_1_segundos.svg)

*`la_opacidad_baja_de_1_a_0_en_1_1_segundos`: rampa lineal α = 1 − t/1.1; el marcador a mitad de ciclo (0.55 s) fija α = 0.5.*

![El texto desaparece al cumplir su ciclo](bateria-tests/vfx-el_texto_desaparece_al_cumplir_su_ciclo.svg)

*`el_texto_desaparece_al_cumplir_su_ciclo`: vivo a los 1.0 s, borrado al cruzar los 1.1 s (`just_finished()` → despawn).*

![Varios textos se animan de forma independiente](bateria-tests/vfx-varios_textos_se_animan_de_forma_independiente.svg)

*`varios_textos_se_animan_de_forma_independiente`: mismo frame, dos velocidades — el rápido sube el doble.*

![Sin textos el animador no toca nada](bateria-tests/vfx-sin_textos_el_animador_no_toca_nada.svg)

*`sin_textos_el_animador_no_toca_nada`: query vacía, bucle que no itera, mundo intacto.*

### Bloque 3 — Integración (generación + animación)

Un test cierra el ciclo de vida completo sobre los dos sistemas montados como en `main.rs`.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `cadena_completa_de_un_texto_flotante` | El evento genera el texto en su casilla (fotograma 1); a los 33 fotogramas de animación α vale 0.5 y ha subido 24.75 px; al cruzar los 1.1 s el despawn lo borra | Es la promesa del doc 025 de punta a punta — y fija el **fotograma de retardo** de los `Commands`: el animador ve el texto desde el frame siguiente al del spawn. Si alguien encadena los sistemas o cambia el canal, este test lo detecta. | [vfx-cadena_completa_de_un_texto_flotante.svg](bateria-tests/vfx-cadena_completa_de_un_texto_flotante.svg) |

![Cadena completa de un texto flotante](bateria-tests/vfx-cadena_completa_de_un_texto_flotante.svg)

*`cadena_completa_de_un_texto_flotante`: las tres fotos del ciclo — nacimiento opaco sobre (1,0), mitad de ciclo (α 0.5, +24.75 px) y mundo limpio tras el despawn.*

## Qué NO cubre todavía

- **El módulo no está cableado en `main.rs`**: ni `add_message::<EventoTextoFlotante>()` ni los dos sistemas en el `Update` (el doc 025 §3 los pide). Hasta que se registre, es código muerto y en la partida real no aparece ningún texto.
- **Nadie emite `EventoTextoFlotante`**: `procesar_combate` ni la IA lo escriben aún (deuda 15 del mapa de arquitectura, emparentada con `EventoSubidaNivel` sin lector). Los tests encojen el evento a mano con `write_message`; el emisor real llegará con un plan propio.
- **No hay píxeles**: `Text2d` necesita el pipeline de render (`DefaultPlugins`); los tests verifican **componentes y transformaciones**, no el dibujo en pantalla. La comprobación visual es del juego, no del crate.
- **La mecánica del GDD 03 sigue 📝**: los «números flotantes» no pasan a ✅ hasta que el canal esté cableado y tenga emisor (regla de mantenimiento del GDD: se firma al completar el paso, no al testearlo).
- **El audio** (`EventoSonido`, doc 033) es otro canal paralelo: este módulo no lo toca.

## Relación con el resto

- [GDD 03 — Combate](../gdd/03-combate.md): contrato de diseño de los números flotantes (−X rojo, 45 px/s, 1.1 s, Z=20, canal desacoplado).
- [Doc 025](<../Parte2-motor-ia/025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md>): la guía paso a paso de la que sale este módulo (WIP sin commitear).
- [Batería de `camera_system`](bateria-tests-camera-system.md): de donde viene el andamiaje de tiempo falseado (`TimeUpdateStrategy::ManualDuration` + frame de calentamiento).
- [Batería de `environment_system`](bateria-tests-environment-system.md): el patrón `write_message` + contrato del cursor del reader que aquí se reutiliza.
- [Batería de combate](bateria-tests-combat-system.md) y [batería de `main`](bateria-tests-main.md): los futuros **emisores** (el golpe del `procesar_combate` con su «−X» y la subida de nivel en dorado) y el futuro **registro** en `main.rs` — cuando lleguen, la batería de vfx ya tiene fijado el contrato que ambos firmarán.