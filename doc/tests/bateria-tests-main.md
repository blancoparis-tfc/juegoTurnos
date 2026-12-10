# Batería de tests de `main.rs` (arranque)

> **Estado: ✅ implementada — 9 tests** en `main::tests` (de 170 totales del crate). Cubren el
> sistema `configurar_escena` del schedule `Startup`: cámara, las tres unidades iniciales
> (héroe, soldado y el enemigo de prueba del doc 010) con sus números de diseño, los assets de
> malla/materiales que hacen las fichas visibles, la integración con `calcular_linea_de_tiempo`
> (la cola nace ordenada), el contrato de responsabilidad (la escena no toca tesorería ni
> tablero), la **guarda de `Experiencia`** que evita el descarte silencioso de daño, la
> **integración de muerte end-to-end** con su contrato de purga completo: el enemigo de la
> escena real muere en dos golpes (`procesar_combate` + `gestionar_bajas`, plan 047; índice,
> orden superviviente y sin cierre de ronda, plan 050) y **la muerte de la unidad activa**
> pasa el turno al enemigo (plan 050).

> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con
> [`verificar-1a1.py`](verificar-1a1.py)).

Esta es la primera batería del **arranque de la partida**: documenta lo que ocurre en el
primer `update()` de la app real (`src/main.rs`), donde `Startup` encadena
`configurar_escena → dibujar_tablero_inicial → calcular_linea_de_tiempo`. Es el paso de
«Hola mundo jugable» del esqueleto: sin escena no hay nada que testear del resto del juego.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test --bin hex_tactics            # solo la batería de main.rs
cargo test                             # el crate entero (118 tests)
```

## El andamiaje: qué es y por qué existe

Los tests montan un `App` aislado con `MinimalPlugins` (regla del repo: **nunca
`DefaultPlugins`** en tests — abriría ventana y audio) y registran `configurar_escena` en
`Startup`, igual que hace `main.rs`. Dos piezas:

| Pieza | Qué es | Por qué |
|---|---|---|
| `app_escena()` | `App::new() + MinimalPlugins` + los 2 recursos de assets (`Assets<Mesh>`, `Assets<ColorMaterial>`) + los 3 recursos de juego (`TesoreriaJugador`, `TableroTactico`, `ColaIniciativa`) | `MinimalPlugins` no trae `AssetPlugin`, así que los `Assets` que pide el sistema se inicializan a mano — mismo patrón que `app_render()` en la batería de `render_system`. Los recursos de juego se inicializan también para poder afirmar sobre ellos (contrato de responsabilidad). App **nueva por test**: cero filtraciones de estado. |
| `entidad_unidad_en(app, coord)` | Devuelve la `Entity` con `Unidad` + `PosicionHex == coord`, afirmando que hay una sola | Las tres fichas de la escena están en `(0,1)`, `(0,2)` y `(1,0)`, así que la coordenada identifica una unidad sin depender del orden de spawn (los `Entity` de Bevy no son predecibles). |
| `GolpePendiente` + `gatillo_golpe` | Recurso con la orden de ataque y sistema que escribe el `EventoAtaque` delante de `procesar_combate` y se elimina a sí mismo | Mismo patrón que `OrdenPrueba` en la [batería de combate](bateria-tests-combat-system.md): el golpe no se repite en fotogramas siguientes. Los mensajes escritos por un sistema anterior de la misma corrida son legibles por los posteriores (cursor por sistema de `MessageReader`, verificado con bevy-manual 0.20.1). |
| `app_escena_con_combate()` | `app_escena()` + `add_message` de `EventoAtaque`, `EventoUnidadEliminada` y `EventoFinRondaGlobal` + `init_resource` del espía + cadena `Update` `gatillo_golpe → procesar_combate → limpiar_cola_iniciativa → gestionar_bajas → contador_fins_de_ronda` | Permite golpear **las unidades reales de la escena**: es la primera vez que la cadena de combate se ejercita sobre lo que produce `configurar_escena`, no sobre un andamiaje propio. |
| `FinsDeRondaDetectados` + `contador_fins_de_ronda` | Recurso contador (`cantidad`) + sistema espía al final de la cadena: acumula los `EventoFinRondaGlobal` de la corrida | Mismo patrón que el `FinsDeRondaDetectados` del Bloque 7 de `game_systems`: permite afirmar que la purga de la cola **no** cierra ronda cuando la víctima no era la última (doc 011 §3). Los ve en el mismo fotograma (cursor por sistema de `MessageReader`). |

El orden de los sistemas se fija con `.chain()` en el test de integración: los `Commands` de
`configurar_escena` se aplican entre sistemas encadenados (verificado contra Bevy 0.20.1 con
bevy-manual: `ApplyDeferred` corre entre sistemas con dependencia directa), así que
`calcular_linea_de_tiempo` ya ve las unidades spawnadas. En el juego real ese orden lo
garantiza la cadena de `Startup` en `main.rs`.

## Los 9 tests

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `la_escena_crea_camara_y_tres_unidades` | Tras el `update()` inicial: exactamente 1 `Camera2d` y 3 `Unidad` (héroe, soldado y el enemigo del doc 010) | Es el piso de todo lo demás: sin cámara no hay picking (`detectar_clic_tablero`) y sin las tres unidades no hay partida ni combate contextual que probar. Si `configurar_escena` dejara de spawnear algo, el juego arrancaría en blanco sin error visible. | [main-la_escena_crea_camara_y_tres_unidades.svg](bateria-tests/main-la_escena_crea_camara_y_tres_unidades.svg) |
| `el_heroe_y_el_soldado_tienen_sus_estadisticas` | Héroe en `(0,1)` con velocidad 15, `es_heroe` y mantenimiento 0; soldado en `(0,2)` con velocidad 10, no-héroe y mantenimiento 10; PA 2/2 en ambos; `Transform` en el centro en píxel de su casilla con Z=10 | Fija los números de diseño de la escena inicial (quién actúa primero, quién paga mantenimiento, en qué casilla nace cada uno) y la capa Z de las fichas. Un valor cambiado aquí alteraría el orden de la iniciativa y la economía sin que lo note nadie en la ventana. | [main-el_heroe_y_el_soldado_tienen_sus_estadisticas.svg](bateria-tests/main-el_heroe_y_el_soldado_tienen_sus_estadisticas.svg) |
| `las_fichas_usan_malla_y_materiales_creados` | Cada ficha lleva `Mesh2d` + `MeshMaterial2d`; los assets suman 1 malla (círculo compartido) y 3 materiales (azul héroe, verde soldado, rojo enemigo) | Contrato de visibilidad: las fichas se dibujan con los assets que crea el propio sistema. Si alguien duplicara la malla por ficha (o forgettera el material), la escena se rompería en render sin fallar en lógica. | [main-las_fichas_usan_malla_y_materiales_creados.svg](bateria-tests/main-las_fichas_usan_malla_y_materiales_creados.svg) |
| `la_cadena_de_startup_ordena_la_iniciativa` | **Integración**: `configurar_escena` + `calcular_linea_de_tiempo` encadenados → cola `[héroe(15), enemigo(12), soldado(10)]` con `indice_actual = 0` | Es la primera vez que se prueba el **orden real de arranque**: los `Commands` deben aplicarse entre los sistemas encadenados para que la cola vea las unidades. Si el flush cambiara, la partida arrancaría con la cola vacía y el turnado no empezaría. El enemigo actúa entre héroe y soldado (velocidades del doc 010). | [main-la_cadena_de_startup_ordena_la_iniciativa.svg](bateria-tests/main-la_cadena_de_startup_ordena_la_iniciativa.svg) |
| `la_escena_no_toca_tesoreria_ni_tablero` | Tras `configurar_escena`: tesorería a 0 y `TableroTactico.casillas` vacío | Contrato de responsabilidad: la escena crea cámara y fichas, pero el oro y el mapa los gestiona `dibujar_tablero_inicial` (sistema hermano de la cadena). Si `configurar_escena` empezara a repartir dinero o pisar casillas, dos sistemas entrarían al mismo recurso y la contabilidad se rompería en silencio. | [main-la_escena_no_toca_tesoreria_ni_tablero.svg](bateria-tests/main-la_escena_no_toca_tesoreria_ni_tablero.svg) |
| `toda_unidad_de_la_escena_lleva_experiencia` | Las 3 unidades llevan `Estadisticas` **y** `Experiencia`, con `xp_actual == 0` y `nivel == 0` | Guarda contra el descarte silencioso de daño: `procesar_combate` aplica el golpe con `(&mut Estadisticas, &mut Experiencia)`; a una unidad sin `Experiencia` el `get_mut` devuelve `Err` y el `if let Ok` se lo traga **sin traza** — fue el bug del enemigo del doc 010 (dos clics y no moría porque `configurar_escena` no le daba `Experiencia`). Los tests de combate pasaban porque su andamiaje sí lo añade. | [main-toda_unidad_de_la_escena_lleva_experiencia.svg](bateria-tests/main-toda_unidad_de_la_escena_lleva_experiencia.svg) |
| `el_enemigo_de_la_escena_muere_en_dos_golpes` | **Integración end-to-end**: la cadena real `gatillo_golpe → procesar_combate → limpiar_cola_iniciativa → gestionar_bajas` sobre las unidades de `configurar_escena` — golpe 1 deja al enemigo en 20 HP (+10 XP al héroe), golpe 2 lo mata: sale de la cola de iniciativa (purga del doc 011), despawn y 60 XP | Regresión de **raíz** del bug del doc 010: la guarda comprueba que el componente *existe*, este test comprueba que el daño **fluza**. Los 20 tests de combate usan su propio andamiaje; si la escena volviera a spawnear una unidad sin `Experiencia` (o con números que no cuadren), este test falla. Fija además los números del doc 010 §4: 30 de daño por golpe (25 × 1.40 − 5), muerte en 2 clics y cola de iniciativa sin la víctima (doc 011, plan 049). Fija el contrato completo de la purga (plan 050): `indice_actual == 0`, orden `[héroe, soldado]` y 0 cierres de ronda. | [main-el_enemigo_de_la_escena_muere_en_dos_golpes.svg](bateria-tests/main-el_enemigo_de_la_escena_muere_en_dos_golpes.svg) |
| `el_heroe_activo_muere_y_el_turno_pasa_al_enemigo` | **Integración**: el enemigo abate al héroe **activo** (vida puesta a 5; daño real 18 − 10 = 8, sin ventaja de rasgo —Distancia no vence a Infantería— ni de altura —Llanura < Colina—) → despawn de la ficha azul, cola `[enemigo, soldado]`, `indice_actual == 0` apuntando al enemigo, 0 cierres de ronda y +50 XP de last-hit al enemigo | Fija la rama de `limpiar_cola_iniciativa` que ningún test tocaba: víctima == activa y **no** última → **ninguna** rama de reajuste dispara y el turno pasa implícitamente al siguiente de la cola (doc 011 §3). Es el caso más habitual de una partida real (el héroe cae en su primer turno); a nivel unitario esa rama sigue sin test en el Bloque 7 de `game_systems` (fuera de alcance del plan 050), así que esta batería es quien la fija. | [main-el_heroe_activo_muere_y_el_turno_pasa_al_enemigo.svg](bateria-tests/main-el_heroe_activo_muere_y_el_turno_pasa_al_enemigo.svg) |
| `el_enemigo_tiene_sus_estadisticas` | El enemigo de `(1,0)`: vida 50/50, velocidad 12, PA 2/2, `PerfilCombate { 18, 5, [Distancia], bando: false }`, `Elevacion::Llanura` y `Transform` sobre el píxel de `(1,0)` con Z=10 | Fija los números de diseño del único enemigo de la escena (el resto de la batería cubre héroe y soldado). Sin este test, cambiar su vida o su bando altersaría la promesa del doc 010 («dos clics») sin que ningún test lo note. | [main-el_enemigo_tiene_sus_estadisticas.svg](bateria-tests/main-el_enemigo_tiene_sus_estadisticas.svg) |

![la_escena_crea_camara_y_tres_unidades](bateria-tests/main-la_escena_crea_camara_y_tres_unidades.svg)

*`la_escena_crea_camara_y_tres_unidades`: tras el `update()` inicial hay 1 `Camera2d` y 3 `Unidad` (héroe, soldado y el enemigo del doc 010) — el piso de todo lo demás.*

![el_heroe_y_el_soldado_tienen_sus_estadisticas](bateria-tests/main-el_heroe_y_el_soldado_tienen_sus_estadisticas.svg)

*`el_heroe_y_el_soldado_tienen_sus_estadisticas`: héroe `(0,1)` vel 15 exento de mantenimiento; soldado `(0,2)` vel 10 con mantenimiento 10; PA 2/2 y `Transform` sobre `a_pixel` con Z=10.*

![las_fichas_usan_malla_y_materiales_creados](bateria-tests/main-las_fichas_usan_malla_y_materiales_creados.svg)

*`las_fichas_usan_malla_y_materiales_creados`: 1 malla de círculo compartida + 3 materiales (azul, verde y rojo enemigo); las tres fichas llevan `Mesh2d` y su `MeshMaterial2d`.*

![la_cadena_de_startup_ordena_la_iniciativa](bateria-tests/main-la_cadena_de_startup_ordena_la_iniciativa.svg)

*`la_cadena_de_startup_ordena_la_iniciativa`: cadena encadenada → cola `[héroe(15), enemigo(12), soldado(10)]`, `indice_actual = 0`: el héroe abre la partida y el enemigo actúa entre ambos.*

![la_escena_no_toca_tesoreria_ni_tablero](bateria-tests/main-la_escena_no_toca_tesoreria_ni_tablero.svg)

*`la_escena_no_toca_tesoreria_ni_tablero`: dinero 0 y tablero vacío — el oro y el mapa son de `dibujar_tablero_inicial`.*

![toda_unidad_de_la_escena_lleva_experiencia](bateria-tests/main-toda_unidad_de_la_escena_lleva_experiencia.svg)

*`toda_unidad_de_la_escena_lleva_experiencia`: las 3 unidades llevan `Estadisticas` y `Experiencia` a cero — sin este segundo componente, `procesar_combate` descarta el daño en silencio (el bug del enemigo del doc 010).*

![el_enemigo_de_la_escena_muere_en_dos_golpes](bateria-tests/main-el_enemigo_de_la_escena_muere_en_dos_golpes.svg)

*`el_enemigo_de_la_escena_muere_en_dos_golpes`: cadena real de combate sobre las unidades de la escena — golpe 1: 50→20 HP (+10 XP); golpe 2: `EventoUnidadEliminada` → purga de la cola (doc 011) → despawn (+50 XP → 60). La purga deja el contrato completo: índice intacto (la víctima iba detrás), orden `[héroe, soldado]` y sin cierre de ronda. El doc 010 §4 y el doc 011, verificados.*

![el_heroe_activo_muere_y_el_turno_pasa_al_enemigo](bateria-tests/main-el_heroe_activo_muere_y_el_turno_pasa_al_enemigo.svg)

*`el_heroe_activo_muere_y_el_turno_pasa_al_enemigo`: el enemigo abate al héroe **activo** con 8 de daño real (18 − 10) → la purga lo saca de la cola, el índice no se toca y el turno pasa implícitamente al enemigo; sin cierre de ronda (doc 011 §3).*

![el_enemigo_tiene_sus_estadisticas](bateria-tests/main-el_enemigo_tiene_sus_estadisticas.svg)

*`el_enemigo_tiene_sus_estadisticas`: la ficha roja de `(1,0)` nace con 50/50 HP, velocidad 12, PA 2/2, perfil de Distancia 18/5 sin bando jugador, llanura y `Transform` con Z=10.*

## Decisiones de andamiaje

- **`Startup` en tests, no `Update`**: `app.add_systems(Startup, configurar_escena)` + un
  `app.update()` reproduce el arranque real (Bevy corre `Startup` en el primer `update()`);
  no hace falta invocar el schedule a mano.
- **Assets a mano**: `MinimalPlugins` no trae `AssetPlugin`, así que `app_escena()` inicializa
  `Assets<Mesh>` y `Assets<ColorMaterial>` — mismo patrón documentado en la batería de
  `render_system` (`app_render()`).
- **Identidad por posición, no por `Entity`**: los ids de Bevy no son predecibles entre
  spawns; `entidad_unidad_en` busca por `PosicionHex` y afirma unicidad, así el test no se
  acopla al orden interno del `Commands`.
- **Comparación de `f32` con tolerancia `1e-3`**: el test recalcula `a_pixel` con la misma
  fórmula que el sistema; el margen evita falsos fallos por redondeo (igual que
  `hex_grid::tests`).
- **Un sistema por test** (salvo los de integración): cada test de escena registra solo
  `configurar_escena`; la cadena con `dibujar_tablero_inicial` se prueba en la batería de
  `render_system` y la de combate (`gatillo_golpe → procesar_combate → limpiar_cola_iniciativa
  → gestionar_bajas → contador_fins_de_ronda`) en `app_escena_con_combate()`.
- **Aserciones por estado, no por logs**: `configurar_escena` no traza; los tests comprueban
  componentes y recursos directamente.

## Qué NO cubre todavía

- **La cadena completa de `Startup`**: `dibujar_tablero_inicial` (9 casillas + recursos de
  mapa) se testea en la [batería de `render_system`](bateria-tests-render-system.md); aquí
  solo se afirma que `configurar_escena` **no** lo pisa.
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
  (`el_enemigo_de_la_escena_muere_en_dos_golpes`, plan 047) y que los números del enemigo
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
- Ciclo día/noche (`actualizar_entorno_ronda`, doc 014): **registrado en la cadena `Update` de `main.rs` desde el plan 062** (deuda del 059 pagada; no requiere test aquí — el sistema tiene batería propia). Sus tests unitarios viven en la [batería de `environment_system`](bateria-tests-environment-system.md) (bloque 5) y su cara visual en el bloque 4.d de la batería de `render_system`.
- Mapa de quién registra qué: [`doc/arquitectura/readme.md`](../arquitectura/readme.md).