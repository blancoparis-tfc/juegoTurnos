use crate::hex_grid::HexCoord;
use crate::render_system::RADIO_HEXAGONO;
use bevy::prelude::*;

//
// 1. Evento y componente de animacion
//

/// Evento que cualquier sistema puede enviar para mostrar un aviso flotante en un hexágono
#[derive(Message, Debug)]
pub struct EventoTextoFlotante {
    pub coord: HexCoord,
    pub mensaje: String,
    pub color: Color,
}

///  Componente que controla la subida vertica y la duración del texto en pantalla

#[derive(Component)]
pub struct TextoFlotanteAnimado {
    pub temporizador: Timer,
    pub velocidad_subida: f32,
}

//
// 2. Sistema generador de texto flotantes
//

/// Escucha los eventos de texto flotante e instancia entidades Text2d sobre el mapa
pub fn generar_textos_flotantes(
    mut commands: Commands,
    mut ev_texto: MessageReader<EventoTextoFlotante>,
) {
    for evento in ev_texto.read() {
        let pixel = evento.coord.a_pixel(RADIO_HEXAGONO);

        commands.spawn((
            TextoFlotanteAnimado {
                temporizador: Timer::from_seconds(1.1, TimerMode::Once),
                velocidad_subida: 45.0, // Pixeles por segundo hacia  arriba
            },
            Text2d::new(evento.mensaje.clone()),
            TextFont {
                font_size: FontSize::Px(20.0),
                ..default()
            },
            TextColor(evento.color),
            // Aparece ligerament por encima del centro de la ficha en la capa Z = 20
            Transform::from_xyz(pixel.x, pixel.y + 18.0, 20.0),
        ));
    }
}

//
// 3. Sistema de animación y limpieza
//

/// Mueve cada texto hacia arriba, lo desvanece y lo elimina al terminar su tiempo
pub fn animar_textos_flotantes(
    mut commands: Commands,
    time: Res<Time>,
    mut query: Query<(
        Entity,
        &mut TextoFlotanteAnimado,
        &mut Transform,
        &mut TextColor,
    )>,
) {
    for (entidad, mut anim, mut transform, mut text_color) in query.iter_mut() {
        anim.temporizador.tick(time.delta());

        // Desplazamiento vertical suave
        transform.translation.y += anim.velocidad_subida * time.delta_secs();

        // Calculamos la opacidad restante (de 1.0 a 0.0)
        let progreso = anim.temporizador.fraction();
        let alfa = (1.0 - progreso).clamp(0.0, 1.0);
        text_color.0 = text_color.0.with_alpha(alfa);

        // Cuando cumple su ciclo, eliminamos la entidad para liberar memoria
        if anim.temporizador.just_finished() {
            commands.entity(entidad).despawn();
        }
    }
}

// ============================================================================
//
// Batería de tests de los textos flotantes (doc 025): generación desde eventos
// y ciclo de vida de la animación. Como en el resto del repo, la App se monta
// a mano con `MinimalPlugins` (nunca `DefaultPlugins` — abriría ventana y
// audio) y el tiempo se falsea con `TimeUpdateStrategy::ManualDuration`
// (`bevy_time` 0.20.1: `real_time.update_with_duration`, y el `Time` pelado
// refleja al virtual): un `app.update()` = 1/60 s tras un frame de calentamiento
// (el primer `update_with_duration` solo fija el instante de arranque y deja
// `delta` a 0, como el propio `bevy_time` documenta en `real.rs`). Así la
// subida (45 px/s) y el desvanecido (alfa = 1 − fracción) son magnitudes
// deterministas y el despawn del temporizador de 1.1 s es reproducible.
//
// Los dos sistemas se registran en una tupla suelta de `Update` (espejo de
// `main.rs`): los `Commands` se aplican al cierre del schedule, así que un texto
// spawnado por un evento le es visible a `animar_textos_flotantes` desde el
// fotograma siguiente — el test de integración contabiliza ese fotograma de
// retardo en lugar de pelearse con él.
//
// No hacen falta espías ni gatillos con recurso: el estado observable son las
// propias entidades (`TextoFlotanteAnimado`, `Text2d`, `Transform`,
// `TextColor`) y los eventos se encojen con `write_message` directo (mismo
// patrón que la batería de `environment_system`).
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::MinimalPlugins;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    // ---- Andamiaje de test ---------------------------------------------------

    /// Paso falseado: un `app.update()` = 1/60 s.
    const PASO: f32 = 1.0 / 60.0;

    /// App con los dos sistemas del doc 025 montados, el canal del evento y el
    /// tiempo falseado. Incluye el frame de calentamiento: desde el segundo,
    /// cada `app.update()` consume exactamente PASO.
    fn app_vfx() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<EventoTextoFlotante>()
            .add_systems(Update, (generar_textos_flotantes, animar_textos_flotantes))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                PASO,
            )));
        app.update(); // calentamiento: el primer `update_with_duration` deja `delta` a 0
        app
    }

    /// Gatillo: encola un `EventoTextoFlotante` en el correo; el próximo
    /// `app.update()` lo consume `generar_textos_flotantes`.
    fn enviar_texto(app: &mut App, coord: HexCoord, mensaje: &str, color: Color) {
        app.world_mut().write_message(EventoTextoFlotante {
            coord,
            mensaje: mensaje.to_string(),
            color,
        });
    }

    /// Entidades que llevan el componente de animación (textos flotantes vivos
    /// en el mundo). Mismo patrón de lectura que los tests de `main.rs`.
    fn textos_vivos(app: &mut App) -> Vec<Entity> {
        let mut query = app
            .world_mut()
            .query_filtered::<Entity, With<TextoFlotanteAnimado>>();
        query.iter(app.world()).collect()
    }

    /// Texto de prueba spawnado a mano (los tests de animación no pasan por el
    /// generador: controlan velocidad y duración del temporizador).
    fn texto_manual(app: &mut App, velocidad: f32, duracion_s: f32) -> Entity {
        app.world_mut()
            .spawn((
                TextoFlotanteAnimado {
                    temporizador: Timer::from_seconds(duracion_s, TimerMode::Once),
                    velocidad_subida: velocidad,
                },
                TextColor(Color::srgba(1.0, 1.0, 1.0, 1.0)),
                Transform::from_xyz(0.0, 0.0, 20.0),
            ))
            .id()
    }

    /// La translación de la entidad `ent` (helper de lectura con `&App`).
    fn traduccion(app: &App, ent: Entity) -> Vec3 {
        app.world()
            .get::<Transform>(ent)
            .expect("la entidad del andamiaje")
            .translation
    }

    // ---- Bloque 1 — Generación (`generar_textos_flotantes`) ------------------

    /// Un evento nace como entidad `Text2d` sobre el hexágono pedido: mensaje y
    /// color del evento, fuente 20 px y `Transform` en el centro en píxel de la
    /// casilla, 18 px por encima (Z = 20, la capa de los avisos).
    #[test]
    fn un_evento_genera_un_texto_sobre_su_hexagono() {
        let mut app = app_vfx();
        let coord = HexCoord::new(1, 0);
        let pixel = coord.a_pixel(RADIO_HEXAGONO);
        let rojo = Color::srgb(0.9, 0.2, 0.2);
        enviar_texto(&mut app, coord, "-30", rojo);

        app.update();

        let textos = textos_vivos(&mut app);
        assert_eq!(
            textos.len(),
            1,
            "un evento genera exactamente un texto flotante"
        );
        let ent = textos[0];
        let mundo = app.world();
        assert_eq!(
            mundo.get::<Text2d>(ent).expect("Text2d").0,
            "-30",
            "el mensaje viaja del evento a la entidad"
        );
        assert_eq!(
            mundo.get::<TextColor>(ent).expect("TextColor").0,
            rojo,
            "el color del evento se respeta (el GDD 03 pide el −X en rojo)"
        );
        assert_eq!(
            mundo.get::<TextFont>(ent).expect("TextFont").font_size,
            FontSize::Px(20.0),
            "la fuente nace a 20 px (doc 025)"
        );
        let t = traduccion(&app, ent);
        assert!(
            (t.x - pixel.x).abs() < 1e-3
                && (t.y - (pixel.y + 18.0)).abs() < 1e-3
                && (t.z - 20.0).abs() < 1e-3,
            "el texto nace sobre el centro en píxel de (1,0), 18 px arriba y en la capa Z=20"
        );
    }

    /// Los números canónicos del GDD 03: el aviso vive **1.1 s** subiendo a
    /// **45 px/s**. Si alguien toca el `Timer::from_seconds` o la velocidad,
    /// este test salta y obliga a actualizar el GDD antes que el código.
    #[test]
    fn el_texto_nace_con_temporizador_1_1s_y_velocidad_45() {
        let mut app = app_vfx();
        enviar_texto(
            &mut app,
            HexCoord::new(0, 0),
            "−8",
            Color::srgb(0.9, 0.2, 0.2),
        );

        app.update();

        let ent = textos_vivos(&mut app)[0];
        let anim = app
            .world()
            .get::<TextoFlotanteAnimado>(ent)
            .expect("TextoFlotanteAnimado");
        assert_eq!(
            anim.temporizador.duration(),
            Duration::from_secs_f32(1.1),
            "el ciclo de vida del aviso es de 1.1 s (GDD 03)"
        );
        assert_eq!(
            anim.temporizador.mode(),
            TimerMode::Once,
            "el temporizador es de un solo disparo: al acabar, el texto se borra"
        );
        assert_eq!(
            anim.velocidad_subida, 45.0,
            "la subida es de 45 px/s (GDD 03)"
        );
    }

    /// El bucle `for evento in ev_texto.read()` procesa **todos** los eventos de
    /// un fotograma: tres golpes en el mismo frame (daño + flanqueo + subida de
    /// nivel, el ejemplo del doc 037) generan tres avisos simultáneos.
    #[test]
    fn varios_eventos_en_un_frame_generan_varios_textos() {
        let mut app = app_vfx();
        let esperado = [
            (HexCoord::new(1, 0), "-30"),
            (HexCoord::new(0, 1), "¡FLANQUEO!"),
            (HexCoord::new(-1, 0), "+15"),
        ];
        for (coord, mensaje) in esperado {
            enviar_texto(&mut app, coord, mensaje, Color::srgb(0.9, 0.2, 0.2));
        }

        app.update();

        let textos = textos_vivos(&mut app);
        assert_eq!(
            textos.len(),
            3,
            "tres eventos en un frame generan tres textos: el bucle no se para en el primero"
        );
        for (coord, mensaje) in esperado {
            let pixel = coord.a_pixel(RADIO_HEXAGONO);
            let encontrado = textos.iter().any(|&ent| {
                let mundo = app.world();
                let t = traduccion(&app, ent);
                mundo
                    .get::<Text2d>(ent)
                    .map(|tx| tx.0 == mensaje)
                    .unwrap_or(false)
                    && (t.x - pixel.x).abs() < 1e-3
                    && (t.y - (pixel.y + 18.0)).abs() < 1e-3
            });
            assert!(
                encontrado,
                "cada aviso nace sobre su casilla {coord:?} con su mensaje {mensaje:?}"
            );
        }
    }

    /// Contrato negativo: sin eventos en el correo, el generador no inventa
    /// textos. El bucle `read()` sobre un correo vacío no itera.
    #[test]
    fn sin_eventos_no_genera_textos() {
        let mut app = app_vfx();
        app.update();
        assert!(
            textos_vivos(&mut app).is_empty(),
            "sin EventoTextoFlotante no nace ningún texto"
        );
    }

    /// El cursor del `MessageReader` avanza entre frames: un evento consumido
    /// no se re-procesa. Sin este contrato, cada aviso se respawnearía **cada
    /// fotograma para siempre** y la pantalla se llenaría de textos fantasma.
    #[test]
    fn el_cursor_del_reader_no_repite_la_generacion() {
        let mut app = app_vfx();
        enviar_texto(
            &mut app,
            HexCoord::new(1, 0),
            "-30",
            Color::srgb(0.9, 0.2, 0.2),
        );

        app.update();
        assert_eq!(
            textos_vivos(&mut app).len(),
            1,
            "el evento se consume en su frame"
        );

        app.update();
        app.update();
        assert_eq!(
            textos_vivos(&mut app).len(),
            1,
            "los fotogramas siguientes sin eventos nuevos no duplican el texto"
        );
    }

    // ---- Bloque 2 — Animación (`animar_textos_flotantes`) --------------------

    /// La subida es determinista: 45 px/s × 1/60 s = 0.75 px por fotograma,
    /// solo en el eje Y (la X y la capa Z no se tocan).
    #[test]
    fn el_texto_sube_a_45_pixeles_por_segundo() {
        let mut app = app_vfx();
        let ent = texto_manual(&mut app, 45.0, 1.1);

        app.update();

        let t = traduccion(&app, ent);
        assert!(
            (t.y - 45.0 * PASO).abs() < 1e-3,
            "un fotograma sube 45 × 1/60 = 0.75 px (GDD 03)"
        );
        assert_eq!(t.x, 0.0, "la subida es puramente vertical");
        assert_eq!(t.z, 20.0, "la capa Z=20 se conserva");
    }

    /// El desvanecido es lineal en el ciclo: alfa = 1 − fracción del
    /// temporizador. A los 0.55 s (mitad de 1.1 s, 33 fotogramas) el aviso
    /// está al 50 % de opacidad; antes de tickear, nace opaco.
    #[test]
    fn la_opacidad_baja_de_1_a_0_en_1_1_segundos() {
        let mut app = app_vfx();
        let ent = texto_manual(&mut app, 45.0, 1.1);
        assert_eq!(
            app.world()
                .get::<TextColor>(ent)
                .expect("TextColor")
                .0
                .alpha(),
            1.0,
            "el texto nace completamente opaco"
        );

        for _ in 0..33 {
            app.update();
        }

        let alfa = app
            .world()
            .get::<TextColor>(ent)
            .expect("TextColor tras 33 fotogramas")
            .0
            .alpha();
        assert!(
            (alfa - 0.5).abs() < 1e-3,
            "a los 0.55 s (33 × 1/60) la fracción es 0.5 y el alfa queda a la mitad"
        );
    }

    /// Al cumplirse el temporizador (`just_finished()`), la entidad se
    /// despawnea: a los 60 fotogramas (1.0 s) sigue vivo, y a los 70 (≈1.17 s)
    /// ya no queda nada — la memoria del aviso se libera sola.
    #[test]
    fn el_texto_desaparece_al_cumplir_su_ciclo() {
        let mut app = app_vfx();
        let ent = texto_manual(&mut app, 45.0, 1.1);

        for _ in 0..60 {
            app.update();
        }
        assert!(
            app.world().get::<TextoFlotanteAnimado>(ent).is_some(),
            "a los 1.0 s el temporizador de 1.1 s aún no ha terminado"
        );

        for _ in 0..10 {
            app.update();
        }
        assert!(
            app.world().get::<TextoFlotanteAnimado>(ent).is_none(),
            "pasado el ciclo de 1.1 s, animar_textos_flotantes despawnea el texto"
        );
        assert!(
            textos_vivos(&mut app).is_empty(),
            "no queda ningún texto flotante en el mundo"
        );
    }

    /// Cada texto manda en su propia animación: con velocidades distintas, el
    /// desplazamiento por fotograma es proporcional a la de cada uno (el
    /// componente `velocidad_subida` es por entidad, no global).
    #[test]
    fn varios_textos_se_animan_de_forma_independiente() {
        let mut app = app_vfx();
        let lento = texto_manual(&mut app, 45.0, 1.1);
        let rapido = texto_manual(&mut app, 90.0, 1.1);

        app.update();

        let y_lento = traduccion(&app, lento).y;
        let y_rapido = traduccion(&app, rapido).y;
        assert!(
            (y_lento - 45.0 * PASO).abs() < 1e-3 && (y_rapido - 90.0 * PASO).abs() < 1e-3,
            "cada texto sube a su propia velocidad: 0.75 px y 1.5 px en un fotograma"
        );
    }

    /// Contrato negativo del animador: sin textos en el mundo, el `Query` está
    /// vacío, el bucle no itera y ningún `Commands` se encola — el sistema no
    /// entra en pánico ni inventa entidades.
    #[test]
    fn sin_textos_el_animador_no_toca_nada() {
        let mut app = app_vfx();
        app.update();
        app.update();
        assert!(
            textos_vivos(&mut app).is_empty(),
            "un mundo sin textos flotantes sobrevive dos fotogramas intacto"
        );
    }

    // ---- Bloque 3 — Integración (generación + animación) ---------------------

    /// Ciclo de vida completo sobre los dos sistemas encadenados como en
    /// `main.rs`: el evento genera el texto en su casilla (fotograma 1, los
    /// `Commands` se aplican al cierre del schedule), la animación lo sube y lo
    /// desvanece desde el fotograma siguiente, y al cumplirse los 1.1 s el
    /// despawn lo borra del mundo.
    #[test]
    fn cadena_completa_de_un_texto_flotante() {
        let mut app = app_vfx();
        let coord = HexCoord::new(1, 0);
        let pixel = coord.a_pixel(RADIO_HEXAGONO);
        let rojo = Color::srgb(0.9, 0.2, 0.2);
        enviar_texto(&mut app, coord, "-30", rojo);

        // Fotograma 1: el generador consume el evento y encola el spawn.
        app.update();
        let textos = textos_vivos(&mut app);
        assert_eq!(textos.len(), 1, "el evento genera el aviso");
        let ent = textos[0];
        let t = traduccion(&app, ent);
        assert!(
            (t.x - pixel.x).abs() < 1e-3 && (t.y - (pixel.y + 18.0)).abs() < 1e-3,
            "el aviso nace sobre (1,0), 18 px por encima del centro"
        );

        // Fotogramas 2-34: 33 ticks de animación = 0.55 s → alfa 0.5 y
        // 33 × 0.75 = 24.75 px de subida.
        for _ in 0..33 {
            app.update();
        }
        let alfa = app
            .world()
            .get::<TextColor>(ent)
            .expect("el texto sigue vivo a mitad de ciclo")
            .0
            .alpha();
        assert!(
            (alfa - 0.5).abs() < 1e-3,
            "a mitad de ciclo el aviso va al 50 %"
        );
        let t = traduccion(&app, ent);
        assert!(
            (t.y - (pixel.y + 18.0 + 24.75)).abs() < 1e-2,
            "en 33 fotogramas ha subido 24.75 px desde su punto de nacimiento"
        );

        // Fotogramas 35-72: el temporizador cruza los 1.1 s y el despawn
        // borra la entidad (se dispara sobre el tick 66, con margen hasta el 72).
        for _ in 0..38 {
            app.update();
        }
        assert!(
            textos_vivos(&mut app).is_empty(),
            "al cumplirse el ciclo de 1.1 s el aviso desaparece del mundo"
        );
    }
}
