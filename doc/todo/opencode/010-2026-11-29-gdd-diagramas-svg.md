# Plan: diagramas SVG para el GDD

Sesión del 2026-11-29. Objetivo: ilustrar `doc/gdd/` con **diagramas, esquemas y ejemplos jugados sobre el tablero hexagonal**, en **SVGs externos** incrustados con `![...](assets/...)`, al estilo ya probado de `doc/conceptos/hex_grid/` (se renderizan en la preview Markdown de Zed). **Solo documentación**: no se toca código ni pasos; las reglas y números del GDD no cambian, solo se añaden imágenes y enlaces.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado (SVG bien formado + imagen referenciada en su sección).

**Estado: EJECUTADO — 19 SVG creados y referenciados; script de verificación: 19/19 SVG parsean como XML con `viewBox` y 21/21 rutas `![]()` resuelven a archivo existente. Revisión visual renderizando cada SVG en navegador: corregidos recortes de `viewBox`, pies desbordados, etiquetas solapadas, la escala de la barra de XP (ahora 100/300/600 acumuladas) y glifos no soportados (☾ ① 💡) antes de dar por bueno.**

## Fase 0 — Convenciones

- [x] Crear carpetas `doc/gdd/assets/<seccion>/` (`readme`, `01-tablero`, `02-turnos`, `03-combate`, `04-progresion`, `05-economia`, `06-entorno`, `07-ia`, `08-victoria`), imitando la regla de `conceptos/` (diagramas de un md, en subcarpeta homónima). — 2026-11-29 (9 carpetas creadas vía los propios SVG)
- [x] Hoja de estilo compartida (párrafo «📐 Diagramas» en `readme.md` del GDD): `viewBox` + `max-width`, hexágonos pointy-top radio 15 (pasos 26 en q, (13,−22.5) en r), paleta slate `#0f172a`/`#1e293b`/`#475569` + acentos cian `#38bdf8`/ámbar `#f59e0b`/rojo `#f87171`/verde `#4ade80`/azul `#60a5fa`, `system-ui`, texto dentro del SVG, sin JS ni `<image>`. — 2026-11-29 (sección «📐 Diagramas» añadida al readme del GDD)
- [x] Regla anti-duplicación: la geometría ya dibujada en `conceptos/hex_grid/assets/readme/` (invariante, vecinos, distancia, hashmap) **no se redibuja**; `01-tablero-y-mundo.md` enlaza esos SVG. — 2026-11-29 (01 incrusta `invariante-constructores.svg` y `tabla-vecinos.svg` de conceptos + párrafo de enlace)

## Fase 1 — Diagramas (uno por casilla)

- [x] `readme.md` → `assets/readme/bucle-juego.svg`: el bucle de juego como ciclo gráfico (despliegue → iniciativa → turno/PA → cierre de ronda → XP → victoria/tienda → guardado → mapa N+1). — 2026-11-29
- [x] `01` → `assets/01-tablero/mapa-procedencial.svg`: tablero radio 4 (61 hex) con los biomas reales de las ondas sinusoidales para semilla 1042 (nivel 1), y las 9 casillas de despliegue forzadas a Llanura con sus coordenadas. — 2026-11-29 (biomas calculados con las fórmulas de 022: 21 Llanura / 21 Bosque / 13 Montaña / 6 Agua, total 61)
- [x] `01` → `assets/01-tablero/niebla-tres-estados.svg`: Visible/Explorado/Inexplorado alrededor de un aliado (radio día 3, noche 2), con los tres niveles de velo. — 2026-11-29
- [x] `01` → `assets/01-tablero/capas-z.svg`: corte lateral de las capas Z canónicas (0 → 20). — 2026-11-29
- [x] `02` → `assets/02-turnos/cola-iniciativa.svg`: cola ordenada por velocidad con `indice_actual` recorriéndola. — 2026-11-29
- [x] `02` → `assets/02-turnos/limpieza-cola.svg`: los tres casos de reajuste de `limpiar_cola_iniciativa` (011) con el ejemplo `[Héroe, Orco, Soldado]`. — 2026-11-29
- [x] `02` → `assets/02-turnos/ciclo-ronda.svg`: turno → fin de turno → ¿cola agotada? → `EventoFinRondaGlobal` → economía + recarga PA + entorno. — 2026-11-29
- [x] `03` → `assets/03-combate/triangulo-rasgos.svg`: triángulo Infantería/Distancia/Caballería con la arista ampliada Anticaballería→Caballería en ámbar (decisión GDD). — 2026-11-29
- [x] `03` → `assets/03-combate/ejemplo-flanqueo-altura.svg`: números sobre tablero 3×3: Comandante 25 ×1.25 rasgo ×1.15 altura vs Orco en bosque flanqueado → `36 − 0 = 36`. — 2026-11-29
- [x] `03` → `assets/03-combate/contraataque.svg`: cadena de longitud 1 (×0.75, sin PA, sin contra-contraataque) y la inmunidad del arquero a distancia 2. — 2026-11-29
- [x] `03` → `assets/03-combate/anillos-clic.svg`: anillos cian (vecinas libres), rojos (enemigos en rango) y aliado adyacente sin anillo = bloqueo físico. — 2026-11-29
- [x] `04` → `assets/04-progresion/curva-niveles.svg`: umbrales 100/200/300, XP +50/+10, mejoras héroes (15,4,2) vs regulares (10,3,1), curación +bono+10. — 2026-11-29
- [x] `04` → `assets/04-progresion/vida-del-veterano.svg`: flujo entre batallas: batalla → fatiga +1 → vel −2 → +30 curación → mapa N+1 (nunca vuelve a tope). — 2026-11-29
- [x] `05` → `assets/05-economia/flujo-oro.svg`: ingresos (casas 30/ronda, victoria +100, exploración +50) vs gastos (mantenimiento 10/unidad, tienda 60/80/40). — 2026-11-29
- [x] `05` → `assets/05-economia/oleadas-nivel.svg`: las 4 casillas de spawn enemigas sobre hexes y su aparición por nivel con escalado +15 PV/+3 Daño/+1 Def. — 2026-11-29
- [x] `06` → `assets/06-entorno/ciclo-dia-noche.svg`: rondas 1–9 con Noche en la 4 y alba en la 7, anotando visión 3→2 y rango arquero →1. — 2026-11-29
- [x] `07` → `assets/07-ia/ruta-a-estrella.svg`: orco bordeando el lago: costes 1/2/3 por casilla, agua `None`, previsualización verde (paga) vs naranja (no alcanza). — 2026-11-29
- [x] `07` → `assets/07-ia/ia-prioridades.svg`: flujo de las 3 prioridades (atacar al de menos vida → A* al aliado más cercano → fin de turno), pulso de 0.6 s. — 2026-11-29
- [x] `08` → `assets/08-victoria/maquina-estados.svg`: `EnCombate → Victoria/Derrota`, guardado automático, tienda, `ENTER` → semilla `(nivel+1)×1042` → mapa nuevo; `F9` en derrota. — 2026-11-29

## Fase 2 — Inserción y verificación

- [x] Cada `![...](assets/<seccion>/<archivo>.svg)` incrustado bajo el párrafo que ilustra, sin alterar el texto de reglas. — 2026-11-29 (21 referencias en 9 archivos)
- [x] Enlaces a los SVG de `conceptos/hex_grid` desde `01-tablero-y-mundo.md` (geometría no duplicada). — 2026-11-29
- [x] Verificación: todos los SVG parsean como XML y todas las rutas `![]()` referencian archivos existentes (script de comprobación). — 2026-11-29 (`verif-gdd.ps1`: 19/19 SVG válidos con viewBox, 21/21 rutas OK)
- [x] `readme.md` del GDD: sección «📐 Diagramas» + regla en «Mantenimiento» + refrescar «Última revisión». — 2026-11-29 (punto 5 del mantenimiento: los números cambiados exigen actualizar el SVG que los muestra)

## Fuera de alcance

- Diagramas para 09 (UI), 10 (arte/audio), 11 (arquitectura) y 12 (futuro): quedan para otra sesión si hace falta.
- Cambiar cualquier número o regla del GDD; tocar `doc/tests/` o `conceptos/`; tocar `src/`. El enlace de 01 a conceptos es de solo lectura.
