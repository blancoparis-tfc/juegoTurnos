# 👁️ PREVISUALIZACIÓN DE RUTA (UX) CON A* EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Previsualización de Ruta (UX)** en **Hex-Tactics**. Permite que, al deslizar el ratón sobre el tablero hexagonal, el juego calcule el camino **A\*** en tiempo real y dibuje puntos visuales sobre los hexágonos intermedios y el destino antes de que el jugador confirme el clic.

---

## 🎯 ¿Por qué es fundamental esta mejora de UX?

* **Transparencia de costes:** El jugador ve al instante si una ruta rodeará un bosque o una unidad aliada, y si tiene suficientes **Puntos de Acción (PA)** para completarla en el turno actual.
* **Código de colores intuitivo:** Dibuja marcadores **verdes** si la unidad puede pagar el coste total de la ruta con sus PA disponibles, y **naranjas** si el camino existe pero supera la energía actual.
* **Cero desperdicio de CPU:** El sistema memoriza el último hexágono sobre el que estuvo el cursor (`HexagonHoverActual`). Solo recalcula la ruta A\* cuando el ratón cruza la frontera hacia una casilla nueva.

---

## 🛠️ 1. Componente Marcador y Recurso de Hover (`src/render_system.rs`)

Añade estas estructuras en `src/render_system.rs` para identificar las entidades visuales de la ruta y recordar qué hexágono está bajo el cursor del ratón.

```rust
use std::collections::HashSet;
use crate::pathfinding_system::calcular_ruta_hexagonal;

/// Componente marcador para los puntos visuales que dibujan la ruta A*
#[derive(Component)]
pub struct IndicadorRuta;

/// Recurso que guarda la coordenada hexagonal actual bajo el cursor del ratón
#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub struct HexagonHoverActual(pub Option<HexCoord>);
```

---

## 🎨 2. Sistema de Rastreo y Dibujo de Ruta (`src/render_system.rs`)

Este sistema transforma la posición del ratón en ventana a coordenadas del mundo 2D (`Camera::viewport_to_world_2d`), la traduce a `HexCoord` y dibuja círculos sobre cada paso de la ruta calculada por **A\***.

Añade esta función en `src/render_system.rs`:

```rust
/// Sistema Update: Rastrea el cursor y previsualiza la ruta A* antes de hacer clic
pub fn actualizar_previsualizacion_ruta(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut hover_actual: ResMut<HexagonHoverActual>,
    q_ruta_vieja: Query<Entity, With<IndicadorRuta>>,
    q_unidades: Query<(Entity, &PosicionHex, &PuntosAccion, &PerfilCombate), With<Unidad>>,
    cola: Res<ColaIniciativa>,
    tablero: Res<TableroTactico>,
    entorno: Res<EntornoBatalla>,
) {
    // 1. Obtenemos la posición del cursor en la ventana
    let Ok(window) = windows.single() else { return; };
    let Some(cursor_pos) = window.cursor_position() else { return; };
    let Ok((camera, camera_transform)) = camera_q.single() else { return; };

    // Convertimos píxeles de pantalla a coordenadas del mundo 2D y luego a HexCoord
    let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) else { return; };
    let hex_bajo_raton = HexCoord::desde_pixel(world_pos, RADIO_HEXAGONO);

    let nuevo_hover = if tablero.casillas.contains_key(&hex_bajo_raton) {
        Some(hex_bajo_raton)
    } else {
        None
    };

    // Optimización: Si el ratón sigue en el mismo hexágono y la cola no cambió, no hacemos nada
    if hover_actual.0 == nuevo_hover && !cola.is_changed() {
        return;
    }
    hover_actual.0 = nuevo_hover;

    // 2. Limpiamos los puntos de ruta del hexágono anterior
    for entidad in q_ruta_vieja.iter() {
        commands.entity(entidad).despawn();
    }

    let Some(destino) = nuevo_hover else { return; };
    if cola.orden_unidades.is_empty() { return; }

    let entidad_activa = cola.orden_unidades[cola.indice_actual];
    let Ok((_, pos_actual, pa, perfil_activo)) = q_unidades.get(entidad_activa) else { return; };

    // Si es turno de la IA o el cursor está sobre la propia unidad, no dibujamos ruta
    if !perfil_activo.bando_jugador || destino == pos_actual.0 {
        return;
    }

    // 3. Recopilamos casillas ocupadas por otras unidades
    let mut ocupadas = HashSet::new();
    for (ent, pos, _, _) in q_unidades.iter() {
        if ent != entidad_activa {
            ocupadas.insert(pos.0);
        }
    }

    // 4. Calculamos la ruta con A* y dibujamos los marcadores
    if let Some((ruta, coste_pa)) = calcular_ruta_hexagonal(
        pos_actual.0,
        destino,
        &tablero,
        &entorno,
        &ocupadas,
    ) {
        // Verde brillante si alcanza con los PA actuales; Naranja si falta energía
        let color_ruta = if pa.actuales >= coste_pa {
            materials.add(Color::srgba(0.2, 0.95, 0.45, 0.80))
        } else {
            materials.add(Color::srgba(0.95, 0.55, 0.15, 0.70))
        };

        let punto_paso = meshes.add(Circle::new(RADIO_HEXAGONO * 0.18));
        let punto_meta = meshes.add(Circle::new(RADIO_HEXAGONO * 0.28));

        // Saltamos el índice 0 porque es la casilla donde ya está parada la unidad
        for (i, paso) in ruta.iter().enumerate().skip(1) {
            let pixel = paso.a_pixel(RADIO_HEXAGONO);
            let malla = if i == ruta.len() - 1 {
                punto_meta.clone() // El destino final lleva un círculo un poco más grande
            } else {
                punto_paso.clone()
            };

            commands.spawn((
                IndicadorRuta,
                Mesh2d(malla),
                MeshMaterial2d(color_ruta.clone()),
                Transform::from_xyz(pixel.x, pixel.y, 6.0), // Capa 6: encima de los anillos cian
            ));
        }
    }
}
```

---

## 🔌 3. Registrar el Recurso y el Sistema en `src/main.rs`

Añade el nuevo recurso `HexagonHoverActual` y registra `actualizar_previsualizacion_ruta` en `src/main.rs`:

```rust
// Dentro de App::new():
.init_resource::<HexagonHoverActual>()

// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    // ... tus sistemas existentes ...
    actualizar_indicadores_rango,
    actualizar_previsualizacion_ruta, // <-- Previsualiza la ruta bajo el cursor
))
```

---

## 🎮 4. Ejemplos Prácticos de Uso en Pantalla

* **Ruta Alcanzable (Puntos Verdes):** Tu Comandante tiene **`2 PA`** en `(0, 1)`. Al deslizar el ratón hacia `(2, 0)`, aparecen **dos círculos verdes** (uno pequeño en la casilla intermedia y uno mayor en el destino). Sabes con certeza que al hacer clic llegarás en este mismo turno.
* **Ruta Costosa por Terreno o Clima (Puntos Naranjas):** Empieza a llover y deslizas el cursor sobre una casilla de `Bosque` cuyo coste subió a **`3 PA`**. A\* encuentra el camino, pero como `2 PA < 3 PA`, los círculos se dibujan en **color naranja**, advirtiéndote antes de hacer clic que no tienes energía suficiente para llegar.
* **Rodeo Automático de Aliados:** Si colocas el cursor detrás de tu Soldado Aliado, verás cómo la línea de puntos verdes se curva alrededor de él buscando el hexágono libre más corto, sin atravesar la ficha amiga.
* **Casilla Bloqueada o Enemigo:** Si pasas el cursor directamente sobre el Orco Enemigo o sobre un hexágono de `Agua` infranqueable, `calcular_ruta_hexagonal` devuelve `None` y no se dibuja ningún punto de desplazamiento, evitando confusiones con los anillos rojos de ataque.
