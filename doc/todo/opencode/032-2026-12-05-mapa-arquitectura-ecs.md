# Plan 032 — Documento de arquitectura ECS (mapa vivo) + regla de mantenimiento en AGENTES.md

**Fecha:** 2026-12-05 · **Estado:** completado (F7 y F12 cerradas por el plan 033, commits del 2026-12-06)

> Al ejecutarlo, copiar a `doc/todo/opencode/032-2026-12-05-mapa-arquitectura-ecs.md` y firmar casillas conforme se verifican.

## Objetivo

Crear `doc/arquitectura/readme.md`: el **mapa de todos los tipos Bevy del proyecto** — componentes, recursos, mensajes y tipos puros — con, para cada uno:

- **dónde** está definido (archivo y línea real del código),
- **quién lo usa** (sistemas que lo escriben / leen, con firma de consulta: `Res<T>`, `Query<&mut T>`, `MessageReader<M>`…),
- **relaciones** entre ellos (bundles por entidad, flujos por recurso, cadenas de mensajes),
- **estado de registro** (¿está enganchado en `main.rs`? ¿tiene tests? ¿de qué batería?).

Y un **mapa general de una sola figura** que lo muestre todo, más diagramas separados por módulo cuando el general no dé para más.

Además: una **regla de mantenimiento** en `AGENTES.md` — cada sesión que cree, modifique o borre un componente/recurso/mensaje/sistema debe actualizar este documento en el mismo commit.

## Inventario verificado hoy (2026-12-05, greps contra `src/`)

El documento se escribe contra ESTO, re-verificando números de línea al ejecutar (acaban de cambiar `hex_grid.rs`/`game_systems.rs` con el traslado de `TableroTactico`).

### Tipos del proyecto

| Tipo | Categoría | Archivo | Quién lo usa |
|---|---|---|---|
| `HexCoord` (+ `new/distancia_a/obtener_vecino/a_pixel/desde_pixel`, `VECINOS_DIRECCIONALES`) | tipo puro (no Bevy) | `hex_grid.rs` | todo el mundo: `game_systems`, `combat_system`, `render_system` |
| `TipoTerreno` | tipo puro (`#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]`) | `hex_grid.rs` | valor de `TableroTactico`; tests bloque 5 |
| `RADIO_HEXAGONO` | constante | `render_system.rs:17` | `dibujar_tablero_inicial`, `sincronizar_visuales_unidades`, `detectar_clic_tablero`; minimapa (044, futuro) |
| `Unidad` (marker), `PosicionHex`, `Estadisticas`, `PuntosAccion`, `EconomiaUnidad`, `EstadoGuardia` | `Component` | `game_systems.rs:9-37` | sistemas `calcular_linea_de_tiempo`, `sistema_movimiento_tactico`, `sistema_economia_ronda`; `sincronizar_visuales_unidades` (con `With<Unidad>`); `procesar_combate`/`gestionar_bajas` |
| `TesoreriaJugador`, `ColaIniciativa`, `TableroTactico` | `Resource` | `game_systems.rs:46-59` | `sistema_economia_ronda` / `calcular_linea_de_tiempo` + movimiento / (aún solo por tests y futuro 007 — NADIE lo consume aún en sistemas) |
| `EventoOrdenMovimiento` | `Message` | `game_systems.rs:64` | **declarado pero sin emisor ni lector todavía** (lo conectará el paso 007 al reescribir `sistema_movimiento_tactico` con `MessageReader`) |
| `PerfilCombate`, `Experiencia`, `Elevacion` (enum), `RasgoCombate` (enum) | `Component` / tipos puros | `combat_system.rs:15-43` | `procesar_combate`, `gestionar_bajas` |
| `EventoAtaque`, `EventoUnidadEliminada` | `Message` | `combat_system.rs:66,75` | `procesar_combate` (`MessageReader<EventoAtaque>`), `gestionar_bajas` (lector de bajas); emisores: aún nadie en la app |
| `CasillaVisual` (marker) | `Component` | `render_system.rs:23` | lo spawn `dibujar_tablero_inicial`; lo consultan `sincronizar_visuales_unidades` y los tests |
| `CasillaBajoCursor` | `Resource` | `render_system.rs:33` | lo escribe `detectar_clic_tablero`; lo leerá 007; tests bloque 3 |
| recursos del `mod tests` de combat (l. 251, 275) | scaffolding de test | `combat_system.rs` | **NO van al mapa** (o en anexo «andamios de test»): son andamiaje interno de la batería |

### Piezas de Bevy que el proyecto ya toca (tabla aparte en el doc)

`Window` + `PrimaryWindow`, `ButtonInput<MouseButton>`, `Camera`, `Camera2d`, `GlobalTransform`, `Transform`, `Mesh2d`, `MeshMaterial2d<ColorMaterial>`, `Assets<Mesh>`, `Assets<ColorMaterial>`, `Color`, `Vec2`/`Vec3` — con quién las consume cada sistema (p. ej. `Camera`+`GlobalTransform` solo en `detectar_clic_tablero`; `Assets<Mesh>` en `dibujar_tablero_inicial`). Verificar contra la guía y `bevy-manual` (0.20.1), no de memoria.

### Sistemas (nodos del grafo)

`dibujar_tablero_inicial` (Startup, sin registrar), `sincronizar_visuales_unidades`, `detectar_clic_tablero` (Update, sin registrar) — `render_system.rs`; `calcular_linea_de_tiempo`, `sistema_movimiento_tactico`, `sistema_economia_ronda` — `game_systems.rs`; `procesar_combate`, `gestionar_bajas` — `combat_system.rs`. **Todos sin registrar en `main.rs`** (estado real: `main.rs` solo añade `DefaultPlugins`; documentarlo en el mapa como deuda, sin cambiar código).

## Decisiones de estructura (proponer, ajustar si el humano prefiere otra)

- Ubicación: **`doc/arquitectura/`** (nueva, como `conceptos/` y `tests/`: carpeta con `readme.md` de guía y SVG en `assets/`).
- El doc se declara **fechado y derivado del código**: la fuente de verdad es `src/`; el doc la fotografía. Cada tabla cita `archivo:línea`.

---

## Fases

- [x] **F0 — Re-verificar el inventario contra el árbol actual.** Grep de `derive\((Component|Resource|Message)\)`, `pub struct|pub enum|pub fn`, y de cada nombre del inventario en todos los `src/*.rs` para construir la matriz exacta «tipo × sistema que lo lee/escribe» con líneas reales (el traslado de `TableroTactico` acabó de mover números). Para las piezas de Bevy usadas, confirmar firma/ubicación con `bevy-manual` (0.20.1). — 2026-12-05 (20 derives = 17 propios + 3 andamios de test; firmas leídas del código; `Message/MessageReader/MessageWriter` confirmados en `bevy::ecs::message` de 0.20.1)
- [x] **F1 — Redactar `doc/arquitectura/readme.md`**: — 2026-12-05 (7 secciones + pie de verificación; la sección 1 añade tabla de sistemas con la columna «¿Registrado en `main.rs`?» ya con el registro del WIP 007)
  - intro: qué es el mapa, cómo mantenerlo (enlace a la regla de AGENTES.md) y fecha de la fotografía;
  - **tabla «Componentes»** y **tabla «Recursos»** y **tabla «Mensajes»**: Tipo | Archivo:línea | Escritores | Lectores | ¿Registrado en `main.rs`? | Tests (con enlace a la batería y bloque);
  - tabla «Bevy prestado que usamos» (lo de arriba) con quién lo consume;
  - sección **Relaciones**: qué entidades forman los «bundles» del juego (unidad = Unidad+PosicionHex+Estadisticas+PuntosAccion[+EconomiaUnidad+PerfilCombate…]; casilla = CasillaVisual+Mesh2d+MeshMaterial2d+Transform), flujos de datos (clic→`CasillaBajoCursor`→futuro `EventoOrdenMovimiento`→`PosicionHex`→`Transform`; `ColaIniciativa` como orden de turno; `Assets` compartidas), y orden de sistemas que importa (`calcular_linea_de_tiempo` antes que `sistema_movimiento_de_tactico`; picking después de `TransformSystems::Propagate`);
  - sección **Deuda visible**: nada registrado en `main.rs`, `EventoOrdenMovimiento` huérfano hasta 007, `TableroTactico` sin consumidores hasta 007, mensajes de combate sin emisores en la app;
  - pie: cómo verificar que el mapa sigue fresco (los greps de la F0 como comando).
- [x] **F2 — SVG del mapa general** (`doc/arquitectura/assets/readme/mapa-arquitectura-ecs.svg`): los 4 módulos como recuadros (`hex_grid` arriba como base compartida; `game_systems`, `combat_system`, `render_system`), dentro los tipos agrupados por categoría con forma/colour según categoría (componente, recurso, mensaje, puro) y aristas entre tipos (usa/produce/consume) y hacia Bevy (ventana/cámara/assets). Legibilidad primero: si a ~600 px de ancho no se lee, se simplifica el general a módulos+relaciones clave y el detalle queda en los separados (F3). — 2026-12-05, **desviación**: se llama `mapa-general.svg` (más corto) y muestra los 4 módulos + caja «bevy 0.20.1 - lo prestado»; generado con script de geometría calculada.
- [x] **F3 — SVG separados** (cada uno con su pie explicando la aritmética/flujo): — 2026-12-05, **desviación**: 5 figuras en total (4 separadas en vez de 3, el flujo partido en picking y combate por legibilidad): `componentes-unidad-casilla.svg` (ficha y casilla + quién escribe cada componente), `recursos-y-mensajes.svg` (4 recursos + 3 mensajes con escritores/lectores), `flujo-picking.svg` (ventana→mundo→casilla→`CasillaBajoCursor`→orden→`PosicionHex`→`Transform`), `flujo-combate.svg` (cadena `EventoAtaque`→`procesar_combate`→`EventoUnidadEliminada`→`gestionar_bajas`). Las no-existentes, en trazo discontinuo con el paso que las trae.
- [x] **F4 — Regla de mantenimiento en `AGENTES.md`**: nueva sección «Mapa de arquitectura ECS (obligatorio mantener)»: — 2026-12-05 (sección añadida entre «Documentación visual» y «Planificación», y fila `doc/arquitectura/` en Estructura; una línea nueva en el resumen de `AGENTS.md`)
  - qué dispara la actualización: crear/modificar/borrar cualquier `Component`/`Resource`/`Message`/sistema, cambiar sus consumidores, o registrar algo en `main.rs`;
  - qué hay que tocar: tabla correspondiente de `doc/arquitectura/readme.md` (líneas reales del código) + las figuras afectadas; si cambia la estructura de módulos, también el mapa general;
  - cuándo: **en el mismo commit** del cambio, junto con el plan de sesión;
  - verificación mínima: el grep de recuento de `derive(...)` del pie del doc coincide con las filas de las tablas;
  - y una línea en el resumen mínimo de `AGENTS.md` (el espejo corto) apuntando a esa sección.
- [x] **F5 — Enlaces cruzados**: añadir el mapa a la lista de «Dónde vive cada cosa» de `AGENTES.md` (sección Estructura) y un enlace desde `doc/gdd/readme.md` (trazabilidad: «el mapa de implementaciones vive en doc/arquitectura/»). No reescribir otros docs. — 2026-12-05 (fila en Estructura de AGENTES.md + párrafo final en `doc/gdd/readme.md` enlazando el mapa)
- [x] **F6 — Verificación y cierre**: V1 los 4 SVG parsean como XML con `viewBox`+`width="100%"`; V2 `python doc/tests/medir-svg.py` sin desbordes/solapes; V3 todas las rutas `![]()`/`[]()` resuelven; V4 revisión visual en navegador (http.server + Playwright, 1x y device) sin tofu ni recortes; V5 los números de línea citados se corresponden con `src/` (spot-check con grep); V6 smoke `cargo test` sigue en verde (73) — el plan no toca código.
  - Progreso 2026-12-05: V1-V5 hechas y en verde sobre **5** SVG (XML+`viewBox`, medir OK, enlaces `Test-Path` OK, revisión visual Chromium con correcciones aplicadas, líneas citadas spot-checkeadas con grep). **V6 firmada**: `cargo test` → **65 passed, 0 failed** tras el fix del andamiaje de F14 (la batería propia del plan no toca código; el árbol del humano había añadido `ResMut<TableroTactico>` a `dibujar_tablero_inicial`).
- [x] **F7 — Commit único**: `docs: mapa de arquitectura ECS (doc/arquitectura) + regla de mantenimiento en AGENTES.md` → doc + 5 SVG + AGENTS.md/AGENTES.md/gdd + plan firmado. Sin push salvo orden. **Pendiente**: esperar a que `main.rs` compile; decidir entonces si el traslado (`hex_grid`/`game_systems`/`combat`/`render` + `main.rs`) entra en su propio commit previo o junto a este (regla AGENTES.md: mapa y código, mismo commit). **Cerrada 2026-12-06** con los dos commits del plan 033 (decisión del humano): commit A = código `src/` (WIP 007 + tests) + mapa `doc/arquitectura/` + este plan (regla «mapa y código, mismo commit»); commit B = resto de docs (baterías, SVG, TODO, AGENTES.md/AGENTES.md, GDD, plan 033). Desviación: AGENTES/AGENTES/gdd entran en B en vez de en A. — 2026-12-06

### Trabajo extra fuera del plan (2026-12-05, por pedido expreso)

- [x] **F8 — Arreglar solo los errores de compilación** del WIP del 007 en `src/render_system.rs`: import `TipoTerreno` (línea 7), `MessageWriter<EVento…>` → `EventoOrdenMovimiento` (155) y `enventos_movimiento.write` → `eventos_movimiento.write` (171). Avisos `unused` dejados a propósito (solo se pidieron los errores). — 2026-12-05 (`cargo check --features bevy/dynamic_linking` sin errores)
- [x] **F9 — Retirar los 8 tests de `detectar_clic_tablero`** (bloque 3 de `render_system::tests`, 257 líneas de andamiaje de cámara/ventana headless) porque el 007 cambió su contrato: el sistema ya no escribe `CasillaBajoCursor`, emite `EventoOrdenMovimiento`. — 2026-12-05
- [x] **F10 — Reflejar la retirada en los markdowns**: `doc/tests/bateria-tests-render-system.md` reescrito a 9 tests con nota del bloque retirado; `TODO.md` (casilla del picking, casilla del 006 y pie de recuento 65 tests); `doc/arquitectura/readme.md` resincronizado con el `main.rs` ya registrado (tabla de sistemas, recursos, cadena del turno y sección 7 de deuda reescrita a 10 puntos). — 2026-12-05
- [x] **F11 — Regenerar y revalidar las figuras afectadas** (`mapa-general`, `recursos-y-mensajes`, `flujo-picking`: emisor de la orden ya existe, `CasillaBajoCursor` marcado como código muerto, tablero ya relleno en `render_system.rs:87`); titulados dentro del margen visible. XML + `medir-svg.py` + revisión visual en Chromium. — 2026-12-05
- [x] **F12 — Deuda detectada al pasar el medidor a todo `doc/`** (no toca a este plan): 5 SVG de `doc/tests/bateria-tests/` ya commiteados tienen desbordes/solapes (`coordenada-como-clave-hashmap`, `direcciones-opuestas-d-y-d3`, `distancia-valores-conocidos`, `vecino-ida-y-vuelta-tres-iteraciones`, `vecinos-seis-casillas-distintas`). Abrir plan aparte de limpieza. **Cerrada 2026-12-06**: los 5 quedaron arreglados por el plan 033 (T5, geometría corregida y regenerada); re-verificado el 2026-12-06 con `medir-svg.py` sobre `doc/tests/bateria-tests` + `doc/arquitectura/assets` → EXIT=0. — 2026-12-06
- [x] **F13 — Nueva regla de arranque en `AGENTES.md`/`AGENTS.md`** (pedido expreso): al abrir sesión el agente **pregunta al humano** si quiere actualizar el mapa de arquitectura, tras repasar los greps del pie de `doc/arquitectura/readme.md` y reportar qué ha cambiado; si acepta, se sincroniza doc + figuras antes de tocar código, y si no, la desincronización queda apuntada en el plan. Añadida como primera viñeta de «Mapa de arquitectura ECS» y resumida en el espejo `AGENTS.md`. — 2026-12-05
- [x] **F14 — Verde otra vez tras el WIP del 007** (pedido expreso): añadido `init_resource::<TableroTactico>()` al andamiaje `app_render()` (`render_system.rs:200`) porque `dibujar_tablero_inicial` lo pide como `ResMut` desde el 007 — sin él Bevy 0.20.1 rechaza el sistema al validar parámetros y los 5 tests del bloque 1 petaban en `update()`. `cargo test` → **65 passed, 0 failed**. Reflejado en el mapa (deuda 1 reescrita como hueco de assert sobre el recurso, numeración 1-10 intacta para no tocar las figuras que la citan) y en el pie de `TODO.md`. — 2026-12-05
- [x] **F15 — Últimos textos desfasados de las figuras** (repaso de la regla de arranque): en `mapa-general.svg` la arista render → `EventoOrdenMovimiento` pasa de discontinua a sólida con la etiqueta «la emite el clic (007)», y el pie deja de decir que falta el emisor; en `componentes-unidad-casilla.svg` el panel de sistemas de render dice «sincronizar y clic ya en main.rs; falta dibujar». Regeneradas con el script, XML + `medir-svg.py` en verde y revisadas a 1280 px y a 900 px (ancho de preview) sin recortes ni solapes. — 2026-12-05

## Estilo de figuras (recordatorio)

Hoja de estilo de `AGENTES.md`: pointy-top radio 15, `viewBox` autoescalado + `width="100%"`, fondo `#0f172a` `rx="12"`, cajas `#1e293b`/borde `#334155`, acentos cian/ámbar/rojo/verde/azul con significado constante **declarado en leyenda dentro de cada figura**; sin glifos tofu (✓ ✗ ▲ · «» sí). Para el mapa: **forma distingue categoría** (rectángulo = componente, píldora = recurso, óvalo = mensaje, rombo = tipo puro) y **color de arista distingue relación** (sólida = la usa hoy; discontinua = llegará con el paso indicado), leyenda en la propia figura.

## Riesgos y puntos de parada

- El mapa general puede saturarse (≈20 tipos × relaciones): si a ancho normal no se lee, **deliberadamente** se queda como mapa de módulos y el detalle vive en los 3 separados — decidirlo tras la F2, no antes.
- Los números de línea caducan (el traslado de `TableroTactico` ya los movió): el doc usa `archivo:línea` de la F0 y la regla de AGENTES.md obliga a refrescarlos; en el pie se pone el comando de verificación.
- No inventar API Bevy: todo lo de `bevy` sale de la guía (0.20.1) o de `bevy-manual`.
- No se toca nada de `src/`: este plan es solo documentación (+AGENTES.md). Si al documentar se detecta un bug (p. ej. algún lector/escritor incoherente), se anota en «Deuda visible» y se abre plan aparte.
