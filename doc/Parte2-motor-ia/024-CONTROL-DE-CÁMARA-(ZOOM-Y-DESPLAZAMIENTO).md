# 🎥 CONTROL DE CÁMARA (ZOOM Y DESPLAZAMIENTO) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Control de Cámara 2D** en **Hex-Tactics**. Permite explorar mapas procedurales amplios (`radio = 4` o superior) moviendo la vista con las teclas `WASD` o flechas y acercando o alejando la imagen mediante la rueda del ratón (`MouseWheel`) sobre la proyección ortográfica de Bevy.

---

## 🧠 ¿Cómo funciona el sistema de cámara en Hex-Tactics?

* **Desplazamiento fluido (`WASD` y Flechas):** Multiplica la dirección del teclado por una velocidad constante y por `time.delta_secs()`. Esto garantiza que la cámara se mueva exactamente a la misma velocidad en cualquier ordenador, sin importar los FPS.
* **Escalado de velocidad según el Zoom:** Cuando alejas mucho la vista para ver el mapa entero, el desplazamiento se acelera proporcionalmente a `ortho.scale` para recorrer distancias largas sin sentir lentitud.
* **Zoom acotado con la rueda del ratón (`MouseWheel`):** Lee el movimiento vertical de la rueda (`ev.y`) y aplica `.clamp(0.45, 2.50)` sobre `ortho.scale`. Esto evita acercar tanto la cámara que se invierta la imagen o alejarla hasta perder el tablero de vista.
* **Compatibilidad automática con el ratón:** Como `detectar_clic_tablero` y `actualizar_previsualizacion_ruta` usan `camera.viewport_to_world_2d(...)`, los clics sobre los hexágonos siguen siendo **100 % exactos** aunque hayas movido o escalado la cámara.

---

## 🛠️ 1. Crear el Módulo de Cámara (`src/camera_system.rs`)

Crea un nuevo archivo `src/camera_system.rs`. Definiremos una constante para la velocidad base, los límites de zoom, el sistema de movimiento con teclado y el sistema de zoom con la rueda del ratón.

```rust
use bevy::prelude::*;
use bevy::input::mouse::{MouseWheel, MouseScrollUnit};

/// Velocidad base de desplazamiento en píxeles por segundo
const VELOCIDAD_CAMARA: f32 = 550.0;

/// Límites mínimo (muy cerca) y máximo (vista panorámica) del zoom
const ZOOM_MINIMO: f32 = 0.45;
const ZOOM_MAXIMO: f32 = 2.50;

// ==========================================
// 1. DESPLAZAMIENTO CON TECLADO (WASD / Flechas)
// ==========================================

/// Sistema Update: Mueve la cámara 2D por el tablero usando WASD o las flechas
pub fn mover_camara_teclado(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    mut q_camara: Query<(&mut Transform, &Projection), With<Camera2d>>,
) {
    let Ok((mut transform, projection)) = q_camara.single_mut() else {
        return;
    };

    let mut direccion = Vec2::ZERO;

    // Eje Vertical (Arriba / Abajo)
    if teclado.pressed(KeyCode::KeyW) || teclado.pressed(KeyCode::ArrowUp) {
        direccion.y += 1.0;
    }
    if teclado.pressed(KeyCode::KeyS) || teclado.pressed(KeyCode::ArrowDown) {
        direccion.y -= 1.0;
    }

    // Eje Horizontal (Izquierda / Derecha)
    if teclado.pressed(KeyCode::KeyA) || teclado.pressed(KeyCode::ArrowLeft) {
        direccion.x -= 1.0;
    }
    if teclado.pressed(KeyCode::KeyD) || teclado.pressed(KeyCode::ArrowRight) {
        direccion.x += 1.0;
    }

    // Si hay alguna tecla pulsada, normalizamos para evitar que en diagonal vaya más rápido
    if direccion != Vec2::ZERO {
        direccion = direccion.normalize();

        // Obtenemos el factor de zoom actual para adaptar la velocidad de desplazamiento
        let escala_actual = match projection {
            Projection::Orthographic(ortho) => ortho.scale,
            _ => 1.0,
        };

        let desplazamiento = direccion * VELOCIDAD_CAMARA * escala_actual * time.delta_secs();
        transform.translation.x += desplazamiento.x;
        transform.translation.y += desplazamiento.y;
    }
}

// ==========================================
// 2. ZOOM CON LA RUEDA DEL RATÓN
// ==========================================

/// Sistema Update: Acerca o aleja la cámara usando la rueda del ratón
pub fn zoom_camara_raton(
    mut ev_rueda: MessageReader<MouseWheel>,
    mut q_camara: Query<&mut Projection, With<Camera2d>>,
) {
    let Ok(mut projection) = q_camara.single_mut() else {
        return;
    };

    let Projection::Orthographic(ref mut ortho) = *projection else {
        return;
    };

    for evento in ev_rueda.read() {
        // Normalizamos el impulso según si el ratón usa líneas discretas o píxeles (trackpad)
        let impulso = match evento.unit {
            MouseScrollUnit::Line => evento.y * 0.12,
            MouseScrollUnit::Pixel => evento.y * 0.002,
        };

        // Restamos el impulso porque en proyección ortográfica menor escala = más cerca
        ortho.scale = (ortho.scale - impulso).clamp(ZOOM_MINIMO, ZOOM_MAXIMO);
    }
}
```

---

## 🔌 2. Registrar el Módulo en `src/main.rs`

Declara el módulo `camera_system` en `src/main.rs` y añade ambos sistemas dentro del bucle `Update`:

```rust
mod camera_system;
use camera_system::*;

// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    // ... tus sistemas existentes ...
    mover_camara_teclado,
    zoom_camara_raton,
))
```

---

## 🎮 3. Ejemplos Prácticos en Ejecución

* **Vista Panorámica Inicial (`Zoom Out`):** Al arrancar un mapa procedural de **61 hexágonos (`radio = 4`)**, giras la rueda del ratón hacia abajo. `ortho.scale` sube hasta **`1.8`**, permitiéndote ver de un solo vistazo las zonas de despliegue de ambos ejércitos, los lagos centrales y las cordilleras de montaña.
* **Inspección Táctica de Flanqueo (`Zoom In` + `WASD`):** Cuando las tropas chocan en el centro del mapa, desplazas la cámara con **`W` y `D`** hacia el combate y giras la rueda hacia arriba (`ortho.scale = 0.6`). Ves con total claridad los anillos rojos de ataque, los puntos verdes de la ruta **A\*** y el posicionamiento opuesto de tus dos unidades para ejecutar un **Ataque Combinado**.
* **Centrado Rápido (Opcional):** Si quieres añadir una tecla de comodidad para volver al centro del tablero `(0, 0)` al pulsar **`C`**, solo tienes que añadir dentro de `mover_camara_teclado`:
  ```rust
  if teclado.just_pressed(KeyCode::KeyC) {
      transform.translation.x = 0.0;
      transform.translation.y = 0.0;
  }
  ```
