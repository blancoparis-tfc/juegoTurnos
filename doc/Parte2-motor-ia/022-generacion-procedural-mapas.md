# 🗺️ GENERACIÓN PROCEDURAL DE MAPAS HEXAGONALES EN BEVY (RUST): PROYECTO HEX-TACTICS

Este documento detalla la implementación del **Sistema de Generación Procedural de Mapas** en **Hex-Tactics**. Utiliza funciones matemáticas continuas basadas en semillas (*seeds*) para construir tableros hexagonales amplios (como **radio 4**, con **61 hexágonos**) que agrupan biomas de forma orgánica (**Llanura**, **Bosque**, **Montaña** y **Agua**), garantizando siempre zonas despejadas para el despliegue inicial de tropas.

---

## 🎯 ¿Por qué es clave la generación procedural en Hex-Tactics?

* **Rejugabilidad infinita:** Cada nueva batalla ofrece cuellos de botella, colinas estratégicas y coberturas de bosque distintas, obligando a adaptar tus tácticas de flanqueo y tiro a distancia.
* **Coherencia geográfica (Ondas continuas):** En lugar de asignar terrenos puramente al azar (lo que crearía un tablero caótico), combinamos funciones trigonométricas sobre los ejes hexagonales `q` y `r` para agrupar los bosques en arboledas, las montañas en cordilleras y el agua en lagos o ríos.
* **Garantía de jugabilidad (Zonas seguras):** El generador despeja automáticamente las casillas iniciales de despliegue (aliadas y enemigas) convirtiéndolas en `Llanura` para asegurar que ninguna unidad aparezca atrapada sobre agua infranqueable.

---

## 🛠️ 1. El Generador Procedural de Islas Hexagonales (`src/map_generator.rs`)

Crea el archivo `src/map_generator.rs`. Definiremos la función `generar_mapa_procedural` que recibe el radio del tablero, una semilla determinista (`u64`) y la lista de coordenadas seguras de despliegue.

```rust
use std::collections::HashMap;
use crate::hex_grid::{HexCoord, TipoTerreno};

/// Genera un tablero hexagonal de radio 'N' con biomas orgánicos basados en una semilla.
/// - radio = 3 -> 37 hexágonos
/// - radio = 4 -> 61 hexágonos
pub fn generar_mapa_procedural(
    radio: i32,
    semilla: u64,
    zonas_seguras: &[HexCoord],
) -> HashMap<HexCoord, TipoTerreno> {
    let mut casillas = HashMap::new();
    let centro = HexCoord::new(0, 0);

    // 1. Obtenemos todas las coordenadas dentro del radio hexagonal
    let mut todas_coords = centro.obtener_casillas_en_rango(radio as u32);
    todas_coords.push(centro);

    // Convertimos la semilla en desplazamientos de fase para variar el mapa
    let fase_x = (semilla % 1000) as f32 * 0.13;
    let fase_y = ((semilla / 1000) % 1000) as f32 * 0.17;

    for coord in todas_coords {
        // 2. Si es una casilla de despliegue de tropas, garantizamos Llanura transitable
        if zonas_seguras.contains(&coord) {
            casillas.insert(coord, TipoTerreno::Llanura);
            continue;
        }

        // 3. Calculamos un valor continuo de "altura/bioma" entre -1.0 y 1.0
        // Combinamos ondas sinusoidales en los ejes Q y R para formar grupos naturales
        let qf = coord.q as f32;
        let rf = coord.r as f32;

        let onda_1 = ((qf * 0.65 + fase_x).sin() + (rf * 0.65 + fase_y).cos()) * 0.5;
        let onda_2 = (((qf + rf) * 0.45 - fase_x).cos()) * 0.35;
        let valor_bioma = onda_1 + onda_2;

        // 4. Traducimos el valor numérico a un TipoTerreno táctico
        let terreno = if valor_bioma < -0.52 {
            TipoTerreno::Agua       // Lagos o ríos infranqueables (barreras tácticas)
        } else if valor_bioma < 0.15 {
            TipoTerreno::Llanura    // Terreno abierto rápido (1 PA)
        } else if valor_bioma < 0.55 {
            TipoTerreno::Bosque     // Cobertura defensiva (+5 Defensa, 2 PA)
        } else {
            TipoTerreno::Montana    // Posición elevada/fortificada (+8 Defensa, 2 PA)
        };

        casillas.insert(coord, terreno);
    }

    println!(
        "🗺️ Mapa procedural generado (Radio: {}, Semilla: {}, Total casillas: {})",
        radio,
        semilla,
        casillas.len()
    );

    casillas
}
```

---

## 🎨 2. Conectar el Generador al Dibujo del Tablero (`src/render_system.rs`)

Actualiza `dibujar_tablero_inicial` en `src/render_system.rs` para llamar a `generar_mapa_procedural` y asignar un color visual distinto a cada bioma (**Verde claro** para Llanura, **Verde oscuro** para Bosque, **Gris piedra** para Montaña y **Azul profundo** para Agua).

```rust
use crate::map_generator::generar_mapa_procedural;
use crate::hex_grid::TipoTerreno;

pub fn dibujar_tablero_inicial(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut tablero: ResMut<TableroTactico>,
    campana: Res<crate::save_system::DatosCampana>,
) {
    // Definimos las casillas donde aparecerán aliados y enemigos para que nunca sean Agua
    let zonas_despliegue_seguras = vec![
        HexCoord::new(-2, 3),  // Despliegue Aliado 1
        HexCoord::new(-1, 3),  // Despliegue Aliado 2
        HexCoord::new(0, 3),   // Despliegue Aliado 3
        HexCoord::new(2, -3),  // Despliegue Enemigo 1
        HexCoord::new(1, -3),  // Despliegue Enemigo 2
    ];

    // Usamos el nivel de mapa de la campaña como semilla (ej. Nivel 1 -> Semilla 1042)
    let semilla_mapa = (campana.nivel_mapa_actual as u64 + 1) * 1042;
    tablero.casillas = generar_mapa_procedural(4, semilla_mapa, &zonas_despliegue_seguras);

    // Preparamos la malla hexagonal y los colores por bioma
    let hex_mesh = meshes.add(RegularPolygon::new(RADIO_HEXAGONO * 0.95, 6));
    let mat_llanura = materials.add(Color::srgb(0.45, 0.68, 0.35)); // Verde hierba
    let mat_bosque  = materials.add(Color::srgb(0.18, 0.42, 0.22)); // Verde bosque profundo
    let mat_montana = materials.add(Color::srgb(0.52, 0.50, 0.48)); // Gris roca
    let mat_agua    = materials.add(Color::srgb(0.18, 0.45, 0.78)); // Azul río/lago

    for (coord, terreno) in tablero.casillas.iter() {
        let pixel = coord.a_pixel(RADIO_HEXAGONO);
        let material = match terreno {
            TipoTerreno::Llanura => mat_llanura.clone(),
            TipoTerreno::Bosque  => mat_bosque.clone(),
            TipoTerreno::Montana => mat_montana.clone(),
            TipoTerreno::Agua    => mat_agua.clone(),
        };

        commands.spawn((
            Mesh2d(hex_mesh.clone()),
            MeshMaterial2d(material),
            Transform::from_xyz(pixel.x, pixel.y, 0.0),
        ));
    }
}
```

*(Nota: Recuerda declarar `mod map_generator;` en `src/main.rs` y actualizar las coordenadas iniciales de despliegue en `desplegar_desde_reserva` y `configurar_escena` a `(-2, 3)` y `(2, -3)` para que ambos bandos inicien en extremos opuestos del tablero de radio 4).*

---

## 🎮 3. Ejemplos Prácticos en Ejecución

* **Cuellos de Botella Naturales:** Al generar un tablero de **61 casillas (`radio = 4`)**, las casillas azules de `TipoTerreno::Agua` forman pequeños lagos o meandros en el centro del mapa. Tanto tú como la IA verán cómo los puntos verdes de la **Previsualización A\*** bordean el agua formando puentes naturales ideales para defender con Infantería Pesada.
* **Fortalezas en Montaña y Emboscadas en Bosque:** Si avanzas a tu Arquero hasta un hexágono gris de `TipoTerreno::Montana`, recibirá **`+8 Defensa`** automática contra disparos enemigos. Si el enemigo se esconde en un hexágono verde oscuro de `TipoTerreno::Bosque` (`+5 Defensa`), podrás usar dos unidades con distinto rasgo para flanquearlo y anular su cobertura.
* **Nuevos Mapas al Avanzar de Nivel:** Como la semilla depende de `campana.nivel_mapa_actual`, al superar una batalla e incrementar el nivel de mapa en el archivo `.ron`, la siguiente partida generará una topografía completamente nueva de forma determinista.
