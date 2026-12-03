# 025 — Dos diagramas más de la batería de `render_system`

**Fecha:** 2026-12-03

## Contexto

- `doc/tests/bateria-tests-render-system.md` tiene bloque 2 (`sincronizar_visuales_unidades`, 4 tests) pero **solo dos SVG**, y ninguno dibuja el test `unidad_colocada_en_su_hex_con_z_10` ni el `cambio_de_posicion_mueve_el_sprite` con la rejilla real: el único diagrama de movimiento (`render-sincronizar-antes-despues.svg`) es un esbozo con dos hexes sueltos y mezcla tres tests en el pie.
- Cifras sacadas del código, no de recuerdo (`src/render_system.rs`):
  - `unidad_colocada_en_su_hex_con_z_10` (líneas 266-294): `app_sincronizar()` = `app_render()` + solo `sincronizar_visuales_unidades` en `Update` → **no hay casillas en el World**, solo la unidad; spawn con `Transform::from_xyz(999.0, 999.0, 999.0)`; hex `(2,-1)`.
  - `cambio_de_posicion_mueve_el_sprite` (líneas 298-322): `Transform::default()` (= `(0,0,0)`, sin centinela), origen `(-1,0)`, `get_mut::<PosicionHex>().0 = (1,2)` entre dos `app.update()`.
  - Sistema real (línea 105): `Query<(&PosicionHex, &mut Transform), (With<Unidad>, Changed<PosicionHex>)>` y `Vec3::new(pixel.x, pixel.y, 10.0)`.
- Proyección (`a_pixel`, `RADIO_HEXAGONO = 50.0`): `(2,-1) → (129.90, 75.00)`; `(-1,0) → (-86.60, 0.00)`; `(1,2) → (173.20, -150.00)`.
- Distancia `(-1,0) → (1,2)`: `max(|2|, |2|, |4|) = 4` hexes → **no es una casilla vecina**, y por eso el diagrama lo muestra sobre rejilla.

## Fase 1 — `render-unidad-z10.svg`

- [x] Panel a: hex `(2,-1)` en cian con la ficha y sus 6 vecinas en gris (contexto), con la nota de que en el World solo hay una entidad. — 2026-12-03
- [x] Panel b: spawn centinela → `app.update()` con `Query<(&PosicionHex, &mut Transform)>` + `With<Unidad>` + `Changed<PosicionHex>` → `Transform (129.90, 75.00, 10)`, con las fórmulas desglosadas. — 2026-12-03
- [x] Insertado en el md tras la tabla del bloque 2, con pie de figura. — 2026-12-03
- [x] Corrección de precisión: el `Query` del diagrama estaba al revés (`&mut Transform` primero); puesto en el orden real del código. — 2026-12-03

## Fase 2 — `render-cambio-posicion.svg`

- [x] Panel a: rejilla de contexto 3×3 (`q ∈ {-1,0,1}`, `r ∈ {0,1,2}`) con el hex de origen `(-1,0)` en gris punteado y punto tenue, y el destino `(1,2)` en cian con punto sólido; anotadas las dos posiciones en píxeles y la distancia de 4 hexes. — 2026-12-03
- [x] Panel b: los cuatro pasos (spawn con `Transform::default()` → `update()` nº1 → `get_mut::<PosicionHex>()` que re-ensucia `Changed` → `update()` nº2) con sus cifras exactas. — 2026-12-03
- [x] Pie del SVG: sin el `get_mut` en medio el segundo `update()` no reescribe (eso es `sin_cambio_no_vuelve_a_mover`), y por qué aquí no hace falta valor centinela. — 2026-12-03
- [x] Insertado en el md entre el diagrama del z10 y `render-sincronizar-antes-despues.svg`, con pie de figura y enlace al concepto [el-centinela-imposible.md](../../conceptos/ecs/el-centinela-imposible.md). — 2026-12-03

## Verificación

- [x] Los dos SVG parsean como XML (sin `&` sin escapar). — 2026-12-03
- [x] `python doc/tests/medir-svg.py` sobre ambos: **OK** (sin desbordes de página ni de caja, sin solapes). — 2026-12-03
- [x] Las cuatro rutas `![]()` del md resuelven a archivo existente. — 2026-12-03
- [x] Corrección de datos en `render-sincronizar-antes-despues.svg` (panel b): decía `hex (0,-2) -> pixel (0, 150)`, y con la fórmula real de `a_pixel` es `(-86.60, 150.00)` porque `x = radio·√3·(0 + (-2)/2)`. Comprobado que la cifra errónea no se repite en ningún otro doc. — 2026-12-03
- [x] Cifras comprobadas contra `src/render_system.rs` y `a_pixel`; ninguna cifra inventada. — 2026-12-03
- [ ] Revisión visual en la preview de Zed (la hace el humano según `AGENTES.md`). — pendiente

## Cierre

- [ ] `render-sincronizar-antes-despues.svg` duplica ahora el salto `(-1,0) → (1,2)` que dibuja mejor `render-cambio-posicion.svg`. Propuesto (aún no hecho): dejarlo reducido al test `sin_cambio_no_vuelve_a_mover`. — pendiente, decidir con el usuario
