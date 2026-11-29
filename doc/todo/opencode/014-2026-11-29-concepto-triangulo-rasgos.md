# Plan: concepto «Triángulo de rasgos» en `conceptos/sistema_combate/`

Sesión del 2026-11-29. Objetivo: crear `doc/conceptos/sistema_combate/triangulo-de-rasgos.md`, el documento de **teoría** del triángulo de rasgos (hermano de `flanqueo-colectivo.md`), que hoy no existe: el triángulo está repartido entre el GDD 03 (números canónicos + SVG de diseño), el readme del módulo (capa código) y la batería de tests (los 6 pares del código). **Solo documentación**: no se toca `src/` ni se cambian números del GDD.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

**Estado: EJECUTADO — 2026-11-29. `triangulo-de-rasgos.md` creado con 3 SVG en `assets/triangulo-de-rasgos/`; cross-links con readme y GDD 03; verificación: 3/3 SVG XML con `viewBox`, todos los enlaces de la carpeta + GDD 03 resuelven, revisión visual con 2 correcciones (etiquetas de estado atravesadas en `ciclo-ampliado`, etiquetas de flechas solapadas en `tablero-ventaja`).**

## Fase 1 — `triangulo-de-rasgos.md`

- [x] Por qué un ciclo y no una jerarquía: piedra-papel-tijera táctil (ninguna unidad domina), el `+0.25` idéntico en las tres aristas como equilibrio, y la asimetría de la tupla `(atk, def)` (espejos neutros). Números canónicos enlazados al GDD 03, no reescritos. — 2026-11-29
- [x] El triángulo ampliado y la arista pendiente: el diseño (018) quiere 4 rasgos y 4 aristas (Inf→Dist, Dist→Cab, Cab→Inf, **Anticaballería→Caballería**); el código hoy tiene 3 aristas en el `match` y la variante `Anticaballeria` **ni siquiera está en el enum** `RasgoCombate`. Tabla arista → diseño → estado en el código (✅/📝). — 2026-11-29
- [x] Álgebra de híbridos: la ventaja como búsqueda `∃ arista` sobre el producto `rasgos_atk × rasgos_def` (doble bucle); ejemplo de matriz de pares resuelto; relación con el multi-rasgo del flanqueo (mismo `Vec`, regla distinta) con enlace a `flanqueo-colectivo.md`. — 2026-11-29 (el ejemplo de matriz se ajustó a `[Inf, Dist]` para tener exactamente UNA celda ganadora, más pedagógico)
- [x] Cierre honesto: qué fija la batería de tests (enlace a `bateria-tests-combat-system.md` y a su SVG de 6 pares) y qué cambiará al implementar 018. Sección de referencias. — 2026-11-29

## Fase 2 — 3 SVGs en `assets/triangulo-de-rasgos/`

Hoja de estilo de `conceptos/` (hex pointy-top r15, fondo `#0f172a`, acentos canónicos, Zed-compatible). No redibujar el triángulo base canónico del GDD: estos diagramas son complementarios.

- [x] `ciclo-ampliado.svg` (esquema): los 4 rasgos del diseño con las 3 aristas verdes ✅ implementadas y Anticaballería→Caballería en ámbar discontinuo 📝 pendiente; nota de que el enum aún no tiene el 4.º rasgo. — 2026-11-29 (revisión visual: etiquetas de estado subidas sobre las cajas, las atravesaban las líneas de retorno)
- [x] `hibridos-pares.svg` (esquema): matriz de pares de `[Dist, Cab] vs [Inf, Cab]` — «basta una arista», celda ganadora resaltada, fila/columna de la tupla ordenada. — 2026-11-29 (en el doc la matriz final es `[Dist, Cab] vs [Inf, Dist]`: una sola celda ✓)
- [x] `tablero-ventaja.svg` (**tablero hex**): el triángulo en juego — mismo atacante 25/[Inf] contra `[Dist]` (ventaja: `round(25×1.25)=31`) y contra `[Cab]` (sin ventaja: 25), resuelto sobre casillas adyacentes con la cuenta anotada; números del código actual etiquetados como tales. — 2026-11-29 (revisión visual: etiquetas de flechas acortadas, casi chocaban)

## Fase 3 — Cierre y verificación

- [x] Cross-links: fila nueva en la tabla «Documentación de esta carpeta» del readme; enlace de una línea desde la sección `RasgoCombate` del readme al nuevo doc; enlace de una línea desde la sección «Triángulo de rasgos» del GDD 03 al concepto (como el de flanqueo); tabla de referencias del nuevo doc (GDD 03, readme del módulo, flanqueo, batería de tests, paso 004/018). — 2026-11-29
- [x] Script de verificación: los 3 SVG nuevos parsean como XML con `viewBox`, y todas las rutas `![]()` y enlaces internas (nuevo md + readme tocado + GDD 03) resuelven a archivo existente. — 2026-11-29 (`verif-concepto.ps1`: 12/12 SVG de la carpeta OK, `RESULTADO: TODO OK`; chequeo aparte de enlaces del nuevo md y del GDD 03: 0 rotos)
- [x] Revisión visual de los 3 SVG en navegador antes de firmar (recortes, desbordes, solapamientos, glifos tofu). — 2026-11-29 (2 correcciones aplicadas: `ciclo-ampliado` y `tablero-ventaja`; `hibridos-pares` limpio a la primera)

## Fuera de alcance

- Tocar `src/` (añadir `Anticaballeria` al enum es trabajo del paso 018, no del doc); cambiar números o decisiones del GDD; redibujar el triángulo base canónico (vive en `gdd/assets/03-combate/`) o la geometría de `hex_grid`.
