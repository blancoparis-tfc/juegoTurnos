# 🧩 INTEGRACIÓN DE ASSETS KENNEY (HEXAGON PACK) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento aterriza el **terreno** del tablero usando el pack gratuito **Hexagon Pack** de Kenney (licencia **CC0**) en lugar de generar losetas con IA. Explica **por qué encaja geométricamente** con nuestra malla pointy-top, cómo se aplica la textura al `ColorMaterial` de Bevy 0.20.1 (campo `texture` + `uv_transform` con `Affine2`), cómo corregir los UV del `RegularPolygon` y qué fichas usar para decoraciones (árboles, rocas, edificios). Las **fichas de unidad siguen siendo arte propio** de 039–041: Kenney no tiene unidades pointy-top a la altura del estilo.

---

## 🧠 Por qué Kenney Hexagon Pack encaja en Hex-Tactics

1. **Orientación correcta, medido no supuesto.** Los tiles del pack miden **120 × 140 px**, es decir `w/h = 0.857 ≈ √3/2 = 0.866`: hexágonos **pointy-top (punta arriba)** casi perfectamente regulares, inscritos en una **circunferencia de radio 70 px** (alto = 2·70). Es exactamente la orientación de `HexCoord::a_pixel` (`x = R·√3·(q + r/2)`, `y = −1.5·R·r`, paso 005).
2. **Mismo estilo que la dirección de arte (GDD 10 / 041):** vector plano con **contornos oscuros nítidos** y luz cenital suave — literalmente lo que piden los prompts de 041 (`crisp vector art, clean dark outlines, soft daylight`).
3. **Licencia CC0** (`hexagon-pack/License.txt`): uso comercial, modificación y cierre de fuente libres, sin atribución obligatoria (se agradece «Assets: Kenney.nl»).
4. **Escalas del pack:** un tile hace 120×140 px → con `RADIO_HEXAGONO = 40` (GDD 10) equivale a **escalar ×0.571**; con el `RADIO_HEXAGONO = 50.0` del paso 005, **×0.714**. La textura no se escala a mano: se pinta sobre la malla del hexágono, así que el tamaño de pantalla lo manda `RADIO_HEXAGONO`.
5. **⚠️ No uses los packs antiguos `hexagontiles` / `hexagontiles-buildings` (2014):** sus hexágonos miden 40×66 px (`w/h = 0.606`), hexágonos **alargados no regulares** que se verían deformados sobre nuestra malla. Solo el **Hexagon Pack** (2015, 310 archivos) es regular.

### Qué trae el pack y qué usamos (verificado archivo por archivo)

| Necesidad del juego | Asset Kenney verificado | Nota |
|---|---|---|
| `TipoTerreno::Llanura` | `PNG/Tiles/Terrain/Grass/grass_01…18.png` (120×140) | variante `grass_05` de base |
| `TipoTerreno::Bosque` | base `grass_XX` + decoración `PNG/Objects/treePine_large.png` (26×40) / `treeRound_small.png` | el pack **no** trae losetas de bosque completas |
| `TipoTerreno::Montana` | base `PNG/Tiles/Terrain/Stone/stone_01…18.png` + decoración `rockGrey_large.png`, `rockBrown_large.png` | rocas como decoración encima |
| `TipoTerreno::Agua` | **no existe** en el pack | ver «El hueco del agua» |
| Edificios del mapa procedural (022) | `PNG/Tiles/Medieval/medieval_cabin/farm/mill/church.png` (120×140), `Objects/castle_small.png`, `wall.png`, `tower.png`, `farm.png` | ideales como objetivos de victoria |
| Otros biomas (mapas futuros) | `Terrain/Dirt`, `Terrain/Sand`, `Terrain/Mars` | mismo formato 120×140 |

**El hueco del agua:** el Hexagon Pack no tiene ninguna loseta de agua (sus biomas son `dirt`, `grass`, `mars`, `sand`, `stone`). Opciones, en orden de preferencia:

- **Opción A (recomendada):** generar `hex_agua.png` propio (138×160 px) con el prompt de 041 y recortarlo; encaja con las losetas Kenney porque ambas son vector con contorno.
- **Opción B:** dejar `Agua` con `ColorMaterial` plano (sin `texture`) + `color: Color::srgb(0.13, 0.45, 0.55)` y un borde más oscuro. Funciona desde el primer día y se puede sustituir después sin tocar el código.

**Fichas de unidad:** se descarta Kenney. `Tiny Dungeon` (16×16, CC0) tiene unidades con animación de 4 direcciones, pero es **pixel art** y choca con el terreno vector; `Tiny Battle` es guerra moderna. Se mantienen `comandante/arquero/orco/arquero_esqueleto` de 041.

---

## ⬇️ Paso 1: Descargar y organizar los assets

Descarga oficial: <https://kenney.nl/assets/hexagon-pack> (el sitio muestra un popup de donación → «Continue without donating»). Alternativa sin fricción: el mirror comunitario del sitio, [`github.com/ETdoFresh/kenney.nl`](https://github.com/ETdoFresh/kenney.nl), carpeta `hexagon-pack/` (mismos PNG, incluye `License.txt`).

```powershell
# desde la raíz del repo (C:\juegos\repositorios\juegoTurnos)
New-Item -ItemType Directory -Force -Path assets\sprites\terreno, assets\sprites\decoracion | Out-Null
# Copia a mano desde la descarga (o desde el mirror):
#   PNG/Tiles/Terrain/Grass/grass_05.png    -> assets/sprites/terreno/hex_llanura.png
#   PNG/Tiles/Terrain/Stone/stone_05.png    -> assets/sprites/terreno/hex_montana.png
#   PNG/Objects/treePine_large.png          -> assets/sprites/decoracion/arbol_pino.png
#   PNG/Objects/rockGrey_large.png          -> assets/sprites/decoracion/roca_gris.png
# Licencia CC0 del pack, para trazabilidad en el repo (ajusta la ruta de tu descarga):
Copy-Item "$([Environment]::GetFolderPath('Downloads'))\kenney_hexagon-pack\License.txt" assets\LICENSE-kenney.txt
```

Renombramos a nombres en español y con prefijo de carpeta, igual que el roster de 039 (`hex_llanura.png`, `hex_bosque.png`…), para que **el juego no dependa de los nombres originales** del pack y podamos sustituir una loseta por arte propio sin tocar código.

---

## 🕹️ Paso 2: Textura + UV correctos en el `ColorMaterial` (Bevy 0.20.1)

En Bevy 0.20.1 `ColorMaterial` tiene este aspecto (verificado contra el índice de API de 0.20.1):

```rust
pub struct ColorMaterial {
    pub color: Color,
    pub alpha_mode: AlphaMode2d,
    pub uv_transform: Affine2,
    pub texture: Option<Handle<Image>>,
}
```

El punto delicado son los **UV**. `RegularPolygon` se construye como un abanico de triángulos centrado en el origen, y sus UV mapean el **círculo circunscrito** al cuadrado `[0,1]²`. Es decir: el cuadrado de la textura se estira hasta el círculo que envuelve el hexágono, no hasta el hexágono. Por eso hay que corregir el mapeo con `uv_transform` para que el hexágono pintado en el PNG (su bounding box de 120×140) caiga encima del hexágono de la malla.

```rust
use bevy::prelude::*;

/// Circunradio en píxeles del PNG del tile: el hexágono de Kenney mide
/// 120 x 140 px, y su alto es el diámetro -> circunradio = 70 px.
const RADIO_PNG: f32 = 70.0;

/// UV para pintar un hexágono pointy-top de un PNG cuyo bounding box coincide
/// con el bounding box del hexágono (losetas Kenney de 120x140).
///
/// Con `uv_transform` identidad, el cuadrado [0,1] de la textura se ajusta al
/// bounding box de la malla, y en `RegularPolygon` eso es el cuadrado del
/// **círculo circunscrito** (lado 2·R), que envuelve el hexágono y desborda
/// por las cuatro esquinas. Por eso escalamos los UV por la relación entre el
/// bounding box del hexágono (√3·R x 2·R) y el de la malla (2·R x 2·R).
fn uv_hexagono(pointy_top: bool) -> Affine2 {
    let r_malla = RADIO_PNG; // misma escala de dibujo del PNG
    let caja_malla = 2.0 * r_malla;
    let escala = if pointy_top {
        Vec2::new(
            (3.0f32.sqrt() * r_malla) / caja_malla, // u: ancho del hexágono
            (2.0 * r_malla) / caja_malla,           // v: alto del hexágono
        )
    } else {
        Vec2::new(
            (2.0 * r_malla) / caja_malla,
            (3.0f32.sqrt() * r_malla) / caja_malla,
        )
    };
    // Sin factor 0.94 aquí: con loseta texturizada el hexágono de malla debe
    // medir RADIO_HEXAGONO exacto (el separador lo pinta el contorno del PNG).
    Affine2::from_scale(escala)
}
```

> Patrón de referencia oficial en 0.20.1: el ejemplo `2d/mesh2d_repeated_texture.rs` usa exactamente `ColorMaterial { texture: Some(handle), ..default() }` sobre un `Mesh2d` con `ColorMaterial`, y muestra `Affine2` en `uv_transform`.

Y en el sistema de dibujo de 005, cambiar el material de color plano por material con textura:

```rust
/// Recurso Startup: una textura por tipo de terreno (se carga una sola vez).
#[derive(Resource, Default)]
pub struct TexturasTerreno {
    pub por_terreno: Vec<(TipoTerreno, Handle<Image>)>,
}

pub fn cargar_texturas_terreno(mut comandos: Commands, asset_server: Res<AssetServer>) {
    let losetas = [
        (TipoTerreno::Llanura, "sprites/terreno/hex_llanura.png"),
        (TipoTerreno::Montana, "sprites/terreno/hex_montana.png"),
        // Agua: aún sin loseta Kenney -> ver «El hueco del agua»
    ];
    let mapa = TexturasTerreno {
        por_terreno: losetas
            .iter()
            .map(|(t, ruta)| (*t, asset_server.load(*ruta)))
            .collect(),
    };
    comandos.insert(mapa);
    tracing::info!("🧩 Terreno Kenney cargado: {} losetas", mapa.por_terreno.len());
}
```

> Rutas: `asset_server.load("sprites/terreno/hex_llanura.png")` cuelga de `assets/` (el `file_path` por defecto de `AssetPlugin`), igual que los sprites de 039 y el audio de 033. `HashMap` ya viene en `bevy::prelude` (re-exportado desde `bevy::platform::collections`).

Dentro del bucle de `dibujar_tablero_inicial` de 005:

```rust
// 2. Registramos un material POR TERRENO, ya con su textura y UV corregidos
let uv_loseta = uv_hexagono(true); // pointy-top
let mut material_por_terreno: HashMap<TipoTerreno, Handle<ColorMaterial>> = HashMap::new();
for (terreno, textura) in &texturas_terreno.por_terreno {
    material_por_terreno.insert(
        *terreno,
        materiales.add(ColorMaterial {
            color: Color::WHITE,          // WHITE = no tinta la textura
            alpha_mode: AlphaMode2d::Blend,
            uv_transform: uv_loseta,
            texture: Some(textura.clone()),
        }),
    );
}
// … y al instanciar la casilla:
let material = material_por_terreno
    .get(&terreno_de_la_casilla)
    .cloned()
    // plan B para Agua: el mismo material pero sin textura
    .unwrap_or_else(|| {
        materiales.add(ColorMaterial {
            color: Color::srgb(0.13, 0.45, 0.55),
            ..default()
        })
    });
```

**Consecuencia sobre el `* 0.94` de 005:** con losetas de color plano el 6 % de hueco era el separador visual; con loseta texturizada **el separador ya viene pintado** en el PNG (contorno oscuro), así que se usa `RegularPolygon::new(RADIO_HEXAGONO, 6)` sin factor. Si al verlo en pantalla quieres más aire, se sube el Z del suelo o se añade una loseta de unión, no se encoje la malla (los UV están calculados para 1.0).

---

## 🌲 Paso 3: Decoraciones (bosque, rocas, edificios) en su propia capa Z

El pack resuelve bosque y montaña como **decoración encima de la loseta base**, no como loseta completa. Se instancian como entidades propias, respetando las capas Z del GDD 10 (terreno 0.0 → niebla 2.0 → indicadores 5.0 → unidades 10.0): la decoración va **entre terreno e indicadores**, `Z = 1.0`.

```rust
/// Decoración de casilla: árbol, roca o edificio. No interfiere con clics.
#[derive(Component)]
pub struct DecoracionCasilla;

/// Factor que lleva un tile de Kenney (140 px de alto) a nuestra escala de
/// RADIO_HEXAGONO = 40 px: 40 / 140 ≈ 0.286. Con RADIO_HEXAGONO = 50 -> 0.357.
pub fn escala_tile(radio_hexagono: f32) -> f32 {
    radio_hexagono / (2.0 * RADIO_PNG)
}

pub fn dibujar_decoraciones(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    casillas: Query<(&CasillaTerreno, &PosicionHex)>,
) {
    let escala = escala_tile(RADIO_HEXAGONO);
    for (casilla, pos) in &casillas {
        let Some(ruta) = asset_decoracion(casilla.terreno) else {
            continue; // Llanura va sin decoración
        };
        let pos_pixel = pos.0.a_pixel(RADIO_HEXAGONO);
        commands.spawn((
            DecoracionCasilla,
            Sprite::from_image(asset_server.load(ruta)),
            // Ligera elevación para que el árbol "pise" el centro visual de la loseta
            Transform::from_xyz(pos_pixel.x, pos_pixel.y - 6.0, 1.0).with_scale(Vec3::splat(escala)),
        ));
    }
}

/// Qué decoración pone cada terreno (bosque = pino, montaña = roca gris).
fn asset_decoracion(terreno: TipoTerreno) -> Option<&'static str> {
    match terreno {
        TipoTerreno::Bosque => Some("sprites/decoracion/arbol_pino.png"),
        TipoTerreno::Montana => Some("sprites/decoracion/roca_gris.png"),
        _ => None,
    }
}
```

> `CasillaTerreno` es el par `CasillaVisual` + `TipoTerreno` que ya manejan 007/014; si en tu código el terreno vive en el propio `CasillaVisual`, ajusta el `Query` a `(&CasillaVisual, &PosicionHex)`.

> ⚠️ Las decoraciones del pack son **pequeñas** (por ejemplo `treePine_large.png` = 26×40 px): pensadas para tiles de 140 px de alto. Escaladas a `RADIO_HEXAGONO = 40` quedan de ~15×23 px y se ven borrosas con filtro lineal. Regla práctica: **duplica la escala de decoración (×2) y céntrala unos px hacia arriba**, y valida el tamaño visualmente; si el resultado no convence, sustituye la decoración por arte propio de 041 manteniendo la loseta Kenney.

---

## 🔍 Paso 4: Filtro de imagen lineal, no Nearest

El GDD 10 fija `ImagePlugin::default_nearest()` porque 039-041 eran pixel art. El arte de Kenney es **vector/plano**: con Nearest se sierra al escalarlo (×0.571). Con Kenney en el tablero se cambia el plugin:

```rust
DefaultPlugins.set(ImagePlugin::default_linear()).set(AssetPlugin {
    // sin cambios respecto a 039: watch_for_changes para iterar assets
    ..default()
}),
```

`ImagePlugin::default_linear()` existe en 0.20.1. Si conviven unidades pixel art (040) con terreno vector, se deja `default_linear()` global y se fuerza Nearest **solo en las texturas de unidad** al cargarlas, con el patrón verificado del ejemplo `2d/mesh2d_repeated_texture.rs`:

```rust
use bevy::image::{ImageFilterMode, ImageLoaderSettings, ImageSampler, ImageSamplerDescriptor};

let ficha = asset_server
    .load_builder()
    .with_settings(|settings: &mut _| {
        *settings = ImageLoaderSettings {
            sampler: ImageSampler::Descriptor(ImageSamplerDescriptor {
                mag_filter: ImageFilterMode::Nearest, // pixel art sin suavizado
                min_filter: ImageFilterMode::Nearest,
                ..default()
            }),
            ..default()
        };
    })
    .load("sprites/comandante.png");
```

API verificada en 0.20.1: `AssetServer::load_builder()`, `ImageLoaderSettings { format, texture_format, is_srgb, sampler, asset_usage, array_layout, expand_grayscale }`, `ImageSamplerDescriptor { mag_filter, min_filter, mipmap_filter, address_mode_u/v/w, … }` e `ImageFilterMode { Nearest, Linear }`.

**Truco opcional del mismo ejemplo:** con `address_mode_u/v = ImageAddressMode::Repeat` la textura se repite en lugar de recortarse, útil si más adelante se quieren losetas de transición entre biomas (pradera → bosque) sin spawnar más geometría.

---

## ✅ Verificación de este paso

1. `cargo run --features bevy/dynamic_linking` con el tablero de 005/022: cada casilla debe mostrar **su bioma** y las puntas de los hexágonos deben encajar con la retícula (sin hexágonos "recortados" ni banda de otro bioma en el borde).
2. Prueba de alineado rápida: pon un tablero 3×3 con una sola loseta `Montaña` en el centro y acerca el zoom con la rueda (024). El contorno oscuro de la loseta debe quedar equidistante en las seis puntas. Si la loseta parece desplazada hacia arriba, ajusta el `uv_transform` con `Affine2::from_scale_angle_translation(escala, 0.0, Vec2::new(0.0, DESPLAZAMIENTO_UV))` en pasos de `0.02` hasta centrar (los tiles del pack llevan la punta superior pegada al borde del PNG: `y=0` es la punta y `y=140` la base plana, así que su centro geométrico está ~5 px por encima del centro del bounding box, ≈ `−0.03` en UV).
3. Las decoraciones no deben tapar las fichas: muévete con `WASD` y comprueba que un árbol (`Z = 1.0`) queda por detrás de la unidad (`Z = 10.0`) y por delante de la loseta (`Z = 0.0`).
4. `tracing::info!` en `cargar_texturas_terreno`: `🧩 Terreno Kenney cargado: {n} losetas` (permite verificar el paso por consola, como el resto de pasos).
5. Legal: `assets/LICENSE-kenney.txt` en el repo y, en el crédito del juego, «Terreno: Kenney.nl (Hexagon Pack, CC0)».

---

## 🔗 Relacionado

- Geometría y `a_pixel`: `005-Renderizado-hexagonal.md`, `doc/conceptos/hex_grid/`.
- Paleta y tamaños canónicos: `doc/gdd/10-arte-y-audio.md` (los 138×160 px y el filtro de imagen viven ahí).
- Prompts para las losetas que Kenney no cubre (agua, bosque completo): `041-GUÍA-DE-PROMPTS-DE-DISEÑO-VISUAL.md`.
- Carga de assets y filtro de imagen: `039-CREACIÓN-E-INTEGRACIÓN-DE-GRÁFICOS.md`.
- Plan de ejecución: `doc/todo/opencode/020-2026-11-30-kenney-hexagon-pack.md`.
- Referencia de API Bevy 0.20.1 usada aquí: ejemplo oficial `2d/mesh2d_repeated_texture.rs` (`ColorMaterial { texture, ..default() }`, `uv_transform: Affine2`, `ImageLoaderSettings` + `ImageSamplerDescriptor`).
