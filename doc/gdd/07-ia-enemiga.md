# 07 — IA enemiga y navegación

> Pasos de origen: 020 (A*), 023 (IA enemiga), 022 (mapa que explora la IA), 042 (la IA también anima sus rutas)

⚠️ Estado (2026-12-20, plan 094): **020 (A*), 021 (previsualización) y 023 (IA enemiga) implementados ✅**; 022 (generación procedural) ✅ — las 9 zonas seguras del GDD 01 ya están en `render_system` (plan 094; antes 5). El crate `pathfinding = 4.17.0` está en `Cargo.toml` ✅.

## 🧭 Pathfinding A* (020)

Un clic en una casilla lejana mueve a la unidad **en un solo clic** siguiendo la ruta óptima calculada con A* (crate `pathfinding`), respetando PA disponibles y rodeando obstáculos.

- **Costes de entrada por casilla** (el A* busca la ruta más *barata*, no la más corta):

| Terreno | Coste |
|---|---|
| Llanura | **1 PA** |
| Bosque | **2 PA** despejado / **3 PA** con lluvia (se embarra) |
| Montaña | **2 PA** |
| Agua | `None` — infranqueable |

- Unidades aliadas y enemigas ocupan casillas: el A* las rodea (`HashSet` de casillas ocupadas).
- Heurística: `distancia_a(&destino)` (distancia hexagonal exacta — admisible porque el coste mínimo por paso es 1).
- Casos de fallo con aviso: ruta válida pero impagable («🚫 Ruta válida (X PA necesarios), pero solo tienes Y PA»), sin camino («⛔ No existe ningún camino posible»).
- Implementación: `obtener_coste_movimiento(terreno, clima) -> Option<u32>` y `calcular_ruta_hexagonal(inicio, destino, tablero, entorno, ocupadas) -> Option<(Vec<HexCoord>, u32)>` en `src/pathfinding_system.rs`.
- **Previsualización de ruta** (021): al pasar el cursor, puntos A* bajo el ratón — **verde** si la paga, **naranja** si existe pero no le alcanzan los PA; radios 0.18/0.28 × `RADIO_HEXAGONO`, Z = 6.0; solo recalcula al cambiar de hexágono (recurso `HexagonHoverActual`); nada de ruta en turnos de IA ni sobre la propia unidad.

![ruta óptima bordeando el lago con su previsualización](assets/07-ia/ruta-a-estrella.svg)

## 🤖 IA enemiga (023)

Las unidades con `bando_jugador == false` juegan solas. Un pulso cada **0.6 s** (temporizador `TemporizadorIA`, para que el jugador vea qué hace la IA) ejecuta esta regla de tres prioridades:

1. **Atacar** — si hay un aliado del jugador dentro de su `rango_efectivo` (que respeta noche/niebla), elige el de **menos vida** (remate), gasta **1 PA** y emite `EventoAtaque`.
2. **Avanzar con A*** — sin objetivo a tiro, va al aliado más cercano: calcula rutas a todos sus hexágonos vecinos, elige la de menor coste y avanza paso a paso mientras PA lo permitan, descontando el coste real por terreno/clima.
3. **Fin de turno** — agotó PA o no puede hacer nada útil: emite `EventoFinTurno`.

Comportamiento emergente buscado (ejemplos del diseño):
- Un orco a 5 casillas cruza el mapa bordeando el lago (2 PA = 2 pasos por pulso… tantos pulsos como PA).
- Un arquero enemigo (rango 2) avanza 1 paso y en el siguiente pulso dispara.
- En **Ronda 4** llega la Noche y su `rango_efectivo` cae a 1 → pasa a cuerpo a cuerpo (la IA se adapta al entorno, ver 06).

La IA no usa habilidades especiales (💡 futuro) y se congela fuera del estado `EnCombate` (ver 08).

![las tres prioridades de la IA en cada pulso](assets/07-ia/ia-prioridades.svg)

## Conexiones

- El mismo motor A* de 020 lo consumen el movimiento del jugador (02/09), la IA (023) y la animación de rutas (042, con `skip(1)` del origen).
- La generación procedural (01) le da los mapas con lagos y cordilleras que la IA debe bordear; los costes de terreno comparten origen con los bonos de defensa (bosque +5 / montaña +8, ver 03/06).
