use crate::combat_system::{Experiencia, PerfilCombate};
use crate::environment_system::EntornoBatalla;
use crate::game_systems::{ColaIniciativa, Estadisticas, PuntosAccion, TesoreriaJugador, Unidad};
use bevy::prelude::*;

//
// 1. Componentes marcadores de UI
//

#[derive(Component)]
pub struct TextoInfoEntorno;

#[derive(Component)]
pub struct TextoInfoUnidad;

//
// 2. Sistema de Startup: construir el HUD
//

/// Crea los paneles visuales y textos iniciales en pantalla.
pub fn configurar_hud_tactico(mut commands: Commands) {
    // Contenedor raíz que ocupa toda la ventana
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween, // Empuja un panel arriba y otro abajo
            padding: UiRect::all(Val::Px(16.0)),
            ..default()
        })
        .with_children(|parent| {
            //
            // PANEL SUPERIOR: tesorería, ronda, momento y clima
            //
            parent
                .spawn((
                    Node {
                        padding: UiRect::axes(Val::Px(16.0), Val::Px(10.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        align_self: AlignSelf::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.10, 0.14, 0.85)),
                ))
                .with_children(|panel_sup| {
                    panel_sup.spawn((
                        TextoInfoEntorno,
                        Text::new("Cargando entorno..."),
                        TextFont {
                            font_size: FontSize::Px(18.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.95, 0.85, 0.45)),
                    ));
                });
            // PANEL INFERIOR IZQUIERDO: ficha de la unidad activa
            parent
                .spawn((
                    Node {
                        padding: UiRect::all(Val::Px(14.0)),
                        border_radius: BorderRadius::all(Val::Px(8.0)),
                        align_self: AlignSelf::FlexStart,
                        max_width: Val::Px(420.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.08, 0.10, 0.14, 0.88)),
                ))
                .with_children(|panel_inf| {
                    panel_inf.spawn((
                        TextoInfoUnidad,
                        Text::new("Esperando turno..."),
                        TextFont {
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(Color::WHITE),
                    ));
                });
        });
}

//
// 3. Sistema de Update: refrescar los datos en vivo
//

/// Actualiza los textos del HUD cuando cambian los recursos o el estado de las unidades.
pub fn actualizar_hud_tactico(
    mut q_texto_entorno: Query<&mut Text, (With<TextoInfoEntorno>, Without<TextoInfoUnidad>)>,
    mut q_texto_unidad: Query<&mut Text, (With<TextoInfoUnidad>, Without<TextoInfoEntorno>)>,
    tesoreria: Res<TesoreriaJugador>,
    entorno: Res<EntornoBatalla>,
    cola: Res<ColaIniciativa>,
    q_unidades: Query<(&Estadisticas, &PuntosAccion, &PerfilCombate, &Experiencia), With<Unidad>>,
) {
    // 1. Actualizamos la barra superior (oro, ronda, día/noche y clima)
    if tesoreria.is_changed() || entorno.is_changed() {
        if let Ok(mut texto_entorno) = q_texto_entorno.single_mut() {
            texto_entorno.0 = format!(
                "Oro: {}  |  Ronda: {}  |  Momento: {:?}  |  Clima: {:?}  |  [Espacio] Fin Turno  [F5] Guardar",
                tesoreria.dinero, entorno.ronda_actual, entorno.momento, entorno.clima
            );
        }
    }

    // 2. Actualizamos el panel inferior con la unidad que tiene el turno
    if cola.orden_unidades.is_empty() {
        return;
    }

    let entidad_activa = cola.orden_unidades[cola.indice_actual];
    if let Ok((stats, pa, perfil, xp)) = q_unidades.get(entidad_activa) {
        if let Ok(mut texto_unidad) = q_texto_unidad.single_mut() {
            let bando = if perfil.bando_jugador {
                "ALIADO"
            } else {
                "ENEMIGO"
            };
            let umbral_xp = xp.xp_para_siguiente_nivel();

            texto_unidad.0 = format!(
                "TURNO ACTIVO ({})\n\
                Nivel: {} ({}/{} XP)\n\
                Vida (PV): {}/{}  |  PA: {}/{}\n\
                Ataque: {}  |  Defensa: {}  |  Alcance: {}\n\
                Rasgos: {:?}",
                bando,
                xp.nivel,
                xp.xp_actual,
                umbral_xp,
                stats.vida_actual,
                stats.vida_maxima,
                pa.actuales,
                pa.maximos,
                perfil.dano_base,
                perfil.defensa_base,
                perfil.rango_ataque,
                perfil.rasgos
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat_system::RasgoCombate;
    use crate::environment_system::{ClimaActual, MomentoDia};
    use bevy::color::prelude::Alpha;
    use bevy::MinimalPlugins;

    /// App aislada con el HUD montado: los 3 recursos que lee y la cadena real
    /// de registro (`MinimalPlugins` basta: los sistemas solo tocan componentes
    /// de datos, no hay render que simular).
    fn app_hud() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<TesoreriaJugador>()
            .init_resource::<EntornoBatalla>()
            .init_resource::<ColaIniciativa>()
            .add_systems(Startup, configurar_hud_tactico)
            .add_systems(Update, actualizar_hud_tactico);
        app
    }

    /// Unidad con el bundle que lee la query de la ficha (sin `PosicionHex`:
    /// el HUD no mira el tablero, solo la cola y los componentes).
    fn unidad_en(app: &mut App, bando_jugador: bool) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual: 40,
                    vida_maxima: 50,
                    velocidad: 5,
                },
                PuntosAccion {
                    actuales: 1,
                    maximos: 2,
                },
                PerfilCombate {
                    dano_base: 25,
                    defensa_base: 10,
                    rango_ataque: 1,
                    rasgos: vec![RasgoCombate::InfanteriaLigera],
                    bando_jugador,
                },
                Experiencia {
                    xp_actual: 50,
                    nivel: 1,
                },
            ))
            .id()
    }

    /// Texto de la barra superior (marcador de entorno).
    fn texto_entorno(app: &mut App) -> String {
        let mundo = app.world_mut();
        mundo
            .query_filtered::<&Text, With<TextoInfoEntorno>>()
            .single(mundo)
            .unwrap()
            .0
            .clone()
    }

    /// Texto del panel de unidad (marcador de unidad).
    fn texto_unidad(app: &mut App) -> String {
        let mundo = app.world_mut();
        mundo
            .query_filtered::<&Text, With<TextoInfoUnidad>>()
            .single(mundo)
            .unwrap()
            .0
            .clone()
    }

    //
    // Bloque 1: construcción del HUD
    //

    /// Solo el Startup (sin recursos que refrescar): el HUD nace con su
    /// estructura y los textos placeholder del doc 019. Ojo con Bevy 0.20:
    /// `Text` arrastra `Node` por require y `Node` arrastra `BackgroundColor`,
    /// así que los cinco nodos del HUD (raíz + 2 paneles + 2 textos) son
    /// entidades con `Node`, y solo los dos paneles llevan fondo opaco.
    #[test]
    fn el_hud_crea_los_dos_paneles_con_sus_textos_iniciales() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_systems(Startup, configurar_hud_tactico);
        app.update();

        let mundo = app.world();
        let entidades: Vec<_> = mundo.iter_entities().collect();
        assert_eq!(
            entidades.iter().filter(|e| e.contains::<Node>()).count(),
            5,
            "raíz + 2 paneles + 2 textos (Text exige Node en Bevy 0.20)"
        );
        let paneles = entidades
            .iter()
            .filter(|e| {
                e.contains::<Node>()
                    && !e.contains::<Text>()
                    && e.get::<BackgroundColor>()
                        .is_some_and(|bg| bg.0.alpha() > 0.5)
            })
            .count();
        assert_eq!(paneles, 2, "los dos paneles con fondo opaco");
        assert_eq!(
            entidades
                .iter()
                .filter(|e| e.contains::<TextoInfoEntorno>())
                .count(),
            1
        );
        assert_eq!(
            entidades
                .iter()
                .filter(|e| e.contains::<TextoInfoUnidad>())
                .count(),
            1
        );
        assert_eq!(texto_entorno(&mut app), "Cargando entorno...");
        assert_eq!(texto_unidad(&mut app), "Esperando turno...");
    }

    //
    // Bloque 2: actualización en vivo
    //

    #[test]
    fn la_barra_superior_refleja_oro_ronda_momento_y_clima() {
        let mut app = app_hud();
        {
            app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 120;
            let mut entorno = app.world_mut().resource_mut::<EntornoBatalla>();
            entorno.ronda_actual = 3;
            entorno.momento = MomentoDia::Noche;
            entorno.clima = ClimaActual::Lluvia;
        }
        app.update();
        assert_eq!(
            texto_entorno(&mut app),
            "Oro: 120  |  Ronda: 3  |  Momento: Noche  |  Clima: Lluvia  |  [Espacio] Fin Turno  [F5] Guardar"
        );
    }

    /// El gating `is_changed()` es contrato: si solo cambia algo ajeno a los
    /// recursos de la barra (la vida de una unidad), el texto superior no se
    /// toca — se refresca en el fotograma del cambio, no en cada frame.
    #[test]
    fn sin_cambios_en_tesoreria_ni_entorno_el_texto_no_se_refresca() {
        let mut app = app_hud();
        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 120;
        app.update();
        let antes = texto_entorno(&mut app);

        let activa = unidad_en(&mut app, true);
        app.world_mut()
            .entity_mut(activa)
            .get_mut::<Estadisticas>()
            .unwrap()
            .vida_actual = 17;
        app.update();
        assert_eq!(
            texto_entorno(&mut app),
            antes,
            "la barra solo se refresca con cambios en sus recursos"
        );
    }

    #[test]
    fn al_cambiar_el_oro_la_barra_superior_se_refresca() {
        let mut app = app_hud();
        app.update(); // primera pasada: nace con el oro por defecto (0)
        assert!(texto_entorno(&mut app).starts_with("Oro: 0"));

        app.world_mut().resource_mut::<TesoreriaJugador>().dinero = 45;
        app.update();
        assert!(texto_entorno(&mut app).starts_with("Oro: 45"));
    }

    #[test]
    fn el_panel_de_unidad_muestra_la_ficha_completa_de_la_unidad_activa() {
        let mut app = app_hud();
        let activa = unidad_en(&mut app, true);
        app.world_mut().resource_mut::<ColaIniciativa>().orden_unidades = vec![activa];
        app.update();
        assert_eq!(
            texto_unidad(&mut app),
            "TURNO ACTIVO (ALIADO)\n\
             Nivel: 1 (50/200 XP)\n\
             Vida (PV): 40/50  |  PA: 1/2\n\
             Ataque: 25  |  Defensa: 10  |  Alcance: 1\n\
             Rasgos: [InfanteriaLigera]"
        );
    }

    #[test]
    fn la_unidad_enemiga_se_muestra_como_enemigo() {
        let mut app = app_hud();
        let enemiga = unidad_en(&mut app, false);
        app.world_mut().resource_mut::<ColaIniciativa>().orden_unidades = vec![enemiga];
        app.update();
        assert!(texto_unidad(&mut app).starts_with("TURNO ACTIVO (ENEMIGO)"));
    }

    #[test]
    fn cola_vacia_el_panel_de_unidad_no_se_toca() {
        let mut app = app_hud();
        unidad_en(&mut app, true); // hay unidad, pero nadie la tiene en turno
        app.update();
        assert_eq!(texto_unidad(&mut app), "Esperando turno...");
    }

    /// La entidad activa puede ser un fantasma (despawnada o sin ficha): la
    /// query no la encuentra y el sistema sale sin pánico, dejando el texto
    /// placeholder.
    #[test]
    fn la_entidad_activa_invalida_no_rompe_el_panel() {
        let mut app = app_hud();
        let fantasma = app.world_mut().spawn_empty().id();
        app.world_mut().resource_mut::<ColaIniciativa>().orden_unidades = vec![fantasma];
        app.update();
        assert_eq!(texto_unidad(&mut app), "Esperando turno...");
    }
}