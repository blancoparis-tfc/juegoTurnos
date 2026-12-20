# Plan 098 — cerrar la WIP de `skill_system.rs`, testear y documentar (docs estándar del repo)

> Fecha: 2026-12-21 · Estado: **completo** (push `4412c82..ae4eb1a` hecho y firmado) · Origen: petición del humano («Puedes crear los test
> y documentarlos sobre el fichero skill_systems.rs» + «puedes crear el fichero del plan y
> ejecutarlo»), tras las tres decisiones del cuestionario: **arreglar la WIP y testear**,
> **muerte vía `EventoUnidadEliminada`** y **toda la documentación estándar del repo**.

## Contexto verificado (2026-12-21, sobre HEAD `4412c82` + WIP sin commitear)

- La WIP del humano (`src/skill_system.rs` + `src/main.rs`, sin commitear) ha evolucionado desde
  el plan 097: la **rama B ya existe**, el **bug de PA ya está corregido** (resta vía `get_mut`,
  no sobre copia local) y el sistema **ya está registrado** en `main.rs:151` con
  `run_if(EnCombate)`. Quedan por cerrar:
  1. **Errores de compilación**: `use skills_system::*;` (typo plural + falta `crate::`, heredado
     del propio paso 031:190-191) y `status.vida_actual` en `skill_system.rs:152` (variable
     inexistente; el bucle liga `stats`). Además `use std::mem;` sin usar y erratas de
     comentarios («Fecha perforante», «Des contamos», «alcanceefectivo», «energia»).
  2. **Desviación de diseño 1 — selección de objetivo**: el bucle `:92-93` compara **solo vida**
     (`stats.vida_actual < menor_vida`) e ignora la distancia; el GDD 03:90 dice «enemigo vivo
     **más cercano** dentro del rango efectivo (empate: menos vida)» → comparar `(distancia, vida)`.
  3. **Desviación de diseño 2 — muerte sin pipeline**: el daño perforante escribe `vida_actual` en
     directo y no emite nada; un enemigo a 0 PV no se despawnea (`gestionar_bajas` solo consume
     `EventoUnidadEliminada`, `combat_system.rs:324-335`), no se purga de la cola
     (`limpiar_cola_iniciativa`, `game_systems.rs:401`) y bloquea la victoria
     (`verificar_fin_batalla` cuenta por componente, no por vida, `battle_end_system.rs:65-73`).
     Fix acordado: daño ≤ 0 → **+50 XP a la activa** (golpe de gracia, GDD 03:94; **sin** +10 base
     — la habilidad no es un golpe de `procesar_combate`) y emitir `EventoUnidadEliminada`.
  4. **Orden en el schedule**: la habilidad vive en la segunda tupla de `Update`
     (persistencia/HUD/IA/cámara/tienda), en paralelo a `gestionar_bajas`/`limpiar_cola_iniciativa`
     → carrera intra-frame para los mensajes de muerte. Se mueve a la tupla núcleo con
     `.before((gestionar_bajas, limpiar_cola_iniciativa, procesar_subida_nivel))` + `run_if(EnCombate)`.
- **`just_pressed` en tests headless** (verificado con `bevy-manual`, corpus 0.20.1):
  `ButtonInput::just_pressed` «devuelve true durante un fotograma tras el evento de pulsación»,
  pero **nada lo limpia sin pipeline de ventana** (por eso existe `clear_just_pressed`); los tests
  del repo (`game_systems.rs:1712`, `battle_end_system.rs:677`) pulsano-una-sola-vez. El test
  «solo un fotograma» llamará `clear_just_pressed` entre `update()`.
- Andamiaje de tests: `MinimalPlugins` + `StatesPlugin` + `init_state::<EstadoPartida>()`
  (`battle_end_system.rs:317-343`), `ButtonInput::<KeyCode>::default()` + `press(tecla)`
  (`game_systems.rs:1719-1723`), espías por `MessageReader` (`combat_system.rs:487-495`).
  `Experiencia` vive en `combat_system.rs:41`; `RasgoCombate` en `:19-21`
  (`InfanteriaLigera`, `Distancia`, `Cabelleria`).
- Documentación a sincronizar (regla de `AGENTS.md` + convenciones del repo):
  - Batería 1:1 `doc/tests/bateria-tests-skill-system.md` + un SVG por test en
    `doc/tests/bateria-tests/` (prefijo `skill-`), **y registrar la batería en el dict `BATERIAS`
    de `verificar-1a1.py`** (sin eso el checker la ignora).
  - Mapa de arquitectura `doc/arquitectura/readme.md`: fila nueva en §1, filas que ganan
    lector/escritor (`Unidad`, `PosicionHex`, `Estadisticas`, `PuntosAccion`, `PerfilCombate`,
    `ColaIniciativa`, `EntornoBatalla`, `EventoUnidadEliminada`, `EventoTextoFlotante`),
    comentario de greps (tupla núcleo 15→16 sistemas; 37→38 sistemas, 27→28 Update) y figuras
    `mapa-general.svg` («37 sistemas») y `recursos-y-mensajes.svg` («37 sistemas (5+27+5)»,
    emisores de muerte/flotantes).
  - GDD: `03-combate.md:83` 📝→✅ (+ línea 9 y sección XP), trazabilidad `gdd/readme.md:107`.
  - Conceptos: `habilidades-especiales.md` §5 «estado honesto» → implementado (y el pie del SVG
    `vendaje-de-campo.svg` «la WIP aún no lo hace» queda obsoleto); `unidad-activa.md` §4 la `H`
    deja de estar «no cableada».
  - `TODO.md`: líneas 187 (031 hecho, 032 pendiente), 153 (AoE: el Vendaje es un AoE radio 1) y 93.

## Tareas

- [x] Arreglar `src/skill_system.rs`: quitar `use std::mem;`, erratas de comentarios,
      `status` → `stats` (`:152`); selección de objetivo por `(distancia, vida)`; muerte por
      `EventoUnidadEliminada` + `&mut Experiencia` en la query + +50 XP al abatir; traza de
      muerte con emoji del repo. — 2026-12-21
- [x] Arreglar `src/main.rs`: import explícito `use crate::skill_system::procesar_habilidad_especial;`
      (fuera el glob `skills_system::*`); mover el sistema a la tupla núcleo con
      `.after(procesar_combate)` + `.before(gestionar_bajas/limpiar_cola_iniciativa/procesar_subida_nivel)`
      y comentarios de grupo actualizados. — 2026-12-21
- [x] Tests en `skill_system::tests` (14, `MinimalPlugins` + `StatesPlugin`): bloque 1 puertas
      (6: un solo fotograma con `clear_just_pressed`, cola vacía, activa fantasma, activa enemiga,
      <2 PA avisa sin gastar, `run_if` fuera de `EnCombate`); bloque 2 Flecha (5: 2 PA + daño puro
      ignorando defensa, cercano/empate menos vida, fuera de rango avisa sin gastar, letal → +50 XP
      + mensaje, integración `skill → limpiar_cola → gestionar_bajas`); bloque 3 Vendaje (3: cura a
      sí y a adyacentes con tope, no cura enemigos/sobre-sanos/lejos). `cargo test` verde (382). — 2026-12-21
- [x] Batería 1:1 `doc/tests/bateria-tests-skill-system.md` + SVG `skill-<test>.svg` por test en
      `doc/tests/bateria-tests/` (14 figuras + `skill-andamiaje.svg` exenta) y registro en el dict
      `BATERIAS` de `verificar-1a1.py`; `verificar-1a1.py` en verde (14 tests = 14 filas). Revisión
      visual en navegador (hoja de contactos + capturas ampliadas, sin tofu ni recortes). — 2026-12-21
- [x] Mapa de arquitectura: fila nueva en §1 + filas de componentes/recursos/mensajes que cambian
      + comentario de greps + figuras `mapa-general.svg` y `recursos-y-mensajes.svg` (y nota en
      `flujo-combate.svg` si la cadena de muerte lo requiere). Greps del pie del readme cuadrando
      (63 derives; 27 líneas de registro de producción en `main.rs`). — 2026-12-21
- [x] GDD 03 📝→✅ (sección habilidades, línea 9 y sección XP) + trazabilidad `gdd/readme.md:107`.
      — 2026-12-21
- [x] `habilidades-especiales.md`: §5 «estado honesto» → estado implementado (qué se corrigió y
      por qué); pie del SVG `vendaje-de-campo.svg` actualizado y re-verificado. — 2026-12-21
- [x] `unidad-activa.md` §4: la `H` cableada (quinto consumidor de la tabla de §2) + fila nueva y
      figura `el-rol-lo-lee-quien.svg` con el quinto consumidor. — 2026-12-21
- [x] `TODO.md`: actualizar las líneas 93/153/187 (+ bloque de próximos pasos y pie con el recuento
      382). — 2026-12-21
- [x] Verificación: `cargo test` completo verde (382 passed, 0 failed), `verificar-1a1.py` verde
      (14 tests = 14 filas; 389 figuras / 382 citas), XML+`viewBox` y `medir-svg.py` en los cinco
      SVGs retocados (3 de arquitectura + 2 de conceptos), revisión visual en navegador (zoom por
      zonas de las figuras y capturas de las dos figuras de concepto), rutas resueltas (ninguna
      rota en los md tocados). — 2026-12-21
- [x] Commit corto en imperativo con **paths explícitos** (código + tests + docs + plan en el
      mismo commit; el diff de `main.rs` incluye los reformateos rustfmt de la WIP); push solo con
      confirmación del humano. — 2026-12-21
- [x] Firmar este plan (`— 2026-12-21`). — 2026-12-21