# Plan: carpeta de conceptos `hex_grid` con readme y diagramas propios

Sesión del 2026-11-29. Objetivo: reorganizar `doc/conceptos/` creando `conceptos/hex_grid/`, con un `readme.md` que explique qué hace `src/hex_grid.rs` y **6 SVG nuevos generados para ese readme**, moviendo además todos los documentos conceptualmente del tema. No se toca código.

**Estado: EJECUTADO — 16 movidos con `git mv`, readme + 6 SVG creados, 6 enlaces corregidos, convención en AGENTES.md.**

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado. Al ejecutarlo, copiar este plan a `doc/todo/opencode/005-2026-11-29-conceptos-carpeta-hex-grid.md` (en ambas copias del árbol).

## Estructura resultante (en ambas copias: raíz `doc/` y `hex_tactics/doc/`)

```text
doc/conceptos/
├── hex_grid/                    # NUEVO: todo lo que toca src/hex_grid.rs
│   ├── readme.md                # NUEVO: qué hace hex_grid (guía de la carpeta)
│   ├── assets/
│   │   ├── coordenadas-cubicas.svg
│   │   ├── desigualdadTriangular.svg
│   │   ├── deriva-hexagonal.svg
│   │   ├── tablero_hexagonal_invariante.svg
│   │   └── readme/              # NUEVO: 6 SVG generados para el readme
│   │       ├── proposito.svg
│   │       ├── invariante-constructores.svg
│   │       ├── distancia-max.svg
│   │       ├── tabla-vecinos.svg
│   │       ├── suma-vector.svg
│   │       └── tablero-hashmap.svg
│   ├── tablero-hexagonal.md
│   ├── explicacion_tablero_hexagonal.md
│   ├── desigualdadTriangular.md
│   └── derivaAcumulativa.md
└── ecs-bevy.md                  # se queda: es de Bevy, no de hex_grid
```

- `readme.md` en minúsculas, como los readme de `Parte1-Esqueleto/`.
- El `hex_tactics/deriva-hexagonal.svg` suelto en la raíz del crate **no se toca** (no es documentación; quedó versionado donde está en el commit `f4624d4`).

## Paso 1 — Mover con `git mv` (16 archivos: 4 md + 4 SVG × 2 copias)

- [x] 4 md a `conceptos/hex_grid/`: `tablero-hexagonal.md`, `explicacion_tablero_hexagonal.md`, `desigualdadTriangular.md`, `derivaAcumulativa.md` — 2026-11-29
- [x] 4 SVG a `conceptos/hex_grid/assets/`: `coordenadas-cubicas.svg` (desde `assets/`), `desigualdadTriangular.svg`, `deriva-hexagonal.svg`, `tablero_hexagonal_invariante.svg` — 2026-11-29
- [x] Repetir en `hex_tactics/doc/conceptos/` — 2026-11-29 (git status: 16 renombrados)

## Paso 2 — Escribir `readme.md` (×2 copias)

Contenido en castellano, con los 6 diagramas embebidos por sección:

- [x] **Propósito**: la aritmética de coordenadas cúbicas que sostiene movimiento, distancias, picking y tablero + [proposito.svg](assets/readme/proposito.svg) — 2026-11-29
- [x] **`HexCoord` y el constructor**: invariante `q+r+s=0`, `new(q,r)` calcula `s=-(q+r)` + [invariante-constructores.svg](assets/readme/invariante-constructores.svg) — 2026-11-29
- [x] **`distancia_a`**: máximo de las diferencias = pasos mínimos + [distancia-max.svg](assets/readme/distancia-max.svg) — 2026-11-29
- [x] **`obtener_vecino` y `VECINOS_DIRECCIONALES`**: 6 vectores fijos, opuestos `d`/`d+3`, wrap `% 6` + [tabla-vecinos.svg](assets/readme/tabla-vecinos.svg) — 2026-11-29
- [x] **Operador `+`**: sumar vectores mantiene el invariante (composición de movimientos) + [suma-vector.svg](assets/readme/suma-vector.svg) — 2026-11-29
- [x] **Terreno**: `TipoTerreno` y `TableroTactico` como `HashMap<HexCoord, TipoTerreno>` + [tablero-hashmap.svg](assets/readme/tablero-hashmap.svg) — 2026-11-29
- [x] **Índice de la carpeta**: una línea con enlace por cada doc (tablero, invariante, desigualdad, deriva) + enlace a la batería de tests (`../../tests/bateria-tests-hex-grid.md`) — 2026-11-29

## Paso 3 — Los 6 SVG nuevos (×2 copias)

Reglas (ya validadas en Zed): `viewBox` + shapes básicos (`polygon`, `line`, `circle`, `rect`, `text`); sin `<defs>`, `<use>`, filtros ni degradados; paleta slate `#1e293b`/`#0f172a`, q rojo `#f87171`, r verde `#4ade80`, s azul `#60a5fa`, acentos cyan `#38bdf8`/ámbar `#f59e0b`; textos medidos para no desbordar el `viewBox`; geometría pointy-top real (x = √3·s·(q+r/2), y = 3/2·s·r).

- [x] `proposito.svg` — `hex_grid.rs` al centro → lo que sostiene: movimiento (doc 007), rangos de ataque (008), picking (006), tablero/niebla (043) — 2026-11-29
- [x] `invariante-constructores.svg` — hexágono con los 3 ejes coloreados + flecha `s = -(q+r)` del constructor — 2026-11-29
- [x] `distancia-max.svg` — `(0,0,0)` → destino con `dq/dr/ds` anotados y `max = pasos` — 2026-11-29
- [x] `tabla-vecinos.svg` — origen + 6 vectores `d0..d5` etiquetados, pie con el wrap `% 6` — 2026-11-29
- [x] `suma-vector.svg` — casilla + vector de dirección = casilla válida — 2026-11-29
- [x] `tablero-hashmap.svg` — `HashMap<HexCoord, TipoTerreno>` con casillas de terreno coloreadas (llanura/bosque/montaña/casa) — 2026-11-29
- [x] Cada SVG validado como XML (parse `[xml]`) — 2026-11-29 (6/6 OK)

## Paso 4 — Corregir enlaces existentes (×2 copias)

| Archivo | De | A |
|---|---|---|
| `desigualdadTriangular.md` | `./desigualdadTriangular.svg` | `assets/desigualdadTriangular.svg` |
| `derivaAcumulativa.md` | `./deriva-hexagonal.svg` | `assets/deriva-hexagonal.svg` |
| `explicacion_tablero_hexagonal.md` | `tablero_hexagonal_invariante.svg` | `assets/tablero_hexagonal_invariante.svg` |
| `tablero-hexagonal.md` | `../tests/bateria-tests-hex-grid.md` | `../../tests/bateria-tests-hex-grid.md` |
| `tests/bateria-tests-hex-grid.md` (×2) | `../conceptos/assets/coordenadas-cubicas.svg` | `../conceptos/hex_grid/assets/coordenadas-cubicas.svg` |
| `tablero-hexagonal.md` líne 5 | `assets/coordenadas-cubicas.svg` | sin cambio ✓ |

- [x] Los 6 cambios aplicados — 2026-11-29

## Paso 5 — Convención en `hex_tactics/AGENTES.md`

- [x] Ampliar la nota de estructura: en `doc/conceptos/`, cada tema agrupa sus docs en una carpeta con `readme.md` (guía del tema) y `assets/` para diagramas (los de un readme concreto, en `assets/<nombre-del-md>/`) — 2026-11-29

## Paso 6 — Verificación

- [x] Árboles `doc/` y `hex_tactics/doc/` idénticos por hash (81 archivos; el estimado del plan decía 85, error de aritmética: 73 + 1 readme + 6 SVG + 1 plan = 81) — 2026-11-29
- [x] Grep anti-enlaces-rotos: cada `](ruta)` de los md de `conceptos/` y `tests/` resuelve a un archivo existente (incluidos los 6 nuevos del readme) — 2026-11-29 (0 rotos en ambas copias)
- [x] `cargo test` sigue en verde (20/20; no se toca código, comprobación barata) — 2026-11-29
- [ ] (Manual, humano) abrir `conceptos/hex_grid/readme.md` en Zed y confirmar que los 6 SVG nuevos y los movidos renderizan

## Paso 7 — Commit único

- [x] `Reorganiza los conceptos de hex_grid en su propia carpeta con readme y diagramas` — incluye movidos, nuevos, enlaces, `AGENTES.md` y el plan 005 en `doc/todo/opencode/` (×2). Sin push. — 2026-11-29 (81952d0 enmendado con el plan marcado; 35 archivos)
