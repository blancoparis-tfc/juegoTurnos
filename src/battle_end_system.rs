use bevy::prelude::*;

use crate::combat_system::PerfilCombate;
use crate::game_systems::{TesoreriaJugador, Unidad};
use crate::save_system::{DatosCampana, EventoGuardarCampana};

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
) {
    // Solo evaluamos cuando una unidad acaba de ser eliminada del tablero
    if bajas.is_empty() {
        return;
    }
    let _ = bajas.read().count();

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
pub fn mostrar_cartel_resultado(
    mut commands: Commands,
    estado: Res<State<EstadoPartida>>,
) {
    let (titulo, subtitulo, color_titulo, color_fondo) = match estado.get() {
        EstadoPartida::Victoria => (
            "¡VICTORIA EN BATALLA!",
            "Recompensa: +100 Oro  |  Progreso guardado automáticamente\nPulsa [ENTER] para desplegar en el siguiente mapa",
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
/// el respawn procedural del tablero es territory del doc 028.
pub fn procesar_siguiente_batalla(
    teclado: Res<ButtonInput<KeyCode>>,
    mut estado_siguiente: ResMut<NextState<EstadoPartida>>,
) {
    if teclado.just_pressed(KeyCode::Enter) {
        tracing::info!("🚀 Avanzando al siguiente campo de batalla de la campaña...");
        estado_siguiente.set(EstadoPartida::EnCombate);
    }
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
    use crate::game_systems::{EventoFinTurno, detectar_input_fin_turno};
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
        assert_eq!(oro(&app), 100, "la victoria paga la recompensa de +100 de oro");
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
}
