# 043 — Carpeta `doc/tdd/`: diseño técnico de lo implementado

> Plan redactado y aprobado por el humano el 2026-12-08 (sesión en modo Plan → ejecución).
> Origen: petición explícita de una carpeta de documento **TDD (Technical Design Document)**
> que fotografie **lo ya implementado** en `src/`, ilustrado con SVGs explicativos.
> **Solo documentación**: no se toca `src/`, así que no dispara la regla del mapa ECS
> (aun así, al abrir la sesión se pregunta como manda `AGENTES.md`; el humano declinó
> actualizar el mapa: queda como está, fotografía 2026-12-08).

## Decisiones acordadas con el humano

- TDD = **Documento de Diseño Técnico** (no Test-Driven Development).
- Ubicación: `doc/tdd/` (hermana de `gdd/`, `arquitectura/`, `conceptos/`).
- Alcance: **solo lo implementado** (fotografía del código actual); lo pendiente se
  enlaza a `TODO.md` y al GDD, sin describirlo.
- Mapa de arquitectura ECS: **no se toca** (el humano lo dio al día).

## Reglas del repo que aplican

- Identificadores, texto y logs en español.
- SVGs en ficheros separados bajo `assets/<nombre-del-md>/` de cada página
  (`assets/readme/` para el readme guía), hoja de estilo común de `AGENTES.md` →
  «Documentación visual» (fondo `#0f172a` `rx=12`, hex `#1e293b`/borde `#334155`,
  acentos cian `#38bdf8`, ámbar `#f59e0b`, rojo `#f87171`, verde `#4ade80`,
  azul `#60a5fa`, `viewBox` autoescalado con `width="100%"`).
- Anti-duplicación: la geometría cúbica y la teoría ya vivent en `doc/conceptos/`
  y las reglas/números canónicos en el GDD; el TDD enlaza y, cuando muestra cifras
  del código actual, lo dice explícitamente.
- Verificación de cada SVG: parsea como XML, tiene `viewBox`, pasa
  `python doc/tests/medir-svg.py` y revisión **visual en navegador**.
- El agente que ejecuta firma cada fase `— AAAA-MM-DD` en este archivo.
- Commit solo con OK explícito del humano.

## Fases

### Fase 0 — Base

- [x] `git status` y `cargo test` en verde antes de tocar nada — 2026-12-08
- [x] Pregunta de arranque del mapa ECS (humano: no actualizar) — 2026-12-08

### Fase 1 — Estructura y readme

- [x] `doc/tdd/readme.md`: guía de la carpeta, qué es el TDD, su relación con
      GDD (qué es el juego), `doc/arquitectura/` (inventario `archivo:línea`),
      `doc/conceptos/` (teoría) y `doc/tests/` (baterías); índice de páginas. — 2026-12-08
- [x] `doc/tdd/assets/readme/mapa-tdd.svg`: mapa de la carpeta (qué cubre cada
      página y con qué figuras). — 2026-12-08

### Fase 2 — Páginas y figuras

- [x] `01-panorama-general.md` + `assets/01-panorama-general/mapa-modulos.svg`
      (los 5 módulos y sus dependencias) y `bucle-sesion.svg` (capas de entrada /
      lógica / visuals, mensajes entre ellas y cadena de Startup). — 2026-12-08
- [x] `02-coordenadas-hexagonales.md` + `assets/02-coordenadas-hexagonales/flujo-coordenadas.svg`
      (doble vía `a_pixel` / `desde_pixel`; teoría enlazada a conceptos). — 2026-12-08
- [x] `03-turnos-y-movimiento.md` + `assets/03-turnos-y-movimiento/flujo-de-turno.svg`
      (línea de tiempo, las 3 validaciones del movimiento, fin de turno/ronda y economía). — 2026-12-08
- [x] `04-combate.md` + `assets/04-combate/pipeline-resolucion.svg`
      (bonos apilados, suelo de daño, XP, cadena de mensajes hasta la baja). — 2026-12-08
- [x] `05-render-y-picking.md` + `assets/05-render-y-picking/flujo-input-render.svg`
      (clic → mensaje → movimiento; los 3 sistemas visuales y sus capas Z). — 2026-12-08

### Fase 3 — Verificación

- [x] Cada SVG: `[xml]` parsea, tiene `viewBox`, `python doc/tests/medir-svg.py doc/tdd` sin avisos
      (tras corregir un solape en `bucle-sesion.svg` y un desborde en `pipeline-resolucion.svg`). — 2026-12-08
- [x] Todos los `![]()` y enlaces de los md resuelven a archivo existente (script de
      enlaces sobre `doc/tdd/*.md`). — 2026-12-08
- [x] Revisión visual en navegador (capturas con Edge headless, 100 % de las 7 figuras;
      corregido también el codo que cruzaba la caja de economía en `flujo-de-turno.svg`). — 2026-12-08
- [x] `cargo test` sigue en verde (no se tocó código): 100 passed, 0 failed. — 2026-12-08
- [x] Linea `doc/tdd/` añadida a la estructura de `AGENTES.md`. — 2026-12-08

### Fase 4 — Cierre

- [x] Marcar casillas y firmar este plan. — 2026-12-08
- [x] Commit solo si el humano lo OK'da → OK dado el 2026-12-08; este plan y todo
      `doc/tdd/` + la línea de `AGENTES.md` viajan en ese commit. — 2026-12-08