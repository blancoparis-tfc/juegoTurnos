# bioma — la clase táctica del terreno

Un **bioma** es lo que el juego llama la clase de terreno de una casilla: en código `TipoTerreno`
(`src/hex_grid.rs`), guardado casilla a casilla en `TableroTactico.casillas`
(`HashMap<HexCoord, TipoTerreno>`, no una matriz — ver [hex_grid](../hex_grid/readme.md)). No es
decoración: cada bioma es una clase táctica con coste de entrada, cobertura defensiva y, a veces,
infranqueabilidad. El mismo dato alimenta tres sistemas: el movimiento (costes en PA), el combate
(cobertura y altura) y el render (malla y color de la casilla).

![pipeline de la semilla al bioma](assets/readme/pipeline-generacion.svg)

## Las cinco clases

Cifras canónicas del [GDD 01](../../gdd/01-tablero-y-mundo.md); el código actual coincide (tabla de
costes en `obtener_coste_movimiento` y cobertura en `obtener_bono_defensa_terreno`, verificadas en
las baterías de `pathfinding_system` y `environment_system`):

| Bioma | Coste de entrada | Cobertura | Rol táctico |
|---|---:|---:|---|
| Llanura | 1 PA | — | terreno de despliegue obligado; el paso más barato |
| Bosque | 2 PA (3 PA con lluvia) | +5 Defensa | cobertura; el único coste que depende del clima |
| Montaña | 2 PA | +8 Defensa | elevación: bono de altura al atacar desde ella |
| Casa | 1 PA | — | renta de 10 Oro por ronda en economía de campaña |
| Agua | **infranqueable** | — | lago/río de los mapas procedurales; barrera para el A* |

Detalle importante: **la oleaje procedural sólo genera cuatro biomas** (Llanura, Bosque, Montaña,
Agua). La **Casa** no sale de las ondas: es terreno de campaña/mapas guionizados (economía), y el
generador la ignora a propósito.

## De dónde vienen los biomas

- **Mapas de campaña**: generación procedural por ondas sinusoidales sobre la semilla del nivel
  (paso [022](../../Parte2-motor-ia/022-generacion-procedural-mapas.md)); la teoría de las ondas y
  los umbrales vive en [generacion-procedural.md](generacion-procedural.md).
- **Tablero de pruebas 3×3** (`dibujar_tablero_inicial` en `main.rs`): Llanura forzada con una
  única Montana en `(0,1)` — el andamiaje del render, no un mapa.
- **Visuales**: hoy colores provisionales (llanura verde `srgb(0.35,0.55,0.30)`, colina/montaña
  marrón `srgb(0.55,0.45,0.30)` en `render_system`); el objetivo son las losetas Kenney del pack
  hexagonal con variantes por bioma (docs [020](../../todo/opencode/020-2026-11-30-kenney-hexagon-pack.md)
  y 048).

## Cómo afectan al resto del motor

- **Movimiento**: la tabla terreno × clima la fija `obtener_coste_movimiento`; el Agua devuelve
  `None` y el A* la trata como casilla no expandible (batería de
  [`pathfinding_system`](../../tests/bateria-tests-pathfinding-system.md)).
- **Combate**: la cobertura defensiva y el bono de altura viven en `environment_system` y
  `combat_system` (GDD 01 y 03; baterías de combate y entorno).
- **Render**: el color de la malla por casilla y la previsualización de ruta pintan sobre el
  bioma; el clima embarrado cambia el color de la ruta (bloque 5 de la batería de
  [`render_system`](../../tests/bateria-tests-render-system.md)).
- **Generación**: las zonas de despliegue del GDD (9 coordenadas) se fuerzan a Llanura antes que
  la onda, para que el despliegue nunca nazca sobre agua.

## Documentación de esta carpeta

| Documento | De qué trata |
|---|---|
| [generacion-procedural.md](generacion-procedural.md) | Las ondas sinusoidales, las fases de la semilla, las bandas de umbrales y por qué el mapa sale orgánico |
| [../../tests/bateria-tests-map-generator.md](../../tests/bateria-tests-map-generator.md) | La batería de tests del generador (`map_generator::tests`), con diagramas test a test |