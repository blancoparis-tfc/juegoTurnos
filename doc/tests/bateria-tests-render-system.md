# Batería de tests de `render_system.rs`

Explicación de los 9 tests unitarios del módulo `render_system::tests` (en `src/render_system.rs`). Cubren las dos mitades del renderizado del tablero: el nacimiento del mapa de prueba (`dibujar_tablero_inicial`, sistema Startup que genera los 9 hexágonos de la rejilla 3×3 del paso 005) y la sincronización de fichas (`sincronizar_visuales_unidades`, que traduce `PosicionHex` al `Transform` del sprite solo cuando la posición cambia; qué es exactamente ese «sprite» está en [`el-sprite.md`](../conceptos/ecs/el-sprite.md)).

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test render_system::tests              # toda la batería
cargo test render_system::tests::nombre      # un test concreto
```

## Decisiones de diseño

- **Tests inline (`#[cfg(test)] mod tests` dentro del archivo)**: igual que `hex_grid`, `game_systems` y `combat_system` — `hex_tactics` es un crate binario y Rust no permite tests de integración (`tests/`) contra un binario.
- **`MinimalPlugins` + `Assets` a mano**: los tests de sistemas Bevy nunca usan `DefaultPlugins` (abriría ventana y audio). `MinimalPlugins` no trae `AssetPlugin`, así que `app_render()` inicializa `Assets<Mesh>` y `Assets<ColorMaterial>` con `init_resource` — es todo lo que necesitan los `ResMut<Assets<…>>` de los sistemas para correr headless.
- **Se prueba el `World`, no la GPU**: no hay ventana ni framebuffer en los tests. Lo que se assertion es lo que el renderer *consumiría*: que cada casilla tenga `Mesh2d` + `MeshMaterial2d` + `Transform` con los handles y valores correctos. El dibujo real en pantalla lo valida la ventana del juego (doc 005, "ejemplos prácticos").
- **Colores comparados exactos, posiciones con tolerancia `1e-3`** (helper `casi_iguales`, el mismo de `hex_grid::tests`): el color del `ColorMaterial` es el literal `Color::srgb` almacenado sin operaciones flotantes intermedias, así que admite `==`; los píxeles salen de `a_pixel` (flotantes) y se comparan con margen.
- **El filtro `Changed<PosicionHex>` se fija observando el efecto**: en vez de meter las manos en los change-ticks de Bevy, el test mueve el `Transform` a mano entre dos `update()` y assertion que el sistema NO lo pisa en la segunda pasada. Es exactamente el contrato que necesitará la animación suave del doc 042.
- **La rejilla esperada se recalcula con el propio contrato del sistema**: el helper `casilla_en` re-aplica `a_pixel(RADIO_HEXAGONO)` por coordenada; si alguien cambia la fórmula de proyección (doc 005), los tests de aquí fallan al unísono con los de `hex_grid::tests` (bloque 6).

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

> La fórmula `a_pixel` proyectada está diagramada y testada en la batería de `hex_grid` ([bateria-tests-hex-grid.md](bateria-tests-hex-grid.md), bloque 6) — aquí solo se prueba que los sistemas la *usan* correctamente.

## Qué NO cubre todavía

- **El factor `0.94` de `RegularPolygon`** (el hueco entre hexágonos de 005): es detalle visual de la malla; se valida en ventana, no por handle equality. El doc 048 lo eliminará al pasar a losetas Kenney texturizadas.
- **`Without<RutaMovimientoVisual>`** (doc 042): la consulta del sistema tendrá que excluir fichas en animación cuando ese componente exista; hoy no existe y no hay nada que assertion.
- **Materiales con textura** (doc 048), **niebla de guerra** (doc 043), **minimapa** (docs 044-047) y **indicadores de rango** (docs 008/013): ninguno existe en `render_system.rs` todavía; cuando se implementen, heredará bloque propio en esta batería.
- **El registro de los sistemas en `main.rs`**: `dibujar_tablero_inicial` y `sincronizar_visuales_unidades` aún no están enganchados a `Startup`/`Update` en la app real (pendiente en `TODO.md`). Los tests ejercitan los sistemas directamente, igual que hacen las baterías de `game_systems` y `combat_system`.

## Relación con el resto del proyecto

- **Paso 005 (renderizado hexagonal)**: esta batería ES la verificación automatizada del paso — rejilla, materiales y colocación.
- **Doc 042 (animación de desplazamiento)**: `sin_cambio_no_vuelve_a_mover` deja probado el contrato `Changed<>` sobre el que se apoyará `animar_desplazamiento_unidades`.
- **Docs 044-047 (minimapa)**: consumen `RADIO_HEXAGONO` y `a_pixel` exportados desde este módulo; los asserts de posiciones garantizan que la escala del minimapa no puede divergir del tablero.
- **Doc 048 (Kenney hex pack)**: cambiará los `ColorMaterial` por texturas; los tests de handles compartidos y componentes seguirán valiendo, los de color exacto se actualizarán a propósito (como se documentó con `obtener_vecino_envuelve_la_direccion` en la batería de `hex_grid`).
