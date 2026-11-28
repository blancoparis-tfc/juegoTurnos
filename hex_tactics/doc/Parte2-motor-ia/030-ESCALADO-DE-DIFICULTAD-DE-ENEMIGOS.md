# 📈 ESCALADO DE DIFICULTAD DE ENEMIGOS EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Escalado Progresivo de Enemigos** en **Hex-Tactics**. A medida que el jugador gana batallas, recluta refuerzos y sube de nivel a sus veteranos, el juego incrementa dinámicamente tanto el **número de tropas enemigas** como sus **estadísticas base (Vida y Daño)** utilizando `campana.nivel_mapa_actual` como factor de progresión.

---

## 🧠 ¿Cómo equilibramos la dificultad de la campaña?

* **Progresión Dual (Cantidad + Calidad):**
  * **Cantidad de enemigos:** En el Mapa Nivel 1 aparecen **2 enemigos** básicos. A partir del Nivel 2 se incorpora un **Arquero Enemigo** a distancia, y desde el Nivel 3 aparece un **Comandante Orco** pesado, llegando hasta un máximo de **4 enemigos** en el tablero.
  * **Escalado de atributos:** Por cada nivel superado (`nivel_mapa_actual > 1`), los enemigos reciben un bono porcentual o fijo (`+15 PV` y `+3 Daño` por nivel) para compensar las mejoras de nivel (`+25 PV`, `+5 Daño`) de tus unidades veteranas.
* **Composición Táctica Variada:** Al mezclar enemigos cuerpo a cuerpo (`Rasgo::Infanteria`) con enemigos a distancia (`Rasgo::Distancia`), la IA puede aprovechar la cobertura de bosques y montañas y obligar al jugador a flanquear en lugar de esperar pasivamente.
* **Garantía de Zonas Seguras:** Todas las coordenadas donde aparecen los refuerzos enemigos se incluyen en `zonas_despliegue_seguras` dentro de `dibujar_tablero_inicial` para evitar que nazcan sobre agua infranqueable.

---

## 🛠️ 1. Generador de Oleadas Enemigas (`src/game_systems.rs`)

Añadiremos una función auxiliar `generar_oleada_enemiga` dentro de `src/game_systems.rs` y la llamaremos al final de `desplegar_desde_reserva` en lugar de crear un único enemigo fijo.

Añade este bloque en `src/game_systems.rs`:

```rust
use crate::combat_system::{PerfilCombate, Rasgo, Experiencia};

/// Despliega una oleada enemiga escalada según el nivel de mapa actual de la campaña
pub fn generar_oleada_enemiga(commands: &mut Commands, nivel_mapa: u32) {
    // Nivel de escalado (0 en el primer mapa, 1 en el segundo, etc.)
    let escalado = nivel_mapa.saturating_sub(1) as i32;
    let bono_vida = escalado * 15;
    let bono_dano = escalado * 3;

    // 1. Guerrero Orco Principal (Siempre presente en cualquier nivel)
    commands.spawn((
        Unidad,
        PosicionHex(HexCoord::new(2, -3)),
        Estadisticas {
            vida_actual: 85 + bono_vida,
            vida_maxima: 85 + bono_vida,
        },
        PuntosAccion { actuales: 2, maximos: 2 },
        PerfilCombate {
            bando_jugador: false,
            dano_base: 18 + bono_dano,
            defensa_base: 6 + escalado,
            rango_ataque: 1,
            iniciativa: 11,
            rasgos: vec![Rasgo::Infanteria],
        },
        Experiencia::default(),
    ));

    // 2. Explorador Trasgo (Siempre presente en cualquier nivel)
    commands.spawn((
        Unidad,
        PosicionHex(HexCoord::new(1, -3)),
        Estadisticas {
            vida_actual: 65 + bono_vida,
            vida_maxima: 65 + bono_vida,
        },
        PuntosAccion { actuales: 2, maximos: 2 },
        PerfilCombate {
            bando_jugador: false,
            dano_base: 16 + bono_dano,
            defensa_base: 4 + escalado,
            rango_ataque: 1,
            iniciativa: 16,
            rasgos: vec![Rasgo::Infanteria],
        },
        Experiencia::default(),
    ));

    // 3. Arquero Esqueleto (Se añade a partir del Mapa Nivel 2)
    if nivel_mapa >= 2 {
        commands.spawn((
            Unidad,
            PosicionHex(HexCoord::new(3, -3)),
            Estadisticas {
                vida_actual: 60 + bono_vida,
                vida_maxima: 60 + bono_vida,
            },
            PuntosAccion { actuales: 2, maximos: 2 },
            PerfilCombate {
                bando_jugador: false,
                dano_base: 17 + bono_dano,
                defensa_base: 3 + escalado,
                rango_ataque: 2, // Dispara a 2 hexágonos de distancia
                iniciativa: 14,
                rasgos: vec![Rasgo::Distancia],
            },
            Experiencia::default(),
        ));
    }

    // 4. Caudillo Blindado (Se añade a partir del Mapa Nivel 3)
    if nivel_mapa >= 3 {
        commands.spawn((
            Unidad,
            PosicionHex(HexCoord::new(0, -2)),
            Estadisticas {
                vida_actual: 110 + bono_vida,
                vida_maxima: 110 + bono_vida,
            },
            PuntosAccion { actuales: 2, maximos: 2 },
            PerfilCombate {
                bando_jugador: false,
                dano_base: 22 + bono_dano,
                defensa_base: 10 + escalado,
                rango_ataque: 1,
                iniciativa: 9,
                rasgos: vec![Rasgo::Infanteria],
            },
            Experiencia::default(),
        ));
    }

    println!(
        "👹 Oleada enemiga desplegada para Mapa Nivel {} (+{} PV / +{} Daño).",
        nivel_mapa, bono_vida, bono_dano
    );
}
```

---

## 🔌 2. Conectar al Despliegue y Zonas Seguras

Realiza estos dos ajustes rápidos para integrar el generador en el flujo de partida:

1. **En `desplegar_desde_reserva` (`src/game_systems.rs`):** Sustituye el `commands.spawn(...)` manual del enemigo por la llamada a la nueva función:
```rust
// Al final de desplegar_desde_reserva, tras desplegar a tus aliados:
generar_oleada_enemiga(&mut commands, campana.nivel_mapa_actual);
```

2. **En `dibujar_tablero_inicial` (`src/render_system.rs`):** Añade las coordenadas de los nuevos refuerzos enemigos (`(3, -3)` y `(0, -2)`) a `zonas_despliegue_seguras` para garantizar que siempre nazcan en `Llanura`:
```rust
let zonas_despliegue_seguras = vec![
    // Zonas Aliadas (hasta 5 tropas)
    HexCoord::new(-2, 3),
    HexCoord::new(-1, 3),
    HexCoord::new(0, 3),
    HexCoord::new(-3, 3),
    HexCoord::new(1, 2),
    // Zonas Enemigas (hasta 4 tropas)
    HexCoord::new(2, -3),
    HexCoord::new(1, -3),
    HexCoord::new(3, -3),
    HexCoord::new(0, -2),
];
```

---

## 🎮 3. Ejemplos Prácticos de Progresión por Niveles

| Nivel de Mapa | Enemigos Desplegados | Bono Estadísticas | Reto Táctico Principal |
| :--- | :--- | :--- | :--- |
| **Nivel 1** | 1 Guerrero Orco + 1 Explorador Trasgo | `+0 PV` / `+0 Daño` | Combate introductorio cuerpo a cuerpo ideal para aprender a flanquear y ganar los primeros 100 de Oro. |
| **Nivel 2** | Orco + Trasgo + **Arquero Esqueleto** | `+15 PV` / `+3 Daño` | Aparece fuego de cobertura enemigo a **2 hexágonos**. Aprovechar los bosques (`+5 Defensa`) o esperar la **Noche** (`rango_efectivo = 1`) se vuelve clave. |
| **Nivel 3+** | Orco + Trasgo + Arquero + **Caudillo Blindado** | `+30 PV` / `+6 Daño` | El Caudillo tiene `140 PV` y `12 Defensa`. Requiere coordinar el **Ataque Combinado** (Infantería + Distancia) para anular su armadura. |
