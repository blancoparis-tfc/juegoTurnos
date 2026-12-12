use crate::environment_system::{ClimaActual, EntornoBatalla};
use crate::game_systems::TableroTactico;
use crate::hex_grid::{HexCoord, TipoTerreno};
use pathfinding::prelude::astar;
use std::collections::HashSet;

/// Devuelve el coste enPunto de Accion (PA) de entrar en una casilla.
/// Devuelve None si el terreno es totalmente infranqueable.
pub fn obtener_coste_movimiento(terreno: TipoTerreno, clima: ClimaActual) -> Option<u32> {
    match terreno {
        TipoTerreno::Llanura => Some(1), // Terreno rápido: 1 PA
        TipoTerreno::Casa => Some(1),
        TipoTerreno::Bosque => {
            // En lluvia el bosque se embarra y cuesta 3 PA; despejado cuesta 2 PA
            if clima == ClimaActual::Lluvia {
                Some(3)
            } else {
                Some(2)
            }
        }
        TipoTerreno::Montana => Some(2), // Escalar colina cuesta 2 PA
        TipoTerreno::Agua => None,       // Agua profunda infraqueable
    }
}

/// Calcula la ruta óptima desde 'inicio' hasta 'destino usando A*.
/// Devuelve Some ((lista_pasos, coste_total_pa)) o None si no hay camino posible.

pub fn calcular_ruta_hexagonal(
    inicio: HexCoord,
    destino: HexCoord,
    tablero: &TableroTactico,
    entorno: &EntornoBatalla,
    casillas_ocupadas: &HashSet<HexCoord>,
) -> Option<(Vec<HexCoord>, u32)> {
    // Si el destino está fueradel mapa o ocupado por otra unidad, abortamos rapido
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
                    // OBtenemos el coste según terreno y clima ( si es None, es infranqueable)
                    let coste = obtener_coste_movimiento(*terreno, entorno.clima)?;
                    Some((vecino, coste))
                })
                .collect::<Vec<(HexCoord, u32)>>()
        },
        // 2. Heurística: distancia hexagonal minima estimada hasta la meta
        |&actual| actual.distancia_a(&destino),
        // 3. Condición de éxito: hemos llegado al hexágono destino
        |&actual| actual == destino,
    )
}

#[cfg(test)]
mod tests {
    // Batería de tests de las dos funciones públicas del módulo (plan 072).
    // Documentada bloque a bloque en doc/tests/bateria-tests-pathfinding-system.md.
    //
    // Como hex_grid::tests, NO hace falta App de Bevy: TableroTactico y
    // EntornoBatalla se montan a mano (Default + campos pub) y astar solo
    // exige HexCoord: Eq + Hash + Clone (deriva los tres).
    use super::*;
    use crate::environment_system::{ClimaActual, EntornoBatalla};
    use crate::game_systems::TableroTactico;
    use crate::hex_grid::TipoTerreno;
    // El `casillas` de TableroTactico usa el HashMap de bevy_platform (ver
    // game_systems.rs:5), no el de std: aquí se usa el mismo en todo el módulo.
    use bevy::platform::collections::HashMap;
    use std::collections::HashSet;

    /// Atajo para construir coordenadas: HexCoord::new calcula s = -(q + r).
    fn h(q: i32, r: i32) -> HexCoord {
        HexCoord::new(q, r)
    }

    /// Tablero solo con las casillas listadas; el resto no existe (fuera del mapa).
    fn tablero(desde: &[(HexCoord, TipoTerreno)]) -> TableroTactico {
        TableroTactico {
            casillas: desde.iter().map(|&(c, t)| (c, t)).collect(),
        }
    }

    /// Disco cúbico de radio N alrededor del origen con todo el mismo terreno
    /// (1 + 3N(N+1) casillas: radio 2 → 19 casillas).
    fn disco(radio: u32, terreno: TipoTerreno) -> TableroTactico {
        let origen = h(0, 0);
        let mut casillas = HashMap::new();
        for q in -(radio as i32)..=(radio as i32) {
            for r in -(radio as i32)..=(radio as i32) {
                let c = h(q, r);
                if c.distancia_a(&origen) <= radio {
                    casillas.insert(c, terreno);
                }
            }
        }
        TableroTactico { casillas }
    }

    /// Entorno con el clima indicado (ronda 1 y día: irrelevantes para moverse).
    fn entorno(clima: ClimaActual) -> EntornoBatalla {
        EntornoBatalla {
            clima,
            ..EntornoBatalla::default()
        }
    }

    /// Conjunto de casillas ocupadas a partir de una lista de coordenadas.
    fn ocupadas(coords: &[HexCoord]) -> HashSet<HexCoord> {
        coords.iter().copied().collect()
    }

    /// Escenario mixto compartido por los bloques 3 y 4: disco de radio 2 con
    /// un lago (Agua), un bosque, una montaña, una casa y dos casillas ocupadas.
    fn tablero_mixto() -> (TableroTactico, EntornoBatalla, HashSet<HexCoord>) {
        let mut t = disco(2, TipoTerreno::Llanura);
        t.casillas.insert(h(1, 0), TipoTerreno::Agua); // lago que tapa el este
        t.casillas.insert(h(0, 1), TipoTerreno::Bosque);
        t.casillas.insert(h(-1, 1), TipoTerreno::Montana);
        t.casillas.insert(h(2, -2), TipoTerreno::Casa);
        let ocup = ocupadas(&[h(0, -1), h(-2, 0)]);
        (t, entorno(ClimaActual::Despejado), ocup)
    }

    /// Pares (inicio, destino) para los tests de barrido: los cinco primeros
    /// tienen ruta en el tablero mixto; los dos últimos fallan a propósito
    /// (destino = lago y destino ocupado) para verificar también el acuerdo en None.
    fn pares() -> [(HexCoord, HexCoord); 7] {
        [
            (h(2, 0), h(-2, 1)),  // rodeo largo del lago
            (h(0, 0), h(1, -2)),  // evita la ocupada (0,-1)
            (h(0, 2), h(0, -2)),  // cruza el disco de arriba abajo
            (h(-1, 1), h(2, -1)), // arranca en montaña (su coste no se paga)
            (h(1, 1), h(-1, -1)), // bosque y montaña en medio
            (h(0, 0), h(1, 0)),   // destino = lago → None
            (h(0, 0), h(0, -1)),  // destino ocupado → None
        ]
    }

    /// Oráculo independiente para el test de optimalidad: Dijkstra denso con
    /// barrido lineal del mínimo (el tablero es pequeño; no exige Ord en
    /// HexCoord). No comparte código con `astar` salvo la tabla de costes y
    /// los vecinos.
    fn coste_optimo(
        inicio: HexCoord,
        destino: HexCoord,
        tablero: &TableroTactico,
        entorno: &EntornoBatalla,
        ocupadas: &HashSet<HexCoord>,
    ) -> Option<u32> {
        let mut dist: HashMap<HexCoord, u32> = HashMap::new();
        let mut hecho: HashSet<HexCoord> = HashSet::new();
        dist.insert(inicio, 0);
        loop {
            // El nodo sin procesar de menor coste conocido (o no hay más).
            let mut mejor: Option<(HexCoord, u32)> = None;
            for (&c, &d) in &dist {
                if hecho.contains(&c) {
                    continue;
                }
                if mejor.map_or(true, |(_, m)| d < m) {
                    mejor = Some((c, d));
                }
            }
            let Some((actual, _)) = mejor else {
                return dist.get(&destino).copied(); // destino inalcanzable
            };
            hecho.insert(actual);
            if actual == destino {
                return dist.get(&destino).copied();
            }
            let base = dist[&actual];
            for vecino in actual.obtener_todos_los_vecinos() {
                let Some(&terreno) = tablero.casillas.get(&vecino) else {
                    continue; // fuera del tablero
                };
                if ocupadas.contains(&vecino) {
                    continue; // pisa a otra unidad
                }
                let Some(coste) = obtener_coste_movimiento(terreno, entorno.clima) else {
                    continue; // infranqueable (agua)
                };
                let nueva = base + coste;
                if nueva < *dist.get(&vecino).unwrap_or(&u32::MAX) {
                    dist.insert(vecino, nueva);
                }
            }
        }
    }

    // ------------------------------------------------------------------
    // Bloque 1 — Tabla de costes (obtener_coste_movimiento)
    // ------------------------------------------------------------------

    #[test]
    fn coste_llanura_es_uno_en_todo_clima() {
        for clima in [
            ClimaActual::Despejado,
            ClimaActual::Lluvia,
            ClimaActual::Niebla,
        ] {
            assert_eq!(
                obtener_coste_movimiento(TipoTerreno::Llanura, clima),
                Some(1),
                "la llanura debería costar 1 PA también con {clima:?}"
            );
        }
    }

    #[test]
    fn coste_casa_es_uno_en_todo_clima() {
        for clima in [
            ClimaActual::Despejado,
            ClimaActual::Lluvia,
            ClimaActual::Niebla,
        ] {
            assert_eq!(
                obtener_coste_movimiento(TipoTerreno::Casa, clima),
                Some(1),
                "la casa debería costar 1 PA también con {clima:?}"
            );
        }
    }

    #[test]
    fn coste_bosque_sin_lluvia_es_dos() {
        // La niebla NO embarra el bosque: solo la lluvia cambia su coste.
        assert_eq!(
            obtener_coste_movimiento(TipoTerreno::Bosque, ClimaActual::Despejado),
            Some(2)
        );
        assert_eq!(
            obtener_coste_movimiento(TipoTerreno::Bosque, ClimaActual::Niebla),
            Some(2),
            "con niebla el bosque sigue costando 2 PA"
        );
    }

    #[test]
    fn coste_bosque_bajo_lluvia_es_tres() {
        // El único terreno cuyo coste depende del clima: 2 → 3 PA bajo la lluvia.
        assert_eq!(
            obtener_coste_movimiento(TipoTerreno::Bosque, ClimaActual::Lluvia),
            Some(3),
            "el bosque embarrado cuesta 3 PA"
        );
    }

    #[test]
    fn coste_montana_es_dos_en_todo_clima() {
        for clima in [
            ClimaActual::Despejado,
            ClimaActual::Lluvia,
            ClimaActual::Niebla,
        ] {
            assert_eq!(
                obtener_coste_movimiento(TipoTerreno::Montana, clima),
                Some(2),
                "escalar montaña cuesta 2 PA también con {clima:?}"
            );
        }
    }

    #[test]
    fn coste_agua_es_infranqueable() {
        for clima in [
            ClimaActual::Despejado,
            ClimaActual::Lluvia,
            ClimaActual::Niebla,
        ] {
            assert_eq!(
                obtener_coste_movimiento(TipoTerreno::Agua, clima),
                None,
                "el agua es infranqueable también con {clima:?}"
            );
        }
    }

    // ------------------------------------------------------------------
    // Bloque 2 — Rutas básicas (calcular_ruta_hexagonal)
    // ------------------------------------------------------------------

    #[test]
    fn ruta_directa_en_llanura_cuesta_pasos() {
        let t = tablero(&[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
            (h(3, 0), TipoTerreno::Llanura),
        ]);
        let (ruta, coste) = calcular_ruta_hexagonal(
            h(0, 0),
            h(3, 0),
            &t,
            &entorno(ClimaActual::Despejado),
            &HashSet::new(),
        )
        .expect("una línea recta de llanuras siempre es transitable");
        // Con solo esas 4 casillas, la ruta es única: la línea recta.
        assert_eq!(ruta, vec![h(0, 0), h(1, 0), h(2, 0), h(3, 0)]);
        assert_eq!(coste, 3); // 3 entradas × 1 PA
    }

    #[test]
    fn la_ruta_incluye_inicio_y_destino() {
        // Contrato de astar (docs.rs 4.17.0): «the returned path comprises
        // both the start and end node».
        let t = tablero(&[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        let (ruta, _) = calcular_ruta_hexagonal(
            h(0, 0),
            h(2, 0),
            &t,
            &entorno(ClimaActual::Despejado),
            &HashSet::new(),
        )
        .expect("hay camino directo");
        assert_eq!(ruta.first(), Some(&h(0, 0)));
        assert_eq!(ruta.last(), Some(&h(2, 0)));
        assert_eq!(ruta.len(), 3); // inicio + intermedio + destino
    }

    #[test]
    fn el_coste_cuenta_entradas_y_excluye_el_inicio() {
        // El inicio pisa montaña (2 PA), pero ese coste NO se paga: solo se
        // cobra lo que se ENTRA (la casilla de salida ya la ocupas).
        let t = tablero(&[
            (h(0, 0), TipoTerreno::Montana),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        let (_, coste) = calcular_ruta_hexagonal(
            h(0, 0),
            h(2, 0),
            &t,
            &entorno(ClimaActual::Despejado),
            &HashSet::new(),
        )
        .expect("hay camino");
        assert_eq!(coste, 2); // 1 + 1, NO 2 + 1 + 1
    }

    #[test]
    fn inicio_igual_a_destino_es_coste_cero() {
        // Ya estás en la meta: camino trivial de un nodo y coste 0.
        let t = disco(2, TipoTerreno::Llanura);
        let (ruta, coste) = calcular_ruta_hexagonal(
            h(0, 0),
            h(0, 0),
            &t,
            &entorno(ClimaActual::Despejado),
            &HashSet::new(),
        )
        .expect("si ya estás ahí, el camino trivial existe");
        assert_eq!(ruta, vec![h(0, 0)]);
        assert_eq!(coste, 0);
    }

    // ------------------------------------------------------------------
    // Bloque 3 — Obstáculos y abortos rápidos
    // ------------------------------------------------------------------

    #[test]
    fn rodea_un_agua_infranqueable() {
        // La línea recta (1,0) es un lago: la ruta lo esquiva por (1,-1) y (2,-1).
        let t = tablero(&[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Agua),
            (h(2, 0), TipoTerreno::Llanura),
            (h(1, -1), TipoTerreno::Llanura),
            (h(2, -1), TipoTerreno::Llanura),
        ]);
        let (ruta, coste) = calcular_ruta_hexagonal(
            h(0, 0),
            h(2, 0),
            &t,
            &entorno(ClimaActual::Despejado),
            &HashSet::new(),
        )
        .expect("existe el rodeo del lago");
        assert_eq!(coste, 3); // 1 + 1 + 1
        assert!(!ruta.contains(&h(1, 0)), "la ruta no debe pisar el lago");
        assert_eq!(ruta.first(), Some(&h(0, 0)));
        assert_eq!(ruta.last(), Some(&h(2, 0)));
    }

    #[test]
    fn rodea_las_casillas_ocupadas() {
        // Igual que el anterior, pero el obstáculo es una unidad (HashSet),
        // no el terreno: la casilla es llanura y aun así se rodea.
        let t = tablero(&[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
            (h(1, -1), TipoTerreno::Llanura),
            (h(2, -1), TipoTerreno::Llanura),
        ]);
        let ocup = ocupadas(&[h(1, 0)]);
        let (ruta, coste) = calcular_ruta_hexagonal(
            h(0, 0),
            h(2, 0),
            &t,
            &entorno(ClimaActual::Despejado),
            &ocup,
        )
        .expect("existe el rodeo alrededor de la unidad");
        assert_eq!(coste, 3);
        assert!(!ruta.contains(&h(1, 0)), "la ruta no pisa casillas ocupadas");
    }

    #[test]
    fn destino_cercado_devuelve_none() {
        // Los 6 vecinos del destino son agua: nadie puede entrar.
        let mut celdas = vec![
            (h(0, 0), TipoTerreno::Llanura),  // destino cercado
            (h(3, -3), TipoTerreno::Llanura), // inicio, a 3 hexes
        ];
        for (q, r) in [(1, 0), (1, -1), (0, -1), (-1, 0), (-1, 1), (0, 1)] {
            celdas.push((h(q, r), TipoTerreno::Agua)); // anillo de agua
        }
        let t = tablero(&celdas);
        assert_eq!(
            calcular_ruta_hexagonal(
                h(3, -3),
                h(0, 0),
                &t,
                &entorno(ClimaActual::Despejado),
                &HashSet::new()
            ),
            None
        );
    }

    #[test]
    fn destino_ocupado_aborta_con_none() {
        // Existe ruta geométrica, pero el destino está ocupado: el guard de
        // arriba aborta antes de llamar a astar.
        let t = tablero(&[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        let ocup = ocupadas(&[h(2, 0)]);
        assert_eq!(
            calcular_ruta_hexagonal(
                h(0, 0),
                h(2, 0),
                &t,
                &entorno(ClimaActual::Despejado),
                &ocup
            ),
            None
        );
    }

    #[test]
    fn destino_fuera_del_tablero_aborta_con_none() {
        // (5,5) no existe en TableroTactico.casillas: el guard también corta.
        let t = tablero(&[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
        ]);
        assert_eq!(
            calcular_ruta_hexagonal(
                h(0, 0),
                h(5, 5),
                &t,
                &entorno(ClimaActual::Despejado),
                &HashSet::new()
            ),
            None
        );
    }

    // ------------------------------------------------------------------
    // Bloque 4 — Decisión por coste, optimalidad y propiedades
    // ------------------------------------------------------------------

    #[test]
    fn a_estrella_minimiza_coste_no_pasos() {
        // Bajo lluvia el directo por bosque cuesta 3+1 = 4 PA en 2 pasos;
        // el rodeo por llanuras cuesta 1+1+1 = 3 PA en 3 pasos. A* elige el
        // más barato, aunque tenga MÁS pasos.
        let t = tablero(&[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Bosque),
            (h(2, 0), TipoTerreno::Llanura),
            (h(1, -1), TipoTerreno::Llanura),
            (h(2, -1), TipoTerreno::Llanura),
        ]);
        let (ruta, coste) = calcular_ruta_hexagonal(
            h(0, 0),
            h(2, 0),
            &t,
            &entorno(ClimaActual::Lluvia),
            &HashSet::new(),
        )
        .expect("existe el rodeo");
        assert_eq!(coste, 3);
        assert!(
            !ruta.contains(&h(1, 0)),
            "el bosque embarrado (3 PA) es más caro que el rodeo (3 PA en 3 pasos pero 1+1+1)"
        );

        // Con despejado el bosque cuesta 2: directo 2+1 = 3 = rodeo → empate
        // de coste; el clima cambia la ruta elegida, no el óptimo.
        let (_, coste_despejado) = calcular_ruta_hexagonal(
            h(0, 0),
            h(2, 0),
            &t,
            &entorno(ClimaActual::Despejado),
            &HashSet::new(),
        )
        .expect("hay camino");
        assert_eq!(coste_despejado, 3);
    }

    #[test]
    fn la_ruta_devuelta_es_adyacente_y_valida() {
        // Barrido de propiedades sobre el tablero mixto: toda ruta devuelta
        // empieza en el inicio, acaba en el destino, sus hexes consecutivos
        // son adyacentes y ninguno pisa ocupadas ni agua.
        let (t, e, ocup) = tablero_mixto();
        let mut con_ruta = 0;
        for (inicio, destino) in pares() {
            let Some((ruta, _)) = calcular_ruta_hexagonal(inicio, destino, &t, &e, &ocup) else {
                continue; // los dos fallos a propósito se verifican en el test del oráculo
            };
            con_ruta += 1;
            assert_eq!(ruta.first(), Some(&inicio));
            assert_eq!(ruta.last(), Some(&destino));
            for ventana in ruta.windows(2) {
                assert_eq!(
                    ventana[0].distancia_a(&ventana[1]),
                    1,
                    "los hexes consecutivos {:?} → {:?} deben ser adyacentes",
                    ventana[0],
                    ventana[1]
                );
            }
            for c in &ruta {
                assert!(
                    t.casillas.contains_key(c),
                    "toda la ruta está en el tablero: {c:?}"
                );
                assert!(!ocup.contains(c), "la ruta no pisa ocupadas: {c:?}");
                assert_ne!(
                    t.casillas.get(c).unwrap(),
                    &TipoTerreno::Agua,
                    "la ruta no pisa agua: {c:?}"
                );
            }
        }
        assert_eq!(con_ruta, 5, "los 5 pares alcanzables deben tener ruta");
    }

    #[test]
    fn coincide_con_el_optimo_por_dijkstra() {
        // Oráculo: el coste de A* debe coincidir con el Dijkstra independiente
        // para los 7 pares, incluidos los dos que fallan (acuerdo en None).
        let (t, e, ocup) = tablero_mixto();
        for (inicio, destino) in pares() {
            let de_astar =
                calcular_ruta_hexagonal(inicio, destino, &t, &e, &ocup).map(|(_, coste)| coste);
            let de_oraculo = coste_optimo(inicio, destino, &t, &e, &ocup);
            assert_eq!(
                de_astar, de_oraculo,
                "A* y el oráculo Dijkstra deben acordar el coste de {inicio:?} → {destino:?}"
            );
        }
    }
}
