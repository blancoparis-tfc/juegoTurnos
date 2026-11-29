# Plan: auditoría de cobertura — diseño original ↔ 47 pasos ↔ `doc/gdd/`

Sesión del 2026-11-29. Objetivo: verificar mecánica a mecánica si el **documento de diseño original** (`doc/diseño/Documento_de_Diseno_Hex_Tactics_Final.docx.md`, 14 secciones) está cubierto, reinterpretado o ignorado por los pasos `doc/Parte1`–`Parte5` y por el GDD de `doc/gdd/`, y detectar lo que la guía añade por su cuenta. **Solo lectura**: el único archivo nuevo es el informe.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

**Estado: EJECUTADO — informe en `doc/informes/informe-auditoria-diseno-original.md` (nueva carpeta). Veredictos: ~17 idénticas · 10 variantes · 17 ausentes · 14 extras de la guía · 5 huecos del GDD. Solo lectura; ningún archivo existente modificado.**

## Pasos

- [x] 1. Inventario atómico del original: descomponer sus 14 secciones en mecánicas individuales con sus números exactos (~60). — 2026-11-29
- [x] 2. Búsqueda hacia los 47 pasos: grep de cada mecánica en `doc/Parte1`–`Parte5` y veredicto por mecánica — **idéntica / variante / ausente** (las fichas de extracción de la sesión 007 son la base; el grep confirma los ausentes). — 2026-11-29 (41 términos × 3 corpus + revisión de contexto; falsos positivos «aura←restaurar» y «medic←medición» descartados)
- [x] 3. Cotejo con `doc/gdd/`: comprobar que cada mecánica del original está registrada con la marca correcta (incluida la lista 💡 de `12-futuro.md`) y anotar huecos o errores del propio GDD. — 2026-11-29 (5 huecos en D)
- [x] 4. Extras (a la inversa): mecánicas de guía/GDD ausentes en el original (grep de silencio en el original) — contraataque, minimapa, semilla procedural, habilidades H, fades de audio, sprites animados, cámara, etc. — 2026-11-29 (14 catalogadas; el «contraataque» del original es solo la mención UX de la previsualización)
- [x] 5. Redactar el informe en `doc/informes/informe-auditoria-diseno-original.md` con tablas A (no contemplado), B (diferencias), C (cosas a más), D (huecos del GDD) y una lista de decisiones abiertas. — 2026-11-29
- [x] 6. Mostrar el resumen por pantalla y cerrar el plan. — 2026-11-29

## Entregable

- `doc/informes/informe-auditoria-diseno-original.md` (nueva carpeta `doc/informes/`).
- Resumen en la conversación.

## Fuera de alcance

- Modificar `doc/gdd/`, los pasos, el original o el código. Las correcciones de D se proponen en el informe, no se aplican.
