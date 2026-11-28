use crate::hex_grid::HexCoord; // crate indica que es una clase mia, y va desde la raiz del proyecto para llegar (Es una refernecia.)
use bevy::prelude::*;
use std::collections::HashMap;
/*
 * 1. COMPONENTES (Estructuras de Datos)
 */

#[derive(Component, Debug)]
pub struct Unidad;
#[derive(Component, Debug)]
pub struct PosicionHex(pub HexCoord);

#[derive(Component, Debug)]
pub struct Estadisticas {
    pub vida_actual: i32,
    pub vida_maxima: i32,
    pub velocidad: i32, // Determina el orden en la linea de tiempo
}

#[derive(Component, Debug)]
pub struct PuntosAccion {
    pub actuales: u32,
    pub maximos: u32,
}

#[derive(Component, Debug)]
pub struct EconomiaUnidad {
    pub costo_mantenimiento: u32,
    pub es_heroe: bool, // Si es héroe, el mantenimiento es 0
}
#[derive(Component, Debug)]
pub struct EstadoGuardia {
    pub activo: bool,
}

/*
 * RECURSOS (Datos globales del Mundo)
 */
#[derive(Resource, Debug, Default)]
pub struct TesoreriaJugador {
    pub dinero: i32,
}

#[derive(Resource, Debug, Default)]
pub struct ColaIniciativa {
    pub orden_unidades: Vec<Entity>, // Lista de IDs ordenados por velocidad
    pub indice_actual: usize,        // ¿A quien le toca ahora mismo?
}

/*
 *
 *  SISTEMAS (La Lógica del juego)
 */

/// Sistema A: Calcula y ordena la cola de iniciativa al empezar el combate

pub fn calcular_linea_de_tiempo(
    // Busca las entidades que tengan el componente Unidad y el de Estadisticas
    query: Query<(Entity, &Estadisticas), With<Unidad>>,
    // ResMut Es para modificar el recurso global ColaIniciativa.
    mut cola: ResMut<ColaIniciativa>,
) {
    // Devuelve las unidades, con las velocidades
    let mut unidades: Vec<(Entity, i32)> = query
        .iter()
        // Decomponen, por entidad las estadistica, de la velocidad
        .map(|(entity, estadisticas)| (entity, estadisticas.velocidad))
        .collect();

    // Ordenamos de mayor a menor
    unidades.sort_by(|a, b| b.1.cmp(&a.1));

    cola.orden_unidades = unidades.into_iter().map(|(entity, _)| entity).collect();
    cola.indice_actual = 0;

    tracing::info!(
        "Línea de tiempo calculada: {} unidades en la cola",
        cola.orden_unidades.len()
    );
}

// Sistema B: Gestiona el movimiento de la unidad activa  consumiendo 1 PA
pub fn sistema_movimiento_tactico(
    mut query: Query<(&mut PosicionHex, &mut PuntosAccion), With<Unidad>>,
    cola: Res<ColaIniciativa>,
) {
    // Si la cola está vacia, no hacemos nada
    if cola.orden_unidades.is_empty() {
        return;
    }

    // Obtenemos la entidad que tiene el turno actual
    let entidad_activa = cola.orden_unidades[cola.indice_actual];

    // Buscamos los componentes de la unidad activa mediante su ID
    if let Ok((mut posicion, mut pa)) = query.get_mut(entidad_activa) {
        // Se mueve al este por que es para probar.
        let movimientos = 1;
        if pa.actuales >= movimientos {
            // Ejemplo: El jugador presiona mover al Este (Dirección 1)
            let direccion_este: u8 = 1; // Índice de la dirección en VECINOS_DIRECCIONALES
            let nueva_posicion = posicion.0.obtener_vecino(direccion_este);

            // Actualizamos los datos (ponemos la nueva posicion y restamos el movimiento)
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

/// Sistema C: Procesa la economía (Ingresos de asas - Mantenimiento) al terminar la ronda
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

    // Simulacion: El jugador controla 3 casas y cada una da 10 de oro.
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
