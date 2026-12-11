use crate::combat_system::{Experiencia, PerfilCombate, RasgoCombate};
use crate::game_systems::{EconomiaUnidad, Estadisticas, TesoreriaJugador, Unidad};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;

const RUTA_GUARDADO: &str = "campana_guardad.ron";

//
// 1. Estructuras serializables (Disco Duro)
//
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct VeteranoGuardado {
    pub nombre: String,
    pub es_heroe: bool,
    pub vida_actual: i32,
    pub vida_maxima: i32,
    pub velocidad: i32,
    pub dano_base: i32,
    pub defensa_base: i32,
    pub rango_ataque: u32,
    pub rasgos: Vec<RasgoCombate>,
    pub xp_actual: u32,
    pub nivel: u32,
    pub fatiga: u32, // 0 = Fresco , >0 = Penalización si despliega sin descansar
}

#[derive(Resource, Serialize, Deserialize, Debug, Clone, Default)]
pub struct DatosCampana {
    pub nivel_mapa_actual: u32,
    pub oro_tesoreria: i32,
    pub reserva_veteranos: Vec<VeteranoGuardado>,
}

//
// 2. Eventos de guardado y carga
//

#[derive(Message, Debug)]
pub struct EventoGuardarCampana;

#[derive(Message, Debug)]
pub struct EventoCargarCampana;

//
// 3. Sistemas de persistencia
//

/// Detecta teclas rapidas F5 (Guardar) y F9 (Cargar)

pub fn detectar_input_guardado(
    teclado: Res<ButtonInput<KeyCode>>,
    mut ev_guardar: MessageWriter<EventoGuardarCampana>,
    mut ev_cargar: MessageWriter<EventoCargarCampana>,
) {
    if teclado.just_pressed(KeyCode::F5) {
        ev_guardar.write(EventoGuardarCampana);
    }
    if teclado.just_pressed(KeyCode::F9) {
        ev_cargar.write(EventoCargarCampana);
    }
}

/// Extrae las unidades supervivientes del jugador y las guarda en campana_guardada.ron
pub fn sistema_guardar_campana(
    mut eventos: MessageReader<EventoGuardarCampana>,
    mut campana: ResMut<DatosCampana>,
    tesoreria: Res<TesoreriaJugador>,
    query_unidades: Query<
        (
            &Estadisticas, // Se pone & por que pertenece al mundo
            &PerfilCombate,
            &Experiencia,
            &EconomiaUnidad,
        ),
        With<Unidad>,
    >,
) {
    for _ in eventos.read() {
        campana.oro_tesoreria = tesoreria.dinero;
        campana.reserva_veteranos.clear();

        let mut contador = 1;
        for (stats, perfil, xp, econ) in query_unidades.iter() {
            // Solo guardamos las tropas pertenecientes al bando del jugador
            if !perfil.bando_jugador {
                continue;
            }

            let nombre_tropa = if econ.es_heroe {
                "Comandante (Héroe)".to_string()
            } else {
                format!("Veterano #{}", contador)
            };
            contador += 1;

            campana.reserva_veteranos.push(VeteranoGuardado {
                nombre: nombre_tropa,
                es_heroe: econ.es_heroe,
                vida_actual: stats.vida_actual,
                vida_maxima: stats.vida_maxima,
                velocidad: stats.velocidad,
                dano_base: perfil.dano_base,
                defensa_base: perfil.defensa_base,
                rango_ataque: perfil.rango_ataque,
                rasgos: perfil.rasgos.clone(),
                xp_actual: xp.xp_actual,
                nivel: xp.nivel,
                fatiga: 1, // Al terminar una batalla, ganan 1 punto de fatiga
            });
        }

        // Convertimos la estructura a texto formato RON con identación legible
        let config_ron = ron::ser::PrettyConfig::default();
        match ron::ser::to_string_pretty(&*campana, config_ron) {
            Ok(contenido_texto) => {
                if let Err(e) = fs::write(RUTA_GUARDADO, contenido_texto) {
                    tracing::error!("❌ Error al escribir archivo en disco: {}", e);
                } else {
                    tracing::info!(
                        "💾 ¡Campaña guardada con éxito en '{}'! ({} veteranos en reserva, {} oro)",
                        RUTA_GUARDADO,
                        campana.reserva_veteranos.len(),
                        campana.oro_tesoreria
                    );
                }
            }
            Err(e) => tracing::error!("❌ Error al serializar datos RON: {}", e),
        }
    }
}

/// Lee el archivo del disco duro y actualiza el recurso DatosCampana en memoria

pub fn sistema_cargar_campana(
    mut eventos: MessageReader<EventoCargarCampana>,
    mut campana: ResMut<DatosCampana>,
    mut tesoreria: ResMut<TesoreriaJugador>,
) {
    for _ in eventos.read() {
        match fs::read_to_string(RUTA_GUARDADO) {
            Ok(contenido_texto) => match ron::from_str::<DatosCampana>(&contenido_texto) {
                Ok(datos_leidos) => {
                    *campana = datos_leidos;
                    tesoreria.dinero = campana.oro_tesoreria;
                    tracing::info!(
                        "📂 ¡Campaña cargada! Mapa: {}, Oro: {}, Veteranos listos: {}",
                        campana.nivel_mapa_actual,
                        campana.oro_tesoreria,
                        campana.reserva_veteranos.len()
                    );
                    for v in &campana.reserva_veteranos {
                        tracing::info!(
                            "   -> {} | Nivel {} ({} XP) | PV: {}/{} | Fatiga: {}",
                            v.nombre,
                            v.nivel,
                            v.xp_actual,
                            v.vida_actual,
                            v.vida_maxima,
                            v.fatiga
                        );
                    }
                }
                Err(e) => tracing::error!("❌ El archivo de guardado está corrupto: {}", e),
            },
            Err(e) => tracing::error!(
                "⚠️ No se encontró ninguna partida guardada en '{}'.",
                RUTA_GUARDADO
            ),
        }
    }
}

//
// 4. Tests de persistencia
//
// patrón del repo: `App` + `MinimalPlugins` (nunca `DefaultPlugins` — abriría
// ventana y audio). El teclado sin ventana se simula insertando el recurso
// `ButtonInput::<KeyCode>` y pulsando teclas (mismo patrón que
// `espacio_emite_evento_fin_de_turno` en la batería de `game_systems`).
//
// Particularidad de este módulo: los sistemas tocan DISCO en la ruta fija
// `RUTA_GUARDADO`. Los tests que escriben o leen el archivo se serializan con
// un mutex global (los tests de Rust corren en paralelo y compartirían el
// fichero) y borran el `.ron` al empezar y al terminar (el `Drop` del
// guardián lo limpia incluso si un assert falla a mitad).

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::MinimalPlugins;
    use std::sync::{Mutex, MutexGuard, OnceLock};

    // ---- Andamiaje ----

    /// Mutex global de los tests que tocan disco: serializa el acceso al fichero
    /// fijo `RUTA_GUARDADO` (cargo test ejecuta los tests en paralelo).
    fn mutex_disco() -> &'static Mutex<()> {
        static MUTEX: OnceLock<Mutex<()>> = OnceLock::new();
        MUTEX.get_or_init(|| Mutex::new(()))
    }

    /// Limpia el archivo de guardado si existe (ignora «no encontrado»).
    fn limpiar_archivo_guardado() {
        let _ = fs::remove_file(RUTA_GUARDADO);
    }

    /// Guardián de un test con disco: adquiere el mutex global (bloquea hasta
    /// que el test anterior termine), borra el `.ron` previo y lo limpia al
    /// soltar (Drop), también si el test falla.
    struct GuardiánDisco {
        _lock: MutexGuard<'static, ()>,
    }

    impl Drop for GuardiánDisco {
        fn drop(&mut self) {
            limpiar_archivo_guardado();
        }
    }

    /// Test que va a escribir o leer `RUTA_GUARDADO`: primero el mutex, luego
    /// el fichero limpio.
    fn disco_aislado() -> GuardiánDisco {
        let lock = mutex_disco()
            .lock()
            .unwrap_or_else(|enven| enven.into_inner());
        limpiar_archivo_guardado();
        GuardiánDisco { _lock: lock }
    }

    /// App mínima de persistencia: recursos de campaña y tesorería + los dos
    /// mensajes del correo. Sin ventana, audio ni render.
    fn app_persistencia() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<DatosCampana>()
            .init_resource::<TesoreriaJugador>()
            .add_message::<EventoGuardarCampana>()
            .add_message::<EventoCargarCampana>();
        app
    }

    /// Unidad de prueba con los cuatro componentes que lee
    /// `sistema_guardar_campana` (`Estadisticas`, `PerfilCombate`,
    /// `Experiencia`, `EconomiaUnidad`) más el marcador `Unidad`.
    fn spawn_tropa(app: &mut App, es_heroe: bool, bando_jugador: bool) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual: 40,
                    vida_maxima: 50,
                    velocidad: 10,
                },
                EconomiaUnidad {
                    costo_mantenimiento: 10,
                    es_heroe,
                },
                PerfilCombate {
                    dano_base: 12,
                    defensa_base: 5,
                    rango_ataque: 1,
                    rasgos: vec![RasgoCombate::InfanteriaLigera],
                    bando_jugador,
                },
                Experiencia {
                    xp_actual: 30,
                    nivel: 1,
                },
            ))
            .id()
    }

    /// Espía de guardados: cuenta los `EventoGuardarCampana` de la corrida
    /// (mismo patrón que los contadores de las baterías de `game_systems` y
    /// `main`).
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

    /// Espía de cargas: cuenta los `EventoCargarCampana` de la corrida.
    #[derive(Resource, Default)]
    struct CargasDetectadas {
        cantidad: usize,
    }

    fn contador_cargas(
        mut eventos: MessageReader<EventoCargarCampana>,
        mut contador: ResMut<CargasDetectadas>,
    ) {
        contador.cantidad += eventos.read().count();
    }

    /// Gatillo de guardado: recurso-orden + sistema que escribe
    /// `EventoGuardarCampana` delante de `sistema_guardar_campana` y se
    /// elimina a sí mismo (mismo patrón que `GolpePendiente`/`gatillo_golpe`
    /// en la batería de `main`): el evento no se repite en fotogramas
    /// siguientes.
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

    /// Gatillo de carga: igual que `gatillo_guardar` pero con
    /// `EventoCargarCampana`.
    #[derive(Resource)]
    struct OrdenCargar;

    fn gatillo_cargar(
        mut commands: Commands,
        orden: Option<Res<OrdenCargar>>,
        mut escritor: MessageWriter<EventoCargarCampana>,
    ) {
        if orden.is_some() {
            escritor.write(EventoCargarCampana);
            commands.remove_resource::<OrdenCargar>();
        }
    }

    /// Inserta la pulsación de teclado en un mundo sin ventana.
    fn pulsar(app: &mut App, tecla: KeyCode) {
        app.world_mut()
            .insert_resource(ButtonInput::<KeyCode>::default());
        app.world_mut().resource_mut::<ButtonInput<KeyCode>>().press(tecla);
    }

    // ---- Bloque 1: input F5/F9 (detectar_input_guardado) ----

    /// F5 pulsado nace como un único `EventoGuardarCampana` (y ninguna carga):
    /// el jugador pide guardar la campaña y el mensaje viaja por el correo.
    #[test]
    fn f5_emite_evento_guardar_campana() {
        let mut app = app_persistencia();
        app.init_resource::<GuardadosDetectados>()
            .init_resource::<CargasDetectadas>()
            .add_systems(
                Update,
                (detectar_input_guardado, contador_guardados, contador_cargas).chain(),
            );
        pulsar(&mut app, KeyCode::F5);

        app.update();

        assert_eq!(
            app.world().resource::<GuardadosDetectados>().cantidad,
            1,
            "F5 genera exactamente un EventoGuardarCampana"
        );
        assert_eq!(
            app.world().resource::<CargasDetectadas>().cantidad,
            0,
            "F5 no dispara la carga"
        );
    }

    /// F9 pulsado nace como un único `EventoCargarCampana` (y ningún guardado):
    /// es el camino inverso del F5.
    #[test]
    fn f9_emite_evento_cargar_campana() {
        let mut app = app_persistencia();
        app.init_resource::<GuardadosDetectados>()
            .init_resource::<CargasDetectadas>()
            .add_systems(
                Update,
                (detectar_input_guardado, contador_guardados, contador_cargas).chain(),
            );
        pulsar(&mut app, KeyCode::F9);

        app.update();

        assert_eq!(
            app.world().resource::<CargasDetectadas>().cantidad,
            1,
            "F9 genera exactamente un EventoCargarCampana"
        );
        assert_eq!(
            app.world().resource::<GuardadosDetectados>().cantidad,
            0,
            "F9 no dispara el guardado"
        );
    }

    /// Otra tecla (aquí la A) no emite ningún evento: evita escrituras/lecturas
    /// de disco fantasma por teclas que el jugador usa para otra cosa.
    #[test]
    fn otra_tecla_no_emite_nada() {
        let mut app = app_persistencia();
        app.init_resource::<GuardadosDetectados>()
            .init_resource::<CargasDetectadas>()
            .add_systems(
                Update,
                (detectar_input_guardado, contador_guardados, contador_cargas).chain(),
            );
        pulsar(&mut app, KeyCode::KeyA);

        app.update();

        assert_eq!(
            app.world().resource::<GuardadosDetectados>().cantidad,
            0,
            "la A no guarda la campaña"
        );
        assert_eq!(
            app.world().resource::<CargasDetectadas>().cantidad,
            0,
            "la A no carga la campaña"
        );
    }

    // ---- Bloque 2: guardado (sistema_guardar_campana) ----

    /// Solo entran al archivo las tropas del bando del jugador: el enemigo de
    /// prueba queda fuera de la reserva (doc 015 — «extrae las unidades
    /// supervivientes del jugador»).
    #[test]
    fn solo_guarda_unidades_del_bando_jugador() {
        let _disco = disco_aislado();
        let mut app = app_persistencia();
        spawn_tropa(&mut app, true, true); // héroe del jugador
        spawn_tropa(&mut app, false, true); // soldado del jugador
        spawn_tropa(&mut app, false, false); // enemigo: NO debe guardarse
        app.add_systems(Update, (gatillo_guardar, sistema_guardar_campana).chain());
        app.insert_resource(OrdenGuardar);

        app.update();

        let campana = app.world().resource::<DatosCampana>();
        assert_eq!(
            campana.reserva_veteranos.len(),
            2,
            "solo las dos tropas del bando jugador entran en la reserva"
        );
        assert!(
            campana
                .reserva_veteranos
                .iter()
                .all(|v| v.es_heroe || v.nombre.starts_with("Veterano")),
            "la reserva contiene únicamente tropa del jugador"
        );
    }

    /// Nombres del archivo: el héroe se llama «Comandante (Héroe)» y los
    /// restantes «Veterano #n». Fija la numeración actual del código: el
    /// contador avanza también con el héroe, así que con héroe + 2 soldados
    /// los veteranos son #2 y #3 (no #1 y #2).
    #[test]
    fn nombra_al_heroe_y_numera_los_veteranos() {
        let _disco = disco_aislado();
        let mut app = app_persistencia();
        spawn_tropa(&mut app, true, true); // héroe
        spawn_tropa(&mut app, false, true); // veterano 1
        spawn_tropa(&mut app, false, true); // veterano 2
        app.add_systems(Update, (gatillo_guardar, sistema_guardar_campana).chain());
        app.insert_resource(OrdenGuardar);

        app.update();

        let campana = app.world().resource::<DatosCampana>();
        assert_eq!(campana.reserva_veteranos.len(), 3);

        let hereoes: Vec<&VeteranoGuardado> = campana
            .reserva_veteranos
            .iter()
            .filter(|v| v.es_heroe)
            .collect();
        assert_eq!(hereoes.len(), 1, "un único héroe en la reserva");
        assert_eq!(hereoes[0].nombre, "Comandante (Héroe)");

        let mut nombres_veteranos: Vec<&str> = campana
            .reserva_veteranos
            .iter()
            .filter(|v| !v.es_heroe)
            .map(|v| v.nombre.as_str())
            .collect();
        nombres_veteranos.sort();
        assert_eq!(
            nombres_veteranos,
            vec!["Veterano #2", "Veterano #3"],
            "la numeración actual del código consume un número con el héroe"
        );
    }

    /// El guardado copia el oro de la tesorería al recurso de campaña y marca
    /// fatiga 1 a todos los veteranos (al terminar la batalla, doc 015).
    #[test]
    fn copia_la_tesoreria_y_asigna_fatiga() {
        let _disco = disco_aislado();
        let mut app = app_persistencia();
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 120;
        spawn_tropa(&mut app, true, true);
        spawn_tropa(&mut app, false, true);
        app.add_systems(Update, (gatillo_guardar, sistema_guardar_campana).chain());
        app.insert_resource(OrdenGuardar);

        app.update();

        let campana = app.world().resource::<DatosCampana>();
        assert_eq!(
            campana.oro_tesoreria, 120,
            "el oro de la tesorería se copia al recurso de campaña"
        );
        assert!(
            campana
                .reserva_veteranos
                .iter()
                .all(|v| v.fatiga == 1),
            "todos los veteranos ganan 1 punto de fatiga al guardar"
        );
    }

    /// El archivo existe en disco tras guardar: se escribe un RON legible en
    /// `RUTA_GUARDADO` y vuelve a parsearse como `DatosCampana` (lo que hace
    /// `sistema_cargar_campana` al leerlo).
    #[test]
    fn escribe_el_archivo_ron_en_disco() {
        let _disco = disco_aislado();
        let mut app = app_persistencia();
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 75;
        spawn_tropa(&mut app, true, true);
        app.add_systems(Update, (gatillo_guardar, sistema_guardar_campana).chain());
        app.insert_resource(OrdenGuardar);

        app.update();

        let contenido = fs::read_to_string(RUTA_GUARDADO)
            .expect("el guardado escribe campana_guardad.ron en disco");
        assert!(
            contenido.contains("reserva_veteranos"),
            "el RON contiene la reserva de veteranos"
        );
        let releido: DatosCampana =
            ron::from_str(&contenido).expect("el archivo escrito es un RON válido");
        assert_eq!(releido.oro_tesoreria, 75);
        assert_eq!(releido.reserva_veteranos.len(), 1);
    }

    // ---- Bloque 3: carga (sistema_cargar_campana) ----

    /// Ida y vuelta completa: guardar → tocar el estado en memoria → cargar
    /// restaura `DatosCampana` (oro y reserva) y sincroniza la tesorería.
    #[test]
    fn ida_y_vuelta_guardar_cargar_restaura_estado() {
        let _disco = disco_aislado();
        let mut app = app_persistencia();
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 200;
        spawn_tropa(&mut app, true, true);
        spawn_tropa(&mut app, false, true);
        app.add_systems(
            Update,
            (
                gatillo_guardar,
                sistema_guardar_campana,
                gatillo_cargar,
                sistema_cargar_campana,
            )
                .chain(),
        );
        app.insert_resource(OrdenGuardar);
        app.update(); // fotograma 1: se guarda

        // El estado en memoria se destroza a propósito (el jugador cerró y
        // reabrió el juego con otros datos).
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 0;
        app.world_mut().resource_mut::<DatosCampana>().oro_tesoreria = 0;
        app.world_mut()
            .resource_mut::<DatosCampana>()
            .reserva_veteranos
            .clear();
        app.insert_resource(OrdenCargar);
        app.update(); // fotograma 2: se carga

        let campana = app.world().resource::<DatosCampana>();
        assert_eq!(campana.oro_tesoreria, 200, "el oro vuelve del archivo");
        assert_eq!(campana.reserva_veteranos.len(), 2, "la reserva vuelve");
        let hero = campana
            .reserva_veteranos
            .iter()
            .find(|v| v.es_heroe)
            .expect("el héroe está en la reserva");
        assert_eq!(hero.nombre, "Comandante (Héroe)");
        assert_eq!(hero.xp_actual, 30, "la XP del héroe sobrevive al disco");
        assert_eq!(hero.nivel, 1);
        assert_eq!(hero.fatiga, 1);
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            200,
            "la tesorería se sincroniza con el oro cargado"
        );
    }

    /// Los dos modos de fallo no rompen la partida: sin archivo (primera
    /// partida del jugador) o con contenido corrupto, `sistema_cargar_campana`
    /// registra el error y deja los recursos intactos (sin panic).
    #[test]
    fn archivo_corrupto_o_ausente_no_rompe_nada() {
        let _disco = disco_aislado();

        // Caso 1: no existe el archivo.
        let mut app = app_persistencia();
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 50;
        app.add_systems(Update, (gatillo_cargar, sistema_cargar_campana).chain());
        app.insert_resource(OrdenCargar);
        app.update();

        let campana = app.world().resource::<DatosCampana>();
        assert_eq!(
            campana.reserva_veteranos.len(),
            0,
            "sin archivo la reserva sigue vacía"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            50,
            "sin archivo la tesorería no se toca"
        );

        // Caso 2: archivo corrupto (texto que no es RON). El gatillo anterior
        // se borró al dispararse, así que se inserta uno nuevo para una
        // segunda lectura.
        fs::write(RUTA_GUARDADO, "esto no es ron {[[[").expect("se puede escribir basura");
        app.insert_resource(OrdenCargar);
        app.update();

        let campana = app.world().resource::<DatosCampana>();
        assert_eq!(
            campana.reserva_veteranos.len(),
            0,
            "con archivo corrupto la reserva no se pisa"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            50,
            "con archivo corrupto la tesorería no se toca"
        );
    }

    /// Sin eventos en el correo, los dos sistemas de persistencia no tocan
    /// nada: no crean el archivo ni modifican recursos (contrato de
    /// responsabilidad: solo actúan sobre mensaje).
    #[test]
    fn sin_eventos_no_toca_disco_ni_recursos() {
        let _disco = disco_aislado();
        let mut app = app_persistencia();
        spawn_tropa(&mut app, true, true);
        app.add_systems(Update, (sistema_guardar_campana, sistema_cargar_campana));

        app.update();

        assert!(
            !std::path::Path::new(RUTA_GUARDADO).exists(),
            "sin EventoGuardarCampana no se escribe el archivo"
        );
        assert_eq!(
            app.world().resource::<DatosCampana>().reserva_veteranos.len(),
            0,
            "sin eventos la reserva de campaña sigue vacía"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            0,
            "sin eventos la tesorería no se copia"
        );
    }
}
