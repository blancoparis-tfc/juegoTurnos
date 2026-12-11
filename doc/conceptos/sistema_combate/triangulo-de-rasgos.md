# El triángulo de rasgos: por qué un ciclo y no una jerarquía

El triángulo de rasgos es la regla de **ventaja ofensiva** del combate: si el rasgo del atacante vence al del defensor, el daño se multiplica ×1.25. Es el corazón táctico del diseño —la piedra-papel-tijera que impide que una sola unidad sea "la mejor"— y el primer multiplicador del pipeline de daño de [`combat_system.rs`](../../../src/combat_system.rs).

> **Los números canónicos viven en el [GDD 03 — Combate](../../gdd/03-combate.md)** (+25 %, las tres aristas, la decisión sobre `Anticaballeria`). Este documento es la *teoría*: por qué el ciclo tiene esta forma, qué significa para las unidades híbridas y qué distancia hay entre el diseño y el código de hoy.

## Por qué un ciclo y no una jerarquía

Una jerarquía de unidades (élite > media > básica) degenera: todos compran la élite. Un **ciclo cerrado** de tres rasgos garantiza que *siempre* exista una respuesta barata a cualquier amenaza, y que el valor de una unidad dependa de **contra quién** lucha, no de una tabla absoluta:

```text
Infantería Ligera  →  Distancia  →  Caballería  →  Infantería Ligera
```

Tres propiedades deliberadas:

- **Las tres aristas valen lo mismo** (`+0.25`, ni una "arista fuerte"): si una ventaja fuera más rentable, el ciclo se desequilibraría hacia el rasgo favorecido. El triángulo canónico con sus números está diagramado en el [GDD 03](../../gdd/03-combate.md).
- **La relación es asimétrica**: se evalúa la *tupla* `(rasgo_atacante, rasgo_defensor)`. Atacar puede ser ventajoso y defender contra el mismo rival no; por eso en `tiene_ventaja_rasgo` el primer argumento **es siempre el atacante**.
- **Los espejos son neutros**: `[Inf] vs [Inf]` no da nada. Si dos unidades del mismo rasgo se golpean, gana quien tenga mejores estadísticas base — el triángulo premia la *composición*, no el espejo.

![El mismo golpe del Comandante (25/Inf) con y sin ventaja de rasgo, resuelto sobre el tablero](assets/triangulo-de-rasgos/tablero-ventaja.svg)

*El ciclo en juego, con los números que el código aplica hoy: el mismo atacante hace **31** brutos a un `[Distancia]` (arista ✓) y solo **25** a un `[Caballería]` (arista ✗ — de hecho el Caballería lo comería a él si atacase primero). La diferencia no está en las estadísticas: está en la arista.*

## El triángulo ampliado y la arista Anticaballería

El paso [018](../../Parte1-Esqueleto/018-desbloqueo-rasgos-por-nivel.md) desbloquea un cuarto rasgo, **Anticaballería** (la aprende la Infantería Ligera al nivel 2), y el GDD decidió que entre al ciclo como arista dedicada: **Anticaballería vence a Caballería**. El triángulo pasa a ser un *triángulo ampliado*: cuatro rasgos, cuatro aristas.

![El ciclo ampliado: las 4 aristas vivas en el código (plan 068)](assets/triangulo-de-rasgos/ciclo-ampliado.svg)

El estado real de cada arista:

| Arista | Diseño (GDD 03) | `tiene_ventaja_rasgo` hoy | Pasos |
|---|---|---|---|
| Infantería Ligera → Distancia | ✅ vigente | ✅ en el `match` | 004 |
| Distancia → Caballería | ✅ vigente | ✅ en el `match` | 004 |
| Caballería → Infantería Ligera | ✅ vigente | ✅ en el `match` | 004 |
| **Anticaballería → Caballería** | ✅ decidida (entra en el ampliado) | ✅ en el `match` (plan 068): la variante `Anticaballeria` está en el enum `RasgoCombate` y la arista en `tiene_ventaja_rasgo` | 018 |

El hueco que describía este documento se cerró en el **plan 068**: el cambio fue justo en los dos puntos anunciados — la variante del enum y una rama más en el `match` — con su test (`la_arista_anticaballeria_contra_caballeria_da_ventaja`).

## Álgebra de híbridos: basta una arista

Los rasgos se guardan como `Vec<RasgoCombate>` (unidad híbrida = varios rasgos, p. ej. Jinete-Arquero). La regla de ventaja sobre híbridos es una **búsqueda existencial sobre el producto cartesiano**:

> `ventaja ⟺ ∃ (a, d) ∈ rasgos_atacante × rasgos_defensor tal que (a, d) es arista del triángulo`

Es exactamente el doble bucle `for atk × for def` con `return true` dentro: se prueba cada par y la **primera** arista que aparece gana, sin importar cuántas fallen.

![Matriz de pares de [Dist, Cab] vs [Inf, Dist]: basta una celda ✓](assets/triangulo-de-rasgos/hibridos-pares.svg)

Ejemplo de la figura, `[Distancia, Caballería]` atacando a `[Infantería Ligera, Distancia]`: la matriz de pares tiene 4 celdas y **solo una** es arista — `(Cab, Inf)` ✓ — y eso *basta* para el +25 %, aunque `(Dist, Inf)`, `(Dist, Dist)` y `(Cab, Dist)` fallen. Consecuencia de diseño: un híbrido es *más difícil de neutralizar* (hay que cubrirle todas las aristas con el defensor) pero también *expuesto por cualquiera* de sus rasgos.

No confundir con la otra regla que mira los mismos `Vec`: el [flanqueo colectivo](flanqueo-colectivo.md) también recorre rasgos de varios unidades, pero su pregunta es distinta — ahí se busca un rasgo **que falte al atacante** entre los aliados del anillo, y su premio es anular la defensa, no multiplicar el daño.

## Qué fija el código hoy

- El `match` de `tiene_ventaja_rasgo` cubre **4 aristas** (las 3 clásicas del ciclo + Anticaballería→Caballería, plan 068); con `Vec` vacíos o espejos devuelve `false`.
- La batería [bateria-tests-combat-system.md](../../tests/bateria-tests-combat-system.md) fija ese contrato: su bloque 1 (6 tests) y las figuras [combate-triangulo-seis-pares.svg](../../tests/bateria-tests/combate-triangulo-seis-pares.svg) y [combate-la_arista_anticaballeria_contra_caballeria_da_ventaja.svg](../../tests/bateria-tests/combate-la_arista_anticaballeria_contra_caballeria_da_ventaja.svg) pinchan los 6 pares clásicos y la arista ampliada (su inversa da `false`).
- Al implementarse 018 esos tests crecieron tal como se había previsto: variante nueva en el enum, arista nueva en el `match` y tests de la arista Anticaballería→Caballería (y su inversa, que sigue dando `false`); el desbloqueo por hito de nivel tiene su propio bloque 8 (7 tests, plan 068).

## Referencias

- **[GDD 03 — Combate](../../gdd/03-combate.md)**: contrato y números canónicos (+25 %, las aristas, la decisión `Anticaballeria`) y el triángulo de diseño con la arista ampliada.
- **[readme del módulo](readme.md)**: `RasgoCombate` y `tiene_ventaja_rasgo` como código (enum `Copy`, tupla del `match`, doble bucle).
- **[flanqueo-colectivo.md](flanqueo-colectivo.md)**: la otra regla multi-rasgo (anula defensa, no multiplica daño).
- **[Batería de tests del combate](../../tests/bateria-tests-combat-system.md)**: los 6 tests del bloque triángulo y sus diagramas (6 pares clásicos + arista ampliada).
- Pasos de origen: [004](../../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md) (triángulo base) y [018](../../Parte1-Esqueleto/018-desbloqueo-rasgos-por-nivel.md) (desbloqueo por nivel y `Anticaballeria`).
