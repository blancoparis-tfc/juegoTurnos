use crate::battle_end_system::EstadoPartida;
use crate::combat_system::Elevacion;
use crate::combat_system::{Experiencia, PerfilCombate, RasgoCombate};
use crate::game_systems::{
    EconomiaUnidad, Estadisticas, PosicionHex, PuntosAccion, TableroTactico, TesoreriaJugador,
    Unidad,
};
use crate::hex_grid::{HexCoord, TipoTerreno};
use crate::render_system::RADIO_HEXAGONO;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::fs;

// `pub(crate)`: el andamiaje de disco y las baterías de otros módulos (p. ej. la cadena de
// victoria de `battle_end_system`) necesitan la ruta fija para aislar el fichero en tests.
pub(crate) const RUTA_GUARDADO: &str = "campana_guardad.ron";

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
    /// Marcador de la tienda de campaña (doc 029, plan 093): `true` solo en los
    /// reclutas comprados con oro entre batallas. El guardado automático y el
    /// reset de la campaña **conservan** a los reclutas (fusionan supervivientes
    /// ++ reclutas) en vez de sobrescribirlos con el snapshot del tablero; los
    /// `.ron` anteriores a este plan los leen como `false` (`#[serde(default)]`).
    #[serde(default)]
    pub recluta: bool,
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
///
/// El F9 está **bloqueado en `Victoria`** (doc 029, plan 093): cargar a media
/// tienda de campaña pisaría la reserva y el oro recién reforzados con las
/// compras y sacaría el estado sin la cadena `OnExit(Victoria)` (el tablero no
/// se redeplegaría). El F5 sigue vivo en todos los estados.
pub fn detectar_input_guardado(
    teclado: Res<ButtonInput<KeyCode>>,
    estado: Res<State<EstadoPartida>>,
    mut ev_guardar: MessageWriter<EventoGuardarCampana>,
    mut ev_cargar: MessageWriter<EventoCargarCampana>,
) {
    if teclado.just_pressed(KeyCode::F5) {
        ev_guardar.write(EventoGuardarCampana);
    }
    if teclado.just_pressed(KeyCode::F9) && estado.get() != &EstadoPartida::Victoria {
        ev_cargar.write(EventoCargarCampana);
    }
}

/// Constructor compartido de la reserva de veteranos a partir de las unidades supervivientes del
/// jugador (doc 028, plan 092): una única fuente de verdad para el snapshot del guardado y para la
/// reserva descansada que prepara la cadena de victoria.
///
/// `curacion` es el descanso entre batallas (los +30 PV del reemplazo automático del doc 028, con
/// tope en la vida máxima; 0 en el snapshot del guardado) y `fatiga` el valor con el que cada
/// veterano entra en la reserva (1 en el snapshot —terminar una batalla cansa—, 0 en la cadena de
/// descanso). El naming sigue el patrón de la casa: el héroe como «Comandante (Héroe)», el resto
/// como «Veterano #n».
pub fn reserva_de_supervivientes(
    unidades: Query<(&Estadisticas, &PerfilCombate, &Experiencia, &EconomiaUnidad), With<Unidad>>,
    curacion: i32,
    fatiga: u32,
) -> Vec<VeteranoGuardado> {
    let mut reserva = Vec::new();
    let mut contador = 1;
    for (stats, perfil, xp, econ) in unidades.iter() {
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

        reserva.push(VeteranoGuardado {
            nombre: nombre_tropa,
            es_heroe: econ.es_heroe,
            vida_actual: (stats.vida_actual + curacion).min(stats.vida_maxima),
            vida_maxima: stats.vida_maxima,
            velocidad: stats.velocidad,
            dano_base: perfil.dano_base,
            defensa_base: perfil.defensa_base,
            rango_ataque: perfil.rango_ataque,
            rasgos: perfil.rasgos.clone(),
            xp_actual: xp.xp_actual,
            nivel: xp.nivel,
            fatiga,
            // Los supervivientes del tablero nunca son reclutas de tienda: el
            // discriminador `recluta` (doc 029, plan 093) solo lo levanta el
            // shop_system al comprar.
            recluta: false,
        });
    }
    reserva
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
        // Snapshot del final de batalla: sin curación y con 1 punto de fatiga por veterano.
        // Doc 029 (plan 093): se **fusiona** en vez de sobrescribir — los reclutas
        // comprados en la tienda de campaña siguen en reserva (si no, el
        // `EventoGuardarCampana` que emite el propio shop al comprar los borraría
        // de memoria y del `.ron` en el mismo fotograma).
        let mut reserva = reserva_de_supervivientes(query_unidades, 0, 1);
        reserva.extend(
            campana
                .reserva_veteranos
                .iter()
                .filter(|v| v.recluta)
                .cloned(),
        );
        campana.reserva_veteranos = reserva;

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
    mut estado_siguiente: ResMut<NextState<EstadoPartida>>,
) {
    for _ in eventos.read() {
        match fs::read_to_string(RUTA_GUARDADO) {
            Ok(contenido_texto) => match ron::from_str::<DatosCampana>(&contenido_texto) {
                Ok(datos_leidos) => {
                    *campana = datos_leidos;
                    tesoreria.dinero = campana.oro_tesoreria;
                    // Doc 027 (plan 089): el F9 del cartel de derrota devuelve la partida
                    // al tablero — sin esto, cargar tras una derrota dejaría el estado en
                    // `Derrota` (tablero congelado y cartel puesto en pantalla).
                    estado_siguiente.set(EstadoPartida::EnCombate);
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
            Err(_e) => tracing::error!(
                "⚠️ No se encontró ninguna partida guardada en '{}'.",
                RUTA_GUARDADO
            ),
        }
    }
}

/// Núcleo solo-memoria del despliegue (doc 028, plan 092): despiega la reserva en el tablero sin
/// tocar disco. La cadena `OnExit(Victoria)` lo usa para que el snapshot `.ron` (escrito en el
/// fotograma de la victoria, sin curación) no pise la reserva descansada que
/// `limpiar_y_preparar_siguiente_mapa` acaba de construir en memoria.
pub fn desplegar_reserva_en_tablero(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut campana: ResMut<DatosCampana>,
    mut tesoreria: ResMut<TesoreriaJugador>,
    tablero: Res<TableroTactico>,
) {
    // 2. Si no hay veteranos guardados (primera partida), creamos la escuadra inicial
    if campana.reserva_veteranos.is_empty() {
        tracing::info!("🆕 Iniciando nueva campaña con tropas base.");
        campana.oro_tesoreria = 50;
        tesoreria.dinero = 50;
        campana.reserva_veteranos = vec![
            VeteranoGuardado {
                nombre: "Comandante (Héroe)".to_string(),
                es_heroe: true,
                vida_actual: 100,
                vida_maxima: 100,
                velocidad: 15,
                dano_base: 25,
                defensa_base: 10,
                rango_ataque: 1,
                rasgos: vec![RasgoCombate::InfanteriaLigera],
                xp_actual: 0,
                nivel: 0,
                fatiga: 0,
                recluta: false,
            },
            VeteranoGuardado {
                nombre: "Arquero Recluta".to_string(),
                es_heroe: false,
                vida_actual: 60,
                vida_maxima: 60,
                velocidad: 10,
                dano_base: 15,
                defensa_base: 5,
                rango_ataque: 2,
                rasgos: vec![RasgoCombate::Distancia],
                xp_actual: 0,
                nivel: 0,
                fatiga: 0,
                recluta: false,
            },
        ]
    }

    // 3. Casillas de despliegue disponibles: **cinco** zonas para cubrir el
    // ejército completo que permite la tienda de campaña
    // (`MAX_UNIDADES_EJERCITO = 5`, doc 029, plan 093). Las tres primeras son
    // las históricas del doc 015; las dos del segundo anillo dan sitio al
    // 4.º/5.º veterano que engorde la escuadra entre batallas.
    let zonas_despliegue = vec![
        HexCoord::new(0, 1),  // Centro
        HexCoord::new(0, 2),  // Sur
        HexCoord::new(-1, 2), // Suroeste
        HexCoord::new(1, 1),  // Este (2.º anillo)
        HexCoord::new(-2, 2), // Suroeste (2.º anillo)
    ];

    let ficha_unidad = meshes.add(Circle::new(RADIO_HEXAGONO * 0.45));
    let color_heroe = materials.add(Color::srgb(0.2, 0.6, 0.9)); // Azul brillante
    let color_veterano = materials.add(Color::srgb(0.2, 0.85, 0.4)); // Verde

    // 4. Instanciamos cada veterano de la reserva en su casilla asignada y lo
    // **consumimos** de ella (doc 029, plan 093): en batalla la reserva solo
    // guarda a los no desplegados, así un recluta desplegado no vuelve a la
    // reserva en la siguiente victoria por duplicado (tablero + reserva).
    let desplegados = zonas_despliegue.len().min(campana.reserva_veteranos.len());
    for (indice, veterano) in campana
        .reserva_veteranos
        .iter()
        .take(desplegados)
        .enumerate()
    {
        let coord_despliegue = zonas_despliegue[indice];

        // Aplicamos regla de fatiga: si fatiga > 0, pierde 2 puntos de velocidad por cansancio
        let velocidad_efectiva = if veterano.fatiga > 0 {
            tracing::info!("😓 {} despliega fatigado (-2 Velocidad).", veterano.nombre);
            (veterano.velocidad - 2).max(1)
        } else {
            veterano.velocidad
        };

        let pixel = coord_despliegue.a_pixel(RADIO_HEXAGONO);
        let material = if veterano.es_heroe {
            color_heroe.clone()
        } else {
            color_veterano.clone()
        };
        let costo_mantenimiento = if veterano.es_heroe { 0 } else { 10 };

        // La elevación la manda el terreno del tablero: en el mapa procedural de
        // campaña (semilla 1042) las tres zonas de despliegue son Llanura, así que
        // la escuadra base nace en bajo; si alguna zona cayera sobre Montana, el
        // héroe recuperaría el +15 % de altura en combate (doc 010 §4).
        let elevacion = match tablero.casillas.get(&coord_despliegue) {
            Some(TipoTerreno::Montana) => Elevacion::Colina,
            _ => Elevacion::Llanura,
        };

        commands.spawn((
            Unidad,
            PosicionHex(coord_despliegue),
            Estadisticas {
                vida_actual: veterano.vida_actual,
                vida_maxima: veterano.vida_maxima,
                velocidad: velocidad_efectiva,
            },
            PuntosAccion {
                actuales: 2,
                maximos: 2,
            },
            EconomiaUnidad {
                costo_mantenimiento,
                es_heroe: veterano.es_heroe,
            },
            PerfilCombate {
                dano_base: veterano.dano_base,
                defensa_base: veterano.defensa_base,
                rango_ataque: veterano.rango_ataque,
                rasgos: veterano.rasgos.clone(),
                bando_jugador: true,
            },
            Experiencia {
                xp_actual: veterano.xp_actual,
                nivel: veterano.nivel,
            },
            elevacion,
            Mesh2d(ficha_unidad.clone()),
            MeshMaterial2d(material),
            Transform::from_xyz(pixel.x, pixel.y, 10.0),
        ));
        tracing::info!(
            "🚩 Desplegado: {} en {:?} (PV: {}/{}, XP: {})",
            veterano.nombre,
            coord_despliegue,
            veterano.vida_actual,
            veterano.vida_maxima,
            veterano.xp_actual
        );
    }

    // Consumimos de la reserva solo los desplegados; el sobrante (si la reserva
    // venía más larga que las zonas —un `.ron` a mano, por ejemplo—) espera
    // para la próxima batalla sin perderse.
    campana.reserva_veteranos.drain(..desplegados);
    if !campana.reserva_veteranos.is_empty() {
        tracing::info!(
            "⚠️ {} veteranos esperan en reserva sin zona de despliegue: {}",
            campana.reserva_veteranos.len(),
            campana
                .reserva_veteranos
                .iter()
                .map(|v| v.nombre.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        );
    }
}

//
// patrón del repo: `App` + `MinimalPlugins` (nunca `DefaultPlugins` — abriría
// ventana y audio). El teclado sin ventana se simula insertando el recurso
// `ButtonInput::<KeyCode>` y pulsando teclas (mismo patrón que
// `espacio_emite_evento_fin_de_turno` en la batería de `game_systems`).

//
// 4. Andamiaje de disco compartido entre baterías
//
// `desplegar_desde_reserva` (y los sistemas de guardado/carga) tocan DISCO en la
// ruta fija `RUTA_GUARDADO`. Como `cargo test` ejecuta los tests en paralelo,
// los tests que escriben o leen el archivo se serializan con este mutex global
// y borran el `.ron` al empezar y al terminar (el `Drop` del guardián lo limpia
// incluso si un assert falla a mitad). Vive fuera de `mod tests` porque
// `main::tests` también necesita el guardián: sus tests montan la escena real,
// y la cadena de `Startup` incluye `desplegar_desde_reserva`.

#[cfg(test)]
pub(crate) mod andamiaje_disco {
    use super::RUTA_GUARDADO;
    use std::fs;
    use std::sync::{Mutex, MutexGuard, OnceLock};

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
    pub(crate) struct GuardiánDisco {
        _lock: MutexGuard<'static, ()>,
    }

    impl Drop for GuardiánDisco {
        fn drop(&mut self) {
            limpiar_archivo_guardado();
        }
    }

    /// Test que va a escribir o leer `RUTA_GUARDADO`: primero el mutex, luego
    /// el fichero limpio.
    pub(crate) fn disco_aislado() -> GuardiánDisco {
        let lock = mutex_disco()
            .lock()
            .unwrap_or_else(|enven| enven.into_inner());
        limpiar_archivo_guardado();
        GuardiánDisco { _lock: lock }
    }
}

//
// 5. Tests de persistencia
//
// El patrón del andamiaje (apps mínimas y espías) está descrito en la sección
// anterior; aquí vive la batería documentada en
// `doc/tests/bateria-tests-save-system.md`.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::game_systems::desplegar_desde_reserva;
    use crate::save_system::andamiaje_disco::disco_aislado;
    use bevy::MinimalPlugins;
    use bevy::state::app::StatesPlugin;

    // ---- Andamiaje ----

    /// App mínima de persistencia: recursos de campaña y tesorería + los dos
    /// mensajes del correo. Sin ventana, audio ni render. La máquina de estados
    /// viaja con `StatesPlugin` porque `sistema_cargar_campana` devuelve la
    /// partida a `EnCombate` al restaurar (doc 027, plan 089).
    fn app_persistencia() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_state::<EstadoPartida>()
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
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(tecla);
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

    /// F9 está **bloqueado en `Victoria`** (doc 029, plan 093): cargar a media
    /// tienda de campaña pisaría la reserva y el oro recién reforzados con las
    /// compras. Fuera de `Victoria` el F9 carga con normalidad y el F5 sigue
    /// guardando en todos los estados.
    #[test]
    fn f9_en_victoria_esta_deshabilitado() {
        let mut app = app_persistencia();
        app.init_resource::<GuardadosDetectados>()
            .init_resource::<CargasDetectadas>()
            .add_systems(
                Update,
                (detectar_input_guardado, contador_guardados, contador_cargas).chain(),
            );

        // Fuera de Victoria (EnCombate): el F9 carga con normalidad.
        pulsar(&mut app, KeyCode::F9);
        app.update();
        assert_eq!(
            app.world().resource::<CargasDetectadas>().cantidad,
            1,
            "fuera de Victoria el F9 carga"
        );

        // Transición a Victoria con teclado limpio (sin pulsación fantasma).
        app.world_mut()
            .insert_resource(ButtonInput::<KeyCode>::default());
        app.world_mut()
            .resource_mut::<NextState<EstadoPartida>>()
            .set(EstadoPartida::Victoria);
        app.update(); // la transición se aplica

        // En Victoria: el F9 NO carga…
        pulsar(&mut app, KeyCode::F9);
        app.update();
        assert_eq!(
            app.world().resource::<CargasDetectadas>().cantidad,
            1,
            "en Victoria el F9 está bloqueado (no carga)"
        );
        // …pero el F5 sigue guardando.
        pulsar(&mut app, KeyCode::F5);
        app.update();
        assert_eq!(
            app.world().resource::<GuardadosDetectados>().cantidad,
            1,
            "el F5 sigue guardando en Victoria"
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
            campana.reserva_veteranos.iter().all(|v| v.fatiga == 1),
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
            app.world()
                .resource::<DatosCampana>()
                .reserva_veteranos
                .len(),
            0,
            "sin eventos la reserva de campaña sigue vacía"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            0,
            "sin eventos la tesorería no se copia"
        );
    }

    // ---- Bloque 4: despliegue (`desplegar_desde_reserva`) ----

    /// App mínima de despliegue: añade los recursos de assets que consume
    /// `desplegar_desde_reserva` y un `TableroTactico` relleno igual que
    /// `dibujar_tablero_inicial` (solo `(0,1)` es Montana = colina; el resto es
    /// Llanura), para que la elevación del desplegado sea determinista.
    fn app_despliegue() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<DatosCampana>()
            .init_resource::<TesoreriaJugador>();

        let mut tablero = TableroTactico::default();
        for r in 0..3 {
            for q in (0 - r)..(3 - r) {
                let terreno = if q == 0 && r == 1 {
                    TipoTerreno::Montana
                } else {
                    TipoTerreno::Llanura
                };
                tablero.casillas.insert(HexCoord::new(q, r), terreno);
            }
        }
        app.insert_resource(tablero);
        app
    }

    /// Veterano de prueba con números fijos; solo varían nombre, héroe, velocidad y fatiga.
    fn veterano(nombre: &str, es_heroe: bool, velocidad: i32, fatiga: u32) -> VeteranoGuardado {
        VeteranoGuardado {
            nombre: nombre.to_string(),
            es_heroe,
            vida_actual: 50,
            vida_maxima: 50,
            velocidad,
            dano_base: 12,
            defensa_base: 5,
            rango_ataque: 1,
            rasgos: vec![RasgoCombate::InfanteriaLigera],
            xp_actual: 10,
            nivel: 1,
            fatiga,
            recluta: false,
        }
    }

    /// Escribe una `DatosCampana` como RON en `RUTA_GUARDADO`, simulando un
    /// guardado de la sesión anterior que el despliegue debe cargar.
    fn escribir_ron_despliegue(campana: &DatosCampana) {
        let texto = ron::to_string(campana).expect("DatosCampana serializa a RON");
        fs::write(RUTA_GUARDADO, texto).expect("se puede escribir el RON de despliegue");
    }

    /// La entidad única de la unidad que pisa `coord` (falla si no existe o hay duplicado).
    fn entidad_unidad_en(app: &mut App, coord: HexCoord) -> Entity {
        let mut query = app
            .world_mut()
            .query_filtered::<(Entity, &PosicionHex), With<Unidad>>();
        let mut encontrados = query.iter(app.world()).filter(|(_, pos)| pos.0 == coord);
        let (entidad, _) = encontrados
            .next()
            .expect("debe haber una unidad desplegada en la casilla");
        assert!(
            encontrados.next().is_none(),
            "debe haber una sola unidad en {coord:?}"
        );
        entidad
    }

    /// Hay alguna unidad pisando `coord` (para afirmar zonas vacías del despliegue).
    fn hay_unidad_en(app: &mut App, coord: HexCoord) -> bool {
        let mut query = app
            .world_mut()
            .query_filtered::<&PosicionHex, With<Unidad>>();
        query.iter(app.world()).any(|pos| pos.0 == coord)
    }

    /// Primera partida (no hay `.ron` en disco): el sistema crea la escuadra base
    /// (héroe + arquero), fija oro y tesorería en 50 y despliega a ambos en `(0,1)` y
    /// `(0,2)` con los números de diseño del doc 010 (héroe velocidad 15 / mantenimiento
    /// 0, arquero velocidad 10 / mantenimiento 10, PA 2/2). La elevación la manda el
    /// tablero: `(0,1)` es colina (`Colina`) y `(0,2)` es llanura (`Llanura`).
    #[test]
    fn sin_archivo_despliega_la_escuadra_base() {
        let _disco = disco_aislado();
        let mut app = app_despliegue();
        app.add_systems(Update, desplegar_desde_reserva);

        app.update();

        // Escuadra base: oro y tesorería a 50. La reserva se **consume** al
        // desplegar (doc 029, plan 093): en batalla solo guarda no desplegados.
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            50,
            "la tesorería arranca con las 50 monedas de la escuadra base"
        );
        let campana = app.world().resource::<DatosCampana>();
        assert_eq!(campana.oro_tesoreria, 50);
        assert!(
            campana.reserva_veteranos.is_empty(),
            "la escuadra base se consume al desplegar (reserva vacía en batalla)"
        );

        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(
            total, 4,
            "la escuadra base más la oleada del doc 030 (orco y trasgo, nivel 1)"
        );

        // Héroe en (0,1): velocidad 15, mantenimiento 0, colina.
        let heroe = entidad_unidad_en(&mut app, HexCoord::new(0, 1));
        let stats_h = app
            .world()
            .get::<Estadisticas>(heroe)
            .expect("Estadisticas del héroe");
        assert_eq!(stats_h.velocidad, 15, "el héroe actúa primero");
        let econ_h = app
            .world()
            .get::<EconomiaUnidad>(heroe)
            .expect("EconomiaUnidad del héroe");
        assert!(econ_h.es_heroe, "el héroe está exento de mantenimiento");
        assert_eq!(econ_h.costo_mantenimiento, 0);
        let pa_h = app
            .world()
            .get::<PuntosAccion>(heroe)
            .expect("PuntosAccion del héroe");
        assert_eq!(pa_h.actuales, 2);
        assert_eq!(pa_h.maximos, 2);
        let elev_h = app
            .world()
            .get::<Elevacion>(heroe)
            .expect("Elevacion del héroe");
        assert!(
            matches!(elev_h, Elevacion::Colina),
            "(0,1) es la colina del tablero: el héroe nace en alto"
        );

        // Arquero en (0,2): velocidad 10, mantenimiento 10, llanura.
        let arquero = entidad_unidad_en(&mut app, HexCoord::new(0, 2));
        let stats_a = app
            .world()
            .get::<Estadisticas>(arquero)
            .expect("Estadisticas del arquero");
        assert_eq!(stats_a.velocidad, 10, "el arquero actúa segundo");
        let econ_a = app
            .world()
            .get::<EconomiaUnidad>(arquero)
            .expect("EconomiaUnidad del arquero");
        assert!(!econ_a.es_heroe);
        assert_eq!(econ_a.costo_mantenimiento, 10);
        let elev_a = app
            .world()
            .get::<Elevacion>(arquero)
            .expect("Elevacion del arquero");
        assert!(
            matches!(elev_a, Elevacion::Llanura),
            "(0,2) es llanura: el arquero nace en bajo"
        );

        // El Transform cae sobre el centro en píxel de la casilla, capa Z=10.
        let t = app
            .world()
            .get::<Transform>(heroe)
            .expect("Transform del héroe");
        let esperado = HexCoord::new(0, 1).a_pixel(RADIO_HEXAGONO);
        assert!(
            (t.translation.x - esperado.x).abs() < 1e-3
                && (t.translation.y - esperado.y).abs() < 1e-3
                && (t.translation.z - 10.0).abs() < 1e-3,
            "la ficha se dibuja en el centro de (0,1), capa Z=10"
        );
    }

    /// Si existe un `.ron` con reserva no vacía, el sistema sobrescribe `DatosCampana`
    /// y la tesorería con el contenido del archivo, despliega a los veteranos guardados
    /// en las zonas de despliegue (en orden) y **consume** la reserva (doc 029,
    /// plan 093): en batalla la reserva solo guarda a los no desplegados.
    #[test]
    fn con_archivo_carga_y_despliega_la_reserva() {
        let _disco = disco_aislado();
        let mut app = app_despliegue();
        let campana = DatosCampana {
            nivel_mapa_actual: 2,
            oro_tesoreria: 120,
            reserva_veteranos: vec![
                veterano("Comandante (Héroe)", true, 15, 0),
                veterano("Veterano #2", false, 10, 1),
                veterano("Veterano #3", false, 8, 0),
            ],
        };
        escribir_ron_despliegue(&campana);

        app.add_systems(Update, desplegar_desde_reserva);
        app.update();

        // Campaña y tesorería se sobrescriben con lo que había en el archivo.
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            120,
            "la tesorería toma el oro del archivo"
        );
        let cargada = app.world().resource::<DatosCampana>();
        assert_eq!(
            cargada.nivel_mapa_actual, 2,
            "el nivel de mapa viene del archivo"
        );
        assert!(
            cargada.reserva_veteranos.is_empty(),
            "la reserva del archivo se consume al desplegar"
        );

        // Tres veteranos, uno por zona de despliegue, más la oleada del nivel 2
        // del doc 030 (orco, trasgo y arquero esqueleto).
        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(
            total, 6,
            "los tres veteranos encuentran zona más la oleada del nivel 2"
        );
        assert!(
            hay_unidad_en(&mut app, HexCoord::new(0, 1)),
            "zona centro ocupada"
        );
        assert!(
            hay_unidad_en(&mut app, HexCoord::new(0, 2)),
            "zona sur ocupada"
        );
        assert!(
            hay_unidad_en(&mut app, HexCoord::new(-1, 2)),
            "zona suroeste ocupada"
        );
    }

    /// Regla de fatiga del despliegue: un veterano con `fatiga > 0` pierde 2 de velocidad
    /// al desplegarse, con un suelo de 1. Aquí velocidad 3 con fatiga 1 despliega con 1.
    #[test]
    fn fatiga_resta_velocidad_al_desplegar() {
        let _disco = disco_aislado();
        let mut app = app_despliegue();
        let campana = DatosCampana {
            nivel_mapa_actual: 1,
            oro_tesoreria: 0,
            reserva_veteranos: vec![veterano("Veterano agotado", false, 3, 1)],
        };
        escribir_ron_despliegue(&campana);

        app.add_systems(Update, desplegar_desde_reserva);
        app.update();

        let veterano_ent = entidad_unidad_en(&mut app, HexCoord::new(0, 1));
        let stats = app
            .world()
            .get::<Estadisticas>(veterano_ent)
            .expect("Estadisticas del veterano");
        assert_eq!(
            stats.velocidad, 1,
            "fatiga 1 resta 2 a la velocidad 3, con suelo de 1"
        );
    }

    /// La reserva puede ser más larga que las zonas de despliegue: con seis
    /// veteranos solo se despliegan los **cinco** que tienen casilla (el tope
    /// `MAX_UNIDADES_EJERCITO` del doc 029, plan 093); el sexto se queda en la
    /// reserva para la próxima batalla — el `drain` solo consume los desplegados.
    #[test]
    fn reserva_mas_larga_que_las_zonas_despliega_solo_cinco() {
        let _disco = disco_aislado();
        let mut app = app_despliegue();
        let campana = DatosCampana {
            nivel_mapa_actual: 1,
            oro_tesoreria: 0,
            reserva_veteranos: vec![
                veterano("Uno", true, 15, 0),
                veterano("Dos", false, 12, 0),
                veterano("Tres", false, 10, 0),
                veterano("Cuatro", false, 9, 0),
                veterano("Cinco", false, 8, 0),
                veterano("Seis", false, 7, 0),
            ],
        };
        escribir_ron_despliegue(&campana);

        app.add_systems(Update, desplegar_desde_reserva);
        app.update();

        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(
            total, 7,
            "solo hay cinco zonas de despliegue, más la oleada del nivel 1 (orco y trasgo)"
        );
        let reserva = &app.world().resource::<DatosCampana>().reserva_veteranos;
        assert_eq!(
            reserva.len(),
            1,
            "el sexto veterano espera en reserva (no se pierde)"
        );
        assert_eq!(reserva[0].nombre, "Seis");
    }

    /// Un archivo corrupto en disco no rompe el arranque: el RON no parsea, la reserva en
    /// memoria sigue vacía y el sistema cae en la escuadra base (héroe + arquero, oro 50)
    /// sin panic — el mismo camino que la primera partida. La oleada del doc 030
    /// también spawnea (orco y trasgo en nivel 1), como en cualquier despliegue.
    #[test]
    fn archivo_corrupto_despliega_escuadra_base() {
        let _disco = disco_aislado();
        fs::write(RUTA_GUARDADO, "esto no es ron {[[[").expect("se puede escribir basura");

        let mut app = app_despliegue();
        app.add_systems(Update, desplegar_desde_reserva);
        app.update();

        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            50,
            "con archivo corrupto se crea la escuadra base (oro 50)"
        );
        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(
            total, 4,
            "la escuadra base (héroe + arquero) más la oleada del doc 030 (orco y trasgo)"
        );
    }

    /// Regresión (doc 028, plan 092): `desplegar_reserva_en_tablero` es el núcleo
    /// solo-memoria de la cadena de victoria — **no** lee el `.ron`. El snapshot que
    /// `sistema_guardar_campana` escribe en el fotograma de la victoria (sin curación,
    /// fatiga 1) no debe pisar la reserva descansada que
    /// `limpiar_y_preparar_siguiente_mapa` construyó en memoria. Aquí hay un `.ron`
    /// viejo con otros veteranos: lo que se despliega es la reserva en memoria (y se
    /// consume, doc 029 plan 093 — el archivo no la recarga).
    #[test]
    fn desplegar_reserva_en_tablero_prioriza_la_memoria_sobre_el_disco() {
        let _disco = disco_aislado();
        let mut app = app_despliegue();

        // Reserva en memoria: el héroe descansado que preparó la cadena.
        app.world_mut()
            .resource_mut::<DatosCampana>()
            .reserva_veteranos = vec![veterano("Comandante (Héroe)", true, 15, 0)];
        // `.ron` viejo de otra sesión: tres fantasmas con números distintos.
        let campana_vieja = DatosCampana {
            nivel_mapa_actual: 9,
            oro_tesoreria: 999,
            reserva_veteranos: vec![
                veterano("Fantasma #1", false, 5, 1),
                veterano("Fantasma #2", false, 5, 1),
                veterano("Fantasma #3", false, 5, 1),
            ],
        };
        escribir_ron_despliegue(&campana_vieja);

        app.add_systems(Update, desplegar_reserva_en_tablero);
        app.update();

        let campana = app.world().resource::<DatosCampana>();
        assert!(
            campana.reserva_veteranos.is_empty(),
            "la reserva en memoria se consume al desplegar (el archivo ni la pisa ni la recarga)"
        );
        assert_eq!(
            campana.nivel_mapa_actual, 0,
            "el nivel de mapa no cambia (sin lectura de disco)"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            0,
            "la tesorería no cambia (sin lectura de disco)"
        );
        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(total, 1, "solo se despliega el héroe de la memoria");
        let heroe = entidad_unidad_en(&mut app, HexCoord::new(0, 1));
        let stats = app
            .world()
            .get::<Estadisticas>(heroe)
            .expect("Estadisticas del desplegado");
        assert_eq!(
            stats.velocidad, 15,
            "el desplegado es el héroe de la memoria (velocidad 15), no un fantasma del .ron (velocidad 5 fatigado: desplegaría a 3)"
        );
    }
}
