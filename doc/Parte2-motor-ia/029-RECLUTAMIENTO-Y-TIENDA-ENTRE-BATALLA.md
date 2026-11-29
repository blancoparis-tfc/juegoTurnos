# 🛒 RECLUTAMIENTO Y TIENDA ENTRE BATALLAS EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Reclutamiento y Tienda de Campaña** en **Hex-Tactics**. Aprovecha el estado **`EstadoPartida::Victoria`** (justo antes de pulsar `Enter` para saltar al siguiente mapa) para que el jugador pueda invertir el oro acumulado en contratar refuerzos especializados o curar a sus veteranos heridos.

---

## 🧠 ¿Cómo funciona la economía y el reclutamiento en el proyecto?

* **Integración en la Pantalla de Victoria:** Cuando ganas un combate, el juego entra en `EstadoPartida::Victoria`. En lugar de crear una pantalla aparte compleja, mostramos las opciones de compra directamente en el banner de victoria y escuchamos las teclas **`[1]`**, **`[2]`** y **`[3]`** mientras ese estado está activo.
* **Límite de Escuadrón (`MAX_UNIDADES_EJERCITO = 5`):** Para evitar que el mapa se sature y asegurar que todas las tropas quepan en las zonas de despliegue seguro (`zonas_despliegue_seguras`), limitamos el ejército activo a un máximo de **5 unidades**.
* **Sincronización Inmediata con la Reserva:** Al comprar una unidad, se descuenta el coste de `TesoreriaJugador`, se añade una nueva `UnidadGuardada` a `campana.ejercito_reserva` y se actualiza el guardado `.ron` para que el nuevo recluta aparezca desplegado al pulsar **`Enter`**.

---

## 🛠️ 1. Catálogo de Reclutas y Lógica de Compra (`src/shop_system.rs`)

Crea un nuevo archivo `src/shop_system.rs`. Definiremos las tres opciones disponibles en la tienda de campaña:
1. **`[1]` Soldado de Línea (`60 Oro`):** Infantería equilibrada con buena vida y defensa (`Rasgo::Infanteria`).
2. **`[2]` Arquero Explorador (`80 Oro`):** Unidad de ataque a distancia ideal para flanquear (`Rasgo::Distancia`, `rango_ataque: 2`).
3. **`[3]` Raciones Médicas de Campaña (`40 Oro`):** Cura **`+40 PV`** extra a todos los supervivientes de la reserva antes del siguiente despliegue.

```rust
use bevy::prelude::*;
use crate::game_systems::{TesoreriaJugador, Estadisticas, Unidad};
use crate::combat_system::{PerfilCombate, Rasgo};
use crate::save_system::{DatosCampana, UnidadGuardada, EventoGuardarCampana};

/// Número máximo de tropas permitidas en el ejército del jugador
const MAX_UNIDADES_EJERCITO: usize = 5;

/// Sistema Update (activo solo en EstadoPartida::Victoria): Gestiona compras con teclas 1, 2 y 3
pub fn procesar_tienda_victoria(
    teclado: Res<ButtonInput<KeyCode>>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    mut campana: ResMut<DatosCampana>,
    mut q_supervivientes: Query<(&mut Estadisticas, &PerfilCombate), With<Unidad>>,
    mut ev_guardar: MessageWriter<EventoGuardarCampana>,
) {
    // Contamos cuántos aliados siguen vivos actualmente en el tablero
    let aliados_actuales = q_supervivientes
        .iter()
        .filter(|(_, perfil)| perfil.bando_jugador)
        .count();

    // ------------------------------------------
    // OPCIÓN: CONTRATAR SOLDADO DE LÍNEA (60 Oro)
    // ------------------------------------------
    if teclado.just_pressed(KeyCode::Digit1) {
        let coste = 60;
        if aliados_actuales + campana.ejercito_reserva.len() >= MAX_UNIDADES_EJERCITO {
            println!("🚫 Ejército completo (máximo {} unidades).", MAX_UNIDADES_EJERCITO);
            return;
        }
        if tesoreria.dinero >= coste {
            tesoreria.dinero -= coste;
            let nuevo_id = (campana.ejercito_reserva.len() + 10) as u32;

            campana.ejercito_reserva.push(UnidadGuardada {
                id: nuevo_id,
                nombre: "Soldado Recluta".to_string(),
                vida_actual: 90,
                vida_maxima: 90,
                dano_base: 22,
                defensa_base: 8,
                rango_ataque: 1,
                iniciativa: 12,
                nivel: 0,
                xp_actual: 0,
                rasgos: vec![Rasgo::Infanteria],
            });

            println!("🛡️ ¡Soldado de Línea reclutado por {} Oro! (Oro restante: {})", coste, tesoreria.dinero);
            ev_guardar.write(EventoGuardarCampana);
        } else {
            println!("🚫 Oro insuficiente (necesitas {} Oro, tienes {}).", coste, tesoreria.dinero);
        }
    }

    // ------------------------------------------
    // OPCIÓN: CONTRATAR ARQUERO EXPLORADOR (80 Oro)
    // ------------------------------------------
    if teclado.just_pressed(KeyCode::Digit2) {
        let coste = 80;
        if aliados_actuales + campana.ejercito_reserva.len() >= MAX_UNIDADES_EJERCITO {
            println!("🚫 Ejército completo (máximo {} unidades).", MAX_UNIDADES_EJERCITO);
            return;
        }
        if tesoreria.dinero >= coste {
            tesoreria.dinero -= coste;
            let nuevo_id = (campana.ejercito_reserva.len() + 20) as u32;

            campana.ejercito_reserva.push(UnidadGuardada {
                id: nuevo_id,
                nombre: "Arquero Recluta".to_string(),
                vida_actual: 70,
                vida_maxima: 70,
                dano_base: 20,
                defensa_base: 4,
                rango_ataque: 2,
                iniciativa: 15,
                nivel: 0,
                xp_actual: 0,
                rasgos: vec![Rasgo::Distancia],
            });

            println!("🏹 ¡Arquero Explorador reclutado por {} Oro! (Oro restante: {})", coste, tesoreria.dinero);
            ev_guardar.write(EventoGuardarCampana);
        } else {
            println!("🚫 Oro insuficiente (necesitas {} Oro, tienes {}).", coste, tesoreria.dinero);
        }
    }

    // ------------------------------------------
    // OPCIÓN: CURACIÓN DE CAMPAÑA +40 PV (40 Oro)
    // ------------------------------------------
    if teclado.just_pressed(KeyCode::Digit3) {
        let coste = 40;
        if tesoreria.dinero >= coste {
            tesoreria.dinero -= coste;

            // Curamos tanto a los supervivientes en tablero como a los ya guardados en reserva
            for (mut stats, perfil) in q_supervivientes.iter_mut() {
                if perfil.bando_jugador {
                    stats.vida_actual = (stats.vida_actual + 40).min(stats.vida_maxima);
                }
            }
            for unidad in campana.ejercito_reserva.iter_mut() {
                unidad.vida_actual = (unidad.vida_actual + 40).min(unidad.vida_maxima);
            }

            println!("⚕️ ¡Raciones médicas aplicadas! Todas tus tropas recuperan +40 PV.");
            ev_guardar.write(EventoGuardarCampana);
        } else {
            println!("🚫 Oro insuficiente (necesitas {} Oro, tienes {}).", coste, tesoreria.dinero);
        }
    }
}
```

---

## 🖼️ 2. Actualizar el Cartel de Victoria y Despliegue (`src/battle_end_system.rs`)

Para que los nuevos reclutas comprados en `campana.ejercito_reserva` no se sobrescriban al pulsar **`Enter`**, ajusta dos detalles:

1. **En `mostrar_cartel_resultado` (`src/battle_end_system.rs`):** Actualiza el texto de subtítulo de `EstadoPartida::Victoria` para mostrar el menú de la tienda:
```rust
EstadoPartida::Victoria => (
    "¡VICTORIA EN BATALLA! (+100 Oro)",
    "TIENDA DE CAMPAÑA:\n\
    [1] Reclutar Soldado (60 Oro)   |   [2] Reclutar Arquero (80 Oro)\n\
    [3] Curar Ejército +40 PV (40 Oro)\n\n\
    Pulsa [ENTER] para desplegar en el siguiente mapa",
    Color::srgb(1.0, 0.85, 0.25),
    Color::srgba(0.06, 0.16, 0.10, 0.92),
),
```

2. **En `limpiar_y_preparar_siguiente_mapa` (`src/battle_end_system.rs`):** Añade los supervivientes del tablero **delante** de los nuevos reclutas en lugar de reemplazar todo el vector `campana.ejercito_reserva`:
```rust
// Conservamos los reclutas recién comprados y les anteponemos los supervivientes curados
let mut reclutas_comprados = std::mem::take(&mut campana.ejercito_reserva);
nueva_reserva.append(&mut reclutas_comprados);
campana.ejercito_reserva = nueva_reserva;
```

---

## 🔌 3. Registrar el Módulo en `src/main.rs`

Declara el módulo `shop_system` en `src/main.rs` y activa `procesar_tienda_victoria` exclusivamente durante `EstadoPartida::Victoria`:

```rust
mod shop_system;
use shop_system::*;

// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    // ... tus sistemas existentes ...
    procesar_tienda_victoria.run_if(in_state(EstadoPartida::Victoria)),
))
```

*(Recuerda añadir también dos coordenadas extra en `zonas_despliegue_seguras` dentro de `dibujar_tablero_inicial`, por ejemplo `HexCoord::new(-3, 3)` y `HexCoord::new(1, 2)`, para que hasta 5 aliados tengan espacio garantizado).*

---

## 🎮 4. Ejemplos Prácticos en Campaña

* **Reconstruir Bajas tras un Combate Duro:** Pierdes a tu Soldado Aliado durante la primera batalla, pero ganas la partida y cobras `+100 Oro` (llegando a `150 Oro` en total). En el cartel de Victoria pulsas **`[2]`** (`-80 Oro`) para contratar un **Arquero Explorador** y luego **`[3]`** (`-40 Oro`) para curar a tu Comandante herido. Al pulsar **`Enter`**, ambos aparecen desplegados en el Mapa Nivel 2 con la salud al máximo.
* **Sinergia de Flanqueo Comprada:** Si solo tenías unidades cuerpo a cuerpo (`Infanteria`), reclutar un `Arquero` (`Distancia`) te permite activar el **bono de Ataque Combinado** en el siguiente mapa rodeando a los enemigos con dos rasgos distintos.
* **Control de Presupuesto en Vivo:** Cada vez que pulsas `1`, `2` o `3`, la barra dorada del HUD superior (`Oro: ...`) actualiza instantáneamente el saldo restante gracias a `tesoreria.is_changed()`.
