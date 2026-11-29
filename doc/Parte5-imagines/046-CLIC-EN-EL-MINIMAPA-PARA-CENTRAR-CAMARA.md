# 🎯 CLIC EN EL MINIMAPA PARA CENTRAR CÁMARA EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de la **Navegación Rápida por Minimapa (*Minimap Camera Jump*)** en **Hex-Tactics**. Permite al jugador hacer clic izquierdo (o mantener pulsado y arrastrar) sobre cualquier punto del `ContenedorMinimapa` para proyectar esa posición en miniatura a coordenadas reales del tablero (`RADIO_HEXAGONO = 40.0`) y centrar la cámara principal al instante, bloqueando al mismo tiempo que ese clic dispare movimientos de tropas por error.

> **⚠️ Nota de deprecación (Bevy 0.20.1 — revisión de sintaxis 2026-11-29):** `Interaction` es en 0.20.1 un alias **deprecado** (`bevy::ui::DeprecatedInteraction`): este código compila y funciona, pero emite aviso de deprecación. El reemplazo moderno es el *picking* de `bevy::picking` — mensajes `PointerClick`/`PointerOver` (léelos con `MessageReader`) y los widgets `Button` con los componentes de estado de `bevy::ui::interaction_states` (`Pressed`, `Hover`). `RelativeCursorPosition` **sí sigue vigente** en 0.20.1 (mismo campo `normalized`). Migrar este paso a picking queda aplazado (plan 018, P23).

---

## 🧠 ¿Cómo funciona la conversión matemática y el bloqueo de clics?

1. **Interacción Nativa de Bevy UI (`Interaction` + `RelativeCursorPosition`):**
   * Al añadir los componentes `Interaction::default()` y `RelativeCursorPosition::default()` al `ContenedorMinimapa`, Bevy calcula automáticamente dónde está el ratón dentro del cuadro del minimapa en coordenadas normalizadas **`[-0.5, +0.5]`** (`(0.0, 0.0)` es el centro exacto del minimapa).
2. **Proporción Directa al Mundo Real (`RADIO_HEXAGONO / ESCALA_MINIMAPA`):**
   * En `minimap_system.rs`, el tablero se redujo usando `ESCALA_MINIMAPA = 7.5` frente al radio real `RADIO_HEXAGONO = 40.0` (un factor de escala de `40.0 / 7.5 = 5.333`).
   * Multiplicando el desplazamiento en píxeles respecto al centro del minimapa (`offset_mm`) por esa relación, obtenemos la coordenada exacta `(x, y)` del mundo 2D a la que debe saltar `Camera2d` (recordando invertir el eje `Y`, ya que en UI crece hacia abajo y en el mundo 2D crece hacia arriba).
3. **Evitar Clics Fantasma en el Tablero (`clic_consumido_por_ui`):**
   * Cuando el cursor está sobre el minimapa (`*interaccion != Interaction::None`), el sistema de detección de clics del tablero (`detectar_clic_tablero`) ignora el clic para que la unidad activa no camine hacia un hexágono situado debajo de la interfaz.

---

## 🛠️ 1. Habilitar Interacción y Salto de Cámara (`src/minimap_system.rs`)

Actualiza `construir_minimapa_ui` para incluir `Interaction` y `RelativeCursorPosition`, y añade el sistema `procesar_clic_minimapa` en `src/minimap_system.rs`:

```rust
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use crate::render_system::RADIO_HEXAGONO;

/// Constantes compartidas con la construcción del minimapa
const ESCALA_MINIMAPA: f32 = 7.5;
const TAMANO_CONTENEDOR_MINIMAPA: f32 = 156.0;

// ==========================================
// 1. AÑADIR INTERACCIÓN AL CONTENEDOR (STARTUP)
// ==========================================

// Dentro de construir_minimapa_ui, añade Interaction y RelativeCursorPosition al spawn del panel:
/*
commands.spawn((
    ContenedorMinimapa,
    Interaction::default(),              // <-- Detecta Hover y Pressed del ratón
    RelativeCursorPosition::default(),   // <-- Calcula posición normalizada [-0.5, 0.5]
    Node { ... },
    ...
))
*/

// ==========================================
// 2. SISTEMA DE NAVEGACIÓN POR CLIC (UPDATE)
// ==========================================

/// Sistema Update: Centra la cámara principal donde el jugador haga clic o arrastre en el minimapa
pub fn procesar_clic_minimapa(
    q_minimapa: Query<(&Interaction, &RelativeCursorPosition), With<ContenedorMinimapa>>,
    mut q_camara: Query<&mut Transform, With<Camera2d>>,
) {
    let Ok((interaccion, cursor_relativo)) = q_minimapa.single() else {
        return;
    };

    // Solo movemos la cámara mientras se mantiene pulsado el botón sobre el minimapa
    if *interaccion != Interaction::Pressed {
        return;
    }

    // `normalized` devuelve Some(Vec2) con valores entre (-0.5, -0.5) arriba-izq y (0.5, 0.5) abajo-der
    let Some(pos_norm) = cursor_relativo.normalized else {
        return;
    };

    // Convertimos de espacio normalizado [-0.5, 0.5] a píxeles dentro del minimapa
    let offset_mm_x = pos_norm.x * TAMANO_CONTENEDOR_MINIMAPA;
    let offset_mm_y = -pos_norm.y * TAMANO_CONTENEDOR_MINIMAPA; // Invertimos Y (UI abajo -> Mundo arriba)

    // Escalamos desde el tamaño del minimapa (7.5) al tamaño real del tablero (40.0)
    let factor_escala = RADIO_HEXAGONO / ESCALA_MINIMAPA;
    let mundo_x = offset_mm_x * factor_escala;
    let mundo_y = offset_mm_y * factor_escala;

    if let Ok(mut transform_camara) = q_camara.single_mut() {
        transform_camara.translation.x = mundo_x;
        transform_camara.translation.y = mundo_y;
    }
}
```

---

## 🔌 2. Proteger los Clics del Tablero y Registrar en `src/main.rs`

### A) Evitar mover unidades al hacer clic en el minimapa (`src/game_systems.rs`)
En la cabecera de `detectar_clic_tablero`, añade una consulta rápida a `q_minimapa: Query<&Interaction, With<ContenedorMinimapa>>` y sal del sistema si el cursor está tocando el minimapa:

```rust
use crate::minimap_system::ContenedorMinimapa;

// Al inicio de detectar_clic_tablero:
if let Ok(interaccion_mm) = q_minimapa.single() {
    if *interaccion_mm != Interaction::None {
        return; // El cursor está sobre el minimapa; no procesamos movimiento/ataque en el tablero
    }
}
```

### B) Registrar el sistema en `src/main.rs`
```rust
use crate::minimap_system::procesar_clic_minimapa;

// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    procesar_clic_minimapa,
    // ... resto de sistemas ...
))
```

---

## 🎮 3. Ejemplos Prácticos en Partida

* **Salto Instantáneo a un Contacto Enemigo:** Mientras gestionas tus tropas en la zona sur del tablero, aparece un **punto rojo** en la esquina superior izquierda del minimapa. Haces **clic izquierdo** directamente sobre ese punto rojo y la cámara principal salta al instante hacia el norte, revelando al **Arquero Esqueleto** apostado en la montaña sin tener que mantener pulsada la tecla `W` durante varios segundos.
* **Paneo Continuo Arrastrando el Ratón:** Como el sistema comprueba `*interaccion == Interaction::Pressed` en cada fotograma, puedes mantener pulsado el clic izquierdo sobre el minimapa y arrastrar el cursor suavemente para inspeccionar todo el perímetro del mapa como si fuera un radar táctico.
* **Seguridad de Ordenes (`Interaction::None`):** Si tu Comandante tiene suficiente alcance para caminar hasta la casilla que queda visualmente debajo del minimapa, hacer clic en el radar mueve **solo la cámara** y nunca gasta tus Puntos de Acción por accidente.
