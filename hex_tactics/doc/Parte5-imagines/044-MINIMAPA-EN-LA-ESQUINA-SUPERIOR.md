# 🗺️ MINIMAPA EN LA ESQUINA SUPERIOR EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de un **Minimapa Táctico en Tiempo Real** en la esquina superior derecha de la pantalla para **Hex-Tactics**. Utiliza el sistema nativo **`Bevy UI` (`Node` con `PositionType::Absolute`)** para proyectar las coordenadas hexagonales axiales `(q, r)` a una vista en miniatura fija en pantalla, mostrando el relieve descubierto, la niebla de guerra, tus unidades aliadas en azul y los enemigos detectados en rojo.

---

## 🧠 ¿Cómo funciona el minimapa sin usar una segunda cámara?

* **Proyección UI Ligera (`Bevy UI` en lugar de `RenderTarget`):** Usar una segunda cámara 2D renderizando a textura consume memoria de GPU y requiere capas de renderizado (`RenderLayers`). En un tablero táctico por turnos, dibujar puntos de interfaz (`Node`) posicionados matemáticamente desde `HexCoord::a_pixel(...)` ofrece un resultado nítido, instantáneo y sin sobrecarga gráfica.
* **Anclaje Fijo en Pantalla (`top: 56px`, `right: 16px`):** El contenedor del minimapa se sitúa justo debajo de la barra superior del HUD, permaneciendo inmóvil aunque el jugador desplace la cámara con `WASD` o haga zoom con la rueda del ratón.
* **Integración con la Niebla de Guerra:**
  * Las casillas en `EstadoVision::Inexplorado` se pintan en negro casi opaco.
  * Las casillas en `EstadoVision::Explorado` muestran el color del terreno atenuado al **45 %** de brillo.
  * Los marcadores enemigos en el minimapa (`MarcadorUnidadMinimapa`) solo se hacen visibles (`Visibility::Inherited`) cuando su posición actual entra en el radio de visión de un aliado.

---

## 🛠️ 1. Componentes y Creación del Minimapa (`src/minimap_system.rs`)

Crea un nuevo archivo `src/minimap_system.rs`. Definiremos el contenedor `ContenedorMinimapa`, los nodos de casillas (`CeldaMinimapa`) y los puntos móviles de tropas (`PuntoUnidadMinimapa`).

```rust
use bevy::prelude::*;
use crate::hex_grid::HexCoord;
use crate::game_systems::{TableroTactico, TipoTerreno, PosicionHex, Unidad};
use crate::combat_system::PerfilCombate;
use crate::fog_system::{VisionCasilla, EstadoVision};

/// Escala de reducción del tablero real (RADIO = 40.0) al minimapa (RADIO = 7.5)
const ESCALA_MINIMAPA: f32 = 7.5;
const TAMANO_CONTENEDOR_MINIMAPA: f32 = 156.0;

#[derive(Component)]
pub struct ContenedorMinimapa;

#[derive(Component)]
pub struct CeldaMinimapa(pub HexCoord);

#[derive(Component)]
pub struct PuntoUnidadMinimapa(pub Entity);

// ==========================================
// 1. CONSTRUCCIÓN DEL PANEL Y REJILLA (STARTUP)
// ==========================================

/// Sistema PostStartup: Crea el marco del minimapa y pobla sus celdas hexagonales en miniatura
pub fn construir_minimapa_ui(
    mut commands: Commands,
    tablero: Res<TableroTactico>,
    q_anteriores: Query<Entity, With<ContenedorMinimapa>>,
) {
    // Limpiamos cualquier minimapa previo (útil al regenerar mapa entre batallas)
    for ent in q_anteriores.iter() {
        commands.entity(ent).despawn();
    }

    let centro = TAMANO_CONTENEDOR_MINIMAPA * 0.5;

    commands
        .spawn((
            ContenedorMinimapa,
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(54.0),   // Justo debajo de la barra HUD superior
                right: Val::Px(16.0),
                width: Val::Px(TAMANO_CONTENEDOR_MINIMAPA),
                height: Val::Px(TAMANO_CONTENEDOR_MINIMAPA),
                border: UiRect::all(Val::Px(2.0)),
                border_radius: BorderRadius::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.07, 0.11, 0.88)),
            BorderColor::all(Color::srgba(0.35, 0.45, 0.60, 0.8)),
        ))
        .with_children(|panel| {
            // Dibujamos un punto hexagonal por cada casilla existente en TableroTactico
            for (&coord, _) in tablero.casillas.iter() {
                let offset = coord.a_pixel(ESCALA_MINIMAPA);
                let tam_celda = ESCALA_MINIMAPA * 1.65;

                panel.spawn((
                    CeldaMinimapa(coord),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(centro + offset.x - tam_celda * 0.5),
                        top: Val::Px(centro - offset.y - tam_celda * 0.5), // Y invertido en UI
                        width: Val::Px(tam_celda),
                        height: Val::Px(tam_celda),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.03, 0.04, 0.06)), // Inicia oculto por niebla
                ));
            }
        });
}

// ==========================================
// 2. ACTUALIZACIÓN DE TERRENO Y TROPAS (UPDATE)
// ==========================================

/// Sistema Update: Sincroniza colores de terreno/niebla y posiciones de unidades en el minimapa
pub fn actualizar_minimapa_ui(
    mut commands: Commands,
    tablero: Res<TableroTactico>,
    q_vision: Query<&VisionCasilla>,
    mut q_celdas: Query<(&CeldaMinimapa, &mut BackgroundColor)>,
    q_unidades: Query<(Entity, &PosicionHex, &PerfilCombate, &Visibility), With<Unidad>>,
    q_contenedor: Query<Entity, With<ContenedorMinimapa>>,
    mut q_puntos_unidades: Query<(Entity, &PuntoUnidadMinimapa, &mut Node, &mut Visibility), Without<Unidad>>,
) {
    let Ok(ent_contenedor) = q_contenedor.single() else {
        return;
    };

    // 1. Actualizamos el color de cada celda según el terreno y su estado de Niebla de Guerra
    for (celda_mm, mut bg_color) in q_celdas.iter_mut() {
        let estado_vision = q_vision
            .iter()
            .find(|v| v.coord == celda_mm.0)
            .map(|v| v.estado)
            .unwrap_or(EstadoVision::Inexplorado);

        let terreno = tablero.casillas.get(&celda_mm.0).copied().unwrap_or(TipoTerreno::Llanura);
        let color_base = match terreno {
            TipoTerreno::Llanura => Color::srgb(0.35, 0.72, 0.35),
            TipoTerreno::Bosque => Color::srgb(0.15, 0.45, 0.22),
            TipoTerreno::Montana => Color::srgb(0.55, 0.55, 0.60),
            TipoTerreno::Agua => Color::srgb(0.18, 0.48, 0.85),
        };

        bg_color.0 = match estado_vision {
            EstadoVision::Inexplorado => Color::srgb(0.03, 0.04, 0.06),
            EstadoVision::Explorado => color_base.darker(0.35),
            EstadoVision::Visible => color_base,
        };
    }

    // 2. Sincronizamos los puntos de las unidades activas (Aliados en Azul, Enemigos visibles en Rojo)
    let centro = TAMANO_CONTENEDOR_MINIMAPA * 0.5;
    let tam_punto = 7.0;

    // Eliminamos puntos de unidades que ya murieron
    for (ent_punto, marcador, _, _) in q_puntos_unidades.iter() {
        if q_unidades.get(marcador.0).is_err() {
            commands.entity(ent_punto).despawn();
        }
    }

    for (ent_unidad, pos_hex, perfil, vis_unidad) in q_unidades.iter() {
        let offset = pos_hex.0.a_pixel(ESCALA_MINIMAPA);
        let left_px = centro + offset.x - tam_punto * 0.5;
        let top_px = centro - offset.y - tam_punto * 0.5;

        // Buscamos si esta unidad ya tiene un punto creado en el minimapa
        if let Some((_, _, mut nodo, mut vis_punto)) = q_puntos_unidades
            .iter_mut()
            .find(|(_, marcador, _, _)| marcador.0 == ent_unidad)
        {
            nodo.left = Val::Px(left_px);
            nodo.top = Val::Px(top_px);
            *vis_punto = *vis_unidad; // Oculta automáticamente al enemigo si entra en niebla
        } else {
            let color_bando = if perfil.bando_jugador {
                Color::srgb(0.25, 0.75, 1.0) // Azul brillante para aliados
            } else {
                Color::srgb(1.0, 0.25, 0.25) // Rojo intenso para enemigos
            };

            commands.entity(ent_contenedor).with_children(|panel| {
                panel.spawn((
                    PuntoUnidadMinimapa(ent_unidad),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Px(left_px),
                        top: Val::Px(top_px),
                        width: Val::Px(tam_punto),
                        height: Val::Px(tam_punto),
                        border_radius: BorderRadius::MAX,
                        ..default()
                    },
                    BackgroundColor(color_bando),
                    *vis_unidad,
                ));
            });
        }
    }
}
```

---

## 🔌 2. Registrar el Minimapa en `src/main.rs`

Declara el módulo `minimap_system` en `src/main.rs`, construye el minimapa en `PostStartup` (justo después de que `dibujar_tablero_inicial` haya llenado `TableroTactico`) y recréalo al avanzar de mapa:

```rust
mod minimap_system;
use minimap_system::*;

// En App::new():
.add_systems(PostStartup, construir_minimapa_ui)

// También al regenerar el mapa tras una victoria:
.add_systems(
    OnExit(EstadoPartida::Victoria),
    (
        limpiar_cartel_resultado,
        limpiar_y_preparar_siguiente_mapa,
        dibujar_tablero_inicial,
        construir_minimapa_ui, // <-- Regenera las celdas del nuevo mapa procedural
        desplegar_desde_reserva,
        calcular_linea_de_tiempo,
    ).chain(),
)

// En Update:
.add_systems(Update, actualizar_minimapa_ui)
```

---

## 🎮 3. Ejemplos Prácticos en Partida

* **Vista Panorámica sin Perder el Enfoque:** Si acercas mucho el zoom con la rueda del ratón para ver de cerca el duelo cuerpo a cuerpo de tu Comandante en el sur, el minimapa superior derecho te permite vigilar al mismo tiempo si un **Explorador Trasgo** intenta rodear el lago por el flanco este.
