# Batería de tests del sistema de combate (`combat_system.rs`)

> **Estado: ✅ implementada — 55 tests** en `combat_system::tests` (de 312 totales del crate). Cubren el paso [004](../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md): triángulo de rasgos, flanqueo colectivo, fórmula de daño, XP/last-hit y bajas; el paso [012](../Parte1-Esqueleto/012-sistema-contrataques.md): contraataques; el paso [014](../Parte1-Esqueleto/014-bono-terreno-ciclo-dia-noche-clima.md) §2: clima y terreno en combate (bloque 6); el paso [017](../gdd/04-progresion.md): subida de nivel con bonos y curación (bloque 7); el paso 018: desbloqueo de rasgos por hito de nivel (bloque 8); y el paso [025](../Parte2-motor-ia/025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md): los textos flotantes que emiten el combate y la subida (bloque 9). Los números canónicos viven en el [GDD 03 — Combate](../gdd/03-combate.md), el [GDD 06 — Entorno](../gdd/06-entorno.md) y el [GDD 04 — Progresión](../gdd/04-progresion.md); aquí se enlazan.
>
> **Regla 1:1**: cada test tiene su figura en la columna «Figura» (verificable con [`verificar-1a1.py`](verificar-1a1.py)). Tres figuras son explicativas del andamiaje y quedan exentas: [`combate-andamiaje.svg`](bateria-tests/combate-andamiaje.svg), [`combate-escenario-dorado.svg`](bateria-tests/combate-escenario-dorado.svg) y [`combate-suelo-y-cuesta.svg`](bateria-tests/combate-suelo-y-cuesta.svg).

Además del listado, esta página explica **cómo se monta un test de sistemas Bevy** en este proyecto: sin ventana, sin audio, con un mundo ECS aislado por test.

## Cómo ejecutarlos

```bash
# desde la raíz del repo
cargo test combat_system::tests              # toda la batería
cargo test combat_system::tests::nombre      # un test concreto
```

## El andamiaje: qué es y por qué existe

Un test de combate no prueba una función pura: prueba **sistemas ECS** que se comunican con mensajes dentro de un `World`. El andamiaje monta ese mundo sin arrancar el juego, y tiene cuatro piezas:

![Andamiaje del test de combate: la cadena real de sistemas con gatillo y espía](bateria-tests/combate-andamiaje.svg)

Reglas no negociables del andamiaje (las mismas que ya usan los tests de `game_systems.rs`):

| Pieza | Qué es | Por qué |
|---|---|---|
| `App::new() + MinimalPlugins` | App sin render, ventana ni audio | Regla del repo: **nunca `DefaultPlugins` en tests**. |
| `add_message::<...>()` | Registra `EventoAtaque`, `EventoUnidadEliminada` y `EventoTextoFlotante` (inserta su recurso `Messages<M>`) | Sin registro no hay canal: `World::write_message` devuelve `None` y loguea un error, y el `SystemParam` de `MessageReader`/`MessageWriter` falla la validación con «Message not initialized». |
| App **nueva por test** | Cada `#[test]` construye su propio `app_combate()` | Cero filtraciones de estado entre tests; los fallos son aislables. |
| `world_mut().spawn(bundle)` | Componentes de prueba directos | No hace falta `commands.spawn` + `flush`: el spawn directo ya está en el mundo al instante ([`world-mut.md`](../conceptos/ecs/world-mut.md)). |
| `app.update()` | Ejecuta el frame con los sistemas registrados | Cada `update()` es un frame lógico: los sistemas leen el mensaje, mutan el mundo y `ApplyDeferred` aplica los `despawn`. |

### 1 · La App con la cadena real de sistemas

```rust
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
            (gatillo_ataque, procesar_combate, gestionar_bajas, contador_muertes, contador_flotantes).chain(),
        );
    app
}
```

- `MinimalPlugins`: sin ventana ni audio (regla del repo: nunca `DefaultPlugins` en tests).
- `add_message` registra los tres mensajes; sin eso `MessageReader` panicaría.
- **`.chain()` es obligatorio**: `procesar_combate` emite `EventoUnidadEliminada` *durante* el mismo frame y `gestionar_bajas` debe consumirlo justo después. Sin orden explícito Bevy elegiría el orden libremente y el despawn dependería de la fortuna.
- Un App **nuevo por test**: cero filtraciones de estado entre tests.
- `init_resource::<TableroTactico>()` + `init_resource::<EntornoBatalla>()`: los dos recursos que `procesar_combate` lee desde el doc 014 §2. Arrancan en estado «inocuos» — tablero vacío (todo hex cae al fallback `Llanura`, bono 0) y Despejado (×1.0) — así que las cifras históricas de los bloques 2-5 no cambian; el bloque 6 los pisa a mano con `insertar_terreno`/`fijar_clima`.

### 2 · El gatillo: el mensaje nace como en el juego

En vez de inyectar el `EventoAtaque` directamente en el mundo desde el test, una orden de prueba queda en un recurso y un **sistema gatillo** la escribe como mensaje justo antes de `procesar_combate`:

```rust
#[derive(Resource)]
struct OrdenPrueba { atacante: Entity, defensor: Entity, veces: usize }

fn gatillo_ataque(mut commands: Commands, orden: Option<ResMut<OrdenPrueba>>, mut escritor: MessageWriter<EventoAtaque>) {
    if let Some(o) = orden {
        for _ in 0..o.veces {
            escritor.write(EventoAtaque { atacante: o.atacante, defensor: o.defensor });
        }
        commands.remove_resource::<OrdenPrueba>();
    }
}

fn atacar(app: &mut App, atacante: Entity, defensor: Entity) {
    app.insert_resource(OrdenPrueba { atacante, defensor, veces: 1 });
}
```

Por qué así: el test ejercita el **flujo real de un frame** (productor de mensajes → consumidor), no un atajo. En el juego el mensaje lo produce el ratón o la IA en el mismo frame; el gatillo reproduce ese papel. El campo `veces` permite probar ráfagas (varios ataques, un `update()`).

Se descartó la inyección directa con `app.world_mut().write_message(EventoAtaque { .. })` desde el propio test: funciona y es más corta, pero el mensaje nacería **fuera del frame y sin productor**. Hoy nadie en el juego escribe `EventoAtaque` (lo hará un sistema de entrada o la IA); el gatillo es lo más parecido a ese productor que podemos montar, y obliga a ejercitar un `MessageWriter` real.

### 3 · Los espías: muertes y textos flotantes

```rust
#[derive(Resource, Default)]
struct MuertesDetectadas { cantidad: u32 }

fn contador_muertes(mut contador: ResMut<MuertesDetectadas>, mut lector: MessageReader<EventoUnidadEliminada>) {
    contador.cantidad += lector.read().count() as u32;
}

#[derive(Resource, Default)]
struct FlotantesDetectadas { captados: Vec<(String, HexCoord, Color)> }

fn contador_flotantes(mut espia: ResMut<FlotantesDetectadas>, mut lector: MessageReader<EventoTextoFlotante>) {
    for evento in lector.read() {
        espia.captados.push((evento.mensaje.clone(), evento.coord, evento.color));
    }
}
```

Dos lectores que solo capturan. El de muertes permite afirmar «se emitió exactamente 1 mensaje de
muerte» **sin acoplarse** a `gestionar_bajas` (que también consume el mensaje). El de flotantes
(doc 025, plan 086) guarda mensaje, hex y color de cada `EventoTextoFlotante` —no solo la
cantidad— para que el bloque 9 pueda afirmar el contenido exacto del texto (`"-20"`,
`"-25 ¡FLANQUEO!"`, `"¡NIVEL 1!"`) y su color. `EventoTextoFlotante` no deriva `Clone`, así que
el espía guarda una tupla propia; `HexCoord` y `Color` sí derivan `PartialEq`.

### 4 · Helpers de escenario

`spawn_unidad(app, q, r, bando, rasgos, vida, defensa, dano, elevacion)` crea la unidad completa de los 6 componentes que exigen las dos queries de `procesar_combate`; `vida(app, e)` y `xp(app, e)` leen el estado tras el `update()`. La escena de flanqueo es una función compartida (`escena_flanqueo`) para que los 6 tests del bloque 2 solo varíen **el aliado**. El bloque 6 añade tres más: `insertar_terreno(app, q, r, terreno)` escribe la cobertura del defensor en `TableroTactico`, `fijar_clima(app, clima)` fija el clima de `EntornoBatalla` y `escena_duelo(app, rasgo, defensa)` monta el duelo básico (atacante con 25 de daño, defensor con 50 de vida, mismo rasgo en ambos lados → sin ventaja).

El **bloque 7** (subida de nivel) usa un andamiaje más simple: `app_nivel()` monta solo `MinimalPlugins` + `add_message::<EventoSubidaNivel>()` + `add_message::<EventoTextoFlotante>()` + la cadena `(procesar_subida_nivel, contador_subidas, contador_flotantes).chain()` — sin combate ni mensajes de ataque, porque la XP se fija a mano. `veterano_con_xp(app, q, r, vida, xp, nivel, es_heroe, rasgos)` spawnea la unidad con `spawn_unidad` e inserta encima la `EconomiaUnidad` (que el query de subida exige) y la `Experiencia` concreta; el `insert` marca el tick de cambio, así que el `Changed<Experiencia>` del sistema la ve en el siguiente `update()`. El espía `SubidasDetectadas` cuenta los eventos y guarda el último `nuevo_nivel`. El **bloque 8** reutiliza el mismo andamiaje: los hitos de rasgo (doc 018) se exercise subiendo nivel de verdad, con `rasgos` parametrizado en el helper y el lector `rasgos_de(app, e)` para asertar la lista final. El **bloque 9** reutiliza los dos andamiajes: los textos flotantes los emiten los propios sistemas de combate y subida, y el espía `FlotantesDetectadas` captura mensaje, hex y color para afirmar sobre el contenido (doc 025).

Ojo con los 6: `query_info` pide `(&PosicionHex, &PerfilCombate, &Elevacion)` y `query_estado` pide `(&mut Estadisticas, &mut Experiencia)`, ambas `With<Unidad>`. Si falta cualquiera, `get()` falla y el `let Ok(..) else continue` del sistema **descarta el ataque en silencio**: un componente olvidado se manifiesta como «no pasó nada», no como un panic.

![Escenario dorado del test de ventaja de rasgo: Infantería ataca a Distancia y resta 26 de 50](bateria-tests/combate-escenario-dorado.svg)

## Los 55 tests, por bloque

### Bloque 1 — Triángulo de rasgos (función pura, sin App)

`tiene_ventaja_rasgo` es lógica sin mundo: se prueba directamente, que es lo más rápido y barato.

| Test | Qué comprueba | Figura |
|---|---|---|
| `triangulo_cada_arista_da_ventaja` | Las 3 aristas del ciclo: Infantería>Distancia, Distancia>Caballería, Caballería>Infantería | [combate-triangulo-seis-pares.svg](bateria-tests/combate-triangulo-seis-pares.svg) |
| `triangulo_al_reves_no_da_ventaja` | Las 3 aristas invertidas no dan nada (la relación no es simétrica) | [combate-triangulo_al_reves_no_da_ventaja.svg](bateria-tests/combate-triangulo_al_reves_no_da_ventaja.svg) |
| `mismo_rasgo_enfrentados_no_da_ventaja` | Espejos (X⚔X): las 3 parejas iguales | [combate-mismo_rasgo_enfrentados_no_da_ventaja.svg](bateria-tests/combate-mismo_rasgo_enfrentados_no_da_ventaja.svg) |
| `hibrido_gana_por_cualquiera_de_sus_aristas` | Atacante híbrido gana si ALGÚN rasgo pega; y defensor híbrido no se protege si algún par del atacante cumple | [combate-hibridos-y-vacios.svg](bateria-tests/combate-hibridos-y-vacios.svg) |
| `sin_rasgos_no_hay_ventaja` | Listas vacías: `[]⚔[X]`, `[X]⚔[]`, `[]⚔[]` | [combate-sin_rasgos_no_hay_ventaja.svg](bateria-tests/combate-sin_rasgos_no_hay_ventaja.svg) |
| `la_arista_anticaballeria_contra_caballeria_da_ventaja` | La arista ampliada del GDD 03: AC>Cab verdadero, el inverso y el espejo falsos, híbrido con AC dentro verdadero | [combate-la_arista_anticaballeria_contra_caballeria_da_ventaja.svg](bateria-tests/combate-la_arista_anticaballeria_contra_caballeria_da_ventaja.svg) |

![Los 6 pares que recorre el match: 3 aristas ✓, 3 inversas ✗ (los espejos se prueban aparte)](bateria-tests/combate-triangulo-seis-pares.svg)

![Los Vec reales de los tests de híbridos y vacíos, con su true/false](bateria-tests/combate-hibridos-y-vacios.svg)

![El triángulo clásico más la arista Anticaballería→Caballería: pares probados y sentido de la arista](bateria-tests/combate-la_arista_anticaballeria_contra_caballeria_da_ventaja.svg)

### Bloque 2 — Flanqueo colectivo (indirecto vía `procesar_combate`)

`verificar_flanqueo_colectivo` es privado: se prueba a través del sistema, midiendo la defensa anulada. Escala común: atacante `[Distancia]` 25 de daño (sin ventaja) vs defensor `[Infantería]` con **def 5, 50 PV** — sin flanqueo vida 30 (25−5), con flanqueo vida 25 (25−0).

| Test | Escenario del aliado | Vida esperada | Figura |
|---|---|---|---|
| `atacante_solo_no_flanquea` | ningún aliado | 30 | [combate-atacante_solo_no_flanquea.svg](bateria-tests/combate-atacante_solo_no_flanquea.svg) |
| `aliado_adyacente_con_rasgo_distinto_anula_defensa` | vecino (−1,0) con `Cabelleria` | 25 ← defensa anulada | [combate-aliado_adyacente_con_rasgo_distinto_anula_defensa.svg](bateria-tests/combate-aliado_adyacente_con_rasgo_distinto_anula_defensa.svg) |
| `aliado_adyacente_mismo_rasgo_no_flanquea` | vecino con el MISMO rasgo que el atacante | 30 | [combate-aliado_adyacente_mismo_rasgo_no_flanquea.svg](bateria-tests/combate-aliado_adyacente_mismo_rasgo_no_flanquea.svg) |
| `aliado_a_distancia_2_no_flanquea` | aliado en (2,0), fuera del anillo de radio 1 | 30 | [combate-anillo-mundo.svg](bateria-tests/combate-anillo-mundo.svg) |
| `enemigo_adyacente_no_aporta_flanqueo` | vecino del bando del defensor | 30 | [combate-enemigo_adyacente_no_aporta_flanqueo.svg](bateria-tests/combate-enemigo_adyacente_no_aporta_flanqueo.svg) |
| `aliado_hibrido_aporta_el_rasgo_nuevo` | aliado `[Distancia, Cabelleria]`: basta el rasgo extra | 25 | [combate-aliado_hibrido_aporta_el_rasgo_nuevo.svg](bateria-tests/combate-aliado_hibrido_aporta_el_rasgo_nuevo.svg) |

![El tablero compartido de la escena y las 6 variantes de aliado con su veredicto de daño](bateria-tests/combate-anillo-mundo.svg)

### Bloque 3 — `procesar_combate` extremo a extremo

| Test | Qué comprueba | Números | Figura |
|---|---|---|---|
| `ventaja_de_rasgo_suma_25_por_ciento` | +25% del triángulo | round(25·1.25)=31; −5 → vida 24; XP +10; el defensor no gana XP | [combate-ventaja_de_rasgo_suma_25_por_ciento.svg](bateria-tests/combate-ventaja_de_rasgo_suma_25_por_ciento.svg) |
| `bono_de_altura_suma_15_por_ciento` | +15% Colina→Llanura | round(25·1.15)=29; −5 → vida 26 | [combate-cuatro-golpes.svg](bateria-tests/combate-cuatro-golpes.svg) |
| `atacar_hacia_arriba_no_da_bono` | la comparación es estricta (`>`, no `≥`) | 25−5 → vida 30 | [combate-atacar_hacia_arriba_no_da_bono.svg](bateria-tests/combate-atacar_hacia_arriba_no_da_bono.svg) |
| `bonos_apilados_multiplicador_140` | rasgo Y altura se suman (1.25+0.15) | round(25·1.40)=35; −5 → vida 20 | [combate-bonos_apilados_multiplicador_140.svg](bateria-tests/combate-bonos_apilados_multiplicador_140.svg) |
| `suelo_de_dano_minimo_uno` | `max(1,…)` con defensor tanque | max(1, 4−10)=1 → vida 49 (no se cura) | [combate-suelo_de_dano_minimo_uno.svg](bateria-tests/combate-suelo_de_dano_minimo_uno.svg) |
| `golpe_de_gracia_da_50_xp_y_emite_mensaje` | last-hit: +50 XP (no +10) **y** el espía cuenta 1 muerte | vida 20 − 26 ≤ 0 | [combate-muerte-xp-despawn.svg](bateria-tests/combate-muerte-xp-despawn.svg) |
| `atacante_ya_muerto_no_produce_nada` | guardas `let Ok(..) else continue`: atacante despawneado antes (contraataque, doc 012) → ataque descartado, 0 muertes | vida 50 intacta; espía = 0 | [combate-atacante_ya_muerto_no_produce_nada.svg](bateria-tests/combate-atacante_ya_muerto_no_produce_nada.svg) |
| `el_cursor_del_reader_no_repite_el_dano` | dos `update()`: el mensaje ya fue consumido por el cursor del `MessageReader` — un solo golpe | vida 24 tras ambos frames; XP +10 | [combate-guardas-y-cursor.svg](bateria-tests/combate-guardas-y-cursor.svg) |

![Cuatro golpes con bono y la cuenta que fija cada test: rasgo, altura, ×1.40 y defensa anulada](bateria-tests/combate-cuatro-golpes.svg)

![Los dos bordes: atacar cuesta arriba no suma, y el daño final nunca baja de 1](bateria-tests/combate-suelo-y-cuesta.svg)

![Atacante ausente descartado por la guarda, y dos frames con un solo golpe por el cursor del reader](bateria-tests/combate-guardas-y-cursor.svg)

### Bloque 4 — `gestionar_bajas`

| Test | Qué comprueba | Figura |
|---|---|---|
| `la_victima_desaparece_del_mundo_y_el_asesino_no` | el `despawn` llega en el mismo `update()` (vía `ApplyDeferred`): `get::<Estadisticas>(victima).is_none()` y el atacante sigue vivo | [combate-la_victima_desaparece_del_mundo_y_el_asesino_no.svg](bateria-tests/combate-la_victima_desaparece_del_mundo_y_el_asesino_no.svg) |

### Bloque 5 — Contraataque (doc 012)

El defensor que **sobrevive** a un golpe **cuerpo a cuerpo (distancia 1)** que **no era ya un contraataque** responde en el fotograma siguiente con su golpe a **×0.75** de potencia, **sin flanqueo** y **sin gastar PA** ([GDD 03 — Contraataque](../gdd/03-combate.md), [012](../Parte1-Esqueleto/012-sistema-contrataques.md), [guarda y contraataque](../conceptos/sistema_combate/guarda-y-contraataque.md)).

**El contrato de los dos fotogramas**: la respuesta se encola con `commands.queue` dentro del mismo frame (el sistema no puede leer y escribir el mismo mensaje a la vez — [leer y escribir el mismo mensaje](../conceptos/ecs/lector-y-escritor-del-mismo-mensaje.md)), así que `ApplyDeferred` la deposita en el recurso de mensajes en el update 1 pero el cursor de `procesar_combate` la lee en el **update 2**. Por eso cada test de este bloque afirma el estado **después de dos `update()`**: tras el primero el atacante aún no ha sido castigado; tras el segundo, la respuesta ya está resuelta.

Escala común (`escena_contraataque`): A en (1,0) `[Distancia]` 25 daño/def 5 y D en (0,0) `[Distancia]` 20 daño/def 5, ambos Llanura con 50 PV. Sin ventaja mutua (Distancia solo gana a Caballería): golpe 1 hace round(25)−5 = **20** (D queda en 30, sobrevive); contraataque round(20×0.75)−5 = **10** (A queda en 40).

| Test | Qué comprueba | Figura |
|---|---|---|
| `el_contraataque_llega_en_el_update_siguiente` | el timing de dos frames: tras u1 vida(D)=30 y A intacto; tras u2 la respuesta con ×0.75 exacto y XP del contraatacante | [combate-contraataque-llega-en-el-update-siguiente.svg](bateria-tests/combate-contraataque-llega-en-el-update-siguiente.svg) |
| `el_contraataque_no_encadena_un_segundo_golpe` | la bandera `es_contraataque` corta la cadena: con 4 updates no hay tercer golpe | [combate-contraataque-no-encadena-un-segundo-golpe.svg](bateria-tests/combate-contraataque-no-encadena-un-segundo-golpe.svg) |
| `a_distancia_2_no_hay_contraataque` | la inmunidad del arquero (GDD 03): fuera del anillo cuerpo a cuerpo no hay respuesta | [combate-a-distancia-2-no-hay-contraataque.svg](bateria-tests/combate-a-distancia-2-no-hay-contraataque.svg) |
| `el_defensor_muerto_no_contraata` | golpe letal a distancia 1: sin respuesta, last-hit +50 XP y 1 muerte contada | [combate-el-defensor-muerto-no-contraata.svg](bateria-tests/combate-el-defensor-muerto-no-contraata.svg) |
| `el_contraataque_no_flanquea` | el aliado de D toca a A pero la defensa de A NO se anula: daño 5 (sería 15 con flanqueo) | [combate-el-contraataque-no-flanquea.svg](bateria-tests/combate-el-contraataque-no-flanquea.svg) |
| `el_contraataque_se_descarta_si_su_atacante_muere` | baja ajena entre frames: D muere tras encolar y su evento encolado se descarta por la guarda `let Ok(..) else continue` | [combate-el-contraataque-se-descarta-si-su-atacante-muere.svg](bateria-tests/combate-el-contraataque-se-descarta-si-su-atacante-muere.svg) |
| `el_contraataque_hereda_la_ventaja_de_rasgos` | el triángulo se aplica a la respuesta: round(20×1.25×0.75)−5 = 14 | [combate-el-contraataque-hereda-la-ventaja-de-rasgos.svg](bateria-tests/combate-el-contraataque-hereda-la-ventaja-de-rasgos.svg) |

### Bloque 6 — Entorno en combate (doc 014 §2)

El clima y el terreno entran en `procesar_combate` por dos recursos: `EntornoBatalla` (la lluvia ×0.80 solo muerde a los atacantes con rasgo `[Distancia]`) y `TableroTactico` (bono de cobertura del defensor: Bosque +5, Montana +8, Agua −3; una casilla fuera del tablero cae al fallback `Llanura` con bono 0 — eso ya lo fijan los tests con tablero vacío). Escala común (`escena_duelo`): atacante con 25 de daño en (1,0), defensor con 50 de vida en (0,0), mismo rasgo en ambos lados (sin ventaja) y elevación Llanura; base con Despejado y tablero vacío: daño = 25 − defensa.

| Test | Qué comprueba | Números | Figura |
|---|---|---|---|
| `la_lluvia_resta_el_veinte_por_ciento_al_arco` | atacante `[Distancia]` + `Lluvia`: el −20 % del GDD 06 entra en combate | round(25×0.80)−0 = 20 → vida 30 | [combate-la_lluvia_resta_el_veinte_por_ciento_al_arco.svg](bateria-tests/combate-la_lluvia_resta_el_veinte_por_ciento_al_arco.svg) |
| `la_lluvia_no_toca_el_dano_cuerpo_a_cuerpo` | la rama climática exige `[Distancia]`: el melee pega entero | 25×1.00−0 = 25 → vida 25 | [combate-la_lluvia_no_toca_el_dano_cuerpo_a_cuerpo.svg](bateria-tests/combate-la_lluvia_no_toca_el_dano_cuerpo_a_cuerpo.svg) |
| `niebla_y_noche_no_tocan_el_dano_en_combate` | la niebla solo recorta alcance (bloque 2 del entorno) y la noche no entra en la fórmula | 25×1.00−0 = 25 → vida 25 | [combate-niebla_y_noche_no_tocan_el_dano_en_combate.svg](bateria-tests/combate-niebla_y_noche_no_tocan_el_dano_en_combate.svg) |
| `el_bosque_del_defensor_suma_cinco_a_su_defensa` | la cobertura arborea entra en `defensa_efectiva` | 25−(5+5) = 15 → vida 35 | [combate-el_bosque_del_defensor_suma_cinco_a_su_defensa.svg](bateria-tests/combate-el_bosque_del_defensor_suma_cinco_a_su_defensa.svg) |
| `la_montana_del_defensor_suma_ocho_a_su_defensa` | la roca fortificada: el bono mayor del GDD 06 | 25−(5+8) = 12 → vida 38 | [combate-la_montana_del_defensor_suma_ocho_a_su_defensa.svg](bateria-tests/combate-la_montana_del_defensor_suma_ocho_a_su_defensa.svg) |
| `el_agua_resta_tres_a_la_defensa_del_defensor` | el vado expuesto penaliza al defensor | 25−(5−3) = 23 → vida 27 | [combate-el_agua_resta_tres_a_la_defensa_del_defensor.svg](bateria-tests/combate-el_agua_resta_tres_a_la_defensa_del_defensor.svg) |
| `la_defensa_no_baja_de_cero_con_agua` | el `.max(0)` evita defensa negativa: el agua no cura | (2−3).max(0) = 0 → 25 daño → vida 25 | [combate-la_defensa_no_baja_de_cero_con_agua.svg](bateria-tests/combate-la_defensa_no_baja_de_cero_con_agua.svg) |
| `el_flanqueo_anula_la_cobertura_del_bosque` | el ataque combinado anula armadura **y** terreno (GDD 03/06) | 25−0 = 25 → vida 25 (sin flanqueo serían 35) | [combate-el_flanqueo_anula_la_cobertura_del_bosque.svg](bateria-tests/combate-el_flanqueo_anula_la_cobertura_del_bosque.svg) |

### Bloque 7 — Subida de nivel (`procesar_subida_nivel`, doc 017 / GDD 04)

La XP llega de `procesar_combate` (+10 por impacto, +50 por last-hit); cuando supera el umbral `100 × (nivel + 1)` el sistema la convierte en **bonos permanentes** (vida/daño/defensa: héroes `(15, 4, 2)`, regulares `(10, 3, 1)`), cura «adrenalina» (`+bono_vida + 10`, con tope en la vida máxima) y emite un `EventoSubidaNivel` **por nivel** — el bucle `while` permite subir varios niveles de un golpe. El andamiaje de este bloque es más simple que el de combate: `app_nivel()` no registra ataques ni muertes, solo el mensaje de subida, el sistema y su espía `SubidasDetectadas` (cuenta mensajes y guarda el último `nuevo_nivel`); la XP se fija a mano con `veterano_con_xp(app, q, r, vida, xp, nivel, es_heroe, rasgos)`, que además inserta la `EconomiaUnidad` que el query exige (el `insert` marca el tick de cambio, así que el `Changed<Experiencia>` la ve en el siguiente `update()`). Desde el plan 068 el bucle llama también a `evaluar_desbloqueo_rasgos` en cada nivel subido: los hitos de rasgo se prueban en el [bloque 8](#bloque-8--desbloqueo-de-rasgos-evaluar_desbloqueo_rasgos-doc-018--gdd-04).

| Test | Qué comprueba | Números | Figura |
|---|---|---|---|
| `el_umbral_de_xp_suba_cien_por_nivel` | el método puro `xp_para_siguiente_nivel` (sin App) | nivel 0/1/2/3 → 100/200/300/400 | [combate-el_umbral_de_xp_suba_cien_por_nivel.svg](bateria-tests/combate-el_umbral_de_xp_suba_cien_por_nivel.svg) |
| `un_regular_subde_nivel_con_sus_bonus` | la rama regular: bonos, curación con tope y un evento | xp 100 → nivel 1, xp 0; vida 20/50 → 40/60; dano 23, defensa 6 | [combate-un_regular_subde_nivel_con_sus_bonus.svg](bateria-tests/combate-un_regular_subde_nivel_con_sus_bonus.svg) |
| `un_heroe_subde_nivel_con_bonus_mayores` | la rama héroe: bonos `(15, 4, 2)` | vida 20/50 → 45/65; dano 24, defensa 7 | [combate-un_heroe_subde_nivel_con_bonus_mayores.svg](bateria-tests/combate-un_heroe_subde_nivel_con_bonus_mayores.svg) |
| `trescientos_xp_suben_dos_niveles_de_un_golpe` | el bucle `while` multi-nivel: dos curaciones, dos eventos y el hito 2 de paso | xp 300 → nivel 2, xp 0; vida 20 → 60/70; dano 26, defensa 7; rasgos [IL, Anticaballeria]; espía = 2 | [combate-trescientos_xp_suben_dos_niveles_de_un_golpe.svg](bateria-tests/combate-trescientos_xp_suben_dos_niveles_de_un_golpe.svg) |
| `la_adrenalina_no_supera_la_vida_maxima` | el tope de la curación: a PV llenos no se cura de más | 50/50 → 60/60 (no 70) | [combate-la_adrenalina_no_supera_la_vida_maxima.svg](bateria-tests/combate-la_adrenalina_no_supera_la_vida_maxima.svg) |
| `sin_cambio_o_sin_unidad_no_hay_subida` | las dos puertas del query: `Changed<Experiencia>` y `With<Unidad>` | sin cambio: espía 0 en dos updates; re-insert xp 120 → nivel 1, xp 20; entidad sin `Unidad` intacta | [combate-sin_cambio_o_sin_unidad_no_hay_subida.svg](bateria-tests/combate-sin_cambio_o_sin_unidad_no_hay_subida.svg) |

![Umbral 100 × (nivel + 1) y la XP acumulada que fija cada tramo](bateria-tests/combate-el_umbral_de_xp_suba_cien_por_nivel.svg)

![El bucle while de los 300 XP: dos vueltas, dos curaciones y dos eventos](bateria-tests/combate-trescientos_xp_suben_dos_niveles_de_un_golpe.svg)

![El contraataque encola en el update 1 y el cursor lo lee en el update 2: ×0.75 exacto y XP del contraatacante](bateria-tests/combate-contraataque-llega-en-el-update-siguiente.svg)

![triangulo_al_reves_no_da_ventaja](bateria-tests/combate-triangulo_al_reves_no_da_ventaja.svg)

*`triangulo_al_reves_no_da_ventaja`: Las 3 aristas invertidas no dan nada (la relación no es simétrica).*

![mismo_rasgo_enfrentados_no_da_ventaja](bateria-tests/combate-mismo_rasgo_enfrentados_no_da_ventaja.svg)

*`mismo_rasgo_enfrentados_no_da_ventaja`: Espejos (X⚔X): las 3 parejas iguales.*

![sin_rasgos_no_hay_ventaja](bateria-tests/combate-sin_rasgos_no_hay_ventaja.svg)

*`sin_rasgos_no_hay_ventaja`: Listas vacías: `[]⚔[X]`, `[X]⚔[]`, `[]⚔[]`.*

![atacante_solo_no_flanquea](bateria-tests/combate-atacante_solo_no_flanquea.svg)

*`atacante_solo_no_flanquea`: ningún aliado.*

![aliado_adyacente_con_rasgo_distinto_anula_defensa](bateria-tests/combate-aliado_adyacente_con_rasgo_distinto_anula_defensa.svg)

*`aliado_adyacente_con_rasgo_distinto_anula_defensa`: vecino (−1,0) con `Cabelleria`.*

![aliado_adyacente_mismo_rasgo_no_flanquea](bateria-tests/combate-aliado_adyacente_mismo_rasgo_no_flanquea.svg)

*`aliado_adyacente_mismo_rasgo_no_flanquea`: vecino con el MISMO rasgo que el atacante.*

![enemigo_adyacente_no_aporta_flanqueo](bateria-tests/combate-enemigo_adyacente_no_aporta_flanqueo.svg)

*`enemigo_adyacente_no_aporta_flanqueo`: vecino del bando del defensor.*

![aliado_hibrido_aporta_el_rasgo_nuevo](bateria-tests/combate-aliado_hibrido_aporta_el_rasgo_nuevo.svg)

*`aliado_hibrido_aporta_el_rasgo_nuevo`: aliado `[Distancia, Cabelleria]`: basta el rasgo extra.*

![ventaja_de_rasgo_suma_25_por_ciento](bateria-tests/combate-ventaja_de_rasgo_suma_25_por_ciento.svg)

*`ventaja_de_rasgo_suma_25_por_ciento`: +25% del triángulo.*

![atacar_hacia_arriba_no_da_bono](bateria-tests/combate-atacar_hacia_arriba_no_da_bono.svg)

*`atacar_hacia_arriba_no_da_bono`: la comparación es estricta (`>`, no `≥`).*

![bonos_apilados_multiplicador_140](bateria-tests/combate-bonos_apilados_multiplicador_140.svg)

*`bonos_apilados_multiplicador_140`: rasgo Y altura se suman (1.25+0.15).*

![suelo_de_dano_minimo_uno](bateria-tests/combate-suelo_de_dano_minimo_uno.svg)

*`suelo_de_dano_minimo_uno`: `max(1,…)` con defensor tanque.*

![atacante_ya_muerto_no_produce_nada](bateria-tests/combate-atacante_ya_muerto_no_produce_nada.svg)

*`atacante_ya_muerto_no_produce_nada`: guardas `let Ok(..) else continue`: atacante despawneado antes (contraataque, doc 012) → ataque descartado, 0 muertes.*

![la_victima_desaparece_del_mundo_y_el_asesino_no](bateria-tests/combate-la_victima_desaparece_del_mundo_y_el_asesino_no.svg)

*`la_victima_desaparece_del_mundo_y_el_asesino_no`: el `despawn` llega en el mismo `update()` (vía `ApplyDeferred`): `get::<Estadisticas>(victima).is_none()` y el atacante sigue vivo.*

![el_contraataque_no_encadena_un_segundo_golpe](bateria-tests/combate-contraataque-no-encadena-un-segundo-golpe.svg)

*`el_contraataque_no_encadena_un_segundo_golpe`: la bandera `es_contraataque` corta la cadena tras la respuesta.*

![a_distancia_2_no_hay_contraataque](bateria-tests/combate-a-distancia-2-no-hay-contraataque.svg)

*`a_distancia_2_no_hay_contraataque`: la inmunidad del arquero (GDD 03): fuera del anillo, sin respuesta.*

![el_defensor_muerto_no_contraata](bateria-tests/combate-el-defensor-muerto-no-contraata.svg)

*`el_defensor_muerto_no_contraata`: golpe letal a distancia 1: no hay respuesta porque no hay defensor.*

![el_contraataque_no_flanquea](bateria-tests/combate-el-contraataque-no-flanquea.svg)

*`el_contraataque_no_flanquea`: el aliado de D toca a A, pero la defensa de A sobrevive (daño 5, no 15).*

![el_contraataque_se_descarta_si_su_atacante_muere](bateria-tests/combate-el-contraataque-se-descarta-si-su-atacante-muere.svg)

*`el_contraataque_se_descarta_si_su_atacante_muere`: D muere entre frames y su evento encolado se descarta.*

![el_contraataque_hereda_la_ventaja_de_rasgos](bateria-tests/combate-el-contraataque-hereda-la-ventaja-de-rasgos.svg)

*`el_contraataque_hereda_la_ventaja_de_rasgos`: Infantería > Distancia se apila con ×0.75: round(20×1.25×0.75)−5 = 14.*

### Bloque 8 — Desbloqueo de rasgos (`evaluar_desbloqueo_rasgos`, doc 018 / GDD 04)

Cada vuelta del bucle de subida llama a `evaluar_desbloqueo_rasgos` con el nivel recién alcanzado:
el **hito 2** da a todas las tropas su segunda especialización según el rasgo de origen
(`InfanteriaLigera → Anticaballeria`, `Distancia → Cabelleria`, `Cabelleria → InfanteriaLigera`,
rama `None` si ninguno casa) y el **hito 4** solo a los héroes el rasgo maestro `Cabelleria`.
Ambos hitos llevan guarda `contains` antes del `push` («sin duplicados», GDD 04). Todo se exercise
vía el sistema, con el andamiaje del bloque 7 y el helper parametrizado por `rasgos`.

| Test | Qué comprueba | Números | Figura |
|---|---|---|---|
| `al_nivel_dos_la_infanteria_aprende_anticaballeria` | el hito 2 para el rasgo de origen Infantería Ligera | xp 300/nivel 0 → nivel 2; rasgos [IL, Anticaballeria] | [combate-al_nivel_dos_la_infanteria_aprende_anticaballeria.svg](bateria-tests/combate-al_nivel_dos_la_infanteria_aprende_anticaballeria.svg) |
| `al_nivel_dos_la_distancia_aprende_caballeria` | el hito 2 para Distancia (jinete arquero) | rasgos [Distancia, Cabelleria] | [combate-al_nivel_dos_la_distancia_aprende_caballeria.svg](bateria-tests/combate-al_nivel_dos_la_distancia_aprende_caballeria.svg) |
| `al_nivel_dos_la_caballeria_aprende_infanteria` | el hito 2 para Caballería (combate cerrado) | rasgos [Cabelleria, InfanteriaLigera] | [combate-al_nivel_dos_la_caballeria_aprende_infanteria.svg](bateria-tests/combate-al_nivel_dos_la_caballeria_aprende_infanteria.svg) |
| `sin_rasgo_reconocido_el_nivel_dos_no_aprende_nada` | la rama `None`: sin rasgo de origen no hay push | [] y [Anticaballeria] intactos al nivel 2 | [combate-sin_rasgo_reconocido_el_nivel_dos_no_aprende_nada.svg](bateria-tests/combate-sin_rasgo_reconocido_el_nivel_dos_no_aprende_nada.svg) |
| `el_nivel_dos_no_duplica_rasgos_ya_aprendidos` | la guarda `contains` contra duplicados | [Distancia, Cabelleria] sin cambios al nivel 2 | [combate-el_nivel_dos_no_duplica_rasgos_ya_aprendidos.svg](bateria-tests/combate-el_nivel_dos_no_duplica_rasgos_ya_aprendidos.svg) |
| `al_nivel_cuatro_solo_el_heroe_gana_el_rasgo_maestro` | la puerta `es_heroe` del hito 4 | héroe [IL, Cabelleria]; regular [IL] | [combate-al_nivel_cuatro_solo_el_heroe_gana_el_rasgo_maestro.svg](bateria-tests/combate-al_nivel_cuatro_solo_el_heroe_gana_el_rasgo_maestro.svg) |
| `el_salto_multi_nivel_pasa_los_hitos_una_sola_vez` | el bucle `while` pasa cada hito una sola vez | héroe [Distancia] xp 1000 → nivel 4, rasgos [Distancia, Cabelleria], espía 4 | [combate-el_salto_multi_nivel_pasa_los_hitos_una_sola_vez.svg](bateria-tests/combate-el_salto_multi_nivel_pasa_los_hitos_una_sola_vez.svg) |

![El hito 2 para Infantería Ligera: las vueltas del bucle y la lista final de rasgos](bateria-tests/combate-al_nivel_dos_la_infanteria_aprende_anticaballeria.svg)

![El salto 0→4 de un golpe: el hito 2 suma Cabelleria y el maestro 4 no duplica](bateria-tests/combate-el_salto_multi_nivel_pasa_los_hitos_una_sola_vez.svg)

### Bloque 9 — Textos flotantes emitidos (doc 025 / GDD 03)

El doc 025 desacopló el aviso visual del combate: nadie dibuja nada aquí, `procesar_combate` y
`procesar_subida_nivel` solo **escriben** `EventoTextoFlotante` (mensaje, hex, color) y la
consumidora vive en [`vfx_system`](bateria-tests-vfx-system.md). Este bloque pincha el lado
**emisor** con el espía `FlotantesDetectadas`: los cuatro tests de combate usan `app_combate()`
(daño, flanqueo, letal y ataque descartado) y los dos de subida usan `app_nivel()`. Los números
salen de las escalas ya fijadas: duelo sin ventaja 25−5 = 20, flanqueo 25−0 = 25, last-hit con
ventaja round(25×1.25)−5 = 26; la subida, «¡NIVEL n!» dorado por cada vuelta del bucle `while`.

| Test | Qué comprueba | Números | Figura |
|---|---|---|---|
| `el_golpe_emite_un_texto_rojo_con_el_dano` | el golpe emite su texto con el daño exacto | 1 evento: «-20» en (0,0) (casilla del defensor), rojo `srgb(1.0, 0.25, 0.25)` | [combate-el_golpe_emite_un_texto_rojo_con_el_dano.svg](bateria-tests/combate-el_golpe_emite_un_texto_rojo_con_el_dano.svg) |
| `el_flanqueo_marca_su_texto_con_flanqueo` | la marca de flanqueo viaja con el mensaje | «-25 ¡FLANQUEO!» en (0,0), rojo | [combate-el_flanqueo_marca_su_texto_con_flanqueo.svg](bateria-tests/combate-el_flanqueo_marca_su_texto_con_flanqueo.svg) |
| `el_golpe_letal_tambien_emite_su_texto` | el emisor corre **antes** del daño y del despawn: el texto sale aunque la víctima muera | «-26» en (0,0) + espía de muertes = 1 | [combate-el_golpe_letal_tambien_emite_su_texto.svg](bateria-tests/combate-el_golpe_letal_tambien_emite_su_texto.svg) |
| `el_ataque_descartado_no_emite_texto` | la guarda `let Ok(..) else continue` corta **antes** del emisor | atacante ya muerto → 0 eventos, vida 50 intacta | [combate-el_ataque_descartado_no_emite_texto.svg](bateria-tests/combate-el_ataque_descartado_no_emite_texto.svg) |
| `la_subida_emite_un_texto_dorado_con_el_nivel` | el nivel subido emite su cartel dorado sobre su casilla | xp 100 → «¡NIVEL 1!» en (0,0), dorado `srgb(1.0, 0.85, 0.15)` | [combate-la_subida_emite_un_texto_dorado_con_el_nivel.svg](bateria-tests/combate-la_subida_emite_un_texto_dorado_con_el_nivel.svg) |
| `el_salto_multi_nivel_emite_un_texto_por_nivel` | el bucle `while` escribe un texto por nivel | xp 300 → «¡NIVEL 1!» y «¡NIVEL 2!», ambos dorados en (0,0) | [combate-el_salto_multi_nivel_emite_un_texto_por_nivel.svg](bateria-tests/combate-el_salto_multi_nivel_emite_un_texto_por_nivel.svg) |

![El «-20» rojo nace sobre la casilla del defensor con el daño exacto](bateria-tests/combate-el_golpe_emite_un_texto_rojo_con_el_dano.svg)

![El bucle de los 300 XP emite un cartel dorado por cada nivel subido](bateria-tests/combate-el_salto_multi_nivel_emite_un_texto_por_nivel.svg)

## La muerte: dos sistemas, un frame (el caso delicado)

Probar una muerte exige **dos sistemas en orden**: `procesar_combate` emite `EventoUnidadEliminada` durante su ejecución y `gestionar_bajas` lo consume para despawnear. Si corren en orden inverso dentro del mismo `Update`, el mensaje no se consume hasta el frame siguiente y la aserción de muerte falla sin que haya ningún bug. Por eso `app_combate()` usa `.chain()` con el orden explícito `gatillo → procesar → bajas → espía`; la alternativa habría sido llamar a `app.update()` dos veces, que oculta el problema en vez de fijar el contrato.

La aserción se apoya en que el `despawn` de `Commands` se aplica en `ApplyDeferred`, ya dentro del mismo `update()`:

```rust
atacar(&mut app, atk, def);   // def tenía 20 PV y recibe 26
app.update();
// El despawn se aplica en ApplyDeferred, dentro del mismo update().
assert!(app.world().get::<Estadisticas>(def).is_none());  // la víctima ya no existe
assert!(app.world().get::<Estadisticas>(atk).is_some());  // y el asesino sí
```

![La vida de un mensaje de muerte a lo largo de un app.update(): resolución, mensaje, bajas y espía](bateria-tests/combate-muerte-xp-despawn.svg)

## Decisiones de andamiaje

- **Función pura primero**: el triángulo (bloque 1) no necesita App ni entidades — 6 tests a coste casi nulo que pinzan la lógica antes de tocar el mundo.
- **Privados se prueban de rebote**: `verificar_flanqueo_colectivo` no se expone; se verifica por su efecto observable (la defensa anulada) a través del sistema público.
- **Escala de números redondos en bloque 2/3** (50 PV, def 5, daño 25): todas las aserciones salen por uno y son legibles; los multiplicadores del GDD se ven sin ruido.
- **El espía separa responsabilidades**: «se emitió el mensaje» y «la víctima fue despawneada» se afirman por separado; un bug en `gestionar_bajas` no enmascara un bug en `procesar_combate`.
- **El cursor del reader es un contrato probado** (`el_cursor_del_reader_no_repite_el_dano`): garantiza que nadie reconsumirá mensajes viejos si se añade otro `update()` en el frame real.
- **Sin `TableroTactico` en los tests de combate**: la fórmula del paso 004 aún no consulta terreno (eso llega en 014). El flanqueo se apoya solo en `PosicionHex`, y los 6 vecinos salen de `obtener_todos_los_vecinos()` (ver [batería de `hex_grid`](bateria-tests-hex-grid.md), bloque 3).
- **Aserciones por estado, no por logs**: aunque los sistemas trazan con `tracing::trace!`/`info!`, los tests comprueban `vida_actual`, `xp_actual` e `is_none()`. Los logs se reservan para los ejemplos prácticos de los pasos.
- **Un solo `update()` por defecto**: los tests de bloque 3 y 4 usan un fotograma; el bloque 5 (contraataque) usa dos a propósito — su contrato *es* el retardo de un frame vía `commands.queue` — y `el_cursor_del_reader_no_repite_el_dano` usa dos para probar el cursor.
- **Nombres de rasgos**: el código deletrea el rasgo **`Cabelleria`** mientras el [GDD 03](../gdd/03-combate.md) usa `Caballeria` (arista `Anticaballeria` aún sin codificar, ver la nota de inconsistencia allí misma). Los tests copian el nombre del código: al unificar, solo cambia el identificador, no la lógica.

## Qué NO cubre todavía

- El despawn de la víctima **no** limpia la `ColaIniciativa`: eso es del doc 011 y su test pertenecerá a la batería de `game_systems`.
- Reparto de XP por contribución: el GDD fija last-hit +50 / impacto +10 y el andamiaje lo prueba tal cual, sin reparto entre los que participaron.
- **`EventoSubidaNivel` sin lector**: el bloque 7 verifica la emisión (espía) y el bloque 9 que el
  cartel dorado de subida viaja por `EventoTextoFlotante` — pero el evento `EventoSubidaNivel` en
  sí no lo consume nadie en el juego (deuda 15 del mapa de arquitectura): o lo lee una UI futura o
  se retira.
- Apuntados en la revisión del plan 034 (2026-12-06), sin test todavía:
  - la rama «**defensor** ya despawneado» de `procesar_combate` (`query_info.get(defensor)` falla → `continue`): hoy solo se testea la del atacante (`atacante_ya_muerto_no_produce_nada`);
  - la **deduplicación `HashSet`** de rasgos cuando hay varios aliados adyacentes con el mismo rasgo (el comentario del código lo afirma, nadie lo verifica — el resultado observable es el mismo, por eso es de baja prioridad);
  - `OrdenPrueba.veces` siempre vale 1 porque `atacar()` lo fija: la facultad de emitir el **mismo ataque varias veces en un frame** no se ejercita (podría usarse para fijar la acumulación de daño en un fotograma).

## Relación con el resto del proyecto

- Fórmula, triángulo, flanqueo y XP: [GDD 03 — Combate](../gdd/03-combate.md); niveles: [GDD 04](../gdd/04-progresion.md).
- Geometría del anillo de vecinos que usa el flanqueo: [batería de `hex_grid`](bateria-tests-hex-grid.md) (bloque 3) y [conceptos/hex_grid](../conceptos/hex_grid/readme.md).
- Pasos implementados: [004 — Sistema de combate y eventos](../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md), [012 — Sistema de contraataques](../Parte1-Esqueleto/012-sistema-contrataques.md) (bloque 5) y [014 — Bonos de terreno, ciclo día/noche y clima](../Parte1-Esqueleto/014-bono-terreno-ciclo-dia-noche-clima.md) §2 (bloque 6).
- El estado ambiental que combate lee nace en la [batería de `environment_system`](bateria-tests-environment-system.md) (×0.80 y la tabla de terrenos) y se fija en el [GDD 06 — Entorno](../gdd/06-entorno.md).
- Los `EventoTextoFlotante` que emite el bloque 9 los consume `vfx_system`: su lado receptor (spawn del `Text2d`, animación y fundido) está en la [batería de `vfx_system`](bateria-tests-vfx-system.md); juntas cierran el enlace emisor→consumidor del doc 025.
