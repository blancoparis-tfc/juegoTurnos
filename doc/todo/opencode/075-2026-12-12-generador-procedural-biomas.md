# Plan 075 — Completar `generar_mapa_procedural` (biomas procedurales, paso 022 / GDD 01)

> Fecha: 2026-12-12 · Estado: ✅ completado · Contexto: al retomar la sesión el árbol tenía un WIP
> nuevo del humano (`src/map_generator.rs`, untracked, + `mod map_generator;` en `main.rs`) que
> **rompía el build** con `E0308` (la función prometía `HashMap<HexCoord, TipoTerreno>` y el bucle
> no asignaba bioma ni devolvía nada). El humano eligió «Completarlo según GDD 01/022» con tests
> del módulo; mientras tanto él mismo había rellenado el bucle en paralelo (fórmulas y umbrales ya
> cuadraban), así que esta tanda = verificación + typos + tests.

## Qué dice el contrato (GDD 01 §generación procedural + paso 022)

- `valor_bioma = onda_1 + onda_2` con `onda_1 = ((qf·0.65 + fase_x).sin() + (rf·0.65 + fase_y).cos())·0.5`
  y `onda_2 = ((qf + rf)·0.45 − fase_x).cos()·0.35`; `fase_x = (semilla % 1000)·0.13`,
  `fase_y = ((semilla/1000) % 1000)·0.17`.
- Umbrales: `< −0.52` Agua · `< 0.15` Llanura · `< 0.55` Bosque · `≥ 0.55` Montaña.
- Zonas de despliegue seguras (9 coordenadas del GDD) fuerzan Llanura.
- Radio 4 → 61 hexágonos; radio 3 → 37 (mapa de pruebas).

## Tareas

- [x] **T1.** Función completa y fiel al GDD: el bucle ahora traduce `valor_bioma` a
  `TipoTerreno` con los umbrales canónicos, inserta en `casillas` y devuelve el mapa; las zonas
  seguras siguen fuerzadas a Llanura antes que la onda. Verificado contra el código de referencia
  del paso 022 (`doc/Parte2-motor-ia/022-generacion-procedural-mapas.md:54-70`). — 2026-12-12
- [x] **T2.** Typos del WIP limpiados: «Si es un casilla» → «una casilla» y «táctocp» → «táctico»
  (cosmético, sin tocar lógica). — 2026-12-12
- [x] **T3.** Tests del módulo (`map_generator::tests`, 5): determinismo por semilla, semillas
  distintas dan mapas distintos, las 9 zonas seguras del GDD siempre en Llanura (semilla 0 como
  peor caso), recuento 61/37 por radio, y el reparto del mapa de nivel 1 (semilla 1042) clavado a
  las cifras del GDD 01 (21 Llanura / 21 Bosque / 13 Montaña / 6 Agua). — 2026-12-12
- [x] **T4.** Verificación: `cargo test map_generator` 5/5; `cargo test` completo **250/250**;
  `cargo check --features bevy/dynamic_linking` verde. El aviso `dead_code` de
  `generar_mapa_procedural` queda **a propósito**: el generador aún no está cableado en
  `dibujar_tablero_inicial` (tarea V del paso 022, fuera de alcance de esta tanda). — 2026-12-12
- [x] **T5.** Batería de tests documentada: `doc/tests/bateria-tests-map-generator.md` (cabecera,
  «Cómo ejecutarlos», decisiones de diseño, bloque único con tabla + 5 captions, «Qué NO cubre»,
  «Relación con el resto»), registrada en `BATERIAS` de `doc/tests/verificar-1a1.py`; 5 figuras
  `mapgen-<test>.svg` en `doc/tests/bateria-tests/` (house style, recuentos validados en el propio
  generador contra las cifras del GDD). `verificar-1a1.py` **1:1 EN VERDE** (256 figuras / 250
  citas), `medir-svg.py` 5/5 OK (tras acortar un subtítulo desbordado), XML + `viewBox` 5/5 y
  revisión visual en navegador (galería única). — 2026-12-12
- [x] **T6.** Concepto de bioma (petición original del humano): nueva carpeta
  `doc/conceptos/bioma/` con `readme.md` (las cinco clases con sus cifras canónicas enlazadas al
  GDD 01, de dónde vienen los biomas, cómo afectan al motor) y `generacion-procedural.md` (ondas,
  fases, bandas de umbrales, por qué orgánico, zonas seguras, limitaciones); 3 SVGs:
  `assets/readme/pipeline-generacion.svg`, `assets/generacion-procedural/bandas-de-umbrales.svg` y
  `assets/generacion-procedural/corte-onda-1d.svg` (curva real de la semilla 1042). Verificados:
  XML + `viewBox` 3/3, `medir-svg.py` OK, enlaces de los md resuelven, revisión visual en navegador
  (tras corregir alturas negativas de las bandas de fondo y una flecha semánticamente errónea en el
  pipeline). — 2026-12-12

## Notas

- Módulo puro: sin `derive`, sin recursos ni sistemas → el mapa de arquitectura ECS no cambia.
- El `tracing::info!` 🗺️ del generador sigue la convención de trazas con emoji del repo; en tests
  (`MinimalPlugins`, sin subscriber) se descarta solo.
- La batería de `map_generator` es la primera registrada en `verificar-1a1.py` además de las nueve
  existentes; las figuras de concepto (`doc/conceptos/bioma/`) quedan **fuera** de la regla 1:1
  (solo ilustran teoría, no tests).
- Sin commit salvo petición del humano (sigue pendiente el de esta tanda + el push de
  `db0b0b1`/`885704f`/`c3f32d5`).
