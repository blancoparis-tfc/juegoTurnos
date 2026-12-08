# Plan 046 — Arreglo del enemigo inmortal: `Experiencia` en las unidades de la escena + guarda de tests

> Plan de sesión de `hex_tactics` (2026-12-08). Correlativo 046 (el 045 es el de indicadores por
> bando, commiteado en `0f188f4`). Nace de un diagnóstico pedido por el humano: «por qué el
> enemigo no muere con dos clics como promete el manual (doc 010 §4)».

## Contexto (diagnóstico verificado el 2026-12-08)

El manual del paso 10 promete: «Con dos clics consecutivos derrotará al enemigo, ganará +50 XP
y el sistema `gestionar_bajas` borrará la ficha roja». En la app real el enemigo **sobrevive**.

Cadena causal (verificada en código y en ejecución):

1. `procesar_combate` (doc 004) pide `query_estado: Query<(&mut Estadisticas, &mut Experiencia),
   With<Unidad>>` (`src/combat_system.rs:96`) y aplica el daño con `if let Ok(...)`
   (`combat_system.rs:149-154`): a una unidad **sin `Experiencia`** el `get_mut` devuelve `Err`
   y el golpe se descarta **en silencio** (sin traza).
2. Los 3 spawns de `configurar_escena` (`src/main.rs`) creaban las unidades **sin `Experiencia`**
   (el código del doc 010 tampoco la incluía).
3. Sin daño aplicado: `vida_actual` no baja → `EventoUnidadEliminada` nunca se emite →
   `gestionar_bajas` no despawnea. El daño *calculado* sí mataba en 2 golpes
   (héroe: 25 × (1 + 0.25 rasgo + 0.15 altura) − 5 defensa = 30/golpe vs 50 HP).
4. Los 20 tests de combate pasaban porque su andamiaje (`combat_system.rs:337`) **sí** spawnea
   `Experiencia::default()` — divergencia andamiaje ↔ escena real.

Evidencia de ejecución (log `juego045.log`, clics reales del humano antes del arreglo):
2× «⚔️ ¡Objetivo enemigo detectado!» y nunca «⭐ ¡Enemigo eliminado!»; tras el arreglo, verificación
más abajo.

Decisión del humano (2026-12-08): «aplica el arreglo» — las 3 líneas + test de guarda.

## Paso 0 — Diagnóstico (solo lectura)

- [x] Causa raíz localizada en `combat_system.rs:96/149` y en los spawns de `main.rs`. — 2026-12-08
- [x] Log de la ejecución real con clics del humano: ataques sí, muerte nunca. — 2026-12-08
- [x] Detectado de paso: los tests de `main.rs` estaban **ya fallando** en la línea base
      (`la_escena_crea_camara_y_dos_unidades` esperaba 2 unidades con 3 spawneadas — el enemigo
      del WIP del plan 046 preexistente al commit; se arreglan en el Paso 2). — 2026-12-08

## Paso 1 — El arreglo (`src/main.rs`)

- [x] Import ampliado: `use crate::combat_system::{Elevacion, Experiencia, PerfilCombate};`. — 2026-12-08
- [x] `Experiencia::default()` en los 3 spawns (`configurar_escena`): héroe (0,1), soldado (0,2)
      y enemigo (1,0). El del héroe lleva un comentario de por qué (bug del doc 010). — 2026-12-08

## Paso 2 — Tests (`src/main.rs`, `mod tests`)

- [x] `la_escena_crea_camara_y_dos_unidades` → **`la_escena_crea_camara_y_tres_unidades`**
      (3 `Unidad`: héroe + soldado + enemigo del doc 010). — 2026-12-08
- [x] `las_fichas_usan_malla_y_materiales_creados`: 3 materiales (azul/verde/rojo) y la tercera
      coordenada (1,0). — 2026-12-08
- [x] `la_cadena_de_startup_ordena_la_iniciativa`: cola `[héroe(15), enemigo(12), soldado(10)]`
      con el enemigo como segundo. — 2026-12-08
- [x] Test nuevo `toda_unidad_de_la_escena_lleva_experiencia`: las 3 unidades llevan
      `Estadisticas` + `Experiencia` (guarda contra el descarte silencioso de daño). — 2026-12-08
- [x] `cargo test` → **110 en verde** (antes: 109 con 2 fallos de `main`). — 2026-12-08

## Paso 3 — Verificación en ejecución real

- [x] `cargo run --features bevy/dynamic_linking` (log `juego046.log`). — 2026-12-08
- [x] Inicio: «Línea de tiempo calculada: **3** unidades en la cola». — 2026-12-08
- [x] Tras clics reales sobre el enemigo (script de SendInput, ventana en foreground):
      `⭐ ¡Enemigo eliminado! +50 XP para el atacante` y `💀 Entidad 440v0 eliminada del tablero.`
      con captura de pantalla que confirma la ficha roja desaparecida
      (`juego046-final.png`). **El doc 010 §4 funciona.** — 2026-12-08

## Paso 4 — Documentación de la batería (`doc/tests/bateria-tests-main.md`)

- [x] Cabecera: **6 tests** (de 110) y descripción con las tres unidades y la guarda. — 2026-12-08
- [x] Tabla: fila renombrada a `la_escena_crea_camara_y_tres_unidades`, fila de materiales a 3,
      fila de iniciativa con el orden de 3, **fila nueva** de la guarda de `Experiencia`. — 2026-12-08
- [x] Embeds actualizados + embed nuevo con pie; sección «Relación con el resto» menciona el
      enemigo del 010 y la guarda del 046. — 2026-12-08

## Paso 5 — SVGs (regla 1:1)

- [x] `main-la_escena_crea_camara_y_dos_unidades.svg` renombrado a
      `main-la_escena_crea_camara_y_tres_unidades.svg` y redibujado (3 unidades). — 2026-12-08
- [x] `main-las_fichas_usan_malla_y_materiales_creados.svg`: «1 círculo + 3 colores». — 2026-12-08
- [x] `main-la_cadena_de_startup_ordena_la_iniciativa.svg`: cola de 3 y enemigo como segundo. — 2026-12-08
- [x] Nuevo `main-toda_unidad_de_la_escena_lleva_experiencia.svg` (guarda de producción). — 2026-12-08
- [x] `verificar-1a1.py` → **1:1 EN VERDE** (110 ↔ 110; 115 figuras / 110 citas). — 2026-12-08
- [x] Revisión **visual** con capturas headless de Edge: los 4 SVGs de la batería sin recortes,
      solapes ni glifos tofu; las 2 figuras del mapa ECS (`mapa-general.svg` y
      `flujo-picking.svg`, textos ampliados) también caben. — 2026-12-08

## Paso 6 — Mapa de arquitectura ECS (`doc/arquitectura/readme.md`)

- [x] Cabecera: 110 tests, planes 039-041/044/045/046 y las tres unidades con `Experiencia`. — 2026-12-08
- [x] Fila `configurar_escena`: `Camera2d` + héroe + soldado + enemigo (las 3 con
      `Experiencia::default()`); batería de `main` (6). — 2026-12-08
- [x] Fila `Experiencia`: escritoras/lectores actualizados (la exige la query de estado de
      `procesar_combate`; ahora la llevan las 3 unidades de la escena) + enlace a la guarda. — 2026-12-08
- [x] Fila `Unidad`: spawns en `main.rs:102/138/172`. — 2026-12-08
- [x] Cadena de arranque: «ampliada con el enemigo del 010 en el 046». — 2026-12-08
- [x] Cadena de combate corregida: `gestionar_bajas` **no** purga la cola (el texto prometía
      «y fuera de ColaIniciativa»; `limpiar_cola_iniciativa`, doc 011, no existe). — 2026-12-08
- [x] **Deuda 12 nueva**: la purga de `ColaIniciativa` tras un despawn se vuelve activa desde el
      046 (antes el enemigo no podía morir). — 2026-12-08
- [x] Figuras: `mapa-general.svg` y `flujo-picking.svg` («tres fichas, planes 041 y 046»). — 2026-12-08
- [x] Greps del pie: sin cambios (no nace ningún `derive`; 10 registros de producción intactos). — 2026-12-08

## Paso 7 — Cierre y commit

- [x] `TODO.md` actualizado. — 2026-12-08
- [x] Commit único con: `src/main.rs`, `doc/tests/bateria-tests-main.md`, los SVGs de la batería,
      `doc/arquitectura/readme.md` (+ 2 figuras), `TODO.md` y este plan. — 2026-12-08
- [x] **Push a `origin main`** (`33be86c`). — 2026-12-08
- [ ] **NO commiteado** el WIP ajeno del plan 043: `AGENTES.md`, `doc/tdd/` y
      `doc/todo/opencode/043-2026-12-08-tdd-implementado.md`.

## Fuera de alcance (deuda que queda apuntada)

- **Deuda 12 del mapa ECS**: `gestionar_bajas` despawnea pero no purga `ColaIniciativa`
  (`limpiar_cola_iniciativa`, doc 011, no existe) — tras una muerte, `indice_actual` puede
  apuntar a una entidad muerta. Es el siguiente escalón ahora que las muertes ocurren de verdad.
- El manual del doc 010 §3 tiene el mismo agujero (su spawn de enemigo tampoco incluye
  `Experiencia`): los pasos históricos no se reescriben (regla del GDD), el código manda.