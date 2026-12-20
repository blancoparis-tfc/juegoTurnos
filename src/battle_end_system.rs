use bevy::prelude::*;

use crate::combat_system::Experiencia;
use crate::combat_system::PerfilCombate;
use crate::environment_system::{ClimaActual, EntornoBatalla, MomentoDia};
use crate::game_systems::{ColaIniciativa, Estadisticas, TableroTactico};
use crate::game_systems::{EconomiaUnidad, TesoreriaJugador, Unidad};
use crate::render_system::{CasillaVisual, IndicadorRango, IndicadorRuta};
use crate::save_system::{
    DatosCampana, EventoGuardarCampana, VeteranoGuardado, reserva_de_supervivientes,
};
//
// 1. Estados de la partida
//
#[derive(States, Debug, Clone, Copy, Eq, PartialEq, Hash, Default)]
pub enum EstadoPartida {
    #[default]
    EnCombate,
    Victoria,
    Derrota,
}

#[derive(Component)]
pub struct CartelFinBatalla;

/// Flag de ciclo de vida del tablero (doc 028, plan 092): la levanta
/// `limpiar_y_preparar_siguiente_mapa` al despawnar el combate anterior y la consume
/// `verificar_fin_batalla` en el fotograma siguiente para **no** re-evaluar las bajas de la
/// limpieza: el oro y el nivel de campaña solo se granjean combatiendo, no con el reset.
/// Desde el plan 094 el tablero nuevo nace con la oleada del doc 030, pero la flag sigue
/// consumiendo las bajas de la limpieza del tablero anterior.
#[derive(Resource, Default)]
pub struct PreparandoSiguienteMapa(pub bool);

//
// 2. Sistema reactivo de victoria / derrota
//

/// Sistema Update (doc 027 §2): comprueba si algún bando fue aniquilado tras producirse una baja
pub fn verificar_fin_batalla(
    mut bajas: RemovedComponents<Unidad>,
    q_unidades: Query<&PerfilCombate, With<Unidad>>,
    mut estado_siguiente: ResMut<NextState<EstadoPartida>>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    mut campana: ResMut<DatosCampana>,
    mut ev_guardar: MessageWriter<EventoGuardarCampana>,
    mut preparandose: ResMut<PreparandoSiguienteMapa>,
) {
    // Solo evaluamos cuando una unidad acaba de ser eliminada del tablero
    if bajas.is_empty() {
        return;
    }
    let _ = bajas.read().count();

    // Bajas de la limpieza del doc 028: la flag la levantó
    // `limpiar_y_preparar_siguiente_mapa` al despawnar el tablero anterior. Se consume aquí y
    // la evaluación se salta: el oro y el nivel de campaña solo se granjean con combate real,
    // no con el reset del tablero (desde el plan 094 el tablero nuevo nace además con la
    // oleada del doc 030, pero las bajas de la limpieza no deben evaluarse de todos modos).
    if preparandose.0 {
        preparandose.0 = false;
        return;
    }

    let mut aliados_vivos = 0;
    let mut enemigos_vivos = 0;
    for perfil in q_unidades.iter() {
        if perfil.bando_jugador {
            aliados_vivos += 1;
        } else {
            enemigos_vivos += 1;
        }
    }

    // Caso A: Todos los aliados han caido -> DERROTA
    if aliados_vivos == 0 {
        tracing::info!("💀 ¡DERROTA! Todas tus tropas han caído en combate.");
        estado_siguiente.set(EstadoPartida::Derrota);
        return;
    }

    // Caso B: Todos los enemigos han sido eliminados -> VICTORIA
    if enemigos_vivos == 0 {
        let recompensa_oro = 100;
        tesoreria.dinero += recompensa_oro;
        campana.nivel_mapa_actual += 1;

        tracing::info!(
            "🏆 ¡VICTORIA! Has ganado +{} de Oro (Total: {}) y desbloqueado el Mapa Nivel {}.",
            recompensa_oro,
            tesoreria.dinero,
            campana.nivel_mapa_actual
        );

        // Guardamos automáticamente el progreso de la campaña al ganar
        ev_guardar.write(EventoGuardarCampana);
        estado_siguiente.set(EstadoPartida::Victoria);
    }
}

//
// 3. Interfaz visual de resultado (On Enter)
//

/// Sistema OnEnter(Victoria|Derrota) (doc 027 §3): muestra un cartel centrado en pantalla con el
/// resultado (título, recompensa y tecla de salida).
pub fn mostrar_cartel_resultado(mut commands: Commands, estado: Res<State<EstadoPartida>>) {
    let (titulo, subtitulo, color_titulo, color_fondo) = match estado.get() {
        // Doc 029 §2.1 (plan 093): el cartel de victoria es también el menú de la
        // tienda de campaña — las teclas [1]/[2]/[3] se escuchan bajo
        // `run_if(Victoria)` desde `shop_system::procesar_tienda_victoria`.
        EstadoPartida::Victoria => (
            "¡VICTORIA EN BATALLA! (+100 Oro)",
            "TIENDA DE CAMPAÑA:\n\
            [1] Reclutar Soldado (60 Oro)   |   [2] Reclutar Arquero (80 Oro)\n\
            [3] Curar Ejército +40 PV (40 Oro)\n\n\
            Pulsa [ENTER] para desplegar en el siguiente mapa",
            Color::srgb(1.0, 0.85, 0.25),
            Color::srgba(0.06, 0.16, 0.10, 0.92),
        ),
        EstadoPartida::Derrota => (
            "DERROTA TÁCTICA",
            "Tus fuerzas han sido superadas.\nPulsa [F9] para cargar tu última partida guardada",
            Color::srgb(0.95, 0.25, 0.25),
            Color::srgba(0.18, 0.06, 0.06, 0.92),
        ),
        EstadoPartida::EnCombate => return,
    };

    commands
        .spawn((
            CartelFinBatalla,
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    padding: UiRect::all(Val::Px(32.0)),
                    border_radius: BorderRadius::all(Val::Px(12.0)),
                    row_gap: Val::Px(14.0),
                    ..default()
                },
                BackgroundColor(color_fondo),
            ))
            .with_children(|caja| {
                caja.spawn((
                    Text::new(titulo),
                    TextFont {
                        font_size: FontSize::Px(38.0),
                        ..default()
                    },
                    TextColor(color_titulo),
                ));
                caja.spawn((
                    Text::new(subtitulo),
                    TextFont {
                        font_size: FontSize::Px(18.0),
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
            });
        });
}

//
// 4. Salto al siguiente mapa (Pulsando enter)
//

/// Sistema OnExit(Victoria|Derrota) (doc 027 §3): limpia el cartel al salir de Victoria o Derrota.
pub fn limpiar_cartel_resultado(
    mut commands: Commands,
    q_cartel: Query<Entity, With<CartelFinBatalla>>,
) {
    for entidad in q_cartel.iter() {
        commands.entity(entidad).despawn();
    }
}

/// Sistema Update (doc 027 §4, run_if Victoria): ENTER vuelve a `EnCombate` tras la victoria;
/// el respawn procedural del tablero es territorio del doc 028 (la cadena `OnExit(Victoria)` lo
/// hace con `dibujar_tablero_inicial` + `desplegar_reserva_en_tablero`, plan 092).
pub fn procesar_siguiente_batalla(
    teclado: Res<ButtonInput<KeyCode>>,
    mut estado_siguiente: ResMut<NextState<EstadoPartida>>,
) {
    if teclado.just_pressed(KeyCode::Enter) {
        tracing::info!("🚀 Avanzando al siguiente campo de batalla de la campaña...");
        estado_siguiente.set(EstadoPartida::EnCombate);
    }
}

/// Sistema OnExit(Victoria) (doc 028, plan 092): guarda en la reserva de campaña a los
/// supervivientes **descansados** (+30 PV con tope en la vida máxima y fatiga 0), despawnea el
/// combate anterior (casillas, unidades e indicadores) y reinicia los recursos globales para que
/// la misma cadena (`dibujar_tablero_inicial` + `desplegar_reserva_en_tablero`) redepliegue en el
/// mapa nuevo. El nivel de campaña NO se toca aquí: lo avanza `verificar_fin_batalla` al ganar.
/// Al final levanta `PreparandoSiguienteMapa` para que la evaluación de bajas del fotograma
/// siguiente no confunda el despawn de la limpieza con una nueva victoria.
pub fn limpiar_y_preparar_siguiente_mapa(
    mut commands: Commands,
    q_casillas: Query<Entity, With<CasillaVisual>>,
    q_supervivientes: Query<
        (&Estadisticas, &PerfilCombate, &Experiencia, &EconomiaUnidad),
        With<Unidad>,
    >,
    q_unidades: Query<Entity, With<Unidad>>,
    q_indicadores_rango: Query<Entity, With<IndicadorRango>>,
    q_indicadores_ruta: Query<Entity, With<IndicadorRuta>>,
    mut tablero: ResMut<TableroTactico>,
    mut cola: ResMut<ColaIniciativa>,
    mut entorno: ResMut<EntornoBatalla>,
    mut campana: ResMut<DatosCampana>,
    mut preparandose: ResMut<PreparandoSiguienteMapa>,
) {
    // 1. Reserva descansada: supervivientes con +30 PV (tope en vida máxima) y fatiga 0 (doc 028).
    // Sin supervivientes la reserva no se pisa (la guarda del if evita borrar la de campaña).
    let nueva_reserva = reserva_de_supervivientes(q_supervivientes, 30, 0);
    if !nueva_reserva.is_empty() {
        // Doc 029 §2.2 (plan 093): los reclutas comprados en la tienda de campaña
        // **sobreviven** al reset — se colocan detrás de los supervivientes
        // descansados en vez de que el snapshot del tablero los sobrescriba.
        let reclutas: Vec<VeteranoGuardado> = campana
            .reserva_veteranos
            .iter()
            .filter(|v| v.recluta)
            .cloned()
            .collect();
        campana.reserva_veteranos = nueva_reserva;
        campana.reserva_veteranos.extend(reclutas);
    }

    // 2. Eliminamos todas las entidades visuales y lógicas del combate anterior
    // Nota: en Bevy 0.20 despawn() elimina tambien las barras de vida hijas de cada unidad
    // (los hijos enlazados por Children se despawnan recursivamente con el padre)
    for ent in q_casillas.iter() {
        commands.entity(ent).despawn();
    }
    for ent in q_unidades.iter() {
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

    // 4. Levantamos la flag: el despawn de arriba produce bajas de `Unidad` que
    // `verificar_fin_batalla` consumirá y descartará en el fotograma siguiente.
    preparandose.0 = true;

    tracing::info!(
        "🧹 Tablero limpiado. Preparando Mapa Nivel {} con {} veteranos descansados.",
        campana.nivel_mapa_actual,
        campana.reserva_veteranos.len()
    );
}

//
// Tests del doc 027: resolución de la batalla (victoria/derrota), ciclo de vida del
// cartel y transición de estado. Sin ventana: `MinimalPlugins` + `StatesPlugin` +
// `init_state` a mano.
// Las transiciones de Bevy 0.20 se aplican «cada fotograma después de PreUpdate», así
// que un `NextState` escrito en Update se materializa (OnEnter/OnExit incluidos) en el
// `app.update()` SIGUIENTE: los tests que matan una ficha actualizan dos veces.
// `MinimalPlugins` no trae la máquina de estados: `StatesPlugin` va a mano.
//
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_systems::{
        EventoFinTurno, PosicionHex, calcular_linea_de_tiempo, detectar_input_fin_turno,
        generar_oleada_mapa_nuevo,
    };
    use crate::hex_grid::{HexCoord, TipoTerreno};
    use crate::render_system::dibujar_tablero_inicial;
    use crate::save_system::{VeteranoGuardado, desplegar_reserva_en_tablero};
    use bevy::MinimalPlugins;
    use bevy::state::app::StatesPlugin;

    /// Espía de guardados de campaña: acumula los `EventoGuardarCampana` que emite
    /// `verificar_fin_batalla` al ganar — mismo patrón que `GuardadosDetectados` en
    /// la batería de `save_system`.
    #[derive(Resource, Default)]
    struct GuardadosDetectados {
        cantidad: usize,
    }

    fn contador_guardados(
        mut eventos: MessageReader<EventoGuardarCampana>,
        mut contador: ResMut<GuardadosDetectados>,
    ) {
        contador.cantidad += eventos.read().count();
    }

    /// App de prueba: `MinimalPlugins` + `StatesPlugin` (sin ventana ni audio), la
    /// máquina de estados inicializada y los cuatro sistemas del doc 027 en sus
    /// schedules, más el espía.
    fn app_battle_end() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin));
        app.init_state::<EstadoPartida>()
            .add_message::<EventoGuardarCampana>()
            .insert_resource(TesoreriaJugador::default())
            .insert_resource(DatosCampana {
                nivel_mapa_actual: 1, // la campaña arranca en el mapa 1
                ..default()
            })
            .insert_resource(ButtonInput::<KeyCode>::default())
            .init_resource::<PreparandoSiguienteMapa>()
            .init_resource::<GuardadosDetectados>()
            .add_systems(
                Update,
                (
                    verificar_fin_batalla,
                    contador_guardados.after(verificar_fin_batalla),
                    procesar_siguiente_batalla.run_if(in_state(EstadoPartida::Victoria)),
                ),
            )
            .add_systems(OnEnter(EstadoPartida::Victoria), mostrar_cartel_resultado)
            .add_systems(OnEnter(EstadoPartida::Derrota), mostrar_cartel_resultado)
            .add_systems(OnExit(EstadoPartida::Victoria), limpiar_cartel_resultado)
            .add_systems(OnExit(EstadoPartida::Derrota), limpiar_cartel_resultado);
        app
    }

    /// Ficha de prueba con su perfil de combate (el conteo de vivos lo itera).
    /// `PerfilCombate` no deriva `Default`: se construye a mano con valores neutros.
    fn spawn_ficha(app: &mut App, bando_jugador: bool) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                PerfilCombate {
                    dano_base: 10,
                    defensa_base: 5,
                    rango_ataque: 1,
                    rasgos: Vec::new(),
                    bando_jugador,
                },
            ))
            .id()
    }

    /// Cuenta las fichas vivas de un bando con la misma query que usa el sistema.
    fn vivos(app: &mut App, bando_jugador: bool) -> usize {
        app.world_mut()
            .query::<(&PerfilCombate, &Unidad)>()
            .iter(app.world())
            .filter(|(perfil, _)| perfil.bando_jugador == bando_jugador)
            .count()
    }

    fn oro(app: &App) -> i32 {
        app.world().resource::<TesoreriaJugador>().dinero
    }

    fn estado_actual(app: &App) -> EstadoPartida {
        *app.world().resource::<State<EstadoPartida>>().get()
    }

    fn guardados(app: &App) -> usize {
        app.world().resource::<GuardadosDetectados>().cantidad
    }

    /// Los textos pintados por el cartel (en estos tests los únicos `Text` del mundo
    /// son los del cartel de resultado: título y subtítulo).
    fn titulos_cartel(app: &mut App) -> Vec<String> {
        app.world_mut()
            .query::<&Text>()
            .iter(app.world())
            .map(|texto| texto.0.clone())
            .collect()
    }

    /// Inserta la pulsación de teclado en un mundo sin ventana (mismo patrón que
    /// `save_system::tests::pulsar`).
    fn pulsar(app: &mut App, tecla: KeyCode) {
        app.world_mut()
            .insert_resource(ButtonInput::<KeyCode>::default());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(tecla);
    }

    /// Mata una ficha y aplica la transición que dispara `verificar_fin_batalla`:
    /// un `update` escribe el `NextState` y el siguiente lo aplica (OnEnter incluido).
    fn matar_y_transicionar(app: &mut App, entidad: Entity) {
        app.world_mut().despawn(entidad);
        app.update();
        app.update();
    }

    // — Resolución de la batalla —

    #[test]
    fn la_muerte_del_ultimo_enemigo_declara_la_victoria() {
        let mut app = app_battle_end();
        spawn_ficha(&mut app, true);
        let enemigo = spawn_ficha(&mut app, false);

        // El sistema solo evalúa cuando hay bajas: muere el último enemigo.
        matar_y_transicionar(&mut app, enemigo);

        assert_eq!(estado_actual(&app), EstadoPartida::Victoria);
        assert_eq!(vivos(&mut app, false), 0);
    }

    #[test]
    fn la_victoria_paga_cien_oro_y_sube_un_nivel_de_campana() {
        let mut app = app_battle_end();
        spawn_ficha(&mut app, true);
        let enemigo = spawn_ficha(&mut app, false);

        matar_y_transicionar(&mut app, enemigo);

        assert_eq!(estado_actual(&app), EstadoPartida::Victoria);
        assert_eq!(
            oro(&app),
            100,
            "la victoria paga la recompensa de +100 de oro"
        );
        assert_eq!(
            app.world().resource::<DatosCampana>().nivel_mapa_actual,
            2,
            "la victoria avanza la campaña de nivel 1 a 2"
        );
    }

    #[test]
    fn la_victoria_emite_un_solo_evento_de_guardado_de_campana() {
        let mut app = app_battle_end();
        spawn_ficha(&mut app, true);
        let enemigo = spawn_ficha(&mut app, false);

        matar_y_transicionar(&mut app, enemigo);
        app.update(); // un fotograma más: la baja ya no se repite y el evento no se duplica

        assert_eq!(
            guardados(&app),
            1,
            "la victoria dispara exactamente un guardado automático"
        );
    }

    #[test]
    fn la_muerte_del_ultimo_aliado_declara_la_derrota_sin_premio() {
        let mut app = app_battle_end();
        let aliado = spawn_ficha(&mut app, true);
        spawn_ficha(&mut app, false);

        matar_y_transicionar(&mut app, aliado);

        assert_eq!(estado_actual(&app), EstadoPartida::Derrota);
        assert_eq!(oro(&app), 0, "la derrota no paga recompensa");
        assert_eq!(
            app.world().resource::<DatosCampana>().nivel_mapa_actual,
            1,
            "la derrota no avanza la campaña"
        );
    }

    #[test]
    fn sin_bajas_el_sistema_no_toca_nada() {
        let mut app = app_battle_end();
        spawn_ficha(&mut app, true);
        spawn_ficha(&mut app, false);

        app.update();
        app.update();

        assert_eq!(estado_actual(&app), EstadoPartida::EnCombate);
        assert_eq!(oro(&app), 0);
        assert_eq!(guardados(&app), 0);
    }

    #[test]
    fn si_quedan_vivos_de_ambos_bandos_no_hay_fin_de_batalla() {
        let mut app = app_battle_end();
        spawn_ficha(&mut app, true);
        spawn_ficha(&mut app, true);
        let enemigo_1 = spawn_ficha(&mut app, false);
        spawn_ficha(&mut app, false);

        // Muere uno de los dos enemigos: sigue quedando vida enemiga y la batalla continúa.
        matar_y_transicionar(&mut app, enemigo_1);

        assert_eq!(vivos(&mut app, false), 1);
        assert_eq!(estado_actual(&app), EstadoPartida::EnCombate);
        assert_eq!(oro(&app), 0);
    }

    // — Ciclo de vida del cartel —

    #[test]
    fn la_victoria_pinta_un_cartel_con_su_titulo() {
        let mut app = app_battle_end();
        spawn_ficha(&mut app, true);
        let enemigo = spawn_ficha(&mut app, false);

        matar_y_transicionar(&mut app, enemigo);

        let titulos = titulos_cartel(&mut app);
        assert!(
            titulos.iter().any(|t| t.contains("¡VICTORIA EN BATALLA!")),
            "el cartel de victoria lleva su título; titulos = {titulos:?}"
        );
        assert!(
            titulos.iter().any(|t| t.contains("[ENTER]")),
            "el cartel indica la tecla de salida; titulos = {titulos:?}"
        );
    }

    #[test]
    fn la_derrota_pinta_un_cartel_con_su_titulo() {
        let mut app = app_battle_end();
        let aliado = spawn_ficha(&mut app, true);
        spawn_ficha(&mut app, false);

        matar_y_transicionar(&mut app, aliado);

        let titulos = titulos_cartel(&mut app);
        assert!(
            titulos.iter().any(|t| t.contains("DERROTA TÁCTICA")),
            "el cartel de derrota lleva su título; titulos = {titulos:?}"
        );
        assert!(
            titulos.iter().any(|t| t.contains("[F9]")),
            "el cartel de derrota ofrece cargar la partida; titulos = {titulos:?}"
        );
    }

    #[test]
    fn en_combate_no_hay_cartel() {
        let mut app = app_battle_end();
        spawn_ficha(&mut app, true);
        spawn_ficha(&mut app, false);

        app.update();

        assert_eq!(
            app.world_mut()
                .query::<&CartelFinBatalla>()
                .iter(app.world())
                .count(),
            0
        );
    }

    #[test]
    fn limpiar_cartel_resultado_despawnea_el_cartel_al_salir() {
        let mut app = app_battle_end();
        spawn_ficha(&mut app, true);
        let enemigo = spawn_ficha(&mut app, false);

        matar_y_transicionar(&mut app, enemigo); // victoria + cartel pintado
        assert_eq!(
            app.world_mut()
                .query::<&CartelFinBatalla>()
                .iter(app.world())
                .count(),
            1
        );

        // Salimos de Victoria: OnExit(Victoria) limpia el cartel en la transición.
        app.world_mut()
            .resource_mut::<NextState<EstadoPartida>>()
            .set(EstadoPartida::EnCombate);
        app.update();
        app.update(); // la transición se aplica al fotograma siguiente

        assert_eq!(estado_actual(&app), EstadoPartida::EnCombate);
        assert_eq!(
            app.world_mut()
                .query::<&CartelFinBatalla>()
                .iter(app.world())
                .count(),
            0,
            "el cartel ha sido despawnado al salir de Victoria"
        );
    }

    // — Transición y teclas —

    #[test]
    fn enter_en_victoria_vuelve_a_en_combate() {
        let mut app = app_battle_end();
        spawn_ficha(&mut app, true);
        let enemigo = spawn_ficha(&mut app, false);

        matar_y_transicionar(&mut app, enemigo);
        assert_eq!(estado_actual(&app), EstadoPartida::Victoria);

        // ENTER solo se procesa bajo run_if(Victoria): pulsamos y actualizamos.
        pulsar(&mut app, KeyCode::Enter);
        app.update(); // procesar_siguiente_batalla escribe NextState(EnCombate)
        app.update(); // la transición se aplica y OnExit(Victoria) limpia el cartel

        assert_eq!(
            estado_actual(&app),
            EstadoPartida::EnCombate,
            "ENTER tras la victoria devuelve el control al tablero"
        );
    }

    #[test]
    fn enter_en_derrota_no_hace_nada() {
        let mut app = app_battle_end();
        let aliado = spawn_ficha(&mut app, true);
        spawn_ficha(&mut app, false);

        matar_y_transicionar(&mut app, aliado);
        assert_eq!(estado_actual(&app), EstadoPartida::Derrota);

        pulsar(&mut app, KeyCode::Enter);
        app.update();
        app.update();

        assert_eq!(
            estado_actual(&app),
            EstadoPartida::Derrota,
            "ENTER no desbloquea la derrota: el jugador debe cargar (F9)"
        );
    }

    // — Congelación del tablero fuera de EnCombate (doc 027 §2) —

    /// Espía de fin de turno: acumula los `EventoFinTurno` que escribe
    /// `detectar_input_fin_turno` — mismo patrón que los contadores de la
    /// batería de `game_systems`.
    #[derive(Resource, Default)]
    struct FinsDeTurnoDetectados {
        cantidad: usize,
    }

    fn contador_fins_de_turno(
        mut eventos: MessageReader<EventoFinTurno>,
        mut contador: ResMut<FinsDeTurnoDetectados>,
    ) {
        contador.cantidad += eventos.read().count();
    }

    /// App con el input de fin de turno del tablero congelado por la misma puerta
    /// que `main.rs` (`run_if(EnCombate)`) más su espía.
    fn app_congelacion() -> App {
        let mut app = app_battle_end();
        app.add_message::<EventoFinTurno>()
            .init_resource::<FinsDeTurnoDetectados>()
            .add_systems(
                Update,
                (
                    detectar_input_fin_turno.run_if(in_state(EstadoPartida::EnCombate)),
                    contador_fins_de_turno.after(detectar_input_fin_turno),
                ),
            );
        app
    }

    #[test]
    fn dentro_de_en_combate_espacio_emite_fin_de_turno() {
        let mut app = app_congelacion();

        pulsar(&mut app, KeyCode::Space);
        app.update();

        assert_eq!(
            app.world().resource::<FinsDeTurnoDetectados>().cantidad,
            1,
            "en EnCombate el Espacio llega al correo"
        );
    }

    #[test]
    fn fuera_de_en_combate_espacio_no_emite_fin_de_turno() {
        let mut app = app_congelacion();
        spawn_ficha(&mut app, true);
        let enemigo = spawn_ficha(&mut app, false);

        matar_y_transicionar(&mut app, enemigo); // → Victoria: tablero congelado
        assert_eq!(estado_actual(&app), EstadoPartida::Victoria);

        pulsar(&mut app, KeyCode::Space);
        app.update();
        app.update();

        assert_eq!(
            app.world().resource::<FinsDeTurnoDetectados>().cantidad,
            0,
            "en Victoria el Espacio no emite fin de turno: el tablero está congelado"
        );
    }

    // — Reset y siguiente mapa (doc 028, plan 092) —

    /// Ficha completa de prueba: unidad con estadísticas, economía y experiencia
    /// (las que consume `limpiar_y_preparar_siguiente_mapa` al montar la reserva).
    fn spawn_combatiente(
        app: &mut App,
        bando_jugador: bool,
        es_heroe: bool,
        vida_actual: i32,
    ) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                PerfilCombate {
                    dano_base: 10,
                    defensa_base: 5,
                    rango_ataque: 1,
                    rasgos: Vec::new(),
                    bando_jugador,
                },
                Estadisticas {
                    vida_actual,
                    vida_maxima: 100,
                    velocidad: 10,
                },
                Experiencia::default(),
                EconomiaUnidad {
                    costo_mantenimiento: if es_heroe { 0 } else { 10 },
                    es_heroe,
                },
            ))
            .id()
    }

    /// Cuenta las entidades con el marcador `M` (limpiezas del reset).
    fn contar<M: Component>(app: &mut App) -> usize {
        app.world_mut().query::<&M>().iter(app.world()).count()
    }

    /// App del reset del doc 028: los recursos que
    /// `limpiar_y_preparar_siguiente_mapa` lee y escribe, y el sistema en `Update`
    /// (no depende del estado; en la app real corre en `OnExit(Victoria)` — la
    /// cadena completa la prueba `la_cadena_onexit_victoria_…` más abajo).
    fn app_reset() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<TableroTactico>()
            .init_resource::<ColaIniciativa>()
            .init_resource::<EntornoBatalla>()
            .insert_resource(DatosCampana {
                nivel_mapa_actual: 2, // la campaña viene de una victoria previa
                ..default()
            })
            .init_resource::<PreparandoSiguienteMapa>()
            .add_systems(Update, limpiar_y_preparar_siguiente_mapa);
        app
    }

    /// Veterano genérico de reserva para los tests del reset.
    fn veterano(nombre: &str, vida_actual: i32, fatiga: u32) -> VeteranoGuardado {
        VeteranoGuardado {
            nombre: nombre.to_string(),
            es_heroe: false,
            vida_actual,
            vida_maxima: 100,
            velocidad: 10,
            dano_base: 10,
            defensa_base: 5,
            rango_ataque: 1,
            rasgos: Vec::new(),
            xp_actual: 0,
            nivel: 0,
            fatiga,
            recluta: false,
        }
    }

    #[test]
    fn el_reset_descansa_a_los_supervivientes_con_tope_y_fatiga_cero() {
        let mut app = app_reset();
        spawn_combatiente(&mut app, true, true, 40); // héroe: 40 + 30 = 70
        spawn_combatiente(&mut app, true, false, 95); // veterano: 95 + 30 topa en 100
        spawn_combatiente(&mut app, false, false, 50); // enemigo: no se guarda

        app.update();

        let campana = app.world().resource::<DatosCampana>();
        let reserva = &campana.reserva_veteranos;
        assert_eq!(
            reserva.len(),
            2,
            "solo los supervivientes del bando jugador entran en la reserva"
        );
        let heroe = reserva
            .iter()
            .find(|v| v.es_heroe)
            .expect("el héroe está en la reserva");
        assert_eq!(heroe.nombre, "Comandante (Héroe)");
        assert_eq!(heroe.vida_actual, 70, "la curación del descanso es +30 PV");
        assert_eq!(heroe.fatiga, 0, "el descanso deja la fatiga a 0");
        let veterano = reserva
            .iter()
            .find(|v| !v.es_heroe)
            .expect("el veterano está en la reserva");
        assert_eq!(
            veterano.vida_actual, 100,
            "95 + 30 topa en la vida máxima (100)"
        );
        assert_eq!(veterano.fatiga, 0);
        assert_eq!(
            campana.nivel_mapa_actual, 2,
            "el reset no toca el nivel de campaña (lo avanza verificar_fin_batalla)"
        );
    }

    #[test]
    fn el_reset_despawnea_casillas_unidades_e_indicadores() {
        let mut app = app_reset();
        for _ in 0..3 {
            app.world_mut().spawn(CasillaVisual);
        }
        for _ in 0..2 {
            app.world_mut().spawn(IndicadorRango);
        }
        for _ in 0..2 {
            app.world_mut().spawn(IndicadorRuta);
        }
        spawn_combatiente(&mut app, true, false, 100);
        spawn_combatiente(&mut app, false, false, 100);

        app.update();

        assert_eq!(
            contar::<CasillaVisual>(&mut app),
            0,
            "las casillas se limpian"
        );
        assert_eq!(contar::<Unidad>(&mut app), 0, "las unidades se limpian");
        assert_eq!(
            contar::<IndicadorRango>(&mut app),
            0,
            "los indicadores de rango se limpian"
        );
        assert_eq!(
            contar::<IndicadorRuta>(&mut app),
            0,
            "los indicadores de ruta se limpian"
        );
    }

    #[test]
    fn el_reset_reinicia_tablero_cola_y_entorno() {
        let mut app = app_reset();
        {
            let mut tablero = app.world_mut().resource_mut::<TableroTactico>();
            tablero
                .casillas
                .insert(HexCoord::new(0, 0), TipoTerreno::Llanura);
            tablero
                .casillas
                .insert(HexCoord::new(1, 0), TipoTerreno::Montana);
        }
        let e1 = app.world_mut().spawn_empty().id();
        let e2 = app.world_mut().spawn_empty().id();
        {
            let mut cola = app.world_mut().resource_mut::<ColaIniciativa>();
            cola.orden_unidades = vec![e1, e2];
            cola.indice_actual = 1;
        }
        {
            let mut entorno = app.world_mut().resource_mut::<EntornoBatalla>();
            entorno.ronda_actual = 7;
            entorno.momento = MomentoDia::Noche;
            entorno.clima = ClimaActual::Lluvia;
        }

        app.update();

        assert!(
            app.world().resource::<TableroTactico>().casillas.is_empty(),
            "el tablero se vacía para el mapa nuevo"
        );
        let cola = app.world().resource::<ColaIniciativa>();
        assert!(
            cola.orden_unidades.is_empty(),
            "la cola de iniciativa se vacía"
        );
        assert_eq!(
            cola.indice_actual, 0,
            "la iniciativa vuelve al primer puesto"
        );
        let entorno = app.world().resource::<EntornoBatalla>();
        assert_eq!(entorno.ronda_actual, 1, "la ronda vuelve a 1");
        assert_eq!(entorno.momento, MomentoDia::Dia, "el entorno vuelve de día");
        assert_eq!(entorno.clima, ClimaActual::Despejado, "el clima despeja");
    }

    #[test]
    fn el_reset_sin_supervivientes_no_pisa_la_reserva_de_campana() {
        let mut app = app_reset();
        app.world_mut()
            .resource_mut::<DatosCampana>()
            .reserva_veteranos = vec![veterano("Escuadra previa", 80, 1)];
        spawn_combatiente(&mut app, false, false, 100); // solo enemigo: cero supervivientes

        app.update();

        let reserva = &app.world().resource::<DatosCampana>().reserva_veteranos;
        assert_eq!(
            reserva.len(),
            1,
            "sin supervivientes la reserva de campaña se conserva intacta"
        );
        assert_eq!(reserva[0].nombre, "Escuadra previa");
    }

    /// App de la cadena end-to-end del doc 028: `app_battle_end` + los recursos de
    /// assets y tablero que consumen `dibujar_tablero_inicial`, `generar_oleada_mapa_nuevo`
    /// y `desplegar_reserva_en_tablero`, y los cinco sistemas de la cadena `OnExit(Victoria)`
    /// de `main.rs` —falta `limpiar_cartel_resultado`, que cubren otros tests— (encadenados
    /// igual que allí). No registra `sistema_guardar_campana`: el evento de guardado de la victoria no toca
    /// disco en este test (la prioridad memoria-vs-disco la fija la batería de save).
    fn app_cadena() -> App {
        let mut app = app_battle_end();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<TableroTactico>()
            .init_resource::<ColaIniciativa>()
            .init_resource::<EntornoBatalla>()
            .add_systems(
                OnExit(EstadoPartida::Victoria),
                (
                    limpiar_y_preparar_siguiente_mapa,
                    dibujar_tablero_inicial,
                    generar_oleada_mapa_nuevo,
                    desplegar_reserva_en_tablero,
                    calcular_linea_de_tiempo,
                )
                    .chain(),
            );
        app
    }

    /// Cadena `OnExit(Victoria)` completa del plan 094: tras la victoria el tablero se
    /// reemplaza (doc 028), el mapa nuevo nace con su oleada escalada (doc 030: aquí
    /// nivel 2 → orco + trasgo + esqueleto) y el veterano descansado se redepliega.
    /// Las bajas de la limpieza no re-disparan la evaluación (flag `PreparandoSiguienteMapa`).
    #[test]
    fn la_cadena_onexit_victoria_reemplaza_el_tablero_con_veteranos_descansados() {
        let mut app = app_cadena();
        // Campaña con un héroe herido en reserva (el snapshot del guardado lo
        // dejó así: sin curación y fatigado) y la misma ficha en el tablero.
        app.world_mut()
            .resource_mut::<DatosCampana>()
            .reserva_veteranos = vec![{
            let mut v = veterano("Comandante (Héroe)", 40, 1);
            v.es_heroe = true;
            v
        }];
        spawn_combatiente(&mut app, true, true, 40);
        let enemigo = spawn_combatiente(&mut app, false, false, 100);

        matar_y_transicionar(&mut app, enemigo); // → Victoria: +100 oro, nivel 1→2
        assert_eq!(estado_actual(&app), EstadoPartida::Victoria);

        pulsar(&mut app, KeyCode::Enter);
        app.update(); // procesar_siguiente_batalla escribe NextState(EnCombate)
        app.update(); // la transición aplica la cadena OnExit(Victoria)

        assert_eq!(
            estado_actual(&app),
            EstadoPartida::EnCombate,
            "la cadena termina devolviendo el control al tablero"
        );
        assert!(
            !app.world().resource::<TableroTactico>().casillas.is_empty(),
            "dibujar_tablero_inicial genera el mapa nuevo"
        );
        assert_eq!(
            vivos(&mut app, true),
            1,
            "el veterano descansado se redepliega junto a la oleada del mapa nuevo"
        );
        // La oleada del doc 030 (plan 094) nace con el mapa nuevo: la campaña
        // avanzó a nivel 2, así que la oleada es orco + trasgo + esqueleto sobre
        // sus coordenadas enemigas del GDD 01.
        assert_eq!(
            vivos(&mut app, false),
            3,
            "la oleada del nivel 2 spawnea orco, trasgo y esqueleto"
        );
        let coordenadas: Vec<HexCoord> = app
            .world_mut()
            .query::<&PosicionHex>()
            .iter(app.world())
            .map(|pos| pos.0)
            .collect();
        for coord in [
            HexCoord::new(2, -3), // orco
            HexCoord::new(1, -3), // trasgo
            HexCoord::new(3, -3), // esqueleto
        ] {
            assert!(
                coordenadas.contains(&coord),
                "la oleada despliega su tropa en {coord:?}"
            );
        }
        // El veterano descansado se redepliega en la primera zona de despliegue
        // (`(0,1)`); las tropas de la oleada están en sus coordenadas enemigas, así
        // que el filtro por casilla aísla al héroe curado.
        let heroe_replegado = app
            .world_mut()
            .query_filtered::<(Entity, &PosicionHex), With<Unidad>>()
            .iter(app.world())
            .find(|(_, pos)| pos.0 == HexCoord::new(0, 1))
            .map(|(ent, _)| ent)
            .expect("hay un veterano redeplegado en (0,1)");
        let stats = app
            .world()
            .get::<Estadisticas>(heroe_replegado)
            .expect("stats del veterano redeplegado");
        assert_eq!(
            stats.vida_actual, 70,
            "el héroe redeplegado entra curado (40 + 30, con tope)"
        );
        // El despliegue consume la reserva (doc 029, plan 093): el descansado
        // ya está en el tablero y la reserva queda vacía hasta la próxima
        // victoria (cuando el guardado y el reset la vuelvan a llenar).
        let reserva = &app.world().resource::<DatosCampana>().reserva_veteranos;
        assert!(
            reserva.is_empty(),
            "la reserva descansada se consume al redeplegar"
        );

        // La limpieza del doc 028 despawnea unidades: sus bajas NO deben
        // re-evaluarse — la flag `PreparandoSiguienteMapa` las consume y el oro
        // y el nivel solo se granjean con combate real, no con el reset.
        app.update();
        app.update();
        assert_eq!(oro(&app), 100, "la victoria se paga una sola vez");
        assert_eq!(
            app.world().resource::<DatosCampana>().nivel_mapa_actual,
            2,
            "el nivel de campaña no se infla tras el reset"
        );
        assert_eq!(
            estado_actual(&app),
            EstadoPartida::EnCombate,
            "el reset no re-dispara la victoria"
        );
    }
}
