# ✨ EFECTOS VISUALES DE COMBATE (NÚMEROS FLOTANTES) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Efectos Visuales Flotantes (VFX)** en **Hex-Tactics**. Utiliza el componente **`Text2d`** de Bevy para renderizar mensajes directamente sobre las coordenadas del mundo hexagonal (daño recibido, avisos de flanqueo y subidas de nivel), animarlos suavemente hacia arriba y desvanecerlos antes de eliminarlos.

---

## 🧠 ¿Cómo funciona este sistema visual?

* **Comunicación basada en Eventos:** Desacoplamos la lógica matemática del combate de su representación gráfica mediante el evento `EventoTextoFlotante`. Cualquier sistema (combate, flanqueo o subida de nivel) puede emitir un aviso visual con una sola línea.
* **Animación Física y Desvanecimiento:** Cada texto flotante lleva un componente `TextoFlotanteAnimado` con un temporizador de **`1.1 segundos`**. En cada fotograma sube suavemente en el eje `Y` y reduce su opacidad (`alpha`) hasta desaparecer y autodestruirse (`despawn()`).
* **Jerarquía de Capas (`Z = 20.0`):** Los textos se generan en la capa `Z = 20.0`, asegurando que siempre floten por encima del tablero (`Z = 0.0`), los indicadores (`Z = 5.0`) y las fichas de las unidades (`Z = 10.0`).

---

## 🛠️ 1. El Módulo de Efectos Visuales (`src/vfx_system.rs`)

Crea un nuevo archivo `src/vfx_system.rs`. Definiremos el evento `EventoTextoFlotante`, el componente de animación y los dos sistemas que crean y animan los textos en pantalla.

```rust
use bevy::prelude::*;
use crate::hex_grid::HexCoord;
use crate::render_system::RADIO_HEXAGONO;

// ==========================================
// 1. EVENTO Y COMPONENTE DE ANIMACIÓN
// ==========================================

/// Evento que cualquier sistema puede enviar para mostrar un aviso flotante en un hexágono
#[derive(Message, Debug)]
pub struct EventoTextoFlotante {
    pub coord: HexCoord,
    pub mensaje: String,
    pub color: Color,
}

/// Componente que controla la subida vertical y la duración del texto en pantalla
#[derive(Component)]
pub struct TextoFlotanteAnimado {
    pub temporizador: Timer,
    pub velocidad_subida: f32,
}

// ==========================================
// 2. SISTEMA GENERADOR DE TEXTOS FLOTANTES
// ==========================================

/// Escucha los eventos de texto flotante e instancia entidades Text2d sobre el mapa
pub fn generar_textos_flotantes(
    mut commands: Commands,
    mut ev_texto: MessageReader<EventoTextoFlotante>,
) {
    for evento in ev_texto.read() {
        let pixel = evento.coord.a_pixel(RADIO_HEXAGONO);

        commands.spawn((
            TextoFlotanteAnimado {
                temporizador: Timer::from_seconds(1.1, TimerMode::Once),
                velocidad_subida: 45.0, // Píxeles por segundo hacia arriba
            },
            Text2d::new(evento.mensaje.clone()),
            TextFont {
                font_size: 20.0,
                ..default()
            },
            TextColor(evento.color),
            // Aparece ligeramente por encima del centro de la ficha en la capa Z = 20
            Transform::from_xyz(pixel.x, pixel.y + 18.0, 20.0),
        ));
    }
}

// ==========================================
// 3. SISTEMA DE ANIMACIÓN Y LIMPIEZA
// ==========================================

/// Mueve cada texto hacia arriba, lo desvanece y lo elimina al terminar su tiempo
pub fn animar_textos_flotantes(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(Entity, &mut TextoFlotanteAnimado, &mut Transform, &mut TextColor)>,
) {
    for (entidad, mut anim, mut transform, mut text_color) in query.iter_mut() {
        anim.temporizador.tick(time.delta());

        // Desplazamiento vertical suave
        transform.translation.y += anim.velocidad_subida * time.delta_secs();

        // Calculamos la opacidad restante (de 1.0 a 0.0)
        let progreso = anim.temporizador.fraction();
        let alfa = (1.0 - progreso).clamp(0.0, 1.0);
        text_color.0 = text_color.0.with_alpha(alfa);

        // Cuando cumple su ciclo, eliminamos la entidad para liberar memoria
        if anim.temporizador.just_finished() {
            commands.entity(entidad).despawn();
        }
    }
}
```

---

## ⚔️ 2. Emitir Avisos desde el Combate y Nivel (`src/combat_system.rs`)

Conecta el emisor `MessageWriter<EventoTextoFlotante>` en los momentos clave del juego:

* **En `procesar_combate`:** Cuando una unidad recibe daño, enviamos el valor en **rojo brillante**. Si además hubo flanqueo, añadimos el aviso `"¡FLANQUEO!"`.
* **En `procesar_subida_nivel`:** Cuando una unidad asciende, enviamos `"¡NIVEL UP!"` en **dorado** sobre su posición.

Ejemplo de integración dentro de `procesar_combate` en `src/combat_system.rs`:

```rust
use crate::vfx_system::EventoTextoFlotante;

// Añade `mut ev_vfx: MessageWriter<EventoTextoFlotante>` a los parámetros de procesar_combate:
let mensaje_dano = if hubo_flanqueo {
    format!("-{} ¡FLANQUEO!", dano_final)
} else {
    format!("-{}", dano_final)
};

ev_vfx.write(EventoTextoFlotante {
    coord: pos_defensor,
    mensaje: mensaje_dano,
    color: Color::srgb(1.0, 0.25, 0.25), // Rojo impacto
});
```

Y dentro de `procesar_subida_nivel` (añadiendo `&PosicionHex` a la consulta `query`):

```rust
ev_vfx.write(EventoTextoFlotante {
    coord: pos.0,
    mensaje: format!("¡NIVEL {}!", xp.nivel),
    color: Color::srgb(1.0, 0.85, 0.15), // Dorado brillante
});
```

---

## 🔌 3. Registrar el Módulo en `src/main.rs`

Declara el módulo `vfx_system`, registra el evento `EventoTextoFlotante` y añade los dos sistemas al bucle `Update` en `src/main.rs`:

```rust
mod vfx_system;
use vfx_system::*;

// Dentro de App::new():
.add_message::<EventoTextoFlotante>()

// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    // ... tus sistemas existentes ...
    generar_textos_flotantes,
    animar_textos_flotantes,
))
```

---

## 🎮 4. Ejemplos Prácticos en Batalla

* **Impacto Estándar y Contraataque:** Tu Comandante golpea al Orco por `20` puntos de daño y el Orco responde por `13`. Sobre el Orco flota un **`-20`** rojo hacia arriba mientras sobre tu Comandante aparece simultáneamente un **`-13`**, dejando claro al instante el intercambio de golpes.
* **Golpe Crítico por Flanqueo:** Rodeas a un enemigo con tu Comandante (Infantería) y tu Arquero (Distancia). Al atacar, sobre la casilla del enemigo se eleva el texto **`-25 ¡FLANQUEO!`**, confirmando visualmente que su defensa quedó anulada.
* **Ascenso en Pleno Combate:** Al dar el golpe de gracia y superar los `100 XP`, sobre tu unidad emerge un cartel dorado **`¡NIVEL 1!`** al mismo tiempo que su vida máxima y ataque aumentan en el HUD inferior.
