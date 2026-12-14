use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;

/// Velocidad base de desplazamiento en pixeles por segundo
const VELOCIDAD_CAMARA: f32 = 550.0;

/// Limite mínimo (muy cerca) y máximo (vista panorámica) del zoom
const ZOOM_MINIMO: f32 = 0.45;
const ZOOM_MAXIMO: f32 = 2.50;

//
// 1. Desplazamiento con teclado (WASD / Flechas)
//

/// Sistema Update: Mueve la cámara 2D por el tablero usando WASD o las flechas.
pub fn mover_camara_teclado(
    time: Res<Time>,
    teclado: Res<ButtonInput<KeyCode>>,
    mut q_camara: Query<(&mut Transform, &Projection), With<Camera2d>>,
) {
    let Ok((mut transform, projection)) = q_camara.single_mut() else {
        return;
    };

    let mut direccion = Vec2::ZERO;

    // Eje Vertica (Arriba / Abajo)
    if teclado.pressed(KeyCode::KeyW) || teclado.pressed(KeyCode::ArrowUp) {
        direccion.y += 1.0;
    }
    if teclado.pressed(KeyCode::KeyS) || teclado.pressed(KeyCode::ArrowDown) {
        direccion.y -= 1.0;
    }

    // Eje horizontal (Izquierda / Derecha)
    if teclado.pressed(KeyCode::KeyA) || teclado.pressed(KeyCode::ArrowLeft) {
        direccion.x -= 1.0;
    }

    if teclado.pressed(KeyCode::KeyD) || teclado.pressed(KeyCode::ArrowRight) {
        direccion.x += 1.0;
    }

    //  Si hay alguna tecla pulsada, normalizamos para evitar que en diagonal vaya mas rapido
    if direccion != Vec2::ZERO {
        direccion = direccion.normalize();

        // Obtenemos el factor de zoom actual para adaptar la velocidad de desplazamiento
        let escala_actual = match projection {
            Projection::Orthographic(ortho) => ortho.scale,
            _ => 1.0,
        };

        let desplazamiento = direccion * VELOCIDAD_CAMARA * escala_actual * time.delta_secs();
        transform.translation.x += desplazamiento.x;
        transform.translation.y += desplazamiento.y;
    }

    // Centrado rápido (opcional del doc 024): la tecla C devuelve la cámara al
    // centro del tablero (0, 0). Solo traslación: la escala del zoom se
    // conserva. Va al final del sistema para que el centrado tenga la última
    // palabra en el frame aunque hubiera tecla de movimiento pulsada.
    if teclado.just_pressed(KeyCode::KeyC) {
        transform.translation.x = 0.0;
        transform.translation.y = 0.0;
    }
}

//
// 2. Zoom con la rueda del raton
//

/// Sistema Update: Acerca o aleja la camara usando la rueda del ratón
pub fn zoom_camara_raton(
    mut ev_rueda: MessageReader<MouseWheel>,
    mut q_camara: Query<&mut Projection, With<Camera2d>>,
) {
    let Ok(mut projection) = q_camara.single_mut() else {
        return;
    };

    let Projection::Orthographic(ref mut ortho) = *projection else {
        return;
    };

    for evento in ev_rueda.read() {
        // Normalizamos el impulso según si el ratón usa líneas discreta o pixeles (trackpad)
        let impulso = match evento.unit {
            MouseScrollUnit::Line => evento.y * 0.12,
            MouseScrollUnit::Pixel => evento.y * 0.002,
        };

        // Restamos el impulso porque en proyección ortográfica menor escala = mas cerca
        ortho.scale = (ortho.scale - impulso).clamp(ZOOM_MINIMO, ZOOM_MAXIMO);
    }
}

// ============================================================================
// Tests (plan 082, doc 024)
// ============================================================================
//
// La cámara se monta a mano, igual que la de los tests de `render_system`:
// `Camera2d` es solo un marcador y los dos sistemas necesitan únicamente
// `Transform` + `Projection` (sin mundo de render ni ventana). El tiempo se
// falsea con `TimeUpdateStrategy::ManualDuration` (`bevy_time` 0.20.1:
// `real_time.update_with_duration`, y el `Time` pelado refleja al virtual).
// Ojo: el **primer** `update_with_duration` solo fija el instante de arranque
// y deja `delta` a 0 (el propio `bevy_time` lo documenta en `real.rs`), así
// que el andamiaje gasta un frame de calentamiento y desde el segundo cada
// `app.update()` consume exactamente 1/60 s: la magnitud del paneo es
// determinista (550 px/s × escala × 1/60). El zoom, los clamp, las guardas y
// el centrado `C` no dependen del tiempo y asertan valores exactos.
//
// `MinimalPlugins` no trae `InputPlugin`, así que el harness registra a mano
// el mensaje `MouseWheel` (en la app real lo registra `DefaultPlugins`) y el
// recurso `ButtonInput<KeyCode>` (mismo patrón que `game_systems`). Las lecturas
// van por `World::get` sobre la entidad devuelta por el spawn: `World::query`
// exige `&mut World` y los helpers leen con `&App`.

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::camera::{Camera2d, OrthographicProjection, PerspectiveProjection, Projection};
    use bevy::input::touch::TouchPhase;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    /// Paso falseado: un `app.update()` = 1/60 s.
    const PASO: f32 = 1.0 / 60.0;

    /// App con los dos sistemas de cámara montados, tiempo falseado y teclado.
    fn app_camara() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<MouseWheel>()
            .add_systems(Update, (mover_camara_teclado, zoom_camara_raton).chain())
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(
                PASO,
            )))
            .init_resource::<ButtonInput<KeyCode>>();
        // Frame de calentamiento: el primer `update_with_duration` de `bevy_time`
        // deja `delta` a 0 (solo fija el instante de arranque); desde el
        // siguiente frame cada `app.update()` consume exactamente PASO.
        app.update();
        app
    }

    /// Cámara ortográfica con escala `escala` en el origen del mundo; devuelve
    /// su entidad para leerla con `World::get`.
    fn con_camara_orto(app: &mut App, escala: f32) -> Entity {
        app.world_mut()
            .spawn((
                Camera2d,
                Projection::Orthographic(OrthographicProjection {
                    scale: escala,
                    ..OrthographicProjection::default_2d()
                }),
                Transform::from_xyz(0.0, 0.0, 0.0),
            ))
            .id()
    }

    /// La translación de la cámara `ent`.
    fn traduccion(app: &App, ent: Entity) -> Vec3 {
        app.world()
            .get::<Transform>(ent)
            .expect("la cámara del andamiaje")
            .translation
    }

    /// La escala ortográfica de la cámara `ent`.
    fn escala(app: &App, ent: Entity) -> f32 {
        match app
            .world()
            .get::<Projection>(ent)
            .expect("la cámara del andamiaje")
        {
            Projection::Orthographic(ortho) => ortho.scale,
            _ => f32::NAN,
        }
    }

    /// Simula mantener pulsada una tecla (sin `InputPlugin` nadie la suelta).
    fn pulsar(app: &mut App, tecla: KeyCode) {
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(tecla);
    }

    /// Emite un `MouseWheel` (y positivo = rueda arriba = zoom in). La ventana
    /// y la fase no importan al sistema: se rellenan con los valores de ratón.
    fn rueda(app: &mut App, unidad: MouseScrollUnit, y: f32) {
        app.world_mut().write_message(MouseWheel {
            unit: unidad,
            x: 0.0,
            y,
            window: Entity::PLACEHOLDER,
            phase: TouchPhase::Moved,
        });
    }

    /// Paneo de un paso con dirección unitaria y escala `escala`:
    /// 550 px/s × escala × 1/60 s.
    fn paso_px(escala: f32) -> f32 {
        VELOCIDAD_CAMARA * escala * PASO
    }

    // ---- Paneo: WASD / flechas -------------------------------------------

    /// `W` mueve la cámara hacia arriba: +y en 550 × escala × 1/60, sin deriva
    /// horizontal.
    #[test]
    fn w_mueve_la_camara_arriba() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        pulsar(&mut app, KeyCode::KeyW);

        app.update();

        let t = traduccion(&app, camara);
        assert!(
            (t.y - paso_px(1.0)).abs() < 1e-3,
            "W: +y = 550 × 1/60"
        );
        assert_eq!(t.x, 0.0, "W no mueve en horizontal");
    }

    /// `S` mueve hacia abajo (−y).
    #[test]
    fn s_mueve_la_camara_abajo() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        pulsar(&mut app, KeyCode::KeyS);

        app.update();

        let t = traduccion(&app, camara);
        assert!((t.y + paso_px(1.0)).abs() < 1e-3, "S: −y = −550 × 1/60");
        assert_eq!(t.x, 0.0, "S no mueve en horizontal");
    }

    /// `A` mueve hacia la izquierda (−x).
    #[test]
    fn a_mueve_la_camara_izquierda() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        pulsar(&mut app, KeyCode::KeyA);

        app.update();

        let t = traduccion(&app, camara);
        assert!((t.x + paso_px(1.0)).abs() < 1e-3, "A: −x = −550 × 1/60");
        assert_eq!(t.y, 0.0, "A no mueve en vertical");
    }

    /// `D` mueve hacia la derecha (+x).
    #[test]
    fn d_mueve_la_camara_derecha() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        pulsar(&mut app, KeyCode::KeyD);

        app.update();

        let t = traduccion(&app, camara);
        assert!((t.x - paso_px(1.0)).abs() < 1e-3, "D: +x = 550 × 1/60");
        assert_eq!(t.y, 0.0, "D no mueve en vertical");
    }

    /// Las flechas son equivalentes a WASD: `ArrowUp` produce el mismo
    /// desplazamiento que `KeyW`.
    #[test]
    fn flechas_son_equivalentes_a_wasd() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        pulsar(&mut app, KeyCode::ArrowUp);

        app.update();

        let t = traduccion(&app, camara);
        assert!((t.y - paso_px(1.0)).abs() < 1e-3, "ArrowUp ≡ KeyW");
        assert_eq!(t.x, 0.0, "la flecha arriba no deriva en x");
    }

    /// La diagonal se normaliza: `W+D` mueve a 45° con cada componente en
    /// 550/√2 × 1/60, no en 550 × 1/60 (la trampa de √2 que evita `normalize`).
    #[test]
    fn diagonal_no_va_mas_rapido() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        pulsar(&mut app, KeyCode::KeyW);
        pulsar(&mut app, KeyCode::KeyD);

        app.update();

        let t = traduccion(&app, camara);
        let esperado = paso_px(1.0) / std::f32::consts::SQRT_2;
        assert!((t.x - esperado).abs() < 1e-3, "componente x de la diagonal");
        assert!((t.y - esperado).abs() < 1e-3, "componente y de la diagonal");
    }

    /// Sin teclas la cámara no se mueve: `Vec2::ZERO` no entra en el `if`.
    #[test]
    fn sin_teclas_la_camara_no_se_mueve() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);

        app.update();

        assert_eq!(
            traduccion(&app, camara),
            Vec3::ZERO,
            "sin tecla: sin desplazamiento"
        );
    }

    // ---- Zoom: la rueda del ratón -----------------------------------------

    /// La rueda arriba (`y > 0`) acerca: la escala **baja** con el impulso
    /// (unidad `Line`: ×0.12).
    #[test]
    fn rueda_arriba_acerca() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        rueda(&mut app, MouseScrollUnit::Line, 1.0);

        app.update();

        assert!(
            (escala(&app, camara) - 0.88).abs() < 1e-4,
            "1.0 − 0.12 = 0.88"
        );
    }

    /// La rueda abajo (`y < 0`) aleja: la escala sube (vista panorámica).
    #[test]
    fn rueda_abajo_aleja() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        rueda(&mut app, MouseScrollUnit::Line, -1.0);

        app.update();

        assert!(
            (escala(&app, camara) - 1.12).abs() < 1e-4,
            "1.0 + 0.12 = 1.12"
        );
    }

    /// El mismo gesto en los dos dispositivos: `Line` y=1 y `Pixel` y=60
    /// restan ambos 0.12 a la escala (×0.12 contra ×0.002).
    #[test]
    fn line_y_pixel_dan_el_mismo_impulso() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);

        rueda(&mut app, MouseScrollUnit::Line, 1.0);
        app.update();
        let tras_line = escala(&app, camara);

        rueda(&mut app, MouseScrollUnit::Pixel, 60.0);
        app.update();
        let tras_pixel = escala(&app, camara);

        assert!((tras_line - 0.88).abs() < 1e-4, "Line 1 × 0.12 = 0.12");
        assert!((tras_pixel - 0.76).abs() < 1e-4, "Pixel 60 × 0.002 = 0.12");
    }

    /// Clamp inferior: apilar ruedas arriba frena la escala en 0.45 (muy cerca).
    #[test]
    fn clamp_minimo_frena_el_zoom_in() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        for _ in 0..20 {
            rueda(&mut app, MouseScrollUnit::Line, 1.0);
        }

        app.update();

        assert!(
            (escala(&app, camara) - ZOOM_MINIMO).abs() < 1e-6,
            "veinte pasos hacia cerca siguen frenados en 0.45"
        );
    }

    /// Clamp superior: apilar ruedas abajo frena la escala en 2.50 (panorámica).
    #[test]
    fn clamp_maximo_frena_el_zoom_out() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        for _ in 0..20 {
            rueda(&mut app, MouseScrollUnit::Line, -1.0);
        }

        app.update();

        assert!(
            (escala(&app, camara) - ZOOM_MAXIMO).abs() < 1e-6,
            "veinte pasos hacia lejos siguen frenados en 2.50"
        );
    }

    /// Sin eventos `MouseWheel` el zoom no cambia.
    #[test]
    fn sin_eventos_de_rueda_el_zoom_no_cambia() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.3);

        app.update();

        assert!(
            (escala(&app, camara) - 1.3).abs() < 1e-6,
            "sin rueda: escala intacta"
        );
    }

    // ---- Centrado rápido: la tecla C ---------------------------------------

    /// `C` devuelve la cámara al centro del tablero: con la traslación en
    /// (120, −80), pulsar C la deja en (0, 0).
    #[test]
    fn c_recentra_la_camara_al_origen() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        app.world_mut()
            .get_mut::<Transform>(camara)
            .expect("la cámara del andamiaje")
            .translation = Vec3::new(120.0, -80.0, 0.0);
        pulsar(&mut app, KeyCode::KeyC);

        app.update();

        let t = traduccion(&app, camara);
        assert_eq!(t.x, 0.0, "C recentra x");
        assert_eq!(t.y, 0.0, "C recentra y");
    }

    /// Sin pulsar C la traslación no se toca: la cámara desplazada sigue donde
    /// estaba.
    #[test]
    fn c_sin_pulsar_no_recentra() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        app.world_mut()
            .get_mut::<Transform>(camara)
            .expect("la cámara del andamiaje")
            .translation = Vec3::new(120.0, -80.0, 0.0);

        app.update();

        let t = traduccion(&app, camara);
        assert_eq!(t.x, 120.0, "sin C: x intacta");
        assert_eq!(t.y, -80.0, "sin C: y intacta");
    }

    /// C solo recentra la traslación: tras un zoom con la rueda (escala 0.88),
    /// pulsar C conserva la escala y deja la traslación a cero.
    #[test]
    fn c_no_toca_la_escala() {
        let mut app = app_camara();
        let camara = con_camara_orto(&mut app, 1.0);
        app.world_mut()
            .get_mut::<Transform>(camara)
            .expect("la cámara del andamiaje")
            .translation = Vec3::new(120.0, -80.0, 0.0);
        rueda(&mut app, MouseScrollUnit::Line, 1.0);
        pulsar(&mut app, KeyCode::KeyC);

        app.update();

        let t = traduccion(&app, camara);
        assert_eq!((t.x, t.y), (0.0, 0.0), "C recentra la traslación");
        assert!(
            (escala(&app, camara) - 0.88).abs() < 1e-4,
            "C no toca la escala del zoom"
        );
    }

    // ---- Guardas -----------------------------------------------------------

    /// Sin cámara ambos sistemas salen limpios por `.single_mut()`: pulsar
    /// teclas y girar la rueda no paniquea.
    #[test]
    fn sin_camara_no_hace_nada() {
        let mut app = app_camara();
        pulsar(&mut app, KeyCode::KeyW);
        rueda(&mut app, MouseScrollUnit::Line, 1.0);

        app.update(); // no debe paniquear
    }

    /// Dos cámaras: `.single_mut()` falla y ambos sistemas salen sin tocar nada
    /// (mismo contrato que `dos_camaras_no_emite_orden` en `render_system`).
    #[test]
    fn dos_camaras_single_mut_sale_sin_panic() {
        let mut app = app_camara();
        let una = con_camara_orto(&mut app, 1.0);
        let otra = con_camara_orto(&mut app, 1.0);
        pulsar(&mut app, KeyCode::KeyW);

        app.update();

        assert_eq!(
            traduccion(&app, una),
            Vec3::ZERO,
            "la primera cámara no se mueve"
        );
        assert_eq!(
            traduccion(&app, otra),
            Vec3::ZERO,
            "la segunda cámara no se mueve"
        );
    }

    /// El zoom solo actúa sobre proyección ortográfica: con `Perspective` sale
    /// sin tocar nada.
    #[test]
    fn proyeccion_perspectiva_el_zoom_sale() {
        let mut app = app_camara();
        app.world_mut().spawn((
            Camera2d,
            Projection::Perspective(PerspectiveProjection::default()),
            Transform::from_xyz(0.0, 0.0, 0.0),
        ));
        rueda(&mut app, MouseScrollUnit::Line, 1.0);

        app.update(); // no debe paniquear; la proyección queda intacta
    }
}
