# Plan: generar el GDD de Hex Tactics (`doc/gdd/`)

Sesión del 2026-11-29. Objetivo: destilar los 47 documentos de paso (`doc/Parte1`–`Parte5`) y los conceptos en un **Documento de Diseño de Juego** centralizado en la carpeta `doc/gdd/` (partida por secciones, `readme.md` como guía, convención de `doc/conceptos/`), marcando cada mecánica con su estado real: ✅ implementada (contra `src/` y `TODO.md`), 📝 diseñada pendiente, 💡 futura. **Sin tocar código.**

**Estado: EJECUTADO — 13 archivos creados en `doc/gdd/` (readme + 12 secciones); auditoría de trazabilidad 47/47 pasos sin huérfanos ni referencias falsas; `cargo test` 20/20 (sin cambios de código). Enlazado desde `TODO.md` y `AGENTES.md`.**

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

## Decisiones de la sesión

- GDD en `doc/gdd/`: `readme.md` (visión, bucle, matriz de trazabilidad, mantenimiento) + 12 archivos numerados `01-tablero-y-mundo.md` … `12-futuro.md`.
- Cada archivo declara `> Pasos de origen: NNN, NNN` y usa las marcas ✅/📝/💡 por mecánica.
- Lectura y extracción **paralelas con subagentes `explore`** (solo lectura): Parte1a (001–009), Parte1b (010–019), Parte2 (020–032), Parte3+4 (033–038), Parte5 (039–047). Los documentos de control (`Parte1/readme.md`, `conceptos/`, `TODO.md`, código) los gestiona directamente el agente de la sesión.

## Pasos

- [x] 1. Lanzar los 5 subagentes `explore` de extracción por parte y recoger las fichas (mecánica, parámetros numéricos exactos, tipos Bevy, controles, referencias cruzadas). — 2026-11-29 (Parte1a 001–009, Parte1b 010–019, Parte2 020–032, Parte3+4 033–038, Parte5 039–047; fichas completas con todos los números de diseño)
- [x] 2. Contrastar cada mecánica contra el estado real (`src/hex_grid.rs`, `src/game_systems.rs`, `src/main.rs`, `TODO.md`) y asignar ✅/📝/💡. — 2026-11-29 (solo 002/003 tienen código, con reserva de no registrados en `main.rs`)
- [x] 3. Escribir `doc/gdd/` completo: `readme.md` + los 12 archivos de secciones. — 2026-11-29 (13 archivos; matriz de trazabilidad con los 47 pasos en el readme)
- [x] 4. Enlazar el GDD desde `TODO.md` (cabecera) y `AGENTES.md` (sección Estructura + regla de mantenimiento). — 2026-11-29
- [x] 5. Verificar trazabilidad inversa: cada «Pasos de origen: NNN» apunta a un archivo real en `doc/`; todo número citado existe literalmente en su documento de origen. — 2026-11-29 (script: 47 refs = 47 pasos existentes, 0 falsas, 0 huérfanos)
- [x] 6. Reglas de mantenimiento continuo escritas en `doc/gdd/readme.md` (paso completado → 📝 a ✅; números de diseño viven solo en el GDD; GDD = contrato, `TODO.md` = estado de trabajo). — 2026-11-29

## Estructura resultante

```text
doc/gdd/
├── readme.md              ← guía + visión/pitch + bucle + matriz de trazabilidad + mantenimiento
├── 01-tablero-y-mundo.md  ← 002, 005, 006, 022, 043, 044–047
├── 02-turnos.md           ← 003, 007, 009, 011
├── 03-combate.md          ← 004, 010, 012, 013, 025, 026
├── 04-progresion.md       ← 015, 016, 017, 018
├── 05-economia.md         ← 003, 029, 030
├── 06-entorno.md          ← 014
├── 07-ia-enemiga.md       ← 020, 023
├── 08-victoria.md         ← 027, 028
├── 09-ui-controles.md     ← 008, 019, 021, 024, 032
├── 10-arte-y-audio.md     ← 033–036, 039–042
├── 11-arquitectura.md     ← 037, 038
└── 12-futuro.md           ← TODO.md (multiplayer, scripting, optimizaciones)
```

## Verificación

- No hay cambios de código → sin `cargo run`; `cargo test` al final solo para confirmar que nada se rompió (no debe romperse).
- Auditoría de trazabilidad inversa (paso 5): grep de «Pasos de origen» contra el listado real de `doc/`.

## Notas

- **Hallazgo de la sesión**: `doc/diseño/Documento_de_Diseno_Hex_Tactics_Final.docx.md` resultó ser el **GDD predecesor** que los pasos citan («Sección 2/4/6 del GDD») — trabajo en curso ajeno, no tocado. Registrado en `doc/gdd/readme.md` (§ Documento predecesor) y sus mecánicas sin paso recogidas en `12-futuro.md`.
- **Trabajo paralelo detectado sin tocar**: `src/combat_system.rs` + `mod combat_system;` en `main.rs` + edición del doc 004 (migración Event→Message) — alguien iniciando el paso 004 en otra sesión; el GDD mantiene 004 como 📝 hasta que quede verificado.

## Fuera de alcance

- Cambiar código, renumerar documentos, duplicar teoría de `conceptos/`, reescribir los pasos históricos.
