# Batería de tests del sistema de combate (`combat_system.rs`)

> **Estado: ✅ implementada — 20 tests** en `combat_system::tests` (de 85 totales del crate). Cubren el paso [004](../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md): triángulo de rasgos, flanqueo colectivo, fórmula de daño, XP/last-hit y bajas. Los números canónicos viven en el [GDD 03 — Combate](../gdd/03-combate.md); aquí se enlazan.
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
| `add_message::<...>()` | Registra `EventoAtaque` y `EventoUnidadEliminada` (inserta su recurso `Messages<M>`) | Sin registro no hay canal: `World::write_message` devuelve `None` y loguea un error, y el `SystemParam` de `MessageReader`/`MessageWriter` falla la validación con «Message not initialized». |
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
        .init_resource::<MuertesDetectadas>()
        .add_systems(Update, (gatillo_ataque, procesar_combate, gestionar_bajas, contador_muertes).chain());
    app
}
```

- `MinimalPlugins`: sin ventana ni audio (regla del repo: nunca `DefaultPlugins` en tests).
- `add_message` registra los dos mensajes; sin eso `MessageReader` panicaría.
- **`.chain()` es obligatorio**: `procesar_combate` emite `EventoUnidadEliminada` *durante* el mismo frame y `gestionar_bajas` debe consumirlo justo después. Sin orden explícito Bevy elegiría el orden libremente y el despawn dependería de la fortuna.
- Un App **nuevo por test**: cero filtraciones de estado entre tests.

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

### 3 · El espía de muertes

```rust
#[derive(Resource, Default)]
struct MuertesDetectadas { cantidad: u32 }

fn contador_muertes(mut contador: ResMut<MuertesDetectadas>, mut lector: MessageReader<EventoUnidadEliminada>) {
    contador.cantidad += lector.read().count() as u32;
}
```

Un segundo lector de `EventoUnidadEliminada` que solo cuenta. Así los tests pueden afirmar «se emitió exactamente 1 mensaje de muerte» **sin acoplarse** a `gestionar_bajas` (que también consume el mensaje).

### 4 · Helpers de escenario

`spawn_unidad(app, q, r, bando, rasgos, vida, defensa, dano, elevacion)` crea la unidad completa de los 6 componentes que exigen las dos queries de `procesar_combate`; `vida(app, e)` y `xp(app, e)` leen el estado tras el `update()`. La escena de flanqueo es una función compartida (`escena_flanqueo`) para que los 6 tests del bloque 2 solo varíen **el aliado**.

Ojo con los 6: `query_info` pide `(&PosicionHex, &PerfilCombate, &Elevacion)` y `query_estado` pide `(&mut Estadisticas, &mut Experiencia)`, ambas `With<Unidad>`. Si falta cualquiera, `get()` falla y el `let Ok(..) else continue` del sistema **descarta el ataque en silencio**: un componente olvidado se manifiesta como «no pasó nada», no como un panic.

![Escenario dorado del test de ventaja de rasgo: Infantería ataca a Distancia y resta 26 de 50](bateria-tests/combate-escenario-dorado.svg)

## Los 20 tests, por bloque

### Bloque 1 — Triángulo de rasgos (función pura, sin App)

`tiene_ventaja_rasgo` es lógica sin mundo: se prueba directamente, que es lo más rápido y barato.

| Test | Qué comprueba | Figura |
|---|---|---|
| `triangulo_cada_arista_da_ventaja` | Las 3 aristas del ciclo: Infantería>Distancia, Distancia>Caballería, Caballería>Infantería | [combate-triangulo-seis-pares.svg](bateria-tests/combate-triangulo-seis-pares.svg) |
| `triangulo_al_reves_no_da_ventaja` | Las 3 aristas invertidas no dan nada (la relación no es simétrica) | [combate-triangulo_al_reves_no_da_ventaja.svg](bateria-tests/combate-triangulo_al_reves_no_da_ventaja.svg) |
| `mismo_rasgo_enfrentados_no_da_ventaja` | Espejos (X⚔X): las 3 parejas iguales | [combate-mismo_rasgo_enfrentados_no_da_ventaja.svg](bateria-tests/combate-mismo_rasgo_enfrentados_no_da_ventaja.svg) |
| `hibrido_gana_por_cualquiera_de_sus_aristas` | Atacante híbrido gana si ALGÚN rasgo pega; y defensor híbrido no se protege si algún par del atacante cumple | [combate-hibridos-y-vacios.svg](bateria-tests/combate-hibridos-y-vacios.svg) |
| `sin_rasgos_no_hay_ventaja` | Listas vacías: `[]⚔[X]`, `[X]⚔[]`, `[]⚔[]` | [combate-sin_rasgos_no_hay_ventaja.svg](bateria-tests/combate-sin_rasgos_no_hay_ventaja.svg) |

![Los 6 pares que recorre el match: 3 aristas ✓, 3 inversas ✗ (los espejos se prueban aparte)](bateria-tests/combate-triangulo-seis-pares.svg)

![Los Vec reales de los tests de híbridos y vacíos, con su true/false](bateria-tests/combate-hibridos-y-vacios.svg)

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

- **Función pura primero**: el triángulo (bloque 1) no necesita App ni entidades — 5 tests a coste casi nulo que pinzan la lógica antes de tocar el mundo.
- **Privados se prueban de rebote**: `verificar_flanqueo_colectivo` no se expone; se verifica por su efecto observable (la defensa anulada) a través del sistema público.
- **Escala de números redondos en bloque 2/3** (50 PV, def 5, daño 25): todas las aserciones salen por uno y son legibles; los multiplicadores del GDD se ven sin ruido.
- **El espía separa responsabilidades**: «se emitió el mensaje» y «la víctima fue despawneada» se afirman por separado; un bug en `gestionar_bajas` no enmascara un bug en `procesar_combate`.
- **El cursor del reader es un contrato probado** (`el_cursor_del_reader_no_repite_el_dano`): garantiza que nadie reconsumirá mensajes viejos si se añade otro `update()` en el frame real.
- **Sin `TableroTactico` en los tests de combate**: la fórmula del paso 004 aún no consulta terreno (eso llega en 014). El flanqueo se apoya solo en `PosicionHex`, y los 6 vecinos salen de `obtener_todos_los_vecinos()` (ver [batería de `hex_grid`](bateria-tests-hex-grid.md), bloque 3).
- **Aserciones por estado, no por logs**: aunque los sistemas trazan con `tracing::trace!`/`info!`, los tests comprueban `vida_actual`, `xp_actual` e `is_none()`. Los logs se reservan para los ejemplos prácticos de los pasos.
- **Un solo `update()` por defecto**: solo `el_cursor_del_reader_no_repite_el_dano` usa dos fotogramas, y a propósito — minimiza la ambigüedad sobre qué sistema hizo qué.
- **Nombres de rasgos**: el código deletrea el rasgo **`Cabelleria`** mientras el [GDD 03](../gdd/03-combate.md) usa `Caballeria` (arista `Anticaballeria` aún sin codificar, ver la nota de inconsistencia allí misma). Los tests copian el nombre del código: al unificar, solo cambia el identificador, no la lógica.

## Qué NO cubre todavía

- Contraataques (012), lluvia ×0.80 y bonos de terreno defensivo (014): no existen en el código; sus tests llegarán con esos pasos.
- Arista `Anticaballeria → Caballería`: el [GDD 03](../gdd/03-combate.md) la da por buena pero `tiene_ventaja_rasgo` aún no la implementa (inconsistencia registrada allí mismo).
- El despawn de la víctima **no** limpia la `ColaIniciativa`: eso es del doc 011 y su test pertenecerá a la batería de `game_systems`.
- Reparto de XP por contribución: el GDD fija last-hit +50 / impacto +10 y el andamiaje lo prueba tal cual, sin reparto entre los que participaron.
- Apuntados en la revisión del plan 034 (2026-12-06), sin test todavía:
  - la rama «**defensor** ya despawneado» de `procesar_combate` (`query_info.get(defensor)` falla → `continue`): hoy solo se testea la del atacante (`atacante_ya_muerto_no_produce_nada`);
  - la **deduplicación `HashSet`** de rasgos cuando hay varios aliados adyacentes con el mismo rasgo (el comentario del código lo afirma, nadie lo verifica — el resultado observable es el mismo, por eso es de baja prioridad);
  - `OrdenPrueba.veces` siempre vale 1 porque `atacar()` lo fija: la facultad de emitir el **mismo ataque varias veces en un frame** no se ejercita (podría usarse para fijar la acumulación de daño en un fotograma).

## Relación con el resto del proyecto

- Fórmula, triángulo, flanqueo y XP: [GDD 03 — Combate](../gdd/03-combate.md); niveles: [GDD 04](../gdd/04-progresion.md).
- Geometría del anillo de vecinos que usa el flanqueo: [batería de `hex_grid`](bateria-tests-hex-grid.md) (bloque 3) y [conceptos/hex_grid](../conceptos/hex_grid/readme.md).
- Paso implementado: [004 — Sistema de combate y eventos](../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md).
