# 🎵 MÚSICA DE FONDO EN BUCLE (`PlaybackSettings::LOOP`) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de la **Música Ambiental en Bucle con Control de Silencio** en **Hex-Tactics**. Utiliza el componente **`AudioPlayer`** junto a **`PlaybackSettings::LOOP`** de **Bevy** para reproducir una pista musical continua durante toda la campaña sin interrupciones entre mapas, permitiendo al jugador pausarla o reanudarla en cualquier momento mediante la tecla **`M`**.

---

## 🧠 ¿Cómo funciona la música persistente en Bevy?

* **Reproducción Continua (`PlaybackSettings::LOOP`):** A diferencia de los efectos de sonido (`PlaybackSettings::DESPAWN`), la música de fondo utiliza `PlaybackSettings::LOOP` para reiniciarse automáticamente al llegar al final de la pista sin crear ni destruir entidades.
* **Control de Volumen Equilibrado (`Volume::Linear(0.35)`):** Ajustamos el volumen inicial de la música al **35 %** (`0.35`) para crear atmósfera táctica sin tapar los golpes de espada, disparos de flecha o fanfarrias de victoria (`100 %`).
* **Entidad Persistente con Marcador (`MusicaFondo`):** Al no incluir el marcador `CasillaMapaVisual` ni `Unidad`, la entidad de música sobrevive intacta a la limpieza de mapa al pulsar `Enter`. Además, el componente `AudioSink` permite silenciarla o reanudarla instantáneamente con la tecla **`M`** (`sink.toggle_mute()`).

---

## 📁 1. Añadir la Pista Musical (`assets/audio/musica_batalla.ogg`)

Coloca tu tema ambiental en formato `.ogg` dentro de la carpeta `assets/audio/` junto a tus efectos de sonido:

```text
hex_tactics/
├── Cargo.toml
├── assets/
│   └── audio/
│       ├── musica_batalla.ogg   <-- Nueva pista ambiental en bucle
│       ├── paso.ogg
│       ├── espada.ogg
│       └── ...
└── src/
    └── audio_system.rs
```

---

## 🛠️ 2. Iniciar y Controlar la Música (`src/audio_system.rs`)

Añade el componente marcador `MusicaFondo` y los sistemas `iniciar_musica_fondo` (`Startup`) y `alternar_silencio_musica` (`Update`) dentro de `src/audio_system.rs`:

```rust
use bevy::prelude::*;
use bevy::audio::{Volume, AudioSink};

/// Componente marcador para identificar la entidad que reproduce la música ambiental
#[derive(Component)]
pub struct MusicaFondo;

// ==========================================
// 1. INICIO DE MÚSICA EN BUCLE (STARTUP)
// ==========================================

/// Sistema Startup: Inicia la música ambiental en bucle infinito a volumen moderado
pub fn iniciar_musica_fondo(mut commands: Commands, asset_server: Res<AssetServer>) {
    let pista_ambiental: Handle<AudioSource> = asset_server.load("audio/musica_batalla.ogg");

    commands.spawn((
        MusicaFondo,
        AudioPlayer::new(pista_ambiental),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.35)),
    ));

    println!("🎵 Música de fondo iniciada en bucle (Pulsa [M] para silenciar/activar).");
}

// ==========================================
// 2. CONTROL DE SILENCIO CON TECLA [M] (UPDATE)
// ==========================================

/// Sistema Update: Permite silenciar o reactivar la música pulsando la tecla [M]
pub fn alternar_silencio_musica(
    teclado: Res<ButtonInput<KeyCode>>,
    q_musica: Query<&AudioSink, With<MusicaFondo>>,
) {
    if teclado.just_pressed(KeyCode::KeyM) {
        if let Ok(sink) = q_musica.single() {
            sink.toggle_mute();

            if sink.is_muted() {
                println!("🔇 Música de fondo silenciada.");
            } else {
                println!("🔊 Música de fondo reactivada.");
            }
        }
    }
}
```

---

## 🔌 3. Registrar los Sistemas en `src/main.rs`

Añade `iniciar_musica_fondo` en `Startup` y `alternar_silencio_musica` en `Update` dentro de `src/main.rs`:

```rust
// Dentro de App::new():
.add_systems(Startup, (
    cargar_efectos_sonido,
    iniciar_musica_fondo,
))

.add_systems(Update, (
    reproducir_efectos_sonido,
    alternar_silencio_musica,
))
```

*(Opcional: Puedes añadir `[M] Música` al texto derecho `TextoControlesHUD` en `src/ui_system.rs` para que el jugador siempre vea el atajo de silencio en la barra inferior).*

---

## 🎮 4. Ejemplos Prácticos en Ejecución

* **Mezcla Sonora en Pleno Combate:** Mientras suena `musica_batalla.ogg` al **35 %** de volumen de fondo, tu Comandante ataca al Orco y suena `espada.ogg` al **100 %**. Bevy mezcla ambos canales en tiempo real para que el impacto metálico destaque claramente sobre la melodía.
* **Continuidad entre Mapas Procedurales:** Al ganar la batalla del Mapa Nivel 1 y pulsar **`Enter`**, `limpiar_y_preparar_siguiente_mapa` borra los hexágonos y tropas anteriores, pero la música sigue sonando sin cortes ni reinicios bruscos mientras se genera el Mapa Nivel 2.
* **Silencio Instantáneo sin Perder el Compás:** Si pulsas **`M`** durante el turno de la IA, `sink.toggle_mute()` silencia el volumen a `0.0` manteniendo la reproducción en segundo plano; al volver a pulsar **`M`**, la música regresa exactamente en el punto en que iba sin reiniciar la pista desde el principio.
