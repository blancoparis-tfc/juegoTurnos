# 🎨 CREACIÓN E INTEGRACIÓN DE GRÁFICOS Y AUDIO EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento explica qué herramientas utilizar para diseñar o conseguir los recursos visuales (**sprites de unidades**, **losetas hexagonales**, **iconos**) y sonoros (**efectos `.ogg`**), así como las reglas de proporción y el código necesario para renderizarlos en **Bevy 0.15+** sustituyendo las formas geométricas básicas (`Mesh2d`).

---

## 🛠️ 1. Herramientas Recomendadas para Crear Gráficos 2D

* **Pixel Art (Estilo Táctico Clásico como *Advance Wars* o *Into the Breach*):**
  * **LibreSprite** o **Aseprite:** Ideales para dibujar personajes pequeños (`32x32` o `64x64` píxeles) con fondos transparentes y hojas de animación (*Sprite Sheets*).
  * **Piskel:** Editor gratuito que funciona directamente en el navegador, perfecto para prototipar rápido.
* **Ilustración Vectorial (Fichas Limpias y Tableros Modernos):**
  * **Inkscape** o **Figma:** Permiten diseñar hexágonos perfectos, escudos, espadas y flechas con bordes nítidos que luego exportas como `.png`.
* **Edición y Recorte con Inteligencia Artificial:**
  * Puedes generar retratos, iconos de habilidades o texturas de terreno (hierba, bosque, agua, montaña) y recortarlas con **GIMP** o **Krita** (ambos gratuitos) para darles fondo transparente.
* **Recursos Libres Listos para Usar (Sin dibujar desde cero):**
  * **Kenney.nl (Packs *Hexagon Pack* y *Micro Roguelike*):** Miles de losetas hexagonales y tropas en `.png` con licencia `CC0` (dominio público, gratis incluso para uso comercial).
  * **Itch.io (Sección *Game Assets*):** Gran variedad de paquetes tácticos en pixel art gratuitos.

---

## 📐 2. Reglas de Exportación para Tableros Hexagonales en Bevy

* **Formato y Transparencia:** Guarda siempre los sprites en **`.png` de 32 bits (RGBA)** para que el fondo alrededor de las tropas y del hexágono sea completamente transparente.
* **Proporción Exacta del Hexágono (*Pointy-Top*):**
  * En **Hex-Tactics** usamos hexágonos con punta arriba (*Pointy-Top*). Si tu `RADIO_HEXAGONO` es `40.0` píxeles, el ancho real del hexágono es `sqrt(3) * 40 ≈ 69.28 px` y su alto es `2 * 40 = 80.0 px`.
  * Crea tus losetas de terreno con esa misma relación de aspecto (por ejemplo, **`138 x 160 px`** para alta nitidez) para que encajen sin huecos ni solapamientos.
* **Filtro *Nearest* para Pixel Art:** Si usas Pixel Art, configura `ImagePlugin::default_nearest()` en `src/main.rs` para evitar que Bevy difumine los píxeles al acercar la cámara:
  ```rust
  App::new()
      .add_plugins(DefaultPlugins.set(ImagePlugin::default_nearest()))
  ```

---

## 📁 3. Organización de Carpetas (`assets/sprites/`)

Guarda tus imágenes `.png` dentro de `assets/sprites/` en la raíz de tu proyecto:

```text
hex_tactics/
├── Cargo.toml
├── assets/
│   ├── sprites/
│   │   ├── hex_llanura.png
│   │   ├── hex_bosque.png
│   │   ├── hex_montana.png
│   │   ├── hex_agua.png
│   │   ├── comandante.png
│   │   ├── arquero.png
│   │   └── orco.png
│   └── audio/
│       └── ...
└── src/
    └── render_system.rs
```

---

## 💻 4. Código para Cargar y Mostrar Sprites en Bevy (`src/render_system.rs`)

Precarga las texturas en un recurso `BancoSprites` durante `Startup` y utiliza el componente **`Sprite`** en lugar de `Mesh2d`:

```rust
use bevy::prelude::*;

// ==========================================
// 1. RECURSO DE TEXTURAS PRECARGADAS
// ==========================================

#[derive(Resource)]
pub struct BancoSprites {
    pub hex_llanura: Handle<Image>,
    pub hex_bosque: Handle<Image>,
    pub unidad_comandante: Handle<Image>,
    pub unidad_arquero: Handle<Image>,
    pub unidad_orco: Handle<Image>,
}

/// Sistema Startup: Carga las imágenes .png en memoria al iniciar el juego
pub fn cargar_sprites(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(BancoSprites {
        hex_llanura: asset_server.load("sprites/hex_llanura.png"),
        hex_bosque: asset_server.load("sprites/hex_bosque.png"),
        unidad_comandante: asset_server.load("sprites/comandante.png"),
        unidad_arquero: asset_server.load("sprites/arquero.png"),
        unidad_orco: asset_server.load("sprites/orco.png"),
    });
}

// ==========================================
// 2. EJEMPLO DE SPAWN CON SPRITE 2D
// ==========================================

/// Ejemplo al crear una unidad sobre una coordenada hexagonal:
pub fn generar_ficha_con_sprite(
    commands: &mut Commands,
    banco_sprites: &BancoSprites,
    pixel: Vec2,
) {
    commands.spawn((
        Sprite {
            image: banco_sprites.unidad_comandante.clone(),
            // Escala la imagen automáticamente para que encaje dentro del hexágono
            custom_size: Some(Vec2::new(56.0, 56.0)),
            ..default()
        },
        // Capa Z = 10.0 para que la unidad flote por encima del terreno (Z = 0.0)
        Transform::from_xyz(pixel.x, pixel.y, 10.0),
    ));
}
```

---

## 🔊 5. Herramientas Rápidas para Crear Sonidos y Música (`.ogg`)

* **Efectos de Sonido Retro / Tácticos:** **ChipTone** o **jsfxr** (gratuitos en navegador) generan golpes de espada, pasos y disparos en segundos y exportan directamente a `.wav` o `.ogg`.
* **Audio Realista y Música Ambiental:** **Audacity** (gratuito) permite editar efectos libres de **Freesound.org** o **OpenGameArt.org** y exportarlos como **Ogg Vorbis (`.ogg`)**, el formato más ligero y rápido de cargar en Bevy.
