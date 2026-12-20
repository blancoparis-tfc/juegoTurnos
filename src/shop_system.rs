use crate::combat_system::{PerfilCombate, RasgoCombate};
use crate::game_systems::{Estadisticas, TesoreriaJugador, Unidad};
use crate::save_system::{DatosCampana, EventoGuardarCampana, VeteranoGuardado};
use bevy::prelude::*;

/// Número máximo de tropas permitidas en el ejército del jugador (doc 029):
/// no puede superar las zonas de despliegue de `desplegar_reserva_en_tablero`
/// (cinco, desde el plan 093).
const MAX_UNIDADES_EJERCITO: usize = 5;

/// Sistema Update (doc 029, plan 093; registrado en `main.rs` con
/// `run_if(in_state(EstadoPartida::Victoria))`): la **tienda de campaña** entre
/// batallas. Mientras el cartel de victoria está en pantalla escucha las teclas
/// [1], [2] y [3]:
///
/// * **[1] Soldado de Línea (60 Oro)**: infantería equilibrada — 90/90 PV,
///   22 daño / 8 defensa, rango 1, velocidad 12, `[InfanteriaLigera]`.
/// * **[2] Arquero Explorador (80 Oro)**: ataque a distancia — 70/70 PV,
///   20 daño / 4 defensa, rango 2, velocidad 15, `[Distancia]`.
/// * **[3] Raciones Médicas de Campaña (40 Oro)**: cura +40 PV (con tope en la
///   vida máxima) a todos los supervivientes del tablero y a los veteranos de
///   la reserva.
///
/// Los reclutas entran en `campana.reserva_veteranos` con `recluta: true`
/// (discriminador del plan 093): el guardado automático y el reset de la
/// campaña los conservan en vez de sobrescribirlos. La adaptación del doc 029 a
/// la API viva del repo: `UnidadGuardada` → `VeteranoGuardado`,
/// `ejercito_reserva` → `reserva_veteranos`, `iniciativa` → `velocidad` y
/// `Rasgo::Infanteria`/`Rasgo::Distancia` → `RasgoCombate::InfanteriaLigera`/
/// `RasgoCombate::Distancia`.
///
/// El conteo del ejército es supervivientes del tablero + **reclutas** de la
/// reserva: el snapshot de supervivientes que el guardado deja en reserva no
/// cuenta doble (son las mismas tropas que siguen vivas en el tablero). Las
/// tres opciones son **independientes**: el ejército lleno bloquea el reclutamiento
/// pero no la curación (GDD 05).
pub fn procesar_tienda_victoria(
    teclado: Res<ButtonInput<KeyCode>>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    mut campana: ResMut<DatosCampana>,
    mut q_supervivientes: Query<(&mut Estadisticas, &PerfilCombate), With<Unidad>>,
    mut ev_guardar: MessageWriter<EventoGuardarCampana>,
) {
    // Contamos cuántos aliados siguen vivos actualmente en el tablero…
    let aliados_actuales = q_supervivientes
        .iter()
        .filter(|(_, perfil)| perfil.bando_jugador)
        .count();
    // …y sólo los reclutas de la reserva: el snapshot de supervivientes que el
    // guardado deja en reserva son las mismas tropas del tablero (no cuentan doble).
    let reclutas_en_reserva = campana.reserva_veteranos.iter().filter(|v| v.recluta).count();
    let ejercito_actual = aliados_actuales + reclutas_en_reserva;

    // ------------------------------------------
    // OPCIÓN: CONTRATAR SOLDADO DE LÍNEA (60 Oro)
    // ------------------------------------------
    if teclado.just_pressed(KeyCode::Digit1) {
        let coste = 60;
        if ejercito_actual >= MAX_UNIDADES_EJERCITO {
            tracing::info!(
                "🚫 Ejército completo (máximo {} unidades).",
                MAX_UNIDADES_EJERCITO
            );
        } else if tesoreria.dinero >= coste {
            tesoreria.dinero -= coste;

            campana.reserva_veteranos.push(VeteranoGuardado {
                nombre: "Soldado Recluta".to_string(),
                es_heroe: false,
                vida_actual: 90,
                vida_maxima: 90,
                velocidad: 12,
                dano_base: 22,
                defensa_base: 8,
                rango_ataque: 1,
                rasgos: vec![RasgoCombate::InfanteriaLigera],
                xp_actual: 0,
                nivel: 0,
                fatiga: 0,
                recluta: true,
            });
            tracing::info!(
                "🛡️ ¡Soldado de Línea reclutado por {} Oro! (Oro restante: {})",
                coste,
                tesoreria.dinero
            );
            ev_guardar.write(EventoGuardarCampana);
        } else {
            tracing::info!(
                "🚫 Oro insuficiente (necesitas {} Oro, tienes {}).",
                coste,
                tesoreria.dinero
            );
        }
    }

    // ------------------------------------------
    // OPCIÓN: CONTRATAR ARQUERO EXPLORADOR (80 Oro)
    // ------------------------------------------
    if teclado.just_pressed(KeyCode::Digit2) {
        let coste = 80;
        if ejercito_actual >= MAX_UNIDADES_EJERCITO {
            tracing::info!(
                "🚫 Ejército completo (máximo {} unidades).",
                MAX_UNIDADES_EJERCITO
            );
        } else if tesoreria.dinero >= coste {
            tesoreria.dinero -= coste;

            campana.reserva_veteranos.push(VeteranoGuardado {
                nombre: "Arquero Recluta".to_string(),
                es_heroe: false,
                vida_actual: 70,
                vida_maxima: 70,
                velocidad: 15,
                dano_base: 20,
                defensa_base: 4,
                rango_ataque: 2,
                rasgos: vec![RasgoCombate::Distancia],
                xp_actual: 0,
                nivel: 0,
                fatiga: 0,
                recluta: true,
            });
            tracing::info!(
                "🏹 ¡Arquero Explorador reclutado por {} Oro! (Oro restante: {})",
                coste,
                tesoreria.dinero
            );
            ev_guardar.write(EventoGuardarCampana);
        } else {
            tracing::info!(
                "🚫 Oro insuficiente (necesitas {} Oro, tienes {}).",
                coste,
                tesoreria.dinero
            );
        }
    }

    // ------------------------------------------
    // OPCIÓN: CURACIÓN DE CAMPAÑA +40 PV (40 Oro)
    // ------------------------------------------
    // No depende del ejército lleno: curar siempre está permitido (GDD 05).
    if teclado.just_pressed(KeyCode::Digit3) {
        let coste = 40;
        if tesoreria.dinero >= coste {
            tesoreria.dinero -= coste;

            // Curamos tanto a los supervivientes en tablero como a los ya guardados en reserva
            for (mut stats, perfil) in q_supervivientes.iter_mut() {
                if perfil.bando_jugador {
                    stats.vida_actual = (stats.vida_actual + 40).min(stats.vida_maxima);
                }
            }
            for unidad in campana.reserva_veteranos.iter_mut() {
                unidad.vida_actual = (unidad.vida_actual + 40).min(unidad.vida_maxima);
            }

            tracing::info!(
                "⚕️ ¡Raciones médicas aplicadas! Todas tus tropas recuperan +40 PV."
            );
            ev_guardar.write(EventoGuardarCampana);
        } else {
            tracing::info!(
                "🚫 Oro insuficiente (necesitas {} Oro, tienes {})",
                coste,
                tesoreria.dinero
            );
        }
    }
}

//
// Tests del doc 029: la tienda de campaña entre batallas. Patrón del repo:
// `App` + `MinimalPlugins` (nunca `DefaultPlugins` — abriría ventana y audio);
// el teclado sin ventana se simula insertando `ButtonInput::<KeyCode>` y
// pulsando teclas (mismo patrón que `save_system::tests` y
// `battle_end_system::tests`). La batería está documentada en
// `doc/tests/bateria-tests-shop-system.md` (regla 1:1 con sus figuras).
//
#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle_end_system::{
        EstadoPartida, PreparandoSiguienteMapa, limpiar_y_preparar_siguiente_mapa,
        procesar_siguiente_batalla,
    };
    use crate::combat_system::Experiencia;
    use crate::environment_system::EntornoBatalla;
    use crate::game_systems::{ColaIniciativa, EconomiaUnidad, TableroTactico};
    use crate::save_system::{
        desplegar_reserva_en_tablero, sistema_guardar_campana,
        andamiaje_disco::disco_aislado,
    };
    use bevy::MinimalPlugins;
    use bevy::state::app::StatesPlugin;

    // ---- Andamiaje ----

    /// App mínima de la tienda: recursos de campaña/tesorería + el mensaje de
    /// guardado + teclado simulado. La máquina de estados viaja con
    /// `StatesPlugin` porque la puerta real del sistema es `run_if(Victoria)`
    /// (los tests de compra pura registran el sistema sin puerta; la puerta se
    /// prueba en `la_tienda_solo_escucha_bajo_run_if_victoria`).
    fn app_tienda() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<EstadoPartida>()
            .init_resource::<TesoreriaJugador>()
            .init_resource::<DatosCampana>()
            .init_resource::<GuardadosDetectados>()
            .add_message::<EventoGuardarCampana>()
            .insert_resource(ButtonInput::<KeyCode>::default());
        app
    }

    /// Espía de guardados: cuenta los `EventoGuardarCampana` de la corrida
    /// (mismo patrón que `GuardadosDetectados` en la batería de `save_system`).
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

    /// Inserta la pulsación de teclado en un mundo sin ventana (mismo patrón que
    /// `save_system::tests::pulsar`): sustituye el `ButtonInput` entero, así
    /// cada fase del test empieza con un teclado limpio.
    fn pulsar(app: &mut App, tecla: KeyCode) {
        app.world_mut()
            .insert_resource(ButtonInput::<KeyCode>::default());
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(tecla);
    }

    /// Ficha del **jugador** con los cuatro componentes que leen la curación de
    /// la tienda (`Estadisticas` + `PerfilCombate`) y la reserva descansada
    /// (`Experiencia` + `EconomiaUnidad`).
    fn spawn_alido(app: &mut App, vida_actual: i32, vida_maxima: i32) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual,
                    vida_maxima,
                    velocidad: 10,
                },
                PerfilCombate {
                    dano_base: 10,
                    defensa_base: 5,
                    rango_ataque: 1,
                    rasgos: vec![RasgoCombate::InfanteriaLigera],
                    bando_jugador: true,
                },
                Experiencia::default(),
                EconomiaUnidad {
                    costo_mantenimiento: 10,
                    es_heroe: false,
                },
            ))
            .id()
    }

    /// Ficha **enemiga** herida: la curación de la tienda no la debe tocar.
    fn spawn_enemigo(app: &mut App, vida_actual: i32, vida_maxima: i32) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual,
                    vida_maxima,
                    velocidad: 10,
                },
                PerfilCombate {
                    dano_base: 10,
                    defensa_base: 5,
                    rango_ataque: 1,
                    rasgos: Vec::new(),
                    bando_jugador: false,
                },
            ))
            .id()
    }

    /// Vida actual de la primera unidad de un bando (para afirmar curaciones sin
    /// depender del orden de spawn).
    fn vida_de_bando(app: &mut App, bando_jugador: bool) -> i32 {
        app.world_mut()
            .query::<(&Estadisticas, &PerfilCombate)>()
            .iter(app.world())
            .find(|(_, perfil)| perfil.bando_jugador == bando_jugador)
            .map(|(stats, _)| stats.vida_actual)
            .expect("hay una unidad de ese bando")
    }

    /// Recluta de reserva tal y como lo compra la tienda (discriminador
    /// `recluta: true`), para los tests de fusión del guardado y del reset.
    fn recluta(nombre: &str) -> VeteranoGuardado {
        VeteranoGuardado {
            nombre: nombre.to_string(),
            es_heroe: false,
            vida_actual: 90,
            vida_maxima: 90,
            velocidad: 12,
            dano_base: 22,
            defensa_base: 8,
            rango_ataque: 1,
            rasgos: vec![RasgoCombate::InfanteriaLigera],
            xp_actual: 0,
            nivel: 0,
            fatiga: 0,
            recluta: true,
        }
    }

    /// Combatiente completo (los 4 componentes que lee `limpiar_y_preparar_siguiente_mapa`
    /// al montar la reserva descansada), con héroe opcional para el naming.
    fn spawn_combatiente(app: &mut App, bando_jugador: bool, es_heroe: bool, vida_actual: i32) -> Entity {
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

    // ---- Compras con stats del doc 029 ----

    /// [1] Recluta el **Soldado de Línea** (60 Oro) con los números del doc 029:
    /// 90/90 PV, 22 daño / 8 defensa, rango 1, velocidad 12, `[InfanteriaLigera]`,
    /// `recluta: true`; descuenta el oro y emite un único guardado.
    #[test]
    fn digit1_recluta_un_soldado_de_linea_con_sus_stats() {
        let mut app = app_tienda();
        app.add_systems(
            Update,
            (
                procesar_tienda_victoria,
                contador_guardados.after(procesar_tienda_victoria),
            ),
        );
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 150;

        pulsar(&mut app, KeyCode::Digit1);
        app.update();

        let reserva = &app.world().resource::<DatosCampana>().reserva_veteranos;
        assert_eq!(reserva.len(), 1, "el soldado entra en la reserva");
        let soldado = &reserva[0];
        assert_eq!(soldado.nombre, "Soldado Recluta");
        assert_eq!((soldado.vida_actual, soldado.vida_maxima), (90, 90));
        assert_eq!(soldado.dano_base, 22);
        assert_eq!(soldado.defensa_base, 8);
        assert_eq!(soldado.rango_ataque, 1);
        assert_eq!(soldado.velocidad, 12);
        assert_eq!(soldado.rasgos, vec![RasgoCombate::InfanteriaLigera]);
        assert!(soldado.recluta, "el recluta lleva el discriminador de la tienda");
        assert!(!soldado.es_heroe);
        assert_eq!((soldado.xp_actual, soldado.nivel, soldado.fatiga), (0, 0, 0));
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            90,
            "150 − 60 de coste"
        );
        assert_eq!(
            app.world().resource::<GuardadosDetectados>().cantidad,
            1,
            "la compra emite un EventoGuardarCampana"
        );
    }

    /// [2] Recluta el **Arquero Explorador** (80 Oro) con los números del doc
    /// 029: 70/70 PV, 20 daño / 4 defensa, **rango 2**, velocidad 15,
    /// `[Distancia]`, `recluta: true`.
    #[test]
    fn digit2_recluta_un_arquero_explorador_con_sus_stats() {
        let mut app = app_tienda();
        app.add_systems(Update, procesar_tienda_victoria);
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 100;

        pulsar(&mut app, KeyCode::Digit2);
        app.update();

        let reserva = &app.world().resource::<DatosCampana>().reserva_veteranos;
        assert_eq!(reserva.len(), 1);
        let arquero = &reserva[0];
        assert_eq!(arquero.nombre, "Arquero Recluta");
        assert_eq!((arquero.vida_actual, arquero.vida_maxima), (70, 70));
        assert_eq!(arquero.dano_base, 20);
        assert_eq!(arquero.defensa_base,  4);
        assert_eq!(arquero.rango_ataque, 2, "el arquero ataca a distancia");
        assert_eq!(arquero.velocidad, 15);
        assert_eq!(arquero.rasgos, vec![RasgoCombate::Distancia]);
        assert!(arquero.recluta);
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            20,
            "100 − 80 de coste"
        );
    }

    /// Sin oro suficiente no se recluta nadie ni se gasta nada: con 50 Oro no
    /// alcanza ni para el soldado (60) ni para el arquero (80).
    #[test]
    fn oro_insuficiente_no_recluta_ni_gasta_oro() {
        let mut app = app_tienda();
        app.add_systems(
            Update,
            (
                procesar_tienda_victoria,
                contador_guardados.after(procesar_tienda_victoria),
            ),
        );
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 50;

        pulsar(&mut app, KeyCode::Digit2); // arquero: necesita 80
        app.update();
        pulsar(&mut app, KeyCode::Digit1); // soldado: necesita 60
        app.update();

        assert!(
            app.world().resource::<DatosCampana>().reserva_veteranos.is_empty(),
            "con 50 Oro no se recluta nadie"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            50,
            "el oro intacto"
        );
        assert_eq!(
            app.world().resource::<GuardadosDetectados>().cantidad,
            0,
            "una compra fallida no emite guardado"
        );
    }

    /// El ejército lleno (**5 aliados** = `MAX_UNIDADES_EJERCITO`) bloquea el
    /// reclutamiento: ni se contrata ni se gasta oro.
    #[test]
    fn ejercito_lleno_bloquea_el_reclutamiento() {
        let mut app = app_tienda();
        app.add_systems(Update, procesar_tienda_victoria);
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 200;
        for _ in 0..5 {
            spawn_alido(&mut app, 50, 100);
        }

        pulsar(&mut app, KeyCode::Digit1);
        app.update();

        assert!(
            app.world().resource::<DatosCampana>().reserva_veteranos.is_empty(),
            "con 5 aliados no cabe más recluta"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            200,
            "el oro no se gasta"
        );
    }

    /// El ejército lleno **no** bloquea la curación (GDD 05): con 5 aliados
    /// heridos las raciones siguen comprándose y curando.
    #[test]
    fn el_ejercito_lleno_no_bloquea_la_curacion() {
        let mut app = app_tienda();
        app.add_systems(
            Update,
            (
                procesar_tienda_victoria,
                contador_guardados.after(procesar_tienda_victoria),
            ),
        );
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 100;
        for _ in 0..5 {
            spawn_alido(&mut app, 10, 100); // 5 aliados heridos
        }

        pulsar(&mut app, KeyCode::Digit3);
        app.update();

        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            60,
            "las raciones cuestan 40 aunque el ejército esté lleno"
        );
        let curados = app
            .world_mut()
            .query::<&Estadisticas>()
            .iter(app.world())
            .filter(|stats| stats.vida_actual == 50)
            .count();
        assert_eq!(curados, 5, "los 5 aliados curan 10 + 40 = 50");
        assert_eq!(
            app.world().resource::<GuardadosDetectados>().cantidad,
            1,
            "la curación emite un guardado"
        );
    }

    /// Sin oro (20 < 40) las raciones no curan a nadie ni gastan nada.
    #[test]
    fn raciones_sin_oro_no_curan_ni_gastan() {
        let mut app = app_tienda();
        app.add_systems(Update, procesar_tienda_victoria);
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 20;
        spawn_alido(&mut app, 10, 100); // herido

        pulsar(&mut app, KeyCode::Digit3);
        app.update();

        assert_eq!(vida_de_bando(&mut app, true), 10, "sin oro nadie cura");
        assert_eq!(app.world().resource::<TesoreriaJugador>().dinero, 20);
        assert!(
            app.world().resource::<DatosCampana>().reserva_veteranos.is_empty(),
            "sin oro no se compra nada"
        );
    }

    /// [3] Raciones médicas: curan +40 PV (con **tope** en la vida máxima) al
    /// aliado del tablero y al recluta de la reserva; al enemigo no le curan.
    #[test]
    fn raciones_curan_tablero_y_reserva_con_tope_en_la_vida_maxima() {
        let mut app = app_tienda();
        app.add_systems(
            Update,
            (
                procesar_tienda_victoria,
                contador_guardados.after(procesar_tienda_victoria),
            ),
        );
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 100;
        spawn_alido(&mut app, 20, 100); // aliado: 20 → 60
        spawn_enemigo(&mut app, 20, 100); // enemigo: NO cura
        let mut r = recluta("Soldado Recluta");
        r.vida_actual = 80; // 80 + 40 topa en 90
        app.world_mut()
            .resource_mut::<DatosCampana>()
            .reserva_veteranos
            .push(r);

        pulsar(&mut app, KeyCode::Digit3);
        app.update();

        assert_eq!(vida_de_bando(&mut app, true), 60, "el aliado cura 20 + 40");
        assert_eq!(vida_de_bando(&mut app, false), 20, "el enemigo no cura");
        let reserva = &app.world().resource::<DatosCampana>().reserva_veteranos;
        assert_eq!(
            reserva[0].vida_actual, 90,
            "80 + 40 topa en la vida máxima del recluta (90)"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            60,
            "100 − 40"
        );
        assert_eq!(
            app.world().resource::<GuardadosDetectados>().cantidad,
            1
        );
    }

    /// Otra tecla (la A, el 4) no compra nada: la tienda solo escucha [1], [2], [3].
    #[test]
    fn otra_tecla_no_compra_nada() {
        let mut app = app_tienda();
        app.add_systems(Update, procesar_tienda_victoria);
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 200;

        pulsar(&mut app, KeyCode::KeyA);
        app.update();
        pulsar(&mut app, KeyCode::Digit4);
        app.update();

        assert!(
            app.world().resource::<DatosCampana>().reserva_veteranos.is_empty(),
            "la A y el 4 no reclutan"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            200,
            "el oro intacto"
        );
    }

    // ---- Puerta de estado ----

    /// La tienda solo escucha bajo `run_if(in_state(Victoria))` (cableado de
    /// `main.rs`): en `EnCombate` la pulsación no compra; en `Victoria` sí.
    #[test]
    fn la_tienda_solo_escucha_bajo_run_if_victoria() {
        let mut app = app_tienda();
        app.add_systems(
            Update,
            procesar_tienda_victoria.run_if(in_state(EstadoPartida::Victoria)),
        );
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 200;

        // EnCombate: la puerta mantiene la tienda congelada.
        pulsar(&mut app, KeyCode::Digit1);
        app.update();
        assert!(
            app.world().resource::<DatosCampana>().reserva_veteranos.is_empty(),
            "en EnCombate la tienda no compra"
        );

        // Teclado limpio antes de la transición: el fotograma del cambio de
        // estado no puede disparar una compra fantasma.
        app.world_mut()
            .insert_resource(ButtonInput::<KeyCode>::default());
        app.world_mut()
            .resource_mut::<NextState<EstadoPartida>>()
            .set(EstadoPartida::Victoria);
        app.update(); // la transición se aplica (StateTransition tras PreUpdate)

        // Victoria: la puerta se abre y la compra pasa.
        pulsar(&mut app, KeyCode::Digit1);
        app.update();
        assert_eq!(
            app.world().resource::<DatosCampana>().reserva_veteranos.len(),
            1,
            "en Victoria la tienda recluta"
        );
    }

    // ---- Fusión del recluta con el resto de la campaña ----

    /// App del reset para el test de fusión: los recursos que
    /// `limpiar_y_preparar_siguiente_mapa` lee/escribe + el sistema en `Update`.
    fn app_reset_tienda() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<TableroTactico>()
            .init_resource::<ColaIniciativa>()
            .init_resource::<EntornoBatalla>()
            .insert_resource(DatosCampana::default())
            .init_resource::<PreparandoSiguienteMapa>()
            .add_systems(Update, limpiar_y_preparar_siguiente_mapa);
        app
    }

    /// El reset de la campaña (doc 028) **conserva** los reclutas de la tienda:
    /// los supervivientes descansados van delante y los reclutas detrás
    /// (doc 029 §2.2), en vez de que el snapshot del tablero los sobrescriba.
    #[test]
    fn el_reset_fusiona_supervivientes_delante_y_reclutas_detras() {
        let mut app = app_reset_tienda();
        spawn_combatiente(&mut app, true, true, 40); // héroe herido en el tablero
        app.world_mut()
            .resource_mut::<DatosCampana>()
            .reserva_veteranos
            .push(recluta("Arquero Recluta"));

        app.update();

        let reserva = &app.world().resource::<DatosCampana>().reserva_veteranos;
        assert_eq!(reserva.len(), 2, "superviviente descansado + recluta");
        // Delante: el superviviente descansado (+30 PV, fatiga 0).
        assert_eq!(reserva[0].nombre, "Comandante (Héroe)");
        assert_eq!(reserva[0].vida_actual, 70, "40 + 30 del descanso");
        assert_eq!(reserva[0].fatiga, 0);
        assert!(!reserva[0].recluta, "el superviviente no es recluta");
        // Detrás: el recluta de la tienda, intacto (el descanso no se lo aplica).
        assert_eq!(reserva[1].nombre, "Arquero Recluta");
        assert!(reserva[1].recluta);
        assert_eq!(reserva[1].vida_actual, 90, "el recluta conserva su vida");
    }

    /// Gatillo de guardado (mismo patrón que `save_system::tests`): escribe el
    /// `EventoGuardarCampana` delante de `sistema_guardar_campana` y se borra.
    #[derive(Resource)]
    struct OrdenGuardar;

    fn gatillo_guardar(
        mut commands: Commands,
        orden: Option<Res<OrdenGuardar>>,
        mut escritor: MessageWriter<EventoGuardarCampana>,
    ) {
        if orden.is_some() {
            escritor.write(EventoGuardarCampana);
            commands.remove_resource::<OrdenGuardar>();
        }
    }

    /// Regresión del bug del WIP: el guardado automático **fusiona** supervivientes
    /// ++ reclutas, así el recluta comprado no desaparece del snapshot ni del
    /// `.ron` en el mismo fotograma (la tienda emite `EventoGuardarCampana` al comprar).
    #[test]
    fn el_recluta_sobrevive_al_guardado_junto_a_los_supervivientes() {
        let _disco = disco_aislado();
        let mut app = app_tienda();
        app.add_systems(Update, (gatillo_guardar, sistema_guardar_campana).chain());
        app.insert_resource(OrdenGuardar);
        spawn_alido(&mut app, 40, 100); // superviviente del tablero
        app.world_mut()
            .resource_mut::<DatosCampana>()
            .reserva_veteranos
            .push(recluta("Arquero Recluta"));

        app.update();

        let reserva = &app.world().resource::<DatosCampana>().reserva_veteranos;
        assert_eq!(reserva.len(), 2, "el recluta no desaparece del snapshot");
        assert!(!reserva[0].recluta, "el superviviente entra sin discriminador");
        assert_eq!(reserva[0].fatiga, 1, "el snapshot cansa a los supervivientes");
        assert!(reserva[1].recluta, "el recluta conserva su discriminador");
        assert_eq!(reserva[1].nombre, "Arquero Recluta");
        // El `.ron` en disco también conserva al recluta.
        let contenido =
            std::fs::read_to_string(crate::save_system::RUTA_GUARDADO).expect("archivo escrito");
        assert!(
            contenido.contains("Arquero Recluta"),
            "el recluta se escribe en el .ron"
        );
    }

    /// App de la cadena completa de la tienda (doc 029): tienda + ENTER bajo
    /// `run_if(Victoria)` y la cadena `OnExit(Victoria)` de reset + despliegue
    /// (sin `dibujar_tablero_inicial` ni iniciativa: el despliegue tolera un
    /// tablero vacío). Espeja el cableado de `main.rs`.
    fn app_tienda_completa() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<EstadoPartida>()
            .init_resource::<TesoreriaJugador>()
            .init_resource::<DatosCampana>()
            .init_resource::<TableroTactico>()
            .init_resource::<ColaIniciativa>()
            .init_resource::<EntornoBatalla>()
            .init_resource::<PreparandoSiguienteMapa>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .add_message::<EventoGuardarCampana>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .add_systems(
                Update,
                (
                    procesar_tienda_victoria.run_if(in_state(EstadoPartida::Victoria)),
                    procesar_siguiente_batalla.run_if(in_state(EstadoPartida::Victoria)),
                ),
            )
            .add_systems(
                OnExit(EstadoPartida::Victoria),
                (limpiar_y_preparar_siguiente_mapa, desplegar_reserva_en_tablero).chain(),
            );
        app
    }

    /// End-to-end del doc 029: victoria → comprar un soldado → ENTER → el recluta
    /// se despliega en el mapa nuevo junto al héroe descansado, y la reserva se
    /// consume (invariante del plan 093).
    #[test]
    fn end_to_end_victoria_compra_enter_y_el_recluta_se_despliega() {
        let mut app = app_tienda_completa();
        spawn_combatiente(&mut app, true, true, 40); // héroe herido en el tablero

        // Entrada directa a Victoria (sin verificar_fin_batalla: el oro lo fija la prueba).
        app.world_mut()
            .resource_mut::<NextState<EstadoPartida>>()
            .set(EstadoPartida::Victoria);
        app.update(); // la transición se aplica
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 100;

        // Compra: soldado (60) → oro 40, recluta en reserva.
        pulsar(&mut app, KeyCode::Digit1);
        app.update();
        assert_eq!(
            app.world().resource::<DatosCampana>().reserva_veteranos.len(),
            1,
            "el soldado queda en reserva"
        );
        assert_eq!(app.world().resource::<TesoreriaJugador>().dinero, 40);

        // ENTER → siguiente batalla: la cadena OnExit(Victoria) funde y despliega.
        pulsar(&mut app, KeyCode::Enter);
        app.update(); // procesar_siguiente_batalla escribe NextState(EnCombate)
        app.update(); // la transición aplica la cadena (reset + despliegue)

        // Héroe descansado (70) + recluta (90) desplegados; la reserva se consume.
        let desplegados = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(desplegados, 2, "héroe + recluta desplegados");
        let mut vidas: Vec<i32> = app
            .world_mut()
            .query::<(&Estadisticas, &PerfilCombate)>()
            .iter(app.world())
            .filter(|(_, perfil)| perfil.bando_jugador)
            .map(|(stats, _)| stats.vida_actual)
            .collect();
        vidas.sort();
        assert_eq!(vidas, vec![70, 90], "héroe descansado (70) + recluta (90)");
        assert!(
            app.world().resource::<DatosCampana>().reserva_veteranos.is_empty(),
            "la reserva se consume al desplegar"
        );
    }
}