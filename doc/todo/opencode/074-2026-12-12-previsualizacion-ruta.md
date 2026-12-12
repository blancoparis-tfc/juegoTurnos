# Plan 074 — Tests de `actualizar_previsualizacion_ruta` (doc 020/021) + sync del mapa ECS

> Fecha: 2026-12-12 · Estado: ✅ completado · Petición del humano: crear los tests del método
> `actualizar_previsualizacion_ruta` (`src/render_system.rs`, WIP sin commitear del rewire A*),
> documentarlos y generar diagramas SVG explicativos. Decisiones aceptadas al planificar:
> **12 tests** (los 11 de ramas + el de clima/terreno sobre el color) y **mapa de arquitectura
> sincronizado en la misma tanda** (el humano respondió «Sí, sincronizar» y «Ampliar también a
> coste»). Sin commit salvo petición del humano.

## Contexto verificado (2026-12-12, lectura del código + greps)

- **El sistema** (`src/render_system.rs:318-424`): Update que rastrea el cursor →
  `HexCoord::desde_pixel` → si la casilla está en `TableroTactico.casillas` la guarda en
  `HexagonHoverActual`; si el hover cambió (o la cola), despawnea los `IndicadorRuta` viejos y
  traza `calcular_ruta_hexagonal(origen, destino, tablero, entorno, ocupadas)` esquivando las
  casillas de las demás unidades. **Verde** `srgba(0.2, 0.95, 0.45, 0.80)` si `pa.actuales >=
  coste`; **naranja** `srgba(0.95, 0.55, 0.15, 0.70)` si no. Pinta un `Circle` por paso —el
  destino, más grande— en Z=6, saltándose el índice 0 (la casilla de la propia unidad).
- **Salidas limpias**: sin ventana (`windows.single()`), cursor `None`, sin cámara,
  `viewport_to_world_2d` fallón, hover `None`, cola vacía, activa sin componentes,
  `!bando_jugador` (turno de la IA), `destino == pos_actual`, y ruta `None` (inalcanzable).
- **Optimización**: `hover_actual.0 == nuevo_hover && !cola.is_changed()` → early-return (no
  redibuja ni duplica). **Gap conocido fuera de alcance**: los cambios de PA no disparan
  redibujado (el color verde/naranja queda obsoleto hasta mover el cursor) — va a «Qué NO
  cubre» de la batería, sin arreglar.
- **Andamiaje reutilizable** (`render_system::tests`): `con_ventana` (PrimaryWindow 1280×720),
  `cursor_en` (`set_cursor_position`), `con_camara` (ortográfica montada a mano; mapeo
  `mundo = (cx − 640, 360 − cy)`), `tablero_listo()` (Startup que rellena el 3×3 lógico:
  `(0,1) = Montana`, el resto `Llanura`), `unidad_en`/`ficha_en`/`perfil_con_rango`, y el
  patrón de lectura de color vía `MeshMaterial2d<ColorMaterial>` → `Assets<ColorMaterial>`
  (`anillos_por_color`).
- **Ground truth**: 33 tests en `render_system::tests` (4 bloques), 233 en el crate. El WIP
  añadió `IndicadorRuta` (Component) y `HexagonHoverActual` (Resource) y registró el sistema en
  `main.rs:104` → el mapa de arquitectura está **desfasado** (greps del pie: 47 derives vs 45
  documentados; 34 registros vs 33).
- Typo cosmético en el comentario de la línea 407 («àrada») — se limpia sin tocar lógica.

## Tests del bloque 5 (12)

| # | Test | Escenario | Aserciones clave |
|---|---|---|---|
| 1 | `cursor_sobre_casilla_valida_pinta_la_ruta` | activa en `(0,0)` PA 3, cursor al centro de `(2,0)` (3×3 de `tablero_listo`) | 2 marcadores verdes en `a_pixel((1,0))` y `a_pixel((2,0))`, Z=6, `HexagonHoverActual == Some((2,0))` |
| 2 | `ruta_cara_con_pacos_de_menos_se_pinta_en_naranja` | misma ruta (coste 2) con PA 1 | 2 marcadores **naranjas**, 0 verdes (avisa, no esconde) |
| 3 | `cursor_fuera_del_tablero_no_pinta_nada` | cursor en píxel sin casilla registrada | 0 marcadores, hover `None` |
| 4 | `cursor_sobre_la_propia_unidad_no_pinta` | cursor sobre `(0,0)` donde está la activa | 0 marcadores, hover `Some((0,0))` |
| 5 | `turno_de_la_ia_no_pinta_ruta` | activa con `bando_jugador = false` | 0 marcadores |
| 6 | `cola_vacia_no_pinta_ni_panica` | cursor válido, `ColaIniciativa` vacía | 0 marcadores, sin panic |
| 7 | `destino_inalcanzable_no_pinta` | tablero propio con `(0,0)` y `(2,0)` pero sin `(1,0)` | A* `None` → 0 marcadores, hover `Some((2,0))` |
| 8 | `aliado_bloquea_y_la_ruta_rodea` | aliada en `(1,0)` (3×3); ruta por `(0,1)`[Montaña]+`(1,1)`+`(2,0)` = 4 PA, activa PA 6 | 3 marcadores verdes en las casillas del rodeo |
| 9 | `mover_el_cursor_redibuja_la_ruta` | dos `update()`: cursor `(2,0)` → `(1,0)` | 2 marcadores → 1 marcador en `a_pixel((1,0))` (los viejos despawneados) |
| 10 | `el_segundo_frame_sin_cambio_no_duplica` | mismo cursor, cola sin cambios, dos `update()` | siguen 2 marcadores (early-return de optimización) |
| 11 | `sin_ventana_o_cursor_fuera_sale_limpio` | dos sub-Apps: sin ventana; ventana con `cursor_en(None)` | 0 marcadores, sin panic |
| 12 | `el_clima_embarrado_cambia_el_color_de_la_ruta` | tablero propio `(0,0)`+Bosque+`(2,0)`, PA 3, cursor `(2,0)`: despejado coste 3 → verde; lluvia coste 4 → naranja | dos sub-Apps con climas distintos |

Andamiaje nuevo: `app_preview()` (board vacío + 3 recursos + sistema), `preview_con_tablero_3x3()`
(Startup + primer update), `con_casilla_logica(app, coord, terreno)`, `cursor_en_hex(app, coord)`
(centro del hex → píxeles de ventana) y `puntos_ruta_por_color(app) -> (verdes, naranjas)`
(mismo patrón que `anillos_por_color`). Import nuevo en tests: `ClimaActual`.

## Tareas

- [x] **T1.** Código: limpieza del typo de la línea 407; bloque 5 en `render_system::tests`
  (helpers `app_preview`/`preview_con_tablero_3x3`/`con_casilla_logica`/`cursor_en_hex`/
  `puntos_ruta_por_color`/`hover` + 12 tests). Sin tocar la lógica del WIP: ningún test destapó
  bug. — 2026-12-12
- [x] **T2.** `cargo test render_system::tests` en verde (**45**) y `cargo test` completo sin
  regresiones (**245**). El warning de la variable `e` es preexistente en `save_system.rs`. — 2026-12-12
- [x] **T3.** Actualizar `doc/tests/bateria-tests-render-system.md`: cabecera (45 tests, bloque
  5), sección nueva con tabla + captions, decisiones de andamiaje (cámara/ventana de mentira ya
  documentadas; casillas lógicas; el gap de PA a «Qué NO cubre»), «Relación con el resto» (doc
  020/021, batería de `pathfinding_system`). — 2026-12-12
- [x] **T4.** 12 SVG `render-<test>.svg` en `doc/tests/bateria-tests/` (house style);
  `verificar-1a1.py` en verde (251 figuras / 245 citas), `medir-svg.py` sin desbordes en las 12
  nuevas (tras corregir los captions del panel de `mover_el_cursor_redibuja_la_ruta`), XML +
  `viewBox` 12/12, revisión visual en navegador (3 galerías). — 2026-12-12
- [x] **T5.** Sync del mapa de arquitectura: filas de `IndicadorRuta`, `HexagonHoverActual` y
  `actualizar_previsualizacion_ruta` (con líneas reales, convención `derive`), recuentos
  (47 derives = 29 propias + 18 andamios; 17 registros de producción en `main.rs`: 6
  init_resource + 8 add_message + 3 add_systems), figuras `mapa-general.svg` (caja render
  refluida +60 px, pilula e IndicadorRuta y quinta fila de sistemas),
  `recursos-y-mensajes.svg` (caja nueva de `HexagonHoverActual` + líneas corregidas) y
  `componentes-unidad-casilla.svg` («los cinco sistemas de render»); greps del pie cuadrando. — 2026-12-12
- [x] **T6.** `cargo check --features bevy/dynamic_linking` en verde (7 avisos preexistentes);
  firmado el plan; **sin commit** salvo petición del humano. — 2026-12-12

## Notas

- Los colores de la ruta son literales del sistema; se comparan exactos (mismo criterio que los
  anillos cian/rojo del bloque 4).
- El «gap de redibujado al cambiar PA» es diseño del WIP: los tests lo esquivan (nunca cambian
  PA entre dos `update()` con el mismo cursor) y la batería lo documenta.
- `EventoOrdenMovimiento` (clic) y la previsualización (hover) son systems independientes; este
  plan no toca el bloque 3.