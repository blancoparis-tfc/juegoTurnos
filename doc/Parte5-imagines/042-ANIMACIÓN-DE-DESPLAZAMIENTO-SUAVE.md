# 🏃 ANIMACIÓN DE DESPLAZAMIENTO SUAVE ENTRE CASILLAS EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de la **Interpolación de Movimiento Paso a Paso (*Waypoint Movement*)** en **Hex-Tactics**. En lugar de teletransportar instantáneamente la ficha de una unidad desde su origen hasta el destino final tras calcular una ruta con **A\***, este sistema recorre uno a uno los hexágonos intermedios deslizando el `Transform` de la entidad fotograma a fotograma, volteando automáticamente el sprite hacia la dirección de avance y acompañando cada paso con sonido.

---

## 🧠 ¿Cómo se coordina el movimiento lógico y el visual?

* **Separación entre Lógica Instantánea y Visual Progresiva:**
  * **Lógica (`PosicionHex`):** Cuando el jugador hace clic o la IA decide moverse, `PosicionHex` se actualiza al instante a la casilla destino para que el tablero sepa qué hexágono está ocupado y el combate o el turno puedan evaluarse sin condiciones de carrera.
  * **Visual (`RutaMovimientoVisual`):** Acoplamos este componente temporal a la unidad con la lista ordenada de puntos en píxeles (`VecDeque<Vec2>`) que forman el camino calculado por **A\***.
* **Deslizamiento Constante (`VELOCIDAD_DESPLAZAMIENTO`):** En cada fotograma (`Update`), la ficha avanza hacia el primer punto de su cola a una velocidad constante (`280.0 px/s`). Al alcanzar ese hexágono intermedio, lo extrae de la cola (`pop_front()`), emite un sonido de paso (`TipoSonido::Paso`) y apunta al siguiente hasta vaciar la ruta y eliminar el componente.
* **Orientación Automática (`sprite.flip_x`):** Si el siguiente hexágono de la ruta está a la izquierda (`objetivo.x < actual.x`), el sistema activa `sprite.flip_x = true` para que la tropa mire hacia donde camina.

---

## 🛠️ 1. Componente y Sistema de Interpolación (`src/render_system.rs`)

Añade `VecDeque` desde `std::collections::VecDeque`, el componente `RutaMovimientoVisual` y el sistema continuo `animar_desplazamiento_unidades` en `src/render_system.rs`:

```rust
use std::collections::VecDeque;
use bevy::prelude::*;
use crate::hex_grid::HexCoord;
use crate::game_systems::{PosicionHex, Unidad};
use crate::audio_system::{EventoSonido, TipoSonido};

/// Velocidad de desplazamiento visual en píxeles por segundo
const VELOCIDAD_DESPLAZAMIENTO: f32 = 280.0;

/// Componente temporal que almacena los puntos (en píxeles) de la ruta A* por recorrer
#[derive(Component)]
pub struct RutaMovimientoVisual {
    pub puntos_restantes: VecDeque<Vec2>,
}

// ==========================================
// 1. SISTEMA DE DESPLAZAMIENTO FOTOGRAMA A FOTOGRAMA
// ==========================================

/// Sistema Update: Desliza las unidades suavemente siguiendo cada hexágono de su ruta A*
pub fn animar_desplazamiento_unidades(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(
        Entity,
        &mut Transform,
        &mut RutaMovimientoVisual,
        Option<&mut Sprite>,
    ), With<Unidad>>,
    mut ev_sonido: MessageWriter<EventoSonido>,
) {
    for (entidad, mut transform, mut ruta, mut sprite_opt) in query.iter_mut() {
        // Consultamos el siguiente hexágono intermedio en la cola
        let Some(&objetivo_pixel) = ruta.puntos_restantes.front() else {
            // Si no quedan puntos, eliminamos el componente de animación
            commands.entity(entidad).remove::<RutaMovimientoVisual>();
            continue;
        };

        let pos_actual = transform.translation.truncate();
        let vector_hacia_objetivo = objetivo_pixel - pos_actual;
        let distancia = vector_hacia_objetivo.length();

        // Orientamos el sprite hacia la izquierda o derecha según el avance horizontal
        if let Some(ref mut sprite) = sprite_opt {
            if vector_hacia_objetivo.x < -1.0 {
                sprite.flip_x = true;
            } else if vector_hacia_objetivo.x > 1.0 {
                sprite.flip_x = false;
            }
        }

        let paso_frame = VELOCIDAD_DESPLAZAMIENTO * time.delta_secs();

        if distancia <= paso_frame {
            // Hemos llegado al centro del hexágono intermedio
            transform.translation.x = objetivo_pixel.x;
            transform.translation.y = objetivo_pixel.y;
            ruta.puntos_restantes.pop_front();

            // Emitimos un sonido de paso al pisar cada casilla de la ruta
            ev_sonido.write(EventoSonido(TipoSonido::Paso));
        } else {
            // Avanzamos suavemente en dirección al hexágono actual
            let direccion = vector_hacia_objetivo / distancia;
            transform.translation.x += direccion.x * paso_frame;
            transform.translation.y += direccion.y * paso_frame;
        }
    }
}
```

---

## 🔌 2. Conectar con el Movimiento Táctico y `src/main.rs`

Para que las unidades usen esta animación en lugar de saltar de golpe:

1. **Ajuste en `sincronizar_visuales_unidades` (`src/render_system.rs`):** Añade el filtro **`Without<RutaMovimientoVisual>`** a su consulta para que no sobreescriba la posición mientras la ficha está caminando:
```rust
pub fn sincronizar_visuales_unidades(
    mut query: Query<
        (&PosicionHex, &mut Transform),
        (With<Unidad>, Changed<PosicionHex>, Without<RutaMovimientoVisual>),
    >,
) {
    for (pos_hex, mut transform) in query.iter_mut() {
        let pixel = pos_hex.0.a_pixel(RADIO_HEXAGONO);
        transform.translation.x = pixel.x;
        transform.translation.y = pixel.y;
    }
}
```

2. **Insertar la ruta al moverse (`src/game_systems.rs` y `src/ai_system.rs`):** Cuando `calcular_ruta_hexagonal` devuelva `Some((ruta_hex, coste))`, convierte las coordenadas a píxeles (saltando el índice `0` que es la casilla de origen) e insértala en la unidad:
```rust
let puntos_pixel: VecDeque<Vec2> = ruta_hex
    .iter()
    .skip(1) // Omitimos la casilla donde ya está parada la unidad
    .map(|coord| coord.a_pixel(RADIO_HEXAGONO))
    .collect();

commands.entity(entidad_unidad).insert(RutaMovimientoVisual {
    puntos_restantes: puntos_pixel,
});
```

3. **Registrar el sistema en `src/main.rs`:**
```rust
.add_systems(Update, animar_desplazamiento_unidades)
```

---

## 🎮 3. Ejemplos Prácticos en Ejecución

* **Rodeo de Obstáculos con A\* Visible:** Haces clic 3 casillas más allá detrás de un lago de `Agua`. En lugar de cruzar el agua en línea recta o teletransportarse, ves a tu Comandante **deslizarse bordeando la orilla** hexágono por hexágono, girando su escudo hacia la izquierda o derecha en cada tramo mientras su barra de vida hija lo acompaña pegada.
* **Seguimiento de la IA Enemiga:** Durante el turno enemigo, cuando un Explorador Trasgo avanza 2 casillas hacia tu flanco, el temporizador de `0.6s` de la IA junto al deslizamiento suave te permite ver exactamente desde qué dirección vino y qué camino tomó.
* **Despliegue Inicial Instantáneo:** Al empezar una batalla o cargar partida con `F9`, como `desplegar_desde_reserva` crea las unidades sin `RutaMovimientoVisual`, `sincronizar_visuales_unidades` las coloca al instante en sus posiciones iniciales sin retrasos innecesarios.
