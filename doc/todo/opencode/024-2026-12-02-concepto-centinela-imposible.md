# Plan 024 — concepto "el centinela imposible" en `doc/conceptos/ecs/`

Sesión del 2026-12-02. Objetivo: documentar como concepto el **valor centinela imposible**, el patrón que aparece en el test `unidad_colocada_en_su_hex_con_z_10` con `Transform::from_xyz(999.0, 999.0, 999.0)` (`src/render_system.rs:275`) y que las dos baterías de tests llaman "`Transform` centinela". No se toca código.

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

## Contexto verificado

- El término solo existe hoy en los tests: `src/render_system.rs:275` (spawn con `999,999,999`) y `doc/tests/bateria-tests-render-system.md` (líneas 40 y 47 lo llaman "`Transform` centinela").
- `doc/conceptos/` tiene tres carpetas: `hex_grid/`, `ecs/`, `sistema_combate/`. El patrón es de **ECS/Bevy** (componente obligatorio del motor + detección de cambios), así que va en `doc/conceptos/ecs/`.
- Mecanismo que lo hace funcionar: `sincronizar_visuales_unidades` filtra con `Changed<PosicionHex>` (`src/render_system.rs:105`). En `bevy_ecs-0.20.1/src/query/filter.rs:926`: *"A filter on a component that only retains results the first time after they have been added **or** mutably dereferenced"* → un componente recién añadido cuenta como cambiado. La misma fuente avisa (líneas 938-942) de que lo encolado con `Commands` solo se ve tras `ApplyDeferred`.
- Cifras para el argumento de "imposible": con `RADIO_HEXAGONO = 50.0`, `a_pixel` solo produce `y` múltiplo de `radio·1.5 = 75`; un `y` de 999 exigiría `r = -13.32`, que no es entero → ningún centro de hex da (999, 999). Con el suelo 3×3 el mapa entero ocupa ±129.9 px en x y ±75 px en y. Con losetas Kenney (radio 70, doc 048) haría falta `r = -9.51`. Ventana por defecto: 1280×720 px (`bevy_window-0.20.1/src/window.rs:910`).
- Los otros tres tests de la batería usan `Transform::default()` (líneas 307, 333) u otros valores literales (360, 366): el centinela no es obligatorio, es **diagnóstico**.

## Fase 1 — Documento nuevo `doc/conceptos/ecs/el-centinela-imposible.md`

- [x] Estructura igual que `comandos-diferidos.md`: blockquote de alcance, "Qué es", por qué existe, el ejemplo del repo, tabla comparativa, trampas, "Dónde se usa en este repo", "Relacionado". — 2026-12-02
- [x] Afirmaciones sobre Bevy verificadas contra `bevy_ecs-0.20.1` (convención de la carpeta `ecs`), citando archivo y línea. — 2026-12-02
- [x] Incluir la variante de endurecimiento propuesta (`const TRANSFORM_CENTINELA` + aserción "ningún Transform queda en el centinela") **como propuesta, sin tocar `src/`**. — 2026-12-02

## Fase 2 — SVG nuevos en `doc/conceptos/ecs/assets/el-centinela-imposible/`

- [x] `nacido-imposible.svg`: los tres pasos (spawn centinela → `update()` → `Transform` real), con los valores exactos de la prueba. — 2026-12-02
- [x] `tres-formas-de-spawn.svg`: `Transform::default()` vs centinela `999,999,999` vs centinela + aserción, y qué se vería en pantalla en cada caso si el sistema fallase. — 2026-12-02
- [x] Hoja estilo de `AGENTES.md`: `viewBox`, `width="100%"`, fondo `#0f172a` `rx="12"`, hex vacíos `#1e293b`/`#334155`, acentos cian `#38bdf8`, ámbar `#f59e0b`, rojo `#f87171`, verde `#4ade80`, azul `#60a5fa`; sin emoji ni glifos tofu en texto pequeño. — 2026-12-02

## Fase 3 — Enlaces desde los documentos vivos

- [x] `doc/conceptos/ecs/readme.md`: fila nueva en "Qué hay en esta carpeta" + mención en "Orden recomendado". — 2026-12-02
- [x] `doc/tests/bateria-tests-render-system.md`: dos enlaces al concepto donde ya dice "`Transform` centinela" (bloque 2), sin reescribir el texto existente. — 2026-12-02
- [x] `doc/conceptos/hex_grid/readme.md`: enlazado desde la sección de `a_pixel` (la restricción «cada `y` es múltiplo de 1.5·radio» es la base de la imposibilidad). — 2026-12-02

## Verificación

- [x] Cada SVG nuevo parsea como XML y tiene `viewBox`. — 2026-12-02
- [x] Todas las rutas `![]()` y enlaces `[]()` del md nuevo y de los tocados resuelven a archivo existente (script de revisión de los 5 archivos tocados). — 2026-12-02
- [x] Revisión visual de los SVG en navegador (Chromium vía Playwright): primera versión de `tres-formas-de-spawn.svg` tenía texto solapado con el mapa; corregida y revisada de nuevo. — 2026-12-02
- [x] `cargo test` sigue en verde: 57 passed, 0 failed. — 2026-12-02

## Cierre

- [x] Commit **solo con los archivos de esta sesión** (el árbol de trabajo tiene cambios ajenos pendientes: `src/main.rs`, borrados de `doc/Parte3-musica/`, `doc/conceptos/ecs/fundamentos-ecs.md` sin trackear…). Sin push. — 2026-12-02
