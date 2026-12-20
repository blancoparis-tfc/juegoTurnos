use crate::combat_system::{EventoUnidadEliminada, Experiencia, PerfilCombate, RasgoCombate};
use crate::environment_system::EntornoBatalla;
use crate::game_systems::{ColaIniciativa, Estadisticas, PosicionHex, PuntosAccion, Unidad};
use crate::hex_grid::HexCoord;
use crate::vfx_system::EventoTextoFlotante;
use bevy::prelude::*;

/// Coste estándar en Puntos de Acción para activar una habilidad especial (GDD 03 / paso 031).
const COSTE_PA_HABILIDAD: u32 = 2;

/// Sistema Update: ejecuta la habilidad especial de la unidad activa al pulsar la tecla [H]
/// (doc 031).
///
/// Cuatro puertas antes de gastar nada: `H` en el fotograma exacto (solo el jugador la pulsa),
/// cola no vacía, la activa existe y es humana (lectura fantasma-segura con `get()`) y tiene
/// **≥ 2 PA** — la única puerta que avisa, con un VFX naranja sobre la activa. El rasgo bifurca
/// el poder (GDD 03 §Habilidades especiales):
///
/// - **Distancia → Flecha Perforante**: el enemigo **vivo más cercano** dentro de
///   `calcular_rango_efectivo(rango_ataque)` (empate de cercanía: el de **menos vida**) recibe
///   `dano_base + 12` de daño **puro** — ignora defensa, terreno y armadura. No viaja por
///   `EventoAtaque`, así que nadie contraataca. Si la vida cae a ≤ 0, el sistema emite
///   `EventoUnidadEliminada` a mano (para que `gestionar_bajas` despawnee y
///   `limpiar_cola_iniciativa` purgue) y da **+50 XP** a la activa (golpe de gracia, GDD 03
///   §Experiencia); sin eso, un enemigo a 0 PV quedaría vivo en el tablero y bloquearía la
///   victoria, porque `verificar_fin_batalla` cuenta por componente, no por vida.
/// - **Infantería → Vendaje de Campo**: **+25 PV** con tope en `vida_maxima` a la propia activa
///   y a los aliados a distancia ≤ 1; un VFX verde por unidad que **recupera** algo (las que ya
///   están al tope no cuentan).
///
/// Registrado en la tupla núcleo de `Update` con `.before((gestionar_bajas,
/// limpiar_cola_iniciativa, procesar_subida_nivel))`: como puede producir muertes y XP, sus
/// consumidores deben verlos en el mismo fotograma.
pub fn procesar_habilidad_especial(
    teclado: Res<ButtonInput<KeyCode>>,
    cola: Res<ColaIniciativa>,
    entorno: Res<EntornoBatalla>,
    mut q_unidades: Query<
        (
            Entity,
            &PosicionHex,
            &mut Estadisticas,
            &mut PuntosAccion,
            &PerfilCombate,
        ),
        With<Unidad>,
    >,
    // XP de la activa: query aparte para el golpe de gracia, para no exigir `Experiencia`
    // a todas las unidades de la query principal.
    mut q_xp: Query<&mut Experiencia, With<Unidad>>,
    mut ev_vfx: MessageWriter<EventoTextoFlotante>,
    mut eventos_muerte: MessageWriter<EventoUnidadEliminada>,
) {
    // Puerta 1: solo el fotograma exacto en que se pulsa la tecla H.
    if !teclado.just_pressed(KeyCode::KeyH) {
        return;
    }

    // Puerta 2: sin cola no hay rol activo a quien servir.
    if cola.orden_unidades.is_empty() {
        return;
    }

    let entidad_activa = cola.orden_unidades[cola.indice_actual];

    // Puerta 3: la activa debe existir en el tablero (lectura fantasma-segura: una entidad
    // despawneada o incompleta hace fallar el `get()` y salimos limpiamente) y ser del jugador.
    let (pos_activa, pa_actuales, es_jugador, es_distancia, dano_base, rango_base) = {
        let Ok((_, pos, _, pa, perfil)) = q_unidades.get(entidad_activa) else {
            return;
        };
        (
            pos.0,
            pa.actuales,
            perfil.bando_jugador,
            perfil.rasgos.contains(&RasgoCombate::Distancia),
            perfil.dano_base,
            perfil.rango_ataque,
        )
    };

    if !es_jugador {
        return;
    }

    // Puerta 4: ≥ 2 PA. La única que avisa: mover o gastar el poder, decide el jugador.
    if pa_actuales < COSTE_PA_HABILIDAD {
        tracing::info!(
            "🚫 Necesitas {} PA para usar tu habilidad especial (tienes {} PA).",
            COSTE_PA_HABILIDAD,
            pa_actuales
        );
        ev_vfx.write(EventoTextoFlotante {
            coord: pos_activa,
            mensaje: "¡Sin PA suficientes!".to_string(),
            color: Color::srgb(0.95, 0.65, 0.2),
        });
        return;
    }

    //
    // Rama A: Distancia → Flecha Perforante
    //

    if es_distancia {
        let rango_efectivo = entorno.calcular_rango_efectivo(rango_base);

        // Enemigo vivo más cercano dentro del alcance efectivo; empate de cercanía, el de
        // menos vida (GDD 03:90). Se trackea (distancia, vida) y se comparan como tupla:
        // comparar solo la vida elegiría a un enemigo lejante débil sobre uno cercano fuerte.
        let mut objetivo_encontrado: Option<(Entity, HexCoord, u32, i32)> = None;

        for (ent, pos, stats, _, perfil) in q_unidades.iter() {
            if !perfil.bando_jugador && stats.vida_actual > 0 {
                let dist = pos_activa.distancia_a(&pos.0);
                if dist <= rango_efectivo {
                    let mejor = objetivo_encontrado
                        .map_or(true, |(_, _, dist_prev, vida_prev)| {
                            (dist, stats.vida_actual) < (dist_prev, vida_prev)
                        });
                    if mejor {
                        objetivo_encontrado = Some((ent, pos.0, dist, stats.vida_actual));
                    }
                }
            }
        }

        let Some((ent_objetivo, pos_obj, _, _)) = objetivo_encontrado else {
            tracing::info!(
                "🚫 Ningún enemigo a tiro para Flecha Perforante (rango efectivo: {}).",
                rango_efectivo
            );
            ev_vfx.write(EventoTextoFlotante {
                coord: pos_activa,
                mensaje: "Sin objetivo a tiro".to_string(),
                color: Color::srgb(0.95, 0.65, 0.2),
            });
            return;
        };

        // Descontamos los 2 PA de la unidad activa.
        if let Ok((_, _, _, mut pa, _)) = q_unidades.get_mut(entidad_activa) {
            pa.actuales -= COSTE_PA_HABILIDAD;
        }

        // Daño puro perforante (ignora defensa y terreno).
        let dano_perforante = dano_base + 12;
        let mut objetivo_muerto = false;
        if let Ok((_, _, mut stats_obj, _, _)) = q_unidades.get_mut(ent_objetivo) {
            stats_obj.vida_actual = (stats_obj.vida_actual - dano_perforante).max(0);
            objetivo_muerto = stats_obj.vida_actual <= 0;
        }

        tracing::info!(
            "🏹⚡ ¡FLECHA PERFORANTE! Inflige {} de daño puro en {:?}.",
            dano_perforante,
            pos_obj
        );

        ev_vfx.write(EventoTextoFlotante {
            coord: pos_obj,
            mensaje: format!("-{} ¡PERFORANTE!", dano_perforante),
            color: Color::srgb(0.2, 0.9, 1.0), // Cian eléctrico
        });

        // Muerte sin pasar por `EventoAtaque`: la habilidad escribe la vida en directo, así
        // que el pipeline de muerte hay que dispararlo a mano. Sin el mensaje, el enemigo a
        // 0 PV no se despawnea (`gestionar_bajas`), no se purga de la cola
        // (`limpiar_cola_iniciativa`) y bloquea la victoria (`verificar_fin_batalla`).
        if objetivo_muerto {
            if let Ok(mut xp) = q_xp.get_mut(entidad_activa) {
                xp.xp_actual += 50; // Golpe de gracia (GDD 03 §Experiencia)
                tracing::info!("⭐ ¡Enemigo eliminado! +50 XP para la unidad activa.");
            }
            eventos_muerte.write(EventoUnidadEliminada {
                victima: ent_objetivo,
                asesino: entidad_activa,
            });
        }
    }
    //
    // Rama B: Infantería → Vendaje de Campo en área
    //
    else {
        // Descontamos los 2 PA de la unidad activa.
        if let Ok((_, _, _, mut pa, _)) = q_unidades.get_mut(entidad_activa) {
            pa.actuales -= COSTE_PA_HABILIDAD;
        }

        let curacion = 25;
        let mut aliados_curados = 0;

        // Curamos a la propia unidad (distancia 0) y a cualquier aliado a distancia ≤ 1, con
        // tope en la vida máxima; solo las que recuperan algo emiten VFX.
        for (_, pos, mut stats, _, perfil) in q_unidades.iter_mut() {
            if perfil.bando_jugador && pos_activa.distancia_a(&pos.0) <= 1 {
                let vida_antes = stats.vida_actual;
                stats.vida_actual = (stats.vida_actual + curacion).min(stats.vida_maxima);
                let recuperado = stats.vida_actual - vida_antes;
                if recuperado > 0 {
                    aliados_curados += 1;
                    ev_vfx.write(EventoTextoFlotante {
                        coord: pos.0,
                        mensaje: format!("+{} PV", recuperado),
                        color: Color::srgb(0.25, 0.95, 0.45), // Verde curación
                    });
                }
            }
        }

        tracing::info!(
            "⚕️🛡️ ¡VENDAJE DE CAMPO! {} unidad(es) aliada(s) restauraron hasta +{} PV.",
            aliados_curados,
            curacion
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::battle_end_system::EstadoPartida;
    use crate::combat_system::gestionar_bajas;
    use crate::game_systems::{EventoFinRondaGlobal, limpiar_cola_iniciativa};
    use bevy::MinimalPlugins;
    use bevy::state::app::StatesPlugin;

    // ------------------------------------------------------------------
    // Andamiaje
    // ------------------------------------------------------------------

    /// Espía de `EventoUnidadEliminada`: guarda los mensajes de muerte completos (el evento
    /// deriva `Clone`) para afirmar sobre víctima y asesino, no solo sobre la cantidad.
    #[derive(Resource, Default)]
    struct MuertesCapturadas {
        eventos: Vec<EventoUnidadEliminada>,
    }

    fn contador_muertes(
        mut espia: ResMut<MuertesCapturadas>,
        mut lector: MessageReader<EventoUnidadEliminada>,
    ) {
        for evento in lector.read() {
            espia.eventos.push(evento.clone());
        }
    }

    /// Espía de `EventoTextoFlotante` (mismo patrón que la batería de `combat_system`):
    /// captura mensaje, hex y color de cada aviso para afirmar sobre su contenido.
    #[derive(Resource, Default)]
    struct FlotantesDetectadas {
        captados: Vec<(String, HexCoord, Color)>,
    }

    fn contador_flotantes(
        mut espia: ResMut<FlotantesDetectadas>,
        mut lector: MessageReader<EventoTextoFlotante>,
    ) {
        for evento in lector.read() {
            espia.captados.push((evento.mensaje.clone(), evento.coord, evento.color));
        }
    }

    /// Ficha de prueba configurable. Default: infantería aliada (rama Vendaje), vida plena
    /// 100/100, 2/2 PA, daño 25 y rango 1. Los tests que necesiten otra cosa sobrescriben
    /// campos con la sintaxis de actualización de estructuras.
    struct Ficha {
        bando_jugador: bool,
        rasgo: RasgoCombate,
        vida_actual: i32,
        vida_maxima: i32,
        pa_actuales: u32,
        dano_base: i32,
        rango_ataque: u32,
    }

    impl Default for Ficha {
        fn default() -> Self {
            Self {
                bando_jugador: true,
                rasgo: RasgoCombate::InfanteriaLigera,
                vida_actual: 100,
                vida_maxima: 100,
                pa_actuales: 2,
                dano_base: 25,
                rango_ataque: 1,
            }
        }
    }

    /// Spawnea un combatiente con todos los componentes que leen el sistema y el pipeline de
    /// muerte: `Unidad`, `PosicionHex`, `Estadisticas`, `PuntosAccion`, `PerfilCombate` y
    /// `Experiencia`. La defensa base queda fija en 5 (la Flecha la ignora de todos modos).
    fn spawn_ficha(app: &mut App, coord: HexCoord, ficha: Ficha) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                PosicionHex(coord),
                Estadisticas {
                    vida_actual: ficha.vida_actual,
                    vida_maxima: ficha.vida_maxima,
                    velocidad: 10,
                },
                PuntosAccion {
                    actuales: ficha.pa_actuales,
                    maximos: 2,
                },
                PerfilCombate {
                    dano_base: ficha.dano_base,
                    defensa_base: 5,
                    rango_ataque: ficha.rango_ataque,
                    rasgos: vec![ficha.rasgo],
                    bando_jugador: ficha.bando_jugador,
                },
                Experiencia::default(),
            ))
            .id()
    }

    /// App base: estados, los recursos que lee el sistema, los dos mensajes que escribe y los
    /// dos espías. No añade sistemas — cada variante los cablea a su medida.
    fn app_base_skill() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin));
        app.init_state::<EstadoPartida>()
            .add_message::<EventoUnidadEliminada>()
            .add_message::<EventoTextoFlotante>()
            .insert_resource(ButtonInput::<KeyCode>::default())
            .insert_resource(EntornoBatalla::default())
            .init_resource::<ColaIniciativa>()
            .init_resource::<FlotantesDetectadas>()
            .init_resource::<MuertesCapturadas>();
        app
    }

    /// App con la habilidad y sus espías: espejo del `main.rs` (la habilidad corre bajo
    /// `run_if(EnCombate)` y los espías la leen después, en el mismo fotograma).
    fn app_skill() -> App {
        let mut app = app_base_skill();
        app.add_systems(
            Update,
            (
                procesar_habilidad_especial.run_if(in_state(EstadoPartida::EnCombate)),
                contador_flotantes.after(procesar_habilidad_especial),
                contador_muertes.after(procesar_habilidad_especial),
            ),
        );
        app
    }

    /// App del test de integración de la muerte: habilidad → limpieza de cola → bajas,
    /// encadenadas en el mismo fotograma (espejo del `.before` del `main.rs`). Añade el
    /// mensaje de fin de ronda que `limpiar_cola_iniciativa` escribe al purgar a la última.
    fn app_integracion_muerte() -> App {
        let mut app = app_base_skill();
        app.add_message::<EventoFinRondaGlobal>()
            .add_systems(
                Update,
                (
                    procesar_habilidad_especial,
                    limpiar_cola_iniciativa,
                    gestionar_bajas,
                )
                    .chain()
                    .run_if(in_state(EstadoPartida::EnCombate)),
            );
        app
    }

    /// Simula la pulsación de la tecla H sobre el `ButtonInput` del mundo (sin ventana no hay
    /// teclado real: mismo patrón que `game_systems::tests` y `battle_end_system::tests`).
    fn pulsar_h(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyH);
    }

    fn pa_de(app: &App, ent: Entity) -> u32 {
        app.world().get::<PuntosAccion>(ent).unwrap().actuales
    }

    fn vida_de(app: &App, ent: Entity) -> i32 {
        app.world().get::<Estadisticas>(ent).unwrap().vida_actual
    }

    // ------------------------------------------------------------------
    // Bloque 1 — puertas y activación
    // ------------------------------------------------------------------

    /// La H actúa **una sola vez por pulsación**: tras el primer fotograma, el motor real
    /// limpia `just_pressed`; en un entorno headless nada lo hace, así que se simula ese
    /// limpieza con `clear_just_pressed` para probar que la habilidad no se repite.
    #[test]
    fn la_h_pulsada_se_ejecuta_un_solo_fotograma() {
        let mut app = app_skill();
        // Infantería aliada dañada: el Vendaje la cura y emite exactamente un VFX verde.
        let heroe = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                vida_actual: 55,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![heroe];

        pulsar_h(&mut app);
        app.update(); // Fotograma 1: activa (cura 55 → 80 y emite 1 VFX).

        // El motor real limpia el estado «just pressed» cada fotograma; aquí se simula para
        // demostrar que, sin pulsación nueva, el segundo fotograma no vuelve a activar.
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .clear_just_pressed(KeyCode::KeyH);
        app.update(); // Fotograma 2: la tecla ya no está «justo pulsada» → nada.

        assert_eq!(
            app.world().resource::<FlotantesDetectadas>().captados.len(),
            1,
            "el Vendaje dispara una sola vez por pulsación: un único VFX"
        );
        assert_eq!(
            vida_de(&app, heroe),
            80,
            "la curación se aplicó justo una vez (55 + 25)"
        );
    }

    /// Sin cola no hay rol activo: la H no hace nada ni rompe (puerta 2).
    #[test]
    fn cola_vacia_h_no_ejecuta_nada() {
        let mut app = app_skill();
        let heroe = spawn_ficha(&mut app, HexCoord::new(0, 0), Ficha::default());
        // La cola queda vacía (default): nadie tiene el turno.

        pulsar_h(&mut app);
        app.update();

        assert_eq!(
            app.world().resource::<FlotantesDetectadas>().captados.len(),
            0,
            "sin activa no hay VFX"
        );
        assert_eq!(pa_de(&app, heroe), 2, "los PA quedan intactos");
    }

    /// La activa fantasma (una entidad en la cola que la query no resuelve —despawneada o sin
    /// componentes de combate—) no rompe el sistema: el `get()` falla y se sale limpio
    /// (mismo patrón fantasma-seguro del panel de ficha).
    #[test]
    fn la_activa_fantasma_no_rompe() {
        let mut app = app_skill();
        // Entidad con el marcador `Unidad` pero sin los componentes de la query.
        let fantasma = app.world_mut().spawn(Unidad).id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![fantasma];

        pulsar_h(&mut app);
        app.update(); // No debe paniquear.

        assert_eq!(
            app.world().resource::<FlotantesDetectadas>().captados.len(),
            0,
            "la activa fantasma no genera ningún efecto"
        );
    }

    /// La H es del jugador humano: una unidad enemiga activa no la ejecuta (puerta 3).
    #[test]
    fn la_unidad_enemiga_activa_no_ejecuta_h() {
        let mut app = app_skill();
        let orco = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                bando_jugador: false,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![orco];

        pulsar_h(&mut app);
        app.update();

        assert_eq!(
            app.world().resource::<FlotantesDetectadas>().captados.len(),
            0,
            "la H de una unidad enemiga no hace nada"
        );
        assert_eq!(pa_de(&app, orco), 2, "los PA del orco quedan intactos");
    }

    /// Con menos de 2 PA la habilidad se anula: aviso naranja sobre la activa y **ningún** PA
    /// gastado ni efecto (puerta 4). Es el freno táctico: mover dos casillas deja 0 PA.
    #[test]
    fn con_menos_de_2_pa_avisa_y_no_gasta() {
        let mut app = app_skill();
        let heroe = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                vida_actual: 55,
                pa_actuales: 1,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![heroe];

        pulsar_h(&mut app);
        app.update();

        let captados = app.world().resource::<FlotantesDetectadas>();
        assert_eq!(captados.captados.len(), 1, "un único aviso naranja");
        assert_eq!(captados.captados[0].0, "¡Sin PA suficientes!");
        assert_eq!(captados.captados[0].1, HexCoord::new(0, 0), "sobre la activa");
        assert_eq!(pa_de(&app, heroe), 1, "el aviso no consume PA");
        assert_eq!(vida_de(&app, heroe), 55, "ni cura");
    }

    /// Fuera de `EnCombate` el tablero está congelado: la puerta `run_if` del `main.rs` impide
    /// que la H ejecute (mismo contrato que la tienda bajo `run_if(Victoria)`).
    #[test]
    fn fuera_de_en_combate_la_h_no_ejecuta() {
        let mut app = app_skill();
        let heroe = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                vida_actual: 55,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![heroe];

        // Se congela el tablero: se transiciona a Victoria y se aplica.
        app.world_mut()
            .resource_mut::<NextState<EstadoPartida>>()
            .set(EstadoPartida::Victoria);
        app.update();

        pulsar_h(&mut app);
        app.update();

        assert_eq!(
            app.world().resource::<FlotantesDetectadas>().captados.len(),
            0,
            "fuera de EnCombate la H está congelada"
        );
        assert_eq!(vida_de(&app, heroe), 55, "ni cura");
    }

    // ------------------------------------------------------------------
    // Bloque 2 — Flecha Perforante (rama Distancia)
    // ------------------------------------------------------------------

    /// La Flecha gasta 2 PA e inflige `dano_base + 12` de daño **puro**: la defensa del orco
    /// (5) se ignora por completo (con defensa haría 22; pura, 27).
    #[test]
    fn flecha_gasta_2_pa_y_hace_dano_puro_ignorando_defensa() {
        let mut app = app_skill();
        let arquero = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                rasgo: RasgoCombate::Distancia,
                dano_base: 15,
                rango_ataque: 2,
                ..Default::default()
            },
        );
        let orco = spawn_ficha(
            &mut app,
            HexCoord::new(1, 0),
            Ficha {
                bando_jugador: false,
                vida_actual: 50,
                vida_maxima: 50,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![arquero, orco];

        pulsar_h(&mut app);
        app.update();

        assert_eq!(pa_de(&app, arquero), 0, "la Flecha consume 2 PA");
        assert_eq!(
            vida_de(&app, orco),
            23,
            "daño puro 27 (50 − 27): la defensa 5 del orco se ignora"
        );
        let captados = app.world().resource::<FlotantesDetectadas>();
        assert!(
            captados
                .captados
                .iter()
                .any(|(mensaje, _, _)| mensaje == "-27 ¡PERFORANTE!"),
            "VFX cian con el daño puro sobre el objetivo"
        );
    }

    /// Selección de objetivo por **cercanía primero**: el enemigo a distancia 1 (con más vida)
    /// recibe la flecha, no el lejano a distancia 2 con menos vida. Este test fija la corrección
    /// del bug de la WIP, que comparaba solo la vida.
    #[test]
    fn flecha_elige_al_enemigo_mas_cercano() {
        let mut app = app_skill();
        let arquero = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                rasgo: RasgoCombate::Distancia,
                dano_base: 15,
                rango_ataque: 2,
                ..Default::default()
            },
        );
        let cercano = spawn_ficha(
            &mut app,
            HexCoord::new(1, 0),
            Ficha {
                bando_jugador: false,
                vida_actual: 40,
                vida_maxima: 50,
                ..Default::default()
            },
        );
        let lejano = spawn_ficha(
            &mut app,
            HexCoord::new(2, 0),
            Ficha {
                bando_jugador: false,
                vida_actual: 10,
                vida_maxima: 50,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![arquero, cercano, lejano];

        pulsar_h(&mut app);
        app.update();

        assert_eq!(
            vida_de(&app, cercano),
            13,
            "el enemigo a distancia 1 recibe la flecha (40 − 27)"
        );
        assert_eq!(vida_de(&app, lejano), 10, "el lejano queda intacto");
    }

    /// A distancia igual, el desempate es por **menos vida** (rematar, no abrir hueco): entre
    /// dos enemigos a distancia 1, golpea al de 30 PV, no al de 40.
    #[test]
    fn flecha_a_distancia_igual_prefiere_menos_vida() {
        let mut app = app_skill();
        let arquero = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                rasgo: RasgoCombate::Distancia,
                dano_base: 15,
                rango_ataque: 2,
                ..Default::default()
            },
        );
        let sanote = spawn_ficha(
            &mut app,
            HexCoord::new(1, 0),
            Ficha {
                bando_jugador: false,
                vida_actual: 40,
                vida_maxima: 50,
                ..Default::default()
            },
        );
        let debilucho = spawn_ficha(
            &mut app,
            HexCoord::new(0, 1),
            Ficha {
                bando_jugador: false,
                vida_actual: 30,
                vida_maxima: 50,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![arquero, sanote, debilucho];

        pulsar_h(&mut app);
        app.update();

        assert_eq!(
            vida_de(&app, debilucho),
            3,
            "a distancia igual, el de menos vida (30) es el golpeado (30 − 27)"
        );
        assert_eq!(vida_de(&app, sanote), 40, "el sanote queda intacto");
    }

    /// Sin enemigo a tiro la habilidad no se consume: aviso naranja sobre la activa y PA
    /// intactos (la puerta «sin objetivo» corta antes de gastar).
    #[test]
    fn flecha_sin_enemigo_a_tiro_avisa_y_no_gasta() {
        let mut app = app_skill();
        let arquero = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                rasgo: RasgoCombate::Distancia,
                dano_base: 15,
                rango_ataque: 2,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![arquero];

        pulsar_h(&mut app);
        app.update();

        assert_eq!(pa_de(&app, arquero), 2, "sin objetivo la habilidad no se consume");
        let captados = app.world().resource::<FlotantesDetectadas>();
        assert_eq!(captados.captados.len(), 1, "un único aviso");
        assert_eq!(captados.captados[0].0, "Sin objetivo a tiro");
    }

    /// La Flecha letal dispara el pipeline de muerte a mano: vida a 0, **+50 XP** de golpe de
    /// gracia a la activa y un `EventoUnidadEliminada { victima, asesino }` en el correo.
    #[test]
    fn flecha_letal_emite_muerte_y_da_50_xp() {
        let mut app = app_skill();
        let arquero = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                rasgo: RasgoCombate::Distancia,
                dano_base: 15,
                rango_ataque: 2,
                ..Default::default()
            },
        );
        let orco = spawn_ficha(
            &mut app,
            HexCoord::new(1, 0),
            Ficha {
                bando_jugador: false,
                vida_actual: 20,
                vida_maxima: 50,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![arquero, orco];

        pulsar_h(&mut app);
        app.update();

        assert_eq!(vida_de(&app, orco), 0, "los 27 puros rematan al orco de 20 PV");
        let xp = app.world().get::<Experiencia>(arquero).unwrap();
        assert_eq!(xp.xp_actual, 50, "+50 XP de golpe de gracia a la activa");
        let muertes = app.world().resource::<MuertesCapturadas>();
        assert_eq!(muertes.eventos.len(), 1, "un único mensaje de muerte");
        assert_eq!(muertes.eventos[0].victima, orco);
        assert_eq!(muertes.eventos[0].asesino, arquero);
    }

    /// Integración de la muerte: con la habilidad encadenada antes que la limpieza de cola y
    /// las bajas (como en el `main.rs`), el orco abatido **despawnea** y sale de la cola en el
    /// mismo fotograma — sin zombis de 0 PV que bloqueen la victoria.
    #[test]
    fn flecha_letal_despawna_y_purga_la_cola() {
        let mut app = app_integracion_muerte();
        let arquero = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                rasgo: RasgoCombate::Distancia,
                dano_base: 15,
                rango_ataque: 2,
                ..Default::default()
            },
        );
        let orco = spawn_ficha(
            &mut app,
            HexCoord::new(1, 0),
            Ficha {
                bando_jugador: false,
                vida_actual: 20,
                vida_maxima: 50,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![arquero, orco];

        pulsar_h(&mut app);
        app.update(); // habilidad → limpiar_cola → gestionar_bajas, en el mismo frame.

        assert!(
            app.world().get_entity(orco).is_err(),
            "gestionar_bajas despawneó al orco"
        );
        let cola = app.world().resource::<ColaIniciativa>();
        assert!(
            !cola.orden_unidades.contains(&orco),
            "limpiar_cola_iniciativa purgó al orco de la cola"
        );
        assert_eq!(
            cola.orden_unidades,
            vec![arquero],
            "la cola queda solo con la unidad activa"
        );
    }

    // ------------------------------------------------------------------
    // Bloque 3 — Vendaje de Campo (rama Infantería)
    // ------------------------------------------------------------------

    /// El Vendaje cura a la propia activa y a los aliados adyacentes (distancia ≤ 1) con tope
    /// en la vida máxima: héroe 55/100 → 80, soldado 40/60 → 60 (topado), dos VFX verdes.
    #[test]
    fn vendaje_cura_a_si_misma_y_a_adyacentes_con_tope() {
        let mut app = app_skill();
        let heroe = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                vida_actual: 55,
                vida_maxima: 100,
                ..Default::default()
            },
        );
        let soldado = spawn_ficha(
            &mut app,
            HexCoord::new(1, 0),
            Ficha {
                vida_actual: 40,
                vida_maxima: 60,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![heroe, soldado];

        pulsar_h(&mut app);
        app.update();

        assert_eq!(pa_de(&app, heroe), 0, "el Vendaje consume 2 PA");
        assert_eq!(vida_de(&app, heroe), 80, "héroe 55 + 25 = 80");
        assert_eq!(
            vida_de(&app, soldado),
            60,
            "soldado 40 + 25 topado en su vida máxima (60)"
        );
        let mut mensajes: Vec<String> = app
            .world()
            .resource::<FlotantesDetectadas>()
            .captados
            .iter()
            .map(|(mensaje, _, _)| mensaje.clone())
            .collect();
        mensajes.sort();
        assert_eq!(
            mensajes,
            vec!["+20 PV".to_string(), "+25 PV".to_string()],
            "un VFX por unidad curada, con lo que cada una recuperó de verdad"
        );
    }

    /// El Vendaje respeta bando, tope y radio: no cura al enemigo adyacente, no «cura» a quien
    /// ya está al tope (sin VFX fantasma) ni al aliado a distancia 2 (fuera del anillo). La
    /// habilidad se consume aunque nadie recupere nada.
    #[test]
    fn vendaje_respeta_bando_tope_y_distancia() {
        let mut app = app_skill();
        let heroe = spawn_ficha(
            &mut app,
            HexCoord::new(0, 0),
            Ficha {
                vida_actual: 100,
                vida_maxima: 100,
                ..Default::default()
            },
        );
        let enemigo = spawn_ficha(
            &mut app,
            HexCoord::new(1, 0),
            Ficha {
                bando_jugador: false,
                vida_actual: 30,
                vida_maxima: 50,
                ..Default::default()
            },
        );
        let lejano = spawn_ficha(
            &mut app,
            HexCoord::new(2, 0),
            Ficha {
                vida_actual: 30,
                vida_maxima: 50,
                ..Default::default()
            },
        );
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![heroe, enemigo, lejano];

        pulsar_h(&mut app);
        app.update();

        assert_eq!(vida_de(&app, heroe), 100, "la activa al tope no recupera nada");
        assert_eq!(vida_de(&app, enemigo), 30, "el Vendaje no cura al enemigo");
        assert_eq!(vida_de(&app, lejano), 30, "ni al aliado a distancia 2");
        assert_eq!(
            app.world().resource::<FlotantesDetectadas>().captados.len(),
            0,
            "nadie recupera: ningún VFX"
        );
        assert_eq!(pa_de(&app, heroe), 0, "la habilidad se consume aunque nadie cure");
    }
}