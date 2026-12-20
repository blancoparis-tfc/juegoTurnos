# sistema_combate — la resolución de combate (`src/combat_system.rs`)

`src/combat_system.rs` es el módulo que **resuelve un golpe**: recibe órdenes de ataque (`EventoAtaque`), aplica las reglas del diseño (triángulo de rasgos, altura, flanqueo colectivo), escribe vida y XP en el mundo, y notifica las muertes (`EventoUnidadEliminada`) para que otros sistemas reaccionen. No decide *si* se ataca —eso lo hacen el ratón (010) o la IA (023)—: es la caja negra determinista entre la orden y sus consecuencias.

Dos advertencias de estado antes de nada:

- El módulo **ya está montado en el `App`** (desde el paso 004): los dos mensajes con `add_message` y `procesar_combate` + `gestionar_bajas` en `Update` de `src/main.rs`. No van encadenados entre ellos ni con el resto (deuda 2 del [mapa ECS](../../arquitectura/readme.md)): el orden dentro de `Update` no está fijado, así que «ataque y bajas en el mismo frame» queda garantizado por los tests, no por el schedule.
- **El contrato de diseño y sus números canónicos viven en el [GDD 03 — Combate](../../gdd/03-combate.md)**. Este readme documenta el código tal como está; donde el código va por detrás del diseño, la tabla final lo dice.

![plano del módulo: componentes, mensajes y sistemas](assets/readme/mapa-modulo.svg)

## Identidad inmutable vs estado mutable

El módulo separa dos tipos de datos a propósito:

```rust
pub struct PerfilCombate {
    pub dano_base: i32,
    pub defensa_base: i32,
    pub rasgos: Vec<RasgoCombate>, // híbridos: un vector, no un campo por rasgo
    pub bando_jugador: bool,
}

#[derive(Component, Debug, Default)]
pub struct Experiencia { pub xp_actual: u32, pub nivel: u32 }
```

`PerfilCombate` es la *identidad militar* —cómo golpea, cómo se defiende, en qué bando juega— y no cambia durante la partida. Lo mutable (vida, XP) vive en `Estadisticas` (que aporta `src/game_systems.rs`: `vida_actual`, `vida_maxima`, `velocidad`) y `Experiencia`. Los sistemas escriben solo en lo mutable; el perfil se lee siempre.

## `RasgoCombate` y el `match` de `tiene_ventaja_rasgo`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RasgoCombate { InfanteriaLigera, Distancia, Cabelleria }
```

Sin payload: el enum **ocupa 1 byte y es `Copy`**, lo que lo hace gratis de comparar y de meter en un `Vec` o un `HashSet`. La regla del triángulo es un `match` sobre la *tupla* de ambos rasgos, con doble bucle para que los híbridos valgan en cualquier combinación:

```rust
match (atk, def) {
    (RasgoCombate::InfanteriaLigera, RasgoCombate::Distancia) => return true,
    (RasgoCombate::Distancia,        RasgoCombate::Cabelleria) => return true,
    (RasgoCombate::Cabelleria,       RasgoCombate::InfanteriaLigera) => return true,
    _ => {}
}
```

No es simétrica: el primer argumento **es el atacante**. El triángulo como concepto de diseño está diagramado en el [GDD 03](../../gdd/03-combate.md) (incluida la decisión de ampliar la arista Anticaballería→Caballería, que este `match` todavía no implementa). Su teoría completa —por qué un ciclo, el álgebra de híbridos y el estado de la arista pendiente— está en **[triangulo-de-rasgos.md](triangulo-de-rasgos.md)**.

## Los dos mensajes: orden y muerte

Bevy 0.20 renombró `Event`/`EventReader`/`EventWriter` a **`Message`/`MessageReader`/`MessageWriter`** para la lógica de juego:

```rust
#[derive(Message, Debug, Clone)]
pub struct EventoAtaque { pub atacante: Entity, pub defensor: Entity }

#[derive(Message, Debug, Clone)]
pub struct EventoUnidadEliminada { pub victima: Entity, pub asesino: Entity }
```

- `EventoAtaque` es una **orden sin resolución**: solo quién ataca a quién. Quien decide (ratón, IA, y en el futuro el contraataque) no necesita saber cómo se calcula el daño.
- `EventoUnidadEliminada` **solo lo emite `procesar_combate`** cuando detecta vida ≤ 0. Un único punto de verdad de la muerte: bajas, cola de iniciativa (011) y futuros contadores lo consumen cada uno lo suyo, con el cursor propio del `MessageReader` (cada sistema recuerda qué mensajes ya leyó; nadie procesa el mismo evento dos veces).

![flujo de mensajes de un frame: orden → resolución → muerte → bajas](assets/readme/flujo-mensajes.svg)

Su teoría completa —las tres capas que nunca se llaman, la garantía del cursor por lector y la taxonomía que crecerá con 011/012/025— está en **[cadena-de-mensajes.md](cadena-de-mensajes.md)**.

## `procesar_combate`: el Sistema A

```rust
query_info:  Query<(&PosicionHex, &PerfilCombate, &Elevacion), With<Unidad>>,      // lectura de todo el tablero
mut query_estado: Query<(&mut Estadisticas, &mut Experiencia), With<Unidad>>,      // escritura de vida/XP
```

Las **dos queries deliberadas** son la clave de diseño: poder inspeccionar posiciones y perfiles de *todas* las unidades (para altura y flanqueo) mientras se modifican las stats de los combatientes, sin violar los préstamos de Rust. El resto del sistema es un pipeline fijo:

![el interior de procesar_combate, paso a paso](assets/readme/pipeline-dano.svg)

- **Entidades que ya no existen** → `continue`: atacante o defensor pueden haber muerto antes en el mismo frame (con el futuro contraataque de 012); el ataque se descarta sin calcular nada.
- **Multiplicador apilable en `f32`**: `+0.25` por ventaja de rasgo, `+0.15` por altura ([altura.md](altura.md)). Apilar porcentajes es sumar factores (`1.40 = +40 %`).
- **Flanqueo** → `defensa_efectiva = 0`; si no, `defensa_base` (hoy el código **no suma el bono del terreno**: es una de las diferencias con el GDD, ver tabla final).
- **`round` y suelo de daño**: `dano_final = (dano_bruto − defensa).max(1)` — un defensor muy tanque no puede curarse comiendo daño negativo.
- **XP**: +50 por golpe de gracia (marca `murio` antes de escribir vida), +10 por impacto sin muerte. La XP se acumula en `xp_actual`; nadie sube todavía `nivel` (017 pendiente) — la economía del reparto y la máquina que falta están en **[reparto-de-xp.md](reparto-de-xp.md)**.

## Un ejemplo jugado, con los números del código

![el golpe del Comandante al Orco, resuelto sobre el tablero](assets/readme/tablero-resuelto.svg)

A diferencia del ejemplo del GDD 03 (que apila altura y flanqueo), este caso usa **exactamente lo que el código aplica hoy**: los dos en Llanura sin terreno (el módulo aún no lo mira) y el Arquero a distancia 2, fuera del anillo. La cadena completa: `tiene_ventaja_rasgo(Inf vs Dist)` ✓ → `round(25 × 1.25) = 31` → sin flanqueo, defensa 5 → **26 de daño**, Orco 50 → 24, Comandante **+10 XP**.

## `Elevacion`: el discriminante como número

```rust
pub enum Elevacion { Llanura = 0, Colina = 1, Montana = 2 }
pub fn nivel(&self) -> i32 { *self as i32 }
```

Los discriminantes *son* la cota del GDD: `nivel()` es el único punto de conversión enum→número, y el bono es una comparación (`elev_atk.nivel() > elev_def.nivel()` → `+0.15`). Atacar hacia arriba o en la misma cota no da nada. Su teoría —por qué premia solo al atacante, por qué la comparación es estricta y en qué se diferencia del terreno defensivo (014)— está en **[altura.md](altura.md)**.

![cotas sobre el tablero: quién ve +15 % y quién no](assets/readme/tablero-elevacion.svg)

## `verificar_flanqueo_colectivo`: solo lectura

El chequeo de flanqueo recibe un `&Query` **inmutable**: no toca el mundo, solo lee posiciones. Usa `obtener_todos_los_vecinos()` de `hex_grid` (el anillo exacto de radio 1) y un `HashSet` que **deduplica rasgos** (dos Infantería adyacentes cuentan como uno). Su teoría completa —por qué el atacante no puede auto-flanquearse, los cuatro casos frontera y qué anula el `0`— está en **[flanqueo-colectivo.md](flanqueo-colectivo.md)**, con sus cuatro diagramas; no se repite aquí.

## `gestionar_bajas`: el Sistema B

```rust
commands.entity(evento.victima).despawn(); // se aplica en ApplyDeferred, no al instante
```

Va **separado a propósito** de `procesar_combate`: al ser la muerte un mensaje, otros consumidores (limpieza de la `ColaIniciativa` en 011, contadores, IA) pueden reaccionar sin enterarse del `despawn`. Dos detalles anotados en el propio código: `commands` encola la orden (se aplica al final del sistema en *ApplyDeferred*), y `despawn` **no** borra la entidad de la `ColaIniciativa` —eso lo hace `limpiar_cola_iniciativa` (011), o la cola quedará con entidades fantasma.

## Tabla código ↔ GDD: lo que el módulo aún no hace

| Regla del GDD 03 | Estado en `combat_system.rs` | Paso que la traerá |
|---|---|---|
| Contraataque ×0.75, cadena de longitud 1 | ❌ ausente: `EventoAtaque` no tiene `es_contraataque` y nadie devuelve golpes | 012 |
| Cobertura del terreno (+5 Bosque, +8 Montaña, −3 Agua) | ❌ `defensa_efectiva = defensa_base` a secas | 014 |
| `rango_ataque` (1 cuerpo a cuerpo, 2+ distancia) | ⚠️ el campo existe en `PerfilCombate` y `sistema_movimiento_tactico` lo usa como alcance del ataque (WIP 013); el daño de `procesar_combate` aún no distingue la distancia | 013 |
| Multiplicador ×0.80 por Lluvia contra Distancia | ❌ no implementado | 014 |
| Subida de nivel (umbrales 100/300/600) | ⚠️ `xp_actual` sí se escribe; `nivel` nunca avanza y nadie lo lee | 017 |
| Héroes que no mueren del todo → Heridos | 💡 solo un comentario en `gestionar_bajas` | 016 |
| «¡FLANQUEO!» y números flotantes | ❌ el módulo loguea con `tracing` pero no emite `EventoTextoFlotante` | 025 |

El estado global de implementación está en [TODO.md](../../../TODO.md); los pasos con el procedimiento completo son los de [Parte1-Esqueleto](../../Parte1-Esqueleto/readme.md).

## Documentación de esta carpeta

| Documento | De qué trata |
|---|---|
| [readme.md](readme.md) (esta página) | El módulo `src/combat_system.rs`: sus componentes, sus dos mensajes, los sistemas A y B, y un golpe resuelto con números del código. 5 diagramas. |
| [triangulo-de-rasgos.md](triangulo-de-rasgos.md) | La **teoría** del triángulo de rasgos: por qué un ciclo, el triángulo ampliado y su arista pendiente, y el álgebra de pares de los híbridos. 3 diagramas. |
| [altura.md](altura.md) | La **teoría** del bono de altura: por qué premia solo al atacante con comparación estricta, cómo se apila con el rasgo y en qué se separa del terreno defensivo (014). 2 diagramas. |
| [reparto-de-xp.md](reparto-de-xp.md) | La **teoría** de la economía de XP: +10 participación y +50 remate, el verdugo único (`murio`) y la rama pendiente 017/018. 2 diagramas. |
| [cadena-de-mensajes.md](cadena-de-mensajes.md) | La **teoría** de la arquitectura: decisión/resolución/consecuencias separadas, el cursor por `MessageReader` y la taxonomía futura (011/012/025). 2 diagramas. |
| [flanqueo-colectivo.md](flanqueo-colectivo.md) | La **teoría** del Ataque Combinado: el anillo de radio 1, los conjuntos de rasgos, por qué los contraataques nunca flanquean y el multi-rasgo. 4 diagramas. |
| [guarda-y-contraataque.md](guarda-y-contraataque.md) | La **teoría** de las reacciones en cadena: la puerta `es_contraataque` que corta la recursión, el `commands.queue` del 012 y qué debería cuidar la futura guardia/overwatch. 2 diagramas. |
| [intencion-contextual-del-clic.md](intencion-contextual-del-clic.md) | La **teoría** del clic contextual: un puntero con tres intenciones según la casilla, las órdenes como mensajes y la validación triple antes de gastar. 2 diagramas. |
| [stacking-de-modificadores.md](stacking-de-modificadores.md) | La **teoría** del apilado de bonos: aditivo dentro de categoría, producto entre categorías, `round()` único y las pinzas `max`; qué inserta 014 y el riesgo de desync GDD↔código. 2 diagramas. |
| [curva-de-nivel.md](curva-de-nivel.md) | La **teoría** de la progresión: `xp_actual` como barra del tramo, el disparo `Changed<Experiencia>` en el mismo fotograma, el `while` multi-peldaño y los hitos de rasgos del 018. 1 diagrama. |
| [habilidades-especiales.md](habilidades-especiales.md) | La **teoría** de las habilidades activas (031): la tecla `H` con sus cuatro puertas, las dos ramas por rasgo (Vendaje de Campo, Flecha Perforante) con ejemplos numéricos, y el estado honesto de la WIP. 3 diagramas. |

## Relación con el resto de la documentación

- **Contrato de diseño**: [GDD 03 — Combate](../../gdd/03-combate.md) (fórmula, triángulo, altura, contraataque, números canónicos) y [GDD 04 — Progresión](../../gdd/04-progresion.md) (XP y niveles).
- **Geometría**: [hex_grid](../hex_grid/readme.md) aporta `HexCoord`, los vecinos y las distancias que el módulo consume.
- **Habilidades activas (031)**: [habilidades-especiales.md](habilidades-especiales.md) — el gasto de 2 PA que no pasa por `EventoAtaque`, sus dos ramas por rasgo y el estado de la WIP.
- **Tests**: la batería de 20 tests del módulo está documentada en [bateria-tests-combat-system.md](../../tests/bateria-tests-combat-system.md) (fija los números de esta página: 26 de daño, +10/+50 XP, defensa anulada…).
- **Pasos de origen** (procedimiento para construirlo): [004](../../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md), [010](../../Parte1-Esqueleto/010-colisiones-bloqueo-unidades-y-combate-contextual.md), [012](../../Parte1-Esqueleto/012-sistema-contrataques.md), [013](../../Parte1-Esqueleto/013-Sistema-combate-distancia.md), [014](../../Parte1-Esqueleto/014-bono-terreno-ciclo-dia-noche-clima.md), [018](../../Parte1-Esqueleto/018-desbloqueo-rasgos-por-nivel.md), [025](<../../Parte2-motor-ia/025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md>).
