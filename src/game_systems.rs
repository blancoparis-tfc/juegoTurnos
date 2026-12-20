use crate::combat_system::{
    EventoAtaque, EventoUnidadEliminada, Elevacion, Experiencia, PerfilCombate, RasgoCombate,
};
use crate::environment_system::EntornoBatalla;
use crate::hex_grid::{HexCoord, TipoTerreno}; // crate:: empieza desde la raíz del proyecto; hex_grid es el módulo donde definimos HexCoord y TipoTerreno
use crate::pathfinding_system::calcular_ruta_hexagonal;
use crate::render_system::RADIO_HEXAGONO;
use crate::save_system::{DatosCampana, RUTA_GUARDADO, desplegar_reserva_en_tablero};
use bevy::{platform::collections::HashMap, prelude::*};
use std::collections::HashSet;
use std::fs;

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

/// Sistema B: ejecuta la orden de movimiento del jugador.
///
/// **Qué informa cada pieza** (la confusión más habitual con este sistema):
/// `EventoOrdenMovimiento` solo lleva el `destino`. La unidad que se mueve **no
/// la elige el ratón**, sino la cola de iniciativa
/// (`orden_unidades[indice_actual]`): si pulsas sin ser tu turno, se mueve la
/// unidad activa igualmente.
///
/// Puertas antes de autorizar nada (todas cortan con `continue`, salvo la
/// primera). Los comentarios internos conservan la numeración original de los
/// pasos 1-3 y el desenlace del `match` (doc 013):
///   1. que exista cola de iniciativa — si no, `return` (abandona el sistema);
///   2. que el destino sea una casilla real del `TableroTactico`;
///   3. que la unidad activa siga teniendo `PosicionHex` (no haya sido borrada);
///   4. desenlace según quién ocupe el destino:
///      - **CASO A, enemigo**: `distancia ≤ rango_ataque` de la activa y ≥ 1 PA
///        → no se mueve, se gasta 1 PA y se emite `EventoAtaque` (lo consume
///        `procesar_combate`);
///      - **CASO B, casilla vacía**: ruta A* de un clic (`calcular_ruta_hexagonal`,
///        doc 020) esquivando las casillas ocupadas: si `pa.actuales >= coste` → salta
///        al destino y gasta el coste en PA (🧭); si no hay PA suficiente → no se mueve
///        (🚫); si no hay camino → no se mueve (⛔);
///      - **CASO C, aliado**: no se mueve y **no** se gasta PA.
///
/// Requiere que `calcular_linea_de_tiempo` haya corrido **antes** (regla de
/// `AGENTS.md`): sin cola no hay unidad activa y nada se mueve.
pub fn sistema_movimiento_tactico(
    // Lectura de las órdenes del fotograma: lleva un cursor propio, así cada
    // sistema consume solo los mensajes que todavía no ha visto.
    mut eventos_movimiento: MessageReader<EventoOrdenMovimiento>,
    // Emisor: cuando el destino está ocupado por un enemigo se dispara el combate.
    mut eventos_ataque: MessageWriter<EventoAtaque>,
    // Consultamos todas las unidades para saber que casillas estan ocupadas
    // `Entity` para identificar a la activa; `&mut` en PosicionHex y PuntosAccion
    // porque se escriben; `&PerfilCombate` inmutable solo para leer el bando.
    mut query_unidades: Query<
        (Entity, &mut PosicionHex, &mut PuntosAccion, &PerfilCombate),
        With<Unidad>,
    >,
    // Solo lectura: decide QUIÉN actúa (la unidad del índice actual).
    cola: Res<ColaIniciativa>,
    // Solo lectura: fuente de verdad de qué casillas existen en el mapa.
    tablero: Res<TableroTactico>,
    entorno: Res<EntornoBatalla>,
) {
    // Leemos todos los clics ocurridos en este fotograma
    for evento in eventos_movimiento.read() {
        // Si la cola está vacía, no hay nada que hacer.
        // OJO: `return` abandona el sistema ENTERO, no solo este evento: los clics
        // restantes del fotograma se quedarían sin procesar.
        if cola.orden_unidades.is_empty() {
            return;
        }

        // 1. Validamos que el destino exista dentro de los limites del mapa.
        // `TableroTactico.casillas` lo rellena `dibujar_tablero_inicial`: si ese
        // sistema no está registrado en Startup, el mapa sale vacío y TODO clic
        // se rechaza aquí.
        if !tablero.casillas.contains_key(&evento.destino) {
            // Avisamos por log de que el clic no corresponde a ninguna casilla del mapa
            tracing::info!("🚫 Clic fuera del tablero: {:?}", evento.destino);
            // Descartamos la orden y pasamos al siguiente evento pendiente
            continue;
        }

        // La unidad que se mueve: la activa del turno, NO la que se haya clicado.
        let entidad_activa = cola.orden_unidades[cola.indice_actual];

        // 2. Buscamos si existe alguna unidad ocupando la casillas destino.
        // Una sola pasada rellena dos huecos: dónde está la activa y quién pisa el
        // destino. `HexCoord` es `Copy`, así que leer `pos.0` no mueve nada.

        let mut ocupante_destino: Option<(Entity, bool)> = None;
        let mut pos_activa_actual = None;
        let mut bando_activo = true;
        let mut rango_activo = 1; // Alcance de ataque de la activa (doc 013)

        for (entidad, pos, _, perfil) in query_unidades.iter() {
            // El `else if` es a propósito: la casilla destino nunca puede ser la de
            // la propia unidad activa, así que las ramas son excluyentes.
            if entidad == entidad_activa {
                pos_activa_actual = Some(pos.0);
                bando_activo = perfil.bando_jugador;
                rango_activo = perfil.rango_ataque;
            } else if pos.0 == evento.destino {
                ocupante_destino = Some((entidad, perfil.bando_jugador));
            }
        }

        // Si la activa no tiene posición (borrada del mundo pero aún en la cola —
        // pendiente doc 011), no hay origen del que partir: se descarta la orden.
        let Some(origen) = pos_activa_actual else {
            continue;
        };

        // `distancia_a` es la métrica cúbica: max(|dq|, |dr|, |ds|), sin raíces.
        let distancia = origen.distancia_a(&evento.destino);

        // 3. Evaluamos la acción según si hay un enemigo o si es un movimiento
        match ocupante_destino {
            // CASO A: Hay un ENEMIGO en el destino -> comprobamos rango_ataque (doc 013)
            Some((entidad_enemiga, bando_ocupante)) if bando_ocupante != bando_activo => {
                let rango_efectivo = entorno.calcular_rango_efectivo(rango_activo);
                if distancia > rango_efectivo {
                    tracing::info!(
                        "🌙 Objetivo fuera de visión/alcance actual (distancia: {}, Rango efectivo: {})",
                        distancia,
                        rango_efectivo
                    );
                    continue;
                }

                if let Ok((_, _, mut pa, _)) = query_unidades.get_mut(entidad_activa) {
                    if pa.actuales < 1 {
                        tracing::info!("🚫 ¡Sin Puntos de Acción para atacar!");
                        continue;
                    }
                    pa.actuales -= 1;
                    // GDD 03: 1 = cuerpo a cuerpo, 2+ = distancia. La rama cubre los
                    // dos: una unidad de cuerpo a cuerpo (rango 1) también ataca por
                    // aquí, a distancia 1.
                    if distancia == 1 {
                        tracing::info!("⚔️ ¡Ataque cuerpo a cuerpo lanzado!");
                    } else {
                        tracing::info!("🏹 ¡Disparo a distancia ({} casillas) lanzado!", distancia);
                    }
                    eventos_ataque.write(EventoAtaque {
                        atacante: entidad_activa,
                        defensor: entidad_enemiga,
                        es_contraataque: false,
                    });
                }
            }
            // CASO B: casilla vacía -> ruta óptima con A* (doc 020), esquivando ocupadas
            None => {
                // Recopilamos todas las casillas ocupas por otras unidades como obstáculos
                let mut ocupadas = HashSet::new();
                for (ent, pos, _, _) in query_unidades.iter() {
                    if ent != entidad_activa {
                        ocupadas.insert(pos.0);
                    }
                }
                // Ejecutamos A*
                match calcular_ruta_hexagonal(origen, evento.destino, &tablero, &entorno, &ocupadas)
                {
                    Some((ruta, coste_pa)) => {
                        if let Ok((_, mut posicion, mut pa, _)) =
                            query_unidades.get_mut(entidad_activa)
                        {
                            if pa.actuales >= coste_pa {
                                posicion.0 = evento.destino;
                                pa.actuales -= coste_pa;
                                tracing::info!(
                                    "🧭 Ruta A* ejecutada ({} pasos): {:?} | Coste: {} PA | Restantes: {}",
                                    ruta.len() - 1,
                                    ruta,
                                    coste_pa,
                                    pa.actuales
                                );
                            } else {
                                tracing::info!(
                                    "🚫 Ruta válida ({} PA necesarios), pero solo tienes {} PA.",
                                    coste_pa,
                                    pa.actuales
                                );
                            }
                        }
                    }
                    None => {
                        tracing::info!(
                            "⛔ No existe ningún camino posible hacia {:?}",
                            evento.destino
                        );
                    }
                }
            }

            // CASO C: Ocupada por un ALIADO
            Some(_) => {
                tracing::info!("🛡️ Casilla bloqueada por una unidad aliada.");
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

/// Sistema Update (doc 011): retira de la `ColaIniciativa` a las unidades
/// eliminadas y reajusta `indice_actual` para evitar el *index out of bounds* y
/// los turnos fantasma de una unidad muerta. Cierra la deuda 12 del mapa ECS:
/// antes `gestionar_bajas` despawneaba pero la cola se quedaba con la entidad.
///
/// Los tres casos de reajuste vienen del doc 011 §3:
/// 1. la víctima iba **antes** que la activa → la lista se corre a la izquierda
///    y el índice resta 1 (la activa conserva su turno);
/// 2. la víctima era la **última** (o el índice quedó fuera de la lista) → el
///    índice vuelve a 0 y se emite `EventoFinRondaGlobal` (cierre de ronda);
/// 3. la cola queda **vacía** → índice a 0 y salida temprana, sin cierre de
///    ronda (nadie a quien recargar).
///
/// Una víctima que no está en la cola (borrada dos veces, o ajena a la línea
/// de tiempo) no toca nada: el `position` devuelve `None` y el bucle sigue.
pub fn limpiar_cola_iniciativa(
    mut eventos_muerte: MessageReader<EventoUnidadEliminada>,
    mut eventos_fin_ronda: MessageWriter<EventoFinRondaGlobal>,
    mut cola: ResMut<ColaIniciativa>,
) {
    for evento in eventos_muerte.read() {
        // 1. Buscamos en qué posición de la fila estaba la unidad derrotada
        if let Some(posicion_victima) = cola
            .orden_unidades
            .iter()
            .position(|&e| e == evento.victima)
        {
            // 2. La expulsamos de la lista de iniciativa
            cola.orden_unidades.remove(posicion_victima);
            tracing::info!(
                "🗑️ Unidad {:?} retirada de la cola de iniciativa.",
                evento.victima
            );

            // Si ya no queda nadie vivo en el mapa, detenemos el ajuste
            if cola.orden_unidades.is_empty() {
                cola.indice_actual = 0;
                return;
            }

            // 3. Ajustamos el puntero del turno actual según dónde estaba la víctima
            if posicion_victima < cola.indice_actual {
                // La víctima iba ANTES que la unidad activa:
                // Al borrarse, toda la lista se corre un lugar a la izquierda,
                // así que restamos 1 al índice para seguir apuntando a la unidad correcta.
                cola.indice_actual -= 1;
            } else if cola.indice_actual >= cola.orden_unidades.len() {
                // La víctima era la ÚLTIMA de la lista y era su turno (o el índice quedó fuera):
                // Reiniciamos la cola al principio y disparamos el cierre de ronda global.
                cola.indice_actual = 0;
                tracing::info!("🔄 Última unidad de la cola eliminada. Cerrando ronda global...");
                eventos_fin_ronda.write(EventoFinRondaGlobal);
            }
        }
    }
}

/// Despliega una oleada enemiga escalada según el nivel de mapa actual de la campaña
pub fn generar_oleada_enemiga(
    commands: &mut Commands,
    nivel_mapa: u32,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    // Nivel de escalado (0 en el primer mapa, 1 en el segundo, etc.)
    let escalado = nivel_mapa.saturating_sub(1) as i32;
    let bono_vida = escalado * 15;
    let bono_dano = escalado * 3;

    // Ficha y material del enemigo: un único círculo rojo compartido por toda la
    // oleada (mismo contrato de recursos que la reserva y el enemigo del doc 010).
    let ficha_enemiga = meshes.add(Circle::new(RADIO_HEXAGONO * 0.45));
    let color_enemigo = materials.add(Color::srgb(0.9, 0.2, 0.2)); // Rojo

    // 2. Guerrero Orco Principal (Siempre presente en cualquier nivel)
    let pixel_orco = HexCoord::new(2, -3).a_pixel(RADIO_HEXAGONO);
    commands.spawn((
        Unidad,
        PosicionHex(HexCoord::new(2, -3)),
        Estadisticas {
            vida_actual: 85 + bono_vida,
            vida_maxima: 85 + bono_vida,
            velocidad: 11,
        },
        PuntosAccion {
            actuales: 2,
            maximos: 2,
        },
        EconomiaUnidad {
            costo_mantenimiento: 0,
            es_heroe: false,
        },
        PerfilCombate {
            bando_jugador: false,
            dano_base: 18 + bono_dano,
            defensa_base: 6 + escalado,
            rango_ataque: 1,
            rasgos: vec![RasgoCombate::InfanteriaLigera],
        },
        Experiencia::default(),
        Elevacion::Llanura, // zona segura del GDD 01: siempre llanura
        Mesh2d(ficha_enemiga.clone()),
        MeshMaterial2d(color_enemigo.clone()),
        Transform::from_xyz(pixel_orco.x, pixel_orco.y, 10.0),
    ));

    // 2. Explorador Trasgo (Siempre presente en cualquier nivel)
    let pixel_trasgo = HexCoord::new(1, -3).a_pixel(RADIO_HEXAGONO);
    commands.spawn((
        Unidad,
        PosicionHex(HexCoord::new(1, -3)),
        Estadisticas {
            vida_actual: 65 + bono_vida,
            vida_maxima: 65 + bono_vida,
            velocidad: 16,
        },
        PuntosAccion {
            actuales: 2,
            maximos: 2,
        },
        EconomiaUnidad {
            costo_mantenimiento: 0,
            es_heroe: false,
        },
        PerfilCombate {
            bando_jugador: false,
            dano_base: 16 + bono_dano,
            defensa_base: 4 + escalado,
            rango_ataque: 1,
            rasgos: vec![RasgoCombate::InfanteriaLigera],
        },
        Experiencia::default(),
        Elevacion::Llanura,
        Mesh2d(ficha_enemiga.clone()),
        MeshMaterial2d(color_enemigo.clone()),
        Transform::from_xyz(pixel_trasgo.x, pixel_trasgo.y, 10.0),
    ));

    // 3. Arquero Esqueleto (Se añade a partir del Mapa Nivel 2)
    if nivel_mapa >= 2 {
        let pixel_esqueleto = HexCoord::new(3, -3).a_pixel(RADIO_HEXAGONO);
        commands.spawn((
            Unidad,
            PosicionHex(HexCoord::new(3, -3)),
            Estadisticas {
                vida_actual: 60 + bono_vida,
                vida_maxima: 60 + bono_vida,
                velocidad: 14,
            },
            PuntosAccion {
                actuales: 2,
                maximos: 2,
            },
            EconomiaUnidad {
                costo_mantenimiento: 0,
                es_heroe: false,
            },
            PerfilCombate {
                bando_jugador: false,
                dano_base: 17 + bono_dano,
                defensa_base: 3 + escalado,
                rango_ataque: 2, // Dispara a 2 hexágonos de distancia
                rasgos: vec![RasgoCombate::Distancia],
            },
            Experiencia::default(),
            Elevacion::Llanura,
            Mesh2d(ficha_enemiga.clone()),
            MeshMaterial2d(color_enemigo.clone()),
            Transform::from_xyz(pixel_esqueleto.x, pixel_esqueleto.y, 10.0),
        ));
    }

    // 4. Caudillo Blindado (Se añade a partir del Mapa Nivel 3)
    if nivel_mapa >= 3 {
        let pixel_caudillo = HexCoord::new(0, -2).a_pixel(RADIO_HEXAGONO);
        commands.spawn((
            Unidad,
            PosicionHex(HexCoord::new(0, -2)),
            Estadisticas {
                vida_actual: 110 + bono_vida,
                vida_maxima: 110 + bono_vida,
                velocidad: 9,
            },
            PuntosAccion {
                actuales: 2,
                maximos: 2,
            },
            EconomiaUnidad {
                costo_mantenimiento: 0,
                es_heroe: false,
            },
            PerfilCombate {
                bando_jugador: false,
                dano_base: 22 + bono_dano,
                defensa_base: 10 + escalado,
                rango_ataque: 1,
                rasgos: vec![RasgoCombate::InfanteriaLigera],
            },
            Experiencia::default(),
            Elevacion::Llanura,
            Mesh2d(ficha_enemiga.clone()),
            MeshMaterial2d(color_enemigo.clone()),
            Transform::from_xyz(pixel_caudillo.x, pixel_caudillo.y, 10.0),
        ));
    }

    tracing::info!(
        "👹 Oleada enemiga desplegada para Mapa Nivel {} (+{} PV / +{} Daño).",
        nivel_mapa,
        bono_vida,
        bono_dano
    );
}

/// Sistema Startup/F9: carga la partida guardada (si existe) y despliega la reserva en el tablero
/// (movido desde `save_system.rs`: el despliegue pertenece a la lógica de juego, no a la persistencia)
pub fn desplegar_desde_reserva(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut campana: ResMut<DatosCampana>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    tablero: Res<TableroTactico>,
) {
    // 1. Leemos el archivo guardado en disco
    if let Ok(contenido_texto) = fs::read_to_string(RUTA_GUARDADO) {
        if let Ok(datos_leidos) = ron::from_str::<DatosCampana>(&contenido_texto) {
            *campana = datos_leidos;
            tesoreria.dinero = campana.oro_tesoreria;
            tracing::info!(
                "📂 Partida cargada para despliegue (Mapa {}).",
                campana.nivel_mapa_actual
            );
        }
    }
    generar_oleada_enemiga(&mut commands, campana.nivel_mapa_actual, &mut meshes, &mut materials);

    desplegar_reserva_en_tablero(commands, meshes, materials, campana, tesoreria, tablero);
}

/// Sistema `OnExit(Victoria)` (doc 030, plan 094): spawnea la oleada escalada del mapa nuevo.
/// Sin ella la campaña se estanca desde el mapa 2: `verificar_fin_batalla` solo se dispara con
/// `RemovedComponents<Unidad>` y un tablero sin enemigos no ofrece combate que ganar.
pub fn generar_oleada_mapa_nuevo(
    mut commands: Commands,
    campana: Res<DatosCampana>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    generar_oleada_enemiga(
        &mut commands,
        campana.nivel_mapa_actual,
        &mut meshes,
        &mut materials,
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment_system::{ClimaActual, MomentoDia};
    use bevy::MinimalPlugins;

    /// Crea una App mínima de test (sin ventana ni audio) con los recursos globales.
    /// Cada test registra con `add_systems` el sistema concreto que ejerce.
    fn app_base() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ColaIniciativa>()
            .init_resource::<TesoreriaJugador>()
            .init_resource::<TableroTactico>()
            // `sistema_movimiento_tactico` firma `Res<EntornoBatalla>` (doc 014 §3):
            // sin este init la validación de parámetros paniquea. Arranca en
            // Día·Despejado → `calcular_rango_efectivo` devuelve el rango base y las
            // cifras históricas de los bloques 2-8 no cambian; el bloque 9 lo pisa a mano.
            .init_resource::<EntornoBatalla>()
            .add_message::<EventoOrdenMovimiento>()
            .add_message::<EventoFinTurno>()
            .add_message::<EventoFinRondaGlobal>()
            .add_message::<EventoAtaque>()
            .add_message::<EventoUnidadEliminada>();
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
        con_casilla_terreno(app, casilla, TipoTerreno::Llanura);
    }

    /// Variante de `con_casilla` con terreno a medida: el bloque 10 (movimiento A*)
    /// necesita bosques/montañas/aguas para cobrar el coste real de la ruta.
    fn con_casilla_terreno(app: &mut App, casilla: HexCoord, terreno: TipoTerreno) {
        app.world_mut()
            .resource_mut::<TableroTactico>()
            .casillas
            .insert(casilla, terreno);
    }

    /// Perfil de combate con alcance personalizado: el mismo andamiaje que `perfil`,
    /// pero permite fijar `rango_ataque` (doc 013). Lo usan los tests del bloque 8
    /// para levantar arqueros (rango 2) y probar la puerta de alcance del CASO A.
    fn perfil_con_rango(bando_jugador: bool, rango_ataque: u32) -> PerfilCombate {
        PerfilCombate {
            dano_base: 10,
            defensa_base: 5,
            rango_ataque,
            rasgos: vec![],
            bando_jugador,
        }
    }

    /// Perfil de combate de prueba (cuerpo a cuerpo, alcance 1): la Query del
    /// movimiento exige `PerfilCombate` y lee `bando_jugador` para decidir si el
    /// ocupante del destino es aliado (bloquea, CASO C) o enemigo (ataca si cabe en
    /// el rango, CASO A). No deriva `Default`: los 5 campos se construyen a mano con
    /// números de test (la resolución del daño vive en la batería de combate, no aquí).
    fn perfil(bando_jugador: bool) -> PerfilCombate {
        perfil_con_rango(bando_jugador, 1)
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

    /// Espía de `EventoAtaque`: cuenta los ataques que nacen en el frame y guarda el
    /// último par (atacante, defensor) para asertar sobre las entidades concretas.
    #[derive(Resource, Default)]
    struct AtaquesDetectados {
        cantidad: u32,
        ultimo: Option<(Entity, Entity)>,
    }

    fn contador_ataques(
        mut contador: ResMut<AtaquesDetectados>,
        mut lector: MessageReader<EventoAtaque>,
    ) {
        for evento in lector.read() {
            contador.cantidad += 1;
            contador.ultimo = Some((evento.atacante, evento.defensor));
        }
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

    /// App de los tests de ocupación del destino y rango de ataque: `app_base` + el
    /// espía de ataques inicializado (el movimiento emite `EventoAtaque` en el CASO
    /// A). La usan los bloques 6 y 8.
    fn app_movimiento() -> App {
        let mut app = app_base();
        app.init_resource::<AtaquesDetectados>();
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
                perfil(true),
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
                perfil(true),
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
                perfil(true),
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
                perfil(true),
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

    /// Doc 020: la casilla sí existe en el mapa pero no es vecina (distancia 2): la rama
    /// ⚠️ del paso a paso desapareció — ahora A* traza la ruta y, con PA de sobra, la
    /// activa salta al destino pagando 2 PA (1 por cada llanura entrado).
    #[test]
    fn destino_no_adyacente_se_recorre_con_astar() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(-1, 3);
        let vecina = origen.obtener_vecino(0);
        let destino = vecina.obtener_vecino(0); // dos pasos en la misma direccion: distancia 2
        con_casilla(&mut app, vecina); // la intermedia debe existir para que A* la pise
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 4,
                    maximos: 4,
                },
                perfil(true),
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
        assert_eq!(pos.0, destino, "A* reaches distance 2 with a single click");
        assert_eq!(pa.actuales, 2, "and pays 1 PA per plain entered");
    }

    // ------------------------------------------------------------------
    // Bloque 10 — Movimiento A* (doc 020): el CASO B cobra PA por terreno
    // ------------------------------------------------------------------

    /// Movimiento de varios pasos en un clic: la cadena de 3 llanuras cuesta 3 PA
    /// (las entradas) y la unidad salta al destino —sin pasar por las intermedias—;
    /// la animación paso a paso es el doc 042, todavía futuro.
    #[test]
    fn movimiento_a_distancia_varias_casillas_gasta_coste_total() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        let destino = HexCoord::new(3, 0);
        for q in 1..=3 {
            con_casilla(&mut app, HexCoord::new(q, 0)); // la cadena completa, para que A* la pise
        }
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 5,
                    maximos: 5,
                },
                perfil(true),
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
        assert_eq!(pos.0, destino, "un clic cubre 3 casillas");
        assert_eq!(pa.actuales, 2, "coste 3 = 3 entradas × 1 PA");
    }

    /// Terreno y clima entran en el coste del movimiento: la ruta por bosque paga
    /// 2 PA despejado y 3 PA bajo la lluvia (barro, GDD 01); el sistema los hereda
    /// de `calcular_ruta_hexagonal`.
    #[test]
    fn movimiento_cobra_el_terreno_y_el_clima() {
        for (clima, restantes) in [
            (ClimaActual::Despejado, 2), // bosque 2 + llanura 1 = 3; 5 - 3 = 2
            (ClimaActual::Lluvia, 1),    // bosque embarrado 3 + 1 = 4; 5 - 4 = 1
        ] {
            let mut app = app_base();
            app.world_mut().resource_mut::<EntornoBatalla>().clima = clima;
            app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
            let origen = HexCoord::new(0, 0);
            let destino = HexCoord::new(2, 0);
            con_casilla(&mut app, origen);
            con_casilla_terreno(&mut app, HexCoord::new(1, 0), TipoTerreno::Bosque);
            con_casilla(&mut app, destino);
            app.world_mut().insert_resource(OrdenPendiente(destino));
            let unidad = app
                .world_mut()
                .spawn((
                    Unidad,
                    PosicionHex(origen),
                    PuntosAccion {
                        actuales: 5,
                        maximos: 5,
                    },
                    perfil(true),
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
            assert_eq!(pos.0, destino, "la ruta llega también con {clima:?}");
            assert_eq!(pa.actuales, restantes, "bosque+llanura con {clima:?}");
        }
    }

    /// Rama 🚫: ruta válida pero con PA de menos — la unidad se queda donde está y
    /// los PA ni se tocan (el gasto no es parcial).
    #[test]
    fn pa_insuficientes_para_la_ruta_no_mueve() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        let destino = HexCoord::new(2, 0);
        con_casilla(&mut app, origen);
        con_casilla(&mut app, HexCoord::new(1, 0)); // llanura: 1 PA
        con_casilla_terreno(&mut app, destino, TipoTerreno::Montana); // +2 PA = 3 en total
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 5,
                },
                perfil(true),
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
        assert_eq!(pos.0, origen, "sin PA suficiente la ruta no se ejecuta");
        assert_eq!(pa.actuales, 2, "y los PA se quedan intactos");
    }

    /// Rama ⛔: el destino existe en el tablero pero está aislado (ningún vecino
    /// registrado): A* no encuentra camino y la orden se descarta sin gastar PA.
    #[test]
    fn destino_inalcanzable_no_mueve() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        let destino = HexCoord::new(3, -3); // existe, pero nadie la conecta
        con_casilla(&mut app, origen);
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
                perfil(true),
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
        assert_eq!(pos.0, origen, "sin camino no hay movimiento");
        assert_eq!(pa.actuales, 2, "y la orden ⛔ no gasta PA");
    }

    /// Aliado en el único corredor: el rodeo sería agua, así que la ruta es
    /// imposible → ⛔, sin mover y sin gastar PA. Las ocupadas son la otra mitad
    /// del «rodeo» del GDD 07.
    #[test]
    fn aliado_en_corredor_unico_aborta_con_none() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        let destino = HexCoord::new(2, 0);
        con_casilla(&mut app, origen);
        con_casilla(&mut app, HexCoord::new(1, 0)); // corredor, lo pisa el aliado
        con_casilla(&mut app, destino);
        con_casilla_terreno(&mut app, HexCoord::new(1, -1), TipoTerreno::Agua); // sin rodeo
        con_casilla_terreno(&mut app, HexCoord::new(2, -1), TipoTerreno::Agua);
        let aliada = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(HexCoord::new(1, 0)),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true),
            ))
            .id();
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 3,
                    maximos: 3,
                },
                perfil(true),
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa, aliada];
        app.world_mut().insert_resource(OrdenPendiente(destino));

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("componente PosicionHex");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("componente PuntosAccion");
        assert_eq!(pos.0, origen, "el aliado corta el único corredor");
        assert_eq!(pa.actuales, 3, "y la orden ⛔ no gasta PA");
    }

    /// Mismo corredor, pero con rodeo transitable: A* esquiva al aliado por
    /// `(1,-1)` y `(2,-1)` y paga 3 PA (1+1+1), más que los 2 del directo: el coste
    /// delata que el rodeo ocurrió.
    #[test]
    fn rodeo_por_llanura_consume_mas_pa() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        let destino = HexCoord::new(2, 0);
        con_casilla(&mut app, origen);
        con_casilla(&mut app, HexCoord::new(1, 0)); // bloqueado por el aliado
        con_casilla(&mut app, destino);
        con_casilla(&mut app, HexCoord::new(1, -1)); // rodeo por el sur
        con_casilla(&mut app, HexCoord::new(2, -1));
        let aliada = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(HexCoord::new(1, 0)),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true),
            ))
            .id();
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 3,
                    maximos: 3,
                },
                perfil(true),
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa, aliada];
        app.world_mut().insert_resource(OrdenPendiente(destino));

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("componente PosicionHex");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("componente PuntosAccion");
        assert_eq!(pos.0, destino, "el rodeo llega al destino");
        assert_eq!(pa.actuales, 0, "rodeo 1+1+1 = 3 PA, no los 2 del directo");
    }

    /// Orden a la propia casilla: el `else-if` del ocupante excluye a la activa, así
    /// que cae en el CASO B con `inicio == destino`: A* devuelve la ruta trivial de
    /// coste 0 — la unidad «se mueve» a donde ya está y no gasta PA.
    #[test]
    fn orden_a_la_propia_casilla_no_cobra_nada() {
        let mut app = app_base();
        app.add_systems(Update, (emisor_orden, sistema_movimiento_tactico).chain());
        let origen = HexCoord::new(0, 0);
        con_casilla(&mut app, origen);
        app.world_mut().insert_resource(OrdenPendiente(origen));
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true),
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
        assert_eq!(pos.0, origen, "se queda en su casilla");
        assert_eq!(pa.actuales, 2, "la ruta trivial de coste 0 no cobra");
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
                perfil(true),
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
                perfil(true),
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
                perfil(true),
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
                perfil(true),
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

    // ---- Bloque 6: ocupación del destino (CASO C aliado / CASO A enemigo) ----

    /// CASO C: el destino lo ocupa un ALIADO (mismo `bando_jugador`): la activa
    /// no se mueve, no gasta PA y no emite ningún `EventoAtaque`. Fija el guard del
    /// match que compara bandos: sin él, las fichas aliadas se atravesarían unas
    /// sobre otras o el clic las empujaría.
    #[test]
    fn destino_con_aliado_bloquea_sin_gastar_pa() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        let origen = HexCoord::new(1, -2);
        let destino = origen.obtener_vecino(1); // Este
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true),
            ))
            .id();
        let aliada = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true), // mismo bando: aliada
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, origen, "el aliado bloquea la casilla: no se mueve");
        assert_eq!(pa.actuales, 2, "el bloqueo no gasta PA");
        assert_eq!(
            app.world()
                .get::<PosicionHex>(aliada)
                .expect("PosicionHex de la aliada")
                .0,
            destino,
            "la aliada sigue en su casilla"
        );
        assert_eq!(
            app.world().resource::<AtaquesDetectados>().cantidad,
            0,
            "un aliado nunca dispara un EventoAtaque"
        );
    }

    /// CASO A: el destino lo ocupa un ENEMIGO a distancia 1 (cabe en cualquier rango
    /// ≥ 1): la activa no se mueve, gasta 1 PA y emite exactamente un `EventoAtaque`
    /// con las entidades correctas (la activa como atacante, la enemiga como
    /// defensora). Al enemigo no se le pisa: se le ataca. La resolución del daño
    /// vive en `procesar_combate` (batería de combate); aquí solo se fija el emisor.
    #[test]
    fn destino_con_enemigo_ataca_en_lugar_de_mover() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        let origen = HexCoord::new(-2, 3);
        let destino = origen.obtener_vecino(1); // Este
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true),
            ))
            .id();
        let enemiga = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(false), // bando enemigo
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, origen, "al enemigo no se le pisa: se le ataca");
        assert_eq!(pa.actuales, 1, "el ataque contextual gasta 1 PA");
        let ataques = app.world().resource::<AtaquesDetectados>();
        assert_eq!(ataques.cantidad, 1, "exactamente un EventoAtaque");
        assert_eq!(
            ataques.ultimo,
            Some((activa, enemiga)),
            "atacante = la activa, defensora = la enemiga"
        );
    }

    /// CASO A con rango 1 (cuerpo a cuerpo): un enemigo a distancia 2 queda fuera
    /// de alcance — sin ataque, sin PA gastado y sin mover. Fija la puerta
    /// `distancia ≤ rango_ataque` del doc 013 **dentro** del CASO A: el arquero con
    /// rango 2 sí dispara a distancia 2 (bloque 8); lo que un melee no puede es
    /// caminar hasta el enemigo.
    #[test]
    fn cuerpo_a_cuerpo_no_alcanza_a_distancia_2() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        let origen = HexCoord::new(0, 0);
        let vecina = origen.obtener_vecino(0);
        let destino = vecina.obtener_vecino(0); // dos pasos: distancia 2
        con_casilla(&mut app, vecina);
        con_casilla(&mut app, destino); // el limite que falla es el alcance, no la existencia
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true),
            ))
            .id();
        let enemiga = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(false), // bando enemigo, pero a distancia 2
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, origen, "sin mover: la orden cae por alcance");
        assert_eq!(pa.actuales, 2, "y sin gastar PA");
        assert_eq!(
            app.world().resource::<AtaquesDetectados>().cantidad,
            0,
            "el rango 1 no alcanza la distancia 2"
        );
        // La enemiga ni siquiera entra en las aserciones de posición: nadie la tocó.
        assert!(app.world().get::<PosicionHex>(enemiga).is_some());
    }

    /// La puerta de PA vive dentro del CASO A (después de la comprobación de
    /// alcance): con 0 PA y un enemigo adyacente no hay ataque — sin mover, sin
    /// gastar y sin mensaje. El CASO B tiene la suya: `movimiento_sin_puntos_no_actua`.
    #[test]
    fn sin_pa_no_hay_ataque_contextual() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        let origen = HexCoord::new(2, -1);
        let destino = origen.obtener_vecino(1); // Este
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 0,
                    maximos: 2,
                },
                perfil(true),
            ))
            .id();
        let enemiga = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(false), // bando enemigo, adyacente
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, origen, "sin PA no se hace nada");
        assert_eq!(pa.actuales, 0, "y nada se gasta");
        assert_eq!(
            app.world().resource::<AtaquesDetectados>().cantidad,
            0,
            "sin PA no hay ataque contextual"
        );
        assert!(app.world().get::<PosicionHex>(enemiga).is_some());
    }

    /// Puerta nueva del WIP: la unidad activa está en la cola pero ya no tiene
    /// `PosicionHex` (borrada del mundo, pendiente doc 011): no hay origen del que
    /// partir, la orden se descarta sin panic y sin tocar a nadie
    /// (`let Some(origen) = pos_activa_actual else { continue }`).
    #[test]
    fn unidad_activa_sin_posicion_descarta_la_orden() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        let destino = HexCoord::new(4, -4).obtener_vecino(1); // Este
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        // La activa: en la cola con perfil y PA, pero SIN PosicionHex.
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true),
            ))
            .id();
        // Testigo lejos: comprueba que la orden descartada no mueve a nadie más.
        let testigo = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(HexCoord::new(-4, 4)),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true),
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa, testigo];
        // `indice_actual = 0` (por defecto): la orden es para la activa sin posición.

        app.update(); // no debe panicar

        assert!(
            app.world().get::<PosicionHex>(activa).is_none(),
            "sin posición no hay origen del que partir"
        );
        assert_eq!(
            app.world()
                .get::<PuntosAccion>(activa)
                .expect("PA de la activa")
                .actuales,
            2,
            "la orden descartada no gasta PA"
        );
        assert_eq!(
            app.world()
                .get::<PosicionHex>(testigo)
                .expect("PosicionHex del testigo")
                .0,
            HexCoord::new(-4, 4),
            "la testigo no se entera"
        );
        assert_eq!(
            app.world().resource::<AtaquesDetectados>().cantidad,
            0,
            "sin activa con posición no hay ataque"
        );
    }

    // ========================================================================
    // Bloque 7 — Limpieza de cola de iniciativa (`limpiar_cola_iniciativa`, doc 011)
    // ========================================================================

    /// Muertes pendientes de emitir: mismo patrón que `FinsDeTurnoPendientes` —
    /// un recurso con las parejas (víctima, asesino) y un sistema que escribe los
    /// `EventoUnidadEliminada` delante de `limpiar_cola_iniciativa` y se quita de
    /// en medio, para que la muerte no se repita en fotogramas siguientes.
    #[derive(Resource)]
    struct MuertesPendientes(Vec<(Entity, Entity)>);

    fn emisor_muerte(
        mut commands: Commands,
        pendientes: Option<Res<MuertesPendientes>>,
        mut escritor: MessageWriter<EventoUnidadEliminada>,
    ) {
        if let Some(p) = pendientes {
            for (victima, asesino) in p.0.iter().copied() {
                escritor.write(EventoUnidadEliminada { victima, asesino });
            }
            commands.remove_resource::<MuertesPendientes>();
        }
    }

    /// Spawnea una unidad mínima (marcador + estadísticas) y devuelve su `Entity`:
    /// la limpieza solo necesita identidades en la cola, no componentes de combate.
    fn unidad_de_cola(app: &mut App) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual: 10,
                    vida_maxima: 10,
                    velocidad: 5,
                },
            ))
            .id()
    }

    /// App del bloque 7: gatillo de muertes → limpieza → espía de fin de ronda,
    /// encadenados para que el espía vea en el mismo fotograma lo que emita la
    /// limpieza (cursor por sistema de `MessageReader`).
    fn app_limpieza() -> App {
        let mut app = app_base();
        app.init_resource::<FinsDeRondaDetectados>();
        app.add_systems(
            Update,
            (
                emisor_muerte,
                limpiar_cola_iniciativa,
                contador_fins_de_ronda,
            )
                .chain(),
        );
        app
    }

    /// Caso 1 del doc 011 §3: la víctima iba **detrás** de la activa (índice 0,
    /// víctima en la posición 1). La lista se encoge pero el índice no cambia:
    /// la activa conserva el turno y no se emite cierre de ronda.
    #[test]
    fn retira_a_la_victima_del_medio_sin_tocar_el_indice() {
        let mut app = app_limpieza();
        let a = unidad_de_cola(&mut app);
        let b = unidad_de_cola(&mut app);
        let c = unidad_de_cola(&mut app);
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![a, b, c];
        app.insert_resource(MuertesPendientes(vec![(b, a)]));

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.orden_unidades,
            vec![a, c],
            "la víctima sale de la cola y las demás conservan su orden"
        );
        assert_eq!(cola.indice_actual, 0, "la activa sigue con el turno");
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            0,
            "no hay cierre de ronda: quedan vivas otras unidades"
        );
    }

    /// Caso 2 del doc 011 §3: la víctima estaba **antes** que la activa (índice 2,
    /// víctima en la posición 0). Al expulsarla la lista se corre a la izquierda y
    /// el índice resta 1: la activa (la misma entidad) conserva su turno.
    #[test]
    fn victima_antes_de_la_activa_recorrer_el_indice_un_lugar() {
        let mut app = app_limpieza();
        let a = unidad_de_cola(&mut app);
        let b = unidad_de_cola(&mut app);
        let c = unidad_de_cola(&mut app);
        let mut cola = app.world_mut().resource_mut::<ColaIniciativa>();
        cola.orden_unidades = vec![a, b, c];
        cola.indice_actual = 2; // el turno es del Soldado (c)
        drop(cola);
        app.insert_resource(MuertesPendientes(vec![(a, c)]));

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.orden_unidades,
            vec![b, c],
            "la víctima sale y c pasa a la posición 1"
        );
        assert_eq!(
            cola.indice_actual, 1,
            "el índice se corre un lugar para seguir apuntando a c"
        );
        assert_eq!(
            cola.orden_unidades[cola.indice_actual], c,
            "la activa conserva el turno tras el reajuste"
        );
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            0,
            "el reajuste no cierra la ronda"
        );
    }

    /// Caso 3 del doc 011 §3: la víctima era la **última** y estaba en su turno
    /// (índice = len − 1). La lista se encoge hasta que el índice queda fuera →
    /// vuelve a 0 y se emite `EventoFinRondaGlobal` (cierre de ronda y recarga).
    #[test]
    fn muere_la_ultima_en_su_turno_reinicia_y_emite_fin_de_ronda() {
        let mut app = app_limpieza();
        let a = unidad_de_cola(&mut app);
        let b = unidad_de_cola(&mut app);
        let c = unidad_de_cola(&mut app);
        let mut cola = app.world_mut().resource_mut::<ColaIniciativa>();
        cola.orden_unidades = vec![a, b, c];
        cola.indice_actual = 2; // el turno es de c, la última
        drop(cola);
        app.insert_resource(MuertesPendientes(vec![(c, b)]));

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(cola.orden_unidades, vec![a, b], "la última sale de la cola");
        assert_eq!(
            cola.indice_actual, 0,
            "el índice quedaba fuera de la lista: vuelve al principio"
        );
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            1,
            "cierre de ronda global: recarga de PA para los supervivientes"
        );
    }

    /// Borde: una muerte **ajena a la cola** (doble `EventoUnidadEliminada`, o una
    /// entidad que nunca entró en la línea de tiempo) no toca la lista ni el índice
    /// y no emite cierre de ronda: el `position` devuelve `None` y el bucle sigue.
    #[test]
    fn victima_ajena_a_la_cola_no_toca_nada() {
        let mut app = app_limpieza();
        let a = unidad_de_cola(&mut app);
        let b = unidad_de_cola(&mut app);
        let ajena = unidad_de_cola(&mut app); // spawneada pero NO en la cola
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![a, b];
        app.insert_resource(MuertesPendientes(vec![(ajena, a)]));

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.orden_unidades,
            vec![a, b],
            "una víctima que no está en la cola no la toca"
        );
        assert_eq!(cola.indice_actual, 0);
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            0,
            "sin reajuste real no hay cierre de ronda"
        );
    }

    /// Borde (rama de salida temprana del doc 011): la única unidad de la cola
    /// muere → la cola queda vacía, el índice va a 0 y el sistema **return** sin
    /// emitir `EventoFinRondaGlobal` (no hay nadie a quien recargar los PA).
    #[test]
    fn si_la_cola_queda_vacia_el_indice_va_a_cero_sin_cerrar_ronda() {
        let mut app = app_limpieza();
        let a = unidad_de_cola(&mut app);
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![a];
        app.insert_resource(MuertesPendientes(vec![(a, a)]));

        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert!(
            cola.orden_unidades.is_empty(),
            "la cola queda vacía tras la única muerte"
        );
        assert_eq!(cola.indice_actual, 0);
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            0,
            "cola vacía = salida temprana, sin cierre de ronda"
        );
    }

    // ---- Bloque 8: rango de ataque (`rango_ataque`, doc 013) ----
    //
    // El CASO A no solo golpea al vecino: el alcance lo marca el `rango_ataque` de
    // la activa (1 = cuerpo a cuerpo, 2+ = distancia, GDD 03). Estos tests levantan
    // un arquero (rango 2) con `perfil_con_rango` y fijan las tres fronteras del
    // alcance: dispara a la distancia máxima, no dispara más allá y también dispara
    // pegado. El movimiento sigue siendo paso a paso (CASO B): el rango no abre el
    // caminar. La cadena usa la dirección 0 (paso axial `+1 q`) y cada casilla de la
    // ruta se registra con `con_casilla` para que la puerta que se prueba sea el
    // alcance, no la existencia.

    /// El CASO A en su caso nuevo: un arquero (rango 2) dispara a un enemigo a
    /// distancia 2 — gasta 1 PA, emite el `EventoAtaque` con las entidades
    /// correctas y NO se mueve (el rango abre el ataque, no el caminar).
    #[test]
    fn arquero_dispara_a_distancia_dos() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        let origen = HexCoord::new(-1, 2);
        let paso = origen.obtener_vecino(0);
        let destino = paso.obtener_vecino(0); // dos pasos: distancia 2
        con_casilla(&mut app, paso);
        con_casilla(&mut app, destino); // la puerta que se prueba es el alcance, no la existencia
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil_con_rango(true, 2), // arquero: rango 2
            ))
            .id();
        let enemiga = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(false), // bando enemigo, a distancia 2
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, origen, "el arquero no se mueve para disparar");
        assert_eq!(pa.actuales, 1, "el disparo gasta 1 PA");
        let ataques = app.world().resource::<AtaquesDetectados>();
        assert_eq!(ataques.cantidad, 1, "exactamente un EventoAtaque");
        assert_eq!(
            ataques.ultimo,
            Some((activa, enemiga)),
            "atacante = el arquero, defensora = la enemiga"
        );
    }

    /// Frontera superior del alcance: un enemigo a distancia 3 (rango 2) queda
    /// fuera — sin ataque, sin PA gastado y sin mover. Sin este test, una cota
    /// `<=` cambiada por otra permitiría picar a cualquier distancia.
    #[test]
    fn arquero_no_dispara_fuera_de_rango() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        let origen = HexCoord::new(2, -2);
        let p1 = origen.obtener_vecino(0);
        let p2 = p1.obtener_vecino(0);
        let destino = p2.obtener_vecino(0); // tres pasos: distancia 3
        con_casilla(&mut app, p1);
        con_casilla(&mut app, p2);
        con_casilla(&mut app, destino); // la puerta que se prueba es el alcance, no la existencia
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil_con_rango(true, 2), // arquero: rango 2
            ))
            .id();
        let enemiga = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(false), // bando enemigo, a distancia 3
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, origen, "sin mover: la orden cae por alcance");
        assert_eq!(pa.actuales, 2, "y sin gastar PA");
        assert_eq!(
            app.world().resource::<AtaquesDetectados>().cantidad,
            0,
            "el rango 2 no alcanza la distancia 3"
        );
        assert!(app.world().get::<PosicionHex>(enemiga).is_some());
    }

    /// El rango cubre 1..=N: un arquero también dispara a un enemigo **adyacente**
    /// (distancia 1). Que el contraataque solo exista a distancia 1 lo fija
    /// `procesar_combate` (batería de combate, doc 012), no este sistema.
    #[test]
    fn arquero_ataca_tambien_a_distancia_uno() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        let origen = HexCoord::new(0, 3);
        let destino = origen.obtener_vecino(1); // adyacente: distancia 1
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil_con_rango(true, 2), // arquero: rango 2
            ))
            .id();
        let enemiga = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(false), // bando enemigo, adyacente
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, origen, "el arquero no se mueve para disparar");
        assert_eq!(pa.actuales, 1, "el disparo gasta 1 PA");
        let ataques = app.world().resource::<AtaquesDetectados>();
        assert_eq!(ataques.cantidad, 1, "exactamente un EventoAtaque");
        assert_eq!(
            ataques.ultimo,
            Some((activa, enemiga)),
            "atacante = el arquero, defensora = la enemiga"
        );
    }

    // ---- Bloque 9: alcance efectivo en el turno (doc 014 §3, GDD 06) ------------
    // El CASO A ya no compara contra el `rango_ataque` crudo del perfil: la puerta es
    // `entorno.calcular_rango_efectivo(rango_activo)`. Noche o Niebla recortan al
    // arquero (rango 2) a 1 casilla; el melee (rango base 1) se devuelve intacto por la
    // guarda `rango_base <= 1`; la lluvia **no** toca el alcance (sí el daño, batería de
    // combate bloque 6). El CASO B (caminar) no lee entorno: sigue siendo paso a paso.
    //
    // Escala común: el patrón del bloque 8 — `app_movimiento()` + cadena
    // `(emisor_orden, sistema_movimiento_tactico, contador_ataques)`, `OrdenPendiente`,
    // `con_casilla` en cada casilla de la ruta y cola con una sola activa. Ataque «sí» =
    // espía a 1 con `ultimo == (activa, enemiga)` y 1 PA gastado; descarte = espía a 0,
    // PA intactos y posición original.

    /// Fija el entorno de batalla antes de la orden: el sistema táctico lee
    /// `calcular_rango_efectivo` en el CASO A (doc 014 §3).
    fn fijar_entorno(app: &mut App, momento: MomentoDia, clima: ClimaActual) {
        let mut entorno = app.world_mut().resource_mut::<EntornoBatalla>();
        entorno.momento = momento;
        entorno.clima = clima;
    }

    /// La mitad negativa del doc 014 §3 en el turno: de noche la visibilidad cae y el
    /// arquero (rango 2) **no puede** picar a distancia 2 — sin ataque, sin PA gastado y
    /// sin mover. Sin este test, el recorte por `EntornoBatalla` podría no aplicarse y
    /// los arqueros seguirían disparando a plena noche como si no pasaran los ojos.
    #[test]
    fn la_noche_recorta_el_alcance_del_arquero_a_un_hexagono() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        fijar_entorno(&mut app, MomentoDia::Noche, ClimaActual::Despejado);
        let origen = HexCoord::new(-1, 2);
        let paso = origen.obtener_vecino(0);
        let destino = paso.obtener_vecino(0); // dos pasos: distancia 2
        con_casilla(&mut app, paso);
        con_casilla(&mut app, destino); // la puerta que se prueba es el alcance, no la existencia
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil_con_rango(true, 2), // arquero: rango base 2
            ))
            .id();
        let enemiga = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(false), // bando enemigo, a distancia 2
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(
            pos.0, origen,
            "sin mover: la orden cae por alcance efectivo"
        );
        assert_eq!(pa.actuales, 2, "y sin gastar PA");
        assert_eq!(
            app.world().resource::<AtaquesDetectados>().cantidad,
            0,
            "de noche el rango efectivo 1 no alcanza la distancia 2"
        );
        assert!(app.world().get::<PosicionHex>(enemiga).is_some());
    }

    /// La niebla aplica el mismo recorte que la noche (GDD 06): arquero a distancia 2
    /// con Día·Niebla → orden descartada. Sin este test, `Niebla` podría quedarse fuera
    /// de la condición del sistema y el clima dejaría de morder el alcance.
    #[test]
    fn la_niebla_recorta_el_alcance_del_arquero_igual_que_la_noche() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        fijar_entorno(&mut app, MomentoDia::Dia, ClimaActual::Niebla);
        let origen = HexCoord::new(2, -2);
        let paso = origen.obtener_vecino(0);
        let destino = paso.obtener_vecino(0); // dos pasos: distancia 2
        con_casilla(&mut app, paso);
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil_con_rango(true, 2),
            ))
            .id();
        // La enemiga existe como blanco del disparo que la niebla debe recortar;
        // este test no la inspecciona (afirma sobre la activa y el contador),
        // así que se spawn-ea sin guardar `Entity` (Bevy: omitir `.id()`).
        app.world_mut().spawn((
            Unidad,
            PosicionHex(destino),
            PuntosAccion {
                actuales: 2,
                maximos: 2,
            },
            perfil(false),
        ));
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, origen, "sin mover: la niebla recorta el alcance");
        assert_eq!(pa.actuales, 2, "y sin gastar PA");
        assert_eq!(
            app.world().resource::<AtaquesDetectados>().cantidad,
            0,
            "la niebla deja el rango efectivo en 1"
        );
    }

    /// Control positivo del recorte: de noche el rango efectivo es 1, así que el
    /// arquero **sí** dispara a un enemigo adyacente — 1 PA y 1 `EventoAtaque`. Sin
    /// este test, un `continue` de más en la rama climática dejaría al arquero mudo
    /// por completo y nadie lo notaría.
    #[test]
    fn de_noche_el_arquero_ataca_a_distancia_uno() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        fijar_entorno(&mut app, MomentoDia::Noche, ClimaActual::Despejado);
        let origen = HexCoord::new(0, 3);
        let destino = origen.obtener_vecino(1); // adyacente: distancia 1
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil_con_rango(true, 2),
            ))
            .id();
        let enemiga = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(false), // bando enemigo, adyacente
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, origen, "el arquero no se mueve para disparar");
        assert_eq!(pa.actuales, 1, "el disparo nocturno gasta 1 PA");
        let ataques = app.world().resource::<AtaquesDetectados>();
        assert_eq!(ataques.cantidad, 1, "exactamente un EventoAtaque");
        assert_eq!(
            ataques.ultimo,
            Some((activa, enemiga)),
            "atacante = el arquero, defensora = la enemiga"
        );
    }

    /// La guarda `rango_base <= 1` de `calcular_rango_efectivo` también vale en el
    /// sistema: con Noche + Niebla, el melee **no** se recorta (ya mide 1) y sigue
    /// atacando al vecino. El cuerpo a cuerpo no depende del clima (GDD 06).
    #[test]
    fn el_cuerpo_a_cuerpo_ignora_la_noche_y_la_niebla() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        fijar_entorno(&mut app, MomentoDia::Noche, ClimaActual::Niebla);
        let origen = HexCoord::new(3, 0);
        let destino = origen.obtener_vecino(0); // adyacente: distancia 1
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true), // melee: rango base 1
            ))
            .id();
        let enemiga = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(destino),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(false),
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pa.actuales, 1, "el melee ataca igual de noche y con niebla");
        let ataques = app.world().resource::<AtaquesDetectados>();
        assert_eq!(ataques.cantidad, 1, "exactamente un EventoAtaque");
        assert_eq!(
            ataques.ultimo,
            Some((activa, enemiga)),
            "el melee sigue golpeando al vecino"
        );
    }

    /// La lluvia resta **daño** (bloque 6 de la batería de combate), no alcance: de día
    /// con Lluvia el arquero (rango 2) dispara a distancia 2 como siempre. Si alguien
    /// metiera `Lluvia` en la condición del recorte, este test salta y obliga a
    /// justificarlo contra el GDD antes que el código.
    #[test]
    fn la_lluvia_no_recorta_el_alcance_del_arquero() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        fijar_entorno(&mut app, MomentoDia::Dia, ClimaActual::Lluvia);
        let origen = HexCoord::new(-2, 1);
        let paso = origen.obtener_vecino(0);
        let destino = paso.obtener_vecino(0); // dos pasos: distancia 2
        con_casilla(&mut app, paso);
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil_con_rango(true, 2),
            ))
            .id();
        // La enemiga es el blanco que la lluvia SÍ alcanza (no toca el alcance);
        // este test no la inspecciona (afirma sobre la activa y el contador),
        // así que se spawn-ea sin guardar `Entity` (Bevy: omitir `.id()`).
        app.world_mut().spawn((
            Unidad,
            PosicionHex(destino),
            PuntosAccion {
                actuales: 2,
                maximos: 2,
            },
            perfil(false),
        ));
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(
            pa.actuales, 1,
            "la lluvia no toca el alcance: dispara entero"
        );
        assert_eq!(
            app.world().resource::<AtaquesDetectados>().cantidad,
            1,
            "exactamente un EventoAtaque"
        );
    }

    /// El alcance efectivo solo abre/cierra el **ataque** (CASO A): el caminar (CASO B)
    /// no lee `EntornoBatalla` — de noche la unidad se mueve a la casilla vacía
    /// adyacente con normalidad. Sin este test, un refactor que metiera el rango
    /// efectivo en el movimiento congelaría el tablero nocturno sin que salta nada.
    #[test]
    fn la_noche_no_toca_el_caminar() {
        let mut app = app_movimiento();
        app.add_systems(
            Update,
            (emisor_orden, sistema_movimiento_tactico, contador_ataques).chain(),
        );
        fijar_entorno(&mut app, MomentoDia::Noche, ClimaActual::Despejado);
        let origen = HexCoord::new(0, -3);
        let destino = origen.obtener_vecino(1); // casilla vacía adyacente
        con_casilla(&mut app, destino);
        app.world_mut().insert_resource(OrdenPendiente(destino));
        let activa = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(origen),
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                perfil(true),
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![activa];

        app.update();

        let pos = app
            .world()
            .get::<PosicionHex>(activa)
            .expect("PosicionHex de la activa");
        let pa = app
            .world()
            .get::<PuntosAccion>(activa)
            .expect("PA de la activa");
        assert_eq!(pos.0, destino, "de noche también se camina al vecino");
        assert_eq!(pa.actuales, 1, "el paso cuesta 1 PA");
        assert_eq!(
            app.world().resource::<AtaquesDetectados>().cantidad,
            0,
            "mover no genera ataques"
        );
    }

    // ---- Bloque 11: oleada enemiga escalada (doc 030, plan 094) -------------

    /// App con los recursos que exige `generar_oleada_enemiga` /
    /// `generar_oleada_mapa_nuevo`: los dos `Assets` de la cadena de spawn
    /// (ficha y material rojo de la oleada) más `DatosCampana` para el sistema
    /// de la cadena `OnExit(Victoria)`.
    fn app_oleada(nivel_mapa: u32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .insert_resource(DatosCampana {
                nivel_mapa_actual: nivel_mapa,
                ..default()
            });
        app
    }

    /// Entidad enemiga de la oleada que arranca en `coord` (una sola tropa por
    /// casilla de despliegue, así que el filtro identifica una sola).
    fn enemiga_en(app: &mut App, coord: HexCoord) -> Entity {
        let mut query = app
            .world_mut()
            .query_filtered::<(Entity, &PosicionHex), With<Unidad>>();
        let mut encontrados = query.iter(app.world()).filter(|(_, pos)| pos.0 == coord);
        let (entidad, _) = encontrados
            .next()
            .expect("la oleada debe desplegar una tropa en la casilla");
        assert!(
            encontrados.next().is_none(),
            "debe haber una sola tropa enemiga en {coord:?}"
        );
        entidad
    }

    /// El nivel 1 de la campaña spawnea la oleada base del GDD 05: dos tropas,
    /// el Guerrero Orco en `(2,-3)` (85/85 PV, velocidad 11, 18/6, rango 1,
    /// `[InfanteriaLigera]`) y el Explorador Trasgo en `(1,-3)` (65/65 PV,
    /// velocidad 16, 16/4, rango 1, `[InfanteriaLigera]`). Ambas con PA 2/2,
    /// bando enemigo, `Experiencia` a cero, `Elevacion::Llanura` (zona segura
    /// del GDD 01) y ficha + material rojo **compartidos** entre toda la oleada.
    #[test]
    fn la_oleada_de_nivel_uno_es_orco_y_trasgo() {
        let mut app = app_oleada(1);
        app.add_systems(Startup, generar_oleada_mapa_nuevo);
        app.update();

        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(total, 2, "orco + trasgo: la oleada base del nivel 1");

        let orco = enemiga_en(&mut app, HexCoord::new(2, -3));
        let stats = app.world().get::<Estadisticas>(orco).expect("stats del orco");
        assert_eq!((stats.vida_actual, stats.vida_maxima), (85, 85));
        assert_eq!(stats.velocidad, 11);
        let pa = app.world().get::<PuntosAccion>(orco).expect("PA del orco");
        assert_eq!((pa.actuales, pa.maximos), (2, 2));
        let perfil = app.world().get::<PerfilCombate>(orco).expect("perfil del orco");
        assert_eq!((perfil.dano_base, perfil.defensa_base), (18, 6));
        assert_eq!(perfil.rango_ataque, 1);
        assert_eq!(perfil.rasgos, vec![RasgoCombate::InfanteriaLigera]);
        assert!(!perfil.bando_jugador, "la oleada es enemiga");
        let econ = app.world().get::<EconomiaUnidad>(orco).expect("economía del orco");
        assert_eq!(econ.costo_mantenimiento, 0);
        assert!(!econ.es_heroe);
        let xp = app.world().get::<Experiencia>(orco).expect("XP del orco");
        assert_eq!((xp.xp_actual, xp.nivel), (0, 0));
        let elev = app.world().get::<Elevacion>(orco).expect("Elevacion del orco");
        assert_eq!(*elev, Elevacion::Llanura);
        let t = app.world().get::<Transform>(orco).expect("Transform del orco");
        let esperado = HexCoord::new(2, -3).a_pixel(RADIO_HEXAGONO);
        assert!(
            (t.translation.x - esperado.x).abs() < 1e-3
                && (t.translation.y - esperado.y).abs() < 1e-3
                && (t.translation.z - 10.0).abs() < 1e-3,
            "la ficha se dibuja en el centro de (2,-3), capa Z=10"
        );

        let trasgo = enemiga_en(&mut app, HexCoord::new(1, -3));
        let stats = app.world().get::<Estadisticas>(trasgo).expect("stats del trasgo");
        assert_eq!((stats.vida_actual, stats.vida_maxima), (65, 65));
        assert_eq!(stats.velocidad, 16, "el trasgo abre la línea de iniciativa");
        let perfil = app.world().get::<PerfilCombate>(trasgo).expect("perfil del trasgo");
        assert_eq!((perfil.dano_base, perfil.defensa_base), (16, 4));
        assert_eq!(perfil.rango_ataque, 1);
        assert_eq!(perfil.rasgos, vec![RasgoCombate::InfanteriaLigera]);

        // Contrato de recursos: toda la oleada comparte un único handle de círculo
        // y un único material rojo (mismo patrón que la reserva del plan 066).
        let malla_orco = app.world().get::<Mesh2d>(orco).expect("malla del orco").0.id();
        let malla_trasgo = app.world().get::<Mesh2d>(trasgo).expect("malla del trasgo").0.id();
        assert_eq!(malla_orco, malla_trasgo, "una sola malla para la oleada");
        let mat_orco = app
            .world()
            .get::<MeshMaterial2d<ColorMaterial>>(orco)
            .expect("material del orco")
            .0
            .id();
        let mat_trasgo = app
            .world()
            .get::<MeshMaterial2d<ColorMaterial>>(trasgo)
            .expect("material del trasgo")
            .0
            .id();
        assert_eq!(mat_orco, mat_trasgo, "un solo material rojo para la oleada");
    }

    /// El nivel 2 añade el Arquero Esqueleto en `(3,-3)` (rango 2,
    /// `[Distancia]`) y escala a las tropas base: +15 PV, +3 daño y +1 de
    /// defensa por nivel de escalado (orco 100/21/7, trasgo 80/19/5,
    /// esqueleto 75/20/4 sobre su base 60/17/3).
    #[test]
    fn el_nivel_dos_anade_al_arquero_esqueleto_y_escala() {
        let mut app = app_oleada(2);
        app.add_systems(Startup, generar_oleada_mapa_nuevo);
        app.update();

        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(total, 3, "orco + trasgo + esqueleto desde el nivel 2");

        let esqueleto = enemiga_en(&mut app, HexCoord::new(3, -3));
        let stats = app
            .world()
            .get::<Estadisticas>(esqueleto)
            .expect("stats del esqueleto");
        assert_eq!(
            (stats.vida_actual, stats.vida_maxima),
            (75, 75),
            "60 de base + 15 del escalado"
        );
        assert_eq!(stats.velocidad, 14);
        let perfil = app
            .world()
            .get::<PerfilCombate>(esqueleto)
            .expect("perfil del esqueleto");
        assert_eq!(
            (perfil.dano_base, perfil.defensa_base, perfil.rango_ataque),
            (20, 4, 2),
            "17+3 de daño, 3+1 de defensa, dispara a 2 hexágonos"
        );
        assert_eq!(
            perfil.rasgos,
            vec![RasgoCombate::Distancia],
            "el esqueleto es la tropa de Distancia de la oleada"
        );

        let orco = enemiga_en(&mut app, HexCoord::new(2, -3));
        let stats = app.world().get::<Estadisticas>(orco).expect("stats del orco");
        assert_eq!(stats.vida_actual, 100, "85 + 15 del escalado");
        let perfil = app.world().get::<PerfilCombate>(orco).expect("perfil del orco");
        assert_eq!((perfil.dano_base, perfil.defensa_base), (21, 7));

        let trasgo = enemiga_en(&mut app, HexCoord::new(1, -3));
        let stats = app.world().get::<Estadisticas>(trasgo).expect("stats del trasgo");
        assert_eq!(stats.vida_actual, 80, "65 + 15 del escalado");
        let perfil = app.world().get::<PerfilCombate>(trasgo).expect("perfil del trasgo");
        assert_eq!((perfil.dano_base, perfil.defensa_base), (19, 5));
    }

    /// El nivel 3 añade el Caudillo Blindado en `(0,-2)` — 140 PV y 12 de
    /// defensa, las cifras exactas que fija el GDD 05 para el reto táctico de
    /// Ataque Combinado — y la oleada llega a su tope de cuatro tropas (orco
    /// 115/24/8, trasgo 95/22/6, esqueleto 90/23/5, caudillo 140/28/12).
    #[test]
    fn el_nivel_tres_anade_al_caudillo_blindado() {
        let mut app = app_oleada(3);
        app.add_systems(Startup, generar_oleada_mapa_nuevo);
        app.update();

        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(total, 4, "la oleada completa del GDD 05");

        let caudillo = enemiga_en(&mut app, HexCoord::new(0, -2));
        let stats = app
            .world()
            .get::<Estadisticas>(caudillo)
            .expect("stats del caudillo");
        assert_eq!(
            (stats.vida_actual, stats.vida_maxima),
            (140, 140),
            "110 de base + 30 del escalado: las cifras del GDD 05"
        );
        assert_eq!(stats.velocidad, 9);
        let perfil = app
            .world()
            .get::<PerfilCombate>(caudillo)
            .expect("perfil del caudillo");
        assert_eq!(
            (perfil.dano_base, perfil.defensa_base, perfil.rango_ataque),
            (28, 12, 1),
            "22+6 de daño y 10+2 de defensa: 12 de defensa a nivel 3"
        );
        assert_eq!(perfil.rasgos, vec![RasgoCombate::InfanteriaLigera]);

        // Las base siguen escalando con el mismo paso.
        let orco = enemiga_en(&mut app, HexCoord::new(2, -3));
        let stats = app.world().get::<Estadisticas>(orco).expect("stats del orco");
        assert_eq!(stats.vida_actual, 115, "85 + 30 del escalado");
        let perfil = app.world().get::<PerfilCombate>(orco).expect("perfil del orco");
        assert_eq!((perfil.dano_base, perfil.defensa_base), (24, 8));
    }

    /// El escalado numérico «crece sin tope» (GDD 05) pero el despliegue tiene
    /// **cuatro casillas**: desde el nivel 4 la oleada se queda en las mismas
    /// cuatro tropas, solo más fuertes (nivel 4: orco 130/27/9). Ninguna tropa
    /// extra aparece fuera de sus coordenadas del GDD.
    #[test]
    fn el_tope_de_cuatro_enemigos_se_mantiene_desde_nivel_cuatro() {
        let mut app = app_oleada(4);
        app.add_systems(Startup, generar_oleada_mapa_nuevo);
        app.update();

        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(total, 4, "las cuatro casillas de la oleada, ni una más");
        for coord in [
            HexCoord::new(2, -3),
            HexCoord::new(1, -3),
            HexCoord::new(3, -3),
            HexCoord::new(0, -2),
        ] {
            enemiga_en(&mut app, coord); // panea si falta alguna tropa
        }

        let orco = enemiga_en(&mut app, HexCoord::new(2, -3));
        let stats = app.world().get::<Estadisticas>(orco).expect("stats del orco");
        assert_eq!(stats.vida_actual, 130, "85 + 45: escalado sin tope");
        let perfil = app.world().get::<PerfilCombate>(orco).expect("perfil del orco");
        assert_eq!((perfil.dano_base, perfil.defensa_base), (27, 9));
    }

    /// Regresión de la WIP del plan 094: la oleada se spawn-ea **con sus
    /// componentes visuales y económicos**. Sin `Mesh2d`/`MeshMaterial2d` los
    /// enemigos serían invisibles; sin `Elevacion` el combate no podría
    /// calcular altura; sin `EconomiaUnidad` la ronda no los contaría. Aquí
    /// las cuatro tropas de nivel 3 llevan el paquete completo.
    #[test]
    fn la_oleada_lleva_componentes_visuales_y_economicos() {
        let mut app = app_oleada(3);
        app.add_systems(Startup, generar_oleada_mapa_nuevo);
        app.update();

        let mut query = app
            .world_mut()
            .query::<(&Unidad, &Mesh2d, &MeshMaterial2d<ColorMaterial>, &EconomiaUnidad)>();
        let completas = query.iter(app.world()).count();
        assert_eq!(
            completas, 4,
            "toda tropa de la oleada lleva ficha, material y economía"
        );

        // Un único handle de malla y de material para las cuatro (contrato de
        // recursos compartido, igual que la reserva y las barras de vida).
        let mut handles_malla = vec![];
        let mut handles_material = vec![];
        for (_, malla, material, _) in query.iter(app.world()) {
            handles_malla.push(malla.0.id());
            handles_material.push(material.0.id());
        }
        assert_eq!(
            handles_malla.windows(2).filter(|w| w[0] != w[1]).count(),
            0,
            "una sola malla de círculo para toda la oleada"
        );
        assert_eq!(
            handles_material.windows(2).filter(|w| w[0] != w[1]).count(),
            0,
            "un solo material rojo para toda la oleada"
        );
        assert_eq!(
            app.world().resource::<Assets<Mesh>>().len(),
            1,
            "la oleada registra su círculo una sola vez"
        );
    }
}
