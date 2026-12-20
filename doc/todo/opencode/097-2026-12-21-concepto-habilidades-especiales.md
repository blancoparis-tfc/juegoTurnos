# Plan 097 - concepto `habilidades-especiales` (doc 031): diseño, ejemplo y SVGs, con estado honesto de la WIP

> Fecha: 2026-12-21 · Estado: **completo** (push `07c2f7d..4ca35a5` hecho y firmado) · Origen: petición del humano («Puedes crear la
> documentación respecto a la habilidad especial, con ejemplos y los diagramas SVG necesarios»).

## Contexto verificado (2026-12-21, sobre HEAD `07c2f7d`)

- El diseño es estable y está en dos sitios: [GDD 03 §Habilidades especiales (031)](../../gdd/03-combate.md)
  (tecla `H`, solo humano, ≥2 PA; tabla rasgo→habilidad: Infantería→**Vendaje de Campo** +25 PV a
  sí misma y aliados ≤1 con tope; Distancia→**Flecha Perforante** enemigo vivo más cercano dentro
  del rango efectivo, empate menos vida, `dano_base + 12` puro) y el paso
  [031](../../Parte2-motor-ia/031-HABILIDADES-ESPECIALES-ACTIVAS-EN.md) (especificación con código,
  registro en `Update` con `run_if(EnCombate)` y tres ejemplos prácticos). GDD 03 la marca 📝.
- **La WIP del humano** (`src/skill_system.rs`, sin commitear) es una transcripción parcial de 031
  con desviaciones verificadas, que la página documenta como estado honesto:
  - rama A presente pero con bug de PA: `:116` resta sobre la **copia local** `pa_actuales`
    (`pa_actuales -= COSTE_PA_HABILIDAD`), no sobre `pa.actuales` → el coste nunca se cobra;
    la especificación del 031 sí hace `pa.actuales -=` (`:125`);
  - rama B **vacía** (`:140-141` `else {}`): el Vendaje de Campo no existe en la WIP;
  - el sistema **no está registrado** en el `App`: `main.rs` solo añade `mod skill_system;`;
    el 031 pide `procesar_habilidad_especial` en `Update` con `run_if(in_state(EnCombate))`;
  - el daño de la rama A escribe `vida_actual` en directo (`:122`) y **no pasa por el pipeline de
    muerte**: `EventoUnidadEliminada` solo lo emite `procesar_combate`
    (`combat_system.rs:229-241`) y `gestionar_bajas` lo consume (`main.rs:120`); con la escritura
    directa un enemigo a 0 PV no muere (ni XP, ni purga de cola, ni fin de batalla). La nota del
    propio 031 («`gestionar_bajas` revisa en cada fotograma si alguna unidad tiene vida ≤ 0») está
    **desfasada** respecto al código actual: la muerte es por mensaje desde `procesar_combate`;
  - la WIP usa `tracing::info!` (convención del repo) en vez de `println!` del 031: eso es una
    mejora, no una desviación.
- Sin cambios de código → el mapa de arquitectura **no** se toca (la WIP no se commitea en este
  plan; si el humano pide completarla, abrir plan propio con mapa + tests + baterías).
- Anti-duplicación: los números canónicos viven en el GDD 03; la página explica el «por qué» y el
  flujo, y enlaza. Los diagramas del GDD 03 (rasgos, daño) no se redibujan.

## Tareas

- [x] Crear `doc/conceptos/sistema_combate/habilidades-especiales.md`: §1 qué es `H` y sus dos
      ramas (tabla); §2 las cuatro puertas del flujo; §3 Flecha Perforante con ejemplo numérico;
      §4 Vendaje de Campo con ejemplo numérico; §5 estado honesto (GDD 📝, WIP y sus desviaciones,
      incluida la nota desfasada del 031 sobre la muerte); Relacionado. — 2026-12-21
- [x] SVG `assets/habilidades-especiales/las-puertas-de-la-habilidad.svg`: las cuatro puertas y la
      bifurcación por rasgo. — 2026-12-21
- [x] SVG `assets/habilidades-especiales/flecha-perforante.svg`: rama A (búsqueda de objetivo,
      daño puro, sin contraataque) con números. — 2026-12-21 (el emoji 📝 del pie se cambió por
      texto: glifo tofu en el render; resto intacto).
- [x] SVG `assets/habilidades-especiales/vendaje-de-campo.svg`: rama B (anillo radio 1, tope de
      vida máxima) con números. — 2026-12-21
- [x] `readme.md` de la carpeta: fila nueva en «Documentación de esta carpeta» + bala en
      «Relación con el resto». — 2026-12-21
- [x] `doc/conceptos/turnos/unidad-activa.md` §4: enlazar la página nueva desde el párrafo
      «Pendiente de diseño» de la `H`. — 2026-12-21
- [x] Verificación: XML + `viewBox`, `medir-svg.py` en verde, revisión visual en navegador, rutas
      `![]()` resueltas. — 2026-12-21 (3 SVGs XML+viewBox OK y medir-svg 3/3; 3 imágenes y 20
      enlaces del md resueltos; dos capturas visuales, sin recortes ni tofu tras el fix del emoji).
- [x] Commit corto en imperativo (docs + plan en el mismo commit); push solo con confirmación.
      — 2026-12-21 (`4ca35a5`; paths explícitos, la WIP de `src/` quedó intacta).
- [x] Firmar este plan (`— 2026-12-21`).
      - 2026-12-21 (push `07c2f7d..4ca35a5` confirmado por el humano)