# Plan 062 — Indicadores de rango con entorno y registro del ciclo día/noche

> Fecha: 2026-12-11 · Estado: ✅ ejecutado · Puerta de entrada: WIP del usuario en
> `src/render_system.rs` y `src/main.rs` (sin commitear). Solo se tocaron **tests y docs**:
> la lógica del WIP no se toca (mismo criterio que el plan 061).

## Contexto

El WIP cambia `actualizar_indicadores_rango` (`render_system.rs`):

- el sistema firma ahora `entorno: Res<EntornoBatalla>`;
- la guarda rápida pasa a `q_cambios.is_empty() && !cola.is_changed() && !entorno.is_changed()`.

**Ojo con el alcance de este WIP**: los anillos **siguen pintando el `rango_ataque` crudo**
(línea ~283, `obtener_casillas_en_rango(perfil_activo.rango_ataque)`). El parámetro `entorno`
solo se usa en la guarda: el sistema **reconstruye** los anillos cuando el entorno cambia
(aún solo observable por identidad de entidades), pero el disco rojo **no** lee
`calcular_rango_efectivo`. La mitad visual del doc 014 §3 (anillos que se recortan de
noche) sigue pendiente — es la deuda que apuntaron los planes 060/061.

Además `main.rs`:

- `mod environment_system;` + imports (`EntornoBatalla`, `actualizar_entorno_ronda`);
- `.init_resource::<EntornoBatalla>()` en `main()` y en `app_escena_con_combate()` (tests);
- **registro de `actualizar_entorno_ronda` en el `Update`** (cierra la lista, tras
  `gestionar_avance_turno`): paga la deuda del plan 059 que la batería de `environment`
  tiene apuntada en su línea 78 («sigue sin registrarse»).

**Rojo inicial medido**: 155 ✅ / 13 ❌ — las 13 son `render_system::tests` de todo el
bloque 4 (4: 6 + 4.b: 4 + 4.c: 3), causa única: `app_indicadores()` no inicializa
`EntornoBatalla` (`Resource does not exist`).

## Decisiones

1. **Fix igual que la fase A del plan 061**: `.init_resource::<EntornoBatalla>()` en
   `app_indicadores()`. Default Día·Despejado **y** anillos de rango crudo → las cifras
   históricas de los bloques 4/4.b/4.c no cambian; no se toca una aserción.
2. **2 tests nuevos como bloque 4.d nuevo** (no extender 4.c: 4.c es el disco de rango
   crudo del doc 013; 4.d es la reacción a `EntornoBatalla`):
   - `el_cambio_de_entorno_reconstruye_los_anillos` — fija la rama nueva de la guarda:
     entorno mutado sin nada más → despawn+respawn, observado por `Entity` (con
     generación, inmune al reciclado de Bevy).
   - `de_noche_el_anillo_rojo_sigue_el_rango_crudo` — fotografía del estado pendiente
     (precedente: `la_casa_no_otorga_bono_plano_de_defensa` de la batería de entorno):
     cuando alguien cable `calcular_rango_efectivo` en el anillo, este test **falla** y
     obliga a actualizarlo a propósito (invertirlo a «el anillo se recorta»).
3. **NO hacen falta tests nuevos en `main.rs`**:
   - `mod` e imports: compile-time.
   - el init de `app_escena_con_combate()` ya lo protegen los 9 tests existentes
     (`procesar_combate` lee el recurso; quitar el init los rompe — pasan, luego está
     cubierto).
   - el registro de `actualizar_entorno_ronda` en `main()` no es alcanzable por tests
     unitarios (`.run()`); el sistema tiene batería propia (environment, bloque 5, 5
     tests) y la convención del repo es verificar el cableado de `main()` a mano con
     `cargo run` (ya dicho en el «NO cubre» de la batería de main).
   - Lo que sí cambia en docs: batería de `main` (el ciclo ya está registrado en la
     cadena real) y batería de `environment` (deuda de registro pagada).
4. **El test de reconstrucción usa dos `app.update()`** — mismo patrón que
   `cambio_de_posicion_reconstruye_anillos_alrededor`: el segundo update es el disparador
   que se prueba. La regla «un solo update por test» cede aquí al contrato de
   reconstrucción (posición → anillos nuevos; entorno → anillos nuevos).
5. **Barrido de cabeceras**: el total del crate pasa a **170** (168 + 2). Actualizar las
   cinco baterías: combat 162→170, main 137→170 (+ encabezado «Los 8 tests»→«Los 9
   tests»: `verificar-1a1` da `main tests=9`), environment 168→170, game_systems
   168→170, render 31→33 y 137→170.

## Fase 0 — Base (diagnóstico ya tomado en esta sesión)

- [x] — 2026-12-11 `cargo test` → **155 passed / 13 failed**. Las 13:
  `cambio_de_posicion_reconstruye_anillos_alrededor`, `anillos_comparten_malla_y_material`,
  `cola_vacia_solo_limpia_sin_dibujar`, `aliado_a_distancia_dos_no_recibe_anillo`,
  `enemigo_a_distancia_dos_recibe_anillo_rojo`, `aliado_y_enemigo_juntos_recalculan_el_rango`,
  `enemigo_fuera_de_rango_no_recibe_anillo`,
  `anillos_rojo_y_cian_comparten_malla_y_materiales_distintos`,
  `unidad_activa_sin_pa_solo_limpia`, `vecino_enemigo_recibe_anillo_rojo`,
  `vecinos_fuera_del_mapa_se_filtran`, `sin_cambios_no_redibuja_anillos`,
  `vecino_aliado_bloquea_el_anillo`. Causa única: `Resource does not exist: EntornoBatalla`.
- [x] — 2026-12-11 WIP confirmado leyendo el diff y el cuerpo del sistema: los anillos leen
  `rango_ataque` **crudo** (línea ~283); `entorno` solo entra en la guarda. Sin bug latente:
  `main()` ya inicializa el recurso y ya registra el sistema del ciclo.

## Fase A — Andamiaje: arreglar las 13

- [x] — 2026-12-11 `src/render_system.rs` → `app_indicadores()` (línea ~913): `+.init_resource::<EntornoBatalla>()`
      con comentario: arranca en Día·Despejado y los anillos usan el rango crudo → las cifras
      de los bloques 4/4.b/4.c no cambian. Se pone en `app_indicadores()` (no en
      `tablero_listo()`) porque los bloques 1-3 no registran el sistema de indicadores.
- [x] — 2026-12-11 `cargo test render_system` → **31/31** · `cargo test` → **168/168** sin tocar aserciones.

## Fase B — Bloque 4.d: los 2 tests nuevos

- [x] — 2026-12-11 Import en el módulo tests: `use crate::environment_system::MomentoDia;`
      (`EntornoBatalla` llega por `super::*`; `ClimaActual` no hizo falta).
- [x] — 2026-12-11 Helper `entidades_anillos(app: &mut App) -> Vec<Entity>` (query
      `(Entity, &IndicadorRango)` → entidad; lo usa el test de reconstrucción).
- [x] — 2026-12-11 `el_cambio_de_entorno_reconstruye_los_anillos`: `unidad_en((0,1), 2)` →
      update → 6 anillos cian; mutar `momento = Noche`; update → 6 anillos en las mismas
      posiciones y **todas las entidades nuevas**.
- [x] — 2026-12-11 `de_noche_el_anillo_rojo_sigue_el_rango_crudo`: arquero rango 2 + enemiga
      (2,0) + Noche → siguen 6 cian y 1 rojo sobre (2,0).
- [x] — 2026-12-11 `cargo test render_system::tests` → **33/33** · `cargo test` → **170/170**.
- [x] — 2026-12-11 Aserciones por estado (conteos/posiciones/entidades), nunca por logs.

## Fase C — Figuras (2, regla 1:1)

- [x] — 2026-12-11 `render-el_cambio_de_entorno_reconstruye_los_anillos.svg`
- [x] — 2026-12-11 `render-de_noche_el_anillo_rojo_sigue_el_rango_crudo.svg`
- [x] — 2026-12-11 Estilo de la hoja (idéntico a las 6 del plan 061): fondo `#0f172a` `rx="12"`,
      `viewBox` + `width="100%"`, paleta, caja ASERCIONES monoespaciada, **sin tildes**.

## Fase D — Docs

- [x] — 2026-12-11 `doc/tests/bateria-tests-render-system.md`: cabecera 31→**33 tests** y crate
      137→**170**; sección «### Bloque 4.d» con tabla (2 filas + figura); 2 entradas de galería;
      «NO cubre»: bala del alcance efectivo en los anillos; «Relación»: bala doc 014 §3 / plan 062.
- [x] — 2026-12-11 `doc/tests/bateria-tests-environment-system.md`: cabecera 168→**170**; línea 78
      reescrita (deuda de registro **pagada**); «Relación»: + batería de `render_system` (4.d).
- [x] — 2026-12-11 Barrido de cabeceras a **170**: `bateria-tests-combat-system.md` (162→170),
      `bateria-tests-main.md` (137→170; «Los 8 tests»→«Los 9 tests»; bala del ciclo en Relación),
      `bateria-tests-game-systems.md` (168→170).
- [x] — 2026-12-11 `doc/tests/verificar-1a1.py`: **sin cambios** (da render 33 filas = 33 tests;
      figuras 175 = 170 citas + 5 exentas).

## Fase E — Verificación

- [x] — 2026-12-11 `cargo test` completo → **170/170**.
- [x] — 2026-12-11 `python doc/tests/verificar-1a1.py` → 0 (render_system 33 filas = 33 tests).
- [x] — 2026-12-11 `python doc/tests/medir-svg.py` → OK en las 2 figuras · XML de las 2 parsea.
- [x] — 2026-12-11 Revisión visual Edge headless de las 2 figuras.
- [x] — 2026-12-11 Firmar las casillas de este plan con fecha real + «Notas de ejecución».
- [x] — 2026-12-11 Commit con OK explícito del humano (firmado junto con la limpieza de
      warnings en el mismo commit). ← hecho

## Notas de ejecución (2026-12-11)

- **Recuento**: 155 ✅ / 13 ❌ al principio (todos `render_system::tests` del bloque 4, causa
  única: `EntornoBatalla` sin inicializar en `app_indicadores()`) → **168/168** tras la fase A
  **sin tocar una aserción** (default Día·Despejado + anillos de rango crudo) → **170/170** tras
  la fase B.
- Los 2 tests del 4.d pasaron a la primera. Único tropiezo de compilación: el helper
  `entidades_anillos` — `Query::iter` de Bevy **no** incluye la `Entity` salvo que se meta en la
  tupla de la query; se corrigió a `query::<(Entity, &IndicadorRango)>()`. Ningún desvío del WIP
  contra el GDD 06 / doc 014 §3.
- `medir-svg.py`: un solape de textos en la figura de reconstrucción (y=196) → la etiqueta del
  tablero se movió a y=186; OK a continuación. XML 2/2 parsea.
- Revisión visual Edge headless: 2/2 limpias (anillos cian/rojo, tarjetas de entorno y cajas
  ASERCIONES legibles; sin tildes en el texto SVG).
- **Sin bug latente**: `main()` real ya inicializaba `EntornoBatalla` y ya registraba
  `actualizar_entorno_ronda` (WIP del usuario). La mitad **visual** (anillos rojos que lean el
  alcance efectivo) sigue pendiente: deuda del doc 014 §3, fotografiada por
  `de_noche_el_anillo_rojo_sigue_el_rango_crudo`.
- **Warnings**: los 2× `unused variable: enemiga` de `game_systems.rs` (bloque 9 del 061) se
  limpiaron en el mismo commit — la enemiga se spawn-ea sin guardar `Entity` (Bevy marca
  `EntityWorldMut::id` como `#[must_use]`: «omitir `.id()` si no se necesita el identificador»).
  Quedan los 4 dead_code de siempre (`Montana` nunca construido, `asesino` nunca leído,
  `EstadoGuardia`, `CasillaBajoCursor`), preexistentes y fuera de alcance.
- Working tree sin commitear: `src/render_system.rs` (andamiaje + bloque 4.d), 2 SVG `render-*.svg`
  nuevos, las cinco baterías y este plan — además de los restos de los planes 059/060/061 y el WIP
  del usuario (`main.rs`, `game_systems.rs`, `combat_system.rs`, `hex_grid.rs`,
  `environment_system.rs` untracked).