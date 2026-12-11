mod combat_system;
mod environment_system;
mod game_systems;
mod hex_grid;
mod render_system;
mod save_system; // el archivo hex_grid.rs existe, pero Rust no lo conoce si no lo declaras
use crate::combat_system::EventoAtaque;
use crate::combat_system::EventoUnidadEliminada;
use crate::combat_system::RasgoCombate;
use crate::combat_system::gestionar_bajas;
use crate::combat_system::procesar_combate;
use crate::combat_system::{Elevacion, Experiencia, PerfilCombate};
use crate::environment_system::EntornoBatalla;
use crate::environment_system::actualizar_entorno_ronda;
use crate::game_systems::ColaIniciativa;
use crate::game_systems::EventoFinRondaGlobal;
use crate::game_systems::EventoFinTurno;
use crate::game_systems::EventoOrdenMovimiento;
use crate::game_systems::PosicionHex;
use crate::game_systems::TableroTactico;
use crate::game_systems::TesoreriaJugador;
use crate::game_systems::calcular_linea_de_tiempo;
use crate::game_systems::detectar_input_fin_turno;
use crate::game_systems::gestionar_avance_turno;
use crate::game_systems::limpiar_cola_iniciativa;
use crate::game_systems::sistema_economia_ronda;
use crate::game_systems::sistema_movimiento_tactico;
use crate::game_systems::{EconomiaUnidad, Estadisticas, PuntosAccion, Unidad};
use crate::render_system::RADIO_HEXAGONO;
use crate::render_system::actualizar_indicadores_rango;
use crate::render_system::detectar_clic_tablero;
use crate::render_system::dibujar_tablero_inicial;
use crate::render_system::sincronizar_visuales_unidades;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::*;
use save_system::*;
fn main() {
    App::new()
        // Carga los plugins básicos (Ventana, renderizado,inputs) y fija el canal de trazas.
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
        .init_resource::<TableroTactico>() // <-- Nuevo recurso del mapa
        .init_resource::<EntornoBatalla>() // <-- Estado ambiental que lee procesar_combate (lluvia/terreno)
        .init_resource::<DatosCampana>()
        .add_message::<EventoGuardarCampana>()
        .add_message::<EventoCargarCampana>()
        .add_message::<EventoAtaque>()
        .add_message::<EventoUnidadEliminada>()
        .add_message::<EventoOrdenMovimiento>() // <-- Nuevo evento de movimiento
        .add_message::<EventoFinTurno>() // <-- Fin de la activación de una unidad (Espacio)
        .add_message::<EventoFinRondaGlobal>() // <-- Toda la cola ha actuado (la lee sistema_economia_ronda)
        .add_systems(
            Startup,
            (
                configurar_escena,
                dibujar_tablero_inicial,
                calcular_linea_de_tiempo,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                detectar_clic_tablero,
                detectar_input_fin_turno,
                gestionar_avance_turno,
                sistema_movimiento_tactico,
                sistema_economia_ronda,
                procesar_combate,
                limpiar_cola_iniciativa,
                gestionar_bajas,
                sincronizar_visuales_unidades,
                actualizar_indicadores_rango,
                actualizar_entorno_ronda,
                detectar_input_guardado,
                sistema_guardar_campana,
                sistema_cargar_campana,
            ),
        )
        .run();
}

fn configurar_escena(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2d);

    let ficha_unidad = meshes.add(Circle::new(RADIO_HEXAGONO * 0.45));
    let color_heroe = materials.add(Color::srgb(0.2, 0.6, 0.9)); // Azul
    let color_soldado = materials.add(Color::srgb(0.2, 0.85, 0.4)); // Verde

    // 1. Héroe (Velocidad 15-> Actua primero) en el centro (0,1)
    let coord_heroe = hex_grid::HexCoord::new(0, 1);
    let pixel_heroe = coord_heroe.a_pixel(RADIO_HEXAGONO);
    commands.spawn((
        Unidad,
        PosicionHex(coord_heroe),
        Estadisticas {
            vida_actual: 100,
            vida_maxima: 100,
            velocidad: 15,
        },
        PuntosAccion {
            actuales: 2,
            maximos: 2,
        },
        EconomiaUnidad {
            costo_mantenimiento: 0,
            es_heroe: true,
        },
        PerfilCombate {
            dano_base: 25,
            defensa_base: 10,
            rango_ataque: 1,
            rasgos: vec![RasgoCombate::InfanteriaLigera],
            bando_jugador: true,
        },
        // `procesar_combate` exige `(&mut Estadisticas, &mut Experiencia)` para
        // aplicar daño; sin este componente el `get_mut` falla y el golpe se
        // descarta en silencio (bug del enemigo del doc 010: dos clics y no
        // moría). El guard está en `toda_unidad_de_la_escena_lleva_experiencia`.
        Experiencia::default(),
        Elevacion::Colina,
        Mesh2d(ficha_unidad.clone()),
        MeshMaterial2d(color_heroe),
        Transform::from_xyz(pixel_heroe.x, pixel_heroe.y, 10.0),
    ));
    // 2. Soldado Regular (Velocidad 10 -> Actúa segundo) en (0,2)

    let coord_soldado = hex_grid::HexCoord::new(0, 2);
    let pixel_soldado = coord_soldado.a_pixel(RADIO_HEXAGONO);
    commands.spawn((
        Unidad,
        PosicionHex(coord_soldado),
        Estadisticas {
            vida_actual: 60,
            vida_maxima: 60,
            velocidad: 10,
        },
        PuntosAccion {
            actuales: 2,
            maximos: 2,
        },
        EconomiaUnidad {
            costo_mantenimiento: 10,
            es_heroe: false,
        },
        PerfilCombate {
            dano_base: 15,
            defensa_base: 5,
            rango_ataque: 2,
            rasgos: vec![RasgoCombate::Distancia],
            bando_jugador: true,
        },
        Experiencia::default(),
        Elevacion::Llanura,
        Mesh2d(ficha_unidad.clone()),
        MeshMaterial2d(color_soldado),
        Transform::from_xyz(pixel_soldado.x, pixel_soldado.y, 10.0),
    ));

    // 3. Enemigo de prueba (Velocidad 12 -> Actua entre el heroe y el soldado) en (1,0)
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

//
// Tests del arranque: `configurar_escena` se ejercita headless con `MinimalPlugins`
// (nunca `DefaultPlugins` — abriría ventana y audio). Los `Assets` que consumen los
// sistemas se inicializan a mano porque `MinimalPlugins` no trae `AssetPlugin`, el
// mismo patrón que usa la batería de `render_system`.
//

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::MinimalPlugins;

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
            .init_resource::<ColaIniciativa>();
        app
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

    /// App de la **escena real** + la cadena de combate registrada en `main.rs`:
    /// las unidades de `configurar_escena` pueden recibir daño, morir de verdad y
    /// **salir de la cola de iniciativa** (`limpiar_cola_iniciativa`, doc 011).
    /// Los mensajes escritos por un sistema anterior de la misma corrida son
    /// legibles por los posteriores (cursor por sistema de `MessageReader`): el
    /// espía `contador_fins_de_ronda` cierra la cadena y cuenta en el mismo
    /// fotograma los `EventoFinRondaGlobal` que emita la purga.
    fn app_escena_con_combate() -> App {
        let mut app = app_escena();
        app.add_message::<EventoAtaque>()
            .add_message::<EventoUnidadEliminada>()
            .add_message::<EventoFinRondaGlobal>()
            .init_resource::<FinsDeRondaDetectados>()
            .init_resource::<EntornoBatalla>()
            .add_systems(
                Update,
                (
                    gatillo_golpe,
                    procesar_combate,
                    limpiar_cola_iniciativa,
                    gestionar_bajas,
                    contador_fins_de_ronda,
                )
                    .chain(),
            );
        app
    }

    /// La escena nace con una cámara y exactamente dos unidades: el héroe y el soldado.
    #[test]
    fn la_escena_crea_camara_y_tres_unidades() {
        let mut app = app_escena();
        app.add_systems(Startup, configurar_escena);
        app.update();

        let camaras = app
            .world_mut()
            .query::<&Camera2d>()
            .iter(app.world())
            .count();
        assert_eq!(camaras, 1, "la escena necesita su Camera2d para el picking");

        let unidades = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(unidades, 3, "héroe + soldado + enemigo de prueba (doc 010)");
    }

    /// El héroe y el soldado conservan sus números de diseño: posiciones (0,1)/(0,2),
    /// velocidades 15/10, héroe exento de mantenimiento, PA 2/2 y `Transform` sobre el
    /// centro en píxel de su casilla con Z=10 (la capa de ficha).
    #[test]
    fn el_heroe_y_el_soldado_tienen_sus_estadisticas() {
        let mut app = app_escena();
        app.add_systems(Startup, configurar_escena);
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
    /// assets creados por el sistema (1 malla compartida de círculo y 3 materiales:
    /// azul héroe, verde soldado, rojo enemigo del doc 010).
    #[test]
    fn las_fichas_usan_malla_y_materiales_creados() {
        let mut app = app_escena();
        app.add_systems(Startup, configurar_escena);
        app.update();

        let meshes = app.world().resource::<Assets<Mesh>>();
        let materials = app.world().resource::<Assets<ColorMaterial>>();
        assert_eq!(meshes.len(), 1, "una sola malla de ficha, compartida");
        assert_eq!(
            materials.len(),
            3,
            "azul héroe, verde soldado y rojo enemigo"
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

    /// Integración de la cadena real de Startup: con `calcular_linea_de_tiempo` detrás
    /// (los `Commands` de `configurar_escena` se aplican entre sistemas encadenados),
    /// la cola de iniciativa nace ordenada por velocidad: héroe(15) > enemigo(12) >
    /// soldado(10), y el héroe abre la partida.
    #[test]
    fn la_cadena_de_startup_ordena_la_iniciativa() {
        let mut app = app_escena();
        app.add_systems(
            Startup,
            (configurar_escena, calcular_linea_de_tiempo).chain(),
        );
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
        app.add_systems(Startup, configurar_escena);
        app.update();

        let total = app.world_mut().query::<&Unidad>().iter(app.world()).count();
        assert_eq!(total, 3, "héroe + soldado + enemigo de prueba (doc 010)");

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
    /// `procesar_combate` descartaba el daño en silencio y el enemigo sobrevivía a
    /// dos clics. Aquí las unidades reales de la escena golpean de verdad: el héroe
    /// (25 × 1.40 — +25 % rasgo Infantería>Ligera vs Distancia y +15 % altura
    /// Colina>Llanura — − 5 de defensa = 30) deja al enemigo (50 HP) en 20 con el
    /// primer golpe, y el segundo lo mata: `EventoUnidadEliminada` →
    /// `limpiar_cola_iniciativa` lo retira de la cola (doc 011) →
    /// `gestionar_bajas` despawnea la ficha roja y quedan 60 XP (+10 por combatir,
    /// +50 por el last-hit).
    #[test]
    fn el_enemigo_de_la_escena_muere_en_dos_golpes() {
        let mut app = app_escena_con_combate();
        // La línea de tiempo se calcula en Startup detrás del spawn de la escena
        // (igual que en `main.rs`): sin esto la cola quedaría vacía y la purga no
        // tendría nada que limpiar.
        app.add_systems(
            Startup,
            (configurar_escena, calcular_linea_de_tiempo).chain(),
        );
        app.update();

        let heroe = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 1));
        let enemigo = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));
        let soldado = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 2));

        // Golpe 1: 30 de daño (25 × 1.40 − 5); el enemigo sobrevive con 20 y el
        // héroe suma +10 XP por combatir.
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
            stats.vida_actual, 20,
            "50 − 30: los bonos de rasgo y altura se aplican sobre la escena real"
        );
        let xp = app.world().get::<Experiencia>(heroe).expect("XP del héroe");
        assert_eq!(xp.xp_actual, 10, "+10 XP por combatir");

        // Golpe 2: la vida llega a 0 → muerte → despawn y +50 XP de last-hit.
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
            xp.xp_actual, 60,
            "+50 XP del last-hit sobre los +10 del primer golpe"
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
    /// El golpe es real: el enemigo (18 de daño, Distancia) contra el héroe
    /// (Infantería Ligera, defensa 10) no tiene ventaja de rasgo —la Distancia no
    /// vence a la Infantería, al revés— ni de altura (Llanura 0 < Colina 1), así que
    /// hacen 18 − 10 = 8. Con la vida del héroe puesta a 5, un solo golpe lo abate.
    #[test]
    fn el_heroe_activo_muere_y_el_turno_pasa_al_enemigo() {
        let mut app = app_escena_con_combate();
        // Igual que en `main.rs`: la línea de tiempo se calcula en Startup detrás
        // del spawn de la escena, para que la purga tenga cola que limpiar.
        app.add_systems(
            Startup,
            (configurar_escena, calcular_linea_de_tiempo).chain(),
        );
        app.update();

        let heroe = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 1));
        let enemigo = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(1, 0));
        let soldado = entidad_unidad_en(&mut app, hex_grid::HexCoord::new(0, 2));

        // Herida previa: con 5 HP, el golpe de 8 del enemigo es letal.
        app.world_mut()
            .get_mut::<Estadisticas>(heroe)
            .expect("el héroe existe")
            .vida_actual = 5;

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

    /// Contrato de responsabilidad: la escena crea cámara y fichas, pero **no** toca
    /// la tesorería ni el tablero (eso es de `dibujar_tablero_inicial`, sistema
    /// hermano en la cadena de Startup).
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
}
