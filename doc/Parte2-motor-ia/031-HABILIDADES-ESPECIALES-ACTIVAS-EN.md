# ⚡ HABILIDADES ESPECIALES ACTIVAS EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Habilidades Especiales Activas** en **Hex-Tactics**. Añade profundidad táctica al turno del jugador permitiendo activar poderes únicos mediante la tecla **`H`** según el rasgo principal de la unidad activa (**Infantería** o **Distancia**), consumiendo **Puntos de Acción (PA)** y reutilizando el sistema de efectos visuales flotantes (`EventoTextoFlotante`).

---

## 🧠 ¿Cómo funcionan las habilidades tácticas por clase?

* **Activación Directa con Tecla `H`:** Durante el turno de una unidad del jugador (`bando_jugador == true`), pulsar **`H`** ejecuta su habilidad especial si dispone de al menos **`2 PA`** (requiere el turno completo para evitar abusos tras moverse).
* **Especialización por Rasgo (`Rasgo`):**
  * **Infantería — *Grito de Guerra / Vendaje de Campo*:** Restaura **`+25 PV`** a la propia unidad y a cualquier aliado adyacente (`distancia == 1`), fomentando las formaciones compactas en primera línea.
  * **Distancia — *Flecha Perforante*:** Dispara un proyectil de alta precisión al enemigo más cercano dentro de su `rango_efectivo`, infligiendo **`dano_base + 12`** e ignorando por completo la defensa del terreno y armadura.
* **Retroalimentación Visual Inmediata:** Cada uso emite un `EventoTextoFlotante` con color distintivo (**Verde esmeralda** para curación, **Cian eléctrico** para disparo perforante) sobre las casillas afectadas.

---

## 🛠️ 1. El Módulo de Habilidades Activas (`src/skills_system.rs`)

Crea un nuevo archivo `src/skills_system.rs` con el componente opcional `HabilidadActiva` (o deducción directa por `Rasgo`) y el sistema `procesar_habilidad_especial`.

```rust
use bevy::prelude::*;
use crate::hex_grid::HexCoord;
use crate::game_systems::{
    PosicionHex, Estadisticas, PuntosAccion, ColaIniciativa, Unidad,
};
use crate::combat_system::{PerfilCombate, Rasgo};
use crate::environment_system::EntornoBatalla;
use crate::vfx_system::EventoTextoFlotante;

/// Coste estándar en Puntos de Acción para activar una habilidad especial
const COSTE_PA_HABILIDAD: u32 = 2;

/// Sistema Update: Ejecuta la habilidad especial de la unidad activa al pulsar la tecla [H]
pub fn procesar_habilidad_especial(
    teclado: Res<ButtonInput<KeyCode>>,
    cola: Res<ColaIniciativa>,
    entorno: Res<EntornoBatalla>,
    mut q_unidades: Query<(
        Entity,
        &PosicionHex,
        &mut Estadisticas,
        &mut PuntosAccion,
        &PerfilCombate,
    ), With<Unidad>>,
    mut ev_vfx: MessageWriter<EventoTextoFlotante>,
) {
    // Solo actuamos en el fotograma exacto en que se pulsa la tecla H
    if !teclado.just_pressed(KeyCode::KeyH) {
        return;
    }

    if cola.orden_unidades.is_empty() {
        return;
    }

    let entidad_activa = cola.orden_unidades[cola.indice_actual];

    // 1. Leemos los datos de la unidad que tiene el turno
    let (pos_activa, pa_actuales, es_jugador, es_distancia, dano_base, rango_base) = {
        let Ok((_, pos, _, pa, perfil)) = q_unidades.get(entidad_activa) else {
            return;
        };
        (
            pos.0,
            pa.actuales,
            perfil.bando_jugador,
            perfil.rasgos.contains(&Rasgo::Distancia),
            perfil.dano_base,
            perfil.rango_ataque,
        )
    };

    // Solo el jugador humano activa habilidades con el teclado
    if !es_jugador {
        return;
    }

    // Verificamos si tiene suficiente energía (2 PA)
    if pa_actuales < COSTE_PA_HABILIDAD {
        println!(
            "🚫 Necesitas {} PA para usar tu habilidad especial (tienes {} PA).",
            COSTE_PA_HABILIDAD, pa_actuales
        );
        ev_vfx.write(EventoTextoFlotante {
            coord: pos_activa,
            mensaje: "¡Sin PA suficientes!".to_string(),
            color: Color::srgb(0.95, 0.65, 0.2),
        });
        return;
    }

    // ==========================================
    // RAMA A: DISTANCIA -> FLECHA PERFORANTE
    // ==========================================
    if es_distancia {
        let rango_efectivo = entorno.calcular_rango_efectivo(rango_base);

        // Buscamos al enemigo vivo más cercano dentro del alcance efectivo
        let mut objetivo_encontrado: Option<(Entity, HexCoord, i32)> = None;

        for (ent, pos, stats, _, perfil) in q_unidades.iter() {
            if !perfil.bando_jugador && stats.vida_actual > 0 {
                let dist = pos_activa.distancia_a(&pos.0);
                if dist <= rango_efectivo {
                    if objetivo_encontrado.map_or(true, |(_, _, menor_vida)| stats.vida_actual < menor_vida) {
                        objetivo_encontrado = Some((ent, pos.0, stats.vida_actual));
                    }
                }
            }
        }

        let Some((ent_objetivo, pos_obj, _)) = objetivo_encontrado else {
            println!("🚫 Ningún enemigo a tiro para Flecha Perforante (Rango: {}).", rango_efectivo);
            ev_vfx.write(EventoTextoFlotante {
                coord: pos_activa,
                mensaje: "Sin objetivo a tiro".to_string(),
                color: Color::srgb(0.95, 0.65, 0.2),
            });
            return;
        };

        // Descontamos los 2 PA de la unidad activa
        if let Ok((_, _, _, mut pa, _)) = q_unidades.get_mut(entidad_activa) {
            pa.actuales -= COSTE_PA_HABILIDAD;
        }

        // Aplicamos daño puro perforante (ignora defensa y terreno)
        let dano_perforante = dano_base + 12;
        if let Ok((_, _, mut stats_obj, _, _)) = q_unidades.get_mut(ent_objetivo) {
            stats_obj.vida_actual = (stats_obj.vida_actual - dano_perforante).max(0);
        }

        println!(
            "🏹⚡ ¡FLECHA PERFORANTE! Inflige {} de daño puro en {:?}.",
            dano_perforante, pos_obj
        );

        ev_vfx.write(EventoTextoFlotante {
            coord: pos_obj,
            mensaje: format!("-{} ¡PERFORANTE!", dano_perforante),
            color: Color::srgb(0.2, 0.9, 1.0), // Cian eléctrico
        });
    }
    // ==========================================
    // RAMA B: INFANTERÍA -> VENDAJE DE CAMPO EN ÁREA
    // ==========================================
    else {
        // Descontamos los 2 PA de la unidad activa
        if let Ok((_, _, _, mut pa, _)) = q_unidades.get_mut(entidad_activa) {
            pa.actuales -= COSTE_PA_HABILIDAD;
        }

        let curacion = 25;
        let mut aliados_curados = 0;

        // Curamos a la propia unidad (distancia 0) y a cualquier aliado adyacente (distancia 1)
        for (_, pos, mut stats, _, perfil) in q_unidades.iter_mut() {
            if perfil.bando_jugador && pos_activa.distancia_a(&pos.0) <= 1 {
                let vida_antes = stats.vida_actual;
                stats.vida_actual = (stats.vida_actual + curacion).min(stats.vida_maxima);
                let recuperado = stats.vida_actual - vida_antes;

                if recuperado > 0 {
                    aliados_curados += 1;
                    ev_vfx.write(EventoTextoFlotante {
                        coord: pos.0,
                        mensaje: format!("+{} PV", recuperado),
                        color: Color::srgb(0.25, 0.95, 0.45), // Verde curación
                    });
                }
            }
        }

        println!(
            "⚕️🛡️ ¡VENDAJE DE CAMPO! {} unidad(es) aliada(s) restauraron hasta +{} PV.",
            aliados_curados, curacion
        );
    }
}
```

---

## 🔌 2. Registrar el Módulo en `src/main.rs`

Declara `skills_system` en `src/main.rs` y activa `procesar_habilidad_especial` exclusivamente durante `EstadoPartida::EnCombate`:

```rust
mod skills_system;
use skills_system::*;

// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    (
        detectar_clic_tablero,
        detectar_input_fin_turno,
        gestionar_avance_turno,
        sistema_movimiento_tactico,
        procesar_combate,
        procesar_turno_ia,
        procesar_habilidad_especial, // <-- Habilidad activa con tecla [H]
    ).run_if(in_state(EstadoPartida::EnCombate)),
))
```

*(Nota: Recuerda que `gestionar_bajas` en `src/combat_system.rs` revisa en cada fotograma si alguna unidad tiene `vida_actual <= 0`, por lo que si `Flecha Perforante` deja a un enemigo a `0 PV`, cobrarás los `+50 XP` y se activará `verificar_fin_batalla` automáticamente).*

---

## 🎮 3. Ejemplos Prácticos en Combate

* **Romper la Armadura de un Caudillo en Montaña:** En el Mapa Nivel 3, el **Caudillo Blindado** (`12 Defensa`) se atrinchera en una casilla gris de `Montana` (`+8 Defensa`, sumando `20 Defensa` total). Un disparo normal de tu Arquero apenas le haría `20 - 20 = 0` de daño. Sin moverse, pulsas **`H`** para lanzar **Flecha Perforante**: ignoras los `20` puntos de defensa, infliges **`32` de daño puro** en cian brillante y rematas al jefe sin recibir contraataque.
* **Sostener la Primera Línea tras un Contraataque:** Tu Comandante y tu Soldado Aliado están adyacentes (`distancia == 1`) en el centro del mapa, ambos con la barra de vida en amarillo (`55/100 PV`). En el turno de tu Comandante pulsas **`H`**: ambos recuperan **`+25 PV`** (`80/100 PV`), sus barras de vida vuelven a **verde** simultáneamente y aparecen dos textos flotantes `+25 PV` sobre sus cabezas.
* **Control de Energía (`2 PA`):** Si mueves a tu unidad 1 casilla (`1 PA` restante) y luego pulsas **`H`**, el sistema bloquea la habilidad y muestra el aviso flotante naranja **`¡Sin PA suficientes!`**, obligándote a decidir entre reposicionarte o usar tu poder especial.
