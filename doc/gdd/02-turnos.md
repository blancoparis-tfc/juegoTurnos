# 02 — Sistema de turnos

> Pasos de origen: 003 (cola de iniciativa y PA), 007 (movimiento por clic), 009 (fin de turno/ronda), 011 (limpieza de cola por muertes), 023 (la IA consume el mismo ciclo)

## ⏳ Cola de iniciativa (003) ✅

- Al empezar el combate, `calcular_linea_de_tiempo` ordena **todas las unidades de mayor a menor `velocidad`** y `indice_actual = 0` (actúa primero la más rápida). ✅
- Solo la **unidad activa** puede actuar (acceso vía `query.get_mut(entidad_activa)`). ✅
- Debe ejecutarse **antes** que el movimiento y el resto de sistemas de turno (orden de schedules). ✅ `calcular_linea_de_tiempo` corre en `Startup` (encadenado, plan 041), antes que cualquier `Update`.

![cola de iniciativa con el índice actual](assets/02-turnos/cola-iniciativa.svg)

## ⚡ Puntos de Acción (PA)

| Regla | Valor |
|---|---|
| PA por unidad por turno | **2** (`PuntosAccion { actuales: 2, maximos: 2 }`) |
| Coste de mover 1 casilla | **1 PA** (fase esqueleto; con A* de 020 el coste es por casilla según terreno, ver 07) |
| Coste de atacar | **1 PA** (004/023) |
| Recarga | todas las PA al máximo en el cierre de ronda global |

## 🖱️ Movimiento y validación (003 → 007)

- ✅ El clic emite `EventoOrdenMovimiento { destino }` (`detectar_clic_tablero`) y `sistema_movimiento_tactico` valida **tres condiciones en orden**: (1) la casilla existe en `TableroTactico`, (2) está a distancia exacta **1**, (3) hay ≥1 PA. Si falla cualquiera, no se gasta nada.
- El movimiento solo toca la lógica (`PosicionHex`), nunca el `Transform` — la animación visual es otro sistema (042).
- (020 amplía luego el paso a paso a rutas A* de un clic con coste por terreno; la dependencia `pathfinding` sigue sin usarse.)

## 🔁 Fin de turno y ciclo de ronda (009) ✅

- **`Espacio`** = terminar el turno de la unidad activa → `EventoFinTurno` → `gestionar_avance_turno` sube `indice_actual` (plan 038).
- Cuando `indice_actual ≥ len(orden_unidades)` la cola entera actuó: se resetea a 0 y se emite **`EventoFinRondaGlobal`**, que dispara en cadena: economía de ronda (ver 05, plan 040), recarga de PA y avance del entorno (ver 06, `actualizar_entorno_ronda`).
- La economía **no** corre cada frame: solo reacciona al cierre de ronda. ✅
- Durante turnos de la IA, `Espacio`/clics quedan inertes: la IA misma emite `EventoFinTurno` al agotar PA (023, sigue 📝).

![ciclo de ronda: del turno individual al cierre global](assets/02-turnos/ciclo-ronda.svg)

## 🧹 Limpieza de cola por muertes (011) ✅

`limpiar_cola_iniciativa` escucha `EventoUnidadEliminada`, retira a la víctima de `orden_unidades` y reajusta `indice_actual` con tres reglas exactas (evita *index out of bounds* y «turnos fantasma»):

| Situación | Ajuste |
|---|---|
| La víctima actuaba **antes** que la unidad activa (`pos < indice`) | `indice_actual −= 1` (la lista se corre a la izquierda) |
| La cola queda vacía | `indice_actual = 0` y nada más |
| El índice se sale (`indice ≥ len`) — murió la última o la que tenía el turno | `indice_actual = 0` **y se emite `EventoFinRondaGlobal`** (recarga PA de supervivientes) |

Ejemplo del diseño con cola `[Héroe, Orco, Soldado]`: Héroe (0) mata Orco (1) → el índice sigue en 0; Soldado (2) mata Héroe (0) → índice pasa a 1; Soldado (2) muere en su propio turno → índice 0 + fin de ronda global.

![las tres reglas de reajuste de índice](assets/02-turnos/limpieza-cola.svg)

**Orden canónico de `Update`** fijado por los docs (010/017): `detectar_clic_tablero → detectar_input_fin_turno → gestionar_avance_turno → sistema_movimiento_tactico → sistema_economia_ronda → procesar_combate → procesar_subida_nivel → limpiar_cola_iniciativa → gestionar_bajas → sincronizar_visuales_unidades → actualizar_indicadores_rango → actualizar_entorno_ronda → detectar_input_guardado → sistema_guardar_campana → sistema_cargar_campana → actualizar_hud_tactico` (más IA, cámara, VFX y tienda en turnos propios). Hoy coincide con el registro de `main.rs` — quince sistemas en tupla suelta y la excepción explícita `procesar_subida_nivel.after(procesar_combate)` (el orden implícito de la tupla es la deuda 2 del mapa de arquitectura).

## Controles del ciclo

| Entrada | Acción |
|---|---|
| Clic izquierdo | mover / atacar (ver 03: el mismo clic decide según la casilla) |
| `Espacio` | fin del turno actual |
| `H` | habilidad especial de la unidad activa (ver 03) |
