# Plan 095 - mejora del concepto `ColaIniciativa`: anclajes vivos, ejemplo trabajado y SVGs nuevos

> Fecha: 2026-12-20 · Estado: **completo** (push `a4c4544..0477ad4` hecho y firmado) · Origen: petición del humano («Puedes crear el concepto
> de ColaInactiva si no existe y en caso de existir mejorar la documentación, poner ejemplo y
> diagramas con svg»). `ColaInactiva` no existe en código, GDD ni docs; al preguntarle, el humano
> confirmó que se refería a **`ColaIniciativa`**. Alcance acordado: mejorar la documentación del
> concepto (sin tocar código).

## Contexto verificado (2026-12-20)

- La página del concepto existe: `doc/conceptos/turnos/cola-de-iniciativa.md` (con su SVG
  `assets/cola-de-iniciativa/cola-con-muerto.svg`), pero lleva anclajes y descripciones **desfasados**
  respecto a `src/game_systems.rs` tras los planes 092–094:
  - el struct `ColaIniciativa` cita `src/game_systems.rs:52-54`; hoy vive en `:62-65`;
  - el §2A describe `query.get_mut(entidad_activa)` + `if let Ok(…)` en `:105-108`; el código actual
    (`sistema_movimiento_tactico`, `:147`) indexa `cola.orden_unidades[cola.indice_actual]` en `:187`,
    barre la query buscando la activa y descarta la orden con `let Some(origen) = pos_activa_actual
    else { continue; }` en `:212-214` — mismo efecto silencioso, mecanismo distinto;
  - el §2B cita el indexado en `:105`; hoy son `:187` (movimiento) y `:380` (avance de turno);
  - el readme de la carpeta (estado 2026-12-08) dice que el recálculo de la línea de tiempo «no está
    cableado» y que las unidades que spawnen después «no entrarán en la cola»; hoy
    `calcular_linea_de_tiempo` corre en `Startup` (`main.rs:97`) **y** en la cadena `OnExit(Victoria)`
    (`main.rs:180`), de modo que oleada y reserva sí entran en la cola al arrancar y al resetear;
    lo que sigue sin cablear es el recálculo **en cada cierre de ronda dentro de la batalla** (no hay
    registro en `Update`).
- El SVG `cola-con-muerto.svg` repite el mecanismo viejo (`get_mut(Orco) = Err(NotSpawned)` /
  «el if let Ok salta el bloque») en sus líneas 25-26.
- Sin cambios de código → el mapa de arquitectura (`doc/arquitectura/readme.md`) **no** se toca: no
  hay nuevos `derive`, registros ni firmas (la sincronización de esta sesión quedó en `a4c4544`).
- Las cifras canónicas (PA, reajustes) siguen viviendo solo en el GDD 02; la página enlaza y explica
  el porqué, no las reescribe.

## Tareas

- [x] `cola-de-iniciativa.md`: refrescar anclajes (`:62-65`, `:187`, `:212-214`, `:380`, `:401`);
      reescribir el §2A con el mecanismo actual (barrio de la query + `else { continue }`) noting
      honestamente que el esqueleto original del 007 usaba `get_mut`; corregir el §4 (recálculo hoy
      solo en `Startup` + `OnExit(Victoria)`, no por cierre de ronda) y la frase de cierre sobre
      empates. — 2026-12-20
- [x] Sección nueva con ejemplo trabajado de la escena real del nivel 1 (cola
      `[Trasgo 16, Héroe 15, Orco 11, Soldado 10]`, `indice_actual = 0`): quién actúa, qué le pasa a
      las «inactivas» (ni se mueven ni gastan PA — test
      `solo_se_mueve_la_unidad_activa_de_la_cola`) y qué dispara el cierre de ronda
      (`gestionar_avance_turno`, `:358`). Extra corregido sobre la marcha: la escena del nivel 1
      lleva Soldado (vel 10), no Arquero — el esqueleto-arquero solo entra con nivel ≥ 2 (GDD 05).
      — 2026-12-20
- [x] SVG nuevo `assets/cola-de-iniciativa/entity-y-generacion.svg`: por qué una ID vieja nunca se
      confunde con una entidad reutilizada (índice + generación). — 2026-12-20
- [x] SVG nuevo `assets/cola-de-iniciativa/activa-vs-inactivas.svg`: la cola completa con el índice
      sobre la activa y las inactivas intactas (PA y posición). — 2026-12-20
- [x] `cola-con-muerto.svg`: corregir las dos líneas de texto del panel izquierdo al mecanismo actual
      (sin tocar la geometría). — 2026-12-20
- [x] `readme.md` de la carpeta: actualizar el bloque de estado (2026-12-20: `Startup` +
      `OnExit(Victoria)` cableados; sigue sin cablearse el recálculo por ronda) y la frase de las
      unidades que spawnan después (oleada del 030 sí entra al arrancar y al resetear). — 2026-12-20
- [x] Verificación: parseo XML + `viewBox` de los SVGs nuevos/retocados, `medir-svg.py` en verde,
      revisión **visual** en navegador y comprobación de que las rutas `![]()` resuelven.
      — 2026-12-20 (3 SVGs XML+viewBox OK; medir-svg 3/3 OK tras mover los `font-size` de los `<g>`
      a los `<text>` propios — el medidor no hereda el del grupo; rutas `![]()` y enlaces de
      «Relacionado» resueltos; dos capturas visuales, sin recortes ni tofu).
- [x] Commit corto en imperativo (docs + plan en el mismo commit); push solo con confirmación.
      — 2026-12-20 (`0477ad4`; ojo: el primer intento con `git add -A` arrastró la WIP ajena de
      `src/main.rs` + `src/skill_system.rs`, se deshizo con `git reset --mixed HEAD~1` y se rehizo
      solo con los 6 ficheros de docs; la WIP queda intacta sin commitear).
- [x] Firmar este plan (`— 2026-12-20`).
      - 2026-12-20 (push `a4c4544..0477ad4` confirmado por el humano)