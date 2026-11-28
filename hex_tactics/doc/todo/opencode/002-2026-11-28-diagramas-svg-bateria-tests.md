# Plan: diagramas SVG de la batería de tests de `hex_grid.rs`

Sesión del 2026-11-28. Objetivo: completar `doc/conceptos/bateria-tests-hex-grid.md` con diagramas SVG en un directorio propio (`doc/conceptos/bateria-tests/`), solo donde aportan explicación. No se toca código.

**Estado: EJECUTADO — 3 SVG creados, md actualizado en ambas copias, árboles sincronizados (60 archivos), `cargo test` 20/20. Pendiente solo la verificación manual en Zed.**

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, y añade la fecha al final de la línea (p. ej. `- [x] ... — AAAA-MM-DD`). Un paso solo se marca si se verificó.

## Reglas de diseño de los SVG (compatibilidad con Zed)

- Solo shapes básicos: `polygon`, `line`, `circle`, `text` + atributos directos (`fill`, `stroke`, `stroke-width`).
- **Sin** `<defs>`, `<use>`, `<filter>`, degradados, CSS externo ni animaciones (el renderer de Zed no los garantiza).
- `viewBox` + `width`; un `<polygon>` explícito por hexágono (estilo pointy-top R=52 del SVG de referencia).
- Lenguaje visual consistente con `conceptos/assets/coordenadas-cubicas.svg`: hexágonos `#1e293b`/stroke `#475569`, origen `#0f172a`/stroke `#38bdf8`, eje q rojo `#f87171`, r verde `#4ade80`, s azul `#60a5fa`, texto `#f8fafc`.

## Pasos

### 1. Estructura

- [x] Crear `doc/conceptos/bateria-tests/` en ambas copias del árbol (`hex_tactics/doc/...` y raíz `doc/...`) — 2026-11-28

### 2. Diagramas que proceden (3)

- [x] `distancia-por-maximo.svg` (bloque 2): ruta `(0,0,0) → (2,-1,-1)` en 2 pasos con la rejilla de distancia 2 sugerida, y anotaciones `dq=2, dr=1, ds=1` → por qué `max` da la distancia de camino — 2026-11-28
- [x] `direcciones-opuestas-d-y-d3.svg` (bloque 3): origen con las 6 flechas, resaltadas `d` y `d+3` como ida/vuelta; línea recta de 6 saltos en una dirección con la etiqueta "distancia 6"; pie con el contrato de wrap-around (`6 → 0`, `7 → 1`) — 2026-11-28
- [x] `coordenada-como-clave-hashmap.svg` (bloque 5): dos `HexCoord` creadas por separado → misma entrada en el `HashMap<HexCoord, TipoTerreno>`; dependencia de los `#[derive(Hash, Eq)]` — 2026-11-28

### 3. Diagramas que NO proceden (no crear)

- Bloque 1 (invariante) y bloque 4 (operador `+`/tabla de vectores): ya los cubre `assets/coordenadas-cubicas.svg`. En el md se añade la nota "lo ilustra coordenadas-cubicas.svg" con enlace.
- [x] Añadir esa nota/enlace en los bloques 1 y 4 del md — 2026-11-28

### 4. Cambios en el markdown

- [x] En los bloques 2, 3 y 5: añadir columna `Diagrama` (enlace a la imagen) a la tabla y/o imagen embebida bajo la tabla, con `![](bateria-tests/xxx.svg)` (ruta relativa: funciona en ambas copias) — 2026-11-28 (imagen embebida bajo cada tabla + caption)
- [x] Mantener el resto del doc intacto — 2026-11-28

### 5. Sincronización y verificación

- [x] Sincronizar md + SVG en `hex_tactics/doc/conceptos/` y `doc/conceptos/` (raíz) — 2026-11-28
- [x] Verificar árboles `doc/` idénticos por hash — 2026-11-28 (60 archivos, hashes iguales)
- [x] `cargo test hex_grid::tests` sigue en verde (20/20 en total; no se toca código, comprobación barata) — 2026-11-28
- [ ] (Manual, humano) abrir el md en la vista previa de Zed y confirmar que los 3 SVG renderizan

### Fuera de este plan (no marcar)

- Opcional descartado: regenerar `coordenadas-cubicas.svg` sin `<defs>/<use>` para Zed.
