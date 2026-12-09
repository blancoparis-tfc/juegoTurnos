# Discos y anillos de rango: las casillas a distancia ≤ N (y las que caen del mapa)

Cuando una regla pregunta «¿qué casillas puedo alcanzar?», la respuesta en coordenadas cúbicas es geométrica y exacta: **el disco** de radio N (todas las casillas con `distancia_a ≤ N`, incluida la central) o **el anillo** de radio N (exactamente `= N`, el borde del disco). El paso [008](../../Parte1-Esqueleto/008-Indicadores-visuales-de-rango.md) pinta discos cian de movimiento y el [013](../../Parte1-Esqueleto/013-Sistema-combate-distancia.md) discos rojos de alcance; el flanqueo del 004 usa el anillo de radio 1. Es la misma métrica del [readme de la carpeta](readme.md) (`dq.max(dr).max(ds)`), aplicada como predicado de área: sin raíces, sin trigonometría, sin `pathfinding`.

![disco de radio 2 (19 casillas) frente al anillo de radio 2 (12 cascos)](assets/discos-y-anillos-de-rango/disco-vs-anillo-radio-2.svg)

## Disco o anillo: la pregunta decide la forma

| Pregunta de regla | Forma | Radio | Pasos de Parte 1 |
|---|---|---|---|
| «¿puedo llegar/mover aquí?» | disco (`≤ N`) | N = PA disponible (hoy N = 1, paso a paso) | 007, 008 |
| «¿puedo disparar a esto?» | disco (`≤ N`) | N = `rango_ataque` | 013 |
| «¿quién rodea al objetivo?» | anillo (`= N`) | N = 1 | 004 → [flanqueo-colectivo.md](../sistema_combate/flanqueo-colectivo.md) |

Los conteos son exactos porque cada anillo añade una vuelta completa: el anillo k trae 6k casillas, así que

```text
|anillo N| = 6N                    (N ≥ 1: 6, 12, 18…)
|disco N|  = 1 + 6·(1+2+…+N) = 3N(N+1) + 1     (1, 7, 19, 37…)
```

Esas cifras son invariantes del mosaico, no reglas de diseño: no viven en el GDD porque no son negociables. El GDD sí fija los **radios** (movimiento, `rango_ataque` de cada rasgo) — ver [doc/gdd/](../../gdd/readme.md).

## Generar el disco: rectángulo acotado en (q, r)

El conjunto `{ (dq, dr) : |dq| ≤ N, |dr| ≤ N, |dq + dr| ≤ N }` es exactamente el disco (con `s` rellenado por el invariante). El paso 013 lo recorre acotando `dr` dentro de cada `dq`:

```rust
for dq in -n..=n {
    let r_min = (-n).max(-dq - n);   // esquinas fuera: |ds| > N
    let r_max = n.min(-dq + n);
    for dr in r_min..=r_max { ... }  // y saltar (0,0) si la regla lo exige
}
```

![el rectángulo en (q, r) es un rombo en pantalla: 6 esquinas caen por |ds| > N](assets/discos-y-anillos-de-rango/bounding-box-cubico.svg)

La otra variante —recorrer el cuadrado entero `[-N..N]²` y filtrar con `distancia_a(c) <= N`— produce el mismo conjunto; es más lenta (intenta (2N+1)² casillas en vez de 3N(N+1)+1) y para N ≤ 4 la diferencia no se mide. La cota `|dq| ≤ N` no es un truco: si una componente difiere en más de N, `distancia_a` ya supera N por definición del máximo.

Conviene recordar que el disco **incluye el centro**; las reglas de uso suelen querer excluirlo (la unidad ya está ahí). `obtener_todos_los_vecinos()` del código real es el anillo 1 sin centro — por eso el flanqueo nunca mira a la propia casilla ([casos frontera](../sistema_combate/flanqueo-colectivo.md)).

## Recorte por mapa: la intersección con `TableroTactico`

El disco geométrico vive en el plano infinito; las casillas que importan son las que existen en `TableroTactico.casillas` (un `HashMap`, ver [readme](readme.md)). El indicador solo debe pintarse en la **intersección**: un anillo de arquero en el borde del mapa tiene cascos que no existen, y dibujar sobre ellos significa clics que la validación del 007 rechaza (su primer chequeo es justo «la casilla existe»).

![anillo de alcance 2 recortado por el borde de un mapa irregular](assets/discos-y-anillos-de-rango/anillo-recortado-por-mapa.svg)

Con mapas irregulares (el diseño de `022` y las islas del GDD), el disco crece más rápido que el mapa: filtrar por existencia es obligatorio tanto para pintar (008/010/013) como para decidir (013: «¿hay enemigo alcanzable?»). Y un detalle de complejidad: recorrer el disco geométrico es O(N²) *independiente* del tamaño del mapa; recorrer el mapa filtrando distancia es O(|mapa|). Para N pequeño gana el disco; para «todos los objetivos posibles» sobre mapa grande, la consulta por casillas existentes.

## Referencias

- Pasos: [008](../../Parte1-Esqueleto/008-Indicadores-visuales-de-rango.md) (discos cian reactivos), [013](../../Parte1-Esqueleto/013-Sistema-combate-distancia.md) (`obtener_casillas_en_rango`, código citado arriba), [010](../../Parte1-Esqueleto/010-colisiones-bloqueo-unidades-y-combate-contextual.md) (anillos rojos sobre atacables).
- Tests: `obtener_casillas_en_rango` tiene batería propia (bloque 8 de [bateria-tests-hex-grid.md](../../tests/bateria-tests-hex-grid.md)); su primer consumidor testado es el bucle rojo de `actualizar_indicadores_rango` (bloque 4.c de [bateria-tests-render-system.md](../../tests/bateria-tests-render-system.md), doc 013 §4).
- Radio 1 como anillo de vecindad: [flanqueo-colectivo.md](../sistema_combate/flanqueo-colectivo.md) (no se redibuja aquí).
- Por qué la distancia es la cota correcta (métrica, ruta óptima sin rodeos): [desigualdadTriangular.md](desigualdadTriangular.md).
- El redondeo que nunca debe mentir sobre estas distancias: [redondeo-cubico-y-picking.md](redondeo-cubico-y-picking.md).
- Cifras de diseño (radios de ataque, PA): [GDD](../../gdd/readme.md); aquí solo la geometría del área.
