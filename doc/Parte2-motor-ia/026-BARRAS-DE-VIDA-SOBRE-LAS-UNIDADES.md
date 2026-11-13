# ❤️ BARRAS DE VIDA SOBRE LAS UNIDADES EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de las **Barras de Vida 2D acopladas a cada unidad** en **Hex-Tactics**. Utiliza la jerarquía padre-hijo de **Bevy** (`ChildOf` / `.with_children`) y los filtros reactivos `Added<Unidad>` y `Changed<Estadisticas>` para mostrar debajo de cada ficha una barra proporcional a su salud restante que se desplaza y actualiza automáticamente.

---

## 🧠 ¿Cómo funciona la jerarquía padre-hijo en Bevy?

* **Entidades Hijas (`.with_children`):** En lugar de mover manualmente las barras cada vez que una unidad camina por el tablero, las creamos como **hijas de la entidad `Unidad`**. Así, cuando `sincronizar_visuales_unidades` mueve la ficha del soldado, su barra de vida se desplaza pegada a ella automáticamente.
* **Doble Rectángulo (Fondo + Relleno):** Cada barra consta de dos rectángulos 2D (`Rectangle`): un fondo oscuro fijo (`Z = 1.0` relativo al padre) y una barra frontal de color (`Z = 2.0` relativo al padre) que se encoge según el porcentaje `vida_actual / vida_maxima`.
* **Alineación a la Izquierda:** Al escalar un rectángulo en Bevy (`transform.scale.x`), por defecto se encoge hacia el centro. Para que la barra se vacíe limpiamente de derecha a izquierda, desplazamos su posición `X` en `-(ancho_total * (1.0 - porcentaje)) * 0.5`.
* **Semáforo de Salud Reactivo:** Gracias al filtro **`Changed<Estadisticas>`**, el sistema solo recalcula el tamaño y el color cuando una unidad recibe daño, se cura o sube de nivel (**Verde** > 50%, **Amarillo** 25%-50%, **Rojo** < 25%).

---

## 🛠️ 1. Componentes y Creación de Barras (`src/render_system.rs`)

Añadiremos el componente marcador `BarraVidaRelleno` y un sistema reactivo `agregar_barras_vida_unidades` que usa **`Added<Unidad>`**. De este modo, cualquier tropa nueva (aliada, enemiga o cargada desde la reserva `.ron`) recibirá su barra de vida de forma automática al aparecer en el tablero.

Añade esto en `src/render_system.rs`:

```rust
/// Dimensiones de la barra de vida bajo cada ficha
const ANCHO_BARRA_VIDA: f32 = RADIO_HEXAGONO * 1.1;
const ALTO_BARRA_VIDA: f32 = 6.0;

/// Componente marcador para la parte coloreada que se encoge al recibir daño
#[derive(Component)]
pub struct BarraVidaRelleno;

/// Sistema Update: Detecta unidades recién creadas (Added<Unidad>) y les acopla su barra de vida
pub fn agregar_barras_vida_unidades(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    q_nuevas_unidades: Query<(Entity, &Estadisticas), Added<Unidad>>,
) {
    if q_nuevas_unidades.is_empty() {
        return;
    }

    let malla_barra = meshes.add(Rectangle::new(ANCHO_BARRA_VIDA, ALTO_BARRA_VIDA));
    let mat_fondo = materials.add(Color::srgba(0.1, 0.1, 0.1, 0.85));

    for (entidad_unidad, stats) in q_nuevas_unidades.iter() {
        let porcentaje = (stats.vida_actual as f32 / stats.vida_maxima.max(1) as f32).clamp(0.0, 1.0);
        let mat_inicial = materials.add(obtener_color_salud(porcentaje));
        let offset_x = -(ANCHO_BARRA_VIDA * (1.0 - porcentaje)) * 0.5;

        // Acoplamos el fondo y el relleno como hijos de la ficha de la unidad
        commands.entity(entidad_unidad).with_children(|parent| {
            // 1. Fondo oscuro de la barra (debajo de la ficha)
            parent.spawn((
                Mesh2d(malla_barra.clone()),
                MeshMaterial2d(mat_fondo.clone()),
                Transform::from_xyz(0.0, -RADIO_HEXAGONO * 0.58, 1.0),
            ));

            // 2. Barra de relleno frontal proporcional a la vida actual
            parent.spawn((
                BarraVidaRelleno,
                Mesh2d(malla_barra.clone()),
                MeshMaterial2d(mat_inicial),
                Transform::from_xyz(offset_x, -RADIO_HEXAGONO * 0.58, 2.0)
                    .with_scale(Vec3::new(porcentaje, 1.0, 1.0)),
            ));
        });
    }
}

/// Función auxiliar que devuelve Verde, Amarillo o Rojo según el porcentaje de vida
fn obtener_color_salud(porcentaje: f32) -> Color {
    if porcentaje > 0.5 {
        Color::srgb(0.2, 0.9, 0.3)   // Verde saludable
    } else if porcentaje > 0.25 {
        Color::srgb(0.95, 0.8, 0.15) // Amarillo advertencia
    } else {
        Color::srgb(0.95, 0.2, 0.2)  // Rojo crítico
    }
}
```

---

## ⚙️ 2. Sistema de Actualización en Tiempo Real (`src/render_system.rs`)

Ahora creamos el sistema que actualiza el ancho, la alineación y el color de la barra cada vez que cambian las `Estadisticas` de una unidad (tras un golpe, un contraataque o una subida de nivel).

Añade esta función en `src/render_system.rs`:

```rust
/// Sistema Update: Ajusta el tamaño y color de la barra cuando cambia la vida de la unidad
pub fn actualizar_barras_vida(
    q_unidades_modificadas: Query<(&Estadisticas, &Children), (With<Unidad>, Changed<Estadisticas>)>,
    mut q_barras: Query<(&mut Transform, &MeshMaterial2d<ColorMaterial>), With<BarraVidaRelleno>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    for (stats, hijos) in q_unidades_modificadas.iter() {
        let porcentaje = (stats.vida_actual as f32 / stats.vida_maxima.max(1) as f32).clamp(0.0, 1.0);
        let nuevo_color = obtener_color_salud(porcentaje);
        let offset_x = -(ANCHO_BARRA_VIDA * (1.0 - porcentaje)) * 0.5;

        // Buscamos entre los hijos de la unidad aquel que tenga el componente BarraVidaRelleno
        for hijo in hijos.iter() {
            if let Ok((mut transform, mat_handle)) = q_barras.get_mut(hijo) {
                transform.scale.x = porcentaje;
                transform.translation.x = offset_x;

                if let Some(material) = materials.get_mut(&mat_handle.0) {
                    material.color = nuevo_color;
                }
            }
        }
    }
}
```

---

## 🔌 3. Registrar los Sistemas en `src/main.rs`

Añade ambos sistemas dentro del bucle principal `Update` en `src/main.rs`:

```rust
// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    // ... tus sistemas existentes ...
    agregar_barras_vida_unidades,
    actualizar_barras_vida,
))
```

---

## 🎮 4. Ejemplos Prácticos en Ejecución

* **Veterano Herido al Cargar Partida:** Si en la batalla anterior tu Comandante terminó con **`40/100 PV`** y guardaste con `F5`, al iniciar el siguiente combate `agregar_barras_vida_unidades` detecta la unidad recién desplegada y dibuja su barra directamente al **40% de ancho y en color amarillo**, recordándote al instante que debe evitar el combate frontal.
* **Priorización de Objetivos en Combate:** Si tienes dos enemigos frente a ti y uno tiene la barra **verde al 90%** mientras el otro la tiene **roja al 20%**, puedes decidir sin mirar la consola concentrar el disparo de tu Arquero en el enemigo en rojo para eliminarlo y cobrar los `+50 XP` de baja.
* **Curación por Subida de Nivel:** Cuando una unidad herida sube de nivel y recupera `+25 PV`, el filtro `Changed<Estadisticas>` dispara `actualizar_barras_vida`, haciendo que su barra crezca visualmente y vuelva de **amarillo a verde** en el mismo instante del ascenso.
