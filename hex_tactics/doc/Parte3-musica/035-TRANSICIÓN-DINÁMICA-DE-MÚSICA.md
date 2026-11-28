# 🎚️ TRANSICIÓN DINÁMICA DE MÚSICA (COMBATE VS. VICTORIA) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Atenuación Dinámica de Audio (*Audio Ducking*)** en **Hex-Tactics**. Cuando termina una batalla y el juego entra en **`EstadoPartida::Victoria`** o **`EstadoPartida::Derrota`**, el sistema reduce automáticamente el volumen de la música ambiental (`musica_batalla.ogg`) para dejar espacio sonoro a la fanfarria de resultado y a la tienda de campaña, restaurando su volumen original en cuanto pulsas **`Enter`** para iniciar el siguiente mapa.

---

## 🧠 ¿Por qué usar atenuación dinámica (*Audio Ducking*) en lugar de detener la música?

* **Claridad en la Fanfarria de Victoria:** Si la música de combate sigue sonando al 35 % mientras se dispara `victoria.ogg`, ambos temas compiten por las mismas frecuencias. Al bajar la pista ambiental al **8 %** (`Volume::Linear(0.08)`), la fanfarria resalta con total nitidez.
* **Ambiente Relajado en la Tienda:** Mientras el jugador decide qué reclutas comprar con las teclas ``, `` y ``, el murmullo suave de fondo mantiene la inmersión sin resultar intrusivo.
* **Transición Instantánea sin Recargas:** Gracias al componente **`AudioSink`** de Bevy, modificamos el volumen en tiempo real (`sink.set_volume(...)`) respetando si el jugador había silenciado previamente el juego con la tecla **`M`** (`!sink.is_muted()`).

---

## 🛠️ 1. Sistemas de Transición por Estado (`src/audio_system.rs`)

Añade los siguientes constantes y sistemas dentro de `src/audio_system.rs` para ajustar el volumen de `MusicaFondo` automáticamente al entrar o salir de `EstadoPartida::EnCombate`.

```rust
use bevy::prelude::*;
use bevy::audio::{Volume, AudioSink};
use crate::battle_end_system::EstadoPartida;

/// Volumen normal durante la batalla (35%)
const VOLUMEN_MUSICA_COMBATE: f32 = 0.35;

/// Volumen atenuado durante el cartel de Victoria/Derrota y Tienda (8%)
const VOLUMEN_MUSICA_PAUSA: f32 = 0.08;

// ==========================================
// 1. ATENUAR MÚSICA AL TERMINAR LA BATALLA
// ==========================================

/// Sistema OnEnter(Victoria / Derrota): Reduce el volumen ambiental para destacar la fanfarria
pub fn atenuar_musica_fin_batalla(q_musica: Query<&AudioSink, With<MusicaFondo>>) {
    if let Ok(sink) = q_musica.single() {
        // Solo ajustamos si el usuario no tiene silenciado el audio con [M]
        if !sink.is_muted() {
            sink.set_volume(Volume::Linear(VOLUMEN_MUSICA_PAUSA));
            println!("🔉 Música ambiental atenuada para pantalla de resultado.");
        }
    }
}

// ==========================================
// 2. RESTAURAR VOLUMEN AL VOLVER AL COMBATE
// ==========================================

/// Sistema OnEnter(EnCombate): Devuelve la música al volumen normal de batalla
pub fn restaurar_musica_combate(q_musica: Query<&AudioSink, With<MusicaFondo>>) {
    if let Ok(sink) = q_musica.single() {
        if !sink.is_muted() {
            sink.set_volume(Volume::Linear(VOLUMEN_MUSICA_COMBATE));
            println!("🔊 Volumen de música de combate restaurado.");
        }
    }
}
```

---

## 🔌 2. Vincular las Transiciones a los Estados en `src/main.rs`

Registra `atenuar_musica_fin_batalla` y `restaurar_musica_combate` usando los disparadores de ciclo de vida **`OnEnter(...)`** en `src/main.rs`:

```rust
use crate::audio_system::{atenuar_musica_fin_batalla, restaurar_musica_combate};
use crate::battle_end_system::EstadoPartida;

// Dentro de App::new():
.add_systems(OnEnter(EstadoPartida::Victoria), atenuar_musica_fin_batalla)
.add_systems(OnEnter(EstadoPartida::Derrota), atenuar_musica_fin_batalla)
.add_systems(OnEnter(EstadoPartida::EnCombate), restaurar_musica_combate)
```

*(Nota: Como `EstadoPartida::EnCombate` es el estado por defecto al arrancar el juego, si prefieres evitar que `restaurar_musica_combate` se ejecute antes de que exista la entidad en `Startup`, puedes usar `OnExit(EstadoPartida::Victoria)` y `OnExit(EstadoPartida::Derrota)` en lugar de `OnEnter(EstadoPartida::EnCombate)`).*

---

## 🎮 3. Ejemplos Prácticos en Ejecución

* **Golpe Final y Fanfarria Limpia:** Asestas el último golpe al Caudillo Blindado. En el mismo instante en que `verificar_fin_batalla` cambia el estado a `EstadoPartida::Victoria`, `atenuar_musica_fin_batalla` baja la pista de fondo al **8 %** y suena `victoria.ogg` al **100 %**, logrando un acabado profesional sin saturación de audio.
* **Despliegue en el Nuevo Mapa:** Tras reclutar un Arquero Explorador en la tienda, pulsas **`Enter`**. Al salir de `EstadoPartida::Victoria`, `restaurar_musica_combate` devuelve el volumen al **35 %** justo cuando aparecen los nuevos hexágonos y tropas del Mapa Nivel 2.
* **Respeto por el Silencio Manual (`[M]`):** Si habías silenciado la música previamente con **`M`** (`sink.is_muted() == true`), ganar una batalla o pasar al siguiente mapa mantiene el silencio intacto sin reactivar el sonido por sorpresa.
