# Plan 081 - Concepto «control de cámara» en `doc/conceptos/` con diagramas SVG

> Fecha: 2026-12-14 · Estado: **completado** (2026-12-14) · Tarea solo documental: no toca `src/`, así que el
> mapa de arquitectura ECS no se actualiza (ningún `derive`, registro o firma cambia).

## Contexto verificado (2026-12-14)

- Procedimiento de construcción: paso [024](../../Parte2-motor-ia/024-CONTROL-DE-CÁMARA-(ZOOM-Y-DESPLAZAMIENTO).md)
  (Parte 2, sin implementar): paneo `WASD`/flechas a `VELOCIDAD_CAMARA = 550 px/s × ortho.scale ×
  delta_secs()` con `normalize()` en diagonal; zoom con `MouseWheel` (unidad `Line` ×0.12, `Pixel`
  ×0.002) restando impulso a `ortho.scale` y acotando con `clamp(0.45, 2.50)`; tecla `C` opcional
  para recentrar en `(0,0)`.
- Contrato de diseño (cifras canónicas): [GDD 09 — UI y controles](../../gdd/09-ui-controles.md)
  (fila «WASD / flechas», fila «Rueda», fila «C» y la nota «la cámara no rompe el picking»).
  El concepto **enlaza** el GDD, no reescribe sus números.
- Código hoy: solo existe la `Camera2d` estática de `configurar_escena` (`src/main.rs:142`,
  spawn en `:147`, plan 041); la matriz del GDD marca 024 como 📝 y `TODO.md` lo tiene como
  prioridad alta («Próximos Pasos» 1).
- El picking ya tolera cámara movida: `detectar_clic_tablero` (`src/render_system.rs:179`) y
  `actualizar_previsualizacion_ruta` (`:335`) pasan por `camera.viewport_to_world_2d(...)`;
  los tests `camara_desplazada_cambia_la_orden_emitida` y `dos_camaras_no_emite_orden`
  (bloque 3 de `doc/tests/bateria-tests-render-system.md`) lo sujetan.
- La teoría de espacios de coordenadas ya vive en
  [ecs/camara-y-espacios-de-coordenadas.md](../../conceptos/ecs/camara-y-espacios-de-coordenadas.md)
  y el redondeo cúbico en
  [hex_grid/redondeo-cubico-y-picking.md](../../conceptos/hex_grid/redondeo-cubico-y-picking.md):
  la nueva carpeta **enlaza**, no duplica.

## Tareas

- [x] Verificar contexto (doc 024, GDD 09, estado del código, páginas relacionadas) — 2026-12-14
- [x] Crear `doc/conceptos/control_camara/readme.md` (teoría: translation vs scale, paneo, zoom,
      por qué el picking sigue exacto; estado del código y relacionados) — 2026-12-14
- [x] SVG `assets/readme/viewport-sobre-tablero.svg` — tablero hexagonal de ejemplo (radio 2,
      19 hexágonos, hoja de estilo común) con el viewport como rectángulo: translation centra,
      scale agranda — 2026-12-14
- [x] SVG `assets/readme/paneo-wasd-flechas.svg` — pipeline del paneo: teclas → dirección →
      `normalize()` → `× 550 px/s × scale` → `× delta_secs()` → `Transform.translation` — 2026-12-14
- [x] SVG `assets/readme/zoom-rueda-ortografica.svg` — pipeline del zoom: `MouseWheel` → unidad
      (`Line`/`Pixel`) → `scale − impulso` → `clamp(0.45, 2.50)` + regla de scale (0.45 cerca ·
      2.50 lejos) — 2026-12-14
- [x] Verificación obligatoria: los 3 SVGs parsean como XML y tienen `viewBox`; todas las rutas
      `![]()` y enlaces del readme resuelven a archivo existente — 2026-12-14
- [x] Revisión visual en navegador (recortes, desbordes, solapamientos, glifos tofu) — 2026-12-14,
      servidos por `python -m http.server` (Playwright bloquea `file:`); capturas en
      `.playwright-mcp/check-*.png`, borradas al cerrar
- [x] Firmar las casillas con fecha y mencionar la ruta del plan al cerrar la sesión — 2026-12-14