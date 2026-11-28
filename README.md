# Hex Tactics

Un motor de juego táctico basado en hexágonos construido con Rust y Bevy.

## Descripción

Hex Tactics es un framework para juegos por turnos que utiliza coordenadas hexagonales cubicas para representar el tablero. El proyecto está diseñado para ser eficiente, modular y fácil de integrar en aplicaciones más grandes.

## Características

- **Sistema de coordenadas hexagonales**: Implementación robusta basada en coordenadas cubicas (q, r, s).
- **Cálculo de distancias optimizado**: Algoritmo sin raíces cuadradas para evaluaciones rápidas de rango.
- **Operadores sobrecargados**: Suma vectorial de coordenadas usando el operador `+`.
- **Manejo eficiente de memoria**: Uso de `HashMap` para almacenar solo las casillas ocupadas, ideal para mapas irregulares.
- **Integración con Bevy**: Motor gráfico y de juego modular para renderizado y lógica de juego.

## Estructura del Proyecto

```
juegoTurnos/              # raíz del repo = crate Rust
├── Cargo.toml          # Configuración del proyecto Rust
├── src/
│   ├── main.rs         # Punto de entrada principal (configuración de Bevy)
│   ├── hex_grid.rs     # Lógica central de coordenadas hexagonales
│   └── game_systems.rs # Componentes, recursos y sistemas de turnos
├── doc/                # Guía de construcción paso a paso
└── README.md           # Este archivo
```

## Dependencias

- **Bevy 0.20.1**: Motor de juego para renderizado y gestión de recursos.
- **pathfinding 4.11**: Algoritmos de búsqueda de caminos (A*, Dijkstra, etc.).
- **serde 1.0 + ron 0.8**: Serialización/deserialización para guardar y cargar juegos.

## Compilación y Ejecución

```bash
# Compilar en modo desarrollo
cargo build

# Ejecutar el juego
cargo run

# Compilar en modo release (optimizado)
cargo build --release
```

## Arquitectura

### Coordenadas Hexagonales Cubicas

El sistema utiliza coordenadas cubicas donde:
- `q + r + s = 0` (invariante matemático)
- Cada casilla hexagonal se representa con tres valores enteros.

```rust
pub struct HexCoord {
    pub q: i32,
    pub r: i32,
    pub s: i32,
}
```

### Operaciones Clave

1. **Creación segura**: El constructor calcula automáticamente `s` para mantener la invariante.
   ```rust
   HexCoord::new(q, r)  // Crea una nueva coordenada con s = -(q + r)
   ```

2. **Cálculo de distancias**: Distancia en pasos hexagonales (sin raíces cuadradas).
   ```rust
   coord.distancia_a(&otra_coord)  // Devuelve u32
   ```

3. **Suma vectorial**: Operador `+` sobrecargado para moverse entre casillas.
   ```rust
   let nueva_pos = posicion_actual + desplazamiento
   ```

### Direcciones Hexagonales

Seis direcciones fijas para movimiento en hexágonos:
```rust
const VECINOS_DIRECCIONALES: [HexCoord; 6] = [
    HexCoord { q: 1,  r: 0,  s: -1 }, // Noreste
    HexCoord { q: 1,  r: -1, s: 0  }, // Este
    HexCoord { q: 0,  r: -1, s: 1  }, // Sureste
    HexCoord { q: -1, r: 0,  s: 1  }, // Suroeste
    HexCoord { q: -1, r: 1,  s: 0  }, // Oeste
    HexCoord { q: 0,  r: 1,  s: -1 }, // Noroeste
];
```

## Tablero Táctico

Estructura para representar el mundo del juego:
- **Almacenamiento eficiente**: Usa `HashMap<HexCoord, TipoTerreno>` para evitar memoria desperdiciada.
- **Tipos de terreno**: Llanura, Bosque, Montana, Casa (extensible).

```rust
pub struct TableroTactico {
    pub casillas: HashMap<HexCoord, TipoTerreno>,
}
```

## Optimizaciones

- **Perfil de desarrollo optimizado**: Compilación rápida sin sacrificar rendimiento.
  ```toml
  [profile.dev]
  opt-level = 1
  
  [profile.dev.package."*"]
  opt-level = 3
  ```

## Contribuir

1. Clona el repositorio
2. Instala Rust (edición 2024 o superior)
3. Ejecuta `cargo test` para verificar los tests
4. Envía un pull request con tus mejoras

## Licencia

MIT (ver archivo LICENSE si existe en tu proyecto).
