# Plan: mover la documentación de tests a `doc/tests/`

Sesión del 2026-11-28. Objetivo: sacar la documentación de los tests de `doc/conceptos/` a una carpeta propia, `doc/tests/`, donde vivirá toda la documentación de tests futura. No se toca código.

**Estado: EJECUTADO — 22 archivos movidos con `git mv` (11 × 2 copias), 3 enlaces corregidos, convención añadida a `AGENTES.md`, árboles espejos verificados.**

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

## Estructura resultante

```text
doc/
├── conceptos/          # sigue con la teoría (tablero-hexagonal.md, desigualdad, deriva, assets/...)
├── tests/              # NUEVO: documentación de los tests
│   ├── bateria-tests-hex-grid.md
│   └── bateria-tests/  # los 10 SVG, en subcarpeta como hasta ahora
│       └── *.svg (10)
└── ...
```

En `hex_tactics/doc/` exactamente igual (regla de árboles espejo).

## Pasos

### 1. Mover (con `git mv`, en ambas copias del árbol)

- [x] `doc/conceptos/bateria-tests-hex-grid.md` → `doc/tests/bateria-tests-hex-grid.md` — 2026-11-28
- [x] `doc/conceptos/bateria-tests/` (10 SVG) → `doc/tests/bateria-tests/` — 2026-11-28
- [x] Repetir ambos en `hex_tactics/doc/conceptos/` → `hex_tactics/doc/tests/` — 2026-11-28 (git status: 22 renombrados)

### 2. Corregir enlaces relativos (afectados por el cambio de carpeta)

- [x] En `doc/tests/bateria-tests-hex-grid.md`: los 2 enlaces a `assets/coordenadas-cubicas.svg` pasan a `../conceptos/assets/coordenadas-cubicas.svg` (líneas 27 y 88) — 2026-11-28
- [x] En `doc/conceptos/tablero-hexagonal.md`: el enlace `[batería-tests-hex-grid.md](bateria-tests-hex-grid.md)` pasa a `../tests/bateria-tests-hex-grid.md` (línea 101) — 2026-11-28
- [x] Los 10 enlaces `![](bateria-tests/xxx.svg)` del md **no cambian**: el md y su subcarpeta se mueven juntos, la ruta relativa sobrevive — 2026-11-28 (verificado por grep)

### 3. Convención para el futuro

- [x] Añadir a `hex_tactics/AGENTES.md` (sección Estructura) una línea: `doc/tests/` guarda la documentación de los tests (una batería por archivo, con sus diagramas en subcarpeta homónima); `doc/conceptos/` queda para teoría — 2026-11-28
- [x] No hay copia espejo de AGENTES.md (vive solo en `hex_tactics/`), nada que duplicar — 2026-11-28

### 4. Verificación

- [x] Árboles `doc/` y `hex_tactics/doc/` idénticos por hash (72 archivos) — 2026-11-28
- [x] Ningún enlace roto: grep de `bateria-tests` y `assets/coordenadas` devuelve solo rutas válidas — 2026-11-28
- [ ] (Manual, humano) abrir `doc/tests/bateria-tests-hex-grid.md` en Zed y confirmar que los 10 SVG siguen renderizando

### 5. Commit

- [x] Un commit: `Mueve la documentación de tests a doc/tests/` (incluye este plan 004 en `doc/todo/opencode/`) — 2026-11-28

## Notas

- `git mv` preserva el historial de los 11 archivos movidos (detectados como renombrados R en `git status`).
- Los planes ya commiteados 002 y 003 mencionan las rutas viejas (`conceptos/bateria-tests...`): se dejan tal cual, son registro histórico de lo que se hizo entonces.
- Sin cambios de código: `cargo test` no hace falta (20/20 seguían tras el último commit de la sesión).
