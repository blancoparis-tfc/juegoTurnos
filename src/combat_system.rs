use crate::environment_system::{EntornoBatalla, obtener_bono_defensa_terreno};
use crate::game_systems::{EconomiaUnidad, Estadisticas, PosicionHex, TableroTactico, Unidad};
use crate::hex_grid::HexCoord;
use crate::vfx_system::EventoTextoFlotante;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

//
// 1. Componentes de combate y rasgos
//

/// Rasgos de combate de una unidad (triángulo de ventajas del GDD).
/// Sin datos payload: el enum ocupa 1 byte y se copia gratis (Copy),
/// lo que lo hace ideal para compararlo y guardarlo en HashSet/Vec.
/// Los rasgos nuevos que añadas exigen decidir su pareja en `tiene_ventaja_rasgo`
/// (la arista Anticaballería→Caballería ya está codificada: decisión del GDD 03).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum RasgoCombate {
    InfanteriaLigera,
    Distancia,
    Cabelleria,
    Anticaballeria,
}

/// Componente con la identidad militar de la unidad: cómo golpea, cómo se
/// defiende y en qué bando juega. No cambia durante la partida (lo inmutable
/// del diseño); lo mutable (vida, XP) vive en `Estadisticas`/`Experiencia`.
#[derive(Component, Debug)]
pub struct PerfilCombate {
    pub dano_base: i32,
    pub defensa_base: i32,
    pub rango_ataque: u32, // <-- Nuevo: 1 = cuerpo a cuerpo, 2+ = distancia (doc 013)
    pub rasgos: Vec<RasgoCombate>, // Permite tener varios rasgos (híbridos, doc 004)
    pub bando_jugador: bool,
}

/// Progreso de la unidad dentro de la partida. `Default` permite spawnear con
/// xp=0/nivel=0 sin repetirlo en cada `commands.spawn`.
#[derive(Component, Debug, Default)]
pub struct Experiencia {
    pub xp_actual: u32,
    pub nivel: u32,
}

/// Terreno elevado de la casilla. Los discriminantes (0/1/2) son el "nivel de
/// altura" del GDD: se comparan vía `nivel()` y un futuro delta de altura
/// (regla +15% del GDD, Sección 2).
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Elevacion {
    Llanura = 0,
    Colina = 1,
    Montana = 2,
}

impl Elevacion {
    /// Nivel numérico de altura (usa el discriminante del enum).
    /// Un solo punto de conversión enum→número: los condicionales comparan
    /// `nivel()` legiblemente en vez de hacer casts sueltos.
    pub fn nivel(&self) -> i32 {
        *self as i32
    }
}

impl Experiencia {
    /// Calcula la experiencia necesaria para alcanzar el siguiente nivel
    pub fn xp_para_siguiente_nivel(&self) -> u32 {
        100 * (self.nivel + 1)
    }
}

//
// 2. MENSAJES (Comunicación entre Sistemas — Bevy 0.20: Message/MessageReader/MessageWriter)
//

/// Orden de ataque: la la IA, el ratón o un contraataque la emiten; no contiene
/// nada de resolución, solo quién ataca a quién (desacopla la decisión de su cálculo).
#[derive(Message, Debug, Clone)]
pub struct EventoAtaque {
    pub atacante: Entity,
    pub defensor: Entity,
    pub es_contraataque: bool, // Evita bucles infinitos de respuesta
}

/// Notificación de muerte: solo la emite `procesar_combate` tras detectar
/// vida <= 0. `gestionar_bajas` la consume para limpiar el tablero; doc 011 la
/// usa para purgar la ColaIniciativa.
#[derive(Message, Debug, Clone)]
pub struct EventoUnidadEliminada {
    pub victima: Entity,
    pub asesino: Entity,
}

/// Evento que se dispara cuando una unidad sube de nivel (útil para efectos visuales o UI)
#[derive(Message, Debug)]
pub struct EventoSubidaNivel {
    pub entidad: Entity,
    pub nuevo_nivel: u32,
}

/// Sistema A: resuelve los ataques encolados durante el frame.
///
/// Lee los `EventoAtaque` pendientes (el `MessageReader` recuerda qué ya leyó
/// este sistema, no repite eventos), aplica el triángulo de rasgos + altura +
/// flanqueo y escribe vida/XP. Si alguien muere, emite `EventoUnidadEliminada`
/// para que otros sistemas reaccionen (bajas, cola de iniciativa, IA).
///
/// Dos queries deliberadas: `query_info` (solo lectura de todo el tablero) y
/// `query_estado` (mutable de vida/XP). Así se pueden inspeccionar posiciones y
/// perfiles de todos mientras se modifican stats sin violar los préstamos de Rust.
pub fn procesar_combate(
    mut commands: Commands, // Permite encolar eventos diferentes de forma segura
    mut eventos_ataque: MessageReader<EventoAtaque>,
    mut eventos_muerte: MessageWriter<EventoUnidadEliminada>,
    // Consultamos datos de lectura para calcular bonos
    query_info: Query<(&PosicionHex, &PerfilCombate, &Elevacion), With<Unidad>>,
    // Consultamos datos mutables para aplica daño y xp
    mut query_estado: Query<(&mut Estadisticas, &mut Experiencia), With<Unidad>>,
    tablero: Res<TableroTactico>, // <- Para consultar el terreno del defensor
    entorno: Res<EntornoBatalla>, // <- Para consulta lluvia/ noche
    mut ev_vfx: MessageWriter<EventoTextoFlotante>,
) {
    // .read() entrega solo los eventos no consumidos por este sistema (cursor propio)
    for evento in eventos_ataque.read() {
        // El atacante o el defensor pueden haber sido despawneados este mismo frame
        // (contraataque previo, doc 012): si la entidad ya no existe, este ataque se descarta.
        // La posicion del atacante no se usa todavia (el flanqueo ya la mira en el
        // bucle de arriba); el guion bajo evita el aviso sin borrar el desestructurado.
        let Ok((pos_atk, perfil_atk, elev_atk)) = query_info.get(evento.atacante) else {
            continue;
        };
        let Ok((pos_def, perfil_def, elev_def)) = query_info.get(evento.defensor) else {
            continue;
        };

        if evento.es_contraataque {
            tracing::info!(
                "🔄 ¡CONTRAATAQUE! {:?} responde al golpe de {:?}",
                evento.atacante,
                evento.defensor
            );
        }
        // El multiplicador es f32 para poder apilar bonos porcentuales (1.25 = +25%).
        let mut multiplicador_dano = 1.0;

        // 1. Bono del Triángulo de Combate (+25% daño)
        if tiene_ventaja_rasgo(&perfil_atk.rasgos, &perfil_def.rasgos) {
            multiplicador_dano += 0.25;
            tracing::trace!("⚔️ ¡Ventaja de rasgo aplicada! (+25%)");
        }

        // 2. Bono de Altura (Sección 2 del GDD: +15% si ataca desde arriba)
        if elev_atk.nivel() > elev_def.nivel() {
            multiplicador_dano += 0.15;
            tracing::trace!("⛰️ ¡Bono de altura aplicado! (+15%)")
        }

        // 3. Penalización climática para ataques a distancia (Lluvia = -20%)
        if perfil_atk.rasgos.contains(&RasgoCombate::Distancia) {
            multiplicador_dano *= entorno.multiplicador_dano_distancia();
        }
        // 4. Penalización por Contraataque (-25% de potencia por defenderse)

        if evento.es_contraataque {
            multiplicador_dano *= 0.75
        }

        // 5. Cálculo de Defensa: Defensa Base + Bono de Terreno (Bosque/Montaña/Agua)

        let terreno_defensor = tablero
            .casillas
            .get(&pos_def.0)
            .copied()
            .unwrap_or(crate::hex_grid::TipoTerreno::Llanura);

        let bono_terreno = obtener_bono_defensa_terreno(terreno_defensor);

        // 6. Flanqueo Colectivo (Sección 6 del GDD: aliados con distinto rasgo rodeando al objetivo)
        // pos_def.0 extrae el HexCoord dentro de la tuple struct PosicionHex
        let flanqueado = if !evento.es_contraataque {
            verificar_flanqueo_colectivo(
                pos_def.0,
                perfil_atk.bando_jugador,
                &perfil_atk.rasgos,
                &query_info,
            )
        } else {
            false
        };

        let defensa_efectiva = if flanqueado {
            tracing::info!(
                "🛡️💥 ¡Ataque Combinado! Anula defensa base y cobertura de {:?}.",
                terreno_defensor
            );
            0 // El flanqueo anula tanto la armadura como la cobertura del bosque
        } else {
            (perfil_def.defensa_base + bono_terreno).max(0)
        };

        // Cálculo final determinista: (base × bonos) redondeado − defensa.
        // .max(1): suelo de daño — un defensor muy tanque no puede curarse restando negativo.
        let dano_bruto = (perfil_atk.dano_base as f32 * multiplicador_dano).round() as i32;
        let dano_final = (dano_bruto - defensa_efectiva).max(1); // Mínimo 1 de daño

        // Lanzar el mensaje animado
        let mensaje_dano = if flanqueado {
            format!("-{} ¡FLANQUEO!", dano_final)
        } else {
            format!("-{}", dano_final)
        };
        ev_vfx.write(EventoTextoFlotante {
            coord: pos_def.0,
            mensaje: mensaje_dano,
            color: Color::srgb(1.0, 0.25, 0.25),
        });
        // Fin de lanzar el mensaje animado

        // Aplicamos el daño al defensor (get_mut escribe EN el mundo: otros sistemas ven la vida nueva)
        let mut murio = false;
        if let Ok((mut stats_def, _)) = query_estado.get_mut(evento.defensor) {
            stats_def.vida_actual -= dano_final;
            tracing::info!(
                "💥 Daño infligido: {}. Vida restante de {:?}: {}",
                dano_final,
                evento.defensor,
                stats_def.vida_actual
            );
            if stats_def.vida_actual <= 0 {
                murio = true; // marca el last-hit para el reparto de XP de abajo
            }
        }

        // Otorgamos experiencia (XP) al atacante
        if let Ok((_, mut xp_atk)) = query_estado.get_mut(evento.atacante) {
            if murio {
                xp_atk.xp_actual += 50; // Gran bono por golpe de gracia (last-hit): incentiva rematar
                tracing::info!("⭐ ¡Enemigo eliminado! +50 XP para el atacante");
                // En 0.20 el método es write() (antes send()). Encola el mensaje para
                // que lo consuman los lectores en esta u otras fases del frame.
                eventos_muerte.write(EventoUnidadEliminada {
                    victima: evento.defensor,
                    asesino: evento.atacante,
                });
            } else {
                xp_atk.xp_actual += 10; // XP base por combatir
            }
        }

        // 5. Evaluación de contraataque
        // Condiciones: El defensor sobrevivió, el golpe actual NO era ya un contraataque
        // y ambos están a distancia cuerpo a cuerpo (1 casilla).

        let distancia = pos_atk.0.distancia_a(&pos_def.0);
        if !murio && !evento.es_contraataque && distancia == 1 {
            let nuevo_atacante = evento.defensor;
            let nuevo_defensor = evento.atacante;
            // Encolamos el evento de contraataque para el siguiente fotograma
            commands.queue(move |world: &mut World| {
                world.write_message(EventoAtaque {
                    atacante: nuevo_atacante,
                    defensor: nuevo_defensor,
                    es_contraataque: true,
                });
            });
        }
    }
}

/// Regla del triángulo (GDD Sección 1): Infantería > Distancia > Caballería > Infantería,
/// más la arista ampliada Anticaballería > Caballería (decisión del GDD 03, codificada en el
/// plan 068). Devuelve true si ALGÚN rasgo del atacante tiene ventaja sobre ALGÚN rasgo del
/// defensor (híbridos incluidos). No es simétrica: el primer argumento es el atacante.
fn tiene_ventaja_rasgo(atacante: &[RasgoCombate], defensor: &[RasgoCombate]) -> bool {
    // `for &atk` desestructura la &RasgoCombate del Vec y copia el enum (es Copy)
    for &atk in atacante {
        for &def in defensor {
            // match sobre la TUPLA de ambos enums: cada rama exige las dos variantes
            match (atk, def) {
                (RasgoCombate::InfanteriaLigera, RasgoCombate::Distancia) => return true,
                (RasgoCombate::Distancia, RasgoCombate::Cabelleria) => return true,
                (RasgoCombate::Cabelleria, RasgoCombate::InfanteriaLigera) => return true,
                (RasgoCombate::Anticaballeria, RasgoCombate::Cabelleria) => return true,
                _ => {} // sin ventaja para este par: prueba la siguiente combinación
            }
        }
    }
    false
}

/// GDD Sección 6: si aliados del atacante rodean al objetivo con un rasgo que el
/// atacante NO tiene, la defensa del objetivo queda anulada (0).
/// Solo lee (recibe `&Query` inmutable): no toca el mundo.
fn verificar_flanqueo_colectivo(
    pos_objetivo: HexCoord,
    bando_atacante: bool,
    rasgos_atacante: &[RasgoCombate],
    query_info: &Query<(&PosicionHex, &PerfilCombate, &Elevacion), With<Unidad>>,
) -> bool {
    // Los 6 vecinos del objetivo (anillo de radio 1, sin contar su propia casilla)
    let vecinos = pos_objetivo.obtener_todos_los_vecinos();
    // HashSet en vez de Vec: deduplica rasgos (dos piqueros adyacentes cuentan como uno)
    let mut rasgos_aliados_adyacentes = HashSet::new();

    // Revisamos qué aliados del atacante están "tocando" al enemigo (en casilla vecina)
    for (pos, perfil, _) in query_info.iter() {
        if perfil.bando_jugador == bando_atacante && vecinos.contains(&pos.0) {
            for &r in &perfil.rasgos {
                rasgos_aliados_adyacentes.insert(r);
            }
        }
    }
    // Basta un aliado adyacente con un rasgo DISTINTO al del atacante principal para
    // activar la sinergia
    rasgos_aliados_adyacentes
        .iter()
        .any(|r| !rasgos_atacante.contains(r))
}

/// Sistema B: consume las muertes y borra las unidades del mundo.
/// Separado a propósito de `procesar_combate`: otros consumidores del mismo
/// mensaje (limpieza de ColaIniciativa, contadores de bajas, IA) pueden leerlo
/// sin enterarse del despawn.
pub fn gestionar_bajas(
    mut commands: Commands,
    mut eventos_muerte: MessageReader<EventoUnidadEliminada>,
) {
    for evento in eventos_muerte.read() {
        // commands encola la orden (no borra al instante); se aplica en ApplyDeferred.
        // Aquí evaluaríamos antes si es Héroe para enviarlo a la lista de "Heridos" (campaña).
        // Ojo: despawn NO borra de la ColaIniciativa — doc 011 (limpiar_cola_iniciativa) se encarga.
        commands.entity(evento.victima).despawn();
        tracing::info!("💀 Entidad {:?} eliminada del tablero.", evento.victima);
    }
}

/// Sistema Update: Comprueba si alguna unidad superó su umbral de XP y aplica mejoras permanentes
pub fn procesar_subida_nivel(
    mut query: Query<
        (
            Entity,
            &mut Experiencia,
            &mut Estadisticas,
            &mut PerfilCombate,
            &EconomiaUnidad,
            &PosicionHex,
        ),
        (With<Unidad>, Changed<Experiencia>),
    >,
    mut eventos_nivel: MessageWriter<EventoSubidaNivel>,
    mut ev_vfx: MessageWriter<EventoTextoFlotante>,
) {
    for (entidad, mut xp, mut stats, mut perfil, econ, pos) in query.iter_mut() {
        let mut umbral = xp.xp_para_siguiente_nivel();

        // Usamos un bucle 'while' por si una unidad gana tanta XP de golpe que sube 2 niveles
        while xp.xp_actual >= umbral {
            xp.xp_actual -= umbral;
            xp.nivel += 1;

            // Calculamos las mejoras permanentes según si es héroe o tropa regular
            let (bono_vida, bono_dano, bono_defensa) = if econ.es_heroe {
                (15, 4, 2) // Los héroes crecen más rápido
            } else {
                (10, 3, 1) // Los veteranos regulares tienen un crecimiento más lento
            };

            // Aplicamos las mejoras a las estadísticas base
            stats.vida_maxima += bono_vida;

            // Curamos la vida ganada más un extra de adrenalina en combate (+ 10 PV)
            stats.vida_actual = (stats.vida_actual + bono_vida + 10).min(stats.vida_maxima);

            perfil.dano_base += bono_dano;
            perfil.defensa_base += bono_defensa;

            tracing::info!(
                "🎉 ¡SUBIDA DE NIVEL! Unidad {:?} alcanza el Nivel {}! (+{} Vida Máx, +{} Daño, +{} Defensa)",
                entidad,
                xp.nivel,
                bono_vida,
                bono_dano,
                bono_defensa
            );

            ev_vfx.write(EventoTextoFlotante {
                coord: pos.0,
                mensaje: format!("¡NIVEL {}!", xp.nivel),
                color: Color::srgb(1.0, 0.85, 0.15), // Dorado brillante
            });

            // Evaluamos si este nivel desbloquea un nuevo rasgo de combate
            evaluar_desbloqueo_rasgos(&mut perfil, xp.nivel, econ.es_heroe);

            // Emitimos el evento por si la interfaz gráfica quiere mostrar un texto flotante
            eventos_nivel.write(EventoSubidaNivel {
                entidad,
                nuevo_nivel: xp.nivel,
            });
            // Recalculamos el umbral para el nuevo nivel
            umbral = xp.xp_para_siguiente_nivel();
        }
    }
}

/// Asigna un nuevo rasgo táctico al alcanzar hitos de nivel (Nivel 2 y Nivel 4)
fn evaluar_desbloqueo_rasgos(perfil: &mut PerfilCombate, nuevo_nivel: u32, es_heroe: bool) {
    // Hito 1: Al llegar al Nivel 2, todas las tropas ganan su segunda especialización
    if nuevo_nivel == 2 {
        let nuevo_rasgo = if perfil.rasgos.contains(&RasgoCombate::InfanteriaLigera) {
            // La Infantería Ligera aprende tácticas de piquero (Anticaballería)
            Some(RasgoCombate::Anticaballeria)
        } else if perfil.rasgos.contains(&RasgoCombate::Distancia) {
            // Los arqueros ganan movilidad montada (jinete arquero; el GDD 04 lo llama «Caballería»)
            Some(RasgoCombate::Cabelleria)
        } else if perfil.rasgos.contains(&RasgoCombate::Cabelleria) {
            // La Caballería aprende combate cerrado (Infantería Ligera)
            Some(RasgoCombate::InfanteriaLigera)
        } else {
            None
        };

        if let Some(rasgo) = nuevo_rasgo {
            if !perfil.rasgos.contains(&rasgo) {
                perfil.rasgos.push(rasgo.clone());
                tracing::info!(
                    "🌟 ¡Especialización desbloqueada! Nuevo rasgo aprendido: {:?}.",
                    rasgo
                )
            }
        }
    }

    // Hito 2: Al llegar al Nivel 4, solo los Héroes desbloquean un tercer rasgo maestro
    if nuevo_nivel == 4 && es_heroe {
        let rasgo_maestro = RasgoCombate::Cabelleria;
        if !perfil.rasgos.contains(&rasgo_maestro) {
            perfil.rasgos.push(rasgo_maestro.clone());
            tracing::info!(
                "👑 ¡Maestría de héroe! Nuevo rasgo aprendido: {:?}.",
                rasgo_maestro,
            )
        }
    }
}

//
// 3. PRUEBAS UNITARIAS — batería documentada en doc/tests/bateria-tests-combat-system.md
//

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment_system::{ClimaActual, MomentoDia};
    use crate::hex_grid::TipoTerreno;
    use bevy::MinimalPlugins;

    // ---- Andamiaje de test ----------------------------------------------------

    /// Orden de ataque de prueba: el sistema gatillo la escribe como `EventoAtaque`
    /// justo antes de `procesar_combate` y se consume sola (no se repite en los
    /// fotogramas siguientes).
    #[derive(Resource)]
    struct OrdenPrueba {
        atacante: Entity,
        defensor: Entity,
        veces: usize,
    }

    fn gatillo_ataque(
        mut commands: Commands,
        orden: Option<ResMut<OrdenPrueba>>,
        mut escritor: MessageWriter<EventoAtaque>,
    ) {
        if let Some(o) = orden {
            for _ in 0..o.veces {
                escritor.write(EventoAtaque {
                    atacante: o.atacante,
                    defensor: o.defensor,
                    es_contraataque: false,
                });
            }
            commands.remove_resource::<OrdenPrueba>();
        }
    }

    /// Espía de `EventoUnidadEliminada`: cuenta cuántos mensajes de muerte se emitieron.
    #[derive(Resource, Default)]
    struct MuertesDetectadas {
        cantidad: u32,
    }

    fn contador_muertes(
        mut contador: ResMut<MuertesDetectadas>,
        mut lector: MessageReader<EventoUnidadEliminada>,
    ) {
        contador.cantidad += lector.read().count() as u32;
    }

    /// Espía de `EventoTextoFlotante` (doc 025): captura los textos flotantes que emiten
    /// el combate y la subida —mensaje, hex de destino y color— para afirmar sobre su
    /// contenido, no solo sobre su cantidad. `EventoTextoFlotante` no deriva `Clone`, así
    /// que el espía guarda una tupla propia en vez del evento.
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

    /// App mínima de test (sin ventana ni audio): registra los tres mensajes, los dos
    /// recursos que lee `procesar_combate` (tablero y entorno) y la cadena real de
    /// sistemas, con el gatillo delante y los espías (muertes y flotantes) detrás.
    ///
    /// Los recursos arrancan «inocuos»: `TableroTactico::default()` es un tablero
    /// vacío (todo hex cae al fallback Llanura, bono 0) y `EntornoBatalla::default()`
    /// es Día + Despejado (multiplicador ×1.0), así que las cifras históricas de los
    /// tests no cambian; los tests del bloque 6 las pisan a mano con
    /// `insertar_terreno`/`fijar_clima`.
    fn app_combate() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<EventoAtaque>()
            .add_message::<EventoUnidadEliminada>()
            .add_message::<EventoTextoFlotante>()
            .init_resource::<MuertesDetectadas>()
            .init_resource::<FlotantesDetectadas>()
            .init_resource::<TableroTactico>()
            .init_resource::<EntornoBatalla>()
            .add_systems(
                Update,
                (
                    gatillo_ataque,
                    procesar_combate,
                    gestionar_bajas,
                    contador_muertes,
                    contador_flotantes,
                )
                    .chain(),
            );
        app
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn_unidad(
        app: &mut App,
        q: i32,
        r: i32,
        bando_jugador: bool,
        rasgos: Vec<RasgoCombate>,
        vida: i32,
        defensa: i32,
        dano: i32,
        elevacion: Elevacion,
    ) -> Entity {
        app.world_mut()
            .spawn((
                Unidad,
                PosicionHex(HexCoord::new(q, r)),
                Estadisticas {
                    vida_actual: vida,
                    vida_maxima: vida,
                    velocidad: 5,
                },
                PerfilCombate {
                    dano_base: dano,
                    defensa_base: defensa,
                    rango_ataque: 1, // cuerpo a cuerpo por defecto: ningún sistema lo lee aún (los consumidores llegan con 013)
                    rasgos,
                    bando_jugador,
                },
                Experiencia::default(),
                elevacion,
            ))
            .id()
    }

    /// Encola un ataque para que el gatillo lo emita en el próximo `update()`.
    fn atacar(app: &mut App, atacante: Entity, defensor: Entity) {
        app.insert_resource(OrdenPrueba {
            atacante,
            defensor,
            veces: 1,
        });
    }

    fn vida(app: &App, e: Entity) -> i32 {
        app.world().get::<Estadisticas>(e).unwrap().vida_actual
    }

    fn xp(app: &App, e: Entity) -> u32 {
        app.world().get::<Experiencia>(e).unwrap().xp_actual
    }

    // ---- Bloque 1: triángulo de rasgos (`tiene_ventaja_rasgo`, puro) ----------

    #[test]
    fn triangulo_cada_arista_da_ventaja() {
        assert!(tiene_ventaja_rasgo(
            &[RasgoCombate::InfanteriaLigera],
            &[RasgoCombate::Distancia]
        ));
        assert!(tiene_ventaja_rasgo(
            &[RasgoCombate::Distancia],
            &[RasgoCombate::Cabelleria]
        ));
        assert!(tiene_ventaja_rasgo(
            &[RasgoCombate::Cabelleria],
            &[RasgoCombate::InfanteriaLigera]
        ));
    }

    #[test]
    fn triangulo_al_reves_no_da_ventaja() {
        assert!(!tiene_ventaja_rasgo(
            &[RasgoCombate::Distancia],
            &[RasgoCombate::InfanteriaLigera]
        ));
        assert!(!tiene_ventaja_rasgo(
            &[RasgoCombate::Cabelleria],
            &[RasgoCombate::Distancia]
        ));
        assert!(!tiene_ventaja_rasgo(
            &[RasgoCombate::InfanteriaLigera],
            &[RasgoCombate::Cabelleria]
        ));
    }

    #[test]
    fn mismo_rasgo_enfrentados_no_da_ventaja() {
        for rasgo in [
            RasgoCombate::InfanteriaLigera,
            RasgoCombate::Distancia,
            RasgoCombate::Cabelleria,
        ] {
            assert!(!tiene_ventaja_rasgo(&[rasgo], &[rasgo]));
        }
    }

    #[test]
    fn hibrido_gana_por_cualquiera_de_sus_aristas() {
        // El híbrido [Distancia, Caballería] ataca a Infantería: gana por la arista
        // Caballería→Infantería, aunque su otro rasgo (Distancia) no sirva aquí.
        assert!(tiene_ventaja_rasgo(
            &[RasgoCombate::Distancia, RasgoCombate::Cabelleria],
            &[RasgoCombate::InfanteriaLigera]
        ));
        // Y al revés: el defensor híbrido no protege si ALGÚN rasgo del atacante pega.
        assert!(tiene_ventaja_rasgo(
            &[RasgoCombate::InfanteriaLigera],
            &[RasgoCombate::Distancia, RasgoCombate::Cabelleria]
        ));
    }

    #[test]
    fn sin_rasgos_no_hay_ventaja() {
        assert!(!tiene_ventaja_rasgo(&[], &[RasgoCombate::Distancia]));
        assert!(!tiene_ventaja_rasgo(&[RasgoCombate::Distancia], &[]));
        assert!(!tiene_ventaja_rasgo(&[], &[]));
    }

    #[test]
    fn la_arista_anticaballeria_contra_caballeria_da_ventaja() {
        // GDD 03 (decisión registrada): la arista ampliada Anticaballería → Caballería
        // entra en el triángulo; el inverso y el par consigo mismo no dan ventaja.
        assert!(tiene_ventaja_rasgo(
            &[RasgoCombate::Anticaballeria],
            &[RasgoCombate::Cabelleria]
        ));
        assert!(!tiene_ventaja_rasgo(
            &[RasgoCombate::Cabelleria],
            &[RasgoCombate::Anticaballeria]
        ));
        assert!(!tiene_ventaja_rasgo(
            &[RasgoCombate::Anticaballeria],
            &[RasgoCombate::Anticaballeria]
        ));
        // La arista basta dentro de una lista híbrida: ALGÚN rasgo del atacante pega.
        assert!(tiene_ventaja_rasgo(
            &[RasgoCombate::Cabelleria, RasgoCombate::Anticaballeria],
            &[RasgoCombate::Cabelleria]
        ));
    }

    // ---- Bloque 2: flanqueo colectivo (indirecto vía procesar_combate) --------
    // Escala común: atacante [Distancia] 25 de daño vs defensor [Infantería]
    // Def 5, ambos Llanura: sin flanqueo round(25)-5 = 20; con flanqueo 25-0 = 25.

    /// Defensor en (0,0) y atacante en (1,0); el test añade al aliado que toque.
    fn escena_flanqueo(app: &mut App) -> (Entity, Entity) {
        let defensor = spawn_unidad(
            app,
            0,
            0,
            false,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            5,
            0,
            Elevacion::Llanura,
        );
        let atacante = spawn_unidad(
            app,
            1,
            0,
            true,
            vec![RasgoCombate::Distancia],
            50,
            0,
            25,
            Elevacion::Llanura,
        );
        (atacante, defensor)
    }

    #[test]
    fn atacante_solo_no_flanquea() {
        let mut app = app_combate();
        let (atk, def) = escena_flanqueo(&mut app);
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 30); // 25 - 5: defensa intacta
    }

    #[test]
    fn aliado_adyacente_con_rasgo_distinto_anula_defensa() {
        let mut app = app_combate();
        let (atk, def) = escena_flanqueo(&mut app);
        spawn_unidad(
            &mut app,
            -1,
            0,
            true,
            vec![RasgoCombate::Cabelleria],
            50,
            0,
            0,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 25); // 25 - 0: defensa anulada
    }

    #[test]
    fn aliado_adyacente_mismo_rasgo_no_flanquea() {
        let mut app = app_combate();
        let (atk, def) = escena_flanqueo(&mut app);
        spawn_unidad(
            &mut app,
            -1,
            0,
            true,
            vec![RasgoCombate::Distancia],
            50,
            0,
            0,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 30);
    }

    #[test]
    fn aliado_a_distancia_2_no_flanquea() {
        let mut app = app_combate();
        let (atk, def) = escena_flanqueo(&mut app);
        spawn_unidad(
            &mut app,
            2,
            0, // fuera del anillo de radio 1 del defensor
            true,
            vec![RasgoCombate::Cabelleria],
            50,
            0,
            0,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 30);
    }

    #[test]
    fn enemigo_adyacente_no_aporta_flanqueo() {
        let mut app = app_combate();
        let (atk, def) = escena_flanqueo(&mut app);
        spawn_unidad(
            &mut app,
            -1,
            0,
            false, // mismo bando que el defensor: no es aliado del atacante
            vec![RasgoCombate::Cabelleria],
            50,
            0,
            0,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 30);
    }

    #[test]
    fn aliado_hibrido_aporta_el_rasgo_nuevo() {
        let mut app = app_combate();
        let (atk, def) = escena_flanqueo(&mut app);
        spawn_unidad(
            &mut app,
            -1,
            0,
            true,
            vec![RasgoCombate::Distancia, RasgoCombate::Cabelleria],
            50,
            0,
            0,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        // El atacante solo tiene [Distancia]; el aliado aporta Caballería al anillo → flanqueo.
        assert_eq!(vida(&app, def), 25);
    }

    // ---- Bloque 3: procesar_combate end-to-end --------------------------------

    #[test]
    fn ventaja_de_rasgo_suma_25_por_ciento() {
        let mut app = app_combate();
        // Roster del esqueleto: Comandante 25/Inf vs Orco Def5/[Dist].
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            10,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            10,
            25,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 24); // daño round(25×1.25)−5 = 26 → vida 50−26 = 24
        assert_eq!(xp(&app, atk), 10); // impacto sin muerte
        assert_eq!(xp(&app, def), 0); // el defensor no gana XP por recibir golpes
    }

    #[test]
    fn bono_de_altura_suma_15_por_ciento() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            0,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::Distancia],
            50,
            0,
            25,
            Elevacion::Colina,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 26); // daño round(25×1.15)−5 = 24 → vida 50−24 = 26
    }

    #[test]
    fn atacar_hacia_arriba_no_da_bono() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            0,
            Elevacion::Colina,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::Distancia],
            50,
            0,
            25,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 30); // daño 25−5 = 20 → vida 50−20 = 30: la comparación es estricta
    }

    #[test]
    fn bonos_apilados_multiplicador_140() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            0,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            0,
            25,
            Elevacion::Colina,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 20); // daño round(25×1.40)−5 = 30 → vida 50−30 = 20
    }

    #[test]
    fn suelo_de_dano_minimo_uno() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            10,
            0,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            0,
            3,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 49); // daño max(1, round(3×1.25)−10) = 1 → vida 50−1 = 49: no se cura
    }

    #[test]
    fn golpe_de_gracia_da_50_xp_y_emite_mensaje() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            20,
            5,
            0,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            10,
            25,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(xp(&app, atk), 50); // last-hit, no +10
        assert_eq!(app.world().resource::<MuertesDetectadas>().cantidad, 1);
    }

    #[test]
    fn atacante_ya_muerto_no_produce_nada() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            0,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            10,
            25,
            Elevacion::Llanura,
        );
        // Simula el contraataque previo (012): el atacante ya no existe en el mundo.
        app.world_mut().despawn(atk);
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(vida(&app, def), 50); // el ataque se descarta con continue
        assert_eq!(app.world().resource::<MuertesDetectadas>().cantidad, 0);
    }

    #[test]
    fn el_cursor_del_reader_no_repite_el_dano() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            0,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            10,
            25,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        app.update(); // segundo fotograma: el mensaje ya fue consumido por el cursor
        assert_eq!(vida(&app, def), 24); // un solo golpe (no 50→24→…)
        assert_eq!(xp(&app, atk), 10);
    }

    // ---- Bloque 4: gestionar_bajas ---------------------------------------------

    #[test]
    fn la_victima_desaparece_del_mundo_y_el_asesino_no() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            20,
            5,
            0,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            10,
            25,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        // El despawn se aplica en ApplyDeferred, dentro del mismo update().
        assert!(app.world().get::<Estadisticas>(def).is_none());
        assert!(app.world().get::<Estadisticas>(atk).is_some());
    }

    // ---- Bloque 5: contraataque (doc 012) -------------------------------------
    // Escala común: A en (1,0) [Distancia] 25 daño/def 5 y D en (0,0) [Distancia]
    // 20 daño/def 5, ambos Llanura y con 50 de vida. Sin ventaja mutua
    // (Distancia solo gana a Caballería): el golpe 1 hace round(25)−5 = 20 y el
    // contraataque round(20×0.75)−5 = 10.
    //
    // Timing: el contraataque se encola con `commands.queue` DENTRO del `.chain()`
    // de `app_combate()`, así que `ApplyDeferred` lo aplica al recurso en el mismo
    // update 1; pero lo lee el cursor de `procesar_combate` en el update 2.

    /// Escala común del bloque: atacante en (1,0), defensor en (0,0).
    fn escena_contraataque(app: &mut App) -> (Entity, Entity) {
        let defensor = spawn_unidad(
            app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            20,
            Elevacion::Llanura,
        );
        let atacante = spawn_unidad(
            app,
            1,
            0,
            true,
            vec![RasgoCombate::Distancia],
            50,
            5,
            25,
            Elevacion::Llanura,
        );
        (atacante, defensor)
    }

    #[test]
    fn el_contraataque_llega_en_el_update_siguiente() {
        let mut app = app_combate();
        let (atk, def) = escena_contraataque(&mut app);
        atacar(&mut app, atk, def);
        app.update();
        // Golpe 1 resuelto; el contraataque quedó encolado (commands.queue).
        assert_eq!(vida(&app, atk), 50); // aún no ha respondido
        assert_eq!(vida(&app, def), 30); // round(25)−5 = 20 de daño
        assert_eq!(app.world().resource::<MuertesDetectadas>().cantidad, 0);
        app.update();
        // El cursor lee el contraataque encolado: round(20×0.75)−5 = 10.
        assert_eq!(vida(&app, atk), 40);
        assert_eq!(vida(&app, def), 30); // el contraataque no daña a su propio atacante
        assert_eq!(xp(&app, def), 10); // el contraatacante gana su XP base
    }

    #[test]
    fn el_contraataque_no_encadena_un_segundo_golpe() {
        let mut app = app_combate();
        let (atk, def) = escena_contraataque(&mut app);
        atacar(&mut app, atk, def);
        app.update(); // golpe 1 + encolado del contraataque
        app.update(); // contraataque (es_contraataque: true)
        app.update(); // la bandera corta la cadena: nada nuevo
        app.update();
        assert_eq!(vida(&app, atk), 40);
        assert_eq!(vida(&app, def), 30);
        assert_eq!(app.world().resource::<MuertesDetectadas>().cantidad, 0);
    }

    #[test]
    fn a_distancia_2_no_hay_contraataque() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            20,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            2,
            0, // a distancia 2: fuera del anillo cuerpo a cuerpo
            true,
            vec![RasgoCombate::Distancia],
            50,
            5,
            25,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        app.update(); // fotograma de sobra: ningún contraataque
        assert_eq!(vida(&app, def), 30); // un solo golpe
        assert_eq!(vida(&app, atk), 50); // inmunidad del arquero (GDD 03)
    }

    #[test]
    fn el_defensor_muerto_no_contraata() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            20, // vida justa para que el golpe 1 sea letal
            5,
            20,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::Distancia],
            50,
            5,
            25,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        assert_eq!(app.world().resource::<MuertesDetectadas>().cantidad, 1);
        assert_eq!(xp(&app, atk), 50); // last-hit
        assert!(app.world().get::<Estadisticas>(def).is_none()); // ya despawned
        app.update(); // sin contraataque: el defensor murió
        assert_eq!(vida(&app, atk), 50);
    }

    #[test]
    fn el_contraataque_no_flanquea() {
        let mut app = app_combate();
        // A con defensa 10: el contraataque round(20×0.75)−10 = 5 solo cuadra si
        // la defensa de A NO se anula.
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            20,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::Distancia],
            50,
            10,
            25,
            Elevacion::Llanura,
        );
        // Aliado de D en (1,1): adyacente a A pero NO a D, con rasgo distinto de
        // D. Si el contraataque flanqueara, la defensa de A valdría 0 (daño 15).
        spawn_unidad(
            &mut app,
            1,
            1,
            false,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            0,
            0,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update(); // golpe 1: 25−5 = 20 (el aliado es de D, no flanquea)
        app.update(); // contraataque: round(20×0.75)−10 = 5
        assert_eq!(vida(&app, atk), 45); // 50−5: la defensa de A sobrevive
    }

    #[test]
    fn el_contraataque_se_descarta_si_su_atacante_muere() {
        let mut app = app_combate();
        let (atk, def) = escena_contraataque(&mut app);
        atacar(&mut app, atk, def);
        app.update(); // golpe 1 + contraataque encolado (su atacante: D)
        // El contraatacante muere antes de su fotograma (baja ajena entre frames).
        app.world_mut().despawn(def);
        app.update();
        // query_info.get(D) falla → continue: el evento encolado se descarta.
        assert_eq!(vida(&app, atk), 50);
        assert_eq!(app.world().resource::<MuertesDetectadas>().cantidad, 0);
    }

    #[test]
    fn el_contraataque_hereda_la_ventaja_de_rasgos() {
        let mut app = app_combate();
        // D [Infantería] contra A [Distancia]: ventaja +25% y penalización ×0.75
        // → round(20×1.25×0.75) = round(18.75) = 19; −def(A) 5 → 14 de daño.
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            5,
            20,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::Distancia],
            50,
            5,
            25,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update(); // golpe 1: A [Distancia] vs D [Infantería] sin ventaja → 25−5 = 20
        app.update(); // contraataque con ventaja: 19−5 = 14
        assert_eq!(vida(&app, atk), 36);
    }

    // ---- Bloque 6: entorno en combate (doc 014 §2) -----------------------------
    // El clima y el terreno entran en `procesar_combate` por dos recursos:
    // `EntornoBatalla` (la lluvia ×0.80 solo muerde a los atacantes con rasgo
    // [Distancia]) y `TableroTactico` (bono de cobertura del defensor: Bosque +5,
    // Montana +8, Agua −3, Casa/Llanura 0; una casilla fuera del tablero cae al
    // fallback Llanura — eso ya lo fijan los tests con tablero vacío).
    //
    // Escala común: atacante con 25 de daño, defensor con 50 de vida, ambos con el
    // mismo rasgo (sin ventaja) y elevación Llanura. Base (Despejado, tablero
    // vacío): daño = 25 − defensa del defensor.

    /// Escribe el terreno de una casilla en `TableroTactico`: la cobertura que
    /// `procesar_combate` lee para el defensor.
    fn insertar_terreno(app: &mut App, q: i32, r: i32, terreno: TipoTerreno) {
        app.world_mut()
            .resource_mut::<TableroTactico>()
            .casillas
            .insert(HexCoord::new(q, r), terreno);
    }

    /// Fija el clima de `EntornoBatalla` antes del ataque.
    fn fijar_clima(app: &mut App, clima: ClimaActual) {
        app.world_mut().resource_mut::<EntornoBatalla>().clima = clima;
    }

    /// Duelo básico: atacante en (1,0) con 25 de daño y defensor en (0,0) con 50 de
    /// vida y la defensa indicada. Mismo rasgo en ambos lados → sin ventaja.
    fn escena_duelo(app: &mut App, rasgo: RasgoCombate, defensa_def: i32) -> (Entity, Entity) {
        let defensor = spawn_unidad(
            app,
            0,
            0,
            false,
            vec![rasgo],
            50,
            defensa_def,
            0,
            Elevacion::Llanura,
        );
        let atacante = spawn_unidad(app, 1, 0, true, vec![rasgo], 50, 0, 25, Elevacion::Llanura);
        (atacante, defensor)
    }

    #[test]
    fn la_lluvia_resta_el_veinte_por_ciento_al_arco() {
        let mut app = app_combate();
        let (atk, def) = escena_duelo(&mut app, RasgoCombate::Distancia, 0);
        fijar_clima(&mut app, ClimaActual::Lluvia);
        atacar(&mut app, atk, def);
        app.update();
        // round(25 × 0.80) − 0 = 20 → vida 30: el −20 % del GDD 06 entra en combate
        assert_eq!(vida(&app, def), 30);
    }

    #[test]
    fn la_lluvia_no_toca_el_dano_cuerpo_a_cuerpo() {
        let mut app = app_combate();
        let (atk, def) = escena_duelo(&mut app, RasgoCombate::InfanteriaLigera, 0);
        fijar_clima(&mut app, ClimaActual::Lluvia);
        atacar(&mut app, atk, def);
        app.update();
        // La rama climática exige el rasgo [Distancia]: el melee pega entero, 25 − 0 = 25.
        assert_eq!(vida(&app, def), 25);
    }

    #[test]
    fn niebla_y_noche_no_tocan_el_dano_en_combate() {
        let mut app = app_combate();
        let (atk, def) = escena_duelo(&mut app, RasgoCombate::Distancia, 0);
        app.world_mut().resource_mut::<EntornoBatalla>().momento = MomentoDia::Noche;
        fijar_clima(&mut app, ClimaActual::Niebla);
        atacar(&mut app, atk, def);
        app.update();
        // La niebla solo recorta alcance (bloque 2 de environment_system) y la noche
        // no toca el daño: ×1.0 → 25 − 0 = 25.
        assert_eq!(vida(&app, def), 25);
    }

    #[test]
    fn el_bosque_del_defensor_suma_cinco_a_su_defensa() {
        let mut app = app_combate();
        let (atk, def) = escena_duelo(&mut app, RasgoCombate::Distancia, 5);
        insertar_terreno(&mut app, 0, 0, TipoTerreno::Bosque);
        atacar(&mut app, atk, def);
        app.update();
        // 25 − (5 + 5) = 15 → vida 35: la cobertura arborea del GDD 06 muerde.
        assert_eq!(vida(&app, def), 35);
    }

    #[test]
    fn la_montana_del_defensor_suma_ocho_a_su_defensa() {
        let mut app = app_combate();
        let (atk, def) = escena_duelo(&mut app, RasgoCombate::Distancia, 5);
        insertar_terreno(&mut app, 0, 0, TipoTerreno::Montana);
        atacar(&mut app, atk, def);
        app.update();
        // 25 − (5 + 8) = 12 → vida 38: la roca fortificada es el mejor bunker.
        assert_eq!(vida(&app, def), 38);
    }

    #[test]
    fn el_agua_resta_tres_a_la_defensa_del_defensor() {
        let mut app = app_combate();
        let (atk, def) = escena_duelo(&mut app, RasgoCombate::Distancia, 5);
        insertar_terreno(&mut app, 0, 0, TipoTerreno::Agua);
        atacar(&mut app, atk, def);
        app.update();
        // 25 − (5 − 3) = 23 → vida 27: el vado expuesto penaliza al defensor.
        assert_eq!(vida(&app, def), 27);
    }

    #[test]
    fn la_defensa_no_baja_de_cero_con_agua() {
        let mut app = app_combate();
        let (atk, def) = escena_duelo(&mut app, RasgoCombate::Distancia, 2);
        insertar_terreno(&mut app, 0, 0, TipoTerreno::Agua);
        atacar(&mut app, atk, def);
        app.update();
        // (2 − 3).max(0) = 0: el suelo evita defensa negativa. Sin el .max(0) el
        // daño sería 26 (vida 24) y el agua «curaría» al defensor.
        assert_eq!(vida(&app, def), 25);
    }

    #[test]
    fn el_flanqueo_anula_la_cobertura_del_bosque() {
        let mut app = app_combate();
        let (atk, def) = escena_flanqueo(&mut app);
        insertar_terreno(&mut app, 0, 0, TipoTerreno::Bosque);
        spawn_unidad(
            &mut app,
            -1,
            0,
            true,
            vec![RasgoCombate::Cabelleria],
            50,
            0,
            0,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        // Sin flanqueo serían 25 − (5 + 5) = 15 → vida 35. El flanqueo anula la
        // armadura Y la cobertura: 25 − 0 = 25 → vida 25 (GDD 03/06).
        assert_eq!(vida(&app, def), 25);
    }

    // ---- Bloque 7: subida de nivel (`procesar_subida_nivel`, doc 017 / GDD 04) ----

    /// Espía de `EventoSubidaNivel`: cuenta los mensajes de subida y guarda el último
    /// `nuevo_nivel` para afirmar sobre la carga del evento, no solo sobre su cantidad.
    #[derive(Resource, Default)]
    struct SubidasDetectadas {
        cantidad: u32,
        ultimo_nivel: u32,
    }

    fn contador_subidas(
        mut contador: ResMut<SubidasDetectadas>,
        mut lector: MessageReader<EventoSubidaNivel>,
    ) {
        for evento in lector.read() {
            contador.cantidad += 1;
            contador.ultimo_nivel = evento.nuevo_nivel;
        }
    }

    /// App mínima de test de subida de nivel: sin combate ni mensajes de ataque — la XP
    /// se fija a mano y solo corren `procesar_subida_nivel` con sus espías detrás
    /// (subidas y textos flotantes).
    fn app_nivel() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<EventoSubidaNivel>()
            .add_message::<EventoTextoFlotante>()
            .init_resource::<SubidasDetectadas>()
            .init_resource::<FlotantesDetectadas>()
            .add_systems(
                Update,
                (procesar_subida_nivel, contador_subidas, contador_flotantes).chain(),
            );
        app
    }

    /// Une `spawn_unidad` con la `EconomiaUnidad` que el query de subida exige y con una
    /// `Experiencia` concreta. El `insert` marca el tick de cambio, así que el
    /// `Changed<Experiencia>` del sistema la ve en el siguiente `update()`. Los `rasgos`
    /// llegan tal cual al `PerfilCombate` (el bloque 8 del 018 los transforma al subir).
    fn veterano_con_xp(
        app: &mut App,
        q: i32,
        r: i32,
        vida: i32,
        xp: u32,
        nivel: u32,
        es_heroe: bool,
        rasgos: Vec<RasgoCombate>,
    ) -> Entity {
        let e = spawn_unidad(app, q, r, true, rasgos, vida, 5, 20, Elevacion::Llanura);
        app.world_mut().entity_mut(e).insert((
            EconomiaUnidad {
                costo_mantenimiento: 0,
                es_heroe,
            },
            Experiencia {
                xp_actual: xp,
                nivel,
            },
        ));
        e
    }

    fn nivel(app: &App, e: Entity) -> u32 {
        app.world().get::<Experiencia>(e).unwrap().nivel
    }

    #[test]
    fn el_umbral_de_xp_suba_cien_por_nivel() {
        // GDD 04: umbral = 100 × (nivel + 1), con el excedente conservado.
        for (nivel, umbral) in [(0, 100), (1, 200), (2, 300), (3, 400)] {
            let xp = Experiencia {
                xp_actual: 0,
                nivel,
            };
            assert_eq!(xp.xp_para_siguiente_nivel(), umbral);
        }
    }

    #[test]
    fn un_regular_subde_nivel_con_sus_bonus() {
        let mut app = app_nivel();
        // Herida a 20/50: la curación tiene que verse, no quedar tapada por el tope.
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            100,
            0,
            false,
            vec![RasgoCombate::InfanteriaLigera],
        );
        app.world_mut()
            .get_mut::<Estadisticas>(e)
            .unwrap()
            .vida_actual = 20;
        app.update();
        let xp = app.world().get::<Experiencia>(e).unwrap();
        assert_eq!(xp.nivel, 1);
        assert_eq!(xp.xp_actual, 0); // el excedente se conserva: 100 − 100
        let stats = app.world().get::<Estadisticas>(e).unwrap();
        assert_eq!(stats.vida_maxima, 60); // +10 de tropa regular
        assert_eq!(stats.vida_actual, 40); // 20 + 10 + 10 de adrenalina, con tope
        let perfil = app.world().get::<PerfilCombate>(e).unwrap();
        assert_eq!(perfil.dano_base, 23); // 20 + 3
        assert_eq!(perfil.defensa_base, 6); // 5 + 1
        let espia = app.world().resource::<SubidasDetectadas>();
        assert_eq!(espia.cantidad, 1);
        assert_eq!(espia.ultimo_nivel, 1);
    }

    #[test]
    fn un_heroe_subde_nivel_con_bonus_mayores() {
        let mut app = app_nivel();
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            100,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
        );
        app.world_mut()
            .get_mut::<Estadisticas>(e)
            .unwrap()
            .vida_actual = 20;
        app.update();
        let xp = app.world().get::<Experiencia>(e).unwrap();
        assert_eq!(xp.nivel, 1);
        assert_eq!(xp.xp_actual, 0);
        let stats = app.world().get::<Estadisticas>(e).unwrap();
        assert_eq!(stats.vida_maxima, 65); // +15 de héroe
        assert_eq!(stats.vida_actual, 45); // 20 + 15 + 10 de adrenalina, con tope
        let perfil = app.world().get::<PerfilCombate>(e).unwrap();
        assert_eq!(perfil.dano_base, 24); // 20 + 4
        assert_eq!(perfil.defensa_base, 7); // 5 + 2
        assert_eq!(app.world().resource::<SubidasDetectadas>().cantidad, 1);
    }

    #[test]
    fn trescientos_xp_suben_dos_niveles_de_un_golpe() {
        let mut app = app_nivel();
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            300,
            0,
            false,
            vec![RasgoCombate::InfanteriaLigera],
        );
        app.world_mut()
            .get_mut::<Estadisticas>(e)
            .unwrap()
            .vida_actual = 20;
        app.update();
        let xp = app.world().get::<Experiencia>(e).unwrap();
        assert_eq!(xp.nivel, 2); // 300 − 100 − 200, el bucle `while` multi-nivel
        assert_eq!(xp.xp_actual, 0);
        let stats = app.world().get::<Estadisticas>(e).unwrap();
        assert_eq!(stats.vida_maxima, 70); // 50 + 10 + 10
        assert_eq!(stats.vida_actual, 60); // 20 → 40 → 60: dos curaciones, tope en 70
        let perfil = app.world().get::<PerfilCombate>(e).unwrap();
        assert_eq!(perfil.dano_base, 26); // 20 + 3 + 3
        assert_eq!(perfil.defensa_base, 7); // 5 + 1 + 1
        // El salto a nivel 2 dispara el hito del 018: la infantería añade su
        // segunda especialización (Anticaballería) de paso por el camino.
        assert_eq!(
            perfil.rasgos,
            vec![RasgoCombate::InfanteriaLigera, RasgoCombate::Anticaballeria]
        );
        let espia = app.world().resource::<SubidasDetectadas>();
        assert_eq!(espia.cantidad, 2); // un evento por nivel
        assert_eq!(espia.ultimo_nivel, 2);
    }

    #[test]
    fn la_adrenalina_no_supera_la_vida_maxima() {
        let mut app = app_nivel();
        // A PV llenos (50/50): la curación «+bono+10» debe chocar con el tope.
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            100,
            0,
            false,
            vec![RasgoCombate::InfanteriaLigera],
        );
        app.update();
        let stats = app.world().get::<Estadisticas>(e).unwrap();
        assert_eq!(stats.vida_maxima, 60);
        assert_eq!(stats.vida_actual, 60); // min(50 + 10 + 10, 60), no 70
        assert_eq!(stats.vida_actual, stats.vida_maxima);
    }

    #[test]
    fn sin_cambio_o_sin_unidad_no_hay_subida() {
        let mut app = app_nivel();
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            50,
            0,
            false,
            vec![RasgoCombate::InfanteriaLigera],
        ); // bajo el umbral
        // Entidad con XP de sobra pero sin `Unidad`: el query la ignora.
        let suelta = app
            .world_mut()
            .spawn((
                Experiencia {
                    xp_actual: 120,
                    nivel: 0,
                },
                EconomiaUnidad {
                    costo_mantenimiento: 0,
                    es_heroe: false,
                },
            ))
            .id();
        app.update();
        assert_eq!(nivel(&app, e), 0); // 50 < 100: nada que hacer
        assert_eq!(app.world().resource::<SubidasDetectadas>().cantidad, 0);
        app.update(); // segundo update sin cambio: la puerta `Changed` la bloquea
        assert_eq!(app.world().resource::<SubidasDetectadas>().cantidad, 0);
        // Re-insertar la XP marca el tick de cambio: ahora sí se procesa.
        app.world_mut().entity_mut(e).insert(Experiencia {
            xp_actual: 120,
            nivel: 0,
        });
        app.update();
        assert_eq!(nivel(&app, e), 1);
        assert_eq!(xp(&app, e), 20); // 120 − 100: excedente conservado
        assert_eq!(app.world().resource::<SubidasDetectadas>().cantidad, 1);
        // La entidad suelta sigue intacta: `With<Unidad>` no es negociable.
        assert_eq!(app.world().get::<Experiencia>(suelta).unwrap().nivel, 0);
    }

    // ---- Bloque 8: desbloqueo de rasgos por hito de nivel (doc 018) -------------
    // Todo vía `procesar_subida_nivel`: la XP se fija a mano y el hito se exercise
    // en su contexto real (dentro del bucle `while`, una llamada por nivel subido).

    /// Rasgos del `PerfilCombate` de la entidad, para asertos legibles del bloque 8.
    fn rasgos_de(app: &App, e: Entity) -> Vec<RasgoCombate> {
        app.world().get::<PerfilCombate>(e).unwrap().rasgos.clone()
    }

    #[test]
    fn al_nivel_dos_la_infanteria_aprende_anticaballeria() {
        let mut app = app_nivel();
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            300,
            0,
            false,
            vec![RasgoCombate::InfanteriaLigera],
        );
        app.update();
        assert_eq!(nivel(&app, e), 2); // el salto pasa por el hito de nivel 2
        assert_eq!(
            rasgos_de(&app, e),
            vec![RasgoCombate::InfanteriaLigera, RasgoCombate::Anticaballeria]
        );
    }

    #[test]
    fn al_nivel_dos_la_distancia_aprende_caballeria() {
        let mut app = app_nivel();
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            300,
            0,
            false,
            vec![RasgoCombate::Distancia],
        );
        app.update();
        assert_eq!(nivel(&app, e), 2);
        assert_eq!(
            rasgos_de(&app, e),
            vec![RasgoCombate::Distancia, RasgoCombate::Cabelleria]
        );
    }

    #[test]
    fn al_nivel_dos_la_caballeria_aprende_infanteria() {
        let mut app = app_nivel();
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            300,
            0,
            false,
            vec![RasgoCombate::Cabelleria],
        );
        app.update();
        assert_eq!(nivel(&app, e), 2);
        assert_eq!(
            rasgos_de(&app, e),
            vec![RasgoCombate::Cabelleria, RasgoCombate::InfanteriaLigera]
        );
    }

    #[test]
    fn sin_rasgo_reconocido_el_nivel_dos_no_aprende_nada() {
        let mut app = app_nivel();
        // Sin rasgos y con un único rasgo fuera del mapa de hitos: la rama `None`.
        let vacia = veterano_con_xp(&mut app, 0, 0, 50, 300, 0, false, vec![]);
        let sola = veterano_con_xp(
            &mut app,
            1,
            0,
            50,
            300,
            0,
            false,
            vec![RasgoCombate::Anticaballeria],
        );
        app.update();
        assert_eq!(nivel(&app, vacia), 2);
        assert_eq!(nivel(&app, sola), 2);
        assert_eq!(rasgos_de(&app, vacia), vec![]);
        assert_eq!(rasgos_de(&app, sola), vec![RasgoCombate::Anticaballeria]);
    }

    #[test]
    fn el_nivel_dos_no_duplica_rasgos_ya_aprendidos() {
        let mut app = app_nivel();
        // Híbrida que ya trae el rasgo que le tocaría aprender: la guarda `contains`.
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            300,
            0,
            false,
            vec![RasgoCombate::Distancia, RasgoCombate::Cabelleria],
        );
        app.update();
        assert_eq!(nivel(&app, e), 2);
        assert_eq!(
            rasgos_de(&app, e),
            vec![RasgoCombate::Distancia, RasgoCombate::Cabelleria]
        );
    }

    #[test]
    fn al_nivel_cuatro_solo_el_heroe_gana_el_rasgo_maestro() {
        let mut app = app_nivel();
        let hereje = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            400,
            3,
            true,
            vec![RasgoCombate::InfanteriaLigera],
        );
        let regular = veterano_con_xp(
            &mut app,
            1,
            0,
            50,
            400,
            3,
            false,
            vec![RasgoCombate::InfanteriaLigera],
        );
        app.update();
        assert_eq!(nivel(&app, hereje), 4);
        assert_eq!(nivel(&app, regular), 4);
        assert_eq!(
            rasgos_de(&app, hereje),
            vec![RasgoCombate::InfanteriaLigera, RasgoCombate::Cabelleria]
        );
        // El regular del mismo salto se queda con su rasgo de origen.
        assert_eq!(
            rasgos_de(&app, regular),
            vec![RasgoCombate::InfanteriaLigera]
        );
    }

    #[test]
    fn el_salto_multi_nivel_pasa_los_hitos_una_sola_vez() {
        let mut app = app_nivel();
        // Héroe de 0 a 4 de un golpe (100+200+300+400): el hito 2 suma Caballería una
        // vez y el maestro del 4 no duplica porque ya lo trajo el hito 2.
        let e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            1000,
            0,
            true,
            vec![RasgoCombate::Distancia],
        );
        app.update();
        assert_eq!(nivel(&app, e), 4);
        assert_eq!(xp(&app, e), 0);
        assert_eq!(
            rasgos_de(&app, e),
            vec![RasgoCombate::Distancia, RasgoCombate::Cabelleria]
        );
        assert_eq!(app.world().resource::<SubidasDetectadas>().cantidad, 4);
    }

    // ---- Bloque 9: textos flotantes emitidos (doc 025, `EventoTextoFlotante`) ----

    #[test]
    fn el_golpe_emite_un_texto_rojo_con_el_dano() {
        let mut app = app_combate();
        // Duelo sin ventaja (mismo rasgo): round(25 × 1.0) − 5 = 20 de daño.
        let (atk, def) = escena_duelo(&mut app, RasgoCombate::InfanteriaLigera, 5);
        atacar(&mut app, atk, def);
        app.update();
        let espia = app.world().resource::<FlotantesDetectadas>();
        assert_eq!(espia.captados.len(), 1);
        let (mensaje, coord, color) = &espia.captados[0];
        assert_eq!(mensaje, "-20");
        assert_eq!(*coord, HexCoord::new(0, 0)); // sobre la casilla del defensor
        assert_eq!(*color, Color::srgb(1.0, 0.25, 0.25)); // el rojo del GDD 03
    }

    #[test]
    fn el_flanqueo_marca_su_texto_con_flanqueo() {
        let mut app = app_combate();
        let (atk, def) = escena_flanqueo(&mut app);
        // Aliado en (-1,0) con rasgo distinto al del atacante: la defensa se anula.
        spawn_unidad(
            &mut app,
            -1,
            0,
            true,
            vec![RasgoCombate::Cabelleria],
            50,
            0,
            0,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        let espia = app.world().resource::<FlotantesDetectadas>();
        assert_eq!(espia.captados.len(), 1);
        let (mensaje, coord, _) = &espia.captados[0];
        assert_eq!(mensaje, "-25 ¡FLANQUEO!"); // 25 − 0: la marca viaja con el golpe
        assert_eq!(*coord, HexCoord::new(0, 0));
    }

    #[test]
    fn el_golpe_letal_tambien_emite_su_texto() {
        let mut app = app_combate();
        // Escena de `golpe_de_gracia_da_50_xp_y_emite_mensaje`: IL > Distancia (+25 %),
        // round(25 × 1.25) − 5 = 26 de daño contra 20 PV → la víctima muere.
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            20,
            5,
            0,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            10,
            25,
            Elevacion::Llanura,
        );
        atacar(&mut app, atk, def);
        app.update();
        // El emisor corre ANTES de aplicar el daño y del despawn: el «-26» se emite
        // aunque el defensor muera en el mismo golpe (last-hit, +50 XP).
        let espia = app.world().resource::<FlotantesDetectadas>();
        assert_eq!(espia.captados.len(), 1);
        assert_eq!(espia.captados[0].0, "-26");
        assert_eq!(espia.captados[0].1, HexCoord::new(0, 0));
        assert_eq!(espia.captados[0].2, Color::srgb(1.0, 0.25, 0.25));
        assert_eq!(app.world().resource::<MuertesDetectadas>().cantidad, 1);
    }

    #[test]
    fn el_ataque_descartado_no_emite_texto() {
        let mut app = app_combate();
        let def = spawn_unidad(
            &mut app,
            0,
            0,
            false,
            vec![RasgoCombate::Distancia],
            50,
            5,
            0,
            Elevacion::Llanura,
        );
        let atk = spawn_unidad(
            &mut app,
            1,
            0,
            true,
            vec![RasgoCombate::InfanteriaLigera],
            50,
            10,
            25,
            Elevacion::Llanura,
        );
        // Espejo de `atacante_ya_muerto_no_produce_nada`: la guarda
        // `let Ok(..) else continue` corre ANTES del emisor, así que un ataque
        // descartado no deja texto flotante alguno.
        app.world_mut().despawn(atk);
        atacar(&mut app, atk, def);
        app.update();
        assert!(app
            .world()
            .resource::<FlotantesDetectadas>()
            .captados
            .is_empty());
        assert_eq!(vida(&app, def), 50);
    }

    #[test]
    fn la_subida_emite_un_texto_dorado_con_el_nivel() {
        let mut app = app_nivel();
        let _e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            100,
            0,
            false,
            vec![RasgoCombate::InfanteriaLigera],
        );
        app.update();
        let espia = app.world().resource::<FlotantesDetectadas>();
        assert_eq!(espia.captados.len(), 1);
        let (mensaje, coord, color) = &espia.captados[0];
        assert_eq!(mensaje, "¡NIVEL 1!");
        assert_eq!(*coord, HexCoord::new(0, 0)); // sobre la casilla de la unidad subida
        assert_eq!(*color, Color::srgb(1.0, 0.85, 0.15)); // el dorado del doc 025
    }

    #[test]
    fn el_salto_multi_nivel_emite_un_texto_por_nivel() {
        let mut app = app_nivel();
        let _e = veterano_con_xp(
            &mut app,
            0,
            0,
            50,
            300,
            0,
            false,
            vec![RasgoCombate::InfanteriaLigera],
        );
        app.update();
        // El bucle `while` escribe una vez por nivel: «¡NIVEL 1!» y «¡NIVEL 2!»
        // sobre la misma casilla, ambos dorados.
        let espia = app.world().resource::<FlotantesDetectadas>();
        assert_eq!(espia.captados.len(), 2);
        assert_eq!(espia.captados[0].0, "¡NIVEL 1!");
        assert_eq!(espia.captados[1].0, "¡NIVEL 2!");
        for (_, coord, color) in &espia.captados {
            assert_eq!(*coord, HexCoord::new(0, 0));
            assert_eq!(*color, Color::srgb(1.0, 0.85, 0.15));
        }
    }
}
