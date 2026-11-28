# 🧭 PROGRESO VISUAL DE EXPLORACIÓN EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de un **Contador y Barra de Progreso Visual de Exploración** en **Hex-Tactics**. Calcula en tiempo real qué porcentaje de las casillas transitables del mapa ha descubierto el jugador (pasando de `EstadoVision::Inexplorado` a `Explorado` o `Visible`), lo muestra mediante una barra visual bajo el minimapa y otorga una **recompensa de reconocimiento** en oro al alcanzar el **100 % de exploración**.

---

## 🧠 ¿Cómo funciona el sistema de progreso y recompensa por exploración?

* **Cálculo Reactivo sobre `VisionCasilla`:** Contamos el total de casillas del tablero (`total_casillas`) y cuántas tienen un estado distinto de `EstadoVision::Inexplorado` (`casillas_descubiertas`).
* **Indicador Visual Bajo el Minimapa:** Acoplamos una etiqueta de texto y una barra de progreso horizontal (`NodoRellenoExploracion`) justo debajo del `ContenedorMinimapa` en la esquina superior derecha para que el jugador vea su avance en tiempo real (`Exploración: 64 %`).
* **Bono Único por Mapa Completo (`bono_reclamado`):** Para premiar la exploración táctica sin explotar el sistema, usamos un booleano `bono_100_reclamado` en el recurso `ProgresoExploracion`. La primera vez que el porcentaje alcanza el **`100 %`** en el mapa actual, se suman **`+50 Oro`** a `TesoreriaJugador` y se lanza un aviso en consola/HUD. Al pasar al siguiente mapa, el contador se reinicia a `false`.

---

## 🛠️ 1. Recurso, Interfaz y Cálculo (`src/exploration_system.rs`)

Crea un nuevo archivo `src/exploration_system.rs` con el recurso `ProgresoExploracion`, los marcadores visuales y los sistemas de actualización.

```rust
use bevy::prelude::*;
use crate::fog_system::{VisionCasilla, EstadoVision};
use crate::game_systems::TesoreriaJugador;

// ==========================================
// 1. RECURSO DE ESTADO DE EXPLORACIÓN
// ==========================================

#[derive(Resource, Default)]
pub struct ProgresoExploracion {
    pub porcentaje: f32,
    pub bono_100_reclamado: bool,
}

#[derive(Component)]
pub struct TextoProgresoExploracion;

#[derive(Component)]
pub struct BarraProgresoExploracion;

// ==========================================
// 2. CONSTRUCCIÓN DE LA BARRA BAJO EL MINIMAPA
// ==========================================

/// Sistema PostStartup: Crea el widget visual de progreso justo debajo del minimapa
pub fn configurar_widget_exploracion(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(216.0),   // Justo debajo del minimapa (54 + 156 + 6 px de margen)
                right: Val::Px(16.0),
                width: Val::Px(156.0), // Mismo ancho que TAMANO_CONTENEDOR_MINIMAPA
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                padding: UiRect::all(Val::Px(6.0)),
                border_radius: BorderRadius::all(Val::Px(6.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.07, 0.11, 0.88)),
        ))
        .with_children(|panel| {
            // 1. Texto superior con el porcentaje numérico
            panel.spawn((
                TextoProgresoExploracion,
                Text::new("Mapa: 0%"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.85, 0.92, 1.0)),
            ));

            // 2. Contenedor fondo de la barra de progreso
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(6.0),
                        border_radius: BorderRadius::all(Val::Px(3.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.15, 0.18, 0.25)),
                ))
                .with_children(|barra_fondo| {
                    // 3. Relleno dinámico que crece de 0% a 100%
                    barra_fondo.spawn((
                        BarraProgresoExploracion,
                        Node {
                            width: Val::Percent(0.0),
                            height: Val::Percent(100.0),
                            border_radius: BorderRadius::all(Val::Px(3.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.25, 0.85, 0.65)),
                    ));
                });
        });
}

// ==========================================
// 3. ACTUALIZACIÓN Y BONO DE EXPLORACIÓN (UPDATE)
// ==========================================

/// Sistema Update: Calcula el porcentaje descubierto, actualiza la barra y otorga +50 Oro al 100%
pub fn actualizar_progreso_exploracion(
    q_casillas: Query<&VisionCasilla>,
    mut progreso: ResMut<ProgresoExploracion>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    mut q_texto: Query<&mut Text, With<TextoProgresoExploracion>>,
    mut q_barra: Query<(&mut Node, &mut BackgroundColor), With<BarraProgresoExploracion>>,
) {
    let total = q_casillas.iter().count();
    if total == 0 {
        return;
    }

    let descubiertas = q_casillas
        .iter()
        .filter(|v| v.estado != EstadoVision::Inexplorado)
        .count();

    let nuevo_porcentaje = (descubiertas as f32 / total as f32) * 100.0;
    progreso.porcentaje = nuevo_porcentaje;

    // Actualizamos el texto y el ancho de la barra visual
    if let Ok(mut texto) = q_texto.single_mut() {
        if progreso.bono_100_reclamado {
            texto.0 = "Mapa: 100% (+50 Oro)".to_string();
        } else {
            texto.0 = format!("Mapa: {:.0}%", nuevo_porcentaje);
        }
    }

    if let Ok((mut nodo_barra, mut color_barra)) = q_barra.single_mut() {
        nodo_barra.width = Val::Percent(nuevo_porcentaje.clamp(0.0, 100.0));

        // Cambia a color dorado brillante al completar el 100% del mapa
        if nuevo_porcentaje >= 99.9 {
            color_barra.0 = Color::srgb(1.0, 0.85, 0.25);
        } else {
            color_barra.0 = Color::srgb(0.25, 0.85, 0.65);
        }
    }

    // Otorgamos la recompensa única al descubrir todo el tablero
    if descubiertas == total && !progreso.bono_100_reclamado {
        progreso.bono_100_reclamado = true;
        tesoreria.dinero += 50;
        println!("🧭 ¡MAPA 100% EXPLORADO! Has recibido un bono de reconocimiento de +50 Oro.");
    }
}
```

---

## 🔌 2. Registrar y Reiniciar entre Mapas en `src/main.rs`

Declara el módulo `exploration_system` en `src/main.rs` y asegúrate de reiniciar `progreso.bono_100_reclamado = false` cuando avances al siguiente mapa tras una victoria:

```rust
mod exploration_system;
use exploration_system::*;

// En App::new():
.init_resource::<ProgresoExploracion>()
.add_systems(PostStartup, configurar_widget_exploracion)
.add_systems(Update, actualizar_progreso_exploracion)

// Dentro de limpiar_y_preparar_siguiente_mapa (src/battle_end_system.rs), añade:
// mut progreso: ResMut<ProgresoExploracion>,
// progreso.bono_100_reclamado = false;
// progreso.porcentaje = 0.0;
```

---

## 🎮 3. Ejemplos Prácticos en Partida

* **Despliegue Inicial (`Mapa: 28%`):** Al comenzar la batalla en el sur del mapa, tus 3 unidades iluminan unas 17 de las 61 casillas totales. El widget bajo el minimapa muestra **`Mapa: 28%`** con la barra verde turquesa llena casi un tercio.
* **Decisión Táctica Antes del Golpe Final:** Queda un solo **Arquero Esqueleto** herido en el centro y el contador marca **`Mapa: 92%`** con 5 casillas sin descubrir en la esquina noroeste. Antes de rematar al enemigo, mueves a tu Arquero Explorador hacia el norte para despejar esas últimas losetas: el contador llega a **`Mapa: 100% (+50 Oro)`**, la barra se vuelve **dorada** y sumas `+50 Oro` extra a los `+100 Oro` de la victoria para comprar mejores reclutas en la tienda.
* **Reinicio Automático en el Nivel 2:** Al pulsar **`Enter`** para saltar al siguiente mapa procedural, `bono_100_reclamado` vuelve a `false`, la barra regresa al porcentaje inicial del nuevo despliegue y puedes volver a ganar el bono de exploración.
