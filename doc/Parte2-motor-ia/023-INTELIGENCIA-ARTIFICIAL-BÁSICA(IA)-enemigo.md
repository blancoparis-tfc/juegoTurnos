# 🤖 INTELIGENCIA ARTIFICIAL BÁSICA (IA ENEMIGA) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación de la **Inteligencia Artificial Básica (IA Enemiga)** en **Hex-Tactics**. Automatiza los turnos de las unidades contrarias (`bando_jugador == false`) para que evalúen el campo de batalla, utilicen el motor **A\*** para rodear obstáculos y ataquen a tus tropas de forma autónoma sin intervención del jugador.

---

## 🧠 ¿Cómo piensa y actúa la IA en cada turno?

* **Pausa Visual (Temporizador de Reflexión):** Si la IA ejecutara todas sus acciones en un solo fotograma (0.016 segundos), el jugador no percibiría qué ocurrió. Añadimos un temporizador de `0.6 segundos` entre acciones para observar cómo avanza, dispara y cede el turno.
* **Prioridad 1 — Atacar si hay objetivo a tiro:** Comprueba si algún aliado está dentro de su `rango_efectivo` (respetando la noche o la niebla). Si hay varios objetivos, elige al que tenga **menos puntos de vida** para intentar rematarlo.
* **Prioridad 2 — Avanzar con A\* hacia la mejor posición:** Si no tiene a nadie a tiro, localiza al aliado más cercano, evalúa los hexágonos libres alrededor de él y traza la ruta **A\*** más barata rodeando bosques y lagos. Avanza tantos pasos de esa ruta como le permitan sus **Puntos de Acción (PA)**.
* **Prioridad 3 — Fin de turno automático:** Cuando agota sus PA o no puede realizar más acciones útiles, emite `EventoFinTurno` para pasar el control a la siguiente unidad de la `ColaIniciativa`.

---

## 🛠️ 1. El Módulo de Inteligencia Artificial (`src/ai_system.rs`)

Crea un nuevo archivo `src/ai_system.rs` con el recurso `TemporizadorIA` y el sistema principal `procesar_turno_ia`.

```rust
use bevy::prelude::*;
use std::collections::HashSet;
use crate::hex_grid::HexCoord;
use crate::game_systems::{
    PosicionHex, Estadisticas, PuntosAccion, ColaIniciativa,
    TableroTactico, Unidad, EventoFinTurno,
};
use crate::combat_system::{PerfilCombate, EventoAtaque};
use crate::environment_system::EntornoBatalla;
use crate::pathfinding_system::{calcular_ruta_hexagonal, obtener_coste_movimiento};

// ==========================================
// 1. RECURSO DE RITMO VISUAL DE LA IA
// ==========================================

#[derive(Resource)]
pub struct TemporizadorIA(pub Timer);

impl Default for TemporizadorIA {
    fn default() -> Self {
        // Pausa de 0.6 segundos entre cada acción de la IA para que sea legible
        Self(Timer::from_seconds(0.6, TimerMode::Repeating))
    }
}

// ==========================================
// 2. SISTEMA PRINCIPAL DE DECISIÓN DE LA IA
// ==========================================

/// Sistema Update: Controla automáticamente a las unidades con bando_jugador == false
pub fn procesar_turno_ia(
    time: Res<Time>,
    mut temporizador: ResMut<TemporizadorIA>,
    cola: Res<ColaIniciativa>,
    tablero: Res<TableroTactico>,
    entorno: Res<EntornoBatalla>,
    mut q_unidades: Query<(
        Entity,
        &mut PosicionHex,
        &Estadisticas,
        &mut PuntosAccion,
        &PerfilCombate,
    ), With<Unidad>>,
    mut ev_ataque: MessageWriter<EventoAtaque>,
    mut ev_fin_turno: MessageWriter<EventoFinTurno>,
) {
    if cola.orden_unidades.is_empty() {
        return;
    }

    let entidad_activa = cola.orden_unidades[cola.indice_actual];

    // 1. Verificamos si la unidad activa pertenece a la IA (bando_jugador == false)
    let (pos_ia, pa_actuales, rango_base, bando_ia) = {
        let Ok((_, pos, _, pa, perfil)) = q_unidades.get(entidad_activa) else { return; };
        if perfil.bando_jugador {
            // Es turno del jugador humano; reiniciamos el reloj para el próximo enemigo
            temporizador.0.reset();
            return;
        }
        (pos.0, pa.actuales, perfil.rango_ataque, perfil.bando_jugador)
    };

    // 2. Esperamos a que cumpla el temporizador visual antes de ejecutar la siguiente acción
    temporizador.0.tick(time.delta());
    if !temporizador.0.just_finished() {
        return;
    }

    // Si ya no tiene Puntos de Acción, termina su turno inmediatamente
    if pa_actuales == 0 {
        println!("🤖 IA finaliza su turno (0 PA).");
        ev_fin_turno.write(EventoFinTurno);
        return;
    }

    // 3. Recopilamos información de todas las unidades en el mapa
    let mut aliados_jugador: Vec<(Entity, HexCoord, i32)> = Vec::new();
    let mut casillas_ocupadas: HashSet<HexCoord> = HashSet::new();

    for (ent, pos, stats, _, perfil) in q_unidades.iter() {
        if ent != entidad_activa {
            casillas_ocupadas.insert(pos.0);
        }
        if perfil.bando_jugador != bando_ia {
            aliados_jugador.push((ent, pos.0, stats.vida_actual));
        }
    }

    // Si no quedan objetivos vivos, pasamos turno
    if aliados_jugador.is_empty() {
        ev_fin_turno.write(EventoFinTurno);
        return;
    }

    let rango_efectivo = entorno.calcular_rango_efectivo(rango_base);

    // ==========================================
    // PRIORIDAD 1: ATACAR SI HAY OBJETIVO EN RANGO
    // ==========================================
    let objetivo_a_tiro = aliados_jugador
        .iter()
        .filter(|(_, pos_obj, _)| pos_ia.distancia_a(pos_obj) <= rango_efectivo)
        .min_by_key(|(_, _, vida)| *vida);

    if let Some(&(ent_objetivo, pos_obj, _)) = objetivo_a_tiro {
        if let Ok((_, _, _, mut pa, _)) = q_unidades.get_mut(entidad_activa) {
            pa.actuales -= 1;
            println!(
                "🤖⚔️ ¡IA ataca al objetivo {:?} en {:?}! (PA restantes: {})",
                ent_objetivo, pos_obj, pa.actuales
            );
            ev_ataque.write(EventoAtaque {
                atacante: entidad_activa,
                defensor: ent_objetivo,
                es_contraataque: false,
            });
        }
        return;
    }

    // ==========================================
    // PRIORIDAD 2: MOVERSE CON A* HACIA EL OBJETIVO
    // ==========================================
    let Some(&(_, pos_objetivo_cercano, _)) = aliados_jugador
        .iter()
        .min_by_key(|(_, pos_obj, _)| pos_ia.distancia_a(pos_obj))
    else {
        ev_fin_turno.write(EventoFinTurno);
        return;
    };

    let mut mejor_ruta: Option<(Vec<HexCoord>, u32)> = None;

    for vecino_obj in pos_objetivo_cercano.obtener_todos_los_vecinos() {
        if let Some((ruta, coste)) = calcular_ruta_hexagonal(
            pos_ia,
            vecino_obj,
            &tablero,
            &entorno,
            &casillas_ocupadas,
        ) {
            if mejor_ruta.as_ref().map_or(true, |(_, mejor_coste)| coste < *mejor_coste) {
                mejor_ruta = Some((ruta, coste));
            }
        }
    }

    // Avanzamos paso a paso por la ruta calculada mientras nos alcancen los PA
    if let Some((ruta, _)) = mejor_ruta {
        let mut pasos_dados = 0;

        for paso in ruta.iter().skip(1) {
            let Some(&terreno) = tablero.casillas.get(paso) else { break; };
            let Some(coste_paso) = obtener_coste_movimiento(terreno, entorno.clima) else { break; };

            if let Ok((_, mut pos, _, mut pa, _)) = q_unidades.get_mut(entidad_activa) {
                if pa.actuales >= coste_paso {
                    pa.actuales -= coste_paso;
                    pos.0 = *paso;
                    pasos_dados += 1;
                } else {
                    break;
                }
            }
        }

        if pasos_dados > 0 {
            println!("🤖🏃 IA avanza {} paso(s) hacia el objetivo usando A*.", pasos_dados);
            return;
        }
    }

    // ==========================================
    // PRIORIDAD 3: SIN ACCIONES POSIBLES -> FIN TURNO
    // ==========================================
    println!("🤖 IA no puede avanzar ni atacar. Pasando turno.");
    ev_fin_turno.write(EventoFinTurno);
}
```

---

## 🔌 2. Registrar el Módulo en `src/main.rs`

Añade el módulo `ai_system`, inicializa `TemporizadorIA` y registra `procesar_turno_ia` en `src/main.rs`:

```rust
mod ai_system;
use ai_system::*;

// Dentro de App::new():
.init_resource::<TemporizadorIA>()

// Dentro de .add_systems(Update, (...)):
.add_systems(Update, (
    // ... tus sistemas existentes ...
    procesar_turno_ia,
))
```

---

## 🗺️ 3. Ejemplos Prácticos en Mapas Procedurales

Así interactúa la IA con el tablero procedural de **61 hexágonos (`radio = 4`)**:

```text
   [Orco IA (2, -3)]  --->  (Llanura)  --->  [Lago de Agua (0, 0)] (Bloqueado)

          |                                         |
          v  (Desvío automático A*)                 v
      (Bosque)  --->  (Llanura)  --->  [Comandante (-2, 3)]
```

* **Navegación alrededor de Lagos y Ríos:** El Orco enemigo aparece en `(2, -3)` y tu Comandante en `(-2, 3)`. Al encontrar un lago de `TipoTerreno::Agua` en el centro, la IA ejecuta `calcular_ruta_hexagonal`, rodea el agua por la orilla de `Llanura` y avanza **2 casillas** (`2 PA`).
* **Emboscada y Disparo Inteligente:** Si un **Arquero Enemigo (`rango_ataque: 2`)** avanza 1 paso (`1 PA`) y queda a **2 casillas** de tu tropa, en el siguiente pulso de `0.6s` activa la **Prioridad 1** y gasta su segundo PA para disparar desde lejos.
* **Adaptación Nocturna:** Al llegar la **Noche** en la Ronda 4, el Arquero Enemigo detecta que su `rango_efectivo` bajó a `1`, dejando de disparar a distancia para acercarse cuerpo a cuerpo con **A\***.
