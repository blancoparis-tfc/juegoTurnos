# Plan 064 — Refresco del TDD a la fotografía 2026-12-11 post-059–063

> Fecha: 2026-12-11 · Estado: ✅ ejecutado · Puerta de entrada: OK explícito del humano
> («Has actualizado la documentación de tdd con los ultimos cambios») — el TDD seguía en la
> fotografía del plan 058 (`eee940a`, 2026-12-10, 137 tests), anterior a los planes
> 059–062 (entorno) y al 063 (recorte del anillo rojo).

## Contexto

El TDD (`doc/tdd/`) es una **fotografía** del código con fecha declarada. La última fue la
del 058; desde entonces entraron al `App`:

- el recurso `EntornoBatalla` (`environment_system.rs`: `MomentoDia`, `ClimaActual`,
  `calcular_rango_efectivo`, `multiplicador_dano_distancia`, `obtener_bono_defensa_terreno`);
- el sistema `actualizar_entorno_ronda` (Update, `main.rs:89`): lee `EventoFinRondaGlobal`
  y alterna Día↔Noche cada 3 rondas;
- el CASO A de `sistema_movimiento_tactico` leyendo alcance efectivo (`game_systems.rs:215`);
- `procesar_combate` leyendo entorno (`combat_system.rs:102/141/157`: lluvia ×0.80 al
  rasgo Distancia y bono plano de defensa por terreno del defensor);
- `actualizar_indicadores_rango`: guarda `!entorno.is_changed()` (062) y disco rojo con
  alcance efectivo (063).

Recuentos actuales: **170 tests** (hex_grid 37, game_systems 39, combat 35, render 33,
main 9, environment 17); `cargo test` en verde; 1:1 EN VERDE.

## Decisiones

1. **Solo docs**: no se toca `src/`; el commit queda como `docs:` aparte del 063.
2. **Seis módulos, no cinco**: `environment_system.rs` entra en la tabla de la página 01 y
   en `mapa-modulos.svg` (redibujo acotado: fila intermedia pasa a 4 cajas; las aristas
   que no caben sin maraña se apuntan al pie, con honestidad explícita).
3. **Nada de recuerdos**: cada cifra y línea se verifica con grep/lectura de `src/` antes
   de escribir (líneas actuales tomadas esta sesión: game_systems 12/15/19/27/34/40/49/55/
   62/67/73/77/87/139/284/323/335/378; combat 16/26/37/46/56/68/78/93/241/260/290; render
   21/27/30/40/55/94/127/161/189; main 36/61/67-75/76-91/95-210; environment 9/16/24/46/
   61/71/87).
4. **Los SVG se tocan con cambios mínimos** (precedente 048/058): texto y píldoras, salvo
   `mapa-modulos.svg` que sí se redibuja por el sexto módulo. Tras editar, `medir-svg.py`
   sobre `doc/tdd` y revisión visual Edge headless de las figuras redibujadas.
5. **Fuera de alcance**: página 02 (hex_grid intacto), `TODO.md`, planes históricos, y las
   dos divergencias GDD vivas (RADIO_HEXAGONO 50→40 y arista Anticaballeria) que el TDD
   sigue declarando como «cifra del código actual» — siguen pendientes de decisión.

## Fase 0 — Base

- [x] — 2026-12-11 `cargo test` → **170/170** antes de tocar nada (la base era la misma del
      cierre del 063: árbol solo con docs por cambiar).

## Fase A — Páginas Markdown

- [x] — 2026-12-11 `readme.md`: fotografía 2026-12-11 tras 059–063; **170 tests**; fila 01
      «6 módulos»; fecha de las referencias `archivo:línea`.
- [x] — 2026-12-11 `01-panorama-general.md`: título y tabla a **6 módulos** con líneas y
      tests nuevos (game 39, combat 35, render 33 + fila de environment 17); dependencias;
      **4 recursos** (`EntornoBatalla` `main.rs:61`) y `CasillaBajoCursor` pasa a «quinto
      recurso muerto»; Startup `67-75`; Update **11 sistemas** (`76-91`); escena `95-210`;
      bucle: carril 2 (el cierre lo leen economía **y** ciclo día/noche), carril 3 (alcance
      efectivo), carril 4 (los indicadores reaccionan también al entorno); deuda 10→11.
- [x] — 2026-12-11 `03-turnos-y-movimiento.md`: líneas de recursos/mensajes nuevas;
      `sistema_movimiento_tactico :139`; **CASO A con `calcular_rango_efectivo`**; sección
      nueva `actualizar_entorno_ronda` (noche ronda 4, alba ronda 7; clima sin generador);
      verificación 33→**39** + bloque 9.
- [x] — 2026-12-11 `04-combate.md`: 27→**35** tests; líneas nuevas de la tabla; pipeline:
      paso nuevo de **lluvia** (×0.80 al rasgo Distancia, renumera 3-7→4-8), **bono de
      terreno** en la defensa total (`obtener_bono_defensa_terreno`: Bosque +5, Montaña +8,
      Agua −3, Llanura/Casa 0); «Qué falta» corregido (los bonos de terreno YA están;
      quedan proyección de línea y subida de nivel); verificación con el bloque 6.
- [x] — 2026-12-11 `05-render-y-picking.md`: líneas nuevas; `actualizar_indicadores_rango
      :189` firma `Res<EntornoBatalla>`, guarda con `!entorno.is_changed()` (062) y disco
      rojo con `calcular_rango_efectivo` (063); verificación 31→**33** + bloque 4.d.

## Fase B — SVGs

- [x] — 2026-12-11 `mapa-tdd.svg`: «137 tests» → **170**, fecha 2026-12-11; caja 01 «6
      módulos» y «14 sistemas» (Startup ×3 + Update ×11).
- [x] — 2026-12-11 `mapa-modulos.svg` redibujado: título 6 módulos; main «4 recursos · 5
      mensajes · Startup ×3 + Update ×11»; fila intermedia 4 cajas (combat 35, game 39,
      environment 17, render 33) con aristas main→×4, combat→game, game↔environment,
      render→environment y los cuatro→hex_grid; pie con dos líneas apuntando la arista
      omitida (combat→environment por legibilidad).
- [x] — 2026-12-11 `bucle-sesion.svg`: carril 1 caja ensanchada a 260 px («enemigo ≤
      alcance efectivo ataca»); carril 2 cabecera (el cierre lo leen economía y ciclo
      día/noche); carril 3 «dentro del alcance efectivo» + planes 044/054/056/061 y caja de
      `procesar_combate` «daño · XP · bono terreno · lluvia»; carril 4 cabecera
      «—incluido el entorno—», caja de indicadores «rojo en el alcance efectivo» y
      **píldora `EntornoBatalla`** (tres píldoras de 110 px).
- [x] — 2026-12-11 `flujo-de-turno.svg`: CASO A «enemigo ≤ alcance efectivo»; cabecera del
      panel 3 «(economía + ciclo día/noche)» + nota bajo `EventoFinRondaGlobal`; pie con el
      matiz del alcance efectivo.
- [x] — 2026-12-11 `pipeline-resolucion.svg`: título `:93`; emisor «dentro del alcance
      efectivo (044/056/061)»; caja lateral **Entorno** (lluvia ×0.80 · bono de terreno)
      con flecha al paso de daño; daño «− defensa total».
- [x] — 2026-12-11 `flujo-input-render.svg`: caja de movimiento «−1 PA · ataque con alcance
      efectivo»; caja de indicadores «rojo en el alcance efectivo»; **píldora
      `EntornoBatalla`** (tres píldoras de 90 px).

## Fase C — Verificación

- [x] — 2026-12-11 `python doc/tests/medir-svg.py doc/tdd` → **exit 0** tras corregir los
      dos descuadres que el propio medidor cazó en el primer pase (ver notas).
- [x] — 2026-12-11 XML parsea (`viewBox` presente) en los 6 SVG tocados (lo prueba el
      medidor, que parsea con `xml.etree`).
- [x] — 2026-12-11 Revisión visual Edge headless de las 4 figuras con cambios fuertes
      (`mapa-modulos`, `bucle-sesion`, `flujo-de-turno`, `pipeline-resolucion`): sin
      solapes, recortes ni glifos tofu; las píldoras nuevas caben.
- [x] — 2026-12-11 `cargo test` sigue **170/170** (docs-only) y `verificar-1a1.py` sigue
      **exit 0** (no cambian tests ni filas).
- [x] — 2026-12-11 Firmar casillas + «Notas de ejecución»; mirror `052-…` sincronizado.
- [ ] — Commit `docs:` con OK explícito del humano (independiente del 063).

## Notas de ejecución

1. **El medidor hizo su trabajo**: el primer pase de `medir-svg.py doc/tdd` cazó dos
   descuadres que yo mismo había introducido — la nota nueva de `flujo-de-turno` solapaba
   con «bancarrota…» (se acortó a «…: día ↔ noche») y el tag «(game_systems)» desbordaba
   la caja de movimiento de `flujo-input-render` (se quitó). Segundo pase: exit 0.
2. **Hoja de estilo respetada**: el primer dibujo de `mapa-modulos` ponía la caja de
   environment en violeta (`#a78bfa`), fuera de la paleta de AGENTS.md (cian/ámbar/rojo/
   verde/azul); se cambió a **verde** (familia «reglas del juego», hermanada con
   `game_systems`). El pie de figura apunta la única arista omitida (combat→environment)
   en vez de marañar el dibujo.
3. **`bucle-sesion` sin caja para `actualizar_entorno_ronda`**: el carril 2 no tiene
   hueco sin redibujar la figura entera; el sistema queda en la cabecera del carril y el
   recurso `EntornoBatalla` en las píldoras del carril 4 (que lo lee la guarda de los
   indicadores). La sección completa vive en la página 03.
4. **Página 04 renumerada**: la lluvia entra como paso 3 del pipeline (entre altura y
   contraataque, el orden real de `combat_system.rs`), así que los pasos 3-7 pasaron a
   4-8; «Qué falta» dejó de listar los bonos de terreno como pendientes (el 059 los
   implementó y el bloque 6 de la batería de combate los fija).
5. **Las dos divergencias GDD vivas siguen vivas**: la página 05 sigue declarando
   `RADIO_HEXAGONO = 50.0` como «cifra del código actual» frente a los 40 px del GDD, y la
   arista `Anticaballeria` no aparece en el TDD (no está implementada). Nada de esto se
   toca en este plan.