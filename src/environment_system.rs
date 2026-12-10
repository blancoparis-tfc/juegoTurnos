use crate::game_systems::EventoFinRondaGlobal;
use crate::hex_grid::TipoTerreno;
use bevy::prelude::*;

//
// 1. ESTADO AMBIENTALES (Dia/Noche y Clima)
//
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MomentoDia {
    #[default]
    Dia,
    Noche,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClimaActual {
    #[default]
    Despejado,
    Lluvia,
    Niebla,
}

#[derive(Resource, Debug)]
pub struct EntornoBatalla {
    pub ronda_actual: u32,
    pub momento: MomentoDia,
    pub clima: ClimaActual,
}

impl Default for EntornoBatalla {
    fn default() -> Self {
        Self {
            ronda_actual: 1,
            momento: MomentoDia::Dia,
            clima: ClimaActual::Despejado,
        }
    }
}

//
// 2. Reglas de modificadores ambientales
//

impl EntornoBatalla {
    /// Calcula el alcance efectivo de las unidades a distancia según el clima y la hora
    pub fn calcular_rango_efectivo(&self, rango_base: u32) -> u32 {
        // Las unidades cuerpo a cuerpo (rango 1) nunca ven reducido su alcance
        if rango_base <= 1 {
            return 1;
        }

        // De noche o con Niebla densa, la visibilidad cae y los arqueros solo disparan a 1 casilla
        if self.momento == MomentoDia::Noche || self.clima == ClimaActual::Niebla {
            return 1;
        }

        rango_base
    }

    /// Devuelve el multiplicador de daño para unidades con rasgo Distancia
    pub fn multiplicador_dano_distancia(&self) -> f32 {
        match self.clima {
            ClimaActual::Lluvia => 0.80, // -20% de daño por cuerdas de arco mojadas y viento
            _ => 1.0,
        }
    }
}

/// Devuelve el bono plano de defensa que otorga el tipo de terreno donde pisa el defensor

pub fn obtener_bono_defensa_terreno(terreno: TipoTerreno) -> i32 {
    match terreno {
        TipoTerreno::Llanura => 0,
        TipoTerreno::Bosque => 5,  // +5 Defensa por cobertura arbórea
        TipoTerreno::Montana => 8, // +8 Defensa por posición fortificada en roca
        TipoTerreno::Agua => -3,   // -3 Defensa por vulnerabilida en vado/agua
        TipoTerreno::Casa => 0, // No esta en el GGD, ponemos un 0, pero se habla de subir un 20% la defensa.
    }
}

//
// 3. SISTEMA DE AVANCE AMBIENTAL POR RONDA
//

/// Sistema update: Avanza el cliclo Día/Noche cada 3 rondas globales

pub fn actualizar_entorno_ronda(
    mut eventos_fin_ronda: MessageReader<EventoFinRondaGlobal>,
    mut entorno: ResMut<EntornoBatalla>,
) {
    for _ in eventos_fin_ronda.read() {
        entorno.ronda_actual += 1;

        // Cada 3 rondas alternamos entre Dia y Noche
        if (entorno.ronda_actual - 1) % 3 == 0 {
            entorno.momento = match entorno.momento {
                MomentoDia::Dia => {
                    tracing::info!(
                        "🌙 ¡Cae la NOCHE! El alcance de los ataques a distancia se reduce a 1."
                    );
                    MomentoDia::Noche
                }
                MomentoDia::Noche => {
                    tracing::info!("☀️ ¡Amanece! Se restaura la visibilidad normal en el tablero.");
                    MomentoDia::Dia
                }
            };
        }
        tracing::info!(
            "🌍 Ronda {} | Momento: {:?} | Clima: {:?}",
            entorno.ronda_actual,
            entorno.momento,
            entorno.clima
        );
    }
}

//
// 4. TESTS — batería documentada en `doc/tests/bateria-tests-environment-system.md`
//

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::MinimalPlugins;

    // ---- Andamiaje de test ----------------------------------------------------

    /// App mínima de test (sin ventana ni audio): registra el mensaje que dispara el
    /// sistema y el recurso `EntornoBatalla`. No hacen falta espías: el propio
    /// recurso es el estado observable del avance ambiental.
    fn app_entorno() -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .add_message::<EventoFinRondaGlobal>()
            .init_resource::<EntornoBatalla>()
            .add_systems(Update, actualizar_entorno_ronda);
        app
    }

    /// Gatillo: encola `veces` `EventoFinRondaGlobal` en el correo; el próximo
    /// `app.update()` los consume `actualizar_entorno_ronda` (mismo patrón
    /// `write_message` que la batería de `game_systems`).
    fn enviar_fin_de_ronda(app: &mut App, veces: usize) {
        for _ in 0..veces {
            app.world_mut().write_message(EventoFinRondaGlobal);
        }
    }

    /// Entorno con momento y clima a mano y la ronda en su valor por defecto (1).
    fn entorno_con(momento: MomentoDia, clima: ClimaActual) -> EntornoBatalla {
        EntornoBatalla {
            ronda_actual: 1,
            momento,
            clima,
        }
    }

    // ---- Bloque 1 — Estado inicial ---------------------------------------------

    #[test]
    fn el_entorno_por_defecto_empieza_en_ronda_1_dia_despejado() {
        let entorno = EntornoBatalla::default();
        assert_eq!(
            entorno.ronda_actual, 1,
            "El estado inicial del GDD 06 arranca en la ronda 1"
        );
        assert_eq!(
            entorno.momento,
            MomentoDia::Dia,
            "La partida empieza de día"
        );
        assert_eq!(
            entorno.clima,
            ClimaActual::Despejado,
            "La partida empieza con el cielo despejado"
        );
    }

    // ---- Bloque 2 — Alcance efectivo (`calcular_rango_efectivo`) ----------------

    #[test]
    fn arquero_de_dia_despejado_dispara_a_su_rango_completo() {
        let entorno = entorno_con(MomentoDia::Dia, ClimaActual::Despejado);
        assert_eq!(
            entorno.calcular_rango_efectivo(2),
            2,
            "De día y despejado el arquero dispara a su rango completo"
        );
        assert_eq!(
            entorno.calcular_rango_efectivo(3),
            3,
            "Lo mismo vale para rangos mayores"
        );
    }

    #[test]
    fn la_noche_recorta_al_arquero_a_un_hexagono() {
        let entorno = entorno_con(MomentoDia::Noche, ClimaActual::Despejado);
        assert_eq!(
            entorno.calcular_rango_efectivo(2),
            1,
            "De noche la visibilidad cae y el arquero solo dispara a 1 hexágono (GDD 06)"
        );
    }

    #[test]
    fn la_niebla_recorta_al_arquero_a_un_hexagono() {
        let entorno = entorno_con(MomentoDia::Dia, ClimaActual::Niebla);
        assert_eq!(
            entorno.calcular_rango_efectivo(2),
            1,
            "La niebla densa recorta el alcance efectivo del arquero a 1 igual que la noche"
        );
    }

    #[test]
    fn la_lluvia_no_reduce_el_alcance() {
        let entorno = entorno_con(MomentoDia::Dia, ClimaActual::Lluvia);
        assert_eq!(
            entorno.calcular_rango_efectivo(2),
            2,
            "La lluvia toca el daño (×0.80), no el alcance: separa los dos modificadores"
        );
    }

    #[test]
    fn cuerpo_a_cuerpo_mide_siempre_un_hexagono() {
        let de_dia = entorno_con(MomentoDia::Dia, ClimaActual::Despejado);
        assert_eq!(
            de_dia.calcular_rango_efectivo(1),
            1,
            "El cuerpo a cuerpo ya mide 1 de base"
        );
        let de_noche = entorno_con(MomentoDia::Noche, ClimaActual::Niebla);
        assert_eq!(
            de_noche.calcular_rango_efectivo(1),
            1,
            "La guarda `rango_base <= 1` lo devuelve intacto: no se recorta lo que ya es 1"
        );
    }

    // ---- Bloque 3 — Multiplicador de daño a distancia ---------------------------

    #[test]
    fn despejado_no_modifica_el_dano_a_distancia() {
        let entorno = entorno_con(MomentoDia::Dia, ClimaActual::Despejado);
        assert!(
            (entorno.multiplicador_dano_distancia() - 1.0).abs() < f32::EPSILON,
            "Despejado: el multiplicador es 1.0 (sin modificadores)"
        );
    }

    #[test]
    fn la_lluvia_resta_un_veinte_por_ciento_al_dano() {
        let entorno = entorno_con(MomentoDia::Dia, ClimaActual::Lluvia);
        assert!(
            (entorno.multiplicador_dano_distancia() - 0.80).abs() < 1e-6,
            "Lluvia: cuerdas mojadas y viento restan un 20 % al daño a distancia (GDD 06)"
        );
    }

    #[test]
    fn la_niebla_no_toca_el_dano_a_distancia() {
        let entorno = entorno_con(MomentoDia::Dia, ClimaActual::Niebla);
        assert!(
            (entorno.multiplicador_dano_distancia() - 1.0).abs() < f32::EPSILON,
            "La niebla solo afecta a la visibilidad (alcance), no al daño"
        );
    }

    // ---- Bloque 4 — Bono de defensa por terreno ---------------------------------

    #[test]
    fn los_bonos_de_terreno_siguen_la_tabla_del_gdd() {
        assert_eq!(
            obtener_bono_defensa_terreno(TipoTerreno::Llanura),
            0,
            "Llanura: sin cobertura, bono 0"
        );
        assert_eq!(
            obtener_bono_defensa_terreno(TipoTerreno::Bosque),
            5,
            "Bosque: +5 por cobertura arbórea (GDD 06)"
        );
        assert_eq!(
            obtener_bono_defensa_terreno(TipoTerreno::Montana),
            8,
            "Montaña: +8 por posición fortificada en roca (GDD 06)"
        );
        assert_eq!(
            obtener_bono_defensa_terreno(TipoTerreno::Agua),
            -3,
            "Agua: -3 por vulnerabilidad en vado expuesto (GDD 06)"
        );
    }

    #[test]
    fn la_casa_no_otorga_bono_plano_de_defensa() {
        // Ojo: `Casa = 0` NO es una cifra del GDD. El GDD solo da a la casa renta
        // (GDD 01); la idea «+20 % de defensa a la Infantería Ligera guarnecida en
        // casa» es un concepto futuro (GDD 12) y la auditoría del diseño original
        // (`informes/informe-auditoria-diseno-original.md`, arista B6) la marcó como
        // arista abandonada. Este test fotografía el estado actual del código.
        assert_eq!(
            obtener_bono_defensa_terreno(TipoTerreno::Casa),
            0,
            "La casa hoy no otorga bono plano de defensa"
        );
    }

    // ---- Bloque 5 — Sistema de ciclo día/noche (`actualizar_entorno_ronda`) -----

    #[test]
    fn sin_fin_de_ronda_el_entorno_no_avanza() {
        let mut app = app_entorno();
        app.update(); // Ningún `EventoFinRondaGlobal` en el correo
        let entorno = app.world().resource::<EntornoBatalla>();
        assert_eq!(
            entorno.ronda_actual, 1,
            "Sin eventos de fin de ronda global la ronda no avanza"
        );
        assert_eq!(
            entorno.momento,
            MomentoDia::Dia,
            "Y el momento del día tampoco cambia"
        );
    }

    #[test]
    fn un_fin_de_ronda_avanza_sin_alternar_momento() {
        let mut app = app_entorno();
        enviar_fin_de_ronda(&mut app, 1);
        app.update();
        let entorno = app.world().resource::<EntornoBatalla>();
        assert_eq!(
            entorno.ronda_actual, 2,
            "Un cierre de ronda global avanza la ronda en 1"
        );
        assert_eq!(
            entorno.momento,
            MomentoDia::Dia,
            "La ronda 2 no cae en el disparo de alternancia ((2-1) % 3 != 0)"
        );
    }

    #[test]
    fn la_noche_cae_en_la_ronda_4() {
        let mut app = app_entorno();
        enviar_fin_de_ronda(&mut app, 3);
        app.update();
        let entorno = app.world().resource::<EntornoBatalla>();
        assert_eq!(
            entorno.ronda_actual, 4,
            "Tres cierres de ronda llevan de la ronda 1 a la 4"
        );
        assert_eq!(
            entorno.momento,
            MomentoDia::Noche,
            "La noche cae en la ronda 4 (GDD 06)"
        );
        assert_eq!(
            entorno.clima,
            ClimaActual::Despejado,
            "El ciclo no toca el clima: ningún sistema activa aún Lluvia/Niebla (GDD 06)"
        );
    }

    #[test]
    fn el_alba_vuelve_en_la_ronda_7() {
        let mut app = app_entorno();
        enviar_fin_de_ronda(&mut app, 6);
        app.update();
        let entorno = app.world().resource::<EntornoBatalla>();
        assert_eq!(
            entorno.ronda_actual, 7,
            "Seis cierres de ronda llevan a la ronda 7"
        );
        assert_eq!(
            entorno.momento,
            MomentoDia::Dia,
            "El alba vuelve en la ronda 7 (GDD 06)"
        );
    }

    #[test]
    fn varios_fin_de_ronda_en_un_frame_avanzan_varias_rondas() {
        let mut app = app_entorno();
        app.world_mut().resource_mut::<EntornoBatalla>().ronda_actual = 3;
        enviar_fin_de_ronda(&mut app, 2); // Dos cierres en el mismo frame
        app.update();
        let entorno = app.world().resource::<EntornoBatalla>();
        assert_eq!(
            entorno.ronda_actual, 5,
            "El bucle `read()` aplica los dos eventos del frame"
        );
        assert_eq!(
            entorno.momento,
            MomentoDia::Noche,
            "El primer evento cruza el límite (ronda 4) y cae la noche; el segundo no la alterna de vuelta"
        );
    }

    #[test]
    fn el_cursor_del_reader_no_repite_el_avance() {
        let mut app = app_entorno();
        enviar_fin_de_ronda(&mut app, 1);
        app.update();
        app.update(); // Segundo frame sin eventos nuevos
        let entorno = app.world().resource::<EntornoBatalla>();
        assert_eq!(
            entorno.ronda_actual, 2,
            "El cursor del MessageReader avanza: el evento no se vuelve a consume en frames siguientes"
        );
    }
}
