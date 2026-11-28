# El Invariante en Tableros Hexagonales (Coordenadas Cúbicas)

En un juego de turnos basado en una cuadrícula hexagonal, representar posiciones 2D mediante **coordenadas cúbicas** $(q, r, s)$ simplifica enormemente operaciones como calcular distancias, obtener vecinos o rotar piezas.

## 1. ¿Qué es el invariante?

Un **invariante** es una propiedad matemática que debe cumplirse siempre antes y después de cualquier operación válida sobre una estructura de datos.

Para las coordenadas cúbicas de un hexágono, el invariante fundamental es:

$$q + r + s = 0$$

* **¿Por qué existe?** Un tablero es bidimensional (2 grados de libertad), pero usamos 3 coordenadas. La ecuación $q + r + s = 0$ restringe los puntos del espacio 3D a un único plano diagonal donde viven todos los hexágonos válidos.
* **¿Qué pasa si se rompe?** Si $q + r + s \neq 0$, la coordenada deja de corresponder a una casilla real del tablero.

---

## 2. Representación Visual del Tablero

![Tablero Hexagonal e Invariante Cúbico](assets/tablero_hexagonal_invariante.svg)

---

## 3. ¿Por qué sumar un vector de dirección mantiene el invariante?

Cada uno de los **6 vectores de dirección** hacia los hexágonos adyacentes cumple también la condición de sumar `0`:

| Dirección | Vector $(\Delta q, \Delta r, \Delta s)$ | Suma $(\Delta q + \Delta r + \Delta s)$ |
| :--- | :---: | :---: |
| **Este (E)** | `( 1,  0, -1)` | `1 + 0 - 1 = 0` |
| **Noreste (NE)** | `( 1, -1,  0)` | `1 - 1 + 0 = 0` |
| **Noroeste (NO)** | `( 0, -1,  1)` | `0 - 1 + 1 = 0` |
| **Oeste (O)** | `(-1,  0,  1)` | `-1 + 0 + 1 = 0` |
| **Suroeste (SO)** | `(-1,  1,  0)` | `-1 + 1 + 0 = 0` |
| **Sureste (SE)** | `( 0,  1, -1)` | `0 + 1 - 1 = 0` |

Al sumar una coordenada válida $H = (q, r, s)$ con un vector de dirección $D = (\Delta q, \Delta r, \Delta s)$:

$$(q + \Delta q) + (r + \Delta r) + (s + \Delta s) = (q + r + s) + (\Delta q + \Delta r + \Delta s) = 0 + 0 = 0$$

---

## 4. Implementación y Tests en Rust

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hex {
    pub q: i32,
    pub r: i32,
    pub s: i32,
}

pub const DIRECCIONES: [Hex; 6] = [
    Hex { q: 1, r: 0, s: -1 },  // Este
    Hex { q: 1, r: -1, s: 0 },  // Noreste
    Hex { q: 0, r: -1, s: 1 },  // Noroeste
    Hex { q: -1, r: 0, s: 1 },  // Oeste
    Hex { q: -1, r: 1, s: 0 },  // Suroeste
    Hex { q: 0, r: 1, s: -1 },  // Sureste
];

impl Hex {
    pub fn new(q: i32, r: i32, s: i32) -> Self {
        debug_assert_eq!(q + r + s, 0, "Invariante violado: q + r + s debe ser 0");
        Self { q, r, s }
    }

    pub fn es_valido(&self) -> bool {
        self.q + self.r + self.s == 0
    }

    /// Sumar un vector de dirección a una coordenada válida mantiene el invariante.
    pub fn vecino(self, dir: Hex) -> Self {
        Self::new(self.q + dir.q, self.r + dir.r, self.s + dir.s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod vecino {
        use super::*;

        #[test]
        fn mantiene_invariante_en_todas_las_direcciones() {
            let origen = Hex::new(2, -1, -1);
            assert!(origen.es_valido());

            for dir in DIRECCIONES {
                let destino = origen.vecino(dir);
                assert!(
                    destino.es_valido(),
                    "El vecino {:?} rompió el invariante q + r + s == 0",
                    destino
                );
            }
        }
    }
}
```
