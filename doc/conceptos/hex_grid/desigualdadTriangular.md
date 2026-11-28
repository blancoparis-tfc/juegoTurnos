# Desigualdad Triangular en un Tablero Hexagonal

En una cuadrícula hexagonal con coordenadas cúbicas ($q + r + s = 0$), la **desigualdad triangular** establece que el número mínimo de pasos para ir de una casilla $A$ a una casilla $C$ nunca es mayor que hacer una parada intermedia en una casilla $B$:

$$\text{dist}(A, C) \le \text{dist}(A, B) + \text{dist}(B, C)$$

A diferencia de la geometría tradicional (donde casi siempre se cumple el $<$ estricto), en un tablero hexagonal es muy frecuente que **ambos lados sean exactamente iguales ($=$)**, ya que existen múltiples rutas óptimas en zigzag hacia el mismo destino.

---

## Diagrama Comparativo: Ruta Óptima vs. Rodeo

![Desigualdad triangular en tablero hexagonal](assets/desigualdadTriangular.svg)


---

## Análisis de los dos casos

* **Distancia directa ($A \to C$):** Desde $(0, 0, 0)$ hasta $(3, -2, -1)$, la mayor diferencia absoluta entre ejes es $\max(|3|, |-2|, |-1|) = \mathbf{3\text{ pasos}}$.
* **Caso 1 — Parada óptima en $B_1(1, -1, 0)$:**
  * $\text{dist}(A, B_1) = 1$
  * $\text{dist}(B_1, C) = 2$
  * **Resultado:** $1 + 2 = \mathbf{3}$. Como $B_1$ avanza hacia el destino sin alejarse en ningún eje, se cumple la igualdad ($\text{dist}(A, C) = \text{dist}(A, B_1) + \text{dist}(B_1, C)$).
* **Caso 2 — Rodeo por $B_2(0, +1, -1)$:**
  * $\text{dist}(A, B_2) = 1$
  * $\text{dist}(B_2, C) = 3$ *(el tramo final en rojo muestra el camino mínimo de 3 pasos desde $B_2$ hasta $C$)*
  * **Resultado:** $1 + 3 = \mathbf{4} > 3$. Dar un paso hacia $+r$ cuando el destino requiere $-r$ desperdicia un turno.

---

## Importancia en el desarrollo de videojuegos

1. **Garantía de optimalidad en Pathfinding (A\*):** Al cumplir la desigualdad triangular, la distancia cúbica actúa como una **heurística consistente (monótona)**. Esto asegura que cuando el algoritmo A\* visita una casilla por primera vez, ya encontró la ruta más corta posible hacia ella y nunca tendrá que reevaluarla.

2. Poda rápida de rangos y áreas de efecto: Si una unidad tiene $M$ puntos de movimiento y un ataque de alcance $R$, cualquier objetivo cuya distancia directa sea mayor que $M + R$ queda descartado al instante sin ejecutar búsquedas de caminos.
3. 
3. Detección temprana de interacciones: Permite comprobar si dos áreas circulares (radios de visión, auras o explosiones) se solapan comparando la distancia entre sus centros contra la suma de sus radios.

### Nota sobre el trazado del rodeo (\(B_2 \to C\)):
En el diagrama, la ruta roja discontinua dibuja el camino mínimo real de **3 pasos** desde \(B_2(0, +1, -1)\) hasta \(C(3, -2, -1)\) pasando por \((1, 0, -1)\) y \((2, 0, -2) \to (3, -1, -2)\) *(nota: en el último paso de \((2, 0, -2)\) a \((3, -2, -1)\) el tramo pasa por \((3, -1, -2)\))*, sumando exactamente **1 paso** de \(A\) a \(B_2\) + **3 pasos** de \(B_2\) a \(C\) = **4 pasos totales**.

<FollowUp>
Si quieres seguir ampliando tu documentación técnica, dime si necesitas:
* El **código fuente** (en C#, Python o TypeScript) de la función de distancia y búsqueda A\* usando esta heurística
* Un diagrama SVG adicional que muestre el **"diamante" de todas las casillas óptimas** entre \(A\) y \(C\)
* Adaptar el SVG a **tema claro** si planeas exportar el Markdown a PDF
</FollowUp>
