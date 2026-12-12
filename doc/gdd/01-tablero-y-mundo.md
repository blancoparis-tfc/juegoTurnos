# 01 — Tablero y mundo

> Pasos de origen: 002 (geometría), 005 (hex→píxel), 006 (píxel→hex), 022 (generación procedural), 007 (tablero como recurso), 043–047 (niebla y minimapa)

## ⬡ Geometría del tablero (002, 005, 006)

- Hexágonos **pointy-topped** (punta arriba) en **coordenadas cúbicas `(q, r, s)`** con invariante inviolable **`q + r + s = 0`**; el constructor calcula `s = −(q + r)`, así que ningún estado inválido es representable. ✅ implementado en `src/hex_grid.rs` con 37 tests.
- **Distancia** = `max(|dq|, |dr|, |ds|)` — sin raíces cuadradas, métrica exacta de pasos hexagonales. ✅
- **6 direcciones fijas** `VECINOS_DIRECCIONALES` (0 Noreste, 1 Este, 2 Sureste, 3 Suroeste, 4 Oeste, 5 Noroeste). ✅
- Movimiento = suma vectorial de coordenadas (operador `+`). ✅

![constructor y ejes: s nunca contradice el invariante](../conceptos/hex_grid/assets/readme/invariante-constructores.svg)

![las 6 direcciones vecinas y sus parejas opuestas](../conceptos/hex_grid/assets/readme/tabla-vecinos.svg)

La geometría completa (distancia, anillos, conversión hex↔píxel) ya está diagramada en [`doc/conceptos/hex_grid/`](../conceptos/hex_grid/readme.md) — el GDD no la redibuja, solo añade la capa de diseño.

**Conversión a pantalla** (pointy-topped, radio `R`): `X = R·√3·(q + r/2)`, `Y = −R·1.5·r`. Altura del hexágono `2R`, anchura `√3·R`; las filas apilan con separación vertical `1.5R` (25 % menos que `2R`).
**Conversión inversa** (mouse picking): coordenadas fraccionarias + **redondeo cúbico** (se descarta el eje con mayor error y se recalcula desde los otros dos: `rq = −rr − rs`): un clic nunca rompe el invariante, ni a un milímetro de la esquina común a 3 casillas. ✅ la mitad matemática está implementada y testada (`desde_pixel` + `redondeo_cubico`, 8 tests del bloque 7 de la batería), el puente ventana → mundo (`viewport_to_world_2d` en `detectar_clic_tablero`, 8 tests del bloque 3 de la batería de `render_system`), el enganche en `main.rs` y el consumo de la selección (007: el clic emite `EventoOrdenMovimiento` que valida `sistema_movimiento_tactico`); la cámara existe (`Camera2d` estática del plan 041) pero le faltan paneo y zoom (024).

- Tamaño de malla dibujada: `RegularPolygon::new(RADIO_HEXAGONO × 0.94…0.95, 6)` (el 5–6 % restante es junta de separación entre casillas).
- **Capas Z canónicas de todo el juego**: terreno **0.0** → velo de niebla **2.0** → barras de vida (1.0/2.0, hijas de la ficha) → indicadores de rango **5.0** → previsualización de ruta **6.0** → fichas **10.0** → textos flotantes **20.0**.

![capas Z canónicas](assets/01-tablero/capas-z.svg)

> ⚠️ Decisión de número: los docs de la Parte 1 usan `RADIO_HEXAGONO = 50.0`; toda la Parte 5 lo fija en **40.0** (losetas 138×160 derivan de él). **Estándar GDD: 40.0 px** — los documentos 005/006 se interpretan con R = 40.0 al implementar.

## 🗺️ Almacenamiento del mundo (002, 007)

`TableroTactico { casillas: HashMap<HexCoord, TipoTerreno> }` como **recurso global**: solo existen las casillas del mapa (mapas irregulares en O(1), sin matriz desperdiciada). ✅ registrado con `init_resource` y rellenado por `dibujar_tablero_inicial` (tablero 3×3 de pruebas; los planos 041/046 lo dejaron vivo en `main.rs`).

Tipos de terreno y sus reglas combinadas (defensa desde 014/022, movimiento desde 020):

| Terreno | Coste de entrada | Cobertura defensiva | Notas |
|---|---:|---:|---|
| Llanura | 1 PA | — | terreno de despliegue obligado |
| Bosque | 2 PA (**3 PA** con lluvia) | **+5 Defensa** | |
| Montaña | 2 PA | **+8 Defensa** | elevación alta: bono de altura al atacar desde ella (03) |
| Casa | 1 PA | — | renta de **10 Oro** por ronda en economía de campaña (03) |
| Agua | **infranqueable** | — | lago/río de los mapas procedurales |

> Nota de coherencia: `TipoTerreno` del código (002) ya es `{ Llanura, Bosque, Montana, Casa, Agua }` — **Agua entró en el enum** (no se extendió el terreno) y su vado expuesto (−3 Defensa) vive en `obtener_bono_defensa_terreno` (`src/environment_system.rs`). La elevación **ya es** componente `Elevacion { Llanura=0, Colina=1, Montana=2 }` (004, con su bono de altura +15 % y derivada del terreno en `desplegar_desde_reserva`). Queda 📝 el **coste de movimiento por terreno** de la tabla (Bosque 2 PA, 3 con lluvia): hoy el paso a paso cuesta 1 PA llano y el coste por casilla llega con el A* (020).

## 🌱 Generación procedural de mapas (022) 📝

Cada batalla tiene un mapa hexagonal amplio con biomas orgánicos generados por **ondas sinusoidales deterministas por semilla** (nada de azar puro: bosques en arboledas, montañas en cordilleras, agua en lagos/ríos).

- Tamaño estándar: **radio 4 → 61 hexágonos** (radio 3 → 37 para pruebas).
- Semilla derivada de la campaña: `semilla = (nivel_mapa_actual + 1) × 1042` (nivel 1 → 1042, nivel 2 → 3126): el progreso de campaña define la topografía.
- Bioma por casilla: `valor_bioma = onda_1 + onda_2` en [−1, 1], con `onda_1 = ((qf·0.65 + fase_x).sin() + (rf·0.65 + fase_y).cos())·0.5`, `onda_2 = ((qf + rf)·0.45 − fase_x).cos()·0.35`, `fase_x = (semilla % 1000)·0.13`, `fase_y = ((semilla/1000) % 1000)·0.17`.
  Umbrales: `< −0.52` Agua · `< 0.15` Llanura · `< 0.55` Bosque · `≥ 0.55` Montaña.
- **Zonas de despliegue seguras** (fuerzan Llanura, 9 coordenadas): aliadas `(−2,3) (−1,3) (0,3) (−3,3) (1,2)`; enemigas `(2,−3) (1,−3) (3,−3) (0,−2)`.
- El tablero 3×3 (9 hexágonos) de los primeros pasos queda como **mapa de pruebas** del esqueleto, no como el mapa objetivo.

![mapa procedural de nivel 1: biomas y despliegues](assets/01-tablero/mapa-procedencial.svg)

## 🌫️ Niebla de guerra (043) 📝

Tres estados por casilla (recurso/componente `VisionCasilla { coord, estado }`), calculados por distancia a la **unidad aliada más cercana**:

| Estado | Regla | Apariencia (velo) |
|---|---|---|
| `Inexplorado` (default) | nunca vigilada | casi opaco `srgba(0.02, 0.03, 0.05, 0.94)`; oculta relieve y emboscadas |
| `Explorado` | fue visible y perdió cobertura (**nunca retrocede**: memoria) | penumbra `srgba(0.05, 0.08, 0.14, 0.55)`; se recuerda la topografía, no los enemigos |
| `Visible` | dentro del radio de visión de ≥1 aliado | sin velo; enemigos y barras de vida al descubierto |

- **Radio de visión por unidad**: día **3**, noche **2**; **+1** con `Rasgo::Distancia` (exploradores: 4/3). 💡 Variante predecesora (§3): el original trataba la visión como estadística por unidad (`Vision: U`), variable por diseño; la guía la fijó en estos radios. El bonus del explorador ya es un paso hacia la variante por unidad si algún día se adopta.
- Los enemigos fuera de todo radio se ocultan (`Visibility::Hidden`, se llevan su barra de vida hija); la transición Visible→Explorado es automática al perder cobertura.

![los tres estados de la niebla alrededor de una aliada](assets/01-tablero/niebla-tres-estados.svg)

## 🗲 Minimapa (044–047) 📝

Panel UI (no segunda cámara) anclado arriba-derecha, que comparte la niebla con el mundo:

- Contenedor **156 px** (top 54, right 16, borde 2, radio 10, fondo `srgba(0.05,0.07,0.11,0.88)`), celdas a escala **7.5** (`ESCALA_MINIMAPA`), punto de unidad 7×7 px: aliados azul `srgb(0.25,0.75,1.0)`, enemigos detectados rojo `srgb(1.0,0.25,0.25)`.
- Colores de terreno en el minimapa: Llanura `srgb(0.35,0.72,0.35)`, Bosque `srgb(0.15,0.45,0.22)`, Montaña `srgb(0.55,0.55,0.60)`, Agua `srgb(0.18,0.48,0.85)`; `Explorado` atenuado, `Inexplorado` casi negro `srgb(0.03,0.04,0.06)`.
- **Clic/arrastre en el minimapa = saltar/panear la cámara** (046), y el clic sobre él **nunca** ordena mover tropas (bloqueo anti clic-fantasma).
- **Rectángulo de encuadre** (047): viewport de la cámara proyectado al minimapa con factor 7.5/40 = **0.1875**, recortado con `Overflow::clip()`.
- **Progreso de exploración** (045): barra bajo el minimapa con % de casillas descubiertas; al 100 % → bono único **+50 Oro** por mapa (ver 05).
