# 🔄 REINICIO AUTOMÁTICO DE MAPA AL PULSAR ENTER EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Transición y Regeneración de Batalla** en **Hex-Tactics**. Al pulsar **`Enter`** tras una victoria, el sistema limpia las entidades del tablero anterior (casillas, indicadores y supervivientes), reinicia el ciclo climático y de rondas, genera una nueva topografía procedural basada en el siguiente nivel de campaña y despliega de nuevo a tu ejército veterano junto a una nueva oleada enemiga.

---

## 🧠 ¿Por qué es necesario un reinicio limpio de entidades?

* **Evitar entidades duplicadas ("fantasmas"):** Si llamáramos a `dibujar_tablero_inicial` sin borrar primero los hexágonos de la batalla anterior, Bevy renderizaría dos mapas superpuestos en la misma posición `Z = 0.0`, provocando parpadeos visuales y consumo innecesario de memoria.
* **Sincronización con `DatosCampana`:** Antes de borrar a tus unidades supervivientes del tablero, debemos volcar su estado actual (nivel, experiencia y vida) en la reserva de `DatosCampana` o curarlas parcialmente para que no pierdan el progreso ganado durante el combate.
* **Ejecución encadenada con `.chain()`:** Al salir del estado `EstadoPartida::Victoria` (`OnExit`), ejecutamos en orden estricto:
  1. Limpieza total del tablero viejo.
  2. Generación del nuevo mapa procedural con la semilla del nuevo nivel.
  3. Despliegue de aliados y enemigos en sus posiciones iniciales.
  4. Recálculo de la `ColaIniciativa`.

---

## 🛠️ 1. Componente Marcador de Casillas (`src/render_system.rs`)

Para poder eliminar todas las losetas hexagonales del mapa anterior de un solo golpe sin tocar la cámara ni el HUD, añadimos un componente marcador `CasillaMapaVisual` al crear cada hexágono en `dibujar_tablero_inicial`:

```rust
/// Componente marcador para identificar los polígonos del tablero y poder limpiarlos entre mapas
#[derive(Component)]
pub struct CasillaMapaVisual;

// Dentro de dibujar_tablero_inicial, al hacer spawn de cada hexágono:
commands.spawn((
    CasillaMapaVisual, // <-- Marcador para limpieza entre batallas
    Mesh2d(hex_mesh.clone()),
    MeshMaterial2d(material),
    Transform::from_xyz(pixel.x, pixel.y, 0.0),
));
```

---

## ⚙️ 2. Sistema de Limpieza y Preparación (`src/battle_end_system.rs`)

Añade este sistema en `src/battle_end_system.rs`. Se encarga de vaciar el tablero, limpiar los indicadores activos, reiniciar el entorno a **Ronda 1 (Día / Despejado)** y dejar el terreno listo para el nuevo despliegue.

```rust
use crate::game_systems::{TableroTactico, ColaIniciativa, PosicionHex, Estadisticas};
use crate::render_system::{CasillaMapaVisual, IndicadorRango, IndicadorRuta};
use crate::environment_system::{EntornoBatalla, MomentoDia, ClimaActual};
use crate::combat_system::Experiencia;
use crate::save_system::UnidadGuardada;

/// Sistema OnExit(Victoria): Limpia el mapa anterior y prepara la campaña para el siguiente nivel
pub fn limpiar_y_preparar_siguiente_mapa(
    mut commands: Commands,
    q_casillas: Query<Entity, With<CasillaMapaVisual>>,
    q_unidades: Query<(Entity, &Estadisticas, &PerfilCombate, &Experiencia), With<Unidad>>,
    q_indicadores_rango: Query<Entity, With<IndicadorRango>>,
    q_indicadores_ruta: Query<Entity, With<IndicadorRuta>>,
    mut tablero: ResMut<TableroTactico>,
    mut cola: ResMut<ColaIniciativa>,
    mut entorno: ResMut<EntornoBatalla>,
    mut campana: ResMut<DatosCampana>,
) {
    // 1. Guardamos en la reserva el estado actualizado de los aliados que sobrevivieron
    // (les otorgamos una curación de descanso de +30 PV entre batallas)
    let mut nueva_reserva = Vec::new();
    let mut id_counter = 1;

    for (_, stats, perfil, xp) in q_unidades.iter() {
        if perfil.bando_jugador {
            let vida_tras_descanso = (stats.vida_actual + 30).min(stats.vida_maxima);
            nueva_reserva.push(UnidadGuardada {
                id: id_counter,
                nombre: format!("Veterano #{}", id_counter),
                vida_actual: vida_tras_descanso,
                vida_maxima: stats.vida_maxima,
                dano_base: perfil.dano_base,
                defensa_base: perfil.defensa_base,
                rango_ataque: perfil.rango_ataque,
                iniciativa: perfil.iniciativa,
                nivel: xp.nivel,
                xp_actual: xp.xp_actual,
                rasgos: perfil.rasgos.clone(),
            });
            id_counter += 1;
        }
    }

    if !nueva_reserva.is_empty() {
        campana.ejercito_reserva = nueva_reserva;
    }

    // 2. Eliminamos todas las entidades visuales y lógicas del combate anterior
    // Nota: en Bevy 0.20 despawn() elimina también las barras de vida hijas de cada unidad
    // (los hijos enlazados por Children se despawnan recursivamente con el padre)
    for ent in q_casillas.iter() {
        commands.entity(ent).despawn();
    }
    for (ent, _, _, _) in q_unidades.iter() {
        commands.entity(ent).despawn();
    }
    for ent in q_indicadores_rango.iter() {
        commands.entity(ent).despawn();
    }
    for ent in q_indicadores_ruta.iter() {
        commands.entity(ent).despawn();
    }

    // 3. Reiniciamos los recursos globales para la nueva batalla
    tablero.casillas.clear();
    cola.orden_unidades.clear();
    cola.indice_actual = 0;

    entorno.ronda_actual = 1;
    entorno.momento = MomentoDia::Dia;
    entorno.clima = ClimaActual::Despejado;

    println!(
        "🧹 Tablero limpiado. Preparando Mapa Nivel {} con {} veteranos descansados.",
        campana.nivel_mapa_actual,
        campana.ejercito_reserva.len()
    );
}
```

---

## 🔌 3. Encadenar la Transición en `src/main.rs`

En `src/main.rs`, configura `OnExit(EstadoPartida::Victoria)` usando **`.chain()`** para que Bevy ejecute los sistemas en secuencia exacta al pulsar **`Enter`**:

```rust
use crate::render_system::dibujar_tablero_inicial;
use crate::game_systems::{desplegar_desde_reserva, calcular_linea_de_tiempo};

// Dentro de App::new():
.add_systems(
    OnExit(EstadoPartida::Victoria),
    (
        limpiar_cartel_resultado,
        limpiar_y_preparar_siguiente_mapa,
        dibujar_tablero_inicial,      // Genera el nuevo mapa con semilla del Nivel + 1
        desplegar_desde_reserva,      // Coloca a tus veteranos y a la nueva oleada enemiga
        calcular_linea_de_tiempo,     // Ordena la iniciativa de los nuevos combatientes
    ).chain(),
)
```

*(Nota: Si también deseas generar enemigos más fuertes en niveles superiores, dentro de `desplegar_desde_reserva` puedes escalar sus estadísticas multiplicando `campana.nivel_mapa_actual` por un pequeño bono de vida y daño).*

---

## 🎮 4. Ejemplo Práctico de Ciclo Completo de Campaña

1. **Fin del Mapa 1:** Derrotas al último enemigo del mapa inicial (`semilla = 1042`). Aparece el cartel **`¡VICTORIA EN BATALLA!`**, recibes **`+100 Oro`** y `campana.nivel_mapa_actual` sube a **`2`**.
2. **Transición al Pulsar `Enter`:**
   * Tu Comandante, que acabó la batalla con `45/125 PV` y `Nivel 1`, recupera **`+30 PV`** de descanso (`75/125 PV`) y conserva su nivel y ataque mejorado.
   * Las 61 casillas del mapa anterior desaparecen instantáneamente.
   * `dibujar_tablero_inicial` calcula la nueva semilla (`(2 + 1) * 1042 = 3126`) y construye una isla hexagonal con ríos y cordilleras completamente distintas.
   * El HUD superior se reinicia a **`Ronda: 1 | Momento: Dia | Clima: Despejado`** mientras muestra tu nuevo saldo de oro acumulado listo para la segunda batalla.
