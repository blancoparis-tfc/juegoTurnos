# Batería de tests de `main.rs` (arranque)

> **Estado: ✅ implementada — 14 tests** en `main::tests` (de 344 totales del crate). Cubren la
> cadena real de `Startup` (`configurar_escena → dibujar_tablero_inicial →
> desplegar_desde_reserva → calcular_linea_de_tiempo`): la cámara y el enemigo de prueba del doc
> 010 que spawna `configurar_escena`, **la escuadra de la reserva** (héroe + arquero) que despliega
> `desplegar_desde_reserva` con sus números de diseño, los assets de malla/materiales que hacen las
> fichas visibles, la integración con `calcular_linea_de_tiempo` (la cola nace ordenada), el
> contrato de responsabilidad (la escena no toca tesorería ni tablero), la **guarda de
> `Experiencia`** que evita el descarte silencioso de daño, la **integración de muerte end-to-end**
> con su contrato de purga completo: el enemigo de la escena real muere en tres golpes
> (`procesar_combate` + `gestionar_bajas`, plan 047; índice, orden superviviente y sin cierre de
> ronda, plan 050), **la muerte de la unidad activa** pasa el turno al enemigo (plan 050) y el
> **last-hit sube de nivel en el mismo fotograma** (`procesar_subida_nivel.after(procesar_combate)`,
> plan 067 / GDD 04) y el **end-to-end de victoria** del doc 027 (plan 089): los tres golpes matan
> al enemigo de la escena y la cadena de fin de batalla paga +100 de oro, avanza la campaña y pinta
> el cartel.

> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con
> [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la batería del **arranque de la partida**: documenta lo que ocurre en el primer `update()`
de la app real (`src/main.rs`), donde `Startup` encadena `configurar_escena →
dibujar_tablero_inicial → desplegar_desde_reserva → calcular_linea_de_tiempo`. Es el paso de «Hola
mundo jugable» del esqueleto: sin escena no hay nada que testear del resto del juego. Desde el plan
066 las tropas del jugador ya no las spawnea `configurar_escena` (que se queda con cámara y
enemigo), sino **la reserva de campaña** que materializa `desplegar_desde_reserva` (doc 016).

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test --bin hex_tactics            # solo la batería de main.rs
cargo test                             # el crate entero (344 tests)
```

## El andamiaje: qué es y por qué existe

Los tests montan un `App` aislado con `MinimalPlugins` (regla del repo: **nunca
`DefaultPlugins`** en tests — abriría ventana y audio) y registran **la cadena real de `Startup`**
(`cadena_startup`), igual que hace `main.rs`. Nueve piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_escena()` | `App::new() + MinimalPlugins` + los 2 recursos de assets (`Assets<Mesh>`, `Assets<ColorMaterial>`) + los 4 recursos de juego (`TesoreriaJugador`, `TableroTactico`, `ColaIniciativa`, `DatosCampana`) | `MinimalPlugins` no trae `AssetPlugin`, así que los `Assets` que piden los sistemas se inicializan a mano — mismo patrón que `app_render()` en la batería de `render_system`. Los recursos de juego se inicializan también para poder afirmar sobre ellos (contrato de responsabilidad); `DatosCampana` lo pide `desplegar_desde_reserva`. App **nueva por test**: cero filtraciones de estado. |
| `cadena_startup(app)` | `add_systems(Startup, (configurar_escena, dibujar_tablero_inicial, desplegar_desde_reserva, calcular_linea_de_tiempo).chain())` | Replica el arranque de `main.rs` (plan 066): la escena crea cámara y enemigo, el tablero se rellena, **la reserva despliega a las tropas del jugador** y la línea de tiempo las ordena. Como `desplegar_desde_reserva` lee `RUTA_GUARDADO`, quien la registre adquiere antes el guardián de disco. |
| `disco_aislado()` (compartido) | El `GuardiánDisco` de `save_system::andamiaje_disco` (`pub(crate)`): mutex global que serializa el acceso al `.ron` y lo limpia al soltar | `desplegar_desde_reserva` lee `campana_guardad.ron`; `cargo test` corre los tests en paralelo, así que los de `main` que montan la cadena comparten el mismo guardián que la batería de `save_system` (ningún test pisa el archivo del otro). |
| `entidad_unidad_en(app, coord)` | Devuelve la `Entity` con `Unidad` + `PosicionHex == coord`, afirmando que hay una sola | Las tres fichas de la escena están en `(0,1)`, `(0,2)` (reserva) y `(1,0)` (enemigo), así que la coordenada identifica una unidad sin depender del orden de spawn (los `Entity` de Bevy no son predecibles). |
| `GolpePendiente` + `gatillo_golpe` | Recurso con la orden de ataque y sistema que escribe el `EventoAtaque` delante de `procesar_combate` y se elimina a sí mismo | Mismo patrón que `OrdenPrueba` en la [batería de combate](bateria-tests-combat-system.md): el golpe no se repite en fotogramas siguientes. Los mensajes escritos por un sistema anterior de la misma corrida son legibles por los posteriores (cursor por sistema de `MessageReader`, verificado con bevy-manual 0.20.1). |
| `app_escena_con_combate()` | `app_escena()` + `add_message` de `EventoAtaque`, `EventoUnidadEliminada`, `EventoFinRondaGlobal` y `EventoSubidaNivel` + `init_resource` de los dos espías + cadena `Update` `gatillo_golpe → procesar_combate → procesar_subida_nivel → limpiar_cola_iniciativa → gestionar_bajas → contador_fins_de_ronda → contador_subidas` | Permite golpear **las unidades reales de la escena**: es la primera vez que la cadena de combate se ejercita sobre lo que produce la cadena de `Startup`, no sobre un andamiaje propio. Desde el plan 067 espeja también el `.after(procesar_combate)` de la subida de nivel en producción: la XP del golpe se procesa **en el mismo fotograma** (GDD 04). |
| `FinsDeRondaDetectados` + `contador_fins_de_ronda` | Recurso contador (`cantidad`) + sistema espía al final de la cadena: acumula los `EventoFinRondaGlobal` de la corrida | Mismo patrón que el `FinsDeRondaDetectados` del Bloque 7 de `game_systems`: permite afirmar que la purga de la cola **no** cierra ronda cuando la víctima no era la última (doc 011 §3). Los ve en el mismo fotograma (cursor por sistema de `MessageReader`). |
| `NivelesDetectados` + `contador_subidas` | Recurso contador (`cantidad` + `ultimo_nivel`) + sistema espía tras la purga: acumula los `EventoSubidaNivel` de la corrida | Mismo patrón que `SubidasDetectadas` en la [batería de combate](bateria-tests-combat-system.md) (bloque 7): afirma «un evento por nivel» sin acoplarse a quien emite. |
| `GuardadosCampanaDetectados` + `contador_guardados_campana` (plan 089) | Recurso contador (`cantidad`) + sistema espía detrás de `verificar_fin_batalla`: acumula los `EventoGuardarCampana` de la corrida | Afirma «la victoria dispara **exactamente un** guardado automático» (doc 027 §2) sobre la escena real; mismo patrón de espía que los dos de arriba y el `GuardadosDetectados` de la batería de `save_system`. |
| `LanzarEscenario` + `sistema_lanzar_escenario` (plan 080) | Recurso con el escenario elegido + sistema **one-shot** que llama a `spawn_unidades_del_escenario` y se elimina a sí mismo | Permite probar las dos ramas del flag sin tocar el `const` de producción: el escenario se instancia una sola vez por corrida. El mismo plan añade `spawn_unitaria(app, velocidad)`, que crea las unidades sintéticas (héroe/soldado) del test de iniciativa. |

El orden de los sistemas se fija con `.chain()` en `cadena_startup`: los `Commands` se aplican
entre sistemas encadenados (verificado contra Bevy 0.20.1 con bevy-manual: `ApplyDeferred` corre
entre sistemas con dependencia directa), así que `desplegar_desde_reserva` ve el tablero relleno y
`calcular_linea_de_tiempo` ya ve a las unidades spawnadas. En el juego real ese orden lo garantiza
la cadena de `Startup` en `main.rs`.

## Los 14 tests

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_escena_crea_camara_y_tres_unidades` | Tras el `update()` inicial (cadena real de `Startup`): exactamente 1 `Camera2d` y 3 `Unidad` — la escuadra de la reserva (héroe + arquero de `desplegar_desde_reserva`) y el enemigo del doc 010 | Es el piso de todo lo demás: sin cámara no hay picking (`detectar_clic_tablero`) y sin las tres unidades no hay partida ni combate contextual que probar. Fija que las tropas del jugador vienen de la **reserva** (plan 066), no de `configurar_escena`. | [main-la_escena_crea_camara_y_tres_unidades.svg](bateria-tests/main-la_escena_crea_camara_y_tres_unidades.svg) |
| `el_heroe_y_el_soldado_tienen_sus_estadisticas` | La escuadra base de la reserva: héroe en `(0,1)` con velocidad 15, `es_heroe`, mantenimiento 0 y elevación **Llanura**; soldado/arquero en `(0,2)` con velocidad 10, no-héroe, mantenimiento 10 y **Llanura**; PA 2/2 en ambos; `Transform` en el centro en píxel con Z=10 | Fija los números de diseño del despliegue (quién actúa primero, quién paga mantenimiento, en qué casilla nace cada uno), la capa Z de las fichas y —novedad del plan 066— que **la elevación la manda el terreno del tablero**: desde el plan 078 `(0,1)` es Llanura en el mapa procedural de campaña, así que el héroe nace en bajo (sin bono de altura). | [main-el_heroe_y_el_soldado_tienen_sus_estadisticas.svg](bateria-tests/main-el_heroe_y_el_soldado_tienen_sus_estadisticas.svg) |
| `las_fichas_usan_malla_y_materiales_creados` | Cada ficha lleva `Mesh2d` + `MeshMaterial2d`; los assets suman **3 mallas** (hexágono del tablero, círculo del enemigo, círculo de la reserva) y **8 materiales** (los cinco de bioma del tablero procedural —llanura, bosque, montaña, agua, casa—, azul héroe, verde veterano, rojo enemigo) | Contrato de visibilidad: las fichas y el suelo se dibujan con los assets que crean los sistemas de la cadena. Si alguien duplicara una malla por entidad u olvidara un material, la escena se rompería en render sin fallar en lógica. | [main-las_fichas_usan_malla_y_materiales_creados.svg](bateria-tests/main-las_fichas_usan_malla_y_materiales_creados.svg) |
| `la_cadena_de_startup_ordena_la_iniciativa` | **Integración**: la cadena real `configurar_escena → dibujar_tablero_inicial → desplegar_desde_reserva → calcular_linea_de_tiempo` → cola `[héroe(15), enemigo(12), soldado(10)]` con `indice_actual = 0` | Es la primera vez que se prueba el **orden real de arranque completo**: los `Commands` deben aplicarse entre los sistemas encadenados para que la cola vea a las unidades desplegadas. Si el flush cambiara, la partida arrancaría con la cola vacía y el turnado no empezaría. El enemigo actúa entre héroe y soldado (velocidades del doc 010). | [main-la_cadena_de_startup_ordena_la_iniciativa.svg](bateria-tests/main-la_cadena_de_startup_ordena_la_iniciativa.svg) |
| `la_escena_no_toca_tesoreria_ni_tablero` | Tras `configurar_escena` **sola**: tesorería a 0 y `TableroTactico.casillas` vacío | Contrato de responsabilidad: `configurar_escena` crea cámara y la ficha del enemigo, pero el oro lo reparte `desplegar_desde_reserva` y el mapa lo rellena `dibujar_tablero_inicial` (sistemas hermanos de la cadena). Si `configurar_escena` empezara a repartir dinero o pisar casillas, dos sistemas entrarían al mismo recurso y la contabilidad se rompería en silencio. | [main-la_escena_no_toca_tesoreria_ni_tablero.svg](bateria-tests/main-la_escena_no_toca_tesoreria_ni_tablero.svg) |
| `toda_unidad_de_la_escena_lleva_experiencia` | Las 3 unidades (reserva + enemigo) llevan `Estadisticas` **y** `Experiencia`, con `xp_actual == 0` y `nivel == 0` | Guarda contra el descarte silencioso de daño: `procesar_combate` aplica el golpe con `(&mut Estadisticas, &mut Experiencia)`; a una unidad sin `Experiencia` el `get_mut` devuelve `Err` y el `if let Ok` se lo traga **sin traza** — fue el bug del enemigo del doc 010. El despliegue de la reserva (plan 066) también da `Experiencia` a cada veterano, así que la guarda se cumple para las tres. | [main-toda_unidad_de_la_escena_lleva_experiencia.svg](bateria-tests/main-toda_unidad_de_la_escena_lleva_experiencia.svg) |
| `el_enemigo_de_la_escena_muere_en_tres_golpes` | **Integración end-to-end**: la cadena real `gatillo_golpe → procesar_combate → limpiar_cola_iniciativa → gestionar_bajas` sobre las unidades de la escena — golpe 1 deja al enemigo en 29 HP (+10 XP al héroe), golpe 2 en 8 HP, golpe 3 lo mata: sale de la cola de iniciativa (purga del doc 011), despawn y 70 XP | Regresión de **raíz** del bug del doc 010: la guarda comprueba que el componente *existe*, este test comprueba que el daño **fluza**. Fija los números sobre el mapa procedural de campaña (plan 078): el héroe nace en Llanura `(0,1)` y el enemigo defiende desde Bosque `(1,0)` (+5), así cada golpe vale round(25 × 1.25) − 10 = **21** (+25 % de rasgo Infantería Ligera vs Distancia, sin bono de altura) — muerte en **3** clics y cola sin la víctima (doc 011). Fija el contrato completo de la purga (plan 050): `indice_actual == 0`, orden `[héroe, soldado]` y 0 cierres de ronda. | [main-el_enemigo_de_la_escena_muere_en_tres_golpes.svg](bateria-tests/main-el_enemigo_de_la_escena_muere_en_tres_golpes.svg) |
| `el_heroe_activo_muere_y_el_turno_pasa_al_enemigo` | **Integración**: el enemigo abate al héroe **activo** (vida puesta a 1; daño real `18 − 10 = 8` — sin ventaja de rasgo, Distancia no vence a Infantería, y sin bono de terreno: el héroe nace en **Llanura** en el mapa procedural) → despawn de la ficha azul, cola `[enemigo, soldado]`, `indice_actual == 0` apuntando al enemigo, 0 cierres de ronda y +50 XP de last-hit al enemigo | Fija la rama de `limpiar_cola_iniciativa` que ningún test tocaba: víctima == activa y **no** última → **ninguna** rama de reajuste dispara y el turno pasa implícitamente al siguiente de la cola (doc 011 §3). Con el mapa procedural (plan 078) el héroe nace en la llanura `(0,1)`, sin +8 de defensa por terreno: el golpe vale 8 y la herida previa se pone a 1 HP para que siga siendo letal. A nivel unitario esa rama sigue sin test en el Bloque 7 de `game_systems`, así que esta batería es quien la fija. | [main-el_heroe_activo_muere_y_el_turno_pasa_al_enemigo.svg](bateria-tests/main-el_heroe_activo_muere_y_el_turno_pasa_al_enemigo.svg) |
| `el_last_hit_subde_nivel_en_el_mismo_frame` | **Integración de la subida de nivel** (plan 067 / GDD 04): héroe con XP pre-fijada a 90 → golpe 1 (+10 = 100) **sube a nivel 1 en el mismo fotograma** (bonos de héroe +15/+4/+2, curación topada en 115/115, un `EventoSubidaNivel`); golpe 2 con las stats post-subida (26 de daño) deja al enemigo en 3 HP y el golpe 3 lo mata (+50 XP → 60, sin segundo nivel) con su purga de cola y despawn | Fija el contrato «mismo fotograma del golpe mortal» que exige el GDD 04: en producción el orden lo garantiza `procesar_subida_nivel.after(procesar_combate)` y la cadena espejada del test. Sin el orden explícito la subida podría llegar un frame tarde (deuda 2 del mapa). Los números unitarios de la subida (ramas héroe/regular, bucle multi-nivel, tope, puertas del query) viven en el [bloque 7 de la batería de combate](bateria-tests-combat-system.md); este test aporta la cadena real sobre las unidades de la escena. | [main-el_last_hit_subde_nivel_en_el_mismo_frame.svg](bateria-tests/main-el_last_hit_subde_nivel_en_el_mismo_frame.svg) |
| `la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel` | **End-to-end de victoria** (doc 027, plan 089): sobre la escena real, los tres golpes rematan al enemigo (misma cuenta: 21 + 21 + mortal) y la cadena de fin de batalla hace el resto — `verificar_fin_batalla` ve la baja por `RemovedComponents<Unidad>`, paga **+100** de oro sobre los 50 iniciales de la campaña nueva (**150**), avanza el mapa de 1 a 2, emite **un** `EventoGuardarCampana` y la transición a `Victoria` pinta el cartel (`OnEnter`) | Única batería que ejercita el fin de batalla **sobre las unidades y la escena reales** (el módulo `battle_end_system` lo prueba con fichas sintéticas): fija el cableado de producción —máquina de estados + resolución + cartel— contra el mapa procedural de campaña. La congelación del tablero y el F9 de la derrota viven en sus baterías ([battle_end_system](bateria-tests-battle-end-system.md) y [save_system](bateria-tests-save-system.md)). | [main-la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel.svg](bateria-tests/main-la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel.svg) |
| `el_enemigo_tiene_sus_estadisticas` | El enemigo de `(1,0)`: vida 50/50, velocidad 12, PA 2/2, `PerfilCombate { 18, 5, [Distancia], bando: false }`, `Elevacion::Llanura` y `Transform` sobre el píxel de `(1,0)` con Z=10 | Fija los números de diseño del único enemigo de la escena (el resto de la batería cubre héroe y soldado). Sin este test, cambiar su vida o su bando altersaría la promesa del doc 010 («dos clics») sin que ningún test lo note. | [main-el_enemigo_tiene_sus_estadisticas.svg](bateria-tests/main-el_enemigo_tiene_sus_estadisticas.svg) |
| `el_capitan_con_ventaja_lleva_su_perfil` | El despachador con `IaConVentaja` spawnea al «capitán emboscado» en `(1,0)`: 65/65 HP, velocidad 16, PA 2/2, `PerfilCombate { 20, 7, 1, [Cabelleria], bando: false }`, `Elevacion::Montana` y `Transform` Z=10 con `Experiencia` | Fija el perfil de ventaja del plan 080 en sus cuatro ejes táctiles (iniciativa, triángulo de rasgos, altura y estadísticas): sin este test, cambiar cualquiera de ellos no lo nota nadie. | [main-el_capitan_con_ventaja_lleva_su_perfil.svg](bateria-tests/main-el_capitan_con_ventaja_lleva_su_perfil.svg) |
| `el_escenario_actual_sigue_generando_al_enemigo_de_always` | `ESCENARIO_INICIAL == Actual` y el despachador con `Actual` conserva al enemigo del doc 010: 50/50, velocidad 12, 18/5 `[Distancia]`, `Llanura` | Guarda la otra cara del flag: conmutar el escenario no puede cambiar en silencio la escena de siempre ni la promesa del doc 010; es el ancla de la rama vieja del despachador. | [main-el_escenario_actual_sigue_generando_al_enemigo_de_always.svg](bateria-tests/main-el_escenario_actual_sigue_generando_al_enemigo_de_always.svg) |
| `el_capitan_abre_la_linea_de_tiempo` | Con el capitán (16) y héroe/soldado sintéticos (15/10), `calcular_linea_de_tiempo` deja la cola `[capitán, héroe, soldado]` con `indice_actual = 0` | Fija la ventaja táctica real del escenario: la IA actúa **antes** que el héroe y golpea en el primer turno de la batalla; el orden de hoy (héroe abría) queda invertido. | [main-el_capitan_abre_la_linea_de_tiempo.svg](bateria-tests/main-el_capitan_abre_la_linea_de_tiempo.svg) |

![la_escena_crea_camara_y_tres_unidades](bateria-tests/main-la_escena_crea_camara_y_tres_unidades.svg)

*`la_escena_crea_camara_y_tres_unidades`: tras el `update()` inicial hay 1 `Camera2d` y 3 `Unidad` — la escuadra de la reserva (héroe + arquero de `desplegar_desde_reserva`) y el enemigo del doc 010 — el piso de todo lo demás.*

![el_heroe_y_el_soldado_tienen_sus_estadisticas](bateria-tests/main-el_heroe_y_el_soldado_tienen_sus_estadisticas.svg)

*`el_heroe_y_el_soldado_tienen_sus_estadisticas`: la escuadra base de la reserva — héroe `(0,1)` vel 15 exento de mantenimiento y **en la llanura (Llanura)**; soldado/arquero `(0,2)` vel 10 con mantenimiento 10 y **Llanura**; PA 2/2 y `Transform` sobre `a_pixel` con Z=10.*

![las_fichas_usan_malla_y_materiales_creados](bateria-tests/main-las_fichas_usan_malla_y_materiales_creados.svg)

*`las_fichas_usan_malla_y_materiales_creados`: 3 mallas (hexágono del tablero, círculo del enemigo, círculo de la reserva) + 8 materiales (los cinco de bioma del tablero procedural —llanura, bosque, montaña, agua, casa—, azul, verde y rojo); las tres fichas llevan `Mesh2d` y su `MeshMaterial2d`.*

![la_cadena_de_startup_ordena_la_iniciativa](bateria-tests/main-la_cadena_de_startup_ordena_la_iniciativa.svg)

*`la_cadena_de_startup_ordena_la_iniciativa`: la cadena real de `Startup` (escena + tablero + reserva + línea de tiempo) → cola `[héroe(15), enemigo(12), soldado(10)]`, `indice_actual = 0`: el héroe abre la partida y el enemigo actúa entre ambos.*

![la_escena_no_toca_tesoreria_ni_tablero](bateria-tests/main-la_escena_no_toca_tesoreria_ni_tablero.svg)

*`la_escena_no_toca_tesoreria_ni_tablero`: dinero 0 y tablero vacío — el oro y el mapa son de `dibujar_tablero_inicial`.*

![toda_unidad_de_la_escena_lleva_experiencia](bateria-tests/main-toda_unidad_de_la_escena_lleva_experiencia.svg)

*`toda_unidad_de_la_escena_lleva_experiencia`: las 3 unidades llevan `Estadisticas` y `Experiencia` a cero — sin este segundo componente, `procesar_combate` descarta el daño en silencio (el bug del enemigo del doc 010).*

![el_enemigo_de_la_escena_muere_en_tres_golpes](bateria-tests/main-el_enemigo_de_la_escena_muere_en_tres_golpes.svg)

*`el_enemigo_de_la_escena_muere_en_tres_golpes`: cadena real de combate sobre las unidades de la escena en el mapa procedural — golpe 1: 50→29 HP (+10 XP); golpe 2: 29→8 HP; golpe 3: `EventoUnidadEliminada` → purga de la cola (doc 011) → despawn (+50 XP → 70). Cada golpe vale 21 (round(25 × 1.25) − 10: rasgo Infantería Ligera vs Distancia, enemigo en Bosque +5, sin altura). La purga deja el contrato completo: índice intacto (la víctima iba detrás), orden `[héroe, soldado]` y sin cierre de ronda. El doc 010 §4 y el doc 011, verificados.*

![el_heroe_activo_muere_y_el_turno_pasa_al_enemigo](bateria-tests/main-el_heroe_activo_muere_y_el_turno_pasa_al_enemigo.svg)

*`el_heroe_activo_muere_y_el_turno_pasa_al_enemigo`: el enemigo abate al héroe **activo** con 8 de daño real (`18 − 10`: sin ventaja de rasgo ni de terreno — el héroe nace en Llanura en el mapa procedural) → la purga lo saca de la cola, el índice no se toca y el turno pasa implícitamente al enemigo; sin cierre de ronda (doc 011 §3).*

![el_last_hit_subde_nivel_en_el_mismo_frame](bateria-tests/main-el_last_hit_subde_nivel_en_el_mismo_frame.svg)

*`el_last_hit_subde_nivel_en_el_mismo_frame`: con 90 XP pre-fijadas, el golpe 1 (+10) cierra el umbral 100 y el héroe sube **en el mismo fotograma** — nivel 1, xp 0, vida 115/115, dano 29, defensa 12 y un `EventoSubidaNivel`; el golpe 2 con stats post-subida (26) deja al enemigo en 3 HP y el golpe 3 lo mata (+50 XP → 60, sin segundo nivel) con su purga de cola y despawn.*

![la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel](bateria-tests/main-la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel.svg)

*`la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel`: los tres golpes matan al enemigo de la escena → `verificar_fin_batalla` paga +100 de oro (150 sobre los 50 del despliegue base), avanza la campaña al mapa 2, emite un único `EventoGuardarCampana` y el `OnEnter(Victoria)` pinta el cartel de resultado.*

![el_enemigo_tiene_sus_estadisticas](bateria-tests/main-el_enemigo_tiene_sus_estadisticas.svg)

*`el_enemigo_tiene_sus_estadisticas`: la ficha roja de `(1,0)` nace con 50/50 HP, velocidad 12, PA 2/2, perfil de Distancia 18/5 sin bando jugador, llanura y `Transform` con Z=10.*

![el_capitan_con_ventaja_lleva_su_perfil](bateria-tests/main-el_capitan_con_ventaja_lleva_su_perfil.svg)

*`el_capitan_con_ventaja_lleva_su_perfil`: el despachador con `IaConVentaja` spawnea al capitán en `(1,0)` con 65/65 HP, velocidad 16 (abre la batalla), 20/7 `[Cabelleria]`, `Montana` (+15% de altura) y Z=10.*

![el_escenario_actual_sigue_generando_al_enemigo_de_always](bateria-tests/main-el_escenario_actual_sigue_generando_al_enemigo_de_always.svg)

*`el_escenario_actual_sigue_generando_al_enemigo_de_always`: `const ESCENARIO_INICIAL = Actual` despacha a `spawn_enemigo_actual` — 50/18/5 `[Distancia]` en Llanura: la escena del doc 010 intacta.*

![el_capitan_abre_la_linea_de_tiempo](bateria-tests/main-el_capitan_abre_la_linea_de_tiempo.svg)

*`el_capitan_abre_la_linea_de_tiempo`: barras de velocidad ordenadas — capitán 16, héroe 15, soldado 10: `orden_unidades[0]` es el capitán y el turno empieza por él.*

## Decisiones de andamiaje

- **`Startup` en tests, no `Update`**: `cadena_startup(&mut app)` registra la cadena real de
  `Startup` y un `app.update()` reproduce el arranque (Bevy corre `Startup` en el primer
  `update()`); no hace falta invocar el schedule a mano.
- **Assets a mano**: `MinimalPlugins` no trae `AssetPlugin`, así que `app_escena()` inicializa
  `Assets<Mesh>` y `Assets<ColorMaterial>` — mismo patrón documentado en la batería de
  `render_system` (`app_render()`).
- **Identidad por posición, no por `Entity`**: los ids de Bevy no son predecibles entre
  spawns; `entidad_unidad_en` busca por `PosicionHex` y afirma unicidad, así el test no se
  acopla al orden interno del `Commands`.
- **Comparación de `f32` con tolerancia `1e-3`**: el test recalcula `a_pixel` con la misma
  fórmula que el sistema; el margen evita falsos fallos por redondeo (igual que
  `hex_grid::tests`).
- **La cadena completa de `Startup` en todos los tests de escena**: desde el plan 066 cada test
  registra `cadena_startup` (los cuatro sistemas encadenados), porque las tropas del jugador ya no
  las spawnea `configurar_escena` sino `desplegar_desde_reserva`. La excepción es
  `la_escena_no_toca_tesoreria_ni_tablero`, que registra `configurar_escena` **sola** para probar
  su contrato de responsabilidad aislado; la cadena de combate
  (`gatillo_golpe → procesar_combate → procesar_subida_nivel → limpiar_cola_iniciativa →
  gestionar_bajas → contador_fins_de_ronda → contador_subidas`) se añade encima con
  `app_escena_con_combate()`.
- **Aserciones por estado, no por logs**: `configurar_escena` no traza; los tests comprueban
  componentes y recursos directamente.
- **La máquina de estados se monta a mano en el end-to-end de victoria** (plan 089):
  `la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel` añade `StatesPlugin` +
  `init_state::<EstadoPartida>()` + `verificar_fin_batalla` + los `OnEnter/OnExit(Victoria)` del
  cartel —el cableado de producción— porque `app_escena()` no registra sistemas de fin de batalla.
  El resto de tests de la batería no necesitan `init_state`: no registran sistemas congelados por
  `run_if(EnCombate)`.

## Qué NO cubre todavía

- **El interior de `dibujar_tablero_inicial` y `desplegar_desde_reserva`**: aquí se ejercitan
  **encadenados** (el tablero se rellena y la reserva despliega), pero sus baterías propias viven
  en [`render_system`](bateria-tests-render-system.md) (las 61 casillas del disco procedural) y
  [`save_system`](bateria-tests-save-system.md) (bloque 4 del despliegue: escuadra base, carga del
  `.ron`, fatiga, desbaje y archivo corrupto). Lo que aporta esta batería es que la cadena completa
  arranque junta y sobre ella se apoyan la iniciativa y el combate end-to-end.
- **El respawn procedural tras la victoria**: `procesar_siguiente_batalla` devuelve a `EnCombate`
  pero **no regenera el tablero** —el respawn procedural del mapa al desplegar es territorio del
  [doc 028](../Parte2-motor-ia/) (fuera de alcance del 027; nota apuntada en el plan 089).
- **La ventana real y el `LogPlugin`**: los tests son headless (`MinimalPlugins`); la
  configuración de trazas de `main.rs` (nivel INFO, filtro del crate) se verifica a mano con
  `cargo run`.
- **Unidades futuras**: `calcular_linea_de_tiempo` vive en `Startup`, así que las unidades que
  spawnen después (oleadas del 030) **no entrarán en la cola** — nota de diseño apuntada en el
  plan 041, no un test. El enemigo del doc 010 ya está en la escena desde el plan 046 (spawn
  estático, no oleada).
- **La lógica de combate en profundidad**: rasgos, altura y flanqueo se testean en la
  [batería de combate](bateria-tests-combat-system.md) con unidades sintéticas; lo que aporta
  esta batería es que la cadena se ejercita sobre **las unidades reales de la escena**
  (`el_enemigo_de_la_escena_muere_en_tres_golpes`, plan 047 readaptado en el 078) y que los números del enemigo
  quedan fijados (`el_enemigo_tiene_sus_estadisticas`).
- **La purga de la `ColaIniciativa` ya existe y se ejercita end-to-end aquí** (planes 049 y
  050: muerte del enemigo detrás de la activa y muerte de la activa con traspaso de turno);
  lo que sigue sin cubrirse son las **unidades que entran en la cola después del `Startup`** —
  `calcular_linea_de_tiempo` solo corre al arrancar, así que un refuerzo spawnado a mitad de
  partida no entraría en la línea de tiempo (deuda apuntada en el mapa ECS). Los 5 casos
  unitarios de la purga viven en el [Bloque 7 de `game_systems`](bateria-tests-game-systems.md);
  la rama «víctima == activa y no última» no tiene test unitario (fuera de alcance del plan
  050): esta batería es quien la fija, a nivel de escena.

## Relación con el resto del proyecto

- Paso implementado: [001 — Configuración y ventana](../Parte1-Esqueleto/001-guia-configuracion.md) (arranque de la app) y el esqueleto ECS del [003](../Parte1-Esqueleto/003-Arquitectura-ecs.md).
- Sistemas hermanos de la cadena de `Startup`: [batería de `render_system`](bateria-tests-render-system.md) (`dibujar_tablero_inicial`) y [batería de `game_systems`](bateria-tests-game-systems.md) (`calcular_linea_de_tiempo`, Bloque 1).
- Purga de cola (`limpiar_cola_iniciativa`, doc 011): sus 5 casos unitarios están en el [Bloque 7 de `game_systems`](bateria-tests-game-systems.md); esta batería aporta los end-to-end sobre la escena real (planes 049 y 050).
- Fin de batalla (doc 027, plan 089): la resolución, el cartel y la congelación viven en la [batería de `battle_end_system`](bateria-tests-battle-end-system.md) con fichas sintéticas; esta batería aporta el **end-to-end sobre la escena real** (`la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel`). El F9 de la derrota se verifica en la [batería de `save_system`](bateria-tests-save-system.md).
- Ciclo día/noche (`actualizar_entorno_ronda`, doc 014): **registrado en la cadena `Update` de `main.rs` desde el plan 062** (deuda del 059 pagada; no requiere test aquí — el sistema tiene batería propia). Sus tests unitarios viven en la [batería de `environment_system`](bateria-tests-environment-system.md) (bloque 5) y su cara visual en el bloque 4.d de la batería de `render_system`.
- Mapa de quién registra qué: [`doc/arquitectura/readme.md`](../arquitectura/readme.md).