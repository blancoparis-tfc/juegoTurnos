# Batería de tests de `render_system.rs`

Explicación de los 17 tests unitarios del módulo `render_system::tests` (en `src/render_system.rs`). Cubren las tres mitades del renderizado del tablero: el nacimiento del mapa de prueba (`dibujar_tablero_inicial`, sistema Startup que genera los 9 hexágonos de la rejilla 3×3 del paso 005), la sincronización de fichas (`sincronizar_visuales_unidades`, que traduce `PosicionHex` al `Transform` del sprite solo cuando la posición cambia; qué es exactamente ese «sprite» está en [`el-sprite.md`](../conceptos/ecs/el-sprite.md)) y la entrada del jugador (`detectar_clic_tablero`, que convierte un clic de ratón en una coordenada cúbica; el puente ventana → mundo está teórico en [camara-y-espacios-de-coordenadas.md](../conceptos/ecs/camara-y-espacios-de-coordenadas.md) y su mitad matemática, ya testea en la batería de `hex_grid`, bloque 7).

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test render_system::tests              # toda la batería
cargo test render_system::tests::nombre      # un test concreto
cargo test clic                              # solo el bloque 3 (los 8 tests de clic comparten prefijo)
```

## Decisiones de diseño

- **Tests inline (`#[cfg(test)] mod tests` dentro del archivo)**: igual que `hex_grid`, `game_systems` y `combat_system` — `hex_tactics` es un crate binario y Rust no permite tests de integración (`tests/`) contra un binario.
- **`MinimalPlugins` + `Assets` a mano**: los tests de sistemas Bevy nunca usan `DefaultPlugins` (abriría ventana y audio). `MinimalPlugins` no trae `AssetPlugin`, así que `app_render()` inicializa `Assets<Mesh>` y `Assets<ColorMaterial>` con `init_resource` — es todo lo que necesitan los `ResMut<Assets<…>>` de los sistemas para correr headless.
- **Se prueba el `World`, no la GPU**: no hay ventana ni framebuffer en los tests. Lo que se assertion es lo que el renderer *consumiría*: que cada casilla tenga `Mesh2d` + `MeshMaterial2d` + `Transform` con los handles y valores correctos. El dibujo real en pantalla lo valida la ventana del juego (doc 005, "ejemplos prácticos").
- **Colores comparados exactos, posiciones con tolerancia `1e-3`** (helper `casi_iguales`, el mismo de `hex_grid::tests`): el color del `ColorMaterial` es el literal `Color::srgb` almacenado sin operaciones flotantes intermedias, así que admite `==`; los píxeles salen de `a_pixel` (flotantes) y se comparan con margen.
- **El filtro `Changed<PosicionHex>` se fija observando el efecto**: en vez de meter las manos en los change-ticks de Bevy, el test mueve el `Transform` a mano entre dos `update()` y assertion que el sistema NO lo pisa en la segunda pasada. Es exactamente el contrato que necesitará la animación suave del doc 042.
- **La rejilla esperada se recalcula con el propio contrato del sistema**: el helper `casilla_en` re-aplica `a_pixel(RADIO_HEXAGONO)` por coordenada; si alguien cambia la fórmula de proyección (doc 005), los tests de aquí fallan al unísono con los de `hex_grid::tests` (bloque 6).
- **Se prueba el estado, no el log**: `detectar_clic_tablero` escribió primero solo un `info!` (🖱️), y un sistema que únicamente imprime no se puede assertar. Por eso existe el recurso `CasillaBajoCursor(pub Option<HexCoord>)`: es el contrato observable del clic y lo que leerá el paso 007. Se descartó capturar las trazas con un `Subscriber` de `tracing` en los tests — habrían quedado atados al texto literal del mensaje. El `info!` se conserva: sigue siendo la verificación en ventana del paso 006.
- **Andamiaje cámara + ventana headless**: `Camera2d` es solo un marcador y quien aporta el componente `Projection` es `bevy_core_pipeline`, que `MinimalPlugins` no trae; además `viewport_to_world_2d` lee `camera.computed.target_info`, que normalmente rellena el render world (inexistente en tests). El helper `con_camara` escribe a mano `Projection::Orthographic` (con `update()` + `clip_from_view`) y un `RenderTargetInfo` de 1280×720 a escala 1.0. Son detalles internos de Bevy 0.20.1 asumidos por el test: si un upgrade los cambia, fallan estos 8 tests y solo estos. Con ese andamiaje queda fijado el mapeo `mundo = (cx − 640, 360 − cy)`.
- **`ButtonInput` sin `InputPlugin`**: los tests hacen `init_resource::<ButtonInput<MouseButton>>` a mano y `press()` no se limpia nunca (nadie llama a `clear_pressed`), así que `just_pressed` seguiría siendo `true` en fotogramas siguientes. Ningún test pulsa dos veces ni depende de la limpieza; si algún día se añade `InputPlugin`, los tests siguen valiendo.

## Bloque 1 — `dibujar_tablero_inicial` (Startup)

| Test | Qué comprueba | Por qué importa |
|---|---|---|
| `dibujar_tablero_genera_nueve_casillas` | Tras un `update()` con el sistema en `Startup`, hay exactamente 9 entidades con `CasillaVisual` | El mapa de prueba es 3×3 (`q ∈ (0−r)..(3−r)`, r = 0..3); un off-by-one en los rangos del bucle cambia el tamaño del mundo sin abrir la ventana. |
| `casillas_tienen_malla_material_y_transform` | Las 9 llevan los tres componentes: `Mesh2d`, `MeshMaterial2d<ColorMaterial>` y `Transform` | Sin malla no se dibuja, sin material sale invisible/negro, sin transform flota en el origen. Es la "triple firma" de una casilla visible. |
| `casillas_en_posiciones_pixel_esperadas` | Cada hex `(q,r)` de la rejilla tiene una casilla en `a_pixel(RADIO_HEXAGONO)` (y todas están en Z = 0) | Une la aritmética cúbica con la proyección: si `a_pixel` o el bucle de generación se contradicen, el tablero sale con huecos o solapado. Con 9 casillas y 9 posiciones esperadas, coverage sin duplicados. |
| `solo_la_colina_es_marron` | 8 casillas con el color llanura `srgb(0.35, 0.55, 0.30)` y una única colina `srgb(0.55, 0.45, 0.30)`, situada sobre el pixel del hex `(0,1)` | El terreno de prueba (paso 005) es el germen del futuro `TableroTactico`: fija que la excepción de terreno es exactamente una casilla y en el sitio que dice el comentario del código. |
| `las_nueve_casillas_comparten_malla` | Las 9 referencian el mismo `Handle<Mesh>` | La geometría del hexágono se sube a la GPU una sola vez (comentario "1. Creamos la geométrica base"); una malla por casilla multiplicaría el trabajo del renderer en mapas reales. |

![La rejilla 3×3 generada con la colina (0,1) marcada y los asserts del bloque](bateria-tests/render-rejilla-3x3-colina.svg)

*Panel a: las 9 casillas con sus coordenadas cúbicas (verde = llanura, ámbar = la única colina); panel b: los valores exactos que assertion cada test — píxel `(43.3, -75.0)` para la colina, colores sRGB literales y malla compartida.*

## Bloque 2 — `sincronizar_visuales_unidades` (Update)

| Test | Qué comprueba | Por qué importa |
|---|---|---|
| `unidad_colocada_en_su_hex_con_z_10` | Una unidad recién spawnada (con `Transform` centinela `999,999,999`) queda en el primer `update()` en `a_pixel` de su hex, con Z = 10 | El despliegue inicial y el carga-guardado (F9 del doc 015) necesitan colocación instantánea: un componente recién añadido cuenta como `Changed`, así que el sistema los coloca aunque nadie haya "movido" nada. El Z = 10 es lo que pone la ficha por encima del suelo (Z = 0). El valor `999,999,999` es un *centinela imposible*: qué es y por qué no puede ser una coordenada real está explicado en [el-centinela-imposible.md](../conceptos/ecs/el-centinela-imposible.md). |
| `cambio_de_posicion_mueve_el_sprite` | Mutar `PosicionHex` (`get_mut`) y volver a `update()` re-sitúa el sprite en el nuevo hex | Es el camino por el que viaja cada movimiento táctico (doc 007): `game_systems` escribe la coordenada, este sistema la traduce a píxeles. Si el `Changed` no disparase, las fichas quedarían clavadas. |
| `sin_cambio_no_vuelve_a_mover` | Tras mutar el `Transform` a mano, un segundo `update()` sin tocar `PosicionHex` deja el `Transform` intacto | Es el contrato de rendimiento y el pre-requisito del doc 042 (animación suave): mientras la posición lógica no cambie, otro sistema puede mover el sprite libremente sin que este sistema lo pisotee cada fotograma. |
| `ignoradas_entidades_sin_unidad` | Ni el suelo (`CasillaVisual` con `Transform`) ni una entidad suelta con `PosicionHex` pero sin `Unidad` se mueven | El filtro `With<Unidad>` separa "fichas" de "casillas": sin él, el sistema teletransportaría el suelo entero a Z = 10 en cuanto una casilla tuviera `PosicionHex` (que es justo lo que hará el minimapa del doc 044). |

![Colocación instantánea de una unidad recién spawnada en (2,-1) con Z = 10](bateria-tests/render-unidad-z10.svg)

*Panel a: el hex `(2,-1)` con la ficha azul y sus seis vecinas en gris (solo hay una entidad en el `World`); panel b: los tres pasos del test — spawn con `Transform` centinela `999,999,999`, un único `update()` que ejecuta el sistema con sus dos filtros, y el `Transform` final `(129.90, 75.00, 10)` recalculado con `a_pixel` (el centinela de partida: [concepto](../conceptos/ecs/el-centinela-imposible.md)).*

![Mutar PosicionHex y volver a update(): el sprite salta del hex (-1,0) al (1,2)](bateria-tests/render-cambio-posicion.svg)

*Panel a: el salto del test sobre una rejilla de contexto — hex punteado `(-1,0)` donde estaba, hex cian `(1,2)` donde acaba; son 4 hexes de distancia, no una casilla vecina. Panel b: los dos fotogramas — `update()` nº1 coloca en `(-86.60, 0.00, 10)`, `get_mut::<PosicionHex>()` vuelve a marcar la posición como cambiada, `update()` nº2 la lleva a `(173.20, -150.00, 10)`. Aquí no hace falta valor centinela: ver [el-centinela-imposible.md](../conceptos/ecs/el-centinela-imposible.md).*

![Antes y después del Changed: el cambio de hex mueve el sprite; sin cambio, el Transform manual sobrevive](bateria-tests/render-sincronizar-antes-despues.svg)

*Panel a: la unidad salta del hex `(-1,0)` al `(1,2)` al mutar `PosicionHex` — el transform final es `a_pixel(1,2) = (173.2, -150.0, 10)`. Panel b: tras colocar la unidad, el test pinta el `Transform` a mano `(-123, -456, 7)` y un segundo `update()` no lo toca: `Changed<PosicionHex>` era falso.*

> La fórmula `a_pixel` proyectada está diagramada y testada en la batería de `hex_grid` ([bateria-tests-hex-grid.md](bateria-tests-hex-grid.md), bloque 6) y su inversa `desde_pixel` en el bloque 7 de esa misma batería — aquí solo se prueba que los sistemas las *usan* correctamente.

## Bloque 3 — `detectar_clic_tablero` (input)

El sistema recibe tres cosas y sale sin tocar nada si falta alguna: una pulsación `just_pressed` del botón izquierdo, una única ventana primaria y una única cámara `(&Camera, &GlobalTransform)`. Si las tres están, toma el cursor en **píxeles de ventana**, lo pasa a **coordenadas de mundo** con `viewport_to_world_2d` y cierra el ciclo con `HexCoord::desde_pixel`. El andamiaje de test (`app_clic`, `con_ventana`, `con_camara`, `pulsar_izquierda`) fija una ventana de 1280×720 a escala 1.0 y una cámara ortográfica 1:1 con sus píxeles: con la cámara en el origen, el mapeo queda `mundo = (cx − 640, 360 − cy)`.

| Test | Qué comprueba | Por qué importa |
|---|---|---|
| `clic_sin_pulsacion_no_selecciona_nada` | Con ventana y cámara listas pero sin `press()`, `CasillaBajoCursor` sigue en `None` tras `update()` | El primer `if` es el filtro de `just_pressed`: sin él el picking se reevaluaría cada fotograma y el simple hecho de mover el ratón cambiaría la selección. |
| `clic_sin_ventana_no_selecciona` | Pulsación y cámara presentes, pero sin entidad `Window + PrimaryWindow`: salida limpia, `None` | `q_ventana.single()` falla con 0 entidades; en headless (tests, servidor dedicado) no hay ventana y el sistema no debe panicar. |
| `clic_sin_camara_no_selecciona` | Ventana y pulsación presentes, sin cámara: `None` | Sin `(&Camera, &GlobalTransform)` no existe el puente ventana → mundo. Hoy `main.rs` no tiene cámara: este test documenta que el sistema está listo para cuando el doc 024 la añada. |
| `cursor_fuera_de_la_ventana_no_selecciona` | `set_cursor_position(None)` + pulsación: `None` | La API garantiza `cursor_position() == None` con el cursor fuera del área de la ventana (arrastre desde otra pantalla, alt-tab): no hay posición que convertir. |
| `clic_en_el_centro_de_un_hex_la_selecciona` | `(640, 360)` → mundo `(0, 0)` → `(0, 0, 0)`; y el centro exacto de `(0, 1, -1)` calculado con `a_pixel` → ventana `(683.30, 435.00)` → gana `(0, 1, -1)` | Es el caso feliz del paso 006: clic en el centro de una casilla = esa casilla. El segundo cursor no está fijado a mano, se deriva de `a_pixel(RADIO_HEXAGONO)`: si proyección e inversa se contradicen, este test lo pilla. |
| `clic_desplazado_selecciona_la_casilla_mas_cercana` | ±20 px del centro de `(1, 0, -1)` siguen eligiendo `(1, 0, -1)`; clic en `(683.30, 285.00)` (por encima del centro de la ventana) elige `(1, -1, 0)` | Fija las celdas de Voronoi alrededor del centro: un clic imperfecto no cambia de casilla. Y prueba el espejo de `y`: `cy` menor (más arriba en la ventana) es `y` mayor en el mundo, o sea `r` negativo. |
| `camara_desplazada_cambia_la_casilla` | Mismo cursor `(640, 360)` con la cámara en `(87, 0)`: el mundo bajo el cursor es `(87, 0)` y gana `(1, 0, -1)` | Es lo que necesitará arrastrar el mapa (doc 024): el picking debe seguir apuntando a la casilla correcta aunque la cámara se mueva, sin calcular el desplazamiento a mano. |
| `dos_camaras_no_selecciona_nada` | Dos entidades con cámara: `single()` falla y el clic se ignora | Fija el comportamiento actual, no lo desea: cuando el minimapa (doc 044) añada una segunda cámara, este test habrá que cambiarlo a propósito (igual que `obtener_vecino_envuelve_la_direccion` en la batería de `hex_grid`). |

![Sin pulsación, el sistema ni mira](bateria-tests/render-clic-sin-pulsacion.svg)

*Panel izquierdo: la ventana 1280×720 en sus propios píxeles (origen arriba-izquierda, `y` hacia abajo) con el cursor en el centro; panel derecho: el mundo con las casillas (origen en la cámara, `y` hacia arriba). Sin `press()` el primer `if` corta antes de consultar la ventana: `casilla_bajo.0` sigue en `None`.*

![Sin ventana primaria, single() falla y se sale](bateria-tests/render-clic-sin-ventana.svg)

*La ventana no existe (rectángulo tachado) aunque hay pulsación y cámara: `q_ventana.single()` devuelve `Err` con 0 entidades que cumplan la consulta y el sistema sale sin escribir en `CasillaBajoCursor`.*

![Sin camara no existe el puente ventana -> mundo](bateria-tests/render-clic-sin-camara.svg)

*Ventana y cursor perfectos, botón pulsado: sin `(&Camera, &GlobalTransform)` no hay conversión posible (la flecha verde entre paneles es justo lo que falta). En la app real tampoco hay cámara todavía — `main.rs` solo añade `DefaultPlugins` (doc 024).*

![Cursor fuera del area de la ventana: None](bateria-tests/render-clic-cursor-fuera.svg)

*El botón está pulsado pero `cursor_position()` no devuelve posición (cursor rojo, fuera del rectángulo válido): el bloque interior nunca entra y el recurso conserva su valor.*

![Clic en el centro de una casilla: esa casilla](bateria-tests/render-clic-centro-casilla.svg)

*Los dos clics afirmados por el test, con sus flechas `viewport_to_world_2d`: `(640.00, 360.00)` → mundo `(0, 0)` → `(0, 0, 0)`, y `(683.30, 435.00)` → mundo `(43.30, -75.00)` → `(0, 1, -1)`. El segundo cursor se calcula con la propia `a_pixel(RADIO_HEXAGONO)`, no con una cifra fijada a mano.*

![Gana la casilla mas cercana, con la Y invertida](bateria-tests/render-clic-casilla-mas-cercana.svg)

*Sondas a ±20 px del centro de `(1, 0, -1)` (mundo `86.60 ± 20, 0`): ambas ganan esa casilla. Y el clic «arriba» — `(683.30, 285.00)`, por encima del centro de la ventana — cae en mundo `(43.30, 75.00)` y gana `(1, -1, 0)`: es el mismo espejo de `y` que fija `a_pixel_signo_y_invertido` en la batería de `hex_grid`.*

![Mismo clic, camara movida: otra casilla](bateria-tests/render-clic-camara-desplazada.svg)

*La ventana y el cursor no se enteran: solo la cámara se desplaza +87 px en X. El centro de la ventana pasa a apuntar a mundo `(87, 0)` y la casilla seleccionada cambia de `(0, 0, 0)` a `(1, 0, -1)`. `viewport_to_world_2d` aplica el desplazamiento por sí solo — por eso se usa, no se calcula a mano (doc 024).*

![Con dos camaras el picking se apaga](bateria-tests/render-clic-dos-camaras.svg)

*`q_camara.single()` exige exactamente una cámara: con dos devuelve `Err` y el sistema sale sin seleccionar. Hoy es inofensivo (la app ni siquiera tiene una), pero el minimapa del doc 044 convertirá esto en bug: cuando llegue, este test se reescribe a propósito.*

## Qué NO cubre todavía

- **El factor `0.94` de `RegularPolygon`** (el hueco entre hexágonos de 005): es detalle visual de la malla; se valida en ventana, no por handle equality. El doc 048 lo eliminará al pasar a losetas Kenney texturizadas.
- **`Without<RutaMovimientoVisual>`** (doc 042): la consulta del sistema tendrá que excluir fichas en animación cuando ese componente exista; hoy no existe y no hay nada que assertion.
- **Materiales con textura** (doc 048), **niebla de guerra** (doc 043), **minimapa** (docs 044-047) y **indicadores de rango** (docs 008/013): ninguno existe en `render_system.rs` todavía; cuando se implementen, heredará bloque propio en esta batería.
- **El registro de los sistemas en `main.rs`**: `dibujar_tablero_inicial`, `sincronizar_visuales_unidades` y `detectar_clic_tablero` aún no están enganchados a `Startup`/`Update` en la app real (pendiente en `TODO.md`). Y falta lo primero: **la app no tiene cámara**, así que el picking en ventana no puede funcionar hasta el doc 024. Los tests ejercitan los sistemas directamente, igual que hacen las baterías de `game_systems` y `combat_system`.
- **Zoom de la cámara en el picking**: `viewport_to_world_2d` lo aplica solo, pero forzar un zoom headless depende de cómo `Projection` rellena `clip_from_view` sin render world; el andamiaje de aquí fija escala 1:1 y no vale la pena simular el resto antes de tener cámara real (doc 024).
- **Ratón derecho, arrastrar selección o clic mantenido**: `detectar_clic_tablero` solo escucha el flanco de `MouseButton::Left`; la UI contextual llegará con documentos propios.
- **El consumo del clic**: seleccionar se prueba aquí; *hacer algo* con la selección (mover la unidad, doc 007 `mover_unidad_con_raton`) aún no existe y tendrá su propia batería cuando exista.

## Relación con el resto del proyecto

- **Paso 005 (renderizado hexagonal)**: esta batería ES la verificación automatizada del paso — rejilla, materiales y colocación.
- **Paso 006 (fórmula inversa y mouse picking)**: su mitad matemática (`desde_pixel`) se testea en la batería de `hex_grid` (bloque 7); el bloque 3 de aquí cierra el paso por el lado de la entrada — ventana → mundo → casilla, y el recurso `CasillaBajoCursor` es el primer estado observable del juego generado por el ratón. Lo que falta para cerrar el paso (cámara en la app y registro en `main.rs`) está anotado arriba y en el GDD.
- **Doc 007 (movimiento con ratón)**: `mover_unidad_con_raton` leerá `CasillaBajoCursor` y escribirá `PosicionHex`; el camino entrada → selección → coordenada ya está probado de la mitad del select forward, y `cambio_de_posicion_mueve_el_sprite` de la mitad del sprite de vuelta.
- **Doc 024 (cámara)**: `camara_desplazada_cambia_la_casilla` es la promesa de que el picking sobrevivirá a desplazar el mapa; cuando la cámara exista de verdad, este bloque podrá compararse con ella en ventana.
- **Doc 042 (animación de desplazamiento)**: `sin_cambio_no_vuelve_a_mover` deja probado el contrato `Changed<>` sobre el que se apoyará `animar_desplazamiento_unidades`.
- **Docs 044-047 (minimapa)**: consumen `RADIO_HEXAGONO` y `a_pixel` exportados desde este módulo; los asserts de posiciones garantizan que la escala del minimapa no puede divergir del tablero. Y `dos_camaras_no_selecciona_nada` avisa: la segunda cámara obligará a decidir qué cámara contesta al clic.
- **Doc 048 (Kenney hex pack)**: cambiará los `ColorMaterial` por texturas; los tests de handles compartidos y componentes seguirán valiendo, los de color exacto se actualizarán a propósito (como se documentó con `obtener_vecino_envuelve_la_direccion` en la batería de `hex_grid`).

> Nota de números: el picking usa `RADIO_HEXAGONO = 50.0`, igual que toda la batería — el estándar de diseño del GDD son 40.0 px por casilla en HD. La divergencia está declarada también en la batería de `hex_grid` (bloque 7); cambiar la constante arrastra a los dos bloques sin reescribirlos.
