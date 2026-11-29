# 🏆 CONDICIONES DE VICTORIA Y DERROTA EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Fin de Batalla y Transición de Campaña** en **Hex-Tactics**. Utiliza la máquina de estados nativa de **Bevy** (`States`) y el detector reactivo `RemovedComponents<Unidad>` para pausar el combate al aniquilarse un bando, otorgar recompensas en oro, guardar el progreso automáticamente y mostrar un cartel visual con el resultado.

---

## 🧠 ¿Cómo gestionamos el fin de batalla en Bevy?

* **Máquina de Estados (`States`):** Definimos el estado `EstadoPartida` con tres fases: `EnCombate`, `Victoria` y `Derrota`. Al salir de `EnCombate`, los sistemas de movimiento, clics e IA se pausan limpiamente mediante `.run_if(in_state(EstadoPartida::EnCombate))`.
* **Comprobación Reactiva (`RemovedComponents<Unidad>`):** En lugar de contar tropas en cada fotograma, el sistema `verificar_fin_batalla` solo se ejecuta en el instante exacto en que muere una unidad y es eliminada del mundo (`!bajas.is_empty()`).
* **Recompensa y Progresión Automática:** Si ganamos (`enemigos_vivos == 0`), sumamos **+100 de Oro** a la tesorería, incrementamos `nivel_mapa_actual` en `DatosCampana` y desplegamos un banner visual centrado en pantalla con opciones para guardar o avanzar al siguiente mapa.

---

## 🛠️ 1. Estados, Cartel Visual y Lógica de Resolución (`src/battle_end_system.rs`)

Crea un nuevo archivo `src/battle_end_system.rs` con el estado `EstadoPartida`, el componente `CartelFinBatalla` y los sistemas de resolución e interfaz.

```rust
use bevy::prelude::*;
use crate::game_systems::{Unidad, TesoreriaJugador};
use crate::combat_system::PerfilCombate;
use crate::save_system::{DatosCampana, EventoGuardarCampana};

// ==========================================
// 1. ESTADOS DE LA PARTIDA
// ==========================================

#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub enum EstadoPartida {
    #[default]
    EnCombate,
    Victoria,
    Derrota,
}

#[derive(Component)]
pub struct CartelFinBatalla;

// ==========================================
// 2. SISTEMA REACTIVO DE VICTORIA / DERROTA
// ==========================================

/// Sistema Update: Comprueba si algún bando fue aniquilado tras producirse una baja
pub fn verificar_fin_batalla(
    mut bajas: RemovedComponents<Unidad>,
    q_unidades: Query<&PerfilCombate, With<Unidad>>,
    mut estado_siguiente: ResMut<NextState<EstadoPartida>>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    mut campana: ResMut<DatosCampana>,
    mut ev_guardar: MessageWriter<EventoGuardarCampana>,
) {
    // Solo evaluamos cuando una unidad acaba de ser eliminada del tablero
    if bajas.is_empty() {
        return;
    }
    let _ = bajas.read().count();

    let mut aliados_vivos = 0;
    let mut enemigos_vivos = 0;

    for perfil in q_unidades.iter() {
        if perfil.bando_jugador {
            aliados_vivos += 1;
        } else {
            enemigos_vivos += 1;
        }
    }

    // Caso A: Todos los aliados han caído -> DERROTA
    if aliados_vivos == 0 {
        println!("💀 ¡DERROTA! Todas tus tropas han caído en combate.");
        estado_siguiente.set(EstadoPartida::Derrota);
        return;
    }

    // Caso B: Todos los enemigos han sido eliminados -> VICTORIA
    if enemigos_vivos == 0 {
        let recompensa_oro = 100;
        tesoreria.dinero += recompensa_oro;
        campana.nivel_mapa_actual += 1;

        println!(
            "🏆 ¡VICTORIA! Has ganado +{} de Oro (Total: {}) y desbloqueado el Mapa Nivel {}.",
            recompensa_oro, tesoreria.dinero, campana.nivel_mapa_actual
        );

        // Guardamos automáticamente el progreso de la campaña al ganar
        ev_guardar.write(EventoGuardarCampana);
        estado_siguiente.set(EstadoPartida::Victoria);
    }
}

// ==========================================
// 3. INTERFAZ VISUAL DE RESULTADO (ON ENTER)
// ==========================================

/// Muestra un cartel centrado en pantalla al entrar en Victoria o Derrota
pub fn mostrar_cartel_resultado(
    mut commands: Commands,
    estado: Res<State<EstadoPartida>>,
) {
    let (titulo, subtitulo, color_titulo, color_fondo) = match estado.get() {
        EstadoPartida::Victoria => (
            "¡VICTORIA EN BATALLA!",
            "Recompensa: +100 Oro  |  Progreso guardado automáticamente\nPulsa [ENTER] para desplegar en el siguiente mapa",
            Color::srgb(1.0, 0.85, 0.25),
            Color::srgba(0.06, 0.16, 0.10, 0.92),
        ),
        EstadoPartida::Derrota => (
            "DERROTA TÁCTICA",
            "Tus fuerzas han sido superadas.\nPulsa [F9] para cargar tu última partida guardada",
            Color::srgb(0.95, 0.25, 0.25),
            Color::srgba(0.18, 0.06, 0.06, 0.92),
        ),
        EstadoPartida::EnCombate => return,
    };

    commands
        .spawn((
            CartelFinBatalla,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(32.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    row_gap: Val::Px(14.0),
                    ..default()
                },
                BackgroundColor(color_fondo),
            ))
            .with_children(|caja| {
                caja.spawn((
                    Text::new(titulo),
                    TextFont {
                        font_size: 38.0,
                        ..default()
                    },
                    TextColor(color_titulo),
                ));
                caja.spawn((
                    Text::new(subtitulo),
                    TextFont {
                        font_size: 18.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });
        });
}

// ==========================================
// 4. SALTO AL SIGUIENTE MAPA (PULSANDO ENTER)
// ==========================================

/// Limpia el cartel al salir de Victoria o Derrota
pub fn limpiar_cartel_resultado(
    mut commands: Commands,
    q_cartel: Query<Entity, With<CartelFinBatalla>>,
) {
    for entidad in q_cartel.iter() {
        commands.entity(entidad).despawn();
    }
}

/// Permite avanzar al siguiente mapa procedural tras una victoria pulsando ENTER
pub fn procesar_siguiente_batalla(
    teclado: Res<ButtonInput<KeyCode>>,
    mut estado_siguiente: ResMut<NextState<EstadoPartida>>,
) {
    if teclado.just_pressed(KeyCode::Enter) {
        println!("🚀 Avanzando al siguiente campo de batalla de la campaña...");
        estado_siguiente.set(EstadoPartida::EnCombate);
    }
}
```

---

## 🔌 2. Registrar Estados y Condiciones en `src/main.rs`

Inicializa `EstadoPartida` en `src/main.rs` y aplica `.run_if(in_state(EstadoPartida::EnCombate))` para pausar las acciones del tablero mientras se muestra el banner final:

```rust
mod battle_end_system;
use battle_end_system::*;

// Dentro de App::new():
.init_state::<EstadoPartida>()

// Al entrar o salir de Victoria y Derrota:
.add_systems(OnEnter(EstadoPartida::Victoria), mostrar_cartel_resultado)
.add_systems(OnEnter(EstadoPartida::Derrota), mostrar_cartel_resultado)
.add_systems(OnExit(EstadoPartida::Victoria), limpiar_cartel_resultado)
.add_systems(OnExit(EstadoPartida::Derrota), limpiar_cartel_resultado)

// En Update:
.add_systems(Update, (
    // Sistemas activos solo durante el combate:
    (
        detectar_clic_tablero,
        detectar_input_fin_turno,
        gestionar_avance_turno,
        sistema_movimiento_tactico,
        procesar_combate,
        procesar_turno_ia,
    ).run_if(in_state(EstadoPartida::EnCombate)),

    // Sistemas de resolución y transición:
    verificar_fin_batalla,
    procesar_siguiente_batalla.run_if(in_state(EstadoPartida::Victoria)),
))
```

*(Nota: Si quieres regenerar el tablero procedural y desplegar de nuevo las tropas al pulsar `Enter`, añade una función de limpieza y reinicio dentro de `OnExit(EstadoPartida::Victoria)`).*

---

## 🎮 3. Ejemplos Prácticos de Flujo de Campaña

* **Victoria y Guardado Automático:** Rematas al último Orco del tablero. En el mismo fotograma en que `gestionar_bajas` elimina su entidad, `verificar_fin_batalla` detecta `enemigos_vivos == 0`. Aparece el banner verde oscuro **`¡VICTORIA EN BATALLA!`**, tu oro sube de `65` a **`165`**, el nivel de mapa pasa de `1` a **`2`** y se guarda automáticamente en `campana_guardada.ron` con tus veteranos ascendidos.
* **Bloqueo Limpio del Tablero:** Mientras el cartel de victoria o derrota está visible en pantalla, hacer clic sobre el mapa o pulsar `Espacio` no mueve unidades ni avanza turnos, evitando errores con una `ColaIniciativa` vacía.
* **Recuperación tras Derrota:** Si una emboscada nocturna elimina a todos tus aliados, aparece el banner rojo **`DERROTA TÁCTICA`**. Al pulsar **`F9`**, `sistema_cargar_campana` restaura tu ejército guardado antes de la batalla para intentarlo con otra estrategia.
