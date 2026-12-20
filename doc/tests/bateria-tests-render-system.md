# Batería de tests de `render_system.rs`

> **Estado: ✅ implementada - 62 tests** en `render_system::tests` (de 368 totales del crate), en 7 bloques: el nacimiento del mapa procedural (`dibujar_tablero_inicial`, Startup, 6 tests readaptados el 2026-12-12 en el plan 078 al contrato de las 61 losetas sin puente 3×3), la sincronización de fichas (`sincronizar_visuales_unidades`, Update, 4 tests), el *mouse picking* (`detectar_clic_tablero`, 8 tests reescritos el 2026-12-05 sobre el contrato del 007), los indicadores de rango (`actualizar_indicadores_rango`, Update: 6 tests del plan 037 + 4 tests por bando del plan 045 + **3 tests del disco rojo del 013**, 2026-12-10: el anillo rojo ya no es solo vecindad — alcanza a todo enemigo con `distancia ≤ rango_ataque` + **2 tests del 062**, 2026-12-11: la guarda reacciona al cambio de `EntornoBatalla` y el anillo rojo fotografía que aún no lee el alcance efectivo), la **previsualización de ruta A* bajo el cursor** (`actualizar_previsualizacion_ruta`, docs 020/021, 12 tests del plan 074: hover → `HexagonHoverActual`, ruta con coste por terreno/clima/ocupadas y color verde/naranja según los PA) las **barras de vida de las unidades** (`agregar_barras_vida_unidades`, doc 026 §1, plan 087, 9 tests: el semáforo `obtener_color_salud` y las dos hijas —fondo oscuro + relleno proporcional— que nacen con cada ficha spawnada) y la **actualización de esas barras** (`actualizar_barras_vida`, doc 026 §2, plan 088, 8 tests: el daño y la curación reescalan el relleno y repintan el semáforo al dispararse `Changed<Estadisticas>`). Qué es exactamente el «sprite» que se sincroniza está en [`el-sprite.md`](../conceptos/ecs/el-sprite.md).
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con [`verificar-1a1.py`](verificar-1a1.py)).
>
> **El bloque 3 volvió el 2026-12-05**: los 8 tests de `detectar_clic_tablero` se habían borrado del módulo cuando el 007 cambió su contrato — el sistema ya no escribe el recurso `CasillaBajoCursor` sino que emite `EventoOrdenMovimiento` (ver [`doc/arquitectura/readme.md`](../arquitectura/readme.md)). Se reescribieron con un sistema espía del mensaje (patrón `contador_muertes` de la batería de combate) y con ventana y cámara de mentira headless. La mitad matemática del picking (`desde_pixel`) sigue cubierta en la batería de `hex_grid`, bloque 7.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test render_system::tests              # toda la batería
cargo test render_system::tests::nombre      # un test concreto
```

## Decisiones de diseño

- **Tests inline (`#[cfg(test)] mod tests` dentro del archivo)**: igual que `hex_grid`, `game_systems` y `combat_system` — `hex_tactics` es un crate binario y Rust no permite tests de integración (`tests/`) contra un binario.
- **`MinimalPlugins` + `Assets` a mano**: los tests de sistemas Bevy nunca usan `DefaultPlugins` (abriría ventana y audio). `MinimalPlugins` no trae `AssetPlugin`, así que `app_render()` inicializa `Assets<Mesh>` y `Assets<ColorMaterial>` con `init_resource` — es todo lo que necesitan los `ResMut<Assets<…>>` de los sistemas para correr headless. Desde el 007 también `TableroTactico`: `dibujar_tablero_inicial` lo pide como `ResMut` y lo rellena. Desde el plan 078 también `DatosCampana`: el sistema lo firma como `Res` para derivar la semilla del mapa procedural (`(nivel + 1) × 1042`; con el nivel 0 por defecto, semilla 1042).
- **Se prueba el `World`, no la GPU**: no hay ventana ni framebuffer en los tests. Lo que se assertion es lo que el renderer *consumiría*: que cada casilla tenga `Mesh2d` + `MeshMaterial2d` + `Transform` con los handles y valores correctos. El dibujo real en pantalla lo valida la ventana del juego (doc 005, "ejemplos prácticos").
- **Colores comparados exactos, posiciones con tolerancia `1e-3`** (helper `casi_iguales`, el mismo de `hex_grid::tests`): el color del `ColorMaterial` es el literal `Color::srgb` almacenado sin operaciones flotantes intermedias, así que admite `==`; los píxeles salen de `a_pixel` (flotantes) y se comparan con margen.
- **El filtro `Changed<PosicionHex>` se fija observando el efecto**: en vez de meter las manos en los change-ticks de Bevy, el test mueve el `Transform` a mano entre dos `update()` y assertion que el sistema NO lo pisa en la segunda pasada. Es exactamente el contrato que necesitará la animación suave del doc 042.
- **La rejilla esperada se recalcula con el propio contrato del sistema**: el helper `casilla_en` re-aplica `a_pixel(RADIO_HEXAGONO)` por coordenada; si alguien cambia la fórmula de proyección (doc 005), los tests de aquí fallan al unísono con los de `hex_grid::tests` (bloque 6).
- **El picking se testea con ventana y cámara de mentira**: `Camera2d` es solo un marcador; el componente `Projection` lo aporta `bevy_core_pipeline` (que `MinimalPlugins` no trae) y `viewport_to_world_2d` necesita `camera.computed.target_info`, que rellena el render world. Por eso `con_camara()` escribe la proyección ortográfica y el `RenderTargetInfo` a mano, y `con_ventana()` spawncea una `PrimaryWindow` de 1280×720 con `cursor_position` controlada. Son detalles de Bevy, no del juego: si un upgrade los cambia, fallan los 8 tests del bloque 3 y solo estos.
- **El mensaje se comprueba con un espía**: `espia_ordenes` lee `EventoOrdenMovimiento` con un `MessageReader` y los acumula en `OrdenesCapturadas`, igual que `contador_muertes` en la batería de combate — así el test afirma *qué* destino se emitió sin acoplarse a quien lo consume (`sistema_movimiento_tactico`, batería de `game_systems`).
- **La previsualización reutiliza la ventana/cámara de mentira y añade casillas lógicas**: el bloque 5 usa los mismos `con_ventana`/`cursor_en`/`con_camara` del bloque 3 (mapeo `mundo = (cx − 640, 360 − cy)`) y suma `con_casilla_logica` (registra terrenos en `TableroTactico.casillas`, mismo patrón que `con_casilla` en `game_systems`) porque el A* considera fuera de tablero lo no registrado. El color se lee del `ColorMaterial` registrado (patrón de `anillos_por_color`) y el hover se comprueba por su recurso observable `HexagonHoverActual`.
- **Las barras se leen por `ChildOf`, no por tipo interno**: el andamiaje del bloque 6 (`app_barras`) es `app_render()` + el sistema en `Update`; las hijas de cada ficha se clasifican por el marcador `BarraVidaRelleno` (relleno) y por ser el otro hijo (fondo). `hijas_de` cuenta por `ChildOf` sin depender del componente `Children`, y los colores se comparan exactos igual que en los bloques 1/4/5.

## Bloque 1 — `dibujar_tablero_inicial` (Startup)

Desde el plan 078 `dibujar_tablero_inicial` genera el mapa **completo** con el generador
procedural (disco radio 4, semilla = nivel de campaña; 1042 en nivel 1): la malla visual y el
mapa lógico son **el mismo disco** — el puente 3×3 del 077 desapareció. Los cinco primeros tests
de este bloque fotografían las 61 losetas visuales; el sexto, el mapa lógico que las rellena.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `dibujar_tablero_genera_sesenta_y_una_casillas` | Tras un `update()` con el sistema en `Startup`, hay exactamente 61 entidades con `CasillaVisual` | El mapa procedural es el disco radio 4 (3·4² + 3·4 + 1 = 61); un off-by-one en los rangos del bucle cambia el tamaño del mundo sin abrir la ventana. | [render-dibujar_tablero_genera_sesenta_y_una_casillas.svg](bateria-tests/render-dibujar_tablero_genera_sesenta_y_una_casillas.svg) |
| `casillas_tienen_malla_material_y_transform` | Las 61 llevan los tres componentes: `Mesh2d`, `MeshMaterial2d<ColorMaterial>` y `Transform` | Sin malla no se dibuja, sin material sale invisible/negro, sin transform flota en el origen. Es la "triple firma" de una casilla visible. | [render-casillas_tienen_malla_material_y_transform.svg](bateria-tests/render-casillas_tienen_malla_material_y_transform.svg) |
| `casillas_en_posiciones_pixel_esperadas` | Cada hex `(q,r)` del disco radio 4 tiene una casilla en `a_pixel(RADIO_HEXAGONO)` (y todas están en Z = 0) | Une la aritmética cúbica con la proyección: si `a_pixel` o el bucle de generación se contradicen, el tablero sale con huecos o solapado. Con 61 casillas y 61 posiciones esperadas, coverage sin duplicados. | [render-casillas_en_posiciones_pixel_esperadas.svg](bateria-tests/render-casillas_en_posiciones_pixel_esperadas.svg) |
| `cada_bioma_pinta_su_material` | Cada loseta cruza su `MeshMaterial2d` con el `TipoTerreno` del mapa lógico bajo su `Transform` (`desde_pixel` reconstruye la coord): los cinco colores de bioma exactos (`srgb` literales de llanura, bosque, montaña, agua y casa) | El suelo espeja el mapa, no inventa biomas: si el `match` de materiales se desincronizara del mapa lógico, la UX mentiría sobre el coste y la defensa del terreno que consume `sistema_movimiento_tactico`. | [render-cada_bioma_pinta_su_material.svg](bateria-tests/render-cada_bioma_pinta_su_material.svg) |
| `las_sesenta_y_una_casillas_comparten_malla` | Las 61 referencian el mismo `Handle<Mesh>` | La geometría del hexágono se sube a la GPU una sola vez (comentario "1. Creamos la geométrica base"); una malla por casilla multiplicaría el trabajo del renderer en mapas reales. | [render-las_sesenta_y_una_casillas_comparten_malla.svg](bateria-tests/render-las_sesenta_y_una_casillas_comparten_malla.svg) |
| `dibujar_tablero_rellena_el_mapa_logico` | Tras el mismo Startup, `TableroTactico.casillas` tiene **61 claves**: el disco procedural radio 4 (semilla 1042 = nivel 1 de campaña) repartido 21 Llanura / 21 Bosque / 13 Montaña / 6 Agua, con las **9 zonas seguras del GDD 01** (aliadas `(−2,3) (−1,3) (0,3) (−3,3) (1,2)` + enemigas `(2,−3) (1,−3) (3,−3) (0,−2)`) siempre en Llanura | Es la otra mitad del 007: el sistema no solo pinta, también da de alta el mapa **lógico** que valida `sistema_movimiento_tactico` al aceptar un destino. Desde el 078 ese mapa es el procedural de campaña sin puentes: malla visual y mapa lógico son el mismo disco; desde el plan 094 las zonas seguras son las 9 del GDD 01 (antes las 5 de la WIP) | [render-dibujar_tablero_rellena_el_mapa_logico.svg](bateria-tests/render-dibujar_tablero_rellena_el_mapa_logico.svg) |

![El disco procedural radio 4 pintado con los biomas del mapa de campaña y las aserciones del conteo](bateria-tests/render-dibujar_tablero_genera_sesenta_y_una_casillas.svg)

*El disco radio 4 (semilla 1042) con los cuatro biomas y las 9 zonas seguras del GDD 01 (plan 094); el test afirma exactamente 61 entidades `CasillaVisual` — una por casilla del mapa lógico, sin duplicados ni sobrantes.*

![casillas_tienen_malla_material_y_transform](bateria-tests/render-casillas_tienen_malla_material_y_transform.svg)

*`casillas_tienen_malla_material_y_transform`: Las 61 llevan los tres componentes: `Mesh2d`, `MeshMaterial2d<ColorMaterial>` y `Transform`.*

![casillas_en_posiciones_pixel_esperadas](bateria-tests/render-casillas_en_posiciones_pixel_esperadas.svg)

*`casillas_en_posiciones_pixel_esperadas`: Cada hex `(q,r)` del disco radio 4 tiene una casilla en `a_pixel(RADIO_HEXAGONO)` (y todas están en Z = 0).*

![cada_bioma_pinta_su_material](bateria-tests/render-cada_bioma_pinta_su_material.svg)

*`cada_bioma_pinta_su_material`: los cinco materiales de bioma con sus colores `srgb` literales y el cruce por loseta — el color del `MeshMaterial2d` tiene que coincidir con el `TipoTerreno` que el mapa lógico tiene bajo su `Transform`.*

![las_sesenta_y_una_casillas_comparten_malla](bateria-tests/render-las_sesenta_y_una_casillas_comparten_malla.svg)

*`las_sesenta_y_una_casillas_comparten_malla`: Las 61 referencian el mismo `Handle<Mesh>`.*

![dibujar_tablero_rellena_el_mapa_logico](bateria-tests/render-dibujar_tablero_rellena_el_mapa_logico.svg)

*`dibujar_tablero_rellena_el_mapa_logico`: el mapa lógico es el mismo disco procedural (61 casillas, semilla 1042, reparto 21 Llanura / 21 Bosque / 13 Montaña / 6 Agua); las 9 zonas seguras del GDD 01 (punteadas: cian las 5 aliadas, rojo las 4 enemigas de la oleada) son siempre Llanura. Sin puente: malla visual y mapa lógico son el mismo disco.*


## Bloque 2 — `sincronizar_visuales_unidades` (Update)

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `unidad_colocada_en_su_hex_con_z_10` | Una unidad recién spawnada (con `Transform` centinela `999,999,999`) queda en el primer `update()` en `a_pixel` de su hex, con Z = 10 | El despliegue inicial y el carga-guardado (F9 del doc 015) necesitan colocación instantánea: un componente recién añadido cuenta como `Changed`, así que el sistema los coloca aunque nadie haya "movido" nada. El Z = 10 es lo que pone la ficha por encima del suelo (Z = 0). El valor `999,999,999` es un *centinela imposible*: qué es y por qué no puede ser una coordenada real está explicado en [el-centinela-imposible.md](../conceptos/ecs/el-centinela-imposible.md). | [render-unidad-z10.svg](bateria-tests/render-unidad-z10.svg) |
| `cambio_de_posicion_mueve_el_sprite` | Mutar `PosicionHex` (`get_mut`) y volver a `update()` re-sitúa el sprite en el nuevo hex | Es el camino por el que viaja cada movimiento táctico (doc 007): `game_systems` escribe la coordenada, este sistema la traduce a píxeles. Si el `Changed` no disparase, las fichas quedarían clavadas. | [render-cambio-posicion.svg](bateria-tests/render-cambio-posicion.svg) |
| `sin_cambio_no_vuelve_a_mover` | Tras mutar el `Transform` a mano, un segundo `update()` sin tocar `PosicionHex` deja el `Transform` intacto | Es el contrato de rendimiento y el pre-requisito del doc 042 (animación suave): mientras la posición lógica no cambie, otro sistema puede mover el sprite libremente sin que este sistema lo pisotee cada fotograma. | [render-sincronizar-antes-despues.svg](bateria-tests/render-sincronizar-antes-despues.svg) |
| `ignoradas_entidades_sin_unidad` | Ni el suelo (`CasillaVisual` con `Transform`) ni una entidad suelta con `PosicionHex` pero sin `Unidad` se mueven | El filtro `With<Unidad>` separa "fichas" de "casillas": sin él, el sistema teletransportaría el suelo entero a Z = 10 en cuanto una casilla tuviera `PosicionHex` (que es justo lo que hará el minimapa del doc 044). | [render-ignoradas_entidades_sin_unidad.svg](bateria-tests/render-ignoradas_entidades_sin_unidad.svg) |

![Colocación instantánea de una unidad recién spawnada en (2,-1) con Z = 10](bateria-tests/render-unidad-z10.svg)

*Panel a: el hex `(2,-1)` con la ficha azul y sus seis vecinas en gris (solo hay una entidad en el `World`); panel b: los tres pasos del test — spawn con `Transform` centinela `999,999,999`, un único `update()` que ejecuta el sistema con sus dos filtros, y el `Transform` final `(129.90, 75.00, 10)` recalculado con `a_pixel` (el centinela de partida: [concepto](../conceptos/ecs/el-centinela-imposible.md)).*

![Mutar PosicionHex y volver a update(): el sprite salta del hex (-1,0) al (1,2)](bateria-tests/render-cambio-posicion.svg)

*Panel a: el salto del test sobre una rejilla de contexto — hex punteado `(-1,0)` donde estaba, hex cian `(1,2)` donde acaba; son 4 hexes de distancia, no una casilla vecina. Panel b: los dos fotogramas — `update()` nº1 coloca en `(-86.60, 0.00, 10)`, `get_mut::<PosicionHex>()` vuelve a marcar la posición como cambiada, `update()` nº2 la lleva a `(173.20, -150.00, 10)`. Aquí no hace falta valor centinela: ver [el-centinela-imposible.md](../conceptos/ecs/el-centinela-imposible.md).*

![Antes y después del Changed: el cambio de hex mueve el sprite; sin cambio, el Transform manual sobrevive](bateria-tests/render-sincronizar-antes-despues.svg)

*Panel a: la unidad salta del hex `(-1,0)` al `(1,2)` al mutar `PosicionHex` — el transform final es `a_pixel(1,2) = (173.2, -150.0, 10)`. Panel b: tras colocar la unidad, el test pinta el `Transform` a mano `(-123, -456, 7)` y un segundo `update()` no lo toca: `Changed<PosicionHex>` era falso.*

> La fórmula `a_pixel` proyectada está diagramada y testada en la batería de `hex_grid` ([bateria-tests-hex-grid.md](bateria-tests-hex-grid.md), bloque 6) y su inversa `desde_pixel` en el bloque 7 de esa misma batería — aquí solo se prueba que los sistemas las *usan* correctamente.

![ignoradas_entidades_sin_unidad](bateria-tests/render-ignoradas_entidades_sin_unidad.svg)

*`ignoradas_entidades_sin_unidad`: Ni el suelo (`CasillaVisual` con `Transform`) ni una entidad suelta con `PosicionHex` pero sin `Unidad` se mueven.*


## Bloque 3 — `detectar_clic_tablero` (input, reescrito sobre el mensaje del 007)

El sistema convierte un clic en una orden: lee el cursor de la ventana primaria, lo pasa a coordenadas de mundo con `viewport_to_world_2d`, redondea al hex más cercano (`desde_pixel`, batería de `hex_grid` bloque 7) y emite `EventoOrdenMovimiento { destino }`. El andamiaje (`app_clic`) añade `ButtonInput<MouseButton>`, el mensaje, el espía `OrdenesCapturadas` y una ventana/cámara de mentira 1280×720 con proyección ortográfica 1:1 — con la cámara en el origen el mapeo ventana → mundo es `mundo = (cx − 640, 360 − cy)`.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `clic_sin_pulsacion_no_emite_orden` | Cursor sobre un hex pero sin `MouseButton::Left` pulsado: 0 órdenes | El sistema vive del flanco de pulsación; si reaccionara al estado continuo, arrastrar el ratón sobre el tablero emitiría órdenes sin hacer clic. | [render-clic-sin-pulsacion.svg](bateria-tests/render-clic-sin-pulsacion.svg) |
| `clic_sin_ventana_no_emite_orden` | Pulsación sin ventana primaria: 0 órdenes, sin panic | `q_ventana.single()` falla si no hay `PrimaryWindow`; la guarda lo convierte en salida limpia (el juego arrastra la ventana de cargo-guardado, doc 015). | [render-clic-sin-ventana.svg](bateria-tests/render-clic-sin-ventana.svg) |
| `clic_sin_camara_no_emite_orden` | Pulsación con ventana pero sin cámara: 0 órdenes | Sin `(&Camera, &GlobalTransform)` no hay ventana → mundo que convertir; igual que arriba, la consulta vacía no debe panicar. | [render-clic-sin-camara.svg](bateria-tests/render-clic-sin-camara.svg) |
| `cursor_fuera_de_la_ventana_no_emite_orden` | `cursor_position()` devuelve `None` (cursor fuera de la ventana): 0 órdenes | Fija la rama del `Option`: un clic registrado mientras el ratón está fuera no puede inventar un destino. | [render-clic-cursor-fuera.svg](bateria-tests/render-clic-cursor-fuera.svg) |
| `clic_en_el_centro_de_un_hex_emite_su_orden` | Centro de ventana → `(0,0,0)`; centro de `(0,1,-1)` (ventana `683.30, 435.00`) → esa coordenada en `destino` | Es el camino feliz del picking extremo a extremo: ventana → mundo → `desde_pixel` → mensaje, con los números del ejemplo del paso 006. | [render-clic-centro-casilla.svg](bateria-tests/render-clic-centro-casilla.svg) |
| `clic_desplazado_emite_la_casilla_mas_cercana` | ±20 px del centro de `(1,0,-1)` siguen dando `(1,0,-1)`; un clic por encima del centro da `(1,-1,0)` (espejo de Y) | Comprueba la celda de Voronoi en el puente ventana → mundo: el redondeo cúbico tolera el temblor del ratón y el signo de Y de la ventana está del lado correcto. | [render-clic-casilla-mas-cercana.svg](bateria-tests/render-clic-casilla-mas-cercana.svg) |
| `camara_desplazada_cambia_la_orden_emitida` | Mismo pixel de ventana, cámara en x = 87: el centro apunta ahora a `(1,0,-1)` | Fija que el picking sigue a la cámara: es lo que permitirá arrastrar el mapa (doc 024) sin descuadrar los clics. | [render-clic-camara-desplazada.svg](bateria-tests/render-clic-camara-desplazada.svg) |
| `dos_camaras_no_emite_orden` | Dos cámaras en el mundo: el `.single()` de la consulta falla y el sistema sale sin emitir | Documenta la deuda que traiga el minimapa (doc 044): con una segunda cámara el picking actual dejaría de funcionar tal cual; el test la hace visible antes de que duele. | [render-clic-dos-camaras.svg](bateria-tests/render-clic-dos-camaras.svg) |

> **Números de este bloque.** Los tests usan `RADIO_HEXAGONO = 50.0` (el radio de `a_pixel`), ventana 1280×720 y cámara ortográfica con `ScalingMode::WindowSize` (1 pixel de mundo = 1 pixel de ventana). El zoom real de la app (doc 024) no se simula: forzarlo headless depende de cómo `Projection` rellena `clip_from_view` sin render world.

![clic_sin_pulsacion_no_emite_orden](bateria-tests/render-clic-sin-pulsacion.svg)

*`clic_sin_pulsacion_no_emite_orden`: Cursor sobre un hex pero sin `MouseButton::Left` pulsado: 0 órdenes.*

![clic_sin_ventana_no_emite_orden](bateria-tests/render-clic-sin-ventana.svg)

*`clic_sin_ventana_no_emite_orden`: Pulsación sin ventana primaria: 0 órdenes, sin panic.*

![clic_sin_camara_no_emite_orden](bateria-tests/render-clic-sin-camara.svg)

*`clic_sin_camara_no_emite_orden`: Pulsación con ventana pero sin cámara: 0 órdenes.*

![cursor_fuera_de_la_ventana_no_emite_orden](bateria-tests/render-clic-cursor-fuera.svg)

*`cursor_fuera_de_la_ventana_no_emite_orden`: `cursor_position()` devuelve `None` (cursor fuera de la ventana): 0 órdenes.*

![clic_en_el_centro_de_un_hex_emite_su_orden](bateria-tests/render-clic-centro-casilla.svg)

*`clic_en_el_centro_de_un_hex_emite_su_orden`: Centro de ventana → `(0,0,0)`; centro de `(0,1,-1)` (ventana `683.30, 435.00`) → esa coordenada en `destino`.*

![clic_desplazado_emite_la_casilla_mas_cercana](bateria-tests/render-clic-casilla-mas-cercana.svg)

*`clic_desplazado_emite_la_casilla_mas_cercana`: ±20 px del centro de `(1,0,-1)` siguen dando `(1,0,-1)`; un clic por encima del centro da `(1,-1,0)` (espejo de Y).*

![camara_desplazada_cambia_la_orden_emitida](bateria-tests/render-clic-camara-desplazada.svg)

*`camara_desplazada_cambia_la_orden_emitida`: Mismo pixel de ventana, cámara en x = 87: el centro apunta ahora a `(1,0,-1)`.*

![dos_camaras_no_emite_orden](bateria-tests/render-clic-dos-camaras.svg)

*`dos_camaras_no_emite_orden`: Dos cámaras en el mundo: el `.single()` de la consulta falla y el sistema sale sin emitir.*


## Bloque 4 — `actualizar_indicadores_rango` (Update, añadido el 2026-12-07 · plan 037)

El sistema pinta (docs 008/013) los anillos de rango de la unidad **activa** de
`ColaIniciativa`: limpia los `IndicadorRango` del paso anterior y, solo si hubo trabajo
(`Changed<PosicionHex>` / `Changed<PuntosAccion>` o `cola.is_changed()`), dibuja en **dos
bucles** (`Annulus`, Z = 5.0 entre el suelo y la ficha, filtrando por `TableroTactico.casillas`):

- **Bucle 1 (cian)**: un anillo **cian** `srgba(0.1, 0.85, 0.95, 0.55)` en cada **vecino
  vacío** (radio 1) — se puede caminar.
- **Bucle 2 (rojo)**: un anillo **rojo** `srgba(0.95, 0.2, 0.2, 0.70)` en cada casilla del
  **disco** `obtener_casillas_en_rango(rango_ataque)` (doc 013 §4) que contenga un
  **enemigo** (bando distinto) — se puede atacar.
- **Aliado** (mismo bando): **ningún anillo** — bloqueado para caminar (CASO C del
  movimiento) y jamás rojo (eso es de enemigos).

Desde el plan 045 el color depende de **quién ocupa** la casilla (mismo contrato de
ocupación que el movimiento, bloque 6 de la batería de `game_systems`); desde el 013 el rojo
recorre todo el disco de alcance, no solo la vecindad (bloque 4.c).

El andamiaje (`app_indicadores`) reutiliza `tablero_listo()` (mapa lógico procedural —disco
radio 4— relleno por el Startup) y suma una `ColaIniciativa`; `unidad_en()` spawncea la unidad con sus PA y la pone como
`indice_actual = 0` (rango 1 por defecto); `ficha_en()` spawnea ocupantes sin tocar la cola;
todas las unidades llevan `PerfilCombate` (helper `perfil(bando)` — la Query del sistema lo
exige y lee el bando y el rango) y los anillos se clasifican por color con `anillos_por_color()`.
Para el bloque 4.c, `unidad_en_con_rango()` y `perfil_con_rango(bando, rango)` levantan activas
arqueras sin tocar los demás tests (espejo de los helpers del bloque 8 de `game_systems`).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `sin_cambios_no_redibuja_anillos` | Sin `Changed<PosicionHex>`/`Changed<PuntosAccion>` ni cola modificada, el sistema sale por la ruta rápida: un `IndicadorRango` ajeno sobrevive intacto | Es el contrato de rendimiento: redibujar anillos cada fotograma sin trabajo nuevo sería basura; la traza «sin cambios… nada que redibujar» existe justo para depurar esto | [render-indicadores-sin-cambios.svg](bateria-tests/render-indicadores-sin-cambios.svg) |
| `cambio_de_posicion_reconstruye_anillos_alrededor` | Unidad en (0,1) → 6 anillos con Z = 5.0; mutar `PosicionHex` a (1,1) → los viejos se despawnean y nacen 6 alrededor de (1,1) | Es el camino del movimiento táctico: `game_systems` escribe la coordenada y este sistema la espeja en anillos. Si la limpieza fallara, quedarían 10 anillos (los conjuntos comparten (1,0) y (0,2)) | [render-indicadores-reconstruccion.svg](bateria-tests/render-indicadores-reconstruccion.svg) |
| `cola_vacia_solo_limpia_sin_dibujar` | Cola de iniciativa vacía → se borran los anillos viejos y no nace ninguno | Fija el estado «nadie en turno»: el sistema limpia ANTES de mirar la cola, así el tablero queda coherente sin unidad activa | [render-indicadores-cola-vacia.svg](bateria-tests/render-indicadores-cola-vacia.svg) |
| `unidad_activa_sin_pa_solo_limpia` | La unidad de `indice_actual` con `PuntosAccion.actuales = 0` → solo limpieza | Gastar el último PA señala `Changed<PuntosAccion>` y el sistema retira el rango: el tablero no debe sugerir movimientos imposibles | [render-indicadores-sin-pa.svg](bateria-tests/render-indicadores-sin-pa.svg) |
| `vecinos_fuera_del_mapa_se_filtran` | Unidad en (4,0) → 3 anillos —(3,0), (4,-1) y (3,1)— y cada uno reconstruye con `desde_pixel` una casilla de `tablero.casillas`; (5,0), (4,1) y (5,-1) quedan fuera del disco radio 4 | `obtener_todos_los_vecinos` siempre devuelve 6; el mapa lógico decide cuántas se dibujan. Cierra el círculo `a_pixel`/`desde_pixel` | [render-indicadores-vecinos-fuera.svg](bateria-tests/render-indicadores-vecinos-fuera.svg) |
| `anillos_comparten_malla_y_material` | Los 6 anillos (vecinos vacíos) apuntan a un único `Handle<Mesh>` y `Handle<ColorMaterial`, con el color exacto `srgba(0.1, 0.85, 0.95, 0.55)` | El mismo contrato que `las_sesenta_y_una_casillas_comparten_malla`: una malla por anillo multiplicaría la subida a GPU en mapas reales. Desde el 045 hay dos materiales registrados (cian/rojo) pero con vecinos vacíos solo se usa el cian | [render-indicadores-malla-compartida.svg](bateria-tests/render-indicadores-malla-compartida.svg) |
| `vecino_aliado_bloquea_el_anillo` | Un aliado ocupa un vecino: esa casilla **no** recibe anillo y las otras 5 vecinas vacías siguen en cian | Fija que el aliado no recibe anillo: el cian sale solo de casillas vacías y el rojo solo de enemigos (contrato hermanado con el CASO C de `game_systems`) | [render-indicadores-aliado-bloquea.svg](bateria-tests/render-indicadores-aliado-bloquea.svg) |
| `vecino_enemigo_recibe_anillo_rojo` | Un enemigo ocupa un vecino: recibe el anillo **rojo** `srgba(0.95, 0.2, 0.2, 0.70)` (exacto) y las 5 vecinas vacías siguen en cian | Fija el contraste cian/rojo: si la guarda de bando fallara, el jugador caminaría sobre enemigos o atacaría a los suyos a la vista | [render-indicadores-enemigo-rojo.svg](bateria-tests/render-indicadores-enemigo-rojo.svg) |
| `aliado_y_enemigo_juntos_recalculan_el_rango` | Aliado en (1,0) y enemiga en (0,0) a la vez: 4 cian + 1 rojo sobre la enemiga y nada sobre el aliado | Los tres desenlaces en un solo fotograma: los dos bucles (cian por vecindad, rojo por rango) tienen que clasificar cada casilla de forma independiente | [render-indicadores-aliado-y-enemigo.svg](bateria-tests/render-indicadores-aliado-y-enemigo.svg) |
| `anillos_rojo_y_cian_comparten_malla_y_materiales_distintos` | En la mezcla anterior: un único `Handle<Mesh>` para los 5 anillos pero **dos** `Handle<ColorMaterial>` con los colores exactos de mover y atacar | Contrato de rendimiento ampliado del 045: la geometría se sigue subiendo una sola vez aunque haya dos colores; dos materiales son el mínimo del contrato | [render-indicadores-dos-materiales-una-malla.svg](bateria-tests/render-indicadores-dos-materiales-una-malla.svg) |

![Ruta rápida: sin cambios, el sistema no toca nada](bateria-tests/render-indicadores-sin-cambios.svg)

*Panel a: los tres fotogramas del test — el nº1 consume el «cambio» de la cola recién creada, el nº2 y el nº3 salen por la ruta rápida (`q_cambios` vacío y cola intacta). Panel b: un `IndicadorRango` pintado a mano sobrevive al update nº3: el sistema no borra ni pisa anillos ajenos (`posiciones_anillos().len() == 1`).*

![Antes y después de mutar PosicionHex: los 6 anillos de (0,1) se convierten en 6 alrededor de (1,1)](bateria-tests/render-indicadores-reconstruccion.svg)

*Panel a: la unidad activa con sus 6 vecinas anilladas (Z = 5.0). Panel b: tras `get_mut::<PosicionHex>().0 = (1,1)`, los anillos viejos se despawnean (punteados grises donde no comparten celda) y nacen 6 alrededor de (1,1) — en el disco procedural radio 4 todas sus vecinas existen.*

![Cola de iniciativa vacía: solo limpieza, sin dibujar](bateria-tests/render-indicadores-cola-vacia.svg)

*Panel a: una unidad con PA existe pero **no** está en la cola (`orden_unidades = []`), y hay anillos «viejos» punteados de un paso anterior. Panel b: tras el `update()`, las entidades con `IndicadorRango` son 0 — el sistema limpia antes de mirar la cola, así el estado «nadie en turno» queda coherente.*

![Unidad activa sin PA: tampoco hay rango que resaltar](bateria-tests/render-indicadores-sin-pa.svg)

*La unidad de `indice_actual = 0` agotó sus puntos de acción (`PA 0/3`), lo que señala `Changed<PuntosAccion>`: el sistema reacciona, retira los anillos del paso anterior y no dibuja ninguno — el tablero no debe sugerir movimientos imposibles.*

![Filtrado de vecinos: la unidad en (4,0) genera 3 anillos, no 6](bateria-tests/render-indicadores-vecinos-fuera.svg)

*Los 6 vecinos de (4,0) son (5,0), (3,0), (4,1), (4,-1), (5,-1) y (3,1); en el disco procedural radio 4 solo existen los tres últimos. El assert cruzado `desde_pixel(anillo) → tablero.casillas` garantiza que ningún anillo cae sobre una casilla inexistente.*

![Un solo Handle de malla y de material para todos los anillos](bateria-tests/render-indicadores-malla-compartida.svg)

*Panel a: los 6 anillos idénticos alrededor de (0,1). Panel b: todos apuntan al mismo `Handle<Mesh>` (un `Annulus(32.5, 41.0)` creado una vez) y al mismo `Handle<ColorMaterial>` cian con alpha 0.55 — el mismo contrato que `las_sesenta_y_una_casillas_comparten_malla`: una malla por anillo multiplicaría la subida a GPU en mapas reales.*

### Bloque 4.b — Indicadores por bando (plan 045)

Escala común: activa en **(0,1)** con PA 2 — sus 6 vecinas existen todas en el disco
procedural— y ocupantes spawnedados con `ficha_en`. Los anillos se clasifican por el color de su material con
`anillos_por_color()`, que peta ante un tercer color inesperado.

![Un aliado bloquea su casilla: 5 anillos cian y nada sobre el aliado](bateria-tests/render-indicadores-aliado-bloquea.svg)

*`vecino_aliado_bloquea_el_anillo`: el aliado en (1,1) no recibe anillo (el movimiento lo bloquea) y las 5 vecinas vacías mantienen su cian; ningún anillo cae sobre su casilla.*

![Un enemigo recibe el anillo rojo de ataque](bateria-tests/render-indicadores-enemigo-rojo.svg)

*`vecino_enemigo_recibe_anillo_rojo`: la enemiga en (1,1) recibe el único anillo rojo `srgba(0.95, 0.2, 0.2, 0.70)`; las otras 5 vecinas siguen en cian.*

![Mezcla aliado + enemigo: 4 cian, 1 rojo y el aliado sin anillo](bateria-tests/render-indicadores-aliado-y-enemigo.svg)

*`aliado_y_enemigo_juntos_recalculan_el_rango`: los tres desenlaces en un fotograma — aliado en (1,0) sin anillo, enemiga en (0,0) con rojo y las 4 restantes en cian.*

![Una malla compartida por los dos colores, dos materiales distintos](bateria-tests/render-indicadores-dos-materiales-una-malla.svg)

*`anillos_rojo_y_cian_comparten_malla_y_materiales_distintos`: los 5 anillos de la mezcla comparten un único `Handle<Mesh>` (la geometría se sube una vez) y usan exactamente dos `Handle<ColorMaterial>` — el cian de mover y el rojo de atacar.*

### Bloque 4.c — Rango de ataque de los anillos rojos (doc 013 §4, plan 057)

Desde el 013 el anillo rojo ya no lo pinta solo la vecindad: el bucle 2 recorre
`obtener_casillas_en_rango(rango_ataque)` de la activa y pinta rojo en cada casilla del
disco con un **enemigo**; el cian sigue siendo solo la vecindad vacía (el rango abre el
ataque, no el caminar). Escala común: activa en **(0,1)** y la casilla
**(2,0)**, a distancia 2, que existe en el disco procedural; **(-2,2)** es la otra casilla
vacía a distancia 2 y sirve de testigo. El andamiaje suma `unidad_en_con_rango()` y
`perfil_con_rango(bando, rango)` (espejo de los helpers del bloque 8 de `game_systems`).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `enemigo_a_distancia_dos_recibe_anillo_rojo` | Activa arquera (rango 2) en (0,1) con enemiga en (2,0): 6 cian (solo vecindad) y 1 rojo exacto sobre (2,0); (-2,2), vacía a distancia 2, se queda sin anillo | Es el contrato nuevo del 013: el disco rojo llega más lejos que la vecindad. Y fija que el rango NO extiende el cian — sin ese control, un bucle confundido pintaría cian a distancia 2 | [render-indicadores-arquero-alcanza-dos.svg](bateria-tests/render-indicadores-arquero-alcanza-dos.svg) |
| `enemigo_fuera_de_rango_no_recibe_anillo` | Activa de rango 1 (perfil por defecto) con enemiga en (2,0): 6 cian y **0 rojos** — la enemiga queda sin anillo | Fija la cota `distancia ≤ rango_ataque`: si la cota fallara, cualquier distancia pintaría rojo | [render-indicadores-fuera-de-rango.svg](bateria-tests/render-indicadores-fuera-de-rango.svg) |
| `aliado_a_distancia_dos_no_recibe_anillo` | Activa arquera (rango 2) con aliada en (2,0): 6 cian y **0 rojos** — el disco incluye la casilla de la aliada pero no la pinta | El bucle rojo compara `bando_jugador`, no ocupación a secas: un aliado dentro del disco no recibe nada (ni rojo ni cian) | [render-indicadores-aliado-a-dos.svg](bateria-tests/render-indicadores-aliado-a-dos.svg) |

![El arquero pinta rojo a la enemiga a distancia 2](bateria-tests/render-indicadores-arquero-alcanza-dos.svg)

*`enemigo_a_distancia_dos_recibe_anillo_rojo`: la arquera en (0,1) con rango 2 pinta rojo sobre la enemiga de (2,0) — a distancia 2, fuera de la vecindad; las 6 vecinas vacías siguen en cian y el testigo (-2,2), también a distancia 2 y vacío, se queda sin anillo.*

![Con rango 1 la enemiga a distancia 2 queda fuera del disco rojo](bateria-tests/render-indicadores-fuera-de-rango.svg)

*`enemigo_fuera_de_rango_no_recibe_anillo`: con el perfil por defecto (rango 1) la enemiga de (2,0) no recibe anillo — el disco rojo es la vecindad exacta; la cota `distancia ≤ rango_ataque` es la que decide.*

![Una aliada a distancia 2 no recibe ningún anillo](bateria-tests/render-indicadores-aliado-a-dos.svg)

*`aliado_a_distancia_dos_no_recibe_anillo`: la aliada de (2,0) cae dentro del disco rojo de la arquera, pero el bucle compara bandos: aliada → sin anillo.*

> **Nota del medidor**: desde el 078 el mapa es el disco procedural radio 4, y todo hex con
> distancia ≤ 3 al centro tiene sus 6 vecinas dentro — los «6 anillos» se cumplen en cualquier
> casilla interior. Los conteos exactos de los tests de este bloque (4 cian + 1 rojo, etc.)
> vienen de las **ocupaciones**, no del recorte del mapa; el filtrado por borde lo fija
> `vecinos_fuera_del_mapa_se_filtran` (unidad en (4,0) → 3 anillos).

### Bloque 4.d — El indicador reacciona al entorno (guarda + recorte, doc 014 §3, planes 062/063)

Desde el 062 `actualizar_indicadores_rango` firma `Res<EntornoBatalla>` y su guarda pasa a
`q_cambios.is_empty() && !cola.is_changed() && !entorno.is_changed()`: mutar el entorno —
lo que hace `actualizar_entorno_ronda` cuando cae la noche — reconstruye los anillos
aunque ninguna unidad se haya movido. Desde el **063** el disco rojo **sí** lee
`calcular_rango_efectivo`: de noche o con Niebla los anillos se recortan al alcance
efectivo (mitad visual del doc 014 §3 cableada; la trampa del 062 falló a propósito al
cablearse y se invirtió). Escala común: activa en **(0,1)** y el
helper `entidades_anillos()` compara identidades de `Entity` (con generación, inmune al
reciclado de Bevy) porque la geometría no cambia.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `el_cambio_de_entorno_reconstruye_los_anillos` | Entorno mutado (Día→Noche) sin mover nada: los 6 anillos se despawnean y nacen 6 nuevos en las mismas posiciones | Fija la rama nueva de la guarda: si `!entorno.is_changed()` faltara, la caída de la noche no redibujaría nada y el recorte del alcance efectivo (cableado desde el 063) no se dispararía; se observa por identidad de entidades porque la geometría no cambia (la activa es de rango 1: el recorte la deja igual) | [render-el_cambio_de_entorno_reconstruye_los_anillos.svg](bateria-tests/render-el_cambio_de_entorno_reconstruye_los_anillos.svg) |
| `de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo` | Arquero rango 2 + enemiga en (2,0) a distancia 2 + Noche: 6 cian y **0 rojos** — la enemiga queda sin anillo | Cierra la mitad visual del doc 014 §3 (plan 063): el anillo rojo pinta con `calcular_rango_efectivo`, así lógica y UX no discrepan (el mismo escenario de día sí pinta rojo: bloque 4.c). Es la inversión del test trampa del 062, que falló a propósito al cablearse el recorte | [render-de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo.svg](bateria-tests/render-de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo.svg) |

![El cambio de entorno reconstruye los anillos](bateria-tests/render-el_cambio_de_entorno_reconstruye_los_anillos.svg)

*`el_cambio_de_entorno_reconstruye_los_anillos`: al mutar `EntornoBatalla` sin mover ninguna unidad, los 6 anillos viejos se despawnean y nacen 6 nuevos en las mismas casillas — la guarda `!entorno.is_changed()` es la que dispara el redibujado; la identidad de entidades es la prueba.*

![De noche el anillo rojo se recorta al alcance efectivo](bateria-tests/render-de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo.svg)

*`de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo`: de noche el anillo rojo **no** cae sobre la enemiga a distancia 2 — el disco pinta con `calcular_rango_efectivo` (alcance 1), la misma puerta que valida `sistema_movimiento_tactico`; el anillo verde punteado marca el recorte y el gris el rango base 2 del perfil.*

## Bloque 5 — Previsualización de ruta A* bajo el cursor (`actualizar_previsualizacion_ruta`, docs 020/021, plan 074)

El hover rastrea el cursor hasta una casilla del `TableroTactico` y la guarda en
`HexagonHoverActual`; al cambiar el hover (o la cola), el sistema despawnea los `IndicadorRuta`
anteriores y pinta un círculo por paso de `calcular_ruta_hexagonal` (el destino, más grande),
**esquivando las casillas ocupadas** por otras unidades: **verde** `srgba(0.2, 0.95, 0.45)` si
los PA alcanzan el coste de la ruta, **naranja** `srgba(0.95, 0.55, 0.15)` si no — la
previsualización avisa, no esconde. Las salidas limpias (sin ventana, cursor fuera, sin cámara,
hover `None`, cola vacía, turno de la IA, propia casilla, ruta `None`) son el contrato del
bloque, y el early-return de optimización (`hover igual && !cola.is_changed()`) se fija con el
test del segundo frame. Escala común: el disco procedural radio 4 de `tablero_listo` vía
`preview_con_tablero_procedural()` (terreno semilla 1042: `(0,0)` y `(1,0)` Bosque, `(2,0)`
Montana, `(0,1)` Llanura), o tableros propios con `con_casilla_logica`; activa con
`unidad_en`, ocupantes con `ficha_en`; los píxeles de los puntos se comparan contra
`a_pixel(RADIO_HEXAGONO)` con tolerancia y los colores, exactos.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `cursor_sobre_casilla_valida_pinta_la_ruta` | Cursor en `(2,0)` desde la activa en `(0,0)` con **PA 6** (la ruta cruza Bosque y Montana: coste 4): 2 puntos verdes (los pasos entrados, el origen se salta) en los píxeles de `(1,0)`/`(2,0)`, capa Z=6 y `HexagonHoverActual == Some((2,0))` | Es el camino feliz del 020/021 visto desde el render: si el skip del índice 0 fallara, la ruta pintaría encima de la ficha; si la capa Z cambiara, quedaría bajo los anillos cian | [render-cursor_sobre_casilla_valida_pinta_la_ruta.svg](bateria-tests/render-cursor_sobre_casilla_valida_pinta_la_ruta.svg) |
| `ruta_cara_con_pacos_de_menos_se_pinta_en_naranja` | Misma ruta (coste 4) con PA 1: 2 puntos **naranjas** y 0 verdes | Fija la mitad «aviso» del color: sin esto, un refactor que pintara todo en verde regalaría movimiento falso al jugador | [render-ruta_cara_con_pacos_de_menos_se_pinta_en_naranja.svg](bateria-tests/render-ruta_cara_con_pacos_de_menos_se_pinta_en_naranja.svg) |
| `cursor_fuera_del_tablero_no_pinta_nada` | Cursor en un píxel sin casilla registrada: hover `None` y 0 puntos | El `TableroTactico` manda sobre la rejilla infinita de `desde_pixel`: sin esto, el hover «pintaría» hexes inexistentes | [render-cursor_fuera_del_tablero_no_pinta_nada.svg](bateria-tests/render-cursor_fuera_del_tablero_no_pinta_nada.svg) |
| `cursor_sobre_la_propia_unidad_no_pinta` | Cursor sobre la casilla de la activa: 0 puntos pero hover `Some` | La ruta trivial de coste 0 (la fija `orden_a_la_propia_casilla_no_cobra_nada` en `game_systems`) no debe dibujarse como si fuera un viaje | [render-cursor_sobre_la_propia_unidad_no_pinta.svg](bateria-tests/render-cursor_sobre_la_propia_unidad_no_pinta.svg) |
| `turno_de_la_ia_no_pinta_ruta` | Activa con `bando_jugador = false`: 0 puntos | El hover es UX del jugador; en turno de la IA la previsualización debe callarse (mismo criterio que el CASO C del movimiento) | [render-turno_de_la_ia_no_pinta_ruta.svg](bateria-tests/render-turno_de_la_ia_no_pinta_ruta.svg) |
| `cola_vacia_no_pinta_ni_panica` | Cursor válido sin ninguna unidad en la cola: 0 puntos, sin panic | Indexar `orden_unidades` con la cola vacía paniquearía en Update; la guarda `is_empty()` es la que lo evita | [render-cola_vacia_no_pinta_ni_panica.svg](bateria-tests/render-cola_vacia_no_pinta_ni_panica.svg) |
| `destino_inalcanzable_no_pinta` | Tablero con `(0,0)` y `(2,0)` pero sin `(1,0)`: el A* devuelve `None` → 0 puntos, hover registrado | Ejercita el `None` del pathfinding a través del render: un `unwrap` del `Option` paniquearía en cada frame con el cursor puesto | [render-destino_inalcanzable_no_pinta.svg](bateria-tests/render-destino_inalcanzable_no_pinta.svg) |
| `aliado_bloquea_y_la_ruta_rodea` | Aliada en `(1,0)`: la ruta esquiva por `(0,1)`[Llanura]→`(1,1)`[Bosque]→`(2,0)`[Montana] y paga 5 PA (PA 6 → verde, 3 puntos en el rodeo) | Las ocupadas del render son las mismas que consume `sistema_movimiento_tactico`: lo que se previsualiza debe ser lo que se ejecutará (GDD 07, «rodeo») | [render-aliado_bloquea_y_la_ruta_rodea.svg](bateria-tests/render-aliado_bloquea_y_la_ruta_rodea.svg) |
| `mover_el_cursor_redibuja_la_ruta` | Dos `update()`: al pasar el cursor de `(2,0)` a `(1,0)` los puntos viejos se despawnean y nace el nuevo | Sin limpieza, el tablero se llenaría de fantasma cada vez que el jugador pasea el ratón; es el contrato «borrar y volver a pintar» del sistema | [render-mover_el_cursor_redibuja_la_ruta.svg](bateria-tests/render-mover_el_cursor_redibuja_la_ruta.svg) |
| `el_segundo_frame_sin_cambio_no_duplica` | Mismo hover y cola sin cambios entre dos `update()`: siguen 2 puntos, no 4 | Fija el early-return de optimización: sin él, cada frame duplicaría los puntos de la ruta (60 spawns/segundo) | [render-el_segundo_frame_sin_cambio_no_duplica.svg](bateria-tests/render-el_segundo_frame_sin_cambio_no_duplica.svg) |
| `sin_ventana_o_cursor_fuera_sale_limpio` | Dos sub-Apps: sin ventana primaria y con `cursor_position() == None` | Las dos guardas de entrada del sistema (las mismas del bloque 3): sin ellas, `.single()`/`unwrap` paniquearían en cada arranque headless | [render-sin_ventana_o_cursor_fuera_sale_limpio.svg](bateria-tests/render-sin_ventana_o_cursor_fuera_sale_limpio.svg) |
| `el_clima_embarrado_cambia_el_color_de_la_ruta` | Ruta por Bosque con PA 3: despejado cuesta 3 → verde; lluvia cuesta 4 → naranja | Integra la tabla de costes del GDD 01 en la UX: el barro debe verse caro también antes de clicar, no solo al ejecutar | [render-el_clima_embarrado_cambia_el_color_de_la_ruta.svg](bateria-tests/render-el_clima_embarrado_cambia_el_color_de_la_ruta.svg) |

![Cursor sobre casilla válida pinta la ruta](bateria-tests/render-cursor_sobre_casilla_valida_pinta_la_ruta.svg)

*`cursor_sobre_casilla_valida_pinta_la_ruta`: camino feliz — activa en `(0,0)` con PA 6, cursor en `(2,0)` (coste 4 por Bosque + Montana): dos puntos verdes en los pasos entrados `(1,0)`/`(2,0)`, capa Z=6 y hover registrado en `HexagonHoverActual`.*

![Ruta cara con pacos de menos se pinta en naranja](bateria-tests/render-ruta_cara_con_pacos_de_menos_se_pinta_en_naranja.svg)

*`ruta_cara_con_pacos_de_menos_se_pinta_en_naranja`: la misma ruta con PA 1 se pinta entera en naranja — el aviso de «no alcanza» es parte del contrato del color.*

![Cursor fuera del tablero no pinta nada](bateria-tests/render-cursor_fuera_del_tablero_no_pinta_nada.svg)

*`cursor_fuera_del_tablero_no_pinta_nada`: píxel sin casilla registrada → hover `None` y tablero limpio: la rejilla infinita de `desde_pixel` se recorta por el `TableroTactico`.*

![Cursor sobre la propia unidad no pinta](bateria-tests/render-cursor_sobre_la_propia_unidad_no_pinta.svg)

*`cursor_sobre_la_propia_unidad_no_pinta`: el hover se registra (`Some((0,0))`) pero no se traza ruta — la casilla de la propia ficha no es un viaje.*

![Turno de la IA no pinta ruta](bateria-tests/render-turno_de_la_ia_no_pinta_ruta.svg)

*`turno_de_la_ia_no_pinta_ruta`: con la activa de bando IA no hay puntos — la previsualización es UX del jugador en su turno.*

![Cola vacía no pinta ni panica](bateria-tests/render-cola_vacia_no_pinta_ni_panica.svg)

*`cola_vacia_no_pinta_ni_panica`: cursor válido pero cola de iniciativa vacía → la guarda `is_empty()` sale limpia sin indexar la fila inexistente.*

![Destino inalcanzable no pinta](bateria-tests/render-destino_inalcanzable_no_pinta.svg)

*`destino_inalcanzable_no_pinta`: `(1,0)` sin registrar corta el camino: el A* devuelve `None`, el `Option` se maneja sin `unwrap` y no se pinta nada.*

![Aliado bloquea y la ruta rodea](bateria-tests/render-aliado_bloquea_y_la_ruta_rodea.svg)

*`aliado_bloquea_y_la_ruta_rodea`: la aliada en `(1,0)` força el rodeo por `(0,1)`→`(1,1)`→`(2,0)` (5 PA: Llanura + Bosque + Montana) — lo mismo que ejecutaría el movimiento real.*

![Mover el cursor redibuja la ruta](bateria-tests/render-mover_el_cursor_redibuja_la_ruta.svg)

*`mover_el_cursor_redibuja_la_ruta`: al mover el cursor de `(2,0)` a `(1,0)` los puntos viejos se despawnean y nace el nuevo — sin fantasma acumulado.*

![El segundo frame sin cambio no duplica](bateria-tests/render-el_segundo_frame_sin_cambio_no_duplica.svg)

*`el_segundo_frame_sin_cambio_no_duplica`: mismo hover y cola sin cambios → el early-return evita duplicar los puntos frame a frame.*

![Sin ventana o cursor fuera sale limpio](bateria-tests/render-sin_ventana_o_cursor_fuera_sale_limpio.svg)

*`sin_ventana_o_cursor_fuera_sale_limpio`: las dos guardas de entrada — sin ventana primaria no hay cursor que leer; con el cursor fuera no hay mundo que convertir.*

![El clima embarrado cambia el color de la ruta](bateria-tests/render-el_clima_embarrado_cambia_el_color_de_la_ruta.svg)

*`el_clima_embarrado_cambia_el_color_de_la_ruta`: la misma ruta por bosque con PA 3 — despejado (coste 3) sale verde; bajo la lluvia (coste 4, el barro) sale naranja.*

## Bloque 6 — Barras de vida de las unidades (`agregar_barras_vida_unidades`, doc 026 §1, plan 087)

El doc 026 pide dos sistemas: el de **nacimiento** (este bloque) y el de **actualización
reactiva** (`actualizar_barras_vida`, §2 — tiene su bloque 7 desde el plan 088). El primero
detecta unidades recién spawnadas (`Added<Unidad>`) y les engancha **dos hijas**: el fondo
oscuro `srgba(0.1, 0.1, 0.1, 0.85)` en `(0, −0.58·RADIO, 1)` y el relleno proporcional a
`vida_actual / vida_maxima` en la capa Z = 2, con el **semáforo** del doc 026 (verde > 50 %,
amarillo 25–50 %, rojo < 25 %) y el vaciado anclado a la izquierda
(`offset_x = −(ANCHO·(1−p))·0.5`, `ANCHO = 1.1·RADIO = 55`). Al ser hijas de la ficha viajan
pegadas cuando la mueve `sincronizar_visuales_unidades` — no hay sistema propio para eso.

El andamiaje (`app_barras`) es `app_render()` + el sistema en `Update`; `ficha_con_vida()`
spawnea `Unidad + Estadisticas` (los tres campos, la barra solo lee los dos de vida) y las
hijas se leen por `ChildOf` clasificándolas por el marcador `BarraVidaRelleno`
(helper `barras_de`, que peta si no hay una de cada). Los extremos del porcentaje se fijan con
las dos guardas del sistema: `.max(1)` en `vida_maxima` (sin división por cero) y
`clamp(0.0, 1.0)` (ni vida negativa ni curación por encima del máximo rompen la barra).

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `el_color_de_salud_verde_arriba_de_mitad` | Porcentajes **estrictamente mayores que 0.5** (1.0, 0.75, 0.51) → verde `srgb(0.2, 0.9, 0.3)` exacto | Fija la mitad sana del semáforo y que la frontera del verde es `>` no `>=`: el 0.5 exacto NO es verde | [render-el_color_de_salud_verde_arriba_de_mitad.svg](bateria-tests/render-el_color_de_salud_verde_arriba_de_mitad.svg) |
| `el_color_de_salud_amarillo_entre_cuarto_y_mitad` | Porcentajes en `(0.25, 0.5]` (0.5 frontera, 0.4, 0.26) → amarillo `srgb(0.95, 0.8, 0.15)` exacto | La franja media del aviso: el **0.5 exacto cae aquí** porque la condición del verde es estricta; cambiarla regalaría un «todo bien» justo en la mitad | [render-el_color_de_salud_amarillo_entre_cuarto_y_mitad.svg](bateria-tests/render-el_color_de_salud_amarillo_entre_cuarto_y_mitad.svg) |
| `el_color_de_salud_rojo_hasta_un_cuarto` | Porcentajes **menores o iguales que 0.25** (0.25 frontera, 0.1, 0.0, negativo) → rojo `srgb(0.95, 0.2, 0.2)` exacto | La franja crítica: el 0.25 exacto ya es rojo y los negativos (vida por debajo de cero, antes del `clamp` del sistema) también — el semáforo no paniquea con basura | [render-el_color_de_salud_rojo_hasta_un_cuarto.svg](bateria-tests/render-el_color_de_salud_rojo_hasta_un_cuarto.svg) |
| `unidad_nueva_recibe_fondo_y_relleno` | Ficha 10/10 recién spawnada → **exactamente 2 hijas** con `ChildOf`: fondo en `(0, −29, 1)` con `srgba(0.1, 0.1, 0.1, 0.85)` y relleno en `(0, −29, 2)` con `scale.x = 1.0` y verde | El camino feliz del doc 026 §1: sin las dos hijas no hay barra; con una sola, o media barra. Los colores exactos son el contrato visual del GDD 03 | [render-unidad_nueva_recibe_fondo_y_relleno.svg](bateria-tests/render-unidad_nueva_recibe_fondo_y_relleno.svg) |
| `el_relleno_se_encoge_proporcional_a_la_vida` | 5/10 → amarillo, `scale.x = 0.5`, `offset_x = −13.75`; 2/10 → rojo, `scale.x = 0.2`, `offset_x = −22.0` | La proporcionalidad y el anclado a la izquierda: la fórmula `−(55·(1−p))·0.5` vacía la barra **de derecha a izquierda**, no hacia el centro (si el signo cambiara, la barra se vaciaría por los dos lados) | [render-el_relleno_se_encoge_proporcional_a_la_vida.svg](bateria-tests/render-el_relleno_se_encoge_proporcional_a_la_vida.svg) |
| `el_segundo_frame_no_duplica_las_barras` | Tras el primer `update()` (nacen las 2 barras), un segundo no engancha repetidas: siguen 2 hijas | El filtro `Added<Unidad>` es el contrato de no duplicar: sin él, cada fotograma colgaría dos rectángulos más por unidad (60 spawns/segundo) | [render-el_segundo_frame_no_duplica_las_barras.svg](bateria-tests/render-el_segundo_frame_no_duplica_las_barras.svg) |
| `unidad_sin_estadisticas_se_ignora` | Entidad con `Unidad` pero sin `Estadisticas`: 0 hijas | La query exige `&Estadisticas` para leer la vida: mejor sin barra que un panic leyendo una vida inexistente (las fichas del juego siempre la llevan, pero el filtro lo fija) | [render-unidad_sin_estadisticas_se_ignora.svg](bateria-tests/render-unidad_sin_estadisticas_se_ignora.svg) |
| `las_barras_comparten_una_sola_malla` | Dos unidades en el mismo fotograma: los 4 `Mesh2d` apuntan a un único `Handle<Mesh>` (`Rectangle(55, 6)` creado una vez) y los dos fondos comparten el mismo material oscuro | El mismo contrato de recursos que `las_sesenta_y_una_casillas_comparten_malla`: una malla por barra multiplicaría la subida a GPU; los materiales del relleno, en cambio, son uno por unidad (cada porcentaje puede tener su color) | [render-las_barras_comparten_una_sola_malla.svg](bateria-tests/render-las_barras_comparten_una_sola_malla.svg) |
| `los_extremos_de_vida_se_recortan_sin_romper` | `(0, 0)` → rojo sin pánico (la `.max(1)` convierte 0/0 en 0/1); `(-5, 10)` → rojo con `scale.x = 0` y `offset_x = −27.5`; `(15, 10)` → verde con `scale.x = 1.0` | Las dos guardas del porcentaje: la división por cero y los valores fuera de rango no pueden tumbar el frame — la barra vacía se desplaza −(55·1)·0.5 = −27.5 px y la llena se queda centrada | [render-los_extremos_de_vida_se_recortan_sin_romper.svg](bateria-tests/render-los_extremos_de_vida_se_recortan_sin_romper.svg) |

![El semáforo verde: cualquier porcentaje estrictamente mayor que 0.5](bateria-tests/render-el_color_de_salud_verde_arriba_de_mitad.svg)

*`el_color_de_salud_verde_arriba_de_mitad`: 1.0, 0.75 y 0.51 de vida son verde `srgb(0.2, 0.9, 0.3)` — la condición es `> 0.5`, así que el 0.5 exacto NO entra aquí.*

![El semáforo amarillo: la franja (0.25, 0.5] con el 0.5 exacto dentro](bateria-tests/render-el_color_de_salud_amarillo_entre_cuarto_y_mitad.svg)

*`el_color_de_salud_amarillo_entre_cuarto_y_mitad`: 0.5 (frontera), 0.4 y 0.26 son amarillo `srgb(0.95, 0.8, 0.15)`; el 0.25 exacto ya cae en el rojo del test siguiente.*

![El semáforo rojo: hasta un cuarto, frontera incluida](bateria-tests/render-el_color_de_salud_rojo_hasta_un_cuarto.svg)

*`el_color_de_salud_rojo_hasta_un_cuarto`: 0.25 (frontera), 0.1, 0.0 y −0.5 son rojo `srgb(0.95, 0.2, 0.2)` — la franja crítica no paniquea con porcentajes negativos.*

![Una ficha 10/10 nace con fondo oscuro y relleno verde a ancho completo](bateria-tests/render-unidad_nueva_recibe_fondo_y_relleno.svg)

*`unidad_nueva_recibe_fondo_y_relleno`: el camino feliz — exactamente 2 hijas: el fondo `srgba(0.1, 0.1, 0.1, 0.85)` en `(0, −29, 1)` y el relleno verde en `(0, −29, 2)` con `scale.x = 1.0`; el rectángulo mide 55×6 (`ANCHO_BARRA_VIDA = 1.1·RADIO`).*

![El relleno se encoge proporcional a la vida: 5/10 amarillo a la mitad, 2/10 rojo a la quinta](bateria-tests/render-el_relleno_se_encoge_proporcional_a_la_vida.svg)

*`el_relleno_se_encoge_proporcional_a_la_vida`: 5/10 → amarillo con `scale.x = 0.5` y desplazamiento −13.75; 2/10 → rojo con `scale.x = 0.2` y −22.0. La barra se vacía de derecha a izquierda, anclada a la izquierda por `−(ANCHO·(1−p))·0.5`.*

![El segundo frame no duplica las barras: Added&lt;Unidad&gt; solo dispara una vez](bateria-tests/render-el_segundo_frame_no_duplica_las_barras.svg)

*`el_segundo_frame_no_duplica_las_barras`: fotograma 1 — la ficha es `Added` y nacen las 2 barras; fotograma 2 — la ficha ya no es recién añadida y la query sale vacía: siguen 2 hijas.*

![Una Unidad sin Estadisticas se ignora: 0 hijas](bateria-tests/render-unidad_sin_estadisticas_se_ignora.svg)

*`unidad_sin_estadisticas_se_ignora`: la query `(Entity, &Estadisticas), Added<Unidad>` no casa con la ficha incompleta — sin barra es mejor que un panic leyendo una vida inexistente.*

![Dos unidades comparten una única malla Rectangle y un único material de fondo](bateria-tests/render-las_barras_comparten_una_sola_malla.svg)

*`las_barras_comparten_una_sola_malla`: 4 rectángulos (2 unidades × fondo + relleno) apuntan a un único `Handle<Mesh>` y los dos fondos al mismo `Handle<ColorMaterial>` oscuro; los rellenos llevan material propio porque sus colores difieren.*

![Los extremos de vida se recortan sin romper: 0/0, negativa y por encima del máximo](bateria-tests/render-los_extremos_de_vida_se_recortan_sin_romper.svg)

*`los_extremos_de_vida_se_recortan_sin_romper`: `(0,0)` → la `.max(1)` evita la división por cero (rojo, `scale.x = 0`); `(-5,10)` → clamp inferior (rojo, desplazado −27.5); `(15,10)` → clamp superior (verde, lleno).*

## Bloque 7 — Actualización de las barras de vida (`actualizar_barras_vida`, doc 026 §2, plan 088)

La mitad reactiva del doc 026: el sistema escucha `Changed<Estadisticas>` sobre las unidades
(`With<Unidad>`) y, por cada una, recorre sus hijas buscando la que lleva el marcador
`BarraVidaRelleno` —solo el relleno; el fondo queda intacto— y le reescribe `scale.x` al nuevo
porcentaje, `translation.x` al desplazamiento anclado a la izquierda
(`offset_x = −(ANCHO·(1−p))·0.5`) y el color del material del semáforo de `obtener_color_salud`.
Cierra la **deuda 17** del [mapa de arquitectura](../arquitectura/readme.md): la barra ya no se
queda congelada en el valor del spawn.

El andamiaje (`app_barras_actualizables`) es el del bloque 6 + este sistema en `Update` (el
helper `app_barras` se queda con el nacimiento a propósito). La mutación sigue el patrón del
repo (`app.world_mut().get_mut::<Estadisticas>(e).unwrap().vida_actual = X`, como en
`combat_system` y `ui_system`): el `DerefMut` de Bevy marca el tick de cambio y el
`Changed<Estadisticas>` lo ve en el siguiente `update()`.

| Test | Qué comprueba | Por qué importa | Figura |
|---|---|---|---|
| `el_dano_encoge_el_relleno_y_amarillea` | Una ficha 10/10 (verde, ancha) que baja a 5/10: `scale.x = 0.5`, `offset_x = −13.75`, amarillo exacto | El camino feliz del daño: sin esta reescala la barra mentiría (seguiría llena después de un golpe) | [render-el_dano_encoge_el_relleno_y_amarillea.svg](bateria-tests/render-el_dano_encoge_el_relleno_y_amarillea.svg) |
| `la_curacion_hace_crecer_el_relleno_y_reverdece` | De 2/10 (rojo, quinta parte) a 8/10: `scale.x = 0.8`, `offset_x = −5.5`, verde exacto | La curación también dispara `Changed<Estadisticas>`: la barra crece y recobra color (la pocina del GDD no existe aún, pero el canal sí) | [render-la_curacion_hace_crecer_el_relleno_y_reverdece.svg](bateria-tests/render-la_curacion_hace_crecer_el_relleno_y_reverdece.svg) |
| `sin_cambio_de_estadisticas_el_relleno_queda_intacto` | Tres `update()` seguidos sin mutar nada: el relleno sigue 0.4 / −16.5 / amarillo (el del nacimiento) | La puerta `Changed<Estadisticas>` es reactiva, no un repintado por frame: sin ella, 60 reescalados por segundo por unidad | [render-sin_cambio_de_estadisticas_el_relleno_queda_intacto.svg](bateria-tests/render-sin_cambio_de_estadisticas_el_relleno_queda_intacto.svg) |
| `el_fondo_no_se_toca_al_actualizar` | Ficha que baja a 3/10: el **fondo** conserva `scale.x = 1.0`, offset 0 y su `srgba(0.1, 0.1, 0.1, 0.85)`; solo el relleno pasa a 0.3 / −19.25 / amarillo | El contrato de las dos hijas: el fondo es el «hueco» fijo de la barra; si el sistema lo encogiera, la barra parecería flotar sobre el panel | [render-el_fondo_no_se_toca_al_actualizar.svg](bateria-tests/render-el_fondo_no_se_toca_al_actualizar.svg) |
| `una_ficha_sin_hijas_no_pane_a_un_cambio` | App con **solo** el sistema de actualización: una ficha con `Unidad + Estadisticas` cambia de vida → sin pánico y 0 hijas | El bucle de hijas recorre la nada: las unidades spawnadas por caminos que no pasen por `agregar_barras_vida_unidades` (p. ej. guardado futuro) no tumban el frame | [render-una_ficha_sin_hijas_no_pane_a_un_cambio.svg](bateria-tests/render-una_ficha_sin_hijas_no_pane_a_un_cambio.svg) |
| `cada_unidad_actualiza_solo_su_relleno` | Dos fichas 10/10; una baja a 4/10: solo esa se encoge y amarillea, la otra sigue 1.0 / 0 / verde | Los materiales del relleno son **por unidad** (lo compartido es solo la malla): si se compartiera el material, herir a una pintaría la barra de todas | [render-cada_unidad_actualiza_solo_su_relleno.svg](bateria-tests/render-cada_unidad_actualiza_solo_su_relleno.svg) |
| `los_extremos_en_vivo_se_recortan` | La misma ficha cae a 0/0 (rojo, `scale.x = 0`, −27.5) y rebota a 15/10 (verde, `scale.x = 1.0`, 0): sin pánico | Las guardas `.max(1)` y `clamp(0.0, 1.0)` del doc 026 **en vivo**, no solo en el spawn: la muerte y la curación salvadora no rompen la barra | [render-los_extremos_en_vivo_se_recortan.svg](bateria-tests/render-los_extremos_en_vivo_se_recortan.svg) |
| `el_cruce_de_umbrales_repinta_el_semaforo_en_cadena` | Cadena de daños 10→6→5→3→2→0 sobre /10: verde, verde, **amarillo en la frontera 0.5**, amarillo, rojo, rojo vacío (0.0 / −27.5) | El semáforo se reevalúa en cada cambio: la barra no se queda clavada en el color del nacimiento; fija también la frontera estricta del verde (el 0.5 exacto es amarillo) | [render-el_cruce_de_umbrales_repinta_el_semaforo_en_cadena.svg](bateria-tests/render-el_cruce_de_umbrales_repinta_el_semaforo_en_cadena.svg) |

![El daño encoge el relleno y amarillea: 10/10 verde lleno → 5/10 amarillo a la mitad](bateria-tests/render-el_dano_encoge_el_relleno_y_amarillea.svg)

*`el_dano_encoge_el_relleno_y_amarillea`: `Changed<Estadisticas>` dispara la reescala — `scale.x = 0.5`, `translation.x = −13.75` y amarillo `srgb(0.95, 0.8, 0.15)`.*

![La curación hace crecer el relleno y reverdece: 2/10 rojo → 8/10 verde a ocho décimos](bateria-tests/render-la_curacion_hace_crecer_el_relleno_y_reverdece.svg)

*`la_curacion_hace_crecer_el_relleno_y_reverdece`: subir de 2/10 a 8/10 devuelve `scale.x = 0.8`, `translation.x = −5.5` y verde `srgb(0.2, 0.9, 0.3)`.*

![Sin cambio de Estadisticas el relleno queda intacto: tres fotogramas sin mutación](bateria-tests/render-sin_cambio_de_estadisticas_el_relleno_queda_intacto.svg)

*`sin_cambio_de_estadisticas_el_relleno_queda_intacto`: la query `(With<Unidad>, Changed<Estadisticas>)` sale vacía si nadie toca la vida — el relleno conserva el 0.4 / −16.5 / amarillo del nacimiento.*

![El fondo no se toca al actualizar: hueco fijo, solo el relleno reescala](bateria-tests/render-el_fondo_no_se_toca_al_actualizar.svg)

*`el_fondo_no_se_toca_al_actualizar`: con la ficha a 3/10 el fondo sigue en `(0, −29, 1)` con `scale.x = 1.0` y su gris oscuro; el relleno pasa a 0.3 / −19.25 (amarillo, 30 % > 25 %).*

![Una ficha sin hijas no pefa a un cambio: el bucle de hijos recorre la nada](bateria-tests/render-una_ficha_sin_hijas_no_pane_a_un_cambio.svg)

*`una_ficha_sin_hijas_no_pane_a_un_cambio`: la app registra solo `actualizar_barras_vida`; la ficha cambia de vida y el sistema itera sobre `Children` vacío sin pánico (0 hijas).*

![Cada unidad actualiza solo su relleno: materiales por unidad, no compartidos](bateria-tests/render-cada_unidad_actualiza_solo_su_relleno.svg)

*`cada_unidad_actualiza_solo_su_relleno`: la herida pasa a 0.4 / −16.5 / amarillo; la intacta sigue 1.0 / 0 / verde — cada relleno lleva su propio `Handle<ColorMaterial>`.*

![Los extremos en vivo se recortan: 0/0 rojo vacío y 15/10 verde lleno en la misma ficha](bateria-tests/render-los_extremos_en_vivo_se_recortan.svg)

*`los_extremos_en_vivo_se_recortan`: la guarda `.max(1)` convierte 0/0 en 0/1 (rojo, −27.5 px) y el `clamp(0.0, 1.0)` recorta 15/10 a 1.0 (verde, centrado) — sin pánico en ningún salto.*

![El cruce de umbrales repinta el semáforo en cadena: verde → amarillo (frontera 0.5) → rojo](bateria-tests/render-el_cruce_de_umbrales_repinta_el_semaforo_en_cadena.svg)

*`el_cruce_de_umbrales_repinta_el_semaforo_en_cadena`: 6/10 verde, 5/10 amarillo (la frontera estricta), 3/10 amarillo, 2/10 rojo y 0/10 rojo vacío (`scale.x = 0`, −27.5 px).*

## Qué NO cubre todavía

- **El factor `0.94` de `RegularPolygon`** (el hueco entre hexágonos de 005): es detalle visual de la malla; se valida en ventana, no por handle equality. El doc 048 lo eliminará al pasar a losetas Kenney texturizadas.
- **`Without<RutaMovimientoVisual>`** (doc 042): la consulta del sistema tendrá que excluir fichas en animación cuando ese componente exista; hoy no existe y no hay nada que assertion.
- **Materiales con textura** (doc 048), **niebla de guerra** (doc 043) y **minimapa** (docs 044-047) no existen todavía en `render_system.rs`; cuando se implementen, heredará bloque propio en esta batería. Los **indicadores de rango** (docs 008/013) ya tienen su bloque 4 y el sistema está registrado en `Update` de `main.rs` (plan 037); lo que falta del doc 008 es la selección visual de unidad (resaltado de la ficha, no de sus casillas).
- **El recorte por Niebla fotografiado en el anillo**: desde el 063 el anillo rojo lee `calcular_rango_efectivo` (Noche **y** Niebla), pero en el tablero solo está fotografiada la **Noche** (bloque 4.d); la Niebla se fija a nivel de unidad en la batería de `environment_system` (`la_niebla_recorta_al_arquero_a_un_hexagono`). Si alguien bifurcara el recorte clima a clima, este hueco se haría visible. La mitad lógica vive en el bloque 9 de la batería de `game_systems` (plan 061) — la orden nocturna del arquero a distancia 2 se descarta ahí.
- **Zoom de la cámara en el picking**: `viewport_to_world_2d` lo aplica solo, pero forzar un zoom headless depende de cómo `Projection` rellena `clip_from_view` sin render world; no vale la pena simular el resto antes de tener cámara real (doc 024).
- **Ratón derecho, arrastrar selección o clic mantenido**: `detectar_clic_tablero` solo escucha el flanco de `MouseButton::Left`; la UI contextual llegará con documentos propios.
- **Lo que hace el consumidor de la orden**: los 8 tests del bloque 3 afirman la *emisión* del mensaje; que `sistema_movimiento_tactico` lo valide (existe, es vecino, hay PA) se testea en la [batería de `game_systems`](bateria-tests-game-systems.md).
- **El redibujado al cambiar PA**: la optimización del bloque 5 solo vigila el hover y la cola (`hover igual && !cola.is_changed()`); si la activa gasta PA sin mover el cursor, el color verde/naranja de la ruta queda obsoleto hasta el siguiente movimiento del ratón. Es diseño del WIP (plan 074): los tests nunca cambian PA entre dos `update()` con el mismo cursor, y arreglarlo (p. ej. firmando `Changed<PuntosAccion>` en la guarda) exige otro plan.
- **La ejecución de la ruta previsualizada**: el bloque 5 fija lo que se **dibuja** antes de clicar; que el clic ejecute ese mismo coste (PA, ocupadas, guards) vive en el bloque 10 de la [batería de `game_systems`](bateria-tests-game-systems.md) y en la de [`pathfinding_system`](bateria-tests-pathfinding-system.md).
- **El arrastre de la barra al mover la ficha**: las dos hijas viajan pegadas al padre por jerarquía `ChildOf` (lo mueve `sincronizar_visuales_unidades` en el bloque 2), no hay sistema propio ni test de «la barra sigue a la ficha» — cuando el doc 042 anime el desplazamiento, la barra deberá viajar con el sprite animado.

## Relación con el resto del proyecto

- **Paso 005 (renderizado hexagonal)**: esta batería ES la verificación automatizada del paso — rejilla, materiales y colocación.
- **Paso 006 (fórmula inversa y mouse picking)**: su mitad matemática (`desde_pixel`) se testea en la batería de `hex_grid` (bloque 7); su mitad de entrada (ventana → mundo + emisión) vuelve a estar cubierta por el bloque 3 de aquí, con cámara y ventana de mentira.
- **Doc 007 (movimiento con ratón)**: `detectar_clic_tablero` emite `EventoOrdenMovimiento { destino }` y `sistema_movimiento_tactico` lo consume (bloque 3 de aquí ↔ [batería de `game_systems`](bateria-tests-game-systems.md)); `cambio_de_posicion_mueve_el_sprite` prueba la mitad del sprite de vuelta; `dibujar_tablero_rellena_el_mapa_logico` fija el mapa que valida el movimiento.
- **Doc 024 (cámara)**: `camara_desplazada_cambia_la_orden_emitida` prueba que el picking sigue a la cámara; cuando exista la cámara real de la app, estos tests siguen valiendo porque montan la suya propia.
- **Doc 042 (animación de desplazamiento)**: `sin_cambio_no_vuelve_a_mover` deja probado el contrato `Changed<>` sobre el que se apoyará `animar_desplazamiento_unidades`; el bloque 4 depende del mismo disparador para redibujar los anillos tras un movimiento.
- **Docs 008/013 (anillos de rango)**: el bloque 4 fija el contrato completo de `actualizar_indicadores_rango` — ruta rápida, cola vacía, sin PA, filtrado por el mapa lógico y, desde el 045, el color por ocupante (cian mover / rojo atacar / aliado bloqueado); desde el 013 el rojo recorre todo el disco `rango_ataque` (bloque 4.c). Está registrado en la cadena `Update` de `main.rs` desde el plan 037. Pendiente del doc 008: la selección visual de la unidad activa.
- **Doc 014 §3 (alcance efectivo, planes 062/063)**: el bloque 4.d fija que la guarda del indicador reacciona al cambio de `EntornoBatalla` (`el_cambio_de_entorno_reconstruye_los_anillos`) y que el disco rojo **lee** el alcance efectivo (`de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo`, plan 063). La mitad lógica del 014 §3 vive en el bloque 9 de la [batería de `game_systems`](bateria-tests-game-systems.md); ambas mitades están cableadas: lógica y UX no discrepan.
- **Planes 044/045 (ocupación por bando)**: el anillo rojo es el espejo visual del `EventoAtaque` que emite `sistema_movimiento_tactico` al clicar un enemigo alcanzable (adyacente o dentro de `rango_ataque`, bloque 8 de `game_systems`) — la misma decisión (comparar `PerfilCombate.bando_jugador`) testada en los bloques 6 y 8 de `game_systems` y 4.b/4.c de aquí.
- **Docs 044-047 (minimapa)**: consumen `RADIO_HEXAGONO` y `a_pixel` exportados desde este módulo; los asserts de posiciones garantizan que la escala del minimapa no puede divergir del tablero. La segunda cámara ya tiene test: `dos_camaras_no_emite_orden` documenta hoy el `.single()` que habrá que resolver cuando el minimapa exista.
- **Doc 048 (Kenney hex pack)**: cambiará los `ColorMaterial` por texturas; los tests de handles compartidos y componentes seguirán valiendo, los de color exacto se actualizarán a propósito (como se documentó con `obtener_vecino_envuelve_la_direccion` en la batería de `hex_grid`).
- **Docs 020/021 (pathfinding y previsualización, planes 072-074)**: el bloque 5 es la mitad **visual** del 020 — `actualizar_previsualizacion_ruta` consume `calcular_ruta_hexagonal` (motor testado en la [batería de `pathfinding_system`](bateria-tests-pathfinding-system.md)) y pinta su ruta con el coste del GDD 01; la mitad de **ejecución** vive en el bloque 10 de la [batería de `game_systems`](bateria-tests-game-systems.md). Lo que falta del 021 es el consumidor definitivo de la ruta (animación paso a paso del doc 042), no el motor ni la previsualización.
- **Doc 026 (barras de vida, planes 087/088)**: el bloque 6 es la mitad de **nacimiento** del 026 §1 — lee `Estadisticas` (escrito por `game_systems` al spawnear y por `procesar_combate` al herir) y pinta el semáforo del GDD 03 «Barras de vida»; el bloque 7 es la mitad **reactiva** (§2, `actualizar_barras_vida` sobre `Changed<Estadisticas>`): el daño y la curación reescalan el relleno y repintan el semáforo. Los dos sistemas están registrados en `Update` de `main.rs` (plan 088) y el paso 026 queda completo: el GDD 03 pasa a ✅.

> Nota de números: los tests usan `RADIO_HEXAGONO = 50.0`, igual que toda la batería — el estándar de diseño del GDD son 40.0 px por casilla en HD. La divergencia está declarada también en la batería de `hex_grid` (bloque 7); cambiar la constante arrastra a los dos bloques sin reescribirlos.
