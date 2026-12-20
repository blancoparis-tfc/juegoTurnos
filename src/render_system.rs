// Capa VISUAL del tablero: traduce la lógica (coordenadas cúbicas) a pixeles.
// Nada de aquí decide nada: `PosicionHex` sigue siendo la única fuente de verdad
// de dónde está cada cosa; este módulo solo la espeja en pantalla.
//   * `dibujar_tablero_inicial` (Startup) pinta el suelo una sola vez.
//   * `sincronizar_visuales_unidades` (Update) recoloca las unidades cuando se mueven.
use crate::combat_system::PerfilCombate;
use crate::environment_system::EntornoBatalla;
use crate::game_systems::{
    ColaIniciativa, Estadisticas, EventoOrdenMovimiento, PosicionHex, PuntosAccion, TableroTactico,
    Unidad,
}; // la posición real vive ahí, no en este archivo
use crate::hex_grid::{HexCoord, TipoTerreno}; // coordenadas cúbicas (q, r, s) y su conversión a píxel
use crate::map_generator::generar_mapa_procedural;
use crate::pathfinding_system::calcular_ruta_hexagonal;
use bevy::prelude::*;
use bevy::window::PrimaryWindow; // `Transform` y cia. ya vienen en el prelude
use std::collections::HashSet;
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
// Component marcador para identificar y borrar los anillos de movimiento
#[derive(Component)]
pub struct IndicadorRango;

// Componente marcador para los puntos visuales que dibujan la ruta A*
#[derive(Component)]
pub struct IndicadorRuta;

/// Dimensiones de la barra de vida bajo cada ficha (doc 026): ancho 1.1·RADIO y alto 6 px.
const ANCHO_BARRA_VIDA: f32 = RADIO_HEXAGONO * 1.1;
const ALTO_BARRA_VIDA: f32 = 6.0;

/// Componente marcado para la parte coloreada que se encoge al recibir daño
#[derive(Component)]
pub struct BarraVidaRelleno;

/// Recurso con la casilla que el ratón tiene **debajo en el último clic**.
/// Lo escribe `detectar_clic_tablero` y lo leerán los sistemas que ejecutan
/// órdenes (paso 007: `mover_unidad_con_raton`); mientras no se pulse nada
/// vale `None`.
///
/// Se guarda aquí y no solo en el log porque un sistema que únicamente imprime
/// no se puede comprobar en un test: el recurso es el contrato observable.
#[derive(Resource, Default)]
pub struct CasillaBajoCursor(pub Option<HexCoord>);

/// Recurso que guarda la coordena hexagona actual bajo el cursor del ratón

#[derive(Resource, Default, Debug, PartialEq, Eq)]
pub struct HexagonHoverActual(pub Option<HexCoord>);

//
// 1. Sistema de arranque: pintar el suelo (Startup)
//

/// Genera las 61 casillas visuales del mapa procedural de campaña (disco
/// radio 4, semilla = nivel de campaña), cada una con el material de su bioma.
///
/// Los tres parámetros son accesos que Bevy presta al sistema:
///   * `commands`: cola de cambios estructurales (spawn). Encola; se aplica en
///     `ApplyDeferred` (ver `doc/conceptos/ecs/comandos-diferidos.md`).
///   * `meshes` / `materials`: los `Assets<T>` del motor. `add` sube el dato a la
///     GPU y devuelve un `Handle` (una referencia barata de clonar), así que las
///     61 casillas comparten **una** malla y **cinco** materiales de bioma en vez
///     de crear uno por casilla.
pub fn dibujar_tablero_inicial(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut tablero: ResMut<TableroTactico>,
    campana: Res<crate::save_system::DatosCampana>,
) {
    // Definimos las casillas donde aparecerán aliados y enemigos para que nunca sean Agua
    // Las 9 coordenadas del GDD 01 (5 aliadas + 4 enemigas): las enemigas son las zonas de la
    // oleada del doc 030 (plan 094), una por tropa de su tabla en GDD 05.
    let zonas_despliegue_seguras = vec![
        HexCoord::new(-2, 3), // Despliegue Aliado 1
        HexCoord::new(-1, 3), // Despliegue Aliado 2
        HexCoord::new(0, 3),  // Despliegue Aliado 3
        HexCoord::new(-3, 3), // Despliegue Aliado 4
        HexCoord::new(1, 2),  // Despliegue Aliado 5
        HexCoord::new(2, -3), // Despliegue Enemigo 1 (orco)
        HexCoord::new(1, -3), // Despliegue Enemigo 2 (trasgo)
        HexCoord::new(3, -3), // Despliegue Enemigo 3 (esqueleto)
        HexCoord::new(0, -2), // Despliegue Enemigo 4 (caudillo)
    ];

    // Usamos el nivel de mapa de la campaña como semilla (ej. Nivel 1 -> Semilla 1042)
    let semilla_mapa = (campana.nivel_mapa_actual as u64 + 1) * 1042;
    tablero.casillas = generar_mapa_procedural(4, semilla_mapa, &zonas_despliegue_seguras);

    // Preparamos la malla hexagonal y los colores por bioma
    let hex_mesh = meshes.add(RegularPolygon::new(RADIO_HEXAGONO * 0.95, 6));
    let mat_llanura = materials.add(Color::srgb(0.45, 0.68, 0.35)); // Verde hierba
    let mat_bosque = materials.add(Color::srgb(0.18, 0.42, 0.22)); // Verde bosque profundo
    let mat_montana = materials.add(Color::srgb(0.52, 0.50, 0.48)); // Gris roca
    let mat_agua = materials.add(Color::srgb(0.18, 0.45, 0.78)); // Azul río/lago

    let mat_casa = materials.add(Color::srgb(0.75, 0.55, 0.35));

    for (coord, terreno) in tablero.casillas.iter() {
        let pixel = coord.a_pixel(RADIO_HEXAGONO);
        let material = match terreno {
            TipoTerreno::Llanura => mat_llanura.clone(),
            TipoTerreno::Bosque => mat_bosque.clone(),
            TipoTerreno::Montana => mat_montana.clone(),
            TipoTerreno::Agua => mat_agua.clone(),
            TipoTerreno::Casa => mat_casa.clone(),
        };

        commands.spawn((
            CasillaVisual,
            Mesh2d(hex_mesh.clone()),
            MeshMaterial2d(material),
            Transform::from_xyz(pixel.x, pixel.y, 0.0),
        ));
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

pub fn actualizar_indicadores_rango(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materiales: ResMut<Assets<ColorMaterial>>,
    // 1. Consultamos los indicadores antiguos para borrarlos
    q_indicadores_viejos: Query<Entity, With<IndicadorRango>>,
    // 2. Consultamos las unidades y detectamos si alguna cambió su posición o sus PA
    q_unidades: Query<(Entity, &PosicionHex, &PuntosAccion, &PerfilCombate), With<Unidad>>,
    q_cambios: Query<
        Entity,
        (
            With<Unidad>,
            Or<(Changed<PosicionHex>, Changed<PuntosAccion>)>,
        ),
    >,
    cola: Res<ColaIniciativa>,
    tablero: Res<TableroTactico>,
    entorno: Res<EntornoBatalla>,
) {
    // Optimización: si ninguna unidad se movió ni gastó PA, y la cola no cambió, no hacemos nada
    if q_cambios.is_empty() && !cola.is_changed() && !entorno.is_changed() {
        // Traz: deja rastro en el log cada vez que el sistema se salta el trabajo.
        // Útil al depurar por qué los anillos de movimiento no se refrescan:
        // si esta línea aparece constantemente, es que nadie movió unidades,
        // no gastó PA ni cambió la cola de iniciativa.
        bevy::log::trace!(
            "indicadores de rango: sin cambios (posición/PA ni cola de iniciativa); nada que redibujar"
        );
        return;
    }
    // Limpiamos todos los indicadores del paso anterior
    for entidad_vieja in q_indicadores_viejos.iter() {
        commands.entity(entidad_vieja).despawn();
    }

    if cola.orden_unidades.is_empty() {
        // Traz: la cola de iniciativa está vacía, así que no hay ninguna unidad
        // cuyo rango highlighted se pueda dibujar. El sistema ya borró los anillos
        // del paso anterior, de modo que el tablero queda sin indicadores (estado
        // correcto: nadie está "en turno"). Aparece en el log cada vez que el
        // sistema se salta el dibujado, igual que la traza de arriba.
        bevy::log::trace!(
            "indicadores de rango: cola de iniciativa vacía; sin unidad activa que resaltar"
        );
        return;
    }
    // Obtenemos la unidad que tiene el turno actualmente
    let entidad_activa = cola.orden_unidades[cola.indice_actual];

    if let Ok((_, pos_actual, pa, perfil_activo)) = q_unidades.get(entidad_activa) {
        // Si no le quedan Puntos de Acción, no dibujamos ningún indicador
        if pa.actuales == 0 {
            // Traz: la unidad activa se quedó sin Puntos de Acción, así que no hay
            // rango que resaltar. El sistema ya borró los anillos del paso anterior,
            // de modo que el tablero queda sin indicadores (estado correcto: nadie
            // puede mover hasta que el turno pase a otra unidad). Igual que las
            // otras dos trazas, aparece en el log cada vez que el sistema se salta
            // el dibujado y sirve para depurar por qué no se refrescan los anillos.
            bevy::log::trace!(
                "indicadores de rango: la unidad activa ya no tiene PA; sin anillos que dibujar"
            );
            return;
        }
        // Creamos la geometría de un anillo hexagonal (radio interior, radio exterior)
        let anillo_hex = meshes.add(Annulus::new(RADIO_HEXAGONO * 0.65, RADIO_HEXAGONO * 0.82));

        let color_mover = materiales.add(Color::srgba(0.1, 0.85, 0.95, 0.55)); // Cian
        let color_atacar = materiales.add(Color::srgba(0.95, 0.2, 0.2, 0.70));

        // 1. Anillos CIAN de movimiento: solo vecinos vacíos (radio 1)
        for vecino in pos_actual.0.obtener_todos_los_vecinos() {
            if !tablero.casillas.contains_key(&vecino) {
                continue;
            }
            let ocupante = q_unidades
                .iter()
                .find(|(e, pos, _, _)| *e != entidad_activa && pos.0 == vecino);

            if ocupante.is_none() {
                let pixel = vecino.a_pixel(RADIO_HEXAGONO);
                commands.spawn((
                    IndicadorRango,
                    Mesh2d(anillo_hex.clone()),
                    MeshMaterial2d(color_mover.clone()),
                    Transform::from_xyz(pixel.x, pixel.y, 5.0),
                ));
            }
        }
        // 2. Anillos ROJOS de ataque: todo enemigo dentro del ALCANCE EFECTIVO de la
        //    activa (doc 014 §3: la lógica y la UX nunca discrepan — de noche o con
        //    Niebla los arqueros recortan a 1 casilla, igual que valida
        //    `sistema_movimiento_tactico`; cableado en el plan 063).
        //    obtener_casillas_en_rango excluye el centro, así que la casilla propia
        //    nunca se pinta. Con rango 1 —o de día— el recorte es inocuo y el
        //    comportamiento degenera al viejo (solo el enemigo adyacente).
        let rango_efectivo = entorno.calcular_rango_efectivo(perfil_activo.rango_ataque);
        for casilla_alcance in pos_actual.0.obtener_casillas_en_rango(rango_efectivo) {
            if !tablero.casillas.contains_key(&casilla_alcance) {
                continue;
            }
            let hay_enemigo = q_unidades.iter().any(|(e, pos, _, perfil)| {
                e != entidad_activa  // sin el * : .any() pasa el ítem por valor (Entity es Copy), .find() recibe &Item
                    && pos.0 == casilla_alcance
                    && perfil.bando_jugador != perfil_activo.bando_jugador
            });
            if hay_enemigo {
                let pixel = casilla_alcance.a_pixel(RADIO_HEXAGONO);
                commands.spawn((
                    IndicadorRango,
                    Mesh2d(anillo_hex.clone()),
                    MeshMaterial2d(color_atacar.clone()),
                    Transform::from_xyz(pixel.x, pixel.y, 5.0),
                ));
            }
        }
    }
}

/// Sistema Update: Rastrea el cursor y previsualiza la ruta A* antes de hacer
pub fn actualizar_previsualizacion_ruta(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform)>,
    mut hover_actual: ResMut<HexagonHoverActual>,
    q_ruta_vieja: Query<Entity, With<IndicadorRuta>>,
    q_unidades: Query<(Entity, &PosicionHex, &PuntosAccion, &PerfilCombate)>,
    cola: Res<ColaIniciativa>,
    tablero: Res<TableroTactico>,
    entorno: Res<EntornoBatalla>,
) {
    // 1. Obtenemos la posición del curos en la ventana

    let Ok(window) = windows.single() else {
        return;
    };
    let Some(cursor_pos) = window.cursor_position() else {
        return;
    };
    let Ok((camera, camera_transform)) = camera_q.single() else {
        return;
    };

    // Convertimos pixeles de pantalla a coordenadas del mundo 2D y luego a HexCoord
    let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) else {
        return;
    };

    let hex_bajo_raton = HexCoord::desde_pixel(world_pos, RADIO_HEXAGONO);

    let nuevo_hover = if tablero.casillas.contains_key(&hex_bajo_raton) {
        Some(hex_bajo_raton)
    } else {
        None
    };

    // Optimización: Si el ratón sigue en el mismo hexagono y la cola no cambio
    if hover_actual.0 == nuevo_hover && !cola.is_changed() {
        return;
    }
    hover_actual.0 = nuevo_hover;

    // 2. Limpiamos los puntos de ruta del hexagono anterior

    for entidad in q_ruta_vieja.iter() {
        commands.entity(entidad).despawn();
    }

    let Some(destino) = nuevo_hover else {
        return;
    };
    if cola.orden_unidades.is_empty() {
        return;
    }

    let entidad_activa = cola.orden_unidades[cola.indice_actual];
    let Ok((_, pos_actual, pa, perfil_activo)) = q_unidades.get(entidad_activa) else {
        return;
    };

    // Si es turno de la IA o el cursor está sobre la propia unidad, no dibujamos ruta
    if !perfil_activo.bando_jugador || destino == pos_actual.0 {
        return;
    }

    // 3. Recopilamos casillas ocupadas por otras unidades
    let mut ocupadas = HashSet::new();
    for (ent, pos, _, _) in q_unidades.iter() {
        if ent != entidad_activa {
            ocupadas.insert(pos.0);
        }
    }

    // 4. Calculamos la ruta con A* y dibujamos los marcadores
    if let Some((ruta, coste_pa)) =
        calcular_ruta_hexagonal(pos_actual.0, destino, &tablero, &entorno, &ocupadas)
    {
        // Verde brillante si alcanza con los PA actuales; Naranja si falta energia
        let color_ruta = if pa.actuales >= coste_pa {
            materials.add(Color::srgba(0.2, 0.95, 0.45, 0.80))
        } else {
            materials.add(Color::srgba(0.95, 0.55, 0.15, 0.70))
        };

        let punto_paso = meshes.add(Circle::new(RADIO_HEXAGONO * 0.18));
        let punto_meta = meshes.add(Circle::new(RADIO_HEXAGONO * 0.28));

        // Saltamos el indice 0: es la casilla donde ya esta parada la unidad
        for (i, paso) in ruta.iter().enumerate().skip(1) {
            let pixel = paso.a_pixel(RADIO_HEXAGONO);
            let malla = if i == ruta.len() - 1 {
                punto_meta.clone() // El destino final lleva un circulo un poco mas grande
            } else {
                punto_paso.clone()
            };

            commands.spawn((
                IndicadorRuta,
                Mesh2d(malla),
                MeshMaterial2d(color_ruta.clone()),
                Transform::from_xyz(pixel.x, pixel.y, 6.0), // Capa 6: encima de los anillos cian
            ));
        }
    }
}

/// Sistema Update (doc 026 §1): detecta unidades recién creadas (`Added<Unidad>`) y les
/// engancha su barra de vida — fondo oscuro fijo y relleno proporcional a `vida_actual /
/// vida_maxima` — como **hijas** de la ficha, así viajan pegadas cuando la mueve
/// `sincronizar_visuales_unidades`.
pub fn agregar_barras_vida_unidades(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materiales: ResMut<Assets<ColorMaterial>>,
    q_nuevas_unidades: Query<(Entity, &Estadisticas), Added<Unidad>>,
) {
    if q_nuevas_unidades.is_empty() {
        return;
    }

    let malla_barra = meshes.add(Rectangle::new(ANCHO_BARRA_VIDA, ALTO_BARRA_VIDA));
    let mat_fondo = materiales.add(Color::srgba(0.1, 0.1, 0.1, 0.85));

    for (entidad_unidad, stats) in q_nuevas_unidades.iter() {
        // `.max(1)` evita dividir por cero y el `clamp` recorta porcentajes fuera de [0, 1]
        let porcentaje =
            (stats.vida_actual as f32 / stats.vida_maxima.max(1) as f32).clamp(0.0, 1.0);
        let mat_inicial = materiales.add(obtener_color_salud(porcentaje));
        // Vaciado de derecha a izquierda: el relleno se escala en X y se desplaza la mitad
        // del hueco restante para que quede anclado a la izquierda (doc 026 §1).
        let offset_x = -(ANCHO_BARRA_VIDA * (1.0 - porcentaje)) * 0.5;

        // Acoplamos el fondo y el relleno como hijos de la ficha de la unidad
        commands.entity(entidad_unidad).with_children(|parent| {
            // 1. Fondo oscuro de la barra (debajo de la ficha)
            parent.spawn((
                Mesh2d(malla_barra.clone()),
                MeshMaterial2d(mat_fondo.clone()),
                Transform::from_xyz(0.0, -RADIO_HEXAGONO * 0.58, 1.0),
            ));

            // 2. Barra de relleno frontal proporcional a la vida actual
            parent.spawn((
                BarraVidaRelleno,
                Mesh2d(malla_barra.clone()),
                MeshMaterial2d(mat_inicial),
                Transform::from_xyz(offset_x, -RADIO_HEXAGONO * 0.58, 2.0)
                    .with_scale(Vec3::new(porcentaje, 1.0, 1.0)),
            ));
        });
    }
}

/// Función auxiliar que devuelve Verde, Amarillo o Rojo según el porcentaje de salud
/// (semáforo del doc 026: verde > 50 %, amarillo 25–50 %, rojo < 25 %).
fn obtener_color_salud(porcentaje: f32) -> Color {
    if porcentaje > 0.5 {
        Color::srgb(0.2, 0.9, 0.3) // Verde saludable
    } else if porcentaje > 0.25 {
        Color::srgb(0.95, 0.8, 0.15) // Amarillo advertencia
    } else {
        Color::srgb(0.95, 0.2, 0.2) // Rojo crítico
    }
}

/// Sistema Update (doc 026 §2): ajusta el tamaño y el color de la barra cuando cambia la vida
/// de la unidad (`Changed<Estadisticas>`).
pub fn actualizar_barras_vida(
    q_unidades_modificadas: Query<
        (&Estadisticas, &Children),
        (With<Unidad>, Changed<Estadisticas>),
    >,
    mut q_barras: Query<(&mut Transform, &MeshMaterial2d<ColorMaterial>), With<BarraVidaRelleno>>,
    mut materiales: ResMut<Assets<ColorMaterial>>,
) {
    for (stats, hijos) in q_unidades_modificadas.iter() {
        // `.max(1)` evita dividir por cero y el `clamp` recorta porcentajes fuera de [0, 1]
        let porcentaje =
            (stats.vida_actual as f32 / stats.vida_maxima.max(1) as f32).clamp(0.0, 1.0);
        let nuevo_color = obtener_color_salud(porcentaje);
        // Vaciado de derecha a izquierda: el relleno se escala en X y se desplaza la mitad
        // del hueco restante para que quede anclado a la izquierda (doc 026 §1).
        let offset_x = -(ANCHO_BARRA_VIDA * (1.0 - porcentaje)) * 0.5;

        // Buscamos entre los hijos de la unidad aquel que tenga el marcador
        // `BarraVidaRelleno` (solo el relleno; el fondo no se toca).
        for hijo in hijos.iter() {
            if let Ok((mut transform, mat_handle)) = q_barras.get_mut(hijo) {
                transform.scale.x = porcentaje;
                transform.translation.x = offset_x;

                if let Some(mut material) = materiales.get_mut(&mat_handle.0) {
                    material.color = nuevo_color;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment_system::{ClimaActual, MomentoDia};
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
            .init_resource::<TableroTactico>()
            // Desde el plan 078: `dibujar_tablero_inicial` pide `Res<DatosCampana>`
            // para derivar la semilla del mapa procedural; sin el recurso Bevy
            // rechaza el sistema al validar sus parámetros.
            .init_resource::<crate::save_system::DatosCampana>();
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

    /// El mapa procedural de campaña (disco radio 4, semilla 1042) genera
    /// exactamente 61 casillas visuales: una entidad `CasillaVisual` por casilla
    /// del mapa logico, sin duplicados ni sobrantes.
    #[test]
    fn dibujar_tablero_genera_sesenta_y_una_casillas() {
        let mut app = tablero_listo();
        let mut query = app.world_mut().query::<&CasillaVisual>();
        assert_eq!(query.iter(app.world()).len(), 61);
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
        assert_eq!(query.iter(app.world()).len(), 61);
    }

    /// Las 61 casillas caen justo sobre los píxeles de `a_pixel(RADIO_HEXAGONO)`
    /// (suelo en Z = 0) y cubren el disco radio 4 exacto sin duplicados.
    #[test]
    fn casillas_en_posiciones_pixel_esperadas() {
        let mut app = tablero_listo();
        for r in -4..=4 {
            for q in (-4 - r).max(-4)..=(4 - r).min(4) {
                assert!(
                    casilla_en(&mut app, HexCoord::new(q, r)),
                    "falta casilla en hex (q={q}, r={r})"
                );
            }
        }
        let mut query = app.world_mut().query::<(&CasillaVisual, &Transform)>();
        let mut n = 0;
        for (_, t) in query.iter(app.world()) {
            assert!(
                casi_iguales(t.translation.z, 0.0),
                "el suelo debe quedar en Z=0"
            );
            n += 1;
        }
        assert_eq!(n, 61, "el disco radio 4 cubre la rejilla exacta");
    }

    /// Cada loseta pinta el material de su bioma: el color del `MeshMaterial2d`
    /// coincide con el `TipoTerreno` que el mapa logico tiene bajo su `Transform`
    /// (el suelo espeja el mapa, no inventa biomas).
    #[test]
    fn cada_bioma_pinta_su_material() {
        let mut app = tablero_listo();
        let color_esperado = |terreno: &TipoTerreno| match terreno {
            TipoTerreno::Llanura => Color::srgb(0.45, 0.68, 0.35),
            TipoTerreno::Bosque => Color::srgb(0.18, 0.42, 0.22),
            TipoTerreno::Montana => Color::srgb(0.52, 0.50, 0.48),
            TipoTerreno::Agua => Color::srgb(0.18, 0.45, 0.78),
            TipoTerreno::Casa => Color::srgb(0.75, 0.55, 0.35),
        };
        let mut query = app
            .world_mut()
            .query::<(&CasillaVisual, &MeshMaterial2d<ColorMaterial>, &Transform)>();
        let materials = app.world().resource::<Assets<ColorMaterial>>();
        let tablero = app.world().resource::<TableroTactico>();
        let mut n = 0;
        for (_, material, t) in query.iter(app.world()) {
            let coord =
                HexCoord::desde_pixel(Vec2::new(t.translation.x, t.translation.y), RADIO_HEXAGONO);
            let terreno = tablero.casillas.get(&coord).unwrap_or_else(|| {
                panic!(
                    "la loseta ({}, {}) no tiene casilla logica debajo",
                    coord.q, coord.r
                )
            });
            let color = materials
                .get(&material.0)
                .expect("material registrado")
                .color;
            assert_eq!(
                color,
                color_esperado(terreno),
                "la loseta ({}, {}) pinta el material de su bioma",
                coord.q,
                coord.r
            );
            n += 1;
        }
        assert_eq!(n, 61, "una loseta por casilla del mapa logico");
    }

    /// Los 61 hexagonos comparten una unica `Handle<Mesh>`: la geometria se crea
    /// una sola vez en la GPU (paso 005), no una por casilla.
    #[test]
    fn las_sesenta_y_una_casillas_comparten_malla() {
        let mut app = tablero_listo();
        let mut query = app.world_mut().query::<(&CasillaVisual, &Mesh2d)>();
        let mut iter = query.iter(app.world());
        let primera = iter.next().expect("el tablero tiene casillas").1.0.id();
        assert_eq!(iter.count(), 60);
        let mut query = app.world_mut().query::<(&CasillaVisual, &Mesh2d)>();
        for (_, malla) in query.iter(app.world()) {
            assert_eq!(malla.0.id(), primera);
        }
    }

    /// El 007: `dibujar_tablero_inicial` no solo pinta — rellena el mapa logico
    /// (`TableroTactico`), que es lo que valida `sistema_movimiento_tactico` al
    /// aceptar un destino. Desde el plan 078 ese mapa es el procedural de campaña
    /// (semilla 1042 = nivel 1): 61 casillas repartidas 21 Llanura / 21 Bosque /
    /// 13 Montaña / 6 Agua, con las 9 zonas seguras del GDD 01 (5 aliadas + 4
    /// enemigas de la oleada del doc 030) en Llanura.
    #[test]
    fn dibujar_tablero_rellena_el_mapa_logico() {
        let app = tablero_listo();
        let tablero = app.world().resource::<TableroTactico>();
        assert_eq!(
            tablero.casillas.len(),
            61,
            "el mapa procedural es el disco radio 4 (3·4² + 3·4 + 1 = 61)"
        );
        let mut recuento = [0; 4]; // Llanura, Bosque, Montana, Agua
        for terreno in tablero.casillas.values() {
            match terreno {
                TipoTerreno::Llanura => recuento[0] += 1,
                TipoTerreno::Bosque => recuento[1] += 1,
                TipoTerreno::Montana => recuento[2] += 1,
                TipoTerreno::Agua => recuento[3] += 1,
                other => panic!("termino fuera del mapa procedural: {other:?}"),
            }
        }
        assert_eq!(
            recuento,
            [21, 21, 13, 6],
            "reparto de biomas del mapa de campaña con las 9 zonas seguras del GDD 01"
        );
        // Las 9 coordenadas del GDD 01: 5 aliadas y las 4 enemigas donde la
        // oleada del doc 030 despliega a su tropa (orco, trasgo, esqueleto,
        // caudillo — ver GDD 05).
        for zona in [
            HexCoord::new(-2, 3),
            HexCoord::new(-1, 3),
            HexCoord::new(0, 3),
            HexCoord::new(-3, 3),
            HexCoord::new(1, 2),
            HexCoord::new(2, -3),
            HexCoord::new(1, -3),
            HexCoord::new(3, -3),
            HexCoord::new(0, -2),
        ] {
            assert_eq!(
                tablero.casillas.get(&zona),
                Some(&TipoTerreno::Llanura),
                "la zona segura ({}, {}) nunca es Agua",
                zona.q,
                zona.r
            );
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

    use bevy::camera::{
        Camera2d, OrthographicProjection, Projection, RenderTargetInfo, ScalingMode,
    };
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
            .add_systems(Update, (detectar_clic_tablero, espia_ordenes).chain());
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

        assert!(
            ordenes(&app).is_empty(),
            "sin ventana no hay cursor que leer"
        );
    }

    /// Igualmente con la camara: sin `(&Camera, &GlobalTransform)` la orden se ignora.
    #[test]
    fn clic_sin_camara_no_emite_orden() {
        let mut app = app_clic();
        con_ventana(&mut app);
        cursor_en(&mut app, Some(Vec2::new(640.0, 360.0)));
        pulsar_izquierda(&mut app);

        app.update();

        assert!(
            ordenes(&app).is_empty(),
            "sin camara no hay ventana -> mundo"
        );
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

        assert!(
            ordenes(&app).is_empty(),
            "sin cursor no hay destino que emitir"
        );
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

    // ---- Bloque 4: `actualizar_indicadores_rango` (Update) -------------------
    //
    // Docs 008/013: anillos de la unidad activa. El sistema limpia los
    // `IndicadorRango` del paso anterior y, si hubo trabajo que hacer
    // (`Changed<PosicionHex>`/`Changed<PuntosAccion>` o la cola cambio), dibuja
    // dos capas: anillos CIAN en los vecinos vacios (caminar, radio 1) y anillos
    // ROJOS en todo enemigo dentro del ALCANCE EFECTIVO de la activa (bucle 2 del
    // sistema: disco por rango del doc 013, recorte nocturno del 014 §3 cableado
    // en el plan 063). Las cuatro salidas limpias (ruta rapida, cola vacia, sin PA
    // y casillas fuera del mapa) son el contrato que fija este bloque; el disco
    // rojo por rango se fija en el bloque 4.c.

    /// App con el sistema de indicadores montado: el Startup de `tablero_listo`
    /// rellena el mapa logico procedural (disco radio 4), aqui se suma la cola de
    /// iniciativa vacia y
    /// `EntornoBatalla` — el sistema lo firma desde el plan 062 (la guarda pasa a
    /// `q_cambios.is_empty() && !cola.is_changed() && !entorno.is_changed()`).
    /// Arranca en Día·Despejado, donde el alcance efectivo coincide con el rango
    /// crudo, así que las cifras de los bloques 4/4.b/4.c no cambian con este
    /// recurso (desde el 063 los anillos pintan el alcance efectivo).
    fn app_indicadores() -> App {
        let mut app = tablero_listo();
        app.init_resource::<ColaIniciativa>()
            .init_resource::<EntornoBatalla>()
            .add_systems(Update, actualizar_indicadores_rango);
        app
    }

    /// Spawnea una unidad con sus PA y la deja como unidad **con el turno** en la
    /// cola de iniciativa (`indice_actual = 0`). Lleva `PerfilCombate` del bando
    /// jugador: la Query del sistema lo exige a todas las unidades y lee el bando
    /// de la activa para colorear los anillos.
    fn unidad_en(app: &mut App, coord: HexCoord, pa: u32) -> Entity {
        unidad_en_con_rango(app, coord, pa, 1)
    }

    /// Variante con `rango_ataque` a mano (doc 013): la usan los tests del bloque
    /// 4.c para levantar activas arqueras (rango 2) cuyo disco rojo llega más
    /// lejos que la vecindad.
    fn unidad_en_con_rango(app: &mut App, coord: HexCoord, pa: u32, rango_ataque: u32) -> Entity {
        let entidad = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(coord),
                PuntosAccion {
                    actuales: pa,
                    maximos: 3,
                },
                perfil_con_rango(true, rango_ataque),
            ))
            .id();
        let mut cola = app.world_mut().resource_mut::<ColaIniciativa>();
        cola.orden_unidades = vec![entidad];
        cola.indice_actual = 0;
        entidad
    }

    /// Perfil de combate con alcance personalizado (doc 013): lo usan los tests
    /// del bloque 4.c para fijar el disco rojo de la activa sin tocar los demás
    /// tests.
    fn perfil_con_rango(bando_jugador: bool, rango_ataque: u32) -> PerfilCombate {
        PerfilCombate {
            dano_base: 10,
            defensa_base: 5,
            rango_ataque,
            rasgos: vec![],
            bando_jugador,
        }
    }

    /// Perfil de combate de prueba (cuerpo a cuerpo, alcance 1): igual que el de
    /// `game_systems::tests`; delega en `perfil_con_rango`. El sistema lee
    /// `bando_jugador` (color por ocupante) y `rango_ataque` (disco rojo del
    /// CASO A del movimiento); la resolución del daño vive en la batería de
    /// combate. No deriva `Default`: los 5 campos se construyen a mano.
    fn perfil(bando_jugador: bool) -> PerfilCombate {
        perfil_con_rango(bando_jugador, 1)
    }

    /// Spawnea una **ficha ocupante** (`Unidad + PosicionHex + PuntosAccion +
    /// perfil`) sin tocar la cola: las fichas aliadas/enemigas que ocupan un
    /// vecino en los tests del indicador por bando.
    fn ficha_en(app: &mut App, coord: HexCoord, pa: u32, bando_jugador: bool) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                PosicionHex(coord),
                PuntosAccion {
                    actuales: pa,
                    maximos: 3,
                },
                perfil(bando_jugador),
            ))
            .id()
    }

    /// Los anillos clasificados por color del material: `(cian, rojo)`. Un tercer
    /// color es un error de test (el sistema solo registra esos dos).
    fn anillos_por_color(app: &mut App) -> (Vec<Vec3>, Vec<Vec3>) {
        const CIAN: Color = Color::srgba(0.1, 0.85, 0.95, 0.55);
        const ROJO: Color = Color::srgba(0.95, 0.2, 0.2, 0.70);
        let mut query =
            app.world_mut()
                .query::<(&IndicadorRango, &Transform, &MeshMaterial2d<ColorMaterial>)>();
        let mut cian = vec![];
        let mut rojo = vec![];
        for (_, transform, material) in query.iter(app.world()) {
            let color = app
                .world()
                .resource::<Assets<ColorMaterial>>()
                .get(material.0.id())
                .expect("material registrado")
                .color;
            if color == CIAN {
                cian.push(transform.translation);
            } else if color == ROJO {
                rojo.push(transform.translation);
            } else {
                panic!("anillo de un color inesperado: {color:?}");
            }
        }
        (cian, rojo)
    }

    /// Los `Transform` de todas las entidades con `IndicadorRango`.
    fn posiciones_anillos(app: &mut App) -> Vec<Vec3> {
        let mut query = app.world_mut().query::<(&IndicadorRango, &Transform)>();
        query
            .iter(app.world())
            .map(|(_, t)| t.translation)
            .collect()
    }

    /// Las **entidades** de todos los anillos (bloque 4.d): la reconstrucción por
    /// cambio de entorno se prueba por identidad, no por posición — los anillos
    /// viejos se despawnean y nacen otros nuevos en las mismas casillas, así que
    /// contar no basta. `Entity` lleva generación, por eso compararlas es estable
    /// aunque Bevy recicle el slot de un despawn.
    fn entidades_anillos(app: &mut App) -> Vec<Entity> {
        let mut query = app.world_mut().query::<(Entity, &IndicadorRango)>();
        query.iter(app.world()).map(|(e, _)| e).collect()
    }

    /// Ruta rapida: si nada cambio (posiciones, PA ni cola), el sistema sale sin
    /// tocar nada — un `IndicadorRango` preexistente sobrevive intacto.
    #[test]
    fn sin_cambios_no_redibuja_anillos() {
        let mut app = app_indicadores();
        app.update(); // fotograma 1: consume el "cambio" de la cola recien creada
        app.update(); // fotograma 2: ya no hay nada senalado como changed

        // Un anillo "superviviente" pintado a mano, como dejarian los sistemas
        // animados que convivan (doc 042): la ruta rapida no lo puede pisar.
        app.world_mut()
            .spawn((IndicadorRango, Transform::from_xyz(1.0, 2.0, 5.0)));
        app.update();

        assert_eq!(
            posiciones_anillos(&mut app).len(),
            1,
            "sin cambios el sistema no crea ni borra nada"
        );
    }

    /// Mutar `PosicionHex` (lo que hace el movimiento tactico) reconstruye los
    /// anillos alrededor de la nueva posicion: los 6 viejos se despawnean y nacen
    /// los 6 nuevos (si no se limpiaran, quedarian 10).
    #[test]
    fn cambio_de_posicion_reconstruye_anillos_alrededor() {
        let mut app = app_indicadores();
        let unidad = unidad_en(&mut app, HexCoord::new(0, 1), 2);
        app.update();

        // (0,1) dentro del disco procedural: sus 6 vecinas existen todas
        let antes = posiciones_anillos(&mut app);
        assert_eq!(antes.len(), 6, "la unidad activa rodea sus 6 vecinos");
        for t in &antes {
            assert!(
                casi_iguales(t.z, 5.0),
                "los anillos van entre el suelo (0) y la ficha (10)"
            );
        }

        app.world_mut().get_mut::<PosicionHex>(unidad).unwrap().0 = HexCoord::new(1, 1);
        app.update();

        // Los 6 vecinos de (1,1) — (2,1) (2,0) (1,0) (0,1) (0,2) (1,2) — existen
        // todos en el disco radio 4. Si los 6 viejos no se hubieran despawneado,
        // quedarian 10 (los conjuntos comparten (1,0) y (0,2)).
        let despues = posiciones_anillos(&mut app);
        assert_eq!(
            despues.len(),
            6,
            "los anillos viejos se despawnean y nacen los 6 vecinos de (1,1)"
        );
        for vecino in [
            HexCoord::new(2, 1),
            HexCoord::new(2, 0),
            HexCoord::new(1, 0),
            HexCoord::new(0, 1),
            HexCoord::new(0, 2),
            HexCoord::new(1, 2),
        ] {
            let pixel = vecino.a_pixel(RADIO_HEXAGONO);
            assert!(
                despues
                    .iter()
                    .any(|t| casi_iguales(t.x, pixel.x) && casi_iguales(t.y, pixel.y)),
                "falta el anillo sobre el vecino ({}, {})",
                vecino.q,
                vecino.r
            );
        }
    }

    /// Cola de iniciativa vacia: nadie tiene el turno, asi que el sistema borra
    /// los anillos del paso anterior y no dibuja ninguno.
    #[test]
    fn cola_vacia_solo_limpia_sin_dibujar() {
        let mut app = app_indicadores();
        // La unidad existe y tiene PA, pero no esta en la cola: no hay turno.
        app.world_mut().spawn((
            Unidad,
            PosicionHex(HexCoord::new(1, 1)),
            PuntosAccion {
                actuales: 2,
                maximos: 3,
            },
            perfil(true),
        ));
        // Anillos "viejos" de un paso anterior, que deben desaparecer.
        app.world_mut()
            .spawn((IndicadorRango, Transform::from_xyz(0.0, 0.0, 5.0)));

        app.update();

        assert!(
            posiciones_anillos(&mut app).is_empty(),
            "cola vacia: se limpia todo y no se dibuja nada"
        );
    }

    /// La unidad activa se quedo sin PA: tampoco hay rango que resaltar — solo
    /// limpieza, sin anillos nuevos.
    #[test]
    fn unidad_activa_sin_pa_solo_limpia() {
        let mut app = app_indicadores();
        unidad_en(&mut app, HexCoord::new(1, 1), 0);
        app.world_mut()
            .spawn((IndicadorRango, Transform::from_xyz(0.0, 0.0, 5.0)));

        app.update();

        assert!(
            posiciones_anillos(&mut app).is_empty(),
            "sin PA no hay rango que highlight"
        );
    }

    /// Solo se dibujan los vecinos que existen en el mapa logico: una unidad en el
    /// borde (4,0) genera 3 anillos, no 6, y cada uno cae sobre una casilla real.
    #[test]
    fn vecinos_fuera_del_mapa_se_filtran() {
        let mut app = app_indicadores();
        unidad_en(&mut app, HexCoord::new(4, 0), 2);

        app.update();

        let posiciones = posiciones_anillos(&mut app);
        assert_eq!(
            posiciones.len(),
            3,
            "de los 6 vecinos de (4,0), solo (3,0), (4,-1) y (3,1) existen en el disco radio 4"
        );
        let tablero = app.world().resource::<TableroTactico>();
        for t in &posiciones {
            let casilla = HexCoord::desde_pixel(Vec2::new(t.x, t.y), RADIO_HEXAGONO);
            assert!(
                tablero.casillas.contains_key(&casilla),
                "el anillo ({}, {}) cae fuera del mapa",
                t.x,
                t.y
            );
        }
    }

    /// Todos los anillos de movimiento comparten un unico `Handle<Mesh>` y un
    /// unico `Handle<ColorMaterial>` con el cian semitransparente del contrato
    /// (la geometria y el material se suben una vez, no uno por anillo). Desde
    /// el WIP por bando hay dos materiales registrados (cian mover / rojo
    /// atacar), pero con los 6 vecinos vacios solo se usa el cian.
    #[test]
    fn anillos_comparten_malla_y_material() {
        let mut app = app_indicadores();
        unidad_en(&mut app, HexCoord::new(0, 1), 2);

        app.update();

        let mut query = app
            .world_mut()
            .query::<(&IndicadorRango, &Mesh2d, &MeshMaterial2d<ColorMaterial>)>();
        let mut iter = query.iter(app.world());
        let primera = iter.next().expect("la unidad activa genera anillos");
        let malla = primera.1.0.id();
        let material = primera.2.0.id();
        let mut n = 1;
        for (_, m, mat) in iter {
            assert_eq!(m.0.id(), malla, "todos los anillos usan la misma malla");
            assert_eq!(
                mat.0.id(),
                material,
                "todos los anillos usan el mismo material"
            );
            n += 1;
        }
        assert_eq!(n, 6, "(1,1) tiene sus 6 vecinas dentro del mapa");

        let color = app
            .world()
            .resource::<Assets<ColorMaterial>>()
            .get(material)
            .expect("material registrado")
            .color;
        assert_eq!(
            color,
            Color::srgba(0.1, 0.85, 0.95, 0.55),
            "cian semitransparente del indicador de rango"
        );
    }

    // ---- Bloque 4.b: indicadores por bando (WIP del plan 045) --------------
    //
    // El sistema mira quien ocupa cada vecino: vacio -> anillo cian (mover),
    // enemigo -> anillo rojo (atacar), aliado -> sin anillo (bloqueado,
    // coherente con el CASO C del movimiento). Desde el 013 el rojo ya no sale
    // de un match de vecinos sino del bucle de rango (4.c): con rango 1 el
    // resultado sobre el vecino enemigo es el mismo. Escala comun: activa en
    // (0,1) con PA 2 — sus 6 vecinas existen todas en el disco procedural.

    /// Un ALIADO ocupa un vecino: esa casilla NO recibe anillo (movimiento la
    /// va a bloquear) y las demas 5 vecinas vacias siguen en cian. Sin este
    /// contrato, el tablero sugeriria movimientos que el movimiento rechaza.
    #[test]
    fn vecino_aliado_bloquea_el_anillo() {
        let mut app = app_indicadores();
        unidad_en(&mut app, HexCoord::new(0, 1), 2);
        ficha_en(&mut app, HexCoord::new(1, 1), 2, true); // aliado al Noreste (dir 0)

        app.update();

        let (cian, rojo) = anillos_por_color(&mut app);
        assert_eq!(
            cian.len(),
            5,
            "las 5 vecinas vacias mantienen su anillo cian"
        );
        assert!(
            rojo.is_empty(),
            "un aliado jamas pinta rojo (eso es de enemigos)"
        );
        let aliada = HexCoord::new(1, 1).a_pixel(RADIO_HEXAGONO);
        assert!(
            !posiciones_anillos(&mut app)
                .iter()
                .any(|t| casi_iguales(t.x, aliada.x) && casi_iguales(t.y, aliada.y)),
            "la casilla del aliado no recibe anillo: esta bloqueada"
        );
    }

    /// Un ENEMIGO ocupa un vecino: esa casilla recibe el anillo ROJO de ataque
    /// (color exacto) y las 5 vecinas vacias siguen en cian. Con rango 1 el
    /// disco rojo del sistema (bucle 2, doc 013) degrada a este caso: si la
    /// guarda de bando fallara, el jugador caminaria sobre enemigos o atacaria
    /// a los suyos a la vista.
    #[test]
    fn vecino_enemigo_recibe_anillo_rojo() {
        let mut app = app_indicadores();
        unidad_en(&mut app, HexCoord::new(0, 1), 2);
        ficha_en(&mut app, HexCoord::new(1, 1), 2, false); // enemiga al Noreste (dir 0)

        app.update();

        let (cian, rojo) = anillos_por_color(&mut app);
        assert_eq!(cian.len(), 5, "las 5 vecinas vacias siguen en cian");
        assert_eq!(rojo.len(), 1, "exactamente un anillo rojo: el de ataque");
        let enemiga = HexCoord::new(1, 1).a_pixel(RADIO_HEXAGONO);
        assert!(
            rojo.iter()
                .any(|t| casi_iguales(t.x, enemiga.x) && casi_iguales(t.y, enemiga.y)),
            "el rojo cae sobre la casilla de la enemiga"
        );
    }

    /// Los tres desenlaces en un solo fotograma: aliado en (1,0), enemiga en
    /// (0,0) -> 4 cian + 1 rojo sobre la enemiga y nada sobre el aliado. Los dos
    /// bucles del sistema (cian por vecindad, rojo por rango) tienen que
    /// clasificar cada casilla de forma independiente.
    #[test]
    fn aliado_y_enemigo_juntos_recalculan_el_rango() {
        let mut app = app_indicadores();
        unidad_en(&mut app, HexCoord::new(0, 1), 2);
        ficha_en(&mut app, HexCoord::new(1, 0), 2, true); // aliado al Este (dir 1)
        ficha_en(&mut app, HexCoord::new(0, 0), 2, false); // enemiga al Sureste (dir 2)

        app.update();

        let (cian, rojo) = anillos_por_color(&mut app);
        assert_eq!(cian.len(), 4, "6 vecinas - 1 aliada - 1 enemiga = 4 cian");
        assert_eq!(rojo.len(), 1, "un solo anillo rojo: el de la enemiga");
        let enemiga = HexCoord::new(0, 0).a_pixel(RADIO_HEXAGONO);
        assert!(
            rojo.iter()
                .any(|t| casi_iguales(t.x, enemiga.x) && casi_iguales(t.y, enemiga.y)),
            "el rojo cae sobre (0,0), la casilla de la enemiga"
        );
        let aliado = HexCoord::new(1, 0).a_pixel(RADIO_HEXAGONO);
        assert!(
            !posiciones_anillos(&mut app)
                .iter()
                .any(|t| casi_iguales(t.x, aliado.x) && casi_iguales(t.y, aliado.y)),
            "la casilla del aliado queda sin anillo"
        );
    }

    /// Contrato de rendimiento ampliado del WIP: con anillos de los dos bandos,
    /// TODOS comparten un unico `Handle<Mesh>` (la geometria se sube una vez),
    /// pero hay exactamente dos `Handle<ColorMaterial>` con los colores exactos
    /// de mover (cian) y atacar (rojo).
    #[test]
    fn anillos_rojo_y_cian_comparten_malla_y_materiales_distintos() {
        let mut app = app_indicadores();
        unidad_en(&mut app, HexCoord::new(0, 1), 2);
        ficha_en(&mut app, HexCoord::new(1, 0), 2, true); // aliado al Este (dir 1)
        ficha_en(&mut app, HexCoord::new(0, 0), 2, false); // enemiga al Sureste (dir 2)

        app.update();

        let mut query = app
            .world_mut()
            .query::<(&IndicadorRango, &Mesh2d, &MeshMaterial2d<ColorMaterial>)>();
        let mut mallas: Vec<_> = vec![];
        let mut materiales: Vec<_> = vec![];
        for (_, malla_ref, material) in query.iter(app.world()) {
            mallas.push(malla_ref.0.id());
            materiales.push(material.0.id());
        }
        assert_eq!(mallas.len(), 5, "4 vecinas vacias + 1 enemiga = 5 anillos");
        mallas.sort();
        mallas.dedup();
        assert_eq!(
            mallas.len(),
            1,
            "una unica malla compartida por los anillos de los dos bandos"
        );
        materiales.sort();
        materiales.dedup();
        assert_eq!(
            materiales.len(),
            2,
            "dos materiales: cian (mover) y rojo (atacar), ni mas ni menos"
        );
        let colores: Vec<Color> = materiales
            .iter()
            .map(|id| {
                app.world()
                    .resource::<Assets<ColorMaterial>>()
                    .get(*id)
                    .expect("material registrado")
                    .color
            })
            .collect();
        assert!(
            colores.contains(&Color::srgba(0.1, 0.85, 0.95, 0.55))
                && colores.contains(&Color::srgba(0.95, 0.2, 0.2, 0.70)),
            "los dos materiales llevan los colores exactos de mover y atacar"
        );
    }

    // ---- Bloque 4.c: rango de ataque de los anillos rojos (doc 013) ---------
    //
    // Desde el 013 el anillo rojo ya no lo pinta solo la vecindad: el sistema
    // escanea `obtener_casillas_en_rango(rango_ataque)` de la activa y pinta
    // rojo en cada casilla del disco con un ENEMIGO; el cian sigue siendo solo
    // la vecindad vacia (el rango abre el ataque, no el caminar). Escala comun:
    // activa en (0,1) y la casilla (2,0) a distancia 2, que existe en el disco
    // procedural; (-2,2) es la otra casilla a distancia 2 y
    // sirve de testigo vacia.

    /// El contrato nuevo del 013: un arquero (rango 2) pinta ROJO a la enemiga
    /// de (2,0), a distancia 2 — el disco rojo llega más lejos que la vecindad.
    /// Fija además que el cian NO se extiende: (-2,2) está vacía a distancia 2
    /// y no recibe ningún anillo.
    #[test]
    fn enemigo_a_distancia_dos_recibe_anillo_rojo() {
        let mut app = app_indicadores();
        unidad_en_con_rango(&mut app, HexCoord::new(0, 1), 2, 2); // arquero: rango 2
        ficha_en(&mut app, HexCoord::new(2, 0), 2, false); // enemiga a distancia 2

        app.update();

        let (cian, rojo) = anillos_por_color(&mut app);
        assert_eq!(cian.len(), 6, "el cian sigue siendo solo la vecindad");
        assert_eq!(rojo.len(), 1, "el disco rojo alcanza la distancia 2");
        let enemiga = HexCoord::new(2, 0).a_pixel(RADIO_HEXAGONO);
        assert!(
            rojo.iter()
                .any(|t| casi_iguales(t.x, enemiga.x) && casi_iguales(t.y, enemiga.y)),
            "el rojo cae sobre (2,0), la casilla de la enemiga"
        );
        let testigo = HexCoord::new(-2, 2).a_pixel(RADIO_HEXAGONO);
        assert!(
            !posiciones_anillos(&mut app)
                .iter()
                .any(|t| casi_iguales(t.x, testigo.x) && casi_iguales(t.y, testigo.y)),
            "(-2,2) está a distancia 2 y vacía: el rango no pinta cian ahí"
        );
    }

    /// Frontera superior del disco rojo: con rango 1 (perfil por defecto) la
    /// enemiga de (2,0) queda fuera y NO recibe anillo. Sin este test, una cota
    /// mal puesta pintaría rojo a cualquier distancia.
    #[test]
    fn enemigo_fuera_de_rango_no_recibe_anillo() {
        let mut app = app_indicadores();
        unidad_en(&mut app, HexCoord::new(0, 1), 2); // activa de rango 1
        ficha_en(&mut app, HexCoord::new(2, 0), 2, false); // enemiga a distancia 2

        app.update();

        let (cian, rojo) = anillos_por_color(&mut app);
        assert_eq!(cian.len(), 6, "la vecindad vacía sigue en cian");
        assert!(rojo.is_empty(), "rango 1 no alcanza la distancia 2");
        let enemiga = HexCoord::new(2, 0).a_pixel(RADIO_HEXAGONO);
        assert!(
            !posiciones_anillos(&mut app)
                .iter()
                .any(|t| casi_iguales(t.x, enemiga.x) && casi_iguales(t.y, enemiga.y)),
            "la casilla de la enemiga queda sin anillo: fuera de rango"
        );
    }

    /// El disco rojo compara BANDOS, no ocupación a secas: una ALIADA dentro del
    /// rango (distancia 2) no recibe ningún anillo — el rojo es de enemigos y el
    /// cian de casillas caminables.
    #[test]
    fn aliado_a_distancia_dos_no_recibe_anillo() {
        let mut app = app_indicadores();
        unidad_en_con_rango(&mut app, HexCoord::new(0, 1), 2, 2); // arquero: rango 2
        ficha_en(&mut app, HexCoord::new(2, 0), 2, true); // aliada a distancia 2

        app.update();

        let (cian, rojo) = anillos_por_color(&mut app);
        assert_eq!(cian.len(), 6, "la vecindad vacía sigue en cian");
        assert!(rojo.is_empty(), "un aliado nunca pinta rojo");
        let aliada = HexCoord::new(2, 0).a_pixel(RADIO_HEXAGONO);
        assert!(
            !posiciones_anillos(&mut app)
                .iter()
                .any(|t| casi_iguales(t.x, aliada.x) && casi_iguales(t.y, aliada.y)),
            "la casilla de la aliada queda sin anillo"
        );
    }

    // ---- Bloque 4.d: el indicador reacciona al entorno (doc 014 §3, planes 062/063) ----
    // Desde el 062 `actualizar_indicadores_rango` firma `Res<EntornoBatalla>` y su
    // guarda pasa a `q_cambios.is_empty() && !cola.is_changed() && !entorno.is_changed()`:
    // mutar el entorno — lo que hace `actualizar_entorno_ronda` cuando cae la noche —
    // reconstruye los anillos aunque ninguna unidad se haya movido. Desde el 063 el
    // disco rojo **sí** lee `calcular_rango_efectivo` (mitad visual del 014 §3
    // cableada): de noche o con Niebla los anillos se recortan al alcance efectivo,
    // igual que valida la lógica. El test trampa del 062
    // (`de_noche_el_anillo_rojo_sigue_el_rango_crudo`) falló a propósito al cablearse
    // y se invirtió a `de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo`.

    /// La rama nueva de la guarda: entorno mutado sin que nada más cambie → los 6
    /// anillos se despawnean y nacen 6 nuevos en las mismas posiciones. Se observa
    /// por identidad de `Entity` (con generación: inmune al reciclado de Bevy),
    /// porque la geometría no cambia — si solo se contaran los anillos, una ruta
    /// rápida que se saltara el redibujado pasaría el test.
    #[test]
    fn el_cambio_de_entorno_reconstruye_los_anillos() {
        let mut app = app_indicadores();
        unidad_en(&mut app, HexCoord::new(0, 1), 2);
        app.update(); // fotograma 1: nacen los 6 anillos de la vecindad

        let antes = entidades_anillos(&mut app);
        let antes_pos = posiciones_anillos(&mut app);
        assert_eq!(antes.len(), 6, "la unidad activa rodea sus 6 vecinos");

        // El disparador del test: SOLO cambia el entorno (ni unidades, ni cola).
        app.world_mut().resource_mut::<EntornoBatalla>().momento = MomentoDia::Noche;
        app.update(); // fotograma 2: la guarda se dispara por `entorno.is_changed()`

        let despues = entidades_anillos(&mut app);
        let despues_pos = posiciones_anillos(&mut app);
        assert_eq!(
            despues.len(),
            6,
            "la reconstrucción deja los mismos 6 anillos"
        );
        assert!(
            despues.iter().all(|e| !antes.contains(e)),
            "los 6 viejos se despawnean: nacen entidades nuevas"
        );
        // La geometría no cambia: la activa es de rango 1 (cuerpo a cuerpo) y el
        // recorte del alcance efectivo no la afecta (doc 014 §3, cableado en el 063).
        assert_eq!(
            antes_pos.len(),
            despues_pos.len(),
            "mismos anillos redibujados"
        );
        for t in &antes_pos {
            assert!(
                despues_pos.iter().any(|o| casi_iguales(o.x, t.x)
                    && casi_iguales(o.y, t.y)
                    && casi_iguales(o.z, t.z)),
                "cada anillo redibujado cae donde estaba el viejo"
            );
        }
    }

    /// La mitad visual del doc 014 §3, cableada en el plan 063: de noche el anillo
    /// rojo **sí** se recorta. La enemiga a distancia 2 queda sin marca porque el
    /// sistema pinta con `calcular_rango_efectivo`, no con el rango crudo del
    /// perfil. Es la inversión del test trampa del 062
    /// (`de_noche_el_anillo_rojo_sigue_el_rango_crudo`), que fotografió el estado
    /// pendiente y falló a propósito en cuanto se cableó el recorte. El contraste
    /// de día lo fija `enemigo_a_distancia_dos_recibe_anillo_rojo` (bloque 4.c).
    #[test]
    fn de_noche_el_anillo_rojo_se_recorta_al_rango_efectivo() {
        let mut app = app_indicadores();
        // Noche ANTES del primer update: el sistema pinta con el entorno ya caído.
        app.world_mut().resource_mut::<EntornoBatalla>().momento = MomentoDia::Noche;
        unidad_en_con_rango(&mut app, HexCoord::new(0, 1), 2, 2); // arquero: rango 2
        ficha_en(&mut app, HexCoord::new(2, 0), 2, false); // enemiga a distancia 2

        app.update();

        let (cian, rojo) = anillos_por_color(&mut app);
        assert_eq!(cian.len(), 6, "el cian sigue siendo solo la vecindad");
        assert!(
            rojo.is_empty(),
            "de noche el disco se recorta al alcance efectivo 1: la enemiga no se marca"
        );
        let enemiga = HexCoord::new(2, 0).a_pixel(RADIO_HEXAGONO);
        assert!(
            !posiciones_anillos(&mut app)
                .iter()
                .any(|t| casi_iguales(t.x, enemiga.x) && casi_iguales(t.y, enemiga.y)),
            "la casilla de la enemiga queda sin anillo: fuera del alcance efectivo"
        );
    }

    // ---- Bloque 5: `actualizar_previsualizacion_ruta` (Update) ----------------
    //
    // Docs 020/021: la ruta A* bajo el cursor. El sistema rastrea `Window` →
    // `desde_pixel` → `TableroTactico.casillas`, guarda el hover en
    // `HexagonHoverActual` y, al cambiar, borra los `IndicadorRuta` viejos y pinta
    // un circulo por paso de `calcular_ruta_hexagonal` (esquivando ocupadas):
    // VERDE si los PA alcanzan el coste, NARANJA si no. Las salidas limpias (sin
    // ventana, cursor fuera, sin camara, hover None, cola vacia, turno de la IA,
    // propia casilla, ruta `None`) son el contrato de este bloque; el early-return
    // de optimizacion se fija con el test del segundo frame.
    //
    // El gap de redibujado al cambiar PA (el color queda obsoleto hasta mover el
    // cursor) es diseño del WIP: estos tests nunca cambian PA entre dos `update()`
    // con el mismo cursor y la bateria lo documenta en «Que NO cubre».

    /// App con la previsualizacion montada sobre un tablero **vacio** (ninguna
    /// casilla logica): los tests que necesitan rejilla la registran a mano con
    /// `con_casilla_logica` o arrancan `preview_con_tablero_procedural`.
    fn app_preview() -> App {
        let mut app = app_render();
        app.init_resource::<ColaIniciativa>()
            .init_resource::<EntornoBatalla>()
            .init_resource::<HexagonHoverActual>()
            .add_systems(Update, actualizar_previsualizacion_ruta);
        app
    }

    /// Igual que `tablero_listo` pero con el sistema de previsualizacion ya
    /// montado: el Startup rellena el mapa logico procedural (disco radio 4) y el
    /// primer `update()` lo deja listo (sin ventana, el sistema sale limpio).
    fn preview_con_tablero_procedural() -> App {
        let mut app = app_preview();
        app.add_systems(Startup, dibujar_tablero_inicial);
        app.update();
        app
    }

    /// Registra una casilla en el mapa **logico** (`TableroTactico.casillas`): el
    /// A* considera fuera de tablero lo no registrado, así que las rutas de prueba
    /// necesitan toda su cadena dada de alta (mismo patron que `con_casilla` en la
    /// bateria de `game_systems`).
    fn con_casilla_logica(app: &mut App, coord: HexCoord, terreno: TipoTerreno) {
        app.world_mut()
            .resource_mut::<TableroTactico>()
            .casillas
            .insert(coord, terreno);
    }

    /// Mueve el cursor al **centro** de un hex: `a_pixel` da coordenadas de mundo
    /// y la camara de prueba mapea `ventana = (640 + x, 360 - y)`.
    fn cursor_en_hex(app: &mut App, coord: HexCoord) {
        let pixel = coord.a_pixel(RADIO_HEXAGONO);
        cursor_en(
            app,
            Some(Vec2::new(
                ANCHO_VENTANA as f32 / 2.0 + pixel.x,
                ALTO_VENTANA as f32 / 2.0 - pixel.y,
            )),
        );
    }

    /// Los puntos de ruta clasificados por color del material: `(verde, naranja)`.
    /// Mismo patron que `anillos_por_color`: un tercer color es un error de test
    /// (el sistema solo registra esos dos literales).
    fn puntos_ruta_por_color(app: &mut App) -> (Vec<Vec3>, Vec<Vec3>) {
        const VERDE: Color = Color::srgba(0.2, 0.95, 0.45, 0.80);
        const NARANJA: Color = Color::srgba(0.95, 0.55, 0.15, 0.70);
        let mut query = app
            .world_mut()
            .query::<(&IndicadorRuta, &Transform, &MeshMaterial2d<ColorMaterial>)>();
        let mut verde = vec![];
        let mut naranja = vec![];
        for (_, transform, material) in query.iter(app.world()) {
            let color = app
                .world()
                .resource::<Assets<ColorMaterial>>()
                .get(material.0.id())
                .expect("material registrado")
                .color;
            if color == VERDE {
                verde.push(transform.translation);
            } else if color == NARANJA {
                naranja.push(transform.translation);
            } else {
                panic!("punto de ruta de un color inesperado: {color:?}");
            }
        }
        (verde, naranja)
    }

    /// La casilla bajo el cursor segun el recurso observable del sistema.
    fn hover(app: &App) -> Option<HexCoord> {
        app.world().resource::<HexagonHoverActual>().0
    }

    /// Camino feliz: cursor sobre `(2,0)` desde la activa en `(0,0)` (la ruta cruza
    /// Bosque y Montana: coste 4, PA 6 de sobra). Nacen los puntos de los DOS pasos
    /// entrados (el indice 0 —la casilla propia— se salta), en verde, en la capa
    /// Z=6 y con el hover registrado.
    #[test]
    fn cursor_sobre_casilla_valida_pinta_la_ruta() {
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        unidad_en(&mut app, HexCoord::new(0, 0), 6);
        cursor_en_hex(&mut app, HexCoord::new(2, 0));

        app.update();

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(naranja.is_empty(), "con PA de sobra la ruta es verde");
        assert_eq!(
            verde.len(),
            2,
            "la ruta pinta los pasos entrados, no el origen"
        );
        let esperado = [HexCoord::new(1, 0), HexCoord::new(2, 0)];
        for casilla in esperado {
            let pixel = casilla.a_pixel(RADIO_HEXAGONO);
            assert!(
                verde
                    .iter()
                    .any(|t| casi_iguales(t.x, pixel.x) && casi_iguales(t.y, pixel.y)),
                "falta el punto de ruta en {:?}: {verde:?}",
                casilla
            );
        }
        let mut query = app.world_mut().query::<&Transform>();
        for t in query.iter(app.world()) {
            // Solo interesa la capa de los puntos de ruta: los de casilla van en Z=0
            if t.translation.z > 0.5 {
                assert_eq!(
                    t.translation.z, 6.0,
                    "la ruta va encima de los anillos cian"
                );
            }
        }
        assert_eq!(hover(&app), Some(HexCoord::new(2, 0)));
    }

    /// Misma ruta (coste 4: Bosque + Montana) con PA 1: la previsualizacion NO
    /// esconde el camino, lo pinta en naranja para avisar de que no alcanza.
    #[test]
    fn ruta_cara_con_pacos_de_menos_se_pinta_en_naranja() {
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        unidad_en(&mut app, HexCoord::new(0, 0), 1);
        cursor_en_hex(&mut app, HexCoord::new(2, 0));

        app.update();

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(verde.is_empty(), "sin PA suficiente no hay verde");
        assert_eq!(naranja.len(), 2, "la ruta sigue visible, en naranja");
    }

    /// Casilla sin registrar en `TableroTactico`: hover `None` y nada que pintar
    /// (el cursor puede estar sobre cualquier parte de la ventana).
    #[test]
    fn cursor_fuera_del_tablero_no_pinta_nada() {
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        unidad_en(&mut app, HexCoord::new(0, 0), 3);
        cursor_en(&mut app, Some(Vec2::new(100.0, 100.0))); // mundo (-540, 260): fuera del disco radio 4

        app.update();

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(
            verde.is_empty() && naranja.is_empty(),
            "fuera del mapa no hay ruta"
        );
        assert_eq!(hover(&app), None, "el hover se queda en None");
    }

    /// Cursor sobre la casilla de la propia activa: el sistema lo detecta
    /// (`destino == pos_actual`) y no traza ruta — pero el hover SI se registra.
    #[test]
    fn cursor_sobre_la_propia_unidad_no_pinta() {
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        unidad_en(&mut app, HexCoord::new(0, 0), 3);
        cursor_en_hex(&mut app, HexCoord::new(0, 0));

        app.update();

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(
            verde.is_empty() && naranja.is_empty(),
            "la propia casilla no tiene ruta"
        );
        assert_eq!(hover(&app), Some(HexCoord::new(0, 0)));
    }

    /// En turno de la IA no hay ruta que previsualizar: la activa con
    /// `bando_jugador = false` corta la dibujo aunque el cursor este en buen sitio.
    #[test]
    fn turno_de_la_ia_no_pinta_ruta() {
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        let ia = app
            .world_mut()
            .spawn((
                Unidad,
                PosicionHex(HexCoord::new(0, 0)),
                PuntosAccion {
                    actuales: 3,
                    maximos: 3,
                },
                perfil_con_rango(false, 1),
            ))
            .id();
        app.world_mut()
            .resource_mut::<ColaIniciativa>()
            .orden_unidades = vec![ia];
        cursor_en_hex(&mut app, HexCoord::new(2, 0));

        app.update();

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(
            verde.is_empty() && naranja.is_empty(),
            "el turno de la IA no pinta ruta del jugador"
        );
    }

    /// Cola de iniciativa vacia: el sistema sale limpio despues de registrar el
    /// hover (ni panic por indexar `orden_unidades` vacia).
    #[test]
    fn cola_vacia_no_pinta_ni_panica() {
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        cursor_en_hex(&mut app, HexCoord::new(2, 0)); // sin unidades: la cola sigue vacia

        app.update();

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(
            verde.is_empty() && naranja.is_empty(),
            "sin unidad activa no hay ruta"
        );
    }

    /// Destino existente pero sin camino (falta la casilla intermedia): el A*
    /// devuelve `None` y no se pinta nada — el `Option` se maneja sin `unwrap`.
    #[test]
    fn destino_inalcanzable_no_pinta() {
        let mut app = app_preview();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        con_casilla_logica(&mut app, HexCoord::new(0, 0), TipoTerreno::Llanura);
        con_casilla_logica(&mut app, HexCoord::new(2, 0), TipoTerreno::Llanura); // (1,0) sin registrar
        unidad_en(&mut app, HexCoord::new(0, 0), 3);
        cursor_en_hex(&mut app, HexCoord::new(2, 0));

        app.update();

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(
            verde.is_empty() && naranja.is_empty(),
            "sin camino no hay ruta"
        );
        assert_eq!(
            hover(&app),
            Some(HexCoord::new(2, 0)),
            "el hover si se registra"
        );
    }

    /// Aliada ocupando el unico corredor `(1,0)`: la ruta esquiva por
    /// `(0,1)`[Llanura] → `(1,1)`[Bosque] → `(2,0)`[Montana] y paga 1+2+2 = 5 PA
    /// (con PA 6 sale verde). Los ocupadas son las mismas que consume
    /// `sistema_movimiento_tactico`.
    #[test]
    fn aliado_bloquea_y_la_ruta_rodea() {
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        unidad_en(&mut app, HexCoord::new(0, 0), 6);
        ficha_en(&mut app, HexCoord::new(1, 0), 2, true); // la aliada corta el directo
        cursor_en_hex(&mut app, HexCoord::new(2, 0));

        app.update();

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(naranja.is_empty(), "PA 6 >= coste 5 del rodeo: verde");
        assert_eq!(verde.len(), 3, "el rodeo pinta sus tres pasos entrados");
        let rodeo = [
            HexCoord::new(0, 1),
            HexCoord::new(1, 1),
            HexCoord::new(2, 0),
        ];
        for casilla in rodeo {
            let pixel = casilla.a_pixel(RADIO_HEXAGONO);
            assert!(
                verde
                    .iter()
                    .any(|t| casi_iguales(t.x, pixel.x) && casi_iguales(t.y, pixel.y)),
                "falta el punto del rodeo en {:?}: {verde:?}",
                casilla
            );
        }
    }

    /// Al mover el cursor de `(2,0)` a `(1,0)` los puntos viejos se despawnean y
    /// nacen los del nuevo hover: la previsualizacion no acumula fantasma.
    #[test]
    fn mover_el_cursor_redibuja_la_ruta() {
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        unidad_en(&mut app, HexCoord::new(0, 0), 6);
        cursor_en_hex(&mut app, HexCoord::new(2, 0));
        app.update();
        assert_eq!(puntos_ruta_por_color(&mut app).0.len(), 2);

        cursor_en_hex(&mut app, HexCoord::new(1, 0));
        app.update();

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(naranja.is_empty());
        assert_eq!(verde.len(), 1, "la ruta corta tiene un solo paso entrado");
        let pixel = HexCoord::new(1, 0).a_pixel(RADIO_HEXAGONO);
        assert!(
            verde
                .iter()
                .any(|t| casi_iguales(t.x, pixel.x) && casi_iguales(t.y, pixel.y)),
            "el punto nuevo cae en (1,0): {verde:?}"
        );
        assert_eq!(hover(&app), Some(HexCoord::new(1, 0)));
    }

    /// El early-return de optimizacion: mismo hover y cola sin cambios → el
    /// sistema no vuelve a dibujar (ni duplica los puntos del frame anterior).
    #[test]
    fn el_segundo_frame_sin_cambio_no_duplica() {
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        unidad_en(&mut app, HexCoord::new(0, 0), 6);
        cursor_en_hex(&mut app, HexCoord::new(2, 0));

        app.update();
        app.update(); // mismo cursor, nada cambio: debe salir por la ruta rapida

        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(naranja.is_empty());
        assert_eq!(verde.len(), 2, "el segundo frame no duplica los puntos");
    }

    /// Las dos guardas de entrada mas basicas: sin ventana primaria no hay cursor
    /// que leer, y con el cursor fuera (`None`) no hay mundo que convertir.
    #[test]
    fn sin_ventana_o_cursor_fuera_sale_limpio() {
        // (a) Sin ventana: la unidad y la camara existen, el sistema sale limpio.
        let mut app = preview_con_tablero_procedural();
        con_camara(&mut app, Vec3::ZERO);
        unidad_en(&mut app, HexCoord::new(0, 0), 3);
        app.update();
        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(
            verde.is_empty() && naranja.is_empty(),
            "sin ventana no hay cursor"
        );

        // (b) Ventana sin cursor dentro: `cursor_position()` devuelve None.
        let mut app = preview_con_tablero_procedural();
        con_ventana(&mut app);
        con_camara(&mut app, Vec3::ZERO);
        unidad_en(&mut app, HexCoord::new(0, 0), 3);
        cursor_en(&mut app, None);
        app.update();
        let (verde, naranja) = puntos_ruta_por_color(&mut app);
        assert!(
            verde.is_empty() && naranja.is_empty(),
            "cursor fuera: nada que previsualizar"
        );
    }

    /// El clima entra en el color de la previsualizacion: ruta por Bosque con PA
    /// 3 — despejado cuesta 1+2 = 3 (verde, alcanzo justo) y bajo la lluvia
    /// 1+3 = 4 (naranja, el barro la hace impagable). Mismo tablero, dos climas.
    #[test]
    fn el_clima_embarrado_cambia_el_color_de_la_ruta() {
        for (clima, esperado_verde) in [
            (ClimaActual::Despejado, true), // coste 3 <= PA 3
            (ClimaActual::Lluvia, false),   // coste 4 > PA 3: naranja
        ] {
            let mut app = app_preview();
            app.world_mut().resource_mut::<EntornoBatalla>().clima = clima;
            con_ventana(&mut app);
            con_camara(&mut app, Vec3::ZERO);
            con_casilla_logica(&mut app, HexCoord::new(0, 0), TipoTerreno::Llanura);
            con_casilla_logica(&mut app, HexCoord::new(1, 0), TipoTerreno::Bosque);
            con_casilla_logica(&mut app, HexCoord::new(2, 0), TipoTerreno::Llanura);
            unidad_en(&mut app, HexCoord::new(0, 0), 3);
            cursor_en_hex(&mut app, HexCoord::new(2, 0));

            app.update();

            let (verde, naranja) = puntos_ruta_por_color(&mut app);
            assert_eq!(
                verde.is_empty(),
                !esperado_verde,
                "con {clima:?} el color de la ruta debe ser {} (verde={}, naranja={})",
                if esperado_verde { "verde" } else { "naranja" },
                verde.len(),
                naranja.len()
            );
            assert_eq!(
                verde.len() + naranja.len(),
                2,
                "la ruta se pinta con {clima:?}"
            );
        }
    }

    // ---- Bloque 6: barras de vida de las unidades (doc 026 §1) -----------------
    //
    // `agregar_barras_vida_unidades` engancha a cada unidad recién spawnada
    // (`Added<Unidad>`) dos **hijas**: el fondo oscuro fijo y el relleno
    // proporcional a `vida_actual / vida_maxima` con el semáforo del doc 026
    // (verde > 50 %, amarillo 25–50 %, rojo < 25 %). Al ser hijas de la ficha
    // viajan pegadas cuando la mueve `sincronizar_visuales_unidades` (no hay
    // sistema propio para eso).
    //
    // La mitad §2 del doc 026 (`actualizar_barras_vida`, reactiva a
    // `Changed<Estadisticas>`) tiene su bloque propio más abajo (bloque 7,
    // plan 088): esta mitad fija el nacimiento de la barra y la del daño y
    // la cura, su actualización.

    /// Geometría de una barra leída del `World`: su `Transform` y el color del
    /// `ColorMaterial` registrado (comparación exacta, el mismo patrón que los
    /// anillos y los puntos de ruta).
    struct BarraLeida {
        transform: Transform,
        color: Color,
    }

    /// App con las barras montadas: el andamiaje común `app_render()` + el sistema
    /// en `Update`. El sistema solo lee `Estadisticas`, así que no hace falta el
    /// tablero procedural, pero se hereda igual (es barato y mantiene el patrón).
    fn app_barras() -> App {
        let mut app = app_render();
        app.add_systems(Update, agregar_barras_vida_unidades);
        app
    }

    /// Igual que `app_barras()` pero con **los dos** sistemas del doc 026: el de
    /// nacimiento (§1) y el de actualización (§2). El helper del bloque 6 registra
    /// solo el nacimiento a propósito; el bloque 7 necesita la pareja.
    fn app_barras_actualizables() -> App {
        let mut app = app_barras();
        app.add_systems(Update, actualizar_barras_vida);
        app
    }

    /// Spawnea una ficha con `Unidad + Estadisticas` (los tres campos: la barra solo
    /// lee los dos de vida) y devuelve su entidad.
    fn ficha_con_vida(app: &mut App, vida_actual: i32, vida_maxima: i32) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                Estadisticas {
                    vida_actual,
                    vida_maxima,
                    velocidad: 5,
                },
                Transform::default(),
            ))
            .id()
    }

    /// Las dos hijas de la barra de `unidad`, como `(fondo, relleno)`. El relleno se
    /// reconoce por su marcador `BarraVidaRelleno` y el fondo por ser el otro hijo
    /// con `ChildOf` apuntando a la ficha. Peta si el sistema no enganchó exactamente
    /// una de cada (el contrato del doc 026 §1 son dos rectángulos).
    fn barras_de(app: &mut App, unidad: Entity) -> (BarraLeida, BarraLeida) {
        let mut query = app.world_mut().query::<(
            &ChildOf,
            Option<&BarraVidaRelleno>,
            &Transform,
            &MeshMaterial2d<ColorMaterial>,
        )>();
        let materiales = app.world().resource::<Assets<ColorMaterial>>();
        let mut fondo = None;
        let mut relleno = None;
        for (padre, marcador, transform, material) in query.iter(app.world()) {
            if padre.0 != unidad {
                continue;
            }
            let leida = BarraLeida {
                transform: *transform,
                color: materiales
                    .get(material.0.id())
                    .expect("material registrado")
                    .color,
            };
            if marcador.is_some() {
                relleno = Some(leida);
            } else {
                fondo = Some(leida);
            }
        }
        (
            fondo.expect("la barra tiene su hijo de fondo"),
            relleno.expect("la barra tiene su hijo de relleno"),
        )
    }

    /// Cuántas hijas tiene `unidad` (cuenta por `ChildOf`, sin depender del tipo
    /// interno del componente `Children`).
    fn hijas_de(app: &mut App, unidad: Entity) -> usize {
        let mut query = app.world_mut().query::<&ChildOf>();
        query
            .iter(app.world())
            .filter(|padre| padre.0 == unidad)
            .count()
    }

    /// El semáforo del doc 026, mitad sana: cualquier porcentaje **estrictamente
    /// mayor que 0.5** es verde `srgb(0.2, 0.9, 0.3)` — vida llena o curación que
    /// recupe la barra.
    #[test]
    fn el_color_de_salud_verde_arriba_de_mitad() {
        for porcentaje in [1.0, 0.75, 0.51] {
            assert_eq!(
                obtener_color_salud(porcentaje),
                Color::srgb(0.2, 0.9, 0.3),
                "{porcentaje} de vida debe ser verde"
            );
        }
    }

    /// Franja media: porcentaje en `(0.25, 0.5]` es amarillo — **el 0.5 exacto cae
    /// aquí**, porque la condición del verde es `> 0.5` y no `>=`.
    #[test]
    fn el_color_de_salud_amarillo_entre_cuarto_y_mitad() {
        for porcentaje in [0.5, 0.4, 0.26] {
            assert_eq!(
                obtener_color_salud(porcentaje),
                Color::srgb(0.95, 0.8, 0.15),
                "{porcentaje} de vida debe ser amarillo"
            );
        }
    }

    /// Franja crítica: porcentaje **menor o igual que 0.25** es rojo — el 0.25
    /// exacto ya cae aquí (la condición del amarillo es `> 0.25`). Los negativos
    /// (vida por debajo de cero, antes del `clamp` del sistema) también.
    #[test]
    fn el_color_de_salud_rojo_hasta_un_cuarto() {
        for porcentaje in [0.25, 0.1, 0.0, -0.5] {
            assert_eq!(
                obtener_color_salud(porcentaje),
                Color::srgb(0.95, 0.2, 0.2),
                "{porcentaje} de vida debe ser rojo"
            );
        }
    }

    /// El camino feliz del doc 026 §1: una ficha recién spawnada con la vida llena
    /// (10/10) nace con **exactamente dos hijas** — el fondo oscuro en
    /// `(0, −29, 1)` (`−0.58·RADIO` bajo el centro de la ficha) y el relleno en
    /// `(0, −29, 2)` con `scale.x = 1.0` — y los colores exactos del contrato: gris
    /// oscuro translúcido `srgba(0.1, 0.1, 0.1, 0.85)` y verde del semáforo.
    #[test]
    fn unidad_nueva_recibe_fondo_y_relleno() {
        let mut app = app_barras();
        let unidad = ficha_con_vida(&mut app, 10, 10);

        app.update();

        assert_eq!(
            hijas_de(&mut app, unidad),
            2,
            "la barra son dos rectángulos: fondo + relleno"
        );
        let (fondo, relleno) = barras_de(&mut app, unidad);
        assert!(
            casi_iguales(fondo.transform.translation.x, 0.0)
                && casi_iguales(fondo.transform.translation.y, -RADIO_HEXAGONO * 0.58)
                && casi_iguales(fondo.transform.translation.z, 1.0),
            "el fondo se centra bajo la ficha en la capa Z=1"
        );
        assert_eq!(
            fondo.color,
            Color::srgba(0.1, 0.1, 0.1, 0.85),
            "el fondo es el gris oscuro translúcido del contrato"
        );
        assert!(
            casi_iguales(relleno.transform.translation.y, -RADIO_HEXAGONO * 0.58)
                && casi_iguales(relleno.transform.translation.z, 2.0),
            "el relleno va pegado al fondo, en la capa Z=2"
        );
        assert!(
            casi_iguales(relleno.transform.scale.x, 1.0),
            "con la vida llena el relleno ocupa todo el ancho"
        );
        assert_eq!(
            relleno.color,
            Color::srgb(0.2, 0.9, 0.3),
            "10/10 de vida es verde"
        );
    }

    /// La proporcionalidad del relleno (doc 026 §1): 5/10 → amarillo con
    /// `scale.x = 0.5` y desplazado `−13.75` px; 2/10 → rojo con `scale.x = 0.2` y
    /// `−22.0` px. La fórmula `−(ANCHO·(1−p))·0.5` ancla el vaciado a la izquierda:
    /// la barra se vacía de derecha a izquierda, no hacia el centro.
    #[test]
    fn el_relleno_se_encoge_proporcional_a_la_vida() {
        let mut app = app_barras();
        let herida = ficha_con_vida(&mut app, 5, 10);
        let critica = ficha_con_vida(&mut app, 2, 10);

        app.update();

        let (_, relleno_herida) = barras_de(&mut app, herida);
        assert!(
            casi_iguales(relleno_herida.transform.scale.x, 0.5),
            "50 % de vida ocupa la mitad del ancho"
        );
        assert!(
            casi_iguales(relleno_herida.transform.translation.x, -13.75),
            "el relleno al 50 % se desplaza −(55·0.5)·0.5 = −13.75 px"
        );
        assert_eq!(
            relleno_herida.color,
            Color::srgb(0.95, 0.8, 0.15),
            "50 % es amarillo (la frontera cae en el amarillo)"
        );

        let (_, relleno_critica) = barras_de(&mut app, critica);
        assert!(
            casi_iguales(relleno_critica.transform.scale.x, 0.2),
            "20 % de vida ocupa la quinta parte del ancho"
        );
        assert!(
            casi_iguales(relleno_critica.transform.translation.x, -22.0),
            "el relleno al 20 % se desplaza −(55·0.8)·0.5 = −22.0 px"
        );
        assert_eq!(
            relleno_critica.color,
            Color::srgb(0.95, 0.2, 0.2),
            "20 % es rojo"
        );
    }

    /// El filtro `Added<Unidad>` es el contrato de no duplicar: la barra nace en el
    /// fotograma del spawn y un segundo `update()` — con la ficha ya establecida —
    /// no engancha barras repetidas (siguen siendo dos hijas).
    #[test]
    fn el_segundo_frame_no_duplica_las_barras() {
        let mut app = app_barras();
        let unidad = ficha_con_vida(&mut app, 8, 10);

        app.update(); // fotograma 1: Added<Unidad> dispara, nacen las dos barras
        app.update(); // fotograma 2: la ficha ya no es «recién añadida»

        assert_eq!(
            hijas_de(&mut app, unidad),
            2,
            "el segundo frame no duplica la barra"
        );
    }

    /// La query del sistema exige `&Estadisticas` (lee la vida para el porcentaje):
    /// una entidad con `Unidad` pero sin estadísticas no engancha barra alguna —
    /// mejor sin barra que panic leyendo una vida inexistente.
    #[test]
    fn unidad_sin_estadisticas_se_ignora() {
        let mut app = app_barras();
        let ficha_incompleta = app.world_mut().spawn((Unidad, Transform::default())).id();

        app.update();

        assert_eq!(
            hijas_de(&mut app, ficha_incompleta),
            0,
            "sin Estadisticas no hay porcentaje que dibujar"
        );
    }

    /// Contrato de recursos (el mismo de `las_sesenta_y_una_casillas_comparten_malla`):
    /// dos unidades spawnadas en el mismo fotograma comparten **un único**
    /// `Handle<Mesh>` — el `Rectangle(55, 6)` se registra una sola vez por pasada
    /// del sistema, no una por barra — y el fondo de ambas es el mismo material
    /// oscuro. Los materiales del relleno, en cambio, se registran uno por unidad
    /// (cada porcentaje puede tener su color).
    #[test]
    fn las_barras_comparten_una_sola_malla() {
        let mut app = app_barras();
        ficha_con_vida(&mut app, 10, 10);
        ficha_con_vida(&mut app, 4, 10);

        app.update();

        let mut query = app
            .world_mut()
            .query::<(Entity, &ChildOf, &Mesh2d, &MeshMaterial2d<ColorMaterial>)>();
        let materiales = app.world().resource::<Assets<ColorMaterial>>();
        let mut mallas = vec![];
        let mut fondos = vec![];
        for (_, _, malla, material) in query.iter(app.world()) {
            mallas.push(malla.0.id());
            let color = materiales
                .get(material.0.id())
                .expect("material registrado")
                .color;
            if color == Color::srgba(0.1, 0.1, 0.1, 0.85) {
                fondos.push(material.0.id());
            }
        }
        assert_eq!(mallas.len(), 4, "dos unidades × dos rectángulos cada una");
        mallas.sort();
        mallas.dedup();
        assert_eq!(
            mallas.len(),
            1,
            "una única malla Rectangle para las cuatro barras"
        );
        fondos.sort();
        fondos.dedup();
        assert_eq!(
            fondos.len(),
            1,
            "un único material oscuro compartido por los dos fondos"
        );
    }

    /// Las dos guardas del porcentaje del doc 026: el `.max(1)` de `vida_maxima`
    /// evita la división por cero (`0/0` se convierte en `0/1` → rojo, sin pánico)
    /// y el `clamp(0.0, 1.0)` recorta los extremos — la vida negativa se muestra
    /// como barra vacía roja y la vida por encima del máximo (curación salvadora)
    /// como barra llena verde.
    #[test]
    fn los_extremos_de_vida_se_recortan_sin_romper() {
        let mut app = app_barras();
        let cero = ficha_con_vida(&mut app, 0, 0); // división por cero guardada
        let negativa = ficha_con_vida(&mut app, -5, 10); // clamp inferior
        let rebosada = ficha_con_vida(&mut app, 15, 10); // clamp superior

        app.update(); // sin pánico: las tres fichas sobreviven al fotograma

        let (_, relleno_cero) = barras_de(&mut app, cero);
        assert_eq!(
            relleno_cero.color,
            Color::srgb(0.95, 0.2, 0.2),
            "0/0 se guarda como 0/1 → rojo"
        );
        assert!(casi_iguales(relleno_cero.transform.scale.x, 0.0));

        let (_, relleno_negativa) = barras_de(&mut app, negativa);
        assert_eq!(
            relleno_negativa.color,
            Color::srgb(0.95, 0.2, 0.2),
            "la vida negativa se recorta a 0 → rojo"
        );
        assert!(casi_iguales(relleno_negativa.transform.scale.x, 0.0));
        assert!(
            casi_iguales(relleno_negativa.transform.translation.x, -27.5),
            "la barra vacía se desplaza −(55·1)·0.5 = −27.5 px"
        );

        let (_, relleno_rebosada) = barras_de(&mut app, rebosada);
        assert_eq!(
            relleno_rebosada.color,
            Color::srgb(0.2, 0.9, 0.3),
            "15/10 se recorta a 1 → verde"
        );
        assert!(casi_iguales(relleno_rebosada.transform.scale.x, 1.0));
        assert!(casi_iguales(relleno_rebosada.transform.translation.x, 0.0));
    }

    // ---- Bloque 7: actualización de las barras de vida (doc 026 §2, plan 088) --
    //
    // `actualizar_barras_vida` escucha `Changed<Estadisticas>` sobre las unidades
    // y reescribe **solo el relleno** (el fondo queda intacto): `scale.x` al
    // nuevo porcentaje, desplazamiento anclado a la izquierda y color del semáforo
    // de `obtener_color_salud`. La mutación en tests usa el patrón del repo
    // (`world_mut().get_mut::<Estadisticas>(e)`), que marca el tick de cambio.

    /// El camino feliz del daño: una ficha de 10/10 (verde, ancho completo) baja
    /// a 5/10 — el relleno se encoge a la mitad (`scale.x = 0.5`), se desplaza
    /// anclado a la izquierda (−13.75 px) y el semáforo pasa de verde a amarillo.
    #[test]
    fn el_dano_encoge_el_relleno_y_amarillea() {
        let mut app = app_barras_actualizables();
        let unidad = ficha_con_vida(&mut app, 10, 10);

        app.update(); // fotograma 1: la barra nace 10/10 (verde, ancho completo)
        app.world_mut()
            .get_mut::<Estadisticas>(unidad)
            .unwrap()
            .vida_actual = 5;
        app.update(); // fotograma 2: Changed<Estadisticas> dispara, la barra se actualiza

        let (_, relleno) = barras_de(&mut app, unidad);
        assert!(
            casi_iguales(relleno.transform.scale.x, 0.5),
            "50 % de vida ocupa la mitad del ancho"
        );
        assert!(
            casi_iguales(relleno.transform.translation.x, -13.75),
            "el relleno al 50 % se desplaza −(55·0.5)·0.5 = −13.75 px"
        );
        assert_eq!(
            relleno.color,
            Color::srgb(0.95, 0.8, 0.15),
            "50 % es amarillo (la frontera cae en el amarillo)"
        );
    }

    /// El camino inverso (curación): de 2/10 (rojo, quinta parte) a 8/10 el
    /// relleno **crece** (0.8, −5.5 px) y el semáforo vuelve de rojo a verde.
    #[test]
    fn la_curacion_hace_crecer_el_relleno_y_reverdece() {
        let mut app = app_barras_actualizables();
        let unidad = ficha_con_vida(&mut app, 2, 10);

        app.update();
        app.world_mut()
            .get_mut::<Estadisticas>(unidad)
            .unwrap()
            .vida_actual = 8;
        app.update();

        let (_, relleno) = barras_de(&mut app, unidad);
        assert!(
            casi_iguales(relleno.transform.scale.x, 0.8),
            "80 % de vida ocupa ocho décimos del ancho"
        );
        assert!(
            casi_iguales(relleno.transform.translation.x, -5.5),
            "el relleno al 80 % se desplaza −(55·0.2)·0.5 = −5.5 px"
        );
        assert_eq!(
            relleno.color,
            Color::srgb(0.2, 0.9, 0.3),
            "80 % es verde (la curación recobra el color)"
        );
    }

    /// La puerta `Changed<Estadisticas>`: sin mutación, los fotogramas siguientes
    /// **no tocan** el relleno — se queda con el valor con el que nació (4/10:
    /// 0.4, −16.5 px, amarillo). El sistema es reactivo, no un repintado por frame.
    #[test]
    fn sin_cambio_de_estadisticas_el_relleno_queda_intacto() {
        let mut app = app_barras_actualizables();
        let unidad = ficha_con_vida(&mut app, 4, 10);

        app.update();
        app.update();
        app.update();

        let (_, relleno) = barras_de(&mut app, unidad);
        assert!(
            casi_iguales(relleno.transform.scale.x, 0.4),
            "sin cambio el ancho sigue siendo el del nacimiento"
        );
        assert!(
            casi_iguales(relleno.transform.translation.x, -16.5),
            "sin cambio el desplazamiento sigue siendo −(55·0.6)·0.5 = −16.5 px"
        );
        assert_eq!(
            relleno.color,
            Color::srgb(0.95, 0.8, 0.15),
            "40 % es amarillo y no se repinta"
        );
    }

    /// La actualización solo toca el **relleno**: el fondo conserva su ancho
    /// completo (`scale.x = 1.0`), su offset centrado y su gris oscuro, aunque la
    /// ficha caiga a 3/10 (cuyo relleno sería 0.3 / −19.25 px / rojo).
    #[test]
    fn el_fondo_no_se_toca_al_actualizar() {
        let mut app = app_barras_actualizables();
        let unidad = ficha_con_vida(&mut app, 10, 10);

        app.update();
        app.world_mut()
            .get_mut::<Estadisticas>(unidad)
            .unwrap()
            .vida_actual = 3;
        app.update();

        let (fondo, relleno) = barras_de(&mut app, unidad);
        assert!(
            casi_iguales(fondo.transform.scale.x, 1.0),
            "el fondo siempre mide todo el ancho"
        );
        assert!(
            casi_iguales(fondo.transform.translation.x, 0.0),
            "el fondo sigue centrado bajo la ficha"
        );
        assert_eq!(
            fondo.color,
            Color::srgba(0.1, 0.1, 0.1, 0.85),
            "el fondo conserva su gris oscuro translúcido"
        );
        assert!(
            casi_iguales(relleno.transform.scale.x, 0.3),
            "30 % de vida ocupa tres décimos del ancho"
        );
        assert!(
            casi_iguales(relleno.transform.translation.x, -19.25),
            "el relleno al 30 % se desplaza −(55·0.7)·0.5 = −19.25 px"
        );
        assert_eq!(
            relleno.color,
            Color::srgb(0.95, 0.8, 0.15),
            "30 % es amarillo (30 % > 25 %)"
        );
    }

    /// Una unidad **sin barra** (cero hijas) con `Changed<Estadisticas>` no pefa:
    /// el bucle de hijas no encuentra nada que actualizar. La app registra solo el
    /// sistema de actualización (sin el de nacimiento), así que la ficha nace sin
    /// barras y el cambio de vida recorre la nada sin pánico.
    #[test]
    fn una_ficha_sin_hijas_no_pane_a_un_cambio() {
        let mut app = app_render();
        app.add_systems(Update, actualizar_barras_vida);
        let unidad = ficha_con_vida(&mut app, 10, 10);

        app.update();
        app.world_mut()
            .get_mut::<Estadisticas>(unidad)
            .unwrap()
            .vida_actual = 1;
        app.update(); // sin pánico: no hay hijas que iterar

        assert_eq!(
            hijas_de(&mut app, unidad),
            0,
            "la ficha sigue sin barra: el sistema no inventa hijas"
        );
    }

    /// Cada unidad actualiza **solo su** relleno: de dos fichas nacidas 10/10, la
    /// que baja a 4/10 se encoge y amarillea, mientras la otra sigue ancha y verde
    /// — los materiales del relleno son por unidad, no compartidos (lo compartido
    /// es solo la malla `Rectangle`).
    #[test]
    fn cada_unidad_actualiza_solo_su_relleno() {
        let mut app = app_barras_actualizables();
        let herida = ficha_con_vida(&mut app, 10, 10);
        let intacta = ficha_con_vida(&mut app, 10, 10);

        app.update();
        app.world_mut()
            .get_mut::<Estadisticas>(herida)
            .unwrap()
            .vida_actual = 4;
        app.update();

        let (_, relleno_herida) = barras_de(&mut app, herida);
        assert!(
            casi_iguales(relleno_herida.transform.scale.x, 0.4),
            "la herida se encoge a 0.4"
        );
        assert!(
            casi_iguales(relleno_herida.transform.translation.x, -16.5),
            "la herida se desplaza −16.5 px"
        );
        assert_eq!(
            relleno_herida.color,
            Color::srgb(0.95, 0.8, 0.15),
            "40 % es amarillo"
        );

        let (_, relleno_intacta) = barras_de(&mut app, intacta);
        assert!(
            casi_iguales(relleno_intacta.transform.scale.x, 1.0),
            "la intacta sigue ancha"
        );
        assert!(
            casi_iguales(relleno_intacta.transform.translation.x, 0.0),
            "la intacta sigue centrada"
        );
        assert_eq!(
            relleno_intacta.color,
            Color::srgb(0.2, 0.9, 0.3),
            "la intacta sigue verde"
        );
    }

    /// Las guardas del doc 026, ahora **en vivo** (el bloque 6 las fijó en el
    /// spawn): la misma ficha cae a 0/0 (guarda `.max(1)`: rojo, vacía, −27.5 px)
    /// y rebota a 15/10 (clamp superior: verde, ancha, 0 px). Sin pánico en ningún
    /// salto.
    #[test]
    fn los_extremos_en_vivo_se_recortan() {
        let mut app = app_barras_actualizables();
        let unidad = ficha_con_vida(&mut app, 10, 10);

        app.update();
        {
            let mut stats = app.world_mut().get_mut::<Estadisticas>(unidad).unwrap();
            stats.vida_actual = 0;
            stats.vida_maxima = 0;
        }
        app.update();

        let (_, relleno_cero) = barras_de(&mut app, unidad);
        assert_eq!(
            relleno_cero.color,
            Color::srgb(0.95, 0.2, 0.2),
            "0/0 se guarda como 0/1 → rojo"
        );
        assert!(
            casi_iguales(relleno_cero.transform.scale.x, 0.0),
            "la barra muere vacía"
        );
        assert!(
            casi_iguales(relleno_cero.transform.translation.x, -27.5),
            "la barra vacía se desplaza −(55·1)·0.5 = −27.5 px"
        );

        {
            let mut stats = app.world_mut().get_mut::<Estadisticas>(unidad).unwrap();
            stats.vida_actual = 15;
            stats.vida_maxima = 10;
        }
        app.update();

        let (_, relleno_rebosada) = barras_de(&mut app, unidad);
        assert_eq!(
            relleno_rebosada.color,
            Color::srgb(0.2, 0.9, 0.3),
            "15/10 se recorta a 1 → verde"
        );
        assert!(
            casi_iguales(relleno_rebosada.transform.scale.x, 1.0),
            "el clamp superior llena la barra"
        );
        assert!(
            casi_iguales(relleno_rebosada.transform.translation.x, 0.0),
            "la barra llena vuelve al centro"
        );
    }

    /// Una cadena de daño que cruza los umbrales del semáforo en una misma vida:
    /// 6/10 verde, 5/10 **amarillo en la frontera 0.5**, 3/10 amarillo, 2/10 rojo
    /// y 0/10 rojo vacío. Cada `update()` reevalúa `obtener_color_salud` con el
    /// nuevo porcentaje — la barra no se queda clavada en el color del nacimiento.
    #[test]
    fn el_cruce_de_umbrales_repinta_el_semaforo_en_cadena() {
        let mut app = app_barras_actualizables();
        let unidad = ficha_con_vida(&mut app, 10, 10);
        let verde = Color::srgb(0.2, 0.9, 0.3);
        let amarillo = Color::srgb(0.95, 0.8, 0.15);
        let rojo = Color::srgb(0.95, 0.2, 0.2);

        app.update();

        for (vida, color, escala, offset) in [
            (6, verde, 0.6, -11.0),
            (5, amarillo, 0.5, -13.75),
            (3, amarillo, 0.3, -19.25),
            (2, rojo, 0.2, -22.0),
            (0, rojo, 0.0, -27.5),
        ] {
            app.world_mut()
                .get_mut::<Estadisticas>(unidad)
                .unwrap()
                .vida_actual = vida;
            app.update();

            let (_, relleno) = barras_de(&mut app, unidad);
            assert_eq!(relleno.color, color, "{vida}/10 pinta {color:?}");
            assert!(
                casi_iguales(relleno.transform.scale.x, escala),
                "la escala a {vida}/10 es {escala}"
            );
            assert!(
                casi_iguales(relleno.transform.translation.x, offset),
                "el offset a {vida}/10 es {offset}"
            );
        }
    }
}
