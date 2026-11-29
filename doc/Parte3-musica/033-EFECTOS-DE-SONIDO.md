# 🔊 EFECTOS DE SONIDO (AUDIO EN BEVY 0.15+) EN RUST: PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Audio Reactivo** en **Hex-Tactics**. Utiliza el componente **`AudioPlayer`** nativo de **Bevy 0.15+** y la entidad **`PlaybackSettings::DESPAWN`** para reproducir efectos sonoros (espadas, flechas, curaciones, pasos y fanfarria de victoria) sin bloquear el hilo principal y liberando la memoria automáticamente al terminar cada clip.

---

## 🧠 ¿Cómo funciona el motor de audio en Bevy 0.15+?

* **Arquitectura desacoplada por Eventos (`EventoSonido`):** Al igual que hicimos con los textos flotantes (`EventoTextoFlotante`), ningún sistema de combate o movimiento carga archivos `.ogg` directamente. En su lugar, emiten un `EventoSonido` con el tipo de efecto deseado (`TipoSonido::Espada`, `TipoSonido::Victoria`, etc.).
* **Precarga en Memoria (`RecursoAudioJuego`):** En la fase `Startup`, cargamos una sola vez los *handles* (`Handle<AudioSource>`) desde la carpeta `assets/audio/`. De este modo, cuando una espada golpea en combate, el sonido se dispara en **0 milisegundos** sin leer el disco duro.
* **Autolimpieza con `PlaybackSettings::DESPAWN`:** En Bevy, cada sonido que suena es una entidad con `AudioPlayer`. Al añadir `PlaybackSettings::DESPAWN`, el motor destruye automáticamente esa entidad en cuanto termina de reproducirse el archivo `.ogg`.

---

## 📁 1. Preparar la Carpeta de Activos (`assets/audio/`)

Bevy busca por defecto todos los archivos multimedia dentro de una carpeta llamada `assets/` situada en la raíz de tu proyecto (al mismo nivel que `Cargo.toml` y `src/`).

Crea esta estructura de carpetas y coloca tus efectos en formato `.ogg` (o `.wav`):

```text
hex_tactics/
├── Cargo.toml
├── assets/
│   └── audio/
│       ├── paso.ogg
│       ├── espada.ogg
│       ├── flecha.ogg
│       ├── curacion.ogg
│       └── victoria.ogg
└── src/
    └── audio_system.rs
```

*(Nota: Asegúrate de tener activadas las características `vorbis` o `wav` en tu `Cargo.toml` si usas dependencias mínimas, aunque `bevy = "0.15"` ya incluye soporte `.ogg` por defecto).*

---

## 🛠️ 2. El Módulo de Audio Reactivo (`src/audio_system.rs`)

Crea un nuevo archivo `src/audio_system.rs`. Definiremos el enumerado `TipoSonido`, el evento `EventoSonido`, el recurso `BancoSonidos` y los sistemas de precarga y reproducción.

```rust
use bevy::prelude::*;

// ==========================================
// 1. CATÁLOGO DE EFECTOS Y EVENTO
// ==========================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoSonido {
    Paso,
    Espada,
    Flecha,
    Curacion,
    Victoria,
}

/// Evento que cualquier sistema envía para disparar un efecto de sonido
#[derive(Message, Debug)]
pub struct EventoSonido(pub TipoSonido);

/// Recurso que mantiene en memoria los punteros (Handles) a los archivos de audio
#[derive(Resource)]
pub struct BancoSonidos {
    pub paso: Handle<AudioSource>,
    pub espada: Handle<AudioSource>,
    pub flecha: Handle<AudioSource>,
    pub curacion: Handle<AudioSource>,
    pub victoria: Handle<AudioSource>,
}

// ==========================================
// 2. PRECARGA EN STARTUP
// ==========================================

/// Sistema Startup: Carga los clips de audio en memoria al arrancar el juego
pub fn cargar_efectos_sonido(mut commands: Commands, asset_server: Res<AssetServer>) {
    let banco = BancoSonidos {
        paso: asset_server.load("audio/paso.ogg"),
        espada: asset_server.load("audio/espada.ogg"),
        flecha: asset_server.load("audio/flecha.ogg"),
        curacion: asset_server.load("audio/curacion.ogg"),
        victoria: asset_server.load("audio/victoria.ogg"),
    };

    commands.insert_resource(banco);
    println!("🔊 Banco de efectos de sonido precargado.");
}

// ==========================================
// 3. REPRODUCTOR REACTIVO DE EVENTOS
// ==========================================

/// Sistema Update: Escucha EventoSonido y lanza una entidad AudioPlayer autodestructiva
pub fn reproducir_efectos_sonido(
    mut commands: Commands,
    mut ev_sonido: MessageReader<EventoSonido>,
    banco: Res<BancoSonidos>,
) {
    for evento in ev_sonido.read() {
        let fuente = match evento.0 {
            TipoSonido::Paso => banco.paso.clone(),
            TipoSonido::Espada => banco.espada.clone(),
            TipoSonido::Flecha => banco.flecha.clone(),
            TipoSonido::Curacion => banco.curacion.clone(),
            TipoSonido::Victoria => banco.victoria.clone(),
        };

        // AudioPlayer reproduce el sonido una vez y despawnea la entidad al finalizar
        commands.spawn((
            AudioPlayer::new(fuente),
            PlaybackSettings::DESPAWN,
        ));
    }
}
```

---

## 🔌 3. Disparar Sonidos desde tus Sistemas y Registrar en `src/main.rs`

### A) Registrar el módulo en `src/main.rs`
```rust
mod audio_system;
use audio_system::*;

// Dentro de App::new():
.add_message::<EventoSonido>()
.add_systems(Startup, cargar_efectos_sonido)
.add_systems(Update, reproducir_efectos_sonido)
```

### B) Emitir sonidos en los momentos clave
Solo tienes que añadir `mut ev_sonido: MessageWriter<EventoSonido>` como parámetro en el sistema donde ocurra la acción:

* **En `procesar_combate` (`src/combat_system.rs`):**
  ```rust
  if perfil_atacante.rasgos.contains(&Rasgo::Distancia) {
      ev_sonido.write(EventoSonido(TipoSonido::Flecha));
  } else {
      ev_sonido.write(EventoSonido(TipoSonido::Espada));
  }
  ```

* **En `procesar_habilidad_especial` (`src/skills_system.rs`):**
  ```rust
  // Al usar Vendaje de Campo:
  ev_sonido.write(EventoSonido(TipoSonido::Curacion));
  ```

* **En `verificar_fin_batalla` (`src/battle_end_system.rs`):**
  ```rust
  // Al detectar enemigos_vivos == 0:
  ev_sonido.write(EventoSonido(TipoSonido::Victoria));
  ```

---

## 🎮 4. Ejemplos Prácticos en Ejecución

* **Intercambio de Golpes Cuerpo a Cuerpo:** Tu Comandante ataca al Orco y este contraataca. `procesar_combate` emite `EventoSonido(TipoSonido::Espada)` en el impacto inicial y un segundo `TipoSonido::Espada` en el contraataque; Bevy mezcla ambos canales de audio simultáneamente sin cortarse entre sí.
* **Disparo Perforante en Montaña:** Pulsas `H` con tu Arquero Explorador. En el mismo fotograma en que aparece el texto flotante azul `-32 ¡PERFORANTE!`, suena el silbido de `audio/flecha.ogg`.
* **Fanfarria al Cerrar la Batalla:** Al rematar al último enemigo, suena `audio/victoria.ogg` mientras se despliega el cartel dorado de tienda en pantalla. Cuando el clip termina, Bevy elimina la entidad `AudioPlayer` automáticamente gracias a `PlaybackSettings::DESPAWN`.
