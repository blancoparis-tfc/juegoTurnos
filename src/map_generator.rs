use crate::hex_grid::{HexCoord, TipoTerreno};
use bevy::platform::collections::HashMap;

/// Generar un tablero hexagonal de radio 'N' con biomas orgánicos basados en una semilla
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

    // Convertimos la semilla en desplazamientos de fase para variar en el mapa
    let fase_x = (semilla % 1000) as f32 * 0.13;
    let fase_y = ((semilla / 1000) % 1000) as f32 * 0.17;

    for coord in todas_coords {
        // 2. Si es una casilla de despliegue de tropas, garantizamos llanura transitable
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
            TipoTerreno::Agua // Lagos o ríos infranqueables (barreras tácticas)
        } else if valor_bioma < 0.15 {
            TipoTerreno::Llanura // Terreno abierto rápido (1 PA)
        } else if valor_bioma < 0.55 {
            TipoTerreno::Bosque // Cobertura defensiva (+5 Defensa, 2 PA)
        } else {
            TipoTerreno::Montana // Posición elevada/fortificada (+8 Defensa, 2 PA)
        };
        casillas.insert(coord, terreno);
    }
    tracing::info!(
        "🗺️ Mapa procedural generado (Radio: {}, Semilla: {}, Total casillas: {})",
        radio,
        semilla,
        casillas.len()
    );
    casillas
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Las 9 zonas de despliegue seguras del GDD 01 (aliadas y enemigas),
    /// forzadas a Llanura pase lo que pase la onda.
    const ZONAS_GDD: [(i32, i32); 9] = [
        (-2, 3),
        (-1, 3),
        (0, 3),
        (-3, 3),
        (1, 2),
        (2, -3),
        (1, -3),
        (3, -3),
        (0, -2),
    ];

    fn zonas_gdd() -> Vec<HexCoord> {
        ZONAS_GDD.iter().map(|&(q, r)| HexCoord::new(q, r)).collect()
    }

    fn reparte(mapa: &HashMap<HexCoord, TipoTerreno>) -> (u32, u32, u32, u32) {
        let mut llanura = 0;
        let mut bosque = 0;
        let mut montana = 0;
        let mut agua = 0;
        for terreno in mapa.values() {
            match terreno {
                TipoTerreno::Llanura => llanura += 1,
                TipoTerreno::Bosque => bosque += 1,
                TipoTerreno::Montana => montana += 1,
                TipoTerreno::Agua => agua += 1,
                other => panic!("termino fuera del tablero procedural: {other:?}"),
            }
        }
        (llanura, bosque, montana, agua)
    }

    #[test]
    fn el_mismo_genera_el_mismo_mapa() {
        let zonas = zonas_gdd();
        let a = generar_mapa_procedural(4, 1042, &zonas);
        let b = generar_mapa_procedural(4, 1042, &zonas);
        assert_eq!(a, b, "la generacion debe ser determinista por semilla");
    }

    #[test]
    fn semillas_distintas_generan_mapas_distintos() {
        let zonas = zonas_gdd();
        let a = generar_mapa_procedural(4, 1042, &zonas);
        let b = generar_mapa_procedural(4, 3126, &zonas);
        assert_ne!(a, b, "la semilla debe desplazar las fases y cambiar el mapa");
    }

    #[test]
    fn las_zonas_seguras_siempre_tienen_llanura() {
        let zonas = zonas_gdd();
        // Semilla 0 para forzar el peor caso: las fases caen en ceros y la onda
        // pintaria cualquier cosa menos Llanura en varios hexes.
        let mapa = generar_mapa_procedural(4, 0, &zonas);
        for coord in &zonas {
            assert_eq!(
                mapa.get(coord),
                Some(&TipoTerreno::Llanura),
                "la zona segura ({coord:?}) debe quedar transitable"
            );
        }
    }

    #[test]
    fn radio_cuatro_tiene_61_casillas_y_radio_tres_37() {
        let zonas = zonas_gdd();
        assert_eq!(generar_mapa_procedural(4, 1042, &zonas).len(), 61);
        assert_eq!(generar_mapa_procedural(3, 1042, &zonas).len(), 37);
    }

    #[test]
    fn el_mapa_de_nivel_uno_reparte_los_biomas_del_gdd() {
        // Cifras del mapa procedural de nivel 1 (semilla 1042) del GDD 01:
        // 21 Llanura / 21 Bosque / 13 Montana / 6 Agua = 61.
        let mapa = generar_mapa_procedural(4, 1042, &zonas_gdd());
        assert_eq!(
            reparte(&mapa),
            (21, 21, 13, 6),
            "el reparto debe cuadrar con el mapa procedural del GDD 01"
        );
    }
}
