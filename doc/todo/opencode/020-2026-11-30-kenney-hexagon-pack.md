# 020 — Integrar Kenney Hexagon Pack como terreno (paso 048)

**Abierta:** 2026-11-30. Documento de referencia: `doc/Parte5-imagines/048-INTEGRACION-DE-ASSETS-KENNEY-HEXAGON-PACK.md` (nuevo en esta sesión).

## Contexto

El tablero hoy se pinta con `ColorMaterial` plano (paso 005) y el roster visual de 039–041 está sin crear. Kenney **Hexagon Pack** (2015, 310 archivos, **CC0**) da losetas **pointy-top regulares** que encajan con `a_pixel` sin distorsión, y su estilo (vector plano + contorno oscuro) es el mismo que piden los prompts de 041. Datos verificados midiendo los PNG del mirror `github.com/ETdoFresh/kenney.nl` (2026-11-30):

| Dato | Valor medido |
|---|---|
| Tile (`Tiles/Terrain/*`, `Tiles/Medieval/*`) | **120 × 140 px**, `w/h = 0.857 ≈ √3/2` → pointy-top regular, circunradio 70 px |
| Biomas de terrain | `dirt`, `grass`, `mars`, `sand`, `stone` (19 variantes cada uno) |
| **Agua** | **no existe** en el pack (hueco a cubrir con arte propio de 041 o color plano) |
| Bosque / montaña | no hay loseta completa → se resuelven con decoración de `PNG/Objects/` (`treePine_large` 26×40, `rockGrey_large`) |
| Packs viejos `hexagontiles`/`hexagontiles-buildings` | tiles 40×66 (`w/h = 0.606`) **alargados** → descartados |

## Pasos (uno por cambio)

### Documentación (hecha en esta sesión)

- [x] **K1.** Escribir `doc/Parte5-imagines/048-INTEGRACION-DE-ASSETS-KENNEY-HEXAGON-PACK.md` con la guía de integración (UV con `Affine2`, decoración en `Z = 1.0`, filtro lineal, hueco del agua). — 2026-11-30
- [x] **K7.** Sincronizar docs: en `doc/gdd/10-arte-y-audio.md` registrar la vía «loseta prehecha CC0» (tamaño Kenney 120×140 y nota de filtro lineal vs Nearest) y en `041-GUÍA-DE-PROMPTS-DE-DISEÑO-VISUAL.md` un aviso de que el terreno puede salir de Kenney y los prompts pasan a cubrir agua/bosque/edificios. — 2026-11-30

### Assets (manuales, requieren descarga)

- [ ] **K2.** Descargar `https://kenney.nl/assets/hexagon-pack` (popup → *Continue without donating*) o el mirror `github.com/ETdoFresh/kenney.nl` → `hexagon-pack/`. **Sin git**: `assets/` debe quedar en `.gitignore` salvo ficheros pequeños; confirmar la regla antes de commitear PNGs (licencia CC0 permite subirlos, pero el repo se hincha).
- [ ] **K3.** Crear `assets/sprites/terreno/` y `assets/sprites/decoracion/` y renombrar al estilo del repo:
  - `PNG/Tiles/Terrain/Grass/grass_05.png` → `assets/sprites/terreno/hex_llanura.png`
  - `PNG/Tiles/Terrain/Stone/stone_05.png` → `assets/sprites/terreno/hex_montana.png`
  - `PNG/Objects/treePine_large.png` → `assets/sprites/decoracion/arbol_pino.png`
  - `PNG/Objects/rockGrey_large.png` → `assets/sprites/decoracion/roca_gris.png`
- [ ] **K4.** Copiar `hexagon-pack/License.txt` → `assets/LICENSE-kenney.txt` (trazabilidad CC0) y añadir el crédito «Terreno: Kenney.nl (Hexagon Pack, CC0)» a la lista de créditos del juego.

### Código (bloqueado hasta implementar 005/022 — el crate va por ~003)

- [ ] **K5.** En `src/render_system.rs` (005): recurso `TexturasTerreno` cargado en Startup + `ColorMaterial { color: WHITE, alpha_mode: AlphaMode2d::Blend, uv_transform: uv_hexagono(true), texture: Some(..) }`. Verificar en el índice `bevy-manual` que `ColorMaterial` sigue teniendo exactamente esos 4 campos antes de escribirlo.
- [ ] **K6.** Quitar el factor `0.94` del `RegularPolygon` de 005 cuando la casilla lleve loseta texturizada (el separador lo pinta el contorno del PNG) y calibrar `uv_transform` con `Affine2::from_scale_angle_translation(escala, 0.0, Vec2::new(0.0, -0.03))` si la loseta va desplazada.
- [ ] **K8.** Resolver el **hueco del agua**: opción A = crear `hex_agua.png` propio (prompt de 041, 138×160 px); opción B = `ColorMaterial` plano sin textura. Dejar decidida una y anotarlo en el GDD 10.
- [ ] **K9.** Cambiar el filtro de imagen global a `ImagePlugin::default_linear()` en `main.rs` y actualizar la fila «Filtro de imagen» del GDD 10 (hoy fija Nearest por pixel art).
- [ ] **K10.** Sistema `dibujar_decoraciones` (bosque/montaña/edificios) en capa `Z = 1.0`, con `escala_tile(RADIO_HEXAGONO) = RADIO/140` y regla de ×2 para decoraciones pequeñas.

## Verificación

- [ ] **V1.** `cargo run --features bevy/dynamic_linking`: tablero con biomas visibles, hexágonos de arte alineados con la retícula en las 6 puntas, y consola con `🧩 Terreno Kenney cargado: 2 losetas`.
- [ ] **V2.** Orden de capas: árbol (`Z = 1.0`) por delante de la loseta y por detrás de la ficha (`Z = 10.0`); la niebla (`Z = 2.0`, 043) sigue tapando la decoración.
- [ ] **V3.** `cargo check` sin errores y `cargo test` en verde (42 tests) — los pasos K5–K10 no tocan lógica, solo render.
- [ ] **V4.** Sin SVGs nuevos: la geometría hexagonal ya está en `doc/conceptos/hex_grid/assets/readme/` y **no se pueden incrustar bitmaps** en los SVG del repo (regla de `AGENTES.md`: sin `<image>`), así que 048 se documenta solo con texto y tablas.

## Fuera de alcance

- Unidades de Kenney (`Tiny Dungeon`, `Tiny Battle`): descartadas por choque de estilo / temática. Se mantienen las fichas propias de 041.
- UI y audio Kenney (`UI pack`, `Game Icons`, `RPG Audio`, `Impact Sounds`): candidatas a un plan aparte para 019/026/032 (HUD) y 033 (sonidos).
