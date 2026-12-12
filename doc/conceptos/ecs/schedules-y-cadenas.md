# Schedules y cadenas: cuándo corre cada sistema

> Concepto. Explica los dos *schedules* que usa el repo (`Startup` y `Update`), por qué el arranque
> es una **cadena** `.chain()` y no una tupla suelta, y qué implica que la línea de iniciativa se
> calcule **una sola vez**. Comprobado contra `src/main.rs` (2026-12-12) y la fuente de Bevy
> 0.20.1; el mecanismo de `Commands` entre eslabones ya está explicado en
> [comandos-diferidos.md](comandos-diferidos.md) — aquí se ve aplicado.

![cadena de Startup y tupla de Update](assets/schedules-y-cadenas/cadena-startup-update.svg)

## La idea en tres frases

1. Bevy organiza los sistemas en **schedules**: `Startup` corre **una vez** al arrancar (el mundo
   nace), `Update` corre **en cada fotograma** (el juego vive). El repo solo usa esos dos.
2. El arranque del repo es una **cadena explícita**: escena → tablero → despliegue → línea de
   tiempo → HUD. Con `.chain()`, Bevy aplica los `Commands` pendientes **entre eslabones**
   (`ApplyDeferred`), así cada sistema ve el mundo que produjo el anterior.
3. Los 18 sistemas de `Update`: diecisiete en **tupla suelta** (deuda 2 del mapa ECS) y
   `procesar_subida_nivel` con `.after(procesar_combate)`. Hoy funciona porque los eslabones se
   hablan por mensajes, pero el orden fino no está fijado — y la regla de `AGENTS.md` se cumple
   «gratis» porque `Startup` siempre completa antes que el primer `Update`.

## El arranque real, pieza por pieza

```rust
// src/main.rs (resumen)
.add_systems(
    Startup,
    (
        configurar_escena,
        dibujar_tablero_inicial,
        desplegar_desde_reserva,
        calcular_linea_de_tiempo,
        configurar_hud_tactico,
    )
        .chain(),
)
```

El orden no es cosmético — cada eslabón **consume lo que el anterior fabricó**:

| Eslabón | Fabrica | Consume |
|---|---|---|
| `configurar_escena` (`main.rs:119`) | `Camera2d` y el enemigo (círculo rojo, malla, stats) | — (nada que leer) |
| `dibujar_tablero_inicial` (`render_system.rs:67`) | 61 losetas `Mesh2d` (mapa procedural) + relleno de `TableroTactico` | los `Assets` del mundo |
| `desplegar_desde_reserva` (`save_system.rs:181`) | las tropas de la reserva en `(0,1)`/`(0,2)` con la elevación que dicte el terreno | `TableroTactico` + `DatosCampana` |
| `calcular_linea_de_tiempo` (`game_systems.rs:89`) | `ColaIniciativa` ordenada por velocidad | **las entidades que spawnaron `configurar_escena` y `desplegar_desde_reserva`** |
| `configurar_hud_tactico` (`ui_system.rs:21`) | los paneles del HUD (Bevy UI) | — |

Si `desplegar_desde_reserva` corriera antes que `dibujar_tablero_inicial`, la elevación de las
tropas nacería sin terreno que leer; si `calcular_linea_de_tiempo` corriera antes del despliegue,
la cola nacería **incompleta** (solo el enemigo). La cadena fija ese contrato en el schedule, no en
la buena suerte del orden de los tests.

## Por qué `.chain()` y no una tupla

En una tupla suelta de `Startup`, Bevy puede ejecutar los sistemas **en cualquier orden** dentro de
la pasada. Con `.chain()`:

- el orden es el escrito;
- los `Commands` de un eslabón (spawns, inserts) se aplican **antes** del siguiente — `ApplyDeferred`
  corre entre sistemas con dependencia directa (verificado contra la fuente de `bevy_app` 0.20.1 y
  contado en [comandos-diferidos.md](comandos-diferidos.md));
- el test `la_cadena_de_startup_ordena_la_iniciativa` de la
  [batería de `main`](../../tests/bateria-tests-main.md) fija exactamente este contrato: tras
  arrancar la app de test, la cola contiene a las tres unidades **ordenadas** (héroe 15, enemigo
  12, arquero 10).

## Update: 18 sistemas que se hablan por mensajes

El `Update` del repo es una tupla suelta a propósito: los eslabones del ciclo (clic → orden →
movimiento → sincronizar; Espacio → avance → economía) se comunican con **mensajes**, no con el
orden de ejecución. Un `MessageReader` solo ve lo que su cursor no ha consumido, así que el grafo
funciona aunque Bevy baraje el orden dentro del fotograma. La única excepción explícita es
`procesar_subida_nivel.after(procesar_combate)` (plan 067): el último golpe debe resolver la
subida **en el mismo fotograma**. Desde el plan 079 la tupla también lleva `procesar_turno_ia`
(al último): sus `EventoAtaque`/`EventoFinTurno` los consumen `procesar_combate`/
`gestionar_avance_turno` en el mismo fotograma o en el siguiente según el orden que elija Bevy —
el mismo patrón que la deuda 2; la integración de la batería de `ai_system` lo fija con un
`.after(procesar_turno_ia)` explícito. Lo que sí importa y sigue sin fijar (deuda 2 del
[mapa ECS](../../arquitectura/readme.md)):

- `procesar_combate` antes que `gestionar_bajas` (el mensaje de muerte se escribe y se lee en el
  mismo fotograma — hoy lo garantizan los tests, no el schedule);
- el picking **tras** `TransformSystems::Propagate` (los `GlobalTransform` tienen que estar al día
  para `viewport_to_world_2d`).

## El coste de calcular la cola una sola vez

`calcular_linea_de_tiempo` vive en `Startup` y **nunca se vuelve a llamar** en la app real: el
cierre de ronda reinicia `indice_actual = 0` pero no reordena (la fila «cierre → nueva línea» del
[readme de turnos](../turnos/readme.md) lo marca como pendiente del 009). La consecuencia práctica
es una trampa de diseño para los pasos venideros:

> Las unidades que spawnen **después** del arranque — los enemigos del 010, las oleadas del 030 —
> **no entrarán en la cola** aunque tengan `Estadisticas`, porque nadie las cuenta.

Cuando llegue el 010, la solución natural es mover (o duplicar) el cálculo: recalcular la línea en
el cierre de ronda (`EventoFinRondaGlobal`) o un sistema que inserte novatas directamente en su
posición por velocidad. Anotado también en la batería de `main` («Qué NO cubre»).

## Qué NO cubre esta página

- El mecanismo de `Commands`/`ApplyDeferred` en profundidad: [comandos-diferidos.md](comandos-diferidos.md).
- Otros schedules (`FixedUpdate`, `Last`) y sistemas exclusivos: los usa Bevy, el repo no.
- El ciclo de turno en sí: [readme de turnos](../turnos/readme.md).

## Relacionado

- Dónde vive cada sistema y quién lo registró: [mapa ECS](../../arquitectura/readme.md).
- Por qué los tests necesitan `.chain()` para verificar espías:
  [comandos-diferidos.md](comandos-diferidos.md) y la [batería de combate](../../tests/bateria-tests-combat-system.md).
- La regla de orden canónica: `AGENTS.md` y [GDD 02 — Turnos](../../gdd/02-turnos.md).