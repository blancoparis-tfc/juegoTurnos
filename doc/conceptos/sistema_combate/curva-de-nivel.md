# La curva de nivel: una escalera que se sube en el mismo fotograma

> Concepto (pasos [017](../../Parte1-Esqueleto/017-sistema-subida-nivel-level-up.md) y [018](../../Parte1-Esqueleto/018-desbloqueo-rasgos-por-nivel.md)). Explica la semántica del contador `xp_actual` (barra del tramo actual, no acumulada), el disparo reactivo por `Changed<Experiencia>` (mecanismo detallado en [deteccion-de-cambios.md](../ecs/deteccion-de-cambios.md)), el bucle `while` que sube varios niveles de un golpe y dónde se engancha el desbloqueo de rasgos del 018. **Las cifras (umbral, mejoras héroe/regular, curación) viven solo en el [GDD 04 §XP y niveles](../../gdd/04-progresion.md)** — su diagrama canónico `assets/04-progresion/curva-niveles.svg` ya dibuja la escalera; esta página añade la capa temporal.
>
> **Estado honesto:** el componente `Experiencia { xp_actual, nivel }` y el otorgamiento de XP dentro de `procesar_combate` sí existen (`src/combat_system.rs:35-37` y `:154-166`); `procesar_subida_nivel`, `evaluar_desbloqueo_rasgos` y `EventoSubidaNivel` **aún no están en el código** (📝 en GDD 04). La mitad del reparto de la XP —quién cobra qué— está en [reparto-de-xp.md](reparto-de-xp.md); aquí empieza el camino del gasto.

## 1. `xp_actual` no es un odómetro: es la barra del peldaño actual

La forma del 017 es un contador que **se resetea al subir**: el sistema compara `xp_actual` contra el umbral del tramo (`100 × (nivel + 1)`, fórmula canónica en GDD 04) y, al superarlo, **resta el umbral** en vez de dejar el total:

```rust
// doc 017, interior de procesar_subida_nivel
while xp.xp_actual >= umbral {
    xp.xp_actual -= umbral;   // el excedente «viaja» al siguiente peldaño
    xp.nivel += 1;
    // mejoras permanentes + curación táctica (cifras: GDD 04)
    evaluar_desbloqueo_rasgos(&mut perfil, xp.nivel, econ.es_heroe); // 018
}
```

Es la alternativa barata a llevar XP acumulada con un umbral total (una tabla de sumas parciales `Σ 100·(k+1)`). Con el contador por tramo la fórmula siempre es local —«cuánto falta para el siguiente»— y «el excedente se conserva» (GDD 04) sale gratis: lo que sobraba al pagar el umbral ya está en `xp_actual`. La consecuencia que hay que recordar al escribir cualquier UI o test: **el número `xp_actual` solo se compara contra el umbral del nivel actual**; sumar XP «de más» no es un error, se convierte en progreso del siguiente peldaño.

![la escalera de umbrales y un salto de XP que cruza dos peldaños dentro del mismo fotograma](assets/curva-de-nivel/escalera-umbral.svg)

## 2. El disparo: `Changed<Experiencia>`, y el orden fija el fotograma

El sistema no se ejecuta «cada vez que pasa algo»: se ejecuta cuando **alguien escribió `Experiencia` en este fotograma** — ticks por sistema, explicados en [deteccion-de-cambios.md](../ecs/deteccion-de-cambios.md). Dos consecuencias de diseño:

- **Coste cero en paz.** Los fotogramas sin combate no hacen nada: nadie escribe `xp_actual`, el filtro descarta todas las entidades. El 017 lo vende como ahorro de CPU y es exacto.
- **Qué fotograma ve el subida-niveles depende del orden de registro.** 017 manda registrar `procesar_subida_nivel` en `Update` *justo después de* `procesar_combate`: el mismo `update()` en el que el golpe mortal sumó la XP, el bucle `while` aplica niveles, curación y rasgos. Con el orden invertido no se rompe nada —el cambio sigue «sin consumir»— pero la subida se resuelve un fotograma más tarde, y con ella los textos flotantes dorados de `EventoSubidaNivel` (025) y el triángulo ampliado por los rasgos nuevos (018). En un juego por turnos un fotograma es invisible para el jugador; **dentro de un mismo turno**, que el rasgo desbloqueado cuente antes de la siguiente resolución importa, y por eso el orden es parte de la especificación (como `calcular_linea_de_tiempo` antes que el movimiento, `AGENTES.md`).

La otra mitad del par: solo `procesar_combate` escribe XP, así que el disparo es exactamente «una unidad acaba de participar en un golpe resuelto» — el punto único donde puede cambiar la curva.

## 3. Qué pasa dentro de cada peldaño subido

El bucle `while` no es un detalle de rendimiento: define que los **hitos se evalúan contra cada nivel alcanzado**, no contra el final. Una unidad que salta de 1 a 3 con un solo golpe pasa por el nivel 2 en la primera vuelta del bucle, y ahí `evaluar_desbloqueo_rasgos` (018) le da su segunda especialización. Con un `if` + salto directo al nivel final, el hito del nivel 2 se habría perdido para siempre. Desglose por vuelta (números, GDD 04 §XP y niveles):

1. mejorar **permanentes** `vida_maxima`/`dano_base`/`defensa_base` — distinto para héroes y regulares (los héroes crecen más, decisión de diseño comentada en el GDD);
2. **curación táctica**: `vida_actual` sube con la mejora de vida **más un extra de adrenalina**, topada a `vida_maxima` — subir de nivel a media pelea *cura*, es a propósito (contrasta con la curación entre batallas del 028, GDD 04/08);
3. **hitos de rasgos** (018): nivel 2 segunda especialización según el rasgo primario, nivel 4 el rasgo maestro (héroes), con guardia `contains` antes de `push` para no duplicar;
4. un `EventoSubidaNivel` **por peldaño** — la emisión está dentro del `while` (doc 017), así que un doble salto produce dos eventos y 025 dibujará dos textos dorados en cadena.

Nota para la implementación: el 018 compara el nivel con `==` (`nuevo_nivel == 2`). Como el bucle del 017 visita cada peldaño, `==` es correcto **mientras el bucle siga ahí**; si algún día se calculase el nivel final de golpe, los hitos con `==` se caerían — `>=` con una marca de «ya concedido» sería el sustituto. Vale la pena dejarlo como comentario al escribir el sistema.

## 4. Dónde está hoy la frontera código↔diseño

| Pieza | Estado |
|---|---|
| `Experiencia { xp_actual, nivel }` con `Default` | ✅ `src/combat_system.rs:35-37` |
| Otorgar XP al resolver el golpe | ✅ `procesar_combate` (remate + participación, reglas en [reparto-de-xp.md](reparto-de-xp.md)) |
| `xp_para_siguiente_nivel()`, `procesar_subida_nivel`, `evaluar_desbloqueo_rasgos`, `EventoSubidaNivel` | 📝 docs 017/018, aún no en `src/` |
| Etiqueta visible del nivel (número puro vs rangos con nombre del predecesor) | decisión abierta, GDD 04 §nota y [12-futuro](../../gdd/12-futuro.md) |

## Relacionado

- Cifras y umbrales canónicos + diagrama de la escalera: [GDD 04 §XP y niveles](../../gdd/04-progresion.md) (`assets/04-progresion/curva-niveles.svg`, `vida-del-veterano.svg`).
- Quién gana la XP y cuánto en cada desenlace: [reparto-de-xp.md](reparto-de-xp.md) — su rama pendiente desemboca justo aquí.
- El mecanismo `Changed<T>` y los ticks: [deteccion-de-cambios.md](../ecs/deteccion-de-cambios.md).
- Para qué sirve el segundo rasgo del nivel 2: [triangulo-de-rasgos.md](triangulo-de-rasgos.md) (arista pendiente `Anticaballeria`) y [flanqueo-colectivo.md](flanqueo-colectivo.md) (multi-rasgo y Ataque Combinado).
- Pasos de origen: [017](../../Parte1-Esqueleto/017-sistema-subida-nivel-level-up.md) (sistema reactivo, while, curación) y [018](../../Parte1-Esqueleto/018-desbloqueo-rasgos-por-nivel.md) (hitos de rasgos).
