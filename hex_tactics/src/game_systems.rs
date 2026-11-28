use crate::hex_grid::HexCoord; // crate:: empieza desde la raíz del proyecto; hex_grid es el módulo donde definimos HexCoord
use bevy::prelude::*;
/*
 * 1. COMPONENTES (Estructuras de Datos)
 */

/// Marker: identifica a una entidad como unidad jugable del tablero.
#[derive(Component, Debug)]
pub struct Unidad;
/// Casilla hexagonal (coordenada cúbica) donde está la unidad.
#[derive(Component, Debug)]
pub struct PosicionHex(pub HexCoord);

/// Atributos de combate de la unidad.
#[derive(Component, Debug)]
pub struct Estadisticas {
    pub vida_actual: i32,
    pub vida_maxima: i32,
    pub velocidad: i32, // Cuanta mayor, antes actúa en la línea de tiempo
}

/// Puntos de acción disponibles en el turno actual (se gastan al actuar, se rellenan al fin de ronda).
#[derive(Component, Debug)]
pub struct PuntosAccion {
    pub actuales: u32,
    pub maximos: u32,
}

/// Coste económico de mantener la unidad en el ejército.
#[derive(Component, Debug)]
pub struct EconomiaUnidad {
    pub costo_mantenimiento: u32,
    pub es_heroe: bool, // Los héroes no pagan mantenimiento
}
/// Estado de guardia: la unidad defiende la casilla en la que está.
#[derive(Component, Debug)]
pub struct EstadoGuardia {
    pub activo: bool,
}

/*
 * RECURSOS (Datos globales del Mundo)
 */
/// Oro disponible del jugador (recurso global: una única instancia por mundo).
#[derive(Resource, Debug, Default)]
pub struct TesoreriaJugador {
    pub dinero: i32,
}

/// Cola de iniciativa: el orden en que actúan las unidades y a quién le toca ahora.
#[derive(Resource, Debug, Default)]
pub struct ColaIniciativa {
    pub orden_unidades: Vec<Entity>, // Entidades ordenadas por velocidad (mayor a menor)
    pub indice_actual: usize,        // Posición de la unidad que tiene el turno
}

/*
 * SISTEMAS (La lógica del juego)
 */

/// Sistema A: ordena la cola de iniciativa por velocidad (mayor a menor) al empezar el combate.
///
/// Debe ejecutarse antes que `sistema_movimiento_tactico` para que la cola esté lista.

pub fn calcular_linea_de_tiempo(
    // Busca las entidades que tengan el componente Unidad y el de Estadisticas
    // Unidades: cualquier entidad con el marker Unidad y su componente Estadisticas
    query: Query<(Entity, &Estadisticas), With<Unidad>>,
    // La cola de iniciativa: ResMut da acceso mutable al recurso global
    mut cola: ResMut<ColaIniciativa>,
) {
    // Colecta cada unidad (entity) junto con su velocidad
    let mut unidades: Vec<(Entity, i32)> = query
        .iter()
        // De cada entidad, extrae su velocidad
        .map(|(entity, estadisticas)| (entity, estadisticas.velocidad))
        .collect();

    // Ordena de mayor a menor velocidad: las más rápidas van primero
    unidades.sort_by(|a, b| b.1.cmp(&a.1));

    // Guarda solo las entidades (la velocidad ya cumplió su propósito en el orden)
    cola.orden_unidades = unidades.into_iter().map(|(entity, _)| entity).collect();
    cola.indice_actual = 0; // El turno empieza por la unidad más rápida

    tracing::info!(
        "Línea de tiempo calculada: {} unidades en la cola",
        cola.orden_unidades.len()
    );
}

/// Sistema B: mueve la unidad activa del turno a la casilla vecina y le descuenta 1 PA.
///
/// Por ahora la dirección es fija (este) como prueba; la entrada real llegará por clic de ratón.
pub fn sistema_movimiento_tactico(
    mut query: Query<(&mut PosicionHex, &mut PuntosAccion), With<Unidad>>,
    cola: Res<ColaIniciativa>,
) {
    // Si la cola está vacía, no hay nada que hacer
    if cola.orden_unidades.is_empty() {
        return;
    }

    // Obtenemos la entidad que tiene el turno actual
    let entidad_activa = cola.orden_unidades[cola.indice_actual];

    // Buscamos los componentes de la unidad activa mediante su ID
    if let Ok((mut posicion, mut pa)) = query.get_mut(entidad_activa) {
        let movimientos = 1; // Coste en puntos de acción de un movimiento
        if pa.actuales >= movimientos {
            // TODO: dirección fija (este) solo para probar; luego vendrá el clic del ratón
            let direccion_este: u8 = 1; // Índice en VECINOS_DIRECCIONALES (0-5)
            let nueva_posicion = posicion.0.obtener_vecino(direccion_este);

            // Aplicamos el cambio: nueva posición y descuento de PA
            posicion.0 = nueva_posicion;
            pa.actuales -= movimientos;

            tracing::info!(
                "Unidad activa {} movida a: {:?}",
                entidad_activa,
                nueva_posicion
            );
        } else {
            tracing::info!(
                "Unidad {} no tiene suficientes puntos de acción para moverse (necesita {}, tiene {})",
                entidad_activa,
                movimientos,
                pa.actuales
            );
        }
    }
}

/// Sistema C: al terminar la ronda, cobra el mantenimiento y suma los ingresos de las casas
pub fn sistema_economia_ronda(
    query: Query<&EconomiaUnidad, With<Unidad>>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    mut query_pa: Query<&mut PuntosAccion, With<Unidad>>,
) {
    let mut costo_total_mantenimiento = 0;

    for econ in query.iter() {
        if !econ.es_heroe {
            costo_total_mantenimiento += econ.costo_mantenimiento as i32;
        }
    }

    // Ingresos simulados: 3 casas del jugador x 10 de oro cada una (luego vendrá del tablero).
    let ingresos_casas = 30;
    let balance_neto = ingresos_casas - costo_total_mantenimiento;

    tesoreria.dinero += balance_neto;
    // Reset de puntos de acción para la siguiente ronda
    for mut pa in query_pa.iter_mut() {
        pa.actuales = pa.maximos;
    }

    tracing::info!(
        "Fin de ronda — Ingresos: {} | Mantenimiento: {} | Balance: {} | Tesorería actual: {}",
        ingresos_casas,
        costo_total_mantenimiento,
        balance_neto,
        tesoreria.dinero
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::MinimalPlugins;

    /// Crea una App mínima de test (sin ventana ni audio) con los recursos globales.
    /// Cada test registra con `add_systems` el sistema concreto que ejerce.
    fn app_base() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ColaIniciativa>()
            .init_resource::<TesoreriaJugador>();
        app
    }

    /// Línea de tiempo: la cola queda ordenada por velocidad de mayor a menor
    /// y el turno empieza en la primera posición.
    #[test]
    fn linea_de_tiempo_ordena_por_velocidad_descendente() {
        let mut app = app_base();
        app.add_systems(Update, calcular_linea_de_tiempo);
        let lento = app
            .world_mut()
            .spawn((Unidad, Estadisticas { vida_actual: 10, vida_maxima: 10, velocidad: 3 }))
            .id();
        let rapida = app
            .world_mut()
            .spawn((Unidad, Estadisticas { vida_actual: 10, vida_maxima: 10, velocidad: 10 }))
            .id();
        let media = app
            .world_mut()
            .spawn((Unidad, Estadisticas { vida_actual: 10, vida_maxima: 10, velocidad: 5 }))
            .id();

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(cola.orden_unidades, vec![rapida, media, lento]);
        assert_eq!(cola.indice_actual, 0);
    }

    /// Movimiento táctico: la unidad activa se mueve al vecino Este y gasta 1 PA.
    #[test]
    fn movimiento_gasta_punto_y_mueve_al_este() {
        let mut app = app_base();
        app.add_systems(Update, sistema_movimiento_tactico);
        let origen = HexCoord::new(0, 0);
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion { actuales: 2, maximos: 2 },
            ))
            .id();
        app.world_mut().resource_mut::<ColaIniciativa>().orden_unidades = vec![unidad];

        app.update();

        let pos = app.world().get::<PosicionHex>(unidad).expect("componente PosicionHex");
        let pa = app.world().get::<PuntosAccion>(unidad).expect("componente PuntosAccion");
        assert_eq!(pos.0, origen.obtener_vecino(1)); // dirección Este
        assert_eq!(pa.actuales, 1);
    }

    /// Movimiento táctico: sin puntos de acción la unidad no se mueve.
    #[test]
    fn movimiento_sin_puntos_no_actua() {
        let mut app = app_base();
        app.add_systems(Update, sistema_movimiento_tactico);
        let origen = HexCoord::new(2, -4);
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion { actuales: 0, maximos: 2 },
            ))
            .id();
        app.world_mut().resource_mut::<ColaIniciativa>().orden_unidades = vec![unidad];

        app.update();

        let pos = app.world().get::<PosicionHex>(unidad).expect("componente PosicionHex");
        let pa = app.world().get::<PuntosAccion>(unidad).expect("componente PuntosAccion");
        assert_eq!(pos.0, origen);
        assert_eq!(pa.actuales, 0);
    }

    /// Movimiento táctico: una cola de iniciativa vacía no panica.
    #[test]
    fn movimiento_con_cola_vacia_no_panica() {
        let mut app = app_base();
        app.add_systems(Update, sistema_movimiento_tactico);
        app.world_mut().spawn((
            Unidad,
            PosicionHex(HexCoord::new(0, 0)),
            PuntosAccion { actuales: 2, maximos: 2 },
        ));

        app.update(); // no debe panicar
    }

    /// Economía de fin de ronda: los héroes no pagan mantenimiento, se cobra el
    /// balance contra los ingresos y se recargan los puntos de acción.
    #[test]
    fn economia_fin_de_ronda_cobra_y_reseta_puntos() {
        let mut app = app_base();
        app.add_systems(Update, sistema_economia_ronda);
        let soldado = app
            .world_mut()
            .spawn((
                Unidad,
                EconomiaUnidad { costo_mantenimiento: 12, es_heroe: false },
                PuntosAccion { actuales: 0, maximos: 3 },
            ))
            .id();
        let heroe = app
            .world_mut()
            .spawn((
                Unidad,
                EconomiaUnidad { costo_mantenimiento: 20, es_heroe: true },
                PuntosAccion { actuales: 1, maximos: 4 },
            ))
            .id();

        app.update();

        let tesoreria = app.world().resource::<TesoreriaJugador>();
        assert_eq!(tesoreria.dinero, 30 - 12); // ingresos simulados (30) - mantenimiento del soldado

        // Cada unidad vuelve a sus puntos de acción máximos.
        let pa_soldado = app.world().get::<PuntosAccion>(soldado).expect("PA del soldado");
        let pa_heroe = app.world().get::<PuntosAccion>(heroe).expect("PA del héroe");
        assert_eq!(pa_soldado.actuales, pa_soldado.maximos);
        assert_eq!(pa_heroe.actuales, pa_heroe.maximos);
    }
}
