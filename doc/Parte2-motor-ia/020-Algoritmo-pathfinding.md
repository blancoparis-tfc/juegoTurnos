# 🧭 ALGORITMO DE PATHFINDING (A*) EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Navegación Inteligente (A\*)** en **Hex-Tactics** utilizando el crate `pathfinding`. Permite que las unidades calculen rutas óptimas de varios pasos rodeando obstáculos, respetando la ocupación de otras tropas y adaptándose dinámicamente al coste de movimiento según el tipo de terreno y el clima actual.

---

## 🎯 ¿Para qué usamos A* en Hex-Tactics?

1. **Movimiento fluido de varios pasos:** Permite al jugador hacer clic directamente en un hexágono lejano y que la unidad calcule automáticamente el camino óptimo según sus **Puntos de Acción (PA)** disponibles.
2. **Esquivar obstáculos y tropas:** El algoritmo detecta qué casillas están bloqueadas por agua profunda o unidades aliadas/enemigas, rodeándolas sin quedarse atascado.
3. **Respetar el coste del terreno y el clima:** No cuesta lo mismo caminar por una llanura despejada (`coste 1`) que atravesar un bosque denso (`coste 2`) o embarrado bajo la lluvia (`coste 3`). A\* calcula la ruta más económica en energía, no solo la más corta en línea recta.
4. **Base para la Inteligencia Artificial (IA):** Cuando llegue el turno de los enemigos, usarán este mismo motor A\* para acercarse a tus tropas rodeando muros y bosques.

---

## 📦 1. Requisitos en `Cargo.toml` y `HexCoord` (`src/hex_grid.rs`)

Verifica que la librería `pathfinding` esté incluida en tu `Cargo.toml`:

```toml
[dependencies]
pathfinding = "4.17.0"
```

Además, el algoritmo A\* guarda coordenadas en tablas hash internas para recordar las casillas visitadas. Asegúrate de que `HexCoord` en `src/hex_grid.rs` derive `Hash` y `Eq`:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HexCoord {
    pub q: i32,
    pub r: i32,
    pub s: i32,
}
```

---

## 🛠️ 2. El Motor de Búsqueda A* (`src/pathfinding_system.rs`)

Crea el archivo `src/pathfinding_system.rs`. Definimos el coste de movimiento de cada terreno (incluyendo la penalización por barro cuando llueve) y la función `calcular_ruta_hexagonal` que ejecuta `pathfinding::prelude::astar`.

```rust
use std::collections::HashSet;
use pathfinding::prelude::astar;
use crate::hex_grid::{HexCoord, TipoTerreno};
use crate::game_systems::TableroTactico;
use crate::environment_system::{EntornoBatalla, ClimaActual};

/// Devuelve el coste en Puntos de Acción (PA) de entrar en una casilla.
/// Devuelve None si el terreno es totalmente infranqueable.
pub fn obtener_coste_movimiento(terreno: TipoTerreno, clima: ClimaActual) -> Option<u32> {
    match terreno {
        TipoTerreno::Llanura => Some(1), // Terreno rápido: 1 PA
        TipoTerreno::Bosque => {
            // En lluvia el bosque se embarra y cuesta 3 PA; despejado cuesta 2 PA
            if clima == ClimaActual::Lluvia { Some(3) } else { Some(2) }
        }
        TipoTerreno::Montana => Some(2), // Escalar colina cuesta 2 PA
        TipoTerreno::Agua => None,       // Agua profunda infranqueable
    }
}

/// Calcula la ruta óptima desde 'inicio' hasta 'destino' usando A*.
/// Devuelve Some((lista_pasos, coste_total_pa)) o None si no hay camino posible.
pub fn calcular_ruta_hexagonal(
    inicio: HexCoord,
    destino: HexCoord,
    tablero: &TableroTactico,
    entorno: &EntornoBatalla,
    casillas_ocupadas: &HashSet<HexCoord>,
) -> Option<(Vec<HexCoord>, u32)> {
    // Si el destino está fuera del mapa o ocupado por otra unidad, abortamos rápido
    if !tablero.casillas.contains_key(&destino) || casillas_ocupadas.contains(&destino) {
        return None;
    }

    astar(
        &inicio,
        // 1. Función de vecinos: devuelve (vecino_valido, coste_de_entrar)

        |&actual| {
            actual
                .obtener_todos_los_vecinos()
                .into_iter()
                .filter_map(|vecino| {
                    // Descartamos casillas fuera del tablero
                    let terreno = tablero.casillas.get(&vecino)?;
                    // Descartamos casillas ocupadas por otras tropas
                    if casillas_ocupadas.contains(&vecino) {
                        return None;
                    }
                    // Obtenemos el coste según terreno y clima (si es None, es infranqueable)
                    let coste = obtener_coste_movimiento(*terreno, entorno.clima)?;
                    Some((vecino, coste))
                })
                .collect::<Vec<(HexCoord, u32)>>()
        },
        // 2. Heurística: distancia hexagonal mínima estimada hasta la meta

        |&actual| actual.distancia_a(&destino),
        // 3. Condición de éxito: hemos llegado al hexágono destino

        |&actual| actual == destino,
    )
}
```

---

## 🖱️ 3. Conectar A* al Movimiento con el Ratón (`src/game_systems.rs`)

Actualiza la **Rama B (Casilla vacía)** dentro de `sistema_movimiento_tactico` en `src/game_systems.rs` para calcular la ruta completa con A\* y verificar si los **Puntos de Acción (`pa.actuales`)** alcanzan para completar el desplazamiento.

```rust
use std::collections::HashSet;
use crate::pathfinding_system::calcular_ruta_hexagonal;

            // CASO B: Casilla vacía -> Calculamos ruta óptima con Pathfinding A*
            None => {
                // Recopilamos todas las casillas ocupadas por otras unidades como obstáculos
                let mut ocupadas = HashSet::new();
                for (ent, pos, _, _) in query_unidades.iter() {
                    if ent != entidad_activa {
                        ocupadas.insert(pos.0);
                    }
                }

                // Ejecutamos A*
                match calcular_ruta_hexagonal(origen, evento.destino, &tablero, &entorno, &ocupadas) {
                    Some((ruta, coste_pa)) => {
                        if let Ok((_, mut posicion, mut pa, _)) = query_unidades.get_mut(entidad_activa) {
                            if pa.actuales >= coste_pa {
                                posicion.0 = evento.destino;
                                pa.actuales -= coste_pa;
                                println!(
                                    "🧭 Ruta A* ejecutada ({} pasos): {:?} | Coste: {} PA | Restantes: {}",
                                    ruta.len() - 1, ruta, coste_pa, pa.actuales
                                );
                            } else {
                                println!(
                                    "🚫 Ruta válida ({} PA necesarios), pero solo tienes {} PA.",
                                    coste_pa, pa.actuales
                                );
                            }
                        }
                    }
                    None => {
                        println!("⛔ No existe ningún camino posible hacia {:?}", evento.destino);
                    }
                }
            }
```

*(Recuerda declarar `mod pathfinding_system;` en tu archivo `src/main.rs`).*

---

## 🎮 4. Ejemplos Prácticos de Navegación A*

* **Desplazamiento de 2 casillas en Llanura:** Tu Comandante tiene **`2 PA`** en `(0, 1)`. Haces clic directamente a 2 casillas de distancia en `(2, 0)`. A\* encuentra el camino de 2 pasos (`coste = 2 PA`), descuenta los 2 PA de golpe y traslada la ficha hasta `(2, 0)` en un solo clic.
* **Rodeo de Obstáculos:** Si un Soldado Aliado está bloqueando el camino directo entre el Comandante y la meta, A\* detecta su posición en el `HashSet` de `ocupadas` y desvía la ruta por el hexágono lateral libre automáticamente.
* **Impacto del Clima y Terreno:** Si intentas cruzar una casilla de `Bosque` durante una tormenta (`ClimaActual::Lluvia`), `obtener_coste_movimiento` devuelve **`3 PA`**. Como la unidad solo dispone de `2 PA` máximos, el sistema te avisa de que no tienes energía suficiente o busca un desvío más largo por `Llanura` (`1 + 1 = 2 PA`) para llegar sin quedarse atascada en el barro.
