# Plan 048 — Sincronizar el TDD (`doc/tdd/`) con la fotografía post-044/046/047

> Plan de sesión de `hex_tactics` (2026-12-08). Correlativo 048 (el 047 es la integración de
> muerte end-to-end, commiteado en `0d0dad9`; el 043, el TDD original, en `4b3ba8a`). Origen:
> el humano preguntó si el TDD estaba actualizado — **no lo estaba**: se escribió durante el
> 043 y los planes 044/046/047 dejaron afirmaciones obsoletas. Solo documentación: no se toca
> `src/`, así que no dispara la regla del mapa ECS (aun así, la pregunta de arranque se hace
> como manda `AGENTES.md`; el mapa ya está al día tras 046/047).

## Contexto (verificado el 2026-12-08)

- Estado del crate: **112 tests en verde** (hex_grid 31, game_systems 25, combat_system 20,
  render_system 28, main 8), `git status` limpio.
- Hechos que el TDD no refleja:
  - **044**: el clic sobre un enemigo adyacente emite `EventoAtaque` desde
    `sistema_movimiento_tactico` — el TDD dice en dos páginas que «ningún sistema del juego
    lo emite».
  - **046**: las 3 unidades de la escena llevan `Experiencia`; el enemigo del doc 010 muere
    de verdad en la app real (verificado en ejecución).
  - **047**: la muerte está cubierta end-to-end (`el_enemigo_de_la_escena_muere_en_dos_golpes`)
    y las estadísticas del enemigo fijadas por test.
  - Recuentos de tests obsoletos: «100» (readme + `mapa-tdd.svg`), game_systems «20» (25),
    render «24» (28), main «5» (8).

## Lista cerrada de desfases

### Páginas Markdown

1. **`doc/tdd/readme.md:11`** — «100 tests, 0 fallos» → **112 tests**; refrescar la frase de
   «fotografía» para citar los planes 044/046/047.
2. **`doc/tdd/01-panorama-general.md`**
   - `:16` game_systems «20 tests» → **25**.
   - `:18` render_system «24 tests» → **28**.
   - `:19` main.rs «5 tests» → **8**.
   - `:44-46` «cámara y **dos unidades** — héroe y soldado… (`main.rs:88-160`)» → **tres
     unidades**: + enemigo `(1,0)` (vel 12, Distancia, llanura, 50 HP), las 3 con PA 2/2 y
     `Experiencia::default()`; rango actualizado a `main.rs:88-200`.
   - `:59-62` «**hoy ningún sistema del juego emite `EventoAtaque`** — el único emisor son
     los tests (ataque por clic es el paso 010 pendiente)» → **falso desde 044**: el clic
     sobre un enemigo adyacente lo emite; desde 046 la muerte ocurre en la app real
     (`gestionar_bajas` despawnea; verificado en ejecución y cubierto end-to-end por el test
     del 047).
   - Verificar las referencias de línea de `main.rs`: mensajes `:57-61` ✓, Startup `:62-70`
     ✓ y el `add_systems` de Update (empezó en `:71`) — ajustar el cierre `:84` si cambió.
3. **`doc/tdd/03-turnos-y-movimiento.md`**
   - `:40-41` «parte ante el **soldado (vel 10)**» → la cola es `[héroe 15, enemigo 12,
     soldado 10]` (el enemigo actúa en medio).
   - `:75` «**20 tests** en la batería de game-systems» → **25**.
4. **`doc/tdd/04-combate.md:5-7`** — «**ningún sistema del juego emite `EventoAtaque`**» →
   emisor real desde 044 + cadena de muerte verificada end-to-end sobre la escena real
   (046/047). Mantener los enlaces a la GDD y a la batería de combate (20 tests).

### SVGs (4 figuras, estilo común de `AGENTES.md`)

5. **`assets/readme/mapa-tdd.svg:4`** — «100 tests en verde» → **112 tests en verde**.
6. **`assets/01-panorama-general/mapa-modulos.svg`** — caja game_systems «20 tests» → **25**
   (`:28`); caja render_system «24 tests» → **28** (`:34`). (combat 20 y hex_grid 31 siguen
   bien; la caja de main.rs no lleva recuento.)
7. **`assets/01-panorama-general/bucle-sesion.svg`** — `:67` «3 · combate (montado; hoy sin
   emisor de EventoAtaque en la app real)» y `:70` «sin emisor aún» → el emisor existe (clic
   sobre enemigo adyacente → daño → muerte → despawn); repintar el carril de combate con el
   acento verde de sistema.
8. **`assets/04-combate/pipeline-resolucion.svg:77`** — leyenda «óvalo rojo punteado =
   mensaje todavía sin emisor en la app real» → verificar primero qué marca el punteado en el
   dibujo y actualizar la leyenda/nodo en consecuencia (`EventoAtaque` ya tiene emisor real).

## Fases

### Paso 0 — Línea base

- [x] `git status` limpio (salvo el propio plan) y `cargo test` → **112 en verde** antes de
      tocar nada. — 2026-12-08
- [x] Pregunta de arranque del mapa ECS: al día (lo sincronizaron los planes 046/047); el
      humano confirma que no se toca. — 2026-12-08

### Paso 1 — Páginas (puntos 1-4)

- [x] Editar `readme.md`, `01-panorama-general.md`, `03-turnos-y-movimiento.md` y
      `04-combate.md` con los cambios de la lista; cada afirmación nueva verificada contra
      `src/` (nada de recuerdos: recuentos con `cargo test -- --list`, líneas con grep).
      — 2026-12-08
- [x] **Extra detectado al ejecutar**: `05-render-y-picking.md` también estaba desfasada
      (fuera de la lista original) — recuento 24→28 con desglose por bloques (6/4/8/10),
      8 referencias de línea desplazadas (`:19`→`:20` … `:92`→`:93`, verificadas con grep),
      descripción de los anillos actualizada al pintado por bando del 045 (cian mover,
      rojo atacar, aliado sin anillo). — 2026-12-08

### Paso 2 — SVGs (puntos 5-8)

- [x] Los 4 SVGs con cambios mínimos de texto/color (no redibujar lo que sigue correcto)
      + **extra**: `mapa-tdd.svg` «las 3 puertas del movimiento» → «el desenlace por
      ocupante del destino» (cambio del 044, detectado en la revisión visual).
      `bucle-sesion.svg` además: «cámara + héroe + soldado + enemigo» y «vacía −1 PA ·
      aliado bloquea · enemigo ataca». — 2026-12-08
- [x] Verificación: los 5 SVGs tocados `[xml]` parsean con `viewBox`; `medir-svg.py` no
      existe en el repo (omitido); todos los `![]()` y enlaces de los md resuelven
      («enlaces OK»). — 2026-12-08
- [x] Revisión **visual** con capturas headless de Edge de las 5 figuras (criterio
      `AGENTES.md`: sin recortes, solapes ni glifos tofu). — 2026-12-08

### Paso 3 — Cierre

- [x] Firmar cada casilla de este plan con `— 2026-12-08` al verificarse. — 2026-12-08
- [x] Commit único (docs: TDD sincronizado con 044/046/047) y push a `origin main`
      (`9256ac4`). — 2026-12-08

## Fuera de alcance

- No se toca `src/` ni el mapa ECS (está al día).
- No se describe lo pendiente (IA enemiga, purga de `ColaIniciativa`/doc 011): el TDD
  fotografía lo implementado y lo pendiente se enlaza a `TODO.md`/GDD como ya hace.
- No se reescriben los pasos históricos de `doc/Parte1-Esqueleto/` (regla del repo).