# 🖥️ CONTROLES DINÁMICOS EN EL HUD INFERIOR EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la mejora de usabilidad de la barra inferior de interfaz (**HUD Inferior**) en **Hex-Tactics**. Además de mostrar las estadísticas de la unidad activa (`Vida`, `PA` y `Nivel`), el HUD ahora muestra de forma contextual qué habilidad especial puede ejecutar la unidad en ese turno (**Vendaje de Campo** o **Flecha Perforante**) junto a los atajos de teclado principales del juego.

---

## 🧠 ¿Por qué incluir controles contextuales en el HUD?

* **Cero memorización de teclas:** El jugador ve en todo momento qué teclas tiene disponibles (`[H]`, `[Espacio]`, `[WASD]`, `[F5/F9]`) sin necesidad de abrir un manual externo.
* **Texto Contextual Inteligente:** Si la unidad activa tiene el rasgo `Rasgo::Distancia`, el HUD muestra automáticamente **`[H] Flecha Perforante (2 PA)`**. Si es Infantería, muestra **`[H] Vendaje de Campo (2 PA)`**. Y si es el turno de la IA, cambia a **`Turno de la IA...`** para evitar confusiones.
* **Diseño en Dos Columnas (`JustifyContent::SpaceBetween`):** Aprovechamos el contenedor inferior de `Bevy UI` para alinear a la **izquierda** los atributos de la unidad activa y a la **derecha** la guía rápida de controles en color gris suave.

---

## 🛠️ 1. Actualizar el Contenedor y Textos del HUD (`src/ui_system.rs`)

Sustituye la creación de la barra inferior en `configurar_hud_ui` y la función `actualizar_hud_unidad_activa` dentro de `src/ui_system.rs` para incluir el segundo bloque de texto (`TextoControlesHUD`).

```rust
use bevy::prelude::*;
use crate::game_systems::{
    Estadisticas, PuntosAccion, ColaIniciativa, Unidad,
};
use crate::combat_system::{PerfilCombate, Rasgo, Experiencia};

/// Marcador para el texto izquierdo (estadísticas de la unidad activa)
#[derive(Component)]
pub struct TextoUnidadActivaHUD;

/// Marcador para el texto derecho (atajos de teclado y habilidad contextual)
#[derive(Component)]
pub struct TextoControlesHUD;

/// Sistema Startup: Construye la barra inferior dividida en Estadísticas (Izquierda) y Controles (Derecha)
pub fn configurar_hud_inferior(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Px(54.0),
                padding: UiRect::horizontal(Val::Px(20.0)),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.10, 0.14, 0.92)),
        ))
        .with_children(|barra| {
            // 1. Bloque Izquierdo: Datos tácticos de la unidad con el turno
            barra.spawn((
                TextoUnidadActivaHUD,
                Text::new("Cargando unidad activa..."),
                TextFont {
                    font_size: 17.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // 2. Bloque Derecho: Guía contextual de teclas y habilidad especial
            barra.spawn((
                TextoControlesHUD,
                Text::new("[WASD/Rueda] Cámara | [Espacio] Fin Turno | [F5/F9] Guardar/Cargar"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(Color::srgb(0.75, 0.82, 0.90)),
            ));
        });
}
```

---

## ⚙️ 2. Actualización Reactiva de Estadísticas y Controles (`src/ui_system.rs`)

Añade o actualiza `actualizar_hud_unidad_activa` en `src/ui_system.rs` para refrescar tanto los puntos de vida/energía como el nombre exacto de la habilidad especial disponible según el bando y el rasgo de la unidad actual:

```rust
/// Sistema Update: Sincroniza estadísticas y controles contextuales en la barra inferior
pub fn actualizar_hud_unidad_activa(
    cola: Res<ColaIniciativa>,
    q_unidades: Query<(&Estadisticas, &PuntosAccion, &PerfilCombate, &Experiencia), With<Unidad>>,
    mut q_texto_stats: Query<&mut Text, (With<TextoUnidadActivaHUD>, Without<TextoControlesHUD>)>,
    mut q_texto_controles: Query<&mut Text, (With<TextoControlesHUD>, Without<TextoUnidadActivaHUD>)>,
) {
    let Ok(mut texto_stats) = q_texto_stats.single_mut() else { return; };
    let Ok(mut texto_controles) = q_texto_controles.single_mut() else { return; };

    if cola.orden_unidades.is_empty() {
        texto_stats.0 = "Sin unidades activas en el tablero".to_string();
        return;
    }

    let entidad_activa = cola.orden_unidades[cola.indice_actual];
    let Ok((stats, pa, perfil, xp)) = q_unidades.get(entidad_activa) else {
        return;
    };

    // 1. Actualizamos el bloque izquierdo con estadísticas y nivel
    let bando_texto = if perfil.bando_jugador { "ALIADO" } else { "ENEMIGO" };
    texto_stats.0 = format!(
        "[{}] Nivel {}  |  Vida: {}/{}  |  PA: {}/{}  |  Ataque: {}",
        bando_texto,
        xp.nivel,
        stats.vida_actual,
        stats.vida_maxima,
        pa.actuales,
        pa.maximos,
        perfil.dano_base
    );

    // 2. Actualizamos el bloque derecho con los controles contextuales
    if !perfil.bando_jugador {
        texto_controles.0 = "🤖 Turno de la IA enemiga...  |  [WASD/Rueda] Cámara".to_string();
    } else {
        let nombre_habilidad = if perfil.rasgos.contains(&Rasgo::Distancia) {
            "[H] Flecha Perforante (2 PA)"
        } else {
            "[H] Vendaje de Campo (2 PA)"
        };

        texto_controles.0 = format!(
            "{}  |  [Espacio] Fin Turno  |  [F5/F9] Guardar/Cargar",
            nombre_habilidad
        );
    }
}
```

*(Nota: Recuerda registrar `configurar_hud_inferior` en `Startup` y `actualizar_hud_unidad_activa` en `Update` dentro de `src/main.rs` si reemplazaste la versión anterior de tu barra inferior).*

---

## 🎮 3. Ejemplos Prácticos en Pantalla

* **Turno de tu Comandante (Infantería):** La barra inferior muestra a la izquierda **`[ALIADO] Nivel 1 | Vida: 100/100 | PA: 2/2 | Ataque: 25`** y a la derecha **`[H] Vendaje de Campo (2 PA) | [Espacio] Fin Turno | [F5/F9] Guardar/Cargar`**. Sabes al instante que pulsar `H` curará a tus tropas cercanas.
* **Cambio Automático al Turno del Arquero:** Al pulsar `Espacio` y pasar el turno a tu Arquero Explorador (`Rasgo::Distancia`), el texto derecho muta instantáneamente a **`[H] Flecha Perforante (2 PA) | ...`**, recordándote que ahora tienes disponible un disparo que ignora armaduras.
* **Turno de la IA Enemiga:** Cuando le toca actuar al Orco o al Arquero Esqueleto, el bloque derecho cambia a **`🤖 Turno de la IA enemiga... | [WASD/Rueda] Cámara`**, indicando visualmente por qué los clics de movimiento están desactivados temporalmente mientras sigues pudiendo mover la cámara libremente.
