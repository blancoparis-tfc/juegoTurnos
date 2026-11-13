# 🌫️ NIEBLA DE GUERRA (FOG OF WAR) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del sistema de **Niebla de Guerra (*Fog of War*)** con memoria de exploración en **Hex-Tactics**. Combina el cálculo de distancia hexagonal axial con el ciclo climático (`MomentoDia::Dia` vs. `MomentoDia::Noche`) para controlar dinámicamente qué casillas del mapa están iluminadas, cuáles quedan en penumbra tras haber sido exploradas y qué enemigos permanecen ocultos hasta entrar en el rango de visión de tus tropas.

---

## 🧠 ¿Cómo funciona la Niebla de Guerra con 3 estados?

Cada hexágono del tablero evalúa su visibilidad en función de la distancia respecto a la unidad aliada más cercana:

1. **Inexplorado (`EstadoVision::Inexplorado`):** El jugador aún no ha acercado ninguna tropa a esta zona. La casilla se muestra cubierta por un velo oscuro (`Z = 2.0`), ocultando el relieve y cualquier enemigo emboscado.
2. **Explorado / Penumbra (`EstadoVision::Explorado`):** El jugador ya visitó este sector en turnos anteriores, pero actualmente no tiene ninguna unidad vigilándolo. Se recuerda la topografía del terreno (tintada de gris azulado), pero **no se ven los movimientos enemigos** en tiempo real.
3. **Visible (`EstadoVision::Visible`):** Dentro del radio de visión actual de al menos un aliado (`distancia <= radio_vision`). El terreno brilla a pleno color y revela tanto las unidades enemigas como sus barras de vida.

### Integración con el Ciclo Día / Noche y Rasgos
* **Visión durante el Día (`MomentoDia::Dia`):** Radio base de **`3` hexágonos** (`4` para unidades con `Rasgo::Distancia`, que actúan como exploradores).
* **Visión durante la Noche (`MomentoDia::Noche`):** La oscuridad reduce el alcance visual a **`2` hexágonos** (`3` para exploradores), obligando a avanzar con cautela para no caer en emboscadas.

---

## 🛠️ 1. Componentes y Sistema de Visibilidad (`src/fog_system.rs`)

Crea un nuevo archivo `src/fog_system.rs`. Definiremos el estado `EstadoVision`, el componente `VeloNiebla` (acoplado como hijo de cada hexágono del tablero) y el sistema reactivo `actualizar_niebla_guerra`.

```rust
use bevy::prelude::*;
use crate::hex_grid::HexCoord;
use crate::game_systems::{PosicionHex, Unidad};
use crate::combat_system::{PerfilCombate, Rasgo};
use crate::environment_system::{EntornoBatalla, MomentoDia};
use crate::render_system::CasillaMapaVisual;

// ==========================================
// 1. ESTADOS DE VISIÓN Y COMPONENTE DE VELO
// ==========================================

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EstadoVision {
    #[default]
    Inexplorado,
    Explorado,
    Visible,
}

/// Componente almacenado en cada casilla del tablero para gestionar su niebla y memoria
#[derive(Component)]
pub struct VisionCasilla {
    pub coord: HexCoord,
    pub estado: EstadoVision,
}

/// Marcador para el polígono semitransparente que oscurece cada casilla según su estado
#[derive(Component)]
pub struct VeloNiebla;

// ==========================================
// 2. CÁLCULO DEL RADIO DE VISIÓN POR UNIDAD
// ==========================================

/// Calcula cuántos hexágonos alcanza a ver una unidad aliada según el clima y sus rasgos
pub fn calcular_radio_vision_unidad(perfil: &PerfilCombate, entorno: &EntornoBatalla) -> u32 {
    let base = match entorno.momento {
        MomentoDia::Dia => 3,
        MomentoDia::Noche => 2,
    };

    // Los exploradores a distancia tienen +1 de alcance visual
    if perfil.rasgos.contains(&Rasgo::Distancia) {
        base + 1
    } else {
        base
    }
}

// ==========================================
// 3. SISTEMA DE ACTUALIZACIÓN DE NIEBLA Y ENEMIGOS
// ==========================================

/// Sistema Update: Actualiza la visibilidad del mapa y oculta enemigos fuera de rango visual
pub fn actualizar_niebla_guerra(
    entorno: Res<EntornoBatalla>,
    q_aliados: Query<(&PosicionHex, &PerfilCombate), With<Unidad>>,
    mut q_casillas: Query<(&mut VisionCasilla, &Children), With<CasillaMapaVisual>>,
    mut q_velos: Query<&MeshMaterial2d<ColorMaterial>, With<VeloNiebla>>,
    mut q_enemigos: Query<(&PosicionHex, &PerfilCombate, &mut Visibility), With<Unidad>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    // 1. Recopilamos la posición y radio de visión de todas las unidades del jugador
    let sensores_aliados: Vec<(HexCoord, u32)> = q_aliados
        .iter()
        .filter(|(_, perfil)| perfil.bando_jugador)
        .map(|(pos, perfil)| (pos.0, calcular_radio_vision_unidad(perfil, &entorno)))
        .collect();

    // Si no quedan aliados vivos, no alteramos el mapa
    if sensores_aliados.is_empty() {
        return;
    }

    // 2. Evaluamos cada casilla del tablero
    for (mut vision, hijos) in q_casillas.iter_mut() {
        let es_visible_ahora = sensores_aliados
            .iter()
            .any(|(pos_aliado, radio)| pos_aliado.distancia_a(&vision.coord) <= *radio);

        let nuevo_estado = if es_visible_ahora {
            EstadoVision::Visible
        } else if vision.estado != EstadoVision::Inexplorado {
            // Si ya fue visitada antes, pasa a penumbra (memoria del terreno)
            EstadoVision::Explorado
        } else {
            EstadoVision::Inexplorado
        };

        // Solo actualizamos el material gráfico si el estado de esta casilla cambió
        if nuevo_estado != vision.estado {
            vision.estado = nuevo_estado;

            let color_velo = match nuevo_estado {
                EstadoVision::Visible => Color::NONE,                          // Totalmente despejado
                EstadoVision::Explorado => Color::srgba(0.05, 0.08, 0.14, 0.55), // Penumbra azulada
                EstadoVision::Inexplorado => Color::srgba(0.02, 0.03, 0.05, 0.94), // Oscuridad casi total
            };

            for hijo in hijos.iter() {
                if let Ok(mat_handle) = q_velos.get(hijo) {
                    if let Some(material) = materials.get_mut(&mat_handle.0) {
                        material.color = color_velo;
                    }
                }
            }
        }
    }

    // 3. Ocultamos o mostramos las fichas enemigas (y sus barras de vida hijas) en tiempo real
    for (pos_enemigo, perfil, mut visibilidad) in q_enemigos.iter_mut() {
        if perfil.bando_jugador {
            *visibilidad = Visibility::Inherited;
            continue;
        }

        let detectado = sensores_aliados
            .iter()
            .any(|(pos_aliado, radio)| pos_aliado.distancia_a(&pos_enemigo.0) <= *radio);

        *visibilidad = if detectado {
            Visibility::Inherited // Visible en pantalla junto con su barra de vida
        } else {
            Visibility::Hidden    // Oculto en la niebla
        };
    }
}
```

---

## 🔌 2. Acoplar el Velo al Tablero y Registrar en `src/main.rs`

### A) En `dibujar_tablero_inicial` (`src/render_system.rs`)
Al crear cada casilla hexagonal (`CasillaMapaVisual`), añade `VisionCasilla` y crea su hijo `VeloNiebla` en la capa `Z = 2.0` (por encima del terreno `Z = 0.0`, pero por debajo de los indicadores `Z = 5.0` y unidades `Z = 10.0`):

```rust
use crate::fog_system::{VisionCasilla, VeloNiebla, EstadoVision};

// Dentro del bucle de generación de hexágonos en dibujar_tablero_inicial:
let mat_niebla_inicial = materials.add(Color::srgba(0.02, 0.03, 0.05, 0.94));

commands
    .spawn((
        CasillaMapaVisual,
        VisionCasilla {
            coord,
            estado: EstadoVision::Inexplorado,
        },
        Mesh2d(hex_mesh.clone()),
        MeshMaterial2d(material_terreno),
        Transform::from_xyz(pixel.x, pixel.y, 0.0),
    ))
    .with_children(|parent| {
        parent.spawn((
            VeloNiebla,
            Mesh2d(hex_mesh.clone()),
            MeshMaterial2d(mat_niebla_inicial),
            Transform::from_xyz(0.0, 0.0, 2.0),
        ));
    });
```

### B) En `src/main.rs`
Declara el módulo `fog_system` y añade `actualizar_niebla_guerra` al bucle `Update`:

```rust
mod fog_system;
use fog_system::*;

// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    // ... tus sistemas existentes ...
    actualizar_niebla_guerra,
))
```

*(Nota: Al usar `Visibility::Hidden` en la entidad raíz del enemigo, Bevy oculta automáticamente tanto el sprite del enemigo como su barra de vida hija `BarraVidaRelleno` sin necesidad de modificarlas por separado).*

---

## 🎮 3. Ejemplos Prácticos en Partida

* **El Rol Táctico del Arquero Explorador:** Al desplegar en el Mapa Nivel 1, tu Comandante (`Infantería`) solo ilumina un radio de **3 casillas** a su alrededor, dejando el extremo norte del mapa en negro (`Inexplorado`). Si reclutaste un Arquero (`Distancia`, radio **4**), al adelantarlo 2 hexágonos despeja el puente central y revela al **Guerrero Orco** antes de que pueda acercarse.
* **Retroceso y Memoria del Terreno (`Explorado`):** Tras explorar el bosque del oeste y retirar a tus tropas hacia el centro para curarte, las casillas del bosque pasan a **penumbra azulada (`alpha = 0.55`)**. Sigues viendo dónde están los árboles y el río, pero si el **Explorador Trasgo** entra en ese bosque, permanece invisible hasta que vuelvas a acercarte.
* **Emboscada Nocturna (`Ronda 4+`):** Cuando el reloj de batalla entra en **`MomentoDia::Noche`**, el radio de visión de todas tus unidades se encoge automáticamente en **1 hexágono** (`3 -> 2` para Infantería). Un enemigo situado a 3 casillas desaparece en la oscuridad, obligándote a mantener a tus tropas agrupadas para cubrirse los flancos.
