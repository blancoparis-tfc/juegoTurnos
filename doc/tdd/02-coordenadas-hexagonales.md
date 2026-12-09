# 02 — Coordenadas hexagonales

`src/hex_grid.rs` es matemática pura: no conoce componentes ni sistemas (solo
importa `bevy::math::Vec2` para las dos vías de proyección). La teoría completa
(vértices, redondeo cúbico, discos y anillos) vive en
[`doc/conceptos/hex_grid/`](../conceptos/hex_grid/readme.md); aquí solo el
inventario de lo implementado y cómo lo consumen el resto de módulos.

![Las dos vías entre casilla y píxel](assets/02-coordenadas-hexagonales/flujo-coordenadas.svg)

## `HexCoord` y su invariante

```rust
pub struct HexCoord { pub q: i32, pub r: i32, pub s: i32 }
```

- **Invariante `q + r + s = 0`**: el constructor `HexCoord::new(q, r)` (`:43`)
  calcula `s = -(q + r)` automáticamente, así que ninguna instancia puede romperlo.
  Verificado en rejilla −5..=5 (`invariante_se_mantiene_en_rejilla`).
- Deriva `Debug, Clone, Copy, PartialEq, Eq, Hash` — el `Hash` es lo que permite
  usarla como clave del `HashMap` de `TableroTactico` (test
  `coordenadas_iguales_funcionan_como_clave_de_hashmap`).

## API implementada

| Miembro | Línea | Qué hace | Quién lo usa |
|---|---|---|---|
| `new(q, r)` | `:43` | Constructor seguro (calcula `s`) | spawns de `main.rs`, tests, `dibujar_tablero_inicial` |
| `distancia_a(&destino)` | `:51` | Distancia cúbica: `máximo(|dq|, |dr|, |ds|)`, sin raíces | `sistema_movimiento_tactico` (porta 2), combate (rango de flanqueo) |
| `obtener_vecino(direccion)` | `:60` | El vecino en la dirección 0–5 (envuelve con `% 6`) | tests; la base de los anillos |
| `obtener_todos_los_vecinos()` | `:68` | Los 6 vecinos en orden direccional | `verificar_flanqueo_colectivo`, `actualizar_indicadores_rango` |
| `VECINOS_DIRECCIONALES` | `:75` | Tabla fija de los 6 desplazamientos (0 NE … 5 NO) | única fuente de verdad de la geometría |
| `a_pixel(radio)` | `:97` | Hex → píxel: `x = R·√3·(q + r/2)`, `y = −R·1.5·r` (pointy-top) | `configurar_escena`, `dibujar_tablero_inicial`, `sincronizar_visuales_unidades`, indicadores |
| `desde_pixel(píxel, radio)` | `:126` | Píxel → hex: inversa de `a_pixel` + redondeo cúbico, `O(1)` | `detectar_clic_tablero` (picking) |
| `redondeo_cubico` (privado) | `:156` | Corrige el eje de mayor error sin romper el invariante | solo `desde_pixel` |
| `obtener_casillas_en_rango(alcance)` | `:185` | Disco de radio `alcance` **sin el centro**: rectángulo acotado en (q, r) con `distancia_a ≤ N` | bucle rojo de `actualizar_indicadores_rango` (doc 013 §4); bloque 8 de tests |
| `impl Add for HexCoord` | `:215` | Suma vectorial componente a componente | `obtener_vecino`, rutas futuras |

La resta (`-`), la multiplicación escalar y `rotar_90_grados` **no** están
implementadas (pendientes en `TODO.md`).

## Las dos vías

1. **Lógica → pantalla**: `PosicionHex` → `a_pixel(RADIO_HEXAGONO)` → `Transform`
   del `Mesh2d`. Es lineal y proporcional al radio (tests de los bloques 6):
   cambiar el radio solo hace zoom.
2. **Pantalla → lógica**: clic en píxeles de ventana →
   `viewport_to_world_2d` (trabajo de `detectar_clic_tablero`) →
   `desde_pixel` → `EventoOrdenMovimiento`. El redondeo cúbico garantiza que el
   resultado siempre cumpla el invariante, incluso sobre aristas y vértices
   (bloque 7, con barrido de 1936 puntos).

**Cifra del código actual**: `RADIO_HEXAGONO = 50.0` (`render_system.rs:20`),
frente a los **40 px** del GDD (`doc/gdd/01-tablero-y-mundo.md`, nota «Decisión de
número»). Como el radio es solo zoom, la ida y vuelta funciona con cualquiera —
por eso los tests usan 50 y 15 a la vez.

## Verificación

37 tests en [la batería de hex-grid](../tests/bateria-tests-hex-grid.md):
distancia (síntesis, simetría, desigualdad triangular agotada sobre 6859 tríos),
vecinos (ida y vuelta, envoltura, suma cero de los 6 vectores), invariante,
clave de HashMap, los bloques 6–7 de proyección y el bloque 8 del disco de
rango (`obtener_casillas_en_rango`).