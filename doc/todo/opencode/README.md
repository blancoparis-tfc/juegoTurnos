# Todos de OpenCode

En este proyecto, los planes y listas de tareas (todos) que generan las sesiones de OpenCode se guardan aquí como archivos Markdown, un archivo por plan/sesión.

## Convención

- Nombre: `NNN-AAAA-MM-DD-<slug>.md` — `NNN` es un correlativo por antigüedad (3 dígitos: `001`, `002`, …; el nuevo plan toma el mayor número existente + 1). Ej.: `001-2026-11-28-configurar-tests-hex-tactics.md`.
- Formato: lista de tareas con casillas `- [ ]` / `- [x]`, igual que `TODO.md`.
- Actualizar el mismo archivo a medida que se completan tareas; no crear uno nuevo por cada cambio.
- El agente que ejecuta el plan marca las casillas `- [x]` al completar cada paso (solo si quedó verificado) y firma la línea con `— AAAA-MM-DD`.
- Al terminar el plan, la sesión debe mencionar la ruta del archivo.

Estos archivos son histórico/visibilidad para el humano; el estado vivo del trabajo sigue en `TODO.md` (si el plan afecta al roadmap del proyecto, reflejarlo allí también).
