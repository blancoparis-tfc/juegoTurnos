# 🌊 TRANSICIÓN GRADUAL DE MÚSICA (FADE OUT / FADE IN) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de un **Interpolador Suave de Volumen (*Audio Crossfade / Fading*)** en **Hex-Tactics**. Sustituye el cambio brusco de volumen al terminar o iniciar una batalla por una curva progresiva durante **`0.8 segundos`** (`VELOCIDAD_FADE`), logrando que la música ambiental se desvanezca con elegancia al entrar en la pantalla de victoria y recupere su intensidad suavemente al desplegar el siguiente mapa.

---

## 🧠 ¿Cómo funciona la interpolación suave en cada fotograma?

* **Componente de Objetivo (`VolumenObjetivoMusica`):** Acoplamos este componente a la entidad `MusicaFondo` para almacenar dos valores: `actual` (el nivel sonoro en este instante) y `objetivo` (la meta hacia la que queremos movernos, por ejemplo `0.08` o `0.35`).
* **Desacoplamiento entre Disparador y Animación:**
  * Los sistemas de estado (`OnEnter` / `OnExit`) **no tocan directamente el `AudioSink`**; únicamente cambian el valor de `objetivo`.
  * Un sistema continuo en `Update` (`actualizar_fade_musica`) acerca `actual` hacia `objetivo` en cada fotograma usando `time.delta_secs()`.
* **Ahorro de CPU en Reposo:** Cuando `(objetivo - actual).abs() < 0.001`, el sistema deja de actualizar el `AudioSink`, evitando llamadas innecesarias al motor de audio mientras el volumen es estable.

---

## 🛠️ 1. Componente y Sistemas de Interpolación (`src/audio_system.rs`)

Actualiza `src/audio_system.rs` añadiendo el componente `VolumenObjetivoMusica`, modificando `iniciar_musica_fondo` para incluirlo y reemplazando los cambios instantáneos por el interpolador suave.

```rust
use bevy::prelude::*;
use bevy::audio::{Volume, AudioSink};
use crate::battle_end_system::EstadoPartida;

/// Volumen normal durante la batalla (35%)
const VOLUMEN_MUSICA_COMBATE: f32 = 0.35;

/// Volumen atenuado durante el cartel de Victoria/Derrota y Tienda (8%)
const VOLUMEN_MUSICA_PAUSA: f32 = 0.08;

/// Velocidad de transición: recorre 0.35 unidades en ~0.8 segundos
const VELOCIDAD_FADE: f32 = 0.35;

/// Componente que almacena el estado de interpolación del volumen ambiental
#[derive(Component)]
pub struct VolumenObjetivoMusica {
    pub actual: f32,
    pub objetivo: f32,
}

// ==========================================
// 1. INICIO DE MÚSICA CON COMPONENTE FADE
// ==========================================

/// Sistema Startup: Inicia la música en bucle con volumen inicial en 0.0 para hacer un Fade In al arrancar
pub fn iniciar_musica_fondo(mut commands: Commands, asset_server: Res<AssetServer>) {
    let pista_ambiental: Handle<AudioSource> = asset_server.load("audio/musica_batalla.ogg");

    commands.spawn((
        MusicaFondo,
        VolumenObjetivoMusica {
            actual: 0.0,
            objetivo: VOLUMEN_MUSICA_COMBATE, // Sube suavemente desde silencio al arrancar
        },
        AudioPlayer::new(pista_ambiental),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
    ));
}

// ==========================================
// 2. DISPARADORES DE ESTADO (FADE OUT / FADE IN)
// ==========================================

/// Sistema OnEnter(Victoria / Derrota): Fija la meta de volumen bajo (Fade Out parcial)
pub fn iniciar_fade_out_musica(mut q_musica: Query<&mut VolumenObjetivoMusica, With<MusicaFondo>>) {
    if let Ok(mut vol) = q_musica.single_mut() {
        vol.objetivo = VOLUMEN_MUSICA_PAUSA;
    }
}

/// Sistema OnExit(Victoria / Derrota): Fija la meta de volumen normal (Fade In)
pub fn iniciar_fade_in_musica(mut q_musica: Query<&mut VolumenObjetivoMusica, With<MusicaFondo>>) {
    if let Ok(mut vol) = q_musica.single_mut() {
        vol.objetivo = VOLUMEN_MUSICA_COMBATE;
    }
}

// ==========================================
// 3. INTERPOLADOR POR FOTOGRAMA (UPDATE)
// ==========================================

/// Sistema Update: Acerca gradualmente el volumen actual hacia el volumen objetivo
pub fn actualizar_fade_musica(
    time: Res<Time>,
    mut q_musica: Query<(&AudioSink, &mut VolumenObjetivoMusica), With<MusicaFondo>>,
) {
    let Ok((sink, mut vol)) = q_musica.single_mut() else {
        return;
    };

    let diferencia = vol.objetivo - vol.actual;

    // Si ya alcanzamos el objetivo, no hacemos nada para ahorrar ciclos de CPU
    if diferencia.abs() < 0.001 {
        return;
    }

    // Calculamos el paso máximo permitido en este fotograma según delta_secs()
    let paso = VELOCIDAD_FADE * time.delta_secs();

    if diferencia.abs() <= paso {
        vol.actual = vol.objetivo;
    } else {
        vol.actual += diferencia.signum() * paso;
    }

    // Aplicamos el nuevo volumen solo si el usuario no silenció el audio con [M]
    if !sink.is_muted() {
        sink.set_volume(Volume::Linear(vol.actual));
    }
}
```

---

## 🔌 2. Registrar el Interpolador en `src/main.rs`

Conecta los disparadores de entrada y salida de estado junto al sistema continuo `actualizar_fade_musica` en `src/main.rs`:

```rust
use crate::audio_system::{
    iniciar_fade_out_musica, iniciar_fade_in_musica, actualizar_fade_musica,
};
use crate::battle_end_system::EstadoPartida;

// Dentro de App::new():
.add_systems(OnEnter(EstadoPartida::Victoria), iniciar_fade_out_musica)
.add_systems(OnEnter(EstadoPartida::Derrota), iniciar_fade_out_musica)
.add_systems(OnExit(EstadoPartida::Victoria), iniciar_fade_in_musica)
.add_systems(OnExit(EstadoPartida::Derrota), iniciar_fade_in_musica)

.add_systems(Update, (
    // ... tus sistemas existentes ...
    actualizar_fade_musica,
))
```

---

## 🎮 3. Ejemplos Prácticos de Transición Sonora

* **Entrada Suave al Abrir el Juego:** Al ejecutar `cargo run`, la música no golpea tus oídos de repente; empieza en `0.0` y sube progresivamente durante **1 segundo** hasta `0.35` mientras se dibuja el mapa hexagonal.
* **Desvanecimiento Cinematográfico al Ganar (`Fade Out`):** Al rematar al último enemigo, `iniciar_fade_out_musica` cambia `objetivo` a `0.08`. Durante los siguientes **0.77 segundos**, la melodía de batalla se va apagando suavemente dejando protagonismo limpio a `victoria.ogg`.
* **Recuperación al Desplegar el Siguiente Mapa (`Fade In`):** Al pulsar **`Enter`** para salir de la tienda y entrar al Mapa Nivel 2, el volumen vuelve a escalar de `0.08` a `0.35` al mismo ritmo que tu cámara y tus tropas toman posición.
