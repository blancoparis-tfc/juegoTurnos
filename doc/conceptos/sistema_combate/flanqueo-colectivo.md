# Flanqueo colectivo — geometría de anillos y conjuntos de rasgos

El **flanqueo colectivo** (en el diseño, *Ataque Combinado*) es una regla de posicionamiento: recompensa **rodear** a un enemigo con unidades *distintas* más que acumular números. Sirve de contrapeso a la cobertura del terreno —el bosque protege, hasta que lo rodeas— y da motivo táctico para mezclar rasgos en el escuadrón.

Este documento explica la **teoría** del mecanismo: qué casillas se miran, cómo se comparan los rasgos y qué queda anulado. **La regla de diseño y sus números canónicos viven en el [GDD 03 — Combate](../../gdd/03-combate.md)**; aquí no se reescribe el contrato, se explica por qué está escrito así.

## 1. Geometría: solo cuenta el anillo de radio 1

La regla mira **exactamente** las 6 casillas vecinas del objetivo: el anillo de radio 1 que devuelve `obtener_todos_los_vecinos()` en `hex_grid` (ver [tabla de vecinos](../hex_grid/assets/readme/tabla-vecinos.svg) — no se redibuja aquí). Ni el disco de radio 2, ni «las unidades que participaron en el golpe»: lo que importa es el **contacto físico con el objetivo**.

Deriva de ahí una consecuencia no obvia: **el atacante ni siquiera necesita estar en el anillo**. Un arquero disparando a distancia 2 activa el flanqueo gracias a los aliados que rodean al enemigo; su propia posición es irrelevante para el chequeo.

![el anillo, los aliados que lo ocupan y la evaluación del conjunto](assets/flanqueo-colectivo/anillo-rasgos.svg)

## 2. Semántica de conjuntos: el predicado de 004

El código de `verificar_flanqueo_colectivo` ([paso 004](../../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md)) cabe en cuatro líneas; en pseudocódigo fiel:

```text
vecinos ← obtener_todos_los_vecinos(objetivo)          // exactamente 6 casillas
rasgos_del_anillo ← {}                                  // HashSet vacío
para cada unidad del tablero:
    si unidad.bando == bando_atacante y unidad.pos ∈ vecinos:
        rasgos_del_anillo ∪= unidad.rasgos              // TODOS los rasgos de TODOS los del anillo
hay_flanqueo ← ∃ r ∈ rasgos_del_anillo : r ∉ rasgos_del_atacante_principal
```

Dos detalles que se escapan a primera vista:

- **El atacante en cuerpo a cuerpo está en el anillo** y vuelca sus propios rasgos en el conjunto; pero el predicado exige un rasgo que *no esté* en la lista del atacante — así que sus rasgos nunca lo satisfacen. Un atacante en solitario jamás se auto-flanquea: la mecánica es *colectiva* por construcción, no por una excepción escrita a mano.
- El conjunto es la **unión de todos los aliados adyacentes**: diez aliados con los mismos rasgos que el atacante no activan nada; **un solo rasgo nuevo** basta. La regla premia la *diversidad*, no la masa.

Los cuatro casos que fijan la frontera del predicado:

![los cuatro casos que activan o no activan el predicado](assets/flanqueo-colectivo/casos-activacion.svg)

## 3. Qué anula, y por qué ese «0»

La fórmula del GDD 03 resuelve la defensa así:

```text
defensa_efectiva = 0                                   si el objetivo está flanqueado
                 = max(0, defensa_base + bono_terreno) en caso contrario
```

El flanqueo borra de un golpe **las dos capas defensivas del terreno y de la ficha**: la armadura (`Def` de la unidad) y la cobertura donde pisa (Bosque **+5**, Montaña **+8**; Llanura 0, y el Agua −3 ya es negativa — sin flanqueo la fórmula la corta en `max(0, …)`). Es el *por qué* de diseño: una cobertura protege contra un ataque venido **desde una dirección**; atacado por varios lados a la vez, el abrigo del bosque deja de tener sentido.

La parte multiplicativa del daño (triángulo de rasgos **×1.25**, altura **×1.15**) no se toca: el flanqueo actúa **solo sobre el sustraendo**, nunca sobre los factores. Con los números canónicos del GDD (Comandante 25 vs Orco Def 5 en Bosque):

- sin flanqueo: `round(25 × 1.25 × 1.15) − max(0, 5 + 5) = 36 − 10 = 26`
- con flanqueo: `36 − 0 = 36` — el mismo golpe, **+10** de daño

![la defensa anulada en la tubería de daño](assets/flanqueo-colectivo/que-anula.svg)

## 4. Los contraataques nunca flanquean

El contraataque ([paso 012](../../Parte1-Esqueleto/012-sistema-contrataques.md)) es un golpe reflejo: ×0.75, sin gastar PA, resuelto en el fotograma siguiente — y **no evalúa flanqueo** (`!evento.es_contraataque` en 012/014). La razón es estructural: el contraataque se dispara *desde la posición del atacante original*, cuyas adyacencias ya se usaron para resolver el golpe que lo provocó. Evaluar el flanqueo en la devolución abriría realimentación —cada devolución podría anular la defensa de la siguiente— y rompería a la vez la regla de cadena de longitud exactamente 1 y la legibilidad de la fórmula. Se prefirió una inmunidad simple a una cascada difícil de razonar (la variante con penalización en vez de inmunidad quedó descartada, nota 💡 en el GDD 03).

## 5. Multi-rasgo: por qué los veteranos flanquean más (018)

Las unidades guardan sus rasgos en un `Vec` ([GDD 04](../../gdd/04-progresion.md)), y el predicado compara conjuntos — así que el multi-rasgo importa **en las dos direcciones**, con signos opuestos:

- **Como atacante principal**, un veterano `[Infantería Ligera, Caballería]` es *difícil de flanquear en simetría*: su lista ya cubre dos rasgos, y al aliado le queda más difícil aportar uno «nuevo» (∉ su lista).
- **Como aliado en el anillo**, un híbrido aporta *dos* elementos al conjunto: la probabilidad de que al menos uno sea nuevo para el atacante sube — ese es el «doble de posibilidades de activar el Ataque Combinado» que anuncia el [paso 018](../../Parte1-Esqueleto/018-desbloqueo-rasgos-por-nivel.md).

![el mismo veterano, difícil de sorprender y generoso como apoyo](assets/flanqueo-colectivo/multi-rasgo.svg)

De ahí la sinergia de reclutamiento del GDD 05: comprar un Arquero (`Distancia`) cuando solo tenías cuerpo a cuerpo habilita el Ataque Combinado en el mapa siguiente.

## 6. Casos frontera

| Situación | ¿Hay flanqueo? | Por qué |
|---|---|---|
| Atacante en cuerpo a cuerpo, **solo** en el anillo | **No** | El conjunto solo contiene sus propios rasgos; ∉ nunca se cumple |
| Aliado adyacente con **el mismo** rasgo | No | Ningún rasgo del anillo escapa a la lista del atacante |
| Aliado adyacente con **un rasgo distinto** | **Sí** | ∃ un rasgo nuevo → `defensa_efectiva = 0` |
| Aliado a **distancia 2** del objetivo | No | Solo se mira el anillo de radio 1 |
| Arquero atacando a 2, aliado distinto en el anillo | **Sí** | La posición del atacante es irrelevante; vale el anillo |
| **Enemigos** adyacentes al objetivo | No aportan | El conjunto solo recoge el bando del atacante |
| Aliado híbrido `[Inf. Ligera, Distancia]`, atacante `[Inf. Ligera]` | **Sí** | `Distancia` es nuevo en la comparación |
| Contraataque | **Nunca** | El chequeo se omite con la bandera `es_contraataque` (012) |
| Objetivo en Agua (−3) sin flanquear | — | `max(0, def + bono)` corta el negativo: el vado ya no empeora nada |

## Referencias

- **El módulo en el código**: [readme de sistema_combate](readme.md) documenta `src/combat_system.rs` (componentes, mensajes, sistemas) con sus propios diagramas.
- **[GDD 03 — Combate](../../gdd/03-combate.md)**: contrato y números canónicos (fórmula de daño, terreno, triángulo de rasgos, contraataque).
- **[GDD 04 — Progresión](../../gdd/04-progresion.md)** y **[GDD 05 — Economía](../../gdd/05-economia.md)**: multi-rasgo y sinergia de reclutamiento.
- Pasos: [004](../../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md) (regla base y código), [010](../../Parte1-Esqueleto/010-colisiones-bloqueo-unidades-y-combate-contextual.md) y [013](../../Parte1-Esqueleto/013-Sistema-combate-distancia.md) (rango y anillos del clic), [012](../../Parte1-Esqueleto/012-sistema-contrataques.md) (inmunidad del contraataque), [014](../../Parte1-Esqueleto/014-bono-terreno-ciclo-dia-noche-clima.md) (anulación de cobertura), [018](../../Parte1-Esqueleto/018-desbloqueo-rasgos-por-nivel.md) (multi-rasgo), [025](<../../Parte2-motor-ia/025-EFECTOS-VISUALES-DE-COMBATE.(NÚMEROS-FLOTANTES).md>) («¡FLANQUEO!» flotante).
- Geometría base: [hex_grid](../hex_grid/readme.md) (vecinos, distancia, invariante).
