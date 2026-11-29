# Plan: documento de concepto del Flanqueo Colectivo (`conceptos/sistema_combate/`)

Sesión del 2026-11-29. Objetivo: el flanqueo colectivo solo está repartido entre el contrato de diseño (GDD 03) y los pasos (`004`, `012`, `014`, `018`, `025`); **no hay documento de concepto**. Crear la carpeta de teoría `doc/conceptos/sistema_combate/` con `readme.md` guía y `flanqueo-colectivo.md`, ilustrado con **SVGs externos** (subcarpeta homónima `assets/flanqueo-colectivo/`, estilo `conceptos/hex_grid/`, renderizan en la preview Markdown de Zed). **Solo documentación**: no se toca código ni se cambian reglas ni números del GDD (los números canónicos siguen viviendo en el GDD; el concepto los enlaza y los usa en ejemplos).

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

**Estado: EJECUTADO — 2026-11-29. Concepto creado (`readme.md` + `flanqueo-colectivo.md`) con 4 SVG; script de verificación: 4/4 SVG parsean como XML con `viewBox` y 32/32 enlaces e imágenes (incluido el nuevo enlace del GDD) resuelven a archivo existente. Revisión visual de los 4 diagramas en navegador: un ajuste (mini-texto «Bosque +5» dentro del hex del objetivo, eliminado por solaparse con la etiqueta).**

## Fase 0 — Reconocimiento

- [x] Confirmar que no existe concepto del flanqueo: `doc/conceptos/` solo tiene `hex_grid/` y `ecs-bevy.md`. — 2026-11-29 (grep de «flanqueo» en doc/: 48 coincidencias, ninguna en conceptos/)
- [x] Fijar la semántica exacta del predicado leyendo `verificar_flanqueo_colectivo` en `004` (líneas 171–191): `HashSet` de rasgos de los aliados **en el anillo de radio 1** (incluido el propio atacante, que nunca puede auto-flanquearse) y `∃r ∉ rasgos_atacante`. — 2026-11-29
- [x] Números canónicos para los ejemplos (solo lectura del GDD 03): Comandante 25 / Orco Def 5, Bosque +5, `round(25×1.25×1.15)=36`, sin flanqueo `36−10=26`, con flanqueo `36−0=36`. — 2026-11-29

## Fase 1 — Documentos de concepto

- [x] `doc/conceptos/sistema_combate/readme.md`: guía de la carpeta al estilo de `hex_grid/readme.md` — qué cubre, tabla de documentos, nota de que el contrato y los números viven en GDD 03, y enlaces a `hex_grid` (geometría) y a los pasos de origen. — 2026-11-29 (enlace a 025 con angle brackets por los paréntesis de su nombre)
- [x] `doc/conceptos/sistema_combate/flanqueo-colectivo.md`: teoría del mecanismo — 2026-11-29 (secciones 1–6 + referencias)
  1. geometría: solo cuenta el anillo de radio 1 (enlaza `../hex_grid/assets/readme/tabla-vecinos.svg`, **no se redibuja** — regla anti-duplicación)
  2. pseudocódigo fiel a `004`: unión de rasgos del anillo + predicado `∃r ∉ rasgos_atacante`; los dos detalles que se escapan (el atacante vuelca sus propios rasgos pero no puede auto-flanquearse; basta un solo rasgo nuevo)
  3. qué anula y por qué (armadura **y** cobertura → `defensa_efectiva = 0`; no toca los multiplicadores)
  4. por qué los contraataques nunca flanquean (012)
  5. sinergia multi-rasgo de los veteranos en las dos direcciones (018)
  6. tabla de casos frontera (distancia 2, arquero a rango 2, enemigos en el anillo, agua con `max(0,…)`)

## Fase 2 — Diagramas SVG (`assets/flanqueo-colectivo/`)

Hoja de estilo idéntica a `conceptos/hex_grid/`: `viewBox` autoescalado, hex pointy-top radio 15 (pasos 26 en `q`, (13,−22.5) en `r`), fondo `#0f172a` redondeado, hexes `#1e293b`, acentos cian/ámbar/rojo/verde/azul, texto embebido, sin JS ni `<image>`.

- [x] `anillo-rasgos.svg`: objetivo (Orco) al centro, 6 casillas del anillo, Comandante atacando (E) y Arquero adyacente (O); panel con la evaluación paso a paso del `HashSet` hasta «¡FLANQUEO!». — 2026-11-29
- [x] `casos-activacion.svg`: rejilla 2×2 de mini-tableros — aliado con el mismo rasgo ✗ / rasgo distinto ✓ / aliado a distancia 2 ✗ / atacante en solitario ✗ (el atacante con rasgos = {Infantería Ligera} en todos). — 2026-11-29
- [x] `multi-rasgo.svg`: veterano `[Infantería Ligera, Caballería]` como atacante (difícil de sorprender, aliado `[Inf]` → ✗) y como aliado de apoyo (`[Dist]` → ✓): el «doble de posibilidades» de 018 explicado por conjuntos. — 2026-11-29
- [x] `que-anula.svg`: tubería de daño con los números canónicos — sin flanqueo `36 − (5+5) = 26`; con flanqueo `36 − 0 = 36` con los chips de armadura y cobertura tachados; nota `≥1` y de que los multiplicadores no se tocan. — 2026-11-29

## Fase 3 — Cross-links y verificación

- [x] Enlazar desde `doc/gdd/03-combate.md` (junto a la regla de flanqueo, línea ~53) al documento de concepto — una línea, sin tocar la regla. — 2026-11-29
- [x] Script de verificación: los 4 SVG parsean como XML con `viewBox`, todas las rutas `![]()` y los enlaces internos (`gdd`, `hex_grid`, pasos `004/012/014/018/025`) resuelven a archivo existente. — 2026-11-29 (`verif-concepto.ps1`: 4/4 XML OK, 32/32 enlaces OK; cubre también el enlace nuevo del GDD)
- [x] Revisión visual: renderizar los 4 SVG en navegador y corregir recortes, desbordes o glifos tofu antes de dar por buena la casilla. — 2026-11-29 (los ✗ ✓ « » tachados renderizan bien; único defecto: texto solapado dentro del hex del objetivo en `anillo-rasgos.svg`, corregido y re-renderizado)

## Fuera de alcance

- Cambiar reglas o números del GDD; tocar `src/` (incluido el `combat_system.rs` en curso del working tree).
- Diagramas de otras mecánicas de combate (triángulo, altura, contraataque) — el GDD 03 ya los ilustra; aquí solo la teoría del flanqueo.
- Push a `origin`: los cambios quedan locales; el force-push tras el `filter-repo` es asunto aparte pendiente de confirmar.
