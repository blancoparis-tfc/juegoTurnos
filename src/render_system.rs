// Capa VISUAL del tablero: traduce la lógica (coordenadas cúbicas) a pixeles.
// Nada de aquí decide nada: `PosicionHex` sigue siendo la única fuente de verdad
// de dónde está cada cosa; este módulo solo la espeja en pantalla.
//   * `dibujar_tablero_inicial` (Startup) pinta el suelo una sola vez.
//   * `sincronizar_visuales_unidades` (Update) recoloca las unidades cuando se mueven.
use crate::game_systems::{PosicionHex, Unidad}; // la posición real vive ahí, no en este archivo
use crate::hex_grid::HexCoord; // coordenadas cúbicas (q, r, s) y su conversión a píxel
use bevy::{prelude::*, transform};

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
            let material = if q == 0 && r == 1 {
                color_colina.clone()
            } else {
                color_llanura.clone()
            };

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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::MinimalPlugins;

    // ---- Andamiaje de test ----------------------------------------------------

    /// App mínima de test (sin ventana ni audio): `MinimalPlugins` no trae
    /// `AssetPlugin`, así que los `Assets` que consumen los sistemas se
    /// inicializan a mano. Es todo lo que hace falta para ejecutarlos headless.
    fn app_render() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ColorMaterial>>();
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
        let primera = iter.next().expect("el tablero tiene casillas").1 .0.id();
        assert_eq!(iter.count(), 8);
        let mut query = app.world_mut().query::<(&CasillaVisual, &Mesh2d)>();
        for (_, malla) in query.iter(app.world()) {
            assert_eq!(malla.0.id(), primera);
        }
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
            .translation = Vec3::new(-123.0, -456.0, 7.0);
        app.update(); // segunda pasada: PosicionHex no cambio

        let t = app.world().get::<Transform>(unidad).unwrap();
        assert!(
            casi_iguales(t.translation.x, -123.0)
                && casi_iguales(t.translation.y, -456.0)
                && casi_iguales(t.translation.z, 7.0),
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
}
