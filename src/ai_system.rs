use crate::combat_system::{EventoAtaque, PerfilCombate};
use crate::environment_system::EntornoBatalla;
use crate::game_systems::{
    ColaIniciativa, Estadisticas, EventoFinTurno, PosicionHex, PuntosAccion, TableroTactico, Unidad,
};
use crate::hex_grid::HexCoord;
use crate::pathfinding_system::{calcular_ruta_hexagonal, obtener_coste_movimiento};
use bevy::prelude::*;
use std::collections::HashSet;

//
// 1. Recurso de ritmo visual de la IA
//

/// Reloj de «reflexión» de la IA (doc 023): en la partida real marca un pulso de
/// 0.6 s entre acciones para que el jugador vea cómo piensa el enemigo. Los
/// tests instalan un pulso de duración 0 (que `just_finished()` se cumple en
/// cada tick, semántica de `Timer` de Bevy 0.20.1) y así cada `update()` vale
/// una activación de la IA.
#[derive(Resource)]
pub struct TemporizadorIA(pub Timer);

impl Default for TemporizadorIA {
    fn default() -> Self {
        // Pausa de 0.6 segundos entre cada acción de la IA para que sea legible.
        Self(Timer::from_seconds(0.6, TimerMode::Repeating))
    }
}

//
// 2. Sistema principal de decisión de la IA
//

/// Sistema Update: controla de forma autónoma a la unidad activa cuando su
/// `bando_jugador == false` (doc 023 / GDD 07). Por cada pulso del
/// [`TemporizadorIA`] evalúa tres prioridades en orden:
///
/// 1. **Atacar** al objetivo del bando jugador con **menos vida** dentro del
///    `rango_efectivo` (la noche y la niebla lo recortan vía
///    `EntornoBatalla::calcular_rango_efectivo`): gasta 1 PA y emite
///    [`EventoAtaque`] (lo resuelve `procesar_combate`).
/// 2. **Avanzar** con A* (`calcular_ruta_hexagonal`) hacia la casilla libre más
///    barata alrededor del enemigo más cercano, esquivando agua y tropas: da
///    pasos mientras los PA alcancen (la misma convención `>=` que el jugador en
///    `sistema_movimiento_tactico`).
/// 3. **Terminar el turno** (`EventoFinTurno`) si no hay objetivos vivos, no
///    existe ruta o no puede pagar ningún paso.
///
/// Guardas sin pánico: cola vacía o índice fuera de rango, unidad activa sin
/// componentes (borrada del mundo pero aún en la cola) y turno del jugador —
/// este último además reinicia el reloj para el próximo enemigo.
pub fn procesar_turno_ia(
    time: Res<Time>,
    mut temporizador: ResMut<TemporizadorIA>,
    cola: Res<ColaIniciativa>,
    tablero: Res<TableroTactico>,
    entorno: Res<EntornoBatalla>,
    mut q_unidades: Query<
        (
            Entity,
            &mut PosicionHex,
            &Estadisticas,
            &mut PuntosAccion,
            &PerfilCombate,
        ),
        With<Unidad>,
    >,
    mut ev_ataque: MessageWriter<EventoAtaque>,
    mut ev_fin_turno: MessageWriter<EventoFinTurno>,
) {
    // Guarda 1: la activa debe existir en la cola (sin cola o con el índice
    // fuera de rango no hay nada que decidir; `.get()` evita el pánico).
    let Some(&entidad_activa) = cola.orden_unidades.get(cola.indice_actual) else {
        return;
    };

    // Guarda 2: la activa sigue en el mundo con sus componentes. Los valores
    // se copian fuera del préstamo (`HexCoord`/`u32` son `Copy`) para poder
    // volver a llamar a la query (`iter`/`get_mut`) más abajo.
    let (pos_ia, pa_actuales, rango_base) = {
        let Ok((_, pos, _, pa, perfil)) = q_unidades.get(entidad_activa) else {
            return;
        };

        // Turno del jugador humano: la IA espera y reinicia su reloj para el
        // próximo enemigo (así el primer pulso enemigo no llega «acortado»).
        if perfil.bando_jugador {
            temporizador.0.reset();
            return;
        }

        (pos.0, pa.actuales, perfil.rango_ataque)
    };

    // Pausa visual: no actúa hasta que cumpla el temporizador de reflexión.
    temporizador.0.tick(time.delta());
    if !temporizador.0.just_finished() {
        return;
    }

    // Sin PA no puede pagar nada: termina el turno de inmediato.
    if pa_actuales == 0 {
        tracing::info!("🤖 IA finaliza su turno (0 PA).");
        ev_fin_turno.write(EventoFinTurno);
        return;
    }

    // Recoge los objetivos (unidades del bando jugador) y las casillas ocupadas
    // (obstáculos del A*). La activa queda fuera de ambos.
    let mut objetivos: Vec<(Entity, HexCoord, i32)> = Vec::new();
    let mut casillas_ocupadas: HashSet<HexCoord> = HashSet::new();
    for (ent, pos, stats, _, perfil) in q_unidades.iter() {
        if ent == entidad_activa {
            continue;
        }
        casillas_ocupadas.insert(pos.0);
        if perfil.bando_jugador {
            objetivos.push((ent, pos.0, stats.vida_actual));
        }
    }

    // Prioridad 3 (parcial): no quedan objetivos vivos → un único fin de turno.
    if objetivos.is_empty() {
        tracing::info!("🤖 IA finaliza su turno: no hay objetivos vivos.");
        ev_fin_turno.write(EventoFinTurno);
        return;
    }

    let rango_efectivo = entorno.calcular_rango_efectivo(rango_base);

    // --------------------------------------------------
    // Prioridad 1: atacar al objetivo de menos vida a tiro
    // --------------------------------------------------
    let objetivo_a_tiro = objetivos
        .iter()
        .filter(|(_, pos_obj, _)| pos_ia.distancia_a(pos_obj) <= rango_efectivo)
        .min_by_key(|(_, _, vida)| *vida);

    if let Some(&(ent_objetivo, pos_obj, _)) = objetivo_a_tiro {
        if let Ok((_, _, _, mut pa, _)) = q_unidades.get_mut(entidad_activa) {
            pa.actuales -= 1;
            tracing::info!(
                "🤖⚔️ ¡IA ataca al objetivo en {:?}! (PA restantes: {})",
                pos_obj,
                pa.actuales
            );
            ev_ataque.write(EventoAtaque {
                atacante: entidad_activa,
                defensor: ent_objetivo,
                es_contraataque: false,
            });
        }
        return;
    }

    // --------------------------------------------------
    // Prioridad 2: avanzar con A* hacia el enemigo más cercano
    // --------------------------------------------------
    let Some(&(_, pos_objetivo_cercano, _)) = objetivos
        .iter()
        .min_by_key(|(_, pos_obj, _)| pos_ia.distancia_a(pos_obj))
    else {
        // No puede llegar a nadie: fin de turno (nunca colgarse).
        ev_fin_turno.write(EventoFinTurno);
        return;
    };

    // La meta del A* es la casilla LIBRE más barata entre las vecinas del
    // objetivo (la casilla del objetivo está ocupada: el A* la rechaza).
    let mut mejor_ruta: Option<(Vec<HexCoord>, u32)> = None;
    for vecino_obj in pos_objetivo_cercano.obtener_todos_los_vecinos() {
        if let Some((ruta, coste)) =
            calcular_ruta_hexagonal(pos_ia, vecino_obj, &tablero, &entorno, &casillas_ocupadas)
        {
            if mejor_ruta
                .as_ref()
                .map_or(true, |(_, mejor_coste)| coste < *mejor_coste)
            {
                mejor_ruta = Some((ruta, coste));
            }
        }
    }

    // Avanza paso a paso mientras los PA alcancen (doc 023: «tantos pasos de
    // esa ruta como le permitan sus Puntos de Acción»), con la misma puerta
    // `>=` que el jugador (`sistema_movimiento_tactico`).
    let mut pasos_dados = 0;
    if let Some((ruta, _)) = mejor_ruta {
        for paso in ruta.iter().skip(1) {
            let Some(&terreno) = tablero.casillas.get(paso) else {
                break;
            };
            let Some(coste_paso) = obtener_coste_movimiento(terreno, entorno.clima) else {
                break;
            };
            let Ok((_, mut pos, _, mut pa, _)) = q_unidades.get_mut(entidad_activa) else {
                break;
            };
            if pa.actuales >= coste_paso {
                pa.actuales -= coste_paso;
                pos.0 = *paso;
                pasos_dados += 1;
            } else {
                break;
            }
        }
    }

    if pasos_dados > 0 {
        tracing::info!(
            "🤖🏃 IA avanza {} paso(s) hacia el objetivo usando A*.",
            pasos_dados
        );
        return;
    }

    // --------------------------------------------------
    // Prioridad 3: sin acciones posibles → fin de turno
    // --------------------------------------------------
    tracing::info!("🤖 IA no puede avanzar ni atacar. Pasando turno.");
    ev_fin_turno.write(EventoFinTurno);
}

//
// 3. PRUEBAS — batería documentada en doc/tests/bateria-tests-ai-system.md
//

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_system::{
        Elevacion, Experiencia, RasgoCombate, EventoUnidadEliminada, gestionar_bajas, procesar_combate,
    };
    use crate::environment_system::{ClimaActual, MomentoDia};
    use crate::game_systems::{EventoFinRondaGlobal, limpiar_cola_iniciativa};
    use crate::hex_grid::TipoTerreno;
    use crate::vfx_system::EventoTextoFlotante;
    use bevy::MinimalPlugins;
    use std::time::Duration;

    // ---- Andamiaje de test ---------------------------------------------------

    /// Espía del correo de la IA: cuenta los `EventoAtaque` y los
    /// `EventoFinTurno` que viajan por el mensaje en la corrida y guarda el
    /// último par atacante/defensor, para afirmar sobre el contenido del evento
    /// y no solo sobre su existencia (mismo patrón que `AtaquesDetectadas` en
    /// `game_systems::tests`).
    #[derive(Resource, Default)]
    struct EspiaIA {
        ataques: u32,
        fins_de_turno: u32,
        ultimo_atacante: Option<Entity>,
        ultimo_defensor: Option<Entity>,
    }

    fn espia_ia(
        mut lector_ataque: MessageReader<EventoAtaque>,
        mut lector_fin: MessageReader<EventoFinTurno>,
        mut espia: ResMut<EspiaIA>,
    ) {
        for evento in lector_ataque.read() {
            espia.ataques += 1;
            espia.ultimo_atacante = Some(evento.atacante);
            espia.ultimo_defensor = Some(evento.defensor);
        }
        espia.fins_de_turno += lector_fin.read().count() as u32;
    }

    /// App mínima de test (sin ventana ni audio) con la IA registrada. El
    /// `TemporizadorIA` se sustituye por un pulso de duración 0: en Bevy 0.20.1
    /// un `Timer` de duración 0 en modo `Repeating` cumple `just_finished()` en
    /// cada tick, así que **cada `update()` vale una activación completa de la
    /// IA** (sin esperar los 0.6 s de la partida real). El espía cierra la
    /// cadena para leer los eventos del mismo fotograma.
    fn app_ia() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<ColaIniciativa>()
            .init_resource::<TableroTactico>()
            .init_resource::<EntornoBatalla>()
            .init_resource::<EspiaIA>()
            .insert_resource(TemporizadorIA(Timer::from_seconds(0.0, TimerMode::Repeating)))
            .add_message::<EventoAtaque>()
            .add_message::<EventoFinTurno>()
            .add_systems(Update, (procesar_turno_ia, espia_ia).chain());
        app
    }

    /// Atajo para construir coordenadas: `HexCoord::new` calcula s = -(q + r).
    fn h(q: i32, r: i32) -> HexCoord {
        HexCoord::new(q, r)
    }

    /// Unidad de prueba con los números del enemigo del doc 010 (18 de daño,
    /// defensa 5, rasgo Distancia) y los componentes que exigen `procesar_combate`
    /// (`Elevacion` y `Experiencia`) para que la batería de integración funcione.
    #[allow(clippy::too_many_arguments)]
    fn spawn_unidad(
        app: &mut App,
        q: i32,
        r: i32,
        bando_jugador: bool,
        vida: i32,
        pa: u32,
        rango: u32,
    ) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                PosicionHex(h(q, r)),
                Estadisticas {
                    vida_actual: vida,
                    vida_maxima: vida,
                    velocidad: 10,
                },
                PuntosAccion {
                    actuales: pa,
                    maximos: pa,
                },
                PerfilCombate {
                    dano_base: 18,
                    defensa_base: 5,
                    rango_ataque: rango,
                    rasgos: vec![RasgoCombate::Distancia],
                    bando_jugador,
                },
                Experiencia::default(),
                Elevacion::Llanura,
            ))
            .id()
    }

    /// Rellena `TableroTactico` con las casillas indicadas; todo lo demás
    /// queda fuera del mapa (el A* lo descarta).
    fn fijar_tablero(app: &mut App, casillas: &[(HexCoord, TipoTerreno)]) {
        let mut tablero = app.world_mut().resource_mut::<TableroTactico>();
        tablero.casillas.clear();
        for &(coord, terreno) in casillas {
            tablero.casillas.insert(coord, terreno);
        }
    }

    /// Fija la cola de iniciativa: las unidades dadas en orden y el índice activo.
    fn fijar_cola(app: &mut App, unidades: &[Entity], indice: usize) {
        let mut cola = app.world_mut().resource_mut::<ColaIniciativa>();
        cola.orden_unidades = unidades.to_vec();
        cola.indice_actual = indice;
    }

    fn posicion(app: &App, e: Entity) -> HexCoord {
        app.world().get::<PosicionHex>(e).expect("la unidad existe").0
    }

    fn pa_restantes(app: &App, e: Entity) -> u32 {
        app.world()
            .get::<PuntosAccion>(e)
            .expect("la unidad existe")
            .actuales
    }

    fn espia(app: &App) -> &EspiaIA {
        app.world().resource::<EspiaIA>()
    }

    // ---- Bloque 1 — Guardas y ritmo -------------------------------------------

    #[test]
    fn la_ia_no_actua_en_el_turno_del_jugador() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
        ]);
        let jugador = spawn_unidad(&mut app, 0, 0, true, 50, 2, 1);
        let enemiga = spawn_unidad(&mut app, 1, 0, false, 50, 2, 1);
        fijar_cola(&mut app, &[jugador], 0); // la activa es del bando jugador

        app.update();

        assert_eq!(espia(&app).ataques, 0, "la IA no ataca en turno del jugador");
        assert_eq!(espia(&app).fins_de_turno, 0, "y tampoco termina el turno ajeno");
        assert_eq!(posicion(&app, enemiga), h(1, 0), "la enemiga no se mueve");
        assert_eq!(pa_restantes(&app, jugador), 2, "los PA del jugador intactos");
    }

    #[test]
    fn el_pulso_de_reflexion_frena_a_la_ia() {
        // El reloj de reflexión de la partida real dura 0.6 s entre acciones.
        assert_eq!(
            TemporizadorIA::default().0.duration(),
            Duration::from_secs_f32(0.6),
            "el pulso de reflexión por defecto es de 0.6 s (doc 023)"
        );

        // Con un pulso largo, un solo update no basta para que la IA actúe.
        let mut app = app_ia();
        app.insert_resource(TemporizadorIA(Timer::from_seconds(60.0, TimerMode::Repeating)));
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        spawn_unidad(&mut app, 1, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        assert_eq!(espia(&app).ataques, 0, "el temporizador frena el ataque");
        assert_eq!(espia(&app).fins_de_turno, 0, "y también el fin de turno");
        assert_eq!(posicion(&app, ia), h(0, 0), "la IA sigue en su sitio");
        assert_eq!(pa_restantes(&app, ia), 2, "sin gastar PA");
    }

    #[test]
    fn la_ia_no_panica_con_cola_vacia() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[(h(0, 0), TipoTerreno::Llanura)]);
        spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        // La cola queda vacía (default): la guarda `.get()` debe retornar sin pánico.

        app.update();

        assert_eq!(espia(&app).ataques, 0);
        assert_eq!(espia(&app).fins_de_turno, 0);
    }

    #[test]
    fn la_ia_no_panica_con_indice_fuera_de_rango() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[(h(0, 0), TipoTerreno::Llanura)]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 3); // índice más allá del final de la cola

        app.update(); // con indexación directa esto paniquearía (index out of bounds)

        assert_eq!(espia(&app).ataques, 0);
        assert_eq!(espia(&app).fins_de_turno, 0);
    }

    // ---- Bloque 2 — Prioridad 1: atacar --------------------------------------

    #[test]
    fn la_ia_ataca_a_un_objetivo_dentro_de_su_rango() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        let jugador = spawn_unidad(&mut app, 1, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        assert_eq!(espia(&app).ataques, 1, "un EventoAtaque por activación");
        assert_eq!(espia(&app).ultimo_atacante, Some(ia));
        assert_eq!(espia(&app).ultimo_defensor, Some(jugador));
        assert_eq!(pa_restantes(&app, ia), 1, "atacar cuesta 1 PA");
        assert_eq!(espia(&app).fins_de_turno, 0, "atacar no termina el turno");
        assert_eq!(posicion(&app, ia), h(0, 0), "y no la mueve");
    }

    #[test]
    fn la_ia_archera_dispara_a_distancia_dos_en_dia() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 2); // arquero: rango 2
        let jugador = spawn_unidad(&mut app, 2, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update(); // Día (default): el rango efectivo es el base (2)

        assert_eq!(espia(&app).ataques, 1, "dispara a distancia 2 en día despejado");
        assert_eq!(espia(&app).ultimo_defensor, Some(jugador));
        assert_eq!(pa_restantes(&app, ia), 1);
        assert_eq!(posicion(&app, ia), h(0, 0), "no necesita acercarse");
    }

    #[test]
    fn la_ia_prefiere_el_objetivo_de_menos_vida() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(0, 1), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        let sano = spawn_unidad(&mut app, 1, 0, true, 50, 2, 1); // a un paso, 50 HP
        let herido = spawn_unidad(&mut app, 0, 1, true, 5, 2, 1); // a un paso, 5 HP
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        assert_eq!(espia(&app).ataques, 1);
        assert_eq!(
            espia(&app).ultimo_defensor,
            Some(herido),
            "a igual rango, elige al de menos vida para rematar (doc 023)"
        );
        assert_ne!(espia(&app).ultimo_defensor, Some(sano));
    }

    #[test]
    fn la_noche_recorta_el_rango_de_la_ia() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 2); // arquero: rango 2
        spawn_unidad(&mut app, 2, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        // Día: dispara a distancia 2 (control).
        app.update();
        assert_eq!(espia(&app).ataques, 1, "de día el arquero dispara a 2");

        // Cae la noche: el rango efectivo cae a 1 y la IA ya no dispara —
        // en su lugar cierra distancia con A* (el ejemplo del doc 023).
        app.world_mut().resource_mut::<EntornoBatalla>().momento = MomentoDia::Noche;
        app.update();

        assert_eq!(espia(&app).ataques, 1, "de noche no hay nuevo ataque");
        assert_eq!(
            posicion(&app, ia),
            h(1, 0),
            "la IA avanza a cerrar distancia (rango efectivo 1)"
        );
        assert_eq!(pa_restantes(&app, ia), 0, "el paso le cuesta el PA restante");
    }

    #[test]
    fn la_ia_no_ataca_fuera_de_rango() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1); // cuerpo a cuerpo
        spawn_unidad(&mut app, 2, 0, true, 50, 2, 1); // objetivo a distancia 2
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        assert_eq!(espia(&app).ataques, 0, "fuera de rango no ataca");
        assert_ne!(posicion(&app, ia), h(0, 0), "en su lugar avanza con A*");
        assert_eq!(pa_restantes(&app, ia), 1, "el avance cuesta 1 PA (llanura)");
    }

    #[test]
    fn la_ia_con_cero_pa_termina_su_turno() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 0, 1); // sin PA
        spawn_unidad(&mut app, 1, 0, true, 50, 2, 1); // objetivo a tiro
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        assert_eq!(espia(&app).fins_de_turno, 1, "0 PA → fin de turno inmediato");
        assert_eq!(espia(&app).ataques, 0, "aunque hubiera objetivo a tiro");
        assert_eq!(pa_restantes(&app, ia), 0, "no inventa PA");
    }

    #[test]
    fn la_ia_gasta_un_pa_por_ataque() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        spawn_unidad(&mut app, 1, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update(); // pulso 1: ataque, PA 2 → 1
        app.update(); // pulso 2: ataque, PA 1 → 0
        app.update(); // pulso 3: 0 PA → fin de turno

        assert_eq!(espia(&app).ataques, 2, "dos ataques con dos PA");
        assert_eq!(espia(&app).fins_de_turno, 1, "el tercero cierra el turno");
        assert_eq!(pa_restantes(&app, ia), 0);
    }

    // ---- Bloque 3 — Prioridad 2: avanzar con A* ------------------------------

    #[test]
    fn la_ia_avanza_un_paso_hacia_el_enemigo_mas_cercano() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(-3, 0), TipoTerreno::Llanura),
            (h(-2, 0), TipoTerreno::Llanura),
            (h(-1, 0), TipoTerreno::Llanura),
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        spawn_unidad(&mut app, 2, 0, true, 50, 2, 1); // a distancia 2
        spawn_unidad(&mut app, -3, 0, true, 50, 2, 1); // a distancia 3
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        assert_eq!(espia(&app).ataques, 0, "ninguna está a tiro (rango 1)");
        assert_eq!(
            posicion(&app, ia),
            h(1, 0),
            "elige la casilla barata junto al enemigo MÁS cercano (este), no al oeste"
        );
        assert_eq!(pa_restantes(&app, ia), 1, "un paso de llanura: 1 PA");
    }

    #[test]
    fn la_ia_gasta_los_pa_avanzando_paso_a_paso() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
            (h(3, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        spawn_unidad(&mut app, 3, 0, true, 50, 2, 1); // a distancia 3
        fijar_cola(&mut app, &[ia], 0);

        app.update(); // un solo pulso: la ruta a la casilla libre más barata
                      // junto al objetivo son 2 pasos de llanura y PA 2 alcanzan

        assert_eq!(
            posicion(&app, ia),
            h(2, 0),
            "avanza TODOS los pasos que los PA permitan en un pulso (doc 023)"
        );
        assert_eq!(pa_restantes(&app, ia), 0, "2 pasos × 1 PA agotan los PA");
    }

    #[test]
    fn la_ia_rodea_el_agua_con_la_ruta_de_menor_coste() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura), // la IA
            (h(1, 0), TipoTerreno::Agua),    // lago que tapa el paso directo
            (h(2, 0), TipoTerreno::Llanura), // el objetivo
            (h(0, -1), TipoTerreno::Llanura),
            (h(1, -1), TipoTerreno::Llanura),
            (h(2, -1), TipoTerreno::Llanura),
            (h(0, 1), TipoTerreno::Llanura),
            (h(1, 1), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        let jugador = spawn_unidad(&mut app, 2, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        let pos = posicion(&app, ia);
        assert_eq!(espia(&app).ataques, 0);
        assert_ne!(pos, h(0, 0), "la IA se mueve");
        assert_ne!(pos, h(1, 0), "nunca pisa el lago (infranqueable)");
        assert_eq!(
            pos.distancia_a(&posicion(&app, jugador)),
            1,
            "termina adyacente al objetivo rodeando el agua"
        );
        assert_eq!(
            pa_restantes(&app, ia),
            0,
            "el rodeo cuesta 2 PA: agota los disponibles"
        );
    }

    #[test]
    fn la_ia_evita_las_casillas_ocupadas() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
            (h(0, -1), TipoTerreno::Llanura),
            (h(1, -1), TipoTerreno::Llanura),
            (h(2, -1), TipoTerreno::Llanura),
            (h(0, 1), TipoTerreno::Llanura),
            (h(1, 1), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        let tapona = spawn_unidad(&mut app, 1, 0, false, 50, 2, 1); // aliada de la IA
        let jugador = spawn_unidad(&mut app, 2, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        let pos = posicion(&app, ia);
        assert_ne!(pos, h(1, 0), "no pisa la casilla ocupada por su aliada");
        assert_ne!(pos, h(0, 0), "y se mueve");
        assert_eq!(
            pos.distancia_a(&posicion(&app, jugador)),
            1,
            "rodea a la tapona y llega adyacente al objetivo"
        );
        assert_eq!(pa_restantes(&app, ia), 0, "el rodeo cuesta 2 PA");
        assert_eq!(posicion(&app, tapona), h(1, 0), "la tapona no se mueve");
    }

    #[test]
    fn el_coste_del_bosque_se_cobra_dos_pa_a_la_ia() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Bosque), // el único paso
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        spawn_unidad(&mut app, 2, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        assert_eq!(posicion(&app, ia), h(1, 0), "entra en el bosque");
        assert_eq!(pa_restantes(&app, ia), 0, "el bosque cuesta 2 PA (GDD 01)");
    }

    #[test]
    fn la_lluvia_embarra_el_bosque_de_la_ia() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Bosque),
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        app.world_mut().resource_mut::<EntornoBatalla>().clima = ClimaActual::Lluvia;
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        spawn_unidad(&mut app, 2, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        assert_eq!(posicion(&app, ia), h(0, 0), "con 2 PA no puede pagar el barro (3 PA)");
        assert_eq!(pa_restantes(&app, ia), 2, "no gasta PA en un paso que no puede pagar");
        assert_eq!(espia(&app).fins_de_turno, 1, "sin paso posible → fin de turno");
    }

    #[test]
    fn la_ia_puede_moverse_con_pa_exactamente_iguales_al_coste() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Montana), // cuesta exactamente los PA que tiene
            (h(2, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        spawn_unidad(&mut app, 2, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        // Regresión del off-by-one del borrador (`>` en vez de `>=`): con la
        // misma convención que el jugador (`game_systems.rs:265`), PA == coste
        // SÍ debe mover.
        app.update();

        assert_eq!(posicion(&app, ia), h(1, 0), "PA 2 == coste 2 de la montaña: entra");
        assert_eq!(pa_restantes(&app, ia), 0);
    }

    // ---- Bloque 4 — Prioridad 3: fin de turno --------------------------------

    #[test]
    fn la_ia_termina_el_turno_sin_objetivos_vivos() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[(h(0, 0), TipoTerreno::Llanura)]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1); // nadie del bando jugador
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        assert_eq!(espia(&app).fins_de_turno, 1, "sin objetivos → cede el turno");
        assert_eq!(espia(&app).ataques, 0);
    }

    #[test]
    fn la_ia_termina_el_turno_si_no_hay_ruta() {
        let mut app = app_ia();
        // El objetivo queda cercado por un anillo de agua: ninguna casilla
        // libre alrededor es alcanzable → sin ruta posible.
        let mut casillas = vec![
            (h(0, 0), TipoTerreno::Llanura), // la IA
            (h(2, 0), TipoTerreno::Llanura), // el objetivo cercado
        ];
        for (q, r) in [(3, 0), (3, -1), (2, -1), (1, 0), (1, 1), (2, 1)] {
            casillas.push((h(q, r), TipoTerreno::Agua));
        }
        fijar_tablero(&mut app, &casillas);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        spawn_unidad(&mut app, 2, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        // Regresión del borrador: sin el `else` de la ruta, la IA se quedaba
        // colgada sin emitir nada y el juego se atascaba.
        assert_eq!(espia(&app).fins_de_turno, 1, "sin ruta → fin de turno");
        assert_eq!(espia(&app).ataques, 0);
        assert_eq!(posicion(&app, ia), h(0, 0), "y no se mueve");
    }

    #[test]
    fn la_ia_emite_un_solo_fin_de_turno_por_activacion() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[(h(0, 0), TipoTerreno::Llanura)]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        fijar_cola(&mut app, &[ia], 0);

        app.update();
        assert_eq!(
            espia(&app).fins_de_turno,
            1,
            "un único EventoFinTurno por activación (regresión del doble write)"
        );

        app.update();
        assert_eq!(
            espia(&app).fins_de_turno,
            2,
            "cada activación emite exactamente uno (nada consume el evento aquí)"
        );
    }

    // ---- Bloque 5 — Integración ------------------------------------------------

    /// App de la IA con la cadena de combate real detrás: el `EventoAtaque`
    /// que emite la IA lo resuelve `procesar_combate` en el mismo fotograma,
    /// `limpiar_cola_iniciativa` purga la cola y `gestionar_bajas` despawnea.
    fn app_ia_con_combate() -> App {
        let mut app = app_ia();
        app.add_message::<EventoUnidadEliminada>()
            .add_message::<EventoFinRondaGlobal>()
            .add_message::<EventoTextoFlotante>()
            .add_systems(
                Update,
                (procesar_combate, limpiar_cola_iniciativa, gestionar_bajas)
                    .chain()
                    .after(procesar_turno_ia)
                    .before(espia_ia),
            );
        app
    }

    #[test]
    fn la_ia_remata_a_un_heroe_herido_end_to_end() {
        let mut app = app_ia_con_combate();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
        ]);
        let ia = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1); // [Distancia] 18 daño
        // El héroe: vida a 1, defensa 10 (la del plan 066), [InfanteriaLigera].
        let heroe = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(h(1, 0)),
                Estadisticas {
                    vida_actual: 1,
                    vida_maxima: 100,
                    velocidad: 15,
                },
                PuntosAccion {
                    actuales: 2,
                    maximos: 2,
                },
                PerfilCombate {
                    dano_base: 25,
                    defensa_base: 10,
                    rango_ataque: 1,
                    rasgos: vec![RasgoCombate::InfanteriaLigera],
                    bando_jugador: true,
                },
                Experiencia::default(),
                Elevacion::Llanura,
            ))
            .id();
        fijar_cola(&mut app, &[ia], 0);

        app.update();

        // Daño real: round(18 × 1.0) − (10 + 0 de llanura) = 8 ≥ 1 HP del héroe.
        // Sin ventaja de rasgo ([Distancia] solo vence a [Caballeria]) y sin
        // flanqueo (la única aliada de la IA es el propio atacante).
        assert!(
            app.world().get::<Estadisticas>(heroe).is_none(),
            "gestionar_bajas despawnea al héroe abatido"
        );
        assert_eq!(espia(&app).ataques, 1, "la IA decidió el ataque autónomamente");
        assert_eq!(espia(&app).ultimo_defensor, Some(heroe));
        let xp = app.world().get::<Experiencia>(ia).expect("XP de la IA");
        assert_eq!(xp.xp_actual, 50, "+50 XP del last-hit (procesar_combate real)");
        assert_eq!(pa_restantes(&app, ia), 1, "el ataque le costó 1 PA");
        assert_eq!(
            espia(&app).fins_de_turno,
            0,
            "sobran PA: la IA sigue con su turno abierto"
        );
    }

    #[test]
    fn la_ia_respeta_la_linea_de_tiempo_frente_a_varias_unidades() {
        let mut app = app_ia();
        fijar_tablero(&mut app, &[
            (h(0, 0), TipoTerreno::Llanura),
            (h(0, 1), TipoTerreno::Llanura),
            (h(1, 0), TipoTerreno::Llanura),
            (h(2, 0), TipoTerreno::Llanura),
            (h(3, 0), TipoTerreno::Llanura),
        ]);
        let ia_activa = spawn_unidad(&mut app, 0, 0, false, 50, 2, 1);
        let ia_segunda = spawn_unidad(&mut app, 0, 1, false, 50, 2, 1);
        spawn_unidad(&mut app, 3, 0, true, 50, 2, 1);
        fijar_cola(&mut app, &[ia_activa, ia_segunda], 0);

        app.update();

        assert_eq!(
            posicion(&app, ia_activa),
            h(2, 0),
            "solo actúa la unidad activa de la cola: avanza 2 pasos hacia el jugador"
        );
        assert_eq!(
            posicion(&app, ia_segunda),
            h(0, 1),
            "la segunda IA enemiga espera su turno (línea de tiempo)"
        );
        assert_eq!(pa_restantes(&app, ia_segunda), 2, "sin gastar PA");
        assert_eq!(espia(&app).ataques, 0, "y sin atacar por su cuenta");
    }
}