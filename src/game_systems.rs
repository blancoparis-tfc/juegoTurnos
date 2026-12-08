use crate::hex_grid::{HexCoord, TipoTerreno}; // crate:: empieza desde la raíz del proyecto; hex_grid es el módulo donde definimos HexCoord y TipoTerreno
use bevy::{platform::collections::HashMap, prelude::*};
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

// Convertimos el tablero en un Recurso global accesible por cualquier sistema
#[derive(Resource, Debug, Default)]
pub struct TableroTactico {
    pub casillas: HashMap<HexCoord, TipoTerreno>,
}
// Nuevo Evento: Se dispara cuando el jugador hace clic en la pantalla
#[derive(Message, Debug)]
pub struct EventoOrdenMovimiento {
    pub destino: HexCoord,
}

// Evento A: Se dispara cuando una unidad termina su activación individual
#[derive(Message, Debug)]
pub struct EventoFinTurno;

// Evento B: Se dispara cuando toda la cola ha actuado una vez (Fin de Ronda Global)
#[derive(Message, Debug)]
pub struct EventoFinRondaGlobal;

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
/*
El sistema comprobará tres reglas fundamentales antes de autorizar el paso:
1. Que el hexágono destino exista dentro del diccionario TableroTactico.
2. Que esté a exactamente 1 casilla de distancia (movimiento paso a paso).
3. Que la unidad activa tenga al menos 1 Punto de Acción (PA) disponible.
*/
pub fn sistema_movimiento_tactico(
    mut eventos_movimiento: MessageReader<EventoOrdenMovimiento>,
    mut query: Query<(&mut PosicionHex, &mut PuntosAccion), With<Unidad>>,
    cola: Res<ColaIniciativa>,
    tablero: Res<TableroTactico>,
) {
    // Leemos todos los clics ocurridos en este fotograma
    for evento in eventos_movimiento.read() {
        // Si la cola está vacía, no hay nada que hacer
        if cola.orden_unidades.is_empty() {
            return;
        }

        // 1. Validamos que el destino exista dentro de los limites del mapa
        if !tablero.casillas.contains_key(&evento.destino) {
            // Avisamos por log de que el clic no corresponde a ninguna casilla del mapa
            tracing::info!("🚫 Clic fuera del tablero: {:?}", evento.destino);
            // Descartamos la orden y pasamos al siguiente evento pendiente
            continue;
        }

        let entidad_activa = cola.orden_unidades[cola.indice_actual];

        if let Ok((mut posicion, mut pa)) = query.get_mut(entidad_activa) {
            // 2. Validamos que el destino sea un vecino directo (distancia == 1)
            let distancia = posicion.0.distancia_a(&evento.destino);
            if distancia != 1 {
                tracing::warn!(
                    "⚠️ Solo puedes moverte a casillas adyacentes (Distancia actual: {})",
                    distancia
                );
                continue;
            }

            // 3. Validamos Puntos de accion disponibles
            if pa.actuales >= 1 {
                posicion.0 = evento.destino;
                pa.actuales -= 1;
                tracing::info!(
                    "🏃 Unidad movida a {:?}. PA restantes: {}",
                    posicion.0,
                    pa.actuales
                );
            } else {
                tracing::warn!("🚫 ¡Sin Puntos de Acción! Termina el turno de esta unidad.");
            }
        }
    }
}

/// Sistema C: al terminar la ronda, cobra el mantenimiento y suma los ingresos de las casas
pub fn sistema_economia_ronda(
    mut eventos_fin_ronda: MessageReader<EventoFinRondaGlobal>,
    query: Query<&EconomiaUnidad, With<Unidad>>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    mut query_pa: Query<&mut PuntosAccion, With<Unidad>>,
) {
    for _ in eventos_fin_ronda.read() {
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
        tracing::info!(
            "💰 Balance de Ronda -> Ingresos: +{}, Mantenimiento: -{}. Tesorería: {}",
            ingresos_casas,
            costo_total_mantenimiento,
            tesoreria.dinero
        );

        if tesoreria.dinero < 0 {
            tesoreria.dinero = 0;
            tracing::warn!("⚠️ ¡BANCARROTA! Las unidades sufren penalización por Hambruna.");
        }
        // Reset de puntos de acción para la siguiente ronda
        for mut pa in query_pa.iter_mut() {
            pa.actuales = pa.maximos;
        }
    }
}

/// Sistema Update: Detecta si el jugadar pulsa Espacio para terminar el turno
pub fn detectar_input_fin_turno(
    teclado: Res<ButtonInput<KeyCode>>,
    mut eventos_fin_turno: MessageWriter<EventoFinTurno>,
) {
    if teclado.just_pressed(KeyCode::Space) {
        tracing::info!("⏭️ Tecla Espacio pulsada: Solicitando fin de turno...");
        eventos_fin_turno.write(EventoFinTurno);
    }
}

/// Sistema Update: Avanza la cola de Iniciativa hacia la siguiente unidad

pub fn gestionar_avance_turno(
    mut eventos_fin_turno: MessageReader<EventoFinTurno>,
    mut eventos_fin_ronda: MessageWriter<EventoFinRondaGlobal>,
    mut cola: ResMut<ColaIniciativa>,
) {
    for _ in eventos_fin_turno.read() {
        if cola.orden_unidades.is_empty() {
            return;
        }

        // Avanzamos el puntero al siguiente indice
        cola.indice_actual += 1;

        // Comprobamos si ya actuaron todas las unidades de la lista
        if cola.indice_actual >= cola.orden_unidades.len() {
            // Reiniciamos el puntero al principio de la cola
            cola.indice_actual = 0;
            tracing::info!("🔄 ¡Ronda Global completada! Reiniciando línea de tiempo...");

            // Disparamos el evento económico y de recarga de PA
            eventos_fin_ronda.write(EventoFinRondaGlobal);
        } else {
            let siguiente_entidad = cola.orden_unidades[cola.indice_actual];
            tracing::info!("👉 Turno de la siguiente unidad: {:?}", siguiente_entidad);
        }
    }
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
            .init_resource::<TesoreriaJugador>()
            .init_resource::<TableroTactico>()
            .add_message::<EventoOrdenMovimiento>()
            .add_message::<EventoFinTurno>()
            .add_message::<EventoFinRondaGlobal>();
        app
    }

    /// Marcador de un solo uso: la orden de movimiento que debe emitir `emisor_orden`.
    #[derive(Resource)]
    struct OrdenPendiente(pub HexCoord);

    /// Emite una única `EventoOrdenMovimiento` y se quita de en medio (igual que el
    /// `gatillo_ataque` de la batería de combate): la orden real llegará del clic (007).
    fn emisor_orden(
        mut commands: Commands,
        orden: Option<Res<OrdenPendiente>>,
        mut escritor: MessageWriter<EventoOrdenMovimiento>,
    ) {
        if let Some(o) = orden {
            escritor.write(EventoOrdenMovimiento { destino: o.0 });
            commands.remove_resource::<OrdenPendiente>();
        }
    }

    /// Añade `casilla` al tablero de test como Llanura, para que el destino exista.
    fn con_casilla(app: &mut App, casilla: HexCoord) {
        app.world_mut()
            .resource_mut::<TableroTactico>()
            .casillas
            .insert(casilla, TipoTerreno::Llanura);
    }

    /// Varias ordenes para un mismo fotograma (varios clics en un frame).
    #[derive(Resource)]
    struct OrdenesPendientes(Vec<HexCoord>);

    /// Emite todas las ordenes pendientes de golpe y se quita de en medio: sirve para
    /// ejercitar el bucle `for evento in eventos_movimiento.read()` del sistema.
    fn emisor_ordenes(
        mut commands: Commands,
        ordenes: Option<Res<OrdenesPendientes>>,
        mut escritor: MessageWriter<EventoOrdenMovimiento>,
    ) {
        if let Some(o) = ordenes {
            for destino in o.0.iter() {
                escritor.write(EventoOrdenMovimiento { destino: *destino });
            }
            commands.remove_resource::<OrdenesPendientes>();
        }
    }

    /// Gatillo de fin de turno: emite `veces` mensajes `EventoFinTurno` y se quita de
    /// en medio (mismo patrón que `emisor_ordenes`): `veces = 1` es un Espacio pulsado,
    /// `veces > 1` ejercita el bucle `read()` de `gestionar_avance_turno`.
    #[derive(Resource)]
    struct FinsDeTurnoPendientes(usize);

    fn emisor_fin_turno(
        mut commands: Commands,
        pendientes: Option<Res<FinsDeTurnoPendientes>>,
        mut escritor: MessageWriter<EventoFinTurno>,
    ) {
        if let Some(p) = pendientes {
            for _ in 0..p.0 {
                escritor.write(EventoFinTurno);
            }
            commands.remove_resource::<FinsDeTurnoPendientes>();
        }
    }

    /// Espía de `EventoFinTurno`: cuenta cuántas solicitudes de fin de turno se emitieron.
    #[derive(Resource, Default)]
    struct FinsDeTurnoDetectados {
        cantidad: u32,
    }

    fn contador_fins_de_turno(
        mut contador: ResMut<FinsDeTurnoDetectados>,
        mut lector: MessageReader<EventoFinTurno>,
    ) {
        contador.cantidad += lector.read().count() as u32;
    }

    /// Espía de `EventoFinRondaGlobal`: cuenta cuántas rondas globales se cerraron.
    #[derive(Resource, Default)]
    struct FinsDeRondaDetectados {
        cantidad: u32,
    }

    fn contador_fins_de_ronda(
        mut contador: ResMut<FinsDeRondaDetectados>,
        mut lector: MessageReader<EventoFinRondaGlobal>,
    ) {
        contador.cantidad += lector.read().count() as u32;
    }

    /// Monta una cola de iniciativa con `n` unidades reales y el puntero en la posición 0.
    /// `gestionar_avance_turno` solo toca la cola (no consulta componentes), así que
    /// basta el marcador `Unidad` para que las entidades sean representativas.
    fn cola_con_n_unidades(app: &mut App, n: usize) {
        let mut entidades = Vec::new();
        for _ in 0..n {
            entidades.push(app.world_mut().spawn(Unidad).id());
        }
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = entidades;
    }

    /// App de los tests de avance de turno: `app_base` + los dos espías inicializados.
    fn app_avance() -> App {
        let mut app = app_base();
        app.init_resource::<FinsDeTurnoDetectados>()
            .init_resource::<FinsDeRondaDetectados>();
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
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual: 10,
                    vida_maxima: 10,
                    velocidad: 3,
                },
            ))
            .id();
        let rapida = app
            .world_mut()
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual: 10,
                    vida_maxima: 10,
                    velocidad: 10,
                },
            ))
            .id();
        let media = app
            .world_mut()
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual: 10,
                    vida_maxima: 10,
                    velocidad: 5,
                },
            ))
            .id();

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(cola.orden_unidades, vec![rapida, media, lento]);
        assert_eq!(cola.indice_actual, 0);
    }

    /// Movimiento táctico: la unidad activa se mueve al vecino Este que se le
    /// ordene por mensaje y gasta 1 PA.
    #[test]
    fn movimiento_gasta_punto_y_mueve_al_este() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        let destino = origen.obtener_vecino(1); // dirección Este
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![unidad];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(unidad)
            .expect("componente PosicionHex");
        let pa = app
            .world()
            .get::<PuntosAccion>(unidad)
            .expect("componente PuntosAccion");
        assert_eq!(pos.0, origen.obtener_vecino(1)); // dirección Este
        assert_eq!(pa.actuales, 1);
    }

    /// Movimiento táctico: sin puntos de acción la unidad no se mueve, aunque la
    /// orden sea válida (casilla existente y vecina).
    #[test]
    fn movimiento_sin_puntos_no_actua() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(2, -4);
        let destino = origen.obtener_vecino(1);
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 0,
                    maximos: 2,
                },
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![unidad];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(unidad)
            .expect("componente PosicionHex");
        let pa = app
            .world()
            .get::<PuntosAccion>(unidad)
            .expect("componente PuntosAccion");
        assert_eq!(pos.0, origen);
        assert_eq!(pa.actuales, 0);
    }

    /// Movimiento táctico: una cola de iniciativa vacía no panica.
    #[test]
    fn movimiento_con_cola_vacia_no_panica() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let destino = HexCoord::new(0, 0).obtener_vecino(1);
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(HexCoord::new(0, 0)),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
            ))
            .id();

        app.update(); // no debe panicar con la cola vacía

        assert_eq!(
            app.world().get::<PosicionHex>(unidad).unwrap().0,
            HexCoord::new(0, 0)
        );
    }

    /// El 007: el destino no está dado de alta en `TableroTactico`, así que la orden se
    /// descarta por la rama del 🚫 (`tablero.casillas.contains_key`). No se mueve nadie
    /// y no se gasta ni un punto de acción.
    #[test]
    fn destino_fuera_del_tablero_no_mueve_ni_gasta_pa() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        let destino = origen.obtener_vecino(1); // vecina legitima, pero NO existe en el mapa
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![unidad];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(unidad)
            .expect("componente PosicionHex");
        let pa = app
            .world()
            .get::<PuntosAccion>(unidad)
            .expect("componente PuntosAccion");
        assert_eq!(pos.0, origen, "una casilla fuera del mapa no debe mover");
        assert_eq!(pa.actuales, 2, "la orden descartada no gasta PA");
    }

    /// El 007: la casilla sí existe en el mapa pero no es vecina (distancia 2), así que
    /// la orden cae por la rama del ⚠️. Mismo origen y mismos PA que después del update.
    #[test]
    fn destino_no_adyacente_se_descarta() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(-1, 3);
        let vecina = origen.obtener_vecino(0);
        let destino = vecina.obtener_vecino(0); // dos pasos en la misma direccion: distancia 2
        con_casilla(&mut app, vecina);
        con_casilla(&mut app, destino); // el limite que falla es la vecindad, no la existencia
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![unidad];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(unidad)
            .expect("componente PosicionHex");
        let pa = app
            .world()
            .get::<PuntosAccion>(unidad)
            .expect("componente PuntosAccion");
        assert_eq!(pos.0, origen, "solo se puede mover a una casilla vecina");
        assert_eq!(pa.actuales, 2, "y la orden rechazada no gasta PA");
    }

    /// La orden solo la ejecuta la unidad señalada por `indice_actual` de la cola: las
    /// demas pasan por el mismo `Query` pero no se enteran. Es la base del turnado.
    #[test]
    fn solo_se_mueve_la_unidad_activa_de_la_cola() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen_inactiva = HexCoord::new(0, 0);
        let origen_activa = HexCoord::new(5, -5);
        let destino = origen_activa.obtener_vecino(2);
        con_casilla(&mut app, destino);
        let inactiva = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen_inactiva),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
            ))
            .id();
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen_activa),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
            ))
            .id();
        app.world_mut().insert_resource(OrdenPendiente(destino));
        {
            let mut cola = app.world_mut().resource_mut::<ColaIniciativa>();
            cola.orden_unidades = vec![inactiva, activa];
            cola.indice_actual = 1; // el turno es de la segunda
        }

        app.update();

        let pos_inactiva = app
            .world()
            .get::<PosicionHex>(inactiva)
            .expect("PosicionHex de la inactiva");
        let pa_inactiva = app
            .world()
            .get::<PuntosAccion>(inactiva)
            .expect("PA de la inactiva");
        let pos_activa = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa_activa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos_activa.0, destino, "la unidad activa si se mueve");
        assert_eq!(pa_activa.actuales, 1, "y es la que gasta el punto");
        assert_eq!(pos_inactiva.0, origen_inactiva, "la otra no se entera");
        assert_eq!(pa_inactiva.actuales, 2, "ni gasta PA");
    }

    /// Dos clics en el mismo fotograma llegan como dos `EventoOrdenMovimiento` y el
    /// sistema los procesa en orden dentro del mismo `update()`: la unidad encadena
    /// los dos saltos y gasta dos puntos.
    #[test]
    fn dos_ordenes_en_el_mismo_frame_se_procesan_en_orden() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_ordenes, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        let primero = origen.obtener_vecino(1);
        let segundo = primero.obtener_vecino(1); // dos saltos en la misma direccion
        con_casilla(&mut app, primero);
        con_casilla(&mut app, segundo);
        app.world_mut()
            .insert_resource(OrdenesPendientes(vec![primero, segundo]));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 3,
                    maximos: 3,
                },
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![unidad];

        app.update(); // un solo fotograma, dos ordenes

        let pos = app
            .world()
            .get::<PosicionHex>(unidad)
            .expect("componente PosicionHex");
        let pa = app
            .world()
            .get::<PuntosAccion>(unidad)
            .expect("componente PuntosAccion");
        assert_eq!(
            pos.0, segundo,
            "las dos ordenes se encadenan en el mismo frame"
        );
        assert_eq!(pa.actuales, 1, "cada salto gasta un punto");
    }

    /// El `MessageReader` guarda el cursor entre fotogramas: una orden ya procesada no
    /// se vuelve a ejecutar en el `update()` siguiente (no gasta un segundo punto).
    /// Es la pareja del `el_cursor_del_reader_no_repite_el_dano` de la batería de combate.
    #[test]
    fn la_orden_no_se_repite_al_siguiente_frame() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        let destino = origen.obtener_vecino(1);
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 3,
                    maximos: 3,
                },
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![unidad];

        app.update(); // la orden llega y se gasta
        app.update(); // sin eventos nuevos: no debe volver a pasar nada

        let pos = app
            .world()
            .get::<PosicionHex>(unidad)
            .expect("componente PosicionHex");
        let pa = app
            .world()
            .get::<PuntosAccion>(unidad)
            .expect("componente PuntosAccion");
        assert_eq!(pos.0, destino, "la unidad queda en el destino");
        assert_eq!(pa.actuales, 2, "un solo salto, un solo punto gastado");
    }

    /// Economía de fin de ronda: al llegar un `EventoFinRondaGlobal`, los héroes no pagan
    /// mantenimiento, se cobra el balance contra los ingresos y se recargan los puntos de acción.
    #[test]
    fn economia_fin_de_ronda_cobra_y_reseta_puntos() {
        let mut app = app_base();
        app.add_systems(Update, sistema_economia_ronda);
        let soldado = app
            .world_mut()
            .spawn((
                Unidad,
                EconomiaUnidad {
                    costo_mantenimiento: 12,
                    es_heroe: false,
                },
                PuntosAccion {
                    actuales: 0,
                    maximos: 3,
                },
            ))
            .id();
        let heroe = app
            .world_mut()
            .spawn((
                Unidad,
                EconomiaUnidad {
                    costo_mantenimiento: 20,
                    es_heroe: true,
                },
                PuntosAccion {
                    actuales: 1,
                    maximos: 4,
                },
            ))
            .id();

        // El sistema ya no se ejercita con una llamada directa: necesita su evento.
        app.world_mut().write_message(EventoFinRondaGlobal);
        app.update();

        let tesoreria = app.world().resource::<TesoreriaJugador>();
        assert_eq!(tesoreria.dinero, 30 - 12); // ingresos simulados (30) - mantenimiento del soldado

        // Cada unidad vuelve a sus puntos de acción máximos.
        let pa_soldado = app
            .world()
            .get::<PuntosAccion>(soldado)
            .expect("PA del soldado");
        let pa_heroe = app
            .world()
            .get::<PuntosAccion>(heroe)
            .expect("PA del héroe");
        assert_eq!(pa_soldado.actuales, pa_soldado.maximos);
        assert_eq!(pa_heroe.actuales, pa_heroe.maximos);
    }

    /// Contrato negativo: sin `EventoFinRondaGlobal` el bucle del `MessageReader` no corre
    /// y la tesorería y los PA quedan intactos (la economía no se cobra "por vivir").
    #[test]
    fn la_economia_no_actua_sin_fin_de_ronda() {
        let mut app = app_base();
        app.add_systems(Update, sistema_economia_ronda);
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                EconomiaUnidad {
                    costo_mantenimiento: 12,
                    es_heroe: false,
                },
                PuntosAccion {
                    actuales: 1,
                    maximos: 3,
                },
            ))
            .id();

        app.update(); // sin evento: nada debe cambiar

        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            0,
            "sin fin de ronda no se cobra nada"
        );
        let pa = app
            .world()
            .get::<PuntosAccion>(unidad)
            .expect("PA de la unidad");
        assert_eq!(pa.actuales, 1, "sin fin de ronda los PA no se recargan");
    }

    /// Bancarrota: si el mantenimiento supera a los ingresos, la tesorería se recorta a 0
    /// (nunca negativa) — el ⚠️ de hambruna avisa pero el balance no queda en deuda.
    #[test]
    fn la_bancarrota_recorta_las_deudas_a_cero() {
        let mut app = app_base();
        app.add_systems(Update, sistema_economia_ronda);
        app.world_mut().spawn((
            Unidad,
            EconomiaUnidad {
                costo_mantenimiento: 50,
                es_heroe: false,
            },
            PuntosAccion {
                actuales: 0,
                maximos: 2,
            },
        ));

        app.world_mut().write_message(EventoFinRondaGlobal);
        app.update();

        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            0,
            "30 - 50 = -20 se recorta a 0, no queda en negativo"
        );
    }

    /// Dos `EventoFinRondaGlobal` en el mismo frame: el bucle `read()` aplica el balance
    /// dos veces (simetría con `varios_fin_de_turno_en_un_frame_avanzan_varios_pasos`).
    #[test]
    fn varios_fin_de_ronda_en_un_frame_cobran_varias_rondas() {
        let mut app = app_base();
        app.add_systems(Update, sistema_economia_ronda);
        app.world_mut().spawn((
            Unidad,
            EconomiaUnidad {
                costo_mantenimiento: 12,
                es_heroe: false,
            },
            PuntosAccion {
                actuales: 0,
                maximos: 3,
            },
        ));

        app.world_mut().write_message(EventoFinRondaGlobal);
        app.world_mut().write_message(EventoFinRondaGlobal);
        app.update();

        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            2 * (30 - 12),
            "dos rondas cobradas en un solo frame"
        );
    }

    // ---- Bloque 5: Avance del turno (detectar_input_fin_turno / gestionar_avance_turno) ----

    /// El Espacio pulsado nace como un único `EventoFinTurno`: el jugador pide
    /// terminar la activación y el mensaje viaja por el correo de Bevy.
    #[test]
    fn espacio_emite_evento_fin_de_turno() {
        let mut app = app_avance();
        app.add_systems(
            Update,
            (detectar_input_fin_turno, contador_fins_de_turno).chain(),
        );
        // Sin ventana no hay teclado real: se inserta el recurso y se simula la pulsación.
        app.world_mut()
            .insert_resource(ButtonInput::<KeyCode>::default());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);

        app.update();

        assert_eq!(
            app.world().resource::<FinsDeTurnoDetectados>().cantidad,
            1,
            "Espacio genera exactamente un EventoFinTurno"
        );
    }

    /// Otra tecla (aquí la A) no termina el turno: evita turnos fantasma por teclas
    /// que el jugador usa para otra cosa.
    #[test]
    fn otra_tecla_no_emite_fin_de_turno() {
        let mut app = app_avance();
        app.add_systems(
            Update,
            (detectar_input_fin_turno, contador_fins_de_turno).chain(),
        );
        app.world_mut()
            .insert_resource(ButtonInput::<KeyCode>::default());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyA);

        app.update();

        assert_eq!(
            app.world().resource::<FinsDeTurnoDetectados>().cantidad,
            0,
            "solo el Espacio termina el turno"
        );
    }

    /// Camino feliz del avance: con la cola en el índice 0, un fin de turno pasa el
    /// puntero a la unidad siguiente y NO cierra la ronda (quedan unidades por actuar).
    #[test]
    fn avance_turno_pasa_a_la_siguiente_unidad() {
        let mut app = app_avance();
        cola_con_n_unidades(&mut app, 3);
        app.insert_resource(FinsDeTurnoPendientes(1));
        app.add_systems(
            Update,
            (
                emisor_fin_turno,
                gestionar_avance_turno,
                contador_fins_de_ronda,
            )
                .chain(),
        );

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(cola.indice_actual, 1, "el puntero avanza una posición");
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            0,
            "aún quedan unidades por actuar: no hay fin de ronda"
        );
    }

    /// Varios fins de turno en un mismo fotograma (doble pulsación / eventos en
    /// cascada) recorren el bucle `read()` y avanzan el puntero tantas veces como
    /// mensajes lleguen.
    #[test]
    fn varios_fin_de_turno_en_un_frame_avanzan_varios_pasos() {
        let mut app = app_avance();
        cola_con_n_unidades(&mut app, 3);
        app.insert_resource(FinsDeTurnoPendientes(2));
        app.add_systems(
            Update,
            (
                emisor_fin_turno,
                gestionar_avance_turno,
                contador_fins_de_ronda,
            )
                .chain(),
        );

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(cola.indice_actual, 2, "dos mensajes, dos avances");
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            0,
            "la última unidad todavía no ha terminado: no hay fin de ronda"
        );
    }

    /// El último fin de turno de la cola reinicia el puntero a 0 y emite
    /// `EventoFinRondaGlobal`: disparador real de la economía y el reset de PA.
    #[test]
    fn el_ultimo_turno_reinicia_la_cola_y_emite_fin_de_ronda() {
        let mut app = app_avance();
        cola_con_n_unidades(&mut app, 2);
        // La segunda (última) unidad ya tiene el turno.
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .indice_actual = 1;
        app.insert_resource(FinsDeTurnoPendientes(1));
        app.add_systems(
            Update,
            (
                emisor_fin_turno,
                gestionar_avance_turno,
                contador_fins_de_ronda,
            )
                .chain(),
        );

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.indice_actual, 0,
            "la línea de tiempo reinicia en la primera unidad"
        );
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            1,
            "se emite exactamente un EventoFinRondaGlobal"
        );
    }

    /// Cola vacía: la guarda `is_empty()` devuelve sin panicar, el puntero sigue a 0
    /// y no se emite fin de ronda (un panic en Update tumbaría el juego entero).
    #[test]
    fn cola_vacia_no_panica_al_terminar_el_turno() {
        let mut app = app_avance(); // cola por defecto: orden_unidades vacía
        app.insert_resource(FinsDeTurnoPendientes(1));
        app.add_systems(
            Update,
            (
                emisor_fin_turno,
                gestionar_avance_turno,
                contador_fins_de_ronda,
            )
                .chain(),
        );

        app.update(); // si panicara, este update la rompería

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(cola.indice_actual, 0, "el puntero no se toca");
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            0,
            "sin unidades no hay ronda que cerrar"
        );
    }

    /// El `MessageReader` avanza su cursor entre fotogramas: un fin de turno ya
    /// procesado no vuelve a avanzarse en el `update()` siguiente (pareja del
    /// `la_orden_no_se_repite_al_siguiente_frame` de movimiento).
    #[test]
    fn el_cursor_del_reader_no_repite_el_avance() {
        let mut app = app_avance();
        cola_con_n_unidades(&mut app, 3);
        app.insert_resource(FinsDeTurnoPendientes(1));
        app.add_systems(
            Update,
            (
                emisor_fin_turno,
                gestionar_avance_turno,
                contador_fins_de_ronda,
            )
                .chain(),
        );

        app.update(); // el evento llega y el puntero avanza a 1
        app.update(); // sin eventos nuevos: el puntero NO debe moverse solo

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.indice_actual, 1,
            "un solo fin de turno, un solo avance (el cursor no repite)"
        );
    }
}
