# 🎞️ ANIMACIÓN DE SPRITES (SPRITE SHEETS) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de **Animaciones 2D mediante Hojas de Sprites (*Sprite Sheets*)** en **Hex-Tactics**. Utiliza el recurso **`TextureAtlasLayout`** y el componente **`TextureAtlas`** nativos de **Bevy 0.15+** para recortar una imagen con múltiples fotogramas en memoria e ir avanzando su índice (`atlas.index`) mediante un temporizador, dando vida a tus unidades con ciclos de reposo (*idle*) o ataque sin cargar múltiples archivos sueltos.

---

## 🧠 ¿Cómo funciona un *Sprite Sheet* en Bevy 0.15+?

* **Una sola textura en GPU (`Image`):** En lugar de cargar 4 archivos separados (`comandante_1.png`, `comandante_2.png`, etc.), colocamos todos los fotogramas en una única tira horizontal o cuadrícula (por ejemplo, una imagen de `256 x 64 px` con **4 cuadros de `64 x 64 px`**). Esto mejora el rendimiento y evita parpadeos al cambiar de imagen.
* **Rejilla de Recorte (`TextureAtlasLayout`):** Definimos el tamaño de cada celda (`UVec2::new(64, 64)`), el número de columnas (`4`) y filas (`1`), y registramos este diseño en `Assets<TextureAtlasLayout>`.
* **Componente de Control (`AnimacionSprite`):** Cada unidad animada lleva un componente que almacena el primer fotograma (`indice_inicio`), el último (`indice_fin`) y un `Timer` repetitivo (por ejemplo, cada **`0.18 segundos`**). En cada pulso del reloj, avanzamos `atlas.index` y volvemos al principio al llegar al final.

---

## 📁 1. Estructura de la Hoja de Sprites (`assets/sprites/`)

Crea o exporta desde **Aseprite**, **LibreSprite** o **Piskel** una tira horizontal `.png` con fondo transparente donde cada fotograma mida exactamente **`64 x 64` píxeles**:

```text
[ Frame 0: Reposo 1 ] [ Frame 1: Reposo 2 ] [ Frame 2: Guardia ] [ Frame 3: Respira ]

|<----- 64 px ----->|<----- 64 px ----->|<----- 64 px ----->|<----- 64 px ----->|
|<-------------------------- Ancho total: 256 px (Alto: 64 px) ----------------->|
```

Guarda el archivo en `assets/sprites/comandante_sheet.png`.

---

## 🛠️ 2. El Módulo de Animación (`src/animation_system.rs`)

Crea un nuevo archivo `src/animation_system.rs` con el componente `AnimacionSprite`, un ejemplo de creación de entidad animada y el sistema continuo `animar_sprites_unidades`.

```rust
use bevy::prelude::*;

// ==========================================
// 1. COMPONENTE DE CONTROL DE FOTOGRAMAS
// ==========================================

/// Define el rango de fotogramas y la velocidad de reproducción de un Sprite Sheet
#[derive(Component)]
pub struct AnimacionSprite {
    pub indice_inicio: usize,
    pub indice_fin: usize,
    pub temporizador: Timer,
}

// ==========================================
// 2. CREACIÓN DE UNIDAD CON TEXTURE ATLAS
// ==========================================

/// Función auxiliar para instanciar una ficha animada a partir de un Sprite Sheet de 4 cuadros (64x64)
pub fn generar_unidad_animada(
    commands: &mut Commands,
    asset_server: &Res<AssetServer>,
    texture_atlas_layouts: &mut ResMut<Assets<TextureAtlasLayout>>,
    pixel: Vec2,
) {
    // 1. Cargamos la imagen completa que contiene los 4 fotogramas en fila
    let textura: Handle<Image> = asset_server.load("sprites/comandante_sheet.png");

    // 2. Definimos la rejilla: celdas de 64x64 px, 4 columnas, 1 fila
    let layout = TextureAtlasLayout::from_grid(UVec2::new(64, 64), 4, 1, None, None);
    let layout_handle = texture_atlas_layouts.add(layout);

    // 3. Creamos la entidad con Sprite + TextureAtlas + AnimacionSprite
    commands.spawn((
        Sprite {
            image: textura,
            texture_atlas: Some(TextureAtlas {
                layout: layout_handle,
                index: 0, // Empieza en el primer fotograma
            }),
            custom_size: Some(Vec2::new(56.0, 56.0)),
            ..default()
        },
        AnimacionSprite {
            indice_inicio: 0,
            indice_fin: 3, // Recorre los índices 0, 1, 2 y 3
            temporizador: Timer::from_seconds(0.18, TimerMode::Repeating),
        },
        Transform::from_xyz(pixel.x, pixel.y, 10.0),
    ));
}

// ==========================================
// 3. SISTEMA DE REPRODUCCIÓN (UPDATE)
// ==========================================

/// Sistema Update: Avanza el índice del TextureAtlas cuando cumple el temporizador
pub fn animar_sprites_unidades(
    time: Res<Time>,
    mut query: Query<(&mut AnimacionSprite, &mut Sprite)>,
) {
    for (mut anim, mut sprite) in query.iter_mut() {
        anim.temporizador.tick(time.delta());

        if anim.temporizador.just_finished() {
            if let Some(ref mut atlas) = sprite.texture_atlas {
                if atlas.index >= anim.indice_fin {
                    atlas.index = anim.indice_inicio;
                } else {
                    atlas.index += 1;
                }
            }
        }
    }
}
```

---

## 🔌 3. Registrar el Sistema en `src/main.rs`

Declara el módulo `animation_system` en `src/main.rs` y añade `animar_sprites_unidades` al bucle `Update` (funciona tanto en `EnCombate` como en `Victoria` para que las tropas sigan respirando mientras compras en la tienda):

```rust
mod animation_system;
use animation_system::*;

// Dentro de App::new():
.add_systems(Update, animar_sprites_unidades)
```

---

## 🎮 4. Ejemplos Prácticos en Ejecución

* **Ciclo de Reposo (*Idle*) en el Tablero:** Mientras piensas tu siguiente movimiento, tu Comandante y tu Arquero alternan suavemente sus 4 fotogramas cada **`0.18 segundos`**, balanceando su escudo o tensando el arco para que el tablero se sienta vivo.
* **Animación Temporal de Ataque (Estado Único):** Si añades una fila extra en tu *Sprite Sheet* (índices `4..=7`) con el tajo de espada, al dispararse `EventoAtaque` puedes cambiar `anim.indice_inicio = 4` y `anim.indice_fin = 7` durante `0.5 segundos` y luego devolverlo a `0..=3`.
* **Volteo Horizontal según Dirección (`sprite.flip_x`):** Si tu unidad camina o ataca hacia la izquierda del tablero (`destino_pixel.x < origen_pixel.x`), basta con poner **`sprite.flip_x = true`** para reutilizar exactamente el mismo *Sprite Sheet* mirando hacia ambos lados sin duplicar dibujos.
