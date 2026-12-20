# Plan 088 - Tests de la actualización de las barras de vida (doc 026 §2) en `render_system`

> Fecha: 2026-12-20 · Estado: **cerrada** · Spec: [doc 026 — Barras de vida sobre las
> unidades](../../Parte2-motor-ia/026-BARRAS-DE-VIDA-SOBRE-LAS-UNIDADES.md) §2 (actualización
> reactiva) · GDD 03 «Barras de vida» (📝 → ✅ al cierre del paso 026)
> Origen: WIP del humano en `src/render_system.rs` (sin commitear) que implementa la §2 del doc
> 026 — sistema `actualizar_barras_vida` (puerta `(With<Unidad>, Changed<Estadisticas>)`,
> reescala `scale.x` del relleno, lo desplaza anclado a la izquierda y repinta el semáforo de
> `obtener_color_salud`) — y el registro ya a medias en `main.rs` (import + tupla visual de
> `Update`, con el comentario obsoleto de la §1 todavía ahí). Decisiones del humano: sesión
> completa (arreglo mínimo + registro §3 + tests bloque 7 + batería/SVGs + sync de mapa/TODO +
> GDD 026 a ✅ + commit).

## Contexto verificado (2026-12-20)

- El plan 087 dejó cableada la §1 del doc 026 (nacimiento de la barra) y anotó la **deuda 17**:
  «la barra de vida no se encoge con el daño» — faltaba `actualizar_barras_vida` (§2).
- El WIP actual (`git diff HEAD`, +38/−12 en `src/render_system.rs` y 2 líneas en `src/main.rs`):
  - `src/render_system.rs`: sistema nuevo `actualizar_barras_vida` (línea 486) con la firma
    `Query<(&Estadisticas, &Children), (With<Unidad>, Changed<Estadisticas>)>` +
    `Query<(&mut Transform, &MeshMaterial2d<ColorMaterial>), With<BarraVidaRelleno>>` +
    `ResMut<Assets<ColorMaterial>>`; reordenamiento de imports (cosmético) y dos reenvueltos de
    línea en tests existentes (cosméticos, los deja el formateo).
  - `src/main.rs`: import `actualizar_barras_vida` + registro en la tupla visual de `Update`
    justo tras `agregar_barras_vida_unidades`; **falta** borrar el comentario obsoleto
    «Falta su hermano `actualizar_barras_vida` (§2, Changed<Estadisticas>).» (main.rs:125).
  - El WIP **compila** (`Children` viene del prelude de Bevy; el `mut material` del spec ya está
    corregido en el WIP — la §2 del doc tenía un bug con `if let Some(material)` sin `mut`).
- Tipetos/localizar del WIP a arreglar (arreglo mínimo, decisión del humano):
  - «Ajusta el tamaño y **colo**» → «color» (doc comment, línea 485).
  - El comentario «Vaciado de derecha a izquierda: el relleno se escala en X y se desplaza la
    mitad / del hueco restante…» quedó **pegado a la línea de `nuevo_color`** (498) con su
    segunda línea colgando (499): va recolocado justo antes de `offset_x` (500), como en el
    sistema hermano `agregar_barras_vida_unidades`.
  - El comentario «Buscamos entre los hijos de la unidad aquel que tenga el componente» (502)
    queda a medias: se completa («…el marcador `BarraVidaRelleno` —solo el relleno; el fondo no
    se toca—»).
- Patrón de mutación en tests del repo (ya usado en `combat_system.rs:1586`, `ui_system.rs:303`,
  `main.rs:928`): `app.world_mut().get_mut::<Estadisticas>(e).unwrap().vida_actual = X;` — el
  `DerefMut` de Bevy marca el tick de cambio (`set_changed()`), así que el
  `Changed<Estadisticas>` del sistema lo ve en el siguiente `update()`.

## Fase 0 — Arreglo mínimo del WIP (`src/render_system.rs`)

- [x] Tipeto «colo» → «color» en el doc comment de `actualizar_barras_vida` (además lo
      aliné con el estilo del hermano: «Sistema Update (doc 026 §2): …»). — 2026-12-20
- [x] Recolocación del comentario del anclaje a la izquierda (justo antes de `offset_x`). — 2026-12-20
- [x] Completar el comentario «Buscamos entre los hijos…» («…el marcador `BarraVidaRelleno`
      —solo el relleno; el fondo no se toca—»). — 2026-12-20
- [x] `cargo check` en verde (sin `unused` nuevos: los 6 avisos son preexistentes). — 2026-12-20

## Fase 1 — Registro en `main.rs` (§3 del doc 026)

- [x] El import y el registro ya estaban en el WIP; actualizado el comentario obsoleto de la
      línea 125 para reflejar que los dos sistemas de barras están cableados (doc 026 §1+§2). — 2026-12-20
- [x] `cargo check` en verde. — 2026-12-20

## Fase 2 — Tests: bloque 7 de la batería de render (`src/render_system.rs`)

- [x] Helper `app_barras_actualizables()`: el andamiaje `app_barras()` +
      `actualizar_barras_vida` en `Update` (el helper del bloque 6 se queda igual: registra solo
      el nacimiento). — 2026-12-20
- [x] Actualizar el comentario de cabecera del módulo de tests: la §2 ya existe; el bloque 7 la
      cubre. — 2026-12-20
- [x] 8 tests nuevos (convención 1:1 test↔figura, floats con `casi_iguales`, colores `==`):
  1. `el_dano_encoge_el_relleno_y_amarillea` — 10/10 → 5/10: `scale.x = 0.5`,
      `translation.x = −13.75`, amarillo.
  2. `la_curacion_hace_crecer_el_relleno_y_reverdece` — 2/10 → 8/10: 0.8, −5.5, verde (la barra
      crece y recobra color).
  3. `sin_cambio_de_estadisticas_el_relleno_queda_intacto` — spawn 4/10 + dos `update()` sin
      tocar nada: el relleno sigue 0.4 / −16.5 / amarillo (la puerta `Changed` no dispara en
      vacío).
  4. `el_fondo_no_se_toca_al_actualizar` — spawn 10/10, herir a 3/10: el **fondo** conserva
      `scale.x = 1.0`, offset 0 y su gris oscuro; solo el relleno cambia (0.3 / −19.25 / rojo).
  5. `una_ficha_sin_hijas_no_pane_a_un_cambio` — app con **solo** `actualizar_barras_vida`
      (sin el de nacimiento): ficha con `Unidad + Estadisticas` y cambio de vida → sin pánico y
      0 hijas (el bucle de hijos vacíos recorre la nada).
  6. `cada_unidad_actualiza_solo_su_relleno` — dos fichas 10/10, herir una a 4/10: solo esa
      relleno cambia (0.4 / −16.5 / amarillo); la otra sigue 1.0 / 0 / verde (los materiales del
      relleno son por unidad, no compartidos).
  7. `los_extremos_en_vivo_se_recortan` — una ficha en dos saltos: (0/0) → rojo, `scale.x = 0`,
      offset −27.5 (guarda `.max(1)`); luego (15/10) → verde, `scale.x = 1.0`, offset 0 (clamp
      superior). Las guardas del doc 026 vivas, no en el spawn.
  8. `el_cruce_de_umbrales_repinta_el_semaforo_en_cadena` — cadena de daños 10→6→5→3→2→0 sobre
      `/10`: verde, verde, **amarillo en la frontera 0.5**, amarillo, rojo, rojo vacío
      (`scale.x = 0`, offset −27.5).
- [x] `cargo test render_system` en verde (54 + 8 = 62 tests del módulo). — 2026-12-20

## Fase 3 — Documentación de los tests (batería + SVGs)

- [x] `doc/tests/bateria-tests-render-system.md`: sección **Bloque 7** (8 tests) con su tabla
      test↔figura; borrada la viñeta de la barra congelada de «Qué NO cubre todavía» (queda la
      del arrastre); actualizada la cabecera (62 tests / 7 bloques), la intro del bloque 6 y la
      viñeta del doc 026 en «Relación con el resto». — 2026-12-20
- [x] 8 SVGs `doc/tests/bateria-tests/render-*.svg` (nombres = slug de cada test), hoja de
      estilo común, texto embebido sin acentos. — 2026-12-20
- [x] Verificación: `[xml]` parsea + `viewBox` en los 8; `medir-svg.py` OK en los 8 (el único
      desborde —`el_fondo_no_se_toca_al_actualizar`— corregido acortando una etiqueta);
      `verificar-1a1.py` **1:1 EN VERDE** (render 62/62); revisión visual en navegador (hoja de
      contacto + acercamiento a la cadena de umbrales, capturas en `.playwright-mcp/`). — 2026-12-20
- [x] `doc/tests/bateria-tests-render-system.md`: la nota de números queda intacta (sigue
      `RADIO_HEXAGONO = 50.0`, el bloque 7 no la altera). — 2026-12-20

## Fase 4 — Sync de documentación (mapa, TODO, GDD)

- [x] `doc/arquitectura/readme.md`:
  - Cabecera: fotografía nueva (2026-12-20, plan 088, **329 tests**); «28 sistemas (5+23)» →
    **29 (5+24)**; las barras de vida quedan completas (§1+§2+§3). — 2026-12-20
  - Tabla 1: fila nueva de `actualizar_barras_vida` (`render_system.rs:487`, firma real, puerta
    `Changed<Estadisticas>`, ✓ Update plan 088, batería bloque 7); fila de
    `agregar_barras_vida_unidades` sin «falta su hermano §2 —deuda 17». — 2026-12-20
  - Tabla 2: `BarraVidaRelleno` pasa a tener **lector** (`actualizar_barras_vida`); fila de
    `Estadisticas` (nuevo lector reactivo). — 2026-12-20
  - Sección 6: viñeta «Cadena de las barras de vida» actualizada (ya no hay deuda 17; el paso
    026 queda completo). — 2026-12-20
  - Deuda **17**: marcada como **cerrada** (tachón + fecha, convención de las cerradas 1/3/4/5/6).
    — 2026-12-20
  - Deuda 2: «veintitrés» → «veinticuatro» sistemas en `Update`. — 2026-12-20
  - Pie de greps: sin cambios (54 líneas de derives; **21** líneas de registro de producción de
    `main.rs` — el sistema entró en la tupla visual de `Update` existente, no hay `add_systems`
    nuevo). Verificado: greps dan 54 y 21. — 2026-12-20
- [x] `doc/arquitectura/assets/readme/mapa-general.svg`: fila del sistema en la caja de render
    (caja 300→316 y cascada +16 de la caja de combate para no amontonar), anotación verde
    «lo reescala 088» bajo la píldora `BarraVidaRelleno`, contadores «29 sistemas… 24 en
    Update», deuda 17 fuera de la caja roja (cerrada, nota de clima subida a 910); verificación
    XML + `medir-svg.py` OK + navegador (zoom 2× a las tres zonas). — 2026-12-20
- [x] `doc/arquitectura/assets/readme/componentes-unidad-casilla.svg`: «los seis sistemas de
    render» → «los siete» + fila de `actualizar_barras_vida` (espaciado de filas comprimido a
    22 px para caber sin desbordar la caja); verificación XML + `medir-svg.py` + navegador. — 2026-12-20
- [x] `TODO.md`: viñeta «Encoger la barra de vida al recibir daño (doc 026 §2)» → `[x]`;
    contadores (29 sistemas en `main.rs`, 24 en `Update`); batería de render 54 → **62**; pie
    «321 passed» → **329 passed**. — 2026-12-20
- [x] GDD: `doc/gdd/03-combate.md` (026 📝 → ✅ en la línea 95 y en el párrafo de la cabecera);
    `doc/gdd/readme.md` (matriz 026 📝 → ✅); `doc/gdd/11-arquitectura.md` («barras de vida 026
    📝» → ✅). Extra descubierto en el sync: la matriz del GDD readme tenía el **025** todavía 📝
    pese a estar ✅ en `03-combate.md` (olvido del plan 086) — corregido a ✅ con su referencia. — 2026-12-20
- [x] `doc/Parte2-motor-ia/readme.md`: sí listaba el 026 (❌, recuento de 2026-12-15); tabla
    puesta al día: 026 → ✅ con §1+§2, recuento 2026-12-20 (329 tests, planes 087/088),
    «Hechos: 6 … Sin empezar: 6 (027–032)» y notas de orden actualizadas (siguiente paso: 027). — 2026-12-20

## Fase 5 — Cierre

- [x] `cargo test` completo en verde (**329/329**) + `verificar-1a1.py` EN VERDE (335 figuras =
      329 citas + 6 exentas) + `medir-svg.py` en las 8 figuras nuevas y las 2 de arquitectura
      editadas OK (los defectos de `medir-svg.py` en 10 figuras antiguas siguen fuera de alcance).
      — 2026-12-20
- [x] Commit corto en imperativo (código + docs + plan en el mismo commit, regla de AGENTS.md). — 2026-12-20 (commit de esta sesión)
- [x] Firmar este plan con fecha al cerrar la sesión (`— 2026-12-20`). — 2026-12-20
- [x] Push a `origin/main` (confirmado por el humano el 2026-12-20). — 2026-12-20