# 042 — Conceptos que faltan y notas obsoletas de `doc/conceptos/`

> Plan redactado y copiado al repo el 2026-12-08.
> Origen: revisión de cobertura conceptual pedida por el humano tras el plan 041.
> **Solo documentación**: no se toca `src/`, así que no dispara la regla del mapa
> ECS (aun así, al abrir la sesión se hacen los greps del pie de
> `doc/arquitectura/readme.md` y se pregunta como manda `AGENTES.md`).

## Objetivo

Dos lotes:

- **Lote B** — corregir 5 notas obsoletas en docs de conceptos que hoy describen
  un estado anterior a los planes 038–041 (sistemas ya registrados, eventos ya en uso).
- **Lote A** — crear 3 páginas de concepto nuevas para mecánicas ya implementadas
  y testeadas sin página propia: economía de ronda, assets/handles compartidos,
  schedules y cadenas de arranque.

Reglas del repo que aplican a todo el plan:

- Identificadores, texto y logs en español.
- SVGs en ficheros separados bajo `assets/<nombre-del-md>/` de cada página,
  hoja de estilo común (fondo `#0f172a`, hex/figuras según `AGENTES.md` →
  «Documentación visual»), sin emoji en texto pequeño.
- Verificación de cada SVG: parsea como XML, tiene `viewBox`, pasa
  `python doc\tests\medir-svg.py` y revisión **visual en navegador** (Edge
  headless sobre `python -m http.server`, perfil temporal en `%TEMP%\opencode`).
- Las cifras canónicas de diseño viven solo en el GDD: las páginas enlazan y,
  si muestran cifras del código actual, lo dicen explícitamente.
- Anti-duplicación: enlazar `el-sprite.md`, `comandos-diferidos.md`, GDD 02, etc.;
  no redibujar geometría que ya existe.
- El agente que ejecuta firma cada fase `— AAAA-MM-DD` en este archivo.
- Commit solo con OK explícito del humano.

## Fase 0 — Base

- [x] `git status` limpio y `cargo test` 100/100 antes de tocar nada.
- [x] Greps del pie de `doc/arquitectura/readme.md` y pregunta de arranque
  (sin cambios de código esperados: el mapa debe seguir al día).

## Fase 1 — Lote B: notas obsoletas (barato, primero)

- [x] `doc/conceptos/turnos/readme.md:5` — reescribir la nota «estado del
      código hoy»: los 12 sistemas están registrados (`configurar_linea…` en la
      cadena de `Startup`, el resto en `Update`), `EventoFinTurno` /
      `EventoFinRondaGlobal` son reales (`add_message` + lectores/escritores) y
      enlazar las baterías de tests (`bateria-tests-game-systems.md`,
      `bateria-tests-main.md`) en vez del TODO.
- [x] `doc/conceptos/turnos/readme.md:30` — matiz de la regla de schedule:
      `calcular_linea_de_tiempo` hoy se ejecuta **por etapa** (corre en
      `Startup`, antes que cualquier `Update`); la regla de `AGENTES.md` se
      cumple, y el orden fino dentro de `Update` sigue siendo deuda 2 del mapa.
- [x] `doc/conceptos/sistema_combate/readme.md:7` — el módulo **sí está
      registrado**: `add_message` de los 2 mensajes + `procesar_combate` y
      `gestionar_bajas` en `Update` (ver mapa ECS / `main.rs`); quitar «Hoy
      compila, pero no corre».
- [x] `doc/conceptos/sistema_combate/assets/readme/mapa-modulo.svg:75` —
      actualizar el rótulo «faltan add_message… los añade el paso 004» por el
      estado actual (registrado en `Update`, sin encadenar: deuda 2). **Solo la
      copia viva**: `mapa-modulo_old.svg` queda como histórico. Verificar
      XML + `medir-svg.py` + visual.
- [x] `doc/conceptos/ecs/world-mut.md:76` — actualizar «`main.rs` solo añade
      `DefaultPlugins`»: ya hay 3 `init_resource`, 5 `add_message` y 12
      sistemas; la opción idiomática «sistema `Startup` con `Commands`»
      **ya existe** (`configurar_escena`, `main.rs`), cite la línea real.
- [x] Comprobar que no quedan otras notas «aún no registrado / pendiente de
      implementar» con un grep de `aún no|no está registrado|queda vacío` sobre
      `doc/conceptos/` y arreglar las que salgan.

## Fase 2 — Página nueva: `doc/conceptos/turnos/economia-de-ronda.md`

- [x] Contenido (teoría, no GDD): por qué la economía es **evento-disparada**
      (`EventoFinRondaGlobal`) y no corre por frame; el orden interno de
      `sistema_economia_ronda` (mantenimiento → ingresos → recorte de deudas →
      reset de PA); qué hace la **bancarrota** (deudas a cero, la unidad sigue
      viva); la traza 💰 y por qué con 2 unidades no se ve en vivo (nadie paga
      mantenimiento al héroe hasta que exista más economía — la lógica queda
      verificada solo por tests, cita `bateria-tests-game-systems.md` bloque 4);
      enlazar GDD 02 para las cifras canónicas.
- [x] SVG(s) en `doc/conceptos/turnos/assets/economia-de-ronda/`: al menos uno
      con el ciclo cierre-de-ronda → evento → pasos de la economía, y la
      rama de bancarrota. Estilo del repo.
- [x] Añadir fila a la tabla «Qué hay en esta carpeta» de `turnos/readme.md`.

## Fase 3 — Página nueva: `doc/conceptos/ecs/assets-y-handles.md`

- [x] Contenido: el patrón **una malla compartida + N materiales**:
      `dibujar_tablero_inicial` spawnea las 9 casillas con el mismo
      `Mesh2dHandle` (test `las_nueve_casillas_comparten_malla`) y el color
      sale de un `MeshMaterial2d<ColorMaterial>` distinto; qué es un `Handle`
      (referencia barata a un asset, no una copia); por qué la colina es marrón
      sin geometría extra; enlazar `el-sprite.md` (Sprite vs Mesh2d) y la
      batería de render. Ojo: verificar contra la fuente de Bevy 0.20.1 antes
      de afirmar nada de recuento de referencias (bevy-manual/context7).
- [x] SVG en `doc/conceptos/ecs/assets/assets-y-handles/`: una malla → nueve
      hex, con los materiales por color ramificados.
- [x] Añadir fila al índice de páginas de `doc/conceptos/ecs/readme.md`.

## Fase 4 — Página nueva: `doc/conceptos/ecs/schedules-y-cadenas.md`

- [x] Contenido: `Startup` vs `Update` en una frase; la **cadena real** de
      arranque `configurar_escena → dibujar_tablero_inicial →
      calcular_linea_de_tiempo` (`main.rs`, plan 041); por qué `ApplyDeferred`
      corre entre sistemas encadenados y cada eslabón ve lo que produjo el
      anterior (ya está en `comandos-diferidos.md`: enlazar, no duplicar); la
      regla de `AGENTES.md` de orden y cómo se cumple hoy por etapa; **nota de
      diseño**: las unidades que spawnen después (enemigos 010, oleadas 030) no
      entrarán en la cola porque la cola se calcula una sola vez en `Startup`
      — ampliar `calcular_linea_de_tiempo` será tarea del 010 (mismo aviso que
      el plan 041).
- [x] SVG en `doc/conceptos/ecs/assets/schedules-y-cadenas/`: los 3 eslabones
      de `Startup` con el salto a `Update` y los 9 sistemas sueltos (deuda 2).
- [x] Añadir fila al índice de `doc/conceptos/ecs/readme.md`; valorar en vez de
      página nueva ampliar `comandos-diferidos.md` si al escribirlo la página
      queda más corta que una sección (decisión en ejecución, anotarla aquí).

## Fase 5 — Verificación final

- [x] Todos los SVG nuevos/EDITADOS: XML válido, `viewBox`, `medir-svg.py` OK,
      revisión visual en navegador (Edge headless, limpiar servidor y HTML
      temporal al terminar).
- [x] Enlaces: todos los `![]()` y `[..](..)` de los md tocados resuelven a
      archivo existente.
- [x] `python doc\tests\medir-svg.py --todo` sin avisos nuevos (solo los 4
      falsos positivos conocidos de `conceptos/` y `gdd/`).
- [x] `verificar-1a1.py` sigue en verde (las páginas de conceptos no son
      baterías de tests: no toca el 1:1, pero se pasa para confirmarlo).
- [x] `cargo test` 100/100 (no hay cambios de código; se pasa por seguridad).

## Fase 6 — Cierre

- [x] Firmar este archivo con las fechas reales de ejecución.
- [x] Commit **solo con OK explícito del humano** — confirmado — 2026-12-08; si lo hay, mismo commit
      para los dos lotes y actualizar `TODO.md` solo si algo del roadmap cambia
      (no se espera ningún cambio).

## Fuera de alcance

- La matriz de trazabilidad del GDD (pasos 004–009 siguen 📝) — pendiente de
  decisión aparte del humano.
- Cambios en `src/`, en el mapa ECS o en las baterías de tests.
- Los SVG `_old` de conceptos (históricos, no se sincronizan).

## Registro de ejecución — 2026-12-08

Ejecutado completo salvo el commit (pendiente de OK del humano). Desvíos y
extras anotados:

- **Mapa ECS (excepción acordada)**: el humano eligió «arreglar el pie y
  seguir»: el grep del pie de `doc/arquitectura/readme.md` ahora explica que el
  grep en bruto de `main.rs` también pilla las filas del módulo `#[cfg(test)]`
  (20 líneas vs las 10 de producción). Las tablas y figuras del mapa NO cambian.
- **Fase 1 — extras cazados por el grep** (además de los 5 previstos):
  `ecs/readme.md:17` (fila de `camara-y-espacios…` decía que `main.rs` no
  spawnea `Camera2d`), `ecs/readme.md:32` («main.rs aún no registra» → ya
  registra 3 recursos + 5 mensajes + 12 sistemas),
  `hex_grid/redondeo-cubico-y-picking.md:106` (el picking sí corre en la ventana
  del juego desde el 041; título de la sección 6 a 2026-12-08) y la nota al pie
  de `doc/gdd/05-economia.md:7` («aún no registrado en main.rs» → registrado en
  `Update` desde el 040). Las notas restantes de «aún no» describen pasos
  futuros (012–018, 023–024, 015) y son correctas.
- **Fase 2 — cifras**: el plan decía «enlazar GDD 02»; las cifras de economía
  canónicas viven en **GDD 05** (y la hambruna pendiente en GDD 12): la página
  enlaza esas. Matiz corregido sobre la marcha: la traza 💰 **sí** es alcanzable
  en la app real desde el 041 (dos Espacios cierran la ronda con 2 unidades);
  lo que no es alcanzable es la bancarrota (balance +20/roster de hoy).
- **Fase 3 — API**: en 0.20.1 no hay `Mesh2dHandle`: `Mesh2d(pub Handle<Mesh>)`
  verificado con bevy-manual (rustdoc 0.20.1). La página usa la forma real.
- **Fase 4 — decisión anotada**: página nueva `schedules-y-cadenas.md` (gana
  sobre ampliar `comandos-diferidos.md`: el material merece página propia y
  `comandos-diferidos` ya cubre el mecanismo de `Commands`/`ApplyDeferred`; la
  página enlaza, no duplica).
- **Fase 5 — resultado**: 4 SVG verificados (XML + viewBox + `medir-svg.py` +
  visual en navegador; dos desbordes de etiqueta corregidos en la figura de
  assets); enlaces resueltos (los «ROTO» del chequeo naive eran el link
  `<…(NÚMEROS-FLOTANTES).md>` preexistente, válido con `<>`, y tres profundos
  `../../../` míos, corregidos); `medir-svg.py --todo` solo con los 4 falsos
  positivos conocidos; `verificar-1a1.py` 1:1 en verde (100/105); `cargo test`
  100/100.