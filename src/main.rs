mod combat_system;
mod game_systems;
mod hex_grid;
mod render_system; // el archivo hex_grid.rs existe, pero Rust no lo conoce si no lo declaras

use crate::combat_system::EventoAtaque;
use crate::combat_system::EventoUnidadEliminada;
use crate::combat_system::gestionar_bajas;
use crate::combat_system::procesar_combate;
use crate::game_systems::ColaIniciativa;
use crate::game_systems::EventoOrdenMovimiento;
use crate::game_systems::TableroTactico;
use crate::game_systems::TesoreriaJugador;
use crate::game_systems::sistema_movimiento_tactico;
use crate::render_system::detectar_clic_tablero;
use crate::render_system::sincronizar_visuales_unidades;
use bevy::prelude::*;

fn main() {
    //println!("Hello, world!");
    App::new()
        // Carga los plugins básicos (Ventana, renderizado,inputs)
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Proyecto Hex-tactis".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<TesoreriaJugador>()
        .init_resource::<ColaIniciativa>()
        .init_resource::<TableroTactico>() // <-- Nuevo recurso del mapa
        .add_message::<EventoAtaque>()
        .add_message::<EventoUnidadEliminada>()
        .add_message::<EventoOrdenMovimiento>() // <-- Nuevo evento de movimiento
        // Y en Update añade detectar_clic_tablero:
        .add_systems(
            Update,
            (
                detectar_clic_tablero,
                sistema_movimiento_tactico,
                procesar_combate,
                gestionar_bajas,
                sincronizar_visuales_unidades,
            ),
        )
        .run();
}
