# Deriva Acumulada en la Aritmética de Desplazamientos

En un juego de turnos hexagonal, la **deriva acumulada** (*accumulated drift*) es el error progresivo de posición que ocurre al sumar vectores de movimiento directamente sobre **coordenadas de filas y columnas (`col, row`)** o al redondear coordenadas de pantalla en cada turno, en lugar de operar con **coordenadas cúbicas (`q, r, s`)**.

## Diagrama Comparativo

![Deriva en coordenadas Offset vs. precisión en coordenadas Cúbicas](assets/deriva-hexagonal.svg)

---

## 1. ¿Por qué ocurre la deriva?

En una cuadrícula hexagonal almacenada como matriz rectangular (*offset coordinates*, como `odd-r`), las filas pares e impares están desplazadas media casilla en zigzag. Esto provoca dos tipos de error si no usas coordenadas cúbicas:

1. **Inconsistencia de paridad (zig-zag):**
   El vector para avanzar en una misma dirección diagonal cambia según la fila en la que te encuentres:
   * Desde una **fila par** (`row = 2`), moverse al Noreste suma `(+1, -1)`.
   * Desde una **fila impar** (`row = 1`), moverse al Noreste suma `(0, -1)`.
   Si un algoritmo suma un vector fijo sin recalcular la paridad paso a paso, acumula un **desfase lateral de 1 casilla cada dos movimientos**.

2. **Error de redondeo en punto flotante (`float`):**
   Si calculas movimientos o líneas de visión usando coordenadas de pantalla `(x, y)` (con $\sqrt{3}/2$) y conviertes de vuelta a casilla en cada paso, los decimales residuales se acumulan y hacen que la trayectoria "derive" hacia una casilla vecina equivocada.

---

## 2. Cómo eliminarla por completo

* **Lógica 100% en enteros cúbicos (`q, r, s`) o axiales (`q, r`):**
  En el espacio cúbico, el tablero es un plano lineal perfecto. Moverse al Noreste es **siempre `(+1, -1, 0)`** sin importar en qué casilla estés. Puedes encadenar miles de movimientos sumando enteros y la deriva será **0**.
* **Renderizado desacoplado:**
  Guarda las posiciones de unidades, rangos y rutas exclusivamente en enteros cúbicos; convierte a coordenadas de pantalla `(x, y)` únicamente en el paso final para dibujar el sprite.
* **Líneas de visión sin acumulación:**
  Para trazar disparos o líneas de visión entre dos casillas, interpola siempre desde el origen hasta el destino aplicando `cube_round()` sobre la recta completa, nunca encadenando redondeos paso a paso.
