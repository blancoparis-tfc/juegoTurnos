# Plan 070 — Sync de estado: readme de la Parte 1, TODO y GDD

> Fecha: 2026-12-12 · Estado: ✅ completado · Puerta de entrada: revisión del
> `doc/Parte1-Esqueleto/readme.md` pedida por el humano tras el commit 069; la revisión
> destapó que la sección «Estado de implementación» es una fotografía del 2026-12-10
> (137 tests) y que el GDD lleva desde 2026-11-29 sin aplicar su propia regla de
> mantenimiento 1 (pasar los pasos completados de 📝 a ✅).

## Contexto verificado (2026-12-12)

- Los **19 pasos de la Parte 1 están implementados** (208 tests en verde):
  - 001–012 ya estaban ✅ en la tabla del readme (fotografía 2026-12-10).
  - 013 ✅: puerta CASO A con `rango_ataque` (`game_systems.rs:196/213`), disco rojo de
    alcance (`render_system.rs:284`), resolución sin contraataque a distancia
    (`combat_system.rs:239-240`) y penalización de lluvia (`:156-158`); `rango_ataque`
    se persiste (`save_system.rs:111`).
  - 014 ✅: `environment_system.rs` (17 tests, planes 059–063).
  - 015 ✅: `save_system.rs` (15 tests, plan 065). Ojo: el archivo real es
    `campana_guardad.ron` (`save_system.rs:13`); el desvío frente al `campana_guardada.ron`
    del doc 015 ya está anotado en el plan 065.
  - 016 ✅: `desplegar_desde_reserva` en el Startup encadenado (plan 066).
  - 017 ✅: subida de nivel en `combat_system.rs` (plan 067).
  - 018 ✅: desbloqueo de rasgos (plan 068).
  - 019 ✅: `ui_system.rs` (8 tests, plan 069).
- Desajustes adyacentes detectados en la revisión:
  - `TODO.md:43` sigue como pendiente «Combate a distancia (doc 013) y bonos de terreno
    (doc 014)»; ambos están hechos.
  - La matriz del GDD mantiene 004–018 en 📝 pese a estar implementados; la fila 003
    conserva el asterisco «aún no registrado en `main.rs`» (falso desde el plan 041);
    `03-combate.md` dice «en el código actual no hay nada de combate»; `06-entorno.md`
    dice «Diseñado sin implementar» (falso desde los planes 059–063); el resumen dice
    «✅ 2 pasos completos… el proyecto está en el paso ~003» con «Última revisión:
    2026-11-29».
  - Citas desfasadas en la tabla del readme: sistemas 13→21, tests por módulo
    (game_systems 33→39, combat 27→49, render 31→33), `limpiar_cola_iniciativa`
    `:375`→`:378`.
  - Citas desfasadas en `doc/arquitectura/readme.md` (todo `save_system.rs` corrido 6-7
    líneas por los imports del plan 066): corregidas en este sync (:51→:57, :65→:71,
    :135→:141, :12→:19, :28→:35, :39→:46, :42→:49, :7→:13) más los desajustes de uno en
    las líneas del entorno (:8/:15→:9/:16 y :23→:24) — convención del mapa: tipos en la
    línea del `#[derive]`, sistemas en la línea del `fn`.
  - Detectado y **no corregido** (fuera del alcance): `doc/conceptos/sistema_combate/reparto-de-xp.md`
    sigue diciendo «sin código» para 017/018 (ya implementados, planes 067/068); la línea
    del GDD 04 que lo enlaza lleva ahora el aviso. Queda para un plan propio si se decide
    sincronizar conceptos.

## Fase 1 — readme de la Parte 1

- [x] Refrescar «Estado de implementación»: encabezado (recuento 2026-12-12, 208 tests),
      resumen (19 implementados), filas 003/004/005 (cifras), 011 (`:378`), 013 (🚧→✅),
      014–019 (❌→✅ con dónde vive cada uno), y las notas finales (los 8 módulos existen;
      los items del TODO citados ya están marcados; nota del `campana_guardad.ron`). — 2026-12-12
- [x] Comprobar que el resto del readme sigue fiel (enlaces, prerequisitos, resultado
      final, controles, eventos) — la revisión ya lo dio por bueno; re-verificado al firmar
      (chequeo de enlaces: 0 rotos). — 2026-12-12

## Fase 2 — TODO.md

- [x] Marcar `[x]` la línea 43 (combate a distancia 013 + bonos de terreno 014) con
      dónde quedó cada cosa y fecha — 2026-12-12.
- [x] Barrer TODO.md buscando otros ítems pendientes que sean falsos tras la revisión
      (p. ej. el pie «código por ~003-013») y corregirlos: recuentos de tests por módulo
      (hex_grid 37, game_systems 39, render 33, save 15), citas de `save_system.rs`
      (:65→:71, :135→:141, :7→:13), nombre real del `.ron`, «Próximos Pasos» reescritos
      hacia la Parte 2 y pie con el recuento 2026-12-12. — 2026-12-12

## Fase 3 — GDD: matriz de trazabilidad

- [x] Filas 004–018 → ✅ (con las matizas que procedan: 010 sin registro de ocupación por
      casilla, 013 con `EstadoGuardia` sin usar = deuda 7, 001 con el «resto» concreto que
      siga 📝 si lo hay). — 2026-12-12
- [x] Fila 003: quitar el asterisco y la nota al pie («aún no registrado en `main.rs`» es
      falso desde el plan 041); comprobar filas 020–048 (deben seguir 📝, salvo matiza
      tipo cámara del 024 si procede). — 2026-12-12
- [x] Resumen («✅ 2 pasos completos… paso ~003») → 19 de 48, proyecto en el paso ~020.
      — 2026-12-12
- [x] «Última revisión» → 2026-12-12 con nota de este sync. — 2026-12-12

## Fase 4 — GDD: secciones

- [x] Pasar revista a las 12 secciones y corregir cabeceras y marcadores de mecánica que
      contradigan el código: 01 (tablero), 02 (turnos), 03 (combate: «no hay nada de
      combate» es falso), 04 (progresión: ya medio actualizado, completar), 05 (economía),
      06 (entorno: «sin implementar» es falso), 09 (UI: repasar controles pendientes),
      11 (arquitectura). 07/08/10/12: verificado — IA, victoria, arte/audio y futuro
      siguen íntegramente 📝 (sin código que los contradiga). — 2026-12-12
- [x] Cada mecánica que pase a ✅ cita dónde quedó implementada (archivo/módulo), según la
      regla 1 de mantenimiento. — 2026-12-12
- [x] No tocar números de diseño ni SVGs (solo estado); si algún SVG mostrara estado,
      actualizarlo — se comprobará: ningún SVG lleva estado, ninguno tocado. — 2026-12-12

## Fase 5 — Puertas y cierre

- [x] `cargo test` en verde (208; no hay cambios de código, se pasa por si acaso) —
      208 passed, 0 failed. — 2026-12-12
- [x] Enlaces del readme y de los ficheros del GDD tocados resuelven (chequeo automático
      sobre los 13 ficheros del sync: 0 rotos). — 2026-12-12
- [x] Firma de este archivo con fecha. — 2026-12-12
- [x] Commit único (docs), sin push salvo petición. — 2026-12-12