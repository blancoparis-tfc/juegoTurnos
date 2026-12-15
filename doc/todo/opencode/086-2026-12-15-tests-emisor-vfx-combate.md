# Plan 086 - Tests de los emisores de `EventoTextoFlotante` en `combat_system` (doc 025)

> Fecha: 2026-12-15 · Estado: **completado** · Spec: [GDD 03 — Combate](../../gdd/03-combate.md) §«Números flotantes» (✅)
> Origen: revisión de cobertura pedida por el humano tras el commit `5e16547` (cableado del doc 025
> sobre el plan 085). Los dos emisores nuevos —«−X»/«−X ¡FLANQUEO!» rojo en `procesar_combate`
> (`src/combat_system.rs:212`) y «¡NIVEL n!» dorado en `procesar_subida_nivel`
> (`src/combat_system.rs:386`)— **no los verifica ningún test**: las Apps de combate ya registran
> `add_message::<EventoTextoFlotante>()` pero nadie lee el mensaje; la batería de `vfx_system` solo
> prueba el módulo con eventos escritos a mano. El enlace combate→vfx queda sin pinchar.

## Contexto verificado (2026-12-15)

- Espías existentes del módulo: `MuertesDetectadas` (cuenta `EventoUnidadEliminada`) y
  `SubidasDetectadas` (cuenta `EventoSubidaNivel` + último nivel) — patrón a replicar.
- `EventoTextoFlotante` (`src/vfx_system.rs:10`) deriva solo `Message, Debug` (sin `Clone`): el
  espía capturará tuplas `(String, HexCoord, Color)`; `HexCoord` deriva `PartialEq` y `Color`
  también, así que las aserciones son directas.
- `app_combate()` ya tiene la cadena `gatillo → procesar → bajas → espía de muertes` con `.chain()`;
  `app_nivel()` tiene `procesar_subida_nivel → contador_subidas`. El espía nuevo entra detrás de
  ambos eslabones.
- Regla 1:1 (`verificar-1a1.py`): cada test nuevo necesita su fila en
  `doc/tests/bateria-tests-combat-system.md` y su figura `combate-<slug>.svg`.
- La cabecera de la batería dice «49 tests (de 200 totales del crate)»: el recuento del crate está
  obsoleto (hoy 306); con los 6 nuevos pasa a **55 en la batería / 312 en el crate**.

## Fase 1 — Código (`src/combat_system.rs`, módulo `#[cfg(test)]`)

- [x] Espía `FlotantesDetectadas` (`Vec<(String, HexCoord, Color)>`) + sistema `contador_flotantes`
      (`MessageReader<EventoTextoFlotante>`), junto a los espías existentes. **Nota**: el reader da
      `&EventoTextoFlotante`, así que el mensaje se captura con `.clone()` (el evento no deriva
      `Clone`) — 2026-12-15
- [x] `app_combate()`: `init_resource::<FlotantesDetectadas>()` + `contador_flotantes` al final de
      la cadena — 2026-12-15
- [x] `app_nivel()`: idem con `(procesar_subida_nivel, contador_subidas, contador_flotantes)` —
      2026-12-15
- [x] Bloque 9 — 6 tests (nombres y cifras tal cual, en `src/combat_system.rs`) — 2026-12-15:
  1. `el_golpe_emite_un_texto_rojo_con_el_dano` — duelo sin ventaja: 1 evento, «-20», coord del
     defensor (0,0), rojo `srgb(1.0, 0.25, 0.25)`.
  2. `el_flanqueo_marca_su_texto_con_flanqueo` — «-25 ¡FLANQUEO!» (defensa anulada).
  3. `el_golpe_letal_tambien_emite_su_texto` — el emisor va **antes** del daño: «-26» emitido
     aunque la víctima muera (+ espía de muertes = 1).
  4. `el_ataque_descartado_no_emite_texto` — la guarda `let Ok(..) else continue` corta **antes**
     del emisor: atacante ya muerto → 0 eventos.
  5. `la_subida_emite_un_texto_dorado_con_el_nivel` — «¡NIVEL 1!» dorado
     `srgb(1.0, 0.85, 0.15)` sobre la casilla de la unidad.
  6. `el_salto_multi_nivel_emite_un_texto_por_nivel` — 300 XP → «¡NIVEL 1!» y «¡NIVEL 2!» (el bucle
     `while` escribe uno por nivel).
- [x] `cargo test combat_system` en verde (55) y `cargo test` completo sin regresiones (312) —
      2026-12-15

## Fase 2 — Batería documentada y SVGs

- [x] `doc/tests/bateria-tests-combat-system.md` — 2026-12-15:
  - cabecera: 49→**55** tests, «200 totales del crate»→**312**, mención al doc 025 (bloque 9);
  - sección de andamiaje: snippet de `app_combate()` actualizado (ya se quedaba obsoleto desde el
    cableado: faltaba `add_message::<EventoTextoFlotante>()`) + descripción del espía de flotantes;
  - nuevo **bloque 9** con su tabla (6 filas, columna «Figura»);
  - «Qué NO cubre todavía»: el texto dorado ya está cubierto; `EventoSubidaNivel` sigue sin lector
    (deuda 15) — reescrita la viñeta;
  - «Relación con el resto»: enlace a la [batería de `vfx_system`](bateria-tests-vfx-system.md)
    (la consumidora del evento).
- [x] 6 SVGs `doc/tests/bateria-tests/combate-<slug>.svg` (hoja de estilo de AGENTS.md: fondo
      `#0f172a`, hexes, acentos rojo `#f87171` / dorado `#f59e0b`, caja de aserciones, pie con el
      nombre del test y el bloque) — 2026-12-15 (tres corregidas tras `medir-svg.py`: solape de
      etiquetas a 26 px, desplazada la del atacante a y=190).
- [x] Verificación: XML parsea + `viewBox` + `medir-svg.py` en las 6 nuevas (todas OK) +
      `verificar-1a1.py` en verde (13 baterías, 318 figuras / 312 citas) + revisión visual en
      navegador (hoja de contacto servida por HTTP local y capturada con Playwright: sin recortes,
      solapamientos ni glifos tofu; temporales `_hoja-086.*` y `.playwright-mcp/hoja-086.png`
      borrados) — 2026-12-15.

## Fase 3 — Sync del mapa de arquitectura y cierre

- [x] `doc/arquitectura/readme.md`: el espía nuevo es un `derive(Resource)` de test → greps del pie
      **52→53** líneas (andamios 20→21) y `FlotantesDetectadas` añadido a la lista del comentario;
      fila de `EventoTextoFlotante`: los tests de combate/subida ya lo capturan con espía (plan 086)
      y cabecera a la fotografía del 086 (312 tests) — 2026-12-15
- [x] `cargo test` completo en verde + `verificar-1a1.py` en verde — 2026-12-15 (312 tests; 13
      baterías, 318 figuras / 312 citas)
- [x] Commit (código + docs en el mismo commit, regla de AGENTS.md), mensaje corto en imperativo —
      2026-12-15
- [x] Firmar este plan con fecha y mencionar su ruta al cerrar la sesión — 2026-12-15
      (`doc/todo/opencode/086-2026-12-15-tests-emisor-vfx-combate.md`)