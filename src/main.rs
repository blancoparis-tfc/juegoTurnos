mod combat_system;
mod game_systems;
mod hex_grid;
mod render_system; // el archivo hex_grid.rs existe, pero Rust no lo conoce si no lo declaras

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
        .run();
}
