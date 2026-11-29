# 🖼️ RECTÁNGULO DE ENCUADRE EN EL MINIMAPA EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de un **Marco de Encuadre de Cámara (*Viewport Indicator*)** dentro del minimapa de **Hex-Tactics**. Dibuja un rectángulo semitransparente con borde blanco que se desplaza y cambia de tamaño dinámicamente según la posición (`Transform`) y el nivel de zoom (`Projection::Orthographic`, campo `scale`) de `Camera2d`, permitiendo al jugador saber en todo momento qué porción exacta del tablero está viendo en pantalla.

---

## 🧠 ¿Cómo se calcula el tamaño y posición del encuadre?

1. **Área Visible Real en el Mundo 2D:**
   * Una cámara ortográfica en Bevy muestra un área en unidades del mundo igual a la resolución de la ventana (`window.width()`, `window.height()`) multiplicada por la escala actual de proyección (`proj.scale`).
   * Si el jugador acerca el zoom (`proj.scale = 0.6`), el área visible en el mundo se encoge; si aleja el zoom (`proj.scale = 1.6`), el área visible se agranda.
2. **Proyección al Espacio del Minimapa (`ESCALA_MINIMAPA / RADIO_HEXAGONO`):**
   * Aplicamos el factor inverso al que usamos para mover la cámara (`factor_inverso = 7.5 / 40.0 = 0.1875`) tanto a las dimensiones visibles (`ancho_mm`, `alto_mm`) como a las coordenadas de la cámara (`cam_transform.translation`).
3. **Recorte Limpio dentro del Marco (`Overflow::clip()`):**
   * Al activar `overflow: Overflow::clip()` en `ContenedorMinimapa`, si el jugador aleja mucho la cámara o la desplaza hacia un borde extremo, el rectángulo blanco queda recortado con nitidez dentro de los bordes redondeados del minimapa sin salirse por encima del HUD.

---

## 🛠️ 1. Componente y Creación del Marco (`src/minimap_system.rs`)

Añade el componente marcador `EncuadreCamaraMinimapa`, activa `Overflow::clip()` en `ContenedorMinimapa` e instancia el rectángulo blanco como hijo del minimapa en `construir_minimapa_ui`:

```rust
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use crate::render_system::RADIO_HEXAGONO;

const ESCALA_MINIMAPA: f32 = 7.5;
const TAMANO_CONTENEDOR_MINIMAPA: f32 = 156.0;

/// Marcador para el rectángulo blanco que representa el campo de visión de la cámara
#[derive(Component)]
pub struct EncuadreCamaraMinimapa;

// ==========================================
// 1. INSTANCIAR EL ENCUADRE DENTRO DEL MINIMAPA
// ==========================================

// Dentro de construir_minimapa_ui, en el spawn de ContenedorMinimapa:
// 1. Añade `overflow: Overflow::clip()` al Node del ContenedorMinimapa.
// 2. Dentro de `.with_children(|panel| { ... })`, después de dibujar las celdas, añade:
/*
panel.spawn((
    EncuadreCamaraMinimapa,
    Node {
        position_type: PositionType::Absolute,
        left: Val::Px(0.0),
        top: Val::Px(0.0),
        width: Val::Px(60.0),
        height: Val::Px(40.0),
        border: UiRect::all(Val::Px(1.5)),
        ..default()
    },
    BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.08)), // Relleno sutil translúcido
    BorderColor::all(Color::srgba(1.0, 1.0, 1.0, 0.85)),  // Borde blanco nítido
));
*/
```

---

## ⚙️ 2. Sincronizar Posición y Zoom en Tiempo Real (`src/minimap_system.rs`)

Añade el sistema `actualizar_encuadre_minimapa` en `src/minimap_system.rs`. Lee la resolución de la ventana principal junto con la posición y escala de `Camera2d` para ajustar el rectángulo en cada fotograma:

```rust
/// Sistema Update: Ajusta la posición y el tamaño del rectángulo blanco según la cámara y el zoom
pub fn actualizar_encuadre_minimapa(
    q_ventana: Query<&Window, With<PrimaryWindow>>,
    q_camara: Query<(&Transform, &Projection), With<Camera2d>>,
    mut q_encuadre: Query<&mut Node, With<EncuadreCamaraMinimapa>>,
) {
    let Ok(ventana) = q_ventana.single() else {
        return;
    };
    let Ok((cam_transform, proyeccion)) = q_camara.single() else {
        return;
    };
    // En Bevy 0.20 el componente es el enum Projection; la escala de zoom vive en su variante
    // Orthographic (mismo patrón que el paso 024)
    let Projection::Orthographic(proyeccion) = proyeccion else {
        return;
    };
    let Ok(mut nodo_encuadre) = q_encuadre.single_mut() else {
        return;
    };

    // Factor para convertir unidades del mundo (RADIO = 40.0) a píxeles del minimapa (7.5)
    let factor_a_minimapa = ESCALA_MINIMAPA / RADIO_HEXAGONO;
    let centro_mm = TAMANO_CONTENEDOR_MINIMAPA * 0.5;

    // 1. Calculamos el ancho y alto visible real en el mundo 2D multiplicado por el zoom
    let ancho_mundo_visible = ventana.width() * proyeccion.scale;
    let alto_mundo_visible = ventana.height() * proyeccion.scale;

    let ancho_mm = ancho_mundo_visible * factor_a_minimapa;
    let alto_mm = alto_mundo_visible * factor_a_minimapa;

    // 2. Proyectamos el centro de la cámara al espacio del minimapa (invirtiendo el eje Y)
    let cam_mm_x = centro_mm + (cam_transform.translation.x * factor_a_minimapa);
    let cam_mm_y = centro_mm - (cam_transform.translation.y * factor_a_minimapa);

    // 3. Aplicamos tamaño y esquina superior izquierda al nodo UI
    nodo_encuadre.width = Val::Px(ancho_mm);
    nodo_encuadre.height = Val::Px(alto_mm);
    nodo_encuadre.left = Val::Px(cam_mm_x - ancho_mm * 0.5);
    nodo_encuadre.top = Val::Px(cam_mm_y - alto_mm * 0.5);
}
```

---

## 🔌 3. Registrar el Sistema en `src/main.rs`

Añade `actualizar_encuadre_minimapa` en el bloque `Update` de `src/main.rs`:

```rust
use crate::minimap_system::actualizar_encuadre_minimapa;

// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    procesar_clic_minimapa,
    actualizar_encuadre_minimapa,
    // ... resto de sistemas ...
))
```

*(Nota: Al instanciar `EncuadreCamaraMinimapa` al final de `construir_minimapa_ui`, Bevy lo dibuja en una capa superior respecto a las celdas del terreno del minimapa, asegurando que el borde blanco nunca quede tapado por los hexágonos).*

---

## 🎮 4. Ejemplos Prácticos en Partida

* **Respuesta Dinámica al Zoom con Rueda del Ratón:** Al girar la rueda del ratón hacia adelante (`proyeccion.scale` baja de `1.0` a `0.5`), ves cómo el rectángulo blanco del minimapa se **encoge a la mitad**, mostrándote exactamente qué 6 o 7 casillas estás inspeccionando de cerca. Al alejar el zoom (`scale = 1.8`), el marco se expande hasta abarcar casi toda la isla hexagonal.
* **Deslizamiento Fluido al Arrastrar o Usar `WASD`:** Si mantienes pulsado el clic izquierdo sobre el minimapa y arrastras el cursor, el rectángulo blanco sigue tu ratón de forma instantánea mientras el mapa principal se desplaza por debajo.
* **Orientación Táctica en Mapas Grandes:** Si configuras mapas procedurales más extensos (`radio = 6` o `radio = 7`), el marco de encuadre evita que te pierdas en el terreno y te confirma de un vistazo si algún enemigo ha entrado dentro de tu pantalla principal.
