# Plan 026 — concepto «`world_mut()`: la puerta directa al World» en `doc/conceptos/ecs/`

Sesión del 2026-12-03. Objetivo: documentar en `doc/conceptos/ecs/` qué es `world_mut()`,
para qué sirve, cuándo/dónde se usa (y cuándo NO) dentro de este juego, con ejemplos reales
del repo y diagramas SVG. **No se toca `src/`.**

> **Cómo se marca el progreso**: el agente que ejecute el plan marca cada paso como `[x]` en este archivo al completarlo, con la fecha al final de la línea (`— AAAA-MM-DD`), solo si quedó verificado.

## Contexto verificado (antes de escribir)

- `world_mut()` aparece en el repo **solo en módulos de tests** (26 coincidencias):
  - `src/combat_system.rs:320` — helper `spawn_unidad` monta unidades con
    `app.world_mut().spawn((...)).id()`; `:778` — `app.world_mut().despawn(atk)` para
    simular el contraataque previo del test.
  - `src/game_systems.rs:190–286` — siembra `ColaIniciativa`/`TesoreriaJugador` y unidades
    antes de cada `app.update()`.
  - `src/render_system.rs:145–363` — siembra visuales y lee estado entre `update()`
    (`app.world_mut().query::<&CasillaVisual>()`, `get_mut::<PosicionHex>`).
- Dentro de los **sistemas** del juego no se usa `world_mut()`: se usan parámetros de
  sistema (`Commands`, `Query`, `ResMut`, `MessageReader`) — ver `render_system.rs:38`,
  `combat_system.rs:147,232`. Esa contraposición es el eje del documento.
- Los tests montan su `App` con `MinimalPlugins` (regla del repo: nunca `DefaultPlugins`).
- Convención de la carpeta `ecs` (leer `doc/conceptos/ecs/readme.md` §«Convención de
  verificación»): toda afirmación sobre la API se comprueba contra la fuente fijada en
  `Cargo.toml` (`bevy_ecs-0.20.1` / `bevy_app-0.20.1` en
  `~/.cargo/registry/src/*/`), citando archivo y línea.

## Fase 1 — Documento nuevo `doc/conceptos/ecs/world-mut.md`

- [x] Estructura calcada de `comandos-diferidos.md` / `el-centinela-imposible.md`:
      blockquote de alcance, «Qué es», «Para qué sirve», «Dónde se usa en este repo»,
      tabla comparativa, «Trampas», «Relacionado». — 2026-12-03
- [x] Secciones de contenido: — 2026-12-03
  1. **Qué es**: `App::world_mut(&mut self) -> &mut World` — acceso *directo y exclusivo*
     al `World`, sin pasar por parámetros de sistema. Verificar firma en
     `bevy_app-0.20.1/src/app.rs` y métodos usados (`spawn`, `despawn`, `get_mut`,
     `resource_mut`, `insert_resource`, `query`) en `bevy_ecs-0.20.1/src/world/`.
  2. **Las dos puertas al World** (esqueleto del diagrama 1): dentro de un schedule, un
     sistema solo toca el mundo a través de sus parámetros (`Query`, `Commands` → cola
     diferida + `ApplyDeferred`, `ResMut`, mensajes); `world_mut()` es la otra puerta:
     préstamo `&mut` total, solo válida **entre** `app.update()` (o fuera del schedule).
  3. **Cuándo se usa en este juego** (con citas reales):
     - *Preparar el mundo en tests*: `spawn_unidad` (`combat_system.rs:320`), siembra de
       recursos (`game_systems.rs:190–223`), forzar una precondición («el atacante ya no
       existe», `combat_system.rs:778`).
     - *Observar el resultado entre `update()`*: queries de aserción
       (`render_system.rs:167–250`).
     - *Setup fuera de schedule*: arranque del juego / `add_systems(Startup)` — mencionar
       que el repo aún no tiene este caso real (`main.rs` no registra recursos aún).
  4. **Cuándo NO**: dentro de un sistema normal. Por qué: rompe el paralelismo (exclusión
     total), choca con el préstamo de `Commands`/`Query` (enlazar
     `comandos-diferidos.md`), y `spawn` inmediato se aplica *ya* en vez de en
     `ApplyDeferred`, cambiando el orden observable. Mencionar la vía legítima dentro de
     un schedule — **sistema exclusivo** `&mut World` — solo si se verifica su API exacta
     en 0.20.1 (`.exclusive()` / `ExclusiveWorldParam`); si no se confirma, omitirlo o
     marcarlo como nota.
- [x] Tabla comparativa final: `Commands` vs parámetros (`Query`/`ResMut`) vs
      `world_mut()` — «cuándo», «¿inmediato o diferido?», «¿dónde es legal?», con filas
      apuntando a líneas del repo. — 2026-12-03
- [x] Tabla de glifos seguros y estilo de la carpeta (sin emoji en texto pequeño). — 2026-12-03

## Fase 2 — SVG nuevos en `doc/conceptos/ecs/assets/world-mut/`

- [x] `dos-puertas-al-world.svg`: el `World` al centro; puerta izquierda «dentro de
      Update» (sistema → `Query` escribe ya, `Commands` encola → `ApplyDeferred`), puerta
      derecha «entre `update()`» (`app.world_mut()` → préstamo `&mut` total). Con las
      líneas reales del repo como etiquetas (`combat_system.rs:320`, `render_system.rs:167`). — 2026-12-03
- [x] `linea-de-tiempo-update.svg`: franja `app.update()` [sistemas… → ApplyDeferred]
      y la zona legal de `world_mut()` **fuera** de la franja, marcando con ✗ usarla
      dentro de un sistema; ejemplos de test reales (spawn → `update()` → aserción). — 2026-12-03
- [x] Hoja de estilo de `AGENTES.md`: `viewBox` autoescalado + `width="100%"`, fondo
      `#0f172a` `rx="12"`, paneles `#1e293b`/`#334155`, acentos cian `#38bdf8`,
      ámbar `#f59e0b`, rojo `#f87171`, verde `#4ade80`, azul `#60a5fa`; solo glifos ✓ ✗ ▲ · «». — 2026-12-03

## Fase 3 — Enlaces desde los documentos vivos

- [x] `doc/conceptos/ecs/readme.md`: fila nueva en «Qué hay en esta carpeta» + hueco en
      «Orden recomendado» (tras `comandos-diferidos.md`, porque explica el «por qué» de
      usar `Commands` dentro de sistemas). — 2026-12-03
- [x] `doc/conceptos/ecs/comandos-diferidos.md`: una línea en «Relacionado» hacia
      `world-mut.md` (contraste inmediato vs diferido). — 2026-12-03
- [x] `doc/tests/bateria-tests-*.md`: solo si alguna batería dice «`world_mut()`» o el
      helper `spawn_unidad`, enlazar el concepto sin reescribir texto existente. — 2026-12-03
      (fila «`world_mut().spawn(bundle)`» de `bateria-tests-combat-system.md`)

## Verificación

- [x] Cada SVG nuevo parsea como XML y tiene `viewBox` (`[xml](Get-Content …)` en PowerShell). — 2026-12-03
- [x] Todas las rutas `![]()` y enlaces `[]()` del md nuevo y de los tocados resuelven a
      archivo existente. — 2026-12-03
- [x] Revisión visual de los SVG en navegador: sin recortes, desbordes, solapamientos ni
      glifos tofu. — 2026-12-03 (Edge headless sobre un `http.server` local; Playwright
      dio timeout de arranque)
- [x] Citas de código (`archivo:línea`) comprobadas contra `src/` tal como está hoy. — 2026-12-03
      (`dibujar_tablero_inicial` corregido a `render_system.rs:37`)
- [x] `cargo test` sigue en verde (solo se tocan docs; ejecutar para confirmar). — 2026-12-03
      (57 passed, 0 failed)

## Cierre

- [x] Marcar todas las casillas de este plan con fecha. — 2026-12-03
- [x] Commit **solo con los archivos de esta sesión** (docs + SVGs + plan). Sin push salvo
      que se pida. — 2026-12-03
