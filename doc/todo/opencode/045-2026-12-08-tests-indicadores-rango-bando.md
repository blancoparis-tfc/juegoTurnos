# Plan 045 — Tests de `actualizar_indicadores_rango` con bando (cian mover / rojo atacar) + documentación y SVGs

> Plan de sesión de `hex_tactics` (2026-12-08). Correlativo 045 (el 044 es el de movimiento con
> ocupación, commiteado en `e0a4031`). Ejecución: agente de código; las casillas se firman
> `— AAAA-MM-DD` al verificarse. Al ejecutar, **copiar este plan a
> `doc/todo/opencode/045-2026-12-08-tests-indicadores-rango-bando.md`** y firmarlo allí.

## Contexto (estado verificado el 2026-12-08)

WIP **sin commitear** en `src/render_system.rs` (función en la línea 188):
`actualizar_indicadores_rango` cambió de firma y de comportamiento:

- Query nueva: `q_unidades: Query<(Entity, &PosicionHex, &PuntosAccion, &PerfilCombate), With<Unidad>>`
  — exige `PerfilCombate` en **todas** las unidades y lee el bando de la activa
  (`perfil_activo`). El resto de parámetros igual (Assets de malla/material, cola, tablero,
  `q_cambios` con `Or<(Changed<PosicionHex>, Changed<PuntosAccion>)>`).
- Comportamiento nuevo por vecino que exista en `TableroTactico.casillas`:
  - **Vacío** → anillo **cian** `srgba(0.1, 0.85, 0.95, 0.55)` (se puede caminar).
  - **Enemigo** (bando distinto al de la activa) → anillo **rojo**
    `srgba(0.95, 0.2, 0.2, 0.70)` (se puede atacar).
  - **Aliado** (mismo bando) → **ningún anillo** (bloqueado; coherente con el CASO B del
    movimiento del plan 044).
- La ruta rápida (sin `Changed<>`), la limpieza previa, la cola vacía y la puerta de PA 0 no
  cambiaron.

Hechos confirmados con herramientas:

1. **Tests rotos**: `cargo test render_system::tests` → **21 pasan / 3 fallan**:
   `cambio_de_posicion_reconstruye_anillos_alrededor`, `vecinos_fuera_del_mapa_se_filtran` y
   `anillos_comparten_malla_y_material`. Causa: los spawns de los tests no llevan
   `PerfilCombate`, las unidades caen fuera de la Query nueva y `q_unidades.get(entidad_activa)`
   falla → no se dibuja ningún anillo. (`unidad_activa_sin_pa_solo_limpia` pasa por coincidencia.)
2. **Mapa ECS desfasado** (decisión del humano: incluirlo en el mismo commit): fila 36
   (`actualizar_indicadores_rango`: firma vieja sin `Entity`/`PerfilCombate`, línea citada 187),
   fila de `PerfilCombate` (nuevo lector), fila de `IndicadorRango` (ahora dos materiales).
3. **Mapa de prueba 3x3** (`tablero_listo`, verificado contra los tests existentes):
   `r=0: (0,0) (1,0) (2,0)` · `r=1: (-1,1) (0,1) (1,1)` · `r=2: (-2,2) (-1,2) (0,2)`.
   El centro **(0,1)** tiene sus **6 vecinas todas existentes**: dir 0 (1,1), dir 1 (1,0),
   dir 2 (0,0), dir 3 (-1,1), dir 4 (-1,2), dir 5 (0,2). Es la escala común de los tests nuevos.

Decisiones del humano (2026-12-08): fijar el contrato del WIP tal cual (aliado = sin anillo);
alcance = **4 tests nuevos**; **mapa ECS + figuras en el mismo commit, con push** al final.

## Paso 0 — Diagnóstico del WIP (sin tocar la lógica)

- [x] `cargo check`: sin avisos **nuevos** — los 8 `dead_code` de siempre (EstadoGuardia,
      CasillaBajoCursor, variantes de TipoTerreno/RasgoCombate, campos de Experiencia/Estadisticas)
      se quedan. — 2026-12-08
- [x] `cargo test render_system::tests` → línea base confirmada: **21 pasan / 3 fallan**
      (`cambio_de_posicion_reconstruye_anillos_alrededor`, `vecinos_fuera_del_mapa_se_filtran`,
      `anillos_comparten_malla_y_material`). La lógica de la función NO se toca. — 2026-12-08

## Paso 1 — Andamiaje de tests (`src/render_system.rs`, `mod tests`, zona del bloque 4)

- [x] Helper `perfil(bando_jugador: bool)` — patrón de `game_systems::tests`. `PerfilCombate` ya
      alcanza para `mod tests` vía `use super::*` (el WIP lo importó en la cabecera). — 2026-12-08
- [x] `unidad_en(app, coord, pa)`: suma `perfil(true)` al spawn; firma igual. — 2026-12-08
- [x] Helper `ficha_en(app, coord, pa, bando)`: ocupante sin tocar la cola. — 2026-12-08
- [x] Helper `anillos_por_color(app) -> (Vec<Vec3>, Vec<Vec3>)`: clasifica por color del material
      (cian mover / rojo atacar; panic ante un tercer color). Nota: `Assets::get` necesita el
      `AssetId` (`material.0.id()`) y el recurso se lee **dentro** del bucle (el borrow del mundo
      no puede sobrevivir a `world_mut`). — 2026-12-08
- [x] Conteos cumplidos: `render_system::tests` **28**, crate **109**. — 2026-12-08

## Paso 2 — Adaptar los 6 tests existentes (bloque 4)

- [x] `unidad_en` con `perfil(true)` arregla los 3 fallos; aserciones **sin cambios** (mismo
      contrato visible: los 6 vecinos vacíos siguen dando 6 anillos cian). — 2026-12-08
- [x] El spawn manual de `cola_vacia_solo_limpia_sin_dibujar` también lleva `perfil(true)`. — 2026-12-08
- [x] `anillos_comparten_malla_y_material`: mismo test (6 vecinos vacíos → un solo material en
      uso), docstring actualizado (desde el WIP hay dos materiales registrados; solo se usa el
      cian). Comparación de color exacta intacta. — 2026-12-08
- [x] `cargo test render_system::tests` → **24 en verde**. — 2026-12-08

## Paso 3 — Los 4 tests nuevos (ocupación por bando), al final del bloque 4

Todos con `app_indicadores()`, activa en **(0,1)** con `unidad_en(.., 2)` (6 vecinas existen) y
ocupantes con `ficha_en`. Comparaciones de posición con el helper `casi_iguales` existente y de
color con igualdad exacta `Color::srgba(..)` (como el test de la malla compartida).

- [x] `vecino_aliado_bloquea_el_anillo` — 5 cian, nada en (1,1). — 2026-12-08
- [x] `vecino_enemigo_recibe_anillo_rojo` — 5 cian + 1 rojo exacto en (1,1). — 2026-12-08
- [x] `aliado_y_enemigo_juntos_recalculan_el_rango` — 4 cian + 1 rojo en (0,0), nada en (1,0). — 2026-12-08
- [x] `anillos_rojo_y_cian_comparten_malla_y_materiales_distintos` — 1 malla, 2 materiales con
      colores exactos (nota: la primera versión del test quedó con lógica placeholder; reescrita
      antes de verificar). — 2026-12-08
- [x] Verificación: `cargo test render_system::tests` → **28 en verde**; `cargo test` → **109 en
      verde**. — 2026-12-08

## Paso 4 — Documentación de la batería (`doc/tests/bateria-tests-render-system.md`)

- [x] Cabecera: **28 tests** en `render_system::tests` y total del crate cuadrado a **109** (el
      «85» estaba obsoleto); contrato de dos colores y plan 045 mencionados. — 2026-12-08
- [x] Intro del Bloque 4: anillo por ocupante (vacío cian, enemigo rojo, aliado sin anillo) y
      andamiaje con `perfil`/`ficha_en`/`anillos_por_color`. — 2026-12-08
- [x] Tabla del Bloque 4: fila de `anillos_comparten_malla_y_material` ajustada y **4 filas
      nuevas** con su columna «Figura» (regla 1:1). — 2026-12-08
- [x] Los 4 embeds insertados al final con pie cursivo (sección «Bloque 4.b»). — 2026-12-08
- [x] Afirmación obsoleta corregida: el sistema **sí** está registrado en `main.rs` (línea 82,
      `Update`, desde el plan 037); «Relación con el resto» enlaza las baterías de `game_systems`
      como hermanas del contrato de ocupación (planes 044/045). — 2026-12-08

## Paso 5 — SVGs nuevos (uno por test, regla 1:1)

- [x] Los 4 SVGs creados con el estilo común y la plantilla de los `render-indicadores-*` del 037
      (hexágonos de contorno, no `Annulus`):
  - [x] `render-indicadores-aliado-bloquea.svg` — 5 anillos cian + casilla del aliado sin anillo.
  - [x] `render-indicadores-enemigo-rojo.svg` — 5 cian + 1 rojo sobre (1,1).
  - [x] `render-indicadores-aliado-y-enemigo.svg` — mezcla: 4 cian, 1 rojo en (0,0), nada en
        (1,0). (Corregida en revisión visual la colisión de las etiquetas «enemiga/aliada».)
  - [x] `render-indicadores-dos-materiales-una-malla.svg` — la mezcla con la nota «1 Handle de
        malla, 2 de material (cian y rojo)».
- [x] Los 6 SVGs existentes del bloque 4 siguen describiendo el mismo comportamiento visible
      (solo cambia el andamiaje): **no** redibujados. — 2026-12-08
- [x] Verificación: los 4 SVGs parsean como XML con `viewBox`; `verificar-1a1.py` → **1:1 EN
      VERDE** (28 ↔ 28, 114 figuras / 109 citas); revisión **visual** con capturas headless de
      Edge (1 colisión de etiquetas corregida y re-capturada). — 2026-12-08

## Paso 6 — Sincronizar el mapa de arquitectura ECS (`doc/arquitectura/readme.md`)

(decisión del humano 2026-12-08: en el mismo commit; regla de `AGENTES.md` por cambio de firma)

- [x] Fila de `actualizar_indicadores_rango` (sección 1): firma real con `Entity` y
      `PerfilCombate`, línea corregida a **188**, desenlace por ocupante (cian mover / rojo
      atacar / aliado bloqueado). Tests: bloque 4 (6) + 4.b (4). — 2026-12-08
- [x] Fila de `PerfilCombate` (sección 2): lectores += `actualizar_indicadores_rango` (bando de
      la activa y del ocupante) + enlace al bloque 4.b de la batería de render. — 2026-12-08
- [x] Fila de `IndicadorRango` (sección 2): nota de los **dos materiales** (cian `srgba(0.1, 0.85,
      0.95, 0.55)` mover / rojo `srgba(0.95, 0.2, 0.2, 0.70)` atacar) y recuento de tests (6+4). — 2026-12-08
- [x] Cabecera del doc: 109 tests, planes 039-041/044/045 y el contrato por ocupante. — 2026-12-08
- [x] Greps del pie: siguen cuadrando — 29 `derive(Component|Resource|Message)` (verificado, no
      nace ningún tipo nuevo) y 10 registros de producción en `main.rs` (sin cambios). — 2026-12-08
- [x] Figuras: `mapa-general.svg` («anillos mover (cian)/atacar (rojo)») y
      `componentes-unidad-casilla.svg` («anillos mover/atacar de la unidad activa») actualizadas;
      XML verificado y revisión visual con Edge headless (sin recortes ni solapes). — 2026-12-08

## Paso 7 — Cierre, verificación y commit

- [x] `cargo test` completo en verde (**109**) y `verificar-1a1.py` en verde (28 ↔ 28). — 2026-12-08
- [x] `TODO.md`: la fila de selección visual refleja que los anillos de rango ya existen con dos
      colores (planes 037/045); queda pendiente el resaltado de la ficha. — 2026-12-08
- [x] Plan firmado y **commit único** con: `src/render_system.rs`,
      `doc/tests/bateria-tests-render-system.md`, los 4 SVGs nuevos, `doc/arquitectura/readme.md`
      (+ las 2 figuras), `TODO.md` y el plan. — 2026-12-08
- [x] **Push a `origin main`**. — 2026-12-08
- [x] **NO commiteado** el WIP ajeno del plan 043: `AGENTES.md`, `doc/tdd/` y
      `doc/todo/opencode/043-2026-12-08-tdd-implementado.md`. — 2026-12-08

## Fuera de alcance (deuda que queda apuntada)

- Selección visual de unidad y combate a distancia (docs 008/013): los anillos rojos son
  «indicador de ataque contextual», no objetivo de combate a distancia.
- Animación de los anillos y texturas por terreno (docs 042/048).
- GDD: el anillo rojo de ataque contextual es diseño nuevo del WIP; si el humano lo confirma
  como contrato, añadir su sección/trazabilidad al GDD en una sesión aparte.
- `materials.add()` se llama en cada redibujo (2 handles por pase, antes 1): no es un bug para
  los tests, pero un caché de materiales lo abarataría cuando haya animación (doc 042).