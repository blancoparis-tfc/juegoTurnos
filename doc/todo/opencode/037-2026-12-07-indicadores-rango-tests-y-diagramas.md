# Plan 037 — Tests y diagramas para `actualizar_indicadores_rango` (indicadores de rango, docs 008/013)

Fecha: 2026-12-07
Origen: cambio sin commitear en `src/render_system.rs` (+114/−12): componente
`IndicadorRango` y sistema `actualizar_indicadores_rango` (anillos de movimiento de la
unidad activa). El sistema nace **sin un solo test** y con un error de compilación.

## Contexto

- `actualizar_indicadores_rango` limpia los anillos del paso anterior y, si hubo cambios
  (`Changed<PosicionHex>` / `Changed<PuntosAccion>` o `cola.is_changed()`), dibuja un
  `Annulus` cian (`srgba(0.1, 0.85, 0.95, 0.55)`, Z = 5.0) en cada vecino de la unidad
  activa de `ColaIniciativa` que exista en `TableroTactico.casillas`.
- Contrato ya escrito en el código: ruta rápida (nada cambió → no redibuja), cola vacía →
  solo limpia, PA = 0 → solo limpia, vecinos fuera del mapa → se filtran.

## Problemas detectados en la revisión

| # | Problema | Gravedad |
|---|---|---|
| 1 | `materials.add(...)` pero el parámetro se llama `materiales` → no compila | 🔴 bloqueante |
| 2 | Typos en comentarios nuevos: «Optimición», «anullo», «Colo cian», «inicadores», «no quedan PA» | 🟡 cosmético |
| 3 | `Annulus::new(inner, outer)` — **verificado OK** en Bevy 0.20.1: `bevy_shape::dim2::Annulus` llega al prelude (`bevy::shape::prelude::*`) y existe `impl From<Annulus> for Mesh`, así que `meshes.add(Annulus::new(...))` es válido | ✅ no es problema |
| 4 | El sistema no está registrado en `main.rs` (fuera de alcance: decisión aparte del humano) | ℹ️ nota |

## Tareas

- [x] **Fase 1 — Arreglo mínimo para compilar**: `materials` → `materiales` (único cambio
  funcional). Corrección de typos en los comentarios nuevos (#2), sin tocar lógica.
- [x] **Fase 2 — Tests** (6 nuevos, en `render_system::tests`, andamiaje
  `app_indicadores()` sobre `tablero_listo()` + `ColaIniciativa`):

| Test | Contrato que fija |
|---|---|
| `sin_cambios_no_redibuja_anillos` | Ruta rápida: sin cambios ni cola modificada, un `IndicadorRango` preexistente sobrevive intacto |
| `cambio_de_posicion_reconstruye_anillos_alrededor` | Unidad en (1,1) → 6 anillos; al mutar a (0,0) → los 6 viejos se despawnean y nacen 3 (los vecinos de (0,0) que existen), Z = 5.0 |
| `cola_vacia_solo_limpia_sin_dibujar` | Cola vacía → borra anillos viejos y no dibuja ninguno |
| `unidad_activa_sin_pa_solo_limpia` | PA = 0 → borra y no dibuja |
| `vecinos_fuera_del_mapa_se_filtran` | Unidad en (0,0) → solo 3 anillos (vecinos dentro del 3×3) |
| `anillos_comparten_malla_y_material` | Un único `Handle<Mesh>` y `Handle<ColorMaterial>`; color exacto `srgba(0.1, 0.85, 0.95, 0.55)` |

- [x] **Fase 3 — Diagramas**: 1 SVG por test en `doc/tests/bateria-tests/` (estilo oscuro
  existente, 560 px de ancho), cada uno con `medir-svg.py` → 0 avisos y render visual con
  Edge headless:
  - `render-indicadores-sin-cambios.svg`
  - `render-indicadores-reconstruccion.svg`
  - `render-indicadores-cola-vacia.svg`
  - `render-indicadores-sin-pa.svg`
  - `render-indicadores-vecinos-fuera.svg`
  - `render-indicadores-malla-compartida.svg`
- [x] **Fase 4 — Documentación**: `doc/tests/bateria-tests-render-system.md`:
  - Cabecera: 18 → 24 tests, nuevo **Bloque 4** con tabla (Test / Qué comprueba / Por qué
    importa / Figura) + figuras con su pie explicativo.
  - «Qué NO cubre todavía»: quitar «indicadores de rango (docs 008/013)» de la lista de
    figuras inexistentes.
  - «Relación con el resto del proyecto»: entrada nueva para docs 008/013.
- [x] **Fase 5 — Verificación**: `cargo test` completo en verde, `verificar-1a1.py` verde,
  `medir-svg.py --todo` sin avisos nuevos (quedan los 4 falsos positivos documentados).
- [ ] **Fase 6 — Commit** solo con OK explícito: `codigo tests: plan 037 — actualizar_indicadores_rango: arreglo de compilación, 6 tests y diagramas`.

## Fuera de alcance

- Registrar el sistema en `main.rs` (decisión del humano; el sistema queda listo para ello).
- Cambios de comportamiento del sistema (geometrías, colores, Z): se testean tal cual están.