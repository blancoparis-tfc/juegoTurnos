mod ai_system;
mod battle_end_system;
mod camera_system;
mod combat_system;
mod environment_system;
mod game_systems;
mod hex_grid; // el archivo hex_grid.rs existe, pero Rust no lo conoce si no lo declaras
mod map_generator;
mod pathfinding_system;
mod render_system;
mod save_system; // persistencia de campaña (F5/F9) y despliegue de la reserva (doc 015, planes 065/066)
mod shop_system;
mod ui_system; // el HUD táctico del doc 019 (plan 069)
mod vfx_system; // los números flotantes del doc 025 (planes 085/086, cableados en el App)
use crate::ai_system::{TemporizadorIA, procesar_turno_ia};
use crate::battle_end_system::{
    EstadoPartida, PreparandoSiguienteMapa, limpiar_cartel_resultado,
    limpiar_y_preparar_siguiente_mapa, mostrar_cartel_resultado, procesar_siguiente_batalla,
    verificar_fin_batalla,
};
use crate::camera_system::{mover_camara_teclado, zoom_camara_raton};
use crate::combat_system::{
    Elevacion, EventoAtaque, EventoSubidaNivel, EventoUnidadEliminada, Experiencia, PerfilCombate,
    RasgoCombate, gestionar_bajas, procesar_combate, procesar_subida_nivel,
};
use crate::environment_system::{EntornoBatalla, actualizar_entorno_ronda};
use crate::game_systems::{
    ColaIniciativa, EconomiaUnidad, Estadisticas, EventoFinRondaGlobal, EventoFinTurno,
    EventoOrdenMovimiento, PosicionHex, PuntosAccion, TableroTactico, TesoreriaJugador, Unidad,
    calcular_linea_de_tiempo, detectar_input_fin_turno, gestionar_avance_turno,
    limpiar_cola_iniciativa, sistema_economia_ronda, sistema_movimiento_tactico,
};
use crate::render_system::dibujar_tablero_inicial;
use crate::render_system::{
    HexagonHoverActual, RADIO_HEXAGONO, actualizar_barras_vida, actualizar_indicadores_rango,
    actualizar_previsualizacion_ruta, agregar_barras_vida_unidades, detectar_clic_tablero,
    sincronizar_visuales_unidades,
};
use crate::save_system::{
    DatosCampana, EventoCargarCampana, EventoGuardarCampana, desplegar_desde_reserva,
    desplegar_reserva_en_tablero, detectar_input_guardado, sistema_cargar_campana,
    sistema_guardar_campana,
};
use crate::shop_system::procesar_tienda_victoria;
use crate::ui_system::{actualizar_hud_tactico, configurar_hud_tactico};
use crate::vfx_system::{EventoTextoFlotante, animar_textos_flotantes, generar_textos_flotantes};
use bevy::log::{Level, LogPlugin};
use bevy::prelude::*;

fn main() {
    App::new()
        // Carga los plugins básicos (Ventana, renderizado, inputs) y fija el canal de trazas.
        // LogPlugin: nivel INFO y ruido de dependencias acotado; las trazas del crate
        // hex_tactics (⏭️ 👉 🔄 ⚔️ 💰…) se ven siempre. RUST_LOG anula esta config si se
        // define (p. ej. "hex_tactics=trace" para las trazas ⚔️/⛰️ de combat_system).
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Proyecto Hex-tactics".into(),
                        resolution: (1280, 720).into(),
                        ..default()
                    }),
                    ..default()
                })
                .set(LogPlugin {
                    level: Level::INFO,
                    filter: "warn,wgpu=error,bevy_render=warn,hex_tactics=info".to_string(),
                    ..default()
                }),
        )
        .init_resource::<TesoreriaJugador>()
        .init_resource::<ColaIniciativa>()
        .init_resource::<TableroTactico>() // las casillas del mapa (`HashMap<HexCoord, TipoTerreno>`)
        .init_resource::<EntornoBatalla>() // <-- Estado ambiental que lee procesar_combate (lluvia/terreno)
        .init_resource::<DatosCampana>()
        .init_resource::<HexagonHoverActual>()
        .init_resource::<TemporizadorIA>() // <-- Reloj de reflexión de la IA (doc 023, plan 079)
        .init_state::<EstadoPartida>() // <-- Máquina de estados de la partida (doc 027, plan 089)
        .init_resource::<PreparandoSiguienteMapa>() // <-- Flag anti-revictoria del reset (doc 028, plan 092)
        .add_message::<EventoGuardarCampana>()
        .add_message::<EventoCargarCampana>()
        .add_message::<EventoAtaque>()
        .add_message::<EventoUnidadEliminada>()
        .add_message::<EventoOrdenMovimiento>() // la orden que escribe detectar_clic_tablero y consume sistema_movimiento_tactico
        .add_message::<EventoFinTurno>() // <-- Fin de la activación de una unidad (Espacio)
        .add_message::<EventoFinRondaGlobal>() // <-- Toda la cola ha actuado (la lee sistema_economia_ronda)
        .add_message::<EventoSubidaNivel>()
        .add_message::<EventoTextoFlotante>()
        .add_systems(
            Startup,
            (
                configurar_escena,
                dibujar_tablero_inicial,
                desplegar_desde_reserva,
                calcular_linea_de_tiempo,
                configurar_hud_tactico, // <-- construye los paneles del HUD al arrancar
            )
                .chain(),
        )
        // Núcleo de turnos y combate: el clic y el input de fin de turno se leen
        // antes de que los sistemas reaccionen; el movimiento resuelve las órdenes
        // antes de que se resuelvan los combates; las bajas y la limpieza de la cola
        // van después del combate; los visuales se sincronizan al final del frame.
        // Doc 027 (plan 089): el tablero solo vive en `EnCombate` — al terminar la
        // batalla los seis sistemas de juego se congelan y el cartel de resultado
        // toma la pantalla; `verificar_fin_batalla` observa las bajas y
        // `procesar_siguiente_batalla` escucha ENTER solo bajo `Victoria`.
        .add_systems(
            Update,
            (
                detectar_clic_tablero.run_if(in_state(EstadoPartida::EnCombate)),
                detectar_input_fin_turno.run_if(in_state(EstadoPartida::EnCombate)),
                gestionar_avance_turno.run_if(in_state(EstadoPartida::EnCombate)),
                sistema_movimiento_tactico.run_if(in_state(EstadoPartida::EnCombate)),
                sistema_economia_ronda,
                procesar_combate.run_if(in_state(EstadoPartida::EnCombate)),
                limpiar_cola_iniciativa.after(procesar_combate),
                gestionar_bajas.after(procesar_combate),
                sincronizar_visuales_unidades.after(gestionar_bajas),
                actualizar_indicadores_rango,
                actualizar_previsualizacion_ruta,
                actualizar_entorno_ronda,
                // Barras de vida (doc 026): `agregar_barras_vida_unidades` (§1, Added<Unidad>)
                // engancha la barra a las fichas recién spawnadas y `actualizar_barras_vida`
                // (§2, Changed<Estadisticas>) la reescala y repinta cuando cambia la vida.
                agregar_barras_vida_unidades,
                actualizar_barras_vida,
                verificar_fin_batalla,
                procesar_siguiente_batalla.run_if(in_state(EstadoPartida::Victoria)),
            ),
        )
        // Persistencia, HUD, IA, cámara y tienda: sin dependencias entre ellos ni
        // con el núcleo; se agrupan separados para no superar el límite de 20 de
        // la tupla. `detectar_input_guardado` y `sistema_cargar_campana` siguen
        // vivos fuera de `EnCombate` a propósito: el F5/F9 (y el F9 del cartel de
        // derrota, doc 027) tienen que responder también en Victoria/Derrota
        // (el F9 se bloquea dentro de `detectar_input_guardado` en `Victoria`,
        // doc 029, plan 093). La IA, en cambio, se congela con el resto del
        // tablero; la tienda de campaña (doc 029) solo vive en `Victoria`.
        .add_systems(
            Update,
            (
                detectar_input_guardado,
                sistema_guardar_campana,
                sistema_cargar_campana,
                actualizar_hud_tactico,
                procesar_turno_ia.run_if(in_state(EstadoPartida::EnCombate)),
                mover_camara_teclado,
                zoom_camara_raton,
                procesar_tienda_victoria.run_if(in_state(EstadoPartida::Victoria)),
            ),
        )
        // Efectos visuales: el texto flotante se genera al leer mensajes y se anima
        // después, en el mismo frame.
        .add_systems(
            Update,
            (
                generar_textos_flotantes,
                animar_textos_flotantes.after(generar_textos_flotantes),
            ),
        )
        // La subida de nivel se resuelve en el mismo fotograma del golpe que dio la XP
        // (GDD 04); `.after` fija ese orden sin encadenar el `Update` entero (deuda 2).
        .add_systems(Update, procesar_subida_nivel.after(procesar_combate))
        // Fin de batalla (doc 027, plan 089): al entrar en Victoria o Derrota se pinta
        // el cartel de resultado; al salir se despawnea. El F9 del cartel de derrota
        // devuelve el estado a `EnCombate` desde `sistema_cargar_campana`.
        .add_systems(OnEnter(EstadoPartida::Victoria), mostrar_cartel_resultado)
        .add_systems(OnEnter(EstadoPartida::Derrota), mostrar_cartel_resultado)
        .add_systems(
            OnExit(EstadoPartida::Victoria),
            (
                limpiar_cartel_resultado,
                limpiar_y_preparar_siguiente_mapa, // Reserva descansada + limpieza del tablero (doc 028)
                dibujar_tablero_inicial,           // Genera el nuevo mapa con semilla del Nivel + 1
                desplegar_reserva_en_tablero, // Veteranos descansados, solo memoria (oleada enemiga: doc 030)
                calcular_linea_de_tiempo,     // Ordena la iniciativa de los nuevos combatientes
            )
                // Cadena estricta: los cinco se tocan los recursos del uno al otro
                // (`TableroTactico`, assets, `DatosCampana`…) y el orden es semántico
                // (limpiar → dibujar → desplegar → iniciativa), igual que la cadena de `Startup`.
                .chain(),
        )
        .add_systems(OnExit(EstadoPartida::Derrota), limpiar_cartel_resultado)
        .run();
}

//
// Escenario inicial de prueba (plan 080): `ESCENARIO_INICIAL` se conmuta a mano en
// código; `configurar_escena` (primero en la cadena de `Startup`) despacha al spawn
// correspondiente.
//
/// Escenario inicial de la batalla (plan 080). Se conmuta a mano en código
/// (no vive en el `.ron`): cada variante tiene su método de spawn y
/// `configurar_escena` despacha según la constante `ESCENARIO_INICIAL`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
#[allow(dead_code)] // IaConVentaja solo se construye en los tests: el flag se conmuta a mano
enum EscenarioInicial {
    /// La escena de siempre (doc 010): un solo enemigo 50/18/5 en `(1,0)`.
    #[default]
    Actual,
    /// Enemigo con ventaja «el capitán emboscado»: misma `(1,0)`, pero con
    /// velocidad 16 que abre la batalla, `[Cabelleria]` que gana el triángulo
    /// contra el héroe, `Montana` (+15% de altura) y 65/20/7.
    IaConVentaja,
}

/// Variable de código: cambia esta línea para probar un escenario u otro.
const ESCENARIO_INICIAL: EscenarioInicial = EscenarioInicial::Actual;

fn configurar_escena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);
    spawn_unidades_del_escenario(
        ESCENARIO_INICIAL,
        &mut commands,
        &mut meshes,
        &mut materials,
    );
}

/// Reparte las unidades enemigas iniciales según el escenario elegido (plan 080).
fn spawn_unidades_del_escenario(
    escenario: EscenarioInicial,
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    match escenario {
        EscenarioInicial::Actual => spawn_enemigo_actual(commands, meshes, materials),
        EscenarioInicial::IaConVentaja => spawn_enemigo_con_ventaja(commands, meshes, materials),
    }
}

/// El enemigo del doc 010 de siempre: 50/50 HP, velocidad 12, 18/5, rango 1,
/// `[Distancia]` (débil contra el héroe), `Llanura` y la ficha roja en `(1,0)`.
fn spawn_enemigo_actual(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    // Solo instanciamos los enemigos del escenario (las tropas del jugador vienen de la Reserva)
    let ficha_unidad = meshes.add(Circle::new(RADIO_HEXAGONO * 0.45));
    let color_enemigo = materials.add(Color::srgb(0.9, 0.2, 0.2)); // Rojo
    let coord_enemigo = hex_grid::HexCoord::new(1, 0);
    let pixel_enemigo = coord_enemigo.a_pixel(RADIO_HEXAGONO);

    commands.spawn((
        Unidad,
        PosicionHex(coord_enemigo),
        Estadisticas {
            vida_actual: 50,
            vida_maxima: 50,
            velocidad: 12,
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
            dano_base: 18,
            defensa_base: 5,
            rango_ataque: 1,
            rasgos: vec![RasgoCombate::Distancia], // Debil contra tu héroe
            bando_jugador: false,
        },
        Experiencia::default(),
        Elevacion::Llanura,
        Mesh2d(ficha_unidad),
        MeshMaterial2d(color_enemigo),
        Transform::from_xyz(pixel_enemigo.x, pixel_enemigo.y, 10.0),
    ));
}

/// «El capitán emboscado» (plan 080): misma `(1,0)` y PA 2/2, pero la
/// velocidad 16 abre la batalla antes que el héroe (15), `[Cabelleria]` gana
/// el triángulo contra la `[InfanteriaLigera]` del héroe (×1.25),
/// `Elevacion::Montana` suma +15% de altura y 65/65 HP con 20 de daño / 7 de
/// defensa lo hacen más duro que el enemigo del doc 010.
fn spawn_enemigo_con_ventaja(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<ColorMaterial>>,
) {
    let ficha_unidad = meshes.add(Circle::new(RADIO_HEXAGONO * 0.45));
    let color_enemigo = materials.add(Color::srgb(0.9, 0.2, 0.2)); // Rojo
    let coord_enemigo = hex_grid::HexCoord::new(1, 0);
    let pixel_enemigo = coord_enemigo.a_pixel(RADIO_HEXAGONO);

    commands.spawn((
        Unidad,
        PosicionHex(coord_enemigo),
        Estadisticas {
            vida_actual: 65,
            vida_maxima: 65,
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
            dano_base: 20,
            defensa_base: 7,
            rango_ataque: 1,
            rasgos: vec![RasgoCombate::Cabelleria], // Ventaja de triángulo contra el héroe
            bando_jugador: false,
        },
        Experiencia::default(),
        Elevacion::Montana,
        Mesh2d(ficha_unidad),
        MeshMaterial2d(color_enemigo),
        Transform::from_xyz(pixel_enemigo.x, pixel_enemigo.y, 10.0),
    ));
}

//
// Tests del arranque: `configurar_escena` se ejercita headless con `MinimalPlugins`
// (nunca `DefaultPlugins` — abriría ventana y audio). Los `Assets` que consumen los
// sistemas se inicializan a mano porque `MinimalPlugins` no trae `AssetPlugin`, el
// mismo patrón que usa la batería de `render_system`.
//

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle_end_system::CartelFinBatalla;
    use crate::save_system::andamiaje_disco::disco_aislado;
    use bevy::MinimalPlugins;
    use bevy::state::app::StatesPlugin;

    /// App mínima de test: sin ventana, audio ni pipeline de render. `configurar_escena`
    /// solo necesita los dos recursos de assets; los de juego (`TesoreriaJugador`,
    /// `TableroTactico`, `ColaIniciativa`) se inicializan también para poder afirmar
    /// sobre ellos (contrato de responsabilidad del sistema).
    fn app_escena() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<TesoreriaJugador>()
            .init_resource::<TableroTactico>()
            .init_resource::<ColaIniciativa>()
            .init_resource::<DatosCampana>();
        app
    }

    /// Cadena real de `Startup` en `main.rs` (plan 066): la escena crea cámara y
    /// enemigo, el tablero se rellena, **la reserva despliega a las tropas del
    /// jugador** en `(0,1)`, `(0,2)` y `(-1,2)` y la línea de tiempo las ordena.
    /// `desplegar_desde_reserva` lee `RUTA_GUARDADO`, así que quien registre esta
    /// cadena debe adquirir antes el guardián de disco (`disco_aislado`).
    fn cadena_startup(app: &mut App) {
        app.add_systems(
            Startup,
            (
                configurar_escena,
                dibujar_tablero_inicial,
                desplegar_desde_reserva,
                calcular_linea_de_tiempo,
            )
                .chain(),
        );
    }

    /// Entidad de la unidad que arranca en la casilla dada (las tres fichas de la escena
    /// están en `(0,1)`, `(0,2)` y `(1,0)`, así que el filtro identifica una sola).
    fn entidad_unidad_en(app: &mut App, coord: hex_grid::HexCoord) -> Entity {
        let mut query = app
            .world_mut()
            .query_filtered::<(Entity, &PosicionHex), With<Unidad>>();
        let mut encontrados = query.iter(app.world()).filter(|(_, pos)| pos.0 == coord);
        let (entidad, _) = encontrados
            .next()
            .expect("la unidad debe existir en la escena");
        assert!(
            encontrados.next().is_none(),
            "debe haber una sola unidad en {coord:?}"
        );
        entidad
    }

    /// Gatillo de golpe: mismo andamiaje que la batería de combate (`OrdenPrueba`):
    /// un recurso con la orden y un sistema que escribe el `EventoAtaque` delante
    /// de `procesar_combate` y se elimina a sí mismo, para que el golpe no se repita
    /// en los fotogramas siguientes.
    #[derive(Resource)]
    struct GolpePendiente {
        atacante: Entity,
        defensor: Entity,
    }

    fn gatillo_golpe(
        mut commands: Commands,
        golpe: Option<ResMut<GolpePendiente>>,
        mut escritor: MessageWriter<EventoAtaque>,
    ) {
        if let Some(g) = golpe {
            escritor.write(EventoAtaque {
                atacante: g.atacante,
                defensor: g.defensor,
                es_contraataque: false,
            });
            commands.remove_resource::<GolpePendiente>();
        }
    }

    /// Espía de cierres de ronda: mismo patrón que el `FinsDeRondaDetectados` del
    /// Bloque 7 de `game_systems` — acumula los `EventoFinRondaGlobal` que viajan por
    /// el correo en la corrida, para afirmar que la purga de la cola **no** cierra
    /// ronda cuando la víctima no era la última (doc 011 §3).
    #[derive(Resource, Default)]
    struct FinsDeRondaDetectados {
        cantidad: usize,
    }

    fn contador_fins_de_ronda(
        mut eventos: MessageReader<EventoFinRondaGlobal>,
        mut contador: ResMut<FinsDeRondaDetectados>,
    ) {
        contador.cantidad += eventos.read().count();
    }

    /// Espía de subidas de nivel: cuenta los `EventoSubidaNivel` y guarda el último
    /// `nuevo_nivel`, igual que `SubidasDetectadas` en la batería de combate.
    #[derive(Resource, Default)]
    struct NivelesDetectados {
        cantidad: u32,
        ultimo_nivel: u32,
    }

    fn contador_subidas(
        mut eventos: MessageReader<EventoSubidaNivel>,
        mut contador: ResMut<NivelesDetectados>,
    ) {
        for evento in eventos.read() {
            contador.cantidad += 1;
            contador.ultimo_nivel = evento.nuevo_nivel;
        }
    }

    /// Espía de guardados de campaña: cuenta los `EventoGuardarCampana` que emite
    /// `verificar_fin_batalla` al ganar (doc 027) — mismo patrón que los contadores
    /// de arriba y de la batería de `save_system`.
    #[derive(Resource, Default)]
    struct GuardadosCampanaDetectados {
        cantidad: usize,
    }

    fn contador_guardados_campana(
        mut eventos: MessageReader<EventoGuardarCampana>,
        mut contador: ResMut<GuardadosCampanaDetectados>,
    ) {
        contador.cantidad += eventos.read().count();
    }

    /// App de la **escena real** + la cadena de combate registrada en `main.rs`:
    /// las unidades de `configurar_escena` pueden recibir daño, morir de verdad,
    /// **salir de la cola de iniciativa** (`limpiar_cola_iniciativa`, doc 011) y
    /// **subir de nivel en el mismo fotograma** que dio la XP
    /// (`procesar_subida_nivel.after(procesar_combate)`, plan 067 / GDD 04).
    /// Los mensajes escritos por un sistema anterior de la misma corrida son
    /// legibles por los posteriores (cursor por sistema de `MessageReader`): el
    /// espía `contador_fins_de_ronda` cierra la cadena y cuenta en el mismo
    /// fotograma los `EventoFinRondaGlobal` que emita la purga.
    fn app_escena_con_combate() -> App {
        let mut app = app_escena();
        app.add_message::<EventoAtaque>()
            .add_message::<EventoUnidadEliminada>()
            .add_message::<EventoFinRondaGlobal>()
            .add_message::<EventoSubidaNivel>()
            .add_message::<EventoTextoFlotante>()
            .init_resource::<FinsDeRondaDetectados>()
            .init_resource::<NivelesDetectados>()
            .init_resource::<EntornoBatalla>()
            .add_systems(
                Update,
                (
                    gatillo_golpe,
                    procesar_combate,
                    procesar_subida_nivel,
                    limpiar_cola_iniciativa,
                    gestionar_bajas,
                    contador_fins_de_ronda,
                    contador_subidas,
                )
                    .chain(),
            );
        app
    }

    /// La escena nace con una cámara y exactamente tres unidades: la escuadra de la
    /// reserva (héroe y arquero del plan 066) más el enemigo de prueba del doc 010.
    #[test]
    fn la_escena_crea_camara_y_tres_unidades() {
        let mut app = app_escena();
        let _disco = disco_aislado();
        cadena_startup(&mut app);
        app.update();

        let camaras = app
            .world_mut()
            .query::<&Camera2d>()
            .iter(app.world())
            .count();
        assert_eq!(camaras, 1, "la escena necesita su Camera2d para el picking");

        let unidades = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(
            unidades, 3,
            "escuadra de la reserva (héroe + arquero) + enemigo de prueba (doc 010)"
        );
    }

    /// La escuadra base de la reserva (plan 066) conserva los números de diseño del
    /// doc 010: héroe en `(0,1)` y soldado en `(0,2)`, velocidades 15/10, héroe exento
    /// de mantenimiento, PA 2/2 y `Transform` sobre el centro en píxel de su casilla con
    /// Z=10 (la capa de ficha). La elevación la manda el terreno del tablero: `(0,1)` es
    /// la colina (Montana), así que el héroe nace en alto y el soldado en llanura.
    #[test]
    fn el_heroe_y_el_soldado_tienen_sus_estadisticas() {
        let mut app = app_escena();
        let _disco = disco_aislado();
        cadena_startup(&mut app);
        app.update();

        let heroe = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 1));
        let soldado = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 2));

        let stats_h = app
            .world()
            .get::<Estadisticas>(heroe)
            .expect("Estadisticas del héroe");
        let econ_h = app
            .world()
            .get::<EconomiaUnidad>(heroe)
            .expect("EconomiaUnidad del héroe");
        assert_eq!(stats_h.velocidad, 15, "el héroe actúa primero");
        assert!(econ_h.es_heroe, "el héroe está exento de mantenimiento");
        assert_eq!(econ_h.costo_mantenimiento, 0);
        let elev_h = app
            .world()
            .get::<Elevacion>(heroe)
            .expect("Elevacion del héroe");
        assert!(
            matches!(elev_h, Elevacion::Llanura),
            "(0,1) es Llanura en el mapa procedural de campaña: el héroe nace en bajo"
        );

        let stats_s = app
            .world()
            .get::<Estadisticas>(soldado)
            .expect("Estadisticas del soldado");
        let econ_s = app
            .world()
            .get::<EconomiaUnidad>(soldado)
            .expect("EconomiaUnidad del soldado");
        assert_eq!(stats_s.velocidad, 10, "el soldado actúa segundo");
        assert!(!econ_s.es_heroe);
        assert_eq!(econ_s.costo_mantenimiento, 10);
        let elev_s = app
            .world()
            .get::<Elevacion>(soldado)
            .expect("Elevacion del soldado");
        assert!(
            matches!(elev_s, Elevacion::Llanura),
            "(0,2) es llanura: el soldado nace en bajo"
        );

        for (unidad, coord) in [(heroe, 0), (soldado, 1)] {
            let pa = app
                .world()
                .get::<PuntosAccion>(unidad)
                .expect("PuntosAccion");
            assert_eq!((pa.actuales, pa.maximos), (2, 2), "PA completos al nacer");

            let t = app.world().get::<Transform>(unidad).expect("Transform");
            let esperado = hex_grid::HexCoord::new(0, 1 + coord).a_pixel(RADIO_HEXAGONO);
            assert!(
                (t.translation.x - esperado.x).abs() < 1e-3
                    && (t.translation.y - esperado.y).abs() < 1e-3
                    && (t.translation.z - 10.0).abs() < 1e-3,
                "la ficha se dibuja en el centro de su casilla, capa Z=10"
            );
        }
    }

    /// Las fichas se ven: cada una lleva `Mesh2d` + `MeshMaterial2d` apuntando a los
    /// assets creados por los sistemas de la cadena (plan 066): tres mallas (el
    /// hexágono del tablero, el círculo del enemigo y el círculo de la reserva,
    /// compartido por héroe y arquero) y ocho materiales: los cinco de bioma del
    /// tablero procedural (llanura, bosque, montaña, agua y casa) más rojo enemigo,
    /// azul héroe y verde veterano.
    #[test]
    fn las_fichas_usan_malla_y_materiales_creados() {
        let mut app = app_escena();
        let _disco = disco_aislado();
        cadena_startup(&mut app);
        app.update();

        let meshes = app.world().resource::<Assets<Mesh>>();
        let materials = app.world().resource::<Assets<ColorMaterial>>();
        assert_eq!(
            meshes.len(),
            3,
            "hexágono del tablero + círculo del enemigo + círculo de la reserva"
        );
        assert_eq!(
            materials.len(),
            8,
            "5 materiales de bioma (llanura, bosque, montaña, agua, casa) + azul héroe + verde veterano + rojo enemigo"
        );

        for coord in [
            hex_grid::HexCoord::new(0, 1),
            hex_grid::HexCoord::new(0, 2),
            hex_grid::HexCoord::new(1, 0),
        ] {
            let unidad = entidad_unidad_en(&mut app, coord);
            assert!(
                app.world().get::<Mesh2d>(unidad).is_some(),
                "la ficha de {coord:?} lleva malla"
            );
            assert!(
                app.world()
                    .get::<MeshMaterial2d<ColorMaterial>>(unidad)
                    .is_some(),
                "la ficha de {coord:?} lleva material"
            );
        }
    }

    /// Integración de la cadena real de Startup: con `desplegar_desde_reserva` en medio
    /// (los `Commands` se aplican entre sistemas encadenados), la cola de iniciativa nace
    /// ordenada por velocidad: héroe(15) > enemigo(12) > soldado(10), y el héroe abre la
    /// partida.
    #[test]
    fn la_cadena_de_startup_ordena_la_iniciativa() {
        let mut app = app_escena();
        let _disco = disco_aislado();
        cadena_startup(&mut app);
        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.orden_unidades.len(),
            3,
            "las tres unidades entran en la cola"
        );
        assert_eq!(
            cola.indice_actual, 0,
            "la partida arranca en el primer turno"
        );

        let primero = cola.orden_unidades[0];
        let pos = app
            .world()
            .get::<PosicionHex>(primero)
            .expect("PosicionHex del primero");
        assert_eq!(
            pos.0,
            hex_grid::HexCoord::new(0, 1),
            "el héroe (velocidad 15) actúa antes que el enemigo (12)"
        );

        let segundo = cola.orden_unidades[1];
        let pos2 = app
            .world()
            .get::<PosicionHex>(segundo)
            .expect("PosicionHex del segundo");
        assert_eq!(
            pos2.0,
            hex_grid::HexCoord::new(1, 0),
            "el enemigo (velocidad 12) actúa entre el héroe y el soldado (doc 010)"
        );

        let tercero = cola.orden_unidades[2];
        let pos3 = app
            .world()
            .get::<PosicionHex>(tercero)
            .expect("PosicionHex del tercero");
        assert_eq!(
            pos3.0,
            hex_grid::HexCoord::new(0, 2),
            "el soldado (velocidad 10) cierra la línea de tiempo: orden [15, 12, 10] completo"
        );
    }

    /// Guarda contra el descarte silencioso de daño: `procesar_combate` aplica el
    /// golpe con `(&mut Estadisticas, &mut Experiencia)`; a una unidad sin
    /// `Experiencia` el `get_mut` devuelve `Err` y el `if let Ok` se lo traga sin
    /// traza (el bug del enemigo del doc 010: dos clics y no moría porque
    /// `configurar_escena` no le daba `Experiencia`). Toda unidad de la escena
    /// lleva ambos componentes mutables, con el progreso a cero (partida nueva).
    #[test]
    fn toda_unidad_de_la_escena_lleva_experiencia() {
        let mut app = app_escena();
        let _disco = disco_aislado();
        cadena_startup(&mut app);
        app.update();

        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(
            total, 3,
            "escuadra de la reserva + enemigo de prueba (doc 010)"
        );

        let mut query = app
            .world_mut()
            .query::<(&Unidad, &Estadisticas, &Experiencia)>();
        let completas = query.iter(app.world()).count();
        assert_eq!(
            completas, total,
            "toda unidad lleva Estadisticas + Experiencia: sin Experiencia, procesar_combate descarta el daño en silencio"
        );

        for (_, _, xp) in query.iter(app.world()) {
            assert_eq!(
                (xp.xp_actual, xp.nivel),
                (0, 0),
                "la partida nace sin XP ni nivel: la experiencia se gana combatiendo"
            );
        }
    }

    /// Regresión de raíz del enemigo del doc 010 §4, **end-to-end sobre la escena
    /// real**: el bug era que `configurar_escena` no daba `Experiencia`, así que
    /// `procesar_combate` descartaba el daño en silencio y el enemigo sobrevivía.
    /// Aquí las unidades reales de la escena golpean de verdad sobre el mapa
    /// procedural de campaña: el héroe nace en Llanura y el enemigo defiende desde
    /// Bosque (+5), así que el golpe vale round(25 × 1.25) − 10 = 21 (+25 % de
    /// rasgo Infantería Ligera vs Distancia, sin bono de altura): el enemigo (50 HP)
    /// queda en 29, luego en 8 y el tercer golpe lo mata: `EventoUnidadEliminada` →
    /// `limpiar_cola_iniciativa` lo retira de la cola (doc 011) →
    /// `gestionar_bajas` despawnea la ficha roja y quedan 70 XP (+10 por combatir
    /// dos veces, +50 por el last-hit).
    #[test]
    fn el_enemigo_de_la_escena_muere_en_tres_golpes() {
        let mut app = app_escena_con_combate();
        // La cadena real de Startup (plan 066) deja la escena y la línea de tiempo
        // listas igual que en `main.rs`: sin esto la cola quedaría vacía y la purga
        // no tendría nada que limpiar.
        let _disco = disco_aislado();
        cadena_startup(&mut app);
        app.update();

        let heroe = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 1));
        let enemigo = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));
        let soldado = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 2));

        // Golpe 1: 21 de daño (round(25 × 1.25) − 10); el enemigo sobrevive con 29
        // y el héroe suma +10 XP por combatir.
        app.insert_resource(GolpePendiente {
            atacante: heroe,
            defensor: enemigo,
        });
        app.update();

        let stats = app
            .world()
            .get::<Estadisticas>(enemigo)
            .expect("el enemigo sobrevive al primer golpe");
        assert_eq!(
            stats.vida_actual, 29,
            "50 − 21: rasgo y cobertura del Bosque se aplican sobre la escena real"
        );
        let xp = app.world().get::<Experiencia>(heroe).expect("XP del héroe");
        assert_eq!(xp.xp_actual, 10, "+10 XP por combatir");

        // Golpe 2: otros 21 (el héroe aún no sube: 20 XP < 100) y el enemigo
        // queda en 8 HP.
        app.insert_resource(GolpePendiente {
            atacante: heroe,
            defensor: enemigo,
        });
        app.update();

        let stats = app
            .world()
            .get::<Estadisticas>(enemigo)
            .expect("el enemigo sobrevive al segundo golpe");
        assert_eq!(
            stats.vida_actual, 8,
            "29 − 21: el tercer golpe será el mortal"
        );

        // Golpe 3: la vida llega a 0 → muerte → despawn y +50 XP de last-hit.
        app.insert_resource(GolpePendiente {
            atacante: heroe,
            defensor: enemigo,
        });
        app.update();

        assert!(
            app.world().get::<Estadisticas>(enemigo).is_none(),
            "gestionar_bajas borra la ficha roja del tablero (doc 010 §4)"
        );
        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.orden_unidades.len(),
            2,
            "la purga de la cola (doc 011) retira al enemigo muerto"
        );
        assert!(
            !cola.orden_unidades.contains(&enemigo),
            "nadie tendrá el turno fantasma de una entidad muerta"
        );
        // El contrato completo de la purga (doc 011 §3, caso 1): la víctima iba
        // DETRÁS de la activa (posición 1, índice 0), así que ninguna rama de
        // reajuste dispara — el índice queda intacto, los supervivientes conservan
        // su orden y la ronda sigue abierta.
        assert_eq!(
            cola.orden_unidades,
            vec![heroe, soldado],
            "los supervivientes quedan en su orden: [héroe, soldado]"
        );
        assert_eq!(
            cola.indice_actual, 0,
            "la activa conserva el turno: la víctima no era ni anterior ni la última"
        );
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            0,
            "la purga no cierra la ronda: quedan unidades vivas detrás de la activa"
        );
        let xp = app.world().get::<Experiencia>(heroe).expect("XP del héroe");
        assert_eq!(
            xp.xp_actual, 70,
            "+50 XP del last-hit sobre los +10 de los dos golpes previos"
        );
    }

    /// End-to-end de victoria (doc 027, plan 089): sobre la escena real los tres
    /// golpes rematan al enemigo del doc 010 (misma cuenta de daño que
    /// `el_enemigo_de_la_escena_muere_en_tres_golpes`) y la cadena de fin de
    /// batalla hace el resto: `verificar_fin_batalla` ve la baja por
    /// `RemovedComponents<Unidad>`, paga +100 de oro sobre los 50 iniciales de la
    /// campaña nueva, avanza el mapa de nivel 1 a 2, emite un único
    /// `EventoGuardarCampana` y la transición a `Victoria` pinta el cartel de
    /// resultado (`OnEnter`).
    #[test]
    fn la_victoria_sobre_la_escena_real_paga_y_pinta_el_cartel() {
        let mut app = app_escena_con_combate();
        let _disco = disco_aislado();
        cadena_startup(&mut app);

        // Cableado de fin de batalla (doc 027 §2-§3): máquina de estados +
        // resolución + cartel + espía de guardados. La campaña arranca en el mapa 1
        // (en producción lo pone el archivo guardado o el despliegue base).
        app.add_plugins(StatesPlugin)
            .init_state::<EstadoPartida>()
            .init_resource::<PreparandoSiguienteMapa>()
            .insert_resource(DatosCampana {
                nivel_mapa_actual: 1,
                ..default()
            })
            .add_message::<EventoGuardarCampana>()
            .init_resource::<GuardadosCampanaDetectados>()
            .add_systems(
                Update,
                (
                    verificar_fin_batalla,
                    contador_guardados_campana.after(verificar_fin_batalla),
                ),
            )
            .add_systems(OnEnter(EstadoPartida::Victoria), mostrar_cartel_resultado)
            .add_systems(OnExit(EstadoPartida::Victoria), limpiar_cartel_resultado);
        app.update();

        let heroe = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 1));
        let enemigo = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));

        // Tres golpes (21 + 21 + mortal): el enemigo muere y `gestionar_bajas`
        // lo despawnea vía Commands.
        for _ in 0..3 {
            app.insert_resource(GolpePendiente {
                atacante: heroe,
                defensor: enemigo,
            });
            app.update();
        }

        // La baja la ve `verificar_fin_batalla` en el fotograma siguiente (el despawn
        // viaja por Commands) y la transición a `Victoria` se aplica al posterior
        // (Bevy 0.20: el `StateTransition` corre después de PreUpdate).
        app.update();
        app.update();

        assert_eq!(
            *app.world().resource::<State<EstadoPartida>>().get(),
            EstadoPartida::Victoria,
            "aniquilar al enemigo declara la victoria"
        );
        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            150,
            "los 50 de oro inicial de la campaña nueva + la recompensa de +100"
        );
        assert_eq!(
            app.world().resource::<DatosCampana>().nivel_mapa_actual,
            2,
            "la campaña avanza del mapa 1 al 2"
        );
        assert_eq!(
            app.world()
                .resource::<GuardadosCampanaDetectados>()
                .cantidad,
            1,
            "la victoria dispara exactamente un guardado automático"
        );
        assert_eq!(
            app.world_mut()
                .query::<&CartelFinBatalla>()
                .iter(app.world())
                .count(),
            1,
            "el cartel de resultado se pinta al entrar en Victoria"
        );
    }

    /// Integración de la subida de nivel con la escena real (plan 067 / GDD 04):
    /// el «mismo fotograma del golpe mortal» exige que `procesar_subida_nivel`
    /// corra detrás de `procesar_combate` — aquí la cadena de `Update` la espeja.
    /// Con 90 XP pre-fijadas, el primer golpe (+10 por combatir) cierra el umbral
    /// 100 × (0 + 1) y el héroe **sube en el mismo fotograma**: nivel 1, XP 0 y
    /// bonos de héroe (vida +15, daño +4, defensa +2) con la curación «adrenalina»
    /// (+15 + 10) topada en la vida máxima. Sobre el mapa procedural el enemigo
    /// aguanta tres golpes: el segundo (post-subida, 26 de daño) lo deja en 3 HP y
    /// el tercero mata (+50 XP de last-hit → 60, sin segundo nivel: 60 < 200) y la
    /// purga retira al enemigo.
    #[test]
    fn el_last_hit_subde_nivel_en_el_mismo_frame() {
        let mut app = app_escena_con_combate();
        let _disco = disco_aislado();
        cadena_startup(&mut app);
        app.update();

        let heroe = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 1));
        let enemigo = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));
        let soldado = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 2));

        // XP pre-fijada a 90: un solo +10 cierra el umbral del nivel 1.
        app.world_mut().entity_mut(heroe).insert(Experiencia {
            xp_actual: 90,
            nivel: 0,
        });

        // Golpe 1: 21 de daño (round(25 × 1.25) − 10) con las stats PRE-subida; el
        // héroe llega a 100 XP y sube en el mismo fotograma.
        app.insert_resource(GolpePendiente {
            atacante: heroe,
            defensor: enemigo,
        });
        app.update();

        let stats_enemigo = app
            .world()
            .get::<Estadisticas>(enemigo)
            .expect("el enemigo sobrevive al primer golpe");
        assert_eq!(stats_enemigo.vida_actual, 29, "50 − 21");
        let xp = app.world().get::<Experiencia>(heroe).expect("XP del héroe");
        assert_eq!(xp.nivel, 1, "90 + 10 cierra el umbral 100 × (0 + 1)");
        assert_eq!(xp.xp_actual, 0, "el excedente se conserva: 100 − 100");
        let stats = app
            .world()
            .get::<Estadisticas>(heroe)
            .expect("stats del héroe");
        assert_eq!(stats.vida_maxima, 115, "+15 de héroe sobre 100");
        assert_eq!(
            stats.vida_actual, 115,
            "curación +15 +10 topada en la vida máxima (el héroe estaba lleno)"
        );
        let perfil = app
            .world()
            .get::<PerfilCombate>(heroe)
            .expect("perfil del héroe");
        assert_eq!(perfil.dano_base, 29, "+4 de héroe sobre 25");
        assert_eq!(perfil.defensa_base, 12, "+2 de héroe sobre 10");
        let espia = app.world().resource::<NivelesDetectados>();
        assert_eq!(espia.cantidad, 1, "un evento por nivel");
        assert_eq!(espia.ultimo_nivel, 1);

        // Golpe 2: 26 de daño post-subida (round(29 × 1.25) − 10); el enemigo
        // queda en 3 HP y el héroe suma +10 XP.
        app.insert_resource(GolpePendiente {
            atacante: heroe,
            defensor: enemigo,
        });
        app.update();

        let stats_enemigo = app
            .world()
            .get::<Estadisticas>(enemigo)
            .expect("el enemigo sobrevive al segundo golpe");
        assert_eq!(stats_enemigo.vida_actual, 3, "29 − 26");

        // Golpe 3: la vida llega a 0 → muerte → despawn, purga de la cola y
        // +50 XP de last-hit (60 < 200: sin segundo nivel).
        app.insert_resource(GolpePendiente {
            atacante: heroe,
            defensor: enemigo,
        });
        app.update();

        assert!(
            app.world().get::<Estadisticas>(enemigo).is_none(),
            "gestionar_bajas borra la ficha roja del tablero"
        );
        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.orden_unidades,
            vec![heroe, soldado],
            "purga de la cola"
        );
        let xp = app.world().get::<Experiencia>(heroe).expect("XP del héroe");
        assert_eq!(
            xp.xp_actual, 60,
            "+50 del last-hit sobre los +10 de los dos golpes previos"
        );
        assert_eq!(xp.nivel, 1, "60 < 200: el nivel 2 exige otros 200 XP");
        assert_eq!(
            app.world().resource::<NivelesDetectados>().cantidad,
            1,
            "el last-hit no dispara una segunda subida"
        );
    }

    /// La otra mitad del contrato de la purga (doc 011): muere la unidad **activa**
    /// y **no** es la última. En `limpiar_cola_iniciativa` no dispara ninguna de las
    /// dos ramas de reajuste (la víctima no iba delante del índice, ni el índice
    /// queda fuera de rango): el índice queda intacto y el turno pasa
    /// **implícitamente** a la siguiente unidad de la cola — aquí, al enemigo. Es el
    /// caso más habitual de una partida real (el héroe cae en su primer turno) y el
    /// que ningún test fijaba.
    ///
    /// El golpe es real sobre el mapa procedural de campaña (plan 078): el enemigo
    /// (Distancia, 18) contra el héroe de la llanura no tiene ventaja de rasgo —la
    /// Distancia no vence a la Infantería, al revés— ni de altura ni de terreno:
    /// daño round(18) − (10 + 0) = 8. Con la vida del héroe puesta a 1, ese golpe
    /// único lo abate.
    #[test]
    fn el_heroe_activo_muere_y_el_turno_pasa_al_enemigo() {
        let mut app = app_escena_con_combate();
        // Igual que en `main.rs`: la cadena real de Startup (plan 066) deja la escena
        // y la línea de tiempo listas, para que la purga tenga cola que limpiar.
        let _disco = disco_aislado();
        cadena_startup(&mut app);
        app.update();

        let heroe = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 1));
        let enemigo = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));
        let soldado = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 2));

        // Herida previa: con 1 HP, el golpe de 8 de la llanura sigue siendo letal.
        app.world_mut()
            .get_mut::<Estadisticas>(heroe)
            .expect("el héroe existe")
            .vida_actual = 1;

        // El enemigo golpea a la unidad activa: el héroe cae.
        app.insert_resource(GolpePendiente {
            atacante: enemigo,
            defensor: heroe,
        });
        app.update();

        assert!(
            app.world().get::<Estadisticas>(heroe).is_none(),
            "gestionar_bajas despawnea la ficha azul del héroe activo"
        );

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.orden_unidades,
            vec![enemigo, soldado],
            "el héroe sale de la cola y los demás conservan su orden"
        );
        assert_eq!(
            cola.indice_actual, 0,
            "el índice no se toca: la víctima era la activa, no la última (doc 011)"
        );
        assert_eq!(
            cola.orden_unidades[cola.indice_actual], enemigo,
            "el turno pasa al enemigo: el siguiente de la cola hereda la activación"
        );
        assert_eq!(
            app.world().resource::<FinsDeRondaDetectados>().cantidad,
            0,
            "sin cierre de ronda: quedan unidades vivas detrás de la víctima"
        );

        let xp = app
            .world()
            .get::<Experiencia>(enemigo)
            .expect("XP del enemigo");
        assert_eq!(xp.xp_actual, 50, "+50 XP del last-hit al enemigo abatidor");
    }

    /// El enemigo del doc 010 conserva sus números de diseño: vida 50/50, velocidad
    /// 12 (actúa entre el héroe y el soldado), PA 2/2, perfil de Distancia 18/5 con
    /// bando enemigo, llanura y la ficha dibujada sobre el centro en píxel de (1,0)
    /// con Z=10.
    #[test]
    fn el_enemigo_tiene_sus_estadisticas() {
        let mut app = app_escena();
        app.add_systems(Startup, configurar_escena);
        app.update();

        let enemigo = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));

        let stats = app
            .world()
            .get::<Estadisticas>(enemigo)
            .expect("Estadisticas del enemigo");
        assert_eq!(
            (stats.vida_actual, stats.vida_maxima),
            (50, 50),
            "el enemigo nace con 50 HP (muere en 2 golpes del héroe)"
        );
        assert_eq!(
            stats.velocidad, 12,
            "actúa entre el héroe (15) y el soldado (10)"
        );

        let pa = app
            .world()
            .get::<PuntosAccion>(enemigo)
            .expect("PuntosAccion del enemigo");
        assert_eq!((pa.actuales, pa.maximos), (2, 2), "PA completos al nacer");

        let perfil = app
            .world()
            .get::<PerfilCombate>(enemigo)
            .expect("PerfilCombate del enemigo");
        assert_eq!(perfil.dano_base, 18);
        assert_eq!(perfil.defensa_base, 5);
        assert_eq!(perfil.rasgos, vec![RasgoCombate::Distancia]);
        assert!(
            !perfil.bando_jugador,
            "el enemigo no es del bando del jugador"
        );

        let elevacion = app
            .world()
            .get::<Elevacion>(enemigo)
            .expect("Elevacion del enemigo");
        assert_eq!(*elevacion, Elevacion::Llanura);

        let t = app
            .world()
            .get::<Transform>(enemigo)
            .expect("Transform del enemigo");
        let esperado = hex_grid::HexCoord::new(1, 0).a_pixel(RADIO_HEXAGONO);
        assert!(
            (t.translation.x - esperado.x).abs() < 1e-3
                && (t.translation.y - esperado.y).abs() < 1e-3
                && (t.translation.z - 10.0).abs() < 1e-3,
            "la ficha roja se dibuja en el centro de (1,0), capa Z=10"
        );
    }

    /// Contrato de responsabilidad: la escena crea cámara y la ficha del enemigo, pero
    /// **no** toca la tesorería ni el tablero (eso es de `dibujar_tablero_inicial` y de
    /// `desplegar_desde_reserva`, sistemas hermanos en la cadena de Startup).
    #[test]
    fn la_escena_no_toca_tesoreria_ni_tablero() {
        let mut app = app_escena();
        app.add_systems(Startup, configurar_escena);
        app.update();

        assert_eq!(
            app.world().resource::<TesoreriaJugador>().dinero,
            0,
            "la escena no reparte oro"
        );
        assert!(
            app.world().resource::<TableroTactico>().casillas.is_empty(),
            "el tablero lo rellena dibujar_tablero_inicial, no configurar_escena"
        );
    }

    /// Andamiaje one-shot del escenario conmutable (plan 080): un recurso con
    /// el escenario elegido y un sistema que llama al despachador y se elimina
    /// a sí mismo, para que el escenario se instancie una sola vez por corrida.
    #[derive(Resource)]
    struct LanzarEscenario(EscenarioInicial);

    fn sistema_lanzar_escenario(
        escenario: Option<Res<LanzarEscenario>>,
        mut commands: Commands,
        mut meshes: ResMut<Assets<Mesh>>,
        mut materials: ResMut<Assets<ColorMaterial>>,
    ) {
        if let Some(e) = escenario {
            spawn_unidades_del_escenario(e.0, &mut commands, &mut meshes, &mut materials);
            commands.remove_resource::<LanzarEscenario>();
        }
    }

    /// Unidad sintética con solo lo que exige `calcular_linea_de_tiempo`
    /// (`Unidad` + `Estadisticas`): el héroe y el soldado de prueba del test de
    /// iniciativa del plan 080 (la casilla no les importa a la línea de tiempo).
    fn spawn_unitaria(app: &mut App, velocidad: i32) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual: 30,
                    vida_maxima: 30,
                    velocidad,
                },
            ))
            .id()
    }

    /// Plan 080: el despachador con `IaConVentaja` spawnea «el capitán
    /// emboscado»: 65/65 HP, velocidad 16 (abre la batalla), 20/7, rango 1,
    /// `[Cabelleria]` (ventaja de triángulo contra el héroe), `Montana`
    /// (+15% de altura), en `(1,0)` con Z=10 y `Experiencia`.
    #[test]
    fn el_capitan_con_ventaja_lleva_su_perfil() {
        let mut app = app_escena();
        app.insert_resource(LanzarEscenario(EscenarioInicial::IaConVentaja));
        app.add_systems(Startup, sistema_lanzar_escenario);
        app.update();

        let capitan = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));
        let stats = app
            .world()
            .get::<Estadisticas>(capitan)
            .expect("Estadisticas del capitán");
        assert_eq!(
            (stats.vida_actual, stats.vida_maxima),
            (65, 65),
            "el capitán nace con 65 HP"
        );
        assert_eq!(
            stats.velocidad, 16,
            "el capitán abre la batalla antes que el héroe (15)"
        );
        let pa = app
            .world()
            .get::<PuntosAccion>(capitan)
            .expect("PuntosAccion");
        assert_eq!((pa.actuales, pa.maximos), (2, 2), "PA completos al nacer");
        let perfil = app
            .world()
            .get::<PerfilCombate>(capitan)
            .expect("PerfilCombate");
        assert_eq!(
            (perfil.dano_base, perfil.defensa_base, perfil.rango_ataque),
            (20, 7, 1)
        );
        assert_eq!(
            perfil.rasgos,
            vec![RasgoCombate::Cabelleria],
            "la Caballería gana el triángulo a la Infantería del héroe"
        );
        assert!(!perfil.bando_jugador);
        let elev = app.world().get::<Elevacion>(capitan).expect("Elevacion");
        assert!(
            matches!(elev, Elevacion::Montana),
            "el capitán nace en alto: +15% de altura contra el héroe en llanura"
        );
        let t = app.world().get::<Transform>(capitan).expect("Transform");
        let esperado = hex_grid::HexCoord::new(1, 0).a_pixel(RADIO_HEXAGONO);
        assert!(
            (t.translation.x - esperado.x).abs() < 1e-3
                && (t.translation.y - esperado.y).abs() < 1e-3
                && (t.translation.z - 10.0).abs() < 1e-3,
            "la ficha roja se dibuja en el centro de (1,0), capa Z=10"
        );
        assert!(
            app.world().get::<Experiencia>(capitan).is_some(),
            "toda unidad de la escena lleva Experiencia"
        );
    }

    /// El `const` sigue en `Actual`: `configurar_escena` conserva al enemigo del
    /// doc 010 (50/18/5, `[Distancia]`, `Llanura`) — conmutar el escenario no
    /// cambia en silencio la escena de siempre ni la promesa del doc 010.
    #[test]
    fn el_escenario_actual_sigue_generando_al_enemigo_de_always() {
        assert_eq!(
            ESCENARIO_INICIAL,
            EscenarioInicial::Actual,
            "el defecto del flag es la escena de siempre"
        );

        let mut app = app_escena();
        app.insert_resource(LanzarEscenario(EscenarioInicial::Actual));
        app.add_systems(Startup, sistema_lanzar_escenario);
        app.update();

        let enemigo = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));
        let stats = app
            .world()
            .get::<Estadisticas>(enemigo)
            .expect("Estadisticas del enemigo");
        assert_eq!((stats.vida_actual, stats.vida_maxima), (50, 50));
        assert_eq!(stats.velocidad, 12);
        let perfil = app
            .world()
            .get::<PerfilCombate>(enemigo)
            .expect("PerfilCombate");
        assert_eq!((perfil.dano_base, perfil.defensa_base), (18, 5));
        assert_eq!(perfil.rasgos, vec![RasgoCombate::Distancia]);
        let elev = app.world().get::<Elevacion>(enemigo).expect("Elevacion");
        assert!(matches!(elev, Elevacion::Llanura));
    }

    /// Plan 080: con el capitán en el tablero, la línea de iniciativa abre con
    /// él (16 > héroe 15 > soldado 10): la IA golpea antes de que el jugador
    /// mueva, que es la ventaja táctica del escenario nuevo.
    #[test]
    fn el_capitan_abre_la_linea_de_tiempo() {
        let mut app = app_escena();
        app.insert_resource(LanzarEscenario(EscenarioInicial::IaConVentaja));
        app.add_systems(Update, sistema_lanzar_escenario);
        app.update(); // spawnea al capitan (los Commands se aplican al cierre del update)

        let capitan = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));
        let _heroe = spawn_unitaria(&mut app, 15);
        let _soldado = spawn_unitaria(&mut app, 10);

        app.add_systems(Update, calcular_linea_de_tiempo);
        app.update();

        let cola = app.world().resource::<ColaIniciativa>();
        assert_eq!(
            cola.orden_unidades.len(),
            3,
            "capitán + héroe + soldado en la cola"
        );
        assert_eq!(cola.orden_unidades[0], capitan, "el capitán actúa primero");
        assert_eq!(
            cola.indice_actual, 0,
            "el turno empieza por la unidad más rápida"
        );
    }
}
