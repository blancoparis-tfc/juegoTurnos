# Plan: cerrar los 5 huecos del GDD (tabla D de la auditoría)

Sesión del 2026-11-29. Objetivo: aplicar en `doc/gdd/` las 5 correcciones propuestas en `doc/informes/informe-auditoria-diseno-original.md` (§ D), registrando como diseño predecesor (💡 o decisión abierta) lo que el documento original contenía y el GDD no. **Solo documentación**: ni código, ni pasos, ni el original se tocan.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

**Estado: EJECUTADO — las 5 correcciones aplicadas en `01-tablero-y-mundo.md`, `04-progresion.md`, `10-arte-y-audio.md`, `12-futuro.md` y `readme.md`; verificación grep 11/11 términos y cifras. Sin cambios en código, pasos, ni informes.**

## Ediciones (5 huecos → 5 archivos)

- [x] **D1 — Rasgo Nocturno** → `12-futuro.md` (bloque herencia): 💡 nueva línea — ignora la penalización nocturna de rango y gana **+15 % evasión/daño** (§7 original). — 2026-11-29 (añadida junto a «Clima ampliado»; cifra verificada contra §7 del original: «+15% de evasión/daño»)
- [x] **D2 — Objetivos de mapa variables** → `12-futuro.md` (Gameplay extendido): sustituir la genérica «objetivos tácticos» por los tres diseños del predecesor (§8) con números — **Asedio** (retener **70 % de las casas 3 rondas** antes de la nieve; depende de la captura de casas, aún inexistente), **Escolta/Extracción** (héroe a un hexágono de fuga; depende de ZoC/emboscadas), **Supervivencia** (**10 rondas** en Colinas con bono de altura). — 2026-11-29 (cifras verificadas literalmente en las líneas 102–104 del original)
- [x] **D3 — Nomenclatura de rangos** → `12-futuro.md` (Decisiones abiertas) + nota enlazada en `04-progresion.md`: **Recluta (1) / Veterano (2) / Élite (3)** del predecesor (§5) vs nivel numérico desde 0 (017/018) y «Veterano #N» del `.ron` (015/016). — 2026-11-29 (rangos verificados en la línea 62 del original)
- [x] **D4 — Dirección de arte predecesora** → `10-arte-y-audio.md`: párrafo «Estilo predecesor (superado)» (§10 original: figuras de juego de mesa, fichas estáticas, marcos/medallas por código, tint+partículas), sustituido por 041/040/042; y fila **arte** en «Divergencias conocidas» del `readme.md`. — 2026-11-29 (elementos verificados en las líneas 115–118 del original)
- [x] **D5 — Visión por unidad (`Vision: U`)** → `01-tablero-y-mundo.md` (niebla): 💡 variante predecesora (§3) — visión como estadística por unidad vs radio fijo 3/2 +1 explorador (043). — 2026-11-29 (verificado en la línea 29 del original)

## Adicionales de coherencia

- [x] `readme.md`: refrescar la línea «Última revisión» de la sesión. — 2026-11-29 (también nuevo punto «Arte» en Divergencias conocidas, hecho con D4)
- [x] Verificación: grep de los términos nuevos (`Rasgo Nocturno`, `Escolta`, `Supervivencia`, `Vision: U`, `fichas estáticas`, `Élite`) en sus destinos, y comprobación literal de los números (+15 %, 70 %, 3 rondas, 10 rondas, +10 %) contra el original. — 2026-11-29 (11/11 términos localizados; Select-String sobre el original confirmó +15 %, 70 %, 3/10 rondas y «Vision: U» literal)

## Fuera de alcance

- Cerrar las decisiones de la tabla E del informe (solo se registran huecos, no se decide).
- Modificar `doc/informes/`, `doc/diseño/`, los 47 pasos o `src/`. El informe queda como registro histórico intacto.
