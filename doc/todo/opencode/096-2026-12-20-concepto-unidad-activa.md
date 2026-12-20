# Plan 096 - concepto `unidad-activa`: el rol que señala la cola, con ejemplo y SVGs

> Fecha: 2026-12-20 · Estado: **completo** (push `afbb05e..04fb835` hecho y firmado) · Origen: petición del humano («puedes crear el concepto
> de unidad activa, con ejemplos y diagrama svg explicativos»).

## Contexto verificado (2026-12-20, sobre HEAD `afbb05e`)

- No existe página de concepto dedicada a la «unidad activa»: el rol vive repartido entre
  `doc/conceptos/turnos/cola-de-iniciativa.md` (la cola como recurso), el GDD 02 (solo una línea:
  «Solo la **unidad activa** puede actuar») y los comentarios de código. La nueva página en
  `doc/conceptos/turnos/unidad-activa.md` no debe duplicar la de la cola: se centra en **el rol**
  (quién lo lee, qué desbloquea, cómo rota) y enlaza.
- Anclajes verificados en el código commiteado:
  - el rol es una posición, no un componente: `orden_unidades[indice_actual]` en
    `game_systems.rs:187` (`sistema_movimiento_tactico`), `ai_system.rs:73` (con `.get()`,
    fantasma-seguro), `render_system.rs:252` (`actualizar_indicadores_rango`, `:205`) y
    `ui_system.rs:111-112` (panel de ficha, con `if let Ok` — test
    `la_entidad_activa_invalida_no_rompe_el_panel`, `:362`).
  - el ratón **no** elige quién se mueve: doc comment `game_systems.rs:124-127`.
  - puertas del movimiento: cola existe, destino real del tablero, activa con `PosicionHex`
    (`:212` `else { continue }`); CASO A enemigo → rango efectivo + 1 PA → `EventoAtaque` con
    `atacante: entidad_activa` (`:233-251`); CASO B vacía → A* paga coste en PA (`:264-272`);
    CASO C aliada → nada (doc `:143`).
  - fin de turno: humano `Espacio` (`detectar_input_fin_turno`, `:346-353`); IA emite
    `EventoFinTurno` al agotar opciones/PA (`ai_system.rs:104/125/164/221`);
    `gestionar_avance_turno` (`:358`) sube el índice y, al pasarse del final, resetea a 0 +
    `EventoFinRondaGlobal`.
  - presupuesto: 2 PA por ronda (GDD 02; test `pa_inactiva.actuales == 2` en
    `solo_se_mueve_la_unidad_activa_de_la_cola`, `:1409/1468`); atacar 1 PA (`:234-238`); mover
    cuesta el coste A* (llanura 1/hex — test `:1032`); anillos cian en cero con 0 PA (GDD 09).
  - la habilidad con `H` (doc 031) está **diseñada** para leer este rol (GDD 03:85, ≥2 PA) pero no
    cableada en HEAD: la página lo dice como pendiente, sin citar el WIP `src/skill_system.rs`.
- Sin cambios de código → el mapa de arquitectura (`doc/arquitectura/readme.md`) **no** se toca.
- Anti-duplicación: los diagramas del GDD (`02-turnos/ciclo-ronda.svg`, `03-combate/anillos-clic.svg`)
  no se redibujan; la página enlaza y explica el «por qué» del rol.

## Tareas

- [x] Crear `doc/conceptos/turnos/unidad-activa.md`: §1 el rol es una posición, no un componente;
      §2 quién lee el rol (los cuatro consumidores); §3 cómo rota (fines de turno humano/IA,
      avance, cierre de ronda, purga y fantasma — enlazando la página de la cola); §4 el
      presupuesto del turno (2 PA, ataque, A*, anillos); §5 ejemplo trabajado (nivel 1, turno a
      turno); Relacionado. — 2026-12-20
- [x] SVG `assets/unidad-activa/el-rol-lo-lee-quien.svg`: la cola en el centro y los cuatro
      consumidores que preguntan por el rol. — 2026-12-20
- [x] SVG `assets/unidad-activa/como-rota-el-rol.svg`: Espacio/IA → `EventoFinTurno` → índice+1 →
      cierre de ronda; purga y fantasma como ajustes del rodaje. — 2026-12-20
- [x] SVG `assets/unidad-activa/el-presupuesto-de-la-activa.svg`: 2 PA y sus tres usos (mover
      coste A*, atacar 1, guardar), más los «no-castes» (caso C, objetivo fuera de rango). — 2026-12-20
- [x] `readme.md` de la carpeta: fila nueva en «Qué hay en esta carpeta» + enlace en Relacionado.
      — 2026-12-20
- [x] `cola-de-iniciativa.md`: añadir la página nueva a «Relacionado» (enlace bidireccional).
      — 2026-12-20
- [x] Verificación: parseo XML + `viewBox` de los SVGs, `medir-svg.py` en verde, revisión **visual**
      en navegador y rutas `![]()` resueltas. — 2026-12-20 (3 SVGs XML+viewBox OK; medir-svg 3/3
      tras poner `font-size` explícito en cada `<text>` — el medidor no hereda el del grupo;
      16 rutas/enlaces del md resueltos; captura visual sin recortes ni tofu).
- [ ] Commit corto en imperativo (docs + plan en el mismo commit); push solo con confirmación.
- [x] Firmar este plan (`— 2026-12-20`).
      - 2026-12-20 (push `afbb05e..04fb835` confirmado por el humano)