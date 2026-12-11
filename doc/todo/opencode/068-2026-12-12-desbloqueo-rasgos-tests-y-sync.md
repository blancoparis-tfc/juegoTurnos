# Plan 068 — Desbloqueo de rasgos (018): tests, arista del triángulo y sync de docs

> Fecha: 2026-12-12 · Estado: ✅ completado · Puerta de entrada: WIP sin commitear del humano
> sobre `src/combat_system.rs` (variante `RasgoCombate::Anticaballeria`, fn privada
> `evaluar_desbloqueo_rasgos` llamada desde el bucle de `procesar_subida_nivel` y un error de
> compilación: la línea 391 usa `Caballeria` cuando la variante del enum es `Cabelleria`),
> pedidos como «crea los test y cambia los que sean necesarios para los métodos nuevos o que
> cambian en combat_system.rs, y actualiza la documentación y los diagramas SVG».
> Decisiones del humano en la sesión: **implementar ahora la arista Anticaballería→Caballería**
> (decisión ya registrada en el GDD 03, línea 51), **limpieza completa de typos y estilo** de las
> líneas nuevas del WIP, y **ejercer `evaluar_desbloqueo_rasgos` vía el sistema**
> (`procesar_subida_nivel`), no con llamadas directas.

## Contexto

Tras el commit `ce49173` (plan 067) el humano añadió, sin commitear:

- Variante `RasgoCombate::Anticaballeria` en el enum del triángulo.
- `evaluar_desbloqueo_rasgos(perfil, nuevo_nivel, es_heroe)`: hito nivel 2 (segunda
  especialización: `InfanteriaLigera → Anticaballeria`, `Distancia → Cabelleria`,
  `Cabelleria → InfanteriaLigera`) y hito nivel 4 solo héroes (rasgo maestro `Cabelleria`),
  ambos con guarda `contains` contra duplicados; traza por rasgo aprendido.
- La llamada desde el bucle `while` de `procesar_subida_nivel` (una llamada por nivel subido).
- Un cambio de formato en `mod tests` (literal `Experiencia` multilínea).

Huecos detectados:

- **No compila**: `src/combat_system.rs:391` usa `RasgoCombate::Caballeria`; la variante es
  `Cabelleria`.
- El GDD 03 (línea 51) ya decidió que la arista **Anticaballería→Caballería** entra en el
  triángulo ampliado y «el código deberá implementarla así»; `tiene_ventaja_rasgo` la dejó fuera.
- Typos y estilo en las líneas nuevas: «ESPçECIALIZACIÓN», «motanda», línea en blanco entre el
  `///` y la fn.
- Ningún test existente aserta sobre `rasgos` tras subir a nivel 2, pero
  `trescientos_xp_suben_dos_niveles_de_un_golpe` ahora dispara el hito de nivel 2: conviene
  adaptarlo para documentar el rasgo ganado.

## Fase 1 — Producción (arreglo + limpieza + arista)

- [x] `src/combat_system.rs:391`: `RasgoCombate::Caballeria` → `Cabelleria` (arreglo de compilación). — 2026-12-12
- [x] Limpieza de las líneas nuevas del WIP: trazas «🌟 ¡Especialización desbloqueada! …» y
      «👑 ¡Maestría de héroe! …» en el estilo del repo (emoji + frase, precedentes:
      «🚫 ¡Sin Puntos de Acción para atacar!»), «motanda» → «montada», fuera la línea en blanco
      entre el `///` y la fn, tildes en los comentarios nuevos. La traza 🎉 ya commiteada no se toca. — 2026-12-12
- [x] `tiene_ventaja_rasgo`: añadir la rama `(Anticaballeria, Cabelleria) => true` y actualizar
      los doc-comments del enum (línea 15) y de la fn (línea 254) para reflejar el triángulo
      ampliado (decisión del GDD 03). — 2026-12-12
- [x] `cargo test`: compila y la baseline de 192 tests sigue verde (ningún test aserta `rasgos`
      tras la subida, salvo el que se adapta en fase 2). — 2026-12-12

## Fase 2 — Tests nuevos (bloque 8 «desbloqueo de rasgos» + arista en bloque 1)

- [x] Helper `veterano_con_xp` parametrizado por `rasgos` (hoy fijado a `InfanteriaLigera`);
      actualizar sus llamadas existentes. — 2026-12-12
- [x] `al_nivel_dos_la_infanteria_aprende_anticaballeria`: xp 300/nivel 0 → nivel 2 y rasgos
      `[InfanteriaLigera, Anticaballeria]`. — 2026-12-12
- [x] `al_nivel_dos_la_distancia_aprende_caballeria`: rasgos `[Distancia]` → +`Cabelleria`. — 2026-12-12
- [x] `al_nivel_dos_la_caballeria_aprende_infanteria`: rasgos `[Cabelleria]` → +`InfanteriaLigera`. — 2026-12-12
- [x] `sin_rasgo_reconocido_el_nivel_dos_no_aprende_nada`: dos unidades (rasgos vacíos y solo
      `[Anticaballeria]`) llegan a nivel 2 sin cambio de rasgos. — 2026-12-12
- [x] `el_nivel_dos_no_duplica_rasgos_ya_aprendidos`: `[Distancia, Cabelleria]` al nivel 2 →
      la guarda `contains` evita el push (rasgos intactos). — 2026-12-12
- [x] `al_nivel_cuatro_solo_el_heroe_gana_el_rasgo_maestro`: héroe y regular con xp 400/nivel 3 →
      el héroe suma `Cabelleria`, el regular no. — 2026-12-12
- [x] `el_salto_multi_nivel_pasa_los_hitos_una_sola_vez`: héroe `[Distancia]` con xp 1000 →
      nivel 4; el hito 2 suma `Cabelleria` una vez y el maestro 4 no duplica. — 2026-12-12
- [x] Bloque 1: `la_arista_anticaballeria_contra_caballeria_da_ventaja` (par verdadero, inverso
      falso, mismo rasgo falso). — 2026-12-12
- [x] Adaptar `trescientos_xp_suben_dos_niveles_de_un_golpe`: aserta
      `rasgos == [InfanteriaLigera, Anticaballeria]` tras el salto a nivel 2. — 2026-12-12
- [x] `cargo test` en verde (200 = 192 + 8). — 2026-12-12

## Fase 3 — Docs y SVGs (regla 1:1)

- [x] 8 SVGs nuevos en `doc/tests/bateria-tests/` (`combate-<test>.svg`), hoja de estilo común,
      cada uno parseable como XML con `viewBox`. — 2026-12-12
- [x] `doc/tests/bateria-tests-combat-system.md`: cabecera (49 tests de 200), fila del arista en
      el bloque 1, tabla del bloque 8, andamiaje del helper parametrizado y «Qué NO cubre» sin el
      punto 018 (ya implementado). — 2026-12-12
- [x] `doc/arquitectura/readme.md`: fila de `procesar_subida_nivel` (ahora escribe también
      `PerfilCombate.rasgos` vía el desbloqueo 018), fila de `PerfilCombate` y nota del triángulo
      ampliado; greps del pie sin cambios (no hay nuevos derives ni registros: 43 `derive` y
      registros de `main.rs` intactos, verificados). — 2026-12-12
- [x] Figuras del mapa: `flujo-combate.svg` (el eslabón de subida menciona el desbloqueo de
      rasgos) y `mapa-general.svg` (nota del desbloqueo 018 en el pie); verificación visual. — 2026-12-12
- [x] `doc/gdd/04-progresion.md`: sección 018 📝 → ✅ con citas; `doc/gdd/03-combate.md` línea 51:
      la nota de inconsistencia pasa a «arista implementada en `tiene_ventaja_rasgo` (plan 068)». — 2026-12-12
- [x] `TODO.md`: desbloqueo de rasgos (doc 018) → `[x]` con fecha y referencia al plan 068 (y
      recuento de tests de combate 41 → 49). — 2026-12-12
- [x] Extra: concepto `doc/conceptos/sistema_combate/triangulo-de-rasgos.md` + figura
      `ciclo-ampliado.svg` sincronizados (la «arista pendiente» ya está codificada: tabla, título
      de sección, «Qué fija el código hoy» y la figura pasan a 4 aristas vivas). — 2026-12-12
- [x] Extra: resync de las citas `archivo:línea` de `combat_system.rs` que el WIP + la fase 1
      desplazaron — readme del mapa (10 filas activas), `recursos-y-mensajes.svg` (3 etiquetas de
      mensajes) y `flujo-combate.svg` (pie); el GDD 04 también (`:94→:110`, `:64→:66`,
      `:319→:323`). Las deudas cerradas (históricas) y los planes/informes pasados no se tocan. — 2026-12-12

## Fase 4 — Puertas y cierre

- [x] `python doc/tests/verificar-1a1.py` en verde (combat_system 49 tests / 49 filas; 205
      figuras, 200 citas) y revisión visual de los SVGs en navegador (`http.server` + Playwright:
      8 figuras nuevas + 4 del mapa/concepto; de paso corrigió un solape del pie de
      `mapa-general.svg` entre la línea nueva del 018 y la leyenda «categorias por forma», que
      bajó a y=1076 con el lienzo a 1096). — 2026-12-12
- [x] Firma de este archivo con fecha. — 2026-12-12
- [x] Commit único (código + tests + docs + mapa), sin push salvo petición. — 2026-12-12
- [x] Post-commit: pase de formato (rustfmt) sobre las llamadas largas de `veterano_con_xp`
      y el `assert_eq!` colapsable del bloque 8 — solo formato, sin cambios de lógica;
      `cargo test` sigue en verde (200). — 2026-12-12

## Detectado y fuera de alcance (para sesiones futuras)

- Citas `combat_system.rs` desfasadas en docs **teóricos/históricos** que este plan no toca:
  `doc/tdd/assets/04-combate/pipeline-resolucion.svg` (`:93`), `doc/conceptos/ecs/world-mut.md`
  (`:320/:778/:147/:232`), `doc/conceptos/sistema_combate/stacking-de-modificadores.md`
  (`:110-143/:113-121/:142/:143/:133-138`) y `doc/conceptos/ecs/serializacion-serde-ron.md`
  (`:14`). Los planes e informes pasados son fotografía de su fecha y no se resincronizan.
- Las citas de la deuda 10 cerrada (`combat_system.rs:2` y `:104`) son históricas a propósito.
- `EventoSubidaNivel` sigue sin lector (deuda 15): el desbloqueo de rasgos no cambia eso.