# Cámara 2D y espacios de coordenadas: del cursor del ratón al mundo de Bevy

El [picking hexagonal](../hex_grid/redondeo-cubico-y-picking.md) empieza mucho antes del redondeo cúbico: el ratón entrega píxeles contados desde la **esquina superior izquierda** de la ventana, y el mundo de Bevy vive en **unidades con origen en el centro y `y` hacia arriba**. Entre los dos hay un cambio de origen, de sentido del eje y (según el monitor) de densidad de píxeles. Este página documenta esa cadena —el paso [006](../../Parte1-Esqueleto/006-Formula-inversa-y-mouse-picking.md) la usa y el [024](<../../Parte2-motor-ia/024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md>) la mueve— con las firmas verificadas contra la fuente de Bevy 0.20.1.

![las cuatro escalas del puntero: ventana física, ventana lógica, viewport y mundo](assets/camara-y-espacios-de-coordenadas/ventana-viewport-mundo.svg)

## 1. Cuatro formas de medir el mismo punto

| Espacio | Origen | Eje Y | Unidad | Qué lo entrega |
|---|---|---|---|---|
| Ventana física | arriba-izquierda | hacia abajo | píxel de dispositivo | `Window::physical_cursor_position()` (`bevy_window-0.20.1/src/window.rs:631`) |
| Ventana lógica | arriba-izquierda | hacia abajo | píxel lógico (físico ÷ `scale_factor`) | `Window::cursor_position()` (`bevy_window-0.20.1/src/window.rs:620`) |
| Viewport | min del `Viewport` | abajo/izquierda normalizados | píxel lógico | lo consumen `Camera::viewport_to_ndc` (`bevy_camera-0.20.1/src/camera.rs:800`) y `viewport_to_world_2d` |
| Mundo | centro de cámara | **hacia arriba** | unidad de mundo | lo que produce `a_pixel` y pueblan los `Transform` |

El ratio físico/lógico solo es 1:1 en monitores al 100 %; en pantallas HiDPI vale 1.25, 1.5… Por eso Bevy recomienda **trabajar en lógicos** con el ratón: `cursor_position()` devuelve «the cursor position in this window in logical pixels» y devuelve `None` si el cursor está fuera de la ventana — un caso que el sistema de 006 ya gestiona con el `if let Some(...)`.

## 2. La cadena oficial en 0.20.1

La firma exacta, verificada en la fuente (ojo: en 0.20 la cámara vive en el crate `bevy_camera`, no en `bevy_render`):

```rust
// bevy_camera-0.20.1/src/camera.rs:710
pub fn viewport_to_world_2d(
    &self,
    camera_transform: &GlobalTransform,
    viewport_position: Vec2,
) -> Result<Vec2, ViewportConversionError>
```

Y el ejemplo de su propio rustdoc (`camera.rs:693-695`) es literalmente el patrón del paso 006:

```rust
if let Some(cursor_position) = window.cursor_position()
    && let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_position)
{ /* ... */ }
```

Por dentro, `viewport_to_ndc` (`camera.rs:800`) resta el `min` del viewport, divide por su tamaño y **voltea `y`** («Flip the Y co-ordinate from the top to the bottom to enter NDC») — ese es el giro de sentido del eje; el resto lo hace la proyección. Para la ventana completa sin `Viewport` componente (nuestro caso), `min = (0,0)` y el resultado del tramo entero es el despeje manual:

```text
mundo = (x_lógico − ancho/2,  alto/2 − y_lógico)     con cámara en el origen y scale = 1
```

El rustdoc añade una restricción de orden que los pasos 006/007 deberían respetar: el sistema de picking va **después de la propagación de transforms** (`.after(TransformSystems::Propagate)`, `camera.rs:703`), porque lee el `GlobalTransform` de la cámara.

## 3. La cámara que no está: Bevy no la regala

Comprobado en la fuente: nada en `bevy_core_pipeline`/`bevy_internal` spawnea una cámara al arrancar — todos los ejemplos lo hacen a mano (`commands.spawn(Camera2d);`, p. ej. `bevy-0.20.1/examples/2d/2d_shapes.rs:73`). Y `src/main.rs` actual (líneas 10–20) solo añade `DefaultPlugins` + `WindowPlugin`. Consecuencias directas:

- Los `RegularPolygon` que spawnea `dibujar_tablero_inicial` (`src/render_system.rs`) existen en el `World` pero **no se ven**: sin cámara no hay vista que renderizar.
- El `q_camara.single()` de `detectar_clic_tablero` (doc 006) fallaría su `let Ok(..) else { return }` silenciosamente: *ningún* clic registrado.
- Los tests de `render_system` pasan igualmente porque montan `MinimalPlugins` y nunca renderizan: comprueban el `Transform` en el `World`, no la pantalla. Y desde la batería de bloque 3, el picking **también** es testeable headless: el andamiaje spawnea una ventana falsa (`Window::set_cursor_position`) y una cámara con `Projection` y `target_info` escritos a mano, y se asserta contra el recurso `CasillaBajoCursor` en vez de contra el log (🖱️), que se conserva como verificación manual en ventana.

El arreglo para el paso 005/006 es un `setup` que spawnee `Camera2d`. En 0.20.1 es un componente casi completo por sí solo: vive en `bevy_camera-0.20.1/src/components.rs:8-16` y arrastra por `#[require]` el `Camera` y la proyección ortográfica; `Core2dPlugin` solo le añade el grafo de render, el tonemapping y el dither (`bevy_core_pipeline-0.20.1/src/core_2d/mod.rs:52-57`). Ojo también con los eventos: en 0.20.1 el evento se llama `CursorMoved` con campo `position: Vec2` en lógicos (`bevy_window-0.20.1/src/event.rs:192-202`) y las ventanas se leen con `MessageReader<WindowEvent>` — los viejos `CursorInput`/`logical_position` ya no existen; para picking basta el poll de `cursor_position()` como hace 006.

## 4. Qué significa «1:1» para el tablero

La proyección por defecto de `Camera2d` es ortográfica con `viewport_origin = (0.5, 0.5)` (cámara centrada, `projection.rs:603-605`), `ScalingMode::WindowSize` (`:608`) y `scale = 1.0`, que según la propia doc «corresponde to a 1:1 mapping of world units to rendered pixels» (`projection.rs:623-625`). Con `RADIO_HEXAGONO = 50.0` (`src/render_system.rs:16`) cada hexágono mide `√3·50 ≈ 86.6` px lógicos de ancho — la ventana de 1280×720 del paso 001 cabe holgadamente el tablero 3×3. El zoom del doc 024 es exactamente cambiar ese `scale`; la cadena de picking no cambia porque `viewport_to_world_2d` ya consulta proyección y `GlobalTransform`.

![del clic (640, 210) al hex (1, -2, 1) en una ventana 1280x720](assets/camara-y-espacios-de-coordenadas/clic-a-hex-pasoa-paso.svg)

## 5. Trampas conocidas

- **Unidades físicas vs lógicas**: si un día se lee `physical_position` del `CursorInput` en lugar de `cursor_position()`, el picking se desplaza en pantallas con escala ≠ 1 y el bug parece aleatorio. Usa siempre la variante lógica (o divide por `scale_factor()`).
- **Camera con `Transform` no identidad**: `Camera2d::to_world` delega en los antepasados; si el doc 024 mueve la cámara con `Transform`, el picking sigue funcionando *solo* si el `GlobalTransform` ya está actualizado — de ahí la orden `PostUpdate`/`after(Propagate)`.
- **Cámara fuera del plano Z**: en 2D el `z` de los `Transform` solo ordena capas (Z=0/5/10); la proyección ortográfica lo ignora para la posición en pantalla. No «acerca» nada.
- **El tablero no queda centrado**: `a_pixel` usa (0,0) como origen «arriba-izquierda», pero la cámara proyecta (0,0) en el **centro** de la pantalla. El tablero 3×3 del paso 005 (x ≈ 0–260, y ≈ ±67 con radio 50) se verá desplazado a la derecha del monitor 1280×720. Se arregla con un offset en los `Transform`, moviendo la cámara al centro del tablero (eso es justo lo que hará el doc 024 con el paneo), o centrando con un padre — mientras no se registre ninguna de esas, la matemática sigue siendo correcta: solo cambia dónde cae en pantalla.

![clic (683, 435) sobre la casilla (0,1,-1): el pixel bruto daría otra casilla; la pasarela de cámara lo corrige](assets/camara-y-espacios-de-coordenadas/camara-off-screen-un-dia.svg)

## Referencias

- Pasos: [006](../../Parte1-Esqueleto/006-Formula-inversa-y-mouse-picking.md) (sistema `detectar_clic_tablero`, usa esta cadena), [005](../../Parte1-Esqueleto/005-Renderizado-hexagonal.md) (sin cámara no se ve su output), [024](<../../Parte2-motor-ia/024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md>) (zoom y desplazamiento de la cámara).
- La otra mitad del picking: [redondeo-cubico-y-picking.md](../hex_grid/redondeo-cubico-y-picking.md).
- Componentes dibujados y capas Z: [el-sprite.md](el-sprite.md), [el-centinela-imposible.md](el-centinela-imposible.md).
- Fuentes verificadas (2026-12-04, crates en `~/.cargo/registry`): `bevy_camera-0.20.1/src/camera.rs:710,693-703,800`, `projection.rs:580-625`, `bevy_window-0.20.1/src/window.rs:614-623`, `bevy-0.20.1/examples/2d/2d_viewport_to_world.rs:29`.
