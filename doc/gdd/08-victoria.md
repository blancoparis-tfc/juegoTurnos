# 08 — Victoria, derrota y ciclo de mapas

> Pasos de origen: 027 (condiciones y estados), 028 (reinicio de mapa), 022 (semilla por nivel), 029 (tienda en victoria)

✅ La máquina de estados y el fin de batalla (027) están implementados (`src/battle_end_system.rs`, plan 089): detección reactiva, victoria con +100 Oro y auto-guardado, derrota sin premio, cartel en OnEnter/OnExit y ENTER/F9. ✅ El ciclo de mapas (028) está implementado (plan 092): reset del tablero, reserva descansada (+30 PV, fatiga 0) y redepliegue solo en memoria —y desde el plan 094 la **oleada enemiga escalada** (030) nace también en el reinicio vía `generar_oleada_mapa_nuevo`, de modo que el mapa nuevo no se queda sin enemigos. ✅ La pantalla de Victoria con tienda (029) está implementada (`src/shop_system.rs`, plan 093).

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
2. `limpiar_y_preparar_siguiente_mapa`: despawn de casillas (marcador `CasillaVisual`), de unidades con `despawn()` (en Bevy 0.20 arrastra recursivamente a los hijos: se llevan sus barras de vida hijas) y de los indicadores de rango/ruta; los supervivientes se **vuelcan a `reserva_veteranos`** (`DatosCampana`) con el helper compartido `reserva_de_supervivientes`: curación de descanso **`+30 PV`** `(vida+30).min(vida_max)`, **fatiga 0** y naming de la casa («Comandante (Héroe)» / «Veterano #N»); la reserva solo se pisa si hay supervivientes. Al terminar levanta la flag `PreparandoSiguienteMapa` (anti-revictoria: el despawn de la limpieza no debe re-evaluarse como nueva victoria — `verificar_fin_batalla` la consume y se salta la evaluación del fotograma).
3. `dibujar_tablero_inicial` con la semilla del nuevo nivel: `semilla = (nivel + 1) × 1042` (Nivel 1 → 1042, Nivel 2 → 3126).
4. `generar_oleada_mapa_nuevo` (doc 030, plan 094): spawnea la oleada escalada del mapa nuevo (orco/trasgo siempre, esqueleto desde nivel 2, caudillo desde nivel 3; tope 4) para que el tablero no nazca sin enemigos —`verificar_fin_batalla` solo se dispara con bajas y un tablero vacío nunca podría declarar la victoria.
5. `desplegar_reserva_en_tablero` (núcleo **solo-memoria**, plan 092): redepliega los veteranos descansados sin que el `.ron` de la victoria —escrito sin curación— los pise.
6. `calcular_linea_de_tiempo` reinicia la iniciativa.

Resets globales garantizados: `TableroTactico` (se vacía en el reset y lo vuelve a rellenar el paso 3), `EntornoBatalla` (`ronda_actual = 1`, Día, Despejado) y `ColaIniciativa` (orden vacío, índice 0).

## 💰 Qué pasa en la pantalla de Victoria

Antes de `ENTER` puede usarse la tienda de campaña con teclas `1/2/3` (ver 05-economia). Nada más: el bucle es victoria → tienda opcional → ENTER → mapa nuevo.

## Números fijos del diseño

| Concepto | Valor |
|---|---|
| Recompensa de victoria | **+100 Oro** |
| Curación entre batallas | **+30 PV** (tope vida máxima) |
| Fatiga tras el descanso | **0** (los veteranos redepliegan frescos; el snapshot del guardado sí lleva fatiga 1) |
| Semilla de mapa | `(nivel_mapa_actual + 1) × 1042` |
| Radio del tablero estándar | 4 → **61 hexágonos** |
| Progresión enemiga | ver tabla de oleadas en 05-economia |

Fuera de alcance (ver 12): objetivos tácticos alternativos de victoria — hoy la victoria es aniquilación pura.
