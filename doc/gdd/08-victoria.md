# 08 — Victoria, derrota y ciclo de mapas

> Pasos de origen: 027 (condiciones y estados), 028 (reinicio de mapa), 022 (semilla por nivel), 029 (tienda en victoria)

✅ La máquina de estados y el fin de batalla (027) están implementados (`src/battle_end_system.rs`, plan 089): detección reactiva, victoria con +100 Oro y auto-guardado, derrota sin premio, cartel en OnEnter/OnExit y ENTER/F9. 📝 El ciclo de mapas (028) y la pantalla de Victoria con tienda (029) siguen diseñados sin implementar.

## 🏁 Máquina de estados de partida

Estado `EstadoPartida` (Bevy `States`), por defecto `EnCombate`:

- **Detección reactiva**: `verificar_fin_batalla` solo corre cuando una unidad es eliminada (`RemovedComponents<Unidad>`), no cada frame.
- **Derrota**: `aliados_vivos == 0` → estado `Derrota`. Cartel «DERROTA TÁCTICA» con salida: `[F9]` carga la última partida guardada.
- **Victoria**: `enemigos_vivos == 0` → estado `Victoria`. Recompensa **+100 Oro**, `nivel_mapa_actual += 1` en `DatosCampana` y **guardado automático** (`EventoGuardarCampana` → `campana_guardada.ron`).
- Al salir de `EnCombate`, todos los sistemas de clic/movimiento/turno/IA/combate/habilidades quedan pausados con `run_if(in_state(EstadoPartida::EnCombate))`.
- Carteles centrados a pantalla completa (título 38 pt, subtítulo 18 pt, padding 32, radio 12; victoria dorado sobre verde oscuro `srgba(0.06,0.16,0.10,0.92)`, derrota rojo sobre `srgba(0.18,0.06,0.06,0.92)`).
- `ENTER` (solo en `Victoria`) avanza al siguiente campo de batalla. Durante el cartel, clics y Espacio están bloqueados.

![máquina de estados y ciclo de mapas](assets/08-victoria/maquina-estados.svg)

## 🔁 Ciclo de mapas (028)

Al pulsar `ENTER`, en `OnExit(Victoria)` con orden estricto `.chain()`:

1. Limpiar cartel.
2. `limpiar_y_preparar_siguiente_mapa`: despawn de casillas (marcador `CasillaMapaVisual`) y de unidades con `despawn()` (en Bevy 0.20 arrastra recursivamente a los hijos: se llevan sus barras de vida hijas); los supervivientes se **vuelcan a `ejercito_reserva`** con curación de descanso **`+30 PV`** `(vida+30).min(vida_max)` y se renombran `Veterano #N`.
3. `dibujar_tablero_inicial` con la semilla del nuevo nivel: `semilla = (nivel + 1) × 1042` (Nivel 1 → 1042, Nivel 2 → 3126).
4. `desplegar_desde_reserva` (veteranos + nueva oleada enemiga escalada, ver 05).
5. `calcular_linea_de_tiempo` reinicia la iniciativa.

Resets globales garantizados: `EntornoBatalla` (`ronda_actual = 1`, Día, Despejado) y `ColaIniciativa` (orden vacío, índice 0).

## 💰 Qué pasa en la pantalla de Victoria

Antes de `ENTER` puede usarse la tienda de campaña con teclas `1/2/3` (ver 05-economia). Nada más: el bucle es victoria → tienda opcional → ENTER → mapa nuevo.

## Números fijos del diseño

| Concepto | Valor |
|---|---|
| Recompensa de victoria | **+100 Oro** |
| Curación entre batallas | **+30 PV** (tope vida máxima) |
| Semilla de mapa | `(nivel_mapa_actual + 1) × 1042` |
| Radio del tablero estándar | 4 → **61 hexágonos** |
| Progresión enemiga | ver tabla de oleadas en 05-economia |

Fuera de alcance (ver 12): objetivos tácticos alternativos de victoria — hoy la victoria es aniquilación pura.
