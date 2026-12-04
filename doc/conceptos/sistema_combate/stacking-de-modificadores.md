# Apilado de modificadores: qué se suma, qué se multiplica y dónde redondea

> Concepto (pasos [004](../../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md) y [014](../../Parte1-Esqueleto/014-bono-terreno-ciclo-dia-noche-clima.md)). El pipeline de daño actual es corto; 014 le añade terreno, clima y día/noche. Esta página fija **las reglas de combinación** (aditivo dentro de categoría, producto entre categorías, un solo `round()`, suelo `max(1)`). Las **cifras concretas** (×0.80 lluvia, +5 bosque, +8 montaña, −3 agua, nocturno rango 1…) son propiedad del [GDD 03 §Fórmula de daño](../../gdd/03-combate.md) y el [GDD 06 §Entorno](../../gdd/06-entorno.md) — aquí se citan con enlace, no se reescriben: si un día divergen, el GDD manda y este documento va detrás.

## 1. El pipeline de hoy y los tramos que 014 inserta

`procesar_combate` resuelve el daño en un orden fijo (`src/combat_system.rs:110-143`): arranca un `multiplicador_dano = 1.0`, le **suma** ordinales de ataque (ventaja de rasgo, altura), decide la defensa (flanqueo → 0, si no `defensa_base`), hace `round(base × multiplicador)` y resta con suelo `max(1, ·)`. El tramo ya dibujado está en [pipeline-dano.svg](assets/readme/pipeline-dano.svg) del readme de esta carpeta; el mapa de lo que 014 añade, en su punto exacto:

![pipeline con las etapas de entorno insertadas: multiplicaciones de clima y bono de terreno defensivo](assets/stacking-de-modificadores/pipeline-con-entorno.svg)

Tres etapas nuevas, cada una en un sitio distinto del flujo:

1. **Clima ofensiva** (`×0.80` con lluvia contra rasgo de distancia, GDD 06): una **multiplicación** del multiplicador de ataque, después de los sumandos.
2. **Terreno defensiva** (bono de la casilla del defensor, GDD 06): entra en la **rama de defensa**, no en el multiplicador — `defensa_efectiva = max(0, defensa_base + bono_terreno)`, y el flanqueo sigue anulando el total (GDD 03; ver [flanqueo-colectivo.md](flanqueo-colectivo.md)).
3. **Noche como puerta, no como multiplicador**: el `calcular_rango_efectivo` nocturno (GDD 06) cambia la **validación** del clic y los anillos rojos antes de que exista un `EventoAtaque` — no toca la fórmula ni un punto.

Que cada pieza tenga su categoría evita el error de diseño típico: tratar «bosque +5» como un `×1.xx` de ataque o «lluvia» como un extra de defensa. Terreno = **dónde pisa el defensor**; clima = **cómo se ejecuta el golpe**; noche = **si el golpe siquiera puede intentarse**.

## 2. La regla de apilado: aditivo dentro, producto entre

Los bonos de una **misma categoría se suman** al multiplicador: triángulo + altura dan `1.0 + 0.25 + 0.15 = ×1.40` (GDD 03; teoría en [triangulo-de-rasgos.md](triangulo-de-rasgos.md) y [altura.md](altura.md)). Las **categorías distintas se multiplican** entre sí: ataque × lluvia × contraataque. Es la convención que fija el GDD y el código la respeta (los ordinales actuales son `+=` en `combat_system.rs:113-121`).

La elección no es cosmética — dos bonos «del +25 %» dan resultados distintos según dónde vivan:

![aditivo: 1.50 exacto; multiplicativo: 1.5625; tras round() la diferencia es un entero](assets/stacking-de-modificadores/aditivo-vs-multiplicativo.svg)

¿Por qué esa forma? Tres razones legibles:

- **Aditivo dentro de categoría mantiene la cota visible**: el multiplicador de ataque es `1 + Σ bonos` — se puede leer de un vistazo («+25 y +15 = ×1.40»), que es la fantasía del GDD de «reglas legibles sin Excel». Multiplicar bonos de ataque entre sí haría que tres condicionales pequeños crecieran exponencialmente.
- **Producto entre categorías compone efectos de naturaleza distinta** sin tener que enumerar pares: si mañana hay dos climas y un rasgo de contragolpe, la fórmula no cambia.
- **Un solo `round()`, al final** (`combat_system.rs:142`): redondear por etapa acumularía errores de medio punto según el *orden* de evaluación, y «el orden» es justo lo que no queremos que importe. Con un único redondeo, la multiplicación es conmutativa y el resultado determinista.

## 3. El suelo y los negativos: `max(0, ·)` y `max(1, ·)`

Dos pinzas separadas, y los terrenos negativos las hacen necesarias (GDD 03/06):

- **Defensa**: `defensa_efectiva = max(0, defensa_base + bono_terreno)` — el vado (agua, −3) puede empujar la suma por debajo de cero; un negativo *de defensa* sería un bonus de daño del atacante disfrazado. El flanqueo cortocircuita todo a 0 antes.
- **Daño final**: `max(1, dano_bruto − defensa_efectiva)` — el suelo existe desde 004 (`combat_system.rs:143`, «un defensor muy tanque no puede curarse restando negativo»): ningún golpe cura, y el turno siempre avanza con información.

Con 014 hay que comprobar ambas pinzas de nuevo: un atacante con lluvia `×0.80` contra un defensor en montaña `+8` es el caso frontera donde `dano_bruto` puede quedar por debajo de la defensa y el suelo hace todo el trabajo.

## 4. Desync GDD↔código: el riesgo concreto de este paso

Hoy el código **no** tiene ninguna de las etapas de 014: no hay recurso de clima/terreno en el pipeline, la defensa usa `perfil_def.defensa_base` sin bono de terreno ni `max(0,·)` (el `max(0, …)` de la fórmula del GDD aún no está, `combat_system.rs:133-138`), y la rama `×0.75` del contraataque (012) tampoco. Son diferencias *conscientes* — el GDD marca el diseño objetivo y los pasos lo persiguen — pero al cerrar 014:

- **no copies cifras del GDD al código sin enlazar**: deja el comentario con la sección («GDD 06 §Clima») junto a cada constante, como hacen ya las de altura («Sección 2 del GDD», `combat_system.rs:118`);
- **no copies cifras del código a los documentos** como si fueran diseño: los documentos de test/conceptos muestran la cifra del código actual **diciendo que puede diferir** (esta misma regla está en `AGENTES.md`);
- y **el disparador del clima sigue abierto** (GDD 06 avisa: ningún sistema activa Lluvia/Niebla todavía): 014 no solo apila modificadores, tiene que cerrar ese hueco de diseño — si lo cambia, el GDD se actualiza primero.

## Relacionado

- Fórmula y cifras canónicas: [GDD 03 §Fórmula de daño](../../gdd/03-combate.md); terreno, clima y noche: [GDD 06](../../gdd/06-entorno.md).
- El pipeline actual dibujado: [pipeline-dano.svg](assets/readme/pipeline-dano.svg); teoría de cada sumando: [triangulo-de-rasgos.md](triangulo-de-rasgos.md), [altura.md](altura.md), [flanqueo-colectivo.md](flanqueo-colectivo.md).
- El ×0.75 del contraataque y su puerta: [guarda-y-contraataque.md](guarda-y-contraataque.md).
- Dónde se decide si el golpe existe (rango nocturno, clic): [intencion-contextual-del-clic.md](intencion-contextual-del-clic.md).
- Paso de origen: [014](../../Parte1-Esqueleto/014-bono-terreno-ciclo-dia-noche-clima.md); coste de terreno en **movimiento** (otra dimensión, no daño): GDD 07 y el paso 020.
