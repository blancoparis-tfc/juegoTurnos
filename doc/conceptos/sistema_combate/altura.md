# La altura: bono de atacar desde arriba (`Elevacion`)

La altura es el segundo multiplicador del pipeline de daño de [`combat_system.rs`](../../../src/combat_system.rs): si el atacante pisa una casilla de **cota estrictamente mayor** que la del defensor, el daño se multiplica ×1.15. Es una regla pequeña con forma de trampa: se parece al terreno defensivo del paso 014, pero **no es la misma regla**.

> **El número canónico vive en el [GDD 03 — Combate](../../gdd/03-combate.md)**: `Elevacion { Llanura = 0, Colina = 1, Montana = 2 }`; atacar desde cota más alta = **+15 %**. Este documento es la teoría: por qué premia solo al atacante, por qué la comparación es estricta, y qué la separa de la cobertura del terreno.

## Un número, no un flags

```rust
pub enum Elevacion { Llanura = 0, Colina = 1, Montana = 2 }
pub fn nivel(&self) -> i32 { *self as i32 }
```

Los discriminantes del enum **son** la cota del GDD — no hay tabla aparte que pueda desincronizarse. `nivel()` es el único punto de conversión enum→número: los condicionales comparan cotas legiblemente en vez de hacer casts sueltos por el módulo. Si mañana la Montaña pasa a cota 3 o aparece "Meseta = 2", se toca una línea.

Detalle de diseño con consecuencia: `Elevacion` es un **componente de la unidad**, no del mapa. La unidad lleva la cota de la casilla que pisa (la mueve el sistema de movimiento cuando cambia de casilla); el módulo de combate no conoce ningún mapa global, solo compara los componentes de los dos combatientes. El mapa real (rejilla con terreno por casilla) llega con los pasos de gráficos y 014 — y será entonces cuando `Elevacion` deberá mantenerse sincronizado con la casilla, un invariante a vigilar.

## Por qué solo el atacante, y por qué estricta

La regla es `elev_atk.nivel() > elev_def.nivel()` — dos decisiones deliberadas:

- **Premia la posición, no la posesión**: estar en lo alto no da bonos pasivos; da ventaja *a quien golpea desde ahí*. El que defiende desde la colina no gana nada por estar arriba (su ventaja posicional real sería el terreno defensivo, regla distinta, 📝 014). Así la altura incentiva **moverse para tomarla**, no acampar.
- **Comparación estricta (`>`)**: dos unidades en la misma cota no obtienen nada, ni siquiera "mitad". Un Monte contra otro Monte es una pelea llana: la diferencia tiene que ser *real*, no de grado. Los tests `bono_de_altura_suma_15_por_ciento` (1 > 0 ✓) y `atacar_hacia_arriba_no_da_bono` (0 > 1 ✗) fijan exactamente este borde.

![Perfil de cotas: qué pares ganan el +15 % y cuáles no](assets/altura/cotas-relativas.svg)

*Léase por pares atacante→defensor: K (c2) tiene cuesta abajo contra cualquiera; S (c1) gana +15 % contra O (c0) pero nada contra K; O (c0) no gana nunca mientras ataque llano o cuesta arriba. Lo que importa no es tu cota: es la diferencia con la del rival.*

## Se apila, no se multiplica

El bono **se suma al multiplicador** (`1.0 + 0.25 + 0.15 = 1.40`), no se compone sobre el daño ya bonificado. Con `+25 %` de rasgo y `+15 %` de altura el daño es ×1.40, no ×1.25×1.15 (≈1.4375). La diferencia parece cosmética (3,75 %) pero es de *forma*: con sumas, el tope de bonos es la suma de los topes — predecible para diseñar; con productos, cada bono nuevo vale más sobre los anteriores y la curva se desboca. El test `bonos_apilados_multiplicador_140` fija la forma elegida.

## La confusión con el terreno (014)

![La misma colina, dos reglas: bono de ataque hoy, bono de defensa pendiente](assets/altura/altura-vs-terreno.svg)

| | Altura (✅ 004) | Cobertura del terreno (📝 014) |
|---|---|---|
| A quién beneficia | al **atacante** en cada golpe | al **defensor**, pasivamente |
| Qué mira | cota del atacante vs cota del defensor | tipo de casilla del defensor (Bosque +5, Montaña +8, Agua −3) |
| Efecto | +0.15 al multiplicador de daño | suma a `defensa_efectiva` (el código hoy usa `defensa_base` a secas) |
| Dato necesario | componente `Elevacion` de dos entidades | mapa con `TipoTerreno` por casilla |

Son complementarias y se sumarán en el mismo pipeline: un defensor en Montaña comiendo un golpe desde otra Montaña no tendrá altura (cotas iguales) pero sí +8 de cobertura. Que hoy no la tenga es el hueco documentado en la tabla código↔GDD del [readme del módulo](readme.md), no un bug.

## Referencias

- **[GDD 03 — Combate](../../gdd/03-combate.md)**: número canónico (+15 %) y cuadro de terrenos.
- **[readme del módulo](readme.md)**: dónde exacto del pipeline se aplica y su [diagrama de cotas](assets/readme/tablero-elevacion.svg).
- **[reparto-de-xp.md](reparto-de-xp.md)**: el tercer premio del mismo pipeline (XP).
- **[Batería de tests](../../tests/bateria-tests/bateria-tests-combat-system.md)**: los tres tests de altura del bloque 3.
- Pasos de origen: [004](../../Parte1-Esqueleto/004-sistema-combate-eventos-bevy.md) (bono de altura) y [014](../../Parte1-Esqueleto/014-bono-terreno-ciclo-dia-noche-clima.md) (terreno y clima).
