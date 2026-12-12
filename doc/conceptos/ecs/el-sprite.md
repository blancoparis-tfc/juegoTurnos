# El sprite: una imagen colgada de una entidad

> Concepto. Explica qué es un *sprite* en Bevy 0.20 (el componente `Sprite`: una receta para dibujar un rectángulo con una imagen bajo la cámara 2D), qué vive en la entidad y qué vive en los *assets*, y por qué este proyecto dibuja hoy el tablero con `Mesh2d` + `ColorMaterial` en lugar de `Sprite`. Comprobado contra la fuente de `bevy_sprite-0.20.1`, `bevy_image-0.20.1` y `src/render_system.rs`.

## Qué es

La fuente de Bevy lo define en una línea (`bevy_sprite-0.20.1/src/sprite.rs:13`):

> *Describes a sprite to be rendered to a 2D camera*

Fíjate en lo que **no** dice: no dice «es una imagen». Un `Sprite` es un **componente** — una receta barata que dice *qué trozo de qué imagen, dónde, con qué tamaño y con qué volteos* debe dibujar la cámara 2D. Los píxeles están en otra parte. Sus campos reales (`bevy_sprite-0.20.1/src/sprite.rs:17-27`):

| Campo | Qué aporta |
|---|---|
| `image: Handle<Image>` | **puntero** a la imagen en `Assets<Image>`; no son los píxeles |
| `texture_atlas: Option<TextureAtlas>` | si la imagen es una hoja de fotogramas, cuál recortar |
| `color: Color` | tinte multiplicativo (blanco = la imagen tal cual) |
| `flip_x` / `flip_y` | voltear el rectángulo sin tocar la malla |
| `custom_size: Option<Vec2>` | tamaño del rectángulo en unidades del mundo; `None` = el de la imagen |
| `rect: Option<Rect>` | recorte suelto «una vez» sin montar un atlas |
| `image_mode`, `alpha_mode` | escado (9-slice…) y tratamiento del alfa |

Y un detalle ECS que cambia cómo piensas el spawn: el derive declara componentes **obligatorios** — `#[require(Transform, Visibility, VisibilityClass, Anchor)]` (`sprite.rs:14`). Al añadir `Sprite`, Bevy añade también su `Transform`: la *posición* es parte de lo que significa «tener un sprite», y por eso mover un sprite **es** mutar su `Transform` — exactamente lo que hace `sincronizar_visuales_unidades`.

## Desde el ECS: qué vive en cada sitio

Un sprite bien montado reparte los datos en dos mundos, y esa separación es la esencia del modelo:

![anatomía: la ficha ligera en el World, los píxeles pesados en Assets](assets/el-sprite/anatomia-de-un-sprite.svg)

- **En la entidad** (el `World`): el `id` + `Transform` + `Sprite`. Todo lo que viaja por queries y se copia en spawns es barato: handles, un `Vec2`, dos booleans.
- **En los assets** (recursos `Assets<Image>`): los píxeles, una vez, subidos a la GPU. `Image` es la struct de datos de textura (`bevy_image-0.20.1/src/image.rs:634`). N cien fichas pueden apuntar al mismo `Handle<Image>`: la imagen vive una vez.

Es la misma lección que ya vive en el repo con las mallas: el test `las_sesenta_y_una_casillas_comparten_malla` (`src/render_system.rs:567`) exige que las 61 losetas del mapa procedural compartan un único `Handle<Mesh>` — geometría una vez en la GPU, 61 entidades ligeras apuntando a ella (`src/render_system.rs:88`). Con imágenes pasa igual: el `Handle` es el `Arc` contable, no el dato.

## Sprite vs Mesh2d: la puerta que usa este repo hoy

En `src/` **no hay ningún `Sprite` todavía**. El tablero se dibuja por la otra puerta 2D: `Mesh2d` + `MeshMaterial2d<ColorMaterial>` + `Transform` (`src/render_system.rs:106-111`): un `RegularPolygon::new(RADIO_HEXAGONO * 0.95, 6)` pintado con el color plano de su bioma. Un `Sprite` es, geométricamente, un caso particular: siempre un **quad** (rectángulo de 2 triángulos); un `Mesh2d` puede ser cualquier forma. Las dos puertas desembocan en lo mismo: geometría + imagen/color + `Transform`, dibujados por la cámara 2D.

![los dos carriles: Sprite+TextureAtlas (paso 040) y Mesh2d+ColorMaterial (hoy y paso 048)](assets/el-sprite/sprite-vs-mesh2d.svg)

| | `Sprite` | `Mesh2d` + `MeshMaterial2d<ColorMaterial>` |
|---|---|---|
| Forma | quad hecho, rect (o 9-slice con `image_mode`) | la malla que tú construyas (aquí: hex `RegularPolygon`) |
| Imagen | `Handle<Image>` directo, recorte con `rect`/atlas | la textura vive **dentro del `ColorMaterial`**; hay que alinear UVs (el paso 048 corrige con `uv_transform`) |
| Tamaño | el de la imagen salvo `custom_size` | el de la malla en unidades del mundo (`RADIO_HEXAGONO = 50.0`) |
| Para qué sirve | fichas, iconos, hojas de animación | losetas donde la forma importa (el hexágono exacto, sin esquinas de rectángulo visibles) |

De ahí la colisión de vocabulario que verás en los tests: `cambio_de_posicion_mueve_el_sprite` (`src/render_system.rs:668`) habla de «sprite» en el sentido coloquial de *ficha en pantalla*. Lo que el test muta es el `Transform` de una entidad con `Mesh2d`. Si algún día la ficha pasa a ser un `Sprite` de verdad, el test no se entera: en ambos casos «mover la ficha» = «escribir su `Transform`».

## Sprite sheets y `TextureAtlas`: el paso 040

Animar una ficha sin cargar 30 archivos: se pone una **hoja de sprites** (una sola `Image` con N fotogramas en rejilla) y se avanza el índice del recorte. Las piezas, verificadas en la fuente 0.20.1:

- `TextureAtlasLayout`: la rejilla — `TextureAtlasLayout::from_grid(UVec2::new(64, 64), 4, 1, None, None)` define 4 celdas de 64×64 en una fila (`bevy_image-0.20.1/src/texture_atlas.rs:104`, `from_grid` en :133). Vive en `Assets<TextureAtlasLayout>`, otro recurso compartido.
- `TextureAtlas`: el recorte concreto — `{ layout: Handle<TextureAtlasLayout>, index: usize }` (`texture_atlas.rs:214-218`); `texture_rect()` traduce el índice al `URect` de la hoja.
- `Sprite::from_atlas_image(image, atlas)` (`bevy_sprite-0.20.1/src/sprite.rs:64`) monta la receta con el recorte; el campo `texture_atlas` es opcional (`:22`).

**Corrección a la nota «Bevy 0.15+» del paso 040:** en 0.20.1 estos tipos ya no viven en `bevy_sprite`, sino en el crate **`bevy_image`** — el propio `sprite.rs:6` los importa de ahí (`use bevy_image::{Image, TextureAtlas, TextureAtlasLayout};`). El mecanismo del doc es exacto; cambia el sitio del crate al buscar la fuente.

El componente `AnimacionSprite` del paso 040 (rango de índices + `Timer`) es el patrón que ya conoces de [el-centinela-imposible.md](el-centinela-imposible.md): un dato tonto al que un sistema (`animar_sprites_unidades`) le da vida. Dentro de ese sistema, el index se muta con `Query<&mut TextureAtlas>` — **no** con `world_mut()`: dentro del schedule rigen los parámetros ([world-mut.md](world-mut.md)).

## Trampas conocidas

- **La imagen llega antes de existir.** `AssetServer::load("sprites/hoja.png")` (ruta relativa a `assets/`) es **asíncrono**: el `Handle` es válido al instante, los píxeles pueden tardar unos frames. Un sprite con handle colgado se dibuja… cuando cargue. En los tests con `MinimalPlugins` no hay ni `AssetServer` ni render: solo puedes asercionar componentes, nunca «se ve» (las baterías usan `With<Mesh2d>` / `With<MeshMaterial2d<..>>`, p. ej. `src/render_system.rs:485-489`).
- **Un sprite es un rectángulo, no una silueta.** Las esquinas «vacías» de un hexágono pintado en PNG solo son transparentes si el PNG *tiene alfa*. Sin fondo transparente verás un cuadrado con dibujo encima. Para la loseta hexagonal exacta por eso el repo usa `Mesh2d` (o, en 048, un PNG con alfa *recortado* sobre un quad).
- **Las unidades del mundo son píxeles.** Con la cámara 2D por defecto, un fotograma de 64×64 en una `Image` da un quad de 64×64 unidades del mundo a escala 1. Si tus fichas nacen «gigantes», suele ser escala de cámara, no tamaño del sprite.
- **`color` no es un fondo, es un tinte.** Se multiplica sobre la imagen: un `Color::srgb(0.35, 0.55, 0.30)` sobre una textura la oscurece/colorea; para «sin tinte» usa blanco.
- **El índice del atlas es estado de componente.** Mover un fotograma = escribir `atlas.index` vía `Query`. Ojo con la detección de cambios: `Changed<TextureAtlas>` avisa a quien escuche, igual que el `Changed<PosicionHex>` que ya sincroniza las fichas.

## Dónde encajará en este proyecto

| Momento | Qué usa | Estado |
|---|---|---|
| Hoy | `CasillaVisual` + `Mesh2d(hex)` + `ColorMaterial` del color de su bioma; unidades con `Transform` en Z = 10 sobre el suelo (Z = 0), `src/render_system.rs:110` | funcionando, con batería de tests |
| Paso 048 | textura Kenney **dentro de** `ColorMaterial { texture: Some(handle) }` sobre el mismo `Mesh2d`, con `uv_transform` para alinear el hex del PNG (120×140, `RADIO_PNG = 70.0`) | documentado, sin código |
| Paso 040 | `src/animation_system.rs`: `Sprite` + `TextureAtlas` + `AnimacionSprite` (hoja de 4×64 px, timer de 0.18 s) | documentado, sin código |

El orden no es casual: primero la geometría estable (hex malla), luego la textura sobre ella, y la animación `Sprite` solo cuando haya fichas que respirar. En los tres casos lo único que cambia de sitio al mover una unidad es el `Transform` — el resto de la receta es estático.

## Relacionado

- [fundamentos-ecs.md](fundamentos-ecs.md): la separación entidad/componente/recurso que hace que la imagen viva en `Assets`, no en la ficha.
- [comandos-diferidos.md](comandos-diferidos.md): así nacen las entidades visuales (`commands.spawn(..)` en `dibujar_tablero_inicial`); sus cambios solo son visibles tras `ApplyDeferred`.
- [world-mut.md](world-mut.md): el `Transform` de la ficha se siembra con `world_mut()` en los tests; dentro del schedule, con `Query` (incluido `atlas.index`).
- [el-centinela-imposible.md](el-centinela-imposible.md): el `Transform` centinela con que nace una ficha antes del primer `update()`.
- [Paso 040 — animación de sprites](../../Parte5-imagines/040-ANIMACIÓN-DE-SPRITES.md) y [paso 048 — pack Kenney](../../Parte5-imagines/048-INTEGRACION-DE-ASSETS-KENNEY-HEXAGON-PACK.md): los documentos que prometen `Sprite`/`TextureAtlas` y texturas sobre `Mesh2d` (la corrección del crate 0.15+→0.20.1 está arriba).
