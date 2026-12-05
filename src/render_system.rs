// Capa VISUAL del tablero: traduce la lógica (coordenadas cúbicas) a pixeles.
// Nada de aquí decide nada: `PosicionHex` sigue siendo la única fuente de verdad
// de dónde está cada cosa; este módulo solo la espeja en pantalla.
//   * `dibujar_tablero_inicial` (Startup) pinta el suelo una sola vez.
//   * `sincronizar_visuales_unidades` (Update) recoloca las unidades cuando se mueven.
use crate::game_systems::{EventoOrdenMovimiento, PosicionHex, TableroTactico, Unidad}; // la posición real vive ahí, no en este archivo
use crate::hex_grid::{HexCoord, TipoTerreno}; // coordenadas cúbicas (q, r, s) y su conversión a píxel
use bevy::window::PrimaryWindow;
use bevy::prelude::*; // `Transform` y cia. ya vienen en el prelude

/// Radio del hexágono en píxeles, medido de centro a vértice (**circunradio**).
/// De él dependen las dos medidas que tienen que cuadrar:
///   * el tamaño del dibujo (`RegularPolygon::new`), y
///   * la separación entre casillas, que `HexCoord::a_pixel` calcula como
///     `x = radio·√3·(q + r/2)`, `y = −radio·1.5·r` (rejilla *pointy-top*).
/// Cambiar esta cifra reescala el tablero entero; no hay que tocar nada más.
pub const RADIO_HEXAGONO: f32 = 50.0;

/// Componente *marker*: no guarda datos. Su único trabajo es **etiquetar** a la
/// entidad como «casilla dibujada», para poder consultarla, filtrarla o borrarla
/// (`Query<&CasillaVisual>`, `With<CasillaVisual>`).
#[derive(Component)]
pub struct CasillaVisual;

/// Recurso con la casilla que el ratón tiene **debajo en el último clic**.
/// Lo escribe `detectar_clic_tablero` y lo leerán los sistemas que ejecutan
/// órdenes (paso 007: `mover_unidad_con_raton`); mientras no se pulse nada
/// vale `None`.
///
/// Se guarda aquí y no solo en el log porque un sistema que únicamente imprime
/// no se puede comprobar en un test: el recurso es el contrato observable.
#[derive(Resource, Default)]
pub struct CasillaBajoCursor(pub Option<HexCoord>);

//
// 1. Sistema de arranque: pintar el suelo (Startup)
//

/// Genera las 9 casillas visuales del mapa de prueba (3x3 en axial).
///
/// Los tres parámetros son accesos que Bevy presta al sistema:
///   * `commands`: cola de cambios estructurales (spawn). Encola; se aplica en
///     `ApplyDeferred` (ver `doc/conceptos/ecs/comandos-diferidos.md`).
///   * `meshes` / `materials`: los `Assets<T>` del motor. `add` sube el dato a la
///     GPU y devuelve un `Handle` (una referencia barata de clonar), así que los 9
///     hexágonos comparten **una** malla y **dos** materiales en vez de crear uno
///     por casilla.
pub fn dibujar_tablero_inicial(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut tablero: ResMut<TableroTactico>,
) {
    // 1. Creamos la geometría base una sola vez, en la memoria de la tarjeta gráfica (GPU).
    //    `RegularPolygon::new(circunradio, 6)` = hexágono regular con un vértice arriba
    //    (Bevy empieza los vértices en π/2), o sea *pointy-top*: la misma orientación
    //    que asume `a_pixel` y que usan los diagramas de doc/.
    //    El 0.94 dibuja el hexágono un poco más pequeño que su casilla lógica, para que
    //    se vea una junta fina entre casillas; la separación entre centros no cambia.
    let forma_hex = meshes.add(RegularPolygon::new(RADIO_HEXAGONO * 0.94, 6));

    // 2. Registramos los materiales de color (también compartidos por las 9 casillas)
    let color_llanura = materials.add(Color::srgb(0.35, 0.55, 0.30));
    let color_colina = materials.add(Color::srgb(0.55, 0.45, 0.30));

    // 3. Recorremos la rejilla en coordenadas AXIALES: `r` son las filas y `q` la
    //    columna dentro de cada fila. Que el rango de `q` dependa de `r`
    //    ((0 - r)..(3 - r)) es lo que deja el bloque con forma de rombo hexagonal
    //    en vez de un cuadrado torcido: 3 filas x 3 casillas = 9 en total.
    for r in 0..3 {
        for q in (0 - r)..(3 - r) {
            let coord = HexCoord::new(q, r);
            // Cada casilla lógica se traduce a su centro en píxeles. `a_pixel` invierte
            // el eje Y (r creciente baja en pantalla), así que el origen queda arriba.
            let pos_pixel = coord.a_pixel(RADIO_HEXAGONO);

            // Asignamos color marrón a la casilla (0,1) para simular una colina:
            // en el mapa de prueba solo hay un caso especial, el resto es llanura verde.
            let (material, terreno) = if q == 0 && r == 1 {
                (color_colina.clone(), TipoTerreno::Montana)
            } else {
                (color_llanura.clone(), TipoTerreno::Llanura)
            };

            // Guardamos la casilla  en la memoria lógica del juego

            tablero.casillas.insert(coord, terreno);

            // 4. Instanciamos la casilla en el mundo de Bevy. El bundle es mínimo:
            //    * `CasillaVisual`: el marcador que permite encontrarla luego.
            //    * `Mesh2d`: QUÉ forma dibuja (el handle compartido de la malla).
            //    * `MeshMaterial2d`: CÓMO se pinta (color).
            //    * `Transform`: DÓNDE va (centro del hex) y a qué profundidad: Z = 0,
            //      el plano del suelo, por debajo de las unidades (Z = 10).
            //    El `;` final importa: `spawn` devuelve `EntityCommands<'_>` para poder
            //    encadenar, y dentro del bucle el bloque tiene que valer `()`.
            commands.spawn((
                CasillaVisual,
                Mesh2d(forma_hex.clone()),
                MeshMaterial2d(material),
                Transform::from_xyz(pos_pixel.x, pos_pixel.y, 0.0),
            ));
        }
    }
}

//
// 2. Sistema de fotograma: mantener las unidades sobre su casilla (Update)
//

/// Reescribe el `Transform` de las unidades **solo cuando cambia su `PosicionHex`**.
/// Los dos filtros de la consulta son la gracia del sistema:
///   * `With<Unidad>`: ignora el suelo (las casillas no tienen `Unidad`) y cualquier
///     entidad suelta que tenga `PosicionHex`.
///   * `Changed<PosicionHex>`: Bevy lleva un contador de cambios por componente, así
///     que si nadie tocó la posición, esa entidad ni entra en el bucle. Se recorre
///     la lista de candidatos, pero no se reescribe ningún `Transform` innecesario,
///     y por eso no pisa lo que otro sistema escriba en él (p. ej. la animación
///     suave del doc 042).
pub fn sincronizar_visuales_unidades(
    mut query: Query<(&PosicionHex, &mut Transform), (With<Unidad>, Changed<PosicionHex>)>,
) {
    for (pos_hex, mut transform) in query.iter_mut() {
        // `PosicionHex` es un newtype de tupla: `.0` saca el `HexCoord` de dentro.
        let pixel = pos_hex.0.a_pixel(RADIO_HEXAGONO);
        // Z = 10: la unidad se coloca por delante del suelo (Z = 0). En 2D la
        // profundidad manda sobre qué se dibuja encima, así el suelo no tapa a la
        // unidad sin tener que tocar el orden de los sistemas.
        transform.translation = Vec3::new(pixel.x, pixel.y, 10.0);
    }
}

/// Sistema de `Update`: detecta sobre qué casilla hace clic el jugador.
///
/// Tres dependencias y tres salidas anticipadas, en este orden:
///   * `botones_raton.just_pressed(Izquierda)`: solo el fotograma de la pulsación.
///   * `q_ventana.single()`: la ventana primaria. Con **0 o 2** ventanas el
///     `single()` falla y el sistema sale sin seleccionar nada.
///   * `q_camara.single()`: igual con las cámaras — hoy hay una sola, pero el
///     minimapa (doc 044) añadiría otra y esto dejaría de funcionar.
///
/// El cursor llega en **píxeles de ventana** (origen arriba-izquierda, `y` hacia
/// abajo) y `viewport_to_world_2d` lo pasa a **coordenadas de mundo** (origen en
/// el centro de la cámara, `y` hacia arriba), aplicando desplazamiento y zoom de
/// la cámara. Por eso este sistema debe correr **después** de la propagación de
/// transformaciones (`.after(TransformSystems::Propagate)` en `PostUpdate`, como
/// recomienda la doc de Bevy); si no, usaría un `GlobalTransform` atrasado.
///
/// Escribe el resultado en [`CasillaBajoCursor`] y lo registra en consola (🖱️),
/// que es como se valida en ventana el paso 006.
///
/// Desde el paso 007 el sistema ya no escribe `CasillaBajoCursor`: emite
/// [`EventoOrdenMovimiento { destino }`], que consume `sistema_movimiento_tactico`.
pub fn detectar_clic_tablero(
    botones_raton: Res<ButtonInput<MouseButton>>,
    q_ventana: Query<&Window, With<PrimaryWindow>>,
    q_camara: Query<(&Camera, &GlobalTransform)>,
    mut eventos_movimiento: MessageWriter<EventoOrdenMovimiento>,
) {
    // Solo ejecutamos la lógica en el fotograma exacto en que se pulsa el boton izquierdo
    if botones_raton.just_pressed(MouseButton::Left) {
        let Ok(ventana) = q_ventana.single() else {
            return;
        };
        let Ok((camara, camara_transform)) = q_camara.single() else {
            return;
        };
        // 1. Obtenemos la posición del cursor dentro de la ventana
        if let Some(pos_cursor) = ventana.cursor_position() {
            // 2. Traducimos la posición de la ventana a coordenadas del mundo 2D de Bevy
            if let Ok(pos_mundo) = camara.viewport_to_world_2d(camara_transform, pos_cursor) {
                let hex_clicado = HexCoord::desde_pixel(pos_mundo, RADIO_HEXAGONO);
                // Disparamos la orden hacia el motor de reglas
                eventos_movimiento.write(EventoOrdenMovimiento {
                    destino: hex_clicado,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::MinimalPlugins;

    // ---- Andamiaje de test ----------------------------------------------------

    /// App mínima de test (sin ventana ni audio): `MinimalPlugins` no trae
    /// `AssetPlugin`, así que los `Assets` que consumen los sistemas se
    /// inicializan a mano. Es todo lo que hace falta para ejecutarlos headless.
    /// Desde el 007 hace falta también `TableroTactico`: `dibujar_tablero_inicial`
    /// lo pide como `ResMut` y lo rellena, y sin el recurso Bevy rechaza el sistema
    /// al validar sus parámetros (panico «Resource does not exist» en `update()`).
    fn app_render() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>()
            .init_resource::<TableroTactico>();
        app
    }

    /// Comparación de `f32` con tolerancia (igual que `hex_grid::tests`):
    /// el test recalcula `a_pixel` con la misma fórmula, pero el margen evita
    /// tests frágiles ante refactorings.
    fn casi_iguales(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-3
    }

    fn casilla_en(tablero_app: &mut App, coord: HexCoord) -> bool {
        let pixel = coord.a_pixel(RADIO_HEXAGONO);
        let mut query = tablero_app
            .world_mut()
            .query::<(&CasillaVisual, &Transform)>();
        query.iter(tablero_app.world()).any(|(_, t)| {
            casi_iguales(t.translation.x, pixel.x) && casi_iguales(t.translation.y, pixel.y)
        })
    }

    /// Arranca el sistema Startup sobre una App vacía y devuelve la App cargada.
    fn tablero_listo() -> App {
        let mut app = app_render();
        app.add_systems(Startup, dibujar_tablero_inicial);
        app.update();
        app
    }

    // ---- Bloque 1: `dibujar_tablero_inicial` (Startup) ------------------------

    /// El mapa de prueba 3x3 genera exactamente 9 casillas visuales
    /// (filas r = 0..3 con q en (0-r)..(3-r)).
    #[test]
    fn dibujar_tablero_genera_nueve_casillas() {
        let mut app = tablero_listo();
        let mut query = app.world_mut().query::<&CasillaVisual>();
        assert_eq!(query.iter(app.world()).len(), 9);
    }

    /// Cada casilla nace con su malla, su material y su transform: sin uno de
    /// los tres no se dibuja (o no se coloca) y el tablero sale incompleto.
    #[test]
    fn casillas_tienen_malla_material_y_transform() {
        let mut app = tablero_listo();
        let mut query = app.world_mut().query_filtered::<&CasillaVisual, (
            With<Mesh2d>,
            With<MeshMaterial2d<ColorMaterial>>,
            With<Transform>,
        )>();
        assert_eq!(query.iter(app.world()).len(), 9);
    }

    /// Las 9 casillas caen justo sobre los píxeles de `a_pixel(RADIO_HEXAGONO)`
    /// (suelo en Z = 0) y cubren la rejilla exacta sin duplicados.
    #[test]
    fn casillas_en_posiciones_pixel_esperadas() {
        let mut app = tablero_listo();
        for r in 0..3 {
            for q in (0 - r)..(3 - r) {
                assert!(
                    casilla_en(&mut app, HexCoord::new(q, r)),
                    "falta casilla en hex (q={q}, r={r})"
                );
            }
        }
        let mut query = app.world_mut().query::<(&CasillaVisual, &Transform)>();
        for (_, t) in query.iter(app.world()) {
            assert!(
                casi_iguales(t.translation.z, 0.0),
                "el suelo debe quedar en Z=0"
            );
        }
    }

    /// El terreno de prueba es un solo caso especial: 8 llanuras verdes y una
    /// unica colina marron, justo sobre el hex (0,1).
    #[test]
    fn solo_la_colina_es_marron() {
        let mut app = tablero_listo();
        let color_llanura = Color::srgb(0.35, 0.55, 0.30);
        let color_colina = Color::srgb(0.55, 0.45, 0.30);
        let mut n_llanuras = 0;
        let mut colina: Option<Vec3> = None;
        let mut query = app
            .world_mut()
            .query::<(&CasillaVisual, &MeshMaterial2d<ColorMaterial>, &Transform)>();
        let materials = app.world().resource::<Assets<ColorMaterial>>();
        for (_, material, t) in query.iter(app.world()) {
            let color = materials
                .get(&material.0)
                .expect("material registrado")
                .color;
            if color == color_colina {
                assert!(colina.is_none(), "no debe haber mas de una casilla colina");
                colina = Some(t.translation);
            } else {
                assert_eq!(color, color_llanura, "toda casilla no-colina es llanura");
                n_llanuras += 1;
            }
        }
        assert_eq!(n_llanuras, 8);
        let colina = colina.expect("existe la casilla colina");
        let esperada = HexCoord::new(0, 1).a_pixel(RADIO_HEXAGONO);
        assert!(
            casi_iguales(colina.x, esperada.x) && casi_iguales(colina.y, esperada.y),
            "la colina debe caer sobre el hex (0,1)"
        );
    }

    /// Los 9 hexagonos comparten una unica `Handle<Mesh>`: la geometria se crea
    /// una sola vez en la GPU (paso 005), no una por casilla.
    #[test]
    fn las_nueve_casillas_comparten_malla() {
        let mut app = tablero_listo();
        let mut query = app.world_mut().query::<(&CasillaVisual, &Mesh2d)>();
        let mut iter = query.iter(app.world());
        let primera = iter.next().expect("el tablero tiene casillas").1.0.id();
        assert_eq!(iter.count(), 8);
        let mut query = app.world_mut().query::<(&CasillaVisual, &Mesh2d)>();
        for (_, malla) in query.iter(app.world()) {
            assert_eq!(malla.0.id(), primera);
        }
    }

    /// El 007: `dibujar_tablero_inicial` no solo pinta — rellena el mapa logico
    /// (`TableroTactico`), que es lo que valida `sistema_movimiento_tactico` al
    /// aceptar un destino. Este test cierra la deuda 1 del mapa de arquitectura.
    #[test]
    fn dibujar_tablero_rellena_el_mapa_logico() {
        let app = tablero_listo();
        let tablero = app.world().resource::<TableroTactico>();
        assert_eq!(tablero.casillas.len(), 9, "el mapa logico debe tener 9 casillas");
        for r in 0..3 {
            for q in (0 - r)..(3 - r) {
                let coord = HexCoord::new(q, r);
                assert!(
                    tablero.casillas.contains_key(&coord),
                    "falta la casilla (q={q}, r={r}) en el mapa logico"
                );
            }
        }
        assert_eq!(
            tablero.casillas.get(&HexCoord::new(0, 1)),
            Some(&TipoTerreno::Montana),
            "(0,1) es la unica casilla elevada del mapa de prueba"
        );
        let n_llanuras = tablero
            .casillas
            .values()
            .filter(|t| **t == TipoTerreno::Llanura)
            .count();
        assert_eq!(n_llanuras, 8, "las otras 8 casillas son llanura");
    }

    // ---- Bloque 2: `sincronizar_visuales_unidades` (Update) -------------------

    fn app_sincronizar() -> App {
        let mut app = app_render();
        app.add_systems(Update, sincronizar_visuales_unidades);
        app
    }

    /// Una unidad recien creada se coloca de golpe en el centro de su hex,
    /// elevada a Z = 10 para quedar por encima del suelo (Z = 0).
    #[test]
    fn unidad_colocada_en_su_hex_con_z_10() {
        let mut app = app_sincronizar();
        let coord = HexCoord::new(2, -1);
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(coord),
                Transform::from_xyz(999.0, 999.0, 999.0),
            ))
            .id();

        app.update();

        let t: &Transform = app
            .world()
            .get::<Transform>(unidad)
            .expect("componente Transform");
        let pixel = coord.a_pixel(RADIO_HEXAGONO);
        assert!(
            casi_iguales(t.translation.x, pixel.x) && casi_iguales(t.translation.y, pixel.y),
            "la unidad debe quedar sobre el pixel de su hex"
        );
        assert!(
            casi_iguales(t.translation.z, 10.0),
            "las unidades van por encima del suelo"
        );
    }

    /// Cambiar `PosicionHex` (lo que hace el movimiento tactico, doc 007)
    /// re-situa el sprite en el fotograma siguiente.
    #[test]
    fn cambio_de_posicion_mueve_el_sprite() {
        let mut app = app_sincronizar();
        let destino = HexCoord::new(1, 2);
        let unidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(HexCoord::new(-1, 0)),
                Transform::default(),
            ))
            .id();
        app.update(); // colocacion inicial

        app.world_mut()
            .get_mut::<PosicionHex>(unidad)
            .expect("PosicionHex")
            .0 = destino;
        app.update();

        let t = app.world().get::<Transform>(unidad).unwrap();
        let pixel = destino.a_pixel(RADIO_HEXAGONO);
        assert!(casi_iguales(t.translation.x, pixel.x) && casi_iguales(t.translation.y, pixel.y));
        assert!(casi_iguales(t.translation.z, 10.0));
    }

    /// El filtro `Changed<PosicionHex>` es la razon por la que el sistema es
    /// barato: si la posicion no cambia, el `Transform` NO se reescribe, aunque
    /// otro sistema lo haya movido (p. ej. la animacion suave del doc 042).
    #[test]
    fn sin_cambio_no_vuelve_a_mover() {
        let mut app = app_sincronizar();
        let coord = HexCoord::new(0, -2);
        let unidad = app
            .world_mut()
            .spawn((Unidad, PosicionHex(coord), Transform::default()))
            .id();
        app.update(); // primera pasada: coloca la unidad

        // Movemos el sprite a mano: si el sistema volviera a escribir, lo pisaria
        app.world_mut()
            .get_mut::<Transform>(unidad)
            .expect("Transform")
            .translation = Vec3::new(-123.0, -456.0, 7.0); // Esta coordenada es fake
        app.update(); // segunda pasada: PosicionHex no cambio

        let t = app.world().get::<Transform>(unidad).unwrap();
        assert!(
            casi_iguales(t.translation.x, -123.0)
                && casi_iguales(t.translation.y, -456.0)
                && casi_iguales(t.translation.z, 7.0), // Miramos que no se ha movido por que ha mantenido una coordenada mal
            "sin cambio de PosicionHex el sistema no debe tocar el Transform"
        );
    }

    /// La consulta exige `With<Unidad>`: ni el suelo (casillas sin `Unidad`)
    /// ni entidades sueltas con `PosicionHex` se mueven por este sistema.
    #[test]
    fn ignoradas_entidades_sin_unidad() {
        let mut app = app_sincronizar();
        let casilla = app
            .world_mut()
            .spawn((CasillaVisual, Transform::from_xyz(1.0, 2.0, 0.0)))
            .id();
        let suelta = app
            .world_mut()
            .spawn((
                PosicionHex(HexCoord::new(1, 1)),
                Transform::from_xyz(3.0, 4.0, 5.0),
            ))
            .id();

        app.update();

        let t = app.world().get::<Transform>(casilla).unwrap();
        assert!(
            casi_iguales(t.translation.x, 1.0)
                && casi_iguales(t.translation.y, 2.0)
                && casi_iguales(t.translation.z, 0.0),
            "el suelo no se sincroniza"
        );
        let t = app.world().get::<Transform>(suelta).unwrap();
        assert!(
            casi_iguales(t.translation.x, 3.0)
                && casi_iguales(t.translation.y, 4.0)
                && casi_iguales(t.translation.z, 5.0),
            "sin Unidad no se mueve nada"
        );
    }

    // ---- Bloque 3: `detectar_clic_tablero` (input) ----------------------------
    //
    // Reescrito el 2026-12-05 sobre el contrato del 007: el sistema ya no escribe
    // `CasillaBajoCursor`, sino que emite `EventoOrdenMovimiento { destino }`. Para
    // poder assertionar el mensaje, el andamiaje enchufa un sistema espia que lo
    // lee y lo acumula en un recurso (el mismo truco de `contador_muertes` en la
    // bateria de combate).
    //
    // Ventana de prueba de 1280x720 y camara ortografica 1:1 con sus pixeles.
    // Con la camara en el origen, el mapeo que hace `viewport_to_world_2d` es
    // `mundo = (cx - 640, 360 - cy)`: el origen de la VENTANA esta arriba a la
    // izquierda y el del MUNDO en el centro, con la Y invertida.
    //
    // OJO: `Camera2d` solo es un marcador; el componente `Projection` lo aporta
    // `bevy_core_pipeline`, que `MinimalPlugins` no trae, y `viewport_to_world_2d`
    // necesita ademas `camera.computed.target_info` (lo rellena el render world,
    // que aqui no existe). Por eso la camara de test se monta a mano: proyeccion
    // ortografica + tamano de destino escritos a mano. Son detalles de Bevy, no
    // del juego: si en un upgrade cambian, fallan estos 8 tests y solo estos.

    use bevy::camera::{Camera2d, OrthographicProjection, Projection, RenderTargetInfo, ScalingMode};
    use bevy::math::UVec2;
    use bevy::window::WindowResolution;

    const ANCHO_VENTANA: u32 = 1280;
    const ALTO_VENTANA: u32 = 720;

    /// Espia del picking: acumula en orden los destinos de las ordenes emitidas.
    #[derive(Resource, Default)]
    struct OrdenesCapturadas(Vec<HexCoord>);

    /// Lee los `EventoOrdenMovimiento` y los guarda en `OrdenesCapturadas`.
    fn espia_ordenes(
        mut lector: MessageReader<EventoOrdenMovimiento>,
        mut capturadas: ResMut<OrdenesCapturadas>,
    ) {
        for evento in lector.read() {
            capturadas.0.push(evento.destino);
        }
    }

    /// App con el sistema de clic montado: estado del raton, mensaje de orden,
    /// espia acumulador y `detectar_clic_tablero -> espia_ordenes` encadenados.
    fn app_clic() -> App {
        let mut app = app_render();
        app.init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<OrdenesCapturadas>()
            .add_message::<EventoOrdenMovimiento>()
            .add_systems(
                Update,
                (detectar_clic_tablero, espia_ordenes).chain(),
            );
        app
    }

    /// Las ordenes capturadas hasta ahora, en el orden en que se emitieron.
    fn ordenes(app: &App) -> Vec<HexCoord> {
        app.world().resource::<OrdenesCapturadas>().0.clone()
    }

    /// Ventana primaria de 1280x720, sin cursor (lo pone `cursor_en`).
    fn con_ventana(app: &mut App) {
        let mut ventana = Window::default();
        ventana.resolution = WindowResolution::new(ANCHO_VENTANA, ALTO_VENTANA);
        app.world_mut().spawn((ventana, PrimaryWindow));
    }

    /// Mueve el cursor de la ventana primaria a una posicion en **pixeles de
    /// ventana** (origen arriba-izquierda). `None` = fuera de la ventana.
    fn cursor_en(app: &mut App, posicion: Option<Vec2>) {
        let mut query = app.world_mut().query::<&mut Window>();
        for mut ventana in query.iter_mut(app.world_mut()) {
            ventana.set_cursor_position(posicion);
        }
    }

    /// Camara 2D ortografica centrada en `centro` (coordenadas de mundo).
    /// Se escribe `GlobalTransform` a la vez que `Transform` para no depender
    /// del orden del `update()`: en la app real el sistema iria despues de
    /// `TransformSystems::Propagate`.
    fn con_camara(app: &mut App, centro: Vec3) {
        let mut proyeccion = Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::WindowSize,
            ..OrthographicProjection::default_2d()
        });
        proyeccion.update(ANCHO_VENTANA as f32, ALTO_VENTANA as f32);

        let mut camara = Camera::default();
        camara.computed.clip_from_view = proyeccion.get_clip_from_view();
        camara.computed.target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(ANCHO_VENTANA, ALTO_VENTANA),
            scale_factor: 1.0,
        });

        app.world_mut().spawn((
            Camera2d,
            camara,
            proyeccion,
            Transform::from_translation(centro),
            GlobalTransform::from_translation(centro),
        ));
    }

    /// Simula la pulsacion del boton izquierdo (no hay `InputPlugin`, asi que
    /// nadie limpia el estado: los tests nunca pulsarian dos veces).
    fn pulsar_izquierda(app: &mut App) {
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
    }

    /// Sin pulsacion no hay orden, aunque ventana y camara esten listas.
    #[test]
    fn clic_sin_pulsacion_no_emite_orden() {
        let mut app = app_clic();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        cursor_en(&mut app, Some(Vec2::new(640.0, 360.0)));

        app.update();

        assert!(ordenes(&app).is_empty(), "sin clic no debe haber orden");
    }

    /// El `q_ventana.single()` falla si no hay ventana primaria: salida limpia.
    #[test]
    fn clic_sin_ventana_no_emite_orden() {
        let mut app = app_clic();
        con_camara(&mut app, Vec3::ZERO);
        pulsar_izquierda(&mut app);

        app.update();

        assert!(ordenes(&app).is_empty(), "sin ventana no hay cursor que leer");
    }

    /// Igualmente con la camara: sin `(&Camera, &GlobalTransform)` la orden se ignora.
    #[test]
    fn clic_sin_camara_no_emite_orden() {
        let mut app = app_clic();
        con_ventana(&mut app);
        cursor_en(&mut app, Some(Vec2::new(640.0, 360.0)));
        pulsar_izquierda(&mut app);

        app.update();

        assert!(ordenes(&app).is_empty(), "sin camara no hay ventana -> mundo");
    }

    /// `Window::cursor_position()` devuelve `None` con el cursor fuera: nada que convertir.
    #[test]
    fn cursor_fuera_de_la_ventana_no_emite_orden() {
        let mut app = app_clic();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        cursor_en(&mut app, None);
        pulsar_izquierda(&mut app);

        app.update();

        assert!(ordenes(&app).is_empty(), "sin cursor no hay destino que emitir");
    }

    /// El centro de la ventana es el centro del mundo, y alli vive el hex (0, 0).
    /// Tambien pica el centro exacto de (0, 1, -1) y confirma que la orden lleva
    /// esa coordenada en `destino`.
    #[test]
    fn clic_en_el_centro_de_un_hex_emite_su_orden() {
        let mut app = app_clic();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);

        // (640, 360) -> mundo (0, 0) -> el origen
        cursor_en(&mut app, Some(Vec2::new(640.0, 360.0)));
        pulsar_izquierda(&mut app);
        app.update();
        assert_eq!(ordenes(&app), vec![HexCoord::new(0, 0)]);

        // centro de (0, 1, -1): a_pixel = (43.30, -75) -> ventana (683.30, 435.00)
        let mut app2 = app_clic();
        con_ventana(&mut app2);
        con_camara(&mut app2, Vec3::ZERO);
        let pixel = HexCoord::new(0, 1).a_pixel(RADIO_HEXAGONO);
        cursor_en(
            &mut app2,
            Some(Vec2::new(
                ANCHO_VENTANA as f32 / 2.0 + pixel.x,
                ALTO_VENTANA as f32 / 2.0 - pixel.y,
            )),
        );
        pulsar_izquierda(&mut app2);
        app2.update();
        assert_eq!(ordenes(&app2), vec![HexCoord::new(0, 1)]);
    }

    /// A +/-20 px del centro de una casilla sigue ganando esa casilla, y el
    /// signo de `y` esta invertido entre ventana y mundo (arriba en la ventana
    /// es `y` mayor en el mundo, o sea `r` negativo).
    #[test]
    fn clic_desplazado_emite_la_casilla_mas_cercana() {
        let centro = HexCoord::new(1, 0).a_pixel(RADIO_HEXAGONO); // (86.60, 0)
        let cx = ANCHO_VENTANA as f32 / 2.0 + centro.x;
        let cy = ALTO_VENTANA as f32 / 2.0 - centro.y;

        for delta in [-20.0, 20.0] {
            let mut app = app_clic();
            con_ventana(&mut app);
            con_camara(&mut app, Vec3::ZERO);
            cursor_en(&mut app, Some(Vec2::new(cx + delta, cy)));
            pulsar_izquierda(&mut app);
            app.update();
            assert_eq!(
                ordenes(&app),
                vec![HexCoord::new(1, 0)],
                "a {delta} px del centro de (1, 0, -1) sigue ganando esa casilla"
            );
        }

        // centro de (1, -1, 0): a_pixel = (43.30, 75) -> ventana (683.30, 285.00)
        // el cursor esta POR ENCIMA del centro de la ventana y aun asi gana una
        // casilla con r = -1: es el espejo de Y entre ventana y mundo.
        let arriba = HexCoord::new(1, -1).a_pixel(RADIO_HEXAGONO);
        let mut app = app_clic();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        cursor_en(
            &mut app,
            Some(Vec2::new(
                ANCHO_VENTANA as f32 / 2.0 + arriba.x,
                ALTO_VENTANA as f32 / 2.0 - arriba.y,
            )),
        );
        pulsar_izquierda(&mut app);
        app.update();
        assert_eq!(ordenes(&app), vec![HexCoord::new(1, -1)]);
    }

    /// Mismo punto de la ventana, camara desplazada +87 px en X: el mundo bajo
    /// el cursor cambia y con el la casilla pedida. Es lo que permitira arrastrar
    /// el mapa (doc 024) sin que el picking se descuadre.
    #[test]
    fn camara_desplazada_cambia_la_orden_emitida() {
        let mut app = app_clic();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::new(87.0, 0.0, 0.0));
        cursor_en(&mut app, Some(Vec2::new(640.0, 360.0)));
        pulsar_izquierda(&mut app);

        app.update();

        assert_eq!(
            ordenes(&app),
            vec![HexCoord::new(1, 0)],
            "con la camara en x = 87 el centro de la ventana apunta a (1, 0, -1)"
        );
    }

    /// Con dos camaras el `.single()` de la consulta falla y el sistema sale sin
    /// emitir: hoy es inofensivo, pero el minimapa (doc 044) traeria una segunda
    /// camara y esto dejaria de funcionar tal cual esta.
    #[test]
    fn dos_camaras_no_emite_orden() {
        let mut app = app_clic();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        con_camara(&mut app, Vec3::new(0.0, 0.0, 1.0));
        cursor_en(&mut app, Some(Vec2::new(640.0, 360.0)));
        pulsar_izquierda(&mut app);

        app.update();

        assert!(
            ordenes(&app).is_empty(),
            "con dos camaras `single()` falla: deuda que habra que resolver con el minimapa"
        );
    }
}
