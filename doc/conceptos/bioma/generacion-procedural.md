# Generación procedural de biomas

Cómo `generar_mapa_procedural` (`src/map_generator.rs`) convierte una semilla entera en un mapa de
biomas orgánico: dos ondas sinusoidales sumadas, un valor continuo y cuatro cortes. Es la
implementación del paso [022](../../Parte2-motor-ia/022-generacion-procedural-mapas.md); los
números de diseño (umbrales, zonas seguras, reparto del nivel 1) son canónicos en el
[GDD 01](../../gdd/01-tablero-y-mundo.md).

## Las ondas

Para cada casilla `(q, r)` del disco de radio N:

```rust
onda_1 = ((q·0.65 + fase_x).sin() + (r·0.65 + fase_y).cos()) * 0.5
onda_2 = ((q + r)·0.45 − fase_x).cos() * 0.35
valor_bioma = onda_1 + onda_2
```

Las fases vienen de la semilla y son la única fuente de variedad:

```rust
fase_x = (semilla % 1000) as f32 * 0.13
fase_y = ((semilla / 1000) % 1000) as f32 * 0.17
```

Dos consecuencias prácticas:

- **Determinismo**: misma semilla → mismo mapa (el test `el_mismo_genera_el_mismo_mapa` lo fija).
  La campaña puede regenerar un nivel sin guardarlo.
- **Rango de semillas útil**: las fases sólo leen los dos primeros miles de la semilla, así que
  semillas mayores de 2·10⁶ repiten patrón de fases. No es un contrato, es una limitación conocida.

## Las bandas de umbrales

`valor_bioma` es continuo y acotado en `[−1.35, +1.35]` (`onda_1 ∈ [−1, 1]`, `onda_2 ∈ [−0.35, 0.35]`).
Cuatro cortes lo trocean en biomas; los cortes canónicos viven en el GDD 01:

![bandas de umbrales](assets/generacion-procedural/bandas-de-umbrales.svg)

| Rango de `valor_bioma` | Bioma |
|---|---|
| `< −0.52` | Agua |
| `−0.52 … 0.15` | Llanura |
| `0.15 … 0.55` | Bosque |
| `≥ 0.55` | Montaña |

Las bandas de los extremos (Agua y Montaña) son estrechas en probabilidad: la suma de dos
sinusoides rara vez se acerca a ±1.35. Por eso los mapas salen con llanuras y bosques dominantos y
lagos o cumbres como excepción — el reparto «respira» en vez de ir a 50/50.

## Por qué orgánico y no a rayas

Una sola sinusoide daría franjas paralelas. La suma de **dos** ondas con frecuencias inconmensurables
(`0.65` y `0.45`, más la mezcla `q + r` de la segunda) produce interferencia: grupos contiguos de
mismo bioma separados por otros grupos. Un corte unidimensional ya lo muestra:

![corte 1D de la onda](assets/generacion-procedural/corte-onda-1d.svg)

Con la semilla 1042 (nivel 1) y `r = 0` fijo, la curva cruza las bandas en tramos: cada tramo es una
filisa de casillas del mismo bioma, y los puntos enteros son casillas reales del mapa. En 2D esos
tramos se combinan en los grupos que se ven en el
[mapa procedural del GDD](../../gdd/assets/01-tablero/mapa-procedencial.svg).

## Zonas seguras: la onda pierde contra el despliegue

Antes de evaluar la onda, el generador comprueba `zonas_seguras` y fuerza **Llanura** en esas
coordenadas (`continue`): las 9 casillas de despliegue del GDD (aliadas y enemigas) nunca pueden
nacer sobre agua o montaña. El test `las_zonas_seguras_siempre_tienen_llanura` lo verifica con
semilla 0 como peor caso (fases en cero).

## Lo que el generador no decide

- **Conectividad**: no comprueba que el mapa sea atravesable de lado a lado; los lagos son
  barreras que el A* rodea (`calcular_ruta_hexagonal`), no errores.
- **Forma del mapa**: sólo produce el disco completo de radio N (37 casillas con radio 3, 61 con
  radio 4). Mapas irregulares o islas son cosa del `HashMap` de `TableroTactico`, no del generador.
- **Casa**: no la genera (es terreno de campaña, ver [readme](readme.md)).

## Enlaces

- [GDD 01](../../gdd/01-tablero-y-mundo.md) — umbrales, zonas seguras y reparto canónico del nivel 1.
- [Paso 022](../../Parte2-motor-ia/022-generacion-procedural-mapas.md) — código de referencia de la generación.
- [Batería de tests de `map_generator`](../../tests/bateria-tests-map-generator.md) — la fotografía
  de tests de estas fórmulas (determinismo, semillas, zonas seguras, recuentos y reparto).
- [hex_grid](../hex_grid/readme.md) — las coordenadas cúbicas sobre las que viaja la onda.